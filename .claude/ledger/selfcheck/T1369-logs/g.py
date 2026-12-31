import subprocess,os,re,sys
B='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
W='''01 R.
   05 G.
      10 B PIC X(2) VALUE "7 ".
      10 C PIC X VALUE " ".
   05 T PIC X(2) VALUE "zz".
66 A%s.
01 N PIC 9(5).
01 E PIC ZZ9.9.
01 K PIC S9(5) COMP-3.
01 S PIC S9(3) VALUE -12.
01 Q PIC S9(5) COMP-3 VALUE 12.
01 V PIC 9(3) VALUE 7.
'''
def src(ren,stm): return 'IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n'+W%ren+'PROCEDURE DIVISION.\n'+stm+'.\nSTOP RUN.\nEND PROGRAM M.\n'
F={'thru':' RENAMES B THRU C','grp':' RENAMES G','group':None}
P={'n':'MOVE A TO N DISPLAY "[" N "]"','e':'MOVE A TO E DISPLAY "[" E "]"','s':'MOVE S TO A DISPLAY "[" G "]"','q':'MOVE Q TO A DISPLAY "[" G "]"','cmp':'IF A = V DISPLAY "eq" ELSE DISPLAY "ne" END-IF','cmpx':'IF A > V DISPLAY "gt" ELSE DISPLAY "le" END-IF'}
def go(c,**k):
    r=subprocess.run(c,capture_output=True,**k); return str(r.returncode)+' '+r.stdout.decode('latin1').strip().encode('unicode_escape').decode()+' '+' '.join(x for x in r.stderr.decode('latin1').split('\n') if x and not x.startswith('What'))[:130].replace(os.getcwd(),'')
for f,ren in F.items():
  for p,s in P.items():
    if ren is None: t=src(' RENAMES B',re.sub(r'\bA\b','G',s))
    else: t=src(ren,s)
    n=f'{f}-{p}.cbl'; open(n,'w').write(t)
    o=[]
    for d in ('MF','IBM','GC'):
        o.append(d+' '+go(['nice','-n','4',B,'run','--dialect',d,'--format','FREE',n]))
    c=subprocess.run(['cobc','-x','-free','-o',f+p+'.x',n],capture_output=True); o.append('cobc '+(go(['./'+f+p+'.x']) if c.returncode==0 else 'REFUSED '+c.stderr.decode()[:120]))
    print(f,p,'|',' | '.join(o),flush=True)
