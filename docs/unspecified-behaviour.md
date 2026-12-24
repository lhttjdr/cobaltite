# Behaviour no manual settles

When the manuals, after a full search, do not settle what a program does, one module decides what Cobaltite does: refuse, or accept with a warning. The default is to refuse, as today.

- Status: the module is in place (ledger T0359): registry, resolver, `[unspecified]` and `--unspecified`, the diagnostics, `Unspecified.java`. Three points are registered to prove the path; no place of the back ends asks for one yet, so behaviour has not changed. The [area tasks](#implementation) move the places.
- Every place is listed in [unspecified-inventory.tsv](unspecified-inventory.tsv), with a proposed code.
- The search comes first. An item enters the registry only after the steps of [evidence.md](evidence.md) are done and recorded there.

Related: [evidence](evidence.md) · [json](json.md) · [lint](lint.md) · [semantic rules](semantic-rules.md)

## The three levels

Each point has one of three levels, set in `cobaltite.toml`; `refuse` is the default.

| Level | What happens | Diagnostic |
|---|---|---|
| `refuse` | nothing is executed, as today | error, with the code of the point |
| `measured` | the value measured on an allowed source is used | warning, naming the source and its version |
| `unguaranteed` | Cobaltite's own choice, recorded in the registry, is used | warning, saying that the behaviour is not guaranteed |

- `measured` with no allowed source for the dialect, or with no recorded value, still refuses. The message says which of the two it is.
- `unguaranteed` for a point without a recorded choice still refuses.
- Nothing is measured while a program runs. Values are measured beforehand, recorded in the registry and pinned by tests.

## Allowed measurement sources

Only these count; each applies to its own area only.

| Source | For | Notes |
|---|---|---|
| GnuCOBOL, `cobc` 3.2 | GC dialects | For GC a measured value is the evidence itself. A GC point stops being unspecified when it is measured: it becomes a rule with evidence `measured`, and leaves the registry. |
| Oracle Database Free | Pro*COBOL and PL/SQL: what the database answers | Not the precompiler or SQLLIB: Oracle Free has no Pro*COBOL. |
| IBM MQ developer queue manager, with its C client | MQI calls | Only what the queue manager and the client do. |

- The compilers and run-time systems of IBM, Micro Focus, Fujitsu and Hitachi are never a source.
- So for Micro Focus, IBM COBOL, CICS, DL/I, RM, Fujitsu and Hitachi points, `measured` refuses.

## Classes

Each entry carries a class, after the terms of the ISO COBOL standard.

- `undefined`: the manual or the standard says that the result is undefined, or that a program must not do it.
  - Division by zero without ON SIZE ERROR under the Micro Focus default directives.
  - The rest of the record area after a shorter record is read (IBM).
- `unspecified`: the standard leaves the choice to the implementor (ISO "unspecified" and "implementor-defined"), and the vendor's manual does not state its choice.
  - The rules of `ISO1985` with evidence `open`, and `run.remainder` of IBM.
- `unknown`: the manual neither forbids it nor leaves it open; it is silent, or its pages disagree.
  - Most points: "the API reference does not say what then" of CICS, methods of the Micro Focus class library.

The class appears in every diagnostic, and it can be addressed in the configuration. It does not change the default.

## What is not in the registry

These stay as they are and the policy does not touch them:

- What is not implemented yet, such as message handles of MQ. Implementing it is the fix.
- What the manual calls an error. It stays an error.
- What the user can give: the platform, the encoding of the source, the description of the input, `cics.tctua`.
- Rules of dialects that have not been researched yet, such as the run-time rules of Fujitsu and Hitachi. The search comes first.
- Statements the island parser did not recognise.

## The module

The module is `cobaltite_rules::unspecified`, a module of the existing crate, not a crate of its own.

- Thirteen crates depend on `cobaltite-rules` already, among them every back end: `cobaltite-ir`, `-interp`, `-runtime`, `-description`, `-java`, `-llvm`, `-native`, `-semantics`, `-project` and the command line. `cobaltite-cobol` and `cobaltite-parser` reach it through `cobaltite-grammars`.
- `cobaltite-plsql` adds the dependency. `cobaltite-rules` depends only on `cobaltite-core`, so there is no cycle.
- Measured values depend on the dialect and its version, as rule files do. The resolver needs `Rules`, which only this crate has. A crate of its own would need `cobaltite-rules` anyway, or would copy it.

### The registry

The registry is a set of TOML files, `crates/cobaltite-rules/unspecified/<area>.toml`, read with `include_str!` as the rule files are.

```toml
[UCI031]
name = "unspecified.cics.read-update-twice"
class = "unknown"
scope = "CICS"              # a dialect (MF, IBM, GC, ...) or a subsystem (CICS, SQL, MQ, ...)
what = "READ UPDATE of a record which the task has read for update already"
searched = "evidence.md#cics-read-update-twice"
values = ["invreq", "same-record"]

[UCI031.unguaranteed]
value = "invreq"
why = "the condition the page gives for a second READ UPDATE of another record"
```

A point with an allowed source also records what was measured, one table per source and version (an SQL point here; CICS has no allowed source):

```toml
[[USQ001.measured]]
source = "oracle-free"      # or "cobc", "ibm-mq"
version = "23.5"
value = "..."
test = "crates/cobaltite-interp/tests/sql/cases.rs::..."
```

- `values`: what the place that asks can take. The place reads the value with its own parser, as run rules do with `choice`.
- `searched` points to the search record in [evidence.md](evidence.md).
- A code is never reused. A point that goes away, for example because a manual was found, moves to a `retired` list with the reason.

### The resolver

One resolver turns the policy and the registry into a decision:

```rust
pub enum Class { Undefined, Unspecified, Unknown }
pub enum Level { Refuse, Measured, Unguaranteed }

pub struct Point { pub code: String, pub name: String, pub class: Class, /* ... */ }
pub struct Layer { pub default: Option<Level>, pub classes: BTreeMap<Class, Level>, pub rules: BTreeMap<String, Level> }
pub struct Policy { pub project: Layer, pub command: Layer }   // the command line wins

pub enum Decision<'r> {
    Refuse(Refusal),                                   // text with code, and what the user can set
    Accept { value: &'r str, notice: Notice },         // the notice has the level and the source
}

pub fn registry() -> &'static Registry;
impl Registry {
    pub fn decide(&self, code: &str, policy: &Policy) -> Decision<'_>;
}
```

- The policy travels in `Rules::unspecified`, so every place which has the rules can ask: `registry().decide("UCI031", &rules.unspecified)`. `cobaltite_project::rules_of` puts there the policy of the project for the file, and the command line adds `--unspecified`.
- A measurement counts when its source is allowed for the scope of the point. When several are recorded, they must agree; the notice names the last one. Otherwise `measured` refuses.
- Every back end asks `decide` and nothing else. No crate keeps its own switch for these points.
- `Refusal` keeps today's text and adds the code, and the levels the user could set, if the point has any.
- `Notice` goes to one sink per run unit. The command line turns it into the diagnostics below.

## Configuration

The policy is in `cobaltite.toml`, in an `[unspecified]` section, ordered as `[lint]` is.

```toml
[unspecified]
default = "refuse"                     # refuse | measured | unguaranteed
classes = { undefined = "refuse" }
rules = { UCI = "unguaranteed", UCI031 = "refuse", "unspecified.sql.lob-write-without-last" = "measured" }

[[override]]
files = "legacy/**"
unspecified = { rules = { UOO = "unguaranteed" } }
```

- The project: `[unspecified]`, then each `[[override]]` for the file; a later one replaces what an earlier one set for the same key. A point takes the level of its code or name, else of the longest prefix of its code, else of its class, else the default.
- The command line wins over the project. `--unspecified LEVEL` gives every point that level, whatever the project set, as for a strict run in CI with `--unspecified refuse`. `--unspecified KEY=LEVEL` sets a code, prefix, name or class, and wins over the level of the command line. It is for `check`, `run`, `test`, `ir`, `java` and `compile`.
- The policy of the project travels in `ParserSettings::unspecified`, and `cobaltite_project::rules_of` puts it into the rules, so the command line, the language server and the desktop application read it alike.
- `Config::parse` and `Project::new` refuse a policy with a mistake; the message of an `[[override]]` names its place and its files.
- A code, prefix, name, class or level that is not one is a mistake of `cobaltite.toml`: exit code 2, as for `[lint]`.
- A point found while running takes the policy of the source file of the statement that reaches it.
- `compile` and `java` resolve the policy when they translate, and record it in the result. Another policy needs another compilation.

## Codes

Codes are 3 letters and 3 digits, like the lint codes, and all start with `U`. No lint group starts with `U`, so the two never collide; a test keeps it so.

| Prefix | Area |
|---|---|
| `URR` | run-time rules of the rule files, undefined run-time results |
| `UAR` | arithmetic |
| `UDT` | data, statements, intrinsic functions |
| `UNC` | DBCS and national characters |
| `UFI` | files and SORT |
| `UCA` | CALL, ENTRY, program names |
| `UCB` | COPY and copybook search |
| `UDI` | directives, options, run-time configuration |
| `USC` | screens, ACCEPT and DISPLAY |
| `UXJ` | XML and JSON |
| `UOO` | the Micro Focus class library |
| `USQ` | EXEC SQL |
| `UPL` | the PL/SQL interpreter |
| `UMQ` | IBM MQ |
| `UCI` | CICS |
| `UDL` | DL/I |

Names are `unspecified.<area>.<name>`, as lint rules have `lint.<group>.<name>`.

## Registered points

The points in the registry now, with the levels that can accept them. A test keeps the rows equal to the registry.

| Code | Name | Class | Scope | Levels |
|---|---|---|---|---|
| `UDI006` | `unspecified.directives.dbspace-mixed-ebcdic` | undefined | MF | refuse |
| `UMQ001` | `unspecified.mq.mqlong-byte-order` | unknown | MQ | refuse |
| `URR035` | `unspecified.run.byte-order-mf` | unknown | MF | refuse, unguaranteed |
| `USQ001` | `unspecified.sql.lob-write-polling-not-ended` | unknown | SQL | refuse |
| `USQ002` | `unspecified.sql.lob-write-next-without-first` | unknown | SQL | refuse |
| `USQ003` | `unspecified.sql.lob-write-next-with-offset` | unknown | SQL | refuse |
| `USQ004` | `unspecified.sql.lob-allocated-changed` | unknown | SQL | refuse |
| `USQ005` | `unspecified.sql.lob-disable-buffering-unflushed` | unknown | SQL | refuse |
| `USQ006` | `unspecified.sql.bfile-opened-twice` | unknown | ORACLE | refuse |
| `USQ007` | `unspecified.sql.lob-opened-twice` | unknown | ORACLE | refuse |
| `USQ008` | `unspecified.sql.bfile-not-opened` | unknown | ORACLE | refuse |
| `USQ017` | `unspecified.sql.ora-01405-text` | unknown | SQL | refuse |
| `USQ027` | `unspecified.sql.returning-into-descriptor` | unknown | SQL | refuse |
| `USQ028` | `unspecified.sql.oraca-text-not-parsed` | unknown | SQL | refuse |
| `USQ029` | `unspecified.sql.db2-cursor-rows` | unknown | IBM | refuse |
| `USQ030` | `unspecified.sql.describe-name-too-long` | unknown | SQL | refuse |
| `USQ031` | `unspecified.sql.bind-variables-over-sqldnum` | unknown | SQL | refuse |
| `USQ032` | `unspecified.sql.sqlerrd-after-null-without-indicator` | undefined | SQL | refuse |
| `USQ033` | `unspecified.sql.openesql-picx-from-binary` | unknown | MF | refuse |
| `USQ034` | `unspecified.sql.block-after-ora-01405` | unknown | SQL | refuse |
| `USQ035` | `unspecified.sql.sqlerrd3-after-sql-02112` | undefined | SQL | refuse |
| `USQ037` | `unspecified.sql.set-descriptor-value-out-of-range` | unknown | SQL | refuse |
| `USQ038` | `unspecified.sql.returned-length-fixed-character` | undefined | SQL | refuse |
| `USQ039` | `unspecified.sql.ansi-type-cobol-datatype` | unknown | SQL | refuse |
| `USQ041` | `unspecified.sql.bind-variables-over-count` | unknown | SQL | refuse |
| `USQ043` | `unspecified.sql.describe-input-returning` | unknown | SQL | refuse |
| `USQ044` | `unspecified.sql.openesql-execute-immediate-for` | unknown | MF | refuse |
| `USQ046` | `unspecified.sql.openesql-fetch-previous` | unknown | MF | refuse |
| `USQ047` | `unspecified.sql.openesql-gen-hv-table-in-group` | unknown | MF | refuse |

- `UDI006`: HRCDRHCDIR2J of Visual COBOL calls the behaviour undefined. No level accepts it.
- `UMQ001`: the IBM MQ developer queue manager is an allowed source, but nothing is measured yet, so `measured` still refuses.
- `URR035`: the byte order of Micro Focus, the order of the machine (HRLHLHCLANU944). `unguaranteed` takes little-endian, which `MF-run.toml` assumes.

## Points of EXEC SQL

26 refusals of EXEC SQL that rest on a silent or undefined manual are points between `USQ001` and `USQ047` (ledger T0362); `USQ013` is retired. They are refused by default, and no level accepts one yet: none has values.

- The texts stay those of the place; the registry adds its text in brackets.
- Rust and Java decide alike. `cobaltite-ir` puts the levels which the policy of the source file gives the `USQ` points into each statement (`Sql::unspecified`). `cobaltite-description` (interpreter and compiled programs) and `CobolSql.java` ask the registry with them.
- Scopes: 18 `SQL` (the precompiler or SQLLIB decides, no source), 3 `ORACLE` (the database answers, measurable on Oracle Database Free), 4 `MF` (OpenESQL), 1 `IBM` (Db2).
- The search is in [evidence.md](evidence.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

Measurements still to make on Oracle Database Free. Each point first needs its `values`, and its place the code which takes them.

| Point | What to measure |
|---|---|
| `USQ006` | OPEN of a BFILE which its locator opened already: an error, and which, or none |
| `USQ007` | OPEN of an internal LOB which is open already: an error, and which, or none |
| `USQ008` | READ, LOAD FROM FILE or DESCRIBE of a BFILE which was not opened: an error, and which, or a value |

`USQ013` (RETURNING ... INTO of no row) is retired: no statement that Cobaltite takes reaches it (measured on Oracle Database Free 23ai, 2026-12-24, ledger T0362).

- UPDATE and DELETE of no row end with NOT FOUND, which comes first.
- Only MERGE returns no row without an error (`SQL%ROWCOUNT` 0, the variable after INTO unchanged), and the grammar does not take RETURNING of MERGE yet. The place now reports a defect of Cobaltite; MERGE ... RETURNING will need a new code.
- INSERT ... SELECT does not take RETURNING (ORA-03049); INSERT ... VALUES always returns its row.

Rows of the inventory without a code:

- The same point as another: `USQ009` to `USQ011` (`USQ001` to `USQ003` on the database), `USQ040` (`USQ039`), `USQ042` (`USQ038`), `USQ018` to `USQ020` (`USQ017`: the text of ORA-01405 for the releases 21, 22 to 25 and before 8.0.5, refused at the same place as that of 20).
- No point, as the user can give what is missing (the encoding or the description of the input), or a value is not known before: `USQ016`, `USQ021` to `USQ023`, `USQ036`, `USQ045`.
- No point, as it is a limit of Cobaltite: `USQ024` (Cobaltite sends and gets characters), `USQ026` (no setting for the code page of the client yet); `USQ025` is a label, not a refusal; `USQ049` is the user's decision of 2026-12-22.
- Not moved yet: `USQ014` and `USQ015` (CALL "SQLROWIDGET" is a CALL, which carries no policy), `USQ012` (a decoder without the statement), `USQ048` (the option COMP5, refused while the options are read), `USQ050` (COBSQL, in `cobaltite-semantics`).

## JSON

Points reach the JSON of `check`, `run` and `test` by one path.

- A point found before the run (lowering, options, copybooks) is a diagnostic of kind `unspecified`:

  ```json
  {"severity": "warning", "kind": "unspecified", "id": "UCI031", "name": "unspecified.cics.read-update-twice",
   "class": "unknown", "level": "unguaranteed", "source": null, "text": "...", "position": {...}}
  ```

  - With `refuse` it is an `error` and counts for exit code 1, as `run.program.not-executable` does today.
  - `source` is `{"name": "oracle-free", "version": "23.5"}` with `measured`.
- A point found while running is listed in the document of `run` as `"unspecified": [{"id", "name", "class", "level", "source", "count", "position"}]`, with the first position and how often it was reached.
- A refusal while running ends with `end: "error"`, and `failure` gets `"id"`.
- In text output a notice is one line on standard error at the end, after what the program wrote.
- `run.rules.assumed` stays until the run-time rules move onto the registry.
- `cobaltite_cli::unspecified` writes the diagnostic and the list, and [json.md](json.md) describes them. The ID of the diagnostic is the code of the point, as for lint, so `cobaltite_semantics::ids` does not list them.
- No place asks during a run yet, so the document of `run` does not have the list `unspecified` yet. It comes with the first such place.

## Tests

- The registry: codes unique and well formed, none reused, every entry with a class, a search record and its values; every code asked for in the code is in the registry, and every entry is asked for somewhere. The three points registered with the module are listed as not asked yet (`NOT_YET_ASKED` in `crates/cobaltite-rules/tests/unspecified.rs`); the list only shrinks.
- Every point: a test of `refuse`, and one of each level it offers, naming the code and the manual page.
- Measured values: a test that names the code, the source and its version. It runs against the source when it is there (`COBALTITE_COBC`, `COBALTITE_ORACLE`, the MQ queue manager of `tools/mq-qm.sh`) and checks the recorded value; without the source it checks that the recorded value is used.
- The table of codes in the docs is generated from the registry, and a test keeps them equal.

## Run-time rules without a value

The resolver replaces the stand-ins of `SELDOM_NEEDED` in `run.rs` of `cobaltite-rules`.

Today:

- `Run::for_programs` fills 20 rules that a dialect has no value for with stand-in values, and keeps their keys. `cobaltite-ir` refuses a program when it needs one of them (`needs`, "there is no rule for ...").
- A missing rule that is not among the 20, such as `run.arithmetic`, refuses every program of the dialect ("it is not known how ... executes programs").
- Some rules are read for more than their own subject. `is_limited` and `is_exact` of `run.arithmetic` also decide signs of parameters, national items of Micro Focus and functions: `environment.rs`, `lower.rs`, `operands.rs`, `national.rs` of `cobaltite-ir`, `calls.rs` of `cobaltite-runtime`, `lib.rs` of `cobaltite-interp`.

With the resolver:

- Each run-time rule has one code (`URR`), whatever the dialect. A dialect without a value for it is a registry point of that dialect.
- `RunRules` keeps a rule without a value as unknown, not as a stand-in. Its accessor takes the decision of the resolver: a value from a rule file, a measured value, the recorded choice (the stand-in of today, with its reason), or a refusal with the code.
- The fields of `RunRules` are read only through these accessors, so that a stand-in cannot be read without a decision. The compiler checks it: the fields are private.
- A rule read for something other than its own subject is a defect: that subject gets a rule of its own, or a point of its own. Then a missing `run.arithmetic` refuses only what needs arithmetic, not every program.

## The interpreter, Java and compiled programs

The three must do the same at every level.

- Points found before the run are decided in `cobaltite-ir` and the semantics, which all three share.
- Points found while running are decided in `cobaltite-runtime` and `cobaltite-description`, which the interpreter and compiled programs share.
- Java stays pure Java. `Unspecified.java` holds the decision of Rust at every point and level, with its text; `crates/cobaltite-java/tests/unspecified.rs` generates it (`COBALTITE_WRITE_UNSPECIFIED=1`), compares it with the file, and runs it with `java` to compare each decision with Rust.
- The translated program carries the resolved policy as a table (`Policy::resolved`), and asks `Unspecified.decide(code, level)` as the Rust code asks `decide`.
- The warnings and refusals have the same texts everywhere: one function in the module writes them, and `Unspecified.java` has them.
- Cross-check tests run each case at the three levels through the interpreter, Java and a compiled program, and compare output, end, failure and the `unspecified` list byte for byte.
- A back end that cannot do a chosen value refuses, with the code and the name of the back end.

## Inventory

[unspecified-inventory.tsv](unspecified-inventory.tsv) has 490 rows: places that refuse because a manual is silent or calls a result undefined, run-time rules without a value, and run-time rules accepted with evidence `open` or `assumed`.

- 448 were found in `crates/` by the phrases of refusal texts and filtered by hand; 4 are undefined run-time results; 21 are run-time rules without a value (the 20 stand-ins of `SELDOM_NEEDED` and the refusal of the whole run); 14 are accepted rules; 3 are MQ.
- Classes are first guesses: 43 `undefined`, 7 `unspecified`, 440 `unknown`.
- Codes are proposals. The registry task merges places that are one point, such as the same check in the interpreter and in compiled programs.

| Prefix | Rows | Classes | Measured source |
|---|---|---|---|
| `URR` | 39 | 4 undefined, 6 unspecified, 29 unknown | GC values for `ISO1985` only |
| `UAR` | 11 | 4 undefined, 7 unknown | none |
| `UDT` | 41 | 4 undefined, 37 unknown | 1 GnuCOBOL |
| `UNC` | 18 | 1 undefined, 17 unknown | none |
| `UFI` | 14 | 6 undefined, 8 unknown | none |
| `UCA` | 16 | 1 undefined, 1 unspecified, 14 unknown | none |
| `UCB` | 5 | 5 unknown | none |
| `UDI` | 58 | 5 undefined, 53 unknown | none |
| `USC` | 34 | 34 unknown | 14 GnuCOBOL |
| `UXJ` | 16 | 16 unknown | none |
| `UOO` | 130 | 14 undefined, 116 unknown | none |
| `USQ` | 50 | 4 undefined, 46 unknown | 47 perhaps Oracle Free, where the database answers |
| `UMQ` | 3 | 3 unknown | IBM MQ developer queue manager |
| `UCI` | 52 | 52 unknown | none |
| `UDL` | 3 | 3 unknown | none |

What the inventory shows:

- No point has a measured value yet.
- The 15 GnuCOBOL points can simply be measured. They then become rules and leave the registry.
- Of the 50 SQL points, those of Micro Focus OpenESQL have no source. Each Pro*COBOL point needs a check of whether the database or SQLLIB decides it; only the first can be measured.
- MQ: the byte order of an MQLONG field where the program declares no binary item, and the COBOL declaration of MQSD, which differs from the C one.
- PL/SQL: no point was found by the phrases. Its 136 refusals are what is not implemented yet. Its task checks them; Oracle Free is its source.

## Open questions

- Decided (2026-12-24): the 14 run-time rules executed today with evidence `open` or `assumed` join the registry, and are refused by default like every point. Tests and examples which need them set the level explicitly.
- Entries with a GnuCOBOL source: measuring them makes them rules, which is the existing rule of evidence. The registry keeps them only until they are measured.

## Implementation

Tasks, in this order. The first comes before all others; the area tasks can then run in parallel.

1. The module: registry format, loader, resolver, `Policy` from `cobaltite.toml` and `--unspecified`, the notice sink, diagnostics and the JSON fields, `Unspecified.java` with its generator, the registry tests, docs (json.md, this page). No point moves yet. Done (T0359).
2. The run-time rules: `SELDOM_NEEDED` goes, `RunRules` gets accessors that ask the resolver, and the rules read for other subjects are split.
3. One task per area moves its places onto the resolver: a registry entry, its search record, tests of each level, and the Java side.
   - Micro Focus and Pro*COBOL first: `UAR`, `UDI`, `USQ`, then `UOO`, `UXJ`, `USC`, `UNC`, `UDT`, `UFI`, `UCA`, `UCB`.
   - Then `UCI`, `UDL`, `UMQ`.
   - The GnuCOBOL points are measured with `cobc` and become rules instead.
