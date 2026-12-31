#!/bin/bash
# trial.sh <folder> <Class> sources: as raw.sh, with the record
B=/home/demo/Workspaces/koopa-rs/target/debug/cobaltite; L=/home/demo/.cobaltite/ec2/jacoco; H=$PWD
cd "$1"; C=$2; shift 2; rm -rf classes run.json jacoco.exec jacoco.xml left.txt; F="--free-format --preprocess -I . $OPT"
[ -n "$NORUN" ] || $B run $F --coverage=run.json "$@" >/dev/null 2>&1
$B java $F --classes -o classes "$@" 2>/dev/null
python3 -I $H/patch.py classes; (cd classes && javac -nowarn -encoding UTF-8 -cp . Cobol.java 2>&1 | grep -v '^Note' | head)
timeout ${T:-60} java -Dcobaltite.left=left.txt -javaagent:$L/jacocoagent.jar=destfile=jacoco.exec -Xss64m -cp classes $C ${ARG:-} >/dev/null 2>err.txt; echo "exit $?"; head -c 300 err.txt
java -jar $L/jacococli.jar report jacoco.exec --classfiles classes --xml jacoco.xml >/dev/null; grep -o '<sessioninfo[^>]*>' jacoco.xml
[ $(wc -l < left.txt) -lt 60 ] && cat left.txt || head -3 left.txt
python3 - <<'P'
import re,json,collections
x=open('jacoco.xml').read(); left={l.strip() for l in open('left.txt')}
got=collections.OrderedDict()
for f,b in re.findall(r'<sourcefile name="([^"]+)">(.*?)</sourcefile>',x,re.S):
    if f.startswith(('Cobol','Unspec','Functions','HexF','Keyed')): continue
    t=re.search(r'COBOL_LINES = \{(.*?)\};',open('classes/'+f).read(),re.S)
    e=[(int(a),p) for a,p in re.findall(r'"(\d+) ([^"\\]+)\\n"',t[1])] if t else []
    for n,m,c in re.findall(r'<line nr="(\d+)" mi="(\d+)" ci="(\d+)"',b):
        p=[q for a,q in e if a<=int(n)]
        if not p or p[-1]=='-': continue
        k=p[-1].split(':',1)[1]; g=got.setdefault(k,[0,0]); g[0]|=int(c)>0; g[1]|=f'{f}:{n}' in left
for p in json.load(open('run.json'))['programs']:
    for s in p['statements']:
        k=f"{s['position']['line']}:{s['position']['column']}"; g=got.get(k)
        if g is None: w='no-code'
        else: w='covered' if g[0] else 'recorded' if g[1] else 'missed'
        bad=(w in('covered','recorded'))!=bool(s['count']) and w!='no-code'
        if w!='covered' : print('  ',k,s['kind'],'run',s['count'],w,'<<<< ' if bad else '')
P
