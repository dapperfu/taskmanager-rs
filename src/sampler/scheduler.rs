//! Deadline scheduler. Late samples skip ahead. Cycles do not overlap.
//! Implements: SSS018, SSS028

use std::time::Duration;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const MIN_CPU_PERIOD: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshSetting {
    Ms250,
    Ms500,
    Ms1000,
    Ms2000,
    Ms5000,
}

impl Serialize for RefreshSetting {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(self.duration().as_millis() as u64)
    }
}

impl<'de> Deserialize<'de> for RefreshSetting {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let ms = u64::deserialize(deserializer)?;
        Self::from_ms(ms).ok_or_else(|| serde::de::Error::custom("refresh"))
    }
}

impl RefreshSetting {
    pub fn duration(self) -> Duration {
        match self {
            Self::Ms250 => Duration::from_millis(250),
            Self::Ms500 => Duration::from_millis(500),
            Self::Ms1000 => Duration::from_millis(1000),
            Self::Ms2000 => Duration::from_millis(2000),
            Self::Ms5000 => Duration::from_millis(5000),
        }
    }

    pub fn from_ms(ms: u64) -> Option<Self> {
        match ms {
            250 => Some(Self::Ms250),
            500 => Some(Self::Ms500),
            1000 => Some(Self::Ms1000),
            2000 => Some(Self::Ms2000),
            5000 => Some(Self::Ms5000),
            _ => None,
        }
    }

    pub fn effective(self) -> Duration {
        let d = self.duration();
        if d < MIN_CPU_PERIOD {
            MIN_CPU_PERIOD
        } else {
            d
        }
    }
}

#[derive(Debug, Clone)]
pub struct Scheduler {
    interval: Duration,
    next_deadline_ns: u64,
    running: bool,
}

impl Scheduler {
    pub fn new(interval: Duration, now_ns: u64) -> Self {
        let interval = interval.max(MIN_CPU_PERIOD);
        Self {
            interval,
            next_deadline_ns: now_ns.saturating_add(duration_ns(interval)),
            running: false,
        }
    }

    pub fn set_interval(&mut self, interval: Duration, now_ns: u64) {
        self.interval = interval.max(MIN_CPU_PERIOD);
        self.next_deadline_ns = now_ns.saturating_add(duration_ns(self.interval));
    }

    pub fn interval(&self) -> Duration {
        self.interval
    }

    /// Returns true when a sample may start. A sample already running never starts another.
    pub fn poll(&mut self, now_ns: u64) -> bool {
        if self.running {
            return false;
        }
        if now_ns < self.next_deadline_ns {
            return false;
        }
        // Skip missed ticks instead of bursting.
        let step = duration_ns(self.interval).max(1);
        self.next_deadline_ns = now_ns.saturating_add(step);
        self.running = true;
        true
    }

    pub fn finish(&mut self) {
        self.running = false;
    }
}

fn duration_ns(d: Duration) -> u64 {
    d.as_nanos().min(u128::from(u64::MAX)) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_overlap_and_no_catchup() {
        // T-028
        let mut s = Scheduler::new(Duration::from_millis(1000), 0);
        assert!(!s.poll(500_000_000));
        assert!(s.poll(1_000_000_000));
        assert!(!s.poll(5_000_000_000));
        s.finish();
        assert!(s.poll(5_000_000_000));
        s.finish();
        for setting in [
            RefreshSetting::Ms250,
            RefreshSetting::Ms500,
            RefreshSetting::Ms1000,
            RefreshSetting::Ms2000,
            RefreshSetting::Ms5000,
        ] {
            assert!(setting.effective() >= MIN_CPU_PERIOD);
        }
    }

    #[test]
    fn wall_clock_not_used() {
        // T-030: only the injected monotonic clock moves the scheduler.
        let mut s = Scheduler::new(Duration::from_secs(1), 0);
        assert!(!s.poll(0));
        assert!(s.poll(1_000_000_000));
    }
}
