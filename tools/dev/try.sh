#!/usr/bin/env bash
# try.sh <program.cbl> [other files, options of cobaltite, as --dialect MF --format FREE]
#
# Runs a program with `run` and in Java on the development machine and shows both, with their status. The classes of the Java runtime are
# compiled once for each cobaltite and shared; compiling them for each trial (CobolSql.java) kept the machine busy. TRY_COBALTITE names
# another executable; the default is target/debug/cobaltite of the main checkout: look how old it is.
set -uo pipefail
[ $# -ge 1 ] || { sed -n '2,6p' "$0" | cut -c3-; exit 2; }
here=$(cd "$(dirname "$0")/../.." && pwd); c=${TRY_COBALTITE:-/home/demo/Workspaces/koopa-rs/target/debug/cobaltite}
program=$(realpath "$1"); shift
key=$(stat -c '%Y-%s' "$c"); kit=$HOME/.cobaltite/java-runtime/$key; work=$(mktemp -d "$HOME/.cobaltite/try.XXXXXX"); trap 'rm -rf "$work"' EXIT
J=(nice -n 10 mise exec --)
cd "$(dirname "$program")" || exit 2
echo "== run"; "$c" run "$program" "$@" < /dev/null; echo "-- status $?"
echo "== java"; "$c" java "$program" "$@" -o "$work" < /dev/null || { echo "-- java refuses, status $?"; exit 0; }
runtime=(); own=()
for f in "$work"/*.java; do
  b=$(basename "$f"); if [ -e "$here/crates/cobaltite-java/src/$b" ]; then runtime+=("$f"); else own+=("$f"); fi
done
(
  flock 9
  if [ ! -e "$kit/done" ]; then mkdir -p "$kit"; fi
  # Which classes of the runtime come with a program depends on the program: each is compiled once.
  new=(); for f in "${runtime[@]}"; do [ -e "$kit/src/$(basename "$f")" ] || new+=("$f"); done
  if [ ${#new[@]} != 0 ]; then
    mkdir -p "$kit/src"; cp "${new[@]}" "$kit/src/"
    cd "$here" && "${J[@]}" javac -nowarn -encoding UTF-8 -d "$kit" "$kit"/src/*.java || rm -rf "$kit"
  fi
) 9> "$HOME/.cobaltite/java-runtime.lock"
(cd "$here" && "${J[@]}" javac -nowarn -encoding UTF-8 -implicit:none -cp "$kit" -d "$work" "${own[@]}") || exit 1
# With several files the first program of <program.cbl> is main, as with `run`.
id=$(grep -ioE 'PROGRAM-ID\. *"?[A-Za-z0-9_-]+' "$program" | head -1 | sed -E 's/.*[ ."]//' | tr -d '_-' | tr a-z A-Z)
mains=$(grep -l 'public static void main(' "${own[@]}"); main=$(for f in $mains; do [ "$(basename "$f" .java | tr -d '_-' | tr a-z A-Z)" = "$id" ] && echo "$f"; done | head -1)
[ -n "$main" ] || main=$(head -1 <<< "$mains")
(cd "$here" && mise which java > "$work/java") ; "$(cat "$work/java")" -Xss64m -XX:-UsePerfData -cp "$work:$kit" "$(basename "$main" .java)" < /dev/null; echo "-- status $?"
