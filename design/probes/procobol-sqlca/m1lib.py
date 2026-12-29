from ocilib import *
import ctypes as C
def cur(sql,n,times,*defs,pre=None):
    """opens, then fetches n rows `times` times into the same buffers"""
    h=stmt(sql)
    if pre is not None:
        v=C.c_uint(pre);o.OCIAttrSet(h,4,C.byref(v),0,11,err)
    keep=[]
    for i,(t,sz,ini) in enumerate(defs):
        b=C.create_string_buffer(bytes([ini])*(sz*n),sz*n);ind=(C.c_short*n)(*[77]*n);rl=(C.c_ushort*n)();rc=(C.c_ushort*n)()
        dh=P();r=o.OCIDefineByPos(h,C.byref(dh),err,i+1,b,sz,C.c_ushort(t),ind,rl,rc,0)
        if r: print('  define',i+1,r,*e());
        keep.append((b,ind,rl,rc,sz))
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0);print('CUR n',n,'prefetch',pre,sql[:110]);print('  execute',r,*(e() if r else ('',)))
    if r not in(0,1): return
    for f in range(times):
        r=o.OCIStmtFetch2(h,err,n,2,0,0);print('  fetch',f+1,'rc',r,'rows',rows(h),*(e() if r else ('',)))
        print('     ',[[(ind[k],rc[k],b.raw[k*sz:(k+1)*sz]) for k in range(n)] for b,ind,rl,rc,sz in keep])
def ex(sql):
    h=stmt(sql);r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0);print('EXEC',sql[:110],'| rc',r,'rows',rows(h),*(e() if r else ('',)))
