# Indexed files and their keys (Micro Focus)

What `OPEN` of an indexed file does when the program names other keys than those the file was made with, and how to make an existing file anew so that this is found.

Related: [compatibility](../dialects/compatibility/README.md) · [indexed files written by Java](java-files.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

**An indexed file which a Micro Focus program makes begins with a record of its keys. A program which opens it with other keys gets the file status 39 (HRLHLPDF613U907, HRCDRHCDIR3Z). A file without that record is read as it is, and other keys are found only where its records contradict them.**

- The record is written when the file is made: by `OPEN OUTPUT`, by `SORT` or `MERGE` with `GIVING`, and by `OPEN I-O` or `EXTEND` of an `OPTIONAL` file which is not there.
- **An existing file is never changed into one with the record**, also not by `OPEN I-O` or `EXTEND`. So nothing below happens to a file until it is made anew.
- `run`, compiled programs and programs translated to Java write and read the same file.
- Programs of other dialects make files without the record. They read one with it, and keep it.
- A file has the record if its first line is `cobaltite indexed file 2`, or `cobaltite indexed file 3` where a key has [`SUPPRESS`](sparse-keys.md), or `cobaltite indexed file 4` where a key has several parts; `head -c 24 <file>` shows it.

## Who is affected

These programs do something else with a file which has the record than with one which has not.

| Program | File without the record | File with the record | What to do |
| --- | --- | --- | --- |
| Names fewer or more keys, a key at another place or with another length, or `DUPLICATES` or `SUPPRESS` for a key where the file has none, or the other way | `OPEN` gives 00, or 39 where two records contradict a key | 39 | Name all keys as the file has them. With fewer keys `NOKEYCHECK` helps too; for a key which the file does not have it depends on the release: [below](#nokeycheck) |
| Has records of another fixed length | 00 where the length of the file is a multiple of it | 39 | Use the record length of the file |
| Has records of several lengths, with another shortest or longest one | 00 | refused: `UFI045` | Use the sizes of the file, or accept the point |
| Is one of Micro Focus, IBM or ISO and reads the file with `ORGANIZATION SEQUENTIAL` or `RELATIVE` | `SEQUENTIAL`: the records | 39 | Open it as `INDEXED` with `ACCESS SEQUENTIAL` |
| Reads it as `LINE SEQUENTIAL` | the content as lines | Micro Focus: refused, `UFI046`; IBM and ISO: 39 | the same |
| Has `NOKEYCHECK` and another record key | 00, or refused where the records contradict the key | 00, and refused at the first statement which uses the record key without naming it: `URR055` | Name the record key of the file |
| Has `NOKEYCHECK` and an alternate key which the file does not have | 00, and `READ` by it finds the records | 39 at the `READ` or `START` which names it; in Object COBOL 4.1, Net Express 3 and Server Express 2.0 39 at `OPEN` | Name the alternate key as the file has it, or make the file anew with that key |
| Is one of COBOL 3.2 with `isam_open_key_check=FALSE`, the default, and has other keys | 00, or refused where the records contradict them | refused: `URR054` | Name all keys, or set it to `TRUE` for 39 |
| Is one of IBM or ISO with other keys or record lengths | 00, or 39 where the records contradict them | 39 | Name the keys of the file |
| Is one of GnuCOBOL with other keys or record lengths | the same | refused: `UFI047` | the same |
| Is one of GnuCOBOL and has it `SEQUENTIAL` or `LINE SEQUENTIAL` | the records, or the content as lines | refused: `UFI049`; at `measured` the bytes, with the header in front, as cobc 3.2 reads them | Open it as `INDEXED` with `ACCESS SEQUENTIAL` |
| Is one of GnuCOBOL and has it `RELATIVE` | 39 | refused: `UFI047` | the same |
| Two runs which have the file open together, with other keys | exit code 3, `the two do not describe its records in the same way` | 39 for the second | Name the same keys in both |

- The same alternate keys in another order, other names, and a key of another class at the same place are the same keys: `OPEN` gives 00.
- Without a `FILE STATUS` item, 39 ends the run with `opening F (f.dat) failed with the status 39`.
- **What reads the bytes of the file** — a comparison with an expected file, a tool of another product, `CBL_READ_FILE` — finds the record in front. Give such a tool a sequential copy, written by a program which reads the file as an indexed one.
- **Older versions of Cobaltite and classes which they translated** do not know the record. As an indexed file they give 39. As a sequential file they read the record as data, without a message: use one version for all programs of a file, and translate programs to Java again.
- A file whose record is cut off or cannot be right gives 9/041, `X"3929"`, "corrupt indexed file", in a program of Micro Focus. In one of IBM or ISO it gives 39, and one of GnuCOBOL is refused: `UFI047`. Make it anew, or take a copy.

If `KEYCHECK` is written in the program or the options, an `OPEN` of a file without the record says once that it cannot do what is asked:

```text
warning: the keys of F (f.dat) cannot be checked, as KEYCHECK asks (HRCDRHCDIR3Z): the file does not have the record of its keys, which one has that a program of Micro Focus makes here with OPEN OUTPUT: docs/using/indexed-files.md
```

## `NOKEYCHECK`

With `NOKEYCHECK` a program can name other keys than the file has. The keys of the file stay as they are: a `WRITE` also keeps the order and the uniqueness of those which the program does not name.

- A key which is none of the file gives 39 where `READ` or `START` names it with `KEY` (HRCDRHCDIR3Z).
- In Object COBOL 4.1, Net Express 3 and Server Express 2.0 only the number of keys is not checked: a key which is none of the file gives 39 at `OPEN`. So `NOKEYCHECK` does not help there for a key at another place or of another length: name it as the file has it, or leave it out if it is an alternate key.

## The file handler configuration file

`extfh.cfg` can have `IDXFORMAT` and `KEYCHECK`, which are directives too. In Server Express and Net Express, levels 11 and 12 included, **the file wins over the directives**; from Enterprise Developer 2.1 on, level 16, `IDXFORMAT` of the program wins. A written `KEYCHECK=ON` against `NOKEYCHECK` is settled only for the first two.

| Program | Old | New | What to do |
| --- | --- | --- | --- |
| Server Express, Net Express: has `IDXFORMAT"0"`, `IDXFORMAT"8"` or `FILETYPE"0"`, and `extfh.cfg` has another format | the program ran by its directive | refused when it starts, exit code 3 | Take `IDXFORMAT` out of `extfh.cfg`, or set it to `0` or `8` |
| Object COBOL 4.1: the same with `IDXFORMAT"0"` | the same | refused when it starts | the same, or `IDXFORMAT"8"` in the program |
| COBOL 3.2 and earlier, levels 13 to 15: the same | the same | refused when it starts: `UFI050` | the same, or `--unspecified UFI050=unguaranteed`, with which the directive counts |
| Server Express, Net Express: has `NOKEYCHECK`, and `extfh.cfg` has `KEYCHECK=ON` under `[XFH-DEFAULT]` | other keys: 00 | other keys: 39 at `OPEN` | Take the line out, or name the keys of the file |
| The same under the tag of a file or a folder | other keys: 00 | refused when it starts | the same |
| Every other release, Visual COBOL and Enterprise Developer too: has `NOKEYCHECK`, and `extfh.cfg` has `KEYCHECK=ON` under any tag | other keys: 00 | refused when it starts: `UFI051` | Take `KEYCHECK` out of `extfh.cfg`, as `ON` is its default; or `--unspecified UFI051=unguaranteed`, with which the directive counts |

Only programs with a statement which opens an indexed file are concerned. `run`, compiled programs and Java do the same.

A **program translated to Java** by an older version of Cobaltite ignores these entries: translate it again. It then also stops at its start, as `run` does, also where Java code starts it without its `main`, for these lines of `extfh.cfg`:

- another format than `0` and `8`, also where the program has no directive; `KEYCHECK=OFF`; a value which is none: take the line out, or write `IDXFORMAT=8` or `KEYCHECK=ON`
- an option before the first tag: put it below a tag such as `[XFH-DEFAULT]`
- one of the two names in small letters: write it in capital letters
- a tag without its `]`: write it as `[name]`
- a line which is neither a tag nor an option, such as a comment, and a file which is not in UTF-8: take the line out, and store the file in UTF-8

For example, with `--dialect MF:SX-4.0-SP2` a program with `$set idxformat"0"` and this `extfh.cfg`

```ini
[XFH-DEFAULT]
IDXFORMAT=3
```

stops before its first statement: `not supported: opening FA, an indexed file, as the file handler configuration file extfh.cfg has IDXFORMAT=3 under [XFH-DEFAULT]`. The end of the message is `the file wins over the directive IDXFORMAT, which the program has (mgdirs of Server Express). Take IDXFORMAT out of the file, or set it to 0 or 8`.

## `IDXFORMAT"21"` and `FILETYPE"21"`

A program with one of them runs, from 2.2 Update 2 on. Its indexed files are the same as without it, not files of RM/COBOL, and the error output says so once for each file. A file with the mark of RM/COBOL is refused and left as it is. With `FILETYPE"21"` the statuses of all files are those of RM/COBOL: [files for RM/COBOL](rm-files.md).

## Make an existing file anew

1. Copy the file with a program as this one. **Both files need all the keys of your programs, the alternate ones too**: the new file records those which this program names.
2. Put the new file in the place of the old one.

```cobol
       identification division.
       program-id. renew.
       environment division.
       input-output section.
       file-control.
           select old-file assign to "old.dat"
               organization indexed access dynamic
               record key old-key
               alternate record key old-name with duplicates.
           select new-file assign to "new.dat"
               organization indexed access dynamic
               record key new-key
               alternate record key new-name with duplicates.
       data division.
       file section.
       fd old-file.
       01 old-record.
          03 old-key      pic x(2).
          03 old-name     pic x(2).
          03 filler       pic x(2).
       fd new-file.
       01 new-record.
          03 new-key      pic x(2).
          03 new-name     pic x(2).
          03 filler       pic x(2).
       working-storage section.
       01 at-end          pic x value "n".
       procedure division.
           open input old-file output new-file
           move low-values to old-name
           start old-file key >= old-name
               invalid key move "y" to at-end
           end-start
           if at-end = "n"
               read old-file next at end move "y" to at-end end-read
           end-if
           perform until at-end = "y"
               write new-record from old-record
               read old-file next at end move "y" to at-end end-read
           end-perform
           close old-file new-file
           goback.
```

- **No alternate keys**: leave out the two `alternate record key` phrases, the `start` and the `if` around the first `read`.
- **One alternate key with `DUPLICATES`**: read the old file by it, as `old-name` here. Records with the same value then stay in the order in which they were written.
- **Two or more alternate keys with `DUPLICATES`**: no order of copying keeps the order of the duplicates of all of them in every case. Read by the key whose order matters. If it matters for more than one, leave the file without the record.

## A file with a second name (hard link)

On UNIX all names of a relative or indexed file have what `CLOSE` wrote (HRLHLHPDFA07: the table of `OPEN` is of the file).

| | Old | New |
| --- | --- | --- |
| a program changes the file by one name | the other name keeps the old records | both names have the change |
| two runs open it by different names | both open it, and each loses the changes of the other | the second one gets the status 9/065 |
| the same with `LOCK MODE`, `SHARING` or `AUTOLOCK` in both | as above | the second `OPEN` is refused: use one name in both programs |

What to do: a hard link is no backup. Make a real copy (`cp`, not `ln` or `cp -l`). Details: [execution notes](../dialects/compatibility/execution.md).

## A file which was not written to its end

`CLOSE` writes a relative or indexed file where it is, not as a new file, in two cases: the file has a second name (hard link), or the program can make no file in its folder. If the run is killed, or the disk fails, in the middle of that, the file has parts of its old and its new content. Every later `OPEN` stops the program then, in every dialect:

```text
not supported: OPEN INPUT of the file F (data): a run was broken off while it wrote the file where it is, or is writing it now, so it can have parts of its old and its new content; the file was not opened. All of the new content is in /data/data.4711.whole. Copy that over the file (cp /data/data.4711.whole data, which keeps other names of the file), or delete /data/data.4711.whole to go on with the file as it is
```

- **Take the changes of that run**: `cp` the copy over the file, as the message says. Do not use `mv`: the other names of the file would keep the broken content. The next `OPEN` removes the copy.
- **Go on with the file as it is**: delete the copy. The file can be damaged.
- The copy is beside the file, or in `/var/tmp` where the folder is closed to the program. Only the user who ran the program can read it.
- Use or delete a copy in `/var/tmp` soon. Many systems delete old files there by themselves (systemd: after 30 days). The message goes with the copy, and the damaged file is opened without a word.
- Another user can block an `OPEN` with a file in `/var/tmp`. The message then names that user and says `not from that of this run, root or the owner of the file, and everybody can make files in /var/tmp`: ask them before you copy anything over the file. Keep data files with several names in a folder where the program may write: the copy is beside them then.

| | Old | New |
| --- | --- | --- |
| a file in a closed folder whose `CLOSE` was broken off | opened, with records missing or mixed, or 9/041 | refused with this message |

If no copy can be made, a warning says so before the file is written: `is written where it is; if that is broken off, it has parts of its old and its new content`.

Runs in different containers, services with `PrivateTmp` and hosts which share the file by NFS have no `/var/tmp` in common. They do not find each other by different names of a file: use one name there.
