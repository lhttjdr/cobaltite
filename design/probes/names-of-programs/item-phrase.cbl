      $set case
       program-id. M.
       data division.
       working-storage section.
       01 x pic x(8).
       procedure division.
       move "SUB" to x
       call x on exception display "none" end-call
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
