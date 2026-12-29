---
id: T1128
title: Micro Focus: a level-78 constant in the VALUE of a condition-name is refused
short: 条件名 VALUE 用 78 级常量被拒
state: merged
priority: high
size: S
estimate_h: 1
actual_min: 56
owner: runtime-engineer
worktree: ../koopa-rs-t1128
branch: t1128-level78-in-88
depends: []
claims: [Cobol.kg level 88, conditions.rs condition_values, operands.rs literal, types.rs values, texts.rs quoted]
progress: 100
batch: 295
---

## Brief

`78 tru value 1. ... 88 eof value tru.` stops with `not supported: value tru` (tried on main, --dialect MF); the vendor's example HRCLRHCALL7C uses it, and such constants are ordinary in Micro Focus programs. Find the page (VALUE of level 88, constant-name, level 78), then accept it for every form (single, list, THRU, numeric, alphanumeric, figurative, a constant of an expression, CONSTANT directive), in run, compiled, Java, check, graph (value known) and lint. Other dialects with constants (GnuCOBOL measured with cobc) as their pages say. Second point, same worktree: Java: MOVE ALL to an item of 100000 bytes gives a string constant which javac refuses (constant too long).

## Cases

Rows CTL-281 to CTL-295 of design/cases/control-flow.tsv (worktree): numeric, text, FALSE, $SET CONSTANT, other usages, item as value, undefined name, ALL constant, ALL number, 100000 bytes, GnuCOBOL, check, graph and lint.

## Log

- 2026-12-29 13:25 runtime-engineer: koopa-rs-t1003-295 does not have it (only floating literals in 88). THRU, FALSE and a constant first in a list did not even parse. Page: HRLHLHCLANU014F005, a constant-name wherever a literal appears; cobc 3.2 takes every form too.
- 2026-12-29 13:45 runtime-engineer: branch moved onto batch295 (d69ea400a), as SET TO FALSE is refused on main even with literals and corrected there; cases renumbered to CTL-281 to CTL-295.
- 2026-12-29 14:05 runtime-engineer: precheck of 6806e9b18 against d69ea400a ok.
- 2026-12-29 14:18 runtime-engineer: fa3a4b322 merges 61de52956; rows are now CTL-286 to CTL-300 (each number above plus 5); N1 (check.value.no-literal) and N3 done, N2 in found.md. cargo check without warnings; types 25, java lib 10, docs_contents 4, design_cases 3, control_cases whole table: green.

## Time

- 2026-12-29 13:19 → 14:11 runtime-engineer (52 min)
- 2026-12-29 14:14 → 14:18 runtime-engineer (4 min)

## Result

Commits on d69ea400a: ba54a64db (markup tests compile CobolByteFiles and CobolWholeFiles, a miss of the library tree: 69 of 89 were red on batch295), 6806e9b18 (T1128), 6389da75d (library cases MLB-025 and MLB-036 back to the vendor's form).

- Grammar: `valuesWithConstants`, only for level 88. Lowering: `value_of_condition` takes the literal of the constant's entry. ALL with a constant of a text works everywhere.
- Java: the number of values of a condition-name was counted by its literals only, which gave wrong conditions with constants; corrected. A text over 32000 characters is written with repeat or String.join.
- Tests: control_cases (whole table, three ways), semantics, grammars, parser, interp, java, arithmetic/strings/table cases, semantics and check_for of the CLI, graph, three_ways of the two new tests, golden full: green. Not run: NIST, the whole three_ways, the whole workspace.

## Notes for others

- GnuCOBOL: SET condition-name TO FALSE is refused in batch295 for GC, while cobc 3.2 takes `VALUE 1 WHEN SET TO FALSE IS 5` and moves the 5 (measured 2026-12-29).
- `88 C VALUE "A" THRU "Z" ALF` without IN, ALF an alphabet: the last name is now read as a constant, not as the alphabet-name. Both were refused at the lowering. No test has it.
- `is_boolean` in crates/cobaltite-ir/src/objects.rs compares the text of the values, so X'00' and X'01' THRU X'FF' given by constants are not known as a boolean.

## Review 1 (PASS)

T1128 (ba54a64db, 6806e9b18, 6389da75d): PASS. By reading; nothing built. Programs ran on the old main binary and on cobc 3.2, not on this branch.
1. `VALUE "A" THRU "Z" ALF`: a constant is right. The Micro Focus diagram of level 88 (HRLHLHPDF415, ED 2.1) has no alphabet-name at all, and HRLHLHCLANU014F005 puts a constant-name wherever a literal is. The ISO 2001 FCD has only `[IN alphabet-name-1]`, a form with IN still goes to `valueClause`, and cobc 3.2 refuses both spellings for an alphabet. Main refuses both at run too, so no program is lost.
2. Other dialects: nothing wrong runs. An undefined name is refused by name; a data item gets "is no literal nor constant" (CTL-286, 287, MF only). Only `check` gets weaker, see N1.
3. `is_boolean` (crates/cobaltite-ir/src/objects.rs:747): no wrong result in valid code that I can find. It serves IBM's Java types, and IBM has no level 78; native Micro Focus OO passes parameters as CALL does. Leave it.
4. Guide: no example needed. Only programs refused before now run; the compatibility page tells it in en, zh and ja.
Notes, none holds it up:
- N1: `88 C VALUE N THRU "Z"` or `"A" THRU N`, N a data item: main's `check` stops with "Incomplete parse"; by reading it now says nothing (`crates/cobaltite-semantics/src/types.rs`, the `else continue` in the constants loop), while `run` refuses. `VALUE N` alone is silent on main already. Report "no literal nor constant" there, for every dialect. C4 M0 R4 G0 U8.
- N2: "a constant-name can only be used after it has been described" (same page). Main runs `01 N PIC 9 VALUE K.` before `78 K VALUE 1.` without a word; the new level 88 path has no check of the order either. Older than this task. C2 M0 R4 G0 U6.
- N3: the `String.join` branch for long texts without a period (`crates/cobaltite-java/src/texts.rs:88`) has no test; CTL-290 reaches only the two `repeat` forms. A unit test of `quoted` is enough. C2 M0 R2 G0 U4.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
