# When `WRITE FROM` stops or gives another result

What to know when a program with `WRITE ... FROM`, `REWRITE ... FROM` or `RELEASE ... FROM` is refused, stops or writes another number than with an older version of Cobaltite: [who is affected](#who-is-affected), and what to do about [characters which are no number](#characters-which-are-no-number), [letters and numbers](#letters-and-numbers) and [`TRUNC"ACU"`](#truncacu).

Related: [`READ INTO`](read-into.md) · [what `MOVE` allows](move.md) · [all docs](../README.md)

**`FROM` is a `MOVE` of the item or literal to the record, and then the statement without `FROM`.** What `MOVE` refuses is refused, and a directive which counts for `MOVE` counts for `FROM`. Older versions left some of these rules out. The pages: Enterprise COBOL 6.5, WRITE, REWRITE and RELEASE (pp. 443, 445 and 487); HRLHLHPDFC0E, HRLHLHPDFB05 and HRLHLHPDFB03 of Micro Focus; X3.23-1985, VII-48, VII-53 and XI-13. GnuCOBOL does it too (cobc 3.2).

## Who is affected

`FROM` stands for all three statements.

| Who is affected | Older versions | Now | What to do |
| --- | --- | --- | --- |
| `MF` with `HOST-NUMMOVE`: a number of `USAGE DISPLAY` whose characters are no number | The characters were written, or error 163; a file which was not open gave status 48 | The run stops before anything is written, also where the file is not open | [Below](#characters-which-are-no-number) |
| `IBM`, `MF`, `GC`: a `PIC A` item to a record which is a number | Digits ran, letters stopped the run | Refused before the run | `PIC X` for the item, [below](#letters-and-numbers) |
| `IBM`, `MF`, `GC`: an integer, an edited number, a numeric literal or `ZERO` to a `PIC A` record; with `ISO:1985` the literals and `ZERO` | The characters were written | Refused before the run | `PIC X` for the record, [below](#letters-and-numbers) |
| `IBM`, `MF`: an index data item or an index-name, or a record of `USAGE INDEX` | The value was written | Refused before the run | `SET` an integer item to the index, and write from that |
| `MF`: an object reference | Its address was written; Java made a class which does not compile | Refused before the run | An object has no characters for a file: write what its methods return |
| `MF` with `TRUNC"ACU"`: a number with more digits than the picture of a `COMP-5` record | All of it was written; `java` refused a number with more digits than the bytes of the record surely hold, as one from `S9(9)` into `S9(5)` | The digits of the picture, in Java too | [Below](#truncacu) |
| `IBM`, `MF`: a function which gives a number, as `FUNCTION MAX(3 2.5)` | Refused as not supported | Refused with the page | Move it to a numeric item, and write from that |
| `ISO:1985`: such a function | Refused as not supported | Refused, without a page | Move it to a numeric item, and write from that |
| `GC`: such a function | Refused | Runs, as with cobc 3.2 | Nothing |
| `MF` with `DBCS(3)`: `G"..."` and `N"..."`; with `run` a `USAGE BIT` item | Refused | Runs | Nothing |

- With `NOIOCONV` of Micro Focus `WRITE FROM` an item is a move of groups: what `MOVE` allows and `HOST-NUMMOVE` are not asked, and of the rules of this page only an object reference is still refused; an item which shares storage with the record is still refused by [`URR061`](overlapping-operands.md). A literal or a constant of level 78 is no item and is moved as without the directive. `REWRITE` and `RELEASE` convert.
- With `--strict`, `IBM` and `ISO:1985` refuse `WRITE` and `REWRITE FROM` a literal, also a figurative constant such as `SPACES` or `ZERO`, as `RELEASE` before: their formats have an identifier alone. Without `--strict` it runs. What to do: `MOVE` the literal to the record, then the statement without `FROM`.
- With `ISO:1985` a `PIC A` item to a number, and a number to a `PIC A` record, still run: `check` tells that not all compilers can move them.
- A `JUSTIFIED` record: see [`READ INTO`](read-into.md#an-item-or-a-record-with-justified).

## Characters which are no number

With `MF` and `--directives HOST-NUMMOVE` this program stops at the `WRITE`, and the file has no record:

```cobol
       identification division.
       program-id. checked.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic x(6).
       working-storage section.
       01 code-x.
       05 code-n        pic 9(4).
       procedure division.
       main-paragraph.
           move "1a2b" to code-x.
           open output f.
           write r from code-n.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

```text
not supported: moving CODE-N with HOST-NUMMOVE, as its characters are not a valid number
```

Older versions wrote `1a2b`. What to do, one of the two:

- To write the characters as they are, write from the group around the item: `write r from code-x`. The program shows `1a2b  .`
- To write numbers only, test the item first: `if code-n is numeric`, then the `WRITE`.

## Letters and numbers

With `IBM`, `MF` and `GC` this program is refused by `check`, `run`, `compile` and `java`:

```cobol
       identification division.
       program-id. letters.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(4).
       working-storage section.
       01 code-a        pic a(4).
       procedure division.
       main-paragraph.
           move "0123" to code-a.
           open output f.
           write r from code-a.
           close f.
           open input f.
           read f.
           display r.
           close f.
           stop run.
```

```text
code-a is alphabetic, so it cannot be moved to r, which is numeric: WRITE FROM moves it as MOVE does; an item with PICTURE X is moved as an integer
```

Describe the item as `pic x(4)`. The program shows `0123`.

So is this one:

```cobol
       identification division.
       program-id. toletters.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic a(6).
       working-storage section.
       01 amount        pic 9(4).
       procedure division.
       main-paragraph.
           move 12 to amount.
           open output f.
           write r from amount.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

```text
amount is numeric, so it cannot be moved to r, which is alphabetic: WRITE FROM moves it as MOVE does; a record with PICTURE X takes it
```

Describe the record as `pic x(6)`. The program shows `0012  .`

## `TRUNC"ACU"`

With `MF` and `--directives TRUNC"ACU"`, which `DIALECT"ACU"` sets too, `FROM` cuts a number to the digits of a `COMP-5` record, as `MOVE` does (GUID-04C1CFF2). This program shows `     34567`; older versions showed `   1234567`:

```cobol
       identification division.
       program-id. digits.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic s9(5) comp-5.
       working-storage section.
       01 amount        pic s9(9).
       01 shown         pic -(9)9.
       procedure division.
       main-paragraph.
           move 1234567 to amount.
           open output f.
           write r from amount.
           close f.
           open input f.
           read f.
           move r to shown.
           display shown.
           close f.
           stop run.
```

Describe the record with as many digits as the number has: with `pic s9(9) comp-5` the program shows `   1234567`. A record which is a group gets the bytes, and nothing is cut.
