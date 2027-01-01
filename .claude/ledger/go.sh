cd ~/t-t1379-fc/fc1379 && echo IyB4 >/dev/null
C=~/t-t1379-fc/release/cobaltite
for p in h1 h2 h3; do
 $C run --dialect MF --input h.toml $p.cbl 2>&1 | grep -v "may depend" > $p.run
 for off in 1 ""; do
  if env ${off:+T1379_OFF=1} $C compile --dialect MF $p.cbl -o $p.bin >/dev/null 2>&1; then COBALTITE_INPUT=h.toml ./$p.bin 2>&1 | grep -v "may depend" > $p.cmp; echo "$p off=${off:-0}: $(diff $p.run $p.cmp >/dev/null && echo same || echo DIFF)"; diff $p.run $p.cmp; else echo "$p compile failed"; fi
 done
done
