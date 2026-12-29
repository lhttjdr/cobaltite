      $set case
       program-id. M.
       data division.
       procedure division.
       call "sub"
       call "Sub"
       stop run.
       end program M.
       program-id. x as "Sub".
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "Sub N=" n
       exit program.
       end program x.
