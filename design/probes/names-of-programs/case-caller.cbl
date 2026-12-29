      $set case
       program-id. M.
       data division.
       procedure division.
       call "SUB"
       call "e" on exception display "none" end-call
       call "E" on exception display "none" end-call
       goback.
       end program M.
