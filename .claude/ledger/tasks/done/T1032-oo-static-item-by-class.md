---
id: T1032
title: Micro Focus: C::N, a STATIC item named by its class, is not defined for check and has no uses
short: MF：C::N 静态项 check 误报
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-join-graph-294
branch: join-graph-294
depends: [T1026]
claims: [crates/cobaltite-semantics, crates/cobaltite-graph]
progress: 100
actual_min: 21
batch: 294
---

## Brief

Found by T1026 (DFL-540): check calls C::N not defined and the graph has no USES; SET TYPE C::N gives false messages that names are not defined. Page first (static members, REPOSITORY, TYPE), rows, then code; run and Java too.

## Cases

design/cases/dataflow.tsv. T1032: DFL-540, 544 to 551 (550 is `defect`: parser, T1033). Review 1 of T1026: DFL-535 changed, 552 to 557.

| Case | Test |
| --- | --- |
| C::N, N OF C, C::G::X, C::M (level 78), TYPE C::N, INVOKE C; C::Q without STATIC, unknown name, other class, GnuCOBOL | semantics names.rs `static_items_by_the_name_of_the_class_...` |
| run, compiled, Java: C::N beside an item N of the method, ADD, N OF C, level 78 | compile/oo-static-item-mf.cbl (.shows); interp and java objects.rs |
| `TYPE C::N`, `C::T(2)` refused in run | interp objects.rs `micro_focus_static_item_by_its_class_guid_cf8f85bd` |
| OB::M(A): no keyword, REFERENCE, VALUE, CONTENT, expression | DFL-552; semantics uses.rs `arguments_in_parentheses_...` |
| subscript of an item after `::` | DFL-553 |
| alias in parentheses; item of the object | DFL-554, 555 |
| T(1) T(2), A(1:4) A(5:4) | DFL-556, 557 |
| DATA = :REF1; SAME AREA FOR RECORD1 | semantics uses.rs, two tests |
| guide of WITH DATA compiled and in Java | cli with_data.rs `example_of_the_user_guide_compiled_and_in_java_...` |

## Log

- Pages: HRLHLHCLANU911 (own class name needs no paragraph), GUID-CF8F85BD (`type-specifier::member-name`), HRLHLHCPRO01U992 (STATIC), GUID-AD6B1202 (level 78 implicitly static); arguments: HRLHLHCLANU045F009, GUID-6B8BB4BF.
- Old binary: C::N with C in CLASS-CONTROL: `run` "not supported: N here"; without: `check` "N OF C is not defined". `INVOKE O::M(A)`: false DAT003. DFL-552 to 555: arguments only `read`; DFL-553: the subscript I written, T without a use. Guide example: `run` 1, `java` "sav.cbl:10:13: N is not defined".
- The rows were written before the code for the review points; for T1032 with the first draft of it.
- New code: only the syntax check of rustfmt. Not compiled, no test run. The six patches applied in order to ccad0fab3 give the worktree (diff empty).

- Last review, 1: `has_statements` takes the class: its own members and those of its CLASS-OBJECT or FACTORY paragraph, from everywhere in it; DFL-558, 559, interp `..._which_is_not_the_one_of_the_class_...`. SELFCLASS is now the class, not the object.
- 2: `may_have` looks at all members of the class; names.rs `members_by_the_name_of_the_class_...`.
- 3: DFL-558 (method), 559 (property), 560 (BASE::N, SUB::N), 561 (group named like the class), names.rs (INHERITS).
- 4: `cobaltite_graph::FORMAT` in graph.rs (two places, also line 3295) and with_data.rs.
- 5: also a value type; its program had the name PROGRAM, as VALUETYPE-ID was not read (build.rs); DFL-562. 6: methods.md. 7: DFL-563, `checked_add`. 8: README of the graph.
- Found besides: `C::T(2)` runs by this task, not only by T1038; its test and guide said refused. `C::N` for data of the CLASS-OBJECT or OBJECT paragraph would have taken the copy of the class or object which got the message: refused (nested.rs `one_for_the_class`).
- The rows DFL-558 to 563 were written after the code.
- 2026-12-29: joined on batch293 as 05-t1032.patch of ~/.cobaltite/patches/batch294/join-graph (graph format 23, one table), which supersedes the older patches; the test commands are in tests.txt there. Review 3: a method name after OF is told as `member` (DFL-558); tests for `C::N` with N STATIC in OBJECT (refused, DFL-573) and for the id of a VALUETYPE-ID program (DFL-574); a reference modifier or a condition-name after C:: or SELF:: is refused. These rows were written after the code. Nothing compiled or tested yet.
- 2026-12-29 12:48 PM: closed, in main with 3b73a92e7.

## Time

- 2026-12-29 07:54 → 2026-12-29 08:15 runtime-engineer (with the answers to Review 1 of T1026)

## Result

Waits for a machine. Never compiled. Patches on ccad0fab3, in this order, in ~/.cobaltite/patches/batch294: `t1019/t1010-staged.patch`, `t1019/t0981.patch`, `t1019/t1019.patch`, `t1019/t1026.patch`, `t1032/t1032.patch`, `t1032/review-fixes.patch`, `t1032/review-2.patch`. In the worktree the last one is unstaged, the others are staged.

- resolve.rs: `member_of_own`, `static_of_class`, `class_around`; again.rs: `member` in `unknown`.
- Review 1: point 1 uses.rs `is_method_argument`, shared.rs `twice` by parentheses; 2 embedded.rs, build.rs; 3 and 4 with_data.rs and the guide; 5 FORMAT 23, table of its own; 6 shared.rs `are_apart`, docs "can be".

To run: the commands of T1026, and
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile` (with clang), `-p cobaltite-interp --test objects`, `-p cobaltite-java --test objects`
- each new test once against the old code; then commits one by one, `tools/dev/precheck.sh`.

Affected (Micro Focus): programs with `C::N` or `N OF C`, which `run`, `compile` and `java` refused, run (docs/using/methods.md, tested example). `check`: no false "not defined" for them, no false DAT003 for A of `OB::M(A)`, new "gets no COMMAREA" for a name as EIBCALEN2 (docs/using/unused-values.md, with-data.md; en, zh, ja). Bases of graph format 22 are refused: write a new one.

Joined (2026-12-29): commit 3b73a92e7 in `join-graph-294` (tip 563a19c93).

- alone: 25 binaries, 547 passed, 0 failed (semantics, graph, rules, interp objects, CLI graph_cases, graph, check_for; `cargo check` clean).
- Tip of the 11 commits: precheck passed with its tests; the listed CLI, compile, three_ways CLASS-ID, interp, ir and java tests green.

## Notes for others

- T1033 (DFL-550): in `setTarget` of `setOther` (Cobol.kg, about line 7750) `SET TYPE C::N TO 5` takes TYPE as a data name. Suggestion: before `qualifiedDataName`, `%only(MF) (%at ('TYPE' qualifiedWord [typeArguments] ':' ++ ':')) identifier`. DFL-550 then turns to `ok`.
- run: `TYPE C::N` and `C::T(2)` are valid (GUID-CF8F85BD) and refused, needs a task in cobaltite-ir.
- Graph: STATIC items of another class of the same file are told as `member`, not resolved (DFL-549).
- Doubt of Review 1 not looked into: `address` for `ADDRESS EIB(ADDRESS OF DFHEIBLK)`.
- T1019: rows DFL-520 to 525 are missing in the case table of its task file.

## Review 1 (RETURN)

Review by reading of /home/demo/.cobaltite/patches/batch294/t1032/t1032.patch and review-fixes.patch. Nothing was compiled or tested. "Tried" means the old binary.

**T1032: RETURN (points 1 to 3). Answers to T1026 Review 1: RETURN (point 4 only; all six points are answered, no wrong logic found).**

Must fix
1. **T1032, wrong result in `run`. `crates/cobaltite-semantics/src/resolve.rs`, `has_statements`:** it sees only methods whose parent is around the statement. An OBJECT method does not see those of CLASS-OBJECT. Example: `01 RATE PIC 9 VALUE 3 STATIC`, CLASS-OBJECT method "rate" giving 6, and `MOVE BANK::RATE TO K` in an OBJECT method. Old: refused, "not supported: RATE here" (tried). New, by reading: takes the item and gives 3, though design/dataflow.md puts the method first. For a class name, look at the methods of the class and its CLASS-OBJECT/FACTORY. Test it in `run` and in the graph.
2. **Same cause, false "not defined":** `class_body.rs` moves body methods, but not properties, into a CLASS-OBJECT paragraph. So `C::M` without `()` in a GETTER gives "M OF C is not defined" if C is neither in CLASS-CONTROL nor INHERITS (by reading).
3. **T1032, missing tests:** a STATIC item with a method, and with a property, of the same name (DFL-551 has only the property); a subclass, `BASE::N` and `SUB::N` with N inherited (`member`); a data item named like the class. The claim in methods.md (en, zh, ja) that `check` says nothing in a class with INHERITS has no test either (`may_have`).
4. **review-fixes, two tests will fail:** `apps/cobaltite-cli/tests/graph.rs:105` and `apps/cobaltite-cli/tests/with_data.rs:264` still expect `manifest["format"]` 22. Use 23, or `cobaltite_graph::FORMAT`.

Minor
5. `again.rs`, `members_unknown`: `around` takes only `classDefinition`, `class_around` also `valueTypeDefinition`. In a value type V, `V::N` with N not found is not told as `member`; `TYPE V::N` is.
6. methods.md, three languages: "nothing in the source" is not enough. Without C in CLASS-CONTROL, `check` is now silent, but `run` still stops with "BANK is not a class in the CLASS-CONTROL paragraph" (tried): say to add it. `C::"N"` is refused by `run` too (tried with a method name) and is not listed beside `TYPE C::N` and `C::T(2)`.
7. No row has `OB::M(T(1) T(2))`; by the parse tree it should work. `part()` in shared.rs adds unchecked: a huge literal length after an offset overflows (`checked_add`).
8. README of the graph, last paragraph of the version section: "a reader of format 21" should also name 22, for `member`, `alias` and `inherited-data`.

In order by reading: `OB::M(A)` is `update` except BY VALUE, BY CONTENT or an expression; subscripts stay read. `alias` is left out only for literal parts of one record with no common byte, and stays for T(I), T(1) E(1) and A(1:4) A(4:2). REF1, RECORD1, Java and EIBCALEN2 have tests. The refusal test covers a format 22 base; the format 23 table is in en, zh and ja. DFL rows from 470 on agree with expected.tsv (script), no id twice.
Not checked: compilation, warnings, golden, `ADDRESS EIB(...)`, other readers of the graph outside this repository.
For cases.md: a name looked up "around" a statement: also from the OBJECT method to CLASS-OBJECT, and from a property. A format number raised: search the tests for the old number.

## Review 3 (2026-12-29, pass by reading)

Text: review of T1038; points 1 and 2 are added before the commit.
