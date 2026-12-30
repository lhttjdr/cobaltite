# T1209 review points: two SELECTs of one run on an indexed file, IBM and ISO:1985 (written with the first code review, 2026-12-30)

From tasks/T1209, design/files-between-runs.md "Other dialects: two SELECTs of one run", P11 to P13 of T0702-points.md. P5 to P7 were found in the review of the code and could have been named before.

P1 F and G I-O, each changes another record, both CLOSE orders, run, compiled, Java: both changes in the file; GnuCOBOL as cobc (the last CLOSE wins).
P2 G reads by key and in sequence what F wrote, rewrote or deleted, before and after the CLOSE of F; REWRITE of a record deleted meanwhile is UFI028, at the default and at unguaranteed.
P3 The alternate keys in another order: each READ uses the index of its own key, also in a file with ORDERS in front, after the CLOSE of the maker, and after another run made the file anew.
P4 OPEN OUTPUT beside a reader, beside a writer, and twice: which records does each SELECT see, what is in the file, and does a third OPEN find the store (stamp)?
P5 OPEN OUTPUT G with other keys or another record length beside F INPUT (FI GO; a program which converts a file): 00 or 39? Design, guide, row and code say the same.
P6 One run, F and G by two names: a symbolic link, and a hard link: is a change lost without a word, and does the guide say so?
P7 The second OPEN fails (39, 37) after the lock of the run was made exclusive for it: can another run still open the file INPUT beside F INPUT?
P8 39 only for the second OPEN while one can write; a SELECT open alone, and two which only read, get 00; DUPLICATES alone is no conflict.
