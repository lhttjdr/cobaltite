import re
L='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/'
rows={l.split('\t')[0]:l.split('\t') for l in open('/home/demo/Workspaces/koopa-rs-t1213-debugging/design/cases/debugging-lines.tsv').read().split('\n')[1:] if l}
branch={}
for l in open('/home/demo/.cobaltite/scratch-moved/T1213/pool3.log'):
    m=re.match(r'== (\d+) (\S+) (run|check): (.*)',l)
    if m: branch[m[1],m[2],m[3]]=m[4][:170] or 'nothing told'
P=[('before the clause',{'RM':109,'MF':'052','IBM':'052','ISO:1985':'052','GC':'053','ILE':124,'FUJITSU':124,'ISO:2002':124,'ACU':125,'TANDEM':125}),
('between the clause and OBJECT-COMPUTER, valid line',{'RM':110,**dict.fromkeys(['MF','IBM','ISO:1985','GC'],112)}),
('the same, wrong statement',{'RM':111}),
('behind the clause, no OBJECT-COMPUTER',{'RM':113}),
('OBJECT-COMPUTER itself on such a line',{'RM':114}),
('before OBJECT-COMPUTER on such a line',{'RM':115}),
('before OBJECT-COMPUTER in a copybook',{'RM':116}),
('before OBJECT-COMPUTER made by REPLACE',{'RM':117}),
('before and behind a clause made by REPLACE',{'RM':118}),
('before OBJECT-COMPUTER, behind an unread COPY',{'RM':119}),
('COPY on the line, text for want of OBJECT-COMPUTER',{'RM':120}),
('COPY on the line brings OBJECT-COMPUTER',{'RM':121}),
('only COPY on such lines, clause taken away by REPLACE',{'MF':122,**dict.fromkeys(['IBM','ISO:1985','RM'],123),'GC':'065'})]
D=['MF','IBM','GC','ISO:1985','RM','ILE','FUJITSU','ISO:2002','ACU','TANDEM','HITACHI']
out=[]
for name,by in P:
    for d in D:
        for w in ('run','compiled','Java','check','lint','graph'):
            i=by.get(d); nr=d in('ILE','FUJITSU','ISO:2002','ACU','TANDEM','HITACHI') and w in('run','compiled','Java')
            k=(str(i),d,'run' if w in('run','compiled','Java') else 'check')
            today=branch.get(k,'as the row' if i else 'not tried: another cell has the same code')
            if nr: a='none: not executed'
            elif i: a='DBL-'+str(i)
            elif d=='HITACHI': a='none: all such lines are comments (3021-3-602-50, PDF page 784): DBL-060'
            elif d=='GC': a='none: from the clause on text, before REPLACE too: DBL-053, DBL-112 (cobc 3.2: D 2 for 110, 113, 114, 115)'
            elif 'only COPY' in name: a='none: as DBL-122, the same code; the dialect has no row for REPLACE of the clause'
            elif 'clause made' in name: a='none: W1 for the first such line, DBL-052'
            else: a='none: with the clause such a line is text by all pages but the one of RM/COBOL: DBL-112'
            out.append('\t'.join([d,'place of the line: '+name,'fixed','whole statement',w,today,rows[a][2][:260] if a in rows else '',a]))
p=L+'T1213-matrix.tsv'; s=[l for l in open(p).read().split('\n') if l and '\tplace of the line: ' not in l]
for k,l in enumerate(s):   # rows which moved from DBL-052 to DBL-109
    x=l.split('\t')
    if x[0]=='RM' and x[-1]=='DBL-052': x[-1]='DBL-109'; x[-2]=rows['DBL-109'][2]; s[k]='\t'.join(x)
open(p,'w').write('\n'.join(s+out)+'\n'); print(len(out),'cells added')
