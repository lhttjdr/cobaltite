"""Whether the client gives a row which it fetched ahead after the end of the transaction: a cursor FOR UPDATE, `before` fetches of one row, the
statement which ends the transaction, then three fetches. Each is the K which it got, or the number of its error."""
from m1lib import *
def after(sql,pre,before,ends):
    h=stmt(sql);v=C.c_uint(pre);o.OCIAttrSet(h,4,C.byref(v),0,11,err)
    k=C.c_int(0);dh=P()
    assert o.OCIDefineByPos(h,C.byref(dh),err,1,C.byref(k),4,C.c_ushort(3),None,None,None,0)==0,e()
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,0)
    if r not in(0,1): return f'execute {e()[0]}'
    def fetch():
        r=o.OCIStmtFetch2(h,err,1,2,0,0)
        return str(k.value) if r in(0,1) else f'ORA-{e()[0]:05}'
    out=[fetch() for _ in range(before)]
    if ends=='COMMIT': r=o.OCITransCommit(svc,err,0)
    elif ends=='ROLLBACK': r=o.OCITransRollback(svc,err,0)
    else: r=o.OCIStmtExecute(svc,stmt(ends),err,1,0,None,None,0)
    end=ends if r in(0,1) else f'{ends} {e()}'
    return ' '.join(out+[f'<{end}>']+[fetch() for _ in range(3)])
def run(text):
    r=o.OCIStmtExecute(svc,stmt(text),err,1,0,None,None,0)
    if r: print(text,e())
if __name__=='__main__':
    run("CREATE TABLE N8 (K NUMBER)")
    run("INSERT INTO N8 SELECT LEVEL FROM DUAL CONNECT BY LEVEL < 7")
    run("CREATE PROCEDURE P8 IS BEGIN COMMIT; END;")
    o.OCITransCommit(svc,err,0)
    q="SELECT K FROM N8 ORDER BY K"
    for pre in (0,1,2,5):
        for before in (0,1,2,3,6,7):
            for ends in ("COMMIT","ROLLBACK","COMMENT ON TABLE N8 IS 'A'","BEGIN COMMIT; END;","CALL P8()"):
                print('FOR UPDATE, prefetch',pre,'|',after(q+" FOR UPDATE",pre,before,ends))
    for pre in (0,1): print('not FOR UPDATE, prefetch',pre,'|',after(q,pre,2,"COMMIT"))
    # A savepoint from before the OPEN and from after it: ROLLBACK TO gives back only the locks after it.
    for pre in (0,1):
        run("SAVEPOINT A8"); print('savepoint before the OPEN, prefetch',pre,'|',after(q+" FOR UPDATE",pre,2,"ROLLBACK TO A8")); o.OCITransRollback(svc,err,0)
    # The errors of a row and of the WHERE, which the OPEN evaluates as it locks the rows (3-16).
    for pre in (0,1):
        print('error in the select list, prefetch',pre,'|',after("SELECT 10/(K-1) FROM N8 WHERE K < 2 FOR UPDATE",pre,2,"COMMIT"))
        print('error in the WHERE, prefetch',pre,'|',after("SELECT K FROM N8 WHERE 10/(K-3) < 20 FOR UPDATE",pre,2,"COMMIT"))
    run("DROP PROCEDURE P8")
    run("DROP TABLE N8 PURGE")
