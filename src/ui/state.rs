//! Table sort, filter, tree and selection. Unknown values sort after known values.
//! Implements: SSS006, SSS007, SSS008, SSS009, SSS024, SSS027

use std::collections::{HashMap, HashSet};

use crate::model::process::{ProcessAction, ProcessInfo, ProcessKey, Sample, SortColumn, SortDir};
use crate::model::snapshot::SystemSnapshot;

#[derive(Debug, Clone)]
pub struct ViewState {
    pub query: String,
    pub current_user_only: bool,
    pub current_uid: u32,
    pub tree: bool,
    pub sort_col: SortColumn,
    pub sort_dir: SortDir,
    pub selected: Option<ProcessKey>,
    pub pending: Option<PendingAction>,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            query: String::new(),
            current_user_only: false,
            current_uid: 0,
            tree: false,
            sort_col: SortColumn::Cpu,
            sort_dir: SortDir::Desc,
            selected: None,
            pending: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingAction {
    pub key: ProcessKey,
    pub action: ProcessAction,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub key: ProcessKey,
    pub children: Vec<ProcessKey>,
    pub depth: u32,
}

pub fn filter_rows(rows: &[ProcessInfo], view: &ViewState) -> Vec<ProcessInfo> {
    let q = view.query.trim().to_ascii_lowercase();
    rows.iter()
        .filter(|row| {
            if view.current_user_only {
                match &row.uid {
                    Sample::Known(uid) if *uid == view.current_uid => {}
                    _ => return false,
                }
            }
            if q.is_empty() {
                return true;
            }
            if let Ok(pid) = q.parse::<u32>() {
                if q.chars().all(|c| c.is_ascii_digit()) {
                    return row.key.pid == pid;
                }
            }
            let user = match &row.user {
                Sample::Known(u) => u.to_ascii_lowercase(),
                Sample::Unknown(_) => String::new(),
            };
            let cmd = match &row.cmdline {
                Sample::Known(c) => c.to_ascii_lowercase(),
                Sample::Unknown(_) => String::new(),
            };
            row.name.to_ascii_lowercase().contains(&q) || user.contains(&q) || cmd.contains(&q)
        })
        .cloned()
        .collect()
}

pub fn sort_rows(rows: &mut [ProcessInfo], col: SortColumn, dir: SortDir) {
    rows.sort_by(|a, b| {
        let ord = cmp_col(a, b, col, dir);
        ord.then_with(|| a.key.pid.cmp(&b.key.pid))
            .then_with(|| a.key.start_ticks.cmp(&b.key.start_ticks))
    });
}

fn cmp_col(a: &ProcessInfo, b: &ProcessInfo, col: SortColumn, dir: SortDir) -> std::cmp::Ordering {
    let directed = |ord: std::cmp::Ordering| match dir {
        SortDir::Asc => ord,
        SortDir::Desc => ord.reverse(),
    };
    match col {
        SortColumn::Name => directed(a.name.cmp(&b.name)),
        SortColumn::Pid => directed(a.key.pid.cmp(&b.key.pid)),
        SortColumn::User => cmp_sample_str(&a.user, &b.user, dir),
        SortColumn::State => directed(a.state.display().cmp(&b.state.display())),
        SortColumn::Cpu => cmp_sample_f64(&a.cpu_per_core, &b.cpu_per_core, dir),
        SortColumn::Rss => cmp_sample_u64(&a.rss_bytes, &b.rss_bytes, dir),
        SortColumn::Threads => {
            cmp_sample_u64(&a.threads.clone().map_u(), &b.threads.clone().map_u(), dir)
        }
    }
}

trait MapU {
    fn map_u(self) -> Sample<u64>;
}
impl MapU for Sample<u32> {
    fn map_u(self) -> Sample<u64> {
        match self {
            Sample::Known(v) => Sample::Known(u64::from(v)),
            Sample::Unknown(r) => Sample::Unknown(r),
        }
    }
}

fn orient(ord: std::cmp::Ordering, dir: SortDir) -> std::cmp::Ordering {
    match dir {
        SortDir::Asc => ord,
        SortDir::Desc => ord.reverse(),
    }
}

/// Unknown values stay after known values in both directions.
fn cmp_sample_u64(a: &Sample<u64>, b: &Sample<u64>, dir: SortDir) -> std::cmp::Ordering {
    match (a, b) {
        (Sample::Known(x), Sample::Known(y)) => orient(x.cmp(y), dir),
        (Sample::Known(_), Sample::Unknown(_)) => std::cmp::Ordering::Less,
        (Sample::Unknown(_), Sample::Known(_)) => std::cmp::Ordering::Greater,
        (Sample::Unknown(_), Sample::Unknown(_)) => std::cmp::Ordering::Equal,
    }
}

fn cmp_sample_f64(a: &Sample<f64>, b: &Sample<f64>, dir: SortDir) -> std::cmp::Ordering {
    match (a, b) {
        (Sample::Known(x), Sample::Known(y)) => {
            orient(x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal), dir)
        }
        (Sample::Known(_), Sample::Unknown(_)) => std::cmp::Ordering::Less,
        (Sample::Unknown(_), Sample::Known(_)) => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    }
}

fn cmp_sample_str(a: &Sample<String>, b: &Sample<String>, dir: SortDir) -> std::cmp::Ordering {
    match (a, b) {
        (Sample::Known(x), Sample::Known(y)) => orient(x.cmp(y), dir),
        (Sample::Known(_), Sample::Unknown(_)) => std::cmp::Ordering::Less,
        (Sample::Unknown(_), Sample::Known(_)) => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    }
}

pub fn reconcile_selection(view: &mut ViewState, snap: &SystemSnapshot) {
    if let Some(key) = view.selected {
        if !snap.processes.iter().any(|p| p.key == key) {
            view.selected = None;
            view.pending = None;
        }
    }
    if let Some(pending) = &view.pending {
        if !snap.processes.iter().any(|p| p.key == pending.key) {
            view.pending = None;
        }
    }
}

pub fn selection_visible(view: &ViewState, visible: &[ProcessInfo]) -> bool {
    view.selected
        .is_some_and(|k| visible.iter().any(|p| p.key == k))
}

pub fn build_tree(rows: &[ProcessInfo]) -> Vec<TreeNode> {
    let by_pid: HashMap<u32, ProcessKey> = rows.iter().map(|p| (p.key.pid, p.key)).collect();
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut roots = Vec::new();
    for row in rows {
        let ppid = match row.ppid {
            Sample::Known(p) => p,
            Sample::Unknown(_) => {
                roots.push(row.key.pid);
                continue;
            }
        };
        if ppid == row.key.pid || !by_pid.contains_key(&ppid) {
            roots.push(row.key.pid);
        } else {
            children.entry(ppid).or_default().push(row.key.pid);
        }
    }
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    fn walk(
        pid: u32,
        depth: u32,
        by_pid: &HashMap<u32, ProcessKey>,
        children: &HashMap<u32, Vec<u32>>,
        seen: &mut HashSet<u32>,
        out: &mut Vec<TreeNode>,
    ) {
        if !seen.insert(pid) || depth > 64 {
            return;
        }
        let Some(key) = by_pid.get(&pid).copied() else {
            return;
        };
        let kids = children.get(&pid).cloned().unwrap_or_default();
        out.push(TreeNode {
            key,
            children: kids.iter().filter_map(|c| by_pid.get(c).copied()).collect(),
            depth,
        });
        for child in kids {
            walk(child, depth + 1, by_pid, children, seen, out);
        }
    }
    for root in roots {
        walk(root, 0, &by_pid, &children, &mut seen, &mut out);
    }
    out
}

pub fn bound_text(input: &str, max: usize) -> String {
    let mut out = String::new();
    for ch in input.chars().take(max) {
        if ch.is_control() {
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn request_action(view: &mut ViewState, row: &ProcessInfo, action: ProcessAction) {
    if action.needs_confirmation() {
        view.pending = Some(PendingAction {
            key: row.key,
            action,
            name: row.name.clone(),
        });
    }
}

pub fn cancel_pending(view: &mut ViewState) {
    view.pending = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::UnavailableReason;
    use crate::model::process::ProcState;

    fn row(pid: u32, name: &str, cpu: Sample<f64>, rss: u64, uid: Sample<u32>) -> ProcessInfo {
        ProcessInfo {
            key: ProcessKey {
                pid,
                start_ticks: 1,
            },
            name: name.into(),
            uid: uid.clone(),
            user: match uid {
                Sample::Known(u) => Sample::Known(u.to_string()),
                Sample::Unknown(r) => Sample::Unknown(r),
            },
            state: Sample::Known(ProcState::Sleeping),
            cpu_per_core: cpu,
            rss_bytes: Sample::Known(rss),
            vms_bytes: Sample::Known(rss),
            ppid: Sample::Known(1),
            threads: Sample::Known(1),
            cmdline: Sample::Known(name.into()),
            exe: Sample::Known(name.into()),
            utime: 0,
            stime: 0,
        }
    }

    #[test]
    fn numeric_sort_not_lexicographic() {
        // T-005
        let mut rows = vec![
            row(10, "b", Sample::Known(2.0), 20, Sample::Known(1)),
            row(2, "a", Sample::Known(9.0), 3, Sample::Known(1)),
            row(
                3,
                "c",
                Sample::Unknown(UnavailableReason::NoBaseline),
                100,
                Sample::Known(1),
            ),
        ];
        sort_rows(&mut rows, SortColumn::Cpu, SortDir::Desc);
        assert_eq!(rows[0].key.pid, 2);
        assert_eq!(rows[1].key.pid, 10);
        assert!(matches!(rows[2].cpu_per_core, Sample::Unknown(_)));
        sort_rows(&mut rows, SortColumn::Rss, SortDir::Asc);
        assert_eq!(rows[0].rss_bytes, Sample::Known(3));
        sort_rows(&mut rows, SortColumn::Pid, SortDir::Asc);
        assert_eq!(rows[0].key.pid, 2);
    }

    #[test]
    fn filter_text_and_pid() {
        // T-006
        let rows = vec![
            row(10, "FireFox", Sample::Known(1.0), 1, Sample::Known(1)),
            row(11, "other", Sample::Known(1.0), 1, Sample::Known(2)),
        ];
        let view = ViewState {
            query: "fire".into(),
            ..ViewState::default()
        };
        assert_eq!(filter_rows(&rows, &view).len(), 1);
        let view = ViewState {
            query: "10".into(),
            ..ViewState::default()
        };
        assert_eq!(filter_rows(&rows, &view)[0].key.pid, 10);
        let view = ViewState::default();
        assert_eq!(filter_rows(&rows, &view).len(), 2);
    }

    #[test]
    fn current_user_not_guessed() {
        // T-007
        let rows = vec![
            row(1, "a", Sample::Known(1.0), 1, Sample::Known(5)),
            row(
                2,
                "b",
                Sample::Known(1.0),
                1,
                Sample::Unknown(UnavailableReason::Permission),
            ),
        ];
        let view = ViewState {
            current_user_only: true,
            current_uid: 5,
            ..ViewState::default()
        };
        let got = filter_rows(&rows, &view);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].key.pid, 1);
    }

    #[test]
    fn tree_cycles_and_orphans() {
        // T-008
        let mut a = row(2, "a", Sample::Known(1.0), 1, Sample::Known(1));
        a.ppid = Sample::Known(2);
        let mut b = row(3, "b", Sample::Known(1.0), 1, Sample::Known(1));
        b.ppid = Sample::Known(4);
        let mut c = row(4, "c", Sample::Known(1.0), 1, Sample::Known(1));
        c.ppid = Sample::Known(3);
        let nodes = build_tree(&[a, b, c]);
        assert!(nodes.len() <= 3);
        assert!(nodes.iter().any(|n| n.depth == 0));
    }

    #[test]
    fn selection_clears_and_hidden_not_actionable() {
        // T-009
        let mut view = ViewState::default();
        let key = ProcessKey {
            pid: 5,
            start_ticks: 1,
        };
        view.selected = Some(key);
        let mut snap = crate::backend::fake::empty_snapshot(1);
        reconcile_selection(&mut view, &snap);
        assert!(view.selected.is_none());
        snap.processes
            .push(row(5, "x", Sample::Known(1.0), 1, Sample::Known(1)));
        view.selected = Some(key);
        let visible = filter_rows(&snap.processes, &view);
        assert!(selection_visible(&view, &visible));
        view.query = "nope".into();
        let visible = filter_rows(&snap.processes, &view);
        assert!(!selection_visible(&view, &visible));
    }

    #[test]
    fn bound_controls() {
        // T-027
        let s = bound_text("a\nb\u{1}c", 100);
        assert!(!s.contains('\n'));
        assert_eq!(bound_text(&"x".repeat(5000), 64).chars().count(), 64);
    }

    #[test]
    fn confirm_cancel_does_not_keep_action() {
        // T-040
        let mut view = ViewState::default();
        let r = row(4, "p", Sample::Known(1.0), 1, Sample::Known(1));
        request_action(&mut view, &r, ProcessAction::Terminate);
        assert!(view.pending.is_some());
        cancel_pending(&mut view);
        assert!(view.pending.is_none());
    }

    #[test]
    fn dialog_does_not_retarget() {
        // T-050
        let mut view = ViewState::default();
        let r = row(4, "p", Sample::Known(1.0), 1, Sample::Known(1));
        request_action(&mut view, &r, ProcessAction::ForceKill);
        let frozen = view.pending.clone().unwrap();
        let mut snap = crate::backend::fake::empty_snapshot(2);
        let mut other = row(4, "other", Sample::Known(1.0), 1, Sample::Known(1));
        other.key.start_ticks = 99;
        snap.processes.push(other);
        reconcile_selection(&mut view, &snap);
        assert!(view.pending.is_none());
        assert_eq!(frozen.key.start_ticks, 1);
    }
}
