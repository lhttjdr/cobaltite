"""A scrollable cursor FOR UPDATE and one without it: whether it opens, and what FETCH NEXT, FIRST and PRIOR give before and after the transaction ended."""
from m1lib import *
READONLY=8   # OCI_STMT_SCROLLABLE_READONLY
def scrolls(sql,pre,before,ends,after):
    h=stmt(sql);v=C.c_uint(pre);o.OCIAttrSet(h,4,C.byref(v),0,11,err)
    k=C.c_int(0);dh=P()
    assert o.OCIDefineByPos(h,C.byref(dh),err,1,C.byref(k),4,C.c_ushort(3),None,None,None,0)==0,e()
    r=o.OCIStmtExecute(svc,h,err,0,0,None,None,READONLY)
    if r not in(0,1): return f'execute {e()}'
    def fetch(way):
        r=o.OCIStmtFetch2(h,err,1,{'NEXT':2,'FIRST':4,'LAST':8,'PRIOR':16}[way],0,0)
        return f'{way} '+(str(k.value) if r in(0,1) else f'ORA-{e()[0]:05}')
    out=[fetch(w) for w in before]
    if ends=='COMMIT': r=o.OCITransCommit(svc,err,0)
    elif ends=='ROLLBACK': r=o.OCITransRollback(svc,err,0)
    elif ends: r=o.OCIStmtExecute(svc,stmt(ends),err,1,0,None,None,0)
    return ' | '.join(out+[f'<{ends}>']+[fetch(w) for w in after])
def run(text):
    r=o.OCIStmtExecute(svc,stmt(text),err,1,0,None,None,0)
    if r: print(text,e())
if __name__=='__main__':
    run("CREATE TABLE N12 (K NUMBER)")
    run("INSERT INTO N12 SELECT LEVEL FROM DUAL CONNECT BY LEVEL < 7")
    o.OCITransCommit(svc,err,0)
    q="SELECT K FROM N12 ORDER BY K"
    for more in(" FOR UPDATE",""):
        for pre in(0,1,5):
            for ends in("","COMMIT","ROLLBACK","BEGIN COMMIT; END;"):
                for before in((),('NEXT',),('NEXT','NEXT')):
                    print((more.strip() or 'no FOR UPDATE')+', prefetch',pre,':',scrolls(q+more,pre,before,ends,('NEXT','NEXT','FIRST','PRIOR','LAST')))
                    o.OCITransRollback(svc,err,0)
    run("DROP TABLE N12 PURGE")
