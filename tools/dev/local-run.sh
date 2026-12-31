#!/usr/bin/env bash
# local-run.sh <worktree> docs | rules | check <crate>
#
# What the development machine (4 cores, always on) does itself instead of a machine of the pool: two runs at a time, and one more of `docs`.
#   docs     docs_contents, manual_pages and design_cases: after a change of docs, design pages or case tables alone (seconds)
#   rules    all tests of cobaltite-rules
#   check    cargo check --tests of one crate, to see errors and warnings
# With a load of 8 or more, or less than 12 GB of free disk, `rules` and `check` go to the pool by themselves.
# Everything with the program itself (cobaltite-cli, Java, compiled programs, databases) goes to the pool: a build of it takes
# about nine minutes here.
set -euo pipefail
usage() { sed -n '2,10p' "$0" | cut -c3-; exit 2; }
[ $# -ge 2 ] || usage
cd "$1"; what=$2; shift 2
if [ "$what" != docs ] && { [ "$(cut -d. -f1 /proc/loadavg)" -ge "${COBALTITE_LOCAL_LOAD:-8}" ] || [ "$(df --output=avail -BG "$HOME" | tail -1 | tr -dc 0-9)" -lt 12 ]; }; then
    case $what in
    rules) c="cargo test --locked --no-fail-fast -p cobaltite-rules" ;;
    check) [ $# -ge 1 ] || usage; c="cargo check --locked --tests -p" ;;
    *) usage ;;
    esac
    echo "local-run: this machine is busy or its disk is full; to the pool" >&2
    exec env -u TMPDIR bash "$(dirname "$(readlink -f "$0")")/pool-run.sh" any "$PWD" "$c$([ $# -eq 0 ] || printf ' %q' "$@")"
fi
# Each worktree has a build folder of its own: cargo gives the crates of all worktrees the same names and compares times only, so in a
# common folder the library of another worktree was linked. A new one is a copy of the base which shares its blocks (btrfs), without
# our own crates. Two runs at a time.
B=$HOME/.cobaltite/local-targets; mkdir -p "$B"; T=$B/$(basename "$PWD")
if [ ! -d "$T" ]; then
    find "$B" -mindepth 1 -maxdepth 1 -mtime +2 -not -name base -exec rm -rf {} +
    # Those whose worktree is gone.
    for d in "$B"/koopa-rs*; do [ ! -d "$d" ] || [ -e "$HOME/Workspaces/$(basename "$d")" ] || rm -rf "$d"; done
    if [ -d "$B/base" ]; then cp -a --reflink=auto "$B/base" "$T.$$"; else mkdir -p "$T.$$"; fi
    mv -T "$T.$$" "$T"
fi
export CARGO_TARGET_DIR=$T
exec 8>"/tmp/cobaltite-local-run-$(basename "$PWD").lock"; flock 8
# What another worktree built of our own crates goes, once: cargo would take it for this one's (it compares times only).
if [ ! -e "$T/of-this-worktree" ]; then
    rm -rf "$T"/debug/.fingerprint/cobaltite* "$T"/debug/build/cobaltite* "$T"/debug/deps/*cobaltite* "$T"/debug/incremental; touch "$T/of-this-worktree"
fi
# The folder is ready; cargo itself keeps two runs in one folder apart. Held on, a run which only waits for a place kept the docs tests of its worktree waiting too.
exec 8>&-
# `docs` is light and has a place of its own, so that it never waits for a build. Builds are served in the order in which they came.
case $what in docs) places="3 1 2" line=docs ;; *) places="1 2" line=build ;; esac
Q=/tmp/cobaltite-local-run-line-$line; mkdir -p "$Q"; ticket=$(date +%s%N)-$$; : > "$Q/$ticket"; trap 'rm -f "$Q/$ticket"' EXIT
first() { local t; for t in $(ls "$Q"); do if kill -0 "${t##*-}" 2>/dev/null; then [ "$t" = "$ticket" ]; return; fi; rm -f "$Q/$t"; done; }
place() { local n; for n in $places; do exec 9>"/tmp/cobaltite-local-run-$n.lock"; flock -n 9 && return; done; return 1; }
told=
until first && place; do
    [ -n "$told" ] || echo "local-run: all places are taken; $(ls "$Q" | wc -l) in the line" >&2; told=1; sleep 1
done
rm -f "$Q/$ticket"
cargo=(nice -n 10 mise exec -- cargo)
case $what in
docs) "${cargo[@]}" test --locked --no-fail-fast -p cobaltite-rules --test docs_contents --test manual_pages --test design_cases "$@" ;;
rules) "${cargo[@]}" test --locked --no-fail-fast -p cobaltite-rules "$@" ;;
check) [ $# -ge 1 ] || usage; crate=$1; shift; "${cargo[@]}" check --locked --tests -p "$crate" "$@" || exit
    # cargo does not look at the Java runtime: a method which stood twice after a merge was found by chance (2026-12-30).
    case " $crate $* " in *" cobaltite-java "* | *" cobaltite-cli "*)
        classes=$(mktemp -d); trap 'rm -rf "$classes" "$Q/$ticket"' EXIT
        mise exec -- javac -nowarn -encoding UTF-8 -d "$classes" crates/cobaltite-java/src/*.java && echo "java runtime: compiles" ;;
    esac ;;
*) usage ;;
esac
