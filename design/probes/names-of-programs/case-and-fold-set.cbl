      $set case foldcallname"UPPER"
       program-id. M.
       data division.
       working-storage section.
       01 p procedure-pointer.
       procedure division.
       set p to entry "SUB"
       call p
       set p to entry "sub"
       call p
       stop run.
       end program M.
       program-id. sub.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "sub N=" n
       exit program.
       end program sub.
