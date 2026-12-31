import kinds,make,os,shutil
for n,pre,kw in [('vf','$SET RECMODE"V"\n',dict(fd=' recording mode f')),('acu','$SET DIALECT"ACU"\n',{}),('ms','$SET MS\n',{}),('lock','',dict(org=' lock mode is manual'))]:
    d=kinds.B+'k/'+n; shutil.rmtree(d,ignore_errors=True); os.makedirs(d); open(d+'/m.cbl','w').write(pre+make.prog(kinds.ORD['plain, BEFORE 1, plain'][0],**kw)); print(n,kinds.run(d,kinds.O,'f.dat'))
