#!/bin/bash
# one.sh <program>: as trial.sh, with the runtime compiled once; each program in a new folder
C=/home/demo/Workspaces/koopa-rs-t1221-jacoco/apps/cobaltite-cli/tests/compile; B=/home/demo/Workspaces/koopa-rs/target/debug/cobaltite; L=/home/demo/.cobaltite/ec2/jacoco; W=/home/demo/.cobaltite/scratch-moved/T1221
n=$1; d=$W/sweep1/$n; mkdir $d || exit 0; cd $d || exit 0; cp $C/$n.cbl .; A=$(cat $C/$n.args 2>/dev/null | tr '\n' ' ')
timeout 20 $B run $A --coverage=run.json $n.cbl >o1 2>e1 </dev/null; r1=$?; [ -f run.json ] || { echo not-run > why; exit 0; }
timeout 20 $B java $A -o classes $n.cbl >/dev/null 2>ej || { echo refused > why; exit 0; }
own=$(for f in classes/*.java; do [ -e $W/shared1/$(basename $f) ] || echo $f; done)
mkdir compiled; javac -nowarn -encoding UTF-8 -cp $W/shared1 -d compiled $own 2>ec || { echo javac > why; exit 0; }
M=$(grep -l 'static void main' $own | head -1 | xargs -r basename | sed 's/.java//'); [ -n "$M" ] || { echo no-main > why; exit 0; }
timeout 20 java -XX:TieredStopAtLevel=1 -Dcobaltite.left=left.txt -javaagent:$L/jacocoagent.jar=destfile=jacoco.exec -Xss64m -cp compiled:$W/shared1 $M >o2 2>e2 </dev/null; r2=$?
cmp -s o1 o2 && [ $r1 = $r2 ] || { echo "differs $r1 $r2" > why; exit 0; }
java -XX:TieredStopAtLevel=1 -jar $L/jacococli.jar report jacoco.exec --classfiles compiled --xml jacoco.xml >/dev/null 2>&1
