import subprocess,json,sys,os,tempfile,shutil
B=sys.argv[1]
D={'ACU':('mf','ACU'),'TANDEM':('mf','TANDEM'),'HITACHI':('hitachi',None),'MF':('mf',None),'RM':('rm',None),'GC':('gc',None),'GCT':('gc','TANDEM')}
I='01 A PIC X(4). 01 B PIC X(4). 01 N PIC 9(4). 01 M PIC 9(4). 01 S PIC XX.'
H=I+' 01 H HANDLE OF THREAD. 01 H2 HANDLE OF THREAD.'
V=' 01 TG. 05 T PIC X OCCURS 5. 01 G. 05 X PIC X. 01 O PIC 9. 01 Q PIC 9.'
R=[
('DFL-1054','ACU',H,'RECEIVE A FROM THREAD H BEFORE TIME N.'),
('DFL-1101.1','ACU',H,'RECEIVE A FROM THREAD H BEFORE TIME N STATUS IN S SIZE IN M THREAD IN H2.|DISPLAY S M.'),
('DFL-1101.2','ACU',H,'RECEIVE A FROM LAST THREAD THREAD IN H2 STATUS IN S SIZE IN M BEFORE TIME N.|DISPLAY S M.'),
('DFL-1102.1','ACU',H,'WAIT FOR LAST THREAD STATUS IN S BEFORE TIME N.|DISPLAY S M.'),
('DFL-1102.2','ACU',H,'WAIT FOR LAST THREAD BEFORE TIME N STATUS IN S.|DISPLAY S M.'),
('DFL-1102.3','ACU',H,'WAIT FOR ANY THREAD THREAD IN H2 STATUS IN S SIZE IN M.|DISPLAY S M.'),
('DFL-1102.4','ACU',H,'WAIT FOR LAST THREAD STATUS IN S.|DISPLAY S M.'),
('DFL-1103.1','TANDEM',I+V,'ENTER C "f" USING A.|DISPLAY A.'),
('DFL-1103.2','TANDEM',I+V,'ENTER C "f" USING T(N) A(1:M) X OF G.'),
('DFL-1103.3','TANDEM',I+V,'ENTER C "f" USING N + 1 (M) - O GIVING Q.'),
('DFL-1103.4','TANDEM',I+' 01 KB CONSTANT PIC X VALUE "b".','ENTER C "f" USING KB.'),
('DFL-1103.1g','GCT',I+V,'ENTER C "f" USING A.|DISPLAY A.'),
('DFL-1103.2g','GCT',I+V,'ENTER C "f" USING T(N) A(1:M) X OF G.'),
('DFL-1103.3g','GCT',I+V,'ENTER C "f" USING N + 1 (M) - O GIVING Q.'),
('DFL-1107.1','TANDEM',I,'ENTER C "f" USING FUNCTION UPPER-CASE(A) B.'),
('DFL-1107.2','GCT',I,'ENTER C "f" USING FUNCTION UPPER-CASE(A) B.'),
('DFL-1107.3','TANDEM',I,'ENTER C "f" USING FUNCTION LENGTH(A) B.'),
('DFL-1108.1','MF',I,'PERFORM Q-S (FUNCTION UPPER-CASE(A) B).|Q-S SECTION.|Q-T.|EXIT.'),
('DFL-1108.2','MF',I,'PERFORM Q-S (A N + 1).|Q-S SECTION.|Q-T.|EXIT.'),
('DFL-1104.1','RM',I,'CALL PROGRAM "S" USING ADDRESS OF A.'),
('DFL-1104.2','MF',I+' 01 P1 POINTER. 01 LB PIC X BASED.','FREE ADDRESS OF LB P1.'),
('DFL-1104.3','MF',I+' 01 P1 POINTER. 01 LB PIC X BASED.','FREE P1 ADDRESS OF LB.'),
('DFL-1104.4','MF',I+' 01 DL PIC X DYNAMIC LENGTH LIMIT 20.','SET SIZE OF DL N TO 3.'),
('DFL-1104.5','MF',I+' 01 DL PIC X DYNAMIC LENGTH LIMIT 20.','SET SIZE OF DL N UP BY 3.'),
('DFL-1104.6','RM',I,'SET N TO 1 M UP BY 2.'),
('DFL-1105.1','HITACHI',I+' 01 OB OBJECT REFERENCE.','INVOKE OB "m" USING BY CONTENT A NAMED B.'),
('DFL-1105.2','HITACHI',I+' 01 OB OBJECT REFERENCE.','INVOKE OB "m" USING BY VALUE 5 NAMED B.'),
('DFL-1105.3','HITACHI',I+' 01 OB OBJECT REFERENCE.','INVOKE OB "m" USING A NAMED B.'),
('DFL-1106.1','HITACHI',I,'REPLY A UPON WINDOW.'),
('DFL-1106.2','HITACHI',I,'REPLY A UPON B.'),
('limit.1','ACU',H+' 01 WG. 05 NW PIC 9(4) OCCURS 3.','RECEIVE A FROM THREAD H BEFORE TIME NW OF WG.'),
('limit.2','ACU',H+' 01 WG. 05 NW PIC 9(4) OCCURS 3.','RECEIVE A FROM THREAD H BEFORE TIME NW(2).'),
('limit.3','ACU',H+' 01 WG. 05 NW PIC 9(4) OCCURS 3.','RECEIVE A FROM THREAD H SIZE IN NW(2) BEFORE TIME N.'),
]
for id,d,items,st in R:
    t=tempfile.mkdtemp(); os.mkdir(t+'/src'); di,sy=D[d]
    open(t+'/cobaltite.toml','w').write(f'[project]\nname="p"\nsources=["src"]\n[source]\nformat="free"\ndialect="{di}"\n'+(f'syntax="{sy}"\n' if sy else ''))
    L=['IDENTIFICATION DIVISION.','PROGRAM-ID. C.','DATA DIVISION.','WORKING-STORAGE SECTION.',items,'PROCEDURE DIVISION.','MAIN-P.']+st.split('|')
    if 'SECTION' not in st: L.append('STOP RUN.')
    open(t+'/src/C.cbl','w').write('\n'.join(L)+'\n')
    print('==',id,d,st)
    r=subprocess.run([B,'analyze','--compress','none','--project',t,'-o',t+'/out'],capture_output=True,text=True)
    if r.returncode: print('  err',r.stderr[:300])
    else:
        N={};
        E=[json.loads(l) for l in open(t+'/out/graph.ndjson')]
        for o in E:
            if o.get('type')=='node': N[o['id']]=o
        by={}
        for o in E:
            if o.get('type')=='relationship' and o.get('label',o.get('relType'))=='USES':
                s=o['start'] if isinstance(o['start'],str) else o['start']['id']; e=o['end'] if isinstance(o['end'],str) else o['end']['id']
                n=N[s]; by.setdefault(s,[]).append(o['properties'].get('access','?')+':'+N[e]['properties'].get('name','?'))
        for s,n in N.items():
            p=n['properties']
            if 'Statement' in n.get('labels',[]) and (s in by or p.get('unknown')): print('  ',p.get('line',p.get('startLine')),p.get('kind',p.get('verb')),' '.join(sorted(by.get(s,[]))),'unknown',p.get('unknown'))
    r=subprocess.run([B,'check','--project',t,t+'/src'],capture_output=True,text=True)
    for l in (r.stdout+r.stderr).splitlines():
        if 'C.cbl:' in l and 'uncertain' not in l: print('   check',l.split('C.cbl:')[1][:170])
    shutil.rmtree(t)
