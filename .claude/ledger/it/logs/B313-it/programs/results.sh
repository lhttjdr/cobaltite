#!/usr/bin/env bash
# The programs of the tests whose result with run is another than in the list of 311; usage, in the worktree: bash it313/results.sh
COBALTITE_RUN_RESULTS=1 cargo test --locked -p cobaltite-cli --test three_ways results_of_run -- --nocapture 2>&1 | grep "^changed\|^run results\|test result\|error\|panicked"
