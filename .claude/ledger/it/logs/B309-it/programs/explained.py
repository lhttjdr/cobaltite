"""For 429: which task explains each program whose result with run changed. usage: python3 -I explained.py <log of results.sh on the joined tree> <task>=<log on its branch> ...
All logs against one list, that of 308 (e7adb9f6de). Told are: the count by task and kind; each program which no task explains; each whose
result on the joined tree is another than on the branch of its task; each which changed on a branch and not on the joined tree. The last three have
to be read one by one: they are faults of the join, or two tasks together. Ends with 1 if there is one."""
import collections, sys
def read(f):
    out = {}
    for l in open(f, encoding='utf8'):
        if l.startswith('changed\t'): c = l.rstrip('\n').split('\t'); out[c[1], c[2]] = c[3:]
    return out
joined = read(sys.argv[1]); tasks = {a.split('=', 1)[0]: read(a.split('=', 1)[1]) for a in sys.argv[2:]}
kind = lambda v: v[0] + ' ' + v[1].split()[0] + '->' + v[2].split()[0]
count, odd = collections.OrderedDict(), []
for k, v in joined.items():
    who = [t for t, x in tasks.items() if k in x]; name = '+'.join(who) or 'NO TASK'
    count.setdefault(name, collections.Counter())[kind(v)] += 1
    if not who: odd.append(('NO TASK', *k, *v))
    elif all(tasks[t][k][2] != v[2] for t in who): odd.append(('OTHER THAN ON THE BRANCH OF ' + name, *k, *v))
for t, x in tasks.items(): odd += [(f'CHANGED BY {t} ALONE, NOT ON THE JOINED TREE', *k, *v) for k, v in x.items() if k not in joined]
print(len(joined), 'programs changed on the joined tree')
for n, c in count.items(): print(f'{n}: {sum(c.values())}', '; '.join(f'{v} {k}' for k, v in c.most_common()))
for o in odd: print('\t'.join(o))
sys.exit(1 if odd else 0)
