# Micro Focus: the letters of a program name

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1280 to CALLS-1359 and CALLS-1410 to CALLS-1433. Their programs are in `design/probes/names-of-programs`, each named in brackets in its row. How a CALL works otherwise: [calls.md](calls.md).

## Purpose and limits

Whether `CALL`, `CANCEL`, `SET … TO ENTRY` and `ADDRESS OF PROGRAM` find a program whose name has other letters (`sub`, `SUB`), and whether a `CALL` has a prototype of such a name, for Micro Focus with the directives `CASE`, `NOCASE` and `FOLD-CALL-NAME`. The other dialects keep their rules.

- `ADDRESS OF PROGRAM` asks for the letters of its name here; the rest of it and its rows are in [mf-program-address.md](mf-program-address.md).
- Not here: which level and platform has `CASE` as its default (still `NOCASE`), and the letters of a name in an item in check, lint and graph ([below](#check-lint-and-graph)).
- `CHAIN` looks for a program as `CALL` does: a literal with the letters of this page (`CASE`, `NOCASE`, `FOLD-CALL-NAME`, `run.program-names`, `MAPNAME`, `TRUNCCALLNAME`), an item at run time; the readings of a name without quotation marks follow the point UCA082 as for `CALL`, with the words `CHAIN of` ([calls.md](calls.md), "CHAIN and the CHAINING header"; CALLS-1853 to CALLS-1857). The static warnings and refusals of names for CHAIN (shared-name, open letters) are not done yet (S3). `LINK` and `XCTL` of CICS find a program in any letters and stay so.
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

Two things are not settled, and both are the point UCA082:

- **The name of a separate program without quotation marks, with a small letter, with `CASE`**: `sub` by the first two lines, `SUB` by the third. The same holds for a prototype. No page names both `CASE` and such a name and gives the result (`docs/evidence/micro-focus.md`).
- **The name in a `SET … TO ENTRY` with `NOCASE` and `FOLD-CALL-NAME"LOWER"`**, with a program `sub`. The directive does not affect the name, and no page tells what `NOCASE` does beside it. There are two readings:

| Reading | Program | `SET … "sub"` | `SET … "SUB"` |
| --- | --- | --- | --- |
| `NOCASE` changes nothing here | `sub` | found | not found |
| `NOCASE` converts last, all external symbols | `SUB` | found | found |

So a name in small letters is certain, and only one with a capital letter is the point.

All other cases are settled.

## Parts

| Part | Where | Used by |
| --- | --- | --- |
| The rule for the letters (`ProgramNames`) | `crates/cobaltite-rules/src/run.rs`; set by `directives/MF.toml` and `src/options/settings.rs` | all |
| Both names of a program | `Program` in `crates/cobaltite-ir/src/lib.rs`, set in `lower.rs`; `ProgramMeta` in `crates/cobaltite-native/src/meta.rs` | run, compiled programs, Java |
| **What a name finds, and whether the statement may go on (`look`, `judge`, `text`)** | `crates/cobaltite-runtime/src/letters.rs`; the comparison of one name in `programs.rs` beside it | all that ask; nobody compares the letters in another place |
| What else answers a name (`Answering`) | `crates/cobaltite-description/src/given.rs` | run, compiled programs |
| The settled reading | a field of `Machine` (`cobaltite-interp`), a field of `Ctx` (`cobaltite-native`), a static field of `Cobol.Letters` (Java) | run; compiled programs; Java |
| Warning before the run | `open_letters` in `crates/cobaltite-ir/src/conventions.rs`, told by `apps/cobaltite-cli/src/refusals.rs` | check |

## Data and states

### Values of `run.program-names`

| Value | Set by | Separate program, `ENTRY` | Contained program | `SET … TO ENTRY` |
| --- | --- | --- | --- | --- |
| `any-case` | `NOCASE`, alone or with `FOLD-CALL-NAME"UPPER"` | capitals | capitals | capitals |
| `lower-case` | `NOCASE` with `FOLD-CALL-NAME"LOWER"` | small letters | small letters | compared in two ways: see step 1 |
| `same-case-outside` (new, `OuterCase`) | `CASE` | as written | capitals | as for `CALL` |
| `upper-case-but-set` (new) | `CASE` with `FOLD-CALL-NAME"UPPER"` | capitals | capitals | the name in the `SET` as written, compared with the folded one of the program |
| `lower-case-but-set` (new) | `CASE` with `FOLD-CALL-NAME"LOWER"` | small letters | small letters | the same |
| `same-case` | GnuCOBOL | as written | as written | as for `CALL` |

- `ProgramNames::defined` and `referenced` give the names as today. A new `pointed(name, is_outer) -> Vec<Pointed>` says how the name of a `SET … TO ENTRY` or an `ADDRESS OF PROGRAM` is compared, with `Pointed { name: String, folds_program: bool }`:
  - for the two `-but-set` values the name of an outer program as written, that of a contained one folded;
  - for `lower-case` and an outer program two entries: the name as written with `folds_program` false, which is compared with the names as they are stored, `sub`; and the name in capitals with `folds_program` true, for which the stored name of each program and `ENTRY` of a file with `lower-case` is put in capitals before it is compared. For a contained one there is one entry, folded;
  - for all others one entry, what `referenced` gives.
- `any-case` keeps capitals for the `SET`, also with `FOLD-CALL-NAME"UPPER"` (CALLS-1337): the program then has the name `SUB`, which it has without the directive too, and the directive does not affect the `SET`. So the result is that of `NOCASE` alone.
- `enum By { Call, Cancel, Entry, Address }` says what asks. `Call` and `Cancel` take `referenced`, `Entry` (`SET … TO ENTRY`) takes `pointed`. `Cancel` finds no entry points. `Address` is `ADDRESS OF PROGRAM`: it takes `pointed` and finds only programs which are not in others.
- One function in `settings.rs` derives the value from whether `CASE` is on and what `FOLD-CALL-NAME` says, after each directive, so the order does not matter. A value from a user's rule file stays, but `same-case` there with dialect MF counts as `CASE` when `FOLD-CALL-NAME` is given.
- `DIALECT"ENTCOBOL"` and other directives which set `FOLD-CALL-NAME` go through the same function (CALLS-1324).
- `ProgramNames::has_case` is true for `same-case-outside`. `probe.rs` compares with it and accepts the new value where it accepts `same-case`.

### The two names of an open program

A program is **open** if all of this holds. Then it has a second name, `Program::name_in_capitals: Option<String>`; else that is `None`.

1. Its value is `same-case-outside`.
2. It is a program or a prototype, and not contained in another program.
3. Its `PROGRAM-ID` is a word: no literal, with or without a prefix (`z"sub"`), and no `AS`. A program whose name comes from its file is not open: its name is the basename as the file is written (HRLHLHPDFX01 (ED 2.1 en), HRCDRHCDIR1R; CALLS-1356, 1357).
4. The name it would have with `NOCASE`, after `MAPNAME`, differs from its name. So `SUB` is not open (CALLS-1311), and `sub-1` with `MAPNAME` has `sub01` and `SUB01` (CALLS-1302, 1303).

`Named::name_in_capitals()` gives it, `None` by default. `ProgramMeta` gets the same field, and `VERSION` of `meta.rs` goes up by one. The names of `ENTRY` are literals and never open. A prototype is not lowered; its two names are in the semantics (step 3).

### The settled reading

`enum Reading { AsWritten, InCapitals }`. The state is `Option<Reading>`, one for the whole run, `None` at its start. Only a `CALL` changes it, once, from `None`; an accepted point does too. `CANCEL` and the end of a program do not set it back. Once it is settled, every later statement goes by it, and there is no doubt any more about an open program. All open programs of the run have the same reading, as it is about what the compiler does and not about one program. It says nothing of the name in a `SET … TO ENTRY` with `lower-case`.

## Steps

### 1. What the name finds

`look(programs, names, current, wanted) -> Look { written, capitals }`, with

```
struct Wanted<'a> { name: &'a str, in_capitals: Option<&'a str>, by: By, is_dynamic: bool }
```

- Each half is what the statement finds if every open program has its first or its second name: nothing, one program, several programs, one entry point or several. `in_capitals` is the name which the statement itself has by the second reading: only a `CALL` of an open program prototype has one (step 3).
- `names` are the rules of the program with the statement, for entry points too if that program is one of Micro Focus.
- The order inside a half for `Call` and `Entry` is that of today: contained programs and those around, separate programs, entry points. `Cancel` leaves out the last. `Address` asks only for the separate programs, by a search `outermost_programs` which knows no `current`.
- Two halves agree if they are equal, or if both find several: then the run ends with the same words.
- For `Entry` and `Address` with `lower-case`, `look` is made for each of the two entries of `pointed`. If the results differ in a half that still counts (both, or the settled one), the statement is the point, with `Doubt::NameOfSet`; the next step is not reached. Else either of them goes on to step 2. With a program `sub`, `"sub"` is found in both ways (CALLS-1336) and `"SUB"` in one (CALLS-1335, 1353). `ENTRY "Ent"` has the stored name `ent` and is compared in the same way (CALLS-1354).

`Look::one()` is the finding on which both halves agree, or the only one that is not "nothing". It is `None` if they find two different things.

### 2. Whether the statement goes on

`judge(look, by, goes_on, is_entered, &mut settled) -> Goes(Reading) | Skips | Point(Doubt)`. The first line that fits counts:

| # | The halves | Settled | Statement | Result |
| --- | --- | --- | --- | --- |
| 1 | any | yes | any | `Goes` by the settled reading, whatever it finds, also nothing |
| 2 | agree, also on "nothing" | no | any | `Goes`; nothing is settled |
| 3 | find two different things | no | any | `Point(Different)` |
| 4 | only one finds something, and that is one program | no | `CANCEL` of a program which this run has not entered, or which was cancelled since | `Skips`: by both readings it does nothing |
| 5 | only one finds something, one program or several | no | any other `CANCEL` | `Point(OnlyOne)` |
| 6 | the same | no | `CALL`, and nothing else answers the name (`goes_on` is false) | that reading is settled, `Goes` |
| 7 | the same | no | `CALL` with `goes_on`; `Entry`; `Address` | `Point(OnlyOne)` |

- A `CANCEL` for which one half finds several programs is line 5 (CALLS-1338): by that reading the run ends with "there are several programs", by the other it goes on.
- A `CALL` in line 6 which finds several programs ends the run with these words right after (CALLS-1297).
- `Address` which finds nothing gives NULL and the run goes on, so it can never settle anything. `Entry` neither.
- After line 1 the lookups use the settled reading, else the name as written.

`goes_on` is true if the run would go on where no program is found:

- `ON EXCEPTION` or `ON OVERFLOW`, without a description of the input: with one that does not tell of the name the run ends in spite of the phrase, so the `CALL` settles the reading (CALLS-1358);
- a class extension, a library routine which is executed, a routine of the unit test, or one of DL/I, SQLLIB, OpenTP1 or MQ has the name;
- a description of the input (`[[calls]]`) has the name.

A routine which is known but refused is not one of them, as the run ends there too.

Why line 6 is safe: by the other reading the run would end at this statement, so a program that works has the reading which finds it. That decides every later statement too: line 1. Why line 7 is not safe: by the other reading the run goes on with another result. CALLS-1280 shows it, as finding `sub` by either name gives a result that neither reading has.

### 3. Prototypes

A prototype is found while the source is analysed, in `crates/cobaltite-semantics/src/prototypes.rs`, which takes all names in capitals today.

**Two uses of a name are kept apart:**

- A word that names a program prototype or a program inside the source (`REPOSITORY`, `CALL pp`, `CALL … AS pp`) is a COBOL word: its letters never count. `called(p)` stays for it, and for `NESTED`, whose names are contained.
- The name for the system: a new `outside(p) -> Outside { written: String, in_capitals: Option<String> }` takes the place of `externalized(p)`, and of `called(p)` in `Signature::name` for a prototype with `IS EXTERNAL`. It is the literal of `AS` or `PROGRAM-ID` with its letters, or the word with its letters from the heading, as `written_name` of `lower.rs` takes it; `in_capitals` is there if the prototype or program is open. `ProgramNames::defined` of the rules of its file is applied, so with `NOCASE` and for other dialects all is as today. `calls::name_in` gives capitals and is used by the graph too; a second function beside it gives the letters as they are written, for this use and for the literals of `ENTRY`, `CALL` and `REPOSITORY … AS`.

**`CALL "f"` and a prototype with `IS EXTERNAL`** (HRLHLHPDF804, HRLHLHDPF602 (VC 11.0 ja)). The literal goes through `referenced` and is compared with both names of each `Signature`:

| The prototype has the name of the `CALL` | What the `CALL` takes |
| --- | --- |
| by both readings: `"f"` with `CALL "f"`, `F` with `CALL "F"` | the prototype, as today |
| by none: `"f"` with `CALL "F"` | nothing; it is a `CALL` without a prototype (CALLS-1339, 1346, 1347) |
| by one: `f` with `CALL "f"` or `CALL "F"` | the prototype, and the `CALL` is marked with that reading, if this changes the `CALL` |

- It changes the `CALL` if `Prototyped` differs from what the same `CALL` has without a prototype: the convention, a `Derived` of an argument, or the item after `RETURNING`. If nothing differs there is no mark (CALLS-1343).
- What is wrong with the `CALL` by the prototype (UCA030, UCA034, UCA035) is told before the run as today, also for a prototype of one reading, as by that reading the program is refused.
- `PROTOTYPE"REQUIRED"` takes a prototype of either reading as there.
- UCA031, UCA032 and UCA037 compare the names for the system; two names are the same if they are by either reading.

The mark is `CallLetters { name_in_capitals: Option<Operand>, prototype: Option<Reading> }`, a field of `End::Call`. After step 2, if a program, an entry point, a routine or the description answers the `CALL` and `prototype` is `Some(r)`:

| Settled now | Result |
| --- | --- |
| `r` | goes on. That is the usual case: prototype `f` and program `f`, and the `CALL` without a phrase settles it (CALLS-1341) |
| nothing | `Point(Prototype)` (CALLS-1342, 1344) |
| the other reading | refused as not yet: `not supported: CALL of f, whose call prototype f does not count, as the name of a program without quotation marks is F in this run: the CALL is only made with the prototype yet; quotation marks in the PROGRAM-ID of the prototype settle whether it counts` (CALLS-1345) |

If nothing answers, the arguments are not used and the mark says nothing.

**`CALL pp` of a program prototype** (HRLHLHPDF804, HRLHLHPDF206 (VC 11.0 ja)). The header comes from the prototype by its word, so there is no mark. The program which is called has the name for the system: `Prototyped::program` gets both names of `outside`, and `ir/src/calls.rs` puts the second into `name_in_capitals`.

- `pp AS "sub"` calls `sub` and nothing else (CALLS-1348, 1351).
- `pp` without `AS` calls `pp` by one reading and `PP` by the other. A `PROGRAM-ID. pp.` is found by both, so the halves agree and nothing is settled (CALLS-1349). A `PROGRAM-ID. "pp".` is found by one (CALLS-1350).
- `REPOSITORY … PROGRAM pp AS "sub"` is compared with the name of the prototype with its letters.

`check`, lint and the graph take both names of `Prototyped::program` too ([below](#check-lint-and-graph)).

### 4. Order at a statement

1. The copies of `BY CONTENT` and `BY VALUE` are made and the name is read from its item, with the refusals of a name that is no text.
2. `look` and `judge`. A point ends the run here, before the called program, the phrase, the description or a routine is executed. What the program did before stays done.
3. The program is found by the reading, or the phrase, the description or the routine comes in.
4. The arguments are compared with the header, and the rest as in [calls.md](calls.md).

The mark of a prototype is asked between 3 and 4. The refusal is at the statement, also for a literal, as only the run knows what was settled before. A statement which is never reached refuses nothing (CALLS-1307).

If no program of the run is open, no `CALL` has a mark and no program has `lower-case`, `look` is not called and nothing changes. The interpreter and `Ctx` keep this as one flag, made at the start.

### 5. Interpreter

- `find_program`, `find_entry` and `is_program` of `lib.rs` and `entries.rs` ask through one method which has steps 1 and 2.
- The check of the header (`returning_first`) and of the arguments (`arguments_for`) is made with the program that was found, at every level. So an accepted point does not get past them (CALLS-1352).
- An `entryCallback` calls its program as a `CALL` without a phrase does. Its "active" and "finalize" (clentr01, clentr05 of Server Express 4.0 SP2) ask whether the program is executing: where both readings give the same answer it is that one and nothing is settled, else it is the point, with `"active" of an entryCallback for` in place of `CALL of` (`is_executing`). Java counts the first program as executing too, as run does. A service program of OpenTP1 is the one which any reading finds.
- `Machine::policy` gives the policy, that of the file with the statement.

### 6. Compiled programs

- The state and the decision are in `cobaltite-native` (`letters.rs`), so that a warning of an accepted point comes at the statement. `goes_on` is asked there alone: the phrase, and `Answering` with the description of the input.
- For a literal `emit.rs` looks at all findings while it compiles. If there is one and the `CALL` has no mark, the code is that of a `CALL` without a doubt. Else `cbl_letters` gives the reading, 1 or 2, or ends the run, and a `switch` goes to one block for each: `call_finding` compiles it with the checks of its header and arguments. What it has to know of the `CALL` (the phrase, the second name, the mark) is in `Meta::letters`.
- `cbl_counts_prototype` asks the mark, before the arguments, in the block of the finding.
- For an item `cbl_find_program` decides itself, with `has_phrase` as a parameter; for a `CANCEL` it gives -1 where the statement does nothing. A `CANCEL` by a literal in doubt goes the same way.
- `cbl_program_address` (`pointers.rs`) decides itself too. `cbl_calls_routine`, asked before the statement for what is undefined or not known, decides without a change of the state.

### 7. Java

- `Cobol.Letters` has `static Boolean capitals`, `null` while nothing is settled, and the open programs which the run has entered. `main` of a translated program calls `start`, which sets both back. A `CALL` of an open program notes it, a `CANCEL` takes it away: a program can be entered while nothing is settled, by a `CALL` which both readings carry out (`CALL pp`; the further programs of CALLS-1289).
- The texts are written by the translation with the function that run uses (`text_shown`), with a place for the name of an item.
- `Letters.find(key, shown, goesOn, groups…)` is the table of step 2: each group has a name in doubt, a label for what each reading finds ("" for nothing, "!" before a text which ends the run), the text of the point, and "answered" if a routine or a class extension answers a `CALL` of the name, so that the run would go on without a program (calls-1299-item, 1300-item). It gives the label. `Letters.cancel` is the same for a `CANCEL`, with line 4.
- By a literal the code branches on the label. What follows a `CALL` that finds one of two programs is there once, behind both.
- By an item the names in doubt are known while translating: both names of each open program. `find` stands around the name in the `switch` over all programs, where an open program has a label of its own, `#` and its number, so that no two labels are the same. A contained program has "/" before its name where the letters of the others count (`containedApart`), as it is found first in any letters.
- `Letters.ofSet` compares the name in a `SET … TO ENTRY` of an item in both ways, for `lower-case`.
- `Letters.prototype(counts, text, notYet)` is asked right before the arguments of a `CALL` with a mark.
- `WHENEVER … DO CALL` of Pro*COBOL is a `CALL` without a phrase, in all three ways.
- A `CALL pp` whose two names find two single programs, one of them with a name twice after USING, is refused while translating: which arguments the `CALL` passes is only known when it runs (calls-1350-repeated). Where one reading finds such a program and the other none, its arguments are arranged as for a certain one (calls-1282-repeated, 1304-repeated).
- Java takes only the default level of UCA082. A level which accepts it is refused while translating, before anything is written, as for UCA066.

### 8. What asks before the run

| Where | What it takes |
| --- | --- |
| "Is there such a program": `library.rs`, `ir/programs.rs` (`missing_routines` and `keep_links_to_copies`), `untold_arguments`, `refused_call` of `mq.rs` and `opentp1.rs`, `can_miss_program` of Java | a name which either half finds is there |
| "Can it be missing": what `ON EXCEPTION` can meet, `described_data` of `emit.rs`, the statuses which follow a `CALL` | a name which one half does not find can be missing |
| `refused_calls`: conventions, `RETURNING` first, two storages for one parameter | the program or entry point of each half that finds one. It refuses before the run only if no reading lets the `CALL` go on: each half finds what is refused, or finds nothing and the `CALL` has no phrase and no routine has the name. With a phrase, a half which finds nothing goes on, as another `CALL` can have settled it. Else the check at the statement refuses, for the program which is called then |
| `shared_names` | what both halves find; also a `CALL` without a phrase where one finds several programs and the other nothing, as the run ends by both. It skips the others, which `open_letters` has |
| `called_by_literal`, `seen_from` of Java | every program which one of the halves finds |

### 9. TRUNCCALLNAME

`cut_name` (`ir/src/calls.rs`) compares the cut name with a list of the program names in capitals. The list becomes the names as `defined` gives them, and for an open program both; the name of the `CALL` goes through `referenced` first. So the refusal of a name whose cut form is that of the same program comes with `CASE` as it does without (CALLS-1330). A cut name which finds an open program goes through steps 1 and 2 (CALLS-1331).

## check, lint and graph

- `check --json --for run,compile` warns of each `CALL`, `CANCEL` and `SET … TO ENTRY` with a literal which can end the run with UCA082. Category `not-executable`, new ID `run.program.letters` (`ids::RUN_NAME_LETTERS`), without `refused_by`, at the place of the statement. The text is that of the point, with `, so a run which gets to this statement can end there` behind it. It warns:
  - if the halves find two different things;
  - if only one finds something, for a `CALL` with `goes_on`, a `SET … TO ENTRY` and a `CANCEL`, but not for a `CANCEL` of a program which no `CALL` and no pointer names and which is not the first one;
  - for a `CALL` with the mark of a prototype, if its program is found by both halves;
  - for `Doubt::NameOfSet`.
- A `CALL` without a phrase which only one half finds has no warning.
- It is a warning, as a `CALL` before can settle the reading (CALLS-1284). It is silent where the policy of the file accepts the point. A name in an item has no warning.
- `check` compares a `CALL` with its prototype by step 3, as the run does. The graph joins a `CALL` as check does (CALLS-1334).

**check, lint, the data flow, the editor and the graph join a `CALL` with what the run calls**: its arguments, what is done with them, and routines of the library which a program of the name answers. One function decides, `found` of `crates/cobaltite-semantics/src/letters.rs`, for `Linker::named` of `calls.rs` there and for `Scopes::reached` of `crates/cobaltite-graph/src/calls.rs`.

| Type | Has |
| --- | --- |
| `Letters` | a name by the two readings of UCA082, twice the same where nothing is open |
| `Stored`, of each `Entry` | the name for the system (`ProgramNames::defined` by the rules of its file), whether it is an `ENTRY`, whether letters count there |
| `Wanted`, of each `Call` and `Addressed` by its names | what it looks for (`referenced`, or `pointed` for `SET … TO ENTRY`, by the rules of its file), the name as it is written, and the `Readings` |

- Each name goes by the rules of its own file, also between Micro Focus and another dialect (CALLS-1415, 1416, 1431; GRF-122). A program of another dialect finds an `ENTRY` of Micro Focus by the rules of the file with the `ENTRY`, as `names_for_entries`. Two files which are both not of Micro Focus are joined in any letters, not yet by their rules (CALLS-1426, GRF-119).
- For Micro Focus a program comes before an `ENTRY` of its name, within each reading (CALLS-1433, GRF-110, 111).
- `Readings` follows the level of UCA082 in the file with the statement, as `judge`. Refused: either reading (CALLS-1333, 1412). Accepted: the name as written; a `CALL` which has no phrase and whose name no routine answers takes the capitals if only they find something, as the run would end by the other (CALLS-1432, GRF-123). What a description of the input answers, and what an earlier `CALL` has settled, is not known here.
- check takes what both readings find, or the only one which finds something, as `Look::one` of the run; else it is not known which one it is, as for `sub` beside `"SUB"` and `CALL "SUB"` (CALLS-1413). The graph joins what either finds, `ambiguous` if it is more than one program (GRF-117).
- No `Wanted`, no letters: a command of CICS, and a name in an item whose letters count, as the values of items are kept in capitals (CALLS-1422, not yet; how it is to be: [names-in-items.md](names-in-items.md)). Contained programs are looked for first, in any letters (CALLS-1420).
- What finds no program is a `CALL` of a program which is not known: nothing is said of its arguments (CALLS-1410, 1427).
- The text of a finding names a program in capitals, and one of Micro Focus with its letters where another has the name in other letters (CALLS-1411).
- `Settled`, what is kept of other files for the editor, has all programs of a name in capitals, and `passed` chooses among them in the same way (CALLS-1430).
- The summaries of the graph have `letters`, `entry` and `case` of an entry and `wanted` of a `CALL`, where they say more than the name in capitals. The ids stay in capitals: what is not found is `missing:SUB` beside `program:SUB` (GRF-116). The summaries of all sources are compared anew with `--base` (GRF-121); a base of format 25, whose `ENTRY` has no letters, is refused (GRF-124).

## Refusals

### UCA082

| Field | Value |
| --- | --- |
| Name | `unspecified.calls.unquoted-program-id-with-case-mf`, in `unspecified/calls.toml` |
| Class, scope | `unknown`, `MF` |
| `what` | whether the name of a separate program or prototype whose PROGRAM-ID has no quotation marks is in capitals with CASE, and whether a name with a capital letter in SET ... TO ENTRY finds a program with NOCASE and FOLD-CALL-NAME"LOWER" |
| `searched` | HRCDRHCDIR1R, HRLHLHCLANU005, HRCDRHCDIR3F, HRLHLHPDFX02; COBOL for UNIX on HP MPE/iX 5.0, `user-guide-24`; [the search record](../docs/evidence/micro-focus.md#mf-case-default), with the web |
| `values` | `["as-written"]` |
| `refuse`, the default | the statement ends the run, exit status 1 |
| `measured` | refused with the usual words for a point without a source, as Micro Focus has none that may be measured |
| `unguaranteed` | goes on with a warning, with the name as written, which is settled by this. For `Doubt::NameOfSet` the name in the `SET` as written against the stored names, so `"SUB"` does not find `sub`; nothing is settled |
| `why` of `unguaranteed` | the name is as it is written, as in the example of the User Guide of COBOL for UNIX on HP MPE/iX 5.0 (`user-guide-24`), which does not name CASE, and as HRCDRHCDIR1R has it for external symbols |

A program which the default runs to its end has the same result with `unguaranteed`.

One function in `programs.rs` makes the words for all three ways. A remedy in capitals is left out where another program has that name already (CALLS-1294, 1296, 1338). `X` is `CALL of`, `CANCEL of`, `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` (`By::Address`, [mf-program-address.md](mf-program-address.md)), `sub` after it the name in the statement, and `sub` as the program its PROGRAM-ID; `SUB` is its name in capitals:

| Doubt | Text (the usual end of a point follows) |
| --- | --- |
| `OnlyOne`, found as written | `X sub, which finds the program sub only if its name is sub and not SUB: without quotation marks and with CASE no page settles which it is (HRCDRHCDIR1R, HRLHLHCLANU005); PROGRAM-ID "sub" or PROGRAM-ID "SUB" does` |
| `OnlyOne`, found in capitals | `X SUB, which finds the program sub only if its name is SUB and not sub: …`, the rest the same |
| `Different` | `X SUB, which does not find the same if the name of the program sub is sub and if it is SUB: …`, the rest the same |
| `Prototype` | `CALL of f, whose call prototype f counts only if its name is f and not F: …`, the rest the same. For the reading in capitals `if its name is F and not f` |
| `NameOfSet` | `X SUB with FOLD-CALL-NAME"LOWER" and without CASE, which finds sub only if NOCASE puts both names in capitals: the directive does not affect the name in this statement (HRCDRHCDIR3F), and no page tells what NOCASE does then (HRCDRHCDIR1R); the name in small letters settles it` |

In `NameOfSet` `sub` is the stored name of the first program or entry point which only one of the two ways finds. Which program the other texts name after `the program`: the first one, in the order of the run, of the open programs which have the name of the statement by exactly one of their two names and are in the scope of the statement. That is the same for one program and for several, and for a half which finds an entry point or a program with quotation marks: these are not named, as their names are certain. If there is none, as for `CALL pp` where the statement has two names, the prototype is named: `if the name of the program prototype pp is pp and if it is PP`.

### Refusals which go or stay

- UDI005 (`CASE` with `FOLD-CALL-NAME`) goes: HRCDRHCDIR3F (ED 2.1 ja) tells which names are folded, and says that a `.obj` file needs `CASE` with it. The code moves to `[retired]` of `unspecified/directives.toml`, its name to the retired names. UDI050, which names it, keeps its line.
- `there are several programs …` comes for two contained programs whose names differ only in letters (CALLS-1321), at the statement which names them.
- IDENTIFIERLEN (UDI080) compares names without their letters, as today.

## Decisions

- **The reading is settled by the run, not by a rule.** Taking one reading always would give a wrong result without a word to a program written for the other. Refusing every such program would stop those which only one reading lets run.
- **After it is settled nothing is a point any more.** A program that works has the settled reading, so a later `CALL "SUB"` finds nothing, and the phrase is executed or the run ends as for any missing program (CALLS-1283, 1286, 1298).
- **Finding the program by either name was ruled out**: CALLS-1280 has a result by it which neither reading has.
- **A `CANCEL` of a program which was not entered is no point**, as it does nothing by both readings (HRLHLHPDF805 (ED 2.1 en); CALLS-1287, 1288), unless one reading finds several programs.
- **A description of the input or a routine with the name makes a `CALL` a point as the phrase does** (CALLS-1299 to 1301): by one of the readings it answers, and the run goes on.
- **A prototype and a program of the same word have the same reading**, so `CALL "f"` of both is no point (CALLS-1341).
- **A `CALL` is made once, with the prototype.** Making it a second time without it, for the runs settled the other way, would serve only a source with a prototype `f`, a program `"f"` and a third open program which was called in capitals before.
- **Contained programs have no point**: HRLHLHPDFX02 (ED 2.1 en) is about them alone.
- **An entry point is looked for by the rules of the caller**, as a program is, if the caller is a program of Micro Focus. Going by the rules of the program with the `ENTRY` made a `CALL "e"` with `CASE` find `ENTRY "E"` of a file with `NOCASE` (CALLS-1328, 1329). A caller of another dialect finds the `ENTRY` of a Micro Focus file by the rules of that file (`names_for_entries`). Only Micro Focus has `ENTRY` (`dialects/MF.toml`): two IBM files with different `PGMNAME` are refused for it (CALLS-1355).
- **GnuCOBOL keeps `same-case`**, which counts the letters of contained programs too, as measured with cobc 3.2. So `CASE` needs a value of its own.

## Programs which change

| Source, with `CASE` | Before | Now | What to do |
| --- | --- | --- | --- |
| `PROGRAM-ID. sub.` and `CALL "sub"` with `ON EXCEPTION`, `SET … TO ENTRY "sub"`, or `CANCEL "sub"` of a program that was entered, such as the first one, and no `CALL` without a phrase before (CALLS-1280, 1290, 1317) | ran | stops with UCA082 | quotation marks |
| the same with `"SUB"` (CALLS-1289, 1291, 1293) | not found: phrase executed, `CANCEL` without effect | stops with UCA082 | quotation marks |
| no `PROGRAM-ID` in `sub.cbl` (CALLS-1356) | the name was `SUB` | it is `sub` | `CALL "sub"`, or `NOCASE` |
| `PROGRAM-ID. sub.` and `CALL "SUB"` without a phrase (CALLS-1282, 1292, 1303) | no program | the program is called | nothing |
| `PROGRAM-ID. sub.` beside `"SUB"` or `SUB`, and `CALL "SUB"` first (CALLS-1294, 1296) | `SUB` was called | stops with UCA082 | quotation marks |
| `PROGRAM-ID. sub.` and `Sub.`, and `CANCEL "SUB"` first (CALLS-1338) | no effect | stops with UCA082 | quotation marks |
| `PROGRAM-ID. cbl_or.`, the name of a library routine in small letters, and `CALL "cbl_or"` or `CALL "CBL_OR"` first (CALLS-1299, 1300) | the program, or the routine | stops with UCA082 | another name, or quotation marks |
| `PROGRAM-ID. sub.`, and a description of the input which answers `SUB` (CALLS-1301) | the description answered | stops with UCA082 | quotation marks |
| a call prototype `f` without quotation marks from which the `CALL` takes something, and a program `"f"` or `"F"` (CALLS-1342, 1344) | the prototype counted | stops with UCA082 | quotation marks in the prototype |
| a call prototype `"f"` and `CALL "F"` (CALLS-1339, 1346, 1347) | the prototype counted | it does not count | the same letters in both |
| `CALL pp` of a program prototype with small letters, without a phrase (CALLS-1348 to 1350) | no program | the program is called | nothing |
| `CALL pp` with `ON EXCEPTION`, whose name for the system is found by one reading only, as `pp AS "SUB"` with `PROGRAM-ID. sub.` (CALLS-1351) | the phrase was executed | stops with UCA082 | quotation marks in the `PROGRAM-ID` of the program |
| a contained program, named in other letters (CALLS-1318 to 1320, 1322) | not found, or a separate program | it is called | another name for the separate one |
| two contained programs `in1` and `IN1` (CALLS-1321) | each was called | stops: several programs | another name |
| a caller with `CASE` and an `ENTRY` in a file with `NOCASE` (CALLS-1328) | found by the letters of the file with the `ENTRY` | found by those of the caller | the same directive in both files |
| `CASE` with `FOLD-CALL-NAME`, `DIALECT"ENTCOBOL"` (CALLS-1323 to 1326) | refused, UDI005 | runs | nothing |
| `TRUNCCALLNAME` and a name with small letters which is cut (CALLS-1330, 1331) | not found, or called | refused as without `CASE`; or stops with UCA082 | another name, or quotation marks |

A source with `NOCASE`, the default, changes in four cases:

| Source, with `NOCASE` | Before | Now | What to do |
| --- | --- | --- | --- |
| it calls a program `PROGRAM-ID. sub.` of a file with `CASE`, without a phrase (CALLS-1304) | no program | the program is called | nothing |
| the same with `ON EXCEPTION` (CALLS-1305) | the phrase was executed | stops with UCA082 | quotation marks and capitals: `PROGRAM-ID. "SUB".` |
| it calls an `ENTRY "e"` of a file with `CASE` (CALLS-1329) | found | not found | the same directive in both files |
| `FOLD-CALL-NAME"LOWER"`: `SET … TO ENTRY` with a capital letter in the name, as `"SUB"` of a program `sub` (CALLS-1335, 1353, 1354) | the program was found | stops with UCA082 | the name in small letters, `"sub"`, which runs as before (CALLS-1336) |

In Java a name in an item with `FOLD-CALL-NAME"LOWER"` now finds its program (CALLS-1327).

The ways out:

- `PROGRAM-ID. "sub".` (and `END PROGRAM "sub".`): the name is the literal. This is the one to prefer.
- `FOLDCALLNAME"UPPER"` in all files of the run, if no two names differ only in their letters (calls-1323-two): names of `PROGRAM-ID`, `CALL`, `CANCEL` and `ENTRY` are in capitals. The name in a `SET … TO ENTRY` has to be written in capitals.
- `NOCASE` in all files: letters do not count.

### The guide

[program-names.md](../docs/using/program-names.md#small-letters-with-case) has a row for each group of the two tables above, the example of a refusal with its remedy, and the ways out. `small_letters_with_case_hrcdrhcdir1r_hrlhlhclanu005` in `apps/cobaltite-cli/tests/guide_program_names.rs` runs it.

## Neighbours

`ADDRESS OF PROGRAM` takes from here `pointed`, `look`, `judge` and the texts. It adds the value `By::Address` and its search `outermost_programs`, which `look` calls for it. A program that is not found gives NULL, so an open one is always the point while nothing is settled, never NULL.

Places shared with the forms of `CALL` ([calls.md](calls.md)); which program is found is decided first, and what its arguments may be after it, so the two do not depend on each other:

| File | There | Here |
| --- | --- | --- |
| `ir/src/conventions.rs` | `refused_calls` asks `taken` and `known_doubt` for the program found | they are asked for the finding of each half |
| `ir/src/lower.rs`, `lib.rs` | fields for the parameters | the fields `name_in_capitals` and `CallLetters` |
| `interp/src/lib.rs`, `entries.rs` | `arguments_for`, after the lookup | the lookup before it |
| `llvm/src/emit.rs`, `emit/entries.rs` | `call_entry` has `is_literal` | each finding of the `switch` passes it on |
| `native/src/meta.rs` | its fields, `VERSION` | one field more, one version more than the joined tree |
| `native/src/programs.rs`, `java/src/calls.rs` | arguments of the program found | the lookup and the labels |

## Known limits

- Java that starts a translated program with `run` and not with `main` keeps the reading which an earlier run in the same JVM settled, as it does with the points of [policy-at-run-time.md](policy-at-run-time.md).
- All tests which the unit test runner executes in one process are one run, so a `CALL` in one test settles the reading for the next.
- `check` does not see a name in an item, and cannot tell which statement comes first.
- A `CALL` whose prototype counts by one reading only is refused as not yet if the run has settled the other one (CALLS-1345).
- Not yet: the letters of a name in an item. check, lint and graph join it with a program in any letters (CALLS-1422, GRF-118).
- Not yet: `find`, `export`, the search of the language server and the rules SCP003 and SCP004 take names in any letters. The diagnostics of the language server are those of check.
- Names which another rule than that of the letters changes, `MAPNAME` or `PGMNAME(COMPAT)`, are found by check and graph only where the names are the same without it.
