# Precompiler, compiler, dialect, database and subsystems

How precompiler, compiler, dialect, database and subsystems relate, and which setting chooses each.

Related: [input](../using/input/README.md) · [cics](cics.md) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

The dialect belongs to the COBOL compiler, and the database to the precompiler. Each precompiler is for one
database, except OpenESQL of Micro Focus. Compilers and precompilers combine freely. Cobaltite keeps the three
apart: `--dialect`, `--sql` and `[database]`. Subsystems depend on their product, not on the dialect.

![Precompiler, compiler, dialect, database and subsystems](precompilers.svg)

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

- The table of [input.md](../using/input/databases.md#databases-of-cobol) has the same pairs, and the procedural language of
  each database.
- No directive of OpenESQL chooses the database: `TARGETDB` only tunes for one, and the connection decides
  ([OpenESQL](../using/input/openesql.md#a-database-through-odbc)).

## Compiler and precompiler: many to many

A precompiler writes COBOL which most compilers take, so a Micro Focus program may use Pro\*COBOL and an IBM
program Db2. The dialect therefore does not tell the database.

- Options of the precompiler fit what it writes to the compiler. Those of Pro\*COBOL (Programmer's Guide 26,
  "Precompiler Options"):
  - `COMP5`: binary items as COMP-5 or COMP, which the guide leaves to the manual of each platform;
  - `FORMAT=ANSI | TERMINAL | VARIABLE`: the format of the source lines;
  - `NESTED`: whether the compiler takes nested programs.
- Some compilers run a precompiler themselves. Micro Focus has three directives for it:
  - `SQL`: OpenESQL, taken by Cobaltite as `sql = "openesql"` ([compatibility.md](../dialects/compatibility/README.md#precompilers));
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
| Precompiler | `--sql oracle \| openesql`, or the directive `SQL` of Micro Focus | which forms of `EXEC SQL` are allowed, the SQLCA, the options of the precompiler ([input.md](../using/input/databases.md#a-database-for-procobol)) |
| Database | `[database] kind`, `connect` | only for a real database; today Oracle ([input.md](../using/input/databases.md#a-database-for-procobol)) |

- With Pro\*COBOL, Db2 and HiRDB the precompiler already tells the database; `kind` only gives the version.
- With OpenESQL the database has to be named apart, as the precompiler does not tell it.
- Options which only fit the written COBOL to a compiler mostly mean nothing here. `COMP5=YES` of
  Pro\*COBOL makes COMP items COMP-5; `COMP5=NO` and `FORMAT=TERMINAL` are refused ([COMP5 and FORMAT](../using/input/procobol-options.md#comp5-and-format)).
- Without `--sql` the statements are recognised by their form ([input.md](../using/input/README.md)), as the rowsets of Db2.

## Subsystems: the product decides, not the dialect

Subsystems are not bound the way `EXEC SQL` is bound to its database. CICS, IMS, IBM MQ and OpenTP1 each have one
interface, defined by their maker, and the COBOL dialect does not change what a call means. The compiler still
matters in two places: the character set of the program (`CHARSET`), and how it lays out binary items.

| How a program calls it | Who implements it | What has to fit |
| --- | --- | --- |
| `EXEC CICS`, through a translator | CICS TS; Enterprise Developer, a subset of the same API | `CHARSET`; the translator options |
| `EXEC DLI` through the translator, or `CALL 'CBLTDLI'` | IMS; Enterprise Developer | as for CICS |
| `CALL 'MQxxx'`, no precompiler | IBM MQ, on z/OS and distributed systems | the binary layout of the compiler |
| `CALL 'CBLDCxxx'`, and `CD` of OpenTP1 | OpenTP1 of Hitachi only (COBOL85, COBOL2002) | COMP for its services, COMP-5 for XATMI and TX |
| `CD`, `SEND`, `RECEIVE` of ISO | the COBOL system itself | the dialect: whether it has them at all |

- **CICS and IMS:**
  - Enterprise Developer calls itself a broad subset of IBM's CICS API, with some values fixed (ED 11.0, BKMDMDINTRS007). So the CICS TS manuals stay the specification and Cobaltite needs no setting of the implementation; the values that ED fixes come from the [description](cics.md#enterprise-developer-of-micro-focus).
  - The character set is the real difference. CICS TS is EBCDIC. In ED the program's `CHARSET` decides, and `DIALECT"ENTCOBOL"` and the other mainframe dialects set `CHARSET"EBCDIC"` (HRCDRHCDIRB5). Cobaltite refuses `EXEC CICS` and `EXEC DLI` under `CHARSET"EBCDIC"` for now.
  - The translator options can change what a program sees, as the options of a precompiler do: `LINKAGE`, `SYSEIB`, `LENGTH`, `SP` and `DLI` of CICS TS, `LINKAGE`, `FUNCTION`, `OPTION` and `EXECDLI` of `CICSECM` in ED (HRCORHCPRE01 to HRCORHCPRE07). Cobaltite executes `LINKAGE` and `NOLINKAGE` and refuses the others that change what a program does ([translator options](cics.md#translator-options)).
  - The binary fields of the EIB and the PCB are COMP, which is big-endian in both (ED 2.1, HRLHLHCLANU943).
  - What the manuals of ED, TXSeries and IMS do not say: [search records](../evidence/cics-mq.md#cics-ims-implementations).
- **IBM MQ:** a plain `CALL`. The structures follow the binary layout of the compiler, so the native encoding differs by compiler and platform: 17, not 546, for Micro Focus COBOL on Windows (IBM MQ q091390_, q103960_). Where no manual gives the value, it is refused. What the manuals do not say, such as MQENC_NATIVE for Micro Focus COBOL on Linux and AIX: [search records](../evidence/cics-mq.md#mq-opentp1-implementations).
- **OpenTP1:** Hitachi only. Its services use `PIC S9(9) COMP`, XATMI and TX use COMP-5 (3000-3-D55-A0). Hitachi's `CD`, `SEND` and `RECEIVE` belong to OpenTP1, not to the communication module of ISO, so for `CD` the dialect does choose what runs it.
- **The communication module of ISO:** obsolete since ISO 2002; Fujitsu NetCOBOL V11.1 does not have it.

## Still open

Open work is kept in the work ledger:

- real Db2 (T0062), the rest of OpenESQL through ODBC (T0512, T0513, T0514, T0545, T0580) and the interpreter of SQL PL (T0067); the interpreter of T-SQL is designed (T0068) and shelved;
- IBM MQ: answered by a description (T0355), then Cobaltite's own MQI checked against a real IBM MQ (T0117); the later versions of MQCNO, MQOD and MQPMO (T0472);
- the translator options of CICS, and CICS and DL/I under `CHARSET"EBCDIC"` (T0470);
- the communication functions of OpenTP1 for Hitachi (T0470).
