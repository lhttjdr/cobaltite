#!/usr/bin/env bash
# full310.sh [--try]: the full test of delivery 310. --try: only the checks, nothing is started.
# Refuses unless batch310 has the tips of batch309 and b310-docs, has what main has outside of .claude, and is clean; then the text step, then
# pool-merge.sh. Start beside310.sh and speed310.sh at the same time: they have what pool-merge.sh does not run.
set -euo pipefail
W=/home/demo/Workspaces/koopa-rs-b310; cd "$W"
no() { echo "not started: $1"; exit 1; }
[ $# = 0 ] || [ "$*" = --try ] || no "usage: full310.sh [--try]"
[ "$(git branch --show-current)" = batch310 ] || no "the worktree is not on batch310"
for b in batch309 b310-docs; do
  git rev-parse --verify -q "$b^{commit}" > /dev/null || no "there is no branch $b"
  git merge-base --is-ancestor "$b" HEAD || no "batch310 does not have the tip of $b: join it first"
done
git diff --quiet "$(git merge-base main HEAD)" main -- . ':!.claude' || no "main has changes outside of .claude which batch310 does not have"
[ -z "$(git status --porcelain)" ] || no "the worktree is not clean"
# The text step here; check, clippy and the lists are the gate of pool-merge.sh on its machine 1, before the others start.
python3 tools/dev/precheck.py text "$(git merge-base main HEAD)" --batch || no "the text step of the precheck is red"
[ -z "$(git status --porcelain)" ] || no "the precheck changed the worktree"
echo "tree=$(git rev-parse 'HEAD^{tree}') tip=$(git rev-parse --short=10 HEAD)"
[ $# = 0 ] || { echo "--try: all checks passed, nothing was started"; exit 0; }
before=$(readlink ~/.cobaltite/logs/pm-latest || true)
env -u TMPDIR POOL_KEEP=3 setsid nohup ~/.cobaltite/ec2/pool-merge.sh "$W" > /dev/null 2>&1 < /dev/null &
sleep 5
now=$(readlink ~/.cobaltite/logs/pm-latest || true)
[ "$now" != "$before" ] || no "pool-merge.sh made no log: is another full test running?"
echo "started: $now/summary.txt"
