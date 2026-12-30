       identification division.
       program-id. m.
       data division.
       working-storage section.
       01 g1. 02 na pic 9(4) comp-3 value 2345.
       01 n5 pic 9(5) comp-3 value 2345.
       01 nz pic 9(4) value 2345.
       01 n8 pic 9(4) comp value 2345.
       procedure division.
           add 1.5 to na rounded
           add 1.5 to n5 rounded
           add 1.5 to nz rounded
           display na " " n5 " " nz
           subtract 2147483648 from n5
           display n5
           stop run.
