//! Process enumeration from a procfs root.
//! Implements: SSS003, SSS004, SSS005

use std::fs;
use std::path::Path;

use crate::error::UnavailableReason;
use crate::model::process::{ProcessInfo, Sample};
use crate::parse::stat::parse_stat;

pub fn list_processes(root: &Path, page_size: u64) -> Vec<ProcessInfo> {
    let proc_dir = root;
    let entries = match fs::read_dir(proc_dir) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let stat_path = entry.path().join("stat");
        let bytes = match fs::read(&stat_path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => continue,
            Err(_) => continue,
        };
        let stat = match parse_stat(&bytes) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let uid = read_uid(&entry.path().join("status"));
        let cmdline = read_cmdline(&entry.path().join("cmdline"));
        let exe = read_exe(&entry.path().join("exe"));
        out.push(ProcessInfo {
            key: stat.key,
            name: stat.name,
            uid: uid.clone(),
            user: match &uid {
                Sample::Known(id) => Sample::Known(id.to_string()),
                Sample::Unknown(r) => Sample::Unknown(r.clone()),
            },
            state: Sample::Known(stat.state),
            cpu_per_core: Sample::Unknown(UnavailableReason::NoBaseline),
            rss_bytes: Sample::Known(stat.rss_pages.saturating_mul(page_size)),
            vms_bytes: Sample::Known(stat.vsize),
            ppid: Sample::Known(stat.ppid),
            threads: Sample::Known(stat.threads),
            cmdline,
            exe,
            utime: stat.utime,
            stime: stat.stime,
        });
    }
    out.sort_by_key(|p| p.key.pid);
    out
}

fn read_uid(path: &Path) -> Sample<u32> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            return Sample::Unknown(UnavailableReason::Permission);
        }
        Err(_) => return Sample::Unknown(UnavailableReason::NotFound),
    };
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            if let Some(tok) = rest.split_whitespace().next() {
                if let Ok(v) = tok.parse() {
                    return Sample::Known(v);
                }
            }
        }
    }
    Sample::Unknown(UnavailableReason::Malformed)
}

fn read_cmdline(path: &Path) -> Sample<String> {
    match fs::read(path) {
        Ok(bytes) => {
            let mut s = String::from_utf8_lossy(&bytes).replace('\0', " ");
            s.truncate(4096);
            let s: String = s
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect();
            Sample::Known(s.trim().to_string())
        }
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            Sample::Unknown(UnavailableReason::Permission)
        }
        Err(_) => Sample::Unknown(UnavailableReason::NotFound),
    }
}

fn read_exe(path: &Path) -> Sample<String> {
    match fs::read_link(path) {
        Ok(p) => Sample::Known(p.to_string_lossy().into_owned()),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            Sample::Unknown(UnavailableReason::Permission)
        }
        Err(_) => Sample::Unknown(UnavailableReason::NotFound),
    }
}

pub fn read_start_ticks(root: &Path, pid: u32) -> Result<u64, UnavailableReason> {
    let bytes = fs::read(root.join(pid.to_string()).join("stat")).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            UnavailableReason::NotFound
        } else if e.kind() == std::io::ErrorKind::PermissionDenied {
            UnavailableReason::Permission
        } else {
            UnavailableReason::Other("stat".into())
        }
    })?;
    Ok(parse_stat(&bytes)?.start_ticks)
}
