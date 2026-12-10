# Architecture

The GUI thread in `src/app.rs` and `src/main.rs` reads the latest snapshot. A sampler thread owns the `Collector`. An action thread owns the `ProcessController`.

Process identity is `ProcessKey` (PID and start ticks from `/proc/PID/stat` field 22). Actions use `pidfd_open` and `pidfd_send_signal` in `src/backend/linux/pidfd.rs`. There is no `kill` fallback.

Histories keep at most 481 points and 120 seconds (`src/model/history.rs`). Remote and pseudo mount capacity probes are skipped unless explicitly requested.

`sysinfo` supplies a hostname fallback when `/proc/sys/kernel/hostname` cannot be read. CPU, memory, disk, and network rates come from procfs counter deltas in `src/model/metrics.rs`.
