#!/usr/bin/env bash
# The full test of delivery 309. Refuses unless 308 is pushed, main is in batch309, and the tree is clean and passes the text step.
set -euo pipefail
W=/home/demo/Workspaces/koopa-rs-b309; cd "$W"
git fetch -q origin main
no() { echo "not started: $1"; exit 1; }
git merge-base --is-ancestor batch308 origin/main || no "batch308 is not in origin/main: 308 is not pushed"
[ "$(git branch --show-current)" = batch309 ] || no "the worktree is not on batch309"
git merge-base --is-ancestor main HEAD || no "main is not in batch309: merge it first"
[ -z "$(git status --porcelain)" ] || no "the worktree is not clean"
[ "$(git rev-parse main)" = "$(git rev-parse origin/main)" ] || echo "note: main and origin/main differ"
tools/dev/precheck.sh --no-tests main || no "precheck.sh --no-tests main is red"
[ -z "$(git status --porcelain)" ] || no "precheck changed the worktree"
echo "tree=$(git rev-parse 'HEAD^{tree}') tip=$(git rev-parse --short=10 HEAD)"
POOL_KEEP=3 setsid nohup ~/.cobaltite/ec2/pool-merge.sh "$W" > /dev/null 2>&1 < /dev/null &
echo "started; result: ~/.cobaltite/logs/pm-latest/summary.txt"
