# When `check` or `lint` says something else about unused values

What to know when `cobaltite check` or `cobaltite lint` has a new remark `DAT001` or `DAT003` for a program that did not change, or has one less than an older version of Cobaltite.

Related: [lint](lint.md) · [the graph](../ai/graph-export/README.md#a-graph-written-by-an-older-version) · [all docs](../README.md)

**The remarks follow what the statement does with the item: a host variable which PL/SQL only reads needs a value, and an item which a called program or method gets is used.** Programs run as before; only the remarks differ.

## Who is affected

| Statement | Older versions | Now |
| --- | --- | --- |
| Pro\*COBOL: `EXEC SQL CALL` or a block of PL/SQL with a host variable that is only read, as in `:A + 1` | nothing | `DAT003` if the item never gets a value |
| Pro\*COBOL: a block of PL/SQL which only gives a host variable a value, as `:A := 1` | nothing | `DAT001` if the value is never used |
| Pro\*COBOL: a host variable of `EXECUTE ... USING`, if the prepared text can give it a value: a block of PL/SQL, `CALL`, `RETURNING`, or a text which is not a literal in the file | `DAT003` if nothing else gave it a value | nothing |
| Micro Focus: the item after `RETURNING` of `INVOKE` | `DAT001` if nothing else used it | nothing: the method gets the item, with its value |
| RM/COBOL: the item after `GIVING` of `CALL` | `DAT001` if nothing else used it | nothing: the program gets the item, with its value |

- An argument of a stored procedure, as `:A` in `CALL P(:A)`, can be read and written: it has no remark.
- The pages: Pro\*COBOL Programmer's Guide 10.2, 6-3 to 6-9, 6-16 and 9-22; HRLHLHDPF602; RM/COBOL Language Reference 12, p. 283.

## New remarks: Pro\*COBOL

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 amount  pic 9(4).
       01 result  pic 9(4).
       01 total   pic 9(4).
       procedure division.
       main-paragraph.
           exec sql call p1(:amount + 1) end-exec
           exec sql execute
               begin :result := 1; end;
           end-exec
           move 1 to total
           display total
           stop run.
```

| Item | `cobaltite check --dialect MF --sql oracle` | Older versions |
| --- | --- | --- |
| `amount` | `AMOUNT is used, but never given a value` | nothing |
| `result` | `RESULT is given a value, but it is never used` | nothing |

Give `amount` a value before the statement; use `result` after it, or take it out. If it is meant so, turn the rule off for the line ([lint](lint.md)).

## Remarks which are gone: Pro\*COBOL

```cobol
       identification division.
       program-id. prep.
       data division.
       working-storage section.
       01 result  pic 9(4).
       procedure division.
       main-paragraph.
           exec sql
               prepare s1 from 'begin :x := 5; end;'
           end-exec
           exec sql execute s1 using :result end-exec
           display result
           stop run.
```

Older versions: `RESULT is used, but never given a value`. `cobaltite check --dialect MF --sql oracle` has no remark for `result`: the block gives it a value.

## Remarks which are gone: Micro Focus

```cobol
       identification division.
       program-id. inv.
       environment division.
       object section.
       class-control.
           chararray is class "chararry".
       data division.
       working-storage section.
       01 obj    object reference.
       01 result pic 9(9) comp-5.
       procedure division.
           invoke chararray "new" returning obj
           move 1 to result
           invoke obj "size" returning result
           stop run.
```

Older versions: `RESULT is given a value, but it is never used`. `cobaltite check --dialect MF` has no remark for `result`.

## Remarks which are gone: RM/COBOL

```cobol
       identification division.
       program-id. giv.
       data division.
       working-storage section.
       01 result pic s9(4) binary.
       procedure division.
       main-paragraph.
           move 1 to result.
           call "sub" giving result.
           stop run.
```

Older versions: `RESULT is given a value, but it is never used`. `cobaltite check --dialect RM` has no remark for `result`.
