# The data flow graph against a run

## Purpose and limits

Cases: [cases/flow-trace.tsv](cases/flow-trace.tsv).

`cobaltite graph` tells which statements read and write which items, and which writes reach which reads ([docs/ai/graph-export](../docs/ai/graph-export/README.md)). A run knows the truth for the way it took. The tests record it and look for each such edge in the graph, so that an edge which is missing without a word fails a test.

- An edge which the run shows and the graph lacks is a defect of the graph, unless `unknown` of the graph tells it.
- An edge which the graph has and the run does not show is only counted: another run may take that way.
- Contents are not followed through files, databases and terminals: the writer of a record area is the READ, that of a host variable the EXEC SQL.
- Only `cobaltite run` records. Compiled programs and Java have no recorder.

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-interp/src/memory.rs` | `Memory`, the storage of a run, and its recorder; `run_recording` gives a `Flow` |
| `apps/cobaltite-cli/src/flow_trace.rs` | With `COBALTITE_FLOW_TRACE=<file>`, `cobaltite run` writes the graph of each source and the record of the run. For tests, not in the user's documentation |
| `apps/cobaltite-cli/tests/flow/mod.rs` | Compares the two |
| `apps/cobaltite-cli/tests/flow/known.tsv` | The defects which are known, by cause |
| `apps/cobaltite-cli/tests/flow/programs` | The smallest program for a cause, where `tests/compile` has none |
| `apps/cobaltite-cli/tests/flow_trace.rs`, `nist.rs` | The programs which are compared: `tests/compile`, the small ones, and the COBOL 85 suite |

## Data and states

- **Access**: `memory[range]` is a read and a mutable one a write, whatever the statement does (files, SQL, CICS, SORT, screens). One for which the statement found no place has no item: the recorder keeps the statement and the direction only. `peek` is for what the interpreter looks at for itself; `part` and `wrote` are for statements which fill only some of the bytes (STRING, INITIALIZE); `renewed` is for first values (start, CANCEL); `put_back` gives a section which performs itself its locals back, with their writers.
- **Item**: the last place which the statement found and which contains the bytes, with the range in the storage of its program.
- **Statement**: the innermost statement around the position of the operation, with its COPY statements. The graph has the same position.
- **Last writer**: for each byte the activation of the program, the statement, its execution, and the statement which called the program. First values have none.

## Steps

1. Before each operation the recorder gets the statement and how many programs wait for this one.
2. A write sets the writer of its bytes. It is also a write of the CALL in each program above, for bytes which that program can name: its arguments, and its own items which are GLOBAL.
3. A read is split by the last writers. Writer and reader are compared in the innermost activation which both have: in the caller the CALL stands for all that is below it. A writer in an earlier activation is a flow from one call to the next.
4. What a statement reads of what it wrote itself is no edge.
5. What a statement reads only for the number of occurrences of a table is marked (`counting`): the statement need not name that item.
6. The test looks for `USES` with the access (`update` is both) to an item which has some of the bytes, and for `REACHES` from the writer to the reader for such an item. Where the `USES` is missing, the `REACHES` is not asked for: that is one defect, not two.

## Decisions

- **Nothing is left out without a word.** A statement of the run which the graph does not have is a finding (`no-statement`). A run without a record, with an empty one or with one which was cut fails, unless `REFUSED` of `flow_trace.rs` has the program or the table of the COBOL 85 suite tells that it does not end; a program of `REFUSED` which has a record fails too. What has no item is counted by reason, verb and direction, and printed with the totals.
- **With coverage** nothing is executed: a run records its flow or its coverage.
- **A file which cannot be written** is a message; the run is as without it, and the comparison misses the record.
- **The COBOL 85 suite** records only where it runs neither compiled programs nor Java: next to Java, `run` is executed as users do it. The record does not count for how much a program may write.

- **Told** is `analysed: false`, `sql-text` and `mq-arguments` of the statement, `layout` and `storage-rules` of the item, and for `REACHES` an `alter` in the program. `any` is not told: it has no flow, and the graph does not say so there.
- **Known defects** are lines of `known.tsv`: the edge, what the graph has instead, the verbs, the kind of item, and the programs where it may be (`*` for all). A finding which no line covers fails. A line fails when the program it names no longer shows it, so the list gets shorter with each correction.
- **What the graph has instead** of a `REACHES`: `no-path`, its control flow has no way from the writer to the reader; `ended`, each way goes through a statement which it has as writing the item; `later-call`; `-`, the way is open.
- **No cost for a run**: without the recorder each access asks once whether there is one.
- **A run which is too long** is cut after 20 million records, and the test then fails instead of comparing a part.

## Known limits

What the recorder has no item for, printed as `skipped`:

| Reason | What |
| --- | --- |
| `no place` | The registers which EXIT, GOBACK and STOP read and write; results of INVOKE and the copy of an object; the EIB which EXEC CICS writes; the interface block of EXEC DLI; the pointer of a based item, read by each statement which uses the item; pointers of ALLOCATE; some results of CALL |
| `no item` | What the interpreter has for itself: counters of PERFORM TIMES and SEARCH, defaults of section parameters, the state of a report, the length of a record, copies of arguments BY CONTENT, lines of a screen, literals |
| `no use for what reaches a read` | What was written under another name than the one it is read by, across programs (EXTERNAL, LINKAGE), or by a statement which has it under `no place`: no `USES` of the writer was looked for, so its `REACHES` is not either |
| `of the caller` | The item after RETURNING of an INVOKE, written while the method ends |

Some lines of `known.tsv` cover more than their cause, so that a new defect of the same kind would not be seen:

- `depending-on` for SEARCH: also a lost read of an item which its WHEN names; for MOVE in `registers-rm`: each lost read of a MOVE there.
- `sql-locators`: the read of any host variable which the graph has as written only.
- `declarative-status`: any FILE STATUS of an I/O statement whose way to a read is ended wrongly.
- `reports`: any item in the programs which it names.
- `debugging`: in the programs which it names, any item of WORKING-STORAGE which is read where the graph has no way from the write, in and out of the debugging procedures.

The causes of `known.tsv`, each not yet right in the graph:

| Cause | What the graph lacks |
| --- | --- |
| `handlers` | That the procedure of XML PARSE is executed again for the next event; that the label of HANDLE CONDITION goes on from the command which failed |
| `index-names` | Index-names |
| `registers` | Special registers, the EIB and the fields of DEBUG-ITEM, also at the end of a program without a statement |
| `later-call` | What one call of a program leaves for the next |
| `file-keys` | Keys, RECORD DEPENDING ON and LINAGE items are `any`: no flow |
| `declarative-status` | The status which the I/O statement gives the declarative |
| `global-across-call` | GLOBAL items used by a called program (`global:` before the kind; an argument which the CALL passes has `below:`, and its loss is a finding) |
| `reports` | The items which the report groups use: GENERATE, INITIATE and TERMINATE have none of them |
| `depending-on`, `after-a-table` | The number of occurrences as read, also by COUNT OF (RM/COBOL); that a move to such a group leaves what is behind its present end; that what is behind the table moves |
| `initialize` | That INITIALIZE leaves FILLER and pointers |
| `sort-status` | That SORT leaves the FILE STATUS of its USING and GIVING files as it is in `run`. Which of the two is right is not settled |
| `communication` | The items of a CD |
| `debugging` | What USE FOR DEBUGGING reads, DEBUG-ITEM as written where a procedure starts, and the way into its procedures (docs/ai/graph-export tells it) |
| `screens`, `accept-old-contents`, `windows` | The items of a screen, the old contents which ACCEPT shows, window handles |
| `exec-sql`, `sql-context`, `sql-locators` | Descriptors, contexts and locators, which are `any`, missing or only written |
| `exec-cics`, `link-commarea`, `exec-dli` | Options which are `any`, and the COMMAREA as written by LINK |
| `address-of`, `allocate` | Addresses of LINKAGE items, pointers of ALLOCATE and FREE |
| `invoke` | Arguments of INVOKE, and the item whose intrinsic method changes it |
| `returning` | The item after GIVING of a CALL as read by the called program (RM/COBOL) |
| `section-parameters` | Parameters and results of sections |
| `signs-in-the-source` | That MOVE makes a wrong sign of its source valid (GnuCOBOL) |
