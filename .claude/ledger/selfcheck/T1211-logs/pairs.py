import json,subprocess,os,sys
B='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
W="""IDENTIFICATION DIVISION.
PROGRAM-ID. t.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN TO 'none.txt' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY FR FILE STATUS IS FS.
    SELECT W ASSIGN TO 'w.tmp'.
DATA DIVISION.
FILE SECTION.
FD F.
01 FR PIC X(3).
SD W.
01 WR PIC X.
WORKING-STORAGE SECTION.
01 FS PIC XX.
01 N PIC 9 VALUE 2.
01 S PIC X(9).
01 P PIC 9(4) COMP-5 VALUE 1.
PROCEDURE DIVISION.
MAIN.
    %s
    STOP RUN.
LAST-P.
    RETURN W %s END-RETURN.
"""
A="DISPLAY 'a' END-DISPLAY";Z="DISPLAY 'b' END-DISPLAY"
def ph(p,rev):
    x=[f"{p} {A}",f"NOT {p} {Z}"]
    return ' '.join(x[::-1] if rev else x)
K={'READ':("READ F NEXT","AT END","END-READ"),'READK':("READ F KEY IS FR","INVALID KEY","END-READ"),'WRITE':("WRITE FR","INVALID KEY","END-WRITE"),'REWRITE':("REWRITE FR","INVALID KEY","END-REWRITE"),'DELETE':("DELETE F","INVALID KEY","END-DELETE"),'START':("START F","INVALID KEY","END-START"),
'STRING':("STRING 'a' DELIMITED BY SIZE INTO S WITH POINTER P","ON OVERFLOW","END-STRING"),'UNSTRING':("UNSTRING S DELIMITED BY ',' INTO N","ON OVERFLOW","END-UNSTRING"),
'ADD':("ADD 1 TO N","ON SIZE ERROR","END-ADD"),'COMPUTE':("COMPUTE N = 1","ON SIZE ERROR","END-COMPUTE"),'DIVIDE':("DIVIDE 1 INTO N","ON SIZE ERROR","END-DIVIDE"),
'CALL':("CALL 'X'","ON EXCEPTION","END-CALL"),'ACCEPT':("ACCEPT N AT 0101","ON EXCEPTION","END-ACCEPT"),'DISPLAY':("DISPLAY N AT 0101","ON EXCEPTION","END-DISPLAY"),
'XMLG':("XML GENERATE S FROM FR","ON EXCEPTION","END-XML"),'XMLP':("XML PARSE S PROCESSING PROCEDURE LAST-P","ON EXCEPTION","END-XML"),'JSONG':("JSON GENERATE S FROM FR","ON EXCEPTION","END-JSON"),'JSONP':("JSON PARSE S INTO FR","ON EXCEPTION","END-JSON"),'RETURN':("","AT END","")}
for k,(s,p,e) in K.items():
  for rev in (0,1):
    d='MF' if not k.startswith('JSON') else 'IBM'
    body='CONTINUE.' if k=='RETURN' else f"{s} {ph(p,rev)} {e}."
    src=W%(body, ph('AT END',rev if k=='RETURN' else 0))
    open('t.cbl','w').write(src)
    if os.path.exists('c.json'): os.remove('c.json')
    r=subprocess.run([B,'run','--free-format','--dialect',d,'--coverage=c.json','t.cbl'],capture_output=True,text=True,timeout=30,stdin=subprocess.DEVNULL)
    if not os.path.exists('c.json'):
        print(k,rev,'refused:',(r.stderr.strip().splitlines() or ['?'])[0][:150]); continue
    st=json.load(open('c.json'))['programs'][0]['statements']
    o={}
    for x in st: o.setdefault(x['id'].split('#')[0],[]).append((x['position']['line'],x['position']['column']))
    print(k,rev,'text order' if all(v==sorted(v) for v in o.values()) else 'OTHER ORDER')
