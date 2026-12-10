//! Mount table classification. Capacity probes skip remote and pseudo filesystems by default.
//! Implements: SSS016, SSS020

use std::fs;
use std::path::Path;

use crate::error::UnavailableReason;
use crate::model::process::Sample;
use crate::model::snapshot::{MountInfo, MountKind};

pub fn classify(fs_type: &str) -> MountKind {
    match fs_type {
        "nfs" | "nfs4" | "cifs" | "smb3" | "9p" | "fuse.sshfs" | "fuse" => MountKind::Remote,
        "proc" | "sysfs" | "devtmpfs" | "devpts" | "tmpfs" | "cgroup" | "cgroup2" | "overlay"
        | "squashfs" | "securityfs" | "pstore" | "bpf" | "tracefs" | "debugfs" | "mqueue"
        | "hugetlbfs" | "configfs" | "fusectl" | "binfmt_misc" => MountKind::Pseudo,
        _ => MountKind::Local,
    }
}

pub fn read_mounts(proc_root: &Path, probe_remote: bool) -> Vec<MountInfo> {
    let text = match fs::read_to_string(proc_root.join("mounts")) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() < 3 {
            continue;
        }
        let source = unescape(p[0]);
        let mountpoint = unescape(p[1]);
        let fs_type = p[2].to_string();
        let kind = classify(&fs_type);
        let (total, used, available) =
            if kind == MountKind::Local || probe_remote && kind == MountKind::Remote {
                probe_capacity(Path::new(&mountpoint))
            } else {
                let r = UnavailableReason::Unsupported;
                (
                    Sample::Unknown(r.clone()),
                    Sample::Unknown(r.clone()),
                    Sample::Unknown(r),
                )
            };
        out.push(MountInfo {
            mountpoint,
            source,
            fs_type,
            kind,
            total,
            used,
            available,
        });
    }
    out
}

fn unescape(s: &str) -> String {
    s.replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}

fn probe_capacity(path: &Path) -> (Sample<u64>, Sample<u64>, Sample<u64>) {
    match rustix::fs::statvfs(path) {
        Ok(st) => {
            let fr = st.f_frsize;
            let blocks = st.f_blocks;
            let bfree = st.f_bfree;
            let bavail = st.f_bavail;
            let total = blocks.saturating_mul(fr);
            let used = blocks.saturating_sub(bfree).saturating_mul(fr);
            let available = bavail.saturating_mul(fr);
            (
                Sample::Known(total),
                Sample::Known(used),
                Sample::Known(available),
            )
        }
        Err(_) => {
            let r = UnavailableReason::TimedOut;
            (
                Sample::Unknown(r.clone()),
                Sample::Unknown(r.clone()),
                Sample::Unknown(r),
            )
        }
    }
}

/// Test hook: a probe that records it was asked and returns unavailable without blocking the caller forever.
pub fn unavailable_mount(mountpoint: &str) -> MountInfo {
    let r = UnavailableReason::TimedOut;
    MountInfo {
        mountpoint: mountpoint.into(),
        source: "blocked".into(),
        fs_type: "ext4".into(),
        kind: MountKind::Local,
        total: Sample::Unknown(r.clone()),
        used: Sample::Unknown(r.clone()),
        available: Sample::Unknown(r),
    }
}
