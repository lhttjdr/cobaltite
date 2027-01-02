$set arithmetic"rocket"
identification division.
program-id. rocket.
data division.
working-storage section.
01 n pic 9(38).
01 d pic 9(7)v9(5).
procedure division.
    compute n = function factorial(34) / 10 + function combined-datetime(3067671 0)
    display "N " n
    compute d = function combined-datetime(151069 86400)
    display d
    stop run.
