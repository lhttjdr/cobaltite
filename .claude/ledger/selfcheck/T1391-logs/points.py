from lib2 import *
S=lambda l,u,b,n='S',e='stop run',w='01 z pic x.': f'identification division.\nprogram-id. {n}.\ndata division.\nworking-storage section.\n{w}\nlinkage section.\n{l}\nprocedure division{u}.\n{b}\n{e}.\nend program {n}.\n'
CM=lambda ws,b: f'identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{ws}\nprocedure division.\n{b}\nend program M.\n'
Q=lambda p,q: f'01 p {p}.\n01 q redefines p {q}.'
def c(n,a,l,b,u=' using p',ops='a',w='01 z pic x.',pre=''): three(n,CM(a,pre+f'chain "S" using {ops}.')+S(l,u,b,w=w))
sh='display "[" p "][" q "]"'
c('p1-num','01 a pic 9(3) value 123.',Q('pic 9(3)','pic 9(10)'),'display "[" q "]"')
c('p1-comp5','01 a pic 9(4) value 12.',Q('pic 9(4) comp-5','pic 9(9) comp-5'),'display "[" q "]"')
c('p1-rem-swap','01 a pic 9(3) value 123.','01 q pic 9(10).\n01 p redefines q pic 9(3).','display "[" p "][" q "]"',' using q')
c('p1-rem','01 a pic 9(3) value 123.','01 p pic 9(3).','move p to n\ndisplay "[" n "]"',w='01 n pic 9(10).')
X=Q('pic x(3)','pic x(10)')
c('p2-x','01 a pic x(10) value "abcdefghij".',X,sh)
c('p2-x5','01 a pic x(5) value "abcde".',X,sh)
c('p2-grp','01 a.\n 05 a1 pic x(10) value "abcdefghij".',X,sh)
c('p2-grpnum','01 a.\n 05 a1 pic x(10) value "1234567890".',Q('pic 9(3)','pic x(10)'),sh)
c('p2-num-x','01 a pic s9(5) value -12.',Q('pic x(3)','pic x(5)'),sh)
c('p2-num-num','01 a pic 9(5) value 123.',Q('pic 9(3)','pic 9(5)'),sh)
c('p2-just','01 a pic x(10) value "abcdefghij".',Q('pic x(3) justified','pic x(10)'),sh)
c('p2-odo','01 n pic 9 value 5.\n01 a.\n 05 t pic x occurs 1 to 9 depending on n.',X,sh,pre='move all "ab" to a\n')
c('p2-part','01 n pic 9 value 6.\n01 a pic x(10) value "abcdefghij".',X,sh,ops='a(1:n)')
c('p4-occurs','01 a pic x(3) value "abc".','01 p occurs 3 pic x.\n01 q redefines p pic x(10).','display "[" p(1) "]"')
c('p4-addr','01 a pic x(3) value "abc".',X+'\n01 l pic x(3).','set address of l to address of p\ndisplay "[" l "]"')
for k,b in (('move','move all "Z" to q'),('string','string all "ZZZZZZZZZZ" delimited by size into q'.replace('all ','')),('init','initialize q'),('inspect','inspect q replacing all "a" by "b"')):
    c('p5-'+k,'01 a pic x(3) value "abc".\n01 b pic x(4) value "wxyz".',X+'\n01 r pic x(4).',b+'\ndisplay "[" p "][" r "]"',' using p r','a b')
    open('two.toml','w').write('format = 1\n[[parameters]]\nname = "P"\nvalue = "abc"\n[[parameters]]\nname = "R"\nvalue = "wxyz"\n')
    three('p5d-'+k,S(X+'\n01 r pic x(4).',' using p r',b+'\ndisplay "[" p "][" r "]"'),('--input','two.toml'))
