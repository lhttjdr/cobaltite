# random programs against the rule of the design: receiver x operand x value x start x phrase x -std
import random
src=open('an.py').read().split("bad={}; n=0")[0].replace("ph=='' and RULE32","(ph=='' or ph=='not' and (w in('comp-5','comp-x') or w.startswith('binary-'))) and RULE32").replace("if w in('comp-3','comp-6') and k[0]=='add' and dg+2*dec>=10: return False","if w=='comp-3' and dg+2*dec>=10: return False")
src=src.replace("a=AM[o]","a=AMT").replace("x=5+(","x=ST+(").replace("y=(5+(","y=(ST+(").replace("C={(r,s)","C={} and {(r,s)")
exec(src)
seed=int(sys.argv[1]); N=int(sys.argv[2]); random.seed(seed); os.makedirs('rnd',exist_ok=True); os.chdir('rnd')
RE=[r for r in R if 'pp' not in r and r!='index' and not (r.startswith(('9(10) comp-3','9(12) comp-3','s9(18) comp-3','9(9)v99 comp-3','s9(9)v99 comp-3')))]
OPD={'D4':('pic 9(4)',(0,1,7,99,250,9999)),'DS':('pic s9(9) comp-3',(-1,-7,999,-99999,123456789,-999999999)),'DU7':('pic 9(9) comp-5',(1,7,300,2147483647,2147483648,4294967295)),'DUB':('binary-long unsigned',(5,4000000000)),'DL7':('pic s9(10)',(-7,7,9999999999,-300)),'7':(None,(1,7,-3,40000,-2147483648,2147483647)),'2147483648':(None,(2147483648,-2147483649))}
def one(i):
    rr=random.Random(seed*100000+i); r=rr.choice(RE); std=rr.choice(['default','mf','ibm','mvs','rm','bs2000']); o=rr.choice(list(OPD)); decl,vals=OPD[o]; a=rr.choice(vals); st=rr.choice([0,1,5,90]); v=rr.choice(['add','subtract']); ph=rr.choice(['','','not','on','rounded'])
    t='D' if decl else str(a); pt=PH[ph]
    s=f"identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 G.\n 05 N {R[r]}.\n01 D {decl or 'pic 9'}.\n01 S pic s9(12) sign leading separate.\n01 DR redefines D pic x(4).\nprocedure division.\nmove {st} to N\n"
    if decl and 'comp-5' in decl or decl=='binary-long unsigned': s+=f"move x'{(a&0xFFFFFFFF).to_bytes(4,'little').hex()}' to DR\n"
    elif decl: s+=f"move {a} to D\n"
    s=s.replace("01 DR redefines D pic x(4).\n","" if not decl or not('comp-5' in decl or 'binary' in decl) else "01 DR redefines D pic x(4).\n")
    s+=f"{v} {t} {'from' if v=='subtract' else 'to'} N{' rounded' if pt=='R' else pt}{(' end-'+v) if pt and pt!='R' else ''}\ndisplay function hex-of (G)\nstop run.\n"
    n=f'r{seed}_{i}'; open(n+'.cbl','w').write(s); c,out,e=run([COBC,'-x','-free','-w','-std='+std,'-o',n+'.exe',n+'.cbl'])
    if c: os.remove(n+'.cbl'); return None
    h=run(['./'+n+'.exe'])[1].strip()
    for q in('.exe','.cbl'): os.remove(n+q)
    return r,std,(v,o,ph),a,st,h
import collections
cnt=collections.Counter(); bad=[]
with ThreadPoolExecutor(4) as ex:
    for x in ex.map(one,range(N)):
        if not x: cnt['refused by cobc']+=1; continue
        r,std,k,AMT,ST,h=x; s,w,dec,p,dg=attrs(r); by=len(h)//2; g=val(r,h,std); e,why=predict(r,std,k,by); isb=w in('comp-5','comp-x') or w.startswith('binary-') or cls(w)=='comp'
        if why=='abs' and (isb and abs(e)>=1<<(8*by-s) or (cls(w)=='comp' or not isb) and dg and abs(e)>=10**(dg+2*dec)): cnt['too large']+=1; continue
        if isinstance(g,float) and g!=e and abs(g-e)<1000 and abs(e)>1e6: g=e
        if g is None: cnt['not read (COMP-1 of two bytes)']+=1; continue
        cnt[why+(' like the rule' if g==e else ' UNLIKE')]+=1
        if g!=e: bad.append((r,std,k,AMT,'start',ST,'cobc',g,'rule',e))
print('seed',seed,dict(cnt)); [print('  ',b) for b in bad]
