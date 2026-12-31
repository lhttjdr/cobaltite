       identification division.
       program-id. PATHN.
       environment division.
       input-output section.
       file-control.
       select f assign to "not supported: x.dat"
           organization line sequential.
       data division.
       file section.
       fd f.
       01 r pic x(10).
       procedure division.
       display "A"
       open input f
       stop run giving 5.
