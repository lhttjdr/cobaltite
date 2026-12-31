# mx.py: every sender with every receiver, as CHAIN USING and as MOVE; writes mx.tsv. usage: mx.py run [filter]
import subprocess,sys,os,concurrent.futures as cf
B='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
os.chdir(os.path.expanduser('~/.cobaltite/scratch-moved/T1369')); os.makedirs('mx',exist_ok=True)
S={'x3':('01 A PIC X(3) VALUE "123".','A',''),'just':('01 A PIC X(3) JUSTIFIED VALUE "123".','A',''),'alpha':('01 A PIC A(3) VALUE "abc".','A',''),
'xpart':('01 A PIC X(5) VALUE "91239".','A(2:3)',''),'grp':('01 A.\n 05 B PIC X(3) VALUE "7  ".','A',''),'gpart':('01 A.\n 05 B PIC X(5) VALUE "91239".','A(2:3)',''),
'g66':('01 R.\n 05 B PIC X(2) VALUE "12".\n 05 C PIC X VALUE "3".\n66 A RENAMES B THRU C.','A',''),
'g66one':('01 R.\n 05 B PIC 9(3) VALUE 123.\n 05 C PIC X VALUE "3".\n66 A RENAMES B.','A',''),
'gtab':('01 R.\n 05 A OCCURS 2.\n  10 B PIC X(3).','A(2)','MOVE "abc" TO A(1) MOVE "123" TO A(2)\n '),
'godo':('01 N PIC 9 VALUE 3.\n01 A.\n 05 B PIC X OCCURS 1 TO 5 DEPENDING ON N.','A','MOVE ALL "7" TO A\n '),
'gnat':('01 A GROUP-USAGE NATIONAL.\n 05 B PIC N(2).','A','MOVE N"12" TO B\n '),
'n3':('01 A PIC 9(3) VALUE 123.','A',''),'s3':('01 A PIC S9(3) VALUE -12.','A',''),'dec':('01 A PIC 9V9 VALUE 1.5.','A',''),
'pack':('01 A PIC S9(5) COMP-3 VALUE 123.','A',''),'five':('01 A PIC S9(5) COMP-5 VALUE 123.','A',''),'compx':('01 A PIC X(2) COMP-X VALUE 123.','A',''),
'eight':('01 A PIC X(8) COMP-X VALUE 123.','A',''),'long':('01 A BINARY-LONG VALUE 123.','A',''),'f1':('01 A COMP-1 VALUE 1.5.','A',''),'f2':('01 A COMP-2 VALUE 1.5.','A',''),
'ed':('01 A PIC ZZ9.','A','MOVE 12 TO A\n '),'edx':('01 A PIC XBX VALUE "1 2".','A',''),'ef':('01 A PIC +9.9E+99.','A','MOVE 12 TO A\n '),'nat':('01 A PIC N(3) VALUE N"123".','A',''),
'bit':('01 A PIC 1(8) USAGE BIT.','A','MOVE B"10101010" TO A\n ')}
R={'x5':('01 P PIC X(5).','P'),'just5':('01 P PIC X(5) JUSTIFIED.','P'),'alpha5':('01 P PIC A(5).','P'),'grp':('01 P.\n 05 Q PIC X(5).','Q'),'grpn':('01 P.\n 05 Q PIC S9(5) COMP-5.','Q'),
'n5':('01 P PIC 9(5).','P'),'s2':('01 P PIC S9(2).','P'),'dec':('01 P PIC 9(3)V9.','P'),'pack':('01 P PIC S9(5) COMP-3.','P'),'five':('01 P PIC S9(5) COMP-5.','P'),
'compx':('01 P PIC X(4) COMP-X.','P'),'long':('01 P BINARY-LONG.','P'),'f1':('01 P COMP-1.','P'),'f2':('01 P COMP-2.','P'),'ed':('01 P PIC ZZ9.9.','P'),'edx':('01 P PIC XBXBX.','P'),
'ef':('01 P PIC +9.99E+99.','P'),'nat':('01 P PIC N(5).','P'),'gnat':('01 P GROUP-USAGE NATIONAL.\n 05 Q PIC N(3).','Q'),'ptr':('01 P POINTER.',''),'obj':('01 P OBJECT REFERENCE.',''),'bit':('01 P PIC 1(8) USAGE BIT.','P')}
def P(n,ws,l,u,body):
    return 'IDENTIFICATION DIVISION.\nPROGRAM-ID. %s.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n%s\n%sPROCEDURE DIVISION%s.\n%s.\n STOP RUN.\nEND PROGRAM %s.\n'%(n,ws,('LINKAGE SECTION.\n'+l+'\n') if l else '',u,body,n)
def show(q): return 'DISPLAY "[" %s "]" UPON CONSOLE'%q if q else 'DISPLAY "got it" UPON CONSOLE'
def make(s,r,pre='',d=''):
    ws,a,b=S[s];l,q=R[r];D='$SET %s\n'%d if d else ''
    open(f'mx/{pre}{s}-{r}-ch.cbl','w').write(D+P('M',ws,'','',b+'CHAIN "S" USING '+a)+P('S','01 Z PIC X.',l,' USING P',show(q)))
    open(f'mx/{pre}{s}-{r}-mv.cbl','w').write(D+P('M',ws+'\n'+l,'','',b+f'MOVE {a} TO P\n '+show(q)))
def go(f,way='run'):
    if way=='run':
        c=['nice','-n','4',B,'run','--dialect','MF','--format','FREE',f'mx/{f}.cbl']
        r=subprocess.run(c,capture_output=True)
    else:
        os.makedirs('mxc',exist_ok=True)
        k=subprocess.run(['nice','-n','4',B,'compile','--dialect','MF','--format','FREE',f'mx/{f}.cbl','-o',f'mxc/{f}'],capture_output=True)
        if k.returncode: return 'c%d'%k.returncode,k.stderr.decode('latin1').strip().split('\n')[0][:230].replace(f'mx/{f}.cbl:','')
        r=subprocess.run([f'mxc/{f}'],capture_output=True); os.remove(f'mxc/{f}')
    o=''.join(chr(b) if 32<=b<127 else '~' if b==10 else '\\x%02x'%b for b in r.stdout)
    e=[x for x in r.stderr.decode('latin1').split('\n') if x and not x.startswith('What the') and 'RUST_BACK' not in x and not x.startswith('thread')]
    return str(r.returncode),(o+' '+' | '.join(e)).replace(f'mx/{f}.cbl:','')[:330]
if __name__=='__main__':
    J=[(s,r) for s in S for r in R]
    for s,r in J: make(s,r)
    way=sys.argv[1]
    with cf.ThreadPoolExecutor(2) as x:
        res=list(x.map(lambda j:(j,go(f'{j[0]}-{j[1]}-ch',way),go(f'{j[0]}-{j[1]}-mv',way)),J))
    with open(f'mx-{way}.tsv','w') as f:
        for (s,r),c,m in res:
            same='same' if c==m else 'CLASS' 
            f.write('\t'.join([s,r,c[0],c[1],m[0],m[1],same])+'\n')
