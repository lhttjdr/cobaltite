#!/usr/bin/env bash
# When an ACCEPT with TIMEOUT 4 of cobc ends if one key comes 2.5 seconds after its start: whether the key starts the time again.
# Needs cobc, tmux and bc. Writes timeout-keys.out: bash timeout-keys.sh > timeout-keys.out
set -euo pipefail
work=$(mktemp -d)
socket=timeout-keys-$$
trap 'tmux -L "$socket" kill-server 2>/dev/null || true; rm -rf "$work"' EXIT
cd "$work"
program() { # name, screen section, statement
  printf 'IDENTIFICATION DIVISION.\nPROGRAM-ID. %s.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(5).\n%bPROCEDURE DIVISION.\n    %s TIMEOUT 4.\n    STOP RUN.\n' "$1" "$2" "$3" > "$1.cob"
  cobc -x -free "$1.cob" -o "$1"
}
program field '' 'ACCEPT A AT 0101 WITH'
program screen 'SCREEN SECTION.\n01 S.\n 05 LINE 1 COL 1 PIC X(5) TO A.\n' 'ACCEPT S'
cobc --version | head -1
for p in field screen; do
  for key in none Up C-t C-Home C-End; do
    rm -f end
    start=$(date +%s.%N)
    tmux -L "$socket" new-session -d -s "$p$key" -x 80 -y 25 "./$p; date +%s.%N > end"
    if [ "$key" != none ]; then sleep 2.5; tmux -L "$socket" send-keys -t "$p$key" "$key"; fi
    until [ -s end ]; do sleep 0.1; done
    printf '%s, key %s: ended after %.1f s\n' "$p" "$key" "$(echo "$(cat end) - $start" | bc)"
  done
done
