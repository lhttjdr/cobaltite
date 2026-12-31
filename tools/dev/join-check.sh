#!/usr/bin/env bash
# join-check.sh <worktree> [<machine>] [<base>]
#
# The join check of the ledger README in one command: after each merge into the integration branch, before the next one.
# Here: everything is committed, and the text step of precheck.sh against <base> (default main), which needs no compiler.
# Then on one machine of the pool (default any), in about 15 to 20 minutes: tools/dev/join_check.py, which has the list of what runs. The tests of
# tests-for.py are those for all that is on the branch since <base>: the task just merged and those joined before it.
# The last line is `join_check=ok`, with the number of test binaries for which the time was over, or `join_check=red (…)`; exit 0 only if it is ok. Red: the merge is taken back or corrected at once.
set -euo pipefail
usage() { sed -n '2,9s/^# \{0,1\}//p' "$0" >&2; exit 2; }
[ $# -ge 1 ] && [ $# -le 3 ] || usage
case $1 in -*) usage ;; esac
here=$(cd "$(dirname "$0")" && pwd)
cd "$1"
machine=${2:-any} base=${3:-main}
[ -e tools/dev/join_check.py ] || { echo "join-check: this tree has no tools/dev/join_check.py: merge main first" >&2; exit 2; }
base=$(git merge-base "$base" HEAD)
left=$(git status --porcelain -- . ':!.claude/ledger')
[ -z "$left" ] || { echo "not committed:"; echo "$left"; echo "join_check=red (commit)"; exit 1; }
python3 tools/dev/precheck.py text "$base" --batch || { echo "join_check=red (text)"; exit 1; }
"$here/pool-run.sh" "$machine" "$PWD" "python3 tools/dev/join_check.py --base $base"
