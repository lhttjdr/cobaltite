a='       '; s=' '*11
h=a+'IDENTIFICATION DIVISION.\n'+a+'PROGRAM-ID. T.\n'
def pr(body,ws=''): return h+(a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'+ws if ws else '')+a+'PROCEDURE DIVISION.\n'+body+s+'GOBACK.\n'
d=lambda x: s+'DISPLAY "'+x+'".\n'
def isoif(c,pre='',ws=''): return pr(pre+a+'>>IF '+c+'\n'+d('A')+a+'>>ELSE\n'+d('B')+a+'>>END-IF\n',ws)
def dol(c,pre='',ws=''): return pr(pre+'      $IF '+c+'\n'+d('A')+'      $ELSE\n'+d('B')+'      $END\n',ws)
def ev(sub,*w): return pr(a+'>>EVALUATE '+sub+'\n'+''.join(a+'>>WHEN '+x+'\n'+d(c) for x,c in zip(w,'ABC'))+a+'>>END-EVALUATE\n')
P={
'if':isoif('__unix DEFINED'),'if_win':isoif('__windows DEFINED'),'if_not':isoif('__unix IS NOT DEFINED'),'if_up':isoif('__UNIX DEFINED'),
'if_and':isoif('__unix DEFINED AND 1 = 1'),'if_and0':isoif('__unix DEFINED AND 1 = 2'),'if_or1':isoif('1 = 1 OR __unix DEFINED'),'if_or0':isoif('1 = 2 OR __unix DEFINED'),
'if_both':isoif('__unix DEFINED OR __windows DEFINED'),'if_none':isoif('__unix DEFINED AND __windows DEFINED'),'if_cmp':isoif('__unix = 1'),
'if_word':isoif('X = "__unix"',pre=a+'>>DEFINE X AS "__unix"\n'),
'if_native':isoif('__native DEFINED'),'if_jvm':isoif('__jvm DEFINED'),'if_dotnet':isoif('__dotnet DEFINED'),
'ev_true':ev('TRUE','__unix DEFINED','OTHER'),'ev_false':ev('FALSE','__unix DEFINED','OTHER'),'ev_sub':ev('__unix','1','OTHER'),'ev_when':ev('1','__unix','OTHER'),
'ev_two':ev('TRUE','__windows DEFINED','__unix DEFINED','OTHER'),'ev_late':ev('TRUE','1 = 1','__unix DEFINED'),'ev_other':ev('__unix','OTHER'),'ev_1st':ev('TRUE','1 = 2','__unix DEFINED','OTHER'),
'def1':isoif('__unix DEFINED',pre=a+'>>DEFINE __unix AS 1\n'),'def1v':isoif('__unix = 1',pre=a+'>>DEFINE __unix AS 1\n'),'def1w':isoif('__windows DEFINED',pre=a+'>>DEFINE __unix AS 1\n'),
'defoff':isoif('__unix DEFINED',pre=a+'>>DEFINE __unix OFF\n'),'defpar':isoif('__unix DEFINED',pre=a+'>>DEFINE __unix AS PARAMETER\n'),
'def1d':dol('__unix DEFINED',pre=a+'>>DEFINE __unix AS 1\n'),'defuse':isoif('X DEFINED',pre=a+'>>DEFINE X AS __unix\n'),
'defout':isoif('__unix DEFINED',pre=a+'>>IF 1 = 2\n'+a+'>>DEFINE __unix AS 1\n'+a+'>>END-IF\n'),
'defafter':pr(a+'>>IF __unix DEFINED\n'+d('A')+a+'>>END-IF\n'+a+'>>DEFINE __unix AS 1\n'),
'nested':isoif('1 = 2').replace(d('A'),a+'>>IF __unix DEFINED\n'+d('X')+a+'>>END-IF\n'),
'dol':dol('__unix DEFINED'),'dol_win':dol('__windows DEFINED'),'dol_or1':dol('__native DEFINED OR __unix DEFINED'),'dol_both':dol('__unix DEFINED OR __windows DEFINED'),'dol_not':dol('NOT __unix DEFINED'),
'dol_elif':pr('      $IF NOPE DEFINED\n'+d('A')+'      $ELIF __unix DEFINED\n'+d('B')+'      $ELSE\n'+d('C')+'      $END\n'),
'dcon':dol('__unix DEFINED',pre='      $SET CONSTANT __unix(1)\n'),'d78':dol('__unix DEFINED',ws=a+'78 __unix VALUE 2.\n'),'dconw':dol('__windows DEFINED',pre='      $SET CONSTANT __unix(1)\n'),
'dcon_iso':isoif('__unix DEFINED',pre='      $SET CONSTANT __unix(1)\n'),'d78_iso':isoif('__unix DEFINED',ws=a+'78 __unix VALUE 2.\n'),'dcmp':dol('__unix = 1'),
'item':pr(s+'ADD 1 TO X.\n'+a+'>>IF __windows DEFINED\n'+s+'ADD 1 TO X\n'+a+'>>ELSE\n'+s+'ADD 10 TO X\n'+a+'>>END-IF\n'+s+'DISPLAY X.\n',a+'01 X PIC 9(4) VALUE 0.\n'),
'data':h+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'+a+'>>IF __unix DEFINED\n'+a+'01 X PIC X(3) VALUE "uni".\n'+a+'>>ELSE\n'+a+'01 X PIC X(5) VALUE "win".\n'+a+'>>END-IF\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY X.\n'+s+'GOBACK.\n',
'before':a+'>>IF __unix DEFINED\n      * unix\n'+a+'>>END-IF\n'+pr(d('A')),
'after':pr(d('A'))+a+'>>IF __unix DEFINED\n      * unix\n'+a+'>>END-IF\n',
'copy':h+a+'PROCEDURE DIVISION.\n'+s+'COPY CO.\n'+s+'GOBACK.\n','two':isoif('__unix DEFINED')+a+'END PROGRAM T.\n'+isoif('__unix DEFINED').replace(' T.',' U.')+a+'END PROGRAM U.\n',
}
P['two']=pr('           CALL "U".\n')+a+'END PROGRAM T.\n'+isoif('__unix DEFINED').replace(' T.',' U.')+a+'END PROGRAM U.\n'
open('CO.cpy','w').write(a+'>>IF __unix DEFINED\n'+d('A')+a+'>>ELSE\n'+d('B')+a+'>>END-IF\n')
for n,t in P.items(): open(n+'.cbl','w').write(t)
open('twod.cbl','w').write(pr('           DISPLAY "T".\n           CALL "U".\n')+a+'END PROGRAM T.\n'+dol('__unix DEFINED').replace(' T.',' U.')+a+'END PROGRAM U.\n')
open('par.cbl','w').write(isoif('X DEFINED',pre=a+'>>DEFINE X AS PARAMETER\n'))
open('doldata.cbl','w').write(P['item'].replace(a+'>>IF','      $IF').replace(a+'>>ELSE','      $ELSE').replace(a+'>>END-IF','      $END'))
