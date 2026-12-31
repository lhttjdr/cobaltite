s=open('mytry.py').read(); a,b=s.split("\nfor name, lines in CASES.items():\n")
a+='''
CASES = {
 'renames-shared': mainx('GHI', ['01 W.', '    05 W1 PIC X(2).', '    05 W2 PIC X(2).', '66 W66 RENAMES W1 THRU W2.'], ["MOVE 'WXYZ' TO W", "CALL 'SUB' USING W66 W66"]) + program('SUB', [], ["MOVE 'Q' TO A(1:1)", "DISPLAY B"], ['01 A PIC X(4).', '01 B PIC X(4).'], ' USING A B'),
 'comp-passed-on': mainx('GHI', ['01 W PIC S9(4) COMP VALUE 12.'], ["CALL 'SUB' USING W", 'DISPLAY W']) + program('SUB', [], ["CALL 'SUB2' USING A", 'ADD 1 TO A'], ['01 A PIC S9(4) COMP.'], ' USING A') + sub('SUB2', 6, ["DISPLAY 'IN'"]),
}
'''
exec(compile(a+"\nfor name, lines in CASES.items():\n"+b,'t','exec'))
