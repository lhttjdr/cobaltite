import subprocess,sys,os,re
C='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
HEAD='''format = 1
now = 2024-12-31T08:30:05.25+01:00
files = { F1 = "a.dat" }
[ims]
mode = "single"
[[ims.pcbs]]
type = "io"
[[ims.pcbs]]
type = "alternate"
name = "ALT"
destination = "PRINTER1"
express = true
[[ims.pcbs]]
type = "alternate"
name = "MODP"
modifiable = true
[[ims.pcbs]]
type = "db"
name = "SHOP"
database = "SHOPDB"
procopt = "AP"
[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [
  { name = "CUST", length = 6, key = { name = "CUSTNO", start = 1, length = 3 } },
  { name = "ORDER", parent = "CUST", length = 5, key = { name = "ORDNO", start = 1, length = 2 } },
  { name = "NOTE", parent = "CUST", length = [4, 12] },
]
records = [ ["CUST", "001AAA"], ["ORDER", "01xxx"], ["NOTE", { hex = "0008" }, "NOTE-1"], ["CUST", "002BBB"] ]
'''
MSG='''[[ims.messages]]
terminal = "LTERM1"
text = "HELLO"
[[ims.messages]]
terminal = "LTERM2"
text = "AGAIN"
'''
WS='''01 FN PIC X(4). 01 MSG PIC X(40) VALUE SPACES. 01 OK-SEG. 05 FILLER PIC X(4) VALUE X'00090000'. 05 FILLER PIC X(5) VALUE 'FIRST'.
01 N4 PIC S9(9) COMP VALUE 3. 01 B14 PIC X(14) VALUE SPACES. 01 ID8 PIC X(8) VALUE 'CHKP0001'. 01 U-CUST PIC X(9) VALUE 'CUST'.
01 U-ORDER PIC X(9) VALUE 'ORDER'. 01 U-NOTE PIC X(9) VALUE 'NOTE'. 01 D-CUST PIC X(11) VALUE 'CUST    *D'. 01 N-CUST PIC X(11) VALUE 'CUST    *N'.
01 N-NOTE PIC X(11) VALUE 'NOTE    *N'. 01 D-NOTE PIC X(11) VALUE 'NOTE    *D'. 01 Q-CUST PIC X(23) VALUE 'CUST    (CUSTNO  = 001)'.
01 AIB. 05 AIBID PIC X(8) VALUE 'DFSAIB'. 05 AIBLEN PIC S9(9) COMP VALUE 128. 05 AIBSFUNC PIC X(8) VALUE SPACES. 05 AIBRSNM1 PIC X(8) VALUE 'SHOP'.
 05 FILLER PIC X(16) VALUE SPACES. 05 AIBOALEN PIC S9(9) COMP VALUE 40. 05 AIBOAUSE PIC S9(9) COMP VALUE 0. 05 FILLER PIC X(12) VALUE SPACES. 05 AIBRETRN PIC S9(9) COMP VALUE 7.
 05 AIBREASN PIC S9(9) COMP VALUE 7. 05 FILLER PIC X(56) VALUE SPACES.
%(ws)s
'''
LK='''01 IOPCB PIC X(64). 01 ALTPCB PIC X(12). 01 MODPCB PIC X(12). 01 DBPCB PIC X(41).
'''
END='''
DISPLAY 'IO=' IOPCB(11:2) ' ALT=' ALTPCB(11:2) ' MOD=' MODPCB(1:2) MODPCB(11:2) ' DB=' DBPCB(11:2).
GOBACK.
%(tail)s'''
IBM='''IDENTIFICATION DIVISION. PROGRAM-ID. M. ENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F1 ASSIGN TO F1.
DATA DIVISION. FILE SECTION. FD F1 RECORDING MODE V RECORD VARYING FROM 1 TO %(size)s DEPENDING L. 01 A PIC X(%(size)s). %(red)s
WORKING-STORAGE SECTION. 01 L PIC 9(4) COMP.
'''+WS+'''LINKAGE SECTION.
'''+LK+'''PROCEDURE DIVISION USING IOPCB ALTPCB MODPCB DBPCB.
OPEN OUTPUT F1 MOVE %(n)s TO L. MOVE %(text)s TO A(1:%(n)s) WRITE A CLOSE F1 OPEN INPUT F1 READ F1.
%(body)s'''+END
MF='''IDENTIFICATION DIVISION. PROGRAM-ID. M. DATA DIVISION.
WORKING-STORAGE SECTION. 01 P POINTER. 01 ST PIC X(4) COMP-5.
'''+WS+'''LINKAGE SECTION. 01 A PIC X(%(size)s). %(red)s
'''+LK+'''PROCEDURE DIVISION USING IOPCB ALTPCB MODPCB DBPCB.
CALL "CBL_ALLOC_MEM" USING P BY VALUE %(size)s 0 RETURNING ST SET ADDRESS OF A TO P
MOVE %(text)s TO A(1:%(n)s).
%(body)s'''+END
def call(fn,*a,by='CBLTDLI'): return f"MOVE '{fn}' TO FN CALL '{by}' USING FN "+' '.join(a)+'.\n'
GU=call('GU','IOPCB','MSG')
P={}
def add(k,text,n,body,msg=0,size=40,ws='',extra='',both=True,db='',red='',tail=''): P[k]=dict(red=red,tail=tail,text=text,n=n,body=body,msg=msg,size=size,ws=ws,extra=extra,both=both,db=db)
exec(open(os.environ.get('PROGS','progs.py')).read())
def run(cmd,**k): return subprocess.run(cmd,capture_output=True,text=True,stdin=subprocess.DEVNULL,**k)
def short(r):
    t=[l for l in (r.stdout+r.stderr).splitlines() if 'assumed' not in l and 'not used' not in l]
    s=' / '.join(t); s=re.sub(r'READ left it undefined.*?rest-of-area\)','UNDEF',s); s=re.sub(r'what is in it is not known, as it comes from memory of CBL_ALLOC_MEM.*?unguaranteed\)','UCA072',s); return f'{r.returncode} {s[:330]}'
def main():
    args=[a for a in sys.argv[1:] if not a.startswith('-')]; comp='-c' in sys.argv; dial=[('IBM',IBM),('MF',MF)]
    for k,d in P.items():
        if args and not any(re.fullmatch(a,k) for a in args): continue
        for name,t in (dial[1:] if '-m' in sys.argv else dial):
            if d['both'] is not True and d['both']!=name: continue
            for v in (('part','full') if '-p' in sys.argv else ('part','less','full')):
                q=dict(d)
                txt=d['text']
                if v=='less': q['n']=d['n']-1
                if v=='less' and q['n']<1: continue
                src=t%q
                if v=='full':
                    src=src.replace('WRITE A','MOVE %s TO L WRITE A'%d['size']).replace(f"MOVE {txt} TO A(1:{d['n']}).",f"MOVE SPACES TO A MOVE {txt} TO A(1:{d['n']}).")
                    if name=='IBM': src=src.replace(f"MOVE {txt} TO A(1:",f"MOVE SPACES TO A MOVE {txt} TO A(1:")
                here=f't/{k}-{name}-{v}'; os.makedirs(here,exist_ok=True)
                open(here+'/m.cbl','w').write(src); toml=HEAD
                if d['db']: toml=d['db'](toml)
                open(here+'/in.toml','w').write(toml+(MSG if d['msg'] else '')+d['extra'])
                r=run([C,'run','--format','FREE','--dialect',name,'--input','in.toml','m.cbl'],cwd=here)
                print(f'{k:12} {name:3} {v}',short(r))
                if comp:
                    m=run([C,'compile','--format','FREE','--dialect',name,'m.cbl','-o','p'],cwd=here)
                    if m.returncode: print('   compile',short(m)); continue
                    r2=run(['./p'],cwd=here,env=dict(os.environ,COBALTITE_INPUT='in.toml')); os.remove(here+'/p')
                    print('   compiled','same' if (r2.returncode,r2.stdout)==(r.returncode,r.stdout) and short(r2)==short(r) else short(r2))
if __name__=='__main__': main()
