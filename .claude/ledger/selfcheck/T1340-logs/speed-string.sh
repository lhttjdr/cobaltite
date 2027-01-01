cd ~/src; W=$HOME/t/m; mkdir -p $W
command -v valgrind >/dev/null || { sudo -n apt-get update -q >/dev/null 2>&1; sudo -n DEBIAN_FRONTEND=noninteractive apt-get install -y -q valgrind > /tmp/vg.log 2>&1; }; command -v valgrind
cargo build --release --locked -q -p cobaltite-cli -p cobaltite-native 2>&1 | grep -E '^(error|warning: unused)' -A7 | head -60
C=$HOME/t/release/cobaltite; ls -l $C || exit 1
cp t1340/*.py $W/; cd $W; python3 gen.py
cat > one.sh <<'X'
v=$1; p=$2; w=$3; C=$HOME/t/release/cobaltite
case $v in on) ;; *) export MUT=$v;; esac
if [ $w = compiled ]; then $C compile --dialect MF $p.cbl -o $v-$p.bin >/dev/null 2>$v-$p.cerr; cmd=./$v-$p.bin; else cmd="$C run --dialect MF $p.cbl"; fi
valgrind --tool=callgrind --callgrind-out-file=/dev/null $cmd > o.$v.$p.$w 2> e.$v.$p.$w
echo "$p $w $v $(grep Collected e.$v.$p.$w | sed 's/.*: //') $(grep -v '^==' e.$v.$p.$w | grep -c 'without\|have no value')"
X
for p in string; do for w in run compiled; do for v in off on nofirst noquiet; do echo "$v $p $w"; done; done; done | xargs -P 8 -L1 bash one.sh | sort > r-string.txt
cat r-string.txt
python3 - <<'P'
d={}
for l in open('r-string.txt'):
    p,w,v,n,t=l.split(); d[p,w,v]=(int(n),t)
for p in ['string']:
    for w in ('run','compiled'):
        a=d[p,w,'off'][0]; print(f'{p:7} {w:9} off {a/1e6:9.1f}M  '+'  '.join(f'{v} {100*(d[p,w,v][0]/a-1):+.1f}%' for v in('on','nofirst','noquiet')), 'told', d[p,w,'on'][1])
P
for w in run compiled; do cmp o.off.string.$w o.on.string.$w; done
echo "== string done"
