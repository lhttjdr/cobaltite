import json
cs = json.load(open('cases.json'))
ids = {c['id'] for c in cs}
STD = '''01 U pic x(3).
01 V pic 9(3).
01 C pic s9(4) comp-5.
01 H pic s9(4) comp.
01 K pic s9(3) comp-3.
01 G.
  05 G1 pic x(2) value "AB".
  05 G2 pic x(2).
  05 filler pic x(2).
01 T.
  05 E pic x(2) occurs 3.
01 P pointer.
01 S88 pic x.
  88 ON-S value "Y".
'''
HF = dict(opt='--directives HOSTFD', env='input-output section.\nfile-control.\nselect F assign to "f.dat" organization sequential.\n', files='fd F.\n01 RF pic x(4).\n')
def c(id, body, told, items=STD, ws='', env='', files='', link='', more='', tail='', input='', opt='', sect='', stdin='', proc='procedure division', stops=None, head='', exit=False):
    src = f'{head}identification division.\nprogram-id. M.\n' + (f'environment division.\n{env}' if env else '') + 'data division.\n' + (f'file section.\n{files}' if files else '') + f'working-storage section.\n01 W pic x(8) value "w".\n01 N pic s9(4) comp-5 value 2.\n01 Z pic -(6)9.\n{ws}local-storage section.\n{items}' + (f'linkage section.\n{link}' if link else '') + f'{sect}{proc}.\ndisplay "BEGIN".\n{body}\n' + ('stop run.\n' if not more else more) + tail
    return dict(id=id, src=src, told=told, input=input, opt=opt, stdin=stdin, stops=stops, exit=exit)
SUB = 'end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nlinkage section.\n01 L pic x(3).\nprocedure division using L.\ndisplay "[" L "]"\ngoback.\nend program SUB.\n'
SUB2 = STD + '01 U2 pic x(3).\n'
add = []
add.append(c('h-call-ref', 'call "SUB" using U display "DONE".', [], **HF, tail=SUB))
add.append(c('h-call-content', 'call "SUB" using by content U2 display "[" U2 "]".', ['U2'], items=SUB2, **HF, tail=SUB))
add.append(c('h-subscript', 'display "[" E2(C2) "]".', ['C2', 'E2'], items=STD + '01 T2.\n  05 E2 pic x(2) occurs 10000.\n01 C2 pic s9(4) comp-5.\n', **HF))
add.append(c('h-group', 'display "[" G "]".', ['G'], **HF))
add.append(c('q-initialize', 'initialize G display "[" G "]".', ['G']))
add.append(c('q-initialize-filler', 'initialize G with filler display "[" G "]".', []))
INV_ITEMS = '''       01 U PIC X(3).
       01 U2 PIC X(3).
       01 C PIC S9(4) COMP-5.
'''
INV_TAIL = '''       END PROGRAM M.
       IDENTIFICATION DIVISION.
       CLASS-ID. K INHERITS FROM Base.
       class-control.
           Base is class "base"
           K is class "k".
       OBJECT.
       METHOD-ID. "M1".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(3).
       PROCEDURE DIVISION USING BY REFERENCE L.
           DISPLAY "[" L "]"
           GOBACK.
       END METHOD "M1".
       METHOD-ID. "M2".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L2 PIC X(3).
       PROCEDURE DIVISION USING BY REFERENCE L2.
           DISPLAY "[" L2 "]"
           GOBACK.
       END METHOD "M2".
       METHOD-ID. "M3".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L3 PIC S9(4) COMP-5.
       PROCEDURE DIVISION USING BY VALUE L3.
           DISPLAY L3
           GOBACK.
       END METHOD "M3".
       END OBJECT.
       END CLASS K.
'''
def inv(id, calls, told):
    src = '''       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       class-control.
           K is class "k".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O USAGE OBJECT REFERENCE K.
       LOCAL-STORAGE SECTION.
''' + INV_ITEMS + '''       PROCEDURE DIVISION.
           INVOKE K "NEW" RETURNING O
''' + calls + '''           DISPLAY "AFTER"
           GOBACK.
''' + INV_TAIL
    return dict(id=id, src=src, told=told, input='', opt='', stdin='', stops=None, exit=False)
add.append(inv('k-invoke-ref', '           INVOKE O "M1" USING BY REFERENCE U\n', []))
add.append(inv('k-invoke-content', '           INVOKE O "M2" USING BY CONTENT U2\n', ['U2']))
add.append(inv('k-invoke-value', '           INVOKE O "M3" USING BY VALUE C\n', ['C']))
for k in add:
    if k['id'] not in ids:
        cs.append(k)
json.dump(cs, open('cases.json', 'w'), indent=0)
print(len(cs))
