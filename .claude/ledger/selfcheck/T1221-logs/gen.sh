#!/bin/bash
# two.sh <program> <variant>: 0 as it is; 1, 2: a STOP RUN behind a sentence chosen by the name, so that much is not executed
C=/home/demo/.cobaltite/scratch-moved/T1221/gen6; B=/home/demo/Workspaces/koopa-rs/target/debug/cobaltite; L=/home/demo/.cobaltite/ec2/jacoco; W=/home/demo/.cobaltite/scratch-moved/T1221
n=$1; v=$2; d=$W/gen7/$n.$v; mkdir -p $W/gen7; mkdir $d || exit 0; cd $d || exit 0; mkdir src
python3 -I - $C/$n.cbl src/p.cbl $v <<'P' || exit 0
import sys,random,re
l=open(sys.argv[1],encoding='latin1').read().split('\n'); v=int(sys.argv[3])
if v:
    s=next((i for i,x in enumerate(l) if re.match(r'^.{0,8}PROCEDURE DIVISION',x.upper())),None)
    if s is None: sys.exit(1)
    c=[i for i in range(s+1,len(l)-1) if re.search(r'^\s{9,}.*\.\s*$',l[i]) and not re.search(r'DECLARATIVES|SECTION|USE |END PROGRAM|EXEC',l[i].upper()) and not re.search('DIVISION',l[i].upper()) and not any('DATA DIVISION' in q.upper() for q in l[i:i+1])]
    if not c: sys.exit(1)
    i=random.Random(sys.argv[1]+str(v)).choice(c); l.insert(i+1,'           STOP RUN.')
open(sys.argv[2],'w',encoding='latin1').write('\n'.join(l))
P
cp src/p.cbl .; printf 'abc\n' > in.txt; A=$(cat $C/$n.args 2>/dev/null | tr '\n' ' '); D=$(echo "$A" | grep -oP '(?<=--dialect )\S+' || echo IBM)
timeout 20 $B run $A --coverage=run.json p.cbl >o1 2>e1 </dev/null; r1=$?; [ -f run.json ] || { echo not-run > why; exit 0; }
timeout 20 $B java $A -o classes p.cbl >/dev/null 2>ej || { echo refused > why; exit 0; }
own=$(for f in classes/*.java; do [ -e $W/shared1/$(basename $f) ] || echo $f; done)
mkdir compiled; javac -nowarn -encoding UTF-8 -cp $W/shared1 -d compiled $own 2>ec || { echo javac > why; exit 0; }
M=$(grep -l 'static void main' $own | head -1 | xargs -r basename | sed 's/.java//'); [ -n "$M" ] || { echo no-main > why; exit 0; }
timeout 20 java -XX:TieredStopAtLevel=1 -Dcobaltite.left=left.txt -javaagent:$L/jacocoagent.jar=destfile=jacoco.exec -Xss64m -cp compiled:$W/shared1 $M >o2 2>e2 </dev/null; r2=$?
cmp -s o1 o2 && [ $r1 = $r2 ] || { echo "differs $r1 $r2" > why; exit 0; }
java -XX:TieredStopAtLevel=1 -jar $L/jacococli.jar report jacoco.exec --classfiles compiled --xml jacoco.xml >/dev/null 2>&1
printf '[project]\nname = "p"\nsources = ["src"]\n\n[source]\ndialect = "%s"\n' "$(echo $D | grep -q : && echo $D || echo ${D,,})" > cobaltite.toml
timeout 40 $B analyze -o out --compress none >ea 2>&1
