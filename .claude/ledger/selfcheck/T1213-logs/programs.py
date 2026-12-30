"""The programs of the rows, by id. name: (dialects, options, {file: text}). The first file is the program."""
SC='       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n'
ENV='       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n'
WS='       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n'
PD='       PROCEDURE DIVISION.\n'
def pid(n): return '       PROGRAM-ID. %s.\n'%n
def end(n): return '       END PROGRAM %s.\n'%n
def st(*l): return ''.join('           %s\n'%x for x in l)
def d(*l): return ''.join('      D    %s\n'%x for x in l)
N='       01 N PIC 9 VALUE 1.\n'
A=lambda sc: pid('M')+ENV+sc+WS+N+'      D01 X PIC 9 VALUE 2.\n'
P={}
def add(i,src,dialects=('MF',),opts=(),**files): P[i]=(dialects,list(opts),{'a.cbl':src,**{k.replace('_','.'):v for k,v in files.items()}})
ALL=('MF','IBM','GC','ISO:1985','RM')
main=lambda sc: A(sc)+PD+st('MOVE X TO N') if sc else pid('M')+ENV+'       SOURCE-COMPUTER. PC.\n'+WS+N+'      D01 X PIC 9 VALUE 2.\n'+PD+st('CONTINUE')
add('001',A(SC)+PD+st('MOVE X TO N')+d('ADD 1 TO N','PERFORM P1')+st('DISPLAY N','STOP RUN.')+'       P1.\n'+st('DISPLAY "P1".'),ALL)
add('002',main('')+d('ADD 1 TO N','PERFORM P1','MOVE MOVE ( TO','COPY NOTHERE.')+st('DISPLAY N','STOP RUN.')+'       P1.\n'+st('DISPLAY "P1".'),ALL,['--preprocess'])
add('003',pid('M')+ENV+SC+WS+N+'       01 G.\n      D    05 Y PIC X VALUE "Y".\n           05 Z PIC X VALUE "Z".\n'+PD+st('MOVE 5')+'      D        TO N MOVE 6\n               TO N\n'+st('DISPLAY N G','STOP RUN.'),ALL)
add('004',pid('M')+ENV+SC+WS+N+PD+d('DISPLAY','    "D"')+st('DISPLAY N','STOP RUN.'),ALL)
add('005',pid('M')+ENV+SC+WS+N+PD+st('PERFORM PX','DISPLAY N','STOP RUN.')+'      DPX.\n'+d('MOVE 3 TO N.'),ALL)
add('006',pid('M')+ENV+SC+WS+N+'      DCOPY ITEM1.\n'+PD+st('MOVE X TO N','DISPLAY N','STOP RUN.'),ALL,['--preprocess'],ITEM1_cpy='       01 X PIC 9 VALUE 2.\n       01 Y PIC 9 VALUE 3.\n')
add('007',pid('M')+WS+N+'      DCOPY ITEM1.\n'+PD+st('DISPLAY N','STOP RUN.'),ALL,['--preprocess'],ITEM1_cpy='       01 X PIC 9 VALUE 2.\n       01 N PIC 9 VALUE 3.\n')
add('008',pid('M')+ENV+SC+WS+N+'       COPY ITEM2.\n'+PD+st('MOVE X TO N','DISPLAY N','STOP RUN.'),ALL,['--preprocess'],ITEM2_cpy='      D01 X PIC 9 VALUE 2.\n')
add('009',pid('M')+ENV+'       COPY CLA.\n'+WS+N+'      D01 X PIC 9 VALUE 2.\n'+PD+st('MOVE X TO N','DISPLAY N','STOP RUN.'),ALL,['--preprocess'],CLA_cpy=SC)
fr=lambda s: ''.join((('D ' +l[7:].lstrip()) if l[6:7]=='D' else l[7:]) + '\n' for l in s.split('\n') if l)
add('010',fr(P['001'][2]['a.cbl']),('MF','IBM','GC'),['--format','FREE'])
add('011','      $SET SOURCEFORMAT"VARIABLE"\n'+P['001'][2]['a.cbl'],('MF',))
add('012',pid('M')+ENV+SC+WS+N+PD+'      D\tADD 1 TO N\n\tDISPLAY N\n'+st('STOP RUN.'),('MF','IBM','GC'))
add('013',pid('M')+ENV+SC+PD+'       >>D DISPLAY "D"\n'+st('DISPLAY "1"','STOP RUN.'),('GC',))
add('014',pid('M')+ENV+SC+PD+'      d    DISPLAY "D"\n      D\n'+st('DISPLAY "1"','STOP RUN.'),ALL)
two=lambda s1,s2: pid('M')+ENV+s1+PD+d('DISPLAY "D1"')+st('CALL "S"','GOBACK.')+end('M')+pid('S')+ENV+s2+PD+d('DISPLAY "D2"')+st('DISPLAY "2"','GOBACK.')+end('S')
NO='       SOURCE-COMPUTER. PC.\n'
add('016',two(SC,NO),ALL); add('017',two(NO,SC),ALL)
nest=lambda o,i,j: pid('M')+ENV+o+PD+d('DISPLAY "DM"')+st('CALL "I"','CALL "J"','GOBACK.')+pid('I')+i+PD+d('DISPLAY "DI"')+st('DISPLAY "I"','GOBACK.')+end('I')+pid('J')+j+PD+d('DISPLAY "DJ"')+st('DISPLAY "J"','GOBACK.')+end('J')+end('M')
add('018',nest(SC,'',''),ALL); add('019',nest(NO,ENV+SC,''),ALL)
add('020',nest(NO,ENV+SC,'').replace(d('DISPLAY "DM"'),'').replace(d('DISPLAY "DJ"'),''),ALL)
add('021',nest(SC,ENV+SC,'')+pid('Z')+PD+d('DISPLAY MOVE (')+st('GOBACK.')+end('Z'),('MF','IBM'))
add('022',pid('M')+PD+d('DISPLAY "DM"')+st('CALL "I"','GOBACK.')+pid('I')+ENV+SC+PD+d('DISPLAY "DI"')+st('CALL "J"','GOBACK.')+pid('J')+PD+d('DISPLAY "DJ"')+st('GOBACK.')+end('J')+end('I')+end('M'),ALL)
add('023',pid('M')+ENV+SC+PD+st('DISPLAY "END PROGRAM M."')+'      * END PROGRAM M.\n'+d('DISPLAY "D1"')+st('CALL "S"','GOBACK.')+'       COPY ENDP.\n'+pid('S')+PD+d('DISPLAY "D2"')+st('DISPLAY "2"','GOBACK.')+end('S'),ALL,['--preprocess'],ENDP_cpy=end('M'))
add('024',pid('M')+ENV+SC+WS+'       01 CLASS-ID PIC X VALUE "C".\n       01 METHOD-ID PIC X VALUE "M".\n'+PD+d('DISPLAY CLASS-ID METHOD-ID')+st('CALL "S"','GOBACK.')+end('M')+pid('S')+PD+d('DISPLAY "D2"')+st('DISPLAY "2"','GOBACK.')+end('S'),('MF','IBM','GC','ISO:1985'))
add('025','       FUNCTION-ID. FU.\n'+ENV+SC+'       DATA DIVISION.\n       LINKAGE SECTION.\n       01 R PIC 9.\n       PROCEDURE DIVISION RETURNING R.\n'+st('MOVE 7 TO R')+d('MOVE 8 TO R')+st('GOBACK.')+'       END FUNCTION FU.\n'+pid('M')+ENV+'       REPOSITORY. FUNCTION FU.\n'+WS+N+PD+st('MOVE FUNCTION FU TO N')+d('MOVE 9 TO N')+st('DISPLAY N','STOP RUN.')+end('M'),('MF',))
add('026','       CLASS-ID. K INHERITS FROM BASE.\n'+ENV+SC+'       OBJECT SECTION.\n       CLASS-CONTROL.\n           K IS CLASS "k"\n           BASE IS CLASS "base".\n       OBJECT.\n       METHOD-ID. "say".\n'+PD+d('DISPLAY "DK"')+st('EXIT METHOD.')+'       END METHOD "say".\n       END OBJECT.\n       END CLASS K.\n'+pid('S')+PD+d('DISPLAY "DS"')+st('DISPLAY "2"','GOBACK.')+end('S'),('MF',))
add('032',pid('M')+ENV+SC+PD+d('MOVE MOVE ( TO')+st('DISPLAY "1"','STOP RUN.'),ALL)
USE='       DECLARATIVES.\n       DS SECTION. USE FOR DEBUGGING ON P1.\n       DP. DISPLAY "DBG".\n       END DECLARATIVES.\n       MAIN SECTION.\n       P0.\n           PERFORM P1\n           STOP RUN.\n       P1.\n           DISPLAY "1".\n'
add('033',pid('M')+PD+USE+d('DISPLAY "D".'),('MF','IBM','GC'))
add('050','       REPLACE ==XMODE== BY ==WITH DEBUGGING MODE==.\n'+pid('M')+ENV+'       SOURCE-COMPUTER. PC XMODE.\n'+WS+N+'      D01 X PIC 9 VALUE 2.\n'+PD+st('MOVE X TO N','DISPLAY N','STOP RUN.'),ALL,['--preprocess'])
add('053',pid('M')+ENV+'      DSOURCE-COMPUTER. PC.\n'+SC+WS+N+'      D01 X PIC 9 VALUE 2.\n'+PD+st('MOVE X TO N','DISPLAY N','STOP RUN.'),ALL)
add('054','       REPLACE ==EPROG== BY ==END PROGRAM==.\n'+two(SC,NO).replace(end('M'),'       EPROG M.\n'),ALL,['--preprocess'])
cp=pid('M')+ENV+'       COPY CLA.\n'+WS+N+'      D01 X PIC 9 VALUE 2.\n'+PD+st('MOVE X TO N','DISPLAY N','STOP RUN.')
add('055',cp,ALL,CLA_cpy=SC); add('056',cp,('MF','IBM'),['--preprocess'])
add('057',pid('M')+WS+N+PD+st('COPY CLA.')+d('DISPLAY "D"')+st('STOP RUN.'),('MF',),CLA_cpy=st('DISPLAY N.'))
add('061',pid('M')+ENV+NO+'       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n       COPY CLA.\n'+PD+d('DISPLAY "D"')+st('DISPLAY "1"','STOP RUN.'),('MF',),CLA_cpy='           SELECT F ASSIGN TO "F".\n')
add('058','       01 REC.\n           05 A PIC X.\n      D    05 B PIC X.\n',('MF','IBM','GC')); P['058']=(P['058'][0],[], {'ALONE.cpy':P['058'][2]['a.cbl']})
P['059']=(('MF',),[],{'ALONE.cpy':'       01 REC.\n           05 A PIC X.\n'})
add('060',P['001'][2]['a.cbl'],('HITACHI',))
FIVE=('MF','IBM','GC','ISO:1985','RM'); FOUR=('MF','IBM','ISO:1985','RM')
bad='MOVE MOVE ( TO'
add('027',pid('M')+ENV+SC+PD+d('DISPLAY "D1"')+st('DISPLAY "1"','STOP RUN.')+end('M')+pid('S')+PD+d(bad)+st('STOP RUN.')+end('S'),FOUR)
add('030',pid('M')+ENV+SC+'       REPLACE ==ENDP== BY ==END PROGRAM==.\n'+PD+d('DISPLAY "D".')+st('DISPLAY "M".','STOP RUN.')+'       ENDP M.\n',FIVE,['--preprocess'])
SUBC=pid('OLD')+PD+st('DISPLAY "I".','GOBACK.')+end('OLD')
add('031',pid('M')+ENV+SC+PD+d('DISPLAY "D".')+st('CALL "I".','CALL "N".','STOP RUN.')+'       COPY SUB REPLACING ==PROGRAM-ID. OLD== BY ==PROGRAM-ID. I==\n           ==PROGRAM OLD== BY ==PROGRAM I==.\n'+end('M')+pid('N')+PD+st('DISPLAY "N".')+d('DISPLAY "DN".')+st('GOBACK.')+end('N'),('MF','IBM','GC','ISO:1985'),['--preprocess'],SUB_cpy=SUBC)
UD='       DECLARATIVES.\n       DS SECTION. USE FOR DEBUGGING ON P1.\n       DP. DISPLAY "DBG".\n       END DECLARATIVES.\n       MAIN SECTION.\n       P0.\n           PERFORM P1\n           CALL "I"\n           STOP RUN.\n       P1.\n           DISPLAY "1".\n'
add('034',pid('M')+PD+UD+pid('I')+ENV+SC+PD+d('DISPLAY "DI"')+st('GOBACK.')+end('I')+end('M'),('MF',))
add('036',pid('M')+ENV+NO+'       REPLACE ==XM== BY ==WITH DEBUGGING MODE==.\n'+PD+d('DISPLAY "D".')+st('DISPLAY "1".','STOP RUN.'),FIVE,['--preprocess'])
add('062','       REPLACE ==PID== BY ==PROGRAM-ID==.\n'+pid('M').replace('PROGRAM-ID','PID')+ENV+SC+PD+d('DISPLAY "D1"')+st('DISPLAY "1"','STOP RUN.')+end('M')+pid('S')+PD+d('DISPLAY "D2"')+st('STOP RUN.')+end('S'),FOUR,['--preprocess'])
RM_='       REPLACE ==WITH DEBUGGING MODE== BY == ==.\n'
add('063',RM_+pid('M')+ENV+SC+PD+d('DISPLAY "D".')+st('DISPLAY "M".','STOP RUN.'),FIVE,['--preprocess'])
add('066',pid('M')+ENV+'       COPY CLA REPLACING ==WITH DEBUGGING MODE== BY == ==.\n'+PD+d('DISPLAY "D".')+st('DISPLAY "M".','STOP RUN.'),FIVE,['--preprocess'],CLA_cpy=SC)
add('067',pid('M')+ENV+'       COPY CLA REPLACING ==XM== BY ==WITH DEBUGGING MODE==.\n'+PD+d('DISPLAY "D".')+st('DISPLAY "M".','STOP RUN.'),FIVE,['--preprocess'],CLA_cpy='       SOURCE-COMPUTER. PC XM.\n')
add('068','       REPLACE ==XM== BY ==WITH DEBUGGING MODE==.\n'+pid('M')+ENV+'       SOURCE-COMPUTER. PC XM.\n'+PD+d('DISPLAY "D".')+st('DISPLAY "M".','STOP RUN.'),('GC',),['--preprocess'])
OU=lambda t:pid('M')+ENV+'       COPY CLA.\n'+PD+st('CALL "I".','STOP RUN.')+t
IN=pid('I')+WS+N+'      D01 X PIC 9 VALUE 2.\n'+PD+st('MOVE X TO N.')+d('DISPLAY "DI".')+st('GOBACK.')+end('I')
add('069',OU(IN+end('M')),FIVE,CLA_cpy=SC)
add('086',OU(end('M')+IN),FIVE,CLA_cpy=SC)
add('085',"       CLASS-ID. K INHERITS FROM BASE.\n"+ENV+SC+'       OBJECT SECTION.\n       CLASS-CONTROL.\n           K IS CLASS "k"\n           BASE IS CLASS "base".\n       OBJECT.\n      *> the first\n       METHOD-ID. "say".\n'+PD+d('DISPLAY "DK"')+st('EXIT METHOD.')+'       END METHOD "say".\n      * the second\n       METHOD-ID. "say2".\n'+PD+d('DISPLAY "DK2"')+st('EXIT METHOD.')+'       END METHOD "say2".\n       END OBJECT.\n       END CLASS K.\n'+pid('S')+PD+d('DISPLAY "DS"')+st('DISPLAY "2"','GOBACK.')+end('S'),('MF',))
# more dialects for programs there are
for i,more in {'012':('ISO:1985','RM'),'033':('ISO:1985','RM'),'056':('GC','ISO:1985','RM'),'057':('IBM','GC','ISO:1985','RM'),'061':('IBM','GC','ISO:1985','RM'),'058':('ISO:1985','RM'),'059':('IBM','GC','ISO:1985','RM'),'024':('RM',),'023':('RM',),'025':('IBM','GC'),'010':('IBM',)}.items():
    P[i]=(tuple(dict.fromkeys(P[i][0]+more)),)+P[i][1:]
add('039',two(SC,NO).replace('PROGRAM-ID. M.','PROGRAM-ID. "M".').replace('END PROGRAM M.','END PROGRAM "M".'),('MF','IBM'))
add('040',two(SC,NO).replace('       PROGRAM-ID. M.','       Program-Id.\n           m.').replace('END PROGRAM M.','End Program\n           M.'),('MF','IBM','ISO:1985'))
S_=pid('M')+ENV+SC+PD+st('CALL "J".','STOP RUN.')+pid('M')+PD+st('GOBACK.')+end('M')+pid('J')+PD+d('DISPLAY "DJ".')+st('DISPLAY "J".','GOBACK.')+end('J')+end('M')
add('041',S_+pid('S')+PD+d('MOVE MOVE ( TO')+st('GOBACK.')+end('S'),('MF',))
add('042',two(SC,NO).replace('PROGRAM-ID. M.','PROGRAM-ID M.').replace('PROGRAM-ID. S.','PROGRAM-ID S.'),('MF','IBM','ISO:1985'))
add('043',P['026'][2]['a.cbl'].replace('END CLASS K.','END CLASS.'),('MF',))
add('044','       REPLACE ==EFUN== BY ==END FUNCTION==.\n'+P['025'][2]['a.cbl'].replace('END FUNCTION FU.','EFUN FU.'),('MF',),['--preprocess'])
add('045','       REPLACE ==ECLS== BY ==END CLASS==.\n'+P['026'][2]['a.cbl'].replace('END CLASS K.','ECLS K.'),('MF',),['--preprocess'])
P['046']=P['041']; add('041',S_,('MF',))
add('047',pid('M')+ENV+SC+PD+st('CALL "J".','STOP RUN.')+pid('I')+PD+st('GOBACK.')+'       END PROGRAM.\n'+pid('J')+PD+d('DISPLAY "DJ".')+st('DISPLAY "J".','GOBACK.')+end('J')+end('M'),('MF','IBM','GC','ISO:1985'))
