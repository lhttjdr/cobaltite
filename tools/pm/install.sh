#!/usr/bin/env bash
# install.sh: builds the programs of the PM service and puts them into ~/.cobaltite/pm/bin, and its units beside the others of this
# user. A program in use is replaced by a new file, never written over.
# The first time it starts nothing; the last lines say how. Where pm-server runs, it goes over to the new one, in this order: the token
# counts, the server, and when that answers the reporter of the machines, whose words an old server refuses. When the new server does
# not answer within a minute, programs, units and databases are put back and the old one is started; it ends with 1.
# What it takes the place of stays in ~/.cobaltite/pm/before-install until the next time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd) bin=$HOME/.cobaltite/pm/bin units=${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user
mkdir -p "$bin" "$units"
mkdir -p -m 700 "$HOME/.cobaltite/pm/reports" # where the hook writes the reports of the agents
target=${CARGO_TARGET_DIR:-$HOME/.cobaltite/pm/target}
(cd "$here" && CARGO_TARGET_DIR=$target nice -n 10 mise exec -- cargo build --locked --release -j 2 -p pm-server -p pm-cli)
home=$HOME/.cobaltite/pm before=$HOME/.cobaltite/pm/before-install own=(pm-compare.service pm-compare.timer pm-pool-report.service pm-server.service)
databases=(pm.db pm.db-wal pm.db-shm machines.db machines.db-wal machines.db-shm pm-steps.db)
is_up() { systemctl --user show --property ActiveState --value "$1" 2>/dev/null | grep -qE '^(active|activating|reloading)$'; }
goes_on=; if is_up pm-server; then goes_on=1; fi
if [ -n "$goes_on" ]; then
  rm -rf "$before.new"; mkdir -p "$before.new/bin" "$before.new/units" "$before.new/databases"
  for program in pm pm-server; do cp -p "$bin/$program" "$before.new/bin/"; done
  for unit in "${own[@]}"; do [ ! -e "$units/$unit" ] || cp -p "$units/$unit" "$before.new/units/"; done
  # The first look at all sessions takes its time, and the service asks for it only later.
  nice -n 10 python3 -I "$here/recorders/usage.py" || echo "install: usage.py failed: the token counts are not up to date. Going on." >&2
fi
for program in pm pm-server; do install -m 755 "$target/release/$program" "$bin/$program.new"; mv "$bin/$program.new" "$bin/$program"; done
for unit in "$here"/units/*; do install -m 644 "$unit" "$units/$(basename "$unit").new"; mv "$units/$(basename "$unit").new" "$units/$(basename "$unit")"; done
systemctl --user daemon-reload
# The one which measures, for the way back (uninstall.sh). Not when the one which only tells stands there already.
watch=$HOME/.cobaltite/pool-watch.sh
if [ -e "$watch" ] && ! grep -q "It only tells" "$watch"; then cp -p "$watch" "$watch.before-pm.new"; mv "$watch.before-pm.new" "$watch.before-pm"; fi
echo "installed in $bin: $("$bin/pm" --version), $(git -C "$here" rev-parse --short HEAD)"
if [ -z "$goes_on" ]; then
  echo "first time: systemctl --user enable --now pm-server pm-pool-report pm-compare.timer    later: this script does it"
  echo "the way back: $here/uninstall.sh"; exit 0
fi
put_back() {
  echo "install: the new pm-server does not answer: the one of before is put back. Its last words: journalctl --user -u pm-server" >&2
  systemctl --user stop pm-server || true
  # What the new one made is kept to be looked at.
  rm -rf "$home/failed-install"; mkdir "$home/failed-install"
  for file in "${databases[@]}"; do [ ! -e "$home/$file" ] || mv "$home/$file" "$home/failed-install/"; done
  for file in "$before/databases"/*; do [ ! -e "$file" ] || cp -p "$file" "$home/"; done
  for program in pm pm-server; do cp -p "$before/bin/$program" "$bin/$program.new"; mv "$bin/$program.new" "$bin/$program"; done
  for unit in "${own[@]}"; do if [ -e "$before/units/$unit" ]; then cp -p "$before/units/$unit" "$units/"; fi; done
  systemctl --user daemon-reload
  systemctl --user start pm-server
  if answers; then echo "install: the one of before answers again; what the new one made is in $home/failed-install" >&2
  else echo "install: the one of before does not answer either: look at it by hand" >&2; fi
  exit 1
}
answers() { # within a minute
  local until=$((SECONDS + ${PM_INSTALL_WAIT:-60}))
  while :; do
    if timeout 5 "$bin/pm" --patience 2 wake > /dev/null 2>&1; then return 0; fi
    [ "$SECONDS" -lt "$until" ] || return 1
    sleep 1
  done
}
# Only of a server which has ended is the copy of its databases whole.
systemctl --user stop pm-server
for file in "${databases[@]}"; do [ ! -e "$home/$file" ] || cp -p "$home/$file" "$before.new/databases/"; done
rm -rf "$before"; mv "$before.new" "$before"
steps=; [ -e "$home/pm-steps.db" ] && steps=1
# It comes back when the ledger is taken up, which takes most of a minute the first time.
systemctl --user start pm-server || put_back
answers || put_back
if is_up pm-pool-report; then systemctl --user restart pm-pool-report; fi
echo "pm-server answers, and pm-pool-report was started again after it"
if [ -z "$steps" ] && [ -e "$home/pm-steps.db" ]; then echo "the database of before is $home/pm-steps.db; runs and tokens are void: pm hello pm"; fi
echo "the way back: $here/uninstall.sh"
