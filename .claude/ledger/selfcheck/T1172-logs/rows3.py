"""The rows of the third round, REPORT-125 on (written with their final numbers)"""
def add(row,base,D,F,g,rows,C):
    MFG,UP,Q,US,GE,IBM,ISO,MEAS,ED,VC,b2,gcb,MFP=C
    W="01 kept pic 9(4) value 0.\n"
    src=lambda n,m,x:f"01 {n} type control footing final line plus 1.\n 02 column 1 pic x(2) value \"{m}\".\n 02 column 4 pic 9(4) source {x}.\n"
    use=lambda x,b="display \"use\"":f"declaratives.\nu section.\n    use before reporting {x}.\nq.\n    {b}.\nend declaratives.\n"
    yet=lambda k,x,p,r:f"not supported: {k} {x}, {r} of another report (SC26-4301-03, p. {p})"
    row(125,"ibm-sum-of-other-report","IBM: SUM S OF R1 in R2, which the manual has: not yet",f"{IBM}, p. 175",d="IBM",told=yet("SUM of","S OF R1",175,"an item"),r2=D("d2","R2")+F("f2","T2","s","sum s of r1"),body=g("d1","d2"))
    row(126,"ibm-upon-of-other-report","IBM: SUM N UPON D1 OF R1 in R2, which the manual has: not yet",f"{IBM}, p. 282",d="IBM",told=yet("UPON","D1 OF R1",282,"a group"),r2=D("d1","R2")+F("f2","T2","s2","sum n upon d1 of r1"),body=g("d1 of r1"))
    row(127,"ibm-sum-of-other-report-instead","IBM: what the message tells to write in place of SUM S OF R1: ADD in the USE BEFORE REPORTING of its group, and SOURCE",f"{IBM}, pp. 175 and 181",d="IBM",graph="unknown",out="R1 0005\nR1 0005\nT1 0010\nR2 0005\nT2 0010",ws=W,decl=use("ft of r1","add s of r1 to kept"),r2=D("d2","R2")+src("f2","T2","kept"),body=g("d1","d1","d2"))
    row(128,"ibm-upon-of-other-report-instead","IBM: what the message tells to write in place of UPON D1 OF R1: ADD at each GENERATE D1 OF R1, and SOURCE",f"{IBM}, pp. 158 and 282",d="IBM",out="R1 0005\nR1 0005\nT1 0010\nR2 0005\nT2 0010",ws=W,r2=D("d1","R2")+src("f2","T2","kept"),body="    generate d1 of r1 add n to kept\n"*2+g("d1 of r2"))
    two=lambda q,m: D("d1",m)+"01 fc type control footing c line plus 1.\n 02 column 1 pic x(2) value \"C1\".\n 02 s1 column 4 pic 9(4) sum n.\n"+F("ft","T1","s",f"sum {q}")
    def rd(a,b,r=""): rows[-1]["prog"]=rows[-1]["prog"].replace(f"rd {r}",f"rd {r}") if not a else rows[-1]["prog"].replace(a,b)
    row(129,"cobol-85-sum-of-counter-alone","COBOL 85: a total of a sum counter S1 which both reports have: SUM S1",f"{ISO}, XIII-52",d="ISO:1985",out="R1 0005\nR1 0005\nC1 0010\nT1 0010\nR2 0005\nC1 0005\nT1 0005",ws="01 c pic 9 value 1.\n",r1=two("s1","R1"),r2=two("s1","R2"),body=g("d1 of r1","d1 of r1","d1 of r2")); rd("control is final","controls are final c")
    ft=lambda m:"01 ft type control footing final.\n 02 line plus 1.\n  03 column 1 pic x(2) value \""+m+"\".\n  03 s column 4 pic 9(4) sum n.\n 02 line plus 1.\n  03 column 1 pic 9(7) source s.\n"
    row(130,"cobol-85-source-alone","COBOL 85: SOURCE S, a sum counter in both reports",f"{ISO}, XIII-51",d="ISO:1985",out="R1 0005\nR1 0005\nT1 0010\n0000010\nR2 0005\nT2 0005\n0000005",r1=D("d1","R1")+ft("T1"),r2=D("d2","R2")+ft("T2"),body=g("d1","d1","d2"))
    up=dict(r1=D("d1","R1")+F("ft","T1","s","sum n upon d1"),r2=D("d1","R2")+F("ft","T2","s","sum n upon d1"),body=g("d1 of r2","d1 of r1","d1 of r2"),out="R1 0005\nT1 0005\nR2 0005\nR2 0005\nT2 0010")
    row(131,"cobol-85-upon-alone","COBOL 85: two reports have a DETAIL D1, SUM UPON D1 in each",f"{ISO}, XIII-52",d="ISO:1985",**up)
    cobc="not supported: S here, as cobc 3.2 has what was printed last in it"
    gc=lambda r2=None,**k: dict(d="GC",page=True,r2=r2 or b2["r2"],**k)
    row(132,"gnucobol-source-of-counter","GnuCOBOL: SOURCE S, a sum counter of the same report",MEAS,told=cobc,r1=D("d1","R1")+ft("T1"),body=g("d1","d2"),**gc())
    row(133,"gnucobol-source-of-other-report","GnuCOBOL: SOURCE S in R2, a sum counter which only R1 has",MEAS,told=cobc,body=g("d1","d2"),**gc(D("d2","R2")+src("f2","T2","s")))
    row(134,"gnucobol-sum-of-other-report","GnuCOBOL: SUM S in R2, a sum counter which only R1 has: cobc adds 0, not yet",MEAS,told="S is not an item with SUM in the same report",body=g("d1","d2"),**gc(D("d2","R2")+F("f2","T2","s2","sum s")))
    row(135,"gnucobol-upon-of-other-report","GnuCOBOL: SUM N UPON D1 in R2, a DETAIL which only R1 has: cobc adds at each GENERATE of R2, not yet",MEAS,told="D1 is not a DETAIL of this report",body=g("d1","d2"),**gc(D("d2","R2")+F("f2","T2","s2","sum n upon d1")))
    row(136,"gnucobol-control-is-counter","GnuCOBOL: CONTROL IS S, a sum counter of another report",MEAS,told=cobc,body=g("d1","d2"),**gc(D("d2","R2")+F("f2","T2","s2").replace("final","s"))); rd("rd r2 control is final","rd r2 control is s")
    amb=lambda x:x+" is ambiguous: it has 2 definitions"
    both=D("d1","R2")+F("f2","T2","s2")
    row(137,"gnucobol-generate-both","GnuCOBOL: GENERATE D1, a DETAIL in both reports",MEAS,told=amb("D1"),body=g("d1"),**gc(both))
    row(138,"gnucobol-use-both","GnuCOBOL: USE BEFORE REPORTING FT, a group in both reports",MEAS,told=amb("FT"),decl=use("ft"),body=g("d1","d2"),**gc(D("d2","R2")+F("ft","T2","s2")))
    row(139,"ibm-generate-both","IBM: GENERATE D1, a DETAIL in both reports",f"{IBM}, pp. 213 and 312",d="IBM",told=amb("D1"),r2=both,body=g("d1"))
    row(140,"cobol-85-generate-both","COBOL 85: GENERATE D1, a DETAIL in both reports",f"{ISO}, IV-20 and XIII-66",d="ISO:1985",told=amb("D1"),r2=both,body=g("d1"))
    row(141,"cobol-85-control-is-counter","COBOL 85: CONTROL IS S, a sum counter of another report",f"{ISO}, XIII-15",d="ISO:1985",told="S is an item with SUM, which cannot be a control",r2=D("d2","R2")+F("f2","T2","s2").replace("final","s"),body=g("d1","d2")); rd("rd r2 control is final","rd r2 control is s")
    for n,d,k,s in ((142,"MF","","HRLHLHRWRI10"+ED),(143,"ISO:1985","COBOL 85: ",f"{ISO}, XIII-52"),(144,"IBM","IBM: ",f"{IBM}, p. 168"),(145,"GC","GnuCOBOL: ","ours: cobc 3.2 ends itself with an error on it, so nothing can be measured; a sum counter is refused where it is read (REPORT-067)")):
        row(n,{"MF":"","ISO:1985":"cobol-85-","IBM":"ibm-","GC":"gnucobol-"}[d]+"reset-on-counter",k+"RESET ON S, a sum counter of the same report",s,d=d,page=d=="GC",told=cobc if d=="GC" else "S is not among the controls of the report",r1=D("d1","R1")+F("ft","T1","s","sum n reset on s"),body=g("d1","d2"),**b2)
    row(146,"ibm-sum-of-printed-item","IBM: SUM V, a printed item with SOURCE in the same report, which the manual has: not yet",f"{IBM}, p. 168",d="IBM",told="V is not an item with SUM in the same report",r1=D("d1","R1")+F("ft","T1","s","sum v"),r2=D("d2","R2","")+F("f2","T2","s2"),body=g("d1","d2"))
    row(147,"sum-of-printed-item","SUM V, a printed item with SOURCE in the same report: in the REPORT SECTION only a sum counter",UP+ED,told="V is not an item with SUM in the same report",r1=D("d1","R1")+F("ft","T1","s","sum v"),r2=D("d2","R2","")+F("f2","T2","s2"),body=g("d1","d2"))
    row(148,"cobol-85-sum-of-other-report","COBOL 85: SUM S OF R1 in R2",f"{ISO}, XIII-52",d="ISO:1985",told="S OF R1 is not an item with SUM in the same report",r2=D("d2","R2")+F("f2","T2","s","sum s of r1"),body=g("d1","d2"))
    row(149,"cobol-85-upon-of-other-report","COBOL 85: SUM N UPON D1 OF R1 in R2",f"{ISO}, XIII-52",d="ISO:1985",told="D1 OF R1 is not a DETAIL of this report",r2=D("d1","R2")+F("f2","T2","s2","sum n upon d1 of r1"),body=g("d1 of r1"))
    row(150,"ibm-sum-of-other-report-alone","IBM: SUM S in R2, a sum counter which only R1 has: without the report-name it is one of the own report",f"{IBM}, p. 168",d="IBM",told="S is not an item with SUM in the same report",r2=D("d2","R2")+F("f2","T2","s2","sum s"),body=g("d1","d2"))
    row(151,"ibm-upon-of-other-report-alone","IBM: SUM N UPON D1 in R2, a DETAIL which only R1 has",f"{IBM}, p. 168",d="IBM",told="D1 is not a DETAIL of this report",r2=D("d2","R2")+F("f2","T2","s2","sum n upon d1"),body=g("d1","d2"))
    for n,d,k,s in ((152,"MF","",US+VC+"; "+Q+ED),(153,"ISO:1985","COBOL 85: ",f"{ISO}, IV-20 and XIII-78"),(154,"IBM","IBM: ",f"{IBM}, p. 312")):
        row(n,{"MF":"","ISO:1985":"cobol-85-","IBM":"ibm-"}[d]+"use-both",k+"USE BEFORE REPORTING FT, a group in both reports",s,d=d,told=amb("FT"),decl=use("ft"),r2=D("d2","R2")+F("ft","T2","s2"),body=g("d1","d2"))
    for n,d,k,s in ((155,"MF","",Q+ED),(156,"ISO:1985","COBOL 85: ",f"{ISO}, IV-20"),(157,"IBM","IBM: ",f"{IBM}, p. 51"),(158,"GC","GnuCOBOL: ",MEAS)):
        row(n,{"MF":"","ISO:1985":"cobol-85-","IBM":"ibm-","GC":"gnucobol-"}[d]+"move-both",k+"MOVE S, a sum counter in both reports",s,d=d,page=d=="GC",told=amb("S"),r2=D("d2","R2")+F("f2","T2","s"),body=g("d1","d2")+"    move s to n\n")
    names={"MF":"","ISO:1985":"cobol-85-","IBM":"ibm-","GC":"gnucobol-"}; heads={"MF":"","ISO:1985":"COBOL 85: ","IBM":"IBM: ","GC":"GnuCOBOL: "}
    pages={"MF":"HRLHLHRWRI0L"+ED,"ISO:1985":f"{ISO}, IV-20","IBM":f"{IBM}, p. 113","GC":MEAS}
    lc=lambda x:src("f2","T2",x)
    for i,d in enumerate(("MF","ISO:1985","IBM","GC")):
        row(159+i,names[d]+"line-counter-of-reports",heads[d]+"LINE-COUNTER in a SOURCE is that of the own report, LINE-COUNTER OF R1 that of R1, in the clauses of R2 and in a statement",pages[d],d=d,page=d=="GC",
            out="0005\nR1 0005\nR1 0005\nR1 0005\nT1 0005\nR2 0005\nT2 0020" if d=="GC" else "0005\nR1 0005\nR1 0005\nR1 0005\nT1 0006\nR2 0005\nT2 0006" if d!="MF" else "0005\nR1 0005\nR1 0005\nR1 0005\nT1 0006\nR2 0005\nT2 0006",
            r1=D("d1","R1")+lc("line-counter").replace("f2","ft").replace("T2","T1"),r2=D("d2","R2")+lc("line-counter of r1"),ws="01 x pic 9(4).\n",body=g("d1","d1","d1","d2")+"    move line-counter of r1 to x display x\n")
        if d!="GC": rows[-1]["prog"]=rows[-1]["prog"].replace("control is final.","control is final\n    page limit 20 lines heading 1 first detail 3 footing 18.")
        row(163+i,names[d]+"line-counter-in-statement",heads[d]+"LINE-COUNTER in a statement, and the program has two reports"+(": cobc takes one, not yet" if d=="GC" else ""),pages[d],d=d,page=d=="GC",told="LINE-COUNTER needs the name of its report here",r2=b2["r2"],body=g("d1")+"    move line-counter to n\n")
    row(167,"cobol-85-sum-of-printed-item","COBOL 85: SUM V, a printed item with SOURCE in the same report",f"{ISO}, XIII-52",d="ISO:1985",told="V is not an item with SUM in the same report",r1=D("d1","R1")+F("ft","T1","s","sum v"),r2=D("d2","R2","")+F("f2","T2","s2"),body=g("d1","d2"))
    row(168,"gnucobol-sum-of-printed-item","GnuCOBOL: SUM V, a printed item with SOURCE in the same report: cobc adds 0, not yet",MEAS,told="V is not an item with SUM in the same report",r1=D("d1","R1")+F("ft","T1","s","sum v"),body=g("d1","d2"),**gc(D("d2","R2","")+F("f2","T2","s2")))
    row(169,"gnucobol-sum-of-printed-item-of-other-report","GnuCOBOL: SUM V in R2, a printed item which only R1 has: cobc adds its SOURCE, not yet",MEAS,told="V is not an item with SUM in the same report",body=g("d1","d2"),**gc(D("d2","R2","")+F("f2","T2","s2","sum v")))
    row(170,"ibm-upon-own-footing","IBM: SUM N UPON FT OF R1 in R1, a CONTROL FOOTING of the own report",f"{IBM}, p. 168",d="IBM",told="FT OF R1 is not a DETAIL of this report",r1=D("d1","R1")+F("ft","T1","s","sum n upon ft of r1"),body=g("d1","d2"),**b2)
