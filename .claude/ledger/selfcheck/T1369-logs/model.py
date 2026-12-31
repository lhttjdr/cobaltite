import subprocess,os,re
B='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
W='01 R.\n   05 B PIC X(2) VALUE "7 ".\n   05 C PIC X VALUE " ".\n66 A RENAMES B THRU C.\n01 N PIC 9(5).\n01 NX REDEFINES N PIC X(5).\n01 S PIC S9(3) VALUE -12.\n01 SX REDEFINES S PIC X(3).\n01 Q PIC S9(4) COMP VALUE 12.\n01 QX REDEFINES Q PIC X(2).\n'
P={'m1':'MOVE A TO NX DISPLAY "[" NX "]"','m2':'MOVE SX TO A DISPLAY "[" R "]"','m3':'MOVE QX TO A IF C = SPACE DISPLAY "ok" END-IF DISPLAY "[" C "]"','t1':'MOVE A TO N DISPLAY "[" NX "]"','t2':'MOVE S TO A DISPLAY "[" R "]"'}
def go(c,cwd=None):
    r=subprocess.run(c,capture_output=True,cwd=cwd); return str(r.returncode)+' '+r.stdout.decode('latin1').strip().replace('\n','~')[:90]+' '+' '.join(x for x in r.stderr.decode('latin1').split('\n') if x and not x.startswith('What'))[:150]
os.chdir(os.path.dirname(os.path.abspath(__file__)))
for n,s in P.items():
    open(n+'.cbl','w').write('IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n'+W+'PROCEDURE DIVISION.\n'+s+'.\nSTOP RUN.\nEND PROGRAM M.\n')
    o=['MF '+go([B,'run','--dialect','MF','--format','FREE',n+'.cbl']),'IBM '+go([B,'run','--dialect','IBM','--format','FREE',n+'.cbl'])]
    k=go([B,'compile','--dialect','MF','--format','FREE',n+'.cbl','-o',n+'.e']); o.append('compiled '+(go(['./'+n+'.e']) if k[0]=='0' else k))
    d='jm'+n; k=go([B,'java','--dialect','MF','--format','FREE',n+'.cbl','-o',d])
    if k[0]=='0':
        j=subprocess.run('mise exec -- javac -nowarn -encoding UTF-8 -d out *.java',shell=True,cwd=d,capture_output=True); c=[f for f in os.listdir(d) if f in('M.java','MProgram.java')]
        k=go(['mise','exec','--','java','-cp','out',(c or ['M.java'])[0][:-5]],cwd=d) if j.returncode==0 else 'javac '+j.stderr.decode()[-200:]
    o.append('java '+k); print(n,'|',' | '.join(o),flush=True)
