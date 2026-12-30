#!/usr/bin/env python3
"""The rows REPORT-029.. : cases for table_cases.txt and lines for reports.tsv. python3 rows.py cases|rows|files <dir>"""
import sys,os
MFP="page limit 20 lines heading 1 first detail 3 footing 18"
def base(ws="",fs="",r1=None,r2=None,decl="",body="",lists=True,page=False,after="",main="s0 section.\np0.\n",pre=""):
    pg=("\n    "+MFP) if page else ""
    r1=r1 if r1 is not None else D("d1","R1")+F("ft","T1","s")
    r2=r2 if r2 is not None else D("d1","R2")+F("ft","T2","s")
    s=pre+"identification division.\nprogram-id. M.\nenvironment division.\ninput-output section.\nfile-control.\n    select f assign to \"f.txt\" organization line sequential.\n    select g assign to \"g.txt\" organization line sequential.\n"
    if lists: s+="    select i assign to \"f.txt\" organization line sequential.\n    select j assign to \"g.txt\" organization line sequential.\n"
    s+="data division.\nfile section.\nfd f report is r1.\nfd g report is r2.\n"
    if lists: s+="fd i.\n01 l pic x(7).\nfd j.\n01 k pic x(7).\n"
    s+="working-storage section.\n01 n pic 9(4) value 5.\n"
    if lists: s+="01 e pic 9 value 0.\n"
    s+=ws+"report section.\nrd r1 control is final"+pg+".\n"+r1+"rd r2 control is final"+pg+".\n"+r2
    s+="procedure division.\n"+decl+main+"    open output f g\n    initiate r1 r2\n"+body+"    terminate r1 r2\n    close f g\n"
    if lists:
        s+="    open input i j\n    perform until e = 1\n      read i at end move 1 to e\n        not at end if l not = spaces display l end-if\n      end-read\n    end-perform\n"
        s+="    move 0 to e\n    perform until e = 1\n      read j at end move 1 to e\n        not at end if k not = spaces display k end-if\n      end-read\n    end-perform\n    close i j\n"
    return s+"    goback.\n"+after
def D(name,mark,extra="v"): return f"01 {name} type detail line plus 1.\n 02 column 1 pic x(2) value \"{mark}\".\n 02 {extra} column 4 pic 9(4) source n.\n".replace(" 02  column"," 02 column")
def F(name,mark,s,sum="sum n",x=""): return f"01 {name} type control footing final line plus 1.\n 02 column 1 pic x(2) value \"{mark}\".\n 02 {s} column 4 pic 9(4) {sum}.\n".replace(" 02  column"," 02 column").replace("01  type","01 type")
def g(*a): return "".join(f"    generate {x}\n" for x in a)
MFG="HRLHLHRWRI17"; UP="HRLHLHRWRI10"; Q="HRLHLHCLANU045F001"; US="HRLHLHRWRI1C"; GE="HRLHLHRWRI0Q"
IBM="COBOL Report Writer Precompiler, SC26-4301-03"; ISO="ANSI X3.23-1985"
MEAS="measured: apps/cobaltite-cli/tests/table_cases.txt, the same program with cobc 3.2"
ED=" (ED 2.1 en)"; VC=" (VC 11.0 ja)"
rows=[]
def row(n,name,what,src,out=None,told=None,d="MF",graph="yes",sit=None,**k):
    k.setdefault("lists",out is not None and k.pop("list",True))
    rows.append(dict(n=n,name=name,what=what,src=src,out=out,told=told,d=d,graph=graph,sit=sit,prog=base(**k)))
b2=dict(r2=D("d2","R2")+F("f2","T2","s2"))
row(29,"generate-of-report","two reports have a DETAIL D1: GENERATE D1 OF R1 once and D1 IN R2 twice, each for its own report",MFG+ED,
    out="R1 0005\nT1 0005\nR2 0005\nR2 0005\nT2 0010",body=g("d1 of r1","d1 in r2","d1 in r2"))
row(30,"generate-of-only-report","only R1 has D1: GENERATE D1 OF R1 and GENERATE D1 do the same",f"{MFG}, {Q}{ED}",
    out="R1 0005\nR1 0005\nT1 0010\nR2 0005\nT2 0005",body=g("d1 of r1","d1","d2"),**b2)
row(31,"generate-of-other-report","only R1 has D1: GENERATE D1 OF R2",MFG+ED,told="D1 OF R2 is not defined",body=g("d1 of r2"),**b2)
row(32,"generate-ambiguous","two reports have a DETAIL D1: GENERATE D1",Q+ED,told="D1 is ambiguous: it has 2 definitions",body=g("d1"))
row(33,"generate-footing","GENERATE of a CONTROL FOOTING with its report-name",MFG+ED,told="FT OF R1 is not a DETAIL",body=g("ft of r1"))
row(34,"upon-of-report","two reports have a DETAIL D1: SUM UPON D1 OF R1 in R1 and UPON D1 OF R2 in R2 each count the own one",UP+ED,
    out="R1 0005\nT1 0005\nR2 0005\nR2 0005\nT2 0010",r1=D("d1","R1")+F("ft","T1","s","sum n upon d1 of r1"),r2=D("d1","R2")+F("ft","T2","s","sum n upon d1 of r2"),body=g("d1 of r2","d1 of r1","d1 of r2"))
row(35,"upon-of-other-report","SUM UPON D1 OF R2 in R1: the DETAIL has to be of the same report",UP+ED,told="D1 OF R2 is not a DETAIL of this report",
    r1=D("d1","R1")+F("ft","T1","s","sum n upon d1 of r2"),body=g("d1 of r1"))
row(36,"use-of-report","USE BEFORE REPORTING FT OF R1 with SUPPRESS, and R2 has a group FT too: only the total of R1 is not printed",f"{US}{VC}; {Q}{ED}",graph="unknown",
    out="R1 0005\nR2 0005\nT2 0005",decl="declaratives.\nu section.\n    use before reporting ft of r1.\ndp.\n    suppress printing.\nend declaratives.\n",body=g("d1 of r1","d1 of r2"))
row(37,"sum-counter-of-report","a sum counter S in both reports: S OF R1, S OF FT, S OF FT OF R1 and S OF R2, FT only in R1; it is read, compared and changed",f"{UP}, {GE}{ED}",
    out="10 10 10 05\nR1 0005\nR1 0005\nT1 0011\nR2 0005\nT2 0005",ws="01 a pic 99.\n01 b pic 99.\n01 c pic 99.\n01 d pic 99.\n",r2=D("d1","R2")+F("f2","T2","s"),
    body=g("d1 of r1","d1 of r1","d1 of r2")+"    move s of r1 to a\n    move s in ft to b\n    move s of ft of r1 to c\n    move s of r2 to d\n    display a \" \" b \" \" c \" \" d\n    if s of r1 = 10 and s of r2 = 5 add 1 to s of r1 end-if\n")
row(38,"ibm-names-of-report","IBM: GENERATE, UPON, USE BEFORE REPORTING and a sum counter with the report-name, each name in both reports",f"{IBM}, pp. 51, 168, 213 and 312",d="IBM",graph="unknown",
    out="05 10\nR1 0005\nR2 0005\nR2 0005\nT2 0010",ws="01 a pic 99.\n01 b pic 99.\n",r1=D("d1","R1")+F("ft","T1","s","sum n upon d1 of r1"),r2=D("d1","R2")+F("ft","T2","s","sum n upon d1 of r2"),
    decl="declaratives.\nu section.\n    use before reporting ft of r1.\ndp.\n    suppress printing.\nend declaratives.\n",body=g("d1 of r1","d1 of r2","d1 of r2")+"    move s of r1 to a\n    move s of r2 to b\n    display a \" \" b\n")
gcb=dict(page=True,r2=D("d2","R2")+F("f2","T2","s2"))
row(39,"gnucobol-generate","GnuCOBOL: GENERATE D1 OF R1",MEAS,d="GC",told="D1 OF R1 is not defined",body=g("d1 of r1"),**gcb)
row(41,"generate-of-file","GENERATE D1 OF F, the file of the report",f"{MFG}, {Q}{ED}",told="D1 OF F is not defined",body=g("d1 of f"),**b2)
row(42,"generate-of-itself","GENERATE D1 OF D1",f"{MFG}, {Q}{ED}",told="D1 OF D1 is not defined",body=g("d1 of d1"),**b2)
row(43,"cobol-85-names-of-report","COBOL 85: GENERATE, UPON, USE BEFORE REPORTING and a sum counter with the report-name, and a sum counter with its group",f"{ISO}, XIII-22, 52, 66 and 78",d="ISO:1985",graph="unknown",
    out="05 10 10\nR1 0005\nR2 0005\nR2 0005\nT2 0010",ws="01 a pic 99.\n01 b pic 99.\n01 c pic 99.\n",r1=D("d1","R1")+F("ft","T1","s","sum n upon d1 of r1"),r2=D("d1","R2")+F("f2","T2","s","sum n upon d1 of r2"),
    decl="declaratives.\nu section.\n    use before reporting ft of r1.\ndp.\n    suppress printing.\nend declaratives.\n",body=g("d1 of r1","d1 of r2","d1 of r2")+"    move s of r1 to a\n    move s of f2 to b\n    move s of r2 to c\n    display a \" \" b \" \" c\n")
row(44,"gnucobol-upon","GnuCOBOL: SUM UPON D1 OF R1",MEAS,d="GC",told="D1 OF R1 is not defined",page=True,r1=D("d1","R1")+F("ft","T1","s","sum n upon d1 of r1"),r2=gcb["r2"],body=g("d1"))
row(45,"gnucobol-use","GnuCOBOL: USE BEFORE REPORTING FT OF R1",MEAS,d="GC",told="FT OF R1 is not defined",decl="declaratives.\nu section.\n    use before reporting ft of r1.\ndp.\n    display \"use\".\nend declaratives.\n",body=g("d1"),**gcb)
def up3():
    one=D("d1","A1","")+D("d2","A2","")+D("d3","A3","")
    return one+F("ft","T1","s","sum n upon d1 d2 of r1 sum m upon d3")
row(46,"upon-several","UPON names several DETAILs, one with its report-name, before another SUM with UPON: SUM N UPON D1 D2 OF R1 SUM M UPON D3 OF R1 RESET ON FINAL",UP+ED,
    out="A1 0005\nA2 0005\nA3 0005\nC1 0310\nA3 0005\nC1 0610\nR2 0005\nT2 0005",ws="01 m pic 9(4) value 300.\n01 c pic 9 value 1.\n",
    r1=D("d1","A1","")+D("d2","A2","")+D("d3","A3","")+"01 type control footing c line plus 1.\n 02 column 1 pic x(2) value \"C1\".\n 02 column 4 pic 9(4) sum n upon d1 d2 of r1\n    sum m upon d3 of r1 reset on final.\n",
    r2=D("d2","R2")+F("ft","T2","s"),body=g("d1","d2 of r1","d3 of r1")+"    move 2 to c\n"+g("d3","d2 of r2"))
rows[-1]["prog"]=rows[-1]["prog"].replace("rd r1 control is final.","rd r1 controls are final c.")
row(47,"item-with-the-name","WORKING-STORAGE has an item D1 beside the DETAIL D1: GENERATE D1 OF R1 is that of the report",f"{MFG}, {Q}{ED}",
    out="77\nR1 0005\nT1 0005\nR2 0005\nT2 0005",ws="01 g1.\n 02 d1 pic 99 value 77.\n",body=g("d1 of r1","d2")+"    display d1 of g1\n",**b2)
row(48,"item-in-group-of-the-name","an item V in a group D1 of WORKING-STORAGE, and an item V without SUM in the DETAIL D1: V OF D1 is that of WORKING-STORAGE, as the other cannot be referenced",GE+ED,
    out="77\nT1 0005\nR2 0005\nT2 0005",ws="01 d1.\n 02 v pic 99 value 77.\n",body=g("r1","d2")+"    display v of d1\n",**b2)
row(49,"counter-and-item-alike","an item S in a group FT of WORKING-STORAGE, and a sum counter S in the group FT of a report: S OF FT can be both",f"{Q}, {GE}{ED}",
    told="S OF FT is ambiguous: it has 2 definitions",ws="01 ft.\n 02 s pic 99 value 77.\n",body=g("d1")+"    display s of ft\n",**b2)
row(50,"ibm-counter-and-item-alike","IBM: the same program: the group does not qualify a sum counter, so S OF FT is the item",f"{IBM}, p. 312",d="IBM",
    out="77\nR1 0005\nT1 0005\nR2 0005\nT2 0005",ws="01 ft.\n 02 s pic 99 value 77.\n",body=g("d1","d2")+"    display s of ft\n",**b2)
row(51,"ibm-counter-of-group","IBM: S OF FT, a sum counter with the name of its group",f"{IBM}, p. 312",d="IBM",told="S OF FT is not defined",ws="01 a pic 99.\n",body=g("d1")+"    move s of ft to a\n",**b2)
two=lambda q: D("d1","R1")+"01 fc type control footing c line plus 1.\n 02 column 1 pic x(2) value \"C1\".\n 02 s1 column 4 pic 9(4) sum n.\n"+F("ft","T1","s",f"sum s1 of {q}")
def with_c(): rows[-1]["prog"]=rows[-1]["prog"].replace("rd r1 control is final","rd r1 controls are final c")
row(52,"sum-of-counter","a total of a sum counter S1, which R2 has too: SUM S1 OF R1",UP+ED,out="R1 0005\nC1 0005\nR1 0005\nC1 0005\nT1 0010\nR2 0005\nT2 0005",ws="01 c pic 9 value 1.\n",
    r1=two("r1"),r2=D("d1","R2")+F("ft","T2","s1"),body=g("d1 of r1")+"    move 2 to c\n"+g("d1 of r1","d1 of r2")); with_c()
row(53,"sum-of-other-counter","SUM S1 OF R2 in R1",UP+ED,told="S1 OF R2 is not an item with SUM in the same report",ws="01 c pic 9 value 1.\n",r1=two("r2"),r2=D("d1","R2")+F("ft","T2","s1"),body=g("d1 of r1")); with_c()
row(54,"use-of-two-reports","a USE BEFORE REPORTING for FT OF R1 and one for D1 OF R2, the second report: each is performed for its own group",f"{US}{VC}; {Q}{ED}",graph="unknown",
    out="detail 2\ndetail 2\nfooting 1\nR1 0005\nT1 0005\nR2 0005\nR2 0005\nT2 0010",decl="declaratives.\nu section.\n    use before reporting ft of r1.\ndp.\n    display \"footing 1\".\nu2 section.\n    use before reporting d1 of r2.\nd2p.\n    display \"detail 2\".\nend declaratives.\n",body=g("d1 of r1","d1 of r2","d1 of r2"))
row(55,"use-of-other-report","USE BEFORE REPORTING FT OF R2, FT only in R1",f"{US}{VC}; {Q}{ED}",told="FT OF R2 is not defined",decl="declaratives.\nu section.\n    use before reporting ft of r2.\ndp.\n    display \"use\".\nend declaratives.\n",body=g("d1"),**b2)
row(56,"use-twice","two USE BEFORE REPORTING FT OF R1, and R2 has a group FT too",f"{US}{VC}",told="there are several declaratives for FT OF R1",
    decl="declaratives.\nu section.\n    use before reporting ft of r1.\ndp.\n    display \"use\".\nu2 section.\n    use before reporting ft of r1.\nd2p.\n    display \"use\".\nend declaratives.\n",body=g("d1 of r1"))
row(57,"use-of-counter","USE BEFORE REPORTING of a sum counter with its report-name",f"{US}{VC}",told="S OF R1 is not a group of a report",decl="declaratives.\nu section.\n    use before reporting s of r1.\ndp.\n    display \"use\".\nend declaratives.\n",body=g("d1 of r1"))
row(58,"counter-in-named-line","a sum counter below a named line in a group without a name: S OF LN, S OF LN OF R1 and S OF R1",f"{UP}, {GE}{ED}",out="05 05 05\nR1 0005\nT1 0005\nR2 0005\nT2 0005",
    ws="01 a pic 99.\n01 b pic 99.\n01 c pic 99.\n",r1=D("d1","R1")+"01 type control footing final.\n 02 line plus 1.\n  03 column 1 pic x(2) value \"T1\".\n  03 column 4 pic 9(4) source n.\n",
    r2=D("d2","R2")+F("f2","T2","s"),body=g("d1","d2")+"    move s of ln to a\n    move s of ln of r1 to b\n    move s of r1 to c\n    display a \" \" b \" \" c\n")
rows[-1]["prog"]=rows[-1]["prog"].replace(" 02 line plus 1.\n  03 column 1 pic x(2) value \"T1\".\n  03 column 4 pic 9(4) source n."," 02 ln line plus 1.\n  03 column 1 pic x(2) value \"T1\".\n  03 s column 4 pic 9(4) sum n.")
row(59,"item-without-sum","V OF D1, an item of the DETAIL without SUM",GE+ED,told="V OF D1 is not defined",body=g("d1")+"    display v of d1\n",**b2)
row(60,"counter-of-other-group","S OF D1, a sum counter with the name of a group which it is not in",f"{UP}, {GE}{ED}",told="S OF D1 is not defined",body=g("d1")+"    display s of d1\n",**b2)
row(61,"gnucobol-counter-of-group","GnuCOBOL: a total of a sum counter with the name of its group: SUM S1 OF FC",MEAS,d="GC",page=True,out="R1 0005\nR1 0005\nC1 0010\nT1 0010\nR2 0005\nT2 0005",
    ws="01 c pic 9 value 1.\n",r1=two("fc"),r2=gcb["r2"],body=g("d1","d1","d2")); with_c()
row(62,"gnucobol-counter-of-report","GnuCOBOL: a total of a sum counter with the report-name: SUM S1 OF R1",MEAS,d="GC",page=True,told="S1 OF R1 is not defined",ws="01 c pic 9 value 1.\n",r1=two("r1"),r2=gcb["r2"],body=g("d1")); with_c()
row(64,"contained-program","a contained program names the DETAIL of the program around it, and has a report with a DETAIL of that name itself: not of this program",f"{MFG}, HRLHLHPDF401{ED}",told="D1 OF R1 is not a report of this program",body=g("d1 of r1","d2")+"    call \"INNER\"\n",
    after="""identification division.
program-id. INNER.
environment division.
input-output section.
file-control.
    select h assign to "h.txt" organization line sequential.
data division.
file section.
fd h report is r3.
report section.
rd r3 control is final.
01 d1 type detail line plus 1.
 02 column 1 pic x(2) value "R3".
procedure division.
p.
    generate d1 of r1
    goback.
end program INNER.
end program M.
""",**b2)
row(65,"names-with-colons","the qualifier in front, with ::, for a group in USE and for a sum counter: USE BEFORE REPORTING R1::FT, S as R1::FT::S",f"{Q} (ED 9.0 ja)",graph="unknown",out="05\nR1 0005\nR2 0005\nT2 0005",ws="01 a pic 99.\n",
    decl="declaratives.\nu section.\n    use before reporting r1::ft.\ndp.\n    move r1::ft::s to a\n    display a\n    suppress printing.\nend declaratives.\n",body=g("d1 of r1","d1 of r2"))
row(66,"order-of-qualifiers","S OF R1 OF FT: the qualifiers go from the inner to the outer name",Q+ED,told="S OF R1 OF FT is not defined",body=g("d1")+"    display s of r1 of ft\n",**b2)
row(67,"gnucobol-counter-moved","GnuCOBOL: MOVE of a sum counter with the name of its group",MEAS,d="GC",page=True,told="not supported: S here, as cobc 3.2 has what was printed last in it",ws="01 a pic 99.\n",body=g("d1")+"    move s of ft to a\n",r2=gcb["r2"])
row(69,"generate-of-self","GENERATE D1 OF SELF: SELF is no report",MFG+ED,told="D1 OF SELF is not a report of this program",body=g("d1 of self"),**b2)
import rows2
rows2.add(row,base,D,F,g,rows,(MFG,UP,Q,US,GE,IBM,ISO,MEAS,ED,VC,b2,gcb,MFP))
for r in rows:
    if 70<=r['n']<=94: r['n']+=30
import rows3
rows3.add(row,base,D,F,g,rows,(MFG,UP,Q,US,GE,IBM,ISO,MEAS,ED,VC,b2,gcb,MFP))
rows.sort(key=lambda r:r["n"])
T="apps/cobaltite-cli/tests/table_cases.rs::table_cases"
if __name__=="__main__":
    how=sys.argv[1]
    for r in rows:
        ok=r["out"] is not None
        cite=r["src"].replace(ED,"").replace(VC,"").replace(" (ED 9.0 ja)","")
        cite="measured with cobc 3.2" if cite.startswith("measured") else cite
        text=f"=== report-{r['n']:03d} {r['name']}: {r['what']} ({cite})\n--- status {'0' if ok else 'stops'} dialect {r['d']} run yes compiled yes java {r.get('java','yes')} check yes graph {r['graph'] if ok else 'yes'}\n{('--- not yet (java) not supported in Java: S, an item with SUM, as a control: move it to an item of WORKING-STORAGE, and name that in CONTROL\n') if r.get('java') else ''}{r['prog']}--- out\n"+(r['out']+"\n" if ok else "--- told\n"+r['told']+"\n")
        if how=="cases": sys.stdout.write(text)
        elif how=="rows":
            exp="status 0, shown: "+r["out"].replace("\n"," / ") if ok else "refused before anything runs, told: "+r["told"]
            pass
            print("\t".join([f"REPORT-{r['n']:03d}",r["what"],exp,r["src"],"yes","yes",r.get("java","yes"),T,"ok" if ok else "refused","","yes","yes"]))
        else: open(os.path.join(sys.argv[2],f"r{r['n']:03d}-{r['d'].replace(':','')}.cbl"),"w").write(r["prog"])
