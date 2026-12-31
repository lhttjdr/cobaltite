import os, sys
D = os.path.dirname(os.path.abspath(__file__)) + '/p'
os.makedirs(D, exist_ok=True)
def w(name, text): open(f'{D}/{name}.cbl', 'w').write(text)
def main(call, extra=''):
    return f'identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 x pic x(4) value "abcd".\n01 y pic x(4) value "1234".\n01 n pic 9 value 0.\n{extra}procedure division.\n{call}\ngoback.\nend program M.\n'
def sub(linkage, using, proc, attr='', ws=''):
    u = f' using {using}' if using else ''
    return f'identification division.\nprogram-id. S{attr}.\ndata division.\nworking-storage section.\n01 W pic x(4) value "WXYZ".\n01 V pic x(4) value "vvvv".\n01 Q usage pointer.\n{ws}linkage section.\n{linkage}\nprocedure division{u}.\n{proc}\ngoback.\nend program S.\n'
def prog(call, linkage, using, proc, **k): return main(call) + sub(linkage, using, proc, **k)
ABD = '01 A pic x(4).\n01 B redefines A pic x(4).\n01 D redefines A pic x(4).\n01 C1 pic x(4).\n01 E1 pic x(4).'
def rd(x): return [f'display "{x[0]}=" {x}']
def ad(x): return [f'set Q to address of {x}', f'if Q = null display "@{x[0]}=null" else display "@{x[0]}=set" end-if']
# matrix, IBM and MF: G redefines B
OPS = {'setB': ['set address of B to address of W'], 'setB-setD': ['set address of B to address of W', 'set address of D to address of V'],
       'setG': ['set address of G to address of W'], 'setA': ['set address of A to address of W'], 'askB': ['set Q to address of B', 'if Q = null display "@B=null" else display "@B=set" end-if'],
       'setB-askD': ['set address of B to address of W'] + ad('D'), 'allocB-setD': ['allocate B', 'move "new4" to B', 'set address of D to address of V']}
READS = {'B': rd('B'), 'D': rd('D'), 'A': rd('A'), 'G': rd('G'), 'atD': ad('D'), 'atB': ad('B'), 'atA': ad('A')}
CH = '01 A pic x(4).\n01 B redefines A pic x(4).\n01 D redefines A pic x(4).\n01 G redefines B pic x(4).\n01 C1 pic x(4).\n01 E1 pic x(4).'
for stand in ('param', 'used', 'unused'):
    for o, ops in OPS.items():
        for r, reads in READS.items():
            body = (['if n = 9 display A end-if'] if stand == 'used' else []) + ops + reads
            w(f'm_{stand}_{o}_{r}', prog('call "S" using x y', CH, 'A E1' if stand == 'param' else 'C1 E1', '\n'.join(body), ws='01 n pic 9 value 0.\n'))
# UCA078 and the two-parameter forms
BC = '01 A pic x(4).\n01 B redefines A pic x(4).\n01 C redefines A pic x(4).\n01 D redefines A pic x(4).\n01 E redefines A pic x(4).'
EQ = '\nset Q2 to address of W\nif Q = Q2 display "one" else display "split" end-if'
Q2 = '01 Q2 usage pointer.\n'
w('openA', prog('call "S" using x x', BC, 'B C', 'set address of A to address of W\nset Q to address of B' + EQ, ws=Q2))
w('r1917', prog('call "S" using x x', BC, 'B C', 'set address of D to address of W\nset Q to address of B\nif Q = address of D display "equal" else display "not" end-if'))
w('r1916', prog('call "S" using x x', BC, 'B C', 'set address of D to address of W\nset address of E to address of V\ndisplay D " " E'))
w('r1910', prog('call "S" using x y', ABD, 'C1 E1', 'set address of B to address of W\nset address of D to address of V\ndisplay B " " D'))
w('r1910p', prog('call "S" using x y', ABD, 'A E1', 'set address of B to address of W\nset address of D to address of V\ndisplay B " " D'))
w('r1911', prog('call "S" using x y', ABD, 'C1 E1', 'set address of B to address of W\nset Q to address of D\nif Q = null display "null" end-if\nif Q = address of B display "equal" else display "not" end-if'))
w('r1912a', prog('call "S" using x y', ABD, 'C1 E1', 'set address of B to address of W\ndisplay D'))
w('r1912b', prog('call "S" using x y', ABD, 'C1 E1', 'set address of B to address of W\nset Q to address of A\ndisplay A'))
w('r1912c', prog('call "S" using x y', ABD, 'C1 E1', 'set Q to address of B\ndisplay A'))
w('r1913', prog('call "S" using x y', ABD, 'C1 E1', 'set address of B to address of W\ndisplay B " " D'))
w('r1914', prog('call "S" using x y', ABD, 'C1 E1', 'allocate B\nset address of D to address of V\ndisplay B " " D'))
w('r1918g', prog('call "S" using x y', ABD, 'C1', 'set Q to address of B\nif Q = null display "Q null" end-if\nif Q not = null display A end-if'))
w('r1918u', prog('call "S" using x y', ABD, 'C1', 'set Q to address of B\nif Q = null display "Q null" end-if\ndisplay A'))
w('gcnameB', prog('call "S" using x y', ABD, 'C1 E1', 'set Q to address of B\ndisplay B'))
w('ws', prog('call "S" using x y', '01 C1 pic x(4).', 'C1', 'set address of B to address of W\ndisplay B', ws='01 A pic x(4).\n01 B redefines A pic x(4).\n'))
# second CALL, root parameter and no parameter, by the attributes of the program
AB = '01 A pic x(4).\n01 B redefines A pic x(4).\n01 C1 pic x(4).'
TWO = 'call "S" using x n\nmove 1 to n\ncall "S" using x n'
for name, attr in (('plain', ''), ('initial', ' initial'), ('recursive', ' recursive')):
    for who in ('A', 'B'):
        w(f'second_{name}_{who}', main(TWO) + sub('01 C1 pic x(4).\n01 n1 pic 9.\n01 A pic x(4).\n01 B redefines A pic x(4).', 'C1 n1', f'if n1 = 0 set address of {who} to address of W end-if\ndisplay "B " B', attr=attr))
    w(f'second_{name}_param', main(TWO) + sub('01 A pic x(4).\n01 B redefines A pic x(4).\n01 n1 pic 9.', 'A n1', 'display "0 " A " " B\nif n1 = 0 set address of B to address of W end-if\ndisplay "1 " A " " B', attr=attr))
w('second_thread_A', 'process thread\n' + open(f'{D}/second_recursive_A.cbl').read())
w('second_cancel_A', main('call "S" using x n\ncancel "S"\nmove 1 to n\ncall "S" using x n') + sub('01 C1 pic x(4).\n01 n1 pic 9.\n01 A pic x(4).', 'C1 n1', 'if n1 = 0 set address of A to address of W end-if\ndisplay "A " A'))
# A without a pointer: RETURNING, functions, methods
RL = '01 A pic x(4).\n01 B redefines A pic x(4).\n01 C1 pic x(4).'
for who in ('A', 'B'):
    w(f'ret_{who}', f'identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 x pic x(4).\nprocedure division.\ncall "R" returning x goback.\nend program M.\nidentification division.\nprogram-id. R.\ndata division.\nworking-storage section.\n01 W pic x(4) value "WXYZ".\nlinkage section.\n{RL}\nprocedure division returning A.\nset address of {who} to address of W\ndisplay A " " B\ngoback.\nend program R.\n')
    w(f'func_{who}', f'identification division.\nfunction-id. F.\ndata division.\nworking-storage section.\n01 W pic x(4) value "WXYZ".\nlinkage section.\n01 x1 pic x(4).\n01 A pic x(4).\n01 B redefines A pic x(4).\nprocedure division using x1 returning A.\nmove x1 to A\nset address of {who} to address of W\ndisplay "in " A " " B\ngoback.\nend function F.\nidentification division.\nprogram-id. M.\nenvironment division.\nconfiguration section.\nrepository.\nfunction F.\ndata division.\nworking-storage section.\n01 x pic x(4) value "abcd".\nprocedure division.\ndisplay "ret " F(x)\ngoback.\nend program M.\n')
    w(f'meth_{who}', f'identification division.\nclass-id. K inherits Base.\nenvironment division.\nconfiguration section.\nrepository.\nclass Base is "java.lang.Object".\nidentification division.\nobject.\nprocedure division.\nidentification division.\nmethod-id. "m1".\ndata division.\nworking-storage section.\n01 W pic x(4) value "WXYZ".\nlinkage section.\n01 A pic x(4).\n01 B redefines A pic x(4).\nprocedure division using A.\nset address of {who} to address of W\ndisplay A " " B\ngoback.\nend method "m1".\nend object.\nend class K.\n')
print(len(os.listdir(D)))
