       identification division.
       program-id. a.
       data division.
       working-storage section.
       01 g1. 02 a pic 9(5) comp value 99999.
       01 g2. 02 b pic s9(9) comp value 999999999.
       01 g3. 02 c pic 9(10) value 9999999999.
       01 g4. 02 d pic 9(10) comp-3 value 9999999999.
       01 g5. 02 e pic 9(9) comp-3 value 999999999.
       01 g6. 02 f pic 9(18) comp-3 value 999999999999999999.
       01 g7. 02 h pic 9(18) value 999999999999999999.
       01 g8. 02 i pic 9(18) comp value 999999999999999999.
       01 g9. 02 j pic 9(9) comp-5 value 999999999.
       01 ga. 02 k binary-long value 2147483646.
       01 gb. 02 l pic 9(20) value 99999999999999999999.
       01 gc. 02 m pic 9(20) comp-3 value 99999999999999999999.
       01 gd. 02 n binary-long unsigned value 4294967294.
       01 ge. 02 o binary-double value 9223372036854775806.
       01 gf. 02 p pic 9(6) comp-6 value 999999.
       01 gh. 02 q pic 9(5) comp-6 value 99999.
       01 gi. 02 r pic s9(6) comp-3 value 999999.
       01 x pic x(4) value "aaaa".
       procedure division.
           inspect x tallying a for all "a" b for all "b" 
           inspect x tallying b for all "a"
           inspect x tallying c for all "a"
           inspect x tallying d for all "a"
           inspect x tallying e for all "a"
           inspect x tallying f for all "a"
           inspect x tallying h for all "a"
           inspect x tallying i for all "a"
           inspect x tallying j for all "a"
           inspect x tallying k for all "a"
           inspect x tallying l for all "a"
           inspect x tallying m for all "a"
           inspect x tallying n for all "a"
           inspect x tallying o for all "a"
           inspect x tallying p for all "a"
           inspect x tallying q for all "a"
           inspect x tallying r for all "a"
           display "a " function hex-of(g1) " " a
           display "b " function hex-of(g2) " " b
           display "c " c
           display "d " function hex-of(g4)
           display "e " function hex-of(g5)
           display "f " function hex-of(g6)
           display "h " h
           display "i " function hex-of(g8) " " i
           display "j " function hex-of(g9)
           display "k " function hex-of(ga) " " k
           display "l " l
           display "m " function hex-of(gc)
           display "n " function hex-of(gd) " " n
           display "o " function hex-of(ge) " " o
           display "p " function hex-of(gf)
           display "q " function hex-of(gh)
           display "r " function hex-of(gi)
           goback.
