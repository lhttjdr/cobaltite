"""At which fetch the warning ORA-24347 comes when only group G left out a NULL, by the rows fetched ahead: 0 is the execution."""
from m1lib import *
ex("CREATE TABLE N8 (G NUMBER, V NUMBER)")
for g in range(1,7): ex(f"INSERT INTO N8 VALUES ({g}, 1)");ex(f"INSERT INTO N8 VALUES ({g}, 1)")
def warned(sql,n,pre):
    h=stmt(sql);v=C.c_uint(pre);o.OCIAttrSet(h,4,C.byref(v),0,11,err)
    b=C.create_string_buffer(2*n);ind=(C.c_short*n)();dh=P();assert o.OCIDefineByPos(h,C.byref(dh),err,1,b,2,C.c_ushort(3),ind,None,None,0)==0,e()
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0);out=[f'0:{r}' + (f'/{e()[0]}' if r else '')]
    for f in range(8):
        r=o.OCIStmtFetch2(h,err,n,2,0,0);out.append(f'{f+1}:{r}' + (f'/{e()[0]}' if r else ''))
        if r==100 or r<0: break
    return ' '.join(out)
for n in (1,2):
    for pre in (0,1,2,3):
        for g in (1,2,3,4,6):
            print('FETCH of',n,'prefetch',pre,'NULL in group',g,'|',warned(f"SELECT COUNT(CASE G WHEN {g} THEN CASE ROWNUM WHEN 1 THEN NULL ELSE NULL END ELSE V END) FROM N8 GROUP BY G ORDER BY G",n,pre))
            print('   another plan |',warned("SELECT * FROM (" + " UNION ALL ".join(f"SELECT COUNT({'NULLIF(V,1)' if k==g else 'V'}) FROM N8 WHERE G = {k}" for k in range(1,7)) + ")",n,pre))
ex("DROP TABLE N8 PURGE")
