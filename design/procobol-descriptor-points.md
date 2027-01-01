# Descriptor points of Pro*COBOL: the name cut of Method 4 and DESCRIBE above WITH MAX

Cases: [cases/procobol-descriptor-points.tsv](cases/procobol-descriptor-points.tsv), `PDC-`. What a user sees:
[sql.md](../docs/using/input/sql.md), "The SQLDA of Method 4" and "Descriptors of Pro*COBOL".

## Purpose and limits

This area settles two points of Pro*COBOL and retires a third:

- `USQ030` is retired: `DESCRIBE BIND VARIABLES FOR` and `DESCRIBE SELECT LIST FOR` of Oracle dynamic SQL Method 4
  cut a name which is longer than its buffer (Pro*C/C++ Programmer's Guide 19 and 26, 15.3.8 and 15.3.11;
  the same SQLDA as Pro*COBOL Programmer's Guide 10.2, 19 and 26, 11-9, 11-10). The name is cut to the number of
  bytes of the buffer, `MAX-VNAMEL`, in the buffer and in that of an indicator-variable name, and the length table gets
  the number of complete characters of the bytes stored (per Pro*C/C++ 19, 15.3.9 and 15.3.12 and Pro*COBOL 10.2,
  11-10 and 11-11, "the number of characters in each … name"): for a name which fits its buffer, that number is
  the page's rule (a multibyte name counts characters, not bytes); for a cut name, which bytes those are is `USQ160`.
- `USQ160` (`unspecified.sql.describe-cut-name-length`; new): the value of `CUR-VNAMEL` (or `BNDDI-CUR-VNAMEL`) when the name was cut: the number of
  characters of the cut name (its stored complete characters) or of the whole name. No page tells it. Refused by default
  only where the program reads that table after the `DESCRIBE` by a statement, by an end of a block or by a host variable
  of an `EXEC SQL` statement; `unguaranteed` gives the complete characters of the stored cut prefix.
- `USQ161` (`unspecified.sql.describe-above-max-count`; new): what `DESCRIBE INPUT` or `DESCRIBE OUTPUT` leaves in an ANSI descriptor when the statement has
  more items than `WITH MAX`. Sample Program 12 reads `COUNT` below 0 after both; SQL-02149 speaks of output items
  (or columns) only and says that a `DESCRIBE` of more output items than were allocated ends with an error. Refused by
  default at the `DESCRIBE`; `unguaranteed` gives `COUNT` = minus the number of items, with the statement ending well
  (SQLCODE 0, SQLSTATE 00000) and no item stored; a later `FETCH ... INTO DESCRIPTOR` with that `COUNT` stores
  nothing and ends as the FETCH itself did.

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
| Pro*COBOL Programmer's Guide 10.2 and 19, 10-10 and 10-11 | `WITH MAX occurrences` from 0 to 64K, default 100; `GET DESCRIPTOR ... = COUNT` gives the number of bind or define variables; `VALUE item_number` above `COUNT` is "no data found" (10-11). |
| Pro*COBOL Programmer's Guide 10.2 and 19, 10-19 | `FETCH [FOR array_size] cursor INTO [SQL] DESCRIPTOR`: the `FOR` array size must be at most that of `ALLOCATE`; `RETURNED_LENGTH` is undefined for fixed-length character types. No sentence speaks of a negative `COUNT`; Sample Program 12 gives the descriptor up when `COUNT < 0`. |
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
- **`FETCH ... INTO DESCRIPTOR` with `COUNT` below 0.** No page tells what a FETCH into a descriptor whose `COUNT`
  is `-n` and which has no items does (`FETCH` at 10-19, `GET` at 10-11, Sample Program 12 at 10-22 to 10-25).
  Recorded under `USQ161`'s `unguaranteed` value: no host variable is set, the cursor advances, and SQLCODE,
  SQLSTATE and `SQLERRD(3)` are those of the FETCH itself as when it stores nothing.
- **The number of characters of a name.** Pro*C 15.3.9 and 15.3.12 and Pro*COBOL 11-10 and 11-11 say "the number of
  characters" for a name which fits its buffer; the character set is that of `NLS_LANG` (4-33), so `あ` (X'82A0' in
  JA16SJIS) into `MAX-VNAMEL` 10 is 1 character, not 2. For a cut name the stored prefix can end inside a character:
  we count only its complete characters (`ours`).

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/looked_at.rs` | New `sqlda_reads` (called from `settle`, always): for each `DESCRIBE ... INTO` of Method 4 it sets `name_len_read` and `indicator_name_len_read` of the SQLDA from the places the program reads (operations, ends, host variables of `EXEC SQL` statements) which can run after the `DESCRIBE`. It uses the read places of `checks` and `hostfd`; `Looks::of` and `is_looked_at` for `URR071` do not change | run, compiled, Java (through the IR) |
| `crates/cobaltite-ir/src/sql.rs` | `oracle_sqlda` builds `OracleSqlda` with both flags `false`; `settle` fills them | all |
| `crates/cobaltite-runtime/src/sql.rs` | `OracleSqlda` gets `name_len_read: bool` and `indicator_name_len_read: bool` (`#[serde(default)]`); `OracleSqlda::map` copies them | run, compiled, Java |
| `crates/cobaltite-description/src/sql.rs` | `oracle_describe` checks all items before writing any (the pre-pass of "Steps"): each item's `MAX-VNAMEL`, `USQ160` when the flag of the table is set, the buffer address, and for the select list the answer's `oracle-type`/`oracle-length` and `nullable` per column; then it writes every item. `sqlda_put_name_bytes`/`sqlda_put_name` plan the cut bytes and the character count (complete characters of the stored bytes; `nls::code_at` and `Charset::decode`) and commit the write; `ansi_describe` asks `USQ161` for more items than `WITH MAX` (INPUT message names Sample Program 12 only, OUTPUT names Sample Program 12 and SQL-02149); `ansi_put_rows` skips the row-count check and stores nothing when `COUNT < 0`; `AnsiArea::unsure`, `TOO_FEW_ITEMS`, `after_too_few` are removed; the unit test `unknown_level_of_a_statement_is_a_defect` uses `USQ031` instead of `USQ030` | run, compiled |
| `crates/cobaltite-java/src/CobolSql.java` | The same in Java: `OracleSqlda` fields read from the IR (`oracleSqlda`), `oracleDescribe` with the check-then-write pre-pass, `sqldaPutName` with the cut, the character count (`codeAt` and the charset decoding of a code) and the flag, `ansiDescribe` with `USQ161` and its two messages, `ansiPutRows` with `COUNT < 0`; `AnsiArea.unsure` and `afterTooFew` are removed | Java |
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
2. Some place of the program reads bytes of the `CUR-VNAMEL` item (any occurrence). A place reads it when its bytes,
   in one occurrence of the SQLDA table, touch the bytes of the field in one occurrence of that table. The occurrences
   of the field are at `name_len.address + k * stride` for `k` from 0 to `dimension - 1`, with `size =
   name_len.size` and `stride` the stride of the SQLDA table (`name_len.subscripts.last().stride`). The bytes of a
   place are `[address + offset, address + offset + size)` of its first occurrence, where `offset` is the sum
   `(n_i - 1) * stride_i` over its subscripts which are constant `Number`s and 0 for each which is not, and a
   reference modification with constant start and length narrows them; without those, the item's own bytes. The read
   places of one block are:
   - every operation's places: for `Operation::Sql(s)`, **only the host variables the statement reads**: every host of
     `s.uses`, expanded by `Host::map` (the item or VARYING length and text, the indicator, the `ARRAYLEN` dimension,
     with their subscripts, cuts and parts). Not `s.into` (what the statement writes), not the places of `s.action`
     which are results, and not the descriptor fields of `s.describes_oracle`, `s.using_oracle`, `s.into_oracle`,
     `s.describes`, `s.through`, `s.describes_ansi`, `s.using_ansi`, `s.into_ansi`. So `EXEC SQL UPDATE ... SET N =
     :WS-ALIAS` after the `DESCRIBE`, where `01 WS-ALIAS REDEFINES BNDDSC`, reads it (`true`), while `FETCH ... INTO
     :WS-ALIAS` (a write) and `OPEN ... USING DESCRIPTOR BNDDSC`, `FETCH ... INTO DESCRIPTOR BNDDSC`,
     `EXECUTE ... USING DESCRIPTOR BNDDSC` (descriptor fields, which SQLLIB reads without `CUR-VNAMEL`) do not
     (`false`). A host variable `:BNDDH-CUR-VNAMEL(1)` in an `EXEC SQL` statement is refused before the run by the
     rule of subscripted host variables (Pro*COBOL Programmer's Guide 10.2, 7-3); the readable form through a
     statement is a host variable whose bytes cover the field. For every other operation, the places `Looks::operation`
     collects (`checks::uses_of_operation`, `hostfd::special_operation_places`, and the Move/String/Unstring/Compute
     cases).
   - every place an end of the block reads or carries: the condition of `Branch`; the `on` of `Switch`; for `Call`,
     the program operand, every argument (its place and a BY VALUE operand), and `Returning::Item`; for `Chain`, the
     program operand and every argument; for `Activate`, every argument and `result`; for `Debug`, each subscript's
     target `to` and expression; for `Invoke`, the object, method operands, arguments and `Returning::Item`; for
     `Leave` and `Stop`, `given`; for `StopSort`, `sort_return`; and the places which `checks::uses_of_end` and
     `hostfd::special_end_places` collect (`Cics`, `Dli`, `XmlEvent`). Other bytes are not reads:
     `DISPLAY SELDVTYP(1)`, `DISPLAY SELDVLN(J)`, `DISPLAY BND-DH-VNAME` (the buffer, outside the SQLDA), `CALL
     "SQLADR" USING ...`: `false`; `MOVE BNDDSC TO WS-COPY` (the group), `MOVE BNDDVAR(1) TO WS-ROW` (a row of the
     table), `DISPLAY WS-ALIAS(1:8)`: `true`.
3. The read can run after the `DESCRIBE`: it is a read place of an operation after the `DESCRIBE` in its block, of the
   end of its block, or of any operation or end of a block reachable from that end through the successors of
   `Block::end`:
   - `Jump(b)`: `b`.
   - `Branch { yes, no }`: `yes`, `no`.
   - `Altered { paragraph, otherwise }`: `otherwise`, and every `Alter.to` of an `Operation::Alter { paragraph: p, to }`
     of the program with `p == paragraph`.
   - `Switch { targets, otherwise }`: every target, `otherwise`.
   - `Perform { first, last, then }`: `first`, `then`.
   - `Debug { first, last, then }`: `first`, `then`.
   - `Return { procedure, next }`: `next`; the `then` of every `Perform`, `Debug` and `XmlEvent` whose `last ==
     procedure` (control comes back to the PERFORM or the event); and the `then` of every `Declare` block whose file
     has a declarative with `last == procedure` (a declarative returns to its `then`).
   - `Declare { file, then, otherwise }`: `then`, `otherwise`, and the `first` of every declarative of the file.
   - `StopSort { next }`: `next`.
   - `XmlEvent(p)`: `p.first`, `p.ask`, `p.done`.
   - `Call { then, otherwise }`: `then`, `otherwise`; `Chain { otherwise }`: `otherwise`; `Activate { then }`: `then`;
     `Cics { then }`: `then`; `Dli { then }`: `then`; `Invoke(i)`: `i.then`, `i.otherwise`; `Leave { or }`: `or`;
     `Stop`: none.
   The walk begins at the block of the `DESCRIBE` with only the operations after the `DESCRIBE` and its end; every
   block reached later, including the starting block when a successor returns to it, counts with all its operations
   and its end; a block counts once. So a paragraph performed again or in a loop counts with the read before its
   `DESCRIBE` (the previous pass wrote the value), and a `DESCRIBE` at the end of a paragraph `P` reaches a read in
   the caller after `PERFORM P` through `Return` → the `then` of the `Perform`, and a read in a paragraph performed
   after the `DESCRIBE` through `Perform` → `first`.
   - A read before the `DESCRIBE` in a straight line, with no way back to the block, does not count: the value which
     the `DESCRIBE` writes is never read, so the program runs at the default.
   - A `CALL "SUB" USING BNDDSC` after the `DESCRIBE` counts as a read through the argument place of the `CALL` end
     (the argument covers the SQLDA bytes; BY CONTENT copies it and BY REFERENCE lets the program called read it).
     A read of the SQLDA in another program through `LINKAGE` or `EXTERNAL` counts by rule 1 (shared storage).

The same walk is made for both flags of every `OracleSqlda` of `s.describes_oracle`; `using_oracle` and `into_oracle`
keep `false`. Java receives the flags in the serialized IR (`name_len_read`, `indicator_name_len_read` of
`OracleSqlda`) and uses them; it computes nothing itself.

### The ANSI descriptor

`AnsiArea::count` can be negative after an accepted `USQ161`: `-n`, where `n` is the number of place-holders of
`DESCRIBE INPUT` or of columns of `DESCRIBE OUTPUT`, and `area.items` is empty. `AnsiArea::unsure` and the error
`SQL-02149` (`TOO_FEW_ITEMS`) no longer exist: a `DESCRIBE` above `WITH MAX` either refuses at the statement or is
accepted with the negative count. Statements which read `area.count` then:
- `GET DESCRIPTOR ... = COUNT` copies `-n`; `GET DESCRIPTOR VALUE m` refuses `m < 1` with SQL-02147 and `m > area.most`
  as `USQ124`, and for `1 <= m <= most` returns "no data found" (1403, or 100 with MODE=ORACLE) as `m > area.count`
  (10-11); `SET DESCRIPTOR COUNT = k` with `k < 1` or `k > most` gives SQL-02148, and with `1 <= k <= most` sets `k`
  and resizes the items to default entries; `SET DESCRIPTOR VALUE m` gives `USQ037` while `m > count`.
- `EXECUTE ... USING DESCRIPTOR` and `RETURNING ... INTO DESCRIPTOR` ask `USQ041` because their number of host
  variables is not `count`.
- `FETCH ... INTO DESCRIPTOR` (and `FOR n FETCH ... INTO DESCRIPTOR`) with `count < 0`: the row-count check
  `row.len() != area.count` is skipped (it would fail with an internal message, and with `items` empty no item is
  written), the `FOR` array check `ansi_array` and the check of rows against `FOR n` run as today, and no host
  variable is set. The cursor advances and SQLCODE, SQLSTATE and `SQLERRD(3)` are those of the FETCH itself (0 and
  00000 for a row; the usual no-data code when there is none); the descriptor keeps `count` `-n` and no items; no
  new notice is written (`USQ161` was noticed at the `DESCRIBE`). With `count >= 0` the row-count check stays as
  today.

## Steps

### `DESCRIBE ... INTO sqlda` of Method 4

`oracle_describe` works in two phases so that a refusal leaves the SQLDA as it was: **check all items, then write all
items**. Nothing of the SQLDA is written in the first phase, and the first failure in item order is the refusal (the
same first failure as item-by-item writing would give).

For each item `j`, in the order of the tables (for bind: name of the bind variable, then name of its indicator variable
when the SQLDA has `BNDDI-VNAME`, `BNDDI-MAX-VNAMEL` and `BNDDI-CUR-VNAMEL`; for the select list: the columns in the
order of the answer):

1. For a select-list column: the answer must have `oracle-type` and `oracle-length` and `nullable` for the column
   (errors as today, Pro*COBOL 11-11, 11-15); then its name bytes (`c.name_chars` from the database or `host_bytes`
   of the name in the character set of `NLS_LANG`). For a bind variable, its name text (or that of its indicator).
2. `most` = `MAX-VNAMEL(j)`; `addr` = address of the buffer. `most < 0`: refused with `{what}: the length of its
   buffer is {most}` (as today).
3. If `name.len() > most` and the flag of that table is `true`: ask `USQ160`. At `refuse` (the default) or
   `measured` (no source of scope `SQL`) the statement stops here. At `unguaranteed` the notice is recorded for this
   item. The flag of a bind or select-list name is `name_len_read`; that of an indicator name is
   `indicator_name_len_read`.
4. `addr == 0`: refused with `{what}: the address of its buffer is 0, and `CALL "SQLADR"` has not set it (11-10)`
   (as today).
5. For a select-list NUMBER column (`oracle-type` 2): `precision` and `scale` must be in the answer (error as today,
   11-14).
6. The planned value is: `stored = min(name.len(), most)` bytes; the length table entry gets the number of
   **complete characters** of `name[..stored]` (a character is counted only when the bytes of its code decode in the
   character set of `NLS_LANG`; an incomplete trailing code of a cut name is not counted). This is the page's rule for
   a name which fits its buffer (`name.len() <= most`): Pro*C 19, 15.3.9 and 15.3.12; Pro*COBOL 10.2, 11-10 and
   11-11. For a cut name it is the recorded `unguaranteed` choice of `USQ160` (`cut`); the other reading is the
   complete characters of the whole name. When the flag is `false` and the name is cut, the same number is planned
   without asking the point.

After every item passes: write `SQLDFND` (minus the number found when it exceeds `SQLDNUM`, else the number found),
then the two notices collected at `unguaranteed` (one per cut name whose table is read), then for each item write the
`stored` bytes of its name (no later byte of the buffer is touched), its length table entry, the kind (0 for a bind
variable), the length and the other fields as today; for a bind without an indicator name its indicator length
table entry gets 0, and for a bind the type and length entries after those found up to `SQLDNUM` get 0. A refusal in
the first phase writes no byte of the SQLDA (no `SQLDFND`, buffer, length, type or length entry) and writes no notice;
the program stops with the refusal and nothing after the `DESCRIBE` runs.

### `DESCRIBE INPUT` and `DESCRIBE OUTPUT` of ANSI dynamic SQL

In `ansi_describe` (Rust) and `ansiDescribe` (Java), after the items are built (for `DESCRIBE INPUT`: the
place-holders of the text, with the `USQ043` check of a statement which has `RETURNING ... INTO` first; for
`DESCRIBE OUTPUT`: the columns of the answer, each checked for `oracle-type`/`oracle-length` — ANSI `DESCRIBE OUTPUT`
does not check `nullable`, and an answer without it runs today and after):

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
- **The length table gets the number of characters of the name.** Pro*C 19, 15.3.9 and 15.3.12 and Pro*COBOL 10.2,
  11-10 and 11-11 say `CUR-VNAMEL` is "the number of characters in each … name", in the character set of `NLS_LANG`
  (4-33). A name which fits its buffer therefore counts characters, not bytes: `あ` (X'82A0' in JA16SJIS) into
  `MAX-VNAMEL` 10 gives 1, where the code today writes the byte length 2 (`oracle_method_4` pins `+0002` today). A
  cut name counts the complete characters of its stored bytes (`ours`), as an incomplete trailing code is no
  character; `USQ160` covers whether that is the cut or the whole count.
- **`USQ160` covers both name tables, `SELD`/`BNDD` and the indicator names.** Pro*C 15.3.11 and 15.3.12 have the
  same truncation and the same length table for indicator names, and Pro*COBOL 11-10 and 11-11 write
  `BNDDI-CUR-VNAMEL` as it writes `BNDDH-CUR-VNAMEL`. The `unguaranteed` value is `cut`: the buffer holds the cut
  name, and the recorded choice is the complete characters of that stored name, with the `why` that Pro*C 15.3.8
  gives the buffer the name cut to M[i] and 15.3.9 gives C[i] the length of the name it put there; the whole
  length of the name stays refused. The message names the table it is about: `CUR-VNAMEL` for a bind or select-list
  name, `BNDDI-CUR-VNAMEL` for an indicator name.
- **`USQ160` is asked only where the program reads that `CUR-VNAMEL` table after the `DESCRIBE`.** A program whose
  result is the same under both readings runs at the default: a name cut and never read, or read only before the
  `DESCRIBE` in a path which does not return there. The analysis is the reachability and byte test of "Data and
  states", over operations, ends of blocks and the read host variables of `EXEC SQL` statements; it sees no value
  which is moved from `CUR-VNAMEL` into another item afterwards, because taking the value out of the item is a read
  of it. It does not follow a value passed to another program except through the argument place of a CALL and shared
  storage (LINKAGE, EXTERNAL, GLOBAL); the reads of another program of the run unit are not looked at.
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
  N items for the descriptor ..., which has WITH MAX M (10-10)"; the default still stops there. For `DESCRIBE INPUT`
  only Sample Program 12 speaks (no error page does), so its message names the sample and the pages 10-22 to 10-23 and
  does not mention SQL-02149; for `DESCRIBE OUTPUT` the pages disagree and the message names Sample Program 12 (10-22
  to 10-23) and SQL-02149.
- **`USQ161`'s `unguaranteed` value also covers a `FETCH ... INTO DESCRIPTOR` with `COUNT` below 0.** No page speaks
  of it; the accepted descriptor has no items, so the FETCH stores nothing and ends as the FETCH of its rows would
  (SQLCODE, SQLSTATE, `SQLERRD(3)` from the database as today). Ruled out: refusing at the FETCH (no page and no
  point, and `unguaranteed` accepted the descriptor), and storing the first `n` items (none exist).
- **A `DESCRIBE` of Method 4 checks every item before it writes any.** A refusal (USQ160, answer error, `most < 0`,
  address 0, missing precision/scale) then leaves SQLDFND and every buffer and table entry as they were, and writes
  no notice. The first refusal and the order of the per-item checks stay as today; a refusal which came after an
  earlier item was written (`SQLDFND` before the item loop and the earlier items) no longer writes that item.

## Refusals

- **`USQ160`**, in the check phase of `oracle_describe` (and `oracleDescribe`; the ask is in `sqlda_put_name_bytes` /
  `sqldaPutName` planning), where the flag of the table is `true` and the name is longer than `most`, before any byte
  of the SQLDA is written:
  `not supported: {what} is {len} bytes, but its buffer has {most}: the manual does not tell whether {table} gets
  the number of characters of the cut name or of the whole name (Pro*COBOL Programmer's Guide 10.2, 11-9, 11-10;
  Pro*C/C++ Programmer's Guide 19, 15.3.8, 15.3.9, 15.3.11, 15.3.12)` followed by the registry suffix of `USQ160`
  (`USQ160 unspecified.sql.describe-cut-name-length, unknown: ... (searched: ...); [unspecified] in cobaltite.toml or
  --unspecified USQ160=<level> accepts it with unguaranteed`, with `; measured was asked, but no source may be
  measured for SQL` before that offer at `measured`). `{what}` is "the name of a bind variable", "the name of an
  indicator variable" or "the name of a select-list item"; `{table}` is `CUR-VNAMEL` for a bind or select-list
  name and `BNDDI-CUR-VNAMEL` for an indicator name. The check runs over all items in item order before any write:
  SQLDFND, every item's buffer and length table, type and length, and every answer check of the statement leave no
  byte written; no notice of an earlier item at `unguaranteed` is written; the program stops and nothing after the
  `DESCRIBE` runs.
- **`USQ160` at `measured`**: `measured was asked, but no source may be measured for SQL` (scope `SQL`).
- **`USQ160` at `unguaranteed`**: not a refusal: notice with the value `cut` and the `why` of the registry, once for
  each statement run.
- **`USQ161`**, in `ansi_describe` (and `ansiDescribe`), where `items.len() > area.most`:
  `not supported: DESCRIBE INPUT of {n} place-holders into the descriptor {name}, which has WITH MAX {most}: Sample
  Program 12 reads a COUNT below 0 after it, and no page tells what the descriptor holds then (Pro*COBOL
  Programmer's Guide 10.2, 10-22 to 10-23)` or `not supported: DESCRIBE OUTPUT of {n} columns into the descriptor
  {name}, which has WITH MAX {most}: the pages disagree on what it leaves (Pro*COBOL Programmer's Guide 10.2, 10-22
  to 10-23, Sample Program 12: COUNT below 0; Database Error Messages 19, 154-7: SQL-02149)` followed by the
  registry suffix of `USQ161`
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
  of step 4, `most < 0` of step 2, and the checks of an answer: for `DESCRIBE OUTPUT` of ANSI, a column without
  `oracle-type`/`oracle-length` (no `nullable` check) before the count check; for `DESCRIBE SELECT LIST` of Method 4,
  `oracle-type`/`oracle-length` and `nullable` of each column before that column's name checks (in the order of the
  columns, so a bad column 2 does not come before a `USQ160` of column 1; with the check phase no item is written
  before either refusal).
- **Removed**: SQL-02149 at `DESCRIBE OUTPUT` above `WITH MAX`, and the message "as the last DESCRIBE into the
  descriptor ... ended with SQL-02149 ... deallocate it and allocate it WITH MAX of more items".

## What changes for programs (Affected)

- **A program with a Method 4 name longer than `MAX-VNAMEL` that does not read that `CUR-VNAMEL` after the
  `DESCRIBE`** runs where today it stops at the `DESCRIBE` with `USQ030`: the buffer has the first `MAX-VNAMEL`
  bytes of the name and the length table the complete characters of the stored prefix (the bytes for ASCII). The guide tells it with an example to copy.
- **The same program which reads `CUR-VNAMEL` after the `DESCRIBE`** stops at the `DESCRIBE` with `USQ160` where
  today it stops with `USQ030`; with `--unspecified USQ160=unguaranteed` it runs with the cut, `CUR-VNAMEL` =
  the complete characters of the stored prefix (`MAX-VNAMEL` for an ASCII name), and a warning.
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
- **After an accepted `USQ161` (`--unspecified USQ161=unguaranteed`), a `FETCH ... INTO DESCRIPTOR` with `COUNT`
  below 0** stores nothing and ends as the FETCH itself did; today the program cannot get past the `DESCRIBE`
  (10-10 for INPUT, -2149 for OUTPUT), and with a `COUNT` of 0 the current code stops with the internal message
  `a row of 3 has 3 values, but the descriptor out has COUNT 0`.
- **A program with a name that fits its buffer which has multibyte characters and which reads `CUR-VNAMEL`** gives
  the number of characters now (Pro*C 19, 15.3.9; Pro*COBOL 10.2, 11-10), where today it gives the number of bytes:
  `あ` in JA16SJIS into `MAX-VNAMEL` 10 gives 1 now and 2 today; `あい` 4 bytes gives 2 now and 4 today. ASCII names
  are unchanged. The existing test `cases.rs::oracle_method_4` pins `+0002` today and changes to `+0001`.
- **A program whose `DESCRIBE` of Method 4 refuses on a later item** (USQ160, answer error, address 0, `most < 0`)
  no longer leaves `SQLDFND` or an earlier item's buffer and length table written; the program still stops with the
  same refusal and nothing of the SQLDA changes.
- **No other program that ran to completion today gives another output**: a name whose `CUR-VNAMEL` is not read, a
  `DESCRIBE` within `WITH MAX`, `USQ041` and the other points keep their result.

## Tests

In `crates/cobaltite-interp/tests/sql/cases.rs` (the Java runtime runs them too, `crates/cobaltite-java/tests/sql.rs`):

- Existing tests which change:
  - `oracle_method_4` (lines 6047-6053 and 6054-6060): the fitting multibyte select-list name `あ` into `MAX-VNAMEL`
    10 expects `SELDH-CUR-VNAMEL` `+0001` (the character count; it pins `+0002` today); the short-buffer case
    (`MOVE 3 TO BNDDH-MAX-VNAMEL(J)`, bind name `BONUS` cut to 3, `CUR-VNAMEL` read after the `DESCRIBE`) stops with
    `USQ160` at the default (words with `CUR-VNAMEL`, no longer `USQ030`), and with `USQ160=unguaranteed` runs with
    buffer `BON` and `CUR-VNAMEL` 3 (the `USQ031` check stays as it is).
  - `errors_of_descriptors_sql_02145_to_02150` (lines 2806-2816): `DESCRIBE OUTPUT` of 3 columns into `WITH MAX 1`
    stops at the `DESCRIBE` with `USQ161` at the default (no `-2149`, no second negative count, no after-SQL-02149
    refusal for GET/SET/EXECUTE, and `WHENEVER SQLERROR` does not carry it); with `USQ161=unguaranteed` the
    `DESCRIBE` gives SQLCODE 0 and COUNT -2, `GET DESCRIPTOR ... = COUNT` gives -2, `SET DESCRIPTOR COUNT = 1`
    sets 1, a second `DESCRIBE` of 1 column into `WITH MAX 1` gives COUNT 1, and `EXECUTE S2 USING
    DESCRIPTOR 'd'` (one bind, COUNT -2) stops with `USQ041` naming COUNT -2; the `WHENEVER SQLERROR` case for
    `-2145` stays. The test's name and its sentence on line 96 of `design/procobol-statements.md` change to the new behaviour.
- `describe_name_length_characters_15_3_9_11_10`: a name which fits its buffer: `あ` (2 bytes JA16SJIS) into
  `MAX-VNAMEL` 10 -> `CUR-VNAMEL` 1, buffer X'82A0'; `あい` (4 bytes) into 10 -> 2; ASCII `DEPARTMENT` into 10 -> 10;
  a cut name at `unguaranteed`: `あい` (4 bytes) into 2 -> buffer X'82A0', `CUR-VNAMEL` 1 (complete character of the
  stored prefix), whole name 2 refused; `あいう` (6 bytes) into 5 -> buffer X'82A082A282', `CUR-VNAMEL` 2 (あ and い,
  the incomplete trailing byte not counted), whole name 3; ASCII `DEPARTMENT` into 5 -> 5; `CUR-VNAMEL` read: `USQ160`
  at the default.
- `describe_cut_name_usq160_11_9_11_10_15_3_8` (name cut and `CUR-VNAMEL`):
  a bind name of 10 bytes into `MAX-VNAMEL` 5 (and 6 into 5) at the default without reading `CUR-VNAMEL`: SQLDFND 1,
  SQLCODE 0, the buffer `DEPAR`, no refusal; at the default reading `CUR-VNAMEL(1)`: refused at the `DESCRIBE` with
  `USQ160`, the buffer unchanged, output before it only; at `measured`: refused with "no source may be measured";
  at `unguaranteed`: warning `USQ160`, buffer `DEPAR`, `CUR-VNAMEL` 5, SQLDFND 1; `MAX-VNAMEL` 10: `DEPARTMENT`,
  `CUR-VNAMEL` 10, no point; `MAX-VNAMEL` 0: buffer empty, `CUR-VNAMEL` 0 (read: `USQ160`); a select-list name
  `DEPARTMENT` from the answer into 5 (Method 4 has no `WITH MAX`): `DEPAR`, `USQ160` when `SELDH-CUR-VNAMEL(1)` is read;
  an indicator name `INDICATOR` 9 into `BNDDI-MAX-VNAMEL` 5 (bind name fits): `INDIC`, `BNDDI-CUR-VNAMEL` 5 when read
  at `unguaranteed`, `USQ160` at the default; a name of `あい` under `NLS_LANG` JA16SJIS (4 bytes) into 2: the buffer
  holds X'82A0' and `CUR-VNAMEL` 1; a name of `あいう` (6 bytes) into 5 at `ours`: X'82A082A282' and `CUR-VNAMEL` 2;
  address 0 after `USQ160` at `unguaranteed` gives the address error; `most < 0` gives "the length of its buffer is -1".
- `describe_cut_name_read_place_usq160_11_9_11_10`: reads which count and do not:
  `DISPLAY BNDDH-CUR-VNAMEL(1)` (refused at default; runs at `unguaranteed`); `MOVE BNDDSC TO WS-COPY`;
  `MOVE BNDDVAR(1) TO WS-ROW`; `01 WS-ALIAS REDEFINES BNDDSC`; a read in a `PERFORM`ed paragraph; a read after a
  `CALL`; `DESCRIBE` at the end of a paragraph performed once, read in the caller after `PERFORM P`; `DESCRIBE` at
  the end of a paragraph performed twice (a loop back through `Return` -> `Perform.then` -> `Perform` -> `first`), read
  at its start; an inline `PERFORM 2 TIMES` with the read at its start and the `DESCRIBE` after; `CALL "SUB" USING
  BNDDSC` after the `DESCRIBE` (argument of the `CALL` end); a read in an end: `GO TO A B DEPENDING ON
  BNDDH-CUR-VNAMEL(1)` (`Switch.on`), and a `USE FOR DEBUGGING` subscript expression; a read by an `EXEC SQL`
  statement: `EXEC SQL UPDATE T SET N = :WS-ALIAS` with `01 WS-ALIAS REDEFINES BNDDSC`; these run at the default:
  `DISPLAY SELDVTYP(1)`, `DISPLAY SELDVLN(J)` in a loop, `DISPLAY BND-DH-VNAME`, `CALL "SQLADR"`, `EXEC SQL UPDATE
  T SET N = :BND-DH-VNAME` (buffer, not CUR-VNAMEL), `EXEC SQL FETCH C INTO :WS-ALIAS` (a write into INTO),
  `OPEN ... USING DESCRIPTOR BNDDSC`, `FETCH ... INTO DESCRIPTOR BNDDSC`, `EXECUTE ... USING DESCRIPTOR BNDDSC`, a
  read of `CUR-VNAMEL` before the `DESCRIBE` only (with the old value printed before); read before and after:
  refused; `DISPLAY BNDDI-CUR-VNAMEL(1)` with a cut bind name (main name cut, indicator table read): runs; `DISPLAY
  BNDDH-CUR-VNAMEL(1)` with a cut indicator name (bind name fits, indicator name cut): runs; the SQLDA in LINKAGE:
  refused at the default (another program can read it), runs at `unguaranteed`.
- `describe_checks_all_items_before_writing_method4_11_9`: `DESCRIBE` with item 1 cut and unread and item 2 cut and
  read: at the default refused with `USQ160` at item 2, and after the refusal `SQLDFND` and item 1's buffer and
  `CUR-VNAMEL` are unchanged; at `unguaranteed` both items written; item 1 cut and read at `unguaranteed` with item 2's
  address 0: the address error stops, item 1's buffer and length unchanged, no notice; per-column answer checks:
  column 1 cut and read with column 2 missing `nullable` stops with `USQ160` at column 1 first; column 1 fits and
  column 2 missing `nullable` stops with the answer error and column 1 unchanged (today it is written first). The per-item refusal order of `PDC-019` (USQ160 before address 0, `most < 0` first) stays.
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
- `describe_above_max_fetch_into_descriptor_usq161`: after an accepted `DESCRIBE OUTPUT` above `WITH MAX` (`USQ161`
  `unguaranteed`, COUNT -3, no items): `FETCH C INTO DESCRIPTOR 'out'` of a row of 3 values (cursor of 3 columns)
  runs: SQLCODE 0, SQLSTATE 00000, nothing stored, cursor advanced (next FETCH after the last row gives the usual
  no-data code); `FOR 2 FETCH C INTO DESCRIPTOR 'out'` with the descriptor allocated `FOR 3` fetches the rows, sets
  nothing, SQLERRD(3) as for the rows, and `FOR 4` is refused as today because the allocated array is 3; the same
  after an accepted `DESCRIBE INPUT` with `FETCH ... INTO DESCRIPTOR 'in'`; run and Java (cases.rs).
- `descriptor_points_in_check_lint_and_graph`: `check --for run,compile,java`, `lint` and `analyze` on a program
  with a cut name and a `DESCRIBE` above `MAX` show no refusal (the flags give no error at lowering; the points are
  asked when a statement runs) and the graph has the SQL statements and the SQLCA as today; `check` reports the
  same as today.

In `apps/cobaltite-cli/tests/oracle-statements/` run by `apps/cobaltite-cli/tests/oracle.rs::statements_of_pro_cobol` (with a database; the rows of `design/cases/procobol-statements.tsv` change with them):

- `PST-114` (`apps/cobaltite-cli/tests/oracle-statements/PST114.cbl`): `DESCRIBE OUTPUT` of 3 columns into `WITH
  MAX 2` at the default is refused at the `DESCRIBE` with `USQ161` (`.out` empty, `.err` `USQ161`, state
  `refused`), where today it ends with -2149.
- `PST-256`: after `DESCRIBE OUTPUT` above `WITH MAX` accepted with `--unspecified USQ161=unguaranteed`, `GET
  DESCRIPTOR` COUNT gives -2 and SQLCODE 0 (the program displays COUNT; `.out` `describe 0`, `get 0`, `count -2`;
  state `ok`), where today it is refused after -2149.
- `PST-257`: the same option; then `DESCRIBE OUTPUT` of 1 column gives 0 and COUNT 1 (`.out` `describe 0`, `again
  0`, `count 1`; state `ok`), where today it starts with -2149.
- `PST-254`, `PST-255`, `PST-258`, `PST-263`, `PST-367` and the other rows of descriptors do not change.
- New database cases for the name cut, from the database description (the select-list column names) and with a
  bind name on a real database; rows added to `design/cases/procobol-statements.tsv`:
  - `PST-401`: `DESCRIBE SELECT LIST FOR` of a query whose column is named `DEPARTMENT` (created in the test's table
    or `AS DEPARTMENT`) into `MAX-VNAMEL` 5, `SELDH-CUR-VNAMEL` not read: SQLCODE 0, SQLDFND 1, buffer `DEPAR`, no
    point (`.out` shows `DEPAR`, state `ok`).
  - `PST-402`: the same, reading `SELDH-CUR-VNAMEL(1)`: default refused at the `DESCRIBE` with `USQ160` (`.err`
    `USQ160`, state `refused`, nothing after it).
  - `PST-403`: `PST-402` with `--unspecified USQ160=unguaranteed`: warning `USQ160`, SQLCODE 0, SQLDFND 1,
    `SELDH-CUR-VNAMEL` 5, buffer `DEPAR` (state `ok`).
  - `PST-404`: `DESCRIBE BIND VARIABLES FOR` of a statement with place-holder `:DEPARTMENT` into `MAX-VNAMEL` 5 on a
    real database (PREPARE and DESCRIBE sent), `BNDDH-CUR-VNAMEL` not read: SQLCODE 0, SQLDFND 1, buffer `DEPAR`
    (state `ok`).
  - `PST-405`: the same reading `BNDDH-CUR-VNAMEL(1)`: default refused with `USQ160` (state `refused`).
  - `PST-406`: `PST-405` with `--unspecified USQ160=unguaranteed`: warning `USQ160`, SQLCODE 0, SQLDFND 1,
    `BNDDH-CUR-VNAMEL` 5, buffer `DEPAR` (state `ok`).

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
  the cut name and the retired `USQ030` setting are added; the page says that `CUR-VNAMEL` for a name which fits is
  the number of characters (multibyte example), and that after an accepted `USQ161` a `FETCH ... INTO DESCRIPTOR`
  with negative `COUNT` stores nothing; a new section "The name cut and DESCRIBE above WITH MAX" with a COBOL program
  and a TOML answer to copy, run by `examples_of_descriptor_points_of_the_guide` (marker comments as in
  `openesql.md`).
- `docs/unspecified-behaviour.md`, zh and ja: the table of points loses `USQ030`, gains `USQ160` and `USQ161`
  (`refuse, unguaranteed`); the summary of "Points of EXEC SQL" names both and says `USQ030` is retired, and its
  count `25 refusals of EXEC SQL ...; USQ013 and USQ027 are retired` (line 1241) becomes `24 refusals ...; USQ013,
  USQ027 and USQ030 are retired`; a section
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
  marks the descriptor uncertain (and line 96, which names `cases.rs::errors_of_descriptors_sql_02145_to_02150`) and
  the row which lets only DESCRIBE and DEALLOCATE use it then go; rows `PST-114`, `PST-256` and `PST-257` change as
  under "Tests", and rows `PST-401` to `PST-406` are added.
- `design/cases/procobol-descriptor-points.tsv`: the rows `PDC-001` to `PDC-034` get their tests and the state `ok`
  or `refused` with the code.

## Known limits

- The read flag of `USQ160` is over the control flow of `Block::end` and not a value analysis: a program which reads
  `CUR-VNAMEL` in a statement which can run after the `DESCRIBE` is refused at the default even where a branch in
  between makes that read impossible at run time. `--unspecified USQ160=unguaranteed` runs it. A subscript which is
  not a constant counts as every occurrence of its table.
- Java and compiled programs get the flags from the IR which the lowering built; they do not read COBOL again.
- A name of more than one byte cut at byte `MAX-VNAMEL` can end inside a character; no page tells another boundary.
  The length table counts only its complete characters.
- A read through an END that is an argument of a `CALL` (BY REFERENCE) counts even if the program called does not
  read the SQLDA; `Activate` arguments/result and `Invoke` arguments/returning count likewise. This is the control
  flow and byte test, not a value analysis, so a call with the SQLDA that does not read it is refused at the default
  (`--unspecified USQ160=unguaranteed` runs it).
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
