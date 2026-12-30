      $set case
       program-id. M.
       procedure division.
       call "A1"
       stop run.
       program-id. A1.
       procedure division.
       call "sub"
       exit program.
       end program A1.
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
