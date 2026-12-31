from t import *
H1="identification division.\nprogram-id. MM.\n"
def go(title,ws,pd,stds=('bs2000','mvs','default','acu','rm','mf','ibm'),rules=()):
    s=H1+"data division.\nworking-storage section.\n"+'\n'.join(ws)+"\nprocedure division.\n"+'\n'.join(pd)+"\n"
    open('b.cbl','w').write(s); print('#',title)
    for x in stds:
        q=subprocess.run([C,'-x','-free','-std='+x,'-o','b.exe','b.cbl'],capture_output=True,text=True,env=env)
        try: r=q.stderr[:160] if q.returncode else subprocess.run(['./b.exe'],capture_output=True,text=True,env=env,timeout=10).stderr.split()
        except subprocess.TimeoutExpired: r='ENDLESS'
        print('  ',x,r)
    for d in rules:
        try: o=subprocess.run([O,'run','--rules',d,'--format','FREE','b.cbl'],capture_output=True,text=True,timeout=10); o=[l for l in o.stderr.split('\n') if l and 'may dep' not in l and 'assumed' not in l][:20]
        except subprocess.TimeoutExpired: o='ENDLESS'
        print('   ours',d,o)
R=('GC','GC,GC+MVS','bs.toml','GC,GC+RM')
u=' upon syserr'
ws=['01 NN pic 99 comp.','01 KK pic 9(4) comp-4.','01 BB pic 9(4) binary.','01 LL pic 9(6).','01 CC pic 9(6) value 0.']
go('up',ws,['perform varying NN from 1 by 1 until NN > 99 add 1 to CC if CC > 2000 display "end" upon syserr stop run end-if end-perform move NN to LL display CC " " NN " " LL'+u,'move 0 to CC perform varying KK from 1 by 1 until KK > 9999 add 1 to CC if CC > 20000 display "end" upon syserr stop run end-if end-perform move KK to LL display CC " " LL'+u,'move 0 to CC perform varying BB from 1 by 1 until BB > 9999 add 1 to CC end-perform move BB to LL display CC " " LL'+u,'stop run.'],rules=R)
ws=['01 AA pic 9(4) comp.','01 SS pic s9(4) comp-4.','01 BB pic 9(4) binary.','01 L1 pic 9 comp.','01 L3 pic 9(3) comp.','01 L5 pic 9(5) comp.','01 L9 pic 9(9) comp.','01 LA pic 9(10) comp.','01 PP pic 99.']
go('766',ws,['move 123456 to AA display AA'+u,'compute AA = 99999 display AA'+u,'compute SS = 99999 display SS'+u,'move 0 to AA BB subtract 1 from AA BB display AA BB'+u,'move 0 to AA add 40007 to AA on size error display "se"'+u+' not on size error display "no"'+u+' end-add','display length of L1 " " length of L3 " " length of L5 " " length of L9 " " length of LA'+u,'stop run.'],rules=R)
go('767',['01 XX pic 9 value 0.'],['M1.','perform A1 thru B1.','display "x"'+u+'.','stop run.','A1.','display "a"'+u+'.','if XX = 0 move 1 to XX perform C1 thru C1.','B1.','display "b"'+u+'.','C1.','display "c"'+u+'.','if XX = 1 move 2 to XX go to B1.'],stds=('bs2000','mvs','default'),rules=R)
