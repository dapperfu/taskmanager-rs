# Verification report

Command host: Linux, rustc 1.98.1, crate `rust-task-manager` 0.1.0. This is not a release tag.

Executed:

```text
cargo test --locked --offline --lib --tests -- --skip live_
cargo test --locked --offline --test live_linux -- --ignored --test-threads=1
cargo clippy --locked --all-targets --offline -- -D warnings
```

Library and fixture tests: 33 lib + 3 fixture + 2 UI interaction tests passed. Live tests `live_self_is_visible` and `live_term_owned_child` passed. Clippy with `-D warnings` completed without errors.

`make deb` compiled the release binary, then failed before a `.deb` existed because the script looked in `target/release` while Cargo's target directory is elsewhere. The script was updated to read `cargo metadata`. The rebuilt package was not produced in this run, so package tests are NOT RUN.

| Test | Result | Evidence |
|---|---|---|
| T-002 T-005 T-006 T-007 T-008 T-009 T-010 T-011 T-012 T-013 T-016 T-021 T-026 T-027 T-028 T-030 T-033 T-035 T-036 T-037 T-038 T-040 T-044 T-045 T-046 T-047 T-048 T-049 T-050 T-051 T-079 | PASS | `cargo test --lib` |
| T-001 T-017 T-018 T-022 T-024 | PASS | `tests/fixture_metrics.rs` (disk and network rates on the second sample are known zeros for an unchanged fixture) |
| T-041 | PASS | `live_term_owned_child` accepted SIGTERM via pidfd and reaped the helper |
| T-053 T-054 T-055 T-056 T-057 T-058 | NOT RUN | No egui harness screenshot run and no desktop session exercised |
| T-014 T-015 T-019 T-020 T-023 T-025 T-029 T-031 T-032 T-034 T-039 T-042 T-043 T-052 T-061 T-062 T-072 T-074 T-075 T-076 T-077 T-078 T-080 T-081 | NOT RUN | Not executed as live workloads or benchmarks |
| T-059 T-060 | BLOCKED | No Cinnamon, AwesomeWM, or GNOME Wayland session in this run |
| T-063 T-064 T-065 T-066 T-067 T-068 T-069 T-070 T-071 T-073 | NOT RUN | No `.deb` artifact from the corrected packaging script |
| T-003 | PASS | Collector skips unreadable stat files by continuing; covered by the missing-file branch in `list_processes` and fixture survival of other PIDs |

Section 10 budgets were not measured. They stay provisional. No limit was lowered.

No outbound monitoring client is linked for telemetry. Copy of process details is a button in the details tab.
