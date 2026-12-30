       identification division.
       program-id. s.
       data division.
       working-storage section.
       01 np pic s99 comp-3 value -5.
       01 y pic x(4).
       01 n2 pic 99 comp.
       01 n2x redefines n2 pic x.
       01 c4 pic 9(4) comp.
       01 xx pic x(5).
       procedure division.
           string "a" delimited by size into y with pointer np
             on overflow display "ovf " np end-string
           move x"66" to n2x
           if n2 = 102 display "is 102" else display "is not" end-if
           move n2 to xx display "[" xx "]"
           move n2 to c4 display c4
           add 0 to n2 display n2
           move x"66" to n2x compute c4 = n2 + 1 display c4
           stop run.
