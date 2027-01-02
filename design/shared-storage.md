# Do two items share storage?

One question, asked by `run`, compiled programs, Java, `check`, `lint` and the graph, and the one place which answers it. Cases: [cases/shared-storage.tsv](cases/shared-storage.tsv). For users: [when two operands of a statement share storage](../docs/using/overlapping-operands.md).

State: slices 1a, 1b, 2a, 2b1 and 4a ([one storage, one answer](#one-storage-one-answer)) of section 12 are in the code, the others are not. Arguments of functions from every section ([mf-user-functions.md](mf-user-functions.md#where-an-argument-lies-and-groups-slice-3a)) stand on it. Section 2 tells what the parts did before them, with the lines of that tree. What is wrong today is `defect` in the table.

## 1. Purpose and limits

- For all dialects. What follows from a shared byte is the matter of whoever asks: URR061 and URR068 ([move-arithmetic](move-arithmetic.md)), what a statement holds, a `Cobol.Area` in Java ([calls](calls.md)), edges of the graph ([dataflow](dataflow.md)).
- Two questions are kept apart:
  - **Do they share a byte?** This page.
  - **Do they start at the same byte?** Asked for the header of a program (UCA067). It has a function of its own beside the first, with the same three answers.
- Not here: comparing the columns of a report line (`reports.rs`), whether two names are one *item* (searching, reports, debugging), and the ranges of real addresses inside the runtime once it runs.

## 2. Who answers today

Lines are those of the commit which this page was written on. "Needs" is what the asker has to know: **certainly** (Always), **possibly** (Always or Maybe), **certainly not** (Never).

### cobaltite-semantics: items, by their descriptions

| Where | Asks for | Needs | Has today |
| --- | --- | --- | --- |
| `uses.rs` 2182 `share_storage`, 2187 `of_storage`, 2193 `share`, 2199 `overlap` | the remarks, lint, graph, calls | possibly, with bytes | by the tree of items: all items under two records of one area count as shared (SHS-029, 030); level 66 always |
| `uses.rs` 2248 `first_there` | the root of a storage | the root | REDEFINES, records of an FD, SAME RECORD AREA. Not SAME AREA (SHS-033, 034) |
| `uses.rs` 1935 `sharing`, 1941 `has_value`, 1950 `arguments_before`, 1974 `overlap` | "never given a value", "used too early" | possibly, by bytes | the tree; `arguments_before` only within one level 01 |
| `overlaps.rs` 60 `shared`, 140 `bytes` | `check.storage.shared` | certainly, whole items | right, but for SAME AREA (SHS-034); INSPECT pairs which the run does not have (SHS-016) |
| `count_items.rs` 60 `base`, 65 `is_in_range` | the item of DEPENDING ON inside its table | certainly, a byte range | REDEFINES only (SHS-024, 025) |
| `calls.rs` 943 `shared` | an argument given twice | possibly | the tree |
| `calls.rs` 972 `end_of_record`, 858 `room` | the bytes behind an argument | the end of the storage | without SAME RECORD AREA (SHS-026) |
| `sqlca.rs` 50, 90; `address_size.rs` 71; `layout.rs` 35 | the SQLCA, sizes with addresses, layouts | certainly | the root and bytes, each with code of its own |
| `build.rs` 381 `record_areas` | makes the first record of a group of files | | SAME RECORD AREA only |

### cobaltite-ir: places of one program

| Where | Asks for | Needs | Has today |
| --- | --- | --- | --- |
| `shared.rs` 288 `bytes`, 334 `meet`, 339 `can_share`, 349 `can_share_bits`, 367 `is_elsewhere` | the pairs of URR061 | possibly | the base of the new module |
| `shared.rs` 372 `is_certain` | Java: no question at run time | certainly | right |
| `shared.rs` 380 `keep_possible` | which pairs are asked at run time | certainly not | drops an own item against a parameter unless it is GLOBAL, EXTERNAL or its address is taken here (SHS-001 to 005) |
| `shared.rs` 407 `check_shared`, `pairs` | which operands are compared, and when | | INSPECT TALLYING within one phrase (SHS-014 to 016); no SET (SHS-019) |
| `held.rs` 19 `overlap`, 26 `can_share`, 31 `moves_with` | hold an operand | possibly | right |
| `held.rs` 176 `shares` | refuse a statement | certainly | takes two parameters for two items, and two other addresses for one (SHS-014, 017) |
| `statements.rs` 3398 `overlaps` | ACCEPT FROM ENVIRONMENT: what stays undefined | certainly not, else by bytes at run time | the whole table for one element (SHS-037) |
| `undefined.rs` 209 `reaches`, 471 and 496 `overlap`, 474, 662, 892 `overlaps` | undefined contents | possibly | extents, right (SHS-052) |
| `hostfd.rs` 61 `overlaps` | a closed file's area | possibly | extents; only the area of the program itself |
| `cics.rs` 1294 `with_redefinitions`, 1544 `overlap` | who reads the address of the EIB | possibly | REDEFINES only (SHS-054) |
| `taking.rs` 69 `is_same_storage`, 238, 262, 271 `redefined_record`, 303, 324 | "same start", for the header | all three | has the three answers already, as an `Option` |
| `files.rs` 880, 914 `within`; `lower.rs` 1007 `global_storage`, 1585 `storage`, 1881 `shares_record`, 2578, 2729; `lib.rs` 1247 `extent`; `externals.rs` 10, 21 | keys, areas, lengths | certainly, or the bytes | bytes of one record; stay, but take the ranges from the module |

### What main has besides, for slices 1 and 2

| Where | Asks for | With slices 1 and 2 |
| --- | --- | --- |
| `ir/shared.rs` `pairs`: INITIALIZE REPLACING, and a MOVE from a copy (`Allows::Copy`, `Fill`, `ByteMode`) | pairs of URR061 | changed by 1b as every pair: `keep_possible` keeps them for what is given away (SHS-100, 101) |
| `ir/held.rs` `can_share`, `can_depend`, `hold_item`, `hold_every`, `hold_value`, `hold_groups`, `Found` | whether to hold | untouched: they take `Maybe` for shared, which only holds more |
| `ir/held.rs` `check_within_sender` | a refusal before the run | untouched: it refuses on `overlap`, one area, and leaves the rest to the pair |
| `ir/when.rs` `found_again`, `group_found_again`, `uses_any` | whether an operand is found twice | untouched: `Set` and `Tally` have no answer there (`Unasked`), and get their pairs from `shared.rs`; 2c says what `Tally` of GnuCOBOL is |
| `ir/activations.rs` `is_reached` | what a function of the user can change | untouched: an item of LINKAGE counts as reached, an own one by the arguments; it holds more, never less |
| `ir/one_storage.rs` `addressed` | records whose address is taken, for `global_storage` and UCA078 | untouched; 1b does not take from it, as it has no arguments of a CALL |
| `ir/undefined.rs` `overlap` of `called` and `refused_calls`, all readers of `global_storage` | undefined bytes | untouched: `given_storage` is a field of its own, and none of them reads it |
| `semantics/given.rs` `runs`, `beside`, `share_byte`, `shares`; `uses.rs` `ways_beside` | words of remarks, the graph, Micro Focus | untouched: 1b leaves `find`, `gives_away` and `ways` as they are |
| `semantics/forbidden.rs` | whether a CONSTANT is changed or its address is taken | untouched: asks about names |
| `java/sent.rs` `can_touch`, `distance_now`, `shares_now`, `within`; `java/calls.rs` `can_move`; `java/undefined.rs` `found_before` | areas and order in Java | `can_touch` follows the arguments of PERFORM, and `shares_now` and `distance_now` get more pairs by 1b, see "Java" in section 4; the others untouched |
| `runtime/shared.rs`, `Cobol.shareBytes`, `Cobol.isUndefined`, `Cobol.withinCopy` | real addresses | untouched |

### cobaltite-java: places of all programs

| Where | Asks for | Needs | Has today |
| --- | --- | --- | --- |
| `sharing.rs` 181 `touch`, 195 `root`, `storage`, `held_by`, `find_held`, `find_pointed`, `by_pointer`, 353 `can_overlap_by_pointer`, 737 `find_shared`, 849 `can_overlap`, 883 `has_aliases` | the only analysis over all programs | possibly | the best answer there is, but a place without an item has no storage and so "never" (SHS-021) |
| `sent.rs` 85 `can_touch`, 163, 317 `within`, 472 `shares_now` | the pairs, what is held | possibly | `sharing.rs` |
| `calls.rs` 468, 1569, 2135 to 2196, 2510 | arguments as `Cobol.Area` | possibly | `sharing.rs`; an argument shorter than the parameter is refused though the area goes on (SHS-027) |
| `statements.rs` 2402 to 2440, 2474 `overlaps` | an item set in a loop | possibly | each subscript counts as shared: safe |
| `strings.rs` 291, 331, 335, 911; `texts.rs` 535 | refuse STRING, a zoned MOVE | certainly | possibly, so valid programs are refused (SHS-043, 045) |
| `assigned.rs` 307 `range`, 315 `touched`, 710; `unknown.rs` 30 `covers`; `undefined.rs` 157; `areas.rs` 99 `first_of`; `repeated.rs`; `pointers.rs` 130, 240; `markup.rs` 158 | what is assigned, known or undefined; shapes of areas | possibly | ranges of one area, each with code of its own |

### cobaltite-graph and cobaltite-lint

| Where | Asks for | Needs | Has today |
| --- | --- | --- | --- |
| `data.rs` 232, 239, 372, 665 `storage_root`, 760, 1020; `pieces.rs` 15 `meet` | OVERLAPS, REACHES | possibly, by bytes | the root and bytes: right, but for SAME AREA (SHS-033) |
| `shared.rs` 82 `aliases`, 107 `twice`, 177 `are_apart`, 661; `calls.rs` 93, 97 | `alias` at a CALL | possibly | right (DFL-489 to 493, 556, 557) |
| `address.rs` 88, 116, 164, 234 `may_share` | what an address reaches | possibly | right, else `unknown` |
| lint `data.rs` 49 (DAT010) | an item which nothing refers to | possibly, by bytes | the tree (SHS-030) |

### At run time

Real addresses, so the answer is exact: `crates/cobaltite-runtime/src/shared.rs` (`is_undefined`), `shares` and `forward_overlap` of the interpreter, `cbl_shares` of compiled programs, `Cobol.Area.overlap` and `Cobol.shareBytes` in Java. These stay.

## 3. The answer

```rust
pub enum Share { Never, Always, Maybe }
```

- **Always**: each time the statement runs the two have a byte in common. The storage of both is known and the same, and the bytes of both are known.
- **Never**: no run can bring them together.
- An item whose place moves, behind a table with OCCURS DEPENDING ON, is never `Always`.
- **Maybe**: everything else, *also what the module does not know*. A place without a known storage is `Maybe`, not `Never`.

**What an asker does with it** is the rule which today's defects break:

| Who asks | Always | Maybe | Never |
| --- | --- | --- | --- |
| A refusal before the run, a certain message of `check` | refuse, tell | **nothing before the run**; the question goes to the run | nothing |
| URR061 at run time | the point at once | asked with real addresses (`Operation::Shares`) | the pair is dropped |
| Holding a value, a copy, a `Cobol.Area`, an order of steps | do it | do it: it costs time, never the result | not needed |
| A remark that something is *not* used or set | not told | not told | told |
| The graph | an edge | an edge if the storage is one and only the bytes are open; `unknown` (`alias`, `address`, `linkage-memory`) if the storage is open | none |

Where a statement cannot be done with shared operands and the answer is `Maybe`, it stops at run time when they do share, and not before.

## 4. The levels

Each level asks the one below first and can only make `Maybe` narrower.

| Level | Place | Knows | Asked by |
| --- | --- | --- | --- |
| 0 | `same_storage.rs`, new in cobaltite-semantics | one program's items: the root of the storage and the bytes in it | check, lint, graph, `count_items`, `room`, the levels above |
| 1 | `shared.rs` of cobaltite-ir | two `Place`s of one program: areas, literal subscripts and parts, ranges for the others, bits | lowering: pairs, `held.rs`, `undefined.rs`, `hostfd.rs`, `cics.rs`, ACCEPT |
| 2 | `storages.rs`, new in cobaltite-ir (`reach.rs` there answers for user functions) | all programs of the run: which items a parameter or an address can be | Java; dropping pairs; refusals before the run which need `Never` |
| 3 | the runtime | real addresses | `Operation::Shares`, `Cobol.shareBytes` |

### Level 0

- `root(item)`: follows REDEFINES, the records of an FD, SAME RECORD AREA, and SAME AREA as `files.same-area` of the dialect says: one storage for Micro Focus, for IBM only for files with keys, none for GnuCOBOL. `build.rs` makes the root, from the same rule as `record_areas` of the lowering.
- `bytes(item)`: start and length from that root, with all occurrences of a table; level 66 has the bytes from its first to its last item.
- `share(a, b)`: other roots are `Never`; one root with ranges apart is `Never`; one root with a common byte is `Always` for items without subscripts, else `Maybe`. Two parameters, a parameter and an own item, and items at addresses are `Maybe`.
- `end(item)`: the end of the longest record of the root. This is `room`.

### Level 1

| Areas of the two | Answer |
| --- | --- |
| The same area | by bytes: both known and meeting `Always`; ranges apart `Never`; else `Maybe` |
| Two descriptions of one EXTERNAL record, in a unit and one around it | the same area ([one answer](#one-storage-one-answer)) |
| Own and own of another container, two different EXTERNAL names, own and EXTERNAL | `Never` |
| LOCAL-STORAGE and a parameter | `Maybe` here. The run tells them apart: the parameter has the storage of the call before (SHS-007) |
| Parameter and parameter | `Maybe` |
| Parameter or address and an own item which is **given away** | `Maybe` |
| The same, and the item is not given away | `Never` |
| A copy (`BY CONTENT`, `BY VALUE`, a held value, a copied parameter) and anything | `Never` (SHS-009) |

**Given away** is a record, with all of its root, which

- is GLOBAL or EXTERNAL, or of a GLOBAL or EXTERNAL file;
- has its address taken: `ADDRESS OF` in any statement, also in a command of CICS;
- is an argument by reference of a CALL, or for Micro Focus of an INVOKE, or stands after RETURNING of one (SHS-001, 068). `OB::M(A)` gives its argument away too, but is not executed yet. An INVOKE of IBM passes `BY VALUE` only (Enterprise COBOL 6.4 Language Reference, "BY VALUE phrase", p. 363);
- is an argument of PERFORM for a parameter `BY REFERENCE` of a section (SHS-066);
- is the COMMAREA of LINK or XCTL. The program started has WORKING-STORAGE of its own, also if it is the same one, so the pair with DFHCOMMAREA is asked and answered no (SHS-067, 132, 136). An address which it gives back in the COMMAREA leads to the item (SHS-133). START and RETURN pass a copy.
- is a parameter of `EXEC SQL WHENEVER … DO CALL` of Pro\*COBOL, for which the precompiler writes a CALL that passes it by reference (Programmer's Guide 10.2, 8-13; SHS-131). It counts where it is written, whether or not a statement of SQL comes to it. `reachable` takes it from the names themselves, as `walk` passes by embedded statements; remarks and the graph do not have it yet.

No other embedded statement gives storage away: `DO PERFORM` and `GOTO` stay in the program, `EXEC SQL CALL` sends values, and `HANDLE` of CICS has labels or a program, but no item for it.

What gets it can keep the address, give it back, or call this program again. `keep_possible` therefore keeps the pair, and the run answers it. A program which gives nothing away has no more questions than today.

- **One function finds it, for two readers.** `crates/cobaltite-semantics/src/given.rs` has `find`, which fills `Program::gives_away` for the remarks and the graph of Micro Focus and stands behind `gives_storage_around_items()`. Slice 1b takes its body out as `collect(model, of: &dyn Fn(&Program) -> bool)`:
  - `find` calls it with that condition, and has the result of today. `gives_away`, `can_leave`, `ways` and the graph do not change for any dialect (SHS-071). Opening the conditions of `find` is ruled out: `ways` and the summary of the graph would have to close them again.
  - New: `pub fn reachable(model: &Model) -> Vec<BTreeSet<ItemId>>`, `collect` for every program. For each program it has the roots, `first_there(p, p.record_of(item))`, of all `Given` whose `owner` it is. So a contained program which gives away a GLOBAL item of its container counts for the container.
  - The lowering asks `reachable` once for a model, and only for a source whose dialect has URR061 (`overlapping_operands()`): GnuCOBOL has no pairs.
- **How items become bytes:** `lower.rs` makes `Program::given_storage: Vec<Range<usize>>`. It has one range for each record of level 01 or 77 with `Area::Own` whose root is in `reachable`, WORKING-STORAGE, LOCAL-STORAGE, the FILE SECTION and the data of a class: from its address there to its longest length. The records of one root begin at the same byte, so together they are the whole storage, also where a shorter record was given away.
- **`global_storage` stays as it is**, as `undefined.rs` asks it other questions. `keep_possible` asks both, for every `Operation::Shares`: so also for INITIALIZE and for a MOVE from a copy.
- **A program which gives nothing away has the pairs of today**, which a unit test of `shared.rs` counts for a program with a CALL BY CONTENT alone, and for one without a CALL (SHS-102).
- **A routine of the library** counts as any program: what it gets is given away, also where `Given::kept_by` says that it stays in the item. A program of another file can have its name, which the lowering of one file does not know, and the comparison at run time costs nothing but time (SHS-070).

- **Bits:** two bit items share storage only by a common bit (HRLHLHPDF40V; NUM-581, 582). `can_share_bits` stays.
- **Parts of a LINKAGE item which can go beyond it** have an open end (`OPEN`), and never the answer `Always` from that end.
- **`starts_together(a, b)`** gives the same three answers for the first byte. `is_same_storage` of `taking.rs` becomes it.
- **A held item** has the place which it is the copy of. The question of URR061 is asked about that place, the question whether to hold about both.

### Level 2

It is built after all programs of the run are lowered, so the lowering itself cannot ask it. What `sharing.rs` of Java does today moves here with its names: the storage of each argument is followed through all CALL and INVOKE until nothing is added, and a pointer can be each storage whose address some program takes.

- `can_be(program, place)`: the storages, each with its bytes, and `anything` where a program which is called is not known.
- `share(program, a, b)`: `Always` only if both have exactly one storage and known bytes. What one CALL out of several gives is `Maybe` (SHS-043).
- A place without an item, as the record of a file with several descriptions, has the storage of its area (SHS-021).

### One storage, one answer

**"Are these two names one storage?" is asked of two things only: the root of an item (level 0) and the area of a place (level 1).** Whoever compares names, clauses or numbers of descriptions by himself is wrong for the next way. So these two ways are in the answers themselves:

| Way | The run | The answer | Without it wrong |
| --- | --- | --- | --- |
| `SAME AREA` | one record area: Micro Focus and RM/COBOL always (`files.same-area = "storage"`; `run` has no rules yet for files of RM/COBOL), IBM for files with keys (`record-area-if-keyed`); two for GnuCOBOL and ISO 1985 (`no-effect`) | `File::first_record` and `File::area` join its files too | an operand beside a function (MUF-658); the graph (SHS-033, 248) and `check` (SHS-034, 249, 250) |
| An `EXTERNAL` record or file which a contained unit describes again | one storage, found by its name | `ExternalId`: two descriptions, one area | `INITIALIZE`, `UNSTRING` and a `MOVE` whose sender has a subscript for Micro Focus, IBM and ISO 1985; no URR061 (SHS-241 to 244, 252). RM/COBOL has `EXTERNAL` too: no program runs (the EXTERNAL record is refused by its fill character, an EXTERNAL file needs the rules `run.files.*`), and `UNSTRING` names one missing rule more (`run.string-subscripts`) |

**In the code:**

1. **`build.rs`, `record_areas`:** the one place which joins files. A clause with RECORD joins all its files; one with SORT or SORT-MERGE none; else `settings.rules.run.same_area` decides: `Storage` all, `RecordAreaIfKeyed` those with ORGANIZATION INDEXED or RELATIVE, `NoEffect` or no value none. `File` gets `area: usize`, the first file of its area, beside `first_record`.
   - `record_areas` of `environment.rs` keeps its refusals (APPLY, a name twice, EXTERNAL, `needs`) and takes the areas from `File::area`. So the run and the analysis cannot differ.
   - `clears` (`uses.rs`, FDCLEAR) asks the clause, not the storage: named with another file in a clause with RECORD: not cleared; in one without: not told, as today; else cleared (DFL-433).
2. **`Area::External` gets an identity.** `ExternalId { own, first }`: `own` is the index of the description in `Program::externals`, `first` that of the first description of the same record there. **Equality and hash are those of `first`**, so every `a.area == b.area` of the lowering, of the passes behind it and of Java is right without being visited. Whoever needs the description (its size, its owner, its address in the machine) takes `own`; the compiler names these places, 17 of them.
   - Made at one place, `last_external` of `lower.rs`, behind each `externals.push`: the first in the list which `is_same_record` takes for it. The list begins with those of the units around. `is_same_record` takes `&Rules`, as the lowerer has no program yet. The index of a table with `EXTINDEX` gets it the same way.
   - Ruled out: to give the second description the number of the first. `owner` finds the program of an item by the number, and would take the item of the wrong one.
3. **`ItemEntry`, `Place::is_same_item` and `Place::is_same_start`,** for "is this the same data description entry" and "is this the same operand named twice". A number of an item counts in its own program, so with one area for two programs `a.item == b.item` can be true for two entries: `COMPUTE E1 = F1 + 1` would pass for an item with itself. `ItemEntry` (area and item number) compares equal only where `Area::is_same_description` takes one description (the same `own` for `External`) and the item number is equal; `is_same_start` asks `ItemEntry` beside the area (one storage) and the address. Every comparison which joins an area with an item number, a name or a number asks one of them: `searching.rs` (`SEARCH … VARYING`), `shared.rs` (`add`, `goes_one_by_one`, `itself`, `is_one_place`), `held.rs` (`is_same`, `sent_now`), `when.rs` (`of_receiver`), `looked_at.rs` (`has`), `pointers.rs` (`numbers_of_records`), and in Java `held.rs`, `statements.rs` (`element_of`), `numbers.rs` (`rule_value`), `sent.rs` (`is_taken`), `texts.rs` (`named`). Comparisons of an area with an address, and with a size, are about storage, and keep the equality of `Area`. `statements.rs::cut_comp_5` asks which record a receiver is in, not which item: `(area, record_of(item))`, and for an `External` area its record part is `None`, so all descriptions of one EXTERNAL record are one record by the equality of `Area`, without `ItemEntry`.
4. `undefined.rs`, `taking.rs`, `hostfd.rs`, `reach.rs`, `given.rs`, the graph: no line changes for the two ways. `held.rs`, `when.rs` and `statements.rs::cut_comp_5` change only to ask `is_same_start` or the area's record, as items 2 and 3 say.

### Programs which run today and change

| Who is affected | Before | Now | What to write |
| --- | --- | --- | --- |
| Micro Focus, IBM and ISO 1985: a contained program which describes an `EXTERNAL` record or file of the program around it again, and `INITIALIZE … REPLACING` or `UNSTRING` with one name which changes a subscript with the other: `INITIALIZE N T (K) REPLACING NUMERIC DATA BY 4`, `UNSTRING S DELIMITED BY "," INTO N T (K)`, K and N the same byte | T (4), T (3): the subscript as it is after the change | T (1): the subscript of before the statement, as with one name (HRLHLHPDFC0B; [string-subscripts.md](string-subscripts.md)) | nothing, or two statements for the element of before |
| The same programs, Micro Focus and IBM: a statement which reads one name and changes the other, `MOVE K TO N`, `COMPUTE N = K + 1` | ran | stops with URR061, as with `REDEFINES` (HRLHLHDPF60RU031) | an item of its own between the two, or the level of URR061 |
| The same programs, Micro Focus, IBM and ISO 1985: a `MOVE` whose sender has a subscript which an earlier receiver changes, as `MOVE T (K) TO N G1` with `K` and `N` one byte and `G1` a group | the sender was found again for the group (`33` then `35`), or its subscript was 0 and the run stopped (HRLHLHPDFA02) | the sender is found once, before the first receiver: `33` twice, as with one name | nothing |
| Micro Focus with `TRUNC"ACU"` (`DIALECT"ACU"`): a contained program which describes an `EXTERNAL` record or file of the program around it again, and a `MOVE` to a `COMP-5` item of the record and to another item of the same record, as `MOVE 1234 TO K N` | ran: the two descriptions were two records | refused before the run: `not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them`; the same program with one description was refused before too | two statements, the `COMP-5` item in a `MOVE` of its own (SHS-253) |
| Micro Focus: a function of the user which calls a program, beside the record of a file with `SAME AREA`, of which another file's record was given to a `CALL` | ran, with a value which the order decides | refused before the run | `MOVE` the result first |
| `check` and `lint`, Micro Focus with `SAME AREA` for any files, IBM for files with keys: a statement which reads the record of one file and changes that of another | nothing; the run stopped with URR061 | the warning `check.storage.shared` (`uncertain`), as with `SAME RECORD AREA`; the exit status stays 0 | as for `MOVE K TO N` |
| `lint`, the same clauses, RM/COBOL too: an item which no statement names, over bytes of a used item of another file's record | DAT010, `data item XA is never referenced` | nothing, as with `SAME RECORD AREA` | nothing |
| The graph, Micro Focus and RM/COBOL with `SAME AREA` for any files, IBM for files with keys | the records are apart: no `OVERLAPS`, and a read is reached by the write to its own name | `OVERLAPS` and `REACHES` as with `SAME RECORD AREA` | read the graph anew |

**RM/COBOL has `EXTERNAL` too, and no result of a program which runs changes:** an `EXTERNAL` record is refused before the run, as RM/COBOL fills it with its fill character (User's Guide, second edition, pp. 205, 367), and an `EXTERNAL` file needs the rules `run.files.*`, which RM/COBOL has not; a program which was refused before stays refused. One line is new: in `UNSTRING` whose receiver is also the subscript of the next on an `EXTERNAL` file, the shared subscript asks `run.string-subscripts`, which RM/COBOL has not, and the run names it too (SHS-242 with RM/COBOL: `shs-242-rm-file` and `shs-242-rm-record`; sweep `unstring__12`).

**These stay as they are,** tried with one name for both, with these two ways and with the other twelve of SHS-245, `run`, compiled and Java (but for SHS-247): `MOVE 3 TO N T (K)`, `ADD`, `MULTIPLY`, `COMPUTE N T (K) = 5`, `DIVIDE … GIVING N REMAINDER T (K)`, `STRING … WITH POINTER`, `INSPECT TALLYING`, a part with K, `FUNCTION MAX (K 0)` (SHS-245). For GnuCOBOL nothing changes: it finds these subscripts again, and `SAME AREA` has no effect for it and for ISO 1985. ISO 1985 changes as the table says for an `EXTERNAL` record: it finds the subscripts once, and has no point for a statement which reads one storage and changes it, so the program of the guide goes on to `END`. IBM with sequential files, or with only one file with keys in the clause, has no change by `SAME AREA` either (SHS-248, 249). Fujitsu and Hitachi have no value for the rule, so their files stay apart in the graph, and the run refuses the clause.

**Tests of slice 4a:**

- SHS-241 to 245 and 251 to 253 are programs of `shared_storage_cases.txt` (`shared_storage_cases` of `call_cases.rs`: run, compiled, Java). SHS-241, 242 and 252 have a program for each dialect they name (Micro Focus, IBM, ISO 1985; also GnuCOBOL for SHS-251 and SHS-252), SHS-242 also has RM/COBOL with the EXTERNAL record refused by its fill character and the EXTERNAL file naming `run.string-subscripts` (`shs-242-rm-record`, `shs-242-rm-file`), and SHS-243 has the program of the guide for Micro Focus, IBM, ISO 1985 and GnuCOBOL. SHS-251 is the `SEARCH T VARYING N2` program of a contained program, which an item number of another program does not refuse; SHS-252 is `MOVE T (K) TO N G1`; SHS-253 is `MOVE 1234 TO K N` with `TRUNC"ACU"` in two descriptions, in one description, and with two `MOVE`s. SHS-245 has one program for each way, with all its statements, and one expected output for all: that of the way "one name". A way which is added later is one more program. SHS-246, 033 to 035 and 248 to 250 are in `graph_cases.rs` and with `check`, which ends with status 0. MUF-658 is in `user_function_cases.rs`, `what_a_called_program_can_change`: its function calls a program, and it needs nothing of the arguments from other sections. SHS-247 stays `defect`: the error of Java is loud and has a cause of its own, how the object of the contained program finds the record of a GLOBAL file.
- Tests which follow the rule: `same_area_of_a_file_named_record1_hrlhlhpdf20a` (`crates/cobaltite-semantics/tests/uses.rs`) expects both clauses to share; for GnuCOBOL `SAME AREA` alone does not. `overlapping_records_hrlhlhpdfb02_hrlhlhpdf20a` (`graph_cases.rs`) gets `R4>R3`. DFL-279 as its row says. DFL-433 stays.

**The guide of slice 4a** (en, zh, ja):

- `other-results.md`: one row for each line of the table above but the graph, whose place is `docs/ai/graph-export/README.md`. There "SAME AREA without RECORD gives none" becomes "SAME AREA without RECORD does the same for Micro Focus and RM/COBOL, for IBM only between files with ORGANIZATION INDEXED or RELATIVE, and gives none for the other dialects". The row of `check` calls it a warning, with status 0. The rows link to a section "Two names of one storage", which has the four programs below (with the `TRUNC"ACU"` refusal and its way out) with what they gave, what they give, and the way out. It names RM/COBOL with the table: its `EXTERNAL` record is refused by the fill character and its `EXTERNAL` file by the rules of files which it has not, and only `UNSTRING` names one more rule.
- `overlapping-operands.md`, "Which programs stop": behind `REDEFINES` also "by an `EXTERNAL` record which a contained program describes again, and by `SAME AREA` or `SAME RECORD AREA`".

First program. For Micro Focus and IBM it showed `0040`, `0004` and `END`; it shows `4000`, `4000`, and stops at the `MOVE` with URR061, `MOVE with K and N, which share storage`. ISO 1985 shows `4000`, `4000` and goes on to `END`, as it has no point; GnuCOBOL keeps `0040`, `0004` and `END`. With `MOVE K TO W. MOVE W TO N.`, W an item of its own, it shows `END`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9.
PROCEDURE DIVISION.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 N PIC 9.
01 TBL VALUE "0000".
   05 T PIC 9 OCCURS 4.
01 S PIC X(3) VALUE "3,4".
PROCEDURE DIVISION.
    UNSTRING S DELIMITED BY "," INTO N T (K).
    DISPLAY TBL.
    MOVE "0000" TO TBL.
    MOVE 1 TO N.
    INITIALIZE N T (K) REPLACING NUMERIC DATA BY 4.
    DISPLAY TBL.
    MOVE K TO N.
    DISPLAY "END".
    GOBACK.
END PROGRAM INNER.
END PROGRAM MAIN.
```

Third program. With Micro Focus, IBM and ISO 1985 it showed `33` and then `35`: the sender was found again for the group `G1`, after `N` changed `K`. It shows `33` twice, as with one name for both; GnuCOBOL showed `33` twice before and shows it now:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9.
PROCEDURE DIVISION.
P1.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 N PIC 9.
01 TBL VALUE "3456".
   05 T PIC 9 OCCURS 4.
01 X1 PIC 9.
01 G1.
   05 G2 PIC X.
PROCEDURE DIVISION.
P1.
    MOVE T (K) TO N X1.
    DISPLAY N X1.
    MOVE 1 TO N.
    MOVE T (K) TO N G1.
    DISPLAY N G1.
    EXIT PROGRAM.
END PROGRAM INNER.
END PROGRAM MAIN.
```

Second program. It showed `000400`, and is refused with `not supported yet: the function PRICE can change the operand BILL-FEE beside it`. With `MOVE PRICE (QTY) TO Z. COMPUTE Z = BILL-FEE + Z.` it shows `000400`:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ORDERS ASSIGN TO "orders.dat".
    SELECT BILLS ASSIGN TO "bills.dat".
I-O-CONTROL.
    SAME AREA FOR ORDERS BILLS.
DATA DIVISION.
FILE SECTION.
FD ORDERS.
01 ORDER-FEE PIC 9(4).
FD BILLS.
01 BILL-FEE PIC 9(4).
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING ORDER-FEE.
    COMPUTE Z = BILL-FEE + PRICE (QTY).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

Fourth program. With Micro Focus and `TRUNC"ACU"` it ran, as the two descriptions were two records; it is refused before the run with `not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them`, as the same program with one description was refused before. With `MOVE 1234 TO K. MOVE 5 TO N.` it shows `0501234`:

```cobol
$SET TRUNC"ACU"
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 PAD PIC X.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9(4) COMP-5.
   05 FILLER PIC X(2).
PROCEDURE DIVISION.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 FILLER PIC X(2).
   05 N PIC 9(2).
PROCEDURE DIVISION.
    MOVE 1234 TO K N.
    DISPLAY N K.
    GOBACK.
END PROGRAM INNER.
END PROGRAM MAIN.
```

### When a pair is asked

**At the start of the statement every pair is asked whose two places can be found. A pair with a place which cannot be found is dropped, and the use of the operand reports that place.**

- A place cannot be found when its item of LINKAGE has no address, its argument was left out, or a subscript or a part is out of range.
- The pages speak of the operands of the statement and do not except those which control does not come to: "If identifier-1 or identifier-2 occupies the same storage area as identifier-3 or identifier-4, undefined results will occur" (Enterprise COBOL 6.4, PDF p. 487). So two operands which are found and share a byte stop the run, also when the statement would not have come to one of them (SHS-062, 063).
- **When a number is taken is another question than whether there is such a place.** STRING evaluates subscripts and parts once at the beginning, so that none of its results changes them (Enterprise COBOL 6.4, PDF p. 487). A number is taken then where the STRING could change it (`held.rs`), and one in an item which is not there ends the run (SHS-116). Elsewhere nobody can see when it is taken. Whether the table has that occurrence, or the item that part, is asked where the operand is used (SHS-065, 112, 115, 119).
- An operand which is not there shares nothing, and a statement that does not come to it does not use it. So it stops nothing: only what is used is asked for, which is the rule of CALLS-1106 for a STRING without a pair (SHS-058 to 061, 064, 065, 092, 093; not yet for COMPUTE in compiled programs, see below).

How it is done:

- **`Operation::Shares` never reports a place.** It asks what it can find and drops the rest. The use of the operand reports the place, if the statement comes to it.
- Nothing is lost by this, as no place which is not there at the start is there later in the statement. STRING and UNSTRING hold their subscripts, `pairs` leaves out an item of INTO whose subscript the record of READ can change, and a receiver which an earlier one numbers is `Late`.
- `Late` stays as it is, for a receiver whose place an earlier one changes. A place of it which cannot be found drops the pair in the same way: `first` at the start, the receiver at its turn. So `COMPUTE I OWN = 1 / Z + LE(I)` with a size error goes on, with I = 0 (SHS-092, 093).
- **What counts as not there:** each reason for which the search for a place stops. The record or the pointer has no address, the argument was left out, a subscript, a number of occurrences or a part is out of range or cannot be read, and the place goes beyond the storage it is in. Whether the *bytes* are known or defined is another question, which only `Allows::Characters` and `Fill` ask, after both places were found and only where they overlap. That stays, and it is told.
- **The three engines:**
  - The interpreter: `Operation::Shares` and `shares_late` take the error of `range` for "not there" (`range_if_there`). An error of the output is no such error.
  - Compiled programs: while a pair is asked, between `cbl_ask` and `cbl_asked`, the runtime notes a place which is not there as it notes a fault of arithmetic, and skips the rest (`Ctx::not_there`, `Ctx::skips`). `cbl_asked` gives whether both are there. The stops in the code itself (`parameter`, the end of the storage in `within_with`) go to a label instead (`Gen::not_there`, `absent`), and no number is looked for in the code. A place which is always there (`is_always_there`: own storage, no subscript and no part) has none of this, and its code stays as it is.
    - `COMPUTE OWN = 1 / Z + M` stops in compiled programs after 1a too, with a pair or without one: after a division by zero `cbl_occurrence` and the numbers are skipped (`Ctx::skips`), but `cbl_based` is not. It stays `defect` in that column (SHS-061); the DIVIDE runs.
  - Java: `check_pair` puts the question into `Cobol.ifThere(() -> …)`, which gives false for the exceptions with which Java finds that there is no such place. Before it stands `Cobol.hasBytes` for a parameter of the first program, and the number of arguments for one which some CALL leaves out, as a distance within one record needs no area. For two parts of one record at an address, which share a byte in any case, it is `Cobol.hasBytes` alone (SHS-125, 126).
    - A lambda of Java cannot read a variable which the head of a `for` changes: `read_by_looks` makes a field of each subscript of a pair (SHS-124). A place which is always there (`can_be_nowhere`, `areas_in_place`) has its question as it is.
    - A first operand which is asked later is in local variables; finding them does not end the run (`place_if_there`, SHS-123). If it is not there, the question does not come: the statement uses that operand before it changes a receiver.
    - A pair of a MOVE from a copy (`Allows::Copy`, `Fill`) is asked as it is: a MOVE uses both operands in any case, so it ends with the same words (SHS-118).
    - **STRING and UNSTRING of Java look for an operand which can be missing when they come to it**, with a pair or without one ([string-subscripts.md](string-subscripts.md#an-operand-which-is-not-there)): SHS-058 to 060, 065, 112, 115, 119 to 121.
  - `checks.rs` of the lowering keeps its line for `Operation::Shares`: it has only the numbers which a place of the pair depends on, which the operation looks at too, and a subscript with undefined bytes has to be told before the pair is asked.
- **A copy of a MOVE** (`filled`, `sent_at`) whose pair was dropped goes on as for an item which is apart.

### Java: which numbers need the bytes of their VALUE

**A number which gets its first bytes from the `VALUE` of a group is an `int` field only if the field can say all that the bytes say. Else it is a view of a `Cobol.Area`.** `unset_numbers` (`assigned.rs`) finds them, `find_areas` (`areas.rs`) makes the areas. A `VALUE` of a group fills it "without consideration for the individual elementary or group items" (HRLHLHPDF40R; Enterprise COBOL 6.4 Language Reference, p. 246). Three cases need more than the bytes of the number itself:

1. **Redefined, and the program names no description** (SHS-141 to 145; every dialect). `find_redefinitions` enters an empty list for the first description.
   - An empty list means: if the item is the first description, the members are the item alone; if it is another one, it is hidden, and nothing is done for it, neither an area nor `tested` nor `unset`.
   - One function answers it for all of `find_areas`: `members_of(in_use, first, own)`, the list, or `[own]` where it is empty or not there; `own` is what each place has now, which is not always `first`. Each `in_use.get(..)` of `areas.rs` with `unwrap_or` calls it. For the others the list is not empty: `used` has each named item with all groups around it. Only a record with `OCCURS UNBOUNDED` can be one that nobody names, and it gets the area which it has without a REDEFINES. The skip of a hidden one is only in the loop over `unset`.
2. **A redefinition which is longer than the first description, and is named** (SHS-146 to 150; every dialect which allows it). The area is as long as the longest description, and `declare_area` (`areas.rs`) fills all of it, not only the length of the first one, `end`.
   - What is behind `end` comes from the storage of the program (`self.ir.memory`), for each record and each record area of a file. Where the start is not known (`start` is `None`: an area at an address, a parameter) spaces stay, as other bytes come before they are read.
   - What the storage has there is told in "The bytes behind the first description" below (SHS-150, SHS-171 to 190). Java has no rule of its own for it.
   - By trial and not by reading: 747 programs in each of MF, IBM and GC, made from the length of the redefinition (shorter, equal, longer), the kind of both descriptions, which of them is named, and where the `VALUE` stands. Every difference is this case or case 1.
   - Where the longer redefinition is not named, Java refuses the program, as before (`a part of it only by the item which REDEFINES it, or not at all`), also after case 1: the area of the first description alone is too short for its group (SHS-149).
3. **A zero with a minus sign** (HIT-199 to 204; where `run.sign-of-zero` is not `dropped`). `by_value` is for items whose bytes are read as a number, and the field gets `Format::constant`, a zero without a sign. So such an item stays out of `by_value`; the code behind it then takes it as every number whose bytes at the start are none, so it is a view where it can be used before it is set.
   - The condition stands in the `if` with `only_by_value`: no start of the item, in no occurrence, is a zero with a minus sign. The rule comes from `self.ir.rules.sign_of_zero`, as in `find_filled`.
   - `Number::is_negative_zero` asks the rule of the program which runs, and nothing runs in a translation. So the translation asks `Number::is_zero_with_minus(bytes)`, its part behind that question.
   - A positive zero, or a program under `dropped`, keeps its Java.

`run`, compiled programs, check, lint and the graph have no such field.

Who is affected: translated programs alone; translate them again. SHS-141 and 146: a group or a redefinition which had zeros or spaces has its characters. HIT-200: `000000-` in the place of `000000+`, or a stop at `UAR022`, as with `run`.

### The bytes behind the first description

**A record of data of level 01 or 77 which a longer one redefines has the byte of `run.data-without-value` behind its first description too, where that is one byte: spaces for Micro Focus and RM/COBOL, or the byte of `DEFAULTBYTE` (HRCDRHCDIR2L: "each undefined byte").** `run`, compiled programs and Java start with the same storage, so they agree (SHS-150, SHS-171 to 190).

- **How**: `cleared` (`crates/cobaltite-ir/src/lower.rs`) fills each own record of data from its start to `extents[start]`, the greatest end of the descriptions there, and not only as long as the first one is. All else is put over it afterwards, as in any record: `VALUE`, bits with a `VALUE` (the other bits of their byte are those of the byte of the rule, SHS-186), object references (null), indexes.
- **Java**: `declare_area` copies `ir.memory` behind the first description, and a field takes its bytes from there as well (where the program names only the longer record, BEHIND of the guide).
- **A subscript which leads there** (`NOBOUND` with `NOBOUNDOPT`) changes nothing: no page has an exception for it (SHS-181 to 183, 189), whatever the statement (SHS-181 `shs-181-screen`).
- **GnuCOBOL has X"00" there** with each -std, also where data without a `VALUE` is spaces (`GC+MF`, `GC+ACU`, `GC+RM`): measured with cobc 3.2 ([behind-3.2.txt](probes/shared-storage/behind-3.2.txt), SHS-178 to 180, 184). `cleared` keeps to the length of the first description for `Surroundings::GnuCobol`.
- **A `VALUE` there**: Micro Focus refuses it (HRLHLHPDF40R; `value` of `crates/cobaltite-semantics/src/forbidden.rs`), but not with `$SET ACU` and not in the data of classes and objects; there, and for RM/COBOL, its bytes stay (SHS-186).
- **The null byte of `COMP-6"1"`** before an item of 11 digits and more: the page "pads the space with a byte containing a zero" (compatibility-guide-32). That it is there in a redefinition too, where it lies behind what is redefined, is ours: the page speaks of redefining the group which holds the item ("included in any redefinition of group fields which contain the converted field"), not of an item in a redefinition. The bytes of what is redefined stay.
  - One function answers it, `null_bytes_of` (`lower.rs`), for each occurrence by its own address: at the start (`cleared`), for an EXTERNAL record with all records which redefine it and for the records of an EXTERNAL file (`nulls_of`), and for `FDCLEAR` (`files.rs`). Rows: SHS-185 `shs-185-comp6`, `comp6in`, `comp6tab`, `comp6tabin`, `comp6ext`, `comp6extf`, `comp6fdc`.
  - An object reference in a record which redefines an EXTERNAL one is null for the same reason: that storage is asked for all its records (HRLHLHPDF40R, SHS-188 `shs-188-extobject`).
  - **Only if the first program of the run which has the record describes it so**: an EXTERNAL record gets its nulls from that program. If only a later one has the redefinition, it is not yet so: `run` and compiled programs stop at the object reference (`O does not refer to an object`), Java goes on and takes it for not null, and the null byte has the byte of `DEFAULTBYTE` in each way (SHS-188 `shs-188-extfirst`, `shs-188-extcomp6`).
- **Not in it**: the record area of a file (all of it has the byte for Micro Focus, HRLHLHCPRO01U052; SHS-190), a parameter (the bytes of the caller, SHS-150), an EXTERNAL record (`first_of_external`, `shs-188-external`), IBM (X"00"). For the record area of a file only Micro Focus has a page; for RM/COBOL, and for a rule file of the user with spaces, it is not settled, and it has X"00".
- **Who reads it**: the interpreter and compiled programs copy `Program.memory`; check, lint, graph and the formatter do not read it.
- **Who is affected**: programs which read these bytes before they set them. They change from X"00" to the byte of the rule, also with `NOBOUND` and `NOBOUNDOPT`; in Java only where the program does not name the shorter record, or a subscript can lead there. Java with `GC+MF`, `GC+ACU` or `GC+RM` changes from spaces to X"00" where both are named. With `COMP-6"1"` the null byte in a redefinition in a group, an EXTERNAL record or a record area was the byte of `DEFAULTBYTE`. An object reference in a record which redefines an EXTERNAL one was not null: `IF O = NULL` stopped the run with `O does not refer to an object`, and is true now, if the first program of the run which has the record describes it so.
- **Guide and compatibility**: in the three languages `docs/using/other-results.md` (section "The first value of a group in Java") replaces the sentence that `run` and compiled programs have X"00" there, not yet corrected, with that they have the byte of `run.data-without-value` as Java does; it keeps the clause that the byte is not used where the start is not known (a parameter of the first program, a record at an address). The affected note names programs which read behind the first description of a level 01 or 77 record with a longer top-level `REDEFINES` (old X"00", new the byte of the rule or `DEFAULTBYTE`; `DEFAULTBYTE"0"` stays X"00"; programs which read only bytes set by `VALUE` are not affected). Immediately after the MINUSES text block (the sentence ending "Without the `ADD 0` the `MOVE` to `SHOWN` stops the run at `UAR022`.") and before the heading `## The first value of an index-name` (the corresponding heading of the zh and ja pages), a new paragraph begins "A level 01 record whose top-level `REDEFINES` is longer than its first description has the byte of `run.data-without-value` behind it:" and introduces a new program BEHIND; it is followed in this order by the code block, then the text block with `SPACES`, then the sentence that `--dialect IBM` and `GC` show `LOW-VALUES`. The three languages carry the same position and the same code block and text block:
  ```cobol
         IDENTIFICATION DIVISION.
         PROGRAM-ID. BEHIND.
         DATA DIVISION.
         WORKING-STORAGE SECTION.
         01 PRODUCT PIC X(4) VALUE 'AB12'.
         01 LONGER REDEFINES PRODUCT PIC X(6).
         PROCEDURE DIVISION.
             IF LONGER(5:2) = SPACES DISPLAY 'SPACES'
             ELSE IF LONGER(5:2) = LOW-VALUES DISPLAY 'LOW-VALUES'
             ELSE DISPLAY 'OTHER' END-IF END-IF
             GOBACK.
  ```
  with text `SPACES` (what `--dialect MF` shows in `run`, compiled and Java) and the following sentence about `--dialect IBM` and `GC` showing `LOW-VALUES`. Because BEHIND is inserted after the MINUSES blocks, the blocks 21-26 stay CODES (21, 22), LONGER (23, 24) and MINUSES (25, 26), BEHIND is blocks 27 (code) and 28 (text), and FIRSTONE moves to 29-30. In `apps/cobaltite-cli/tests/arithmetic_cases.rs::the_guide_on_other_results` the positional destructuring therefore gets `behind_first, _` between the six `_` for CODES/LONGER/MINUSES and `first`, and the `all` array gets `("MF","BEHIND", behind_first, "SPACES\n", None)`, `("IBM","BEHIND", behind_first, "LOW-VALUES\n", None)` and `("GC","BEHIND", behind_first, "LOW-VALUES\n", None)`; `apps/cobaltite-cli/tests/data_cases.rs::the_guide_on_first_values_in_java_hrlhlhpdf40r` adds `shows_as_the_page(pages, "BEHIND", &["MF"])`. The compatibility row "Data without a `VALUE`" (en/zh/ja) drops "`run` has X"00" there ... not yet".

### Java, with the pairs of what is given away

Tried on main with every own item taken for given away, MF and IBM. `find_shared` already gives the own item and the parameter an area wherever a call or an INVOKE of the run can make them one storage, so the pair is asked with `Cobol.isUndefined` and stops as `run` does (SHS-001 to 005, 068, 091, 103). Where no call can, `can_touch` says so and nothing is written. For the parameter of a section it answers too little:

- **A parameter `BY REFERENCE` of a section.** It is a `Cobol.Area` which has the storage of the argument (`shareWith`, `sections.rs`), and `shared_by_sections` puts the argument into an area too. So the pair can be asked. But `can_touch` knows only calls, not PERFORM, and says "never": Java shows a result where `run` stops (SHS-066, 107).
  - `can_touch(a, b)` asks for all that the two can be, and not for the two names alone. `places_given(p)` has the place itself and, where it is a parameter `BY REFERENCE` of a section, each argument which an `Operation::Point` for its pointer gives it; for an argument which is such a parameter itself, those of that one, until nothing is added (SHS-106, 107).
  - The answer is yes if for any x of `places_given(a)` and y of `places_given(b)`
    - they share bytes of one storage, or a CALL can make them one: `can_overlap(x, y)` (SHS-066, 109), or
    - a pointer can: `can_overlap_by_pointer(x, y)`, also one which another program set (SHS-110, 111).
  - Each argument stands with its own bytes, also two occurrences of one item (SHS-130), as the parameter of a section cannot reach behind it: a part which would is refused. Whether a byte is shared is asked in the run too: `MOVE H(1:2) TO V(5:2)`, where H is V, goes on (SHS-108), and so does a section which gets another item (SHS-104).
  - Nothing is refused by the translation for it.
- **A user function** which calls a program can bring its argument back, as a program does: `collect` lists its arguments by reference, so the pair is asked in `run` and in compiled programs (SHS-069, MUF-357 of [mf-user-functions.md](mf-user-functions.md)). Java refuses the source.
- **"which can be one storage and are not in areas"** stays an error of the translation. `is_viewed` has to hold for both sides wherever `can_touch` says yes; that is tried and not proved. SHS-066, 068, 103, 106, 107 and 109 to 111 try it and do not reach it: a section, two of them in a row, a section which gets a parameter of the program or a record at an address, a method which calls the program again, a method which gets an item of its object, and an occurrence.

## 5. LINKAGE items and addresses

| What | Which storage it can be |
| --- | --- |
| A parameter | that of each argument of each CALL of the run; from a program which is not known, anything that is given away |
| Two parameters | the same, or parts of one: `Maybe`, as the caller decides. **Never a reason to refuse before the run** |
| A LINKAGE record after SET ADDRESS OF an item | that item, to the end of its level 01 |
| A LINKAGE record after SET ADDRESS OF a pointer | each storage whose address some program takes, and `anything` if a pointer comes from outside |
| Records which redefine each other in LINKAGE | one storage, wherever it is: `Always` or `Never` by their bytes |
| Several records of one pointer | one storage, as `Based` has them |
| GLOBAL items of a container | the storage of the container; the same item as a parameter is `Maybe` |
| The item of RETURNING | the item after RETURNING of the CALL |

## 6. Java from the same source

- The Rust translator asks level 2 when it writes the program. The generated Java has no analysis of its own.
- `Never`: no code. `Always`: the point, or the shared `Cobol.Area`. `Maybe`: `Cobol.shareBytes` or `Cobol.Area.overlap` when it runs.
- Both items of a `Maybe` pair have to be a `Cobol.Area`, else the run cannot ask. That is what `find_shared` decides, from level 2.
- `Cobol.java` keeps the second implementation of level 3. The tests which run each program in the three ways hold the two equal.

## 7. Steps of a question

1. The asker names two places and whether it asks for a shared byte or for the same start.
2. The storage of each is found (level 0 for items, the area for places). One which is not known gives `Maybe`.
3. The bytes are compared as ranges, and then as bits.
4. The asker acts by the table in section 3. A `Maybe` which it cannot act on becomes a question at run time, before the statement changes anything, or at the turn of the receiver.

## 8. Decisions

- **Which pairs are asked belongs to the statement, not to this module.**
- **INSPECT TALLYING, Micro Focus and IBM:** the item (identifier-1), every pattern (identifier-3) and every text after BEFORE or AFTER (identifier-4) of every phrase with every counter (identifier-2) of the statement, also of another phrase. The specific sentence is Micro Focus HRLHLHPDF90C of Enterprise Developer 2.1 (General Rules for Format 1): identifier-1, -3 or -4 occupies the same storage area as identifier-2, "even if they are defined by the same data description entry". IBM states the general rule for data manipulation statements (Enterprise COBOL 6.4 Language Reference, PDF pp. 326 and 327: "When the sending and receiving fields of a data manipulation statement share a part of their storage (that is, when the operands overlap), the result of the execution of such a statement is unpredictable"); for the item against a BEFORE/AFTER text see the next sentence (SHS-015, 016, 079, 151 to 161). Two counters are no pair, and a pair which two phrases have is asked once. Four parameters for two patterns and two counters are asked, and run where they are four items (SHS-160). On IBM only, the item (identifier-1) is also paired with each text after BEFORE or AFTER (identifier-4) of its phrase: "If identifier-4, identifier-6, or identifier-7 occupies the same storage area as identifier-1, the result of the execution of this statement is undefined, even if they are defined by the same data description entry." (Enterprise COBOL 6.4 Language Reference, PDF p. 387; unchanged in Enterprise COBOL 6.5 Language Reference, PDF p. 394). Identifiers 6 and 7 occur only in CONVERTING, which already pairs `from`, `to` and `region` with `item` (`Operation::Convert`) in both dialects; existing rows NUM-569 and NUM-570 cover both identifiers against identifier-1 in three ways (ibm-conv/ibm-conv6 today stop URR061 in MF and IBM). Micro Focus HRLHLHPDF90C has the same sentence in its General Rules for Format 4 (CONVERTING), but for TALLYING (Format 1) it names identifier-1, -3 and -4 only against identifier-2; the item against BEFORE/AFTER text is therefore IBM-only (SHS-162, 163).
  - **Where and in which order:** `crates/cobaltite-ir/src/shared.rs`, `pairs`, arm `Operation::Tally`. First the loop of today, unchanged: for each phrase in order, the item with its counter, then its pattern, BEFORE text and AFTER text with that counter. Then, for each counter in phrase order, the pattern, BEFORE text and AFTER text of every other phrase with it, in the order pattern, BEFORE, AFTER. For IBM only, after those cross-phrase pairs, each phrase in order gives its BEFORE text then its AFTER text against the item: only where `item` is `Operand::Item(item_place)` (a function has no storage and adds no pair, SHS-170), `out.operand(region, item_place, false)` with the text first and the item second, so the message is `INSPECT with <text> and <item>`; Micro Focus adds no such pair (SHS-162, 163). Every pair has `Allows::Nothing`, is added by `out.operand` (so a literal or a function is no operand), and `excepts` is false, so the same item as pattern or text and as counter, and as text and as item on IBM, is a pair (SHS-088, 162, 163; in4.cbl, ibm-before.cbl, ibm-same.cbl). If the statement also has a cross-phrase pair, those are earlier in the list, so the first message names that pair (SHS-168; multi.cbl: `INSPECT with QQ and DD`, not PP and SS). A program which stops today keeps its first pair and the names in its message; a program which ran and stops now names the first new pair in that order (SHS-015, 016, 079, 153 to 155, 157 to 159, 161, 162, 163).
  - **Asked once:** at the end of the `Operation::Tally` arm only (other statements keep `Pairs::add` as it is), `out.all` keeps the first pair of each equal text, `format!("{:?}", pair)` as `held.rs::is_same` compares equal expressions; other statements are not deduplicated. So the item with a counter of two phrases and a pattern shared by two phrases are one pair; at `URR061=unguaranteed` the warning counts it once (SHS-151; twice.cbl).
  - **Where the check stands:** `held.rs` is unchanged. `add_tally` holds the counters first (`hold`, for a counter whose subscript or part an earlier counter can change), `check_after_held` moves `shared_at` behind those hidden moves, and `add(Operation::Tally)` inserts `Operation::Shares` at `shared_at`, before the Tally (SHS-161; order.cbl: `move ...a subscript <- CC`, `check that INSPECT ... PP and CC`, `inspect ...`).
  - **Engines, check, lint and graph:** no engine change. `interp/lib.rs` (`Operation::Shares`), `llvm/emit.rs` (`Operation::Shares`) and Java `sent.rs` (`check_shared`, `check_pair`, `shares_now`) take the pairs from the IR; `Allows::Nothing` asks `runtime::shared::is_undefined` / `Cobol.isUndefined`, and the message is `runtime::shared::text` with the pattern or text name first and the counter second (SHS-015, 016, 079, 153 to 156, 158, 159). At `URR061=unguaranteed` the warning names the count and the Tally operation is unchanged: in1, ins3, in4 and in5 show 40 and ga1 shows 44 (SHS-088, 089; row 079). `check` has the counter pairs already from `semantics/overlaps.rs` 80, 86 and `uses.rs` 1304-1306 (counters are `Update`): it tells whole items (SHS-016, 079, 153 to 155, 157) and says nothing for parameters, subscripts or reference modifications, which only the run knows (SHS-015, 158, 159). For the IBM item against BEFORE/AFTER text, `check` gains the pair too (SHS-162, 163): in `semantics/overlaps.rs::shared`, for `inspectStatement` and `family == Overlapping::Ibm` with a `tallyingPhrase`, after the loop of Read against Write/Update/ReadWrite, pair the whole `Read` use which is the item (inside the direct `identifier` child of the statement) with each whole `Read` use whose node has a `locationPhrase` ancestor (`Tree::ancestor`, trees.rs 287); same storage by `bytes` and overlapping ranges, same item allowed, return `(text.item, item.item)` so the message names the text first and the item second (`INSPECT with PP and SS`). Micro Focus does not tell it. Its tests are three cases added to the existing `crates/cobaltite-semantics/tests/uses.rs::operands_which_share_storage_hrlhlhdpf60ru031`: two for the IBM item against BEFORE text (`INSPECT X TALLYING M FOR ALL 'a' N FOR CHARACTERS BEFORE XA.` gives IBM `INSPECT with XA and X` and MF `""`; `INSPECT X TALLYING M FOR ALL 'a' N FOR CHARACTERS BEFORE X.` gives IBM `INSPECT with X and X` and MF `""`), and one for the general cross-phrase counter pair (`INSPECT Y TALLYING M FOR ALL N9 N FOR ALL 'b'.` gives `INSPECT with N9 and N` in both dialects). `docs/using/json.md` and `docs/unspecified-behaviour.md` descriptions of the rule change with it (below). `lint` and `graph` do not read pairs and do not change.
  - **Dialects and level:** only where `settings.overlapping_operands()` is `Some` (`crates/cobaltite-rules/src/options/settings.rs` 1120, Micro Focus and IBM). GnuCOBOL has no pairs (slice 2c), ISO 1985 and RM/COBOL have none; their programs keep today's results. The IBM item against BEFORE/AFTER text has no Micro Focus pair: ibm-before.cbl and ibm-same.cbl show 40 in Micro Focus and nothing in `check`; IBM stops them (SHS-162, 163). A reference-modified counter does not parse: the grammar takes only `qualifiedDataName` or `qualifiedByColons` for the counter of a tallying phrase, so `INSPECT SS TALLYING CC(1:1) ...` is a syntax error and no row exists; a subscripted counter is paired as SHS-165 shows. `URR061=unguaranteed` keeps the old result with one warning line for the point and its count.
  - **What changes for users:** a Micro Focus or IBM program stops with URR061 where a pattern or a BEFORE/AFTER text of one phrase shares a byte with a counter of another phrase (in1, ins3, ga1, sympat, symreg2, after, refmod, subpat, order, subcounter, refreg, both, multi show 40, 40, 44, 01, 41, 40, 40, 40, 6010, 040, 44, 40, 01 today; SHS-015, 016, 079, 153 to 155, 157 to 159, 161, 165 to 168), and an IBM program stops where a BEFORE/AFTER text shares storage with the item (ibm-before, ibm-same show 40 today; SHS-162, 163; Micro Focus keeps 40). The guide gets the example with `URR061=unguaranteed`, the IBM-only example and the order of INSPECT (section 12).
- **INSPECT TALLYING, GnuCOBOL: one phrase after the other, each with what is in storage then.** That is what cobc 3.2 does in all forms which were measured ([cobc-3.2.txt](probes/shared-storage/cobc-3.2.txt)), but for a phrase behind LEADING, which is refused:
  1. Where the item is, and how long, is found once at the start (SHS-077). `add_tally` of `held.rs` holds it where a counter changes it.
  2. For each phrase the item is read again, and then its pattern and its texts after BEFORE and AFTER, with their subscripts, lengths and functions (SHS-072, 074, 075).
  3. ALL and CHARACTERS look in the characters which no phrase before has counted, whatever is there now (SHS-073, 095). LEADING goes on over a counted character where its pattern stands, and ends at anything else; TRAILING does the same from the end (SHS-094). Today LEADING ends at a counted character.
     - **This changes GnuCOBOL programs without shared storage too**, for TALLYING (SHS-098) and for REPLACING (SHS-099), as both use one search: `inspect_by_phrase` in `text.rs` of the runtime, for `run` and compiled programs, and `inspectByPhrase` in `Cobol.java`, behind `tallyByPhrase` and `replacingByPhrase`. Both change together.
     - It narrows the limit on LEADING in [inspect](inspect.md).
  4. The counter gets its number at the end of the phrase, and only then the next phrase begins (SHS-076). Each `ALL "a" "b"` is two phrases.
  - `Inspecting` gets two steps for this: `read_again(text)`, and `search_next()`, which searches the last phrase alone and keeps `taken`; `inspect_by_phrase` becomes a loop over the same step. The interpreter, `cbl_inspect_again` and `cbl_inspect_next` of compiled programs, and a class in `Cobol.java` use them. Java takes them where a counter can touch what a later phrase reads, and else writes what it writes now.
  - **A phrase behind LEADING is refused where it reads what an earlier counter changes: not yet.** cobc 3.2 does not keep what LEADING has counted in one way. Mostly the last character of it can be counted again (`lead2.cbl`: 5 where 4 are left). In other statements everything counted before can be (`lea3.cbl`). It can also change the counts of a later INSPECT of the same run. LEADING as the last phrase has none of this.
    - `add_tally` refuses it before the run on `Always` (SHS-096): "INSPECT TALLYING with a phrase after LEADING which reads C1, a counter of an earlier phrase". On `Maybe`, `Operation::Shares` asks when the statement is come to, with the same text (SHS-097).
    - What is measured: 10,000 statements of two or three phrases with ALL, CHARACTERS, TRAILING and LEADING as the last one, on texts of six characters, each in a process of its own. All of them follow step 3.
  - But for that it needs no question about shared storage at run time, as each phrase reads what is there. So it is right for two parameters too (SHS-014).
  - With REPLACING behind it the two are done one after the other, as now (SHS-078).
  - `check_turns` of `when.rs` finds nothing twice here, as `Characters` is `Late` for GnuCOBOL. RM/COBOL and ISO, which find the operands once, keep their way.
  - **The two searches are held equal**: a test writes statements of two and three phrases (ALL, CHARACTERS, LEADING, TRAILING, FIRST; with BEFORE and AFTER; TALLYING and REPLACING) and runs each through `inspect_by_phrase` and through `inspectByPhrase` of `Cobol.java`. The measured list is a second test, of the values.
- **SET, Micro Focus and IBM: each format has its own page for what is sent and for when a receiver is found, and a pair is asked about the places which that page means.** Two pages call the overlap undefined for all formats. IBM: "When the sending and receiving fields in a SET statement share part of their storage (that is, the operands overlap), the result of the execution of that SET statement is undefined" (Language Reference of Enterprise COBOL 6.4, PDF p. 468). Micro Focus speaks of "a sending and a receiving item in a statement" which "share a part of their storage areas, yet are not defined by the same data description entry" (HRLHLHDPF60RU031 of Enterprise Developer 2.1).

  | Format (Micro Focus, IBM) | What is sent | When the sender is taken | When a receiver is found |
  | --- | --- | --- | --- |
  | Index TO (6, 1) | index-name, index data item, integer | "as it was at the beginning of the execution of the statement" (HRLHLHPDFC03); "the value at the beginning of SET statement execution" (PDF p. 470) | "immediately before the value of that data item is changed" (the same pages) |
  | Index UP or DOWN BY (7, 2) | the item after BY; IBM calls it the sending field (PDF p. 470) | at the beginning, for each repetition (the same pages) | an index-name, which has no subscript |
  | Pointer TO (3, 4, 8; 5, 6) | what is in the pointer. ADDRESS OF gives an address, and no item is sent | once, before the first receiver | Micro Focus: at its turn. Its page is silent, and the standard has it for this format: "Item identification of the data item referenced by identifier-5 is done immediately before the value of that data item is changed" (ISO/IEC FCD 1989:2001, PDF p. 550, format 7; format 8 has the same). IBM: its subscripts "only once as the first step in executing that statement", as no rule of these formats says otherwise (PDF p. 95). When the address of its record counts, no page of IBM tells (section 13) |
  | Pointer UP or DOWN BY (5, none) | the item after BY is the "increment value" | once, before the first receiver | at its turn (FCD 2001, PDF p. 551, format 9) |
  | Object reference TO (9, 7) | what is in the reference | once, before the first receiver: "a reference to the object identified by identifier-10 is placed into each data item" (HRLHLHPDFC03) | subscripts once, as the first step: no page has a rule for this format, so the general one holds (IBM PDF p. 95; ANSI X3.23-1985, IV-18; FCD 2001, 14.7.3, PDF p. 417) |
  | Condition-name TO TRUE or FALSE (2, 4) | a literal | | as a SET for each (HRLHLHPDFC03; PDF p. 471) |

  The search is in [evidence](../docs/evidence/README.md#subscripts-of-set).

  **The pairs**, all added with `excepts`, so that for Micro Focus two operands of one entry are none:

  | Operation of `setStatement` | Pairs | `Allows` | Rows |
  | --- | --- | --- | --- |
  | `Compute` | each item of the value with the receiver | `itself` | SHS-080, 191 to 195, 202, 211, 215 to 217 |
  | `Point` | `Address::In(p)` with each receiver | `itself` | SHS-019, 080, 081, 194, 198, 205, 206, 208 to 210, 218, 222 |
  | `Point` | the item after ENTRY (`Address::Program`) with each receiver | `Nothing` | SHS-199 |
  | `Point` with `Address::Outermost`, `Address::Of` or `Address::Null` | none | | SHS-083, 200, 203 |
  | `PointBy` | each item of `by` with the pointer | `Nothing` | SHS-082, 204 |
  | `SetObject` which is not `returned`, with a sender | the sender with the receiver | `itself` | SHS-201, 207, 219 |
  | `Move` of a literal, `Switch`, `SetClass`, `ForgetException` | none | | SHS-202 |

  - **ADDRESS OF PROGRAM NM is no pair with NM.** It "creates a unique data item of class pointer", which has the address of the program "identified by the content of" NM (HRLHLHCLANU045F012). That item is sent, and it shares storage with nothing (SHS-200).
  - **ENTRY NM and UP BY N of a pointer are pairs, though no page names NM or N the sending item.** HRLHLHPDFC03 has "ENTRY identifier-8 represents the sending value" and "identifier-3 represents the increment value", and names as sending area only the pointers and NULL. IBM labels identifier-8 neither sending nor receiving, where it labels the pointers (PDF p. 473). The item is read and the pointer changed all the same, so the result is not clear, and it is refused (SHS-082, 199, 204).
  - **One place on both sides is no pair, for both dialects.** `Pairs` gets a check for this arm: the same `area`, `item`, `address` and `size`, and equal `subscripts`, `cut`, `slides` and `part` (compared as text, as `held.rs::is_same` does). `name` and `kind` do not count.
    - It is needed: an index-name has no `item`, so `itself` gives `Nothing` for it, and `SET IX UP BY 1`, whose value has IX in it, would stop every program (SHS-202).
    - `item` belongs to it: an index data item and its redefinition have the same bytes and are two entries, which stop (SHS-080).
    - With it the common SET (`SET IX TO 1`, `SET IX UP BY 1`, `SET P TO ADDRESS OF X`) has no `Operation::Shares`.
  - **Two receivers are no pair** (SHS-203, 212).

  **What is found once goes into hidden items first**, as for a MOVE (`held.rs`), and only where an earlier receiver of the same phrase can change it. With one receiver nothing is held.

  - *The sender of an index format, and the item after BY.* `set` computes the value once, at the first receiver which is a number or, for UP and DOWN, a pointer, and gives it to all; `set_to` and `move_pointer` take it as an expression. Before that, `hold_number_sent(value, changed, s)`, new in `held.rs`, goes through its items as `hold_value` does. `changed` are the receivers of the phrase but the last one. For an item of which `changed` can change the place or the contents (`of_place`):
    1. its subscripts are held (`hold`), which gives the place at the beginning;
    2. its number goes from there into a hidden number (`item_held`, `assign`), and the value uses that;
    3. `sender_items` notes the hidden number with the place of step 1.
    - A function goes the way of `hold_value`.
    - So `SET JX IX TO TI(JX)` gives both what TI(old JX) has (SHS-215), and with the point accepted a receiver which overlaps the sender leaves the later ones their value (SHS-211).
  - *The subscripts of a receiver of an object reference, and for IBM of a pointer.* `set_objects` and `set_pointers` call `hold` for each receiver behind the first one, with those before it (SHS-205, 206, 207, 218, 219). For Micro Focus pointers stay as they are, and for IBM each receiver which a register moves (`is_moved`, below: SHS-223, 226).
  - *The sender of an object reference:* `hold` for its subscripts (SHS-221). Its contents are found again for each receiver; that can only be seen with the point accepted, between references which overlap in part (section 13).
  - `Point` finds its address once already.
  - For GnuCOBOL nothing is held: cobc 3.2 finds sender and receivers again each time ([cobc-3.2.txt](probes/shared-storage/cobc-3.2.txt)). ISO 1985, RM/COBOL and Hitachi get the same for the index formats (SHS-220, HIT-363):
    - ISO 1985: the sender "is used as it was at the beginning of the execution of the statement", and the subscripts of a receiver "immediately before" it is changed (ANSI X3.23-1985, VI-128, rule 3d; rule 4 for BY).
    - RM/COBOL has the beginning for UP and DOWN BY, and the turn for a receiver (RM/COBOL 12 Language Reference, PDF p. 423). For TO it has no sentence on the sender, so its subscripts are those of the general rule, "only once as the first operation" (PDF pp. 195 and 216). The contents are held with them.
    - HITACHI and HITACHI64: the books of Hitachi have no sentence on it and refer to the standard for SET (3021-3-602-50, p. 117; 3021-3-605-60, p. 413), whose draft has the beginning for the sender of both formats and the turn for a receiver (ISO/IEC FCD 1989:2001, PDF p. 549, rules 2 and 3; HIT-363). They execute no pointers which this could change.
  - `check_after_held` follows, so that the check of shared storage stands behind what is held.
  - **A pair is asked about the place of step 1, not about the hidden number.** `check_shared` puts the item of `item_of_sender` in the place of each hidden number in `value` and `by`. So `SET JX Q TO TI(JX)` asks for TI(old JX): it goes on where Q is TI(new JX) (SHS-216), and stops where Q is TI(old JX) (SHS-217).

  **When a pair is asked.** At the start of the statement, also that of a third receiver (SHS-081), but at the turn of the receiver (`Late`) where an earlier receiver changes where it is. By the first table these are the receivers of index formats and, for Micro Focus, of pointers. A held subscript no longer changes, so nothing else has to tell the formats apart.

  - An earlier receiver can be of an earlier operation, as numbers and `PointBy` have one for each receiver, and `check_shared` puts what is not `Late` at the start. `SET JX TI(JX) TO Q` would then be asked with the old JX, and miss `TI(new JX)` (SHS-191, 192). So `note_turn` of `when.rs` takes `Statement::Set` beside those with `is_asked`, and `changed_by_move` becomes `changed_before` and gives the receivers so far for `Move` and for `Set`. `is_asked` and `wanted` stay, so `check_turns` compares nothing for SET.
  - `receivers` of `shared.rs` gets `Point` (all of `to`) and `PointBy` (the pointer). `pairs` gives each `Late { first: None, second: n }`, with n = 0 where there is one receiver, and `check_shared` takes it back where nothing moves, as for a MOVE. `SetObject` is always asked at the start.
  - **A record of LINKAGE is where its register says, and `SET ADDRESS OF` changes that.** So three things tell where a receiver is: its own subscripts, the address of its record, and a subscript which lies in such a record.
    - Micro Focus finds all three at the turn, as item identification has them (FCD 2001, PDF pp. 416, 417 and 550): `SET ADDRESS OF NODE NEXT-P OF NODE TO Q` first moves NODE, and NEXT-P is then in the new one (SHS-208, 209); `SET ADDRESS OF NODE QE(K OF NODE) TO Q` takes K of the new one (SHS-222).
    - `on` in `check_shared` therefore has, for the receiver and for each place in its subscripts, also the register of its record: for `Area::Based(n)` `self.based[n].pointer`, for `Area::OuterBased(up, n)` that of the program around, as `register_for` finds both.
    - **IBM, not yet:** a receiver which one of these registers moves is found as it is today, at its turn, and its pair is dropped. By the page K is that of the first step (SHS-223), and for the address no page tells it (SHS-224, 225). A question about either place could stop a program which is right. One function, `is_moved(receiver, earlier)` in `shared.rs`, says so for both: an earlier receiver of the statement is the register of the record of the receiver, or of a place in its subscripts, by `area` and `address`. `check_shared` drops the pair where it is true, and `set_pointers` does not call `hold` for that receiver, not for another subscript of it either.
      - Without that `hold` would take K of the first step as soon as an unrelated receiver stands before: in `SET ADDRESS OF NODE Q9 QE(K OF NODE) TO Q` `held.rs::can_share` says of K OF NODE and Q9 that they may be one storage, as it does of each item of LINKAGE and another item. The program would show another result than today, and than the one without Q9 (SHS-226).

  **The engines.** Hidden numbers are operations which all three have. A late pair is new for two operations: whoever carries one out has to take it from `late_shares`, else it is left to the next MOVE.

  | | `Point` | `PointBy` |
  | --- | --- | --- |
  | interpreter, `pointers.rs` | `point`: takes `late_shares`, finds the address, then `shares_late(&mut late, n, None)` before each `put_address` | `point_by`: first of all, with 0 |
  | compiled, `emit.rs` | the same, before each `put_address` | the same |
  | Java, `pointers.rs` | `point_to`: `shares_late(n)` in the place of `look_late(n)`, which it calls itself | `point_by`: first of all, with 0 |

  - **Java besides:**
    - `statements.rs`, `compute`: the branch for one store without `with` does not ask today, and gets `shares_late(0)` before `assignment`.
    - `held.rs`: `holds` takes `setStatement`, so that `begin_part` and `declare_part` declare the hidden numbers before the pairs; the arm of `setStatement` in `statement_itself` passes by what `is_number_held` says.
    - `sent.rs`, `check_shared_in`: `is_changing` takes `Point` and `PointBy` too, and `is_several` lets `setStatement` pass as it does `moveStatement`. `begin_operation` sets `moving` for each operation of SET, so a late pair finds its own. Its first operand has held subscripts, so it can be found before the statement, as `check_shared_in` does.
    - `held.rs`, `begin_part`: a SET can send a hidden number itself, whose place the hidden numbers before it tell. So each one has its looks at bytes which may have no value, then its variable, and the first operation comes behind them (SHS-228). `numbers_sent` keeps the range of the item from which the number was taken, so the receivers get the code and the notes which that item gives them (SHS-229).
  - `keep_possible` stays. A pointer or an index which nothing gives away is no parameter, and a pointer in a node of a list is asked and runs (SHS-105). `SET ADDRESS OF NODE TO NEXT-P OF NODE` has no question: the register is storage of the program which no address leads to (SHS-196).
  - An operand which is not there drops the pair as everywhere (SHS-210).
  - **`check`** (`semantics/overlaps.rs`): `STATEMENTS` gets `setStatement`, and `shared` takes it in the arm of `inspectStatement`: `Read` against `Write`, `Update` and `ReadWrite`. The arm for all others pairs two receivers of `UP BY`, which are `Update`, with each other, and that is no pair (SHS-212).
    - `is_whole` leaves out what stands in ADDRESS OF, so also NM of ADDRESS OF PROGRAM, and items with a subscript.
    - The length of a pointer is not known for Micro Focus without P64, NOP64 or a platform. `check` says so and compares by the length which the layout has, as it does for STRING; the message is `uncertain` (SHS-084).
  - `lint` and the graph do not ask for the operands of a statement, and do not change. GnuCOBOL and the other dialects have no pairs (SHS-213).
- **`URR061=unguaranteed` runs the steps in the order of the program, each with what is in storage at that time.** For INSPECT of Micro Focus and IBM these are: read all operands; compare from the left, at each position all phrases in their order; add to the counters. So it shows 40 where GnuCOBOL shows 42, which is the order of phrase after phrase (SHS-088, 089). SET takes the sender once, and then changes each receiver (SHS-090, 211, 214). No result of a program which ran before changes at this level; it gets the warning, one line for the point at the end of the run, with the count (SHS-086 to 090).
- **SAME AREA is one storage for Micro Focus.** "The area being shared includes all storage areas assigned to the files specified" (HRLHLHPDF20A). The run has it so; the graph and `check` follow, and DFL-279 changes. That only one of the files may be open does not matter: the record of a closed file can still be named.
- **More pairs at run time were taken, not an analysis which proves that a parameter is no own item.** The question costs a comparison of two addresses. A proof over all programs comes with level 2 and may then drop pairs.
- **Ruled out: a flag "assume that they are apart"**, as `held.rs` has it. It is the guess behind SHS-014.
- **Ruled out for GnuCOBOL's INSPECT: to refuse where the counter can be the pattern.** The order is measured, and two parameters would be refused with it, or be guessed at.
- **Ruled out: refusing each `Maybe`.** Two parameters are the common case of a subprogram.

## 9. Refusals

| What | Where | Code |
| --- | --- | --- |
| Operands which share a byte, Micro Focus and IBM | at the start of the statement; for `Late` pairs at the turn of the receiver ("When a pair is asked", section 4) | URR061 |
| GnuCOBOL: a zoned number to characters of the same bytes | before the run only on `Always`; else at run time | none; not yet (SHS-040, 041) |
| GnuCOBOL: INSPECT TALLYING whose pattern or text depends on an earlier counter | refused by `held.rs` until slice 2, then done | none |
| GnuCOBOL: the same behind a phrase with LEADING | before the run on `Always`; else at run time | none; not yet (SHS-096, 097) |
| The address of the EIB in a pointer which another record has too | before the run | none (SHS-054) |

The message names both operands by their own names. The record of READ INTO has the name of the record, not of the item of INTO (SHS-022).

## 10. The question by relation and asker

Each cell has the rows which hold it. SHS rows are in the table of this page, the others in the table of their area.

| Relation | URR061 at run time | Held, or GC's order | `check` | Remarks and lint | Graph | Java's areas | Undefined contents |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Parts of one item | NUM-421 to 423, 431 to 433 | NUM-444, 445 | whole items only | one item, no question | DFL-072, 557 | CALLS-220, 579 | UKC-047, 054 |
| REDEFINES, a group and its items | NUM-420, 434, 574; SHS-080 to 082, 191 to 193, 198, 199, 201, 204 to 207, 216 to 219 | SHS-017, 040, 072 to 078, 094 to 096 | SHS-016, 024, 084 | SHS-029, 030 | DFL-065 | SHS-027 | SHS-038 |
| RENAMES | SHS-046 | as a group | SHS-046 | as a group | as a group | as a group | as a group |
| Subscripts and parts known only at run time | NUM-441, 442; SHS-191, 192, 203 to 207, 215 to 219 | SHS-044, 045 | never certain, not told | possibly, so not told | DFL-556, 557 | CALLS-579 | SHS-037, 038, 039 |
| Records of one FD | SHS-050, 051; FILES-520, 521 | as REDEFINES | SHS-024 | SHS-030 | as SAME RECORD AREA | CALLS-1042, 1043 | SHS-052, 054 |
| SAME RECORD AREA | SHS-028, 050; FILES-523 | as REDEFINES | SHS-025, 026, 028 | SHS-030 | DFL-016 | SHS-027; CALLS-405 | SHS-052 |
| SAME AREA | SHS-031, 034, 035, 245 | as REDEFINES; SHS-245 | SHS-034, 249, 250 | as SAME RECORD AREA | SHS-033, 248 | SHS-031, 032, 036 | as SAME RECORD AREA |
| EXTERNAL described again in a contained unit | SHS-243, 244 | SHS-241, 242, 245, 252 | only the run knows (SHS-246) | possibly, so not told | SHS-246 | SHS-241 to 245, 251, 252; a file: SHS-247 | as REDEFINES |
| GLOBAL, EXTERNAL and a parameter | SHS-010, 011, 013, 021 to 023 | as two parameters | only the run knows | possibly, so not told | DFL-402, 015, 261 | SHS-021 | as two parameters |
| Two parameters | SHS-015, 047, 048, 079, 194; CALLS-651 | SHS-014, 018, 020, 041 to 045, 049, 097 | only the run knows | possibly, so not told | DFL-489 to 493 | SHS-043 | SHS-052 |
| An own item which is given away | SHS-001, 002, 008, 066 to 070, 091, 195 | SHS-006 | only the run knows | the CALL is a use | SHS-056 | SHS-001 | SHS-052 |
| An address, SET ADDRESS OF | SHS-003 to 005, 012, 105, 196, 197, 208 to 210; CALLS-580 to 596 | SHS-006 | only the run knows | ADDRESS OF is a use | SHS-055; DFL-362 to 370 | CALLS-497 | SHS-053 |
| Storage of another call, a copy | SHS-007, 009 | never the same | never the same | never the same | DFL-491 | CALLS-138 | never the same |

**What a function of the user can change** ([mf-user-functions.md](mf-user-functions.md#what-an-argument-reaches-which-can-be-any-storage)) is one more asker. What it does for each relation was tried with `B + CHANGE (A)`, `ADD CHANGE (A) TO B` and `MOVE CHANGE (A) TO T (B)`; each is refused, by the root, the area, or as an item of LINKAGE:

| Relation | Rows |
| --- | --- |
| The same name, REDEFINES, a group and its item, RENAMES | MUF-278, 279, 442 |
| Records of one FD, SAME RECORD AREA, SAME AREA | MUF-439; given away: MUF-658 |
| EXTERNAL described again, a record or a file | MUF-439 |
| GLOBAL and its redefinition, EXTERNAL or GLOBAL and a parameter, two parameters, a parameter and its redefinition, an address | MUF-439 |
| A level 88: its item is asked | MUF-278 |
| A special register and an index | by name and number in the family: MUF-361, 369, 439; a register is a storage of each program, so a parameter which got it from the caller is another one (MUF-438) |
| FILE STATUS, a key, the item of DEPENDING ON | items as others: asked by their root; what a READ sets, `gets` of `shared.rs` |
| Records of an SD | as those of an FD (SHS-245); a program with SORT takes no function (MUF-284) |

Beside this stand partly overlapping pointers (SHS-019), bits (NUM-581, 582), LEADING without shared storage (SHS-098, 099), operands which control does not come to (SHS-058 to 065, 092, 093), and the point accepted (SHS-086 to 090). "Same start" has CALLS-1040 to 1046.

## 11. The other designs which ask

- **EVALUATE and operands which are evaluated once.** It holds an operand on `Always` and on `Maybe`, and asks URR061 about the original place of what is held: both as in sections 3 and 4. Its rule that two items of LINKAGE refuse nothing before the run is the first line of section 3.
  - Of the refusals of `held.rs` it removes one, that of a function which can have decimals. The one of GnuCOBOL's INSPECT TALLYING stays there, and goes with slice 2 of this page. That of a function after REPLACING, and those of GnuCOBOL's STRING, stay; `shares` in `held.rs` is then left for these.
  - It gives each operation of a MOVE a check of its own in Java. Slices 1 and 2 need that for arithmetic with several receivers, and slice 2 changes `add_tally` in `held.rs`. So both are written after it.
- **Forms of CALL and headers** ([calls](calls.md)). `is_same_storage` for UCA066 and UCA067 is `starts_together`. The records of one `Based` are one storage of level 1, and `by_pointer` and `find_pointed` are level 2. Parameters which redefine each other are one root of level 0, wherever the caller puts them.
- **Parts behind the end of a LINKAGE item** ([mf-linkage-parts](mf-linkage-parts.md)). `shared::bytes`, `Place::extent` and `extent` in Java become the one range with an open end. What its analysis calls the storage which a program gives away is "given away" of section 4. It builds `given.rs` for Micro Focus, and slice 1 widens it to all dialects; its remarks and marks stay with Micro Focus. "The other items of the same storage" is the root of level 0 with its bytes.

## 12. Slices

Each can be coded and tested alone. Wrong results come first.

| | What | Rows | Results which change |
| --- | --- | --- | --- |
| 1a | A pair with a place which is not there is dropped, in the three engines | SHS-058 to 065, 092, 093, 112 to 127 | programs which stopped run |
| 1b | What a program gives away: `reachable`, `given_storage`, `keep_possible`, and the areas of Java | SHS-001 to 013, 020, 055, 056, 059, 064, 066 to 071, 086, 087, 091, 092, 100 to 104, 106 to 111, 128 to 137 | programs which ran to the end stop with URR061 |
| 2a | INSPECT TALLYING of Micro Focus and IBM: the item, each pattern and each BEFORE/AFTER text with each counter, once per pair; IBM item against BEFORE/AFTER text | SHS-015, 016, 079, 088, 089, 151 to 163, 165 to 170 | the same; IBM stops where a BEFORE/AFTER text shares storage with the item |
| 2b1 | SET: the sender once, the receivers by format, and the pairs of Micro Focus and IBM, with `check` | SHS-019, 080 to 085, 090, 191 to 222, 227 | the same: programs which ran to the end stop with URR061; SET of several items gives the value of the beginning, but for GnuCOBOL |
| 2b2 | SET of IBM with a record whose address the same statement changes | SHS-223 to 226 | IBM: a subscript in such a record is that of the first step; a receiver in it stops with a point of its own |
| 3 | A place without an item has its storage in Java; the name of the record in READ INTO | SHS-021 to 023 | Java stops as `run` does; the text for MF |
| 2c1 | INSPECT, the search alone: what LEADING does behind another phrase, for TALLYING and REPLACING, in both runtimes | SHS-094, 095, 098, 099 | GnuCOBOL counts and replaces more, also without shared storage |
| 2c2 | INSPECT TALLYING of GnuCOBOL phrase by phrase | SHS-014, 017, 018, 072 to 078, 096, 097 | GnuCOBOL shows what cobc shows, or refuses |
| 5a | ACCEPT FROM ENVIRONMENT by the bytes, at run time | SHS-037 to 039 | programs which were refused run |
| 6a | The zoned MOVE of GnuCOBOL between items of one storage | SHS-040 to 042 | valid programs which were refused run |
| 4a | The root with SAME AREA, and one area for two descriptions of an EXTERNAL record; DFL-279 | SHS-031 to 036, 241 to 253; MUF-658 | [the table](#programs-which-run-today-and-change) |
| 4 | The rest of level 0: `count_items`, `room`, `overlaps.rs` | SHS-024 to 026, 028 | `check` and graph only |
| 5b | The pointer to the EIB, by the root of level 0 | SHS-054 | one more refusal for CICS |
| 6b | `held.rs`, `undefined.rs`, `hostfd.rs`, `taking.rs` on level 1, and the test which lists such functions | SHS-046 to 053, 057 | none |
| 7a | Level 2 in cobaltite-ir: the analysis of `sharing.rs` moves, with the same answers | SHS-043 | none |
| 7b | The askers of Java get three answers | SHS-027, 044, 045 | Java runs more programs |
| 8 | Remarks and DAT010 by bytes | SHS-029, 030 | more remarks, and fewer for level 66 |
| 9 | Bytes behind the first description in own data records of `run` and compiled programs, as Java has them: `cleared` fills as far as the longest description | SHS-150, SHS-171 to 190 | MF and RM/COBOL show the byte of `run.data-without-value` where they had X"00"; Java with `GC+MF`, `GC+ACU` and `GC+RM` shows X"00" where it had spaces |

- **Each line is one rule, a commit and a review of its own, in this order.** 1a comes before 1b: with more pairs, a program which passes an item to a CALL and has an operand without an address would stop, though it runs today (SHS-059, 064, 092). 2a, 2b1, 2c1, 3, 5a and 6a need no other line; 2b2 comes after 2b1; 2c2 comes after 2c1, as its rows show what LEADING counts.
- **Slices 1, 2 and 6 are written on a tree which has the operands that are evaluated once** (`held.rs`, the checks of Java by operation) **and the parts of LINKAGE items** (`given.rs`). 
- 4a needs nothing of the lines above it. 4, 5b, 6b and 8 need 4a, 7a needs 6b, 7b needs 7a.
- **What the lines before 4a leave as it is:** `given.rs` (`find`, `collect`, `reachable`, `gives_away`), `first_there`, `share_storage` and `of_storage` of `uses.rs`, and the graph. An analysis which follows storage that is given away can be built on them. It asks for the root of a storage by `first_there` alone, and gets SAME AREA with 4a.
- **Slice 2b1, in the same commit:**
  - Code, all by section 8: `crates/cobaltite-ir/src/statements.rs` (`set`, `set_to`), `pointers.rs` (`set_pointers`, `move_pointer`), `objects.rs` (`set_objects`), `held.rs`, `shared.rs` and `when.rs`; `pointers.rs` of the interpreter; `emit.rs` of cobaltite-llvm; `pointers.rs`, `sent.rs`, `held.rs` and `statements.rs` of cobaltite-java; `overlaps.rs` of cobaltite-semantics. It can be two commits: what is found once (SHS-215, 218, 220, 221), then the pairs.
  - Each row SHS-019, 080 to 083, 090, 191 to 211, 214 to 219, 221, 222, 226 and 227 becomes a case of `apps/cobaltite-cli/tests/shared_storage_cases.txt` for each dialect it names, with its program from `design/probes/shared-storage/`, in the three ways; SHS-213 for `GC`, SHS-220 for the dialects it names. SHS-084, 085 and 212 are cases of `crates/cobaltite-semantics/tests/uses.rs::operands_which_share_storage_hrlhlhdpf60ru031`, whose data get the items of the probes.
  - WHN-167 (`SET IA IB TO N(IA)`) of [evaluate-when](evaluate-when.md) shows `35` for all dialects today. It becomes `33` for Micro Focus, IBM and ISO 1985, as the value is that of the beginning, and stays `35` for GnuCOBOL. Its row and the table of section 4 there tell this already; the commit sets the row to `ok` and splits the program by dialect.
  - A unit test of `shared.rs` beside `only_storage_given_away_is_asked_for_hrlhlhdpf60ru031` counts no `Operation::Shares` for `SET IX TO 1`, `SET IX UP BY 1`, `SET IX TO IX`, `SET P TO ADDRESS OF W`, `SET P TO NULL`, `SET P TO P` and `SET ADDRESS OF P TO PT`, and one for a pointer to its redefinition, for both dialects. Another counts no hidden number for a SET with one receiver.
  - `docs/using/overlapping-operands.md` in en, zh and ja:
    - `SET` joins the list of statements which stop: of index-names and index data items, pointers, procedure-pointers and object references, also with the name after `ENTRY` or the number after `UP BY` or `DOWN BY` of a pointer in the storage of that pointer. It says of these two that the pages do not name them the sending item, so that the result is not clear.
    - The table of those which go on gets `SET P TO P`; `SET P TO ADDRESS OF X`; `SET P TO ADDRESS OF PROGRAM NM` (Micro Focus). The sentence on a receiver which an earlier one numbers names SET.
    - "Not yet" for IBM: where `SET ADDRESS OF NODE` has a later receiver in NODE, or one with a subscript in NODE, the later one is found in the record which NODE is then, and whether it shares storage with the sender is not asked. What to write: a SET of its own for `ADDRESS OF NODE`, before or after, as the program means it.
    - A section "When SET shares storage" at the end has four blocks: the program `TWO-NAMES` (guide-set.cbl), its message `not supported: SET with WHERE-IT-IS and WHERE-TO-GO, which share storage, as the manual calls the result undefined`, the program with an item of its own for WHERE-TO-GO (guide-set-remedy.cbl), which shows `ABCDEFGH`, and the command with `--unspecified URR061=unguaranteed`, with which the first one shows `ABCDEFGH` and a warning. It names who is affected: `REDEFINES`, one item given twice to a CALL, an address. `arithmetic_cases.rs::the_guide_on_overlapping_operands_hrlhlhdpf60ru031` runs the blocks for both dialects.
  - `docs/using/move-subscripts.md` in en, zh and ja: a section "`SET`" with the program of SHS-215 (stt.cbl, without the redefinition, whose bytes Hitachi does not tell): 2 with an earlier Cobaltite, 3 now, and 2 with GnuCOBOL; and what to write where the changed subscript is wanted, a SET for each receiver, which shows 2. `evaluate_when.rs::the_guide` runs it. The title and "Who is affected" name SET.
  - `docs/using/other-results.md` in en, zh and ja, two lines with links to that section:

    | Who is affected | An earlier Cobaltite | Now | What to do |
    | --- | --- | --- | --- |
    | IBM (Enterprise COBOL 6.4, PDF p. 470), ISO 1985 (ANSI X3.23-1985, VI-128), Micro Focus (HRLHLHPDFC03) and RM/COBOL (RM/COBOL 12, PDF pp. 195 and 423): `SET` of several index-names or index data items, or `UP BY`, where an earlier receiver changes the sender or its subscript, as `SET JX IX TO TI(JX)` | The later ones got what the changed subscript gave | All get the value of before the statement | One SET for each, where the changed one is wanted |
    | IBM: `SET` of several pointers; IBM and Micro Focus: of several object references, where an earlier one is in the storage of a subscript of a later one | The later one was found with the changed subscript | With the subscript of before the statement | The same |

  - `docs/unspecified-behaviour.md` in en, zh and ja: `SET` leaves the last sentence of URR061; ACCEPT, JSON and XML stay. The same in [move-arithmetic](move-arithmetic.md) and in the module comment of `overlaps.rs`. The texts of `run.toml` and `Unspecified.java` say "a statement which reads one operand and changes another one", which holds for SET as it is; the pages after `searched` get p. 468.
  - `docs/dialects/compatibility/execution.md`, row `MOVE`, `INITIALIZE`, `SET`, in the three languages: SET takes the sender once, but for GnuCOBOL, and finds the receivers by format.
  - The commit message: a line `Changed-results:` for each program which `results_of_run` names; WHN-167 is one. By a search of the programs of the tests none has a sender and a receiver of SET in one storage.
- Slices 2c1 and 2c2 change what says today that GnuCOBOL's INSPECT is refused:
  - [string-subscripts](string-subscripts.md): the row of INSPECT TALLYING under "Refusals", the limit on two parameters (which then holds for STRING alone), and the rows SSC-026 and INS-006;
  - `docs/using/string-subscripts.md`, in the three languages: the row of `INSPECT TALLYING` for `GC`, and "Two parameters are taken for two items";
  - `apps/cobaltite-cli/tests/string_subscripts.rs`: `storage_at_an_address_is_refused_as_cobc_3_2_finds_it_once`, and the test of INSPECT TALLYING whose programs `pattern` and `before` are refused for `GC`. They then show what cobc shows, measured anew. None of them has LEADING;
  - `docs/using/other-results.md`, in the three languages: what LEADING counts and replaces behind another phrase for `GC`, old and new (SHS-098, 099);
  - the commit message: a line `Changed-results:` for each program of the tests whose result LEADING changes, and the guide says it for `GC`.
- Slices 1 and 2 stop programs which run today. The guide on overlapping operands has to say so in the same commit, in the three languages, with an example: a recursive program which moves between its own item and the parameter that it gave itself, INSPECT with a counter and a pattern in one storage, and SET between two pointers of which one redefines the other. It also gets the order of INSPECT with the point accepted.
- Slice 2a, in the same commit: `docs/using/overlapping-operands.md` in en, zh and ja gets a section at the end with five identical blocks: the program `COUNTERS` (`TEXT-IN PIC X(8) VALUE "12131441"`, `COUNT-1 PIC 9 VALUE 0`, `COUNT-X REDEFINES COUNT-1 PIC X`, `COUNT-2 PIC 9 VALUE 0`, `INSPECT TEXT-IN TALLYING COUNT-1 FOR ALL "1" COUNT-2 FOR ALL COUNT-X`, `DISPLAY COUNT-1 COUNT-2`), the message block `not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined`, the remedy with `01 PATTERN-X PIC X VALUE "4".` and `COUNT-2 FOR ALL PATTERN-X`, the IBM-only program `IBM-BEFORE` (`SS PIC X(8) VALUE "12131441"`, `PP REDEFINES SS PIC X`, `CC PIC 9 VALUE 0`, `DD PIC 9 VALUE 0`, `INSPECT SS TALLYING CC FOR ALL "1" DD FOR CHARACTERS BEFORE PP`, `DISPLAY CC DD`) and its message block `not supported: INSPECT with PP and SS, which share storage, as the manual calls the result undefined`. COUNTERS: default stops with the message and shows nothing, `URR061=unguaranteed` warns and shows 40, the remedy shows 42. IBM-BEFORE: IBM default stops with its message, IBM `URR061=unguaranteed` warns and shows 40, Micro Focus shows 40 without a message. The text says who is affected (a pattern or BEFORE/AFTER text of one phrase with a counter of another; two counters are no pair; on IBM only a BEFORE/AFTER text with the item inspected, Enterprise COBOL 6.4 Language Reference, PDF p. 387) and the order at the accepted point (all operands are read first, the characters are compared from left with every phrase at each position in the order of the phrases, then the counters get their numbers; 40, not 42). `apps/cobaltite-cli/tests/arithmetic_cases.rs::the_guide_on_overlapping_operands_hrlhlhdpf60ru031` destructures the five new blocks and runs COUNTERS with both MF and IBM (default stops with its message, `URR061=unguaranteed` warns and shows 40, remedy shows 42) and IBM-BEFORE with both dialects (IBM stops by default and shows 40 with URR061=unguaranteed; MF shows 40 without a message). The programs of rows SHS-015, 016, 079, 088, 089, 151 to 163, 165 to 170 are in `design/probes/shared-storage/`; SHS-015, 016, 079, 088, 089, 151 to 163, 165 to 170 become cases of `apps/cobaltite-cli/tests/shared_storage_cases.txt` for `call_cases.rs::shared_storage_cases` (identifier-6/-7 of CONVERTING are already covered by NUM-569 and NUM-570 in `arithmetic_cases.txt`); the State line at the top names slice 2a with 1a and 1b.
- Slice 2a tells the rule in the three languages where it said one operand is read and another changed: `docs/using/overlapping-operands.md` title becomes "When two operands of a statement share storage (Micro Focus, IBM)" (zh: "两个操作数共用存储时（Micro Focus、IBM）"; ja: "2 つの作用対象が記憶域を共有するとき（Micro Focus、IBM）"), the opening and "Which programs stop" add that on IBM only `INSPECT TALLYING` also stops when the inspected item shares a byte with a text after `BEFORE` or `AFTER` (identifier-4), though neither is changed (Enterprise COBOL 6.4 Language Reference, PDF p. 387), and Micro Focus has no such rule for `TALLYING`; `docs/unspecified-behaviour.md` 1130 (and zh line 1130, ja line 1130) says "a statement which reads one operand and changes another one that shares storage with it; on IBM only, also `INSPECT TALLYING` whose inspected item shares storage with a text after `BEFORE` or `AFTER` (identifier-4), even though neither is changed (Enterprise COBOL 6.4 Language Reference, PDF p. 387)"; the same words go into `crates/cobaltite-semantics/src/ids.rs` 124 (STORAGE_SHARED) and the module comment of `crates/cobaltite-semantics/src/overlaps.rs`; `crates/cobaltite-rules/unspecified/run.toml` 188 (what = "...") and the generated `crates/cobaltite-java/src/Unspecified.java` URR061 texts get the same clause; `docs/using/json.md` (and zh/ja) `check.storage.shared` description; and the compatibility tables `docs/dialects/compatibility/README.md` row `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT` and `docs/dialects/compatibility/execution.md` row `STRING`, `UNSTRING`, `INSPECT` (and their zh/ja copies) name the IBM read-read pair of `INSPECT TALLYING` with p. 387. The tests of the messages compare the new texts (`crates/cobaltite-rules` unspecified tests, `apps/cobaltite-cli/tests/three_ways` or `call_cases` as they do today) and `docs 11/11`.

## 13. Known limits

- Compiled programs: a function in a subscript of an operand of a pair which fails itself ends the run when the pair is asked, also where the statement does not come to that operand (SHS-127).
- GnuCOBOL without shared storage: a phrase of INSPECT TALLYING behind LEADING can count otherwise than cobc 3.2 (`lead2.cbl`, `lea3.cbl`). This page changes only what LEADING itself counts.
- `SET` of several object references with URR061 accepted, where one of them overlaps the sender in part, gives the later ones what is in the sender then.
- IBM: `SET` with several receivers, one of which is ADDRESS OF a record of LINKAGE (SHS-223 to 226; slice 2b2). They run as today, each found at its turn, and nothing tells it:
  - `SET ADDRESS OF NODE NEXT-P OF NODE TO Q`: no page of IBM tells whether NEXT-P is in the record of before or of after. That becomes an unspecified point of its own, asked before anything changes, and only where a later receiver is in NODE and the two addresses differ; accepted, it is the one of its turn, as today.
  - `SET ADDRESS OF NODE QE(K OF NODE) TO Q`, also with further receivers between: K is that of the first step (Enterprise COBOL 6.4 Language Reference, PDF p. 95), today that of the new NODE (SHS-223, 226). `hold` has to get the registers too, and `is_moved` goes there.
  - With both settled the pairs which are dropped until then are asked at the place found.
  - Micro Focus is right today for both, by its turn (SHS-208, 209, 222, 227).
- `SET` with receivers of two formats, as an index-name and a pointer before `UP BY`, is in no format of the pages, and is not told. Each receiver goes by its own format.
- `SET` with RETURN-CODE where its size is not told (`return_code_untold`) goes by an item of the translation, so its sender is not compared with RETURN-CODE. They can be one storage only where a program gave RETURN-CODE to a CALL and got it back.
- A pair whose place is not there is dropped without a word. The use of the operand tells the place; that two operands *would* share storage is not told then.
- `check` tells an overlap with an operand which may not be there when the statement comes to it, as `uncertain`.
- Rows with `read` in the column of compiled programs were not run there yet: they take the pairs from the same IR, and ask with `cbl_shares`. Each slice runs its rows in the three ways.
- URR061 is asked for the operands of one statement. Two receivers which share storage and only get something are not told (NUM-426, 427).
- `check` compares whole items. Parts with literals could be compared by level 0; not yet, as the run tells them.
- A program which is not in the run (a library, another language) can do anything with what it gets. The graph says `unknown`.
