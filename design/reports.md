# Reports: totals and GENERATE

Cases: [cases/reports.tsv](cases/reports.tsv). For users: [GENERATE with the name of a report](../docs/using/report-totals.md). What of the report writer runs: [execution](../docs/dialects/compatibility/execution.md).

## Purpose and limits

What `GENERATE` does for the items with `SUM` and for `USE BEFORE REPORTING`, with the name of a DETAIL and with that of a report. The table has no rows yet for pages, lines, `NEXT GROUP`, `RESET` and `GROUP INDICATE`; `crates/cobaltite-interp/tests/reports.rs` has the tests of these.

## Parts

| Part | What it does | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/reports.rs` | makes a report of the operations of other statements: a routine for each group, for the control break and for a new page | run, compiled programs, Java, `check --for run` |
| `containers_in_report` in `crates/cobaltite-semantics/src/resolve.rs`, with `OtherName::in_report` | what can qualify the name of a report group and of a sum counter | every way, check, lint, graph |
| `crates/cobaltite-java/src/reports.rs` | what Java writes for a statement which has such operations | Java |

There is no code for reports in the interpreter or in the native back end, so a rule is corrected once for all three.

## Data and states

For each item with `SUM`: its counter, and what is added to it, each with the groups which `UPON` names, as often as it names them, and for IBM with the DETAILs which have it as `SOURCE` (`Addend`). For each report: whether the group is suppressed, which `SUPPRESS` sets and which is 0 before each `USE BEFORE REPORTING`.

## Steps

`Lowerer::generate`:

1. The name is that of a DETAIL, which the report-name can qualify, or of a report. A report with more than one DETAIL is refused for Micro Focus and COBOL 85.
2. The control break, with its headings and footings.
3. The items with `SUM`, each once without `UPON`, else once for each time that `UPON` names the DETAIL. For IBM the name of a report counts as each of its DETAILs in turn, and an item without `UPON` which is the `SOURCE` of DETAILs is added only for these (`sums_by_sources`, the rule `reports = "ibm"`).
4. With the name of a DETAIL: its `USE BEFORE REPORTING`, and its lines if it is not suppressed. With the name of a report: only the `USE BEFORE REPORTING` of its DETAIL.

## Decisions

- With the name of a report, its only DETAIL counts for steps 3 and 4, and only its lines are left out (HRLHLHRWRI11, general rule 11; X3.23-1985, XIII-58 and 59). So `UPON` adds, and its procedure is performed.
- The items are added before the procedure is performed, in the order of rule 11, so what it changes counts from the next `GENERATE` on.
- For Micro Focus and COBOL 85 more than one DETAIL is an error of the program and not a choice of ours: the syntax rules of the page want at most one (HRLHLHRWRI11; HRLHLHRWRI17; X3.23-1985, XIII-56 and 66). Adding for one or for all of them would be a guess.
- IBM goes by the manual of its Report Writer, SC26-4301-03, as supplied, with the option OSVS ([search](../docs/evidence/README.md#ibm-generate-report)): an item which is the `SOURCE` of DETAILs is added for these, any other by each `GENERATE` (p. 183), and `GENERATE` of a report adds as if each DETAIL were generated in turn (p. 214). GC26-3857-3 adds nothing without a DETAIL (p. 277); the later manual does (p. 183). Names are compared as text, as p. 183 wants the same subscripts and qualifiers. In the rest IBM goes by COBOL 85.
- Java finds what `GENERATE` adds by the place of the operation: it is that of an entry with SUM in the REPORT SECTION, with the COPY statements which brought it in (`key` of `crates/cobaltite-java/src/lib.rs`, as the IR has it). No statement of the PROCEDURE DIVISION has such a place, so what follows `GENERATE` is not taken, whichever files and lines the entry, the statement and the next one have (REPORT-068, REPORT-070 to 079). A statement without its operations is an internal error of the translation, not nothing.
- `UPON D D` adds twice, as the page says it of an item named more than once (HRLHLHRWRI10; X3.23-1985, XIII-54). cobc 3.2 takes only one name after `UPON`.
- cobc 3.2 takes several DETAILs with the name of a report and adds for all, so the dialects of GnuCOBOL do the same.
- The report-name qualifies a report group (GENERATE: HRLHLHRWRI17; UPON: HRLHLHRWRI10; USE BEFORE REPORTING: identifier-1 of HRLHLHRWRI1C, HRLHLHCLANU045F001; X3.23-1985, XIII-52 and 66) and a sum counter. A sum counter is also qualified by the named entries around it (HRLHLHRWRI0Q; X3.23-1985, XIII-22). All this is in one place, so the statements and clauses only take the name to which the resolver came.
- By `reports`: IBM has only the report-name (SC26-4301-03, p. 312, RW-128-S), cobc 3.2 only the groups (measured). The rule and not the dialect decides, so `--rules` changes both together with the printing.
- The name of an item without `SUM` below level 01 only qualifies ("Data-name-1 can be referenced only if the entry defines a sum counter", HRLHLHRWRI0Q). So `V OF D1` never means a printed item, and an item V in a group D1 of WORKING-STORAGE is found (REPORT-048).
- What a clause or statement can name of a report, for each dialect. "Own" is the report in which the clause is, "both" a name which two reports have, without a report-name. A number is a row of the table, `REPORT-nnn`; "refused, not yet" is something which the manual or cobc 3.2 has. Pages: Micro Focus by their id, COBOL 85 is X3.23-1985, IBM is SC26-4301-03, and GnuCOBOL is measured with cobc 3.2.

| Clause or statement | `MF` | `ISO:1985` | `IBM` | `GC` |
| --- | --- | --- | --- | --- |
| `SOURCE`, a sum counter | own (102), also with both (103); of another report refused (104 to 106), instead (174): HRLHLHRWRI0Z | own, also with both (130); of another report refused (107): XIII-51 | any (108): p. 158; both ambiguous (119), as no page tells which | refused, not yet: any, own (132) and of another report (133), as cobc has what was printed last |
| `SUM`, a sum counter | own (052), also with both (112); of another report refused (053): HRLHLHRWRI10 | own, also with both (129); of another report refused (148): XIII-52 | own, also with both: p. 168; of another report with its name refused, not yet (125), instead (127): p. 175; without its name refused (150): p. 168 | own (061); both ambiguous (116); of another report refused, not yet (134), as cobc adds what it had when printed last; instead (172) |
| `SUM`, a printed item without `SUM` | refused (147): HRLHLHRWRI10 | refused (167): XIII-52 | refused, not yet (146), instead (171): p. 167 | refused, not yet: own (168), of another report (169) |
| `UPON`, a DETAIL | own (034), also with both (109); of another report refused (035): HRLHLHRWRI10 | own, also with both (131); of another report refused (149): XIII-52 | own, also with both (110): p. 168; of another report with its name refused, not yet (126), instead (128): p. 282; without its name refused (151), and a group which is no DETAIL (170): p. 168 | own (011); both ambiguous (111); of another report refused, not yet (135), as cobc leaves `UPON` out; instead (173) |
| `RESET` and `TYPE CH`, `TYPE CF` | a control, no name of a report (142): HRLHLHRWRI10, HRLHLHRWRI11 | the same (143): XIII-52 | the same (144): p. 168 | the same (145): cobc ends itself with an error |
| `CONTROL` | no name of a report (113), instead (175): HRLHLHRWRI0N | the same (141): XIII-15 | an unedited data item: p. 56; so a sum counter runs (120), in Java refused, not yet, instead (176) | refused, not yet (136): cobc takes a sum counter |
| `GENERATE`, a DETAIL | of any report (029); both ambiguous (032): HRLHLHRWRI17 | the same (043, 140): XIII-66 | the same (038, 139): pp. 213 and 312 | without a report-name only (039); both ambiguous (137) |
| `USE BEFORE REPORTING`, a group | of any report (036, 054); both ambiguous (152): HRLHLHRWRI1C | the same (043, 153): XIII-78 | the same (038, 154): p. 312 | without a report-name only (045); both ambiguous (138) |
| `INITIATE`, `TERMINATE` | a report-name, which has no qualifier: HRLHLHRWRI18, HRLHLHRWRI1B | the same: XIII-69, XIII-75 | the same: p. 219 | the same (012) |
| `MOVE`, conditions and every other statement, a subscript anywhere; a sum counter | of any report (037, 114); both ambiguous (155): HRLHLHRWRI10, HRLHLHCLANU045F001 | the same (043, 156): XIII-52, IV-20 | the same (038, 157): pp. 51 and 181 | refused, not yet (067); both ambiguous (158) |
| `PAGE-COUNTER`, `LINE-COUNTER` | in a clause own, with the report-name of any report (159); in a statement with the report-name, where there are two (163): HRLHLHRWRI0K, HRLHLHRWRI0L | the same (160, 164): IV-20 | the same (161, 165): pp. 113 and 127 | the same (162); in a statement without it refused, not yet (166) |

- With `QUALIFY(EXTEND)` of IBM a group and a sum counter need no qualifier, whatever items of groups have the name: the compiler does not see the REPORT SECTION (REPORT-117, 118).
- `S OF FT` which can be an item and a sum counter is ambiguous (HRLHLHCLANU045F001: the complete set of qualifiers of a name must not be a partial set of another). cobc 3.2 says the same.
- The graph takes the file and the items of a statement from the group to which its name was resolved, never from the bare name. A name which can be two groups has `file` in `unknown`. It does not depend on COPY, dialect or the kind of refusal: check, lint and graph read the same outcome of the resolver, so the rows of one form stand for the others.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| `GENERATE` with the name of a report which has more than one DETAIL, for Micro Focus and COBOL 85 | `generate` in `crates/cobaltite-ir/src/reports.rs`, before anything runs | none |
| the same for IBM, if one of the DETAILs has a `USE BEFORE REPORTING`: SC26-4301-03 tells it only for a DETAIL which is generated (pp. 216, 231), and COBOL 85 has only one DETAIL | the same | none |
| more than one name after `UPON`, for GnuCOBOL | `describe_sum` there | none |
| a name with a qualifier which it does not have, or without one which it needs | the resolver: `... is not defined`, `... is ambiguous` | none |
| `UPON` with a DETAIL of another report, `GENERATE` with a group which is no DETAIL, `USE BEFORE REPORTING` with a sum counter | `describe_sum`, `generate`, `describe_reporting` there, with the qualified name | none |
| `SOURCE` of a sum counter of another report, `CONTROL` of any, for Micro Focus and COBOL 85 | `field` and `describe_report` there | none |
| IBM: `SUM` and `UPON` of another report, not yet | `describe_sum` there | none |
| Java, IBM: a sum counter as a control, not yet | `path` in `crates/cobaltite-java/src/places.rs` | none |
| Micro Focus with `HOST-NUMMOVE`: `SOURCE` of a number of `USAGE DISPLAY` whose characters are no number ([moves which another statement makes](move-arithmetic.md#moves-which-another-statement-makes)) | `print_line` there, when the line is printed; the lines before it are in the file | none |
| GnuCOBOL: a sum counter in a statement or `SOURCE`, also with the name of its group | `sum_counter` there | none |

## Known limits

- `GENERATE R1::D1` and `UPON R1::D1` do not parse, as the pages of these names show no `::`. In `USE BEFORE REPORTING` and for a sum counter, which are identifiers, `::` is taken (HRLHLHCLANU045F001).
- Java, for IBM: a sum counter as a control is refused (REPORT-120): `CONTROL` compares it as text, and its field is a number.
- IBM: `SUM` and `UPON` cannot name another report (SC26-4301-03, pp. 175 and 282), nor `SUM` a printed item without `SUM` (p. 167; with the name of another report it is told as not defined): the first would add at the time of the other report, the second when the item is printed. REPORT-127 and 128 are the programs to write instead.
- GnuCOBOL: what cobc takes of other reports is refused, as the table above tells.
- A contained program cannot use a report of the program around it: `GLOBAL` is not yet supported.
- IBM: the clause `ALLOW [NO] SOURCE SUM CORR` and a `SOURCE` in a group without `LINE`, as in the dummy DETAIL of SC26-4301-03 (p. 183), are refused.
- The same syntax rule wants a `CONTROL` clause and a body group for `GENERATE` with the name of a report. That is not checked: such a program runs.
- GnuCOBOL: cobc 3.2 does not go by `UPON` with `GENERATE` of a DETAIL and adds for each. Ours goes by it (`totals_of_some_details` in `crates/cobaltite-interp/tests/reports.rs`).
- GnuCOBOL: `USE BEFORE REPORTING` for a DETAIL is refused.
