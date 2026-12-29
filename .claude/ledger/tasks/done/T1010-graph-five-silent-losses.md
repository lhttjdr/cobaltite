---
id: T1010
title: Graph - five reads and writes lost without unknown (EXECUTE USING, ADDRESS OF as receiver, called again, two parameters with one storage)
short: 图：5 处读写遗漏未提示
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-join-graph-294
branch: join-graph-294
depends: [T0879]
claims: [crates/cobaltite-graph/src/{address,again,shared,data}.rs, crates/cobaltite-semantics/src/embedded.rs]
progress: 100
actual_min: 9
batch: 294
---

## Brief

Findings 1 to 6 of the second review of T0879 (tasks/T0879, last review section), each with its input and page. A row and a flow_trace program for each; take every other statement out of the program and see that it is still told. Then the zh term 宿主变量.

## Cases

Rows of design/cases/dataflow.tsv (sources there). They were written after the first draft of the code, not before it as asked; the expectations are by hand from the pages, before any output of the new code, which has not been run. DFL-233 changes to `update`.

| Row | Case | Expected |
| --- | --- | --- |
| DFL-470 | EXECUTE USING of a prepared block: a placeholder can get a value | uses 3=u:HN; reach 4:HN<1,3 |
| DFL-471 | EXECUTE USING of a prepared SQL statement only reads | uses 3=r:HN; reach 4:HN<1 |
| DFL-472 | EXECUTE USING of a prepared INSERT with RETURNING | uses 2=u:HV-ENO u:HN |
| DFL-473 | EXECUTE USING of a prepared CALL | uses 2=u:HN |
| DFL-474 | EXECUTE USING, the statement prepared twice, once as a block | uses 3=u:HN |
| DFL-475 | EXECUTE USING of a statement which the file does not prepare | uses 1=u:HN |
| DFL-476 | EXECUTE USING: an input | uses 1=r:HN |
| DFL-477 | ADDRESS OF as the receiver of ADDRESS CWA, two records | reach 4:LK2<; unknown 1:address 2:address |
| DFL-478 | ADDRESS OF as the receiver of one ADDRESS command | unknown 1:address |
| DFL-479 | GETMAIN SET(ADDRESS OF) ends the link of SET ADDRESS OF | reach 4:X<; unknown 2:address |
| DFL-480 | GETMAIN with RESP may have failed: the link of SET ADDRESS OF stays possible | reach 4:X<3; unknown 2:address |
| DFL-481 | IGNORE CONDITION: GETMAIN may have failed too | reach 5:X<4; unknown 3:address |
| DFL-482 | FREEMAIN DATAPOINTER only names an address | unknown |
| DFL-483 | CALL BY REFERENCE ADDRESS OF without a SET ADDRESS OF in the file | reach 3:LK2<; unknown 1:not-found,address |
| DFL-484 | CALL BY VALUE ADDRESS OF: the program cannot change it | unknown 1:not-found |
| DFL-485 | a program which can be called again, a contained program leaves the file: told | told DFL485=next-call |
| DFL-486 | the same, but no program of the file leaves it | told DFL486= |
| DFL-487 | a program which can be called again, its GLOBAL item is read only in a contained program: told | told DFL487=next-call |
| DFL-488 | a method with LOCAL-STORAGE which invokes: it can come back to it: told | told DFL488/OBJECT/show()=next-call |
| DFL-489 | one item passed for two parameters: told | unknown M1.1:alias |
| DFL-490 | a group and an item in it passed to a program of another file: told | unknown 1:not-found,alias |
| DFL-491 | two items of one group, and one BY CONTENT: no storage is passed twice | unknown 1:not-found |
| DFL-492 | INVOKE with one item for two parameters: told | unknown 1:alias |
| DFL-493 | an item and a record which stands for it after SET ADDRESS OF, passed together: told | unknown 2:not-found,alias |

## Log

- Code, rows, flow programs, tests and docs written, NOT compiled and NOT run (no machine); nothing committed. All changes are in the worktree.
- uses.rs is changed outside the claims (small: `Use::new_address`, `Finder::only_reads`, the loop in `embedded`); T0959 changes the same file in other places. T0959 uses DFL-401 to 461: its 401 to 403 clash with those of T0879 on this base.
- Checked with the binary of main of 00:53: none of the losses is told in the new rows; `run` shows them: `twice-passed` prints 1 from F2, `called-again` 5 then 1, `address-passed` Q from LK2.
- No flow program for findings 1 (needs Oracle) and 2 (`run` was not tried with ADDRESS CWA).
- 2026-12-29 12:48 PM: closed, in main with 8baee1b66.

## Time

- 2026-12-29 07:12 → 07:21 runtime-engineer

## Result

Waits for a machine. To run, then commit:

- `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-graph`
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test graph_cases --test flow_trace --test check_for --test lint --test calls`
- `cargo test --locked --no-fail-fast -p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`
- `cargo check --locked --workspace --tests`, then `tools/dev/precheck.sh` on the committed branch.

Affected: Pro*COBOL `EXECUTE ... USING`: DAT003 is gone where the block gives the value (docs/using/unused-values.md, with an example); the graph has more `update`, `address`, `alias`, `next-call` (docs/ai/graph-export, the table of older graphs). `run` is not changed.

Joined (2026-12-29): commit 8baee1b66 in `join-graph-294` (tip 563a19c93).

- alone: 25 binaries, 535 passed, 0 failed (semantics, graph, rules, interp objects, CLI graph_cases, graph, check_for; `cargo check` clean).
- Tip of the 11 commits: precheck passed with its tests; the listed CLI, compile, three_ways CLASS-ID, interp, ir and java tests green.

## Notes for others

## Review 1 (PASS)

By reading, with point 6 of the last review in tasks/T1026-*.md.
