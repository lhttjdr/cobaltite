"""Figures for the regular progress report: python3 -I progress.py <batch>. Run in the ledger folder.
The batch's tasks are those with its number in `batch:`, dropped ones left out; hours are estimates weighted by the tasks' own progress.
The last figures are kept in ~/.cobaltite/progress-last.json, to show the change."""
import glob,json,os,re,subprocess,sys,time
b=sys.argv[1]; R={}
def num(x):
    try: return float(x)
    except ValueError: return 0.0
for f in glob.glob('tasks/T*.md')+glob.glob('tasks/done/T*.md'):
    s=open(f,encoding='utf8').read()[:3000]
    g=lambda k:(re.search(rf'^{k}: *(.*)$',s,re.M) or ['',''])[1].strip()
    R[g('id')]=dict(state=g('state'),prio=g('priority'),h=num(g('estimate_h')),p=num(g('progress')),t=g('short') or g('title')[:50],b=g('batch'))
def done(r): return 100 if r['state'] in('merged','done','ready-to-merge','merge-queue') else min(r['p'],95)
def pct(rs):
    h=sum(r['h'] for r in rs); return round(100*sum(r['h']*done(r)/100 for r in rs)/h,1) if h else 0
live=[r for r in R.values() if r['state'] not in('dropped')]
now={p:pct([r for r in live if r['prio']==p]) for p in('high','medium','low')}; now['all']=pct(live)
ids=[i for i,r in R.items() if r['b']==b and r['state'] not in('dropped')]; now['batch '+b]=pct([R[i] for i in ids])
now['ready']=sum(R[i]['state'] in('merged','done','ready-to-merge','merge-queue') for i in ids)
P=os.path.expanduser('~/.cobaltite/progress-last.json')
last=json.load(open(P)) if os.path.exists(P) else {}
print(time.strftime('%F %H:%M'),'last:',last.get('at'))
for k,v in now.items(): print(f'{k}: {v}'+(f' ({v-last[k]:+.1f})' if k in last else ''))
print('tasks merged',sum(r['state'] in('merged','done') for r in live),'of',len(live),'| batch tasks',len(ids))
for i in ids: print(' ',i,R[i]['state'],int(R[i]['p']),R[i]['t'])
print('running outside the batch:',', '.join(f"{i} {r['t']} {int(r['p'])}" for i,r in sorted(R.items()) if r['state'] in('running','review','doing') and i not in ids))
json.dump(dict(now,at=time.strftime('%F %H:%M')),open(P,'w'))
print(subprocess.run('~/.cobaltite/ec2/pool.sh spend; tail -4 ~/.cobaltite/pool-load.tsv',shell=True,capture_output=True,text=True).stdout)
print(subprocess.run([sys.executable,'-I','burn.py'],capture_output=True,text=True).stdout)
