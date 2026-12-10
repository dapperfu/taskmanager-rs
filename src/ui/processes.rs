//! Process table.
//! Implements: SSS005, SSS006, SSS007

use crate::model::process::{ProcessInfo, Sample};
use crate::ui::state::{selection_visible, ViewState};

pub fn visible_rows(rows: &[ProcessInfo], view: &ViewState) -> Vec<ProcessInfo> {
    let mut rows = crate::ui::state::filter_rows(rows, view);
    crate::ui::state::sort_rows(&mut rows, view.sort_col, view.sort_dir);
    rows
}

pub fn actions_enabled(view: &ViewState, visible: &[ProcessInfo]) -> bool {
    selection_visible(view, visible)
}

pub fn cell_cpu(row: &ProcessInfo) -> String {
    match &row.cpu_per_core {
        Sample::Known(v) => format!("{v:.1}"),
        Sample::Unknown(r) => format!("? ({r})"),
    }
}
