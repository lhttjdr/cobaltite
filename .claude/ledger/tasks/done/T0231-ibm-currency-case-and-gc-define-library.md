---
id: T0231
title: IBM CURRENCY literal case and unquoted form; GC CBL DEFINE when the parser gets no dialect (library use)
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.5
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0231-ibm-currency-gc-define
branch: t0231-ibm-currency-gc-define
depends: [T0206]
claims: [crates/cobaltite-rules/src/options.rs (CURRENCY), parser CBL option literal case, GC DEFINE skip wiring]
evidence: [tasks/T0206-ibm-gc-esql-options-batch.md Log (pre-review) and Notes]
commits: [2442d5278]
updated: 2026-12-23 01:02
---

## Brief

From the T0206 pre-review, older over-accepts: (1) CURRENCY('f') is upper-cased by the parser to 'F' (the sign's case matters, PG SC27-8714-03 p.358); (2) unquoted CURRENCY(F) is accepted although the page asks for a literal; (3) CURRENCY(X'nn') still refused - check whether the page allows it. (4) A caller using Rules GC with a parser given no dialect (lowered(GC, …) helper, library use, e.g. an indexer linking the crates) would count a CBL DEFINE silently; make the skip follow the rules, or refuse. Tests naming pages / cobc 3.2 measurements.

## Time
- 2026-12-23 00:17 → 00:25 runtime-engineer (8 min)

- 2026-12-23 00:24 → 00:30 reviewer (6 min)
- 2026-12-23 00:30 → 00:34 runtime-engineer (4 min)
- 2026-12-23 00:55 → 01:02 runtime-engineer (7 min)

## Log

- 2026-12-22 pm: created from the T0206 pre-review.
- 2026-12-23 00:17 runtime-engineer: started; read brief and T0206 Log/Result; worktree at main 85dddaa82
- 2026-12-23 00:19 runtime-engineer: PG 6.4 SC27-8714-03 p. 358 read (pdftotext): literal is "a valid COBOL alphanumeric literal (optionally a hexadecimal literal) that represents a single character", delimited by quotes or apostrophes; not a figurative constant, Z, DBCS or national literal → (1) keep case, (2) unquoted refused, (3) X'nn' allowed. DEFINE option pp. 360-361
- 2026-12-23 00:21 runtime-engineer: options.rs: new fn `ibm_currency` reads the literal from `Setting::text` (arguments are upper-cased by `parts`), quotes with doubled quote, X'..' decoded by `cobaltite_core::util::decode_bytes` as the CURRENCY SIGN clause does (semantics build.rs `currency_literal`); CURR/CURRENCY dropped from the final Refused("") or-list (now unreachable); test `ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358`
- 2026-12-23 00:22 runtime-engineer: (4) conditional_compilation.rs marks a CBL/PROCESS node with DEFINE as `processDefinesCounted` / `processDefinesIgnored`; rules `Settings::process_defines_read_otherwise(ignored)` (GC+counted, IBM+ignored → refusal); semantics options.rs `take` refuses; interp test `define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361`
- 2026-12-23 00:24 runtime-engineer: docs en/zh/ja compatibility.md (IBM options bullets: case, quotes, hex; cobc paragraph: library refusal). No version-table cell changes (CURRENCY stays supported; refusals narrower/wider only in form). Not built (box down). progress 85% (code+tests+docs; EC2 run and commit left)

- 2026-12-23 00:29 reviewer: pre-review of the uncommitted diff → changes needed. Code matches PG 6.4 p. 358 (pdftotext: literal quoted, hex allowed, figurative/null-terminated/DBCS/national refused; p. 64 hex example). Findings:
  (1) BUG: CBL CURRENCY('f') + PIC ff9.99 edits as "F12.50", not "f12.50": semantics build.rs:229 `pictures()` puts the option sign only in `currency`, not in `currency_strings` as the CURRENCY SIGN clause does for a lower-case sign (build.rs:454-459); pictures are upper-cased (picture.rs:81) and Editing prints the picture char. Docs claim "`CURRENCY('f')` makes `f` the sign". Fix in pictures() (non-GC: push (c, c) when c is lower case) + interp test like options.rs:114 with 'f' → "f12.50". No end-to-end test that the lower-case literal survives the parser either.
  (2) DOUBT/over-accept: with sign 'f', PIC FF9.99 is taken too (picture.rs:82 compares upper case), though IBM treats case as distinct (LR pp. 129-130, cited at build.rs:445). Pre-existing for the clause; refuse or record as open.
  (3) GAP: has_define_options (conditional_compilation.rs:24-30) does not mark NODEFINE/NODEF, which define_options (l. 278) also acts on (clears parameters, incl. those from with_parameters). GC rules + no-dialect parser + given parameters + `CBL NODEFINE` silently drops them; IBM rules + GC reader keeps them. Mark NODEFINE/NODEF too and extend the test.
  (4) MINOR: u8::from_str_radix accepts a leading '+': CURRENCY(X'+4') → U+0004 accepted (rules options.rs ibm_currency hex branch); check is_ascii_hexdigit. Same in semantics build.rs:1942 currency_literal.
  (5) Marker consumers: same pattern as the existing `notKnown` marker (conditional_compilation.rs:87); the empty Start node adds no text, so `line()` is unchanged. Output changes only in raw tree dumps (XML/JSON tree, LSP tree views) of sources with CBL/PROCESS DEFINE in an active branch; no testdata/golden/NIST source has one (grep), so golden is unaffected; CFG/DFD JSON come from semantics.
  (6) Compiles by reading: [char; N] patterns are stable (picture.rs already uses starts_with(['X','A'])); join(&String) as in build.rs:1936. Tests have their own #[test]; names cite p358 / pp. 360-361 / cobc 3.2. Docs en/zh/ja synced, CJK spacing ok; no version-table cell change needed. The X'C2A3' assert depends on COBALTITE_ENCODING being unset (source_encoding reads it).
- 2026-12-23 00:30 runtime-engineer: round 2 (PM items 1-4). LR 6.4 p. 129 read: "Unlike all other PICTURE clause symbols, currency symbols are case sensitive. For example, 'D' and 'd' specify different currency symbols."
- 2026-12-23 00:31 runtime-engineer: (1) build.rs `pictures()`: lower-case option sign → `currency_strings` (c, c) unless GC, as the clause does; the clause now also drops that entry when it replaces the option (PG p. 358: option ignored with the clause). Test `ibm_currency_option_case_sc27_8714_03_p358_language_reference_p129` (interp options: 'f' → "f12.50", CURR("w"), X'66', x'40', through the parser). (3) picture.rs: `PictureSettings::currency_case_sensitive` (IBM only, set in `pictures()`); `Picture::parse` refuses a letter in the other case than a currency symbol; MF keeps case-insensitive (HRLHLHPDF205), GC and others unchanged (GC lower-case open in todo.md). Tests: currency_signs `symbols_in_lower_case` (IBM "f" + FF9.99 / fF9.99 / PICTURE SYMBOL "f" + F9.99 refused; "F" + FF9.99 ok)
- 2026-12-23 00:32 runtime-engineer: (2) `has_define_options` marks NODEFINE/NODEF too; messages now "DEFINE or NODEFINE … counted / ignored"; interp test extended: CBL NODEFINE, PROCESS APOST,NODEF; GC rules with no-dialect and IBM reader, IBM rules with GC reader, and the matching pairs ok. (4) hex digits checked with is_ascii_hexdigit in rules `ibm_currency` and semantics `currency_literal` (also removes a possible slice panic on non-ASCII digits there); tests X'+4', X'-1' (rules), X"+4" X"-1" X"4" X"G0" for the clause in IBM/MF/GC (currency_signs `hexadecimal_literals`). Docs en/zh/ja: hex digits sentence, IBM case bullet, DEFINE/NODEFINE wording. progress 85% (EC2 run and commit left)
- 2026-12-23 00:58 runtime-engineer: EC2 check 1: E0433, cobaltite-semantics has cobaltite-cobol only as dev-dependency → the two mark names are private consts in semantics options.rs, kept equal to those of cobaltite-cobol by unit test `process_define_marks_are_those_of_the_preprocessing`; check 2: 0 warnings
- 2026-12-23 01:01 runtime-engineer: EC2 green (counts in Result); no IBM program elsewhere tripped the case-sensitive currency check; committed 2442d5278; progress 100% (all brief items + review items, tested, committed)
- 2026-12-23 00:35 reviewer: delta re-review round 2 PASS (read only). (1) pictures() build.rs:229-245 option lower-case sign -> currency_strings (not GC); clause drops it via retain at build.rs:463. (2) has_define_options marks NODEFINE/NODEF; test covers GC rules read as none/IBM, IBM rules read as GC, matching pairs. (3) currency_case_sensitive set only in picture.rs Default (false) and build.rs pictures() (family==IBM); every Picture::parse caller uses program.pictures (build.rs:1425, ir reports.rs:608) or Default (layout.rs:141, storage.rs:331, build.rs:1752; no letters) so MF/GC/others unchanged; test literals use ..default, compiles by reading. (4) is_ascii_hexdigit in rules ibm_currency and build.rs currency_literal; tests X'+4'/X'-1'. No blocking doubts.

## Result

Commit 2442d5278 on t0231-ibm-currency-gc-define (from 85dddaa82), green on EC2 2026-12-23: cargo check --workspace --tests 0 warnings; -p cobaltite-rules all binaries ok (lib 60/60, manual_pages ok); -p cobaltite-cobol -p cobaltite-semantics all ok; -p cobaltite-interp 891 passed, 0 failed (33 result lines); COBALTITE_GOLDEN=full golden 3/3. target/tmp and target/release deleted.

Files:
- crates/cobaltite-rules/src/options.rs: `ibm_currency` (p. 358: case kept, quotes required, X'..' taken, figurative/Z/G/N/NX refused, hex bytes not one character refused); `Settings::process_defines_read_otherwise`; test `ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358`
- crates/cobaltite-cobol/src/sources/conditional_compilation.rs: consts `PROCESS_DEFINES_COUNTED/IGNORED`, fn `has_define_options`, marker added in `saw` (lines with DEFINE/DEF/NODEFINE/NODEF, active branch)
- crates/cobaltite-semantics/src/options.rs: `take` refuses a marked line read otherwise than the rules
- crates/cobaltite-semantics/src/build.rs: `pictures()` (option sign in lower case → currency string; IBM case sensitive); clause drops the option's currency string; `currency_literal` hex digits only
- crates/cobaltite-semantics/src/picture.rs: `PictureSettings::currency_case_sensitive`, check in `Picture::parse` (LR 6.4 p. 129)
- crates/cobaltite-interp/tests/options.rs: tests `define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361`, `ibm_currency_option_case_sc27_8714_03_p358_language_reference_p129`
- crates/cobaltite-interp/tests/currency_signs.rs: `symbols_in_lower_case` (IBM case), `hexadecimal_literals` (X"+4" etc.)
- docs/{,zh/,ja/}compatibility.md: IBM option bullets (CURRENCY case/quotes/hex), CURRENCY SIGN paragraph (hex digits) and lower-case bullet (IBM case sensitive), cobc paragraph (library refusal, NODEFINE). No version-table cells change; todo.md has no entry for these.

EC2 commands (worktree name `t0231-ibm-currency-gc-define`):
```
ec2.sh t0231-ibm-currency-gc-define 'CARGO_INCREMENTAL=0 cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'
ec2.sh t0231-ibm-currency-gc-define 'CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-rules --lib options 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
ec2.sh t0231-ibm-currency-gc-define 'CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test cics_translator 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
ec2.sh t0231-ibm-currency-gc-define 'CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-interp --test options --test currency_signs 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
ec2.sh t0231-ibm-currency-gc-define 'CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-cobol -p cobaltite-semantics 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
ec2.sh t0231-ibm-currency-gc-define 'CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-interp 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
ec2.sh t0231-ibm-currency-gc-define 'CARGO_INCREMENTAL=0 COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
```
(golden full because the preprocessor adds a node to CBL/PROCESS lines with DEFINE and picture.rs changed; whole cobaltite-interp/semantics because pictures of all IBM programs pass the new check; then delete target/tmp and target/release.)

Risks to look at in the run: the marker node in tree dumps for IBM sources with CBL DEFINE/NODEFINE; IBM programs elsewhere (tests, NIST is COBOL85) with a letter currency symbol whose pictures use the other case are now refused; the parser must accept `X"+4"`/`X"G0"` in SPECIAL-NAMES (grammar: `'X' ++ str`).

Open (not in scope): IBM symbols "F" and "f" together are still refused (DATA_CURRENCY_CASE), as `currency_string` lookups are by upper case; an option sign and a first clause giving the same single symbol leave the pre-existing equality check in `Program::currency` (build.rs) to clear a later clause's list.

## Notes for others
- 2026-12-23 pm: dispatched (box down; write uncommitted, pre-review, then test in the next box round). T0234 waits for this (shares options.rs).
- 2026-12-23 pm: 2442d5278 verified; post-review change only the DEFINE marker constants (build fix, with an equality test). ready-to-merge.
- 2026-12-23 01:06 integrator: merged in batch 205 (main a4439ab93, pushed); full merge test green (2674 passed, golden full ok, NIST Java 380/383/382, compiled 392/403/403).
- 2026-12-23 pm: merged in batch 205 (main a4439ab93, pushed); 2674 passed, golden full, NIST unchanged.
