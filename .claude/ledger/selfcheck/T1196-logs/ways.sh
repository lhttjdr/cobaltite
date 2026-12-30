C=$HOME/t/debug/cobaltite; D=$(mktemp -d); cd $D
p(){ printf '%bIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n%b\nPROCEDURE DIVISION.\n%b\n    STOP RUN.\n' "$2" "$3" "$4" > m.cbl
printf '== %s\n run: ' "$1"; $C run m.cbl --dialect MF --format free 2>/dev/null | tr '\n' '|'; rm -rf o x; for w in compile java; do [ $w = java ] && t=o || t=x; r=$($C $w m.cbl --dialect MF --format free -o $t 2>&1); k=$?; echo; printf ' %s: status %s %s' $w $k "$(printf '%s' "$r" | grep -v 'may depend\|note:' | head -2 | cut -c1-230)"; done; [ -x x ] && { printf ' => '; ./x | tr '\n' '|'; }; echo; }
D='01 G.\n 05 N PIC 9 VALUE 2.\n 05 T PIC X OCCURS 1 TO 3 DEPENDING ON'
for q in "N OF G" "N IN G" "G::N"; do p "TLK-043 $q" "" "$D $q." 'MOVE "A" TO T(2) DISPLAY T(2) N'; p "ODOSLIDE $q" '$SET ODOSLIDE\n' "$D $q." 'MOVE "A" TO T(2) DISPLAY T(2) N'; p "TLK-048 $q" '$SET ODOSLIDE\n' "$D $q.\n 05 Z PIC X." 'MOVE "A" TO T(1) MOVE "B" TO T(2) MOVE "Z" TO Z DISPLAY G'; done
p TLK-046 "" '01 N PIC 9 VALUE 2.\n01 G.\n 05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON N.\n 05 C PIC 9 VALUE 3.\n 05 T2 PIC X OCCURS 1 TO 4 DEPENDING ON C OF G.' 'MOVE "A" TO T1(2) MOVE "B" TO T2(3) DISPLAY T1(2) C T2(3)'
G='01 G.\n 05 N PIC 9(4).\n 05 H OCCURS 2.\n  10 K PIC 9(4).\n01 X PIC XX VALUE "11".'
for q in "N OF G" "K OF G(1)" "G::H(1)::K" "N OF G(1:4)" "H OF G(1)" "H OF G(FUNCTION NUMVAL(X(1:1)))"; do p "MDR $q" "" "$G" "MOVE 7 TO RETURN-CODE\nMOVE RETURN-CODE TO $q\nDISPLAY $q\nMOVE 0 TO RETURN-CODE"; done
