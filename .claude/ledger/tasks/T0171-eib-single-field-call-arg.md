---
id: T0171
title: "CICS: a single EIB field passed by CALL is refused although its read is already checked by name"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 19
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0171-eib-field-arg
branch: t0171-eib-field-arg
depends: [T0119]
claims: [crates/cobaltite-interp/src/cics.rs eib_arguments, crates/cobaltite-native cbl_eib_arguments, apps/cobaltite-cli/tests/compile/cics-*, crates/cobaltite-ir/src/{cics,lib}.rs, crates/cobaltite-description/src/eib.rs, crates/cobaltite-llvm/src/emit.rs, crates/cobaltite-native/src/meta.rs]
evidence: [APR SC34-7402-00 pp. 38-39]
commits: [7a82e45fa, e264a2645, 904c9547c]
updated: 2026-12-22 06:20
---

## Brief

From the T0119 round-4 review (tasks/T0119-cics-translator-options.md Log 05:23): the refusal of an EIB part passed by CALL (1b5ecaecc) also catches `CALL 'Q' USING EIBTRNID`, a whole single EIB field whose read the caller already checks by name. Refusing a valid program is a defect too: allow a whole single field (check it as that field), keep refusing parts not on field boundaries; pin both with tests citing APR pp. 38-39; add a native compile test for the refusal (only the interpreter test covers it now). Docs cics.md en/zh/ja wording "a part of the EIB" made precise. Start after T0119 is merged (batch 194).

## Time
- 2026-12-22 05:54 → 06:05 runtime-engineer (11 min)
- 2026-12-22 06:10 → 06:16 runtime-engineer (6 min, fix round)
- 2026-12-22 06:18 → 06:20 runtime-engineer (2 min, docs nit)

## Log
- 2026-12-22 05:54 runtime-engineer: started; worktree at 321810759 (origin/main moved to bde770e42, a ledger commit)
- 2026-12-22 05:58 runtime-engineer: code: ir Program::eib_parameters now byte ranges per parameter (Reads.bytes; all = (0, u64::MAX)); description eib::through_argument maps them from the field the argument starts at and refuses a start not at a field (replaces eib::inside); interp eib_arguments and native cbl_eib_arguments use it; llvm copies the ranges; native meta VERSION 27. Outside claims (no running/review task claims them): cobaltite-ir cics.rs/lib.rs, cobaltite-description eib.rs, cobaltite-llvm emit.rs, cobaltite-native meta.rs. Tests and docs written. progress 70
- 2026-12-22 06:03 runtime-engineer: EC2: check --workspace --tests 0 warnings; interp cics 59, cics_options 10, dli 14 passed; cli --test compile 7 passed (native ran, no Skipped); rules manual_pages 2 passed; run output of the 2 new programs: field-mf shows CU01 then EIBFC needs cics.task; inside-mf refusal citing APR pp. 38-39. Not run: golden, NIST, Java (no grammar/Java change). progress 90
- 2026-12-22 06:05 runtime-engineer: commit 7a82e45fa in t0171-eib-field-arg; target/tmp removed; ec2.md line removed (it had a wrong time, 06:10); progress 100 (brief steps: allow field, keep non-field refusal, native compile test, docs, commit)
- 2026-12-22 06:09 reviewer (7a82e45fa): FIX. Leak: eib_parameters all() = (0,u64::MAX) is now relative to the argument offset, so an addressed parameter (SET P TO ADDRESS OF T; SET P DOWN BY 8; SET ADDRESS OF X TO P; or CALL ... BY VALUE ADDRESS OF T) or a GLOBAL record (contained programs can do the same) passed USING EIBTRNID reaches EIBTIME/EIBDATE before the field unchecked (before: all fields required). Fix: a distinct cannot-be-told marker requiring every EIB field whatever the offset; test (interp + compile) with SET DOWN BY from EIBTRNID; docs GLOBAL needs all the fields from where it starts -> all fields (en/zh/ja). Otherwise OK: half-open overlap, non-field start refused with APR pp. 38-39, interp/native same offset test, nested pass-on rechecked at run time, non-CICS skipped, meta 27, CJK spacing. Doubt: subscript 0 or ref-mod start below 1 reading before the record if bounds are not checked.
- 2026-12-22 06:15 runtime-engineer: fix round: eib_parameters Vec<Option<..>>, None (addressed, unplaced, GLOBAL) needs every EIB field whatever the offset (eib::through_argument); doubt checked: subscripts and refmod are always checked (interp lib.rs:4, runtime statements::occurrence and reference_part refuse 0), so they stay within the item: no change, pinned by test. Tests: interp eib_field_and_bytes_before_it_apr_pages_38_39; compile cics-eib-down-mf, cics-eib-before-mf; docs en/zh/ja GLOBAL/addressed bullet. EC2: check 0 warnings; interp cics 59, cics_options 11, dli 14; cli compile 7 (no Skipped); run output: down-mf EIBDB needs `now` (EIBTIME), before-mf CU01 then T(0:4) not within. golden full + NIST release running. progress 80
- 2026-12-22 06:16 runtime-engineer: EC2 golden full + NIST release: golden 3 passed, nist 4 passed, exit 0; commit e264a2645; target/tmp and release removed; ec2.md line removed; progress 100
- 2026-12-22 06:20 runtime-engineer: docs nit (review 06:18): cics.md en/zh/ja Refused-at-the-call bullet says a non-field part is checked against all fields when reads cannot be told; commit 904c9547c; no page citation changed, no build
- 2026-12-22 06:18 reviewer (e264a2645): PASS. 06:09 leak closed: None (address taken, unplaced, GLOBAL) needs every EIB field whatever the offset, interp and native alike; pinned by eib_field_and_bytes_before_it + cics-eib-down/before-mf. Other paths checked, no Some(range) escape: pointer BY VALUE or SET P TO ADDRESS OF is addressed -> None; parameter (or a part at its byte 0) passed on BY REFERENCE is rechecked at the nested call at its own offset, other parts count as read; 01 REDEFINES joined by with_redefinitions; ODO/moving items take the whole record. Nit (not a leak): with None a non-field start (DFHEIBLK(10:3)) is checked as all fields, not refused as the docs bullet says. Pre-existing, outside T0171: calls to routines outside the run, and INVOKE (Addressed), are not checked.

## Result
Commit 7a82e45fa (branch t0171-eib-field-arg, on 321810759).

- A whole EIB field passed by CALL BY REFERENCE (`USING EIBTRNID`), or a part starting at a field (`DFHEIBLK(9:4)`), is now checked, not refused: `Program::eib_parameters` holds the bytes each parameter reads from its start; `eib::through_argument` (cobaltite-description) maps them from the field the argument starts at, so a parameter longer than the field also needs the following fields (8 bytes from EIBTRNID need EIBTASKN). Used by interp `eib_arguments` and native `cbl_eib_arguments`.
- Still refused: a part not starting at a field (`DFHEIBLK(10:3)`, `EIBTRNID(2:3)`), message cites APR SC34-7402-00 pp. 38-39.
- Tests: interp cics_options `eib_field_passed_by_call_apr_pages_38_39` (new), `eib_passed_by_call_refused_apr_pages_38_39` (non-field starts); native compile tests `cics-eib-field-mf`, `cics-eib-inside-mf`. EC2: interp cics 59, cics_options 10, dli 14; cli compile 7 (no Skipped); manual_pages 2; check 0 warnings. Not run: golden, NIST, Java.
- Native meta VERSION 27 (ProgramMeta.eib_parameters type changed).
- Docs: cics.md en/zh/ja (bullet split into whole EIB, field, refused, GLOBAL). No compatibility table change (no row covers this).
- Outside claims: cobaltite-ir cics.rs/lib.rs, cobaltite-description eib.rs, cobaltite-llvm emit.rs, cobaltite-native meta.rs (no running/review task claims them).
Fix round e264a2645 (review 06:09): eib_parameters is Vec<Option<..>>; None (address taken, unplaced names, GLOBAL record) needs every EIB field whatever the offset. Doubt closed: subscripts and refmod are always checked (runtime statements::occurrence, reference_part), so they never read before the item; pinned. Tests: interp eib_field_and_bytes_before_it_apr_pages_38_39, compile cics-eib-down-mf, cics-eib-before-mf. EC2: check 0 warnings; interp cics 59, cics_options 11, dli 14; cli compile 7 (no Skipped); golden full 3 + NIST 4 (release) passed. Docs cics.md en/zh/ja.

Docs nit 904c9547c: refused bullet precise for unknown reads (en/zh/ja).

- Open: with byte ranges a start not at a field could be checked exactly too; kept refused as the brief says. PM may decide to lift it.

## Notes for others
- 2026-12-22 PM: decision — parts not starting at a field stay refused (as briefed); exact checking of unaligned parts not wanted now.
