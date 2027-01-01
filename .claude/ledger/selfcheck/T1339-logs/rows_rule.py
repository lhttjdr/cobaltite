#!/usr/bin/env python3
"""The statements of the rows (rows.tsv of the generator) through the rule as rule.py has it. Conditions and EVALUATE are taken as the
pairs which the design puts side by side: each simple condition with its left out subject, subject with object. Not here: receivers and
modifiers (rule 1 has one condition for them), called programs, unchecked subscripts, errors; they are named with the reason."""
import re, sys, rule
rule.F.update(ADDUP=(2,[('compute',)]), OVER=(1,[('compute',)]), TXT=(1,[('compute',)]), NTXT=(1,[('compute',)]), TWICE=(1,[('inner','ONE',['TWICE.W'])]), TWICE1=(1,[('inner','ONE',['TWICE.W'])]),
  CTXT=(1,[('set',0),('compute',)]), FC=(1,[('set',0),('compute',)]), TEMP=(1,[('show',),('compute',)]), LOOP=(1,[('show',),('compute',)]))
KIND={'two':'in one statement','two links':'in one statement','operand':'can change the operand','kept':'keeps from a reference before','link':'gives the parameter'}
SAME={'V':'X','G':'X'}   # one storage
NAME=re.compile(r'([A-Z][A-Z0-9]*) \(((?:[^()]|\([^()]*\))*)\)|([A-Z][A-Z0-9]*)')
def side(text):
    out=[]
    for f,a,i in NAME.findall(text):
        if f in rule.F: out.append((f,tuple(SAME.get(x,x) if re.fullmatch(r'[A-Z][A-Z0-9]*',x) else 'T' if re.fullmatch(r'T ?\([A-Z]\)',x) else f'copy {n} of {a}' for n,x in enumerate(split(a)))))
        elif f: out.append('T' if f=='T' else f'{f} ({a})')   # each element of a table can be the other: subscripts are not compared
        elif i not in ('OR','AND','NOT','THRU','GIVING','REMAINDER','BY','FROM','TO','INTO'): out.append(SAME.get(i,i))
    return out
def split(a):
    a=re.sub(r' ([+-]) ',r'\1',a); return re.findall(r'(?:[^\s()]|\([^()]*\))+(?: \([^()]*\))?',a)
def scopes(s):
    """The lists of what stands side by side in one statement."""
    if s.startswith('IF '):
        c=s[3:].split(' DISPLAY')[0]; subject=''; out=[]
        for part in re.split(r' OR | AND ',c):
            m=re.match(r'(.*?) ?(NOT = |= |> |< )(.*)',part)
            if m: subject=m[1] or subject; out.append(side(subject+' '+m[3]))
            else: out.append(side(subject+' '+part))
        return out
    if s.startswith('EVALUATE '):
        subject=side(s[9:].split(' WHEN ')[0]); return [subject]+[subject+side(w.split(' DISPLAY')[0]) for w in s.split(' WHEN ')[1:]]
    s=re.sub(r'^(COMPUTE( [A-Z0-9]+)+ =|DISPLAY|ADD|SUBTRACT|MULTIPLY|DIVIDE|MOVE)','',s); s=re.sub(r'(GIVING|TO) .*','',s); return [side(s)]
bad=n=0
for l in open('/home/demo/.cobaltite/scratch-moved/T1339/rows.tsv',encoding='utf8'):
    name,row,form,want=l.rstrip('\n').split('\t')
    why={'MUF-279':'a receiver','MUF-447':'receivers: rule 1, one condition','MUF-656':'unchecked subscripts','MUF-455':'the analyses','MUF-283':'its place','X-again':'no row'}.get(row) or ('a called program' if 'CALLER' in form else 'an address, one storage by CALL' if row=='MUF-448' else 'the modifier' if '(J:1)' in form else 'an argument' if 'ONE (ONE' in form else 'a loop' if 'PERFORM' in form or 'SEARCH' in form else 'a stop at the run, not a refusal' if 'in EVALUATE' in want else '')
    if why: print(f'{name}\tnot by the model: {why}'); continue
    before=[('PUREF',('X','K')),('BUMP',('X','K'))] if row in('MUF-453','MUF-454') and not form.startswith('without') else []
    keeps='BUMP' if 'VIAB' in form else 'PUREF'; program=[[b] for b in before if b[0]==keeps]
    parts=[p.strip() for p in re.split(r'\. |; then ',form)]; got=None
    all_scopes=[[x for x in scopes(p)] for p in parts]; whole=program+[x for s in all_scopes for x in s]+([[('PUREF',('X',))]] if '; then' in form else [])
    if 'GIVER (Y). DISPLAY' in form: whole.append([('PUREF',('X',))])
    for s in (x for y in all_scopes for x in y): got=got or rule.refused(s,whole,row in('MUF-453','MUF-454') and not form.startswith('without'))
    ok=(got is None)==('!' not in want) and (got is None or KIND[got] in want); n+=1; bad+=not ok
    print(f'{name}\t{"as the row" if ok else "OTHER THAN THE ROW"}\t{got or "runs"}\t{form}\twanted: {want[:110]}')
print(f'{n} statements of rows by the model, {bad} other than the row'); sys.exit(bool(bad))
