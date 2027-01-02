#!/usr/bin/env bash
# uninstall.sh [--service]: the way back from install.sh, while the files of the ledger still rule.
#   --service   ends only the service. pool-run.sh chooses by itself then, and the reporter goes on measuring and tidying.
#   without it  also the reporter; the pool-watch.sh of before, which measures and tidies, is put back and started.
# PM_SUFFIX=-try: that of a rehearsal (install.sh), with its own units and ~/.cobaltite-try.
# It ends no run and no machine, and deletes nothing: programs, units (disabled), databases, report files and `reserved` stay.
set -euo pipefail
only=; case ${1:-} in --service) only=1 ;; "") ;; *) sed -n '2,6p' "$0" >&2; exit 2 ;; esac
suffix=${PM_SUFFIX:-}
[[ $suffix =~ ^(-[a-z0-9]+)?$ ]] || { echo "uninstall: PM_SUFFIX is - and small letters, such as -try" >&2; exit 2; }
home=$HOME/.cobaltite$suffix server_unit=pm$suffix-server reporter=pm$suffix-pool-report
units=${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user
watch=$home/pool-watch.sh
state() { # <unit>: active, inactive, failed ...; fails when the systemd of this user does not answer, which says nothing of the unit
  systemctl --user show --property ActiveState --value "$1" 2>/dev/null | grep .
}
if ! server=$(state "$server_unit"); then
  echo "uninstall: the systemd of this user does not answer (systemctl --user; is XDG_RUNTIME_DIR set?). Nothing was done." >&2; exit 1
fi
# After the switch the ledger is an export of the service: ending it would stop all work.
mode=$(python3 -I - "$home/pm/pm.db" 2>&1 <<'PY'
import os, sqlite3, sys
if os.path.exists(sys.argv[1]):
    try:
        row = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True).execute("SELECT text FROM setting WHERE name = 'mode' ORDER BY version DESC LIMIT 1").fetchone()
    except sqlite3.Error as error:
        sys.exit(f"{sys.argv[1]} cannot be read ({error}): it is not known whether the files of the ledger rule")
    print(row[0] if row else "")
PY
) || {
  # A broken database is a reason to go back. The service alone can always be ended; once it is, there is nothing left to protect.
  echo "uninstall: $mode." >&2
  if [ -z "$only" ] && [ "$server" != inactive ] && [ "$server" != failed ]; then
    echo "Nothing was done. First: $0 --service, then $0. If the service ruled, the files of the ledger are its last export (DESIGN.md, 11.8)." >&2; exit 1
  fi
  mode=
}
[ "$mode" != service ] || { echo "uninstall: the service rules the ledger: switch back first (DESIGN.md, 11.8). Nothing was done." >&2; exit 1; }
if [ -z "$only" ] && grep -qs "It only tells" "$watch" && [ ! -e "$watch.before-pm" ]; then
  echo "uninstall: $watch.before-pm is not there: nobody would measure the machines. Nothing was done." >&2; exit 1
fi
away() { # <unit>: ended, and not begun again
  local now
  systemctl --user disable --now "$1" 2>/dev/null || true
  now=$(state "$1") || { echo "uninstall: the systemd of this user does not answer any more: whether $1 runs is not known" >&2; exit 1; }
  case $now in inactive|failed) ;; *) echo "uninstall: $1 still runs ($now)" >&2; exit 1 ;; esac
}
away "$server_unit"
if [ -n "$only" ]; then echo "the service is ended; the reporter goes on"; exit 0; fi
away "$reporter"
if [ -e "$watch.before-pm" ]; then
  # A new file, never written over the one which bash reads; and only one of them runs.
  pkill -f "^bash $watch( |\$)" || true
  cp -p "$watch.before-pm" "$watch.new"; mv "$watch.new" "$watch"
  mkdir -p "$home/logs"
  setsid nohup bash "$watch" 45 >> "$home/logs/pool-watch.log" 2>&1 < /dev/null &
fi
if [ -n "$suffix" ]; then echo "the service and the reporter of the rehearsal are ended"; exit 0; fi
# Left from the comparison with the files before the switch; no longer run by anything.
leftover=; for unit in pm-compare.service pm-compare.timer; do
  if [ -e "$units/$unit" ]; then rm -f "$units/$unit"; leftover=1; fi
done
[ -z "$leftover" ] || systemctl --user daemon-reload
echo "the service and the reporter are ended; pool-watch.sh measures and tidies again"
