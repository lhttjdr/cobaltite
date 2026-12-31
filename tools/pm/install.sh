#!/usr/bin/env bash
# install.sh: builds the programs of the PM service and puts them into ~/.cobaltite/pm/bin, and its units beside the others of this
# user. It starts and restarts nothing; the last lines say how. A program in use is replaced by a new file, never written over.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd) bin=$HOME/.cobaltite/pm/bin units=${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user
mkdir -p "$bin" "$units"
target=${CARGO_TARGET_DIR:-$HOME/.cobaltite/pm/target}
(cd "$here" && CARGO_TARGET_DIR=$target nice -n 10 mise exec -- cargo build --locked --release -j 2 -p pm-server -p pm-cli)
for program in pm pm-server; do install -m 755 "$target/release/$program" "$bin/$program.new"; mv "$bin/$program.new" "$bin/$program"; done
for unit in "$here"/units/*; do install -m 644 "$unit" "$units/$(basename "$unit").new"; mv "$units/$(basename "$unit").new" "$units/$(basename "$unit")"; done
systemctl --user daemon-reload
# The one which measures, for the way back (uninstall.sh). Not when the one which only tells stands there already.
watch=$HOME/.cobaltite/pool-watch.sh
if [ -e "$watch" ] && ! grep -q "It only tells" "$watch"; then cp -p "$watch" "$watch.before-pm.new"; mv "$watch.before-pm.new" "$watch.before-pm"; fi
echo "installed in $bin: $("$bin/pm" --version), $(git -C "$here" rev-parse --short HEAD)"
echo "first time: systemctl --user enable --now pm-server pm-pool-report pm-compare.timer    later: systemctl --user restart pm-server"
echo "the way back: $here/uninstall.sh"
