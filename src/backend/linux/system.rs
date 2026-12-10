//! Host identity from proc and sys files under a fixture root, with live fallbacks.
//! Implements: SSS017

use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::error::UnavailableReason;
use crate::model::process::Sample;
use crate::model::snapshot::SystemInfo;

use super::cpu::online_logical_cpus;

pub fn read_system(proc_root: &Path, sys_root: &Path, etc_root: &Path) -> SystemInfo {
    SystemInfo {
        hostname: match read_line(&proc_root.join("sys/kernel/hostname")) {
            Sample::Unknown(_) => match sysinfo::System::host_name() {
                Some(name) => Sample::Known(name),
                None => Sample::Unknown(UnavailableReason::NotFound),
            },
            other => other,
        },
        distro: read_os_release(&etc_root.join("os-release")),
        kernel: read_line(&proc_root.join("sys/kernel/osrelease")),
        uptime: read_uptime(&proc_root.join("uptime")),
        logical_cpus: match online_logical_cpus(sys_root) {
            Ok(n) => Sample::Known(n),
            Err(r) => Sample::Unknown(r),
        },
        boot_id: read_line(&proc_root.join("sys/kernel/random/boot_id")),
    }
}

fn read_line(path: &Path) -> Sample<String> {
    match fs::read_to_string(path) {
        Ok(t) => Sample::Known(t.trim().to_string()),
        Err(_) => Sample::Unknown(UnavailableReason::NotFound),
    }
}

fn read_uptime(path: &Path) -> Sample<Duration> {
    match fs::read_to_string(path) {
        Ok(t) => {
            let first = t.split_whitespace().next().unwrap_or("");
            match first.parse::<f64>() {
                Ok(secs) if secs.is_finite() && secs >= 0.0 => {
                    Sample::Known(Duration::from_secs_f64(secs))
                }
                _ => Sample::Unknown(UnavailableReason::Malformed),
            }
        }
        Err(_) => Sample::Unknown(UnavailableReason::NotFound),
    }
}

fn read_os_release(path: &Path) -> Sample<String> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return Sample::Unknown(UnavailableReason::NotFound),
    };
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
            return Sample::Known(rest.trim_matches('"').to_string());
        }
    }
    Sample::Unknown(UnavailableReason::Malformed)
}
