# The rows of T1385: the programs, and what the steps of the page (HRLHLHPDFB01; SC27-8713-03, p. 420 to 423) give for them.
R='/home/demo/Workspaces/koopa-rs-t1385/'
class V: pass
def perform(loops,body,after=False):
    "loops: (name, from, by, until), as functions of the values v; the steps of the page"
    for n,f,b,u in loops: v[n]=f()
    def reset(i):
        for n,f,b,u in loops[i+1:]: v[n]=f()
    last=len(loops)-1
    if after:
        while True:
            body(); i=last
            while i>=0 and loops[i][3](): i-=1
            if i<0: return
            v[loops[i][0]]+=loops[i][2](); reset(i)
    i=0
    while True:
        if loops[i][3]():
            if i==0: return
            i-=1; v[loops[i][0]]+=loops[i][2](); reset(i); continue
        if i<last: i+=1; continue
        body(); v[loops[i][0]]+=loops[i][2]()
v={}; out=[]
def start(): v.clear(); v.update(I=0,J=0,K=0,M=1,O=1); out.clear()
def show(names,sep=' '): out.append(''.join(str(v[n]) for n in names)+sep)
HEAD='''IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 I PIC 9 VALUE 0.
01 J PIC 9 VALUE 0.
01 K PIC 9 VALUE 0.
01 M PIC 9 VALUE 1.
01 O PIC 9 VALUE 1.
01 S PIC 9 VALUE 2.
01 C PIC 9(3) VALUE 0.
01 T.
   05 E PIC 9 OCCURS 3 VALUE 2.
   05 F PIC 9 OCCURS 9 INDEXED BY X.
PROCEDURE DIVISION.
'''
def D(*n): return '\n'.join(f'DISPLAY {x} WITH NO ADVANCING' for x in n)
GUARD='ADD 1 TO C\nIF C > 200 DISPLAY "NO END" STOP RUN END-IF\n'
END='END PROGRAM M.'
I3=lambda: v['I']>2
rows=[]
def row(id,title,page,dialect,src,o): rows.append((id,title,page,dialect,src,o.rstrip()))
def two(id,dialect,page):
    start(); src=HEAD; two=lambda:show('IJ')
    for f,ff in [('M + 1',lambda:v['M']+1),('E(S) - 1',lambda:1),('I + 1',lambda:v['I']+1)]:
        for b,bb in [('',lambda:1),(' BY 2',lambda:2),(' BY O + 1',lambda:v['O']+1),(' BY E(S)',lambda:2),(' BY E(S) + O',lambda:3)]:
            src+=f'PERFORM P VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM {f}{b} UNTIL J > 4\n{D("I","J",chr(34)+"/"+chr(34))}\n'
            perform([('I',lambda:1,lambda:1,I3),('J',ff,bb,lambda:v['J']>4)],two); show('IJ','/')
    src+=f'STOP RUN.\nP.\n{GUARD}{D("I","J",chr(34)+" "+chr(34))}.\n{END}\n'
    row(id,'the FROM of AFTER is a sum: the item takes the step of its own BY, left out, a literal, a sum, an element and a sum with one',page,dialect,src,''.join(out))
def three(id,dialect,page):
    start(); src=HEAD; body=lambda:show('IJK')
    b=lambda:v['O']+1
    for after,rel,(a1,a2,a3) in [(False,'>',(4,3,6)),(True,'>=',(4,3,6))]:
        c=lambda n,l:(lambda:v[n]>=l) if after else (lambda:v[n]>l)
        src+=f'PERFORM P {"WITH TEST AFTER " if after else ""}VARYING I FROM M + 1 BY O + 1 UNTIL I {rel} {a1}\nAFTER J FROM M + O BY O + 1 UNTIL J {rel} {a2}\nAFTER K FROM J + 1 BY O + 2 UNTIL K {rel} {a3}\n{D("I","J","K",chr(34)+"/"+chr(34))}\n'
        perform([('I',lambda:v['M']+1,b,c('I',a1)),('J',lambda:v['M']+v['O'],b,c('J',a2)),('K',lambda:v['J']+1,lambda:v['O']+2,c('K',a3))],body,after); show('IJK','/')
    src+=f'STOP RUN.\nP.\n{GUARD}{D("I","J","K",chr(34)+" "+chr(34))}.\n{END}\n'
    row(id,'AFTER twice with sums in FROM and BY, with the test before and after',page,dialect,src,''.join(out))
MF='ours: no page has an expression in FROM or BY; the steps are those of HRLHLHPDFB01 (ED 2.1 en)'; IBM='ours: no page has an expression in FROM or BY; the steps are those of Enterprise COBOL Language Reference 6.4, pp. 420 to 423'
two('CTL-365','MF',MF); three('CTL-366','MF',MF)
# in-line: items of the loop alone, an index-name, downwards, a function, and items of FROM and BY which the statements change
start(); src=HEAD.replace('01 J PIC 9 VALUE 0.','01 J PIC S9 VALUE 0.')
src=src.replace('PROCEDURE DIVISION.\n','').rstrip()+'\n01 N PIC 9 VALUE 0.\n01 L PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n'
def loop(names,cond_i,after,body,sep='/'):
    global src
    src+=f'PERFORM VARYING {cond_i} AFTER {after}\n{GUARD}{body}\nEND-PERFORM\nDISPLAY "/" WITH NO ADVANCING\n'
sp='" "'
loop(0,'N FROM 1 BY 1 UNTIL N > 2','L FROM N + 1 BY N + 1 UNTIL L > 6',D('N','L',sp))
perform([('N',lambda:1,lambda:1,lambda:v['N']>2),('L',lambda:v['N']+1,lambda:v['N']+1,lambda:v['L']>6)],lambda:show('NL')); out.append('/')
loop(0,'I FROM 1 BY 1 UNTIL I > 2','X FROM M + 1 BY O + 1 UNTIL X > 5','SET K TO X\n'+D('I','K',sp))
perform([('I',lambda:1,lambda:1,I3),('K',lambda:2,lambda:2,lambda:v['K']>5)],lambda:show('IK')); out.append('/')
loop(0,'I FROM 1 BY 1 UNTIL I > 2','J FROM M + 3 BY O - 2 UNTIL J < 1','MOVE J TO K\n'+D('I','K',sp))
perform([('I',lambda:1,lambda:1,I3),('J',lambda:4,lambda:-1,lambda:v['J']<1)],lambda:show('IJ')); out.append('/')
loop(0,'I FROM 1 BY 1 UNTIL I > 2','K FROM FUNCTION MAX(M 0) + 1 BY FUNCTION MAX(O 2) UNTIL K > 5',D('I','K',sp))
perform([('I',lambda:1,lambda:1,I3),('K',lambda:2,lambda:2,lambda:v['K']>5)],lambda:show('IK')); out.append('/')
loop(0,'I FROM 1 BY 1 UNTIL I > 2','K FROM M + 1 BY O + 1 UNTIL K > 8',D('I','K',sp)+'\nADD 1 TO M\nADD 1 TO O')
def ch(): show('IK'); v['M']+=1; v['O']+=1
perform([('I',lambda:1,lambda:1,I3),('K',lambda:v['M']+1,lambda:v['O']+1,lambda:v['K']>8)],ch); out.append('/')
src+='STOP RUN.\n'+END+'\n'
row('CTL-367','in line, AFTER with sums in FROM and BY: items of the loop alone, an index, downwards, a function, and items which the statements change',MF,'MF',src,''.join(out))
two('CTL-368','IBM',IBM); three('CTL-369','IBM',IBM)
# RETURN-CODE and an element as the item
start(); src=HEAD+f'PERFORM P VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER RETURN-CODE FROM M + 1 BY O + 1 UNTIL RETURN-CODE > 5\nMOVE 0 TO RETURN-CODE\nDISPLAY "/" WITH NO ADVANCING\nPERFORM Q VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER E(S) FROM M + 1 BY O + 1 UNTIL E(S) > 5\nDISPLAY "/" WITH NO ADVANCING\nSTOP RUN.\nP.\n{GUARD}MOVE RETURN-CODE TO K\n{D("I","K",sp)}.\nQ.\n{GUARD}{D("I","E(2)",sp)}.\n{END}\n'
for _ in 0,1:
    perform([('I',lambda:1,lambda:1,I3),('K',lambda:2,lambda:2,lambda:v['K']>5)],lambda:show('IK'))
    out.append('/')
row('CTL-370','AFTER RETURN-CODE and AFTER an element, with sums in FROM and BY',MF,'MF',src,''.join(out))
# BY below zero, the item going down, with the test before and after
start(); src=HEAD.replace('01 J PIC 9 VALUE 0.','01 J PIC S9 VALUE 0.').replace('PROCEDURE DIVISION.\n','01 G.\n   05 H PIC S9 OCCURS 2 VALUE -1.\nPROCEDURE DIVISION.\n')
for after in (False,True):
    for b,bb in [('-1',-1),('- O',-1),('O - 2',-1),('H(S)',-1),('FUNCTION MIN(O -2)',-2)]:
        rel,l=('<=' if after else '<'),2
        src+=f'PERFORM P {"WITH TEST AFTER " if after else ""}VARYING I FROM 1 BY 1 UNTIL I {">=" if after else ">"} 2 AFTER J FROM M + 3 BY {b} UNTIL J {rel} {l}\nDISPLAY "/" WITH NO ADVANCING\n'
        perform([('I',lambda:1,lambda:1,(lambda:v['I']>=2) if after else I3),('J',lambda:4,lambda bb=bb:bb,(lambda:v['J']<=2) if after else (lambda:v['J']<2))],lambda:show('IJ'),after); out.append('/')
src+=f'STOP RUN.\nP.\n{GUARD}MOVE J TO K\n{D("I","K",sp)}.\n{END}\n'
row('CTL-371','AFTER with a sum in FROM and a BY below zero: a literal, a sign, a sum, an element and a function',MF,'MF',src,''.join(out))
# packed and binary items
start(); src=HEAD.replace('01 J PIC 9 VALUE 0.','01 J PIC S9(3) COMP-3 VALUE 0.').replace('01 K PIC 9 VALUE 0.','01 K PIC S9(3) COMP-5 VALUE 0.\n01 L PIC -99.')
for after in (False,True):
    for n in 'JK':
        src+=f'PERFORM {n}-P {"WITH TEST AFTER " if after else ""}VARYING I FROM 1 BY 1 UNTIL I {">=" if after else ">"} 2 AFTER {n} FROM M - 4 BY O + 2 UNTIL {n} {">=" if after else ">"} M + 2\nDISPLAY "/" WITH NO ADVANCING\n'
        perform([('I',lambda:1,lambda:1,(lambda:v['I']>=2) if after else I3),(n,lambda:-3,lambda:3,(lambda:v[n]>=3) if after else (lambda:v[n]>3))],lambda:out.append(f"{v['I']}{'-' if v[n]<0 else ' '}{abs(v[n]):02d} "),after); out.append('/')
src+='STOP RUN.\n'+''.join(f'{n}-P.\n{GUARD}MOVE {n} TO L\n{D("I","L",sp)}.\n' for n in 'JK')+END+'\n'
row('CTL-372','AFTER with a sum in FROM for a COMP-3 and a COMP-5 item, from below zero to a limit which is a sum',MF,'MF',src,''.join(out))
if __name__=='__main__':
    import re
    c=R+'apps/cobaltite-cli/tests/control_cases.txt'; t=R+'design/cases/control-flow.tsv'
    a=open(c,encoding='utf8',newline='').read(); b=open(t,encoding='utf8',newline='').read()
    assert '\r' not in a and '\r' not in b
    a=re.split(r'(?m)^=== CTL-365 ',a)[0]; b=re.split(r'(?m)^CTL-365\t',b)[0]
    assert a.endswith('\n') and b.endswith('\n')
    for id,title,page,d,src,o in rows:
        a+=f'=== {id} {title} ({page})\n--- status 0 dialect {d} run yes compiled yes java yes\n{src}--- out\n{o}\n'
        b+='\t'.join([id,title,f'status 0, shown: {o}',page,'yes','yes','yes','apps/cobaltite-cli/tests/control_cases.rs::control_cases','ok'])+'\n'
        print(id,o)
    open(c,'w',encoding='utf8',newline='').write(a); open(t,'w',encoding='utf8',newline='').write(b)
