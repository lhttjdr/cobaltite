      $set case
       program-id. M.
       procedure division.
       call "sub"
       stop run.
       program-id. SUB.
       procedure division.
       display "inner"
       exit program.
       end program SUB.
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
