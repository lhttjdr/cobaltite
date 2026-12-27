---
id: T0851
title: PL/SQL interpreter - TO_DATE with several blanks before a number is refused though valid; tests and guide for the new TO_DATE/TO_CHAR refusals
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 26
progress: 100
depends: []
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0851-to-date
branch: t0851-to-date
claims: [cobaltite-plsql convert.rs]
commits: [1c8ff1bdf]
---

## Brief

From the review of c6e28c474 (tasks/T0840-*.md, "Review of the late changes"):
1. `TO_DATE('Jan  5 2024', 'Mon  DD YYYY')` ran before and is refused now (`DItem::Literal` in convert.rs); a number out of range there gives ORA-01861 instead of ORA-01847.
2. Seven new refusals (five of TO_DATE, TO_CHAR of a text with a format, of a national text) have no test which reaches them.
3. interpreters.md (en/zh/ja) does not name the TO_DATE refusals; `'Jan5 2024'` with `Mon DD YYYY` stops now, by the manual: say so.
4. A function with a rounded CAST called in a loop: measure at Oracle.

## Time

- 2026-12-27 17:41 → 17:47 procobol-engineer (6 min; stopped by the usage limit, last file 17:46)
- 2026-12-27 18:15 → 18:18 procobol-engineer (3 min; both tasks were worked on together, half of the total 6 + 3 min is counted for each)
- 2026-12-27 18:21 → 18:25 procobol-engineer (4 min for the corrections of both tasks, 2 each)
- 2026-12-27 20:00 → 20:57 procobol-engineer (19 min of 57, shared with the two other tasks)

## Log

- 2026-12-27 17:18 pm: created.
- 2026-12-27 18:18 procobol-engineer: code, tests and docs written, nothing compiled or run (80%: only the EC2 run and the probe are left). Point 1: each blank of the format takes one of the text; `'Jan  5 2024'` with `Mon  DD YYYY` runs, 32 there is ORA-01847.
- 2026-12-27 18:18 procobol-engineer: found while checking: the text of point 1 with ONE blank (`'Jan 5 2024'`, `Mon  DD YYYY`) ran before c6e28c474 too and stays refused, as no page tells; its errors, given as ORA-01861 now without a measurement, are refused as well. Same for `'31 x 2024'` with `DD- MM YYYY`.
- 2026-12-27 18:18 procobol-engineer: needs EC2. Tests: `cargo test --locked --no-fail-fast -p cobaltite-plsql`; `-p cobaltite-rules --test manual_pages`; `cargo check --locked --workspace --tests` (together with T0852).
- 2026-12-27 18:18 procobol-engineer: to measure at Oracle, both containers: patches/T0851-probe-1.sql (blanks, left out punctuation, signs, TO_CHAR of a text with a format and of a national text, a function with a rounded CAST in a loop at levels 0 to 3). Then: add the measured rows to tests/measured/dates-of-texts.txt, take back the refusals which it settles, and fix or refuse the CAST in a loop if it is not 12.5 each time.
- 2026-12-27 18:25 procobol-engineer: the point of the review done: the guide and its test have `V := N`, V a VARCHAR2 (en, zh, ja). T0851.patch saved again. Not compiled; needs EC2.
- 2026-12-27 20:57 procobol-engineer: measured (patches/T0851-probe-1 and -2, *-cobaltite-oracle*.txt) and corrected: fewer blanks or punctuation than the format, signs and FX run or give Oracle's error; TO_CHAR of a text with a format and of a national text done; 300 rows in dates-of-texts.txt. Refused still: YY, no year, no month. Point 4: 12.5 in a loop at levels 2 and 3, as the interpreter has it; 13 at 0 and 1. plsql tests green at this commit alone; Oracle cases green in both sets.

- 2026-12-27 21:43 pm: merged with batch 289, main 3d3c97cf4.

## Result

Patch: C:/Users/lhttjdr/.cobaltite/patches/T0851.patch (8 files, on 07a061646), also uncommitted in the worktree. Not compiled.
- convert.rs: blanks of format and text are matched one for one; more blanks in the text are nothing.
- casts_and_literals.rs: `blanks_of_a_format_and_of_a_text`; `dates_of_texts_which_the_guide_has_as_refused` reaches the seven refusals (and YY, no year, no month), and checks the table of the guide in en, zh and ja.
- Docs: interpreters.md and evidence/plsql.md, en, zh, ja. The version table does not change.
- Point 4 (CAST in a function in a loop): only the probe; the code is as before.
Corrected after the review: see the log of 18:25.

### Review of T0851.patch (2026-12-27 18:21): RETURNED, one point

By reading only, on 07a061646; nothing was built or run.

1. **The guide recommends a CAST which does not compile, and its test will fail.** Last row of the table (interpreters.md, en, zh, ja; `rows` in `dates_of_texts_which_the_guide_has_as_refused`): `CAST(N AS VARCHAR2)` for `TO_CHAR(N)`, N a variable of NVARCHAR2. `text_of` (run.rs) gives `Held` for a variable of any text type, and `cast_taken` makes that PLS-00382, as measured. Give another way which runs, such as assigning N to a variable of VARCHAR2 (`V := N`), and test that.

Closed: the four points of the late review of T0840, the fourth as a probe.
- Blanks: `'Jan  5 2024'` with `Mon  DD YYYY` runs, 32 there is ORA-01847. The other rows of the new tests, and the rows of dates-of-texts.txt which have blanks or left out punctuation, were traced by hand through the new code and come out as expected.
- Each of the seven refusals is reached by a test, which also compares the message with the guide in three languages.
- `'Jan 5 2024'` with `Mon  DD YYYY` ran before c6e28c474 and stays refused: right by the rule that blanks are left out only where all digits are there, and the guide has it. `'5-1-2024'` with `DD - MM - YYYY` is the same case. The probe has both; take back what Oracle takes.
- Not measured yet, so open until the probe: that more blanks are nothing, and the CAST in a function in a loop.

## Review

### Second look at T0851.patch (2026-12-27 18:37): PASS

By reading; not compiled. The guide (en, zh, ja) and the test have `V := N`, and all three guides say what N and V are. Open until the box: the tests and probe 1.

### Commit 1c8ff1bdf against the reviewed patch (2026-12-27 21:01): PASS

By reading; nothing was built or run.

- The new rows of dates-of-texts.txt are those of the probes 1 and 2. `match_punctuation` follows them, and dates_of_texts_as_measured compares all 300. TO_CHAR of a text with a format, of a national text, with NULL and with a format of dates is as measured.
- Refused still: YY, no year, no month, each with a test which compares the guide in en, zh and ja.
- The heading of the RAW values in the guide was above the dates in this commit; e31e013c5 puts it right in en, zh and ja.

Can wait: docs/evidence/plsql.md (en, zh, ja) has `'2024 -1'` with `YYYY HH24` as 1 o'clock. Oracle does that, but the interpreter refuses it, as there is no month. Take `'2024-01-31 -1'` with `YYYY-MM-DD HH24`.
