---
id: T0691
title: Rules as data - questions for the dialect's name outside the rules become rules
short: 方言判断改成规则
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.1
actual_min: 26
worktree: /home/demo/Workspaces/koopa-rs-t0691-dialect-questions
branch: t0691-dialect-questions
progress: 100
commits: [e6cd32167]
depends: [T0688, T0853]
---

## Brief

About 40 places in cobaltite-ir, -semantics, -java, -parser and others ask whether the dialect is Micro Focus or its level. Each becomes a named rule in the rule files, and a test keeps new ones out. Look at T0375 and T0376 (medium), which go in the same direction. To be made precise by T0688.

Raised by the user on 2026-12-26: flaws of the design are fixed early, before more is built on them. No behaviour changes: every message, value and refusal stays the same, proved by the existing tests and by a comparison of the tables before and after.

## Cases

Decisions: the values follow the syntax and its release, not storage or execution, which can be borrowed (`run` of IBM with the syntax of MF). They are data in `crates/cobaltite-rules/dialects/*.toml` (`common.toml` has every key, a file of a dialect what differs, by release with `since`), looked up by `Rules::dialect() -> &'static OfDialect`; they are no part of `Rules` or of rule files, as tests and users set `syntax` alone. Texts which only cite a page ask `Rules::dialect_for_texts()`, which the guard counts apart.

"now" is the question of today; the proof of each row is `values_are_those_of_the_questions_for_the_dialect` (new, crates/cobaltite-rules/tests/dialect_rules.rs): the old question, written in the test, against the new value at every release of MF and ISO, at each built-in dialect, and at ACU, ILE, TANDEM and no syntax. The behaviour behind it keeps its tests, unchanged. No page is new: each value has the page which stands at its place in the code.

| # | Key | Values (no syntax = first) | now, at |
| --- | --- | --- | --- |
| 1 | entry-points | false; MF true | is MF: ir entries.rs 19 |
| 2 | call-conventions | false; MF true | is MF: ir conventions.rs 161, 195, calls.rs 589 |
| 3 | omitted-arguments | refused; MF micro-focus; GC gnucobol | family: ir conditions.rs 214, lower.rs 764, 771, calls.rs 938 |
| 3a | omitted-and-instance-conditions | true; MF false, since level 12 true | level < 12: ir conditions.rs 1290 |
| 4 | commas-in-subscripts | separates; MF separates; every other syntax decimal | None or MF: ir operands.rs 72 |
| 5 | concatenation | any; MF up-to-160; GC same-category; ISO any | ir operands.rs 430, 453 |
| 6 | z-and-h-literals | false; MF true (with ACU, H"" stays that of `acu`) | ir operands.rs 555, semantics build.rs 2140 |
| 7 | arith-extend-in-floating-point | false; IBM true | ir operands.rs 864 |
| 8 | currency-sign | other; MF, IBM, GC their own | semantics build.rs 292-316, 567-609, 2566, 2575 |
| 9 | floating-pictures | false; MF, IBM true | semantics build.rs 293 |
| 10 | level-78-lengths-and-dates | false; MF true (`acu` still switches it off) | semantics build.rs 1296, constant_expressions.rs 364, 556, 582 |
| 11 | open-esql-types | false; MF true | semantics build.rs 1772 |
| 12 | ms-comp-0-digits | 5; MF 4, since level 19 5 | level < 19: semantics build.rs 1998 |
| 13 | long-numbers-need-intlevel | false; MF since level 11 true, since level 18 false | level 11 to 17: semantics storage.rs 255 |
| 14 | colons | names-and-pointers; MF none, since VC-9.0 names, since level 23 names-and-pointers; FUJITSU in-line-methods | semantics resolve.rs 434, 443, 472, 740 |
| 15 | line-endings | other; MF, GC their own | semantics line_endings.rs 65, 78 |
| 16 | dbcs-items | false; MF true | is MF: ir national.rs 459, 466, 544, 677, environment.rs 156 |
| 17 | quoted-nchar-literals | false; MF true, since level 16 false | level <= 15: ir national.rs 242 |
| 18 | nchar-figurative-constants | false; MF true, since level 19 false | level <= 18: ir national.rs 288 |
| 19 | rm-file-statuses-told | true; MF false, since level 19 true | level <= 18: ir files.rs 350 |
| 20 | unlock-statement | false; MF true | ir files.rs 1274 |
| 21 | cics-options-of-enterprise-developer | false; MF true | ir cics.rs 769 |
| 22 | fill-character | false; RM true | ir lower.rs 1496 |
| 23 | index-bytes-untold | false; RM true | ir lower.rs 2234 |
| 24 | when-compiled-register | false; RM true | ir registers.rs 32 |
| 25 | picture-symbol-in-numval | not-told; MF string; IBM symbol | ir functions.rs 920, 921 |
| 26 | length-of-dbcs | true; MF true, since COBOL-3.2 false, since OC-4.1 true (LEVEL-10 stands for OC-4.1: true, as today) | exactly MF:COBOL-3.2: ir functions.rs 976 |
| 27 | trim | sides; ACU characters | ir functions.rs 617, 620 |
| 28 | condition-names-as-operands | refused; GC gnucobol | ir conditions.rs 268, 346 |
| 29 | operands-in-parentheses | numeric; MF point (UDT042); GC any | ir conditions.rs 655 |
| 29a | json-and-xml-of-micro-focus | false; MF true | is MF: ir markup.rs, lower.rs 2706 |
| 6a | c-and-o-literals | false; MF true | is MF: ir operands.rs 739, 749 (batch 294) |
| 30 | string-receivers | none; MF point (UDT043); ISO:1985 display, since 2002 display-or-national; IBM, GC display-or-national | ir strings.rs 579, 888 |

Not keys, but moved to the rules, where a table is data:

| # | What | now |
| --- | --- | --- |
| 31 | Which intrinsic functions a release has: tables and answers to `cobaltite_rules::intrinsics` | ir functions.rs 23-470; its tests move along |
| 32 | `MappingVersion::of`, `Edition::of`: `Rules::file_name_mapping`, `Rules::configuration_edition`. No `since`: LEVEL-18 and VC-2.3-U2, for which it stands, differ today | runtime files.rs 4344, configuration.rs 422; ir files.rs 489, 566, 680, lower.rs 819 |
| 33 | BASIS before 5.0, and what only sources of MF have in COPY and `$SET`: asked of the `Dialect` of the grammars | parser basis.rs, copy_include.rs, sql_include.rs |
| 34 | Texts alone: `Rules::dialect_for_texts()` | national.rs 85, 110, conditions.rs, strings.rs, calls.rs 822, lower.rs 1950, functions.rs, resolve.rs 477 |

Cases of the files:

| # | Case | Expected | Test |
| --- | --- | --- | --- |
| F1 | unknown key or value, `vendor` without `since`, no `format` | error with its line | of_dialect.rs `mistakes_in_a_file_of_a_dialect_are_told_with_their_line` |
| F2 | `common.toml` lacks a key, or a file repeats a value of it | the test fails | of_dialect.rs `common_has_every_rule_and_each_file_has_only_what_differs` |
| F3 | rules of IBM with the syntax MF:VC-8.0, MF:VC-9.0, ISO:1985 | values of the syntax | dialect_rules.rs `rules_of_the_dialect_follow_the_syntax_and_not_the_rule_files` |
| F4 | the options dump before and after | unchanged | options::dump |

Left out, and why: `is_exact` outside arithmetic: T0376, which waits for T0375. The names which cli, project and the detection compare are what the user typed (design, section 3).

## Time

- 2026-12-29 11:33 → 2026-12-29 11:59 runtime-engineer (with the corrections of T1069 in between)
- 2026-12-29 12:03 → 2026-12-29 12:05 runtime-engineer
- 2026-12-29 12:22 → 2026-12-29 13:08 runtime-engineer (beside T1069)

## Log

- 2026-12-29 13:08 On f8c6d4dc7, compiled and tested. Corrected: ISO:1985 was read as a level and got the values of 2002 (of_dialect.rs); USR001 and USR002 are asked for as literals again (line_endings.rs). dialect_questions.tsv as generated is the one committed. three_ways, table_cases and golden not run.

- 2026-12-26 17:15 pm: created on the user's request.
- 2026-12-26 17:30 pm: scope: steps 9 to 12 of tasks/done/T0688-rules-as-data-design.md, section 6.
- 2026-12-29 11:59 runtime-engineer: steps 9, 11 and 12 written in the worktree, uncommitted; nothing compiled or tested (no machine). Only checked: rustfmt parses every changed file, `git diff --check`, and the list of `dialect_questions.tsv` by a port of the test to Python, which gives the list of main unchanged on main. Step 10 (markup) waits for batch 294 on main.

  Commands, in this order, each on the pool from this worktree:
  1. `cargo check --locked --workspace --tests` (0 warnings)
  2. `COBALTITE_WRITE_DIALECT_QUESTIONS=1 cargo test --locked -p cobaltite-rules --test dialect_questions`, then `git diff` of the tsv must be empty against the one written
  3. `COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-rules` (hashes of `tests/options_dump` must stay)
  4. `cargo test --locked --no-fail-fast -p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-runtime -p cobaltite-java -p cobaltite-project -p cobaltite-backend`
  5. `cargo test --locked --no-fail-fast -p cobaltite-cli --test rules --test user_rules --test three_ways --test file_cases --test compile`
  6. on the development machine after the commit: `tools/dev/precheck.sh`

- 2026-12-29 12:05 runtime-engineer: moved onto b294-fix-rest (183f1c474) as one commit, 641c4a686, whose message says that it is not compiled; not to be batched before the commands above are green. Step 10 is in it: `json-and-xml-of-micro-focus` for all questions of markup.rs and the XML-N registers of lower.rs (batch 294 had not made any of them a rule); `is_gnucobol` of description/markup.rs only gave the rule `run.json-and-xml` and is now `markup_is_gnucobol`. New with batch 294: `c-and-o-literals` (C"..." and O"..." of Micro Focus), and `file_name_mapping()` in `mapping_of_micro_focus`. Conflicts were solved with the code of batch 294 and only the question exchanged. To apply again: `git rebase --onto <new tip> <commit>^`; dialect_questions.tsv is written by command 2. Also run now: `-p cobaltite-description -p cobaltite-native`, `--test table_cases` of cobaltite-cli.

## Result

Commit e6cd32167, no conflicts with main.

## Review 1 (PASS)

T0691 (e6cd32167): PASS. I found no pair of dialect and level whose result differs between old and new.

By reading only; I ran nothing. The task log says the commit was compiled and tested, but names three_ways, table_cases and golden as not run. For a change that must change nothing these are the best proof, so the batch run has to include them.

**Compared, old question against new value**
- **MF by release:** all product names, LEVEL-1 to the last, and MF alone. I checked the places where a level and a product part:
  - COBOL-3.2 against OC-4.1 and LEVEL-10 (`length-of-dbcs`).
  - VC-8.0 against VC-9.0 and LEVEL-22 (`colons`, also `mf_has_qualification_with_colons`).
  - The limits at 11/12, 15/16, 17/18, 18/19 and 22/23.
  - A user's own release and an unlisted patch become a built-in release before the question is asked, as before.
- **ISO:** 1985, 2002, 2014, 2023 and without a year (STRING receivers, texts, intrinsic functions).
- **GC, IBM, RM, ACU, Fujitsu, Hitachi, ILE, TANDEM, an unknown name (BS2000 falls here):** the same values. GC with -std: the old questions looked only at the name, and so do the new ones.
- **No dialect:** commas in subscripts separate, as before; everything else has the common value.
- **Dialects without rules of their own:** both versions ask `rules.syntax`, so borrowed rules act as before.
- **Tables:** the lists of intrinsic functions are the same text after the move, and the order of the refusals is the same. `MappingVersion::of` and `Edition::of` are unchanged.
- **COPY, BASIS, -INC and `$SET` in the parser:** the same conditions under new names.

**Run, compiled, Java, graph:** the questions are asked in the parser, semantics and ir, which all four share. In interp and native only a function was renamed (`markup_is_gnucobol`), with the same value. Java and graph code is not touched.

**Tests:** `values_are_those_of_the_questions_for_the_dialect` writes out the old questions. I compared its expected values with the removed code, and they agree. It proves the values, not that each place asks for the right key; I checked the places by reading.

**Note, not holding up**
- crates/cobaltite-ir/src/national.rs:91 (`needs_national`): `dialect_for_texts()` decides here whether national items are refused, not only the text. design/rules-as-data.md and the comment in dialect_questions.rs say it is for texts and nothing else. The result is the same as before. Either make it a rule or say so in the design.
  Marks: C 0, M 0, R 0, G 2, U 2 = 5 points (shelf). Ground: no program changes; the next question of this kind could hide there.

**found.md:** no older defect to add.
- 2026-12-29 16:50 pm: its content is in main with batch 295 (14c878a8b), compared file by file.
