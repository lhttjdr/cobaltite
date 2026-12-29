# When a program translated to Java goes on where it ended before

What to know when a translated program does more than with an older version of Cobaltite.

Related: [indexed files of the Java runtime](java-files.md) · [all docs](../README.md)

**`GO TO` out of any phrase of a statement goes to its paragraph in Java, as in `cobaltite run`.** Java code of older versions ended the program there without a message, if the phrase was one of those below and nothing else led to the paragraph.

## Who is affected

Only programs translated with `cobaltite java`. `run` and compiled programs were right. The `GO TO` is in one of these, and before the first paragraph or in a section where nothing else goes on to its paragraph:

- `WHEN` of `SEARCH` and `SEARCH ALL`;
- `AT END-OF-PAGE` of `WRITE`;
- `ON EXCEPTION` or `ON OVERFLOW` of `CALL` of a program by its name in a literal, if that program is not among the given ones.

The older Java code has the comment `Nothing performs this` at the paragraph.

## Example

```cobol
       identification division.
       program-id. prices.
       data division.
       working-storage section.
       01 codes          pic x(6) value "A10B20".
       01 table-of-codes redefines codes.
          03 entry-of    occurs 2 indexed by x.
             05 code-of  pic x.
             05 price    pic 99.
       procedure division.
           set x to 1.
           search entry-of
               when code-of(x) = "B" go to found
           end-search.
           display "no such code".
           stop run.
       found.
           display price(x).
           call "PRTPRICE"
               on exception go to no-printer
           end-call.
           stop run.
       no-printer.
           display "not printed".
           stop run.
```

`PRTPRICE` is not there. `cobaltite run`, the compiled program and Java show:

```text
20
not printed
```

Java code of older versions showed nothing and ended with the status 0.

## What to do

- Translate the programs again with `cobaltite java`, and compile the Java code. The COBOL source stays as it is.
- Look at files and other results which the older Java code wrote: the statements after such a `GO TO` were not executed.
