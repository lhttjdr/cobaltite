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
- **To have nothing reported,** leave out `--strict`, or write `strict = false`. Nothing then tells that the compiler of that version may refuse the program.

## Versions whose storage rules are not known

**Before 2.1, and from 3.0 to 7.0, `run`, `compile` and `java` also ask how data is stored, with or without strict mode. Set `rules = ["MF"]` under `[source]`, or give `--rules MF`.** Without it they stop with this message, and `check` gives it as a warning:

```
The storage rules of … are not known: give them with …
```

- Not needed at 2.1 to 2.3 Update 2 and at 8.0 to 12.0, whose pages on storage were read, nor without a version. There `rules = ["MF"]` and `--rules MF` change nothing, and can stay.
- **What the choice means:** the data is laid out by the rules of `MF`, those of 11.0: the bytes of each usage, the signs and the alignment. No one checked that your version does the same. If it does not, records in files, groups and what is passed to other programs can have other bytes than with your compiler.
- If you know that your version stores data otherwise, name a [rule file](../execution/semantic-rules.md) of your own in place of `MF`.
- `rules` and `--rules` do not change what strict mode reports.
