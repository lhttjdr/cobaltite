# The programs of T1340: each uses items of LOCAL-STORAGE; what is told is a list of (item, count of places).
import json
out=[]
STD='''01 U pic x(3).
01 V pic 9(3).
01 C pic s9(4) comp-5.
01 H pic s9(4) comp.
01 K pic s9(3) comp-3.
01 G.
  05 G1 pic x(2) value "AB".
  05 G2 pic x(2).
  05 filler pic x(2).
01 T.
  05 E pic x(2) occurs 3.
01 P pointer.
01 S88 pic x.
  88 ON-S value "Y".
'''
def c(id,body,told,items=STD,ws='',env='',files='',link='',more='',tail='',input='',opt='',sect='',stdin='',proc='procedure division',stops=None,head='',exit=False):
    src=f'{head}identification division.\nprogram-id. M.\n'+(f'environment division.\n{env}' if env else '')+'data division.\n'+(f'file section.\n{files}' if files else '')+f'working-storage section.\n01 W pic x(8) value "w".\n01 N pic s9(4) comp-5 value 2.\n01 Z pic -(6)9.\n{ws}local-storage section.\n{items}'+(f'linkage section.\n{link}' if link else '')+f'{sect}{proc}.\ndisplay "BEGIN".\n{body}\n'+('stop run.\n' if not more else more)+tail
    out.append(dict(id=id,src=src,told=told,input=input,opt=opt,stdin=stdin,stops=stops,exit=exit))
U=['U']
# uses of characters
c('u-display','display "[" U "]".',U)
c('u-move','move U to W display W.',U)
c('u-move-two','move U to W G2 display W G2.',U)
c('u-if','if U = spaces display "SAME" else display "OTHER" end-if.',U)
c('u-class','if U alphabetic display "ALPHA" else display "NOT" end-if.',U)
c('u-evaluate','evaluate U when "abc" display "ABC" when other display "OTHER" end-evaluate.',U)
c('u-88','if ON-S display "ON" else display "OFF" end-if.',['ON-S'])
c('u-88-set','set ON-S to true if ON-S display "ON" end-if.',[])
c('u-part','display "[" U(2:1) "]".',U)
c('u-string-from','string U "x" delimited by size into W display W.',U)
c('u-string-into','string "a" delimited by size into U display "DONE".',[])
c('u-string-into-used','string "a" delimited by size into U display "[" U "]".',U)
c('u-string-delimiter','string "abc" delimited by U into W display W.',U)
c('u-unstring-from','unstring U delimited by "," into W display W.',U)
c('u-unstring-into','move "ab,cd" to W unstring W delimited by "," into U G2 display U G2.',[])
c('u-inspect-tally','move 0 to N inspect U tallying N for all "x" display N.',U)
c('u-inspect-replace','inspect U replacing all "x" by "y" display "DONE".',U)
c('u-inspect-convert','inspect U converting "abc" to "ABC" display "DONE".',U)
c('u-function','display "[" function upper-case(U) "]".',U)
c('u-length','display length of U.',[])
c('u-length-fn','move function length(U) to N display "DONE".',[])
c('u-display-env','display U upon environment-name display "DONE".',U)
c('u-exhibit','exhibit named U.',U)
c('u-twice','display "[" U "]" display "[" U "]".',U)
c('u-loop','perform 3 times display "[" U "]" end-perform.',U)
c('u-not-reached','if W = "z" display U end-if display "DONE".',[])
c('u-justified','move "a" to J display "[" J "]".',[],items='01 J pic x(5) justified right.\n')
# numbers
c('n-zoned','add 1 to V display V.',['V'],stops='163')
c('n-zoned-display','display "[" V "]".',['V'])
c('n-packed','add 1 to K display "NO".',['K'],stops='163')
c('n-comp5','add 1 to C move C to Z display Z.',['C'])
c('n-comp','add 1 to H move H to Z display Z.',['H'])
c('n-compute','compute N = C * 2 move N to Z display Z.',['C'])
c('n-compute-into','compute C = N * 2 move C to Z display Z.',[])
c('n-size-error','compute C = 99999999 on size error display "SIZE" end-compute move C to Z display Z.',['C'])
c('n-if','if C > 0 display "MORE" else display "LESS" end-if.',['C'])
c('n-times','move 0 to N perform C times add 1 to N if N > 2 exit perform end-if end-perform display N.',['C'])
c('n-goto','go to P1 P2 depending on C. display "NEXT". stop run. P1. display "P1". P2. display "P2".',['C'])
c('n-subscript','if N = 3 display E(C) end-if move 1 to C move "zz" to E(C) display E(C).',[])
c('n-varying','perform varying C from 1 by 1 until C > 2 display "R" end-perform.',[])
c('n-pointer','string "a" delimited by size into W with pointer C on overflow display "OVER" end-string.',['C'])
c('n-divide','divide 7 by 2 giving C move C to Z display Z.',[])
c('n-edited','move C to Z display Z.',['C'])
c('n-float','move F to F2 display "DONE".',['F'],items='01 F comp-2.\n01 F2 comp-2.\n')
c('n-move-num','move C to N display "DONE".',['C'])
c('n-ref','display W(1:C).',['C'],stops='is not within its 8')
# groups and parts
c('g-display','display "[" G "]".',['G'])
c('g-value-item','display G1.',[])
c('g-one-set','move "cd" to G2 display "[" G "]".',['G'])
c('g-all-spaces','move spaces to G display "[" G "]".',[])
c('g-initialize','initialize G display "[" G "]".',['G'])
c('g-initialize-filler','initialize G with filler display "[" G "]".',[])
c('g-initialize-value','initialize G all to value display "[" G "]".',['G'])
c('g-move','move G to W display W.',['G'])
c('g-compare','if G = spaces display "S" else display "N" end-if.',['G'])
c('g-corr','move corresponding G to G9 display G2 of G9.',['G2'],ws='01 G9.\n  05 G2 pic x(2).\n')
c('g-value-group','display "[" GV "]".',[],items='01 GV value "abcd".\n  05 A1 pic x(2).\n  05 A2 pic x(2).\n')
c('g-redefines','display "[" R1 "]".',['R1'],items='01 Q1 pic x(4).\n01 R1 redefines Q1 pic x(2).\n')
c('g-redefines-set','move "abcd" to Q1 display "[" R1 "]".',[],items='01 Q1 pic x(4).\n01 R1 redefines Q1 pic x(2).\n')
c('g-redefines-value','display "[" R1 "]".',[],items='01 Q1 pic x(4) value "abcd".\n01 R1 redefines Q1 pic x(2).\n')
c('g-renames','display "[" R6 "]".',['R6'],items='01 Q1.\n  05 Q2 pic x(2).\n  05 Q3 pic x(2) value "zz".\n66 R6 renames Q2 thru Q3.\n')
c('g-table','display "[" E(1) "]" move "a" to E(2) display "[" E(2) "]" display "[" E(3) "]".',['E'])
c('g-table-n','move "a" to E(N) display "[" E(N) "]" add 1 to N display "[" E(N) "]".',['E'])
c('g-table-value','display TV(1) TV(3).',[],items='01 TT.\n  05 TV pic x(2) occurs 3 value "ok".\n')
c('g-odo','move 2 to N move "x" to EO(1) EO(2) display "[" TO "]".',[],items='01 TO.\n  05 EO pic x(2) occurs 1 to 4 depending on N.\n')
c('g-odo-count','move 1 to OC display "[" TO "]".',['TO'],items='01 OC pic 9(4) comp-5.\n01 TO.\n  05 EO pic x(2) occurs 1 to 4 depending on OC.\n')
c('g-search','set I1 to 1 search E5 at end display "NONE" when E5(I1) = "x" display "FOUND" end-search.',['E5'],items='01 T5.\n  05 E5 pic x(2) occurs 3 indexed by I1.\n')
c('g-sort-table','move "c" to E(1) move "a" to E(2) sort E ascending key E display E(3).',['E'],items='01 T.\n  05 E pic x(2) occurs 3.\n')
c('g-sync','move 1 to Y1 move 2 to Y2 display length of GY.',[],items='01 GY.\n  05 Y1 pic x.\n  05 Y2 pic s9(9) comp-5 sync.\n')
# pointers, index items
c('p-compare','if P = null display "NULL" else display "NOT" end-if.',['P'])
c('p-set','set P to null if P = null display "NULL" end-if.',[])
c('p-address','set P to address of W if P = null display "NULL" else display "NOT" end-if.',[])
c('p-address-of-item','set address of L1 to address of U move "abc" to L1 display U.',[],link='01 L1 pic x(3).\n')
c('p-address-not-set','set P to address of U display "[" U "]".',[])
c('p-allocate','allocate 10 characters returning P display "DONE" free P.',[])
c('p-allocate-n','allocate C characters returning P display "DONE".',['C'])
c('p-index-item','set X1 to 2 display "DONE".',[],items='01 X1 usage index.\n')
# what puts a value
c('r-accept-date','accept U from day-of-week display U.',[])
c('r-accept','accept U display U.',[],stdin='abc\n')
c('r-accept-env','accept U from environment EV display "GO" display U.',[],ws='01 EV pic x(10) value "T1340_NONE".\n',stops='left it undefined')
c('r-initialize','initialize U C K V display "[" U "]" move C to Z display Z add 1 to V display V.',[])
c('r-move-corr','move corresponding G9 to G display G2 of G.',[],ws='01 G9.\n  05 G2 pic x(2) value "qq".\n')
# calls
SUB='end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nlinkage section.\n01 L pic x(3).\nprocedure division using L.\n%s\ngoback.\nend program SUB.\n'
SUBN='end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nlinkage section.\n01 L pic s9(4) comp-5.\nprocedure division using %s L.\nmove 5 to L\ngoback.\nend program SUB.\n'
c('k-ref-fills','call "SUB" using U display U.',[],tail=SUB%'move "abc" to L')
c('k-ref-reads','call "SUB" using U display "BACK".',[],tail=SUB%'display "[" L "]"')
c('k-ref-nothing','call "SUB" using U display "[" U "]".',[],tail=SUB%'display "IN"')
c('k-content','call "SUB" using by content U display "BACK".',U,tail=SUB%'display "[" L "]"')
c('k-value','call "SUB" using by value C display "BACK".',['C'],tail=SUBN%'by value')
c('k-returning','call "SUB" using N returning C move C to Z display Z.',[],tail='end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nlinkage section.\n01 L pic s9(4) comp-5.\n01 RR pic s9(4) comp-5.\nprocedure division using L returning RR.\nmove 9 to RR goback.\nend program SUB.\n')
c('k-exception','call "NONE" using U on exception display "NO" end-call display "[" U "]".',[])
c('k-by-item','call U on exception display "NO" end-call.',U)
c('k-cancel-item','cancel U display "DONE".',U)
c('k-routine-in','call "CBL_TOUPPER" using U by value 3 size 4 display "[" U "]".',U)
c('k-routine-out','call "CBL_GET_CURRENT_DIR" using by value 0 size 4 by value 200 size 4 by reference D1 display "DONE".',[],items='01 D1 pic x(200).\n')
c('k-routine-alloc','call "CBL_ALLOC_MEM" using P by value 10 size 4 by value 0 size 4 display "DONE".',[])
c('k-argument-group','call "SUB" using G display "DONE".',[],tail=SUB%'display "IN"')
# again after a use was told, and only a part
c('v-part-then-all','display U(1:1) display "[" U "]".',U)
c('v-told-then-set','display "[" U "]" move "abc" to U display U.',U)
c('v-string-rest','string "a" delimited by size into U display U(1:1) display "[" U "]".',U)
c('v-move-then-target','move U to W move W to G2 display G2.',U)
c('v-initialize-filler','initialize G display G1 G2.',[])
c('v-search-all','search all E7 at end display "NONE" when E7(I7) = "x" display "FOUND" end-search.',['E7'],items='01 T7.\n  05 E7 pic x(2) occurs 3 ascending key E7 indexed by I7.\n')
# paragraphs, sections, declaratives
c('w-perform','perform PA display "[" U "]" stop run.\nPA. move "abc" to U.',[])
c('w-perform-use','perform PA stop run.\nPA. display "[" U "]".',U)
c('w-perform-loop','perform PA 3 times stop run.\nPA. display "[" U "]" move "abc" to U.',U)
# what the first statements store, before anything decides or calls
c('q-first-then-use','move "abc" to U perform PQ display G2 stop run.\nPQ. move "zz" to G2 display U.',[])
c('q-use-before','display "[" U "]" move "abc" to U display U.',U)
c('q-goto-back','add 1 to N. PR. if N > 9 display "[" U "]" stop run end-if move 10 to N move "ab" to G2 go to PR.',U)
c('q-perform-out','perform PS thru PT display "[" U "]" stop run.\nPS. if N = 2 go to PT end-if. move "abc" to U.\nPT. exit.\nPZ.',U)
c('o-objref','if OB = null display "NULL" end-if.',[],items='01 OB object reference.\n')
c('c-send','exec cics send text from(U) length(3) end-exec display "SENT".',U,input='format = 1\n[cics]\n')
# exit status
c('x-goback','goback returning C4.',['C4'],items='01 C4 pic s9(9) comp-5.\n',more=' ',exit=True)
c('x-stop','stop run giving C4.',['C4'],items='01 C4 pic s9(9) comp-5.\n',more=' ',exit=True)
c('x-return-code','move C to return-code.',['C'],exit=True)
# activations
c('a-first-called-again','add 1 to DEPTH display "[" UX "]" move "abc" to UX if DEPTH = 1 call "M" display UX end-if.',['UX'],items='01 UX pic x(3).\n',ws='01 DEPTH pic 9 value 0.\n',more='goback.\n')
c('a-inner-sets-outer-not','add 1 to DEPTH if DEPTH = 2 move "abc" to UX display UX else call "M" display "[" UX "]" end-if.',['UX'],items='01 UX pic x(3).\n',ws='01 DEPTH pic 9 value 0.\n',more='goback.\n')
c('a-initial','call "SUB" call "SUB".',['UL'],tail='end program M.\nidentification division.\nprogram-id. SUB is initial.\ndata division.\nlocal-storage section.\n01 UL pic x(3).\nprocedure division.\ndisplay "[" UL "]" move "abc" to UL.\ngoback.\nend program SUB.\n')
REC='''%s
add 1 to DEPTH
display "in " DEPTH " [" U "]"
move DEPTH to UN
if DEPTH < 3 call "M" end-if
display "out [" U "]".
goback.
'''
c('a-recursion','if DEPTH > 9 stop run end-if\nadd 1 to DEPTH display "in " DEPTH " [" UX "]"\nmove DEPTH to UX if DEPTH < 3 call "M" end-if\ndisplay "out [" UX "]".',['UX'],items='01 UX pic x(3).\n',ws='01 DEPTH pic 9 value 0.\n',more='goback.\n')
TWICE='end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nworking-storage section.\n01 CNT pic 9 value 0.\nlocal-storage section.\n01 UL pic x(3).\nprocedure division.\nadd 1 to CNT display "call " CNT\n%s\nmove "abc" to UL display UL.\ngoback.\nend program SUB.\n'
c('a-second-call','call "SUB" call "SUB".',['UL'],tail=TWICE%'display "[" UL "]"')
c('a-second-only','call "SUB" call "SUB".',['UL'],tail=TWICE%'if CNT = 2 display "[" UL "]" end-if')
c('a-cancel','call "SUB" cancel "SUB" call "SUB".',['UL'],tail=TWICE%'display "[" UL "]"')
c('a-set-each','call "SUB" call "SUB".',[],tail=TWICE%'continue')
c('a-contained','call "IN1".',['UI'],tail='identification division.\nprogram-id. IN1.\ndata division.\nlocal-storage section.\n01 UI pic x(2).\nprocedure division.\ndisplay "[" UI "]".\ngoback.\nend program IN1.\nend program M.\n')
c('a-global','call "IN1" display "[" GU "]".',[],items='01 GU pic x(3) global.\n',tail='identification division.\nprogram-id. IN1.\nprocedure division.\nmove "abc" to GU goback.\nend program IN1.\nend program M.\n')
c('a-entry','call "SUB" call "ENT".',['UL'],tail='end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nlocal-storage section.\n01 UL pic x(3).\nprocedure division.\nmove "a" to UL display UL goback.\nentry "ENT".\ndisplay "[" UL "]" goback.\nend program SUB.\n')
# files
IO='input-output section.\nfile-control.\n'
FD='fd F.\n01 R pic x(5).\n'
INF='format = 1\n[files]\n"f.dat" = "f.dat"\n'
c('f-write-from','open output F write R from U close F.',U,env=IO+'select F assign to "f.dat" organization sequential.\n',files=FD,input=INF)
c('f-read-into','open output F move "abcde" to R write R close F open input F read F into U end-read close F display U.',[],env=IO+'select F assign to "f.dat" organization sequential.\n',files=FD,input=INF)
c('f-status','open output F close F display FS.',[],env=IO+'select F assign to "f.dat" organization line sequential file status FS.\n',files=FD,items='01 FS pic xx.\n',input=INF)
c('f-relative','open output F move "a" to R write R close F open input F read F invalid key display "NO" end-read close F.',['RK'],env=IO+'select F assign to "f.dat" organization relative access random relative key RK.\n',files=FD,items='01 RK pic 9(4) comp-5.\n',input=INF)
c('f-varying','open output F move "abc" to R write R close F.',['VL'],env=IO+'select F assign to "f.dat" organization sequential.\n',files='fd F record varying from 1 to 5 depending on VL.\n01 R pic x(5).\n',items='01 VL pic 9(4) comp-5.\n',input=INF,stops='status 44')
c('f-assign','open output F close F.',['AN'],env=IO+'select F assign to dynamic AN organization line sequential.\n',files=FD,items='01 AN pic x(5).\n',input='format = 1\n[files]\n"     " = "f.dat"\n"" = "f.dat"\n')
c('f-advancing','open output F move "a" to R write R after advancing C lines close F.',['C'],env=IO+'select F assign to "f.dat" organization sequential.\n',files=FD,input=INF)
c('f-sort-release','sort S on ascending key SR input procedure INP output procedure OUTP stop run.\nINP. release SR from U.\nOUTP. return S into U at end display "E" end-return display "[" U "]".',U,env=IO+'select S assign to "s.tmp".\n',files='sd S.\n01 SR pic x(3).\n')
c('f-return-into','sort S on ascending key SR input procedure INP output procedure OUTP stop run.\nINP. release SR from W.\nOUTP. return S into U at end display "E" end-return display "[" U "]".',[],env=IO+'select S assign to "s.tmp".\n',files='sd S.\n01 SR pic x(3).\n')
c('f-report','open output F initiate RPT generate L1 terminate RPT close F.',U,env=IO+'select F assign to "f.dat" organization line sequential.\n',files='fd F report is RPT.\nreport section.\nrd RPT page limit is 20 lines first detail 2 last detail 15.\n01 L1 type detail line plus 1.\n  05 column 1 pic x(3) source U.\n',input=INF)
# SQL
SQ='01 SQLCODE pic s9(9) comp-5.\n'
SI='format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = "SELECT D ..."\nrows = [["abc"]]\n'
c('s-insert','exec sql insert into T values (:U) end-exec display "DONE".',U,ws=SQ,input=SI,opt='--sql openesql')
c('s-select','exec sql select D into :U from T end-exec display U.',[],ws=SQ,input=SI,opt='--sql openesql')
c('s-prepare','exec sql prepare S1 from :U end-exec display "DONE".',U,ws=SQ,input=SI,opt='--sql openesql')
# JSON, XML
c('m-json','json generate W from GJ display "DONE".',['A1'],items='01 GJ.\n  05 A1 pic x(2).\n',ws='')
c('m-json-parse','json parse JT into GJ display A1.',[],items='01 GJ.\n  05 A1 pic x(2).\n',ws='01 JT pic x(20) value \'{"GJ":{"A1":"ab"}}\'.\n')
c('m-xml','xml generate X8 from GJ display "DONE".',['A1'],items='01 GJ.\n  05 A1 pic x(2).\n',ws='01 X8 pic x(80).\n')
# screen
KEY='format = 1\nkeys = ["{Enter}", "{Enter}"]\n'
c('t-display','display U line 3 column 1.',U,input=KEY)
c('t-line','display "x" line C column 1.',['C'],input=KEY)
c('t-accept','accept U line 3 column 1 display "DONE".',[],input=KEY)
c('t-section','display S1.',U,sect='screen section.\n01 S1.\n  02 line 2 column 1 pic x(3) from U.\n',input=KEY)
# directives
c('d-defaultbyte','display "[" U "]".',U,head='$SET DEFAULTBYTE"48"\n')
c('d-init-by-type','display "[" U "]" move C to Z display Z.',['U','C'],head='$SET INIT-BY-TYPE\n')
for d,t in (('IBM',[]),('GC',[]),('HITACHI',[])):
    c('o-'+d.lower(),'display "[" U "]".',t,items='01 U pic x(3).\n',opt='DIALECT '+d); out[-1]['src']=out[-1]['src'].replace('01 N pic s9(4) comp-5 value 2.\n','')
# --- other marks (HOSTFD file): has_tracked is true
HF=dict(env='input-output section.\nfile-control.\nselect F assign to "f.dat" organization sequential.\n', files='fd F.\n01 RF pic x(4).\n', opt='--directives HOSTFD')
c('h-display','display "[" U "]".',U,**HF)
c('h-move','move U to G2 display "[" G2 "]".',U,**HF)
c('h-string-first','string "a" delimited by size into U display U(1:1).',[],**HF)
c('u-string-first','string "a" delimited by size into U display U(1:1).',[])
c('h-string-all','string "a" delimited by size into U display "[" U "]".',U,**HF)
c('h-unstring','move "ab,cd" to W unstring W delimited by "," into U G2 display U G2.',[],**HF)
c('h-string-delim','string "abc" delimited by U into W display W.',U,**HF)
c('h-comp5','add 1 to C move C to Z display Z.',['C'],**HF)
c('h-zoned','add 1 to V display V.',['V'],stops='163',**HF)
SUB='01 T2.\n  05 E2 pic x(2) occurs 10000.\n01 C2 pic s9(4) comp-5.\n'
c('n-subscript-display','display "[" E3(C2) "]".',['C2'],items=STD+SUB+'01 T3.\n  05 E3 pic x(2) value "zz" occurs 10000.\n')
c('n-subscript-move','move "x" to E2(C2) display "[" E2(C2) "]".',['C2'],items=STD+SUB)
c('f-linage','open output F move "a" to RF write RF after advancing 9000 lines close F.',['LG'],env=IO+'select F assign to "f.dat" organization sequential.\n',files='fd F linage is LG lines.\n01 RF pic x(4).\n',items=STD+'01 LG pic 9(3) comp-5.\n',input=INF)
c('f-sort-return','sort S on ascending key SR input procedure INP output procedure OUTP stop run.\nINP. release SR from W.\nOUTP. move 16 to SORT-RETURN return S into U at end display "E" end-return display "[" U "]".',[],env=IO+'select S assign to "s.tmp".\n',files='sd S.\n01 SR pic x(3).\n')
c('c-retrieve-into','exec cics retrieve into(U) resp(R) end-exec display "[" U "]" display R.',[],ws='01 R pic s9(8) comp-5.\n',input='format = 1\n[cics]\nretrieve = [ { data = "hello" } ]\n')
c('r-string-accept','accept U from environment EV on exception display "NO" end-accept string "a" delimited by size into U.',[],ws='01 EV pic x(10) value "T1340_NONE".\n',stops='left it undefined')
c('k-returning-fail','call "NONE" using N returning C4 on exception display "NO" end-call display "[" C4 "]".',['C4'],items=STD+'01 C4 pic s9(4) comp-5.\n')
json.dump(out,open('cases.json','w'),indent=0); print(len(out))
