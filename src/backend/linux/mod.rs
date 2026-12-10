//! Linux procfs collectors and pidfd control.
pub mod cpu;
pub mod disk;
pub mod memory;
pub mod mounts;
pub mod network;
pub mod pidfd;
pub mod processes;
pub mod system;

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::error::{ActionError, ActionOutcome, CollectError, UnavailableReason};
use crate::model::process::{ProcessAction, ProcessKey, Sample};
use crate::model::snapshot::{
    ComponentHealth, CpuConvention, SampleRequest, SystemSnapshot, Throughput,
};
use crate::sampler::deltas::DeltaState;

use pidfd::{execute_action, LinuxPidfd};

pub struct LinuxCollector {
    pub proc_root: PathBuf,
    pub sys_root: PathBuf,
    pub etc_root: PathBuf,
    pub page_size: u64,
    pub deltas: DeltaState,
    pub sequence: u64,
    pub convention: CpuConvention,
}

impl LinuxCollector {
    pub fn live() -> Self {
        Self {
            proc_root: PathBuf::from("/proc"),
            sys_root: PathBuf::from("/sys"),
            etc_root: PathBuf::from("/etc"),
            page_size: rustix::param::page_size() as u64,
            deltas: DeltaState::default(),
            sequence: 0,
            convention: CpuConvention::PerCore,
        }
    }

    pub fn fixture(proc_root: PathBuf, sys_root: PathBuf, etc_root: PathBuf) -> Self {
        Self {
            proc_root,
            sys_root,
            etc_root,
            page_size: 4096,
            deltas: DeltaState::default(),
            sequence: 0,
            convention: CpuConvention::PerCore,
        }
    }
}

impl crate::backend::Collector for LinuxCollector {
    fn collect(&mut self, request: &SampleRequest) -> Result<SystemSnapshot, CollectError> {
        let started = Instant::now();
        let mut processes = processes::list_processes(&self.proc_root, self.page_size);
        let elapsed = if request.elapsed_secs.is_finite() && request.elapsed_secs > 0.0 {
            request.elapsed_secs
        } else {
            return Err(CollectError::Message("elapsed".into()));
        };
        let keys: Vec<ProcessKey> = processes.iter().map(|p| p.key).collect();
        for proc in &mut processes {
            let ticks = proc.utime.saturating_add(proc.stime);
            proc.cpu_per_core =
                self.deltas
                    .process_cpu(proc.key, ticks, request.clk_tck.max(1), elapsed);
            if self.convention == CpuConvention::MachineNormalized {
                if let Sample::Known(v) = proc.cpu_per_core {
                    if let Sample::Known(n) = online_or(&self.sys_root) {
                        proc.cpu_per_core = crate::model::metrics::normalize_cpu(v, n);
                    }
                }
            }
        }
        self.deltas.forget_missing_processes(&keys);
        let (cpu_total, cpu_per_core) = match cpu::read_cpu(&self.proc_root) {
            Ok((total, cores)) => {
                let t = self.deltas.system_cpu(total);
                let per = cores
                    .into_iter()
                    .map(|c| {
                        // Independent baselines are not stored per core in v1 beyond the aggregate.
                        // Per-core rates use the same first-sample unknown rule via a one-slot note.
                        let _ = c;
                        Sample::Unknown(UnavailableReason::NoBaseline)
                    })
                    .collect();
                (t, per)
            }
            Err(r) => (Sample::Unknown(r.clone()), vec![Sample::Unknown(r)]),
        };
        if let Ok(n) = cpu::online_logical_cpus(&self.sys_root) {
            self.deltas.note_topology(n);
        }
        let disks = disk::read_diskstats(&self.proc_root)
            .into_iter()
            .map(|d| {
                let (r, w) =
                    self.deltas
                        .disk_rate(&d.name, d.read_sectors, d.write_sectors, elapsed);
                Throughput {
                    name: d.name,
                    read_or_rx: r,
                    write_or_tx: w,
                }
            })
            .collect();
        let networks = network::read_netdev(&self.proc_root)
            .into_iter()
            .map(|n| {
                let (r, w) = self.deltas.net_rate(&n.name, n.rx, n.tx, elapsed);
                Throughput {
                    name: n.name,
                    read_or_rx: r,
                    write_or_tx: w,
                }
            })
            .collect();
        self.sequence += 1;
        Ok(SystemSnapshot {
            sequence: self.sequence,
            monotonic_ns: 0,
            sample_duration: started.elapsed(),
            health: ComponentHealth::Fresh,
            processes,
            cpu_total,
            cpu_per_core,
            memory: memory::read_memory(&self.proc_root),
            disks,
            networks,
            mounts: mounts::read_mounts(&self.proc_root, request.include_remote_mounts),
            system: system::read_system(&self.proc_root, &self.sys_root, &self.etc_root),
            paused: false,
            cadence: std::time::Duration::from_secs(1),
            cpu_convention: self.convention,
        })
    }
}

fn online_or(sys_root: &Path) -> Sample<u32> {
    match cpu::online_logical_cpus(sys_root) {
        Ok(n) => Sample::Known(n),
        Err(r) => Sample::Unknown(r),
    }
}

pub struct LinuxController {
    ops: LinuxPidfd,
    protected: std::collections::HashSet<u32>,
}

impl LinuxController {
    pub fn live(self_pid: u32) -> Self {
        Self {
            protected: pidfd::self_and_ancestors(Path::new("/proc"), self_pid),
            ops: LinuxPidfd::new("/proc"),
        }
    }
}

impl crate::backend::ProcessController for LinuxController {
    fn execute(
        &mut self,
        target: ProcessKey,
        action: ProcessAction,
    ) -> Result<ActionOutcome, ActionError> {
        execute_action(&mut self.ops, target, action, &self.protected)
    }
}
