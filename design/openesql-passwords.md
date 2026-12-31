# Passwords in the statements of SQL Server and Db2

Cases: [cases/openesql-passwords.tsv](cases/openesql-passwords.tsv), `PWD-`. What a user sees: [sql.md](../docs/using/input/sql.md#passwords-in-statements). The passwords of `CONNECT` and of the statements of Oracle are in [procobol-statements.md](procobol-statements.md) (PST-396 to PST-398).

## Purpose and limits

What is shown of a statement has `***` for its password; what is executed, and compared with the answers of a description, is the text as it is. No text tells for which database it is, so each is read for Oracle, SQL Server and Db2, whatever `kind` says. PostgreSQL, MySQL and Db2 for i are not read yet: their references were not searched for it.

## Parts

| Part | Where |
| --- | --- |
| The rows: which clause, option, parameter, function and procedure has a password, each with its page, and which system procedure has none | `crates/cobaltite-core/src/password/rows.txt` |
| The reader | `crates/cobaltite-core/src/password/rows.rs`; `SecretRows` of `CobolSql.java`, which has the same rows as a text block |
| The join with `CONNECT` and the statements of Oracle, and the values of host variables | `parts`, `in_statement`, `in_statement_with`, `has_secret`, `in_values` of `password.rs`; `secretParts`, `withoutPassword`, `hasSecret`, `withoutPasswords` of `CobolSql.java` |

Every output with the text of a statement asks `password.rs` or its twin:

| Output | Where it asks |
| --- | --- |
| messages before the run (`run`, `compile`, `java`, `check --for`, `ir`) | `without_passwords`, `error` and `shortened` of `cobaltite-ir/src/syntax.rs` |
| what the grammar did not know: `unknown`, `format`, the messages "not understood", the index and the desktop application | `NotUnderstood::text` of `cobaltite-semantics/src/syntax.rs` |
| `ir` | `show.rs` of `cobaltite-ir` |
| comments of the Java translation | `sql.rs` of `cobaltite-java` |
| comments of the program which the Java translation keeps | `Comments::of` of `cobaltite-java/src/comments.rs`, by `in_comment` |
| messages of the run, native programs too, and in Java | `short` of `cobaltite-description/src/sql.rs`; `shortly` |
| the record of the statements: `run --json`, `sql`, the list of the desktop application | `cobaltite-interp/src/sql.rs`, `in_values` in `cobaltite-description/src/sql.rs`; `record` in Java |
| PREPARE and EXECUTE IMMEDIATE in `sql` | `print_program` of `cobaltite-cli/src/sql.rs` |
| the warning about a COPY which cannot be parsed, as `COPY INTO` of Transact-SQL | `preprocessing/copy_include.rs` of `cobaltite-parser` |
| columns 73 to 80 of EXEC SQL in `lint` (SQL008), which can end a password | `identification_area` of `cobaltite-lint/src/rules/sql.rs` |
| comments of the program in the class of the Java translation | `Comments::of` of `cobaltite-java/src/comments.rs` |
| the graph of `analyze` | `without_passwords` of `cobaltite-graph/src/lib.rs` |

Every output with the value of a host variable asks `in_values`, which gets the text of the statement, the text which it executes and all its values:

| Output | Where it asks |
| --- | --- |
| the record of the statements: `run --json`, `sql`, the desktop application | `Seen::values` in `cobaltite-description/src/sql.rs`; the texts beside them by `Seen::has_secret` in `cobaltite-interp/src/sql.rs` |
| the message that no answer fits the values | `find_answer` of `cobaltite-description/src/sql.rs` |

No other message shows a value which can be a password: the one about a literal with a direction in `CALL` (`odbc.rs`) does not repeat the literal.

`parse` and `query` give the source itself, and the class of a translated program the statement which it executes. `check` without `--for`, the other rules of `lint`, `flow`, `uses`, `layout`, `dialects` and the trace of the flow have no text of a statement. The language server sends the messages of `check` and `lint`, the names under the pointer, and nothing else of a statement. The HTML report of the coverage has the source.

## Steps

1. A text without any name of the rows, and without a word which executes something, is not read.
2. It is cut into pieces: words, literals, names in brackets, host variables, and single marks. Comments are passed. A space is what Unicode calls one, U+0085, U+00A0 and U+3000 among them.
3. A clause tells its value: `NAME = value` (`assigned`), `NAME 'value'` (`option`), and the clauses of Oracle (`Secrets`). Only that value is hidden by it.
4. The text is **open** (`is_open`) if something else in it has to do with a password:
   - a literal has a clause, read by the same rule, or the literals have one together;
   - the value of a clause is an expression or a variable;
   - a variable of Transact-SQL has a name with a `parameter` of the rows in it;
   - it has a `function` of the rows, or a procedure: one of the rows, or any `sp_...` or `xp_...` which is not `harmless`;
   - it executes a text or a procedure which is not known (`runs_unknown`): `EXEC @P`, `EXEC (@S)`, `EXECUTE IMMEDIATE S`, `OPEN C FOR S`, `sp_executesql @S`. A text is known if it is only literals.
   - a URL is put together: a literal ends within the user and password of one, or the literals have one together (`has_open_url`);
   - a literal is only the name of a function or a procedure with a password.
5. In an open text each literal, each host variable, each `?`, each hash and each argument without quotes is hidden: behind the name of a procedure each word and each name in brackets, but no variable, no word as `NULL` or `OUTPUT`, and up to a word which begins another statement (`ENDS`) or a `;` which is not that of `P;1`. A literal which has a clause itself is not hidden whole but read by the same steps, so that the statement in it can still be recognized; a connection string is hidden whole.
6. The values of host variables: all are hidden if one of them has a clause (`has_secret`), or if the text which is executed has to do with a password or is known only in part. Else those at the place of a password.
7. The password of a URL, `scheme://user:password@host`, is hidden wherever the URL stands (`in_urls`), in `CONNECT` too; digits alone behind the colon are a port. It tells its value, so it opens nothing.
8. The places are joined with those of `CONNECT` and of the statements of Oracle.

## Decisions

- **The unit is the whole text.** To follow a password through statements, variables, functions and the parameters of a dynamic text opens a gap with each new way. So one sign of a password anywhere hides every literal and value of the text.
- **One narrow form is shown** (`plain`, `is_column`): the whole text is one plain `SELECT`, `INSERT`, `UPDATE` or `DELETE`, or the query of `DECLARE CURSOR` or `OPEN ... FOR`, it is not open, and the value belongs to a column which is compared or set. What is hidden without need by this is no defect.
- **The word alone is no clause**: `'PASSWORD CHANGED'` and `'IDENTIFIED BY'` as the value of a column open nothing.
- **`harmless` is a list of what may be shown**, not of what is hidden: a procedure which is missing in it hides too much.
- **Which value is for which place-holder is not looked at**, nor the names which a descriptor has.
- **Whether a value has a password is told by the value as it is**, not by the one which is shown: what is hidden in it can be the clause itself.
- **One pass**: a text is read at each execution and for each output, so nothing is read again for each word. Literals and comments in one another are read to a depth of 12; below it a literal is hidden whole.
- **A part of a statement is cut from the whole one** (`without_passwords` of cobaltite-semantics): `'U'; 'p'` alone does not tell that it is of `OPENROWSET`. If the part has words which COPY or REPLACE changed, so that they are not in the whole, each literal of it is hidden if the whole has a password.
- **A comment in a comment** is one of SQL Server and Db2. Where they do not close evenly, the first end counts, as in Oracle.
- **A word without quotes** is hidden after `NAME =`, after `AUTHORIZATION a PASSWORD` and as an argument of a procedure; not a variable (`@P`), `NULL` or `DEFAULT`.
- **In a comment of the program** a whole `EXEC SQL ... END-EXEC` is a statement. In the rest only a literal and the password of a URL are hidden: "identified by name" are words of a person. A literal is read there to 512 bytes; if it is longer, everything behind its begin is hidden. CONNECT is read there by its own forms, also without `EXEC SQL`.
- **A comment within a statement is hidden whole** (`in_comments_of_statement`), if the statement, with or without its comments, or one of them has to do with a password: `USER 'u.p'` or `'p'` on a line of its own is a password only by the words around it. The statement goes from `EXEC SQL` to `END-EXEC` by its tokens, so also where the grammar does not know it. A token is cut by characters, also where U+3000 or a source in Shift_JIS has a space of several bytes.
- **The number of the graph format stays**: a result is corrected, and no shape is new. The guide says to write old graphs anew.

## Refusals

None: nothing is refused, and nothing is executed in another way.

## Known limits

- A variable of PL/SQL or SQL PL tells nothing of a password in it; nor does `DBMS_SQL.BIND_VARIABLE` in another block than the text of the statement.
- A comment is not read: one within a literal or in the value of a host variable is shown. One of the statement itself is in no output but the Java class, where `in_comment` reads it.
- Where the text of a statement is shown without its values (`ir`, the graph, messages before the run, the record of `FETCH`), a literal beside a host variable whose value has the clause is shown.
