      $set case
       program-id. M.
       procedure division.
       call "SUB"
       display "end"
       stop run
       end program M.
       program-id. sub.
       procedure division.
       display "sub"
       goback
       end program sub.
       program-id. "SUB".
       environment division.
       configuration section.
       special-names.
           call-convention 1024 is rmconv.
       procedure division rmconv.
       display "SUB"
       goback.
       end program "SUB".
