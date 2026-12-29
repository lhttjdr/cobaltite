# Micro Focus: the letters of a program name

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1280 to CALLS-1334. Their programs are in `design/probes/names-of-programs`, each named in brackets in its row. How a CALL works otherwise: [calls.md](calls.md).

## Purpose and limits

Whether `CALL`, `CANCEL` and `SET … TO ENTRY` find a program whose name has other letters (`sub`, `SUB`), for Micro Focus with the directives `CASE`, `NOCASE` and `FOLD-CALL-NAME`. The other dialects keep their rules.

- Not here: which level and platform has `CASE` as its default (still `NOCASE`), and the letters of names in the graph and lint.
- `CHAIN` is refused before it looks for a program. `LINK` and `XCTL` of CICS find a program in any letters and stay so.
- `INVOKE` and names of classes and methods are not concerned.

## What the pages say

| Question | Answer | Page |
| --- | --- | --- |
| Names outside, with `CASE` | not converted to capitals; Program-ID and called names are among them | HRCDRHCDIR1R (ED 2.1 ja) |
| `PROGRAM-ID. sub.` without quotation marks | "the externalized name is created by folding the name to upper case" | HRLHLHCLANU005 (ED 2.1 en) |
| `PROGRAM-ID. "sub".` | the literal, as it is written | HRLHLHCLANU005 (ED 2.1 en) |
| Name of a contained program | "handled in a case-insensitive manner", also in quotation marks; two of one name are forbidden | HRLHLHPDFX02 (ED 2.1 en), HRCDRHCDIR3F (ED 2.1 ja) |
| `FOLD-CALL-NAME` | folds the names of `CALL`, `CANCEL`, `ENTRY`, `CHAIN` and `PROGRAM-ID`; does not change `SET … TO ENTRY` | HRCDRHCDIR3F (ED 2.1 ja) |

The first two stand against each other for a separate program whose name has no quotation marks and has a small letter: it is `sub` or it is `SUB`. All other cases are settled.

## Parts

| Part | Where | Used by |
| --- | --- | --- |
| The rule for the letters (`ProgramNames`) | `crates/cobaltite-rules/src/run.rs`; set by `directives/MF.toml` and `src/options/settings.rs` | all |
| Both names of a program | `Program` in `crates/cobaltite-ir/src/lib.rs`, set in `lower.rs`; `ProgramMeta` in `crates/cobaltite-native/src/meta.rs` | run, compiled programs, Java |
| **What a name finds, and whether the statement may go on (`look`, `judge`)** | `crates/cobaltite-runtime/src/programs.rs` | all that ask today; nobody compares the letters in another place |
| The settled reading | a field of `Machine` (`cobaltite-interp`), a field of `Ctx` (`cobaltite-native`), a static field of `Cobol.Letters` (Java) | run; compiled programs; Java |
| Warning before the run | `apps/cobaltite-cli/src/refusals.rs`, beside `shared_names` | check |

## Data and states

### Values of `run.program-names`

| Value | Set by | Separate program, `ENTRY` | Contained program | `SET … TO ENTRY` |
| --- | --- | --- | --- | --- |
| `any-case` | `NOCASE`, alone or with `FOLD-CALL-NAME"UPPER"` | capitals | capitals | capitals |
| `lower-case` | `NOCASE` with `FOLD-CALL-NAME"LOWER"` | small letters | small letters | small letters |
| `same-case-outside` (new, `OuterCase`) | `CASE` | as written | capitals | as for `CALL` |
| `upper-case-but-set` (new) | `CASE` with `FOLD-CALL-NAME"UPPER"` | capitals | capitals | the name in the `SET` as written, compared with the folded one of the program |
| `lower-case-but-set` (new) | `CASE` with `FOLD-CALL-NAME"LOWER"` | small letters | small letters | the same |
| `same-case` | GnuCOBOL | as written | as written | as for `CALL` |

- `ProgramNames::defined` and `referenced` give the names as today. A new `pointed(name, is_outer)` gives the name of a `SET … TO ENTRY`; it is `referenced` for all but the two `-but-set` values, which leave the name of an outer program as written and fold that of a contained one.
- `find_program` and `find_entry` take a `By` (`Call`, `Cancel`, `Set`) in place of only `is_dynamic`, and choose `referenced` or `pointed` by it.
- One function in `settings.rs` derives the value from whether `CASE` is on and what `FOLD-CALL-NAME` says, after each directive, so the order does not matter. A value from a user's rule file stays, but `same-case` there with dialect MF counts as `CASE` when `FOLD-CALL-NAME` is given.
- `DIALECT"ENTCOBOL"` and other directives which set `FOLD-CALL-NAME` go through the same function (CALLS-1324).
- `ProgramNames::has_case` is true for `same-case-outside`. `probe.rs` compares with it and accepts the new value where it accepts `same-case`.

### The two names of an open program

A program is **open** if all of this holds. Then it has a second name, `Program::name_in_capitals: Option<String>`; else that is `None`.

1. Its value is `same-case-outside`.
2. It is a program and not contained in another one.
3. Its `PROGRAM-ID` is a word: no literal, with or without a prefix (`z"sub"`), and no `AS`. A program whose name comes from its file is not open.
4. The name it would have with `NOCASE`, after `MAPNAME`, differs from its name. So `SUB` is not open (CALLS-1311), and `sub-1` with `MAPNAME` has `sub01` and `SUB01` (CALLS-1302, 1303).

`Named::name_in_capitals()` gives it, `None` by default. `ProgramMeta` gets the same field, and `VERSION` of `meta.rs` goes up by one. The names of `ENTRY` are literals and never open.

### The settled reading

`enum Reading { AsWritten, InCapitals }`. The state is `Option<Reading>`, one for the whole run, `None` at its start. Only a `CALL` changes it, once, from `None`; `CANCEL` and the end of a program do not set it back. All open programs of the run have the same reading, as it is about what the compiler does and not about one program.

## Steps

### 1. What the name finds

`look(programs, names, current, name, by, is_dynamic) -> Look { written, capitals }`. Each half is what the statement finds if every open program has its first or its second name: nothing, one program, several programs, or an entry point (one or several). The order inside a half is that of today: contained programs and those around, separate programs, then, not for `CANCEL`, entry points. `names` are the rules of the program with the statement, for entry points too.

`Look::one()` is the finding on which both halves agree, or the only one that is not "nothing". It is `None` if they find two different things.

### 2. Whether the statement goes on

`judge(look, by, goes_on, is_entered, &mut settled) -> Goes | Skips | Point(Doubt)`, in this order:

| # | The halves | Settled | Statement | Result |
| --- | --- | --- | --- | --- |
| 1 | agree, also on "nothing" | any | any | `Goes` |
| 2 | find two different things | any | any | `Point(Both)` |
| 3 | only one reading finds something | that reading | any | `Goes` |
| 4 | the same | the other reading | any | `Point(Settled)` |
| 5 | the same | not yet | `CANCEL` of a program which this run has not entered, or which was cancelled since | `Skips`: by both readings it does nothing |
| 6 | the same | not yet | `CANCEL` of any other | `Point(Unsettled)` |
| 7 | the same | not yet | `CALL`, and nothing else answers the name (`goes_on` is false) | the reading is settled, `Goes` |
| 8 | the same | not yet | `CALL` with `goes_on`; `SET … TO ENTRY` | `Point(Unsettled)` |

After `Goes` the lookups of the statement use the settled reading, or the name as written if nothing is settled.

`goes_on` is true if the run would go on where no program is found:

- `ON EXCEPTION` or `ON OVERFLOW`;
- a class extension, a library routine which is executed, a routine of the unit test, or one of DL/I, SQLLIB, OpenTP1 or MQ has the name;
- a description of the input (`[[calls]]`) has the name.

A routine which is known but refused is not one of them, as the run ends there too.

Why row 7 is safe: by the other reading the run would end at this statement, so a program that works has the reading which finds it. Why row 8 is not: by the other reading the run goes on with another result. The program of CALLS-1280 shows it, as finding `sub` by either name gives a result that neither reading has.

### 3. Order at a statement

1. The copies of `BY CONTENT` and `BY VALUE` are made and the name is read from its item, with the refusals of a name that is no text.
2. `look` and `judge`. A point ends the run here, before the called program, the phrase, the description or a routine is executed. What the program did before stays done.
3. The program is found by the reading, or the phrase, the description or the routine comes in.
4. The arguments are compared with the header, and the rest as in [calls.md](calls.md).

The refusal is at the statement, also for a literal, as only the run knows what was settled before. A statement which is never reached refuses nothing (CALLS-1307).

If no program of the run is open, `look` is not called and nothing changes. The interpreter and `Ctx` keep this as one flag, made at the start.

### 4. Interpreter

- `find_program`, `find_entry` and `is_program` of `lib.rs` and `entries.rs` ask through one method which has steps 1 and 2.
- An `entryCallback` calls its program as a `CALL` without a phrase does. `is_callback_active` and the service programs of OpenTP1 use `one()` and settle nothing.
- `Machine::policy` gives the policy, that of the file with the statement.

### 5. Compiled programs

- The state and the decision are in `cobaltite-native`, so that a warning of an accepted point comes at the statement.
- New function: `cbl_letters(ctx, caller, name, len, by, is_dynamic, goes_on, what) -> i32`: 0 the statement does nothing (`Skips`), 1 the name as written counts, 2 the name in capitals counts. A point ends the run in it. `goes_on` is what the compiler knows, the phrase and the routines; the function itself adds the description of the input.
- For a literal `emit.rs` calls `look` while it compiles. If the halves agree, the code is that of today. Else it emits `cbl_letters` and a `switch` to one block for each finding, each compiled with `call_found`, `call_entry` or what comes when nothing is found.
- For an item `cbl_letters` is emitted before `cbl_find_program` only if a program of the run is open. `Ctx::find_program` and `cbl_find_entry` then use the settled reading. `cbl_find_entry` gets the caller as a new parameter.
- `cbl_program_address` (`pointers.rs`) calls the same judge itself.

### 6. Java

- `Cobol.Letters` has `static Boolean capitals`, `null` while nothing is settled. `main` of a translated program sets it to `null`.
- `Letters.only(boolean capitals, boolean goesOn, String unsettled, String other)` is rows 3, 4, 7 and 8 for a finding of one reading. The texts are written by the translation from the same function of `cobaltite-runtime` as for run.
- `Letters.cancels(boolean capitals, boolean isEntered, String unsettled, String other)` is rows 3 to 6 and returns whether the `CANCEL` is executed. While nothing is settled, the first program of the run is the only open one which can have been entered, so `isEntered` is whether the found one is that.
- Two different findings (row 2) end the run with the text at the statement.
- For an item, the names with a doubt are known while translating: the first and second names of the open programs. A `switch` over these stands before the one over all names. In that one an open program has two labels, and a contained program the one in capitals; a separate program which has the same label as a contained one gets `/` before it, as for the names of IBM.
- With `lower-case` and `lower-case-but-set` the item is folded with `Cobol.lowerCase` (CALLS-1327). The line `call_names_cut` of `three_ways/differences.tsv` goes if this was its only cause.
- Java takes only the default level of UCA079. A level which accepts it is refused while translating, before anything is written, as for UCA066.

### 7. What asks before the run

| Where | What it takes |
| --- | --- |
| "Is there such a program": `library.rs`, `ir/programs.rs` (`missing_routines` and `keep_links_to_copies`), `untold_arguments`, `refused_call` of `mq.rs` and `opentp1.rs`, `can_miss_program` of Java | a name which either half finds is there |
| "Can it be missing": what `ON EXCEPTION` can meet, `described_data` of `emit.rs`, the statuses which follow a `CALL` | a name which one half does not find can be missing |
| `refused_calls`: conventions, `RETURNING` first, two storages for one parameter | the program of `one()`; without one it says nothing, and the statement ends in the point |
| `shared_names` | as today where the halves agree; it skips the others |
| `called_by_literal`, `seen_from` of Java | every program which one of the halves finds |

### 8. TRUNCCALLNAME

`cut_name` (`ir/src/calls.rs`) compares the cut name with a list of the program names in capitals. The list becomes the names as `defined` gives them, and for an open program both; the name of the `CALL` goes through `referenced` first. So the refusal of a name whose cut form is that of the same program comes with `CASE` as it does without (CALLS-1330). A cut name which finds an open program goes through steps 1 and 2 (CALLS-1331).

## check, lint and graph

- `check --json --for run,compile` warns of each `CALL`, `CANCEL` and `SET … TO ENTRY` with a literal which can end the run with UCA079. Category `not-executable`, new ID `run.program.letters` (`ids::RUN_NAME_LETTERS`), without `refused_by`, at the place of the statement. The text is that of the point, with `, so a run which gets to this statement can end there` behind it. It warns:
  - if the halves find two different things;
  - if only one finds something, for a `CALL` with `goes_on`, a `SET … TO ENTRY` and a `CANCEL`;
  - for another `CALL` only if a second `CALL` with a literal in the run needs the other reading.
- It is a warning, as a `CALL` before can settle the reading (CALLS-1284). It is silent where the policy of the file accepts the point. A name in an item has no warning.
- `check` for sizes and numbers of arguments, lint and graph take the names in capitals, with `CASE` too. They then join `CALL "SUB"` with `PROGRAM-ID. "sub"` (CALLS-1334), and the check of sizes stays right for an open program (CALLS-1333).

## Refusals

### UCA079

| Field | Value |
| --- | --- |
| Name | `unspecified.calls.unquoted-program-id-with-case-mf`, in `unspecified/calls.toml` |
| Class, scope | `unknown`, `MF` |
| `what` | whether the name of a separate program whose PROGRAM-ID has no quotation marks is in capitals with CASE |
| `searched` | HRCDRHCDIR1R, HRLHLHCLANU005, HRCDRHCDIR3F, HRLHLHPDFX02 and the section of `docs/evidence/micro-focus.md` on CASE |
| `values` | `["as-written"]` |
| `refuse`, the default | the statement ends the run, exit status 1 |
| `measured` | refused with the usual words for a point without a source, as Micro Focus has none that may be measured |
| `unguaranteed` | goes on with a warning: the settled reading; if none, the name as written, which is settled by this. In row 2 of the table too |

A program which the default runs to its end has the same result with `unguaranteed`.

One function in `programs.rs` makes the words for all three ways. `X` is `CALL of`, `CANCEL of` or `SET ... TO ENTRY`, `sub` after it the name in the statement, and `sub` as the program its PROGRAM-ID; `SUB` is its name in capitals:

| Doubt | Text (the usual end of a point follows) |
| --- | --- |
| `Unsettled`, found as written | `X sub, which finds the program sub only if its name is sub and not SUB: without quotation marks and with CASE no page settles which it is (HRCDRHCDIR1R, HRLHLHCLANU005); PROGRAM-ID "sub" or PROGRAM-ID "SUB" does` |
| `Unsettled`, found in capitals | `X SUB, which finds the program sub only if its name is SUB and not sub: …`, the rest the same |
| `Settled` | the same, with `, and a CALL before needed the other name` after `SUB` or `sub`, before the colon |
| `Both` | `X SUB, which does not find the same if the name of the program sub is sub and if it is SUB: …`, the rest the same |

If several open programs are concerned, the first of the run is named.

### Refusals which go or stay

- UDI005 (`CASE` with `FOLD-CALL-NAME`) goes: HRCDRHCDIR3F (ED 2.1 ja) tells which names are folded, and says that a `.obj` file needs `CASE`. The code moves to `[retired]` of `unspecified/directives.toml`, its name to the retired names. UDI050, which names it, keeps its line.
- `there are several programs …` comes for two contained programs whose names differ only in letters (CALLS-1321), at the statement which names them.
- IDENTIFIERLEN (UDI080) compares names without their letters, as today.

## Decisions

- **The reading is settled by the run, not by a rule.** Taking one reading always would give a wrong result without a word to a program written for the other. Refusing every such program would stop those which only one reading lets run.
- **Finding the program by either name was ruled out**: CALLS-1280 has a result by it which neither reading has.
- **A `CANCEL` of a program which was not entered is no point**, as it does nothing by both readings (HRLHLHPDF805 (ED 2.1 en); CALLS-1287, 1288).
- **A description of the input or a routine with the name makes a `CALL` a point as the phrase does** (CALLS-1299 to 1301): by one of the readings it answers, and the run goes on.
- **Contained programs have no point**: HRLHLHPDFX02 (ED 2.1 en) is about them alone.
- **An entry point is looked for by the rules of the caller**, as a program is. Going by the rules of the program with the `ENTRY` made a `CALL "e"` with `CASE` find `ENTRY "E"` of a file with `NOCASE` (CALLS-1328, 1329). This holds for all dialects.
- **GnuCOBOL keeps `same-case`**, which counts the letters of contained programs too, as measured with cobc 3.2. So `CASE` needs a value of its own.

## Programs which change

| Source, with `CASE` | Before | Now | What to do |
| --- | --- | --- | --- |
| `PROGRAM-ID. sub.` and `CALL "sub"` with `ON EXCEPTION`, `SET … TO ENTRY "sub"`, or `CANCEL "sub"` after it, and no `CALL` without a phrase before | ran | stops with UCA079 | quotation marks |
| the same with `"SUB"` | not found: phrase executed, `CANCEL` without effect | stops with UCA079 | quotation marks |
| `PROGRAM-ID. sub.` and `CALL "SUB"` without a phrase | no program | the program is called | nothing |
| `PROGRAM-ID. sub.` beside `PROGRAM-ID. "SUB".` or `PROGRAM-ID. SUB.`, and `CALL "SUB"` | `SUB` was called | stops with UCA079 | quotation marks |
| a contained program, named in other letters | not found, or a separate program | it is called | another name for the separate one |
| two contained programs `in1` and `IN1` | each was called | stops: several programs | another name |
| a caller with `CASE` and an `ENTRY` in a file with `NOCASE`, or the other way round | found by the letters of the file with the `ENTRY` | found by those of the caller | the same directive in both files |
| `CASE` with `FOLD-CALL-NAME`, `DIALECT"ENTCOBOL"` | refused, UDI005 | runs | nothing |
| `TRUNCCALLNAME` with small letters | not found | as without `CASE` | another name |

A source with `NOCASE`, the default, changes only by the row on `ENTRY`, and in Java by `FOLD-CALL-NAME"LOWER"` with a name in an item.

The ways out:

- `PROGRAM-ID. "sub".` (and `END PROGRAM "sub".`): the name is the literal. This is the one to prefer.
- `FOLDCALLNAME"UPPER"` in all files of the run: names of `PROGRAM-ID`, `CALL`, `CANCEL` and `ENTRY` are in capitals. The name in a `SET … TO ENTRY` has to be written in capitals.
- `NOCASE` in all files: letters never count.

### Text for the guide

For `docs/using/program-names.md`; a test in `apps/cobaltite-cli/tests/guide_program_names.rs` runs its example. The opening sentence there on which sources are affected gets "or, for Micro Focus, the directive `CASE`".

Row of the table:

> | `CASE`, `PROGRAM-ID. sub.` without quotation marks, and `CALL "sub"` with `ON EXCEPTION`, `CANCEL "sub"` or `SET … TO ENTRY "sub"` | Micro Focus | the program was found | refused at the statement, with `UCA079` | [Put the name in quotation marks](#small-letters-with-case) |
>
> | `CASE`, and a contained program named in other letters | Micro Focus | not found, or a separate program was called | the contained program is called (HRLHLHPDFX02) | Give the separate program another name |
>
> | `CASE` with `FOLD-CALL-NAME` | Micro Focus | refused with `UDI005` | the names are folded (HRCDRHCDIR3F) | Nothing |

Section `small-letters-with-case`:

> **With `CASE`, write a program name with small letters in quotation marks.** Without them one page has the name as it is written (HRCDRHCDIR1R) and another has it in capitals (HRLHLHCLANU005). A statement whose result depends on it stops the run.
>
> - **Remedy:** `PROGRAM-ID. "sub".` and `END PROGRAM "sub".`
> - Or set `FOLDCALLNAME"UPPER"` for all files. Names in `CALL`, `CANCEL`, `ENTRY` and `PROGRAM-ID` are then in capitals; write the name in `SET … TO ENTRY` in capitals yourself.
> - Or set `NOCASE` for all files, if no two names differ only in their letters.
> - A `CALL` without `ON EXCEPTION` runs: if the program had the other name, the run would end there. The statements after it take the same name.
> - `cobaltite check --json --for run,compile` tells of these statements before the run, with the ID `run.program.letters`.

The example is `second.cbl` of the probes, with its refusal, and `quoted.cbl` with its result.

Also to change in three languages: `docs/dialects/compatibility/option-effects.md` (`CASE` and `FOLD-CALL-NAME`), the version table of `docs/dialects/compatibility/README.md`, `docs/using/json.md` (the new ID), `docs/unspecified-behaviour.md` (UCA079 in, UDI005 out). In English: `docs/unspecified-inventory.tsv` and the section on `CASE` in `docs/evidence/micro-focus.md`.

## Order of the code

Two commits, each complete with its tests, rows and guide lines:

1. **The settled part**: the values of `run.program-names`, `CASE` with `FOLD-CALL-NAME`, contained programs in any letters, `By` for `SET … TO ENTRY`, entry points by the rules of the caller, TRUNCCALLNAME without open programs, the folded item in Java. Rows CALLS-1318 to 1330. The name of a separate program still counts as it is written, so UCA079 is not there yet.
2. **Open programs**: the second name, `look` and `judge`, the state in the three ways, UCA079, the warning of `check`. All other rows.

Texts and tests of today which change with them:

- `crates/cobaltite-rules/src/options.rs` (two tests of UDI005), `crates/cobaltite-interp/tests/micro_focus_defaults.rs` (its line of UDI005), the row RAD-035, `options_dump/hashes.tsv`.
- The comment on `program-names` in `rules/MF-run.toml` says that names of contained programs have a case everywhere. HRLHLHPDFX02 (ED 2.1 en) says the opposite.
- `Unspecified.java` is generated. `unspecified/run.toml` lists the values of `run.program-names` at URR042: the new ones are for Micro Focus and are not added there.

Places shared with the forms of `CALL` ([calls.md](calls.md)); which program is found is decided first, and what its arguments may be after it, so the two do not depend on each other:

| File | There | Here |
| --- | --- | --- |
| `ir/src/conventions.rs` | `refused_calls` asks `taken` and `known_doubt` for the program found | the program comes from `one()` |
| `ir/src/lower.rs`, `lib.rs` | fields for the parameters | the field `name_in_capitals` |
| `interp/src/lib.rs`, `entries.rs` | `arguments_for`, after the lookup | the lookup before it |
| `llvm/src/emit.rs`, `emit/entries.rs` | `call_entry` has `is_literal` | each finding of the `switch` passes it on |
| `native/src/meta.rs` | its fields, `VERSION` | one field more, one version more than the joined tree |
| `native/src/programs.rs`, `java/src/calls.rs` | arguments of the program found | the lookup and the labels |

## Known limits

- Java that starts a translated program with `run` and not with `main` keeps the reading which an earlier run in the same JVM settled, as it does with the points of [policy-at-run-time.md](policy-at-run-time.md).
- All tests which the unit test runner executes in one process are one run, so a `CALL` in one test settles the reading for the next.
- `check` does not see a name in an item, and cannot tell which statement comes first.
- Lint and graph do not know `CASE` yet: they join names in any letters.
