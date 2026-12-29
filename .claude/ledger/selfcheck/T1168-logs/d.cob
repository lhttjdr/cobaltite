       identification division.
       program-id. d.
       data division.
       working-storage section.
       01 g3. 02 c pic 99 comp.
       01 g3x redefines g3 pic x.
       01 g4. 02 d pic 9p comp.
       01 g4x redefines g4 pic x.
       01 g5. 02 e pic s9v9 comp.
       01 g5x redefines g5 pic x.
       procedure division.
           move x"66" to g3x display "99 " c
           move x"7F" to g4x display "9p " d
           move x"7F" to g5x display "s9v9 " e
           move x"85" to g5x display "s9v9 " e
           goback.
