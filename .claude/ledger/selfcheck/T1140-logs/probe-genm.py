import os
D = os.path.dirname(os.path.abspath(__file__)) + '/pm'; os.makedirs(D, exist_ok=True)
def w(n, t): open(f'{D}/{n}.cbl', 'w').write(t)
def method(data, using, proc):
    return f'identification division.\nmethod-id. "m1".\ndata division.\n{data}procedure division{using}.\n{proc}\ngoback.\nend method "m1".\n'
def ibm(meth, calls, obj_ws='01 n pic 9 value 0.\n'):
    return (f'identification division.\nprogram-id. "M" recursive.\nenvironment division.\nconfiguration section.\nrepository.\nclass K is "K".\ndata division.\nworking-storage section.\n01 o usage object reference K.\n01 v pic s9(9) binary value 7.\nprocedure division.\ninvoke K new returning o\n{calls}\ngoback.\nend program "M".\n'
            f'identification division.\nclass-id. K inherits Base.\nenvironment division.\nconfiguration section.\nrepository.\nclass Base is "java.lang.Object"\nclass K is "K".\nidentification division.\nobject.\ndata division.\nworking-storage section.\n{obj_ws}procedure division.\n{meth}end object.\nend class K.\n')
def mf(meth, calls, obj_ws='01 n pic 9 value 0.\n'):
    return (f'$set ooctrl(+w)\nidentification division.\nprogram-id. M.\nenvironment division.\nconfiguration section.\nclass-control.\n K is class "K".\ndata division.\nworking-storage section.\n01 o object reference.\n01 v pic s9(9) binary value 7.\nprocedure division.\ninvoke K "new" returning o\n{calls}\ngoback.\nend program M.\n'
            f'identification division.\nclass-id. K inherits from Base.\nenvironment division.\nconfiguration section.\nclass-control.\n K is class "K"\n Base is class "base".\nidentification division.\nobject.\ndata division.\nworking-storage section.\n{obj_ws}procedure division.\n{meth}end object.\nend class K.\n')
W = 'local-storage section.\n01 W pic s9(9) binary value 42.\nlinkage section.\n01 A pic s9(9) binary.\n01 B redefines A pic x(4).\n'
for who in ('A', 'B'):
    m = method(W, ' using by value A', f'set address of {who} to address of W\ndisplay "in"')
    w(f'ibm_param_{who}', ibm(m, 'invoke o "m1" using by value v'))
    w(f'mf_param_{who}', mf(method(W, ' using by value A', f'set address of {who} to address of W\ndisplay "in"'), 'invoke o "m1" using v'))
L = 'local-storage section.\n01 W pic x(4) value "WXYZ".\nlinkage section.\n01 L pic x(4).\n'
m = method(L.replace('local-storage section.\n01 W pic x(4) value "WXYZ".\n', ''), '', 'if n = 0 set address of L to address of W end-if\nadd 1 to n\ndisplay "L " L')
W2 = '01 n pic 9 value 0.\n01 W pic x(4) value "WXYZ".\n'
w('ibm_twice', ibm(m, 'invoke o "m1"\ninvoke o "m1"', W2))
w('mf_twice', mf(m, 'invoke o "m1"\ninvoke o "m1"', W2))
for who in ('A','B'):
    body=f'display A\nset address of {who} to address of W\ndisplay A\ndisplay B'
    Wn='local-storage section.\n01 W pic s9(9) display value 42.\nlinkage section.\n01 A pic s9(9) binary.\n01 B redefines A pic x(4).\n'
    Wn=Wn.replace('pic s9(9) display value 42','pic s9(9) binary value 42')
    body=f'if A = 7 display "A=7" end-if\nset address of {who} to address of W\nif A = 42 display "A=42" end-if\nif B = x"0000002A" display "B=42" end-if'
    w(f'ibm_see_{who}', ibm(method(Wn,' using by value A',body), 'invoke o "m1" using by value v'))
    w(f'mf_see_{who}', mf(method(Wn,' using by value A',body), 'invoke o "m1" using by value v'))
m = method(L, '', 'if n = 0 set address of L to address of W end-if\nadd 1 to n\ndisplay "L " L')
w('ibm_twicels', ibm(m, 'invoke o "m1"\ninvoke o "m1"'))
w('mf_twicels', mf(m, 'invoke o "m1"\ninvoke o "m1"'))
