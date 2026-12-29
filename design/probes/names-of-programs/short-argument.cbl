      $set case
       program-id. M.
       data division.
       working-storage section.
       01 a pic x(2) value "ab".
       procedure division.
       call "SUB" using a
       stop run.
       end program M.
       program-id. sub.
       data division.
       linkage section.
       01 b pic x(5).
       procedure division using b.
       display b
       goback.
       end program sub.
