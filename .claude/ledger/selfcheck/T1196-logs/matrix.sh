set -u; C=$HOME/t/debug/cobaltite; [ -x $C ] || C=$(ls -t $HOME/t/debug/build/*/*/out/cobaltite $HOME/t*/debug/cobaltite 2>/dev/null | head -1); ls -la $C; D=$(mktemp -d); cd $D
tail='PROCEDURE DIVISION.
MOVE "2ab" TO X. MOVE X TO Y. MOVE "b" TO T(1). DISPLAY Y. STOP RUN.'
for d in mf ibm gc; do for q in "N" "N OF X" "N OF G" "N IN G" "N OF X OF G" "N IN X IN G" "G::N" "G::X::N" COPYBOOK; do
case "$d$q" in ibm*::*|gc*::*) continue;; esac
rm -rf p o; mkdir p; n="$q"; [ "$q" = COPYBOOK ] && n="N OF G"
item="  05 T PIC X OCCURS 1 TO 3 DEPENDING ON $n."
[ "$q" = COPYBOOK ] && { echo "$item" > p/TAB.cpy; item="COPY TAB."; }
printf 'IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O.\n 02 N PIC 9.\n01 G.\n 02 Z PIC X.\n 02 X.\n  05 N PIC 9.\n%s\n01 Y PIC X(4).\n%s\n' "$item" "$tail" > p/a.cbl
[ "$q" = N ] && sed -i 's/^ 02 N PIC 9/ 02 NN PIC 9/' p/a.cbl
printf '[project]\nname = "p"\nsources = ["."]\n\n[source]\nformat = "free"\ndialect = "%s"\n' $d > p/cobaltite.toml
D2=$(echo $d | tr a-z A-Z); O="--dialect $D2 --format free --preprocess -I ."
h(){ sed 's/a.cbl:[0-9:]*//' | md5sum | cut -c1-8; }
(cd p; for c in check lint uses run; do r=$($C $c a.cbl $O 2>&1); printf '%s=%s(%s) ' $c "$(printf '%s' "$r" | grep -v 'never referenced' | sed 's/NN*//' | h)" "$(printf '%s' "$r" | grep -cE 'problem|uncertain|refused|not supported')"; done
$C analyze --project . --compress none -o ../o >g.txt 2>&1 || head -3 g.txt); g=$(grep '"USES' o/graph.ndjson | grep -oE '"access":"[a-z]*","id":"[^"]*"' | sort | h); echo "graph=$g [$d] $q"; done; done
