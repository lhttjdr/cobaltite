# `arithmetic`, `data`, `national`, `run`: what the web gives (T1208, 2026-12-30)

84 points: 1 was settled earlier today (URR035 on x86). Of the other 83: **2 settled, 9 narrowed, 72 open**. In 3 of the narrowed ones a published run contradicts, or speaks against, today's value of `unguaranteed`.

"CLC n" is a message of comp.lang.cobol, listed with its Message-ID in section 6. "RC n" is a thread of community.rocketsoftware.com. "Run" is a printed result; "KB" or "vendor" is a sentence of the vendor. "Ours" was tried with `target/debug/cobaltite` of 12-30 12:41, `--dialect MF`. No code was changed.

## 0. First: T1205 is about to take the wrong sign for COMP-3

Two printed runs have the sign of COMP-3 **in front**. T1205 has it behind.

| Run | Printed |
| --- | --- |
| CLC 15863, 2008-05-27, Micro Focus Server Express 4.x, Linux, `cob -u`; program in the post | `S9(5)` DISPLAY `[00000+]`; `S9(5) COMP-3` `[+00000]`; `S9(11)V99 COMP-3` `[+0000000000000]`; unsigned COMP-3 `[00000]`. The same `[+20202]` with bytes of spaces |
| CLC 12564, 2008-12-31, Microsoft COBOL 4.5 "COBOL software by Micro Focus" (1991); program in CLC 12811 | `S9(3) PACKED-DECIMAL` `Num2=+246`, `+441`; `S9(5)` `Num2=-23000` |

- What T1205 rests on is no printed COMP-3. In RC 6381 the printed `12345-` is a `S9(3)V9(2)` of USAGE DISPLAY; one reader adds "Defining the variable with comp-3 gives the same result", and he speaks of the missing decimal point.
- COMP has its sign in front as well (CLC 12710, Micro Focus 3.2.20: `S9(9) BINARY` `+564928786`), and COMP-5 too. So: behind for DISPLAY, in front for COMP, COMP-3, COMP-5.
- Left: no run of Visual COBOL with COMP-3. With mainframe directives no sign (KB 2315, RC 17528).

## 1. Settled

| Code | What holds, value to take | Evidence | Against, or left | Effect on programs |
| --- | --- | --- | --- | --- |
| UDT048 `LENGTH OF` a table in a level 78 | **One occurrence** | Run: CLC 21991, 2007-11-15, Micro Focus COBOL 3.2.24: `01 item occurs 4 pic s9(7) comp-3`, `78 length-of-item value length of item`; "The following program displays: 16 / 4 = 4" | None. Only 3.2.24 | Refused today; `78 n VALUE LENGTH OF table / LENGTH OF entry` is a common way to count entries, and with this value it gives their number |
| URR046 `entry_point_mapper=TRUE` | The names come from `mfentmap.dat` in the directories of COBDIR, or from the files and directories in `ENTRYNAMEMAP`; the first definition found wins | Page: ENTRYNAMEMAP in `omy1763463770907` (`visual-cobol-12.0-eclux-en`), here in `reference/`, not named in `searched`. Format, KB in RC 20880 (2017-11-01, Enterprise Developer 3.0): `[ENTRY-POINT]`, `[PROGRAM-NAME]` (`*` = any), `[SUBPROGRAM-NAME]`, `#` comment | An unsolved case in RC 1999 (2023) | Seldom |

## 2. Narrowed

| Code | What is known now | Evidence | Still open |
| --- | --- | --- | --- |
| UAR001 COMP-1, COMP-2 | A fixed item moved to a COMP-2 is **equal** to it afterwards. **Contradicts `40-digits`**: ours prints "unequal" for the same program at `unguaranteed` | CLC 139514, 1998-09-03, "MF Cobol", version not told: `n1 pic S9(8)V9(6)`, `n2 comp-2`, `move -8.36 to n1`, `move n1 to n2`: "n1 = n2 is true" (told by the user, no listing) | Whether the fixed item becomes a double or the double is rounded; arithmetic. Until then a comparison should not run with `40-digits` |
| UAR012 LOG with a COMP-1 | Result in COMP-1: LOG(1000) `.69077554E 01`, LOG(10) `.23025851E 01`, their quotient `.30000000E 01` | Run by the vendor's employee: CLC 75577, 2003-02-13, Mainframe Express 2.5 SP1 | It fits every reading: 8 digits do not tell them apart |
| UAR013 digits beyond the picture | DISPLAY of `9(15) COMP-5` keeps the last 16 digits: 72057592656942123 is shown as `2057592656942123`; ours prints the same. So the first digits are lost, which supports `last-digits` | KB 4049, RC 23715 (Net Express / Server Express); it says `WS-UNSIGNED = …`, not whether DISPLAY or the debugger showed it | MOVE and comparison with a numeric picture: no run |
| UAR020 half byte of `S9(4) COMP-3` | The half byte **counts**. **Contradicts `left-out`** | KB 5753, RC 14082 (Net Express): 5001 + 5001 in `S9(4) COMP-3`, then `IF … IS NUMERIC DISPLAY`: "Before using HOSTARITHMETIC directive the result would be 10002" | NUMERIC is true only by reading the program: the result is displayed in that branch alone. MOVE from it |
| UDT047 `START OF` in WORKING-STORAGE | Two level 01 items in a row: the difference is the size rounded up to `ALIGN` (8): 16 bytes give 16, 20 give 24 | Run: CLC 21991, as above | The first offset, LOCAL-STORAGE, other items between them |
| UDT053 SQLCA with COMP5=YES | `comp-5` **holds**: with comp5=yes the program works with NOMAKESYN, and also without COBSQL, where nothing else could convert the SQLCA | Vendor's employee, CLC 66339, 2003-07-02: "Comp5=yes NOMAKESYN will work", "Comp5=yes Not Used will work", "Comp5=no Not Used will not work". CLC 54539 quotes Oracle's guide for 8.0.3 (A53715-01, ch. 2): "All data items generated by the precompiler will be declared as COMP-5" | A table of what works, no listing of the SQLCA. ORACA, SQLDA by likeness. Also for USQ053: KB 2037 (RC 3414, Linux, Server Express 5): "By default pcbcfg.cfg … defines comp5=yes, define=comp5" |
| URR045 `command_line_linkage` | TRUE on Windows has no effect outside a linked .EXE. TRUE on UNIX: `cobrun prog` gives the main program one parameter, its address not NULL. FALSE: no parameter, address NULL | Vendor: RC 11206 (2014-05-15, Net Express 5.1): "Yes, the linkage section method works only in a linked .EXE program". CLC 115576 and 115690 (1999-11-05), two employees | The page says "only in a linked executable" for UNIX too, and wins where it is the later one. No run |
| URR059 INITIALIZE with ODOSLIDE | **All** occurrences, up to the maximum. Speaks **against `as-receiver`** where the number stands outside the table | CLC 116201 (1999-10-30): MF 3.1, 3.4, Net Express 2.0, 3.0: "initalizes the entire array … Even the odoslide compiler option does not seem to prevent this"; it wrote behind allocated memory. CLC 42980 (2005) says it again | The point begins with Net Express 4.0: no version told for 2005 |
| URR061 overlapping operands | ADD, SUBTRACT, MULTIPLY, DIVIDE: both operands are read first, as `in-order`. For IBM too | Runs of CLC 12635: 12710 (MF 3.2.20, GNT) `+564928786`, `+001245184`, `+000015129`, `+0059026`; 12564 (MS COBOL 4.5) and 12688 (Enterprise COBOL 3.4.1) the same. Ours the same for ADD | **SET of an index is not in order**, see section 3. STRING of IBM: APAR PH53969 calls it undefined and adds a warning |

## 3. New facts beside the points (for the PM)

- **Likely wrong today, MF: a number with P compared with characters.** `I PIC 9P VALUE 10`: Micro Focus 3.1 (UNIX, int and gnt) finds `I = "1 "` (CLC 3254, 2011-10-24; program CLC 3232). Ours finds `I = "10"`.
  Fujitsu, OpenCOBOL and IBM VSE gave the result of Micro Focus, Realia another.
- **Runs without a word, MF: SET of an index to one which overlaps it by a byte** (CLC 16214). Micro Focus 3.2.50, Net Express 3.1.11 and 5.0 WS04 print "Bytes do NOT match", "index values do NOT match" (CLC 16224, 16250, 16246; the last by an employee). Ours prints that both match, at the default too: URR061 is not asked there. IBM 3.4.1: match with OPT, not with NOOPT.
- MOVE of characters to an item which starts within them, without BYTE-MODE-MOVE: refused by us, rightly. RC 11607 (2015, Visual COBOL 2.2.1, Linux): `X1(10:10)` to `X1(11:10)` gives `12345678900000000000`; another version gave another result; "The output will change depending 32 or 64 bit or the underlying CPU used".
- Characters with trailing spaces to `9(9)`: `"83728    "` gives `837280000` in Net Express 3.1 and stays `83728    ` in Visual COBOL 4.0 (RC 13802, 2019). The page calls it undefined.
- `ARITHMETIC"VSC2"`: 986.662720 against 986.666666 without it (CLC 36158, Micro Focus 3.2.24; program CLC 36299). A good test for ours, not tried.
- The run-time configuration file, later products: a value with a leading 0 is octal, 08 and 09 end the run with RTS079 "COBCONFIG syntax error" (RC 21912). A hint for URR043, whose 3.2 pages do not tell it.
- UAR022: KB 5246 (RC 11943) says "Micro Focus COBOL doesn't support a negative zero", of a table of characters; the page (HRLHLHDPF60RS005) says that a zero can have the sign. No run, the point stays.
- URR060: APAR PI63286 shows the count **above** the greatest number: V4.2 goes on with the count as it is. Below the first number: nothing.
- URR041: a user says 16 / 30 * 750 gives 400 in RM/COBOL (CLC 70739); KB 6113 (RC 13648) says 4 ** 0.5 gives "1.99..." without ROUNDED. No number of digits.

## 4. Still open (72), and how much was searched

| Group | Codes | Searched |
| --- | --- | --- |
| arithmetic (18) | UAR002, 003, 004, 006, 007, 014 to 019, 021 to 025, 026 (IBM), 027 (IBM, RM, ISO) | 004, 022 on the web and in the newsgroup; 002, 014, 025, 026, 027 once, in the newsgroup; the rest, **021 too**, not by themselves |
| data (31) | UDT042 to 046, 049 to 052, 054 to 062, 064 to 068, 070 to 077 | 068 on the web and in both archives; 043, 055, 058, 065, 074 once, in the newsgroup; the rest, **042 and 061 too**, not by themselves |
| national (2) | UNC019, UNC020 | UNC020 once, in the newsgroup |
| run (21) | URR020, 040 to 044, 047 to 055, 060, 065 to 069 | 020, 060, 065, 066, 068 on the web and in the newsgroup; 041 to 044, 047 to 055, 069 once, in the archives; 040 and 067 not by themselves |

- UDT044, UDT045 and URR040 are of GnuCOBOL: a measurement settles them, not the web. The first two are measured in the registry; URR040 is not.
- UDT068: two old posts say that a binary item is always NUMERIC, for IBM and from memory (CLC 22516); the standard of 2002 wants the PICTURE (CLC 56973). No Micro Focus result.
- URR065 and URR066: EXHIBIT stands in 25 messages, none with a group, a subscript or its output from Micro Focus.

So of the points which usual programs meet, UAR014, UAR021, UDT042, UDT043 and UDT061 have had less than the brief asks, and need a second round.

Places: 23 searches with WebSearch (English, Japanese, Chinese). The newsgroup comp.lang.cobol whole, 141,485 messages up to 2013, from the Internet Archive (`archive.org/download/usenet-comp`), searched as text. 1,213 threads of RC and those the other groups had. APARs of IBM.
Not searched: Tek-Tips, ibmmainframes.com, Qiita, teratail, OKWAVE and GitHub by their own searches, only what WebSearch gave of them.

The newsgroup is on this machine for the other groups: `~/.cobaltite/scratch-moved/points-web/arithmetic-data-run/clc/` (`c.db`, `q.py`, `rx.py`, `s.py`).

## 5. Read later (T1222, 2026-12-30)

"RC n" is the thread with that number at the end of its address on community.rocketsoftware.com; fetched 2026-12-30, T1222, pages in `~/.cobaltite/scratch-moved/points-web/later/<n>.txt`. "KB" is an old article of the vendor (dates of 2013-02-15 are those of the move to the forum). Of the 603 threads chosen by title the listed ones are read; the rest is in `later/remaining.txt` with those of the other groups.

| Point | What the thread gives | Result |
| --- | --- | --- |
| DISPLAY of signs (T1205) | 5303, 17478, 4357 (KB 4000), 18352, 24724: **none prints a COMP-3** | Nothing new; section 0 stands |
| UAR001, 004, 012, 013 | 4380, 18675: advice on ARITHMETIC. 4472 (KB 6811, "Use comp with no trunc instead of comp-5"), 23848 (whole program with COMP-1 and COMP-2, **no output**), 24343 (SQL*Plus), 18178 (int hides a size error, gnt does not) | Open |
| UAR020, UDT068 | 17348, 17360, 17411, 17993 | Open |
| URR043 to 047, 049 to 053 | 5393 (2014-07, Visual COBOL): the last line needs its line end. 3933, 4446, 24735: advice | Open. URR048 is settled, see [settled-later.md](settled-later.md) |
| URR054, 055 | 7419: record format, not keys | Open |
| URR059 | 6966, 7294: no OCCURS DEPENDING ON | Open |
| PERFORM ranges | **Run**, 4327 (2014-12-16, Visual COBOL, Red Hat, whole program, `cob -vug`): default: `STARTING PROCESS SECTION` / `*** FALL THROUGH CODE ***`; with `PERFORM-TYPE(OSVS)`: `STARTING PROCESS SECTION` / `NORMAL TERMINATION` | Ours prints both the same (tried). A test for PERFORM-TYPE (HRCDRHCDIR53). It is no evidence for URR056, which is of IBM |

New facts beside the points, all Micro Focus:
- **Size error without ON SIZE ERROR** (undefined by yaGIFm~isanvDJYFRzN45g; ours refuses): KB 3692, RC 7591: `COMPUTE EL-NUM(10) = 10 - TOT-2` into PIC 9 with TOT-2 = 0 gives `":"` (x"3A") in Server Express, 0 in Object COBOL Developer Suite and by the KB also with HOSTARITHMETIC. The program is shown.
- **A digit which is none** (ours: error 163): RC 5303 (2016-10-18, Visual COBOL): the bytes `0050{` in S9V9999, moved to 99.9999, give 0.0511, so `{` (x"7B") counts as 11; with SIGN"EBCDIC" 0.0500 ("This works as intended").
- **Spaces in PIC 9 compared with 0** (ours: error 163): KB 33605, RC 17993 (2011-03-04, Server Express, program shown): gnt, default directives: equal; with HOSTNUMCOMPARE: not equal; int with COBSW=-F: not equal, without it 163. The vendor: "undefined in OCDS, … in Server Express, and … in Visual COBOL".
- INITIALIZE … ALL TO VALUE with VALUE HIGH-VALUES on the group only: the items stay spaces; on the items: X"FF" (KB 35345, RC 6966, 2011-12-22). Ours the same.
- RC 7294 (KB 7209): INITIALIZE leaves FILLER. Its text says that `wwxxyy` is shown, which by its own rule would be `ppqqrrss`: a misprint, not usable. Ours shows `ppqqrrss`.
- **Exit status of a run which the run-time system ends:** KB 14751, RC 9583 (Server Express, UNIX): "the return code is always 255". Ours is 3 for errors 163 and 173 (tried).

**A fault of mine:** my program fetched four pages at a time and brought on the 403 (first at 13:25). I believed it stopped at 13:27; the command had not matched it, and it ran on until 13:39: 484 refusals and 908 more pages. RC 11206, 11607, 11943, 13648, 13802, 14082, 20880, 21912 and 23715, which are cited here, are among those pages.

## 6. Text for `docs/evidence` (after the PM's decision)

> **Published runs of Micro Focus in comp.lang.cobol.** Archive: `archive.org/download/usenet-comp/comp.lang.cobol.mbox.zip` (up to 2013).
> - Sign of COMP-3 in front: 15863 `<g1hvnj$jol$00$1@news.t-online.com>`, 12564 `<1230742707@f1.n250.z2.fidonet.ftn>` (program 12811 `<bLY1l.352867$6p1.52192@en-nntp-07.dc1.easynews.com>`).
> - `LENGTH OF` a table in a level 78 is one occurrence (UDT048), and level 01 items follow at multiples of ALIGN (UDT047): 21991 `<13jo2i4qbjsb694@corp.supernews.com>`.
> - A COMP-2 equals the fixed item it was moved from (UAR001): 139514 `<35EEE524.1230A62D@rogerswave.ca>`. LOG with COMP-1: 75577 `<b2g6gg$iv5$1@hyperion.microfocus.com>`.
> - INITIALIZE with ODOSLIDE sets every occurrence (URR059): 116201 `<7vfm3e$bva$1@ssauraab-i-1.production.compuserve.com>`, 42980 `<Xns96607A973F7F3rws0203comcastnet@216.196.97.131>`.
> - Overlapping operands of arithmetic (URR061): 12710 `<6456eafd-d7b3-49f8-bc6f-da2107c1cbef@w24g2000prd.googlegroups.com>`, 12688 `<_D04l.226425$Mh5.225265@bgtnsc04-news.ops.worldnet.att.net>`, program 12635 `<URI2l.457520$5p1.197206@en-nntp-06.dc1.easynews.com>`; SET of an index: 16224 `<yOWdnb6vy7-N97_VnZ2dnUVZ_qGknZ2d@mid-floridainternet>`, 16250 `<895dc45c-f9c4-4759-9f97-6a1895785920@d1g2000hsg.googlegroups.com>`, 16246 `<fvvdkq02is4@news5.newsguy.com>`, program 16214 `<gEpUj.141986$XH2.60405@fe03.news.easynews.com>`.
> - COMP5 and the SQLCA (UDT053): 66339 `<bdt94o$fhb$1@hyperion.microfocus.com>`. `command_line_linkage` (URR045): 115576 `<38231E86.E8A98D96@MERANT.com>`, 115690 `<7vuak3$t1j$1@hyperion.mfltd.co.uk>`. A number with P against characters: 3254 `<65eb01db-f0af-4471-9917-3fee6a3469ff@y35g2000pre.googlegroups.com>`, program 3232 `<Kg5pq.1$Dk.0@en-nntp-02.dc1.easynews.com>`.
>
> **Knowledge base of the vendor** (community.rocketsoftware.com): 14082 (KB 5753, UAR020), 23715 (KB 4049, UAR013), 20880 (URR046), 11206 (URR045), 3414 (KB 2037, COMP5), 11607 (overlapping MOVE).

## 7. Tests which should pin the conclusions

- `length_of_a_table_in_a_level_78_udt048` (names CLC 21991 and HRLHLHPDF40R): prints `16 / 4 = 4`; `ALIGN"8"` with OCCURS 5 gives 24.
- `display_of_signed_comp_3_…` (gwe1742953112886, CLC 15863): the 16 items of that program, sign in front for COMP-3 and behind for DISPLAY.
- `comp_2_equals_the_item_it_came_from_uar001`; `half_byte_of_comp_3_counts_uar020`; `initialize_with_odoslide_sets_all_urr059`: each at the default (refused) and at `unguaranteed`.
- `arithmetic_on_overlapping_items_urr061`: the program of CLC 12635. `set_of_overlapping_indexes_urr061`: refused.
- `number_with_p_against_characters` (HRLHLHPDF60C, CLC 3232). `entry_point_mapper_urr046` (omy1763463770907).
