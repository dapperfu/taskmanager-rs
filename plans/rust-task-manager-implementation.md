# Rust Task Manager implementation

The workspace is `/projects/tasknmanager-rs`: Cursor rules and `plans/chatgpt_rust-task-manager-cursor-plan.md` only. There is no `Cargo.toml`, `src/`, `reqs/`, or root `LICENSE`. This is not a certification project, so commits use `.cursor/rules/git/commit-format.mdc` once `reqs/` exists (`Requirements:` line). Packaging filenames follow `.cursor/rules/packaging.mdc`.

## Decisions

- Product binary and Debian package name: `rust-task-manager` (explicit in the spec). The directory stays `tasknmanager-rs`.
- One library-plus-binary crate. `src/lib.rs` holds collectors, model, and UI so tests do not need the GUI event loop. Workload helpers live under `tests/helpers/` and are launched only by tests.
- Requirements source of truth: StrictDoc under `reqs/sss/`, `reqs/tp/`, and `reqs/td/`, UIDs `SSS001`–`SSS035` (one per TM-001–TM-035, statement text copied from the spec, TITLE naming the TM id) and test UIDs `TD001`–`TD082`. `docs/traceability.md` maps TM/T ids to UID, source symbol, and result (`NOT RUN` until a test is actually executed). Do not rewrite a numbered UID; a later change is a new UID.
- Syscalls: `rustix` for `pidfd_open` and `pidfd_send_signal`, owned descriptors, no `kill` fallback. `sysinfo` only where its semantics match the metric table; raw `/proc` and `/sys` readers own process identity (stat field 22) and counter deltas.
- GUI: eframe + egui + egui_extras + egui_plot, glow/OpenGL, pinned compatible set in `Cargo.lock`, `rust-toolchain.toml` on stable. Sampling never runs inside `App::update`.
- License text: copy the existing MIT notice in `.cursor/rules/LICENSE` (copyright dapperfu) to the project `LICENSE` and Debian copyright. Do not invent a different owner. If that copyright is wrong, stop before `make deb`.
- v1 excludes affinity, priority, GPU, temperatures, per-process FDs, systemd, autostart, and CSV export.
- Host package install, purge, and real Cinnamon/GNOME sessions are not run with sudo on this machine. Those tests stay `BLOCKED` until a disposable VM or a real desktop session is available. Fixture, unit, and egui harness tests are the gate on this host.

## Architecture

Immutable `Arc` snapshots carry a sequence number, monotonic timestamp, sample duration, and per-component health. The GUI keeps the latest snapshot only. Action commands use a bounded queue that returns busy when full. Pause stops periodic samples; resume reseeds deltas. Mount capacity for remote and pseudo filesystems is off by default and runs in a bounded helper that the GUI does not join synchronously on shutdown.

`ProcessKey` is PID plus raw start ticks. Actions re-read start ticks after `pidfd_open` and send only via `pidfd_send_signal`. PID 0, PID 1, self, and known ancestors are rejected before any syscall.

## Phase order

1. **Build gate.** Copy this plan to `plans/rust-task-manager-implementation.md` and commit that file before any `cargo`, `rustc`, or `make` build. Phase 0 and later stay blocked until that commit exists. No compile, lockfile generation, or package build runs in the same step as creating the plan file.
2. Phase 0: `reqs/` StrictDoc documents for every TM and T id, `docs/traceability.md` with `NOT RUN`, toolchain, locked empty egui window, Makefile `build` and `check`, root `LICENSE` and `README.md`. `make strictdoc-validate` before those commits.
3. Phase 1: model (`Sample`, `ProcessKey`, snapshot, history bounds), `Collector` and `ProcessController` traits, fake backends, injected clock, `/proc` stat parser tests T-002 and T-026 and T-079.
4. Phase 2: CPU, memory, and process collectors plus delta math. Fixture exact values from section 6 (150 ticks / 1 s / 100 Hz = 150% per core, 37.5% on four CPUs; 8 GiB total and 3 GiB available = 5 GiB used).
5. Phase 3: disk, network, mounts, system info, scheduler (no overlap, no catch-up), histories capped at 120 s and 481 points.
6. Phase 4–5: tabs, virtualized table, sort/filter/tree, selection by `ProcessKey`, charts, settings, shortcuts. Tests drive a fake snapshot, not live `/proc`.
7. Phase 6: pidfd controller and confirmation dialog. Mock races T-044–T-047. Live signals only against test-owned children with handshake, timeout, and `wait`.
8. Phase 7: CLI (`--help`, `--version`, `--refresh-ms`, `--reset-config`, `--no-save-config`), XDG settings, desktop file, icon, `packaging/build-deb.sh`, `make deb` using `dpkg-deb --root-owner-group` and `dpkg-shlibdeps`. Filename: `rust-task-manager[-<exact-tag>]~git<UTC-date>.<12-hex>[.dirty].deb`.
9. Phase 8–9: run the automated matrix, write `docs/verification-report.md` with PASS, FAIL, BLOCKED, NOT RUN, or SKIP. Do not mark a test passed because the source exists. No release tag in this work.

## Verification that must stay honest

- `make test`: `cargo test --locked` excluding live tests.
- `make test-live` and `make test-gui`: separate, with timeouts.
- `make test-package`: static `dpkg-deb` and lintian inspection here; apt install/upgrade/remove/purge recorded `BLOCKED` without a VM.
- T-059 and T-060 recorded `BLOCKED` or `NOT RUN` unless a real X11 and native Wayland session is present. Xvfb smoke does not replace them.
- Resource numbers in section 10 stay provisional until measured. Do not lower a limit to obtain a pass.
