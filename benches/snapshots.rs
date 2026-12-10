use criterion::{criterion_group, criterion_main, Criterion};
use rust_task_manager::model::process::{
    ProcState, ProcessInfo, ProcessKey, Sample, SortColumn, SortDir,
};
use rust_task_manager::ui::state::sort_rows;

fn bench_sort(c: &mut Criterion) {
    let mut rows: Vec<ProcessInfo> = (0..10_000)
        .map(|i| ProcessInfo {
            key: ProcessKey {
                pid: i,
                start_ticks: 1,
            },
            name: format!("p{i}"),
            uid: Sample::Known(1),
            user: Sample::Known("1".into()),
            state: Sample::Known(ProcState::Sleeping),
            cpu_per_core: Sample::Known((i % 100) as f64),
            rss_bytes: Sample::Known(i as u64 * 10),
            vms_bytes: Sample::Known(i as u64 * 20),
            ppid: Sample::Known(1),
            threads: Sample::Known(1),
            cmdline: Sample::Known(format!("cmd {i}")),
            exe: Sample::Known("/bin/true".into()),
            utime: 0,
            stime: 0,
        })
        .collect();
    c.bench_function("sort 10k", |b| {
        b.iter(|| sort_rows(&mut rows, SortColumn::Cpu, SortDir::Desc))
    });
}

criterion_group!(benches, bench_sort);
criterion_main!(benches);
