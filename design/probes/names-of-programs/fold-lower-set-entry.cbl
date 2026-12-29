      $set foldcallname"LOWER"
       program-id. M.
       data division.
       working-storage section.
       01 p procedure-pointer.
       procedure division.
       call "sub"
       set p to entry "ent"
       call p
       set p to entry "ENT"
       call p
       stop run.
       end program M.
       program-id. sub.
       procedure division.
       display "s"
       goback.
       entry "Ent".
       display "e"
       goback.
       end program sub.
