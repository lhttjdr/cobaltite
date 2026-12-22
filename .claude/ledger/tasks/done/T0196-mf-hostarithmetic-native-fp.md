---
id: T0196
title: MF: accept HOSTARITHMETIC and NATIVE-FLOATING-POINT
owner: runtime-engineer
priority: high (downstream production directives, 2026-12-22)
size: S
estimate_h: 1.2
actual_min: 47
progress: 100
started: 2026-12-22 13:57
state: merged
worktree: ../koopa-rs-t0196-mf-hostarith-nfp
branch: t0196-mf-hostarith-nfp
depends: [T0195]
claims: [directive rules for HOSTARITHMETIC/NATIVE-FLOATING-POINT, MAINFRAME_FLOATING_POINT start-up check]
evidence: tasks/T0195-mf-production-directives-support.md (Result table, candidates)
commits: [a867bc0e2]
updated: 2026-12-22
---
## Brief
T0195 candidates A and C: HOSTARITHMETIC (HRCDRHCDIR8C; SE 4.0 SP2 cyadir) results cut as decimals for DISPLAY/COMP-3/COMP-6 targets without ON SIZE ERROR (runtime already does, number.rs:558) — accept and test each target kind; NATIVE-FLOATING-POINT (HRCDRHCDIRBD, HRRTRHRTCF1I) = IEEE, accept; programs compiled with it skip the MAINFRAME_FLOATING_POINT start-up refusal. Anything not exactly covered stays refused with its page. Box down: write code/tests/docs (en/zh/ja, compatibility table), do not build or commit; report "ready for EC2" with exact commands.
## Time
- 2026-12-22 13:57 → 14:23 runtime-engineer (26 min)
- 2026-12-22 14:25 → 14:31 reviewer (6 min)
- 2026-12-22 14:32 → 14:36 runtime-engineer (4 min)
- 2026-12-22 14:43 → 14:54 runtime-engineer (11 min)
## Log
- 2026-12-22 13:57 runtime-engineer: started; read brief, T0195 Result; worktree at bb3aa4898 exists.
- 2026-12-22 14:10 runtime-engineer: contradiction found: NATIVE-FLOATING-POINT default is NATIVE in the Japanese cyadir of SE 4.0 SP2, 5.0, 5.1 (amc), NONATIVE in VC 4.0/6.0/8.0/11.0 ja and ED 3.0 ja. Third party per user (2026-12-22 "查第三方/勘误"): the English originals on docs-be.rocketsoftware.com, SE 5.1 WP2 rhcdirbd.htm, NE 5.1 WP1 rhcdirbd.htm, VC 8.0 en HRCDRHCDIRBD, all say "Default: NONATIVE-FLOATING-POINT" -> the Japanese SE pages are a translation slip (NO dropped); Cobaltite's NONATIVE default (MF_DEFAULTS) stands. 9 pages saved to main reference/ (SHA256 to add to SHA256SUMS in the branch). HCOMCMFLTPS002/007 (ED 11.0) and SE 5.1 WP2 chflpt.htm: NATIVE overrides the variable. Wayback offline again.
- 2026-12-22 14:10 runtime-engineer: design: HOSTARITHMETIC -> Effect::None (run already cuts decimal targets; COMP-6 items refused for MF anyway); NATIVE-FLOATING-POINT -> Settings flag -> ir::Program.native_floating_point -> interp/native skip the MAINFRAME_FLOATING_POINT start-up refusal when every program has it (a mix stays refused). Chose a Settings flag over a new run.* rule key to avoid touching all run files and rule counts. progress 25% (research done, 0/3 code parts).
- 2026-12-22 14:18 runtime-engineer: found that the MF_DEFAULTS arm (options.rs ~3338) precedes the refusal arms, so NONATIVE-FLOATING-POINT would never reset the flag; moved both NATIVE arms above it.
- 2026-12-22 14:23 runtime-engineer: code, tests and docs written in the worktree; nothing built (box down, not approved), nothing committed. progress 80% (all parts written; 20% = EC2 check/tests + commit). state blocked: needs EC2.
- 2026-12-22 14:31 reviewer: pre-build review of the uncommitted diff: no confirmed bug, ready for EC2. Checked: HOSTARITHMETIC claim (Number::put cuts mod 10**digits for DISPLAY/COMP-3, edited via Edited::put, unchecked path of interp put; native uses the same runtime via cbl_arithmetic), test expectations recomputed (001/001-/001/ 345.6/457/SE/005/SE/001 correct); NATIVE arms before MF_DEFAULTS, does_same compares the new field (derived ==), late $SET refused; only one ir::Program and one ProgramMeta constructor; VERSION read only at native lib.rs:219; mf_directives counts 69/36/172, table 18x2=36; dropping LIBRARIAN/PANVALET rows justified (Accepted at mf_directives.rs:231,238); the 9 SHA256 lines match the files in main reference/ (reference/* is gitignored, so the files are not committed; the PM note to move them into the worktree is wrong). Doubts: (1) NOHOSTARITHMETIC result is undefined per LRM yaGIFm~isanvDJYFRzN45g, yet run silently cuts (pre-existing; HOSTARITHMETIC's left-out cases inherit it); (2) stale "LIBRARIAN, PANVALET ... not read so here" in the refused bullet compatibility.md:4152 (+zh/ja), pre-existing; (3) the COMP-6 assertion relies on the lowering message containing "COMP-6".
- 2026-12-22 14:36 runtime-engineer: review items done (write-only): the refused-list bullet of compatibility.md (+zh/ja) no longer names LIBRARIAN/PANVALET and points to their acceptance; the COMP-6 assertion now checks "USAGE COMP-6", which both possible refusals carry (semantics storage.rs unknown("USAGE COMP-6"), as MF has no size for it; otherwise lower.rs "has USAGE COMP-6"); PM note on reference pages dropped. Still ready for EC2.
- 2026-12-22 14:54 runtime-engineer: EC2 (box up, user-approved round): check 0 warnings; rules lib+files+manual_pages+mf_directives+probe 63/63; runtime configuration 7/7; interp micro_focus first 127/128: host_arithmetic_hrcdrhcdir8c failed (two procedure lines past column 72 in fixed format; and the COMP-6 refusal is "the length of C is not known", not a COMP-6 text, as the reviewer suspected) -> fixed, then micro_focus 128/128 (+4 ignored), micro_focus_probes 2/2; native+llvm 2/2 (others 0-test binaries). Committed a867bc0e2. target/tmp deleted; ec2.md line removed; box left up per PM. progress 100%.
## Result
Committed a867bc0e2 in t0196-mf-hostarith-nfp (tests above). Earlier text below describes the change; the EC2 commands are done.
Not built, not committed (box down). Uncommitted changes in C:/Users/lhttjdr/Workspace/koopa-rs-t0196-mf-hostarith-nfp (19 files):
- options.rs: HOSTARITHMETIC -> Effect::None (comment cites HRCDRHCDIR8C); NATIVE-/NONATIVE-FLOATING-POINT -> new Effect::NativeFloats -> Settings.native_floats (placed before the MF_DEFAULTS arm). Removed both from the refused-list test; new unit test host_arithmetic_and_native_floating_point_hrcdrhcdir8c_hrcdrhcdirbd (incl. late $SET of NATIVE refused, "not before the first program").
- ir Program.native_floating_point (lower.rs from settings); native ProgramMeta.native_floating_point (llvm emit.rs), meta VERSION 27 -> 28.
- runtime configuration.rs: NativeFloats {None, Some, All} + of(); load/start take it; All skips the MAINFRAME_FLOATING_POINT/tuner refusal; Some adds "in the programs of the run which were compiled without NATIVE-FLOATING-POINT (HRCDRHCDIRBD)" to the message. New unit test native_floating_point_hrcdrhcdirbd. Callers: interp lib.rs start(), native lib.rs cbl_start.
- interp tests micro_focus.rs: host_arithmetic_hrcdrhcdir8c (ADD/SUBTRACT/MULTIPLY/DIVIDE/COMPUTE into DISPLAY and COMP-3, ON SIZE ERROR unchanged, same with/without/late $SET, COMP-6 refused); native_floating_point_hrcdrhcdirbd + ignored runner native_floating_point_run (native, both-native, plain, mixed; variable and tuner).
- mf_directives.rs: both Accepted; counts [69, 36, 172].
- MF-run.toml comment on floating-point.
- Docs en/zh/ja: compatibility.md (count line, refused-whole table rebuilt to 36 entries, also drops stale LIBRARIAN/PANVALET rows; refused list; new bullet on the two directives; MAINFRAME_FLOATING_POINT section), evidence.md new section #native-floating-point-default. reference/README.md row + 9 SHA256SUMS lines (files in main reference/).
EC2 commands (worktree name t0196-mf-hostarith-nfp):
1. ec2.sh t0196-mf-hostarith-nfp 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5 | head -80'
2. ec2.sh t0196-mf-hostarith-nfp 'cargo test --locked --no-fail-fast -p cobaltite-rules --lib --test mf_directives --test manual_pages --test files --test probe 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
3. ec2.sh t0196-mf-hostarith-nfp 'cargo test --locked --no-fail-fast -p cobaltite-runtime --lib configuration 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
4. ec2.sh t0196-mf-hostarith-nfp 'cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus --test micro_focus_probes 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
5. ec2.sh t0196-mf-hostarith-nfp 'cargo test --locked --no-fail-fast -p cobaltite-native -p cobaltite-llvm 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
Then commit (trailer Co-Authored-By: Claude Opus 5.5) and set review. Not tested: a compiled (native) run with NATIVE-FLOATING-POINT under MAINFRAME_FLOATING_POINT=true; only the shared runtime check is unit-tested.
## Notes for others
- PM: needs an EC2 slot (about 10-15 min of box time for the 5 commands in Result).

- PM: the 9 reference pages were saved in the MAIN checkout reference/ (untracked); at commit move them into the t0196 worktree so they are committed on the branch, and remove them from main checkout.

- PM 14:40: pre-review passed; reference-move note withdrawn (reference/* gitignored). Size-error-without-ON-SIZE-ERROR question -> T0209.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
