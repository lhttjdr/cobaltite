---
id: T0326
title: "Java: unknown SQL marks name the data item (checkUnknown redesign), oraca_groups test out of NOT_YET"
owner: java-engineer
priority: medium
size: M
estimate_h: 2.0
actual_min: 6
progress: 100
state: merged
worktree: ../koopa-rs-t0326-java-checkunknown
branch: t0326-java-checkunknown
depends: [T0317]
claims: [crates/cobaltite-java runtime Area/Cobol.java checkUnknown, CobolSql.java notKnown, java codegen for EXEC SQL programs, java tests/sql.rs NOT_YET]
evidence: [Pro*COBOL Programmer's Guide 19, 8-20, 8-22 (ORASTXT, ORASFNM)]
updated: 2026-12-23
commits: [65a9a52ba]
---

## Brief

From T0317 Open (tasks/T0317-java-give-differences.md, log 12:16 has the analysis): Java's unknown-SQL marks are kept by range and checked in Area.text(), where no item name is known; marks do not move with MOVE; the named check is generated only in the first program with parameters. So Java names the marked field instead of the group, and oraca_groups_with_orastxtc_not_known_8_22 stays NOT_YET. Design first (in the task file), then implement only if it does not make translatable SQL programs refused; otherwise record why and keep NOT_YET with the reason. Branch from main after T0317 merges.

## Time

- 2026-12-23 13:48 → 13:54 java-engineer (6 min)

## Log

- 2026-12-23 pm: created from T0317 Open.

- 2026-12-23 13:50 java-engineer: read Cobol.java unknown marks (3151-3360), CobolSql notKnown (1696, 5501, 7750), unknown.rs, texts.rs text_of, interp unknown.rs check_known_in. Two mechanisms exist: range marks (SQL, nameless, checked in Area.text()) and private-use sentinel chars + generated named checks (parameters of the first program only, tracks_unknown).
- 2026-12-23 13:51 java-engineer: decision: the stop condition of the brief holds (see Result) -> NOT_YET kept, reason updated in crates/cobaltite-java/tests/sql.rs; no runtime/codegen change.
- 2026-12-23 13:52 java-engineer: EC2 cargo check --locked -p cobaltite-java --tests: Finished, 0 warnings. Commit 65a9a52ba (branch t0326-java-checkunknown). progress 100 (basis: brief's "otherwise keep NOT_YET with the reason and stop" done).

## Result

Design (what the interpreter does, what Java would need):
- Interpreter: `not_known` marks bytes; before every operation `check_known_in` checks every place it uses by its written name (`p.name`), except what MOVE/STRING/UNSTRING/INSPECT move as characters, whose unknown bytes go on to the target. So DISPLAY ORASTXT names ORASTXT, and MOVE ORASTXT TO Q passes, DISPLAY Q names Q.
- Java today: `CobolSql.Memory.notKnown` -> `Cobol.unknownMark`, a range mark with the name of the marked place (ORASTXTL), checked in `Area.text()`, which has no name; ranges do not move with the characters, so Java stops at the MOVE. Named checks (`unknown_before`, `Cobol.known`) and sentinel characters exist only where `tracks_unknown()` (first program with parameters).
- Faithful fix = (1) notKnown writes sentinel characters (`Cobol.unknownChar(why)`, as `fillUnknown` does) instead of range marks; (2) `tracks_unknown()` true for programs with EXEC SQL, so every statement gets named checks before it as the interpreter does; (3) keep a nameless stop in `Area.text()` for reads of sentinels without a check.

Why not implemented (the brief's stop condition):
- Step (2) with the existing checks refuses translatable programs: `check_known_places`/`unknown_before` take `text_of` (texts.rs:193), which refuses decimal numbers (`n.scale > 0`, texts.rs:234) and floating point ("the characters of the number X"). The shared DATA of the SQL tests has PRICE PIC S9(5)V99 COMP-3 (interp tests/sql/cases.rs:117); any SQL program which uses such an item in a statement would be refused.
- NOT_YET kept for oraca_groups_with_orastxtc_not_known_8_22 with that reason (commit 65a9a52ba).

Possible follow-up (not done, a new task if wanted; estimate 6-8 h, size L):
- Checks on the raw area (`Cobol.knownArea(<area_of place>, "NAME")`) instead of `text_of`: no refusal for numbers; `area_of` still refuses RENAMES/ODO places (areas.rs:640, `reach_before`), which would have to be left to the nameless stop in `Area.text()` (different words, not silent).
- Numbers kept as Java fields cannot hold sentinels (assigned.rs header): any number which notKnown can mark has to be in an area (host variables in Places already are; check SQLCA/ORACA numbers).
- Cost to readability: every statement of every EXEC SQL program gets `Cobol.known…` lines, since which statements leave bytes unknown is decided at run time by the description. A static taint analysis (marked places + character-move targets, by storage overlap) could limit the checks to statements that can see unknown bytes; that is most of the estimate.
- Priority: Java translation is priority 4; the only observable gap is the item named in the stop message and where the program stops (it does stop).

## Notes for others
- 2026-12-23 13:48 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
- 2026-12-23 13:52 pm: 65a9a52ba verified (test reason only). Design accepted; implementation not now (Java priority 4, gap is only the name/stop point, still refuses). Follow-up kept as T0329 low, planned. ready-to-merge.
- 2026-12-23 14:30 pm: merged in batch 227 (main 5472747af, 3011/0, oracle 43+10+3).
