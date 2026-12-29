---
id: T0981
title: Graph: object data written in one method and read in another
short: 数据流：对象数据跨方法
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-join-graph-294
branch: join-graph-294
depends: [T0879]
claims: [crates/cobaltite-graph (shared.rs)]
progress: 100
actual_min: 7
batch: 294
---

## Brief

Doubt of the review of T0879: object data (OBJECT-STORAGE, WORKING-STORAGE of OBJECT) written in one method and read in another seems to have no edge and no word in unknown, as only GLOBAL and EXTERNAL are shared. Confirm with a program, then an edge or a reason.

## Cases

In design/cases/dataflow.tsv, sources there. Written after the first draft of the code, not before it as asked; the expectations are by hand from the pages, before any output of the new code.

| Row | Case | Expected |
| --- | --- | --- |
| DFL-494 | instance data written in one method and read in another | reach show().1:OBJECT/N<set().1; told OBJECT/N= |
| DFL-495 | class data written in one class method and read in another | reach cshow().1:CLASS-OBJECT/CN<cset().1 |
| DFL-496 | WORKING-STORAGE of the class written in a class method and read in an instance method | reach show().1:W<cset().1 |
| DFL-497 | only what a method leaves at its end reaches the others | reach show().1:OBJECT/N<set().2 |
| DFL-498 | INVOKE before the last write: what is there then reaches the other method too | reach show().1:OBJECT/N<set().1,set().3 |
| DFL-499 | after INVOKE there can be what other methods wrote | reach show().3:OBJECT/N<show().1,set().1 |
| DFL-500 | CALL of a program of another file: it can invoke a method | reach show().3:OBJECT/N<show().1,set().1 |
| DFL-501 | a method invoked again reads what it wrote itself | reach hit().1:OBJECT/N<hit().1 |
| DFL-502 | two objects of one class: they are not told apart | reach show().1:OBJECT/N<set().1 |
| DFL-503 | DATA IS PROTECTED: subclasses can use the data: told | reach show().1:OBJECT/N<set().1; told OBJECT/N=external |
| DFL-504 | inherited data, WITH DATA, and data of the class itself | reach look().1:OBJECT/N<put().1; reach look().2:OBJECT/M<put().2; told OBJECT/N=external; told OBJECT/M= |
| DFL-505 | a property: others can read and write it: told | told N=external; told K= |
| DFL-506 | static data written in a static method and read in another method | reach SHOW().1:N<PUTN().1 |
| DFL-507 | an item of the object passed to a method which also uses it by its name: told | unknown go().1:alias |
| DFL-508 | an item of the object passed to a method which does not use it by its name | unknown |
| DFL-509 | data of a method is only its own | reach show().1:OBJECT/show()/N< |
| DFL-510 | STOP RUN: nothing is left for another method | reach show().1:OBJECT/N< |
| DFL-511 | a method invoked in an expression | reach SHOW().3:N<SHOW().1,PUTN().1 |
| DFL-512 | the class whose data DFL504 inherits: told, as its methods write what the others read | told OBJECT/N=external |
| DFL-513 | a name with the word PUBLIC in it does not make an item public; PUBLIC does | told PUBLIC-N=; told K=external |

## Log

- Confirmed with the binary of main of 00:53: data of OBJECT-STORAGE (object and class object) and WORKING-STORAGE of a class, written in one method and read in another, has neither an edge nor `unknown`.
- `run` of the same binary with a class like that of DFL-498: "show" invoked inside "set" printed 1, invoked after it 0.
- Worktree on ccad0fab3 with the T1010 patch STAGED; the T0981 changes are unstaged or untracked, so `git diff` shows T0981 only (and the new files).
- Changed outside the claim shared.rs, same crate: again.rs (`leaves_file`, also used by `may_come_round`), data.rs, lib.rs.
- The new code is NOT compiled and NOT run; rustfmt read the files without a syntax error. Nothing committed.
- 2026-12-29 12:48 PM: closed, in main with 97aba9bb9.

## Time

- 2026-12-29 07:21 → 07:28 runtime-engineer

## Result

Waits for a machine; after T1010, which this tree contains:

- `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-graph`
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test graph_cases --test flow_trace --test check_for`
- `cargo test --locked --no-fail-fast -p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`
- `cargo check --locked --workspace --tests`, then `tools/dev/precheck.sh` on the committed branch.

Affected: only the graph of sources with classes (more `REACHES`, `external`, `alias`), told in docs/ai/graph-export with the table of older graphs. `run`, `check` and `lint` are not touched.

Joined (2026-12-29): commit 97aba9bb9 in `join-graph-294` (tip 563a19c93).

- alone: 25 binaries, 535 passed, 0 failed (semantics, graph, rules, interp objects, CLI graph_cases, graph, check_for; `cargo check` clean).
- Tip of the 11 commits: precheck passed with its tests; the listed CLI, compile, three_ways CLASS-ID, interp, ir and java tests green.

## Notes for others

- Defect seen, not fixed: `words_of` in crates/cobaltite-semantics/src/inherited.rs takes tokens, and a name like DFL504 is two of them. `DFL504 INHERITS FROM DFL512 WITH DATA` gave in `analyze` the warning "DFL inherits from DFL WITH DATA, but the class is in the same source", and the uses of the inherited N were missing in the graph. DFL-504 avoids it with the name Parent. `run` was not tried.
- Where the data of WITH DATA is not known, those uses are missing with a warning only, without `unknown`.
- `OB::Prop` without brackets is not taken as an invocation: what a get or set method writes is not told there.

## Review 1 (PASS)

By reading, together with T1026: by reading of the last review in tasks/T1026-*.md.
