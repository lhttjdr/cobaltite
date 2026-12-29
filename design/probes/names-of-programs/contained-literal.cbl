      $set case
       program-id. M.
       procedure division.
       call "IN1" on exception display "none" end-call
       stop run.
       program-id. "In1".
       procedure division.
       display "in"
       exit program.
       end program "In1".
       end program M.
