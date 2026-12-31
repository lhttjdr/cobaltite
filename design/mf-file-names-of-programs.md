# Micro Focus: a program called by the name of its file

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1560 to CALLS-1599, CALLS-1656 to CALLS-1662, CALLS-1904, CALLS-1905 and CALLS-1940 to CALLS-1973, and GRF-142 and GRF-157 of [cases/graph-and-dataflow.tsv](cases/graph-and-dataflow.tsv). The letters of a name: [mf-names-of-programs.md](mf-names-of-programs.md). How a CALL works otherwise: [calls.md](calls.md).

## Purpose and limits

`CALL "FOO"` and `CANCEL "FOO"` find the program of `FOO.cbl`, whatever its PROGRAM-ID, where nothing else has the name. Where several programs have the PROGRAM-ID `FOO`, they find the one in `FOO.cbl`: [below](#several-programs-of-one-name). Only for Micro Focus: the file with the statement and that of the program.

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

A program without PROGRAM-ID has the basename as its own name (HRLHLHPDFX01 (ED 2.1 en); CALLS-1356, 1357) and has no `file_name`: `by_file` does not find it by that, in whatever letters (CALLS-1972). For the rank below it has `file_without_id: Option<String>` instead, beside `file_name` in the same types: `name_files` of `build.rs` sets it where all but the PROGRAM-ID holds of the four conditions. Never both are set.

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

## Several programs of one name

Two files with a program of one PROGRAM-ID, as `OLD.cbl` and its copy `NEW.cbl`, are no two programs of a run unit (HRLHLHCLANU008 (ED 2.1 en)), but only one of them is loaded. Of a program which is loaded when it is called, "the filename is used to identify it" (`prcall` 2.1.1.1 of Server Express 2.0, `prwrit` of Object COBOL 4.1); it "can be located only by its filename" (the page on calling of Visual COBOL 12.0). So `CALL "OLD"` is `OLD.cbl`.

### The rank

`ranked` in `crates/cobaltite-runtime/src/programs.rs`, called at the end of `programs_named`, the one place which run, compiled programs and Java ask (`find_program`, `find_by`, `look`, `findings`, `World::named`). It gets what `programs_named` found and gives one of them, if **all** of this holds, else what it got:

1. `by` is `Call`, `Cancel` or `Chain`. `Entry` and `Address` name no file (HRLHLHPDFC03, HRLHLHCLANU045F012 (ED 2.1 en)).
2. The program with the statement is of Micro Focus: `file_letters()` of it is `Some`.
3. More than one was found, and none of them is contained in another program.
4. Each of them has a `ranked_file()`: its `file_name`, else its `file_without_id`. One without a name could be `OLD.int` too: with `PROGID-INT-NAME`, with another name by `INT`, `GNT` or `OBJ`, and a later program of a source, which goes to `program-id.int` (`cycomp`). Then no page tells which of the two files stays.
5. All have the same name without AS (`name_without_as()`). A name which AS gives to one program and which is that of another stays refused before the run (`is_shared_by_as`).
6. Exactly one has a `ranked_file()` which is the name of the statement. It is compared as in `by_file`: `has_file_name(file, wanted, letters)` is cut out of `by_file` for both.

`Named` gets three functions:

| Function | Default | Who gives it |
| --- | --- | --- |
| `file_letters(&self) -> Option<FileLetters>`: `AsWritten`, or `Any` on Windows with rules by which letters do not count; `None` for another dialect | `None` | `Program`, `ProgramMeta`, `Placed` and `&T`, by `file_letters(rules, windows)` of `programs.rs`, which `by_file` asks too |
| `ranked_file(&self) -> Option<&str>`, the one which only this section asks | `file_name()` | the same four; `ProgramMeta` gets the field `file_without_id` |
| `name_without_as(&self) -> &str` | `name()` | the same four; `ProgramMeta` gets the field `name_without_as: Option<String>` from the IR, so `VERSION` of `meta.rs` goes up by one |

`WithoutAs` keeps the defaults, so it has no rank.

`namesakes(programs, id)` gives the other outermost programs with the name of `id`. It is for the three places which must know that a rank has chosen:

| Place | What it does |
| --- | --- |
| `no_other_copy`, below | the run ends |
| `is_executing` of `letters.rs`: "active" and "finalize" of an `entryCallback` | `None` if the program has a namesake, so `there are several programs OLD`, as before the rank: these name no file |
| `service_program` of `interp/src/opentp1.rs` | the same text for a service whose program has a namesake: the name is one of a table of OpenTP1, for which no page of Micro Focus tells of files. Compiled programs execute no service |

### Another copy is there

A CALL, a CANCEL or "invoke" of an `entryCallback` which finds a program **by its own name** ends the run if a namesake of it is there, by whichever name: after `CALL "NEW"`, `CALL "OLD"` would by `prcall` find the entry points of what is loaded first, and by the rank `OLD.cbl`. `no_other_copy(programs, id, verb, there: impl Fn(usize) -> bool) -> Result<(), String>` in `programs.rs`, asked right before `one_name`:

`not supported yet: CALL of OLD, the program of the file OLD, while this run has another program OLD, that of the file NEW: which of the two the name finds then is not followed; give each of them a PROGRAM-ID of its own`

- `CANCEL of` for a CANCEL. A program without a namesake passes. The names of files in the text are those of `ranked_file()`. Each namesake has one: by condition 4 the name finds several programs else, before this is asked, also where the main program is the one without (CALLS-1971).
- **Not by the name of the file.** `CALL "A"` and `CALL "B"` of two files with one PROGRAM-ID, and `CALL "NEW"` in the main program `OLD`, find one file each and run, as before the rank: the run-time system does not react to a second entry point of a name (`error_on_duplicate_entry_point`, HRRTRHRTCF1T (ED 11.0 ja), default FALSE). `CANCEL "NEW"` cancels `NEW` alone.
- CHAIN ends all programs before its target starts, so nothing is there. Java does not execute CHAIN.

| Where | What |
| --- | --- |
| Run | `has_no_other(id, verb)` beside `has_one_name` in `interp/src/lib.rs`, before each `has_one_name` with `ByName::Own`: CALL, CANCEL, and `enter_callback` of `objects.rs` |
| Compiled | the same in `native/src/programs.rs`: `cbl_loaded_as` with `by_name`, `cbl_cancel` behind the return for IBM, `enter_callback` of `objects/callbacks.rs`. `loaded_as` of `emit.rs` is emitted for each program with a `ranked_file()`, not only with a `file_name`; UCA083 does not arise for one without PROGRAM-ID, as `one_name` asks `file_name` |
| Java | `calls_own`, `cancels` and the own name in `files_called_back`: before the line for UCA083 one line `Cobol.LoadedAs.noOther("<class of the namesake>", "<text>");` for each namesake. `noOther` throws the text if `THERE` has the class. A program without PROGRAM-ID gets the lines of `noOther` alone, without `calls`, whose text is that of UCA083. It is in `THERE` only as the main program: `letters::start` notes that also where it has a namesake (CALLS-1973). Called by its name it is the one which the rank finds, so no other statement asks for it as a namesake |

### Names in an item in Java

The cases of a `switch` come from `names_shared` and `seen_from`, which ask for `Call` and for `Entry`. With the rank `Call` finds one program and `Entry` two, so `OLD` would be a case twice, which javac refuses.

- `names_shared(from, by)`: for `Call` and `Cancel` a name by which `Call` finds one program is not shared. For `Entry` as now.
- `seen_from(from, by)`: for `Entry` without a program whose name is in `names_shared(from, Entry)`. So `SET P TO ENTRY X` has the case of several programs alone.
- `as_called`, `program_address`, `cancel_by_item`, `call_by_item` and `entries` pass their `by`.
- `by_item` gets each program which `findings(from, Call, file_name)` finds: a copy is found by its own name no more, and could not be called by the name of its file (`A cannot be called here`; so it is for two files with one PROGRAM-ID today). These are no cases of the `switch`: `call_by_item` gives `open_files` those of `with_files` which are in `by_item` and fit, in place of `here`. `cancelled_by` for an item gets them too.
- "active" and "finalize": `entries` is accompanied by `Cobol.Objects.several`, a function from the name to the text `there are several programs OLD` or null, with a case for each name with a namesake; `isCallbackActive` asks it before `entries`. "invoke" does not.

### Check, lint, data flow and graph

They do not know `cobaltite-runtime` and have the rule themselves, as they have `by_file`:

| Place | How |
| --- | --- |
| `Linker::find` of `semantics/src/calls.rs` | `ranked(f, from, asked, name, found)` before `one`, for `asked.is_call` and a caller of Micro Focus: conditions 3 to 6 with `Unit::file_name`, `Unit::file_without_id` (new, not in `files_named`), `Unit::name_without_as` (new, `None` without AS) and `finds_any_file`; only for main entries |
| `passed`, the editor and the data flow of one file | it takes `file_name` from a unit which is there by its own name, so that it is not in `files_named` twice. In its place the unit keeps the name and gets `is_in_files: false` (new, else true), which `Linker::names` asks. So `ranked` sees the names |
| `Scopes::reached` of `graph/src/calls.rs` | `Scopes` gets the `file`, `any_file`, `file_without_id` (new in the summary) and the name without AS of each program of the summaries, and ranks what the last scope finds for a CALL. Both callers of `reached` stay as they are. The summary gets `without_as` where the PROGRAM-ID has AS, so `FORMAT` goes up by one. The edge goes to `program:OLD@OLD.cbl` alone, without `ambiguous` |
| `check --for`, `run.program.shared-name` | by `findings`: it is gone where the rank finds one. That another copy is there only the run knows, so `check` tells nothing of it, as with UCA083 |
| `find`, `export`, language server | not changed: they tell both programs, see [Known limits](#known-limits) |
| EXEC CICS LINK and XCTL | not changed: `cics.rs` looks for itself |

### Which programs change

| Program | Before | After |
| --- | --- | --- |
| `CALL`, `CANCEL`, `CHAIN` or "invoke" by a PROGRAM-ID which several files have, one of them with that name | the run ended: `there are several programs OLD` | the one of that file, or the stop of `no_other_copy` |
| `CALL X` with the name of a file whose PROGRAM-ID another file has too, in Java | `A cannot be called here` | runs, as the other two ways |

**No program which ran before stops or gives another result:** the rank is asked only where several programs were found, which ended the run, and `no_other_copy` only behind the rank. A project whose checks go on "several programs" sees the check of the arguments in their place (`check.calls.size`), which can be an error.

### Docs of this change

- `docs/using/program-names.md`: a row in the first table for the copy (before, after); in "Without `AS`" that a program whose file has the name is taken; in "A program called by the name of its file" an example with `OLD.cbl` and `NEW.cbl`, the message of `no_other_copy` and its remedy, each run by a test; the row on two copies with one AS.
- `docs/dialects/compatibility/README.md`: the sentence on the names of files, if it names what comes first; `docs/using/json.md`: `run.program.shared-name` where no file has the name.
- The comment on `name_files`, for `file_without_id`.
- `docs/evidence/micro-focus.md`, "Files": that the PROGRAM-ID of a program which is not loaded counts for nothing by those pages, and `prcall` 2.1.1.1 for a program which is linked.
- The test `a_name_with_a_space_at_its_end` of `contained_calls.rs` ends with a run of `SEPA.cbl` and `TWO.cbl`, both `Sepa`: with the rank it displays `IN`. Its last assertion expects that, by intent; `Changed-results` names the program if the list of `three_ways` has it. The stop itself is held by CALLS-1953.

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
- **What is loaded is not looked at:** not yet, as all sources given count as loaded. A program of another file which has the name by PROGRAM-ID is taken before the file (CALLS-1572): the pages give two answers, the file for a program which is loaded and the PROGRAM-ID for one which is linked (`prcall` 2.1.1.1), and a run is not told which it has. The place for it is behind `ranked`: one program is found, its `file_name` is another one, it is not of the source of the statement, and `by_file` finds a second program. After `CALL "NEW"` the name `OLD` of both files ends the run (CALLS-1943), and an ENTRY which both files have too (CALLS-1961).
- **`OLD.cbl` and `OLD.bak.cbl`** with one PROGRAM-ID are several programs (CALLS-1954): not yet, as a file with a further point has no `file_name`, which does not tell it from one whose name is `OLD.int` by a directive.
- A name with a folder or an extension, `"lib/FOO"` or `"FOO.int"`, finds nothing: not yet, for programs by their own name neither (CALLS-1575).
- With `CASE` and `PROGRAM-ID. sub.` in `SUB.cbl`, `CALL "SUB"` with or without a phrase calls `sub` by the name of its file, as no program has the name `SUB` as written (CALLS-1564).
