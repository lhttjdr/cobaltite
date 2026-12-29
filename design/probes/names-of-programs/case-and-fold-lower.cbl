      $set case foldcallname"LOWER"
       program-id. M.
       data division.
       working-storage section.
       01 x pic x(8).
       procedure division.
       call "SUB"
       move "Sub" to x
       call x
       stop run.
       end program M.
       program-id. SUB.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "SUB N=" n
       exit program.
       end program SUB.
