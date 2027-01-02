identification division.
program-id. screenmix.
data division.
working-storage section.
01 a pic x(3) value "abc".
01 n pic 9(38).
01 d pic 9(7)v9(5).
screen section.
01 s.
   05 line 26 col 1 pic x(3) using a.
procedure division.
    accept s
    compute n = function factorial(34) / 10
    display "N " n
    compute d = function combined-datetime(3067671 0)
    display "D " d
    stop run.
