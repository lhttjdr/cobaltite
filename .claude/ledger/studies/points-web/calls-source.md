# Points on the web: `calls` and `source` (65 points)

2026-12-30. **1 settled, 7 narrowed, 57 open.** R = community.rocketsoftware.com. KB = a support article of the vendor there, a statement of the vendor and not a printed run unless said. Threads read are on disk: `~/.cobaltite/scratch-moved/points-web/{calls-source/th,arithmetic-data-run/txt,directives/threads,procobol/rk/txt}`.

## 1. Settled and narrowed

| Code | What holds | Evidence | Against it, limits | Value to take | Effect on programs |
| --- | --- | --- | --- | --- | --- |
| UCA052 **settled** | `CBL_READ_FILE` with flags 128 puts nothing into the buffer | R visual-cobol-28/converting-image-file-into-binary-code-in-vc-12161, 2024-08-29, Visual COBOL 9 on Windows 10, program in full (`data-buffer pic x(…) value spaces`): the user ran it, no error, and "the data-buffer is blank when I execute both CBL_READ_FILE commands". KB 7148 (R …-18676, 2013): status 0 from open and read, "no data is received into his input buffer"; the cause was flags 128 | no page says otherwise. In 12161 the second call had flags 0 and a `byte-count` declared wrongly (`x(8)`), so only the first call counts. The status is told, not printed | `as-before`, as now; published result in place of "unguaranteed" | none: the same result, the warning can go |
| UCA082 narrowed | with `CASE` an unquoted `PROGRAM-ID` is external as it is written | KB in R visual-cobol-28/getting-rts-173-error-when-calling-native-dll-from-a-managed-net-application-480, on native programs: "If you do not specify the $SET CASE directive within the native program then the default is to convert the program-id to upper-case. […] If you do specify the CASE directive then it will generate the entry point name exactly as it is specified in the program-id". It names both `CASE` and the program-id, which no page does. For `NOCASE` a run: comp.lang.cobol 2004-12-07, `<1102462937.741425.213010@f14g2000cwb.googlegroups.com>`, Server Express 4.0 SP1, HP-UX 11.11: `function-id. mydouble.` gives `MYDOUBLE.int` | HRLHLHCLANU005 folds the unquoted name, without naming `CASE`; a page would win if it named it. KB, not a run. KB 3811 (R …-15896): on Windows the run-time system searches without regard to case, only on UNIX with it. **Still open:** `SET … TO ENTRY` and `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"` | `as-written` for the first half | programs refused now would run on UNIX defaults from 2.2 Update 2 on |
| UCA021 narrowed | with convention 1024 a CALL of a routine of the run-time system does not work; the way is convention 0 for these calls | KB 35356 (R visual-cobol-28/problem-calling-cbl-routines-when-rm-giving-…-2351, 2012-01-04, Visual COBOL): with `RM"GIVING"` `CBL_GET_PROGRAM_INFO` "doesn't work correctly or it returns a RTS error 114 on the call"; "you need to specify a call-convention of 0" | Net Express 3.0J compiler FixPack V1.0.007 (amc, `cmp07nj3`): `CALL "CBL_ALLOC_MEM"` in a program compiled with `RM` "did not return the right result", corrected there. So single routines may differ. Nothing on `INVOKE`, `X"AF"` and headers | keep refused; the message can name the remedy `call-convention 0` | none; a better message |
| UCA055 narrowed | an access-mode without 1, 2 or 3 fails with 9/181, "Invalid parameter" | KB 14715 (R …-cbl-open-file-documentation-17300): access-mode 64 alone gives "file status 181 […] Invalid Parameter Error"; 65, 66 and 67 are right. 12161 (Visual COBOL 9): `CBL_OPEN_FILE` with the name alone gives a status with the byte `H"B5"`, which is 181 | nothing on deny-mode, device, flags, `file-offset`, `byte-count`; a wrong number of arguments is stack corruption by the vendor's staff (R …-5210) | access-mode without the bits 1 and 2: status 9/181 = 14773. The rest refused | a program with 64 alone gets the status and can test it |
| UCA060 narrowed | on Windows, of a file which this run has open: `CBL_COPY_FILE` works, `CBL_DELETE_FILE` gives 14657 (9/065) | R …-xml-file-and-cbl-delete-file-16758, 2013-09-11, C. Glazier of the vendor, Net Express 5.1, Windows 7: "I just tested this […] If the file is not closed then the copy works but the delete brings back a return-code of 14657" | an XML file; Windows only. R …-4758 (2011) has 9/029 for the delete of a file open elsewhere, cause not found. Nothing on UNIX, folders, a copy onto itself, a target which exists | on Windows: delete 9/065, copy done. UNIX refused | few |
| UCA057 narrowed | `CBL_COPY_FILE` does give 9/009; a network folder without a login gives 9/199, which our list does not have | R …-cbl-copy-file-error-10386, 2015-05-27: 2361 in a little-endian item = 9/009, "Directory not found". R …-cbl-copy-file-16027, 2014-12: 14791 = 9/199, the user found the source "not accessible", a server which wanted user and password | in 10386 the user never confirms the missing folder. Nothing for a missing right on UNIX, a folder as the file, a full disk, no name | `run-time-error` stays; 9/009 has support | none |
| UCA065 narrowed | the group with a last item of one byte is the vendor's own typedef, with a length of 24 in it | KB 5757 (R …-5044, Net Express 4.0, "a compilable version" of SPLTJOIN): `cblt-splitjoin-buf` ends in `cblte-sj-first-component-length cblt-x1-compx`, 23 bytes, and the program moves 24 to the length. The Micro Focus help of 1991 (dos-help.soulsphere.org, cobol1.hlp, `x_at_L80d0`) has `pic xx` and 24 | no output, nothing on the byte behind the group | `one-byte`, as now. Do not refuse 24 with 23 bytes: vendor programs have it | none; the form is more usual than we took it |
| UCA030 narrowed | too few arguments for a prototype is `1061-E`, "Number of parameters is less than in prototype" | R visual-cobol-28/cbl-check-file-exist-5210, 2023-02-17, S. Gennard of the vendor, program and listing of `cob -ia fred.cbl` | the level is as we have it; whether the program then ran is not shown. He says of the same call without a prototype: "stack corruption" | `as-written`, as now | none |

## 2. Still open

Reach: **usual** UCA041, 051, 053, 054, 058, 059, 062, 066, 067, 072, 081, USR001, 002, 013. **Seldom** UCA017 to 020, 022, 031 to 037, 040, 042, 044, 050, 056, 061, 063, 064, 069, 070, 073 to 080, USR003 to 011, 014. **Hardly** UCA071. UCA001 and 002 (GnuCOBOL) are measured with cobc and were not searched. The usual ones were searched deeply, the others once or with a neighbour.

- **Byte streams and files, UCA051, 053, 054, 056, 058, 059, 061 to 064:** no result.
  - UCA051, a hint only: the program of the vendor's staff in 12161 reads the size of the file from offset 1, so one byte over the end, and stops if `return-code not = 0`. With the declaration corrected nobody printed a result; the later version (R …-27522, 2025-11-17) reads from offset 0. 12592 (KB 3956) has no program.
  - UCA058: KB 1289 (R …-14505) says only that a folder has to be empty.
- **Memory, UCA069 to 077:** no result. comp.lang.cobol 2007-08-24 (`<oevuc3p14g4rs76gsdsib68fu3feto1l0m@4ax.com>`) shows memory which stays over the exit of a program that is not `INITIAL`; compiler not named.
- **Prototypes, UCA017 and 031 to 037; conventions, UCA018 to 020 and 022:** no result; the threads on prototypes are under "Read later".
- **Parameters and results, UCA040, 041, 050, 066, 067, 078:** no result. UCA040: comp.lang.cobol 1999-02-18 (Pro*COBOL, MF 4.05, HP-UX) prints `RETURN-CODE` +0000 after `SQLBEX` with Oracle 7.3.2 and +5028 with 7.3.4, which fits "undefined"; it has no `RETURNING`.
- **Functions, UCA079 to 081:** no result. The thread of 2004 above ends with the vendor's advice not to use one item as parameter and as result.
- **Text, UCA042 and 044:** no result.
- **Source, USR001 to 011, 013, 014:** no result. USR013: KB 2037 (R …-3414, Server Express 5, "tested") has `COPY … REPLACING` with `P(CP)` under COBSQL reaching Pro*COBOL; not `REPLACE`, and no text is shown.

**Places.** WebSearch in English (41), Japanese (4), Chinese (1). R: 53 threads read by me, about 25 more from the other groups' folders, and those folders searched by routine and by effect. comp.lang.cobol up to 2013 whole, from the Internet Archive (393 MB, `calls-source/usenet/`, with `um.py`, `us.py`, `msg.py` to search it): about 25 searches. Stack Exchange API, GitHub code search (only GnuCOBOL, gcobol, COBOL-IT and product copies, which were not opened), Veryant's page on moving from Micro Focus, the help of 1991.
**No answer.** R: 403 from about 13:25. Google Groups: captcha (429). tek-tips and microfocus.com: 403. rssing.com: empty page.

## Found beside the points

- R …-cobch1613-syntax-error-returning-not-allowed-12030 (2014-04-23, Enterprise Developer): `RETURNING` in the header of a program with `EXTERNAL` in `PROGRAM-ID` gives COBCH1613; Studio Enterprise Edition 5.1 and 6.0 took it "although it did nothing with it". HRLHLHDPF602 allows it in a call prototype. To compare with what we accept.
- stackoverflow.com/questions/24326192 (2014-06, "micro focus cobol", version not told): `RETURNING PARM_C` in the header, `PARM_C PIC 9(4) VALUE 0` in the LINKAGE SECTION, `CALL … RETURNING VC`: error 114, signal 11.
- A name for the CBL_ file routines has to end in a space, else 9/004 or not found (KB 3898, R …-19623; R …-8474).

## 3. Text for `docs/evidence`

> **`CBL_READ_FILE` with flags 128 leaves the buffer (UCA052).** Published result: community.rocketsoftware.com 12161 (2024-08-29, Visual COBOL 9, Windows 10): a buffer with `VALUE SPACES` is blank after the call. Article 18676 (KB 7148): status 0 and no data. No page speaks of it.
>
> **An unquoted `PROGRAM-ID` with `CASE` (UCA082).** Article 480 of the vendor: with `CASE` the entry point name is "exactly as it is specified in the program-id", without it in capitals. HRCDRHCDIR1R agrees; HRLHLHCLANU005 does not name `CASE`. A run of Server Express 4.0 SP1 (comp.lang.cobol, 2004-12-07) shows the capitals with the default `NOCASE`. Open: `SET … TO ENTRY` with `FOLD-CALL-NAME"LOWER"`.
>
> **Call convention 1024 and the library routines (UCA021).** Article 2351 (KB 35356): with `RM"GIVING"` `CBL_GET_PROGRAM_INFO` fails or ends with error 114; the calls need call convention 0.
>
> **Numbers of the file routines (UCA055, 057, 060).** Access-mode 64 without 1, 2 or 3: 9/181 (article 17300). `CBL_COPY_FILE`: 9/009 (10386) and 9/199 for a server without a login (16027). Net Express 5.1 on Windows 7, file open in the same run: copy works, delete gives 9/065 (16758).
>
> **The group of `CBL_SPLIT_FILENAME` (UCA065).** The vendor's typedef `cblt-splitjoin-buf` ends in one byte while the length is 24 (article 5044); the help of 1991 has two bytes.
>
> **Searched without result:** the other points of calls and source, in comp.lang.cobol to 2013 (Internet Archive), the threads of the Rocket community read, Stack Overflow and GitHub.

## Tests which would pin these

- UCA052: buffer unchanged after flags 128 (article 12161). UCA082: `PROGRAM-ID. s.` with `CASE`, `CALL "s"` found and `CALL "S"` not (article 480, HRCDRHCDIR1R).
- UCA021: the refusal, and the same program running with call convention 0 (article 2351, HHMXCHMIXL19). UCA055: access-mode 64 gives 14773, 65 opens (article 17300, HRCLRHCALL3G).
- UCA060: only on Windows, delete of an open file 14657 (article 16758). UCA065: 23 bytes with length 24 (article 5044, HRCLRHCALL4D).

## Read later (T1222, 2026-12-30): none left

"RC n" is the thread with that number at the end of its address on community.rocketsoftware.com; fetched 2026-12-30, T1222, pages in `~/.cobaltite/scratch-moved/points-web/later/<n>.txt`. "KB" is an old article of the vendor (dates of 2013-02-15 are those of the move to the forum).

| Point | What the thread gives | Result |
| --- | --- | --- |
| **UCA037** | 27962 (2026-03-26, Visual COBOL, version not told, ISO2002, sources shown): beside `PROGRAM-ID. p1 as 'p1' IS PROTOTYPE`, `CALL "p1" USING x10 results RETURNING results` gives "Parameter results is not consistent with that defined in prototype: category/usage mismatch" and "Number of input parameters is greater than in prototype: 2 parameter(s) found but prototype specifies 1"; `CALL "p1" USING x10 RETURNING results` "works fine" | **Settled**: the literal is checked. See [settled-later.md](settled-later.md) |
| UCA030 | Listing, 5120 (KB 2077, Server Express, `cob -xv`): `call "sprog2" using inputa f-key arg-line` gives `1058-E` and `1059-E`, both for one CALL. 14996 (2020-05-25, Visual COBOL before 6.0): an argument of 15 bytes for one of 20 is 1059 (employee); BY CONTENT for BY REFERENCE was 1057, wrongly, corrected in 6.0 | **Narrowed**: numbers and level as we have them, but ours calls the shorter argument COBCH1964. What the code then passes: open |
| UCA031 to 036 | 14996: a prototype alone and a CALL of its name: error 173 at run time. A definition before a program which nests another of that name: no error. 2974, 5239: nothing (5239 has another text than its title) | Open |
| UCA021, 018 | KB 36608, 2171 (2012-11-15, Visual COBOL): with DIALECT(RM) the routines of Visual COBOL need `CALL-CONVENTION 0`; without it those of RM/COBOL need 1024 | UCA021 **confirmed** (as KB 35356); UCA018 open |
| UCA041 | 18670 (KB 5192), 19115 (KB 2336), 6623: literals and RETURN-CODE only; without one of them ERRORLEVEL is undefined. 9583: see arithmetic-data-run.md, exit status 255 | Open |
| UCA077 | 17168 (a DLL and Cache Programs), 9293 (ACUCOBOL-GT) | Open |
| UCA079 to 081 | 19665 (2013-08-28): function and program in one source, by the employee, no output. 12397 (KB 4046): from Net Express 4.0 on. 7378: RDFPATH | Open |
| UCA082 | 10994, 2658: nothing on CASE | As section 1 |
| UCA066 | 3261 (KB 5818, printed): `CALL "subprog" USING OMITTED OMITTED WS-VAR-3`, first parameter used: `error code: 203 … CALL parameter not supplied`. 1918: nothing. 5 (ACUCOBOL-GT): CHECK_USING | Open; ours stops there too, without the number |
| USR003 | 22228 (2013-12-04, Enterprise Developer): "In unix, the subject file must be located in the same directory as the control file. In Eclipse, it can be located with the directories indicated in COBCPY"; the extension on UNIX is `.cbl` in small letters | **Narrowed**, for a name which is a word (`BASIS DBASIS`): the folder of the **source**, which speaks against `working-folder` where the two differ. A literal: not told |
| USR013 | 22519 (2015-10-30, Server Express 5.1.11, Red Hat, COBSQL with CP): COPY within EXEC SQL is not expanded. 134 (RM/COBOL), 747 (ACUCOBOL-GT): no REPLACE in EXEC SQL | Open |

Beside the points: 747 (2011-08, ACUCOBOL-GT 8, listing shown): a COPY with REPLACING LEADING in a copybook keeps the outer REPLACING from the text of the inner one; the vendor says that neither compiler, Acu or Micro Focus, supports REPLACING in a copybook of a copybook.

