# All combinations in three ways: how called x item x state of its storage (Micro Focus, header with RETURNING).
import subprocess,os,sys,shutil,itertools
from concurrent.futures import ThreadPoolExecutor
C=os.path.expanduser('~/t/debug/cobaltite'); D=os.path.expanduser('~/t/tmp/matrix'); shutil.rmtree(D,ignore_errors=True); os.makedirs(D)
open(D+'/r.toml','w').write("format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n")
hows={'literal':'call "S" {u} {v}','name in an item':'call n {u} {v}','pointer':'set pp to entry "S" call pp {u} {v}','INVOKE':'invoke k "m" {u} {v}'}
# item: record, the item as written, its description in the header, the value put there
items={'whole elementary item':('01 lg pic x(4).','lg','pic x(4)','move "abcd" to r'),
'element of a table':('01 lg.\n   03 e pic xx occurs 4.','e(i)','pic xx','move "ab" to r'),
'part':('01 lg pic x(8).','lg(i:2)','pic xx','move "ab" to r'),
'group of varying length':('01 lg.\n   03 e pic x occurs 1 to 4 depending on i.','lg','pic x(4)','move "abcd" to r'),
'pointer':('01 lg pointer.','lg','pointer','set r to null'),
'object reference':('01 lg object reference.','lg','object reference','set r to null')}
states={'no address':'set address of lg to null','storage gone':'call "CBL_ALLOC_MEM" using p by value 40 by value 0 set address of lg to p call "CBL_FREE_MEM" using by value p','storage too short':'set address of lg to address of w1','storage there':'set address of lg to address of w'}
def prog(h,i,s,verb):
    rec,name,desc,put=items[i]
    st=hows[h].format(u=verb,v=name)
    main=f'''identification division.
program-id. M.
environment division.
object section.
class-control.
k is class "k".
data division.
working-storage section.
01 i pic 9 value 2.
01 n pic x(4) value "S".
01 p pointer.
01 pp procedure-pointer.
01 w1 pic x value "w".
01 w pic x(8) value low-values.
linkage section.
{rec}
procedure division.
{states[s]}
display "in"
{st}
display "after"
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
display "callee" {put} exit method.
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
display "callee" {put} goback.
end program S.
'''
def x(a,d): return subprocess.run(a,capture_output=True,text=True,cwd=d,stdin=subprocess.DEVNULL)
def one(t):
    n,(h,i,s)=t; verb='giving' if n%2 and h!='INVOKE' else 'returning'
    d=f'{D}/{n}'; os.makedirs(d); open(d+'/m.cbl','w').write(prog(h,i,s,verb))
    a=['--format','FREE','--dialect','MF','--rules',D+'/r.toml','m.cbl']
    r=x([C,'run',*a],d); m=x([C,'compile',*a,'-o','p',*OPT],d); c=x(['./p'],d) if m.returncode==0 else m
    j=x([C,'java',*a,'-o','j'],d)
    if j.returncode==0:
        m=x(['bash','-c','javac -J-XX:TieredStopAtLevel=1 -nowarn -encoding UTF-8 -d . *.java'],d+'/j'); j=x(['java','-XX:TieredStopAtLevel=1','-XX:-UsePerfData','-cp','.','M'],d+'/j') if m.returncode==0 else m
    def f(o): return ('refused' if not o.stdout else 'callee ran' if 'callee' in o.stdout else 'stops before')+f' {min(o.returncode,3)}'+(' to the end' if 'after' in o.stdout else '')
    last=lambda o:(o.stderr.strip().splitlines() or [''])[-1][:170]
    return '\t'.join([h,i+' '+verb.upper(),s,f(r),f(c),f(j),'same' if f(r)==f(c)==f(j) else 'DIFFERS',last(r),last(j)])
OPT=sys.argv[1:]
with ThreadPoolExecutor(8) as e:
    for l in e.map(one,enumerate(itertools.product(hows,items,states))): print('ROW\t'+l,flush=True)
