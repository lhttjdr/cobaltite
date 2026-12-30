# Passwords in the statements of SQL Server and Db2

Cases: [cases/openesql-passwords.tsv](cases/openesql-passwords.tsv), `PWD-`. What a user sees: [sql.md](../docs/using/input/sql.md#passwords-in-statements). The passwords of `CONNECT` and of the statements of Oracle are in [procobol-statements.md](procobol-statements.md) (PST-396 to PST-398).

## Purpose and limits

What is shown of a statement has `***` for its password; what is executed, and compared with the answers of a description, is the text as it is. No text tells for which database it is, so each is read for Oracle, SQL Server and Db2, whatever `kind` says. PostgreSQL, MySQL and Db2 for i are not read yet: their references were not searched for it.

## Parts

| Part | Where |
| --- | --- |
| The rows: which clause, option, parameter, function and procedure has a password, and at which argument, each with its page | `crates/cobaltite-core/src/password/rows.txt` |
| The reader | `crates/cobaltite-core/src/password/rows.rs`; `SecretRows` of `CobolSql.java`, which has the same rows as a text block |
| The join with `CONNECT` and the statements of Oracle, and the places in values | `parts`, `in_statement`, `in_values`, `in_used_values`, `in_marked_values` of `password.rs`; `secretParts`, `withoutPassword`, `withoutPasswords`, `withoutUsedPasswords`, `withoutMarkedPasswords` |

Every output with the text of a statement asks `password.rs` or its twin:

| Output | Where it asks |
| --- | --- |
| messages before the run (`run`, `compile`, `java`, `check --for`, `ir`) | `without_passwords`, `error` and `shortened` of `cobaltite-ir/src/syntax.rs` |
| what the grammar did not know: `unknown`, `format`, the messages "not understood", the index and the desktop application | `NotUnderstood::text` of `cobaltite-semantics/src/syntax.rs` |
| `ir` | `show.rs` of `cobaltite-ir` |
| comments of the Java translation | `sql.rs` of `cobaltite-java` |
| comments of the program which the Java translation keeps | `Comments::of` of `cobaltite-java/src/comments.rs`, by `in_comment` |
| messages of the run, native programs too, and in Java | `short` of `cobaltite-description/src/sql.rs`; `shortly` |
| the record of the statements: `run --json`, `sql`, the list of the desktop application | `cobaltite-interp/src/sql.rs`, `in_values` and `in_marked_values` in `cobaltite-description/src/sql.rs`; `record` in Java |
| PREPARE and EXECUTE IMMEDIATE in `sql` | `print_program` of `cobaltite-cli/src/sql.rs` |
| the warning about a COPY which cannot be parsed, as `COPY INTO` of Transact-SQL | `preprocessing/copy_include.rs` of `cobaltite-parser` |
| columns 73 to 80 of EXEC SQL in `lint` (SQL008), which can end a password | `identification_area` of `cobaltite-lint/src/rules/sql.rs` |
| the graph of `analyze` | `without_passwords` of `cobaltite-graph/src/lib.rs` |

`parse` and `query` give the source itself, and the class of a translated program the statement which it executes. `check` without `--for`, the other rules of `lint`, `flow`, `uses`, `layout`, `dialects` and the trace of the flow have no text of a statement. The language server sends the messages of `check` and `lint`, the names under the pointer, and nothing else of a statement. The HTML report of the coverage has the source.

## Steps

1. A text without any name of the rows is not read.
2. It is cut into pieces: words, literals and names in quotes or brackets, host variables, and single marks. Comments are passed.
3. Each piece belongs to a query or a change of rows, or to another statement (`begins`): `SELECT`, `INSERT`, `UPDATE`, `DELETE`, `MERGE`, `VALUES` and `FETCH` begin the one, `CREATE`, `ALTER`, `EXEC`, `DECLARE` and the like the other, wherever they stand, as Transact-SQL needs no `;` between two. A `;` ends both, and after a parenthesis it is as before it.
4. `NAME = value` (`assigned`), `NAME 'value'` (`option`), `@..PART.. = value` (`parameter`), `NAME(...)` (`function`) and `EXEC NAME ...` or `CALL NAME(...)` (`procedure`) give the places of the passwords. An argument by its name (`@rolename = 'R'`) has no place.
5. Literals which `+` or `||` joins, with what stands between them, are put together to one text, and that is read by step 2 again, but not in a query. So is the query of `OPENQUERY` and `OPENROWSET`. Each character keeps its place in the statement, so a password over several literals, or with a host variable in it, is found. `CHAR(39)` and `CHR(39)` are a quote; a function is what its arguments are.
6. The name of a variable of Transact-SQL at the place of a password (`@P`) is kept, and the text is read again: the value which that variable gets is a password too, or a connection string, until no new one is found. What `SELECT @S = '...'` gives is read as a statement.
7. The places are joined with those of the statements of Oracle.

## Decisions

- **`NAME = value` and dynamic texts are not read in a query or a change of rows**, also in `DECLARE CURSOR` and a block: there `PASSWORD` is a column of the program. `WITH PASSWORD =`, `BY PASSWORD =`, functions and `@` parameters are read everywhere.
- **A part of a statement is cut from the whole one** (`without_passwords` of cobaltite-semantics): `'U'; 'p'` alone does not tell that it is of `OPENROWSET`.
- **A comment in a comment** is one of SQL Server and Db2. Where they do not close evenly, the first end counts, as in Oracle.
- **An argument is hidden whole**: each literal and host variable in it, also within another function.
- **A word without quotes** is hidden after `NAME =`, after `AUTHORIZATION a PASSWORD` and as an argument of a procedure; not a variable (`@P`), `?`, `NULL` or `DEFAULT`. In a function a word is a column, but one with `0x` is a hash.
- **Too much rather than too little**: a flag such as `@encrypted_password = 1`, and `PASSWORD 'Y'` of a server option of Db2, are hidden.
- **In a comment of the program** a whole `EXEC SQL ... END-EXEC` is a statement. In the rest only a literal is hidden: "identified by name" are words of a person.
- **The number of the graph format stays**: a result is corrected, and no shape is new. The guide says to write old graphs anew.

## Refusals

None: nothing is refused, and nothing is executed in another way.

## Known limits

- A URL which is cut before its `@` has no user, and is shown.
- A variable of PL/SQL or SQL PL, and the command of `xp_cmdshell`, tell nothing of a password in them.
- What a host variable of COBOL joins to another (`EXECUTE IMMEDIATE :A || :P`) is not known in the text, as for Oracle.
