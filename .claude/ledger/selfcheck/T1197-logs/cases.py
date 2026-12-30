import sys,re,os,subprocess,json
S=os.path.expanduser('~/.cobaltite/scratch-moved/T1197'); C=os.environ.get('TRY_COBALTITE','/home/demo/Workspaces/koopa-rs/target/debug/cobaltite')
two='01 G.\n 02 A pic x(5).\n 02 filler pic x(75).\n 02 B pic x(5).'
g=lambda a,gap,b:f'01 G.\n 02 A pic {a}.\n 02 filler pic x({gap}).\n 02 B pic {b}.'
ab='01 A pic x(5).\n01 B pic x(5).'
scr=lambda a='',b='',pa='x(5)',pb='x(5)',w='to':f'01 S.\n 02 line 1 column 1 pic {pa} {w} A {a}.\n 02 line 2 column 1 pic {pb} {w} B {b}.'
# frame: (working storage, screen section, statement, items, has cursor)
F={
'X':('01 X pic x(5).','','accept X at 0101',['X']),'Xv':('01 X pic x(5) value "vwxyz".','','accept X at 0101',['X']),
'Xvn':('01 X pic x(5) value "vwxyz".','','accept X at 0101',['X']),
'Xp':('01 X pic x(5).','','accept X at 0101 with prompt "."',['X']),'Xpc':('01 X pic x(5).','','accept X at 0101 with prompt',['X']),
'Xps':('01 X pic x(5).','','accept X at 0101 with prompt "." secure',['X']),
'Xfull':('01 X pic x(5).','','accept X at 0101 with full',['X']),'Xreq':('01 X pic x(5).','','accept X at 0101 with required',['X']),
'N':('01 X pic 9(5) value 0.','','accept X at 0101',['X']),'V':('01 X pic 9(3)v99 value 0.\n01 Y redefines X pic x(5).','','accept X at 0101',['X:']),
'E':('01 X pic zz9.99.','','move 0 to X accept X at 0101',['X']),'Ev':('01 X pic zz9.99.','','move 12.34 to X accept X at 0101',['X']),
'E0':('01 X pic zzz.99.','','move 0 to X accept X at 0101',['X']),'Z':('01 X pic zz9.','','move 0 to X accept X at 0101',['X']),
'Efull':('01 X pic zz9.99.','','move 0 to X accept X at 0101 with full',['X']),'Zfull':('01 X pic zz9.','','move 0 to X accept X at 0101 with full',['X']),
'Ereq':('01 X pic zz9.99.','','move 0 to X accept X at 0101 with required',['X']),
'T':(two,'','accept G at 0101',['A','B']),'Tp':(two,'','accept G at 0101 with prompt "."',['A','B']),
'Treq':(two,'','accept G at 0101 with required',['A','B']),'Tbreq':(two,'','accept G at 0101 with required',['A','B']),'Tfull':(two,'','accept G at 0101 with full',['A','B']),
'Tside':(g('x(5)',114,'x(5)'),'','accept G at 0101',['A','B']),'Tgap':(g('x(5)',315,'x(5)'),'','accept G at 0101',['A','B']),
'Tthree':('01 G.\n 02 A pic x(5).\n 02 filler pic x(114).\n 02 B pic x(5).\n 02 filler pic x(36).\n 02 D pic x(5).','','accept G at 0101',['A','B','D']),
'Te':(g('x(6)',74,'zz9.99'),'','move 12.34 to B accept G at 0101',['A','B']),'Tes':(g('x(8)',72,'zz9.99-'),'','move -12.34 to B accept G at 0101',['A','B']),
'Z2':(g('zz9',77,'x(5)'),'','move 12 to A accept G at 0101',['A','B']),
'Tn':(g('9(4)',76,'x(3)'),'','move 0 to A move "pqr" to B accept G at 0101',['A','B']),'Tq':(g('x(5)',75,'x(2)'),'','move "pq" to B accept G at 0101',['A','B']),
'M':('01 X pic x(170).','','accept X at 0101',['M']),'Mx':('01 X pic x(170) value all "x".','','accept X at 0101',['M']),
'S':(ab,scr(),'display S accept S',['A','B']),'Sn':(ab,scr(),'display S accept S',['A','B']),
'S1':('01 A pic x.\n01 B pic x.',scr(pa='x',pb='x'),'display S accept S',['A','B']),'Sauto':(ab,scr('auto','auto'),'display S accept S',['A','B']),
'Ssec':(ab,scr('secure'),'display S accept S',['A','B']),'Snum':('01 A pic 9(5) value 0.\n01 B pic x(5).',scr(pa='9(5)'),'display S accept S',['A','B']),
'Sv':('01 A pic x(5).\n01 B pic x(5) value "pqrs".',scr(w='using'),'display S accept S',['A','B']),
'Svn':('01 A pic x(5).\n01 B pic x(5) value "pq".',scr(w='using'),'display S accept S',['A','B']),
'Sn3':(ab+'\n01 D pic x(5).',scr()+'\n 02 line 3 column 1 pic x(5) to D.','display S accept S',['A','B','D']),
'Sone':('01 A pic x(5).','01 S.\n 02 line 1 column 1 pic x(5) to A.','display S accept S',['A']),
'Xms':('01 X pic x(5) value space.','','accept X at 0101 with update',['X']),
'Snopr':(ab+'\n01 K pic x(20) value "NO PROMPT".','01 S.\n 02 line 1 column 1 pic x(5) to A control K.\n 02 line 2 column 1 pic x(5) to B.','display S accept S',['A','B']),
'Tocc':('01 G.\n 02 filler occurs 3.\n  03 T pic x(5).\n  03 filler pic x(75).','','accept G at 0101',['T1!T(1)','T2!T(2)','T3!T(3)']),
'Tred':('01 R pic x(85).\n01 G redefines R.\n 02 A pic x(5).\n 02 filler pic x(75).\n 02 B pic x(5).','','accept G at 0101',['A','B']),
'Xref':('01 X pic x(5) value "-".','','accept X(2:3) at 0101',['X']),
'Tjust':('01 G.\n 02 A pic x(5) just.\n 02 filler pic x(75).\n 02 B pic x(5).','','accept G at 0101',['A','B']),
'Esgn':('01 X pic zz9.99-.','','move -12.34 to X accept X at 0101',['X']),
'Tz2':(g('x(5)',75,'zz9'),'','move 12 to B accept G at 0101',['A','B']),
'M75':('01 X pic x(10) value "vwxyzvwxyz".','','accept X at 0176',['X']),
'Sreq':(ab,scr('required','required'),'display S accept S',['A','B']),
'Link':('01 X pic x(5).','','call "u" using X',['X']),
'SM':('01 A pic x(170).\n01 B pic x(5).','01 S.\n 02 line 1 column 1 pic x(170) to A.\n 02 line 5 column 1 pic x(5) to B.','display S accept S',['A1!A(1:5)','A80!A(80:1)','A81!A(81:5)','A101!A(101:5)','B']),
'SMx':('01 A pic x(170).\n01 B pic x(5).','01 S.\n 02 line 1 column 1 pic x(170) using A.\n 02 line 5 column 1 pic x(5) to B.','move all "x" to A(1:100) display S accept S',['A1!A(1:5)','A80!A(80:1)','A81!A(81:5)','A101!A(101:5)','B']),
'SM1':('01 A pic x(170).','01 S.\n 02 line 1 column 1 pic x(170) to A.','display S accept S',['A1!A(1:5)','A81!A(81:5)']),
'Sc1':('01 A pic x(5).','01 S.\n 02 line 1 column 1 pic x(5) to A.','display S accept S',['A']),'Sc2':(ab,scr(),'display S accept S',['A','B']),
'Su':('01 A pic x(10) value "Tokyo".','01 S.\n 02 line 1 column 1 pic x(10) using A.','display S accept S',['A']),
'Sord':(ab,'01 S.\n 02 line 3 column 1 pic x(5) to A.\n 02 line 1 column 1 pic x(5) to B.','display S accept S',['A','B']),
}
def program(fr,exp):
    ws,ss,st,items=F[fr]; cur=';C=' in exp
    src='identification division.\nprogram-id. t.\n'
    if cur: src+='environment division.\nconfiguration section.\nspecial-names.\n    cursor is C.\n'
    src+='data division.\nworking-storage section.\n'+ws+'\n'+(f'01 C pic 9(4) value {"0104" if fr in ("Sc1","Sc2") else "0101"}.\n' if cur else '')
    shown=[]
    for i in items:
        if ':' in i and '!' not in i: shown.append(('X','Y'))
        elif i=='M': shown+=[('X1','X(1:5)'),('X80','X(80:1)'),('X81','X(81:5)'),('X161','X(161:5)'),('X170','X(170:1)')]
        elif '!' in i: shown.append(tuple(i.split('!')))
        else: shown.append((i,i))
    if cur: shown.append(('C','C'))
    if ss: src+='screen section.\n'+ss+'\n'
    src+='procedure division.\n    '+st+'\n'
    for k,(n,x) in enumerate(shown): src+=f'    display "{n}=[" at {1201+100*k} {x} "]"\n'
    src+='    stop run.\n'
    if fr=='Xms': src='$SET MS\n'+src
    if fr=='Link': src+='end program t.\nidentification division.\nprogram-id. u.\ndata division.\nlinkage section.\n01 L pic x(5).\nprocedure division using L.\n    accept L at 0101\n    goback.\nend program u.\n'
    return src,shown
if __name__=='__main__':
    out=[]; 
    for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'cases.txt')):
        if l[0]=='#' or not l.strip(): continue
        fr,num,keys,exp,sit,tag=l.rstrip('\n').split('|')
        src,shown=program(fr,exp); f=f'{S}/p/r{int(num):03}.cbl'; open(f,'w').write(src)
        open(f+'.toml','w').write("format = 1\nkeys = ['"+keys+"{Enter}']\n")
        o=subprocess.run(['timeout','60',C,'run','--dialect','MF','--format','free','--input',f+'.toml',f],capture_output=True,text=True,stdin=subprocess.DEVNULL)
        t=o.stdout+o.stderr; got=dict((a,b.rstrip()) for a,b in re.findall(r'^\s*(\w+)=\[(.*?)\s*\]?$',t.split('--- screen at the end')[-1],re.M)) if 'screen at the end' in t else {}
        if exp.startswith('POINT'): ok=None
        else:
            want=dict(x.split('=',1) for x in exp.split(';')); ok=bool(got) and all(got.get(k,'?').rstrip()==v.rstrip() for k,v in want.items() if k!='W')
        now=';'.join(f'{k}={v}' for k,v in got.items()) or 'STOPS: '+re.sub(r'\s+',' ',t)[-170:]
        out.append(dict(frame=fr,num=int(num),keys=keys,exp=exp,sit=sit,tag=tag,ok=ok,now=now))
        print(f'{int(num):03} {fr:6} {"point" if ok is None else "RIGHT" if ok else "WRONG"} {keys:36} want {exp} | now {now}')
    json.dump(out,open(S+'/out.json','w'))
    print(sum(x['ok'] is True for x in out),'right',sum(x['ok'] is False for x in out),'wrong',sum(x['ok'] is None for x in out),'points')
