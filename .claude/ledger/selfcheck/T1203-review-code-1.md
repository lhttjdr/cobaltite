# T1203 code, review round 1: RETURN (one sentence in three languages, or one condition; the rest is right by reading)

Read: the staged tree on b3b1a467f, every changed branch, rows, guide in en, zh, ja. Nothing of the new code was executed. With the executable of main (12:41): 48 programs of contained_cases.txt as separate programs, and 14 forms of a header in MF, IBM and RM, in `~/.cobaltite/scratch-moved/T1203/review-code`.

## To correct before the run

1. `claim`, `valid`: `parameter` is told of an item which IS one of the program called. `summary` (graph/src/calls.rs, `parameter_item`) finds a parameter by its name among the items without a parent, so `USING R` with `01 G. 05 R PIC 9(3).` in the LINKAGE SECTION of S itself gives `"using": [null]` (seen on main, MF and IBM). `links` now makes `unknown: parameter` of it. docs/ai/graph-export/README.md:1019 says what that means: "no item of the program called: an item of a program around it, or a name which is not defined"; so do the table of older graphs, zh, ja and design/calls.md. `check` tells nothing of such a program, and it runs where S does not use R (owncond5.cbl, status 0); where S uses R, run refuses it (prj/src/m.cbl). A condition-name (88) or an index as the parameter, own or of the container, comes to the same null.
   - Either say it: "…, or one which is not of level 01 or 77, or no data item"; or tell `parameter` only where the item is none of the program. The first is words only. A line in `a_parameter_which_is_no_item_of_the_program_called` and in CALLS-1549 or a new row either way.

## Binding for the commit, does not hold the run

- B5: the web was searched in English only (docs/evidence/micro-focus.md says so); evidence.md wants Japanese and Chinese too before a refusal for a silent page.
- The graph of one program (`want` in write_base) has the CALL of a contained program and its CALLS, but neither `PASSES` nor `parameter`. units.md tells it, in a sentence about programs of other units. The program called is in the same unit here, so the reason can be given: do it, or say so there.
- CALLS-1537 in Java is `wrong` until T1215 is merged; then `yes`, and the row `ok`.

## The questions of the brief

- Crashes: on main each of these panics at calls.rs:1908 in MF, IBM and RM: item of the container by USING, BY VALUE, OPTIONAL, twice, with RAISING, level 05, ANY LENGTH, RENAMES, GIVING before USING in RM. All go by the one map in `headers`, which now asks `program == id`; `Declared::item` is None for them, and entry, differs, commarea_parameter, parameters and judge take None. Level 88, an index and a constant did not panic and do not.
- The same mistake elsewhere: I searched semantics, graph, ir and lint for `Target { definition, .. }` and `.definition` and read about 25 of the places, those which index items by the number: each takes the items of `t.program`, or asks the kind or name only. No second one found. ENTRY in a contained program is refused before its names. Methods and FUNCTION-ID: `headers` gives none for them, and the lowering refuses by `header_definition`.
- FORMAT 27: every place that says the number (headings, manifest, three languages, the test of old bases) is changed; no "26" left but in the history of the table.
- `unknown_parameters` stands beside `not_found` in each of its places: whole run, base, reused, relinked, upper manifest, unit parts. A reused unit is read again from its lines before the links, so the reason goes away too. CALLS-1550 tests both directions against a whole run.
- check: `uncertain`, status 0; once for each name, as the references are walked and not the headers (B4). A second message only from `--for run`.
- RETURNING of a contained program: the condition is IBM's rule alone; GC is refused before, RM has GIVING as a parameter. Run and compiled: one more parameter, whose number is asked in the program that owns it, so CALLS-1528 (GLOBAL R set below) is right. Java: nest.rs moves the item, `give_returning` shares or copies as for a separate program. By reading only: look first at CALLS-1526, 1527 and 1528 in Java.
- Expected values: 48 programs as separate ones on main, 47 equal; the other is CALLS-1541, where the row expects the stop of a contained program.
- Guide: affected, old, new, remedy, the same in three languages, run by the test in four dialects.
- B1 to B4: done. Rows and cases agree.

After 1 the patch is free for the run; I need to see only that place.

Not of this task: RM `PROCEDURE DIVISION GIVING R USING Q`: `headers` takes the first `using`, which is GIVING, for the parameters, so check and the graph compare the first argument of the CALL with R, and Q with nothing (by reading).
