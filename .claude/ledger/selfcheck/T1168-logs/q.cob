       identification division.
       program-id. q.
       data division.
       working-storage section.
       01 pq pic 9(12) value 4294967298.
       01 pc pic 9(12) comp value 4294967298.
       01 y pic x(4) value "----".
       procedure division.
           string "a" delimited by size into y with pointer pq
             on overflow display "ovf" end-string
           display y " " pq
           string "b" delimited by size into y with pointer pc
             on overflow display "ovf" end-string
           display y " " pc
           stop run.
