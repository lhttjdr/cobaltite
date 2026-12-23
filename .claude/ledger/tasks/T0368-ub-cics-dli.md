---
id: T0368
title: "UB module: CICS and DL/I (UCI, UDL)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 4.0
actual_min: 26
progress: 80
state: blocked
worktree: ../koopa-rs-t0368-ub-cics-dli
branch: t0368-ub-cics-dli
depends: T0359
claims: see item 10 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
started: 2026-12-24 07:00
updated: 2026-12-24 07:26
---

## Brief

Item 10 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-24 07:00 → 07:26 runtime-engineer (26 min)

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 07:00 runtime-engineer: started; reading design doc, inventory UCI/UDL rows, unspecified.rs.
- 2026-12-24 07:24 runtime-engineer: (logged late; times above corrected from a misread clock) classified the 55 rows. CICS TS 5.3 SC34-7402-00 itself settles OVERFLOW, SIGNAL, SESSBUSY, SYSBUSY (ignore), RTEFAIL, RTESOME (return control); CICS/MVS 2.1.2 SC33-0514-2 (1991) p.232 gives AEIH for ENDINPT and AEYY for NOTALLOC: implemented, the rest of UCI010 stays a point. SC33-0512-1 (1991) pp.84, 99 (INVREQ for a second READ UPDATE) does not settle the TOKEN case (UCI031), UCI032 or UCI033. Not points (codes retired): UCI008, 024, 025, 026, 028, 038 (memory limit of Cobaltite), UCI011, 012, UDL002, 003 (what the description does not tell), UCI027 (bytes of a load module). 44 points registered, none with a level that accepts. Run-time places decide without the policy of the program (no ir/meta plumbing: lower.rs is claimed by T0360); exact since no level accepts, pinned by a test. progress 15 (step 1 of 5: classify, registry, places, tests, docs).

- 2026-12-24 07:25 runtime-engineer: code done, uncommitted (no box): 43 UCI points in crates/cobaltite-rules/unspecified/cics.toml, dli.toml has only [retired] (UDL001 settled by SC33-0514-2 p.263: abend DH+status; refusal now names it, HANDLE ABEND for it is a todo item). Places: description cics/exec (decide()/unsettled() helpers in exec.rs, decided with Policy::default() since no level accepts), cics/bms.rs (UCI001/002), ir/cics.rs (UCI051/052 with the program's policy). Texts: old text + registry text in brackets (as T0364; code field after T0373). Tests: new crates/cobaltite-rules/tests/unspecified_cics.rs; interp tests/cics.rs (fails helpers return the error, `point(...)` pins 27 places, new default_actions_of_conditions_sc33_0514_2, points_no_manual_settles_dfhp473), dli.rs exec_dli_in_cics; compile case apps/cobaltite-cli/tests/compile/cics-unspecified-ibm.*. Docs en/zh/ja: unspecified-behaviour.md (43 rows + bullet), evidence.md section, cics.md bullet; todo.md item. Unspecified.java not regenerated (needs EC2). progress 85 (all steps but the EC2 run).
## Result


Ready for box (nothing committed; commit after green). EC2 commands, in order:
1. `ec2.sh t0368-ub-cics-dli 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A6 | head -80'`
2. `ec2.sh t0368-ub-cics-dli 'COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified'` then copy `crates/cobaltite-java/src/Unspecified.java` back from the box worktree.
3. `ec2.sh t0368-ub-cics-dli 'cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_cics --test manual_pages; cargo test --locked --no-fail-fast -p cobaltite-description; cargo test --locked --no-fail-fast -p cobaltite-ir --lib; cargo test --locked --no-fail-fast -p cobaltite-interp --test cics --test cics_names_in_source_encoding --test cics_options --test dli --test dli_and_screen_texts_in_source_encoding; cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified; cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal|Skipped"'`
Then commit (code, tests, docs, regenerated Unspecified.java) on t0368-ub-cics-dli.

Open:
- UDL001: the abend DH+status reaching HANDLE ABEND (interp End::Dli, native cbl_dli) is not implemented; refused naming the code (todo.md item).
- Run-time CICS places decide with Policy::default(); exact while no CICS point has an accepting level (pinned by cics_points_are_refused_at_every_level). A point that gets a choice needs the program's policy in the runtime (ir::Program / native Meta; lower.rs is T0360's).
- IR error code field / failure.id: after T0373.
- compatibility.md not changed: the six default actions and two abend codes refine HANDLE CONDITION, already ✔.
- Unspecified.java and the docs table conflict with other area tasks: regenerate at merge.
## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
- 2026-12-24 07:43 pm: ready for box (uncommitted). blocked: needs box.
