      $set case
       program-id. pp as "SUB" is prototype.
       procedure division.
       end program pp.
       program-id. M.
       environment division.
       configuration section.
       repository.
           program pp.
       procedure division.
       call pp on exception display "none" end-call
       stop run.
       end program M.
       program-id. sub.
       procedure division.
       display "sub"
       goback
       end program sub.
