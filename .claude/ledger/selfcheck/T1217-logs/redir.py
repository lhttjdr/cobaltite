# /dev/stdout with the output redirected to a file, no DISPLAY; also with >>, and to a pipe; run, compiled, Java
import kinds,make,os,shutil,subprocess,glob
d=kinds.B+'k/redir'; shutil.rmtree(d,ignore_errors=True); os.makedirs(d)
b=kinds.asg('assign to "/dev/stdout"')(make.prog(kinds.ORD['plain, BEFORE 1, plain'][0])).replace('display s\n','')
open(d+'/m.cbl','w').write(b); C=kinds.C
sh=lambda c:subprocess.run(['bash','-c',c],cwd=d,capture_output=True,stdin=subprocess.DEVNULL)
o=' '.join("'%s'"%x for x in kinds.O)
sh(f"{C} compile {o} m.cbl -o x; {C} java {o} m.cbl -o j")
kit=max(glob.glob(os.path.expanduser('~/.cobaltite/java-runtime/*/')),key=os.path.getmtime); java=subprocess.run(['mise','which','java'],cwd=kinds.R,capture_output=True,text=True).stdout.strip()
print(sh(f"cd j && {java}c -nowarn -encoding UTF-8 -implicit:none -cp {kit} -d . M.java").stderr[-200:])
for n,c in [('run',f"{C} run {o} m.cbl"),('compiled','./x'),('java',f"{java} -cp j:{kit} M")]:
    r=[]
    for how in ('> red','| cat > red'):
        sh(c+' 2>/dev/null '+how); r.append(open(d+'/red','rb').read())
    print(n,r)
