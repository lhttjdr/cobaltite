      $set case
       program-id. M.
       procedure division.
       call "in1"
       call "IN1"
       stop run.
       program-id. in1.
       procedure division.
       display "a"
       exit program.
       end program in1.
       program-id. "IN1".
       procedure division.
       display "b"
       exit program.
       end program "IN1".
       end program M.
