#!/usr/bin/env bash
# install.sh: builds the programs of the PM service and puts them into ~/.cobaltite/pm/bin, and its units beside the others of this
# user. A program in use is replaced by a new file, never written over.
# The first time it starts nothing; the last lines say how. Where pm-server runs, it goes over to the new one, in this order: the token
# counts, the server, and when that answers the reporter of the machines, whose words an old server refuses. When the new server does
# not answer within a minute, or answers without the issues of before, programs, units and databases are put back and the old one is
# started; it ends with 1.
# What it takes the place of stays in ~/.cobaltite/pm/before-install until the next time.
#
# PM_SUFFIX=-try PM_PORT=8798 install.sh: the same as a rehearsal beside the service in use: the units pm-try-server and
# pm-try-pool-report, everything of theirs in ~/.cobaltite-try, that port. Before it, by hand: ~/.cobaltite-try/repository, a checkout with
# a copy of the ledger, whose `main` has the files of the new version; and ~/.cobaltite-try/ec2/pool.sh, which only pretends. The reporter
# of the rehearsal asks that one and no other, so it sees no machine.
set -euo pipefail
suffix=${PM_SUFFIX:-} port=${PM_PORT:-8766} here=$(cd "$(dirname "$0")" && pwd)
[[ $suffix =~ ^(-[a-z0-9]+)?$ ]] || { echo "install: PM_SUFFIX is - and small letters, such as -try" >&2; exit 2; }
if [ -n "$suffix" ] && [ "$port" = 8766 ]; then echo "install: a rehearsal has a port of its own: PM_PORT=8798" >&2; exit 2; fi
if [ -z "$suffix" ] && [ "$port" != 8766 ]; then echo "install: PM_PORT is only for a rehearsal (PM_SUFFIX)" >&2; exit 2; fi
root=$HOME/.cobaltite$suffix units=${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user
home=$root/pm bin=$root/pm/bin before=$root/pm/before-install server=pm$suffix-server reporter=pm$suffix-pool-report
if [ -n "$suffix" ]; then
  for needed in "$root/repository/.claude/ledger" "$root/ec2/pool.sh"; do
    [ -e "$needed" ] || { echo "install: the rehearsal needs $needed (see the head of this script)" >&2; exit 2; }
  done
fi
# The server takes types, roles and workflow from `main` and refuses those of another version: a minute without it, for nothing.
repository=$HOME/Workspaces/koopa-rs; [ -z "$suffix" ] || repository=$root/repository
if git -C "$repository" rev-parse --verify --quiet main > /dev/null 2>&1; then
  for path in "$here"/roles.toml "$here"/workflow.toml "$here"/templates/*.toml; do
    file=${path#"$here/"}
    git -C "$repository" show "main:tools/pm/$file" 2> /dev/null | cmp -s - "$path" || {
      echo "install: $file of this version is not that of main in $repository: merge first, and install from there. Nothing was done." >&2; exit 1; }
  done
fi
mkdir -p "$bin" "$units"
target=${CARGO_TARGET_DIR:-$home/target}
(cd "$here" && CARGO_TARGET_DIR=$target nice -n 10 mise exec -- cargo build --locked --release -j 2 -p pm-server -p pm-cli)
own=("$reporter.service" "$server.service")
[ -n "$suffix" ] || own+=(pm-compare.service pm-compare.timer)
databases=(pm.db pm.db-wal pm.db-shm machines.db machines.db-wal machines.db-shm pm-steps.db pm-steps.db-wal pm-steps.db-shm)
is_up() { systemctl --user show --property ActiveState --value "$1" 2>/dev/null | grep -qE '^(active|activating|reloading)$'; }
unit() { # <name>: its text, for a rehearsal with folders and port of its own
  local text; text=$(cat "$here/units/${1/#pm$suffix-/pm-}")
  if [ -n "$suffix" ]; then
    local own_folders="--db $home/pm.db --repository $root/repository --pool $root --spool $home/spool"
    text=$(sed -e "s|^\(ExecStartPre=-\)%h/.cobaltite/pm/bin/pm-server mirror\$|\1$bin/pm-server mirror $own_folders|" \
      -e "s|^\(ExecStart=\)%h/.cobaltite/pm/bin/pm-server\$|\1$bin/pm-server $own_folders --port $port|" \
      -e "s|^\(ExecStart=.*\)%h/Workspaces/koopa-rs/tools/pm/recorders/pool_report.py\$|Environment=COBALTITE_HOME=$root\n\1$here/recorders/pool_report.py --server 127.0.0.1:$port|" \
      -e '/^#/d' -e "s|^Description=|&Rehearsal: |" <<< "$text")
    # A word which was not replaced would lead to the service in use.
    if grep -E '%h/(\.cobaltite|Workspaces)/|8766' <<< "$text" >&2; then echo "install: this line of $1 is of the service in use" >&2; return 1; fi
  fi
  printf '%s\n' "$text"
}
# All that can go wrong with them goes wrong here, before anything is replaced.
rm -rf "$home/units.new"; mkdir "$home/units.new"
for name in "${own[@]}"; do unit "$name" > "$home/units.new/$name"; done
put_back() { # <why>
  echo "install: the new pm-server $1: the one of before is put back. Its last words: journalctl --user -u $server" >&2
  # All of it, whatever fails on the way, and nobody ends it in the middle.
  set +e; trap - EXIT; trap '' INT TERM HUP
  systemctl --user stop "$server"
  # Without the copy the new one was never started: the databases are as they were.
  if [ -d "$before/databases" ]; then
    # What the new one made is kept to be looked at.
    rm -rf "$home/failed-install"; mkdir "$home/failed-install"
    for file in "${databases[@]}"; do [ ! -e "$home/$file" ] || mv "$home/$file" "$home/failed-install/"; done
    for file in "$before/databases"/*; do [ ! -e "$file" ] || cp -p "$file" "$home/"; done
  fi
  for program in pm pm-server; do cp -p "$before/bin/$program" "$bin/$program.new"; mv "$bin/$program.new" "$bin/$program"; done
  for unit in "${own[@]}"; do if [ -e "$before/units/$unit" ]; then cp -p "$before/units/$unit" "$units/"; fi; done
  systemctl --user daemon-reload
  systemctl --user start "$server"
  if answers; then echo "install: the one of before answers again; what the new one made, if it began, is in $home/failed-install" >&2
  else echo "install: the one of before does not answer either: look at it by hand" >&2; fi
  exit 1
}
answers() { # within a minute
  local until=$((SECONDS + ${PM_INSTALL_WAIT:-60}))
  while :; do
    if timeout 5 "$bin/pm" --server "127.0.0.1:$port" --patience 2 wake > /dev/null 2>&1; then return 0; fi
    [ "$SECONDS" -lt "$until" ] || return 1
    sleep 1
  done
}
issues() { # <database>: how many it has. In the form of before they are called tasks; those numbers stay the same.
  python3 -I - "$1" <<'PY'
import sqlite3, sys
sql = "SELECT count(*) FROM item WHERE id GLOB 'T[0-9]*' AND id NOT GLOB '*[-.]*'"
print(sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True).execute(sql).fetchone()[0])
PY
}
filled() { # a server which could not take up the ledger answers as well, with an empty board
  local now had
  now=$(issues "$home/pm.db") || return 1
  had=$(issues "$before/databases/pm.db" 2> /dev/null) || had=1
  [ "$now" -ge "$had" ] || { echo "install: the new database has $now issues, the one of before $had" >&2; return 1; }
}
goes_on=; if is_up "$server"; then goes_on=1; fi
if [ -n "$goes_on" ]; then
  rm -rf "$before.new"; mkdir -p "$before.new/bin" "$before.new/units"
  for program in pm pm-server; do cp -p "$bin/$program" "$before.new/bin/"; done
  for unit in "${own[@]}"; do [ ! -e "$units/$unit" ] || cp -p "$units/$unit" "$before.new/units/"; done
  # The first look at all sessions takes its time, and the service asks for it only later.
  nice -n 10 python3 -I "$here/recorders/usage.py" "$HOME/.claude/projects" "$home/usage" || echo "install: usage.py failed: the token counts are not up to date. Going on." >&2
  rm -rf "$before"; mv "$before.new" "$before"
  # From here on whatever ends this script puts back what was there.
  trap 'put_back "was not put in place whole"' EXIT
  trap 'exit 130' INT; trap 'exit 143' TERM HUP
fi
for program in pm pm-server; do install -m 755 "$target/release/$program" "$bin/$program.new"; mv "$bin/$program.new" "$bin/$program"; done
for name in "${own[@]}"; do install -m 644 "$home/units.new/$name" "$units/$name.new"; mv "$units/$name.new" "$units/$name"; done
systemctl --user daemon-reload
# The one which measures, for the way back (uninstall.sh). Not when the one which only tells stands there already.
watch=$root/pool-watch.sh
if [ -e "$watch" ] && ! grep -q "It only tells" "$watch"; then cp -p "$watch" "$watch.before-pm.new"; mv "$watch.before-pm.new" "$watch.before-pm"; fi
echo "installed in $bin: $("$bin/pm" --version), $(git -C "$here" rev-parse --short HEAD)"
if [ -z "$goes_on" ]; then
  timer=pm-compare.timer; [ -z "$suffix" ] || timer=
  echo "first time: systemctl --user enable --now $server $reporter $timer    later: this script does it"
  echo "the way back: $here/uninstall.sh"; exit 0
fi
# Only of a server which has ended is the copy of its databases whole.
systemctl --user stop "$server"
mkdir "$before/databases.new"
for file in "${databases[@]}"; do [ ! -e "$home/$file" ] || cp -p "$home/$file" "$before/databases.new/"; done
mv "$before/databases.new" "$before/databases"
steps=; [ -e "$home/pm-steps.db" ] && steps=1
# It comes back when the ledger is taken up, which takes most of a minute the first time.
systemctl --user start "$server" || put_back "does not start"
answers || put_back "does not answer"
filled || put_back "could not take up the ledger"
trap - EXIT INT TERM HUP
if is_up "$reporter"; then systemctl --user restart "$reporter"; fi
echo "$server answers, and $reporter was started again after it"
if [ -z "$steps" ] && [ -e "$home/pm-steps.db" ]; then echo "the database of before is $home/pm-steps.db; runs and tokens are void: pm hello pm"; fi
echo "the way back: $here/uninstall.sh"
