#!/usr/bin/env python3
"""new-task.py ID slug title short hours owner depends priority batch brief - makes a task file (run anywhere).
depends: "T0001 T0002" or "-". Adds the id to the batch's line of pool-queue.md."""
import sys,os,glob,re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from switched import refuse
refuse('pm new')
os.chdir(os.path.dirname(os.path.abspath(__file__)))
i,slug,title,short,h,owner,dep,pri,batch,brief=sys.argv[1:]
# Convergence (README): above 40 tasks in work only NEW_TASK_WHY=wrong-result|refused|user makes one; the rest is a line in found.md.
wip=sum(bool(re.search(r'^state:\s*(running|review|blocked)',open(f,encoding='utf8').read(),re.M)) for f in glob.glob('tasks/T*.md'))
why=os.environ.get('NEW_TASK_WHY','')
if wip>40 and why not in('wrong-result','refused','user'):
    sys.exit(f'{wip} tasks in work, limit 40: write one line in found.md, or set NEW_TASK_WHY=wrong-result|refused|user')
if glob.glob(f'tasks/{i}-*')+glob.glob(f'tasks/done/{i}-*'): sys.exit(f'{i} exists')
d='' if dep=='-' else ', '.join(dep.split())
size='S' if float(h)<=6 else 'M' if float(h)<=12 else 'L'
open(f'tasks/{i}-{slug}.md','w',encoding='utf8').write(f'''---
id: {i}
title: {title}
short: {short}
state: todo
priority: {pri}
size: {size}
estimate_h: {h}
owner: {owner}
worktree:
branch:
depends: [{d}]
claims: []
progress: 0
batch: {batch}
---

## Brief

{brief}

## Log

## Time

## Result

## Notes for others
''')
s=open('pool-queue.md',encoding='utf8').read()
def add(m): return m.group(0) if i in m.group(0) else re.sub(r'(T\d{4})',r'\1, '+i,m.group(0),count=1)
open('pool-queue.md','w',encoding='utf8').write(re.sub(rf'^\| {batch} \|.*$',add,s,count=1,flags=re.M))
print('made',i)
