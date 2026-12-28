#!/usr/bin/env bash
# seed-target.sh <worktree> [<source-worktree>]
#
# Give a new worktree a warm build directory without copying it byte for byte:
# on btrfs (this machine) `cp --reflink=always` shares the extents of the source
# target/, so the copy costs almost no disk and no time. Cargo then rebuilds only
# the crates whose inputs changed, and sccache (RUSTC_WRAPPER in mise.toml) turns
# the rest into cache hits across all worktrees. Without reflink support the copy
# falls back to a normal (slow, full-size) copy with a warning.
#
# Usage: tools/dev/seed-target.sh ../koopa-rs-t0693-mf-filetype21
#        (source: ~/Workspaces/koopa-rs/target, the repository's main checkout)
set -euo pipefail
to=${1:?worktree path}
from=${2:-$HOME/Workspaces/koopa-rs/target}
to=$(cd "$to" && pwd)

if [ ! -d "$from/debug" ]; then
  echo "seed-target: no build in $from (run cargo check there first), nothing copied" >&2
  exit 1
fi
if [ -e "$to/target/debug" ]; then
  echo "seed-target: $to/target already has a build; remove it first (rm -rf $to/target) to reseed" >&2
  exit 1
fi
mkdir -p "$to/target"
if cp -a --reflink=always "$from/." "$to/target/" 2>/dev/null; then
  echo "seed-target: $to/target is a CoW copy of $from (shared extents)"
else
  echo "seed-target: reflink not available, doing a full copy of $from" >&2
  cp -a "$from/." "$to/target/"
fi
# Cargo records absolute paths of each build; stale fingerprints only make it rebuild more, never less.
du -sh "$to/target" 2>/dev/null | sed 's/^/seed-target: apparent size /'
