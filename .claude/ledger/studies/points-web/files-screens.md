# `files` and `screens`: what the web and the pages give (T1208, 2026-12-30)

87 points (51 files, 36 screens) and two questions: **2 points settled, 2 narrowed, 83 open; H1 (T1199) settled; T1186 open.**
"SF" is sourceforge.net/p/gnucobol (its public API), where users and maintainers of GnuCOBOL publish what the same program does with Micro Focus.
"RC" is community.rocketsoftware.com; RC pages were read only from copies which other groups fetched before the site refused. "Ours" is `target/debug/cobaltite`, tried today.

## 1. Settled

| Code | What holds, value to take | Evidence | Against, or left | Effect on programs |
| --- | --- | --- | --- | --- |
| UFI027 `ASSIGN TO` a word which nothing declares or sets | The word is an item of the compiler with **spaces**: OPEN INPUT gives 35 (that a file of that name or `DD_` changes nothing is a conclusion). New value of `unguaranteed`, or of the rule: 35 | Run: SF bugs/669, 2020-08-19, S. Sobisch, "MF VC 5.0 Test on the Linux machine", program EDFILE.COB attached (`ASSIGN TO SYSUT1`, line sequential, OPEN INPUT): not opened, `Total Messages: 0`. SF discussion/cobol/thread/0f5164db51, 2022-04-06, Visual COBOL, version not told: "with MF the value of the implicit variable is SPACE (so if not set you get status 35)" | The 35 is told, not shown as output. HRCDRHCDIR1D of 2.3 U1, 2.3 U2 and 6.0 has "an external file reference": for these the page wins, the point stays. OPEN OUTPUT with spaces: not told | Today refused; accepted, it opens the file with the name of the word (`as-assigned-word`), which **contradicts the run** |
| UFI055 OPEN INPUT in a folder which is not there | **9/009**, not 35 | Run: RC 21119, 2019-04-11, Visual COBOL (.NET), line sequential, no FILE STATUS: `'../../../files/myfile.dat' : 9/009 (ANS74)9 Directory not found`. For a missing file the same kind of message has the ANS85 code: RC 2464, 2012-01-05, Visual COBOL: `error code: 3/5 (ANS85) ... 13 File not found`; the vendor's page GUID-F0EE10E3 has `4/8 (ANS85)`. So the runtime puts the ANS85 code where one counts, and none does here. Fits `jsg1742952094026` (the extended code "if more specific") and OPEN OUTPUT, settled as 9/009 | The step from the message to FILE STATUS is a conclusion. No run on UNIX. 2464 used the RM file handler | `unguaranteed` has 35 today: a program which tests for "35" gets "9" and x"09". `docs/using/file-statuses.md` lines 18 and 72, rows FILES-281, 493, 503, 504, 507, PRT-023 |
| **H1** user function keys at first (T1199) | **UNIX: on. DOS, Windows, OS/2: off.** The pages do not contradict, they are for two systems | Page: `uiadis` of Object COBOL 4.1: "By default, on DOS, Windows and OS/2 this COBOL system disables the user function keys; on UNIX the COBOL system enables the user function keys." The same: system-reference-1-13 of COBOL for UNIX 5.0; COBOL/HP-UX Operating Guide, "Keyboard Handling Via ADIS" (3kranger.com, BB243390010.13032/80.htm); `uiadis` of Server Express 4.0 SP2 (UNIX only): "enables". Run: SF discussion/help/thread/4fa7fac95c, 2020-08-18, Object COBOL on SCO: ACCEPT without `X"AF"`, F1 to F10 end it | "initially disabled" in `uikeyc` (Server Express), system-reference-1-77 and BKCICIADISS023 names no system. Visual COBOL on UNIX: no page of its own; HRCLRHCALL6W has "depends on the run-time operating system". For Visual COBOL a post of the vendor (RC 10546, seen in a search result only) says off, system not told | Take on with `platform = "unix"`, off with `"windows"`. Without `platform`: a program which never calls `X"AF"` and gets such a key is refused, asking for `platform`. Correct "At first they are off" in `compatibility/screens.md:16`, en, zh, ja |

## 2. Narrowed

| Code | What is known now | Evidence | Still open |
| --- | --- | --- | --- |
| UFI042 WRITE ADVANCING, LINE SEQUENTIAL | `AFTER 1` puts the line end **before** the record and none after it; `AFTER 0` puts none between two records. **Our `with-line-ends` gives another result** | Run: SF bugs/604, 2021-11-10, R. Norman, "using Microfocus", program line-seq-test.cob attached (AFTER 1, AFTER 0, AFTER 1, then READ, record of 75). Read back: an empty record; `Line 1 x…` and `____` joined (75 characters, then the 13 left); `Line 2`; EOF. Ours reads "", `Line 1`, `____`, "", `Line 2` | Whether x"0D" stands after each record, as in a printer file (reading would hide it); PAGE; what CLOSE adds; the version and system. **A page says otherwise** for COBOL for UNIX 5.0 (system-reference-2-54: "A record delimiter is written after every record"), so it wins there. ED 8.0 release notes: "incorrectly writing too many blank lines. This has now been rectified": results before and after 8.0 may differ |
| UFI052 WRITE without ADVANCING into a record sequential file which also has WRITE with it | In **one** program: such a record is written as it is, without any line end | SF patches/52, 2021-10-27 and 28, R. Norman, "using Microfocus COBOL", program testcrlf.pco attached (FILE8): "records written using no BEFORE/AFTER look like RECORD SEQUENTIAL format but then the records written using BEFORE/AFTER look like LINE SEQUENTIAL format"; "a file which Microfocus is not able to correctly read" | Two programs with an EXTERNAL file: by likeness only. `unguaranteed` (`as-after-1`) is against it |

**Not settled, only leaning, value unchanged:** UFI024: RC 23002 and SF say that Object COBOL "did not handle locks between the two opens", as the registry has it. UFI009: SF feature-requests/75: "lines cannot get longer then the initial WRITE"; nothing on the rest.

## 3. New facts beside the points (for the PM)

- **Probably wrong today, no point, silent: the case of UFI052 in one program.** `SELECT F ASSIGN TO "mix.dat"`, `WRITE` without the phrase, then `BEFORE 1`: ours writes `0A` before the first record, as AFTER 1.
  The page has that only "when output is directed to a list-device (PRINTER or PRINTER-1)" (`eor1742953045181`, rule 15), and the run above has none. The words of the run are no dump: read the design first.
- **Confirmed: files for a printer.** SF bugs/725 (2021-06-11, EasiRun) has the file which Micro Focus wrote, tc2020-2.dat, 111 bytes: `0D 0C COUCOU 0D COUCOU 0D 0A 0A … 0D … 0D BEFORE 1 0D 0A BEFORE 2 0D 0A 0A …`.
  Ours gives the same control bytes for the same phrases (shorter texts in my program). A candidate for a test; licence of the attachment not looked up, so write the bytes, do not copy the file.
- F1 gives `02` in `ACCEPT … FROM ESCAPE KEY`, F10 `11` (thread 4fa7fac95c): for T0900 F1, where the form is refused.
- A relative file whose name starts with `<`: 9/004 "Illegal file name", also with sequential access (SF discussion/cobol/thread/54006dc00c, 2024-09-30). The author says elsewhere that he has Server Express 5.1. Not compared with ours.
- REWRITE of a record of the same length in a file of varying records: 00 (SF bugs/957, 2024-03-13, with a dump of the Micro Focus file). It does not touch UFI067 (another length).
- `docs/evidence/README.md`, "every record gets its delimiter, whatever the phrase" is called settled for all versions from Object COBOL 4.1 on; its only page is of COBOL for UNIX 5.0.

## 4. T1186: the record area after a failed READ (Micro Focus)

**No published result was found.** The page: "Following the unsuccessful execution of any READ statement, the contents of the associated record area are undefined" (HRLHLHPDFB02).
- One known exception: 9/068, where "the operation does update the record area to show the contents of the record" (`fhshaf` of Net Express 3.0, Server Express 2.0).
- comp.lang.cobol, 2004-03-03, "Read, last record appears twice": the old record is still there after AT END, but the compiler is not named: no evidence. The answers there call the area undefined.
- Recommended, as T0048: a point of the class "undefined", `unguaranteed` = the area as it was. The loop of that post (READ, AT END sets a flag, then the record is used once more) is a usual beginner's form, so refusing by default stops programs which run. **The user decides.**

## 5. Still open (83), and how much was searched

- **Usual programs, several queries each** (English; Japanese and Chinese only for failed READ, statuses, locks, ADVANCING and function keys): UFI009, 024, 035, 036, 037, 045, 064, 067; USC019, 020, 049 (9001 is COBOL-IT, 8001 GnuCOBOL, 99 ACUCOBOL-GT: none is Micro Focus).
- **One query, or only the words in the threads on disk:** UFI020, 021, 022, 025, 033, 034, 038, 060; USC003, 005, 040, 041, 042, 051.
- **No query of their own,** less than the brief asks for those met seldom: UFI016 to 019, 023, 026, 028, 029, 032, 039, 040, 041, 043, 044, 046, 050, 051, 053, 054, 056, 061; USC004, 015 to 018, 021, 022, 039, 048, 050, 052.
- **Hardly met, only on the way:** UFI015, 047, 049, 057, 058, 062, 065, 066, 069; USC023, 024, 030 to 038, 043 to 047. UFI030 has its measurement with cobc already.

**The site RC refused (403) from about 13:25 on, right after I had started a download with 4 requests at a time; it got no page.** Another group's crawler ran at the same time, so which one caused it is not known. I stopped mine at 13:27. Until the message of 13:45 I still sent searches with WebSearch limited to that site; nothing was taken from their summaries but the word on RC 10546, marked above.

### Read later (T1222, 2026-12-30): none left

"RC n" is the thread with that number at the end of its address on community.rocketsoftware.com; fetched 2026-12-30, T1222, pages in `~/.cobaltite/scratch-moved/points-web/later/<n>.txt`. "KB" is an old article of the vendor (dates of 2013-02-15 are those of the move to the forum).

| Point | What the thread gives | Result |
| --- | --- | --- |
| **H1**, Visual COBOL on Windows | Run told: RC 10546 (2019-07-13, Visual COBOL Personal Edition 2019, Windows 10, native console; program = the ADIS example of `ciadis` 2.6.5.1, not shown): a function key gives the message "That keystroke has no meaning here". Vendor's employee, 07-15: "Be default all function keys are turned off for use with ADIS" | **Confirmed: off on Windows, in Visual COBOL too.** The text is also in `uiadcf` ("An invalid key has been pressed"). Whether it is always shown or only by the setting of ADISCTRL is not told. RC 1729 has only the vendor's `adsamp.cbl`, no output |
| UFI042, 052 | RC 5601 (2013-08-16, Visual COBOL 2.1, `OSVSBA.CBL`): the employee sees X"0C" "embedded in the print line" and says nothing changed since Net Express 3.1; program and report were attachments, which the page no longer has. RC 22671 (KB 4042): AFTER ADVANCING "results in" x"0D", x"0A" and x"0C" in a sequential file | No result: no bytes, no organization. Open as before |
| UFI024 | RC 14653 (KB 4543), 21346 (KB 7229), 23002 (KB 14631): Object COBOL Developer Suite ignores a record lock of the same process, the second READ gives 00; it "did not handle locks between the two opens" | **Narrowed**: OPEN succeeds and locks do not count between the two, as `opened` has it. What each sees of the other's writes: open |
| **URR048** | The same three: `intra_process_record_locking=FALSE` in Server Express gives that behaviour back: 00 instead of 9/068, and OPEN OUTPUT beside an open INPUT without 9/065 | **Settled for UNIX**, see [settled-later.md](settled-later.md) |
| UFI055 | RC 14948 (2024-08-01, Enterprise Server, version not told by the user): `CASAM2022E Error opening extra partition destination … status=(3,009)`. The file existed, and the cause was not found | No result: not a COBOL program's FILE STATUS. It has 3, not 9, before 009, so look at it again if UFI055 is questioned |
| UFI045 | RC 7419 (KB 36117, 2012-07-18, Visual COBOL): a file which `rebuild /n` calls Variable, opened by a program without RECORDING MODE VARIABLE: 39; with the clause, or `RECMODE"V"`, it opens | Not this point (both variable). Ours gives 39 too |
| UFI025 | RC 18085 (KB 4520), 20456 (KB 4047): EXTEND of a LINE SEQUENTIAL file is exclusive by default, shared with LOCK MODE AUTOMATIC or SHARING WITH ALL OTHER | Not this point (OUTPUT, relative, indexed) |
| UFI035, 036, 037 | RC 11683, 19897, 437: advice only | Open |
| UFI064 | RC 17287 (KB 2314): error 138 also comes when UNIX has no more file descriptors | Open |
| USC019, 020, 021, 049 | RC 16422 (KB 7060): the unit of TIMEOUT is the second unless ADISCF says tenths. RC 13267, 17788, 10499: nothing on the status or on MS | Open |

Beside the points:
- RC 10499 (2019-05-28): `accept taste timeout 10` gives `12-S … Operand TIMEOUT is not declared` in Net Express 3.1.11; the employee has the same in 3.1 and 4.0, not in 5.1. Ours takes `TIMEOUT` at NE-3.1 and NE-4.0. The page (language-reference-83, reserved from level 7 on) says otherwise and wins; a second look at the word without hyphen is worth it.
- RC 19897 (2016-07-07) prints the form of an I/O error: `I/O error : file 'camino/16AGE'` / `error code: 9/068 (ANS74), pc=E68, call=1, seg=0` / `68 Record locked`.
- RC 437 (2015-07-01, Visual COBOL, Red Hat, native, indexed, no LOCK clause, converted from RM/COBOL, RETRYLOCK in `cobol.dir`): READ NEXT of a file open INPUT waits for a record which another run read I-O; `WITH IGNORE LOCK` helped ("This worked").

Not reachable: tek-tips.com and community.hpe.com (403), microfocus.com (444), Stack Overflow (closed to WebSearch, not tried otherwise), computer-programming-forum.com (empty page).

## 6. Tests which should pin it

- `assigned_word_only_is_spaces_hrlhlhpdf209`: `us.cbl` with and without a file SYSUT1 and with `DD_SYSUT1`: 35. The pages of 2.3 U1, U2 and 6.0 apart.
- `open_input_in_a_missing_folder_hrerrhrerr0b_jsg1742952094026`: INPUT, I-O NOT OPTIONAL, EXTEND, SORT USING, MERGE USING: "9" and x"09"; a missing file beside it: 35.
- `user_function_keys_at_first_uiadis`: F1 without `X"AF"`: UNIX ends ACCEPT with "1" and 1, Windows rings, no platform refuses; `X"AF"` switches them off on UNIX.
- `line_sequential_after_advancing_hrlhlhpdfc0e`: the program of SF bugs/604, read back.
- Run, compiled and Java for each.

## 7. Text for `docs/evidence`

> **`UFI027`.** Published results: SourceForge, GnuCOBOL bugs/669 (2020-08-19, Visual COBOL 5.0 on Linux) and discussion/cobol/thread/0f5164db51 (2022-04-06): the item which the compiler makes has spaces, so OPEN INPUT gives 35.
>
> **`UFI055`.** community.rocketsoftware.com 21119 (2019-04-11, Visual COBOL, .NET): `9/009 (ANS74)9 Directory not found`; 2464 (2012-01-05): `3/5 (ANS85)` for a missing file; GUID-F0EE10E3: `4/8 (ANS85)`.
>
> **User function keys.** `uiadis` of Object COBOL 4.1 and system-reference-1-13 of COBOL for UNIX 5.0: off on DOS, Windows and OS/2, on on UNIX. `uiadis` of Server Express 4.0 SP2 has the UNIX half, `uikeyc` the other without its system.
>
> **`UFI042`, `UFI052`.** GnuCOBOL bugs/604 (2021-11-10), patches/52 (2021-10-27) and bugs/725 (2021-06-11, the bytes of a printer file). Micro Focus version not told in any.
>
> **A failed `READ`.** No published result for Micro Focus: Google Groups, narkive, SourceForge (180 threads), 2311 threads of community.rocketsoftware.com, in English, Japanese and Chinese.

Searched with WebSearch and curl, no browser: SourceForge (20 searches of the forum, 180 threads, about 45 tickets), 2311 RC threads on disk by words, comp.lang.cobol, 3kranger.com, GitHub (cobol-demoseq, cobalto issue 7: no results). Some SF tickets quote lines of libcob `fileio.c`; they were passed over and nothing here rests on them.
Saved pages: `~/.cobaltite/scratch-moved/points-web/files-screens/` (`att/` has the programs and the dump).
