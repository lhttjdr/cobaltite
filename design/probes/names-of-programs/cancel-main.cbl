      $set case
       program-id. m.
       data division.
       procedure division.
       call "SUB2"
       stop run.
       end program m.
       program-id. SUB2.
       data division.
       procedure division.
       cancel "M"
       display "back"
       goback.
       end program SUB2.
