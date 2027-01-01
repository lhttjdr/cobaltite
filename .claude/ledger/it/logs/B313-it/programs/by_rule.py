"""The verdict on the results of run (504 of B313): the log is whole, every changed program is told by a Changed-results line of
a commit of the delivery (precheck.py results main), and the changes of T1317 are its 2 and T1351 its 0.
usage, in the worktree: python3 -I it313/by_rule.py <log of results.sh> [old log, unused]
Ends with 1 for a log which is not whole, a program not explained, or a bound which is not met."""
import collections, re, subprocess, sys
text = open(sys.argv[1], encoding='utf8').read()
changed = [l.rstrip('\n').split('\t') for l in text.splitlines() if l.startswith('changed\t')]
bad = []
m = re.search(r'^run results: \d+ programs, .* (\d+) changed', text, re.M)
if not m or int(m[1]) != len(changed) or 'test result: ok. 1 passed' not in text:
    bad.append('the log is not whole')
names = [c[1] for c in changed]
pre = subprocess.run([sys.executable, 'tools/dev/precheck.py', 'results', 'main'], input=text, capture_output=True, text=True)
if pre.returncode:
    bad.append('precheck.py results main: ' + (pre.stdout + pre.stderr).strip()[:2000])
t1317 = [n for n in names if 'files-1090' in n.lower() or 'files-1091' in n.lower()]
if len(t1317) != 2:
    bad.append(f'T1317: {len(t1317)} programs changed, expected 2 (files-1090, files-1091)')
t1351 = [n for n in names if 'control_cases' in n or 'alter' in n.lower()]
if t1351:
    bad.append(f'T1351: {len(t1351)} programs changed, expected 0: {t1351}')
print(f'RESULTS: {len(changed)} changed; T1317 {len(t1317)}, T1351 {len(t1351)}; {len(bad)} not explained')
for b in bad: print(b)
sys.exit(1 if bad else 0)
