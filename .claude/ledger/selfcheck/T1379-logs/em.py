import subprocess,sys,os
exe=sys.argv[1]
def emit(name,src,*o):
    open(name+'.cbl','w').write(src)
    r=subprocess.run([exe,'compile','--format','FREE',*o,'--emit-llvm','-o',name,name+'.cbl'],capture_output=True,text=True)
    if r.returncode: print(name,'REFUSED',r.stderr[-300:]);return
    t=open(name+'.ll').read(); print(name,'looks',t.count('call i1 @cbl_some_not_known')+t.count('call zeroext i1 @cbl_some_not_known'),'knows',t.count('call void @cbl_knows'))
H='identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n%s01 D pic x(5).\n01 N pic s9(9) comp-5.\n01 I pic s9(4) comp-5.\n01 J pic s9(4) comp-5.\nprocedure division.\n'
def prog(into,extra=''): return H%extra+'exec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\n'+(f'exec sql fetch C1 into {into} end-exec\n' if into else '')+'add 1 to N display D N.\nstop run.\n'
S='01 SQLCODE pic s9(9) comp-5.\n'; mf=['--dialect','MF','--sql','openesql']
emit('oe_none',prog(':D, :N',S),*mf); emit('oe_all',prog(':D:I, :N:J',S),*mf); emit('oe_one',prog(':D:I, :N',S),*mf); emit('oe_nofetch',prog('',S),*mf)
emit('oe_select',(H%S)+'exec sql select D into :D from T end-exec\nadd 1 to N display D N.\nstop run.\n',*mf)
emit('oe_call',(H%S)+'exec sql call P(:D out) end-exec\nadd 1 to N display D N.\nstop run.\n',*mf)
emit('oe_sqlda',(H%S)+'01 SQLDA.\n  05 SQLDAID pic x(8).\n  05 SQLDABC pic s9(9) comp-5.\n  05 SQLN pic s9(4) comp-5.\n  05 SQLD pic s9(4) comp-5.\n  05 SQLVAR occurs 3.\n    10 SQLTYPE pic s9(4) comp-5.\n    10 SQLLEN pic s9(4) comp-5.\n    10 SQLDATA pointer.\n    10 SQLIND pointer.\n    10 SQLNAME.\n      49 SQLNAMEL pic s9(4) comp-5.\n      49 SQLNAMEC pic x(30).\n' if 0 else (H%S).replace('procedure division.\n','01 SQLDA.\n  05 SQLDAID pic x(8).\n  05 SQLDABC pic s9(9) comp-5.\n  05 SQLN pic s9(4) comp-5.\n  05 SQLD pic s9(4) comp-5.\n  05 SQLVAR occurs 3.\n    10 SQLTYPE pic s9(4) comp-5.\n    10 SQLLEN pic s9(4) comp-5.\n    10 SQLDATA pointer.\n    10 SQLIND pointer.\n    10 SQLNAME.\n      49 SQLNAMEL pic s9(4) comp-5.\n      49 SQLNAMEC pic x(30).\nprocedure division.\n')+'exec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 using descriptor :SQLDA end-exec\nadd 1 to N display D N.\nstop run.\n',*mf)
def fixed(t): return ''.join('       '+('    ' if l[:2] not in ('01','id','pr','da','wo') else '')+l+'\n' for l in t.split('\n') if l)
_emit=emit
def emitf(name,src,*o):
    open(name+'.cbl','w').write(fixed(src))
    r=subprocess.run([exe,'compile',*o,'--emit-llvm','-o',name,name+'.cbl'],capture_output=True,text=True)
    if r.returncode: print(name,'REFUSED',r.stderr[-300:]);return
    t=open(name+'.ll').read(); print(name,'looks',t.count('i1 @cbl_some_not_known(ptr %ctx)'),'knows',t.count('call void @cbl_knows'))
emitf('ora_none',prog(':D, :N','exec sql include sqlca end-exec.\n').replace('exec sql','exec sql\n').replace(' end-exec','\nend-exec'),'--dialect','ibm','--sql','oracle','--preprocess')
emit('oe_nosqlcode',prog(':D, :N'),*mf)
emit('db2_none',prog(':D, :N',S),'--dialect','IBM','--sql','db2')
