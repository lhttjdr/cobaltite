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
for p,q in ((3,0),(5,0),(5,2),(9,2),(1,0)):
    for v in ('0.99','0.995','0.999','0.9949','0.9994','0.9995','0.9999','0.99994','0.99995','0.99999','0.999994','0.999995','0.9999999','0.99999999999','0.9899999999','0.5999999999'):
        fetched(v if not q else v[:2]+'0'*q+v[2:],p,q)
