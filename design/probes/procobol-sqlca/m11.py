from ocilib import *
import struct
"""Whether a DECIMAL or DISPLAY with a scale is cut or rounded by each way a value comes back in a bind variable: a block, CALL of a procedure, CALL
of a function INTO, and RETURNING; beside it the same value fetched."""
def title(t): print('---',t)
NAMES={INT:'INTEGER',PDN:'DECIMAL',DIS:'DISPLAY'}
def scale(h,kind,scaled):
    for a,v in ((17,C.c_ushort(scaled[0])),(16,C.c_short(scaled[1]))):
        r=o.OCIAttrSet(h,kind,C.byref(v),0,a,err);assert r==0,e()
def run(sql):
    r=o.OCIStmtExecute(svc,stmt(sql),err,1,0,None,None,0)
    if r: print(sql,e())
def out(way,sql,t,size,scaled,start):
    """one bind variable, with `start` in it before"""
    h=stmt(sql);b=C.create_string_buffer(start,size);ind=C.c_short(0);bh=P()
    r=o.OCIBindByPos(h,C.byref(bh),err,1,b,size,C.c_ushort(t),C.byref(ind),None,None,0,None,0);assert r==0,e()
    if scaled: scale(bh,5,scaled)
    r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0)
    print(' ',way,NAMES[t],scaled or '',sql,'rc',r,'ind',ind.value,b.raw if t==DIS else b.raw.hex(' '),*(e() if r else ('',)))
IN=C.CFUNCTYPE(C.c_int,P,P,C.c_uint,C.c_uint,C.POINTER(P),C.POINTER(C.c_uint),C.POINTER(C.c_ubyte),C.POINTER(P))
OUT=C.CFUNCTYPE(C.c_int,P,P,C.c_uint,C.c_uint,C.POINTER(P),C.POINTER(P),C.POINTER(C.c_ubyte),C.POINTER(P),C.POINTER(P))
def returning(value,t,size,scaled):
    """OCI_DATA_AT_EXEC with callbacks, as RETURNING asks for"""
    h=stmt('INSERT INTO T0912_M11 VALUES (%s) RETURNING V INTO :1'%value);b=C.create_string_buffer(b'7'*size,size);bh=P()
    ind=C.c_short(77);n=C.c_uint(size);rc=C.c_ushort(0);null=C.c_short(-1)
    @IN
    def give(x,y,i,j,buf,length,piece,indp):
        buf[0]=None;length[0]=0;piece[0]=0;indp[0]=C.cast(C.byref(null),P);return -24200
    @OUT
    def take(x,y,i,j,buf,length,piece,indp,rcp):
        buf[0]=C.cast(b,P);length[0]=C.cast(C.byref(n),P);piece[0]=0;indp[0]=C.cast(C.byref(ind),P);rcp[0]=C.cast(C.byref(rc),P);return -24200
    r=o.OCIBindByPos(h,C.byref(bh),err,1,None,size,C.c_ushort(t),None,None,None,0,None,2);assert r==0,e()
    if scaled: scale(bh,5,scaled)
    r=o.OCIBindDynamic(bh,err,None,give,None,take);assert r==0,e()
    r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0)
    print('  RETURNING',NAMES[t],scaled or '',value,'rc',r,'ind',ind.value,b.raw if t==DIS else b.raw.hex(' '),*(e() if r else ('',)))
def fetched(value,t,size,scaled):
    h=stmt('SELECT %s FROM DUAL'%value);b=C.create_string_buffer(b'7'*size,size);ind=C.c_short(77);dh=P()
    r=o.OCIDefineByPos(h,C.byref(dh),err,1,b,size,C.c_ushort(t),C.byref(ind),None,None,0);assert r==0,e()
    if scaled: scale(dh,6,scaled)
    o.OCIStmtExecute(svc,h,err,0,0,None,None,0);r=o.OCIStmtFetch2(h,err,1,2,0,0)
    print('  fetched',NAMES[t],scaled or '',value,'rc',r,'ind',ind.value,b.raw if t==DIS else b.raw.hex(' '),*(e() if r else ('',)))
run('CREATE TABLE T0912_M11 (V NUMBER)')
run('CREATE FUNCTION T0912_F(A NUMBER) RETURN NUMBER IS BEGIN RETURN A; END;')
START={INT:b'\0\0',PDN:b'\0\0\x0c',DIS:b'+00000'}
for t,size,scaled in ((INT,2,None),(PDN,3,(5,2)),(DIS,6,(5,2))):
    title(NAMES[t])
    for v in ('1.999','-1.999','1.995','2/3','-0.004','-0.005','999.999','1000'):
        fetched(v,t,size,scaled)
        out('block','BEGIN :1 := %s; END;'%v,t,size,scaled,START[t])
        run('CREATE OR REPLACE PROCEDURE T0912_P(A OUT NUMBER) IS BEGIN A := %s; END;'%v)
        out('block, procedure','BEGIN T0912_P(:1); END;',t,size,scaled,START[t])
        out('block, SELECT INTO','BEGIN SELECT %s INTO :1 FROM DUAL; END;'%v,t,size,scaled,START[t])
        out('block, variable','DECLARE V NUMBER := %s; BEGIN :1 := V; END;'%v,t,size,scaled,START[t])
        out('CALL','CALL T0912_P(:1)',t,size,scaled,START[t])
        out('CALL INTO','CALL T0912_F(%s) INTO :1'%v,t,size,scaled,START[t])
        returning(v,t,size,scaled)
for x in ('TABLE T0912_M11 PURGE','FUNCTION T0912_F','PROCEDURE T0912_P'): run('DROP '+x)
