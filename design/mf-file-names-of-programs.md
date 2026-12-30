# Micro Focus: a program called by the name of its file

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1560 to CALLS-1590, and GRF-142 of [cases/graph-and-dataflow.tsv](cases/graph-and-dataflow.tsv). The letters of a name: [mf-names-of-programs.md](mf-names-of-programs.md). How a CALL works otherwise: [calls.md](calls.md).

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
3. The file has no `PROGID-INT-NAME`, and no `INT`, `GNT` or `OBJ` with a name.
4. The basename has no `.`, `/`, `\` or `$`: in a CALL these begin an extension, a folder or a variable.

The source is the file given to the command. `base_of_file` takes the file of the first word, which is a copybook where `COPY` brings the PROGRAM-ID: both go to the outermost file of the chain of COPY statements.

A program without PROGRAM-ID has the basename as its own name (CALLS-1356, 1357) and needs none of this.

## Which program

`by_file(programs, rules, windows, name, is_dynamic) -> Result<Option<usize>, String>` in `crates/cobaltite-runtime/src/programs.rs`, for `Named` with a new `file_name()`. Run, compiled programs and Java ask it, and nobody compares file names in another place.

- Nothing if the rules are not those of Micro Focus.
- The name goes through `ProgramNames::referenced`, as for a program: capitals with `NOCASE`. It is compared with the letters of the file; on Windows (`Program::windows` is `Some(true)`) in any letters. Where the platform is not known the letters count, as such a name is found on both.
- So `foo.cbl` is not found with `NOCASE` on UNIX: the name is `FOO` (HRCDRHCDIR1R).
- Two files of that name: `there are several programs FOO`, as for programs. Which one is loaded depends on `COBPATH`.

It is asked **last**, only if all of these have nothing: programs and entry points by their names, a class extension, a routine of the library, executed or not (`libraries::routine`), and `Answering::answers` (the description of the input, unit test, SQLLIB, DL/I, OpenTP1, MQ). Before it ends a run with a description which does not tell of the name, and before the phrase. So no statement which finds something today finds another program.

`look` and `judge` of `letters.rs` are not changed: they come first.

## Two names in one run

The run keeps for each program with a `file_name` by which name it was called, `Option<ByName>` with `Own` and `File`, at first `None`.

| Statement | `None` | the same name | the other name |
| --- | --- | --- | --- |
| CALL by a name | noted | goes | the point UCA083 |
| CANCEL by a name | does nothing, as the program was not called | cancelled; `None` again | the point UCA083 |

- The start of the main program notes nothing. A CALL of a pointer and one of an ENTRY neither: they give no name of the file.
- It is asked when the program is found, before the arguments are compared and before anything of it is executed.

| Field | Value |
| --- | --- |
| Code, name | UCA083, `unspecified.calls.two-names-of-one-file-mf`, class `unknown`, scope `MF`, no value |
| Text | `not supported: CALL of FOO, the file name of the program BAR, which this run has called as BAR: what two names for one file give depends on the operating system (HRLHLHPDF804); use one of the two names in every CALL and CANCEL` |
| The other way | `not supported: CALL of BAR, the name of a program which this run has called by its file name FOO: …`, the rest the same; `CANCEL of` for a CANCEL |

## In each way

| Way | Where |
| --- | --- |
| Lowering | `file_name` in `lower.rs` beside `name` |
| Run | in the CALL after the class extension and before `call_described`; in CANCEL where `find` gives nothing. The names used: a field of `Machine` |
| Compiled | `cbl_find_by_file(ctx, caller, name, len, what)`, before `described` in `call_finding` for `Finding::Nothing` and in the branch for an item, with a `switch` over the programs with a `file_name`, each by `call_found`. A literal which no file name fits, by the comparison above, has no such code. CANCEL: in `cbl_find_program` with `is_cancel`, and for a literal which finds nothing but a file. The names used: a field of `Ctx`, noted by `cbl_called_by` where `call_found` goes to a program with a `file_name`. `VERSION` up by one |
| Java | `call_missing` for a literal, before `not_given`; for an item in `default ->`, before the line for a description: `if (Cobol.isFile(name, "FOO", anyLetters))` with the CALL in it. `Cobol.Names` has the names used, set back by `start` |
| What asks before the run | `can_find`, `can_miss`, the `find` of `keep_links_to_copies` and `refused_calls` in `cobaltite-ir`; `called_by_literal`, `seen_from` and `by_item` in Java, from which it knows what can be running |
| check, lint, data flow | `Linker::find`: after `named`, and if no routine has the name, the units with that `file_name`, by the letters of `Wanted`; `is_there` too |
| Graph | `file` in the summary of a program; `Scopes::reached` with nothing found asks a map of them. `FORMAT` up by one |

`LINK` and `XCTL` of CICS name a program of their table and stay. An `entryCallback` calls as a CALL without a phrase.

## Known limits

- **What is loaded is not looked at:** not yet, as all sources given count as loaded. A program of another file which has the name by PROGRAM-ID is taken before the file (CALLS-1572), and with two programs of one PROGRAM-ID the one whose file has the name too is not preferred (CALLS-1573).
- A name with a folder or an extension, `"lib/FOO"` or `"FOO.int"`, finds nothing: not yet, for programs by their own name neither (CALLS-1575).
- With `CASE` and `PROGRAM-ID. sub.` in `SUB.cbl`, `CALL "SUB"` with a phrase is the point UCA082 (CALLS-1564), as long as that name has two readings.
