# The index of a project

## Purpose and limits

What `cobaltite export` and `cobaltite find` tell of the calls of a project, and what the desktop application and the language server take from the same index: which program a CALL goes to, in which file, and in which other program it is contained.

Cases: [cases/index.tsv](cases/index.tsv). What a user sees: [the guide](../docs/using/contained-calls.md) and [the compatibility page](../docs/dialects/compatibility/README.md). The graph of `analyze` has links of its own ([dataflow.md](dataflow.md)); both follow the same scope of names.

- For all dialects which have contained programs. Nothing is executed.
- Which programs an item can name is worked out in `texts.rs` and not here.

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-semantics/src/calls.rs`: `within`, `Linker::find` | The scope of the names of programs in one file (HRLHLHCLANU008, HRLHLHPDF804). The one place which knows it here |
| `crates/cobaltite-semantics/src/calls.rs`: `entry_name` | The name by which a CALL finds a program. The one place for it: `headers` and `index.rs` ask it |
| `crates/cobaltite-api/src/types.rs`: `ProgramEntry`, `CallEntry` | What the index keeps of a program and of a CALL |
| `crates/cobaltite-backend/src/index.rs` | Makes both for a file |
| `apps/cobaltite-cli/src/project.rs`, `index_cache.rs` | The tables, `find`, and the index kept between runs |
| `crates/cobaltite-project/src/workspace.rs`: `called_from` | The files which the desktop application runs with a program |
| `apps/cobaltite-lsp/src/lib.rs`, `analysis.rs`, `projects.rs` | Go to definition |
| `apps/cobaltite-gui/src/project.ts`, `inspector.ts`, `api.ts` | Definers, callers, go to definition |

## Data

- **`around`** of a program: the names of the programs around it, the outermost first; empty for a separate program. Around a method is its class (IDX-039). It is new in `ProgramEntry`; `is_nested` stays.
- **An ENTRY has `is_nested` and `around` of the program it is in**, as `Linker::find` reaches it where it reaches that program. INNER in OUTER with `ENTRY 'E1'`: E1 is nested, with OUTER around it, and not INNER. So OUTER reaches it and MAIN does not (IDX-045 to 050). An ENTRY of OUTER itself is separate, for a CALL in INNER too (IDX-051), and one in a method is reached by no CALL (IDX-052). `run` refuses an ENTRY in a contained program (HRLHLHPDF902); the index has it all the same.
- **The name of a program is `entry_name`**, everywhere: in `ProgramEntry`, `caller`, `around`, `caller_around`, and in the entry in `headers`, by which `Linker::find` goes. It is the literal after AS where that counts (`outside_name`), else the name in PROGRAM-ID; in capitals, without the spaces at its ends, as `run` takes it (`written_name` in `lower.rs`). `contained` has the name in the CALL, which is the same. `check` and the graph read `headers` too, so they find a program `"Inner "` as well (IDX-053).
- **`caller_around`** of a CALL: the same for the program with the CALL.
- **`contained`** of a CALL: for each of its names which goes to a contained program, the name and `around` of that program. A name which is not in it goes to a separate program or to none. A contained program is only ever reached from its own file, so the index of one file settles it.
- All three are `serde(default)`: an entry without them reads as one without contained programs. An index of an earlier version is made anew, as its key has the hash of the executable.
- `Local` of `within` gets **`found`**: for each of `names`, in their order, the entry of the file which it goes to, or `None`. `to` is what is in `found`. `index.rs` takes an entry only if its program has a parent.

A call of CICS is not in `within`, so `contained` is empty for it.

## Steps

1. `calls` of `index.rs` asks `within` once for the file (`Found`), and finds the `Local` of a CALL by its step.
2. For a name of a CALL, `target(call, name)` in `project.rs` gives **one** answer, which every table and every form of `find` takes:
   - the name is in `contained`: the file of the CALL, and `around`;
   - else the files with a separate program or an ENTRY of the name, and no `around`;
   - else no file.
3. The tables write it.

| Table | Columns |
| --- | --- |
| `calls.csv`, `find callers`, `find callees`, `find unresolved` | the nine before, then `within`, then `caller within` |
| `call-graph.csv` | the four before, then `within`, then `caller within`; a row for each different pair of programs, these two counted in |
| `external.csv` | as before; only the names for which `target` gives no file |
| `find path` | `step`, `program`, `file`, `line`, then `within` |

`within` is `OUTER`, or `OUTER/MID` for a program two levels down. It is empty for a separate program and where none is reached. **Its names are those of `entry_name`, and the ids of the graph are others:**

| Source | Here | Id in the graph |
| --- | --- | --- |
| INNER in `PROGRAM-ID. OUTER AS "XX"` | `XX/INNER` (IDX-054) | `program:OUTER/INNER` |
| method M1 of the class object, of the instances | `CLS/M1` for both (IDX-056) | `program:CLS/FACTORY/M1()`, `program:CLS/OBJECT/M1()` |

4. **`find path` goes from program to program and not from name to name.** A node is the name with `around` and, for a contained one, the file. A separate name is one node, whatever files have it. The calls of a node are those whose caller is it. A name for which `target` gives no file is a node of its own, `not found`, without calls: never the middle of a chain.
5. **An argument `A/B`** names the program B with exactly these programs around it: for INNER in MID in OUTER only `OUTER/MID/INNER`, not `OUTER/INNER` or `MID/INNER` (IDX-055). A name without `/` stands for each program of the name. **A name stands for the programs of the project which have it, contained ones too; only if there is none, for the program outside of the project.** So in `find path MAIN INNER`, where only OUTER contains INNER and MAIN calls `"INNER"`:
   - the CALL of MAIN reaches no program of the project, so it is no end of the chain. If nothing else leads there, there is none: the message and exit status 1.
   - if MAIN also calls OUTER, and OUTER its INNER, the chain is MAIN, OUTER, INNER with `within` OUTER. It is a chain of known calls, which is what the command is documented to give. `find path MAIN OUTER/INNER` has the same answer.
   - `find path MAIN EXT`, EXT in no file, ends with the call of EXT, as today.

   As today, letters do not count. A literal can give a program a name with a `/`: the whole argument is a name too, so `A/B` is each program named so and the B in A (IDX-042). `find copybooks` takes `A/B` too (IDX-038).
6. **The first row of a table tells whether a file is ours** (`Made::Table`). The rows of the versions before have to be known too, or `export` refuses the folder which it wrote yesterday. So `Made::Table` takes several rows, and `TABLES` has for `calls.csv` and `call-graph.csv` the row of the versions before beside the present one. **Each is the whole first row with its line end.** A table with the old columns and one more, as `owner`, is of somebody else and is refused.

## The desktop application and the language server

- `called_from`: a name of a CALL in `contained` needs no file. For any other, a file already taken counts only if it has a separate program or an ENTRY of the name.
- Language server: `called_at` gives the CALL and not only its name. A name in `contained` goes to that program of the document, by name and `around`; any other to the separate programs of the document, then of the project. `Analysis::programs` is asked with `from_outside` in both.
- Desktop: `definers(call, name)` and `callers(program)` go by `contained` and `around` in the same way. A list for a program tells `around` before its name if it has one.

## Decisions

- **`found` is empty and `known` is `yes` for a CALL of a program which it cannot reach.** `known` tells that the name is known, not that the program is there. `run` ends with "there is no program INNER". It is in `external.csv`, as any program which is not in the project.
- **`callee` keeps the name alone**, so that who reads the old columns goes on. Ruled out: `OUTER/INNER` there.
- **`caller within` is a column of its own**: `call-graph.csv` has no file and no line, so two callers of one name could not be told apart.
- **The rule is not written again.** It is in `Linker::find`, in `Scopes::reached` of the graph and in `cobaltite-runtime`. The index takes the first.

## Refusals

None of its own. `find path` without a chain ends with a message and exit status 1; a file which is not ours is refused before anything is written ([written files](../docs/using/written-files.md)).

## Known limits

- With `CASE` of Micro Focus the letters of a separate program are not looked at: `found` has the file of `"SUB"` for `CALL "sub"` (IDX-040). Not yet: the graph and `check` have it.
- GnuCOBOL finds a program only in the letters in which it is written, a contained one too (`run`: there is no program "inner"). `Linker::find` compares capitals, so `found` has the file (IDX-032): not yet.
- Two files which both have OUTER with INNER in it: both are `OUTER/INNER`. `calls.csv` and `find callers` tell them apart by `found` and `file`, and `find path` keeps them apart (IDX-044). `call-graph.csv` has no file, so their rows are one, with the calls of both; `find callers OUTER/INNER` and `find callees OUTER/INNER` give those of both (IDX-033, 034). Two separate programs of one name are taken together in the same way.
- An ENTRY is a name of its own in `find path`: no chain goes on through it, as its calls are those of its program (IDX-041).
- A class, a function and a prototype are in the list of programs, but a CALL finds none of them by its name: `headers` has no entry for them. The index does not tell them from a separate program, so `found` has their file, and the call is not in `external.csv` (IDX-057): not yet. For a function of Micro Focus `run` refuses the CALL, as no page settles it (UCA079).
- A method of the class object and one of the instances with the same name are one for `find` (IDX-056).
- `find table` and the column `programs` of the copybook tables have names only, not `around`.
