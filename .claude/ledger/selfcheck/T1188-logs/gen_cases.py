import re,subprocess,sys,os
L='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1188-programs.txt'
OUT='/home/demo/Workspaces/koopa-rs-t1188-java/apps/cobaltite-cli/tests/string_turn_cases.txt'
S='/home/demo/.cobaltite/scratch-moved/T1188/round2'
PAGE={'mf':('HRLHLHPDFC07 (ED 2.1 en)','HRLHLHPDFC0B (ED 2.1 en)'),
 'ibm':('Enterprise COBOL 6.4 Language Reference, p. 460','Enterprise COBOL 6.4 Language Reference, p. 468'),
 'iso':('X3.23-1985, VI-133','X3.23-1985, VI-138'),
 'gc':('as run','as run')}
DIALECT={'mf':'MF','ibm':'IBM','iso':'ISO:1985','gc':'GC'}
cases=[]  # id, text
blocks=open(L).read().split('=== ')[1:]
def rename(name):
    m=re.match(r'calls-(\d+)([a-z]?)-(\w+)$',name)
    n,x,d=m.groups()
    word={'':'','n':'national','p':'behind'}.get(x,x)
    return f'calls-{n}-'+(word+'-' if word else '')+d
bodies={}
for b in blocks:
    title,rest=b.split('\n',1)
    name,what=title.split(' ',1)
    new=rename(name); bodies[new]=(what,rest.rstrip('\n'))
    cases.append((new,what,rest.rstrip('\n')))
def iso(of):
    what,rest=bodies[of+'-ibm']
    what=what.rsplit(' (',1)[0]
    page=PAGE['iso'][1 if 'UNSTRING' in what else 0]
    cases.append((of+'-iso',f'{what} ({page})',rest.replace('dialect IBM','dialect ISO:1985')))
iso('calls-1720'); iso('calls-1723')
DATA="""identification division.
program-id. M.
data division.
working-storage section.
01 w pic x(6) value 'abcdef'.
01 a pic x(3) value '---'.
01 b pic x(4) value 'zz'.
01 k pic 9 value 0. 01 n pic 99 value 09.
01 ptr pic 99 value 1.
01 tb value 'pqpqpq'. 05 e pic x(2) occurs 3.
01 tcs value '0000'. 05 tc pic 99 occurs 2.
"""
def add(base,what,code,out,dialects,uns=False,data='',told=None,linkage='',using='',notyet=''):
    for d in dialects:
        text=f"--- status {'stops' if told else '0'} dialect {DIALECT[d]} compiled yes java {'stops' if notyet else 'yes'}\n{notyet}{DATA}{data}{linkage}procedure division{using}.\n{code}goback.\n--- out\n{out}"
        text=text.rstrip('\n') if out else text
        if told: text+=('\n' if out else '')+'--- told\n'+told
        cases.append((f'{base}-{d}',f'{what} ({PAGE[d][1 if uns else 0]})',text))
add('calls-1720-figurative','STRING: figurative constants fill a national target before the sender',
"""string space space space ne(k) delimited by size into nb on overflow display 'ov' end-string
if nb = spaces display 'eq' else display 'ne' end-if
""","ov\neq",['ibm'],data="01 nt. 05 ne pic n(2) occurs 3.\n01 nb pic n(2) value n'yy'.\n")
add('calls-1722-count','STRING and UNSTRING with POINTER 0: a function with a group whose number of occurrences is wrong',
"""move 0 to ptr
string function trim(o) delimited by size into a with pointer ptr
 on overflow display 'ov' end-string
unstring w delimited by function trim(o) into b with pointer ptr
 on overflow display 'ov' end-unstring
display '[' a '][' b '][' ptr ']'
""","ov\nov\n[---][zz  ][00]",['mf','ibm','gc'],data="01 o. 05 cnt pic 9 value 9. 05 oc pic x occurs 1 to 4 depending on cnt.\n")
add('calls-1724-short','UNSTRING of a function which gives fewer characters than its argument has, with a POINTER behind them: TALLYING IN',
"""move 4 to ptr
unstring function trim(b) delimited by ',' into a with pointer ptr tallying in tc(k)
 on overflow display 'ov' end-unstring
display '[' a '][' tcs '][' ptr ']'
""","ov\n[---][0000][04]",['mf','ibm','gc'],uns=True)
add('calls-1724-full','the same with a counter which holds more than its picture',
"""move 4 to ptr move 200 to full
unstring function trim(b) delimited by ',' into a with pointer ptr tallying in ctr
 on overflow display 'ov' end-unstring
if full = 200 display 'same' else display 'other' end-if
display '[' a '][' ptr ']'
""","ov\nsame\n[---][04]",['mf','gc'],uns=True,data="01 full pic 9(4) comp-5. 01 ctr redefines full pic 99 comp-5.\n")
add('calls-1727-l','STRING finds its target also with POINTER 0: a part',
"""display 'in'
move 0 to ptr
string e(k) delimited by size into a(n:1) with pointer ptr
display 'on'
""","in",['mf','ibm','gc'],told='not within its 3 characters')
add('calls-1727-m','STRING finds its target also with POINTER 0: an item without an address',
"""if k = 5 set address of l to address of tcs end-if
display 'in'
move 0 to ptr
string e(k) delimited by size into l with pointer ptr
display 'on'
""","in",['mf','ibm','gc'],told='L is used, but it has no address',linkage="linkage section.\n01 l pic x(4).\n")
add('calls-1727-n','STRING finds its target also with POINTER 0: a parameter which the program was called without; the sender is there',
"""display 'in'
move 1 to k move 0 to ptr
string e(k) delimited by size into l with pointer ptr
display 'on'
""","in",['mf','ibm','gc'],told='L is used, but the program was called without it',linkage="linkage section.\n01 l pic x(4).\n",using=' using l')
for d in ['mf','ibm','gc']:
    cases.append((f'calls-1727-o-{d}',f'the same from a program within it, where the parameter is GLOBAL ({PAGE[d][0]})',f"""--- status stops dialect {DIALECT[d]} compiled yes java yes
identification division.
program-id. M.
data division.
linkage section.
01 l global pic x(4).
procedure division using l.
display 'in'
call 'C'
display 'on'
goback.
identification division.
program-id. C.
data division.
working-storage section.
01 k pic 9 value 1.
01 ptr pic 99 value 0.
01 tb value 'pqpqpq'. 05 e pic x(2) occurs 3.
procedure division.
string e(k) delimited by size into l with pointer ptr
goback.
end program C.
end program M.
--- out
in
--- told
L is used, but the program was called without it"""))
add('calls-1727-p','STRING: a function as item and one as delimiter, neither of which can be evaluated: the delimiter comes first',
"""display 'in'
string function trim(e(k)) delimited by function trim(e(k + 7)) into a with pointer ptr
display 'on'
""","in",['mf','ibm'],told='a subscript of E is 7')
UNKNOWN="01 p usage pointer. 01 sz pic x(4) comp-5 value 10. 01 fl pic x(4) comp-5 value 0.\n"
GIVE="""call 'CBL_ALLOC_MEM' using p by value sz by value fl
set address of l to p
move l to b
"""
STOPS='--- not yet (java) B is used, but what is in it is not known\n'
add('calls-1730-function','STRING with POINTER 0: a function of an item whose characters are not known',GIVE+"""move 0 to ptr
string function trim(b) delimited by size into a with pointer ptr
display '[' a ']'
""","[---]",['mf'],data=UNKNOWN,linkage="linkage section.\n01 l pic x(4).\n",notyet=STOPS)
add('calls-1730-delimited','STRING: an item whose characters are not known, up to a delimiter, behind an overflow',GIVE+"""string w delimited by size b delimited by ',' into a
display '[' a ']'
""","[abc]",['mf'],data=UNKNOWN,linkage="linkage section.\n01 l pic x(4).\n",notyet=STOPS)
add('calls-1729-part','STRING into a part with a start which only the run knows',
"""move 2 to n move 1 to k
string e(k) 'Z' delimited by size into buf(n:4) with pointer ptr
 on overflow display 'ov' not on overflow display 'no' end-string
display buf ' ' ptr
string w delimited by 'c' e(k) e(k) delimited by size into buf(n:4)
 on overflow display 'ov' not on overflow display 'no' end-string
display buf
""","no\n-pqZ---- 04\nov\n-abpq---",['mf','ibm','gc'],data="01 buf pic x(8) value '--------'.\n")
add('calls-1729-group','STRING into a group with a number',
"""move spaces to g move 1 to k
string '12' '34' e(k) delimited by size into g with pointer ptr
 on overflow display 'ov' not on overflow display 'no' end-string
display gn '|' gt '|' ptr
move spaces to g
string '12' '34' w e(k) delimited by size into g
 on overflow display 'ov' not on overflow display 'no' end-string
display gn '|' gt
""","no\n1234|pq |07\nov\n1234|abc",['ibm','gc'],data="01 g. 05 gn pic 9(4). 05 gt pic x(3).\n")
add('calls-1729-national','STRING into a national item',
"""move n'xyzw' to na move n'pq' to ne(1) move 1 to k
string n'a' ne(k) delimited by size into na with pointer ptr
 on overflow display 'ov' not on overflow display 'no' end-string
if na = n'apqw' display 'eq' ptr else display 'ne' ptr end-if
string n'ab' ne(k) ne(k) delimited by size into na
 on overflow display 'ov' not on overflow display 'no' end-string
if na = n'abpq' display 'eq' else display 'ne' end-if
""","no\neq04\nov\neq",['ibm'],data="01 na pic n(4). 01 nt. 05 ne pic n(2) occurs 3.\n")
add('calls-1729-functions','functions and TALLYING IN with a POINTER in the text',
"""move 1 to k move 'abpqcd' to w
unstring w delimited by function trim(e(k)) into a b with pointer ptr tallying in tc(k)
 on overflow display 'ov' not on overflow display 'all' end-unstring
display '[' a '][' b '][' tcs '][' ptr ']'
move 1 to ptr
string function trim(e(k)) function trim(e(k)) delimited by size into a with pointer ptr
 on overflow display 'ov' not on overflow display 'no' end-string
display '[' a '][' ptr ']'
""","all\n[ab ][cd  ][0200][07]\nov\n[pqp][04]",['mf','ibm','gc'],uns=True)
add('calls-1720-beyond','STRING: a part of an item in LINKAGE which is longer than the item fills the target before the sender',
"""set address of l to address of w
move 6 to n
string l(1:n) e(k) delimited by size into a on overflow display 'ov' end-string
display '[' a ']'
""","ov\n[abc]",['mf'],linkage="linkage section.\n01 l pic x(2).\n")
cases.sort(key=lambda c:[int(x) if x.isdigit() else x for x in c[0].split('-')[1:2]])
open(OUT,'w').write('\n'.join(f'=== {i} {w}\n{t.rstrip(chr(10))}' for i,w,t in cases)+'\n')
# run each with the build of main, which this change does not touch
C='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
bad=0
open(S+'/unix.toml','w').write("format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n")
if 'run' in sys.argv:
  for i,w,t in cases:
    facts,rest=t.split('\n',1); rest=rest.split('\n',1)[1] if rest.startswith('--- not yet') else rest; d=facts.split('dialect ')[1].split()[0]
    src,out=rest.split('--- out\n') if '--- out\n' in rest else (rest.split('--- out')[0],'')
    out,_,told=out.partition('--- told\n'); out=out.rstrip('\n'); told=told.strip()
    open(S+'/m.cbl','w').write(src)
    r=subprocess.run([C,'run','--format','FREE','--dialect',d]+(['--rules',S+'/unix.toml'] if d=='MF' else [])+[S+'/m.cbl'],capture_output=True,text=True,cwd=S)
    ok=r.stdout.rstrip('\n')==out and (r.returncode!=0)==('status stops' in facts) and told in r.stderr
    if not ok: bad+=1; print('BAD',i,r.returncode,repr(r.stdout),r.stderr[-400:])
print(len(cases),'cases, wrong with run:',bad)
