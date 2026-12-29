# Tables, OCCURS DEPENDING ON, SEARCH, SORT and MERGE

## Purpose and limits

Subscripts and indexes, tables of variable length, SET of indexes, SEARCH and SEARCH ALL, and SORT and MERGE of files and tables with their procedures and collating sequences, for Micro Focus. What the statements read and write in the data flow is in [dataflow.md](dataflow.md).

Cases: [cases/tables-sort.tsv](cases/tables-sort.tsv). The programs are in `apps/cobaltite-cli/tests/table_cases.txt`: the case `table-012` there is the row TABLE-012. What is a known defect in one of the ways has `wrong` for it, and the test fails when it is right.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/operands.rs` | Subscripts of a place, `initialized`: what INITIALIZE changes | run, compiled, Java |
| `crates/cobaltite-rules/rules/*-run.toml` | `initialize-depending`: how many occurrences INITIALIZE sets; for Micro Focus by release (`since`). `occurs-count`: which counts are allowed | run, compiled, Java |
| `crates/cobaltite-ir/src/lower.rs` | The length of a group with OCCURS DEPENDING ON, and the places of what is behind the table | run, compiled, Java |
| `crates/cobaltite-ir/src/searching.rs` | SEARCH and SEARCH ALL as loops of simpler operations | run, compiled |
| `crates/cobaltite-ir/src/sorting.rs` | The keys and phrases of SORT and MERGE, RELEASE, RETURN | run, compiled, Java |
| `crates/cobaltite-runtime/src/sorting.rs` | The order of records (`order`, `in_order`), the records of a SORT which is under way (`Work`) | run, compiled |
| `crates/cobaltite-interp/src/sorting.rs` | The steps of SORT and MERGE | run |
| `crates/cobaltite-java/src/searching.rs`, `sorting.rs`, `CobolSort.java` | The same in Java | Java |
| `crates/cobaltite-java/src/procedures.rs` | `flow_of`: whether the statements before the first paragraph can go elsewhere, out of any phrase of a statement | Java |

## Data and states

- An index has the occurrence number. SET between tables with elements of other sizes keeps that number.
- The count of OCCURS DEPENDING ON is read when a statement begins. For a group with the count outside it, sender and receiver have the length by the count; with the count inside it, the receiver has the greatest length (HRLHLHPDF40F). A group with an item behind the table always has all occurrences, unless ODOSLIDE is set.
- The records of a SORT are in memory. Records with equal keys stay in the order in which they came.

## Steps

1. SORT of files: the records of USING are read, or the INPUT PROCEDURE gives them with RELEASE. They are put in order. GIVING writes them, or the OUTPUT PROCEDURE takes them with RETURN.
2. SORT-RETURN 16, set in a procedure, ends the SORT at the next RELEASE or RETURN; the statement behind SORT follows.
3. SORT of a table orders the occurrences up to the count, by the KEY phrase or else by that of OCCURS.
4. SEARCH begins at the index. An index above the number of occurrences ends it at once, with AT END. SEARCH ALL does not look at the index.

## Decisions

- **The subscript of a sender is evaluated once, that of a receiver just before each store** (HRLHLHPDFA02), so `MOVE E(I) TO I E(I)` uses two values of `I`.
- **A subscript, reference modifier or number of another kind where the page asks for a table name or an integer item is refused before the run**, as SEARCH, SET.

- **Under NOODOSLIDE, the default, only a group with an item behind the table always counts as having the maximum number of occurrences** (TABLE-047, and 339 with a count below the least one). A group whose last item is the table has the length by the count (TABLE-035, 036, 038 to 041, 050 to 052).
  - HRLHLHPDF40F says of NOODOSLIDE that all groups with the table have the maximum, "and therefore the position of the data items following the table is not changed". The sentence is the exception to the syntax rule on items behind the table, and gives their fixed place as its purpose. The general rules on the length of a sender and a receiver have no such exception.
  - Read for every group, these general rules would hold only with ODOSLIDE. Programs of Micro Focus which run with the default rely on them: the class library of Personal COBOL 1.1, and the example of `UNSTRING` of a command line in the user guide of COBOL for UNIX.
  - The places are in [micro-focus.md](../docs/evidence/micro-focus.md#mf-noodoslide-initialize).
- **INITIALIZE of a group with OCCURS DEPENDING ON sets the maximum number of occurrences, and is refused under ODOSLIDE** (HRLHLHPDF90B from 7.0 on; TABLE-043, 054, 224, 226, 228). The rule `run.initialize-depending` has it from the release 7.0 on. With ODOSLIDE an occurrence of the table is refused too, as its description has DEPENDING.
- **From Net Express 4.0 and Server Express 4.0 SP1 to 6.0 the occurrences up to the count are set, and with ODOSLIDE it is refused as URR059** (TABLE-225, 227, 253). A syntax rule of HRLHLHPDF90B forbids DEPENDING at or below the item; a general rule of the same page has the number of occurrences, and is followed. With ODOSLIDE the changes of 7.0 say that the results were unexpected, without telling them.
- **Before these releases it is refused** (TABLE-252): lrpdf9 forbids DEPENDING and tells no number.
- **IBM has no INITIALIZE of a group with such a table, and X3.23-1985 none of an item with DEPENDING.** For IBM an occurrence of the table is allowed. The pages are in [the search](../docs/evidence/README.md#ibm-initialize-depending); the tests are `initialize_of_a_variable_group_as_the_guide_tells_hrlhlhpdf90b_lrpdf9` and the interpreter's.
- **What a table has above a lowered count is not promised** (HRLHLHPDF40F). Cobaltite leaves it as it was. The rows which show it set the bytes after the count was lowered, or show only the occurrences up to it.
- **A count outside the two numbers of OCCURS stops the run where the length of the group or the whole table is needed**, and the message has the two numbers (TABLE-045, 266 to 328). HRLHLHPDF40F only says which counts are allowed, the same in every edition, so nothing depends on the release.
  - The rule `run.occurs-count` has the least count. Micro Focus also takes 0 for `1 TO`, as the example of JSON PARSE sets it; IBM, X3.23-1985 and RM/COBOL take the first number of OCCURS; GnuCOBOL is measured and does not look at it.
  - A count from 0 to below the least one is the point URR060 for Micro Focus, IBM and X3.23-1985, whose pages do not say that the run ends: refused by default, and used as it is with `unguaranteed` (TABLE-312 to 324). For RM/COBOL, which names the error 102, it is none (`in-range-or-ends`, TABLE-328). A count below 0 or above the second number ends the run at every level (TABLE-325, 326), as does `ALL` with no occurrence (TABLE-327).
  - The point is decided where the count is checked, while the program runs: `below_first_count` in `cobaltite-runtime/src/number.rs`, and in Java `Cobol.within` with the constant `POINT_OF_COUNT_BELOW_FIRST` of the program. `Cut.is_point` and `Table.is_point` say whether it is one.
  - What needs only the storage and not the length has no check: CALL BY REFERENCE, for IBM only with nothing behind the group, and ADDRESS OF (`passed_whole` and `without_counts` in `cobaltite-ir/src/operands.rs`; TABLE-329 to 337, 350 to 352). Storage which another program gives can be shorter than all occurrences, so there the group counts with none (TABLE-335).
  - A receiver with its count inside it has the greatest length, whatever the count was: `received` serves MOVE, the INTO phrases, and the record of WRITE, REWRITE and RELEASE with FROM, which is a MOVE to the record (TABLE-340 to 349, 353 to 355, 359 to 361). GnuCOBOL with the standards ibm and mvs or with ODOSLIDE uses the number of before there too (TABLE-356 to 358, 362).
  - BOUND, BOUNDOPT, SSRANGE and ODOSLIDE change nothing (TABLE-297 to 301): their pages tell only of subscripts, reference modification and what is behind the table.
  - `Operation::CheckOccurrences` has the check where the length does not: INITIALIZE of all occurrences, SEARCH and SEARCH ALL. SEARCH has none where the least count is not looked at, as cobc then finds what is in the table.
  - One occurrence is not checked against the count (TABLE-291, and 338 for IBM, whose p. 206 wants the count within the range there too: a known limit in the guide), and a receiver with its count inside it has the greatest length (TABLE-292).
  - JSON and XML statements check the length of their group in the same way. A table in it which is not at the end they check only against the greatest number (`cobaltite-description/src/markup.rs`).

## Refusals

- Before the run: INITIALIZE of an item with OCCURS DEPENDING ON where the version or dialect forbids it (`run.initialize-depending`) and under ODOSLIDE, a subscript at the table of SEARCH, a key in floating point, a comparison of COMP-1 or COMP-2 (UAR001), the directive BS2000, arrays of managed COBOL (`OCCURS ANY`, more than one length; TABLE-217 to 221).
- While it runs: a subscript outside the table, an open file after USING, a record of MERGE which is out of order, a count outside the limits of OCCURS.

## Known limits

INITIALIZE with VALUE, DEFAULT or WITH FILLER (TABLE-263 to 265), of a group with a table with DEPENDING in another one (TABLE-260), and of a group with an item behind such a table (TABLE-261) is refused: not yet.

INITIALIZE of an item behind a table of variable length is refused under ODOSLIDE for every version, although no page of 7.0 and later forbids it: not yet.

Rows with the state `defect` are known wrong results, valid code which is refused, or code which a page forbids and which is executed.
