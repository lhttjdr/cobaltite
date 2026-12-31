---
id: T1331
title: Micro Focus: >>IF __unix DEFINED leaves both branches in when no platform is given
short: MF：>>IF __unix DEFINED 两个分支都执行，且不提示
state: doing
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1331
branch: t1331
depends: [T1178]
claims: []
progress: 45
batch: -
---

## Brief

Found by T1178, on main: with MF and no platform given, run executes both branches and check says nothing. platform_condition in crates/cobaltite-semantics/src/build.rs looks only at $ directives. Look at every form (>>IF, >>EVALUATE, ELSE) and every name of the platform; run, compiled, Java, check, graph.

## Log

- 2026-12-31 22:15 task-investigator: study in studies/T1331.md. Both branches run with every form of >>IF and >>EVALUATE that has __unix or __windows; nobody tells it (run, compiled, Java, check, graph). Root: the mark notKnown is read by one function that looks at $ directives only, while every other unclear condition goes through problems(). No page says that >>IF knows these constants; the search with a real browser is still owed (Playwright did not start). Size S, 2 h.
- 2026-12-31 23:18 internal-designer: 6ef24d8eeb: design in design/copy-replace.md (Conditions on the platform), rows MIF-049 to 075, STR-358, program-structure.md; one rule: worked out for both platforms, refused where they differ; the refusal stays in the semantics, the graph gets it. Browser search done with Chrome (headless), recorded in docs/evidence/micro-focus.md. docs tests green.
- 2026-12-31 23:38 internal-designer: 9ecf2d1fe3: round 2, P15: two whole readings of the source in place of one of each condition; rows MIF-076 to 083 new, MIF-068, 075, STR-358 changed; matrix dimension "what is in the branches".
- 2026-12-31 23:40 internal-designer: 5c07a12132: the message says which platform was read (MIF-084); the second reading only where a source asks for the names (MIF-085). To review: this commit.
- 2026-12-31 23:41 internal-designer: 85e90cb71a: round 3, the note in the graph too (MIF-082, 084). Cause of the second return: submitted before the condition of the PM was written in.
- 2026-12-31 23:54 grammar-engineer: batch308 merged (2 conflicts, both unions; not committed until it compiles). Code, 77 programs of MIF-049 to 084, the other tests and the docs written; docs tests green; nothing compiled but cobaltite-cobol. Design step 4 names Session::parse_file_as_check among those which read one platform; it is called by the graph alone, whose rows want both branches. It is Session::checking; corrected in the design.
- 2027-01-01 00:24 grammar-engineer: first run in the pool: all 77 programs right with run, compiled and in Java. Red: 5 faults of my tests (paths, two graph rows with a second unit, a block without its end tells two things, an example of the guide which another test matched by its first line), and STR-364 of T1178, which batch308 changed: check reads debugging lines by the clause now, so the entry is whole and nothing is told. STR-364 is corrected in the join.

## Time

- 2026-12-31 21:17 → 2026-12-31 22:15 task-investigator (58 min for both tasks together, about 40 of them waiting for the build and a loaded machine)
- 2026-12-31 22:24 → 2026-12-31 23:18 internal-designer (T1323 and T1331 together)
- 2026-12-31 23:24 → 2026-12-31 23:38 internal-designer (T1323 and T1331 together)
- 2026-12-31 23:42 → (open) grammar-engineer

## Result

## Notes for others
- 2026-12-31 22:15 pm: D1: without a platform >>IF stops with the remedy of $IF; with a platform set as today (search for >>IF by the browser when it works). The untrue lines strict-mode.md:180 and dialects.rs:786 are corrected here. Code on top of T1178.
