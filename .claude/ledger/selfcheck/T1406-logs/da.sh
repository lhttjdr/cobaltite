B=$HOME/t/debug/cobaltite; cd $HOME/t/dz/da
F() { grep -v "^What the program does may depend\|SCP001\|DAT010" | head -4 | cut -c1-170 | tr '\n' '|'; }
for i in *; do d=$(cat $i/d); o="--dialect $d --format free"
 r=$(cd $i; $B run $o m.cbl 2>&1 </dev/null | F); c=$($B check $o $i/m.cbl 2>&1; echo "exit $?"); c=$(echo "$c" | grep -v "SCP001\|DAT010" | sed 's/^[^ ]*: //' | cut -c1-110 | tr '\n' '|')
 l=$($B lint $o $i/m.cbl 2>&1 | grep -v "SCP001\|DAT010" | sed 's/^[^ ]*: //' | cut -c1-110 | tr '\n' '|')
 $B analyze --project $i -o $i/out > $i/log 2>&1; zcat $i/out/graph.ndjson.gz > $i/all 2>/dev/null
 g=$(python3 - $i <<'P'
import sys,json
i=sys.argv[1]; st={}; E=[]
for l in open(i+'/all'):
    d=json.loads(l)
    if d['type']=='node' and d['id'].startswith('statement:'): st[d['id']]=d['properties'].get('text','')
    elif d['type']!='node': E.append(d)
into={}
for e in E:
    if e['label']=='DEFINES_INTO': into.setdefault(e['end']['id'],set()).add(st.get(e['start']['id'],'?')[:24])
print('OVERLAPS',[e['start']['id'].split('/')[-1]+'>'+e['end']['id'].split('/')[-1] for e in E if e['label']=='OVERLAPS'],'DISPLAY<-',[sorted(into.get(e['start']['id'],[])) for e in E if e['label']=='REACHES' and 'DISPLAY' in st.get(e['end']['id'],'')])
P
)
 echo "$i	run: $r"; echo "$i	check: $c"; echo "$i	lint: $l"; echo "$i	graph: $g"; done
