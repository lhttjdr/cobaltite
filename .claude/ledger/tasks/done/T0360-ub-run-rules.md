---
id: T0360
title: "UB module: run-time rules: drop SELDOM_NEEDED, accessors ask the resolver; the 14 open/assumed rules"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 45
progress: 100
started: 2026-12-24 07:00
state: merged
worktree: ../koopa-rs-t0360-ub-run-rules
branch: t0360-ub-run-rules
depends: T0359, T0040
commits: 11d8ddec1 be472ec1f
claims: see item 2 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
updated: 2026-12-24 09:52
---

## Brief

Item 2 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-24 07:00 → 07:21 runtime-engineer (21 min)
- 2026-12-24 09:27 → 09:46 runtime-engineer (18 min)
- 2026-12-24 09:46 → 09:52 runtime-engineer (6 min, review fixes)

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 07:00 runtime-engineer: started in worktree koopa-rs-t0360-ub-run-rules (main 525ce317d; T0040 merged, T0359 in main); reading unspecified.rs, run.rs, design doc.
- 2026-12-24 07:08 runtime-engineer: SIZE WRONG. Measured: RunRules fields are read at ~1,160 places (grep `\.<field>\b` over crates/apps); private fields + accessors that can refuse means an error path at each. SELDOM_NEEDED (35 entries since T0040) holds two kinds: (a) rules no manual settles (MF 3, RM arithmetic + program-names, GC+ACU/GC+RM accept) and (b) rules that do not apply or whose manual tells a behaviour no value has (most of RM's 22). Kind (b) is "not in the registry" by the design, so dropping SELDOM_NEEDED needs Option-typed fields, not registry points. The 14 open/assumed rules with default refuse would refuse every MF program with a file (FILE_RULES has assigned-name, status, rest-of-area), a CALL (program-names) or COMP-5 (byte-order). Rules::of(Dialect::MicroFocus) is built directly in ~40 test files (interp, java, parser, semantics, backend) plus the NIST/golden harnesses, all outside claims. New estimate for the rest: L, 12–18 h raw (split proposal under Notes).
- 2026-12-24 07:15 runtime-engineer: did slice A (within/near claims, default behaviour unchanged):
  - registry URR014/015/020 (MF), URR040 (GC accept), URR041/042 (RM arithmetic, program-names) in crates/cobaltite-rules/unspecified/run.toml;
  - run.rs: POINTS table, point_of, Decided, Run::for_programs(scope, policy), Rules::scope(), Rules::for_programs(); SELDOM_NEEDED narrowed to kind (b), with a doc comment saying so;
  - a refused point leaves the key unknown, and needs/unknown_rule/needs_all append the registry text in brackets to the old text (lower.rs with_refusals), as T0364 does until T0373;
  - an accepted point sets the value through the rule's own parser and puts a Notice on ir::Program.unspecified; the CLI run/ir/compile turn it into a warning of kind `unspecified`, once per file (apps/cobaltite-cli/src/run.rs accepted_points).
  - Tests: rules tests/unspecified.rs (+5 tests, POINTS counted as asked), files.rs/rm_cobol.rs moved to the new API, interp micro_focus_probes.rs (ACCEPTED: PROBE29/39/40 at refuse/unguaranteed/measured), cli tests/unspecified.rs (run text + JSON).
  - Docs en/zh/ja unspecified-behaviour.md: my rows, bullets, and the section "Run-time rules without a value" rewritten with what is done and what is still open. Inventory: status of URR005-025, rows URR040-042 added.
  - NOT compiled, NOT committed (no box). progress 30% = slice A of 4 parts (A points+resolver, B Option fields/accessors + drop SELDOM_NEEDED, C split is_limited/is_exact, D the 14 with test overrides).
- 2026-12-24 07:21 runtime-engineer: coordinator note (T0373 will add the code field to IR errors): slice A already keeps the old texts and appends the registry text in brackets; the switch to the code field comes after T0373. Ready for box. Commands (worktree name t0360-ub-run-rules); filter each with `grep -E "test result|FAILED|panicked|error:|overflow|signal|^warning"`:
  1. `cargo check --locked --workspace --tests` (fix new warnings)
  2. `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`, then copy crates/cobaltite-java/src/Unspecified.java back (6 new points), then run it again without the variable
  3. `cargo test --locked --no-fail-fast -p cobaltite-rules` (unspecified, files, rm_cobol, manual_pages)
  4. `cargo test --locked --no-fail-fast -p cobaltite-ir`
  5. `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_probes --test rm_cobol --test gnucobol --test micro_focus`
  6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test unspecified` and `-p cobaltite-cli --lib unspecified`
  Risks on the first run:
  - PROBE39 with URR014=unguaranteed is asserted as Fails("...started\n") (a WRITE after CLOSE, with no declarative). Adjust it to the real end if that differs.
  - The JSON `position.file` of the warning is asserted as "S.cbl".
- 2026-12-24 09:28 runtime-engineer: box up (user approval 09:24); waited for /var/lib/tools (fresh setup) until 09:37.
- 2026-12-24 09:45 runtime-engineer: EC2 (worktree t0360-ub-run-rules): `cargo check --locked --workspace --tests` 0 warnings; Unspecified.java regenerated (+18 lines) and copied back; java --test unspecified 2/2; -p cobaltite-rules 11 binaries 152/0 (unspecified, files, rm_cobol, manual_pages among them); -p cobaltite-ir no tests; interp micro_focus_probes 78/0, micro_focus 167/0 (4 ignored), rm_cobol 2/0, gnucobol 27/0; cli --test unspecified 3/3, --lib unspecified 5/5. No fixes needed (PROBE39 and S.cbl assertions held). Pre-existing bin-only warning: FILE_TIME_LAG unused (cli index_cache.rs, not touched). Committed 11d8ddec1; target/tmp removed. progress 100% = part A, the scope of T0360 (B/C/D are T0375/T0376/T0377).

- 2026-12-24 09:52 runtime-engineer: review fixes (coordinator): (1) cobaltite java warns of accepted points as run does (java.rs, test java_warns_of_accepted_run_time_points_hrlhlhclanu020, docs list java); (2) SELDOM_NEEDED keeps closed_files_have_modes, finds_files_before_modes, precision, program_names (doc bullet updated; removal is T0375); (3) test URR040=measured refused (NotMeasured). EC2: check --workspace --tests 0 warnings; rules 152/0; interp probes 78, micro_focus 167 (4 ign), rm_cobol 2, gnucobol 27; cli --test unspecified 4/4; java --test unspecified 2/2. Committed be472ec1f; target/tmp removed.
## Result

Part A committed as 11d8ddec1 plus review fixes be472ec1f (branch t0360-ub-run-rules), tested green on EC2 (Log 09:45). 17 files:
- crates/cobaltite-rules/{src/run.rs, src/lib.rs, unspecified/run.toml, rules/RM-run.toml (header comment), tests/unspecified.rs, tests/files.rs, tests/rm_cobol.rs}
- crates/cobaltite-ir/src/{lower.rs, lib.rs}
- apps/cobaltite-cli/{src/run.rs, tests/unspecified.rs}
- crates/cobaltite-interp/tests/micro_focus_probes.rs
- docs/{,zh/,ja/}unspecified-behaviour.md, docs/unspecified-inventory.tsv

Plus crates/cobaltite-java/src/Unspecified.java (regenerated, 6 points).

Not done: B, C, D (see Notes, split proposal). compatibility.md is unchanged: the default behaviour is the same, and only opt-in levels were added for 4 points.

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
- 2026-12-24 07:21 runtime-engineer → PM: paths used beyond item 2's list. All are small edits to callers of the run-rule API:
  - crates/cobaltite-rules: src/lib.rs (re-export); tests/files.rs, tests/rm_cobol.rs, tests/unspecified.rs (new for_programs API; POINTS counted as asked); rules/RM-run.toml (one comment line)
  - crates/cobaltite-ir/src/lib.rs (Program.unspecified)
  - apps/cobaltite-cli/src/run.rs and tests/unspecified.rs: warning hook for notices found while lowering. Other area tasks can reuse `Program.unspecified` and `accepted_points`.
  - crates/cobaltite-java/src/Unspecified.java (regenerated)
- 2026-12-24 07:21 runtime-engineer → PM: split proposal for the rest of T0360 (raw hours):
  - B "RunRules: Option for kind-(b) rules + accessors, drop SELDOM_NEEDED": L, 6–9 h.
  - C "split the non-arithmetic reads of is_limited/is_exact into rules of their own": M, 2–3 h. Touches ir environment/operands/national, runtime calls.rs, interp lib.rs.
  - D "the 14 open/assumed rules, refused by default": M–L, 4–6 h. Needs claims on every test file that builds MF/IBM/RM rules (~40 files in interp/java/parser/semantics/backend/cli, plus the NIST/golden harnesses), and a decision on the form of the override (proposal: a test helper `Rules::accepting(&[codes])`, or a policy in each harness).
  - ISO1985 (URR039, `run = "open"` over ~50 keys) would refuse almost every ISO program by default. Needs the user to confirm this is intended.
- 2026-12-24 07:21 runtime-engineer → PM: the status line of docs/unspecified-behaviour.md (shared) and the inventory counts (490 → 493 rows, URR 39 → 42) are left to you, as they are not my rows.
- 2026-12-24 07:21 pm: part A ready for box (uncommitted). T0360 scope = part A. B/C/D split to T0375/T0376/T0377; D waits for the user (blast radius: refuses every MF program with files, CALL or COMP-5).
- 2026-12-24 09:27 pm: box i-02654fcefdec8f109 up (user approved 09:24); re-dispatched to test and commit.
- 2026-12-24 09:45 pm: verified 11d8ddec1; review dispatched. Pre-existing bin-only warning FILE_TIME_LAG (index_cache.rs) noted for batch.
- 2026-12-24 09:47 pm: review approve w/ should-fix: java command gives no warning for accepted points; restore 4 rules to SELDOM_NEEDED; URR040=measured test. Sent back. Nit: every program gets all accepted notices (dedup per file ok).
- 2026-12-24 09:52 pm: fixes be472ec1f verified -> ready-to-merge.
- 2026-12-24 10:56 pm: merged in batch 237 (main fb30b8096, pushed).
