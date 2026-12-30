# Directives of Micro Focus: what the web gives (T1208, 2026-12-30)

62 points: **2 settled, 5 narrowed, 55 open**; the question on COMP-3 (T1205) narrowed. No value was tried or built.
"RC" is community.rocketsoftware.com with the number of the thread, "RN" a release note, "KB" a statement of the vendor, "Usenet" comp.lang.cobol.

## 1. The added question: when is the sign of a signed COMP-3 item no longer displayed?

**Only with directives of the mainframe; from which version is not told. With DIALECT"MF" and none of them nothing changes.**

| When | What is told | Source |
| --- | --- | --- |
| at the latest 2013-02-15 | "Recently ... When emulating mainframe dialects, the sign is no longer displayed when specifying a signed COMP-3 field." The question names `PIC S9V99` and "mainframe dialect directives (VSC2)" | RC 17528, KB 2315. No version, no output |
| 3.0 | "Sign-included numeric usage DISPLAY items now display as expected under a mainframe dialect; that is, they display with the included sign shown exactly as stored, without conversion for readability." | RN Visual COBOL 3.0 and Enterprise Developer 3.0 for Eclipse, 2879364 (1107340). USAGE DISPLAY only |
| 4.0 | DISPSIGN "emulates the IBM mainframe option of the same name ... only affects output when an IBM mainframe dialect has been specified" | RN Enterprise Developer 4.0 for Eclipse, 3127646 (1111445) |

- **What is shown instead is not told for the versions before 4.0.** IBM's option of that name shows packed +222 as `222` and -222 as `22K` (Programming Guide 6.4, table 48, p. 363). That fits "no longer displayed" for a positive number. It is a join of two vendors, not a statement of Micro Focus.
- **The number of the KB dates nothing.** KB 2161 and 2295 name Net Express 5.0 and Server Express 5.0, but 4257 names Net Express 4.0: the numbers are not in the order of time.
- **Not told: whether `VSC2` or `OSVS` alone, without DIALECT, counts.** The KB says "directives (VSC2)", the RN say "dialect". Programs built with `VSC2` in COBFLAGS are the ones it matters for.
- **For T1205:** run COMP-3 with a trailing sign only where no directive of the mainframe is given. With one, before 4.0: refuse; `unguaranteed` = as DISPSIGN"COMPAT".
- **Against the trailing sign, to be weighed there:** Usenet, R. Plinston, 2003-04-23: `01 F9 PIC S9(8)V99`, `DISPLAY F9 -> +0000000120`, the sign in FRONT of a USAGE DISPLAY item without SIGN. No version; typed in the post, perhaps not copied from a screen.

## 2. Settled

| Code | What holds, value to take | Evidence | Left | Effect on programs |
| --- | --- | --- | --- | --- |
| UDI035 INITCALL | **At each entry at the beginning of the program**: it is a CALL statement there | KB, RC 19080 (2014-04-26, Visual COBOL): "This will cause a CALL "ORASQL11" statement to be inserted into the beginning of the program". The page (HRCDRHCDIR3Q; system-reference-2-37 of HP MPE/iX 5.0): "causes the Compiler to insert a call". "Each entry" is our conclusion from "CALL statement"; no run counts the calls | an entry by ENTRY | Pro*COBOL programs with `INITCALL"ORASQL.."`: they could run where the module is known |
| UDI027 EARLY-RELEASE | "Enables use of the following Micro Focus Early User Syntax support: CALL prototypes, OMITTED parameter and TYPEDEF phrase" | **In `reference/` already**: `cobol-3.2.20-dgux/man2-changes.html` (29 Mar 94), the change lists of 4.0.5 and Object COBOL 4.1.10. Other pages add BWZSTAR, CALLADIS, HOST-NUMCOMPARE (system-reference-2-33; `dun.html`) and MF"11" (cyadir) | whether Server Express 1.0 to 2.2 has more | hardly any; option-effects.md:755 says "does not tell which syntax it adds", which is wrong |

## 3. Narrowed

| Code | What is known now | Evidence | Still open | Value to take |
| --- | --- | --- | --- | --- |
| UDI076 DISPSIGN"COMPAT" with SIGN"ASCII" | USAGE DISPLAY with an included sign: **the byte as stored**, so the ASCII byte, not the letter of the mainframe | RN 3.0 (section 1) | COMP, COMP-3, COMP-5: which letter the conversion makes | USAGE DISPLAY: run. Others: refuse; `unguaranteed` = the byte of SIGN"ASCII" |
| UDI077 DISPSIGN"SEP" with SIGN TRAILING SEPARATE | The directive is for **included** signs, so a separate sign stays where it is | RN 4.0: "controls the display output of included signs"; `gwe1742953112886`: "numeric fields with included signs"; IBM table 48 lists binary, packed and overpunched items only | the same page has "always formatted with a leading separate sign", which docs/evidence takes as the answer | `unguaranteed`: behind, as stored. The two readings want a decision |
| UDI033 DE-EDIT"1" | Spaces before and after are ignored; a decimal point in the data places the number: `1.2` in `------9.99` gives 1.20, `[2.1      ]` in `-(8).99` gives 0000000210, `15` in `ZZZZ9` gives 15 | Usenet, R. Plinston, 2003-04-23, 2004-01-14, 1999-11-04, each with its pictures. He replaced it by `FUNCTION NUMVAL` for Fujitsu (2003-10-15) | **no version is told**; a minus, CR, DB, comma, currency. Against: 2004-11-11 `99.1` "gives result of 00000991" in S9(7)V99, 8 digits for 9, so perhaps a misprint | `unguaranteed`: digits with at most one point and spaces; the rest refused |
| UDI068 SIGN-FIXUP | (a) From 5.0: an unsigned COMP-3 with a wrong sign nibble moved to COMP-3 gets C (signed) or F (unsigned). (b) S9(8) with `F0F0F0F0F0F0F0F0` equals ZERO. (c) With NOCHECKNUM, `202020` + `00123C` = `20325C` | (a) RN Enterprise Developer 5.0, 3173432 (1115972). (b) KB 2515, RC 2437, Mainframe Express, ENTCOBOL: not true "until SIGNFIXUP is passed". (c) printed by simotime.com/numbug01.htm, v12.01.17 | wrong digits; moves of USAGE DISPLAY; RC 15480 (KB 5227) is a "should" | (a) and (b) could run |
| UDI071 INITIALIZE of pointers, levels 13 and 14 | INITPTR came with **WrapPack 5 of Net and Server Express 5.1**, "makes it possible" to set them, default on, for MF15 and ISO2002. Net Express 5.1 has `MF"15"` and `INITPTR` in its settings | Readme `nx51jwp10.htm`, amc.rocketsoftware.co.jp, 1079926; listings of RC 2398 (2011-10-10) and RC 2387 (2015-12-11) | no listing with 13 or 14. "Makes possible" speaks against our `set-to-null` | keep refusing; look at `set-to-null` again |

USQ098 (scope of SET OPTION) is of the group `sql`: see [openesql-markup.md](openesql-markup.md).

## 4. New facts beside the points (for the PM)

- **Wrong in the docs, perhaps in the program:** option-effects.md, DISPSIGN: "Before 4.0 and without such a dialect the sign is separate". With a mainframe dialect it is as stored from **3.0** on (section 1). To check: what we show at the level of 3.0.
- **HOST-NUMMOVE and HOST-NUMCOMPARE of the mainframe dialects:** RN Enterprise Developer 7.0 (9297) corrects its lists to the forms without a value, while a listing of 5.0 with ENTCOBOL shows `"2"` for both (simotime.com/cpyrep01.htm).
- **That listing has every setting of DIALECT"ENTCOBOL" at 5.0**, a check for our table: `DISPSIGN"COMPAT"`, `STICKY-LINKAGE"1"`, `DBCS"3"`, `INDD"SYSIN 80 R"`, `OUTDD"SYSOUT 121 L"`, `NOINITPTR`. The listings of RC 2398 and 2387 do the same for Net Express 5.1 with DIALECT"MF".
- **OUTDD:** by a search summary the readme of Net Express 5.1 WrapPack 7 says that DISPLAY no longer ignores NO ADVANCING. The page did not open: no evidence yet.
- **Release notes with "Resolved Issues" are worth a search for every group:** text of 2.2, 2.2 U1, 2.3, 2.3 U1, 2.3 U2, 3.0, 4.0, 5.0, 6.0 and 8.0 in `~/.cobaltite/scratch-moved/points-web/directives/pdf/*.txt`; Japanese readmes in `../amc/t/`.

## 5. Open (55)

Searched for by name, with the release notes, the threads and Usenet as well:
- UDI007, 075 (settings in listings: none of 2.1 to 4.0 is whole; RC 11607, 2.2.1, stops before DBCS), UDI014, 029, 034, 038, 059, 078, 079, UDI010.

Only looked for in the texts on disk (release notes, readmes, about 200 threads, Usenet to 2013), with no search of their own:
- usual: UDI040, 063, 070, 073, 084. Seldom: UDI003, 004, 008, 011, 013, 015, 016, 017, 018, 019, 020, 021, 025, 026, 028, 030, 031, 032, 036, 037, 039, 061, 062, 065, 066, 067, 069, 072, 074, 080, 081, 082, 083.
- hardly: UDI001, 006, 009 (IBM), 022, 023, 024, 064.

Not done: searches in Chinese (none), in Japanese only for COMP-3 and INDD/OUTDD; Google Groups after 2013, GitHub, Qiita, teratail.

## 6. To read later (the forum answers 403)

My crawl caused at least my own block: 3 requests at once, about 3 pages a second, over a list of 1024 threads; 197 came, 827 were refused with 403 while the script ran on, and one later try got 403 too. One request went to its search page before I had read robots.txt, which forbids it. archive.org answers 429 since 13:48, after about 20 requests. Whole list: `~/.cobaltite/scratch-moved/points-web/directives/unread.txt` (597).

| Point | Threads |
| --- | --- |
| UDI068, 067 | 17716, 10956, 24724, 17993, 5303 |
| UDI078, 079, 030 | 11855, 35737, 4415, 20479, 24178, 16067 (read before by others: 4989, 20953) |
| UDI040 | 16731 |
| UDI007, 070, 075 | 4845, 4880, 23251, 22562, 23360 |
| UDI084 | 18060, 13470, 14322 |
| UDI029; UDI019; UDI071, 072; UDI073 | 17194; 20134; 7294; 21240 |
| COMP-3 | 4357 |

## 7. Text for `docs/evidence` (English)

> **Sign in DISPLAY with a mainframe dialect.** Release notes of Visual COBOL 3.0 and Enterprise Developer 3.0 for Eclipse, 2879364 (1107340): included signs of USAGE DISPLAY "shown exactly as stored, without conversion for readability". Enterprise Developer 4.0, 3127646 (1111445): DISPSIGN "controls the display output of included signs". KB 2315 (community.rocketsoftware.com, 17528, 2013-02-15): the sign of COMP-3 "is no longer displayed" with mainframe directives (VSC2); neither version nor output is told. The fix lists of Net Express 3.0 to 5.1 and Server Express 2.0 to 5.1 on amc.rocketsoftware.co.jp do not name it.
>
> **INITCALL.** community.rocketsoftware.com, 19080 (2014-04-26): "a CALL "ORASQL11" statement to be inserted into the beginning of the program".
>
> **EARLY-RELEASE.** Change lists of COBOL 3.2.20, 4.0.5 and Object COBOL 4.1.10: CALL prototypes, OMITTED parameter, TYPEDEF phrase.
>
> **SIGN-FIXUP.** Release notes of Enterprise Developer 5.0, 3173432 (1115972): sign nibble C or F in a MOVE from an unsigned COMP-3. KB 2515 (2437): sign F of S9(8) compares equal to ZERO.
>
> **DE-EDIT"1".** comp.lang.cobol, 1999-11-04, 2003-04-23, 2004-01-14: the decimal point in the data places the number, spaces are ignored; no product version. No result with a minus.
>
> **INITPTR.** Readme of Net Express 5.1 WrapPack 10, 1079926: from WrapPack 5 on; default on.
>
> **Without a result:** ODOOSVS, SORTTYPE, FASTCALL, LITVAL-SIZE with P64, CBL and PROCESS, the ends of INDD and OUTDD, complete settings of 2.1 to 4.0. supportline.microfocus.com does not connect; sourceforge.net 403.
