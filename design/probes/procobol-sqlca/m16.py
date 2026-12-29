from ocilib import *
import struct,random
"""Which FLOAT of 8 and of 4 bytes the client gives for a NUMBER: many numbers by their digits and exponent. Each line: way, number, bytes of the NUMBER, double, float."""
random.seed(16)
V=['0','1/3','-1/3','2/3','12/7','-1.9','-.35','1E125/3','99999999E117','1E-130','1.9','.35','.57','.7','1.13','1.1','123.45','.1','.01','.001','1.999','99.99','18014398509481986','9.9E125','16777217']
V+=['%d.%02d'%(k//100,k%100) for k in range(1,1300)]
V+=['%d.%d'%(k//10,k%10) for k in range(1,400)]
V+=['.%04d'%k for k in range(1,10000,13)]
for d in range(1,41):
    for _ in range(45):
        n=random.randrange(10**(d-1),10**d); s=random.randrange(-8,d+12); 
        V.append('%dE%d'%(n,-s))
for x in range(-128,125):
    for n in (1,7,19,123456789012345): 
        if len(str(n))+x<=125: V.append("%dE%d"%(n,x))
V+=[str(2**k+j) for k in range(20,120,3) for j in(-1,0,1)]
def run(vs,small):
    global KEEP
    for i in range(0,len(vs),400):
        part=vs[i:i+400]
        h=stmt('SELECT COLUMN_VALUE,COLUMN_VALUE,DUMP(COLUMN_VALUE,16) FROM TABLE(SYS.ODCINUMBERLIST(%s))'%','.join(part))
        d=C.create_string_buffer(8);f=C.create_string_buffer(8);t=C.create_string_buffer(200)
        for p,b,n,ty in((1,d,8,4),(2,f,4 if small else 8,4),(3,t,200,5)):
            dh=P();r=o.OCIDefineByPos(h,C.byref(dh),err,p,b,n,C.c_ushort(ty),None,None,None,0);assert r==0,e()
        r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0);assert r in(0,1),e()
        for v in part:
            r=o.OCIStmtFetch2(h,err,1,2,0,0)
            print('fetch',v,t.value.decode().split(': ')[-1].replace(',',' '),d.raw.hex(),f.raw[:4].hex() if small else '-',r,e() if r else '')
V=V[:25]+['-'+v if v[0]!='-' and random.random()<.5 else v for v in V[25:]]
def mag(v):
    from decimal import Decimal; 
    a,*b=v.split('/'); x=abs(Decimal(a)/(Decimal(b[0]) if b else 1)); return x or 1
S=[v for v in V if 2e-38<mag(v)<3e38];L=[v for v in V if not 2e-38<mag(v)<3e38]
run(S,True);run(L,False)
short=V[:25]+V[25:1700:90]
send('CREATE OR REPLACE PROCEDURE M15P(A NUMBER,B OUT NUMBER) IS BEGIN B:=A; END;')
for size in(8,4):
    for way,q in(('block','BEGIN :1 := TO_NUMBER(:2); END;'),('call','CALL M15P(TO_NUMBER(:2),:1)')):
        for v in short:
            if '/' in v or 'E' in v: continue
            h=stmt(q);b=C.create_string_buffer(size);x=C.create_string_buffer(v.encode());ind=C.c_short(-1);bh=P();b2=P()
            r=o.OCIBindByName(h,C.byref(bh),err,b':1',2,b,size,C.c_ushort(4),C.byref(ind),None,None,0,None,0);assert r==0,e()
            r=o.OCIBindByName(h,C.byref(b2),err,b':2',2,x,len(v)+1,C.c_ushort(5),None,None,None,0,None,0);assert r==0,e()
            r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0);print(way,size,v,b.raw.hex(),r,e() if r else '')
            o.OCIStmtRelease(h,err,None,0,0)
send('DROP PROCEDURE M15P')
