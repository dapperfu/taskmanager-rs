//! Process identity and rows.
//! Implements: SSS004, SSS005

use crate::error::UnavailableReason;

/// PID plus raw start ticks from `/proc/PID/stat` field 22.
/// PID alone is never a persistent identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProcessKey {
    pub pid: u32,
    pub start_ticks: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcState {
    Running,
    Sleeping,
    DiskSleep,
    Stopped,
    Zombie,
    Dead,
    Other(u8),
}

impl std::fmt::Display for ProcState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label())
    }
}

impl ProcState {
    pub fn from_char(c: u8) -> Self {
        match c {
            b'R' => Self::Running,
            b'S' => Self::Sleeping,
            b'D' => Self::DiskSleep,
            b'T' | b't' => Self::Stopped,
            b'Z' => Self::Zombie,
            b'X' | b'x' => Self::Dead,
            other => Self::Other(other),
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Running => "R".into(),
            Self::Sleeping => "S".into(),
            Self::DiskSleep => "D".into(),
            Self::Stopped => "T".into(),
            Self::Zombie => "Z".into(),
            Self::Dead => "X".into(),
            Self::Other(b) => format!("{}", b as char),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Sample<T> {
    Known(T),
    Unknown(UnavailableReason),
}

impl<T> Sample<T> {
    pub fn as_ref(&self) -> Sample<&T> {
        match self {
            Self::Known(v) => Sample::Known(v),
            Self::Unknown(r) => Sample::Unknown(r.clone()),
        }
    }

    pub fn known(self) -> Option<T> {
        match self {
            Self::Known(v) => Some(v),
            Self::Unknown(_) => None,
        }
    }
}

impl<T: std::fmt::Display> Sample<T> {
    pub fn display(&self) -> String {
        match self {
            Self::Known(v) => v.to_string(),
            Self::Unknown(r) => format!("? ({r})"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessAction {
    Terminate,
    ForceKill,
    Suspend,
    Resume,
}

impl ProcessAction {
    pub fn needs_confirmation(self) -> bool {
        !matches!(self, Self::Resume)
    }

    pub fn signal_name(self) -> &'static str {
        match self {
            Self::Terminate => "SIGTERM",
            Self::ForceKill => "SIGKILL",
            Self::Suspend => "SIGSTOP",
            Self::Resume => "SIGCONT",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessInfo {
    pub key: ProcessKey,
    pub name: String,
    pub uid: Sample<u32>,
    pub user: Sample<String>,
    pub state: Sample<ProcState>,
    pub cpu_per_core: Sample<f64>,
    pub rss_bytes: Sample<u64>,
    pub vms_bytes: Sample<u64>,
    pub ppid: Sample<u32>,
    pub threads: Sample<u32>,
    pub cmdline: Sample<String>,
    pub exe: Sample<String>,
    pub utime: u64,
    pub stime: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Pid,
    User,
    State,
    Cpu,
    Rss,
    Threads,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}
