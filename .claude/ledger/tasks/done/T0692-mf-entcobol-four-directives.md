---
id: T0692
title: Micro Focus - DIALECT"ENTCOBOL", "VSC23", "COBOL370", "OS390": the directives which keep them refused (COBFSTATCONV, HOSTFD, INDD, OUTDD), research
state: merged
priority: high
owner: manual-researcher
size: M
estimate_h: 0.6
actual_min: 36
progress: 100
started: 2026-12-26 17:23
finished: 2026-12-26 17:59
updated: 2026-12-26 17:59
depends: [T0688]
---

## Brief

The user asked for it on 2026-12-26, in this order: first the design of the rules (T0688 and its steps), then this, then DIALECT"RM" (T0598, T0599).

- docs/dialects/compatibility/option-effects.md (check of 2026-12-17) names COBFSTATCONV, HOSTFD, INDD and OUTDD as all that keeps these dialects refused. First check on today's main that this is still so, for each version from 2.3 Update 2 on.
- Then find for each directive what it does, in the manuals of all versions, knowledge bases, readmes and the web, as .claude/rules/evidence.md asks; decide per directive: do it, or accept it where it has no effect here, or a registered point.
- Split the code into tasks which come after the steps of T0688 that move the directives into data.

## Time

- 2026-12-26 17:23 → 2026-12-26 17:59 manual-researcher (36 min)

## Log

- 2026-12-26 17:15 pm: created on the user's request; starts when the design T0688 is done.

- 2026-12-26 17:23 pm: dispatched (the design is done).
- 2026-12-26 17:23 manual-researcher: started. Research only: nothing built, run or committed.
- 2026-12-26 17:53 manual-researcher: options.rs and the lists by version read again: the four are all only at 6.0 and later; more items block up to 5.0 (Result, 1).
- 2026-12-26 17:58 manual-researcher: HOST-NUMMOVE"2" and HOST-NUMCOMPARE"2" settled from cyadir of Object COBOL 4.1 and Server Express 2.2 SP1. Result written.
- 2026-12-26 17:59 manual-researcher: state review.
- 2026-12-26 17:59 pm: split into T0704 to T0710; files copied to pending-reference/T0692; stays here until T0704 brings the evidence text.

## Result

**Conclusion.** None of the four has to refuse a dialect. COBFSTATCONV, HOSTFD and INDD can be accepted, with a refusal only at the run, access or statement which depends on what no page tells. OUTDD is different: it changes every plain DISPLAY, so it has to be done; until then the first DISPLAY it touches is refused, not the dialect. Up to 5.0, 2.3 Update 2 included, more items block than the docs say; they are small. How things stand was read in options.rs; the tests were not run.

### 1. What blocks today, by version (VSC23, VSC24, COBOL370 to COBOL372, ENTCOBOL, OS390)

| Version | Refused besides COBFSTATCONV, INDD and OUTDD |
| --- | --- |
| 2.1 to 2.2 Update 1 | COMS85, HOSTNUMMOVE"2", HOSTNUMCOMPARE"2"; STICKY-LINKAGE without a value (COBOL37x, VSC23, VSC24). INDD and OUTDD have no value. No HOSTFD |
| 2.2 Update 2, 2.3 | COMS85, the two HOSTNUM"2"; NONSYMBOL"NATIONAL" (ENTCOBOL), COPYCOMMENT"7" (VSC23, VSC24). HOSTFD only in OS390 |
| 2.3 Update 1, **2.3 Update 2** | COMS85, the two HOSTNUM"2"; COPYCOMMENT"7" (VSC23, VSC24). HOSTFD in ENTCOBOL and OS390 |
| 3.0, 4.0 | COMS85, the two HOSTNUM"2", HOSTFD |
| 5.0 | the two HOSTNUM"2", HOSTFD |
| 6.0 to 11.0, latest | HOSTFD: exactly the four, as `micro_focus_dialects_and_what_keeps_them_refused` pins |

- The message names only the first refused item (COBFSTATCONV), so the others were not seen; docs/dialects/compatibility/option-effects.md line 133 is wrong up to 5.0.
- HOST-NUMMOVE"2" and HOST-NUMCOMPARE"2": the match arms take only the form without a value, so "2" falls to the last arm, `Refused("")`, without a reason. **Settled**: cyadir of Object COBOL 4.1 and Server Express 2.2 SP1 has "integer: Must be 1 or 2", where 2 "Improves compatibility with IBM mainframe compilers for a subset of MOVE statements involving numeric/alphanumeric data types and numeric/numeric data types". The page from Server Express 4.0 SP2 on (HRCDRHCDIR8T, 8U) has no value and describes just this, and COBCH1320 (mf-toc of 5.0 to 11.0) says that (1) may be removed. So "2" is today's form without a value. "1" is another rule, not in question here.
- COMS85: HRCDRHCDIR22 only "allows" the syntax of the communication module. A program without it is unaffected.
- NONSYMBOL and COPYCOMMENT have no page: read as slips for NSYMBOL and COPYLISTCOMMENT, which the neighbouring versions have in the same place (inferred). NSYMBOL"NATIONAL" is not the default, so it has to be done, not skipped; COPYLISTCOMMENT only changes the listing.
- STICKY-LINKAGE without a value: the page of 2.1 (HRCDRHCDIR6S) asks for 1 or 2; which one is meant is not told. Accept, and refuse only a program called again which uses a linkage item that the two values treat differently; or keep refused at 2.1 to 2.2 Update 1 (low).
- FCDCAT is on the mainframe pages (ENTCOBOL from 2.3 Update 1, the others from 3.0) and is left out of our lists without being named to the user. Given alone it is refused. It acts only through the catalog of Enterprise Server (GUID-9803B53C), so leaving it out is right here, but the docs should say so.

### 2. The four

| Directive | What it does | A program that uses nothing of it | Not told | Decision |
| --- | --- | --- | --- | --- |
| COBFSTATCONV (HRCDRHCDIR1W; all versions; default NO) | On an I/O error the file handler lets a user's module convert the status; the module is named by the variable COBFSTATCONV or CONVERTSTATUS in extfh.cfg (fhmisc 11.1.4 of Server Express 1.0/2.0; fhstat 4.6.1 of Object COBOL 4.1; BKFHFHFSTAS007; HRENRHENVV01) | Unchanged while neither is set | The table of `hoststat`. `rmstat` has one (BKCGCGRMSCS003) | **Accept.** Refuse before the run starts when the variable or CONVERTSTATUS is set for such a program |
| HOSTFD (HRCDRHCDIR8S; default NO) | The record area exists only from OPEN to CLOSE; not for EXTERNAL and SORT files and SAME RECORD AREA. Access outside "may" give COBRT203 or COBRT114 (HRERRHRERR4D, 2B) | Unchanged if it touches the area only while the file is open | Whether the error comes at all; what is in the area after OPEN and after opening again | **Accept.** New point (refuse by default): access while the file is not open, and reading the area after OPEN before anything filled it |
| INDD (HRCDRHCDIR3O; default NO; SYSIN, 80, L; only a file name up to 2.3, `"file size type"` from 2.3 Update 2) | ACCEPT without FROM, or FROM SYSIN, reads the external file. Longer items take the next record too, the rest of a longer record is dropped (HRLHLHPDF801) | Unchanged | ACCEPT at end of file; a missing file; the time of the OPEN | **Do it.** Point at end of file and at a missing file. 4.0 fix 1111421: a partial record is returned |
| OUTDD (HRCDRHCDIR4Z; default NO; SYSOUT, 132 with L, 121 with R, L) | DISPLAY without UPON or UPON SYSOUT, EXHIBIT and TRACE write to the external file. UPON CONSOLE unchanged | **Changed**: every plain DISPLAY goes to the file | With R 121: 120 or 121 characters a line, and whether and where a control byte is; a pending NO ADVANCING at the end; when it is closed | **Do it**; see below |

OUTDD, what the vendor's knowledge base adds (Rocket community, old Micro Focus articles; the number is the end of the URL):
- The name is taken at the first DISPLAY (4989). Output is appended (10431; 20953: the file grows for weeks); in JCL DISP decides since 4.0 (fix 1109745).
- One shared external file per run unit; other attributes give COBRT226 (3605) or 227 (35737).
- R is EBCDIC under CHARSET"EBCDIC" (4415). L is converted as line sequential.
- Long lines are wrapped, not cut (11694: PIC X(132) with 121 R wraps "to 120 characters"; 20479; HRLHLHPDF80D). Object COBOL 4.1 cut long records only for SYSIN.
- So with R up to 120 characters the text is told, but the 121st byte and its place are not. DIALECT"ENTCOBOL" uses exactly R 121. Point: the layout of the R record (refuse by default; `unguaranteed`: text in 1 to 120, the rest spaces). `OUTDD"SYSOUT 132 L"` and `NOOUTDD` need no point: the way out for users.
- **For the PM**: with the default policy, DIALECT"ENTCOBOL" with a plain DISPLAY and no NOOUTDD therefore still stops, but at that DISPLAY and with these two ways out. Terminal output instead of the file, with a warning, would not be what the manual says.

### 3. The next blockers

| Directive | Dialects | Recorded | More search? |
| --- | --- | --- | --- |
| NOANS85 | OSVS, DOSVS, VSC21, VSC22 | HRCDRHCDIR18: statuses, PERFORM VARYING ... AFTER, ALPHABETIC, moves of variable groups. The ANSI'74 status table HRLHLHASTA02 is held and used only for MF-run.toml: it has 00, 02, 10, 21, 22, 23, 24, 30, 34, 9x, so more than option-effects.md 489-504 uses; it does not say what 04, 05, 07, 14 and 35 to 49 become | No web search. Read HRLHLHASTA02 against the note; accept, and refuse at the status or statement not told |
| ODOOSVS | OSVS, DOSVS | UDI014, HRCDRHCDIR8Z: which change of the count is meant is not told; searched again today, nothing | No. Accept; refuse only programs with OCCURS DEPENDING ON |
| PERFORM-TYPE"MVS" | MVS | UDI061: only HRCDRHCDIRB8 names it | No. Refuse only where the known values differ (overlapping PERFORM ranges) |
| FLAG"MVS" with FLAGAS"S" | MVS | UDI003: the value is on the page (HRCDRHCDIR39), but no page marks what MVS lacks | No. It only flags: accept in a dialect with a warning that nothing is flagged |

### 4. Proposed code tasks (after T0689 and T0690)

| # | Work | Size | Tests (page IDs in the test) |
| --- | --- | --- | --- |
| a | HOSTNUMMOVE"2", HOSTNUMCOMPARE"2" as the form without a value; the reason for "1" | XS, 0.3 h | each value at 2.3U2 and 5.0 (HRCDRHCDIR8T, 8U, HRCDRHCDIRB5; cyadir) |
| b | COMS85 of a dialect accepted, refused at the communication syntax; the two slips of the pages; FCDCAT in the docs | S, 0.7 h | ENTCOBOL and ANS85 at 2.3U2 with and without a CD (HRCDRHCDIR22, B0, B5; COBCH1895) |
| c | COBFSTATCONV accepted; refused at run start if the variable or CONVERTSTATUS is set | S, 0.7 h | run with and without the variable, and with extfh.cfg (HRCDRHCDIR1W, BKFHFHFSTAS007) |
| d | HOSTFD: record areas of files not open; interpreter, Java, native | M, 2 h | before OPEN, after CLOSE, after a second OPEN, EXTERNAL, SAME RECORD AREA (HRCDRHCDIR8S) |
| e | INDD: ACCEPT from the external file, L and R, both charsets; point at end of file; interpreter, Java, native | M, 1.5 h | defaults, long and short items, end of file at both policies (HRCDRHCDIR3O, HRLHLHPDF801) |
| f | OUTDD: DISPLAY, EXHIBIT, TRACE to the shared file, append, wrap, L and R; points; interpreter, Java, native | L, 3 h | L exact; R at both policies; UPON CONSOLE; COBRT226 (HRCDRHCDIR4Z, HRLHLHPDF80D) |
| g | Take the dialects: a refusal by the value which holds in the end, so `DIALECT"ENTCOBOL" NOOUTDD` works; test per version; option-effects.md, dialect-versions.md and the version tables in three languages | S to M, 1.2 h | every dialect at every version of table 1 (HRCDRHCDIRB3, B5, B9, BC) |

Order a, b, c, d, then g with INDD and OUTDD refused at the statement: about 4.9 h, and programs without a plain DISPLAY or ACCEPT run. Then e and f, 4.5 h. The hours are estimates without a measured basis.

### 5. Text for docs/evidence (micro-focus.md, linked from README.md; zh and ja too)

> ## Micro Focus: what keeps DIALECT"ENTCOBOL", "VSC23", "COBOL370" and "OS390" refused (T0692, 2026-12-26)
>
> COBFSTATCONV, HOSTFD and INDD leave a program unchanged which does not use them; OUTDD changes every plain DISPLAY. No page tells what ACCEPT does at the end of the INDD file, what the record area has after OPEN with HOSTFD, nor how a record of OUTDD"SYSOUT 121 R" is laid out beyond column 120.
>
> - Read in `reference/micro-focus`: all pages naming the four, Object COBOL 4.1 to Enterprise Developer 12.0.
> - Found in Object COBOL 4.1 and Server Express 2.2 SP1 (cyadir): the values 1 and 2 of HOST-NUMMOVE and HOST-NUMCOMPARE.
> - community.rocketsoftware.com, its own search, about 186 threads fetched and searched for the names: 4989, 10431, 20953, 20479, 11694, 3605, 35737, 4415, 11855, 15820, 5566 and 2958 tell something. None on end of file, HOSTFD or the time of closing.
> - Release notes: COBOL Server 4.0 (readkong.com copy; fixes 1109745, 1111421); cumulative changes to Enterprise Developer 7.0 and Enterprise Server 3.0 (Wayback Machine). Seen only as search results, not opened: NO ADVANCING with OUTDD (Net Express 5.1 WrapPack 7), SYSOUT "without truncation" (Enterprise Developer 4.0, fix 1109429), HOSTFD not with JVMGEN (Enterprise Developer 3.0).
> - WebSearch in English and Japanese: OUTDD with SYSOUT, truncated, wrapped, 121 R, 132 L, NO ADVANCING, EXTEND, COBRT226; INDD with ACCEPT and end of file; HOSTFD with 114; COBFSTATCONV with hoststat; ODOOSVS; NOANS85; HOST-NUMMOVE"2".
> - Bing (headless browser), English, Japanese and Chinese: nothing on the subject. Google answered with a CAPTCHA and DuckDuckGo with a challenge; neither was gone round.
> - No answer: supportline (timeout), microfocus.com PDFs (404), community.microfocus.com (sign-in), portal.microfocus.com (closed). Wayback Machine: 404 for the notes of Enterprise Developer 3.0 and 4.0 and COBOL Server 2.3 Update 2, then offline.
> - Not walked again: amc.rocketsoftware.co.jp (earlier searches cover it).

### 6. Files which belong in reference/ (not copied)

In `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0692/`:
- `readkong.html` (Release Notes COBOL Server 4.0), `mxed.pdf`, `ed70.pdf` and `es30.pdf` (cumulative changes), to reference/micro-focus.
- `com/*.html` whose names end in 4989, 10431, 20953, 20479, 11694, 3605, 35737, 4415, 11855, 15820, 5566, 2958, to reference/micro-focus/community.

## Notes for others

- 2026-12-26 manual-researcher: T0639 (resets by DIALECT): the lists by version also need HOSTNUM"2" and FCDCAT.
- 2026-12-26 manual-researcher: UDI030 covers INDD and OUTDD together; split it into the end of INDD and the R record of OUTDD.
- 2026-12-26 manual-researcher: scratchpad is not durable: copy the files of section 6 before it is cleared.
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
