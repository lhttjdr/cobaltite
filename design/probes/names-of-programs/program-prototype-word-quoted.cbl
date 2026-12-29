      $set case
       program-id. pp is prototype.
       procedure division.
       end program pp.
       program-id. M.
       environment division.
       configuration section.
       repository.
           program pp.
       procedure division.
       call pp
       stop run.
       end program M.
       program-id. "pp".
       procedure division.
       display "sub"
       goback
       end program "pp".
