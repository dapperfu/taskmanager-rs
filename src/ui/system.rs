//! System tab lines.
//! Implements: SSS017

use crate::model::snapshot::SystemInfo;

pub fn lines(info: &SystemInfo) -> Vec<String> {
    vec![
        format!("hostname {}", info.hostname.display()),
        format!("distro {}", info.distro.display()),
        format!("kernel {}", info.kernel.display()),
        format!(
            "uptime {}",
            match &info.uptime {
                crate::model::process::Sample::Known(d) => format!("{} s", d.as_secs()),
                crate::model::process::Sample::Unknown(r) => format!("? ({r})"),
            }
        ),
        format!("logical cpus {}", info.logical_cpus.display()),
    ]
}
