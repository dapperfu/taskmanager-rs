//! Selected process details. Environment variables are not read.
//! Implements: SSS010, SSS034

use crate::model::process::{ProcessInfo, Sample};
use crate::ui::state::bound_text;

pub fn detail_lines(row: &ProcessInfo) -> Vec<String> {
    vec![
        format!("pid {}", row.key.pid),
        format!("start ticks {}", row.key.start_ticks),
        format!("name {}", bound_text(&row.name, 256)),
        format!("user {}", row.user.display()),
        format!("state {}", row.state.display()),
        format!("threads {}", row.threads.display()),
        format!("rss {}", row.rss_bytes.display()),
        format!("virtual {}", row.vms_bytes.display()),
        format!("cpu {}", row.cpu_per_core.display()),
        format!("ppid {}", row.ppid.display()),
        format!(
            "exe {}",
            match &row.exe {
                Sample::Known(s) => bound_text(s, 1024),
                Sample::Unknown(r) => format!("unavailable: {r}"),
            }
        ),
        format!(
            "cmdline {}",
            match &row.cmdline {
                Sample::Known(s) => bound_text(s, 4096),
                Sample::Unknown(r) => format!("unavailable: {r}"),
            }
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::UnavailableReason;
    use crate::model::process::{ProcState, ProcessKey};

    #[test]
    fn partial_details_have_no_env() {
        // T-010
        let row = ProcessInfo {
            key: ProcessKey {
                pid: 8,
                start_ticks: 1,
            },
            name: "child".into(),
            uid: Sample::Known(1),
            user: Sample::Known("1".into()),
            state: Sample::Known(ProcState::Sleeping),
            cpu_per_core: Sample::Unknown(UnavailableReason::NoBaseline),
            rss_bytes: Sample::Known(1),
            vms_bytes: Sample::Known(2),
            ppid: Sample::Known(1),
            threads: Sample::Known(1),
            cmdline: Sample::Unknown(UnavailableReason::Permission),
            exe: Sample::Unknown(UnavailableReason::Permission),
            utime: 0,
            stime: 0,
        };
        let lines = detail_lines(&row);
        assert!(lines.iter().any(|l| l.contains("unavailable")));
        assert!(lines
            .iter()
            .all(|l| !l.to_ascii_lowercase().contains("environ")));
    }
}
