# When strict mode reports later syntax (Micro Focus)

What to write or set when `--strict` says that the version which is set does not have a form, as a later version brought it.

Related: [syntax by version, with the evidence](../dialects/compatibility-notes/diagrams.md#books-of-levels-11-and-12) · [differences between the versions](../dialects/dialect-versions.md) · [all docs](../README.md)

**A program is affected if it is checked with `--strict`, or with `strict = true` in `cobaltite.toml`, at a version older than a form which it uses.**

| Strict mode is set by | `check` and `lint` | `run`, `compile` and `java` |
| --- | --- | --- |
| `--strict` on the command line | count the form as a problem | tell the message and stop: nothing is executed or translated |
| `strict = true` in `cobaltite.toml`, with `--project` | count the form as a problem | give the message as a warning, and execute or translate the program |
| neither | do not report it | do not report it |

- **In a project `strict = true` does not stop `run`, `compile` or `java`.** To have a program stopped, run `cobaltite check --project .` first. `--strict` cannot be given together with `--project`.
- Without a version, as with `--dialect MF`, nothing of this page is reported.
- `run`, `compile` and `java` can refuse a version for another reason: [its storage rules are not known](#versions-whose-storage-rules-are-not-known).

## Which form came with which version

| Form | From | What to write before it |
| --- | --- | --- |
| In the value of a level 78: parentheses, `EXCLUSIVE OR`, `NOT`, `SIZE OF`, `LENGTH OF` a number | 5.0 (level 20) | [A constant for each step, and `LENGTH OF`](#constants-of-level-78) |
| `XML PARSE` with `ENCODING` or `VALIDATING` | Visual COBOL R4 (level 16) | `XML PARSE` without the phrase |
| `XML PARSE` with `RETURNING NATIONAL` | level 14 | `XML PARSE` without the phrase |
| `ASSEMBLY-ATTRIBUTES` | Net Express 5.0, Server Express 5.0 | nothing: it is managed COBOL |
| An arithmetic expression as a subscript, as `E(J * 2)` | Server Express 4.0 SP1 | `COMPUTE` into an item, and that item as the subscript. `E(J + 1)` is taken at every version |
| `B-AND`, `B-OR`, `B-XOR`, `B-EXOR` and `B-NOT` in an arithmetic expression | Server Express 4.0 SP2, Net Express 5.0 | `CALL` of the library routines `CBL_AND`, `CBL_OR`, `CBL_XOR` and `CBL_NOT` ([what they do](library-routines.md)) |
| An arithmetic expression as an argument of `CALL` or `INVOKE` | Net Express 4.0 (level 12) | `COMPUTE` into an item, and that item as the argument |
| `CALL` with `AS NESTED` or `AS` a prototype | Net Express 4.0 (level 12) | `CALL` with the name alone |
| `OMITTED` in `INVOKE` | Net Express 4.0 (level 12) | an argument |
| `VALUE … FROM` in a table | Net Express 4.0 (level 12) | `MOVE` to the elements |
| Several classes after `INHERITS` | Net Express 4.0 (level 12) | one class |

## Constants of level 78

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-NO PIC X(4).
       78 MAX-LEN VALUE (2 + 3) * 4.
       78 CODE-LEN VALUE SIZE OF CODE-NO.
       PROCEDURE DIVISION.
           DISPLAY MAX-LEN " " CODE-LEN
           STOP RUN.
```

```sh
cobaltite check --strict --dialect MF:VC-2.3 SIZES.cbl
```

```
… (: … (MFLEVEL 18) does not have this …, which came with 20.
… SIZE: … (MFLEVEL 18) does not have this …, which came with 20.
```

- **If your compiler takes the program,** the version is set too low. Set the one which you use, in `cobaltite.toml` or on the command line:

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-5.0"
strict = true
rules = ["MF"]
```

```sh
cobaltite check --project . SIZES.cbl
cobaltite run --project . SIZES.cbl
cobaltite check --strict --dialect MF:VC-5.0 --rules MF SIZES.cbl
cobaltite run --strict --dialect MF:VC-5.0 --rules MF SIZES.cbl
```

  `rules` and `--rules` are needed at 5.0 for `run`, `compile` and `java`: see [below](#versions-whose-storage-rules-are-not-known).

- **If the version is right,** your compiler does not have the form. Give each part in parentheses a constant of its own, and write `LENGTH OF` for `SIZE OF`. These lines, in place of the two, have the same values at every version:

```cobol
       78 PART-LEN VALUE 2 + 3.
       78 MAX-LEN VALUE PART-LEN * 4.
       78 CODE-LEN VALUE LENGTH OF CODE-NO.
```

- **Do not only take the parentheses away.** The operators are worked out from left to right, so `4 * 2 + 3` is not `4 * (2 + 3)`.
- **To have nothing reported,** leave out `--strict`, or write `strict = false`. Nothing then tells that the compiler of that version may refuse the program, but at Micro Focus 9.0 a name which is one of the eight words newly reserved there is still told as a warning ([below](#names-which-micro-focus-90-reserves)).

## Versions whose storage rules are not known

**Before 2.1, and from 3.0 to 7.0, `run`, `compile` and `java` also ask how data is stored, with or without strict mode. Set `rules = ["MF"]` under `[source]`, or give `--rules MF`.** Without it they stop with this message, and `check` gives it as a warning:

```
The storage rules of … are not known: give them with …
```

- Not needed at 2.1 to 2.3 Update 2 and at 8.0 to 12.0, whose pages on storage were read, nor without a version. There `rules = ["MF"]` and `--rules MF` change nothing, and can stay.
- **What the choice means:** the data is laid out by the rules of `MF`, those of 11.0: the bytes of each usage, the signs and the alignment. No one checked that your version does the same. If it does not, records in files, groups and what is passed to other programs can have other bytes than with your compiler.
- If you know that your version stores data otherwise, name a [rule file](../execution/semantic-rules.md) of your own in place of `MF`.
- `rules` and `--rules` do not change what strict mode reports.

## Names which Micro Focus 9.0 reserves

**At Micro Focus 9.0, without `--strict`, a name which is one of the eight words that 9.0 newly reserves is told in a warning, and the program runs.** The words are `ALLOCATE`, `FREE`, `JSON`, `END-JSON`, `JSON-CODE`, `JSON-STATUS`, `DECLARE` and `POINTER-32` (HRLHLHARES01U005; ppu1743704978514). `run`, `compile`, `java`, `check` and `lint` show the warning, at the name, and it stops nothing.
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           MOVE JSON TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF NAMES.cbl
```

```
JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"JSON" or $SET MFLEVEL"18" at the start of the source (ppu1743704978514).
```

- **To keep the name,** put `$SET REMOVE"JSON"` or `$SET MFLEVEL"18"` at the start of the source, or give the item another name. `MFLEVEL"18"` sets the level of reserved words for the whole program; `check` and `lint` say nothing then, and `--strict` is clean.
```cobol
      $SET REMOVE"JSON"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           MOVE JSON TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF NAMES.cbl
```

  It prints `ABCD`.

- **`FREE` and `ALLOCATE`** are told in the same way, but the warning names only `REMOVE`: `$SET MFLEVEL"18"` does not stop the 9.0 grammar from reading `MOVE FREE TO X` as the statement `MOVE` and `FREE TO X`.
```
FREE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"FREE" at the start of the source (ppu1743704978514).
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ALLOC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ALLOCATE PIC X(4) VALUE "WXYZ".
       01 X PIC X(4) VALUE "WXYZ".
       PROCEDURE DIVISION.
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF ALLOC.cbl
```

```
ALLOCATE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"ALLOCATE" at the start of the source (ppu1743704978514).
```

  `$SET REMOVE"ALLOCATE"` or `$SET REMOVE"FREE"` takes the warning away. `$SET MFLEVEL"18"` takes it away too, but does not stop `MOVE FREE TO X` and `MOVE ALLOCATE TO X` from being read as two statements (`TO is not defined` or `not understood: TO X`, and `not supported: MOVE`).

- **A word which is declared nowhere** and is one of `JSON`, `END-JSON`, `DECLARE` and `POINTER-32` is told as not defined, with the word as the reason.
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNDEF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY JSON
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF UNDEF.cbl
```

```
JSON is not defined: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22). Give it another name, or declare it and put $SET REMOVE"JSON" or $SET MFLEVEL"18" at the start of the source (ppu1743704978514).
```

- **To use it,** declare the item and put `$SET REMOVE"JSON"` or `$SET MFLEVEL"18"` at the start of the source. The directive alone leaves `JSON is not defined`.
```cobol
      $SET REMOVE"JSON"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DECL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           DISPLAY JSON
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF DECL.cbl
```

  It prints `ABCD`. The same holds with `$SET MFLEVEL"18"`.

- **`MOVE FREE TO X`** at 9.0 is read as `MOVE` and `FREE TO X`: `TO` is the name which is not defined, and the message names `FREE` and the verb before it. Write `$SET REMOVE"FREE"` at the start of the source and declare `FREE`.
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FRX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       PROCEDURE DIVISION.
           MOVE FREE TO X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF FRX.cbl
```

```
TO is not defined: FREE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and starts a FREE statement, so MOVE has no operand. To use FREE as a name, give it another name, or declare FREE and put $SET REMOVE"FREE" at the start of the source (ppu1743704978514).
```

```cobol
      $SET REMOVE"FREE"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FREE PIC X(4) VALUE "ABCD".
       01 X PIC X(4).
       PROCEDURE DIVISION.
           MOVE FREE TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF FR.cbl
```

  It prints `ABCD`. With `$SET MFLEVEL"18"` and `01 FREE`, `run` still says `TO is not defined` and `not supported: MOVE`.

- **With `--strict`** the old message comes instead and nothing runs: `JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22).` `--strict` also reports any reserved word in these positions, not only the eight: a `DECLARE` local name, a `FUNCTION-ID`, an `RD` or report group, a class, interface, method, property, delegate, enum, iterator, valuetype or attribute name, and a prototype name (for example `DECLARE ACCESS AS BINARY-LONG.`, `CLASS-ID. ACCESS.`, `RD ACCESS.`, `ITERATOR-ID. ACCESS.`), which were silent before.
- **What else at 9.0:** `ASSIGN TO` a word declared nowhere is refused with the pages of 9.0 ([A word which the program does not declare](input/README.md#a-word-which-the-program-does-not-declare)), and `p::a` on a pointer is refused with What's New 9.0 ([pointer dereferencing](../dialects/compatibility-notes/diagrams.md)).
