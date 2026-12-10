//! Fixture integration for collectors.
//! Implements: SSS003, SSS013, SSS014, SSS016, SSS017

use std::path::PathBuf;

use rust_task_manager::backend::linux::cpu::{count_cpu_list, read_cpu};
use rust_task_manager::backend::linux::memory::read_memory;
use rust_task_manager::backend::linux::mounts::{classify, read_mounts};
use rust_task_manager::backend::linux::processes::list_processes;
use rust_task_manager::backend::linux::system::read_system;
use rust_task_manager::backend::linux::LinuxCollector;
use rust_task_manager::backend::Collector;
use rust_task_manager::model::process::Sample;
use rust_task_manager::model::snapshot::{MountKind, SampleRequest};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

#[test]
fn fixture_processes_and_memory() {
    let proc_root = root().join("procfs");
    let rows = list_processes(&proc_root, 4096);
    assert!(rows
        .iter()
        .any(|p| p.key.pid == 42 && p.key.start_ticks == 100));
    assert!(rows.iter().any(|p| p.name == "alpha"));
    let mem = read_memory(&proc_root);
    assert_eq!(mem.total, Sample::Known(8 << 30));
    assert_eq!(mem.available, Sample::Known(3 << 30));
    assert_eq!(mem.used, Sample::Known(5 << 30));
    assert_eq!(mem.swap_total, Sample::Known(0));
}

#[test]
fn fixture_mount_kinds_and_system() {
    let base = root();
    let mounts = read_mounts(&base.join("procfs"), false);
    assert!(mounts
        .iter()
        .any(|m| m.kind == MountKind::Pseudo && m.fs_type == "proc"));
    assert!(mounts.iter().any(|m| m.kind == MountKind::Remote));
    assert_eq!(classify("ext4"), MountKind::Local);
    let info = read_system(&base.join("procfs"), &base.join("sys"), &base.join("etc"));
    assert_eq!(info.hostname, Sample::Known("fixture-host".into()));
    assert_eq!(info.kernel, Sample::Known("6.8.0-fixture".into()));
    assert_eq!(info.distro, Sample::Known("Fixture OS".into()));
    assert_eq!(info.logical_cpus, Sample::Known(4));
    assert_eq!(count_cpu_list("0-3"), 4);
    let (cpu, _) = read_cpu(&base.join("procfs")).unwrap();
    assert_eq!(cpu.guest, 40);
    assert_eq!(cpu.total(), 100 + 50 + 800 + 50);
}

#[test]
fn collector_two_passes_cpu_unknown_then_known() {
    let base = root();
    let mut c = LinuxCollector::fixture(base.join("procfs"), base.join("sys"), base.join("etc"));
    let req = SampleRequest {
        root: "fixture".into(),
        include_remote_mounts: false,
        clk_tck: 100,
        elapsed_secs: 1.0,
    };
    let first = c.collect(&req).unwrap();
    let row = first.processes.iter().find(|p| p.key.pid == 42).unwrap();
    assert!(matches!(row.cpu_per_core, Sample::Unknown(_)));
    let second = c.collect(&req).unwrap();
    let row = second.processes.iter().find(|p| p.key.pid == 42).unwrap();
    // Same counters, delta 0 => 0% which is a known rate after a baseline.
    assert_eq!(row.cpu_per_core, Sample::Known(0.0));
    assert!(second.disks.iter().any(|d| d.name == "sda"));
    assert!(second.disks.iter().all(|d| d.name != "sda1"));
    assert!(second.networks.iter().any(|n| n.name == "lo"));
}
