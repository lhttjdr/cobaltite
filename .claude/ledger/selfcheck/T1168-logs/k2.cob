       identification division.
       program-id. k2.
       data division.
       working-storage section.
       01 g3.
          02 kc pic 9(4) comp.
       01 g3x redefines g3 pic xx.
       procedure division.
           move x"FFFE" to g3x
           display kc
           stop run.
