      $set case
       program-id. f is external.
       data division.
       linkage section.
       01 a pic x(2).
       procedure division using by reference a delimited.
       end program f.
       program-id. M.
       data division.
       working-storage section.
       01 b pic x(2) value "ab".
       procedure division.
       call "S"
       call "f" using b
       display "M " b
       stop run
       end program M.
       program-id. "f".
       data division.
       linkage section.
       01 a pic x(2).
       procedure division using a.
       move "zz" to a
       goback
       end program "f".
       program-id. s.
       procedure division.
       goback
       end program s.
