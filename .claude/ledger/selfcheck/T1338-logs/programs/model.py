# model.py <binary> <n> <seed>: random programs; a statement which is accepted must give the same by both orders (made with MOVE)
import random,subprocess,sys,os,concurrent.futures as cf
B,N,seed=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); random.seed(seed)
H="IDENTIFICATION DIVISION.\n"; REP="ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION CHANGE FUNCTION ONE.\n"
FN=H+"FUNCTION-ID. CHANGE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC 9(4).\n01 R PIC 9(4).\nPROCEDURE DIVISION USING P RETURNING R.\n    ADD 1 TO P.\n    MOVE P TO R.\n    GOBACK.\nEND FUNCTION CHANGE.\n"+H+"FUNCTION-ID. ONE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC 9(4).\n01 R PIC 9(4).\nPROCEDURE DIVISION USING P RETURNING R.\n    COMPUTE R = P + 1.\n    GOBACK.\nEND FUNCTION ONE.\n"
def make():
    ways=['sub','inner','again','based']; way=random.choice(ways); r=random.choice
    t=[r(['T1','T2','E1']) for _ in 'ab']
    sub_names=['K1','K2','E1','E3','LS','LA','LB','X1']
    inner_names=['K1','K2','E1','E3','LA','F1','N1','IA','IB','G1']
    pre=''; body=''; give=[]
    # things given away in SUB at random, on a path which runs
    for _ in range(r([0,0,1])): give.append(r(['K1','K2','LS','E1']))
    gives=''.join(f'    CALL "NOP" USING {g}.\n' for g in give)
    sets=''; names=sub_names
    if way=='based': sets=f"    SET ADDRESS OF LC TO ADDRESS OF {r(['K1','K2','E1','LS'])}.\n"; names=sub_names+['LC','LC']
    if way=='inner': names=inner_names
    op,arg=r(names),r(names); shape=r(['plain','plain','one','recv','tell'])
    if shape=='tell' : pass
    def st(v):
        o=f'ONE ({op})' if shape=='one' else op
        if shape in('plain','one'):
            return [f"    COMPUTE Z = {o} + CHANGE ({arg}).\n",f"    MOVE {o} TO A.\n    COMPUTE Z = A + CHANGE ({arg}).\n",f"    MOVE CHANGE ({arg}) TO A.\n    COMPUTE Z = {o} + A.\n"][v]
        if shape=='recv':
            return [f"    ADD CHANGE ({arg}) TO {op}.\n    MOVE {op} TO Z.\n",f"    MOVE {op} TO A.\n    MOVE CHANGE ({arg}) TO A2.\n    COMPUTE {op} = A + A2.\n    MOVE {op} TO Z.\n",f"    MOVE CHANGE ({arg}) TO A2.\n    MOVE {op} TO A.\n    COMPUTE {op} = A + A2.\n    MOVE {op} TO Z.\n"][v]
        return [f"    MOVE CHANGE ({arg}) TO T ({op}).\n    PERFORM SUMT.\n",f"    MOVE {op} TO A.\n    MOVE CHANGE ({arg}) TO T (A).\n    PERFORM SUMT.\n",f"    MOVE CHANGE ({arg}) TO A2.\n    MOVE A2 TO T ({op}).\n    PERFORM SUMT.\n"][v]
    work="01 Z PIC 9(8).\n01 A PIC 9(4).\n01 A2 PIC 9(4).\n01 TAB.\n  05 T PIC 9(4) OCCURS 60 VALUE 0.\n01 TX PIC 99.\n"
    sumt="SUMT.\n    MOVE 0 TO Z.\n    PERFORM VARYING TX FROM 1 BY 1 UNTIL TX > 60\n        COMPUTE Z = Z + TX * T (TX)\n    END-PERFORM.\n"
    def text(v):
        s=st(v); show='    DISPLAY Z.\n'
        inner=''
        main=gives+sets
        if way in('sub','based'): main+=s+show+'    GOBACK.\n'+sumt
        elif way=='again': main+='    IF LK = "A" CALL "B" USING '+' '.join(ag)+' GOBACK END-IF.\n'+s+show+'    GOBACK.\n'+sumt
        else:
            main+=f'    CALL "INNER" USING {ia[0]} {ia[1]}.\n    GOBACK.\n'
            inner=H+'PROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E EXTERNAL.\n  05 F1 PIC 9(4).\n  05 F3 PIC 9(4).\n01 N1 PIC 9(4) VALUE 33.\n'+work+'LINKAGE SECTION.\n01 IA PIC 9(4).\n01 IB PIC 9(4).\nPROCEDURE DIVISION USING IA IB.\nP0.\n'+s+show+'    GOBACK.\n'+sumt+'END PROGRAM INNER.\n'
        top=H+'PROGRAM-ID. TOP.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E EXTERNAL.\n  05 E1 PIC 9(4).\n  05 E3 PIC 9(4).\n01 T1 PIC 9(4) VALUE 5.\n01 T2 PIC 9(4) VALUE 9.\n01 M PIC X VALUE "A".\nPROCEDURE DIVISION.\n    MOVE 13 TO E1. MOVE 17 TO E3.\n    CALL "SUB" USING '+' '.join(t)+' M.\n    STOP RUN.\nEND PROGRAM TOP.\n'
        loc='LOCAL-STORAGE SECTION.\n01 LS PIC 9(4) VALUE 21.\n'
        sub=H+'PROGRAM-ID. SUB.\n'+REP+'DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E EXTERNAL GLOBAL.\n  05 E1 PIC 9(4).\n  05 E3 PIC 9(4).\n01 K1 PIC 9(4) GLOBAL VALUE 25.\n01 GG REDEFINES K1 GLOBAL.\n  05 G1 PIC 9(4).\n01 K2 PIC 9(4) GLOBAL VALUE 29.\n01 X1 PIC 9(4) VALUE 37.\n'+work+loc+'LINKAGE SECTION.\n01 LA PIC 9(4) GLOBAL.\n01 LB PIC 9(4).\n01 LK PIC X.\n01 LC PIC 9(4).\nPROCEDURE DIVISION USING LA LB LK.\nP0.\n'+main+inner+'END PROGRAM SUB.\n'
        rest=H+'PROGRAM-ID. NOP.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC 9(4).\nPROCEDURE DIVISION USING L.\n    GOBACK.\nEND PROGRAM NOP.\n'+H+'PROGRAM-ID. B.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 M PIC X VALUE "B".\nLINKAGE SECTION.\n01 L1 PIC 9(4).\n01 L2 PIC 9(4).\nPROCEDURE DIVISION USING L1 L2.\n    CALL "SUB" USING L1 L2 M.\n    GOBACK.\nEND PROGRAM B.\n'
        return FN+top+sub+rest
    ag=[r(['K1','K2','E1','LA','LB','LS','X1']) for _ in 'ab']; ia=[r(['K1','K2','E1','LA','LB','LS','E3']) for _ in 'ab']
    return f'{way} {shape} op={op} arg={arg} t={t} ag={ag if way=="again" else ""} ia={ia if way=="inner" else ""} gives={give}',[text(v) for v in range(3)]
def run(i,src):
    f=f'/dev/shm/m{os.getpid()}_{i}.cbl'; open(f,'w').write(src)
    o=subprocess.run([B,'run','--dialect','mf','--format','free',f],capture_output=True,text=True,stdin=subprocess.DEVNULL,timeout=60); os.remove(f)
    return (o.stdout.strip() or (o.stderr.strip().splitlines() or [''])[-1])[:200]
cases=[make() for _ in range(N)]
with cf.ThreadPoolExecutor(12) as ex: res=list(ex.map(lambda k:[run(f'{k}_{v}',cases[k][1][v]) for v in range(3)],range(N)))
c=dict(same=0,refused_differs=0,refused_same=0,other=0,FAULT=0); shown=0
for (name,src),(a,b,d) in zip(cases,res):
    num=lambda x:x.isdigit()
    if not(num(b) and num(d)): c['other']+=1; k='other'
    elif num(a):
        k='same' if a==b==d else 'FAULT'; c[k]+=1
    elif 'not supported yet: the function' in a: k='refused_differs' if b!=d else 'refused_same'; c[k]+=1
    else: k='other'; c['other']+=1
    if k in('FAULT','other') and shown<12: shown+=1; print(k,name,'|',a,'|',b,'|',d)
    if k=='FAULT' and not os.path.exists('/tmp/fault.cbl'): open('/tmp/fault.cbl','w').write(src[0])
print('programs',N,c)
