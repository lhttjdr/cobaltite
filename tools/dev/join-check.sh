#!/usr/bin/env bash
# join-check.sh <worktree> [<machine>] [<base>]
#
# The join check of the ledger README in one command: after each merge into the integration branch, before the next one.
# Here: everything is committed, and the text step of precheck.sh against <base> (default main), which needs no compiler.
# Then on one machine of the pool (default any), in about 15 to 20 minutes: tools/dev/join_check.py, which has the list of what runs. The tests of
# tests-for.py are those for all that is on the branch since <base>: the task just merged and those joined before it.
# The last line is the verdict, and the exit code says the same: `join_check=ok` 0; `join_check=red (…)` 1; `join_check=part (…)` 4, when the
# time was over before all test binaries had started: those which ran are green. Red: the merge is taken back or corrected at once.
set -euo pipefail
usage() { sed -n '2,10s/^# \{0,1\}//p' "$0" >&2; exit 2; }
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
code=0
"$here/pool-run.sh" "$machine" "$PWD" "python3 tools/dev/join_check.py --base $base" || code=$?
# pool-run.sh writes behind the verdict of the machine.
case $code in
  0) echo "join_check=ok" ;;
  1) echo "join_check=red (see above)"; exit 1 ;;
  4) echo "join_check=part (not all test binaries were started, see above)"; exit 4 ;;
  *) echo "join_check=red (no result: pool-run.sh ended with $code)"; exit 1 ;;
esac
