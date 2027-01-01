import os,json
H=os.path.dirname(os.path.abspath(__file__))+"/trial/"
def wrap(l):
    import re
    if len(l)<=60: return [l]
    o=[""]
    for x in re.findall(r'"[^"]*"\S*|\S+',l):
        if len(o[-1])+len(x)+1>60: o.append("")
        o[-1]=(o[-1]+" "+x).strip()
    return o
def fmt(t): return "".join(("      "+l if l.startswith("$") else "       "+l)+"\n" for k in t.strip("\n").split("\n") for l in wrap(k))
KINDS=["plain","noname","seg","segtwice","two"]
ENDS=["goback","exit","fall","use","stop","cancel"]
PAR='J.\n%s\nP1.\nDISPLAY N " P1" GO TO PX.\nP2.\nDISPLAY N " P2" GO TO PX.\nP3.\nDISPLAY N " P3".\nPX.\nEXIT.\n'
def make(kind,end,unit):
    if unit=="METH" and end in("use","cancel"): return None
    me='INVOKE SELF "m1"' if unit=="METH" else 'CALL "R"'
    call=f"IF N < 3 {me} END-IF"
    if end=="cancel": call=f'IF N < 3 {me} CALL "O" CANCEL "O" END-IF'
    if end=="use": call=f"IF N < 3 {me} ELSE OPEN INPUT F END-IF"
    alter="IF N = 1 OR N > 3 ALTER J TO PROCEED TO P2 ELSE IF N = 2 ALTER J TO PROCEED TO P3 END-IF END-IF"
    if kind=="two": alter=alter.replace("ALTER J TO PROCEED TO P2","ALTER J TO PROCEED TO P2 J2 TO PROCEED TO P5")
    last={"goback":"GOBACK.","exit":"EXIT METHOD." if unit=="METH" else "EXIT PROGRAM.","fall":None,"use":"GOBACK.","stop":'IF N = 2 DISPLAY "STOP" STOP RUN END-IF GOBACK.',"cancel":"GOBACK."}[end]
    par=PAR%("GO TO." if kind=="noname" else "GO TO P1.")
    if kind in("plain","noname","two"):
        body=f"PERFORM J THRU PX {alter}\n{call}\nPERFORM J THRU PX"; tail=par
        if kind=="two": body+="\nPERFORM J2 THRU PY"; tail+='J2.\nGO TO P4.\nP4.\nDISPLAY N " P4" GO TO PY.\nP5.\nDISPLAY N " P5".\nPY.\nEXIT.\n'
    elif kind=="seg":
        body="PERFORM S6"; tail=f"S6 SECTION 60.\nB1.\n{alter}\n{call}.\n{par}"
    else:
        body="PERFORM S6 PERFORM S6"; tail=f"S6 SECTION 60.\nB1.\nIF K = 0 MOVE 1 TO K {alter}\n{call}\nEND-IF.\n{par}"
    if last is None:
        if kind not in("plain","noname","two"): return None
        # the statements are at the end of the program
        proc=f"S0 SECTION.\nA0.\nGO TO A1.\n{tail}A1.\nADD 1 TO D MOVE D TO N\n{body}.\n"
    else: proc=f"S0 SECTION 0.\nA1.\nADD 1 TO D MOVE D TO N\n{body}\n{last}\n{tail}"
    use=end=="use"
    env='ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO "nofile.dat".\n' if use else ""
    fs='FILE SECTION.\nFD F.\n01 FR PIC X.\n' if use else ""
    decl='DECLARATIVES.\nDS SECTION.\nUSE AFTER ERROR PROCEDURE ON F.\nDJ.\nGO TO D1.\nD1.\nDISPLAY N " D1" ALTER DJ TO PROCEED TO D2 GO TO DX.\nD2.\nDISPLAY N " D2".\nDX.\nEXIT.\nEND DECLARATIVES.\n' if use else ""
    loc="LOCAL-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\n01 K PIC 9 VALUE 0.\n"
    main="IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN1.\n"
    oth='IDENTIFICATION DIVISION.\nPROGRAM-ID. O.\nPROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM O.\n' if end=="cancel" else ""
    if unit=="METH":
        s="$SET OOCTRL(+W)\n"+main+'ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL.\n K IS CLASS "K".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 OO OBJECT REFERENCE.\nPROCEDURE DIVISION.\nINVOKE K "new" RETURNING OO\nINVOKE OO "m1"\nDISPLAY "END"\nINVOKE OO "m1"\nSTOP RUN.\nEND PROGRAM MAIN1.\n'
        s+=f'IDENTIFICATION DIVISION.\nCLASS-ID. K INHERITS FROM Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL.\n K IS CLASS "K"\n Base IS CLASS "base".\nIDENTIFICATION DIVISION.\nOBJECT.\nDATA DIVISION.\nOBJECT-STORAGE SECTION.\n01 D PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nIDENTIFICATION DIVISION.\nMETHOD-ID. "m1".\nDATA DIVISION.\n{loc}PROCEDURE DIVISION.\n{proc}END METHOD "m1".\nEND OBJECT.\nEND CLASS K.\n'
    else:
        s=main+f'PROCEDURE DIVISION.\nCALL "R"\nDISPLAY "END"\nCALL "R"\nSTOP RUN.\nEND PROGRAM MAIN1.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. R.\n{env}DATA DIVISION.\n{fs}WORKING-STORAGE SECTION.\n01 D PIC 9 VALUE 0.\n{loc}PROCEDURE DIVISION.\n{decl}{proc}END PROGRAM R.\n{oth}'
    # the model
    out=[]; keep=None  # what the outermost call left
    def act(n,first):
        """gives the last target of J (None: as written); appends lines; False on STOP RUN"""
        nonlocal out
        st=first; to={1:"P2",2:"P3",3:None}.get(n,"P2"); t2=None
        def alt():
            nonlocal st,t2
            if to: st=to
            if n==1 or n>3: t2="P5"
        def inner():
            if n<3:
                if not act(n+1,None): return False
            elif use: out.append(f"{n} D1"); first_decl[0]=True
            return True
        show=lambda: out.append(f"{n} {st or 'P1'}")
        if kind in("plain","noname","two"):
            show(); alt()
            if not inner(): return False
            show()
            if kind=="two": out.append(f"{n} {t2 or keep2[0] or 'P4'}"); 
            if kind=="two" and n in(1,4): keep2[0]=t2
        else:
            st=None; alt()
            if not inner(): return False
            show()
            if kind=="segtwice": st=None if True else st; out.append(f"{n} P1")
        if end=="stop" and n==2: out.append("STOP"); return False
        last_state[0]=st
        return True
    first_decl=[False]; keep2=[None]; last_state=[None]
    if act(1,None):
        out.append("END")
        act(4,last_state[0] if unit!="METH" else None)
    return fmt(s),out
L=[];M={}
for u in("MF","METH"):
    for k in KINDS:
        for e in ENDS:
            r=make(k,e,u)
            if not r: continue
            n=f"{u}_{k}_{e}"; open(H+"p/"+n+".cbl","w").write(r[0]); M[n]=r[1]; L.append(n+"\tMF")
json.dump(M,open(H+"../model.json","w")); open(H+"list.tsv","w").write("\n".join(L)+"\n"); print(len(L))
