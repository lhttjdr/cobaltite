# The sweep of T1328 S1: every way to take an address x every record on or beside a parameter x IBM method, IBM program (control), MF method BY VALUE and BY REFERENCE.
import os,json
H=os.path.dirname(os.path.abspath(__file__))+"/trial/"
N="pic s9(9) binary"
LAY={ # data, using, returning, targets
 "P":(["a"],"a",None,["a"]),
 "PB":(["a","b"],"a",None,["a","b"]),
 "PR":(["a","b"],"b",None,["a","b"]),
 "PD":(["a","b","d"],"b",None,["a","b","d"]),
 "L":(["a","l","m:l"],"a",None,["l","m"]),
 "RT":(["a","r","s:r"],"a","r",["r","s"]),
}
ACTS="set one nullset never read setq ref refset val alloc free".split()
def act(k,x):
    s=f"set address of {x} to address of w"
    return {"set":s,"one":f"if f = 1 {s} end-if","nullset":f"if address of {x} = null {s} end-if","never":f"if f = 9 {s} end-if",
     "read":f'if address of {x} = null display "null" else display "addr" end-if',
     "setq":f"set q to address of {x}\nset address of k to q\nadd 1 to k",
     "ref":f'call "T" using by reference address of {x}',"refset":f'call "TS" using by reference address of {x}',"val":f'call "TV" using by value address of {x}',
     "alloc":f"allocate {x}\nmove 3 to {x}","free":f"set q to address of {x}\nfree q"}[k]
SETS=("set","one","nullset","never","alloc")
def body(lay,k,x):
    d,u,r,_=LAY[lay]
    b=[f'display "in " {u}',act(k,x)]
    if lay not in("L","RT"): b.append(f'display "P " {u}')
    elif k in("set","alloc"): b.append(f'display "X " {x}')
    if k in("set","alloc") and x!=u and lay not in("L","RT"): b.append(f'display "X " {x}')
    b.append('display "Z " z " W " w')
    if r and not (k in SETS+("refset",) ): b.append(f"move 1 to {r}")
    return "\n".join(b)
def link(lay):
    o=[]
    for i in LAY[lay][0]:
        n,_,red=i.partition(":")
        if not red and n in"bd": red="a"
        o.append(f"01 {n} {'redefines '+red+' ' if red else ''}{N}.")
    return "\n".join(o+[f"01 f {N}.",f"01 k {N}."])
T=lambda n,h,b:f'identification division.\nprogram-id. "{n}".\ndata division.\nworking-storage section.\n01 t1 {N} value 42.\nlinkage section.\n01 p usage pointer.\n01 l {N}.\nprocedure division using {h}p.\n{b}\ngoback.\nend program "{n}".\n'
ADD="set address of l to p\nadd 1 to l"
def callee(k): return {"ref":T("T","",ADD),"refset":T("TS","","set p to address of t1"),"val":T("TV","by value ",ADD)}.get(k,"")
def fmt(t): return "".join(("      "+l if l.startswith("$") else "       "+l)+"\n" for l in t.strip("\n").split("\n"))
own=f"local-storage section.\n01 z {N} value 55.\n01 w {N} value 42.\n01 q usage pointer.\nlinkage section.\n"
def prog(kind,lay,k,x):
    d,u,r,_=LAY[lay]; core="data division.\n"+own+link(lay)+"\n"
    byv=kind!="R"; v="by value " if byv else ""
    head=f"procedure division using {v}{u} f"+(f" returning {r}" if r else "")+".\n"+body(lay,k,x)+"\ngoback.\n"
    rr=" returning g" if r else ""
    vv=f"01 v {N} value 7.\n01 f {N} value 1.\n01 g {N} value 0.\n"
    if kind=="Q": call=f'call "S" using {v}v f'+rr
    else: call=f'invoke o "m1" using {v}v f'+rr
    main=f'{call}\ndisplay "V " v\nmove 8 to v\nmove 2 to f\n{call}\ndisplay "V " v\n'
    if kind=="Q":
        s=f'identification division.\nprogram-id. "M" recursive.\ndata division.\nworking-storage section.\n{vv}procedure division.\n{main}goback.\nend program "M".\nidentification division.\nprogram-id. "S".\n{core}{head}end program "S".\n'
    elif kind=="I":
        s=f'identification division.\nprogram-id. "M" recursive.\nenvironment division.\nconfiguration section.\nrepository.\nclass K is "K".\ndata division.\nworking-storage section.\n01 o usage object reference K.\n{vv}procedure division.\ninvoke K new returning o\n{main}goback.\nend program "M".\nidentification division.\nclass-id. K inherits Base.\nenvironment division.\nconfiguration section.\nrepository.\nclass Base is "java.lang.Object"\nclass K is "K".\nidentification division.\nobject.\nprocedure division.\nidentification division.\nmethod-id. "m1".\n{core}{head}end method "m1".\nend object.\nend class K.\n'
    else:
        s=f'$set ooctrl(+w)\nidentification division.\nprogram-id. M.\nenvironment division.\nconfiguration section.\nclass-control.\n K is class "K".\ndata division.\nworking-storage section.\n01 o object reference.\n{vv}procedure division.\ninvoke K "new" returning o\n{main}goback.\nend program M.\nidentification division.\nclass-id. K inherits from Base.\nenvironment division.\nconfiguration section.\nclass-control.\n K is class "K"\n Base is class "base".\nidentification division.\nobject.\nprocedure division.\nidentification division.\nmethod-id. "m1".\n{core}{head}end method "m1".\nend object.\nend class K.\n'
    return fmt(s+callee(k))
def model(lay,k,x):
    """What the rule says for an IBM method: the lines, or None where it is another rule's (L, RT, FREE)."""
    d,u,r,_=LAY[lay]
    if lay in("L","RT") or k=="free": return None
    o=[]
    for f,v in((1,7),(2,8)):
        o.append(f"in {v}")
        a={"set":42,"one":42 if f==1 else v,"nullset":v,"never":v,"read":v,"setq":v+1,"ref":v+1,"refset":42,"val":v+1,"alloc":3}[k]
        if k=="read": o.append("addr")
        o.append(f"P {a}")
        if k in("set","alloc") and x!=u: o.append(f"X {a}")
        o+= ["Z 55 W 42",f"V {v}"]
    return o
L=[];M={}
for lay in LAY:
    for x in LAY[lay][3]:
        for k in ACTS:
            for kind in "IQVR":
                n=f"{kind}_{lay}_{x}_{k}"; open(H+"p/"+n+".cbl","w").write(prog(kind,lay,k,x)); L.append(n+"\t"+("IBM" if kind in"IQ" else "MF"))
            M[f"{lay}_{x}_{k}"]=model(lay,k,x)
open(H+"list.tsv","w").write("\n".join(L)+"\n"); json.dump(M,open(H+"../model.json","w")); print(len(L))
