      $set foldcallname"LOWER"
       program-id. M.
       data division.
       working-storage section.
       01 p procedure-pointer.
       procedure division.
       set p to entry "SUB"
       call p on exception display "none" end-call
       stop run
       end program M.
       program-id. sub.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "sub N=" n
       goback
       end program sub.
