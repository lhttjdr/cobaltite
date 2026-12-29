      $set case
       program-id. M.
       procedure division.
       cancel "SUB"
       display "end"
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
       program-id. Sub.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "sub N=" n
       goback
       end program Sub.
