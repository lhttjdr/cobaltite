# Micro Focus: a program called by the name of its file

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1560 to CALLS-1599, CALLS-1656 to CALLS-1662, CALLS-1904 and CALLS-1905, and GRF-142 of [cases/graph-and-dataflow.tsv](cases/graph-and-dataflow.tsv). The letters of a name: [mf-names-of-programs.md](mf-names-of-programs.md). How a CALL works otherwise: [calls.md](calls.md).

## Purpose and limits

`CALL "FOO"` and `CANCEL "FOO"` find the program of `FOO.cbl`, whatever its PROGRAM-ID, where nothing else has the name. Only for Micro Focus: the file with the statement and that of the program.

## What the pages say

| Question | Answer | Page |
| --- | --- | --- |
| What the literal or item has | "the Program-ID, the entry point name, or the basename of the source file (that is, the filename without any extension)" | `prcall` of Server Express 2.0, `user-guide-24` of COBOL for UNIX on HP MPE/iX 5.0 |
| The order | the entry points of all loaded programs, then the disk | the same |
| CALL, CANCEL | "a name which identifies a file that contains executable program code" | HRLHLHPDF804, HRLHLHPDF805 (ED 2.1 en) |
| `SET … TO ENTRY`, `ADDRESS OF PROGRAM` | the program-name or an entry-name; the externalized name. No file | HRLHLHPDFC03, HRLHLHCLANU045F012 (ED 2.1 en) |
| A source with several programs | the first goes to `source-file.int`, each later one to `program-id.int` | `cycomp` of Server Express 2.0, 6.3; `system-reference-1-45` of HP MPE/iX 5.0 |
| Two names for one file, in two CALLs or a CALL and a CANCEL | "operating-system specific" | HRLHLHPDF804 (ED 2.1 en) |
| Another name of the executable file | `PROGID-INT-NAME` takes it from PROGRAM-ID | HRCDRHCDIR9H (ED 2.1 ja) |
| Letters | on UNIX those of the file count, on Windows not | community.rocketsoftware.com, article 10994 (KB 4108, 2013) |

## The name of the file

`Program::file_name: Option<String>` of the IR, `ProgramMeta::file_name`, `Unit::file_name` of the semantics. One function gives it, `file_name` in `crates/cobaltite-semantics/src/build.rs`: the basename of the source with its letters, if all of this holds, else `None`.

1. `types.programs-named-by-file` is true: Micro Focus.
2. It is a program with a PROGRAM-ID, not contained, and no unit of the source is before it but prototypes, which are never executed. After a function or a class it is not the first.
3. `PROGID-INT-NAME` is not on. And `INT`, `GNT` and `OBJ` do not name another file (`INT` in `$SET`, where its page does not let it be, is taken with the warning `PRT003` and names it too: `apply_passing` of `settings.rs`; in `$SET` the three count only before the first program, and behind its beginning the program runs and the file keeps its name): the name behind the last `/` or `\`, without its extension, is the basename of the source, or there is none, as in `INT()` and `INT"lib/"` (HRCDRHCDIR3R (ED 2.1 ja)).
4. The basename has no `.`, `/`, `\` or `$`: in a CALL these begin an extension, a folder or a variable.

The source is the file given to the command. `base_of_file` takes the file of the first word, which is a copybook where `COPY` brings the PROGRAM-ID: both go to the outermost file of the chain of COPY statements.

A program without PROGRAM-ID has the basename as its own name (CALLS-1356, 1357) and needs none of this.

## Which program

`by_file<P: Named>(programs: &[P], caller: Caller<'_>, name: &str, is_dynamic: bool, is_routine: impl Fn(&str) -> bool) -> Result<Option<usize>, String>` in `crates/cobaltite-runtime/src/programs.rs`, for `Named` with `file_name()`. `Caller` is `rules`, `library` and `windows` of the program with the CALL. The same rules are in `by_file` of `crates/cobaltite-graph/src/calls.rs` (summaries), in `Linker::by_file` of `crates/cobaltite-semantics/src/calls.rs` (check, lint, data flow) and in `Cobol.LoadedAs.isFile` of Java for a name in an item, which takes `CobolLibrary.routine(library)` from the generated call.

- Nothing if the rules are not those of Micro Focus.
- Nothing for a name of a routine, whether it is executed or not, and whatever the mode of the run is: `libraries::routine` for the library, `services::is_routine` (now `pub`) for DL/I, SQLLIB, OpenTP1, the MQI and the unit tests. The caller passes the second as a function, as `cobaltite-runtime` does not know it. Check, lint and the graph have the same names from `libraries::RUN_TIME_ROUTINES` of `cobaltite-rules`, which a test of `cobaltite-description` compares with those.
- The name goes through `ProgramNames::referenced`, as for a program: capitals with `NOCASE`, small letters with `FOLD-CALL-NAME"LOWER"`. A literal has been changed by `MAPNAME` or `TRUNCCALLNAME` before, as for a program.
- It is compared with the letters of the file. Only on Windows with rules by which letters do not count (`has_case` is false) any letters do. So with `CASE` on Windows nothing is found in other letters, as for programs: two articles of the vendor stand against each other there (15896 and 480). Where the platform is not known, the letters count.
- So `foo.cbl` is not found with `NOCASE` on UNIX: the name is `FOO` (HRCDRHCDIR1R).
- Two files of that name: `there are several programs FOO`, for a CALL. Which one is loaded depends on `COBPATH`. A CANCEL does nothing then, as no CALL can have found one of them.

It is asked **last**: after programs and entry points by their names, a class extension, and a description of the input which tells of the name (`is_described`). It is asked **before anything looks at the arguments** or at the convention, before a run ends as the description does not tell of the name, and before the phrase. A program found so goes on as one found by its name. So no statement which finds something today finds another program.

`look` and `judge` of `letters.rs` are not changed: they come first.

## Two names in one run

For each program with a `file_name` the run keeps by which name it is there, `Option<ByName>`, `Own` or `File`. It is a part of what is loaded: each link level of CICS has its own, set aside and taken back where `loaded` is (`crates/cobaltite-interp/src/cics.rs`, `crates/cobaltite-native/src/levels.rs`).

| How the program comes in | Noted |
| --- | --- |
| CALL by its own name, CALL of a pointer, start of the main program, LINK and XCTL | `Own` |
| CALL which `by_file` answers | `File` |
| CANCEL of it, end of the link level | `None` |
| CHAIN | `None` for all programs, then `Own` for the one which it starts (CALLS-1904) |

| Statement | `None` | `Own` | `File` |
| --- | --- | --- | --- |
| CALL by the own name | goes | goes | UCA083 |
| CALL of a pointer | goes | goes | goes, and `File` stays |
| CALL by the file name | goes | UCA083 | goes |
| CANCEL by the own name | as without a file name | as without a file name | UCA083 |
| CANCEL by the file name | does nothing | UCA083 | cancelled |

- So a program which uses no file name does all as before, a CANCEL of the main program and one after a CALL of a pointer too (CALLS-1581, 1599).
- An ENTRY of the program changes nothing: it can only be called after the program was.
- The point is asked when the program is found, before "called again before it came back", the arguments and anything of the program.
- `check --for` does not tell of UCA083: only the run knows what is there (CALLS-1660).

| Field | Value |
| --- | --- |
| Code, name | UCA083, `unspecified.calls.two-names-of-one-file-mf`, class `unknown`, scope `MF`, no value |
| Text, the file name second | `not supported: CALL of FOO, the file name of the program BAR, which this run has under its own name: what two names for one file give depends on the operating system (HRLHLHPDF804); use one of the two names in every CALL and CANCEL` |
| Text, the own name second | `not supported: CALL of BAR, the name of a program which this run has under its file name FOO: …`, the rest the same; `CANCEL of` for a CANCEL |

## In each way

| Way | Where |
| --- | --- |
| Lowering | `file_name` in `lower.rs` beside `name` |
| Run, CALL | `Machine::call`, branch `Callable::Described`: behind the class extension and before `if self.answers(&name)`. If `is_described` is false and `by_file` gives a program: `counts_prototype`, the note, and on with its `id` as from `Callable::Program` |
| Run, CANCEL | where `find` gives nothing, after `is_no_function`: `found_by_file` gives the program of the file or none for several; it is cancelled only if `there_by` has it |
| Compiled | `cbl_find_by_file(ctx, caller, name, len, what) -> i32`, which asks `found_by_file` (`is_described` and `by_file`), notes `File` and UCA083 and returns the id, or -1. In `called_by_file` (`call_finding` for `Finding::Nothing` and the branch for an item): behind `extension`, before `cbl_with_1024` and before `described`, whose first lines look at the arguments; a `switch` over the programs with a `file_name`, each by `call_found`. A literal which no file name fits has no such code. CANCEL by a name which finds nothing asks `cbl_cancel_by_file`. `tell_addresses` notes in the runtime when a kept parameter got a copy (`cbl_call_copies`, `cbl_note_kept_copy`) and ends a later call which omits it with `kept_copy` (`cbl_kept_copy`). `VERSION` is 56 |
| Java, literal | `call_missing`, behind the routines and before `not_given`, whose `check_given` looks at the arguments; the program goes on in `call_one` |
| Java, item | in `default ->`, behind the class extensions: `open_files` tests each program with a `file_name` by `Cobol.LoadedAs.isFile(name, file, fold, anyLetters, CobolLibrary.routine(library))`, with the name decoded and trimmed like the run (`Cobol.trimmedName`) and folded in ASCII; false for a routine name and true for a file by the same letters as `by_file`; then `refuses_routine` and the line for a description. `files_called_back` for "invoke" and `cancel_by_item` use the same test; a name which several files match throws `there are several programs`. In `tell_addresses` a kept parameter which gets a copy calls `Cobol.Area.pointTo(address, true)` and a later call which omits it throws the `kept_copy` text (`Cobol.Area.fromCopy`); the own name keeps its refusal by `keep_links_to_copies` |
| Java, `WHENEVER … DO CALL` | its own search at `calls.rs`, "WHENEVER ... DO CALL": the same as for a literal, `lacks_routine` before `by_file`. In run and compiled it is a CALL like others |
| Java, the note | `Cobol.LoadedAs.start` at the start of `main` (from `letters::start`), `calls`/`callsFile`/`cancels`/`cancelsFile`/`callsByPointer` before a CALL or CANCEL; UCA083 text from `two_names` |

## Who else asks for a program

| Place | The file | Why |
| --- | --- | --- |
| `can_find`, `can_miss` in `cobaltite-ir` | no | their callers ask for names of routines, before which no file comes: `library.rs` (`follow_statuses`, `refused_routines`), `mq.rs`, `opentp1.rs`, `emit/mq.rs`, `untold_arguments`; `described_data` of `emit.rs` keeps more items than it needs; `pointers.rs` asks for `ADDRESS OF PROGRAM` |
| `refused_calls` | no | a description of the input can answer before the file (`is_described`): a CALL which only a file has is not used for these refusals of a program found by its own name or an ENTRY |
| `keep_links_to_copies` | no | a description of the input can answer before the file; compiled programs and Java note at the call when a kept parameter gets a copy and end the later call which omits it with the interpreter's text (CALLS-1590) |
| `shared_names` | yes | `there are several programs FOO` for a CALL of a literal, before the run (CALLS-1574, 1660) |
| `open_letters` | no | UCA082 comes first |
| `called_by_literal`, `seen_from`, `by_item` of Java | yes | which programs can be running, and which are translated as called |
| `can_miss_program` of Java | yes | a CALL which finds a file has no phrase to do |
| `service_program` of `opentp1.rs`, `LINK`, `XCTL`, `START` | no | the names are those of a table of the system, which has programs (CALLS-1584, 1658) |
| `entryCallback`, "invoke" | yes | it calls as a CALL without a phrase |
| `entryCallback`, "active" and "finalize" | no | they ask for a program by its own name: [Known limits](#known-limits) |
| `Linker` of `cobaltite-semantics`: check, lint, data flow | yes | `find` and `is_there`, with nothing by name and no routine of the name: a second map of the separate programs by their `file_name` in capitals, then the letters by `Wanted`, or any of them where the program with the CALL is for Windows and letters do not count (`Unit::finds_any_file`) |
| `Settled` and `passed`: the editor, and the data flow of one file | yes | `Settled` has the units under the name of the file too, with a mark that it is the file; `settled` copies `Unit::file_name`. Else the editor would not know what check knows (CALLS-1661) |
| `Scopes::reached` of the graph | yes | `file` and `any_file` in the summary of a program; `FORMAT` is 28 |
| index: `find`, `export`, language server | not yet | [Known limits](#known-limits) |

## Known limits

- **CHAIN by the name of a file** is refused, though the page allows the name of the file with the program (HRLHLHPDF806): not yet, as the target is found by its PROGRAM-ID alone (CALLS-1905). `chain_by_file` of `runtime/src/programs.rs` asks `by_file` where nothing else has the name, in place of the phrase. For a literal `by_file` of `ir/src/chains.rs` asks it before the run, for run, compiled programs, `check --for` and Java; for a name in an item the statement does, in run and compiled programs.
- **"active" and "finalize" of an `entryCallback`** with the name of a file say that no such program is executing: not yet, as they ask by the own name alone (CALLS-1586).
- **The phrase of a CALL which is never done is still lowered:** with `CALL "FOO" ON EXCEPTION CALL "bar" USING Q` and Q an item of LINKAGE without USING, all ways refuse Q, though the phrase is never done (CALLS-1662): not yet, as the lowering does not leave out a phrase which is never done.
- **`find`, `export` and the language server do not know the file name:** not yet, as `ProgramEntry` of the index has names by PROGRAM-ID alone. `export` lists `FOO` in `external.csv`, and `find callers bar` lacks the CALL (CALLS-1591).
- **An ENTRY of a program which was not called** ends the run, though `prcall` goes on to the disk, where `FOO.cbl` is (CALLS-1598): not yet, as it needs what is loaded.
- **What is loaded is not looked at:** not yet, as all sources given count as loaded. A program of another file which has the name by PROGRAM-ID is taken before the file (CALLS-1572), and with two programs of one PROGRAM-ID the one whose file has the name too is not preferred (CALLS-1573).
- A name with a folder or an extension, `"lib/FOO"` or `"FOO.int"`, finds nothing: not yet, for programs by their own name neither (CALLS-1575).
- With `CASE` and `PROGRAM-ID. sub.` in `SUB.cbl`, `CALL "SUB"` with or without a phrase calls `sub` by the name of its file, as no program has the name `SUB` as written (CALLS-1564).
