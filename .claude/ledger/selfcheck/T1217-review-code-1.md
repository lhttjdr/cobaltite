# T1217 code, slices 1 and 2, review round 1: RETURN (words only; the code is right by reading)

Read: code-written.patch (= the staged tree on ba452c219), every changed branch, the 63 programs against T1217-programs.txt and the rows. Nothing of the new code was executed. With the executable of main (12:41), run and Java: a fixed file with short records (GLOBAL, EXTERNAL, WRITE FROM, RECORD CONTAINS 10, OCCURS DEPENDING ON), and an EXTERNAL GLOBAL file with UFI052 unguaranteed. Programs: `~/.cobaltite/scratch-moved/T1217/rev1`.

## To correct before the run (en, zh, ja each)

1. `told`: docs/using/compiled.md:37 (zh and ja the same line), the lead in bold, "If one program of the run writes the file with ADVANCING, a WRITE without it in another program ends the run", is not true for Micro Focus any more in the main case, fixed format on disk. The table at line 84 ("now": stops) stands under an example of fixed format without a dialect: with `--dialect MF` that program now shows `OPEN`, `END`. Say IBM in both, or give Micro Focus its own line.
2. `told`, same section, line 40: who has set `UFI052=unguaranteed`, as this page told him, gets other bytes now and no warning. The page says only that the setting has no effect. Give old (as AFTER ADVANCING 1 LINE, with a warning) and new (the record area alone, no warning), and what to write to keep the old bytes.
3. `claim`: docs/unspecified-behaviour.md:1173 (zh, ja the same line): "Refused by default at the WRITE, by Java before the run". For fixed format in all programs on a device or a process, or a closed file, Java stops at the WRITE too (`CobolFile.writeWhole`; FILES-1229 has java yes). Before the run it refuses only where the descriptions differ or one is of variable format.
4. `told`: docs/dialects/compatibility/README.md:1242 (zh:991, ja:1000): ADVANCING "can be in only some of them if the file is on disk and has fixed format in all". Java still refuses it before the run where the program without the phrase does more than write the file (FILES-1206), or has it GLOBAL (`only_writes`, java/src/files.rs). The second one run and compiled now write, with no row and no word in the guide. Tried on main with unguaranteed: run writes, Java refuses at the SELECT. Tell both, and add a row (java no) for EXTERNAL GLOBAL.
5. `claim`, a message which users see: unspecified/files.toml:412, `searched`: HRLHLHPDFC0E "tells what a WRITE without the phrase does to a line sequential file and to a list device only". The same page tells it for records of fixed length, and the end of the same message says so. Take the words of docs/unspecified-behaviour.md, and renew Unspecified.java from it.
6. `reader`, line 1 of T1217-code.tsv is not true as written: its search has `Organization::Print`, and more than the places named ask that: ir/src/undefined.rs:86, 99, 237, runtime/src/one_path.rs:195, handler.rs:206, connection.rs:767, 845, native/src/lib.rs:2017, java/src/sorting.rs:78. I went through them: none needs a change, as the organization stays `Print`. Name them with that reason.

Common cause of 1 to 4: the new section in files.md is complete, but the older pages on EXTERNAL got a sentence added while those around it still tell the state before.

## Binding for the commit, does not hold the run

- A row for UFI052 at `unguaranteed` on a device with fixed format in all programs (as FILES-1229): the new branch of `writeWhole` (`Cobol.noted`, then `own`) has no test at a level other than the default. With records of 4 and 8 bytes too: by reading, compiled writes 4 bytes of the plain record, run and Java 8 (the coder's own finding, not new with this change). Correct it, or give it a task.
- The spaces of Java behind a record with OCCURS DEPENDING ON, RECORDING MODE F, no phrase in the file: confirmed on main (run `abcdefgh`, Java `ab      `). Wrong bytes without a word, older than this task: a task of its own.
- FILES-1212 is the row to look at first in the run: Java takes the area of such a record on a way which no row went before.

## The questions of the brief

- The seven conditions: the first four and the agreement of EXTERNAL programs are decided once (`plain_record`, `agreed`) and read by run, compiled and Java. What is open is decided in `opened_at` and in `CobolFile.isOnDisk`, with the same parts: regular file, /dev/ after `.` and `..`, LPT1 and LPT2 by both names, spaces and NUL at the end. Equal by reading.
- Outside of the rule: variable format, LINAGE, REPORT, printers, LINE SEQUENTIAL, EBCDIC and the other dialects get `NextLine`, or `Alone` for GnuCOBOL, as before. Without any phrase the organization stays `Fixed`, whose branch is not changed. Where each WRITE has the phrase, `whole` is false. SORT GIVING to such a file is refused as before.
- EXTERNAL in any order: `agreed` asks all programs of the run, whichever makes the connector.
- Two SELECTs, EXTEND, CLOSE and reopen: the place is asked at each OPEN which opens, and gone at CLOSE. REWRITE passes false. The x"0A" at CLOSE stays, as `in_line` is not touched.
- Short records: the area in all three; on main Java has the same bytes as run for GLOBAL, EXTERNAL, FROM and RECORD CONTAINS 10 in a fixed file, which is the way now taken.
- The guide in files.md: affected, old, new, remedies, the same in en, zh, ja; the test runs the example and both remedies, and the bytes agree with the code by hand.
- P1 to P34: answered, but P9 and P16 only with points 1 to 4. P34: the programs are those of T1217-programs.txt but for the four rows which are now `no` in Java, and that is right.
- The two samples of the self-check: line 1 (above), and "no other test of Micro Focus looks at the bytes of such a file": my own search over all tests found none either.

After 1 to 6 the patch is free for the run; I need to see only the changed words, not the code again.
