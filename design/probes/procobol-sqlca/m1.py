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
print('=== S4: after the error of row 2')
E2="SELECT 10/(LEVEL-2) FROM DUAL CONNECT BY LEVEL<6"
for n,p in ((3,None),(1,None),(1,0),(3,0)): cur(E2,n,5,(INT,2,7),pre=p)
print('=== S4/R5: conversion error in row 2')
E3="SELECT CASE LEVEL WHEN 2 THEN 70000 ELSE LEVEL END, LEVEL, 'r'||LEVEL FROM DUAL CONNECT BY LEVEL<6"
for n,p in ((3,None),(1,None),(3,0)): cur(E3,n,5,(INT,2,7),(INT,2,7),(AFC,4,122),pre=p)
E3="SELECT LEVEL, CASE LEVEL WHEN 2 THEN 70000 ELSE LEVEL END, 'r'||LEVEL FROM DUAL CONNECT BY LEVEL<6"
cur(E3,3,3,(INT,2,7),(INT,2,7),(AFC,4,122))
print('=== R5: single row, columns before and after')
cur("SELECT 5, 70000, 'ab' FROM DUAL",1,2,(INT,2,7),(INT,2,7),(AFC,4,122))
cur("SELECT 5, 70000, 'abcdef', 80000 FROM DUAL",1,1,(INT,2,7),(INT,2,7),(AFC,4,122),(PDN,2,7))
cur("SELECT -5,-5,-5 FROM DUAL",1,1,(68,2,7),(68,4,7),(68,8,7))
cur("SELECT -5,-5 FROM DUAL",1,1,(INT,2,7),(INT,4,7))
cur("SELECT 65535 FROM DUAL",1,1,(68,2,7));cur("SELECT 65536 FROM DUAL",1,1,(68,2,7))
cur("SELECT 4294967296 FROM DUAL",1,1,(68,4,7));cur("SELECT 2147483648 FROM DUAL",1,1,(INT,4,7))
cur("SELECT 1E19 FROM DUAL",1,1,(INT,8,7));cur("SELECT 1E19 FROM DUAL",1,1,(68,8,7));cur("SELECT 1E20 FROM DUAL",1,1,(68,8,7))
cur("SELECT 1E100 FROM DUAL",1,1,(FLT,4,7));cur("SELECT 1E100 FROM DUAL",1,1,(FLT,8,7))
print('=== S3: where 24347 comes')
ex("CREATE TABLE NG (K NUMBER, V NUMBER)");ex("INSERT INTO NG SELECT LEVEL, CASE LEVEL WHEN 2 THEN NULL WHEN 3 THEN NULL ELSE LEVEL END FROM DUAL CONNECT BY LEVEL<7")
cur("SELECT COUNT(V) FROM NG",1,2,(INT,2,7))
cur("SELECT COUNT(*) FROM NG",1,1,(INT,2,7))
cur("SELECT MOD(K,3), COUNT(V) FROM NG GROUP BY MOD(K,3) ORDER BY 1",1,4,(INT,2,7),(INT,2,7))
cur("SELECT MOD(K,3), COUNT(V) FROM NG GROUP BY MOD(K,3) ORDER BY 1",2,3,(INT,2,7),(INT,2,7))
cur("SELECT MOD(K,2), COUNT(V) FROM NG GROUP BY MOD(K,2) ORDER BY 1",3,2,(INT,2,7),(INT,2,7))
cur("SELECT K FROM NG WHERE K < (SELECT MAX(V) FROM NG) ORDER BY K",1,2,(INT,2,7))
cur("SELECT K, SUM(V) OVER () FROM NG ORDER BY K",1,2,(INT,2,7),(INT,2,7))
cur("SELECT MAX(V) FROM NG WHERE K IN (2,3)",1,2,(INT,2,7))
cur("SELECT LISTAGG(V) FROM NG",1,1,(AFC,8,122))
ex("INSERT INTO NG SELECT 100, SUM(V) FROM NG");ex("UPDATE NG SET V = (SELECT MAX(V) FROM NG) WHERE K = 1");ex("DELETE FROM NG WHERE K > (SELECT MAX(V) FROM NG)")
ex("BEGIN DECLARE N NUMBER; BEGIN SELECT COUNT(V) INTO N FROM NG; END; END;")
print('=== S2: 24344')
for t in ("CREATE PROCEDURE PX AS BEGIN NOSUCH; END;","CREATE OR REPLACE FUNCTION FX RETURN NUMBER AS BEGIN RETURN NOSUCH; END;","CREATE PACKAGE KX AS PROCEDURE A(X NOSUCH); END;","CREATE OR REPLACE PACKAGE KY AS PROCEDURE A; END;","CREATE PACKAGE BODY KY AS END;","CREATE TRIGGER TX BEFORE INSERT ON NG BEGIN NOSUCH; END;","CREATE TYPE YX AS OBJECT (A NOSUCH)","CREATE FORCE VIEW VX AS SELECT * FROM NOSUCH","ALTER PROCEDURE PX COMPILE","ALTER VIEW VX COMPILE","CREATE OR REPLACE PROCEDURE PX AS BEGIN NULL; END;","BEGIN EXECUTE IMMEDIATE 'CREATE OR REPLACE PROCEDURE PX AS BEGIN NOSUCH; END;'; END;"): ex(t)
for t in ("PROCEDURE PX","FUNCTION FX","PACKAGE KX","PACKAGE KY","VIEW VX","TYPE YX","TABLE NG PURGE"): ex("DROP "+t)
print('=== warnings of other kinds'); ex("SELECT 1 FROM DUAL WHERE 1=0")
print('=== R8'); cur("SELECT 1,2 FROM DUAL",1,1,(INT,2,7)); cur("SELECT 1 FROM DUAL",1,1,(INT,2,7),(INT,2,7))
