# ANY LENGTH: a parameter whose length is that of the argument

`01 P PIC X ANY LENGTH.` in the `LINKAGE SECTION` of a Micro Focus program makes the parameter `P` take the length of the argument of each `CALL` (HRLHLHPDF403). `LENGTH OF P` and `FUNCTION LENGTH (P)` give the length of the call now, and `MOVE` to `P` changes only its characters.

Related: [tables without a greatest number](occurs-unbounded.md) · [data descriptions](../dialects/compatibility/README.md) · [all docs](../README.md)

## Who can use it

- Micro Focus only: a contained program from Visual COBOL and Enterprise Developer 2.1 to 4.0 (also Net Express 4.0), and an outermost program from 5.0 on (HRLHLHPDF403).
- `cobaltite run` and compiled programs execute it. Java refuses the program before it writes a class: `not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it`.
- `P` is a level 01 `PIC X` parameter after `USING` of the header, `BY REFERENCE`. A program with such a parameter is called by another COBOL program: as the first program of a run it is refused with `S has the parameter P with ANY LENGTH, so it has to be called by another program (HRLHLHPDF403)`.

## Example

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 given         pic x(7) value "1234567".
       procedure division.
           call "how-many" using given
           call "how-many" using by content "abc"
           stop run.
       end program shows.

       identification division.
       program-id. how-many.
       data division.
       working-storage section.
       01 k             pic 9(4).
       linkage section.
       01 p             pic x any length.
       procedure division using p.
           move function length (p) to k
           display "length " k ": [" p "]"
           move "z" to p
           goback.
       end program how-many.
```

This shows:

```
length 0007: [1234567]
length 0003: [abc]
```

A `MOVE` to `p` fills only the characters of the argument; what is behind the argument stays as it was.

## What is refused

- `P` as an argument of `CALL` (also `BY CONTENT` and a part of it), after `RETURNING`, or a section `BY REFERENCE`: `P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that`; for a section `not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an item with a length and pass that`. Write a `MOVE` to an item with a fixed length and pass that.
- An argument whose length depends on `OCCURS DEPENDING ON`, and an item of DBCS characters: `not supported: T as the argument for P of S, which has ANY LENGTH: its length depends on an OCCURS DEPENDING ON, and it is not settled which of its lengths counts; pass a part with a length, as T (1:n)`. Pass a part with a length, such as `T (1:n)`, or `T (1:3)`.
- `P` in `EXEC SQL`, in a program for CICS, in `XML GENERATE` or `JSON GENERATE`, and its address (`ADDRESS OF`, `SET ADDRESS OF`): each is refused with a message that names `ANY LENGTH` and says that Cobaltite does not take it there yet; the message names no other way to write it. On the screen (`DISPLAY AT`, `ACCEPT AT`) the message says to `MOVE` it to an item with a length and show that. As the argument of a function of the user it says to `MOVE` it to an item described as the parameter, and give that.
- A parameter `BY VALUE`, after `RETURNING`, in an `ENTRY` statement, with `STICKY-LINKAGE`, redefined, with clauses beside `PICTURE` and `USAGE`, or with `PICTURE X(n)`: refused as the page of the clause says (HRLHLHPDF402, HRLHLHPDF403, HRLHLHPDF40K).
- In the other dialects: `not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet`.
- In Java: pass the length as one more argument, and declare the item with a fixed picture or as a table with `OCCURS UNBOUNDED`, which all three ways execute from 3.0 on ([tables without a greatest number](occurs-unbounded.md)).

## Limits

- Not yet: Java, functions of the user, `PIC N`, a part after `ENTRY` and after `RETURNING`, the screen, `EXEC SQL`, CICS, XML and JSON.
- An argument with `OCCURS DEPENDING ON` and one of DBCS characters are not settled by the pages, and are refused.
