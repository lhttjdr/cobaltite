# every form of the clauses of a sequential file and of WRITE which the grammar of MF takes: check, lint, run
import subprocess,os,re,sys
B=os.path.expanduser('~/t/debug/cobaltite'); W=os.path.expanduser('~/t/probe'); os.makedirs(W,exist_ok=True); os.chdir(W)
open('r.toml','w').write("format = 1\nname = 'u'\nextends = ['MF']\nplatform = 'unix'\n")
def prog(assign='"o.dat"',sel='',fd='',rec='01 r pic x(4).',a='write r after 1',b='write r',head='',ws='',env=''):
    return f'''{head}
identification division.
program-id. t.
environment division.
{env}
input-output section.
file-control.
select f assign to {assign} {sel}.
data division.
file section.
fd f {fd}.
{rec}
working-storage section.
01 w pic x(20) value "o.dat".
01 g. 02 q pic x(20) value "o.dat".
01 n pic 9 value 2.
01 k pic 9(4) value 1.
01 s pic xx.
{ws}
procedure division.
open output f
move "AA" to r {a}
move "BB" to r {b}
close f
stop run.
'''
P=[]
def p(kind,label,**k): P.append((kind,label,prog(**k),k.pop('d','MF') if 'd' in k else 'MF'))
for x in ['display','keyboard','external display','dynamic display','display "o.dat"','display w','external "o.dat"','dynamic "o.dat"','external q of g','q of g','dynamic q of g','w "x.dat"','"o.dat" "x.dat"','reel "o.dat"','unit "o.dat"','multiple reel "o.dat"','reel file "o.dat"','disk file "o.dat"','disk file','file','disk "o.dat"','disk','external disk','dynamic disk','disk from w','disk from q of g','disk from nosuch','nosuch','external nosuch','printer','printer?','line advancing','line advancing "o.dat"','external printer','display "o.dat" "x.dat"','n','x"6f"','n"o.dat"','all "o"','spaces','""','" "','address of w','xml-stream','stream w']: p('ASSIGN',x,assign=x)
for x in ['reserve 2 areas','reserve no alternate area','padding character is "x"','record delimiter is standard-1','record delimiter is line-sequential','record delimiter is binary-sequential','access mode is sequential','access mode is random','access mode is dynamic','access sequential relative key is k','record key is r','alternate record key is r','file status is s','file status is s w','lock mode is exclusive','lock mode is automatic','lock mode is manual with lock on multiple records','sharing with no other','sharing with all other','sharing with read only','locking is exclusive','password is w','organization transaction','organization is record relative','organization binary relative','organization binary indexed record key r','sequential','record sequential','code-set is ascii','sort status is s','check validity is on','document type is "x"','organization is xml']: p('SELECT',x,sel=x)
for x in ['recording mode u','recording mode s','recording mode is fixed','block contains 10 records','block contains 2 to 40 characters','label records are standard','label records are omitted','label record is r','data record is r','data records are r nosuch','value of file-id is w','value of file-id is nosuch','value of file-id "o.dat"','value of label is "x"','code-set is ascii','code-set ascii for r','record contains 0 characters','record contains 4 characters','record contains 2 characters','record contains 9 characters','record contains 1 to 4','record contains 2 to 9','record contains 5 to 9','record contains 9 characters recording mode v','external is "nm"','external','global','is thread-local','static','volatile','recording mode f recording mode v','format is "x"','linage is n lines','report is nosuch','recording mode u record contains 4','recording mode s record contains 4','data format is standard','with data omitted']: p('FD',x,fd=x)
for x in ['01 r pic x(4). 01 r2 pic x(2).','01 r. 02 t occurs 1 to 4 depending on n pic x.','01 r pic n(2) usage national.','01 r. 02 z pointer. ','01 r pic x any length.','01 r. 02 a pic x occurs unbounded depending on n.','01 r. 02 o object reference.','77 r pic x(4).','01 r pic x(4) external.','01 r pic 1(8) usage bit.']: p('RECORD',x,rec=x)
for x in ['after tab','after formfeed','after positioning 2 lines','before positioning 2','after advancing n lines','after nosuch','after page end-of-page display "E" end-write','after 1 end-of-page display "E" end-write','after 1 invalid key display "I" end-write','before c01','after c02','after w','after 2.5','after -1','after 100000','before 0 lines','after advancing k','after csp','after zero','after 1 after 2']: p('PHRASE',x,a='write r '+x,env='configuration section.\nspecial-names. c01 is c01x.' if False else '')
for x in ['write r from w','write r from "BB"','write r from spaces','write r from nosuch','write r invalid key display "I" end-write','write r end-of-page display "E" end-write','write r retry 2 times','write r with no lock','write r key is w','write f','write file f','write q','write w','rewrite r','write r from function upper-case(w)']: p('PLAIN',x,b=x)
for x in ['noadv','adv','outdd','recmode"variable"','hostfd','fdclear','filetype"21"','filetype"4"','filetype"6"','callfh"x"','idxformat"4"','xopen','ans85','osvs','vsc2','ms','dg','acu','noans85','directives"nosuch"','dialect"mf"','dialect"osvs"','dialect"acu"','charset"ascii"','nchar"national"','writethru','sequential"record"','assign"external"','assign"dynamic"','assign-printer"x"','print-ext','flag"ans85"','nativefloatingpoint','rdw','hostcontzero','seqchk','printer']: p('SET',x,head='$set '+x)
D=[('IDENT',x,prog(),x) for x in ('MF:LEVEL-9','MF:LEVEL-10','MF:LEVEL-11','MF:COBOL-3.2','MF:OC-4.1','MF:NE-5.1','MF:SX-5.1','MF:VC-12.0')]
for kind,label,src,d in P+D:
    for f in os.listdir('.'):
        if f!='r.toml' and os.path.isfile(f): os.remove(f)
    open('p.cbl','w').write(src); a=['--dialect',d,'--rules','r.toml','--format','free','p.cbl']
    try: r=[subprocess.run([B,c,*a],capture_output=True,stdin=subprocess.DEVNULL,timeout=60) for c in ('check','lint','run')]
    except subprocess.TimeoutExpired: print(kind,label,'TIMEOUT'); continue
    t=[(x.stdout+x.stderr).decode('utf8','replace') for x in r]
    told=[len(re.findall(r'\[FIL003\]',x)) for x in t[:2]]
    files={f:open(f,'rb').read() for f in os.listdir('.') if f not in('r.toml','p.cbl') and os.path.isfile(f)}
    why=next((l.split('p.cbl:')[-1][:170] for l in t[2].splitlines() if 'only assumed' not in l),'') if r[2].returncode else ''
    mark='LOOK' if (told[0] and r[2].returncode) else 'same' if told[0] else 'silent'
    print(f'{kind}\t{label}\t{d}\tcheck {r[0].returncode} lint {r[1].returncode} told {told}\trun {r[2].returncode} {files if not r[2].returncode else ""}{why}\t{mark}')
