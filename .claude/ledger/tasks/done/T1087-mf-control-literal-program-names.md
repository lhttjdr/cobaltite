---
id: T1087
title: CALL does not find PROGRAM-ID z"SUB", PROGRAM-ID c"SUB" or ENTRY z"E1"
short: MF：带前缀字面量的程序名找不到
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0758-t1087
branch: t0758-t1087
depends: [T1074]
claims: [crates/cobaltite-ir, crates/cobaltite-interp]
progress: 100
batch: 296
---

## Brief

Found in T1074 (its notes): run, compiled and Java; also CALL of z"SUB" is not compared with its prototype, and the language server index does not know ENTRY c"E1". Page first, rows, tests.

## Cases

HRLHLHPDFX02 (PROGRAM-ID can be a literal, whose content follows the rules of a program-name), HRLHLHPDF902 (ENTRY: the same rules), HRLHLHCLANU014F001 (Z and X, odd digits), 8kfo6_Dgq24rHRNIhKKfRg (C). Rows CALLS-378 to 388 in design/cases/calls.tsv, GRF-087 and GRF-088.

## Log

- 2026-12-29 11:21: code, tests, rows and docs written on the uncommitted diff of T1074 (when that is committed: `git reset --mixed <tip>`, so that only this task is left). Never compiled.
  - `calls::name_with_prefix` (semantics) gives the name; `Program::name` has it (build.rs), so graph, index and prototypes too. The run: `name_with_prefix` in ir/entries.rs. ENTRY is without the null.
  - New refusals: a control character in the name (`c"SUB\n"`), a literal without a character of a name (`x"00"`).
  - prototypes.rs and called_as.rs use `name_in`; the graph reads an odd number of hexadecimal digits by the rule of the dialect.
  - cobc 3.2 generates the function SUB for PROGRAM-ID Z"SUB" (CALLS-388).
- 2026-12-29 11:38: review 1 worked in. **The code is now in one tree with T0758: /home/demo/Workspaces/koopa-rs-t0758-t1087, branch t0758-t1087, on 938f819da (T1074, which is not in batch294 yet)**; the two old worktrees are superseded. Uncommitted, never compiled.
  - Rows CALLS-680 to 690 (were 378 to 388), new 691 to 695 (GC and IBM: X"535542", Z"SUB", X"00", X"5355420A") and GRF-089 (graph for GC, IBM, Fujitsu).
  - `characters_of` reads hexadecimal digits in every dialect, except with CHARSET"EBCDIC", as the run does; the clause of T1074 in docs/ai/graph-export (en, zh, ja) is shorter by that.
  - The refusal names its source by dialect: HRLHLHPDFX02, Enterprise COBOL 6.4 Language Reference p. 102, cobc 3.2 (measured: "name cannot be empty" for X"00", C which does not compile for X"5355420A").

## Common run of T0758 and T1087

W=/home/demo/Workspaces/koopa-rs-t0758-t1087; R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; M=<machine>

1. `$R $M $W 'cargo check --locked --workspace --tests'` (warnings)
2. `$R $M $W 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-backend -p cobaltite-java; cargo test --locked --no-fail-fast -p cobaltite-interp --test entries --test micro_focus_prototypes; cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases --test graph_cases --test library_routines --test compile; cargo test --locked --no-fail-fast -p cobaltite-rules --test design_cases --test manual_pages --test docs_contents'`
3. `$R $M $W 'export KOOPA_JAVA=$HOME/koopa; COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- --include-ignored --skip three_ways_worker --nocapture'`
4. Two commits: T0758 = crates/cobaltite-java, docs/*translation/java.md, design/cases/procobol-statements.tsv and source-characters.tsv; T1087 = all the rest.
5. `$R $M $W 'tools/dev/precheck.sh 938f819da'`

Also (from the review of T1074): prototypes.rs and called_as.rs still use `unquoted`, so a CALL of z"SUB" is not compared with its prototype; and the odd number of digits of an MF hexadecimal name (valid, HRLHLHCLANU014F001) is unknown to the graph: name it in docs/ai/graph-export/README.md or read it.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:15 → 2026-12-29 11:21 runtime-engineer (code only)
- 2026-12-29 11:33 → 2026-12-29 11:38 runtime-engineer (review 1, code only)

## Result

## Notes for others

- IBM with PGMNAME(LONGMIXED): lower.rs says that PROGRAM-ID X"..." or Z"..." "is not a literal". Read in the code, not run.
- PROGRAM-ID N"..." (national or DBCS literal) keeps its prefix in the name, so that no CALL finds it; not in this task. Read in the code, not run.
- `ENTRY "A" & "B"`: the graph takes the text between the outer quotes as the name (`unquoted` in calls.rs), while the run joins the literals. Read in the code, not run.

## Review 1 (PASS)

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
