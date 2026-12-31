exec(open('patch.py').read().split("def end(d)")[0])
import re
def rr(d):
    o=d/'Owner.java'; t=o.read_text(); r=re.search(r'Cobol\.readTo\((\w+)',t).group(1)
    t=re.sub(r'\n +Cobol\.used\([\w.(), ]+?, "F"\);','',t)
    t=re.sub(r'(\n +)([\w.]*\.run\(\);)',rf'\1Sub.program.aBehind = {r}.part(1, 1);\1\2',t); o.write_text(t)
    s=d/'Sub.java'; t=s.read_text(); t=t.replace('    void run() {','    Cobol.Area aBehind;\n    void run() {',1)
    t=re.sub(r'(\n +)(Sub2\.program\.run\(\);)',r'\1Cobol.usedBehind(aBehind, 6, "A", "SUB2", "A");\1\2',t); s.write_text(t)
go('reread',rr)
