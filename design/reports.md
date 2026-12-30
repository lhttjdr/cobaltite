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
- What a clause or statement can name, and what an unqualified name means which two reports have. "Own": of the report in which the clause is.

| Where | A group | A sum counter | A control, or another item | Two reports have the name | Page |
| --- | --- | --- | --- | --- | --- |
| `CONTROL` | none | none: refused, IBM as the item of a `MOVE` | any item outside of the REPORT SECTION | n/a | HRLHLHRWRI0N; X3.23-1985, XIII-15 |
| `TYPE CH`, `TYPE CF`, `RESET` | none | none: it is not among the controls | own controls | n/a | HRLHLHRWRI11, HRLHLHRWRI10 |
| `SOURCE` | none | own; of another report refused, IBM takes any | any item | own; IBM ambiguous | HRLHLHRWRI0Z; X3.23-1985, XIII-51; SC26-4301-03, p. 158 |
| `SUM` | none | own | any item | own; cobc 3.2 ambiguous | HRLHLHRWRI10; SC26-4301-03, p. 168 |
| `UPON` | own DETAIL | none | none | own; cobc 3.2 ambiguous | HRLHLHRWRI10; SC26-4301-03, p. 168 |
| `GENERATE` | a DETAIL of any report | none | none | ambiguous | HRLHLHRWRI17 |
| `USE BEFORE REPORTING` | of any report | none | none | ambiguous | HRLHLHRWRI1C |
| `INITIATE`, `TERMINATE`, `FD ... REPORT` | none: the report-name, which has no qualifier | none | none | n/a | HRLHLHRWRI18, HRLHLHRWRI1B |
| `PAGE-COUNTER`, `LINE-COUNTER` | n/a | n/a | the report-name qualifies; without it in a report the own one | ambiguous in a statement | HRLHLHRWRI0K, HRLHLHRWRI0L |
| `MOVE`, conditions and every other statement, and a subscript anywhere | none | of any report | any item | ambiguous | HRLHLHRWRI10; SC26-4301-03, p. 181 |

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
| GnuCOBOL: a sum counter in a statement, also with the name of its group | `sum_counter` there | none |

## Known limits

- `GENERATE R1::D1` and `UPON R1::D1` do not parse, as the pages of these names show no `::`. In `USE BEFORE REPORTING` and for a sum counter, which are identifiers, `::` is taken (HRLHLHCLANU045F001).
- Java, for IBM: a program with a sum counter as a control does not compile (REPORT-120): `CONTROL` has it as text, and its field is a number.
- A contained program cannot use a report of the program around it: `GLOBAL` is not yet supported.
- IBM: the clause `ALLOW [NO] SOURCE SUM CORR` and a `SOURCE` in a group without `LINE`, as in the dummy DETAIL of SC26-4301-03 (p. 183), are refused.
- The same syntax rule wants a `CONTROL` clause and a body group for `GENERATE` with the name of a report. That is not checked: such a program runs.
- GnuCOBOL: cobc 3.2 does not go by `UPON` with `GENERATE` of a DETAIL and adds for each. Ours goes by it (`totals_of_some_details` in `crates/cobaltite-interp/tests/reports.rs`).
- GnuCOBOL: `USE BEFORE REPORTING` for a DETAIL is refused.
