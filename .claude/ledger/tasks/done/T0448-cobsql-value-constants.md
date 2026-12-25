---
id: T0448
title: "COBSQL: 'Constants in a Value clause' of usv1742952511467 - search other COBSQL pages, Oracle guides, Server docs"
owner: manual-researcher
priority: medium
size: S
estimate_h: 1.0
actual_min: 22
progress: 100
state: merged
started: 2026-12-25 08:08
updated: 2026-12-25 08:40
finished: 2026-12-25 08:20
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0448-cobsql-value-constants
branch: t0448-cobsql-value-constants
depends: []
commits: [675db105a, 175888e3b]
claims: [docs/evidence/README.md (own section)]
---

## Brief

From docs/todo.md (section Pro*COBOL, COBSQL). Research only; conclusion with page IDs in Result for a follow-up.

## Time
- 2026-12-25 08:08 → 08:20 manual-researcher (12 min)
- 2026-12-25 08:30 → 08:40 manual-researcher (10 min)

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).

- 2026-12-25 08:10 manual-researcher: MF text unchanged NE 3.1 / SE 2.0 / ED 2.3 ja / VC12 usv1742952511467, no example; MF LRM: VALUE "defines the value of constants" (VC12 t62PrCl8FDmbM3_1MLt2iA), constant-name usable wherever a literal (sCuf~87RxfV~V5EqX8y_MQ).
- 2026-12-25 08:14 manual-researcher: Oracle: VALUE literals and VALUE ZERO accepted (8.0.5 3-18, 2-17); sample orathrd2.pco with 78-level, POINTER, EXTERNAL, THREAD-LOCAL-STORAGE in 8.1.6 12-15, 19/26 12.5 p 12-12.
- 2026-12-25 08:18 manual-researcher: web (WebSearch, Yahoo! JAPAN, Bing via Playwright) nothing new; evidence sections en/zh/ja committed 675db105a; progress 100 (all brief steps done).

- 2026-12-25 08:40 manual-researcher: review fixes (3-6, hedge, SE 2.0 and NE 3.1 wording, 「定数」); PM decision (a) recorded in evidence/sql.md en/zh/ja; todo item deleted; test already cites usv1742952511467; commit 175888e3b. Disk C was full for a while at 08:35 (no damage, git fsck clean).

## Result

Commit 675db105a in t0448-cobsql-value-constants (docs/evidence/README.md, zh, ja: section "COBSQL: Constants in a Value clause (T0448)"). No code; no tests run (manual_pages skips docs/evidence/).

Conclusion:
- No manual says what "Constants in a Value clause" means (MF text the same from SE 2.0 / NE 3.1 to VC12 usv1742952511467; no example).
- Not literals or figurative constants: Pro*COBOL Programmer's Guide 8.0.5, 3-18 (VALUE "SCOTT") and 2-17 (VALUE ZERO in DECLARE SECTION).
- In MF terms it is level-78 constants: "The VALUE clause defines the value of constants, ..." (VC12 t62PrCl8FDmbM3_1MLt2iA), Format 3 "only in a constant-name entry" (NE 3.1 lrpdf4); or constant-names used for literals: "may be used wherever a literal appears" (VC12 sCuf~87RxfV~V5EqX8y_MQ, NE 3.1 lrclan). So both current readings are the MF terms; the current refusal (cobsql.rs, test cobsql_constant_in_value_refused) matches the MF page.
- But Oracle's own guide contradicts the MF list for Pro*COBOL 8.1.6 and later: sample orathrd2.pco ("Precompile with THREADS=YES") has `78 MAX-LOOPS VALUE 10.`, USAGE POINTER, THREAD-POINTER OCCURS MAX-LOOPS, EXTERNAL items, THREAD-LOCAL-STORAGE SECTION in the main file (Pro*COBOL Programmer's Guide 8.1.6 12-15; 19 and 26 §12.5 "Multithreaded Example" 12-12); 8.1.6 New Features: host variables allowed in LOCAL-STORAGE and THREAD-LOCAL-STORAGE (10.2 guide, What's New). The MF list describes Pro*COBOL 8.0.x; MF VC12 adds "(or later)".
- No Oracle page shows a constant-name inside the VALUE of another item: that reading stays unsettled -> keep refused.

Follow-up (decision for PM/user): either keep all usv1742952511467 refusals (MF page, VC12 2025), or gate them by Pro*COBOL version: for 8.1.6+ accept level-78 definitions, pointers, EXTERNAL and Local/Thread-Local-Storage per Oracle's guide, keeping the constant-name-in-VALUE refusal. Tests to pin: keep cobsql_constant_in_value_refused (usv1742952511467); if gated, a COBSQL test with the orathrd2 Data Division accepted, naming "Pro*COBOL Programmer's Guide 19, 12.5, 12-12", and docs/dialects/compatibility (#cobsql-of-micro-focus) + docs/evidence/sql.md#mf-cobsql + docs/todo.md item updated (not in my claims).

## Notes for others
- 2026-12-25 08:22 pm: decision (a) for now: keep all COBSQL refusals of usv1742952511467. Reason: the MF list describes what passes through COBSQL; the Oracle orathrd2 example is precompiled by procob directly, not via COBSQL, so the two do not cover the same path. Reported to the user, who may choose (b). Docs-only review dispatched.
- 2026-12-25 08:30 pm: docs review returned (see review report relayed by PM); fixes sent to author.
- 2026-12-25 08:45 pm: delta re-check passed; ready-to-merge.
- 2026-12-25 10:00 pm: merged in batch 252 (main c5c3ee058).
