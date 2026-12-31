cargo build --locked -p cobaltite-cli -p cobaltite-native 2>&1 | grep "^error\|Finished"
B=$(find ~/t -maxdepth 2 -name cobaltite -type f -executable | head -1); NL=$(find ~/t -maxdepth 2 -name libcobaltite_native.a | head -1); echo "bin $B $NL"
git log --oneline -1
S=$PWD/.claims
for f in $(ls $S/p/*.cbl); do
  n=$(basename $f .cbl); dl=MF; case $n in *.ibm) dl=IBM;; esac
  D=$(mktemp -d); cp $f $D/m.cbl; cd $D
  opt=""; case $n in *-desc.*) printf "format = 1\n[[parameters]]\nname = 'T'\nrest = 'unknown'\n" > in.toml; opt="--input in.toml";; esac
  echo "=== $n"
  echo "-- run"; timeout 60 $B run --dialect $dl --format FREE $opt m.cbl 2>&1 | grep -v "rules which are only assumed" | cut -c1-200 | head -8
  case $n in *-desc.*) ;; *)
  echo "-- compiled"; rm -f prog; timeout 120 $B compile --dialect $dl --format FREE m.cbl -o prog --native-lib $NL 2>&1 | grep -v "rules which are only assumed" | cut -c1-200 | head -3; rm -f f.dat; [ -x prog ] && timeout 60 ./prog 2>&1 | cut -c1-200 | head -8;; esac
  echo "-- java"; rm -f f.dat; mkdir j; (cd j && if [ -n "$opt" ]; then export COBALTITE_INPUT=$D/in.toml; fi; timeout 120 $B java --dialect $dl --format FREE ../m.cbl -o . 2>&1 | grep -v "rules which are only assumed\|note:" | cut -c1-200 | head -3; if ls M.java >/dev/null 2>&1; then javac -nowarn *.java 2>&1 | head -3; timeout 60 java -XX:TieredStopAtLevel=1 -cp . M 2>&1 | cut -c1-200 | head -8; fi)
  cd $S/..; rm -rf $D
done
