from ocilib import *
import struct
from fractions import Fraction
"""NUMBERs of 39 and 40 digits (1/3, 12/7) into each external type, fetched, sent back, and set by a block. Beside a floating point number is the
binary number nearest to all the digits."""
def title(t): print('---',t)
def number(h):
    """precision and scale of a DECIMAL or DISPLAY define or bind handle"""
    def set(kind,precision,scale):
        for a,v in ((17,C.c_ushort(precision)),(16,C.c_short(scale))):
            r=o.OCIAttrSet(h,kind,C.byref(v),0,a,err);assert r==0,e()
    return set
NAMES={INT:'INTEGER',FLT:'FLOAT',STR:'STRING',VNU:'VARNUM',PDN:'DECIMAL',DIS:'DISPLAY',AFC:'CHARF',CHR:'VARCHAR2',VCS:'VARCHAR',2:'NUMBER',68:'UNSIGNED'}
def shown(t,raw): return raw.hex(' ') if t in(INT,FLT,PDN,VNU,2,68) else raw
def one(value,t,size,scaled=None):
    """fetches SELECT value"""
    h=stmt('SELECT %s FROM DUAL'%value);b=C.create_string_buffer(b'7'*size,size);ind=C.c_short(77);rl=C.c_ushort();rc=C.c_ushort();dh=P()
    r=o.OCIDefineByPos(h,C.byref(dh),err,1,b,size,C.c_ushort(t),C.byref(ind),C.byref(rl),C.byref(rc),0);assert r==0,e()
    if scaled: number(dh)(6,*scaled)
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0)
    if r in(0,1): r=o.OCIStmtFetch2(h,err,1,2,0,0)
    print(' ',NAMES[t],size,scaled or '',value,'rc',r,'ind',ind.value,'rlen',rl.value,shown(t,b.raw),*(e() if r else ('',)))
    return b.raw
def block(value,t,size,scaled=None):
    """BEGIN :1 := value; END;"""
    h=stmt('BEGIN :1 := %s; END;'%value);b=C.create_string_buffer(b'\0'*size,size);ind=C.c_short(-1);bh=P()
    r=o.OCIBindByPos(h,C.byref(bh),err,1,b,size,C.c_ushort(t),C.byref(ind),None,None,0,None,0);assert r==0,e()
    if scaled: number(bh)(5,*scaled)
    r=o.OCIStmtExecute(svc,h,err,1,0,None,None,0)
    print('  block',NAMES[t],size,scaled or '',value,'rc',r,'ind',ind.value,shown(t,b.raw),*(e() if r else ('',)))
def nearest(x):
    x=Fraction(x)
    # The float nearest to x itself: the neighbours of the one which struct gives, so that it is not rounded twice.
    n=struct.unpack('I',struct.pack('f',abs(float(x))))[0] if abs(x)<2**127 else None
    f='-' if n is None else min((struct.pack('I',i) for i in (n-1,n,n+1) if i>=0),key=lambda b:(abs(Fraction(struct.unpack('f',b)[0])-abs(x)),b[0]&1)).hex(' ')
    return 'nearest double '+struct.pack('d',x.numerator/x.denominator).hex(' ')+', float (without the sign) '+f
title('PHV-217 PHV-220 decimals cut: DECIMAL, DISPLAY, INTEGER')
for v in ('1/3','2/3','12/7','-12/7','1E-20/3'):
    one(v,INT,2);one(v,PDN,3,(5,2));one(v,DIS,6,(5,2))
title('PHV-221 a number below 0 cut to 0: the sign of the zero (0C or 0D, + or -), and into UNSIGNED')
for v in ('-1/3','-0.4'):
    one(v,INT,2);one(v,PDN,2,(3,0));one(v,DIS,4,(3,0));one(v,68,2);one(v,68,4)
title('PHV-219 too large: the low-order bytes of 100000/3 and 196630/3, and 1E30/3')
for v in ('100000/3','196630/3','1E30/3'): one(v,INT,2);one(v,INT,8);one(v,PDN,10,(18,0));one(v,DIS,6,(5,0))
title('C24 C25 floating point: thirds, a tie of doubles, a tie of floats, one next to it, and an exponent of 125')
for v,x in (('1/3',Fraction(1,3)),('-1/3',Fraction(-1,3)),('12/7',Fraction(12,7)),('1E-20/3',Fraction(1,3*10**20)),('1E125/3',Fraction(10**125,3)),
            ('18014398509481986',18014398509481986),('18014398509481986+1/POWER(10,22)',18014398509481986+Fraction(1,10**22)),
            ('16777217',16777217),('16777217+1/POWER(10,30)',16777217+Fraction(1,10**30)),('16777219-1/POWER(10,30)',16777219-Fraction(1,10**30))):
    one(v,FLT,8);one(v,FLT,4);print('   ',nearest(x))
title('C26 characters: CHARF, VARCHAR2, STRING of 45 and of 8')
for v in ('1/3','2/3','12/7','-1/3','1/30','1E-20/3','1E30/3','1E125/3'):
    for t in (AFC,CHR,STR): one(v,t,45)
    one(v,AFC,8);one(v,AFC,41);one(v,AFC,40)
title('NUMBER and VARNUM: the bytes, sent back and found, and C29 a DECIMAL sent back')
send('CREATE TABLE M9 (K NUMBER, V NUMBER)')
for k,v in enumerate(('1/3','12/7','-1/3','1E-20/3')):
    send('INSERT INTO M9 VALUES (%d,%s)'%(k,v));raw=one(v,VNU,22);one(v,2,21)
    send('UPDATE M9 SET K=K WHERE V=:1',(VNU,raw,0))
h=one('1/3',FLT,8);send('UPDATE M9 SET K=K WHERE V=:1',(FLT,h,0));send('UPDATE M9 SET K=K WHERE V=:1',(AFC,b'.3333333333333333333333333333333333333333',0))
fetch('SELECT DUMP(V,16) FROM M9 ORDER BY K',(AFC,120,32),n=4)
send('DROP TABLE M9 PURGE')
title('PHV-222 a block sets DECIMAL, DISPLAY, INTEGER, FLOAT, characters')
for v in ('1.9','1.999','-1.999','1/3','-1/3','-12/7'):
    block(v,INT,2);block(v,PDN,3,(5,2));block(v,DIS,6,(5,2));block(v,FLT,8);block(v,CHR,45)
