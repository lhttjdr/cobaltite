# When `RECORD DELIMITER` stops a program

What to know when a Micro Focus program is refused with `UFI053`.

Related: [the point](../unspecified-behaviour.md) · [all docs](../README.md)

**`RECORD DELIMITER IS LINE-SEQUENTIAL` or `BINARY-SEQUENTIAL` stops a program where it could change the kind of a file.** Older versions of Cobaltite ignored the clause without a word.

## Who is affected

- Dialects: `MF` without a version, `MF:VC-4.0` and every later version, and `MF:LEVEL-19` and later. Up to Visual COBOL 3.0 the clause does nothing, and nothing changes. The other dialects are not affected.
- The file is sequential, and its `ORGANIZATION` is `SEQUENTIAL` or is left out.
- The clause names another kind than the file has: `LINE-SEQUENTIAL` for a record sequential file, or `BINARY-SEQUENTIAL` for a file which the directive `SEQUENTIAL"LINE"` or `RM` makes line sequential.

The program is refused before it runs, also if it never opens the file. The message has the name of the file:

```text
not supported: RECORD DELIMITER IS LINE-SEQUENTIAL of F
```

The pages of Micro Focus from 4.0 on contradict each other. The page of the clause calls it another way to tell the organization (HRLHLHPDF209). The page of the clause for RM/COBOL has it do so only with `DIALECT"RM"` (GUID-C343BC7C), and the page on programs of RM/COBOL, of 8.0 and 11.0, says that it does not without that directive (GUID-DE0AF376).

## Example

```cobol
       identification division.
       program-id. delim.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat"
             record delimiter is line-sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       procedure division.
       main-paragraph.
           open output f.
           move "ab" to r.
           write r.
           move "c" to r.
           write r.
           close f.
           stop run.
```

| Clause of the file | `f.dat` on UNIX |
| --- | --- |
| `record delimiter is line-sequential` | refused with `UFI053` |
| the same with `--unspecified UFI053=unguaranteed` | `ab  c   ` |
| `organization is line sequential` | `ab`, `c`, each on a line |
| `organization is record sequential` | `ab  c   ` |

## What to do

- Tell the kind of the file by `ORGANIZATION` and leave `RECORD DELIMITER` out. This is what Micro Focus advises too (GUID-DE0AF376). Existing files show which one is right: a line sequential file has line ends, a record sequential one has none.
- To have the older result without a change of the programs, let the clause do nothing. The program then runs with a warning:

```sh
cobaltite run --dialect MF --unspecified UFI053=unguaranteed delim.cbl
```

## A related refusal

`ORGANIZATION BINARY SEQUENTIAL` with the directive `SEQUENTIAL"ADVANCING"` is refused with `UFI054`, as no page tells which of the two counts. Write `ORGANIZATION RECORD SEQUENTIAL` for a record sequential file, or give `--unspecified UFI054=unguaranteed`, which makes it one. No program which ran before is affected.
