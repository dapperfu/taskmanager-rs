//! Deterministic backends for tests.
//! Implements: SSS020, SSS035

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::error::{ActionError, ActionOutcome, CollectError};
use crate::model::process::{ProcessAction, ProcessKey};
use crate::model::snapshot::{ComponentHealth, SampleRequest, SystemSnapshot};

use super::{Collector, ProcessController};

#[derive(Clone, Default)]
pub struct FakeCollector {
    pub snapshots: VecDeque<SystemSnapshot>,
    pub block: Arc<Mutex<bool>>,
    pub calls: u32,
}

impl Collector for FakeCollector {
    fn collect(&mut self, _request: &SampleRequest) -> Result<SystemSnapshot, CollectError> {
        self.calls += 1;
        if *self.block.lock().unwrap_or_else(|e| e.into_inner()) {
            return Err(CollectError::Message("blocked".into()));
        }
        self.snapshots
            .pop_front()
            .ok_or_else(|| CollectError::Message("empty".into()))
    }
}

#[derive(Default)]
pub struct FakeController {
    pub calls: Vec<(ProcessKey, ProcessAction)>,
    pub fail: Option<ActionError>,
}

impl ProcessController for FakeController {
    fn execute(
        &mut self,
        target: ProcessKey,
        action: ProcessAction,
    ) -> Result<ActionOutcome, ActionError> {
        if let Some(err) = self.fail.clone() {
            return Err(err);
        }
        self.calls.push((target, action));
        Ok(ActionOutcome::SignalAccepted)
    }
}

pub fn empty_snapshot(seq: u64) -> SystemSnapshot {
    use crate::error::UnavailableReason;
    use crate::model::process::Sample;
    use crate::model::snapshot::{CpuConvention, MemorySample, SystemInfo};
    use std::time::Duration;
    SystemSnapshot {
        sequence: seq,
        monotonic_ns: seq,
        sample_duration: Duration::from_millis(1),
        health: ComponentHealth::Fresh,
        processes: Vec::new(),
        cpu_total: Sample::Unknown(UnavailableReason::NoBaseline),
        cpu_per_core: Vec::new(),
        memory: MemorySample {
            total: Sample::Unknown(UnavailableReason::NoBaseline),
            available: Sample::Unknown(UnavailableReason::NoBaseline),
            used: Sample::Unknown(UnavailableReason::NoBaseline),
            swap_total: Sample::Known(0),
            swap_free: Sample::Known(0),
            swap_used: Sample::Known(0),
        },
        disks: Vec::new(),
        networks: Vec::new(),
        mounts: Vec::new(),
        system: SystemInfo {
            hostname: Sample::Known("fixture".into()),
            distro: Sample::Known("fixture".into()),
            kernel: Sample::Known("fixture".into()),
            uptime: Sample::Known(Duration::from_secs(1)),
            logical_cpus: Sample::Known(4),
            boot_id: Sample::Known("boot".into()),
        },
        paused: false,
        cadence: Duration::from_secs(1),
        cpu_convention: CpuConvention::PerCore,
    }
}
