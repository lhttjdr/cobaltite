# Micro Focus: CALL with a literal beside a program prototype

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1980 to CALLS-1999; `STR-043` of [cases/program-structure.tsv](cases/program-structure.tsv). `CALL … AS` and `CALL X` of a name of the REPOSITORY paragraph are not changed: `prototypes/called_as.rs`.

## Purpose and limits

`CALL "P1"` is checked against `PROGRAM-ID. P1 IS PROTOTYPE.` of the same source as it is against `PROGRAM-ID. P1 IS EXTERNAL.` One which fits runs, one which does not is the point UCA030. Only for Micro Focus, at each level: the grammar reads `IS PROTOTYPE` below level 12 too, and only `--strict` tells it there.

## What the sources say

| Question | Answer | Source |
| --- | --- | --- |
| Is `CALL literal` checked against a program prototype? | Yes, by its name: `call "p1" using x10 returning results` beside `p1 as 'p1' is prototype` "works fine"; with one argument more "Number of input parameters is greater than in prototype" and "Parameter results is not consistent with that defined in prototype" | community.rocketsoftware.com, article 27962 (2026-03-27; Visual COBOL, sources and messages shown) |
| Which name has the prototype? | "literal-1, if specified, is the name of the program prototype that is externalized" | HRLHLHPDFX02 (ED 2.1 en), format 4 |
| What of the prototype counts? | the Linkage Section and the PROCEDURE DIVISION header; ENTRY statements only in a call prototype | HRLHLHPDF101 (ED 2.1 en) |
| What is compared, and how | as for a call prototype | HRLHLHDPF602 (ED 2.1 en) |
| Does the CALL take from it what it does not say, as from a call prototype? | no source tells it: the article has no such CALL | the point UCA037 |
| A name in an item | is not checked | HRLHLHPDF804 (ED 2.1 en) |

The article sets `ISO2002` in its sources. No page makes the directive a condition of a prototype, so it is none here.

## Parts

All is in `crates/cobaltite-semantics/src/prototypes.rs`, before anything is lowered. Run, compiled programs and Java get `Program::refused` and `Program::prototyped` from it, and `check` and `lint` tell `refused`; none of them has a rule of its own.

| Reader of `prototyped` | What changes |
| --- | --- |
| `ir/src/calls.rs`, `call` (three uses), `semantics/src/calls.rs`, `find` (two uses): the arguments and data flow of `check`, `lint` and the graph | nothing: a CALL which takes nothing from a program prototype has no entry in `prototyped`, and is lowered as without one |
| `prototypes.rs`, `returning_is_first` | nothing, for the same reason |

## Steps

`check(model)`:

1. **The prototypes.** `prototypes(model) -> Vec<Signature>`, in the order of the source: for a call prototype those of `signatures`; for a program prototype `of_program_prototype(model, id) -> Option<Signature>`, the first part of `signature_of_header`: the header alone, with the name of `outside`, the kind `"program prototype"` and no ENTRY. `None` without a PROCEDURE DIVISION, as a call prototype without one gives none: nothing is compared then. `PROCEDURE DIVISION.` without USING has no parameters, so any argument is too many. `signature_of_header` stays for `CALL … AS` and takes its first part from this function. `check_definitions` uses `prototypes` too, but keeps its own way for a program prototype without a PROCEDURE DIVISION (`signature_of_header`), so UCA031 is as it was.
2. `program_prototypes` and the refusal of UCA037 behind it go away. The early return asks `prototypes` alone.
3. **Which one a CALL has.** `found` are those of the name, as now. If a contained program answers the CALL, the program prototypes are taken out of `found`: `contained(model, id, name) -> bool`, the search of `nested` in `called_as.rs` (`own.or_else(common)`), which is cut out for both. Call prototypes stay, as they are checked there too.
4. Nothing is left: as now, with COBCH1956 for `PROTOTYPE"REQUIRED"`. So a program prototype is a prototype for `REQUIRED`: the page has "a prototype" (HRCDRHCDIR7K (ED 11.0 ja)).
5. **Several.** `signature` is the first call prototype of `found`, else the first program prototype. If not all of them are alike it is UCA032, as now; with that accepted, `signature` counts.
6. `compare(&call, signature)`, as now. What it gives as its third part is no `bool` but `Option<(String, bool)>`: what the CALL would take from the prototype and does not say itself, the first of these in this order, in the words of the table below; `None` is what `false` was.
7. The findings go through the policy as now. For a program prototype a finding which only says that something cannot be compared here is left out, see "What cannot be compared".
8. **What is taken**, if no finding of this CALL was refused:
   - UCA030 was accepted: nothing, as now.
   - A call prototype: `taken.insert`, as now.
   - A program prototype and `None`: nothing, and no entry in `taken`.
   - A program prototype and `Some`: UCA037. Refused: the text below. Accepted: `taken.insert`, so the CALL is the same as with `IS EXTERNAL`.

`PROTOTYPE"SEVERE"` makes UCA030 an error at each level, as now; UCA037 follows its own level.

### What the CALL would take

| The CALL | `what` | How to say it in the CALL |
| --- | --- | --- |
| names no convention, and that of the prototype is another one than it has without it | `the call convention 1024 (CC)`, of `Convention::text` | the mnemonic name |
| has an argument whose passing `argument` changes | `BY VALUE for NUM`, `BY REFERENCE for X10` | the phrase |
| has a parameter DELIMITED | `DELIMITED for X10` | not possible |
| has a numeric literal or LENGTH OF, BY VALUE, whose size differs from that without the prototype: LITVAL-SIZE, else that of an address (`without_prototype`) | `the size of 5` | `SIZE 2` |
| has a binary item BY VALUE of another size or usage (`RELAXED`) | `the size and usage of SM` | describe the item alike |
| has a binary item after RETURNING of another size or usage (`RELAXED`) | `the size and usage of SM after RETURNING` | describe the item alike |

With `PROTOTYPE"STRICT"` the arguments take nothing, so each of them which would is a mismatch (UCA030), as with a call prototype. That a CALL names no convention is no mismatch there: `convention` asks it of a call prototype alone, whose page it is.

### What cannot be compared

For a program prototype these two findings of `argument` are left out: what the argument is described as is not known here (an intrinsic function, a figurative constant), and its length is only known in the run (`X (1:N)`). `Finding` gets `is_untold: bool`, true for these two. By each reading such a CALL is the same if it runs at all, as it takes nothing: so it runs, and the run itself ends where the program goes behind what it got. If the CALL would take something, `what` is there and it is UCA037. Everything else which is not supported (an OPTIONAL in the header, a mnemonic name which is none, a parameter which is not described, a COPY which was not read) stays refused.

For a call prototype nothing changes.

## The texts

`kind` is `call prototype` or `program prototype`, from `Signature::kind`; `mismatch` gets it as a parameter, and the five texts of `compare`, `argument` and `returning` which have "a call prototype" or "its call prototype" take it. The words for a call prototype do not change.

| Point | Text for a program prototype |
| --- | --- |
| UCA030 | `the CALL of P1 does not fit its program prototype: it has 2 arguments, but its prototype has 1 (COBCH1058, HRLHLHDPF602)` |
| UCA032, one of them a program prototype | `CALL of P1, which 2 prototypes in this source describe, by PROGRAM-ID or ENTRY, and not all of them in the same way (HRLHLHDPF602, HRLHLHPDF902)` |
| UCA037 | `CALL of P1, which takes BY VALUE for NUM from its program prototype (IS PROTOTYPE): that a CALL does so, a page tells only of a call prototype (HRLHLHDPF602); say it in the CALL, or describe P1 by PROGRAM-ID. P1 IS EXTERNAL` |

`BY VALUE for NUM` is `what`. Where the CALL cannot say it (DELIMITED, and an item to describe alike), the text ends with `; describe P1 by PROGRAM-ID. P1 IS EXTERNAL` alone, so `what` comes with a `bool`: `Option<(String, bool)>`. `IS EXTERNAL` has no AS: a prototype `P9 AS "P1"` becomes `P1 IS EXTERNAL`.

`crates/cobaltite-rules/unspecified/calls.toml`:

| Field of UCA037 | Value |
| --- | --- |
| name, class, scope | as now: `unspecified.calls.literal-of-a-program-prototype-mf`, `unknown`, `MF` |
| what | `CALL with a literal of a name which a program prototype (IS PROTOTYPE) of the source has, where the prototype says what the CALL does not: the call convention, BY VALUE or BY REFERENCE, DELIMITED, or the size of a number` |
| searched | `docs/evidence/README.md#mf-prototypes: a CALL is checked against a program prototype by its name (community.rocketsoftware.com, article 27962, sources and messages shown); that a CALL takes from the prototype what it does not say, a page tells only of a call prototype (HRLHLHDPF602)` |
| values, unguaranteed | `as-call-prototype`: `the CALL takes it from the program prototype as from a call prototype (HRLHLHDPF602)` |

UCA030 and UCA035 say "call prototype" in `what`: it becomes "call prototype or program prototype". `Unspecified.java`, the inventory and the three languages of `unspecified-behaviour.md` follow.

## Decisions

- **The program is in the same source:** checked too, as with `IS EXTERNAL`. The compiler of the article finds the prototype by the name. This stops programs which run today, see below.
- **UCA037 stays for what is taken**, for each of the five things which `Prototyped` has, not for BY VALUE alone.
- **Both kinds for one name:** a call prototype comes first, as HRLHLHPDF804 names it. If they differ it is UCA032, as for two call prototypes: no page tells which one counts.
- **Ruled out:** a program prototype as a call prototype without more (`signatures` for both). It would take BY VALUE without a source.

## Which programs stop, and which run

| Program | Before | After |
| --- | --- | --- |
| The program in another file, the CALL fits | UCA037 | runs |
| The program in another file, the CALL does not fit, UCA037 accepted | ran, or ended at the CALL | UCA030 |
| The program in the same source, the CALL does not fit: too many arguments; too few, where the program does not use the missing one; no RETURNING or a short item | ran for the first two, ended at the CALL for the others | UCA030, before anything runs; accepted, it does what it did |
| The program in the same source, the CALL takes something, as BY VALUE for an item | ended at the CALL: `NUM is passed BY REFERENCE or BY CONTENT, but P1 has the parameter V BY VALUE` | UCA037, before anything runs |
| The program in the same source, a numeric literal for a numeric parameter BY REFERENCE | ran | UCA035; accepted, it does what it did |
| `IS EXTERNAL` and `IS PROTOTYPE` of one name which differ | ran by `IS EXTERNAL` | UCA032; accepted, it does what it did |
| `CALL "P9"` of `P9 AS "P1"` | UCA037 | a CALL without a prototype |

## Docs of this change

- `docs/using/calls.md`: the row of UCA030 names both kinds; a row for UCA037 and for UCA032 with "prototypes"; a section "A CALL beside a program prototype" with the table above, the example of the article with its CALL and with one argument more, and `UCA030 = "unguaranteed"`. A test runs the examples.
- `docs/dialects/compatibility/execution.md`: "What is checked" holds for both kinds; the paragraph on program prototypes says that a CALL with a literal is checked against them, and in place of "from level 12 on" that `--strict` tells the form below level 12; the same in `README.md` there.
- `docs/unspecified-behaviour.md`: UCA037 and the words "it is not checked".
- `docs/evidence/README.md`, "Micro Focus: call prototypes and program prototypes": the sentence that a program prototype "is used only by `CALL ... AS`" and the line of UCA037 say what article 27962 shows.
- Article 27962 goes to `reference/micro-focus/community`, under the last part of its address (help-using-program-prototypes-27962) as the others there, with its row in `reference/README.md` and its line in `reference/SHA256SUMS`.
- The head of `prototypes.rs` (the lines on program prototypes and UCA037).

## Known limits

- A contained program is compared with a call prototype of its name though the CALL reaches the contained one: as before (CALLS-1991 has the program prototype).
