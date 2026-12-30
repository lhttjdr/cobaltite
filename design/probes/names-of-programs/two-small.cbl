      $set case
       program-id. M.
       data division.
       procedure division.
       call "SUB"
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
       program-id. Sub.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "Sub N=" n
       exit program.
       end program Sub.
