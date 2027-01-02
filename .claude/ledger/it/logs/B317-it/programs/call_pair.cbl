identification division.
program-id. mainp.
data division.
working-storage section.
01 n pic 9(38).
01 d pic 9(7)v9(5).
procedure division.
    compute n = function factorial(34) / 10
    display "MAIN " n
    call "subp" using n
    display "AFTER " n
    compute d = function combined-datetime(3067671 0)
    display "DATE " d
    stop run.
end program mainp.

identification division.
program-id. subp.
data division.
linkage section.
01 p pic 9(38).
procedure division using p.
    display "SUB " p
    compute p = function factorial(33)
    goback.
end program subp.
