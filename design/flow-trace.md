# The data flow graph against a run

## Purpose and limits

Cases: [cases/flow-trace.tsv](cases/flow-trace.tsv).

`cobaltite graph` tells which statements read and write which items, and which writes reach which reads ([docs/ai/graph-export](../docs/ai/graph-export/README.md)). A run knows the truth for the way it took. The tests record it and look for each such edge in the graph, so that an edge which is missing without a word fails a test.

- An edge which the run shows and the graph lacks is a defect of the graph, unless `unknown` of the graph tells it.
- An edge which the graph has and the run does not show is only counted: another run may take that way.
- Contents are not followed through files, databases and terminals: the writer of a record area is the READ, that of a host variable the EXEC SQL.
- Only `cobaltite run` records. Compiled programs and Java have no recorder.
- What no run comes to is compared with the lowered program: [reads.md](reads.md).

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-interp/src/memory.rs` | `Memory`, the storage of a run, and its recorder; `run_recording` gives a `Flow` |
| `apps/cobaltite-cli/src/flow_trace.rs` | With `COBALTITE_FLOW_TRACE=<file>`, `cobaltite run` writes the graph of each source and the record of the run. For tests, not in the user's documentation |
| `apps/cobaltite-cli/tests/flow/mod.rs` | Compares the two |
| `apps/cobaltite-cli/tests/flow/known.tsv` | The defects which are known, by cause |
| `apps/cobaltite-cli/tests/flow/unlisted.tsv` | What a run may read without a check of [checks-of-operations.md](checks-of-operations.md), with the reason |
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

- **Told** is `analysed: false`, `sql-text`, `mq-arguments` and `subscript` of the statement, `layout` and `storage-rules` of the item, and for `REACHES` an `alter` in the program. For what lies at the addresses of an SQLDA, which the run names `SQLVAR(n)`, it is `address` of the statement too, and only for these names. For a pair `no-path` of a LINKAGE item it is `abend-program` at a HANDLE ABEND RESET of the program of both statements. `any` is not told: it has no flow, and the graph does not say so there.
- **A statement is found by its program and its place**: two sources of one name in different folders have the same `file`.
- **Known defects** are lines of `known.tsv`: the edge, what the graph has instead, the verbs, the kind of item, and the programs where it may be (`*` for all). A finding which no line covers fails. A line fails when the program it names no longer shows it, so the list gets shorter with each correction. A line with `reads` at its end is for the lowered program only.
- **A special register** has an item in the graph only where the source names it ([docs/ai/graph-export](../docs/ai/graph-export/README.md)). One which no word of the outermost program names is counted as `register which no program names`, and one which a CALL uses only in another outermost program as `register of the program called`. The words are those of the text, not of the analysis: a register which the analysis lost is a finding.
- **What the graph has instead** of a `REACHES`: `no-path`, its control flow has no way from the writer to the reader; `ended`, each way goes through a statement which it has as writing the item; `later-call`; `-`, the way is open.
- **No cost for a run**: without the recorder each access asks once whether there is one.
- **A run which is too long** is cut after 20 million records, and the test then fails instead of comparing a part.

## What is right although the edge is missing

The run and the graph name some things in another way. Each rule below says where the graph has them instead, and looks there: if it is not there either, it is a finding. None of them is a line of `known.tsv`, as such a line would cover a new defect too. They are asked after "told", in this order, and `Counts` has how often each was needed (`right`, printed with the totals). A rule which nothing needed fails a whole run of its test: `length` in `reads.rs`, all others in `flow_trace.rs`; `nist.rs` only prints them.

| Rule | What the run shows | It is right if | Page or reason |
| --- | --- | --- | --- |
| `index-name` | An index-name, by its name | It is compared like an item: the `DataItem` with `usage` `index-name` of the same program and name covers it, for `USES`, `REACHES` and for what ends a write | HRLHLHPDF40F |
| `later-call` | `REACHES` which is `later`, of an item of LINKAGE in the area of a parameter | always. The pair of the two CALLs in the caller is in the record too, and is compared | the graph has it there |
| `inside` | `USES` at a CALL or INVOKE of an item of its program, or of one around it, which it does not pass (`global:`, `below:`) | a statement of another program, which used bytes of it itself in the same direction, has that `USES` | GLOBAL: HRLHLHPDF40A |
| `inside`, pairs | `REACHES` to or from such a CALL | there is an edge from the writer, or one of those statements for it, to the reader, or one of those for it. No edge is a finding, unless one of them is told | the same |
| `external` | `below:` of an item which has `external` in `unknown` | always | the graph tells it at the item |
| `xctl` | A write of an item of WORKING-STORAGE by EXEC CICS XCTL which has `read` | always: the program gets a copy. Not LINK, and not an item of LINKAGE | SC34-7401-00, p. 308 |
| `address` | `ADDRESS OF X`, also `below:` | the statement tells `address`, or it has a `USES` of X, or its text has `::` or AT and it has a `USES` of a pointer; for `below:` also if this is so for a statement of another program which used the same address | the graph has no item for an address |
| `length` | A read in the lowered program (not in a run) | the statement has `length` for it, and LENGTH in its text | HRLHLHPDF70O |
| `report` | `USES` at an entry of the REPORT SECTION, where the graph has no statement | a GENERATE, TERMINATE or INITIATE of the program of the entry, or of one contained in it, has that `USES` | HRLHLHRWRI10, HRLHLHRWRI11 |
| `control` | A write there of an item in CONTROL of a report of the program | always: the run puts the prior value there for a footing, and takes it back | HRLHLHRWRI11 |
| `fields` | `REACHES` between two statements for a CD, where the run has the whole area | the fields which the writer sets and those which the reader reads have no byte in common. Two different items below the same entry of a table have none, whatever their extents. With a common field it is a finding | the table of fields in [dataflow.md](dataflow.md#special-registers-and-cd-areas-dfl-640-to-657-667-to-673-681-to-693-701-to-704-778-to-784-786-788) |

- `inside` never applies to a register, an address or a number of occurrences.
- The record has for each program `controls`, the ids of the items in CONTROL, from `report_groups::controls`. The rule reads no source text. GENERATE takes the controls from the same function.
- Each rule has a control which shows that it can fail: the same record without the edge or the word (FLT-022 to 033).

## Known limits

What the recorder has no item for, printed as `skipped`:

| Reason | What |
| --- | --- |
| `no place` | The registers which EXIT, GOBACK and STOP read and write; results of INVOKE and the copy of an object; the EIB which EXEC CICS writes; the interface block of EXEC DLI; the pointer of a based item, read by each statement which uses the item; pointers of ALLOCATE; some results of CALL |
| `no item` | What the interpreter has for itself: counters of PERFORM TIMES and SEARCH, defaults of section parameters, the state of a report, the length of a record, copies of arguments BY CONTENT, lines of a screen, literals |
| `no use for what reaches a read` | What was written under another name than the one it is read by, across programs (EXTERNAL, LINKAGE), or by a statement which has it under `no place`: no `USES` of the writer was looked for, so its `REACHES` is not either |
| `register which no program names`, `register of the program called` | RETURN-CODE and the like, for which the graph has no item there |
| `of the caller` | The item after RETURNING of an INVOKE, written while the method ends |

Some lines of `known.tsv` cover more than their cause, so that a new defect of the same kind would not be seen:

- `depending-on` for MOVE in `registers-rm`: each lost read of a MOVE there.
- `debugging`: in the programs which it names, any item of WORKING-STORAGE which is read where the graph has no way from the write, in and out of the debugging procedures.

The causes of `known.tsv`: not yet right in the graph, or where "Nothing" is said a difference of the run:

| Cause | What the graph lacks |
| --- | --- |
| `cics-below` | What a program below a CALL uses without getting it: the EIB, which is one for the task, and the RETURN-CODE of the first program at EXEC CICS RETURN |
| `returning` | The item after RETURNING of the PROCEDURE DIVISION as given back by GOBACK and at the end of the program |
| `initialize` | That INITIALIZE of a table with FASTINIT gives all occurrences the FILLER of the first (HRLHLHPDF90B) |
| `reports` | Nothing: the lowered program has the SOURCE of a DETAIL at a GENERATE of the report, which presents none (HRLHLHRWRI10) |
| `search-all` | Nothing: the lowered SEARCH ALL reads the index, whose setting is ignored (HRLHLHPDFC01) |
| `depending-on`, `after-a-table` | The number of occurrences as read for where the items behind a table are, for the length of XML-TEXT and the like, and by COUNT OF (RM/COBOL); that EXEC SQL and READ read it, which it has as written only; that what is behind the table moves |
| `sort-status` | That SORT leaves the FILE STATUS of its USING and GIVING files as it is in `run`. Which of the two is right is not settled |
| `debugging` | What USE FOR DEBUGGING reads, DEBUG-ITEM as written where a procedure starts, and the way into its procedures (docs/ai/graph-export tells it) |
| `screens`, `accept-old-contents` | The items of a screen, the old contents which ACCEPT shows |
| `signs-in-the-source` | That MOVE makes a wrong sign of its source valid (GnuCOBOL) |
