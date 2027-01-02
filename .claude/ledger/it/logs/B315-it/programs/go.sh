#!/usr/bin/env bash
# go.sh [ids]: runs the integration cases of B315 (544 to 569) in the root of the worktree which has this folder as it315/.
# Ends with 1 for any failed check. The suites and lanes (ODBC, ArcadeDB, frozen DB, tools/pm, web, docs tests) run in beside315.sh.
set -euo pipefail
bad=0
python3 -B it315/cases315.py "$@" || bad=1
if [ $bad = 0 ]; then echo "GO: all equal"; else echo "GO: FAILED"; exit 1; fi
