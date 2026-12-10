//! Counter baselines keyed by process identity.
//! Implements: SSS011, SSS014

use std::collections::HashMap;

use crate::error::UnavailableReason;
use crate::model::metrics::{self, CpuCounters};
use crate::model::process::{ProcessKey, Sample};

#[derive(Debug, Default)]
pub struct DeltaState {
    process_ticks: HashMap<ProcessKey, u64>,
    cpu: Option<CpuCounters>,
    per_core: Vec<Option<CpuCounters>>,
    disk: HashMap<String, (u64, u64)>,
    net: HashMap<String, (u64, u64)>,
    logical_cpus: Option<u32>,
}

impl DeltaState {
    pub fn reseed(&mut self) {
        *self = Self::default();
    }

    pub fn process_cpu(
        &mut self,
        key: ProcessKey,
        ticks: u64,
        clk_tck: u64,
        elapsed_secs: f64,
    ) -> Sample<f64> {
        let prev = self.process_ticks.insert(key, ticks);
        match prev {
            None => Sample::Unknown(UnavailableReason::NoBaseline),
            Some(old) => match metrics::counter_delta(old, ticks) {
                Sample::Known(d) => metrics::process_cpu_per_core(d, clk_tck, elapsed_secs),
                Sample::Unknown(r) => {
                    self.process_ticks.insert(key, ticks);
                    Sample::Unknown(r)
                }
            },
        }
    }

    pub fn system_cpu(&mut self, next: CpuCounters) -> Sample<f64> {
        let prev = self.cpu.replace(next);
        match prev {
            None => Sample::Unknown(UnavailableReason::NoBaseline),
            Some(p) => metrics::system_cpu_percent(p, next),
        }
    }

    pub fn note_topology(&mut self, cpus: u32) -> bool {
        let changed = self.logical_cpus.is_some_and(|n| n != cpus);
        if changed {
            self.cpu = None;
            self.per_core.clear();
        }
        self.logical_cpus = Some(cpus);
        changed
    }

    pub fn disk_rate(
        &mut self,
        name: &str,
        read_sectors: u64,
        write_sectors: u64,
        elapsed_secs: f64,
    ) -> (Sample<f64>, Sample<f64>) {
        pair_rate(
            &mut self.disk,
            name,
            read_sectors,
            write_sectors,
            elapsed_secs,
            true,
        )
    }

    pub fn net_rate(
        &mut self,
        name: &str,
        rx: u64,
        tx: u64,
        elapsed_secs: f64,
    ) -> (Sample<f64>, Sample<f64>) {
        pair_rate(&mut self.net, name, rx, tx, elapsed_secs, false)
    }

    pub fn forget_missing_processes(&mut self, live: &[ProcessKey]) {
        self.process_ticks.retain(|k, _| live.contains(k));
    }
}

fn pair_rate(
    map: &mut HashMap<String, (u64, u64)>,
    name: &str,
    a: u64,
    b: u64,
    elapsed_secs: f64,
    sectors: bool,
) -> (Sample<f64>, Sample<f64>) {
    let prev = map.insert(name.to_string(), (a, b));
    let conv = |d: u64| {
        if sectors {
            metrics::disk_bytes_per_sec(d, elapsed_secs)
        } else {
            metrics::bytes_per_sec(d, elapsed_secs)
        }
    };
    match prev {
        None => (
            Sample::Unknown(UnavailableReason::NoBaseline),
            Sample::Unknown(UnavailableReason::NoBaseline),
        ),
        Some((pa, pb)) => {
            let da = match metrics::counter_delta(pa, a) {
                Sample::Known(d) => conv(d),
                Sample::Unknown(r) => Sample::Unknown(r),
            };
            let db = match metrics::counter_delta(pb, b) {
                Sample::Known(d) => conv(d),
                Sample::Unknown(r) => Sample::Unknown(r),
            };
            (da, db)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_sample_unknown_then_exact() {
        // T-011
        let mut d = DeltaState::default();
        let key = ProcessKey {
            pid: 5,
            start_ticks: 9,
        };
        assert!(matches!(
            d.process_cpu(key, 100, 100, 1.0),
            Sample::Unknown(UnavailableReason::NoBaseline)
        ));
        match d.process_cpu(key, 250, 100, 1.0) {
            Sample::Known(v) => assert!((v - 150.0).abs() < 1e-9),
            Sample::Unknown(r) => panic!("{r}"),
        }
    }

    #[test]
    fn reused_identity_does_not_keep_baseline() {
        // T-004
        let mut d = DeltaState::default();
        let a = ProcessKey {
            pid: 42,
            start_ticks: 1,
        };
        let b = ProcessKey {
            pid: 42,
            start_ticks: 2,
        };
        let _ = d.process_cpu(a, 1000, 100, 1.0);
        assert!(matches!(
            d.process_cpu(b, 1000, 100, 1.0),
            Sample::Unknown(UnavailableReason::NoBaseline)
        ));
        d.forget_missing_processes(&[b]);
        assert!(!d.process_ticks.contains_key(&a));
    }
}
