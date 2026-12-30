# T1215: every kind of item x what the program called does with its own item x storage x how it is called, in three ways.
import subprocess,os,sys,shutil,itertools
from concurrent.futures import ThreadPoolExecutor
C=os.environ.get('CB') or os.path.expanduser('~/t/debug/cobaltite'); D=os.path.expanduser('~/t/tmp/matrix2' if not os.environ.get('CB') else '~/.cobaltite/scratch-moved/T1215/m2'); shutil.rmtree(D,ignore_errors=True); os.makedirs(D)
open(D+'/r.toml','w').write("format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n")
two='01 lg.\n   03 la pic x(2).\n   03 lb pic %s.\n'
# record, item, description in the header, how it is stored into, how it is named
T=lambda n:(f'pic x({n})',f'move "{"abcdefgh"[:n]}" to r','display r')
items={
'record, one item':('01 lg pic x(4).\n','lg',*T(4)),
'item of a group':(two%'x(2)','lb',*T(2)),
'number, zoned':(two%'99','lb','pic 99','move 5 to r','if r numeric display "n" else display "x" end-if'),
'number, COMP-5':(two%'s9(4) comp-5','lb','pic s9(4) comp-5','move 5 to r','if r = 0 display "z" else display "x" end-if'),
'edited item':(two%'xxbx','lb','pic xxbx','move "abc" to r','display r'),
'element, subscript in an item':('01 lg.\n   03 e pic xx occurs 4.\n','e(i)',*T(2)),
'element of two subscripts':('01 lg.\n   03 d occurs 2.\n      05 e pic xx occurs 2.\n','e(1 i)',*T(2)),
'part, literal start':('01 lg pic x(8).\n','lg(3:2)',*T(2)),
'part, start in an item':('01 lg pic x(8).\n','lg(i:2)',*T(2)),
'part of an element, start in an item':('01 lg.\n   03 e pic x(4) occurs 2.\n','e(1)(i:2)',*T(2)),
'group':('01 lg.\n   03 la pic x(2).\n   03 lb pic x(2).\n','lg',*T(4)),
'group of varying length':('01 lg.\n   03 e pic x occurs 1 to 4 depending on i.\n','lg',*T(4)),
'element of OCCURS UNBOUNDED':('01 lg.\n   03 e pic xx occurs 1 to unbounded depending on i.\n','e(i)',*T(2)),
'part of an element of OCCURS UNBOUNDED':('01 lg.\n   03 e pic xxx occurs 1 to unbounded depending on i.\n','e(i)(j:2)',*T(2)),
'REDEFINES in the record':('01 lg.\n   03 la pic x(4).\n   03 lb redefines la pic x(2).\n','lb',*T(2)),
'RENAMES of several items':(two%'x(2)'+'66 lr renames la thru lb.\n','lr',*T(4)),
'RENAMES of one text':(two%'x(2)'+'66 lr renames lb.\n','lr',*T(2)),
'RENAMES of one number':(two%'99'+'66 lr renames lb.\n','lr','pic 99','move 5 to r','if r numeric display "n" else display "x" end-if'),
'RENAMES of a group':('01 lg.\n   03 la pic x(1).\n   03 lb.\n      05 lc pic x(3).\n66 lr renames lb.\n','lr',*T(3)),
'part of RENAMES, literal start':(two%'x(2)'+'66 lr renames la thru lb.\n','lr(2:2)',*T(2)),
'part of RENAMES, start in an item':(two%'x(2)'+'66 lr renames la thru lb.\n','lr(i:2)',*T(2)),
'pointer':('01 lg pointer.\n','lg','pointer','set r to null','if r = null display "z" else display "x" end-if'),
'object reference':('01 lg object reference.\n','lg','object reference','set r to null','if r = null display "z" else display "x" end-if'),
'national item':(two%'n(1) national','lb','pic n(1) national','move spaces to r','if r = spaces display "s" else display "x" end-if'),
}
ITEMS=[k for k in items if k in sys.argv[1:]] or list(items)
does=['stores','names','never names']
states={'no address':'set address of lg to null','too short':'set address of lg to address of w1','there':'set address of lg to address of w'}
hows=['CALL','INVOKE']
def prog(i,do,s,h):
    rec,name,desc,put,show=items[i]
    body={'stores':put,'names':show,'never names':'continue'}[do]
    st='call "S" returning '+name if h=='CALL' else 'invoke k "m" returning '+name
    w='x(12) value low-values' 
    main=f'''identification division.
program-id. M.
environment division.
object section.
class-control.
k is class "k".
data division.
working-storage section.
01 i pic 9 value 2.
01 j pic 9 value 2.
01 w1 pic x value "w".
01 w pic {w}.
linkage section.
{rec}procedure division.
{states[s]}
display "in"
{st}
display "after " w
stop run.
end program M.
'''
    if h=='INVOKE': return main+f'''class-id. K inherits from base.
object section.
class-control.
k is class "k"
base is class "base".
class-object.
method-id. "m".
linkage section.
01 r {desc}.
procedure division returning r.
display "callee" {body} exit method.
end method "m".
end class-object.
end class K.
'''
    return main+f'''identification division.
program-id. S.
data division.
linkage section.
01 r {desc}.
procedure division returning r.
display "callee" {body} goback.
end program S.
'''
def x(a,d): return subprocess.run(a,capture_output=True,cwd=d,stdin=subprocess.DEVNULL)
def one(t):
    n,(i,do,s,h)=t; d=f'{D}/{n}'; os.makedirs(d); open(d+'/m.cbl','w').write(prog(i,do,s,h))
    a=['--format','FREE','--dialect','MF','--rules',D+'/r.toml','m.cbl']
    r=x([C,'run',*a],d); m=x([C,'compile',*a,'-o','p'],d); c=x(['./p'],d) if m.returncode==0 else m
    j=x([C,'java',*a,'-o','j'],d); refused=j.returncode!=0; bad=False
    if not refused:
        m=x(['bash','-c','javac -J-XX:TieredStopAtLevel=1 -J-XX:-UsePerfData -nowarn -encoding UTF-8 -d . *.java'],d+'/j'); bad=m.returncode!=0
        j=m if bad else x(['java','-XX:TieredStopAtLevel=1','-XX:-UsePerfData','-cp','.','M'],d+'/j')
    def f(o): return ('refused' if not o.stdout else 'goes on' if b'after' in o.stdout else 'program ran, then stops' if b'callee' in o.stdout else 'stops before')
    last=lambda o:([l for l in o.stderr.decode(errors='replace').strip().splitlines() if 'What the' not in l and 'error' not in l[-9:]] or [''])[-1][:150].replace('\t',' ')
    fj='NO JAVAC' if bad else 'refused' if refused else f(j)
    same = 'same' if (r.stdout,min(r.returncode,3))==(c.stdout,min(c.returncode,3))==(j.stdout,min(j.returncode,3)) and not bad else 'refused' if refused else 'DIFFERS'
    return '\t'.join([i,do,s,h,f(r),f(c),fj,same,last(r),last(j)])
with ThreadPoolExecutor(int(os.environ.get('N','12'))) as e:
    for l in e.map(one,enumerate(itertools.product(ITEMS,does,states,hows))): print('ROW\t'+l,flush=True)

import glob
for f in sorted(glob.glob(os.path.expanduser('~/t/v/*.cbl'))):
    src=open(f).read(); prog=lambda *a:src
    print('V\t'+os.path.basename(f)+'\t'+one((os.path.basename(f),('','','no address','CALL')))[13:],flush=True)
