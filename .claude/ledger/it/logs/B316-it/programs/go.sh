#!/usr/bin/env bash
# go.sh [ids]: runs the integration cases of B316 (570 to 584) in the root of the worktree which has this folder as it316/.
# File/git/fast-python checks and the logs of B316_LOGS run here. The suites and lanes (tools/pm, tools/dev, hooks,
# web, docs, full merge test, ODBC, ArcadeDB) run in beside316.sh and on the devbox, and write it316-<step>.log/.rc there.
set -euo pipefail
bad=0
python3 -B it316/cases316.py "$@" || bad=1
if [ $bad = 0 ]; then echo "GO: all equal"; else echo "GO: FAILED"; exit 1; fi
