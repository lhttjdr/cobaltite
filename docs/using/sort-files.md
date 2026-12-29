# When a program stops at `SORT` or `MERGE` of files

What to know when `check` or a run tells `SORT and MERGE of a file cannot be in …` or `MERGE names the file … twice`, or a program goes on otherwise after an error in a file of `USING` or `GIVING`, and did not with an older version of Cobaltite.

Related: [the messages of `check`](json.md) · [a group with `OCCURS DEPENDING ON`](occurs-count.md) · [all docs](../README.md)

**A `SORT` or `MERGE` of files cannot be in the declaratives, and not in an `INPUT PROCEDURE` or `OUTPUT PROCEDURE`. An error in a file of `USING` or `GIVING` performs the `USE` procedure for it.** Older versions of Cobaltite executed such a `SORT`, and ended the run at such an error although there was a `USE` procedure.

## Who is affected

Dialects: `MF`, `IBM`, `RM` and `ISO:1985`. For `GC` only a `READ` of a closed file after `SORT` changes: its `USE` procedure for a mode is that of the mode in which `SORT` opened the file, as cobc 3.2 does (measured). `SORT` of a table is allowed in all these places.

| In the program | Older versions | Now |
| --- | --- | --- |
| `SORT` or `MERGE` of a file in the declaratives | executed | refused by `check`, `run`, `compile` and `java` |
| the same in an `INPUT PROCEDURE` or `OUTPUT PROCEDURE` | executed | refused by the four |
| the same in a paragraph which such a procedure performs | executed | the run ends there: `the SORT or MERGE of … is executed in a procedure of that of …, where there can be none` |
| the same after a `GO TO` or `GOBACK` which left such a procedure, see below | executed | the run ends there with the same message |
| `MERGE` with one file name twice | executed | refused by the four |
| an error in a file of `USING` or `GIVING` with a `USE` procedure | the run ended with `… for SORT failed with the status …` | the `USE` procedure is performed |
| the same without a `USE` procedure | the run ended | as before |

- For `MF`, `SORT` goes on when the `USE` procedure comes to its end; [files](files.md) tells how, how 16 in `SORT-RETURN` ends it, and where the run stops.
- For the others the run ends then: `not supported: SORT and MERGE after the USE procedure for … came to its end, …`. For `IBM`, 16 in `SORT-RETURN` ends the `SORT` instead, and the statement after it follows.
- A `SORT` in a program which such a procedure calls is executed, not refused: a known limit.

The manuals ask for it: Micro Focus on `SORT` and `MERGE` (HRLHLHPDFC04, HRLHLHPDFA01) and on `SORT-RETURN` (HRLHLHCLANU020), Enterprise COBOL 6.4 Language Reference, pp. 396 and 447 to 453, and RM/COBOL 12 Language Reference, pp. 346 and 410. X3.23-1985 has the same rules.

## Example

The second `SORT` is in the `OUTPUT PROCEDURE` of the first:

```cobol
       identification division.
       program-id. shows.
       environment division.
       input-output section.
       file-control.
           select a assign to "a.dat".
           select b assign to "b.dat".
           select s1 assign to "s1.tmp".
           select s2 assign to "s2.tmp".
       data division.
       file section.
       fd a.
       01 ar            pic 9(2).
       fd b.
       01 br            pic 9(2).
       sd s1.
       01 r1            pic 9(2).
       sd s2.
       01 r2            pic 9(2).
       procedure division.
       main-section section.
       main-paragraph.
           open output a.
           move 3 to ar.
           write ar.
           move 1 to ar.
           write ar.
           close a.
           sort s1 ascending key r1 using a output procedure show-all.
           stop run.
       show-all section.
       show-paragraph.
           sort s2 descending key r2 using a giving b.
           return s1 at end stop run end-return.
           display r1.
           return s1 at end stop run end-return.
           display r1.
```

`check`, `run`, `compile` and `java` tell `SORT and MERGE of a file cannot be in a procedure of a SORT or MERGE`.

## A procedure left by `GO TO` or `GOBACK`

A `SORT` ends only when its last procedure comes to its end. If a `GO TO` leaves the procedure, the program is still in it, and a `SORT` or `MERGE` of another file ends the run. The same holds after a `GOBACK` or `EXIT PROGRAM` in the procedure, when the next `CALL` of the program sorts another file.

In the example without the second `SORT`, with this procedure:

```cobol
       show-all section.
       show-paragraph.
           return s1 at end go to after-sort end-return.
           display r1.
           go to show-paragraph.
       after-section section.
       after-sort.
           sort s2 descending key r2 using a giving b.
           display "sorted".
           stop run.
```

| Older versions | Now |
| --- | --- |
| `01`, `03`, `sorted` | `01`, `03`, then the run ends: `the SORT or MERGE of S2 is executed in a procedure of that of S1, where there can be none` |

Let the procedure come to its end, and write what follows after the first `SORT`. Here the line `sort s2 …` goes after that of `sort s1 …`, and the procedure is:

```cobol
       show-all section.
       show-paragraph.
           return s1 at end go to show-end end-return.
           display r1.
           go to show-paragraph.
       show-end.
           exit.
```

- In a program which is called, write `GOBACK` after the `SORT`, not in its procedure.
- For Micro Focus, `move 16 to sort-return` in the procedure also ends the `SORT`, at the next `RETURN` or `RELEASE`.

## What to do

- Write the second `SORT` before the first one, or after it. In the example its line goes before that of `sort s1`, and the program shows `01` and `03`.
- If it needs the records which the procedure returns, write them to a file there, and sort that file after the first `SORT`.
- In `MERGE`, give each file once. To write over a file which is read, name another one after `GIVING` and rename it afterwards.
- In a `USE` procedure for a file of `USING` or `GIVING`, end the program with `stop run`, or for `MF` and `IBM` the `SORT` with `move 16 to sort-return`. For a `MERGE` of `MF` only `stop run` does it. `RM` and `ISO:1985` have no `SORT-RETURN`.
