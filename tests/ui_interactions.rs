//! Interaction rules exercised without a display server.
//! Implements: SSS006, SSS009, SSS027

use rust_task_manager::backend::fake::empty_snapshot;
use rust_task_manager::model::process::{
    ProcState, ProcessAction, ProcessInfo, ProcessKey, Sample,
};
use rust_task_manager::ui::dialogs::confirm_text;
use rust_task_manager::ui::state::{request_action, ViewState};
use rust_task_manager::ui::summary_line;

fn row() -> ProcessInfo {
    ProcessInfo {
        key: ProcessKey {
            pid: 9,
            start_ticks: 3,
        },
        name: "shown".into(),
        uid: Sample::Known(1),
        user: Sample::Known("user".into()),
        state: Sample::Known(ProcState::Sleeping),
        cpu_per_core: Sample::Known(1.5),
        rss_bytes: Sample::Known(1024),
        vms_bytes: Sample::Known(2048),
        ppid: Sample::Known(1),
        threads: Sample::Known(1),
        cmdline: Sample::Known("shown".into()),
        exe: Sample::Known("/bin/shown".into()),
        utime: 0,
        stime: 0,
    }
}

#[test]
fn summary_mentions_per_core_and_zero_swap() {
    let mut snap = empty_snapshot(1);
    snap.processes.push(row());
    let line = summary_line(&snap);
    assert!(line.contains("per-core"));
    assert!(line.contains("no swap"));
}

#[test]
fn confirmation_names_process_and_cancel_clears() {
    let mut view = ViewState::default();
    let row = row();
    request_action(&mut view, &row, ProcessAction::Suspend);
    let text = confirm_text(view.pending.as_ref().unwrap());
    assert!(text.contains("SIGSTOP"));
    assert!(text.contains("shown"));
    assert!(text.contains("9"));
    rust_task_manager::ui::state::cancel_pending(&mut view);
    assert!(view.pending.is_none());
}
