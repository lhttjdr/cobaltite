       identification division.
       program-id. c.
       data division.
       working-storage section.
       01 a pic 9 value 9.
       01 b pic 99 comp value 98.
       01 c comp-1 value 5.
       01 x pic x(12) value "aaaaaaaaaaaa".
       01 y pic x(200).
       01 t pic x(101) value all "a".
       01 q pic 99 comp value 1.
       procedure division.
           inspect x(1:4) tallying a for all "a"
           inspect x(1:4) tallying b for all "a"
           string t delimited by size into y with pointer q
           display a " " b " " q
           goback.
