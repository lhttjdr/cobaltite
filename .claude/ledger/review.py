#!/usr/bin/env python3
"""Put a reviewer's report into the task file, as it came, and count it.

review.py <task> <agent id> <pass|return> <state> <batch> "<reason>" ["Section: line for cases.md" ...]
"""
import glob, os, re, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from switched import refuse
refuse('pm pass or pm return, by the reviewer')
here = os.path.dirname(os.path.abspath(__file__))
task, agent, verdict, state, batch, reason, *cases = sys.argv[1:]
text = subprocess.run([sys.executable, '-I', os.path.expanduser('~/.cobaltite/report-of.py'), agent],
                      capture_output=True, text=True, check=True).stdout.strip()
# The repository is public: nothing about the user's own systems.
if m := re.search(r'.*(\bproduction\b|[Tt]he user.s (release|system|site|company)).*', text):
    sys.exit('take this out of the report first (nothing written): ' + m.group(0)[:200])
p = glob.glob(f'{here}/tasks/{task}-*.md')[0]
s = open(p, encoding='utf8').read().rstrip('\n')
n = len(re.findall(r'^## Review \d', s, re.M)) + 1
s = re.sub(r'^state:.*', f'state: {state}', s, count=1, flags=re.M)
text = re.sub(r'^#+ ', '', text, flags=re.M)
open(p, 'w', encoding='utf8').write(f'{s}\n\n## Review {n} ({verdict.upper()})\n\n{text}\n')
open(f'{here}/returns.tsv', 'a', encoding='utf8').write(f'{batch}\t{task}\t{verdict}\t{reason}\n')
q = f'{here}/../skills/task-work/cases.md'
lines = open(q, encoding='utf8').read().rstrip('\n').split('\n')
for c in cases:
    head, line = c.split(': ', 1)
    at = next(k for k, l in enumerate(lines) if l.startswith(f'## {head}'))
    lines.insert(at + 2, f'- {line}')
open(q, 'w', encoding='utf8').write('\n'.join(lines) + '\n')
print(p, f'Review {n}')
