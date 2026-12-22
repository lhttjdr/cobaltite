---
id: T0248
title: "Pro*COBOL INCLUDE= option: search list for EXEC SQL INCLUDE"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 31
progress: 100
state: merged
worktree: ../koopa-rs-t0248-procobol-include-option
branch: t0248-procobol-include-option
depends: []
claims: [Pro*COBOL option parsing and INCLUDE resolution (cobaltite-rules procob options, EXEC SQL INCLUDE lookup), docs/input.md, docs/compatibility.md]
evidence: [Pro*COBOL Programmer's Guide 19c GUID-FEDE115B (14.x INCLUDE), 2.3.3.2]
commits: [b086874f0]
updated: 2026-12-23 03:48
started: 2026-12-23 03:05
---

## Brief

The precompiler option INCLUDE= (also given empty, as `include=`) is refused today, so any program whose options carry it fails. Per GUID-FEDE115B and 2.3.3.2 of the 19c guide it gives the directory search list for EXEC SQL INCLUDE files only (not COBOL COPY). Accept it on the command line, in the options/config file and in per-program `[[override]]`; use it for EXEC SQL INCLUDE lookup in the order the guide states; an empty value adds nothing. Tests name the page IDs (option accepted, empty value, search order, not used for COPY). Docs input.md en/zh/ja, compatibility rows. Write with the box down; pre-review; test in the next box round.

## Time

- 2026-12-23 03:05 → 2026-12-23 03:17 procobol-engineer (13 min)
- 2026-12-23 03:23 → 2026-12-23 03:27 procobol-engineer (4 min)
- 2026-12-23 03:30 → 2026-12-23 03:40 procobol-engineer (9 min)
- 2026-12-23 03:43 → 2026-12-23 03:48 procobol-engineer (5 min)
- 2026-12-23 03:18 → 2026-12-23 03:22 reviewer (pre-review, 4 min)

## Log

- 2026-12-23 pm: created from T0245 Result (P1); dispatched.
- 2026-12-23 03:09 procobol-engineer: evidence read: 19c 14.7.24 GUID-FEDE115B, 2.3.3.2 GUID-29FE45D4 (same GUIDs in 26, 14.8.24); Table 14-2 marks INCLUDE inline (*); Windows Getting Started 10.2 2-2 shows include= in pcbcfg.cfg; Pro*C 9.2 has INCLUDE=(a,b), Pro*COBOL only INCLUDE=path. No page orders INCLUDE across config and command line. Plan: per-level folders, current dir -> INCLUDE -> -I -> standard; ambiguity across levels refused; inline refused. progress 15 (evidence done of 5 steps: evidence, rules, lookup, tests, docs)
- 2026-12-23 03:17 procobol-engineer: code written, uncommitted (box down): rules include_folders + INCLUDE accepted in OracleOptions::of (list "(a,b)" refused), other_option no longer refuses it; CobolProject::sql_include_folders by level, ParserConfig/ParseOptions.sql_include_folders, CLI + session wiring; SqlInclude searches current -> INCLUDE (in order, relative to working folder) -> copybook paths -> built-in; member found differently by two levels refused; inline INCLUDE refused unless empty (build.rs). Tests: rules include_option_guid_fede115b_29fe45d4, CLI input.rs pro_cobol_include_option_guid_fede115b_29fe45d4 (order, abbreviation, empty, current first, COPY not, project, override, level conflict), sql/cases.rs inline. Docs input.md + compatibility.md en/zh/ja. progress 75 (all 5 steps written; untested, uncommitted).
- 2026-12-23 03:22 reviewer: pre-review of the uncommitted diff: changes requested (index cache listing misses INCLUDE folders; level rule assumes accumulation) and one PM decision (-I search); see Result > Review.

- 2026-12-23 03:27 procobol-engineer: review applied, uncommitted: (1) index_cache.rs listing keeps .cob names in INCLUDE= folders (resolved against directives_folder), test project.rs index_key_has_include_folders; (2) searched 8.0.5-26 guides (incl. 10.1, 19, 20), 19c 14.3.1/14.4.3, Getting Started Windows 8.1.6-10.2: silent on add vs replace; SqlInclude now takes a member only if added low-first, added high-first and replaced-by-highest all give the same file, Err counts as disagreement; input.rs test updated (INCLUDE=empty now refused, same folder at both levels taken); (3) -I documented as Cobaltite rule (input.md, compatibility.md, test comment); (5) search record moved to evidence.md#procobol-include-levels en/zh/ja, link in input.md. progress 80 (written, untested).

- 2026-12-23 03:40 procobol-engineer: box i-0b0d118c53dc717dc never finished setup (/var/lib/tools absent 03:30-03:37), then ssh reset and box.sh status = terminated (Spot reclaim or downed). No build run; nothing committed. Removed my ec2.md line. Blocked on a new box (needs approval).

- 2026-12-23 03:48 procobol-engineer: EC2 (i-09240bbef0001a41b): check --workspace --tests clean (0 warnings); 11 targeted runs green after fixing one expectation (PIC X(4) pads LIB to "LIB "): rules include_option 1/1, manual_pages 2/2, cli input pro_cobol_include_option 1/1, precompiler_options 2/2, pro_cobol_line_rules_in_include_members 1/1, project index_key_has_include_folders 1/1, index_kept_between_runs 1/1, copybooks 5/5, interp sql inline_options 1/1, java sql inline_options 1/1, parser issues exec_sql_include 2/2. target/tmp deleted. Committed b086874f0. progress 100.

## Result

Committed b086874f0 on t0248-procobol-include-option; tested on EC2 (see last log line). Files: crates/cobaltite-rules/src/oracle.rs, crates/cobaltite-cobol/src/{project.rs,projects/standard.rs}, crates/cobaltite-parser/src/{parser.rs,preprocessing/sql_include.rs}, crates/cobaltite-backend/src/{parser.rs,session.rs}, apps/cobaltite-cli/src/main.rs, crates/cobaltite-semantics/src/build.rs; tests apps/cobaltite-cli/tests/input.rs, crates/cobaltite-interp/tests/sql/cases.rs; docs/{,zh/,ja/}{input,compatibility}.md.

Decisions for review: (1) -I copybook folders stay searched for EXEC SQL INCLUDE, after INCLUDE= and before the built-in files (Cobaltite extension, documented); (2) INCLUDE at two levels (config + command line) taken unless both orders give different files, then refused (no page orders levels); (3) INCLUDE=(a,b) refused (Pro*C syntax); (4) inline INCLUDE refused unless empty; (5) relative folders resolve against the working folder (project root / cwd). INCLUDE in both PREPROCESS(cobsql) and elsewhere stays refused by cobsql::named_twice.

Next box round (ec2.sh t0248-procobol-include-option, one name filter per cargo test): check --workspace --tests; -p cobaltite-rules --lib include_option; -p cobaltite-rules --test manual_pages; -p cobaltite-cli --test input pro_cobol_include_option; --test input precompiler_options; --test input pro_cobol_line_rules_in_include_members; --test project index_key_has_include_folders; --test project index_kept_between_runs; --test copybooks; -p cobaltite-interp --test sql inline_options; -p cobaltite-java --test sql inline_options; -p cobaltite-parser --test issues exec_sql_include. Then commit.


### Review (reviewer, 2026-12-23 03:22, uncommitted diff vs main ba82fbee3, not built)

Verdict: changes requested (1, 2); 3 needs a PM decision. Everything else checked out.

1. Confirmed, medium: incremental index goes stale for INCLUDE= folders. apps/cobaltite-cli/src/index_cache.rs:145 `keeps_programs` only counts `settings.copybook_paths`. INCLUDE= folders are recorded as looked-in folders (cobaltite-cobol util.rs:321), but `listing` drops `.cob` names there: `cob` is a source extension and not in DEFAULT_COPYBOOK_EXTENSIONS ["cpy","copy"], and `.cob` is Pro*COBOL's default member extension. Scenario: the project has INCLUDE=inc1 INCLUDE=inc2 and WHO.cob only in inc2, which gets indexed. Adding inc1/WHO.cob leaves the key unchanged, so export/find/indexer keep inc2's layout. The old workaround (-I) did not have this problem. Fix: treat the folders of include_folders(settings.precompiler_options), resolved against directives_folder, like copybook paths in `listing`, and add a test in the index cache tests.
2. Doubt, medium (level rule): sql_include.rs:231-249 refuses only when the two level orders give different files, which assumes the levels accumulate. No page says whether a command-line INCLUDE= adds to the configuration's or replaces it, and 14.3.1 says a command-line option overrides the configuration's. Getting Started for Windows 10.2 (build.htm, "INCLUDE option") says pcbcfg.cfg `include=...\precomp\public` supplies the .cob files "without INCLUDE= given explicitly on the command line", which fits either reading. Scenario: input.rs test line 75 (config INCLUDE=inc1, command line INCLUDE=empty → INC1). Under the replace reading Pro*COBOL finds no WHO, so taking INC1 is unbacked. Fix: when more than one level has folders, also refuse a member that only a lower level's folders find (compare with the search using only the highest level), or refuse INCLUDE at two levels outright. Update the docs and the test to match.
3. Decision (a), -I in the EXEC SQL INCLUDE search: not new. Main already searched the copybook paths (cobaltite-cobol is_sql_include_named.rs:122-141), main's refusal text said "give them as folders of copybooks (-I), which are searched in the same place", and compatibility.md already said so. No Pro*COBOL page backs it: it was the stand-in for INCLUDE=. Now that INCLUDE= is taken, a member found only through -I runs although Pro*COBOL could not open it. The docs say honestly that this is Cobaltite's own. PM options: keep it as documented, or for Pro*COBOL refuse a member that only user -I folders have, as OnlyWorking does for COPYSEARCH"RM". The built-in folders appended at main.rs:943 / session.rs:96 must stay allowed.
4. OK (c), relative folders: in a project they resolve against the root (directives_folder = root, cobaltite-project lib.rs:187); in the CLI against the process cwd, which matches "current directory". In API/LSP use without a project, directives_folder is empty and they resolve against the server's cwd (StandardCobolProject default), as the docs say ("otherwise the one Cobaltite runs in").
5. Minor, docs: the search record for the level order is inline in input.md (en/zh/ja). By rules/docs.md and evidence.md step 4 it belongs in docs/evidence.md, with a link from input.md.
6. Minor: sql_include.rs:237 ignores an `Err` from the reversed search (an ambiguous extension in the other order), so the member is taken without the check. Pro*COBOL uses Extensions::First, so this is unlikely; say so or treat Err as disagreement.

Checked and fine: every ParseOptions literal (only session.rs:125) and ParserConfig::default updated; the CLI paths (config_for, detect.rs) clone o.config; the CobolProject default method (only StandardCobolProject overrides it); no stolen #[test] (oracle.rs, input.rs); no Cargo change; no vendor comparison; the inline INCLUDE= decision is in shared semantics (build.rs), and cases.rs runs in Java too, so Rust and Java stay equal; named_twice still refuses INCLUDE in both cobsql and other levels; en/zh/ja input.md and compatibility.md agree; CJK spacing OK; no todo item to remove; the cited Pro*C 9.2 and Getting Started 10.2 are in reference/. Not verified: build, tests, and `manual_pages` (for "Getting Started 10.2, 2-2" and "Pro*C/C++ 9.2" citations).

## Notes for others
- 2026-12-23 03:48 pm: verified b086874f0 (trailer, clean tree, 22 files, no ledger files); ready-to-merge (pre-review passed with fixes).
- 2026-12-23 04:07 pm: merged in batch 209 (main c10451df3, 2711 passed, golden full, NIST same, oracle 30/30).
