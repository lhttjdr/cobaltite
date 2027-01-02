#!/usr/bin/env bash
# install.sh: builds the programs of the PM service and puts them into ~/.cobaltite/pm/bin, and its units beside the others of this
# user. A program in use is replaced by a new file, never written over.
# The first time it starts nothing; the last lines say how. Where pm-server runs, it goes over to the new one, in this order: the token
# counts, the server, and when that answers the reporter of the machines, whose words an old server refuses. When the new server does
# not answer within a minute, or answers without the issues of before, or when this script is ended in the middle, programs, units and
# databases are put back and the old one is started; it ends with 1.
# After a `kill -9` or a loss of power the next start of this script looks first what became of it: a new server which answers with all
# issues is in use, and stays; else what was there before is put back. When it does not answer and somebody has entered something since, it
# asks: PM_PUT_BACK=yes install.sh puts back all the same, and what was entered stands in failed-install.
# What it takes the place of stays in ~/.cobaltite/pm/before-install until the next time.
#
# PM_SUFFIX=-try PM_PORT=8798 install.sh: the same as a rehearsal beside the service in use: the units pm-try-server and
# pm-try-pool-report, everything of theirs in ~/.cobaltite-try, that port. Before it, by hand: ~/.cobaltite-try/repository, a checkout with
# a copy of the ledger, whose `main` has the files of the new version; and ~/.cobaltite-try/ec2/pool.sh, which only pretends. The reporter
# of the rehearsal asks that one and no other, so it sees no machine.
set -euo pipefail
suffix=${PM_SUFFIX:-} port=${PM_PORT:-8766} here=$(cd "$(dirname "$0")" && pwd)
[[ $suffix =~ ^(-[a-z0-9]+)?$ ]] || { echo "install: PM_SUFFIX is - and small letters, such as -try" >&2; exit 2; }
[[ $port =~ ^[0-9]+$ ]] || { echo "install: PM_PORT is a number" >&2; exit 2; }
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
state() { # <unit>: active, inactive, failed ...; fails when the systemd of this user does not answer, which says nothing of the unit
  systemctl --user show --property ActiveState --value "$1" 2>/dev/null | grep .
}
state "$server" > /dev/null || {
  echo "install: the systemd of this user does not answer (systemctl --user; is XDG_RUNTIME_DIR set?). Nothing was done." >&2; exit 1; }
mkdir -p "$home"
install -d -m 700 "$home/chat"
# Two at once would take each other's programs for the old ones. What is started below does not hold it.
exec 9> "$home/install.lock"
flock -n 9 || { echo "install: another install.sh is at work. Nothing was done." >&2; exit 1; }
mkdir -p "$bin" "$units"
mkdir -p -m 700 "$home/reports" # where the hook writes the reports of the agents
# Left from the comparison with the files before the switch; no longer run by anything.
leftover=; for unit in pm-compare.service pm-compare.timer; do
  if [ -z "$suffix" ] && [ -e "$units/$unit" ]; then rm -f "$units/$unit"; leftover=1; fi
done
[ -z "$leftover" ] || systemctl --user daemon-reload
target=${CARGO_TARGET_DIR:-$home/target}
own=("$reporter.service" "$server.service")
databases=(pm.db pm.db-wal pm.db-shm machines.db machines.db-wal machines.db-shm pm-steps.db pm-steps.db-wal pm-steps.db-shm)
is_up() { [[ $(state "$1") =~ ^(active|activating|reloading)$ ]]; }
say() { echo "$@" 2> /dev/null || true; } # whoever read it may be gone
unit() { # <name>: its text, for a rehearsal with folders and port of its own
  local text; text=$(cat "$here/units/${1/#pm$suffix-/pm-}")
  if [ -n "$suffix" ]; then
    local own_folders="--db $home/pm.db --repository $root/repository --pool $root --spool $home/spool --chat $home/chat"
    text=$(sed -e "s|^\(ExecStartPre=-\)%h/.cobaltite/pm/bin/pm-server mirror\$|\1$bin/pm-server mirror $own_folders|" \
      -e "s|^\(ExecStart=\)%h/.cobaltite/pm/bin/pm-server\$|\1$bin/pm-server $own_folders --port $port|" \
      -e "s|^\(ExecStart=.*\)%h/Workspaces/koopa-rs/tools/pm/recorders/pool_report.py\$|Environment=COBALTITE_HOME=$root\n\1$here/recorders/pool_report.py --server 127.0.0.1:$port|" \
      -e '/^#/d' -e "s|^Description=|&Rehearsal: |" <<< "$text")
    # A word which was not replaced would lead to the service in use.
    if grep -E '%h/(\.cobaltite|Workspaces)/|8766' <<< "$text" >&2; then echo "install: this line of $1 is of the service in use" >&2; return 1; fi
  fi
  # What was added to the one in use stays: `--copy-command` with the right to copy.
  local now="$units/$1" option more=
  if [ "$1" = "$server.service" ] && [ -e "$now" ]; then
    for option in '--copy-command ("[^"]*"|[^ ]+)'; do
      if [[ $(grep '^ExecStart=' "$now") =~ (\ $option)(\ |$) ]]; then more+=${BASH_REMATCH[1]}; fi
    done
    text=$(awk -v more="$more" '/^ExecStart=/ { $0 = $0 more } { print }' <<< "$text")
  fi
  printf '%s\n' "$text"
}
restore() { # what was there before, from any point on; again when this was ended in the middle. It needs no space on the disk: it only renames
  local file program unit
  systemctl --user stop "$server"
  # Without a whole copy the new one was never started: the databases are as they were.
  if [ -d "$before/databases" ]; then
    # What the new one made is kept to be looked at.
    rm -rf "$home/failed-install"; mkdir "$home/failed-install"
    for file in "${databases[@]}"; do [ ! -e "$home/$file" ] || mv -f "$home/$file" "$home/failed-install/" || rm -f "$home/$file"; done
    mv "$before/databases" "$before/databases.back"
  fi
  for file in "$before/databases.back"/*; do [ ! -e "$file" ] || mv -f "$file" "$home/"; done
  for program in pm pm-server; do [ ! -e "$before/bin/$program" ] || mv -f "$before/bin/$program" "$bin/$program"; done
  for unit in "${own[@]}"; do [ ! -e "$before/units/$unit" ] || mv -f "$before/units/$unit" "$units/$unit"; done
  systemctl --user daemon-reload
  systemctl --user start "$server"
  if answers; then rm -rf "$before/going" "$before/databases.back"; return 0; fi
  return 1
}
put_back() { # <why>
  # All of it, whatever fails on the way, also when nobody reads this any more; and nobody ends it in the middle.
  set +e; trap - EXIT; trap '' INT TERM HUP PIPE
  say "install: the new pm-server $1: the one of before is put back. Its last words: journalctl --user -u $server" >&2
  if restore; then say "install: the one of before answers again; what the new one made, if it began, is in $home/failed-install" >&2
  else say "install: the one of before does not answer either: look at it by hand; what is not back yet is in $before" >&2; fi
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
space() { # is there room for the copies and for what the new one makes?
  local files=("$bin/pm" "$bin/pm-server") file need free
  for file in "${databases[@]}"; do [ ! -e "$home/$file" ] || files+=("$home/$file" "$home/$file"); done
  need=$(($(du -ck "${files[@]}" "${files[@]}" | tail -1 | cut -f1) / 1024 + 200))
  free=$(($(df --output=avail -k "$home" | tail -1) / 1024))
  [ "$free" -ge "$need" ] || { echo "install: $free MB are free on the disk of $home, and it needs $need. Nothing was changed." >&2; return 1; }
}
entered() { # was anything entered into the database since the copy, not by the service itself?
  python3 -I - "$home/pm.db" "$(stat -c %Y "$before/databases")" <<'PY'
import sqlite3, sys
sql = "SELECT count(*) FROM change WHERE at > ? AND user NOT IN ('server', 'pool')"
sys.exit(sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True).execute(sql, [int(sys.argv[2])]).fetchone()[0] == 0)
PY
}
if [ -e "$before/going" ]; then
  echo "install: the last install.sh was killed on its way" >&2
  # With a whole copy the new one may have been started, and be in use since.
  if [ -d "$before/databases" ] && { is_up "$server" || systemctl --user start "$server"; } && answers && filled; then
    rm "$before/going"
    echo "install: the server answers and has all issues: it stays, and nothing is put back" >&2
    if is_up "$reporter"; then systemctl --user restart "$reporter"; fi
  elif [ -d "$before/databases" ] && [ "${PM_PUT_BACK:-}" != yes ] && entered 2> /dev/null; then
    echo "install: its new version does not answer, and something was entered since. Look at journalctl --user -u $server; PM_PUT_BACK=yes $0 puts back what was there before (then what was entered stands only in $home/failed-install). Nothing was done." >&2
    exit 1
  else
    echo "install: first what was there before is put back" >&2
    (set +e; restore) || { echo "install: the one of before does not answer: look at it by hand; what is not back yet is in $before" >&2; exit 1; }
  fi
fi
(cd "$here" && CARGO_TARGET_DIR=$target nice -n 10 mise exec -- cargo build --locked --release -j 2 -p pm-server -p pm-cli) 9>&-
# All that can go wrong with them goes wrong here, before anything is replaced.
rm -rf "$home/units.new"; mkdir "$home/units.new"
for name in "${own[@]}"; do unit "$name" > "$home/units.new/$name"; done
# The one which measures, for the way back (uninstall.sh). Not when the one which only tells stands there already.
watch=$root/pool-watch.sh
if [ -e "$watch" ] && ! grep -q "It only tells" "$watch"; then cp -p "$watch" "$watch.before-pm.new"; mv "$watch.before-pm.new" "$watch.before-pm"; fi
goes_on=; if is_up "$server"; then goes_on=1; fi
if [ -n "$goes_on" ]; then
  space
  rm -rf "$before.new"; mkdir -p "$before.new/bin" "$before.new/units"
  for program in pm pm-server; do cp -p "$bin/$program" "$before.new/bin/"; done
  for unit in "${own[@]}"; do [ ! -e "$units/$unit" ] || cp -p "$units/$unit" "$before.new/units/"; done
  # The first look at all sessions takes its time, and the service asks for it only later.
  nice -n 10 python3 -I "$here/recorders/usage.py" "$HOME/.claude/projects" "$home/usage" 9>&- || echo "install: usage.py failed: the token counts are not up to date. Going on." >&2
  touch "$before.new/going"
  rm -rf "$before"; mv "$before.new" "$before"
  # From here on whatever ends this script puts back what was there.
  trap 'put_back "was not put in place whole"' EXIT
  trap 'exit 130' INT; trap 'exit 143' TERM HUP; trap '' PIPE
  # Only of a server which has ended is the copy of its databases whole.
  systemctl --user stop "$server"
  mkdir "$before/databases.new"
  for file in "${databases[@]}"; do [ ! -e "$home/$file" ] || cp -p "$home/$file" "$before/databases.new/"; done
  mv "$before/databases.new" "$before/databases"
fi
for program in pm pm-server; do install -m 755 "$target/release/$program" "$bin/$program.new"; mv "$bin/$program.new" "$bin/$program"; done
for name in "${own[@]}"; do install -m 644 "$home/units.new/$name" "$units/$name.new"; mv "$units/$name.new" "$units/$name"; done
systemctl --user daemon-reload
say "installed in $bin: $("$bin/pm" --version), $(git -C "$here" rev-parse --short HEAD)"
if [ -z "$goes_on" ]; then
  say "first time: systemctl --user enable --now $server $reporter    later: this script does it"
  say "the way back: $here/uninstall.sh"; exit 0
fi
steps=; [ -e "$home/pm-steps.db" ] && steps=1
# It comes back when the ledger is taken up, which takes most of a minute the first time.
systemctl --user start "$server" || put_back "does not start"
answers || put_back "does not answer"
filled || put_back "could not take up the ledger"
rm "$before/going"
trap - EXIT INT TERM HUP
if is_up "$reporter"; then systemctl --user restart "$reporter"; fi
say "$server answers, and $reporter was started again after it"
if [ -z "$steps" ] && [ -e "$home/pm-steps.db" ]; then say "the database of before is $home/pm-steps.db; runs and tokens are void: pm hello pm"; fi
say "the way back: $here/uninstall.sh"
