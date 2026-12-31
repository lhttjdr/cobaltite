# rows of T1323: NAME.cbl is the program of the row, NAME_m.cbl the model of the rule: what stands behind the statement goes to a line of its
# own, and what stands in columns 73 to 80 is taken away.
a='       '; s=' '*11
h=a+'IDENTIFICATION DIVISION.\n'+a+'PROGRAM-ID. T.\n'+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'
def w(n,ws,m,pd=s+'DISPLAY A1.\n',mpd=None,head=h):
    e=s+'GOBACK.\n'
    open(n+'.cbl','w').write(head+ws+a+'PROCEDURE DIVISION.\n'+pd+e)
    if m is not None: open(n+'_m.cbl','w').write(head+m+a+'PROCEDURE DIVISION.\n'+(mpd or pd)+e)
N='\n'+a
A='REPLACE ==QQ== BY ==X(3)==.'; B='REPLACE ==QQ== BY ==X(4)==.'
it=a+'01 A1 PIC QQ VALUE "abcd".\n'
def rest(n,parts,after=it): w(n,a+' '.join(parts)+'\n'+after, a+N.join(parts)+'\n'+after)
rest('two',[A,B]); rest('three',['REPLACE OFF.','REPLACE OFF.',B])
rest('off',[A,'REPLACE OFF.',],a+'01 QQ PIC X(4) VALUE "abcd".\n'.replace('QQ','A1'))
w('nospace',a+A+B+'\n'+it,a+A+N+B+'\n'+it)
w('multi',a+'REPLACE ==QQ== BY\n'+a+'  ==X(3)==. REPLACE ==QQ==\n'+a+'  BY ==X(4)==.\n'+it,a+'REPLACE ==QQ== BY\n'+a+'  ==X(3)==.\n'+a+'REPLACE ==QQ==\n'+a+'  BY ==X(4)==.\n'+it)
rest('mid',[B,'01 A1 PIC QQ VALUE "ab".','REPLACE OFF.'],'')
w('entry',a+B+' 01 A1 PIC QQ VALUE "ab".\n',a+B+N+'01 A1 PIC QQ VALUE "ab".\n')
w('stmt','','',s+B[:0]+'REPLACE ==QQ== BY =="yes"==. DISPLAY QQ. REPLACE OFF.\n',s+'REPLACE ==QQ== BY =="yes"==.\n'+s+'DISPLAY QQ.\n'+s+'REPLACE OFF.\n')
col=(' '*(72-len(B)))
w('col72',col+B+'\n'+it,col+B+'\n'+it)
C='REPLACE ==QQ== BY ==X(3)==. '; pad=' '*(72-7-len(C)-len(B)) 
w('col72b',a+C+pad+B+'\n'+it,a+C+N+B+'\n'+it)
w('past72',a+'REPLACE ==PPPPPPPP== BY ==QQQQQQQQQQ==. REPLACE ==QQ== BY ==X(4)==.\n'+it,None)
# columns 73 to 80
l=a+'01 B1 PIC X.'
def k(n,line,ident,after):
    assert len(line)<=72; w(n,line.ljust(72)+ident+'\n'+after, line+'\n'+after)
z=a+'01 A1 PIC X VALUE "z".\n'
k('id_entry',l,'REPLACE',z); k('id_replace',a+B,'REPLACE',it); k('id_lost',l,'REPLACE',a+B+'\n'+it); k('id_full',l,'REPLACE ',z)
k('id_first','       ','REPLACE',z)
# a REPLACE over two lines with text in the area of the first
def two(n,ident,kw='REPLACE ==QQ==',b='  BY ==X(4)==.'): w(n,(a+kw).ljust(72)+ident+'\n'+a+b+'\n'+it,a+kw+'\n'+a+b+'\n'+it)
two('idm_word','V0000001'); two('idm_dot','V1. '); two('idm_dot2','.'); two('idm_dot3','AB. CD'); two('idm_eq','==')
w('idm_after',(a+'REPLACE ==QQ== BY ==X(4)==').ljust(72)+'A.  \n'+a+'.\n'+it,a+'REPLACE ==QQ== BY ==X(4)==\n'+a+'.\n'+it)
w('idc_dot',(a+'COPY CP REPLACING ==QQ==').ljust(72)+'V1. \n'+a+'  BY ==X(4)==.\n',a+'COPY CP REPLACING ==QQ==\n'+a+'  BY ==X(4)==.\n')
w('idc_dot2',(a+'COPY CP REPLACING ==QQ==').ljust(72)+'.\n'+a+'  BY ==X(4)==.\n',a+'COPY CP REPLACING ==QQ==\n'+a+'  BY ==X(4)==.\n')
w('idc_eq',(a+'COPY CP REPLACING ==QQ==').ljust(72)+'==\n'+a+'  BY ==X(4)==.\n',a+'COPY CP REPLACING ==QQ==\n'+a+'  BY ==X(4)==.\n')
open('CP.cpy','w').write(it)
# made by COPY REPLACING: a REPLACE statement, in area B after the change of columns
open('CR.cpy','w').write(a+'XX\n'+it); w('made',a+'COPY CR REPLACING ==XX== BY ==REPLACE ==QQ== BY ==X(4)==.==.\n',None)
open('CS.cpy','w').write(a+'XX ==QQ== BY ==X(4)==.\n'+it); w('madeword',a+'COPY CS REPLACING ==XX== BY ==REPLACE==.\n',None)
open('CL.cpy','w').write(' '*66+'XX\n'+a+' ==QQ== BY ==X(4)==.\n'+it); w('madelong',a+'COPY CL REPLACING ==XX== BY ==REPLACE==.\n',None)
# copybook without a line end
open('RN.cpy','w').write(a+A); w('nonl',a+'COPY RN. '+B+'\n'+it,a+'COPY RN.\n'+a+B+'\n'+it)
open('nolf.cbl','w').write(h+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY "x".\n'+s+'GOBACK.\n'+a+A+' '+B)
# the end of the unit
def units(sep,kind='END PROGRAM T.'):
    return h+a+'01 A1 PIC X(4) VALUE "abcd".\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY A1.\n'+s+'CALL "U".\n'+s+'GOBACK.\n'+a+'REPLACE ==WXYZ== BY ==OOPS==.'+sep+kind+'\n'+h.replace('T.','U.')+a+'01 U1 PIC X(4) VALUE "wxyz".\n01 X.\n'.replace('01 X.\n','')+a+'01 OOPS PIC X(4) VALUE "oops".\n'+a+'01 WXYZ PIC X(4) VALUE "wxyz".\n'.replace('WXYZ','W2')+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY U1.\n'+a+'END PROGRAM U.\n'
def units2(sep):
    v='IDENTIFICATION DIVISION.'
    return h+a+'01 A1 PIC X(4) VALUE "abcd".\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY A1.\n'+s+'CALL "U".\n'+s+'GOBACK.\n'+a+'REPLACE =="wxyz"== BY =="oops"==.'+sep+'END PROGRAM T.\n'+h.replace('T.','U.')+a+'01 U1 PIC X(4) VALUE "wxyz".\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY U1.\n'+a+'END PROGRAM U.\n'
open('unit.cbl','w').write(units2(' ')); open('unit_m.cbl','w').write(units2(N))
# in EXEC SQL
def sql(sep): return s+'REPLACE ==QQ== BY ==ZZ==.'+sep+'EXEC SQL\n'+s+'CREATE OR REPLACE VIEW V AS SELECT 1 A FROM DUAL\n'+s+'END-EXEC.\n'
w('exec','','',sql(' '),sql('\n'+s))
# refused, then a valid one
R='REPLACE ==== BY ==X==.'
rest('refthen',[R,B]); w('refthen_only',a+R+'\n'+a+'01 A1 PIC X.\n',None)
rest('refend',[B,R])
# comment-entries
hd=a+'IDENTIFICATION DIVISION. PROGRAM-ID. T.\n'
def ce(sep): return hd+a+B+sep+'AUTHOR. ME. REPLACE OFF.\n'+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'
w('comment',it,it,head=ce(' ')); 
open('comment_m.cbl','w').write(ce(N)+it+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY A1.\n'+s+'GOBACK.\n')
def ce2(sep): return hd+a+'REPLACE ==QQ== BY ==X(3)==.'+sep+B+sep+'AUTHOR. ME.\n'+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'
open('comment2.cbl','w').write(ce2(' ')+it+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY A1.\n'+s+'GOBACK.\n')
open('comment2_m.cbl','w').write(ce2(N)+it+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY A1.\n'+s+'GOBACK.\n')
# inline comment behind
w('inline',a+A+' *> '+B+'\n'+a+'01 A1 PIC QQ VALUE "abc".\n',a+A+'\n'+a+'01 A1 PIC QQ VALUE "abc".\n')
# debugging line
def deb(sep):
    return a+'IDENTIFICATION DIVISION.\n'+a+'PROGRAM-ID. T.\n'+a+'ENVIRONMENT DIVISION.\n'+a+'CONFIGURATION SECTION.\n'+a+'SOURCE-COMPUTER. X WITH DEBUGGING MODE.\n'+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n      D'+A+sep+B+'\n'+it+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY A1.\n'+s+'GOBACK.\n'
open('debug.cbl','w').write(deb(' ')); open('debug_m.cbl','w').write(deb('\n      D'))
open('debugoff.cbl','w').write(deb(' ').replace(' WITH DEBUGGING MODE','')); open('debugoff_m.cbl','w').write(deb('\n      D').replace(' WITH DEBUGGING MODE',''))
# a REPLACE made by REPLACE
w('madeby',a+'REPLACE ==XX== BY ==REPLACE==. XX ==QQ== BY ==X(4)==.\n'+it,a+'REPLACE ==XX== BY ==REPLACE==.\n'+a+'XX ==QQ== BY ==X(4)==.\n'+it)
rest('madeby2',['REPLACE ==XX== BY ==REPLACE OFF==.','XX.'],a+'01 A1 PIC X.\n')
rest('changes',['REPLACE ==X(4)== BY ==X(3)==.',B])
rest('copybehind',[A,'COPY CP.'],'')
rest('extradot',[A,'.',B])
# free and variable format
f='IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n%s\nPROCEDURE DIVISION.\nDISPLAY A1.\nGOBACK.\n'
i='01 A1 PIC QQ VALUE "abcd".'
open('free.cbl','w').write(f%(A+' '+B+'\n'+i)); open('free_m.cbl','w').write(f%(A+'\n'+B+'\n'+i))
open('freelong.cbl','w').write(f%(A+' '*60+B+'\n'+i)); open('freelong_m.cbl','w').write(f%(A+'\n'+B+'\n'+i))
# LEADING, ALSO/LAST
w('last',a+'REPLACE ==QQ== BY ==X(4)==. REPLACE ALSO ==RR== BY ==VALUE==.\n'+a+'01 A1 PIC QQ RR "abcd".\n',a+'REPLACE ==QQ== BY ==X(4)==.\n'+a+'REPLACE ALSO ==RR== BY ==VALUE==.\n'+a+'01 A1 PIC QQ RR "abcd".\n')
w('dot73c',(a+'COPY CP REPLACING ==QQ== BY ==X(4)==').ljust(72)+'.\n'+a+'01 B1 PIC X.\n',a+'COPY CP REPLACING ==QQ== BY ==X(4)==\n'+a+'01 B1 PIC X.\n')
w('dot73r',(a+'REPLACE ==QQ== BY ==X(4)==').ljust(72)+'.\n'+it,a+'REPLACE ==QQ== BY ==X(4)==\n'+it)
w('dot73q',(a+'REPLACE ==QQ== BY ==X(4)==').ljust(72)+'.\n'+a+'01 B1 PIC X.\n'+it,a+'REPLACE ==QQ== BY ==X(4)==\n'+a+'01 B1 PIC X.\n'+it)
