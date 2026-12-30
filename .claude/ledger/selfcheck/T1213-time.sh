#!/usr/bin/env bash
# T1213-time.sh <cobaltite> [<cobaltite> ...]: CPU seconds of `check` on two large files without WITH DEBUGGING MODE, three times each.
# big: 45,505 lines, 15,000 paragraphless sentences; bigclass: 1,000 methods. Give the binary of main first, then that of the branch.
set -eu
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
python3 -I - "$d" <<'P'
import sys
d=sys.argv[1]
b=''.join(f'           MOVE {i%10} TO N{i%500}\n           IF N{i%500} = {i%7} ADD 1 TO N{(i+1)%500} END-IF\n           DISPLAY "LINE {i}" N{i%500}.\n' for i in range(15000))
w=''.join(f'       01 N{i} PIC 9.\n' for i in range(500))
open(d+'/big.cbl','w').write('       PROGRAM-ID. BIG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n'+w+'       PROCEDURE DIVISION.\n'+b+'           STOP RUN.\n')
c='       CLASS-ID. K INHERITS FROM BASE.\n       OBJECT SECTION.\n       CLASS-CONTROL.\n           K IS CLASS "k"\n           BASE IS CLASS "base".\n       OBJECT.\n'
c+=''.join(f'       METHOD-ID. "m{i}".\n       PROCEDURE DIVISION.\n'+'           DISPLAY "A"\n'*20+f'           EXIT METHOD.\n       END METHOD "m{i}".\n' for i in range(1000))
open(d+'/bigclass.cbl','w').write(c+'       END OBJECT.\n       END CLASS K.\n')
P
TIMEFORMAT='%U'
for f in big bigclass; do for b in "$@"; do printf '%s %s:' "$f" "$b"; for k in 1 2 3; do printf ' %s' "$( { time "$b" check "$d/$f.cbl" --dialect MF >/dev/null 2>&1; } 2>&1 )"; done; echo; done; done
