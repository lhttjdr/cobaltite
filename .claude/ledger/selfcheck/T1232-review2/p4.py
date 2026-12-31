exec(open('patch.py').read().split("def end(d)")[0])
def zero(d):
    f=d/'T.java'; t=f.read_text(); print([l.strip() for l in t.splitlines() if 'n()' in l])
    t=t.replace('6, 1, n())','6, 1, Math.max(n(), Math.min(3, 6)))'); f.write_text(t)
go('zero',zero)
