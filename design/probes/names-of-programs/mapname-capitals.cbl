      $set case mapname
       program-id. M.
       data division.
       procedure division.
       call "SUB-1"
       stop run.
       end program M.
       program-id. sub-1.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "sub-1 N=" n
       exit program.
       end program sub-1.
