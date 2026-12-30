       identification division.
       program-id. k.
       data division.
       working-storage section.
       01 g3.
          02 kc pic 99 comp value 98.
       01 kn pic 99 comp value 1.
       01 k3 pic s9(3) comp value 998.
       01 t pic x(101) value all "a".
       01 y pic x(200).
       01 kl pic 9(5).
       procedure division.
           inspect t(1:4) tallying kc for all "a"
           inspect t(1:4) tallying k3 for all "a"
           string t delimited by size into y with pointer kn
           display kc " " kn " " k3
           move kc to kl display kl
           stop run.
