# Commits, merges and pushing

## Commits

- End every commit message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` (or the trailer the coordinator's latest task names). Never `deepseek` or any other model name.
- Never commit red, not even work in progress or a merge of main: branch tips are batched without asking, and one red commit fails the batch. To take main into a dirty worktree, finish first, or merge with the changes uncommitted, or stash. `git stash` is one list for all worktrees: `git stash push -m <task>`, note the id (`git rev-parse stash@{0}`), take it back with `git stash apply <id>`, never with a plain `pop`.
- `Cargo.toml` dependency changes (dev-dependencies too) commit `Cargo.lock` in the same commit.

## Batch merges (攒批合并)

- Collect the commits of several sessions, merge them together, resolve conflicts once, run the full merge test once (workspace tests, check with 0 warnings, golden full, NIST Java and compiled). Not one run per commit.
- Fast-forward main only after reading the merge test output.
- After resolving a conflict, compare the result with both sides line by line. In a test file, compare the sorted lists of `fn` names (`comm`): the result must have the union. A marker-stripping script that keeps one side loses tests.
- Check the batch: no list of open work was added to the docs (it lives only in the ledger), the compatibility version tables reflect the changes, trailers are right.

## Docs of the whole, before every push (user, 2026-12-29)

After the last merge of a batch and before its push, the README files and all docs are checked as one, on the merged tree; no push without it. Outdated content is removed, missing content is added, wrong content is corrected; a finding is not only listed. What needs a larger rewrite gets a task at once.

- README (each language), `docs/` index pages and `AGENTS.md`: what the batch adds, changes or refuses is there; commands, options, folders and links exist.
- One statement everywhere: guide, compatibility tables, option and rule tables, unspecified points, `design/` and messages of the program do not contradict each other, also between two tasks of the batch.
- en, zh and ja say the same; only conclusions, no task ids or history.
- Corrections are committed before the full test. After it, a change of docs only needs the docs tests (`docs_contents`, `manual_pages`) and precheck, not a second full test.

## Pushing

- A batch whose full suite passed: fast-forward main and push to GitHub without asking.
- After the push, run on main `python3 tools/dev/precheck.py case-state <the commit pushed before>`: a design commit pushed without its code fails here, and the `run:` lines it prints are run once.
- Look at what is pushed first: no secrets, no stray large files. `reference/SHA256SUMS` (about 13 MB) is the known exception to the 2 MB check.
