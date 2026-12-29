---
id: T0758
title: Pro*COBOL Java - an EXEC SQL statement longer than 65535 bytes of UTF-8 makes a Java literal that does not compile
short: 超长 SQL 的 Java 翻译
batch: 296
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0758-t1087
branch: t0758-t1087
size: S
estimate_h: 0.5
actual_min: 0
progress: 100
depends: [T0725]
---

## Brief

Found by reading in T0725 (tasks/T0725-java-json-xml-statements.md), not tested. T0725 split long literals for JSON and XML; do the same for SQL and PL/SQL text. First prove it with a test (a long PL/SQL block with kanji). Check other long literals too (VALUE, DISPLAY).

## Cases

| # | situation | expected | row |
|---|---|---|---|
| 1 | block of PL/SQL with kanji, over 65535 bytes | as a short one | PST-175 |
| 2 | query of ASCII over 65535 bytes | as a short one | PST-175 |
| 3 | DISPLAY of many literals, with an item between two long parts; VALUE ALL of 70000 and MOVE ALL, bytes over X"80" | as run | test texts_longer_than_a_constant_of_java |
| 4 | backslash and u in a literal of a statement (found by reading: the comment above the constant had it, which javac reads as a character) | as run | PST-176 |
| 5 | JSON and XML statements | as before, by the same function | records_with_many_items |

- 2026-12-29 11:21: pages looked up in the Programmer's Guide 10.2 PDF: 6-6 (EXECUTE ... END-EXEC) and 5-6 (selecting rows), test renamed `..._6_6`; the query has OR instead of an IN list of 9000.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:11 → 2026-12-29 11:13 runtime-engineer (code only)

## Log

- 2026-12-26 20:23 pm: created from the report of T0725.
- 2026-12-29 11:13 runtime-engineer: `quoted` and `quoted_text` make `String.join` of constants of at most 8000 bytes (encoded.rs, `Literals`), so every long text is covered; `case` labels stay literals, as a long one is no `case`. Uncommitted on 0657ed1d4, never compiled. To run: `-p cobaltite-java --test sql --test programs --test markup`, then the java suite, `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`, precheck 0657ed1d4. The proof that main fails: the new tests on main's code (stash the four files in src).

- 2026-12-29 11:38: review 1 worked in: the test expects `+0007`. DISPLAY, STRING and texts with repeated parts go through `concatenated` (encoded.rs): over 30000 characters of code they are `String.join` of groups, so that no recipe of javac passes 65535; test `literals_with_items_between_them_longer_than_a_constant_of_java`, row SRL-008. Now in the tree koopa-rs-t0758-t1087 (branch t0758-t1087); the commands of the run are in T1087's file.

## Review 1 (RETURN)

T0758: **RETURN** (one test that will be red; the code itself is fine). T1087: **PASS**, with notes.

Read only: neither tree was compiled and none of its tests ran. I ran small trials with the old main binary (without these changes) and with cobc 3.2. I found no compile error in either diff.

T0758 (/home/demo/Workspaces/koopa-rs-t0758-long-sql)

**Holds up**
1. `crates/cobaltite-java/tests/sql.rs`, `statements_longer_than_a_constant_of_java_6_6`: the first assertion expects `"00007\n"`, but it has to be `"+0007\n"`.
   - `N` is `PIC S9(4) COMP`, and `model_with` in the included `cases.rs` sets `Shown::Readable`.
   - The same helper with Pro*COBOL gives `"+0003\n"` for `I`, which has the same picture (`crates/cobaltite-interp/tests/sql/cases.rs:1162-1163`).
   - The test stops there, so its second half, the long query, is not reached. PST-175 names this test.

**Checked, nothing found**
- `Literals`: sizes, surrogate pairs kept together, and `\\` before `u`.
- `case` labels: `statements.rs:1594` falls back to IF for a `String.join`. Those in `calls.rs:402` and `objects.rs:731` are names, which are short.
- `\u` in the comment above a statement, and comments of the source (`comments.rs` already replaces it).
- The answer key `EXECUTE DECLARE ...`, and docs in en, zh and ja.

**Notes**
- `DISPLAY` or `STRING` with items between many long literals: my understanding is that javac puts all constants of one `+` into one recipe. Pieces of 8000 with items between them could then still pass 65535. This is a doubt, and only for very long statements.
- PST-175 and PST-176 say "not looked at" for compiled.

T1087 (/home/demo/Workspaces/koopa-rs-t1087-program-id)

**Nothing holds up**
- **Pages:** HRLHLHPDFX02 (ED 2.1 en) says "The content of the literal must follow the rules for formation of program-names". HRLHLHPDF902 gives entry names the same rules. Both support refusing `c"SUB\n"` and `x"00"`.
- **Effect told:** programs with those names ran before (tried with the old binary). `docs/using/calls.md` says so in en, zh and ja, with what to do.
- **Tests at the place:** PROGRAM-ID and ENTRY each have one for a control character and one for no character.
- **Look-alikes:** plain words such as `XSUB` or `CUST` are not taken as literals.
- **Expected output:** CALLS-381 and CALLS-384 give the expected output with the old binary when the prefixes are removed.

**Notes**
1. **Row numbers clash, to settle before the join.** CALLS-378 to 388 are also used, for other cases, in the worktrees of T0960, T0941, T0885 and T0886. They are free in batch294, which goes from 377 to 401. GRF-087/088 and PST-175/176 are free in batch294 and in all `koopa-rs-t*` worktrees.
2. **GC and IBM: run and graph now differ for `PROGRAM-ID. X"535542"`.**
   - The run takes the name SUB (`ir/entries.rs`, through `self.literal`). cobc 3.2 also calls it by `CALL "SUB"` (measured).
   - `characters_of` in `semantics/calls.rs` takes `X` only where the dialect has a library, so `Program::name`, graph and index keep `X"535542"`.
   - The graph was already like that; what is new is that the run finds the program. `design/calls.md` says both have the same name, which is true only for MF.
   - Either extend `characters_of` for GC or limit that sentence. There is no row for `X"…"` in GC; CALLS-388 covers only `Z`.
3. **GC and IBM: the new refusals cite Micro Focus pages.** cobc 3.2 also refuses `x"00"` ("name cannot be empty"), so the result is right for GC, but the source named is not.
4. **`docs/using/calls.md` names only the MF pages.** The changed names in GC and IBM (`Z"SUB"`, `X"535542"`) are not mentioned.

Proposed line for `cases.md`: "A new expected output in a test with a shared helper: compare it with an existing test of the same item and helper (sign, digits, `Shown::Readable`)."

## Review 2 (PASS)

Read only; nothing was built. "Run" = main's `cobaltite run` of Dec 29 00:53, older than all three trees. What Java does in b294 is from reading the diff, not from a run.

| Task | Verdict |
| --- | --- |
| b294-fix-rest, f206bc639 | **RETURN** |
| T0993, uncommitted on 569d9b11d | **RETURN**, two points |
| T0758 and T1087, uncommitted on 938f819da | **PASS** by reading |

b294-fix-rest: RETURN

**1. Java now stops programs which run carries to the end, and says "T is used" when it is not.**
- Cause: `given_before` (/home/demo/Workspaces/koopa-rs-b294-fix-rest/crates/cobaltite-java/src/missing.rs:231) checks every place of each operation in the statement's first block. `later` holds only operations of later blocks. For a CALL, `is_always_used` guards this case and the CALL is refused. The first program has no such guard.
- Each line below is the only statement between `DISPLAY "in"` and `DISPLAY "after"`, with `USING Q T`, W "x", K 0. Run reaches `after` in all of them:

| Statement | Run | File |
| --- | --- | --- |
| `SET P TO ADDRESS OF T` | null address | u6 |
| `IF ADDRESS OF T = NULL DISPLAY "null"` (the usual test for a missing parameter) | `null` | u9 |
| `UNSTRING W DELIMITED BY "," INTO A T` | T not reached | u1 |
| `STRING "abcdef" T DELIMITED BY SIZE INTO A`, also with ON OVERFLOW | overflow before T | u2, u3 |
| `COMPUTE C = 1 / K + Q ON SIZE ERROR …` | the phrase | u5 |
| `DIVIDE 1 BY K GIVING C Q ON SIZE ERROR …` | the phrase | u5b |

- Files: `/tmp/claude-1000/s/124976812947/scratchpad/b294/u*.cbl`. The old Java translates u1, u5, u6 and u9 (I read the output), so these are not refusals.
- Remedy: ADDRESS OF a parameter is no use, in statements and conditions. Operations which are not `is_always_used` get `mayBeGiven`, or better a check at the real place. Plain uses such as `COMPUTE C = 6 / Q` must keep `given`, as the new test expects. `is_always_used` counts `Point` as always used, so check the address case for CALLs too.

**2. A use which is not seen: Java still goes on without a word.**
- `SELECT F … FILE STATUS T`, T a missing parameter, `OPEN INPUT F` (u10): run ends with "T is used, but the program was called without it".
- `operation_places` has no arm for OPEN, so no check is made. Look at RELATIVE KEY, ASSIGN and the like too.
- The new line in docs/using/java-calls.md:27 (en, zh, ja) says the run ends where a parameter is used, which is false here.

**What you asked about**
- LENGTH OF and FUNCTION LENGTH: run goes on. I found nothing in the diff that stops Java, but no test has them.
- INITIALIZE: run ends there too, so stopping is right.
- `IS OMITTED` in the first program: run refuses it with its own message; no change found.
- Passing T on to a program that does not exist, with ON EXCEPTION: run goes on, the old Java refuses to translate it. No change.
- With a description: `main` sets the number given, and every parameter has its field. I found no fault. Programs called by another keep their own number.
- **`mayBeGiven` does not stop before anything runs.** It stops at the statement, after earlier output; its own test expects `in`. The guide says so. But `READ F INTO T AT END …` on an empty or missing file, which ran before, now ends as "not supported". The guide should name READ INTO, the common case.

**Tables (notes)**
- The three `sorted#*`, `sorting#*` and `binary_sequential_in_a_sort…#*` lines are wider than needed. They accept any difference of messages in every program of those tests, also later ones. Use the ids, as the other lines do. The fourth `*` (`first_program_without_a_parameter_it_need_not_use…`) covers one program and is fine.
- not_yet.tsv: `" which is shorter than its "` and `" parameters of its page: "` are short texts. Each comes from one place today (crates/cobaltite-rules/src/libraries.rs:191 and :168), so the causes hold.

T0993: RETURN

1. **DE-EDIT"1" is ignored without a word in the SCREEN SECTION.**
   - HRLHLHPDF501: at ACCEPT the data is moved to the TO or USING item, and "conversion and de-editing are done if necessary". HRLHLHPDF50C: FROM moves data to the screen item.
   - These moves do not go through `move_to`: /home/demo/Workspaces/koopa-rs-t0993-294/crates/cobaltite-ir/src/screens.rs:670 and :1038, and `move_item` in crates/cobaltite-interp/src/screens.rs:108. They still follow the picture.
   - Example: `$SET DE-EDIT"1"`, `05 PIC ZZZZ9 TO N`, ACCEPT; or `05 PIC 9(5) FROM A` with A `909V99` holding 30456, which gives 00034 and not 30456. Before, the directive was refused as a whole.
   - Remedy: the same rule there, or UDI033 before the run, with a row and a test.
2. **`FP-ROUNDING"COB370"` is refused up to level 11 with a reason its own book contradicts.**
   - The message, the evidence page and MF.toml say that cyadir up to level 11 has only VSC2 and OSVS. The dialect table in cyadir of Server Express 2.0 and 2.0.11 SP1 has `FP-ROUNDING"COB370"`, and so has our own list (crates/cobaltite-rules/directive-sets/MF.toml:905-912, for SX-2.0 and SX-2.2).
   - Take it from Server Express 2.0 on. cyadir of 4.0 SP2 has it too, which is better evidence for level 12 than the likeness to PERFORM-TYPE. ENTCOBOL, MVS and OS390 I did not find there, so their doubt stays as the author names it.

Checked, nothing found:
- The four store rules for COMP-1 and COMP-2.
- MOVE, CORRESPONDING, READ INTO and INITIALIZE with DE-EDIT"1" alike in the three ways.
- UDI033 tested at default and other levels.
- Old expectations: the marks went from `wrong` to `yes`, the outputs are unchanged.
- Compile errors.
- `Unspecified.java` and hashes.tsv still have to be regenerated (step 2 of the author's list).

T0758 and T1087: PASS by reading

The points of the last review are answered:
- **T0758:** `+0007` in the test. DISPLAY and STRING with items between long literals are split (SRL-008).
- **T1087:** rows are now CALLS-680 to 695, with no clash in the worktrees I searched. Graph and run take the same name for `X"535542"` in GC, IBM and Fujitsu (GRF-089). Refusals name the source of their dialect, and the guide names GC and IBM.

The runs in the task file are still needed before the commit.

Proposed line for cases.md: "A check put before a whole statement: which operands does the statement not reach (UNSTRING with few fields, STRING overflow, SIZE ERROR, ADDRESS OF), and which uses have no place in the list (FILE STATUS, keys)?"
- 2026-12-29 16:55 pm: reviewed; missing in the list of 296, added to the join as patch 21/23.
