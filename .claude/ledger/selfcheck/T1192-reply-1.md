# T1192, reply to review 1 (b3038e6fc)
Missing dimension: **where the statement stands in the text**, and with it whether the reader gets the whole statement or a part. It decided by the first word of what it was given. selfcheck/T1192-matrix.tsv has the dimension; `combinations.rs` makes each combination in the tests of Rust and Java (about 30900 texts, 0 wrong).

1. Corrected. `NotUnderstood::text` finds the places in the whole statement and cuts then; messages of the IR about a part too. Each form went through unknown, format, ir, java, check --for, lint and export with its index.json (PWD-037).
2. Corrected. `begins` decides by each statement of a text, not by the first word; OPENQUERY and OPENROWSET have a query as an argument; so do host variables and `?` which hold a statement (PWD-028, 036).
3. Corrected: U&'...', BX'...', q'[...]', PWD in quotes, sp_addlogin;1, [a]]b'c] (PWD-029 to 032).
4. Corrected: a query stays readable in DECLARE CURSOR, OPEN FOR, a view, EXEC and OPENQUERY, and so do UPDATE and INSERT in a block (PWD-033).
5. Corrected: by the name, or by the use in the same text, over other variables, joined, and as a parameter of sp_executesql (PWD-034). Limits told in en, zh, ja: variables of PL/SQL and SQL PL, xp_cmdshell (PWD-035).
6. PWD-023 compiled is `read`.
