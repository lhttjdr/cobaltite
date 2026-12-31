# Behaviour no manual settles

## Purpose and limits

A manual can call a result undefined, leave a choice open, or be silent. After a full search such a place becomes a **point** with a code. One resolver decides what happens there, by a policy the user sets. So no part of Cobaltite guesses by itself, and none has its own switch.

Not a point, and not touched by the policy:

- what is not implemented yet: the fix is to implement it;
- what the manual calls an error: it stays one;
- what the user can give, such as the platform or the description of the input;
- what has not been searched yet.

How to set the policy, and the list of all points, is in [the docs](../docs/unspecified-behaviour.md). The places that refuse are listed in [the inventory](../docs/unspecified-inventory.tsv).

Cases of the module: [cases/unspecified-behaviour.tsv](cases/unspecified-behaviour.tsv). The cases of a single point belong to the table of its area.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-rules/unspecified/<area>.toml` | The points of an area and its retired codes | all |
| `crates/cobaltite-rules/src/unspecified.rs` | `Registry`, `Point`, `Policy`, `Layer`, `Decision`, `Refusal`, `Notice`; `decide`; the texts; the sink of notices | all |
| `crates/cobaltite-rules/src/run.rs` | `POINTS`: which run rule without a value has which point; `Run::for_programs` asks for them | run, compiled, Java |
| `crates/cobaltite-project/src/config.rs`, `lib.rs` | `[unspecified]` and `[[override]]`; `rules_of` puts the policy into the rules of each file | all commands with a project, language server, desktop |
| `apps/cobaltite-cli/src/main.rs` | `--unspecified`: `with_unspecified` | the command line |
| `apps/cobaltite-cli/src/unspecified.rs` | The diagnostics and the list of `run --json` | the command line |
| `crates/cobaltite-interp/src/unspecified.rs` | Takes the notices after each operation, with their position | run |
| `crates/cobaltite-native/src/described.rs` | Tells the notices when a compiled program ends | compiled |
| `crates/cobaltite-java/src/Unspecified.java` | A table of every decision of Rust, with its text. It is generated | Java |

## Data and states

### A point

| Field | Content |
| --- | --- |
| code | `U`, two letters of the area, three digits; never used again. A code that goes away moves to `[retired]` with the reason |
| `name` | `unspecified.<area>.<name>` |
| `class` | `undefined` (the manual says so), `unspecified` (left to the implementor, who does not tell), `unknown` (silent, or the pages disagree) |
| `scope` | a dialect or a subsystem; it decides which sources may be measured |
| `what`, `searched` | the phrase of the messages, and where the search is recorded |
| `values` | what the place that asks can take; empty if it can take none |
| `measured` | per source and version: the value and the test that holds it |
| `unguaranteed` | our choice, with why |

`SOURCES` lists the sources with their scopes: GnuCOBOL for GC, Oracle Database Free for ORACLE and PLSQL, the IBM MQ developer queue manager for MQ. A file that names a source for another scope cannot be read.

### The policy

`Policy` has two layers, `project` and `command`. Each has a default, levels by class, and levels by code or by the start of a code. A name is kept as its code.

The level of a point is the first of these that is set:

1. command line: the code, else the longest start of the code, else the class;
2. the default of the command line;
3. project: the same three;
4. the default of the project;
5. `refuse`.

So `--unspecified refuse` is strict whatever the project says.

The policy is in `Rules::unspecified`. Lowering copies it into each `Program`, and into each SQL statement as the levels of its points. A compiled program and a translated one carry it with them. Another policy needs another translation.

## Steps

### Asking

1. The place calls `registry().decide("CODE", policy)` with the code written out. The test of the registry finds the places by this text.
2. `decide` takes the level and looks for the value:
   - `refuse`: refused;
   - `measured`: the last measurement, if a source is allowed for the scope, one is recorded and all recorded ones agree;
   - `unguaranteed`: the recorded choice, if there is one.
3. Refused: the place gives its own text with that of the refusal behind it (`Refusal::with`). The text names the code, what was searched, why the asked level does not help, and which levels would.
4. Accepted: `noted()` puts the notice into the sink of the thread and gives the value. The place turns the text of the value into what it does.

A code that is not in the registry is a defect of Cobaltite. It is refused with a text that says so, and is an assertion in a debug build.

### When a point is decided

| Moment | Where | What a refusal does |
| --- | --- | --- |
| Reading and options | `cobaltite-grammars`, `cobaltite-parser`, `src/options` | the source is not lowered |
| Analysis and lowering | `cobaltite-semantics`, `cobaltite-ir`; run rules by `Rules::for_programs` | nothing is executed or translated |
| Running | `cobaltite-interp`, `-runtime`, `-description`, `-native`, `CobolSql.java` | the run ends at the statement |

As early as possible is better: before the run nothing has happened yet. A point is decided while running only if it depends on data; its policy is then that of the file of the statement, see [the policy at run time](policy-at-run-time.md).

### A run rule without a value

`Run::for_programs` asks for the point of each rule without a value. While it is refused, the rule is listed as unknown, and lowering refuses the program only if it needs the rule. The rule then has the first of the `values` as a stand-in, which only places may read where every value does the same.

### Telling the user

- **A refusal** travels as text, as the errors of the back ends have no field for it. `Registry::named_in` finds the point again by code, name and class at the start of the text. A code that is only mentioned is not taken for one.
- **A notice** waits in the sink of the thread, once for each code, with a count.
  - After each file, `run` and `java` tell those of reading, analysis and lowering as warnings.
  - While running, the interpreter takes them after each operation. `run --json` lists each point with its first position and its count.
  - A compiled program tells them when it ends, without a position.
  - The translated Java program tells them when it ends.

## Decisions

- **`refuse` is the default.** A result nobody guarantees must not be found by accident.
- **`measured` and `unguaranteed` are apart.** The first is a fact about a product of the same vendor, the second is only our choice. Accepting one does not accept the other.
- **Compilers of IBM, Micro Focus, Fujitsu and Hitachi are never a source** ([evidence](../docs/evidence/README.md)). So `measured` always refuses for their scopes.
- **Measurements that differ are refused**, as nothing tells which version the user has.
- **Nothing is measured while a program runs.** The value is in the registry, and a test holds it.
- **A measured GnuCOBOL value becomes a rule** with evidence `measured` where a rule can have it, as for GC a measurement is the evidence.
- **Java gets a generated table and not a second resolver**, so that decisions and texts cannot differ.
- **A module of `cobaltite-rules` and not a crate of its own**: every back end depends on that crate already, and the policy travels with the rules.

## Refusals

| What | Where |
| --- | --- |
| A level, code, start of a code, class or name that is not one | `cobaltite.toml` or `--unspecified`: exit code 2, before anything is read |
| `--unspecified` with a command that decides no points, such as `lint` | the command line: exit code 2 |
| A mistake in a file of the registry | the first question panics: a defect of Cobaltite, which the tests find |
| An accepted value a way cannot do | that way refuses, with the code |

## To add a point

1. Search, and record it in `docs/evidence/README.md`.
2. Write the point with the next free code of its area. Give it `values` only if the place can take them.
3. Ask for it with the code written out, and end with `.noted()` if it can be accepted.
4. Test the refusal at its place, and each level it offers.
5. Generate `Unspecified.java` anew (`COBALTITE_WRITE_UNSPECIFIED=1`, test `unspecified` of `cobaltite-java`).
6. Add the row to the table in the three languages of the docs, and to the inventory.

## Known limits

- The run rules that a dialect has with evidence `open` or `assumed` are used without asking, though no manual settles them; the byte order of Micro Focus (URR035) is one. Refusing them would refuse most programs of that dialect. The run names those which are assumed where a program uses them in a part which no page settles: `Program::unsettled` of `cobaltite-ir`, `Rules::assumed` and `report_assumed` of the command line.
- URR035 and UMQ001 are registered and asked for nowhere.
- `test --java` and `test --compiled` do not list accepted points in their JSON.
- UCA001 accepted: the program is not compiled (`argument` in `crates/cobaltite-llvm/src/emit.rs`). Its message gives as the reason that a compiled program cannot give the warning, but `exit` in `crates/cobaltite-native/src/described.rs` tells the notices of accepted points; what is missing is that `argument` takes the decision over.
