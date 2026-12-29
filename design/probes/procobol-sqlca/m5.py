"""Which call has the error of row E, by the rows fetched ahead (prefetch) and the rows of a FETCH: 0 is the execution, 1 the first fetch."""
from m1lib import *
def when(sql,n,pre,typ=(INT,2,7),mem=None,scroll=False,times=9,second=None):
    h=stmt(sql);v=C.c_uint(pre);o.OCIAttrSet(h,4,C.byref(v),0,11,err)
    if mem is not None: v=C.c_uint(mem);o.OCIAttrSet(h,4,C.byref(v),0,13,err)
    b=C.create_string_buffer(typ[1]*n);ind=(C.c_short*n)();dh=P()
    assert o.OCIDefineByPos(h,C.byref(dh),err,1,b,typ[1],C.c_ushort(typ[0]),ind,None,None,0)==0,e()
    if second=='L':
        l=C.create_string_buffer(100);d2=P();assert o.OCIDefineByPos(h,C.byref(d2),err,2,l,100,C.c_ushort(8),None,None,None,0)==0,e()
    if second=='C':
        loc=P();o.OCIDescriptorAlloc(env,C.byref(loc),50,C.c_size_t(0),None);d2=P();assert o.OCIDefineByPos(h,C.byref(d2),err,2,C.byref(loc),8,C.c_ushort(112),None,None,None,0)==0,e()
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0x8 if scroll else 0)
    if r not in(0,1): return f'execute {e()[0]}'
    out=[]
    for f in range(times):
        r=o.OCIStmtFetch2(h,err,n,2,0,0);out.append(str(rows(h))if r in(0,1)else f'{rows(h)}:{e()[0]}')
        if r not in(0,1) and len(out)>1 and ':' in out[-2]: break
        if r==100: break
    return ' '.join(out)
if __name__=='__main__':
    ex("CREATE TABLE N5 (K NUMBER, L LONG, C CLOB)");ex("INSERT INTO N5 (K, L, C) SELECT 1, 'a', 'a' FROM DUAL")
    for k in range(2,9): ex(f"INSERT INTO N5 VALUES ({k}, 'a', 'a')")
    for n in (1,2):
        for pre in (0,1,2,3,5):
            for bad in (1,2,3,4,5,6,8): print('FETCH of',n,'prefetch',pre,'error in row',bad,'|',when(f"SELECT 10/(K-{bad}) FROM N5",n,pre))
    for pre in (0,1,3):
        for bad in (1,2,4): print('scrollable, prefetch',pre,'error in row',bad,'|',when(f"SELECT 10/(K-{bad}) FROM N5",1,pre,scroll=True))
    for mem in (0,1,100,100000):
        for pre in (0,1): print('prefetch',pre,'memory',mem,'error in row 4','|',when("SELECT 10/(K-4) FROM N5",1,pre,mem=mem))
    for q in ("L","C"):
        for pre in (0,1,3): print('with the column',q,'prefetch',pre,'error in row 1','|',when(f"SELECT 10/(K-1), {q} FROM N5",1,pre,second=q))
    ex("DROP TABLE N5 PURGE")
