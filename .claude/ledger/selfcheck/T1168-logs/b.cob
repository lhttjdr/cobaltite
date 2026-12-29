       identification division.
       program-id. b.
       data division.
       working-storage section.
       01 g1. 02 a pic s99 comp-3.
       01 g1x redefines g1 pic xx.
       01 g2. 02 b pic s99 comp value -5.
       01 g3. 02 c pic 99 comp.
       01 g3x redefines g3 pic x.
       01 g4. 02 d pic 9p comp value 10.
       01 g4x redefines g4 pic x.
       01 g5. 02 e pic s9v9 comp value 1.
       01 g5x redefines g5 pic x.
       01 g6. 02 f pic 99.
       01 g7. 02 h pic 99 comp-3.
       01 g7x redefines g7 pic xx.
       01 x pic x(4) value "aaaa".
       01 y pic x(12).
       01 p pic 99.
       01 w pic 99.
       01 z pic xx.
       procedure division.
      *    negative pointer with a digit in the half byte
           move x"105D" to g1x
           string "a" delimited by size into y with pointer a
             on overflow display "ovf " no advancing end-string
           display "a " function hex-of(g1) " " a
           move x"105D" to g1x
           unstring x delimited by "," into z with pointer a
             on overflow display "ovf " no advancing end-unstring
           display "a " function hex-of(g1) " " a
           string "a" delimited by size into y with pointer b
             on overflow display "ovf " no advancing end-string
           display "b " b
      *    negative tally through half byte
           move x"105D" to g1x
           inspect x tallying a for all "a"
           display "a tally " function hex-of(g1) " " a
           move x"105D" to g1x
           inspect x tallying a for all "z"
           display "a tally 0 " function hex-of(g1)
           move x"103F" to g7x
           inspect x tallying h for all "z" h for all "a"
           display "h two " function hex-of(g7)
      *    display with P and V
           move x"7F" to g4x display "9p comp " d
           move x"7F" to g5x display "s9v9 comp " e
           move x"85" to g5x display "s9v9 comp " e
      *    pointer is a receiving field
           move 1 to p
           unstring "07,b" delimited by "," into p z with pointer p
           display "p " p " " z
           move 1 to p
           unstring "abc" delimited by "," into z count in p
             with pointer p
           display "p count " p
           move 98 to p
           unstring "a,b,c" delimited by "," into z z z
             tallying in p
           display "p tal " p
           move 1 to p
           unstring "a,b,c" delimited by "," into z z z
             with pointer p tallying in p
           display "p both " p
           move 7 to w
           string w delimited by size "bc" delimited by size
             into y with pointer w
             not on overflow display "not ovf " no advancing end-string
           display "w " w " " y
           goback.
