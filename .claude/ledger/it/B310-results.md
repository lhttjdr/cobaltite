# B310: results before the full test

Tip e2476ef2b1 (batch310, `/home/demo/Workspaces/koopa-rs-b310`): all members, and batch309 at 1ebe5d60ae. Logs: `it/logs/B310-it/tip/`.

| What | Result | Tree |
| --- | --- | --- |
| Join of the 11 branches, one commit each; names of tests and row ids compared with both sides | the union, nothing lost or twice | 2614fa327b |
| `cargo check --workspace --tests` | 0 warnings | e2476ef2b1 |
| Join check since main | 7364 passed in 327 binaries, 1 failed: `check_for`, a CHAIN of a missing program expected 3 and T1279 gives 255. Corrected in 28437ed873 and green | 45ab20848f with the statuses of 28437ed873 |
| cobaltite-semantics (`forms`, `uses`) and cobaltite-llvm whole; `data_cases`, `call_cases`, `file_cases`, `own_grammar`, `check_for`, `compile`, `graph`, `graph_cases`, `graph_warnings`, `file_names`, `exit_status`, `library_routines`, `conditions`, `source_cases`, `with_data` | green | e2476ef2b1 |
| Cases, `WITH=T1331,T1369` | 482 of 482 | e2476ef2b1 |
| 422 again (T1309 with the speed work of 308) | 7 of 7 | e2476ef2b1 |
| 457, the cases of 308 | 245 of 245 | e2476ef2b1 |
| 458, results of run | 3366 changed, the bound; each has its task | e2476ef2b1 |
| `docs_contents`, `manual_pages`, `design_cases` | green | e2476ef2b1 |
| `precheck.sh --no-tests --batch main`; results of run the same program by program as on the trial tree | exit 0 | e2476ef2b1 |
