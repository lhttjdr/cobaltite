---
id: T0994
title: Java - a stop by division by zero or a subscript has the message of run
short: Java 报错文字与 run 一致
state: blocked
priority: high
size: S
estimate_h: 2
owner: java-engineer
worktree: ../koopa-rs-t0994-java-error-texts
branch: t0994-java-error-texts
depends: [T0968]
claims: [crates/cobaltite-java]
progress: 90
batch: 295
---

## Brief

Defect 19 of T0896 (MDR-056 to 061, 131): division by zero and a subscript outside its table stop Java with the text of the Java library ("Division by zero", "Index 4 out of bounds for length 3"); place and status are right. The message of run in Java too, with a test which compares the ways. T0960 (place of errors in Java) is beside it.

## Log

- 2026-12-29 11:34 java-engineer: code, cases TABLE-500 to 504 and docs written; never compiled. Joined with T1058, T1077, T1097.

- 2026-12-29 11:40 java-engineer: the two doubts corrected in the joined tree (only there): numbers above an int, and a table in an area. Not compiled.

- 2026-12-29 11:45 java-engineer: the four points of the review corrected in the joined tree, staged, patch renewed. Not compiled.
  - areas.rs:613 (`as_deref().unwrap_or("FILLER")`); `Cobol.position(long)` returns an `int` at once.
  - Rows TABLE-500 to 517 are now TABLE-520 to 537 (table and cases); read the older numbers in this file so.
  - An argument which leaves its row: by reading, Java also stops for `C(1 I)` alone, as it passes a copy by `path`, which is strict. So the old TABLE-515 would have failed. Only shared storage goes through `area_of`. TABLE-535 now passes the table too (shared), TABLE-538 (alone) and TABLE-539 (S changes I) are `java wrong`, and table-bounds.md (en, zh, ja) names the exception.

## Time

- 2026-12-29 11:13 → 2026-12-29 11:34 java-engineer
- 2026-12-29 11:35 → 2026-12-29 11:40 java-engineer
- 2026-12-29 11:43 → 2026-12-29 11:46 java-engineer

## Result

Written, never compiled or run. In /home/demo/Workspaces/koopa-rs-join-java-294 (branch join-java-294 on 569d9b11d, staged, not committed); alone: /home/demo/.cobaltite/patches/batch294/t0994-java-error-texts-on-569d9b11d.patch.

- A field COBOL_SUBSCRIPTS of each class has the items with a subscript or a part of each statement; Cobol.told makes the words of run of the exception of the Java library: division by zero, a subscript outside its table, a part outside its item.
- Where a statement has several tables of one size with different subscripts, Java names all of them ("a subscript of A or B is 4").
- Tests: TABLE-500 to 504 compare the three ways; the texts of Java's own are gone from the cases of directives and strings and from messages.tsv.

### The common run of T1058, T1077, T1097 and T0994

One command, about 25 to 30 minutes, most of it three_ways (629 s) (cargo check first; it stops there on an error):

    bash /home/demo/.cobaltite/scratch-moved/join-java-294.sh <machine>

Logs in /home/demo/.cobaltite/scratch-moved/join-java-294/. It runs, each with --locked --no-fail-fast and KOOPA_JAVA=$HOME/koopa, in the tree join-java-294:

1. cargo check --locked --workspace --tests
2. cargo test -p cobaltite-cli --test table_cases --test directive_cases --test strings_cases --test file_cases --test call_cases --test arithmetic_cases --test with_data --test check_for --test lint --test analyze_sources --test graph --test graph_cases --test compile
3. cargo test -p cobaltite-java
4. cargo test -p cobaltite-semantics -p cobaltite-ir -p cobaltite-graph -p cobaltite-lint -p cobaltite-interp -p cobaltite-rules
5. COBALTITE_GOLDEN=full cargo test -p cobaltite-cli --test three_ways

Then three commits (T1058; T1077 with T1097; T0994), and on the committed branch:

    /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <machine> /home/demo/Workspaces/koopa-rs-join-java-294 'tools/dev/precheck.sh 569d9b11d'

To expect: cases with `java wrong` which are right now have to become `yes`; lines of messages.tsv which no program needs any more.

### The two doubts, corrected in join-java-294 (not in the single patch of T0994)

- places.rs: `occurrence`, `checked_occurrence`, `reaching_occurrence`, `as_int`. A subscript which can be more than an int goes through `Cobol.occurrence` with the words of run, a position or length through `Cobol.position` with words of its own. Numbers of occurrences for JSON, XML and ALL are no longer cast either (markup.rs, functions.rs).
- areas.rs `area_of`: a table with one subscript is checked by itself. [MF] In a table of tables, and with NOBOUND and NOBOUNDOPT, a subscript may still leave its row within what the item is in (as before, right by HRCDRHCDIR1H); `Cobol.reachingOccurrence` keeps the place from overflowing an int.
- calls.rs `held_place`: a part before a CALL is told as `X(s:l) is not within its N characters`. `checkPart` and `checkPartOrNone` cannot overflow.
- Rows and tests: TABLE-510 to 517, STF-310 and 311; guide table-bounds.md, "In translated Java", with its example in file_cases.rs (`subscripts_outside_as_the_guide_tells_hrcdrhcdir1i`).

## Notes for others

- Batch 294, tip 569d9b11d: check_for json_after_a_variable_table_hrlhlhpdf40f fails (check_for.rs:566). It expects MOVE G TO D to be refused where items follow an OCCURS DEPENDING ON with NOODOSLIDE; `slides` in ir/src/lower.rs takes such a group whole now. By reading, not run: micro_focus.rs:465 and 469 of cobaltite-interp/tests/markup expect the same refusal, and the comment on `place_by_items` still tells it.

## Review 1 (RETURN)

join-java-294 on 569d9b11d: **T0994 RETURN** (one compile error; the rest is right by reading). **T1058, T1077, T1097 PASS**: their review points are in.

By reading only: nothing was compiled and no test was run. Paths are below /home/demo/Workspaces/koopa-rs-join-java-294.

T0994: RETURN

**Holds up**
1. **Does not compile:** `crates/cobaltite-java/src/areas.rs:613`, in `clearing_up_to_count`.
   - `format!("the number of occurrences in {} is ", self.program.items[group].name)`: `items` is `Rc<Vec<DataItem>>`, and `DataItem::name` is `Option<String>`, which has no `Display` (E0277).
   - Fix: `.name.as_deref().unwrap_or("FILLER")`.
   - `cargo check` stops there, so errors which only a later step finds may still follow. I found no other in the diff.

**What you asked for, by reading**
- **`index_by`, `as_int`:**
  - A number which always fits an `int` gives the same code as before.
  - Others go through `Cobol.occurrence` with the whole expression, so TABLE-512 (10 to 20 digits, `j + 1`, `k - 2`) still runs.
  - Offsets above 1,000,000,000 stay in the expression.
- **`area_of`:**
  - TABLE-515 still runs: with two subscripts, `reachingOccurrence` lets 4 through, and `Area.part` checks what the item is in.
  - With one subscript, the strict check equals the end of the outermost table (`Reach::Table`, `Reach::Assumed`). `Reach::Record` still reaches further.
  - A number too large for the place cannot wrap to a valid one.
- **`held_place`:** the limits are the same as before (`1..=max`, and the part within its item). Only the words are new.
- **`told`:** it changes an index message only when the code of a program found the error, so arrays of the runtime keep their own text.
- **Speed:**
  - A subscript that fits an `int` costs nothing more. A longer one costs a static call with two comparisons, without an allocation.
  - `Cobol.position(long)` makes a `BigDecimal` on each call. That hits `X(I:1)` in a loop when `I` can be more than an `int`. Before, it was a cast or `Math.toIntExact`. Add `if (n == (int) n) return (int) n;` in front.

**Notes**
- **Still stops in Java, as before:** `CALL "S" USING C(1 I)` with `I` = 4, where S can change `I`. It goes through `held_place`, which is strict, while TABLE-515 without that change passes the item. `docs/using/table-bounds.md` says without exception that for Micro Focus "what is still in the outermost table is passed, as before". Name this exception there, or use `reaching_occurrence` with a case.
- **A wrong item can be named for a part:** `subscripted` finds the item by its size alone. If `Area.part` fails for a subscript, and another item of the same statement has a reference modification and that same size, the message names the other item. The run stops rightly; only the name is wrong.
- **Row numbers clash with other worktrees:** TABLE-500 to 505 are also in T1069, and CALLS-615 to 619 in T1061 (615 to 618) and in T1065 and T1103 (619). None of CALLS-615 to 619 is in batch294.

T1058: PASS
- `is_read_again` leaves out only subscripts and reference modification. Run, compiled and Java all ask it, and find place and length again.
- The case with the count above the maximum is there (CALLS-619, three ways), with its sentence in the English `move.md`. The subscripted sender has CALLS-618.

T1077: PASS
- `in_header` gives nothing for a class, and the operator is a unit.
- The refusal is tested with `run`, `compile` and `java`.
- An item in LINKAGE with AS too is one item (MFC-022). `design/mf-classes.md` says that LINKAGE wins where the two differ.

T1097: PASS
- Operators in a VALUETYPE-ID, in a nested class and alone in a file have a test (`operators_in_other_places_hrlhlhpdfx11`, MFC-023).
- `below` in `inherited.rs` now has the property and the iterator too.

After the fix T0994 needs no further review by reading, only the compile and the counts of the common run. As TABLE-500 to 517 and STF-310 and 311 have never run, their `yes` in the Java column is still only what is expected.
