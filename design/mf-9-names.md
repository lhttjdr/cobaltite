# Micro Focus 9.0: new reserved words as names, ASSIGN to a declared-nowhere word, and `::` on pointers

Cases: [cases/rules-as-data.tsv](cases/rules-as-data.tsv), rows RAD-089 to RAD-140; rows RAD-001 to RAD-088 of that table remain those of [Rules as data](rules-as-data.md).

## Purpose and limits

- **Reserved words as names:** without `--strict`, a name which is one of the eight words newly reserved in Micro Focus 9.0 against 2.3 Update 2 is told as a warning in `run`, `compile`, `java`, `check` and `lint`. The names which `defined_names` did not have (DECLARE local, FUNCTION-ID, REPORT, report group, class, interface, method, property, delegate, enum) are added to it.
- **Undefined names:** an undefined name which is one of those eight words, or the `TO` of `MOVE FREE TO X` like statements, says in its message that the word is a reserved word of the dialect and gives the ways to keep it.
- **ASSIGN:** at Micro Focus 9.0 a word in `ASSIGN TO` which the program neither declares nor uses elsewhere stays refused by `UFI027`, with a message that cites the 9.0 pages, says the compiler makes an item of `PIC X(255)` and the program must give it a value before `OPEN`, and names the three ways out. 2.3 Update 1 and 2 and 6.0 still open the file of the word; other versions keep their message.
- **`::` on pointers:** at Micro Focus before 10.0 the pointer dereference stays refused; only its message changes, to cite What's New of 9.0 and to say that no page of 9.0 gives its form.
- Not here: the syntax of the statements which these words belong to, sections as functions, `UFI027`'s value and registry wording (the point stays `as-assigned-word`), other 9.0 gaps. Dialects other than Micro Focus are not changed, and `--strict` keeps its old text.

## The words

The eight words are those of `HRLHLHARES01U005` of 9.0 which 2.3 Update 2 (level 18) does not reserve. `words/mf` and `crates/cobaltite-rules/releases/MF.toml` give them by version; the question is always `Dialect::reserves(word)`, never a list of versions in code.

| Word | First level | Reserved at 9.0 |
| --- | --- | --- |
| `ALLOCATE` | 19 (3.0) | yes |
| `FREE` | 19 (3.0) | yes |
| `JSON` | 19 (3.0) | yes |
| `END-JSON` | 19 (3.0) | yes |
| `JSON-CODE` | 19 (table of 6.0) | yes |
| `JSON-STATUS` | 20 (table of 6.0) | yes |
| `DECLARE` | 21 (table of 6.0) | yes |
| `POINTER-32` | 22 (table of 8.0) | yes |

- The table of 3.0 (used by 2.3 Update 2, 3.0, 4.0 and 5.0) has only `ALLOCATE`, `END-JSON`, `FREE` and `JSON`; the table of 6.0 adds `JSON-CODE`, `JSON-STATUS` and `DECLARE`; that of 8.0 and 9.0 adds `POINTER-32`; 10.0 to 12.0 reserve all eight. `Dialect::reserves` reads the table of the version (or level) with the directives in effect, so at 3.0 to 7.0 only some of the eight warn, and after `$SET MFLEVEL"18"`, `$SET REMOVE"JSON"` or `$SET NOMF` none does.
- The title in messages is `Dialect::full_title()` of the effective dialect, as the strict text already uses it: `Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22)` at `MF:VC-9.0` and `MF:LEVEL-22`.

## Parts

| Place | What it does | Used by |
| --- | --- | --- |
| `crates/cobaltite-grammars/src/dialects.rs` | `defined_names` gains the ten positions; `Dialect::reserves_a_word_new_in_9`; `Dialect::new_reserved_names` (the warning); `Dialect::with_source_directives`; reserved-name extraction shared with `Dialect::check` | parser, semantics |
| `crates/cobaltite-parser/src/parser.rs` | `CobolParser::parse_*`: the non-strict warning after the strict branch, only when `self.strict.is_none()`, `self.dialect` is `Some` and the tree is there (parse accepted) | `run`, `check`, `lint`, `compile`, `java`, `format`, `parse`, `batch`, `analyze`, the language server, project `check` and `lint` |
| `crates/cobaltite-backend/src/parser.rs` | `GrammarParser::parse`: the same warning after the strict branch, when `accepted`, `opts.strict` is `None` and `opts.dialect` is `Some`. `PreprocessingParser` adds none of its own: its `CobolParser` gives the warning in `r.warnings` | project `run`, `compile` and `java` (GrammarParser), and the PreprocessingParser path |
| `crates/cobaltite-semantics/src/lib.rs` | `Model::directives: Arc<Directives>` holds the outside directives, set in `analyze_by`; re-exports `why_reserved_word` | check, lint, lowering, Java, graph |
| `crates/cobaltite-semantics/src/forbidden.rs` | `pub fn why_reserved_word(model: &Model, p: &Program, node: &Tree, name: &str) -> Option<String>`: the one place which decides the suffix of an undefined reserved name and the FREE-verb message | `resolve.rs`, `lower.rs` |
| `crates/cobaltite-semantics/src/resolve.rs` | `Resolver::add`: after `why_no_name_constant`, `or_else(why_reserved_word(self.model, p, node, &name))`, appended after `"{full} is not defined: "` | check, lint (semantic issues) |
| `crates/cobaltite-ir/src/lower.rs` | `Lowerer::definition` for `Outcome::Undefined`: when `cobaltite_semantics::why_reserved_word(self.model, self.program, name, &upper(name))` gives a suffix, `format!("{} is not defined: {suffix}", upper(name))` | run, compile, Java, graph |
| `crates/cobaltite-rules/src/lib.rs` | `Rules::mf_is_9_0(&self) -> bool`: the syntax is `MF:VC-9.0`, or `MF:LEVEL-22` which `releases::micro_focus().meant` takes to `VC-9.0` | `cobaltite-ir/src/files.rs` |
| `crates/cobaltite-ir/src/files.rs` | `Lowerer::assigned_name`, `OnlyAssigned::Unsettled`: the `place` text is the 9.0 text when `rules.mf_is_9_0()`, else the text of today; `self.decide("UFI027", &place)` appends the registry wording as before | run, compile, Java, `check --for`, graph (unchanged) |
| `crates/cobaltite-semantics/src/assigned.rs` | unchanged: `only_assigned` and `file_name` answer `OnlyAssigned::File`, `Unsettled` or `WorkFile` for all readers one time | lowering, check remark PRT004, graph |
| `crates/cobaltite-semantics/src/resolve.rs` `dereference_level` | only the text of `ids::DEREFERENCE_LEVEL` changes; condition, callers (`::` on a pointer, `AT`, pointer with subscripts) and id stay | run, check, lint, Java, `check --json` |

## The texts

Write each text with `Dialect::full_title()` in place of `{title}`, `full_title` includes `Micro Focus`. The strict text does not change: `{WORD} is a reserved word of {title}.`

1. **Warning without `--strict`**, at the token of the name, once for each name:
   `{WORD} is a reserved word of {title} and is used as a name. Give it another name, or put $SET REMOVE"{WORD}" or $SET MFLEVEL"18" at the start of the source (ppu1743704978514).`
2. **Undefined name which is one of the eight**, suffix after `"{full} is not defined: "`:
   `{WORD} is a reserved word of {title}. Give it another name, or put $SET REMOVE"{WORD}" or $SET MFLEVEL"18" at the start of the source (ppu1743704978514).`
   `full` is what the place already uses: in `resolve.rs` the name with its qualifiers (`JSON OF G`), in `lower.rs` the bare `upper(name)`. For an unqualified name the two texts are equal and `run` prints one line.
3. **`MOVE FREE TO X` and `ADD FREE TO X`**, suffix after `"{full} is not defined: "`, where `{V}` is the verb of the `freeStatement` (the eight word) and `{PREV}` the verb of the statement before it:
   `{V} is a reserved word of {title} and starts a {V} statement, so {PREV} has no operand. To use {V} as a name, give it another name, or put $SET REMOVE"{V}" at the start of the source (ppu1743704978514).`
   `$SET REMOVE"FREE"` is the remedy tried; `$SET MFLEVEL"18"` removes the reservation of the name but the grammar at 9.0 still reads `FREE` as the statement, so the text names REMOVE alone.
4. **`UFI027` at 9.0**, before the registry suffix which `Lowerer::decide` appends (` (UFI027 unspecified.files.assigned-word-only, unknown: …)`):
   `not supported: a file assigned to {word}, which the program neither declares nor has anywhere else: at 9.0 the compiler makes an item of PIC X(255) for it, and the program must set it before OPEN (eci1743705375553, HRLHLHPDF209). Write the literal "{word}" in place of the word, declare {word} and move the name to it before OPEN, or write EXTERNAL before {word} (HRLHLHPDF209)`
5. **Pointer dereference below 10.0**, after `{text}: `:
   `pointer dereferencing came with 10.0, level 23 (Cumulative Changes 12.0, p. 32); What's New 9.0 (GUID-66AAEFB6) names :: as a qualifier for data names and when dereferencing pointers, but no page of 9.0 gives its form`

## Steps

### 1. The warning without `--strict`

- `Dialect::reserved_name_uses` (private, in `dialects.rs`) is the one list of reserved names: it builds `this = self.with_directives(directives_in(tree))`, takes `defined_names(tree)` and `device_mnemonic_names(tree)`, drops `FILLER`, drops `programName` for GC, and keeps those with `this.reserves(text) == Some(true)`, with the node, the text and the ` with …` suffix of directives outside. `Dialect::check` uses this list for the strict text as today. `Dialect::new_reserved_names(&self, tree: &Rc<Tree>) -> Vec<(TokenRef, String)>` uses the same list, keeps those with `this.reserves_a_word_new_in_9(&text)` and formats the text 1. The predicate is `self.name == "MF" && is one of the eight && this.reserves(word) == Some(true)`; `self.full_title()` is the title of the outer dialect, which has the same version as `this`.
- `defined_names` gains:
  - `(Some("declareStatement"), Some("dataName"))`
  - `(Some("functionIdParagraph"), Some("name"))`
  - `(Some("classIdParagraph" | "interfaceIdParagraph" | "methodIdParagraph" | "propertyIdParagraph"), Some("name"))`
  - `(Some("reportDescriptionEntry"), Some("reportName"))`
  - `(Some("reportGroupDescriptionEntry"), Some("dataName"))`
  - `(Some("delegateIdParagraph"), Some("delegateName"))`
  - `(Some("enumIdParagraph"), Some("enumName"))`
  No end-name is matched: `END CLASS JSON` and `END FUNCTION JSON` have their `name` under `classDefinition` and `functionDefinition`; `REPOSITORY` uses `className`, an `AS` type is `typeName`, and a report `01 FILLER` has dataName `FILLER`, which the reserved-name list drops.
- Emission: in `CobolParser` (`parser.rs`), keep the tree lookup above the branch: `if let Some(dialect) = self.strict { … dialect.check … } else if let (Some(dialect), Some(tree)) = (self.dialect, tree.as_ref()) { for (token, text) in dialect.new_reserved_names(tree) { parse.messages().warn(Some(token), text); } }`. With strict set, `dialect.check` alone runs, so no warning is printed twice. `GrammarParser` does the same with `opts.strict`, `opts.dialect` and its `tree`. `PreprocessingParser` changes nothing. `Dialect::new_reserved_names` applies the source directives to `self` (which already has the outside ones where the caller has them).
- What the commands do with a parser warning, as today with any warning of `results.warnings`:
  - Options `run`, `compile`, `java`: `Reader::Options` gives it through `Sink::parsed`; text `PROG.cbl: warning: 7:11: <text>` on standard error; the program runs or translates or compiles and exits 0. `run --json` gives severity `warning`, kind `syntax`, id `check.syntax.warning`, `exit` 0.
  - `check` and `lint` (Options and project): `file: warning: 7:11: <text>`, exit 0; `--json` the same diagnostic as `run --json`; `strict.len()` is 0.
  - Project `run`, `compile`, `java` (GrammarParser): `PROG.cbl:7:11: <text>` on standard error, exit 0; `run --json` the same warning diagnostic.
  - `analyze`: the warning is in the `warnings` of the unit, as check's messages are. `parse` and `batch` print it, `format` ignores it, the language server shows it as a parser warning. No new code for them.
- `detect.rs` reads `defined_names` in `names`: a class, interface, method, property, delegate, enum, function, report or report group name is now a defined name, so it excludes dialects which reserve it and is excluded from the syntax hints, as a data name does today. `dialects.rs` `indexName` filter and `device_mnemonic_names` keep their own lists.

### 2. The undefined-name hint

- `why_reserved_word` builds the effective dialect of the program from `p.settings.rules` (`rules.read_as.or(rules.syntax)`, as `build.rs` does), then `with_outside(&model.directives)` and `with_source_directives(&node.root())` (a new `Dialect` method that collects `directives_in(root)` and calls `with_directives`, the same as `check`). If that fails or is not `MF`, it gives `None`.
- It gives `None` for a name under a `procedureName` (`PERFORM JSON`, `GO TO JSON` keep today's messages), and for a name which is not reserved (`FREE P1`).
- If `dialect.reserves_a_word_new_in_9(name)` and `dialect.reserves(name) == Some(true)`: text 2; the qualifiers are not looked at, so `DISPLAY JSON OF G` gets it with its full name in check and its bare name in the lowering's line, `DISPLAY X OF JSON` does not (the name is X).
- Else, if `node.ancestor("freeStatement")` gives a statement whose first token `V` has `reserves_a_word_new_in_9(V)` and `dialect.reserves(name) == Some(true)`, and the statement before it in the same sentence is a bare verb (`statement` with only a `verb` child, no operand), let `{PREV}` be that verb and give text 3. `MOVE FREE TO X` and `ADD FREE TO X` are so; `FREE TO X` directly has no statement before it and keeps `TO is not defined`; `MOVE ALLOCATE TO X` and `DISPLAY FREE` produce no undefined-name issue and keep their messages.
- `resolve.rs` formats `"{full} is not defined: {suffix}"`; `lower.rs` formats `"{upper(name)} is not defined: {suffix}"`. Because both ask the one function, the text is equal where the name is unqualified, and `Lowerer::fail` dedups the two equal texts into one line at the run. `check` and `lint` read the semantic issue (`check.names.undefined`), `run`, `compile` and Java read the lowering error (`run.program.not-executable`), as today.

### 3. `UFI027` at 9.0

- `assigned_name` in `crates/cobaltite-ir/src/files.rs` keeps the branch for `OnlyAssigned::Unsettled`; it chooses text 4 when `self.program.settings.rules.mf_is_9_0()`, else the old `place` string word for word. `Rules::mf_is_9_0` looks at `self.syntax` after `MF:` and `releases::micro_focus().meant(version)`, so `MF:VC-9.0` and `MF:LEVEL-22` are 9.0; `MF`, 8.0, 10.0, 12.0 and earlier releases are not. `self.decide("UFI027", &place)` is unchanged: with the policy `refuse` or `measured` it refuses with `place` plus the registry text, before anything is lowered or runs; with `unguaranteed` it accepts `as-assigned-word` and the file of the word is opened with the registry warning, as today. `files.toml` and `Unspecified.java` are unchanged, so the sync test of `Unspecified.java` and the inventory stay as they are; the version scope is 9.0 only, tested at 8.0, 10.0, 12.0 and `MF` beside it (RAD-130) and at 2.3 Update 1/2 and 6.0 (RAD-131).
- `resolve.rs`, `assigned.rs`, `file_name`, PRT004 and the graph do not change: `check` and `lint` do not lower, so they stay silent for `UFI027` as today; `check --json --for run,java,compile` lowers and reports text 4 with `refused_by` all three.

### 4. `::` on pointers

- `dereference_level` in `crates/cobaltite-semantics/src/resolve.rs` keeps its condition (`Colons::None | Colons::Names`), its callers (`qualified_by_colons` for `P1::C1`, `screen_dereference` for `AT`, `high_low` for a pointer with subscripts) and its id `ids::DEREFERENCE_LEVEL`; it replaces only the `format!` text with text 5. One issue is reported at each reference; `check --json` gives `check.dereference.level` with severity error; `run`, `check`, `lint` and Java exit 1. The sibling `QUALIFICATION_LEVEL` text for `x0(2)::x1(2)` and `DEREFERENCE_FLAG` are unchanged, as are `DATA AT P1` (it runs at 9.0 today) and `::` between data names (`qualification_with_colons` runs at 9.0).

## Refusals

| What | Where | When | Code |
| --- | --- | --- | --- |
| Reserved word as a name without `--strict` | parser, warning | during the parse, before any analysis; does not stop anything | none; `check.syntax.warning` in JSON, exit 0 |
| Reserved word as a name with `--strict` | `Dialect::check` | during the parse; unchanged | none; `check.dialect.strict` in JSON, exit 1 for check/lint, run/java/compile stop as today (project `strict = true` run continues as today) |
| Undefined name which is one of the eight, or FREE after a bare verb | `resolve.rs` / `lower.rs` | when names are resolved; nothing executes | `check.names.undefined` (check/lint), `run.program.not-executable` (run/compile/java), exit 1 |
| `ASSIGN TO` a word declared nowhere at 9.0 | `files.rs`, `Lowerer::assigned_name` | when the program is lowered, before anything runs or translates | `UFI027`, `unspecified.files.assigned-word-only`, error, exit 1 |
| Pointer dereference at Micro Focus below 10.0 | `resolve.rs`, `dereference_level` | in the analysis, before lowering | `check.dereference.level`, error, exit 1 |

- Every refusal keeps the id and the place it has; no new refusal is added, and no valid program of today stops. The warning is not counted as a failure by `check` or `lint` and does not stop `run`, `compile`, `java` or `test`. `format` changes nothing.

## Tests

Every row of RAD-089 to RAD-140 gets its test in the code commit, as follows; `COBALTITE_CASES` does not select rows of this table (no `*_cases.txt`), so the tests name the row in a comment and the test name where it helps.

| Where | Tests |
| --- | --- |
| `crates/cobaltite-parser/tests/reserved.rs` | the eight words as data names and other positions, warning text and no duplicate under strict (RAD-089 to RAD-108, RAD-122); the levels and directives with `reserves` (RAD-106, RAD-107, RAD-118); the new `defined_names` positions and their look-alikes (RAD-097 to RAD-104, RAD-140); old strict exact texts unchanged (RAD-105) |
| `crates/cobaltite-parser/tests/detect.rs` | class, method, report, function and report-group names count as names for detection (RAD-121) |
| `crates/cobaltite-interp/tests/micro_focus.rs` | undefined reserved name and FREE-verb messages from `lowered_source` / `lowered_at` at 9.0, 2.3 Update 2, 8.0, IBM, GC, after REMOVE/MFLEVEL, qualified name, `PERFORM JSON`, `FREE P1`, `FREE TO X` (RAD-109 to RAD-117, RAD-138, RAD-139); pointer message at 9.0, 8.0, LEVEL-21, 2.3 Update 2 and runs at 10.0 and `DATA AT P1` at 9.0 (RAD-132 to RAD-136) |
| `crates/cobaltite-interp/tests/mf_assign_printer.rs` | new test for the 9.0 text at MF:VC-9.0 and MF:LEVEL-22 with the registry suffix, old text at 3.0, 5.0, 7.0, 8.0, 10.0, 12.0 and MF, 2.3 Update 1/2 and 6.0 opening the file, ways out, `unguaranteed` (RAD-123, RAD-125 to RAD-131). The existing test `a_word_which_only_assign_has_is_ufi027_hrcdrhcdir1d_hrlhlhpdf209` loops versions none of which is 9.0 and its old text stays; `a_word_which_only_assign_has_is_the_file_in_2_3_u1_2_3_u2_and_6_0_hrcdrhcdir1d` likewise; no existing literal or prefix is edited |
| `crates/cobaltite-java/tests/micro_focus.rs` | a new test for the 9.0 UFI027 text and ways at 9.0 and pointer message at 9.0 and AB at 10.0 (RAD-123, RAD-125 to RAD-136); the existing `a_word_which_only_assign_has_ufi027_hrcdrhcdir1d_hrlhlhpdf209` tests 12.0 (prefix and suffix only), 2.3 Update 2 and 6.0 and stays unchanged |
| `crates/cobaltite-rules/tests/releases.rs` | `Rules::mf_is_9_0` for VC-9.0, LEVEL-22, VC-8.0, VC-10.0, VC-12.0, MF, 2.3 Update 2, and a user release from 9.0 (RAD-123, RAD-130) |
| a new file apps/cobaltite-cli/tests/mf_9_names.rs | Options and project paths of run, check, lint, compile --emit-llvm and java on a warning program: exit 0, one warning, text shapes, `--json` diagnostic id, `strict = true`; `analyze` manifest warnings, `parse`, `batch`, `format` (RAD-089, RAD-105, RAD-119 to RAD-122); undefined messages in the four commands (RAD-109 to RAD-116); pointer messages in the four commands (RAD-132 to RAD-135) |
| `apps/cobaltite-cli/tests/unspecified.rs` | update `examples_of_the_guide_on_assign_hrcdrhcdir1d_hrlhlhpdf209_bkfhfhnames005` for the new 9.0 message block and table of the guide, and test the new message in run/java/compile and `check --json --for` (RAD-123 to RAD-131) |
| `apps/cobaltite-cli/tests/check_for.rs` | `check --json --for run,java,compile` at 9.0 with the new UFI027 text (RAD-124) |
| `apps/cobaltite-cli/tests/graph_warnings.rs` | the unit warnings of `analyze` equal the check warnings for a 9.0 name warning (RAD-120) |
| `apps/cobaltite-cli/tests/guide_strict.rs` | update the example destructuring for the new blocks of strict.md; a new test runs the examples of names 9.0 reserves: warning and ABCD, `$SET REMOVE"JSON"`, `$SET MFLEVEL"18"`, undefined `DISPLAY JSON`, strict old text (RAD-089, RAD-105, RAD-107, RAD-109) |
| `apps/cobaltite-cli/tests/file_cases.rs` / existing `file_cases.txt` | unchanged rows FILES-220 to FILES-229 and FILES-222 run; no new row there, the UFI027 rows are RAD-123 onwards |

## Docs and pages

- `docs/using/strict.md`, `docs/zh/using/strict.md`, `docs/ja/using/strict.md`: change the bullet `To have nothing reported… Nothing then tells…` (the warning without strict of the eight new words of 9.0 is an exception), add the section on the names Micro Focus 9.0 reserves without `--strict` with three COBOL examples and commands (the warning program, `DISPLAY JSON` undefined, the program with `$SET REMOVE"JSON"` and `$SET MFLEVEL"18"`), the exact messages 1 and 2, the strict old text, and the pointers to ASSIGN and `::`. `guide_strict.rs` runs them in the three languages.
- `docs/using/input/README.md`, `docs/zh/using/input/README.md`, `docs/ja/using/input/README.md`, section "A word which the program does not declare": add the 9.0 message 4 as its own block (with its command `cobaltite run --dialect MF:VC-9.0 PROG.cbl`), say that the message names the literal, the declared item and `EXTERNAL`, and that `MF:VC-9.0` differs from the other versions by that message while the ways out are the same; keep the existing text for `MF` and the other versions, and the table of files unchanged. `unspecified.rs` runs the three languages' examples and compares the blocks.
- `docs/dialects/compatibility-notes/strict-mode.md`, `docs/zh/…`, `docs/ja/…`: in the note on reserved words by level, add that without strict the eight words new at 9.0 used as names are warned in run, check and lint, with the wording 1; that the undefined message of those words names them (wording 2, and FREE after a bare verb wording 3); that the ASSIGN message at 9.0 is wording 4 with its ways out; that the pointer message at 9.0 and below is wording 5; and that strict text is unchanged.
- `docs/dialects/compatibility/README.md`, `docs/zh/…`, `docs/ja/…`: line of "Reserved words: strict mode also reports…" adds the eight words warned without strict; the `ASSIGN TO` bullet at the end of the version notes adds that at 9.0 the `UFI027` message says the compiler makes `PIC X(255)` and names the ways out.
- `docs/dialects/compatibility/execution.md`, `docs/zh/…`, `docs/ja/…`, the `UFI027` section: say what the 9.0 refusal tells and that 2.3 Update 1/2 and 6.0 open the file; `docs/ai/graph-export/README.md`, zh and ja: the UFI027 wording as written is unchanged (the file name of a word is the word as written only for 2.3 Update 1/2, 6.0 and accepted `UFI027`), so no change there.
- `docs/dialects/compatibility-notes/diagrams.md`, `docs/zh/…`, `docs/ja/…`, the pointer dereferencing paragraph: say that What's New 9.0 (`GUID-66AAEFB6`) names `::` when dereferencing pointers but no page of 9.0 gives its form, and that the message at levels 22 and below says so.
- `docs/using/json.md`, `docs/zh/…`, `docs/ja/…`, row `check.syntax.warning`: the description adds "such as a reserved word of Micro Focus 9.0 used as a name"; `crates/cobaltite-semantics/src/ids.rs` has the same words in its description.
- `docs/README.md`, `docs/zh/README.md`, `docs/ja/README.md`: the one-line description of strict.md adds the names which Micro Focus 9.0 reserves and the warnings without strict.
- `docs/evidence/README.md`: the search record is there under "Micro Focus 9.0: reserved words used as names, ASSIGN and `::` on pointers". The 9.0 English pages cited (`ppu1743704978514`, `eci1743705375553`, `gyz1743705106074`, `zfl1743704960909`, `fkq1743704967100`, `wfj1743705870699`, `pdh1743705022000`, `mtj1743705375470`, `xup1743705375653`, `xoa1743705375389`, `idj1743705940773`) are in the reference/micro-focus/visual-cobol-9.0-en folder with their row in `reference/README.md` and line in `reference/SHA256SUMS`; the Japanese What's New page `GUID-66AAEFB6-1C19-49B3-BD66-3DF0730F0431` is in the reference/micro-focus/visual-cobol-9.0-ja folder likewise; `editions.tsv` is regenerated with `tools/dev/editions.py`.

## Decisions

- **Only the eight words new against 2.3 Update 2, and only where reserved.** The warning and the undefined hint ask `Dialect::reserves` on the effective dialect, so levels, `$SET MFLEVEL`, `$SET REMOVE`, `NOMF` and user word rules answer by themselves; no version list in the code besides the eight names. All other reserved words keep the strict report alone; all other dialects are unchanged.
- **One parser place, the warning like any other warning.** It is emitted in `CobolParser` and `GrammarParser`, not by a second call of `dialect.check`, so the strict findings are not duplicated and every command which reads a source shows it with the rules of the parser (id `check.syntax.warning`, kind `syntax`, exit 0). The strict path and its text stay as they are, and the twelve exact-text tests stay.
- **`defined_names` is the one list of names.** The ten new positions are added there; `check`, `new_reserved_names` and `detect` all read it. End-names, REPOSITORY, type names and FILLER are not definitions of a name.
- **The undefined hint is one function of the semantics.** `why_reserved_word` builds the dialect with the outside and source directives from `Model::directives` and the root of the node, and gives the same suffix to `resolve.rs` and `lower.rs`; the prefix stays `{full} is not defined` (`user_functions.rs` matches it). The hint is for the name itself, not for a qualifier, and not for a procedure name.
- **The FREE rule asks for the bare statement before.** Only a `freeStatement` whose verb is one of the eight reserved words, preceded in its sentence by a statement with only a verb (the incomplete `MOVE`, `ADD`, …), and whose operand is itself a reserved word (TO) gives the message that names the verb; so a genuine `FREE TO X` and `FREE P1` are untouched. This is why `MOVE FREE TO X` tells the reason instead of only `TO is not defined`.
- **UFI027 at 9.0 only.** The message cites the 9.0 pages and says `PIC X(255)` only where those pages are of the version read (`VC-9.0`, and `LEVEL-22` which stands for it); earlier and later versions keep today's text, 2.3 Update 1/2 and 6.0 keep opening the file, and the policy and registry wording are not changed.
- **`p::a` stays refused at 9.0.** What's New 9.0 names `::` when dereferencing pointers, but no page of 9.0 gives the form; the message cites both that note and the 10.0 changes (level 23). Only `dereference_level` changes; `QUALIFICATION_LEVEL` and `DEREFERENCE_FLAG` stay.
- **The rule is not an option.** No new setting, rule or id: the ways out are the manual's (`REMOVE`, `MFLEVEL`, another name), the ASSIGN ways are those of today, and the warnings are shown by every command which shows parser warnings.

## Known limits

- The full golden and NIST runs and the workspace run are not measured here (the pool is down); they run in the pool with the code. The programs of the tests which name the eight words in the new positions under `--strict` would newly stop there; none was found in the existing tests by reading, and the pool run tells.
- A qualified undefined name keeps the two messages of today (`JSON OF G is not defined` from the analysis, `JSON is not defined` from the lowering), both with the hint; a reserved word which is only a qualifier (`X OF JSON`) is not changed.
- The warning has no id of its own and no setting to silence it; `--strict` replaces it by the old strict text.
- Other releases which refuse `UFI027` keep the old wording, which names the literal and the declared item but not `EXTERNAL`.
- No page tells what an implicit item which is never set holds before `OPEN`; the 9.0 message does not say.
- The formatter prints no parser warnings.
