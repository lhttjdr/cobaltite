import subprocess,json,sys,os,tempfile,shutil
B=sys.argv[1]
D={'ACU':('mf','ACU'),'TANDEM':('mf','TANDEM'),'HITACHI':('hitachi',None),'MF':('mf',None),'RM':('rm',None),'GC':('gc',None),'GCT':('gc','TANDEM')}
I='01 A PIC X(4). 01 B PIC X(4). 01 N PIC 9(4). 01 M PIC 9(4). 01 S PIC XX.'
H=I+' 01 H HANDLE OF THREAD. 01 H2 HANDLE OF THREAD.'
R=[
('DFL-1054','ACU',H,'RECEIVE A FROM THREAD H BEFORE TIME N.'),
('DFL-1101a','ACU',H,'RECEIVE A FROM THREAD H BEFORE TIME N STATUS IN S SIZE IN M THREAD IN H2.|DISPLAY S M.'),
('DFL-1101b','ACU',H,'RECEIVE A FROM LAST THREAD THREAD IN H2 STATUS IN S SIZE IN M BEFORE TIME N.|DISPLAY S M.'),
('DFL-1102a','ACU',H,'WAIT FOR LAST THREAD STATUS IN S BEFORE TIME N.|DISPLAY S.'),
('DFL-1102b','ACU',H,'MOVE 5 TO N.|WAIT FOR LAST THREAD BEFORE TIME N STATUS IN S.|DISPLAY S.'),
('DFL-1102c','ACU',H,'WAIT FOR ANY THREAD THREAD IN H2 STATUS IN S SIZE IN M.|DISPLAY S M.'),
('DFL-1103a','TANDEM',I,'ENTER C "f" USING A.|DISPLAY A.'),
('DFL-1103a-gc','GCT',I,'ENTER C "f" USING A.|DISPLAY A.'),
('DFL-1103b','TANDEM',I,'ENTER C "f" USING N + 1 (M) GIVING N.'),
('DFL-1103c','TANDEM',I+' 01 TG. 05 T PIC X OCCURS 5.','ENTER C "f" USING T(N) A(1:M).'),
('DFL-1103d','TANDEM',I+' 01 KB CONSTANT PIC X VALUE "b".','ENTER C "f" USING KB.'),
('DFL-1104a','RM',I,'CALL PROGRAM "S" USING ADDRESS OF A.'),
('DFL-1104b','MF',I+' 01 P1 POINTER. 01 LB PIC X BASED.','SET P1 TO NULL.|FREE ADDRESS OF LB P1.|FREE P1.'),
('DFL-1104c','MF',I+' 01 DL PIC X DYNAMIC LENGTH LIMIT 20.','MOVE 1 TO N.|SET SIZE OF DL N TO 3.|SET SIZE OF DL N UP BY 3.'),
('DFL-1104d','RM',I,'MOVE 1 TO M.|SET N TO 1 M UP BY 2.|DISPLAY N M.'),
('DFL-1078r','HITACHI',I,'REPLY A UPON B.'),
('DFL-1078w','HITACHI',I,'REPLY A UPON WINDOW.'),
('DFL-1105a','HITACHI',I+' 01 OB OBJECT REFERENCE.','INVOKE OB "m" USING BY CONTENT A NAMED B.'),
('DFL-1105b','HITACHI',I+' 01 OB OBJECT REFERENCE.','INVOKE OB "m" USING A NAMED B.'),
('DFL-1105c','HITACHI',I+' 01 OB OBJECT REFERENCE.','INVOKE OB "m" USING A NAMED "b".'),
('PERFORM','MF',I,'PERFORM Q-S (A N + 1) RETURNING M.|Q-S SECTION.|Q-T.|EXIT.'),
]
for id,d,items,st in R:
    t=tempfile.mkdtemp(); os.mkdir(t+'/src'); di,sy=D[d]
    open(t+'/cobaltite.toml','w').write(f'[project]\nname="p"\nsources=["src"]\n[source]\nformat="free"\ndialect="{di}"\n'+(f'syntax="{sy}"\n' if sy else ''))
    L=['IDENTIFICATION DIVISION.','PROGRAM-ID. C.','DATA DIVISION.','WORKING-STORAGE SECTION.',items,'PROCEDURE DIVISION.','MAIN-P.']+st.split('|')
    if 'SECTION' not in st: L.append('STOP RUN.')
    open(t+'/src/C.cbl','w').write('\n'.join(L)+'\n')
    print('==',id,d,st)
    r=subprocess.run([B,'analyze','--compress','none','--project',t,'-o',t+'/out'],capture_output=True,text=True)
    if r.returncode: print('  err',r.stderr[:300]); 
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
        if 'C.cbl:' in l: print('   check',l.split('C.cbl:')[1][:170])
    shutil.rmtree(t)
