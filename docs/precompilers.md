# Precompiler, compiler, dialect and database

The dialect belongs to the COBOL compiler, and the database to the precompiler. Each precompiler is for one
database, except OpenESQL of Micro Focus. Compilers and precompilers combine freely. Cobaltite keeps the three
apart: `--dialect`, `--sql` and `[database]`.

![Precompiler, compiler, dialect and database](precompilers.svg)

## How a program with EXEC SQL is built

A program with `EXEC SQL` goes through three steps before it reaches its data:

1. The precompiler turns each `EXEC SQL` into calls of the library of its database.
2. The COBOL compiler compiles what the precompiler wrote. The dialect is that of the compiler.
3. At run time the program, linked with the client library, reaches the database.

## Precompiler and database: one to one, except OpenESQL

A precompiler is made by or for one database, so choosing it chooses the database.

| Precompiler | Database |
| --- | --- |
| Pro\*COBOL | Oracle Database |
| The precompiler of Db2 | Db2 |
| The precompiler of HiRDB | HiRDB (Hitachi) |
| ESQL/COBOL | Informix |
| OCESQL, used with GnuCOBOL | PostgreSQL |
| OpenESQL of Micro Focus | any, through ODBC, JDBC or ADO.NET: the connection chooses it |

- The table of [input.md](input.md#databases-of-cobol) has the same pairs, and the procedural language of
  each database.
- How OpenESQL tells which database it works with is still being looked up (`docs/todo.md`, "Subsystems and
  databases still to come").

## Compiler and precompiler: many to many

A precompiler writes COBOL which most compilers take, so a Micro Focus program may use Pro\*COBOL and an IBM
program Db2. The dialect therefore does not tell the database.

- Options of the precompiler fit what it writes to the compiler. Those of Pro\*COBOL (Programmer's Guide 26,
  "Precompiler Options"):
  - `COMP5`: binary items as COMP-5 or COMP, which the guide leaves to the manual of each platform;
  - `FORMAT=ANSI | TERMINAL | VARIABLE`: the format of the source lines;
  - `NESTED`: whether the compiler takes nested programs.
- Some compilers run a precompiler themselves. Micro Focus has three directives for it:
  - `SQL`: OpenESQL, taken by Cobaltite as `sql = "openesql"` ([compatibility.md](compatibility.md#precompilers));
  - `DB2`: `EXEC SQL` as calls of Db2 (HRCDRHCDIR7Z), refused by Cobaltite;
  - `COBSQL`: an outside precompiler, as Pro\*COBOL, run during compilation; still to be looked up.
- So a program which looks bound to a database through its dialect is bound through a directive or an option
  of its compiler, which names the precompiler.

## In Cobaltite

Cobaltite does not write the COBOL of step 1: its interpreter executes `EXEC SQL` itself. Each step has its own
setting:

| Step | Setting | What it decides |
| --- | --- | --- |
| Compiler | `--dialect` | the syntax and the rules of COBOL itself |
| Precompiler | `--sql oracle \| openesql`, or the directive `SQL` of Micro Focus | which forms of `EXEC SQL` are allowed, the SQLCA, the options of the precompiler ([input.md](input.md#a-database-for-procobol)) |
| Database | `[database] kind`, `connect` | only for a real database; today Oracle ([input.md](input.md#a-database-for-procobol)) |

- With Pro\*COBOL, Db2 and HiRDB the precompiler already tells the database; `kind` only gives the version.
- With OpenESQL the database has to be named apart, as the precompiler does not tell it.
- Options which only fit the written COBOL to a compiler mostly mean nothing here. `COMP5` and `FORMAT` of
  Pro\*COBOL are refused for now; whether they should be taken is open (`docs/todo.md`, Pro\*COBOL).
- Without `--sql` the statements are recognised by their form ([input.md](input.md)), as the rowsets of Db2.

## Still open

These are in [todo.md](todo.md):

- how OpenESQL chooses its database, and how `[database] kind` maps to it;
- `COBSQL` of Micro Focus with Pro\*COBOL;
- the options `COMP5` and `FORMAT` of Pro\*COBOL;
- real Db2 and databases through ODBC, and the interpreters of SQL PL and T-SQL.
