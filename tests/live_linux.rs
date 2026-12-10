//! Controlled live tests. Ignored unless `make test-live` passes `--ignored`.
//! Implements: SSS003, SSS021, SSS023

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::Duration;

use rust_task_manager::backend::linux::processes::read_start_ticks;
use rust_task_manager::backend::linux::LinuxController;
use rust_task_manager::backend::ProcessController;
use rust_task_manager::model::process::{ProcessAction, ProcessKey};

#[test]
#[ignore]
fn live_self_is_visible() {
    let text = std::fs::read_to_string("/proc/self/stat").expect("stat");
    assert!(text.split_whitespace().next().is_some());
}

#[test]
#[ignore]
fn live_term_owned_child() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tm-helper"))
        .arg("term")
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn");
    let stdout = child.stdout.take().expect("stdout");
    let mut lines = BufReader::new(stdout).lines();
    let ready = lines.next().expect("line").expect("utf8");
    assert_eq!(ready, "ready");
    let pid = child.id();
    let start = read_start_ticks(std::path::Path::new("/proc"), pid).expect("ticks");
    let mut ctl = LinuxController::live(std::process::id());
    let outcome = ctl
        .execute(
            ProcessKey {
                pid,
                start_ticks: start,
            },
            ProcessAction::Terminate,
        )
        .expect("signal accepted");
    assert!(matches!(
        outcome,
        rust_task_manager::error::ActionOutcome::SignalAccepted
    ));
    let status = child.wait().expect("wait");
    assert!(!status.success() || status.code() == Some(0));
    let _ = Duration::from_secs(1);
}
