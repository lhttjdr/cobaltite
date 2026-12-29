# What m17.py left open: more forms of texts, numbers beyond a NUMBER, BINARY_FLOAT, BINARY_DOUBLE, BFILE and JSON into numbers, and a cursor.
import os
source = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'm17.py')).read()
# The definitions of m17.py, without its measurements.
exec(source[:source.index("title('forms')")])
title('forms')
for v in ("'5-'","'1E'","'1E+'","'1.2.3'","'1E1.5'","'+'","'+-5'","'5 -'","'5'||CHR(10)","CHR(10)||'5'","'5'||CHR(13)","'1E125'","'1E127'","'-1E126'","'1E-130'","'1E-200'","'123456789012345678901234567890123456789'","'0.12345678901234567890123456789012345678901'"): one(v,INT,2);one(v,FLT,8)
title('binary numbers')
for t in ('BINARY_FLOAT','BINARY_DOUBLE'):
    for v in ('0.1','1.9','-2.7','1E10','1E30','1E-40',"'INF'","'NAN'"): one("TO_%s(%s)"%(t,v),INT,2);one("TO_%s(%s)"%(t,v),FLT,8)
title('bytes which are no character of AL32UTF8')
for v in ('E38182FF','35FF','FF','35E3'): one("UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('%s'))"%v,INT,2)
title('BFILE and JSON')
for v in ("BFILENAME('D','F')","JSON('[1]')"): one(v,INT,2)
def cursor(sql,steps,ahead=None,variable=False):
    """OPEN without defines, then a FETCH for each step (type, size): None is a FETCH as before, 'open' an OPEN again."""
    if variable:
        # A cursor variable, which a block opens.
        h=P();assert o.OCIHandleAlloc(env,C.byref(h),4,C.c_size_t(0),None)==0;block=stmt('BEGIN OPEN :1 FOR %s; END;'%sql);bh=P()
        r=o.OCIBindByPos(block,C.byref(bh),err,1,C.byref(h),0,C.c_ushort(116),None,None,None,0,None,0);assert r==0,e()
    else: h=stmt(sql)
    if ahead is not None: v=C.c_uint(ahead);assert o.OCIAttrSet(h,4,C.byref(v),0,11,err)==0,e()
    print(' ',sql,'| rows ahead',ahead,'| cursor variable' if variable else '')
    r=o.OCIStmtExecute(svc,block if variable else h,err,1 if variable else 0,0,None,None,0);print('    open',r,*(e() if r else ()))
    for s in steps:
        if s=='open': r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0);print('    open again',r,*(e() if r else ()));continue
        if s:
            t,size=s;b=C.create_string_buffer(b'7'*size,size);ind=C.c_short(77);dh=P()
            r=o.OCIDefineByPos(h,C.byref(dh),err,1,b,size,C.c_ushort(t),C.byref(ind),None,None,0);assert r==0,e()
        else: C.memmove(b,b'7'*size,size);ind.value=77
        r=o.OCIStmtFetch2(h,err,1,2,0,0);print('    fetch',t,'' if s else 'as before','rc',r,'ind',ind.value,b.raw.hex(' '),*(e() if r else ()))
title('a cursor as Pro*COBOL has it: executed by OPEN, defined by FETCH')
D=' FROM (SELECT LEVEL K FROM DUAL CONNECT BY LEVEL <= 3)'
for ahead in (None,0,1,5):
    for v in ('SYSDATE','CAST(NULL AS DATE)',"HEXTORAW('12')","TO_CLOB('1')","'10F'"):
        cursor('SELECT %s%s'%(v,D),((INT,2),None,None,None),ahead)
    for v in ('SYSDATE',"'10F'"): cursor('SELECT %s FROM DUAL WHERE 1 = 0'%v,((INT,2),None),ahead)
    cursor("SELECT DECODE(K,2,'x',TO_CHAR(K))"+D,((INT,2),None,None,None,None),ahead)
    cursor("SELECT DECODE(K,2,'99999',TO_CHAR(K))"+D,((INT,2),None,None,None,None),ahead)
title('after the error: a FETCH into a text, and OPEN again')
for ahead in (None,0,5):
    for v in ("TO_DATE('20261229','YYYYMMDD')","DECODE(K,1,'x',TO_CHAR(K))"):
        cursor('SELECT %s%s'%(v,D),((INT,2),(1,20),None,None,'open',(1,20),(INT,2),None),ahead)
title('ORA-00932 after a good row, then a FETCH into a text')
for ahead in (None,0,5):
    cursor("SELECT TO_DATE('2026122'||K,'YYYYMMDD')"+D,((1,20),(INT,2),None,(1,20),None,None),ahead)
title('the same by a cursor variable')
for ahead in (None,0,5):
    cursor("SELECT TO_DATE('2026122'||K,'YYYYMMDD') D"+D,((INT,2),None,(1,20),(INT,2),None,(1,20),None,None),ahead,True)
    cursor("SELECT TO_DATE('20261229','YYYYMMDD') D FROM DUAL WHERE 1 = 0",((INT,2),None),ahead,True)
    cursor("SELECT DECODE(K,2,'x',TO_CHAR(K)) T"+D,((INT,2),None,None,None),ahead,True)
