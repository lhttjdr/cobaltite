import pathlib,re,subprocess,shutil
B=pathlib.Path('.').resolve(); JDK='/home/demo/.local/share/mise/installs/java/temurin-17/bin/'
CHECK=open('/home/demo/.cobaltite/scratch-moved/T1232/rule.py').read().split("CHECK = '''")[1].split("'''")[0]
def go(src,edit):
    d=B/(src+'-new'); shutil.rmtree(d,ignore_errors=True); d.mkdir()
    for f in (B/src).glob('*.java'): shutil.copy(f,d)
    c=d/'Cobol.java'; c.write_text(c.read_text().replace('    /** The same as a condition, which is true. */\n    static boolean defined(',CHECK,1))
    edit(d)
    p=subprocess.run([JDK+'javac','-d','.',*[x.name for x in d.glob('*.java')]],cwd=d,capture_output=True,text=True)
    if p.returncode: print(src,'javac',p.stderr[:600]); return
    r=subprocess.run([JDK+'java','-cp','.','T'],cwd=d,capture_output=True,text=True); print(src,r.returncode,(r.stdout+r.stderr).strip()[:400])
def end(d):
    t=(d/'T.java').read_text(); s=(d/'Sub.java').read_text()
    print('T:',re.findall(r'.*sub\.a.*',t)); print('S:',re.findall(r'.*\ba\b.*',s))
    m=re.search(r'Cobol\.readTo\((\w+)',t).group(1)
    t=re.sub(r'\n +Cobol\.used\(\w+, "F"\);','',t)
    t=re.sub(r'sub\.a = .*;',f'Cobol.usedBehind({m}.part(5, n()), 3, "R", "SUB", "A"); Cobol.shareFrom(sub.aArea, {m}.part(5, n()), -1, 0);',t)
    (d/'T.java').write_text(t)
    s=s.replace('String a = "";','Cobol.Area aArea = new Cobol.Area(3);'); s=re.sub(r'Cobol\.outPrintln\(.*','Cobol.outPrintln(aArea.part(1, 2).text() + "|");',s); (d/'Sub.java').write_text(s)
go('end-of-record',end)
def grp(d):
    s=(d/'Sub.java').read_text(); print([l for l in s.splitlines() if 'Area' in l or 'run()' in l][:14])
    s=re.sub(r'(\n +)(Sub2\.program\.run\(\);)',r'\1Cobol.usedBehind(AREA, 6, "A", "SUB2", "A");\1\2',s)
    f=re.search(r'(\w+) a = new',s); f2=re.search(r'Cobol\.Area (\w+) = ',s)
    (d/'Sub.java').write_text(s.replace('AREA','a' if f else f2.group(1)))
go('group-shared',grp)
