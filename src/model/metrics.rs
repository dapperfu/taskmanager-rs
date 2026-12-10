//! Metric formulas. Integers stay integers until the rate step.
//! Implements: SSS011, SSS012, SSS013, SSS014

use crate::error::UnavailableReason;
use crate::model::process::Sample;

/// 100 * delta_ticks / clk_tck / elapsed_seconds.
/// Missing baseline is the caller's job (do not pass a fabricated zero delta).
pub fn process_cpu_per_core(delta_ticks: u64, clk_tck: u64, elapsed_secs: f64) -> Sample<f64> {
    if clk_tck == 0 || !elapsed_secs.is_finite() || elapsed_secs <= 0.0 {
        return Sample::Unknown(if elapsed_secs == 0.0 {
            UnavailableReason::ZeroElapsed
        } else {
            UnavailableReason::Malformed
        });
    }
    let value = 100.0 * (delta_ticks as f64) / (clk_tck as f64) / elapsed_secs;
    finite(value)
}

/// Per-core percent divided by the number of online logical CPUs.
pub fn normalize_cpu(per_core: f64, logical_cpus: u32) -> Sample<f64> {
    if logical_cpus == 0 || !per_core.is_finite() {
        return Sample::Unknown(UnavailableReason::Malformed);
    }
    finite(per_core / f64::from(logical_cpus))
}

#[derive(Debug, Clone, Copy)]
pub struct CpuCounters {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
    pub steal: u64,
    pub guest: u64,
    pub guest_nice: u64,
}

impl CpuCounters {
    /// Total includes user, nice, system, idle, iowait, irq, softirq, steal.
    /// Guest fields are already inside user and nice and are not added again.
    pub fn total(self) -> u64 {
        self.user
            .saturating_add(self.nice)
            .saturating_add(self.system)
            .saturating_add(self.idle)
            .saturating_add(self.iowait)
            .saturating_add(self.irq)
            .saturating_add(self.softirq)
            .saturating_add(self.steal)
    }

    /// Idle for this display convention includes iowait.
    pub fn idle_for_display(self) -> u64 {
        self.idle.saturating_add(self.iowait)
    }
}

pub fn system_cpu_percent(prev: CpuCounters, next: CpuCounters) -> Sample<f64> {
    let dt = next.total().saturating_sub(prev.total());
    let di = next
        .idle_for_display()
        .saturating_sub(prev.idle_for_display());
    if next.total() < prev.total() || next.idle_for_display() < prev.idle_for_display() {
        return Sample::Unknown(UnavailableReason::CounterReset);
    }
    if dt == 0 {
        return Sample::Unknown(UnavailableReason::ZeroElapsed);
    }
    let busy = dt.saturating_sub(di);
    finite(100.0 * (busy as f64) / (dt as f64))
}

pub fn ram_used(total: u64, available: u64) -> Sample<u64> {
    if available > total {
        Sample::Unknown(UnavailableReason::Malformed)
    } else {
        Sample::Known(total - available)
    }
}

pub fn disk_bytes_per_sec(delta_sectors: u64, elapsed_secs: f64) -> Sample<f64> {
    rate(delta_sectors.saturating_mul(512), elapsed_secs)
}

pub fn bytes_per_sec(delta_bytes: u64, elapsed_secs: f64) -> Sample<f64> {
    rate(delta_bytes, elapsed_secs)
}

fn rate(delta: u64, elapsed_secs: f64) -> Sample<f64> {
    if !elapsed_secs.is_finite() || elapsed_secs <= 0.0 {
        return Sample::Unknown(UnavailableReason::ZeroElapsed);
    }
    finite((delta as f64) / elapsed_secs)
}

fn finite(value: f64) -> Sample<f64> {
    if value.is_finite() && value >= 0.0 {
        Sample::Known(value)
    } else {
        Sample::Unknown(UnavailableReason::Malformed)
    }
}

/// Decreasing counters are unknown, not a zero rate.
pub fn counter_delta(prev: u64, next: u64) -> Sample<u64> {
    if next < prev {
        Sample::Unknown(UnavailableReason::CounterReset)
    } else {
        Sample::Known(next - prev)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_process_cpu() {
        // T-012: 150 ticks, 100 Hz, 1.0 s => 150%; /4 => 37.5
        match process_cpu_per_core(150, 100, 1.0) {
            Sample::Known(v) => assert!((v - 150.0).abs() < 1e-9),
            Sample::Unknown(r) => panic!("{r}"),
        }
        match normalize_cpu(150.0, 4) {
            Sample::Known(v) => assert!((v - 37.5).abs() < 1e-9),
            Sample::Unknown(r) => panic!("{r}"),
        }
    }

    #[test]
    fn guest_not_double_counted_and_bad_delta_unknown() {
        // T-013
        let prev = CpuCounters {
            user: 100,
            nice: 0,
            system: 50,
            idle: 800,
            iowait: 50,
            irq: 0,
            softirq: 0,
            steal: 0,
            guest: 40,
            guest_nice: 0,
        };
        let next = CpuCounters {
            user: 200,
            nice: 0,
            system: 50,
            idle: 800,
            iowait: 50,
            irq: 0,
            softirq: 0,
            steal: 0,
            guest: 80,
            guest_nice: 0,
        };
        // delta total = 100 (user only). idle delta 0. cpu = 100%.
        match system_cpu_percent(prev, next) {
            Sample::Known(v) => assert!((v - 100.0).abs() < 1e-9),
            Sample::Unknown(r) => panic!("{r}"),
        }
        let back = CpuCounters { user: 90, ..next };
        assert!(matches!(
            system_cpu_percent(next, back),
            Sample::Unknown(UnavailableReason::CounterReset)
        ));
        assert!(matches!(
            system_cpu_percent(next, next),
            Sample::Unknown(UnavailableReason::ZeroElapsed)
        ));
    }

    #[test]
    fn ram_disk_net_examples() {
        // T-016, T-017, T-018
        assert_eq!(ram_used(8 << 30, 3 << 30), Sample::Known(5 << 30));
        assert_eq!(ram_used(10, 0), Sample::Known(10));
        match disk_bytes_per_sec(2048, 2.0) {
            Sample::Known(v) => assert!((v - 524_288.0).abs() < 1e-6),
            Sample::Unknown(r) => panic!("{r}"),
        }
        match bytes_per_sec(1_000_000, 2.0) {
            Sample::Known(v) => assert!((v - 500_000.0).abs() < 1e-6),
            Sample::Unknown(r) => panic!("{r}"),
        }
        assert!(matches!(
            bytes_per_sec(10, 0.0),
            Sample::Unknown(UnavailableReason::ZeroElapsed)
        ));
        assert!(matches!(
            counter_delta(50, 10),
            Sample::Unknown(UnavailableReason::CounterReset)
        ));
    }
}
