from lib2 import *
S=lambda l,u,b,n='S',e='goback': f'identification division.\nprogram-id. {n}.\ndata division.\nworking-storage section.\n01 z pic x.\nlinkage section.\n{l}\nprocedure division{u}.\n{b}\n{e}.\nend program {n}.\n'
M=lambda ws,b: f'identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{ws}\nprocedure division.\n{b}\nstop run.\nend program M.\n'
CM=lambda ws,b: M(ws,b).replace('stop run.\n','')
L='01 p pic 9(3).'+red
# as a number BY CONTENT by the header (program prototype in the same source), and AS
three('content',M('01 a pic 9(5) comp-3 value 123.','call "S" using by content a').replace('comp-3 ','')+S(L,' using p','display "[" p "]"'))
three('value',M('01 a pic s9(4) comp-5 value 123.','call "S" using by value a')+S('01 p pic s9(4) comp-5.\n01 q redefines p pic x(4).',' using by value p','display "[" p "]"'))
three('entry',M('01 a pic 9(3) value 123.','call "S"\ncall "E" using a')+S(L,'','goback.\nentry "E" using p.\ndisplay "[" p "]"'))
three('func','identification division.\nfunction-id. F.\ndata division.\nlinkage section.\n'+L+'\n01 r pic x(3).\nprocedure division using p returning r.\nmove p to r\ngoback.\nend function F.\nidentification division.\nprogram-id. M.\nenvironment division.\nconfiguration section.\nrepository.\n function F.\ndata division.\nworking-storage section.\n01 x pic x(3).\n01 a pic 9(3) value 123.\nprocedure division.\nmove F(a) to x\ndisplay "[" x "]"\nstop run.\nend program M.\n')
# CHAIN: remedies and neighbours
three('rem-swap',CM('01 a pic 9(3) value 123.','chain "S" using a.')+S('01 q pic x(10).\n01 p redefines q pic 9(3).',' using q','display "[" p "][" q "]"',e='stop run'))
three('rem-long',CM('01 a pic x(10) value "123ABCDEFG".','chain "S" using a.')+S('01 q pic x(10).\n01 p redefines q pic 9(3).',' using q','display "[" p "][" q "]"',e='stop run'))
three('shorter',CM('01 a pic x(5) value "abcde".','chain "S" using a.')+S('01 p pic x(5).\n01 q redefines p pic x(2).',' using p','display "[" p "][" q "]"',e='stop run'))
three('two',CM('01 a pic 9(3) value 123.\n01 b pic x(4) value "wxyz".','chain "S" using a b.')+S(L+'\n01 r pic x(4).',' using p r','display "[" p "][" r "]"',e='stop run'))
three('both',CM('01 a pic 9(3) value 123.\n01 b pic x(4) value "wxyz".','chain "S" using a b.')+S(L,' using p q','display "[" p "][" q "]"',e='stop run'))
three('on',CM('01 a pic x(10) value "123ABCDEFG".','chain "S" using a.')+S('01 p pic x(3).'+red,' using p','chain "T" using q',e='stop run')+S('01 t pic x(10).',' using t','display "[" t "]"','T','stop run'))
three('call-on',CM('01 a pic x(3) value "abc".','chain "S" using a.')+S('01 p pic x(3).'+red,' using p','call "U" using p',e='stop run')+S('01 t pic x(10).',' using t','display "[" t(1:3) "]"\ndisplay "[" t "]"','U'))
three('odo',CM('01 a pic x(5) value "3abcd".','chain "S" using a.')+S('01 p.\n 05 n pic 9.\n 05 t pic x occurs 1 to 5 depending on n.\n01 q redefines p pic x(10).',' using p','display "[" p "]"',e='stop run'))
three('part',CM('01 a pic x(3) value "abc".','chain "S" using a.')+S('01 p pic x(3).'+red,' using p','display "[" q(1:3) "]"\nmove "ABCDEFGHIJ" to q\ndisplay "[" p "]"',e='stop run'))
