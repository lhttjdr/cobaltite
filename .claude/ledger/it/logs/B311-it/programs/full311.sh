#!/usr/bin/env bash
# full311.sh: the full test of delivery 311. Refuses unless batch311 has the tip of batch310 (or main, once 310 is pushed), has what main has outside
# of .claude, and is clean; then the text step, then pool-merge.sh, whose gate has check, build, clippy and the lists. POOL_KEEP=3: the third
# machine stays up after it.
set -euo pipefail
W=/home/demo/Workspaces/koopa-rs-b311; cd "$W"
no() { echo "not started: $1"; exit 1; }
[ "$(git branch --show-current)" = batch311 ] || no "the worktree is not on batch311"
if git rev-parse -q --verify batch310 > /dev/null; then git merge-base --is-ancestor batch310 HEAD || no "batch311 does not have the tip of batch310: join it first"; fi
git diff --quiet "$(git merge-base main HEAD)" main -- . ':!.claude' || no "main has changes outside of .claude which batch311 does not have"
[ -z "$(git status --porcelain)" ] || no "the worktree is not clean"
free=$((7 - $(~/.cobaltite/ec2/pool.sh list | wc -l))); [ "$free" -ge "${NEED:-4}" ] || no "only $free places are free in the pool, and the default plan wants 4 (NEED=3 for the plan with three machines)"
python3 tools/dev/precheck.py text "$(git merge-base main HEAD)" --batch || no "the text step of the precheck is red"
echo "tree=$(git rev-parse 'HEAD^{tree}') tip=$(git rev-parse --short=10 HEAD)"
before=$(readlink ~/.cobaltite/logs/pm-latest || true)
POOL_KEEP=3 setsid nohup ~/.cobaltite/ec2/pool-merge.sh "$W" > /dev/null 2>&1 < /dev/null &
sleep 5; now=$(readlink ~/.cobaltite/logs/pm-latest)
[ "$now" != "$before" ] || no "pool-merge.sh made no log: is another full test running?"
echo "started: $now/summary.txt"
