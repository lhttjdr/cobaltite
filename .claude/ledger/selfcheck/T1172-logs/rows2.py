"""The rows of the second round, REPORT-070 on; imported by rows.py"""
def add(row,base,D,F,g,rows,C):
    MFG,UP,Q,US,GE,IBM,ISO,MEAS,ED,VC,b2,gcb,MFP=C
    SO="HRLHLHRWRI0Z"; CO="HRLHLHRWRI0N"
    ft=lambda *src:"01 ft type control footing final.\n 02 line plus 1.\n  03 column 1 pic x(2) value \"T1\".\n  03 s column 4 pic 9(4) sum n.\n 02 line plus 1.\n"+"".join(f"  03 column {1+3*i} pic {['99','9(4)'][i]} source {x}.\n" for i,x in enumerate(src))
    fo=lambda x:"01 f2 type control footing final line plus 1.\n 02 column 1 pic x(2) value \"T2\".\n 02 column 4 pic 9(4) source "+x+".\n"
    alike=dict(ws="01 ft.\n 02 s pic 99 value 77.\n",body=g("d1")+"    display s of ft\n")
    row(70,"cobol-85-counter-and-item-alike","COBOL 85: an item S in a group FT of WORKING-STORAGE, and a sum counter S in the group FT of a report: S OF FT can be both",f"{ISO}, XIII-22 and IV-20",d="ISO:1985",told="S OF FT is ambiguous: it has 2 definitions",**alike,**b2)
    row(71,"gnucobol-counter-and-item-alike","GnuCOBOL: the same program",MEAS,d="GC",told="S OF FT is ambiguous: it has 2 definitions",**alike,**gcb)
    row(72,"source-of-counter","SOURCE of a sum counter of the same report, which R2 has too: S OF R1 and S OF FT OF R1, and the same with R2 in R2",SO+ED,
        out="R1 0005\nR1 0005\nT1 0010\n10 0010\nR2 0005\nT2 0005\n05 0005",r1=D("d1","R1")+ft("s of r1","s of ft of r1"),r2=D("d2","R2")+ft("s of r2","s of ft of r2").replace('"T1"','"T2"'),body=g("d1","d1","d2"))
    row(73,"source-of-counter-alone","SOURCE S and S OF FT, a sum counter in both reports: that of the own report",SO+ED,
        out="R1 0005\nR1 0005\nT1 0010\n10 0010\nR2 0005\nT2 0005\n05 0005",r1=D("d1","R1")+ft("s","s of ft"),r2=D("d2","R2")+ft("s","s of ft").replace('"T1"','"T2"'),body=g("d1","d1","d2"))
    msg="is an item with SUM of another report, which SOURCE cannot name"
    row(74,"source-of-other-report","SOURCE S OF R1 in R2",SO+ED,told="S OF R1 "+msg,r2=D("d2","R2")+fo("s of r1"),body=g("d1","d2"))
    row(75,"source-of-other-report-alone","SOURCE S in R2, a sum counter which only R1 has",SO+ED,told="S "+msg,r2=D("d2","R2")+fo("s"),body=g("d1","d2"))
    row(76,"source-of-later-report","SOURCE S OF R2 in R1, before the description of R2",SO+ED,told="S OF R2 "+msg,r1=D("d1","R1")+fo("s of r2").replace("f2","ft"),r2=D("d2","R2")+F("f2","T2","s"),body=g("d1","d2"))
    row(77,"cobol-85-source-of-other-report","COBOL 85: SOURCE S in R2, a sum counter which only R1 has",f"{ISO}, XIII-51",d="ISO:1985",told="S "+msg,r2=D("d2","R2")+fo("s"),body=g("d1","d2"))
    late=lambda k:k.replace("terminate r1 r2","terminate r2 r1")
    row(78,"ibm-source-of-other-report","IBM: SOURCE S OF R1 in R2: whatever MOVE can send, also a sum counter of another report",f"{IBM}, pp. 158 and 181",d="IBM",out="R1 0005\nT1 0005\nR2 0005\nT2 0005",r2=D("d2","R2")+fo("s of r1"),body=g("d1","d2")); rows[-1]["prog"]=late(rows[-1]["prog"])
    up=dict(r1=D("d1","R1")+F("ft","T1","s","sum n upon d1"),r2=D("d1","R2")+F("ft","T2","s","sum n upon d1"),body=g("d1 of r2","d1 of r1","d1 of r2"),out="R1 0005\nT1 0005\nR2 0005\nR2 0005\nT2 0010")
    row(79,"upon-alone","two reports have a DETAIL D1: SUM UPON D1 in each is the DETAIL of the own report",UP+ED,**up)
    row(80,"ibm-upon-alone","IBM: the same program",f"{IBM}, p. 168",d="IBM",**up)
    row(81,"gnucobol-upon-alone","GnuCOBOL: two reports have a DETAIL D1, SUM UPON D1 in each",MEAS,d="GC",page=True,told="D1 is ambiguous: it has 2 definitions",r1=up["r1"],r2=up["r2"],body=g("r1","r2","r2"))
    two=lambda q,m: D("d1",m)+"01 fc type control footing c line plus 1.\n 02 column 1 pic x(2) value \"C1\".\n 02 s1 column 4 pic 9(4) sum n.\n"+F("ft","T1","s",f"sum {q}")
    def both(): rows[-1]["prog"]=rows[-1]["prog"].replace("control is final","controls are final c")
    row(82,"sum-of-counter-alone","a total of a sum counter S1 which both reports have: SUM S1 is that of the own report",UP+ED,out="R1 0005\nR1 0005\nC1 0010\nT1 0010\nR2 0005\nC1 0005\nT1 0005",ws="01 c pic 9 value 1.\n",r1=two("s1","R1"),r2=two("s1","R2"),body=g("d1 of r1","d1 of r1","d1 of r2")); both()
    ext=lambda body:dict(d="IBM",pre="cbl qualify(extend)\n",ws="01 x pic 99.\n01 g1.\n 03 d1 pic 99 value 77.\n 03 s pic 99 value 77.\n",body=body,r2=b2["r2"])
    QE="Enterprise COBOL 6.4 Programming Guide, p. 400"
    row(87,"ibm-qualify-extend-generate","IBM with QUALIFY(EXTEND): GENERATE D1, with an item D1 in a group of WORKING-STORAGE: that of the report",QE,out="R1 0005\nT1 0005\nR2 0005\nT2 0005",**ext(g("d1","d2")))
    row(88,"ibm-qualify-extend-counter","IBM with QUALIFY(EXTEND): MOVE S, a sum counter, with an item S in a group of WORKING-STORAGE: the sum counter",QE,out="05\nR1 0005\nT1 0005\nR2 0005\nT2 0005",**ext(g("d1","d2")+"    move s to x\n    display x\n"))
    row(86,"gnucobol-sum-of-counter-alone","GnuCOBOL: a total of a sum counter S1 which both reports have: SUM S1",MEAS,d="GC",page=True,told="S1 is ambiguous: it has 2 definitions",ws="01 c pic 9 value 1.\n",r1=two("s1","R1"),r2=two("s1","R2").replace("01 d1","01 d2"),body=g("d1","d2")); both()
    row(83,"control-is-counter","CONTROL IS S, a sum counter of another report: a control must not be defined in the REPORT SECTION",CO+ED,told="S is an item with SUM, which cannot be a control",r2=D("d2","R2")+F("f2","T2","s2").replace("final","s"),body=g("d1","d2")); rows[-1]["prog"]=rows[-1]["prog"].replace("rd r2 control is final","rd r2 control is s")
    row(89,"ibm-source-alone","IBM: SOURCE S with a sum counter S in both reports: the manual has the own report only for SUM and UPON",f"{IBM}, pp. 158 and 168",d="IBM",told="S is ambiguous: it has 2 definitions",r1=D("d1","R1")+ft("s"),r2=D("d2","R2")+F("f2","T2","s"),body=g("d1","d2"))
    row(90,"ibm-control-is-counter","IBM: CONTROL IS S, a sum counter of another report",f"{IBM}, p. 181",d="IBM",out="R1 0005\nT1 0005\nR2 0005\nT2 0005",r2=D("d2","R2")+F("f2","T2","s2").replace("final","s"),body=g("d1","d2")); rows[-1]["prog"]=rows[-1]["prog"].replace("rd r2 control is final","rd r2 control is s"); rows[-1]["java"]="wrong"
    row(84,"counter-as-subscript","a sum counter of R1 as a subscript in a SOURCE of R2: the identifier of the SOURCE is the item, so the rule for counters is not about it",f"{SO}, HRLHLHCLANU045F002{ED}",out="R1 0002\nT1 0002\nR2 0002\nT2 0077",ws="01 t.\n 02 te pic 99 occurs 3.\n",r2=D("d2","R2")+fo("te(s)"),body="    move 2 to n\n    move 77 to te(2)\n"+g("d1","d2")); rows[-1]["prog"]=late(rows[-1]["prog"])
    row(91,"subscript-in-both","a subscript S in a SOURCE, with a sum counter S in both reports: it needs its report-name, as the rule for the own report is about the identifier of the SOURCE",f"{SO}, {Q}{ED}",told="S is ambiguous: it has 2 definitions",ws="01 t.\n 02 te pic 99 occurs 3.\n",r2=D("d2","R2")+F("f3","T2","s"),r1=D("d1","R1")+ft("te(s)"),body=g("d1","d2"))
    row(92,"source-beside-printed-item","SOURCE S, with a sum counter S and a printed item S without SUM in the same report: the printed one cannot be referenced",f"{SO}, {GE}{ED}",out="R1 0005\nR1 0005\nT1 0010\n10 0010\nR2 0005\nT2 0005",r1=D("d1","R1","s")+ft("s","s"),body=g("d1","d1","d2"),**b2)
    row(93,"source-of-printed-item","SOURCE V in R2, a printed item of R1 without SUM",f"{SO}, {GE}{ED}",told="not supported: V here",r2=D("d2","R2","")+fo("v"),body=g("d1","d2"))
    row(94,"upon-in-contained-program","a contained program: UPON D1, a DETAIL which its report does not have, and two reports of the program around it do",UP+ED,told="D1 is ambiguous: it has 2 definitions",body=g("d1 of r1","d1 of r2"),after="""identification division.
program-id. INNER.
environment division.
input-output section.
file-control.
    select h assign to "h.txt" organization line sequential.
data division.
file section.
fd h report is r3.
working-storage section.
01 m pic 9 value 1.
report section.
rd r3 control is final.
01 d3 type detail line plus 1.
 02 column 1 pic x(2) value "R3".
01 type control footing final line plus 1.
 02 column 1 pic 99 sum m upon d1.
procedure division.
p.
    generate d3
    goback.
end program INNER.
end program M.
""")
    row(85,"upon-beside-item","UPON D1 with an item D1 in WORKING-STORAGE and a DETAIL D1 in the report",Q+ED,told="D1 is ambiguous: it has 2 definitions",ws="01 g1.\n 02 d1 pic 99.\n",r1=D("d1","R1")+F("ft","T1","s","sum n upon d1"),body=g("d1 of r1","d2"),**b2)
