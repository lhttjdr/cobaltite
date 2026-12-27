---
id: T0824
title: Pro*COBOL - a blank-padded value of a block for a shorter PIC X with PICX=VARCHAR2 is refused after the block
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.5
actual_min: 36
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: []
claims: [host variable results of blocks]
commits: [0104b7374, 47489b2c6]
---

## Brief

Report of T0795: refused after the block has run, also with the database (bind of 8191 characters). Find what the Pro*COBOL guide says of truncation and the indicator; a refusal, if any stays, comes before the block runs. Run and Java.

## Time

- 2026-12-27 11:38 → 12:00, 13:01 → 13:20 procobol-engineer (share of one session with T0783, T0819, T0823, T0824, T0825; between them the usage limit)

- 2026-12-27 13:20 → 14:00 procobol-engineer (share of one session with T0783, T0819, T0823, T0824, T0825)

- 2026-12-27 14:38 → 14:44 procobol-engineer (share of one session with T0840)

- 2026-12-27 14:48 → 14:50 procobol-engineer (share of one session with T0840, T0841)
- 2026-12-27 16:11 → 17:12 procobol-engineer (box, shared T0824 T0840 T0841 T0846)

## Log

- 2026-12-27 11:38 pm: created from a report of this round.

- 2026-12-27 13:20 procobol-engineer: `patches/T0824.patch`: code of run, compiled programs and Java; not compiled or run; the tests and docs are not written yet. The patch is replaced when they are.

- 2026-12-27 14:00 procobol-engineer: tests and docs written, `patches/T0824-2.patch` on `patches/T0783-four-2.patch`.
- 2026-12-27 17:12 Committed (47489b2c6). Box: interp, java, cli, Oracle suite at both sets green.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Guide 26, 6.1.3.2 (8.0.3 to 23 the same): a longer text of a block is cut with no exception, and the indicator gets its length. No guide tells whether SQLWARN and SQLSTATE 01004 tell it: only a program which looks at them, or has WHENEVER SQLWARNING, ends. Refused still: a RAW; an indicator where only blanks are cut from a text of 8191 characters or more (the length would be that of our bind).

Patches on e5ef8fc37: `patches/T0783-four-2.patch` (T0783, T0823, T0825, T0819 as one commit), then `patches/T0824-2.patch`.

### After the review of 13:23

Tests: cases.rs (run and Java: cut, indicator, CALL, VARCHAR, SQLWARN, SQLSTATE, WHENEVER SQLWARNING, ORACA, padded to the bind, the next statement), compile.rs, textblock and text-block-warned at Oracle. The message for a RAW now says that the guide tells the cut only of a text. Docs in en, zh, ja: sql.md "Texts which a block gives", interpreters.md, unspecified-behaviour.md (UPL001), evidence/plsql.md. A CHARF stays USQ051.

- `an_element_of_a_host_table_sized_to_it_t0569` (oracle.rs) expects the cut element now; its first expectation was mistyped, the product was right.

- 14:34: committed as 0104b7374 in t0752-java-block-tables; related tests green. The full cli oracle at the final code is due in round 288.

### Review (2026-12-27 14:37), 0104b7374: RETURNED

By reading only; nothing was built or run.

1. **Confirmed by reading: some uses of SQLSTATE and SQLWARN are not found, and then the program silently reads the values of the statement before.** `sqlca_area` (crates/cobaltite-ir/src/sql.rs:3108, 3120) looks for the names `SQLSTATE`, `SQLCA` and `SQLWARN*` among the references only.
   - Case: `01 SQLSTATE PIC X(5). 88 SQL-OK VALUE '00000'.`, a block which cuts a text, then `IF SQL-OK`. The only name referenced is SQL-OK, so nothing is marked and the program goes on with the old SQLSTATE. The same with `05 STATE-CLASS PIC XX` under SQLSTATE, and with 88-levels or items of other names under a hand-written SQLWARN.
   - It holds in run, Java and compiled, which share the flag. The parent commit refused the block.
   - Found already: REDEFINES and RENAMES (build.rs:1920 and 1938 push a reference), SQLCA as a group (MOVE, DISPLAY, CALL ... USING SQLCA), SQLSTATE in USING, SQLWARNn. Uses in all programs of a run are joined (`AreasUse::of`).
   - Wanted: decide by the item, that is a reference to it, to anything under it, or to one of its condition names.
2. **Tests missing** at the place, run and Java: a condition name, an item under SQLSTATE, REDEFINES, `MOVE SQLCA`, `CALL ... USING SQLCA`. All present tests use SQLWARN, SQLWARN0 or SQLSTATE by name.
3. **Guide**, docs/using/input/sql.md "Texts which a block gives" (en, zh, ja): "stops there" when it looks after the block is right for run and Java. A compiled program stops at the block itself if it names one of them anywhere, also where never reached. Say so.
4. Small: the commit message gives this stop the code UPL001, but it has no code; UPL001 is another point.

In order: the cut has no exception and no warning, as 6.1.3.2 tells; the guide says so for VARCHAR and PICX=VARCHAR2 and names the indicator, CHAR padding, CHARF (USQ051) and RAW; the three languages agree; Java has the same conditions, texts and marks. A lint for a cut without an indicator would help, but is no condition.

### After the review of 14:37 (14:44), code first: not compiled or run, needs EC2

- `sqlca_area` finds a use by storage (`share_storage`): a reference to a group with SQLSTATE or SQLWARN, to an item or a level 88 under it, or to what redefines it, also in programs around this one. For SQLSTATE only in Pro*COBOL. So an error whose SQLSTATE the description does not give now also ends a program which looks at SQLSTATE by such a name.
- Tests: blocks_which_give_back_a_text_too_long (run and Java) and the compile test: level 88, item, REDEFINES, MOVE SQLCA, CALL USING SQLCA, a use never executed, a level 88 of another item. The names which Java tells (OTHER_WORDS in java tests/sql.rs) are a guess from the present ones.
- Guide in en, zh, ja: a compiled program stops at the block; the names which count; the stop has no code. The commit message of 0104b7374 is wrong there.
- Same defect, not changed: SQLERRD, SQLERRM and the ORACA are found by name too, and SQLSTATE outside Pro*COBOL.
- `patches/T0824-3.patch` on 0104b7374. To run: interp --test sql, java --test sql, cli --test compile, cli oracle text-block-warned and textblock, workspace check.

### Review of T0824-3.patch (2026-12-27 14:47): PASS, with two small points to add before the commit

By reading only, on 0104b7374; nothing was built or run. The four points of 14:37 are closed. A use is now found by storage (`share_storage`), also in the programs around this one: level 88, items below, REDEFINES, SQLCA as a whole. A condition of another item does not stop the program. The tests are at the place in run, Java and compiled; the guide agrees in the three languages.

1. **The side effect has no test and is not in the guide.** A Pro*COBOL program with `88 SQL-OK` under SQLSTATE now stops after an error whose answer has no `sqlstate`. That is right: before, it silently read the old SQLSTATE. Add a case with a level 88 and an error without `sqlstate`, and say in docs/using/input/sql.md:50 (en, zh, ja), "one of the programs uses `SQLSTATE`", that any name of its storage counts.
2. The names in OTHER_WORDS of java tests/sql.rs are a guess, as the author says. The Java run decides.

Not part of this patch: SQLERRD, SQLERRM and the ORACA are still found by name only, and SQLSTATE outside Pro*COBOL. The same silent old value is possible there, so it is worth a task.

### After the PASS of 14:47: needs EC2

`patches/T0824-3.patch` replaced: the case with a level 88 and an error without `sqlstate` (changing_rows, run and Java), and the sentence in sql.md in the three languages. Not compiled or run.

## Notes for others
