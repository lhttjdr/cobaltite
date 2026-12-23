---
id: T0364
title: "UB module: XML/JSON (UXJ)"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 2.0
actual_min: 18
progress: 75
started: 2026-12-24 07:00
finished:
state: blocked
worktree: ../koopa-rs-t0364-ub-xml-json
branch: t0364-ub-xml-json
depends: T0359
claims: see item 6 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
commits: []
updated: 2026-12-24 07:18
---

## Brief

Item 6 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-24 07:00 → 07:18 runtime-engineer (18 min)

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 07:10 runtime-engineer: started; read registry module, markup.toml (empty), inventory UXJ001-016, both markup.rs, the MF markup tests; progress 5% (reading). Plan: lowering points ask decide in ir markup.rs; run-time points are decided when lowered and carried in the statement (runtime markup structs + llvm emit copy), so interp and native share one text; Java refuses all XML/JSON statements already.

- 2026-12-24 07:14 runtime-engineer: code written. Points: 26 registered (UXJ001-006, 008-025, 027, 028), all class unknown, no values, so every level refuses; UXJ007 retired (other dialects not researched: "What is not in the registry"), UXJ026 retired (JSON GENERATE SUPPRESS-leaves-nothing differs by MF version, GUID-EA039140: a versioned rule, not UB; refusal left as it was). Places reached for IBM and MF got one point each (scopes differ). Added 12 places the phrase search missed (NOPRESERVECASE JSON, non-ASCII NAME, non-ASCII characters, JSON text after value, XMLSS undeclared prefix, MF halves). Lowering: ir/markup.rs decide()+unsettled(); run time: decided at lowering, carried in runtime markup structs (`Unsettled`), llvm emit copies it, description/markup.rs refuses with the carried text, so interp = native. Java refuses all XML/JSON statements already (lib.rs:307). Old texts kept as the place, registry text appended in parentheses, so existing tests keep matching.
- 2026-12-24 07:16 runtime-engineer: evidence: LR 6.4 XML GENERATE pp. 479-488 and PG 6.4 ch. 38 pp. 663-676 do not name DECIMAL-POINT IS COMMA (UXJ010), JSON GENERATE "period regardless"; recorded in docs/evidence.md#xml-json-registry (en/zh/ja). LR 6.4 passes over elementary FILLER only (UXJ012).
- 2026-12-24 07:18 runtime-engineer: state blocked (waiting for the box, not a defect). tests + docs written; nothing built or run (no box). progress 75% (code, tests, docs done; build, Unspecified.java regeneration and test runs left). Ready for box. EC2 commands (worktree t0364-ub-xml-json), in one call:
  1. `cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A7 | head -120`
  2. `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"` then copy back: `r.sh 'cat ~/standard-85/w/t0364-ub-xml-json/src/crates/cobaltite-java/src/Unspecified.java' > crates/cobaltite-java/src/Unspecified.java`
  3. `cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test manual_pages -p cobaltite-interp --test unspecified_markup --test markup --test micro_focus 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"`
  4. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile -- markup 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal|Skipped"` (native: markup-unspecified-mf and the existing markup-* cases)
  5. `cargo test --locked -p cobaltite-java --test unspecified -p cobaltite-cli --bin cobaltite unspecified 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"`; then `rm -rf ~/standard-85/w/t0364-ub-xml-json/target/tmp`
  Risky cases to watch in unspecified_markup: UXJ014/019 (index item in SUPPRESS EVERY), UXJ015/020 (explicit + generic SUPPRESS), UXJ012/018 (FILLER group), UXJ022 (non-ASCII literal).

## Result

Not committed yet (rule: no untested commit). Uncommitted in the worktree:
- code: crates/cobaltite-ir/src/markup.rs, crates/cobaltite-description/src/markup.rs, crates/cobaltite-runtime/src/markup.rs (`Unsettled`), crates/cobaltite-llvm/src/emit/markup.rs (copies it), crates/cobaltite-rules/unspecified/markup.toml (26 points, 2 retired);
- tests: crates/cobaltite-interp/tests/unspecified_markup.rs (every point x 5 policies; cases cover the area), apps/cobaltite-cli/tests/compile/markup-unspecified-mf.{cbl,args,shows} (native = run at UXJ=unguaranteed);
- docs: unspecified-behaviour.md table rows + notes, compatibility.md "XML and JSON" paragraph, evidence.md#xml-json-registry, all en/zh/ja; unspecified-inventory.tsv UXJ rows (28).
- Left for the box: crates/cobaltite-java/src/Unspecified.java must be regenerated (step 2) and committed with the rest.
Open: lowering refusals still reach JSON as kind `problem`/`run.program.not-executable`, not kind `unspecified` with id = code: the IR error has no code field (syntax.rs, cli run.rs; shared by every area task: PM to assign). Run-time refusals have no `failure.id` yet (same). UXJ026 (versioned MF behaviour) needs a rule-file task. The "Inventory" summary table in unspecified-behaviour.md (T0356 snapshot: UXJ 16 rows) was left as it was.

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
- 2026-12-24 07:18 runtime-engineer → PM: (1) shared need for all UB area tasks: an IR error carrying the point code so lowering refusals become diagnostics of kind `unspecified` (crates/cobaltite-ir/src/syntax.rs Error, apps/cobaltite-cli/src/run.rs:286), and `failure.id` for run-time refusals; not in my claims. (2) Merge note: every area task adds rows to the same table in docs/unspecified-behaviour.md (en/zh/ja) and regenerates crates/cobaltite-java/src/Unspecified.java; resolve by regenerating after the merge. (3) T0364 touched crates/cobaltite-runtime/src/markup.rs and crates/cobaltite-llvm/src/emit/markup.rs besides the two listed files (needed to carry run-time decisions to native).
- 2026-12-24 07:19 pm: ready for box (uncommitted). Shared JSON gap (IR error code field, runtime failure.id) split to T0373; UXJ026 rule split to T0374.
