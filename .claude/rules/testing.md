# Tests

Tests are the external design (外部設計): they pin every conclusion so nothing degrades.

## What must have a test

- Every feature, behaviour change, refusal and value, in the same commit as the code and docs. The test name or comment names the manual page ID it rests on.
- Each directive and each of its values, whether executed or refused.
- Every ✔ in `docs/compatibility.md`. A claim only in the docs is not done.
- No one-off checks by eye: write them as specs or cases that run with `cargo test`.
- Docs that cite a page ID: run `cargo test -p cobaltite-rules --test manual_pages`; `cited_pages_are_tested` fails if no test names the page.

## Which tests to run

- While working: only the tests related to the change (`-p <crate> --test <file> <name>`, `COBALTITE_NIST=<programs>`). The full suite runs once per merge batch. Say plainly what has not been fully tested.
- Grammar (`*.kg`) or `cobaltite-core` changes: also `COBALTITE_GOLDEN=full cargo test --release -p cobaltite-cli --test golden`, and `-p cobaltite-semantics -p cobaltite-interp`. The default golden run samples only 1/16 of the files.
- NIST samples unless `COBALTITE_GOLDEN=full` is set; with `COBALTITE_NIST_COMPILE=1` it prints `Skipped:` and passes when native options are missing. Final runs: `COBALTITE_GOLDEN=full`, `-- --nocapture`, and grep for `Skipped` and the per-dialect counts.
- Always `--no-fail-fast` and `--locked`.

## Reading the output

- Grep for `test result|FAILED|panicked` and also `error:|overflow|signal`. A crashed binary prints no FAILED line.
- Count the `test result` lines against the binaries expected; a missing one is a failure.
- A pipeline ending in `tail` or `awk` exits 0 even when the build failed: read the output, not the exit code.

## Before committing

- Read the warnings of `cargo check --locked --tests` for the crates touched. A function inserted above an attributed test can take its `#[test]`, and only a "never used" warning shows it.
