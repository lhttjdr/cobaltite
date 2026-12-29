# Files of a Micro Focus program for RM/COBOL

What a program of Micro Focus gets with `FILETYPE"21"`, and what `INTEROP=RM`, `CODE-SET` in the `SELECT` and `CLOSE WITH NO REWIND` do.

Related: [indexed files](indexed-files.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

## File statuses with `FILETYPE"21"`

**With `FILETYPE"21"` the `FILE STATUS` items of all files get the statuses of RM/COBOL** (BKCGCGRMSCS003), from Enterprise Developer 2.3 on. `IDXFORMAT"21"` alone does not change them.

| Without the directive | With it | When |
| --- | --- | --- |
| 9/065 | `93` | another one has the file |
| 9/068 | `99` | another one has locked the record |
| 39, 44 | `98` | the keys or the length of the record are others than those of the file |
| 35, 37, 38, 41, 42, 43, 46 to 49 | the same | |

`93`, `98` and `99` are two characters, so that a program can compare them with `"93"`. The second byte of 9/065 is a number.

**The list of Micro Focus does not have every status. Cobaltite keeps those with two digits, such as 10, 22, 30 or 34, as they are without the directive. That is our reading of the page:** RM/COBOL itself has them with the same meaning (User's Guide 12, Appendix A). When a file gets 30 or 34, the error output says so once for the file.

For a full disk (9/007), a folder which is not there (9/009), a part record at the end of a file (9/018), a folder opened as a file (9/021), `DELETE FILE` of an open file (9/029), a corrupt index file (9/041), a broken pipe (9/042) and `WRITE` of the relative record 0 (9/129) no page has a status of RM/COBOL. The run ends there with `UFI061`. With `--unspecified UFI061=unguaranteed` the item gets what RM/COBOL itself has (User's Guide 12, Appendix A):

| Error | Without the directive | `unguaranteed` |
| --- | --- | --- |
| full disk, sequential file | 9/007 | `34` |
| full disk, relative or indexed file | 9/007 | `24` |
| `OPEN` which makes the file, in a folder which is not there | 9/009 | `35` |
| part record at the end of a file | 9/018 | `98` |
| `OPEN OUTPUT` of a folder | 9/021 | `30`, our inference |
| `DELETE FILE` of an open file | 9/029 | `41` |
| corrupt index file | 9/041 | `98` |
| broken pipe | 9/042 | `30`, our inference |
| `WRITE` of the relative record 0 | 9/129 | `24` |

The appendix has no broken pipe and no folder in place of a file. It gives errors of the operating system as 30.

### Example

```cobol
       identification division.
       program-id. rmstat.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat" file status is s.
           select g assign to "f.dat" file status is t.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       fd g.
       01 q             pic x(4).
       working-storage section.
       01 s             pic xx.
       01 t             pic xx.
       procedure division.
       main-paragraph.
           open output f.
           open input g.
           display s "/" t.
           close f.
           stop run.
```

| Options | Shown |
| --- | --- |
| none | `00/9A` |
| `--directives 'FILETYPE"21"'` | `00/93` |

`9A` is 9/065: the byte with the number 65 is the letter `A`.

### Programs which ran before

| Program | Old | New | What to do |
| --- | --- | --- | --- |
| has `FILETYPE"21"`, but neither `FILE STATUS` nor a `USE` procedure for the file, and ends at a locked file | `failed with the status 9/065` | `failed with the status 9/051` | Only the message is another one. Change what looks for the old text. A locked record is `9/057` instead of `9/068`, other keys or lengths are `9/056` instead of `39` and `44` |
| shares an `EXTERNAL` file with another program; one has `FILETYPE"21"` and the other has not, and one without the directive has `FILE STATUS` for the file | runs | refused when the second program is called: `not supported: the option FILETYPE"21", by which the statuses are those of RM/COBOL is not the same for the EXTERNAL file …`, in Java when it is translated: `not supported in Java: the EXTERNAL file …, as its description is not the same in all programs` | Give the directive to all programs which have the file, or to none |

`9/051` is `93`: the message has the second character as the number of its byte (BKCGCGRMSCS003).

### What stays refused

- `FILE STATUS` with `FILETYPE"21"` in 2.2 Update 2, whose page names only `COBFSTATCONV` for these statuses.
- `FILE STATUS` with `RM` up to 2.2 Update 2.
- `FILETYPE` with another value after the `SELECT`: set it before the `SELECT`.
- An `EXTERNAL` file with `FILE STATUS` whose programs differ in `FILETYPE"21"`: give all of them the same.

## `INTEROP=RM` in `extfh.cfg`

With `INTEROP=RM` the file handler of RM/COBOL has the files (GUID-D5474B13). It counts under any tag, and before `IDXFORMAT`.

| File which the program opens | What happens |
| --- | --- |
| record sequential, records of one length | runs; the bytes are the same |
| line sequential, or for a printer | refused when the run starts: `UFI062` |
| record sequential with records of varying length, relative, indexed | refused when the run starts |

Translated Java programs did not read `INTEROP`. They stop now as `run` and compiled programs do:

| Line in `extfh.cfg` | Java, old | Java, new | What to do |
| --- | --- | --- | --- |
| `INTEROP=ACU` | ignored, the program runs | refused when the run starts: `what INTEROP=ACU does is not done here (GUID-D5474B13)` | Take the line out |
| `INTEROP=RM`, and the program opens one of the files which are refused above | ignored, the program runs | refused when the run starts: `not supported: opening F, a relative file, as the file handler configuration file …` | Take the line out |

Take the line out of `extfh.cfg` to keep the files as those of Micro Focus. `INTEROP=ACU` is refused. Any other value, such as `rm` in small letters, is ignored, as the page says.

## `CODE-SET` in the `SELECT`

It is there only with `DIALECT"RM"` (GUID-B364669E). Without the dialect the program is refused before it runs: move the clause to the `FD`.

## `CLOSE ... WITH NO REWIND` of a line sequential file

It runs, and closes the file. The compiler of Micro Focus has the phrase for record sequential files only (HRLHLHPDF807), and takes it for a line sequential one only with `DIALECT"RM"` (sjz1742952238557). `check` says so with the warning `FIL002`. Leave the phrase out.
