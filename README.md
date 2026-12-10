# Quick and dirty tool development with agentic coding

An agent can draft a useful tool in one sitting. Keep the tool small. Keep the engineering record intact: a plan committed before the build, a stable ID for each behavior, a history you can revert one change at a time, and a test result written down only after a test process runs.

This repository is that approach applied to a native Linux process and resource monitor. The binary is `rust-task-manager`. The directory name is `tasknmanager-rs`. The plans are in [plans/](plans/).

## Keep the tool cheap

A quick tool is one crate, a Makefile of the commands you actually type, and a scope written down before the second feature appears.

`rust-task-manager` is a library plus one binary. Tests exercise the collectors and the model without the GUI event loop. Version 1 has six views: processes, performance, details, filesystems, system, and settings. The [implementation plan](plans/rust-task-manager-implementation.md) names the backlog so later features stay out of the first build.

Sampling produces an immutable snapshot. The window draws the latest snapshot and does its sampling on a worker. Process actions travel on a bounded queue. A fake backend and fixture files cover the cases that must be exact. Live `/proc` tests, a real desktop session, and installing the `.deb` are separate Make targets. A check that cannot run on this machine is `BLOCKED`. A number that has not been measured stays provisional.

## Keep the engineering

The agent is fast at producing files. The plan is the order it is allowed to produce them in.

1. **Plan first.** Save the plan under [plans/](plans/) and commit that file before the first `cargo`, `rustc`, or `make` invocation. [plans/rust-task-manager-implementation.md](plans/rust-task-manager-implementation.md) is the gate for this tool: decisions, architecture, and phase order. [plans/chatgpt_rust-task-manager-cursor-plan.md](plans/chatgpt_rust-task-manager-cursor-plan.md) is the baseline it executes: requirements, the window, the metric oracles, the process-control contract, and the verification matrix. Section 8 of that baseline is the phase table, from a locked toolchain through a verification report.

2. **Name the behavior before the code.** Each requirement has a stable ID (`TM-001` through `TM-035`, StrictDoc `SSS001` through `SSS035`). Tests have their own IDs. A later change gets a new ID. [docs/traceability.md](docs/traceability.md) maps each requirement to the source, the tests, and the result.

3. **Commit in slices a person can revert.** One file per commit, unless two files have to change together to build. The message states what changed, lists the requirement IDs that commit actually specifies, implements, or verifies, and records the prompt that produced the change. When a plan checklist item is finished, the checkoff is in that same commit.

4. **Record a result only after a run.** `NOT RUN` means the source may already exist and the test process has not been executed for the report. A successful compile records a compile.

5. **Be strict on the part that can hurt a process.** Identity is a PID plus the kernel start-time ticks. A signal goes out through an owned pidfd after those ticks are read again. PID 0, PID 1, this process, and known ancestors are refused before the syscall. The contract is section 7 of the [product plan](plans/chatgpt_rust-task-manager-cursor-plan.md).

Standing constraints for every session live in `.cursor/rules/`: where a plan file goes, how a commit is cut, how Rust is written, and which commands are off limits.

## Working a change

1. Read the active file in [plans/](plans/).
2. For new work, add a plan file and commit it before building.
3. Extend the requirement, then the code, then the test that fails if the behavior is wrong.
4. Run that test. Update the result column from that run.
5. Commit. Check off the plan item in the commit that finishes it.

## Plans

| Document | What it decides |
|---|---|
| [plans/](plans/) | Every plan in this repository. The directory is tracked. New work is a new file here. |
| [Product and test baseline](plans/chatgpt_rust-task-manager-cursor-plan.md) | `TM-001`–`TM-035`, window layout, architecture, verification matrix, Debian package. |
| [Implementation plan](plans/rust-task-manager-implementation.md) | Crate layout, license, phase order, and the rule that this file is committed before any build. |

## Build

```bash
make build
make test
make check
make deb
```

`make test` runs the locked suite and skips live tests. `make test-live` runs the live Linux workloads. `make test-gui` runs the GUI harness. `make test-package` inspects the package. Installing or removing the `.deb` needs a disposable VM.

## Run

```bash
rust-task-manager --help
rust-task-manager --version
rust-task-manager --refresh-ms 1000
rust-task-manager --no-save-config
rust-task-manager --reset-config
```

Settings are stored in `$XDG_CONFIG_HOME/rust-task-manager/config.toml` (mode `0600` when the platform allows it). A malformed file is left in place and defaults are used.

Ctrl+F focuses search on the process tab. F5 refreshes once. Escape cancels a confirmation.

Process CPU uses the per-core convention: one fully busy logical CPU is 100%. The status line names the convention. Each signal is a separate confirmed action, sent with `pidfd_send_signal`.

The program makes no outbound connection for monitoring. It does not log command lines. Copying details happens from the Copy details button.

## License

MIT. Copyright (c) 2025 dapperfu (+++ATH0). See `LICENSE`.
