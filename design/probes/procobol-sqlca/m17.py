from ocilib import *
"""Texts, dates and other types into numbers beside m10.py: forms, names in the text of ORA-03400, NULL, no row, a later column and row."""
def title(t): print('---',t)
def one(value,t,size,scaled=None,rest=' FROM DUAL'):
    h=stmt('SELECT %s%s'%(value,rest));b=C.create_string_buffer(b'7'*size,size);ind=C.c_short(77);rl=C.c_ushort();rc=C.c_ushort();dh=P()
    r=o.OCIDefineByPos(h,C.byref(dh),err,1,b,size,C.c_ushort(t),C.byref(ind),C.byref(rl),C.byref(rc),0);assert r==0,e()
    if scaled:
        for a,v in ((17,C.c_ushort(scaled[0])),(16,C.c_short(scaled[1]))): assert o.OCIAttrSet(dh,6,C.byref(v),0,a,err)==0,e()
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0);at='execute'
    if r in(0,1): r=o.OCIStmtFetch2(h,err,1,2,0,0);at='fetch'
    print(' ',t,size,scaled or '',value+rest,at,'rc',r,'ind',ind.value,b.raw.hex(' '),*(e() if r else ('',)))
def run(sql):
    h=stmt(sql);r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0)
    if r not in(0,1): print(sql,e())
title('forms')
for v in ("'5.'","'.'","'1E+3'","'1E-3'","'1e3'","'E3'","'- 5'","'1 2'","'--5'","'1E126'","'1E-131'","CHR(9)||'5'","'5'||CHR(9)","'5'||CHR(0)","'12345678901234567890123456789012345678901'","'Inf'","'NaN'"):
    one(v,INT,2);one(v,FLT,8)
title('names in ORA-03400: the type of the column, the type of the item, an alias')
for v in ("'10F'","CAST('10F' AS VARCHAR2(5))","CAST('10F' AS VARCHAR2(5)) MYNAME",'CAST(\'10F\' AS VARCHAR2(5)) "low"'):
    one(v,INT,2);one(v,PDN,3,(5,2))
    for t in (DIS,152,153,154,172): one(v,t,6,(5,2))
    one(v,FLT,8);one(v,68,2);one(v,2,22);one(v,VNU,22)
title('other types of columns')
for v in ("N'1234'","N'10F'","CAST('12' AS NCHAR(5))","TO_NCLOB('12')","TO_BLOB(HEXTORAW('31'))","SYSTIMESTAMP","CAST(SYSTIMESTAMP AS TIMESTAMP WITH LOCAL TIME ZONE)","INTERVAL '2' YEAR","CAST(1.5 AS BINARY_DOUBLE)","CAST(1.5 AS BINARY_FLOAT)"):
    one(v,INT,2);one(v,FLT,8)
title('NULL and no row')
for v in ("CAST(NULL AS DATE)","CAST(NULL AS TIMESTAMP)","CAST(NULL AS INTERVAL DAY TO SECOND)","CAST(NULL AS RAW(5))","CAST(NULL AS ROWID)","TO_CLOB(NULL)","CAST(NULL AS VARCHAR2(5))","CAST(NULL AS CHAR(5))"):
    one(v,INT,2);one(v,PDN,3,(5,2));one(v,FLT,8)
for v in ("SYSDATE","SYSTIMESTAMP","HEXTORAW('12')","ROWID","TO_CLOB('1')","'10F'"): one(v,INT,2,rest=' FROM DUAL WHERE 1 = 0')
title('texts which are not ASCII, and a UROWID')
for v in ("UNISTR('\\FF11')","TO_CHAR(UNISTR('\\FF11\\FF12'))","TO_CHAR(UNISTR('5\\3000'))","TO_CHAR(UNISTR('5\\00A0'))","TO_CHAR(UNISTR('\\00E9'))","CAST(ROWID AS UROWID)"): one(v,INT,2);one(v,FLT,8)
title('two columns: what the first and the third have after the error of the second')
for v in ("SYSDATE","'10F'"): fetch('SELECT 5,%s,6 FROM DUAL'%v,(INT,2,55),(INT,2,55),(INT,2,55))
title('an array: the error in row 2 of 3')
fetch("SELECT T FROM (SELECT 1 K,'1' T FROM DUAL UNION ALL SELECT 2,'x' FROM DUAL UNION ALL SELECT 3,'3' FROM DUAL) ORDER BY K",(INT,2,55),n=3)
fetch("SELECT T FROM (SELECT 1 K,'1' T FROM DUAL UNION ALL SELECT 2,'99999' FROM DUAL UNION ALL SELECT 3,'3' FROM DUAL) ORDER BY K",(INT,2,55),n=3)
fetch("SELECT K,T FROM (SELECT 1 K,'1' T FROM DUAL UNION ALL SELECT 2,'x' FROM DUAL UNION ALL SELECT 3,'3' FROM DUAL) ORDER BY K",(INT,2,55),(INT,2,55),n=3)
fetch("SELECT CAST(DECODE(K,1,NULL,'20261229') AS DATE) FROM (SELECT LEVEL K FROM DUAL CONNECT BY LEVEL < 3)",(INT,2,55),n=2)
title('a decimal comma')
run("ALTER SESSION SET NLS_NUMERIC_CHARACTERS=',.'")
for v in ("'1,5'","'2.5'","'1.234,5'","','"): one(v,PDN,3,(5,2));one(v,FLT,8)
