# gen4.py <n> <folder>: random programs with sections, paragraphs and every kind of edge, of which much is not executed
import random,sys,os
N=int(sys.argv[1]); out=sys.argv[2]; os.makedirs(out,exist_ok=True)
for z in range(N):
    R=random.Random(1000+z); L=[]; S=R.randint(3,6); secs=[(f'S{i}',[f'P{i}{j}' for j in range(R.randint(1,5))]) for i in range(S)]
    order=[p for s,ps in secs for p in ps]; bad=R.random()
    def e(ind,t): L.append(' '*(11+ind*2)+t)
    def later(p): return order[order.index(p)+1:]
    def cond():
        return R.choice(['A = 1','B > 2','C < 3','A = B','X(2) = 1','C = 9','A = 1 AND B = 5','NOT A = 1','X(3) = 7 OR B = 1'])
    def expr(ind,p,d):
        k=R.random(); t=later(p); ls=[q for q,ps in secs if order.index(ps[0])>order.index(p)]
        if k<.18: e(ind,f"DISPLAY '{p}{R.randint(0,99)}'")
        elif k<.30: e(ind,f"MOVE {R.randint(0,9)} TO {R.choice('ABC')}")
        elif k<.34: e(ind,'CONTINUE')
        elif k<.50 and d<3:
            e(ind,f'IF {cond()}'); [expr(ind+1,p,d+1) for _ in range(R.randint(1,2))]
            if R.random()<.5: e(ind,'ELSE'); [expr(ind+1,p,d+1) for _ in range(R.randint(1,2))]
            e(ind,'END-IF')
        elif k<.60 and d<3:
            m=R.random()<.5; e(ind,'EVALUATE TRUE' if m else 'EVALUATE A')
            for _ in range(R.randint(1,3)):
                e(ind+1,'WHEN '+(cond() if m else str(R.randint(0,5))))
                if R.random()<.2: e(ind+1,'WHEN '+(cond() if m else str(R.randint(6,9))))
                [expr(ind+2,p,d+1) for _ in range(R.randint(1,2))]
            if R.random()<.5: e(ind+1,'WHEN OTHER'); expr(ind+2,p,d+1)
            e(ind,'END-EVALUATE')
        elif k<.74 and t:
            q=R.choice(t[:6]); w=R.random()
            if w<.6: e(ind,f'PERFORM {q}')
            elif w<.7: e(ind,f'PERFORM {q} {R.randint(0,2)} TIMES')
            elif w<.8 and ls: e(ind,f'PERFORM {R.choice(ls)}')
            elif w<.9 and ls: e(ind,f'PERFORM {R.choice(ls)} {R.randint(0,1)} TIMES')
            else: e(ind,f'PERFORM {q}'); e(ind+1,f'VARYING J FROM 1 BY 1 UNTIL J > {R.randint(0,2)}')
        elif k<.80 and d<3:
            v=R.random()
            h='PERFORM VARYING I FROM 1 BY 1 UNTIL I > %d'%R.randint(0,2) if v<.4 else 'PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM 1 BY 1 UNTIL J > %d'%R.randint(0,1) if v<.7 else 'PERFORM WITH TEST AFTER VARYING I FROM 1 BY 1 UNTIL I > %d'%R.randint(0,2) if v<.85 else 'PERFORM %d TIMES'%R.randint(0,2)
            [e(ind if x==0 else ind+1,t) for x,t in enumerate(h.replace(' AFTER J','|AFTER J').replace(' VARYING','|VARYING').split('|'))]; e(ind+1,f"DISPLAY 'b{R.randint(0,99)}'"); e(ind,'END-PERFORM')
        elif k<.86:
            e(ind,f'ADD {R.choice([1,9])} TO {R.choice("AB")}'); e(ind+1,f"ON SIZE ERROR DISPLAY 'sz' END-DISPLAY")
            if R.random()<.5: e(ind+1,"NOT ON SIZE ERROR DISPLAY 'ns' END-DISPLAY")
            e(ind,'END-ADD')
        elif k<.90:
            if R.random()<.5: e(ind,'OPEN INPUT F')
            e(ind,'READ F'); e(ind+1,"AT END DISPLAY 'ae' END-DISPLAY"); 
            if R.random()<.5: e(ind+1,"NOT AT END DISPLAY 'na' END-DISPLAY")
            e(ind,'END-READ')
        elif k<.93: e(ind,"CALL 'NONE'"); e(ind+1,"ON EXCEPTION DISPLAY 'ex' END-DISPLAY"); e(ind+1,"NOT ON EXCEPTION DISPLAY 'nx' END-DISPLAY"); e(ind,'END-CALL')
        elif k<.95 and bad<.35: e(ind,'MOVE X(BIG) TO A')
        elif k<.955 and bad>.65: e(ind,'STOP RUN')
        elif k<.96 and bad>.8: e(ind,'EVALUATE TRUE'); e(ind+1,'WHEN A = 1 MOVE 1 TO B'); e(ind+1,'WHEN X(BIG) = 2 MOVE 2 TO B'); e(ind,'END-EVALUATE')
        else: e(ind,"DISPLAY 'z'")
    n=f'G{z:03}'
    H=['       IDENTIFICATION DIVISION.',f'       PROGRAM-ID. {n}.','       ENVIRONMENT DIVISION.','       INPUT-OUTPUT SECTION.','       FILE-CONTROL.',"           SELECT F ASSIGN TO 'in.txt' ORGANIZATION LINE SEQUENTIAL",'               FILE STATUS IS FS.','       DATA DIVISION.','       FILE SECTION.','       FD F.','       01 FR PIC X(3).','       WORKING-STORAGE SECTION.','       01 FS PIC XX.','       01 A PIC 9 VALUE 1.','       01 B PIC 9 VALUE 3.','       01 C PIC 9 VALUE 0.','       01 I PIC 99 VALUE 0.','       01 J PIC 99 VALUE 0.','       01 BIG PIC 99 VALUE 7.','       01 T.','        02 X PIC 9 OCCURS 3 VALUE 1.','       PROCEDURE DIVISION.']
    L+=['       MAIN SECTION.']
    if R.random()<.5: L.append("           DISPLAY 'main'.")
    L.append('       M1.')
    for _ in range(R.randint(1,3)): e(0,f'PERFORM {R.choice(order[:8])}.')
    if R.random()<.5: e(0,f'PERFORM {R.choice(secs)[0]}.')
    alt=R.random()<.5
    if alt:
        x,y=R.sample([q for q,_ in secs],2) if len(secs)>1 else (secs[0][0],)*2
        e(0,'ALTER WALT TO PROCEED TO %s.'%y)
        if R.random()<.5: e(0,'GO TO WALT.')
        else: e(0,'STOP RUN.')
        L.append('       WALT.'); e(0,'GO TO %s.'%x)
    else: e(0,'STOP RUN.')
    for s,ps in secs:
        if R.random()<.3: L.append(f'       E{s} SECTION.')
        L.append(f'       {s} SECTION.')
        if R.random()<.35: e(0,f"DISPLAY '{s}'.")
        for p in ps:
            if R.random()<.1: L.append(f'       N{p}.')
            L.append(f'       {p}.')
            for _ in range(R.randint(1,4)): expr(0,p,0); L[-1]+='.'
    open(f'{out}/{n}.cbl','w').write('\n'.join(H+L)+'\n')
