# Micro Focus: the letters of a program name

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1280 to CALLS-1359, CALLS-1400 to CALLS-1404, CALLS-1410 to CALLS-1433, CALLS-1770 to CALLS-1784 and CALLS-1785 to CALLS-1792. Where a row names a file in brackets, its program is in `design/probes/names-of-programs`; the rows CALLS-1785 to CALLS-1792 state their programs in the row. How a CALL works otherwise: [calls.md](calls.md). A program which no name finds is looked for by the name of its file (the file-name design page).

## Purpose and limits

Whether `CALL`, `CANCEL`, `SET … TO ENTRY` and `ADDRESS OF PROGRAM` find a program whose name has other letters (`sub`, `SUB`), and whether a `CALL` has a prototype of such a name, for Micro Focus with the directives `CASE`, `NOCASE` and `FOLD-CALL-NAME`, and with `CASE` as the default on UNIX from level 16 or with `MF` alone ([mf-case-default.md](mf-case-default.md)). The other dialects keep their rules.

- `ADDRESS OF PROGRAM` asks for the letters of its name here; the rest of it and its rows are in [mf-program-address.md](mf-program-address.md).
- Not here: which level and platform has `CASE` as its default ([mf-case-default.md](mf-case-default.md)); the letters of a name in an item are in [names-in-items.md](names-in-items.md), and in check, lint and graph ([below](#check-lint-and-graph)).
- `CHAIN` looks for a program as `CALL` does: a literal with the letters of this page (`CASE`, `NOCASE`, `FOLD-CALL-NAME`, `run.program-names`, `MAPNAME`, `TRUNCCALLNAME`), an item at run time; a name without quotation marks is as it is written, as for `CALL`, and the words of `UCA082` say `CHAIN of` where that point is asked ([calls.md](calls.md), "CHAIN and the CHAINING header"; CALLS-1853 to CALLS-1857). The static warnings and refusals of names for CHAIN (shared-name, open letters) are not done yet (S3). `LINK` and `XCTL` of CICS find a program in any letters and stay so.
- `INVOKE` and names of classes and methods are not concerned.

## What the pages say

| Question | Answer | Page |
| --- | --- | --- |
| Names outside, with `CASE` | not converted to capitals; Program-ID and called names are among them | HRCDRHCDIR1R (ED 2.1 ja) |
| `program-id. mainprog.`, an example with its result | `call "mainprog"` finds it and `call "MAINPROG"` does not; `CASE` is not named | COBOL for UNIX on HP MPE/iX 5.0, `user-guide-24` |
| `PROGRAM-ID. sub.` without quotation marks | "the externalized name is created by folding the name to upper case" | HRLHLHCLANU005 (ED 2.1 en) |
| `PROGRAM-ID. "sub".` | the literal, as it is written | HRLHLHCLANU005 (ED 2.1 en) |
| Name of a contained program | "handled in a case-insensitive manner", also in quotation marks; two of one name are forbidden | HRLHLHPDFX02 (ED 2.1 en), HRCDRHCDIR3F (ED 2.1 ja) |
| `FOLD-CALL-NAME` | folds the names of `CALL`, `CANCEL`, `ENTRY`, `CHAIN` and `PROGRAM-ID` | HRCDRHCDIR3F (ED 2.1 ja) |
| `FOLD-CALL-NAME` and `SET … TO ENTRY` | does not affect it. The page of ED 2.1 is silent on this | HRCDRHCDIR3F (VC 11.0 ja), also from ED 2.2 U2 on |
| Names without `CASE` | external symbols are converted to capitals | HRCDRHCDIR1R (VC 11.0 ja) |
| `PROGRAM-ID. pp AS "sub" IS PROTOTYPE.` | the literal is the name for the system | HRLHLHPDFX02 (VC 11.0 ja) |
| `PROGRAM-ID. sub.` without quotation marks, with `CASE` | as it is written: `sub`; a name in other letters finds nothing | HRCDRHCDIR1R (ED 2.1 ja); `user-guide-24`, `program-id. mainprog.`; a statement of the vendor's staff without a run says the same of native programs (docs/evidence/micro-focus.md, section `mf-case-default`) |

**A `PROGRAM-ID` without quotation marks with `CASE` is as it is written** (HRCDRHCDIR1R: `CASE` leaves external symbols such as `Program-ID` as they are; the example `program-id. mainprog.` with `call "mainprog"` in `user-guide-24`; HRLHLHCLANU005 folds the name without naming `CASE`; the search is in docs/evidence/micro-focus.md, section `mf-case-default`). A prototype's `PROGRAM-ID` follows the same rule.

One thing is not settled, and is the point UCA082:

- **The name in a `SET … TO ENTRY` or an `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"`**, with a program `sub`. The directive does not affect the name, and no page tells what `NOCASE` does beside it. There are two readings:

| Reading | Program | `SET … "sub"` | `SET … "SUB"` |
| --- | --- | --- | --- |
| `NOCASE` changes nothing here | `sub` | found | not found |
| `NOCASE` converts last, all external symbols | `SUB` | found | found |

So a name in small letters is certain, and only one with a capital letter is the point. A `CALL` and a `CANCEL` are not the point. All other cases are settled.

## Parts

| Part | Where | Used by |
| --- | --- | --- |
| The rule for the letters (`ProgramNames`) | `crates/cobaltite-rules/src/run.rs`; set by `directives/MF.toml` and `src/options/settings.rs` | all |
| Whether a program or a prototype has a second name (`open_capitals`) | `crates/cobaltite-semantics/src/calls.rs`; it returns `None` for every program | semantics, IR, native meta, Java |
| **What a name finds, and whether the statement may go on (`look`, `judge`, `text`)** | `crates/cobaltite-runtime/src/letters.rs`; the comparison of one name in `programs.rs` beside it | all that ask; nobody compares the letters in another place |
| What else answers a name (`Answering`) | `crates/cobaltite-description/src/given.rs` | run, compiled programs |
| Reading and settled | fields of `Machine` (`cobaltite-interp`), `Ctx` (`cobaltite-native`) and `Cobol.Letters` (Java); no statement sets them, as no program has a second name | run; compiled programs; Java |
| Warning before the run | `open_letters` in `crates/cobaltite-ir/src/conventions.rs`, told by `apps/cobaltite-cli/src/refusals.rs`; only `Doubt::NameOfSet` | check |

## Data and states

### Values of `run.program-names`

| Value | Set by | Separate program, `ENTRY` | Contained program | `SET … TO ENTRY` |
| --- | --- | --- | --- | --- |
| `any-case` | `NOCASE`, alone or with `FOLD-CALL-NAME"UPPER"` | capitals | capitals | capitals |
| `lower-case` | `NOCASE` with `FOLD-CALL-NAME"LOWER"` | small letters | small letters | compared in two ways: see step 1 |
| `same-case-outside` (new, `OuterCase`) | `CASE` | as written | capitals | as written (one way) |
| `upper-case-but-set` (new) | `CASE` with `FOLD-CALL-NAME"UPPER"` | capitals | capitals | the name in the `SET` as written, compared with the folded one of the program |
| `lower-case-but-set` (new) | `CASE` with `FOLD-CALL-NAME"LOWER"` | small letters | small letters | the same |
| `same-case` | GnuCOBOL | as written | as written | as for `CALL` |

- `ProgramNames::defined` and `referenced` give the names. `pointed(name, is_outer) -> Vec<Pointed>` says how the name of a `SET … TO ENTRY` or an `ADDRESS OF PROGRAM` is compared, with `Pointed { name: String, folds_program: bool }`:
  - for the two `-but-set` values the name of an outer program as written, that of a contained one folded;
  - for `lower-case` and an outer program two entries: the name as written with `folds_program` false, which is compared with the names as they are stored, `sub`; and the name in capitals with `folds_program` true, for which the stored name of each program and `ENTRY` of a file with `lower-case` is put in capitals before it is compared. For a contained one there is one entry, folded. This is the only source of a point UCA082;
  - for all others one entry, what `referenced` gives (`same-case-outside` includes: as written).
- `any-case` keeps capitals for the `SET`, also with `FOLD-CALL-NAME"UPPER"` (CALLS-1337): the program then has the name `SUB`, which it has without the directive too, and the directive does not affect the `SET`. So the result is that of `NOCASE` alone.
- `enum By { Call, Cancel, Entry, Address }` says what asks. `Call` and `Cancel` take `referenced`, `Entry` (`SET … TO ENTRY`) takes `pointed`. `Cancel` finds no entry points. `Address` is `ADDRESS OF PROGRAM`: it takes `pointed` and finds only programs which are not in others.
- One function in `settings.rs` derives the value from whether `CASE` is on and what `FOLD-CALL-NAME` says, after each directive, so the order does not matter. A value from a user's rule file stays, but `same-case` there with dialect MF counts as `CASE` when `FOLD-CALL-NAME` is given.
- `DIALECT"ENTCOBOL"` and other directives which set `FOLD-CALL-NAME` go through the same function (CALLS-1324).
- `ProgramNames::has_case` is true for `same-case-outside`. `probe.rs` compares with it and accepts the new value where it accepts `same-case`.

### The name is as written

`open_capitals(p)` is the only place that says whether a program or a prototype has a second name. It returns `None` for every program: with `CASE` a separate program or prototype has one name, its name by `ProgramNames::defined` of the rules of its file. An unquoted `PROGRAM-ID. sub.` is `sub`, `"sub"` is `sub`, `z"sub"` is `sub`, and `SUB` is `SUB`. A program whose name comes from its file has the basename as the file is written (HRLHLHPDFX01 (ED 2.1 en), HRCDRHCDIR1R; CALLS-1356, 1357). A contained program has the name its rules give and is looked for in any letters (HRLHLHPDFX02). `MAPNAME` and `TRUNCCALLNAME` apply to the one name as before (CALLS-1302, 1330, 1331).

So `Program::name_in_capitals` is `None` for every program, `ProgramMeta::name_in_capitals` is `None`, every `Signature::in_capitals` is `None`, `stored_letters` is `Some(stored)`, and `End::Call.letters` is `None` (no prototype mark). `Look` has two equal halves for every program. `Reading` is `None` for the whole run and nothing settles it. `accepts_open_names` still asks the policy of UCA082 for the one remaining doubt, the name of `SET … TO ENTRY` or `ADDRESS OF PROGRAM` under `lower-case`. The fields and paths of `Reading`, `settled` and `CallLetters` stay, with no input that can reach them; they go in a following cleanup without a change of behaviour.

## Steps

### 1. What the name finds

`look(programs, names, current, wanted) -> Look { written, capitals }` asks the name by both keys; with no program open the two halves are the same, except:

- For `By::Entry` and `By::Address` with `ProgramNames::LowerCase` (`NOCASE` with `FOLD-CALL-NAME"LOWER"`), `pointed` gives two ways to compare the name in the statement (as written, and in capitals with the stored name of a `lower-case` program put in capitals). If the two ways find different things in a half that counts, `look` returns `Err(Doubt::NameOfSet)` before any program, phrase or description runs. A program `sub` is found by `"sub"` in both ways (CALLS-1336) and by `"SUB"` in one (CALLS-1335, 1353); `ENTRY "Ent"` has stored name `ent` (CALLS-1354). Otherwise the finding is the one both ways give.
- The order of findings is that of a CALL: contained programs and those around, separate programs, entry points. `Cancel` finds no entry points. `Address` asks only for the separate programs (`outermost_programs`). `names` are the rules of the program with the statement, also for an entry point if that program is Micro Focus; every stored name is `defined` by the rules of its own file. For Micro Focus a program comes before an `ENTRY` of its name (HRLHLHPDF804).
- No program or prototype has a second name: `in_capitals` is `None` and `CallLetters` is `None`.

### 2. Whether the statement goes on

No program is open, so no `CALL`, `CANCEL`, `SET … TO ENTRY` or `ADDRESS OF PROGRAM` sees two halves that differ; `Doubt::OnlyOne`, `Doubt::Different` and `Doubt::Prototype` cannot occur. The only point is `Doubt::NameOfSet` from step 1. With the default `refuse`, the statement ends the run there, status 1, before any program, phrase or routine runs. With `unguaranteed` the warning names UCA082 and the name in the statement is taken as written (the folded alternative is not tried): `"SUB"` does not find `sub`; `SET P TO ENTRY "SUB"` leaves the error-procedure address and `CALL P` stops with `HRLHLHPDFC03` (CALLS-1308, 1309); `"sub"` finds it. A program which ends well at the default ends with the same output at `unguaranteed`. `measured` refuses with the usual words, as no source may be measured for Micro Focus. Every other statement goes on with what the one lookup finds: a program in another case is simply not found (`ON EXCEPTION` runs, or the run ends with `there is no program`; `CANCEL` does nothing; `SET` gives the error-procedure address, whose `CALL` stops with `HRLHLHPDFC03`; `ADDRESS OF PROGRAM` gives NULL with its warning), with no point at any level of UCA082.

### 3. Prototypes

A prototype is found while the source is analysed, in `crates/cobaltite-semantics/src/prototypes.rs`. Its name for the system is `ProgramNames::defined(letters, true)` of the rules of its own file, the same as the name of a program in `lower.rs`: as written with `CASE`, capitals with `NOCASE`/`any-case`/`upper-case-but-set`, small letters with `lower-case`/`lower-case-but-set`, and after `AS`, `MAPNAME` or `TRUNCCALLNAME` as for a program. `by_rule` (which only told `CASE` from capitals and gave capitals for `lower-case`) goes: its uses in `outside(p)` (`:315`), the `ENTRY` name (`:349`), `program_prototypes` (`:583`), the literal or constant name of a `CALL` (`:631`, `:636`), `has_name_of` (`:1305`), `differs` (`:1335`) and the `AS` literal of a specifier (`called_as.rs:48`) use `ProgramNames::defined(letters, true)`; a `CALL` name goes through `ProgramNames::referenced` as anywhere, which for Micro Focus is the same. So a program prototype `pp AS "sub"`, a call prototype `f` and `CALL "f"` match the program `sub`/`f` under `FOLD-CALL-NAME"LOWER"` and `"UPPER"` and `NOCASE` (CALLS-1792). No prototype is open: `Signature::in_capitals` is `None`; `outside(p)` has no second name (`in_capitals` stays `None`). **Two uses of a name are kept apart:** a word naming a program prototype or a contained program (`REPOSITORY`, `CALL pp`, `CALL … AS pp`) is a COBOL word whose letters never count (`called`, `NESTED`); the name for the system is the literal of `AS` or `PROGRAM-ID`, the word's letters, or `letters_of_name`, through `ProgramNames::defined`.

**`CALL "f"` and a prototype with `IS EXTERNAL`** (HRLHLHPDF804, HRLHLHDPF602 (VC 11.0 ja)): the literal goes through `referenced` and is compared with the single name of each `Signature` (`is_of` asks the same name twice). The `CALL` takes the prototype when its name is the name of the CALL (`CALL "f"` of prototype `f`: CALLS-1340, 1341), and none otherwise (`CALL "f"` of prototype `"F"`: CALLS-1339, 1346, 1347; prototype `f` and `CALL "F"`: CALLS-1344). There is no mark: `CallLetters` is `None`, `call_letters` returns `None`; what is wrong with the `CALL` by the prototype (UCA030, UCA034, UCA035) is told before the run as before; `PROTOTYPE"REQUIRED"` takes a prototype of its name; UCA031, UCA032 and UCA037 compare the single names.

**`CALL pp` of a program prototype** (HRLHLHPDF804, HRLHLHPDF206 (VC 11.0 ja)): `Prototyped::program` is the single name (`outside`). `pp AS "sub"` calls `sub` (CALLS-1348); `pp` without `AS` calls `pp`, found by `PROGRAM-ID. pp.` or `PROGRAM-ID. "pp".` (CALLS-1349, 1350); `REPOSITORY … PROGRAM pp AS "sub"` is compared with the prototype's name. A program prototype's system name matches only a program whose one name is that name (CALLS-1351: `pp AS "SUB"` does not find program `sub`, so `ON EXCEPTION` runs). The graph, `check` and lint take the same single name.

### 4. Order at a statement

1. The copies of `BY CONTENT` and `BY VALUE` are made and the name is read from its item, with the refusals of a name that is no text.
2. `look` and `judge`. A point ends the run here, before the called program, the phrase, the description or a routine is executed. What the program did before stays done.
3. The program is found by its name, or the phrase, the description or the routine comes in.
4. The arguments are compared with the header, and the rest as in [calls.md](calls.md).

A point is met where the statement is reached; a statement which is never reached refuses nothing (CALLS-1307). If no program of the run has `lower-case` rules, there is no doubt of a name in a `SET` or an `ADDRESS`, `look` is not called for a CALL or `CANCEL`, and nothing changes. The interpreter and `Ctx` keep this as one flag, made at the start: `has_open_names` is true only when some program has `ProgramNames::LowerCase`.

### 5. Interpreter

- `find_program`, `find_entry` and `is_program` of `lib.rs` and `entries.rs` ask through one method which has step 1 (both ways of `SET`/`ADDRESS` when `lower-case`, and the point if they differ).
- The check of the header (`returning_first`) and of the arguments (`arguments_for`) is made with the program that was found, at every level.
- An `entryCallback` calls its program as a `CALL` without a phrase does. Its `"active"` and `"finalize"` (clentr01, clentr05 of Server Express 4.0 SP2) ask whether the program is executing by the name as written; with no open names both answers are the same, and no point arises (CALLS-1282 active/finalize cases become the quoted-name result). Java counts the first program as executing too, as run does. A service program of OpenTP1 is found by its name.
- `Machine::policy` gives the policy, that of the file with the statement.

### 6. Compiled programs

- The point `NameOfSet` and its accepted warning are in `cobaltite-native` (`letters.rs`); `goes_on` is not needed for a program name any more. `Meta::letters` has no entry from a program or a `CALL` (no name has a second name and no prototype has a mark); the entries of `SET … TO ENTRY` / `ADDRESS OF PROGRAM` under `lower-case` keep the same statements. `VERSION` does not change.
- For a literal `emit.rs` compiles the single finding as a `CALL` without a doubt; `cbl_letters` and the `switch` over two readings have no input. For an item `cbl_find_program` looks by the single name, with `has_phrase` as a parameter; for a `CANCEL` it gives -1 where the statement does nothing.
- `cbl_program_address` (`pointers.rs`) compares the two ways only for `lower-case` `SET`/`ADDRESS`; `cbl_calls_routine`, asked before the statement for what is undefined or not known, decides without a change of the state.
- An accepted `NameOfSet` warns once and goes on with the written name, as in step 2.

### 7. Java

- After this change no IR program has `name_in_capitals` and no `CALL` has `CallLetters`: `World::has_open_names()` and `is_open` are false. A translated program of `CASE` does not call `Cobol.Letters.start`, `Letters.find` or `Letters.cancel` (no group), and its `CALL`, `CANCEL`, `SET` and `ADDRESS` use the single stored name as written (`sub`; `"SUB"` finds nothing, phrase or run ends; `SET P TO ENTRY "SUB"` leaves the missing address and `CALL P` throws `HRLHLHPDFC03`; `ADDRESS OF PROGRAM "SUB"` is 0 with the `run.program.not-given` warning).
- For `ProgramNames::LowerCase` (`NOCASE` with `FOLD-CALL-NAME"LOWER"`) and `SET … TO ENTRY` / `ADDRESS OF PROGRAM`, `letters()` still calls `name_of_set`, which emits `Letters.ofSet` and compares the two ways against the stored names. `Letters.capitals` is never set by a program name (no `find`/`start`), so `ofSet` checks both ways as the default level requires. `Letters.isExecuting` for `active`/`finalize` asks the same name in both readings, which agree, and returns the answer.
- `Letters.find` and `Letters.cancel` are not emitted for a program name: `letters()` calls `open_keys`, which is empty when no program is open, so the key is the one name. `name_of_set` emits `Letters.ofSet` alone. `Letters.prototype` is never emitted.
- `letters::refused` (accepted level): only a statement of `Doubt::NameOfSet` makes Java refuse. For a literal `SET`/`ADDRESS` it is when `findings` finds different things by the two ways (more than one distinct finding); for a name in an item it is only for `By::Entry | By::Address` in a program whose rules are `LowerCase` (the statement compares in two ways), not for a `CALL`, `CANCEL` or any `CASE`/`*ButSet` program. A program of `CASE` with `--unspecified UCA082=unguaranteed` or `measured` is translated and runs with the name as written; no `UCA082 is accepted, which Java does not follow` is raised for it. Where a statement of `NameOfSet` exists, an accepted level is still refused before anything is written, as for UCA066.
- `WHENEVER … DO CALL` of Pro*COBOL is a `CALL` without a phrase in all three ways: with `CASE`, `DO CALL "SHOW"` asks for `SHOW`, so a program `show` is not found and the run ends with `there is no program "SHOW"`; a program `"SHOW"` is found (CALLS-1358).

### 8. What asks before the run

| Where | What it takes |
| --- | --- |
| "Is there such a program": `library.rs`, `ir/programs.rs` (`missing_routines` and `keep_links_to_copies`), `untold_arguments`, `refused_call` of `mq.rs` and `opentp1.rs`, `can_miss_program` of Java | a name which the one lookup finds is there |
| "Can it be missing": what `ON EXCEPTION` can meet, `described_data` of `emit.rs`, the statuses which follow a `CALL` | a name which is not found can be missing |
| `refused_calls`: conventions, `RETURNING` first, two storages for one parameter | the program or entry point which the name finds. It refuses before the run where that program is refused. `CALL "SUB"` of `PROGRAM-ID. sub.` alone finds no program and is not refused for `sub` (CALLS-1333, 1334); where a quoted `"SUB"` is also there, `CALL "SUB"` finds it and runs it (CALLS-1403; Java does not translate the program `sub`, which has an item after USING beside one with the same storage); `CALL "sub"` finds `sub` and is refused for it (CALLS-1404). A missing program is refused at the statement if reached |
| `shared_names` | the programs and entry points with one name (a CALL of a literal which several have; CALLS-1297 becomes a missing program) |
| `called_by_literal`, `seen_from` of Java | every program which a statement names or can name by an item |

### 9. TRUNCCALLNAME

`cut_name` (`ir/src/calls.rs`) compares the cut name with the list of program names as `defined` gives them (one name each), after the name of the `CALL` goes through `referenced`. The refusal of a name whose cut form is that of the same program stays with `CASE` (CALLS-1330). A cut name which finds a program as `defined` gives it calls it (CALLS-1331).

## check, lint and graph

- `check --json --for run,compile` warns of each `SET … TO ENTRY` or `ADDRESS OF PROGRAM` with a literal which can end the run with UCA082 under `NOCASE` and `FOLD-CALL-NAME"LOWER"` (`Doubt::NameOfSet`). Category `not-executable`, ID `run.program.letters` (`ids::RUN_NAME_LETTERS`), without `refused_by`, at the statement; the text is that of the point with `, so a run which gets to this statement can end there` behind it. It is silent where the policy of the file accepts the point and for a name in an item. It never warns of a `CALL`, `CANCEL` or a `SET`/`ADDRESS` with `CASE` (CALLS-1307, 1332). The ID description in `ids.rs`, `docs/using/json.md` and `docs/using/program-names.md` says only the `lower-case` `SET`/`ADDRESS` condition.
- `check`, lint, the data flow, the editor and the graph join a `CALL` with what the run calls by one function, `found` of the semantics link module (`letters.rs` beside `calls.rs`), for `Linker::named` of `calls.rs` there and for `Scopes::reached` of `crates/cobaltite-graph/src/calls.rs`.
- `Letters` has one name for every program and entry (both fields equal); `Stored`, `Wanted` keep the names by the rules of each file; `in_capitals` is `None`.
- `Readings` has no effect on a single name: accepted `NameOfSet` gives only the written way (`pointed` filters the folded one); refused gives both ways. `found` therefore finds what the run finds for every `CALL` and `CANCEL`: `CALL "SUB"` does not join `PROGRAM-ID. sub.` (CALLS-1333, 1334, 1412, 1413, 1640); `CALL "sub"` does.
- The graph joins a `CALL` as check does; `stored_letters` is always `Some`, so a program of `CASE` whose stored letters differ from the capitals of its name has `letters`: `sub` for `name: SUB` (GRF-111, 117, 120).
- No `Wanted`, no letters: a command of CICS. A name in an item has its letters from the values the item can hold and pairs for each spelling (the names-in-items design page; CALLS-1422, 1630, 1640; GRF-118): with `CASE` `"sub"` joins `sub` and `"SUB"` joins nothing of `sub`. Contained programs are looked for first, in any letters. What finds no program says nothing of its arguments. The summaries keep ids in capitals (`missing:SUB` beside `program:SUB`).

## Refusals

### UCA082

| Field | Value |
| --- | --- |
| Name | `unspecified.calls.unquoted-program-id-with-case-mf`, in `unspecified/calls.toml` (the long name stays: a user's setting may name it, and renaming it would make that setting unknown) |
| Class, scope | `unknown`, `MF` |
| `what` | whether a name with a capital letter in `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` finds a program with `NOCASE` and `FOLD-CALL-NAME"LOWER"` |
| `searched` | `docs/evidence/micro-focus.md` (section `mf-case-default`): HRCDRHCDIR3F (VC 11.0 ja) has only that FOLD-CALL-NAME does not affect the name in `SET`; no page tells what NOCASE does then (HRCDRHCDIR3F, HRCDRHCDIR1R) |
| `values` | `["as-written"]` |
| `refuse`, the default | the statement ends the run, exit status 1 |
| `measured` | refused with the usual words for a point without a source, as Micro Focus has none that may be measured |
| `unguaranteed` | goes on with a warning; the name in the `SET` or `ADDRESS` is as written against the stored names, so `"SUB"` does not find `sub`; nothing is settled |
| `why` of `unguaranteed` | the name in the `SET` is as it is written, as `FOLD-CALL-NAME` does not affect it (HRCDRHCDIR3F), and is compared with the stored names: `"SUB"` does not find `sub`; nothing is settled |

A program which the default runs to its end has the same result with `unguaranteed`. The text of the one doubt, made by one function in `programs.rs`:

| Doubt | Text (the usual end of a point follows) |
| --- | --- |
| `NameOfSet` | `X SUB with FOLD-CALL-NAME"LOWER" and without CASE, which finds sub only if NOCASE puts both names in capitals: the directive does not affect the name in this statement (HRCDRHCDIR3F), and no page tells what NOCASE does then (HRCDRHCDIR1R); the name in small letters settles it` |

`X` is `SET ... TO ENTRY` or `ADDRESS OF PROGRAM`, `SUB` the name in the statement, `sub` the stored name of the first program or entry point which only one of the two ways finds. The texts for `OnlyOne`, `Different` and `Prototype` in `letters.rs` have no path that reaches them; they go in the cleanup with `Reading`. `docs/unspecified-behaviour.md` (en, zh, ja), `docs/unspecified-inventory.tsv` (row UCA082: `what`, `searched` and message) and `Unspecified.java` (generated with `COBALTITE_WRITE_UNSPECIFIED=1`) tell only this condition, without `PROGRAM-ID` or `CASE` in the unquoted-name sense.

### Refusals which go or stay

- UDI005 (`CASE` with `FOLD-CALL-NAME`) goes: HRCDRHCDIR3F (ED 2.1 ja) tells which names are folded, and says that a `.obj` file needs `CASE` with it. The code moves to `[retired]` of `unspecified/directives.toml`, its name to the retired names. UDI050, which names it, keeps its line.
- `there are several programs …` comes for two contained programs whose names differ only in letters (CALLS-1321), at the statement which names them.
- IDENTIFIERLEN (UDI080) compares names without their letters, as today.

## Decisions

- **With `CASE`, an unquoted `PROGRAM-ID` is as it is written.** HRCDRHCDIR1R says CASE leaves external symbols such as `Program-ID` as they are; `user-guide-24` has the example with its result; a statement of the vendor's staff (article 480, no run) says the same of native programs; HRLHLHCLANU005 folds without naming `CASE`. A program named in other letters finds nothing, as a quoted name does.
- **The name in `SET … TO ENTRY` or `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"` and a capital letter remains the point UCA082**: the directive does not affect the name, and no page tells what `NOCASE` does with it. `unguaranteed` takes the name as written.
- **No other statement is a point with `CASE`.** A missing program is the normal missing-program result: phrase, run end, `CANCEL` no effect, error-procedure address, NULL with warning. Nothing is refused for other letters.
- **Contained programs are found in any letters** (HRLHLHPDFX02 (ED 2.1 en)); they have no point.
- **An entry point is looked for by the rules of the caller**, as a program is (CALLS-1328, 1329). A caller of another dialect finds the `ENTRY` of a Micro Focus file by the rules of that file (`names_for_entries`). Only Micro Focus has `ENTRY`.
- **GnuCOBOL keeps `same-case`**, which counts the letters of contained programs too (cobc 3.2 measured).
- **Java refuses an accepted UCA082 only where a statement of `NameOfSet` exists**; otherwise a translated `CASE` program runs as written.

## Programs which change

Compared with Cobaltite before this change, with `CASE` and a `PROGRAM-ID` without quotation marks (`sub` stands for a name with small letters):

| Source, with `CASE` | Before | Now | What to do |
| --- | --- | --- | --- |
| `PROGRAM-ID. sub.` and `CALL "sub"` with or without `ON EXCEPTION`, `CANCEL "sub"` of an entered program, `SET … TO ENTRY "sub"` or `ADDRESS OF PROGRAM "sub"` (CALLS-1280, 1281, 1284 to 1287, 1290, 1298, 1317, 1785, 1788, 1789, 1790) | the run stopped with UCA082 | the program is found: the CALL runs it, CANCEL cancels it, SET and ADDRESS give its address | nothing |
| the same with `"SUB"` (CALLS-1280, 1289, 1291, 1293, 1300, 1786, 1788, 1789, 1790) | the run stopped with UCA082 | not found: `ON EXCEPTION` runs the phrase, `CANCEL` does nothing, `SET` gives the error-procedure address and `CALL P` stops with `HRLHLHPDFC03`, `ADDRESS OF PROGRAM` gives NULL with its warning | write the same letters, or `NOCASE` |
| `CALL "SUB"` without a phrase (CALLS-1282, 1292, 1787) | the program was called (the name was settled as `SUB`) | the run ends: `there is no program "SUB"` | `CALL "sub"`, or `NOCASE` |
| `PROGRAM-ID. sub.` beside `"SUB"` or `SUB`, and `CALL "SUB"` (CALLS-1294, 1296, 1297) | UCA082, or the wrong program | the names are distinct by their letters: `SUB` or none is found | nothing, or another name |
| `PROGRAM-ID. sub.` and `Sub.`, and `CANCEL "SUB"` first (CALLS-1338) | UCA082 | `CANCEL` does nothing, the run goes on | nothing |
| `PROGRAM-ID. cbl_or.` and `CALL "cbl_or"` or `CALL "CBL_OR"` (CALLS-1299, 1300) | UCA082 | `cbl_or` calls the program; `CBL_OR` calls the routine | nothing, or another name |
| a description of the input answering `SUB`, `CALL "SUB"` (CALLS-1301) | UCA082 before the description | the description answers; the run ends well | nothing |
| call prototype `f` without quotation marks and `CALL "f"` or `"F"` (CALLS-1339, 1341, 1342, 1343, 1344, 1346) | UCA082 for `"f"` with program `"f"` or prototype `f` with `CALL "F"` | the prototype has the single name `f`: it counts only when the name is `f` | the same letters, or quotation marks in the prototype |
| `CALL pp` of `pp AS "SUB"` with a program `sub`, `ON EXCEPTION` (CALLS-1351) | UCA082 | `SUB` is not found: the phrase runs | quotation marks in the program, or `AS "sub"` |
| a call prototype `f` or a program prototype `pp AS "sub"` with `FOLD-CALL-NAME"LOWER"`, `"UPPER"`, `NOCASE`, or `CASE` with `FOLD-CALL-NAME` (CALLS-1792) | the prototype name was capitals in `lower-case` while the program name was small letters | both names follow `ProgramNames::defined` of their files: small letters, capitals or as written, and they match | nothing |
| `MAPNAME` with `sub-1`, `CALL "SUB-1"` (CALLS-1302, 1303) | the program was called | `CALL "SUB-1"` names `SUB01`, which is not `sub01`: `there is no program "SUB01"` | `CALL "sub-1"` |
| `TRUNCCALLNAME"8"` with `abc...`, `CALL "abcdefghij"` (CALLS-1330, 1331) | UCA082 for a short program | the cut name finds the program (or is refused as without CASE) | nothing |
| a caller with `NOCASE` and `CALL "sub"`, or with `ON EXCEPTION`, of a file with `CASE` and `PROGRAM-ID. sub.` (CALLS-1304, 1305) | the program was called | the `NOCASE` file asks for `SUB`, the program is `sub`: not found; the run ends or the phrase runs | write `PROGRAM-ID. "SUB".` in the file with `CASE`, or set `NOCASE` in both files |
| a contained program named in other letters (CALLS-1318 to 1322) | found | found, as before (HRLHLHPDFX02) | nothing |
| a call prototype `"f"` with `CALL "F"` (CALLS-1339, 1346, 1347) | it did not count | it does not count (unchanged) | the same letters in both |

Rows on the tree after batch 304 (the file-name slice and the names-in-items slice): `CALLS-1334` stays no edge for `CALL "SUB"` of `PROGRAM-ID. "sub".`; `CALLS-1412` has `CALL "sub"` stop for the short item, `CALL "SUB"` not found, and check/lint `check.calls.size` once for `sub`; `CALLS-1413` is a short-item row with two programs `sub` and `"SUB"`, both of 5 bytes: `CALL "SUB"` finds `"SUB"` and `CALL "sub"` finds `sub`, each stops at its argument (not UCA067), and check and lint tell `check.calls.size` for both; `CALLS-1432` has no UCA082 and `CALL "SUB"` not found; `CALLS-1640` has `check.calls.size` only for the item `"sub"` and nothing for `"SUB"`; `CALLS-1564` (`SUB.cbl` holding `PROGRAM-ID. sub.`, CASE) has `CALL "SUB"` find the file name `SUB` on UNIX and on Windows (the basename `SUB` equals the referenced `SUB`; `by_file` compares letters in any letters only when `has_case` is false, and with CASE the names are equal here), with and without `ON EXCEPTION`, calling `sub`; `CALL "sub"` finds no program on either platform, as `sub` is not the basename `SUB` (phrase or run ends); `DLI-213` (`CALL "CBLTDLI"` beside unquoted `cbltdli`, CASE) finds no program for `CBLTDLI`, the DL/I routine answers, status 0, out `001AAA` like `dli-211-large`, no UCA082 (test `dli_cases.txt` dli-213; the row becomes `ok`); `PHC-091` (`WHENEVER SQLERROR DO CALL "sub"`) finds `sub` by its name as written and the result stays `hello, none`; `GRF-117` joins `CALL "sub"` to `sub` and `CALL "SUB"` to none or to a quoted `"SUB"`; `GRF-120` joins `routine-open` to the routine, not the unquoted program `cbl_toupper`; `PGA-158` has `SET P TO ENTRY "mqconn"` find `PROGRAM-ID. mqconn.`; `PGA-175` stays the `lower-case` point; `PGA-071`, `PGA-077`, `PGA-102` lose the settled-reading wording, and `PGA-102` has the literal warning of `ADDRESS OF PROGRAM "SUB"` before the first statement; `PGA-107` adds `unguaranteed` and `measured`.
A source with `NOCASE` changes in four cases (it is the default on Windows and up to level 15; [mf-case-default.md](mf-case-default.md)):

A source with `NOCASE` changes in the `NOCASE` caller rows above (it is the default on Windows and up to level 15; [mf-case-default.md](mf-case-default.md)); its own `CALL "sub"` of a `CASE` program whose `PROGRAM-ID` has capitals (`SUB`) still finds it. `CASE` with `FOLD-CALL-NAME` (CALLS-1323 to 1326) keeps its folded names; a `SET` keeps the name as written. `PROGRAM-ID. "sub".`, `z"sub"`, `AS`, `ENTRY`, contained programs and the other dialects keep their rules.

The two remedies which need no change of the program's names: `PROGRAM-ID. "sub".` and `END PROGRAM "sub".` (the literal is the name as written, the same result as an unquoted small-letter name now), and `NOCASE` in every file of the run (letters do not count).

### The guide

[program-names.md](../docs/using/program-names.md#small-letters-with-case) (and `zh`, `ja`) has the rows of the table above, each with its tested example and the remedy. `small_letters_with_case_...` in `apps/cobaltite-cli/tests/guide_program_names.rs` runs `SMALL.cbl` (`sub` and `none`, no error), a second example with `CALL "SUB"` without a phrase (`there is no program "SUB"`), the `CALL "sub"` and `NOCASE` remedies, and the `check` call with no `run.program.letters` warning. The row for `FOLD-CALL-NAME"LOWER"` without `CASE` keeps its example in `call_cases` (CALLS-1335, 1336). Other pages that tell the old state: `docs/using/json.md` (`run.program.letters` row and text, en/zh/ja), `docs/using/program-names.md` line on `check`, `docs/dialects/compatibility/README.md` rows 173 and 174 (en; zh/ja 153 and 154: line 174 says graph and lint take names in any letters, false after the CASE link slices; with CASE graph and lint join as run, and a name in an item has its letters per the names-in-items design page), `docs/dialects/compatibility/oo-micro-focus.md` (en/zh/ja), `docs/unspecified-behaviour.md` (en/zh/ja), `docs/ai/graph-export/README.md` (the `UCA082` sentence for a `PROGRAM-ID` without quotation marks), `docs/evidence/micro-focus.md` (section `mf-case-default`), and the last Known limit of the file-name design page: with `SUB.cbl` holding `PROGRAM-ID. sub.`, `CALL "SUB"` finds the file name `SUB` on UNIX and on Windows (the basename `SUB` equals the referenced `SUB`; `by_file` compares in any letters only when `has_case` is false) and calls `sub`, with or without `ON EXCEPTION`; `CALL "sub"` finds no program on either platform, so the phrase runs or the run ends (CALLS-1564).

## Neighbours

`ADDRESS OF PROGRAM` takes from here `pointed`, `look`, `judge` and the texts. It adds `By::Address` and `outermost_programs`. A program that is not found gives NULL with its warning; with `CASE` `"sub"` finds `sub` and `"SUB"` gives NULL (PGA-073, 074, 075, 076, 110); in a literal condition a single name which does not end the run is translated by Java too (PGA-076 and CALLS-1790 java yes; only an item, a routine, several programs or the two ways of `lower-case` are refused); the point `NameOfSet` stays only for `NOCASE` with `FOLD-CALL-NAME"LOWER"` (PGA-107 and its accepted levels: under `unguaranteed` the warnings of UCA082 and of NULL come at the end of the run, each with `(reached 1 times)`, and nothing before the first statement).

Places shared with the forms of `CALL` ([calls.md](calls.md)); which program is found is decided first, what its arguments may be after it:

| File | There | Here |
| --- | --- | --- |
| `ir/src/conventions.rs` | `refused_calls` asks `taken` and `known_doubt` for the program found | it is asked for the single finding |
| `ir/src/lower.rs`, `lib.rs` | fields for the parameters | `name_in_capitals` and `CallLetters` stay `None`; no format or `VERSION` change |
| `interp/src/lib.rs`, `entries.rs` | `arguments_for`, after the lookup | the lookup before it; `has_open_names` is true only for `lower-case` rules |
| `llvm/src/emit.rs`, `emit/entries.rs` | `call_entry` has `is_literal` | no reading switch for a program name; `NameOfSet` as before |
| `native/src/meta.rs` | its fields, `VERSION` | no new field; `name_in_capitals` is `None` |
| `native/src/programs.rs`, `java/src/calls.rs` | arguments of the program found | the single name; `Letters.ofSet` for `lower-case` `SET`/`ADDRESS` |

## Known limits

- `check` cannot tell which statement comes first; an item whose names it cannot all know is told with the reason (names-in-items design page).
- The point UCA082 remains for `SET … TO ENTRY` and `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"`; Java refuses an accepted level before translation when such a statement exists. `unguaranteed` takes the name as written and does not find the folded program.
- The letters of a name in an item are those of the values the item can hold (names-in-items design page): with `CASE` `"sub"` joins `sub` and `"SUB"` joins nothing of `sub` (CALLS-1422, 1630, 1640; GRF-118).
- Not yet: `find`, `export`, the search of the language server and the rules SCP003 and SCP004 take names in any letters. The diagnostics of the language server are those of check.
- Names which another rule than that of the letters changes, `MAPNAME` or `PGMNAME(COMPAT)`, are found by check and graph only where the names are the same without it.
- `Reading`, `settled`, `name_in_capitals` and `CallLetters` remain without an input that reaches them; they go in the cleanup, with no change of behaviour.
