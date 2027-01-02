# Tests

Tests are the external design (外部設計): they pin every conclusion so nothing degrades.

## What must have a test

- Every feature, behaviour change, refusal and value, in the same commit as the code and docs. The test name or comment names the manual page ID it rests on.
- Each directive and each of its values, whether executed or refused.
- Every refusal where it happens: a test drives a program to the refusing place and checks its message (and code, for a registered unspecified point, at the default and at a non-default level). A registry or table test alone does not count. A place no program can reach is not a refusal: remove it, or make it an internal error with a comment, and retire its code.
- Every ✔ in `docs/dialects/compatibility/README.md`. A claim only in the docs is not done.
- A test compares everything a user can see: output, messages, exit status, files written; and it runs the program in each way that supports it (run, compiled, Java), not in one.
- Nothing is lost without a word: what an analysis (graph, check, lint) does not know is told in its output (`unknown`), and a test says so.
- An expected result comes from the page or a measurement, never from our own output.
- No one-off checks by eye: write them as specs or cases that run with `cargo test`.
- Docs that cite a page ID: run `cargo test -p cobaltite-rules --test manual_pages`; `cited_pages_are_tested` fails if no test names the page.

- Design commits touch only `design/` pages and the brief; executable case files (`apps/*/tests/*_cases.txt` and any row tied to a test that runs) belong to the code task, or carry `not-yet(<way>)` on every way the tree does not satisfy today. A design never lands a row marked `yes` for code that is not in the tree yet (2027-01-02, T1460).

## Detailed design

- `design/` holds the detailed design (詳細設計): a page and a case table for each area, format in `design/README.md`. A change of behaviour changes them in the same commit; each row of a table names its test.

## Unit test and integration test

- Unit test: the rows and files of one task, after each change, against its internal design. Integration test: the merged batch with everything at full size, once, against the pages, the guide and the cases where tasks meet (`it/B###.md`). They have their own stage, frequency, cases and review: ledger README, "Stages". Neither stands in for the other: a whole suite is not run for one task, and a fault of a single row found by the integration test gets its unit test.

## Which tests to run

- While working: only the tests related to the change (`-p <crate> --test <file> <name>`, `COBALTITE_NIST=<programs>`). The full suite runs once per merge batch. Say plainly what has not been fully tested.
- `python3 tools/dev/tests-for.py [<base>]` in the worktree names the test commands which the change needs; run those, not whole crates or suites. One changed case takes about 10 seconds with `tools/dev/pool-run.sh any <worktree> '<command>'`.
- The scope follows the change (user, 2026-12-29), never more:
  - a case added or changed: that case only (`COBALTITE_CASES=<ids>`; `COBALTITE_THREE_WAYS=<program or case>` for three_ways);
  - a source file corrected: the tests and cases named for it, not the whole crate;
  - the joined tree of an area: the whole tables of that area, once;
  - the merged batch: everything, once;
  - after the full test, tests, lists or docs corrected: what was red and what changed, not everything again. Code changed: also the area's tables and `three_ways`.
- Grammar (`*.kg`) or `cobaltite-core` changes: also `COBALTITE_GOLDEN=full cargo test --release -p cobaltite-cli --test golden`, and `-p cobaltite-semantics -p cobaltite-interp`. The default golden run samples only 1/16 of the files.
- NIST samples unless `COBALTITE_GOLDEN=full` is set; with `COBALTITE_NIST_COMPILE=1` it prints `Skipped:` and passes when native options are missing. Final runs: `COBALTITE_GOLDEN=full`, `-- --nocapture`, and grep for `Skipped` and the per-dialect counts.
- Always `--no-fail-fast` and `--locked`.

- A merged tree of a batch runs the whole workspace once on a pool machine (`~/.cobaltite/ec2/POOL.md`) as soon as it compiles, before single failures are given out: then every failure is known at once. The full merge test comes after the fixes and reviews.

## Reading the output

- Grep for `test result|FAILED|panicked` and also `error:|overflow|signal`. A crashed binary prints no FAILED line.
- Count the `test result` lines against the binaries expected; a missing one is a failure.
- A pipeline ending in `tail` or `awk` exits 0 even when the build failed: read the output, not the exit code.

## Before committing

- Read the warnings of `cargo check --locked --tests` for the crates touched. A function inserted above an attributed test can take its `#[test]`, and only a "never used" warning shows it.

## Before reporting

- Run `tools/dev/precheck.sh [<base>]` on the committed branch and correct what it finds. It checks the diff only by its words: a refusal whose words some test has may still have no test at its place, and a rule changed in Rust and not in Java is not found.
- Self-check the diff as the reviewer will: every refusal added or moved has a test at its place; nothing runs or prints before a refusal; every claim in the docs has a test; zh and ja changed with en. Most review returns of 2026-12-24 were refusals tested only through the registry.
