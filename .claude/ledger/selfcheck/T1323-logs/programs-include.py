exec(open('mk.py').read())
import os
os.makedirs('i',exist_ok=True)
i=lambda n:'EXEC SQL INCLUDE '+n+' END-EXEC'
def wi(n,parts,show,sep=' '):
    def t(x): return h+a+x+'\n'+a+'PROCEDURE DIVISION.\n'+''.join(s+'DISPLAY '+q+'.\n' for q in show)+s+'GOBACK.\n'
    open('i/'+n+'.cbl','w').write(t(sep.join(parts))); open('i/'+n+'_m.cbl','w').write(t(N.join(parts)))
open('i/BV.cpy','w').write(a+'01 B1 PIC X(3) VALUE "BBB".\n'); open('i/CV.cpy','w').write(a+'01 C1 PIC X(3) VALUE "CCC".\n')
wi('miss',[i('NO')+'.',i('BV')+'.'],['B1']); wi('miss3',[i('NO')+'.',i('BV')+'.',i('CV')+'.'],['B1','C1'])
wi('miss2',[i('NO')+'.',i('NIX')+'.',i('BV')+'.'],['B1'])
wi('missns',[i('NO')+'.',i('BV')+'.'],['B1'],'')
wi('bad',['EXEC SQL INCLUDE A B END-EXEC.',i('BV')+'.'],['B1'])
wi('da',[i('SQLDA')+'.',i('BV')+'.'],['B1'])
wi('misscopy',[i('NO')+'.','COPY BV.'],['B1'])
wi('missitem',[i('NO')+'.',i('BV')+'.','01 D1 PIC X.'],['B1','D1'])
wi('missrep',[i('NO')+'.','REPLACE ==QQ== BY ==X==.','01 D1 PIC QQ.'],['D1'])
open('i/RC.cpy','w').write(a+i('RC')+'. '+i('BV')+'.\n'); open('i/rec.cbl','w').write(h+a+i('RC')+'.\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY B1.\n'+s+'GOBACK.\n')
open('i/RCm.cpy','w').write(a+i('RCm')+'.\n'+a+i('BV')+'.\n'); open('i/rec_m.cbl','w').write(h+a+i('RCm')+'.\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY B1.\n'+s+'GOBACK.\n')
open('i/order.cbl','w').write(h+a+i('NO')+'\n'+a+'. '+i('BV')+'. 01 A1 PIC X.\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY B1.\n'+s+'GOBACK.\n')
