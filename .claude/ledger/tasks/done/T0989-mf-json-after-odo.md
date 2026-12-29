---
id: T0989
title: Micro Focus - JSON with items after OCCURS DEPENDING ON
short: MF：JSON 中变长表之后的项目
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0962-on-t0974
branch: t0962-t0989-t0988
depends: [T0974]
claims: [crates/cobaltite-ir/src/markup.rs, runtime json]
progress: 100
batch: 294
---

## Brief

JSON GENERATE and PARSE of a group with items after an item with OCCURS DEPENDING ON. Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Cases

`design/json-after-odo.md` and `design/cases/json-after-odo.tsv` (JOD-001 to 065) in the worktree, not committed.

## Log

- 2026-12-29 07:10 Case table and design page written; waits for the review of the table.
- 2026-12-29 07:10 Tried by hand with target/debug/cobaltite of 00:53, before batch 292.
- 2026-12-29 07:10 Mirrored to reference/: five pages of the tutorials and the picture of the output (enterprise-developer-12.0-en); README, SHA256SUMS and editions.tsv changed in the worktree.
- 2026-12-29 07:10 JOD-003 needs T0964 (UXJ002, table without occurrences).
- 2026-12-29 07:11 PM: table in review; XML GENERATE (JOD-030) belongs to this task.
- 2026-12-29 Table corrected by Review 1, page, code, tests, registry (UXJ002 only for XML, new UXJ029), docs and guide `docs/using/json-tables.md` written. NOTHING compiled or tested. Saved: ~/.cobaltite/patches/T0989.patch (base 2c4b76e1e, new files included).
- To run on a machine, after T0974 is merged in: `cargo check --locked --workspace --tests`; `-p cobaltite-java --test unspecified` with COBALTITE_WRITE_UNSPECIFIED=1 (Unspecified.java was changed by hand), then without; `-p cobaltite-java --test markup`; `-p cobaltite-interp --test markup --test unspecified_markup`; cli `--test compile`, `--test check_for`, `--test graph` (names with json_after); `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`; precheck.
- 2026-12-29 07:59 Corrections 1 to 7 of the last review written; ~/.cobaltite/patches/T0989.patch renewed (base 2c4b76e1e, applied to it with the same tree). Not compiled.
- 2026-12-29 08:25 CHARSET"EBCDIC": it was refused already, for every statement of XML and JSON at every level (`ebcdic::refused`, "XML and JSON with CHARSET"EBCDIC""); tried with the old binary, nothing runs before it. The doubt was wrong. Added: test `json_parse_with_charset_ebcdic_uxj029` (crates/cobaltite-interp/tests/unspecified_markup.rs), row JOD-072, a line in the design page. Three line numbers of the inventory corrected. T0989.patch and T0988.patch renewed (T0989 on 2c4b76e1e, T0988 on top; both applied with the same trees). `precheck.py text` finds nothing. Not compiled.
- 2026-12-29 10:23 Compiled and corrected: GENERATE looks at the number also of a table with SUPPRESS; the guide example of UXJ031 has an item after the table. Commit ca212ff33. Tests on the tip 6bf9cb7db: check without warnings; interp markup, rules, java markup and unspecified, cli compile and check_for: 555 passed. The tip only was run, not each commit. No grammar change, so no golden.
- 2026-12-29 10:26 Also passed: cli format and graph, semantics uses, runtime, ir (372); precheck text ok. The markup, rules, java and compile runs were on a tree which differs from 6bf9cb7db only in the data of one test of format.rs.
- 2026-12-29 12:48 PM: closed, in main with ca212ff33. Left: the graph and the count item: T1031, T1029.

## Time

- 2026-12-29 06:56 → 2026-12-29 07:10 runtime-engineer
- 2026-12-29 07:17 → 2026-12-29 07:40 runtime-engineer (with T0988)
- 2026-12-29 07:50 → 2026-12-29 07:59 runtime-engineer (with T0988)
- 2026-12-29 08:05 → 2026-12-29 08:26 runtime-engineer (with T0991)
- 2026-12-29 09:29 → 2026-12-29 10:23 runtime-engineer (in the time of T0962)

## Result

Commit ca212ff33, tested with the tip 6bf9cb7db. Of the Affected below, UXJ031 stops only groups with items after the table, which were refused before without ODOSLIDE.

Affected: Micro Focus programs with JSON GENERATE, JSON PARSE or XML GENERATE of a table `OCCURS n TO m DEPENDING ON`, n of 2 or more, whose count is below n (table at the end of the group, or items behind it with ODOSLIDE). They ran with the number of the count and now end at the statement with the count and the range. Remedy: `OCCURS 1 TO m`. Page: docs/using/json-tables.md (en, zh, ja), its example is tested in both forms. Also: a receiver, COUNT item or text which lies by a REDEFINES in the unused room of the table (any lower number) ran and now stops with UXJ031, which no level accepts; remedy: an item outside the group; second example of the same page, tested. No program stops newly for zero occurrences (`[]`, refused before) or for characters outside ASCII in JSON PARSE (refused before).

CHARSET"EBCDIC": all statements of XML and JSON are refused there as not yet, at each level of UXJ029; now with a test (JOD-072).

## Notes for others

## Review 1 (RETURN)

Table reviewed before the code, together with T0988. The text is part B of "Review 1" in tasks/T0988-*.md: 12 findings and the missing rows.

### Decisions (PM, 2026-12-29)

- JOD-003: the empty array `[]` of JSON is settled here (c5hUvFM3~REdTprn24lLIg general rule 8, cpb1742952288102); XML with 0 occurrences stays with T0964.
- JOD-020: the text of Appendix B of the tutorial is the input. The euro in JSON PARSE belongs to this task: row and code; the picture with the euro stays in T0988.
- JOD-008: 0 with `1 TO 5` runs (example of the tutorial); a count below integer-1 otherwise is refused with general rule 4b.

## Review 2 (RETURN)

Review of T0989 and of the WITH DETAIL part of T0988. This is by reading only: nothing of the patches was compiled or run. Both still need a build with 0 warnings and test counts. The one binary I used is the existing `target/debug/cobaltite` of 29 Dec, for the old behaviour. Paths are relative to /home/demo/Workspaces/koopa-rs-t0989-json-after-odo (T0989) and /home/demo/Workspaces/koopa-rs-t0988-mf-statements (T0988).

T0989: RETURN (small; I found no wrong result in the code)
Must fix
1. The guide shows a program that never ran. `docs/using/json-tables.md` (en, zh, ja) and JOD-064 use `occurs 2 to 5`, count 1, with `k` behind the table. The old binary refuses that ("not supported: G, as there is something after an OCCURS DEPENDING ON"), so "which ran before" in JOD-064 is false.
   - Use a table at the end of the group as the example. The old binary gives `{"g":{"t":["v"]}}` for it.
   - Also name programs with ODOSLIDE and an item behind the table: they gave `{"g":{"t":["v"],"k":"v"}}` and now stop.
   - Every range test has K behind the table, so neither affected form has a test. Add both.
2. The lower limit is not tested in compiled programs. `apps/cobaltite-cli/tests/compile/json-after-odo-mf.cbl` has only `1 TO`, so `MarkupTable.min` is always 0 there. A wrong or lost `min` in native/llvm would pass. Add `2 TO 4` with count 1.
3. Two refusals have no test at their place:
   - `crates/cobaltite-description/src/markup.rs:981`, "the character … has no code of its own in …" (UXJ029=unguaranteed, euro, source in Shift_JIS or latin-1). It has no row either.
   - Java's "Java has only UTF-8 here yet" (JOD-063, `no-test`).
4. JOD-014 (receiver in the unused room of the table) is refused because two rules of HRLHLHPDF40F disagree. It has no registered point and no test. It needs a code with tests at the default and at another level, or a decision by the PM.
5. The page that speaks against `[]` was dropped. Appendix B of JSON GENERATE (GUID-6466D4E3, VC 11.0 ja) says items of a table with zero occurrences are not eligible, and a group with only such tables becomes null. `[]` still holds (general rule 8 and the tutorial's output). But `design/json-after-odo.md:34` and `docs/dialects/compatibility/execution.md:657` must cite Appendix B and say why it does not decide.
6. UXJ029 has no search record in `docs/evidence/`. A new point needs one: manuals, other versions, web.
7. The task file has no "Affected" (its Result is one line). The handoff rule requires it.

Minor
- JSON PARSE checks the count only when the text has the table. A text without it, or a suppressed table, passes with a count out of range. No row says so.
- A count above integer-2 for a table at the end of the group still gives the old message (group name, "from 0"). The design page tells it; the guide does not.
- At `unguaranteed`, the UXJ029 warning comes for every MF JSON PARSE, also with ASCII text only.
- A cut in the middle of a multi-byte character has no row of its own.
- JOD-038, 039 and 065 are `no-test`, though a program reaches each.
- Doubt, not checked: `encoding_of_json` (`crates/cobaltite-ir/src/markup.rs`) does not look at CHARSET"EBCDIC".

In order
- Part B of my table review: findings 1, 3 to 7 and 9 to 12 are answered. The three PM decisions are followed.
- By reading, `min` and the range agree in run, compiled and Java. IBM and GnuCOBOL keep 0.
- UXJ029 is tested at refuse, measured and unguaranteed. UXJ002 is narrowed to XML, with a test.
- The guide says the same in the three languages.

For the PM: JOD-035 (graph does not read the count item) is an open defect and needs a task. JOD-066 is T1029. T0974 must be merged first.

T0988, WITH DETAIL: RETURN (two short points)
Must fix
1. `crates/cobaltite-interp/tests/markup.rs:10`: `thread_local!` was inserted between the doc comment of `ran` and the function. The comment now sits on a macro call, which should give an `unused_doc_comments` warning (0 are allowed). Move the block above line 10.
2. The registry (`crates/cobaltite-rules/unspecified/markup.toml:212`), the refusal text and MFS-074 point to `docs/evidence/micro-focus.md#mf-json-detail`. That anchor is neither in this tree nor on main; it is in 66ad22976. Merge that first, or the link is dead.

Minor
- MFS-072, the third run of the tutorial, is `no-test`. It is an example of its page, and the only row with NAME, SUPPRESS and names left over on both sides together. Please test it (JSON-CODE 0, JSON-STATUS 10).
- The compiled case runs only at `unguaranteed`. The default stop (MFS-074) is only "read" for compiled programs. Add a case.
- The messages do not follow the text: "no JSON name matched …" comes at the end of its object. State the order in `design/mf-statements.md`.
- MFS-141 (format) is `no-test`; one line in a format test is enough.

In order
- The PM decision is followed. Without a message due, the statement runs. With one, the default stops before JSON-CODE and JSON-STATUS are set, and `unguaranteed` writes to the error output with a warning. IBM stays refused.
- UXJ030 is tested at the default and at `unguaranteed`, for each of the 13 codes. The Java test also compares the messages with those of the interpreter.
- I looked for a double message for code 106 and for wrong offsets after leading blanks. By reading, neither happens, in Rust or in Java.
- I worked out the compiled case by hand (lines 16 and 19, offsets 11 and 27, status 266); it is right.
- The docs agree in en, zh and ja.

### Decision (PM, 2026-12-29)

JOD-014 becomes a registered point, refused by default, tested there and at `unguaranteed`. After these corrections no further review by reading; the next look is at the committed branch with counts.
