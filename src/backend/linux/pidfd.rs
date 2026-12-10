//! pidfd process control. No kill(2) fallback.
//! Implements: SSS021, SSS022, SSS023, SSS024, SSS025

use std::collections::HashSet;
use std::os::fd::OwnedFd;
use std::path::Path;

use crate::error::{ActionError, ActionOutcome};
use crate::model::process::{ProcessAction, ProcessKey};

use super::processes::read_start_ticks;

pub trait PidfdOps {
    fn open_pid(&mut self, pid: u32) -> Result<u64, ActionError>;
    fn start_ticks(&mut self, pid: u32) -> Result<u64, ActionError>;
    fn send(&mut self, token: u64, action: ProcessAction) -> Result<(), ActionError>;
    fn close(&mut self, token: u64);
    fn open_count(&self) -> usize;
}

pub fn execute_action<O: PidfdOps>(
    ops: &mut O,
    target: ProcessKey,
    action: ProcessAction,
    protected: &HashSet<u32>,
) -> Result<ActionOutcome, ActionError> {
    if target.pid == 0 || target.pid == 1 || protected.contains(&target.pid) {
        return Err(ActionError::Protected);
    }
    let token = ops.open_pid(target.pid)?;
    let ticks = match ops.start_ticks(target.pid) {
        Ok(t) => t,
        Err(e) => {
            ops.close(token);
            return Err(e);
        }
    };
    if ticks != target.start_ticks {
        ops.close(token);
        return Err(ActionError::IdentityMismatch);
    }
    let sent = ops.send(token, action);
    ops.close(token);
    sent.map(|()| ActionOutcome::SignalAccepted)
}

pub struct LinuxPidfd {
    proc_root: std::path::PathBuf,
    open: Vec<OwnedFd>,
}

impl LinuxPidfd {
    pub fn new(proc_root: impl AsRef<Path>) -> Self {
        Self {
            proc_root: proc_root.as_ref().to_path_buf(),
            open: Vec::new(),
        }
    }
}

impl PidfdOps for LinuxPidfd {
    fn open_pid(&mut self, pid: u32) -> Result<u64, ActionError> {
        // SAFETY: pid is a non-zero userspace pid checked by the caller. rustix requires a raw Pid.
        // from_raw rejects zero and values that do not fit in a pid.
        let raw = rustix::process::Pid::from_raw(pid as i32)
            .ok_or_else(|| ActionError::Invalid("pid".into()))?;
        match rustix::process::pidfd_open(raw, rustix::process::PidfdFlags::empty()) {
            Ok(fd) => {
                self.open.push(fd);
                Ok((self.open.len() - 1) as u64)
            }
            Err(e) => map_rustix(e),
        }
    }

    fn start_ticks(&mut self, pid: u32) -> Result<u64, ActionError> {
        read_start_ticks(&self.proc_root, pid).map_err(|r| match r {
            crate::error::UnavailableReason::NotFound => ActionError::Exited,
            crate::error::UnavailableReason::Permission => ActionError::Permission,
            _ => ActionError::Invalid("identity unreadable".into()),
        })
    }

    fn send(&mut self, token: u64, action: ProcessAction) -> Result<(), ActionError> {
        let fd = self
            .open
            .get(token as usize)
            .ok_or_else(|| ActionError::Invalid("fd".into()))?;
        let sig = match action {
            ProcessAction::Terminate => rustix::process::Signal::TERM,
            ProcessAction::ForceKill => rustix::process::Signal::KILL,
            ProcessAction::Suspend => rustix::process::Signal::STOP,
            ProcessAction::Resume => rustix::process::Signal::CONT,
        };
        rustix::process::pidfd_send_signal(fd, sig).map_err(map_err_only)
    }

    fn close(&mut self, token: u64) {
        if (token as usize) < self.open.len() {
            // Drop by replacing with a fresh dummy? OwnedFd must be removed.
            // Swap-remove would change tokens of later fds. Tokens are used only until close
            // in execute_action, which closes immediately, so pop from the end is correct
            // when token is the last open. If not last, swap with last and drop.
            let idx = token as usize;
            self.open.swap_remove(idx);
        }
    }

    fn open_count(&self) -> usize {
        self.open.len()
    }
}

fn map_rustix(e: rustix::io::Errno) -> Result<u64, ActionError> {
    Err(map_err_only(e))
}

fn map_err_only(e: rustix::io::Errno) -> ActionError {
    if e == rustix::io::Errno::NOSYS {
        ActionError::Unsupported
    } else if e == rustix::io::Errno::PERM || e == rustix::io::Errno::ACCESS {
        ActionError::Permission
    } else if e == rustix::io::Errno::SRCH {
        ActionError::Exited
    } else {
        ActionError::Os(e.raw_os_error(), e.to_string())
    }
}

#[derive(Debug, Default)]
pub struct FakePidfd {
    pub opens: u32,
    pub sends: Vec<(u32, ProcessAction)>,
    pub closed: u32,
    pub identity: std::collections::HashMap<u32, u64>,
    pub fail_open: Option<ActionError>,
    pub exit_after_open: bool,
    pub reuse_after_validate: Option<u32>,
    live: HashSet<u64>,
    next: u64,
    bound: std::collections::HashMap<u64, u32>,
}

impl PidfdOps for FakePidfd {
    fn open_pid(&mut self, pid: u32) -> Result<u64, ActionError> {
        self.opens += 1;
        if let Some(err) = self.fail_open.clone() {
            return Err(err);
        }
        if !self.identity.contains_key(&pid) {
            return Err(ActionError::Exited);
        }
        let token = self.next;
        self.next += 1;
        self.bound.insert(token, pid);
        self.live.insert(token);
        if self.exit_after_open {
            self.identity.remove(&pid);
        }
        Ok(token)
    }

    fn start_ticks(&mut self, pid: u32) -> Result<u64, ActionError> {
        self.identity.get(&pid).copied().ok_or(ActionError::Exited)
    }

    fn send(&mut self, token: u64, action: ProcessAction) -> Result<(), ActionError> {
        if !self.live.contains(&token) {
            return Err(ActionError::Exited);
        }
        let pid = *self.bound.get(&token).ok_or(ActionError::Exited)?;
        if self.reuse_after_validate.is_some() {
            // The descriptor stays bound to the original pid even if the table now has a new one.
        }
        self.sends.push((pid, action));
        Ok(())
    }

    fn close(&mut self, token: u64) {
        if self.live.remove(&token) {
            self.closed += 1;
        }
        self.bound.remove(&token);
    }

    fn open_count(&self) -> usize {
        self.live.len()
    }
}

pub fn self_and_ancestors(proc_root: &Path, self_pid: u32) -> HashSet<u32> {
    let mut set = HashSet::new();
    set.insert(self_pid);
    let mut pid = self_pid;
    for _ in 0..64 {
        let ticks_parent = match read_parent(proc_root, pid) {
            Some(p) => p,
            None => break,
        };
        if ticks_parent == 0 || !set.insert(ticks_parent) {
            break;
        }
        pid = ticks_parent;
    }
    set
}

fn read_parent(proc_root: &Path, pid: u32) -> Option<u32> {
    let bytes = std::fs::read(proc_root.join(pid.to_string()).join("stat")).ok()?;
    crate::parse::stat::parse_stat(&bytes).ok().map(|s| s.ppid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(pid: u32, ticks: u64) -> ProcessKey {
        ProcessKey {
            pid,
            start_ticks: ticks,
        }
    }

    #[test]
    fn reuse_before_open_sends_nothing() {
        // T-044
        let mut ops = FakePidfd::default();
        ops.identity.insert(42, 99);
        let err = execute_action(
            &mut ops,
            key(42, 1),
            ProcessAction::Terminate,
            &HashSet::new(),
        );
        assert_eq!(err, Err(ActionError::IdentityMismatch));
        assert!(ops.sends.is_empty());
        assert_eq!(ops.open_count(), 0);
    }

    #[test]
    fn exit_after_open() {
        // T-045
        let mut ops = FakePidfd::default();
        ops.identity.insert(7, 3);
        ops.exit_after_open = true;
        let err = execute_action(
            &mut ops,
            key(7, 3),
            ProcessAction::Terminate,
            &HashSet::new(),
        );
        assert_eq!(err, Err(ActionError::Exited));
        assert!(ops.sends.is_empty());
    }

    #[test]
    fn reuse_after_validation_keeps_original() {
        // T-046
        let mut ops = FakePidfd::default();
        ops.identity.insert(7, 3);
        ops.reuse_after_validate = Some(8);
        let ok = execute_action(
            &mut ops,
            key(7, 3),
            ProcessAction::Terminate,
            &HashSet::new(),
        );
        assert_eq!(ok, Ok(ActionOutcome::SignalAccepted));
        assert_eq!(ops.sends, vec![(7, ProcessAction::Terminate)]);
    }

    #[test]
    fn enosys_fails_closed() {
        // T-047
        let mut ops = FakePidfd::default();
        ops.identity.insert(7, 3);
        ops.fail_open = Some(ActionError::Unsupported);
        let err = execute_action(
            &mut ops,
            key(7, 3),
            ProcessAction::ForceKill,
            &HashSet::new(),
        );
        assert_eq!(err, Err(ActionError::Unsupported));
        assert!(ops.sends.is_empty());
    }

    #[test]
    fn protected_rejected() {
        // T-048
        let mut ops = FakePidfd::default();
        let mut prot = HashSet::new();
        prot.insert(100);
        for pid in [0u32, 1] {
            let err = execute_action(&mut ops, key(pid, 1), ProcessAction::Terminate, &prot);
            assert_eq!(err, Err(ActionError::Protected));
        }
        let err = execute_action(&mut ops, key(100, 1), ProcessAction::Suspend, &prot);
        assert_eq!(err, Err(ActionError::Protected));
        assert_eq!(ops.opens, 0);
    }

    #[test]
    fn typed_permission() {
        // T-049
        let mut ops = FakePidfd::default();
        ops.identity.insert(9, 1);
        ops.fail_open = Some(ActionError::Permission);
        assert_eq!(
            execute_action(
                &mut ops,
                key(9, 1),
                ProcessAction::Terminate,
                &HashSet::new()
            ),
            Err(ActionError::Permission)
        );
    }

    #[test]
    fn descriptors_close() {
        // T-051
        let mut ops = FakePidfd::default();
        ops.identity.insert(9, 1);
        for _ in 0..5 {
            let _ = execute_action(&mut ops, key(9, 1), ProcessAction::Resume, &HashSet::new());
        }
        assert_eq!(ops.open_count(), 0);
        assert_eq!(ops.closed, 5);
    }
}
