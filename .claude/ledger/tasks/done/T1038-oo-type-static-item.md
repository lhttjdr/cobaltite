---
id: T1038
title: Micro Focus classes: run refuses TYPE C::N and C::T(2)
short: MF 类：带 TYPE 或下标的静态项
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-join-graph-294
branch: join-graph-294
depends: [T1032]
claims: [crates/cobaltite-ir, crates/cobaltite-java]
progress: 100
actual_min: 13
batch: 294
---

## Brief

GUID-CF8F85BD allows TYPE C::N and a subscripted C::T(2); run refuses both. Also DFL-549: STATIC items of another class in the same file are told as member and not resolved. Rows and tests for run, compile and Java; the grammar part of x(1)::y(2) is T1033.

## Cases

Written before the code. Class C with a STATIC item N (level 88 C1), a table T, a group G, a level 78 M; statements in a method of C.

| Case | Input | Expected (run = compiled = Java unless said) |
| --- | --- | --- |
| T1 | MOVE TYPE C::N TO K; ADD 1 TO TYPE C::N; DISPLAY, IF, COMPUTE with it as sender | the item of the class, not the N of the method (GUID-CF8F85BD, HRLHLHCPRO01U992) |
| T2 | C::T(2), C::T(I), C::T(I + 1), TYPE C::T(2), as sender and receiver | the element |
| T3 | C::G::X(2), C::A(2:3), C::"N", TYPE C::M (level 78) | the element, the part, the item, the value |
| T4 | IF TYPE C::C1, IF C::C1 | the condition of N |
| T5 | SELF::N, SELF::T(2) with N in the object, SELF::"N", SELF::C1 | the item of the object, not the N of the method (GUID-C5989ABA) |
| T6 | SELF::Prop, a property or method | refused as now: `not supported: SELF::...` |
| T7 | C::T[0], subscript from 0 (GUID-FB81E549) | refused as now |
| T8 | COMPUTE TYPE C::N = 1, SET TYPE C::N TO 5 | do not parse as one operand: T1033 |
| T9 | TYPE D::N, D::N, D another class of the source, N STATIC and PUBLIC | run, compiled, Java: refused, "belongs to another program", before anything runs; no way there yet to the storage of another class |
| G1 | DFL-549: D::N, N OF D, TYPE D::G::X, N PUBLIC or INTERNAL (GUID-1DFADC8F: visible) | USES of N of D; no `member` |
| G2 | N without a word, or PRIVATE ("PRIVATE fields by default") | `member` |
| G3 | N PROTECTED: from a class which inherits from D, and from one which does not | USES; `member` |
| G4 | N without STATIC; a method of D named N | `member`; nothing |
| G5 | CLASS-CONTROL gives D another file than the class D of the source has (HRLHLHCLANU911: one definition for a class name) | `member` |
| G6 | from a program, not a class | as G1 |
| G7 | CICS ADDRESS EIB(ADDRESS OF DFHEIBLK) without such an item in the program; with a record of the program | nothing; `address` |

## Log

- Old binary, `run`: all of T1 to T5 are refused ("not supported: TYPE BANK::N", "not supported: SELF::N"), IF BANK::C1 "is not a condition".
- By reading: in the tree of T1032 `C::T(2)` and `C::A(2:3)` are already lowered, as the resolver now has the name and the IR takes it for a qualification with `::`. So the test of T1032 which expects the refusal of `BANK::T(2)` would fail, and its guide says the same wrong thing. Corrected in the patch of this task.
- 2026-12-29: joined on batch293 as 06-t1038.patch of ~/.cobaltite/patches/batch294/join-graph (graph format 23, one table), which supersedes the older patches; the test commands are in tests.txt there. Review: `C::T(2)` (GUID-CF8F85BD, items with OCCURS) and `SELF::"N"` (GUID-C5989ABA) have a page and run; `C::"N"`, `C::S(2:3)`, `C::C1`, `SELF::C1` have none and stay refused; the graph is the same for them. A private D::N: the guide has the messages of run (en, zh, ja) and a test. DFL-575 for an inherited N; TYPE D::N and N OF D compiled. T3 and T4 of the cases above are changed by this. Nothing compiled or tested yet.
- 2026-12-29 12:48 PM: closed, in main with 1c0275231.

## Time

- 2026-12-29 08:16 → 2026-12-29 08:29 runtime-engineer (with the answers to the last review of T1032 and T1026)

- One more case found while writing: T10, `C::N` for an item of the CLASS-OBJECT or OBJECT paragraph. Its data is not one per class (`data_of_hierarchy` in cobaltite-interp), so it is refused. This is in review-2.patch of T1032.
- Graph rows for G1 to G7: DFL-549 (changed), 564 to 572. The rows were written after the draft of the resolver, their expectations from the table above. The old binary parses all of them without an error.
- Fixture oo-type-static-mf: expected output worked out by hand; the old binary parses it and refuses each new form.
- ADDRESS EIB: `ADDRESS EIB(ADDRESS OF DFHEIBLK)` names no item of the program, so nothing is told; only a record which the program declares itself gets `address`. By reading; DFL-571 and 572 pin it.

## Result

Waits for a machine. Never compiled, no test run; only the syntax check of rustfmt. Patch `~/.cobaltite/patches/batch294/t1038/t1038.patch`, after `t1032/review-2.patch`. All eight patches in order on ccad0fab3 give the worktree (diff empty).

- semantics: `member_names` (syntax.rs), `other_class`, `open_static_of`, `inherits` (resolve.rs); ir: operands.rs `name`. Claims named only ir and java; the resolver was needed for DFL-549.
- T1 to T5 run; T6, T7, T9, T10 refused in `run`, `compile` and Java; T8 is T1033.
- cobaltite-java has only tests: it takes the lowering of cobaltite-ir.

To run: `cargo test --locked --no-fail-fast -p cobaltite-semantics --test names --test uses`, `-p cobaltite-interp --test objects`, `-p cobaltite-java --test objects`, `-p cobaltite-cli --test graph_cases --test graph --test with_data`, `-p cobaltite-cli --test compile` (with clang), `-p cobaltite-rules --test manual_pages`; each new test once against the old code; precheck.sh.

Affected (Micro Focus): programs with `TYPE C::N`, `C::T(2)`, `SELF::N` or `SELF::"N"`, which were refused, run (docs/using/methods.md, en, zh, ja). Graph: `USES` of a STATIC item of another class of the file instead of `member`.

Joined (2026-12-29): commit 1c0275231 in `join-graph-294` (tip 563a19c93).

- alone: 25 binaries, 549 passed, 0 failed (semantics, graph, rules, interp objects, CLI graph_cases, graph, check_for; `cargo check` clean).
- Tip of the 11 commits: precheck passed with its tests; the listed CLI, compile, three_ways CLASS-ID, interp, ir and java tests green.

## Notes for others

- Found with the old binary, not of this task: `01 N PIC 9 VALUE 1 STATIC` in the OBJECT-STORAGE SECTION of OBJECT gives each object its own N (two objects, each "bump" shows 2). STATIC is ignored there without a word. HRLHLHCPRO01U992 makes data static with STATIC, but shows it only directly below CLASS-ID, not in OBJECT: search, then one item for the class or a refusal. Probably a silent wrong result, needs a task.
- Not yet: run, compile and Java for a STATIC item of another class (`D::N`), refused.
- T1033: `COMPUTE TYPE C::N = 1` takes TYPE as a data name, as `SET TYPE C::N TO 5` does.

## Review 1 (RETURN)

Review by reading of t1032/review-2.patch and t1038/t1038.patch. Nothing was compiled or tested; "tried" means the old binary.

**T1032/T1026: PASS by reading, with points 1 and 2 added before the commit.** My four points are answered. One correction: for `BANK::RATE` in an OBJECT method, `run` does not take the method. It refuses with "RATE here", which is safe and which the guide says.
1. Tests missing: `C::N` for a STATIC item in the OBJECT paragraph (only CLASS-OBJECT is tested, the guide claims both), and the new id of a VALUETYPE-ID program (nothing pins it).
2. `RATE OF BANK`, where a method RATE exists: the graph has no `USES` and tells nothing. `members_unknown` skips method names, and `is_invocation` takes OF only for properties. Tell `member`, and add the `unknown` row to DFL-558, which has none.

**T1038: RETURN for points 3 and 4.** I found no wrong logic.
3. **Not every form is on GUID-CF8F85BD.** It has only `type-specifier::member-name`, so `TYPE C::N` is covered. For the others, name the page that carries each form in the test, design and docs; search first, and refuse what no page supports:
   - `C::T(2)`: the page allows `( )` only for items defined with OCCURS, and not for elements of an array which a member access returns. Record why T counts as the first.
   - `C::S(2:3)`: the page has only `[offset:length]`, counted from 0. The parentheses need another page.
   - `C::"N"`: the literal is shown only as `self::"gpa"` (GUID-C5989ABA). `C::C1` and `SELF::C1` (level 88): not on either page.
4. **"One message" holds only for visible items.** D::N without PUBLIC (PRIVATE is the default) is not resolved. By reading, `run` says "not supported: N here" or "not supported: TYPE D::N", not "N, which belongs to another program" as methods.md says in all three languages. Correct the guide and test a private item.

Minor: no row for `SUB::N` with N inherited and PUBLIC or PROTECTED (DFL-560 has only a private one); the new compiled test does not cover `TYPE D::N` and `N OF D`.

In order: the class copy is one, also for a class which inherits (tried with plain N: 1, then 2). SELF takes the object's item. A visible D::N is refused through the shared lowering. The expected output of oo-type-static agrees with my hand calculation. The format 23 table tells `USES` instead of `member` and the VALUETYPE id, and a 22 base is refused; en, zh and ja agree. All DFL rows from 470 agree with expected.tsv (script).
Not checked: compilation, warnings, Java output, golden.
