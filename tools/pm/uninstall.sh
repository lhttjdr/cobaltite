#!/usr/bin/env bash
# uninstall.sh [--service]: the way back from install.sh, while the files of the ledger still rule.
#   --service   ends only the service. pool-run.sh chooses by itself then, and the reporter goes on measuring and tidying.
#   without it  also the reporter; the pool-watch.sh of before, which measures and tidies, is put back and started.
# It ends no run and no machine, and deletes nothing: programs, units (disabled), databases, report files and `reserved` stay.
set -euo pipefail
only=; case ${1:-} in --service) only=1 ;; "") ;; *) sed -n '2,5p' "$0" >&2; exit 2 ;; esac
home=$HOME/.cobaltite watch=$HOME/.cobaltite/pool-watch.sh
# After the switch the ledger is an export of the service: ending it would stop all work.
mode=$(python3 -I - "$home/pm/pm.db" <<'PY'
import os, sqlite3, sys
if os.path.exists(sys.argv[1]):
    row = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True).execute("SELECT text FROM setting WHERE name = 'mode' ORDER BY version DESC LIMIT 1").fetchone()
    print(row[0] if row else "")
PY
)
[ "$mode" != service ] || { echo "uninstall: the service rules the ledger: switch back first (DESIGN.md, 11.8). Nothing was done." >&2; exit 1; }
if [ -z "$only" ] && grep -qs "It only tells" "$watch" && [ ! -e "$watch.before-pm" ]; then
  echo "uninstall: $watch.before-pm is not there: nobody would measure the machines. Nothing was done." >&2; exit 1
fi
away() { # <unit>: ended, and not begun again
  systemctl --user disable --now "$1" 2>/dev/null || true
  ! systemctl --user is-active --quiet "$1" || { echo "uninstall: $1 still runs" >&2; exit 1; }
}
away pm-server
if [ -n "$only" ]; then echo "the service is ended; the reporter goes on"; exit 0; fi
away pm-pool-report
if [ -e "$watch.before-pm" ]; then
  # A new file, never written over the one which bash reads; and only one of them runs.
  pkill -f "^bash $watch( |\$)" || true
  cp -p "$watch.before-pm" "$watch.new"; mv "$watch.new" "$watch"
  mkdir -p "$home/logs"
  setsid nohup bash "$watch" 45 >> "$home/logs/pool-watch.log" 2>&1 < /dev/null &
fi
echo "the service and the reporter are ended; pool-watch.sh measures and tidies again"
