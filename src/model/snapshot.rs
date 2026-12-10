//! Immutable sample delivered to the GUI.
//! Implements: SSS003, SSS020

use std::time::Duration;

use crate::error::UnavailableReason;
use crate::model::history::Series;
use crate::model::process::{ProcessInfo, Sample};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentHealth {
    Fresh,
    Stale(UnavailableReason),
    Failed(UnavailableReason),
}

#[derive(Debug, Clone)]
pub struct MemorySample {
    pub total: Sample<u64>,
    pub available: Sample<u64>,
    pub used: Sample<u64>,
    pub swap_total: Sample<u64>,
    pub swap_free: Sample<u64>,
    pub swap_used: Sample<u64>,
}

#[derive(Debug, Clone)]
pub struct Throughput {
    pub name: String,
    pub read_or_rx: Sample<f64>,
    pub write_or_tx: Sample<f64>,
}

#[derive(Debug, Clone)]
pub struct MountInfo {
    pub mountpoint: String,
    pub source: String,
    pub fs_type: String,
    pub kind: MountKind,
    pub total: Sample<u64>,
    pub used: Sample<u64>,
    pub available: Sample<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountKind {
    Local,
    Remote,
    Pseudo,
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub hostname: Sample<String>,
    pub distro: Sample<String>,
    pub kernel: Sample<String>,
    pub uptime: Sample<Duration>,
    pub logical_cpus: Sample<u32>,
    pub boot_id: Sample<String>,
}

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub sequence: u64,
    pub monotonic_ns: u64,
    pub sample_duration: Duration,
    pub health: ComponentHealth,
    pub processes: Vec<ProcessInfo>,
    pub cpu_total: Sample<f64>,
    pub cpu_per_core: Vec<Sample<f64>>,
    pub memory: MemorySample,
    pub disks: Vec<Throughput>,
    pub networks: Vec<Throughput>,
    pub mounts: Vec<MountInfo>,
    pub system: SystemInfo,
    pub paused: bool,
    pub cadence: Duration,
    pub cpu_convention: CpuConvention,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CpuConvention {
    PerCore,
    MachineNormalized,
}

impl CpuConvention {
    pub fn label(self) -> &'static str {
        match self {
            Self::PerCore => "per-core convention",
            Self::MachineNormalized => "machine-normalized convention",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Histories {
    pub cpu: Series,
    pub memory: Series,
    pub swap: Series,
    pub disk: Series,
    pub network: Series,
}

#[derive(Debug, Clone)]
pub struct SampleRequest {
    pub root: String,
    pub include_remote_mounts: bool,
    pub clk_tck: u64,
    pub elapsed_secs: f64,
}
