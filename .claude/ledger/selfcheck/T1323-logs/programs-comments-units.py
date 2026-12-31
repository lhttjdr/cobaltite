exec(open('mk.py').read())
def au(after): return a+'IDENTIFICATION DIVISION.\n'+a+'PROGRAM-ID. T.\n'+a+'AUTHOR. ME.\n'+after+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'+a+'01 A1 PIC X(4) VALUE "abcd".\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY A1.\n'+s+'GOBACK.\n'
R2='REPLACE =="abcd"== BY =="zzzz"==.\n'
open('ce_b.cbl','w').write(au(s+R2)); open('ce_a.cbl','w').write(au(a+R2)); open('ce_same.cbl','w').write(au('').replace('ME.\n','ME. '+R2))
fr=lambda t: '\n'.join(x[7:] for x in t.split('\n'))
open('cef_next.cbl','w').write(fr(au(a+R2))); open('cef_same.cbl','w').write(fr(au('').replace('ME.\n','ME. '+R2)))
# models of the end of the unit and of comment-entries where main does not follow them yet: REPLACE OFF behind END PROGRAM; no REPLACE at all
open('unitoff.cbl','w').write(units2(' ')); open('unitoff_m.cbl','w').write(units2(N).replace('END PROGRAM T.\n','END PROGRAM T.\n'+a+'REPLACE OFF.\n'))
open('unitnl.cbl','w').write(units2(N)); open('unitnl_m.cbl','w').write(open('unitoff_m.cbl').read())
for n in ('ce_b','ce_same'): open(n+'_m.cbl','w').write(au(''))
open('cec.cbl','w').write(open('comment.cbl').read()); open('cec_m.cbl','w').write(open('comment.cbl').read().replace(' REPLACE OFF.',''))
nest=h+a+'01 A1 PIC X(4) VALUE "abcd".\n'+a+'PROCEDURE DIVISION.\n'+s+'REPLACE =="wxyz"== BY =="oops"==. CALL "U".\n'+s+'GOBACK.\n'+h.replace('T.','U.')+a+'01 U1 PIC X(4) VALUE "wxyz".\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY U1.\n'+a+'END PROGRAM U.\n'+a+'END PROGRAM T.\n'
open('nest.cbl','w').write(nest)
def uc(sep,off=''): return h+a+'PROCEDURE DIVISION.\n'+s+'GOBACK.\n'+a+'REPLACE ==DISPLAY W2== BY ==DISPLAY NOPE==.'+sep+'END PROGRAM T.\n'+off+h.replace('T.','U.')+a+'01 W2 PIC X VALUE "w".\n'+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY W2.\n'+s+'GOBACK.\n'+a+'END PROGRAM U.\n'
open('uc.cbl','w').write(uc(' ')); open('ucnl.cbl','w').write(uc(N)); open('uc_m.cbl','w').write(uc(N,a+'REPLACE OFF.\n'))
# P16: a word before REPLACE on the line, and a header of a comment-entry behind it
def p16(sep,fin='REPLACE OFF.',last='\n       '): return a+'IDENTIFICATION DIVISION.\n'+a+'PROGRAM-ID. T. '+B+sep+'AUTHOR. ME. '+fin+'\n'+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'+it+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY A1.\n'+s+'GOBACK.\n'
open('au1.cbl','w').write(p16(' ').replace('PROGRAM-ID. T. REPLACE ==QQ== BY','PROGRAM-ID. T. REPLACE ==QQ== BY')); open('au1_m.cbl','w').write(p16(N))
open('au0.cbl','w').write(p16(' ').replace(B+' ','')); open('au3.cbl','w').write(p16(' ','').replace('ME. \n','ME.\n'+s+'REPLACE OFF.\n'))

for n in ('au1','au1_m','au3'):
    x=open(n+'.cbl').read().replace('ME.','M.').replace('==QQ==','==Q==').replace('PIC QQ','PIC Q'); open(n+'.cbl','w').write(x)
