//! Confirmation text freezes the identity captured when the dialog opened.
//! Implements: SSS021, SSS022

use crate::model::process::ProcessAction;
use crate::ui::state::PendingAction;

pub fn confirm_text(pending: &PendingAction) -> String {
    format!(
        "{} {} (pid {}, start {})? Cancel is the default.",
        pending.action.signal_name(),
        pending.name,
        pending.key.pid,
        pending.key.start_ticks
    )
}

pub fn is_destructive(action: ProcessAction) -> bool {
    action.needs_confirmation()
}
