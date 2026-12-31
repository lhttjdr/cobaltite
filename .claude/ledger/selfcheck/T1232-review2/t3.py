s=open('mytry.py').read(); a,b=s.split("\nfor name, lines in CASES.items():\n")
a+='''
def call(e, n, size=3, read='GHIJKL', opt=()): return list(opt)+main_program(read, [f'MOVE {n} TO N', f"CALL 'SUB' USING {e}", "DISPLAY 'BACK'"]) + sub('SUB', size, ["DISPLAY A '|'"])
CASES = {
 'item-before-another': call('R1(2:N)', 1),
 'item-before-another-2': call('R1(3:N)', 1),
 'zero': call('R(1:N)', 0),
 'zero-ssrange': call('R(1:N)', 0, opt=['CBL SSRANGE']),
 'nine': call('R(1:N)', 9),
 'start-n-zero': call('R(N:2)', 0),
 'start-n': call('R(N:1)', 5),
 'zero-param': main_program('GHIJKL', ["CALL 'SUB' USING R1"]) + sub('SUB', 3, ['MOVE 0 TO N', "CALL 'SUB2' USING A(1:N)"], W) + sub('SUB2', 2, ["DISPLAY A '|'"]),
}
'''
exec(compile(a+"\nfor name, lines in CASES.items():\n"+b,'t','exec'))
