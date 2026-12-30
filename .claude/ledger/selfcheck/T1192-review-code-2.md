# T1192, code review 2 (b3038e6fc plus the uncommitted diff, rows.rs aece960a, password.rs b45a7ff5, CobolSql.java 93aa42f7): RETURN for words only, the code passes
Read: rows.rs and password.rs whole, the values part of CobolSql.java, the diff of description, interp, semantics and tests, design, the English guide. Tried: the author's compiled readers of 17:34 (sources unchanged since, checksums as in rust-against-java.log). Nothing built. NOT run by anybody with this code: interp, the Java programs, json, graph, precheck.

## Holds the run (words, no code; no second review by me needed)
1. **A password is shown and the guide does not name it** (tried): one in a URL outside of SOAPHTTPNC and SOAPHTTPNV: `SELECT A FROM T WHERE URL = 'http://U:Secret9@H/P'`, `INSERT INTO T VALUES ('http://U:...@H/P')`, `EXEC MINE 'http://U:...@H/P'`. The test data have it as shown (sqlserver-db2-texts.txt:397). Add it to the list "Shown as it is" of sql.md in en, zh and ja (or hide it, then with a row).
2. **Two sentences of design/openesql-passwords.md are not true**, both of the old reader:
   - Known limits: "A URL which is cut before its `@` has no user, and is shown." `SELECT SOAPHTTPNC('http://U:Secret9` gives `'***`; what is shown is the URL of point 1, cut or not.
   - Table of texts, the record of the statements: names `in_marked_values`, which is gone.
   Search for the names of what was taken out in design, guide and comments once more.

## The four points of review 1
1. Values: met by reading. `in_values(text, executed, values)` is asked by the record (sql.rs:3135) and by `find_answer` (8745), in Java 7541 and 18828; a text known in part, descriptor and SQLDA are covered, as names are not looked at. I found no third message with a value which can be a password: GET DIAGNOSTICS has the number of a record, `call_of` does not repeat a literal. The test (cases.rs, values_given_to_a_statement_with_a_password_are_not_shown) covers each case; it decides tomorrow.
2. Rust and Java: 100000 new random texts with U+0085, U+00A0, U+001C, U+180E, U+2028, U+200B, plane 2, other digits and `ı ſ ﬁ`: 0 differ.
3. Time: 26 further kinds of 1 MB (dots, `(SECRET 'p' `, host variables with indicators, doubled quotes, braces, IDENTIFIED BY ... REPLACE, open comments, CJK): Rust at most 0.3 s and Java at most 2.4 s above or with the start, all the same in both, no crash. Depth is limited to 12.
4. Self-check: the lines are corrected; raw `s.text` is in no message any more.
- The doubt about COPY and REPLACE: answered, with a test.

## Holds
- What is executed or sent is unchanged: `s.text`, the text for the database and `last_statement` are not touched; odbc.rs changes a message only.
- Changed expectations of older tests: each has its reason in reply-4.

## Binding for the commit, does not hold the run
- `in_comment` reads 512 bytes from each clause: if an apostrophe before it spoils the reading of the whole comment, a password which goes on behind the 512th byte is shown from there (by reading). End the piece at the end of the literal, or hide a literal which is cut to its real end; a row for it.
- The two new tests with a limit of time (300 s in Java) hide a return to quadratic time on small parts; compare 256 KB with 1 MB instead, or lower the limit after the first run.
