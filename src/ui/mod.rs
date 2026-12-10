//! Immediate-mode views. Sampling does not happen here.
//! Implements: SSS001, SSS020, SSS027
pub mod details;
pub mod dialogs;
pub mod filesystems;
pub mod performance;
pub mod processes;
pub mod settings;
pub mod state;
pub mod system;

use crate::model::process::Sample;
use crate::model::snapshot::SystemSnapshot;

pub fn summary_line(snap: &SystemSnapshot) -> String {
    let cpu = match &snap.cpu_total {
        Sample::Known(v) => format!("{v:.0}%"),
        Sample::Unknown(_) => "?".into(),
    };
    let ram = match (&snap.memory.used, &snap.memory.total) {
        (Sample::Known(u), Sample::Known(t)) => format!("{} / {}", fmt_bytes(*u), fmt_bytes(*t)),
        _ => "?".into(),
    };
    let swap = match &snap.memory.swap_total {
        Sample::Known(0) => "no swap".into(),
        Sample::Known(t) => match &snap.memory.swap_used {
            Sample::Known(u) => format!("{:.0}%", 100.0 * (*u as f64) / (*t as f64)),
            Sample::Unknown(_) => "?".into(),
        },
        Sample::Unknown(_) => "?".into(),
    };
    format!(
        "CPU {cpu}   RAM {ram}   Swap {swap}   Processes {}   {}",
        snap.processes.len(),
        snap.cpu_convention.label()
    )
}

pub fn fmt_bytes(n: u64) -> String {
    const K: f64 = 1024.0;
    let n = n as f64;
    if n >= K * K * K {
        format!("{:.1} GiB", n / (K * K * K))
    } else if n >= K * K {
        format!("{:.1} MiB", n / (K * K))
    } else if n >= K {
        format!("{:.1} KiB", n / K)
    } else {
        format!("{n:.0} B")
    }
}
