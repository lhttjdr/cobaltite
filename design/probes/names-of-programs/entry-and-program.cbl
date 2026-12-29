      $set case
       program-id. M.
       data division.
       procedure division.
       call "sub"
       call "SUB" on exception display "none" end-call
       stop run.
       end program M.
       program-id. sub.
       data division.
       procedure division.
       display "s"
       goback
       entry "SUB"
       display "e"
       goback.
       end program sub.
