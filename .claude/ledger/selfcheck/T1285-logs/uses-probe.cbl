identification division.
program-id. M.
data division.
working-storage section.
01 h pic x(4) comp-5 value 0.
01 buf pic x(5).
procedure division.
call "CBL_READ_FILE" using h h h x"80" buf
display buf
stop run.
