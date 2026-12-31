# Running programs of Hitachi COBOL2002

What `run`, `compile` and `java` do with programs of `--dialect HITACHI` and `HITACHI64`.

Related: [rules in files](../execution/semantic-rules.md) · [your own rule files](rule-files.md) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

**Programs of `HITACHI` and `HITACHI64` are executed.** `HITACHI-run.toml` and `HITACHI.toml` hold the values of the manuals: arithmetic with `+`, `-` and `*`, also with decimals, `ROUNDED` and `GIVING` and results of up to 30 digits; comparisons and conditions; `MOVE`; `INSPECT`; `SEARCH`; tables with `OCCURS DEPENDING ON`; `STRING` and `UNSTRING`; `PERFORM`; `SORT` of tables; `ACCEPT FROM DATE`, `DAY` and `TIME`; and the functions which its manuals name. `FUJITSU` is still refused as a whole, with `it is not known how FUJITSU executes programs`. `check`, `lint`, `format`, `layout` and `analyze` read these programs too.

**What is refused by name.** Each refusal gives the rule, its page and what to write instead. Refused are division (`DIVIDE`, `/`, `REMAINDER`), `**` and numeric functions (`run.arithmetic`); `BINARY`, `COMP` and `COMP-4` (`run.binary-byte-order`), and `COMP-5` and `COMP-X` (`run.comp-5`); `CALL`, `CANCEL` and contained programs (`run.program-names`, `run.finding-programs`); `ACCEPT` from the console (`run.accept`); floating point (`run.floating-point`); `RECURSIVE` (`run.recursion`); `STOP` with a literal (`run.stop-with-text`); pointers, objects, debugging, `REPORT` and `SORT-RETURN` (`run.pointers`, `run.objects`, `run.debug-item`, `run.debug-subjects`, `run.reports`, `run.sort.sort-return`); and files until their rules are done. OpenTP1 calls (`CBLDCRPC` and the others) are `CALL`s, so they are refused too, also with `[opentp1]` in the description: run such a program with the rules of another dialect, such as `--dialect MF` ([OpenTP1](input/README.md#opentp1)).

**Division by a constant is a product.** No value cuts a quotient at the digits of the manual: write a division by 100 as `COMPUTE C = A * 0.01`. The result is 123.45:

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9(5) value 12345.
01 c pic 9(5)v99.
01 e pic z(4)9.99.
procedure division.
compute c = a * 0.01
move c to e
display e
stop run.
```

**DISPLAY of numbers.** No page tells what `DISPLAY` shows of a number, so by default it is refused (`URR070`). Edited items need no point:

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9(2) value 5.
01 b pic 9(2) value 7.
01 c pic 9(4).
01 e pic z(2).
procedure division.
compute c = a * b
move c to e
display e
stop run.
```

With `--unspecified URR070=unguaranteed` on the command line, or in `cobaltite.toml`, a number is shown as its digits, with a sign in front if the item has one, and behind with `SIGN TRAILING SEPARATE`; one warning is given. The program shows 033:

```toml
[unspecified]
rules = { URR070 = "unguaranteed" }
```

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 n pic 9(3) value 33.
procedure division.
display n
stop run.
```

The same with items that have a sign shows -012 +012 012-; Java refuses an item with a sign there, as not yet, with `by the rule run.display-numbers = "sign-in-front"`:

```toml
[unspecified]
rules = { URR070 = "unguaranteed" }
```

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic s9(3) value -12.
01 b pic s9(3) value 12.
01 t pic s9(3) sign trailing separate value -12.
procedure division.
display a ' ' b ' ' t
stop run.
```

A numeric literal with a sign or decimals is refused in every case: write it in quotation marks.

**NOT in abbreviated conditions.** Before `>=` and `<=` it is part of the operator, and before `<>` and `UNEQUAL TO` it is logical (3021-3-605-60, pp. 455, 456 and 564, item 4). The program shows `not >= is the operator` and `not <> is logical`:

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9 value 5.
01 b pic 9 value 4.
01 c pic 9 value 7.
01 d pic 9 value 3.
procedure division.
if a not >= c and d display 'wrong' else display 'not >= is the operator' end-if
if a > b and not <> c or d display 'not <> is logical' end-if
stop run.
```

**Files are not done yet.** Every program with a file is refused before it runs, with the five rules which a file needs. The message is `it is not known how HITACHI executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, run.files.status and run.files.record-contains`:

```cobol
identification division.
program-id. M.
environment division.
input-output section.
file-control.
select f assign to 'f.dat'.
data division.
file section.
fd f.
01 r pic x(3).
procedure division.
open output f
write r from 'abc'
close f
stop run.
```

When the five rules have values, the name of a file is taken as written, cut at the first space or X'00' (3021-3-602-50, pp. 124 and 129), and no environment variable is read. An empty name stops at `OPEN` with `not supported: opening F, as its name is empty: it ends at the first space or X'00' (3021-3-602-50, p. 124)`; `stdin`, `stdout` and `stderr` stop at `OPEN` with `not supported: the file F is assigned to stdin, which is a standard file of the process (3021-3-602-50, p. 125) and not done yet`; and a word which is no data item and not of an `SD` is a device, refused with `not supported: the file F is assigned to the device SYS-01, whose path is in the environment variable CBL_SYS_01 (3021-3-602-50, p. 126), which is not done yet: write the path as a literal, or move it to a data item and assign the file to that`. `STDOUT` and `./stdout` are files of those names.

**Your own rule files.** A program compiled with `-BigEndian,Bin` gives `binary-byte-order = "big-endian"`; one compiled with `-MinusZero` gives `sign-of-zero = "dropped"`:

```toml
format = 1
name = "our-run"
extends = ["HITACHI64"]

[run]
binary-byte-order = "big-endian"
sign-of-zero = "dropped"
```

Check it with `cobaltite rules --rules our-run.toml --dialect HITACHI64 --why run.binary-byte-order`.

**Limits.** After a `READ` at the end or with an error the record area is undefined; a program that uses it gets the last record without a word. `RECORD CONTAINS 5 TO 8` over records of 5 bytes is refused. A file which another run has open is not refused with the status 93. A group with `USAGE INDEX`, `BINARY-LONG` or the like cannot be moved, compared or shown. `INITIALIZE` of a group in which something stands behind a table with `OCCURS DEPENDING ON` is refused. `CBLD_<file>` with `SAMENDIO` or `SAMAADV` is not read. Java refuses an item behind a table with `OCCURS DEPENDING ON`, an item with a sign in `DISPLAY` under `URR070`, `SORT` of a table, and `STRING` or `UNSTRING` into a group with `OCCURS DEPENDING ON`; its message for a number whose bytes are no number differs from that of `run` and compiled programs.
