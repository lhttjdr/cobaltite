from ocilib import *
import struct
"""Values of host variables beside m4.py: floating point sent, STRING and its rest, NULL into each type, texts, dates and bytes into numbers."""
def title(t): print('---',t)
NAMES={INT:'INTEGER',FLT:'FLOAT',STR:'STRING',PDN:'DECIMAL',DIS:'DISPLAY',AFC:'CHARF',CHR:'VARCHAR2',VCS:'VARCHAR',8:'LONG',97:'CHARZ'}
def one(value,t,size,scaled=None):
    h=stmt('SELECT %s FROM DUAL'%value);b=C.create_string_buffer(b'7'*size,size);ind=C.c_short(77);rl=C.c_ushort();rc=C.c_ushort();dh=P()
    r=o.OCIDefineByPos(h,C.byref(dh),err,1,b,size,C.c_ushort(t),C.byref(ind),C.byref(rl),C.byref(rc),0);assert r==0,e()
    if scaled:
        for a,v in ((17,C.c_ushort(scaled[0])),(16,C.c_short(scaled[1]))): assert o.OCIAttrSet(dh,6,C.byref(v),0,a,err)==0,e()
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0)
    if r in(0,1): r=o.OCIStmtFetch2(h,err,1,2,0,0)
    print(' ',NAMES[t],size,scaled or '',value,'rc',r,'ind',ind.value,'rlen',rl.value,b.raw.hex(' ') if t in(INT,FLT,PDN) else b.raw,*(e() if r else ('',)))
def error_of(sql):
    h=stmt(sql);r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0)
    if r not in(0,1): print(sql,e())
title('C08 a double and a float sent: 15 digits, ties at the 15th, large and small, negative, 0')
error_of('CREATE TABLE T0912_M10 (K NUMBER, N NUMBER)')
doubles=(0.0,-0.1,1/3,100000000000000.5,100000000000001.5,-100000000000000.5,1000000000000005.0,1000000000000015.0,123456789012345678.0,1e15,1e-20,1.5e-7,1e200,1e-200,2.5e125,9.99999999999999999e125)
for k,x in enumerate(doubles): print(k,repr(x),end=' ');send('INSERT INTO T0912_M10 VALUES (%d,:1)'%k,(FLT,struct.pack('d',x),0))
floats=(0.1,1/3,16777217.0,3.4e38,1e-38,123456.789,-0.1)
for k,x in enumerate(floats): print(100+k,repr(x),end=' ');send('INSERT INTO T0912_M10 VALUES (%d,:1)'%(100+k),(FLT,struct.pack('f',x),0))
fetch("SELECT K||' '||TO_CHAR(N,'TM9') FROM T0912_M10 ORDER BY K",(AFC,250,32),n=len(doubles)+len(floats))
error_of('DROP TABLE T0912_M10 PURGE')
title('C11 STRING and CHARZ: the byte after the text and the rest; a text as long as the room, and longer')
for t in (STR,97):
    for v in ("'ab'","'abcd'","'abcde'","'abcdefgh'","''","CAST('ab' AS CHAR(4))"): one(v,t,6)
title('C04 C02 NULL into each type of characters')
for t in (STR,97,CHR,8,AFC,VCS): one('NULL',t,8)
title('C13 C14 C15 texts into numbers')
for v in ("'1234'","'-1.5'","' 12 '","'+5'","'1E3'","'.5'","'10F'","' '","'1,5'","'0x10'","'65543'","'1000000'","'1.999'"):
    one(v,INT,2);one(v,PDN,3,(5,2));one(v,DIS,6,(5,2));one(v,FLT,8);one(v,FLT,4)
title('C16 other types into numbers')
for v in ("DATE'2026-12-29'","TIMESTAMP'2026-12-29 01:02:03'","INTERVAL '5' DAY","HEXTORAW('1234')","ROWID","TO_CLOB('12')"):
    for t,size,scaled in ((INT,2,None),(PDN,3,(5,2)),(DIS,6,(5,2)),(FLT,8,None)): one(v,t,size,scaled)
title('C09 a number beyond a float, and the largest of a double');one('1E100',FLT,4);one('-1E100',FLT,4);one('1E-100',FLT,4);one('9.9E125',FLT,8);one('BINARY_DOUBLE_INFINITY',FLT,8);one('CAST(1/3 AS BINARY_DOUBLE)',FLT,8)
title('C17 numbers into characters')
for v in ('.5','-.5','0','12.50','100','1E-20','1E40'): one(v,AFC,8);one(v,CHR,8)
