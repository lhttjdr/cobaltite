# ex5.py: the remedy of each binary type with its largest and smallest value: over an item of all its digits to X(22). z-..0 is today's CHAIN.
from mx import *
D=[('char','BINARY-CHAR',3,(127,-128)),('charu','BINARY-CHAR UNSIGNED',3,(255,0)),('short','BINARY-SHORT',5,(32767,-32768)),('shortu','BINARY-SHORT UNSIGNED',5,(65535,0)),
('long','BINARY-LONG',10,(2147483647,-2147483648)),('longu','BINARY-LONG UNSIGNED',10,(4294967295,0)),('dbl','BINARY-DOUBLE',19,(9223372036854775807,-9223372036854775808,-1234567890123)),('dblu','BINARY-DOUBLE UNSIGNED',20,(18446744073709551615,0)),
('cx8','PIC X(8) COMP-X',20,(18446744073709551615,999999999999999999,0)),('cx8-18','PIC X(8) COMP-X',18,(18446744073709551615,999999999999999999)),('c58','PIC X(8) COMP-5',20,(18446744073709551615,0))]
J=[]
for n,u,d,vs in D:
    s='' if 'UNS' in u or 'X(8)' in u else 'S'
    for i,v in enumerate(vs):
        b=(v%2**(8*{'char':1,'charu':1,'short':2,'shortu':2,'long':4,'longu':4}.get(n,8)))
        size={'char':1,'charu':1,'short':2,'shortu':2,'long':4,'longu':4}.get(n,8); h=b.to_bytes(size,'big' if 'COMP-X' in u else 'little').hex().upper()
        ws=f'01 A {u}.\n01 AX REDEFINES A PIC X({size}).\n01 E PIC {s}9({d}).'
        for k,pre,a in (('0','','A'),('','MOVE A TO E\n ','E')):
            f=f'z-{n}-{i}{k}'; open(f'mx/{f}.cbl','w').write(P('M',ws,'','',f'MOVE X"{h}" TO AX\n {pre}CHAIN "S" USING {a}')+P('S','01 Z PIC X.','01 P PIC X(22).',' USING P',show('P'))); J.append((f,u,d,v))
def one(j): return j,go(j[0],'run'),go(j[0],'compile')
with cf.ThreadPoolExecutor(3) as x:
    for (f,u,d,v),r,c in x.map(one,J): 
        t=r[1][1:23].strip() if r[0]=='0' else r[1][:160]; print(f,u,'today' if f[-1]=='0' and len(f.split('-')[-1])==2 else f'over 9({d})','value',v,'|',r[0],t,'| compiled',"same" if r==c else c,'|','EXACT' if r[0]=='0' and t.isdigit() and int(t)==abs(v) else 'NOT THE VALUE')
