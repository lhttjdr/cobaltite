# Descriptor points of Pro*COBOL: the name cut of Method 4 and DESCRIBE above WITH MAX

Cases: [cases/procobol-descriptor-points.tsv](cases/procobol-descriptor-points.tsv), `PDC-`. What a user sees:
[sql.md](../docs/using/input/sql.md), "The SQLDA of Method 4" and "Descriptors of Pro*COBOL".

## Purpose and limits

This area settles two points of Pro*COBOL and retires a third:

- `USQ030` is retired: `DESCRIBE BIND VARIABLES FOR` and `DESCRIBE SELECT LIST FOR` of Oracle dynamic SQL Method 4
  cut a name which is longer than its buffer (Pro*C/C++ Programmer's Guide 19 and 26, 15.3.8 and 15.3.11;
  the same SQLDA as Pro*COBOL Programmer's Guide 10.2, 19 and 26, 11-9, 11-10). The name is cut to the number of
  bytes of the buffer, `MAX-VNAMEL`, in the buffer and in that of an indicator-variable name.
- `USQ160` (`unspecified.sql.describe-cut-name-length`; new): the value of `CUR-VNAMEL` (or `BNDDI-CUR-VNAMEL`) when the name was cut: the length of the cut
  name or of the whole name. No page tells it. Refused by default only where the program reads that table after the
  `DESCRIBE`; `unguaranteed` gives the cut length (`MAX-VNAMEL`).
- `USQ161` (`unspecified.sql.describe-above-max-count`; new): what `DESCRIBE INPUT` or `DESCRIBE OUTPUT` leaves in an ANSI descriptor when the statement has
  more items than `WITH MAX`. Sample Program 12 reads `COUNT` below 0 after both; SQL-02149 says that a `DESCRIBE` of
  more output items than were allocated ends with an error. Refused by default at the `DESCRIBE`; `unguaranteed`
  gives `COUNT` = minus the number of items, with the statement ending well (SQLCODE 0, SQLSTATE 00000) and no item
  stored.

This area is for Pro*COBOL (`--sql oracle`, with the answers of a description and with a database; Method 4 without a
precompiler option, ANSI descriptors with `--precompiler-option DYNAMIC=ANSI` or `MODE=ANSI`), in `run`, compiled
programs and Java alike. It is not for Db2, HiRDB or OpenESQL, which have their own SQLDA descriptions; nor for
`USQ041` (a statement whose number of bind variables is not the `COUNT` of its ANSI descriptor), which stays as it
is and is asked after a negative `COUNT` too; nor for `USQ031`, `USQ043`, `USQ037`, `USQ124`, which are neighbours
and do not change; nor for `USQ089`, `USQ038`, `USQ112`, `USQ053` or the texts of `USQ027` and `USQ042`.

## What the pages say

Pages read (`reference/oracle/`):

| Page | What it settles |
| --- | --- |
| Pro*C/C++ Programmer's Guide 19, 15.3.8 (`Oracle-dynamic-SQL-method-4.html`; 26 the same) | `M` is the array of maximum lengths of the buffers of names: "When stored in the data buffer to which S[i] points, the ith name is truncated to the length in M[i] if necessary." |
| the same, 15.3.9 | `C` is the array of current lengths: "DESCRIBE sets the elements C[0] through C[N - 1] in the array of current lengths. After a DESCRIBE, the array contains the number of characters in each select-list or placeholder name." |
| the same, 15.3.11 and 15.3.12 | `Y` and `Z` for indicator-variable names: the name "is truncated to the length in Y[i] if necessary"; `Z` "contains the number of characters in each indicator-variable name". |
| Pro*COBOL Programmer's Guide 10.2, 19, 26, 11-9 and 11-10; 9.2.0.1 online (`pco11ody.htm`) | `SELDH-MAX-VNAMEL`/`BNDDH-MAX-VNAMEL` are "the maximum lengths of the data buffers that store select-list or place-holder names"; `SELDH-CUR-VNAMEL`/`BNDDH-CUR-VNAMEL` are "the actual lengths of the names of the select-list or place-holder. DESCRIBE sets the table of actual lengths to the number of characters in each select-list or place-holder name"; the same of `BNDDI-MAX-VNAMEL` and `BNDDI-CUR-VNAMEL` for indicator-variable names. **No truncation sentence** in the Pro*COBOL guide of 10.2, 19, 26 or 9.2.0.1 (searched whole texts). |
| Pro*COBOL Programmer's Guide 1.8 Supplement, chapter 4 (`ch4.htm`) | The Method 4 example sets `MAX-VNAMEL` to 5 with buffers `PIC X(5)`, and the names of its statement (`ENAME`, `EMPNO`, `COMM`, `:BONUS`) have at most 5 characters: the example uses no longer name, so it does not show the cut or its result. |
| Pro*COBOL Programmer's Guide 10.2 and 19, 10-22 to 10-23 (Sample Program 12, `procobol-samples/sample12.cbl`) | `ALLOCATE DESCRIPTOR :BDSC WITH MAX 20` and `:SDSC WITH MAX 20`; `DESCRIBE INPUT S1 USING DESCRIPTOR :BDSC`; `GET DESCRIPTOR :BDSC :BNDCNT = COUNT`; `IF BNDCNT < 0 DISPLAY "TOO MANY BIND VARIABLES." GO TO END-SQL`; `DESCRIBE OUTPUT S1 USING DESCRIPTOR :SDSC`; `GET DESCRIPTOR :SDSC :SELCNT = COUNT`; `IF SELCNT < 0 DISPLAY "TOO MANY SELECT-LIST ITEMS." GO TO END-SQL`; `WHENEVER SQLERROR GOTO SQL-ERROR` is in force, and its handler goes to `END-SQL` too. |
| Database Error Messages 19, 154-7 | SQL-02149 (beside SQL-02147 and SQL-02148 of other descriptor statements): "Cause: The SQL statement being described contains more output items (or columns) than were allocated in the descriptor. Action: Increase the MAX number of occurrences when allocating the descriptor." No entry speaks of place-holders (input). |
| Pro*COBOL Programmer's Guide 10.2 and 19, 11-6 | What happens in Method 4 when the descriptor is too small: "if you set SQLDNUM to 10 but DESCRIBE finds 11 select-list items or place-holders, SQLDFND is set to -11. If this happens, you cannot process the SQL statement without reallocating the descriptor." |
| Pro*COBOL Programmer's Guide 10.2 and 19, 10-10 and 10-11 | `WITH MAX occurrences` from 0 to 64K, default 100; `GET DESCRIPTOR ... = COUNT` gives the number of bind or define variables. |
| Pro*COBOL Programmer's Guide 10.2 and 19, 10-18 | `EXECUTE` with `USING` when the `COUNT` of the descriptor is not the number of bind variables: the point `USQ041`. |

What these pages leave open, and what is a reading of ours:

- **The cut of a Pro*COBOL name (reading).** The truncation sentence is only in the Pro*C/C++ guide. It is a reading
  that it holds for Pro*COBOL too: the fields are the same SQLDA (`SQLSQLDAAlloc` of the Pro*C guide and the
  `SELD`/`BNDD` group of Figure 11-1 of the Pro*COBOL guide have the same arrays `S`/`M`/`C` and `X`/`Y`/`Z`), and the
  Pro*COBOL guide names no other result for a name longer than its buffer. The record of this reading is in
  [evidence/sql.md](../docs/evidence/sql.md) and [evidence/README.md](../docs/evidence/README.md).
- **`CUR-VNAMEL` of a cut name.** Pro*C says `C[i]` is "the number of characters in each select-list or placeholder
  name" (15.3.9) and the Pro*COBOL guide says the same (11-10), after a buffer which received a truncated name. No
  page says whether that number counts the name of the database or the truncated text which was stored. Searched:
  the guides 10.2, 19, 26 and 9.2.0.1, the 1.8 Supplement, Pro*C 19 and 26, the sample programs, and the web
  (record in [evidence/README.md](../docs/evidence/README.md)); no page tells it.
- **`COUNT` below 0 after `DESCRIBE` above `WITH MAX`.** Sample Program 12 reads `COUNT` after both `DESCRIBE INPUT`
  and `DESCRIBE OUTPUT` and goes on when it is below 0, with `WHENEVER SQLERROR GOTO` in force; the error list gives
  SQL-02149 for output items. No page gives the number `-n` (the sample tests `< 0` only), the SQLCODE and SQLSTATE
  of the accepted `DESCRIBE`, or what the descriptor holds of its items then. SQL-02149 speaks of "output items (or
  columns)" and not of place-holders, so for `DESCRIBE INPUT` the sample is the only page.
- **The likeness `-n`.** `SQLDFND` of Method 4 is set to minus the number of items found (`-11`, 11-6), and the
  sample's test is `< 0`: the number `-n` is taken as the recorded choice, not as a sentence of a page.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/looked_at.rs` | New `sqlda_reads` (called from `settle`, always): for each `DESCRIBE ... INTO` of Method 4 it sets `name_len_read` and `indicator_name_len_read` of the SQLDA from the statements which can run after the `DESCRIBE` | run, compiled, Java (through the IR) |
| `crates/cobaltite-ir/src/sql.rs` | `oracle_sqlda` builds `OracleSqlda` with both flags `false`; `settle` fills them | all |
| `crates/cobaltite-runtime/src/sql.rs` | `OracleSqlda` gets `name_len_read: bool` and `indicator_name_len_read: bool` (`#[serde(default)]`); `OracleSqlda::map` copies them | run, compiled, Java |
| `crates/cobaltite-description/src/sql.rs` | `sqlda_put_name_bytes` cuts the name to `most` bytes and asks `USQ160` when the flag is set; `oracle_describe` passes the flag of the table; `ansi_describe` asks `USQ161` for more items than `WITH MAX`; `AnsiArea::unsure`, `TOO_FEW_ITEMS`, `after_too_few` are removed; the unit test `unknown_level_of_a_statement_is_a_defect` uses `USQ031` instead of `USQ030` | run, compiled |
| `crates/cobaltite-java/src/CobolSql.java` | The same in Java: `OracleSqlda` fields read from the IR (`oracleSqlda`), `sqldaPutName` with the flag and the cut, `oracleDescribe` callers, `ansiDescribe` with `USQ161`; `AnsiArea.unsure` and `afterTooFew` are removed | Java |
| `crates/cobaltite-rules/unspecified/sql.toml`, `crates/cobaltite-java/src/Unspecified.java` | `USQ030` to `[retired]` and its old name to `[retired-names]`; new `USQ160` (`values = ["cut"]`) and `USQ161` (`values = ["minus-n"]`); no other point changes | all |
| tests | `crates/cobaltite-interp/tests/sql/cases.rs` (which `crates/cobaltite-java/tests/sql.rs` runs too), `apps/cobaltite-cli/tests/statements/` cases `PST-114`, `PST-256`, `PST-257`, `crates/cobaltite-rules/tests/unspecified_sql.rs` and `unspecified.rs`, `apps/cobaltite-cli/tests/policy_of_file.rs`, `apps/cobaltite-cli/tests/graph.rs` | run, Java, check, graph |

## Data and states

### The read flags of an SQLDA

`OracleSqlda<P>` gets two booleans:

- `name_len_read`: the program reads the table `SELDH-CUR-VNAMEL`/`BNDDH-CUR-VNAMEL` of this SQLDA after the
  `DESCRIBE`;
- `indicator_name_len_read`: the same of `BNDDI-CUR-VNAMEL` when the SQLDA has that table.

They are computed once, after the program is lowered, in `cobaltite-ir/src/looked_at.rs` (`sqlda_reads`, called by
`settle` at the top, before its early return for programs which ask nothing about sign of zero). A flag is `true`
when one of the following holds:

1. The SQLDA is not storage of the program itself: `place.area != Area::Own` (a LINKAGE parameter, an EXTERNAL item,
   the storage of an enclosing program), or `Looks::is_shared` says it is shared (a global or a file record area).
   Another program of the run unit could read it, so it counts as read.
2. Some statement of the program other than `EXEC SQL` reads bytes of the `CUR-VNAMEL` item (any occurrence). A place
   reads it when its bytes, in one occurrence of the SQLDA table, touch the bytes of the field in one occurrence of
   that table. The occurrences of the field are at `name_len.address + k * stride` for `k` from 0 to `dimension - 1`,
   with `size = name_len.size` and `stride` the stride of the SQLDA table (`name_len.subscripts.last().stride`). The
   bytes of a place are `[address + offset, address + offset + size)` of its first occurrence, where `offset` is the
   sum `(n_i - 1) * stride_i` over its subscripts which are constant `Number`s and 0 for each which is not, and a
   reference modification with constant start and length narrows them; without those, the item's own bytes. So:
   - `DISPLAY BNDDH-CUR-VNAMEL(1)`, `MOVE BNDDH-CUR-VNAMEL(K) TO X`, `IF ... = ...`: the field itself, any
     occurrence: `true`.
   - `MOVE BNDDSC TO WS-COPY` or `DISPLAY BNDDSC` (the group), `MOVE BNDDVAR(2) TO X` (one row of the table), a
     group `01 WS-ALIAS REDEFINES BNDDSC`: bytes which cover the field: `true`.
   - `DISPLAY SELDVTYP(1)`, `DISPLAY SELDVLN(J)` (other fields of the same SQLDA), `DISPLAY BND-DH-VNAME` (the
     buffer, outside the SQLDA), `CALL "SQLADR" USING ...`: other bytes: `false`.
   - `EXEC SQL` statements (the `DESCRIBE` itself, `OPEN`, `EXECUTE`, `FETCH` with the SQLDA): SQLLIB does not read
     `CUR-VNAMEL`; their places are not in the set.
3. The read can run after the `DESCRIBE`: it is an operation after the `DESCRIBE` in its block, or the condition of
   its block's end, or any operation or end of a block reachable from the block's end through the successors of
   `Block::end` (`Jump`, `Branch` both arms, `Altered` to `otherwise` and to every `Alter.to` of the program,
   `Switch` targets and `otherwise`, `Perform` `first` and `then`, `Debug` `first` and `then`, `Return` `next`,
   `Declare` `then` and `otherwise`, `StopSort` `next`, `XmlEvent` `first`, `ask` and `done`, `Call` `then` and
   `otherwise`, `Chain` `otherwise`, `Activate` `then`, `Cics` `then`, `Dli` `then`, `Invoke` `then` and
   `otherwise`, `Leave` `or`; `Stop` none). A block which its own end can reach again (a loop or a PERFORM of its
   paragraph) counts with all its operations, those before the `DESCRIBE` too, as the previous pass read the value
   which the `DESCRIBE` had put there then.
   - A read before the `DESCRIBE` in a straight line, with no way back to the block, does not count: the value which
     the `DESCRIBE` writes is never read, so the program runs at the default.
   - A read in a `PERFORM`ed paragraph or after a `CALL` is reached through `Perform`, `Return`, `Call` and counts.

The same walk is made for both flags of every `OracleSqlda` of `s.describes_oracle`; `using_oracle` and `into_oracle`
keep `false`. Java receives the flags in the serialized IR (`name_len_read`, `indicator_name_len_read` of
`OracleSqlda`) and uses them; it computes nothing itself.

### The ANSI descriptor

`AnsiArea::count` can now be negative after an accepted `USQ161`: `-n`, where `n` is the number of place-holders of
`DESCRIBE INPUT` or of columns of `DESCRIBE OUTPUT`, and `area.items` is empty. `AnsiArea::unsure` and the error
`SQL-02149` (`TOO_FEW_ITEMS`) no longer exist: a `DESCRIBE` above `WITH MAX` either refuses at the statement or is
accepted with the negative count. Everything that reads `area.count` works with a negative number without change:
`GET DESCRIPTOR ... = COUNT` copies `-n`; `GET DESCRIPTOR VALUE m` refuses `m < 1` with SQL-02147 and `m > area.most`
as `USQ124`, and for `1 <= m <= most` returns "no data found" (1403, or 100 with MODE=ORACLE) as `m > area.count`
(10-11); `SET DESCRIPTOR COUNT = k` with `1 <= k <= most` sets `k` and resizes the items to default entries;
`SET DESCRIPTOR VALUE m` gives `USQ037` while `m > count`; `EXECUTE ... USING DESCRIPTOR` and `RETURNING ... INTO
DESCRIPTOR` ask `USQ041` because their number of host variables is not `count`.

## Steps

### `DESCRIBE ... INTO sqlda` of Method 4

In `sqlda_put_name_bytes` (Rust) and `sqldaPutName` (Java), for item `j` of a table whose flag is `read`:

1. `most` = `MAX-VNAMEL(j)`; `addr` = address of the buffer; bytes of the name (`host_bytes` in Java, in Rust the
   bytes of the name in the character set of `NLS_LANG`, or those the database gave).
2. `most < 0`: refused with `{what}: the length of its buffer is {most}` (as today).
3. If `name.len() > most` and the flag of that table is `true`: ask `USQ160`. At `refuse` (the default) or
   `measured` (no source of scope `SQL`) the program stops here, before any byte of this item's buffer or its
   `CUR-VNAMEL` is written. At `unguaranteed` the notice is recorded and step 4 goes on.
4. `addr == 0`: refused with `{what}: the address of its buffer is 0, and `CALL "SQLADR"` has not set it (11-10)`
   (as today).
5. `n = min(name.len(), most)` bytes of the name are written to the buffer (no byte beyond them is touched), and the
   length table entry `j` gets `n` (the cut length). When the name fits (`name.len() <= most`), `n` is its length as
   today and no point is asked. When the flag is `false` and the name is cut, the same step runs without asking the
   point: the value written into `CUR-VNAMEL` is the one of the recorded choice (`most`).

The three callers in `oracle_describe` pass the flag of their table: the name of a bind variable and the name of a
select-list item use `name_len_read`; the name of an indicator variable uses `indicator_name_len_read` when the SQLDA
has `BNDDI-VNAME`, `BNDDI-MAX-VNAMEL` and `BNDDI-CUR-VNAMEL`.

### `DESCRIBE INPUT` and `DESCRIBE OUTPUT` of ANSI dynamic SQL

In `ansi_describe` (Rust) and `ansiDescribe` (Java), after the items are built (for `DESCRIBE INPUT`: the
place-holders of the text, with the `USQ043` check of a statement which has `RETURNING ... INTO` first; for
`DESCRIBE OUTPUT`: the columns of the answer, with its checks of `oracle-type` and `nullable` first):

1. If `items.len() <= area.most`: as today: `area.count = items.len()`, `area.items = items`, and the statement
   ends as it does now.
2. If `items.len() > area.most`: ask `USQ161`.
   - `refuse` (the default) or `measured`: the program stops at the `DESCRIBE` with the refusal of `USQ161` and the
     place text below. The descriptor is put back as it was taken (same `count`, same items, allocated): nothing of
     it changes, and no statement after the `DESCRIBE` runs.
   - `unguaranteed`: the notice is recorded; `area.count = -(items.len() as i64)`; `area.items` is empty; the
     statement returns without an error, so SQLCODE and SQLSTATE are those of a statement which ended well (0,
     00000, no SQLWARN flag).

No other place gives SQL-02149 or refuses a descriptor which `SQL-02149` had left uncertain: `no_descriptor`,
`ansi_statement` (GET, SET) and the `unsure` checks are removed.

## Decisions

- **The name cut gives `min(name.len(), most)` bytes, at byte `most` (`MAX-VNAMEL`).** Pro*C 15.3.8 says "truncated to
  the length in M[i]", and M[i] is the length of a data buffer in bytes. A name with a character of more than one byte
  is cut at that byte, which can be inside a character; no page tells a boundary by characters here (unlike the 128
  bytes of an ANSI descriptor name, which 10-20 gives as the default size and which is cut before a character).
  `ours: Pro*C/C++ Programmer's Guide 19, 15.3.8 gives M[i] bytes`.
- **`USQ160` covers both name tables, `SELD`/`BNDD` and the indicator names.** Pro*C 15.3.11 and 15.3.12 have the
  same truncation and the same length table for indicator names, and Pro*COBOL 11-10 and 11-11 write
  `BNDDI-CUR-VNAMEL` as it writes `BNDDH-CUR-VNAMEL`. The `unguaranteed` value is `cut`: the buffer holds the cut
  name, and the recorded choice is its length, with the `why` that Pro*C 15.3.8 gives the buffer the name cut to
  M[i] and 15.3.9 gives C[i] the length of the name it put there; the whole length of the name of the database stays
  refused.
- **`USQ160` is asked only where the program reads that `CUR-VNAMEL` table after the `DESCRIBE`.** A program whose
  result is the same under both readings runs at the default: a name cut and never read, or read only before the
  `DESCRIBE` in a path which does not return there. The analysis is the reachability and byte test of "Data and
  states"; it sees no value which is moved from `CUR-VNAMEL` into another item afterwards, because taking the value
  out of the item is a read of it.
- **`USQ161` covers both `DESCRIBE INPUT` and `DESCRIBE OUTPUT`; at `refuse` the program stops at the `DESCRIBE`
  and SQL-02149 is not given.** The pages disagree for output (SQL-02149 against Sample Program 12) and for input
  only the sample speaks, without the value; a program's result differs between the readings, so the default
  refuses, as for `USQ124` (`GET DESCRIPTOR VALUE` above `WITH MAX`, where SQL-02147 against "no data found" also
  stops the program by default). Ruled out: giving SQL-02149 at the default (that takes the error page over the
  example without a policy, and leaves the descriptor's `COUNT` open in the way that made `unsure` necessary).
- **At `unguaranteed`: `COUNT = -n`, SQLCODE 0, SQLSTATE 00000, no warning flag, and no items stored.** Sample
  Program 12 has `WHENEVER SQLERROR GOTO` in force and expects the statements after the `DESCRIBE` to run, so the
  accepted choice is a statement which ends well; no page gives a warning flag, so there is none. `-n` is the
  likeness of `SQLDFND` = `-11` (11-6) to the sample's `< 0`; the `why` of the registry says that. No item is stored: no page says which items a
  descriptor with a negative count holds, and with `COUNT` negative every `VALUE m >= 1` is above `COUNT` and is "no
  data found" (10-11), so no item could be got anyway. Ruled out: storing the first `most` items (an invention; the
  sample gives up the descriptor).
- **`USQ041` stays as it is.** A statement with `EXECUTE ... USING DESCRIPTOR` after a negative `COUNT` has a number
  of bind variables that is not the `COUNT` (which is `-n`), so it is refused with `USQ041` as any other mismatch;
  `RETURNING ... INTO DESCRIPTOR` the same (10-18).
- **`DESCRIBE INPUT` above `WITH MAX` now stops with the `USQ161` words**, where today it stops with "not supported:
  N items for the descriptor ..., which has WITH MAX M (10-10)"; the default still stops there.

## Refusals

- **`USQ160`**, in `sqlda_put_name_bytes` (and `sqldaPutName`), where the flag of the table is `true` and the name is
  longer than `most`, before the buffer or `CUR-VNAMEL` of that item is written:
  `not supported: {what} is {len} bytes, but its buffer has {most}: the manual does not tell whether CUR-VNAMEL gets
  the length of the cut name or of the whole name (Pro*COBOL Programmer's Guide 11-9, 11-10; Pro*C/C++ Programmer's
  Guide 19, 15.3.8, 15.3.9, 15.3.11, 15.3.12)` followed by the registry suffix of `USQ160`
  (`USQ160 unspecified.sql.describe-cut-name-length, unknown: ... (searched: ...); [unspecified] in cobaltite.toml or
  --unspecified USQ160=<level> accepts it with unguaranteed`, with `; measured was asked, but no source may be
  measured for SQL` before that offer at `measured`). `{what}` is "the name of a bind variable", "the name of an
  indicator variable" or "the name of a select-list item". An item before the refused one in the same `DESCRIBE` has
  its bytes and its length already; the refused item's buffer and length are unchanged; the program stops.
- **`USQ160` at `measured`**: `measured was asked, but no source may be measured for SQL` (scope `SQL`).
- **`USQ160` at `unguaranteed`**: not a refusal: notice with the value `cut` and the `why` of the registry, once for
  each statement run.
- **`USQ161`**, in `ansi_describe` (and `ansiDescribe`), where `items.len() > area.most`:
  `not supported: DESCRIBE INPUT of {n} place-holders into the descriptor {name}, which has WITH MAX {most}: the
  pages disagree on what it leaves (Pro*COBOL Programmer's Guide 10.2, 10-22 to 10-23: COUNT below 0; Database Error
  Messages 19, 154-7: SQL-02149)` or `not supported: DESCRIBE OUTPUT of {n} columns into the descriptor {name}, which
  has WITH MAX {most}: the pages disagree on what it leaves (Pro*COBOL Programmer's Guide 10.2, 10-22 to 10-23:
  COUNT below 0; Database Error Messages 19, 154-7: SQL-02149)` followed by the registry suffix of `USQ161`
  (`USQ161 unspecified.sql.describe-above-max-count, unknown: ... (searched: ...); [unspecified] in cobaltite.toml or
  --unspecified USQ161=<level> accepts it with unguaranteed`, with `; measured was asked, but no source may be
  measured for SQL` before that offer at `measured`). The descriptor keeps its `COUNT` and items; nothing of the statement
  is done; the program stops.
- **`USQ161` at `unguaranteed`**: not a refusal: notice with the value `minus-n`, `COUNT = -n`, SQLCODE 0, SQLSTATE
  00000, no items.
- **A retired setting**: `USQ030=...` or `unspecified.sql.describe-name-too-long=...`, in `cobaltite.toml` or on the
  command line, ends when the policy is read: `USQ030 is no longer a point, so remove this setting: a page settles
  it: ...` (with the name as written).
- **Kept refusals**: `USQ041` (also with a negative `COUNT`), `USQ031`, `USQ037`, `USQ043`, `USQ124`, the address 0
  of step 4, `most < 0` of step 2, and the checks of an answer (a column without `oracle-type` or `nullable`) before
  any of the points.
- **Removed**: SQL-02149 at `DESCRIBE OUTPUT` above `WITH MAX`, and the message "as the last DESCRIBE into the
  descriptor ... ended with SQL-02149 ... deallocate it and allocate it WITH MAX of more items".

## What changes for programs (Affected)

- **A program with a Method 4 name longer than `MAX-VNAMEL` that does not read that `CUR-VNAMEL` after the
  `DESCRIBE`** runs where today it stops at the `DESCRIBE` with `USQ030`: the buffer has the first `MAX-VNAMEL`
  bytes of the name and the length table the cut length. The guide tells it with an example to copy.
- **The same program which reads `CUR-VNAMEL` after the `DESCRIBE`** stops at the `DESCRIBE` with `USQ160` where
  today it stops with `USQ030`; with `--unspecified USQ160=unguaranteed` it runs with the cut length, `CUR-VNAMEL` =
  `MAX-VNAMEL`, and a warning.
- **A project or command line which sets `USQ030` or its old long name** stops before the run with the retired
  setting message, where today the setting is accepted (the statement is refused only when reached); remove the
  setting.
- **A program whose `DESCRIBE OUTPUT` has more columns than `WITH MAX`** stops at the `DESCRIBE` with `USQ161`
  where today the statement ends with SQL-02149 (-2149), the program goes on under `WHENEVER SQLERROR`, and the
  descriptor is refused afterwards until a `DESCRIBE` or `DEALLOCATE`. This includes a program which catches
  SQL-02149 and deallocates and allocates the descriptor again: it stops at the `DESCRIBE` now. Remedy: allocate
  the descriptor with `WITH MAX` at least the number of columns, or `--unspecified USQ161=unguaranteed`, which
  gives `COUNT = -n` with SQLCODE 0 and a warning.
- **A program whose `DESCRIBE INPUT` has more place-holders than `WITH MAX`** stops at the `DESCRIBE` as today, now
  with the words of `USQ161`; `--unspecified USQ161=unguaranteed` runs with `COUNT = -n` (today it stops at every
  level).
- **No other program that ran to completion today gives another output**: a name which fits its buffer, a name whose
  `CUR-VNAMEL` is not read, a `DESCRIBE` within `WITH MAX`, `USQ041` and the other points keep their result.

## Tests

In `crates/cobaltite-interp/tests/sql/cases.rs` (the Java runtime runs them too, `crates/cobaltite-java/tests/sql.rs`):

- `describe_cut_name_usq160_11_9_11_10_15_3_8` (name cut and `CUR-VNAMEL`):
  a bind name of 10 bytes into `MAX-VNAMEL` 5 (and 6 into 5) at the default without reading `CUR-VNAMEL`: SQLDFND 1,
  SQLCODE 0, the buffer `DEPAR`, no refusal; at the default reading `CUR-VNAMEL(1)`: refused at the `DESCRIBE` with
  `USQ160`, the buffer unchanged, output before it only; at `measured`: refused with "no source may be measured";
  at `unguaranteed`: warning `USQ160`, buffer `DEPAR`, `CUR-VNAMEL` 5, SQLDFND 1; `MAX-VNAMEL` 10: `DEPARTMENT`,
  `CUR-VNAMEL` 10, no point; `MAX-VNAMEL` 0: buffer empty, `CUR-VNAMEL` 0 (read: `USQ160`); a select-list name
  `DEPARTMENT` from the answer into 5 (Method 4 has no `WITH MAX`): `DEPAR`, `USQ160` when `SELDH-CUR-VNAMEL(1)` is read;
  an indicator name `INDICATOR` 9 into `BNDDI-MAX-VNAMEL` 5 (bind name fits): `INDIC`, `BNDDI-CUR-VNAMEL` 5 when read
  at `unguaranteed`, `USQ160` at the default; a name of `あい` under `NLS_LANG` JA16SJIS (4 bytes) into 2: the buffer
  holds X'82A0' and `CUR-VNAMEL` 2; a name of `あいう` (6 bytes) into 5 at `ours`: X'82A082A282'; address 0 after
  `USQ160` at `unguaranteed` gives the address error; `most < 0` gives "the length of its buffer is -1".
- `describe_cut_name_read_place_usq160_11_9_11_10`: reads which count and do not:
  `DISPLAY BNDDH-CUR-VNAMEL(1)` (refused at default; runs at `unguaranteed`); `MOVE BNDDSC TO WS-COPY`;
  `MOVE BNDDVAR(1) TO WS-ROW`; `01 WS-ALIAS REDEFINES BNDDSC`; a read in a `PERFORM`ed paragraph; a read after a
  `CALL`; a read in a loop which returns to the paragraph of the `DESCRIBE`: refused; `DISPLAY SELDVTYP(1)`,
  `DISPLAY SELDVLN(J)` in a loop, `DISPLAY BND-DH-VNAME`, `CALL "SQLADR"`, a read of `CUR-VNAMEL` before the
  `DESCRIBE` only: run at the default with the cut buffer and the old value printed before; read before and after:
  refused; `DISPLAY BNDDI-CUR-VNAMEL(1)` with a cut bind name (main name cut, indicator table read): runs; `DISPLAY
  BNDDH-CUR-VNAMEL(1)` with a cut indicator name (bind name fits, indicator name cut): runs; the SQLDA in LINKAGE:
  refused at the default (another program can read it), runs at `unguaranteed`.
- `describe_above_max_usq161_10_22_10_23_154_7` (ANSI descriptors):
  `DESCRIBE INPUT` of 3 place-holders into `WITH MAX 2`: default refused at the `DESCRIBE` with `USQ161`, nothing
  after it runs; `measured` refused; `unguaranteed`: SQLCODE 0, SQLSTATE 00000, COUNT -3,
  `GET DESCRIPTOR VALUE 1 ... TYPE` gives 1403 and SQLSTATE 02000, notice `USQ161`; `DESCRIBE OUTPUT` of 3 columns
  into `WITH MAX 2`: the same three levels, default and measured refused, `unguaranteed` COUNT -3, SQLCODE 0,
  SQLSTATE 00000, `GET VALUE 1` no data found; within `WITH MAX` (3 into 3, 2 into 2): COUNT 3 or 2, SQLCODE 0,
  `GET VALUE 1 TYPE` its value, no point; `WITH MAX 0` with 0 place-holders: COUNT 0; with 1: `USQ161` refused,
  `unguaranteed` COUNT -1; `WITH MAX 1` with 2: the boundary MAX+1; `DESCRIBE` of a text without place-holders into
  `WITH MAX 0`: COUNT 0; order: `DESCRIBE INPUT` of a statement with `RETURNING ... INTO` and 3 place-holders into
  `WITH MAX 2` stops at `USQ043` (not `USQ161`); `DESCRIBE OUTPUT` above `WITH MAX` with a column without
  `oracle-type` gives the answer error (not `USQ161`).
- `describe_above_max_then_statements_usq161`: after an accepted `DESCRIBE INPUT` above `WITH MAX` (`USQ161`
  `unguaranteed`): `EXECUTE s USING DESCRIPTOR 'in'` stops with `USQ041` naming COUNT -3; `SET DESCRIPTOR 'in'
  COUNT = :N2` sets COUNT 2 and `GET COUNT` gives 2; a second `DESCRIBE` of a statement with 1 place-holder gives
  COUNT 1 and `GET VALUE 1 NAME` gives its name; after an accepted `DESCRIBE OUTPUT` above `WITH MAX`, a
  `DESCRIBE OUTPUT` of 1 column gives COUNT 1 and its item; `EXECUTE ... INTO DESCRIPTOR` of `RETURNING` after an
  accepted `DESCRIBE OUTPUT` with COUNT -3 stops with `USQ041`; `GET DESCRIPTOR VALUE 3` (above `WITH MAX 2`) still
  asks `USQ124`.
- `descriptor_points_in_check_lint_and_graph`: `check --for run,compile,java`, `lint` and `analyze` on a program
  with a cut name and a `DESCRIBE` above `MAX` show no refusal (the flags give no error at lowering; the points are
  asked when a statement runs) and the graph has the SQL statements and the SQLCA as today; `check` reports the
  same as today.

In `apps/cobaltite-cli/tests/statements/` (with a database; the case table rows change with them):

- `PST-114` (`apps/cobaltite-cli/tests/oracle-statements/PST114.cbl`): `DESCRIBE OUTPUT` of 3 columns into `WITH
  MAX 2` at the default is refused at the `DESCRIBE` with `USQ161` (`.out` empty, `.err` `USQ161`, state
  `refused`), where today it ends with -2149.
- `PST-256`: after `DESCRIBE OUTPUT` above `WITH MAX` accepted with `--unspecified USQ161=unguaranteed`, `GET
  DESCRIPTOR` COUNT gives -2 and SQLCODE 0 (the program displays COUNT; `.out` `describe 0`, `get 0`, `count -2`;
  state `ok`), where today it is refused after -2149.
- `PST-257`: the same option; then `DESCRIBE OUTPUT` of 1 column gives 0 and COUNT 1 (`.out` `describe 0`, `again
  0`, `count 1`; state `ok`), where today it starts with -2149.
- `PST-254`, `PST-255`, `PST-258` and the other rows of descriptors do not change.

Other places:

- `compiled programs`: `sql-descriptor-name-cut-mf` (a bind name cut, `CUR-VNAMEL` not read: buffer `DEPAR`,
  SQLDFND 1) and `sql-descriptor-name-read-usq160-mf` (`--unspecified USQ160=unguaranteed`, reads `CUR-VNAMEL`: 5
  and the warning) and `sql-descriptor-above-max-usq161-mf` (`--precompiler-option DYNAMIC=ANSI --unspecified
  USQ161=unguaranteed`: COUNT -3, SQLCODE 0) in `apps/cobaltite-cli/tests/compile/`, run by
  `compiled_programs_do_what_run_does`; a compiled program which reads `CUR-VNAMEL` at the default refuses with
  `USQ160` (`sql-descriptor-name-read-refused-mf`), and one whose `DESCRIBE OUTPUT` is above `WITH MAX` at the
  default refuses with `USQ161` (`sql-descriptor-above-max-refused-mf`), both with `.shows` holding the message as
  `sql-oracle-comp-refused-mf` does.
- `recorded names and counts` (`crates/cobaltite-rules/tests/unspecified_sql.rs`): the SQL points count from 109 to
  110, the `SQL` scope from 45 to 46, the last SQL code `USQ161`; `USQ030` in `retired` with its pages, its old
  name in `retired_names`; `USQ160` and `USQ161` in the list of points with values; a test per new point: default
  `refuse`, `measured` no source (`Why::NoSource`), `unguaranteed` `Accept` with value `cut` / `minus-n` and the
  notice "which no manual guarantees" naming its pages; `USQ041` still refused at every level.
- `old names` (`crates/cobaltite-rules/tests/unspecified.rs`): `old_names_of_retired_points_are_told` has 10 old
  names and `USQ030` with its long name refused by `Policy::take`; `registry_is_well_formed` passes.
- `policy` (`apps/cobaltite-cli/tests/policy_of_file.rs::retired_usq030_setting_is_refused`): `USQ030=unguaranteed`
  and `unspecified.sql.describe-name-too-long=unguaranteed` in `cobaltite.toml` and on the command line stop before
  the run with `USQ030 is no longer a point, so remove this setting: a page settles it:`.
- `guide examples` (`examples_of_descriptor_points_of_the_guide` in `cases.rs`): the COBOL and TOML blocks of
  `docs/using/input/sql.md`, zh and ja equal, run: the cut name at the default without reading `CUR-VNAMEL`, and
  with `USQ160=unguaranteed`; the `DESCRIBE` above `WITH MAX` at `USQ161=unguaranteed`.
- `registry file and generated Java`: `COBALTITE_WRITE_UNSPECIFIED=1` is run with
  `crates/cobaltite-java/tests/unspecified.rs` after `sql.toml` changes; `Unspecified.java` is committed.

## Docs which change with the code

- `docs/using/input/sql.md`, zh and ja: the bullet "A name longer than MAX-VNAMEL is refused ..." in "The SQLDA of
  Method 4" becomes the cut and `USQ160` (with the reading of the Pro*C page and the remedy); the bullet "- what a
  descriptor has after SQL-02149, so only DESCRIBE and DEALLOCATE take it then." and the `-2149` row of "Errors of
  descriptors" go, replaced by `USQ161` in the text below that table; the row of "Programs this changes" for
  "describes a statement with more columns than WITH MAX" gives the refusal `USQ161` and the remedy, and rows for
  the cut name and the retired `USQ030` setting are added; a new section "The name cut and DESCRIBE above WITH MAX"
  with a COBOL program and a TOML answer to copy, run by `examples_of_descriptor_points_of_the_guide` (marker
  comments as in `openesql.md`).
- `docs/unspecified-behaviour.md`, zh and ja: the table of points loses `USQ030`, gains `USQ160` and `USQ161`
  (`refuse, unguaranteed`); the summary of "Points of EXEC SQL" names both and says `USQ030` is retired; a section
  for the two points (pages, `unguaranteed` values, the reachability of `USQ160`, the refusal of `USQ161` and the
  removal of SQL-02149) and a line for the retirement of `USQ030` with its pages and old name.
- `docs/unspecified-inventory.tsv`: the row of `USQ030` becomes a retired row (`crates/cobaltite-rules/unspecified/
  sql.toml:retired`, status `retired: settled by ...`); rows for `USQ160`
  (`crates/cobaltite-description/src/sql.rs` (`sqlda_put_name_bytes`)) and `USQ161`
  (`crates/cobaltite-description/src/sql.rs` (`ansi_describe`)), each with its message.
- `docs/evidence/README.md` and `docs/evidence/sql.md`: the searches of `USQ160` and `USQ161` (pages, editions,
  web) and the readings of the cut and of the conflict of SQL-02149 with Sample Program 12 (English only; zh and ja
  copies of evidence are not changed).
- `design/procobol-statements.md` and `design/cases/procobol-statements.tsv`: the sentence which says that SQL-02149
  marks the descriptor uncertain and the row which lets only DESCRIBE and DEALLOCATE use it then go; rows `PST-114`,
  `PST-256` and `PST-257` change as under "Tests".
- `design/cases/procobol-descriptor-points.tsv`: the rows `PDC-001` to `PDC-034` get their tests and the state `ok`
  or `refused` with the code.

## Known limits

- The read flag of `USQ160` is over the control flow of `Block::end` and not a value analysis: a program which reads
  `CUR-VNAMEL` in a statement which can run after the `DESCRIBE` is refused at the default even where a branch in
  between makes that read impossible at run time. `--unspecified USQ160=unguaranteed` runs it. A subscript which is
  not a constant counts as every occurrence of its table.
- Java and compiled programs get the flags from the IR which the lowering built; they do not read COBOL again.
- A name of more than one byte cut at byte `MAX-VNAMEL` can end inside a character; no page tells another boundary.
- The number of items `n` of `USQ161` is the number of place-holders the text names (each appearance of a
  place-holder, as `USQ123` counts them) or the number of columns of the answer, as `DESCRIBE` finds them.

## Neighbours

- `USQ041` over `COUNT` (`returning_into`, `ansi_values`), `USQ031` (`oracle_values`), `USQ043` (`ansi_describe`
  before the count check), `USQ124`, `USQ037`, `USQ038`, `USQ112` and `USQ053` are not changed; the reads of their
  places in `sql.rs` and `CobolSql.java` keep their words.
- `looked_at.rs` keeps `Looks::of` and `settle` for `URR071`; `sqlda_reads` adds a second walk over the same
  accesses (`Looks` per block) and no condition of `URR071` changes.
- The fields added to `OracleSqlda` are serialized with the IR; `crates/cobaltite-native/src/sql.rs` maps places
  through `OracleSqlda::map`, which copies both flags, so compiled programs see them; Java reads them in
  `oracleSqlda`.
- `design/openesql-host-tables.md` leaves `sqlda_put_name_bytes` and `ansi_describe` to this area; its
  cases and tests (`USQ-151` to `USQ-155`) do not touch them.
