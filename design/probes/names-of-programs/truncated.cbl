      $set case trunccallname"8"
       program-id. M.
       data division.
       procedure division.
       call "abcdefghij" on exception display "none" end-call
       stop run.
       end program M.
       program-id. abcdefghij.
       data division.
       working-storage section.
       01 n pic 9 value 0.
       procedure division.
       add 1 to n
       display "abcdefghij N=" n
       exit program.
       end program abcdefghij.
