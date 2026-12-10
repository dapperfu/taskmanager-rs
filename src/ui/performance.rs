//! Chart series. Gaps stay as unknown points and are not drawn as zero.
//! Implements: SSS015, SSS025

use crate::model::history::{HistoryPoint, Series};
use crate::model::process::Sample;

pub fn plot_points(series: &Series) -> Vec<[f64; 2]> {
    series
        .points()
        .filter_map(|p| match p.value {
            Sample::Known(v) => Some([p.offset.as_secs_f64(), v]),
            Sample::Unknown(_) => None,
        })
        .collect()
}

pub fn has_gap(series: &Series) -> bool {
    series
        .points()
        .any(|HistoryPoint { value, .. }| matches!(value, Sample::Unknown(_)))
}
