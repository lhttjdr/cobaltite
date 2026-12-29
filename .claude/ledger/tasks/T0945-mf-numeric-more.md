---
id: T0945
title: Micro Focus numbers - unused half byte not zero, BINARY-LONG to PIC X, false remark of check, rows accepted without a registered point
short: MF 数值遗留 4 项
state: running
priority: high
size: M
estimate_h: 3
owner: runtime-engineer
depends: [T0915]
claims: []
progress: 75
---

## Brief

From the review of T0915 (its Review section, "Later"): run accepts a non-zero unused half byte of COMP-3 (9(4) x"12345F") and Java stops; MOVE of BINARY-LONG to PIC X runs against HRLHLHPDFA02; `check` makes a false remark for Micro Focus comparisons; Java messages name no item; rows 262, 264 and 265 of design/cases/move-arithmetic.tsv look only for "163"; rows 272, 291, 228 and 103 are accepted without a word and have no registered point.

## Time

- 2026-12-29 10:04 → 10:36 runtime-engineer
- 2026-12-29 10:37 → 10:38 runtime-engineer
- 2026-12-29 10:41 → 10:47 runtime-engineer: findings of the review

## Log

- 2026-12-29 10:04 runtime-engineer: started; read brief, Research and the decided rows
- 2026-12-29 10:47 runtime-engineer: the three findings are corrected (filled.rs, NUM-383 for MOVE of a function, guide with old and new results and an example with 10 digits and a sign, three languages); not run yet

- 2026-12-29 10:04 runtime-engineer: codes taken: UAR020 (COMP-3 with an unused half byte which is not zero), UAR021 (X(8) COMP-X to characters with 18 or 19 digits), UAR022 (a negative zero moved on). Rows new-1 to new-6 become NUM-370 to NUM-375

- 2026-12-29 10:22 runtime-engineer: the PM moved T0945 and T0947 to batch 295; no runs on the pool until told (about 11:40). Own run stopped. Code, cases and most docs of T0945 are written in the worktree, not committed and not yet tested; the workspace was checked with the tests once, before the last edits

- 2026-12-29 10:34 runtime-engineer: waiting for the pool; Unspecified.java and design/cases/move-arithmetic.tsv are still to be generated there

- 2026-12-29 10:36 runtime-engineer: blocked: waits for the pool. Worktree koopa-rs-t0945-numbers-files: T0945 is staged, T0947 unstaged beside it; keep them apart for one commit each. Next: run /tmp/claude-1000/s/124976812947/scratchpad/t0945/run_all.sh on the machine, correct, commit T0945, then T0947, precheck

- 2026-12-29 10:38 runtime-engineer: Java's message of error 163 for packed numbers names the item, as run does (stored.rs, areas.rs, reports.rs, sorting.rs, calls.rs, Cobol.java; told of NUM-262, 264, 265 has the name now). Staged with T0945, not compiled but for the Java runtime. The message for zoned items ("'..' is not a number") still has other words than run and no name

## Cases

Gone through cases.md, common part and files/numbers. Each row is a case with its page in run, compiled and Java.

| Case | Row |
| --- | --- |
| zero with a sign: edited, S9 DISPLAY, COMP-3, arithmetic, SIZE ERROR and ROUNDED | NUM-262, 264, 265, 370 to 382 |
| such a zero moved on, to and from edited items, default and accepted | UAR022, NUM-370 to 382 |
| BINARY-LONG, SHORT, CHAR, DOUBLE to characters, group, edited | binary_types_are_only_moved_to_numbers_hrlhlhpdfa02 |
| half byte not zero: read, NUMERIC test, default and accepted | UAR020, NUM-370 to 382 |
| X(8) COMP-X by version | eight_bytes_by_version_hrlhlhpdf40q |
| rows where run was right | NUM-228, 272, 291 |
| other dialects unchanged | the rows of the other dialects in arithmetic_cases |

## Result

## Notes for others

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- Evidence `#mf-numbers-left-over`: 5121af182, t0997-mf-research. Rows: ~/.cobaltite/patches/batch294/t0945-numbers-rows.tsv (new-1 to new-6 need ids).
- Wrong without a word: NUM-103 is settled, the sign of a number cut to zero stays ("Signed Receiving Items", HRLHLHDPF60RS005), also for S9, COMP-3 and arithmetic; BINARY-LONG and the like to PIC X have to be refused (HRLHLHPDFA02).
- NUM-228, 272, 291: run is right by the pages, no point needed.
- Points: COMP-3 with a half byte not zero (run, compiled and java have to agree), X(8) COMP-X with 18 or 19 digits, a negative zero moved on.
- Not researched, code only: 262, 264, 265 (whole message), the remark of check, the item names in messages of Java.

## Review 1 (RETURN)

Batch 295, read only: nothing compiled or run, except one GnuCOBOL program with cobc 3.2. Worktree /home/demo/Workspaces/koopa-rs-t0945-numbers-files. The later Java change (item name in the error-163 message) is read: no finding.

**T0945: RETURN**
1. Java loses the sign without a word. `crates/cobaltite-java/src/filled.rs:104`: `is_cut = !checked && *unchecked != Unchecked::CUT` is the wrong way round, because CUT means "every target keeps the digits which fit".
   - `MOVE` of a function to a number is lowered with CUT (`crates/cobaltite-ir/src/statements.rs:738`; `assign`, :1839, too).
   - Program: `01 N PIC S9(3) VALUE -100. 01 A PIC S9 SIGN LEADING SEPARATE. MOVE FUNCTION INTEGER(N) TO A DISPLAY A`. `run` and compiled go through `put_result` and give `-0`; Java does not find A and gives `+0` (HRLHLHDPF60RS005). No NUM case has a function as source.
2. The guide's remedy changes data without a word. `docs/using/numbers.md`, "Other numbers which stop or are refused" (zh and ja too), says to `MOVE` to a `DISPLAY` item first, and its example uses `COUNT-D PIC 9(9)`.
   - `BINARY-LONG` has up to 10 digits and a sign: 2147483647 becomes 147483647, and -12 becomes 12. `PIC X(8) COMP-X` can have up to 20 digits.
   - Use a signed item with enough digits, and say that the size matters.
3. The same table does not say that these programs ran before, or what they gave: `BINARY-*` to characters, X(8) to or compared with characters, the COMP-3 half byte. Give old and new, as `file-statuses.md` does. "Without the sign" should also be called the older result.

No other difference between the ways found. The inline code takes only COMP-3 with an odd number of digits, so UAR020 always reaches the runtime. It takes the sign before the digits are cut.

**T0947: RETURN**
1. UFI056 refuses valid code, and its text is false. `crates/cobaltite-rules/unspecified/files.toml` [UFI056] says "no later manual repeats it or tells the contrary".
   - HRLHLHPDFA07 (ED 2.1), General Rules for Formats 1 and 2 (all files), Table 1: `INPUT`, file available: "Normal open". Available means "physically present and … recognized by the file handling system".
   - FILES-506 (relative) already takes 00 from that page, and FILES-295 (sequential) too. The only page against it is user-guide-35 of HP MPE/iX 5.0, about "the index portion of the file". The later manual wins.
   - Program: FILES-490, `OPEN INPUT` of a read-only indexed file; it gave 00 before and stops now. Expected: 00, no point. Correct the evidence, guide (three languages), registry, FILES-490 and 492.
2. Rust and Java differ on a file system mounted read-only. `is_write_protected` (`crates/cobaltite-runtime/src/files.rs`) and `not_opened` know only `PermissionDenied`; such a mount gives `ReadOnlyFilesystem`. Java asks `Files.isWritable`, which is false there.
   - `OPEN I-O` of an indexed or relative file: Java 37; `run` and compiled 00, and the changes fail only at `CLOSE`, the defect this task removes. Sequential: 30 against 37.
   - Treat both error kinds alike, with a unit test of the mapping.

The guide names every other status change I found, old and new, in en and zh (ja not read in full). The refusals have tests at their places, at both levels. After 9/018 the record area stays as it was in `run` and Java. Pipes and devices do not reach UFI055.

**Notes**
- cobc 3.2 confirms `READ INTO`: `9(3)V9` with 12.3 gives 0123.00, COMP-3 -12 gives 0. A numeric-edited record `ZZ9.9` with 12.3 gives 0012.30 in `9(4)V99`; no case has it, please add one, as the record now goes as characters there too.
- Proposed for cases.md: "A `MOVE` whose source is a function is lowered as `Compute`: test it beside `MOVE` of an item." And: "Before a point is registered, read the general rules and tables of the statement's own page, not only the status pages."
