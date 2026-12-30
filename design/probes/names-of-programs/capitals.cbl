      $set case
       program-id. M.
       data division.
       procedure division.
       call "SUB" on exception display "none" end-call
       call "sub" on exception display "none" end-call
       stop run.
       end program M.
       program-id. SUB.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "SUB N=" n
       exit program.
       end program SUB.
