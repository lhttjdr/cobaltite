# texts which are given directly to an error in the ways which run: Problem::Text(..), Err(..), self.fail(..), Operation::Fail, throw
import re,glob
R='/home/demo/Workspaces/koopa-rs-t1279/crates/'
pat=re.compile(r'(?:Problem::Text\(|Err\(|\.fail\(&?|ctx\.fail\(&?|wrong\(|Wrong::Text\(|error\([^()"]{0,40}, ?|fail\()\s*(?:format!\(|String::from\(|format_args!\()?\s*"((?:[^"\\]|\\.)*)"',re.S)
marks=re.compile(r'not supported|not yet:|internal error|description of the input|in the description|not known|undefined|no page')
n=0;out={}
for c in ['cobaltite-interp','cobaltite-runtime','cobaltite-native','cobaltite-ir']:
  for f in glob.glob(R+c+'/src/**/*.rs',recursive=True):
    s=open(f,encoding='utf8').read()
    i=s.find('#[cfg(test)]\nmod ')
    if i>0 and '{' in s[i:i+50]: s=s[:i]
    s=re.sub(r'\\\n\s*','',s)
    for m in pat.finditer(s):
      n+=1
      t=m.group(1)
      if marks.search(t): continue
      out.setdefault(t,(f[len(R)+10:],s[:m.start()].count('\n')+1))
print(n,len(out))
for t,(f,l) in sorted(out.items(),key=lambda x:x[1]): print(f"{f}:{l}: {t[:150]}")
