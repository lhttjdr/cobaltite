# Indexed files with records of several lengths, written by a translated program

What to do when a program with a Micro Focus dialect gives 39 when it opens an indexed file that a program translated to Java has written.

Related: [translating to Java](../translation/java.md) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

**`run`, compiled programs and programs translated to Java write the same indexed file, and each reads the files of the others. A file which the Java runtime wrote in its older format has to be converted once.**

- Affected: an indexed file whose `FD` has `RECORD VARYING`, or `RECORDING MODE V`, and which was written by a translated program with an older `KeyedFile.java`. In that format each record has the longest length, with spaces after it, and the file has no header.
- Not affected: files whose records all have one length, sequential files, and files written by `run` or by a compiled program.
- Relative files are read as before. The older runtime gave each record the longest length, so a `READ` gives that length until the record is written again.

The `FILE STATUS` of `OPEN` is 39 for such a file, and the error output names the file and this page. No record is read:

```text
warning: f.dat is an indexed file whose records all have 6 characters, not one with records of several lengths. Older versions of the Java runtime wrote such files: docs/using/java-files.md tells how to convert it
```

Without a `FILE STATUS` item the run ends then with this message:

`opening F (f.dat) failed with the status 39`

## Convert the file

1. Translate the programs again, so that all have the same `KeyedFile.java`.
2. Copy the file with a program as this one. It describes the old file with records of one length, the longest, and the new one as your programs do. **Both need all the keys of your programs, the alternate ones too**: without one of them `OPEN` of the old file can give 39.
3. Put the new file in the place of the old one.

```cobol
       identification division.
       program-id. convert.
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
       fd new-file record varying from 4 to 6 depending on n.
       01 new-record.
          03 new-key      pic x(2).
          03 new-name     pic x(2).
          03 filler       pic x(2).
       working-storage section.
       01 n               pic 9(4).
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
               perform varying n from 6 by -1
                   until n = 4 or old-record(n:1) not = space
               end-perform
               write new-record from old-record
               read old-file next at end move "y" to at-end end-read
           end-perform
           close old-file new-file
           goback.
```

- **No alternate keys**: leave out the two `alternate record key` phrases, the `start` and the `if` around the first `read`.
- **Alternate keys with `DUPLICATES`**: records with the same value stay in the order in which they were written only if the old file is read by that key, as `old-name` here. With several such keys, read by the one whose order matters; for the others the records with the same value get the order in which they are copied.


The older format does not hold the length of a record. The example takes the spaces at the end off; if spaces at the end belong to your records, set `n` from the data, as the type of the record.
