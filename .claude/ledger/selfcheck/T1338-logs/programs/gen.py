import os,re
D='/home/demo/.cobaltite/scratch-moved/t1338-design/p/'
F={}
def fn(name,link,using,ret,body,ws='',refs=''):
    rep=f"ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    {refs}.\n" if refs else ''
    F[name]=f"IDENTIFICATION DIVISION.\nFUNCTION-ID. {name}.\n{rep}DATA DIVISION.\n{'WORKING-STORAGE SECTION.'+chr(10)+ws if ws else ''}LINKAGE SECTION.\n{link}01 R {ret}.\nPROCEDURE DIVISION{' USING '+using if using else ''} RETURNING R.\n{body}    GOBACK.\nEND FUNCTION {name}.\n"
fn('CHANGE','01 P PIC 9(4).\n','P','PIC 9(4)','    ADD 1 TO P.\n    MOVE P TO R.\n')
fn('ONE','01 P PIC 9(4).\n','P','PIC 9(4)','    COMPUTE R = P + 1.\n')
fn('ADDUP','01 P PIC 9(4).\n01 Q PIC 9(4).\n','P Q','PIC 9(4)','    COMPUTE R = P + Q.\n')
fn('CALLER','01 P PIC 9(4).\n','P','PIC 9(4)','    MOVE P TO R.\n    CALL "S".\n')
GRP='01 G.\n  05 G1 PIC X(2).\n  05 G2 PIC 9(4).\n'
fn('CHG',GRP,'G','PIC X(6)','    MOVE G TO R.\n    ADD 1 TO G2.\n')
fn('TXG',GRP,'G','PIC X(6)','    MOVE G TO R.\n    ADD 1 TO G2.\n')
fn('NUMG',GRP,'G','PIC 9(4)','    MOVE G2 TO R.\n')
fn('CHNG',GRP,'G','PIC 9(4)','    ADD 1 TO G2.\n    MOVE G2 TO R.\n')
fn('TEN','01 G.\n  05 G1 PIC X(5).\n  05 G2 PIC X(5).\n','G','PIC X(5)','    MOVE G2 TO R.\n    MOVE "*" TO G1.\n')
fn('TWELVE','01 G.\n  05 G1 PIC X(12).\n','G','PIC X(5)','    MOVE G1 TO R.\n')
fn('TXT6','01 P PIC X(6).\n','P','PIC X(6)','    MOVE P TO R.\n    MOVE "zzzzzz" TO P.\n')
fn('TX',GRP,'G','PIC X(6)','    MOVE G TO R.\n')
fn('NUM4','01 P PIC 9(4).\n','P','PIC 9(4)','    MOVE P TO R.\n')
def unit(name,ws='',proc='',link='',using='',refs='',env='',file='',local='',after='',inner='',attr=''):
    rep=''
    if refs or env:
        rep="ENVIRONMENT DIVISION.\n"+(f"CONFIGURATION SECTION.\nREPOSITORY.\n    {' '.join('FUNCTION '+r for r in refs.split())}.\n" if refs else '')+env
    dd="DATA DIVISION.\n"+(f"FILE SECTION.\n{file}" if file else '')+(f"WORKING-STORAGE SECTION.\n{ws}" if ws else '')+(f"LOCAL-STORAGE SECTION.\n{local}" if local else '')+(f"LINKAGE SECTION.\n{link}" if link else '')+after
    return f"IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}{attr}.\n{rep}{dd}PROCEDURE DIVISION{' USING '+using if using else ''}.\n{proc}{inner}END PROGRAM {name}.\n"
W='01 X PIC 9(4) VALUE 12.\n01 Y PIC 9(4) VALUE 30.\n01 K PIC 9(4) VALUE 4.\n01 I PIC 9(4) VALUE 1.\n01 J PIC 9(4) VALUE 2.\n01 Z PIC 9(5).\n01 TAB.\n  05 T PIC 9(4) OCCURS 5 VALUE 7.\n'
EXP={}
def prog(name,expect,*units,pre='',fns=None):
    text=''.join(units)
    used=set(fns) if fns is not None else {f for f in F if re.search(r'FUNCTION '+f+r'\b',text)}
    for f in list(used): used|={h for h in F if h!=f and re.search(r'FUNCTION '+h+r'\b',F[f])}
    open(D+name+'.cbl','w').write(pre+''.join(F[f] for f in F if f in used)+text); EXP[name]=expect
end='    STOP RUN.\n'; back='    GOBACK.\n'
def top(ws,proc): return unit('TOP',ws,proc+end)
T1='01 T1 PIC 9(4) VALUE 12.\n01 T2 PIC 9(4) VALUE 30.\n'
def sub(expect,name,ws,proc,refs,using='T1 T2',call=None,link='01 LA PIC 9(4).\n01 LB PIC 9(4).\n',**k):
    prog(name,expect,top(T1,(call or f'    CALL "SUB" USING {using}.\n')+'    DISPLAY T1 " " T2.\n'),unit('SUB',ws,proc+back,link,'LA LB',refs,**k),*EX)
EX=[]
S_KEEP=unit('OTHER','','    CONTINUE.\n'+back,'01 L PIC 9(4).\n','L')
# ---- places
sub('00013 / 0013 0030','pl_link',W,'    COMPUTE Z = CHANGE (LA).\n    DISPLAY Z.\n','CHANGE')
sub('00031 00013 / 0012 0031','pl_linktab',W,'    MOVE 2 TO I. COMPUTE Z = CHANGE (LT (I)).\n    DISPLAY Z.\n    COMPUTE Z = ONE (LT (1)). DISPLAY Z.\n','CHANGE ONE',call='    MOVE 12 TO A (1). MOVE 30 TO A (2). CALL "SUB" USING AA. MOVE A (1) TO T1. MOVE A (2) TO T2.\n',link='01 LA.\n  05 LT PIC 9(4) OCCURS 2.\n01 LB PIC 9.\n') if False else None
prog('pl_table','00031 / 0012 0031',top('01 AA.\n  05 A PIC 9(4) OCCURS 2.\n','    MOVE 12 TO A (1). MOVE 30 TO A (2).\n    CALL "SUB" USING AA.\n    DISPLAY A (1) " " A (2).\n'),unit('SUB',W,'    COMPUTE Z = CHANGE (LT (J)).\n    DISPLAY Z.\n'+back,'01 LA.\n  05 LT PIC 9(4) OCCURS 2.\n','LA','CHANGE'))
prog('pl_redef','00013 0013',top(T1,'    CALL "SUB" USING T1.\n    DISPLAY T1.\n'),unit('SUB',W,'    COMPUTE Z = CHANGE (LV).\n    DISPLAY Z.\n'+back,'01 LA PIC X(4).\n01 LV REDEFINES LA PIC 9(4).\n','LA','CHANGE'))
FE='INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FF ASSIGN TO "ff.dat" ORGANIZATION SEQUENTIAL.\n    SELECT FG ASSIGN TO "fg.dat" ORGANIZATION SEQUENTIAL.\n'
prog('pl_file','00013, 0013; 00014 by the second record; file has 0014',unit('MAIN',W,'    OPEN OUTPUT FF. MOVE 12 TO FR.\n    COMPUTE Z = CHANGE (FR). DISPLAY Z " " FR.\n    COMPUTE Z = CHANGE (FQ). DISPLAY Z " " FR.\n    WRITE FR. CLOSE FF. OPEN INPUT FF. READ FF. DISPLAY FR.\n    COMPUTE Z = ONE (FR). DISPLAY Z. CLOSE FF.\n'+end,refs='CHANGE ONE',env=FE,file='FD FF.\n01 FR PIC 9(4).\n01 FQ PIC 9(4).\nFD FG.\n01 FX PIC 9(4).\n'))
prog('pl_samearea','00013, FX 0013',unit('MAIN',W,'    OPEN OUTPUT FF. MOVE 12 TO FR.\n    COMPUTE Z = CHANGE (FX). DISPLAY Z " " FR.\n    CLOSE FF.\n'+end,refs='CHANGE',env=FE+'I-O-CONTROL.\n    SAME RECORD AREA FOR FF FG.\n',file='FD FF.\n01 FR PIC 9(4).\nFD FG.\n01 FX PIC 9(4).\n'))
prog('rc_samearea','refused, operand FR',unit('MAIN',W,'    OPEN OUTPUT FF. MOVE 12 TO FR.\n    COMPUTE Z = FR + CHANGE (FX). DISPLAY Z " " FR.\n    CLOSE FF.\n'+end,refs='CHANGE',env=FE+'I-O-CONTROL.\n    SAME RECORD AREA FOR FF FG.\n',file='FD FF.\n01 FR PIC 9(4).\nFD FG.\n01 FX PIC 9(4).\n'))
prog('rc_file2','refused, operand FR',unit('MAIN',W,'    OPEN OUTPUT FF. MOVE 12 TO FR.\n    COMPUTE Z = FR + CHANGE (FQ). DISPLAY Z " " FR.\n    CLOSE FF.\n'+end,refs='CHANGE',env=FE,file='FD FF.\n01 FR PIC 9(4).\n01 FQ PIC 9(4).\nFD FG.\n01 FX PIC 9(4).\n'))
prog('rn_file_other','00043: another file is another storage',unit('MAIN',W,'    OPEN OUTPUT FF FG. MOVE 12 TO FR. MOVE 30 TO FX.\n    COMPUTE Z = FX + CHANGE (FR). DISPLAY Z " " FR.\n    CLOSE FF FG.\n'+end,refs='CHANGE',env=FE,file='FD FF.\n01 FR PIC 9(4).\nFD FG.\n01 FX PIC 9(4).\n'))
prog('pl_hostfd','refused: HOSTFD',unit('MAIN',W,'    OPEN OUTPUT FF. MOVE 12 TO FR.\n    COMPUTE Z = CHANGE (FR). DISPLAY Z " " FR.\n    CLOSE FF.\n'+end,refs='CHANGE',env=FE,file='FD FF.\n01 FR PIC 9(4).\nFD FG.\n01 FX PIC 9(4).\n'),pre='$SET HOSTFD\n')
prog('pl_ext','00013, 0013 seen in OTHR',unit('MAIN',W+'01 E PIC 9(4) EXTERNAL.\n','    MOVE 12 TO E. COMPUTE Z = CHANGE (E). DISPLAY Z.\n    CALL "OTHR".\n'+end,refs='CHANGE'),unit('OTHR','01 E PIC 9(4) EXTERNAL.\n','    DISPLAY E.\n'+back))
prog('pl_extfile','00013 0013',unit('MAIN',W,'    OPEN OUTPUT FF. MOVE 12 TO FR.\n    COMPUTE Z = CHANGE (FR). DISPLAY Z " " FR.\n    CLOSE FF.\n'+end,refs='CHANGE',env=FE,file='FD FF EXTERNAL.\n01 FR PIC 9(4).\nFD FG.\n01 FX PIC 9(4).\n'))
prog('pl_glob','00013 0013; INNER 00014 0014; LA of SUB from INNER',top(T1,'    CALL "SUB" USING T1. DISPLAY T1.\n'),unit('SUB',W+'01 GG PIC 9(4) GLOBAL VALUE 12.\n','    COMPUTE Z = CHANGE (GG). DISPLAY Z " " GG.\n    CALL "INNER". DISPLAY GG " " LA.\n'+back,'01 LA PIC 9(4) GLOBAL.\n','LA','CHANGE',inner=unit('INNER','01 Z PIC 9(5).\n','    COMPUTE Z = CHANGE (GG). DISPLAY Z.\n    COMPUTE Z = CHANGE (LA). DISPLAY Z.\n'+back)))
prog('pl_local','00013 0013',unit('MAIN',W,'    COMPUTE Z = CHANGE (LS). DISPLAY Z " " LS.\n'+end,refs='CHANGE',local='01 LS PIC 9(4) VALUE 12.\n'))
F['REENT']="IDENTIFICATION DIVISION.\nFUNCTION-ID. REENT.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC 9(4).\n01 R PIC 9(4).\nPROCEDURE DIVISION USING P RETURNING R.\n    ADD 1 TO P.\n    CALL 'UNIT' USING BY CONTENT 'N'.\n    MOVE P TO R.\n    GOBACK.\nEND FUNCTION REENT.\n"
prog('pl_localagain','in: 0005; out: 0014 LS 0014; two storages',top('','    CALL "UNIT" USING "Y".\n').replace('DATA DIVISION.\n',''),unit('UNIT','01 Z PIC 9(5).\n','    IF LK = "N" MOVE 5 TO LS DISPLAY "in " LS GOBACK END-IF.\n    ADD 1 TO LS.\n    COMPUTE Z = REENT (LS).\n    DISPLAY "out " Z " " LS.\n'+back,'01 LK PIC X.\n','LK','REENT',local='01 LS PIC 9(4) VALUE 12.\n'))
prog('pl_based','00013 0013',unit('MAIN',W,'    SET ADDRESS OF LC TO ADDRESS OF X.\n    COMPUTE Z = CHANGE (LC). DISPLAY Z " " X.\n'+end,'01 LC PIC 9(4).\n','', 'CHANGE'))
prog('pl_qual','00013 0004 0013',unit('MAIN','01 Q1.\n  05 E PIC 9(4) VALUE 4.\n01 Q2.\n  05 E PIC 9(4) VALUE 12.\n01 Z PIC 9(5).\n','    COMPUTE Z = CHANGE (E OF Q2). DISPLAY Z " " E OF Q1 " " E OF Q2.\n'+end,refs='CHANGE'))
fn('PASSON','01 P PIC 9(4).\n','P','PIC 9(4)','    COMPUTE R = CHANGE (P).\n',refs='FUNCTION CHANGE')
fn('OWNR','01 P PIC 9(4).\n','P','PIC 9(4)','    MOVE P TO R.\n    COMPUTE R = CHANGE (R) + 1.\n',refs='FUNCTION CHANGE')
fn('OWNR0','01 P PIC 9(4).\n','P','PIC 9(4)','    COMPUTE R = CHANGE (R).\n',refs='FUNCTION CHANGE')
prog('pl_passon','00013 0013: a parameter of the function goes on',unit('MAIN',W,'    COMPUTE Z = PASSON (X). DISPLAY Z " " X.\n'+end,refs='PASSON'),fns=['CHANGE','PASSON'])
prog('pl_ownr','00014 0012',unit('MAIN',W,'    COMPUTE Z = OWNR (X). DISPLAY Z " " X.\n'+end,refs='OWNR'),fns=['CHANGE','OWNR'])
prog('pl_ownr0','UCA081',unit('MAIN',W,'    COMPUTE Z = OWNR0 (X). DISPLAY Z " " X.\n'+end,refs='OWNR0'),fns=['CHANGE','OWNR0'])
prog('pl_notgiven','00013 then P is used, but called without',top(T1,'    CALL "SUB" USING T1.\n    DISPLAY "back".\n'),unit('SUB',W,'    COMPUTE Z = CHANGE (LA). DISPLAY Z.\n    COMPUTE Z = CHANGE (LB). DISPLAY Z.\n'+back,'01 LA PIC 9(4).\n01 LB PIC 9(4).\n','LA LB','CHANGE'))
prog('pl_conds','NO YES 0014',top(T1,'    CALL "SUB" USING T1. DISPLAY T1.\n'),unit('SUB',W,'    IF CHANGE (LA) = 1 DISPLAY "YES" ELSE DISPLAY "NO".\n    EVALUATE TRUE WHEN CHANGE (LA) = 14 DISPLAY "YES" WHEN OTHER DISPLAY "NO" END-EVALUATE.\n'+back,'01 LA PIC 9(4).\n','LA','CHANGE'))
# ---- what stands beside
sub('00043; 0013','rn_y',W,'    COMPUTE Z = Y + CHANGE (LA).\n    DISPLAY Z.\n','CHANGE')
sub('43 / 2 / Y 44','rn_recv',W,'    ADD CHANGE (LA) TO Y. DISPLAY Y.\n    MOVE CHANGE (LA) TO T (J). DISPLAY T (2).\n    COMPUTE LA = CHANGE (LA) + 1. DISPLAY LA.\n','CHANGE')
sub('refused operand LB','rc_linkop',W,'    COMPUTE Z = LB + CHANGE (LA).\n    DISPLAY Z.\n','CHANGE')
sub('refused receiver LB','rc_linkrecv',W,'    ADD CHANGE (LA) TO LB.\n','CHANGE')
sub('00043 00043 : computes only','rn_pure',W,'    COMPUTE Z = LB + ONE (LA).\n    DISPLAY Z.\n    COMPUTE Z = ADDUP (LA LB) + LA. DISPLAY Z.\n    COMPUTE Z = ONE (LA) + ONE (LB). DISPLAY Z.\n','ONE ADDUP')
sub('00044: ONE (Y) beside CHANGE (LA)','rn_two',W,'    COMPUTE Z = ONE (Y) + CHANGE (LA).\n    DISPLAY Z.\n','ONE CHANGE')
sub('refused operand LB','rc_two',W,'    COMPUTE Z = ONE (LB) + CHANGE (LA).\n    DISPLAY Z.\n','ONE CHANGE')
EX=[S_KEEP]
sub('refused operand K, given to OTHER before','rc_given',W,'    CALL "OTHER" USING K.\n    COMPUTE Z = K + CHANGE (LA).\n    DISPLAY Z.\n','CHANGE')
sub('00016: a copy was given','rn_content',W,'    CALL "OTHER" USING BY CONTENT K.\n    COMPUTE Z = K + CHANGE (LA).\n    DISPLAY Z.\n','CHANGE')
EX=[]
# K of UNIT really is LA: UNIT gives K to B, B calls UNIT again with it
def again(line): return [top('01 T1 PIC 9(4) VALUE 0.\n','    CALL "UNIT" USING T1 "A".\n'),unit('UNIT','01 K PIC 9(4) VALUE 4.\n01 Z PIC 9(5).\n01 A PIC 9(4).\n','    IF LK = "A" CALL "B" USING K GOBACK END-IF.\n'+line+'    DISPLAY Z.\n'+back,'01 LA PIC 9(4).\n01 LK PIC X.\n','LA LK','CHANGE',local='01 LSX PIC X.\n'),unit('B','','    CALL "UNIT" USING L "B".\n'+back,'01 L PIC 9(4).\n','L')]
prog('rc_again','refused operand K',*again('    COMPUTE Z = K + CHANGE (LA).\n'))
prog('seq_again1','00010 (function first)',*again('    MOVE CHANGE (LA) TO A. COMPUTE Z = K + A.\n'))
prog('seq_again2','00009 (operand first)',*again('    MOVE K TO A. COMPUTE Z = A + CHANGE (LA).\n'))
def ext(line,op='E'): return [unit('MAIN','01 E PIC 9(4) EXTERNAL.\n','    MOVE 4 TO E. CALL "SUB" USING E.\n'+end),unit('SUB','01 E PIC 9(4) EXTERNAL.\n01 Z PIC 9(5).\n01 A PIC 9(4).\n',line+'    DISPLAY Z.\n'+back,'01 LA PIC 9(4).\n','LA','CHANGE')]
prog('rc_ext','refused operand E',*ext('    COMPUTE Z = E + CHANGE (LA).\n'))
prog('seq_ext1','00010',*ext('    MOVE CHANGE (LA) TO A. COMPUTE Z = E + A.\n'))
prog('seq_ext2','00009',*ext('    MOVE E TO A. COMPUTE Z = A + CHANGE (LA).\n'))
def glo(line,arg='K'): return [unit('MAIN','01 K PIC 9(4) GLOBAL VALUE 4.\n01 Z PIC 9(5) GLOBAL.\n01 A PIC 9(4) GLOBAL.\n01 GT GLOBAL.\n  05 GE PIC 9(4) OCCURS 5 INDEXED BY IX.\n',f'    SET IX TO 2.\n    CALL "INNER" USING {arg}.\n'+end,refs='CHANGE CHIX',inner=unit('INNER','',line+'    DISPLAY Z.\n'+back,'01 LA PIC 9(4).\n01 LX REDEFINES LA PIC S9(9) COMP-5.\n' if False else '01 LA PIC 9(4).\n','LA'))]
F['CHIX']="IDENTIFICATION DIVISION.\nFUNCTION-ID. CHIX.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC S9(9) COMP-5.\n01 R PIC 9(4).\nPROCEDURE DIVISION USING P RETURNING R.\n    MOVE 0 TO P.\n    MOVE 1 TO R.\n    GOBACK.\nEND FUNCTION CHIX.\n"
prog('rc_glob','refused operand K',*glo('    COMPUTE Z = K + CHANGE (LA).\n'))
prog('seq_glob1','00010',*glo('    MOVE CHANGE (LA) TO A. COMPUTE Z = K + A.\n'))
prog('seq_glob2','00009',*glo('    MOVE K TO A. COMPUTE Z = A + CHANGE (LA).\n'))
def idx(line): return [unit('MAIN','01 Z PIC 9(5) GLOBAL.\n01 A PIC 9(4) GLOBAL.\n01 GT GLOBAL.\n  05 GE PIC 9(4) OCCURS 5 INDEXED BY IX.\n','    SET IX TO 1. MOVE 0 TO Z.\n    CALL "INNER" USING IX.\n'+end,refs='CHIX',inner=unit('INNER','',line+'    DISPLAY Z.\n'+back,'01 LA PIC S9(9) COMP-5.\n','LA'))]
prog('rc_index','refused operand IX',*idx('    IF IX = CHIX (LA) MOVE 1 TO Z.\n'))
prog('seq_index1','00000 or 1',*idx('    MOVE CHIX (LA) TO A. IF IX = A MOVE 1 TO Z.\n'))
prog('seq_index2','1',*idx('    IF IX = 1 MOVE 1 TO Z.\n'))
def rc(line,inner=False):
    s=unit('SUB','01 Z PIC S9(5).\n01 A PIC 9(4).\n',line+'    DISPLAY Z.\n    MOVE 0 TO RETURN-CODE.\n'+back,'01 LA PIC S9(9) COMP-5.\n','LA','' if inner else 'CHIX')
    m=lambda i:unit('MAIN','','    MOVE 7 TO RETURN-CODE. CALL "SUB" USING RETURN-CODE.\n    DISPLAY RETURN-CODE. MOVE 0 TO RETURN-CODE.\n'+end,refs='CHIX' if i else '',inner=i).replace('DATA DIVISION.\nPROC','PROC')
    return [m(s)] if inner else [m(''),s]
prog('rn_rc','own RETURN-CODE of SUB: runs',*rc('    MOVE 9 TO RETURN-CODE.\n    COMPUTE Z = RETURN-CODE + CHIX (LA).\n'),pre='$SET NOP64\n')
prog('seq_rc1','same as rn_rc',*rc('    MOVE 9 TO RETURN-CODE.\n    MOVE CHIX (LA) TO A. COMPUTE Z = RETURN-CODE + A.\n'),pre='$SET NOP64\n')
prog('seq_rc2','same as rn_rc',*rc('    MOVE 9 TO RETURN-CODE.\n    MOVE RETURN-CODE TO Z. COMPUTE Z = Z + CHIX (LA).\n'),pre='$SET NOP64\n')
prog('rc_rcinner','refused (register given in the family)',*rc('    MOVE 9 TO RETURN-CODE.\n    COMPUTE Z = RETURN-CODE + CHIX (LA).\n',True),pre='$SET NOP64\n')
prog('seq_rcinner1','?',*rc('    MOVE 9 TO RETURN-CODE.\n    MOVE CHIX (LA) TO A. COMPUTE Z = RETURN-CODE + A.\n',True),pre='$SET NOP64\n')
def adr(line): return [unit('MAIN',W+'01 A PIC 9(4).\n','    SET ADDRESS OF LC TO ADDRESS OF K.\n'+line+'    DISPLAY Z.\n'+end,'01 LC PIC 9(4).\n','','CHANGE')]
prog('rc_based','refused operand K',*adr('    COMPUTE Z = K + CHANGE (LC).\n'))
prog('rn_based','00035: Y has no address given',*adr('    COMPUTE Z = Y + CHANGE (LC).\n'))
prog('rc_extrecv','refused receiver E, and T (E)',*ext('    ADD CHANGE (LA) TO E. MOVE 0 TO Z.\n'))
prog('rc_exttell','refused E tells',*[u.replace('01 Z PIC 9(5).\n','01 Z PIC 9(5).\n01 TAB.\n  05 T PIC 9(4) OCCURS 9.\n') for u in ext('    MOVE CHANGE (LA) TO T (E). MOVE 0 TO Z.\n')])
prog('rn_localunit','00043: LOCAL-STORAGE SECTION, no CALL in the function',top(T1,'    CALL "SUB" USING T1.\n'),unit('SUB',W,'    COMPUTE Z = Y + CHANGE (LA). DISPLAY Z.\n    COMPUTE Z = LS + CHANGE (LA). DISPLAY Z.\n'+back,'01 LA PIC 9(4).\n','LA','CHANGE',local='01 LS PIC 9(4) VALUE 1.\n'))
prog('rc_ext2desc','refused: two descriptions of one EXTERNAL record in a contained unit',unit('MAIN','01 E EXTERNAL GLOBAL.\n  05 E1 PIC 9(4).\n','    MOVE 4 TO E1. CALL "INNER".\n'+end,refs='CHANGE',inner=unit('INNER','01 E EXTERNAL.\n  05 F1 PIC 9(4).\n01 Z PIC 9(5).\n','    COMPUTE Z = E1 + CHANGE (F1). DISPLAY Z.\n'+back)))

def ob(name,exp,stmt,call,link='',using='',items='',refs='CHANGE',more='',ctrl=''):
    text=("$SET OOCTRL(+W)\n")+''.join(F[f] for f in F if f in refs.split())+f"""IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Acc IS CLASS "acc".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 T1 PIC 9(4) VALUE 12.
PROCEDURE DIVISION.
    INVOKE Acc "go" {call}.
    DISPLAY T1.
    STOP RUN.
END PROGRAM MAIN.
{more}CLASS-ID. Acc INHERITS FROM Base.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    {' '.join('FUNCTION '+r for r in refs.split())}.
OBJECT SECTION.
CLASS-CONTROL.
    Acc IS CLASS "acc"
    Base IS CLASS "base".
CLASS-OBJECT.
OBJECT-STORAGE SECTION.
01 OI PIC 9(4) VALUE 12.
METHOD-ID. "go".
WORKING-STORAGE SECTION.
01 Z PIC 9(5).
01 ZX PIC 9(4) VALUE 3.
{link}PROCEDURE DIVISION{using}.
{stmt}    DISPLAY Z " " OI.
    EXIT METHOD.
END METHOD "go".
METHOD-ID. "bump".
PROCEDURE DIVISION.
    ADD 1 TO OI.
    EXIT METHOD.
END METHOD "bump".
END CLASS-OBJECT.
END CLASS Acc.
"""
    open(D+name+'.cbl','w').write(text); EXP[name]=exp
LK='LINKAGE SECTION.\n01 LA PIC 9(4).\n'
ob('ob_method','00013 0013: data of the object','    MOVE 12 TO OI. COMPUTE Z = CHANGE (OI).\n','')
ob('ob_link','00025 0012','    MOVE 12 TO OI. COMPUTE Z = OI + CHANGE (LA).\n','USING T1',LK,' USING LA')
SBUMP='''IDENTIFICATION DIVISION.
PROGRAM-ID. S.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Acc IS CLASS "acc".
PROCEDURE DIVISION.
    INVOKE Acc "bump".
    EXIT PROGRAM.
END PROGRAM S.
'''
ob('ob_calls1','function first','    MOVE 12 TO OI. MOVE CALLER (ZX) TO ZX. COMPUTE Z = OI + ZX.\n','',refs='CALLER',more=SBUMP)
ob('ob_calls2','operand first','    MOVE 12 TO OI. COMPUTE Z = OI. COMPUTE Z = Z + CALLER (ZX).\n','',refs='CALLER',more=SBUMP)
ob('ob_calls','K + CALLER: S enters bump (existing question)','    MOVE 12 TO OI. COMPUTE Z = OI + CALLER (LX).\n'.replace('LX','ZX'),'',refs='CALLER',more="IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Acc IS CLASS \"acc\".\nPROCEDURE DIVISION.\n    INVOKE Acc \"bump\".\n    EXIT PROGRAM.\nEND PROGRAM S.\n")
prog('rn_ext2','00016: another EXTERNAL record',unit('MAIN','01 E PIC 9(4) EXTERNAL.\n01 E2 PIC 9(4) EXTERNAL.\n01 Z PIC 9(5).\n','    MOVE 4 TO E. MOVE 11 TO E2. COMPUTE Z = E + CHANGE (E2). DISPLAY Z.\n'+end,refs='CHANGE'))
prog('rc_extas','refused: one record by AS',unit('MAIN','01 E PIC 9(4) EXTERNAL AS "XR".\n01 E2 PIC 9(4) EXTERNAL AS "XR".\n01 Z PIC 9(5).\n','    MOVE 4 TO E. COMPUTE Z = E + CHANGE (E2). DISPLAY Z.\n'+end,refs='CHANGE'))
prog('rn_ext2part','00012: another part of the record by two descriptions',unit('MAIN','01 E EXTERNAL GLOBAL.\n  05 E1 PIC 9(4).\n  05 E3 PIC 9(4).\n','    MOVE 4 TO E1. MOVE 7 TO E3. CALL "INNER".\n'+end,refs='CHANGE',inner=unit('INNER','01 E EXTERNAL.\n  05 F1 PIC 9(4).\n  05 F3 PIC 9(4).\n01 Z PIC 9(5).\n','    COMPUTE Z = E3 + CHANGE (F1). DISPLAY Z.\n'+back)))
sub('refused computed subscript','nb_link',W,'    COMPUTE Z = ONE (LT (I)). DISPLAY Z.\n','ONE',link='01 LA.\n  05 LT PIC 9(4) OCCURS 1.\n01 LB PIC 9(4).\n')
open(D+'nb_link.cbl','r+').write('') ; t=open(D+'nb_link.cbl').read(); open(D+'nb_link.cbl','w').write('$SET NOBOUND NOBOUNDOPT\n'+t)
prog('pl_localglob','00013 / 0013',unit('MAIN','01 A PIC X.\n','    CALL "INNER". DISPLAY LS.\n'+end,refs='CHANGE',local='01 LS PIC 9(4) GLOBAL VALUE 12.\n',inner=unit('INNER','01 Z PIC 9(5).\n','    COMPUTE Z = CHANGE (LS). DISPLAY Z.\n'+back)))
fn('SUBIT',GRP,'G','PIC 9(4)','    COMPUTE R = CHANGE (G2).\n',refs='FUNCTION CHANGE')
F['CHBL']=F['CHIX'].replace('CHIX','CHBL').replace('PIC S9(9) COMP-5','BINARY-LONG')
fn('CTX','01 P PIC 9.\n','P','PIC X(2)','    ADD 1 TO P.\n    MOVE "xy" TO R.\n')
# ---- other places
prog('ot_report','refused: in the REPORT SECTION',unit('MAIN',W,'    OPEN OUTPUT FF. INITIATE RP. COMPUTE Z = CHANGE (SC). TERMINATE RP. CLOSE FF.\n'+end,refs='CHANGE',env=FE,file='FD FF REPORT IS RP.\nFD FG.\n01 FX PIC 9(4).\n',after='REPORT SECTION.\nRD RP.\n01 DL TYPE DE LINE PLUS 1.\n  05 SC COLUMN 1 PIC 9(4) SOURCE X.\n'))
prog('ot_screen','refused: in the SCREEN SECTION',unit('MAIN',W,'    COMPUTE Z = CHANGE (SF).\n'+end,refs='CHANGE',after='SCREEN SECTION.\n01 SS.\n  05 SF LINE 1 COL 1 PIC 9(4) USING X.\n'))
prog('ot_cd','refused: in the COMMUNICATION SECTION',unit('MAIN',W,'    COMPUTE Z = CHANGE (CN).\n'+end,refs='CHANGE',after='COMMUNICATION SECTION.\nCD CC FOR INPUT.\n01 CR.\n  05 FILLER PIC X(80).\n  05 CN PIC 9(4).\n  05 FILLER PIC X(3).\n'))
prog('ot_block','refused: declared in the procedure division',unit('MAIN',W,'    DECLARE BL AS BINARY-LONG = 3.\n    COMPUTE Z = CHBL (BL).\n'+end,refs='CHBL'))
prog('ot_block_fix','00001',unit('MAIN',W+'01 BW BINARY-LONG.\n','    DECLARE BL AS BINARY-LONG = 3.\n    MOVE BL TO BW. COMPUTE Z = CHBL (BW). DISPLAY Z.\n'+end,refs='CHBL'))
prog('ot_cd_fix','00005',unit('MAIN',W,'    MOVE 4 TO CN. MOVE CN TO X. COMPUTE Z = CHANGE (X). DISPLAY Z.\n'+end,refs='CHANGE',after='COMMUNICATION SECTION.\nCD CC FOR INPUT.\n01 CR.\n  05 FILLER PIC X(80).\n  05 CN PIC 9(4).\n  05 FILLER PIC X(3).\n'))
prog('ot_report_fix','00013',unit('MAIN',W,'    OPEN OUTPUT FF. INITIATE RP. COMPUTE Z = CHANGE (X). DISPLAY Z. TERMINATE RP. CLOSE FF.\n'+end,refs='CHANGE',env=FE,file='FD FF REPORT IS RP.\nFD FG.\n01 FX PIC 9(4).\n',after='REPORT SECTION.\nRD RP.\n01 DL TYPE DE LINE PLUS 1.\n  05 SC COLUMN 1 PIC 9(4) SOURCE X.\n'))
prog('ot_screen_fix','00013',unit('MAIN',W,'    COMPUTE Z = CHANGE (X). DISPLAY Z.\n'+end,refs='CHANGE',after='SCREEN SECTION.\n01 SS.\n  05 SF LINE 1 COL 1 PIC 9(4) USING X.\n'))
prog('ot_cond','refused: a condition-name',unit('MAIN',W.replace('VALUE 12.','VALUE 12.\n  88 XC VALUE 12.',1),'    COMPUTE Z = CHANGE (XC).\n'+end,refs='CHANGE'))
# ---- groups
G10='01 H.\n  05 H1 PIC X(2) VALUE "ab".\n  05 H2 PIC 9(4) VALUE 7.\n  05 H3 PIC X(4) VALUE "WXYZ".\n01 V PIC X(6).\n01 V5 PIC X(5).\n01 X10 PIC X(10) VALUE "cd0009QRST".\n01 N4 PIC 9(4) VALUE 5.\n01 Z PIC 9(5).\n01 NE PIC ZZZ,ZZ9.99.\n01 AL PIC A(8) VALUE "abcdefgh".\n01 NN PIC N(8) USAGE NATIONAL.\n01 X3 PIC X(3) VALUE "123".\n01 JX PIC X(8) JUSTIFIED VALUE "JX0003".\n'
def g(name,exp,proc,refs,ws='',pre='',**k): prog(name,exp,unit('MAIN',G10+ws,proc+end,refs=refs,**k),pre=pre)
g('gr_ok','ab0007 0008 / WXYZ? / TXT6','    MOVE CHG (H) TO V. DISPLAY V " " H.\n    MOVE TEN (H) TO V5. DISPLAY V5 " " H.\n    MOVE TXT6 (X10) TO V. DISPLAY V.\n'.replace('    MOVE TXT6 (X10) TO V. DISPLAY V.\n','    MOVE "ab0007WXYZ" TO H. MOVE TXT6 (H) TO V. DISPLAY V " " H.\n    MOVE CHG (X10) TO V. DISPLAY V " " X10.\n'),'CHG TEN TXT6')
g('gr_short','error: fewer','    MOVE TWELVE (H) TO V5.\n','TWELVE')
g('gr_short_fix','runs','    MOVE H TO H12. MOVE TWELVE (H12) TO V5. DISPLAY V5.\n','TWELVE',ws='01 H12.\n  05 H12A PIC X(12).\n')
g('gr_shortx','error: fewer','    MOVE CHG (X3) TO V.\n','CHG')
g('gr_fornum','error S002','    COMPUTE Z = NUM4 (H).\n','NUM4')
g('gr_numfor','error S002','    MOVE CHG (N4) TO V.\n','CHG')
g('gr_numfor_fix','0005 ','    MOVE N4 TO HH. MOVE TX (HH) TO V. DISPLAY V.\n','TX',ws='01 HH.\n  05 HA PIC X(6).\n') 
g('gr_editfor','error S002','    MOVE CHG (NE) TO V.\n','CHG')
g('gr_alphafor','error S002','    MOVE CHG (AL) TO V.\n','CHG')
g('gr_natfor','error S002','    MOVE CHG (NN) TO V.\n','CHG')
g('gr_just','JX of 8: "  JX00"','    MOVE TXG (JX) TO V. DISPLAY V.\n','TXG') if False else None
g('gr_lit','[Q     ] [QQ0050] [      ] [000000] [5     ] [      ]','    MOVE TX ("Q") TO V. DISPLAY "[" V "]".\n    MOVE TX ("QQ0050ZZ") TO V. DISPLAY "[" V "]".\n    MOVE TX (SPACES) TO V. DISPLAY "[" V "]".\n    MOVE TX (ZERO) TO V. DISPLAY "[" V "]".\n    MOVE TX (5) TO V. DISPLAY "[" V "]".\n    MOVE TX (FUNCTION UPPER-CASE ("ab")) TO V. DISPLAY "[" V "]".\n','TX')
F.update({}) 
g('gr_expr','error S005','    MOVE TX (N4 + 1) TO V.\n','TX')
g('gr_natlit','?','    MOVE TX (N"ab") TO V. DISPLAY "[" V "]".\n','TX')
OD='01 N PIC 9 VALUE 2.\n01 O.\n  05 OE PIC X(2) OCCURS 1 TO 5 DEPENDING ON N.\n01 OB PIC X(4) VALUE "next".\n01 O2.\n  05 N2 PIC 9 VALUE 2.\n  05 OE2 PIC X OCCURS 1 TO 9 DEPENDING ON N2.\n01 OX.\n  05 OXR OCCURS 2.\n    10 OXH PIC X(6).\n    10 OXE PIC X OCCURS 4.\n'
SETO='    MOVE 5 TO N. MOVE "aabbccddee" TO O. MOVE 2 TO N.\n    MOVE 9 TO N2. MOVE "9QRSTUVWXY" TO O2. MOVE 2 TO N2.\n'
g('od_ten','ddee? all ten bytes; *    ccddee changed','\n'.join(['']) +SETO+'    MOVE TEN (O) TO V5. DISPLAY V5. MOVE 5 TO N. DISPLAY O " " OB.\n    MOVE TEN (O2) TO V5. DISPLAY V5.\n','TEN',ws=OD)
g('od_six','runs',SETO+'    MOVE TX (O) TO V. DISPLAY V.\n','TX',ws=OD)
g('od_twelve','error: 10 fewer than 12',SETO+'    MOVE TWELVE (O) TO V5.\n','TWELVE',ws=OD)
g('od_x6','PIC X(6): runs',SETO+'    MOVE TXT6 (O) TO V. DISPLAY V. MOVE 5 TO N. DISPLAY O.\n','TXT6',ws=OD)
g('os_ten','not yet, 2 to 10',SETO+'    MOVE TEN (O) TO V5. DISPLAY V5.\n','TEN',ws=OD,pre='$SET ODOSLIDE\n')
g('os_twelve','error',SETO+'    MOVE TWELVE (O) TO V5. DISPLAY V5.\n','TWELVE',ws=OD,pre='$SET ODOSLIDE\n')
g('os_enough','runs',SETO+'    MOVE 5 TO M. MOVE "abcdefmmmmm" TO MO. MOVE 1 TO M. MOVE TX (MO) TO V. DISPLAY V.\n','TX',ws=OD+'01 M PIC 9 VALUE 1.\n01 MO.\n  05 MA PIC X(5).\n  05 ME PIC X OCCURS 1 TO 5 DEPENDING ON M.\n',pre='$SET ODOSLIDE\n')
g('gr_elem','second row',SETO+'    MOVE "row1..1111row2..2222" TO OX. MOVE 2 TO N.\n    MOVE TEN (OXR (N)) TO V5. DISPLAY V5 " " OX.\n','TEN',ws=OD)
g('gr_elemshort','error: one element has 10, not 20',SETO+'    MOVE TWELVE (OXR (N)) TO V5.\n','TWELVE',ws=OD)
def bad(name,link,exp,pre=''):
    fn('BAD',link,'G','PIC X(6)','    MOVE SPACES TO R.\n'); g(name,exp,'    MOVE BAD (H) TO V. DISPLAY "[" V "]".\n','BAD',pre=pre); del F['BAD']
bad('gp_odo','01 G.\n  05 GN PIC 9.\n  05 GE PIC X OCCURS 1 TO 5 DEPENDING ON GN.\n','refused: OCCURS DEPENDING ON')
bad('gp_nat','01 G GROUP-USAGE NATIONAL.\n  05 GE PIC N(2).\n','refused: a national group')
bad('gp_bit','01 G.\n  05 GE PIC 1(8) USAGE BIT.\n','refused: BIT')
bad('gp_unb','01 G.\n  05 GN PIC 9.\n  05 GE PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON GN.\n','refused: UNBOUNDED')
bad('gp_ptr','01 G.\n  05 GP USAGE POINTER.\n','refused: has the pointer GP')
bad('gp_idx','01 G.\n  05 GP USAGE INDEX.\n','runs')
bad('gp_sign','01 G SIGN LEADING SEPARATE.\n  05 GP PIC S9(3).\n  05 GQ PIC XX.\n','runs')
fn('SUMG','01 G.\n  05 GT PIC 9(2) OCCURS 5 INDEXED BY GI.\n    88 G-ZERO VALUE 0.\n01 GV REDEFINES G.\n  05 GVE PIC X(10).\n','G','PIC 9(4)','    MOVE 0 TO R.\n    SET GI TO 1.\n    SEARCH GT WHEN GT (GI) = 3 MOVE GT (GI) TO R END-SEARCH.\n    IF G-ZERO (1) ADD 100 TO R END-IF.\n    ADD GT (5) TO R.\n    MOVE 9 TO GT (1).\n')
g('gr_table','00109? ; first 09','    MOVE "0001030006" TO H. COMPUTE Z = SUMG (H). DISPLAY Z " " H.\n','SUMG')
g('gr_beside_pure','00015','    COMPUTE Z = H2 + NUMG (H) + 1. DISPLAY Z.\n    MOVE NUMG (H) TO H2. DISPLAY H.\n','NUMG')
g('gr_beside','refused operand H2','    COMPUTE Z = H2 + CHNG (H).\n','CHNG')
g('gr_beside_behind','refused operand (over the parameter, same record given)','    COMPUTE Z = N4 + CHNG (H). DISPLAY Z.\n','CHNG')
prog('gr_link','ab0001 / LA0002ZZ',top('01 T PIC X(8) VALUE "LA0001ZZ".\n','    CALL "SUB" USING T. DISPLAY T.\n'),unit('SUB','01 V PIC X(6).\n01 E EXTERNAL.\n  05 E1 PIC X(8).\n','    MOVE CHG (LA) TO V. DISPLAY V.\n    MOVE "EE0020ZZ" TO E. MOVE CHG (E) TO V. DISPLAY V " " E.\n'+back,'01 LA.\n  05 LA1 PIC X(8).\n','LA','CHG'))
g('gr_behind','refused operand H3 (the whole argument counts)','    DISPLAY H3 TXG (H).\n','TXG')
g('gr_subit','00008 ab0008WXYZ: an item of a group parameter goes on','    COMPUTE Z = SUBIT (H). DISPLAY Z " " H.\n','SUBIT')
g('od_count','refused: N tells how long O is','    MOVE 2 TO N. MOVE "aabb" TO O. DISPLAY O CTX (N).\n','CTX',ws=OD)
g('gr_natlit6','as gr_natlit, for PIC X','    MOVE TXT6 (N"ab") TO V.\n','TXT6')
# ---- CALL AS
PX='IDENTIFICATION DIVISION.\nPROGRAM-ID. PX IS PROTOTYPE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 G.\n  05 G1 PIC X(%d).\nPROCEDURE DIVISION USING G.\nEND PROGRAM PX.\n'
PXB='IDENTIFICATION DIVISION.\nPROGRAM-ID. PX.\nDATA DIVISION.\nLINKAGE SECTION.\n01 G.\n  05 G1 PIC X(%d).\nPROCEDURE DIVISION USING G.\n    DISPLAY "[" G "]". MOVE "*" TO G1. GOBACK.\nEND PROGRAM PX.\n'
def ca(name,exp,n,call,pre=''):
    m=unit('MAIN',OD,SETO+call+'    MOVE 5 TO N. DISPLAY O.\n'+end,refs='ZZ').replace('FUNCTION ZZ','PROGRAM PX')
    open(D+name+'.cbl','w').write(pre+PX%n+m+PXB%n); EXP[name]=exp
ca('ca_ten','runs, ten bytes',10,'    CALL PX USING O.\n')
ca('ca_twelve','error 10 < 12',12,'    CALL PX USING O.\n')
ca('ca_two','runs today too',2,'    CALL PX USING O.\n')
ca('ca_content','ten bytes by content',10,'    CALL PX USING BY CONTENT O.\n')
ca('ca_slide','not known',10,'    CALL PX USING O.\n','$SET ODOSLIDE\n')
ca('ca_slide12','error',12,'    CALL PX USING O.\n','$SET ODOSLIDE\n')
ca('ca_part','not known',10,'    CALL PX USING O (1:N).\n')
EX=[S_KEEP]
sub('00043 by the way out','fx_linkop',W,'    MOVE CHANGE (LA) TO X. COMPUTE Z = LB + X.\n    DISPLAY Z.\n','CHANGE')
sub('00017 by the way out','fx_given',W,'    CALL "OTHER" USING K.\n    MOVE CHANGE (LA) TO X. COMPUTE Z = K + X.\n    DISPLAY Z.\n','CHANGE')
sub('0045 by the way out','fx_recv',W,'    MOVE CHANGE (LA) TO X. ADD X TO LB.\n','CHANGE')
sub('00013 by the way out, 0012 stays','fx_nobound',W,'    MOVE LT (I) TO X. COMPUTE Z = ONE (X). DISPLAY Z.\n','ONE')
t=open(D+'fx_nobound.cbl').read().replace('01 LA PIC 9(4).','01 LA.\n  05 LT PIC 9(4) OCCURS 1.'); open(D+'fx_nobound.cbl','w').write('$SET BOUND\n'+t.replace('MOVE LT (I) TO X. COMPUTE Z = ONE (X)','COMPUTE Z = ONE (LT (I))'))
EX=[]
g('fx_slide','cddee: the copy has all bytes which O has now','    MOVE 5 TO N. MOVE "aabbccddee" TO O.\n    MOVE O TO FIX. MOVE TEN (FIX) TO V5. DISPLAY V5.\n','TEN',ws=OD+'01 FIX.\n  05 F1 PIC X(5).\n  05 F2 PIC X(5).\n',pre='$SET ODOSLIDE\n')
g('fx_fornum','00012','    MOVE "0012" TO D4. MOVE D4 TO N4. COMPUTE Z = NUM4 (N4). DISPLAY Z.\n','NUM4',ws='01 D4.\n  05 D41 PIC X(4).\n')
GD='''IDENTIFICATION DIVISION.
FUNCTION-ID. NEXT-NO.
DATA DIVISION.
LINKAGE SECTION.
01 SERIES.
   05 KIND PIC X(2).
   05 LAST-NO PIC 9(4).
01 R PIC X(6).
PROCEDURE DIVISION USING SERIES RETURNING R.
    ADD 1 TO LAST-NO.
    MOVE SERIES TO R.
    GOBACK.
END FUNCTION NEXT-NO.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 INVOICES PIC X(10) VALUE "IN0041 EUR".
PROCEDURE DIVISION.
    CALL "BOOK" USING INVOICES.
    DISPLAY INVOICES.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. BOOK.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NEXT-NO.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 ORDERS.
   05 O-KIND PIC X(2) VALUE "OR".
   05 O-LAST PIC 9(4) VALUE 7.
01 N PIC X(6).
LINKAGE SECTION.
01 L PIC X(10).
PROCEDURE DIVISION USING L.
    MOVE NEXT-NO (L) TO N.
    DISPLAY N.
    MOVE NEXT-NO (ORDERS) TO N.
    DISPLAY N.
    MOVE NEXT-NO ("QU0001") TO N.
    DISPLAY N.
    GOBACK.
END PROGRAM BOOK.
'''
open(D+'gd_1.cbl','w').write(GD); EXP['gd_1']='IN0042 / OR0008 / QU0002 / IN0042 EUR'
GS=F['CHANGE'].replace('CHANGE','TAKE')+'''IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 T PIC 9(4) VALUE 5.
PROCEDURE DIVISION.
    CALL "SUB" USING T.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. SUB.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION TAKE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 E PIC 9(4) EXTERNAL.
01 K PIC 9(4) VALUE 10.
01 N PIC 9(4).
01 Z PIC 9(4).
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION USING L.
    MOVE 20 TO E.
%s    GOBACK.
END PROGRAM SUB.
'''
open(D+'gd_2.cbl','w').write(GS%'    COMPUTE Z = E + TAKE (L).\n    DISPLAY Z.\n'); EXP['gd_2']='refused operand E'
open(D+'gd_3.cbl','w').write(GS%'    COMPUTE Z = K + TAKE (L).\n    DISPLAY Z.\n    MOVE TAKE (L) TO N.\n    COMPUTE Z = E + N.\n    DISPLAY Z.\n'); EXP['gd_3']='0016 / 0027'
PX=PX.replace("01 G.\n  05 G1 PIC X(%d).","01 G PIC X(%d) JUSTIFIED."); PXB=PXB.replace("01 G.\n  05 G1 PIC X(%d).","01 G PIC X(%d) JUSTIFIED.").replace('MOVE "*" TO G1.','')
ca('cj_2','as today',2,'    CALL PX USING BY CONTENT O. MOVE 5 TO N. CALL PX USING BY CONTENT O.\n')
ca('cj_6','JUSTIFIED, varies',6,'    CALL PX USING BY CONTENT O.\n')
ca('cj_10','JUSTIFIED, varies',10,'    CALL PX USING BY CONTENT O.\n')
ca('cj_1','JUSTIFIED and shorter, as today',1,'    CALL PX USING BY CONTENT O.\n')
ca('cj_ref2','runs',2,'    MOVE 5 TO N. CALL PX USING O.\n')
import json; json.dump(EXP,open(D+'../expect.json','w'),indent=0)
print(len(EXP))
