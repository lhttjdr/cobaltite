#!/usr/bin/env bash
# full309.sh <the speed commit of 308>: the full test of delivery 309, beside the rest of the test of 308; the push order stays 308, then 309.
# Refuses unless batch309 has batch308 with that commit and what main has outside of .claude, and is clean; then the precheck, then pool-merge.sh.
set -euo pipefail
W=/home/demo/Workspaces/koopa-rs-b309; cd "$W"
no() { echo "not started: $1"; exit 1; }
[ $# = 1 ] || no "usage: full309.sh <the speed commit of 308>"
speed=$(git rev-parse --verify -q "$1^{commit}") || no "$1 is no commit"
[ "$(git branch --show-current)" = batch309 ] || no "the worktree is not on batch309"
git merge-base --is-ancestor "$speed" batch308 || no "batch308 does not have $1"
git merge-base --is-ancestor batch308 HEAD || no "batch309 does not have the tip of batch308: join it first"
git diff --quiet "$(git merge-base main HEAD)" main -- . ':!.claude' || no "main has changes outside of .claude which batch309 does not have"
[ -z "$(git status --porcelain)" ] || no "the worktree is not clean"
# In the pool: this machine does not compile. By the id, as the machine need not have the branch main.
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any "$W" "tools/dev/precheck.sh --no-tests --batch $(git merge-base main HEAD)" || no "the precheck is red"
[ -z "$(git status --porcelain)" ] || no "the precheck changed the worktree"
echo "tree=$(git rev-parse 'HEAD^{tree}') tip=$(git rev-parse --short=10 HEAD)"
before=$(readlink ~/.cobaltite/logs/pm-latest)
POOL_KEEP=3 setsid nohup ~/.cobaltite/ec2/pool-merge.sh "$W" > /dev/null 2>&1 < /dev/null &
sleep 5
now=$(readlink ~/.cobaltite/logs/pm-latest)
[ "$now" != "$before" ] || no "pool-merge.sh made no log: is another full test running?"
echo "started: $now/summary.txt"
