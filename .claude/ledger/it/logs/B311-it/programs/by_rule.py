"""The verdict on the results of run (490 of B311): each program whose result changed belongs to 310 (the same change in its log) or to one member of
311 by the names which that one told in its Changed-results lines, and each member has exactly its number.
usage, in the worktree: python3 -I by_rule.py <log of results.sh> <log of 310>[,<a later one>] [T1390=<branch>]
Ends with 1 for a program without a task, a change of 310 which is another now or is gone, a number which is not the bound, or a log which is not whole."""
import collections, re, subprocess, sys
def read(p): return {tuple(c[1:3]): c[3:] for c in (l.rstrip('\n').split('\t') for l in open(p, encoding='utf8')) if c[0] == 'changed'}
new, old = read(sys.argv[1]), {k: v for p in sys.argv[2].split(',') for k, v in read(p).items()}; text = open(sys.argv[1], encoding='utf8').read(); bad = []
BOUND = {'T1339': 54, 'T1228': 7, 'T1282': 1}
NAMES = {'T1339': ['tests/user_function_cases.rs::'], 'T1282': ['tests/compile.rs::locks_for_records_in_compiled_programs_'],
         'T1228': ['checks_cases.txt::CHK-152#', 'checks_cases.txt::CHK-153#', 'checks_cases.txt::CHK-154#', 'options.rs::ibm_rest_of_area_released#', 'files_and_calls.rs::undefined_passed_and_released#']}
NAMES['T1228'] += [n.rstrip('#') for n in NAMES['T1228'] if 'CHK' in n]
for a in sys.argv[3:]:  # a task without a number yet: what its branch tells, each name with at least one program
    t, branch = a.split('=', 1)
    told = subprocess.run(['git', 'log', f'batch310..{branch}', '--not', 't1306', '--format=%B'], capture_output=True, text=True, check=True).stdout
    NAMES[t] = [n for l in re.findall(r'^Changed-results: (.*?): ', told, re.M) for n in re.findall(r'[\w./-]+\.\w+(?:::[\w-]+)?', l)]; BOUND[t] = None
    if not NAMES[t]: bad.append(f'{t}: {branch} has no line Changed-results')
m = re.search(r'^run results: \d+ programs, .* (\d+) changed', text, re.M)
if not m or int(m[1]) != len(new) or 'test result: ok. 1 passed' not in text: bad.append('the log is not whole')
if len(old) < 3366: bad.append(f'the log of 310 has {len(old)} programs, not 3366 or more')
count, hit = collections.Counter(), set()
for k, v in new.items():
    if k in old and old[k][2] == v[2]: count['310'] += 1; continue
    who = [t for t, ns in NAMES.items() if any(n in k[0] for n in ns)]; hit |= {(t, n) for t in who for n in NAMES[t] if n in k[0]}
    if k in old: bad.append('ANOTHER CHANGE THAN IN 310\t' + '\t'.join([*k, *v]))
    if len(who) == 1: count[who[0]] += 1
    elif not who: bad.append('NO TASK\t' + '\t'.join([*k, *v]))
    else: bad.append(f'{"+".join(who)}\t' + '\t'.join([*k, *v]))
# What 310 changed and nothing tells of any more: only where the list of the tree already has what 310 made of it
LIST = {c[0]: c[1] for c in (l.rstrip('\n').split('\t') for l in open('apps/cobaltite-cli/tests/three_ways/results.tsv', encoding='utf8')) if len(c) > 1}
newer = subprocess.run(['git', 'log', '-1', '--format=%h', '--', 'apps/cobaltite-cli/tests/three_ways/results.tsv'], capture_output=True, text=True, check=True).stdout.strip()[:10] != 'e7adb9f6de'
for k in old:
    if k in new: continue
    if newer and ('#' not in k[0] or LIST.get(k[0].split('#')[-1]) == old[k][2]): count['of 310, in the list by now'] += 1
    else: bad.append('OF 310 AND GONE\t' + '\t'.join([*k, *old[k]]))
for t, n in BOUND.items():
    if n is not None and count[t] != n: bad.append(f'{t}: {count[t]} programs, expected {n}')
    if n is None: bad += [f'{t}: no program changed for {x}' for x in NAMES[t] if (t, x) not in hit]
print('RESULTS:', len(new), 'changed:', ', '.join(f'{t} {n}' for t, n in count.items()) + ';', len(bad), 'not explained')
for b in bad: print(b)
sys.exit(1 if bad else 0)
