#!/usr/bin/env bash
# go.sh [ids]: runs the integration cases of B317 (585 to 616) in the root of the worktree which has this folder as it317/.
# File/git/guide/python checks and the logs of B317_LOGS (it317-*.log/.rc) run here. The suites and lanes run in
# beside317.sh (and docs/frozen on the devbox or a pool machine).
set -euo pipefail
bad=0
python3 -B it317/cases317.py "$@" || bad=1
if [ $bad = 0 ]; then echo "GO: all equal"; else echo "GO: FAILED"; exit 1; fi
