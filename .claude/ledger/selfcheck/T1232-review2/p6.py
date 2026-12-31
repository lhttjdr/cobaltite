exec(open('patch.py').read().split("def end(d)")[0])
def w(d):
    f=d/'T.java'; t=f.read_text(); t=t.replace('r.r1(), 3, 2, n())','r.r1(), 3, 2, Math.max(n(), Math.min(3, 2)))'); f.write_text(t)
go('item-before-another',w)
