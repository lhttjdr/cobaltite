s=open('mytry.py').read(); a,b=s.split("\nfor name, lines in CASES.items():\n")
a+='''
def num(pic, body): return program('SUB', [], body, [f'01 A {pic}.'], ' USING A')
P = ['MOVE 2 TO N', "CALL 'SUB' USING R(1:N)", "DISPLAY 'BACK'"]
CASES = {
 'num-full': main_program('123456', P) + num('PIC 9(3)', ['DISPLAY A']),
 'num-space': main_program('12 456', P) + num('PIC 9(3)', ["DISPLAY 'IN'", 'IF A NUMERIC DISPLAY A ELSE DISPLAY "NOT" END-IF']),
 'num-space-add': main_program('12 456', P) + num('PIC 9(3)', ["DISPLAY 'IN'", 'DISPLAY A']),
 'comp3-space': main_program('123456', P) + num('PIC S9(5) COMP-3', ["DISPLAY 'IN'"," DISPLAY A"]),
 'shared': main_program('GHIJKL', ['MOVE 2 TO N', "CALL 'SUB' USING R(1:N) R"]) + program('SUB', [], ["MOVE 'Z' TO B(3:1)", "DISPLAY A '|'"], ['01 A PIC X(3).', '01 B PIC X(6).'], ' USING A B'),
}
'''
exec(compile(a+"\nfor name, lines in CASES.items():\n"+b,'t','exec'))
