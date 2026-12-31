import subprocess,os,sys,shutil,itertools
B=sys.argv[1]; H=os.path.dirname(os.path.abspath(__file__))
HEAD="""IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 I PIC S9(3) VALUE 0.
01 J PIC S9(3) VALUE 0.
01 K PIC S9(3) VALUE 0.
01 M1 PIC S9(3) VALUE 1.
01 O1 PIC S9(3) VALUE 1.
01 C PIC 9(3) VALUE 0.
01 S PIC 9 VALUE 2.
01 T.
   05 E PIC S9(3) OCCURS 5 VALUE 2.
01 U.
   05 F PIC S9(3) OCCURS 5 INDEXED BY X Y.
PROCEDURE DIVISION.
"""
BODY="""ADD 1 TO C
IF C > 40 DISPLAY "ENDLESS" STOP RUN END-IF
DISPLAY I "," J "," K " " WITH NO ADVANCING"""
def prog(stmt,after='DISPLAY "=" I "," J "," K',inline=True,body=BODY):
    if inline: return HEAD+f"PERFORM {stmt}\n{body}\nEND-PERFORM\n{after}\nSTOP RUN.\nEND PROGRAM M.\n"
    return HEAD+f"PERFORM P {stmt}\n{after}\nSTOP RUN.\nP.\n{body}.\nEND PROGRAM M.\n"
P={}
FR={'lit':'1','item':'M1','expr':'M1 + 1','expr-item':'I + 1','sub':'E(S)','sub-expr':'E(S) - 1','func':'FUNCTION MAX(M1 0)','func-expr':'FUNCTION MAX(M1 0) + 1','neg':'- M1','loc':'I'}
BY={'none':None,'lit':'2','item':'O1','expr':'O1 + 1','sub':'E(S)','sub-expr':'E(S) + 1','func':'FUNCTION MAX(O1 2)','minus':'O1 - 2 + 3'}
for f,b in itertools.product(FR,BY):
  by=f' BY {BY[b]}' if BY[b] else ''
  P[f'after/{f}/{b}']=prog(f'VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM {FR[f]}{by} UNTIL J > 5')
  P[f'test-after/{f}/{b}']=prog(f'WITH TEST AFTER VARYING I FROM 1 BY 1 UNTIL I >= 2 AFTER J FROM {FR[f]}{by} UNTIL J >= 5',inline=False)
for f in FR:
  P[f'third/{f}']=prog(f'VARYING I FROM M1 + 1 BY O1 + 1 UNTIL I > 5 AFTER J FROM {FR[f]} BY O1 + 1 UNTIL J > 3 AFTER K FROM J + 1 BY O1 + 2 UNTIL K > 6',inline=False)
  P[f'third-ta/{f}']=prog(f'WITH TEST AFTER VARYING I FROM M1 + 1 BY O1 + 1 UNTIL I >= 4 AFTER J FROM {FR[f]} BY O1 + 1 UNTIL J >= 3 AFTER K FROM J + 1 BY O1 + 2 UNTIL K >= 6',inline=False)
P['down']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM M1 + 3 BY O1 - 2 UNTIL J < 1')
P['index-after']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER X FROM M1 + 1 BY O1 + 1 UNTIL X > 5',body=BODY.replace('DISPLAY I','SET K TO X\nDISPLAY I'))
P['index-from-index']=prog('VARYING X FROM 1 BY 1 UNTIL X > 2 AFTER Y FROM X BY O1 UNTIL Y > 3',body=BODY.replace('DISPLAY I','SET I TO X SET K TO Y\nDISPLAY I'))
P['local']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM M1 + 1 BY O1 + 1 UNTIL J > 5',after='DISPLAY "."')
P['changed']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM M1 + 1 BY O1 + 1 UNTIL J > 9',body=BODY+'\nADD 1 TO M1 O1')
P['same-expr']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM J + 1 BY 1 UNTIL J > 5')
P['same-expr-by2']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM J + 1 BY 2 UNTIL J > 5')
P['twice-local']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM I + 1 BY I + 1 UNTIL J > 7',after='DISPLAY "."')
H2=lambda pic,ex='': HEAD.replace('01 J PIC S9(3) VALUE 0.','01 J '+pic+' VALUE 0.')
P['packed']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM M1 + 1 BY O1 + 1 UNTIL J > 5',inline=False).replace('01 J PIC S9(3) VALUE 0.','01 J PIC S9(3) COMP-3 VALUE 0.')
P['binary']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM M1 + 1 BY O1 + 1 UNTIL J > 5',inline=False).replace('01 J PIC S9(3) VALUE 0.','01 J PIC S9(3) COMP VALUE 0.')
P['decimals']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM M1 / 2 BY O1 / 2 UNTIL J > 2',inline=False).replace('01 J PIC S9(3) VALUE 0.','01 J PIC S9(3)V9 VALUE 0.')
P['return-code']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER RETURN-CODE FROM M1 + 1 BY O1 + 1 UNTIL RETURN-CODE > 5',inline=False,body=BODY.replace('DISPLAY I','MOVE RETURN-CODE TO K\nDISPLAY I'),after='DISPLAY "=" I MOVE 0 TO RETURN-CODE')
P['item-subscripted']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER E(S) FROM M1 + 1 BY O1 + 1 UNTIL E(S) > 5',inline=False,body=BODY.replace('DISPLAY I','MOVE E(2) TO J\nDISPLAY I'))
P['order-fail-local']=prog('VARYING I FROM 3 BY 1 UNTIL I > 2 AFTER J FROM E(C) UNTIL J > 5',after='DISPLAY "."').replace('AFTER J FROM E(C)','AFTER J FROM E(C) BY 1')
P['order-fail']=prog('VARYING I FROM 3 BY 1 UNTIL I > 2 AFTER J FROM E(C) BY 1 UNTIL J > 5')
P['inner-perform']=prog('VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM M1 + 1 BY O1 + 1 UNTIL J > 5',body='PERFORM VARYING K FROM J + 1 BY O1 + 1 UNTIL K > 7\n'+BODY+'\nEND-PERFORM').replace('C > 40','C > 60')
if __name__=='__main__':
  from concurrent.futures import ThreadPoolExecutor
  def one(a):
      n,src,d=a
      w=f'{H}/w/{d.replace(":","")}/{n.replace("/","_")}'; shutil.rmtree(w,ignore_errors=True); os.makedirs(w)
      open(w+'/M.cbl','w').write(src)
      r=lambda *a,t=90: subprocess.run(a,cwd=w,capture_output=True,text=True,timeout=t)
      a=r(B,'run','--dialect',d,'--format','FREE','M.cbl')
      j=r(B,'java','--dialect',d,'--format','FREE','M.cbl','-o','.')
      if j.returncode: jo='REFUSED '+j.stderr[-200:]
      else:
        c=r('javac','-nowarn',*[f for f in os.listdir(w) if f.endswith('.java')])
        try: x=r('java','-XX:TieredStopAtLevel=1','M',t=10); jo=x.stdout+x.stderr if not c.returncode else c.stderr[:300]
        except subprocess.TimeoutExpired: jo='TIMEOUT'
      for f in os.listdir(w):
        if f.endswith('.class') or f.startswith('Cobol'): os.remove(w+'/'+f)
      return n,d,a.stdout+a.stderr,jo
  bad=0; A=[(n,s,d) for n,s in P.items() for d in sys.argv[2].split(',') if len(sys.argv)<4 or n in sys.argv[3].split(',')]
  for n,d,a,j in ThreadPoolExecutor(12).map(one,A):
      ok=a==j; bad+=not ok
      print('same' if ok else 'DIFF',d,n,'|',a.strip()[:200],'' if ok else '|| '+j.strip()[:300],flush=True)
  print('different',bad,'of',len(A))
