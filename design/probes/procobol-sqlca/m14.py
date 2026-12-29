from ocilib import *
"""Whether VARCHAR2 (1), LONG (8), CHARF (96) and STRING (5) lose their trailing blanks when they are sent, and what FLOAT gets of numbers near 0."""
for t in (1,8,96,5):
    for text in (b'AB   ',b'     '):
        h=stmt("BEGIN :2 := '['||:1||'] '||NVL(LENGTH(:1),0); END;")
        b=C.create_string_buffer(text+(b'\0' if t==5 else b''));out=C.create_string_buffer(40);ind=C.c_short(0);bh=P();ph=P()
        for i in(2,3) if 0 else (): pass
        r=o.OCIBindByName(h,C.byref(bh),err,b':1',2,b,len(text)+(t==5),C.c_ushort(t),C.byref(ind),None,None,0,None,0);assert r==0,e()
        r=o.OCIBindByName(h,C.byref(ph),err,b':2',2,out,40,C.c_ushort(5),None,None,None,0,None,0);assert r==0,e()
        r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0)
        print('type',t,text,'rc',r,out.value,e() if r else '')
        h=stmt("SELECT '['||:1||'] '||NVL(LENGTH(:1),0) FROM DUAL")
        for name in (b':1',):
            r=o.OCIBindByName(h,C.byref(bh),err,name,2,b,len(text)+(t==5),C.c_ushort(t),C.byref(ind),None,None,0,None,0);assert r==0,e()
        dh=P();o.OCIDefineByPos(h,C.byref(dh),err,1,out,40,C.c_ushort(5),None,None,None,0)
        r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0)
        print('   SQL  rc',r,out.value if r==0 else e())
import struct
for v in ('1E-30','1E-37','1.2E-38','1E-38','1E-40','1E-45','7E-46','1E-46','3.4E38','3.4028235E38','3.5E38'):
    h=stmt('SELECT %s FROM DUAL'%v);b=C.create_string_buffer(b'7777',4);dh=P();o.OCIDefineByPos(h,C.byref(dh),err,1,b,4,C.c_ushort(4),None,None,None,0)
    r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0);print('FLOAT 4',v,'rc',r,struct.unpack('f',b.raw)[0],b.raw.hex(' '),e() if r else '')
