# rows.py: the rule against the rows. The rule is "what MOVE from the item to the parameter does", so the model of a row is the program with the
# written MOVE (-mv), or, for the order of the operands, the CHAIN after MOVEs of all operands to items of their own (-md). Today's CHAIN beside it.
import sys, io, contextlib
from mx import *
import ex; from ex import two, RX, AB, PQ, PQR
def lines(*k): return '\n'.join(k)
T=[]
def t(row,n,d,ws,pre,a,l,q): T.append((row,n)); two(n,d,ws,pre,a,l,q)
t(2010,'w1','','01 A PIC S9(3) VALUE -12.','','A','01 P.\n 05 Q PIC S9(3).','Q')
t(2010,'w2','','01 A PIC S9(5) COMP-3 VALUE 12345.','','A','01 P.\n 05 Q PIC S9(5) COMP-3.','Q')
t(2010,'w3','','01 A PIC S9(9) COMP-5 VALUE 1.','','A','01 P.\n 05 Q PIC S9(9) COMP-5.','Q')
t(2010,'w4','','01 A COMP-2 VALUE 1.5.','','A','01 P.\n 05 Q COMP-2.','Q')
t(2010,'w5','','01 A COMP-1 VALUE 1.5.','','A','01 P.\n 05 Q COMP-1.','Q')
t(2011,'w6','','01 A.\n 05 B PIC X(3) VALUE "7  ".','','A','01 P PIC 9(3).','P')
t(2011,'w7','','01 A.\n 05 B PIC S9(5) COMP-3 VALUE 12345.','','A','01 P PIC S9(5) COMP-3.','P')
t(2011,'w8','','01 A.\n 05 B PIC S9(9) COMP-5 VALUE 1.','','A','01 P PIC S9(9) COMP-5.','P')
t(2011,'w9','','01 A.\n 05 B PIC X(3) VALUE "123".','','A','01 P PIC ZZ9.99.','P')
t(2011,'w10','','01 A.\n 05 B COMP-2 VALUE 1.5.','','A','01 P COMP-2.','P')
for r,s,k in [(2012,'xpart','n5'),(2012,'gpart','n5'),(2012,'g66one','n5'),(2012,'gtab','n5'),(2012,'godo','n5')]: T.append((r,s+'-'+k)); make(s,k)
T+= [(2013,'g-odosn'),(2013,'godo-edx')]
t(2014,'w11','','01 A PIC +9.9E+99.','MOVE 12 TO A\n ','A','01 P.\n 05 Q PIC X(10).','Q')
t(2014,'w12','','01 A.\n 05 B PIC X(8) VALUE "+1.2E+01".','','A','01 P PIC +9.9E+99.','P')
t(2017,'g-odor','','01 A.\n 05 N PIC 9 VALUE 4.\n 05 B PIC X(4) VALUE "wxyz".','','A','01 P.\n 05 PN PIC 9.\n 05 PB PIC X OCCURS 1 TO 5 DEPENDING ON PN.','P')
for r,ps in [(2020,['f2-x5','f1-just5','f2-edx','f1-alpha5']),(2021,['dec-x5','dec-just5','dec-edx']),(2022,['n3-alpha5','s3-alpha5','ed-alpha5','alpha-n5','alpha-ed']),(2023,['x3-f2','xpart-f1','ed-f2']),(2024,['long-x5','long-grp','long-edx','long-ef','long-n5']),(2025,['eight-just5','eight-edx','eight-ef','eight-grp','eight-n5']),(2027,['g-obj','g-objx','g-xobj']),(2028,['x3-ptr','grp-ptr','n3-ptr']),(2030,['d-rm']),(2031,['d-rmpack']),(2032,['d-sign']),(2033,['d-de','d-de-ed']),(2034,['d-debad','d-depoint']),(2035,['d-hostbad','d-hostgrp','d-hostnum','d-hostok','d-hostx','g-os390']),(2036,['d-hostsp']),(2037,['d-acu','d-acuneg','d-acux','d-acudia','d-acugrp','d-acucomp','d-acuxbad']),(2042,['x3-just5','x3-n5','x3-ed','n3-x5','f2-dec','nn','pack-five'])]:
    T+=[(r,p) for p in ps if p!='nn']
def raw(n,x): open(f'mx/{n}.cbl','w').write(x)
MD=[]
def md(row,n,chain,model): MD.append((row,n)); raw(n+'-ch',chain); raw(n+'-md',model)
def m(n,ws,l,u,b): return P(n,ws,l,u,b)
X='01 X1 PIC X(3).\n01 X2 PIC X(3).\n01 X3 PIC X(3).'
M2=P('M',AB,'','','CHAIN "S" USING A B'); T2=P('T','',PQ,' USING P Q','DISPLAY "T " P "/" Q'); T3=P('T','',PQR,' USING P Q R','DISPLAY "T " P "/" Q "/" R')
md(2018,'o-swap',M2+P('S',X,PQ,' USING P Q','CHAIN "T" USING Q P')+T2, M2+P('S',X,PQ,' USING P Q','MOVE Q TO X1 MOVE P TO X2 CHAIN "T" USING X1 X2')+T2)
M3=P('M',AB,'','','CHAIN "S" USING A B C')
md(2018,'o-rot',M3+P('S',X,PQR,' USING P Q R','CHAIN "T" USING R P Q')+T3, M3+P('S',X,PQR,' USING P Q R','MOVE R TO X1 MOVE P TO X2 MOVE Q TO X3 CHAIN "T" USING X1 X2 X3')+T3)
md(2018,'o-one',M2+P('S',X,PQ,' USING P Q','CHAIN "T" USING Q Q')+T2, M2+P('S',X,PQ,' USING P Q','MOVE Q TO X1 MOVE Q TO X2 CHAIN "T" USING X1 X2')+T2)
S=P('S','',PQ,' USING P Q','DISPLAY "S " P "/" Q\n IF P = "abc" CALL "U" USING P Q END-IF')
md(2019,'o-back',M2+S+P('U',X,PQ,' USING P Q','CHAIN "S" USING Q P'),M2+S+P('U',X,PQ,' USING P Q','MOVE Q TO X1 MOVE P TO X2 CHAIN "S" USING X1 X2'))
if __name__=='__main__':
    for w in ('run','compile'):
        J=[(r,n,k) for r,n in T for k in ('-ch','-mv')]+[(r,n,k) for r,n in MD for k in ('-ch','-md')]
        with cf.ThreadPoolExecutor(2) as x: res=list(x.map(lambda j:go(j[1]+j[2],w),J))
        for i in range(0,len(J),2):
            r,n,_=J[i]; print(f'CALLS-{r}\t{w}\t{n}\ttoday: {" ".join(res[i])[:230]}\trule: {" ".join(res[i+1])[:330]}',flush=True)
