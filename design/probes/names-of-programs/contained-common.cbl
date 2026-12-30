      $set case
       program-id. M.
       procedure division.
       call "A1"
       stop run.
       program-id. A1.
       procedure division.
       call "b1"
       exit program.
       end program A1.
       program-id. B1 is common.
       procedure division.
       display "b"
       exit program.
       end program B1.
       end program M.
