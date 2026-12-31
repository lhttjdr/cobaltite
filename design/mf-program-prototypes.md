# Micro Focus: CALL with a literal beside a program prototype

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1974, CALLS-1975 and CALLS-1980 to CALLS-2009; `STR-043` of [cases/program-structure.tsv](cases/program-structure.tsv). `CALL … AS` and `CALL X` of a name of the REPOSITORY paragraph are not changed: `prototypes/called_as.rs`.

## Purpose and limits

`CALL "P1"` is checked against `PROGRAM-ID. P1 IS PROTOTYPE.` of the same source as it is against `PROGRAM-ID. P1 IS EXTERNAL.` One which fits runs, one which does not is the point UCA030. What a page or the article does not refuse keeps running, and `check` tells it. Only for Micro Focus, at each level: the grammar reads `IS PROTOTYPE` below level 12 too, and only `--strict` refuses it there.

## What the sources say

| Question | Answer | Source |
| --- | --- | --- |
| Is `CALL literal` checked against a program prototype? | Yes, by its name: `call "p1" using x10 returning results` beside `p1 as 'p1' is prototype` "works fine"; with one argument more "Number of input parameters is greater than in prototype" and "Parameter results is not consistent with that defined in prototype" | community.rocketsoftware.com, article 27962 (2026-03-27; Visual COBOL, sources and messages shown) |
| Which name has the prototype? | "literal-1, if specified, is the name of the program prototype that is externalized" | HRLHLHPDFX02 (ED 2.1 en), format 4 |
| What of the prototype counts? | the Linkage Section and the PROCEDURE DIVISION header; ENTRY statements only in a call prototype | HRLHLHPDF101 (ED 2.1 en) |
| What is compared, and how | as for a call prototype; an argument of another category or usage "is not consistent … category/usage mismatch" | HRLHLHDPF602 (ED 2.1 en); article 27962 |
| A call prototype of the name is there too | that one "will be used … to determine the validity and nature of CALL literal statements" | HRLHLHPDFX02 (ED 2.1 en), format 3 |
| DELIMITED, ANY, REPEATED | format 2 of the header, "only … in a program in which the EXTERNAL clause is specified" | HRLHLHDPF602 (ED 2.1 en) |
| Does the CALL take from it what it does not say, as from a call prototype? | no source tells it: the article has no such CALL | the point UCA037 |
| A name in an item | is not checked | HRLHLHPDF804 (ED 2.1 en) |

The article sets `ISO2002` in its sources. No page makes the directive a condition of a prototype, so it is none here.

## Parts

All is decided in `crates/cobaltite-semantics/src/prototypes.rs`, before anything is lowered. Run, compiled programs and Java get `Program::refused` and `Program::prototyped` from it, and `check` and `lint` tell `refused`; none of them has a rule of its own.

| Reader of `prototyped` | What changes |
| --- | --- |
| `ir/src/calls.rs`, `call` (three uses), `semantics/src/calls.rs`, `find` (two uses): the arguments and data flow of `check`, `lint` and the graph | nothing: a CALL which takes nothing from a program prototype has no entry in `prototyped`, and is lowered as without one |
| `prototypes.rs`, `returning_is_first` | nothing, for the same reason |

### Who prints what

| What | Where it is put | Run, compiled, Java | `check`, `lint` |
| --- | --- | --- | --- |
| UCA030, UCA032, UCA034, UCA037 refused | `Program::refused`, at the CALL or the argument | the three stop before anything is executed, `compile` and `java` before anything is written | an error of `check`, status 1; `problem` of `lint` |
| the same accepted | the notice of the policy | the warning with the code | the same |
| told and not refused: what is not compared, a mismatch with PROTOTYPE"WARNING" or "INFO", a program prototype beside a call prototype | `Program::issue(Certainty::Remark, remarks::ARGUMENTS, node, text)` in `prototypes::check`, collected as `refused` is, as the loop borrows the model | nothing | CAL002: `remark` of `check`, `warning` of `lint`; no status |
| `P1 has only 1 parameter, but gets 2 arguments` and the like | `Linker::compare`, as before, if P1 is among the files | nothing | CAL002, beside the ones above |

`issue` belongs to the program with the CALL and is printed whether P1 is among the files or not, as `check_data_lengths` does it for CICS (CIC001). `Misused` is no place for it: `of_library` leaves that out where the called program is given.

## Steps

`check(model)`:

1. **The prototypes.** `prototypes(model) -> Vec<Signature>`, in the order of the source: for a call prototype those of `signatures`; for a program prototype `of_program_prototype(model, id) -> Option<Signature>`, the first part of `signature_of_header`: the header alone, with the name of `outside`, the kind `"program prototype"` and no ENTRY. `None` without a PROCEDURE DIVISION, as a call prototype without one gives none: nothing is compared then. `PROCEDURE DIVISION.` without USING has no parameters, so any argument is too many. `signature_of_header` stays for `CALL … AS` and takes its first part from this function. `check_definitions` keeps its own list, which has a program prototype without a PROCEDURE DIVISION too (`signature_of_header`), so UCA031 is as it was.
2. `program_prototypes` and the refusal of UCA037 behind it go away. The early return asks `prototypes` alone.
3. **Which one a CALL has.** `found` are those of the name, as now. If a contained program answers the CALL, the program prototypes are taken out of `found`: `contained(model, id, name) -> Option<ProgramId>`, the search of `nested` in `called_as.rs` (`own.or_else(common)`), which is cut out for both. It compares `called(p)`, which is in capitals, by `eq_ignore_ascii_case`: the name of the CALL has its own letters with CASE, and those of a contained program never count (HRLHLHPDFX02). Call prototypes stay, as they are checked there too.
4. Nothing is left: as now, with COBCH1956 for `PROTOTYPE"REQUIRED"`. So a program prototype is a prototype for `REQUIRED`: the page has "a prototype" (HRCDRHCDIR7K (ED 11.0 ja)).
5. **Phrases of a call prototype.** DELIMITED, ANY and REPEATED are of format 2 of the header, which only a call prototype can have (HRLHLHDPF602 (ED 2.1 en)). `Signature` gets `of_format_2: Option<&'static str>`, the first of them. Where program prototypes alone are found and one has it, the CALL is UCA037, whatever its arguments are. Accepted, the CALL is from here on one of a call prototype: steps 6 to 9 are those of today.
6. **Several.** A call prototype decides: if `found` has one, the program prototypes are set aside, and steps 7 to 9 are those of today, UCA032 among several call prototypes too. Then the CALL is compared with each program prototype which was set aside, and the first finding of it is told: `the CALL of P1 fits its call prototype, which counts (HRLHLHPDFX02), but not its program prototype: it has no RETURNING, but its prototype has N after RETURNING`. This is done only where nothing was found with the call prototype, as the CALL fits it then; a finding which is not compared keeps its own words. Nothing else comes of it. Of program prototypes alone, each is compared; "fits" is: step 8 refuses no finding, and nothing is taken:
   - The CALL fits all and takes nothing: it runs, whether they are alike or not.
   - They are alike, or it fits none: the first one counts.
   - Else UCA032. Accepted, the first one counts.

   What is told of each of them is told where it fits all, else that of the first.
7. `compare(&call, signature)`, as now. What it gives as its third part is no `bool` but `Option<(String, bool)>`: what the CALL would take from the prototype and does not say itself, the first of these in this order, in the words of the table below; `None` is what `false` was.
8. The findings go through the policy as now. For a program prototype these are told and not refused:
   - A finding without a code, and `Point::Literal`: see "What cannot be compared". The text is that of the finding without `not supported: `.
   - `Point::Mismatch` where `severity` is INFO or WARNING: by HRCDRHCDIR7K (ED 11.0 ja) the message is no error then, and as the CALL takes nothing, it is known what it does. For a call prototype it stays UCA030.
9. **What is taken**, if no finding of this CALL was refused:
   - UCA030 was accepted: nothing, as now.
   - A call prototype: `taken.insert`, as now.
   - A program prototype and `None`: nothing, and no entry in `taken`.
   - A program prototype and `Some`: UCA037. Refused: the text below. Accepted: `taken.insert`, so the CALL is the same as with `IS EXTERNAL`.

`PROTOTYPE"SEVERE"` makes UCA030 an error at each level, as now; UCA037 follows its own level.

### What the CALL would take

| The CALL | `what` | How to say it in the CALL |
| --- | --- | --- |
| names no convention, and that of the prototype is another one than it has without it | `the call convention 1024 (CC)`, of `Convention::text` | the mnemonic name; one which is not supported cannot be said, see below |
| has an argument whose passing `argument` changes | `BY VALUE for NUM`, `BY REFERENCE for X10` | the phrase |
| has a numeric literal or LENGTH OF, BY VALUE, whose size differs from that without the prototype: LITVAL-SIZE, else that of an address (`without_prototype`) | `the size of 5` | `SIZE 2` |
| has a binary item BY VALUE of another size or usage (`RELAXED`) | `the size and usage of SM` | describe the item alike |
| has a binary item after RETURNING of another size or usage (`RELAXED`) | `the size and usage of SM after RETURNING` | describe the item alike |

- An argument whose own phrase is another one than that of the parameter takes nothing: it says how it is passed. That is a mismatch, which only `PROTOTYPE"WARNING"` and `"INFO"` let run.
- An item of the same size and usage and another picture takes nothing: all of its bytes are passed (HRCDRHCDIR7K).
- A convention of the prototype which is not supported is another one than that of the CALL: UCA037. Accepted, the CALL is refused as not supported, as beside a call prototype, since it would take it. Its text ends otherwise, as the CALL cannot name it and IS EXTERNAL does not help: `it is not supported: take its mnemonic name out of the Procedure Division header of the prototype, if P1 has the standard convention`.

With `PROTOTYPE"STRICT"` the arguments take nothing, so each of them which would is a mismatch (UCA030), as with a call prototype. That a CALL names no convention is no mismatch there: `convention` asks it of a call prototype alone, whose page it is.

### What cannot be compared

One rule for a program prototype: what is not compared runs, and is told. The CALL takes nothing from the prototype, so it is the same CALL with and without it, and the run itself ends where the program goes behind what it got. If the CALL would take something, it is UCA037.

- The description or the length of an argument is not known here: an intrinsic function, `X (1:N)`.
- A numeric literal, ZERO or LENGTH OF for a numeric parameter which is not a binary integer BY VALUE of its size (`Point::Literal`, UCA035 for a call prototype): no page refuses it.
- The header has what is not followed, as OPTIONAL. The arguments are then not compared at all, as it is not known which of them is for which parameter.

What the CALL itself cannot do, as a figurative constant as an argument, is refused where it is lowered, as today.

For a call prototype nothing changes.

## The texts

`kind` is `call prototype` or `program prototype`, from `Signature::kind`; `mismatch` gets it as a parameter; the texts of `compare`, `argument` and `returning` which have "a call prototype" or "its call prototype" take it. The words for a call prototype do not change.

| Point | Text for a program prototype |
| --- | --- |
| UCA030 | `the CALL of P1 does not fit its program prototype: it has 2 arguments, but its prototype has 1 (COBCH1058, HRLHLHDPF602)` |
| UCA032 | `CALL of P1, which 2 program prototypes in this source describe, by PROGRAM-ID or ENTRY, and not all of them in the same way (HRLHLHDPF602, HRLHLHPDF902)` |
| UCA034 | `G is an argument of CALL of P1 for the parameter V of its program prototype, which is neither numeric, alphanumeric, a pointer nor an index data item, and is described otherwise: …`, the rest as now |
| UCA037 | `CALL of P1, which takes BY VALUE for NUM from its program prototype (IS PROTOTYPE): that a CALL does so, a page tells only of a call prototype (HRLHLHDPF602); say it in the CALL, or describe P1 by PROGRAM-ID. P1 IS EXTERNAL` |

`BY VALUE for NUM` is `what`. Where the CALL cannot say it (an item to describe alike), the text ends with `; describe P1 by PROGRAM-ID. P1 IS EXTERNAL` alone, so `what` comes with a `bool`: `Option<(String, bool)>`. 

For a phrase of format 2 the text is `CALL of P1, whose program prototype (IS PROTOTYPE) has DELIMITED: only the header of a call prototype can have it (HRLHLHDPF602); <remedy>, or describe P1 by PROGRAM-ID. P1 IS EXTERNAL<effect>`:

| Phrase | `<remedy>` | `<effect>` |
| --- | --- | --- |
| DELIMITED | `take it out of the prototype` | `, which puts x"00" behind the copy of the argument` |
| ANY | `name the parameter there as P1 describes it, if the CALL fits that` | `, which lets the argument be of any class` |
| REPEATED | `take it out of the prototype, if the CALL fits that` | `, which lets the CALL repeat the last argument` |

The first remedy is for a CALL which then fits. Else it is UCA030: PIC 9(4) for a parameter PIC X(4) in place of ANY, and two arguments without REPEATED. For these `IS EXTERNAL` is the remedy. An argument of another class for a parameter which is DELIMITED fits neither way (COBCH1059).

`IS EXTERNAL` has no AS: a prototype `P9 AS "P1"` becomes `P1 IS EXTERNAL`.

`crates/cobaltite-rules/unspecified/calls.toml`:

| Field of UCA037 | Value |
| --- | --- |
| name, class, scope | as now: `unspecified.calls.literal-of-a-program-prototype-mf`, `unknown`, `MF` |
| what | `CALL with a literal of a name which a program prototype (IS PROTOTYPE) of the source has, where the prototype says what the CALL does not: the call convention, BY VALUE or BY REFERENCE, or the size of a number, or has a phrase of the header of a call prototype: DELIMITED, ANY or REPEATED` |
| searched | `docs/evidence/README.md#mf-prototypes: a CALL is checked against a program prototype by its name (community.rocketsoftware.com, article 27962, sources and messages shown); that a CALL takes from the prototype what it does not say, a page tells only of a call prototype, and format 2 of the header, with DELIMITED, ANY and REPEATED, is for a call prototype alone (HRLHLHDPF602)` |
| values, unguaranteed | `as-call-prototype`: `the CALL takes it from the program prototype as from a call prototype (HRLHLHDPF602)` |

UCA030, UCA032 and UCA034 say "call prototype" in `what`: it becomes "call prototype or program prototype", for UCA032 "more than one call prototype, or more than one program prototype". UCA035 is for a call prototype alone and stays. `searched` of UCA034 gets the words of the article, by which the category is checked. `Unspecified.java`, the inventory and the three languages of `unspecified-behaviour.md` follow.

## Decisions

- **The program is in the same source:** checked too, as with `IS EXTERNAL`. The compiler of the article finds the prototype by the name. This stops programs which run today, see below.
- **UCA037 stays for what is taken**, for each thing which `Prototyped` has, not for BY VALUE alone, and for the phrases of format 2.
- **Both kinds for one name:** the call prototype decides (HRLHLHPDFX02, format 3), so what runs by it today runs.
- **What runs today and no page refuses keeps running.** UCA030 rests on HRLHLHDPF602 and the article, UCA034 on "category/usage mismatch" of the article, UCA037 for DELIMITED, ANY and REPEATED on format 2 of the header.
- **Ruled out:** a program prototype as a call prototype without more (`signatures` for both). It would take BY VALUE without a source.

## Which programs stop, and which run

Whatever does not fit, and whatever would be taken, is refused before anything runs, whether the CALL is reached or not (CALLS-2008). The kinds in the table are examples. The exception is a mismatch (UCA030) with PROTOTYPE"WARNING" or "INFO", which runs and is told (CALLS-2004); UCA034 and UCA037 are refused with them too.

| Program | Before | After |
| --- | --- | --- |
| The program in another file, the CALL fits | UCA037 | runs |
| The program in another file, the CALL does not fit, UCA037 accepted | ran, or ended at the CALL | UCA030 |
| The program in the same source, the CALL does not fit: too many arguments; too few, where the program does not use the missing one; no RETURNING or a short item; another phrase, as BY CONTENT for a parameter BY VALUE | ran for the first two, ended at the CALL for the others; each ran where the CALL was not reached | UCA030, before anything runs; accepted, it does what it did |
| The program in the same source, a parameter of a class which the rules do not name, as PIC A(4), and an argument described otherwise, as PIC X(4) | ran | UCA034; accepted, it does what it did |
| The program in the same source, a numeric parameter and an argument described otherwise: a group, PIC X(4), PIC 9(9) for PIC S9(9); or a number for PIC X(4), or a pointer for PIC X(10) (CALLS-2009) | ran | UCA030 with COBCH1059; accepted, it does what it did |
| The program in the same source, and the program prototype has DELIMITED, ANY or REPEATED | ran, as without the phrase | UCA037. A CALL which fits the prototype without the phrase does what it did once the phrase is out. For ANY with an argument of another class, and for REPEATED with more or fewer arguments, that is UCA030: with `IS EXTERNAL`, or accepted, it does what it did. DELIMITED puts x"00" behind the copy with `IS EXTERNAL` or accepted |
| The program in the same source, the CALL takes something else, as BY VALUE for an item | ended at the CALL: `NUM is passed BY REFERENCE or BY CONTENT, but P1 has the parameter V BY VALUE`; ran where the CALL was not reached | UCA037, before anything runs |
| The program in the same source, a numeric literal for a number BY REFERENCE; an argument whose length only the run knows; OPTIONAL in the header; PROTOTYPE"WARNING" or "INFO" and a CALL which does not fit | ran | runs, and `check` and `lint` tell it (CAL002) |
| `IS EXTERNAL` and `IS PROTOTYPE` of one name which differ | ran by `IS EXTERNAL` | the same; what does not fit the program prototype is told |
| `CALL "P9"` of `P9 AS "P1"` | UCA037 | a CALL without a prototype |

## Docs of this change

- `docs/using/calls.md`: the row of UCA030 names both kinds; a row for UCA034 and two for UCA037 (what the CALL takes; the three phrases with their remedies, and for ANY and REPEATED that the first one is only for a CALL which then fits, else `IS EXTERNAL`), and the words of UCA032 for program prototypes; a section "A CALL beside a program prototype" with the table above, the example of the article with its CALL and with one argument more, `UCA030 = "unguaranteed"`, and what CAL002 tells. A test runs the examples.
- `docs/dialects/compatibility/execution.md`: "What is checked" holds for both kinds; the paragraph on program prototypes says that a CALL with a literal is checked against them, and in place of "from level 12 on" that `--strict` refuses the form below level 12; the same in `README.md` there.
- `docs/unspecified-behaviour.md`: UCA037 and the words "it is not checked".
- `docs/evidence/README.md`, "Micro Focus: call prototypes and program prototypes": the sentence that a program prototype "is used only by `CALL ... AS`" and the line of UCA037 say what article 27962 shows.
- Article 27962 goes to `reference/micro-focus/community`, under the last part of its address (help-using-program-prototypes-27962) as the others there, with its row in the README of `reference` and its line in SHA256SUMS.
- The head of `prototypes.rs` (the lines on program prototypes and UCA037).

## Known limits

- A contained program is compared with a call prototype of its name though the CALL reaches the contained one: as before (CALLS-1991 has the program prototype).
