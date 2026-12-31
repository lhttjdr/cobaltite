import re,glob,collections
R='/home/demo/Workspaces/koopa-rs-t1279/crates/'
lit=re.compile(r'"((?:[^"\\]|\\.)*)"',re.S)
seen={}
for c in ['cobaltite-interp','cobaltite-runtime','cobaltite-description','cobaltite-native','cobaltite-ir','cobaltite-mcs']:
  for f in glob.glob(R+c+'/src/**/*.rs',recursive=True):
    if 'test' in f.split('/')[-1]: continue
    s=open(f,encoding='utf8').read()
    i=s.find('\n#[cfg(test)]\nmod ')
    if i>0 and ' {' in s[i:i+60]: s=s[:i]
    s='\n'.join('' if re.match(r'\s*//',l) else l for l in s.split('\n'))
    s=re.sub(r'\\\n\s*','',s)
    for m in lit.finditer(s):
      t=m.group(1)
      if t.count(' ')<4 or t in seen: continue
      seen[t]=(f[len(R):],s[:m.start()].count('\n')+1)
marks=re.compile(r'not supported|not yet:|internal error|description of the input|in the description')
rest={t:p for t,p in seen.items() if not marks.search(re.sub(r'\\"[^"]*?\\"','',t))}
print(len(seen),len(rest))
import pickle; pickle.dump(rest,open('rest.p','wb'))
k=re.compile(r'not known|undefined|no page|no manual|not told|not tell|not settled|measured|cannot tell|unknown|not certain|not done|only executed|not executed|not translated|not handled|depends on')
for t,(f,l) in rest.items():
  if k.search(t): print(f"{f}:{l}: {t[:230]}")
