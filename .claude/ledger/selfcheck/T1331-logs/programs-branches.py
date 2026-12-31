exec(open('mk.py').read())
def blk(x,y,z='',o='>>IF',m='>>ELSE',e='>>END-IF',i=a): return i+o+' __unix DEFINED\n'+x+i+m+'\n'+y+i+e+'\n'+z
D=lambda v: a+'>>DEFINE X AS '+v+'\n'
IFX=a+'>>IF X = 1\n'+d('one')+a+'>>ELSE\n'+d('two')+a+'>>END-IF\n'
Q={'bdef':pr(blk(D('1'),D('2'))+IFX),'bdefd':pr(blk(D('1'),D('2'),o='$IF',m='$ELSE',e='$END',i='      ')+IFX),
'bdefo':pr(blk(D('1'),d('w'))+a+'>>IF X DEFINED\n'+d('x')+a+'>>END-IF\n'),
'bdefs':pr(blk(D('1'),D('1'))+IFX),
'duse':pr(D('__unix')+IFX),'dused':pr(D('__unix')+a+'>>IF X DEFINED\n'+d('x')+a+'>>END-IF\n'),
'bset':pr(blk('      $SET CONSTANT K(1)\n','      $SET CONSTANT K(2)\n')+'      $IF K = 1\n'+d('one')+'      $ELSE\n'+d('two')+'      $END\n'),
'bhead':h+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'+blk(a+'01 X PIC X(3)\n',a+'01 X PIC X(5)\n',s+'VALUE "abc".\n')+a+'PROCEDURE DIVISION.\n'+s+'DISPLAY X.\n'+s+'GOBACK.\n',
'berr':pr(blk(a+'>>IF NOVAR = 1\n'+d('n')+a+'>>END-IF\n',d('w'))),
'bif':pr(s+'IF 1 = 1\n'+blk(s+'DISPLAY "u" END-IF.\n',s+'DISPLAY "w" END-IF.\n')),
'b78':h+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'+blk(a+'78 K VALUE 1.\n',a+'78 K VALUE 2.\n')+a+'PROCEDURE DIVISION.\n'+'      $IF K = 1\n'+d('one')+'      $ELSE\n'+d('two')+'      $END\n'+s+'GOBACK.\n',
'bcopy':pr(blk(s+'COPY NOTHERE.\n',d('w'))),
}
for n,t in Q.items(): open(n+'.cbl','w').write(t)
Q2={'bsyn':h+a+'DATA DIVISION.\n'+a+'WORKING-STORAGE SECTION.\n'+a+'01 X PIC X VALUE "x".\n'+blk(a+'PROCEDURE DIVISION.\n'+s+'DISPLAY "u".\n',a+'PROCEDURE DIVISION.\n'+s+'DISPLAY "w".\n')+s+'GOBACK.\n',
'bid':a+'IDENTIFICATION DIVISION.\n'+blk(a+'PROGRAM-ID. T.\n',a+'PROGRAM-ID. T IS INITIAL.\n')+a+'PROCEDURE DIVISION.\n'+d('p')+s+'GOBACK.\n',
'bend':pr(s+'IF 1 = 1\n'+blk(s+'DISPLAY "u"\n',s+'DISPLAY "w"\n'+s+'ELSE\n'+s+'DISPLAY "n"\n')+s+'ELSE DISPLAY "z" END-IF.\n'),
'bout':pr(blk(d('u'),d('w'))+s+'THIS IS NOT COBOL.\n')}
for n,t in Q2.items(): open(n+'.cbl','w').write(t)
