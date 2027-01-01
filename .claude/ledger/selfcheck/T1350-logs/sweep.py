# T1350 sweep: every hidden place of an activation x how the inner activation ends x the unit (program MF, program IBM, method MF, contained)
# Each program: activation N=1..3; the place is given a value, the next activation runs, then the place is used.
import os,json
H=os.path.dirname(os.path.abspath(__file__))+"/trial/"; os.makedirs(H+"p",exist_ok=True)
# place: (LOCAL items, LINKAGE table?, code before the inner call (has @CALL@), expected per level n as function)
LS="01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X."
P={
 "ixls":(LS,"MOVE \"12345\" TO G SET X TO N\n@\nDISPLAY N \" \" T(X)",lambda n:f"{n} {n}"),
 "ixrel":(LS,"MOVE \"12345\" TO G SET X TO N\n@\nDISPLAY N \" \" T(X + 1)",lambda n:f"{n} {n+1}"),
 "ixvar":(LS,"MOVE \"12345\" TO G PERFORM VARYING X FROM 1 BY 1 UNTIL X > 2\nIF X = 1\n@\nEND-IF\nADD T(X) TO C END-PERFORM DISPLAY N \" \" C",lambda n:f"{n} 03"),
 "ixsea":(LS,"MOVE \"12345\" TO G SET X TO N\n@\nSEARCH T AT END DISPLAY N \" END\" WHEN T(X) = N DISPLAY N \" F\" END-SEARCH",lambda n:f"{n} F"),
 "ixlk":(None,"SET Y TO N\n@\nDISPLAY N \" \" U(Y)",lambda n:f"{n} {n}"),
 "ixws":(None,"SET W TO N\n@\nDISPLAY N \" \" V(W)",lambda n:f"{n} 3"),
 "times":("","PERFORM 3 TIMES ADD 1 TO C IF C > 9 DISPLAY \"LOOP\" STOP RUN END-IF\nIF C = 1\n@\nEND-IF END-PERFORM DISPLAY N \" \" C",lambda n:f"{n} 03"),
 "timesp":("","PERFORM PT 3 TIMES DISPLAY N \" \" C",lambda n:f"{n} 03"),
 "eval":("","EVALUATE N > 1 ALSO TRUE WHEN FALSE ALSO N = 1\n@\nDISPLAY N \" A\" WHEN OTHER\n@\nDISPLAY N \" B\" END-EVALUATE",lambda n:f"{n} "+("A" if n==1 else "B")),
 "sall":("01 GG. 05 TT PIC 9 OCCURS 5 ASCENDING KEY TT INDEXED BY XX.","MOVE \"12345\" TO GG SEARCH ALL TT AT END DISPLAY \"E\" WHEN TT(XX) = N\n@\nDISPLAY N \" \" TT(XX) END-SEARCH",lambda n:f"{n} {n}"),
}
SEC={ # MF only: parameterized sections
 "sfun":("","COMPUTE C = F1(N) * 10 + F2(N)\nDISPLAY N \" \" C",lambda n:f"{n} {n}{n}","F1 SECTION (I1 AS BINARY-LONG) RETURNING R1 AS BINARY-LONG.\nMOVE I1 TO R1.\nF2 SECTION (I2 AS BINARY-LONG) RETURNING R2 AS BINARY-LONG.\nQ1.\n@\nMOVE I2 TO R2."),
 "sarg":("","COMPUTE C = F3(N, F2(N))\nDISPLAY N \" \" C",lambda n:f"{n} {n}{n}","F2 SECTION (I2 AS BINARY-LONG) RETURNING R2 AS BINARY-LONG.\nQ1.\n@\nMOVE I2 TO R2.\nF3 SECTION (I3 AS BINARY-LONG, I4 AS BINARY-LONG) RETURNING R3 AS BINARY-LONG.\nCOMPUTE R3 = I3 * 10 + I4."),
 "srec":("","PERFORM F4 (2)",lambda n:f"{n} 0/{n} 1/{n} 2","F4 SECTION (I1 AS BINARY-LONG).\nIF I1 > 0 PERFORM F4 (I1 - 1) ELSE\n@\nEND-IF\nDISPLAY N \" \" I1."),
 "srect":("","MOVE 0 TO C PERFORM F5 (2) DISPLAY N \" \" C",lambda n:f"{n} 07","F5 SECTION (I1 AS BINARY-LONG).\nPERFORM 2 TIMES ADD 1 TO C IF C > 20 DISPLAY \"LOOP\" STOP RUN END-IF IF C = 3\n@\nEND-IF\nIF I1 > 1 PERFORM F5 (I1 - 1) END-IF END-PERFORM.\n"),
}
SEC["srect"]=("",SEC["srect"][1],lambda n:f"{n} 06",SEC["srect"][3])
ENDS=["goback","exit","fall","use","stop","cancel"]
def wrap(l):
    if len(l)<=60: return [l]
    import re
    w=re.findall(r'"[^"]*"\S*|\S+',l); o=[""]
    for x in w:
        if len(o[-1])+len(x)+1>60: o.append("")
        o[-1]=(o[-1]+" "+x).strip()
    return o
def fmt(t): return "".join(("      "+l if l.startswith("$") else "       "+l)+"\n" for k in t.strip("\n").split("\n") for l in wrap(k))
def make(place,end,unit):
    d=P.get(place) or SEC.get(place); ls,code,exp=d[:3]; tail=d[3] if len(d)>3 else ""
    if place=="timesp": tail="PT SECTION.\nQ1.\nADD 1 TO C IF C > 9 DISPLAY \"LOOP\" STOP RUN END-IF\nIF C = 1\n@\nEND-IF."
    if place in SEC and unit!="MF" and unit!="METH": return None
    if unit=="METH" and end in("use","cancel","exit"): 
        if end!="exit": return None
    me={"MF":'CALL "R" USING U1',"IBM":'CALL "R" USING U1',"IN":'CALL "R" USING U1',"METH":'INVOKE SELF "m1" USING U1'}[unit]
    call=f"IF N < 3 {me} END-IF"
    if end=="cancel": call=f"IF N < 3 {me} CALL \"O\" CANCEL \"O\" END-IF"
    if end=="use": call=f"IF N < 3 {me} ELSE OPEN INPUT F END-IF"
    code=code.replace("@",call); tail=tail.replace("@",call)
    last={"goback":"GOBACK.","exit":"EXIT METHOD." if unit=="METH" else "EXIT PROGRAM.","fall":"","use":"GOBACK.","stop":"IF N = 2 DISPLAY \"STOP\" STOP RUN END-IF GOBACK.","cancel":"GOBACK."}[end]
    if end=="fall" and tail: return None
    use=end=="use"
    env='ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO "nofile.dat".\n' if use else ""
    fs='FILE SECTION.\nFD F.\n01 FR PIC X.\n' if use else ""
    decl='DECLARATIVES.\nDS SECTION.\nUSE AFTER ERROR PROCEDURE ON F.\nD1.\nPERFORM 2 TIMES ADD 1 TO E END-PERFORM\nDISPLAY "USE " E.\nEND DECLARATIVES.\n' if use else ""
    ws='01 D PIC 9 VALUE 0.\n01 VV. 05 V PIC 9 OCCURS 5 INDEXED BY W.\n'
    loc='LOCAL-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\n01 C PIC 99 VALUE 0.\n01 E PIC 9 VALUE 0.\n'+((ls or "")+"\n" if ls else "")
    lk='LINKAGE SECTION.\n01 U1. 05 U PIC 9 OCCURS 5 INDEXED BY Y.\n'
    body=decl+f'MM SECTION.\nM1.\nADD 1 TO D MOVE D TO N MOVE "12345" TO VV\n{code}\n{last}\n'+(tail+"\n" if tail else "")
    oth='IDENTIFICATION DIVISION.\nPROGRAM-ID. O.\nPROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM O.\n' if end=="cancel" else ""
    main=f'IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(5) VALUE "12345".\n'
    if unit=="METH":
        s=main.replace("DATA DIVISION.","ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL.\n K IS CLASS \"K\".\nDATA DIVISION.")+'01 OO OBJECT REFERENCE.\nPROCEDURE DIVISION.\nINVOKE K "new" RETURNING OO\nINVOKE OO "m1" USING A\nDISPLAY "END" STOP RUN.\nEND PROGRAM MAIN1.\n'
        s="$SET OOCTRL(+W)\n"+s+f'IDENTIFICATION DIVISION.\nCLASS-ID. K INHERITS FROM Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL.\n K IS CLASS "K"\n Base IS CLASS "base".\nIDENTIFICATION DIVISION.\nOBJECT.\nDATA DIVISION.\nOBJECT-STORAGE SECTION.\n01 D PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nIDENTIFICATION DIVISION.\nMETHOD-ID. "m1".\nDATA DIVISION.\n{loc}01 VV. 05 V PIC 9 OCCURS 5 INDEXED BY W.\n{lk}PROCEDURE DIVISION USING U1.\n{body}END METHOD "m1".\nEND OBJECT.\nEND CLASS K.\n'
        if place=="ixws": return None
    else:
        s=main+f'PROCEDURE DIVISION.\nCALL "R" USING A\nDISPLAY "END" STOP RUN.\nEND PROGRAM MAIN1.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. R{" IS RECURSIVE" if unit=="IBM" else ""}.\n{env}DATA DIVISION.\n{fs}WORKING-STORAGE SECTION.\n{ws}{loc}{lk}PROCEDURE DIVISION USING U1.\n{body}END PROGRAM R.\n{oth}'
    out=[]
    if end=="use": out.append("USE 2")
    for n in (3,2,1):
        if end=="stop" and n==2 : out+=exp(n).split("/")+["STOP"]; break
        out+=exp(n).split("/")
    else: out.append("END")
    return fmt(s),out
L=[];M={}
for unit in("MF","IBM","METH"):
    for place in list(P)+list(SEC):
        for end in ENDS:
            r=make(place,end,unit)
            if r is None: continue
            n=f"{unit}_{place}_{end}"; open(H+"p/"+n+".cbl","w").write(r[0]); M[n]=r[1]; L.append(f"{n}\t{'IBM' if unit=='IBM' else 'MF'}")
json.dump(M,open(H+"../model.json","w")); open(H+"list.tsv","w").write("\n".join(L)+"\n"); print(len(L))
