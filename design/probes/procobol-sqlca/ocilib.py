#!/usr/bin/env python3
"""T0911: fetches and sends with OCI itself (ctypes), as external types of Table 4-6. Prints rc, indicator, column code, bytes."""
import ctypes as C,sys,os
o=C.CDLL('libclntsh.so')
P=C.c_void_p
env,err,svc=P(),P(),P()
assert o.OCIEnvNlsCreate(C.byref(env),0,None,None,None,None,C.c_size_t(0),None,C.c_ushort(873),C.c_ushort(873))==0
o.OCIHandleAlloc(env,C.byref(err),2,C.c_size_t(0),None)
def e():
    b=C.create_string_buffer(512);c=C.c_int(0);o.OCIErrorGet(err,1,None,C.byref(c),b,512,2);return c.value,b.value.decode('utf8','replace').strip().split('\n')[0]
u=b'T0911';d=b'//localhost:1521/FREEPDB1'
r=o.OCILogon2(env,err,C.byref(svc),u,5,u,5,d,len(d),0)
if r not in(0,1): print(e());sys.exit(1)
def stmt(sql):
    h=P();s=sql.encode();r=o.OCIStmtPrepare2(svc,C.byref(h),err,s,len(s),None,0,1,0);assert r==0,e();return h
def rows(h):
    n=C.c_uint(0);o.OCIAttrGet(h,4,C.byref(n),None,9,err);return n.value
def fetch(sql,*defs,n=1):
    """defs: (type,size,initial byte)"""
    h=stmt(sql);keep=[]
    for i,(t,sz,ini) in enumerate(defs):
        b=C.create_string_buffer(bytes([ini])*(sz*n),sz*n);ind=(C.c_short*n)(*[77]*n);rl=(C.c_ushort*n)();rc=(C.c_ushort*n)()
        dh=P();r=o.OCIDefineByPos(h,C.byref(dh),err,i+1,b,sz,C.c_ushort(t),ind,rl,rc,0);assert r==0,e();keep.append((b,ind,rl,rc,sz))
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0);print('SQL',sql[:90]);
    if r not in(0,1): print('  execute',r,*e());return
    r=o.OCIStmtFetch2(h,err,n,2,0,0);print('  fetch rc',r,'rows',rows(h),*(e() if r else ('',)))
    for b,ind,rl,rc,sz in keep:
        for k in range(n): print('   ind',ind[k],'rlen',rl[k],'rcode',rc[k],b.raw[k*sz:(k+1)*sz])
def send(sql,*binds):
    h=stmt(sql);keep=[]
    for i,(t,raw,ind) in enumerate(binds):
        b=C.create_string_buffer(raw,len(raw));ii=C.c_short(ind);bh=P()
        r=o.OCIBindByPos(h,C.byref(bh),err,i+1,b,len(raw),C.c_ushort(t),C.byref(ii),None,None,0,None,0);assert r==0,e();keep.append((b,ii))
    r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0);print('SEND',sql[:80],'rc',r,'rows',rows(h),*(e() if r else ('',)))
INT,FLT,STR,VNU,PDN,VCS,DIS,AFC,CHR=3,4,5,6,7,9,91,96,1
