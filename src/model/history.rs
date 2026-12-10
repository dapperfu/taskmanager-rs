//! Bounded time series. At most 481 points and 120 seconds.
//! Implements: SSS015, SSS028

use std::collections::VecDeque;
use std::time::Duration;

use crate::model::process::Sample;

pub const MAX_HISTORY: Duration = Duration::from_secs(120);
pub const MAX_POINTS: usize = 481;

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryPoint {
    pub offset: Duration,
    pub value: Sample<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct Series {
    points: VecDeque<HistoryPoint>,
}

impl Series {
    pub fn push(&mut self, offset: Duration, value: Sample<f64>) {
        self.points.push_back(HistoryPoint { offset, value });
        self.trim();
    }

    pub fn points(&self) -> impl Iterator<Item = &HistoryPoint> {
        self.points.iter()
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    fn trim(&mut self) {
        while self.points.len() > MAX_POINTS {
            self.points.pop_front();
        }
        if let Some(last) = self.points.back().map(|p| p.offset) {
            while self
                .points
                .front()
                .is_some_and(|p| last.saturating_sub(p.offset) > MAX_HISTORY)
            {
                self.points.pop_front();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::UnavailableReason;

    #[test]
    fn caps_points_and_window() {
        // T-021
        let mut s = Series::default();
        for i in 0..600 {
            s.push(Duration::from_millis(i * 250), Sample::Known(i as f64));
        }
        assert!(s.len() <= MAX_POINTS);
        let last = s.points().last().unwrap().offset;
        let first = s.points().next().unwrap().offset;
        assert!(last.saturating_sub(first) <= MAX_HISTORY);
        s.push(
            last + Duration::from_millis(250),
            Sample::Unknown(UnavailableReason::CounterReset),
        );
        assert!(s.points().any(|p| matches!(p.value, Sample::Unknown(_))));
    }
}
