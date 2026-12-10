//! Filesystem rows.
//! Implements: SSS016

use crate::model::snapshot::{MountInfo, MountKind};

pub fn kind_label(kind: MountKind) -> &'static str {
    match kind {
        MountKind::Local => "local",
        MountKind::Remote => "remote",
        MountKind::Pseudo => "pseudo",
    }
}

pub fn mount_line(m: &MountInfo) -> String {
    format!(
        "{} {} {} {} {} {}",
        m.mountpoint,
        m.source,
        m.fs_type,
        kind_label(m.kind),
        m.used.display(),
        m.available.display()
    )
}
