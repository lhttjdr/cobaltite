#!/usr/bin/env bash
# go.sh [ids]: runs the integration cases of B314 (516 to 537) in the root of the worktree which has this folder as it314/.
# Ends with 1 for any failed check. The tree-level and quick tool checks run here; beside314.sh runs the suites and lanes.
set -euo pipefail
bad=0
python3 -B it314/cases314.py "$@" || bad=1
if [ $bad = 0 ]; then echo "GO: all equal"; else echo "GO: FAILED"; exit 1; fi
