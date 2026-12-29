---
id: T1002
title: Micro Focus - IDENTIFIERLEN 30: longer names are cut
short: MF：IDENTIFIERLEN 名字截断
state: running
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t0929-perform-type
branch:
depends: [T0993]
claims: [names in cobaltite-semantics, preprocessing]
progress: 0
batch: 294
---

## Brief

The rows are in design/cases/mf-directive-values.tsv (worktree koopa-rs-t0993-mf-points), corrected by the review in tasks/T0993. Evidence: docs/evidence/micro-focus.md in 9e6393163. Bytes in a UTF-8 source, characters otherwise (GUID-E0DE015B); names in CALL, PROGRAM-ID, EXTERNAL are a registered point.

## Log
- 10:53 plan changed by MDV-175 to 185: the words themselves are cut in the word stage, literals never; so program names, tags and file names follow. PICTURE strings, comment entries, SQL words and copybook names are left.
- 10:43 runtime-engineer: read only, no code. Plan: cut in the word stage after COPY and REPLACE (crates/cobaltite-grammars/src/reserved.rs, where ACU-UNDERSCORE changes words): a later word with the same first part gets the spelling of the first one, so all name lookups stay as they are. Not to be cut: PICTURE strings, numbers, words of EXEC SQL other than host variables and WHENEVER targets, names after PROGRAM-ID. A cut within a character has to be refused there. The refusal in lower.rs `check` stays for releases before 2.1. MDV-151 would then say: the message has the first written spelling.

## Time
- 2026-12-29 10:53 → (open) runtime-engineer (code only)

## Result

## Notes for others

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, 85765e506). A row moves with its id into the table of its area, with its case program, when it is coded. MDV-175 to 185; evidence `#mf-names-cut`. Words are cut also in PROGRAM-ID, EXTERNAL, ASSIGN and XML/JSON tags (COBCH1006), literals are not; that it holds for outside names follows, no page says it of them by name. MDV-040 and MDV-150 are too wide and are replaced. New point: only CALL or CANCEL with the whole name of a cut PROGRAM-ID (MDV-177).
