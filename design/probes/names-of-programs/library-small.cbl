      $set case
       program-id. M.
       data division.
       working-storage section.
       01 a pic x.
       01 b pic x.
       procedure division.
       call "cbl_or" using a b by value 1
       stop run.
       end program M.
       program-id. cbl_or.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "cbl_or N=" n
       exit program.
       end program cbl_or.
