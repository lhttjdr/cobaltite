---
id: T1062
title: Data descriptions - valid forms refused
short: 数据描述：合法写法被拒
state: review
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1003-295
branch: t1003-295 (one commit each: T1003, T0917, T1062, on 13602f916)
depends: [T0917]
claims: [crates/cobaltite-semantics (data, level 78), crates/cobaltite-ir]
progress: 70
batch: 294
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). About 30 rows. First: level 78 LENGTH/START OF a qualified or subscripted name, USAGE of a group with nonnumeric items, an item after a variable table, VALUE without PICTURE, level 88 of COMP-1. Also the message 'the length of X is not known' for unsupported usages (about 14 rows): it must name the usage and say not yet.

## Log
- 2026-12-29 11:25: code written, NOT COMPILED, not committed: worktree koopa-rs-t1062-295 (staged), copy ~/.cobaltite/patches/batch295/t1062.patch, on t1003-t0917-on-13602f916.patch.
  - Written, no longer defect rows: DAT-028, 031 (FLOAT-SHORT, FLOAT-LONG), 051 (nonnumeric items in a COMP or COMP-3 group), 130 (RENAMES of a level 66, from level 11), 173 (88 of COMP-1), 188 (no PICTURE, from level 12), 195 (the item after the table), 203, 206, 207, 298, 299, 303 (level 78). New rows 362 to 366. The message names the usage or clause (261 to 263, 267, 278 to 281).
  - 361 and the whole group of 195 (now 362) are unsettled, not refused by mistake: HRLHLHPDF40F has two rules for the length.
  - Left: 156 to 160 (table VALUE FROM), 152, 153 (external floating-point), 196 and 310 (Java), 252, 260 and 353 (ANY LENGTH), 067 to 070, 077 and 268 (USAGE BIT compiled and Java), 284; and the rows of program-structure.tsv. 166 and 167 (SET TO FALSE) come with T0928 and T1004.
  - On a machine: hashes.tsv, the diagram overview (Cobol.kg changed), golden full, semantics, interp, cli data_cases.

- 2026-12-29 11:45: joined tree /home/demo/Workspaces/koopa-rs-t1003-295, branch t1003-295 on 13602f916: T1003 ce7ae7d83, T0917 145452925, T1062 99a19be37. Copies: ~/.cobaltite/patches/batch295/joined. NOT COMPILED since 11:18 (T1062: never); the grammar was loaded with --grammars by the binary of 00:53 and parses the new forms. The commits are made before the machine, as the PM asked.
  - More rows done: DAT-156 to 160, 252; STR-002, 003, 039, 046, 047, 129, 137, 138. The state ok and the ways "yes" in the tables are expected, not measured: correct them from the run.
  - DAT-088 is no point: 40N counts only unused positions between the boundaries which delimit the item itself, none here; the FILLER of CLANU936 is before it. State ok, docs/evidence/micro-focus.md#mf-sync-redefined.
  - DAT-361 is no point: GUID-C0AA0079 tells that nested DEPENDING ON needs ODOSLIDE. Refused. DAT-327 (the elements of such a table, executed without ODOSLIDE) does not fit that page: to be decided with T1063.
  - DAT-362: point UDT069, refused at every level, as no value is recorded; docs/evidence/micro-focus.md#mf-group-with-items-after-odo.
  - Left, still state defect: STR-059, 060, 095 and DAT-284 (use ebcdic_order and INITIALIZE TO VALUE of T1049, 8635004dc, which is not in this base); STR-165, 166 (ADDRESS OF PROGRAM: NULL if the program is missing needs a new form of Address::Program in the four back ends); STR-189 (CHAIN with CHAINING), 197, 198 (EXEC of a text-name), 044, 045 (functions, T0966); compiled or Java only: DAT-077, 196, 268, 310, STR-062, 088, 110 to 112, 134, 201; DAT-152, 153 (external floating-point), 260, 353 (ANY LENGTH), 067 to 070 (no page tells the size).
- Commands for the machine, in this order, in the joined tree:
  1. `cargo check --locked --workspace --tests` (0 warnings)
  2. generated files: `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`; `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options_do_what_they_did`; `COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview`; copy back crates/cobaltite-java/src/Unspecified.java, the options dump, docs/{,zh/,ja/}dialects/syntax-diagrams{.md,/} and amend
  3. `cargo test --locked --no-fail-fast -p cobaltite-cli --test data_cases --test arithmetic_cases --test strings_cases --test control_cases --test check_for --test json --test unspecified --test three_ways --test compile`
  4. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-grammars -p cobaltite-parser -p cobaltite-runtime -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-java -p cobaltite-llvm -p cobaltite-native -p cobaltite-description`
  5. `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden`
  6. `tools/dev/precheck.sh 13602f916`

## Time
- 2026-12-29 11:26 → 11:45 runtime-engineer (19 min), code only
- 2026-12-29 11:12 → 11:25 runtime-engineer (13 min), code only, T1003 and T0917 corrections among it

## Result

## Notes for others
