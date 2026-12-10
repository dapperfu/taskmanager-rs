# Traceability

Results below match `docs/verification-report.md` for this run. `NOT RUN` means that test was not executed. `BLOCKED` means the environment cannot host it.

| TM | UID | Implementation | Tests | Result |
|---|---|---|---|---|
| TM-001 | SSS001 | `src/main.rs` `run` | T-053 | NOT RUN |
| TM-002 | SSS002 | `src/app.rs` native options | T-053 T-059 T-060 | NOT RUN |
| TM-003 | SSS003 | `backend/linux/processes.rs` | T-001 T-003 T-025 | NOT RUN |
| TM-004 | SSS004 | `model/process.rs` `ProcessKey` | T-001 T-002 T-004 | NOT RUN |
| TM-005 | SSS005 | `ui/processes.rs` | T-002 T-005 T-015 T-027 | NOT RUN |
| TM-006 | SSS006 | `ui/state.rs` `sort_rows` | T-005 | NOT RUN |
| TM-007 | SSS007 | `ui/state.rs` `filter_rows` | T-006 | NOT RUN |
| TM-008 | SSS008 | `ui/state.rs` `build_tree` | T-007 T-008 | NOT RUN |
| TM-009 | SSS009 | `ui/state.rs` `reconcile_selection` | T-004 T-009 T-050 | NOT RUN |
| TM-010 | SSS010 | `ui/details.rs` | T-010 | NOT RUN |
| TM-011 | SSS011 | `sampler/deltas.rs` | T-011 T-013 T-014 T-026 | NOT RUN |
| TM-012 | SSS012 | `model/metrics.rs` `normalize_cpu` | T-012 T-014 | NOT RUN |
| TM-013 | SSS013 | `backend/linux/memory.rs` | T-015 T-016 | NOT RUN |
| TM-014 | SSS014 | `backend/linux/disk.rs` `network.rs` | T-017 T-018 T-019 T-020 | NOT RUN |
| TM-015 | SSS015 | `model/history.rs` | T-021 T-057 | NOT RUN |
| TM-016 | SSS016 | `backend/linux/mounts.rs` | T-022 T-023 | NOT RUN |
| TM-017 | SSS017 | `backend/linux/system.rs` | T-024 | NOT RUN |
| TM-018 | SSS018 | `sampler/scheduler.rs` | T-028 T-030 T-075 | NOT RUN |
| TM-019 | SSS019 | `sampler/mod.rs` pause | T-029 | NOT RUN |
| TM-020 | SSS020 | `app.rs` worker threads | T-023 T-031 T-032 T-034 T-061 T-078 | NOT RUN |
| TM-021 | SSS021 | `backend/linux/pidfd.rs` | T-040 T-041 | NOT RUN |
| TM-022 | SSS022 | `model/process.rs` `ProcessAction` | T-040 T-042 T-043 T-052 | NOT RUN |
| TM-023 | SSS023 | `backend/linux/pidfd.rs` | T-044 T-045 T-046 T-047 T-050 T-051 | NOT RUN |
| TM-024 | SSS024 | `backend/linux/pidfd.rs` `protected` | T-048 | NOT RUN |
| TM-025 | SSS025 | `error.rs` | T-003 T-010 T-025 T-026 T-047 T-049 T-052 T-061 T-079 | NOT RUN |
| TM-026 | SSS026 | `config.rs` | T-035 T-036 T-037 T-055 T-082 | NOT RUN |
| TM-027 | SSS027 | `ui/settings.rs` | T-027 T-054 T-055 T-056 T-062 | NOT RUN |
| TM-028 | SSS028 | `model/history.rs` `sampler` | T-021 T-031 T-033 T-034 T-039 T-051 T-076 T-077 T-080 | NOT RUN |
| TM-029 | SSS029 | `cli.rs` | T-038 | NOT RUN |
| TM-030 | SSS030 | `Makefile` | T-063 T-069 T-070 | NOT RUN |
| TM-031 | SSS031 | `packaging/build-deb.sh` | T-063 T-064 T-065 T-066 T-069 T-071 | NOT RUN |
| TM-032 | SSS032 | `packaging/test-deb.sh` | T-067 T-068 | NOT RUN |
| TM-033 | SSS033 | `benches/snapshots.rs` | T-058 T-074 T-075 T-076 T-078 T-080 | NOT RUN |
| TM-034 | SSS034 | no network client in `src/` | T-039 T-062 T-072 T-082 | NOT RUN |
| TM-035 | SSS035 | `tests/` `docs/verification-report.md` | T-073 | NOT RUN |

Test UID `TDnnn` matches `T-nnn`. Desktop and package-lifecycle rows stay `BLOCKED` when no session or disposable VM is available.
