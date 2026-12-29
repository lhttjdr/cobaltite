      $set case
       program-id. M.
       data division.
       procedure division.
       call "s-1" on exception display "none" end-call
       call "S-1" on exception display "none" end-call
       stop run.
       end program M.
       program-id. s-1.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "s-1 N=" n
       exit program.
       end program s-1.
