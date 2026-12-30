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
| `apps/cobaltite-cli/tests/flow/controls` | Programs for one test each, whose record is compared as it is and with an edge taken out. They are not among all programs, so no list has a line for them |
| `apps/cobaltite-cli/tests/flow/cd_fields.tsv` | What a statement for a CD does with its fields, and their bytes |
| `apps/cobaltite-cli/tests/flow_trace.rs`, `nist.rs` | The programs which are compared: `tests/compile`, the small ones, and the COBOL 85 suite |

## Data and states

- **Access**: `memory[range]` is a read and a mutable one a write, whatever the statement does (files, SQL, CICS, SORT, screens). One for which the statement found no place has no item: the recorder keeps the statement and the direction only. `peek` is for what the interpreter looks at for itself; `part` and `wrote` are for statements which fill only some of the bytes (STRING, INITIALIZE); `renewed` is for first values (start, CANCEL); `put_back` gives a section which performs itself its locals back, with their writers.
- **Item**: the last place which the statement found and which contains the bytes, with the range in the storage of its program. For what is done below a CALL a place which it passes comes first (`Memory::passes`): the CALL can name the same bytes by a subscript too (FLT-069).
- **Statement**: the innermost statement around the position of the operation, with its COPY statements. The graph has the same position.
- **Last writer**: for each byte the activation of the program, the statement, its execution, and the statement which called the program. First values have none.

## Steps

1. Before each operation the recorder gets the statement and how many programs wait for this one.
2. A write sets the writer of its bytes. It is also a write of the CALL in each program above, for bytes which that program can name: its arguments, and its own items which a program below names by GLOBAL. That can be one in between, which passes the item to another that has only its parameter (FLT-067).
3. A read is split by the last writers. Writer and reader are compared in the innermost activation which both have: in the caller the CALL stands for all that is below it. A writer in an earlier activation is a flow from one call to the next.
4. What a statement reads of what it wrote itself is no edge. A GENERATE or TERMINATE prints at several entries, and comes back between them: it has a number of its own (`Level::report_run`), from its start until its program executes another statement outside of a USE BEFORE REPORTING section. A pair of the same activation with the same number on both sides is left out; its `USES` stay. The same GENERATE executed again has another number.
5. What a statement reads only for the number of occurrences of a table is marked (`counting`): the statement need not name that item.
6. The test looks for `USES` with the access (`update` is both) to an item which has some of the bytes, and for `REACHES` from the writer to the reader for such an item. Where the `USES` is missing, the `REACHES` is not asked for: that is one defect, not two.

## Decisions

- **Nothing is left out without a word.** A statement of the run which the graph does not have is a finding (`no-statement`). A run without a record, with an empty one or with one which was cut fails, unless `REFUSED` of `flow_trace.rs` has the program or the table of the COBOL 85 suite tells that it does not end; a program of `REFUSED` which has a record fails too. A program of `NOTHING_TO_COMPARE` uses only what the recorder has no item for: its record has to be there and to be `Empty`, and it fails when it is missing or can be compared. What has no item is counted by reason, verb and direction, and printed with the totals.
- **One program is on another list on each system**: `names-iso-2022-jp-separator-mf`. UNIX refuses the name of its file (UFI015), so it counts as one of `REFUSED` there. No statement of it uses a data item, only `OPEN`, `CLOSE`, `DISPLAY` of literals and `STOP RUN`, so its record on Windows, where that point is not asked, is `Empty`, and it counts as one of `NOTHING_TO_COMPARE` there. FLT-022 proves only that there is a record: one of a run which ended at the `OPEN` would be `Empty` too. That the file is written is FILES-1025. Ruled out: to take it out of the comparison, which would not see a run that leaves no record.
- **With coverage** nothing is executed: a run records its flow or its coverage.
- **A file which cannot be written** is a message; the run is as without it, and the comparison misses the record.
- **The COBOL 85 suite** records only where it runs neither compiled programs nor Java: next to Java, `run` is executed as users do it. The record does not count for how much a program may write.

- **Told** is `analysed: false`, `sql-text`, `mq-arguments` and `subscript` of the statement, `layout` and `storage-rules` of the item, and for `REACHES` an `alter` in the program. For what lies at the addresses of an SQLDA, which the run names `SQLVAR(n)`, it is `address` of the statement too, and only for these names. For a pair `no-path` of a LINKAGE item it is `abend-program` at a HANDLE ABEND RESET of the program of both statements, if the graph has a way from the writer to this RESET or from it to the writer: else the exit is not entered again after that write. For the procedures of USE GLOBAL and USE BEFORE REPORTING see [below](#what-use-global-and-use-reporting-tell). `any` is not told: it has no flow, and the graph does not say so there.
- **A statement is found by its program and its place**: two sources of one name in different folders have the same `file`.
- **Known defects** are lines of `known.tsv`: the edge, what the graph has instead, the verbs, the kind of item, and the programs where it may be (`*` for all). A finding which no line covers fails. A line fails when the program it names no longer shows it, so the list gets shorter with each correction. A line with `reads` at its end is for the lowered program only.
- **A special register** has an item in the graph only where the source names it ([docs/ai/graph-export](../docs/ai/graph-export/README.md)). One which no word of the outermost program names is counted as `register which no program names`, and one which a CALL uses only in another outermost program as `register of the program called`. The words are those of the text, not of the analysis: a register which the analysis lost is a finding.
- **What the graph has instead** of a `REACHES`: `no-path`, its control flow has no way from the writer to the reader; `ended`, each way goes through a statement which it has as writing the item; `later-call`; `-`, the way is open.
- **No cost for a run**: without the recorder each access asks once whether there is one.
- **A run which is too long** is cut after 20 million records, and the test then fails instead of comparing a part.

### What `use-global` and `use-reporting` tell

The graph has no way into these procedures and none out of them, and says so at the statement which performs one: no `REACHES` goes through it. Each word tells only pairs through the procedure.

- **`use-global`** tells a pair if on one side a statement S has the word and the statement directly below S is of a program around that of S: the procedure is in the outer program and performed for a file statement of the contained one.
  - S is looked for in the statement of the side itself and in its path: an `OPEN` of the contained program is the writer itself of what the procedure sets (FLT-046), and is on the path of the writer for the `CALL` of that program (FLT-045).
  - For a `later` pair S can also be the statement which entered the activation of the writer or of the reader, with the first statement of that side as the one below: what the procedure leaves for its next execution (FLT-047). For a pair inside one execution of the procedure the caller is never asked: these edges the graph has.
- **`use-reporting`** has another condition, as the procedure runs in the program of the GENERATE and nothing is below: a side stands in a USE BEFORE REPORTING section, and a GENERATE or TERMINATE which names the report of that section or a group of it has the word. It is a statement of the program of the report (FLT-054), as `run` takes no GLOBAL report, and the report after OF or IN counts (FLT-055). It tells only `no-path` (FLT-050).
- **Not with an open way.** `use-global` tells only `no-path` and `ended`, asked for a `later` pair too, between the two statements which are compared. Where the graph has a way and only the edge is missing, something else is wrong: a finding (FLT-048, 049).

## What is right although the edge is missing

The run and the graph name some things in another way. Each rule below excuses only what its fact proves: it says where the graph has the use instead, and looks there. If it is not there either, it is a finding. For three of them nothing is there to look up: `external`, `xctl` and `control`, each with its reason. None of the rules is a line of `known.tsv`, as such a line would cover a new defect too. They are asked after "told", in this order, and `Counts` has how often each was needed (`right`, printed with the totals). A rule which nothing needed fails a whole run of `flow_trace.rs`; `nist.rs` only prints them. The lowered program ([reads.md](reads.md)) needs only `index-name`: the facts of the others come from a run.

**The facts**, which the record has for the rules:

- `by` of a use: the statement itself; for one in an entry of the REPORT SECTION, where no statement stands, the last GENERATE, INITIATE or TERMINATE which this program came to. `Level` in `memory.rs` keeps that one. A line is printed at its LINE clause, which is in the entry. The command gives the recorder the places in these entries and of the statements in USE BEFORE REPORTING sections (`ReportPlaces`), as the lowered program does not tell them.
- `path` of a use at a CALL or INVOKE: for each program below it which has not come back, from the uppermost to the innermost, its statement (as in `by`) and the item as that statement names the bytes (`Recorder::named` of its level), if it does. Empty for what a statement does itself.
- `named_by` of a use, from its `path`: a statement below the CALL counts if it names the item itself and is either the last of the path or passes the item (`passes`: the same program and area, a byte of it). Of these the innermost.
  - Another one names the item only to find something, as G in `CALL "DEEP" GIVING E(G)`: it has no `USES` for what DEEP does with G, and the graph is right (FLT-058, 067, 068).
  - A program which gets the item as a parameter and names it only so is passed over: in `CALL "S" USING I`, where S changes its parameter, this CALL counts.
  - An index-name and the record area of a file have no item; there it is the same name of the same program. A special register is never named by a statement in this sense.
  - If none counts, there is no `named_by`, and `inside` does not hold.
- `by_writer`, `by_reader`, `writer_path` and `reader_path` of a pair, in the same way. The path of the writer has only its statements, from `Node::above` of its innermost `Node`, which keeps its `by`; what each of them names is a write of this statement in `uses` of the record, of the same item.
- `area` of an item: the area of its place. A based record which is a parameter of the program has the area of that parameter: the call gives it its address, so a later call of the program can read what a previous one wrote there, and the rule `later-call` applies.
- `entered_writer` and `entered_reader` of a `later` pair: the statement which entered the activation of each.
- `passes`: for each CALL, INVOKE, LINK and XCTL the bytes which it passes by reference, and its item of RETURNING or GIVING, from `cobaltite_ir::undefined::called` of the lowered program. A copy for BY CONTENT or BY VALUE is no item. A use is **passed** if one of these of the same statement has a byte of it.
- `reports` of each program: for each RD the ids of the items in CONTROL (`report_groups`, the same function from which GENERATE takes them), the place of its first group entry, and the places of the entries of its groups of TYPE CONTROL FOOTING and REPORT FOOTING; its name and those of its groups, and the places of the statements in its USE BEFORE REPORTING sections.

| Rule | What the run shows | It is right if | Page or reason |
| --- | --- | --- | --- |
| `index-name` | An index-name, by its name | It is compared like an item: the `DataItem` with `usage` `index-name` of the same program and name covers it, for `USES`, `REACHES` and for what ends a write | HRLHLHPDF40F |
| `inside` | `USES` at a CALL or INVOKE (`global:`, `below:`), not passed, which has a `named_by` for the same item of the same program | the statement `named_by` has that `USES`. It can be a CALL which passes the item on | GLOBAL: HRLHLHPDF40A |
| `external` | `USES` with `below:`, not passed, of an item with `external` in `unknown`, which a statement of another program below names in an EXTERNAL area | always. By its GLOBAL name it is an item of the same program, for which `inside` asks (FLT-059). Nothing is looked up at the CALL, as the graph tells `external` at the item and not there; what `named_by` does is compared by itself, with its own item, also if it is a CALL which passes that on | the called program describes the storage itself |
| `report` | `USES` at an entry of the REPORT SECTION | the statement `by` has that `USES` | HRLHLHRWRI10, HRLHLHRWRI11 |
| `control` | At the first group entry of a report: a write of an item in its CONTROL; and with `by` a TERMINATE a read of one there or at an entry of a footing | always. Nothing is looked up: the run puts the prior value there for a footing and takes it back, and at the end the footings get what the last GENERATE has saved. That GENERATE is compared with its own read | HRLHLHRWRI11 |
| `xctl` | A write of an item of WORKING-STORAGE by EXEC CICS XCTL which has `read` of it | always. Nothing is looked up: the program gets a copy, and this one does not go on. Not LINK, and not an item of LINKAGE | SC34-7401-00, p. 308 |
| `inside`, pairs | `REACHES` with a side which has its `USES` only by `inside` or `report` | there is an edge from the writer to the reader, where only a side excused by `inside` is replaced by its `named_by`, and one excused by `report` by its `by`. A side with its own `USES` stands for itself: after `CALL "S" USING G`, G GLOBAL, the edge goes from this CALL to the DISPLAY of G in the program which the next CALL calls | as for the two rules |
| `later-call` | `REACHES` which is `later`, of an item of LINKAGE in the area of a parameter | the record has a pair with the same innermost writer and the same innermost reader (the last of each path, or the statement itself) whose statements are of the program which called. That pair is compared by itself. An item in the area of a parameter is always of LINKAGE | the graph has it from CALL to CALL |
| `fields` | A statement for a CD reads and writes the whole area | see below | The Communication Module, as DFL-667 to 672 |

**`fields`.** `tests/flow/cd_fields.tsv` has the table of [dataflow.md](dataflow.md#special-registers-and-cd-areas-dfl-640-to-657-667-to-673-681-to-693-701-to-704-778-to-784-786-788) by hand, not from `areas.rs`: the kind of the CD, the verb, `TERMINAL` or not, the fields which it reads and those which it sets. A second one in the same file has the bytes of each field: INPUT, 87 bytes: four queues of 12, date 6, time 8, source 12, length 4, end key 1, status key 2, count 6. I-O, 33 bytes: date 6, time 8, terminal 12, length 4, end key 1, status key 2. OUTPUT, 10 bytes and 13 for each destination: count 4, length 4, status key 2, then for each an error key 1 and the destination 12. The size of the area tells the kind. Which item is the area of a CD the record says (`cds` of each program, from `communication_area`), not the size or the section: a record behind a CD has the same bytes, and `SEND O FROM BREC` uses it as any item (FLT-065, 066).

- `USES`: in place of the area each field of the table is asked for by its bytes, the error key and the name of each destination too. A field without a name in the CD is left out, unless a record after the CD describes the area again. One lost field is a finding.
- `REACHES` from one statement for a CD to another: right if the fields which the first sets and those which the second reads, by the table, have none in common. With one in common it is a finding.
- Where the bytes of a pair have no field which the statement of a CD uses, as the source for ENABLE without TERMINAL, that statement uses none of them, and no edge is asked for.

**Also not excused:**

- A use which is passed is never `inside` or `external`: the CALL has to have it.
- No rule is for an address, a number of occurrences or an argument of FUNCTION LENGTH. The graph has no item for an address, and what a statement names beside it, as `USING X ADDRESS OF X`, proves nothing for it. The lowered program does not say which read is that of the argument: `MOVE X(1:FUNCTION LENGTH(X)) TO Y` has both. These stay lines of `known.tsv`.
- `report` is not asked for the lowered program, which has no `by`: these programs stay in the line `reports`.
- Each rule has a row in which the real loss is still a finding: the same record without one edge (FLT-023 to 069). Each condition of a rule has a program in which the rule without it gives another result (FLT-057 to 069).

## Known limits

What the recorder has no item for, printed as `skipped`:

| Reason | What |
| --- | --- |
| `no place` | The registers which EXIT, GOBACK and STOP read and write; results of INVOKE and the copy of an object; the EIB which EXEC CICS writes; the interface block of EXEC DLI; the pointer of a based item, read by each statement which uses the item; pointers of ALLOCATE; some results of CALL |
| `no item` | What the interpreter has for itself: counters of PERFORM TIMES and SEARCH, defaults of section parameters, the state of a report, the length of a record, copies of arguments BY CONTENT, lines of a screen, literals |
| `no use for what reaches a read` | What was written under another name than the one it is read by, across programs (EXTERNAL, LINKAGE), or by a statement which has it under `no place`: no `USES` of the writer was looked for, so its `REACHES` is not either |
| `register which no program names`, `register of the program called` | RETURN-CODE and the like, for which the graph has no item there |
| `of the caller` | The item after RETURNING of an INVOKE, written while the method ends |

What a rule or a word lets pass:

- `abend-program`: each pair `no-path` of a LINKAGE item in that program whose writer has a way to or from the RESET, also where the abend itself does not come.
- `control`: a control which TERMINATE reads for a PAGE HEADING whose only entry is the first group entry of the report.
- What a USE GLOBAL procedure reads of a value which was set before the CALL or in the contained program gives no pair in the record: the writer is in an activation of the outer program which is still active. That such an edge is lost is not seen.
- `external`: which statement of the called program did it is compared there, but not that the CALL is the way to it. No item of the graph is wrong for it.
- A pair with a writer or reader which is `external` or `control` is not compared, as the statement has no `USES`.

Some lines of `known.tsv` cover more than their cause, so that a new defect of the same kind would not be seen:

- `depending-on` for MOVE in `registers-rm`: each lost read of a MOVE there.
- `accept-hidden`: each ACCEPT of an item of WORKING-STORAGE in `screens-accept-mf`, also one without SECURE, whose read the graph has to have. The other programs with an ACCEPT from the screen have no line.
- `address-of`: each address, in any program. The graph has no item for one, so no edge of it can get lost; that a statement lacks `address` or the `USES` of X is not seen.
- `reports`: any item in the programs which it names, for the lowered program only.
- `debugging`: for index-names only in DB105A; else in the programs which it names, any item of WORKING-STORAGE which is read where the graph has no way from the write, in and out of the debugging procedures.

The causes of `known.tsv`: not yet right in the graph, or where "Nothing" is said a difference of the run:

| Cause | What the graph lacks |
| --- | --- |
| `cics-below` | What a program below a CALL uses without getting it: the EIB, which is one for the task, and the RETURN-CODE of the first program at EXEC CICS RETURN |
| `returning` | The item after RETURNING of the PROCEDURE DIVISION as given back by GOBACK and at the end of the program |
| `initialize` | That INITIALIZE of a table with FASTINIT gives all occurrences the FILLER of the first (HRLHLHPDF90B) |
| `reports` | Nothing: the lowered program has what a group reads at the entry of the group, and the graph at GENERATE and TERMINATE |
| `address-of` | Nothing: an address is no item of the graph |
| `function-length` | Nothing: the argument of FUNCTION LENGTH, and of LENGTH OF where a count tells the length or the place, is lowered as read, and only its length counts (HRLHLHPDF70O) |
| `search-all` | Nothing: the lowered SEARCH ALL reads the index, whose setting is ignored (HRLHLHPDFC01) |
| `depending-on`, `after-a-table` | The number of occurrences as read by COUNT OF (RM/COBOL); for the length of a group which gets a value, has the number in it and has an item behind it (IBM), and by SORT and MERGE; that what is behind the table moves |
| `sort-status` | That SORT leaves the FILE STATUS of its USING and GIVING files as it is in `run`. Which of the two is right is not settled |
| `debugging` | What USE FOR DEBUGGING reads, DEBUG-ITEM as written where a procedure starts, and the way into its procedures (docs/ai/graph-export tells it) |
| `screens` | The items of a screen |
| `accept-old-contents` | The old contents which ACCEPT shows, for GnuCOBOL |
| `accept-hidden` | Nothing: the run takes the item of an ACCEPT with SECURE to keep what is not typed over, and shows spaces (HRLHLHPDF50Q) |
| `signs-in-the-source` | That MOVE makes a wrong sign of its source valid (GnuCOBOL) |
