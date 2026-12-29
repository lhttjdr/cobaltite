---
id: T1002
title: Micro Focus - IDENTIFIERLEN 30: longer names are cut
short: MF：IDENTIFIERLEN 名字截断
state: blocked
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t0929-perform-type
branch:
depends: [T0993]
claims: [names in cobaltite-semantics, preprocessing]
progress: 75
batch: 294
---

## Brief

The rows are in design/cases/mf-directive-values.tsv (worktree koopa-rs-t0993-mf-points), corrected by the review in tasks/T0993. Evidence: docs/evidence/micro-focus.md in 9e6393163. Bytes in a UTF-8 source, characters otherwise (GUID-E0DE015B); names in CALL, PROGRAM-ID, EXTERNAL are a registered point.

## Log
- 11:22 i-07b21e4471a5edd82: `cargo check --locked --workspace --tests` ends without errors or warnings. No test was run.
- 10:53 plan changed by MDV-175 to 185: the words themselves are cut in the word stage, literals never; so program names, tags and file names follow. PICTURE strings, comment entries, SQL words and copybook names are left.
- 10:43 runtime-engineer: read only, no code. Plan: cut in the word stage after COPY and REPLACE (crates/cobaltite-grammars/src/reserved.rs, where ACU-UNDERSCORE changes words): a later word with the same first part gets the spelling of the first one, so all name lookups stay as they are. Not to be cut: PICTURE strings, numbers, words of EXEC SQL other than host variables and WHENEVER targets, names after PROGRAM-ID. A cut within a character has to be refused there. The refusal in lower.rs `check` stays for releases before 2.1. MDV-151 would then say: the message has the first written spelling.

## Time
- 2026-12-29 10:53 → 11:09 runtime-engineer (code only; about 9 min of it were T0929)

## Result

Blocked: waits for a machine. Code, tests, docs and design written, compiled (workspace check without warnings), NO test run. Uncommitted in ../koopa-rs-t0929-perform-type on cdef2dbed; patch ~/.cobaltite/patches/batch294/t1002-uncommitted.patch (36 files). It goes on top of 7410454ae.

To run: Unspecified.java anew (new point UDI080) and the counts of the unspecified tests; options hashes; rules, grammars, parser (reserved), semantics, interp (micro_focus, mf_assign_printer), java (unspecified, micro_focus), cli (directive_cases, guide_directives), design_cases, docs_contents, manual_pages; golden full (core and word stage changed); precheck.

At the merge: MDV-175 to 185 go out of design/cases/rules-to-code.tsv of t0997-mf-research (moved into mf-directive-values.tsv).

Affected: names longer than the limit were refused, now they are cut with a warning; new refusals are CALL, CANCEL, SET TO ENTRY with the whole name (UDI080), two EXTERNAL records made the same, and names over the limit in ISO-2022-JP. Told in docs/using/directives.md (en, zh, ja).

## Notes for others

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, 85765e506). A row moves with its id into the table of its area, with its case program, when it is coded. MDV-175 to 185; evidence `#mf-names-cut`. Words are cut also in PROGRAM-ID, EXTERNAL, ASSIGN and XML/JSON tags (COBCH1006), literals are not; that it holds for outside names follows, no page says it of them by name. MDV-040 and MDV-150 are too wide and are replaced. New point: only CALL or CANCEL with the whole name of a cut PROGRAM-ID (MDV-177).
