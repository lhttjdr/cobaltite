from ocilib import *
import struct
"""Conversions between numbers, texts and the external types, NULLs, and indicators sent."""
def title(t): print('---',t)
title('PHV-005 PHV-119 PHV-144 PHV-156 IEEE floating point sent and fetched')
send('CREATE TABLE M4F (K NUMBER, N NUMBER, F BINARY_FLOAT, D BINARY_DOUBLE)')
for x in (0.1,1e10/3,123456789.123):
    for t,k in (('d',1),('f',2)): send('INSERT INTO M4F VALUES (%d,:1,:2,:3)'%k,*[(FLT,struct.pack(t,x),0)]*3)
fetch("SELECT K||' '||N||' '||TO_CHAR(F)||' '||TO_CHAR(D) FROM M4F",(AFC,90,32),n=6)
send('UPDATE M4F SET K=9 WHERE N=:1',(FLT,struct.pack('d',.1),0));send('UPDATE M4F SET K=9 WHERE F=:1',(FLT,struct.pack('f',.1),0))
send('DROP TABLE M4F PURGE')
title('PHV-165 .1 fetched into 8 and 4 bytes, and the bytes of the nearest numbers')
fetch('SELECT 0.1,0.1 FROM DUAL',(FLT,8,0),(FLT,4,0));print('nearest',struct.pack('d',.1).hex(),struct.pack('f',.1).hex())
title('PHV-008 PHV-009 PHV-010 PHV-013 DECIMAL and DISPLAY, with precision and scale (OCI_ATTR_PDPRC, OCI_ATTR_PDSCL)')
def scaled(sql,t,size,precision,scale):
    h=stmt(sql);b=C.create_string_buffer(b'7'*size,size);ind=C.c_short(77);rc=C.c_ushort();dh=P()
    r=o.OCIDefineByPos(h,C.byref(dh),err,1,b,size,C.c_ushort(t),C.byref(ind),None,C.byref(rc),0);assert r==0,e()
    for a,v in ((17,C.c_ushort(precision)),(16,C.c_short(scale))):
        r=o.OCIAttrSet(dh,6,C.byref(v),0,a,err);assert r==0,e()
    o.OCIStmtExecute(svc,h,err,0,0,None,None,0);r=o.OCIStmtFetch2(h,err,1,2,0,0)
    print(' ',{PDN:'DECIMAL',DIS:'DISPLAY'}[t],(precision,scale),sql,'rc',r,'ind',ind.value,b.raw,*(e() if r else ('',)))
for t,z in ((PDN,3),(DIS,6)):
    for v in ('1.99','1.999','-1.999','1.995','12.3','999.99','999.999','1000','-1000'):
        for precision in (5,): scaled('SELECT %s FROM DUAL'%v,t,z,precision,2)
title('PHV-015 a text into a number');fetch("SELECT '1234' FROM DUAL",(INT,2,7));fetch("SELECT '10F' FROM DUAL",(INT,2,7))
title('PHV-016 PHV-017 numbers into text')
fetch('SELECT 0.5,-0.5,12.50,1/3 FROM DUAL',*[(AFC,8,122)]*4)
for n in (6,5,4,3): fetch('SELECT 123456789 FROM DUAL',(AFC,n,122))
title('PHV-029 CHAR(10) cut of its blanks');fetch("SELECT CAST('ab' AS CHAR(10)) FROM DUAL",(AFC,5,122))
title('PHV-049 PHV-055 NULL with an indicator: number, CHARF, VARCHAR2, VARCHAR')
fetch('SELECT NULL FROM DUAL',(INT,2,7));fetch('SELECT NULL FROM DUAL',(PDN,3,7));fetch('SELECT NULL FROM DUAL',(FLT,8,7))
for t,n in ((AFC,5),(CHR,5),(VCS,7)): fetch('SELECT NULL FROM DUAL',(t,n,122))
title('PHV-054 no row: buffers and indicators');fetch('SELECT 1,\'A\' FROM DUAL WHERE 1=0',(INT,2,7),(AFC,5,122))
title('PHV-044 PHV-051 indicators -1 and -2 sent; a NULL compared')
send('CREATE TABLE M4N (V VARCHAR2(10))')
for i in (-1,-2,0): send('INSERT INTO M4N VALUES (:1)',(AFC,b'ab',i))
fetch("SELECT NVL(V,'null') FROM M4N",(AFC,6,122),n=3)
send('DELETE FROM M4N WHERE V=:1',(AFC,b'ab',-1));send('DELETE FROM M4N WHERE V IS NULL')
send('DROP TABLE M4N PURGE')
