       identification division.
       program-id. e.
       data division.
       working-storage section.
       01 p pic 99.
       01 z pic xx.
       01 g1. 02 a pic s99 comp-3.
       01 g1x redefines g1 pic xx.
       01 g1n redefines g1 pic s9(3) comp-3.
       01 y pic x(12).
       procedure division.
           move 1 to p
           unstring "a,b,c" delimited by "," into z z z
             with pointer p tallying in p
           display "p both " p
           move x"105D" to g1x
           string "a" delimited by size into y with pointer a
             on overflow display "ovf" end-string
           display "a " g1n
           goback.
