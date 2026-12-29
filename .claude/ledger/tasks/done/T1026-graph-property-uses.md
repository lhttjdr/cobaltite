---
id: T1026
title: Graph: uses through SELF::N, a subscripted object, and the statements of GETTER and SETTER
short: 图：属性读写遗漏与多报
state: merged
priority: high
size: S
estimate_h: 3
actual_min: 14
owner: runtime-engineer
worktree: ../koopa-rs-join-graph-294
branch: join-graph-294
depends: [T1019]
claims: [crates/cobaltite-graph, crates/cobaltite-semantics (resolve.rs, uses.rs, flow.rs)]
progress: 100
batch: 294
---

## Brief

Found by T1019: SELF::N has no USES, neither read nor write (DFL-524); MOVE 3 TO T(1)::E(2) reports a write of T also (DFL-525); the statements of GETTER and SETTER are only told, not in the flow. Correct all three; rows first.

## Cases

Rows DFL-518, 524 to 538 and 540 to 543 of design/cases/dataflow.tsv. Written before the code: all but 543 (COMPUTE), which was added when the old binary gave `any` for the target of a COMPUTE. No row 539: its program does not parse (see Notes).

## Log

- Old binary (main of 00:53): `SELF::N` has no USES; `T(1)::E(2)` gives a use of T as of E, `any` after COMPUTE; `SET OB::P TO 5` writes OB; statements after GETTER have no USES unless it has a PROCEDURE DIVISION of its own.
- Old binary, `check`: for `E(I 2)` the remarks which the test names_after_a_group_hrlhlhclanu045f001 expects; for `T(I)::E(2)` others (DAT003 for F missing, T named instead of E, nothing after COMPUTE).
- New code: only the syntax check of rustfmt. Not compiled, no test run.
- 2026-12-29 12:48 PM: closed, in main with b9ecbef1f.

## Time

- 2026-12-29 07:42 → 2026-12-29 07:56 runtime-engineer

## Result

Waits for a machine; after T1010, T0981 and T1019, on whose tree it lies (staged there, T1026 unstaged). Patch: /tmp/claude-1000/s/124976812947/scratchpad/t1026/t1026.patch, after the three of T1019. Never compiled.

- resolve.rs `member_of_self`: SELF::N, SELF::G::X, SELF::"N" are items of the object; methods and properties of that name go first; not found with WITH DATA unknown: `inherited-data`.
- uses.rs: names before the last `::` are no uses (objects: read); subscripts and arguments after `::` read, BY REFERENCE and OUTPUT `any`; target of COMPUTE with `::` written.
- flow.rs: GETTER and SETTER are entries of their own. The reason `accessor` of T1019 is gone again.
- again.rs: `SELF::N` is an invocation unless it is resolved to an item.

To run:

- `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-graph -p cobaltite-lint`
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test graph_cases --test check_for --test lint --test with_data --test analyze_sources --test calls`
- `cargo test --locked --no-fail-fast -p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`
- `cargo test --locked --no-fail-fast -p cobaltite-interp --test objects`, `-p cobaltite-java` (it reads the uses)
- `cargo check --locked --workspace --tests`, then `tools/dev/precheck.sh` on the committed branch.

Affected: no program runs otherwise. Remarks of `check` and `lint` change for Micro Focus: `T(1)::E(2)` as `E(1 2)` (new DAT001, DAT003), statements after GETTER and SETTER (new DAT001, DAT003), SELF::N (no DAT010). docs/using/unused-values.md (en, zh, ja), its programs run by unused_values_as_the_guide_tells.

Joined (2026-12-29): commit b9ecbef1f in `join-graph-294` (tip 563a19c93).

- alone: 25 binaries, 538 passed, 1 failed: `graph_cases` in DFL-535, whose expectation has the notation of T1032 only from 3b73a92e7 on (the edges are right); green on the tip (semantics, graph, rules, interp objects, CLI graph_cases, graph, check_for; `cargo check` clean).
- Tip of the 11 commits: precheck passed with its tests; the listed CLI, compile, three_ways CLASS-ID, interp, ir and java tests green.

## Notes for others

- Answers to Review 1 (points 1 to 6): ~/.cobaltite/patches/batch294/t1032/review-fixes.patch, on top of T1032; see its Result.

- Parser, valid by GUID-DC9A6B61 as far as I read it: a SETTER after a GETTER with its own PROCEDURE DIVISION is taken for a paragraph name, "Incomplete parse".
- Parser: `ACCEPT T(1)::E(2) FROM DATE`, `INSPECT K TALLYING T(1)::E(2) FOR ...`, `MULTIPLY K BY T(1)::E(2)`, `DIVIDE K INTO T(1)::E(2) GIVING ...` and `READ F INTO T(1)::E(2)` do not parse ("Incomplete parse"); with `E(1 2)` they are ordinary. Not looked up in the manual.
- `check` says "N OF DFL540 is not defined" for `DFL540::N`, an item STATIC of the class, and it has no USES (row DFL-540, `defect`). `SET TYPE C::N TO 5`: "TYPE is not defined" and "N OF C is not defined".

## Review 1 (RETURN)

Review of T1010, T0981, T1019 and T1026, by reading the four patches and the tree koopa-rs-t1026-graph-members. Nothing was compiled, so these verdicts are on the text only. "Tried" means the old binary of 00:53.

| Task | Verdict |
| --- | --- |
| T1019 | returned: small, points 2 to 4. The core correction is right |
| T1026 | returned: point 1 |
| T1010 | accepted by reading, with point 6 |
| T0981 | accepted by reading |
| all | point 5, the format number |

**Must fix**
1. **T1026, `uses.rs` `access()`, DFL-535 and design/dataflow.md: an argument of `OB::M(I)` without a keyword is taken as only read. The pages say it can be written.**
   - GUID-6B8BB4BF (ED 11.0 ja): `invoke type MyUtils::CheckByReference(a)`, then `display a *> a is now 4`. The method has the word `reference`, the call has none.
   - HRLHLHCLANU045F009 (ED 2.1 en): the inline form is the same as `INVOKE ... USING arguments`.
   - Tried: `INVOKE SELF "M" USING I` has no remark. `INVOKE SELF::M(I)` and `SET K TO SELF::M(I)` give a false DAT003 for I, and the graph has `read` only. The loss is older than this patch, but the patch now writes it down as the rule, with an `ok` row.
   - Expected: `Any` with `in_out`, as for INVOKE, unless BY VALUE, BY CONTENT, a value or an expression. Subscripts of an item stay read. The `alias` of T0981 (`twice`) should then see these arguments too: it asks for `Access::Any` and for an INVOKE statement.
   - Rows: no keyword, in INVOKE and in an expression; BY VALUE; `OB::M(N)` with N an item of the object; `OB::M(A A)`.
2. **T1019: two places of the same kind are left.**
   - `semantics/src/embedded.rs:93`: any token `REF` makes a descriptor item a REF. `SET DESCRIPTOR 'D' VALUE 1 DATA = :REF1` loses its DAT003; with `:VAL1` it is told (tried).
   - `semantics/src/build.rs:325`: `SAME AREA FOR RECORD1 F2` is read as SAME RECORD AREA, so the analysis lets the two records share storage (by reading). `run` is not affected: the IR reads whole words.
3. **T1019: the compiled program has no test.** The guide says that `run` and `compile` took the data of another class. The tests cover `run` (interp) and `check` only. Add the guide's example compiled.
4. **T1019: the guide does not mention Java.** The task's own notes say that `java` tells "N is not defined" for such a class. Say so in en, zh and ja, with a test of the message.
5. **Format number: go to 23 if batch 293 reaches main first.** 22 is in batch293 and not in main. These patches change what a 22 graph means (`read` to `update`, `external` on class data, `inherited-data`, entries of GETTER and SETTER, new `REACHES`).
   - Stale units are not the problem: the unit key has the hash of the tool. But a reader who has a 22 graph of batch 293 cannot see the difference, and the table "format 21 | format 22" would be wrong for them.
   - If 293 and 294 go out together, 22 can stay.
6. **T1010: `alias` for two elements of one table has no row and is not in the docs.** `may_share` compares items, not subscripts, so `USING T(1) T(2)` and `USING A(1:4) A(5:4)` are told as `alias`, while the docs say "passes one storage at two places". See the answer below.

**Answers to your questions**
- **Is every place that cuts names corrected?** For the class names, yes: CLASS-ID, CLASS-CONTROL, `superclass`, `file_of` and INVOKED go by nodes, and the IR did so already. My search for `tokens()` and split words found the two places of point 2. I did not follow every hit.
- **Is a right program changed?** I found none. Names without digits give the same parts, and the heading with AS, WITH DATA and DATA IS PROTECTED parses as `parts_of` expects (tried with `parse`).
- **Is a loss still silent?** Point 1, and DFL-540 (`C::N`, a STATIC item): no `USES` and no word in `unknown`. It is a `defect` row and `check` reports an error, but the graph should tell it too.
- **`alias` when the called program only reads:** acceptable. It says that an edge can be missing, never that one exists. The docs should say "can be", and that a called program which only reads is told too.
- **`alias` for two table elements:** acceptable for `T(I) T(J)`. For two different constant subscripts it is a false statement: leave those out, or name it in the docs with a row.
- **`external`:** not too broad. Data that is PROTECTED or PUBLIC can be used by classes outside the file, and private data is not marked.
- **`address`:** right for GETMAIN, READ SET and ADDRESS CWA. It is also told for `ADDRESS EIB(ADDRESS OF DFHEIBLK)` if DFHEIBLK is an item of the program, which would be noise. Doubt, not tried.
- **DAT remarks:** DAT003 gone after EXECUTE USING is right. DAT001 and DAT003 for `T(1)::E(2)` and after GETTER and SETTER are right by reading. The false DAT003 of point 1 stays. DAT010 for `SELF::N` is right.
- **Rows and pages:** the expected results of all rows from DFL-470 on agree with expected.tsv (compared by script), and no row id is there twice. Apart from DFL-535, I found no row that its page contradicts, but I opened only the pages named here, HRLHLHPDF804, HRLHLHOOXT02, GUID-DC9A6B61 and GUID-C5989ABA.
- **"Affected" and the guide:** en, zh and ja agree in the parts I read. Missing: Java (point 4), and the changed result of `check` for a name such as EIBCALEN2 (T1019, `mentions`).

**Minor**
- T1019: the rows DFL-520 to 525 are not in the task's case table; its log says so.
- T1026: ACCEPT, INSPECT, MULTIPLY, DIVIDE and READ INTO with `T(1)::E(2)`, and a SETTER after a GETTER with its own PROCEDURE DIVISION, do not parse. They need tasks.
- T1010 and T0981: their rows were written after the first draft of the code. Run each new test once against the old code.

**Not checked:** compilation, any test, warnings, golden, speed on large projects, the CICS and Pro*COBOL pages cited, all of the zh and ja text.

**For cases.md**
- An argument without BY: what does the page say is the default, and does the header of the called method decide it?
- A name cut at a digit: search also for `tokens().any(== WORD)` in clauses that hold user names (REF1, RECORD1).
- A graph format that sits in an unpushed batch: does the next batch change its meaning?

### PM, 2026-12-29

The graph format of this group is 23, since batch 293 goes to main with 22.

## Review 2 (2026-12-29, RETURN for one point)

All six points are answered. graph.rs:105 and with_data.rs:264 still expect format 22. Text: last review of T1032.

Answered in `~/.cobaltite/patches/batch294/t1032/review-2.patch`: `cobaltite_graph::FORMAT` at graph.rs:105 and 3295 and with_data.rs:264. Never compiled.

## Review 3 (2026-12-29, pass by reading)

Text: review of T1038; points 1 and 2 are added before the commit.
