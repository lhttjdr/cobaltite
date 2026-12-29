"""batch-check.py <batch>: tasks in work which nobody will pick up. Run in the ledger folder before a batch is joined, and once a day.

Tells: a task in work without a batch, one of the batch which its list (~/.cobaltite/patches/batch<n>.md) does not name,
and one that is running with no line in its file for 6 hours.
"""
import glob,os,re,sys,time
b=sys.argv[1]; L=os.path.expanduser(f'~/.cobaltite/patches/batch{b}.md')
named=set(re.findall(r'T\d{4}',open(L,encoding='utf8').read())) if os.path.exists(L) else set()
n=0
for f in sorted(glob.glob('tasks/T*.md')):
    s=open(f,encoding='utf8').read(); g=lambda k:(re.search(rf'^{k}:[ \t]*(.*)$',s,re.M) or ['',''])[1].strip()
    if g('state') in('planned','merged','dropped') or (g('state')=='blocked' and g('progress') in('','0')): continue
    why=[]
    if not g('batch'): why.append('no batch')
    elif g('batch')==b and g('id') not in named: why.append('not in the list of the batch')
    if g('state')=='running' and time.time()-os.path.getmtime(f)>6*3600: why.append('silent for 6 hours')
    if why: n+=1; print(g('id'),g('state'),g('progress')+'%',', '.join(why),'|',g('title')[:70])
print(n,'tasks to look at')
