# Behaviour no manual settles

When the manuals, after a full search, do not settle what a program does, one module decides what Cobaltite does: refuse, or accept with a warning. The default is to refuse, but for a few points which say otherwise.

- Status: the module is in place: registry, resolver, `[unspecified]` and `--unspecified`, the diagnostics, `Unspecified.java`. The points are registered (see [Registered points](#registered-points)); the places that meet them ask the resolver. The [area tasks](#implementation) move the other places.
- Every place is listed in [unspecified-inventory.tsv](unspecified-inventory.tsv), with a proposed code.
- The search comes first. An item enters the registry only after the steps of [evidence.md](evidence/README.md) are done and recorded there.

Related: [evidence](evidence/README.md) · [json](using/json.md) · [lint](using/lint.md) · [semantic rules](execution/semantic-rules.md)

## The three levels

Each point has one of three levels, set in `cobaltite.toml`; `refuse` is the default, but for the points marked `(default)` at another level in [Registered points](#registered-points).

| Level | What happens | Diagnostic |
|---|---|---|
| `refuse` | nothing is executed, as today | error, with the code of the point |
| `measured` | the value measured on an allowed source is used | warning, naming the source and its version |
| `unguaranteed` | Cobaltite's own choice, recorded in the registry, is used | warning, saying that the behaviour is not guaranteed |

- `measured` with no allowed source for the dialect, or with no recorded value, still refuses. The message says which of the two it is.
- `unguaranteed` for a point without a recorded choice still refuses.
- A point whose default is `unguaranteed` goes on with its recorded choice and one warning after the run, as stopping there would stop usual programs which give what everybody expects. `refuse` stops it as any other: `--unspecified refuse`, `--unspecified CODE=refuse`, or the same in `cobaltite.toml`.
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
- Rules of dialects that have not been researched yet, such as the run-time rules of Fujitsu. The search comes first.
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
scope = "CICS"              # a dialect (MF, IBM, GC, ...) or a subsystem (CICS, SQL, MQ, ...); several with ", " between them
what = "READ UPDATE of a record which the task has read for update already"
searched = "docs/evidence/cics-mq.md#cics-and-dli-points-no-manual-settles: READ (dfhp4_read)"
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
- `searched` points to the search record in [evidence.md](evidence/README.md).
- `default = "unguaranteed"`: the level where neither the command line nor the project says anything. It needs a choice in `[….unguaranteed]`. Without the key it is `refuse`, which is not written.
- A code is never reused. A point that goes away, for example because a manual was found, moves to a `retired` list with the reason. If it had a name of its own, `retired-names` keeps that with the code, so a setting with either is told that it has to go.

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

- The project: `[unspecified]`, then each `[[override]]` for the file; a later one replaces what an earlier one set for the same key. A point takes the level of its code or name, else of the longest prefix of its code, else of its class, else the default of the project, else that of the point itself, which is `refuse` for nearly all. So `default = "refuse"` of the project also stops the points which go on by themselves.
- The command line wins over the project. `--unspecified LEVEL` gives every point that level, whatever the project set, as for a strict run in CI with `--unspecified refuse`. `--unspecified KEY=LEVEL` sets a code, prefix, name or class, and wins over the level of the command line. It is for `check`, `run`, `test`, `ir`, `java` and `compile`.
- The policy of the project travels in `ParserSettings::unspecified`, and `cobaltite_project::rules_of` puts it into the rules, so the command line, the language server and the desktop application read it alike.
- `Config::parse` and `Project::new` refuse a policy with a mistake; the message of an `[[override]]` names its place and its files.
- A code, prefix, name, class or level that is not one is a mistake of `cobaltite.toml`: exit code 2, as for `[lint]`.
- A point found while running takes the policy of the source file of the statement that reaches it, also in a called or nested program, a method or a declarative, and for an `EXTERNAL` file of several programs.
- A statement from a copybook takes the policy of the program that copies it: of an `[[override]]` for a copybook only `encoding` counts.
- What has no statement, the run-time configuration file and the command line of the run, takes the policy of the first program.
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
| `USR` | the text of a source: its lines |
| `USC` | screens, ACCEPT and DISPLAY |
| `UXJ` | XML and JSON |
| `UOO` | the Micro Focus class library |
| `USQ` | EXEC SQL |
| `UPL` | the PL/SQL interpreter |
| `UMQ` | IBM MQ |
| `UCI` | CICS |
| `UDL` | DL/I |
| `UTP` | Hitachi OpenTP1 |

Names are `unspecified.<area>.<name>`, as lint rules have `lint.<group>.<name>`.

## Registered points

The points in the registry now, with the levels that can accept them. A test keeps the rows equal to the registry.

| Code | Name | Class | Scope | Levels |
|---|---|---|---|---|
| `UAR001` | `unspecified.arithmetic.floating-items-mf` | unknown | MF | refuse, unguaranteed |
| `UAR002` | `unspecified.arithmetic.display-signed-or-decimal-literal-mf` | unknown | MF | refuse |
| `UAR003` | `unspecified.arithmetic.comp-2-decimal-sign-vax` | unknown | MF | refuse |
| `UAR004` | `unspecified.arithmetic.non-integer-exponent-mf` | unknown | MF | refuse |
| `UAR006` | `unspecified.arithmetic.remainder-fp-rounding` | unknown | MF | refuse |
| `UAR007` | `unspecified.arithmetic.not-on-size-error-checkdiv-acos` | unknown | MF | refuse |
| `UAR012` | `unspecified.arithmetic.approximate-functions-mf` | unknown | MF | refuse, unguaranteed |
| `UAR013` | `unspecified.arithmetic.digits-beyond-picture-mf` | unknown | MF | refuse, unguaranteed |
| `UAR014` | `unspecified.arithmetic.signed-or-spaced-literal-mf` | unknown | MF | refuse |
| `UAR015` | `unspecified.arithmetic.all-to-number-not-display-mf` | unknown | MF | refuse |
| `UAR016` | `unspecified.arithmetic.bitwise-signed-operand-mf` | unknown | MF | refuse |
| `UAR017` | `unspecified.arithmetic.bitwise-not-without-item-mf` | unknown | MF | refuse |
| `UAR018` | `unspecified.arithmetic.bitwise-decimals-mf` | unknown | MF | refuse |
| `UAR019` | `unspecified.arithmetic.unstring-size-of-number-mf` | unknown | MF | refuse |
| `UAR020` | `unspecified.arithmetic.unused-half-byte-mf` | undefined | MF | refuse, unguaranteed |
| `UAR021` | `unspecified.arithmetic.digits-of-eight-bytes-mf` | unknown | MF | refuse, unguaranteed |
| `UAR022` | `unspecified.arithmetic.negative-zero-edited-mf` | unknown | MF | refuse, unguaranteed |
| `UAR023` | `unspecified.arithmetic.position-ending-in-half-ibm` | unknown | IBM | refuse |
| `UAR024` | `unspecified.arithmetic.position-with-decimals-rm` | unknown | RM | refuse |
| `UAR025` | `unspecified.arithmetic.remainder-quotient-with-p-mf` | unknown | MF | refuse, unguaranteed |
| `UAR026` | `unspecified.arithmetic.remainder-quotient-with-p-ibm` | unknown | IBM | refuse, unguaranteed |
| `UAR027` | `unspecified.arithmetic.unused-half-byte` | undefined | IBM, RM, ISO | refuse, unguaranteed |
| `UCA001` | `unspecified.calls.omitted-parameter-passed-on-gc` | unknown | GC | refuse, measured |
| `UCA002` | `unspecified.calls.null-address-omitted-gc` | unknown | GC | refuse, measured |
| `UCA017` | `unspecified.calls.invoked-in-call-prototype-mf` | unknown | MF | refuse, unguaranteed |
| `UCA018` | `unspecified.calls.returning-in-one-program-1024-mf` | unknown | MF | refuse, unguaranteed |
| `UCA019` | `unspecified.calls.other-convention-in-called-program-mf` | undefined | MF | refuse |
| `UCA020` | `unspecified.calls.returning-address-1024-mf` | unknown | MF | refuse |
| `UCA021` | `unspecified.calls.run-time-system-1024-mf` | unknown | MF | refuse |
| `UCA022` | `unspecified.calls.returning-beyond-system-area-mf` | undefined | MF | refuse |
| `UCA030` | `unspecified.calls.prototype-mismatch-mf` | unknown | MF | refuse, unguaranteed |
| `UCA031` | `unspecified.calls.prototype-and-definition-differ-mf` | unknown | MF | refuse, unguaranteed |
| `UCA032` | `unspecified.calls.several-prototypes-of-a-name-mf` | unknown | MF | refuse, unguaranteed |
| `UCA033` | `unspecified.calls.prototype-after-a-program-mf` | unknown | MF | refuse, unguaranteed |
| `UCA034` | `unspecified.calls.prototype-parameter-class-mf` | unknown | MF | refuse, unguaranteed |
| `UCA035` | `unspecified.calls.prototype-numeric-literal-mf` | unknown | MF | refuse, unguaranteed |
| `UCA036` | `unspecified.calls.delimited-only-spaces-mf` | unknown | MF | refuse, unguaranteed |
| `UCA037` | `unspecified.calls.literal-of-a-program-prototype-mf` | unknown | MF | refuse, unguaranteed |
| `UCA040` | `unspecified.calls.returning-from-run-time-routine-mf` | undefined | MF | refuse, unguaranteed |
| `UCA041` | `unspecified.calls.status-of-run-not-comp-5-mf` | undefined | MF | refuse, unguaranteed |
| `UCA042` | `unspecified.calls.case-inside-double-byte-character-mf` | unknown | MF | refuse, unguaranteed |
| `UCA044` | `unspecified.calls.overlapping-arguments-of-routine-mf` | unknown | MF | refuse, unguaranteed |
| `UCA050` | `unspecified.calls.return-code-after-short-item-mf` | unknown | MF | refuse |
| `UCA051` | `unspecified.calls.status-of-read-over-the-end-mf` | unknown | MF | refuse, unguaranteed |
| `UCA053` | `unspecified.calls.number-of-failure-of-byte-stream-routine-mf` | unknown | MF | refuse, unguaranteed |
| `UCA054` | `unspecified.calls.write-behind-the-end-mf` | unknown | MF | refuse, unguaranteed |
| `UCA055` | `unspecified.calls.value-of-byte-stream-routine-mf` | undefined | MF | refuse |
| `UCA056` | `unspecified.calls.byte-stream-and-cobol-open-mf` | undefined | MF | refuse |
| `UCA057` | `unspecified.calls.number-of-failure-of-file-routine-mf` | unknown | MF | refuse, unguaranteed |
| `UCA058` | `unspecified.calls.number-of-other-failure-of-file-routine-mf` | unknown | MF | refuse |
| `UCA059` | `unspecified.calls.details-of-missing-file-mf` | unknown | MF | refuse, unguaranteed |
| `UCA060` | `unspecified.calls.file-for-which-routine-tells-nothing-mf` | undefined | MF | refuse |
| `UCA061` | `unspecified.calls.value-of-filename-routine-mf` | undefined | MF | refuse |
| `UCA062` | `unspecified.calls.split-of-file-in-root-mf` | unknown | MF | refuse, unguaranteed |
| `UCA063` | `unspecified.calls.split-with-separators-of-windows-mf` | unknown | MF | refuse, unguaranteed |
| `UCA064` | `unspecified.calls.join-with-path-of-one-letter-mf` | unknown | MF | refuse, unguaranteed |
| `UCA065` | `unspecified.calls.split-join-group-of-23-bytes-mf` | unknown | MF | refuse, unguaranteed |
| `UCA066` | `unspecified.calls.parameter-named-twice-mf` | unknown | MF | refuse, unguaranteed |
| `UCA067` | `unspecified.calls.parameter-beside-redefined-mf` | unknown | MF | refuse, unguaranteed |
| `UCA069` | `unspecified.calls.alloc-mem-of-no-bytes-mf` | unknown | MF | refuse, unguaranteed |
| `UCA070` | `unspecified.calls.alloc-mem-reserved-flag-mf` | undefined | MF | refuse, unguaranteed |
| `UCA071` | `unspecified.calls.alloc-mem-of-much-shared-memory-mf` | unknown | MF | refuse, unguaranteed |
| `UCA072` | `unspecified.calls.contents-of-allocated-memory-mf` | undefined | MF | refuse, unguaranteed |
| `UCA073` | `unspecified.calls.pointer-of-failed-alloc-mem-mf` | unknown | MF | refuse, unguaranteed |
| `UCA074` | `unspecified.calls.alloc-mem-pointer-below-level-01-mf` | undefined | MF | refuse, unguaranteed |
| `UCA075` | `unspecified.calls.free-mem-of-null-mf` | unknown | MF | refuse, unguaranteed |
| `UCA076` | `unspecified.calls.free-mem-of-other-address-mf` | undefined | MF | refuse |
| `UCA077` | `unspecified.calls.memory-of-ended-initial-program-mf` | unknown | MF | refuse, unguaranteed |
| `UCA078` | `unspecified.calls.address-beside-redefined-parameters` | unknown | MF, IBM | refuse, unguaranteed |
| `UCA079` | `unspecified.calls.call-of-a-user-function-mf` | unknown | MF | refuse |
| `UCA080` | `unspecified.calls.program-and-user-function-of-one-name-mf` | unknown | MF | refuse |
| `UCA081` | `unspecified.calls.user-function-without-a-result-mf` | unknown | MF | refuse, unguaranteed |
| `UCA082` | `unspecified.calls.unquoted-program-id-with-case-mf` | unknown | MF | refuse, unguaranteed |
| `UCA083` | `unspecified.calls.two-names-of-one-file-mf` | unknown | MF | refuse |
| `UCI001` | `unspecified.cics.bms-character-in-column-72` | unknown | CICS | refuse |
| `UCI002` | `unspecified.cics.bms-initial-cut-in-a-character` | unknown | CICS | refuse |
| `UCI003` | `unspecified.cics.utf16-odd-length` | unknown | CICS | refuse |
| `UCI004` | `unspecified.cics.utf16-byte-order-mark` | unknown | CICS | refuse |
| `UCI005` | `unspecified.cics.put-container-datatype-and-fromccsid-without-channel` | unknown | CICS | refuse |
| `UCI006` | `unspecified.cics.noconvert-with-ccsid-to-convert-into` | unknown | CICS | refuse |
| `UCI007` | `unspecified.cics.get-container-two-conditions` | unknown | CICS | refuse |
| `UCI009` | `unspecified.cics.byteoffset-and-lengerr` | unknown | CICS | refuse |
| `UCI010` | `unspecified.cics.condition-default-action` | unknown | CICS | refuse |
| `UCI013` | `unspecified.cics.document-symbol-without-value` | unknown | CICS | refuse |
| `UCI014` | `unspecified.cics.document-bookmark-top` | unknown | CICS | refuse |
| `UCI015` | `unspecified.cics.document-bookmark-twice` | unknown | CICS | refuse |
| `UCI016` | `unspecified.cics.document-overlay-of-bookmarks` | unknown | CICS | refuse |
| `UCI017` | `unspecified.cics.templaterr-offset` | unknown | CICS | refuse |
| `UCI018` | `unspecified.cics.symbol-list-without-equals-sign` | unknown | CICS | refuse |
| `UCI019` | `unspecified.cics.symbolerr-offset` | unknown | CICS | refuse |
| `UCI020` | `unspecified.cics.eib-field-in-started-task` | unknown | CICS | refuse |
| `UCI021` | `unspecified.cics.eib-field-not-known` | unknown | CICS | refuse |
| `UCI022` | `unspecified.cics.spool-class` | unknown | CICS | refuse |
| `UCI023` | `unspecified.cics.spool-second-report` | unknown | CICS | refuse |
| `UCI029` | `unspecified.cics.token-of-another-file` | unknown | CICS | refuse |
| `UCI030` | `unspecified.cics.browse-token-not-named` | unknown | CICS | refuse |
| `UCI031` | `unspecified.cics.read-update-twice` | unknown | CICS | refuse |
| `UCI032` | `unspecified.cics.write-relative-record-there` | unknown | CICS | refuse |
| `UCI033` | `unspecified.cics.rewrite-esds-length` | unknown | CICS | refuse |
| `UCI034` | `unspecified.cics.browse-update-twice` | unknown | CICS | refuse |
| `UCI035` | `unspecified.cics.retrieve-in-task-started-with-channel` | unknown | CICS | refuse |
| `UCI036` | `unspecified.cics.startcode-in-task-started-with-channel` | unknown | CICS | refuse |
| `UCI037` | `unspecified.cics.multipart-form` | unknown | CICS | refuse |
| `UCI039` | `unspecified.cics.http-header-twice` | unknown | CICS | refuse |
| `UCI040` | `unspecified.cics.user-protocol-extract` | unknown | CICS | refuse |
| `UCI041` | `unspecified.cics.url-not-ascii` | unknown | CICS | refuse |
| `UCI042` | `unspecified.cics.url-fragment` | unknown | CICS | refuse |
| `UCI043` | `unspecified.cics.url-without-path` | unknown | CICS | refuse |
| `UCI044` | `unspecified.cics.mediatype-without-content-type` | unknown | CICS | refuse |
| `UCI045` | `unspecified.cics.user-protocol-send` | unknown | CICS | refuse |
| `UCI046` | `unspecified.cics.send-without-chunking-during-chunks` | unknown | CICS | refuse |
| `UCI047` | `unspecified.cics.chunkend-without-chunk` | unknown | CICS | refuse |
| `UCI048` | `unspecified.cics.mediatype-not-ascii` | unknown | CICS | refuse |
| `UCI049` | `unspecified.cics.trailing-header` | unknown | CICS | refuse |
| `UCI050` | `unspecified.cics.header-after-eventual` | unknown | CICS | refuse |
| `UCI051` | `unspecified.cics.commarea-and-channel` | unknown | CICS | refuse |
| `UCI052` | `unspecified.cics.item-in-record-of-eib-address` | unknown | CICS | refuse |
| `UCI053` | `unspecified.cics.key-length-after-zero` | unknown | CICS | refuse |
| `UCI054` | `unspecified.cics.key-length-zero-with-equal` | undefined | CICS | refuse |
| `UCI056` | `unspecified.cics.browse-position-after-notfnd` | unknown | CICS | refuse |
| `UDI001` | `unspecified.directives.command-line-ebcdic` | unknown | MF | refuse |
| `UDI003` | `unspecified.directives.flag-lacks` | unknown | MF | refuse |
| `UDI004` | `unspecified.directives.noacu-after-acu` | unknown | MF | refuse |
| `UDI006` | `unspecified.directives.dbspace-mixed-ebcdic` | undefined | MF | refuse |
| `UDI007` | `unspecified.directives.dbcs-default-2x` | unknown | MF | refuse, unguaranteed |
| `UDI008` | `unspecified.directives.checkrefmod-failure-2x` | unknown | MF | refuse |
| `UDI009` | `unspecified.directives.numcheck-binary` | unknown | IBM | refuse |
| `UDI010` | `unspecified.directives.esqlversion-taken-back` | unknown | MF | refuse |
| `UDI011` | `unspecified.directives.concat-not-character` | unknown | MF | refuse |
| `UDI013` | `unspecified.directives.nosave-return-code` | unknown | MF | refuse |
| `UDI014` | `unspecified.directives.odoosvs` | unknown | MF | refuse |
| `UDI015` | `unspecified.directives.currency-sign-lower-case` | unknown | MF | refuse |
| `UDI016` | `unspecified.directives.comp-unpacked` | unknown | MF | refuse |
| `UDI017` | `unspecified.directives.fdclear-2` | unknown | MF | refuse |
| `UDI018` | `unspecified.directives.fdclear-3` | unknown | MF | refuse |
| `UDI019` | `unspecified.directives.rm-beep` | unknown | MF | refuse |
| `UDI020` | `unspecified.directives.cics-bll-cells` | unknown | MF | refuse |
| `UDI021` | `unspecified.directives.badsigns` | unknown | MF | refuse |
| `UDI022` | `unspecified.directives.call-adis-map-mcs` | unknown | MF | refuse |
| `UDI023` | `unspecified.directives.objlite` | unknown | MF | refuse |
| `UDI024` | `unspecified.directives.iso2000` | unknown | MF | refuse |
| `UDI025` | `unspecified.directives.oldstrsub` | unknown | MF | refuse |
| `UDI026` | `unspecified.directives.sysin` | unknown | MF | refuse |
| `UDI027` | `unspecified.directives.earlyrelease` | unknown | MF | refuse |
| `UDI028` | `unspecified.directives.rm-file-errors-plain` | unknown | MF | refuse |
| `UDI029` | `unspecified.directives.sorttype-syncsort` | unknown | MF | refuse |
| `UDI030` | `unspecified.directives.outdd` | unknown | MF | refuse, unguaranteed |
| `UDI031` | `unspecified.directives.oldcopy` | unknown | MF | refuse |
| `UDI032` | `unspecified.directives.cmpr2` | unknown | MF | refuse |
| `UDI033` | `unspecified.directives.de-edit` | unknown | MF | refuse |
| `UDI034` | `unspecified.directives.fastcall` | unknown | MF | refuse |
| `UDI035` | `unspecified.directives.initcall` | unknown | MF | refuse |
| `UDI036` | `unspecified.directives.initial-2` | undefined | MF | refuse |
| `UDI037` | `unspecified.directives.linkalias` | unknown | MF | refuse |
| `UDI038` | `unspecified.directives.litval-size-p64` | unknown | MF | refuse |
| `UDI039` | `unspecified.directives.oldreadinto` | unknown | MF | refuse |
| `UDI040` | `unspecified.directives.protect-linkage` | undefined | MF | refuse |
| `UDI059` | `unspecified.directives.cbl-process-mf` | unknown | MF | refuse |
| `UDI061` | `unspecified.directives.performtype-mvs` | unknown | MF | refuse |
| `UDI062` | `unspecified.directives.dbcs-without-level` | unknown | MF | refuse |
| `UDI063` | `unspecified.directives.ooctrl-minus-f` | unknown | MF | refuse |
| `UDI064` | `unspecified.directives.ooctrl-plus-g` | unknown | MF | refuse |
| `UDI065` | `unspecified.directives.dbspace-after-mixed` | unknown | MF | refuse |
| `UDI066` | `unspecified.directives.prexml-options` | unknown | MF | refuse |
| `UDI067` | `unspecified.directives.numproc` | unknown | MF | refuse |
| `UDI068` | `unspecified.directives.signfixup` | unknown | MF | refuse |
| `UDI069` | `unspecified.directives.basis-before-5` | unknown | MF | refuse, unguaranteed |
| `UDI070` | `unspecified.directives.mf-without-level` | unknown | MF | refuse, unguaranteed |
| `UDI071` | `unspecified.directives.initialize-pointers-level-14` | unknown | MF | refuse, unguaranteed |
| `UDI072` | `unspecified.directives.initialize-objects-up-to-level-11` | unknown | MF | refuse, unguaranteed |
| `UDI073` | `unspecified.directives.ssrange-2-before-3` | unknown | MF | refuse, unguaranteed |
| `UDI074` | `unspecified.directives.comp-6-3-before-2-2-update-2` | unknown | MF | refuse, unguaranteed |
| `UDI075` | `unspecified.directives.sticky-linkage-without-value` | unknown | MF | refuse |
| `UDI076` | `unspecified.directives.dispsign-compat-ascii-signs` | unknown | MF | refuse |
| `UDI077` | `unspecified.directives.dispsign-sep-trailing-separate` | unknown | MF | refuse |
| `UDI078` | `unspecified.directives.indd-end-of-file` | unknown | MF | refuse, unguaranteed |
| `UDI079` | `unspecified.directives.outdd-unended-line` | unknown | MF | refuse, unguaranteed |
| `UDI080` | `unspecified.directives.identifierlen-whole-program-name` | unknown | MF | refuse |
| `UDI081` | `unspecified.directives.acusync-boundary` | unknown | MF | refuse |
| `UDI082` | `unspecified.directives.current-date-long-year` | unknown | MF | refuse |
| `UDI083` | `unspecified.directives.binlit-numeric-size` | unknown | MF | refuse |
| `UDI084` | `unspecified.directives.native-ebcdic-place` | unknown | MF | refuse, unguaranteed |
| `UDL004` | `unspecified.dli.short-concatenated-key` | unknown | DLI | refuse |
| `UDL005` | `unspecified.dli.first-and-last-of-insert` | unknown | DLI | refuse |
| `UDT042` | `unspecified.data.parenthesized-nonnumeric-operand-mf` | undefined | MF | refuse, unguaranteed |
| `UDT043` | `unspecified.data.string-into-number-mf` | undefined | MF | refuse, unguaranteed |
| `UDT044` | `unspecified.data.operator-before-condition-name-gc` | unknown | GC | refuse, measured |
| `UDT045` | `unspecified.data.abbreviation-past-condition-name-gc` | unknown | GC | refuse, measured |
| `UDT046` | `unspecified.data.binary-bytes-fewer-than-picture-mf` | unknown | MF | refuse |
| `UDT047` | `unspecified.data.constant-offset-outside-linkage-mf` | unknown | MF | refuse |
| `UDT048` | `unspecified.data.constant-length-of-table-mf` | unknown | MF | refuse |
| `UDT049` | `unspecified.data.display-signed-comp-unpacked-mf` | unknown | MF | refuse |
| `UDT050` | `unspecified.data.sync-filler-in-group-rm` | unknown | RM | refuse |
| `UDT051` | `unspecified.data.sync-boundary-of-16-bytes-mf` | unknown | MF | refuse |
| `UDT052` | `unspecified.data.bit-table-occurrences-mf` | unknown | MF | refuse, unguaranteed |
| `UDT053` | `unspecified.data.sql-areas-comp5-procobol` | unknown | SQL | refuse, unguaranteed |
| `UDT054` | `unspecified.data.aligned-mf` | unknown | MF | refuse, unguaranteed |
| `UDT055` | `unspecified.data.bit-comparison-lengths-mf` | unknown | MF | refuse, unguaranteed |
| `UDT056` | `unspecified.data.bits-with-group-mf` | unknown | MF | refuse |
| `UDT057` | `unspecified.data.bits-by-type-mf` | unknown | MF | refuse |
| `UDT058` | `unspecified.data.private-same-name-mf` | unknown | MF | refuse, unguaranteed |
| `UDT059` | `unspecified.data.constant-logical-order-mf` | unknown | MF | refuse |
| `UDT060` | `unspecified.data.class-of-empty-group-mf` | unknown | MF | refuse |
| `UDT061` | `unspecified.data.set-zero-with-blanks-mf` | unknown | MF | refuse, unguaranteed |
| `UDT062` | `unspecified.data.control-literal-ebcdic-mf` | unknown | MF | refuse |
| `UDT064` | `unspecified.data.octal-literal-mf` | unknown | MF | refuse |
| `UDT065` | `unspecified.data.static-in-copies-mf` | unknown | MF | refuse, unguaranteed |
| `UDT066` | `unspecified.data.length-of-wide-currency-string-mf` | unknown | MF | refuse, unguaranteed |
| `UDT067` | `unspecified.data.wide-currency-sign-mf` | unknown | MF | refuse |
| `UDT068` | `unspecified.data.numeric-class-of-binary-mf` | unknown | MF | refuse, unguaranteed |
| `UDT070` | `unspecified.data.boolean-operand-lengths-mf` | unknown | MF | refuse, unguaranteed |
| `UDT071` | `unspecified.data.boolean-of-zero-mf` | unknown | MF | refuse, unguaranteed |
| `UDT072` | `unspecified.data.blank-when-zero-with-sign` | unknown | ISO | refuse |
| `UDT073` | `unspecified.data.address-of-constant-mf` | unknown | MF | refuse, unguaranteed |
| `UDT074` | `unspecified.data.redefines-past-linkage-record-mf` | unknown | MF | refuse, unguaranteed |
| `UDT075` | `unspecified.data.constant-of-group-type-mf` | unknown | MF | refuse, unguaranteed |
| `UDT076` | `unspecified.data.space-before-period-of-picture` | unknown | ISO, HI | refuse, unguaranteed |
| `UDT077` | `unspecified.data.constant-of-program-around-mf` | unknown | MF | refuse, unguaranteed |
| `UDT078` | `unspecified.data.display-comp-3-sign-mainframe-mf` | unknown | MF | refuse, unguaranteed |
| `UFI009` | `unspecified.files.rest-of-shorter-line` | unknown | MF | refuse, unguaranteed |
| `UFI015` | `unspecified.files.name-byte-separator-in-character` | unknown | MF | refuse |
| `UFI016` | `unspecified.files.assign-printer-letter-case` | unknown | MF | refuse, unguaranteed |
| `UFI017` | `unspecified.files.assign-printer-external-hyphen` | unknown | MF | refuse |
| `UFI018` | `unspecified.files.assign-printer-print-ext` | unknown | MF | refuse |
| `UFI019` | `unspecified.files.pipe-open-mode` | unknown | MF | refuse |
| `UFI020` | `unspecified.files.pipe-exit-status` | unknown | MF | refuse, unguaranteed |
| `UFI021` | `unspecified.files.two-way-pipe-end-marker` | unknown | MF | refuse, unguaranteed |
| `UFI022` | `unspecified.files.two-way-pipe-rewrite` | unknown | MF | refuse |
| `UFI023` | `unspecified.files.assign-printer-second` | unknown | MF | refuse, unguaranteed |
| `UFI024` | `unspecified.files.one-path-in-run-unit` | unknown | MF | refuse, unguaranteed |
| `UFI025` | `unspecified.files.output-with-sharing` | unknown | MF | refuse, unguaranteed |
| `UFI026` | `unspecified.files.assign-qualified-external` | unknown | MF | refuse |
| `UFI027` | `unspecified.files.assigned-word-only` | unknown | MF | refuse, unguaranteed |
| `UFI028` | `unspecified.files.sequential-change-of-deleted-record` | unknown | ISO | refuse, unguaranteed |
| `UFI029` | `unspecified.files.assign-console-with-name` | unknown | MF | refuse, unguaranteed |
| `UFI030` | `unspecified.files.sequential-change-of-deleted-record-gc` | unknown | GC | refuse, measured |
| `UFI032` | `unspecified.files.assigned-item-size` | unknown | MF | refuse, unguaranteed |
| `UFI033` | `unspecified.files.shared-without-lock-mode` | unknown | MF | refuse, unguaranteed |
| `UFI034` | `unspecified.files.ignore-lock-locks` | unknown | MF | refuse, unguaranteed |
| `UFI035` | `unspecified.files.lock-after-failed-operation` | unknown | MF | refuse, unguaranteed |
| `UFI036` | `unspecified.files.unlock-of-another-select` | unknown | MF | refuse, unguaranteed |
| `UFI037` | `unspecified.files.relative-key-of-locked-record` | unknown | MF | refuse, unguaranteed |
| `UFI038` | `unspecified.files.read-next-before-first-record` | unknown | MF | refuse, unguaranteed |
| `UFI039` | `unspecified.files.hostfd-file-not-open` | unknown | MF | refuse, unguaranteed |
| `UFI040` | `unspecified.files.hostfd-after-open` | unknown | MF | refuse, unguaranteed |
| `UFI041` | `unspecified.files.rest-of-area` | undefined | MF | refuse, unguaranteed |
| `UFI042` | `unspecified.files.line-sequential-advancing` | unknown | MF | refuse, unguaranteed |
| `UFI043` | `unspecified.files.sort-after-use` | unknown | MF | refuse, unguaranteed |
| `UFI044` | `unspecified.files.use-for-second-open` | unknown | MF | refuse, unguaranteed |
| `UFI045` | `unspecified.files.indexed-record-sizes` | unknown | MF | refuse, unguaranteed |
| `UFI046` | `unspecified.files.line-sequential-open-of-indexed` | unknown | MF | refuse, unguaranteed |
| `UFI047` | `unspecified.files.mf-indexed-file-gc` | unknown | GC | refuse |
| `UFI049` | `unspecified.files.sequential-open-of-mf-indexed-gc` | unknown | GC | refuse, measured |
| `UFI050` | `unspecified.files.idxformat-of-directive-and-handler` | unknown | MF | refuse, unguaranteed |
| `UFI051` | `unspecified.files.nokeycheck-and-handler` | unknown | MF | refuse, unguaranteed |
| `UFI052` | `unspecified.files.external-advancing-in-one-program` | unknown | MF | refuse, unguaranteed |
| `UFI053` | `unspecified.files.record-delimiter-organization` | unknown | MF | refuse, unguaranteed |
| `UFI054` | `unspecified.files.binary-sequential-with-advancing-directive` | unknown | MF | refuse, unguaranteed |
| `UFI055` | `unspecified.files.open-in-missing-folder` | unknown | MF | refuse, unguaranteed |
| `UFI056` | `unspecified.files.state-or-length` | unknown | ISO | refuse, unguaranteed |
| `UFI057` | `unspecified.files.sparse-key-value` | unknown | MF | refuse |
| `UFI058` | `unspecified.files.sparse-key-without-duplicates` | unknown | MF | refuse |
| `UFI060` | `unspecified.files.sort-stopped-at-its-end` | unknown | MF | refuse, unguaranteed |
| `UFI061` | `unspecified.files.status-without-rm-counterpart` | unknown | MF | refuse, unguaranteed |
| `UFI062` | `unspecified.files.line-sequential-with-interop-rm` | unknown | MF | refuse |
| `UFI064` | `unspecified.files.lock-and-another-select` | unknown | MF | refuse, unguaranteed |
| `UFI065` | `unspecified.files.start-size-out-of-range` | unknown | MF | refuse |
| `UFI066` | `unspecified.files.reversed-part-record` | unknown | MF | refuse |
| `UFI067` | `unspecified.files.rewrite-other-length` | unknown | MF | refuse, unguaranteed |
| `UFI069` | `unspecified.files.delete-file-open-elsewhere` | unknown | MF | refuse |
| `UMQ001` | `unspecified.mq.mqlong-byte-order` | unknown | MQ | refuse |
| `UNC019` | `unspecified.national.dbspace-later-set-level-88` | unknown | MF | refuse, unguaranteed |
| `UNC020` | `unspecified.national.length-of-dbcs-literal-mf` | unknown | MF | refuse, unguaranteed |
| `UOO001` | `unspecified.objects.sorted-before-resort` | undefined | MF | refuse |
| `UOO002` | `unspecified.objects.does-not-understand-parameters` | unknown | MF | refuse |
| `UOO003` | `unspecified.objects.does-not-understand-returning` | unknown | MF | refuse |
| `UOO004` | `unspecified.objects.method-twice-with-extensions` | unknown | MF | refuse |
| `UOO005` | `unspecified.objects.set-delegate-null` | unknown | MF | refuse |
| `UOO006` | `unspecified.objects.class-name-or-file-name` | unknown | MF | refuse |
| `UOO007` | `unspecified.objects.message-longer-than-30` | unknown | MF | refuse |
| `UOO008` | `unspecified.objects.get-parameter-beyond` | unknown | MF | refuse |
| `UOO009` | `unspecified.objects.entry-point-case` | unknown | MF | refuse |
| `UOO010` | `unspecified.objects.entry-callback-equal-callback` | unknown | MF | refuse |
| `UOO011` | `unspecified.objects.exception-handler-again` | unknown | MF | refuse |
| `UOO012` | `unspecified.objects.class-extension-procedure` | unknown | MF | refuse |
| `UOO026` | `unspecified.objects.array-element-not-stored` | unknown | MF | refuse |
| `UOO028` | `unspecified.objects.with-all-of-another-object` | unknown | MF | refuse |
| `UOO029` | `unspecified.objects.identity-of-intrinsic-data` | unknown | MF | refuse |
| `UOO030` | `unspecified.objects.association-key-moved` | unknown | MF | refuse |
| `UOO031` | `unspecified.objects.association-key-hash` | unknown | MF | refuse |
| `UOO033` | `unspecified.objects.with-do-of-values` | unknown | MF | refuse |
| `UOO036` | `unspecified.objects.undefined-contents` | undefined | MF | refuse |
| `UOO037` | `unspecified.objects.fold-not-ascii` | unknown | MF | refuse |
| `UOO038` | `unspecified.objects.internal-filename-quote` | unknown | MF | refuse |
| `UOO039` | `unspecified.objects.as-comp5-not-digits` | unknown | MF | refuse |
| `UOO040` | `unspecified.objects.spies` | unknown | MF | refuse |
| `UOO041` | `unspecified.objects.signal-handlers` | unknown | MF | refuse |
| `UOO042` | `unspecified.objects.disconnect-signal` | unknown | MF | refuse |
| `UOO043` | `unspecified.objects.signal-dependency-list` | unknown | MF | refuse |
| `UOO044` | `unspecified.objects.duplicates-not-ok` | unknown | MF | refuse |
| `UOO045` | `unspecified.objects.copy-contents` | unknown | MF | refuse |
| `UOO046` | `unspecified.objects.trace-level` | unknown | MF | refuse |
| `UOO047` | `unspecified.objects.order-of-classes` | unknown | MF | refuse |
| `UOO048` | `unspecified.objects.file-name-object` | unknown | MF | refuse |
| `UOO049` | `unspecified.objects.number-of-objects` | unknown | MF | refuse |
| `UOO050` | `unspecified.objects.handle-from-file-name` | unknown | MF | refuse |
| `UOO051` | `unspecified.objects.indexed-instance` | unknown | MF | refuse |
| `UOO052` | `unspecified.objects.what-didnt-i-understand` | undefined | MF | refuse |
| `UOO053` | `unspecified.objects.becomes-null` | unknown | MF | refuse |
| `UOO054` | `unspecified.objects.becomes-class` | unknown | MF | refuse |
| `UOO055` | `unspecified.objects.becomes-delegate` | unknown | MF | refuse |
| `UOO056` | `unspecified.objects.becomes-dependents` | unknown | MF | refuse |
| `UOO057` | `unspecified.objects.becomes-exception-handler` | unknown | MF | refuse |
| `UOO058` | `unspecified.objects.becomes-while-executing` | unknown | MF | refuse |
| `UOO059` | `unspecified.objects.nil-storing-objects` | unknown | MF | refuse |
| `UOO060` | `unspecified.objects.nil-base-methods` | unknown | MF | refuse |
| `UOO064` | `unspecified.objects.hash-beyond-nine-digits` | unknown | MF | refuse |
| `UOO065` | `unspecified.objects.byte-array-description` | unknown | MF | refuse |
| `UOO066` | `unspecified.objects.as-hex-not-hex` | unknown | MF | refuse |
| `UOO067` | `unspecified.objects.compatible-strings` | unknown | MF | refuse |
| `UOO068` | `unspecified.objects.position-from-0-or-1` | unknown | MF | refuse |
| `UOO069` | `unspecified.objects.value-with-size-beyond` | unknown | MF | refuse |
| `UOO070` | `unspecified.objects.at-into-larger` | unknown | MF | refuse |
| `UOO071` | `unspecified.objects.index-of-from` | unknown | MF | refuse |
| `UOO072` | `unspecified.objects.copy-from-to-range` | unknown | MF | refuse |
| `UOO073` | `unspecified.objects.filename-trailing-spaces` | unknown | MF | refuse |
| `UOO075` | `unspecified.objects.equal-other-class` | unknown | MF | refuse |
| `UOO077` | `unspecified.objects.association-template` | unknown | MF | refuse |
| `UOO078` | `unspecified.objects.system-dictionary-empty-key` | undefined | MF | refuse |
| `UOO079` | `unspecified.objects.symbol-trailing-space` | unknown | MF | refuse |
| `UOO080` | `unspecified.objects.bag-remove-missing` | unknown | MF | refuse |
| `UOO083` | `unspecified.objects.intrinsic-of-another-class` | unknown | MF | refuse |
| `UOO084` | `unspecified.objects.range-out-of-bounds` | unknown | MF | refuse |
| `UOO086` | `unspecified.objects.index-out-of-bounds` | unknown | MF | refuse |
| `UOO087` | `unspecified.objects.not-a-sequence` | unknown | MF | refuse |
| `UOO088` | `unspecified.objects.empty-sub-collection` | unknown | MF | refuse |
| `UOO093` | `unspecified.objects.overlapping-occurrences` | unknown | MF | refuse |
| `UOO099` | `unspecified.objects.compatible-template` | unknown | MF | refuse |
| `UOO101` | `unspecified.objects.empty-collection` | unknown | MF | refuse |
| `UOO105` | `unspecified.objects.grow-to-returning` | unknown | MF | refuse |
| `UOO108` | `unspecified.objects.growth` | unknown | MF | refuse |
| `UOO110` | `unspecified.objects.sorted-replace-all` | unknown | MF | refuse |
| `UOO114` | `unspecified.objects.minus-comparison` | unknown | MF | refuse |
| `UOO115` | `unspecified.objects.new-class-size` | unknown | MF | refuse |
| `UOO116` | `unspecified.objects.association-object-part` | unknown | MF | refuse |
| `UOO118` | `unspecified.objects.invoke-as-size` | unknown | MF | refuse |
| `UOO120` | `unspecified.objects.get-address` | unknown | MF | refuse |
| `UOO124` | `unspecified.objects.filename-wildcards` | unknown | MF | refuse |
| `UOO125` | `unspecified.objects.filename-unknown-file` | unknown | MF | refuse |
| `UOO126` | `unspecified.objects.filename-part` | unknown | MF | refuse |
| `UOO127` | `unspecified.objects.size-of-file` | unknown | MF | refuse |
| `UOO128` | `unspecified.objects.filename-class` | unknown | MF | refuse |
| `UOO129` | `unspecified.objects.filename-attributes` | unknown | MF | refuse |
| `UOO130` | `unspecified.objects.error-message-user` | unknown | MF | refuse |
| `UOO131` | `unspecified.objects.class-name-of-class-object` | unknown | MF | refuse |
| `UOO132` | `unspecified.objects.deep-copy-of-cobol-object` | unknown | MF | refuse |
| `UOO133` | `unspecified.objects.what-didnt-i-understand-case` | unknown | MF | refuse |
| `UOO134` | `unspecified.objects.copy-with-open-file` | unknown | MF | refuse, unguaranteed |
| `UPL001` | `unspecified.plsql.out-char-length` | unknown | ORACLE | refuse, measured |
| `UPL002` | `unspecified.plsql.into-after-exception` | undefined | ORACLE | refuse, measured |
| `UPL003` | `unspecified.plsql.call-not-found` | unknown | ORACLE | refuse, measured |
| `UPL004` | `unspecified.plsql.territory-formats` | unknown | ORACLE | refuse, measured |
| `UPL005` | `unspecified.plsql.using-in-out-host-variable` | unknown | ORACLE | refuse, measured, unguaranteed |
| `URR020` | `unspecified.run.sort-return-mf` | unknown | MF | refuse, unguaranteed |
| `URR035` | `unspecified.run.byte-order-mf` | unknown | MF | refuse, unguaranteed |
| `URR040` | `unspecified.run.accept-gc` | unknown | GC | refuse, unguaranteed |
| `URR041` | `unspecified.run.arithmetic-rm` | unknown | RM | refuse |
| `URR042` | `unspecified.run.program-names-rm` | unknown | RM | refuse |
| `URR043` | `unspecified.run.cobconfig-line-mf32` | unknown | MF | refuse |
| `URR044` | `unspecified.run.cobconfig-value-mf32` | unknown | MF | refuse |
| `URR045` | `unspecified.run.cobconfig-command-line-linkage-mf` | unknown | MF | refuse |
| `URR046` | `unspecified.run.cobconfig-entry-point-mapper-mf` | unknown | MF | refuse |
| `URR047` | `unspecified.run.cobconfig-duplicate-entry-point-mf` | unknown | MF | refuse |
| `URR048` | `unspecified.run.cobconfig-intra-process-locking-mf` | unknown | MF | refuse |
| `URR049` | `unspecified.run.cobconfig-strict-file-locking-mf` | unknown | MF | refuse |
| `URR050` | `unspecified.run.cobconfig-nul-quote-mf` | unknown | MF | refuse |
| `URR051` | `unspecified.run.cobconfig-arguments-are-initial-mf` | unknown | MF | refuse |
| `URR052` | `unspecified.run.cobconfig-screen-cols-mf` | unknown | MF | refuse |
| `URR053` | `unspecified.run.cobconfig-screen-lines-mf` | unknown | MF | refuse |
| `URR054` | `unspecified.run.isam-open-key-check-false-mf` | unknown | MF | refuse |
| `URR055` | `unspecified.run.nokeycheck-open-mf` | unknown | MF | refuse |
| `URR059` | `unspecified.run.initialize-depending-odoslide-mf` | unknown | MF | refuse, unguaranteed |
| `URR060` | `unspecified.run.occurs-count-below-first` | undefined | ISO | refuse, unguaranteed |
| `URR061` | `unspecified.run.overlapping-operands` | undefined | MF, IBM | refuse, unguaranteed |
| `URR065` | `unspecified.run.exhibit-unqualified-name-mf` | unknown | MF | refuse, unguaranteed |
| `URR066` | `unspecified.run.exhibit-subscripted-name-mf` | unknown | MF | refuse |
| `URR067` | `unspecified.run.exhibit-changed-after-cancel-mf` | unknown | MF | refuse, unguaranteed |
| `URR068` | `unspecified.run.string-delimiter-in-itself` | unknown | MF | refuse, unguaranteed |
| `URR069` | `unspecified.run.unbounded-receiver-mf` | unknown | MF | refuse, unguaranteed |
| `URR070` | `unspecified.run.display-numbers-hi` | unknown | HI | refuse, unguaranteed |
| `URR071` | `unspecified.run.sign-of-zero-hi` | unknown | HI | refuse, unguaranteed |
| `USC003` | `unspecified.screens.cursor-in-window` | unknown | MF | refuse |
| `USC004` | `unspecified.screens.before-time-other-key` | unknown | MF | refuse |
| `USC005` | `unspecified.screens.below-window` | unknown | MF | refuse |
| `USC015` | `unspecified.screens.space-with-size` | unknown | MF | refuse |
| `USC016` | `unspecified.screens.position-without-line` | unknown | MF | refuse |
| `USC017` | `unspecified.screens.position-without-column` | unknown | MF | refuse |
| `USC018` | `unspecified.screens.display-at-one-colour` | unknown | MF | refuse |
| `USC019` | `unspecified.screens.before-time-exception` | unknown | MF | refuse |
| `USC020` | `unspecified.screens.before-time-status` | unknown | MF | refuse |
| `USC021` | `unspecified.screens.ms-number-without-update` | unknown | MF | refuse |
| `USC022` | `unspecified.screens.nchar-conversion` | unknown | MF | refuse |
| `USC023` | `unspecified.screens.display-line-box` | unknown | MF | refuse |
| `USC024` | `unspecified.screens.boxed-shadow` | unknown | MF | refuse |
| `USC030` | `unspecified.screens.window-colour-reverse` | unknown | MF | refuse |
| `USC031` | `unspecified.screens.adis-buffer-other-field` | unknown | MF | refuse |
| `USC032` | `unspecified.screens.adis-buffer-earlier-accept` | unknown | MF | refuse |
| `USC033` | `unspecified.screens.adis-cleared-number` | unknown | MF | refuse |
| `USC034` | `unspecified.screens.adis-lengthened-number` | unknown | MF | refuse |
| `USC035` | `unspecified.screens.adis-left-of-point` | unknown | MF | refuse |
| `USC036` | `unspecified.screens.window-colour-underline-blink` | unknown | MF | refuse |
| `USC037` | `unspecified.screens.window-colour-white-background` | unknown | MF | refuse |
| `USC038` | `unspecified.screens.clear-after-window` | unknown | MF | refuse |
| `USC039` | `unspecified.screens.control-character` | unknown | MF | refuse |
| `USC040` | `unspecified.screens.cursor-in-no-field` | unknown | MF | refuse |
| `USC041` | `unspecified.screens.status-after-last-field` | unknown | MF | refuse |
| `USC042` | `unspecified.screens.window-without-position` | unknown | MF | refuse |
| `USC043` | `unspecified.screens.reversed-intensity` | unknown | MF | refuse |
| `USC044` | `unspecified.screens.window-past-edge` | unknown | MF | refuse |
| `USC045` | `unspecified.screens.close-earlier-window` | unknown | MF | refuse |
| `USC046` | `unspecified.screens.reversed-reverse-video` | unknown | MF | refuse |
| `USC047` | `unspecified.screens.accept-escape-sequences` | unknown | MF | refuse |
| `USC048` | `unspecified.screens.two-times` | unknown | MF | refuse |
| `USC049` | `unspecified.screens.time-out-status` | unknown | MF | refuse |
| `USC050` | `unspecified.screens.time-out-other-key` | unknown | MF | refuse |
| `USC051` | `unspecified.screens.group-bell-erase-blank-line` | unknown | MF | refuse, unguaranteed |
| `USC052` | `unspecified.screens.group-sign` | unknown | MF | refuse, unguaranteed |
| `USC053` | `unspecified.screens.end-with-prompt` | unknown | MF | refuse, unguaranteed (default) |
| `USC054` | `unspecified.screens.cursor-after-undo` | unknown | MF | refuse, unguaranteed (default) |
| `USQ001` | `unspecified.sql.lob-write-polling-not-ended` | unknown | SQL | refuse |
| `USQ002` | `unspecified.sql.lob-write-next-without-first` | unknown | SQL | refuse |
| `USQ003` | `unspecified.sql.lob-write-next-with-offset` | unknown | SQL | refuse |
| `USQ004` | `unspecified.sql.lob-allocated-changed` | unknown | SQL | refuse |
| `USQ005` | `unspecified.sql.lob-disable-buffering-unflushed` | unknown | SQL | refuse |
| `USQ006` | `unspecified.sql.bfile-opened-twice` | unknown | ORACLE | refuse, measured |
| `USQ007` | `unspecified.sql.lob-opened-twice` | unknown | ORACLE | refuse, measured |
| `USQ008` | `unspecified.sql.bfile-not-opened` | unknown | ORACLE | refuse, measured |
| `USQ017` | `unspecified.sql.ora-01405-text` | unknown | SQL | refuse |
| `USQ028` | `unspecified.sql.oraca-text-not-parsed` | unknown | SQL | refuse |
| `USQ029` | `unspecified.sql.db2-cursor-rows` | unknown | IBM | refuse |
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
| `USQ051` | `unspecified.sql.block-charf-longer` | unknown | ORACLE | refuse, measured |
| `USQ052` | `unspecified.sql.tab-in-sql-line` | unknown | SQL | refuse, unguaranteed |
| `USQ053` | `unspecified.sql.var-length-field-big-endian` | unknown | SQL | refuse |
| `USQ054` | `unspecified.sql.var-varying-group-shape` | unknown | SQL | refuse, unguaranteed |
| `USQ055` | `unspecified.sql.openesql-run-ends-in-transaction` | unknown | MF | refuse, unguaranteed |
| `USQ056` | `unspecified.sql.block-text-bind-cut` | unknown | ORACLE | refuse, measured |
| `USQ057` | `unspecified.sql.sqlerrd-reserved` | unknown | SQL | refuse, unguaranteed |
| `USQ058` | `unspecified.sql.openesql-connect-reset-in-transaction` | unknown | MF | refuse, unguaranteed |
| `USQ059` | `unspecified.sql.openesql-connection-error-text` | unknown | MF | refuse, unguaranteed |
| `USQ060` | `unspecified.sql.lob-read-only-written` | unknown | ORACLE | refuse, measured |
| `USQ061` | `unspecified.sql.lob-row-not-locked` | unknown | ORACLE | refuse, measured |
| `USQ062` | `unspecified.sql.lob-temporary-read-only-written` | unknown | ORACLE | refuse, measured |
| `USQ063` | `unspecified.sql.openesql-execute-of-a-query` | unknown | MF | refuse, unguaranteed |
| `USQ064` | `unspecified.sql.openesql-dynamic-text-not-allowed` | unknown | MF | refuse, unguaranteed |
| `USQ065` | `unspecified.sql.openesql-prepared-at-another-connection` | unknown | MF | refuse |
| `USQ067` | `unspecified.sql.statement-after-release` | unknown | SQL | refuse, unguaranteed |
| `USQ068` | `unspecified.sql.block-national-bind-cut` | unknown | ORACLE | refuse, measured |
| `USQ070` | `unspecified.sql.raw-shorter-than-fixed-raw` | unknown | SQL | refuse |
| `USQ071` | `unspecified.sql.ansi-get-raw-type-differs` | unknown | SQL | refuse |
| `USQ072` | `unspecified.sql.openesql-set-connection-unknown` | unknown | MF | refuse, unguaranteed |
| `USQ074` | `unspecified.sql.openesql-describe-type-open` | unknown | MF | refuse, unguaranteed |
| `USQ075` | `unspecified.sql.openesql-describe-datetime-default` | unknown | MF | refuse, unguaranteed |
| `USQ076` | `unspecified.sql.parse-error-offset` | unknown | SQL | refuse, unguaranteed |
| `USQ077` | `unspecified.sql.closed-cursor-statement` | unknown | SQL | refuse, unguaranteed |
| `USQ078` | `unspecified.sql.varraw-rest` | unknown | SQL | refuse |
| `USQ079` | `unspecified.sql.openesql-driver-option-choice` | unknown | MF | refuse, unguaranteed |
| `USQ080` | `unspecified.sql.ansi14-close-on-commit` | unknown | SQL | refuse, unguaranteed |
| `USQ081` | `unspecified.sql.openesql-cut-indicator` | unknown | MF | refuse |
| `USQ082` | `unspecified.sql.openesql-cut-characters` | unknown | MF | refuse |
| `USQ083` | `unspecified.sql.openesql-cut-message` | unknown | MF | refuse |
| `USQ084` | `unspecified.sql.openesql-cut-and-other-warning` | unknown | MF | refuse |
| `USQ086` | `unspecified.sql.openesql-select-into-tables-fewer-rows` | unknown | MF | refuse, unguaranteed |
| `USQ087` | `unspecified.sql.openesql-host-table-set-error` | unknown | MF | refuse |
| `USQ088` | `unspecified.sql.openesql-comp-1-out-of-range` | unknown | MF | refuse |
| `USQ089` | `unspecified.sql.openesql-fetch-tables-fewer-rows` | unknown | MF | refuse |
| `USQ090` | `unspecified.sql.openesql-open-host-tables` | unknown | MF | refuse |
| `USQ091` | `unspecified.sql.openesql-set-host-option` | unknown | MF | refuse |
| `USQ092` | `unspecified.sql.openesql-get-diagnostics` | unknown | MF | refuse |
| `USQ093` | `unspecified.sql.ansi-returned-octet-length-national` | unknown | SQL | refuse |
| `USQ094` | `unspecified.sql.openesql-diagnostics-message` | unknown | MF | refuse, unguaranteed |
| `USQ095` | `unspecified.sql.method4-indicator-not-2-bytes` | unknown | SQL | refuse, unguaranteed |
| `USQ096` | `unspecified.sql.block-varchar-short-length` | unknown | SQL | refuse, unguaranteed |
| `USQ097` | `unspecified.sql.integer-beyond-picture` | unknown | SQL | refuse, unguaranteed |
| `USQ098` | `unspecified.sql.openesql-set-option-scope` | unknown | MF | refuse, unguaranteed |
| `USQ099` | `unspecified.sql.openesql-set-option-default` | unknown | MF | refuse, unguaranteed |
| `USQ100` | `unspecified.sql.openesql-set-option-time-external` | unknown | MF | refuse |
| `USQ101` | `unspecified.sql.openesql-diagnostics-no-row` | unknown | MF | refuse, unguaranteed |
| `USQ102` | `unspecified.sql.openesql-client-given-twice` | unknown | MF | refuse |
| `USQ103` | `unspecified.sql.openesql-for-none` | unknown | MF | refuse, unguaranteed |
| `USQ110` | `unspecified.sql.openesql-level-49-bytes` | unknown | MF | refuse |
| `USQ111` | `unspecified.sql.openesql-init-later-start` | unknown | MF | refuse |
| `USQ112` | `unspecified.sql.openesql-call-result-set-without-cursor` | unknown | MF | refuse |
| `USQ113` | `unspecified.sql.openesql-level-49-unknown-parameter` | unknown | MF | refuse, unguaranteed |
| `USQ114` | `unspecified.sql.openesql-close-of-call-not-one-row` | unknown | MF | refuse |
| `USQ115` | `unspecified.sql.sqlwarn-in-doubt` | unknown | SQL | refuse, unguaranteed |
| `USQ116` | `unspecified.sql.fewer-columns-than-host-variables` | unknown | SQL | refuse |
| `USQ117` | `unspecified.sql.fetch-after-number-too-large` | unknown | SQL | refuse |
| `USQ118` | `unspecified.sql.sqlerrd3-after-failure` | undefined | SQL | refuse, unguaranteed |
| `USQ119` | `unspecified.sql.sqlerrd3-rows-not-told` | unknown | SQL | refuse, unguaranteed |
| `USQ120` | `unspecified.sql.compile-warning-of-other-statement` | unknown | ORACLE | refuse, measured |
| `USQ121` | `unspecified.sql.row-error-of-rows-fetched-ahead` | unknown | SQL | refuse, unguaranteed |
| `USQ122` | `unspecified.sql.data-definition-executed-again` | unknown | ORACLE | refuse, measured |
| `USQ123` | `unspecified.sql.using-of-another-number` | unknown | SQL | refuse |
| `USQ124` | `unspecified.sql.get-descriptor-above-max` | unknown | SQL | refuse, unguaranteed |
| `USQ125` | `unspecified.sql.host-variable-for-two-place-holders` | unknown | SQL | refuse, unguaranteed |
| `USQ126` | `unspecified.sql.prepared-at-another-connection` | unknown | ORACLE | refuse, unguaranteed |
| `USQ127` | `unspecified.sql.prepared-before-commit-mode-ansi` | unknown | ORACLE | refuse, unguaranteed |
| `USQ128` | `unspecified.sql.decimal-of-sqlda-with-more-decimals` | unknown | SQL | refuse, unguaranteed |
| `USQ129` | `unspecified.sql.prepared-executed-release-cursor` | unknown | ORACLE | refuse, unguaranteed |
| `USQ130` | `unspecified.sql.openesql-no-current-connection` | unknown | MF | refuse |
| `USQ131` | `unspecified.sql.openesql-prepared-before-disconnect` | unknown | MF | refuse |
| `USQ133` | `unspecified.sql.execute-of-a-query` | unknown | ORACLE | refuse, unguaranteed |
| `USQ134` | `unspecified.sql.execute-using-tables-and-items` | unknown | ORACLE | refuse, unguaranteed |
| `USQ135` | `unspecified.sql.openesql-record-fraction` | unknown | MF | refuse, unguaranteed |
| `USQ136` | `unspecified.sql.openesql-record-offset-minutes` | unknown | MF | refuse, unguaranteed |
| `USQ137` | `unspecified.sql.group-outside-select-and-insert` | unknown | ORACLE | refuse, unguaranteed |
| `USQ138` | `unspecified.sql.for-of-zero` | unknown | ORACLE | refuse, unguaranteed |
| `USQ139` | `unspecified.sql.one-indicator-table-for-a-table-of-groups` | unknown | ORACLE | refuse, unguaranteed |
| `USQ140` | `unspecified.sql.host-variable-goes-on-in-copy` | unknown | ORACLE | refuse, unguaranteed |
| `USQ141` | `unspecified.sql.comp5-of-entry-partly-in-copy` | unknown | ORACLE | refuse, unguaranteed |
| `USQ142` | `unspecified.sql.sqlda-order-of-bytes` | unknown | SQL | refuse, unguaranteed |
| `USQ143` | `unspecified.sql.openesql-sqlda-length` | unknown | MF | refuse, unguaranteed |
| `USQ144` | `unspecified.sql.cobsql-item-with-number-of-bytes` | unknown | SQL | refuse, unguaranteed |
| `USQ145` | `unspecified.sql.sqladr-length-with-number-of-bytes` | unknown | SQL | refuse, unguaranteed |
| `USQ160` | `unspecified.sql.describe-cut-name-length` | unknown | SQL | refuse, unguaranteed |
| `USQ161` | `unspecified.sql.describe-above-max-count` | unknown | SQL | refuse, unguaranteed |
| `USR001` | `unspecified.source.mixed-line-endings` | unknown | SOURCE | refuse, unguaranteed |
| `USR002` | `unspecified.source.mixed-line-endings-other` | unknown | SOURCE | refuse, unguaranteed |
| `USR003` | `unspecified.source.basis-relative-literal` | unknown | MF | refuse, unguaranteed |
| `USR004` | `unspecified.source.basis-text-name` | unknown | MF | refuse, unguaranteed |
| `USR005` | `unspecified.source.basis-number-not-in-subject` | unknown | MF | refuse, unguaranteed |
| `USR006` | `unspecified.source.basis-subject-out-of-order` | undefined | MF | refuse |
| `USR007` | `unspecified.source.basis-lines-before-edit` | unknown | MF | refuse, unguaranteed |
| `USR008` | `unspecified.source.basis-with-other-preprocessor` | unknown | MF | refuse, unguaranteed |
| `USR009` | `unspecified.source.basis-sequence-error` | unknown | MF | refuse |
| `USR010` | `unspecified.source.basis-without-statement` | unknown | MF | refuse, unguaranteed |
| `USR011` | `unspecified.source.second-else-of-if` | unknown | MF | refuse |
| `USR013` | `unspecified.source.replace-in-exec-sql` | unknown | SQL | refuse, unguaranteed |
| `USR014` | `unspecified.source.quotient-of-directive` | unknown | MF | refuse |
| `UTP001` | `unspecified.opentp1.call-before-open` | undefined | OPENTP1 | refuse |
| `UTP002` | `unspecified.opentp1.call-after-close` | undefined | OPENTP1 | refuse |
| `UTP003` | `unspecified.opentp1.transaction-without-attribute` | undefined | OPENTP1 | refuse |
| `UTP004` | `unspecified.opentp1.parameter-count` | unknown | OPENTP1 | refuse |
| `UTP005` | `unspecified.opentp1.parameter-too-short` | undefined | OPENTP1 | refuse |
| `UTP006` | `unspecified.opentp1.service-ends-run-unit` | undefined | OPENTP1 | refuse |
| `UTP007` | `unspecified.opentp1.service-calls-for-main-program` | undefined | OPENTP1 | refuse |
| `UTP008` | `unspecified.opentp1.service-program-form` | unknown | OPENTP1 | refuse |
| `UTP009` | `unspecified.opentp1.service-beyond-data-area` | undefined | OPENTP1 | refuse |
| `UTP010` | `unspecified.opentp1.service-answer-not-set` | unknown | OPENTP1 | refuse |
| `UTP011` | `unspecified.opentp1.transaction-left-open` | unknown | OPENTP1 | refuse |
| `UTP012` | `unspecified.opentp1.file-name-and-descriptor` | unknown | OPENTP1 | refuse |
| `UTP013` | `unspecified.opentp1.file-item-value` | unknown | OPENTP1 | refuse |
| `UTP015` | `unspecified.opentp1.dam-update-block-count` | unknown | OPENTP1 | refuse |
| `UTP017` | `unspecified.opentp1.read-of-uncommitted` | undefined | OPENTP1 | refuse |
| `UTP018` | `unspecified.opentp1.tam-hash-order` | unknown | OPENTP1 | refuse, unguaranteed |
| `UTP019` | `unspecified.opentp1.tam-request-code-for-table` | unknown | OPENTP1 | refuse |
| `UTP020` | `unspecified.opentp1.tam-full-after-delete` | unknown | OPENTP1 | refuse |
| `UTP021` | `unspecified.opentp1.tam-rpc-not-synchronous` | undefined | OPENTP1 | refuse |
| `UTP022` | `unspecified.opentp1.files-after-branch-rollback` | unknown | OPENTP1 | refuse |
| `UTP023` | `unspecified.opentp1.tam-tree-key-order` | unknown | OPENTP1 | refuse |
| `UTP024` | `unspecified.opentp1.tx-with-cbldctrn` | undefined | OPENTP1 | refuse |
| `UTP025` | `unspecified.opentp1.txopen-in-transaction` | unknown | OPENTP1 | refuse |
| `UTP026` | `unspecified.opentp1.octet-without-length` | undefined | OPENTP1 | refuse |
| `UTP027` | `unspecified.opentp1.xatmi-service-call-in-rpc-service` | unknown | OPENTP1 | refuse |
| `UTP028` | `unspecified.opentp1.tpreturn-not-last` | undefined | OPENTP1 | refuse |
| `UTP029` | `unspecified.opentp1.tpnochange-other-reply` | unknown | OPENTP1 | refuse |
| `UTP030` | `unspecified.opentp1.mcf-order` | unknown | OPENTP1 | refuse |
| `UTP031` | `unspecified.opentp1.mcf-item-value` | unknown | OPENTP1 | refuse |
| `UTP032` | `unspecified.opentp1.txbegin-in-mhp` | unknown | OPENTP1 | refuse, unguaranteed |
| `UTP033` | `unspecified.opentp1.txinform-other-branch-rolls-back` | unknown | OPENTP1 | refuse |
| `UTP034` | `unspecified.opentp1.transaction-control-below-mhp` | unknown | OPENTP1 | refuse, unguaranteed |
| `UXJ001` | `unspecified.markup.xml-references-mf` | unknown | MF | refuse |
| `UXJ002` | `unspecified.markup.table-without-occurrences-mf` | unknown | MF | refuse |
| `UXJ003` | `unspecified.markup.xml-illegal-characters-mf` | unknown | MF | refuse |
| `UXJ004` | `unspecified.markup.xml-empty-element-mf` | unknown | MF | refuse |
| `UXJ005` | `unspecified.markup.xml-not-well-formed-ibm` | unknown | IBM | refuse |
| `UXJ006` | `unspecified.markup.json-parse-ibm` | unknown | IBM | refuse |
| `UXJ008` | `unspecified.markup.xml-declaration-mf` | unknown | MF | refuse |
| `UXJ009` | `unspecified.markup.namespace-and-attributes-ibm` | unknown | IBM | refuse |
| `UXJ010` | `unspecified.markup.xml-decimal-comma-ibm` | unknown | IBM | refuse |
| `UXJ011` | `unspecified.markup.suppress-and-json-status-ibm` | unknown | IBM | refuse |
| `UXJ012` | `unspecified.markup.group-without-name-ibm` | unknown | IBM | refuse |
| `UXJ013` | `unspecified.markup.names-starting-with-xml-mf` | unknown | MF | refuse |
| `UXJ014` | `unspecified.markup.suppress-numeric-index-ibm` | unknown | IBM | refuse |
| `UXJ015` | `unspecified.markup.json-suppress-twice-ibm` | unknown | IBM | refuse |
| `UXJ016` | `unspecified.markup.floating-point-mf` | unknown | MF | refuse |
| `UXJ017` | `unspecified.markup.namespace-and-attributes-mf` | unknown | MF | refuse |
| `UXJ018` | `unspecified.markup.group-without-name-mf` | unknown | MF | refuse |
| `UXJ019` | `unspecified.markup.suppress-numeric-index-mf` | unknown | MF | refuse |
| `UXJ020` | `unspecified.markup.json-suppress-twice-mf` | unknown | MF | refuse |
| `UXJ021` | `unspecified.markup.json-nopreservecase-mf` | unknown | MF | refuse |
| `UXJ022` | `unspecified.markup.names-other-than-ascii-mf` | unknown | MF | refuse |
| `UXJ023` | `unspecified.markup.xml-not-well-formed-mf` | unknown | MF | refuse |
| `UXJ024` | `unspecified.markup.json-parse-mf` | unknown | MF | refuse |
| `UXJ025` | `unspecified.markup.characters-other-than-ascii-mf` | unknown | MF | refuse |
| `UXJ027` | `unspecified.markup.json-text-after-value-mf` | unknown | MF | refuse |
| `UXJ028` | `unspecified.markup.xml-undeclared-prefix-mf` | unknown | MF | refuse |
| `UXJ029` | `unspecified.markup.json-parse-characters-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ030` | `unspecified.markup.json-parse-detail-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ032` | `unspecified.markup.json-status-after-null-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ033` | `unspecified.markup.json-status-after-null-ibm` | unknown | IBM | refuse, unguaranteed |
| `UXJ034` | `unspecified.markup.json-short-array-and-indicating-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ035` | `unspecified.markup.json-short-array-and-indicating-ibm` | unknown | IBM | refuse, unguaranteed |
| `UXJ036` | `unspecified.markup.json-parse-null-phrases-against-each-other-mf` | unknown | MF | refuse |
| `UXJ037` | `unspecified.markup.json-parse-null-phrases-against-each-other-ibm` | unknown | IBM | refuse |
| `UXJ038` | `unspecified.markup.subscript-all-with-name-mf` | unknown | MF | refuse |
| `UXJ039` | `unspecified.markup.json-name-of-indicator-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ040` | `unspecified.markup.json-name-of-indicator-ibm` | unknown | IBM | refuse, unguaranteed |
| `UXJ041` | `unspecified.markup.json-indicator-in-text-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ042` | `unspecified.markup.json-indicator-in-text-ibm` | unknown | IBM | refuse, unguaranteed |

- `UCA001`, `UCA002` (GC): the omitted-argument condition (`IS OMITTED`) of a parameter which got no storage in a way the OpenCOBOL 1.1 Programmers Guide (6.1.4.2.2, note 6, p. 6-6) does not name; the GnuCOBOL Manual 3.2 has no such condition.
  - `UCA001`: a formal parameter which is omitted itself, passed on whole `BY REFERENCE` in a `CALL`. Refused by default where the `CALL` passes it; `measured` passes it on as omitted, as cobc 3.2 does, with a warning. Micro Focus passes it on as omitted by its page (HRLHLHPDF60L, general rule 1c).
  - `UCA002`: a null address as the argument: `NULL`, or a `BASED` or `LINKAGE` item without an address; and a parameter whose address `SET ADDRESS` changed. Refused by default where `IS OMITTED` is evaluated; `measured` makes the condition follow the address the parameter has now, as cobc 3.2 does, with a warning.
  - `unguaranteed` refuses both, as no choice is recorded. The measurements are in [evidence](evidence/README.md#omitted-and-instance-of-t0426).
- `UCA017` (MF): `INVOKED` in the `PROCEDURE DIVISION` header of a call prototype (`PROGRAM-ID. ... IS EXTERNAL`), as the copybook `DSLANG.CPY` of Dialog System (1994) defines its vocabulary. No page defines it: `INVOKED` is only in a method interface definition nested within an external class (HRLHLHOOXT08), and the header of a call prototype has none (HRLHLHDPF602, HRLHLHPDF604IMG). The search is in [evidence](evidence/README.md#micro-focus-invoked-as-in-a-call-prototype-t0450-2026-12-25).
  - Decided where the program is analysed, so `check` refuses it as an error of kind `unspecified` (exit code 1) and `run` and `java` refuse the source before anything runs; the grammar parses it at every level, so programs that use the statements it defines can be read.
  - Refused by default at the phrase; `unguaranteed` takes the phrase as it is written, without the rules of a method interface definition (no `<SELF>` is asked for, as a program has no object), with a warning naming HRLHLHOOXT08; `measured` refuses, as no source may be measured for MF (GnuCOBOL has no `INVOKED`). A prototype is never run, and a statement it defines is not executed.
  - Tests: `invoked_in_a_call_prototype_is_uca017_hrlhlhooxt08_hrlhlhpdf604img` (`crates/cobaltite-semantics/tests/invoked.rs`), `invoked_in_a_call_prototype_is_refused_before_running_uca017_hrlhlhooxt08_hrlhlhpdf604img` (`crates/cobaltite-interp/tests/micro_focus.rs`), `invoked_in_a_call_prototype_is_refused_as_by_run_uca017_hrlhlhooxt08` (`crates/cobaltite-java/tests/micro_focus.rs`), `check_refuses_invoked_in_a_call_prototype_uca017_hrlhlhooxt08_hrlhlhpdf604img` (`apps/cobaltite-cli/tests/unspecified.rs`).
- `UCA018` to `UCA021` (MF): the call convention 1024, with which the item of `RETURNING` of a `CALL` is the first parameter of the program which is called (HHMXCHMIXL19; rmz1742952253454 of 12.0). What runs is in [execution.md](dialects/compatibility/execution.md#the-call-convention-1024); the search is in [evidence](evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26).
  - `UCA018`: `RETURNING` in only one of the `CALL` and the header of the program which it calls. No page tells what the other gets. `unguaranteed` does as RM/COBOL (Language Reference 12, pp. 190-191, 283), with a warning: the item of the `CALL` keeps its value, and the item of the header is omitted. HRLHLHPDF804 calls `GIVING` for a program which returns no value an error; in RM/COBOL it is none. Compiled programs cannot give the warning: with this choice a `CALL` by a literal is not compiled, and one of a name in an item or of a pointer ends the compiled program where it is executed.
  - `UCA019`: a `CALL` with another convention than that of the program which it calls, 0 and 1024. The COBOL system "may become corrupt" then (HRLHLHPDF804, HRLHLHDPF602), so no level accepts it.
  - `UCA020`: `RETURNING ADDRESS OF` with 1024: an address comes back in the system area (HRLHLHPDF804), which 1024 does not use. No level accepts it.
  - `UCA021`: 1024 between a program and the run-time system: a `CALL` of a routine for unit tests, DL/I, Pro*COBOL, OpenTP1 or the MQI or of `X"AF"`, `INVOKE` with `RETURNING`, and a method, a program for CICS or one which an entryCallback calls with `RETURNING` in its header. Of all routines the page of 12.0 names only the XML Extensions and those compatible with RM/COBOL (iik1742952253329); sjz1742952238557 adds that `CALL "SYSTEM"` is compatible with RM/COBOL only with 1024. No level accepts it. For a routine of the library such as `CBL_OR` the message names the way out, `CALL STD` with `CALL-CONVENTION 0 IS STD`.
  - A `CALL` by a literal is refused before the run, one of a name in an item or of a pointer where it is executed. Java refuses every program with the convention 1024.
- `UCA022` (MF): an item after `RETURNING` or `GIVING` of a `CALL` with the standard call convention which is not a number and is larger than the system area, 4 bytes, or 8 with addresses of 8 bytes. The system "may" become "catastrophically corrupt" then (HRLHLHDPF602), so no level accepts it. It is refused before the run, whatever the `CALL` calls. A part whose length is known only at the `CALL`, as `T(J:N)`, is refused there, before the program is entered; without such a program `ON EXCEPTION` is executed and nothing is refused. What runs is in [execution.md](dialects/compatibility/execution.md#by-value-and-returning); the search is in [evidence](evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26).
- `UCA030` to `UCA037` (MF): call prototypes and program prototypes. What runs is in [execution.md](dialects/compatibility/execution.md#call-prototypes-of-micro-focus); the search is in [evidence](evidence/README.md#mf-prototypes). They are decided before anything runs, but for `UCA036` with an item, whose value is known where the `CALL` is executed. `measured` refuses, as no source may be measured for MF. With `unguaranteed`, with a warning:
  - `UCA030`, a `CALL` which does not fit its prototype (HRLHLHDPF602, HRLHLHCPRO01U905), or has none with `PROTOTYPE"REQUIRED"` (HRCDRHCDIR7K): it is executed as it is written, and takes nothing from the prototype. With `PROTOTYPE"SEVERE"` it is refused at every level.
  - `UCA031`, a program or an `ENTRY` of the source which is not described as its call prototype or program prototype: they are not compared; the `CALL` follows the prototype.
  - `UCA032`, several call prototypes, or several program prototypes alone, of the name which a `CALL` has and which do not all describe the same: the first counts. A `CALL` which fits each of several program prototypes runs without it. Those which describe the same, as of a copybook copied twice, count as one.
  - `UCA033`, a prototype after another program, while prototypes "must precede all other types of source units" (HRLHLHPDF101): it counts as if it came first.
  - `UCA034`, an argument for a parameter of a class which the rules do not name, such as alphabetic or national (HRLHLHCLANU034), which is not described as the parameter: it is not checked.
  - `UCA035`, a numeric literal for a numeric parameter other than a binary integer `BY VALUE` of its size (HRLHLHEXAM02): it is passed as without a prototype.
  - `UCA036`, an argument of nothing but spaces for a `DELIMITED` parameter without `BY SIZE`: x"00" is its first character.
  - `UCA037`, a `CALL` with a literal beside a program prototype (`IS PROTOTYPE`) which says what the `CALL` does not (the call convention, `BY VALUE` or `BY REFERENCE`, the size of a number), or which has `DELIMITED`, `ANY` or `REPEATED`; a page tells both only of a call prototype (HRLHLHDPF602): the `CALL` takes it as from a call prototype.
  - Tests: `crates/cobaltite-interp/tests/micro_focus_prototypes.rs`, one for each code; `apps/cobaltite-cli/tests/prototype_cases.txt` for program prototypes.
- `UCA040` (MF): an item after `RETURNING` or `GIVING` of a `CALL` of a routine of the run-time system which gives no value back. "It is an error to specify the GIVING phrase for a called program that does not return a value" (HRLHLHPDF804), and no page tells what the item then holds. The search is in [evidence](evidence/README.md#returning-of-a-call-of-a-run-time-routine).
  - The routines: those for unit tests, DL/I, the SQLLIB of Pro*COBOL, OpenTP1, the MQI, and `X"AF"`. It counts for the programs of every dialect which call them.
  - Refused by default where the `CALL` is executed, before the routine does anything; `CALL X"AF"` before the run.
  - `unguaranteed` leaves the item as it is, as if the `CALL` had no `RETURNING`, with a warning. Compiled programs and Java do the same, and tell the warning when the run ends.
- `UCA041` (MF): the status of the run from an item which is not `COMP-5`, after `GIVING` or `RETURNING` of `STOP RUN`, or of `GOBACK` in the program which runs first. It is refused before anything runs, and a program which is only called does not reach the point. The item "must be of the type and usage that is expected by the operating system" (HRLHLHPDFC06), and no page tells what the system gets of another one. The search is in [evidence](evidence/README.md#status-of-the-run-from-an-item-which-is-not-comp-5).
  - It counts for an item with the size of the status: `COMP`, `COMP-3`, `DISPLAY`, `COMP-X`, floating point, text, a group or a part of an item, and `COMP-5` with decimals or `P` in the `PICTURE`. A pointer or an address, which no `MOVE` sends to a number, is refused at every level.
  - Refused by default. A program which is only called gives the item back, and no point is asked. The remedies are in the [user guide](using/status.md).
  - `unguaranteed` gives the system what a `MOVE` of the item to a `COMP-5` item gives, with a warning. Compiled programs and Java do the same.
- `UCA042` (MF): `CBL_TOUPPER` or `CBL_TOLOWER` over a character of two bytes whose second byte is a letter of ASCII which the routine changes, as in "ア", X"8341" of Shift_JIS. The page of `C$TOUPPER`, which calls these routines, tells that only characters up to 128 are translated (BKPPPPLIBRS092); of characters of two bytes no page tells (HRCLRHCALL53, HRCLRHCALL52). The search is in [evidence](evidence/micro-focus.md#mf-library-text-logic).
  - Refused by default at the `CALL`, with nothing changed. Any other byte above 127 is no point: it stays, and the letters around it change. With no encoding, or UTF-8, nothing tells where a character begins: in bytes which are not UTF-8 each letter which would change behind a byte above 127 is this point.
  - `unguaranteed` leaves the character of two bytes as it is, with a warning. Compiled programs and Java do the same.
- `UCA044` (MF): two arguments of a logic routine, `X"F4"` or `X"F5"` which overlap without being the same storage. No page tells what a byte is which the routine changed before it reads it. `unguaranteed` goes byte by byte from the left.
- `UCA050` (MF): `RETURN-CODE` after a `CALL` without `RETURNING` of a program which gives back an alphanumeric item shorter than the system area. The item goes to the area as by a `MOVE` (HRLHLHPDF907), and `RETURN-CODE` takes the area as a `COMP-5` number (HRLHLHPDF804): whether that is the number in the item, or its characters with spaces behind them, no page tells. The run ends when the program comes back ([evidence](evidence/micro-focus.md#mf-returning-short-item)).
- `UCA051` and `UCA053` to `UCA056` (MF): the routines for byte-stream files, `CBL_CREATE_FILE` to `CBL_FLUSH_FILE`. What to do: [library routines](using/library-routines.md#byte-stream-files). The search is in [evidence](evidence/micro-focus.md#mf-library-byte-streams).
  - `UCA051`: the status of a `CBL_READ_FILE` which begins in the file and goes over its end. The bytes there are given (HRCLRHCALL7C); no page tells the status. `unguaranteed`: 0.
  - `UCA053`: the number of a failure for which no page has one: a handle which is not open, or not for this; no right; a folder; a missing folder; no name (HRCLRHCALL7J). It is not 0, so a comparison with 0 is no point. `unguaranteed`: 9/nnn of the run-time error whose text fits.
  - `UCA054`: `CBL_WRITE_FILE` with bytes behind the end of the file (HRCLRHCALL57). `unguaranteed`: x"00" between the old end and them.
  - `UCA055`: a value which the pages do not have, as deny-mode 1 with access-mode 2, or a byte-count above the size of the buffer (HRCLRHCALL3G, HRCLRHCALL3K). No level accepts it.
  - `UCA056`: a file which such a routine and a COBOL `OPEN` of the same run have open at once (fhbyte of Server Express 2.0). No level accepts it.
  - `UCA051` and `UCA053` are asked where the program looks at the status, also at the end of the run, for the status of the run. A new value before the look ends them. The others are asked at the `CALL`, before the file is touched. Compiled programs and Java do the same.
- `UCA057` to `UCA065` (MF): the routines for files, folders and names of files, `CBL_CHECK_FILE_EXIST` to `CBL_LOCATE_FILE`. What to do: [library routines](using/library-routines.md#files-folders-and-names). The search is in [evidence](evidence/micro-focus.md#mf-library-files).
  - `UCA057`: the number of a failure for which no page has one: a missing folder, no right, a folder in place of a file, a full disk, no name (HRCLRHCALL7J). It is not 0, so a comparison with 0 is no point. `unguaranteed`: 9/nnn of the run-time error whose text fits.
  - `UCA058`: the number of a failure which no run-time error fits: the folder to make is there, the one to delete is not empty or is no folder, or the current folder is too long for the item of `CBL_READ_DIR`. A comparison with 0 is no point. No level has a number.
  - `UCA059`: the details after `CBL_CHECK_FILE_EXIST` of a file which does not exist (HRCLRHCALL1I). `unguaranteed`: as before the call.
  - `UCA060`: a file or folder for which no page tells what happens: a wildcard, `CBL_CHECK_FILE_EXIST` of a folder, a copy onto the file itself, a rename to a name which exists or in another folder (HRCLRHCALL3R), a file which this or another run has open, `CBL_DELETE_DIR` of the current folder. No level accepts it.
  - `UCA061`: a value which the pages do not have: a length of the group other than 24, a length or offset outside of its item, a reserved user-mode, user-mode 2 without a call before it, an illegal name (HRCLRHCALL4D, HRCLRHCALL2S, HRCLRHCALL2T, fhdire). No level accepts it.
  - `UCA062`: the path of a file in the root, as `/file.ext`, for `CBL_SPLIT_FILENAME` (HRCLRHCALL4D). `unguaranteed`: the separator, one byte.
  - `UCA063`: a backslash or a colon in a name for `CBL_SPLIT_FILENAME` on Linux and UNIX, where they are characters of a name (HRCLRHCALL4D). `unguaranteed`: they separate, as the page has it.
  - `UCA064`: `CBL_JOIN_FILENAME` with a path of one letter on Linux and UNIX, where no drives are (HRCLRHCALL2S). `unguaranteed`: it is a folder, and no colon is added.
  - `UCA065`: a group of 23 bytes for split and join, as an older example has it (fhdire of Server Express 2.0). `unguaranteed`: its last item gets the one byte it has.
- `UCA069` to `UCA077` (MF): memory, `CBL_ALLOC_MEM` and `CBL_FREE_MEM`. What to do: [library routines](using/library-routines.md#memory). The search is in [evidence](evidence/micro-focus.md#mf-alloc-mem).
  - `UCA069`: `CBL_ALLOC_MEM` with a size of 0 (HRCLRHCALL1B). `unguaranteed`: one byte, status 0.
  - `UCA070`: `CBL_ALLOC_MEM` with a reserved bit in flags, bit 1 or 4 to 31, which "must be set to zero" (HRCLRHCALL1B). `unguaranteed`: the bit does nothing.
  - `UCA071`: `CBL_ALLOC_MEM` for more than 64000 bytes of shared memory (flags with bit 0), all of it together (HRCLRHCALL1B, HRCLRHCALL1C). `unguaranteed`: the memory is given.
  - `UCA072`: what is in memory of `CBL_ALLOC_MEM` before the program puts something there: "not initialized to any value" (HRCLRHCALL1B). The run ends where it is used, not at the `CALL`. `unguaranteed`: `x"00"`.
  - `UCA073`: the pointer after a status of `CBL_ALLOC_MEM` which is not 0, if it was not `NULL` before (HRCLRHCALL1B). The run ends where the pointer is used. `unguaranteed`: it keeps its value.
  - `UCA074`: `CBL_ALLOC_MEM` with a pointer below level 01: "Must be level 01" (HRCLRHCALL1B). Allocate into a pointer at level 01, then `SET` the other one `TO` it. `unguaranteed`: as at level 01.
  - `UCA075`: `CBL_FREE_MEM` with a pointer which is `NULL` (HRCLRHCALL27). `unguaranteed`: nothing is done, status 0.
  - `UCA076`: `CBL_FREE_MEM` with an address which is not that of memory from `CBL_ALLOC_MEM`, or of memory which is freed (HRCLRHCALL27). No level accepts it.
  - `UCA077`: memory of `CBL_ALLOC_MEM` which is used or freed after the end of its `INITIAL` program (HRCLRHCALL1B, HRLHLHPDF907, HRLHLHPDF805). `unguaranteed`: it is there, and can be freed.
  - `UCA057` to `UCA059` are asked where the program looks at the status or the details, also at the end of the run, for the status of the run. The others are asked at the `CALL`, before a file changes. Compiled programs and Java do the same.
- `UCA066` and `UCA067` (MF): a `CALL` or a reference to a function which gives one parameter two storages. What to do: [calls](using/calls.md#a-parameter-with-two-arguments), [functions](using/functions.md#a-reference-with-two-storages). The searches are in the evidence: [a name twice](evidence/micro-focus.md#mf-parameter-named-twice), [one storage](evidence/micro-focus.md#mf-parameter-which-redefines).
  - `UCA066`: a name which is more than once after `USING` of the header (HRLHLHDPF602). `unguaranteed`: the last argument counts.
  - `UCA067`: two items with the same storage after `USING` (two parameters, or a parameter and the returning item): an item and one which redefines it, or records of one record area (HRLHLHDPF602). `unguaranteed`: each name has its own argument; records of one record area have the last one.
  - A `CALL` with a literal whose arguments are known to differ is refused before the run, others at the `CALL`. No point is asked where both arguments start at the same byte. Compiled programs and Java do not follow `unguaranteed` yet.
- `UCA078` (MF, IBM): records have one storage by `REDEFINES`, the address of one is set or read, and it matters where a parameter among them is then: with two or more parameters, or with `STICKY-LINKAGE`. What to do: [calls](using/calls.md#address-beside-redefined-parameters). The search is in [evidence](evidence/micro-focus.md#mf-parameter-which-redefines).
  - Refused before the run, once for each such storage. An older book of IBM has one register for all (Enterprise COBOL 3.2 Language Reference, p. 11), a newer one an argument for each name (Enterprise COBOL 6.4 Language Reference, p. 261). For Micro Focus HRLHLHPDFC03 tells only the address of the item named.
  - `unguaranteed`: each parameter has its own argument until a statement gives an address, which all records of the storage then have. Java refuses a header with several of them at every level.
  - With `STICKY-LINKAGE` of Micro Focus one parameter is enough: a record which is not after `USING` keeps its link (HRCDRHCDIR6S), and has one storage with the parameter (HRLHLHPDF40K). It is asked where both are used, or the address is read and no statement gives one. `unguaranteed`: both have the link of the parameter.
  - With several parameters `BY REFERENCE ADDRESS OF` such a record, and an option of `EXEC CICS` which sets its address, are refused at every level.
- `UCA079` to `UCA081` (MF): functions of the user, `FUNCTION-ID`. What to do: [user functions](using/functions.md#points-no-page-settles). The search is in [evidence](evidence/micro-focus.md#mf-user-functions).
  - `UCA079`: `CALL` or `CANCEL` of the name of a function (HRLHLHPDF804, HRLHLHPDFX08). A literal is refused before the run, an item at the statement. No level accepts it.
  - `UCA080`: a program and a function of one source with the same name (HRLHLHPDFX08, HRLHLHPDF206). It is refused before the run. No level accepts it.
  - `UCA081`: a look at the returning item of a function to which nothing has given a value in this activation (HRLHLHDPF602, HRLHLHCPRO01U052). `unguaranteed`: zero for a numeric item, spaces for others. Compiled programs do the same; Java does not have functions of the user.
- `UCA082` (MF): the name in a `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` with a capital letter, with `NOCASE` and `FOLD-CALL-NAME"LOWER"`. What to do: [names with small letters](using/program-names.md#small-letters-with-case). The search is in [evidence](evidence/micro-focus.md#mf-case-default).
  - Asked at a `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` whose name has a capital letter, with `NOCASE` and `FOLD-CALL-NAME"LOWER"`: the directive does not affect that name (HRCDRHCDIR3F), and no page tells what `NOCASE` does then (HRCDRHCDIR1R). A name in small letters settles it.
  - `unguaranteed`: the name is as it is written. Java stops at the point and refuses that level where such a statement exists.
- `UCA083` (MF): one program called by its own name and by that of its file. What to do: [a program called by the name of its file](using/program-names.md#a-program-called-by-the-name-of-its-file). The search is in [evidence](evidence/micro-focus.md#mf-file-names-of-programs).
- `UCI001` to `UCI054` and `UCI056` (CICS): no level accepts them, as no source may be measured for CICS and none has a recorded choice. The search of `UCI053` and `UCI054` is in [evidence.md](evidence/cics-mq.md#cics-key-length-after-zero), that of `UCI056` in [its own section](evidence/cics-mq.md#cics-browse-after-notfnd), that of each other one in [the common one](evidence/cics-mq.md#cics-and-dli-points-no-manual-settles).
  - `UCI053`, `UCI054` and `UCI056` are about browses: [who is affected and what to write instead](execution/cics.md#browses-which-changed).
  - The places found while running decide without the policy of the program, which gives the same refusal at every level; those found when lowering (`UCI051`, `UCI052`) use it.
  - With `--unspecified unguaranteed` (or `measured`) a CICS point still refuses: a place found while running gives the text of level `refuse`, one found when lowering says that the level was asked but no choice is recorded (or no source may be measured), and both end with "no level accepts it" (`cics_points_are_refused_at_every_level`).
  - Codes of the inventory which are no points are retired in `cics.toml` and `dli.toml`, with the reason.
- `UDL004` (DL/I): `KEYS` of `EXEC DLI` with fewer bytes than the concatenated key of the segment has, by `KEYLENGTH`, by the number of occurrences of a group, or as a part. The pages tell what `KEYLENGTH` is, not what a shorter one does (EXEC DLI Commands for CICS and IMS, SC18-7811-02, p. 40). No level accepts it, as no source may be measured for DL/I and none has a recorded choice. The search is in [evidence.md](evidence/cics-mq.md#cics-and-dli-short-concatenated-key).
- `UDL005` (DL/I): `ISRT` with the command codes `F` and `L` in one search argument, of a segment with `insert = "here"` where others of its type without a key or with an equal key are. The pages tell what each code does (SC19-3647-01, pp. 28, 218-220; SH20-9026-4, p. 3.5), not both together. No level accepts it, for the same reason. What to write instead: [DL/I](execution/dli.md#calls-which-changed). The search is in [evidence.md](evidence/cics-mq.md#cics-and-dli-first-and-last).
- `UDI006`: HRCDRHCDIR2J of Visual COBOL calls the behaviour undefined. No level accepts it.
- `UDI007`: the page of `DBCS` gives `NODBCS` as the default, with 2.1 to 4.0 on every platform and with the other versions from level 12 on UNIX, while `DIALECT"MF"`, the default dialect, sets `DBCS"3"` (HRCDRHCDIR2I, HRCDRHCDIR2P, HRCDRHCDIRB7; rhcdir2i, rhcdirb7). At levels 8 to 10 on every platform, and at level 11 on Windows, the default of `MF` does so (cyadir of Object COBOL 4.1; System Reference Volume 2, B2433-90046; mcdire of Net Express 3.0 and 3.1). A program which gives neither `DBCS` nor `NODBCS` and uses a DBCS item is refused by default. `unguaranteed` takes `DBCS"3"` with a warning; `measured` refuses, as no source may be measured for MF.
- `UDI008`: with 2.2 to 2.3 the page of `CHECKREFMOD` (GUID-874F9C72 of Enterprise Developer 2.3) turns on the check of the bounds of reference modification, with no restriction, but does not tell what a failed check does, and HRCDRHCDIR0D of the same book says managed COBOL. `$SET CHECKREFMOD` at those levels is refused at every level of the policy, as there is no value to take; from 2.3 Update 1 on the pages restrict it to managed or JVM COBOL, which is not made here.
- `UDI001`, `UDI003` to `UDI040` and `UDI059`: directives of Micro Focus, options of OpenESQL in its SQL directive (`UDI010`, `UDI011` and `UDI013`), NUMCHECK(BIN) of IBM (`UDI009`) and a CBL or PROCESS card in a program of Micro Focus (`UDI059`), whose behaviour their pages do not tell. `UDI036` (INITIAL"2") and `UDI040` (PROTECT-LINKAGE) are called undefined by their pages. The pages searched are in the registry (`directives.toml`) and in [option-effects.md](dialects/compatibility/option-effects.md).
  - None has a value to take, so every level of the policy refuses them; the refusal keeps the text of the place and adds the code. `measured` refuses, as no source may be measured for MF or IBM.
  - Refused where the directive is read, before anything runs. `check` gives the refusal as an error of kind `unspecified` with exit code 1; before they were points it was an uncertain warning.
  - `UDI038` (LITVAL-SIZE with addresses of 8 bytes) is also met where a numeric literal is passed BY VALUE without SIZE, when P64 came after LITVAL-SIZE.
  - `UDI033` (`DE-EDIT"1"`) is met at a `MOVE` of a numeric-edited item to a number or another such item, not at the directive: before the run where its picture always has a character which is no digit, and else when the `MOVE` finds one. Contents which are all digits are moved as the page has it (HRCDRHCDIR2K). `FROM` and `USING` of the `SCREEN SECTION` are such a `MOVE`, and `ACCEPT` of an edited item of the screen into a number is refused before the run. Tests: `de_edit_1_with_other_characters_udi033_hrcdrhcdir2k` (`crates/cobaltite-interp/tests/micro_focus_defaults.rs`), `de_edit_1_on_the_screen_udi033_hrlhlhpdf50c_hrlhlhpdf501` (`crates/cobaltite-interp/tests/screens.rs`).
  - `UDI001`: the command line which COMMAND-LINE-LINKAGE gives the first program with CHARSET"EBCDIC", decided when the program starts with the policy of the program; the interpreter and compiled programs share the place (`cobaltite-description`).
  - Retired: `UDI012` (`INIT` of OpenESQL whose connection fails), as a page settles it: SQLCODE -1, "Autoconnect failure" (hqm1742952528237 of Visual COBOL 12.0). `UDI041` to `UDI052` were tests of the same places; `UDI060` (AUTOCLOSE of PREPROCESS"window1", `UDI007` of the inventory) is told by its page and not done, a limit of Cobaltite.
  - Not moved yet: MF"n" above the level of the product (inventory `UDI002`, refused by the grammars in strict mode, where no policy reaches), and the run-time tunables of `UDI053` to `UDI058` (the configuration file is read without the policy).
  - Tests: `directives_no_page_tells_are_refused_at_every_level_udi_hrcdrhcdir8k_hrcdrhcdir35_guid_757fb533` (`crates/cobaltite-interp/tests/micro_focus_defaults.rs`), `options_no_manual_settles_udi009_udi059_sc27_8714_03_p388` (`crates/cobaltite-interp/tests/options.rs`), `command_line_linkage_refused_hrcdrhcdir1t` (`crates/cobaltite-interp/tests/ebcdic.rs`), `literal_value_size_then_p64_hrcdrhcdir47` (`crates/cobaltite-interp/tests/micro_focus.rs`), `UDI006` in `crates/cobaltite-interp/tests/micro_focus_dbcs.rs`, `check_refuses_directives_no_page_tells_udi032_hrcdrhcdir8k_udi009_sc27_8714_03` (`apps/cobaltite-cli/tests/unspecified.rs`).
- `UDI061` to `UDI068` (MF): directives which were refused as their pages do not tell enough, without a point. The same as `UDI003` to `UDI040`: no value to take, so every level refuses them where the directive is read, before anything runs, and `check` gives an error of kind `unspecified`.
  - `UDI061`: PERFORM-TYPE"MVS", which only the page of DIALECT"MVS" names (HRCDRHCDIRB8; HRCDRHCDIR53 has no MVS). So DIALECT"MVS" stays refused, by `FLAGAS"S"` with `FLAG"MVS"` (`UDI003`) first.
  - `UDI062`: DBCS without a number (HRCDRHCDIR2I gives 1, 2 or 3).
  - `UDI063` and `UDI064`: OOCTRL(-F) and OOCTRL(+G) (HRCDRHCDIR4U), see [oo-micro-focus.md](dialects/compatibility/oo-micro-focus.md#ooctrl).
  - `UDI065`: a directive which sets DBSPACE after DBSPACE"MIXED", such as NCHAR"2" or SAA (HRCDRHCDIR2J).
  - `UDI066`: each option of the XML preprocessor between PREPROCESS(PREXML) and ENDP, such as WARN and O(file) of its examples (BKDIDIXMLEIDBC, BKDIDIXMLES007).
  - `UDI067` and `UDI068`: NUMPROC (GUID-BF6AE898) and SIGN-FIXUP (HRCDRHCDIR98), which their pages call partly compatible and a limited emulation.
  - Not points: SYMBSTART with another number is taken as its page defines the parameter, "the number to use" (HRCDRHCDIR6W), and only a number above 255 is refused, a limit of Cobaltite; AUTOCLOSE stays a limit of Cobaltite (`UDI060` above). The inventory row `UNC014` is `UDI062`.
  - Tests: `more_directives_no_page_tells_are_refused_at_every_level_udi_hrcdrhcdir53_hrcdrhcdir2i_hrcdrhcdir4u_guid_bf6ae898` (`crates/cobaltite-interp/tests/micro_focus_defaults.rs`), `perform_types` and `symbolic_characters_from_zero_hrcdrhcdir6w` (`crates/cobaltite-interp/tests/micro_focus.rs`), `micro_focus_directives_which_stay_refused` and `micro_focus_dbspace_mixed_hrcdrhcdir2j` (`crates/cobaltite-rules/src/options.rs`).
- `UDI070` (MF): what `MF`, `MFLEVEL` or `LANGLEVEL` without a level sets after another level, `DBCS` or `DBSPACE`. The page shows the form and does not tell it (HRCDRHCDIR4E, [evidence](evidence/micro-focus.md#mf-without-level)).
  - Refused by default, and by `measured`, as no source may be measured for MF. `MF` alone, after `NOMF` or after the level of the release changes nothing and is taken.
  - `unguaranteed` sets the level of the release with its `DBCS"3"` and `DBSPACE`, with a warning.
  - Not with the products of the levels 10 and 11, where it sets `MF"10"` (cyadir).
  - With the products of the levels 8 and 9 it is not asked for `DBSPACE`, which `MF` leaves as it is there ([DBSPACE by product](dialects/compatibility/option-effects.md#dbspace-by-product)).
- `UDI071` (MF): whether `INITIALIZE` sets pointers and object references with the products of the levels 13 and 14. The books of level 14 do not agree: REUZE Developer 6.0d sets them (lhpdf90b), Studio Enterprise Edition 6.0 for UNIX leaves them below MF15 (HRLHLHPDF90B, [evidence](evidence/micro-focus.md#mf-level-effects)).
  - Refused by default, and by `measured`, as no source may be measured for MF, for an item or a group with one, before anything runs. Not with `REPLACING` of other categories.
  - `unguaranteed` sets them to `NULL`, with a warning, as level 12 does.
- `UDI072` (MF): whether `INITIALIZE` sets object references with the products up to level 11, whose page names index and pointer items as not affected and not object references (lrpdf9).
  - Refused by default and by `measured` in the same places. `unguaranteed` leaves them as they are, with a warning, as the pointers.
- `UDI073` and `UDI074` (MF): values of directives which the pages of a version do not list, though nothing tells that they came later. Refused by default where the directive is read, before anything runs; `unguaranteed` takes the value with a warning, `measured` refuses, as no source may be measured for MF. The search is in [evidence](evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6), what to do in the [guide](using/directives.md#values-which-came-with-a-later-version).
  - `UDI073`: `SSRANGE"2"` before 3.0 (HRCDRHCDIR6Q). It is carried out as from 3.0 on.
  - `UDI074`: `COMP-6"3"` before 2.2 Update 2 (HRCDRHCDIR21, GUID-338E190E). It has no effect here.
  - Tests: `values_by_product_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hrcdrhcdir2l_hrcdrhcdir5a` (`crates/cobaltite-rules/src/options.rs`), `values_which_came_with_a_version_hrcdrhcdir6q_guid_338e190e_hrcdrhcdir21` and `values_from_outside_the_source_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hhbuchcomp09` (`apps/cobaltite-cli/tests/guide_directives.rs`).
- `UDI030` (MF): the layout of the records of `OUTDD` with `R` (HRCDRHCDIR4Z), which the dialects of the mainframe set. By default, and with `measured`, a `DISPLAY` which writes them is refused before anything runs. With `unguaranteed` a record of 121 has 120 characters of the text and one of another length all it can, with spaces after them, and there is a warning. The design is in `design/mf-outdd.md`.
  - Tests: `records_of_r_hrcdrhcdir4z_udi030` (`apps/cobaltite-cli/tests/mf_outdd.rs`), `display_with_outdd_hrcdrhcdir4z` (`crates/cobaltite-interp/tests/micro_focus_dialects.rs`), `display_with_outdd_hrcdrhcdir4z_udi079_udi030` (`crates/cobaltite-java/tests/micro_focus.rs`).
- `UDI079` (MF): a `DISPLAY WITH NO ADVANCING` to the file of `OUTDD`, after which the run ends. By default, and with `measured`, the run ends there with an error which tells the text, also before the message of a run-time error, and the lines before are in the file. With `unguaranteed` the text is a last line, with a warning.
  - Tests: `an_unended_line_at_the_end_of_the_run_hrcdrhcdir4z_udi079` (`apps/cobaltite-cli/tests/mf_outdd.rs`), `display_with_outdd_hrcdrhcdir4z_udi079_udi030` (`crates/cobaltite-java/tests/micro_focus.rs`).
- `UDI075` to `UDI077` (MF): what the dialects of the mainframe reach. None has a value to take, so every level refuses them before anything runs. What to do is in the [guide](using/directives.md#dialects-of-the-mainframe), the search in [evidence](evidence/micro-focus.md#mf-entcobol-directives).
  - `UDI075`: a program with parameters with `STICKY-LINKAGE` without a value (HRCDRHCDIR6S), which `VSC23`, `VSC24` and `COBOL370` to `COBOL372` set from 2.1 to 2.2 Update 1.
  - `UDI076` and `UDI077`: `DISPLAY` with `DISPSIGN"COMPAT"` of a number with a sign, not a separate one, with `SIGN"ASCII"`, and with `DISPSIGN"SEP"` of `SIGN TRAILING SEPARATE` (GUID-D16C5A95).
- `UDI078` (MF): `ACCEPT` at the end of the file of `INDD` (HRCDRHCDIR3O): the file is empty, all of it was read, or it ends within a long item. By default, and with `measured`, the run stops at that `ACCEPT`. With `unguaranteed` the characters which no record gave keep their value, and there is a warning. Programs which read to the end of the file reach it. The search is in [evidence](evidence/micro-focus.md#mf-entcobol-directives), the design in `design/mf-indd.md`.
  - Tests: `the_end_of_the_file_hrcdrhcdir3o_udi078` (`apps/cobaltite-cli/tests/mf_indd.rs`), `accept_with_indd_hrcdrhcdir3o_udi078` (`crates/cobaltite-java/tests/micro_focus.rs`).
- `UDI081` to `UDI083` (MF): what the pages of `BINLIT`, `ACUSYNC` and `CURRENT-DATE` leave open. None has a value to take, so every level refuses them before anything runs. What to do is in the guide ([`UDI081`](using/directives.md#sync-with-acusync), [`UDI082`](using/directives.md#the-special-register-current-date), [`UDI083`](using/directives.md#binary-literals-and-binlit)), the search in [evidence](evidence/micro-focus.md#mf-binlit-acusync-current-date).
  - `UDI081`: with `ACUSYNC` (GUID-363C40C7), an item with `SYNC` of more than 8 bytes or whose boundary is above the value of `MFSYNC` (HRCDRHCDIR83), a group with such an item and `OCCURS DEPENDING ON`, and such an item which redefines one that is not on its boundary (HRLHLHPDF40K).
  - `UDI082`: a `MOVE` of the special register `CURRENT-DATE` with years of four digits, the default of Server Express 2.0 and 2.2 (HRCDRHCDIR2C is of later versions).
  - `UDI083`: a `b""` literal which is a number (GUID-9B910ADC) where the number of its digits counts, and one of more than 64 digits.
  - Tests: `directive_cases` (`apps/cobaltite-cli/tests/directive_cases.rs`, MDR-537, MDR-538, MDR-548), `a_number_whose_size_counts_guid_9b910adc` and `current_date_with_long_years_hrcdrhcdir2c` (`crates/cobaltite-interp/tests/micro_focus_binlit.rs`), `micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83` (`crates/cobaltite-semantics/tests/model.rs`).
- `UDI084` (MF): the place of `[`, `]`, `^`, `|` and the bytes above `X"7F"` in the order of `NATIVE"EBCDIC"` without `CHARSET"EBCDIC"` (HRLHLHACHA01). By default, and with `measured`, the run stops at the comparison, sort or function which such a byte decides. With `unguaranteed` (`code-page-37`) these bytes have the places of code page 37, but for `X"B0"`, `X"B1"` and `X"C9"`, and there is a warning. What to do is in the [guide](using/directives.md#the-order-of-characters-with-nativeebcdic), the search in [evidence](evidence/micro-focus.md#mf-native-ebcdic-web), the design in `design/mf-native-ebcdic.md`.
  - Tests: `directive_cases` (`apps/cobaltite-cli/tests/directive_cases.rs`, MDV-032, MDV-125, MDV-168, MDV-226, MDV-250), `places_of_native_ebcdic_udi084_hrlhlhacha01` (`apps/cobaltite-cli/tests/policy_of_file.rs`).
- `UDI080` (MF): which program `CALL` or `CANCEL` finds with the whole name of a program whose word in `PROGRAM-ID` is longer than `IDENTIFIERLEN` (GUID-E0DE015B). The word is cut and the literal is not (HRCDRHCDIR99), so the system looks for a file with that name (HRLHLHPDF902). It has no value to take, so every level refuses it before anything runs, whether the two programs are in one source or in several of the run, and also an item which is long enough for that name. What to do is in the [guide](using/directives.md#names-longer-than-identifierlen), the search in [evidence](evidence/micro-focus.md#mf-identifierlen-short).
- `UAR013` (MF): which digits characters get of a binary item with a numeric picture whose value has more digits than the picture, in a `MOVE` or a comparison. `COMP-5`, `COMP-X` and `COMP` with `NOTRUNC` can have one, and so can `COMP` with the default `TRUNC` when its bytes were filled through a group. The same holds for `PIC X(16) COMP-X` and `COMP-5` with more than 38 digits. What to do: [the user guide](using/numbers.md). The pages tell what the item holds (HRLHLHCLANU940, HRLHLHCLANU943), not what `MOVE` to characters does with it (HRLHLHPDFA02, [evidence](evidence/micro-focus.md#mf-binary-beyond-picture)).
  - Refused at the statement, and only when the value has more digits. `unguaranteed` takes the last digits, as many as the picture has, with a warning. `measured` refuses.
  - No point: `PIC X(n)` of `COMP-5` and `COMP-X`, whose digits are told (HRLHLHPDF40Q).
  - Tests: `arithmetic_cases` (`apps/cobaltite-cli/tests/arithmetic_cases.rs`, NUM-267, NUM-268, NUM-270, NUM-271, NUM-292, NUM-293).
- `UAR014` and `UAR015` (MF): an alphanumeric literal moved to a number, refused at every level before anything runs ([evidence](evidence/micro-focus.md#mf-literal-as-integer)).
  - `UAR014`: whether digits with a sign or with spaces (`"-5"`, `" 12"`) represent an integer. HRLHLHPDFA02 moves zero where a literal does not, and an unsigned integer where it does. Write a numeric literal.
  - `UAR015`: how often `ALL` is repeated for a number which is not of USAGE DISPLAY or NATIONAL, as `COMP-3`: HRLHLHCLANU014F004 counts "character positions". Refused where the result depends on that count: `ALL "0"` is zero for each. Write the number.
  - Test: `arithmetic_cases` (`apps/cobaltite-cli/tests/arithmetic_cases.rs`, NUM-280, NUM-281, NUM-284, NUM-302, NUM-303, NUM-310, NUM-320, NUM-326).
- `UAR001` (MF): which digits a `COMP-1` or `COMP-2` item gives to a calculation or a comparison, and whether a result is stored in one as the nearest number or as the next towards zero ([evidence](evidence/micro-focus.md#mf-floating-items)). Refused by default, before anything runs; `unguaranteed` takes the register of 40 digits and the nearest number, with a warning.
  - A receiver of `COMPUTE`, or after `GIVING`, is not refused where both numbers are the same or the program cannot show the difference: a constant of fixed-point literals which both store alike, as `7.7 + 1` of HRCDRHCDIR8R in a `COMP-1`; an integer from `+`, `-` and `*` with at most 7 digits (`COMP-1`) or 15 (`COMP-2`); such a value with decimals and at most 6 or 15 digits, in an item of working-storage which the program otherwise only sets, or moves to fixed-point items without decimals.
  - Tests: `floating_receivers_which_store_alike_hrcdrhcdir8r_hrlhlhclanu941`, `floating_receivers_which_can_differ_uar001_hrlhlpdf603s005` (`crates/cobaltite-interp/tests/micro_focus.rs`), `directive_cases` (`apps/cobaltite-cli/tests/directive_cases.rs`).
- `UAR016` to `UAR018` (MF): operands of `B-AND`, `B-OR`, `B-XOR` and `B-NOT` whose bits no page tells ([evidence](evidence/micro-focus.md#mf-bitwise-operands)). None has a value to take, so every level refuses them. What to do: [the user guide](using/bitwise.md).
  - `UAR016`: an item with a sign, or a negative number (HRLHLPDF603S002). Refused before the run; an operand which is computed is refused at the statement, when it is below zero.
  - `UAR017`: `B-NOT` of a literal or of an arithmetic result, and `B-OR` or `B-XOR` with a literal which is larger than the items; a computed operand is refused at the statement, when it is larger than the largest item used (with `B-AND`, when the result is). `UAR018`: an operand which may have decimals or has `P` in its picture. Refused before the run.
  - Tests: `arithmetic_cases` (`apps/cobaltite-cli/tests/arithmetic_cases.rs`, NUM-348, NUM-351, NUM-352, NUM-353, NUM-356, NUM-357, NUM-361, NUM-364, NUM-365, NUM-366, NUM-367) and `bitwise_operands_no_page_tells_uar016_uar017_uar018_hrlhlpdf603s002` (`crates/cobaltite-interp/tests/micro_focus.rs`).
- `UAR012` (MF): how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are right (`SQRT`, `LOG`, `LOG10`, `EXP`, `EXP10`, `VARIANCE`, `STANDARD-DEVIATION`, `ANNUITY`, `PRESENT-VALUE`), and which numbers `RANDOM` gives. A numeric function result has 39 digits (`PIC SV9(39)ES9(4)`, HRLHLHCLANU038, pzm1742953020927), computed in the register of 40 digits and cut at the 39th digit, not rounded (HRLHLPDF603S005, zqh1742953045959). Refused by default and at `measured`, before anything runs; `unguaranteed` takes 39 digits, computed in the register of 40 digits, with a warning, and the accuracy of the digits and the numbers of `RANDOM` are our own. `MEAN`, `MEDIAN` and `MIDRANGE` are settled by their pages (smh1742952184402, fzh1742952184503, alv1742952184588); `SIN`, `COS`, `TAN`, `ASIN`, `ACOS` and `ATAN` are refused at every level, as their result is COMP-2, which is not implemented yet; `E` and `PI` are not among them: their pages give the number (xjn1742952182451, jaz1742952185536). What to do: [the user guide](using/strings-functions.md#approximate-functions).
  - Tests: `approximate_functions_uar012_hrlhlpdf603s005_hrlhlhpdf70f_hrlhlhpdf715` and `mean_median_midrange_39_digits_pzm1742953020927_hrlhlhclanu038` (`crates/cobaltite-interp/tests/micro_focus.rs`), `strings_cases` (`apps/cobaltite-cli/tests/strings_cases.rs`), `all_refusals_of_a_program_udt042_hrlhlhpdf60a_udt043_hrlhlhpdfc07` (`apps/cobaltite-cli/tests/check_for.rs`).
- `UAR019` (MF): how many characters `UNSTRING` without `DELIMITED BY` takes for a number whose `USAGE` is not `DISPLAY`, as `COMP-3`. The page takes as many as "the size of the current receiving area" and allows such a receiver (HRLHLHPDFC0B), but does not tell whether its size is its bytes or the digits of its picture. Refused at every level, before anything runs. Write `DELIMITED BY`, or take the piece into an item of USAGE DISPLAY and move it. The search is in [evidence](evidence/README.md#unstring-without-delimited-by-into-a-number-which-is-not-display).
  - Test: `unstring_without_delimited_by_into_comp_3_uar019_hrlhlhpdfc0b` (`crates/cobaltite-interp/tests/micro_focus.rs`).
- `UAR023` (IBM), `UAR024` (RM): a start or length of reference modification which is no integer ([evidence](evidence/README.md#string-rules-of-other-dialects)). Neither has a value to take, so every level refuses it, at the statement: what the program did before stays. What to do: [the user guide](using/strings-functions.md#a-position-with-decimals).
  - `UAR023`: one in floating point which ends in exactly .5. "Rounding occurs to create an integer" (SC27-8714-03, p. 110), and no page tells to which side.
  - `UAR024`: one with decimals. "The evaluation must result in a positive integer" (Language Reference 12, PDF p. 199), and no page tells what becomes of another.
  - Tests: `positions_ending_in_half_uar023_sc27_8714_p110` and `positions_with_decimals_uar024_rm_p199` (`apps/cobaltite-cli/tests/strings_dialects.rs`)
- `UAR020` to `UAR022` (MF): numbers whose digits or sign no page tells. `measured` refuses, as no source may be measured for MF. What to do: [the user guide](using/numbers.md#zero-with-a-minus-sign). The search is in [evidence](evidence/micro-focus.md#mf-numbers-left-over).
  - `UAR020`: `COMP-3` with an even number of digits, or `COMP-6` with an odd one, whose first half byte is not zero, as `X"12345F"` in a `PIC 9(4) COMP-3` ([what to do](using/numbers.md#an-unused-half-byte-which-is-not-zero)). The unused half byte is set to zero (HRLHLHCLANU942), so the contents are invalid and the result is undefined (HRLHLHDPF60RU033). Refused at the statement which reads the number or tests it for `NUMERIC`; `unguaranteed` leaves the half byte out, with a warning.
  - `UAR021`: whether characters get 18 or 19 digits of `PIC X(8) COMP-X` or `COMP-5`, in a `MOVE`, a `CHAIN USING` or a comparison, from 4.0 on. HRLHLHPDF40Q has both for 8 bytes. Refused before anything runs, but `CHAIN USING` at the statement; `unguaranteed` takes 18, with a warning. Not a point up to 3.0, whose page has 18.
  - `UAR022`: whether zero with the sign of a negative number counts as negative in a `MOVE` to a numeric-edited item which shows signs, or from one (HRLHLHPDF40G, HRLHLHDPF60RS005). Refused at the statement; `unguaranteed` takes zero without a sign, with a warning.
  - Tests: `arithmetic_cases` (`apps/cobaltite-cli/tests/arithmetic_cases.rs`, NUM-372, NUM-373, NUM-375, NUM-379 to NUM-381) and `eight_bytes_by_version_hrlhlhpdf40q`.
- `UAR027` (IBM, RM/COBOL, ISO 1985): a packed item whose first half byte, which no digit uses, is a digit other than zero, as `X"12345F"` in a `PIC 9(4) COMP-3`, or `X"1234"` in a `PIC 9(3) COMP-6`. No page tells its value; the search is in [evidence](evidence/README.md#unused-half-byte-of-packed-items). Refused at the statement which reads the number; `unguaranteed` leaves the half byte out, with a warning. [What to do](using/numbers.md#an-unused-half-byte-which-is-not-zero).
  - `NUMERIC`: the same point for IBM and ISO 1985. For RM/COBOL the class condition is told, and such an item is `NUMERIC`.
  - `A` to `F` there is no digit: the item is not `NUMERIC`, and the program stops where it reads the number, at each level.
  - GnuCOBOL has no point: the half byte is as cobc 3.2 has it (measured), and [a comparison of two packed items](dialects/compatibility/execution.md#the-unused-half-byte-of-packed-numbers) with a digit there is not yet done for some descriptions.
  - Tests: `arithmetic_cases`, NUM-607 to NUM-611, NUM-613, NUM-636 to NUM-639 and NUM-664 to NUM-667.
- `UAR002` to `UAR007` (MF): places of arithmetic and DISPLAY whose result no page of Visual COBOL tells. None has a value to take, so every level refuses them, when the program is lowered, before anything runs; `measured` refuses, as no source may be measured for MF.
  - `UAR002`: DISPLAY of a numeric literal with a sign or decimal places (HRLHLHPDF402, HRLHLHCLANU014F002).
  - `UAR003`: COMP-2 with COMP2"DECIMAL" and SIGN"VAX" (GUID-01D331BD; 5-70 of the Reference Manual of ACUCOBOL-GT 8.1.3).
  - `UAR004`: an exponent which may not be an integer, with ARITHMETIC"MF" (HRLHLPDF603S005). A `COMP-1` or `COMP-2` item is one, whatever it holds, also with `UAR001=unguaranteed`.
  - `UAR006`: REMAINDER with FP-ROUNDING and a floating-point literal (HRCDRHCDIR8R).
  - `UAR007`: NOT ON SIZE ERROR without ON SIZE ERROR, with CHECKDIV"ACOS" (HRCDRHCDIR1U).
  - Retired: `UAR005` of the inventory is `UAR001`; `UAR008` is a limit of the Java translation (test `size_error_without_phrase_with_hexadecimal_floating_point_is_not_yet_in_java` in `crates/cobaltite-java/tests/hexadecimal.rs`).
  - Not moved yet: the undefined results of a size error or a division by zero without ON SIZE ERROR, found while running (inventory `UAR009` to `UAR011`), whose texts the Java translation and compiled programs share.
  - Test: `arithmetic_no_page_tells_is_refused_at_every_level_uar_hrlhlpdf603s005_hrcdrhcdir8r_hrcdrhcdir1u` (`crates/cobaltite-interp/tests/micro_focus.rs`).
- `UAR025` (MF): which quotient the remainder of `DIVIDE` is computed with where the quotient has `P` after its digits, with `REMAINDER"2"` (HRCDRHCDIR96). Refused when the program is lowered, before anything runs. `unguaranteed` takes the quotient with the places of its item, with a warning; `measured` refuses. What to do: [the user guide](using/other-results.md#a-remainder-after-a-quotient-with-p). The search is in [evidence](evidence/micro-focus.md#mf-remainder-quotient-p). Tests: `arithmetic_cases` (NUM-531, NUM-532) and `the_guide_on_other_results` (`apps/cobaltite-cli/tests/arithmetic_cases.rs`).
- `UAR026` (IBM): the same where the quotient has `P` after its digits, with `ROUNDED` or numeric editing: it is then in an intermediate field, whose places the Language Reference of Enterprise COBOL 6.4, p. 338, does not tell. Refused when the program is lowered, before anything runs. `unguaranteed` takes the quotient with the places of its item, with a warning; `measured` refuses. What to do: [the user guide](using/other-results.md#a-remainder-after-a-quotient-with-p). Tests: `arithmetic_cases` (NUM-538, NUM-539), `edited_quotients_with_p_accepted_uar025_uar026` and `the_guide_on_other_results`.
- `UDT042`, `UDT043`: two programs that break a syntax rule of Micro Focus but are built by its compiler in real 2.3 programs. No page tells what the compiler then does: the books of compiler messages give no severity, as it depends on directives (HRERRHSERR01), and no message names either case. Both are refused by default, before anything runs; `measured` refuses, as no source may be measured for MF. The search is in [evidence](evidence/README.md#mf-syntax-rule-violations-t0412).
  - `UDT042`: an identifier that is not numeric enclosed in parentheses as an operand of a relation condition, as `(A OF T1)`. Such an operand is an arithmetic expression, whose identifiers must be numeric (HRLHLPDF603), and only a nonnumeric literal may be enclosed in parentheses (HRLHLHPDF60A). `unguaranteed` compares the item as without the parentheses, as cobc 3.2 does.
  - `UDT043`: `STRING ... INTO` a number of USAGE DISPLAY, where identifier-3 must be an elementary alphanumeric item (HRLHLHPDFC07). `unguaranteed` moves the characters as ISO 1985, ISO 2002 and IBM do (as alphanumeric to alphanumeric, no space filling). Edited and `JUSTIFIED` receivers stay refused at every level.
- `UDT044` (GC): a relational operator before a condition-name in an abbreviated relation (`A = 3 OR = C`, `A = 3 OR NOT = C`, `A > 3 OR < C`), or before the name of a switch status (`A = S`, `NOT A = S`, `A NOT = S`, `EVALUATE A WHEN = S`). No manual of GnuCOBOL tells it, and the other dialects allow no condition-name as an operand of a relation condition (MF HRLHLHPDF60A).
  - Refused by default. `measured` does what cobc 3.2 does, with a warning: it takes the condition alone, dropping the operator and its NOT. `unguaranteed` refuses, as no choice is recorded.
  - The forms cobc 3.2 refuses or stops on (`A = C`, `NOT A = C`, `(A = C)`, `EVALUATE A WHEN = C`, `A = 3 OR (= C)`) are refused at every level, with what cobc did. The other dialects refuse every form with their pages. The search and the measurements are in [evidence](evidence/README.md#condition-name-relation-object-t0423).
- `UDT045` (GC): an abbreviated relation after a condition-name or switch status in the same sequence, as `3` in `A = 1 OR C AND = 3` or `A = 1 OR C OR 3`. The other dialects end the insertion of the omitted subject and operator at a complete simple condition (MF HRLHLHPDF60Q), and no manual of GnuCOBOL tells it.
  - Refused by default. `measured` does what cobc 3.2 does, with a warning: it inserts the subject and operator stated before the condition-name. `unguaranteed` refuses, as no choice is recorded.
  - The other dialects refuse it with their pages. The search and the measurements are in [evidence](evidence/README.md#abbreviation-past-condition-name-t0427).
- `UDT046` (MF): `BINARY (n)`, `COMP (n)`, `COMP-5 (n)` and the like with fewer bytes than the picture needs, which HRLHLHPDF40Q allows without telling what a number that does not fit becomes. Refused at every level, as no value is recorded. The inventory proposed it as `UDT011`, which is retired; `UCB005`, the address names of `COPY PREFIXING`, is retired too, as they are those of Hitachi and the refusal is removed.
- `UDT047` (MF): a level 78 constant with `NEXT` or `START OF` an item outside the LINKAGE SECTION and EXTERNAL records. These count from the start of the DATA DIVISION or of the LOCAL-STORAGE SECTION (HRLHLHPDF40R), and no page tells how the records are placed there. Refused where the constant is used, in the procedure division and in a PICTURE, OCCURS or VALUE clause, at every level, as no value is recorded.
- `UDT048` (MF): a level 78 constant with `LENGTH OF` an item with `OCCURS`. Neither "the size of the storage allocated for" it (HRLHLHPDF40R) nor "the current number of bytes of storage used by" it (HRLHLHCLANU020) tells whether that is one occurrence or all. Refused where the constant is used, in the procedure division and in a PICTURE, OCCURS or VALUE clause, at every level, as no value is recorded.
- `UDT049` (MF): `DISPLAY` on the console of a signed `COMP` item with `COMP"UNPACKED"`. The page converts it "to USAGE DISPLAY with separate sign" (HRLHLHPDF80D, general rule 1) and does not tell where the sign goes or what stands for plus. Refused before anything runs, at every level, as no value is recorded; an unsigned item is shown.
- `UDT050` (RM/COBOL and `DIALECT"RM"` of MF): where the FILLER byte of `SYNCHRONIZED` goes. The Language Reference of RM/COBOL 12 (pp. 134, 139-140) does not tell it for four layouts, and Micro Focus only says that the clause then follows RM/COBOL (sjz1742952238557). Refused before anything runs, at every level, as no value is recorded:
  - The first item of a group after an odd number of bytes: the byte may be in the group or before it.
  - An item after a group which does not end on an even byte: the byte may be in that group or after it.
  - A table whose occurrences have an odd length and an item with `SYNCHRONIZED` in them.
  - A redefinition of an item at an odd address, with `SYNCHRONIZED` at its start.
- `UDT051` (MF): the boundary on which `SYNCHRONIZED` puts an item of `BINARY (n)` and the like whose word is of 16 bytes (n from 9 to 16), of `COMP` and `COMP-5` with 19 digits or more, and of `COMP-5` with `X(9)` to `X(16)`, with `IBMCOMP`. The boundaries which the pages name are of 2, 4 and 8 bytes (HRLHLHCLANU935, HRLHLHCLANU937, HRCDRHCDIR83). Refused before anything runs, at every level, as no value is recorded.
- `UDT052` (MF): where the occurrences of a table of bit data items or bit groups start, if an occurrence is not of whole bytes or the first does not start at a byte. "Aligning Bit Data Items" (HHPFCHPERF1K) does not name `OCCURS` ([evidence](evidence/micro-focus.md#mf-bit-items)).
  - Refused by default: `check` reports an error, and neither the table, nor what follows it in its record, nor the groups around it have a place. `measured` refuses, as no source may be measured for MF.
  - `unguaranteed` lets each occurrence start at the bit after the one before, with a warning. So the items after the table have a place; the table has none to show where its occurrences do not start at a byte.
  - `PIC 1(8) BIT OCCURS 3` from a byte on is not concerned. `run` refuses a program whose record has no place, and with `unguaranteed` a use of a table whose occurrences do not start at a byte.
- `UDT053` (Pro\*COBOL): whether COMP5=YES makes the COMP items of the SQLCA, the ORACA, the SQLDA and the status variable SQLCODE COMP-5. "all COMP, BINARY or COMP-4 data items" (Visual COBOL 12.0, wsr1742952511382) has them, but with comp5=yes "you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5" (cpe1742952510998). The search is in [evidence](evidence/sql.md#procobol-comp5-format).
  - Refused by default where their bytes count, as in `MOVE SQLCA` and `CALL ... USING SQLCA`; a program which only uses their values runs ([who is affected and what to set](using/input/procobol-options.md#procobol-comp5-sqlca)). `unguaranteed` takes COMP-5, with a warning; `measured` refuses, as no source may be measured for what the precompiler does.
  - Not a point with COBSQL: there that page settles that they stay COMP.
  - Tests: `comp5_areas_of_sqllib_udt053_cpe1742952510998` and `comp5_outside_the_declare_section_guid_5ebbe48c` (crates/cobaltite-interp/tests/sql), `cobsql_comp5_leaves_the_sqlca_cpe1742952510998` (crates/cobaltite-interp/tests/cobsql.rs), `pro_cobol_comp5_and_the_sqlca_cpe1742952510998` (apps/cobaltite-cli/tests/input.rs).
- `UDT054` (MF): where a bit data item or bit group with `ALIGNED` starts, if it would not be of whole bytes from a byte on without the clause. "Aligning Bit Data Items" (HHPFCHPERF1K) names the clause, and no page describes it ([evidence](evidence/micro-focus.md#mf-bit-items)).
  - Refused by default: `check` reports an error, and neither the item, nor what follows it in its record, nor the groups around it have a place. `measured` refuses, as no source may be measured for MF.
  - `unguaranteed` starts it at the first bit of the next free byte, with a warning: each occurrence of a table, and also a bit group whose first item has the clause.
  - Not placed at any level: such an item which redefines one that does not start at a byte, and `ALIGNED` in a table whose occurrences do not start at a byte.
- `UDT055` (MF): whether a bit data item is equal to one, or to a boolean literal, of another length. The rule for nonnumeric operands extends the shorter one with spaces (HRLHLHPDF60C), which are no boolean characters, and the page on boolean data items does not name lengths (HHPTCHPTIP05) ([evidence](evidence/micro-focus.md#mf-bit-items)).
  - Refused by default before the program runs, also for a value of a level 88 of another length than its item. `measured` refuses, as no source may be measured for MF.
  - `unguaranteed` extends the shorter one with zeros on the right, with a warning.
- `UDT056` (MF): a bit data item or boolean literal together with an alphanumeric group. A group is moved without conversion (HRLHLHPDFA02) and compared by the rules of nonnumeric operands (HRLHLHPDF60A, HRLHLHPDF60C), and no page tells which bytes the bits then are ([evidence](evidence/micro-focus.md#mf-bit-items)).
  - Refused before the program runs, at every level, as no value is recorded: a `MOVE` between a group and an item which is not of whole bytes from a byte on, a `MOVE` of a boolean literal to a group, and every comparison of the two.
  - A `MOVE` between a group and an item of whole bytes from a byte on, as `PIC 1(8) BIT` at level 01, is not concerned: its bytes are moved.
- `UDT057` (MF): what a bit data item without a `VALUE` has at the start with `INIT-BY-TYPE`, whose page does not name such items (GUID-FC6FFD2F) ([evidence](evidence/micro-focus.md#mf-bit-items)). Refused before the program runs, at every level, as no value is recorded.
- `UDT058` (MF): which method `INVOKE SELF` executes when a class has a `PRIVATE` method and a subclass one of the same name. A `PRIVATE` method "may be invoked only from within the containing class" (HRLHLHPDFX06), and no page tells whether it is inherited ([evidence](evidence/micro-focus.md#mf-oo-private-same-name)).
  - Refused by default before anything runs, at the `METHOD-ID` of the subclass, also with `OVERRIDE`. `measured` refuses, as no source may be measured for MF.
  - `unguaranteed` executes the method of the class of the object, as for any other method, with a warning.
  - What to write instead: [the user guide](using/methods.md#private).
- `UDT059` (MF): with `LEVEL78-PREC`, which operator of the `VALUE` of a level 78 comes first where `AND`, `OR`, `EXCLUSIVE OR` or `NOT` is beside another one. "normal arithmetic rules (BODMAS)" (chq1747658133654) and the order of arithmetic expressions (3vJulV6IiNNG6rwOOvyK~w) do not have these four ([evidence](evidence/micro-focus.md#mf-level78-prec)). Refused where the constant is used, in the procedure division and in a PICTURE, OCCURS or VALUE clause, at every level, as no value is recorded. So is another operator after the operand of `NOT`, as in `6 AND NOT 3 AND 5`, where `NOT` can be that of `3` or of `3 AND 5`. Not concerned: one operator throughout, with `NOT` before the last operand at most, or parentheses around the part which comes first.
- `UDT060` (MF): whether a class condition of a group which has the length 0, or a parameter with ANY LENGTH, is true. The page on the class condition has it false without `NOT`, and reversed by `ZEROLENGTHFALSE` (HRLHLHPDF60H); the page of the directive has it the other way round (HRCDRHCDIR7G) ([evidence](evidence/micro-focus.md#mf-class-of-empty-group)).
  - Refused at every level, as the two pages contradict each other and no value is recorded: where the program comes to the condition while the group has the length 0. With any other length the condition is tested.
- `UDT061` (MF): what `SET` condition-name `TO TRUE` gives to a numeric-edited item with `BLANK WHEN ZERO` if the value is the numeric literal 0. A numeric literal is as if it were moved, which gives spaces, and `BLANK WHEN ZERO` does not count for a `VALUE` (HRLHLHPDF40R) ([evidence](evidence/micro-focus.md#mf-set-zero-with-blanks)).
  - Refused by default before the program runs. `measured` refuses, as no source may be measured for MF.
  - `unguaranteed` moves the literal, which gives spaces, with a warning.
- `UDT062` (MF): which characters the escape sequences of a control literal are with `CHARSET"EBCDIC"`. The page gives each the code it has in ASCII and names no other character set (8kfo6_Dgq24rHRNIhKKfRg) ([evidence](evidence/micro-focus.md#mf-control-literals)).
- `UDT064` (MF): whether native COBOL has the octal literal `o"52"`. Only pages on managed COBOL have it (Nskd_n6eAYpo1iRdMHiGag, GUID-B2EFD991); the page of numeric literals does not (HRLHLHCLANU014F002) ([evidence](evidence/micro-focus.md#mf-octal-literals)).
  - Both are refused at every level, before the program runs, as no value is recorded. `h"2a"` is the number of `o"52"`.
- `UDT065` (MF): whether `STATIC` on an item makes one item for all where each object or each call has a copy of its own ([evidence](evidence/micro-focus.md#mf-static-in-copies)). The pages have `STATIC` only on data directly below `CLASS-ID`.
  - The places: the `OBJECT-STORAGE SECTION` of `OBJECT`, and its `WORKING-STORAGE` with `OOCTRL(+W)` (HRLHLHPDF305); the `LOCAL-STORAGE SECTION` of a program or method, and the `WORKING-STORAGE` of a method with `OOCTRL(+W)` (HRLHLHPDF306); the `WORKING-STORAGE` of a program with `INITIAL`, or contained in one (HRLHLHPDFX02).
  - Refused by default before anything runs, at the item. `measured` refuses, as no source may be measured for MF.
  - `unguaranteed` lets each object or call keep its copy, as without the word, with a warning.
  - What to write instead: [the user guide](using/methods.md#static-on-an-item).
- `UDT066` (MF): the length of an item whose currency string has a character of several bytes, such as `€` in UTF-8. The string adds "the number of characters" (HRLHLHPDF40G), and no page tells whether these are bytes; `unguaranteed` counts bytes. What needs the length is refused before the run: an item behind it in its group, a table, `REDEFINES`, `RENAMES`, a file record, `LENGTH OF`, and any use of its group but in `JSON GENERATE`, `XML GENERATE` and `INITIALIZE` ([evidence](evidence/micro-focus.md#mf-currency-string)).
- `UDT067` (MF): a currency sign without `PICTURE SYMBOL` which has several bytes in the encoding of the source. The page asks for "a single character" (HRLHLHPDF205) and does not tell whether that is a byte. It is refused before the run ([evidence](evidence/micro-focus.md#mf-currency-string)).
- `UDT068` (MF): whether a `COMP`, `COMP-5` or `COMP-X` item is `NUMERIC` while its value is one which its bytes can have and its `PICTURE` cannot, as 20000 in `PIC S9(4) COMP-5`. The page allows the test for these items and does not tell what it finds then (HRLHLHPDF60H). Refused by default where the program comes to it; `unguaranteed` takes it as numeric ([evidence](evidence/micro-focus.md#mf-numeric-class-of-binary)).
- `UDT070` (MF): what `B-AND`, `B-OR`, `B-XOR` and `B-EXOR` give for boolean operands of different lengths. The page of `COMPUTE` tells only how long the result is (HRLHLHPDF809) ([evidence](evidence/micro-focus.md#mf-boolean-expressions)).
  - An operand whose length is known at run time only, as `BOOLEAN-OF-INTEGER` with an item as argument-2, counts as one of another length.
  - Refused by default before the program runs. `measured` refuses, as no source may be measured for MF.
  - `unguaranteed` fills the shorter operand with zeros on the right, as in ISO/IEC 1989 (FCD of 2001, page 127; FCD of 2010, page 141), with a warning.
- `UDT071` (MF): whether argument-1 of `BOOLEAN-OF-INTEGER` can be 0. The page has "a positive integer" for it, and "a positive nonzero integer" for argument-2 (HRLHLHPDF910) ([evidence](evidence/micro-focus.md#mf-boolean-expressions)).
  - Refused by default: a literal before the program runs, an item when it is 0. `measured` refuses, as no source may be measured for MF.
  - `unguaranteed` gives zeros at each position, with a warning.
- `UDT072` (ISO:1985): whether an item with `S` in its picture can have `BLANK WHEN ZERO`. X3.23-1985, VI-22, does not name `S`; ISO/IEC FCD 1989:2001, p. 829, says that this standard did not specify it, and forbids it from then on ([evidence](evidence/README.md#blank-when-zero-with-sign)).
  - Refused at every level before the program runs, as no value is recorded. [What to write instead](using/numbers.md#blank-when-zero-with-a-sign-or-a-usage).
- `UDT073` (MF): whether `ADDRESS OF` an item with `CONSTANT` can be set, by `SET ADDRESS OF`, by a command of `EXEC CICS` such as `GETMAIN SET(ADDRESS OF L)`, or by `CBL_ALLOC_MEM`. The page forbids "an operand that the statement could modify" (bfc1742953038379) and does not tell whether this is one ([evidence](evidence/micro-focus.md#mf-constant-address-redefines-01)).
  - Refused by default before the program runs. `unguaranteed` sets the address, with a warning. [What to write instead](using/data-descriptions.md).
- `UDT074` (MF): whether `REDEFINES` at level 01 or 77 of the `LINKAGE SECTION` can have another record between it and its object. Entries between "that define new character positions" are forbidden (HRLHLHPDF40K), and no storage is allocated for the records of that section ([evidence](evidence/micro-focus.md#mf-constant-address-redefines-01)).
  - Refused by default before the program runs. `unguaranteed` puts the redefinition on its object, with a warning. [What to write instead](using/data-descriptions.md).
- `UDT075` (MF): whether an item whose `USAGE` is a group `TYPEDEF` with `CONSTANT` is a constant. The page gives it the structure of the type and does not tell of the clauses at the type itself (HRLHLHPDF40Q) ([evidence](evidence/micro-focus.md#mf-constant-address-redefines-01)).
  - Refused by default before the program runs, where a statement changes the item. `unguaranteed` changes it, with a warning. [What to write instead](using/data-descriptions.md).
- `UDT076` (ISO from 2002 on, Hitachi): whether a comma or a period at the end of a `PICTURE` belongs to it when spaces stand between it and the period of the entry, as in `PIC 99, .`. ISO/IEC FCD 1989:2001 has both: the period follows "immediately" (13.16.38, rule 8, p. 321), and "one or more spaces may precede" it (list of changes, item 101, p. 837) ([evidence](evidence/README.md#picture-space-before-period)).
  - Refused by default before the program runs. `unguaranteed` takes the symbol into the picture, with a warning. `measured` refuses, as no source may be measured for them.
  - A picture which is not valid with the symbol, as `PIC X(3), .`, has one reading and runs. [What to write instead](using/other-results.md#a-comma-behind-a-picture).
- `UDT077` (MF): which constant of level 78 a name means when a contained program describes it only behind the use, and a program around has a `GLOBAL` one of the name. A constant-name "can only be used after it has been described" (HRLHLHCLANU014F005), which speaks for the outer one; by the scope of names the own one goes first, but that page does not list constant-names (HRLHLHCLANU909) ([evidence](evidence/micro-focus.md#mf-constant-address-redefines-01)).
  - Refused by default before the program runs, in `PICTURE`, `VALUE`, `OCCURS`, a condition-name and another level 78 alike. `unguaranteed` takes the outer one, with a warning. [What to write instead](using/data-descriptions.md).
- `UDT078` (MF): what `DISPLAY` shows of `COMP-3` with a sign where a directive or dialect of the IBM mainframe is on (`VSC2`, `OSVS`, `DOSVS`, `COBOL370`, `ENTCOBOL`, `MVS`, `OS390`) and `DISPSIGN` does not tell the sign. KB 2315 of the vendor says that the sign "is no longer displayed" with mainframe dialect directives, and does not tell what a number below zero shows; the book has a separate sign (HRLHLHPDF80D) ([evidence](evidence/micro-focus.md#mf-display-signs)).
  - Refused by default before the program runs. `unguaranteed` shows the form of `DISPSIGN"COMPAT"`, `01K` for -12, with a warning; with `SIGN"ASCII"` that form is `UDI076` and refused. [What to do](using/numbers.md#comp-3-with-directives-of-the-mainframe).
- `UNC020` (MF): what `FUNCTION LENGTH` gives for a DBCS literal (`G"..."`, `N"..."` under `DBCS`) or an NCHAR literal (`N"..."` under `NCHAR`, and up to level 15 a quoted literal of DBCS characters only). The Returned Values of `LENGTH` name only an "alphanumeric literal" and a "national literal" at every level (HRLHLHPDF70O, lhpdf70o.htm), so no page settles it ([evidence](evidence/README.md#length-nchar-t0443)).
  - Refused by default. `unguaranteed` counts characters, as for an item of the same class, with a warning; `measured` refuses, as no source may be measured for MF. Test `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`.
- `UMQ001`: the IBM MQ developer queue manager is an allowed source, but nothing is measured yet, so `measured` still refuses.
- `UTP001` to `UTP005` (Hitachi OpenTP1): rules which the pages of 3000-3-D55-A0 state for the program, with no status code for breaking them. No level accepts them, as no source may be measured for OpenTP1 and no choice is recorded; the call is refused before anything of it is executed.
  - `UTP001`: no successful `CBLDCRPC('OPEN    ')` before the call (PCBL0124); an `OPEN` which failed counts as called, so the codes of `CALL`, `CBLDCLOG` and `CBLDCJNL` for one not called do not apply. `UTP002`: a call after `CBLDCRPC('CLOSE   ')` (PCBL0115). `UTP003`: `CBLDCTRN` without the transaction attribute (PCBL0139). `UTP004`: another number of parameters, of which no page tells. `UTP005`: a parameter shorter than the data names of its page (PCBL0027).
  - The search is in [evidence](evidence/README.md#hitachi-opentp1-points). Test: `points_no_page_settles_are_refused_at_every_level_utp001_to_utp005_pcbl0124_pcbl0115_pcbl0139_pcbl0140_pcbl0142_pcbl0027_pcbl0114` (`apps/cobaltite-cli/tests/opentp1.rs`).
- `UTP006` to `UTP011` (Hitachi OpenTP1; `UTP007` also for CBLDCTRN in an MHP service function, PROG0112): what the pages of 3000-3-D55-A0 forbid a service program of an SPP (PCBL0030) or of an MHP (PCBL0031), or do not tell of it. No level accepts them, for the same reason. The same points cover an MHP service program, which has no data areas (PCBL0031).
  - `UTP006`: a statement which ends the run unit, after which the operation is not guaranteed. `UTP007`: a program of OpenTP1 which only the main program can call. `UTP008`: other parameters than the four data areas, or any for a service program of XATMI (PCBL0176), refused before the run starts. `UTP009`: a use of the data areas beyond their lengths, or of those for an answer where there is none. `UTP010`: the area for the answer before the program sets it. All PCBL0030.
  - `UTP011`: a transaction which is still open where the service program comes back (PCBL0030), or where `CBLDCRSV('MAINLOOP')` is called (PCBL0129).
  - The search is in [evidence](evidence/README.md#hitachi-opentp1-spp-points). Test: `points_of_service_programs_are_refused_at_every_level_utp006_to_utp011_pcbl0030_pcbl0129` (`apps/cobaltite-cli/tests/opentp1.rs`) and `points_of_mcf_are_refused_at_every_level_utp001_utp004_utp005_utp006_utp007_utp008_utp030_utp031_pcbl0031_pcbl0077_pcbl0078_pcbl0081_pcbl0082_pcbl0096_pcbl0097` (`apps/cobaltite-cli/tests/mcf/mod.rs`).
- `UTP012` to `UTP023` (Hitachi OpenTP1; `UTP014` and `UTP016` are retired, as the pages settle them): what the pages of `CBLDCDAM` and `CBLDCTAM` (3000-3-D55-A0) and the guide (3000-3-D51-A0) do not tell of DAM files and TAM tables. Only `UTP018` can be accepted, at `unguaranteed`; the others are refused at every level, before anything of the call is executed.
  - `UTP018`: the order in which the first and the next record of a hash table come, which is that of the hash. `unguaranteed` takes the order of the keys (`key-order`), with a warning. A program which goes through the whole table finds each record once, as with OpenTP1, but in another order.
  - DAM: `UTP012`, the file name is not that of the descriptor. `UTP015`, what counts against `dam_update_block`, only where the readings of DEFI0104 lead to different results. `UTP017`, READ without a lock of a block which another branch changed and did not commit.
  - TAM: `UTP017` also for a search over records which another transaction added or deleted. `UTP019`, a request code for tables of another kind. `UTP020`, adding to a full table after a deletion in the same transaction. `UTP021`, RPC without an answer in the transaction. `UTP023`, keys with bytes from X"80" on, only where signed and unsigned bytes find different records.
  - Both: `UTP013`, a value which the page does not allow, with no status code for it. `UTP022`, access after `U-ROLL` of a branch other than the root.
  - The search is in [evidence](evidence/README.md#hitachi-opentp1-file-points). Tests: `points_of_dam_and_tam_are_refused_at_every_level_utp012_to_utp023_pcbl0043_pcbl0044_pcbl0046_pcbl0134_pcbl0137_prog0151_prog0156` and `order_of_a_hash_table_utp018_pcbl0134_prog0153` (`apps/cobaltite-cli/tests/opentp1.rs`).
- `UTP024` to `UTP029`, `UTP032` and `UTP033` (Hitachi OpenTP1): what the pages of XATMI and TX (3000-3-D55-A0) and the guide (3000-3-D51-A0) forbid without a status for it, or leave open. Only `UTP032` can be accepted, at `unguaranteed`. The run stops before anything of the call is executed, but with `UTP029` after the service program, if there is one: only its answer shows the type.
  - TX: `UTP024`, `CBLDCTRN` and TX in one process. `UTP025`, `TXOPEN` in a transaction or in an MHP. `UTP032`, `TXBEGIN` in an MHP outside a transaction, which table 4-2 allows and the page of `TXBEGIN` forbids; `unguaranteed` executes it as in an SPP (`as-in-spp`), and the calls of TX in its transaction too, with a warning. `UTP033`, `TXINFORM` in a branch of a transaction which another branch made only roll back.
  - XATMI: `UTP026`, a record of X_OCTET with `LEN` 0, but to a service with `void`. `UTP027`, `TPSVCSTART` and `TPRETURN` in a service program which `CBLDCRPC` called. `UTP028`, `TPRETURN` in a program which the service program called, and anything after it but the end of the service program. `UTP029`, `TPNOCHANGE` and an answer of another type without data or with `TPFAIL`.
  - The search is in [evidence](evidence/README.md#hitachi-opentp1-xatmi-points). Test: `points_of_xatmi_and_tx_are_refused_at_every_level_utp024_to_utp029_utp033_pcbl0163_pcbl0168_pcbl0174_pcbl0176_pcbl0215_prog0192_prog0197` (`apps/cobaltite-cli/tests/xopen/mod.rs`).
- `UTP034` (Hitachi OpenTP1): a call which begins a transaction or makes it roll back, in a service program of an SPP which the service program of an MHP called, or which such an SPP called: `CBLDCTRN` with `BEGIN` or `U-ROLL`, `TXBEGIN` and `TXROLLBACK`. The guide says that an SPP which an MHP calls cannot use the calls of transaction control (PROG0059, PROG0112), and the pages of the calls allow them in every SPP (PCBL0139, PCBL0145, PCBL0163, PCBL0180, PCBL0185). No page tells whether the rule of the guide also holds for an SPP which that SPP calls. An SPP which the main program of an MHP calls is not meant: the main program can begin a transaction itself (PROG0112), and the calls are executed there. By default nothing of the call is executed; `unguaranteed` executes it as in every SPP (`as-in-spp`), with a warning.
  - A call which has a status there as in every SPP gives it, such as `U-COMMIT` in a branch (00905). `INFO` and `TXINFORM` control nothing and are executed.
  - The search is in [evidence](evidence/README.md#hitachi-opentp1-xatmi-points). Test: `transaction_control_in_an_spp_below_an_mhp_utp034_pcbl0139_pcbl0145_pcbl0163_pcbl0180_pcbl0185_prog0059_prog0112` (`apps/cobaltite-cli/tests/mcf/mod.rs`).
- `UTP030` and `UTP031` (Hitachi OpenTP1): what the pages of `CBLDCMCF` on TP1/NET/TCP/IP (3000-3-D55-A0, PCBL0077, PCBL0078, PCBL0081, PCBL0082, PCBL0096, PCBL0097; 3000-3-D70-50) state for the program with no status code for breaking it: the order of `OPEN`, `MAINLOOP` and `CLOSE` (`UTP030`), and data name C of `CLOSE` and `COMMIT`, data name M7 of `TEMPGET` and `TEMPPUT`, and the other data names which RECEIVE, SEND, REPLY, TEMPGET and TEMPPUT ask to be spaces or 0 (`UTP031`). No level accepts them, and nothing of the call is executed.
  - The search is in [evidence](evidence/README.md#hitachi-opentp1-mcf-points). Test: `points_of_mcf_are_refused_at_every_level_utp001_utp004_utp005_utp006_utp007_utp008_utp030_utp031_pcbl0031_pcbl0077_pcbl0078_pcbl0081_pcbl0082_pcbl0096_pcbl0097` (`apps/cobaltite-cli/tests/mcf/mod.rs`).
- `UNC019` (MF 2.1 to 2.3 and levels up to 17): a level 88 of a DBCS item used in a statement where a later `$SET DBSPACE` or `NODBSPACE` makes the setting differ from that at its entry. A directive in a later `$SET` counts for what is compiled after it (HHBUCHCOMP08), and no page tells whether the DBCS space of the values of the level 88 is that of the entry or of the statement.
  - Refused by default, in conditions and in `SET ... TO TRUE`, before anything runs. `unguaranteed` takes the DBCS space of the statement, with a warning; `measured` refuses, as no source may be measured for MF.
  - `USE FOR DEBUGGING` on the conditional variable, which such a condition-name mentions, only shows the item, and does not reach the point.
  - The search is in [evidence](evidence/micro-focus.md#dbspace-level-88).
- `UOO001` to `UOO133` (`UOO061`, `UOO121` and `UOO122` are retired, with their reasons in `objects.toml`): the native OO class library of Micro Focus, where its reference (Server Express 2.0 and 4.0 SP2) and the class-library source of Personal COBOL for Windows 1.1 are silent or call the result undefined. None records a value, so every level refuses; the text of the place comes first, and what the registry adds follows in brackets. The interpreter and compiled programs ask with the policy of the first program of the run unit, as the characters of the run are chosen. `UOO012` is the exception: it is refused when the class extension is lowered to the intermediate representation, before a run unit exists, so with the policy of its own source; every source of one run or compile takes the same rules, so the policy is the same.
- `UOO134` (MF): `"copy"`, `"basicCopy"` or the `"deepCopy"` of a collection for an object whose file is open. Refused while running, before the copy is made; `unguaranteed` gives the copy the file closed. What to do: [files of objects](using/other-results.md#files-of-objects). The search is in [evidence](evidence/README.md#mf-copy-of-object-with-open-file). Rows FILES-1548 and FILES-1549.
- `URR035`: the byte order of Micro Focus, the order of the machine (HRLHLHCLANU944). `unguaranteed` takes little-endian, the order of x86 and x86-64 (`prenvi` of Object COBOL 4.1, wsr1742952511382); `MF-run.toml` assumes such a machine.
- `URR020`: the run-time rule which `MF-run.toml` leaves without a value, as no manual checked tells it (HRLHLHCLANU020). `unguaranteed` takes the value of `GC-run.toml` named in the registry. `URR014` and `URR015` are retired: X3.23-1985 settles for which files a declarative for a mode is (VII-51), and in which order declaratives of programs in others are looked for (X-34).
- `URR040`: `run.accept` of cobc 3.2 with `-std=acu` and `-std=rm`, which the probe could not measure. `unguaranteed` takes what `-std=default` does; measuring it with `cobc` makes it a rule.
- `URR041`, `URR042`: `run.arithmetic` and `run.program-names` of RM/COBOL, which its manuals leave open (LRM p. 201, UG p. 448; UG p. 240). No choice is recorded, so no level accepts them.
- `URR043`, `URR044`: the run-time configuration file of COBOL 3.2 (`MF:COBOL-3.2`), whose 14 tunables are on p. 19 of ch 26 of its System Reference Vol 2 (B2433-90046). Neither records a choice, so no level accepts them; the run is refused when it starts, before anything runs.
  - `URR043`: a line which that page does not tell how to read: a name which is no tunable of 3.2 (the tuners of later levels among them), a line other than a comment of more than 80 characters, a comment of more than 80 characters with its line end, a number which begins with 0.
  - `URR044`: `command_line_linkage=FALSE` (p. 19; Passing the Command Line, User Guide p. 18) and `long_filenames=FALSE` (p. 19; Vol 1 p. 59, which gives no status code), whose effect the pages do not tell. `isam_open_key_check=TRUE` and `same_proc_excl_detection=TRUE` are settled by the manuals of 3.2 and are no points (see [execution](dialects/compatibility/execution.md#tunables-of-cobol-3-2)).
  - The search is in [evidence](evidence/README.md#mf-3-2-tunables).
- `URR045` to `URR050`: tuners of the run-time configuration file of later levels (Enterprise Developer 11.0), taken only with their defaults, as their pages tell what another value is for, not what the run then gives. None records a choice, so no level accepts them; the run is refused when it starts, before anything runs.
  - `URR045`: `command_line_linkage` other than the default of the platform; it works only in a linked executable (HRRTRHRTCF05).
  - `URR046`: `entry_point_mapper=TRUE`; the page does not tell where the names it maps come from (HRRTRHRTCF1E).
  - `URR047`: `error_on_duplicate_entry_point=TRUE`; RTS 119 comes when a program is loaded, and no page tells when that is in a run (HRRTRHRTCF1T).
  - `URR048`: `intra_process_record_locking=FALSE`; sharing and locks of a file open twice in the process are left to the operating system (HRRTRHRTCF0S).
  - `URR049`: `strict_file_locking=FALSE`; the earlier locking and sharing it gives back are not told (GUID-0DC41FD2).
  - `URR050`: `filename_quote_char` NUL; `\0` is told only as the default of `filename_escape_char` (HRRTRHRTCF11, HRRTRHRTCF12).
  - The search is in [evidence](evidence/README.md#mf-cobconfig-defaults).
  - Tests: `tunables_of_cobol_3_2_bb243390046_15153_19` of `cobaltite-runtime` and `tunables_of_cobol_3_2_when_run_bb243390046_15153_19` of `cobaltite-interp`.
- `URR051` to `URR053`: three more tuners of later levels taken only with their defaults. Their pages tell what another value is for, not what a run here, which is neither of the runs they tell of, then gives. None records a choice, so no level accepts them; the run is refused when it starts, before anything runs.
  - `URR051`: `arguments_are_initial=TRUE`; the page tells the arguments of a run by a trigger (`run`, `cobrun`) and of one by an executable, and a run here is neither (HRRTRHRTCF0P; cyconf of Server Express 4.0 SP2).
  - `URR052`, `URR053`: `screen_cols` and `screen_lines`, any value; the screen here is the terminal's or that of the description of the input, and the pages do not tell what 0 is or what happens when the console cannot have that size (HRRTRHRTCF0F, HRRTRHRTCF0G).
  - `acu_library=TRUE` and `ansi_input_mode=TRUE` are no points: their pages tell what TRUE does (the ACUCOBOL-GT library aculibs; keystrokes in the ANSI character set of Windows), which is not done here, so they are refused as such (GUID-DD639017, HRRTRHRTCF03).
  - Tests: `points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11` of `cobaltite-runtime` and `tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11` of `cobaltite-interp`, at the default level and at `unguaranteed`.
- `URR054`, `URR055`: an indexed file whose keys do not match those of the program, where `OPEN` does not check the keys. The pages tell what checked keys give (39) and what I/O which names such a key gets, not the rest. Neither records a choice, so no level accepts them. A file which has no record of its keys and whose records do not contradict the program gives 00: it cannot tell that its keys are others.
  - `URR054`: a program of COBOL 3.2 with `isam_open_key_check=FALSE`, its default (p. 19 of ch 26 of the System Reference Vol 2, B2433-90046; Language Reference pp. 58, 80, 85). Level 10 alone and a configuration read by a later level stay plain refusals, which ask for the product or say that the tunable was not read.
  - `URR055`: the directive `NOKEYCHECK` (HRCDRHCDIR3Z), in `run`, compiled programs and Java. For a file with the record of its keys: the first statement which uses the record key without naming it, if that is not the record key of the file, also in SORT and MERGE `USING`. For a file without it: the `OPEN`, if the records contradict the keys.
  - Tests: `isam_open_key_check_of_cobol_3_2_language_reference_58_80_85` of `cobaltite-interp` (micro_focus_3_2_files), `key_check_hrcdrhcdir3z` and `key_check_sort_using_hrcdrhcdir3z` of `cobaltite-interp` (mf_run_time_directives), `sort_using_a_file_with_unchecked_keys_is_not_supported` of `cobaltite-cli` (compile), at the default level and at `unguaranteed`.
- `URR059` (MF): `INITIALIZE` of an item with `OCCURS DEPENDING ON`, or with one in it, under `ODOSLIDE`, from Net Express 4.0 and Server Express 4.0 SP1 to 6.0. A syntax rule of HRLHLHPDF90B forbids such an item, a general rule tells how many occurrences are set, and the changes of 7.0 say that it was compiled and gave unexpected results, without telling them. It is refused by default, before anything runs. `unguaranteed` sets as many occurrences as a `MOVE` to the item. The search is in [evidence](evidence/micro-focus.md#mf-noodoslide-initialize), who is affected in [the guide](using/initialize-depending.md). Tests: `initialize_of_a_variable_group_as_the_guide_tells_hrlhlhpdf90b_lrpdf9` and `table_cases` of `cobaltite-cli`, at the default level and at `unguaranteed`, in `run`, compiled programs and Java.
- `URR060` (Micro Focus, IBM, COBOL 85): the use of a group with `OCCURS DEPENDING ON`, or of the whole table, while the number of occurrences is below the first number of `OCCURS`. IBM calls the behavior undefined; Micro Focus and X3.23-1985 only say that the value must be within the range. It is refused by default at the statement which uses it. `unguaranteed` uses the number as it is, with a warning. Not a point: 0 for `1 TO` with Micro Focus, which is allowed; RM/COBOL, which names an error; a number below 0 or above the second number of `OCCURS`, which ends the run at every level; and the subscript `ALL` with no occurrence, which does too. The search is in [evidence](evidence/README.md#occurs-count), who is affected in [the guide](using/occurs-count.md). Tests: `numbers_of_occurrences_as_the_guide_tells_hrlhlhpdf40f` and `table_cases` of `cobaltite-cli`, at the default level and at `unguaranteed`, in `run`, compiled programs and Java.
- `URR061`: a statement which reads one operand and changes another one that shares storage with it; on IBM only, also `INSPECT TALLYING` whose inspected item shares storage with a text after `BEFORE` or `AFTER` (identifier-4), even though neither is changed (Enterprise COBOL 6.4 Language Reference, PDF p. 387). Micro Focus (HRLHLHDPF60RU031) and IBM (pp. 326 and 327 of the Language Reference of Enterprise COBOL 6.4) call the result undefined. Refused by default before the statement changes anything, and only where a byte is really shared, also with an own item which the program gets back as a parameter or by an address; a receiver which an earlier receiver numbers (`MOVE X TO I T(I)`), and one of a `MOVE` to items of several kinds which a `CALL` or an address puts on the sender (`MOVE P TO M G`), are asked when their turn comes; `unguaranteed` does the steps of the statement in order; a `MOVE` to items of several kinds, one of which changes the sender, sends to all what was there before the statement. Which statements go on, and what to write instead: [overlapping operands](using/overlapping-operands.md). The search is in [evidence](evidence/micro-focus.md#overlapping-operands). `ACCEPT`, `JSON` and `XML` statements, which the page of IBM also names (p. 327), are not checked yet.
  - Tests: the rows of `arithmetic_cases`, `file_cases`, `call_cases` and `shared_storage_cases` of `cobaltite-cli` which name `URR061`, each at the default and at `unguaranteed`, in `run`, compiled programs and Java.
- `URR068`: `STRING` of a part of an item into the item itself, where the characters which are moved cover the delimiter or make one. No page tells whether it is looked for before they are moved (HRLHLHPDFC07). Refused when that item's turn comes; `unguaranteed` looks for it before. The search is in [evidence](evidence/micro-focus.md#string-delimiter-in-itself). Tests: NUM-496 and NUM-497 of `arithmetic_cases`.
- `URR065` (MF): the name which `EXHIBIT NAMED` shows of an item in a group which the statement does not qualify. The page has "including any qualifiers" (HRLHLHPDF906), and a picture shows all the groups of a name with one qualifier (urd1742952287901). `unguaranteed` shows all the groups ([evidence](evidence/micro-focus.md#mf-exhibit)).
- `URR066` (MF): the name which `EXHIBIT NAMED` shows of an item with subscripts, as written or with their values, or of a part of an item. The page has only "including any qualifiers and subscripts" (HRLHLHPDF906). No level accepts it ([evidence](evidence/micro-focus.md#mf-exhibit)).
- `URR067` (MF): what `EXHIBIT CHANGED` compares with when it was executed before the `CANCEL` of its program, or before the last call of its `INITIAL` program. The run ends at the statement; `unguaranteed` keeps the values shown last ([evidence](evidence/micro-focus.md#mf-exhibit)).
- `URR069` (MF): a statement which changes a whole group with `OCCURS UNBOUNDED` and the item after `DEPENDING ON` in it. HRLHLHPDF40F gives such a receiver its maximum length, and an unbounded group has none. It is refused by default, before anything runs. `unguaranteed` gives it the length by the number before the statement, with a warning, as IBM has it (Enterprise COBOL 6.5 Language Reference, p. 210). Not a point: IBM, which tells the length, and GnuCOBOL, which writes behind the storage and is refused at every level. The search is in [evidence](evidence/README.md#mf-unbounded-receiver), who is affected in [the guide](using/occurs-unbounded.md). Tests: `unbounded_tables_as_the_guide_tells_hrlhlhpdf40f` and `table_cases` of `cobaltite-cli`, at the default level and at `unguaranteed`, in `run`, compiled programs and Java.
- `URR070` (HI): what `DISPLAY` shows of a number for Hitachi COBOL2002, also of one without a sign. The standard leaves the conversion to the implementor (ISO/IEC FCD 1989:2001, p. 442), and the pages with examples show a sign before items without one (3021-3-602-50, p. 674; 3021-3-605-60, p. 107). It is refused by default before anything runs, for items, `RETURN-CODE`, functions, `LENGTH OF` and numeric literals, but not for texts, groups and edited items. `unguaranteed` shows the digits, with a sign in front if the item has one, or behind with `SIGN TRAILING SEPARATE`, and a warning; Java shows the same. A literal with a sign or decimals is refused at every level. The search is in [evidence](evidence/README.md#hitachi-data-in-files).
- `URR071` (HI): whether an arithmetic statement of Hitachi COBOL2002 whose negative result is cut to zero leaves the minus sign, as `COMPUTE A = B - 0.1` with B = 0. The manual gives -0 for it and adds that the result is not always -0 (3021-3-602-50, p. 838); for `MOVE` it is certain. As a number the zero is the same, so it is asked only where the program looks at the bytes, as by a group, `REDEFINES` or a file, and the run stops there. `unguaranteed` keeps the sign, with a warning. A program compiled with `-MinusZero` has no sign: give `run.sign-of-zero = "dropped"` in a rule file. The search is in [evidence](evidence/README.md#hitachi-the-sign-of-a-result-cut-to-zero).
- `USC003` to `USC046` and `USC048` to `USC054`: the screen of Micro Focus (`USC025` retired, as no phrase of `DISPLAY WINDOW` reaches its place). None has a source or a choice, so every level refuses them, but `USC051` to `USC054` (below); the refusal keeps its text and adds the code. The rows of GnuCOBOL are measured instead (next item); `USC026` (`BACK` and `FORE`) is no point, as the words are in no manual.
- `USC051` (MF): `BELL`, `ERASE` or `BLANK LINE` at a group of the Screen Section. Their pages allow each only for elementary items (HRLHLHPDF504, HRLHLHPDF50A, HRLHLHPDF505), and HRLHLHPDF501 hands every clause of a group down to its items ([evidence](evidence/micro-focus.md#mf-screen-group-clauses)). Refused by default before the program runs; `unguaranteed` carries the clause out once, when the group itself is displayed. What to write instead: [the guide](using/other-results.md#clauses-of-a-group-on-the-screen).
- `USC052` (MF): `SIGN` at a group of the Screen Section, by the same two pages (HRLHLHPDF50R, HRLHLHPDF501). Refused by default before the program runs; `unguaranteed` leaves it out, and an item with `S` still needs its own.
- `USC053` (MF): the last place to which a key moves the cursor in a field with `PROMPT` which is partly filled. HRLHLHPDF50N has it not go past the end of the field, "which is marked by prompt characters", and function 10 of BKCICIADISS043 has the last character ([evidence](evidence/micro-focus.md#mf-end-with-prompt-and-undo)). By default the place is behind the text, at the first prompt character, and the run warns once ([guide](using/screens.md#where-the-keys-go)); `refuse` ends it at the next key which uses the place.
- `USC054` (MF): where the cursor is after Undo. The page has only what is in the field then. By default it is where it came into the field or line, with one warning; `refuse` ends the run at the next key which uses the place.
- The 14 rows of GnuCOBOL (`USC001`, `USC002`, `USC006` to `USC014`, `USC027` to `USC029`) were measured with cobc 3.2 (`tools/screens`, cases `u01a` to `u28e`). For GnuCOBOL the measurement is the evidence, so they are rules, not points of the registry.
  - Executed as measured: `BEFORE TIME` in seconds, as `TIMEOUT` (`USC007`); `UPDATE` with `SIZE` (`USC009`); `SECURE`, `NO ECHO`, `UPPER` and `LOWER` with unsigned integers (`USC010`); one ring for each entry with `BELL`, two for the field of an accepted screen with one field (`USC011`, `USC012`); in `ACCEPT`, `BLANK SCREEN` clears and `BLANK LINE` and `ERASE` do nothing (`USC014`); Backspace and Delete in a number pull in a 0 (`USC027`); Left and Right at the ends go round (`USC028`, `USC029`).
  - Measured, not yet executed, so still refused: `ACCEPT OMITTED` (`USC006`), `BLANK WHEN ZERO` with `UPDATE` (`USC008`), numeric-edited items typed into (`USC013`), Backspace and Delete in a number with spaces in it (`USC027`). `USC001` and `USC002` stay refused only where an item held no number before, which was not measured.
  - Test: `measured_points_of_gnucobol_usc` in `crates/cobaltite-interp/tests/screens_gnucobol.rs`.
- `UFI015` and `USC047` (MF): ISO-2022-JP, whose kanji are bytes of ASCII after ESC $ B. `UFI015` is a file name on UNIX which keeps after the filename mapping a kanji with the byte X'2F' (渥), which UNIX takes as a separator; `USC047` is ACCEPT of fields on the screen for a source in ISO-2022-JP. Neither has a source or a choice, so every level refuses them. The search is in [evidence](evidence/README.md#iso-2022-jp-outside-cobsql-t0567). Tests: `mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1` of `cobaltite-runtime` (at the default), `run_time_names_assign_kanji_with_separator_byte_refused_bkfhfhnameu002` and `screen_keys_in_iso_2022_jp_refused_bkciciadiss008_guid_12d27cd2` of `cobaltite-interp` (each at the default and at `unguaranteed`), `file_points_are_refused_at_every_level_bkfhfhnameu002` of `cobaltite-rules`.
- `UFI016` to `UFI018` (MF): the name of the file which `ASSIGN-PRINTER()` gives `ASSIGN TO PRINTER` without the name of a file (HRCDRHCDIR1E). It is the name in the `SELECT`; three things about it are told by no page. They are refused by default, before anything runs. The search is in [evidence](evidence/README.md#mf-assign-printer-empty-t0604).
  - `UFI016`: the case of its letters, where the `SELECT` has a lower-case letter. `unguaranteed` takes it as the word after `ASSIGN TO PRINTER` is taken: as written, and in upper case with `ASSIGN"EXTERNAL"`.
  - `UFI017`: with `ASSIGN"EXTERNAL"`, whether a name with a hyphen counts whole (HRCDRHCDIR1E) or only after its last hyphen (HRLHLHPDF209). The two pages contradict each other here, so neither reading is recorded and no level accepts it, in any version.
  - `UFI018`: the name with a `PRINT-EXT` (HRCDRHCDIR58) that has a period, a separator of folders, a colon or a space, or that makes the name longer than 255 bytes. No page has any reading of it to record, so no level accepts it.
- `UFI019` to `UFI023` (MF): files whose name starts a process on UNIX (BKFHFHNAMES012), and `ASSIGN TO PRINTER-1`. They are refused by default. The behaviour is in [Pipes of Micro Focus](dialects/compatibility/execution.md#pipes-of-micro-focus), the search in [evidence](evidence/README.md#mf-pipes-t0640).
  - `UFI019`: `OPEN` in another mode than `OUTPUT` or `EXTEND` for `>`, `INPUT` for `<` and `I-O` for `|` (BKFHFHNAMES013 to BKFHFHNAMES015). No page has a status to record, so no level accepts it, and the command is not started.
  - `UFI020`: `CLOSE` when the command ended with an exit code other than 0. The command has already run with all the records, so running the program again gives them to it again. `unguaranteed` ignores the code: the status is 00.
  - `UFI021`: a line of only `X"1A"` written to a two-way pipe (BKFHFHNAMES015, HHFLCHNAME09). `unguaranteed` ends the input of the command with it.
  - `UFI022`: `REWRITE` on a two-way pipe. No level accepts it.
  - `UFI023`: `ASSIGN-PRINTER()` or `ASSIGN-PRINTER"filename"` with `ASSIGN TO PRINTER-1` without the name of a file (HRCDRHCDIR1E tells only of `PRINTER`), refused before anything runs. `unguaranteed` gives the file the name which it would have with `PRINTER`.
- `UFI024` (MF): two files of one run unit open at once on one path, one of them not for `INPUT`, in COBOL 3.2, Object COBOL 4.1 and the levels up to 10, whose `OPEN` does not check the files of the same run unit (`same_proc_excl_detection`). Refused by default at the second `OPEN`. `unguaranteed` opens both, each on its own. Later versions give 9/065: see [Two files of Micro Focus open on one path](dialects/compatibility/execution.md#two-files-of-micro-focus-open-on-one-path) and [evidence](evidence/README.md#mf-one-path-t0641).
- `UFI025` (MF): whether another file can have a file open which is open `OUTPUT`, or a relative or indexed one which is open `EXTEND`, with `SHARING WITH ALL OTHER` or `READ ONLY`. A general rule of `OPEN` has such a file always exclusive, and the table of the same page lets others have it (HRLHLHPDFA07). Refused by default at the second `OPEN`. `unguaranteed` gives 9/065, by the general rule. See [LOCK MODE and SHARING of Micro Focus](dialects/compatibility/execution.md#lock-mode-and-sharing-of-micro-focus) and [evidence](evidence/README.md#mf-record-locks).
- `UFI028` (every dialect but GnuCOBOL): the status of `REWRITE` or `DELETE` with sequential access when another file, of the run unit or of another run, open on the same path, deleted the record after the `READ`. The manuals have 43 for a last `READ` which failed, and 23 for a record which is named by a key; this is neither. Refused by default at the statement, with nothing changed. Neither fits better than the other. `unguaranteed` gives 23 and changes nothing. See [evidence](evidence/README.md#change-of-a-deleted-record).
- `UFI030` (GC): the same in GnuCOBOL, for a relative file. Refused by default. `measured` gives 00 and changes nothing, as `cobc` 3.2 does.
- `UFI033` to `UFI036` (MF): whether a record is locked, between two relative, indexed or record sequential files of one run unit which are open together on one path, and between two runs with one record sequential, relative or indexed file. Refused by default. `unguaranteed` has the record free. See [Locks for records of Micro Focus](dialects/compatibility/execution.md#locks-for-records-of-micro-focus) and [evidence](evidence/README.md#mf-record-locks).
  - `UFI033`: what a `READ` locks in a file open `I-O` which only `SHARING` lets others have, without `LOCK MODE IS MANUAL` or `AUTOMATIC` or a directive. Decided at the second `OPEN`.
  - `UFI034`: whether `READ WITH IGNORE LOCK` locks the record in a file with `LOCK MODE IS AUTOMATIC`. This and the next two are decided when another file or run reaches the record.
  - `UFI035`: whether a file which locks one record still has it after another statement for the file failed.
  - `UFI036`: whether `UNLOCK` frees the records too which another `SELECT` of the run unit has locked on the same path.
- `UFI037` (MF): whether the `RELATIVE KEY` has the number of the record after `READ NEXT` or `PREVIOUS` with 9/068. Refused by default at the first statement which uses the item before something is put into it, unless the item has that number already. The `READ` itself is refused where the uses of the item are not followed. `unguaranteed` leaves the item as it was. See the same two places.
- `UFI038` (MF): which record `READ NEXT` reads after `READ PREVIOUS` found no record before the first one. Refused by default at the `READ NEXT`, if the file has a record. `unguaranteed` reads the first one. See [READ PREVIOUS of Micro Focus](dialects/compatibility/execution.md#read-previous-of-micro-focus) and [evidence](evidence/README.md#mf-read-previous). Tests: `read_next_after_read_previous_at_the_start_ufi038_hrlhlhpdfb03` of `cobaltite-interp` and `cobaltite-java`, `locks_for_records_in_compiled_programs_hrlhlhpdfb03_bkfhfhshafs012_hrlhlhpdf409` of `cobaltite-cli`.
- `UFI039` (MF): an item of the record area of a file compiled with `HOSTFD` used while the file is not open. The page tells that access before `OPEN` or after `CLOSE` "may" give COBRT203 or COBRT114 (HRCDRHCDIR8S, HRERRHRERR4D, 2B), which name a record area which is not there only among their possible causes, and no page tells that the error always comes. Refused by default before the statement; `unguaranteed` uses the area as without `HOSTFD`. `READ`, `WRITE` and the other statements for a file which is not open keep their status 47, 48 or 49. See [evidence](evidence/micro-focus.md#mf-entcobol-directives) and [the guide](using/input/README.md#record-areas-of-files-while-open-micro-focus).
- `UFI040` (MF): bytes of the record area of a file compiled with `HOSTFD` used which nothing has filled since a successful `OPEN`. No page tells what the area holds after `OPEN` (HRCDRHCDIR8S). Refused by default before the statement; `unguaranteed` uses the bytes as they are, as without `HOSTFD`. `INITIALIZE` leaves `FILLER` bytes unfilled. See the same two places. Tests: `area_outside_open_is_ufi039_hrcdrhcdir8s`, `area_after_open_is_ufi040_hrcdrhcdir8s`, `what_other_statements_read_is_ufi040_hrcdrhcdir8s`, `what_allocate_and_free_read_is_ufi040_hrcdrhcdir8s`, `what_set_reads_is_ufi040_hrcdrhcdir8s`, `external_and_same_record_area_are_not_affected_hrcdrhcdir8s`, `statements_of_a_closed_file_keep_their_status_hrcdrhcdir8s`, `initialize_leaves_filler_undefined_hrcdrhcdir8s` and `hostfd_refuses_what_is_not_followed_hrcdrhcdir8s` of `cobaltite-interp` and `cobaltite-java`.
- `UFI041` (MF): the bytes of the record area of a file compiled with `HOSTFD` which are after the record that `READ` gave, where that is shorter than the area. `READ` calls them undefined (HRLHLHPDFB02 of Enterprise Developer 2.1, HRLHLHPDFB03 of Visual COBOL 2.3 Update 2). Refused by default where they are used; `unguaranteed` has spaces there, as without `HOSTFD`. `READ INTO` of characters or of a group moves only the record, one of a number uses all of it; what the program fills is used as any other, and lines are followed by spaces. Tests: `rest_after_a_shorter_record_is_ufi041_hrlhlhpdfb02_hrlhlhpdfb03` (cobaltite-interp and cobaltite-java), `record_areas_while_open_in_compiled_programs_hrcdrhcdir8s` (compiled), `rest_of_area_point_hrlhlhpdfb02_hrlhlhpdfb03` (registry). The search is in [evidence](evidence/micro-focus.md#mf-rest-of-area).
- `UFI042` (MF): `WRITE` with `ADVANCING` to a line sequential file. HRLHLHPDFC0E allows format 1 there, and each phrase but `BEFORE ADVANCING 1 LINE` writes control characters in addition to the end of the line (system-reference-2-54 of COBOL for UNIX 5.0). No page tells which for `AFTER ADVANCING`, `BEFORE ADVANCING PAGE` and `BEFORE ADVANCING 0 LINES`. On Windows it is not told either whether the empty lines of `BEFORE ADVANCING 2 LINES` and more have x"0D0A" or x"0A". Refused by default before the run; where the number of `BEFORE ADVANCING` is an item, at the statement. `unguaranteed` writes the end of the line after every record, x"0A" for each line of `AFTER` before it, x"0C" for a page, nothing more for 0 lines, and x"0D0A" for each empty line on Windows. `BEFORE ADVANCING` with 1 line, and on UNIX with more, is settled and is no point; nor is COBOL 3.2 and earlier, where such a file must not have the phrase. The search is in [evidence](evidence/README.md#mf-line-sequential-advancing). Tests: `file_cases` (`apps/cobaltite-cli`), `advancing_of_line_sequential_files_hrlhlhpdfc0e` (`cobaltite-interp`), `line_sequential_advancing_hrlhlhpdfc0e` (`cobaltite-rules`).
- `UFI043` (MF): what follows when a `USE` procedure comes back which a `READ` or `WRITE` of `SORT` or `MERGE` needed for a file of `USING` or `GIVING`, and any error of `MERGE`. Not a point: a `WRITE` beyond the boundaries of the file (24, 34, 9/007; HRLHLHPDFC04, HRLHLHPDFA01), and an `OPEN` or `CLOSE` of `SORT`, which goes on, up to the next record if the procedure sets `SORT-RETURN` to 16 (HRLHLHPDFC04). Refused by default when the procedure comes back; one which ends the run is not affected. `unguaranteed` leaves the file with the error, closed if a `READ` or `WRITE` failed, and goes on with the records there are. The search is in [evidence](evidence/README.md#mf-sort-use-procedures). Tests: `file_cases` (`apps/cobaltite-cli`), `after_use_procedures_of_sort_hrlhlhpdfc04` (`cobaltite-runtime`), `use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04` (`cobaltite-rules`).
- `UFI044` (MF): which `USE` procedure an `OPEN` needs of a file which is open in another mode, where one program has one for each of the two modes. X3.23-1985 (VII-51) has both for it, and no page gives an order. Refused by default at the `OPEN`. `unguaranteed` executes the one for the mode in which the file is open. Where only one of them is there, it is executed. The search is in [evidence](evidence/README.md#mf-use-second-open). Tests: `file_cases` (`apps/cobaltite-cli`), `declaratives_of_a_second_open_x3_23_1985_vii_51` (`cobaltite-runtime`), `use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04` (`cobaltite-rules`).
- `UFI045` (MF): an `OPEN` of an indexed file with records of several lengths whose shortest or longest record is another one than the program has. They are fixed attributes (HRLHLHGLOS01), but which of them `OPEN` looks at is left to the system (HRLHLHPDFA07). Refused by default at the `OPEN`; `unguaranteed` opens the file, a record which does not fit the program gives 39, and a `WRITE` of one which does not fit the file 44.
- `UFI046` (MF): an `OPEN` as `LINE SEQUENTIAL` of a file which was made as an indexed one. HRLHLPDF613U907 has 39 for the other organizations only. Refused by default at the `OPEN`; `unguaranteed` gives 39.
- `UFI047` (GC): an `OPEN` by a program of GnuCOBOL of an indexed file which a program of Micro Focus made, where the file has other keys or record lengths or is damaged, or the program has it `RELATIVE`. Refused at every level at the `OPEN`; the file is left as it is.
- `UFI049` (GC): an `OPEN` by a program of GnuCOBOL as `SEQUENTIAL` or `LINE SEQUENTIAL` of an indexed file which a program of Micro Focus made. Refused by default at the `OPEN`; `measured` opens it and reads its bytes, with the header, as `cobc` 3.2 does.
- `UFI050` (MF): the directive `IDXFORMAT` and another `IDXFORMAT` in the file handler configuration file, in COBOL 3.2 and earlier and in the levels 13 to 15. Refused by default when the run starts; `unguaranteed` lets the directive count, as from Enterprise Developer 2.1 on.
- `UFI051` (MF): the directive `NOKEYCHECK` and a written `KEYCHECK=ON` in the file handler configuration file, in all releases but Server Express and Net Express. Refused by default when the run starts; `unguaranteed` lets the directive count, so that `OPEN` does not check the keys.
  - All four: [indexed files and their keys](using/indexed-files.md) and [evidence](evidence/micro-focus.md#mf-keys-of-an-indexed-file). Tests: `file_cases` of `cobaltite-cli`, with the programs of `indexed_cases.txt`.
- `UFI009` (MF): what is left in a line sequential file of a line which `REWRITE` replaces by a shorter one. The `REWRITE` is successful (HRLHLHPDFB05), and only a longer line is an error (HRLHLPDF613U908). Refused by default at the `REWRITE`, with the file as it was; `unguaranteed` fills the rest with spaces. What to do for this and the next one: [the user guide](using/file-statuses.md). The search is in [evidence](evidence/micro-focus.md#mf-status-readonly-folder).
- `UFI055` (MF): the status of an `OPEN` which does not make the file, in a folder which is not there: 35 is for a file which is not present (HRLHLPDF613U907), 9/009 for a folder (HRERRHRERR0B). Refused by default at the `OPEN`; `unguaranteed` gives 35. An `OPTIONAL` file has 05, and an `OPEN` which makes the file 9/009. Tests of the two: `status_points_hrlhlhpdfb05_hrlhlpdf613u907` of `cobaltite-rules`, and FILES-281, 287, 493, 494, 503 and 504 of `file_cases` of `cobaltite-cli`.
  - Tests: `letter_case_of_the_name_ufi016_hrcdrhcdir1e`, `hyphens_with_external_ufi017_hrlhlhpdf209` and `extensions_which_no_page_tells_ufi018_hrcdrhcdir58` of `cobaltite-interp` (each at the default and at `unguaranteed`), `assign_printer_points_hrcdrhcdir1e_hrcdrhcdir58` of `cobaltite-rules`, `assign_printer_unspecified_ufi016_hrcdrhcdir1e` of `cobaltite-java`.
- `UFI052` (MF): a `WRITE` without `ADVANCING` to an `EXTERNAL` record sequential file which another program of the run unit writes with `ADVANCING`, where one of the programs describes it with variable format, or it is a device, a process or closed. No page forbids it, and none tells what is written: only names and record sizes have to agree (HRLHLHPDF409), and what a `WRITE` without the phrase does is told for a line sequential file, a list device and records of fixed length only (HRLHLHPDFC0E). A file on disk which all programs describe with fixed format is no such point: it gets the record area alone ([files](using/files.md#a-report-which-has-write-with-and-without-advancing)). Refused by default at the `WRITE`. Java refuses the programs before the run where a program without the phrase describes variable format. Where those without it describe fixed format and another program variable format, Java refuses before the run by default, and with `unguaranteed` translates them and writes as `run` does. Where all have fixed format and the file is a device, a process or closed, Java stops at the `WRITE`. `unguaranteed` writes the record as with `AFTER ADVANCING 1 LINE`. A file with `ASSIGN TO PRINTER` is no such point. Tests: `external-advancing-mf`, `external-advancing-level-mf` and `external-advancing-printer-mf` of `apps/cobaltite-cli/tests/compile`, `external_file_with_one_advancing_program_ufi052_hrlhlhpdfc0e` of `cobaltite-java`.
- `UFI053` (MF): `RECORD DELIMITER IS LINE-SEQUENTIAL` or `BINARY-SEQUENTIAL` of a sequential file of another kind, from Visual COBOL 4.0 (level 19) on. HRLHLHPDF209 has the clause tell the organization, GUID-C343BC7C only with `DIALECT"RM"` (so too GUID-DE0AF376 of 8.0 and 11.0). Refused by default; `unguaranteed` lets the clause do nothing, as up to 3.0. Not asked where `ORGANIZATION` tells `LINE`, `RECORD` or `BINARY`, or where both readings give the same file. See [evidence](evidence/micro-focus.md#mf-record-delimiter) and [what to do](using/record-delimiter.md).
- `UFI054` (MF): `ORGANIZATION BINARY SEQUENTIAL` with the directive `SEQUENTIAL"ADVANCING"`. No page tells which of the two counts. Refused by default; `unguaranteed` makes the file record sequential. See [evidence](evidence/micro-focus.md#mf-binary-sequential).
- `UFI056` (every dialect but GnuCOBOL): the status of a `WRITE` or `REWRITE` of a record whose length is not valid, while the file is not open for the statement, or while no record was read before the `REWRITE`. Each of the two states has its status, 48, 49 or 43 and 44. ISO leaves the choice to the implementor, and no page of IBM or Micro Focus tells it. Refused by default at the statement, with nothing written. `unguaranteed` gives the status of the file, 48, 49 or 43, as cobc 3.2 does. See [evidence](evidence/README.md#state-before-length) and [who is affected](using/other-results.md#a-record-which-is-too-short-or-too-long). Tests: FILES-793 and FILES-798 to FILES-808 of `file_cases`.
- `UFI057` and `UFI058` (MF): `SUPPRESS` of `ALTERNATE RECORD KEY`, by which a record whose key has only the suppressed character is not in the index of the key (fhmisc). See [suppressed values of alternate keys](using/sparse-keys.md) and the [evidence](evidence/micro-focus.md#mf-sparse-keys).
  - `UFI057`: a value which is not one alphanumeric character, repeated or not, or a key with DBCS characters. Refused at every level, as the file handler has one character for it (fhexfh).
  - `UFI058`: a key without `DUPLICATES`. fhmisc has only keys with them be sparse, the diagram of HRLHLHPDF209 does not ask for them. Refused at every level, as the values of such a key must not be in two records of the file, without an exception for `SUPPRESS` (HRLHLHPDF209).
- `UFI060` (MF): 16 in `SORT-RETURN` which the program sets when no `RELEASE` or `RETURN` is left, in a `USE` procedure for the last file of `GIVING` or in an `OUTPUT PROCEDURE` after its last `RETURN`. The pages end `SORT` and `MERGE` on the next of these statements (HRLHLHPDFC04, HRLHLHPDFA01) and do not tell what follows without one. Refused by default at the end of the statement. With `unguaranteed` it ends as it is, all records processed, and `SORT-RETURN` stays 16. The search is in [evidence](evidence/README.md#mf-sort-return-at-the-end). Tests: `file_cases` (`apps/cobaltite-cli`), `sort_return_when_none_is_left_hrlhlhpdfc04` (`cobaltite-runtime`), `use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04` (`cobaltite-rules`).
- `UFI061` (MF): a full disk (9/007), a folder which is not there (9/009), a part record at the end of a file (9/018), a folder opened as a file (9/021), `DELETE FILE` of an open file (9/029), a corrupt index file (9/041), a broken pipe (9/042) or `WRITE` of the relative record 0 (9/129) in a program with `FILETYPE"21"` and `FILE STATUS`. The list of the statuses of RM/COBOL has none of them (BKCGCGRMSCS003). Refused by default where it happens: the run ends there. `unguaranteed` gives the item what RM/COBOL itself has (User's Guide 12, Appendix A): 34 for a full disk with a sequential file, 24 with a relative or indexed one, 98 for a corrupt index file and a part record, 35 for a folder which is not there, 41 for `DELETE FILE`, 24 for the record 0. 30 for a broken pipe and a folder opened as a file is our inference. See [evidence](evidence/micro-focus.md#mf-rm-statuses) and [the guide](using/rm-files.md).
- `UFI062` (MF): a line sequential file, or one for a printer, which a program opens while `extfh.cfg` has `INTEROP=RM`. In RM/COBOL the device of `ASSIGN` tells what becomes of trailing spaces, and no page tells which device a program of Micro Focus passes on (GUID-D5474B13). Refused when the run starts; no level accepts it. See [evidence](evidence/micro-focus.md#mf-interop-rm) and [the guide](using/rm-files.md).
- `UFI064` to `UFI067` and `UFI069` (MF): forms of the file statements for which the pages give no result, or two. The search is in the [evidence](evidence/micro-focus.md#mf-refused-file-forms), what to write instead in [files](using/files.md#file-statements-which-end-the-run). Tests: `file_cases` (`apps/cobaltite-cli`), `points_of_the_file_statements_ufi064_to_ufi069_hrlhlhpdfa07_hrlhlhpdf80c_hrlhlhpdfc05` (`cobaltite-rules`).
  - `UFI064`: `OPEN` or `DELETE FILE` of a file which another `SELECT` of the run unit closed `WITH LOCK`. Refused by default; `unguaranteed` executes the statement.
  - `UFI065`: `START WITH SIZE` with a size below 1 or above the length of the key. Refused at every level.
  - `UFI066`: `OPEN INPUT REVERSED` of a file which ends with a part of a record. Refused at the `READ`, at every level.
  - `UFI067`: `REWRITE` of a sequential record with another length than the one read. Refused by default; `unguaranteed` gives 44.
  - `UFI069`: `DELETE FILE` of a file which another `SELECT` or another run has open. Refused at every level; the file stays.
- `UFI026` (MF): the name of the file of an `ASSIGN` clause whose name is qualified, as `ASSIGN TO PRINTER N OF G`, with `ASSIGN"EXTERNAL"` (HRCDRHCDIR1D). The name is then an external-file-reference, a COBOL word (BKFHFHNAMES006), and no page tells what a qualifier does with it. No level accepts it. See [evidence](evidence/README.md#mf-assign-qualified-external). Test: `a_qualified_name_after_printer_is_an_item_hrlhlhpdf209` of `cobaltite-interp`.
- `UFI027` (MF): `ASSIGN TO` a word without `EXTERNAL` and `ASSIGN"EXTERNAL"`, which the program neither declares nor has anywhere else, in versions other than 2.3 Update 1, 2.3 Update 2 and 6.0. The word is an item which the program never sets (HRLHLHPDF209, BKFHFHNAMES005), and no page tells what `OPEN` does then. Refused by default before anything runs. `unguaranteed` opens the file of the word as it is written. What to write instead: [ASSIGN](using/input/README.md#assign). See [execution.md](dialects/compatibility/execution.md) and [evidence](evidence/README.md#mf-assign-undeclared-word). Test: `a_word_which_only_assign_has_is_ufi027_hrcdrhcdir1d_hrlhlhpdf209` of `cobaltite-interp`.
- `UFI029` (MF): `ASSIGN TO KEYBOARD` or `DISPLAY` with the name of a file in Object COBOL 4.1 and Server Express 2.0 to 5.1 (levels 10 and 11 too). The chapter on devices makes the file line sequential (prdevc), and the language reference ignores the word (lrpdf2, lhpdf209). Refused by default; `unguaranteed` makes it line sequential. Not asked where the file is line sequential in any case, nor in other versions, where the word is ignored. See [evidence](evidence/README.md#mf-assign-console-with-name). Test: `keyboard_and_display_with_a_name_ufi029_prdevc_hrlhlhpdf209` of `cobaltite-interp`.
- `UFI032` (MF): the size of the item which the compiler makes for a word after `ASSIGN TO` which the program does not declare, also with `DYNAMIC`, in the levels before 10. It is PIC X(65) in level 10 (B2433-90044, 2.2.2 of fhname) and PIC X(255) later (BKFHFHNAMES005); the manual of level 1 has the item without a size (09-01991-08). A longer name is cut to it. Refused by default before anything runs. `unguaranteed` takes PIC X(65). See [execution.md](dialects/compatibility/execution.md) and [evidence](evidence/README.md#mf-assign-undeclared-word). Tests: `the_size_of_the_item_before_level_10_is_ufi032_b2433_90044_fhname` of `cobaltite-interp`, `the_size_of_the_item_of_assign_before_level_10_ufi032_b2433_90044_fhname` of `cobaltite-java`.
- `USR001` and `USR002`: a source, copybook or member whose lines end in CR LF and in LF, or with a CR which ends no line; `USR001` in the dialects of Micro Focus, `USR002` in the others but GC. A file whose lines all end alike is no point. The search is in [evidence](evidence/README.md#the-line-endings-of-a-source-t0411-2026-12-25).
  - Refused, `run`, `compile`, `java` and `test` execute nothing of the file, and `check`, `lint`, `flow`, `uses` and `layout` tell only the refusal; `analyze` gives no graph of it, only the refusal.
  - `USR001`: Micro Focus settles only `SOURCEFORMAT"TERMINAL"`, whose lines end at a CR or a new-line (GUID-69AC447D); there it is no point (the format itself is refused as not read, HRCDRHCDIR63). For the other formats `unguaranteed` reads as that page does, a CR, an LF and CR LF each ending a line, with a warning naming the page.
  - `USR002`: `unguaranteed` reads as GnuCOBOL 3.2 does (measured): each LF ends a line, with a CR before it or not, and a lone CR none. For GC that reading is the rule.
  - Tests: `mixed_endings_are_refused_by_default_usr001_usr002`, `mixed_endings_unguaranteed_usr002`, `every_command_decides_the_line_endings_usr001_usr002`, `a_project_decides_each_file_with_its_dialect_usr001_usr002`, `micro_focus_unguaranteed_ends_lines_at_a_cr_usr001_guid_69ac447d`, `terminal_format_ends_lines_at_a_cr_guid_69ac447d` and `gnucobol_reads_mixed_endings_as_measured` (apps/cobaltite-cli/tests/line_endings.rs).
- `UDI069` and `USR003` to `USR010` (MF): the BASIS mechanism, where its pages are silent. All but `USR006` and `USR009` have a choice for `unguaranteed`. What each is, and its choice: the table in the [guide](using/input/README.md#the-basis-mechanism). Tests: `crates/cobaltite-parser/tests/basis.rs`.
- `USR011` (MF): a second `$ELSE` of one `$IF`. `$ELSE` reverses "the most recent $IF condition" (HRLHLHCOMP0L); no page tells what a second one does. No level accepts it. See [the guide](using/directives.md#conditions-of-if-and-if) and [evidence](evidence/micro-focus.md#mf-else-and-end-without-if).
  - Test: `a_second_else_usr011_hrlhlhcomp0l` (apps/cobaltite-cli/tests/conditions.rs).
- `USR013` (Pro\*COBOL): `REPLACE` which changes, makes or takes away text of the program in `EXEC SQL … END-EXEC` (or ORACLE, TOOLS, IAF), in an entry which describes a host variable, or with COMP5=YES in one of a binary item. Over a copybook of `COPY`, or by a `REPLACE` statement of one, it is no point: that is refused at every level. The guide of Pro\*COBOL tells of `COPY` alone (GUID-0499C071), its README files of errors in reading the syntax of `REPLACE` (706521, 903909, 7288085), and the page of the CP preprocessor only of information on the effects of `REPLACE` (HRPPRHPREP0F). Refused by default; `unguaranteed` gives Pro\*COBOL the replaced text. See [the guide](using/replace.md#replace-in-exec-sql) and [evidence](evidence/micro-focus.md#mf-replace-in-exec-sql).
  - Test: `replace_in_exec_sql_usr013_guid_0499c071_hrpprhprep0f` (apps/cobaltite-cli/tests/guide_replace.rs).
- `USR014` (MF): a quotient which is no integer in a calculation of `>>DEFINE`, `>>IF` or `>>EVALUATE`, as `5 / 2`. The operands are integers and the usual rules of arithmetic hold (GUID-1B6133F8); no page of these releases tells what a fraction becomes. No level accepts it. Levels 11 and 12 cut it to an integer. See [the guide](using/directives.md#conditions-of-if-and-if) and [evidence](evidence/micro-focus.md#mf-quotient-of-directives).
  - Test: `a_quotient_which_is_no_integer_usr014_guid_1b6133f8` (apps/cobaltite-cli/tests/conditions.rs).
- `UXJ001` to `UXJ042`: XML and JSON, where the pages of IBM and Micro Focus are silent (searches in [compatibility.md](dialects/compatibility/execution.md#xml-and-json) and [evidence.md](evidence/micro-focus.md#mf-xml-four-points)). No level accepts them, as none has a value the statements could take, but `UXJ029`, `UXJ030` and those of `INDICATING`. `UXJ029`: characters other than ASCII which `JSON PARSE` of Micro Focus puts into an alphanumeric item, of which no page tells the code page. `unguaranteed` puts them in the encoding of the source, with a warning; Java does so only for UTF-8 yet. `UXJ030`: the messages of `JSON PARSE WITH DETAIL` of Micro Focus, of which no page tells where they go; `unguaranteed` writes the sentences of the tables of codes to the error output, with a warning. The warning of `UXJ029` comes for each `JSON PARSE` of the program, also where the text has only ASCII, as the text is known only at run time.
  - Where a place is reached for IBM and for Micro Focus, each dialect has a point of its own, as the pages searched differ.
  - The points met while a program runs are decided when it is lowered and go with the statement, so a compiled program refuses them with the text of the interpreter. Java does the same for `JSON GENERATE`, `JSON PARSE` and `XML GENERATE`; the translation refuses `XML PARSE`.
  - `UXJ032` to `UXJ042`: the phrases for null of `JSON GENERATE` and `JSON PARSE`, for Micro Focus and IBM ([guide](using/json-null.md), [search](evidence/micro-focus.md#mf-json-null)). With `unguaranteed`, with a warning:
    - `UXJ032`, `UXJ033`: `JSON-STATUS` after a null for an item with `INDICATING` is 32, in a table 64. By default the program ends where it reads the register; where another program of the source reads it, or with `WITH DETAIL`, at the statement.
    - `UXJ034`, `UXJ035`: in an array shorter than its table, the indicators of the other occurrences say "no null".
    - `UXJ039`, `UXJ040`: `NAME` and `SUPPRESS` of the indicator have no effect.
    - `UXJ041`, `UXJ042`: the name of the indicator in the text is one without an item, `JSON-STATUS` 2.
    - No level accepts `UXJ036` and `UXJ037`, phrases of `JSON PARSE` against each other, and `UXJ038`, the subscript `ALL` for a table with a name.
  - `UXJ007`, `UXJ026` and `UXJ031` are retired: other dialects are not researched yet, and `SUPPRESS` which leaves nothing in `JSON GENERATE` of Micro Focus differs by version (GUID-EA039140), which the rule `run.json-all-suppressed` has. With `NOODOSLIDE` the room of a table for occurrences which it does not have now is a part of the group where something follows the table (HRLHLHPDF40F), so an item in it overlaps the group.

## Points of EXEC SQL

24 refusals of EXEC SQL that rest on a silent or undefined manual are points between `USQ001` and `USQ047`; `USQ013`, `USQ027` and `USQ030` are retired. `USQ123` (another number of host variables in `USING`) has no value either; `USQ124` (GET DESCRIPTOR above WITH MAX) and `USQ125` (one host variable for two place-holders of a block) have a value for `unguaranteed` only. They are refused by default. Of them only `USQ006` to `USQ008` have values, measured on Oracle Database Free (below). `USQ051` and `USQ052` came later and have values too (below); `USQ053` came later still and has none, and `USQ054` has a value for `unguaranteed` only; `USQ055` (OpenESQL through ODBC) has a value for `unguaranteed` only, as have `USQ058` and `USQ059` (OpenESQL through ODBC) and `USQ063` and `USQ064` (dynamic SQL of OpenESQL through ODBC; `USQ065` has none), and `USQ072` (SET CONNECTION to a name of no connection), and `USQ074` and `USQ075` (DESCRIBE of OpenESQL through ODBC), and `USQ076` (SQLERRD(5) of Pro\*COBOL, the offset of a parse error), and `USQ079` (the option of the driver which SCROLL or OPTIMISTIC of OpenESQL picks); `USQ056` (a text bind cut by the PL/SQL interpreter) has a measured value. `USQ060` to `USQ062` have values measured on Oracle Database Free (below), and so has `USQ068` (a national bind cut by the database). `USQ070` (a RAW shorter than a fixed RAW host variable) and `USQ078` (the rest of the data of a VARRAW after fewer bytes) have none, nor have `USQ081` to `USQ084` and `USQ087` and `USQ088` (OpenESQL through ODBC; `USQ085` is retired and `USQ086` has a value for `unguaranteed` only), `USQ089` (FETCH into host tables of OpenESQL), `USQ090` (a host table in USING of OPEN of OpenESQL) and `USQ091` and `USQ092` (SET of a host variable to OPTION and GET DIAGNOSTICS of OpenESQL); `USQ094` (the message of GET DIAGNOSTICS after a statement which ended well) takes spaces at `unguaranteed`. `USQ095` (an indicator of Method 4 which is no 2-byte binary), `USQ096` (a VARCHAR of a block whose length field is short) and `USQ097` (a number beyond the PICTURE of a COMP host variable) have a value for `unguaranteed` only. `USQ098`, `USQ099` and `USQ101` (SET OPTION of dates and times, and ROW_NUMBER of GET DIAGNOSTICS) and `USQ103` (FOR of 0 or less) and `USQ113` (a group at level 49 for a parameter of unknown type) have a value for `unguaranteed` only; `USQ100` and `USQ102` have none, nor have `USQ110` (a group at level 49 whose bytes are no text) and `USQ111` and `USQ112` (`INIT` of a later program and a result set without a cursor) and `USQ114` (`CLOSE` of a call which gives other than one row). `USQ118` and `USQ119` (SQLERRD(3) of Pro\*COBOL) have a value for `unguaranteed` only. `USQ135` and `USQ136` (the fraction of a record of OpenESQL, and the minutes of its offset) have a value for `unguaranteed` only. `USQ137` to `USQ139` (groups and `FOR` of Pro\*COBOL) have a value for `unguaranteed` only. `USQ142` and `USQ143` (an SQLDA without a precompiler or of HiRDB, and the length of 448 and 456 of OpenESQL by release) have a value for `unguaranteed` only. `USQ160` (the length table of a cut name of Method 4) and `USQ161` (what a DESCRIBE above WITH MAX leaves) have a value for `unguaranteed` only.

- The texts stay those of the place; the registry adds its text in brackets.
- Rust and Java decide alike. `cobaltite-ir` puts the levels which the policy of the source file gives the `USQ` points into each statement (`Sql::unspecified`). `cobaltite-description` (interpreter and compiled programs) and `CobolSql.java` ask the registry with them.
- Scopes: 18 `SQL` (the precompiler or SQLLIB decides, no source), 4 `ORACLE` (the database answers, measurable on Oracle Database Free), 4 `MF` (OpenESQL), 1 `IBM` (Db2).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ006` to `USQ008`: three LOB statements whose answer the database gives and no guide does (Pro\*COBOL Programmer's Guide 10.2, 13-14, 13-16; 26, 13.4.14). They are refused by default; `measured` does what Oracle Database Free 23.26.4 does, with a warning; `unguaranteed` refuses, as no choice is recorded.

| Point | Statement | Oracle Database Free 23.26.4 |
|---|---|---|
| `USQ006` | OPEN of a BFILE which its locator opened already | no error; the BFILE stays open, as one file of SESSION_MAX_OPEN_FILES, and one CLOSE closes it |
| `USQ007` | OPEN of an internal LOB which is open already, in either mode | ORA-22293 "LOB already opened in the same transaction"; the LOB stays open as it was |
| `USQ008` | READ or LOAD FROM FILE of a BFILE which its locator did not open | ORA-22289 "cannot perform FILEREAD operation on an unopened file or LOB", LOADFROMFILE for LOAD; the amount and the buffer stay as they were |

- Measured with DBMS_LOB.OPEN, READ and LOADFROMFILE, which `run` with a database sends, in SQL\*Plus and in a program.
- After the end of the BFILE it is still ORA-22289, as measured: DBMS_LOB.READ from beyond the end of an unopened BFILE, and LOADFROMFILE of an amount from there, gave it, where an open BFILE gives NOT FOUND or loads nothing. With the database, Cobaltite then still asks it (ISOPEN, then one byte or the amount asked), so the database gives the error.
- LOAD FROM FILE of an amount of 0 is no place of `USQ008`: it gives ORA-21560, from a BFILE opened or not, as DBMS_LOB documents for LOADFROMFILE ([LOBs](using/input/sql.md#lobs-of-procobol)).
- DESCRIBE is no place of `USQ008`: the attributes of a BFILE need no OPEN (DBMS_LOB.GETLENGTH gave the length of an unopened BFILE).
- The texts of ORA-22293 and ORA-22289 were measured with NLS_LANG in AMERICAN. With another language in NLS_LANG their text is not known, and `measured` refuses `USQ007` and `USQ008` too; `USQ006` has no text.
- With `[database]` and `connect` these statements go to the database, and no point is decided: the points are those of the answers of a description.
- Java does the same, and tells the warning when the run ends, as `run` does ("warning: ... (reached n times)").
- A compiled program does the same, and tells the warnings when it ends, as `run` does (apps/cobaltite-cli/tests/compile: `sql-oracle-lob-measured`, `sql-oracle-lob-refused`).
- Tests: `lob_points_no_manual_settles` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: default, `unguaranteed`, `measured`, NLS_LANG in JAPANESE), `accepted_lob_points_warn_as_run_does_13_14_13_16` (crates/cobaltite-java/tests/sql.rs), `lob_points_measured_on_oracle_free_13_14_13_16` (crates/cobaltite-rules/tests/unspecified_sql.rs), `lob_points_measured_usq006_usq007_usq008` (apps/cobaltite-cli/tests/oracle.rs: the database, the answers at both levels, Java with both).

`USQ051`: a block of PL/SQL gives a CHARF host variable, or an element of a CHARF host table, a value longer than its bytes. It is refused by default; `measured` does what Oracle Database Free 23.26.4 does, with a warning.

- Binding: as the guide says, a CHAR of the bytes of the item, and for a table as many elements as its OCCURS (Pro\*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F, 6.6.1 GUID-FD098D13). A shorter value comes back blank-padded.
- The guide says a longer value is cut, and the indicator gets its length (6.1.3.2 GUID-EDB24807, 6.5.2 GUID-DB2A26EF). The OCI guide leaves open how large PL/SQL makes the bind (19c, GUID-2A4C92CD).
- Measured with NLS_LANG in the character set of the database: the block ends with ORA-06502. In another character set PL/SQL sees the bytes times the width of a character, and the value comes back cut, with the indicator 0.
- Oracle shares the cursor of a block: a child parsed with a larger bind (another character set, or the CHAR(2000) of an older version of Cobaltite) keeps its size, and a table then gets ORA-06502 "host bind array too small" even for a shorter value. This is the same point.
- Places: a static block or CALL, a block of dynamic SQL with or without host tables, and one executed once for each element. After the statement, an ORA-06502 whose text is that of a buffer or host bind array too small (in English or Japanese), which Cobaltite cannot tell from a variable of the block itself too small; another ORA-06502, such as of TO_NUMBER, goes to SQLCODE; one in another language is refused, as Cobaltite cannot tell which it is. Before the statement, when the character sets differ and it may give such a variable a value, as the cut leaves no trace.
- A block may give a bind variable a value by `:=`, `INTO` and `OUT`, and as an argument of a call in PL/SQL, whose parameters the text does not tell. Not by a call in a statement of SQL in the block, as `ANY_VALUE(:A)` or `F(:A)` in a query: "PL/SQL functions referenced by SQL statements must not contain the OUT parameter" (ORA-06572, Database Error Messages 19). A call in the parentheses of another name there, as `ARR(F(:A))`, still counts, as the name can be a collection of PL/SQL, whose index may give a value (measured at Oracle Database Free 23.26.4, test `an_index_in_a_statement_of_sql_of_a_block_is_of_plsql`). `USING (:A)` of `EXECUTE IMMEDIATE` and `OPEN` is no call. Tests: `binds_a_block_may_give_values_guid_edb24807` and, for Java, `binds_a_block_may_give_values_in_java_guid_edb24807`.
- Tests: `a_longer_value_for_a_charf_table_in_a_block_usq051` and `a_longer_value_by_call_usq051`, `a_longer_value_by_dynamic_sql_usq051` (with TO_NUMBER and French), `a_longer_value_by_dynamic_sql_with_arraylen_usq051`, `a_longer_value_by_dynamic_sql_once_for_each_element_usq051` (tests/oracle.rs, both levels, both character sets), `a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f` (description), `a_longer_value_for_a_charf_table_in_a_block_guid_edb24807` (registry).
- The PL/SQL interpreter binds such a variable or element the same way and ends the block with ORA-06502 too, so the point is the same with `plsql = "interpreter"`. For an element its text is "character string buffer too small", where the database says "host bind array too small".
  - It counts the bytes of a CHAR in the database character set (PL/SQL Language Reference 23, 3-1, 4-23); without `connect` it stands for a database in AL32UTF8 ([interpreters.md](using/input/interpreters.md#the-interpreter-of-plsql)).
  - NLS_LANG and the database in one set (both AL32UTF8, or both JA16SJIS) are not this point, as for Oracle: the block runs, and a value which the block gives such a variable is padded to the bytes of the item in that set (U+30A2 in a PIC X(4) is X'8341' and two blanks in JA16SJIS).
  - NLS_LANG in another set than the database: the point refuses before the statement at the default level, and at `measured` the interpreter refuses, as it does not know the larger size which Oracle gives PL/SQL.
  - Tests: `charf_host_variables_by_the_interpreter_guid_c6e97cc3` (cobaltite-interp, both levels, both character sets), `the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3` (tests/oracle.rs), `a_charf_given_a_value_with_the_interpreter_at_this_database_t0391` (tests/oracle_sjis.rs, NLS_LANG and the database in JA16SJIS), `a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455` (cobaltite-description).
- Java has the same point at a block, by a CHAR and a table of CHAR of its own. Not yet: with NLS_LANG in another character set than the database it refuses, at `measured` too, as the size of the bind there is not known, and it refuses a CALL which may give such a scalar a value ([java.md](translation/java.md)).
- The search is in [evidence.md](evidence/sql.md#procobol-a-charf-in-a-block-of-plsql-usq051-t0384-t0387-2026-12-24).

`USQ052`: a tab in a literal of a block of EXEC SQL of Pro\*COBOL, or one which Micro Focus takes to another stop than that of 8 columns. In general a tab goes to the next stop of 8 columns, as in Oracle's sample LOBDEMO1.PCO (GUID-F7E1C804). Micro Focus (SOURCETABSTOP, HRCDRHCDIRCE) and `cobc` 3.2 (measured) pad tabs with spaces, in literals too, and no guide tells whether Pro\*COBOL, which reads the line first, does so. So a tab in a literal is refused by default in every dialect, and with the dialect MF also one for which SOURCETABSTOP or NOSOURCETABSTOP gives another stop. The line is refused while it is read, before anything runs.

- `measured`: no source may be measured for the precompiler (scope `SQL`), so it is refused.
- `unguaranteed`: the value `compiler-tab-stops`. The line is read as the compiler reads any line, and the program runs with the warning of the point:
  - MF: by SOURCETABSTOP, or with a tab as one column under NOSOURCETABSTOP;
  - GC: with spaces to the next stop of 8 columns, or of `--tab-length`, or to those of `--tab-stops`, as `cobc` 3.2 does with its stops;
  - IBM and the default dialect: the tab stays x"09" in a literal.
- A project gives the level by `[unspecified]`.
- Java: `cobaltite java` reads the lines alike, with the same refusal and the same warning.
- Tests: `tab_in_a_line_of_a_block_is_point_usq052_hrcdrhcdirce` (crates/cobaltite-rules), `pro_cobol_tab_in_a_literal_usq052_hrcdrhcdirce` and `pro_cobol_tabs_go_to_stops_of_8_columns_lobdemo1_guid_f7e1c804_guid_0499c071` (apps/cobaltite-cli/tests/input.rs).
- What to do: [a tab in a line of EXEC SQL](using/input/procobol-options.md#procobol-tab). The search is in [evidence.md](evidence/sql.md#procobol-tab-in-sql-text).

`USQ053`: with little-endian rules, the length field of EXEC SQL VAR ... IS VARCHAR, VARRAW, LONG VARCHAR or LONG VARRAW which is, or is in, a COMP, BINARY or COMP-4 item, which is big-endian there, and a buffer of `CALL "SQLADR"` of Method 4 which is a group beginning with such an item of 2 or 4 bytes. So is an indicator of Method 4, whose address that CALL puts into SELDI or BNDDI, in such an item or in a group beginning with one (10.2, 11-3). SQLLIB reads them in the order of the machine (Programmer's Guide 19c, F.1.2, GUID-5EBBE48C); no manual explains whether the precompiler makes such an item COMP-5 without the option COMP5. With [COMP5=YES](using/input/procobol-options.md#procobol-comp5) the item is COMP-5 where the option reaches it, and runs (Getting Started for Windows 10.2, 2-2). It is refused at every level, before the program runs.

- `measured`: no source may be measured for the precompiler (scope `SQL`). `unguaranteed`: no value is recorded.
- COMP-5, or `MAKESYN "COMP-5" = "COMP"` as Appendix F builds the programs (GUID-68A666E6), make the item little-endian, and the program runs ([sql.md](using/input/sql.md#exec-sql-var-and-arraylen-of-procobol)).
- Tests: `var_length_field_big_endian_usq053_guid_5ebbe48c` (crates/cobaltite-interp/tests/sql/cases.rs: the default level, `unguaranteed` and `measured`; BINARY, COMP-4, an item which is only part of the length field, and a COMP length item under `$SET MAKESYN "COMP-5" = "COMP"`, which runs); `oracle_method_4_length_fields` for the buffer of `CALL "SQLADR"` and `oracle_method_4_indicators_big_endian_usq053_11_3` for the indicators, item and group, with COMP-5 and MAKESYN which run (the same three levels).
- The search is in [evidence.md](evidence/sql.md#procobol-var-length-field-byte-order).

`USQ054`: a group given VARCHAR, VARRAW, LONG VARCHAR or LONG VARRAW by EXEC SQL VAR which is not a binary length item of 2 or 4 bytes in the order of the machine followed by the text: one item, three or more, a first item which is not binary, of another size, or not in the order of the machine. The guides describe only the group of a length field and a text field (Programmer's Guide 10.2, 4-35; 19c, 4.1.2.11, GUID-98DB158D, and 4.1.2.19, GUID-967EC0BE). It is refused by default, before the program runs, with the rules of IBM and of Micro Focus alike.

- `measured`: no source may be measured for the precompiler (scope `SQL`). `unguaranteed`: `raw-bytes`, the bytes of the group as they are, length field and text alike, as VAR names the host variable by its address (19c, VAR, 4-38, 4-39).
- Tests: `var_group_of_another_shape_usq054` (crates/cobaltite-interp/tests/sql/cases.rs, which the Java runtime runs too: groups of one item, two items of text, three items, a 4-byte item under VARCHAR and a 2-byte item under LONG VARCHAR, with the rules of IBM and of Micro Focus, at the default level, `measured` and `unguaranteed`) and `var_group_of_another_shape_guid_98db158d` (crates/cobaltite-rules/tests/unspecified_sql.rs).
- The search is in [evidence.md](evidence/sql.md#procobol-var-length-field-byte-order).

`USQ057`: a program of Pro*COBOL which looks at SQLERRD(1), (2), (4) or (6) of the SQLCA, or at SQLERRD with a subscript which is not a number, also by another name of that storage, but not one which only moves the SQLCA as a whole or passes it on. Every guide says "This field is reserved for future use" of the four (Programmer's Guide 19 and 23, 8.3.4.5, p. 8-9; ja GUID-FC85E714; the same in 8.0.5 to 26 and in the Precompilers 1.8), and none says what SQLLIB leaves there. By default it is refused before the program runs, also in a program without statements of its own.

- `measured`: no source may be measured for the precompiler (scope `SQL`; Pro*C is not one either), so it is refused.
- `unguaranteed`: the value `zero`; every statement leaves 0 in the four fields, with the warning of the point.
- Not the point: a program which only gives one of them a value (`MOVE 0 TO SQLERRD(1)`), and a program which moves the whole SQLCA; such a move carries what is in the four fields as it is. SQLERRD(3) and SQLERRD(5) are other fields.
- A SCROLL cursor of Pro*COBOL no longer meets the Db2 refusal of SQLERRD(1) and SQLERRD(2) as the rows of the cursor, which applied to Db2 only.
- Tests: `sqlerrd_reserved_for_future_use_usq057` (crates/cobaltite-interp/tests/sql/cases.rs, which the Java runtime runs too: SQLERRD(1), (2), (4), (6) and a variable subscript at the default level, `measured` and `unguaranteed`, MODE=ORACLE and ANSI, a SCROLL cursor, a write only and SQLERRD(3)) and `sqlerrd_reserved_for_future_use_guid_fc85e714` (crates/cobaltite-rules/tests/unspecified_sql.rs).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ055`: a run of OpenESQL through ODBC without AUTOCOMMIT (and without TRANSACTION=AUTO or ESQLVERSION=2.0) which ends normally with changes that no COMMIT or ROLLBACK ended. INIT=PROT rolls back only at an abnormal end (ibk1742952485065), and no page says what a normal end does; the pages point to a rollback, as for `USQ058`. Cobaltite rolls the changes back at every level; by default the run then ends with the error of the point, naming the connections.

- `measured`: no source may be measured for Micro Focus (scope `MF`), so it is refused.
- `unguaranteed`: the value `rollback`; the run ends normally with the warning of the point.
- Tests: `a_run_of_openesql_which_ends_in_a_transaction_ibk1742952485065` (crates/cobaltite-rules), `a_run_which_ends_in_a_transaction_through_odbc_usq055` (crates/cobaltite-interp/tests/sql, with PostgreSQL through `tools/odbc-test.sh`: both levels, and the rows are not committed); `what_a_run_changed_through_odbc_usq055` (an UPDATE and a DELETE of no row and a query are no change for PostgreSQL, a query which calls a function that writes is, at both levels); `what_a_run_may_have_changed_through_odbc_usq055` (a kind which cannot be asked, both levels).
- What counts as a change: what PostgreSQL says (`txid_current_if_assigned`); for the other kinds each statement since the last COMMIT or ROLLBACK may have changed rows, and the message says so.
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ058`: DISCONNECT or CONNECT RESET of OpenESQL through ODBC without AUTOCOMMIT of a connection with changes that no COMMIT or ROLLBACK ended. Neither DISCONNECT (iij1742952484981) nor CONNECT (bcj1764777205979) says whether they are committed or rolled back. That changes without COMMIT are not saved is said without naming the statement that ends them (sbt1742952477048), and one example is of use only if they stay (bmh1742952517431) ([evidence](evidence/sql.md#openesql-open-transaction-at-disconnect)). By default it is refused before any connection ends; at `unguaranteed` they are rolled back. COMMIT or ROLLBACK before the statement, or `SQL(AUTOCOMMIT)`, leaves no such change.

- `measured`: no source may be measured for Micro Focus (scope `MF`), so it is refused.
- `unguaranteed`: the value `rollback`; the changes are rolled back first, then the connection is reset, with the warning of the point.
- Tests: `connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237` (crates/cobaltite-rules), `connect_reset_with_changes_through_odbc_usq058` (crates/cobaltite-interp/tests/sql, with PostgreSQL: both levels, the row is not committed, and RESET after an UPDATE of no row is not the point).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ059`: the text in SQLERRMC after SQLCODE -19701 or -19702 of OpenESQL, for which the page gives two each, "NULL connection name" or "Connection name not found", and "Connection name not found" or "Attempt to close non-existent connection" (hqm1742952528237), and not which one comes when. A program reaches it where it looks at SQLERRM, SQLERRML or SQLERRMC after one, and ends there, also in a copy of the SQLCA; it goes on until then ([The SQLCA as a whole](using/input/sql.md#the-sqlca-as-a-whole)).

- `measured`: no source may be measured for Micro Focus (scope `MF`), so it is refused.
- `unguaranteed`: the value `by-statement`: "NULL connection name" for a statement without a connection, "Attempt to close non-existent connection" for CONNECT RESET or DISCONNECT without one.
- Tests: `connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237` (crates/cobaltite-rules), `texts_of_minus_19701_and_19702_through_odbc_usq059` (crates/cobaltite-interp/tests/sql: -19701 without a database, -19702 with PostgreSQL, both levels), `statements_without_a_connection_through_odbc_hqm1742952528237` (the same: -19702 of DISCONNECT, both levels).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ063`: EXECUTE of OpenESQL through ODBC of a prepared statement which returns a result set. The pages say only that such a statement cannot be executed with EXECUTE (xhp1742952515067, jmt1742952515913), not what happens then. By default it is refused before the driver executes it.

- `measured`: no source may be measured for Micro Focus (scope `MF`), so it is refused.
- `unguaranteed`: the value `discarded`; the result set is discarded, and SQLCODE is +1 if it gave a row, as EXECUTE IMMEDIATE does (ezh1742952515167), with the warning of the point.
- Tests: `dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913` (crates/cobaltite-rules), `execute_of_a_query_through_odbc_usq063` (crates/cobaltite-interp/tests/sql, with PostgreSQL: both levels).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ064`: dynamic SQL of OpenESQL, through ODBC or with the answer `other-sql`, with what the pages say it cannot have, and not what happens then. By default it is refused before the driver is asked, or `other-sql` taken.

- The cases: a text of PREPARE with SELECT INTO, a host variable or a comment (jmt1742952515913); one of EXECUTE IMMEDIATE with SELECT INTO, a host variable or a parameter marker (ezh1742952515167); EXECUTE or OPEN of a prepared statement with another number of host variables in USING than it has parameter markers (xhp1742952515067, xth1742952515813).
- The SQLCODE list has -19199, "ESQL Keyword(s) detected in PREPARE/EXECUTE IMMEDIATE statement", and -19313, "Too few host variables" (hqm1742952528237), but lists no keywords and does not say when they come.
- `measured`: no source may be measured for Micro Focus (scope `MF`), so it is refused.
- `unguaranteed`: the value `as-written`; the text and the host variables go to the driver as they are, with the warning of the point, and the program gets what the driver answers, or what `other-sql` says.
- Tests: `dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913` (crates/cobaltite-rules), `dynamic_sql_through_odbc_usq064` (crates/cobaltite-interp/tests/sql, with PostgreSQL: each case at both levels), `dynamic_sql_with_other_sql_usq064` (the same place, with answers).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ065`: EXECUTE of OpenESQL through ODBC, or OPEN of a cursor of a prepared statement, while the current connection is another than the one where PREPARE prepared the statement. No page says at which of the two it runs: only a cursor declared `AT` a database switches to its connection (DECLARE CURSOR, HRDBRHESQL08). It is refused at every level, as no value is recorded, before the driver is asked.

- Tests: `sql_points_are_refused_at_every_level` (crates/cobaltite-rules), `prepared_at_another_connection_through_odbc_usq065` (crates/cobaltite-interp/tests/sql, with PostgreSQL: OPEN and EXECUTE, default and `unguaranteed`; at the connection of PREPARE both run).

`USQ074`: DESCRIBE, DESCRIBE CURSOR or PREPARE INTO of OpenESQL through ODBC of a column whose SQLTYPE or SQLLEN the pages leave open, and DESCRIBE BIND VARIABLES FOR of a parameter, whose SQLNAME no page gives. The SQLDA page names the values of SQLTYPE (HRDBRHESQL18), and the DESCRIBE statement gives SQLLEN only for integers and DECIMAL (BKDBDBDATAS022).

- Open: SQLLEN of BIGINT, for which the page gives "1, 2, 4, or 18"; SQLLEN of a date, a time and a timestamp; floating-point and long columns; columns which the driver gives as Unicode (`SQL_WCHAR` and the others); a column whose nullability the driver does not know; SQLNAME of an input parameter of DESCRIBE BIND VARIABLES FOR (HRDBRHESQL0C, HRDBRHESQL18); for DESCRIBE CURSOR the precision and the scale of a NUMERIC of PostgreSQL which has none declared, or of which the driver does not tell whether it has. SQLLEN has those of the result (BKDBDBDATAS022), and the driver gives its default, 28 and 6, or those of the rows read so far. A `CAST` in the query to a NUMERIC with a precision settles it.
- Default: refused before the SQLDA is touched.
- `unguaranteed`: the value `by-name`, with the warning of the point. The SQLTYPE of the same name as the ODBC type (ESQL-BIGINT 492, ESQL-REAL 482, ESQL-DOUBLE 480, ESQL-LONGVARCHAR 408, ESQL-WCHAR 1080, ESQL-WVARCHAR 1090, ESQL-WLONGVARCHAR 1100); SQLLEN 8 for BIGINT, 4 for REAL, 8 for DOUBLE, the length of the column for characters and for dates and times as characters, 6, 6 and 16 for their records; the odd SQLTYPE when the nullability is not known; for a parameter its position as SQLNAME, as for a derived column (HRDBRHESQL18); for such a NUMERIC what the driver gives at that moment.
- Tests: `dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913` (crates/cobaltite-rules), `sqlvars_of_odbc_types_hrdbrhesql18` (crates/cobaltite-description), `describe_through_odbc_usq074_usq075` (crates/cobaltite-interp/tests/sql, with PostgreSQL: BIGINT and DATE, default and `unguaranteed`), `describe_bind_variables_through_odbc_hrdbrhesql0c` (the same, SQLNAME of a parameter), `describe_cursor_of_a_numeric_through_odbc_usq074_bkdbdbdatas022` (the same, NUMERIC), `precision_of_a_numeric_through_odbc_bkdbdbdatas022` (crates/cobaltite-description).

`USQ075`: DESCRIBE or PREPARE INTO of OpenESQL of a date, a time or a timestamp when neither `BEHAVIOR` nor `DESCRIBEDTCHAR` or `DESCRIBEDTREC` is given. The pages disagree on the default.

- DESCRIBE (HRDBRHESQL0C) and DESCRIBEDTREC (GUID-D9FDAD96) give the records as the default.
- BEHAVIOR (HRDBRHSQLO08) gives `BEHAVIOR=OPTIMIZED` as its default, and DESCRIBEDTCHAR (GUID-158F8CE2) says that `BEHAVIOR=OPTIMIZED` sets `DESCRIBEDTCHAR`.
- Default: refused before the SQLDA is touched. `unguaranteed`: the value `records` (ESQL-DATE-REC 386, ESQL-TIME-REC 390, ESQL-TIMESTAMP-REC 394), with the warning of the point.
- Tests: as for `USQ074`; with `DESCRIBEDTREC` or `DESCRIBEDTCHAR` the point is not met.
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ072`: SET CONNECTION of OpenESQL to a name of no connection, or a statement `AT` such a name. The page gives both -19701 and -19702 for a program which "refers to a connection which does not exist", each with the text "Connection name not found" among its two, and does not say which one comes (hqm1742952528237). By default it is refused before anything runs.

- The SET CONNECTION pages of Visual COBOL 3.0 to 12.0 (yfj1742952516683, HRDBRHESQL0W) and Enterprise Developer 2.1 to 11.0 name no error.
- `measured`: no source may be measured for Micro Focus (scope `MF`), so it is refused.
- `unguaranteed`: the value `minus-19701`; SQLCODE -19701, "Connection name not found", with the warning of the point, as the other text of -19702 is about closing a connection. The current connection stays as it was.
- Tests: `set_connection_to_no_connection_of_openesql_yfj1742952516683` (crates/cobaltite-rules), `set_connection_through_odbc_yfj1742952516683` (crates/cobaltite-interp/tests/sql, with PostgreSQL: before any CONNECT and after one, both levels).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ079`: which option of the driver `SCROLL` or `OPTIMISTIC` of OpenESQL through ODBC picks. `SCROLL` "selects a scroll option, other than FORWARD, that is supported by the driver", and `OPTIMISTIC` "selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by the driver" (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0). Where the driver supports more than one, no page says which.

- Met at `OPEN`, by `SCROLL` or `OPTIMISTIC` of DECLARE CURSOR, `RO_CURSOR=SCROLL`, `UPD_CURSOR=SCROLL` or `UPD_CONCURRENCY=OPTIMISTIC`. psqlODBC has `KEYSET` and `STATIC`, so `SCROLL` meets it; it has only `OPTCC`, so `OPTIMISTIC` does not.
- Default: refused before the query runs. `measured`: no source may be measured for Micro Focus (scope `MF`), so it is refused.
- `unguaranteed`: the value `first-supported`, with the warning of the point: the first which the driver supports of `KEYSET`, `STATIC` and `DYNAMIC`, and `OPTCC` before `OPTCCVAL`.
- Not the point: a driver which supports one of them, which is taken, and one which supports none, which is refused at every level.
- Tests: `scrollable_cursors_through_odbc_wyi1742952484157` (crates/cobaltite-interp/tests/sql, with PostgreSQL: `SCROLL` at the default, `measured` and `unguaranteed`), `scroll_and_optimistic_options_through_odbc_vrs1742952484075` (crates/cobaltite-description: the choice of both), `option_of_the_driver_of_openesql_vrs1742952484075` (crates/cobaltite-rules).
- The search is in [evidence.md](evidence/sql.md#openesql-cursor-options-t0539).

`USQ076`: a program of Pro*COBOL which looks at SQLERRD(5), the offset of a parse error, where the guide does not settle what it has. The guide counts the offset in "the SQL statement" and gives 0 after a statement without a parse error (Programmer's Guide 19, 8.3.3.4 "Parse Error Offset", p. 8-7 and 8-8). Cobaltite sets SQLERRD(5) where that settles it, and decides the point in three cases. Refused, SQLERRD(5) is not known after the statement: the program goes on and ends where it looks at it, also in a copy of the SQLCA as a whole, and in `run`, compiled programs and Java alike ([The SQLCA as a whole](using/input/sql.md#the-sqlca-as-a-whole)). The three cases:

- A statement which the guide does not say Oracle parses: "Statements parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT" (10.2, 8-20), and the others of `USQ028` (CLOSE, DESCRIBE, the statements of LOBs, ...). Whether Oracle, or SQLLIB, sets SQLERRD(5) then is not known.
- A parse error whose offset the database gives in another text than the statement as the program has it, such as one whose host variables went as bind variables: no guide gives the text which the precompiler sends Oracle, and the offset of ODPI-C counts bytes of the text which the client sent.
- An error for which the database gave no offset: one of SQLLIB, of host tables (whose offset is that of a row), or of the interpreter of PL/SQL.
- `measured`: no source may be measured for the precompiler (scope `SQL`), so it is refused.
- `unguaranteed`: the value `database-or-zero`; the offset which the database gave, and 0 where it gave none, with the warning of the point.
- Not the point: a program which does not look at SQLERRD(5); it gets SQLERRD(5) where it is known, and it is left as it is otherwise. With answers, an error without `parse-offset` refuses a program which looks at SQLERRD(5) ([SQL](using/input/sql.md)).
- Tests: `sqlerrd5_parse_error_offset_8_3_3_4_usq076` (crates/cobaltite-interp/tests/sql/cases.rs, which the Java runtime runs too: answers with and without `parse-offset`, FETCH, CLOSE and COMMIT at the default level, `measured` and `unguaranteed`, OPEN, a write only, MODE=ORACLE and ANSI, the end where the program looks at it), `sqlerrd5_through_the_sqlca_8_3_3_4_usq076` (the same file: MOVE SQLCA, then the copy; not yet in Java, which ends at the MOVE), `parse_error_offset_8_3_3_4_usq076` (crates/cobaltite-rules/tests/unspecified_sql.rs) and `parse_error_offset_in_sqlerrd5_8_3_3_4` (apps/cobaltite-cli/tests/oracle.rs, with the database, `run` and Java: ORA-00942 of a static DELETE and of EXECUTE IMMEDIATE, a DELETE with a bind variable, refused where the program looks at SQLERRD(5) after it, CONNECT and COMMIT) and `parse_error_offset_without_offset_8_3_3_4_usq076` (the same file: an INSERT of a host table and a block run by the interpreter of PL/SQL, errors without an offset, at the default level, `measured` and `unguaranteed`).
- A statement for a file after a refused statement uses only the storage of its file. OPEN, WRITE and CLOSE go on, and the program ends where it reads SQLERRD(5), also in WRITE ... ADVANCING SQLERRD(5) LINES; the same after `USQ035` (`file_statements_after_sqlerrd5_not_known_8_3_3_4_usq076`, crates/cobaltite-interp/tests/sql/cases.rs, which the Java runtime runs too). Its bytes as a RELATIVE KEY, an item of RECORD VARYING DEPENDING ON or one of ASSIGN TO DYNAMIC end the program at the file statement which reads them (`file_statements_reading_sqlerrd5_not_known_end_there_8_3_3_4_usq076`, the same file). The other statements for files, READ, REWRITE, DELETE, START, SORT, RELEASE, RETURN and a line of a report, go on too (`file_statements_go_on_while_a_parameter_is_not_known`, the same file).
- EXEC SQL INCLUDE SQLCA alone is no look at SQLERRD(5): a program with it goes on, and one which looks at SQLERRD(5) ends there at the default level and `measured`, compiled too (`parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076`, apps/cobaltite-cli/tests/compile.rs).
- In Java, an error of a statement which the Java runtime sent in another text (a block, which it wraps; bind variables which go as bytes; a query with a LONG column) is refused where the program looks at SQLERRD(5), "not supported in Java yet".
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ118`: a program of Pro*COBOL looks at SQLERRD(3), the rows processed, after a statement which failed. The guide calls it "undefined, with one exception", an error in a table operation (Programmer's Guide 10.2, 8-9; 23, 8-9). The guide has a paragraph which tests it after an error of a DELETE (10.2, 8-13; 23, 8-15), but does not tell its value. `USQ119`: it looks at it after CALL, CREATE MATERIALIZED VIEW ... AS SELECT or EXPLAIN PLAN which ended well, of which no guide tells which rows count.

- Refused, SQLERRD(3) is not known after the statement: the program ends where it looks at it, also a compiled one ([SQLERRD(3) after an error](using/input/sql.md#sqlerrd3-after-an-error)).
- `measured`: no source may be measured for the precompiler (scope `SQL`), so it is refused.
- `unguaranteed`: `zero`, with a warning for each such statement of a program which looks at the field anywhere: a statement which failed changed nothing, and the guide names no rows of the others.
- Not the points: ORA-01405 (`USQ032`) and SQL-02112 of host tables (`USQ035`); an error of host tables, where the rows before it are known or the answer needs `row-count` or `rows`; CREATE TABLE ... AS SELECT, where the rows processed count (README of Pro*COBOL 10.1 and 11.1, bug 414298) and the answer needs `row-count`; statements which process no rows, with 0; a program which only gives SQLERRD(3) a value.
- Statements of SQLLIB alone, as those of descriptors and LOBs and ALLOCATE, keep the value which was there: not yet settled which of the two points they are.
- Tests: `rows_processed_after_a_failure_are_undefined_8_9_usq118`, `rows_processed_by_call_and_create_as_select_8_9_usq119` and `rows_processed_after_a_definition_statement_a_reading_the_manuals_do_not_tell` (crates/cobaltite-interp/tests/sql/cases.rs, which the Java runtime runs too: all levels), `rows_processed_not_known_stop_a_compiled_program_8_9_usq118_usq119` (apps/cobaltite-cli/tests/compile.rs), `sqlerrd3_not_known_usq118_usq119` (registry).
- The search is in [evidence.md](evidence/sql.md#procobol-exec-sql-points).

`USQ056`: a block of PL/SQL, run by the PL/SQL interpreter or by the database, gives a text bind variable a value longer than the bind of the client, with NLS_LANG in another character set than the database. Both bind such a variable as a VARCHAR2 sized to the value which goes in, or to the declared length of a `PIC X` where that is longer (at most 32767 bytes): 8191 characters of the set of NLS_LANG where its bytes fit them, else 32767 bytes, else a dynamic buffer of ODPI-C, which the database takes as a LONG and the interpreter refuses; and no manual tells how large PL/SQL makes it or what becomes of a longer value (OCI Programmer's Guide 19c, GUID-2A4C92CD). It is refused by default, after the block and before any host variable gets a value; `measured` cuts the value as Oracle Database Free 23.26.4 does, with a warning that names the point.

- Measured on Oracle Database Free 23.26.4 at databases in AL32UTF8 and JA16SJIS, with NLS_LANG in each set: the value comes back cut to the whole characters within the bytes of the client bind (16382 bytes for JA16SJIS, 8191 for US7ASCII), without an error ([interpreters.md](using/input/interpreters.md#the-interpreter-of-plsql)).
- Through the database itself (`plsql = "database"`) Cobaltite sees only the value which Oracle gave back. One with more bytes than the client bind of that variable less one character of NLS_LANG (more than 8190 bytes in US7ASCII where the value and the declared length of a `PIC X` are within 8191 bytes, more than 32766 where one of them is longer) may be a cut one, so it is the point, after the block; a shorter one was not cut and runs. A variable whose value went in with more than 32767 bytes has a dynamic buffer, which takes what the block gives whole, and is never the point (`give` at 40000 bytes in `a_text_bind_sized_to_its_value_guid_2a4c92cd`, tests/oracle.rs; Java refuses such a block before it runs). `measured` gives the value as Oracle gave it.
- Java does the same: the JDBC driver gives the whole value, which Java cuts as OCI does (a character which NLS_LANG lacks counts as the one byte of its replacement) before the point decides. Its local variables of a text in a block have the bytes which PL/SQL has through OCI, so that a longer value ends with ORA-06502 there too; a CALL whose procedure gives more than those bytes is refused, by run (ODPI-C gives DPI-1037 with ORA-01406) and by Java, with the same message.
- The elements of a host table of VARCHAR2 in a block are the point too. The database path binds them as a PL/SQL table of VARCHAR2(8000), or of 32767 bytes where an element or its declared length needs more, and with NLS_LANG in another set Oracle gives a longer element back cut to the whole characters within 8000 times the widest character of NLS_LANG (8000 bytes in US7ASCII, 16000 in JA16SJIS, 24000 in UTF8, 32000 in AL32UTF8), without an error; in the same set it does not cut. An element as long as its bind is the point after the block, in run and in Java (`a_text_bind_cut_in_a_host_table_usq056_t0535`, tests/oracle.rs, both levels). The interpreter gives the elements the same sizes and cuts them the same way (`a_text_bind_cut_in_a_host_table_usq056`, cobaltite-interp, both levels).
- `unguaranteed`: no choice.
- A run ended by the refusal commits nothing more: the SQL which the block ran is rolled back, as for every refusal, unless the block committed it itself.
- Tests: `a_text_bind_cut_usq056` and `a_text_bind_cut_once_for_each_element_usq056` (cobaltite-interp, both levels; the second for dynamic SQL run once for each element of host tables), `a_text_bind_cut_by_the_interpreter_usq056` (tests/oracle.rs, both levels, and the row which the block inserted is not kept after the refusal), `a_text_bind_cut_usq056_with_the_database_t0506` (tests/oracle.rs: the database path at both levels for 8192 and 8191 bytes, for a block with a host table and for a CALL, 8190 bytes not refused, a CALL beyond the bind of PL/SQL; run and Java), `a_text_bind_of_a_block_has_the_declared_length_t0571` (tests/oracle.rs: 32767 bytes into a `PIC X(32767)`, both levels, run and Java), `a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd` (cobaltite-java: the sizes and the check of Java), `a_text_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd` (registry).
- The search is in [evidence.md](evidence/sql.md#procobol-a-text-bind-cut-usq056-t0455-2026-12-25).

`USQ068`: a block of PL/SQL gives a national bind variable (PIC N) a value longer than the bind of the client, through the database (`plsql = "database"`). The database path binds it as an NVARCHAR2 of 8191 characters in the UTF-8 of the connection, 32764 bytes, where the value which goes in fits them, else in a dynamic buffer of ODPI-C; and no manual tells how large it is or what becomes of a longer value (OCI Programmer's Guide 19c, GUID-2A4C92CD). It is refused by default, after the block and before any host variable gets a value; `measured` gives the value as Oracle Database Free 23.26.4 gave it, with a warning that names the point.

- Measured on Oracle Database Free 23.26.4 at databases in AL32UTF8 and JA16SJIS, with NLS_LANG unset, US7ASCII, UTF8 and JA16SJIS: unlike a text, the cut happens in every character set. 10922 characters U+30A2 (32766 bytes of UTF-8) come back as 10921, without an error, and so do 10923 and 16383. Only the measuring test with US7ASCII, which connects without NLS_NCHAR, got 10922 for 16383; run, with NLS_NCHAR in AL16UTF16 as PIC N needs, gets 10921 in every one of the four sets. 16383 characters of ASCII come back whole, and 16384 are ORA-06502 (the 32767 bytes of an NVARCHAR2 of PL/SQL).
- Cobaltite sees only the value which Oracle gave back. One with more than 32760 bytes of UTF-8 (the bind less the widest character) may be a cut one, so it is the point; a shorter one was not cut and runs. A variable whose value went in with more than 32764 bytes has a dynamic buffer and is never the point; Java refuses such a value before anything is sent.
- Java refuses by default with the same message, which names the 32760 bytes, not the length that came back. The JDBC driver gives Java the whole value, so with `measured` Java cuts it to the whole characters within 32764 bytes of UTF-8. That is what run gets with NLS_LANG in AL32UTF8, US7ASCII, UTF8 or JA16SJIS; with NLS_LANG in another set, not measured, Java refuses the value after the block, before any host variable gets a value ("not supported in Java yet"). Its local variable of a national text in a block is an NVARCHAR2 of 16383 characters, as PL/SQL has through OCI.
- `unguaranteed`: no choice.
- Tests: `a_national_bind_cut_usq068_with_the_database_t0535` (tests/oracle.rs: both levels in five sets of NLS_LANG, the row of the block not kept after the refusal, 11000 characters of ASCII not refused; run and Java), `host_tables_and_national_binds_in_each_character_set_t0535` (the measurement, and that each value Oracle cut is caught), `a_national_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd` (registry).
- The search is in [evidence.md](evidence/sql.md#procobol-host-tables-and-national-binds-cut-usq056-usq068-t0535-2026-12-25).

`USQ060` to `USQ062`: LOB COPY and LOAD FROM FILE of more than 0 into a LOB of a table opened READ ONLY, into one whose row the statement which got it did not lock (FOR UPDATE), or into a temporary LOB opened READ ONLY. The guide calls these errors without saying which (Pro\*COBOL Programmer's Guide 10.2, 13-5, 13-15), and so does DBMS_LOB, the equivalent (13-4; PL/SQL Packages and Types Reference 19, DBMS_LOB, OPEN GUID-28A86576, Operational Notes GUID-04F68159). They are refused by default; `measured` does what Oracle Database Free 23.26.4 does, with a warning; `unguaranteed` refuses, as no choice is recorded.

| Point | Statement | Oracle Database Free 23.26.4 |
|---|---|---|
| `USQ060` | COPY or LOAD FROM FILE of more than 0 into a LOB of a table opened READ ONLY | ORA-22294 "cannot update a LOB opened in read-only mode"; the LOB stays open and as it was |
| `USQ061` | COPY or LOAD FROM FILE of more than 0 into a LOB whose row is not locked | ORA-22920 "row containing the LOB value is not locked prior to update"; the LOB stays as it was |
| `USQ062` | COPY or LOAD FROM FILE of more than 0 into a temporary LOB opened READ ONLY | ORA-24823 "The write operation is not allowed for read-only LOB", also before ORA-22289 of a BFILE which is not open; the LOB stays open and as it was |

- Measured with DBMS_LOB.COPY and LOADFROMFILE, which `run` with a database sends, in SQL\*Plus and in a program, for a CLOB and a BLOB.
- What comes first, as measured: an amount of 0 (ORA-21560); then a BFILE which is not open (ORA-22289, `USQ008`) or a file which does not exist; then READ ONLY; then the lock. A LOB opened READ ONLY whose row is not locked is `USQ060`.
- COPY with nothing left of the source (its offset after its end, or an empty source) is the same points with the same values: the guide says only that reaching the end of the source is no error (13-10, 13-14), while a LOB opened READ ONLY or a row not locked is still an error (13-15, 13-5), and DBMS_LOB.COPY gave them before ORA-22994 of an offset after the end. LOAD FROM FILE from an offset after the end of the file gives ORA-22994 first, at every level: the Database Error Messages name it (19, 84-38), and LOADFROMFILE gave it before ORA-22294 and ORA-22920.
- Also refused at every level: a LOB whose row the statement which got it did not lock, when another statement of the transaction may have locked it (any but a query without FOR UPDATE, FETCH, CLOSE, the LOB statements, ALLOCATE, FREE, CONNECT, COMMIT, ROLLBACK, SAVEPOINT, DESCRIBE and PREPARE). The database looks at the lock of the row when the LOB is written, whichever statement took it: a locator got without FOR UPDATE was written after a SELECT ... FOR UPDATE or an UPDATE of its row, before or after it was got, and got ORA-22920 after a SELECT ... FOR UPDATE of another row. COMMIT and ROLLBACK end this, ROLLBACK TO SAVEPOINT does not. A dynamic statement of which only part of the text is known counts as one which may lock. Each runtime context has its own connection (12-6), so this is kept for each context and database.
- ERASE, TRIM, WRITE and APPEND into such a LOB were not measured and stay refused at every level.
- The texts were measured with NLS_LANG in AMERICAN. With another language in NLS_LANG `measured` refuses too.
- With `[database]` and `connect` these statements go to the database, and no point is decided.
- Java does the same, and tells the warning when the run ends.
- Tests: `lob_read_only_and_unlocked` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: default, `unguaranteed`, `measured`, the order, nothing left, the refusals at every level, ROLLBACK, a savepoint, two contexts, NLS_LANG in JAPANESE), `lob_lock_after_a_text_known_in_part_13_5` (the same file), `lob_points_measured_on_oracle_free_13_14_13_16` (crates/cobaltite-rules/tests/unspecified_sql.rs), `lob_points_measured_usq060_usq061` (apps/cobaltite-cli/tests/oracle.rs: the database, the answers at both levels, Java with both).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ067`: a statement after COMMIT or ROLLBACK ... RELEASE and before CONNECT. RELEASE "logs off the database" (Pro\*COBOL Programmer's Guide 10.2, 3-11, 3-12), and a program must log on before it queries or changes data (3-1), but no page says what a statement then gives. It is refused by default, before anything goes to the answers or the database; `unguaranteed` ends the statement with ORA-01012 and executes nothing.

- Which statements: every one that reaches run time, but CONNECT and those which only allocate or free memory or move values of a descriptor: ALLOCATE, FREE, CONTEXT ALLOCATE, CONTEXT FREE, ENABLE THREADS and the statements of descriptors of ANSI dynamic SQL (Table E-2, E-3). ENABLE THREADS has to be the first executable statement (12-6), and the examples of 12-8 execute CONTEXT ALLOCATE before CONNECT. Declarations, WHENEVER and CONTEXT USE do not reach run time. The statements of LOBs are included, FILE CLOSE ALL too.
- The session is that of the database of AT and of the runtime context: RELEASE of one leaves the others logged on, and CONNECT to it logs on again. The statements of LOBs take AT too (E-42 to E-50); FETCH, CLOSE and GET NEXT RESULT SET have none and are at the database of the DECLARE of their cursor, as OPEN is (3-5).
- `measured`: SQLLIB cannot be measured on Oracle Database Free, so it is refused.
- `unguaranteed`: the value `ora-01012`: SQLCODE -1012, SQLSTATE 72000 (Table 8-4, 8-23 to 8-26), SQLERRMC "ORA-01012: not logged on", with the warning of the point. Its cause in Oracle Database Error Messages (8.0.5 15-73, 19 and 21 72-15) is "A host language program issued an Oracle call ... without being logged on to Oracle". The text is that of NLS_LANG in AMERICAN; with another language the statement is refused at every level.
- With the database as with the answers: nothing is sent.
- Java does the same, and tells the warning when the run ends.
- Tests: `statements_after_release_3_11_3_12` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: default, `measured`, `unguaranteed`, NLS_LANG in JAPANESE, the statements which still run, AT, AT of LOB statements, FETCH and CLOSE of a cursor at another database, runtime contexts), `statement_after_release_3_1_3_11_3_12` (crates/cobaltite-rules/tests/unspecified_sql.rs), `a_statement_after_release_usq067` (apps/cobaltite-cli/tests/oracle.rs: the database, both levels, Java with JDBC).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ077`: FETCH of a cursor of Pro\*COBOL which is not open, and CLOSE of one which was never opened. "You cannot fetch from a closed cursor" (Pro\*COBOL Programmer's Guide 10.2, 5-11; E-10), but no page says what such a FETCH gives. It is refused by default, before anything goes to the answers or the database, whatever closed the cursor. Where the OPEN had the error of a row [fetched ahead](using/input/databases.md#rows-fetched-ahead), the message names `PREFETCH`.

- Which statements: a FETCH of a cursor never opened, whose last OPEN failed (also where it was open before), closed by CLOSE, or ended by COMMIT or ROLLBACK as the precompiler options have it (3-11, 3-12, 14-11; CWH_SQL99, 11.2 What's New xxvii); a CLOSE of a cursor never opened or whose OPEN failed.
- Settled, not the point: a CLOSE of a cursor which CLOSE, COMMIT or ROLLBACK closed ends with 0 with MODE=ORACLE or ANSI13 and with SQL-02114, SQLSTATE 24000, with MODE=ANSI or ANSI14. SQL-02114 is of "a cursor that was already CLOSEd with MODE={ANSI|ANSI14}", and "A CLOSEd cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}" (Oracle Database Error Messages 19 154-2, 21 158-2; G 14-22; Table 8-4 on 8-24; Precompilers 1.8, Table 6-4: "no error" with MODE=ORACLE).
- Not the point either: a cursor freed by RELEASE (refused at every level); a FETCH of a cursor FOR UPDATE or of CURRENT OF which COMMIT or ROLLBACK ended, whose "Fetch out of Sequence error" the database gives (3-16); a cursor which REQUEST BEGIN or END may have ended. These take an answer, or go to the database.
- With MODE=ANSI or ANSI14 a CLOSE of a cursor never opened is refused at every level: no page calls such a cursor closed, so both SQL-02114 and 0 would be guesses.
- `measured`: SQLLIB, which answers these statements, cannot be measured on Oracle Database Free, so it is refused.
- `unguaranteed`: the value `ora-01001`, with the warning of the point. It does what Cobaltite did before:
  - With the database a FETCH ends with SQLCODE -1001, SQLSTATE 24000 (Table 8-4 on 8-24) and "ORA-01001: invalid cursor" (Oracle Database Error Messages 19 72-13, 21 72-14), which Cobaltite gives without asking the database. That text is of NLS_LANG in AMERICAN; with another language the FETCH is refused at every level.
  - With the database a CLOSE ends with 0.
  - With the answers the answer of the description is taken; without one the statement still needs it.
- Java does the same, and tells the warning when the run ends.
- Tests: `statements_on_a_closed_cursor_usq077_5_11_e_10` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: each cause at the default and `measured`, a failed OPEN, COMMIT and ROLLBACK with CLOSE_ON_COMMIT=YES, FOR UPDATE, CLOSE again with MODE=ORACLE, ANSI13, ANSI and ANSI14, RELEASE, `unguaranteed`), `closed_cursor_statement_5_11_e_10` (crates/cobaltite-rules/tests/unspecified_sql.rs), `statements_on_a_closed_cursor_usq077` (apps/cobaltite-cli/tests/oracle.rs, `run` and Java with the database: default, `unguaranteed`, NLS_LANG in JAPANESE).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ080`: whether COMMIT or ROLLBACK closed a cursor of Pro\*COBOL with MODE=ANSI14 or ISO14 and no CLOSE_ON_COMMIT. The pages of every guide since 8.0 disagree. The next OPEN, FETCH or CLOSE of the cursor is refused by default, before anything goes to the answers or the database.

- Closed: "If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed" (Pro\*COBOL Developer's Guide 26, 3.6, LNPCB-GUID-F6D78EC6), and the same of ROLLBACK (3.7, LNPCB-GUID-C323E4D2).
- Open: MODE=ANSI14 sets CLOSE_ON_COMMIT=NO (Table 14-1, LNPCB-GUID-B8F5D2F9), which closes only the cursors of FOR UPDATE and CURRENT OF (14.8.6, LNPCB-GUID-839B1E64).
- Why it matters: OPEN of an open cursor is SQL-02117, FETCH gives a row only from an open one, and CLOSE of a closed one is SQL-02114.
- After a data definition statement, which commits, the same.
- Settled, not the point:
  - CLOSE_ON_COMMIT=YES or NO which counts for the program, at the level of MODE or a higher one.
  - MODE=ANSI (closed), MODE=ANSI13 and MODE=ORACLE (open).
  - A cursor FOR UPDATE or of CURRENT OF, and one WITH HOLD: both readings agree (at ROLLBACK with CWH_SQL99=NO they do not, and it is the point).
  - A cursor which was closed before the COMMIT, or which RELEASE freed.
- `measured`: SQLLIB closes the cursors, not the database, so Oracle Database Free cannot tell it, and it is refused.
- `unguaranteed`: the value `closed`, with the warning of the point. Cobaltite follows chapter 3, as with MODE=ANSI: OPEN opens the cursor, CLOSE is SQL-02114, and FETCH is the point `USQ077`.
- Java does the same, and tells the warning when the run ends.
- Tests: `cursor_after_commit_with_mode_ansi14_usq080` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: OPEN, FETCH and CLOSE after COMMIT, ROLLBACK and CREATE at the default, `measured` and `unguaranteed`, and the settled cases), the test of the same name in apps/cobaltite-cli/tests/oracle.rs (`run` and Java with the database), `ansi14_close_on_commit_lnpcb_guid_f6d78ec6` (crates/cobaltite-rules/tests/unspecified_sql.rs).
- The search is in [evidence.md](evidence/sql.md#procobol-ansi14-close-on-commit-t0574).

`USQ081` to `USQ088`: OpenESQL through ODBC, where it cuts a value to fit its host variable, with host tables, and with a double for `COMP-1`. The pages say what happens in the usual case and leave these open. Each is refused where it is met, before the host variables change, but `USQ086`, which takes 0 and 00000 at `unguaranteed`; `USQ085` is retired.

- `USQ081`: the indicator of a text or binary value which is cut (The SQLCA Data Structure, iaf1742952518103 of Visual COBOL 12.0; GUID-54084BF1 of 11.0).
- `USQ082`: a text which is not ASCII and is cut, where a character may not fit whole.
- `USQ083`: `SQLERRMC` after such a cut, whose message would be the driver's (fne1742952527671), but Cobaltite cut the value, not the driver. The program ends where it looks at the text.
- `USQ084`: a cut together with another SQLCODE or warning, such as +1, `21000` and `SQLWARN4` of a `SELECT INTO` of two rows, or a NULL without an indicator in the same row of a `FETCH`.
- `USQ086`: a `SELECT INTO` host tables which finds fewer rows than the elements it is for, but some (SELECT INTO, HRDBRHESQL0T): no page gives the SQLCODE. At `unguaranteed` 0 and 00000 are used, with no warning, and an answer of the description which tells its `sqlcode` keeps its ending. `USQ085`, more rows, is settled by the pages and retired (below).
- `USQ087`: an error of the driver for one set of the elements of host tables after the sets before it ran (`PARAMARRAY`, HRDBRHSQLO0V). Those sets did run, as the error comes only when the driver executes the set.
- `USQ088`: a floating point column beyond the largest value of `COMP-1` for a `COMP-1` host variable (HRDBRHESQL0T: the host variable "must be compatible with the value assigned to it").
- No value: `measured` has no source (scope `MF`), `unguaranteed` no choice, so every level refuses `USQ081` to `USQ084`, `USQ087` and `USQ088`. `USQ086` has 0 and 00000 at `unguaranteed`, with no warning.
- Tests: `host_tables_through_odbc_hrdbrhesql0k` (`USQ084`, `USQ086`, `USQ087`), `texts_cut_through_odbc_iaf1742952518103` (`USQ081` to `USQ084`), `binary_columns_through_odbc_guid_54084bf1` (`USQ081`), `floating_point_through_odbc_uie1742952528511` (`USQ088`) (crates/cobaltite-interp/tests/sql/cases.rs, through ODBC with PostgreSQL, at the default and at `unguaranteed`); `select_into_host_tables_fewer_rows_usq086` (the answers, interpreter and Java, at the default, `measured` and `unguaranteed`); `openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t` (crates/cobaltite-rules/tests/unspecified_sql.rs).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ089`: a `FETCH` into host tables of OpenESQL which gets some rows, but fewer than the elements it is for (the smaller of the size of the tables and `FOR`). FETCH (HRDBRHESQL0I of Visual COBOL 11.0) gives 100 when "there are no more rows to fetch" and `SQLERRD(3)` "the number of rows actually fetched"; no page gives the SQLCODE of this one, nor what the tables get when an error stops it after some rows.

- Refused where it is met, before the tables get anything: from the rows of an `OPEN` in the description of the input, and through ODBC at the end of the rows or by an error of the driver. An answer of the description gives it with its `sqlcode`, and needs one then.
- No value: `measured` has no source (scope `MF`), `unguaranteed` no choice, so every level refuses it.
- Tests: `cursors_of_open_esql` (interpreter and Java), `fetch_into_host_tables_through_odbc_hrdbrhesql0i` (through ODBC with PostgreSQL) (crates/cobaltite-interp/tests/sql/cases.rs, at the default and at `unguaranteed`); `openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t` (crates/cobaltite-rules/tests/unspecified_sql.rs).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ091`: `SET :h = OPTION ...` of OpenESQL. The page draws `OPTION` with an option and a value, as `set :myhostvar option date EUR`, but says only what `CURRENT CONNECTION` and `CURRENT DATABASE` give (SET host_variable, dvh1742952516867 of Visual COBOL 12.0). What the host variable gets, and whether the option is set, is not said.

- Met with a database through ODBC, with a connection or without; refused before the host variable gets anything. With the answers of a description, its answer tells it.
- No value: `measured` has no source (scope `MF`). `unguaranteed` has no choice on purpose: what the host variable gets would be made up, and whether the option is set decides how the dates and times of the later statements are read; no page has anything near either.
- Tests: `set_host_variable_to_option_through_odbc_dvh1742952516867` (crates/cobaltite-interp/tests/sql), `set_option_and_get_diagnostics_of_openesql_dvh1742952516867_ykl1742952515265` (crates/cobaltite-rules).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ092`: `GET DIAGNOSTICS` of OpenESQL where its page does not say what it gives (ykl1742952515265 of Visual COBOL 12.0). What the page settles runs ([openesql.md](using/input/openesql.md#what-runs-through-odbc)); the point is the rest:

- no statement before it;
- `ROW_COUNT` after a statement which ended with an error, which is not `INSERT`, `UPDATE`, `DELETE` or `FETCH`, or whose result set was discarded;
- the records of a statement whose SQLCODE is not 0 and not that of a record of the driver (an error of OpenESQL itself, a value which was cut, no row), also with `ERRORMAP`, which maps the records of the driver ("also applies to GET DIAGNOSTICS statements", SQL Error Mapping, rzl1742952189757);
- a record which there is not;
- `WHENEVER` after it, where the statement before it ended with `NOT FOUND`, an error or a warning: `GET DIAGNOSTICS` leaves that SQLCODE, and no page says whether `WHENEVER` acts on it again (HRDBRHESQL12 of 11.0). `WHENEVER` for another condition, which does not hold either way, and `CONTINUE` do not meet it.

All of them are refused before a host variable gets anything, but `WHENEVER`, which comes after it.

- No value: `measured` has no source (scope `MF`). `unguaranteed` has no choice on purpose: `ROW_COUNT`, `NUMBER`, the SQLCODE and the SQLSTATE are what the program decides by, and made-up ones would send it a wrong way without a sign; whether `WHENEVER` acts again decides which paragraphs run.
- Tests: `whenever_after_get_diagnostics_hrdbrhesql12` (crates/cobaltite-description), `get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`, `get_diagnostics_through_odbc_ykl1742952515265` (crates/cobaltite-interp/tests/sql, the second with PostgreSQL), `set_option_and_get_diagnostics_of_openesql_dvh1742952516867_ykl1742952515265` (crates/cobaltite-rules).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ094`: `MESSAGE_TEXT` of `GET DIAGNOSTICS` of OpenESQL after a statement which ended well. "In most cases when a statement executes successfully, only one record is generated", and the example of the page displays the message of each record, but no page says which message that one has (ykl1742952515265 of Visual COBOL 12.0).

- Default: refused before a host variable gets anything; `measured` has no source (scope `MF`).
- `unguaranteed`: `spaces`, with a warning. The driver gives no record, so no message, after such a statement, and an error map which suppresses a message gives spaces too (rzl1742952189757). The loop of the example then runs.
- Tests: `get_diagnostics_without_a_connection_through_odbc_ykl1742952515265` (crates/cobaltite-interp/tests/sql), `message_of_get_diagnostics_after_success_ykl1742952515265` (crates/cobaltite-rules).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ098`, `USQ099` and `USQ100`: `SET OPTION` of dates and times of OpenESQL. The page draws `DATE`, `TIME`, `DATEDELIM`, `TIMEDELIM`, `TSTAMPSEP` and `DETECTDATE` with their values and leaves the rest to the pages of the directives (zao1742952516965 of Visual COBOL 12.0). What runs is in [openesql.md](using/input/openesql.md#set-option-of-dates-and-times).

- `USQ098`: whether it is for its source file, as those directives are ("Behavior at run time: Source file"), or for the run unit. Refused where a statement gets or sends a date, a time or a timestamp which would differ, before anything of it is given; not where the two are the same. `unguaranteed`: `source-file`.
- `USQ099`: `DATE DEFAULT` or `TIME DEFAULT` where the directive gave another format than `ODBC`. Refused before the statement runs. `unguaranteed`: `directive`, as `SET TRACELEVEL DEFAULT` "Resets the trace setting to the value set by the SQL TRACELEVEL directive" (dkf1742952517148).
- `USQ100`: `TIME EXTERNAL`, which the page of `TIME` does not have (lnr1742952483182). No value on purpose: the format would be made up.
- `measured` has no source (scope `MF`).
- Tests: `set_option_in_another_source_file_zao1742952516965_usq098`, `set_option_of_dates_refused_zao1742952516965_usq099_usq100` (crates/cobaltite-interp/tests/sql, interpreter and Java), `options_diagnostics_and_for_of_openesql_zao1742952516965_bkdbdbhostu002` (crates/cobaltite-rules), as for the next three.
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ101`: `ROW_NUMBER`, `DB2_ROW_NUMBER` and `COLUMN_NUMBER` of `GET DIAGNOSTICS` of OpenESQL for a record which has no row or no column (ykl1742952515265 of Visual COBOL 12.0).

- Default: refused before a host variable gets anything; `measured` has no source (scope `MF`).
- `unguaranteed`: `odbc`, the numbers of `SQLGetDiagField`: -1 for none, -2 where the driver does not know it, with a warning.
- Tests: `get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`, `dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265` (crates/cobaltite-interp/tests/sql).

`USQ102`: `CONNECT` through ODBC with a connection string which names the application or the workstation itself, after `SET OPTION APPLICATION` or `HOST` (zao1742952516965, bcj1764777205979 of Visual COBOL 12.0). No page says which of the two is passed.

- Refused at every level, before the driver is asked. No value on purpose: the database may give rights or keep accounts by that name.
- Tests: `application_of_connect_through_odbc_zao1742952516965` (crates/cobaltite-interp/tests/sql, PostgreSQL), `application_and_host_of_set_option_zao1742952516965` (crates/cobaltite-description).

`USQ103`: the SQLCODE of a statement of OpenESQL with `FOR` of 0 or less. "If the value of the FOR clause variable is less than or equal to zero, no rows are processed" (ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0), but no page gives the SQLCODE of that.

- Default: refused before anything is executed; `measured` has no source (scope `MF`).
- `unguaranteed`: `100`, with SQLSTATE `02000` and `SQLERRD(3)` 0, as a statement which finds no row, with a warning. Neither the answers nor the database are asked.
- Through ODBC without a connection it is -19701, as any other statement.
- Tests: `for_of_zero_or_less_bkdbdbhostu002_usq103`, `for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002` (crates/cobaltite-interp/tests/sql).

`USQ110`: a group of two items at level 49 sent through ODBC by a static statement with bytes which are no text, or to a binary column. The pages have the group as a form for `VARCHAR` (xmk1742952487196 of Visual COBOL 12.0) and for `VARBINARY` (`varbin-field3`, tvg1742952540748). The latter names what lets data into binary columns: dynamic SQL statements, `ALLOWNULLCHAR` and SQL TYPE host variables. No page says what a static statement without them sends.

- Text goes as `VARCHAR` to a column of characters. Bytes with x"00", or which are no UTF-8, are refused before the driver is asked, at every level.
- Text to a binary column, as `SQLDescribeParam` tells it, is refused before the statement is executed. With PostgreSQL, ASCII without a backslash is sent, as the column gets the same bytes.
- From `USING` of `EXECUTE` and `OPEN`, with `ALLOWNULLCHAR`, and from `SQL TYPE IS VARBINARY(n)` they are sent as they are.
- Tests: `level_49_group_through_odbc_tvg1742952540748`, `level_49_text_into_binary_columns_through_odbc_tvg1742952540748` (crates/cobaltite-interp/tests/sql, PostgreSQL, default level and `unguaranteed`).

`USQ111`: `INIT` of OpenESQL in a program which starts after a statement of EXEC SQL was executed, or which has `ENTRY`. `INIT` is for "the first SQL program executed in a run unit" (ibk1742952485065 of Visual COBOL 12.0), and no page says what the connection is otherwise.

- The later start is refused at the start of that program, before it executes a statement. A program with `ENTRY` is refused before anything runs. Both are refused at every level.
- Test: `init_in_a_later_program_usq111_ibk1742952485065` (crates/cobaltite-interp/tests/sql, default level and `unguaranteed`).

`USQ112`: a stored procedure which gives a result set to `CALL` or `EXECSP` without a cursor. "You must first declare it using the DECLARE CURSOR statement" (yiw1742952217328 of Visual COBOL 12.0), and no page says what a program without one gets.

- It is known only after the procedure ran. The run ends there at every level. What the procedure changed stays with `AUTOCOMMIT` and is rolled back without it, which the message says.
- PostgreSQL gives the values of `OUT` and `INOUT` parameters as a row; that row is not a result set here. More than one row, or none, is one, also for `:N = CALL` of a function which returns a set.
- Test: `result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l` (crates/cobaltite-interp/tests/sql, PostgreSQL, default level and `unguaranteed`), `changes_of_procedures_through_odbc_hrdbrhsqlo06`.

`USQ113`: the same group with text which has a backslash or a character which is not ASCII, in dynamic SQL or with `ALLOWNULLCHAR`, where the driver does not tell whether the parameter is a binary one. These two let data into binary columns (tvg1742952540748 of Visual COBOL 12.0), and the group is the form for `VARCHAR` too (xmk1742952487196); no page says what is sent then.

- The type is not known with `kind = "mysql"`, for which no driver is checked, and where `SQLDescribeParam` gives a type which is not one of ODBC, or fails for another reason than an error of the statement itself, which is its SQLCODE.
- Default: refused before the statement is executed; `measured` has no source (scope `MF`).
- `unguaranteed`: `varchar`, the text as `VARCHAR`, with a warning. A binary column may then hold other bytes.
- A static statement without `ALLOWNULLCHAR` sends the text as `VARCHAR` at every level and is no part of the point.
- Test: `level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196` (crates/cobaltite-interp/tests/sql, `kind = "mysql"` against PostgreSQL, default level, `measured` and `unguaranteed`).

`USQ114`: `CLOSE` of the cursor of a call which gives no row, or more than one, for the return value and the output parameters. `CLOSE` updates their host variables (OPEN, HRDBRHESQL0L of Visual COBOL 11.0), and no page says what they get then.

`USQ135`: a fraction of a second which is not 0 for a host variable of `SQL TYPE IS TIMESTAMP-RECORD` or `TIMESTAMP-OFFSET-RECORD` of OpenESQL. The item `-FRAC` is "right justified when returned from a SELECT or FETCH statement" (rkz1742952528124 of Visual COBOL 12.0), and no page says of how many digits. `unguaranteed` has the value `digits-of-the-value`: the digits which the value has, so .678 is 678 and .678000 is 678000, with the warning of the point.

`USQ136`: an offset before UTC with minutes, as `-02:30`, for a host variable of `SQL TYPE IS TIMESTAMP-OFFSET-RECORD`. The hours and the minutes are both `PIC S9(4) COMP-5` (iht1742952544101 of Visual COBOL 12.0), and no page says whether `-TZ-MIN` has the sign too. `unguaranteed` has the value `sign-of-the-hour`: `-02:30` is -2 and -30, `-00:30` is 0 and -30, with the warning of the point. The ODBC driver of SQL Server has them so in `SQL_SS_TIMESTAMPOFFSET_STRUCT`; that the record is that structure is not on a page.

- With PostgreSQL such a call is one of a function which returns a set: the values come in the row of the call.
- It is refused at `CLOSE`, at every level, before a host variable gets anything from `CLOSE`. `FETCH` reads the rows before. What the function changed is rolled back without `AUTOCOMMIT`; with it the `CLOSE` of such a cursor is refused anyway.
- There is no value: the first row, the last one, NULL, no change and an error would each be a guess.
- Test: `close_of_a_call_with_other_than_one_row_through_odbc_usq114_hrdbrhesql0l` (crates/cobaltite-interp/tests/sql, PostgreSQL, default level and `unguaranteed`).

`USQ115`: single flags of SQLWARN of Pro\*COBOL, where its pages disagree or the client of Oracle does not tell. A program which does not look at them runs. `run`, a compiled program and Java stop where the program looks at one, or at `WHENEVER SQLWARNING` where no other flag is set. How to write the statement so that it goes on is in [the guide](using/input/sqlca.md#flags-which-are-not-known).

- UPDATE and DELETE without WHERE, static, of EXECUTE IMMEDIATE or at PREPARE: SQLWARN4 and SQLWARN5. There is a warning in "SQLWARN(5)" (Programmer's Guide 10.2, 5-8, E-66; also 9-10), which is SQLWARN5 by its name and SQLWARN4 counted from 0, but SQLWARN4 "is no longer in use" and SQLWARN5 is for CREATE (8-9). With the release 8.0 it is SQLWARN4 (8.0.5, 9-25), which is set.
- A group function in INSERT, UPDATE, DELETE, MERGE, CREATE TABLE ... AS SELECT or CREATE MATERIALIZED VIEW (but not with BUILD DEFERRED or ON PREBUILT TABLE, which execute no query), also at EXECUTE of a prepared one: SQLWARN2, for NULLs which it left out (8-9). Oracle Database Free 23.26.4 warns its client only of a query. `COUNT(*)` is exempt (8-9), and a function with OVER is no group function there.
- A warning of the database with the release 8.0, whose guide says that SQLWARN2 and SQLWARN5 are not in use (9-20) and what sets them (9-25).
- A block which compiled an object with errors: SQLWARN5 and SQLSTATE. After a block only SQLCODE and SQLERRM are to be relied on (8-9).
- In Java, rows of a query with a group function which come through DBMS_SQL, as those of a LONG column in a database of another character set: SQLWARN2, which JDBC does not tell then.
- SQLWARN0 with any of them, unless another flag is set.
- `unguaranteed`: `blank`, no flag, and SQLSTATE `00000` after a block, with a warning.
- Tests: `flags_of_sqlwarn_in_doubt_usq115_8_9_5_8` (crates/cobaltite-interp/tests/sql, default level, `measured` and `unguaranteed`), `flags_of_sqlwarn_which_are_not_known_8_9_5_8_usq115` (apps/cobaltite-cli: run, compiled and Java, at the database).

`USQ116`: SELECT INTO or FETCH of Pro\*COBOL with more host variables than the query has columns. "The number of items returned is the lesser of the two", with SQLWARN3 (8-9), but Sample Program 8 calls it an Oracle error (9-17). It is refused at every level before a host variable gets anything. Test: `other_numbers_of_columns_than_host_variables_8_9_9_17`.

`USQ117`: the next FETCH of a cursor whose last FETCH ended at a row whose number its host variable cannot hold (ORA-01455, ORA-01457, ORA-24353, ORA-24355 or ORA-01426, by the item), or whose text is no number for it (ORA-03400). "Processing stops at the row that caused the error" (7-6), and no page says which row comes next. It is refused at every level; CLOSE and OPEN start again.

- Oracle Database Free 23.26.4 goes on at another row for each number of rows fetched ahead and of elements of the tables, so there is no value.
- Test: `errors_in_a_row_of_host_tables_7_6_8_6`.

`USQ120`: the database ends a statement with the warning ORA-24344, "success with compilation error", and the statement is no static `EXEC SQL CREATE` of a procedure, function, package or package body, the only ones for which the guide has SQLWARN5 (Pro\*COBOL Programmer's Guide 10.2, 8-9; the same up to 26).

- Such statements: `CREATE TYPE`, `TYPE BODY` and `TRIGGER`, `CREATE FORCE VIEW`, `ALTER ... COMPILE`, and each text of `EXECUTE IMMEDIATE` or `PREPARE`, also one which creates a procedure.
- By default the program stops after the statement. The database has executed and committed it, as only its warning tells that the unit does not compile. A unit which compiles does not reach the point.
- `measured`: SQLCODE 0, SQLSTATE 01000, SQLWARN0 and SQLWARN5 "W", as at the statements of the guide, with the warning of the point. Measured on Oracle Database Free 23.26.4 is that the database gives the same ORA-24344; that Pro\*COBOL sets the flag is concluded from it.
- Tests: `the_warning_of_the_compilation_at_other_statements_8_9` (crates/cobaltite-rules), `the_units_of_plsql_which_a_program_makes_6_15_8_9` (apps/cobaltite-cli: run, compiled and Java, both levels).
- What was searched is in [evidence/sql.md](evidence/sql.md).

`USQ121`: which statement of Pro\*COBOL gets the error of a row where rows are fetched ahead and no page tells how many: with a scrollable cursor, with MEMFORPREFETCH other than 0, and with a cursor which has both FETCH for one row and FETCH for host tables, or no FETCH in the program. Without an error the rows are the same, and the program runs.

- By default the program stops at the FETCH which gets the row. `PREFETCH=0` settles it ([rows fetched ahead](using/input/databases.md#rows-fetched-ahead)).
- `unguaranteed`: `at-the-fetch`, the error is that of this FETCH, with a warning.
- Oracle Database Free 23.26.4 gives the error to the call which fetches the batch, and hides one of a later row behind the end of the rows with a scrollable cursor, so there is no measured value for a number of rows which is not known.
- Test: `rows_which_an_open_fetches_ahead_14_26_5_13_usq121` (apps/cobaltite-cli: run, compiled and Java, both levels).

`USQ122`: a program executes a data definition statement a second time after one `PREPARE`, by `EXECUTE` or by `OPEN` of a cursor for it. `PREPARE` executes such a statement (Pro\*COBOL Programmer's Guide 10.2, 9-4), so the first `EXECUTE` after it is 0 and does nothing; whether another one executes it again no page says. With MODE=ANSI the same holds for the first `EXECUTE` after the end of a transaction, as of `USQ127`: the statement then has to be prepared again (9-10), and no page says what `EXECUTE` without that does.

- By default the program stops at that `EXECUTE` or `OPEN`, before anything goes to the database.
- `measured`: 0, and nothing is executed, with the warning of the point. Measured on Oracle Database Free 23.26.4 is that the execution of a parsed statement of this kind does nothing, also a second time; that Pro\*COBOL does not parse it again is concluded from 9-4.
- What to do: `PREPARE` it each time that it is to run, or use `EXECUTE IMMEDIATE`.
- Tests: `a_data_definition_statement_executed_again_9_4` (crates/cobaltite-rules), `statements_of_pro_cobol` with PST-187, PST-201, PST-210 and PST-220 (apps/cobaltite-cli: run, compiled and Java, both levels).
- What was searched is in [evidence/sql.md](evidence/sql.md).

`USQ123`: a statement of dynamic SQL whose `USING` has fewer or more host variables than the statement has place-holders, or which has place-holders and no `USING`. Each place-holder must correspond to a host variable (Pro\*COBOL Programmer's Guide 10.2, 9-11), and a missing one is an error at runtime (10-18), but no page says which error the program gets.

- The program stops at that `EXECUTE` or `OPEN`, before anything goes to the answers or the database.
- No value: SQLLIB sees the host variables before the database does, so no allowed source can be measured (scope `SQL`), and `unguaranteed` has no choice.
- What to do: give each place-holder its host variable; in a block of PL/SQL a name which occurs twice needs one host variable for each time (9-22), a different one for each to which the block gives a value.
- Tests: `place_holders_without_using_usq123`, `another_number_of_host_variables_9_11_9_22_usq123` (interpreter and Java, each level), `statements_of_pro_cobol` with PST-084, PST-096, PST-240 and PST-267 (apps/cobaltite-cli: run, compiled and Java), `sql_points_are_refused_at_every_level` (registry).
- What was searched is in [evidence](evidence/README.md#procobol-another-number-of-host-variables).

`USQ124`: `GET DESCRIPTOR ... VALUE n` of Pro\*COBOL with n above the `WITH MAX` of the descriptor. SQL-02147 is of a "value clause in a dynamic GET or SET statement ... greater than MAX" (Database Error Messages 19, 154-7), and a number above COUNT is "no data found" (Pro\*COBOL Programmer's Guide 10.2, 10-11). Such a number is both, and no page says which counts.

- The program stops at that `GET`.
- `unguaranteed`: the value `no-data-found`, 1403 or 100, with the warning of the point.
- Tests: `errors_of_descriptors_sql_02145_to_02150` (interpreter and Java), `descriptor_above_max_10_11_and_host_variable_for_two_place_holders_9_22`, `statements_of_pro_cobol` with PST-254 and PST-263.
- What was searched is in [evidence](evidence/README.md#procobol-descriptors-after-an-error).

`USQ125`: a host variable which `USING` of Pro\*COBOL gives for more than one place-holder of a dynamic block, where the block gives two of them different values. Each appearance must correspond to a host variable (Pro\*COBOL Programmer's Guide 10.2, 9-22), but no page says which of two values one host variable keeps. A place-holder which the block only reads gives none, so one host variable for it and for one which the block writes is no such case (9-22, 6-14).

- Where the text of the block gives two of them a value (`:P := 1; :P := 2`, `INTO :A, :B`), the program stops before the block, and the database does nothing.
- For arguments of a call the values tell, so the program stops after the block, whose message says that it was executed: what the block committed stays, and its other changes are rolled back, as the program ends without COMMIT (3-14). That is so for two parameters OUT with different values, and for host tables of which the block may have written two. A parameter IN gives no value: the database is asked for it before the block runs.
- `unguaranteed`: the value `last-written`, that of the last place-holder in the text to which the block gives a value, with the warning of the point.
- Tests: `one_host_variable_for_two_place_holders_usq125_9_22` (crates/cobaltite-description), `statements_of_pro_cobol` with PST-239, PST-262, PST-264 to PST-266 and PST-269 to PST-279 (run, compiled and Java).
- What was searched is in [evidence](evidence/README.md#procobol-another-number-of-host-variables).

`USQ126`: `EXECUTE` or `DESCRIBE` of a prepared statement of Pro\*COBOL, or `OPEN` of a cursor for it, at another connection than that of its `PREPARE`. `AT` tells where a statement is executed (Pro\*COBOL Programmer's Guide 10.2, 3-6, 9-21), and its host variable can have another value by then, but no page says what the statement gives there.

- By default the program stops there, before anything goes to the database. An error of the `PREPARE` (-1003), a connection which is not there (-1012) and `RELEASE` (`USQ067`) come first.
- `unguaranteed`: the statement is parsed and executed at the connection which `AT` names now, with the warning of the point. A data definition statement stays refused, as `PREPARE` executed it at the first connection.
- What to do: `PREPARE` it at that connection.
- Tests: `a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10` (crates/cobaltite-rules), `a_prepared_statement_at_another_connection_usq126_3_6` (sql/cases.rs), `statements_of_pro_cobol` with PST-280 to PST-295.
- What was searched is in [evidence/sql.md](evidence/sql.md).

`USQ127`: `EXECUTE` or `DESCRIBE` of a prepared statement of Pro\*COBOL which is no query, or `OPEN` of a cursor for it, with MODE=ANSI, after a transaction ended at its connection and without another `PREPARE`. "If you have not specified MODE=ANSI, you need not re-prepare the SQL statement after a COMMIT or ROLLBACK" (Pro\*COBOL Programmer's Guide 10.2, 9-10); no page says what a statement which is not prepared again gives with it.

- By default the program stops there, before anything goes to the database. What was committed stays.
- `unguaranteed`: the statement is executed as with the other modes, with the warning of the point.
- What to do: `PREPARE` it again after each `COMMIT` or `ROLLBACK`, or accept the level.
- MODE=ISO is the same as ANSI; ANSI14 and ANSI13 are not (14-22). What ends a transaction is in [PREPARE](using/input/databases.md#prepare).
- Tests: `a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10` (crates/cobaltite-rules), `a_prepared_statement_after_commit_with_mode_ansi_usq127_9_10` and `commit_in_a_program_of_another_mode_usq127_9_10` (sql/cases.rs), `statements_of_pro_cobol` with PST-296 to PST-316.
- What was searched is in [evidence/sql.md](evidence/sql.md).

`USQ129`: `EXECUTE` or `DESCRIBE` of a prepared statement of Pro\*COBOL, or `OPEN` of a cursor for it, without another `PREPARE`, after it was executed with RELEASE_CURSOR=YES or after `CLOSE` of its cursor which was opened with it. From 8.1.6 on "the statement has to be prepared again before each execution" with this option (Pro\*COBOL Programmer's Guide 10.2, 9-4); no page says what a statement which is not prepared again gives.

- By default the program stops there, before anything goes to the database. An error of the `PREPARE` (-1003), `USQ126` and `USQ127` come first.
- `unguaranteed`: the statement is executed as with RELEASE_CURSOR=NO, with the warning of the point.
- What to do: `PREPARE` it again before each `EXECUTE` or `OPEN`, or give RELEASE_CURSOR=NO, its default.
- HOLD_CURSOR=YES beside it changes nothing: RELEASE_CURSOR=YES overrides it (C-8, Table C-1). Which statements it is of is in [PREPARE](using/input/databases.md#prepare).
- Tests: `a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10` (crates/cobaltite-rules), `a_prepared_statement_executed_with_release_cursor_usq129_9_4` (sql/cases.rs), `statements_of_pro_cobol` with PST-332 to PST-342, PST-346, PST-347, PST-360 and PST-361.
- What was searched is in [evidence/sql.md](evidence/sql.md).

`USQ128`: what a DECIMAL (7) of an SQLDA of Pro\*COBOL Method 4 gets for a number with more decimals than its format has. "Scale specifies where rounding will occur" (Programmer's Guide 10.2, 11-14, to which 11-7 sends for the format), but a DECIMAL "is truncated to the declared length" (4-5). A number whose decimals the format holds is put there, and the program runs.

- By default the FETCH is refused before a buffer gets anything. `ROUND(X, n)` in the query settles it.
- `unguaranteed`: `rounded`, with a warning.
- No measured value: SQLLIB makes the call of the client from the format, and the client alone does not show how.
- Test: `a_decimal_of_an_sqlda_with_fewer_decimals_than_the_number_usq128_11_14_4_5` (crates/cobaltite-interp, both levels).

`USQ133`: `EXECUTE` or `EXECUTE IMMEDIATE` of Pro\*COBOL whose statement is a query. The statement "must not be a query" (Pro\*COBOL Programmer's Guide 10.2, 9-3, also 9-6 and 9-10); no page says what the program gets with one.

- By default the program stops there, before anything is executed. An error of the `PREPARE` (-1003), a connection which is not there (-1012) and the points `USQ126`, `USQ129` and `USQ067` come first; `USQ127` is not asked for a query.
- `unguaranteed`: the query is executed, none of its rows is fetched, and SQLCODE is 0, with the warning of the point. An error of the database is given as of any statement. With `FOR` or host tables it stays refused.
- What to do: declare a cursor for the prepared statement, `OPEN` it and `FETCH` (9-14).
- `EXECUTE` of OpenESQL is the point `USQ063`.
- Tests: `a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10` (crates/cobaltite-rules), `execute_of_a_query_usq133_9_3_9_6` (sql/cases.rs), `statements_of_pro_cobol` with PST-348 to PST-355.
- What was searched is in [evidence/sql.md](evidence/sql.md).

`USQ137`: a group as a host variable of Pro\*COBOL in `INTO` of `RETURNING`, in `VALUES` of `MERGE`, or in a statement of a block of PL/SQL. The guide has groups in `INTO` of `SELECT` and `FETCH` and in `VALUES` of `INSERT` (Pro\*COBOL Programmer's Guide 10.2, 4-17), and no page says that one can be there.

- By default the program is refused before it runs.
- `unguaranteed`: the group stands for its items, with the warning of the point. A group with two items of the same name, as two `FILLER`, stays refused in a block.
- What to do: write the items, `RETURNING K, V INTO :G.K, :G.V`.
- Tests: `groups_and_for_of_pro_cobol_4_17_7_13_7_16` (crates/cobaltite-rules), `groups_outside_select_and_insert_usq137` (sql/cases.rs).
- What was searched is in [evidence/sql.md](evidence/sql.md#procobol-groups-and-for).

`USQ138`: the SQLCA after a statement of Pro\*COBOL whose `FOR` is 0, or below 0 in the release 8.0. "No rows are processed" (Pro\*COBOL Programmer's Guide 8.0.5, 10-12), and no page tells SQLCODE, SQLSTATE and SQLERRD(3) then.

- By default nothing is sent and the program goes on. It ends where it looks at the SQLCA, or at the statement if `WHENEVER` has another action than `CONTINUE`.
- `unguaranteed`: SQLCODE 0, SQLSTATE 00000 and SQLERRD(3) 0, with the warning of the point.
- `OPEN` with `FOR` of 0 is refused at every level, as no page tells whether the cursor is open. From release 8.1 on a number below 0 is refused at every level: it "will result in unpredictable behavior" (10.2, 7-13).
- What to do: execute the statement only if the number is above 0.
- Tests: `groups_and_for_of_pro_cobol_4_17_7_13_7_16` (crates/cobaltite-rules), `for_of_zero_in_pro_cobol_usq138` (sql/cases.rs).
- What was searched is in [evidence/sql.md](evidence/sql.md#procobol-groups-and-for).

`USQ139`: one table of indicators for a table of groups of Pro\*COBOL, `:TG:TI`, which is allowed (Pro\*COBOL Programmer's Guide 10.2, 7-16). No page tells for which column of a row an element is.

- By default the statement is refused at a row whose indicator is below 0 when it is sent, or whose columns give different indicators. Rows without such an indicator run.
- `unguaranteed`: the element is for each column of its row, with the warning of the point. With -1 all are sent as NULL; after a fetch it has the indicator of the last column.
- What to do: give a table of groups with an indicator for each item (7-15).
- Tests: `groups_and_for_of_pro_cobol_4_17_7_13_7_16` (crates/cobaltite-rules), `one_indicator_table_for_a_table_of_groups_usq139` (sql/cases.rs).
- What was searched is in [evidence/sql.md](evidence/sql.md#procobol-groups-and-for).

`USQ140`: a host variable of Pro\*COBOL whose level, name and description are in the program, and of whose entry only the `VALUE` clause, the period or nothing is in a `COPY` which stands in it, such as `01 P PIC X(5) COPY VAL.` Pro\*COBOL does not parse `COPY`, and files of `COPY` "should not contain definitions of Host variables" (26, 2.2.8, GUID-0499C071). No page tells whether it takes an entry whose definition is not in the copybook.

- By default the program is refused where an SQL statement uses the item, before anything runs.
- `unguaranteed`: the item is the host variable which the whole entry describes, with the warning of the point.
- What to do: write the entry whole in the program or in a member of `EXEC SQL INCLUDE` ([guide](using/input/procobol-options.md#procobol-host-partly-in-copy)).
- Not a point: a word of the description, such as `PICTURE`, in the copybook. That is a definition there, and is refused at every level.
- What was searched is in [evidence/sql.md](evidence/sql.md#procobol-entry-partly-in-copy).

`USQ141`: with COMP5=YES of Pro\*COBOL, a `COMP`, `COMP-4` or `BINARY` item where the precompiler does not read all that it would change or need: a part of the entry with the `USAGE` or of the entry of the item is in a `COPY`, as in `01 N COMP COPY P9.`, `01 N PIC S9(4) COMP COPY VAL.` or `01 G COMP.` with `05 N COPY P9.`, or its `PICTURE` needs a level 78 of a copybook, as in `PIC S9(ML)`. Also if no SQL statement uses it, and for an item with `VARYING`, whose length the precompiler makes. The pages disagree: "All COMP data items (if they are potential host variables)" are converted (Getting Started for Windows 10.2, A96113-04, 2-2), or "all COMP, BINARY or COMP-4 data items" (Visual COBOL 12.0, wsr1742952511382). None tells whether the precompiler changes an entry of which it does not read all. An entry which it reads whole is changed, also below a group of a copybook, and the items of a copybook take the `USAGE` from it.

`USQ144`: with PREPROCESS(cobsql), a binary item with a number of bytes, as `COMP (4)`, `COMP-4 (4)` or `BINARY (4)`. COBSQL converts `COMP` items to `COMP-5`, and no page tells whether such an item is one of them (fcx1742952535182, wsr1742952511382). Refused before anything runs by default; write `COMP-5 (4)`. `unguaranteed` leaves the item as it is, with a warning: `DISPLAY` shows a digit less than for `COMP-5`, and the highest byte is first. The fields of a SQLCA or ORACA are read by value at every level.

`USQ145`: a buffer of `CALL "SQLADR"` which begins with such an item of 2 or 4 bytes. SQLLIB reads the length in the order of the machine (Programmer's Guide 19c, F.1.2, GUID-5EBBE48C). Refused by default; write `COMP-5 (2)`. `unguaranteed` hands SQLLIB the bytes as they are, with a warning: a length of 1 is 256 for it. An item without a number is `USQ053`.

- By default the program is refused before anything runs.
- `unguaranteed`: the item is COMP-5, with the warning of the point.
- What to do: write the entry whole in the program or in a member of `EXEC SQL INCLUDE`, or declare the item COMP-5 ([guide](using/input/procobol-options.md#procobol-comp5)).
- What was searched is in [evidence/sql.md](evidence/sql.md#procobol-entry-partly-in-copy).

`USQ142`: with little-endian rules, the order of the bytes of an integer (SQLTYPE 500, 496, 492), of a length item of level 49 (448 and 456; 449 and 457 with an indicator) and of an indicator which is sent, behind an SQLDA of `FETCH`, `OPEN` and `EXECUTE`, with the precompiler of HiRDB or none told. OpenESQL and Db2 have COMP-5 there (cck1742952470485 of Visual COBOL 12.0; `db2a0180.htm` of the Db2 7 Application Development Guide). HiRDB has data codes of its own (UAP Development Guide, 8.2.11 and Appendix B.1), and its SQLDA is not executed yet.

- By default a `FETCH` is refused before it takes a row, and `OPEN` and `EXECUTE` before they send anything, but not with a number whose bytes are one in both orders, such as 0 and -1, nor with an indicator whose sign is one.
- `unguaranteed`: COMP-5, with the warning of the point.
- What to do: name the precompiler (`sql = "db2"`, or `sql = "openesql"` from Server Express 2.0 on without 8192; before Server Express 2.0 and with 8192 OpenESQL leads to `USQ143`), or describe a COMP-3 item with SQLTYPE 484, or a `PIC X` item with SQLTYPE 452 (453 with an indicator), ours by Table 33 of the Db2 7 Application Development Guide, or 454 (455) in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0 ([guide](using/input/openesql.md#sqlda-order-of-bytes)). With HiRDB name the host variables in `USING` or `INTO` instead.

`USQ143`: with little-endian rules and OpenESQL, the length item of level 49 behind an SQLVAR with SQLTYPE 448 or 456 (449 or 457 with an indicator), in a release before Server Express 2.0 (`LEVEL-1` to `LEVEL-9`, `COBOL-3.2`, `OC-4.1`, `NE-3.0` and `NE-3.1`; `LEVEL-10` stands for `OC-4.1`), without a release of Micro Focus (`GC`), or with 8192 in every release. There it can be COMP or COMP-5 (xmk1742952487196 of Visual COBOL 12.0), and no page says which one the SQLTYPE means, or whether 8192 is for it. From Server Express 2.0 on the tables of SQLTYPE and `dbdtyp.htm` settle the length as COMP-5 (`dbdata.htm` of Server Express 2.0 to 2.2 SP1, classic/dbdata.htm of Server Express 4.0 SP2, `rhesql18.htm` of Server Express 5.1, `HRDBRHESQL18` of Enterprise Developer 2.1 to 2.3; from 3.0 on the older books count, [evidence](evidence/sql.md#sqlda-order-of-bytes)).

- Refused by default as `USQ142` is, also with the SQLTYPE which `DESCRIBE` wrote. A parameter of a prepared call which comes back is refused whatever it holds.
- `unguaranteed`: COMP-5, and COMP with 8192, with the warning of the point.
- What to do: set SQLTYPE to 452 (453 with an indicator) and describe a `PIC X` item, ours before Server Express 2.0 by Table 33 of the Db2 7 Application Development Guide; with 8192 take it away and declare the length COMP-5, or set SQLTYPE to 452 (453) in the other settled releases or 454 (455) in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0.
- Tests of both: `order_of_bytes_behind_an_sqlda_cck1742952470485_xmk1742952487196` (crates/cobaltite-rules), `order_of_bytes_behind_an_sqlda` (`apps/cobaltite-cli/tests/openesql_sqlda.rs`).
- What was searched for both is in [evidence/sql.md](evidence/sql.md#sqlda-order-of-bytes).

`USQ134`: `EXECUTE` of Pro\*COBOL whose `USING` has host tables beside single items, without `ARRAYLEN ... EXECUTE`. They "must be either all scalars or all arrays" (Pro\*COBOL Programmer's Guide 10.2, E-30), and no page tells what `EXECUTE` does with both.

- By default the program is refused before it runs.
- `unguaranteed`: one record, of the single items and the first element of each table, with the warning of the point, also with a `FOR n` above 1 (9-11).
- What to do: give a table for each host variable, or single items.
- Tests: `a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10` (crates/cobaltite-rules), `execute_using_tables_and_items_usq134_9_11_e_30` (sql/cases.rs), `statements_of_pro_cobol` with PST-369, `programs_which_are_refused` with PST-368.
- What was searched is in [evidence/sql.md](evidence/sql.md).

`USQ130`: a statement of OpenESQL without `AT` after `DISCONNECT`, `CONNECT RESET` or `RELEASE` ended the current connection while others are open, or may be. "The current connection is either the most recent connection established by a CONNECT statement or a subsequent connection set by a SET CONNECTION statement" (iij1742952484981), which does not say whether another one takes its place.

- It is refused at every level, through ODBC and with the answers of a description. An answer which tells the `sqlcode` of the statement decides.
- `SET CONNECTION`, `CONNECT` or `AT` names the connection.
- `FETCH`, `CLOSE`, `GET NEXT RESULT SET` and `DESCRIBE CURSOR` go to the connection of their cursor, so they are no such statement.
- Tests: `statements_without_a_current_connection_iij1742952484981_usq130` (crates/cobaltite-interp/tests/sql, with answers), `connect_through_odbc_bcj1764777205979` (with PostgreSQL).

`USQ131`: `EXECUTE` or `DESCRIBE` of a statement of OpenESQL whose connection ended after its `PREPARE`, or `OPEN` of a cursor for it, after a new `CONNECT`. The pages of `PREPARE` (jmt1742952515913) and `DISCONNECT` (iij1742952484981) do not say whether it is still prepared.

- It is refused at every level, through ODBC and with the answers of a description. An answer which tells the `sqlcode` of the statement decides. `PREPARE` after the `CONNECT` prepares it again.
- Tests: `prepared_before_its_connection_ended_jmt1742952515913_iij1742952484981_usq131` (crates/cobaltite-interp/tests/sql, with answers).
- What was searched for both is in [evidence/sql.md](evidence/sql.md).

`USQ090`: a host table in `USING` of `OPEN` of OpenESQL. Host arrays are for the input of `INSERT`, `UPDATE` and `DELETE`, `INTO` of `SELECT` and `FETCH`, and "multiple CALL, EXECUTE, INSERT, or UPDATE operations" (ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0); `OPEN` has no `FOR`, and its page does not say what a table in its `USING` does (xth1742952515813 of 12.0, HRDBRHESQL0L of 11.0).

- Refused when the program is lowered, before anything runs, with a database through ODBC as without.
- No value: `measured` has no source (scope `MF`), `unguaranteed` no choice, so every level refuses it.
- Tests: `host_tables_in_open_of_open_esql_usq090` (crates/cobaltite-interp/tests/sql/cases.rs, at the default and at `unguaranteed`); `openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t` (crates/cobaltite-rules/tests/unspecified_sql.rs).

`USQ093`: `GET DESCRIPTOR ... RETURNED_OCTET_LENGTH` of an ANSI item with NATIONAL_CHARACTER 2 and no DATA. The guide says that it is in bytes (10.2, 10-12), but not of which character set. That of a host variable depends on PIC X or PIC N, CHARSET_PICX, CHARSET_PICN and NLS_NCHAR (26, 4.10.7), and such an item has no host variable. The GET is refused before it gives anything.

- `measured`: SQLLIB counts it, not the database, so no source may be measured (scope `SQL`). `unguaranteed`: no choice.
- An item whose FETCH gave no length (a fixed-length type, a cut value) is `USQ038`, as for RETURNED_LENGTH.
- Tests: `ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java, the default level, `unguaranteed` and `measured`).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ095`: an indicator of Oracle dynamic SQL Method 4, whose address `CALL "SQLADR"` puts into SELDI or BNDDI, which is a number but no signed 2-byte binary: another size or format, or an unsigned item, in which the -1 of a NULL is 65535. The example "Declare the SQLDAs" declares `SEL-DI PIC S9(9) COMP` in every guide from 1.8 to 26 (Pro\*COBOL Programmer's Guide 10.2, 11-18; 26, GUID-6F093975); Figure 11-1 (11-4), 11-29 and Sample Program 10 (11-32, 11-33) declare `PIC S9(4) COMP`, and "an indicator variable must be declared as a 2-byte integer" (5-3). No page tells what such a table gets.

- Default: refused at `CALL "SQLADR"`, before the program runs. `measured` has no source: SQLLIB reads and writes the indicators, not the database (scope `SQL`).
- `unguaranteed`: `two-bytes`, with a warning. 2 bytes at the address are read and written, as for every other indicator, so the item does not show -1 for a NULL. With `FOR :n` the indicator of the next row is 2 bytes further, within the same item, so the rows get wrong indicators.

  | Item after `MOVE 0` | NULL | Text cut from n bytes | -1 or 0 for `OPEN` |
  |---|---|---|---|
  | `PIC S9(9) COMP`, big-endian | -65536 | n * 65536 | read right |
  | `PIC S9(9) COMP-5`, little-endian | 65535 | n | read right |

- Not met where the CALL does not show the declaration: a `PIC X` area, or an address which is not set by `CALL "SQLADR"` with a literal name. 2 bytes are used there.
- Tests: `oracle_method_4_indicators_of_other_sizes_usq095_11_18` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: the default level, `measured` and `unguaranteed`), `method_4_indicators_which_are_not_2_bytes_11_18` (crates/cobaltite-rules/tests/unspecified_sql.rs).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ096`: a block of PL/SQL or CALL, INTO included, gives a VARCHAR host variable a value longer than its length field was before the statement, but not longer than its declared length. The program has to set the length field to the maximum before the block (Pro\*COBOL Programmer's Guide 19c, 6.1.2, GUID-9F511045; 6.4.3, GUID-823348E3; 10.2, 6-1, 6-8). No page tells what happens when it did not.

- Default: the statement is refused after the block has run, as its value is known only then, and before the host variables of the block get a value. The message names the length field and tells to move the declared length to it.
- `measured` has no source: SQLLIB decides how it binds, not the database (scope `SQL`).
- `unguaranteed`: `whole`, with a warning. The host variable gets the whole value, its length field the new length, its indicator 0. This is a choice, not the likelier behaviour: Oracle may cut the value at the length field, or end the block with an error.
- In the point:
  - VARCHAR, and what `EXEC SQL VAR` makes VARCHAR, LONG VARCHAR, VARRAW or LONG VARRAW; a length field of 0 too.
  - Static and dynamic blocks, and CALL: "The concepts presented earlier for the embedded PL/SQL block holds true for the CALL statement" (10.2, 6-16). So the host variable of INTO, "which receives the result", is an output one like the others.
- Not in the point:
  - a value not longer than the length field, such as an input which the block leaves as it is;
  - a length field below 0 or above the declared length, refused before the block ([input](using/input/interpreters.md));
  - a value longer than the declared length, which has its own rules (19c, 6.1.3.2, GUID-EDB24807);
  - SELECT and FETCH outside a block, where Pro\*COBOL sets the length field (4-21).
- Tests: `a_varchar_of_a_block_with_a_short_length_field_usq096_6_1` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: the default level, `measured` and `unguaranteed`), `varchar_of_a_block_with_a_short_length_field_guid_9f511045` (crates/cobaltite-rules/tests/unspecified_sql.rs), and with a database `a_varchar_with_a_short_length_field_usq096_t0634` (tests/oracle.rs, run and Java).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ097`: Oracle gives a COMP, BINARY or COMP-4 item of Pro\*COBOL a number which its bytes hold but its PICTURE does not, such as 10000 to 32767 in `PIC S9(4) COMP`, and COBOL cuts such an item to its PICTURE (TRUNC(STD) of IBM; TRUNC"ANSI" of Micro Focus, the default). Oracle puts an integer at the address of the item (Pro\*COBOL Programmer's Guide 10.2, 4-5, 4-31, 9-2), so the bytes hold it whole; no page tells what the program then finds in the item.

- Default: the statement is refused before the item gets the number. The message tells that COMP-5 takes it.
- `measured` has no source: the compiler decides it, not the database (scope `SQL`).
- `unguaranteed`: `whole`, with a warning. The item has the number whole in its bytes, and the program sees it as it is there. A compiler may cut it to the PICTURE where the program uses it.
- In the point: host variables of a column, a group, a table, a block, CALL and a descriptor, indicators and length fields.
- Not in the point:
  - COMP-5, and COMP under NOTRUNC or `MAKESYN "COMP-5" = "COMP"`, which go by their bytes ([input](using/input/sql.md#numbers-in-binary-host-variables-of-procobol));
  - a number beyond the bytes, which is an error of Oracle (4-31), and one below 0 in an item without a sign ([input](using/input/sql.md#numbers-in-binary-host-variables-of-procobol)): refused at every level.
- Tests: `numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: the default level, `measured` and `unguaranteed`), `integer_beyond_the_picture_of_comp_4_5_4_31_9_2_hrcdrhcdir73` (crates/cobaltite-rules/tests/unspecified_sql.rs), and compiled `sql-oracle-comp-whole-mf` and `sql-oracle-comp-refused-mf` (apps/cobaltite-cli/tests/compile).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ071`: GET DESCRIPTOR ... DATA of an ANSI item without DATA whose TYPE is VARRAW, RAW, LONG RAW or LONG VARRAW (15, 23, 24, 95, or their negatives with TYPE_CODE=ANSI) into another kind of host variable, or of an item of another TYPE into a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW. The FETCH keeps the value of such an item by its TYPE, which is to be "the external type of your host variable" (Pro\*COBOL Programmer's Guide 10.2, 10-12); no page says what GET gives when the two differ (Table 4-9 on 4-31 converts columns, not items). It is refused before anything is got.

- `measured`: SQLLIB converts it, not the database, so no source may be measured (scope `SQL`). `unguaranteed`: no choice.
- Tests: `ansi_raw_items_without_data_10_12_4_31` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: both directions, TYPE_CODE=ORACLE and ANSI, the default level and `unguaranteed`).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ070`: a RAW, or a text such as a VARCHAR2 column gives, of fewer bytes than a fixed host variable of `EXEC SQL VAR ... IS RAW` or `LONG RAW` holds. RAW is "fixed-length binary data" which comes with no conversion (Pro\*COBOL Programmer's Guide 10.2, 4-6, Table 4-9 on 4-31), but no page tells what the rest of the host variable gets then; 4-18 and 4-19 tell only of a longer value. It is refused at every level, before that host variable gets anything.

- SQLLIB fills the host variable, not the database, so no allowed source can be measured (scope `SQL`), and no choice is recorded for `unguaranteed`.
- With `[database]` and `connect` the point is decided too: the database gives the bytes, and what the host variable gets is Cobaltite's part.
- A longer RAW is no point: it is cut, with SQLWARN and its length in the indicator, as a text is ([input](using/input/sql.md#exec-sql-var-and-arraylen-of-procobol)).
- Tests: `raw_shorter_than_a_fixed_raw_usq070` (crates/cobaltite-interp/tests/sql/cases.rs, interpreter and Java: a RAW and a text into RAW and LONG RAW at the default, `USQ070=unguaranteed` and `USQ=measured`), `raw-shorter` and `raw-shorter-text` of `apps/cobaltite-cli/tests/oracle-refused` (the database: run, compiled and Java), `sql_points_are_refused_at_every_level` (registry).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ078`: the rest of the data of a host variable of `EXEC SQL VAR ... IS VARRAW` or `LONG VARRAW` (a `PIC X(n)` or a group of a length item and the data) after fewer bytes than it holds. It gets the bytes and their number in its length field, "to get the length of a VARRAW variable, simply refer to its length field" (Pro\*COBOL Programmer's Guide 10.2, 4-8), but no page tells what the rest of the data gets. Those bytes are not known: a program that uses them ends there, at every level.

- SQLLIB fills the host variable, not the database, so no allowed source can be measured (scope `SQL`), and no choice is recorded for `unguaranteed`.
- The bytes it got, the host variable as an input host variable (which sends only those, 4-8) and bytes the program puts into the rest are known.
- A compiled program and Java keep no such marks of parts of fields (Java checks whole fields), so they are refused at the statement, before the host variable gets anything.
- Tests: `varraw_rest_is_not_known_usq078_4_8` (crates/cobaltite-interp/tests/sql/cases.rs, the interpreter: a RAW and a text into a `PIC X(n)` and a group of VARRAW and LONG VARRAW at the default, `USQ078=unguaranteed` and `USQ=measured`), `varraw-rest` of `apps/cobaltite-cli/tests/oracle-refused` (the database: run, compiled and Java), `sql_points_are_refused_at_every_level` (registry).
- The search is in [evidence.md](evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24).

`USQ027` (RETURNING ... INTO with INTO DESCRIPTOR) is retired: the guide tells it (Pro\*COBOL Programmer's Guide 10.2, 10-18), and it is executed.

`USQ013` (RETURNING ... INTO of no row) is retired: no statement that Cobaltite takes reaches it (measured on Oracle Database Free 23ai).

- UPDATE and DELETE of no row end with NOT FOUND, which comes first.
- Only MERGE returns no row without an error (`SQL%ROWCOUNT` 0, the variable after INTO unchanged), and the grammar does not take RETURNING of MERGE yet. The place now reports a defect of Cobaltite; MERGE ... RETURNING will need a new code.
- INSERT ... SELECT does not take RETURNING (ORA-03049); INSERT ... VALUES always returns its row.

`USQ085` (SELECT INTO host tables of OpenESQL with more rows than the elements it is for) is retired: the pages settle it (SELECT INTO, ahi1742952516498 of Visual COBOL 11.0 and 12.0, HRDBRHESQL0T; Host Arrays, lld1742952467952; dbhost.htm; The SQLCA Data Structure, iaf1742952518103).


`USQ030` (a name longer than its buffer, which DESCRIBE puts into an SQLDA of Oracle dynamic SQL Method 4) is retired: a page settles the cut (Pro*C/C++ Programmer's Guide 19 and 26, 15.3.8 and 15.3.11; the same SQLDA as Pro*COBOL Programmer's Guide 10.2, 11-9 and 11-10), and the length table gets the complete characters of what was stored (15.3.9, 15.3.12; 11-10, 11-11). A setting of `USQ030` or of its old name `unspecified.sql.describe-name-too-long` stops before the run. The length of a cut name is `USQ160`.

`USQ160`: CUR-VNAMEL (or BNDDI-CUR-VNAMEL) of a cut name: the complete characters of the stored cut name or of the whole name (Pro*C/C++ Programmer's Guide 19 and 26, 15.3.8, 15.3.9, 15.3.11 and 15.3.12; Pro*COBOL Programmer's Guide 10.2, 19 and 26, 11-9, 11-10 and 11-11; 9.2.0.1 online; Pro*COBOL 1.8 Supplement chapter 4; the sample programs; the web; [sql.md](evidence/sql.md)). Refused at the DESCRIBE where the program reads that table after it (a statement, an end of a block, a read host of an EXEC SQL statement, a PL/SQL block, a cursor variable of CLOSE or FETCH, the text host of PREPARE or EXECUTE IMMEDIATE, a context, an AT host, a descriptor name host, and the declared hosts of a cursor at OPEN when USING apart from FOR is empty; another program's storage through LINKAGE, EXTERNAL, GLOBAL or the RETURNING item always counts); `unguaranteed` takes `cut`, the complete characters of the stored cut name, with a warning.

`USQ161`: what DESCRIBE INPUT or DESCRIBE OUTPUT leaves in an ANSI descriptor when the statement has more items than WITH MAX (Pro*COBOL Programmer's Guide 10.2, 19 and 26, 10-22 to 10-23, Sample Program 12; Database Error Messages 19, 154-7, SQL-02149; 10-10, 10-11, 10-19; 11-6). Refused at the DESCRIBE; `unguaranteed` takes `minus-n`: COUNT = -n (the likeness of SQLDFND -11, 11-6), SQLCODE 0, SQLSTATE 00000 and no items, with a warning; a FETCH ... INTO DESCRIPTOR with COUNT below 0 then stores nothing and ends as the FETCH itself did. SQL-02149 is no longer given by Cobaltite. Examples are in [sql.md](using/input/sql.md#procobol-descriptor-points), cases PDC-001 to PDC-070 are in `design/cases/procobol-descriptor-points.tsv`, and PST-401 to PST-416 in `design/cases/procobol-statements.tsv`.

Rows of the inventory without a code:

- The same point as another: `USQ009` to `USQ011` (`USQ001` to `USQ003` on the database), `USQ040` (`USQ039`), `USQ042` (`USQ038`), `USQ018` to `USQ020` (`USQ017`: the text of ORA-01405 for the releases 21, 22 to 25 and before 8.0.5, refused at the same place as that of 20).
- No point, as the user can give what is missing (the encoding or the description of the input), or a value is not known before: `USQ016`, `USQ021` to `USQ023`, `USQ036`, `USQ045`.
- No point, as it is a limit of Cobaltite: `USQ024` (Cobaltite sends and gets characters), `USQ026` (no setting for the code page of the client yet); `USQ025` is a label, not a refusal; `USQ049` is the user's decision.
- Not moved yet: `USQ014` and `USQ015` (CALL "SQLROWIDGET" is a CALL, which carries no policy), `USQ012` (a decoder without the statement), `USQ048` (COMP5=NO, refused while the options are read), `USQ050` (COBSQL, in `cobaltite-semantics`).

## Points of the PL/SQL interpreter

`UPL001`: a subprogram has a parameter OUT or IN OUT of CHAR or NCHAR, and its argument is a text of another type, such as a VARCHAR2. No manual tells the length of the parameter. It is refused by default, before the block runs; `measured` gives it the length of the argument, as Oracle Database Free 23.26.4 does, with a warning; `unguaranteed` refuses, as no choice is recorded.

- The length is that of the declaration of the argument, in bytes or characters: an `OUT CHAR` for a VARCHAR2(10) is 10 bytes long, for a VARCHAR2(10 CHAR) or an NVARCHAR2(10) 10 characters. The value comes back blank-padded to it, and a longer one is ORA-06502 at the assignment in the subprogram. Where the argument is itself a parameter without a length, the length is that of its own argument. For a host variable it is the size of the bind, at least 8191 characters: the value is longer than a shorter host variable and is [cut](using/input/sql.md#texts-which-a-block-gives), as with `plsql = "database"`; where that host variable has an indicator it is refused after the block, as the indicator would get the length of that bind.
- An argument which is no text, such as a NUMBER or a CLOB, is refused at every level.
- It is a point of `plsql = "interpreter"` only. With `plsql = "database"` Oracle decides. A program with `plsql = "interpreter"` is not translated to Java.
- Tests: `a_char_out_parameter_of_another_type_in_the_guide` (cobaltite-interp, both levels), `the_length_of_a_char_parameter_out_upl001` (cobaltite-description, with Oracle at both character sets), `a_char_parameter_out_for_a_host_variable_upl001` (cobaltite-cli, with Oracle), `the_length_of_a_char_parameter_out` (registry).
- The search is in [evidence.md](evidence/plsql.md#plsql-char-parameters).

`UPL002`: a block reads a variable of INTO after a SELECT or FETCH which raised an exception, or after an INSERT, UPDATE, DELETE or MERGE with RETURNING INTO of no row. The value is undefined (PL/SQL Language Reference 23, 7-2). Not the point: a SELECT INTO without a row, after which the variable has the value which it had (Example 12-3, 12-8). It is refused by default where the block reads it; `measured` takes what Oracle Database Free 23.26.4 leaves there, with a warning; `unguaranteed` refuses, as no choice is recorded.

- With no row the variable has the value before the statement, with more than one the first row; a host variable has the value before in both. Where a later target cannot take its value, those before it have the new one. An element of a host table after more than one row was not measured and is refused at `measured` too.
- A variable which gets a value first, or is never read, is no matter. An OUT or IN OUT parameter hands the undefined value on.
- A host variable which the block leaves so is not known after the block: `run` and a compiled program end where the program looks at it.
- With BULK COLLECT the point is a SELECT or FETCH which raised an exception only: 7-2 excepts bulk DML statements.
- It is a point of `plsql = "interpreter"` only. With `plsql = "database"` Oracle decides. A program with `plsql = "interpreter"` is not translated to Java.
- Tests: `variables_of_into_undefined_7_2` (cobaltite-plsql, both levels), `variables_of_into_undefined_7_2_upl002` (cobaltite-interp, all levels), `host_variables_of_a_block_not_known_in_a_compiled_program_7_2_upl002` (apps/cobaltite-cli/tests/compile.rs), `cases_of_plsql_by_oracle` (cobaltite-description, with Oracle), `variables_of_into_undefined_7_2_upl002` (registry).
- The measurement is in [evidence.md](evidence/plsql.md#plsql-static-sql).

`UPL003`: with `plsql = "interpreter"`, a CALL whose subprogram ends with a NO_DATA_FOUND which no handler took, also as an exception of the code 100. No manual tells whether the statement ends with ORA-01403. It is refused by default, and what the subprogram changed in the database is undone; `measured` takes it as Oracle Database Free 23.26.4 does, with a warning: SQLCODE 0, the changes stay, and the host variables of OUT and INTO get no value; `unguaranteed` refuses, as no choice is recorded.

- Not the point: a block which calls the subprogram ends with ORA-01403, and another exception ends the CALL with its error.
- Tests: `a_call_which_no_data_found_ends_upl003` (crates/cobaltite-rules, crates/cobaltite-interp), `a_block_which_fails_leaves_nothing_as_in_the_database` (crates/cobaltite-description, with Oracle).
- The search is in [evidence.md](evidence/plsql.md#plsql-transactions).

`UPL004`: with `plsql = "interpreter"` and no `connect`, the default formats of dates and timestamps, the decimal character, the group separator, the currency symbol and the first day of the week of the territory of NLS_LANG, where no manual gives them. A conversion which goes by one of them is refused by default; `measured` takes those of Oracle Database Free 23.26.4, with a warning, for AMERICA, JAPAN, CHINA, UNITED KINGDOM, GERMANY and FRANCE; `unguaranteed` refuses, as no choice is recorded.

- Not the point: what a manual gives, such as the formats of AMERICA and the decimal characters of JAPAN, GERMANY and FRANCE, which is taken at every level; a session of `connect`, where the database tells them; and any other territory, which is refused at every level.
- Tests: `the_formats_of_a_territory_upl004` (crates/cobaltite-rules), `the_formats_of_nls_lang_by_the_interpreter` (crates/cobaltite-interp), `the_example_of_units_and_formats_by_the_interpreter` (apps/cobaltite-cli), `the_territories_of_nls_lang_upl004` (crates/cobaltite-description, with Oracle).
- The search is in [evidence.md](evidence/plsql.md#plsql-territories).

`UPL005`: with `plsql = "interpreter"`, a host variable which a block has in USING IN OUT of EXECUTE IMMEDIATE, and a bind variable there in a block which is itself the text of an EXECUTE IMMEDIATE. The manual returns its new value to the variable, and Oracle Database Free 23.26.4 leaves the old one in the program, or in the variable of the block around it. It is refused by default before the block with it runs; `measured` leaves the old value until a statement of the block gives the variable one in another place; `unguaranteed` gives the new value. Both warn.

- In the block, the variable has the new value at both levels.
- Not the point: a variable of the block, `USING OUT :H`, an element of a host table, and an EXECUTE IMMEDIATE inside the text of another one, whose bind variables are no host variables.
- With `plsql = "database"` Oracle decides.
- Tests: `a_host_variable_in_using_in_out_upl005` (crates/cobaltite-rules, crates/cobaltite-interp, and crates/cobaltite-description with Oracle), `a_host_variable_in_using_in_out` (crates/cobaltite-plsql).
- The search is in [evidence.md](evidence/plsql.md#plsql-host-variable-in-out).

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
- `cobaltite_cli::unspecified` writes the diagnostic and the list, and [json.md](using/json.md) describes them. The ID of the diagnostic is the code of the point, as for lint, so `cobaltite_semantics::ids` does not list them.
- The document of `run` always has the list `unspecified`, `[]` when no point was reached. Only the interpreter fills it so far: under `test --java` and `test --compiled` a refusal gets its `error.id` from the failure text, but accepted points are not listed yet.

## Tests

- The registry: codes unique and well formed, none reused, every entry with a class, a search record and its values; every code asked for in the code is in the registry, and every entry is asked for somewhere in the product code: a literal `decide("CODE"` or `decide_at("CODE"`; tests (folders `tests` and `test`) and items marked `#[cfg(test)]` do not count, so an entry whose place was removed or renamed fails. The points registered with the module and not asked yet, `UMQ001` and `URR035`, are listed (`NOT_YET_ASKED` in `crates/cobaltite-rules/tests/unspecified.rs`); the list only shrinks.
- Every point: a test of `refuse`, and one of each level it offers, naming the code and the manual page.
- Measured values: a test that names the code, the source and its version. It runs against the source when it is there (`COBALTITE_COBC`, `COBALTITE_ORACLE`, the MQ queue manager of `tools/mq-qm.sh`) and checks the recorded value; without the source it checks that the recorded value is used.
- The table of codes in the docs is generated from the registry, and a test keeps them equal.

## Run-time rules without a value

A run-time rule which a dialect leaves without a value because no manual settles it is a point of the registry, and the resolver decides it when the program is lowered.

- `POINTS` in `run.rs` of `cobaltite-rules` names the point of each such rule for each scope: the four points `URR020`, `URR040`, `URR041`, `URR042` above.
- `Rules::for_programs` asks the resolver for each, with the policy which the rules carry. A refused point stays unknown, and `needs` of `cobaltite-ir` refuses what depends on it. Its text ends with the refusal of the point, which says how to accept it.
- An accepted point gives its rule the recorded or measured value. The program carries the notice, and `run`, `ir`, `compile` and `java` show it as a warning of kind `unspecified`, once for each source file.
- The interpreter, Java and compiled programs lower the same programs, so they make the same decision.
- While a point is refused, its rule has the first of the values of the point. Only places where every value does the same read it, as `run.arithmetic` of RM/COBOL is read for `+`, `-` and `*` with at most 30 digits.

Still open (the size of this part was underestimated; see the ledger task):

- `SELDOM_NEEDED` stays, for rules which do not apply to a dialect, or whose manual tells a behaviour no value of the rule has. Most of the rules RM/COBOL leaves without a value are such rules, for example `run.integer-dates`, since RM/COBOL has no intrinsic functions. They are not behaviour no manual settles, so they are not points (see "What is not in the registry").
- The fields of `RunRules` are public. Accessors that ask the resolver, so that no place can read a value without a decision, need every reading place to handle a refusal: about 1,100 places.
- `is_limited` and `is_exact` of `run.arithmetic` are still read for other subjects: `environment.rs`, `lower.rs`, `operands.rs` and `national.rs` of `cobaltite-ir`, `calls.rs` of `cobaltite-runtime`, `lib.rs` of `cobaltite-interp`.
- A refusal found while lowering is a diagnostic of kind `not-executable` whose text has the code. It is not yet of kind `unspecified` with the code as `id`, because `cobaltite_ir::Error` has no field for the code.
- The rules executed with evidence `open` or `assumed` (those with this evidence among `URR026` to `URR039`, `URR056` and `URR057` of the inventory) are not asked yet. Refusing them by default refuses every Micro Focus program with a file, a `CALL` or a `COMP-5` item, so the tests and examples of every crate need an explicit level first.
- `SELDOM_NEEDED` still has stand-ins for `run.arithmetic`, `run.program-names`, `run.files.declaratives-after-close` and `run.files.first-declarative`. Where the syntax has a point for one, the resolver sets the rule; a rule file of the user without a point for them is refused only where a program needs one, as before. The stand-ins are not removed yet.

## The interpreter, Java and compiled programs

The three must do the same at every level.

- Points found before the run are decided in `cobaltite-ir` and the semantics, which all three share.
- Points found while running are decided in `cobaltite-runtime` and `cobaltite-description`, which the interpreter and compiled programs share.
- Java stays pure Java. `Unspecified.java` holds the decision of Rust at every point and level, with its text; `crates/cobaltite-java/tests/unspecified.rs` generates it (`COBALTITE_WRITE_UNSPECIFIED=1`), compares it with the file, and runs it with `java` to compare each decision with Rust.
- The translated program carries the resolved policy as a table (`Policy::resolved`), and asks `Unspecified.decide(code, level)` as the Rust code asks `decide`.
- The warnings and refusals have the same texts everywhere: one function in the module writes them, and `Unspecified.java` has them.
- `cobaltite java` warns of the points which the analysis and the lowering accepted with the same lines as `run`, once for each file (`java_warns_as_run_does_uca017_hrlhlhooxt08_udt042_hrlhlhpdf60a` in `apps/cobaltite-cli/tests/unspecified.rs`).
- Cross-check tests run each case at the three levels through the interpreter, Java and a compiled program, and compare output, end, failure and the `unspecified` list byte for byte.
- A back end that cannot do a chosen value refuses, with the code and the name of the back end.

## Inventory

[unspecified-inventory.tsv](unspecified-inventory.tsv) lists the places that refuse because a manual is silent or calls a result undefined, the run-time rules without a value, and the run-time rules accepted with evidence `open` or `assumed`.

- Where the rows come from: the phrases of refusal texts in `crates/`, filtered by hand; undefined run-time results; run-time rules without a value (the stand-ins of `SELDOM_NEEDED` and the refusal of the whole run); accepted rules; MQ; and every point registered since.
- Classes are first guesses: `undefined`, `unspecified` or, for most rows, `unknown`.
- Every registered point has a row, under its code or under the proposed one whose status names it (test `every_point_has_a_row_in_the_inventory`, crates/cobaltite-rules).
- Codes are proposals. The registry task merges places that are one point, such as the same check in the interpreter and in compiled programs.

What the inventory shows:

- Points of the registry with a measured value: `UCA001`, `UCA002`, `UDT044`, `UDT045`, `UFI030` and `UFI049` on GnuCOBOL; `USQ006`, `USQ007`, `USQ008`, `USQ051`, `USQ056`, `USQ060`, `USQ061`, `USQ062`, `USQ068`, `USQ120`, `USQ122`, `UPL001`, `UPL002`, `UPL003`, `UPL004` and `UPL005` on Oracle Database Free.
- The places of screens (`USC`) with GnuCOBOL as their source are measured, and are rules of the GnuCOBOL dialects or stay refused with the measurement.
- Of the run-time rules (`URR`), only those of `ISO1985` take values of GnuCOBOL.
- Of the SQL points (`USQ`), those of Micro Focus OpenESQL have no source. Each Pro*COBOL point needs a check of whether the database or SQLLIB decides it; only the first can be measured.
- MQ: the byte order of an MQLONG field where the program declares no binary item, and the COBOL declaration of MQSD, which differs from the C one.
- PL/SQL: the phrases find no point. Most refusals of the interpreter are what is not implemented yet; Oracle Free is the source of its points (`UPL`).

## Open questions

- Decided: the run-time rules executed today with evidence `open` or `assumed` join the registry, and are refused by default like every point. Tests and examples which need them set the level explicitly.
- Entries with a GnuCOBOL source: measuring them makes them rules, which is the existing rule of evidence. The registry keeps them only until they are measured.

## Implementation

Tasks, in this order. The first comes before all others; the area tasks can then run in parallel.

1. The module: registry format, loader, resolver, `Policy` from `cobaltite.toml` and `--unspecified`, the notice sink, diagnostics and the JSON fields, `Unspecified.java` with its generator, the registry tests, docs (json.md, this page). No point moves yet. Done.
2. The run-time rules: `SELDOM_NEEDED` goes, `RunRules` gets accessors that ask the resolver, and the rules read for other subjects are split.
3. One task per area moves its places onto the resolver: a registry entry, its search record, tests of each level, and the Java side.
   - Micro Focus and Pro*COBOL first: `UAR`, `UDI`, `USQ`, then `UOO`, `UXJ`, `USC`, `UNC`, `UDT`, `UFI`, `UCA`, `UCB`.
   - Then `UCI`, `UDL`, `UMQ`.
   - The GnuCOBOL points are measured with `cobc` and become rules instead.
