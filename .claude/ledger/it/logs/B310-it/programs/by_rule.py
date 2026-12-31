"""For 458, behind explained.py: puts its lines which no log of a branch explains under the rule of a task. usage: python3 -I by_rule.py <explained.log> <results-joined.log of 309>
The rules: T1279: Micro Focus, the exit code alone, 3->255 (or a program of 309 which stopped with 3 there and now with 255, with the same output and messages).
T1278: refused before and after with other words, in the files of its Changed-results line and the three programs which it names. T1310: the four programs of its line.
Ends with 1 if a program is left."""
import collections, sys
NAMED = ('micro_focus_prototypes.rs', 'micro_focus_dbcs.rs', 'micro_focus_conventions.rs', 'semantics/tests/prototypes.rs', 'java/tests/micro_focus.rs', 'contained_cases.txt', 'tests/lint.rs', '::a_mismatch_with_a_prototype_is_not_compiled_uca030', '::calls-1347#', '::mdr-480#')
T1310 = ('types.rs::moves_between_items#', 'types.rs::pointers#', '::DAT-066#', '::DAT-934#')
old = {l.split('\t')[1]: l.rstrip('\n').split('\t') for l in open(sys.argv[2], encoding='utf8') if l.startswith('changed\t')}
count, left = collections.Counter(), []
for l in open(sys.argv[1], encoding='utf8'):
    x = l.rstrip('\n').split('\t')
    if len(x) < 6: continue
    k, p, d, what, a, b = x[:6]; a, b = a.split(), b.split()
    if k.startswith('CHANGED BY'): count[k.split(',')[0] + ' (to be read)'] += 1
    elif any(n in p for n in T1310): count['T1310'] += 1
    elif d.startswith('MF') and what == 'status' and (a[0], b[0]) == ('3', '255'): count['T1279'] += 1
    elif p in old and old[p][5].split()[0] == '3' and b[0] == '255' and old[p][5].split()[1:] == b[1:]: count['309, and T1279'] += 1
    elif a[0] == b[0] == 'refused' and any(n in p for n in NAMED): count['T1278'] += 1
    else: left.append(l.rstrip('\n'))
print(dict(count)); print(len(left), 'left')
for l in left: print(l)
sys.exit(1 if left else 0)
