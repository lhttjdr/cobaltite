#!/usr/bin/env python3
"""batches.py: writes batches.tsv, the batch of each merged task, with its ground.

Ground: `field` (frontmatter), `text` (the task file says which batch merged it), `named` (the only
batch the file names), `time` (no batch in the file: that of the tasks closed at the same time)."""
import collections, glob, json, os, re, statistics, sys, urllib.request
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from switched import refuse
refuse('pm delivery show')
def closed_at():
    import subprocess
    out = subprocess.run(['git', 'log', '--reverse', '--format=@%ct', '-p', '-U0', '--no-renames', '--', 'tasks'], capture_output=True, text=True, errors='replace').stdout
    at, task, end = 0, None, {}
    for l in out.splitlines():
        if re.match(r'@\d+$', l): at = int(l[1:])
        elif l.startswith('+++ '): m = re.search(r'(T\d{4})', l); task = m and m.group(1)
        elif task and re.match(r'\+state: *(merged|dropped)', l): end.setdefault(task, at)
    return end
end, got, rest = closed_at(), {}, []
for f in sorted(glob.glob('tasks/done/*.md')):
    s = open(f, encoding='utf8').read(); t = re.search(r'T\d{4}', f).group(); head = s.split('\n---')[0]
    if not re.search(r'^state: merged', head, re.M): continue
    m = re.search(r'^batch:[ \t]*(\d+)', head, re.M)
    if m: got[t] = (int(m.group(1)), 'field'); continue
    said = re.findall(r'(?:merged|pushed|green|closed|in main)[^.\n]{0,60}?\bbatch (\d{1,3})\b|\bbatch (\d{1,3})\b[^.\n]{0,40}?(?:merged|pushed|green|closed)', s, re.I)
    named = [int(n) for n in re.findall(r'\bbatch (\d{1,3})\b', s, re.I)]
    if said: got[t] = (int([a or b for a, b in said][-1]), 'text')
    elif len(set(named)) == 1: got[t] = (named[0], 'named')
    else: rest.append(t)
def dates():
    d = collections.defaultdict(list)
    for t, (b, _) in got.items():
        if t in end: d[b].append(end[t])
    return {b: statistics.median(v) for b, v in d.items()}
D = dates()
for t in rest:
    if t in end and D:
        b = min(D, key=lambda b: abs(D[b] - end[t]))
        if abs(D[b] - end[t]) < 6 * 3600: got[t] = (b, 'time')
with open('batches.tsv', 'w', encoding='utf8') as o:
    o.write('task\tbatch\tground\n')
    for t in sorted(got): o.write(f'{t}\t{got[t][0]}\t{got[t][1]}\n')
print(collections.Counter(g for _, g in got.values()), 'without:', len([t for t in rest if t not in got]))
if __name__ == '__main__':
    import time
    prev = 0
    for b in sorted(D):
        n = sum(1 for x in got.values() if x[0] == b); odd = [t for t, x in got.items() if x[0] == b and t in end and abs(end[t] - D[b]) > 86400]
        print(b, n, time.strftime('%m-%d %H:%M', time.localtime(D[b])), '<' if D[b] < prev else '', odd[:4]); prev = max(prev, D[b])
