# Library routines of Micro Focus: byte-stream files

What `CBL_CREATE_FILE`, `CBL_OPEN_FILE`, `CBL_READ_FILE`, `CBL_WRITE_FILE`, `CBL_CLOSE_FILE` and `CBL_FLUSH_FILE` do. The rules are in `crates/cobaltite-runtime/src/byte_files.rs` for the interpreter and compiled programs, and in `CobolByteFiles.java` for Java. Cases: [cases/mf-library-byte-streams.tsv](cases/mf-library-byte-streams.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-byte-streams). The CALL itself: [mf-library-text-logic.md](mf-library-text-logic.md#steps).

## Purpose and limits

- Files read and written by offset and count, without records.
- The locks on bytes (`CBL_GET_RECORD_LOCK`, `CBL_TEST_RECORD_LOCK`, `CBL_FREE_RECORD_LOCK`) are not here.

## Data and states

| Parameter | Type | Values |
| --- | --- | --- |
| filename | `X(n)` | ends at a space or `x"00"`; with spaces inside in quotation marks |
| access-mode | `X COMP-X` | 1 read, 2 write (deny-mode 0), 3 both, plus 64 for more than 4 GB; `CBL_CREATE_FILE` also 0, as 2 |
| deny-mode | `X COMP-X` | 0 reading and writing, 1 writing, 2 reading, 3 nothing |
| device | `X COMP-X` | 0 |
| file-handle | `X(4) COMP-5` | written by create and open |
| file-offset | `X(8) COMP-X` | from 0, without 64 to 4,294,967,295; written by a read with flags 128 |
| byte-count | `X(4) COMP-X` | the whole range |
| flags | `X COMP-X` | 0; for reading also 128, which gives the size of the file |

- **A handle** is a number of the run unit: a called program can use it, and `CANCEL` does not close it. It is open until close or `STOP RUN`.
- **`RETURN-CODE` has three states** after a call: a number; "not 0, number not told"; "not told". In the second a comparison with 0 is known. Every other look at a number which is not told is the point of its row: `DISPLAY`, `MOVE`, passing it on, the exit status at `STOP RUN`. A new value ends the state: `MOVE`, a CALL of a program, a routine without `RETURNING`. A logic routine and a CALL with `RETURNING` leave it.

- **What is not told is a mark** on the bytes of the item, as for undefined bytes (`Marks::mark_point`), with the point and whether the status is a failure. A `RETURN-CODE` which goes from a called program to its caller takes the mark along (`Marks::pass`). In Java `RETURN-CODE` is a field: an area `codeMarks` beside it has the marks.
- **The lock of other runs** is that of COBOL files, `.cobaltite-lock`, taken together by those which only read and deny no reading, else alone. `.cobaltite-bytes` beside it tells that the deny-mode of one which has it would let others in.

Only the bytes which a routine reads in a call have to be known: [the accessor of all routines](mf-library-memory.md#the-bytes-which-a-routine-uses).

## Steps

1. The name: end, quotation marks, then the mapping of file names, as for `OPEN`.
2. With `--input`: is the file named there, or is there `other-files = "environment"`.
3. Modes, device and flags; the deny modes of the other handles of this run and of other runs.
4. The file. A failure leaves handle and buffer as they were.

## Decisions

- **`RETURN-CODE` has the file status as two bytes**, the first one times 256 (HRCLRHCALL7J, HRCLRHCALL04). It is always the ANSI'74 status, else 9/nnn: 12592 at the end of the file, 14605 for a missing file, 14657 for a denied one.
- **`CBL_CREATE_FILE` takes 1, 2 and 3** (HRCLRHCALL1O). The older chapters have only 0, which runs too.
- **A read over the end gives the bytes there**, as the example needs it (HRCLRHCALL7C); its `RETURN-CODE` is not told.
- **A read with flags 128 leaves the buffer as it was**, in run, compiled programs and Java, without a mark and without a point (MLB-020). The page has only the size in `file-offset` (HRCLRHCALL3K). A published result of the vendor's knowledge base has status 0 and "no data is received into his input buffer", until flags was 0 (community.rocketsoftware.com, article 18676, KB 7148, 2013); its program is told and not shown, and no release is named. Bytes which were not known before are not known after it: memory of `CBL_ALLOC_MEM` (`UCA072`) and the details of a missing file (`UCA059`, MLM-116).
- **With a literal whose first byte is `X"80"` for flags, the analysis leaves the buffer as neither read nor written** (MLB-020, MLB-042, MLM-136; HRCLRHCALL3K and the published result above). `first_byte` in `crates/cobaltite-semantics/src/calls.rs` reads the literal of the fourth argument: `X"80"`, `X'80'` and `X"8000"` are 128; a numeric literal is passed in 4 bytes of COMP-X (HRLHLHPDF804), so `128`, `H"80"` and `0` begin with `x"00"` and are an ordinary read; `X"00"` is 0; a quoted literal whose first byte is above 127, as UTF-8 `"é"`, gives `None` and is not 128 (its `file-offset` stays `Changed`, as for flags in an item). The passing phrase of the literal does not change it (`BY CONTENT X"80"` is `X"80"`), and a routine name in an item whose value is `CBL_READ_FILE` resolves to the routine and has the same result as the literal name. With a literal first byte 128, `of_routine` returns `Does { writes: true, extent: 8, ..Default::default() }` for `file-offset`, `Does::default()` for `byte-count` and `buffer`, and the `Usage::Read` of the handle and of the flags as before. With flags in an item or in a level-78 constant the value is not known to the analysis: the buffer is `Written` and `file-offset` is `Changed` (update); for an item that is right, for the constant it is a known limit.
- **Every reader of `of_routine` follows the same answer; no other place decides whether the buffer is written** (MLB-020, MLB-042, MLB-081, MLB-082):
  - the graph (`library_direction` in `crates/cobaltite-graph/src/data.rs`): no `USES` edge from the CALL to the buffer (also not for a group, a part or a table element), no `DEFINES_INTO` and no `REACHES` from the CALL; a definition from a `MOVE` still reaches a later `DISPLAY`. The `PASSES` edges of a user program's arguments, forward and back (`crates/cobaltite-graph/src/calls.rs`), are added for every `BY REFERENCE` argument and stay. For an item forwarded through a called program (`A` in `MAIN` passed as `P` of `SUB`), `USES` on `P` in `SUB` disappears; `PASSES` stays both ways. A `BY CONTENT` argument has no `Use.argument` and its graph edge (read for the buffer) does not change.
  - check and lint (`Linker::effect` and `findings` in `calls.rs`): a buffer without a value read after the CALL is `DAT003` at the use (`BUF is used, but never given a value`; info and exit 0 in `check`, the warning `DAT003` and exit 1 in `lint`); read before the CALL, `DAT003` at the use only (the pending `DAT002` at the same use is skipped because the item is done); `MOVE "WORLD" TO BUF`, the CALL, `STOP RUN` keeps `DAT001` at the `MOVE`; a `MOVE` before and a use after, a buffer with `VALUE`, or the CALL with no other use is silent. In a caller, an item passed to a program which forwards its parameter to the buffer gets `DAT003` at its use (`settle` and `passed`).
  - `calls::passed` gives the buffer `Done { reads: false, writes: false }`, and `settle` gives the parameter of the called program neither reads nor writes.
  - `cobaltite sql` (`apps/cobaltite-cli/src/sql.rs`) builds `Passed::default()` and is unchanged.
  - ProgramFlow (`crates/cobaltite-backend/src/semantics.rs` with `dataflow.rs`): the transfer of a CALL is for the program it calls, aggregated over its arguments. A direct `CALL "CBL_READ_FILE" USING H OFF CNT X"80" BUF` stays `reads: true, writes: true` (the routine reads the handle and writes the file-offset); a caller whose item reaches the routine only through `CALL "SUB" USING A`, where `SUB` forwards `P` to the buffer, changes from `reads: true, writes: false` to `reads: false, writes: false` (`Way::None`), only control.
  - `cobaltite uses` (`apps/cobaltite-cli/src/semantic.rs`) prints the `Access::Any` of the `Use` and still lists the CALL line under `set or used` for the buffer; it does not read `of_routine` and stays as it is.
  - run, compiled programs and Java are unchanged: their flags-128 result is settled in `crates/cobaltite-runtime/src/byte_files.rs` and `CobolByteFiles.java`; IR, LLVM, the native back end, the interpreter and Java have no static flags logic (`crates/cobaltite-ir/src/undefined.rs` and `library.rs` read the parameter table, not `of_routine`).
  - Update the doc comments: `asks_size` in `calls.rs` and `library_direction` in `data.rs` also name the buffer; `keeps_offset` in `calls.rs` is true only for a literal with a first byte which is not `X"80"` (`first_byte` gives `Some(b)` and `b != 128`), so a quoted literal whose first byte is not ASCII, as UTF-8 `"é"`, gives `keeps_offset` false and `file-offset` stays `Changed` (update); its comment says this (the old sentence about a literal whose first byte is not `X"80"` is false for that literal).
- **`CAL002` of an argument passed `BY CONTENT` follows the same flags** (MLB-083). The flags are computed once in `calls.rs`, before `misused`:
  `let flags = arguments.as_ref().and_then(|a| a.get(3)).and_then(|f| f.place.child_named("literal")).and_then(|l| first_byte(&text_of(&l)));`
  `let (keeps_offset, asks_size) = (flags.is_some_and(|b| b != 128), flags == Some(128));`
  and `asks_size` is passed to `misused` (its only call site). In `misused`, `is_changed` of a parameter is: `matches!(q.usage, Usage::Changed | Usage::Written)` and then for `(e.does == libraries::Does::ReadFile, q.name)`: `buffer` -> `!asks_size`; `file-offset` -> `asks_size`; any other parameter -> `!(e.does.is_byte_stream() && q.usage == Usage::Changed)`. So a buffer `BY CONTENT` has `CAL002` with `X"00"`, `128`, `H"80"`, `0`, flags in an item and a level-78 constant, and none with `X"80"`, `X'80'`, `X"8000"`; a `file-offset` `BY CONTENT` gets `CAL002` with `X"80"`, `X'80"`, `X"8000"` and none with the other literals or with flags in an item or a level-78 constant (a known limit). `CAL002` is a remark of check and a warning of lint, and never refuses a CALL. The comment "asks by an item" is replaced by one which says this.
- **`byte-count` 0 extends a file at every level** (HRCLRHCALL57). No page tells what the new bytes hold; they are `x"00"`, as the system makes them.
- **A program of the user with the name of a routine is called instead of it**, as for the other routines.
- **`--input` counts for these routines as for `OPEN`.** Without it the file is that of the system.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| `UCA051`: `RETURN-CODE` of a read over the end | MLB-021, 051, 052, 076 | 0 |
| `UCA053`: the number of a failure | MLB-035, 047, 048, 054, 058, 059, 061 | 9/nnn of the run-time error which fits, in the row |
| `UCA054`: a write behind the end of the file, which leaves a gap | MLB-030 | `x"00"` in the gap |
| `UCA055`: a value which the page does not allow: modes, device, flags, a count larger than the buffer | MLB-007, 010, 023, 027, 046 | none |
| `UCA056`: the file is open by a COBOL `OPEN` of the same run | MLB-012 | none |

No refusal is added, moved or changed by the static analysis of flags: every new message is a remark of `check` and a warning of `lint`, and nothing runs before anything. Run, compiled programs and Java change no refusal.

## Programs which change

The analysis of a Micro Focus program changes, and only with a literal whose first byte is `X"80"` in the flags of `CALL "CBL_READ_FILE"` (`X"80"`, `X'80'`, `X"8000"`): `check`, `lint`, the graph, `calls::passed` (public, in `cobaltite-semantics`) and the ProgramFlow data flow (backend `semantics.rs` with `dataflow.rs`). No program stops; run, compiled programs, Java, `cobaltite uses` and `cobaltite sql` are unchanged.

| Program (Micro Focus) | Before | Now | What to do |
| --- | --- | --- | --- |
| buffer without a value, read after the CALL | silent | `check`: `DAT003` at the use, info, exit 0; `lint`: warning `DAT003`, exit 1; graph: no `USES` edge from the CALL | give the buffer a value, as `VALUE SPACES` |
| buffer without a value, read before the CALL | `DAT002` at the use | `DAT003` at the same use, one remark | give a value before the use |
| `MOVE` to the buffer, then the CALL, no use of it | `DAT001` at the `MOVE` | the same | the same |
| `MOVE` before the CALL and a use after, a buffer with `VALUE`, or the CALL only | silent | the same, silent | none |
| item passed to a program which forwards its parameter to the buffer, read in the caller | silent; graph `USES` on `SUB/P` write; ProgramFlow `A<SUB` | `DAT003` at the use in the caller; no `USES` on `SUB/P`, `PASSES` stays both ways; ProgramFlow `A-SUB` (none) | give the item a value |
| group, part or table element in the buffer position, no value, read after the CALL | silent; graph `USES` write on the item | `DAT003` at the use; graph: no `USES` on the item | give it a value |
| buffer passed `BY CONTENT` | `CAL002` | silent | none |
| `file-offset` passed `BY CONTENT` | silent | `CAL002` at the CALL | pass `file-offset` by reference |
| flags `X"00"`, `128`, `H"80"`, `0`, in an item, in a level-78 constant; `BY CONTENT` offset with those flags; another dialect | unchanged | unchanged | none |

In every row `calls::passed` gives the buffer `Done { reads: false, writes: false }` instead of `Done { reads: false, writes: true }` (`(Done reads, writes)` for the argument of the CALL).

## The guide

In the same commit as the code, in `docs/using/library-routines.md`, `docs/zh/using/library-routines.md` and `docs/ja/using/library-routines.md`, in the byte-stream section after the bullet "**After flags 128** the buffer has what it had before the call.":

- add the bullet, the same in the three languages (the Chinese and Japanese copies translate it with the half-width space between CJK and Latin letters, digits and code):

  **`check`, `lint` and `analyze` know that after flags 128 the buffer is unchanged.** `check` reports `DAT003` when a program reads the buffer after a `CALL "CBL_READ_FILE" ... X"80"` without having given it a value before (`BUFFER is used, but never given a value` at the use, info, exit status 0), also when the buffer is read before the `CALL` (`DAT003` at the use instead of `DAT002`); `lint` reports it as the warning `DAT003` and exits 1. An item passed to a program which forwards its parameter to the buffer is `DAT003` at its use in the caller, and the graph has no `USES` edge from the `CALL` to the buffer or to that parameter. Give the buffer a value, as `VALUE SPACES`, to silence it. With flags in an item or in a level-78 constant the `CALL` still counts as writing the buffer. With flags `X"80"`, a buffer passed `BY CONTENT` has no `CAL002`; a `file-offset` passed `BY CONTENT` has `CAL002`, as the size which it receives is lost.

- after it, three blocks in the same order in the three languages: the program, the command, the output:

  ```cobol
  identification division.
  program-id. SIZE.
  data division.
  working-storage section.
  01 file-handle pic x(4) comp-5 value 0.
  01 file-offset pic x(8) comp-x value 0.
  01 byte-count pic x(4) comp-x value 0.
  01 buffer pic x(5).
  procedure division.
      call "CBL_READ_FILE" using file-handle file-offset byte-count x"80" buffer
      display buffer
      stop run.
  ```

  ```
  cobaltite check --format FREE --dialect MF SIZE.cbl
  ```

  ```
  SIZE.cbl:11:13: remark: BUFFER is used, but never given a value [DAT003]
  ```

  and after the output: "With `01 buffer pic x(5) value spaces.` the command prints nothing and exits 0." (translated in the Chinese and Japanese pages).

- the tests run by the same commit (all in the existing test functions):
  - `apps/cobaltite-cli/tests/library_byte_files.rs::graph_and_check_of_the_byte_stream_routines`: keeps its `work("library-bytes-graph")` folders, `p/cobaltite.toml` (`[source] format = "free" dialect = "mf"`) and `DATA` constant with `01 h pic x(4) comp-5`, `01 off pic x(8) comp-x`, `01 cnt pic x(4) comp-x`, `01 buf pic x(5) value "HELLO"`; writes `p/src/m.cbl` for each source, runs `analyze --compress none --project p -o out`, `check --json --format FREE --dialect MF`, `lint --json --format FREE --dialect MF` (the CALL has `end-call` where SCP001 is not wanted) and `uses --format FREE --dialect MF`, and reads the JSON diagnostics and graph edges. It checks the graph `USES`, `DEFINES_INTO` and `REACHES` of MLB-042 and MLM-136; the `X"80"` `USES` list is `[("H", "read"), ("OFF", "write")]` and no `DEFINES_INTO` from the CALL; the literal forms (`X"80"`, `X'80'`, `X"8000"` no buffer edge; `X"00"`, `128`, `H"80"`, `0`, item `01 fl pic x comp-x value 0.`, level-78 `78 k value x"80".` and UTF-8 `"é"` unchanged); flags `BY CONTENT X"80"` and the routine name in `01 nm pic x(13) value "CBL_READ_FILE".` act as the literal; the `MOVE` that still reaches the `DISPLAY`; the group, part and table element. For MLB-081/082 it replaces `buf`'s `value "HELLO"` by no VALUE where the buffer is without a value, and checks the exact `check --json` and `lint --json` diagnostics (id, text, line, column, severity, exit code) for the after/before/MOVE/VALUE/CALL-only cases, the `uses` output line, and in a separate project folder (`work("library-bytes-sub")`, `main.cbl` and `sub.cbl` as in MLB-082) `check --json --format FREE --dialect MF main.cbl sub.cbl` and `analyze --project`: `DAT003` on `A` at the `DISPLAY` in MAIN, `USES` on `SUB/H`, `SUB/OFF` kept, no `USES` on `SUB/P`, `PASSES` both ways, and the `X"00"` control (no diagnostic, `USES` on `SUB/P` write).
  - `crates/cobaltite-semantics/tests/calls.rs::arguments_of_library_routines_which_are_executed`: the existing `program()` template has only A, B, V, W (X(8) VALUE 'SUB'), G, G1, G2, so add a local MF source for the byte-stream items: `01 H PIC X(4) COMP-5 VALUE 0.`, `01 OFF PIC X(8) COMP-X VALUE 0.`, `01 CNT PIC X(4) COMP-X VALUE 5.`, `01 BUF PIC X(5).`, `01 NAME PIC X(13) VALUE "CBL_READ_FILE".`, `01 FL PIC X COMP-X VALUE 0.`, `78 K VALUE X"80".` with `model_with(&source, Options::of(Dialect::MicroFocus))` and `calls::link_all(&[units_of(&source, Dialect::MicroFocus)]).1` for `calls::passed`. For `X'80'`, `X"80"` and `X"8000"` the `of_executed_routine` values are `[written, Some((false, false)), Some((false, false))]` for `file-offset`, `byte-count` and `buffer` (the buffer is `Some((false, false))`); `calls::passed` gives the buffer `Some((false, false))` and `file-offset` `Some((false, true))` with `X"80"`, and the buffer `Some((false, true))` with `X"00"`; the literal forms (including `X"80"` and UTF-8 `"é"`), flags `BY CONTENT`, `CALL NAME USING H OFF CNT X"80" BUF` (the routine name in an item), the user program named `CBL_READ_FILE` (a second program of that name in the same model), a refused CALL (`USING H OFF CNT X"80"` without the buffer, `None`) and GnuCOBOL (`None`).
  - `crates/cobaltite-semantics/tests/calls.rs::wrong_calls_of_library_routines_which_are_executed`: the `CAL002` cases of MLB-083 with a local source and the items above (`H` X(4) COMP-5, `OFF` X(8) COMP-X, `CNT` X(4) COMP-X, `FL` X COMP-X, `BUF` X(5) VALUE `"HELLO"`, `78 K VALUE X"80".`), `Dialect::MicroFocus` through `link(&[units_of(&source, Dialect::MicroFocus)])[0]`, asserting the exact finding list (one CAL002 text and no type remark) for buffer `X"80"`/`X'80'`/`X"8000"` (none), buffer `X"00"`/`128`/`H"80"`/`0`/item/level-78 (CAL002 for buffer), file-offset `X"80"`/`X'80'`/`X"8000"` (CAL002 for file-offset), file-offset `X"00"`/`128`/`H"80"`/`0`/item/level-78 (none) and file-handle BY CONTENT (none).
  - `crates/cobaltite-semantics/tests/dataflow.rs::way_of_an_argument_into_a_program_hrlhlhdpf602`: the existing `programs()` test cannot express it (its `check()` builds with `Options::default()` = `Dialect::Ibm` and its fixed DATA has no byte-stream items, so a direct `CBL_READ_FILE` would be `A<>CBL_READ_FILE*`, unsure). In this test, which already uses `Options::of(d)` and builds its own programs, add a section with `Options::of(Dialect::MicroFocus)` and the byte-stream items above: a direct `CALL "CBL_READ_FILE" USING H OFF CNT X"80" BUF` gives one Program transfer `CBL_READ_FILE` with `reads = true, writes = true` (Way::Both, not unsure); MAIN `CALL "SUB" USING A` with SUB `CALL "CBL_READ_FILE" USING H OFF CNT X"80" P` gives the Program transfer `SUB` `A-SUB` (`reads = false, writes = false`), with `X"00"` `A<SUB` (`reads = true, writes = false`), and `calls::passed` for `P`/`A` `Some((false, false))`/`Some((false, true))` respectively.
  - `apps/cobaltite-cli/tests/library_routines.rs::examples_of_the_guide_on_library_routines`: the three blocks equal in the three languages; after the `BYTES` output block they are blocks 14, 15 and 16, so the existing destructuring reads `&all[..14]` and `&all[17..]` and checks `all.len() == 23`; writes `SIZE.cbl`, runs the command, strips the work folder from the output path, compares the output and exit code 0, and repeats with `value spaces` (no output, exit 0). `library_routines_java.rs::examples_of_the_guide_in_java` reads only blocks 0 to 11 and stays as it is.
  - `apps/cobaltite-cli/tests/library_routines.rs::what_a_routine_changes_behind_its_item_is_told_by_lint_hrclrhcall53_hrclrhcall3k` stays green (flags in an item); no run, compiled or Java test changes.

## Known limits

- In Java the name of the routine has to be a literal, as for the other routines.
- Where the item of a status is not followed, as for a name in an item which the program makes from parts, or the item of `RETURNING` of such a `CALL`, the points `UCA051` and `UCA053` are asked at the `CALL`.
- **check, lint and the graph have a write of the buffer where the flags are not known to be 128:** `CBL_READ_FILE` with flags in an item or in a level-78 constant holding `X"80"` counts as writing the buffer (`write` in the graph) and as `update` for `file-offset`. For an item the value is not known and a write is right; for the level-78 constant it is a known limit (`first_byte` in `crates/cobaltite-semantics/src/calls.rs` reads a literal only). The same holds for a buffer passed `BY CONTENT` with those flags: `CAL002` is told for the buffer. The value which the buffer had before still reaches what comes after (MLB-020).
- A `file-offset` passed `BY CONTENT` with flags in an item or in a level-78 constant has no `CAL002`, though the flags can be 128 at run and the size written to the copy is lost; with the literal `X"80"` it has `CAL002` (MLB-083).
- Between two runs only files which are read with deny-mode 1 or 3 are open together. Where the deny-modes would allow more it is refused: the locks between runs know only alone and together.
- A file in a library (`.lbr`) and the locks on bytes: not yet, refused with the name.
- `CBL_FLUSH_FILE` gives -1 where the system cannot flush (HRCLRHCALL25). No system on which we run does that, so no case has it.
