---
id: T1032
title: Micro Focus: C::N, a STATIC item named by its class, is not defined for check and has no uses
short: MF：C::N 静态项 check 误报
state: blocked
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1032-static-item
branch: t1032-static-item
depends: [T1026]
claims: [crates/cobaltite-semantics, crates/cobaltite-graph]
progress: 80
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

## Time

- 2026-12-29 07:54 → 2026-12-29 08:15 runtime-engineer (with the answers to Review 1 of T1026)

## Result

Waits for a machine. Never compiled. Patches on ccad0fab3, in this order, in ~/.cobaltite/patches/batch294: `t1019/t1010-staged.patch`, `t1019/t0981.patch`, `t1019/t1019.patch`, `t1019/t1026.patch`, `t1032/t1032.patch`, `t1032/review-fixes.patch`. In the worktree the last one is unstaged, the others are staged.

- resolve.rs: `member_of_own`, `static_of_class`, `class_around`; again.rs: `member` in `unknown`.
- Review 1: point 1 uses.rs `is_method_argument`, shared.rs `twice` by parentheses; 2 embedded.rs, build.rs; 3 and 4 with_data.rs and the guide; 5 FORMAT 23, table of its own; 6 shared.rs `are_apart`, docs "can be".

To run: the commands of T1026, and
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile` (with clang), `-p cobaltite-interp --test objects`, `-p cobaltite-java --test objects`
- each new test once against the old code; then commits one by one, `tools/dev/precheck.sh`.

Affected (Micro Focus): programs with `C::N` or `N OF C`, which `run`, `compile` and `java` refused, run (docs/using/methods.md, tested example). `check`: no false "not defined" for them, no false DAT003 for A of `OB::M(A)`, new "gets no COMMAREA" for a name as EIBCALEN2 (docs/using/unused-values.md, with-data.md; en, zh, ja). Bases of graph format 22 are refused: write a new one.

## Notes for others

- T1033 (DFL-550): in `setTarget` of `setOther` (Cobol.kg, about line 7750) `SET TYPE C::N TO 5` takes TYPE as a data name. Suggestion: before `qualifiedDataName`, `%only(MF) (%at ('TYPE' qualifiedWord [typeArguments] ':' ++ ':')) identifier`. DFL-550 then turns to `ok`.
- run: `TYPE C::N` and `C::T(2)` are valid (GUID-CF8F85BD) and refused, needs a task in cobaltite-ir.
- Graph: STATIC items of another class of the same file are told as `member`, not resolved (DFL-549).
- Doubt of Review 1 not looked into: `address` for `ADDRESS EIB(ADDRESS OF DFHEIBLK)`.
- T1019: rows DFL-520 to 525 are missing in the case table of its task file.
