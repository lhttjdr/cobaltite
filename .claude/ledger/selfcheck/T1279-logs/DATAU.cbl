       identification division.
       program-id. DATAU.
       data division.
       working-storage section.
       01 g pic x(9) value "undefined".
       01 n redefines g pic 9(9).
       01 m pic 9(9) value 0.
       procedure division.
       display "A"
       add n to m
       stop run.
