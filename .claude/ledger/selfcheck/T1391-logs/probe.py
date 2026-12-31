# Every kind of parameter which a longer record redefines, and beside it the same without the record. usage: probe.py <binary>
import subprocess,sys,os,concurrent.futures as cf
B=sys.argv[1] if len(sys.argv)>1 else '/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
K={'9':('pic 9(3)','pic 9(3) value 123',''),'s9':('pic s9(3)','pic s9(3) value -12',''),'sep':('pic s9(3) sign trailing separate','pic s9(3) value -12',''),'pack':('pic s9(3) comp-3','pic s9(3) value -12',''),
'comp':('pic s9(4) comp','pic s9(3) value -12',''),'comp5':('pic s9(4) comp-5','pic s9(3) value -12',''),'compx':('pic x(2) comp-x','pic 9(3) value 12',''),'long':('binary-long','pic s9(3) value -12',''),
'c1':('comp-1','pic s9(3) value -12',''),'c2':('comp-2','pic s9(3) value -12',''),'ef':('pic +9.9E+99','pic s9(3) value -12',''),'ed':('pic zz9','pic s9(3) value 12',''),'xbx':('pic xbx','pic x(2) value "ab"',''),
'x':('pic x(3)','pic x(5) value "abcde"',''),'xs':('pic x(3)','pic x value "a"',''),'just':('pic x(3) justified','pic x(2) value "ab"',''),'a':('pic a(3)','pic a(2) value "ab"',''),'grp':(None,'pic x(5) value "abcde"',''),'grpn':('G9','pic s9(3) value -12','')}
def prog(n,ws,l,u,b): return f'identification division.\nprogram-id. {n}.\ndata division.\nworking-storage section.\n{ws}\n'+(f'linkage section.\n{l}\n' if l else '')+f'procedure division{u}.\n{b}\nstop run.\nend program {n}.\n'
def desc(k):
    p=K[k][0]
    return '01 p.\n 05 r pic x(3).' if p is None else '01 p.\n 05 r pic s9(3).' if p=='G9' else f'01 p {p}.'
HEX='move function length(p) to z\ndisplay "[" p "] [" q "]"'
def files():
    for k in K:
        for w in ('long','plain'):
            red='\n01 q redefines p pic x(10).' if w=='long' else ''
            body='display "[" %s "]"'%('r' if k=='grpn' else 'p')+('\ndisplay "[" q "]"' if red else '')
            s=prog('S','01 z pic 9(4).',desc(k)+red,' using p',body)
            yield f'chain-{k}-{w}',prog('M','01 a '+K[k][1]+'.','','','chain "S" using a.').replace('stop run.\n','')+s
            yield f'ws-{k}-{w}',prog('M','01 a '+K[k][1]+'.','','','chain "S" using a.').replace('stop run.\n','')+prog('S',desc(k)+red,'',' chaining p',body)
def run(j):
    n,s=j; open(n+'.cbl','w').write(s); out=[]
    r=subprocess.run(['nice',B,'run','--dialect','MF','--format','FREE',n+'.cbl'],capture_output=True); out.append(r)
    m=subprocess.run(['nice',B,'compile','--dialect','MF','--format','FREE',n+'.cbl','-o',n+'.x'],capture_output=True)
    out.append(subprocess.run(['./'+n+'.x'],capture_output=True) if m.returncode==0 else m)
    if os.path.exists(n+'.x'): os.remove(n+'.x')
    def sh(r):
        e=[l for l in r.stderr.decode('latin1').split('\n') if l and not l.startswith(('What','note','thread')) and 'warning' not in l]
        return str(r.returncode)+' '+repr(r.stdout.decode('latin1'))[1:-1].replace('\\n','~')+(' '+e[0][:110] if e else '')
    a,b=map(sh,out); return n,a,('same' if a==b else b)
if __name__=='__main__' and 'probe' in sys.argv[0]:
    with cf.ThreadPoolExecutor(3) as x:
        for t in x.map(run,list(files())): print(' | '.join(t),flush=True)
