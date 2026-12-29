import sys
from ocilib import *
"""The kinds of DISPLAY one by one (the argument is the code): 91 sign leading and separate, 152 trailing and separate, 153 without a sign, 154 trailing in
the digit, 172 leading in the digit. What a fetch, a block, CALL and RETURNING give for a number with more decimals than the item, and one too large."""
t=int(sys.argv[1])
def number(h,kind,precision,scale):
    for a,v in ((17,C.c_ushort(precision)),(16,C.c_short(scale))):
        r=o.OCIAttrSet(h,kind,C.byref(v),0,a,err);assert r==0,e()
def show(way,ps,value,r,ind,b,size): print(' ',way,ps,value,'rc',r,'ind',ind.value,b.raw[:size],'' if b.raw[size:]==b'7'*(64-size) else 'beyond '+repr(b.raw[size:size+12].rstrip(b'7')) ,e() if r else '',flush=True)
def fetched(value,precision,scale):
    size=precision+(t in(91,152))
    h=stmt('SELECT %s FROM DUAL'%value);b=C.create_string_buffer(64);C.memset(b,55,64);ind=C.c_short(77);dh=P()
    r=o.OCIDefineByPos(h,C.byref(dh),err,1,b,size,C.c_ushort(t),C.byref(ind),None,None,0);assert r==0,e()
    number(dh,6,precision,scale)
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0)
    if r in(0,1): r=o.OCIStmtFetch2(h,err,1,2,0,0)
    show('fetch',(precision,scale),value,r,ind,b,size)
def bound(sql,value,precision,scale):
    size=precision+(t in(91,152))
    h=stmt(sql%value);b=C.create_string_buffer(64);C.memset(b,55,64);b[0:size]={91:b'+'+b'0'*precision,152:b'0'*precision+b'+'}.get(t,b'0'*precision)
    ind=C.c_short(0);bh=P()
    r=o.OCIBindByPos(h,C.byref(bh),err,1,b,size,C.c_ushort(t),C.byref(ind),None,None,0,None,0);assert r==0,e()
    number(bh,5,precision,scale)
    r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0)
    show(sql.split()[0],(precision,scale),value,r,ind,b,size)
print('---',t,flush=True)
fetched('0',3,0)
for v in ('0.5','1.5','2.5','3.5','0.51','0.4999','0.9','0.99999','-0.9','0.01','1E-20','-0.5','-1.5','-2.5','9.5','9.6','19.6','99.5','99.9','199.9','990.9','998.5','999.4','999.5','999.9','-999.9','1000','10000'): fetched(v,3,0)
for v in ('0.005','0.015','0.025','0.035','0.045','0.0051','0.0099','0.0001','-0.0099','0.00500000000000000000000000000000000001','1.005','2.675','1.995','9.995','9.999','99.999','0.095','0.099','0.996','1/3','2/3','-2/3','12/7'): fetched(v,5,2)
for v in ('123456789012345678','123456789012345678.6','999999999999999998.7','123456789012345678901'): fetched(v,18,0)
fetched('1234567890123456.789',18,2)
for v in ('1.5','2.5','1.9','-1.9','99.9','-0.4'):
    if t==153 and v[0]=='-': continue
    bound('BEGIN :1 := %s; END;',v,3,0)
    bound('CALL T13_F(%s) INTO :1',v,3,0)
    bound('UPDATE T13 SET K=K WHERE K=1 RETURNING %s INTO :1',v,3,0)
