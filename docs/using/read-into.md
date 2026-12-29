# When `READ INTO` gives another result with `RECORD VARYING`

What to know when a program with the dialect IBM, ISO 1985 or Micro Focus gives another result after `READ ... INTO` or `RETURN ... INTO` than with an older version of Cobaltite.

Related: [the rule](../execution/semantic-rules.md) · [your own rule files](rule-files.md) · [all docs](../README.md)

**If the `FD` or `SD` has `RECORD VARYING`, `INTO` moves the record as a group is moved: its characters, without conversion.** Older versions of Cobaltite converted it as `MOVE` does for the kind of the record.

## Who is affected

- Dialects: `IBM`, `ISO:1985` and `MF`. For GnuCOBOL see [below](#gnucobol).
- The file has `RECORD VARYING`. For line sequential files of Micro Focus the clause has no effect, so `INTO` converts there.
- The result can change in two cases:
  - The item after `INTO` is elementary and numeric, edited or `JUSTIFIED`, whatever the record is: an elementary item, a group, or several descriptions.
  - The record is numeric or edited, and the item after `INTO` is not a group.
- With Micro Focus a program could also stop with the run-time error 163, if the clause allows longer records than the `FD` describes. Now it goes on.

The manuals ask for it: Enterprise COBOL 4.2 and 6.5 (READ and RETURN) and X3.23-1985 (VII-45). The page of Micro Focus on `RETURN` has it too (HRLHLHPDFB04); its page on `READ` is silent, and the standard counts there.

## Example

The program shows what is in `amount` after the `READ`:

```cobol
       identification division.
       program-id. shows.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f record varying from 2 to 4.
       01 r             pic 9(4).
       working-storage section.
       01 amount        pic 9(8).
       01 amount-x redefines amount pic x(8).
       procedure division.
       main-paragraph.
           open output f.
           move 1234 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display amount-x ".".
           close f.
           stop run.
```

| Result | shown |
| --- | --- |
| now, a group move | `1234    .` |
| with `into-with-varying = "move"`, as older versions | `00001234.` |

## What to do

- To convert the record, leave `INTO` out and write `MOVE` after the `READ`. This gives the same result with every compiler: `read f.` and `move r to amount.`
- To have the older result without a change of the programs, name a rule file with `--rules`, or with `rules` in `cobaltite.toml`. `extends` is your dialect: `IBM`, `ISO1985` or `MF`.

`into.toml`:

```toml
format = 1
name = "INTO as before"
extends = ["IBM"]

[run.files]
into-with-varying = "move"
```

On the command line:

```sh
cobaltite run --rules into.toml --dialect IBM shows.cbl
```

## GnuCOBOL

**With the dialect `GC`, `INTO` of `READ` and `RETURN` moves the characters of the record, as cobc 3.2 does, for every file.** Older versions of Cobaltite moved the number, so the result changes for a record which is one numeric item with decimals, a sign or another usage than `DISPLAY`.

```cobol
       identification division.
       program-id. price.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display "into: " amount.
           move r to amount.
           display "move: " amount.
           close f.
           stop run.
```

It shows `into: 123.00` and `move:  12.30`; older versions showed 12.30 for both. A record with a sign or in `COMP-3` gives zero, or [stops the program](characters-to-numbers.md#when-the-program-stops) where the receiver is an integer of `USAGE DISPLAY`: cobc has no number there. To have the number, write `READ` without `INTO` and a `MOVE` after it.
