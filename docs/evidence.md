# Search records

English · [简体中文](zh/evidence.md) · [日本語](ja/evidence.md)

Where manuals and pages were searched for, and what each place answered.

Related: [compatibility](compatibility.md) · [compatibility-notes](compatibility-notes.md) · [todo](todo.md) · [all docs](README.md)

Where the docs say that a page or a manual is not to be had, this file keeps the record of where it was looked for: the folders, mirrors and URLs tried, what they answered, and when. The conclusions are in [compatibility.md](compatibility.md) and [compatibility-notes.md](compatibility-notes.md); each section here is linked from the paragraph it belongs to.

<a id="mf-pointer-dereferencing"></a>

## Micro Focus: Pointer Dereferencing (10.0)

**Found on 2026-12-20.** The English Language Reference of Visual COBOL 10.0 on docs.rocketsoftware.com (map zDdr5T1zcWtSWe2Dz9ygsA) has the pages under new IDs. They are saved in `reference/micro-focus/visual-cobol-10.0-en/`:

- Pointer Dereferencing, la9sNSuv1cVrJ577_SFSKA;
- Pointer Examples, SxqxYvQ3NfNo9YB4zwNvCw;
- USAGE, orn0QZ4XgkL2ETAB_kfGIw, with `POINTER [TO] typedef-name-1`.

The search below, of the GUID IDs, is kept as it was.

The page Pointer Dereferencing (GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57 of Visual COBOL 10.0) and its examples (GUID-306D5973-D080-423C-BF41-DB8904EA732E) were not found (2026-12-17). The English pages of 11.0 and 12.0, which docs.rocketsoftware.com added later, have the same pages: Pointer Dereferencing (WoWFAJ7zUmUivFsBpzWUHQ, 6fVuN8Enwj7ZJXsKAYELdw) and Pointer Examples (TXACSCyXTfcHj4Y~n1B~~A, qqNOPpe~Z704NBM_GMmKGw), read on 2026-12-18; those of 10.0 are still not to be had. Conclusion: [compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams).

- Not in any of the 55 folders of `reference/micro-focus/`, nor in the tables of contents of the whole Japanese help of Visual COBOL and Enterprise Developer 10.0 and 11.0 (`toc.tsv`).
- amc under VC100, VC110, ED100 and ED110 answers 404.
- microfocus.com (www, without www and origin-www, the paths vc100, vc110 and ed100) answers 404 or 444, and 403 for automated fetches.
- 10252761.microfocus.com no longer resolves.
- The Wayback Machine has no capture of 39 URLs.
- docs.rocketsoftware.com had no such page on 2026-12-17.
- archive.today asks for a captcha and was not tried.

<a id="mf-reserved-words-13-15"></a>

## Micro Focus: tables of reserved words of levels 13 to 15

No table of Net Express 6.0 SP1, 5.1 WrapPack 5, Studio Enterprise Edition 6.0 or Visual COBOL R1 was found. Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

Looked for on 2026-12-17:

- microfocus.com: `documentation/` with `net-express/nx60`, `nx60sp1`, `nx60sp2`, `nx51ws02` to `nx51ws06`, `server-express/sx51`, `sx51ws05`, `sx60`, `sx60sp1`, `studio-enterprise-edition/see60`, `visual-cobol/vcr1`, `vcr2`, `reuze/51`, `60`, `60sv` and `lhares01.htm` answer 404.
- Wayback Machine: nothing under `supportline.microfocus.com/documentation/books/` `nx51ws02` to `nx51ws06`, `nx60`, `nx60sp1`, `nx60sp2`, `sx51ws02`, `sx51ws05`, `sx60`, `sx60sp1`, `se60`, `see60`, `studio60`, `vcr1` to `vcr3`, `vc20` to `vc22`, `ed20`, `ed21`, `mx31` to `mx40`, `lhares01.htm` and `HRLHLHARES01.html`, nor in the infocenter `com.microfocus.eclipse.infocenter.studee60ux`, whose other pages are there.
- amc: `ED21`, `ED22`, `ED22U1`, `ED22U2` and `ED23` only.

Checked again on 2026-12-18, with nothing found:

- The topics "Resolving conflicts between reserved keywords and data item names" of the 44 books of 7.0 to 12.0 on docs.rocketsoftware.com give the list of the guides (the books of Visual COBOL) or none (those of Enterprise Developer).
- docs.rocketsoftware.com has no book before 7.0 (its list of maps), and none in Japanese after 9.0.
- amc answers 404 for `VC20` to `VC23`, `VC22U1`, `VC22U2`, `VCR3`, `VCR4`, `VC2010`, `VC2010R4`, `VC110U1`, `NX60SP1`, `NE60SP1`, `SX60SP1`, `SEE60SP1`, and for `VC120`, `VC12`, `ED120` and `ED12`.
- In the Wayback Machine the pages of reserved words under microfocus.com/documentation are only those of Net Express 3.0 and 3.1 and Server Express 1.0 and 2.0. `supportline.microfocus.com/documentation/books/nx60/` has no `lhares01` (of its `lha` pages only `lhacha01`); `nx60sp1`, `sx60`, `sx60sp1`, `nx51ws05` and `sx51ws05` have no `lh` page at all.
- The help files of Studio Enterprise Edition 6.0 SP1 and SP2 (`SEWin60SP1.chm` and the others) are cut at 5 MiB, before the Language Reference.
- The `MF` directive of 6.0 SP1 (HRCDRHCDIR4E in it) has levels only up to 12.
- microfocus.com sends its pages of documentation to opentext.com.

<a id="mf-reserved-words-server-express"></a>

## Micro Focus: tables of reserved words of Server Express 4.0 and 5.1

Server Express 4.0 without a service pack and 5.1 have no table here (2026-12-17). Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

- The Wayback Machine has no `lrares.htm` or `lhares01.htm` of `sx40`, `sx40sp1`, `sx51` or `sx51ws02`, on supportline or on microfocus.com.
- On amc, `lhares01.htm` answers 404 under `SE40SP0`, `SE40GA`, `SE51WS2`, `SE60`, `SE60SP1`, `NE50`, `NE51`, `NE60`, `NX60`, `SEE60`, `VCR1` to `VCR4` and `ED20`, and under `books/` of `SE40`, `SE51` and `SE60`; and `HRLHLHARES01.html` under `html/` of `SE60`, `VCR1` and `ED20`.
- Only `SE40` (4.0 SP1), `SE50` and `SE51` answer, with the tables named in note 5.

<a id="mf-reserved-words-10-11"></a>

## Micro Focus: English tables of reserved words of 10.0 and 11.0 from their own year

No English table of 10.0 or 11.0 from their own year was found (2026-12-18). Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

- In the Wayback Machine `vc100` of microfocus.com has no page of the reserved words tables, and `vc110` and `ed110` nothing.
- The help files of 10.0 are cut at 5 MiB, before the Language Reference.
- docs.rocketsoftware.com has only empty pages; its API shows no earlier edition.

<a id="mf-functions-level-9"></a>

## Micro Focus: intrinsic functions of level 9

Searched before the Language Reference which HP reprinted for MPE/iX 5.0 was found (2026-12-17). Conclusion: [compatibility.md](compatibility.md#executing-programs).

- The books here (Server Express 4.0
  SP2, Object COBOL 4.1, the change notes of COBOL 4.0.5 for DG/UX, whose sections of V3.1 and V3.2 name no function and
  send to the Getting Started books of those versions).
- The manuals on amc.rocketsoftware.co.jp and all of that site in
  the Wayback Machine (nothing older than Net Express 4.0 and Server Express 2.2).
- archive.org, where "Micro Focus COBOL for
  DOS, Windows and OS/2" (1993) can only be borrowed and its text is not given.
- The disks of Microsoft COBOL 4.5 and 5.0.
- The help of Microsoft COBOL 5.0 on dos-help.soulsphere.org, which is level 8.
- bitsavers, which has no Micro Focus folder.

<a id="mf-functions-13-15"></a>

## Micro Focus: intrinsic functions of levels 13 to 15

No list of the intrinsic functions of levels 13 to 15 (Net Express 5.1 WrapPack 2 to 6.0 SP1, Visual COBOL R1) was found (2026-12-20). Conclusion: [compatibility.md](compatibility.md#executing-programs), where these levels keep the 56 of levels 12 and 16.

What was found, in `reference/micro-focus/studio-enterprise-edition-6.0-sp1-unix/`:

- The help of Studio Enterprise Edition 6.0 SP1 for UNIX (`SEUX60SP1.chm`), cut by the Wayback Machine at 5 MiB of 13,365,040 bytes.
- Its function table (`HRLHLHPDF795`), the pages before it (`790` to `794`), its contents and its index lost their text in the cut.
- 23 of its function pages are whole, `HRLHLHPDF701` (ABS) to `70N` (INTEGER-PART), with the codes and names of Enterprise Developer 2.1.
- Its directory names 56 function pages, `HRLHLHPDF701` to `71K`, as Enterprise Developer 2.1 does.
- Its page of MF, MFLEVEL (`HRCDRHCDIR4E`) lists levels 1 to 12 only, with the default `MF"12"`, so the book does not say that it is of a level from 13 on.

So nothing there contradicts the 56, but it is not a list.

Searched and not found:

- Wayback Machine, `supportline.microfocus.com/documentation/books/nx60/`: 31 addresses, of the Language Reference only `lhpdf790.htm` and pages already here; no `lhpdf795.htm`.
- Wayback Machine, `…/books/nx51ws02/`: 5 addresses, none of the Language Reference; `nx60sp1`, `nx51ws05`: none.
- Wayback Machine, `www.microfocus.com/documentation/net-express/`: after 5.1 WrapPack 1 only `nx51ws02` (database connectors), `update14` and `update16` (index pages).
- Wayback Machine, `www.microfocus.com/documentation/visual-cobol/`: `vcob2010`, `vcob2010_r3`, `vcob2010_r4` are index pages; the R2 page links the help of Visual COBOL 1.0 as an Eclipse jar on supportline, which was not captured.
- Wayback Machine, `documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.`: the sets `visualcobol.vs` (Visual COBOL for Visual Studio 2.2, which has `HRLHLHPDF795`), `studee60ux` (Studio Enterprise Edition 6.0: of the function pages only `HRLHLHPDF709`, CURRENT-DATE, already in `studio-enterprise-edition-6.0-unix/`; no function table), `vc2010eo.redirect` (a page which points to Studio Enterprise Edition 6.0 SP2 WS2).
- Wayback Machine, `www.microfocus.com/documentation/studio-enterprise-edition/`: the CHMs of 6.0 SP1 WS1, SP2 WS1 and SP2 WrapPack 2 HF11 are cut at 5 MiB and lost the same pages; that of 6.0 SP2 is cut at 1 MiB.
- docs-be.rocketsoftware.com: Micro Focus books only from Net Express 5.1 WrapPack 1 and Server Express 5.1 WrapPack 2 on; the bundles tried for later Net Express and Visual COBOL R1 answer 404.
- amc.rocketsoftware.co.jp/manuals/: `NE60`, `NE51WP2`, `NE51WS2`, `NX51WS2`, `NX51WS02`, `NX51WS01`, `NE51WS1`, `NE51WS01`, `NX60`, `NX60Y`, `NX60SP1`, `VCR1`, `VC10R1` answer 404; `NE50`, `NE51` 403.
- archive.org search: "Net Express", "Visual COBOL", "Server Express": no manual of these versions.
- The Cumulative Changes from Net Express to Visual COBOL for Visual Studio (10.0, here) start with Visual COBOL 2.0.
- Search engines (Bing, DuckDuckGo, Brave) for `lhpdf795`: no result, or a captcha.

<a id="hitachi-functions"></a>

## Hitachi: 標準仕様編 and the names of functions

"COBOL2002 言語 標準仕様編" was not found, and no manual names a function besides those listed. Conclusion: [compatibility.md](compatibility.md#executing-programs), the functions of `HITACHI`.

Searched for 標準仕様編 (2026-12-17):

- PDFs of 3021-3-604 (editions -00 to -70), 3020-3-D44 (editions A0 to Z0 and 10 to 60) and 4010-1J-804 (-10 to -30) on itpfdoc.hitachi.co.jp, none there.
- The pages of the ユーザーズガイド (3020-3-D62) and 使用の手引 (3000-3-D08, 3021-3-602-30 and -40) on functions.
- NDL Search, which has only "COBOL2002解説", and CiNii Books, which has nothing.

Searched again for the names of functions (2026-12-18):

- 使用の手引 手引編 3021-3-602-50.
- The HTML manuals on itpfdoc.hitachi.co.jp, 使用の手引 操作編 (3021-3-603-40), 操作ガイド (3021-3-601-60) and Cosminexus連携機能ガイド (3021-3-606-50), all their pages.
- HTML editions of 3021-3-604 (-00 to -80) and 3020-3-D44, none there.
- The page of Hitachi on the ISO standards (`function_iso.html`), which names only `TRIM` of 2014.
- They name no function besides these.

Searched once more (2026-12-18):

- The earlier editions of 拡張仕様編 here (3020-3-D45-Q0, for 01-02 to 03-05, and 3021-3-605-40 and -50) and 使用の手引 3021-3-602-30, all their text: no other name (`NCHARPOS` in 25.5.5 is a data item).

<a id="hitachi-opentp1"></a>

## Hitachi: the CALL interface of OpenTP1

**Found on 2026-12-21.** The COBOL reference of OpenTP1 Version 7 and its protocol manual for TCP/IP describe every call; nothing needed was missing. Conclusion: [input.md](input.md#opentp1).

- `reference/hitachi/` had no OpenTP1 manual, only the COBOL2002 language and user's guides.
- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編, 3000-3-D55-A0 (April 2024, TP1/Server Base 07-60): HTML pages PCBL0001 to PCBL0216 under https://itpfdoc.hitachi.co.jp/manuals/3000/30003D55A0/, PDF `A03D55A0.PDF` there, saved locally as `reference/hitachi/3000-3-d55-a0.pdf` (SHA-256 89d458db0a52a0ea8df45f7d03876f7cf85890433d18dbd2b3209e0b562c58d5).
- Earlier editions on the same site: 3000-3-D55-90 (July 2023, `30003D5590/A03D5590.PDF`), 3000-3-D55-50 (`30003D5550/c3D5550.PDF`), and the English 3000-3-D55-30(E) of 2010 (`30003D5530e/PCBL0001.HTM`). The latest Japanese edition is cited.
- The COBOL reference sends the formats of `CBLDCMCF` `SEND`, `REPLY`, `SENDRECV`, `SENDSYNC`, `RECVSYNC` and `RESEND` to the protocol manuals (PCBL0088). Found: OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編, 3000-3-D70-50 (April 2024), HTML TCPI0001 to TCPI0217 under https://itpfdoc.hitachi.co.jp/manuals/3000/30003D7050/, PDF `A03D7050.PDF`, saved locally as `reference/hitachi/3000-3-d70-50.pdf` (SHA-256 e5f56a08144f69a45bd916540ef7e9ebae1494683a53612d17628472c954cbec). An AIX edition is `30003D7020/c3D7020.PDF`.
- Not fetched, as only programs of those protocols need them: the protocol manuals for OSI TP and the other protocols, and OpenTP1 システム定義, which has the syntax of the user service definition (the description will name the program of each service instead).

<a id="invalid-zoned-search-terms"></a>

## IBM and Micro Focus: numbers whose characters are not digits

The search terms with which the web was searched on 2026-12-17 for what IBM and Micro Focus do with such numbers. What was found: [compatibility.md](compatibility.md#numbers-whose-characters-are-not-digits).

- "Enterprise COBOL zoned decimal invalid zone ignored arithmetic PACK S0C7 only digit nibble"
- "Micro Focus COBOL NOCHECKNUM invalid numeric data zoned decimal behavior spaces treated as zero"
- "Enterprise COBOL ZONEDATA option zone bits ignored PACK instruction invalid zone migration V4 V5"
- "z/Architecture Principles of Operation PACK zone fields ignored not checked for valid codes"
- "Micro Focus COBOL incompatible data numeric display item non-numeric characters result undefined 163"
- "Visual COBOL CHECKNUM directive invalid numeric data default behavior without CHECKNUM spaces in PIC 9 field"
- "F run-time switch CHECKNUM intermediate code invalid numeric data 163 rocketsoftware"
- "Micro Focus COBOL native code numeric display invalid data zone ignored arithmetic gnt space x"20" treated as zero without SPZERO"
- "Enterprise COBOL zoned decimal X'40' space arithmetic S0C7 or not zone ignored ADD MOVE PIC 9 spaces data exception"

<a id="ibm-rest-of-area"></a>

## IBM: the rest of the record area after READ

No IBM manual or support page says what the bytes of the record area hold after `READ` gives a record shorter than the area. Every one that speaks calls them undefined, from OS/VS COBOL of 1983 to Enterprise COBOL 6.4, so `run.files.rest-of-area = "undefined"` stays. Searched on 2026-12-22 (T0107).

Decision: programs which use these bytes stay refused. The user decided so on 2026-12-22, after the wider search and the check of the 14 NIST programs below, none of which lets the bytes decide a PASS or FAIL.

- ANSI X3.23-1985, READ general rule 13 (p. VII-47).
- ISO/IEC FCD 1989:2001, B.2 item 39 (p. 701), and ISO/IEC CD 1.2 1989:20xx (2009), A.2 item 42 (p. 728): explicitly undefined.

What the manuals say (the same sentence in each Language Reference, under READ):

| Manual | Page | Text |
| --- | --- | --- |
| IBM VS COBOL for OS/VS, GC26-3857-3 (1983) | p. 148 | "only those data items within the range of the current record are replaced; data items stored beyond that range are undefined" |
| COBOL for VSE/ESA 1.1 Language Reference, SC26-8073-02 | p. 295 | the same |
| COBOL for OS/390 & VM 2.2 Language Reference, SC26-9046-04 | p. 344 | the same |
| Enterprise COBOL 3.2, SC27-1408-01; 3.4, SC27-1408-03; 4.1, SC23-8528-00; 4.2, SC23-8528-01 | pp. 351, 402, 415, 424 | the same ("Multiple record processing") |
| Enterprise COBOL 5.2, 6.1, 6.2, 6.3 | pp. 404, 359, 379, 401 | the same, and "When a shorter record is read, the content of the remaining record area is undefined" |
| Enterprise COBOL 6.4, SC27-8713-03 | p. 426 | the same, with the example whose last 10 bytes are "?": "The "?" characters are undefined characters in input area" |
| Enterprise COBOL 6.4, SC27-8713-03 | p. 429, "READ statement notes" | "the portion of the record area that is to the right of the last valid character read is undefined"; after an unsuccessful READ "the contents of the associated record area ... are undefined" |
| COBOL/400 V3R0M5 Reference; ILE COBOL 7.3 Language Reference, SC09-2539-09 | pp. 328, 384 | the same as OS/VS COBOL |

Other IBM texts that agree:

- Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, "VLR" (p. 423): the same sentence; with VLR(STANDARD) a program "can add code to test for FS=04 to avoid accessing undefined data in a record".
- The same guide, "Optimizing buffer and device space" (p. 10): unless the file is EXTERNAL, in SAME RECORD AREA or compiled with AWO, "the data in the record area is not guaranteed to be accessible by the program (storage undefined)".
- Enterprise COBOL 6.4 Migration Guide, GC27-8715-03, "Variable length records - wrong length READ" (p. 204): quotes the 1985 standard ("the portion of the record area which is to the right of the last valid character read is undefined") and says VS COBOL II, COBOL/370 and COBOL for MVS & VM implemented this logic (status 04) unless certain APAR fixes were installed.
- Technote swg21242182, "ABEND0C4 When MOVING Fixed Area from FD After READ of Variable-Length Record" (Enterprise COBOL 3.4 to 4.2, COBOL for OS/390 & VM, COBOL for VSE/ESA): only the abstract is public; the rest needs an IBM login.
- Technote swg21515326, "Excess CPU Usage When Using READ ... INTO on Variable-Block (VB) QSAM Files": `READ ... INTO` moves the record read "from the file buffer to the work area. Then the remainder of the work area is padded with blanks". This is the INTO item, not the record area, and agrees with what Cobaltite does.
- Line-sequential files are the one exception, with spaces ("Reading records from line-sequential files", Programming Guide 6.4, chapter 11; already in the rules).

Searched without result:

- `reference/ibm`: all Language References and Programming Guides (4.2 to 6.4), the 6.4 Migration Guide, COBOL/400 and ILE COBOL: only "undefined".
- publibfp.dhe.ibm.com: `igy3lr10.pdf` (3.2), `igy3lr30.pdf` (3.4), `igy3lr40.pdf` (4.1), `igylr205.pdf`, `igypg205.pdf`, `igymg202.pdf` (COBOL for OS/390 & VM 2.2), all fetched (HTTP 200); public.dhe.ibm.com `s390/zos/vse/pdf3/manuals/sc268073.pdf` and `sc268072.pdf` (COBOL for VSE/ESA): only "undefined"; the guides say nothing of the rest of the area.
- bitsavers (mirrorservice.org) `pdf/ibm/370/OS_VS/cobol/`: GC26-3857-3 fetched; the folder has no VS COBOL II or COBOL for MVS & VM manual. `pdf/ibm/370/DOS_VS/cobol/` lists only DOS/VS COBOL books.
- VS COBOL II Application Programming Language Reference (GC26-4047) and COBOL for MVS & VM Language Reference (SC26-4769): not found on IBM servers or bitsavers; SC26-4769-04 exists only as a Scribd upload, which a program cannot fetch.
- IBM Support: APAR PH17873 (variable-length sort records in SAME RECORD AREA, shifted by 4 bytes) is about a defect, not the rest of the area. The "COBOL for OS/390 & VM documentation library" page gave the PDF links above.
- Wayback Machine: `web.archive.org/web/2012/http://www-01.ibm.com/support/docview.wss?uid=swg21242182` and the `www-1` host answered 404; the `www.ibm.com` one redirects to the IBM login page; the CDX search answered "Temporarily Offline".
- Web searches: "VS COBOL II" "Application Programming Language Reference" GC26-4047; "COBOL for MVS & VM" "Language Reference" SC26-4769; IBM Enterprise COBOL READ variable-length record shorter remaining bytes record area technote.

### Wider search (T0129)

Nothing outside the COBOL manuals defines these bytes either. The standard lists them as explicitly undefined, not implementor-defined, so IBM need not document them; QSAM and VSAM only move the record or point at it in the buffer; and none of the 14 CCVS85 programs which touch these bytes lets them decide a PASS or FAIL. `run.files.rest-of-area = "undefined"` stays (decision above). Searched on 2026-12-22 (T0129), in English, Japanese, German, French and Chinese.

The standard:

- ANSI X3.23-1985 (FIPS PUB 21-2), Sequential I-O, READ, general rule 13 (p. VII-47): "the portion of the record area which is to the right of the last valid character read is undefined" (the scan reads "to be right").
- The same standard, "Undefined Language Element List", item (14) (p. XVII-97): "The contents of any data items which lie beyond the range of the current data record are undefined at the completion of the execution of the READ statement." It points to READ general rule 6 (p. VII-45: several record descriptions share one area), not to rule 13; no item of the 1985 list cites rule 13. Section 1.6 (p. I-9): a program which allows such a situation "may nevertheless be a conforming program, although the resultant execution is not defined by Standard COBOL".
- ISO/IEC FCD 1989:2001, 14.10.29 READ, general rule 13 (p. 504), and B.2 "Undefined language element list", item 39 (p. 701), which cites general rule 13 directly. It is not in B.1, the implementor-defined list, which an implementor must document.
- ISO/IEC 1989:20xx CD 1.2 (2009, the draft of 2014), 14.9.29 READ, general rule 13 (p. 535), and A.2, item 42 (p. 728), which cites general rule 13 directly; not in A.1. Clause 3.4 (p. 7): "the resultant execution is not defined by standard COBOL".
- ISO/IEC 1989:2014 and 2023: only the samples (contents) are here; the published texts are sold by ISO.

CCVS85 itself: none of the 14 programs which use these bytes under the IBM rules lets them decide a PASS or FAIL. Each use is in an information test, a copy which is never compared, a move to a shorter item, or a `REWRITE` whose test takes either status. Checked on 2026-12-22 in `../koopa/testsuite/cobol85`; the numbers are lines of the `.CBL` files.

| Program | Do the bytes decide PASS/FAIL? | Lines |
| --- | --- | --- |
| SQ107A | No: information test. `IF SQ-VS7-RECNO` only chooses the remark "MAXIMUM RECORD SIZE WRITTEN" or "NO DEFINITE CONCLUSION POSSIBLE" | section 637–703; IF 649, 669, 691 |
| SQ218A | No: the same information section (`SQ-VS6-RECNO`). Section 0001 looks only at the first 120 bytes of short records (489–496) | 628–694; IF 640, 660, 682 |
| SQ219A | No: the same | 631–697; IF 643, 663, 685 |
| SQ220A | No: the same (`SQ-VS7-RECNO`) | 649–715; IF 661, 681, 703 |
| SQ221A | No: the same | 646–712; IF 658, 678, 700 |
| SQ222A | No: the same | 630–696; IF 642, 662, 684 |
| SQ223A | No: the same | 640–706; IF 652, 672, 694 |
| SQ224A | No: copied only. After each READ, `MOVE SQ-VS7R1-FIRST TO VAR-RECORD-18-2048` copies all 2048 characters. The test compares only `RECORD-LENGTH` with the count (490); the copy is overwritten by `READ ... INTO` (504) and never compared | 484–493, 504 |
| IX105A | No: information tests. After the short records KEY00010, KEY00100 and KEY00071, `IF REC-NUMBER-1B/2B/3B` only sets COMPUTED-A and SHORT-SW, remark "INFO ONLY-SEE PROGRAM"; SHORT-SW only chooses texts (579–581, 717–721, 860–864). The PASS tests read long records (574, 712, 802, 855) | 536–552, 676–692, 819–835 |
| RL106A | No: information tests. After the short records 10, 5, 6 and 2, `IF REC-NUMBER-4B/5B/6B` only sets COMPUTED-A to "FIXED LENGTH RECORDS". The PASS tests read the long records 7 and 12 (755, 804) | 570–587, 660–691, 769–791 |
| IX217A | No: copied only. `MOVE IX-VS1R1-F-G-240 TO FILE-RECORD-INFO (1)` after the short records 26–50 (200 characters) puts bytes 201–240 into ALTERNATE-KEY2 and fillers; the test compares only `XRECORD-NUMBER` (662, 672) | 655–675 |
| IX121A | No: written only. After five READs of records of 240 characters, `REWRITE IX-VS2R1-F-G-280` writes 280, of which 241–280 were never set. The test passes on status 00 or 44 (743–746), and nothing reads the file again | 734–756 |
| RL207A | No: moves to a shorter item. Records 1–10 have 120 characters (RL206A 407–418), and `MOVE RL-FD1R1-F-G-140 TO FILE-RECORD-INFO-P1-120 (1)` uses only those. The longer moves (701, 747, 793, 856, 919) read records at least as long; 948–1062 are not reached (947 jumps to CCVS-EXIT). Runs since the MOVE rule of [compatibility.md](compatibility.md) | 444, 521, 657 |
| RL209A | No: a move to a shorter item. Records 1–250 have 120 characters; the test compares `XRECORD-NUMBER` (448). Runs since the MOVE rule | 438 |

So 12 programs stay refused, and RL207A and RL209A run.

Why SQ224A uses the rest of the area: it describes its record by one item of the largest size, `SQ-VS7R1-FIRST PIC X(2048)` (line 74), and reads by moving that whole item to its working copy, the mirror of the write at line 437. A `MOVE` takes all characters of its sending item, so for the first record, of 18 characters, it takes 2030 bytes which READ did not give.

What the information tests ask: whether the implementation writes the whole record area when a short record is written. SQ107A says so in its section ("THIS SECTION CHECKS IF THE ENTIRE RECORD AREA IS WRITTEN ON THE MASS STORAGE DEVICE WHEN A SHORT RECORD IS WRITTEN"); RL106A prints "FIXED LENGTH RECORDS" and IX105A "LONG RECORD CREATED" when the bytes are there. Either outcome is accepted.

- The CCVS85 User Guide, Version 2.0 (1986, NTIS PB89151310, 161 pages): the National Technical Reports Library gives only the abstract, no full text.

The data management under COBOL (z/OS DFSMS):

- z/OS 2.1 DFSMS Using Data Sets, SC23-6855-02, chapter 21, "Queued Access Method" (p. 348): "Move Mode. The system moves the record from a system input buffer to your work area"; "Locate Mode. The system does not move the record. Instead, the access method macro places the address of the next input or output buffer in register 1." On p. 352: "the record address returned from the most recent GET macro remains valid until you issue the next GET". Nothing on the bytes after a short record.
- z/OS 2.1 DFSMS Macro Instructions for Data Sets, SC23-6852-01, GENCB--RPL, AREA (p. 46): "a work area to and from which VSAM moves a data record" (OPTCD=MVE), or, with OPTCD=LOC, "the address of a data record within the I/O buffer". Nothing on the rest of the work area.
- Which mode COBOL uses: COBOL for OS/390 & VM 2.2 Programming Guide, SC26-9049-05 (p. 12), and Enterprise COBOL 4.2 Programming Guide (p. 13): "The APPLY-WRITE ONLY clause can cause input files to use a record area rather than process the data in the buffer." The 6.4 guide (p. 10, quoted above) says the same, and its SYSADATA symbol record has a "Locate mode" flag (Table 139, p. 935). So an input file is normally processed in the buffer. That the bytes after a short record are whatever the buffer holds there is our inference from the 6.4 guide's "storage undefined"; no manual says it, and no document describes the bytes.
- Enterprise COBOL 6.4 Performance Tuning Guide, SC27-9202-02 ("AWO", p. 16; "Using QSAM files", p. 57; "QSAM buffers"): speed and buffer location only.
- Enterprise COBOL 6.4 Programming Guide, "File-definition (FD) storage" (p. 592): FD storage "is allocated and available in its last-used state" on every program invocation. This is about invocations, not READ.

Language Environment:

- Enterprise COBOL 6.4 Programming Guide, "Location of data areas" (p. 41): for RENT programs the DATA option and the HEAP runtime option decide where FD record areas are allocated; location only.
- The LE STORAGE runtime option (z/OS LE Programming Reference, `ceea500/clstora.htm`, found by search; ibm.com/docs answers 403 to curl) sets heap storage when it is allocated or freed. Migration Guide 6.4 says it cannot initialise WORKING-STORAGE in some cases (spanned files). Neither text speaks of READ.

The same IBM manuals in other languages (IBM Docs 6.4, `rlpsreada.html` and `rlpsreade.html`, read with WebFetch; the PDFs `ibm.com/docs/{ja,de,fr,zh}/SS6SG3_6.4.0/pdf/lrmvs.pdf` answer 403):

- Japanese: "短いレコードが読み取られると、残りのレコード域の内容は未定義になります。" The Japanese PDFs say the same: Enterprise COBOL 6.1 言語解説書, SC43-3031-04 (publibfp `c4330314.pdf`), pp. 450, 451 and 454; Enterprise COBOL 3.1 言語解説書, SC88-9117-00 (`c8891170.pdf`), p. 372: "この範囲を超えて格納されているデータ項目は定義されていません。"
- German: "Datenelemente, die außerhalb dieses Bereichs gespeichert sind, sind nicht definiert."; "Das "?" Zeichen sind nicht definierte Zeichen im Eingabebereich."; READ notes: "der Teil des Satzbereichs, der sich rechts vom letzten gültigen gelesenen Zeichen befindet, nicht definiert".
- French: "la partie de la zone d'enregistrement située à droite du dernier caractère valide lu n'est pas définie."; "Le "?" sont des caractères non définis dans la zone de saisie."
- Chinese: "读取较短的记录时，未定义其余记录区域的内容。"; "如果读取的当前记录的长度小于 file-name-1的记录描述条目指定的最小大小，那么未定义上次读取的有效字符右边的记录区域部分。"

APARs and other IBM pages (all about defects or other subjects):

- APAR PI95094 (Enterprise COBOL 6.2, 2018): "Extraneous garbage characters are seen in the output after a READ INTO of a variable length file" when the INTO item is longer than the largest record: a compiler defect in the INTO padding, fixed; not the record area.
- APARs PH08300 and PH19230 (6.2, 6.3): a variable-length sort record in SAME RECORD AREA shifted by 4 bytes; PH60896 (6.4): RETURN of a varying sort file gives unexpected characters. Defects.
- APAR PI63286 (V5): references beyond a PIC X(1) linkage item; not files.
- IBM Ideas COBOLVUE-I-60: V5.1 gives status 04 for wrong-length reads; a compatibility switch was delivered in the September 2014 PTF of 5.1.1. Nothing on the content.
- COBOL Set for AIX Programming Guide, SC26-8423-03, and the Japanese COBOL for AIX 3.1 Programming Guide, SC88-5744-00: nothing.

Forums, only as leads:

- IBM-MAIN (listserv.ua.edu): the archive search needs a login.
- Broadcom knowledge article 53830 (Easytrieve, not IBM COBOL): buffers are not cleared, so a short record shows bytes of an earlier one. Another vendor's product: no evidence for IBM COBOL.
- tek-tips and community.ibm.com threads found by the searches: no IBM document cited.

Web searches: DFSMS Using Data Sets QSAM GET move mode locate mode "work area" variable-length record; Enterprise COBOL 言語解説書 READ ステートメント 短いレコード 残りのレコード域 未定義; "Mehrere Sätze verarbeiten" OR "Satzbereich" READ Enterprise COBOL "nicht definiert"; ibm.com/docs cobol-zos 6.4 "Multiple record processing" "undefined characters in input area"; IBM-MAIN COBOL READ variable length record short record "record area" garbage locate mode buffer; Language Environment STORAGE heap_alloc_value COBOL FD record area; "COBOL for AIX" OR "COBOL for Linux on x86" Language Reference READ "remaining record area"; "VS COBOL II" "Application Programming Guide" SC26-4045 (not found); CCVS85 "NO DEFINITE CONCLUSION POSSIBLE" user guide.

Downloaded to `reference/ibm/` (to be registered in the README and SHA256SUMS): `zos-2.1-dfsms-using-data-sets-sc23-6855-02.pdf` (publibfp `dgt3d402.pdf`), `zos-2.1-dfsms-macro-instructions-for-data-sets-sc23-6852-01.pdf` (publibz `dgt3d501.pdf`), `enterprise-cobol-6.1-language-reference-ja-sc43-3031-04.pdf`, `enterprise-cobol-3.1-language-reference-ja-sc88-9117-00.pdf`, `enterprise-cobol-6.4-performance-tuning-guide-sc27-9202-02.pdf` (`igy6tg40.pdf`), and `support/apar-PI95094.html`, `apar-PH19230.html`, `apar-PH08300.html`, `apar-PH60896.html`.

<a id="mf-xml-extensions"></a>

## Micro Focus: the copybooks of the XML Extensions

Nothing gives the text of `lixmlall.cpy`, `lixmlrpl.cpy` and `lixmldef.cpy` or the entry points of xmlif. Conclusion: [compatibility.md](compatibility.md#xml-and-json).

Searched on 2026-12-17:

- The local manuals.
- The web ("lixmlrpl.cpy" "XML EXPORT FILE" REPLACE CALL; PREXML numeric data trailing spaces).
- The page "COPY Files Simplify Coding" of extend ACUCOBOL-GT 9.2.5 (refused to programs).
- The RM/COBOL guide.

Searched again on 2026-12-23, without the text:

- `reference/` for `lixmlall`, `lixmlrpl`, `lixmldef`, `xmlif` and `==XML`: 49 pages of Visual COBOL 11.0 (ja) name the copybooks; only GUID-889B3758 gives text, the item `XML-data-group` of `lixmldef.cpy`, no `REPLACE`. The RM/COBOL guide 12.20 names the copy files (lixmlall, lixmldef, lixmldsp, lixmlrpl) without their text.
- The web: Bing ("lixmlrpl.cpy" REPLACE; "lixmldef.cpy" XML-data-group) found nothing about them; GitHub code search needs a login; the extend documentation at microfocus.com redirects (301).

<a id="mf-xml-four-points"></a>

## Micro Focus: the four open points of XML

Nothing settles the four open points of `XML PARSE` and `XML GENERATE` of Micro Focus (references with `XMLSS` in native code; the case of the letters of `hex.` elements; an empty element; the declaration for a receiver which is not national, and names which start with `xml`). Conclusion: [compatibility.md](compatibility.md#xml-of-micro-focus).

The four points were searched for on the web (2026-12-17):

- `Micro Focus XMLPARSE XMLSS native code entity reference "ATTRIBUTE-CHARACTER" OR "CONTENT-CHARACTERS" "&amp;" event` and `Visual COBOL XMLSS native "XMLPARSE" "COMPAT" "XMLSS" difference entity reference content characters Micro Focus documentation` found only pages of PL/I of Micro Focus, pages of IBM and GUID-958A71F1 again: in English for Visual COBOL 6.0 at microfocus.com (403 here) and for Enterprise Developer 5.0 at amc.rocketsoftware.co.jp, where references are joined with `XMLSS` and managed COBOL; a summary of the search said `XMLSS` or the JVM, but the pages say `XMLSS` and the JVM (Visual COBOL 11.0) or managed COBOL (Enterprise Developer 5.0).
- `Visual COBOL "XML GENERATE" "hex." element name hexadecimal uppercase lowercase invalid character` found HRLHLHPDFC0G of Visual COBOL 5.0 and IBM.
- `Micro Focus Visual COBOL "XML GENERATE" empty element spaces "XML-DECLARATION" alphanumeric receiver encoding` found a thread of the Rocket community (`reference/micro-focus/web/rocket-community-407.html`, KB 33370 of Micro Focus), on an item of spaces, which gives an element with one space, not on an element with nothing in it, and "XML considerations" of Visual COBOL 4.0 (GUID-FC9A4AF5), which is about the XML Extensions and not this syntax.
- `Rocket Software Visual COBOL XML GENERATE element name beginning "xml" underscore prefix community knowledge base` and `Micro Focus "XML GENERATE" "WITH ATTRIBUTES" all subordinate items attributes element self-closing "/>" Visual COBOL` found nothing of Micro Focus.

Searched again on 2026-12-17, also without an answer:

- The same pages of Enterprise Developer and Visual COBOL 2.1, 2.2, 2.2 Update 1, 2.2 Update 2 and 2.3 (ED21 to ED23 on amc.rocketsoftware.co.jp, also under `reference/micro-focus`), which have the words of 3.0 to 11.0, with no page `GUID-958A71F1`.
- Net Express 5.1 WS1 and 6.0 and Server Express 5.1 and 6.0, of which only a few pages are in the Wayback Machine and none of `XML GENERATE` or `XML PARSE`.
- On the web `"XML GENERATE" Micro Focus "hex." element output example community` and `Micro Focus COBOL "XML PARSE" XMLSS "&amp;" entity reference CONTENT-CHARACTERS native knowledge base`, which found the pages above, IBM (APAR PM71757 on `hex.` in end tags, of IBM only) and guides which are not of Micro Focus.
- The page of Enterprise Developer 7.0 at microfocus.com refuses clients like this one (444); its Japanese copy here was read.

<a id="xml-json-registry"></a>

## XML and JSON: points of the registry

The XML pages of IBM do not tell which decimal point `XML GENERATE` writes with `DECIMAL-POINT IS COMMA`, so numbers with decimals stay refused (`UXJ010`). Conclusion: [unspecified-behaviour.md](unspecified-behaviour.md#registered-points).

Searched (2026-12-24):

- Language Reference of Enterprise COBOL 6.4 (`reference/ibm/enterprise-cobol-6.4-language-reference.pdf`): `XML GENERATE`, with "Operation of XML GENERATE" (pp. 479-488), does not name the clause. `JSON GENERATE` says that the decimal point is a period "regardless of whether the DECIMAL-POINT IS COMMA clause is specified".
- Programming Guide of Enterprise COBOL 6.4: chapter 38, "Producing XML output" (pp. 663-676), names neither the clause nor a decimal comma.

The other points of the area rest on the searches already recorded: [the four open points of XML](#mf-xml-four-points) and the sections "XML and JSON", "JSON of Micro Focus" and "XML of Micro Focus" of [compatibility.md](compatibility.md#xml-and-json).

<a id="mf-copy-formats-icons"></a>

## Micro Focus: dialect icons of formats 2 to 4 of COPY

No box or icon of formats 2 to 4 of `COPY` was found. Conclusion: [compatibility.md](compatibility.md#options-in-the-source).

Searched besides the manuals here (2026-12-17):

- The web, for "Micro Focus COPY statement PREFIXING Hitachi format 2 dialect icon" and "Micro Focus COBOL COPY DISJOINING JOINING Fujitsu syntax directive".
- The pages of microfocus.com which it found are filled in by scripts and show nothing when downloaded.
- The Wayback Machine was offline.

<a id="mf-directives-13-15"></a>

## Micro Focus: lists of the directives of levels 13 to 15

No list of the directives of levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1) was found. Conclusion: [compatibility.md](compatibility.md#options-in-the-source).

In the Wayback Machine (its CDX, 2026-12-17):

- `sx50` and `sx40sp2` have pages `cy…` but no `cyadir.htm`.
- `sx40` and `sx60` only the contents (`cytocc.htm`, and `cypubb.htm` of `sx40`).
- `nx31`, `nx40`, `nx51`, `nx60` and `sx40sp1` none.
- For `nx50` and `sx51` of supportline.microfocus.com it answered "Temporarily Offline".

<a id="mf-oo-invoke-on-exception"></a>

## Micro Focus: ON EXCEPTION of INVOKE

`ON EXCEPTION` of `INVOKE` is in none of the formats of Micro Focus which were checked. Conclusion: [compatibility.md](compatibility.md#object-oriented-cobol-of-micro-focus).

- The images of Object COBOL 4.1 and Net Express 3.x and 4.0 and the books of Net Express 5.0 could not be had.

<a id="mf-oo-nilobject-storingobjects"></a>

## Micro Focus: storingObjects of the NilObject

No page tells what `storingObjects` (clnill0b) gives back for the NilObject (2026-12-17). Conclusion: [compatibility.md](compatibility.md#object-oriented-cobol-of-micro-focus).

- Server Express 2.0 has the same page.
- The other books here do not name the method outside the class pages.
- A web search and the Wayback Machine (2026-12-17) found no other copy.

<a id="mf-oo-filename"></a>

## Micro Focus: the pages of Filename in other versions

The pages of Filename tell no more in other versions. Conclusion: [compatibility.md](compatibility.md#object-oriented-cobol-of-micro-focus).

- Server Express 2.0 has the same pages but those of `withLengthValue` and `withName`.
- Server Express 2.2 (books/clflnm*), 5.0 and 5.1, whose pages are on the site of amc (www.amc.rocketsoftware.co.jp/manuals/SE22, SE50, SE51), have the same pages word for word.

<a id="mf-oo-dictionary-order"></a>

## Micro Focus: the order of the entries of a Dictionary

No page tells an order of the entries of a Dictionary. Conclusion: [compatibility.md](compatibility.md#object-oriented-cobol-of-micro-focus).

Checked for an order or for a use which does not depend on one:

- the pages of the class in Server Express 2.0, 4.0 SP2, 5.0 and 5.1 (cldict00, cldict03, cldict0c, cldict0e, cldict0k, cldict0m, cldict0n, cldict11, clcoll0i and clvalu00 are the same word for word);
- "Collection Frameworks" and the collections tutorial of the Object-Oriented Programming guide (opfwcl, opcolu), whose dictionary of three accounts sends `do` and tells no order.

<a id="mf-ms-web-search"></a>

## Micro Focus: the directive MS

Nothing was found on a numeric field without `UPDATE`, on `FROM` and `TO` together, on `BACK` and `FORE`, or that changes `COMP-0`. Conclusion: [compatibility.md](compatibility.md#options-in-the-source), the directive `MS`.

Searched on the web (2026-12-17):

- `Micro Focus "MS" directive ACCEPT numeric field without UPDATE spaces initial display "Microsoft COBOL"` (HRLHLHDMSO01U909 of Visual COBOL 2.3 to 6.0, lhdmso01 of Reuze 6.0 and atamso of Mainframe Express 2.5, all with the same words).
- `Micro Focus ACCEPTREFRESH screen section field FROM and TO "USING" ACCEPT directive` (HRCDRHCDIR10 of 2.3 to 4.0 and rhcdir10 of Reuze, with `USING` and `TO` only).
- `COBOL "DISPLAY" "WITH BACK" "FORE" color Microsoft COBOL OR "Micro Focus" screen BACK FORE phrase` (only `BACKGROUND-COLOR` and `FOREGROUND-COLOR`, of Micro Focus, ACUCOBOL-GT and isCOBOL).
- `Micro Focus "COMP-0" "S9(5)" OR "S9(4)" "Microsoft COBOL" USAGE two-byte signed binary MS directive` (HRLHLHDMSO01U906 of 3.0 to 9.0, `S9(4)`).
- Nothing changed.

<a id="mf-noans85-iso2002"></a>

## Micro Focus: the file statuses of NOANS85 and ISO2002

No page describes the file statuses which `NOANS85` and `ISO2002` give. Conclusion: [compatibility.md](compatibility.md#options-in-the-source).

Checked again on 2026-12-17, with nothing more found:

- The status tables of Server Express 4.0 SP2 (fhscod, emfsta, fhfsta), 1.0 and 2.0 and of Object COBOL 4.1, whose column for ANSI'74 is empty for 14 and from 30 on.
- The chapter on VS COBOL II of Net Express 5.0 (lhdvsc01), which only names the codes.
- The web (microfocus.com, the Rocket community), searched for `NOANS85` with "ANSI'74" and "file status", and for `ISO2002` with `RETURNING` and "file status".

<a id="mf-refused-directives-web"></a>

## Micro Focus: directives refused because the books do not tell enough

Searched on the web on 2026-12-17 for `COBFSTATCONV`, `HOSTFD`, `INDD`, `OUTDD`, `BS2000`, `SWITCH-TYPE"3"`, `ARITHMETIC"OSVS"`, `PERFORM-TYPE"MVS"`, `RTNCODE-TYPE` and `DPC-IN-DATA`. What was found, and the conclusions: [compatibility.md](compatibility.md#options-in-the-source).

Where:

- The Japanese manuals of Rocket at amc.rocketsoftware.co.jp (Visual COBOL and Enterprise Developer 11.0, also the books on file handling and the messages).
- The old manuals at microfocus.com (REUZE Developer 6.0d; the pages of Visual COBOL 2.3 to 9.0 which the searches found, whose server refuses programs; Object COBOL 4.2 and 4.1.30, which answer 404 now and which the Wayback Machine does not have).
- The Rocket community (community.rocketsoftware.com, where the old knowledge base of Micro Focus is), and the community of Micro Focus.

The words searched:

- Each directive with "Micro Focus" and "directive".
- `hoststat`, `CONVERTSTATUS`, "record area allocated at OPEN".
- `INDD` with `ACCEPT`, `SYSIN` and "end of file".
- `SWITCH-TYPE` with `BS2000`, `TSW` and `USW`.
- `ARITHMETIC"OSVS"` with "intermediate results".

<a id="mf-old-manuals-download"></a>

## Micro Focus: the end of the download of the old manuals, and the run-time rules in them

The download of [tools/mf-manuals](../tools/mf-manuals/README.md) has ended: the Wayback Machine has nothing more of these books. The books which it brought tell nothing new on the run-time rules which are not known ([semantic-rules.md](semantic-rules.md#run-time-rules)); one version differs in a number. Checked on 2026-12-21.

The download, measured against `tools/mf-manuals/cdx.txt` (the CDX listing of 2026-12-15) for all 23 books of `jobs.sh`, and against `list-ed21.tsv` and `list-see60ux.tsv`:

- Every file listed is in `reference/micro-focus/`, but for 20.
- 22 were asked for again on 2026-12-21, under every capture and prefix. `lhdebu01.htm` and `lhdebu06.htm` of Mainframe Express 3.0 (the Debug Module) came. For the other 20 the archive answered 404, or a page in place of the file: the 16 pictures of Object COBOL 4.1 (`lrclan06.gif` to `lrclan27.gif`, `lrfrnt01.gif`, `lrpdf301.gif` to `lrpdf306.gif`), and `lhpdf60t.htm` of Net Express 5.0, Server Express 4.0 SP2 and 5.0 and Mainframe Express 3.0.
- The pages of a table of contents which `cdx.txt` does not list (for example 304 of the `lh` pages of Server Express 4.0 SP2, whose English Language Reference came from the mirror of amc instead) are not in the archive under these prefixes.

The books searched, which the header of `MF-run.toml` did not name yet: Mainframe Express 2.5 SP1 and 3.0, Server Express 2.0.11 SP1 and 4.0, Object COBOL Developer Suite 4.1.40 and 4.2, the English Server Express 4.0 SP1, the rest of Enterprise Developer 2.1 in English (the header names it up to HRLHLHPDF401), Net Express 5.0 WrapPack 3 and 5.1 WrapPack 1. What they tell:

- `SORT-RETURN` in a contained program: the special register is told only as S9(4) COMP, with 16 to end the sort (`lhclan`, `lhpdfc04`, `lhpdfa01` of Mainframe Express 3.0, the same in the others); only `LINAGE-COUNTER`, `LINE-COUNTER` and `PAGE-COUNTER` are told to be global names, with a GLOBAL clause.
- Declaratives (`USE`): the same rules as in the books searched before (`lhpdfc0c` of Mainframe Express 3.0, `lrpdfc` of 2.5 SP1, `HRLHLHPDFC0C` of Enterprise Developer 2.1); nothing on files which are closed.
- `DISPLAY` of items with a sign which is not separate: the same general rule 1 of format 1 ("converted to USAGE DISPLAY with separate sign", `lrpdf8` of Mainframe Express 2.5 SP1); no example of `COMP-3`, `SIGN LEADING` or `COMP-X` shown.
- Floating point: "all truncation of intermediate results ceases" when an expression is evaluated in floating point, and "Floating-point results are, by their nature, inexact and may vary across platforms by a small degree" (`lhpdf603` of Mainframe Express 3.0, `lrpdf6` of Server Express 2.0.11 SP1 and of Object COBOL Developer Suite 4.1.40); no precision.
- Division by zero: "the results of division by zero when no ON SIZE ERROR phrase is specified are unpredictable", and `CHECKDIV` as in the books before (`lrpdf6` of Mainframe Express 3.0, `cyadir` of Server Express 2.0.11 SP1 and Object COBOL Developer Suite 4.1.40).
- Line sequential files: `REWRITE` and the run-time switches N and T as before (`lrpdfb` of Mainframe Express 2.5 SP1, `HRLHLHPDFB05` of Enterprise Developer 2.1); the RM/COBOL page asks for a record of the same length (`lhdrmf01` of Mainframe Express 3.0, `HRLHLHDRMF01U921`). Nothing on a line longer than the record or a control character without a NUL.
- Recursion: the same two texts which do not agree (`lrpdfx` of Server Express 2.0.11 SP1, "The RECURSIVE clause is also implied for a program in which the Local-Storage Section is specified"; `lrpdf3` of Object COBOL Developer Suite 4.1.40, "The COBOL system allows recursion in programs if and only if a Local-Storage Section appears in the program").
- Intrinsic functions of levels 13 to 15: none of these books is of those levels; the pages of Net Express 6.0 here (`lhpdf790`) have no list either (see [above](#mf-functions-13-15)).

The number which differs: `ARITHMETIC"MF"` "evaluates each intermediate result using an internal floating-point register of 38 decimal digits" in `lrpdf6.htm` of Server Express 2.0.11 SP1; the 24 other copies of the sentence here (Net Express 4.0 to 5.1 WrapPack 1, Server Express 2.2 SP1 to 5.1 WrapPack 2, Mainframe Express 3.0, Enterprise Developer 2.1 `HRLHLPDF603S005`, Visual COBOL 11.0 and 12.0) say 40.

<a id="mf-cobsql"></a>

## Micro Focus: COBSQL, the precompilers which the compiler runs

The manuals tell what `PREPROCESS(cobsql)` does with Pro\*COBOL; a few points they leave open. Searched on 2026-12-21 and 2026-12-22. Conclusion: [compatibility.md](compatibility.md#cobsql-of-micro-focus).

Where:

- `reference/micro-focus/`: COBSQL pages are in all versions of Visual COBOL and Enterprise Developer (3.0 to 12.0, in Japanese and in English), Enterprise Developer 2.1 to 2.3 in Japanese, Net Express 3.0 to 5.1, Server Express 2.0 to 5.1 and Object COBOL 4.1. The English pages of the reference node (PREPROCESS(cobsql), the COBSQL options, the CSQL messages) were there already.
- The whole COBSQL chapter in one page (`BKDBDBCSQL`) only in the Japanese Enterprise Developer 2.1 to 2.3. From 3.0 on, the chapter is split into pages, and these were not downloaded.
- docs-be.rocketsoftware.com, bundle `visualcobolvs_ug_120` (Visual COBOL 12.0 for Visual Studio): 13 pages of the chapter fetched through `/api/bundle/<bundle>/page/<page>` on 2026-12-22 and saved in `reference/micro-focus/visual-cobol-12.0-en/` (`sources.tsv`). The pages: COBSQL (Known Issues), COBSQL, Setting the COBSQL Preprocessor and Compiler Directive Options, Building COBSQL Applications, Troubleshooting, Using the CP Preprocessor, Oracle Considerations, Migration and Development, Oracle 8 and Rocket COBOL, Database Access Preprocessors, Migrating Pro\*COBOL Applications to OpenESQL with ADO.NET, and the two SQLCA pages for COBSQL.
- Oracle: Pro\*COBOL Developer's Guide 26ai (G44201-03, appendix F.1.4, "The COBSQL Command"), Pro\*COBOL Getting Started, Releases 9.2 and 1.8.77 for Windows (A96113-04, 2-3 and 2-4), Programmer's Guide 10.2 (3-12) and 26ai (3.5, a failed program's transaction is rolled back).
- History: Object COBOL 4.1 (1996, `fhorac.htm`, "Interface to Oracle DBMS") already points to COBSQL. Server Express 2.0 has COBSQLTYPE ORACLE, SYBASE and INFORMIX-NEW, and Server Express 4.0 SP2 adds ORACLE8.
- GnuCOBOL (cobc 3.2, measured 2026-12-22): `$SET X=1` and `$SET CSQLT=ORA NOSEG` fail with "syntax error, unexpected =" under `-std=default` and `-std=mf`, and nothing is compiled. So `NAME=value` in a `$SET` is refused for GnuCOBOL too.

What they leave open:

- Whether a `$SET` may have the `==` of the UNIX examples (`cob -C "p(cobsql) csqlt==ora …"`). The pages show `==` only in `cob` command lines. Refused for now.
- The order of Pro\*COBOL options of a `$SET` against those of the command line and of `pcbcfg.cfg`: no page compares them.
- Whether the default conversion of COMP to COMP-5 depends on the Pro\*COBOL option COMP5. The page of MAKESYN does not say; that of KEEPCOMP names `COMP5=yes`; the CP page says that with `comp5=yes` MAKESYN converts the SQLCA. It also depends on DECLARE_SECTION and MODE=ANSI, which limit the conversion to the Declare Section (wsr1742952511382), and with `comp5=yes` BINARY items are converted too (znh1742952511316). Oracle's guide says that with COBSQL MAKESYN "is provided automatically" (Pro\*COBOL 26ai, F.1), against the default of neither MAKESYN nor NOMAKESYN on the page of MAKESYN (fcx1742952535182). Ledger T0069 studies COMP5.
- Nested programs: the Known Issues page refuses them, but Migration and Development, of the same version, tells how to move them to Pro\*COBOL 8.
- What the Micro Focus run time does at an abnormal end without CSTOP: not stated. Oracle rolls back the transaction of a failed program (Pro\*COBOL 26ai, 3.5), but whether each path of Cobaltite (Rust with ODPI-C, Java with JDBC, the description) does so is not tested, so CSTOP is planned as refused until it is.
- What "Constants in a Value clause" means among the items that Pro\*COBOL 8 and later reject (Oracle 8 and Rocket COBOL, usv1742952511467, Visual COBOL 12.0): the page gives no example; other pages were not yet searched for it (docs/todo.md). Literals cannot be meant, as the host variables of Oracle's guides have VALUE literals. Two readings are left: the name of a level-78 constant in a VALUE clause, or a level-78 definition itself. Both are refused outside copybooks (tests `cobsql_constant_in_value_refused` of cobaltite-interp).

<a id="plsql-number-arithmetic"></a>
## PL/SQL: the arithmetic of NUMBER and the errors of Oracle Database Free 23.26

Oracle AI Database 26ai Free (23.26.4) tells or does some things which no manual tells. The interpreter follows the manual, and where the manual is silent the measurement; a case which the manual decides and Oracle does otherwise has `oracle = false` (crates/cobaltite-plsql/tests/cases/number.toml).

### The `Help:` line of every error

- Every message of an error ends with `Help: https://docs.oracle.com/error-help/db/ora-NNNNN/`, NNNNN its first ORA code. It is in the message of ODPI-C, and in SQLERRMC when the first 70 bytes reach it (apps/cobaltite-cli/tests/oracle/plsql.cbl).
- Checked: PL/SQL Language Reference 23, ch. 3 and ch. 12; Pro*COBOL Programmer's Guide 26 (only links to docs.oracle.com/en/error-help/db/); Database Reference 26, `ERROR_MESSAGE_DETAILS` (that parameter adds details of the values, as ORA-03302 for ORA-01722, and not this line). No manual describes the line.
- `ALTER SESSION SET ERROR_MESSAGE_DETAILS = OFF` did not remove it on Free 23.26.4 (tried 2026-12-19).
- The interpreter writes the line for releases 23 and 26; releases 19 and 21 have none ([PL/SQL: the releases 19, 21, 23 and 26](#plsql-versions)). Errors -20000 to -20999, of RAISE_APPLICATION_ERROR, have no such line (measured).

### A result of 1.0 x 10^126 or more

- The manual: "If you specify an arithmetic expression whose value has an absolute value greater than or equal to 1.0 x 10^126, then Oracle returns an error" (SQL Language Reference 23, NUMBER Data Type, 2-12; SQL Language Reference 26, the same; SQL Language Reference 21, NUMBER Data Type). The PL/SQL Language Reference 21, 23 and 26 say nothing different: nothing of that range in NUMBER Data Types, Arithmetic Operators or PLS_INTEGER and BINARY_INTEGER Data Types.
- Measured on Free 23.26.4 (2026-12-19):
  - SQL: `SELECT 1e125*1e125 INTO X FROM dual` raises ORA-01426, numeric overflow.
  - PL/SQL with local variables raises nothing: `X := 1e125; Y := 100; X := X*Y;`, `9e125 + 9e125`, `1e125 / 1e-5` go on, and an exception handler does not run. Once a value is 1e126 or more, arithmetic with it gives wrong values: `(1e125*10)/1e125` is 1e126, not 10, and `1e125*10.001` is 1e126.
  - Exactly 1e126 is a result of 1e125*10; the literal 1e126 is PLS-00569, numeric overflow or underflow, at compile time, and 1e131 with a minus exponent is zero.
- Decision (2026-12-19): a result of 1.0 x 10^126 or more is ORA-01426, numeric overflow, as the manual and SQL say; exactly 1e126 is allowed. The cases which say so are `oracle = false`.

### `**`: overflow and a fractional exponent

- Measured: `X ** E` which overflows (2**1000, 10**127, 10**126), `0**-1` and `(-1)**0.5` raise ORA-06502, PL/SQL: value or conversion error. `2**-1` and `2**2**3` do not compile (PLS-00103): the exponent is a primary.
- A fractional exponent is computed by exp and ln and is not rounded to the nearest digit: Oracle gives 2**0.5 as 1.41421356237309504880168872420969807855 (the square root of 2 is ...7857), 4**0.5 as 1.999...99 and 9**0.5 as 3.000...01. The interpreter computes exp and ln with 220 decimal digits and rounds to NUMBER (2**0.5 is ...7857, 4**0.5 is 2, 9**0.5 is 3, within the accuracy of the manual); the cases round to 30 decimal places (docs/evidence.md, "PL/SQL: the numeric and math functions").
- An integer exponent is done by squaring, each product rounded to 20 digits of base 100.

### Rules which are measured only

- Rounded to 20 digits of base 100 (40 decimal digits), half away from zero: 1/3, 2/3, 1 + 5e-39 is 1.000...01 and 1 + 4.9e-39 is 1; a product keeps the 20 first digits of base 100 (123456789012345678901234567890123456789 * 12345).
- Underflow is zero: 1e-130/10 is 0.
- MOD(n, 0) is n; MOD has the sign of n.
- NUMBER(p,s): rounded half away from zero, as Table 2-2 of the SQL Language Reference 23; ORA-06502, number precision too large, when the rounded value is 10^(p-s) or more.
- PLS_INTEGER: +, -, * in 32 bits, ORA-01426 on overflow; / and ** are NUMBER; MOD is an integer; an integer literal in the range of PLS_INTEGER is a PLS_INTEGER; NUMBER to PLS_INTEGER rounds half away from zero, ORA-01426 out of range; SIMPLE_INTEGER wraps around and is NOT NULL (PLS-00218, PLS-00382 for NULL); NATURAL, POSITIVE and SIGNTYPE check their ranges with ORA-06502 (Table 4-3 of LR 23, ch. 4).


<a id="plsql-datetime"></a>

## PL/SQL: datetimes and intervals on Oracle Database Free 23.26

The interpreter follows the SQL Language Reference 23 (2-18 to 2-23, 2-66 to 2-72); what PL/SQL does differently, or what no page tells, was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-19). The cases are in crates/cobaltite-plsql/tests/cases/datetime.toml.

- **Interval literals of PL/SQL are fewer than those of SQL.**
  - DAY TO SECOND is the only DAY TO; `DAY TO HOUR` and `DAY TO MINUTE` are PLS-00103, expecting SECOND.
  - DAY TO SECOND takes `D H:M:S[.f]` only; `'4 5'` and `'5:12:10'` are PLS-00166.
  - `HOUR TO MINUTE`, `HOUR TO SECOND` and `MINUTE TO SECOND` were PLS-00166 with every value of Table 2-15, so the interpreter refuses them.
  - A literal has no precision: `INTERVAL '123' YEAR(3)` is PLS-00103 at the parenthesis. Its fields take up to 9 digits.
- **Literals.**
  - DATE takes no time and TIMESTAMP must have one (PLS-00166).
  - Fields of one or two digits are taken (`DATE '2024-1-3'`).
  - PLS-00166 is reported where DATE, TIMESTAMP or INTERVAL is.
- **Arithmetic.**
  - A number of days added to a DATE is rounded to the nearest second, half away from zero.
  - DATE − DATE is the seconds divided by 86400, as a NUMBER.
  - A sign before an INTERVAL is PLS-00306.
  - PLS-00306 of arithmetic is reported at the left operand, that of a comparison at the operator.
- **The Julian calendar before 1582-10-15.** The SQL Language Reference 23 tells only that an ANSI date literal "must use the Gregorian calendar" (Date Literals, 2-66) and that Oracle's Julian days count from 4712 BC (Using Julian Days, 2-18). Measured with `TO_CHAR(d, 'J')`:
  - 1582-10-04 is Julian day 2299160 and 1582-10-15 is 2299161, so `DATE '1582-10-04' + 1` is 1582-10-15.
  - 1500-02-29 and 1000-02-29 are dates (every fourth year is a leap year before 1582), and 1700-02-29 is not.
  - The days 1582-10-05 to 1582-10-14, in neither calendar, are 1582-10-15 as literals, as TIMESTAMP literals and through `TO_DATE`.
  - Added months keep them as they are, with the Julian day of other days: 1582-09-10 + 1 month is 1582-10-10 with Julian day 2299166, which is that of 1582-10-20. The interpreter keeps a count of days and refuses this.
- **Years before Christ are refused, because Oracle is not the same with itself about them.**
  - `DATE '-0001-01-01' + 365` is 0001-01-01, but `DATE '0001-01-01' - 365` is -0001-01-02.
  - `DATE '0001-01-01' - 366` and `- 731` are the same date, with Julian day 1720693.
  - Between -0001-12-31 (Julian day 1721057) and 0001-01-01 (1721424) the Julian days jump by 367.
  - In BC years, -4-02-29 is a date but -1-02-29, -5-02-29 and -4712-02-29 are not.
  - `DATE '-4712-01-01'` is Julian day 1; one day less is ORA-01841, and `DATE '-4713-01-01'` and `DATE '0000-01-01'` are PLS-00166.
  - Searched, with nothing that tells this (2026-12-19):
    - SQL Language Reference 12.2, 19, 21, 23 and 26: Using Julian Days, Table 2-4 (the year "-4712 to 9999 (excluding year 0)"), DATE Data Type ("January 1, 4712 BC, to December 31, 9999 AD"). Their note says only that Oracle's Julian days use the astronomical year, in which 4713 BC is -4712.
    - Globalization Support Guide (reference/oracle/dl-nls: Setting Up 19 and 23, Locale Data appendix): calendar systems, Gregorian the default; nothing on BC dates or the change of calendar.
    - The DATE of the older SQL references and of the external data types: 7 bytes of century, year, month, day, hour, minute and second (docs.oracle.com, 8.1.7 Concepts "Built-In Datatypes", 11.1 SQL Reference "Datatypes"). Database Concepts is not in reference/.
- **Not done yet, and refused:**
  - DATE plus an interval with a fraction of a second.
  - INTERVAL * or / NUMBER whose result is no whole number of months or nanoseconds, as no page tells how it is rounded.
- **An ORA-06502 which depends on the order of statements.** In one block, `S - INTERVAL '5' DAY = INTERVAL '0 0:0:0' DAY TO SECOND - INTERVAL '0 18:47:50' DAY TO SECOND` followed by `Y / 7 = INTERVAL '2' MONTH` (Y an INTERVAL YEAR TO MONTH of 1-2) raises ORA-06502. Each alone gives TRUE, and so does the other order. No manual tells this; the interpreter gives TRUE, and the cases test the two apart.

## PL/SQL: conversions and format models on Oracle Database Free 23.26

The interpreter follows the SQL Language Reference 23: Implicit Data Conversion (2-59 to 2-61), Table 2-16 to 2-18 of the format models (2-84 to 2-101), and TO_CHAR, TO_NUMBER, TO_DATE and TO_TIMESTAMP (chapter 7). What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20). The cases are in crates/cobaltite-plsql/tests/cases/convert.toml and datefmt.toml.

- **The session's settings are those of a new session of Oracle Database Free.**
  - NLS_DATE_FORMAT is `DD-MON-RR`, and NLS_TIMESTAMP_FORMAT is `DD-MON-RR HH.MI.SSXFF AM`.
  - The numeric characters are `.,`, and the currency is `$`.
  - The language and the date language are AMERICAN, and the calendar is GREGORIAN.
- **Where the measurement differs from the manual.**
  - TO_CHAR of a NUMBER without a format writes up to 100 characters in fixed notation, not the 64 of TM9 that Table 2-16 gives. Beyond that, it writes a 100-character scientific form.
  - Table 2-17 shows one blank where the result has one for each digit position of the format and one for the sign. For example, `TO_CHAR(0, '99.99')` is `'   .00'`.
- **Number formats.**
  - L without an NLS parameter right-aligns the result to the length of the format plus 10.
  - With an NLS parameter, the leading blanks are removed.
  - EEEE has a fixed width. A third digit of the exponent takes the place of the first blank: `TO_CHAR(1E+123, '9.9EEEE')` is `' 1.0E+123'`.
  - PR writes `<` and `>` around a negative number and a blank after a positive one.
- **TO_NUMBER with a format** wants the text to follow the format exactly. `' 1234.5'` and `'1234.5'` with `'9,999.99'` are ORA-06502 without detail.
- **Datetime formats.**
  - FF without digits writes nine digits in PL/SQL, also for a TIMESTAMP(6) variable, whose value is rounded to six.
  - With FX, RR takes exactly two digits.
  - Without FX, TO_DATE skips blanks and takes fewer digits than the element has: `'31-JAN-2'` with `DD-MON-RR` is 2002-01-31.
- **Implicit conversions.**
  - `||` writes a NUMBER as its text (`12 || 'a'` is `'12a'`).
  - A text compared with a DATE is read with `DD-MON-RR`.
  - `'1,000' + 1` and `'1 2' + 1` are ORA-06502 "character to number conversion error".
- **Refused, as no page tells what Oracle does:**
  - YY in TO_DATE, and a year or month missing from the text, both of which take those of the current date.
  - An NLS_DATE_LANGUAGE other than AMERICAN.
- **Text bind variables on the database path.** These are now bound as VARCHAR2(8191).
  - The client sizes a VARCHAR2 bind in characters of up to 4 bytes, so a bind of n takes 4n bytes (measured: a bind of 5 took 20 characters, and 21 were ORA-06502).
  - PL/SQL takes a bind of more than 32767 bytes as a LONG, into which a DATE is PLS-00382. 8191 takes a DATE; 8192 does not.
  - So a text bind takes 32764 bytes, and a longer value is ORA-06502. The interpreter binds a VARCHAR2 of 32764 bytes to match.
- **A block which gives a host variable a longer text is refused.**
  - The Pro*COBOL Programmer's Guide says it is cut with no exception, and the indicator gets its length (26, 6.1.3.2 and 6.5.2; the same in 8.0.5, 10.2, 12.2 and 19).
  - None of these says whether SQLWARN1 and SQLSTATE 01004 report it, as they do for a column (SQLCA, and the SQLSTATE table of 26).

## PL/SQL: control statements on Oracle Database Free 23.26

The interpreter follows chapter 5 of the PL/SQL Language Reference 23 and the diagrams of chapter 14 for IF, CASE, LOOP, WHILE, FOR, EXIT, CONTINUE and GOTO, with the iterator of chapter 14 (FOR LOOP Statement Overview, Iterator). What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20). The cases are in crates/cobaltite-plsql/tests/cases/control.toml and collections.toml.

- **FOR bounds.**
  - They are evaluated once and rounded half away from zero: `1.5..3.5` is 2, 3 and 4.
  - A NULL bound is ORA-06502, and a bound beyond PLS_INTEGER is ORA-01426.
  - A BOOLEAN bound is PLS-00862, reported where the range begins.
- **FOR iteration controls of 21c.**
  - The implicit type of the iterand is that of Table 14-1: PLS_INTEGER for a stepped control and a single expression control, the element type of the collection for VALUES OF, its index type for INDICES OF, and the index type and the element type for PAIRS OF. An explicit type converts each value; one beyond it is ORA-06502 (`NUMBER(2)` with 100).
  - The bounds, the step and the single expression are converted to the type of the iterand: `BY 2.5` is 3 and `BY 0.5` is 1 for PLS_INTEGER, `BY 0.4` is 0 and ORA-06502; `FOR n NUMBER(5,1) IN 1.0..2.0 BY 0.25` is 1, 1.3, 1.6, 1.9. A step of 0, below 0 or NULL is ORA-06502, and a text which is no number is ORA-06502 with its detail.
  - The value after the last of a range is tested before it is converted to the type: `2147483645..2147483647 BY 2` ends without ORA-01426 (a step or bound beyond PLS_INTEGER is ORA-01426 when the control starts).
  - The iterand is immutable unless MUTABLE, or all the controls are cursor controls: an assignment is PLS-00363. With MUTABLE, the changed value of a stepped or REPEAT control is the one the next value is from; a VALUES OF, INDICES OF or PAIRS OF value does not change the sequence. The index iterand of INDICES OF and of PAIRS OF cannot be MUTABLE: PLS-00861 at line 0, column 0, and PLS-00854 at the iterand.
  - The iterand of the first control is the default value of its type, NULL: `FOR i IN i + 1..3` is ORA-06502 when it runs. Between controls the iterand keeps the last value it had, the value a WHILE was not TRUE for too; a control which produces no value leaves it as it was.
  - A collection variable is read at each step (the manual leaves what happens when the collection changes unspecified): an element added in the loop body at a key after the current one is seen, and one deleted is skipped, in the order of its keys (binary order for text: 'C' < 'a' < 'b'). A null nested table and an empty associative array produce no values.
  - WHILE is evaluated before WHEN on the same control, and an expression of neither which is not BOOLEAN is PLS-00382. A WHEN before a WHILE is PLS-00103 at the WHILE, with the list of an expression.
  - The errors: PLS-00855 (PAIRS OF with one iterand, at the control), PLS-00856 (two iterands for a control which is not PAIRS OF, at the control), PLS-00857 (REVERSE of a single expression, at it), PLS-00860 (the expression is no collection, at line 0, column 0), PLS-00862 (the type of the iterand is not compatible with the control, at the control or where the range begins), PLS-00863 (the iterand must be numeric, at its name), and PLS-00364 (the loop index variable of an implicit type in the expression of its own collection control, at the use).
- **Labels.**
  - A label after END LOOP or END CASE need not be that of the statement.
  - EXIT or CONTINUE with a label of two nested loops ends or goes on with the inner one.
  - PLS-00373 (a label which is no loop's) is reported at the EXIT, not at the label.
  - A label which no statement follows is PLS-00103 with its own list of expected symbols.
- **GOTO.**
  - A label in an IF or CASE branch is PLS-00375. "Statement ignored" is then reported at the THEN or ELSE which begins that branch.
  - A label in a loop or a block is not seen from outside it: PLS-00201.
  - A label which two statements have is PLS-00371.
- **Not done yet, and refused:** the cursor FOR loop of unit 10, and the cursor iteration controls of the iterator (LR 23, ch. 14, cursor_iteration_control).

## PL/SQL: functions of SQL in expressions on Oracle Database Free 23.26

The interpreter follows chapter 7 of the SQL Language Reference 23 for the character, numeric, NULL-related and regular expression functions which PL/SQL takes in its expressions. What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20 and 2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/functions.toml and sql_functions_more.toml.

- **Result types.** A CHAR argument gives a VARCHAR2, as the package STANDARD declares them, but COALESCE and NULLIF give the argument as it is: for `C CHAR(5) := 'ab'`, `UPPER(C) = 'AB'` and `NVL(C, 'x') = 'ab'` are FALSE, `COALESCE(C, 'x') = 'ab'` is TRUE.
- **Positions and lengths are rounded:** `SUBSTR('hello', 1.7, 2.9)` is `ell`, `LPAD('ab', 2.9)` is ` ab`, `ROUND(2.567, 1.9)` is 2.57.
- **Arguments which are not needed are not converted:** `NVL(1, 'x')` and `COALESCE(1, 'a')` are 1.
- **REMAINDER and BITAND.** REMAINDER is n - m*N, N the nearest integer to n/m with a half to the even one: `REMAINDER(11, 4)` is -1, `REMAINDER(11, 5)` is 1, `REMAINDER(5.5, 2)` is -.5, and `REMAINDER(5, 2)` is 1, `REMAINDER(7, 2)` is -1, `REMAINDER(-5, 2)` is -1. In a PL/SQL expression a divisor of zero is ORA-06502 without a detail (measured: `REMAINDER(11, 0)`), not ORA-01476. BITAND cuts its arguments toward zero and takes negative ones as two's complement: `BITAND(1.9, 2)` is 0, `BITAND(-1, 5)` is 5, `BITAND(-1, -5)` is -5.
- **ASCIISTR and UNISTR.** ASCIISTR writes each character outside ASCII as a backslash and four upper-case hexadecimal digits for its UTF-16 units (`ASCIISTR('aé日')` is `a\00E9\65E5`); UNISTR reads them back, and `\\` is one backslash.
- **Bytes, characters, UTF-16 units and code points.** The database character set is AL32UTF8 and NCHAR is AL16UTF16: `LENGTHB('é日a')` is 6, and LENGTHC, LENGTH2 and LENGTH4 are 3. SUBSTRB and INSTRB count bytes, SUBSTRC and INSTRC characters, SUBSTR2 and INSTR2 UTF-16 units, SUBSTR4 and INSTR4 code points; positions and lengths are rounded as the others (`SUBSTR2('é日a', 2.9, 1.2)` is `a`).
- **REVERSE** is a function of SQL, but the PL/SQL compiler of Oracle Database Free 23.26.4 does not know it: `REVERSE('abc')` in a PL/SQL expression is PLS-00201 "identifier 'REVERSE' must be declared" at its name.
- **Functions of SQL only.** DECODE and DUMP, named in "SQL Functions in PL/SQL Expressions", are PLS-00204 "function or pseudo-column 'X' may be used inside a SQL statement only" at the name of the function, with "Statement ignored" at the statement. The others of that list (BIN_TO_NUM, LNNVL, SYS_CONNECT_BY_PATH, WIDTH_BUCKET, COLLATION, NLS_COLLATION_ID, NLS_COLLATION_NAME) are not known to the PL/SQL compiler of Oracle Database Free 23.26.4: as REVERSE, each is PLS-00201 at its name.
- **Regular expression functions** (SQL Language Reference 23, ch. 7, "Regular Expression Functions"): REGEXP_LIKE, REGEXP_COUNT, REGEXP_INSTR, REGEXP_SUBSTR and REGEXP_REPLACE.
  - REGEXP_LIKE is a BOOLEAN in a PL/SQL expression; a match is leftmost-first, as Oracle's (`REGEXP_SUBSTR('abc', 'b|bc')` is `b`). The match parameters i, c, n, m and x are taken; another letter, or a pattern the engine here does not take, is refused.
  - A NULL argument gives NULL, except that a NULL pattern to REGEXP_REPLACE gives the source and a NULL replacement removes the match. A position or an occurrence below 1 is ORA-01428 "Argument N is out of range." at the line of the call, with its Help line; a return option or subexpression out of range is the same.
  - `REGEXP_COUNT('banana', 'an')` is 2; `REGEXP_INSTR('banana', 'an', 1, 2)` is 4, and with return option 1 the position after the first match is 4; `REGEXP_SUBSTR('banana', 'an.')` is `ana`; `REGEXP_REPLACE('banana', 'a(.)', '<\1>')` is `b<n><n>a`, and occurrence 0 in REGEXP_REPLACE replaces all.
- **Errors.**
  - ORA-06502 without a detail: `INSTR` with an occurrence of 0, `CHR(-1)`, `POWER(0, -1)`.
  - ORA-06502 "character to number conversion error" for a text which is no number where a number is wanted.
  - ORA-06502 "character string buffer too small" for a result longer than 32767 bytes.
  - PLS-00306 at the name of the function, with "Statement ignored", for a wrong number of arguments or a BOOLEAN argument, also `COALESCE` with one argument.
- **Not done yet, and refused:** the other functions of chapter 7 (TO_CLOB and the like; NLS_UPPER, NLS_LOWER, NLS_INITCAP, NLSSORT, the NLS_CHARSET_ functions, EXTRACT, the national character types, SOUNDEX, COMPOSE, DECOMPOSE, NCHR, CAST and the numeric and math functions are in the sections below, and the functions of dates in their own).

<a id="plsql-other-characters"></a>

## PL/SQL: characters other than ASCII in functions on Oracle Database Free 23.26

The interpreter follows chapter 7 of the SQL Language Reference 23 for UPPER, LOWER, INITCAP, ASCII, CHR, SUBSTRB, NEXT_DAY and the formats of ROUND and TRUNC of dates. The database character set is AL32UTF8 and NCHAR is AL16UTF16; what the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/character_sets.toml; the tables of case are made by crates/cobaltite-plsql/measure/case_map.sql and case_map.js.

- **The case of UPPER, LOWER and INITCAP is Oracle's, not Unicode's or Rust's.** Measured in PL/SQL on each code point from U+0001 to U+10FFFF but the surrogates, in VARCHAR2 and NVARCHAR2 (src/case_map.rs). A character becomes one character, never more (`UPPER('ß')` is `ß`, `UPPER('ǆ')` is `Ǆ`). The tables differ from the simple case of Unicode in about 100 code points: Oracle maps to upper case the letters of Unicode 17 such as U+16EA0 (to U+16EB8) and U+1F80 (to U+1F88), and does not map U+019B, U+023A, U+023E, U+023F, U+0240, U+0250 to 0252, U+025C, U+0261, U+0264 to 0266, U+026A to 026C, U+0271, U+027D, U+0282, U+0287, U+029D, U+029E. `LOWER('İ')` is `i`, and `UPPER('ı')` is `I`.
- **The database character set keeps a case which would make the character longer in AL32UTF8.** NVARCHAR2 has 1505 mappings to upper case and 1488 to lower; VARCHAR2 has the same but those which take a character of two bytes to three (`LOWER('Ⱥ')` is `Ⱥ`, NVARCHAR2 gives `ⱥ`; `UPPER('ɐ')` is `ɐ`, NVARCHAR2 gives `Ɐ`). The mapping to a shorter one stays in both (`UPPER('ⱥ')` is `Ⱥ`). The result is of the character set of the argument.
- **INITCAP of a word** is the upper case of its first character and the lower case of the rest; a word is a run of the word characters of the character set. In AL32UTF8 there are 234 ranges of them and in AL16UTF16 229: the letters with a case and the digits of Unicode, and no CJK ideograph (`INITCAP('éCOLE 日本a ǆX')` is `École 日本A Ǆx`). U+0380 to U+0382 change case in NVARCHAR2 and not in VARCHAR2.
- **ASCII** of a character is the number of its bytes in AL32UTF8, the first the highest (`ASCII('é')` is 50089, `ASCII('😀')` 4036991104), and in NVARCHAR2 the number of its UTF-16 units (`ASCII(N'é')` is 233, `ASCII(N'😀')` 3627933184).
- **CHR above 127** is the bytes of the number, the first the highest, in AL32UTF8: `CHR(50089)` is `é`, `CHR(14844588)` is `€`, `CHR(4036991104)` is `😀`. The number is truncated (`CHR(127.6)` is 7F). Beyond 4294967295 or below 0 is ORA-06502; bytes which end in the middle of a character (`CHR(57986)` is C2A9 cut to two bytes) are ORA-29275 "partial multibyte character". Bytes which are no character of UTF-8 (`CHR(128)` is 80, `CHR(49729)` is C241) Oracle keeps as they are, which a text here cannot hold: refused.
- **SUBSTRB which cuts a character** gives a space for each of its bytes in the part taken; when the part begins in a character at one of the first three bytes of the text, the spaces go to the end of that character, beyond the length (`SUBSTRB('é日a', 4, 1)` is one space, `SUBSTRB('日', 2, 1)` is two, `SUBSTRB('a😀', 3, 1)` is three, `SUBSTRB('é日a', 1, 3)` is `é `). Measured on 1581 positions and lengths, which the model of src/functions.rs gives all.
- **SUBSTRB of NCHAR or NVARCHAR2** counts the bytes of AL16UTF16 and takes the whole units of two bytes: `SUBSTRB(N'é日a', 2, 3)` is `日`, `SUBSTRB(N'é日a', 2, 2)` is NULL. Measured on 1314 positions and lengths. Half of a character beyond U+FFFF, which Oracle keeps alone, is refused.
- **NEXT_DAY** reads the day in the case of LOWER: `'frİ'` is Friday, `'frı'` ORA-01846, though UPPER of ı is I; `'FRIé'` and `'SUNDAY日'` are taken, the three first letters being enough. A format of ROUND or TRUNC of a date with any character other than ASCII is ORA-01821 "date format not recognized", even one whose UPPER is ASCII (`'ıw'`, `'MMé'`).

<a id="plsql-national-functions"></a>

## PL/SQL: national character types, SOUNDEX, COMPOSE, DECOMPOSE, NCHR and CAST on Oracle Database Free 23.26

The interpreter follows the PL/SQL Language Reference 23, ch. 4 ("PL/SQL Data Types") for NCHAR and NVARCHAR2, and the SQL Language Reference 23, ch. 7 for SOUNDEX (p. 367), COMPOSE (p. 89), DECOMPOSE (p. 119), NCHR and CAST (Table 7-1 on p. 61). What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/national.toml and cast.toml.

- **NCHAR and NVARCHAR2.** The national character set is AL16UTF16, two bytes for each character: `LENGTHB` of an NVARCHAR2 `'ééé'` is 6, and of NCHAR(5) `'ab'` is 10. The size is in characters: NVARCHAR2(5) takes `'ééé'`, not `'abcdef'`. NCHAR is padded with blanks (`NCHAR(5) := 'ab'` has 5 characters), and `NCHAR(3) := ''` is three blanks. A value too long is ORA-06502 "character string buffer too small".
- **SOUNDEX** (SQL Language Reference 23, ch. 7, SOUNDEX, p. 367) takes the first ASCII letter in upper case and up to three digits: b, f, p, v are 1; c, g, j, k, q, s, x, z 2; d, t 3; l 4; m, n 5; r 6. An adjacent letter of the same digit is left out; a vowel, h, w, y or anything which is not an ASCII letter resets it. Digits fill to four characters: `SOUNDEX('Smith')` and `SOUNDEX('Smythe')` are S530, `'Ashcraft'` A226, `'Pfister'` P236, `'bib'` and `'b b'` B100. No ASCII letter gives NULL (`''`, `'123'`, `'é'`). An NVARCHAR2 gives an NVARCHAR2: `SOUNDEX(NVARCHAR2 'Robert')` is R163, and `LENGTHB(SOUNDEX(NVARCHAR2 'Robert'))` is 8.
- **COMPOSE** (ch. 7, COMPOSE, p. 89) is canonical composition of what it gets, without decomposing the input or reordering its marks: `'e'` + U+0301 is U+00E9; `'e'` + U+0301 + U+0323 is U+00E9 + U+0323; U+212B stays; and Hangul jamo U+1100 + U+1161 compose to U+AC00. An NVARCHAR2 gives an NVARCHAR2: `LENGTHB(COMPOSE(NVARCHAR2 'abc'))` is 6.
- **DECOMPOSE** (ch. 7, DECOMPOSE, p. 119) is NFD, or NFKD with `'COMPATIBILITY'`: `'é'` is `'e'` + U+0301, `'Å'` is `'A'` + U+030A, `'ﬁ'` (U+FB01) stays in canonical form and is `'fi'` with COMPATIBILITY, `'²'` stays and is `'2'` with COMPATIBILITY. Combining marks are ordered by canonical class: `DECOMPOSE('é' + U+0323)` is `'e'` + U+0323 + U+0301. An NVARCHAR2 gives an NVARCHAR2 (`LENGTHB(DECOMPOSE(NVARCHAR2 'é'))` is 4). A NULL or unknown form is ORA-06502 without a detail.
- **NCHR** (ch. 7, NCHR) returns an NVARCHAR2 of the UTF-16 unit of its number after cutting the fraction toward zero, of its low 16 bits: `NCHR(65)` is `'A'` (`LENGTHB` 2), `NCHR(26085)` is `'日'`, `NCHR(131137)` is `'A'`, `NCHR(65.9)` is `'A'`. A negative number is ORA-06502 without a detail, with ORA-06512 at "SYS.STANDARD", line 563 before that of the statement.
- **CAST** (ch. 7, CAST, Table 7-1, "Allowed Conversions for CAST", p. 61). In PL/SQL the type has no length, precision or scale: `CAST('1' AS VARCHAR2(10))` is PLS-00103 at the parenthesis, where Oracle adds that "," was substituted for "(" to continue. A CAST which Oracle does not take is PLS-00382 "expression is of wrong type" at the operand, with "Statement ignored" at the statement: the same text family (VARCHAR2, CHAR, NVARCHAR2, NCHAR), the same TIMESTAMP or interval type, RAW from a number, PLS_INTEGER, a DATE from a number or a number from a DATE.
  - Numbers, texts and BOOLEANs: `CAST(123 AS VARCHAR2)` and `CAST(123 AS CHAR)` are `'123'`; `CAST(TRUE AS NUMBER)` is 1, `CAST(FALSE AS NUMBER)` 0; `CAST(TRUE AS VARCHAR2)` is `'TRUE'`; `CAST(0 AS BOOLEAN)` and `CAST(0.0 AS BOOLEAN)` are FALSE, `CAST(2 AS BOOLEAN)` and `CAST(-1 AS BOOLEAN)` TRUE. A text is trimmed of spaces and in any case TRUE, YES, ON, T, Y, 1 or FALSE, NO, OFF, F, N, 0; anything else is ORA-06502 without a detail. `CAST(NULL AS BOOLEAN)` compiles and is NULL.
  - Characters: `CAST(123 AS NCHAR)` and `CAST(123 AS CHAR)` are in the database character set (`LENGTHB` 3), where `CAST(123 AS NVARCHAR2)` is in the national character set (`LENGTHB` 6); they are not padded.
  - Dates and timestamps: a DATE to VARCHAR2 is in NLS_DATE_FORMAT (`02-JAN-24`); `CAST(TIMESTAMP '2024-01-02 03:04:05.6' AS DATE)` drops the fraction; a TIMESTAMP to VARCHAR2 is in NLS_TIMESTAMP_FORMAT with nine digits of the fraction (`02-JAN-24 03.04.05.600000000 AM`); a text is read in the default formats. DATE to DATE is allowed; TIMESTAMP to TIMESTAMP is PLS-00382.
  - Intervals and RAW: a text is read as an interval (`'2-3'` as INTERVAL YEAR TO MONTH, `'1 02:03:04'` as INTERVAL DAY TO SECOND); `CAST('123' AS RAW)` is `0123` (LENGTH 4), `CAST('abc' AS RAW)` is `0ABC`, a text which is not hexadecimal is ORA-06502 "hex to raw conversion error", and a RAW to VARCHAR2 is its hexadecimal characters.

<a id="plsql-nls-functions"></a>

## PL/SQL: NLS functions and EXTRACT on Oracle Database Free 23.26

The interpreter follows the SQL Language Reference 23, ch. 7, for NLS_UPPER, NLS_LOWER, NLS_INITCAP, NLSSORT, NLS_CHARSET_NAME, NLS_CHARSET_ID, NLS_CHARSET_DECL_LEN and EXTRACT (datetime), and ch. 3 for the NLS parameters. The session of Oracle AI Database 26ai Free 23.26.4 has NLS_SORT=BINARY, NLS_LANGUAGE=AMERICAN and the database character set AL32UTF8; what the pages leave open was measured on it (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/nls_functions.toml and extract.toml.

- **NLS_UPPER, NLS_LOWER, NLS_INITCAP.** Each character is mapped to its simple case, one character for one: `NLS_UPPER('aBc é ß 日 ς İ ı µ')` is `ABC É ß 日 Σ İ I Μ` (ß stays ß), `NLS_LOWER('İ ẞ')` is `i ß`, and NLS_INITCAP starts a word after any character which is no letter or digit (`NLS_INITCAP('hello-world foo_bar 1st')` is `Hello-World Foo_Bar 1st`). The NLS_SORT of the second argument does not change the result, also TURKISH (`NLS_UPPER('i ı I İ', 'NLS_SORT=TURKISH')` is `I I I İ`). A number or a DATE is converted to text first; a NULL first argument gives NULL, and a NULL second argument is as none.
- **The nlsparam.** It is `NLS_SORT = sort`, in any case and with spaces around it. The sort is a value of V$NLS_VALID_VALUES without a space, or one with `_CI` or `_AI` after it (BINARY_CI, GENERIC_M_CI). Any other text is ORA-06502 without a detail: `NLS_SORT=X`, `X_CI`, `BINARY_CI_AI`, `CANADIAN FRENCH`, `NLS_SORT=`, `NLS_LANGUAGE=AMERICAN`, and a bare `BINARY_CI`.
- **NLSSORT.** In PL/SQL its RAW goes into a text as its hexadecimal characters. With BINARY (also without nlsparam) it is the bytes of the text in AL32UTF8 and a zero byte: `NLSSORT('abc')` is `61626300`, `NLSSORT('é')` is `C3A900`. BINARY_CI takes the simple lower case of each character first (`NLSSORT('ABC', 'NLS_SORT=BINARY_CI')` is `61626300`, É is `C3A900`, ß stays `C39F00`). NULL and the empty text give NULL. BINARY_AI (which removes accents and makes ß `ss`) and the linguistic sorts (`GENERIC_M` gives `01EA01EF01F4000002020200020202`), whose keys no page tells, are refused.
- **NLS_CHARSET_NAME and NLS_CHARSET_ID.** The 279 character sets of Oracle Free 23.26.4 with ids from 1 to 2002 (US7ASCII 1, WE8ISO8859P1 31, WE8MSWIN1252 178, JA16SJIS 832, ZHS16GBK 852, UTF8 871, AL32UTF8 873, AL16UTF16 2000, AL16UTF16LE 2002), measured with NLS_CHARSET_NAME of each id. An id is rounded half away from zero (873.4 is AL32UTF8, 873.5 is NULL) and a text is converted; an unknown id gives NULL. A name is found in any case but not with spaces (`'utf8'` is 871, `'AL32UTF8 '` NULL).
- **NLS_CHARSET_DECL_LEN.** The bytes divided by two, truncated, for AL16UTF16 (2000), and the bytes for every other character set; both numbers are truncated first (`NLS_CHARSET_DECL_LEN(11.9, 2000)` is 5, `(10, 2000.9)` is 5). An id of no character set (0, 99999, 2001.9) or a negative number is ORA-01760 "illegal argument for function" with ORA-06512 at "SYS.STANDARD", line 264.
- **Not known to PL/SQL.** NLS_CHARSET_MAX_LEN, as NLS_COLLATION_ID and NLS_COLLATION_NAME, is PLS-00201 at its name in a PL/SQL expression.
- **EXTRACT (datetime).** YEAR, MONTH and DAY of a DATE; also HOUR, MINUTE and SECOND of a TIMESTAMP, SECOND with its fraction (`6.123456789`); YEAR and MONTH of an INTERVAL YEAR TO MONTH; DAY, HOUR, MINUTE and SECOND of an INTERVAL DAY TO SECOND. Every field of a negative interval is negative (`EXTRACT(HOUR FROM INTERVAL '-4 5:6:7.89' DAY TO SECOND)` is -5). A NULL variable gives NULL. A field which the value has not is PLS-00656 "field 'HOUR' not available in input argument" at the field, also for the literal NULL, without "Statement ignored"; a number or a text is PLS-00306 "wrong number or types of arguments in call to ' SYS$EXTRACT_FROM'" at EXTRACT. TIMEZONE_HOUR and the other time zone fields are PLS-00656 for a TIMESTAMP without a time zone, which are not done yet.
- **Not done here.** USER, UID and SYS_CONTEXT need the session of the database; DBTIMEZONE, SESSIONTIMEZONE and TZ_OFFSET the time zones, which the interpreter has not; DECODE and DUMP are of SQL only (PLS-00204).

<a id="plsql-binary-float"></a>
## PL/SQL: BINARY_FLOAT and BINARY_DOUBLE on Oracle Database Free 23.26

The interpreter follows LR 23, ch. 3 ("BINARY_FLOAT and BINARY_DOUBLE Data Types", Table 3-1), the SQL Language Reference 23, ch. 2 ("Floating-Point Numbers", "Numeric Precedence"), ch. 6 (floating-point conditions) and ch. 7 (TO_BINARY_FLOAT, TO_BINARY_DOUBLE, NANVL, TO_CHAR). The values are IEEE 754 single and double precision. What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21); the cases are in crates/cobaltite-plsql/tests/cases/binary_float.toml.

- **Text form.** A value as a VARCHAR2 (assignment, `||`, TO_CHAR without a format, a text bind) has 9 significant digits (BINARY_FLOAT) or 17 (BINARY_DOUBLE), without zeros at the end but one after the point, and an exponent of a sign and three digits: `1.5f` is `1.5E+000`, `0.1d` `1.0000000000000001E-001`, `0.1f` `1.00000001E-001`, `2d` `2.0E+000`. Zero of either sign is `0`; NaN is `Nan`, the infinities `Inf` and `-Inf`. A text form longer than its VARCHAR2 is ORA-06502.
- **Literals and types.** `1.5f` and `2d` (also F and D); one beyond the range of its type or too small to be other than zero is PLS-00569 (`1e39f`, `1e-46f`, `1e309d`). A size (`BINARY_DOUBLE(10)`) is PLS-00566. SIMPLE_FLOAT and SIMPLE_DOUBLE are NOT NULL (PLS-00218 without a value).
- **Constants.** The twelve of Table 3-1: `BINARY_FLOAT_MAX_NORMAL` is `3.40282347E+038`, `BINARY_FLOAT_MAX_SUBNORMAL` `1.17549421E-038`, `BINARY_DOUBLE_MAX_SUBNORMAL` `2.2250738585072009E-308`, `BINARY_DOUBLE_MIN_SUBNORMAL` `4.9406564584124654E-324`.
- **Arithmetic.** IEEE arithmetic without an error: `1d/0` is `Inf`, `0d/0` `Nan`, `1e308d*10` `Inf`. The result is BINARY_DOUBLE if an operand is one, else BINARY_FLOAT (`1.5f + 1`), and `**` is BINARY_DOUBLE. MOD keeps the sign of the dividend, and `MOD(7d, 0)` is 7.
- **Comparisons.** In the higher type of the two: `0.1f = 0.1` and `0.1d = 0.1` are TRUE, `0.1f = 0.1d` FALSE. NaN is above every value and equal to itself, and -0 equals 0.
- **IS NAN and IS INFINITE.** A NUMBER is neither (`1 IS NAN` is FALSE). A text is converted to a NUMBER (`'NaN' IS NAN` is ORA-06502 "character to number conversion error"). A DATE is PLS-00306 "wrong number or types of arguments in call to 'IS NAN'".
- **To NUMBER and PLS_INTEGER.** A NUMBER gets the decimal of the 17 or 9 digits (`0.1d` is .10000000000000001, `0.1f` .100000001), and zero below 1.0E-130 (`1e-300d`). A PLS_INTEGER gets the even integer of a half (`2.5d` is 2, `3.5d` 4). Beyond PLS_INTEGER before the rounding is ORA-01426 (`2147483647.4d`). NaN is ORA-06502.
- **From NUMBER and text.** The nearest value, an infinity beyond the range and zero below it (`BINARY_FLOAT := 1e39` is `Inf`, `:= 1e-46` 0). A NUMBER goes to BINARY_FLOAT through its BINARY_DOUBLE (`1.0000000596046447753906251` is 1.0). A text may have blanks around it, and `NaN`, `INF` and `INFINITY` in any case, with a sign before the infinities. Any other text is ORA-06502 without a detail (`'1,5'`, `'  '`).
- **Functions.** TO_BINARY_FLOAT and TO_BINARY_DOUBLE take a number, a text (with a format, read as TO_NUMBER reads it) and a BOOLEAN (1 or 0); a DATE is PLS-00306. NANVL gives the second argument when the first is NaN, in the higher type of the two (`NANVL(1, NULL)` is 1, `NANVL(BINARY_FLOAT_NAN, '1')` `1.0E+000`, a text which is no number ORA-06502). TO_CHAR with a format formats the NUMBER of the value; NaN and the infinities are `#` over the width of the format plus one, and 64 of them for TM9. TO_NUMBER is the NUMBER of the value.
- **Dates.** A DATE plus a BINARY_DOUBLE adds its days (`+ 0.1d` is 02:24:00). NaN is ORA-06502, an infinity ORA-01841.
- **Static SQL.** A variable of either type goes to the statement as its text form inside TO_BINARY_FLOAT or TO_BINARY_DOUBLE, so it is of its type there (`SELECT bd + 1 INTO v FROM DUAL` with `bd := 0.1d` is `1.1000000000000001E+000`). A column of either type comes as its text form, which gives the value back exactly. SELECT INTO a NUMBER of a NaN is ORA-03087 "unable to convert BINARY_FLOAT or BINARY_DOUBLE NaN (Not a Number) value to NUMBER", of an infinity ORA-01426. DBMS_SQL describes BINARY_FLOAT as type 100 (4 bytes) and BINARY_DOUBLE as 101 (8 bytes).
- **Refused.**
  - An infinity or a value of 1.0E+126 or more into a NUMBER: Oracle gives no error but a NUMBER which it shows as `~` (`NUMBER := BINARY_DOUBLE_INFINITY`, `:= 1e300d`, `TO_NUMBER(BINARY_DOUBLE_INFINITY)`). So TO_CHAR with a format of such a value is refused too, although Oracle formats it (`TO_CHAR(1e300d, '9.9EEEE')`).
  - The other SQL functions of either type, whose results are of that type (`SQRT(2d)` is `1.4142135623730951E+000`, `ROUND(2.5d)` `2.0E+000`).
  - CAST to or from either type.
  - TO_NUMBER of either type with a format; a TME format in TO_NUMBER.
  - BULK COLLECT of their columns, and their texts `Nan`, `Inf` and `-Inf` into a NUMBER other than by SELECT INTO, whose error depends on the type of the column.
  - Either type in USING of dynamic SQL.

<a id="plsql-math-functions"></a>

## PL/SQL: the numeric and math functions on Oracle Database Free 23.26

The interpreter follows SQL Language Reference 23, ch. 7, "Single-Row Functions", and its "Numeric Functions": ABS, CEIL, FLOOR, MOD, REMAINDER, POWER, ROUND, SIGN, TRUNC, SQRT, EXP, LN, LOG, GREATEST, LEAST, SIN, COS, TAN, ASIN, ACOS, ATAN, ATAN2, SINH, COSH and TANH (and LR 23, ch. 2, "SQL Functions in PL/SQL Expressions"). What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/arithmetic_functions.toml, functions.toml, number.toml and sql_functions_more.toml.

- **Accuracy.** The manual gives 38 decimal digits for most numeric functions, 36 for the transcendental functions (COS, COSH, EXP, LN, LOG, SIN, SINH, SQRT, TAN and TANH) and 30 for ACOS, ASIN, ATAN and ATAN2. Oracle Free 23.26.4 returns 40-digit NUMBERs whose last digits are its own noise (measured: `EXP(2)` ends `...78132` where its value is `...781318`, `SIN(1)` ends `...9996233` where its value is `...9996226`); the interpreter computes with 220 decimal digits and rounds half away from zero to NUMBER (`EXP(2)` is `...781318`, `SIN(1)` is `...9996226`). The cases round to 30 decimal places where those digits differ, or use values whose 40 digits agree (`SQRT(2)`, `SQRT(3)`, `EXP(1)`, pi).
- **NULL and conversion.** A NULL argument gives NULL in every function, also GREATEST and LEAST. A text argument is converted to NUMBER (`SQRT('4')` is 2, `LOG('10', '100')` is 2); a text which is no number is ORA-06502 "character to number conversion error" at the line of the call; a DATE argument to a numeric function is PLS-00306 at the name of the function (`SQRT(DATE '2020-01-01')`), and a BOOLEAN too.
- **Domain errors in PL/SQL.** In a PL/SQL expression Oracle raises ORA-06502, not the ORA-01428 of SQL: SQRT of a negative number, LN of zero or a negative number, LOG with a base of 1, 0 or below, or a value of 0 or below, POWER of 0 to a negative fraction and of a negative number to a fraction, REMAINDER with a divisor of zero (without a detail), and ASIN or ACOS outside -1 to 1 and ATAN2(0, 0). ASIN, ACOS and ATAN2 raise ORA-06502 with ORA-06512 at "SYS.STANDARD" line 309, 303 and 315; the others have no package line. Uncaught, each has ORA-06512 at the line of the call and the Help line.
- **POWER and `**` with a fractional exponent.** Oracle computes a fractional exponent by exp(e * ln(n)) without rounding to the nearest digit: `POWER(4, 0.5)` is 1.999...99 and `POWER(9, 0.5)` is 3.000...01 there, and `2**0.5` ends ...7855 where the square root of 2 ends ...7857. The interpreter computes exp and ln with 220 digits and rounds to NUMBER (2, 3, ...7857), within the accuracy of the manual; cases round to 30 decimal places. `POWER(0, 0.5)` is 0; `POWER(10, 127)` and `POWER(2, 1000)` are ORA-06502 in PL/SQL (SQL gives ORA-01426 for POWER(10,127)).
- **REMAINDER.** n - m*N, with N the nearest integer to n/m, a half to the even one: measured `REMAINDER(5, 2)` is 1, `REMAINDER(7, 2)` is -1, `REMAINDER(-5, 2)` is -1, `REMAINDER(5, -2)` is 1. A divisor of zero is ORA-06502 without a detail.
- **Overflow, and large arguments of SIN and COS.** The manual says a result of 1.0 x 10^126 or more is an error (ORA-01426); Oracle Free's PL/SQL returns a corrupted NUMBER there without raising (measured: `EXP(300)` and `TANH(1e100)` compare greater than 1e125 and print `~`), and the interpreter gives ORA-01426 per the manual; the `EXP(300)` case has `oracle = false`. Oracle reduces an angle of 1e20 with too few digits (SIN(1e20) is `-0.6452512852657808442748...` there, against the true `-0.6452512852657808442058...`), and gives sin(1) for SIN(1e40); the interpreter reduces with 220 digits of pi, and the SIN(1e20) and SIN(1e40) cases have `oracle = false`. LN loses relative precision close to 1 too (measured: LN(1 - 1e-38) is -1.5267...e-38 there, against -1e-38), and its case has `oracle = false`.
- **ROUND, TRUNC and the functions already tested.** ROUND and TRUNC of a number follow the cases of functions.toml; ROUND and TRUNC of a date remain as in the date functions section. GREATEST and LEAST take the type of their first argument: measured `LEAST('10', 9)` is `'10'` as text, where `LEAST(2, '10')` is 2 as a number.

<a id="plsql-date-functions"></a>

## PL/SQL: functions of dates on Oracle Database Free 23.26

The interpreter follows chapter 7 of the SQL Language Reference 23 for ADD_MONTHS, LAST_DAY, MONTHS_BETWEEN, NEXT_DAY and the ROUND and TRUNC date functions (Table 7-19, "ROUND and TRUNC Date Functions"). What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20 and 2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/date_functions.toml.

- **Arguments and results.**
  - A date argument is a DATE, a TIMESTAMP or a text which the default format reads; a number is a NUMBER or a text (measured: `ADD_MONTHS(1, 1)`, `ADD_MONTHS(DATE '2020-01-01', DATE '2020-01-01')`, `ADD_MONTHS(DATE '2020-01-01', INTERVAL '1' DAY)`, `LAST_DAY(1)`, `MONTHS_BETWEEN(DATE '2020-01-01', 1)` and `NEXT_DAY(1, 'MON')` are PLS-00306 at the name of the function, with "Statement ignored"), and the other arguments are not BOOLEAN. A DATE given as the day of NEXT_DAY or as the format of ROUND compiles and is converted to text where it runs: `NEXT_DAY(DATE '2020-01-01', DATE '2020-01-01')` is ORA-01846, and `ROUND(date, date)` ORA-01821 (refused below with the other formats).
  - ADD_MONTHS, LAST_DAY, NEXT_DAY and ROUND and TRUNC of a TIMESTAMP give a DATE: the fraction of their second is dropped (`ADD_MONTHS(TIMESTAMP '2020-01-31 01:02:03.5', 1)` is 2020-02-29 01:02:03), and ROUND and TRUNC do not count it (`ROUND(TIMESTAMP '2020-01-01 11:59:59.6', 'DD')` is 2020-01-01 00:00:00, and with 'MI' that minute).
  - A NULL argument gives NULL; a NULL or empty format of ROUND and TRUNC is ORA-01899 (below).
- **ADD_MONTHS.** The number of months is truncated toward zero (1.9 is 1, -1.9 is -1). A date on the last day of its month, or a day which the month has not, gives the last day of the month (`ADD_MONTHS(DATE '2020-01-31', 1)` is 2020-02-29, `ADD_MONTHS(DATE '2020-02-29', 1)` is 2020-03-31, `ADD_MONTHS(DATE '2020-04-30', -2)` is 2020-02-29); another day keeps its number (`ADD_MONTHS(DATE '2020-02-28', 1)` is 2020-03-28). The time is kept, and `ADD_MONTHS(DATE '1582-10-15', -1)` is 1582-09-15.
- **LAST_DAY** gives the last day of the month, with the time; `LAST_DAY(DATE '1582-10-01')` is 1582-10-31.
- **MONTHS_BETWEEN.** Whole months if the days of the two dates are the same or both are the last day of their month (`2020-03-15` and `2020-01-15` are 2; `2020-03-31` and `2020-02-29` are 1); otherwise the whole months and the rest of the days counted in months of 31 days, with the times (`2020-03-15` and `2020-02-01` are 1.4516129032258064516129032258064516129; 2020-03-15 12:00:00 and 2020-01-15 are 2). The number has the digits of Oracle, and its sign is that of the first date less the second.
- **NEXT_DAY.** The first day after the date which has that day of the week; the same day is a week later (2020-01-31, a Friday, with 'fri' is 2020-02-07). The name is that of NLS_DATE_LANGUAGE AMERICAN, the default; its first three letters are enough, in any case, and what follows them is not read: 'fri', 'Friday ', 'FRIDAYX', 'FRIX' and 'THURSDAYS' are taken, and a CHAR value with trailing spaces too. Two letters or a number are ORA-01846. The time is kept.
- **ROUND and TRUNC of a date.** The format is read in any case; without one it is DD. The formats are those of Table 7-19 of the SQL Language Reference 23: CC and SCC; SYYYY, YYYY, YEAR, SYEAR, YYY, YY and Y; IYYY, IYY, IY and I; Q; MONTH, MON, MM and RM; WW; IW; W; DDD, DD and J; DAY, DY and D; HH, HH12 and HH24; MI. NULL or '' is ORA-01899 (bad precision specifier), and a format with a space after it is ORA-01898 (too many precision specifiers in date format model), as a CHAR(4) 'MM' has a space. Other texts are refused, as the pages do not tell what Oracle does with them: measured, ' MM' is ORA-01899, 'XX' (and a DATE as the format) ORA-01821, and 'MMDD' ORA-01898.
  - ROUND rounds up at the half: noon for DD, half an hour for HH, half a minute for MI; on the 16th of a month for MM; for Q, on the 16th of its second month and from the first day of its third month; on 1 July for a year; and in the 51st year of a century, whose first year is 1 (2051-01-01 is 2101-01-01, and 2050-12-31 is 2001-01-01).
  - The weeks round up after three and a half days, counted with the time (2021-01-07 12:00:00 to IW is 2021-01-11, 11:59:59 is 2021-01-04; 2021-08-18 12:00:00 to D is 2021-08-22). WW counts from 1 January, IW from Monday, W from the first day of the month, and DAY, DY and D from Sunday (NLS_TERRITORY AMERICAN, the default). TRUNC goes to the first day of the unit.
  - For IYYY, IYY, IY and I, ROUND goes from July of the year to the ISO year of the next year, else to the ISO year of the date (`ROUND(DATE '2021-01-01', 'IYYY')` is 2019-12-30, `ROUND(DATE '2020-12-31', 'IYYY')` is 2021-01-04, `ROUND(DATE '2027-01-02', 'IYYY')` is 2025-12-29, `ROUND(DATE '2015-06-30', 'IY')` is 2014-12-29).
  - Dates before 1583 (Julian calendar) and results after 9999 or before the year 1 are refused: measured, `TRUNC(DATE '0001-01-01', 'IW')` is 0001-12-27, and `ADD_MONTHS(DATE '9999-12-01', 1)` and `ROUND(DATE '9999-12-31', 'YYYY')` give a date which Oracle shows as ORA-01801 in TO_CHAR and with no error before.
  - ROUND of a date in a week cut short by the end of the year (WW) or of the month (W) is refused, because Oracle Database Free 23.26 gives it otherwise from call to call: measured in one block, `ROUND(DATE '2020-12-31', 'WW')` was 2020-12-30 and 2021-01-01, and `ROUND(TO_DATE('2021-01-31 23:00:00', 'YYYY-MM-DD HH24:MI:SS'), 'W')` was 2021-01-29 and 2021-02-01. TRUNC, and ROUND in a whole week, are the same each time.

<a id="plsql-subprograms"></a>

## PL/SQL: local subprograms on Oracle Database Free 23.26

The interpreter follows chapter 8 of the PL/SQL Language Reference 23 (Subprograms, Subprogram Declaration, Forward Declaration, Subprogram Parameters, Overloading Subprogram Names, RETURN Statement) for PROCEDURE and FUNCTION in the declare section of a block. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/subprograms.toml.

- **The declare section.** Items (variables, types, exceptions and pragmas) come before the subprograms; a variable, a type or an exception after a subprogram is PLS-00103, expecting "begin function pragma procedure" (measured).
- **Parameters.**
  - An IN parameter which is a variable of the caller is that variable: a procedure which changes an outer variable is seen through its IN parameter (`v := 5` in `q(y IN NUMBER)` makes `y` 5). OUT and IN OUT are copies: the changes of an IN OUT parameter are seen in the caller after the return and not during the call; an OUT parameter is NULL at first and may be read.
  - An argument of an OUT or IN OUT parameter must be a variable which is not constant: a literal, an expression, a constant or an IN parameter is PLS-00363 at the argument, with the text Oracle shows ('1', '+(1, 2)', 'C', 'Y').
  - OUT and IN OUT may not have default expressions: PLS-00230 at the parameter, with no Statement ignored.
  - A wrong number or type of arguments is PLS-00306 at the call; a parameter given twice (by name, or by position and by name) PLS-00703 at the call; a positional argument after a named one PLS-00312 at the argument; a named argument which is no parameter PLS-00306. A function called as a statement is PLS-00221 at the call, and a procedure used as a value PLS-00222 at its name. A function without parameters, or whose parameters all have defaults, is its value without parentheses; one with a required parameter without parentheses is PLS-00306 (measured).
  - A default expression is evaluated where the call gives no argument.
- **Return.** `RETURN;` in a function is PLS-00503 at RETURN and has no Statement ignored; `RETURN` with a value in a procedure or in the anonymous block is PLS-00372 at RETURN with Statement ignored; `RETURN;` in the anonymous block ends it (measured). A value of another type is PLS-00382 at the value (measured: RETURN TRUE in a function returning NUMBER); a value which does not convert is ORA-06502 at the RETURN line, "character to number conversion error" (measured: RETURN 'abc').
- **Names and declarations.**
  - A forward declaration is paired with its body by its signature; one without a body is PLS-00328 at its name, with no Statement ignored. A second declaration of a name in the same block is PLS-00305 at the second declaration, with "PL/SQL: Item ignored" and the line of the first.
  - A subprogram declared later in the same declare section is not seen from an earlier one: a call of it is PLS-00313 ("'Q' not declared in this scope"); a call of a name declared nowhere is PLS-00201 ("identifier 'Q' must be declared"), in the anonymous block or in a procedure.
  - The name after END must be that of the subprogram: PLS-00113 at it ("END identifier 'Q' must match 'P' at line 2, column 13").
  - Overloads: see the next section but one, "PL/SQL: overloaded subprograms on Oracle Database Free 23.26".
- **Errors.**
  - An error of a subprogram which no handler takes adds the ORA-06512 line of each call: the raise, the call in the caller, and so on (measured: lines 4, 8 and 11). `RAISE;` in a handler of a subprogram puts its own line before the others, as in a block.
  - A function which ends without RETURN is ORA-06503, "PL/SQL: function returned without value", with the line of its last statement and then the line of the call (measured).
- **Not done yet, and refused:** NOCOPY parameters, OUT or IN OUT arguments which are a part of a record or a collection, and the forms of a subprogram declaration other than IS or AS with a body (DETERMINISTIC, LANGUAGE, EXTERNAL and the others).

<a id="plsql-stored"></a>

## PL/SQL: stored subprograms and packages on Oracle Database Free 23.26

The interpreter follows chapter 15 of the PL/SQL Language Reference 23 ("CREATE PROCEDURE Statement", "CREATE FUNCTION Statement", "CREATE PACKAGE Statement", "CREATE PACKAGE BODY Statement"), chapter 8 for their subprograms and chapter 7 ("Static SQL") for the statements of SQL of their bodies for the stored PROCEDUREs, FUNCTIONs and PACKAGEs which Pro*COBOL embeds (Pro*COBOL Programmer's Guide 23, 6-16, "Creating Stored Subprograms"), keeping them in the session of the connection which created them. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The tests are tests/sessions.rs of crates/cobaltite-plsql and the Pro*COBOL programs apps/cobaltite-cli/tests/oracle/stored.cbl and storedsql.cbl, which run on Oracle Database, with the answers, and with the interpreter beside it, and agree byte for byte.

- **What is kept.** CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PROCEDURE, FUNCTION, PACKAGE and PACKAGE BODY go to the interpreter of `plsql = "interpreter"`, with or without connect; DROP PROCEDURE, FUNCTION and PACKAGE [BODY] take them away, and CALL of SQL runs a stored procedure or function (the target of CALL ... INTO gets the value of a function).
- **Errors.**
  - CREATE without OR REPLACE of a name which is there is ORA-00955, "name is already used by an existing object".
  - DROP of one which is not there is ORA-04043, "Object NAME does not exist." (with its period). DROP PACKAGE BODY of a package without a body is the same.
  - CALL of a subprogram which is not there is ORA-06576, "not a valid function or procedure name".
  - A CREATE PACKAGE BODY without its spec is refused: Oracle compiles it with errors (PLS-00304 and PLS-00201) and keeps an invalid body.
- **Packages.**
  - The variables declared in the spec are its variables of the session, which the blocks see as `package.name` and which keep their values from block to block; the subprograms of the body see them by their names, and the types, exceptions and subprograms of the package.
  - CREATE PACKAGE BODY compiles every subprogram of the body against the declarations of the spec and the body together; a subprogram of the spec without a body is PLS-00328 as a forward declaration.
- **Statements of SQL.** A stored subprogram and a package body run the static SQL of a block (SELECT INTO, INSERT, UPDATE, DELETE, MERGE, COMMIT, ROLLBACK, SAVEPOINT) through the same path: with a connection the database parses and executes it, without one the answers of the description of the input do. The CREATE resolves each statement once, in the scope of the text of its CREATE, and each call runs that resolution. The names of PL/SQL in a statement (parameters, local variables, package variables of the package body) are its bind variables, by their names in the `with` of an answer as well; the targets of SELECT INTO may be package variables, and a package member's SQL reads and writes them. A package's types, exceptions and variables are those of the scope of its subprograms, in their PL/SQL, their handlers and their SQL. A VARCHAR2 or CHAR of a declaration or parameter without a length is taken: 32767 bytes and 1 (measured: DECLARE X VARCHAR2; and a parameter P_NAME IN VARCHAR2 compile on Oracle Database Free 23.26.4).
- **Not done yet, and refused:** NOCOPY parameters, AUTHID and the other clauses of CREATE besides OR REPLACE and EDITIONABLE, a package body without its spec, the packages and types of a schema other than the block's session, and of the static SQL what a block refuses (columns and variables of types other than those it takes, and BULK COLLECT of RETURNING INTO).

<a id="plsql-overloads"></a>

## PL/SQL: overloaded subprograms on Oracle Database Free 23.26

The interpreter follows chapter 8 of the PL/SQL Language Reference 23 ("Overloading Subprogram Names", "Overload Errors"), chapter 9 ("Static Subprogram References") and chapter 15 ("CREATE PACKAGE Statement", "CREATE PACKAGE BODY Statement") for several PROCEDUREs and FUNCTIONs of one name in a block, in a package specification and body, and among the stored subprograms of a session. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are crates/cobaltite-plsql/tests/cases/overloads.toml, run on Oracle as well; tests/sessions.rs and the Pro*COBOL program apps/cobaltite-cli/tests/oracle/overload.cbl check the packages and stored ones, the latter against Oracle Database and with the interpreter beside it.

- **What is an overload, and what is a duplicate.**
  - Two declarations of a name are different overloads when their parameter lists differ in the number of parameters or their types or modes, or when a FUNCTION and a PROCEDURE have the same list, or when two FUNCTIONs differ only in their return type. All these compile (measured).
  - Two declarations of the same kind, return type, parameter types and modes are a duplicate: PLS-00305 at the second, "previous use of 'P' (at line N) conflicts with this use". In a block or a package body it is followed by "PL/SQL: Item ignored"; in a package specification it ends the compilation ("PL/SQL: Compilation unit analysis terminated", at line 0, column 0).
  - Overloads which differ only in a mode (IN, OUT, IN OUT) or only in the return type compile, but every call of them is ambiguous: PLS-00307 (measured for IN vs OUT and OUT vs IN OUT with a variable and a literal, and for functions returning NUMBER and VARCHAR2).
- **How a call chooses.**
  - Only PROCEDUREs are considered in a statement and only FUNCTIONs in an expression; where both have the same parameter list, `P(1);` runs the procedure and `x := P(1);` the function (measured).
  - Each overload must take the arguments by position or by name (`name => value`) with defaults for those left out. A candidate using a default competes with one which does not: `P(X NUMBER)` and `P(X NUMBER, Y NUMBER := 2)` both match `P(1)`, which is PLS-00307.
  - Each argument has a rank for each parameter: 0 for the same type, 1 for a conversion within its family or a subtype, 2 for another implicit conversion; the overload with the lowest sum wins, and two with the same sum are PLS-00307 "too many declarations of 'P' match this call" at the call, with "PL/SQL: Statement ignored". No overload which takes the arguments is PLS-00306 "wrong number or types of arguments in call to 'P'".
  - The ranks measured:
    - `NUMBER` and `VARCHAR2`: `1` chooses NUMBER, `'a'` chooses VARCHAR2, a DATE chooses VARCHAR2, NULL is PLS-00307.
    - `PLS_INTEGER` (and `BINARY_INTEGER`) and `NUMBER`: `1` chooses PLS_INTEGER, `1.5` chooses NUMBER, `'1'` chooses NUMBER; PLS_INTEGER and INTEGER with `1` choose PLS_INTEGER.
    - `INTEGER` and `NUMBER` are one type for overloads: `1`, `1.5`, a NUMBER variable and an INTEGER variable are all PLS-00307 (measured).
    - `CHAR` and `VARCHAR2` are one type: a CHAR or VARCHAR2 variable, a literal, a number or NULL is PLS-00307 with overloads of both.
    - `DATE` and `TIMESTAMP`: a DATE literal chooses DATE, a TIMESTAMP literal TIMESTAMP, and a text `'2020-01-01'` is PLS-00307; with NUMBER and DATE a text is PLS-00307.
    - A BOOLEAN matches none of NUMBER and VARCHAR2: PLS-00306.
  - Named arguments follow the names of each overload: with `P(A NUMBER, B VARCHAR2)` and `P(A VARCHAR2, B NUMBER)`, `P(A => 1, B => 'x')` and `P(B => 'x', A => 1)` choose the first; with `P(A NUMBER := 1, B NUMBER := 2)` and `P(A NUMBER, B VARCHAR2)`, `P(A => 1, B => 2)` chooses the first and `P(B => 'x', A => 1)` the second. Overloads whose parameters all have defaults make `P;` PLS-00307, while `P(2)` and `P('b')` choose NUMBER and VARCHAR2.
  - Parameter modes do not take part in the choice: overloads which differ only in mode are PLS-00307 for every call, and a literal for an OUT parameter of a chosen overload is PLS-00363 at the argument, as with one subprogram.
- **Packages.**
  - A specification declares the overloads and the body defines each by its signature; an overload of the specification without its body is PLS-00323 at the declaration of the specification: "subprogram or cursor 'P' is declared in a package specification and must be defined in the package body". (SQL*Plus prints it as a warning with USER_ERRORS at the specification's name; a dynamic CREATE OR REPLACE PACKAGE BODY through EXECUTE IMMEDIATE raises ORA-24344, "A compilation error occurred while creating an object".)
  - A subprogram declared only in the body is private: the body and its subprograms call it, and a call from outside is PLS-00302 "component 'HIDDEN' must be declared" at the name in the package.
- **Stored subprograms of a session.** Oracle Database keeps one standalone subprogram of a name: a second CREATE with another parameter list replaces it with OR REPLACE (one object in USER_OBJECTS) and, without OR REPLACE, is ORA-00955 "name is already used by an existing object". The interpreter keeps the overloads of different signatures in the session (CREATE OR REPLACE adds one of a new signature and replaces the one of the same signature); without OR REPLACE a name which is there is ORA-00955 as on Oracle Database. Resolution is as above.
- **Not done yet, and refused:** the other parts of overloading not named here; NOCOPY, AUTHID, a package body without its spec, and the other refusals of subprograms.

## PL/SQL: exceptions on Oracle Database Free 23.26

The interpreter follows chapter 12 of the PL/SQL Language Reference 23 and the pages of chapter 14: Exception Declaration, Exception Handler, EXCEPTION_INIT Pragma, RAISE Statement, SQLCODE Function, SQLERRM Function. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20). The cases are in crates/cobaltite-plsql/tests/cases/exceptions.toml.

- **Where Oracle does otherwise than the manual.** The interpreter follows the manual, and each case is `oracle = false`.
  - An exception of a declaration of the outermost block: Example 12-16 shows it unhandled, "ORA-06512: at line 2". Oracle runs the handler of the same block (the example itself, measured). In a block in a block it goes to the enclosing block, as the manual tells.
  - RAISE_APPLICATION_ERROR with NULL as third argument: the manual replaces the stack unless it is TRUE. Oracle keeps it, as with TRUE.
  - EXCEPTION_INIT with -1000000: the manual allows only codes greater than -1000000. Oracle takes it. The interpreter refuses it, as no page tells what it does.
- **The error stack.**
  - The ORA-06512 line is that of the statement which raised the exception, where it begins: an error in the second line of an assignment is at the line of the assignment.
  - An exception goes through the blocks which do not handle it with that one line.
  - `RAISE;` adds its own line before the others: `ORA-06512: at line 8`, then `at line 5`.
  - An exception raised in a handler comes first, and the handled one with its lines follows. This holds for an exception of a block inside the handler and for `RAISE ZERO_DIVIDE` of the handled ZERO_DIVIDE.
  - RAISE_APPLICATION_ERROR with TRUE keeps the stack under it, and without it (or with FALSE) replaces it.
  - The errors -20000 to -20999 have no `Help:` line.
- **SQLCODE and SQLERRM.**
  - Outside a handler they are 0 and `ORA-0000: normal, successful completion`, also after a handler.
  - They are those of the innermost handler which runs, and come back to the outer one when an inner block's handler ends.
  - A user-defined exception without EXCEPTION_INIT is 1 and `User-Defined Exception`; unhandled it is ORA-06510.
  - SQLERRM gives at most 512 bytes. It keeps the detail of an error (`... value or conversion error: number precision too large`).
  - SQLERRM(n) takes a number or a text and rounds it (-1475.7 is ORA-01476). SQLERRM(NULL) is NULL, and -20000 to -20999 give `ORA-n: `.
  - The texts of SQLERRM(-code) of the predefined exceptions are those of Table 12-3, measured. DUP_VAL_ON_INDEX, INVALID_NUMBER and TOO_MANY_ROWS have empty inserts.
- **Errors of the compilation, and where Oracle tells them.**
  - `RAISE;` outside a handler is PLS-00367; RAISE of a variable PLS-00485 and of an undeclared name PLS-00201, at the name.
  - In handlers: OTHERS with other exceptions is PLS-00369, OTHERS not last PLS-00370, an exception in two handlers PLS-00483. These are at the WHEN. An undeclared name is PLS-00201 at the name, and a variable PLS-00485 where the variable is declared. The same exception twice in one handler is no error.
  - The first of these handler errors ends the compilation in the outermost block. In a block which is a statement, it is "Statement ignored" at the block, and the compilation goes on.
  - EXCEPTION_INIT: of an exception declared after it, PLS-00109 at its name; of a variable, PLS-00704 where the variable is declared, which ends the compilation; of -1403, 0 or a positive code other than 100, PLS-00701 where the exception is declared.
  - SQLCODE with an argument, and SQLERRM with two or with a BOOLEAN, are PLS-00306 at the name. `SQLCODE := 1` is PLS-00321. An exception as the value of an assignment is PLS-00382.
  - GOTO from a handler to the body of its block, or from the body into a handler, is PLS-00375. GOTO from a handler to a label of an enclosing block is allowed (the manual says so).
- **Refused, as Oracle does what no page explains:**
  - An exception raised in a handler inside another handler: Oracle gave ORA-01422 alone, with another insert and no line.
  - DUP_VAL_ON_INDEX, INVALID_NUMBER and TOO_MANY_ROWS raised by RAISE and not handled: Oracle gave `... number of rows (1)` and no line.
  - SQLERRM of a code which is no error of Oracle (` 99999: non-ORACLE exception `), a message of RAISE_APPLICATION_ERROR over 2048 bytes, and an exception in an expression other than the value of an assignment.
- **The texts of release 23** are those of 26. The Error Help pages of 26ai (reference/oracle/database-error-help) list 26ai, 21c and 19c, and none for 23ai.

<a id="plsql-versions"></a>

## PL/SQL: the releases 19, 21, 23 and 26

The interpreter is for Oracle Database 19, 21, 23 and 26 (`kind = "oracle:V"`). Other releases are refused: the error help pages have the tabs of 26ai, 21c and 19c only, and the texts of 20c and of releases before 19 are not known. The texts of 19 and 21 were not measured on Oracle Database 19 or 21; they are those of the 19c and 21c tabs of the error help pages (docs.oracle.com/en/error-help/db/<error>/, fetched 2026-12-21) and of Database Error Messages 19 and 21 (reference/oracle/database-error-messages-19.pdf and database-error-messages-21.pdf). The texts of 23 and 26 are those of 26ai, measured on Oracle AI Database 26ai Free 23.26.4 (above).

- **Messages of 19 and 21.** The 19c and 21c tabs give the same texts to each other for the errors of the interpreter, and differ from 26ai for: ORA-00001, ORA-01001, ORA-01006, ORA-01008, ORA-01017, ORA-01410, ORA-01422, ORA-01428, ORA-01722, ORA-01830, ORA-01843, ORA-01898, ORA-04043, ORA-06502, ORA-06503, ORA-06513 and ORA-06532. `old_messages` in crates/cobaltite-plsql/src/run.rs gives them. The PL/SQL compiler messages (PLS-n) which the interpreter gives are the same in 19, 21 and 26ai; PLS-00854 to PLS-00863 are only of 21c (the extended iterators).
- **The `Help:` line** is only of 23 and 26: Database Error Messages 19 and 21 have no such line, and the 19c and 21c tabs of the error help pages have none either.
- **ORA-03056 and ORA-03057** are in Database Error Messages 21 and not in 19. For Oracle Database 19 the interpreter refuses a compilation error which in 21 and 26 is ORA-03056 or ORA-03057, as no page tells what 19 gives.
- **Features of 21c not in 19.** The extended iterators of FOR came with Oracle Database 21c (PL/SQL Language Reference 21, 1.1.1 and 5.2.2): stepped ranges (`BY`), single expression controls and `REPEAT`, collection controls (`VALUES OF`, `INDICES OF` and `PAIRS OF`), the stopping predicate `WHILE` and the skipping predicate `WHEN`, `MUTABLE` and `IMMUTABLE`, explicit iterand types, several controls, and a cursor variable or `REVERSE` in a cursor iteration control. Oracle Database 19 has only `FOR index IN [REVERSE] lower_bound .. upper_bound` and the cursor FOR loop of an explicit cursor or a query, which cannot be a cursor variable and has no `REVERSE` (PL/SQL Language Reference 19, FOR LOOP Statement, Cursor FOR LOOP Statement, Restrictions on Cursor Variables). The `OTHERS` selector of a qualified expression came with Oracle Database 21c, release 21.3 (PL/SQL Language Reference 21, 1.1.2; 19, `qualified_expression ::=`). For Oracle Database 19 the interpreter refuses a block which uses any of these: its syntax error of 19 is in no page and was not measured.
- **Reserved words** are the same 85 words in 11.2 to 26 (crates/cobaltite-plsql-base/src/reserved.rs; PL/SQL Language Reference 19, 21, 23 and 26, Table D-1).
- **Not measured.** Oracle Database 19 and 21 were not run here. The texts of 19 and 21 and the PLS-00103 of their parsers are therefore not measured; what a block refused for 19 gives in Oracle Database 19 is not reproduced. The lines of `SYS.DBMS_OUTPUT` and `SYS.DBMS_RANDOM` in ORA-06512 are those measured on 26ai.
- Tests: crates/cobaltite-plsql/tests/versions.rs, and `a_description_with_a_database` (crates/cobaltite-description).

<a id="plsql-static-sql"></a>
## PL/SQL: static SQL on Oracle Database Free 23.26

The interpreter follows chapter 7 of the PL/SQL Language Reference 23 (Description of Static SQL, Implicit Cursors), SELECT INTO Statement of chapter 14 and Appendix B (PL/SQL Name Resolution). What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20). The cases are in crates/cobaltite-plsql/tests/cases/sql.toml; the interpreter runs them with its SQL on the same database, and agrees with Oracle in each.

- **Names.** A column hides a variable of its name (`WHERE N = N` is true for each row). A variable which is no column, also one with the label of its block (`B.N`), is a bind variable.
  - The interpreter has the database parse each statement with DBMS_SQL.PARSE, and makes a name a bind variable where the database tells ORA-00904, or ORA-00984 (`VALUES (K, T)`), at it.
- **SELECT INTO.**
  - No row: ORA-01403 with the line where the statement begins; the target is as it was, SQL%ROWCOUNT 0.
  - More than one row: unhandled, `ORA-01422: exact fetch returned more than the requested number of rows (1)` without an ORA-06512 line; handled, the target has the first row, SQL%ROWCOUNT is 1, and SQLERRM has the empty insert.
  - A text into a NUMBER which it is not, or into a VARCHAR2 too short, is ORA-06502 as in an assignment; a DATE into a VARCHAR2 is in NLS_DATE_FORMAT (`31-JAN-24`).
  - A record target (`%ROWTYPE` or `TYPE RECORD`) gets the columns by position, converted as an assignment converts them: `SELECT NAME, ID, D INTO R` of a NUMBER, a VARCHAR2 and a DATE field with the columns of other types is ORA-06502 `character to number conversion error` at the line of the statement; a DATE column into a DATE field is read in NLS_DATE_FORMAT.
  - The fields of a record are as many as the columns of a SELECT INTO, and the targets of a scalar SELECT INTO as many as its columns: fewer columns are `PL/SQL: ORA-00913: too many values`, more are `PL/SQL: ORA-00947: not enough values`, at the token after the INTO list (`FROM`), with `PL/SQL: SQL Statement ignored` at the statement. A record with any other target of SELECT INTO is PLS-00494 at the statement, with `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause` at the record and SQL Statement ignored at the statement (measured on Oracle Free 23.26.4).
- **SQL%ROWCOUNT, SQL%FOUND, SQL%NOTFOUND, SQL%ISOPEN.**
  - Before the first statement: NULL, NULL, NULL, FALSE.
  - After INSERT, UPDATE, DELETE: the rows processed; FOUND is TRUE with rows.
  - After COMMIT, ROLLBACK, ROLLBACK TO and SAVEPOINT: 0, and FOUND is FALSE.
  - After an error of the database (ORA-00001): 0.
- **Errors of the database.** ORA-00001 comes with the ORA-03301 line of its details and the ORA-06512 line of the statement; SQLERRM has both lines, SQLCODE is -1, DUP_VAL_ON_INDEX handles it.
- **Errors of the compilation.**
  - ORA-00904 of a name: `PL/SQL: ORA-00904: "NN": invalid identifier` at the name, then `PL/SQL: SQL Statement ignored` where the statement begins; the compilation goes on with the next statement. DBMS_SQL gives the same message and place.
  - A constant as a target: PLS-00403; an undeclared target: PLS-00201. Each comes with `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause` at the target, and the statement is ignored.
  - `SQL%BOGUS`: PLS-00207 at the attribute, Statement ignored.
- **WITH, LOCK TABLE and SET TRANSACTION** (measured on 2026-12-21). DBMS_SQL.PARSE takes `WITH W AS (SELECT N FROM T) SELECT N FROM W` and DESCRIBE_COLUMNS gives its columns; it takes `LOCK TABLE T IN SHARE MODE` and `SET TRANSACTION READ ONLY` with no column.
  - `WITH ... SELECT ... INTO` gives its row and SQL%ROWCOUNT is 1; a variable of PL/SQL inside the WITH clause is a bind variable, as elsewhere.
  - LOCK TABLE: SQL%ROWCOUNT is 0 and SQL%FOUND FALSE.
  - SET TRANSACTION: SQL%ROWCOUNT is 0. As LR 23, 7-51 says, it must be first in a transaction: after an open transaction Oracle gives ORA-01453 "SET TRANSACTION must be first statement of transaction".
- **BULK COLLECT INTO** (LR 23, ch. 13, BULK COLLECT Clause, 13-26; measured on 2026-12-21). The cases are in sql.toml.
  - All the rows go into the collection; SQL%ROWCOUNT is their number. With no row no exception is raised: the collection is empty (COUNT 0), SQL%ROWCOUNT 0, SQL%FOUND FALSE and SQL%NOTFOUND TRUE.
  - The collection is replaced whole: an associative array loses the elements it had (a(5) and a(10) before two rows leave a(1) and a(2)); a null nested table is initialized.
  - The columns are converted to the element type as an assignment converts: a number into a collection of VARCHAR2, a text which is a number into one of NUMBER.
  - An associative array indexed by VARCHAR2 is PLS-00657 at the target, with `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause` at it and `PL/SQL: SQL Statement ignored` at the statement. A target which is no collection is refused by the interpreter, as Oracle's PLS-00497 comes at another place (the statement for a scalar, the target for a record).
- **RETURNING INTO** (LR 23, ch. 14, RETURNING INTO Clause, 14-157 to 14-160; measured on 2026-12-21). The cases are in sql.toml.
  - INSERT, UPDATE and DELETE with RETURNING expressions INTO variables put the values of the row into them, and SQL%ROWCOUNT is 1; a record target gets the fields of the row.
  - With no row the targets keep their values, SQL%ROWCOUNT is 0 and SQL%FOUND FALSE. A variable of PL/SQL in an expression of RETURNING is a bind variable.
  - More than one row: ORA-01422 `exact fetch returned more than the requested number of rows DML Returning: Too many rows` (the whole message, 99 characters), its changes are undone as those of a statement of PL/SQL which fails are, and the first row is in the targets. In its handler SQL%ROWCOUNT is 2 for UPDATE and DELETE, of two rows and of three, and 0 for MERGE; EXECUTE IMMEDIATE gives the same (measured on 2026-12-21 with Oracle AI Database 26ai Free 23.26.4, in SQL*Plus and in sql.toml and cursors.toml). Static MERGE with RETURNING INTO runs in Oracle 23.26.4 (measured) but stays refused by the parser.
  - At the compilation: an undeclared target is PLS-00201 and a constant is PLS-00403 at the target, each with `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause` at the target and `PL/SQL: SQL Statement ignored` at the statement; too few or too many targets for the expressions of RETURNING is ORA-00947 or ORA-00913 at the semicolon after the statement, with SQL Statement ignored at the statement, and the same for a record whose fields are not as many as the expressions.
  - A record among more than one target is PLS-00494 `coercion into multiple record targets not supported` at the DML statement, with `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause` at the first target and SQL Statement ignored at the DML statement (measured on 2026-12-21 with Oracle AI Database 26ai Free 23.26.4):
    - the same for `INTO r, x`, `INTO x, r`, `INTO r, s`, `INTO r, c` with a constant c, and `INTO r, zz` with zz not declared (no PLS-00201);
    - `RETURNING N INTO r, x` is PLS-00494, not ORA-00913: the records come before the count of the values;
    - in a FORALL the positions are those of the DML statement, not of FORALL;
    - `INTO zz, r` is PLS-00201 with ORA-03057 at zz alone: a wrong target before the record gives only its own errors;
    - in RETURNING BULK COLLECT INTO the same for a record or a collection of records among more than one target (`INTO r, xs`, `INTO xs, rc`, `INTO rc, rc2`, `INTO rc, zz`). `INTO x, rc` with a scalar x is PLS-00497 and PLS-00494 at the statement with one ORA-03057, and stays refused.
  - Refused: targets of types other than numbers, texts and dates (a DATE comes back as text in NLS_DATE_FORMAT).
- **RETURNING BULK COLLECT INTO** (LR 23, ch. 13, BULK COLLECT Clause and FORALL Statement; ch. 14, RETURNING INTO Clause and EXECUTE IMMEDIATE Statement; measured on 2026-12-21 with Oracle Free 23.26.4). The cases are in sql.toml.
  - Conclusion: as BULK COLLECT INTO of a query. Each collection gets the values of every row, converted to its element type, and is replaced whole.
  - Rows:
    - UPDATE of three rows: SQL%ROWCOUNT 3, SQL%FOUND TRUE, three elements in order.
    - No row: SQL%ROWCOUNT 0, SQL%FOUND FALSE, SQL%NOTFOUND TRUE, the collection empty.
    - An associative array loses the elements it had (a(5) and a(10) are gone).
    - A number goes into a collection of VARCHAR2, and a text which is a number into one of NUMBER. A PL/SQL variable in an expression of RETURNING is a bind variable.
    - DATE, RAW and BOOLEAN collections work.
    - INSERT ... SELECT with RETURNING is ORA-03049; INSERT ... VALUES gives one element.
  - Varrays:
    - More rows than LIMIT is ORA-22165 `given index [n+1] must be in the range of [1] to [n]`.
    - The varray keeps the n elements which fit (VARRAY(2) of three rows keeps 1 and 2).
    - The statement is undone (a DELETE of two rows into VARRAY(1) leaves both rows), and SQL%ROWCOUNT in the handler is still the rows which it processed (2).
    - A SELECT BULK COLLECT into a varray which is too small gives the same error and elements, with SQL%ROWCOUNT n.
  - FORALL:
    - The rows of all the iterations go in together (two DELETEs of one row: two elements, SQL%ROWCOUNT 2).
    - No row in any iteration empties the collection.
    - An iteration which fails (ORA-12899) stops the FORALL, and the collection gets the rows of the iterations before it (SQL%ROWCOUNT 1, one element).
    - An iteration which overflows a varray is ORA-22165: that iteration is undone, the earlier ones stay, and SQL%ROWCOUNT counts its rows too (two DELETEs into VARRAY(1): SQL%ROWCOUNT 2, one element, one row deleted).
  - EXECUTE IMMEDIATE:
    - `'... RETURNING N INTO :1' RETURNING BULK COLLECT INTO c` works with several rows, with USING, and with no row.
    - BULK COLLECT INTO of a DML string, without RETURNING, is ORA-01008.
  - At the compilation, in static DML:
    - A scalar target is PLS-00497 `cannot mix between single row and multi-row (BULK) in INTO list` at the start of the statement.
    - A record target is PLS-00497 at the target.
    - An associative array indexed by VARCHAR2 is PLS-00657.
    - An undeclared target is PLS-00201.
    - A constant is PLS-00308 `this construct is not allowed as the origin of an assignment` and PLS-00403.
    - Each comes with `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause` at the target, and `PL/SQL: SQL Statement ignored` at the statement.
    - Too few or too many targets is ORA-00947 or ORA-00913 at the semicolon.
  - At the compilation, in EXECUTE IMMEDIATE: PLS-00497 and PLS-00657 alone, at the target.
- **FORALL** (LR 23, ch. 13, FORALL Statement; ch. 14, FORALL Statement, 14-105 to 14-107; measured on 2026-12-21). The cases are in sql.toml.
  - The DML statement runs for each index; the iteration variable is used in it only as the subscript of a collection, `a(i)`, which is a bind array. SQL%ROWCOUNT is the rows of all the iterations.
  - An error stops the FORALL: the rows of the iterations before it stay, those after it do not run, and in its handler SQL%ROWCOUNT is the rows before it (measured: 1 of 3, where the second is a duplicate).
  - INDICES OF a sparse associative array and VALUES OF a collection of PLS_INTEGER give the indexes which they have.
  - The iteration variable in an expression is PLS-00430 at it, with PLS-00435 at the DML statement; a DML statement with no collection indexed by it is PLS-00435 alone.
  - SQL%BULK_ROWCOUNT(i) is an associative array of the rows of each iteration, keyed by the index of FORALL (10 .. 12 gives 10, 11 and 12); it stays after other statements of SQL, a later FORALL replaces it, an index outside its bounds is ORA-06532 `subscript outside of limit`, and before any FORALL it is ORA-06531 `Reference to uninitialized collection` (measured on 2026-12-21).
  - After an error which stops the FORALL (ORA-00001, ORA-01422, ORA-22165), SQL%BULK_ROWCOUNT is 0 for the iteration which failed and for those after it, and ORA-06532 outside the indexes (measured on 2026-12-21 with Oracle AI Database 26ai Free 23.26.4: 1, 0, 0 for the duplicate in the second of three).
  - **RETURNING INTO scalars or a record** (no BULK COLLECT; LR 23, ch. 13, FORALL Statement; ch. 14, RETURNING INTO Clause; the manuals do not say it; measured on 2026-12-21 with Oracle AI Database 26ai Free 23.26.4). Conclusion: the first iteration may give back one row, a later iteration none.
    - The first iteration: no row leaves the targets, one row goes into them, two or more are TOO_MANY_ROWS with the first row in the targets and SQL%ROWCOUNT 2, as a statement of its own.
    - A later iteration with a row is TOO_MANY_ROWS, also when the first had none (`nums(9, 1)`, and `(9, 8, 2)` at the third). Its changes are undone, the iterations before it stay, and the targets keep what the first iteration gave.
    - SQL%ROWCOUNT in the handler: the rows before it plus 1 for UPDATE and DELETE (also when that iteration has three rows), plus 0 for INSERT and MERGE. Examples: 2 for two UPDATEs of a row each, 1 for `nums(9, 1)`, 1 for two INSERTs.
    - A later iteration with no row is no error (`nums(1, 9)`: SQL%ROWCOUNT 1, the value of the first).
    - With SAVE EXCEPTIONS each iteration which raises it is saved with ERROR_CODE 1422 and counts no row; the others go on (`nums(1, 2, 9)`: ORA-24381, SQL%ROWCOUNT 1, one exception at index 2; `nums(9, 1, 2)`: two, at 2 and 3).
    - Unhandled: `ORA-01422: exact fetch returned more than the requested number of rows (1)` with no ORA-06512 line, as for SELECT INTO.
  - **SAVE EXCEPTIONS and SQL%BULK_EXCEPTIONS** (LR 23, ch. 13, FORALL Statement, Handling FORALL Exceptions After FORALL Statement Completes; ch. 14, FORALL Statement, 14-105 to 14-107; measured on 2026-12-21).
    - An error of an iteration is saved and the iterations go on. With one, ORA-24381 `error(s) in array DML` is raised after them with SQLCODE -24381, at the line of the FORALL; without one nothing is raised and SQL%BULK_EXCEPTIONS.COUNT is 0. Measured through OCI, an unhandled ORA-24381 ends the block without an error (SQL*Plus shows the error and the iterations which failed); the manual says it is raised, so that case has `oracle = false`.
    - SQL%BULK_EXCEPTIONS(i).ERROR_INDEX is the iteration counted from 1 (for `t(10, 1, 20, 2)` the errors are 2 and 4; for INDICES OF a sparse associative array with keys 100 to 400 they are still 2 and 4), and .ERROR_CODE its positive ORA code (1 for the duplicate). SQL%ROWCOUNT is the rows of the iterations which ended well (2 of 4).
    - Before any FORALL SQL%BULK_EXCEPTIONS.COUNT and `(i)` are ORA-06531; an index 0 or above COUNT is ORA-06532; a NULL index is ORA-06502 "NULL index table key value".
  - A range whose lower bound is above the upper bound (`FORALL i IN 5 .. 1`, or INDICES OF ... BETWEEN) does nothing at all: SQL%ROWCOUNT, SQL%FOUND, SQL%BULK_ROWCOUNT and SQL%BULK_EXCEPTIONS stay as they were (measured: a row updated before it stays, and SQL%BULK_ROWCOUNT(1) is still ORA-06531).
  - VALUES OF an empty collection runs no iteration: SQL%ROWCOUNT is 0, SQL%FOUND FALSE, SQL%BULK_ROWCOUNT is empty (an index is ORA-06532), and SQL%BULK_EXCEPTIONS.COUNT is 0.
  - **FORALL ... INDICES OF and VALUES OF** (LR 23, ch. 14, FORALL Statement, 14-106 and 14-107; measured on Oracle Free 23.26.4, 2026-12-21). The cases are in forall.toml.
    - At the compilation, each error is followed by `PL/SQL: Statement ignored` at the keyword INDICES or VALUES, and the DML statement is not checked (no PLS-00435): an undeclared name is PLS-00201 at the name; a variable which is no collection, and an associative array indexed by VARCHAR2, is PLS-00668 `Type of expression should be a collection type` at the name.
    - For VALUES OF: a varray of any element is PLS-00707 `unsupported construct or internal error [2645]` at VARRAY of its type; a collection whose element is other than PLS_INTEGER, BINARY_INTEGER or one of their subtypes (NUMBER, INTEGER, a record) is PLS-00667 `Element type of associative array should be pls_integer or binary_integer` at TABLE of its type. BINARY_INTEGER, NATURAL, SIMPLE_INTEGER and POSITIVE are accepted.
    - INDICES OF an associative array of records (with `a(i).n` in the DML statement), a sparse nested table and a varray BETWEEN are accepted; VALUES OF a sparse nested table of PLS_INTEGER skips the deleted elements.
    - An element which the collection does not have (no key of an associative array, a deleted element, past the end, index 0 of a varray, a collection not initialized) is ORA-22160 `element at index [i] does not exist` at its iteration: SQL%ROWCOUNT is the rows of the iterations before it (1, 1, 2, 0 and 0). A NULL value of VALUES OF is ORA-22160 `element at index [null] does not exist` after the iterations before it (SQL%ROWCOUNT 1). With SAVE EXCEPTIONS each is saved: ORA-24381, SQL%ROWCOUNT 2, ERROR_INDEX 2, ERROR_CODE 22160.
  - Refused: RETURNING INTO scalars in the DML statement (Oracle gives ORA-01422 DML Returning: Too many rows; RETURNING BULK COLLECT INTO is done, see above).
- **WHERE CURRENT OF** (LR 23, ch. 14, UPDATE Statement Extensions, DELETE Statement Extension; ch. 7, 7-53, SELECT FOR UPDATE and FOR UPDATE Cursors; SQL Language Reference 23, SELECT, FOR UPDATE Clause; measured on Oracle Free 23.26.4). The cases are in cursors.toml and tests/sessions.rs.
  - UPDATE and DELETE change the row of the last FETCH of an explicit cursor declared with FOR UPDATE, and SQL%ROWCOUNT is 1. The next FETCH moves to the next row; without another FETCH the same row is changed again; after COMMIT or ROLLBACK the current row is still changed.
  - Before a FETCH, or after a FETCH which got no row, it is ORA-01410 `The ROWID is invalid.`; of a cursor which is not open, or which was closed, ORA-01001 `cursor number is invalid or does not exist`, each with the ORA-06512 line of the statement.
  - At the compilation, at the cursor name: a cursor without FOR UPDATE is PLS-00404 `cursor 'C' must be declared with FOR UPDATE to use with CURRENT OF`, an undeclared name PLS-00201 and a cursor variable PLS-00413 `identifier in CURRENT OF clause is not a cursor name`; each has `PL/SQL: ORA-03058: "C": invalid cursor name in WHERE CURRENT OF clause` at the same place, then `PL/SQL: SQL Statement ignored` at the statement.
  - With a database the cursor query selects ROWID as an extra last column, which FETCH removes, and the statement is `ROWID = :placeholder` with that value. With answers the cursor query gives its columns, its ROWID is a placeholder, and the answer of UPDATE or DELETE has the statement as written (`WHERE CURRENT OF C`). A stored subprogram with this cursor and statement takes the same way (tests/sessions.rs).
- **Text binds of 8191 characters in static SQL** (measured on 2026-12-21 with Oracle Free 23.26.4; the client binds text as VARCHAR2(8191), 32764 bytes, see above). The cases are in sql.toml.
  - LENGTH(:1) of 8191 characters is 8191.
  - SELECT S INTO :1 and SELECT ROWID INTO :1 write into such a variable (their LENGTH is 3 and 18).
  - WHERE ROWID = :1 is ORA-01410 `The ROWID is invalid.`; WHERE DUMMY = :1 is ORA-01722 unable to convert 'X' to a number; and 8191 characters of '01-JAN-24' padded with spaces, assigned to a DATE variable, compare equal to DATE '2024-01-01'.
- **SELECT INTO with columns and targets of different counts** (measured 2026-12-21): more columns than targets is ORA-00947 `not enough values`, fewer ORA-00913 `too many values`, at the token after the targets (FROM, WHERE or the semicolon), with SQL Statement ignored at the statement.
- **Columns and variables of DATE, TIMESTAMP, RAW, ROWID and BOOLEAN** (LR 23, ch. 4, PL/SQL Data Types; measured on 2026-12-21 with Oracle Free 23.26.4). The cases are in sql.toml; stored subprograms take the same path (sessions.rs).
  - DBMS_SQL.DESCRIBE_COLUMNS gives 12 for DATE, 180 for TIMESTAMP, 23 for RAW, 11 for ROWID and 252 for BOOLEAN. SELECT INTO variables of those types and ROWID works: a DATE is 31-JAN-24, a TIMESTAMP equals its literal, RAW(3) holds A1B2C3 (LENGTH 6, its hexadecimal characters), ROWID has 18 characters and BOOLEAN true.
  - RAW(n) holds hexadecimal characters in upper case: RAW(3) := 'ABC' is 0ABC (LENGTH 4); more than 2n characters is ORA-06502 `raw variable length too long`. RAW to VARCHAR2 is its hex text; ROWID to VARCHAR2 is the 18 characters.
  - Variables of RAW, DATE and BOOLEAN in the WHERE clause of UPDATE, bound as those types, find the row.
  - RETURNING a DATE or RAW into a DATE or RAW variable gives the value back as text and converts it.
  - With answers the values come as texts and fit the variables in the same way (blocks_of_pl_sql_by_the_interpreter).
- **Errors of the compilation of SQL** (measured on Oracle Free 23.26.4, 2026-12-21). The cases are in sql.toml. Oracle tells these at the place and with the message of its error messages, while DBMS_SQL tells some at another place or with another text; the interpreter uses Oracle's line, column and message.
  - ORA-00942: `PL/SQL: ORA-00942: table or view does not exist` at the name of the table in SELECT, INSERT, UPDATE and DELETE. DBMS_SQL points at the name as well, but writes `"COBALTITE"."NO_SUCH_T"`.
  - ORA-00932: `expression is of data type X, which is incompatible with expected data type Y`, without the parenthesized expression of DBMS_SQL. In a comparison it is at the comparison (`=`, `<`, `IN`, `BETWEEN`, also for `D = N + 1` and `1 = (SELECT D ...)`, and in CASE WHEN); in the SET clause of UPDATE it is at the expression, as in DBMS_SQL.
  - ORA-00904, ORA-00984 and ORA-00918 are at the name or column, as in DBMS_SQL; ORA-22848 at the BLOB column; ORA-00934 at the group function; ORA-01790 at the column and ORA-01789 at SELECT; ORA-00947 and ORA-00913 of INSERT at VALUES or the table (of a subquery at its SELECT); ORA-00909 at the function; ORA-00925 at the table; ORA-00928 at the argument; ORA-00911 at `#`; ORA-02000 and ORA-00903 at the semicolon.
  - ORA-00923 of SELECT INTO without FROM is at the token after the targets when one follows (`SELECT N INTO v PLSQL_T` and `SELECT N INTO v NOFROM PLSQL_T`); with no token after them it is ORA-00904 at the name.
  - ORA-00936 is at the semicolon or token where the expression is missing; before FROM after INTO, ORA-00936 and ORA-00907 are at INTO, because the text without INTO makes DBMS_SQL point at FROM (`SELECT N, INTO v`, `SELECT COUNT(* INTO v FROM ...`).
  - ORA-03047 and ORA-03049 quote the statement as written up to the token, its first word in upper case, with the last 30 characters (not splitting a token) after `...` when longer: `...n into v from PLSQL_T whr ` (26 characters), `...n into v from PLSQL_T where n ` (30), `SELECT 1 from dual whr ` (no `...`).
  - ORA-00979 and ORA-00937 of GROUP BY are raised by Oracle at execution with ORA-06512, not as ORA-06550; DBMS_SQL rejects them at parse, so the interpreter lets the statement run and the database raises them.
  - Refused: the other errors of compilation, which no page explains; ORA-03047 and ORA-03049 of a CREATE PACKAGE, whose text comes from more than one declaration and is not the source of the statement.

### Static SQL of other types

LR 23, ch. 7, Description of Static SQL, and SQL Language Reference 23, ch. 2, Data Types (INTERVAL YEAR TO MONTH Data Type, INTERVAL DAY TO SECOND Data Type, NCHAR Data Type, NVARCHAR2 Data Type, UROWID Data Type); what no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/static_types.toml, run on Oracle and by the interpreter.

- **Type codes of DBMS_SQL.** INTERVAL YEAR TO MONTH is 182, INTERVAL DAY TO SECOND 183, NCHAR 96 with NATIONAL_CHARACTER 2, NVARCHAR2 1 with 2 (Pro*COBOL Programmer's Guide 10.2, Table 10-4 on 10-12), UROWID 208, CLOB and NCLOB 112, BLOB 113. DESCRIBE gives 182 with the precision of years, and 183 with the precision of days and the fractional seconds; a %ROWTYPE field of such a column takes them (YEAR(3) takes 123-4 and 1111-0 is ORA-01873, as an assignment to an INTERVAL YEAR(3) TO MONTH).
- **Intervals.** SELECT INTO, BULK COLLECT, FETCH and a cursor FOR loop put INTERVAL columns into INTERVAL variables, %ROWTYPE fields and collection elements; an INTERVAL variable in WHERE is bound as its text and finds the row. An INTERVAL column into a VARCHAR2 converts with the default format: `+01-02` and `+03 04:05:06.700000`.
- **NCHAR and NVARCHAR2.** SELECT INTO NCHAR(5) and NVARCHAR2(7) from NCHAR(5) `AB` and NVARCHAR2(7) `xy簇` gives `AB   ` (LENGTH 5) and `xy簇` (LENGTH 3, LENGTHB 6); into a VARCHAR2(10) and CHAR(10) gives `AB   ` (5) and `xy簇     ` (10 bytes of CHAR). National variables in WHERE find the row; BULK COLLECT into a table of NVARCHAR2 works; an NVARCHAR2(2) for `xy簇` is ORA-06502 `character string buffer too small`.
  - A %ROWTYPE field of an NCHAR or NVARCHAR2 column keeps the national kind: a record with an NVARCHAR2 field and one with an NCHAR field are compatible, and neither is compatible with one with a CHAR or VARCHAR2 field (PLS-00382, both ways, measured with `a := b` at the assignment). A field of an NCHAR(7) column is NCHAR(7) (LENGTHB 14 of `ab` padded).
- **UROWID** (SQL Language Reference 23, ch. 2, UROWID Data Type). SELECT INTO a VARCHAR2(100) gives the 18 characters of the rowid, equal to ROWID of the same row. Into a VARCHAR2(5), a CHAR(5), an NVARCHAR2(5) or a record field is ORA-06502 without `character string buffer too small` (unlike a ROWID column into a VARCHAR2(5) or a text too long, which have it). A UROWID variable is refused: it takes only a valid rowid, and `u := 'abc'` is ORA-01410.
- **LOBs.** SELECT INTO a VARCHAR2(50) from a CLOB `clob text` gives `clob text`, into a CHAR(12) `clob text   `, into an NVARCHAR2(50) from an NCLOB `nclob` gives `nclob`. Into a shorter VARCHAR2(3), a record field VARCHAR2(3) or NVARCHAR2(2) is ORA-06502 without its detail. A CLOB into a RAW is ORA-00932 (BINARY expected) at the compilation. A BLOB is refused by the interpreter: Oracle converts HEXTORAW('0A0B') into RAW(50) as `0A0B` and into RAW(1) as ORA-06502, and into a VARCHAR2 as its bytes as characters.
  - The interpreter has no LOB locator type for a column (DBMS_LOB is for the LOBs of a block): it refuses a BLOB column with that reason.
- **Records and collections in SQL** (LR 23, ch. 7, Description of Static SQL). A field `r.f` of a record variable and an element `c(i)` of a collection variable in an expression (WHERE, `WHERE N = c(1) AND N = r.N`) are values; the interpreter makes each a bind variable of the type of the field or element (before, it left them to the database and got ORA-00904 `"R"."N": invalid identifier`). A whole record (`WHERE N = r`) or an associative array (`WHERE N = c`) is PLS-00382 `expression is of wrong type` at its name, with no `PL/SQL: SQL Statement ignored`; a nested table or a varray of the block is PLS-00642 `local collection types not allowed in SQL statements` at its name; the compilation goes on after it (measured with a later error of PL/SQL).

<a id="plsql-cursors"></a>
## PL/SQL: cursors and dynamic SQL on Oracle Database Free 23.26

The interpreter follows chapter 7 of the PL/SQL Language Reference 23 (PL/SQL Cursors: Explicit Cursors, Explicit Cursor Attributes, Cursors that Accept Parameters, Cursor Variables), chapter 8 (PL/SQL Dynamic SQL, Native Dynamic SQL, EXECUTE IMMEDIATE Statement, Repeated Placeholder Names in Dynamic SQL Statements), chapter 13 (BULK COLLECT Clause) and the pages of chapter 14 (Explicit Cursor Declaration and Definition, Cursor Variable Declaration, OPEN Statement, OPEN FOR Statement, FETCH Statement, CLOSE Statement, Named Cursor Attribute, Cursor FOR LOOP Statement, EXECUTE IMMEDIATE Statement, RETURNING INTO Clause). What no page tells was measured on Oracle AI Database 26ai Free 23.26.4. The cases are in crates/cobaltite-plsql/tests/cases/cursors.toml; the interpreter runs them with its SQL on the database, and agrees with Oracle in each.

- **Cursor attributes.**
  - On an open cursor before the first fetch, `%ISOPEN` is TRUE, `%FOUND` and `%NOTFOUND` are NULL, and `%ROWCOUNT` is 0. After a fetch they are TRUE/FALSE and the rows fetched; after a failed fetch `%FOUND` is FALSE, `%NOTFOUND` TRUE, and `%ROWCOUNT` stays as it was.
  - On a cursor which is not open, `%ISOPEN` is FALSE and `%FOUND`, `%NOTFOUND` and `%ROWCOUNT` raise INVALID_CURSOR (ORA-01001); FETCH and CLOSE of a cursor which is not open do too.
  - OPEN of a cursor which is open is ORA-06511 with two ORA-06512 lines of the OPEN statement (measured).
- **Cursor variables.** A weak REF CURSOR and SYS_REFCURSOR open with a static query or a dynamic string `[USING ...]`; a cursor variable is reopened by OPEN FOR. After `cv2 := cv; OPEN cv; CLOSE cv;`, `cv2%ISOPEN` is TRUE while FETCH through `cv2` raises ORA-01001 (measured).
- **Strong REF CURSOR RETURN.**
  - `TYPE t IS REF CURSOR RETURN r`: `r` must be a record type; another type is PLS-00362 at REF with the compilation terminated, and an undeclared name is PLS-00201 at it with the compilation terminated (measured).
  - A static `OPEN cv FOR SELECT ...` checks the number of columns and whether each can be assigned to the matching field: PLS-00382 at the SELECT, with `PL/SQL: SQL Statement ignored` at OPEN. NUMBER and VARCHAR2 convert to each other, while DATE into NUMBER is PLS-00382; DATE into DATE and DATE into VARCHAR2 work (measured). A dynamic `OPEN cv FOR` a strong cursor is PLS-00455 at the cursor variable, with `PL/SQL: Statement ignored` at OPEN (measured).
  - Assignment and parameters: a weak cursor variable (including SYS_REFCURSOR) and a strong one fit each other; two strong types fit only when they are the same declared type, even with the same RETURN record (PLS-00382 at the value for an assignment or RETURN, PLS-00306 in a call; measured).
  - FETCH INTO a record with another number of fields than the RETURN record is PLS-00394 at FETCH with `PL/SQL: SQL Statement ignored` (measured).
- **BULK COLLECT in FETCH.**
  - `FETCH c BULK COLLECT INTO collections [LIMIT n]` replaces each target collection with the values of its column; nested tables, varrays and associative arrays by PLS_INTEGER work, also several targets. `%ROWCOUNT` counts all rows fetched so far. `%FOUND` is TRUE when exactly LIMIT rows were fetched, and FALSE when the cursor ended before LIMIT or when there is no LIMIT; `%NOTFOUND` is its opposite; an empty fetch leaves the collection empty with COUNT 0 and `%ROWCOUNT` unchanged (measured).
  - LIMIT must be a number greater than zero: a text literal or NULL is PLS-00438 at FETCH (`value in LIMIT clause: ' NULL'` or `'x' use is invalid`, with `PL/SQL: SQL Statement ignored` at FETCH); LIMIT without BULK is PLS-00439 at FETCH; at run time 0 or a negative number is ORA-06502 and a NULL variable is ORA-06500 (measured).
  - A scalar target is PLS-00497 at the target alone; an associative array by VARCHAR2 key is PLS-00657 at the target alone; a weak cursor variable whose query has another number of columns is ROWTYPE_MISMATCH ORA-06504 (measured).
  - `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` also works, SQL%ROWCOUNT is the rows; LIMIT there is a syntax error (PLS-00103). `OPEN FOR` a static query with BULK COLLECT or INTO is rejected by Oracle's SQL parser (ORA-03049), and the interpreter refuses it.
- **Cursor variable FOR loops.** `FOR r IN cv` over a strong cursor variable takes its RETURN record type; over a weak cursor variable an explicit iterand type (a record or a scalar such as NUMBER) is needed, else PLS-00859 at the cursor variable with Statement ignored at FOR (measured). A scalar iterand takes a one-column query, a record iterand needs as many fields as the query has columns; a mismatch is ROWTYPE_MISMATCH ORA-06504, which Oracle does not let any exception handler catch (measured, unlike FETCH). An unopened cursor variable is ORA-01001. After the loop a cursor variable stays open, with `%ROWCOUNT` the rows fetched and `%FOUND` FALSE after the final failed fetch (measured); an explicit cursor is closed.
- **Errors of the compilation.**
  - An undeclared cursor is PLS-00201 at its name with `PL/SQL: SQL Statement ignored`; a variable which is not a cursor is PLS-00456; OPEN of a cursor variable without FOR and OPEN FOR of an explicit cursor are PLS-00382; `c%BOGUS` is PLS-00208; `v%ISOPEN` of a non-cursor is PLS-00324.
  - Wrong cursor arguments are PLS-00306 at the cursor name (missing or extra), and a FETCH whose targets differ from the columns is PLS-00394 at the statement. A size in the type of a cursor parameter is PLS-00103 at `(` (measured).
  - FETCH into a record: a record among more than one target is PLS-00597 at the record (`expression 'R' in the INTO list is of wrong type`), with SQL Statement ignored at the statement; an explicit cursor or a strong cursor variable whose row has not as many fields as the record is PLS-00394 at FETCH (measured).
  - OUT and IN OUT in USING with INTO or OPEN FOR a string are PLS-00254 at the mode keyword, with `PL/SQL: Statement ignored` at the statement (measured).
  - `FOR r IN cv` over a weak cursor variable without an iterand type is PLS-00859 at the variable, with Statement ignored at FOR (measured).
- **Dynamic SQL.**
  - A SELECT without INTO never runs: SQL%ROWCOUNT is 0 and SQL%FOUND is FALSE (measured). DML and DDL return their row count; a dynamic PL/SQL block sets SQL%ROWCOUNT to 1 (measured).
  - Repeated placeholder names in a dynamic SQL statement are separate positional binds; in a dynamic PL/SQL block the same name is one bind variable (LR 23, ch. 8, "Repeated Placeholder Names in Dynamic SQL Statements"; measured).
  - A missing bind is ORA-01008 and an extra bind is ORA-01006 (measured).
  - An IN bind written by a dynamic block or bound at a RETURNING position is ORA-06536; an OUT bind read by the block or bound at an input position is ORA-06537. Oracle checks the modes before the block runs, also in an untaken branch (measured).
  - An uncaught error of a dynamic PL/SQL block has its own ORA-06512 line and then that of the enclosing EXECUTE IMMEDIATE (measured: ORA-01476 has two lines).
- **Dynamic DML RETURNING INTO.** More than one returned row assigns the first row to the target and raises TOO_MANY_ROWS; handled, SQLERRM is `ORA-01422: exact fetch returned more than the requested number of rows DML Returning: Too many rows`; unhandled, Oracle gives `... rows (1)` with no ORA-06512 line (measured). No row leaves the target unchanged and SQL%ROWCOUNT 0 (measured).
- **Cursor FOR loops with answers.** The columns of the implicit record come from DBMS_SQL describe with a database; with answers only, they come from an answer with `columns` (input.md, "The interpreter of PL/SQL"), and without one the loop is refused.
- **BULK COLLECT into collections of records** (LR 23, ch. 13, "BULK COLLECT Clause"; measured on Oracle Free 23.26.4, 2026-12-21). The cases are in bulk_records.toml.
  - `SELECT ... BULK COLLECT INTO` a collection of records, `FETCH ... BULK COLLECT INTO ... [LIMIT n]` and `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` give each row as one record of the collection, its fields by position, converted as an assignment converts them; nested tables, varrays and associative arrays by PLS_INTEGER replace their elements, and no row leaves the collection empty (`%ROWCOUNT` and `%FOUND` are those of the scalar BULK COLLECT).
  - A collection of records is the record target of SELECT INTO: fewer or more columns than its fields are ORA-00913 or ORA-00947 at the token after the INTO list; with another target of SELECT INTO it is PLS-00494 with ORA-03056 at it, with another target of FETCH PLS-00597 at it with SQL Statement ignored at FETCH, and with another target of EXECUTE IMMEDIATE PLS-00597 with Statement ignored. An explicit cursor or a strong cursor variable whose row has not as many fields as the record is PLS-00394 at FETCH (measured).
  - FETCH BULK COLLECT checks the column types of an explicit cursor against the elements or fields: NUMBER, DATE, RAW, ROWID and BOOLEAN into one another and BOOLEAN into a text are PLS-00386 at the first target with SQL Statement ignored at FETCH; a text goes into a NUMBER, a DATE, a RAW or a ROWID and converts when it runs, and NUMBER, DATE, RAW and ROWID go into texts (measured).
  - A cursor variable whose query has other columns than the targets: opened FOR a static query, ROWTYPE_MISMATCH ORA-06504 into collections of scalars; opened FOR a string, fewer columns are ORA-01007 `Reference to a variable not in SELECT clause.`, and more are ORA-00932 with no types into a collection of records; EXECUTE IMMEDIATE ... BULK COLLECT is ORA-01007 for fewer columns and ORA-00932 with no types for more (measured). Other combinations are refused.
  - At run time: more rows than a varray's limit is ORA-22165 `given index [N] must be in the range of [1] to [L]`, of scalars and records alike; a text or RAW too long, or a DATE into a short VARCHAR2, is ORA-06502 "Bulk Bind: Truncated Bind"; a NUMBER beyond the precision of its element or field is ORA-06502 "Bulk bind: Error in define" (measured).
  - Refused: a collection of records with a field which cannot take a column (a record, a collection); a column converted to or from BOOLEAN (a NUMBER is FALSE for 0 and TRUE otherwise, a BOOLEAN is 1 or 0 and TRUE or FALSE in a text, and texts true, yes, Y, on and 1 are TRUE, ORA-61800 for another text; measured), which is not done here; and a value which does not convert (ORA-01722 with ORA-03302 details, ORA-01858, ORA-01465 and ORA-61800 in Oracle).
- **Refused.** OPEN FOR of a static query with USING, BULK COLLECT or INTO (Oracle's SQL parser rejects them with ORA-03049).

<a id="plsql-host-tables"></a>
## PL/SQL: host tables in a block on Oracle Database Free 23.26

The interpreter follows "Host Tables and PL/SQL" of the Pro\*COBOL Programmer's Guide 10.2 (6-10 to
6-13): a host table passed to a block is a PL/SQL table of `INDEX BY BINARY_INTEGER`, whose elements
1 to n are those of the host table, and the block gives back as many elements as the PL/SQL table
has after it. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21)
with dynamic SQL Method 2, `ARRAYLEN ... EXECUTE`, and the array binds of the database path
(crates/cobaltite-description/src/sql/oracle.rs); apps/cobaltite-cli/tests/oracle/hosttab runs with
the interpreter and with the database.

- **The types of the elements** are those of the binds: NUMBER for a numeric host table, CHAR(2000)
  for a PIC X (CHARF) one (Pro\*COBOL Programmer's Guide 10.2, 6-11, Table 6-1), VARCHAR2(8000) for
  PICX=VARCHAR2. A CHAR element keeps the length of the value which OCI gave it (`LENGTH(:1(3))` of
  "C" is 1) and of a copy from another element of the same table; an assignment of any other value
  pads it to 2000 characters.
- **An index outside 1 to n:** reading it is ORA-01403 no data found, with ORA-06512 at line 1;
  writing it is ORA-06513 "PL/SQL: index for PL/SQL table out-of-range for host language array",
  raised after the block ended (a handler of the block does not take it), and no bind variable is
  given back then.
- **Statements of SQL in the block** take `:1(i)` as a value (`SELECT LENGTH(:1(2)) INTO :2 FROM
  DUAL`), and `SELECT 42 INTO :1(1) FROM DUAL` takes it as a target.
- **OCI, not the manual:** a CHAR element after the first padded to 2000 characters while the first
  is not gives ORA-01405 "The fetched column returned a NULL value" at the end of the block, also
  for `SELECT ... INTO` an element after the first, and for a VARCHAR2 table. The interpreter keeps
  the semantics of PL/SQL there; the difference is open in todo.md item 40.

## PL/SQL: DBMS_OUTPUT on Oracle Database Free 23.26

The interpreter follows the chapter DBMS_OUTPUT of the PL/SQL Packages and Types Reference 23 ("PTR"). Where the chapter is silent, or says otherwise, it does what Oracle AI Database 26ai Free 23.26.4 did when measured on 2026-12-20. The cases are in crates/cobaltite-plsql/tests/cases/dbms_output.toml; what holds from block to block is in tests/sessions.rs.

- **The buffer is of the session.** Each connection of `[database] plsql = "interpreter"` has its own, and a new connection begins a new one.
  - A new session has it disabled: PUT_LINE, then GET_LINE, gives status 1 where nothing called ENABLE (measured in SQL*Plus without SET SERVEROUTPUT).
  - What one block puts, a later block gets; DISABLE holds for the later blocks.
- **Where Oracle does otherwise than the chapter.**
  - The parameter of PUT and PUT_LINE is `A`, not `ITEM`: `PUT_LINE(a => 'x')` runs, and `PUT_LINE(item => 'x')` is PLS-00306. Named arguments are refused.
  - "DBMS_OUTPUT Rules and Limits" says that the largest buffer is unlimited, but ENABLE(2000000) gives a limit of 1000000, as the ENABLE Usage Notes say.
- **Where the chapter is silent.**
  - ENABLE takes 2000 for a smaller size, and its text (`ENABLE('3000')`); a second ENABLE keeps the lines.
  - Only the bytes of the text count for the limit, not the ends of the lines: with ENABLE(2000), 2000 PUTs of one character fit, or 222 PUT_LINEs of 9.
  - Any GET_LINE, also one which gets nothing, makes the next PUT, PUT_LINE or NEW_LINE discard the lines not got and the line which PUT began.
  - PUT_LINE of NULL or '' is an empty line, which GET_LINE gives as NULL with status 0.
  - Disabled, GET_LINE gives NULL and 1.
  - Numbers, dates and intervals are put as text by their default formats.
  - GET_LINE into a NUMBER converts the line (`' 12 '` is 12; 'x' is ORA-06502 at the line of the call).
- **GET_LINES.** Its lines argument is DBMS_OUTPUT.CHARARR (TABLE OF VARCHAR2(32767) INDEX BY BINARY_INTEGER) or SYS.DBMSOUTPUT_LINESARRAY (VARRAY(2147483647) OF VARCHAR2(32767)).
  - numlines is rounded half away from zero; 0, a negative or NULL get nothing. The lines got are 1 to m of the collection; when fewer were there than asked, a NULL follows them at m+1, and when as many were there as asked there is none. The collection replaces the old one, and numlines gets m.
  - Disabled, m is 0 and the collection is empty. A GET_LINES with numlines 0 or less does not make the next PUT discard the older lines, as one with numlines more than 0 does.
  - A collection of another type is PLS-00306 at the call, and a literal numlines PLS-00363 at the literal.
- **Errors of the compilation**, each with "Statement ignored" at the call:
  - PLS-00306 at the name, for a wrong number of arguments or a BOOLEAN.
  - PLS-00363 at each literal for an OUT parameter of GET_LINE, with one "Statement ignored" after all of them.
  - PLS-00302 at a name which the package does not have; PLS-00221 for the package alone; PLS-00222 with the last name for a procedure called as a function.
  - A variable called as a function is also PLS-00222, as the variable hides the function of its name.
- **Errors raised inside the package**, with the ORA-06512 lines of SYS.DBMS_OUTPUT before that of the call:
  - The buffer full is ORA-20000 "ORA-20000: ORU-10027: buffer overflow, limit of N bytes", with package lines 32 and 145 (and 167 after them for PUT_LINE).
  - A line of more than 32767 bytes is ORA-20000 "ORA-20000: ORU-10028: line length overflow, limit of 32767 bytes per line", with lines 32 and 139 (and 167 after them for PUT_LINE).
  - GET_LINE into a variable too short is ORA-06502 "character string buffer too small" with line 222 and the Help line.
  - ORA-20000 has no Help line.

<a id="plsql-dbms-random"></a>

## PL/SQL: DBMS_RANDOM on Oracle Database Free 23.26

The interpreter follows the chapter DBMS_RANDOM of the PTR 23. Where the chapter is silent or says otherwise, it does what Oracle AI Database 26ai Free 23.26.4 did when measured on 2026-12-21. The cases are in crates/cobaltite-plsql/tests/cases/dbms_random.toml. The manual fixes the ranges and that a seed repeats a sequence, not the values; the generator here is SplitMix64, kept in the session.

- **VALUE** gives a NUMBER in [0, 1), as `DBMS_RANDOM.VALUE` or `VALUE()`. `VALUE(low, high)` gives a number in [low, high), also when low is greater than high (the bounds are swapped); `VALUE(5, 5)` is 5; a numeric text is converted (`VALUE('1', '2')`); a NULL bound gives NULL. **NORMAL** gives a NUMBER of the standard normal distribution, and **RANDOM** a BINARY_INTEGER in [-2^31, 2^31).
- **STRING(opt, len)** gives a string of len characters, with len rounded half away from zero; 0 or a negative gives NULL, and more than 4000 gives 4000 characters.
  - The option is a CHAR in any case: u or U A-Z (also the default for an unknown option or NULL), l or L a-z, a or A A-Z and a-z, x or X 0-9 and A-Z, p or P printable ASCII from 32 to 126. A number is taken as text (1 is the default).
  - A NULL length is ORA-06502 "PL/SQL: value or conversion error" inside SYS.DBMS_RANDOM at line 211, with the line of the call and the Help line after it; a text length which is no number is ORA-06502 "character to number conversion error" at the call.
- **SEED** has two overloads, a number and a text of at most 2000 bytes. The same seed gives the same sequence; `SEED(1.5)` is `SEED(2)` (rounded); a text seeds by its characters. A text longer than 2000 bytes is ORA-06502 "character string buffer too small" inside SYS.DBMS_RANDOM at line 26. `INITIALIZE(n)` seeds and gives the same sequence as `SEED(n)`; `TERMINATE` leaves a generator which initializes itself again on the next call.
- **Compilation errors**, each with "Statement ignored" at the call: PLS-00306 at the name for a wrong number or type of arguments (VALUE with one argument, NORMAL(1), RANDOM(1), STRING(TRUE, 2), SEED(TRUE), TERMINATE(1)); PLS-00307 at the name for `SEED(NULL)`, which both overloads take; PLS-00222 at the name for SEED called as a function; PLS-00302 at the component for a name DBMS_RANDOM does not have. Called as a statement, VALUE is PLS-00306 and NORMAL, RANDOM and STRING are PLS-00221 with their name. Without parentheses in an expression, VALUE, NORMAL and RANDOM are their value, STRING is PLS-00306 at STRING, and SEED is PLS-00306 at SEED.
- **Not done yet, and refused:** the other packages; UTL_RAW and DBMS_LOB are in the next sections.

<a id="plsql-utl-raw"></a>

## PL/SQL: UTL_RAW, HEXTORAW and RAWTOHEX on Oracle Database Free 23.26

The interpreter follows chapter UTL_RAW of the PTR 23, and HEXTORAW and RAWTOHEX of the SQL Language Reference 23. Where the pages are silent or differ, it does what Oracle AI Database 26ai Free 23.26.4 did when measured on 2026-12-21. The cases are in crates/cobaltite-plsql/tests/cases/utl_raw.toml, run on Oracle as well. A RAW is its hexadecimal characters in upper case in `Value::Text` (the `RAW(n)` variable of static SQL, at most 32767 bytes).

- **HEXTORAW(c) and RAWTOHEX(r).** Hex digits in either case, odd length with a 0 in front (`HEXTORAW('ABC')` is 0ABC); empty text or NULL is NULL; a number or date is its default text; HEXTORAW of a RAW gives it back; RAWTOHEX takes text as its hex characters (`RAWTOHEX('abc')` is 0ABC); named arguments are `c` and `r`. Invalid hex is ORA-06502 "PL/SQL: value or conversion error: hex to raw conversion error" at the call, with no SYS.UTL_RAW line; RAWTOHEX of more than 16383 bytes is ORA-06502 "character string buffer too small". `LENGTH(HEXTORAW('A1B2'))` and LENGTHB are 4; UTL_RAW.LENGTH is 2.
- **Casts to and from texts.** CAST_TO_RAW(c) takes the bytes of text in the database character set (UTF-8: 'é日' is C3A9E697A5), a number or date as its text, a RAW as its hex characters, and gives NULL for NULL or empty. CAST_TO_VARCHAR2(r) decodes UTF-8 (C3A9 is 'é', a NUL byte is kept); CAST_TO_NVARCHAR2(r) decodes AL16UTF16 big-endian. Bytes which are not valid UTF-8 or AL16UTF16 are refused (Oracle keeps bytes which are not valid UTF-8 in a VARCHAR2, which a text of UTF-8 cannot).
- **Bytes.** LENGTH, SUBSTR, REVERSE, CONCAT of 0 to 12 RAWs, BIT_AND, BIT_OR, BIT_XOR, BIT_COMPLEMENT, COMPARE, COPIES, OVERLAY, TRANSLATE, TRANSLITERATE and XRANGE are the chapter's pages.
  - SUBSTR: negative pos from the end, 0 as 1, pos and len rounded; pos outside or len 0, negative or beyond is VALUE_ERROR at line 380. REVERSE of NULL or empty is at line 307.
  - CONCAT ignores NULL and empty items, gives NULL when none is left, and more than 32767 bytes is ORA-06502 "raw variable length too long" at line 216. BIT_AND, BIT_OR and BIT_XOR take the length of the longer operand and copy its tail; a NULL or empty operand gives NULL. BIT_COMPLEMENT is the complement of every byte.
  - COMPARE pads with the first byte of pad (default 00) and gives 0 or the 1-based position of the first difference; NULL and empty are of length 0. COPIES rounds n half away from zero; n below 1 or more than 32767 bytes is at line 290, and n beyond 32 bits is ORA-01426 with line 290.
  - TRANSLATE maps each byte by its first place in from_set, drops one whose place has no byte of to_set, and copies the rest; NULL or empty of r, from_set or to_set is at line 258. TRANSLITERATE keeps the length, replaces a byte of from_set (default 00 to FF) which has no byte in to_set by the first byte of pad (default 00), and is at line 269 for NULL or empty r.
  - OVERLAY pads target with the first byte of pad (default 00) to pos-1 and to pos-1+len, writes the first len bytes of overlay padded with that byte, and rounds pos (default 1) and len (default the length of overlay); NULL or empty overlay, target NULL, pos below 1, len below 0 or a result over 32767 is at line 281. XRANGE gives the inclusive range of first bytes from start_byte (default 00) to end_byte (default FF), wrapping from FF to 00.
- **Binary casts.** CAST_FROM_BINARY_INTEGER and CAST_TO_BINARY_INTEGER: BIG_ENDIAN is 1, LITTLE_ENDIAN 2, MACHINE_ENDIAN 3 (little endian here); a number is rounded half away; CAST_TO takes 1 to 4 bytes (more is at line 406) and fills the high bytes with 0; an endianess outside 1 to 3 is at line 416 and 406; a value outside 32 bits in CAST_FROM is ORA-01426 at the call; a NULL number, raw or explicit endianess gives NULL.
  - CAST_FROM_NUMBER uses the binary form of a NUMBER (0 is 80, 1 C102, -1 3E6466, 123.45 C202182E, -123.45 3D644E3866); CAST_TO_NUMBER of bytes which are not a NUMBER is at line 388.
  - CAST_FROM_BINARY_FLOAT and CAST_FROM_BINARY_DOUBLE are the IEEE bits of the value; CAST_TO_BINARY_FLOAT and CAST_TO_BINARY_DOUBLE take the first 4 or 8 bytes (fewer is at lines 426 and 446) and give the decimal which TO_CHAR gives after conversion to NUMBER (1.5, .100000001, .10000000000000001); an endianess outside 1 to 3 is at lines 436 and 456 for the FROM ones. NaN and infinity from bytes are refused.
- **CONVERT(r, to_charset, from_charset).** AL32UTF8 or UTF8, WE8ISO8859P1 and US7ASCII: E9 in WE8ISO8859P1 gives C3A9 in AL32UTF8 and back; an unknown character set is ORA-06502 at line 327; other character sets are refused.
- **Compilation errors**, each with "Statement ignored" at the statement (and where the call begins): PLS-00302 at the component for a name UTL_RAW does not have (CAST_FROM_RAW); PLS-00306 at the call for a wrong number or family of arguments, once per bad positional argument and once for a bad named one; PLS-00703 at the call for a named argument twice; PLS-00312 at the argument after a named one; PLS-00226 for the package as a value; PLS-00221 with the last name for the package or a function as a statement; PLS-00306 for RAWTOHEX of a number or HEXTORAW with no argument.
- **Refused:** CAST_TO_VARCHAR2 of bytes which are not UTF-8, CAST_TO_NVARCHAR2 of odd or invalid AL16UTF16, BINARY_FLOAT and BINARY_DOUBLE values which are NaN or infinite, character sets other than those above, and BINARY_FLOAT or BINARY_DOUBLE values as arguments of CAST_FROM_BINARY_FLOAT and CAST_FROM_BINARY_DOUBLE.

<a id="plsql-session-functions"></a>

## PL/SQL: USER, UID, SYS_CONTEXT and SYS_GUID on Oracle Database Free 23.26

The interpreter follows USER, UID, SYS_CONTEXT (with Table 18, "USERENV Parameters") and SYS_GUID of chapter 7 of the SQL Language Reference 23. What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/session.toml, run on Oracle as well; those with `database = true` run the interpreter with the database too.

- **The values.** With a database the interpreter asks it (`SELECT USER FROM DUAL`, `UID`, `RAWTOHEX(SYS_GUID())`, `SYS_CONTEXT(:1, :2)`). Without one they come from `[database.session]` (input.md). Two are derived, as the manual names the same user: SESSION_USER is USER and SESSION_USERID is UID ("The name of the session user (the user who logged on)" and "The identifier of the session user", Table 18; USER and UID name the session user). No other parameter is derived: CURRENT_USER and CURRENT_SCHEMA change in definer's rights units and with ALTER SESSION, so they are not the session user by any page.
- **The parameters of USERENV.** The names of Table 18, each measured: 91 are taken. CURRENT_SQLn is CURRENT_SQL1 to CURRENT_SQL7 (0 and 8 are ORA-02003). CONNECTION_CLASS, in the table, is ORA-02003 on 23.26.4. Any other name is ORA-02003 "invalid USERENV attribute", with `ORA-06512: at "SYS.STANDARD", line 476` without a length and line 544 with one. The attribute is not trimmed (`' CURRENT_SCHEMA '` is ORA-02003); its case does not matter.
- **The namespace.** USERENV in any case; `' USERENV '` and a namespace which has no context give NULL in a database. Without a database another namespace is refused: its contexts are created in the database.
- **The length** (third argument, default 256 bytes):
  - It is converted first: `SYS_CONTEXT(NULL, 'X', 'x')` and `SYS_CONTEXT('USERENV', 'NOPE', 'x')` are ORA-01722.
  - ORA-01722 names a character: `'x'` names x, `2.6` names the point, `'3 '` the space; a number beyond 32 bits names its first character (`'2147483648'` names 2, `1e10` names 1). Spaces before it and a sign are taken (`' 3'`, `'+3'`). The message is `ORA-01722: unable to convert string value containing 'c' to a number: ` with a space at the end, then `ORA-03302: (ORA-01722 details) invalid string value: t`, then line 544 of SYS.STANDARD. SQLERRM has the first line only.
  - NULL gives NULL. 1 to 4096 keep that many bytes; 0, a negative number and 4097 give NULL. The manual says 1 to 4000, with the default for other values; PL/SQL on 23.26.4 does not do that.
  - NULL namespace or attribute gives NULL, after the length is converted.
- **SYS_GUID** is a RAW of 16 bytes: `LENGTH(v)` of a `RAW(16)` is 32, as of its hexadecimal characters. Into a VARCHAR2 it is 32 hexadecimal characters; into a `RAW(15)` it is ORA-06502 "raw variable length too long"; into a NUMBER, a DATE or a CLOB it is PLS-00382.
- **Compilation errors**, each with "Statement ignored" at the statement:
  - PLS-00306 at the name for an argument to USER, UID or SYS_GUID, for SYS_CONTEXT with one or four arguments, with a BOOLEAN, without parentheses, or with `length =>` (only `namespace =>` and `attribute =>` are named, in any order).
  - PLS-00221 for any of them as a statement; PLS-00321 for `USER := 'x'`; PLS-00382 for UID into a DATE and SYS_CONTEXT into a BOOLEAN.
  - SESSION_USER and CURRENT_SCHEMA alone are PLS-00201: they are parameters, not functions.
  - A local variable named USER hides the function. STANDARD.USER and SYS.STANDARD.USER are the function.
- **At run time:** USER into a NUMBER is ORA-06502 "character to number conversion error", into a VARCHAR2 too short "character string buffer too small".

<a id="plsql-time-zones"></a>

## PL/SQL: time zones on Oracle Database Free 23.26

The interpreter follows the SQL Language Reference 23 ("SQL LR"): "Datetime and Interval Data Types" (2-18 to 2-21), "Datetime/Interval Arithmetic" (Table 2-5, 2-23), "Datetime Expressions" (AT TIME ZONE), "TIMESTAMP Literals" (2-67), the format elements TZH, TZM, TZD and TZR (Table 2-18, 2-97 to 2-100) and EXTRACT (7-220); the functions CURRENT_TIMESTAMP, LOCALTIMESTAMP, SYSTIMESTAMP, SESSIONTIMEZONE, DBTIMEZONE, TZ_OFFSET, FROM_TZ and SYS_EXTRACT_UTC of chapter 7; and PL/SQL Language Reference 23, ch. 3. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21), in a new session and after `ALTER SESSION SET TIME_ZONE = '+02:00'` and `'-03:30'`. The cases are in crates/cobaltite-plsql/tests/cases/timezone.toml (run by Oracle too) and crates/cobaltite-plsql/tests/sessions.rs (the sessions at `+02:00` and `-03:30`).

- **Time zones of a session.** A new session has SESSIONTIMEZONE `+00:00` and DBTIMEZONE `+00:00`. A block reads both from the database once, when its text has a word of time zones; without a database they are `+00:00`. A session set to another offset is read too.
- **Offsets only; regions need the time zone file of the database, which the interpreter does not have.**
  - Oracle Database Free 23.26.4 has `timezlrg_46.dat` (version 46, `V$TIMEZONE_FILE`).
  - Measured: `TIMESTAMP '2024-07-10 03:30:00 US/Eastern'` has TZH:TZM `-04:00`, TZD `EDT` and TZR `US/EASTERN`, and `TZ_OFFSET('US/Eastern')` is `-05:00` on 2026-12-21: the offset of a region is a question to that file, and so is which names exist (`TZ_OFFSET('Foo/Bar')` is ORA-01882).
  - So the interpreter refuses a region (a zone text which begins with a letter) where its offset is wanted: a TIMESTAMP literal, a text converted to TIMESTAMP WITH TIME ZONE, FROM_TZ, TZ_OFFSET, AT TIME ZONE, and a session or database time zone region (SESSIONTIMEZONE and DBTIMEZONE themselves still give their text). The refusal gives the reason.
- **Offsets of a literal:** `[+|-]h:m` of one or two digits each, from `-15:59` to `+15:00`; anything else is PLS-00166 at TIMESTAMP (`+05`, `05:00`, `+05:60`, `+001:00`, `+16:00`). `TIMESTAMP '2024-01-01 00:00:00+5:3'` without a blank is `+05:03`; `-00:00` is `+00:00`.
- **Offsets of a text** (TZ_OFFSET, FROM_TZ and AT TIME ZONE give the same for each):
  - Taken: blanks before, a sign or none, blanks, the hours, blanks, a colon and the minutes, each of any number of digits: `05:00`, ` +05:00`, `+ 05:00`, `+05 :00` and `+001:00` are offsets, `5:3` is `+05:03`, `0:30` `+00:30`, `12:5` `+12:05`, `-0:0` `+00:00`. TZ_OFFSET writes the offset as `+05:00`.
  - Errors: an hour above 15 is ORA-01874 (`+16:00`); minutes above 59, above 0 with a positive 15, or left out are ORA-01875 (`+15:01`, `15:01`, `+5:`; `-15:59` is taken); something after the minutes is ORA-01878 (`+05:00 `, `+05:00:00`, `+05:30x`); hours without a colon are ORA-01861 (`5`, `+5`, and a number: `TZ_OFFSET(1)`, `a AT TIME ZONE 1`); a text which begins with neither a sign, a digit nor a letter is ORA-01882 (`*`, `:30`).
  - Other forms were not measured and are refused.
- **Values and precision.**
  - A TIMESTAMP WITH TIME ZONE holds a wall clock and its offset; a TIMESTAMP WITH LOCAL TIME ZONE holds the instant in UTC and shows in the session's time zone; a TIMESTAMP holds a wall clock without a zone.
  - A variable writes the digits of its precision (a TIMESTAMP(3) WITH TIME ZONE variable writes three, and so does its CAST to VARCHAR2); an expression writes nine (a sum, a function, AT TIME ZONE, a CAST to a datetime, a literal with or without a zone). FF without digits in TO_CHAR writes nine digits, TO_CHAR without a format the digits of the value. A value is rounded to the precision of the variable it goes into.
  - A TIMESTAMP(0) of any kind is written without the decimal point (`01-JAN-24 12.00.01 AM`, `... AM +03:00`).
  - The default format of a TIMESTAMP WITH TIME ZONE is NLS_TIMESTAMP_TZ_FORMAT `DD-MON-RR HH.MI.SSXFF AM TZR`; of a TIMESTAMP WITH LOCAL TIME ZONE and of a TIMESTAMP `DD-MON-RR HH.MI.SSXFF AM`, the session's wall clock for WITH LOCAL TIME ZONE.
- **Conversions.**
  - TIMESTAMP WITH TIME ZONE := a DATE or a TIMESTAMP takes the wall clock and the session's offset; := TIMESTAMP WITH TIME ZONE keeps its offset; := TIMESTAMP WITH LOCAL TIME ZONE takes the session's wall clock and offset.
  - TIMESTAMP := a TIMESTAMP WITH TIME ZONE is its wall clock; := TIMESTAMP WITH LOCAL TIME ZONE is the session's wall clock. A DATE takes the same wall clock.
  - TIMESTAMP WITH LOCAL TIME ZONE := a DATE or a TIMESTAMP is the instant in the session's zone; := TIMESTAMP WITH TIME ZONE the instant of its offset.
  - A text into a TIMESTAMP WITH TIME ZONE is read by `DD-MON-RR HH.MI.SSXFF AM TZR`, and without a zone takes the session's (`-03:30` in a session at `-03:30`). A text into a TIMESTAMP WITH LOCAL TIME ZONE is read by the format of a TIMESTAMP in the session's zone; with a zone it is ORA-01830, also in a CAST.
- **Comparisons and arithmetic.**
  - A comparison of any two of DATE, TIMESTAMP, TIMESTAMP WITH TIME ZONE and TIMESTAMP WITH LOCAL TIME ZONE is by the instant, a DATE or a TIMESTAMP in the session's zone (`2024-03-10 01:30:00 +05:30` = `TIMESTAMP '2024-03-09 20:00:00'` in a session at `+00:00`).
  - A text compared with a TIMESTAMP WITH TIME ZONE is read by its default format (`TIMESTAMP '...' +05:30 = '10-MAR-24 01.30.00.000000 AM +05:30'`); with a TIMESTAMP WITH LOCAL TIME ZONE as a text into one (`l = '10-MAR-24 03.30.00.000000 AM'` is TRUE in a session at `+02:00` for `l` of 01:30 UTC).
  - A TIMESTAMP WITH TIME ZONE plus or minus an interval keeps its zone, and a TIMESTAMP WITH LOCAL TIME ZONE its kind; a TIMESTAMP plus days is a DATE of the wall clock (`2024-03-10 01:30 +05:30` plus 1 is `11-MAR-24`).
  - The difference of two datetimes is an INTERVAL DAY TO SECOND of their instants (`a - l` is `-000000000 05:30:00.000000000` for `a` at `+05:30` and `l` at `+00:00` of the same wall clock; `l - t` is `-000000000 03:30:00.000000000` in a session at `-03:30`).
- **Functions.**
  - SESSIONTIMEZONE, DBTIMEZONE, CURRENT_TIMESTAMP, LOCALTIMESTAMP and SYSTIMESTAMP take no argument, with or without empty parentheses (`SESSIONTIMEZONE()` and `DBTIMEZONE()` compile); `CURRENT_TIMESTAMP(3)` is PLS-00306 at its name in PL/SQL. CURRENT_TIMESTAMP is a TIMESTAMP WITH TIME ZONE in the session's zone, LOCALTIMESTAMP a TIMESTAMP, SYSTIMESTAMP a TIMESTAMP WITH TIME ZONE in the database's, all with nine digits.
  - FROM_TZ(timestamp, zone) gives a TIMESTAMP WITH TIME ZONE of that offset with the wall clock of the timestamp (its own for WITH TIME ZONE, the session's for WITH LOCAL TIME ZONE, a text by the format of a TIMESTAMP).
  - SYS_EXTRACT_UTC(datetime) gives the instant as a TIMESTAMP with nine digits; a DATE or a TIMESTAMP in the session's zone, a text by the default format of WITH TIME ZONE.
  - TZ_OFFSET(zone) gives the offset as text.
  - TZ_OFFSET, FROM_TZ and SYS_EXTRACT_UTC of a NULL argument are NULL, and so are `NULL AT TIME ZONE '+01:00'` and AT TIME ZONE NULL.
  - AT TIME ZONE gives a TIMESTAMP WITH TIME ZONE of the same instant in that zone, a DATE or a TIMESTAMP being in the session's zone; AT LOCAL is the session's zone. In a session at `-03:30`: `t AT TIME ZONE '+01:00'` of `2024-03-10 01:30:00` is `06:00 +01:00`, `a AT TIME ZONE SESSIONTIMEZONE` is `a` at `-03:30`, `a AT TIME ZONE DBTIMEZONE` at `+00:00`.
  - Compile errors of AT TIME ZONE, at the expression: a number or a BOOLEAN zone is PLS-00306 "wrong number or types of arguments in call to 'SYS_AT_TIME_ZONE'", a text PLS-00307 "too many declarations of 'SYS_AT_TIME_ZONE' match this call".
- **EXTRACT.**
  - Of a TIMESTAMP WITH TIME ZONE, YEAR to SECOND are the fields of the instant in UTC (`2024-03-01 01:30:00 +05:30` has month 2, day 29 and hour 20); TIMEZONE_HOUR and TIMEZONE_MINUTE those of its offset with the sign in both (`-3` and `-30` for `-03:30`); TIMEZONE_REGION and TIMEZONE_ABBR are `UNKNOWN` and `UNK`.
  - Of a TIMESTAMP WITH LOCAL TIME ZONE they are those of the session's wall clock and offset (in a session at `+02:00`, TIMEZONE_HOUR 2 and HOUR 3 for 01:30 UTC).
  - Of a TIMESTAMP or a DATE, a TIMEZONE_* field is PLS-00656 "field 'TIMEZONE_HOUR' not available in input argument" at the field, also of LOCALTIMESTAMP.
- **TO_CHAR.**
  - Of a TIMESTAMP WITH TIME ZONE: TZH writes the sign and two digits of the hours (`+05`, `-03`, `-00`), TZM two digits of the minutes without the sign, TZR the offset `+05:30`, and TZD nothing.
  - Of a TIMESTAMP WITH LOCAL TIME ZONE: TZR writes the session's offset and TZD nothing; TZH and TZM are ORA-01821.
  - Of a TIMESTAMP: TZR writes `+00:00` whatever the session's zone, TZD nothing; TZH and TZM are ORA-01821. Of a DATE all four are ORA-01821.
  - A vertical bar `|` in a datetime format is nothing, in TO_CHAR and TO_DATE (`'MI|SS'` writes `3000`); the other ASCII characters which are not letters are written as they are.
- **CAST.** Between DATE, TIMESTAMP, TIMESTAMP WITH TIME ZONE, TIMESTAMP WITH LOCAL TIME ZONE and text by the conversions above. A CAST to the type of its operand (TIMESTAMP WITH TIME ZONE to TIMESTAMP WITH TIME ZONE, TIMESTAMP to TIMESTAMP) is PLS-00382 at the operand; a precision in the type of a CAST (`TIMESTAMP(3) WITH LOCAL TIME ZONE`) is PLS-00103.
- **ROUND and TRUNC** of a TIMESTAMP WITH TIME ZONE or WITH LOCAL TIME ZONE give a DATE of the wall clock (TRUNC of `2024-03-01 01:30 +05:30` is 01-MAR-24, whose UTC instant is in February).
- **TIMESTAMP(10) WITH TIME ZONE** is PLS-00260 "Datetime/Interval constraints must be in range (0 .. 9)" at the precision.
- **Refused:** the time zone regions (above, with the reason), and the forms of an offset text which were not measured.

<a id="plsql-dbms-lob"></a>

## PL/SQL: DBMS_LOB on Oracle Database Free 23.26

The interpreter follows chapter DBMS_LOB of the PL/SQL Packages and Types Reference 23 ("PTR") for the temporary internal LOBs of a block. Where the chapter is silent, or says otherwise, it does what Oracle AI Database 26ai Free 23.26.4 did when measured on 2026-12-21. The cases are in crates/cobaltite-plsql/tests/cases/dbms_lob.toml.

- **The LOBs of a block.** A variable of CLOB, BLOB, NCLOB or BFILE is a locator; uninitialized, it is NULL. The interpreter keeps the units of an internal LOB in the variable itself (bytes of a BLOB, characters of a CLOB or NCLOB), so the LOBs it has are those a block makes.
  - CREATETEMPORARY makes an empty temporary LOB in a CLOB, BLOB or NCLOB variable, replacing what the variable had (also while that LOB is open). The cache is a BOOLEAN: NULL is ORA-06502 without a detail. dur is SESSION (10) or CALL (12), the default SESSION; another value is ORA-21560 at position 3, and a NULL dur ORA-06502.
  - A CLOB or NCLOB variable takes a VARCHAR2 or a text literal as a temporary LOB of its characters (`c := 'abc'`); a BLOB variable does not (PLS-00382).
  - Assignment of one LOB variable to another copies its value, its kind (CLOB and NCLOB are one character kind) and its openness at the assignment: `c := a` of an open `a` is open, and after `b := a` opening `a` or writing to `b` does not show in the other. A BFILE cannot be assigned. APPEND of a LOB to itself doubles its value.
  - FREETEMPORARY frees a temporary LOB; the variable is not NULL (IS NULL is FALSE), its locator is invalid, GETLENGTH and ISOPEN raise ORA-22275, and a second FREETEMPORARY does nothing.
  - A procedure with a NULL locator raises ORA-06502 with the detail "invalid LOB locator specified: ORA-22275"; a function with a NULL locator gives NULL, but ISOPEN(NULL) is the same ORA-06502 (measured). BFILE variables have no locator which a block can make, and their functions give NULL.
- **Subprograms.** Amounts, offsets and lengths are bytes for BLOBs and characters for CLOBs and NCLOBs; offsets start at 1; a NULL number argument of a procedure is ORA-06502 without a detail.
  - GETLENGTH gives the length (0 for an empty temporary LOB); ISOPEN gives 1 or 0; OPEN with 1 (LOB_READWRITE) opens read-write and every other integer (0, 2, -1) opens read-only, without an error; a second OPEN is ORA-22293 and CLOSE of a LOB which is not open is ORA-22289 (with two spaces after `perform`, as Oracle prints it). Writing (WRITE, WRITEAPPEND, APPEND, COPY, ERASE, TRIM) to an open READ ONLY LOB is ORA-24823.
  - READ reads at most amount units at offset into the buffer (RAW for a BLOB, VARCHAR2 for a CLOB or NCLOB; the implicit conversions between RAW and VARCHAR2 apply, a BLOB read into a VARCHAR2 giving hexadecimal characters), gives the count read in amount, and stops at the end of the LOB. An offset past the end raises NO_DATA_FOUND and leaves amount and the buffer as they were (the manual says amount becomes 0). When the units left are more than the buffer holds: an amount within the LOB is ORA-06502 "character string buffer too small", and one beyond the LOB is ORA-21560 at position 2; when the units left fit the buffer, an amount beyond the end reads them all without an error.
  - WRITE writes amount units of the buffer (amount must not exceed the buffer, or the buffer's length in other words) at offset, filling a gap with spaces (CLOB, NCLOB) or zero bytes (BLOB) and extending the LOB; WRITEAPPEND adds amount units at the end. An amount below 1, above 32767 or beyond the buffer is ORA-21560 at position 2; an offset below 1 is ORA-21560 at position 3.
  - APPEND adds the whole of a source of the same kind (CLOB and NCLOB together). COPY copies amount units from src_offset to dest_offset, stops at the end of the source without an error (also when src_offset is past it: nothing is copied), fills a gap in the destination, and copies the part it takes as it was before the copy, so overlapping ranges of one LOB copy correctly.
  - ERASE overwrites units from offset with spaces or zero bytes and does not shorten the LOB; the actual number erased is returned in amount. An offset past the end changes nothing and leaves amount as it was. TRIM cuts the LOB to newlen (0 empties it; trimming an empty LOB to 0 is no error); newlen greater than the length is ORA-22926, and a negative newlen ORA-21560 at position 2.
  - SUBSTR gives at most amount (default 32767) units from offset, as VARCHAR2 for a CLOB or NCLOB and RAW for a BLOB; it gives NULL when an argument is NULL, amount is below 1 or above 32767, offset is below 1, or offset is past the end. INSTR finds the nth occurrence of a pattern from offset and gives its 1-based position, or 0 if not there; it gives NULL when an argument or the pattern is NULL or empty, or offset or nth is below 1 (the SQL INSTR's negative offsets are not taken); an offset past the end gives 0. COMPARE compares up to amount units at offset_1 and offset_2 and gives 0 when they are equal, -1 or 1 when the first is less or greater (by the first unit which differs, a shorter one being less), and NULL when a locator or a number is NULL or not valid (amount below 1, offset below 1).
  - The constants are those of PTR 23, DBMS_LOB Constants: CALL 12, SESSION 10, LOB_READONLY 0, LOB_READWRITE 1, FILE_READONLY 0 and LOBMAXSIZE 18446744073709551615. An untyped NULL for a LOB parameter with several overloads is PLS-00307 (GETLENGTH(NULL), OPEN(NULL, 1)).
  - Errors of the range of an argument are ORA-21560 "ORA-21560: argument at position N is null, invalid, or out of range": READ amount 2, offset 3, buffer 2; WRITE amount 2, offset 3; WRITEAPPEND amount 2; ERASE amount 2, offset 3; COPY amount 3, dest_offset 4, src_offset 5; TRIM newlen 2; CREATETEMPORARY dur 3.
- **Errors of the compilation**, each with Statement ignored at the call: PLS-00306 at the name for a wrong number or type of arguments (APPEND and COPY with BLOB and CLOB mixed, CREATETEMPORARY of a BFILE, a number for a LOB); PLS-00307 at the name for an untyped NULL of several overloads; PLS-00363 at a literal or constant for an IN OUT or OUT parameter (WRITE('abc', ...), TRIM('abc', ...)); PLS-00221 at the name for a function called as a statement, and PLS-00222 for a procedure called as a function; PLS-00226 at the name for the package as a value; PLS-00302 at a component which is not there.
- **A locator of Pro*COBOL as a bind variable.** Pro*COBOL binds a SQL-CLOB locator host variable of a block, and DBMS_LOB reads its LOB: measured on Oracle Database Free 23.26.4, `DBMS_LOB.SUBSTR(:L, 10, 1)` gave the text of the LOB, SQLCODE 0 (Pro*COBOL Programmer's Guide 10.2, 6-6, 13-5 to 13-8). The interpreter refuses it, as the LOB of the locator is that of the description of the input or of the database, and not a LOB which the interpreter holds; the message says so and gives pages 13-5 to 13-8.
- **Not done yet, and refused:** BFILE locators (BFILENAME, FILEOPEN, FILECLOSE, LOADFROMFILE and the like), persistent LOB locators of SQL, the other subprograms of DBMS_LOB (ISTEMPORARY, CONVERTTOBLOB, LOADCLOBFROMFILE, GETOPTIONS, the LOB Buffering Subsystem and the rest).

<a id="plsql-records"></a>
## PL/SQL: records and collections on Oracle Database Free 23.26

The interpreter follows chapter 6 of the PL/SQL Language Reference 23, chapter 5 (Using %ROWTYPE), and the pages of chapters 13 and 14: Record Variable Declaration, Collection Variable Declaration, Collection Method Invocation, Qualified Expression, %TYPE Attribute, %ROWTYPE Attribute, SELECT INTO Statement, FETCH Statement, RETURNING INTO Clause, BULK COLLECT Clause. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20, and 2026-12-21 for %ROWTYPE). The cases are in crates/cobaltite-plsql/tests/cases/collections.toml, records.toml and rowtype.toml, and Oracle gives what each of them says.

- **Where the manuals differ, Oracle follows the older one.** LR 23 says DELETE(m, n) deletes the elements from m to n "if both m and n exist". The PL/SQL User's Guide 10.2 (Using Collection Methods) says: "If m is larger than n or if m or n is null, DELETE(m,n) does nothing". Oracle agrees with 10.2: DELETE(-10, 2) deletes the elements 1 and 2, and DELETE(2, NULL) nothing.
- **What the methods do with NULL and with indexes which are no integers.**
  - An index is rounded: `a(1.6)` is `a(2)`, EXISTS(3.6) is EXISTS(4).
  - EXISTS(NULL) is FALSE; PRIOR(NULL) and NEXT(NULL) are NULL; TRIM(NULL), EXTEND(NULL), EXTEND(1, NULL) and DELETE(NULL) do nothing.
  - EXTEND of a nested table of NOT NULL elements appends a NULL element.
  - `a('')` of an associative array indexed by VARCHAR2 makes a key, which FIRST gives as NULL.
  - The keys of VARCHAR2 are in the binary order of their bytes: `' '`, `'10'`, `'5'`, `'A'`, `'a'`.
- **Run-time errors.**
  - ORA-06531 for an element or a method of a null varray or nested table, LIMIT and TRIM(0) too; EXISTS is FALSE.
  - ORA-06532 for an index below 1 or beyond the limit of a varray, a constructor with more elements than the limit, EXTEND past it, and EXTEND(n, 0).
  - ORA-06533 for an index beyond the count, TRIM of more elements than there are, and EXTEND(n, i) with i beyond the count.
  - ORA-01403 for a deleted element, a missing key, and EXTEND(n, i) with i deleted.
  - ORA-06502 "NULL index table key value" for a NULL index, "associative array key violates its type constraints" for a key too long, "character to number conversion error" for a text index of an array indexed by PLS_INTEGER, and no detail for TRIM(-1) and EXTEND(-1). ORA-01426 for an index of 2147483648.
  - The value is evaluated before the index: `a(5) := 1 / 0` is ORA-01476.
- **Equality of nested tables** is TRUE if the elements pair off equal, FALSE if the counts differ or no pairing avoids an unequal pair, and NULL otherwise ("one-to-one correspondence", SQL Language Reference 23, Comparison Conditions). A null nested table compared with any is NULL. CHAR elements are compared blank-padded.
- **Records.**
  - `x := NULL` makes each field NULL, also a NOT NULL field; an associative array field becomes empty, and a nested table field null.
  - A new element of an associative array of records has the initial values of the fields.
  - A qualified expression with fewer values, and `r()`, leaves the other fields at their initial values. OTHERS is converted to each field: `r(OTHERS => 'x')` with a NUMBER field is ORA-06502.
  - %TYPE takes the type and NOT NULL, not the initial value.
- **%ROWTYPE.** LR 23, ch. 5, "Using %ROWTYPE"; ch. 6, "Declaring Items using the %ROWTYPE Attribute"; ch. 7, "Cursor Variables and %ROWTYPE"; ch. 14, "%ROWTYPE Attribute", "Record Variable Declaration". Measured on Oracle Free 23.26.4 (2026-12-21).
  - `T%ROWTYPE` of a table or view, `c%ROWTYPE` of an explicit cursor, and `v%ROWTYPE` of a cursor variable are records whose fields have the names and types of the columns of `SELECT * FROM T` or of the cursor's query (aliases included): NUMBER with its precision and scale, VARCHAR2 and CHAR with their lengths, DATE, TIMESTAMP with its fractional precision, RAW with its length, ROWID and BOOLEAN (DBMS_SQL type codes 180, 23, 11 and 252, measured). An unknown table is PLS-00201 at its name, then `PL/SQL: Compilation unit analysis terminated` at line 0, column 0; a field which the record does not have is PLS-00302 at it, with Statement ignored. A weak REF CURSOR or SYS_REFCURSOR has no row type: `v%ROWTYPE` is PLS-00320 at the variable and ends the compilation.
  - Without a database, the columns of `SELECT * FROM T` and of a cursor's query come from an answer with `columns` of the description of the input (input.md, "The interpreter of PL/SQL"); without such an answer a %ROWTYPE is refused with the reason. A cursor's columns are described at the first %ROWTYPE which needs them.
  - Two records of %ROWTYPE, or of a cursor FOR loop, are compatible when their fields have the same kinds in the same order, whatever their names, lengths, NUMBER precision, CHAR or VARCHAR2, or table; a RECORD type with the same field kinds is compatible with a %ROWTYPE, while two TYPE RECORD types stay incompatible (LR 23, ch. 6, "Data Type Compatibility", "Assigning One Record Variable to Another"). A difference of field count or of NUMBER and VARCHAR2 is PLS-00382 at the value, with Statement ignored at the statement.
  - SELECT INTO, RETURNING INTO and FETCH INTO put a row into the fields of a record by position, converted as an assignment converts them; the errors of the number of fields and of a record among other targets are those of static SQL and cursors above. An INSERT ... RETURNING of a DATE field reads it in NLS_DATE_FORMAT. A weak cursor variable's FETCH into a record of a row with other columns is ORA-06504 at the line of FETCH.
  - ROWID is a type of its own (measured on Oracle Free 23.26.4, 2026-12-21; cases in rowtype.toml): a ROWID and a VARCHAR2 go into each other, also as fields of %ROWTYPE records, while a ROWID into a RAW and a RAW into a ROWID are PLS-00382, and a cursor%ROWTYPE with a ROWID field is not compatible with a record with a RAW field.
  - SELECT INTO a column of a type which does not fit is `PL/SQL: ORA-00932: expression is of data type X, which is incompatible with expected data type Y` at the column in the SELECT list, with SQL Statement ignored: a ROWID column into a RAW field (RAW is named BINARY), a RAW or NUMBER into a ROWID, a DATE or TIMESTAMP into a NUMBER, RAW or ROWID, a BOOLEAN into a DATE or RAW. A TIMESTAMP column goes into a DATE field, a DATE column into a TIMESTAMP field at midnight.
- **Errors of the compilation, and where Oracle tells them.**
  - PLS-00306 at the method name: DELETE(n) of a varray, EXTEND and TRIM of an associative array, a procedure method in an expression, EXISTS without an index. As statements they are at the start of the statement; a function method as a statement is PLS-00221 there. EXISTS(TRUE) is PLS-00306 where the expression begins.
  - PLS-00306 at the operator for `=` of varrays, associative arrays, records and nested tables of records; at the operand for IS NULL of a record.
  - PLS-00382 at the value: a collection or record of another type, NULL into an associative array or a NOT NULL element or field, a scalar into a collection or record and the other way, and a BOOLEAN index.
  - PLS-00567 at the NULL in a constructor of NOT NULL elements; PLS-00537 at VARRAY for a limit of 0; PLS-00410 at the first of two fields of one name. These end the compilation.
  - PLS-00302 at an unknown field or method; PLS-00487 at the name after the dot for a field of a scalar, but at the variable in %TYPE; PLS-00330 for a field of a type name; PLS-00218 for a NOT NULL field without an initial value; PLS-00305 at the second of two types of one name.
  - Qualified expressions of records: PLS-00306 at the type for too many values or an unknown name, PLS-00312 at a positional value after a named one, PLS-00703 at the type for a name twice.
- **Refused:**
  - IS NULL of an associative array and `=` of a collection and NULL: LR 23 forbids both ("Collection Comparisons"), and Oracle takes them (IS NULL of an associative array is FALSE).
  - `a(1)(1)` of a collection of scalars, which Oracle tells as PLS-00224.
  - A %ROWTYPE of a table whose column is not a NUMBER, VARCHAR2, CHAR, DATE, TIMESTAMP, RAW, ROWID or BOOLEAN, a number or a text into a BOOLEAN field (Oracle converts it), and a %ROWTYPE without an answer with `columns`.
  - A type name which is neither of the block nor in Appendix E (PL/SQL Predefined Data Types), as it can be a type of the database; Oracle gives PLS-00201 where there is none.

## Pro*COBOL: the refused statements in the manuals on docs.oracle.com

Checked on 2026-12-21 for the three statements of [input.md](input.md#statements-of-procobol-which-are-refused) which are refused, and for a subquery over more than one table as the table of DML. All are the pages of Oracle on docs.oracle.com, the official manuals; no other site is used.

- **`WHENEVER ... DO CALL` of an unquoted name.**
  - Pro\*COBOL Programmer's Guide 26ai, Error Handling and Diagnostics, WHENEVER Directive: `EXEC SQL WHENEVER <condition> DO CALL <subprogram_name> [USING <param1> ...] END-EXEC`, "The action subprogram name may have to be in double quotes in the DO CALL clause of the WHENEVER directive", example `WHENEVER SQLERROR DO CALL "SQL-ERROR"`. https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/error-handling-and-diagnostics.html
  - Pro\*COBOL Programmer's Guide 26ai, Embedded SQL Statements and Precompiler Directives, WHENEVER, `subprogram_name`: "The subprogram to be executed. It may have to be inside quotes".
  - The same sentence in the guides of 21c, 19c (E96466-02), 12c (https://docs.oracle.com/database/121/LNPCB/pco08err.htm), 11.2 (e10826), 9.2 (A97385_01/a96109.pdf).
  - Pro\*FORTRAN Supplement 21c, Error Handling and Diagnostics, WHENEVER: `EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>`, example `DO CALL INSERR`; the name is a FORTRAN subroutine. https://docs.oracle.com/en/database/oracle/oracle-database/21/zzfor/error-handling-and-diagnostics.html
  - Pro\*C/C++ has no DO CALL (its WHENEVER uses DO with a C function call).
  - None says what a name without quotes is in COBOL.
- **Host tables in `RETURNING ... INTO`.**
  - Pro\*COBOL Programmer's Guide 26ai, Embedded SQL, DML Returning Clause: `{RETURNING | RETURN} {expr [,expr]} INTO {:hv [[INDICATOR]:iv] [, :hv [[INDICATOR]:iv]]}`; "The returning_clause is not allowed with a subquery. It is only allowed after the VALUES clause." No word of host tables or several rows. https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/embedded-SQL.html
  - Pro\*COBOL Programmer's Guide 26ai, Host Tables: "You can use host tables as input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements"; "Mixing scalar host variables with host tables in the VALUES, SET, INTO, or WHERE clause is not allowed." No word of RETURNING. https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/host-tables.html
  - Pro\*C/C++ Programmer's Guide 26ai, Host Arrays: the same sentence of INSERT, UPDATE, DELETE and SELECT, FETCH INTO, and of mixing; no word of RETURNING. https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/host-arrays.html
  - Pro\*C/C++ Programmer's Guide 26ai, Embedded SQL, DML Returning Clause: "Oracle Dynamic SQL Method 4 does not support the DML returning clause; but ANSI Dynamic SQL Method 4 does. Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL." https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/embedded-SQL.html
  - SQL Language Reference 26ai, INSERT, returning_clause: "When operating on multiple rows, a DML statement with the returning_clause stores values from expressions, rowids, and REFs involving the affected rows in bind arrays." https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/INSERT.html (UPDATE and DELETE the same).
  - Oracle Call Interface Programmer's Guide, Binding and Defining in OCI, "Array Interface for DML RETURNING Statements in OCI": an interface of OCI, not of Pro\*COBOL.
  - None tells how host tables are used in `RETURNING ... INTO`.
- **A subquery over more than one table as the table of INSERT, UPDATE and DELETE.**
  - SQL Language Reference 26ai, Using Subqueries: "You may use subqueries in place of tables in this way as well in INSERT, UPDATE, and DELETE statements." https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/Using-Subqueries.html
  - SQL Language Reference 26ai, CREATE VIEW, Notes on Updatable Views (key-preserved tables); DELETE: a DELETE of a join view uses the first key-preserved table, ORA-01752 if none. https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/CREATE-VIEW.html https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/DELETE.html
  - Oracle Database Administrator's Guide 19c, 24.1.5 DML Statements and Join Views (24.1.5.1 rules: one base table, UPDATE rule with ORA-01779 in 24.1.5.3.1, DELETE rule, INSERT rule with ORA-01776 in 24.1.5.3.3; 24.1.5.2 Key-Preserved Tables). https://docs.oracle.com/en/database/oracle/oracle-database/19/admin/managing-views-sequences-and-synonyms.html
  - These rules depend on the keys of the database, so the statement is not refused: its answer or the database decides (crates/cobaltite-ir/src/sql.rs, not_updatable; tests/oracle/subquery.cbl).

## Micro Focus: the English and managed pictures of Enterprise Developer 2.1 to 2.3

Searched on 2026-12-21 for the strict-mode specs of levels 16 to 18 (docs/todo.md, "Strict mode").

- **The English Language Reference of 2.1** (`reference/micro-focus/enterprise-developer-2.1-en`, the infocenter of documentation.microfocus.com captured in 2013).
  - Its images here with the bytes of 3.0: `HRLHLHCLAN20IMG`, `HRLHLHCLAN24IMG`, `HRLHLHCLAN26IMG`, `HRLHLHPDF308IMG`, `HRLHLHPDF309IMG`, `HRLHLHPDF333IMG`, `HRLHLHPDF509IMG`; with the bytes of 5.0: `HRLHLHPDF212IMG`, `HRLHLHPDF325IMG`, `HRLHLHPDF421IMG`, `HRLHLHPDFX14IMG`, `HRLHLHPDFX16IMG`, `HRLHLHPDFX17IMG`.
  - `HRLHLHPDF310IMG` of 2.1 draws `literal-5` where the Japanese `lrpdf310` of 2.1 to 2.3 has `整数-5`.
  - Images which its pages name but which the first download lacked, now in `reference/micro-focus/enterprise-developer-2.1-en` from the Wayback Machine (`http://web.archive.org/web/<ts>id_/http://documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.enterprisedeveloper.eclipsewin/<image>`): `DELEGATEID2010IMG-low.png` (20130614080535), `VALUETYPEID2010IMG-low.png` (20130614092427), `GUID-429DB6B2-…-low.png` (20130614095032), `GUID-A39F9673-…-low.png` (20130614103640), `GUID-BAE7479C-…-low.png` (20130614105518), all with the bytes of 3.0, and `INTERFACEID2010IMG-low.png` (20130614063048), with the bytes of 5.0.
  - No capture (CDX query, 2026-12-21): `ENUMID2010IMG` (listed, but the archive serves "not archived"), `OPERATORIDEXT2010IMG`, GUID-56C6A560, GUID-7E83ECBD, GUID-924AD690, GUID-C49355E8, GUID-CAD90412, GUID-08D4E27F, GUID-451A097C, GUID-BA83AAC3, `HRLHLHPDF323IMG`, `HRLHLHDEBU04IMG`, `HRLHLHOOXT01IMG`, `HRLHLHPDFC49IMG`, `HRLHLHDRMF01IMG`, `02`, `07`, `08`, `HRLHLHPDF605IMG`, `607`, `804`, `805`, `821`, `822`, `922`, `HRLHLHPDFB06IMG`, `B09`, `B10`, `HRLHLHPDFC11IMG`, `C14`, `C48`, `C55`, `ITERATORID2010IMG`.
- **2.2 to 2.3 are inferred from 2.1.** Specs which name 2.1 by the English pages name 2.2 to 2.3 as well ("what 2.1 has, 2.2 to 2.3 keep"). This is an inference, not a reading:
  - no English pages of 2.2 to 2.3 were found;
  - the Japanese pictures of 2.2 to 2.3 lag the English ones (`lrpdf603` of 2.2 Update 2 still draws no OPTIONAL).
- **The managed COBOL reference of 2.1 to 2.3 in Japanese**: `https://www.amc.rocketsoftware.co.jp/manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/html/<page>`, stored in `reference/micro-focus/enterprise-developer-{2.1,2.2,2.2-u1,2.2-u2,2.3}-ja/GUID-*`, the pages of the 85 JVM families (`flag: none`), compared on 2026-12-22 by the SHA-256 of their images with the pages of Visual COBOL 3.0 (`…/manuals/VC30/Eclipse/<page>`). The groups below count families, and one family can be in two of them (other bytes in some versions, no page in others), so 67 + 17 + 29 is more than 85.
  - 67 families reference the image of 3.0 with the same bytes in some or all of the five versions; those specs name them.
  - 17 have an image with other bytes in 2.1 to 2.2 Update 2; 2.3 has the bytes of 3.0. UNSTRING (GUID-09861D8F, 2.2 Update 1 and 2) and the list of statements (GUID-37768407) draw the same syntax, so the spec of 3.0 names them; the other 15 are transcribed as `@2.1-2.2U2` (STRING as `@2.2U1-2.2U2`).
  - What these pictures lack but the Cumulative Changes of Visual COBOL for Visual Studio 10.0 date earlier is a `known:` line of the spec of 3.0: the method signature of constructors, delegates, iterators and indexers, and CONSTANT, came with 2.2 Update 1 (p. 79); named parameters with 2.2 (p. 84); SYNC for methods with 2010 R4 (p. 95). Access modifiers and STATIC of constructors are on other pages of 2.1 (HRLHLHPDFX06, GUID-AD6B1202).
  - The other later syntax of six families (GUID-123C80FB, 129A6E5F, 7FC564F6, 81641E74, C13D0E12, DFCD0020: collections with a literal key, INVALID KEY and the end markers; statements of a constructor without a header; a level 78 field without a type) has no earlier date: these families are in `PARTIAL_OPEN` until the grammar marks it for levels 16 and 17.
  - 29 have no page in some versions, or a page which draws other images. INSPECT, STRING and UNSTRING (no page before 2.2 Update 1) say `before: accepted`, as statements of the Language Reference of 2.1. ASSEMBLY-ATTRIBUTES names 2.1 and 2.2 by the text of HRLHLHPDF212 of the English 2.1. The method signature (from 2.2 Update 1, p. 79) and ATTRIBUTE-ID (from 2.3, p. 71) say `before: flagged`.
  - The page of expressions (GUID-CF8F85BD) of 2.1 to 2.3 draws only expression, unary, binary, method invocation and subscript expressions, literal and identifier; 14 expressions of 3.0 are not drawn. 10 say `before: accepted`: object property, concatenation, object-view and type of identifier by the English Language Reference of 2.1 (HRLHLHCLANU045F008, 014F006, 045F010, 045F013); TABLE OF, SIZE OF, INSTANCE OF and parentheses by examples on the managed pages of 2.1; RUN (2.2, p. 84) and METHOD (2.1, p. 88) by the Cumulative Changes. 4 say `before: flagged`, as no page of 2.1 shows them: CONTAINS, reference modification with square brackets, and the property initializers (PROP) of NEW and of a chained constructor.
- **The managed pages are not on the Wayback Machine** (2026-12-22).
  - The CDX of `documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.enterprisedeveloper.eclipsewin/GUID-` (prefix, 16075 captures from 2012 to 2025) has none of the 42 pages or the 85 images of the JVM families.
  - A query filtered by their IDs over all of `help/topic/` answered 503 ("Temporarily Offline").
  - So no English picture of 2.x dates them; the Japanese pictures and the Cumulative Changes do.
- **TRY: from which level CATCH may leave out its identifier** (2026-12-22). From level 16; levels 12 to 15 need it.
  - Level 12: `lhpdfc0h.htm` of Net Express 5.0 (`reference/micro-focus/net-express-5.0`, Wayback 20061018190417) has syntax and general rules for `identifier-1` of each `CATCH` and no rule for leaving it out; its image `lhpdfc0h.gif` has no capture (`2006`, `2007` answer 404). The Japanese `lrpdfc0h.gif` of Server Express 5.0 and 5.1 draws `{ CATCH 一意名-1 無条件文-2 } ...`, with the bytes of the Japanese pictures of 2.1 to 2.3.
  - Level 16: `HRLHLHPDFC0H` of the English 2.1 (Wayback 20130310212748) references `GUID-56C6A560-…-low.png`, the image of 3.0, and adds the general rule "If identifier-1 is omitted, it is equivalent to specifying the special register EXCEPTION-OBJECT"; the image has no capture (`20130310212748`, `2013`, `2014` answer 404). The managed COBOL reference of 2.1 (`GUID-A29D74AC`) draws `CATCH` and `FINALLY` in brackets.
  - The reserved words table of Net Express 5.0 (`lhares01`), on which the test of level 12 rests, lists `TRY` and `CATCH` as words; it draws no syntax, so it does not contradict this.
  - Levels 13 to 15: no page found; they keep the rule of 12.
- **The Language Reference families which 2.x lacked** (T0102, 2026-12-22). Each of the 55 now names 2.1, has a spec of its own for 2.x, or says `before:`.
  - Compared by the SHA-256 of the pictures of `https://www.amc.rocketsoftware.co.jp/manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/html/<page>` with those of VC30; 289 files stored under `reference/micro-focus/enterprise-developer-<v>-ja` (`sources.tsv`), and three pages of the chapter for RM/COBOL version 12 of ED23 (GUID-B364669E, GUID-C343BC7C, GUID-728852C4).
  - The pictures of 15 families, which a page of 2.1 to 2.3 references, have the bytes of 3.0 (the JVM statements DISPLAY, ACCEPT, EXIT, GOBACK, SORT, MOVE, the local declaration, the type specifier, the method name, DECLARE, CREATE and RESET of a collection, and ASSIGN, ORGANIZATION and STOP RUN of the chapter for RM/COBOL version 2.0); the three pictures of BKUIUIWNSYS003F003 from 2.2 Update 1.
  - Drawn again with other syntax, so specs `@2.1-…`: the class and its header, SET of the JVM reference, the method header (GUID-8A2449BE, 2.1 to 2.2 Update 2 and 2.3), ACCEPT, DISPLAY, the sign and USAGE of the chapter for RM/COBOL version 2.0, and the relation conditions of HRLHLHPDF60B and 60C, which 2.1 to 2.3 draw with the picture of 60D (lhpdf605.gif, HRLHLHPDF605IMG-low.gif).
  - The copies of 3.0: 85 pictures which the specs of 2.x name were fetched from `https://www.amc.rocketsoftware.co.jp/manuals/ED30/Eclipse/<file>` (2026-12-22) and stored in `reference/micro-focus/enterprise-developer-3.0-ja` (`sources.tsv`); the 83 which ED23 also has have the bytes of its copy (GUID-8A2449BE also those of VC30), so the specs which say "the bytes of 3.0" rest on a stored copy. Not found in ED30 (404): HRLHLHDRMF04IMG, a picture of the chapter for RM/COBOL version 2.0 only.
  - The text of the pages of 2.1 checked against the 15 pictures with the bytes of 3.0: it agrees with 11; for four only a part rests on the picture, as amc serves the bytes of 3.0 in its 2.x bundles: literal and WITH NO ADVANCING of DISPLAY (GUID-0740A5E1), CYCLE of EXIT (GUID-331BF2A9), constraints-paragraph of the method (GUID-2D5E9319), the literal sent by MOVE (GUID-CC6330AE); each spec says so in a `#` line.
  - Dated by "Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0" (`reference/micro-focus/visual-cobol-12.0-eclux-en`; the PDF is at `docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/…vvc120.pdf`, the `api/…/resource/` URL answers JSON metadata): the U functions with 2.2 Update 2 (p. 84), NAME, TYPE and SUPPRESS of XML GENERATE with 2.2 Update 2 (p. 84), CONSTANT on a field with 2.2 Update 1 (p. 88), ATTACH and DETACH with 2.2 (p. 92), `$REGION` and the DBCS, KANJI and JAPANESE class tests with 2.3 Update 1 (pp. 75 and 76), DECLARE with 2.0 (p. 101).
  - `JAPANESE` is older than that list says: the NCHAR chapter has the class test in COBOL 3.2, level 10 (additional-topics-49.htm of the Additional Topics as HP printed them for MPE/iX 5.0, `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0`), Net Express 5.0 (`lhedbc0u.htm`) and the English 2.1 (HRLHLHEDBC0U), so the grammar has it from level 10; "new and updated" covers it (T0239).
  - amc serves files of 3.0 in its bundles of 2.x: pictures which no page of that version names (GUID-19C46888 and GUID-BEFE7D3F in ED22U1 and ED22U2, GUID-DAF10DD2 in ED22U2 with EQUAL and EQUALS, GUID-C858519F in ED23), and pictures of the 3.0 names where the page of 2.x draws an older one. So a picture dated only by a file name which the English pages of 2.1 reference is not used: `STOP ITERATOR`, format 5 of `INSPECT`, `ITERATOR-ID` and `XML PARSE` are transcribed from the text of the English 2.1 (HRLHLHPDFC06, HRLHLHPDF90C, the Japanese HRLHLHPDFX14 of 2.1 to 2.2 Update 1, HRLHLHPDFC0F).
  - Read on amc, ED21 to ED23: HRLHLHDBCS0ZU903 ("DBCS and KANJI class tests are not supported"), HRLHLHPDFC06, HRLHLHPDF809, HRLHLHPDF90C, HRLHLHPDFX14, HRLHLHPDFC0F, HRLHLHPDF60B, 60C and 60D, HRLHLHDRMF01 and HRLHLHDRMF01U901 to U935, GUID-09EFFEEC, GUID-4ED9B3DC (the list of statements, no ATTACH or DETACH in ED21 to ED22U2), BKUIUIWNSYS003F003.
  - Answered 404: HRLHLHDRMF01U901, 902, 905, 910, 925 to 935 in all five; U906 and U907 in ED23; BKUIUIWNSYS003F003 in ED21; GUID-E7356F19 before ED23; GUID-FF194F09 before ED22U2; GUID-9D3EA245 (`$REGION`) in all five; the pictures GUID-501EA7C4, AA225442, AB420206, CEC56D88, 30277FCB, E8D2C1D1, 63DF25DD and 5654E958 in all five; C858519F, 4D853FB7, B06EF9E6, EE1CD0E2, 120E9C49, 1CDEB574 and 279929B9 before ED23.
  - The Cumulative Changes of 12.0 and of 10.0 give no date for: TRAILING of INSPECT, boolean COMPUTE, STOP ITERATOR, the phrases of XML PARSE, ACCEPT FROM ENVIRONMENT (format 6), ALLOCATE, FREE, JSON GENERATE, and CODE-SET, RECORD DELIMITER and the CONTROL clause of the chapter for RM/COBOL.
- **The English pictures of 2.1 to 2.3 left on amc** (T0103, 2026-12-22). The sites ED21 to ED23 keep pictures of the English build beside the Japanese pages; 63 of them are stored (`reference/README.md`, the two rows of T0103).
  - Dating rule: a picture which a readable page of that version names (the English 2.1 in `reference/micro-focus/enterprise-developer-2.1-en`, English pages left on the Japanese sites such as GUID-FF194F09 of 2.2 Update 2) dates its syntax. A picture which only the site of a version holds, with no readable page of that version naming it, does not move a level earlier: the later bound stays (PM decision, T0103).
  - Dated by a readable page: format 3 of PERFORM with KEY and VALUE (GUID-FF194F09 of 2.2 Update 2 names GUID-4FAFD785); TRAILING without SEPARATE (HRLHLHDRMF01U908 of 2.3 names GUID-120E9C49); BINARY(n), COMP-4(n), COMP-5(n) (HRLHLHDRMF01U909 of 2.3 names GUID-19C46888); USAGE BIT in 2.1 (GUID-BA7A2ACD, named by HRLHLHPDF40Q of the English 2.1).
  - Not in the English 2.1: NOT before >=, <=, EQUALS and EXCEEDS (HRLHLHPDF605IMG and the operator table HRLHLHPDF616IMG to 623IMG); ON EXCEPTION and ON OVERFLOW of CHAIN (HRLHLHPDF812IMG); OF and IS optional in INVOKE (HRLHLHPDF922IMG); DATE-AND-TIME and DAY-AND-TIME (HRLHLHPDF802IMG).
  - Only on the sites (so not used to date earlier): GUID-2C833D31 first on ED22U1; the READ pictures HRLHLHPDFB06IMG, B09, B10 drawn again on ED22U2; HRLHLHPDFC11IMG, C14, GUID-924AD690, CAD90412, C7FFE7AA, HRLHLHPDF804IMG to 822IMG with the bytes of 4.0 on ED23.
  - Answered 404: GUID-4FAFD785 on ED21, ED22, ED22U1, ED30; GUID-FF194F09 on ED21 to ED22U1; GUID-70A5E06D on ED23; HRLHLHPDF810IMG-low.png on ED21 to ED23; GUID-53ED6D97, 0A73140E, 2A637728 and 5A2A8882 (`.png`) on ED21 to ED23; GUID-C343BC7C and GUID-B06EF9E6 on ED21 and ED22U2; HRLHLHDRMF04IMG on ED23; ED30/html/* (3.0 is under ED30/Eclipse).
  - Wayback Machine: no capture of GUID-70A5E06D (availability API) or HRLHLHPDF810IMG (CDX empty), 2026-12-22.
  - The Cumulative Changes from NX to VC for VS 10.0 give no date for KEY and VALUE in PERFORM, DATE-AND-TIME, POSITION, EQUALS, ADDRESS OF in SET, or RECORD DELIMITER of line sequential files.

<a id="cics-five-options-of-enterprise-developer"></a>

## CICS: five options which Enterprise Developer supports

Searched on 2026-12-21 for what CICS does with `SYSID` of another system, `WRITE` with `RBA` and `XRBA`, `TOKEN` of `READNEXT` and `READPREV`, `SET` of `SEND MAP` and the conversion of containers. The conclusions are in [cics.md](cics.md#five-options-of-enterprise-developer).

Found:

- The labels of Enterprise Developer 11.0 in `reference/micro-focus/other-books/cics-support.tsv` and its pages `HRRHCAPI*.html`: only the labels, no behaviour.
- CICS TS 5.3 Application Programming Reference SC34-7402-00 (`dfhp4h00.pdf`), Application Programming Guide SC34-7401-00 (`dfhp3h00.pdf`) and Intercommunication Guide SC34-7415-00 (`dfht1h00.pdf`) at `https://publibfp.dhe.ibm.com/epubs/pdf/`; also those of 5.2 (`dfhp4g00`, `dfhp3g00`, `dfht1g00`). Not saved in `reference/` (3.5 to 5.9 MB each).
- The pages of CICS TS 6.x and 5.6 for READNEXT, WRITE, "CICS-supported conversions" (dfht8kn) and "Latin-1 and Latin-9" (dfht8c0067), and FILE attributes of 5.5 (dfha4_attributes), through a web fetch.
- CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1 (1991), already in `reference/ibm/`, "Full function BMS", page 189: the page list of `SET` and that the format of the data stream is not guaranteed.
- Bytes 1 and 2 of EIBRCODE for `SYSIDERR`: CICS TS 5.3 API reference SC34-7402-00, EIB fields, EIBRCODE note 1 and figure 5 (printed page 899, page 913 of the PDF), checked on the page text with `pdftotext -raw` (2026-12-21): X'0C00' is "name not that of TCTSE", X'0C04' "name not that of remote TCTSE"; EIBFN X'0E' (`LINK`) has no row for `SYSIDERR`.
- Backout of a `WRITE` to an ESDS: CICS TS 5.3 Recovery and Restart Guide SC34-7424-00 (`dfht2h00.pdf` at the same place, found on 2026-12-21 by trying the names `dfha*`, `dfhe*`, `dfhs1`, `dfht2` to `dfht5`), "Transaction backout", "BDAM files and VSAM ESDS files" (pages 18 and 19): "CICS cannot remove new records added by the unit of work"; the XFCLDEL global user exit may flag the record as deleted, and without one "CICS handles the unit of work as backout-failed"; also "Logical delete not performed" (page 24). Neither is in a description, so `SYNCPOINT ROLLBACK` then stays refused.
- `TOKEN` of `READNEXT` and `READPREV` (2026-12-22, the text of SC34-7402-00 by `pdftotext -layout`): READNEXT, pages 457 ("CICS supports only one TOKEN in a browse sequence", "An UNLOCK in a browse invalidates the TOKEN returned by the last request") and 462 (TOKEN, UPDATE: "If you specify UPDATE, you must also specify TOKEN"); READPREV, page 472 (its TOKEN text lists no `RESETBR`); DELETE, TOKEN on page 150 ("returned on a previous READ UPDATE or BROWSE for UPDATE request") and RESP2 47 on page 151; UNLOCK, pages 721 and 722 ("It only invalidates the TOKEN value so that it cannot be used to complete an update"; with the TOKEN of a READNEXT or READPREV UPDATE "the UNLOCK command invalidates the TOKEN value").

Not found:

- How VSAM counts the address of a new record of an entry-sequenced file, in the pages of CICS: WRITE only says that CICS calculates it. The File Handler of Micro Focus (Server Express 4.0 SP2, `fhexfh.htm` at amc.rocketsoftware.co.jp, "Relative Byte Addressing") says where it puts the address, not how it counts it. The pages EXTENDEDESDS (GUID-1833BA68), EXTENDEDESDSXRBA (GUID-391E537A) and SXRBAFORMAT (GUID-6996F4F6) of Enterprise Developer 11.0 only switch extended files on. A web search (`Enterprise Server ESDS "relative byte address" Micro Focus file handler record sequential RBA offset`; `z/OS DFSMS Using Data Sets "relative byte address" "control interval" ...`) found the pages of the File Handler and of DFSMS on control intervals, not a rule for CICS.
- The bytes of the data stream which BMS returns with `SET`: neither the API reference nor the Application Programming Guide of 5.3, nor SC33-0512-1.
- Whether the files of Enterprise Developer are in RLS mode: the pages of READNEXT and READPREV (HRRHCAPIAR02, AR03) give only labels.
- For `TOKEN` of `READNEXT` and `READPREV`, the pages of READNEXT, READPREV, REWRITE, DELETE and UNLOCK of 5.3 do not say: whether `REWRITE`, `DELETE` or `UNLOCK` of a file ends a token of a browse which it does not name (refused); which condition a token gives after it is no longer valid (the texts of `INVREQ` 47 speak of a read for update; 47 is inferred from UNLOCK); whether `RESETBR` ends a token of `READPREV` (inferred from "only one active TOKEN at a time for a given REQID").
- Which technique (round trip, enforced subset, ...) the conversion image of CICS uses: neither dfhp3_dcprep nor a web search (`CICS "Enabling Unicode data conversion by z/OS" CONVERSION technique search order ...`), which found only the advice of Db2 to use `ER`.
- The bytes of CICS's own conversion tables: "Earlier releases of CICS used a set of tables to carry out conversions, and conversions that use those tables continue to be supported" (Application Programming Guide 5.3, dfhp3_dcprep), but no page found gives them.
- `https://www.ibm.com/docs/...` and `https://www.ibm.com/docs/en/SSGMCP_5.6.0/pdf/api-reference_pdf.pdf` answer 403 to curl; the web fetch reads the HTML pages. `dfhp4h01.pdf` answers 404. `dfha4_attributes` of 6.1 answers 404.

<a id="cics-container-conversion"></a>
## CICS: the conversion of containers

Searched on 2026-12-22 for the code pages of `FROMCODEPAGE` and `INTOCODEPAGE`, the value of `CONVERTST(NOCONVERT)` and the byte orders of the CCSIDs 1201 and 1202 (ledger T0061). The conclusions are in [cics.md](cics.md#conversion-of-containers).

Found:

- The IANA names of the code pages: CICS TS 5.3 Intercommunication Guide SC34-7415-00 (`dfht1h00.pdf`, `reference/ibm/`), chapter 35 "CICS-supported conversions" (dfht8kn), tables 33 to 69, pages 361 to 373, read with `pdftotext -raw`.
- That case does not count in these names: the IANA registry "Character Sets" (`https://www.iana.org/assignments/character-sets/character-sets.xhtml`): "no distinction is made between use of upper and lower case letters".
- `NOCONVERT` is 734 in "CVDAs and numeric values" (dfha813), already in `crates/cobaltite-ir/src/cvda.txt`.
- The options and conditions: CICS TS 5.3 API reference SC34-7402-00, PUT CONTAINER (pages 428 to 431) and GET CONTAINER (pages 284 to 288).
- "Handling CCSID 1200": Application Programming Guide 5.3 SC34-7401-00 (dfhp3_dcprep, page 296): 1200 is big-endian unless a byte order mark says otherwise, and CICS converts between 1200, 1201 and 1202 itself.

Not found:

- Which byte order the CCSIDs 1201 and 1202 have (found later by T0141, see below). Searched: the three CICS TS 5.3 books above; z/OS 2.4 XML System Services SA38-0681-40 (`reference/ibm/`, only "UTF-16 (big endian) 1200"); Enterprise COBOL 6.4 Language Reference (only the words big-endian, little-endian and byte order mark); the CDRA package index `tabindex.txt` (`reference/ibm-cdra/intro.zip`, only 1200). `https://www.ibm.com/docs/api/v1/content/...` answers 403 to curl, the Wayback Machine was offline, and the PDF names `cunu100_v2r3` to `cunu100_v2r5` and `cunu1a00` to `cunu1a30` (z/OS Unicode Services) answer 404 at `publibfp.dhe.ibm.com/epubs/pdf/`.

### The byte order of CCSIDs 1201 and 1202

1201 is UTF-16 big-endian and 1202 is UTF-16 little-endian; 1200 is UTF-16 big-endian too (searched 2026-12-22, ledger T0141). Both IBM's CCSID registry and CICS's own table of code pages say so.

Found:

- CICS TS 5.3 Internet Guide SC34-7416-00 (`reference/ibm/cics-ts-5.3-internet-guide-sc34-7416-00.pdf`), Appendix A "HTML coded character sets", Table 27, page 396: "Unicode UTF-16 big-endian utf-16be 1201" and "Unicode UTF-16 little-endian utf-16le 1202"; "UTF-16 utf-16 1200". The appendix says "All of these values are valid for code page conversion options" of WEB RECEIVE and WEB SEND (client and server), WEB CONVERSE, DOCUMENT RETRIEVE, WEB READ FORMFIELD and WEB STARTBROWSE FORMFIELD.
- The same rows in CICS TS 5.2 Internet Guide SC34-7281-00 (`reference/ibm/cics-ts-5.2-internet-guide-sc34-7281-00.pdf`) and on the CICS TS 5.6 page "HTML coded character sets" (dfhtldy, `https://www.ibm.com/docs/en/SSGMCP_5.6.0/reference-connectivity/web/dfhtldy.html`, read with the web fetch).
- IBM Globalization, CCSID information documents (CDRA registry; Wayback captures in `reference/ibm/globalization-ccsid/`): CCSID 1201 (04B1, capture 2014-11-30) "Data is big endian order", encoding scheme 7200; CCSID 1202 (04B2, capture 2016-06-16) "Data is in little endian order", encoding scheme 720B; CCSID 1200 (04B0, capture 2016-03-27) "Data is big endian order", encoding scheme 7200.
- The encoding schemes page (`es.html`, capture 2018-04-05): 7200 "Unicode, UCS-2, including UTF-16 to allow for support of surrogates, Big Endian order"; 720B the same with "Little Endian order".
- The two pages differ only in the private use area: 1200 has "PUA of the BMP is IBM default in the last 256 code positions", 1201 "PUA of the BMP is generic UDCs in all code positions" (same pages). Inference, not stated by IBM: the private use area stays the same in a conversion between 1200 and 1201, so the bytes stay unchanged, but only for 1200 data without a byte order mark; dfhp3_dcprep (5.3, page 296) says "CICS respects the byte order marker for inbound conversions", so 1200 data with a BOM does not keep its bytes.

Still open (not part of the byte order):

- Whether CICS honours or strips a byte order mark at the start of 1201 or 1202 data. dfhp3_dcprep (5.3, page 296) says only "CICS respects the byte order marker for inbound conversions" and "All outbound data for CCSID 1200 is UTF16-BE"; no page found says what a BOM in 1201 or 1202 data does.
- Whether CICS gives on a byte order mark at the start of 1200 data (searched 2026-12-22, ledger T0147). dfhp3_dcprep says the mark gives the byte order of the rest, but not whether the mark itself stays. Cobaltite refuses such data, as the other sources do not agree:
  - The Unicode Standard 15.0, chapter 3, section 3.10 (`reference/unicode/unicode-15.0-ch03.pdf`, page 131), D98: "In the UTF-16 encoding scheme, an initial byte sequence corresponding to U+FEFF is interpreted as a byte order mark ... The BOM is not considered part of the content of the text." D96: "In UTF-16BE, an initial byte sequence <FE FF> is interpreted as U+FEFF zero width no-break space."
  - IBM's CCSID 1200 document gives encoding scheme 7200, "Big Endian order", and not 720F, whose "endianness is determined by byte order mark (BOM)" (`es.html`). By the Unicode Standard, a leading FE FF in such data is content (D96), not a mark.
  - CICS still says it "respects the byte order marker" for 1200, which only the UTF-16 encoding scheme (D98, scheme 720F) has. Internet Guide 5.3 Table 27 names 1200 `utf-16` and 1201 `utf-16be`, but no page says what the transformation then writes.

Searched without a new answer: CICS TS 5.6 "Unicode data" (gmgm001, only 1200, 13488 and 17584, all big-endian without a BOM); IBM i 7.4 "CCSID values defined on IBM i" (1200 and 13488 only); Db2 for LUW 11.5 "Supported territory codes and code pages" (1200 only in the part read). CICS TS 4.x Internet Guide SC34-5445-00 (`dfhtl00.pdf`) was fetched for comparison and has no table of UTF-16 byte orders. The z/OS Unicode Services User's Guide and CDRA SC09-2190 were not needed after these sources.

<a id="procobol-comp5-format"></a>
## Pro*COBOL: the options COMP5 and FORMAT

Checked on 2026-12-21 and 2026-12-22 for [input.md](input.md#comp5-and-format) (ledger T0069).

- **Local manuals, `reference/oracle/`, searched for COMP5, COMP-5, FORMAT=, TERMINAL, VARIABLE, pcbcfg.**
  - Programmer's Guides 8.0.5, 8.1.5, 8.1.6, 9.0 (A89865-01), 9.2 (A96109-01), 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23 and 26 (PDF), and the Japanese HTML of 26: COMP5 is never in a table of options. The guides only have the note on byte-swapped platforms (14-7 of 10.2), "Byte-Order of Binary Data" (A-2 of 10.2; A.1.7 of 26, GUID-1DC74BAF), COMP5 for the SQLDA and for INTEGER buffers on byte-swapped platforms (11-3 and Table 11-2 of 10.2; GUID-BD97527B and GUID-55C667BD of 26), and from 26 on "not supported on SPARC Solaris 64 bit" (GUID-AFBB4EE2) and "not available on SPARC Solaris 64 bit" (GUID-2A80FF01).
  - FORMAT: `{ANSI | TERMINAL}` in 8.0.5 to 10.2; TERMINAL "columns 1 through 6 are omitted, making column 7 the left-most column" in 8.0.5 (3-2), "can begin in column 1 (the left-most column), or column one can be the indicator area" from 8.1.5 on (8.1.5, 2-12; 9.0, 9.2 and 10.2 the same); `{ANSI | TERMINAL | VARIABLE}` from 11.1 on (11.1, 14-17; 26, GUID-B054DAC4); "Flexible B Area Length" from 11.1 on (11.1, 5-16; 26, GUID-B871F7A4).
  - Getting Started for Windows 8.1.6 (A73024-01, 2-3), 9.0.1 (A90168-01, 2-3), 9.2 (A96113-01, 2-3), 10.1 (A96113-03), 10.2 (A96113-04, 2-2) and the Japanese of 10.1 (B13655-01) and 10.2 (E05651-01, `build.htm#sthref64`): the only description of the option, `COMP-5= yes | no` in `pcbcfg.cfg`, with what YES and NO do. 8.1.6 has it for Fujitsu COBOL too ("comp5 must be set to yes").
  - Pro\*COBOL Supplement 1.8 (A42524-1, chapter 1 Coding Area; chapter 4, SQLDA): TERMINAL drops columns 1 to 6; COMP5 for the SQLDA on byte-swapped platforms. Programmer's Guide to the Oracle Precompilers 1.8 (A42525-1, chapter 6): COMP5 "on byte-swapped platforms that use MicroFocus COBOL"; `FORMAT={ANSI|TERMINAL}`.
  - Release Notes 12.1 to 23: "Pro*COBOL no longer creates over 72 columns when a variable is modified by varying with comp5=yes (14708769)" (12.2 and 23, fixed bugs). README of 11.1 (Japanese, E05740-04), fixed bugs: 453141, comp5=yes did not change COMP-4 into COMP-5 (so COMP-4 is converted too); 470161, COMP5 was generated instead of COMP-5 on some platforms; 707568, a line starting in column 1 with FORMAT=TERMINAL gave a precompiler error; 804021, with format=terminal the generated sql-runtime-vars were put in column 7, not 0. None tells which items are converted.
  - IRECLEN, 2026-12-22: `IRECLEN=integer`, default 80, "Cannot be entered inline", "should not exceed the value of ORECLEN", maximum "system-dependent", in every release: Precompilers 1.8 (A42525-1, chapter 6), 8.0.5 (7-25), 9.2 (14-25), 10.2 (14-19), 11.1 (14-20), 26 (14.8.25, GUID-251BA944); ORECLEN default 80 (26, GUID-0CB1B401). No page tells what happens to text after column IRECLEN.
- **Web, 2026-12-22.**
  - Pro\*COBOL Precompiler for Windows NT and Windows 95/98, Getting Started, 8.1.5 (A67993-01), chapter 2, https://docs.oracle.com/cd/A69464_01/nt_815/server.815/a67993/Output/ch2.htm: the same table for Fujitsu and Micro Focus; the configuration file of 8.1.5 "has the following option: comp5=yes". No default for the option itself.
  - Searches for an Administrator's Reference for Linux and UNIX with COMP5: none found. A search result names My Oracle Support note 412258.1: on Linux x86-64 and Solaris x86-64, 10.2.0.1 to 10.2.0.4, precompiling with COMP5 gives "PCB-S-0001: CMD-LINE: Option does not exist: comp5". The note needs a login and was not read.
  - The mirror of the Getting Started 8.0.4 (a55974) at www.bnl.gov redirects to another host and was not followed: it is not a site of Oracle.
- **Columns 73 to 80 with FORMAT=ANSI, 2026-12-22.** Only 8.0.5 speaks of them: "You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)" (Programmer's Guide 8.0.5, 3-2). The guides 8.1.5, 9.2, 10.2, 11.2, 12.2, 19, 23 and 26 only give area B, columns 12 to 72 (10.2, 2-8; 26, GUID-776F3ADD), and are silent on columns 73 to 80. Cobaltite follows 8.0.5 and ignores them without a remark.
- **What none of them says:** which items are "potential host variables", what NO does with a COMP-5 host variable, and what happens to text after column IRECLEN.

<a id="openesql-odbc"></a>

## Micro Focus: OpenESQL through ODBC

Searched on 2026-12-22 for [A database through ODBC](input.md#a-database-through-odbc): how OpenESQL finds the database, the forms of CONNECT, SQLCODE and SQLSTATE of errors of the driver, and the binding of host variables.

- **Found, in `reference/micro-focus/visual-cobol-11.0-ja/`:** CONNECT (HRDBRHESQL07), SQL/COBOL データ型マッピング (HRDBRHESQL13), the SQLCA (HRDBRHESQL15), SQLSTATE 値 (HRDBRHESQL16), SQLCODE 値 (HRDBRHESQL17), DB, DBMAN, TARGETDB, ALLOWNULLCHAR, AUTOFETCH (HRDBRHSQLO0G, 0H, 12, 04, 07), WHERECURRENT (GUID-DC52546D), DBMAN ユース ケース (GUID-0CF47CF6), COBES0201 and COBES0208.
- **Fetched on 2026-12-22 into `visual-cobol-11.0-ja/`**, from `https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>`: ODBC (GUID-59EAB9A1), ODBC ドライバーとデータ ソース名 (GUID-48A46C68), ODBC での OpenESQL の使用 (GUID-B2350B0D), データベース接続 of OpenESQL (GUID-CFEF4211) and of JDBC (GUID-0FF2CB36), and the two pages of the database file handler (GUID-40748F62, GUID-2B444A32), whose connection strings are for MFDBFH, not for `EXEC SQL`.
- **Fetched into `visual-cobol-12.0-en/`** by `tools/mf-manuals/rocket.js` from the bundle `visualcobolvs_ug_120`: OpenESQL Preprocessor Options (lnp1742952472170), DBMAN Use Case Scenarios (hib1742952472498), Database Connections (nbj1742952474252), the ODBC subtree (ivi1742952477591, with SQL Error Mapping rzl1742952189757), COBOL Program Migration Support (xva1742952473999), Database Management Systems (txg1742951277566), and the pages of datetimes, fixed-length strings, cursors, stored procedures, data type mapping and known issues. CONNECT (bcj1764777205979), TARGETDB (qqt1742952490982) and the data type mappings (uie1742952528511) were there already.
- **Fetched into `vcedmessages-12.0-en/`** from the bundle `vcedmessages_rg_120`, which the page OpenESQL Messages (npf1769159809345) of 12.0 points to: SQLSTATE Values (fne1742952527671) and SQLCODE Values (hqm1742952528237). Ten guessed names of that bundle (`visualcobol_msgs_120` and others) answered 404; its name was in the link of npf1769159809345.
- **Fetched into `enterprise-developer-12.0-en/`** from `enterprisedevelopereclwin_ug_120`: DIALECT of HCOSS (tko1742951800123) and of HCOPG (ogr1742952786371), with the subtrees of HCOSS (fic1742951274375) and HCOPG (yst1742952179873).
- **SQLCODE of an error of the driver.** The SQLSTATE page says -10000 for every class but `01` and `IM` in Server Express 5.1 WP2 (rhesql16), Visual COBOL 11.0 (HRDBRHESQL16) and the messages of 12.0 (fne1742952527671). The SQLCODE page says "database-provided SQLCODE values" from Visual COBOL 8.0 on (HRDBRHESQL17 of 3.0 to 7.0 lists the values without that sentence), but its only value for an error of ODBC is still -10000. No page gives the SQLCODE of class `IM`, nor says that the native error of ODBC goes to SQLCODE.
- **The web** (2026-12-22): a search for the messages reference with "-10000" found the pages above on microfocus.com and docs.rocketsoftware.com, and a thread of the Rocket community, which is no manual.
- **Not found:** a directive or an option which chooses the database; what `CONNECT WITH PROMPT` does without a dialog; what of the diagnostics of ODBC goes to `SQLERRD(1)` and `SQLERRD(2)` ("SQL server error number", "SQL server severity": iaf1742952518103 of 12.0, rhesql15 of Server Express 5.1 WP2); the SQLSTATE of a failed `INIT`; which `SELECT`s OpenESQL recognises with `NOALLOWSERVERSELECT`; OS authentication with databases other than Oracle, Db2 and SQL Server.
- **Conflicts and gaps noted on review (2026-12-22):** `DB` is the ODBC DSN in HRDBRHSQLO0G, but GUID-CFEF4211 has `INIT` name the data source and `DB` the database. The 11.0 page of `WHERECURRENT` has "Windows only" in an HTML comment, not shown; hff1742952527287 of 12.0 has no such note. `DIALECT` is absent from the option list of Visual COBOL 12.0 (iog1742952486558), which is the only ground for "Visual COBOL has no such option". All four were searched again the same day (below).

### Searched again: WITH NO PROMPT, INIT and DB, WHERECURRENT, DIALECT, statement prefixes

Searched on 2026-12-22 (T0131), on the user's request to search unclear points wider, in other versions and languages and on the web.

- **`WITH NO PROMPT`: not described anywhere; `WITH PROMPT` differs by platform.**
  - Local `reference/micro-focus/`: the CONNECT pages of Server Express 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 (`dbembe.htm`) and 5.1 WP2 (`rhesql07.htm`), Visual COBOL and Enterprise Developer 3.0 to 11.0 in English and Japanese (`HRDBRHESQL07`), 12.0 (`bcj1764777205979`). All have `WITH [NO] PROMPT` in the syntax and explain only `WITH PROMPT`. The Japanese pages translate the same sentence.
  - Server Express 2.0 to 4.0 `dbembe.htm`: "The WITH PROMPT option has no effect in a UNIX environment." Server Express 5.1 WP2 dropped the note.
  - `dbesql.htm`, under Oracle OCI: "WITH PROMPT parameter on CONNECT statement (not available on UNIX)" in Net Express 5.0, 5.0 WS3, 5.1 WP1 and 6.0 and Server Express 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 SP2 (also the Japanese `classic/dbesql.htm`), 5.0 and 5.1 WP2. Net Express 4.0 has "WITH PROMPT parameter on CONNECT statement" without the parenthesis (corrected on review, 2026-12-22); Net Express 3.0 and 3.1 have no such list.
  - No local page has `NOPROMPT`, `SQL_DRIVER_` or `SQLDriverConnect`.
  - The search API of docs.rocketsoftware.com (`https://docs-be.rocketsoftware.com/api/search?q=<words>&page=<n>`, found on 2026-12-22; `/api/bundle` and `/api/bundles` answer 404): "CONNECT WITH NO PROMPT OpenESQL", "SQLDriverConnect", "NOPROMPT ODBC connection OpenESQL" found only the CONNECT pages above and pages of the OpenESQL Assistant.
  - The bundle `netexpress_ug_51wrappack1_html` has no `rhesql07.htm` (404).
  - The web (English, Japanese): Microsoft's SQLDriverConnect reference, Db2 CLI and MariaDB Connector/ODBC describe `SQL_DRIVER_NOPROMPT` of ODBC, which is not OpenESQL. A thread of the Rocket community (2012, "sql error 19703 in connect command ...") uses `CONNECT TO :svr USER :usr-pass WITH NO PROMPT` in a sample but explains nothing. microfocus.com `server-express/sx11/books/dbembe.htm` answered 404; its pages of Visual COBOL 4.0 redirect to opentext.com 404.
  - The Wayback Machine (`archive.org/wayback/available`, CDX) answered "Temporarily Offline" on 2026-12-22.
  - Searched again on review (2026-12-22) for whether a form without `WITH PROMPT` prompts, without an answer, so the doc states it as Cobaltite's decision:
    - grep of `reference/micro-focus/` for `NO PROMPT`, `NOPROMPT` and "prompt(ed) for the connection, login, password or user": only `-noprompt` of cbl2xml (Server Express 4.0 SP2 `dixmls.htm`) and an exit prompt of the SQL utilities (Server Express 5.0 `rhsqup0h.htm`).
    - Net Express 3.0 and 3.1 `dbesql.htm`, the sample connect.app: "Four tests which perform connects and disconnects using a variety of syntax options are run. The fifth test displays an SQL Data Sources dialog." The page does not say which syntax each test uses, and the source of the sample is not in `reference/`.
    - The Japanese HRDBRHESQL07 of Visual COBOL 11.0 translates the one sentence on `WITH PROMPT` and says nothing more.
    - The search API: "WITH PROMPT CONNECT" found only rhesql07 of Server Express 5.1 WP2 and CONNECT of Enterprise Developer 10.0 (cne1764778501751); "SQL_DRIVER_COMPLETE", "ODBC driver prompt connection dialog" and "prompt connection details" found pages of other Rocket products (Vertica, Cypress, SB/XA).
    - A web search for `"WITH NO PROMPT" "EXEC SQL CONNECT" OpenESQL` found the CONNECT pages of Visual COBOL 4.0 and Server Express 1.1 and 2.0, and the OpenESQL Assistant page HCOMDBSASSS022 (it generates "a CONNECT statement" from the current data source, without saying which clause; Japanese copy of Enterprise Developer 2.3 in `reference/`). microfocus.com `visual-cobol/vc60/EclWin/HCOMDBSASSS022.html` answered 301.
- **INIT and DB: resolved for the pages of the options.**
  - Net Express 3.0 `dbesql.htm` (Wayback copy of supportline nx30books), 7.4 Database Connections: "the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option."
  - `DB` "The name of the data source to connect to": Net Express 3.0, 3.1, 4.0 and Server Express 2.0 to 4.0 SP2 `dbesql.htm`, Server Express 5.1 WP2 `rhsqlo0g.htm`, Enterprise Developer 2.2 and 2.3 Japanese `HRDBRHSQLO0G`. "An ODBC DSN": VC 11.0 HRDBRHSQLO0G, 12.0 njx1742952484881.
  - `INIT` has no name to give: `INIT[={[PROT|P]}]` (ibk1742952485065 of 12.0, HRDBRHSQLO0P of 8.0); the `INIT` of the Db2 preprocessor (pev1742952501134) and its `DB`, "the name of the database" (vlq1742952498715), are other options.
  - `INIT=S` and `INIT=X`, which the Comments of ibk1742952485065 (also 11.0, HRDBRHSQLO0P of 3.0 to 11.0 in English and Japanese) name, are values of that Db2 `INIT`: `INIT[={[PROT|P] | S | X}]`, shared and exclusive mode (pev1742952501134 of 11.0 and 12.0, Japanese HRDBRHDB2O10 of 3.0, 10.0 and 11.0). The OpenESQL syntax has them in no version: `INIT[={[PROT|P]}]` (ibk1742952485065, HRDBRHSQLO0P), `[NO]INIT` (Server Express 4.0 SP2 `dbesql.htm`, 5.1 WP2 `rhsqlo0p.htm`).
  - The search API found "INIT - to identify the data source name" only on the overview Database Connections: Enterprise Developer 8.0 (GUID-CFEF4211), Visual COBOL 9.0 (bxw1743705254836), Enterprise Developer 10.0 (qek1743377705641) and 12.0 (nbj1742952474252).
- **WHERECURRENT "Windows only": an old note, withdrawn.**
  - GUID-DC52546D in `reference/micro-focus/`: the note is shown in Visual COBOL 4.0 and Enterprise Developer 4.0 (Japanese); inside `<!-- -->` in the Japanese pages of 5.0, 6.0, 7.0, 8.0, 10.0 and 11.0; absent in the Japanese pages of 9.0 and the English pages of 5.0 to 8.0. The search API finds it in Enterprise Developer 8.0, Visual COBOL 9.0 and Enterprise Developer 10.0 and 12.0 without a note.
  - The contents of `visualcoboleclux_ug_120` and `enterprisedevelopereclux_ug_120` (Visual COBOL and Enterprise Developer 12.0 for Eclipse on Linux/UNIX) have `WHERECURRENT` (hff1742952527287). Fetched by `tools/mf-manuals/rocket.js` into `reference/micro-focus/visual-cobol-12.0-eclux-en/`, with CONNECT, DB, INIT and Database Connections of that book.
  - Bundle names tried for the Linux/UNIX books: `visualcoboleclipseunix_ug_{90,100,110,120}`, `visualcobolunix_ug_120`, `enterprisedevelopereclunix_ug_120`, `visualcoboleclipselinux_ug_120`, `enterpriseserverunix_ug_120` answered 404; `visualcoboleclux_ug_120` and `enterprisedevelopereclux_ug_120` answered 200; the search API also shows `visualcoboleclipseux_ug_90`, `_100` and `entdeveclipseux_ug_100`.
- **DIALECT: Enterprise Developer only.**
  - iog1742952486558, the general list of SQL compiler directive options, is the same page in Visual COBOL and Enterprise Developer 11.0 and 12.0 and has no `DIALECT` in either.
  - Enterprise Developer 12.0 has `DIALECT` under "SQL Compiler Directive Options - HCOSS" (rtw1742951807493) and "- HCOPG" (aod1742952786018). The contents of Visual COBOL 12.0 for Visual Studio (`visualcobolvs_ug_120`) and for Eclipse on Linux/UNIX (`visualcoboleclux_ug_120`) have neither; the Linux/UNIX book of Enterprise Developer 12.0 has `DIALECT` (tko1742951800123).
  - rme1742952214503 (Enterprise Developer 12.0, Developer: My Application Uses DB2): "Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server." Fetched into `enterprise-developer-12.0-en/`.
  - Enterprise Developer 2.2 Update 1, 2.2 Update 2 and 2.3 (Japanese, GUID-CC2FB14F) have the default `DIALECT=MAINFRAME`; 12.0 has `DIALECT=NONE`.
- **Statement prefixes.**
  - omn1742951800388 (HCOSS): `[NOPLAN]`, `[MAINFRAME]`, `[NODIALECT]`; pul1742952785439 (HCOPG): `[MAINFRAME]`, `[NODIALECT]`.
  - yke1742951800539, Application Progression from DB2 to SQL Server, stage 4, `DIALECT` `NONE`: "Remove all [MAINFRAME] and [NODIALECT] statement prefixes specified for previous stages. These prefixes cause compilation errors when DIALECT is set to NONE. However, you can specify the [NOPLAN] prefix on statements of your choice."
  - No Visual COBOL page has `NOPLAN` (local grep; search API "NOPLAN statement prefix" found only Enterprise Developer 7.0, 10.0 and 12.0).
  - omn1742951800388 and pul1742952785439, Dependencies: "Statement prefixes must be used in conjunction with the DIALECT compiler directive option." omn1742951800388 on `[NOPLAN]`: "not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time"; its Example 1 adds the bind script and the stored procedures of `ACCESS`. No page found says how the results of such a statement differ from those without the prefix (searched on review, 2026-12-22: the pages above, tko1742951800123, yke1742951800539).
  - The `DIALECT` page of HCOPG lists no prefix for `NONE` (ogr1742952786371), and qqt1742952490982 says "When using HCOPG, the TARGETDB directive is mandatory as well as DIALECT=MAINFRAME"; no page says which of the two `DIALECT` pages holds for `NONE` with `TARGETDB` of PostgreSQL.

<a id="cics-ims-implementations"></a>
## CICS and IMS: implementations and translator options

**Searched on 2026-12-22 without result** (ledger T0071). No manual found gives ED's EXECDLI option, the layout of ED's DFHEIBLK, a character-set directive for BMS, ED counterparts of `SYSEIB` and `NOLENGTH`, or the encoding of the EIB in TXSeries. The conclusions are in [precompilers.md](precompilers.md#subsystems-the-product-decides-not-the-dialect).

- Enterprise Developer 11.0, Japanese:
  - the `CICSECM` option `EXECDLI` has no page of its own; HRCORHCPRE01 lists it, nothing more;
  - no page gives the layout of ED's DFHEIBLK copybook;
  - no BMS directive for the character set (none in the list of HRCORHBMSD01);
  - no `CICSECM` counterpart of `SYSEIB` or `NOLENGTH` (none in HRCORHCPRE01).
- TXSeries for Multiplatforms 8.2 (c_data_cnvrsn) and 10.1 (summary of data conversion; converting between EBCDIC and ASCII): IBM Docs returned only the index, nothing on the encoding or byte order of the EIB.
- Web searches:
  - `Enterprise Server MF_CHARSET EBCDIC CICS region CHARSET directive programs must match`: the same text in ED 2.3, 3.0 and 7.0, nothing specific to CICS;
  - `Enterprise Developer CICS EBCDIC program DFHAID BMS mapset compile EBCDIC`: GUID-426871B3 and IBM's pages on CICS data conversion, nothing on the DFHAID values in ED.
- IBM IMS manuals: none in `reference/`. The byte order of the PCB rests on its COMP declarations and is not cited separately.

<a id="mq-opentp1-implementations"></a>
## IBM MQ and OpenTP1: implementations and data

**Searched on 2026-12-21 and 2026-12-22 without result** (ledger T0072). No Micro Focus page tells how a COBOL program calls MQ or gives MQ directives, and the IBM MQ page on encodings, q091390_, does not give MQENC_NATIVE for Micro Focus COBOL on Linux or AIX. The conclusions are in [precompilers.md](precompilers.md#subsystems-the-product-decides-not-the-dialect).

- `reference/`, all vendors, grep for OpenTP1, MQSeries, WebSphere MQ, MQGET, MQCONN. Found only:
  - Server Express 4.0 SP2 `thesmc13.htm` (a note on ESMAC trace);
  - Object COBOL 4.1 `prwrit.htm` (SERIAL and thread_safe for "MQSeries Three Tier");
  - the ED and Visual COBOL Japanese tables of contents (ES MQ listener, MQ-IMS bridge).
- ibm.com/docs with curl: an "IBM notice: The page you requested cannot be displayed" page (bot block). The pages were read with a web fetch instead, so nothing was saved to `reference/`.
- microfocus.com/documentation (the ES for .NET MQI page GUID-18144D1A-374C-4262-B077-9A03BDEC62D0 of ED 5.0, and the ACUCOBOL page): 403. dl.microfocus.com redirects to a 403. The ACUCOBOL page was read from the Wayback Machine (id_, 2024).
- IBM MQ 9.4 "Preparing COBOL programs in Linux" by its topic URL returned only the table of contents, so the 9.2 page q028500_ was used.
- MQENC_NATIVE for Micro Focus COBOL on Linux and AIX: not on q091390_. Still open.
- Whether CSQUCVX and crtmqcvx accept COBOL: only C is documented (a search result; the page was not opened).
- ISO/IEC 1989:2014 sample: no text on the communication facility (it is only a sample).
- Downloads: none. `reference/hitachi/3000-3-d55-a0.pdf` was saved by T0066 and is registered by T0106.

<a id="nist-suite-and-copybooks-licence"></a>
## Licences: the NIST COBOL 85 test suite and the built-in copybooks

Searched on 2026-12-22 (ledger T0111). This is a record of what the sources say, not legal advice.

**The NIST COBOL 85 test suite (CCVS85, `newcob.val`) is not a work of the US Government, and no licence for it was found.** NIST names the National Computing Centre (UK) as its author, the programs themselves print "COPY - NOT FOR DISTRIBUTION", and nobody who distributes it states terms. So no program of the suite is in the repository. The tests read `NC215A.CBL` and `SQ101M.CBL` from the suite at test time, as GnuCOBOL and GCC do (`nist_programs_match_java` in `crates/cobaltite-cobol/tests/golden.rs`); `crates/cobaltite-cobol/tests/licence.rs` checks that none is in the test data.

- NIST, "COBOL Test Suites", `http://www.itl.nist.gov/div897/ctg/cobol_form.htm` (Wayback captures from 1997-06-16 to 2023-05-31): "The COBOL85 test suite is a product of the National Computing Centre, UK." The page gives no licence and no copyright statement. In 1997 it asked for a name, e-mail address and organisation before the download. From 1999 to 2023 it linked `newcob.val.Z` (4417 KB, 5/27/99) directly. On 2026-12-22 the page and `suites/newcob.val.Z` redirect to `https://www.nist.gov/itl`.
- 17 U.S.C. 101 and 105 (law.cornell.edu): "Copyright protection under this title is not available for any work of the United States Government". Such a work is one "prepared by an officer or employee of the United States Government as part of that person's official duties". The National Computing Centre was neither.
- NIST, "Copyright, Fair Use, and Licensing Statements for SRD, Data, Software, and Technical Series Publications" (updated 2026-11-05): "The software developed by NIST employees is not subject to copyright protection within the United States"; "Some works published by NIST may have been written by third parties and may be subject to copyright protection."
- NTIS record PB89151310, "COBOL 85 Compiler Validation System (CCVS 85) User Guide (Version 2.0)", 1986: the corporate authors are the National Computing Centre Ltd., Manchester, and the Office of Software Development and Information Technology, Falls Church (GSA). The suite itself was sold on tape as PB89-151260. The record gives no terms.
- The suite as GnuCOBOL mirrors it (`https://gnucobol.sourceforge.io/files/newcob.val.tar.gz`, `newcob.val` of 2016-04-22, header "CCVS85 VERSION 4.0 01 OCT 1992"):
  - The heading lines of the programs say "CCVS85 4.2 COPY - NOT FOR DISTRIBUTION" (three FILLERs of `CCVS-H-2A`), "FOR OFFICIAL USE ONLY" and "COPYRIGHT 1985" (some say "COPYRIGHT 1985,1986"). `NC215A.CBL` (lines 146 to 171) and `SQ101M.CBL` (lines 357 to 380) have the same lines.
  - The communication and debug programs say "CCVS74 NCC COPY, NOT FOR DISTRIBUTION.".
  - No line names a holder of the copyright, and none gives a licence.
- GnuCOBOL 3.2 does not ship the suite. `tests/cobol85/README` and `Makefile.am` download it from `URL_NEWCOB_Z = https://www.itl.nist.gov/div897/ctg/suites/newcob.val.Z` or `URL_NEWCOB_TAR_GZ = https://gnucobol.sourceforge.io/files/newcob.val.tar.gz`. The source package `gnucobol3` 3.2-4 of Debian (sources.debian.org) also has no `newcob.val` in `tests/cobol85`.
- GCC mailing lists:
  - Tim Josling, 2003-05-06, gcc list: "While they have given permission to use the suite freely, it is not public domain, nor copyright FSF." Geoff Keating's answer: "It would depend on the exact license."
  - James K. Lowden, 2025-02-04, gcc-patches, "Re: The COBOL front end, in 8 notes + toplevel patch": "The code has neither license nor copyright notice." He also says that the CCVS user guide bears "Copyright 1993 The National Computing Centre Limited All rights reserved" and that "CCVS funding came from the US government".
  - Richard Biener, quoted by Simon Sobisch, 2025-04-07: a harness "plus a contrib/download_cobol_nist script that downloads the NIST file". In other words, download at test time, not a copy in the tree.
- Koopa (`../koopa`, the BSD licence of 2009). `README.md` says: "a COBOL85 test suite by the National Computing Centre, UK ... The licensing is unclear, but the code is offered publicly at the above site." `testsuite/cobol85/README.txt` says: "I am unsure of the license, but it seems to be in the public domain." Cobaltite's NIST tests read the suite from this folder at test time.
- NIST VPL notice of 1997-10-17 (`vpl/newvplnotice.htm`, Wayback): "All ITL developed conformance testing material is available without charge. Anyone may freely use this material to conduct their own testing." This covers material that ITL itself developed, so it does not cover CCVS85, which NIST names as a product of the NCC.
- Who holds the rights now is not known. The commercial part of the National Computing Centre became NCC Group in 1999. The rest went into administration, and a new company took the name The National Computing Centre Limited (Companies House 04225835) and bought its assets. No source says who holds the copyright of CCVS85.

Not found:

- A licence, a permission or a public-domain statement from NIST, NTIS, the National Computing Centre or its successors. The CCVS85 User Guide itself (NTIS PB89151310) was not available online; a web search for it found nothing.
- The pages around `cobol_form.htm` on the Wayback Machine (`vpl/intro.htm`, `vpl/language.htm`, `vpl/vplnotic.htm`) say nothing about the terms of the COBOL suite. `language.htm` only says that a copy "can be downloaded".

**Of the 43 built-in copybooks, 6 are Cobaltite's own text, 1 is under the Apache License 2.0, and 36 reproduce declarations which the vendors print. For those 36 no licence was found.** The header of each file says where it comes from (`crates/cobaltite-copybooks/builtin`).

- Own text, written from facts. The manual has the names; the order and values were worked out from other pages:
  - `cics/DFHAID.cpy` and `cics/DFHBMSCA.cpy`: names from CICS TS; values from the 3270 Data Stream Programmer's Reference.
  - `le/CEEIGZCT.cpy` and `le/IGZIGZCT.cpy`: condition tokens computed from the numbers in Language Environment Run-Time Messages (SA22-7566) and the format in the Programming Guide (SA22-7561).
  - `mfunit/mfunit.cpy` and `mfunit/mfunit_prototypes.cpy`: written after the Visual COBOL 11.0 pages named in their headers.
  - Nothing found stands in the way of publishing these six under the licence of the project (BSD-3-Clause). But their names come from the lists of IBM (CICS, Language Environment) and the Micro Focus pages; only the values and the order were worked out. So where they stand is part of the same open legal question as the copied declarations below.
- Apache License 2.0: `mq/CMQV.cpy`, the values of `mq-mqi-nodejs` (`lib/mqidefs_*.js`, "Copyright (c) IBM Corporation 1993,2026").
  - The terms are met: a copy of the licence (`builtin/mq/LICENSE-APACHE`), the copyright line, and the statement "Changed: turned into COBOL, and without the constants for PCF".
  - The repository has no `NOTICE` file (GitHub API, 2026-12-22), so section 4(d) does not apply.
  - The crate's `license` field says `BSD-3-Clause AND Apache-2.0` because of this file (`crates/cobaltite-copybooks/tests/licence.rs` checks it).
- Reproduced from a vendor's printed declaration ("As in …", "Written after figure …"):
  - `oracle/` (5): figures 8-2 and 8-3 of the Pro\*COBOL Developer's Guide. Its front matter (Programmer's Guide 23) says: "Except as expressly permitted in your license agreement or allowed by law, you may not use, copy, reproduce, translate, broadcast, modify, license, transmit, distribute, exhibit, perform, publish, or display any part, in any form, or by any means."
  - `db2/` (2): "The included SQLCA" and "The included SQLDA" of the Db2 for z/OS SQL Reference.
  - `hirdb/` (5): appendices A.2, B.2 and E.2 of the HiRDB Version 10 UAP Development Guide.
  - `openesql/SQLCA.cpy`: page HRDBRHESQL15 of Visual COBOL 11.0.
  - `dialog-character/` (2): section 10.1.1.4 of the Dialog System manual of Net Express 3.0.
  - `dialog/DS-CNTRL.MF`: the data items of Micro Focus's own `ds-cntrl.mf` (Dialog System 2), as expanded in a student's listing posted to a COBOL newsgroup (`reference/README.md`, `ds-cntrl-listing.html`). The file has the same names, pictures, values and order as that listing; the comment lines are Cobaltite's.
  - `mq/` (14, all but `CMQV.cpy`): the COBOL declarations of MQDLH, MQGMO, MQMD, MQOD, MQPMO, MQTM and MQTMC2 in the IBM MQ Application Programming Reference.
  - `xopen/` (6): TPINTRO and TXINTRO of the X/Open XATMI and TX specifications.
  - None of the manuals whose terms were read grants a right to copy or redistribute its declarations (see below). Whether record layouts that a program must match for interoperability can be protected at all is a legal question; the manuals do not answer it, and this search cannot.

Not found:

- A licence or permission for the declarations printed by Oracle, IBM, Hitachi, Micro Focus (Rocket Software) or The Open Group. The terms that were read:
  - Oracle: the front matter of the Pro\*COBOL Programmer's Guide 23 (quoted above) and of the Pro\*COBOL Supplement 1.8 (A42524-1): "provided under a license agreement containing restrictions on use and disclosure and is also protected by copyright law".
  - IBM: CICS TS 5.3 Application Programming Reference SC34-7402-00 has "© Copyright IBM Corporation 1989, 2015. US Government Users Restricted Rights - Use, duplication or disclosure restricted by GSA ADP Schedule Contract with IBM Corp.", and no permission to reproduce.
  - Micro Focus: the Net Express 3.0 pages in `reference/micro-focus/net-express-3.0` say: "Copyright © 1998 Micro Focus Limited. All rights reserved."
  - Not read for their terms: the HiRDB UAP Development Guide and the X/Open specifications. Neither is in `reference/`.

<a id="ibm-mq-calls"></a>

## IBM MQ: the pages of the MQI calls

The parameters of the 14 MQI calls that the graph export recognises, of MQBACK, MQCMIT, MQINQ and MQSET, and the layout of MQOD are read from IBM MQ 9.4.x (ledger T0137, 2026-12-22). The first search, for T0114, found only MQCLOSE and MQBUFMH. The 7 calls MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT and MQSUBRQ followed (ledger T0149, 2026-12-22).

- **ibm.com/docs, 2026-12-22:** the pages answer a download with HTTP 403 (an "IBM notice" page), as for T0072. The pages themselves were not saved there.
- **Wayback Machine, 2026-12-22:** its index of `www.ibm.com/docs/en/ibm-mq/9.x` holds few pages of the MQI calls.
  - Read: "MQCLOSE - Close object" (9.1, q101740_) and "MQBUFMH - Convert buffer into message handle" (9.3, q101710_), each with its COBOL invocation and the type and direction of each parameter. Saved, as the archive returned them, in `reference/ibm-mq/` (`mq-9.1-q101740_-mqclose.html`, `mq-9.3-q101710_-mqbufmh.html`).
  - Not in the archive under the topic names tried: MQBACK, MQBEGIN, MQCB, MQCMIT, MQCONN, MQCONNX, MQCRTMH, MQCTL, MQDISC, MQDLTMH, MQDLTMP. MQGET, MQINQ, MQOPEN, MQPUT, MQPUT1, MQSET, MQSTAT, MQSUB and MQSUBRQ were not reached.
  - The old Knowledge Center URLs (`support/knowledgecenter/SSFKSJ_9.1.0/com.ibm.mq.ref.dev.doc/`) have four pages in the archive, none of them a call.
- **Names of calls:** q101740_ names MQOPEN, MQSUB, MQCONN, MQCONNX, MQDISC, MQGET and MQCB calls; q101710_ names MQCRTMH, MQMHBUF and MQBEGIN; q097780_ (MQMDE, 9.3, read for T0072) names MQPUT, MQPUT1 and MQGET.
- **IBM MQ 9.4.x with WebFetch, 2026-12-22 (ledger T0137):** with the user's approval of 2026-12-22 the pages were read through WebFetch; curl still gets 403, and the Wayback Machine has no 9.4.x copy (its CDX answered "Temporarily Offline" for 9.4 and returned none of the calls). The page IDs come from the child links of "Function calls" (q101640_) and "Data types used in the MQI" (q093560_). Extracts of each page (call, type line of each parameter, COBOL declarations), not the pages themselves, are in `reference/ibm-mq/mq-9.4-<page>-<name>.md`. For MQGET and MQINQ WebFetch would only summarise the CALL statement; the order and directions of the parameters were still stated.
- **Parameters of the calls, IBM MQ 9.4.x** ("Type: ... - input", "output", "input/output" on each call page; CompCode and Reason are always last):

| Call | Page | Parameters in order, with direction |
| --- | --- | --- |
| MQBACK | q101690_ | Hconn in; CompCode out; Reason out |
| MQBEGIN | q101700_ | Hconn in; BeginOptions (MQBO) in/out; CompCode out; Reason out |
| MQBUFMH | q101710_ | Hconn in; Hmsg in; BufMsgHOpts (MQBMHO) in; MsgDesc (MQMD) in/out; BufferLength in; Buffer in/out; DataLength out; CompCode out; Reason out |
| MQCB | q101720_ | Hconn in; Operation in; CallbackDesc (MQCBD) in; Hobj in; MsgDesc (MQMD) in; GetMsgOpts (MQGMO) in; CompCode out; Reason out |
| MQCLOSE | q101740_ | Hconn in; Hobj in/out; Options in; CompCode out; Reason out |
| MQCMIT | q101750_ | Hconn in; CompCode out; Reason out |
| MQCONN | q101760_ | QMgrName (PIC X(48)) in; Hconn out; CompCode out; Reason out |
| MQCONNX | q101770_ | QMgrName (PIC X(48)) in; ConnectOpts (MQCNO) in/out; Hconn out; CompCode out; Reason out |
| MQCRTMH | q101780_ | Hconn in; CrtMsgHOpts (MQCMHO) in; Hmsg out; CompCode out; Reason out |
| MQCTL | q101790_ | Hconn in; Operation in; ControlOpts (MQCTLO) in; CompCode out; Reason out |
| MQDISC | q101800_ | Hconn in/out; CompCode out; Reason out |
| MQDLTMH | q101810_ | Hconn in; Hmsg in/out; DltMsgHOpts (MQDMHO) in; CompCode out; Reason out |
| MQDLTMP | q101820_ | Hconn in; Hmsg in; DltPropOpts (MQDMPO) in; Name (MQCHARV) in; CompCode out; Reason out |
| MQGET | q101830_ | Hconn in; Hobj in; MsgDesc (MQMD) in/out; GetMsgOpts (MQGMO) in/out; BufferLength in; Buffer out; DataLength out; CompCode out; Reason out |
| MQINQ | q101840_ | Hconn in; Hobj in; SelectorCount in; Selectors in; IntAttrCount in; IntAttrs out; CharAttrLength in; CharAttrs out; CompCode out; Reason out |
| MQINQMP | q101850_ | Hconn in; Hmsg in; InqPropOpts (MQIMPO) in/out; Name (MQCHARV) in/out; PropDesc (MQPD) out; Type in/out; ValueLength in; Value out; DataLength out; CompCode out; Reason out |
| MQMHBUF | q101860_ | Hconn in; Hmsg in; MsgHBufOpts (MQMHBO) in; Name (MQCHARV) in; MsgDesc (MQMD) in/out; BufferLength in; Buffer out; DataLength out; CompCode out; Reason out |
| MQOPEN | q101870_ | Hconn in; ObjDesc (MQOD) in/out; Options in; Hobj out; CompCode out; Reason out |
| MQPUT | q101880_ | Hconn in; Hobj in; MsgDesc (MQMD) in/out; PutMsgOpts (MQPMO) in/out; BufferLength in; Buffer in; CompCode out; Reason out |
| MQPUT1 | q101890_ | Hconn in; ObjDesc (MQOD) in/out; MsgDesc (MQMD) in/out; PutMsgOpts (MQPMO) in/out; BufferLength in; Buffer in; CompCode out; Reason out |
| MQSET | q101900_ | Hconn in; Hobj in; SelectorCount in; Selectors in; IntAttrCount in; IntAttrs in; CharAttrLength in; CharAttrs in; CompCode out; Reason out |
| MQSETMP | q101910_ | Hconn in; Hmsg in; SetPropOpts (MQSMPO) in; Name (MQCHARV) in; PropDesc (MQPD) in/out; Type in; ValueLength in; Value in; CompCode out; Reason out |
| MQSTAT | q101920_ | Hconn in; Type in; Stat (MQSTS) in/out; CompCode out; Reason out |
| MQSUB | q101930_ | Hconn in; SubDesc (MQSD) in/out; Hobj in/out; Hsub out; CompCode out; Reason out |
| MQSUBRQ | q101940_ | Hconn in; Hsub in; Action in; SubRqOpts (MQSRO) in/out; CompCode out; Reason out |

- **MQOD, IBM MQ 9.4.x q098100_ (COBOL declaration) and q098105_ (field details):** StrucId PIC X(4), Version and ObjectType PIC S9(9) BINARY, then MQOD-OBJECTNAME PIC X(48), ObjectQMgrName X(48), DynamicQName X(48), AlternateUserId X(12); then RecsPresent, KnownDestCount, UnknownDestCount, InvalidDestCount, ObjectRecOffset and ResponseRecOffset PIC S9(9) BINARY, ObjectRecPtr and ResponseRecPtr POINTER, AlternateSecurityId X(40), ResolvedQName X(48), ResolvedQMgrName X(48), three MQCHARV groups (ObjectString, SelectionString, ResObjectString) and ResolvedType PIC S9(9) BINARY. The extract gives no structure version for these fields.
  - ObjectName: "This is the local name of the object as defined on the queue manager identified by ObjectQMgrName"; "an input/output field for the MQOPEN call when ObjectName is the name of a model queue", "an input-only field in all other cases"; length MQ_Q_NAME_LENGTH.
  - The pages state no byte offsets. From the declaration: ObjectName is bytes 12-59 (offset 12, length 48); the version-1 fields end at 168; after ObjectRecPtr the offsets depend on the size of a POINTER.
- **The 7 further calls, IBM MQ 9.4.x (ledger T0149, 2026-12-22):** COBOL declarations on the call pages.
  - Handles and counts PIC S9(9) BINARY; Hmsg PIC S9(18) BINARY (MQDLTMP, MQINQMP, MQSETMP; the MQDLTMH page declares no HMSG); Value PIC X(n).
  - Option structures by COPY: CMQCTLOV (MQCTL), CMQDMHOL (MQDLTMH, the L file without initial values), CMQDMPOV, CMQCHRVV (Name), CMQIMPOV, CMQPDV, CMQSMPOV, CMQSTSV, CMQSROV.
  - MQSUBRQ: the only valid Action is MQSR_ACTION_PUBLICATION. MQSTAT: the reconnection types are valid only for client connections. MQSETMP: MQTYPE_FLOAT32 and MQTYPE_FLOAT64 are not supported with IBM COBOL for z/OS. MQCTL: MQOP_START is not supported in CICS on z/OS or with a nonthreaded library.
- **Not read:** MQCB_FUNCTION (q101730_), which T0114 does not recognise, and the option structures of the 7 calls (MQCTLO, MQDMHO, MQDMPO, MQIMPO, MQPD, MQSMPO, MQSRO, MQSTS, MQCHARV; listed in q093560_). The structures MQMD, MQPMO, MQGMO, MQCNO, MQCSP and MQSD are in [IBM MQ: structures and the Encoding field](#ibm-mq-structures).

<a id="ibm-mq-structures"></a>

## IBM MQ: structures and the Encoding field

The COBOL layouts of MQMD, MQPMO and MQGMO are complete on the IBM MQ 9.4.x pages; MQCNO is complete up to version 5, MQCSP up to Reserved2, and MQSD has no usable COBOL declaration. MQENC_NATIVE has its own value for Micro Focus COBOL on Windows, 17 (binary integers NORMAL, most significant byte first), where Windows otherwise has 546 (REVERSED); no page gives a value for Micro Focus COBOL on Linux.

- **How read (ledger T0149, 2026-12-22):** WebFetch of `https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/<page>.html`, page IDs from the child links of "Data types used in the MQI" (q093560_); curl still gets 403. Extracts in `reference/ibm-mq/mq-9.4-<page>-<name>.md`.
- **Offsets are derived, not stated:** no page gives a byte offset or a structure length. The offsets below add up the COBOL item sizes in declaration order: X(n) is n bytes, S9(9) BINARY 4, S9(18) BINARY 8, POINTER p (4 or 8). No slack bytes are added: the declarations have no SYNCHRONIZED. q023750_ only asks to "Align your IBM MQ structures on word boundaries before passing them to the MQI calls."
- **Initial values:** from the table of each structure page; "¬" is one blank, "Null string or blanks" means blanks outside C. COPY files with suffix V have the initial values, with suffix L none (q023730_). The pages of MQMD (q097390_), MQPMO (q098650_), MQCNO (q095410_) and MQCSP (q095610_) say the COPY files hold the current version with Version set to version 1; the MQGMO and MQSD pages do not say it.

| Structure | Page | Current version | Version in the COPY files | Fields added by each version | End of each version (derived) |
| --- | --- | --- | --- | --- | --- |
| MQMD | q097390_ | 2 | 1 | 1: StrucId to ApplOriginData (24 fields); 2: GroupId, MsgSeqNumber, Offset, MsgFlags, OriginalLength | 1: 324; 2: 364 |
| MQPMO | q098650_ | 3 | 1 | 1: StrucId to ResolvedQMgrName; 2: RecsPresent to ResponseRecPtr; 3: OriginalMsgHandle, NewMsgHandle, Action, PubLevel | 1: 128; 2: 144+2p; 3: 168+2p |
| MQGMO | q096710_, q096715_ | 4 | 1 | 1: StrucId to ResolvedQName; 2: MatchOptions, GroupStatus, SegmentStatus, Segmentation, Reserved1; 3: MsgToken, ReturnedLength; 4: Reserved2, MsgHandle | 1: 72; 2: 80; 3: 100; 4: 112 |
| MQCNO | q095410_ | 8 | 1 | 1: StrucId, Version, Options; 2: ClientConnOffset, ClientConnPtr; 3: ConnTag; 4: SSLConfigPtr, SSLConfigOffset; 5: ConnectionId, SecurityParmsOffset, SecurityParmsPtr; 6: Reserved, CCDTUrlLength, CCDTUrlPtr, CCDTUrlOffset; 7: ApplName, Reserved2; 8: BalanceParmsOffset, BalanceParmsPtr | 1: 12; 2: 16+p; 3: 144+p; 4: 148+2p; 5: 176+3p; 6 to 8: none |
| MQCSP | q095610_, q095615_ | 3 | 1 (q095615_ says 3) | 1: StrucId to CSPPasswordLength; 2: Reserved3, InitialKeyPtr, InitialKeyOffset, InitialKeyLength; 3: Reserved4, TokenPtr, TokenOffset, TokenLength | none; Reserved2 starts at 24+p |
| MQSD | q100010_ | 1 | 1 | only version 1 | none |

| MQMD field | PIC | Offset | Initial value |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQMD_STRUC_ID |
| Version | S9(9) BINARY | 4 | MQMD_VERSION_1 (1) |
| Report | S9(9) BINARY | 8 | MQRO_NONE (0) |
| MsgType | S9(9) BINARY | 12 | MQMT_DATAGRAM (8) |
| Expiry | S9(9) BINARY | 16 | MQEI_UNLIMITED (-1) |
| Feedback | S9(9) BINARY | 20 | MQFB_NONE (0) |
| Encoding | S9(9) BINARY | 24 | MQENC_NATIVE ("Depends on environment") |
| CodedCharSetId | S9(9) BINARY | 28 | MQCCSI_Q_MGR (0) |
| Format | X(8) | 32 | MQFMT_NONE (blanks) |
| Priority | S9(9) BINARY | 40 | MQPRI_PRIORITY_AS_Q_DEF (-1) |
| Persistence | S9(9) BINARY | 44 | MQPER_PERSISTENCE_AS_Q_DEF (2) |
| MsgId | X(24) | 48 | MQMI_NONE (nulls) |
| CorrelId | X(24) | 72 | MQCI_NONE (nulls) |
| BackoutCount | S9(9) BINARY | 96 | 0 |
| ReplyToQ | X(48) | 100 | blanks |
| ReplyToQMgr | X(48) | 148 | blanks |
| UserIdentifier | X(12) | 196 | blanks |
| AccountingToken | X(32) | 208 | MQACT_NONE (nulls) |
| ApplIdentityData | X(32) | 240 | blanks |
| PutApplType | S9(9) BINARY | 272 | MQAT_NO_CONTEXT (0) |
| PutApplName | X(28) | 276 | blanks |
| PutDate | X(8) | 304 | blanks |
| PutTime | X(8) | 312 | blanks |
| ApplOriginData | X(4) | 320 | blanks |
| GroupId | X(24) | 324 | MQGI_NONE (nulls) |
| MsgSeqNumber | S9(9) BINARY | 348 | 1 |
| Offset | S9(9) BINARY | 352 | 0 |
| MsgFlags | S9(9) BINARY | 356 | MQMF_NONE (0) |
| OriginalLength | S9(9) BINARY | 360 | MQOL_UNDEFINED (-1) |

| MQPMO field | PIC | Offset | Initial value |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQPMO_STRUC_ID ('PMO¬') |
| Version | S9(9) BINARY | 4 | MQPMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQPMO_NONE (0) |
| Timeout | S9(9) BINARY | 12 | -1 |
| Context | S9(9) BINARY | 16 | 0 |
| KnownDestCount | S9(9) BINARY | 20 | 0 |
| UnknownDestCount | S9(9) BINARY | 24 | 0 |
| InvalidDestCount | S9(9) BINARY | 28 | 0 |
| ResolvedQName | X(48) | 32 | blanks |
| ResolvedQMgrName | X(48) | 80 | blanks |
| RecsPresent | S9(9) BINARY | 128 | 0 |
| PutMsgRecFields | S9(9) BINARY | 132 | MQPMRF_NONE (0) |
| PutMsgRecOffset | S9(9) BINARY | 136 | 0 |
| ResponseRecOffset | S9(9) BINARY | 140 | 0 |
| PutMsgRecPtr | POINTER | 144 | null pointer |
| ResponseRecPtr | POINTER | 144+p | null pointer |
| OriginalMsgHandle | S9(18) BINARY | 144+2p | MQHM_NONE (0) |
| NewMsgHandle | S9(18) BINARY | 152+2p | MQHM_NONE (0) |
| Action | S9(9) BINARY | 160+2p | MQACTP_NEW (0) |
| PubLevel | S9(9) BINARY | 164+2p | 9 |

| MQGMO field | PIC | Offset | Initial value |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQGMO_STRUC_ID ('GMO¬') |
| Version | S9(9) BINARY | 4 | MQGMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQGMO_NO_WAIT (0) |
| WaitInterval | S9(9) BINARY | 12 | 0 |
| Signal1 | S9(9) BINARY; POINTER on z/OS | 16 | 0; null pointer on z/OS |
| Signal2 | S9(9) BINARY | 20 | 0 |
| ResolvedQName | X(48) | 24 | blanks |
| MatchOptions | S9(9) BINARY | 72 | MQMO_MATCH_MSG_ID + MQMO_MATCH_CORREL_ID (3) |
| GroupStatus | X | 76 | MQGS_NOT_IN_GROUP ('¬') |
| SegmentStatus | X | 77 | MQSS_NOT_A_SEGMENT ('¬') |
| Segmentation | X | 78 | MQSEG_INHIBITED ('¬') |
| Reserved1 | X | 79 | '¬' |
| MsgToken | X(16) | 80 | MQMTOK_NONE (nulls) |
| ReturnedLength | S9(9) BINARY | 96 | MQRL_UNDEFINED (-1) |
| Reserved2 | S9(9) BINARY | 100 | '¬' (as on the page) |
| MsgHandle | S9(18) BINARY | 104 | MQHM_NONE (0) |

- **Defects and conflicts on the pages** (no layout is derived where they matter):
  - MQCNO q095410_: the COBOL lines of the version 6 to 8 fields (MQCNO-CCDTURLLENGTH to MQCNO-BALANCEPARMSPTR) carry only the name, no PIC. The C and PL/I declarations give MQLONG/fixed bin(31), pointer, MQBYTE4, MQCHAR28, but in the order CCDTUrlLength, CCDTUrlOffset, CCDTUrlPtr, while COBOL lists CCDTURLLENGTH, CCDTURLPTR, CCDTURLOFFSET.
  - MQCSP q095610_: COBOL "15 MQCSP-RESERVED2         PIC X(4)." in both COBOL blocks, but the C declaration and the field details q095615_ give Reserved2 as MQBYTE8 ("A reserved field, required for pointer alignment on IBM i."). The table gives Version the initial value MQCSP_VERSION_1; q095615_ says "The initial value of this field is MQCSP_VERSION_3." The table gives Reserved1 "Null string or blanks"; q095615_ says "The initial value of this field is all null."
  - MQSD q100010_: the COBOL declaration begins at "20  MQSD-OBJECTSTRING-VSPTR" (no level-10 MQSD, no StrucId to SubExpiry) and ends with "20  MQSD-SELECTIONSTRING-SUBLEVEL" and "20  MQSD-SELECTIONSTRING-RESOBJSTRING", both PIC S9(9) BINARY, where C declares SubLevel MQLONG and ResObjectString MQCHARV. The 9.3 page has the same text. The C order is StrucId, Version, Options, ObjectName (48), AlternateUserId (12), AlternateSecurityId (40), SubExpiry, ObjectString, SubName, SubUserData (MQCHARV), SubCorrelId (24), PubPriority, PubAccountingToken (32), PubApplIdentityData (32), SelectionString, SubLevel, ResObjectString.
  - MQGMO q096710_: Reserved2 is PIC S9(9) BINARY, but its initial value is given as '¬'. Signal1 is a POINTER on z/OS, so the offsets after it on z/OS depend on p.
  - MQGMO versions: the field details q096715_ say MatchOptions to Reserved1 are "ignored if Version is less than MQGMO_VERSION_2", ReturnedLength below 3, Reserved2 and MsgHandle below 4; MsgToken "an MQGMO of version 3 or later must be supplied to the call."
- **Encoding (MQMD q097395_):** "This specifies the numeric encoding of numeric data in the message", not of MQMD itself.
  - MQENC_NATIVE: "The encoding is the default for the programming language and machine on which the application is running." "Applications that put messages usually specify MQENC_NATIVE." "Applications that retrieve messages must compare this field against the value MQENC_NATIVE".
  - Input on MQPUT and MQPUT1, output on MQGET, input/output on MQGET with MQGMO_CONVERT. q097390_: "Data in MQMD must be in the character set and encoding of the local queue manager".
  - The field is a 32-bit integer with subfields: integer bits 28-31 (MQENC_INTEGER_MASK 15), decimal 24-27 (240), float 20-23 (3840), reserved 0-19 (q103950_, q091390_). A value is built by adding one constant of each kind (q103990_).
  - MQENC_INTEGER_NORMAL (1): "The least significant byte in the number has the highest address of any of the bytes in the number; the most significant byte has the lowest address". MQENC_INTEGER_REVERSED (2): the same "with the bytes arranged in reverse order" (q103960_). No integer size is named.
  - Decimal NORMAL 16, REVERSED 32; float IEEE_NORMAL 256, IEEE_REVERSED 512, S390 768, TNS 1024 (q091390_). Machine architectures (q104010_): IBM i, PowerPC and System/390 normal; Intel x86 reversed.
- **MQENC_NATIVE by platform (q091390_, "Table 1. Values of constants by platform"; the split into parts follows q103990_):**

| MQENC_NATIVE, platform as on q091390_ | Decimal | Hex | Integer part | Decimal part | Float part |
| --- | --- | --- | --- | --- | --- |
| IBM i | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Linux on SPARC | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux on x86 | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| AIX and Linux | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Windows | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Micro Focus COBOL on Windows | 17 | X'00000011' | NORMAL | NORMAL | UNDEFINED |
| z/OS | 785 | X'00000311' | NORMAL | NORMAL | S390 |

- **Micro Focus COBOL and binary items:**
  - 17 = MQENC_INTEGER_NORMAL + MQENC_DECIMAL_NORMAL: for Micro Focus COBOL on Windows, binary integers in message data are most significant byte first, unlike the 546 of Windows.
  - Linux has no Micro Focus row. "Preparing COBOL programs in Linux" (q028500_, develop) compiles Micro Focus with `cob64 -xvP amqsput.cbl -L... -lmqmcb` and no option on byte order, and IBM COBOL with `-q"BINARY(BE)" -q"FLOAT(BE)" -q"UTF16(BE)"`, with no sentence explaining them. The Windows page (q028680_) uses `cobol amq0put0 LITLINK`, and `/LITLINK /NOTRUNC` for CICS.
  - No page says in which byte order the MQI expects the binary fields of MQMD, MQPMO, MQGMO and the other structures from a COBOL program.
- **Searched without result:** an MQENC_NATIVE value for Micro Focus COBOL on Linux or AIX (q091390_, q028500_, q023730_, q023750_, q097395_); sentences on COBOL BINARY, COMP-5 or byte order (q023750_, q023730_, q028680_, q028500_); a complete MQSD COBOL declaration (9.4.x and 9.3 q100010_). Not read: the field details of MQSD (q100015_) and MQPMO (q098655_).
- **The byte order of the integer fields of the structures (ledger T0150, 2026-12-23):** no page states in which byte order the MQI takes them from a COBOL program. The mode "ibm-mq" reads each field as the program declares the item there (BINARY most significant byte first, COMP-5 in the order of the machine, by the rules of the dialect) and gives the C client the MQLONG of the machine which the C declaration on each page has, so the MQI gets the value the program holds. A field with no binary item of its size declared there is refused ([communication.md](communication.md#ibm-mq-the-mode-ibm-mq)).

<a id="ibm-mq-client-ccsid"></a>
## IBM MQ: the CCSID of the C client

No page was found which says how the C client chooses the CCSID it puts for MQCCSI_Q_MGR (0), so the mode "ibm-mq" refuses an MQPUT or MQPUT1 with it, and an MQGET with MQGMO_CONVERT ([communication.md](communication.md#ibm-mq-the-mode-ibm-mq)).

- `reference/ibm-mq`: the extract of MQMD (q097390_) gives only the initial value MQCCSI_Q_MGR (0); the field details of CodedCharSetId (q097395_) were not extracted.
- `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=variables-mqccsid`, 2026-12-23: HTTP 403 to curl, as every page of www.ibm.com/docs.
- Wayback Machine availability API for that URL, 2026-12-23: no snapshot.

<a id="ibm-mq-mock-pages"></a>
## IBM MQ: the pages for the mode "mock"

The three IBM MQ 9.4 books are in `reference/ibm-mq` as whole PDFs (ledger T0345, 2026-12-24). They settle what a queue manager does on each of the 12 calls that a mock must imitate, except the points listed under "Not settled".

- **How read:** `public.dhe.ibm.com/software/integration/wmq/docs/V9.4/PDFs/` answers curl with HTTP 200 and lists the books; `mq94.refdev.pdf`, `mq94.develop.pdf` and `mq94.reference.pdf` were downloaded (Last-Modified 2026-11-11). `www.ibm.com/docs` still gives curl 403; WebFetch of the topic pages (q097395_, q096715_, q098655_, q101830_, q101870_, q101880_, q101890_, q101840_, q101900_, q101740_, q101760_, q101800_, q101750_, q101690_, q101700_, q102970_, q103130_ to q103300_, q026790_, q026800_, q026860_, q026865_, q026870_, q103830_) was used to find the topic IDs and to check that the PDFs have the same text.
- **Terms:** the books carry IBM's copyright notice and no grant to redistribute the text (only the sample programs, refdev p. 2158). Like every manual here, the files stay out of Git; the repository has the README rows and the SHA256SUMS lines.
- **Topic ID to page, `mq94.refdev.pdf`:** constants MQGMO_* p. 65, MQOO_* p. 101, MQPMO_* p. 106, MQCC_* p. 31, MQCO_* p. 50, MQMO_* p. 98, MQRC_* p. 120, MQIA_* p. 68, MQCA_* p. 19; MQGMO (q096710_/q096715_) pp. 320-356; MQMD (q097390_/q097395_) pp. 376-421; MQPMO (q098650_/q098655_) pp. 459-469; MQBACK (q101690_) p. 603; MQBEGIN (q101700_) p. 606; MQCLOSE (q101740_) p. 624; MQCMIT (q101750_) p. 631; MQCONN (q101760_) p. 635; MQDISC (q101800_) p. 658; MQGET (q101830_) p. 666; MQINQ (q101840_) p. 678; MQOPEN (q101870_) p. 704; MQPUT (q101880_) p. 721; MQPUT1 (q101890_) p. 734; MQSET (q101900_) p. 744; queue manager attributes (q101960_) p. 768, MaxPriority and MaxUncommittedMsgs p. 794-795; queue attributes (q102970_) p. 808, CurrentQDepth (q103130_) p. 817, MaxQDepth (q103290_) and MsgDeliverySequence (q103300_) p. 827; return codes p. 846; rules for validating MQI options (q103830_) pp. 847-849.
- **`mq94.develop.pdf`:** "Committing and backing out units of work" (q026790_) p. 919: a message got in a unit of work "remains on the queue until the program commits", so a backout leaves it where it was.
- **`mq94.reference.pdf`:** API reason codes from p. 1135; 2008 (p. 1140) and 2022 (p. 1147) say MQINQ fills as many attributes as there is room for; 2093-2096 (p. 1178) name the open option a context option needs.

**Not settled by any page (searched 2026-12-24 in the three PDFs and on the topic pages):**

- MQCMIT or MQBACK with no unit of work in progress: q101750_ and q101690_ do not say what they return; nor does reason code 2012 (reference p. 1142).
- The bytes of a generated MsgId and CorrelId after "AMQ" and the queue manager name: "a product-specific implementation of a unique string" with "a value derived from the system clock" (refdev pp. 409-411). Only uniqueness is specified.
- The order of checks when several errors apply: "the particular error reported depends on the implementation" (refdev p. 846).
- MQBEGIN depends on the environment: 2012 in an MQI client, 2121 (warning) with no external resource managers (q101700_, reference p. 1142).
- The context fields the queue manager takes from the environment (UserIdentifier, AccountingToken, PutApplType, PutApplName; refdev pp. 413-419): the pages give their source per platform, not values a mock could know.

<a id="mfunit-failed-test-cases"></a>
## Micro Focus: the reports of a failed MFUnit test case

**Searched again on 2026-12-22 without result** (ledger T0027): how the text report and the JUnit report of `mfurun` show a test case which failed, and the value of `MFU-FAIL-RETURN-CODE`. The conclusion is in [mfunit.md](mfunit.md#what-was-looked-for).

- docs.rocketsoftware.com answers every page URL with the same shell of its viewer. Its search (`POST /api/khub/clustered-search`) and the content of a topic (`GET /api/khub/maps/<map>/topics/<topic>/content`) answer with the text.
- "Fail message": "Example - text file results" (GUID-F0EE10E3) of Visual COBOL and Enterprise Developer 7.0 to 12.0, English and Japanese. The page of Enterprise Developer 12.0 for Visual Studio shows four test cases, three passed and one errored, with `Fail message count : 000000000` under the errored one; none failed.
- "Completed / Failed": no MFUnit page, only pages of other Rocket products.
- "MFU-FAIL-RETURN-CODE": "Test Output Examples" (GUID-82AD0B05) of 7.0 to 12.0, which uses it without its value.
- "\"Overall Result\" Failed": GUID-F0EE10E3 again, and "例 - MFUnit テストの実行" of the Japanese Visual COBOL 7.0 to 9.0 and Enterprise Developer 7.0 to 9.0 for Visual Studio (Jenkins). That page shows the console of `mfurun`, not a report: `Completed test case : MFUTASCI - Failed`, `Generating junit xml : TEST-MFUTASCI.xml` (fixture and test case have the same name, so it does not tell which the file is named after), and the summary with `Overall Result : Failed`. It was not downloaded: it decides none of the open points.
- Metadata (`MFU-MD-`): "Examples of using Metadata" (GUID-15EA3CE8) and "Using Dynamic Metadata" (GUID-2C988499), in `reference/` in Japanese already. They name the fields and what they do, but not their pictures, so `mfunit.cpy` still cannot declare them.

<a id="ibm-mq-developers-licence"></a>
## IBM MQ: the licence of IBM MQ Advanced for Developers

Checked on 2026-12-22 for [communication.md](communication.md#ibm-mq-against-a-real-queue-manager) (ledger T0116, widened in T0130): may the free developer edition run in a container on the build machine on EC2 for automated tests, and may its clients be used there?

Unclear. One licence, L-HYGL-6STWD6, covers everything the plan uses, but whether it allows automated tests on the build machine is not settled. The licence allows servers which several developers use, for internal development and unit testing, and IBM's cloud policy lists EC2. It forbids distribution, hosting for third parties and reverse engineering. The pinned 9.4.5.1 collects no usage data, and no licensing tool is needed. Unclear: whether automated tests count as "unit testing"; the only answer found from an IBM employee, a lead and not evidence, says a test pipeline beyond unit testing should be licensed.

The licences, by what the plan uses:

| What | Version | Licence |
| --- | --- | --- |
| Image `icr.io/ibm-messaging/mq` | 9.4.5.1-r1 | L-HYGL-6STWD6, IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 |
| C redistributable client | 9.4.5.1 | L-HYGL-6STWD6 (its `Developer` set) |
| `com.ibm.mq.allclient.jar`, copied from the image | 9.4.5.1 | L-HYGL-6STWD6 (the image holds only the `Developer` set) |
| (not used) `com.ibm.mq.allclient` from Maven Central | 9.4.5.1 | L-ASCR-N5A7RX: IBM MQ 9.4 - 02/2025; for productive use the IPLA, for evaluation or testing the evaluation licence i125-5543-06 (90 days) and the IPLA |
| (not used) C client, allclient | 10.0.1.0 | L-GWLM-M6WVZU (developer, 10.0); L-MKDD-7KHY2Q (paid, 10.0) |

### The developer licence

L-HYGL-6STWD6 allows a shared server for internal development and unit testing; it has no usage-data clause, which only the 10.0 licence has.

- The License Information is under the International License Agreement for Non-Warranted Programs Z125-3301-14 (i125-5589-06), read through `https://www14.software.ibm.com/cgi-bin/weblap/lap.pl?la_formnum=Z125-3301-14&li_formnum=<licence>`. Copies are in `reference/ibm/mq-licences/`.
  - L-HYGL-6STWD6, "IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 (5724-H72)", the licence of the pinned image (README of ibm-messaging/mq-container, branch 9.4.5). Page as fetched on 2026-12-22: SHA-256 b6f637a144a75a60bcef38c7bd80bd5f451afcae53cccd1c72395b3768763014.
  - L-GWLM-M6WVZU, "IBM MQ Advanced for Developers (Non-Warranted) 10.0 (5724-H72)" (README of mq-container, branch master; SHA-256 36f1c8a161aad8c231744f41181999eba2e855ee7aec9653ae1210f8144a8a1c).
- Both have the same "Developer Limitation": "Licensee can only use the Program as part of Licensee's internal development and unit testing on a developer machine. A developer machine is a physical or virtual desktop environment, running a primary operating system and the Program, both of which are accessible and used by no more than one specified developer."
- Both add: "DEVELOPER LIMITATION Notwithstanding any contrary terms in the Agreement, the Program may be installed for use on servers that allow the participation of multiple developers." L-HYGL-6STWD6 also: "the Program may be installed on multiple machines to run Native High Availability queue managers as part of Licensee's internal development and unit testing."
- Both list "IBM MQ Client 9.4" (10.0: "IBM MQ Client 10.0") among the "Components Not Used for Establishing Required Entitlements".
- Neither has a unit of measure (no PVU, VPC or Virtual Server section): nothing is counted.
- Only L-GWLM-M6WVZU (10.0) has "Deployment and Usage Data": the Program may send metrics, among them the "cloud provider, location, enterprise IP address", to IBM; "The Deployment and Usage Data feature is enabled by default"; the way to turn it off is at http://ibm.biz/mq-usage-metrics. L-HYGL-6STWD6 has no such section (the weblap page and `lap/licenses/Developer/LI_en` of the 9.4.5.1 C client, `grep -c "Usage Data"` = 0). T0116 wrongly listed this clause for both.
- The Japanese, Chinese, German and French texts of L-HYGL-6STWD6 (`LI_ja`, `LI_zh`, `LI_de`, `LI_fr` of the 9.4.5.1 C client) translate "unit testing" as ユニット・テスト, 单元测试, Komponententests and test d'unité, and "servers that allow the participation of multiple developers" literally. None of them defines "unit testing" either.
- The README of mq-container names L-CLXQ-ADXTK3 ("IBM MQ Advanced for Developers (Non-Warranted) 9.4") on branches 9.4.0 and 9.4.1, and L-HYGL-6STWD6 on branches 9.4.2 to 9.4.5 (read on 2026-12-22). So a 9.4 image is not always under L-HYGL-6STWD6: `9.4.0.30-r1`, which the 9.4 docs page names, comes from the 9.4.0 line.
- The clause on servers of several developers is older than 9.4: L-APIG-BYHCL7 ("... 9.2 - 07/2021"), L-APIG-CAUEQC ("... 9.3") and L-CLXQ-ADXTK3 all have "participation of multiple developers" (weblap, 2026-12-22).
- Z125-3301-14, Part 1:
  - 1.a: "IBM software policies (such as backup, temporary use and IBM approved cloud environment) available at http://www.ibm.com/softwarepolicies apply to Licensee's use of Programs."
  - "Licensee may not rent or lease a Program or provide commercial IT, hosting or timesharing services to any third party"; the licence is subject to "not reverse assembling, reverse compiling, translating, or reverse engineering the Program".
- README of ibm-messaging/mq-container (master): "The IBM MQ Advanced for Developers license does not permit further distribution and the terms restrict usage to a developer machine"; the Dockerfiles and scripts are under the Apache License 2.0. The IBM MQ 9.4.x page "IBM MQ Advanced for Developers container image" (SSFKSJ_9.4.0/container/developers-container-image.html) says the same, names `icr.io/ibm-messaging/mq:9.4.0.30-r1` and `9.4.5.1-r1`, and says the image is not supported.
  - "restrict usage to a developer machine" is a summary. The License Information adds the servers of several developers, and the License Information is what Licensee agrees to.
- IBM MQ 9.4.x, "IBM MQ license information" (SSFKSJ_9.4.0/overview/q126140_.html): "IBM MQ Advanced for Developers is available as a free download for development purposes"; "Attention: The IBM MQ license defines what is considered as development purposes." "Support for development, test and staging environments may be obtained through purchasing IBM MQ for Non-Production Environment or IBM MQ Advanced for Non-Production Environment entitlement."

### Usage data

The pinned 9.4.5.1 has no Deployment and Usage Data collection; it begins with IBM MQ 10.0.1, and even there IBM MQ itself sends nothing.

- IBM MQ 10.0.x, "IBM MQ Deployment and Usage Data collection" (the target of ibm.biz/mq-usage-metrics, SSYHRD_10.0.0/overview/deployment_usage_data.html): its pages for Multiplatforms, z/OS and the Appliance carry the badge "MQ 10.0.1 Oct 2026".
- "Deployment and usage data collection on Multiplatforms" (SSYHRD_10.0.0/overview/DistributedMetrics.html, badge "MQ 10.0.1 Oct 2026"):
  - "By default, IBM MQ on Multiplatforms collects product deployment and usage data."
  - "Data is collected by the IBM License Metric Tool (ILMT)."; the data is "stored within the IBM MQ data path" under `usage/installations/<installation_name>`; "IBM MQ itself never transmits this data to any remote systems"; without ILMT the files "would not normally leave the local environment".
  - Turned off with `setmqinst -u DISABLED -n <installation_name>` or `-p <installation_path>`; `dspmqinst` shows the setting.
- setmqinst, IBM MQ 10.0.x (SSYHRD_10.0.0/refadmin/q083570_.html): "-u DISABLED | ENABLED", "Enable or disable the collection of usage metrics for this installation.", badge "MQ 10.0.1 Oct 2026".
- setmqinst, IBM MQ 9.4.x (SSFKSJ_9.4.0/refadmin/q083570_.html): parameters -d, -i, -x, -n, -p, -l, -e; no -u and no usage data.
- IBM MQ 9.4.x has no page on it: SSFKSJ_9.4.0/overview/DistributedMetrics.html answers 404, and `ibm-mq/9.4.x?topic=mq-deployment-usage-data-collection` gives only the index.
- The image 9.4.5.1-r1 (amd64 manifest sha256:a0f12c395731015e73a773e724001c43e987f07b1b58e20ffccc5be02bdafd52; the layer sha256:4aadc448e5ec695e79e89a7ec7df1086b47bb89c56e8ef8c44705df337da3380 listed, not run) holds no licence but the `Developer` set.
- mq-container (branches 9.4.5 and master: README, `docs/usage.md`, `docs/developer-config.md`, CHANGELOG up to 10.0.1.0) says nothing about usage data or `setmqinst -u`.

### The Java client

The jar `com.ibm.mq.allclient.jar` 9.4.5.1 and the jars it requires are in the developer image itself, so they can be taken from there under L-HYGL-6STWD6; the copy on Maven Central falls under another licence and is not used.

- The image 9.4.5.1-r1 (layer above): `opt/mqm/java/lib/com.ibm.mq.allclient.jar` (8 490 137 bytes, 2026-05-09), also `com.ibm.mq.jakarta.client.jar`; `opt/mqm/lap/licenses/` holds only `Developer/` (L-HYGL-6STWD6). The Dockerfile of mq-container (branch 9.4.5, `Dockerfile-server`) builds it with `genmqpkg_incjava=1` and `genmqpkg_incjre=1`.
- IBM MQ 9.4.x, "IBM MQ classes for JMS/Jakarta Messaging relocatable JAR files" (SSFKSJ_9.4.0/develop/q134770_.html): "Within an enterprise, the following files can be moved to systems that need to run IBM MQ classes for JMS or IBM MQ classes for Jakarta Messaging:", among them `com.ibm.mq.allclient.jar`.
  - The page lists 13 files. Required with the allclient jar: "The Bouncy Castle security provider and CMS support JAR files are required." (`bcpkix-jdk18on.jar`, `bcprov-jdk18on.jar`, `bcutil-jdk18on.jar` from 9.4.0) and "The org.json.jar file is required." (for CCDTs in JSON). `jms.jar` "contains the JMS 1.1 and JMS 2.0 interfaces"; the page does not say whether it is needed without JMS. `fscontext.jar` and `providerutil.jar` "are required if your application performs JNDI lookups using a file system context", which the tests do not do. Read by a web fetch on 2026-12-22.
  - All of them are in `opt/mqm/java/lib/` of the image (layer listing above), so the Java tests copy `com.ibm.mq.allclient.jar`, the three Bouncy Castle jars, `org.json.jar` and `jms.jar` together.
  - Their licence is L-HYGL-6STWD6 too. The image's `opt/mqm/lap/licenses/Developer/notices` ("NOTICES AND INFORMATION", "IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024"; SHA-256 of the file ff0b76057cbc6fe08aa10558e07e13c7217d59c5876effa20ead28c50b275e4f) lists Bouncy Castle (`bcprov-jdk18on`, `bcpkix-jdk18on`, `bcutil-jdk18on`), `javax.jms-api` and `jakarta.jms-api`, and says "the third party code identified below is subject to the terms and conditions of the IBM license agreement for the Program and not the license terms that may be contained in the notices below". `org.json` is not named in it.
  - `opt/mqm/lap/licenses/Developer/non_ibm_license` of the image (SHA-256 862f84946d8fa6f910dc46dc7b6ff5110f1618822f96ef1463d66070ef492794), the "Separately Licensed Code" which is not under the IBM agreement, names only GPL and OFL parts (crmsh, DRBD, Pacemaker, Semeru Open Edition, IBM Plex fonts, and parts of the container and Liberty), none of the jars above.
- IBM MQ 9.4.x, q126140_: client components are "unlimited installs", "will not be counted against your purchased IBM MQ entitlement", and "The IBM MQ Clients ... are licensed under the IBM MQ Client license terms in the IBM MQ product license" (also SSFKSJ_9.4.0/overview/q133770_.html, the client for .NET).
- `com.ibm.mq.allclient` on Maven Central ("IBM MQ classes for JMS and Java"; the jar of 10.0.1.0, `Implementation-Version: 10.0.1.0 - p1001-L260922`, holds no licence file). The POM names the "IBM International Program License Agreement": L-ASCR-N5A7RX for 9.4.5.1, L-MKDD-7KHY2Q for 10.0.1.0 (the csol/terms URLs of the POMs are script pages; read through weblap). In L-ASCR-N5A7RX the purpose decides which agreement applies:
  - Its head: "If Licensee is obtaining the Program for purposes of productive use (other than evaluation, testing, trial "try or buy," or demonstration)", Licensee accepts the IPLA; "If Licensee is obtaining the Program for the purpose of evaluation, testing, trial "try or buy," or demonstration (collectively, an "Evaluation")", Licensee accepts both the Evaluation License and the IPLA. "The Evaluation License will apply during the term of Licensee's Evaluation."; the IPLA applies after it only with "a procurement agreement (e.g., the IBM International Passport Advantage ...)".
  - "IBM MQ 9.4 - 02/2025 (Evaluation)" and "IBM MQ for Non-Production Environment 9.4 - 02/2025 (Evaluation)": "If Client does not have previously agreed to license terms in effect for the Program, the International License Agreement for Evaluation of Programs (i125-5543-06) applies." This sentence only names the base agreement of the evaluation programs. "The evaluation period begins on the date that Licensee agrees to the terms of this Agreement and ends after 90 days."; i125-5543-06: "Licensee will destroy the Program and all copies made of it within ten days of the end of the Evaluation Period."
  - "IBM MQ 9.4 - 02/2025 (5724-H72)": the same sentence names the IPLA (i125-3301-15) as its base agreement when no terms were agreed. "IBM MQ Client 9.4" is among the "Components Not Used for Establishing Required Entitlements"; "Redistributables may be distributed, in object-code form, only as part of Licensee's value-added application that was developed using the Program".
  - So our use, testing without a paid entitlement, is an Evaluation: the jar from Maven would be under the 90-day evaluation licence. The `Production` set of the 9.4.5.1 C client is the same text (`lap/licenses/Production/LI_en`).
  - IBM MQ 9.4.x, "Obtaining the IBM MQ classes for JMS ... separately" (SSFKSJ_9.4.0/develop/q128170_.html): the self-extracting jar from Fix Central shows the same two agreements. "Java application development using a Maven repository" (SSFKSJ_latest/develop/q133650_.html) says nothing about the licence.
- The page "IBM MQ Redistributable Components" (IBM MQ 10.0.x, read by a web fetch; its parent topic is "IBM MQ license information", q126140_) lists "IBM MQ Clients from IBM Fix Central" and "IBM MQ Java Client components from Maven" (com.ibm.mq.allclient) as redistributable under IBM MQ, IBM MQ Advanced, the Appliance and the z/OS editions, with the condition "The queue manager to which the application connects must be entitled with one of the above Programs". IBM MQ Advanced for Developers is not in that list, so nothing may be redistributed with a developer queue manager. Using a client in our own tests is not redistribution.
- The C redistributable client, https://public.dhe.ibm.com/ibmdl/export/pub/software/websphere/messaging/mqdev/redist/ (read on 2026-12-22). Each archive has two sets of licences, `lap/licenses/Developer/LI_*` and `lap/licenses/Production/LI_*`:
  - `9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz` (2026-05-07, SHA-256 d01fa65721639040755ab155291d1f6327bd429e4f503748abe0f3b3a04fa853): Developer is L-HYGL-6STWD6, the licence of the image; Production is L-ASCR-N5A7RX. Its `java/lib` holds only `com.ibm.mq.tools.ras.jar`, no allclient.
  - `10.0.1.0-IBM-MQC-Redist-LinuxX64.tar.gz` (2026-10-13, SHA-256 f8f467d5e42001cc5cbe780b07d971fd2b0850de321753c4814ceced5248915e): Developer is L-GWLM-M6WVZU; Production is L-MKDD-7KHY2Q and the other 10.0 editions. It also holds the copybooks `inc/CMQ*`.
- Two IBM Developer tutorials, read as leads, state no licence: developer.ibm.com/tutorials/mq-develop-mq-jms/ (2026-09-24) fetches `com.ibm.mq.jakarta.client` from Maven Central; developer.ibm.com/tutorials/mq-connect-app-queue-manager-containers/ (2026-06-14) runs the image with `LICENSE=accept`.

### Licensing tools on EC2

No licensing tool (IBM License Metric Tool, IBM License Service) is needed: the developer licence counts nothing.

- The IBM software policy "Eligible Public Cloud BYOSL Policy" (https://www.ibm.com/software/passportadvantage/eligible-public-cloud-byosl-policy, read on 2026-12-22, last change log March 2024):
  - It "allows you to deploy and execute on an Eligible Public Cloud (EPC) any IBM software licensed to you directly or through an authorized IBM reseller under IBM license terms, subject to the use authorizations and restrictions stated in the applicable governing license agreements"; its table lists under Amazon "EC2 Instances & Dedicated Instances (Inc., AWS Outpost instances)", with the licensing tools "Traditional Deployments: IBM License Metric Tool".
  - "The "Required IBM Licensing Tools" are mandatory only when deploying capacity-based products (i.e., those licensed using Processor Value Unit (PVU) or Virtual Processor Core (VPC) metrics)."
  - Note 1: "In all instances: 1 vCPU = 1 Core = 1 VPC = 70 PVUs".
  - (http://www.ibm.com/softwarepolicies redirects to a script page of IBM Terms, which curl cannot read.)
- L-HYGL-6STWD6 has no PVU or VPC metric (see above).
- IBM MQ 9.4.x, "License annotations when building your own IBM MQ container image" (SSFKSJ_9.4.0/container/ctr_license_annot.html): for "IBM MQ Advanced for Developers (Non-Warranted)", productID "2f886a3eefbe4ccb89b2adb97c78b9cb", productMetric "FREE". The annotations are read by the IBM License Service in "Kubernetes and Red Hat OpenShift Container Platform environments"; the plan runs plain Docker.

### The password secret

The image reads the password of `app` from the file `/run/secrets/mqAppPassword` (and of `admin` from `/run/secrets/mqAdminPassword`).

- mq-container, branch 9.4.5 (commit e5623790f0e6658267ef8a715ad844f35544a4aa), Apache License 2.0:
  - `docs/pluggable-connauth.md`: "`mqAppPassword` and `mqAdminPassword` secrets passed to the container are mounted under /run/secrets directory."
  - `internal/simpleauth/simpleauth.go` line 39: `const MQ_APP_USER_SECRET_PATH = "/run/secrets/mqAppPassword"` (SHA-256 of the file 47dc75af5acba1b5714a04aad48707a2a8ce88d5689c4cb4d7272b0ac8c80dd3); `authservice/mqsimpleauth/src/simpleauth.h` line 23: `#define MQ_APP_SECRET_FILE_DEFAULT "/run/secrets/mqAppPassword"`.
  - The same paths on master (10.0.1.0), which also logs that `MQ_APP_PASSWORD` is ignored when the file exists.
- So plain Docker needs no Swarm: a file mounted read-only at that path is enough (`-v <file>:/run/secrets/mqAppPassword:ro`).

### The image and its configuration

- icr.io, list of tags read on 2026-12-22 with an anonymous token: the newest developer image is `9.4.5.1-r1`, index digest `sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986`. There is no 10.0 image yet, although there are 10.0 clients (mq-container master has a 10.0.1.0 change log).
- The developer configuration of the image (mq-container, branch 9.4.5, `docs/developer-config.md` and `docs/usage.md`):
  - `LICENSE=accept` or `view`; without it the container stops with a usage statement. `MQ_QMGR_NAME` names the queue manager.
  - Ports: 1414 the listener, 9443 the web console (`MQ_ENABLE_EMBEDDED_WEB_SERVER=false` turns it off), 9157 the metrics with `MQ_ENABLE_METRICS=true`. These metrics are Prometheus metrics of the queue manager, not usage data.
  - Objects, unless `MQ_DEV=false`: queues DEV.QUEUE.1 to 3, DEV.DEAD.LETTER.QUEUE, topic DEV.BASE.TOPIC, channels DEV.ADMIN.SVRCONN and DEV.APP.SVRCONN.
  - From 9.4.0 the passwords of `admin` and `app` come only from the secrets `mqAdminPassword` and `mqAppPassword`; `MQ_ADMIN_PASSWORD` and `MQ_APP_PASSWORD` are deprecated. The examples use Podman secrets and Docker Swarm.
  - MQSC files in `/etc/mqm` are run when the queue manager is created; MQ commands run with `docker exec`, for example `dspmq`.

### Unclear

- Whether automated tests count as "unit testing". Neither the licence (in five languages), nor IBM MQ license information, nor the README, nor the docs page defines the term.
  - Issue ibm-messaging/mq-container#484 (2021-12-02, still open) asks exactly this for a Jenkins worker. The one answer (2022-04-12) is by callumpjackson, an IBM employee: GitHub shows no role of his in mq-container, but his commits to ibm-messaging/mq-helm carry the address callumj@uk.ibm.com. He says the "test pipeline" in that case "is not limited to "unit testing", and therefore should be licensed", with the licence annotations set for the IBM License Service. The asker then asked "How do you define unit testing?" and got no answer. The clause on servers of several developers was already in the developer licence then (L-APIG-BYHCL7, 07/2021). It is a lead, not evidence, and it points against automated tests.
  - Our reading: the tests check Cobaltite's own code during its development, are run by its developers on a server they share, and serve no production and no third party. That is "internal development"; whether it is also "unit testing" only IBM can say. IBM sells "IBM MQ Advanced for Non-Production Environment" for "development, test and staging environments".
  - Web searches: `IBM MQ Advanced for Developers license terms "development" container icr.io/ibm-messaging/mq unit test`; `"MQ Advanced for Developers" license "unit testing" CI pipeline automated test allowed`; `"MQ Advanced for Developers" ライセンス ユニット・テスト 開発者のマシン CI`; `"IBM MQ Advanced for Developers" "unit testing" "multiple developers" servers license clarification shared test server`. They found issue #484, IBM MQ license information of 9.0 to 9.4, a reseller page, third-party licensing blogs (not evidence) and the flyer "WebSphere MQ Advanced for Developers" (public.dhe.ibm.com, MQ_Advanced_Developer_flyer_V3.pdf: "free to download for development & testing purposes on your desktop"; old, and it says it does not alter the licence).

### Not found

- weblap gives the English text whatever language is asked (`language=` by form, `lang=`); the translations came from the C client instead.
- The page of the container image through `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=containers-mq-advanced-developers-container-image` gave only the index of the documentation; the URL with SSFKSJ_9.4.0 gave the page. Pages of www.ibm.com/docs answer curl with an error page; they were read by a web fetch.
- IBM Community thread "mq license agreement" (2024-04) is about `mqlicense -accept`, not about these points.
- `org.json.jar` has no entry in the image's `notices` or `non_ibm_license` (searched for `org.json`, `json-java`, `JSON in Java`; the JSON entries there belong to RapidJSON and other parts). Nothing names a separate licence for it, so it ships as part of the Program under L-HYGL-6STWD6. (2026-12-22; the files were taken from layer sha256:4aadc448… of the image, streamed and not run.)
- q134770_ answers curl with 403 and is not in the Wayback Machine; it was read by a web fetch on 2026-12-22.
- `reference/` had no IBM MQ manual or licence; the licence texts are now in `reference/ibm/mq-licences/` (registration in README and SHA256SUMS pending).

<a id="procobol-multibyte-columns"></a>

## Pro*COBOL: multibyte characters in the columns, IRECLEN and ORECLEN

Checked on 2026-12-22 for [input.md](input.md#procobol-ireclen) (ledger T0139). No Oracle page says whether Pro\*COBOL counts the columns of an input line (12 to 72, 73 to 80) and IRECLEN in bytes or in characters, and none mentions a tab. Where Oracle does name a unit for Pro\*COBOL lines, it is bytes. From 11.1 on the guide does not support Unicode source; it says nothing on other multibyte sets, but the fixed bugs of the READMEs show Pro\*COBOL used with them (Shift-based sets, half-width kana).

- **What the pages say.**
  - From 11.1 on: "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code." (Programmer's Guide 11.1, B28428-03, 4-30, "Unicode Support for Pro*COBOL"; the same in 11.2 to 23; 26, 4.10, GUID-E8EED541; Japanese 26: 「Pro*COBOLでは、Unicodeで記述されたソース・コードをサポートしていません」). Not in 8.0.5 to 10.2.
  - Pro\*COBOL 1.7.3/1.6.9, fixed bug 265143: "Pro*Cobol did string continuation based on columns instead of bytes, which caused problems for COBOL compilers that limit the line length to 72 *bytes* not columns." (README of Pro\*COBOL 1.8.27 for 8.0.5; the same in the Japanese README of 10.1, B56292-13). This is about the generated lines: from then on they are cut by bytes.
  - Pro\*COBOL 1.8.27 and 8.0.5, fixed bug 606918 (also in the Japanese README of 10.1): "In a multi-byte environment, the line break could have occurred between bytes of a multi-byte character, causing compile time errors." It keeps a break out of a character, and gives no unit after the fix.
  - Fixed in Pro\*COBOL 8.0.3, bug 495491: "Source lines longer than IRECLEN usually resulted in spurious errors."; in 8.0.4, bug 547565: "Pro*COBOL would hang when IRECLEN was exceeded." (README of Pro\*COBOL 8.0.5). They do not say what a longer line does after the fix.
  - Fixed in 8.1.6, bug 706465 (Japanese README of 10.1): code after column 72 is accepted with the option EOL_PADDING=FALSE, and IRECLEN must then be set larger than the length of such lines. No unit is given.
  - Japanese README of 11.1 (E05740-04, `reference/oracle/pro-cobol-11.1-readme-ja/`), fixed bugs: 652497 (8.1.5), Pro\*COBOL generated wrong code for applications in Shift-based multibyte character sets; 616759 (8.1.5), spurious errors for multibyte characters other than letters and digits in names; 750712 (8.1.5), invalid code for programs with multibyte characters; 1885390 (9.2.0), Pro\*COBOL did not generate the right length for the filler holding an SQL statement with Japanese half-width kana longer than the largest literal. None gives the unit of a column.
  - IRECLEN and ORECLEN: "Specifies the record length of the input file" / "of the output file", no unit, in every release (26, GUID-251BA944 and GUID-0CB1B401; Japanese 「入力ファイルのレコード長を指定します」). "The IRECLEN and ORECLEN parameters do not have maximum values" (Administrator's Reference for Linux and UNIX 19, chapter 6, "Value of IRECLEN and ORECLEN parameters").
  - The coding areas "can be overridden by your compiler's rules", and "The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler." (26, GUID-776F3ADD and GUID-B054DAC4).
- **Other product, Pro\*C/C++ 9.2 (A97269), COMP_CHARSET:** "It is intended for use by developers working in a multibyte client-side environment (for example, when NLS_LANG is set to a multibyte character set)"; the backslash "in the second byte of a double-byte character" is escaped; "The need for this feature is common when developing in a Shift-JIS environment"; "This option has no effect when NLS_LANG is set to a single-byte character set." The option concerns the generated C code. That an Oracle precompiler reads its source as bytes of the NLS_LANG set is an inference from it, not a sentence of the page. Pro\*COBOL has no such page.
- **Searched without a result.**
  - Programmer's Guides 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23, 26 (PDF in `reference/oracle/`), the Japanese HTML of 11.1 to 26 and the Japanese PDF of 10.1 and 10.2: IRECLEN, ORECLEN, multibyte, multi-byte, NLS, NCHAR, PIC N, DBCS, column, character set, tab. The multibyte pages are about host variables (NLS_LOCAL, PIC N and PIC G, blank padding), not about lines.
  - Pro\*COBOL Supplement 1.8 (A42524-1) and Programmer's Guide to the Oracle Precompilers 1.8 (A42525-1): the same; the 1.8 guide gives CHAR and VARCHAR2 widths "in bytes, not characters", for database columns.
  - Release Notes 12.1 to 23 and Getting Started for Windows 8.1.6 to 10.2 (with the Japanese of 10.1): only `ireclen=132` in the sample batch files.
  - Globalization Support Guide 19, "Programming with Unicode" (https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html), and `reference/oracle/dl-nls/`: nothing on precompiler sources.
  - Web searches in English and Japanese (Pro\*COBOL IRECLEN multibyte; 全角 72桁 バイト; IRECLEN 漢字 シフトJIS), 2026-12-22: only the pages above, and compiler manuals of other vendors.
  - Pro\*C/C++ 19 guide PDF (https://docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/pro-c-c-programmers-guide.pdf) and its globalization page: empty answer and 404.
  - English READMEs of 10.1, 10.2 and 11.2 on docs.oracle.com (`readmes.112/e41331`, `readmes.102/b14227`, `readmes.101/b12813`): 404; the Wayback Machine has none of them.
- **Where the pages are.** The README of 1.8.27 and of 8.0.5 is read from a mirror of the Oracle 8.0.5 documentation at Brookhaven (https://www.sdcc.bnl.gov/phobos/Detectors/Computing/Orant/doc/relnote.805/w27.htm and w28.htm); the Japanese README of 10.1 from https://docs.oracle.com/cd/E16338_01/readmes.112/b56292/procobol101_readme.htm and https://docs.oracle.com/cd/F25597_01/document/products/oracle10g/101/generic/B13723-07/ch09.htm; Pro\*C/C++ 9.2 from https://docs.oracle.com/cd/B10500_01/appdev.920/a97269/pc_10opt.htm; the UNIX reference from https://docs.oracle.com/en/database/oracle/oracle-database/19/unxar/using-oracle-precompilers-and-oracle-call-interface.html.
- **What this means for Cobaltite.**
  - A source read as UTF-8 with a character above ASCII is outside what 11.1 to 26 support, whatever the columns say. Counting UTF-8 bytes there rests on no page.
  - A source in Shift_JIS, EUC or another multibyte set (`--encoding`) is refused by no page, and the READMEs show such sets in use (652497, 1885390). The unit that Oracle names for Pro\*COBOL lines is bytes (265143), Pro\*C by inference reads its source as bytes of the NLS_LANG set, and the guide leaves the format of lines to the compiler. For the input columns and IRECLEN this is indirect: no page says it.
  - Tabs: no page of any release.

<a id="procobol-areas-tabs-host-whenever"></a>

## Pro*COBOL: area ends in blocks, tabs, COPY and host names, WHENEVER DO PERFORM

Checked on 2026-12-22 (ledger T0189, applied in T0194). In a block of EXEC SQL, area A matters only for where the EXEC keyword starts (PCB-00403). Comment lines and SQL comments do not depend on any area end after column 7. Pro\*COBOL does not parse COPY. A missing DO PERFORM target is reported by the COBOL compiler (COBCH0348). No page tells how a tab is counted. What Cobaltite does: [input.md](input.md#procobol-block-area-ends).

- **Found.**
  - Pro\*COBOL 26: GUID-776F3ADD, GUID-EA15DD4C, GUID-11119814, GUID-0499C071, GUID-1F3428EE, GUID-3B5CE55B, GUID-97E271FE, GUID-CA276F71 and GUID-0B66770E (`reference/oracle/pro-cobol-26-programmers-guide-ja/`).
  - Pro\*COBOL 19c E96466-02: 2-9/2-10, 2-12, 2-17 to 2-19, 4-18, 8-14 to 8-17, 14-6.
  - Database Error Messages 9.2 A96525-01, pp. 43-9 and 43-19, and 11.2 E17766-03, p. 108-15: PCB-00223, PCB-00224 and PCB-00403. 8.0.5 and 10.2 have them as well.
  - Visual COBOL/ED Messages 12.0, COBCH0348 (ovb1742952362934, fetched through docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/).
  - SE 4.0 SP2 classic/emsynt.htm and utcsin.htm; Object COBOL Developer Suite 4.2 cyadir.htm (CHANGE-MESSAGE).
  - Visual COBOL 12.0 for VS cpe1742952510998 (CP).
- **Searched without a result.**
  - Programmer's Guides 8.0.5, 8.1.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 21, 23, 26 (text of the PDFs in `reference/oracle/`): tab, tab stop, area A/B outside 2.2.4, PCB-; nothing on tabs or on multibyte characters at area ends.
  - Database Error Messages 12.1, 12.2, 18, 19, 21: no PCB chapter (0 hits for PCB-00403).
  - docs.oracle.com/en/error-help/db/pcb-00403/, pcb-00224, pcb-00223: 404. ora-01403 answers 200, so the PCB codes are simply absent.
  - COBSQL pages of Visual COBOL 12.0 for VS (the 13 in `reference/micro-focus/visual-cobol-12.0-en/`): no tab rule.
  - MF message lists: no severity for 0348.
  - Web searches on 2026-12-22: "Pro*COBOL precompiler tab character source line column" found only HP/Compaq COBOL tab stops, Actian Ingres ESQL, Sun f77 tab format and MF columns 73 to 80. "Pro*COBOL PCB-S-00224 ambiguously referenced variable COPY copybook" found only IBM pages. "Pro*COBOL プリコンパイル タブ 全角 コメント EXEC SQL 桁 エラー" found only the Oracle guides already held.
- **How the generated code names a host variable (follow-up, 2026-12-22).** Pro\*COBOL passes it as `CALL "SQLADR" USING <item> IN <group> ...`, qualified by the groups of its declaration as Pro\*COBOL parsed it.
  - Bug 634854 (fixed in 8.0.4/8.0.5; Japanese README of 11.1, E05740-04, `reference/oracle/pro-cobol-11.1-readme-ja/procobol_readme.htm`; Japanese README of 10.1, ch09.htm): with MODE=ANSI and a Declare Section below `01 EMP-REC-VARS. 10 EMP-REC.`, the fix gives `EMP-NAME-LEN IN EMP-NAME`, without the groups outside the Declare Section.
  - Bug 693570 (same READMEs): a FILLER group in `01 EMP-REC` gave `TEST-NUMBER IN EMP-NUMBER IN EMP-REC` and compile errors.
  - Bug 631374 (README of 8.0.5, `reference/oracle/pro-cobol-1.8-8.0.5-readme/w28.htm`; Japanese README of 11.1): `01 EMPNAME. 49 EMPNAME-LEN` was generated as `EMPNAME-LEN`, fixed to `EMPNAME-LEN IN EMPNAME`.
  - The compiler side: "The complete set of qualifiers for a data-name must not be the same as any partial set of qualifiers for another data-name" (Object COBOL 4.1 LR 2.6.5.1, lrclan.htm; Enterprise Developer 2.1, HRLHLHCLANU045F001; Net Express 5.1 WP1 lhclan.htm).
  - Inferred, not stated: a level-01 host variable is generated without qualifiers; groups in copybooks of COPY are left out of the chain (GUID-0499C071).
  - Searched without a result: Programmer's Guides 8.0.5 to 26 (SQLADR in generated code, "generated code", SQ0001, SQLCTX, qualif, IN/OF; only SQ0001 FILLER literals in 26, 5.8.1.1, and the WHENEVER STOP note); Pro\*COBOL Supplement 1.8 ch1.htm (`:GROUP.ITEM` fully qualified on the SQL side, dropped from 8.0.5 on); Getting Started for Windows 10.1 and 10.2; Database Error Messages 9.2 and 11.2 (PCB-00223/00224 say nothing of the COBOL scope); web search on 2026-12-22 for "CALL "SQLADR" USING" "IN" Pro*COBOL generated code (only Oracle guides A58232 ch04, A96109 and mirrors). Oracle support was not reachable without login.

<a id="euc-halfwidth-kana-columns"></a>

## Micro Focus and Pro\*COBOL: EUC half-width katakana in the columns

Checked on 2026-12-22 (ledger T0154). Micro Focus counts the columns of a source line in bytes: its manuals say that a Shift-JIS half-width katakana, which becomes two bytes in EUC, moves the source code so that it no longer compiles. For Pro\*COBOL no Oracle page gives the unit of input lines: counting bytes of `--encoding` there is the user's decision of 2026-12-22, resting on the indirect evidence of T0139 (see [above](#procobol-multibyte-columns)). With both counting bytes, an EUC half-width katakana counts as two columns, and the two counts no longer put a character in different areas. Recommendation: drop the refusal of T0123 and count bytes.

- **Micro Focus: what the pages say.**
  - FLAGEUC, message 1092: "Source code contains SHIFT-JIS Katakana characters which will not compile on the target machine due to codes expanding to two bytes and moving source code." Message 1090: "Alphanumeric literals contain 8-bit Shift-JIS Hankaku Katakana characters which will expand into 16-bit codes on EUC." (Visual COBOL 8.0 for Eclipse on Windows, `HRCDRHCDIRCH`; the Japanese of Visual COBOL 8.0 and 11.0, same page ID: 「これらの文字は、2 バイトに拡張されてソース コードが変更されるため、ターゲット マシン上でコンパイルされません」). Messages Reference 12.0: COBCH1090, COBCH1091 and COBCH1092 (`nlk1742953220937`, `rmb1742953221009`, `oan1742953221084`; titles only).
  - Variable format: "this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters" (Enterprise Developer 2.1, `HRLHLHINTR01U999`; Visual COBOL 11.0 Japanese, same ID: 「1 バイト文字では最長 250 文字まで、2 バイト文字では最長 125 文字まで」; Object COBOL 4.1 `lrintr.htm`; Server Express 5.1 Japanese `lhintr.htm`). The limit is 250 bytes.
  - Free format: the maximum length of a source line in UTF-8 is 256 bytes of source (Visual COBOL 11.0 Japanese, `HRLHLHINTR01U008`).
  - Glossary: a column is "A character position within a print line", and a character position "the amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY" (Object COBOL 4.1 `lrglos.htm`; Visual COBOL 11.0 Japanese `HRLHLHGLOS01`, 列位置 and 文字位置). The glossary speaks of a print line; that the same unit holds for the columns of a source line is an inference.
  - Mixed literals: the programmer must keep the two bytes of a DBCS code from being split (Visual COBOL 11.0 Japanese `HRLHLHDBCS01S015`: 「プログラマーは DBCS コードの 2 つのバイトが分割されないようにする責任がある」).
  - EUC half-width katakana is a "hybrid double-byte character" and cannot be used in ALPHABET IS (Visual COBOL 11.0 Japanese `HRLHLHEDBC0I`).
  - Object COBOL 4.1 Programmer's Guide, chapter 7 (`prnals.htm`): editing and cursor movement in the tools "are by byte and not by character", and in the Editor "You cannot split DBCS characters across margin boundaries".
- **Pro\*COBOL.** Bug 1885390 (fixed in 9.2.0), Japanese README of 11.1 (E05740-04) and 10.1: 「SQL文に日本語半角かな文字を使用する場合に、SQLの長さが最大のリテラルより長いと、そのSQL文を保持する充填文字についてPro*COBOLで正しい長さが生成されませんでした」. It is about the length of the generated FILLER (a length in bytes), not about input columns. The rest is in [Pro\*COBOL: multibyte characters in the columns](#procobol-multibyte-columns).
- **IBM, context only.** "column: A byte position within a print line or within a reference format line. ... A column holds one single-byte character." (Enterprise COBOL for z/OS 6.4 Language Reference, SC27-8713-03, glossary).
- **Searched without a result.**
  - Visual COBOL 11.0 Japanese (local, all pages): 半角カ, EUC, 72/73 with バイト, 桁, カラム, 列. Only the pages above, and the rule that a `$SET` directive must end by column 72 (`HRCDRHCDIR0X`), with no unit.
  - Server Express 4.0 SP1 to 5.1, Net Express 5.0 to 5.1, Mainframe Express 3.0 (English, local): katakana; only the DBCS pages of the Language Reference (`lhedbc0i`, `lhedbc0u`) and class library methods (asDBKatakana, asSBKatakana).
  - Server Express 2.2, 4.0 SP1, 5.0 and 5.1 and Net Express 5.0 in Japanese (local, decoded from Shift_JIS): 半角カ and EUC are only in `lhedbc01.htm` of 5.0 and 5.1 (ALPHABET: in EUC half-width katakana 「シフト・コードと組み合わせて2バイトで使用される」, and the NCHAR examples); the source format page of 5.1 (`lhintr.htm`) says カラム and gives the variable format limit as above. Nothing on EUC columns.
  - Pro\*COBOL for Windows Getting Started 9.2 and 1.8.77, Japanese (J06341-01, https://docs.oracle.com/cd/F25597_01/document/oracle9i/920/windows/J06341-01.pdf, saved to `reference/oracle/t0154/`): nothing on columns, bytes, EUC or kana.
  - Web searches, 2026-12-22: "Pro*COBOL 半角カナ EUC 72桁 バイト プリコンパイル", "Micro Focus COBOL EUC 半角カタカナ ソース 桁 ずれ 2バイト 固定形式", "\"Pro*COBOL\" \"1885390\"": only Oracle guides, Fujitsu, Hitachi and NEC manuals, nothing on the question.
- **Pages saved (not committed).** `reference/micro-focus/t0154/vc80-en-HRCDRHCDIRCH.html` (https://docs-be.rocketsoftware.com/api/bundle/visualcobol_dg4_80_html/page/HRCDRHCDIRCH.html), `reference/micro-focus/t0154/msg12-*.json` (https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<page>), `reference/oracle/t0154/J06341-01.pdf`.
- **What this means for Cobaltite.**
  - In a Shift_JIS or EUC source (`--encoding`), the areas of fixed format (7, 8 to 11, 12 to 72, 73 to 80) are counted in bytes of the encoding, for the Micro Focus reading and, by the decision above, for Pro\*COBOL blocks alike. The refusal where the two counts differ can go.
  - Tests should name `HRCDRHCDIRCH` and `HRLHLHINTR01U999`: an EUC line whose half-width katakana pushes text past byte 72 (ignored as columns 73 to 80), and the same line in Shift_JIS, where it stays in area B.
- **Other dialects (ledger T0157, 2026-12-22).** Cobaltite now counts bytes for MF, IBM and GC, and wherever Pro\*COBOL reads the source; the other dialects keep the columns of Koopa.
  - IBM: the glossary above is on p. 809 of SC27-8713-03; it is taken as the rule for the dialect IBM, not only as context.
  - GnuCOBOL: cobc 3.2 (MSYS2 build), `-std=default`, `mf` and `ibm`, a fixed-format line `MOVE 'ｱｱｱｱｱｱ' TO K` with `DISPLAY 'A' 'B'` whose `'B'` is in columns 68 to 70 in Shift_JIS: Shift_JIS displays `AB`, the same line in EUC-JP (each katakana X'8EB1') displays `A`, so `'B'` fell into columns 73 to 80 by bytes.
  - Fujitsu NetCOBOL 12.2 Language Reference (B1WD-3477-04ENZ0), reference format (1.5): areas by "character position", with no statement of bytes for source lines (only for data: "The number of character positions is equal to the number of bytes", USAGE clause, 5.4.17). Not taken as evidence for the source.
  - ACUCOBOL-GT 8.1.3 Reference Manual: the identification area is columns 73 to 80; nothing on multibyte characters in the columns.
  - Not searched yet: ILE, RM/COBOL, Hitachi COBOL2002, NonStop, the ISO standards. They keep the columns of Koopa until a page is found.
  - Tests: `fixed_format_columns_count_bytes_of_the_encoding`, `pro_cobol_columns_of_euc_and_shift_jis` (apps/cobaltite-cli/tests/input.rs), `columns_count_bytes_by_dialect` (crates/cobaltite-grammars).

<a id="characters-across-the-end-of-an-area"></a>

## Characters across the end of an area, characters of unknown bytes, and UTF-16 in the columns

Checked on 2026-12-22 (ledger T0169). No manual tells in which area the compiler takes a character which stands across the end of an area of fixed or variable format, or what a column is in UTF-16. So a program with such a line is not executed ([input.md](input.md#the-encoding-of-the-source)).

- **Micro Focus: silent** on a character across 6|7, 7|8 or 72|73, on characters of unknown length there, and on the columns of a UTF-16 source. What the pages do say:
  - A DBCS character is two bytes, two character positions: "250 single-byte or 125 double-byte characters" (Server Express 4.0 SP2 `lhintr.htm`; Visual COBOL 11.0 Variable Format `ErOIdWdzdhiEX9h8JCbgXw`); "All Double Byte Character Set (DBCS) symbols are two bytes (two characters) long" (COBCH1008, `kqb1742953214043`).
  - "It is the programmer's responsibility to ensure that the two halves of a DBCS code do not get separated", for data and literals (Server Express 4.0 SP2 `lhdbcs01.htm`, `lhedbc01.htm`; Enterprise Developer 2.1 `HRLHLHDBCS01S011`, `HRLHLHDBCS01S015`; Visual COBOL and Enterprise Developer 3.0 to 11.0 in Japanese, `HRLHLHDBCS01S015`).
  - DBCS and N literals "cannot be continued across lines" (Enterprise Developer 2.1 `HRLHLHDBCS01S013`, `HRLHLHDBCS01S012`; Server Express 4.0 SP2 `lhdbcs01.htm`).
  - COBCH0570 (`qfg1742953180060`): "You do not have sufficient space in area B for SO/SI characters to be inserted for the DBCS items": area B is counted in bytes up to column 72; nothing on a character crossing it.
  - COBCH1001 (`soh1742953213426`): a character in column 7 which the compiler cannot interpret is treated as a space. That is about a whole character, not half of one, and is not taken to accept a crossing.
  - Editor only: "You cannot split DBCS characters across margin boundaries" (Object COBOL 4.1 and Server Express 2.0 `prnals.htm`; Server Express 4.0 SP2 Japanese `classic/prnals.htm`).
  - `SOURCE-ENCODING` takes `UTF16` (`GUID-8D8BB85B`, Visual COBOL 3.0 to 11.0) and says nothing of columns. The only measure of a Unicode source line is "256 bytes of source when represented in UTF8 encoding", for free format (Visual COBOL 11.0 and 12.0 Free Format, `XXEVosWDQ2d60fSqs5d3mw`, `qEqyn_rdUHZxTI1S~ofKyA`).
- **IBM: a DBCS string may not run onto the next line**, which covers column 72, where the program text of a line ends; no page tells what the compiler does with a character split there (Enterprise COBOL 6.4 Language Reference, SC27-8713-03):
  - p. 12: "Words formed with DBCS characters cannot be continued across lines."
  - p. 48: "The embedding of DBCS characters in a comment line must be done on a line-by-line basis. Words containing those characters cannot be continued to a following line."
  - p. 58: DBCS user-defined words, DBCS literals and literals containing DBCS characters cannot be continued.
  - p. 117: "When a comment-entry that is contained on multiple lines uses DBCS characters, shift-out and shift-in characters must be paired on a line."
  - Programming Guide 6.4 and 4.2: only splitting of data ("Avoid operations that might split a multibyte character"), nothing on source columns.
- **GnuCOBOL, measured** (cobc 3.2, MSYS2 build, `-std=default`, `mf` and `ibm`, EUC-JP, テ = X'A5C6'):
  - X'A5' in column 72 and X'C6' in 73, after `DISPLAY 'C'`: "'?' is not defined", nothing compiled.
  - The same inside a literal whose quote follows: "continuation character expected".
  - The same inside a literal which goes on in a continuation line: compiled, the literal keeps X'A5' alone (output `a5 59 5a` before `YZ`); in Shift_JIS, あ = X'82A0' in columns 72 and 73, the same with X'82' (measured 2026-12-22, ledger T0177).
  - X'A5' in column 6 and X'C6' in 7: "invalid indicator '?' at column 7".
  - The same character at 72 and 73 of a comment line (`*` in column 7): compiled and run.
  - Variable format (`-fformat=variable`): three EUC katakana of half width (six bytes) and `*` make a comment line; in Shift_JIS (three bytes) the line is program text.
- **Unknown bytes.** A character decoded from the source whose bytes cannot be told again: U+FFFD for bytes which were no character, a character of JIS X 0212 in EUC-JP (three bytes; encoding_rs decodes them and never encodes them), or one which sequences of different lengths stand for. Where the columns are bytes, the area of the text after it is not known.
- **Searched without a result** (2026-12-22; the first round, then a wider round of ledger T0169):
  - Local `reference/micro-focus/`, all 43927 `.html` and 9193 `.htm` pages: DBCS, double-byte, multi-byte or UTF near column 72, 73, 7 or 8, margin R or area B; split, straddle or cross with column or margin; in Japanese 2 バイト, DBCS, 全角 or 日本語 near 72 桁, 7 桁目, カラム, 列 or 領域 B. Only the editor note and the line lengths above.
  - Server Express 4.0 SP2 (local copy of `https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/`): English `lhintr.htm`, `lhdbcs01.htm`, `lhedbc01.htm`, `lhglos01.htm`; Japanese `classic/` (895 pages from CP932): `atdbcs.htm`, `atedbc.htm`, `prnals.htm`, `emsynt.htm` (messages 0004, 0570, 0717, 0718, 1001, 1008, 1048), `cyadir.htm` (DBCS, DBCSSOSI, DBCHECK, NCHAR, SOURCEFORMAT). Nothing on a split character.
  - Visual COBOL 10.0 to 12.0 and Enterprise Developer 12.0 in English: the source format pages (`VRvo1vP6nBgcvQF_SDO65A`, `hDrIghe8eoQbbYdkD352SA`, `Z51KXvriH2AzFlWb1sNDDg`, `D6XoYVyaifhU7kvFj5Ke4Q`, `Ktk3TfS4OK2hff5Kl6M0Iw`, `ErOIdWdzdhiEX9h8JCbgXw`, `XXEVosWDQ2d60fSqs5d3mw`), continuation of lines (`T7mCy8tjreKqZeLecgKgUg`), the glossary, UTF-8 literals (`embiVkXp2eYHNBn35gOp7w`).
  - Enterprise Developer 2.1 in English, the 16 pages `HRLHLHDBCS01*`; Visual COBOL and Enterprise Developer 3.0 to 11.0 in Japanese: `HRLHLHDBCS01*`, `GUID-8D8BB85B`, `GUID-12D27CD2`, the directive pages with 7 桁 or 72 列 (`HRCDRHCDIR0X`, `HRCDRHCDIR2S`, `HRCDRHCDIR9J`), `HRLHLHINTR01U904`; Visual COBOL 11.0 Japanese pages with both DBCS and 分割.
  - Visual COBOL and Enterprise Developer 12.0 messages (`https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<id>.html`): all 1939 COBCH titles and the other titles for split, column, half, encoding and UTF; fetched COBCH0004, 0010, 0570, 0706, 0717, 0797, 1001, 1008 and 1048. None is about a character split by a column. COBCH0570, 1001 and 1008 are saved to `reference/micro-focus/t0169/`.
  - Net Express 4.0 `atdbcs.htm` from the Wayback Machine (`https://web.archive.org/web/20041119164413id_/http://supportline.microfocus.com:80/documentation/books/nx40/atdbcs.htm`): the same text as `lhdbcs01.htm`. Net Express 3.1 `atdbcs.htm` and `atedbc.htm` on microfocus.com: 404.
  - Visual COBOL 9.0 "Specifying character encoding" (`GUID-B456C3FA`): 444 on microfocus.com, 404 on the Wayback Machine and amc.
  - Web: "Visual COBOL SOURCE-ENCODING directive UTF16 source fixed format columns", "Micro Focus COBOL DBCS character column 72 split fixed format source", "docs.rocketsoftware.com Visual COBOL 12.0 SOURCE-ENCODING UTF16": only the pages above and a community thread.
  - IBM 6.4 Language Reference for DBCS with column 72, split, across and Area B: only the rules above; Programming Guides 6.4 and 4.2.
- **What this means for Cobaltite.** `ProgramArea::problems` (crates/cobaltite-cobol) notes such lines; `run`, `ir`, `compile` and `java` do not execute them, other commands warn.
  - Each dialect's message names its own evidence: for MF the silence of the pages above (HRLHLHDBCS01S015, `lhdbcs01.htm`, COBCH0570), for IBM SC27-8713-03 pp. 12, 48, 58 and 117, the measurement of cobc for GC alone (GnuCOBOL is evidence for GC only).
  - Where Cobaltite counts columns by its own convention (two for a character of full width: ILE, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO), the pages above are about bytes of DBCS codes and do not apply; the refusal rests on that convention. MF, IBM and GC count bytes of UTF-8 too ([utf8-source-columns](#utf8-source-columns)).
  - Not refused: a whole line of comment by `*` in column 1 of Micro Focus (GUID-66D06BD6); column 72 of a comment line; U+3000 across column 72 (blank on both sides) where no literal is open there (none left open by the line, not a continuation line); a character of unknown bytes followed only by blanks which ends before the last area ends however many bytes it has.
  - In a block of EXEC SQL in FIXED, Pro\*COBOL's own refusal (oracle.rs) is the only message.
  - Tests: `characters_across_the_end_of_an_area`, `characters_across_in_copybooks_and_warnings`, `pro_cobol_refuses_a_character_across_an_area_once`, `characters_of_unknown_bytes_in_the_areas`, `fixed_format_in_utf_16` (apps/cobaltite-cli/tests/input.rs).

<a id="utf8-source-columns"></a>

## The columns of a source in UTF-8 for MF, IBM and GC

Researched on 2026-12-22 (ledger T0172), built in T0175. With a source in UTF-8, MF, IBM and GC count the columns of fixed and variable format in bytes of UTF-8, not in characters and not in display widths. A character of UTF-8 whose bytes cross 6|7, 7|8 or 72|73 is then split, as a DBCS code can be, and is refused ([input.md](input.md#the-encoding-of-the-source)).

- **Micro Focus: indirect** (◐). No page gives the unit of a fixed-format column of a UTF-8 source. Every page which gives a unit for a source line gives bytes, one of them for UTF-8 explicitly. With the glossary this is the grade of evidence on which bytes were taken for Shift_JIS and EUC ([euc-halfwidth-kana-columns](#euc-halfwidth-kana-columns)).
  - Visual COBOL 11.0 (`XXEVosWDQ2d60fSqs5d3mw`) and 12.0 (`qEqyn_rdUHZxTI1S~ofKyA`) in English, Free Format: "There is no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 256 bytes of source when represented in UTF8 encoding." The same in Japanese in all 18 local copies of `HRLHLHINTR01U008`, Visual COBOL and Enterprise Developer 3.0 to 11.0.
  - Server Express 4.0 SP2 (`lhintr.htm`) and Enterprise Developer 2.1 (`HRLHLHINTR01U008`): "250 single-byte or 125 double-byte characters", with no sentence on UTF-8. UTF-8 sources are not documented before 3.0 (SE 4.0 SP2, SE 5.1, NX 5.1 WS1 have UTF-8 only in XML samples and `lhares01.htm`).
  - Variable Format (Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`, 12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`): "250 single-byte or 125 double-byte characters".
  - Glossary of Visual COBOL 12.0 (`UlZubuEfG3a7MzmmzMWEYg`): "column: A character position within a print line or a screen line"; "character position: The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY".
  - Fixed Format (`_TBm1Hdg69jDh9cV7lKJOA`): "up to a maximum of 80 columns", no unit.
  - `SOURCE-ENCODING` (Visual COBOL 11.0 Japanese `GUID-8D8BB85B`; 12.0 English `eY4vVVGe4sV0CftO_viVtA`, saved to `reference/micro-focus/t0172/`): ANSI, OEM, UTF8, UTF16, UTF16P, and a byte order mark overrides it; nothing on columns. COBOL for Visual Studio Code (`GUID-07A6E876`, saved): "When utf8bom is set, the Compiler will recognise the file encoding as UTF8."
  - The nearest rule for a split character is for DBCS: the programmer keeps the two bytes of a DBCS code together (`HRLHLHDBCS01S015`); nothing on a split sequence of UTF-8.
- **IBM: direct** for its UTF-8 compiler.
  - Enterprise COBOL for z/OS has no UTF-8 source: "ccsid must be an integer that represents a valid CCSID for an EBCDIC code page" (Programming Guide 6.4, SC27-8714-03, CODEPAGE, p. 353).
  - COBOL for Linux on x86 1.2 compiles in the code page of the locale: "The code page that is used for compilation is based on the locale setting at compile time" (Programming Guide, SC28-3118-01, p. 201), and Table 20 lists the code page utf-8 (p. 205).
  - Its Language Reference (SC28-3117-01) defines "column: A byte position within a print line or within a reference format line" (glossary, p. 648), as Enterprise COBOL does (SC27-8713-03, p. 809). Words formed with multibyte characters cannot be continued (p. 12); a literal with multibyte characters cannot be continued (pp. 35 and 48).
  - Context only, an editor: IBM LPEX `useSourceColumns` counts Unicode characters by default and bytes for DBCS/MBCS source encodings "to better emulate the editing of host files" (saved to `reference/ibm/t0172/`).
- **GnuCOBOL, measured** (cobc 3.2.0, MSYS2 ucrt64; `-std=default`, `mf` and `ibm` alike; fixed unless noted; sources in UTF-8 without a byte order mark):

| Case | By characters | By bytes | cobc 3.2 |
| --- | --- | --- | --- |
| `DISPLAY 'éééééé'`, then `'B'` in characters 68 to 70 | shows `B` | `'B'` in 74 to 76, ignored | `éééééé` only |
| the same with `'eeeeee'` | shows `B` | shows `B` | `eeeeeeB` |
| `DISPLAY 'ああ'` and `'B'` in characters 68 to 70 | fine | `'B` from 72 on: open literal | "continuation character expected" |
| eight あ, `'B'` in characters 60 to 62 (columns 68 to 70 for Koopa, bytes 76 to 78) | shows `B` | ignored | `B` not shown |
| `12345あ` (bytes 6 to 8) | indicator a space | indicator X'81' | "invalid indicator at column 7" |
| `12345é` (bytes 6 and 7) | indicator a space | indicator X'A9' | "invalid indicator at column 7" |
| `123456é` (bytes 7 and 8) | indicator é | indicator X'C3' | "invalid indicator at column 7" |
| a literal to column 71, é in bytes 72 and 73, continued with `'YZ'` | ends in é | ends in X'C3' | compiles; output ends `c3 59 5a`, a lone lead byte |
| the same with あ in bytes 72 to 74 | ends in あ | ends in X'E3' | compiles; output ends `e3 59 5a` |
| `*` comment line with é across 72 | comment | comment | compiles |
| `-fformat=variable`, six é and `'B'` in characters 246 to 248 | shows `B` | past 250, ignored | `éééééé` only |

- **Decision** (PM, 2026-12-22): bytes of UTF-8 for MF, IBM and GC; a character split at 6|7, 7|8 or 72|73 is refused, for GC too, although cobc keeps the lone byte at 72|73: Cobaltite executes no broken bytes. MF stays ◐. Pro\*COBOL keeps its refusal of any character of UTF-8 which is not ASCII from 11.1 on.
- **Searched without a result** (2026-12-22):
  - Local `reference/micro-focus/`: Visual COBOL 11.0 Japanese, all pages with UTF-8 and 桁, カラム, 列位置, 文字位置, 72, ソース行 or ソース プログラム: only literals, directives, SQL, `HRCDRHCDIR0X` ($SET by column 72, no unit) and `GUID-03D75585` (UTF-8 literals). Visual COBOL 11.0 and 12.0 in English: "right margin", `SOURCE-ENCODING`, "UTF-8 source": only the pages above. `SOURCE-ENCODING` is not in the local copies of Enterprise Developer 2.1 to 3.0 or Visual COBOL 2.0, 3.0 and 5.0 (partial mirrors).
  - docs.rocketsoftware.com (map `kqSEc7PNreRDjTSXypD2pg`, Visual COBOL 12.0 for Eclipse on Windows): `SOURCE-ENCODING`, `RUNTIME-ENCODING` (`u0hIaEMU1nBpGX6YmomW3A`), Unicode Support (`dFfHA2nJK4vtE80sl2838g`), cobutf8 (`zUfW~ByOd16aGFjVldmQPg`), COBOL and character encoding (`nM6RujG6IaVkbN5jmUBHKA`), UNIX and Windows character encoding (`Dj5kZykmzhZniJbLUh9saQ`, `K0LZTqpwRuHNAfI1Ls6iZw`): all found, all silent on source columns.
  - docs-be.rocketsoftware.com bundle `visualcobol_dg4_80_html`: UTF-8 Data (`GUID-ED574236`, data items only); "Specifying character encoding" (`GUID-B456C3FA`): 404 in bundles 80, 90 and 100, and on cabs.microfocus.com.
  - microfocus.com/documentation/visual-cobol/ VC22, VC23, VC24, VC30 and VC40 `GUID-8D8BB85B`: redirected to an opentext.com 404; no Wayback Machine snapshot.
  - Web searches for UTF-8 source, fixed format, column 72 and bytes in Visual COBOL, in Japanese for 固定形式 72 桁 バイト 全角, for editor margins with double-byte characters, and for COBOL for Linux on x86 UTF-8 columns: nothing beyond the pages above.
  - IBM Enterprise COBOL 6.4 Programming Guide (local PDF): UTF-8 with source, column or compile, ASCII with source or compile, "source ... EBCDIC": only CODEPAGE, p. 353. ibm.com/docs `SS7FZ2_1.2.0` PDFs: curl got 403, read by a web fetch and saved to `reference/ibm/`.
- **Tests**: `utf8_columns_count_bytes`, `utf8_characters_across_an_area_are_refused`, `pro_cobol_utf8_non_ascii_still_refused_once` (apps/cobaltite-cli/tests/input.rs), `columns_are_bytes_of_utf8_where_the_dialect_counts_bytes` (apps/cobaltite-cli/tests/format.rs), `definitions_after_utf8_characters_are_at_the_name` (apps/cobaltite-lsp/tests/server.rs), `github_30_full_width_characters` (crates/cobaltite-parser/tests/issues.rs), `source_columns_count_bytes_of_utf_8` (crates/cobaltite-cobol).

<a id="mf-tab-stops-in-bytes"></a>

## Micro Focus: tab stops after multibyte characters

Researched on 2026-12-22 (ledger T0215). The stops of `SOURCETABSTOP` are counted in the columns of the line, which for Micro Focus are bytes of the source, so a character of two bytes before a tab takes two of the columns up to its stop. No page says this of tabs outright: the evidence is indirect (◐), the same grade as that of the columns themselves. IBM and GC count the tab length of the project in bytes as well.

- **Micro Focus: what the pages say.**
  - `SOURCETABSTOP`: "Sets the tab stop boundary in effect. When the Tab key is pressed, the cursor advances n spaces to position itself on the next specified tab position"; "Setting NO-SOURCETABSTOP stops spaces being inserted when a tab is encountered" (Visual COBOL 8.0 for Eclipse on Windows, `HRCDRHCDIRCE`, saved to `reference/micro-focus/t0215/`; the Japanese of 8.0 and 11.0, same ID). It gives no unit of a tab position.
  - The tabs are expanded before the areas are told: Upgrading to Visual COBOL for Visual Studio 10.0, p. 15 (GUID-66D06BD6), where a tab of the IDE can put code into columns 1 to 7.
  - The columns of fixed and variable format are bytes: FLAGEUC, message 1092 (`HRCDRHCDIRCH`), and `HRLHLHINTR01U999` ([euc-halfwidth-kana-columns](#euc-halfwidth-kana-columns)).
  - So a tab position is a column of the line, a byte. Counting characters instead would put the stops on another scale than the columns which they divide into areas.
- **IBM.** No page tells how a tab in the source is read: Enterprise COBOL 6.4 (SC27-8713-03, SC27-8714-03) and COBOL for Linux on x86 1.2 (SC28-3117-01, SC28-3118-01) have "horizontal tabulation" only in tables of code pages. The tab length and tab stops of the project (those of Koopa) count in IBM's columns, "a byte position" (SC27-8713-03, p. 809).
- **GnuCOBOL, measured** (cobc 3.2, MSYS2 ucrt64, `-std=default`, `mf` and `ibm` alike): a fixed-format line `DISPLAY` with a literal, 40 spaces, a tab and `"B"`. Counted in characters the tab would stop at 64 and `"B"` would be shown; in bytes it stops at 72 and `"B"` is in columns 73 to 75.

| Literal | Encoding | Bytes before the tab | Characters before the tab | cobc 3.2 |
| --- | --- | --- | --- | --- |
| `"あ"` | UTF-8 | 64 | 62 | `"B"` ignored |
| `"ああ"` | Shift_JIS | 65 | 63 | `"B"` ignored |
| `"a"` | ASCII | 62 | 62 | shows `aB` |

- **Searched without a result.**
  - Local `reference/micro-focus/`, "tab stop", "tab position" and "tab character" in Server Express 4.0 SP2, Object COBOL 4.1, Net Express 5.1 WS1 and Visual COBOL 11.0 and 12.0 in English: only line sequential files (the T run-time switch, `fhdire.htm`), the editor (`utedit.htm`), the RM/COBOL migration note to convert tabs to spaces (`cgrmci.htm`) and CSQL-I-049 (COBSQL supports only `SOURCETABSTOP"8"`). Nothing on a tab after a DBCS character.
  - The older manuals do not have the directive (Net Express 3.0 to 4.0, Server Express 2.0 and 4.0 SP2, Object COBOL 4.1).
- **What Cobaltite does.** `tokens::with_tab_stops` (crates/cobaltite-core) counts the stops in the columns of each character which it is given; `SourceCharacters` (crates/cobaltite-cobol) gives bytes of `--encoding`. IBM and GC have their tabs from the project, counted in bytes by `ProgramArea`. Tests: `tab_stops_count_bytes_of_the_encoding` (apps/cobaltite-cli/tests/input.rs), `tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce` (crates/cobaltite-core).

<a id="tsql"></a>

## T-SQL: the procedures which COBOL calls through OpenESQL

Researched on 2026-12-22 for [The interpreter of T-SQL](input.md#the-interpreter-of-t-sql) (ledger T0068). Nothing is built yet. An OpenESQL program reaches T-SQL only through `CALL` or `EXECSP` of a stored procedure, alone or as the query of a cursor. What comes back is output parameters, a return status, result sets and messages. An interpreter would run the bodies of those procedures and send their statements of SQL to the database or to the answers, as the PL/SQL interpreter does. It would be for SQL Server 2017, 2019, 2022 and 2025: the versions of the Transact-SQL reference on Microsoft Learn, and the versions OpenESQL of Visual COBOL 12.0 was tested with.

- **What OpenESQL calls** (Visual COBOL 12.0, `reference/micro-focus/visual-cobol-12.0-en/`):
  - `CALL`, format 1: `[FOR :host_integer] [:result_hvar =] CALL stored_procedure_name [(parameter, ...)]`. A parameter is a literal, a DECLARE CURSOR ("only with Oracle 8 or later") or `[keyword =] :param_hvar [IN | INPUT | INOUT | OUT | OUTPUT]`, and INPUT is "(default)". `result_hvar` is "A host variable to receive the procedure or function result" (iaq1742951816041).
  - `CALL`, format 2, `CALL function_name (parm_list) INTO :result_hvar`, is for "A *ProCOBOL database function" (iaq1742951816041), not for SQL Server.
  - `EXECSP` "is an alternative to the CALL statement and provides backward compatibility with the Rocket Software Embedded SQL Toolkit for Microsoft SQL Server". Its parameters are literals or `[keyword =] :param_hvar [OUT | OUTPUT]`, and `WITH RECOMPILE` "Is ignored and has no effect" (gmc1742952483983).
  - "If a stored procedure returns one or more result sets, you must first declare it using the DECLARE CURSOR statement", then OPEN and FETCH. After SQLCODE 100, `GET NEXT RESULT SET` "makes the next result set available", and "If additional result sets are not available, GET NEXT RESULT SET returns an SQLCODE of 100 and sets SQLSTATE to 02000" (qez1742952484255). That it gives 0 when there is another result set is implied: neither the page nor its example states it (yiw1742952217328, qez1742952484255). DECLARE CURSOR takes "A valid stored procedure call which returns a result set" (vrs1742952484075).
  - Arrays: "The stored procedure "sees" one call for each "row" of parameters" (yiw1742952217328).
  - "stored procedure calls are much less portable between data sources than other OpenESQL statements" (yiw1742952217328). Net Express 3.0 (dbesql.htm, 7.12, 1998) has the same list with "Return a result", and "Currently OpenESQL supports only a single result set".
  - "For this release, OpenESQL was tested with: ... SQL Server 2017, 2019, 2022, and 2025" (txg1742951277566).
  - SQL CLR stored procedures written in COBOL (SPDISPLAY, SQLCLRTRANS and the other pages under yiw1742952217328) run inside SQL Server under .NET. They are not T-SQL and are out of scope.
- **What SQL Server gives back** (Microsoft Learn, fetched on 2026-12-22 into `reference/microsoft/sql-server-tsql/`, see its `sources.tsv`; the page ID is the name of the page in the URL):
  - "SQL Server stored procedures have four mechanisms used to return data": a result set for each SELECT, output parameters, a cursor output parameter, and "an integer return code". "Output parameters and return codes are the last items returned to the client by SQL Server; they are not returned to the application until SQLMoreResults returns SQL_NO_DATA." "any Transact-SQL stored procedure that contains an output cursor parameter cannot be called by ODBC applications" (processing-stored-procedure-results, SQL Server Native Client, monikers 2017 and 2019).
  - RETURN: "Stored procedures can return an integer value to a calling procedure or an application". "If a procedure tries to return a null value (for example, using RETURN @status when @status is NULL), a warning message is generated and a value of 0 is returned" (return-transact-sql). No page gives the SQLSTATE or SQLCODE which this warning brings to an OpenESQL program, so the interpreter refuses it (see the refusals below).
  - Messages: "PRINT statements cause the SQL statement execution to return SQL_SUCCESS_WITH_INFO, and a subsequent call to SQLGetDiagRec returns a SQLState of 01000. A RAISERROR with a severity of ten or lower behaves the same as PRINT. A RAISERROR with a severity of 11 or higher causes the execute to return SQL_ERROR, and a subsequent call to SQLGetDiagRec returns SQLState 42000." (processing-statements-that-generate-messages, SQL Server Native Client). With the SQLSTATE page of OpenESQL (fne1742952527671), PRINT is then SQLCODE 1 and RAISERROR of severity 11 or more SQLCODE -10000.
  - THROW: "When THROW is used to initiate the exception, the severity is always set to 16"; its number is from 50,000 to 2,147,483,647 (throw-transact-sql). RAISERROR with a text raises error 50000, and "Severity levels from 20 through 25 are considered fatal. If a fatal severity level is encountered, the client connection is terminated" (raiserror-transact-sql).
  - TRY...CATCH "catches all execution errors that have a severity higher than 10 that don't close the database connection", but not compile errors and name resolution errors at its own level. "Errors trapped by a CATCH block aren't returned to the calling application." ERROR_NUMBER, ERROR_SEVERITY, ERROR_STATE, ERROR_PROCEDURE, ERROR_LINE and ERROR_MESSAGE give the error (try-catch-transact-sql).
  - For an error of a statement which the database ran, the driver gives the number (SQL_DIAG_NATIVE) and SQL_DIAG_SS_SEVERITY, SQL_DIAG_SS_MSGSTATE, SQL_DIAG_SS_PROCNAME and SQL_DIAG_SS_LINE (sqlgetdiagfield of SQL Server Native Client): what ERROR_* returns.
  - Inference for 2022 and 2025: the pages above on output parameters coming last, PRINT (01000), RAISERROR (42000) and the diagnostic fields are pages of SQL Server Native Client, with the monikers 2017 and 2019 only. No page found states these rules for 2022 and 2025, which OpenESQL was also tested with (txg1742951277566); that they hold there is an inference.
  - "A local temporary table created in a stored procedure is dropped automatically when the stored procedure is finished. The table can be referenced by any nested stored procedures executed by the stored procedure that created the table. The table can't be referenced by the process that called the stored procedure that created the table." (create-table-transact-sql).
  - `SELECT @v = ...`: "If the SELECT statement returns more than one value, the variable gets the last value that the query returns. If the SELECT statement returns no rows, the variable keeps its current value." (select-local-variable-transact-sql).
  - EXECUTE: "Exceeding the maximum of 32 nesting levels causes the complete calling chain to fail"; "A parameter isn't part of a transaction"; DEFAULT gives the default of the parameter, and an error if it has none (execute-transact-sql).
- **Versions.**
  - The pages of the Transact-SQL reference on Learn have the monikers sql-server-2017, sql-server-ver15 (2019), sql-server-ver16 (2022) and sql-server-ver17 (2025), and an "Applies to" line where an element is newer.
  - "To access the online documentation for SQL Server 2005 - 2014, see SQL Server previous versions documentation", and "SQL Server 2014 (12.x) Transact-SQL content is only available offline" (previous-versions-sql-server). None of the pages read has a moniker of SQL Server 2016.
  - What came with each version, from the "What's new" page of the version:

| Version (`kind`) | Learn moniker | Language added, as the page lists it |
| --- | --- | --- |
| 2017 (`"sqlserver:2017"`) | sql-server-2017 | CONCAT_WS, TRANSLATE, TRIM, WITHIN GROUP of STRING_AGG; graph tables and MATCH |
| 2019 (`"sqlserver:2019"`) | sql-server-ver15 | APPROX_COUNT_DISTINCT; UTF-8 collations; scalar UDF inlining (no change of results) |
| 2022 (`"sqlserver:2022"`) | sql-server-ver16 | WINDOW clause, IS [NOT] DISTINCT FROM, DATE_BUCKET, GENERATE_SERIES, IGNORE/RESPECT NULLS of FIRST_VALUE and LAST_VALUE, ISJSON, JSON_PATH_EXISTS, JSON_OBJECT, JSON_ARRAY, APPROX_PERCENTILE_CONT and _DISC, GREATEST, LEAST, DATETRUNC, LEFT_SHIFT, RIGHT_SHIFT, BIT_COUNT, GET_BIT, SET_BIT; new arguments of older functions: `enable_ordinal` of STRING_SPLIT, the characters of LTRIM and RTRIM, LEADING, TRAILING and BOTH of TRIM |
| 2025 (`"sqlserver:2025"`) | sql-server-ver17 | REGEXP_LIKE, _REPLACE, _SUBSTR, _INSTR, _COUNT, _MATCHES, _SPLIT_TO_TABLE; JSON_OBJECTAGG, JSON_ARRAYAGG, the json type; SUBSTRING without length; bigint of DATEADD; UNISTR, PRODUCT, CURRENT_DATE, EDIT_DISTANCE, EDIT_DISTANCE_SIMILARITY, JARO_WINKLER_DISTANCE and _SIMILARITY, BASE64_ENCODE and _DECODE, `\|\|`; vector type and functions |

The page of 2022 lists STRING_SPLIT, LTRIM, RTRIM and TRIM among what is new, but the functions are older (TRIM is in the 2017 row). Their reference pages mark only the new arguments "SQL Server 2022 (16.x) and later" (string-split-transact-sql, ltrim-transact-sql, rtrim-transact-sql, trim-transact-sql, fetched on 2026-12-22). A version gate refuses these arguments, not the functions.

- **How it fits the design** (proposal, as [input.md](input.md#the-interpreter-of-t-sql) says):
  - A crate of its own, `crates/cobaltite-tsql`, after the Transact-SQL reference and the errors of SQL Server; not a mode of `cobaltite-plsql`. It shares the frame of embedded SQL: host variables, the SQLCA, the answers.
  - `[database] tsql = "database" | "interpreter" | "mock"`, as `plsql` is: the key that [A database through ODBC](input.md#a-database-through-odbc) leaves to be named. `"interpreter"` needs `kind = "sqlserver:V"` with V one of 2017, 2019, 2022 and 2025; another V, or none, is refused with the list.
  - Where the bodies come from: `CREATE PROCEDURE` which the program runs with `EXEC SQL`, kept in the session, as for PL/SQL; and files of T-SQL named in the description (a new key, `[database] procedures`). A `CALL` of a procedure which neither gives goes to the database with `connect` and is refused without it.
  - Statements of SQL in a body (SELECT, INSERT, UPDATE, DELETE, MERGE, CREATE TABLE #t, transactions) go to the database with `connect`, and to the answers without it, with the local variables as parameters. There is no SQL engine of our own.
  - The interpreter keeps the rules of the pages above: the return status (RETURN of NULL is refused, below), output parameters only after the last result set, the result sets of SELECT in order, PRINT and RAISERROR as diagnostics with their SQLSTATE, TRY...CATCH by severity, `SELECT @v` keeps the last row, temporary tables dropped when their procedure ends, 32 levels.
  - It also gives the indexer the flow and data of the procedures after the COBOL program (priority 1), with a database or without one.
- **Tests to pin each conclusion** (names to be chosen by the tasks; each names its page):
  - `:RC = CALL P(:A IN, :B OUT)` puts the return status into RC and the output into B (iaq1742951816041, return-transact-sql).
  - `EXECSP P :A, :B OUT` does the same; `WITH RECOMPILE` changes nothing (gmc1742952483983).
  - `RETURN` of NULL is refused, and the message names return-transact-sql and the missing SQLSTATE.
  - Two SELECTs in a procedure under `DECLARE C CURSOR FOR CALL P`: FETCH to 100, `GET NEXT RESULT SET` 0 (implied, see above), then 100 and `02000` (yiw1742952217328, qez1742952484255).
  - PRINT and RAISERROR of severity 10: SQLSTATE 01000, SQLCODE 1; RAISERROR of severity 16: 42000, SQLCODE -10000, error 50000 (processing-statements-that-generate-messages, fne1742952527671, raiserror-transact-sql).
  - An error inside BEGIN TRY goes to the CATCH block with ERROR_NUMBER and ERROR_MESSAGE; a CATCH which does not raise again gives the program SQLCODE 0 (try-catch-transact-sql).
  - `SELECT @v = col` over several rows keeps the last, over none keeps the old value (select-local-variable-transact-sql).
  - A `#t` made in a procedure is gone after it returns, and a nested procedure sees it (create-table-transact-sql).
  - A 33rd nested EXECUTE fails (execute-transact-sql).
  - A function of 2022 under `"sqlserver:2019"`, and one of 2025 under `"sqlserver:2022"`, are refused, and so is `enable_ordinal` of STRING_SPLIT under `"sqlserver:2019"`, while STRING_SPLIT without it runs (what's new pages, string-split-transact-sql).
  - `kind = "sqlserver"` without a version, or `"sqlserver:2016"`, with `tsql = "interpreter"` is refused with the list of versions (previous-versions-sql-server, txg1742951277566).
  - The same programs with `tsql = "database"` against SQL Server and with the interpreter give the same SQLCA, host variables and result sets.
- **Refused from the start, with the reason:**
  - RETURN of NULL: SQL Server gives 0 with a warning (return-transact-sql), but no page gives the SQLSTATE or SQLCODE which the warning brings to the program, nor whether OpenESQL reports it at all.
  - A cursor output parameter: "cannot be called by ODBC applications" (processing-stored-procedure-results).
  - Output host variables of a procedure called through `DECLARE CURSOR`: SQL Server sends them only after the last result set, and no OpenESQL page says when it moves them into the host variables (the SQL CLR note of yiw1742952217328 is about SQL CLR only).
  - SQLSTATE after THROW, and after an error which the interpreter raises itself (division by zero, conversion): no page gives the SQLSTATE that the driver gives for them. The SQLCODE is -10000, as the severity is above 10, so the class is neither 01 nor IM (fne1742952527671). The SQLSTATE of PRINT and RAISERROR is known (above).
  - `SQLERRMC` and `MFSQLMESSAGETEXT` after an error which the interpreter raises without a database: the text starts with what the driver puts in front of it, and only examples show that.
  - RAISERROR of severity 20 to 25: it closes the connection.
  - Comparing and ordering texts without a database, except in a binary collation: the result depends on the collation of the database, and the interpreter has none of its own.
  - Table variables, T-SQL cursors (DECLARE CURSOR inside a body), dynamic SQL (EXEC of a string, sp_executesql) without a database, and SQL CLR procedures: for later units, refused until then.
  - CALL format 2 (`INTO`): a Pro*COBOL function, not SQL Server (iaq1742951816041).
- **Searched without a result.**
  - The Visual COBOL 12.0 pages of stored procedures, CALL, EXECSP, DECLARE CURSOR, GET NEXT RESULT SET, the SQLCA, and SQLSTATE and SQLCODE Values: none says when the output parameters of a cursor CALL reach the host variables, nor what OpenESQL puts into SQLERRD(3) after CALL.
  - Microsoft Learn: a table from the numbers of errors of SQL Server to the SQLSTATE of ODBC Driver 17 or 18 for SQL Server was not found. The page of messages is a SQL Server Native Client page (monikers 2017 and 2019 only), and Native Client is removed from SQL Server 2022 on ("What's new in SQL Server 2022", Platform). No page of the ODBC Driver for SQL Server says that it gives other SQLSTATEs.
  - The archived T-SQL reference of SQL Server 2014 and before: only offline (previous-versions-sql-server). It was not downloaded, as Visual COBOL 12.0 was not tested with those versions.
  - Programs: no OpenESQL program with `EXECSP`, `BEGIN TRY` or `RAISERROR` in the corpora of this repository (`grep` of `*.cbl`, `*.cob`, `*.sql` and `*.toml`, 2026-12-22). Which elements programs really use is therefore not measured. The scope above follows the brief and the pages.

<a id="micro-focus-include-column"></a>

## Micro Focus: the column of ++INCLUDE

**Searched on 2026-12-22.** The Language References put `++INCLUDE` in column 8; the pages of the directive `PANVALET` put it in area A or B. Cobaltite takes column 8, the syntax rule of the statement, and refuses `++INCLUDE` in another column, of a comment line or first on a line of program text. Conclusion: [compatibility.md](compatibility.md), `LIBRARIAN` and `PANVALET`.

- Column 8, "must be in upper case": The ++INCLUDE Statement, HRLHLHCOMP0I of Enterprise Developer 2.1 (English) and Visual COBOL 11.0 (Japanese); `lrcomp` of Object COBOL 4.1, Net Express 3.0 and 4.0, and Mainframe Express 2.5 SP1.
- Area A or B: PANVALET, HRCDRHCDIR93 of Visual COBOL 11.0 (Japanese); `cyadir` of Object COBOL 4.1.
- Visual COBOL 12.0 (English), the latest, keeps the conflict: The ++INCLUDE Statement, HETE0En8QamYlmViTKEfDA, "must begin in column 8"; PANVALET, J4cMXaAKOg3eOwXUuYa1dg, "starting in Area A or Area B". Server Express 4.0 SP2 (Japanese) splits the same way: `classic/lrcomp.htm` 18.4.2 column 8, `cyadir.htm` PANVALET area A or B.
- `-INC` is the same on both kinds of page: column 1 (E9Gub0QV2IfurLXDqffFSw; LIBRARIAN, aDdDKFRpe93Kz7gBpzY9Rg). PANVALET-INCLUDES-IN-COMMENTS (V0IyTIgAqQoj6LDYUYb8ZQ) names no column.
- No page of any version in `reference/micro-focus/` takes one side against the other. The "Area A or Area B" wording is only on the PANVALET directive pages (Object COBOL 4.1, Server Express 1.0 to 2.2 SP1, Visual COBOL 12.0), never in a Language Reference. So `++INCLUDE` in another column, of a comment line or first on a line of program text, is refused with both page IDs.
- With `PANVALET"1"`, which ignores the statement "that is, no error message is generated" (J4cMXaAKOg3eOwXUuYa1dg), a comment line in another column stays silent, as either reading ends as nothing; in program text it is still refused, as the parse stops at it.
- Free format: neither page says where `++INCLUDE` stands there (column 8 and area A or B are terms of fixed format), so it is refused in free format in any column.
- Searched without a result (2026-12-22): the Enterprise Developer 12.0 pages "About Panvalet" and "About Librarian" (Mainframe Access installation, no column rule); the Wayback Machine, whose CDX API and capture of the Visual COBOL 6.0 page HRCDRHCDIR93 answered 503.

**TRUNCINC only before the first line.** `TRUNCINC` is "$SET: Initial", and Cobaltite refuses it, and `NOTRUNCINC`, in a later `$SET`.

- Visual COBOL 12.0, TRUNCINC, BRiMJM_KwBhc0QKOTiep9A: "$SET: Initial", a value from 8 to 255, default `TRUNCINC"10"`.
- Visual COBOL 12.0, Key to Compiler Directives, lEF4ca4sYyeWktZC6C4gow: "Initial" means "only allowed on a $SET statement before the first line of COBOL code".
- Visual COBOL 11.0 (Japanese), HRCDRHCDIRCC: "$SET： 最初の行", the translation of Initial. Server Express 4.0 SP2 has no TRUNCINC (`TRUNCCOPY` covered the names of `++INCLUDE` there).

<a id="micro-focus-command-line-linkage-with-charsetebcdic"></a>

## Micro Focus: COMMAND-LINE-LINKAGE with CHARSET"EBCDIC"

**Searched on 2026-12-22.** No page tells whether the command line which `COMMAND-LINE-LINKAGE` gives the main program is converted to EBCDIC with `CHARSET"EBCDIC"`. Cobaltite refuses that before the program starts, in `run` and compiled programs; without a parameter the program runs. Conclusion: [compatibility.md](compatibility.md), `CHARSET"EBCDIC"`.

- COMMAND-LINE-LINKAGE, GUID-5C6BEF2F of Visual COBOL 11.0 (Japanese): the parameter (a length and the text), nothing on EBCDIC or CHARSET.
- The tunable `command_line_linkage`, HRRTRHRTCF05 of Visual COBOL 3.0 to 11.0 and Enterprise Developer 5.0 to 11.0 (Japanese, all in `reference/micro-focus/`): nothing on EBCDIC.
- CHARSET, HRCDRHCDIR1T of Visual COBOL 11.0: only that library routines which take or give alphanumeric data do not work with EBCDIC, as that data has to be ASCII; nothing on the command line.
- 8.11 of the Programmer's Guide to Writing Programs of Server Express 2.0 (`prnals`): converted for DISPLAY, ACCEPT and names given to the system; the command line is not named.
- `ACCEPT … FROM COMMAND-LINE` is refused with `CHARSET"EBCDIC"` too (an extension of `ACCEPT`, which 8.11.2 says is not supported with EBCDIC data).

<a id="variable-format-column-250"></a>

## The end of a line of variable format; IBM literals with multibyte characters

Researched on 2026-12-22 (ledger T0177). The program text of variable format ends at column 250, counted in bytes as the other columns ([utf8-source-columns](#utf8-source-columns)). GnuCOBOL ignores the text after it; Micro Focus gives only the limit, so text after it is refused there; IBM has no variable format. Separately, IBM lets no literal with multibyte characters be continued.

- **Micro Focus: the limit, nothing more.**
  - "The only difference from fixed format is that the B area has no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters" (Enterprise Developer 2.1, `HRLHLHINTR01U999`; the same in the Japanese copies of Enterprise Developer 2.1 to 11.0; Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`, 12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`).
  - No page found tells what the compiler does with text after column 250: cut, error or read on.
- **IBM: no variable format.** Its reference format is fixed (area B to column 72) or extended (area B to column 252), chosen by `SRCFORMAT` (COBOL for Linux on x86 1.2, SC28-3117-01, p. 45). Cobaltite's VARIABLE is the format of Micro Focus; the extended format is not supported, so text after column 250 is refused in the dialect IBM.
- **IBM: continued literals.** "The following items cannot be continued: Multibyte user-defined words; DBCS literals; Alphanumeric literals containing multibyte characters; National literals containing multibyte characters", while literals in hexadecimal notation may be (SC28-3117-01, p. 48; national literals also p. 35). Enterprise COBOL 6.4 says the same of DBCS characters (SC27-8713-03, p. 58).
- **Micro Focus: continued DBCS literals.** An N literal "can not be split over two lines" (`HRLHLHDBCS01S012`), a DBCS literal "cannot be continued across lines" (`HRLHLHDBCS01S013`; Enterprise Developer 2.1; Japanese pages of Visual COBOL 3.0 to 11.0 the same: 「N 定数を複数行にわたって続けることはできない」, 「複数行にわたって DBCS 定数を記述することはできない」). A mixed literal may be continued: "A mixed literal cannot be continued across lines. This restriction has been removed" (`HRLHLHDBCS01S015`). Refused accordingly; a blank line between does not end a literal (IBM: "A blank line can be anywhere in a program", SC28-3117-01, p. 51).
- **GnuCOBOL, measured** (cobc 3.2.0, MSYS2 ucrt64; `-fformat=variable`; sources in UTF-8 unless noted):

| Case | cobc 3.2 |
| --- | --- |
| `DISPLAY 'A'` and `'B'` in columns 248 to 250 (a line of 250 bytes) | shows `AB` |
| the same with `'B'` in columns 251 to 253 | shows `A`: ignored; the same with `-std=mf` and `-std=ibm` |
| `'B'` in columns 249 to 251 | "continuation character expected": the literal ends open at 250 |
| `X` in column 250 | "'X' cannot be used here": column 250 is program text |
| あ in bytes 250 to 252 | "... is not defined" for the byte X'E3': the first byte stays |
| a literal to column 249, é in bytes 250 and 251, continued with `'YZ'` | compiles; output ends `c3 59 5a` (also `-std=mf`, `ibm`) |
| the same in Shift_JIS with あ (X'82A0') | compiles; output ends `82 59 5a` |
| a comment line (`*` in column 7) with text after column 250 | compiles |

- **Decision**: GC ignores the text after column 250, as cobc does; MF, IBM and the other dialects refuse non-blank text there in lines which are not comment lines; a character across column 250 is refused for all, for GC because cobc keeps broken bytes. Pro\*COBOL keeps its own message (IRECLEN). In the dialect IBM a continuation line which goes on with a literal holding a character of more than one byte in the encoding is refused.
- **Searched without a result** (2026-12-22):
  - Local `reference/micro-focus/` (Enterprise Developer 2.1 to 12.0, Visual COBOL 2.0 to 12.0, English and Japanese): "250 single-byte", 「最長 250」: only `HRLHLHINTR01U999` and `HRLHLHINTR01U008`; "too long", "exceed": only messages of COBSQL (CSQL-F-046, command line), OpenESQL (COBDB0101, COBDB0119) and a sample program, none on source lines.
- **Tests**: `variable_format_ends_at_column_250`, `ibm_literals_with_multibyte_characters_are_not_continued`, `characters_of_unknown_bytes_in_variable_format`, `utf8_characters_across_an_area_are_refused` (apps/cobaltite-cli/tests/input.rs).


<a id="cobsql-comp-items"></a>

## Micro Focus COBSQL: COMP, COMP-4 and BINARY items with Oracle

**Searched on 2026-12-22 (ledger T0185).** No page describes the conversion of binary items to COMP-5 exactly enough to implement it: the pages disagree on which items, which sections and which program converts them. All of them limit it to USAGE COMP, COMP-4 and BINARY, so the refusal of COBSQL programs can be narrowed to programs with such items. Conclusion: [compatibility.md](compatibility.md#cobsql-comp-items).

- **Read, local `reference/`** (all already there, nothing downloaded):
  - MAKESYN, fcx1742952535182 (Enterprise Developer 11.0 and 12.0, English), and HRDBRHCSQL09 (Visual COBOL 3.0, English): with MAKESYN COMP and COMP-4 of a Declare Section, without MAKESYN and NOMAKESYN "all variables in Working-Storage defined as COMP or COMP-4" become COMP-5; "Default: None".
  - KEEPCOMP, vue1742952535100 (Enterprise Developer 11.0) and GUID-180AA399 (Visual COBOL 3.0): "Maintains all COMP variables as COMP when the Oracle Pro*COBOL COMP5=yes directive is specified"; overrides MAKESYN.
  - Migration and Development, wsr1742952511382 (Visual COBOL 12.0): with DECLARE_SECTION=NO "Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5"; DECLARE_SECTION=YES, MODE=ANSI, or COMP5=NO with MAKESYN limit it to the Declare Section; NOMAKESYN gives COMP host variables "incompatible with the native byte order expected by Oracle" on x86.
  - Oracle Considerations, znh1742952511316 (Visual COBOL 12.0): BINARY host variables are treated as COMP and "converted to COMP-5 when the Pro*Cobol comp5=yes option is used".
  - PREPROCESS(cobsql), qfm1742952511753 (Enterprise Developer 12.0): only examples with `comp5=yes` between END-C and ENDP; no sentence on which COMP5 value COBSQL passes.
  - Server Express 4.0 SP2 `dbcsql.htm` (and `classic/dbcsql.htm`): MAKESYN "Converts all COMP host variables to COMP-5 host variables. If neither MAKESYN nor NOMAKESYN is set (the default), all variables (not just host variables) defined as COMP or COMP-4 are converted to COMP-5", with "Default: NOMAKESYN" on the same page; sqlca.cob, oraca.cob and sqlda.cob have COMP items, and with comp5=yes MAKESYN converts the SQLCA; the troubleshooting entry "COMP/COMP-5 Conflicts" only says to check the vendor's documentation.
  - Net Express 3.0 to 5.0 and Server Express 2.0 and 5.1 `dbcsql.htm`: "if MAKESYN is not set, … all variables (not just host variables) are converted from COMP to COMP-5", no section named.
  - Object COBOL 4.1 `fhorac.htm` (Oracle 7): "If the original source has host variables defined as COMP, the Pro*Cobol option of comp5=no should be used. If comp5=yes is used when host variables are defined as COMP, COBSQL cannot process the program correctly." Later manuals say the opposite, and they win.
  - Pro\*COBOL Getting Started for Windows 10.2 (A96113-04, 2-2): COMP-5=yes converts "All COMP data items (if they are potential host variables)"; COMP-5=no "ignores COMP-5 host variables", and "Precompiled files generally do not run on Intel platforms"; workaround `MAKESYN "COMP-5" = "COMP"`.
  - Pro\*COBOL Developer's Guide 26ai (G44201-03), F.1: with COBSQL "The MAKEYSYN directive is provided automatically"; F.1.2: "MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)", hence `MAKESYN "COMP-5" = "COMP"`.
- **What none of them says:** whether the conversion covers the Linkage, File and Local-Storage Sections and copybooks which Pro\*COBOL does not open; whether COBSQL or Pro\*COBOL converts; which COMP5 value COBSQL passes when none is given; which of the two defaults of the Server Express 4.0 SP2 page holds. No page converts COMP-5, COMP-X or any other usage.
- **Searched without a result:** `comp5=yes` in all of `reference/micro-focus/` (Enterprise Developer 2.1 to 12.0, Net Express 3.0 to 5.1, Object COBOL 4.1, Server Express 2.0): only the pages above and their copies. The amc.rocketsoftware.co.jp mirror was not needed, as `reference/` already has the Server Express 4.0 SP2 pages.

<a id="mf-dollar-column"></a>

## Micro Focus: the column of the `$` of a directive line

**Searched on 2026-12-22 (ledger T0182).** Every Micro Focus page found puts the `$` of `$SET`, `$IF`, `$ELSE`, `$END` and `$DISPLAY` in column 7 in fixed (and variable) format and in column 1 in free format; none says what the compiler does with a `$` elsewhere. Cobaltite refuses such a line for MF; for GC it reads it in fixed and variable format, as cobc 3.2 does. An indented line of free format stays no directive, as in the tests of Koopa (`-[ $display ...]` in its free `Directives.stage`) and for the `$` lines of PL/SQL in a block of `EXEC SQL`, and outside such a block it is refused for every dialect. Conclusion: [input.md](input.md#directives-of-micro-focus).

- `$SET`: "the $ character must be in column 7" (HHBUCHCOMP08, Visual COBOL 8.0 and 11.0 and Enterprise Developer 2.3 in Japanese); "place the $SET statement in column 7 on the first line of the program" for fixed format (COBSQL, vpw1742952351254 of Visual COBOL 12.0).
- Conditional compilation: "a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source" (HRLHLHCOMP0J of Enterprise Developer 2.1; dWJcfTu5q8~Ds0KaT3rEyw of Visual COBOL 11.0; AKAY0qIL~GWOgN13Eu~kiQ of Visual COBOL 12.0; `lhcomp0j` of Net Express 5.1 WP1 and Server Express 5.1 WP2; `lrcomp` of Net Express 3.0 and of Object COBOL 4.1, the latter with IF, ELSE and END only).
- Free format: column 1 is the indicator area, and `$` there marks a "special line (for example, directive, conditional compilation)" (Free Format, qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0). An indented `$` is in no list.
- Variable format: the areas of fixed format (OBGYGeKWSP4ZyaeXvNcpBQ of Visual COBOL 12.0).
- Silent: `cyadir` of Object COBOL 4.1 (directives in `$SET` "must not exceed column 72", nothing on the `$`); SOURCETABSTOP (HRCDRHCDIRCE), which only expands tabs, so a tab before the `$` gives column 9 with the default 8.
- GnuCOBOL, cobc 3.2 measured with `-std=default` and `-std=mf`: `$SET`, `$IF`/`$ELSE`/`$END` and `$DISPLAY` with the `$` in column 8 or 12, after a tab, and indented in free format are all taken and done (`$SET CONSTANT` in column 12 made `$IF ... DEFINED` hold; `$DISPLAY` printed its text); a `$DISPLAY` after other text on the line is "invalid symbol '$'".
- Inside a block of `EXEC SQL` an indented `$` line is not refused, whatever the precompiler: for Micro Focus a free-format line without `*`, `/`, `D` or `$` in column 1 is a "normal source line" (qEqyn_rdUHZxTI1S~ofKyA), so it is text of the statement for the SQL preprocessor; cobc 3.2 compiles no `EXEC SQL` (a syntax error, measured; it also calls the `$IF` of PL/SQL there an "invalid IF directive"), so a precompiler of GnuCOBOL takes the block first. Reading indented directives of GC outside such blocks is open (todo.md).
- Found on the way: a `$IF` after a sequence number in columns 1 to 6 did not open a branch, so both branches were compiled; and a tab padded to its stop before a directive left the end of the line to be read again as program text. Both are fixed, tests in `mf_dollar_column`.

<a id="mf-comp5-value-storage"></a>

## Micro Focus: VALUE above the picture on COMP-5 and COMP-X

**Searched on 2026-12-22 (ledger T0191, T0192).** A VALUE on COMP-5 and COMP-X is limited by the storage, not the picture: `PIC 9(4) COMP-5 VALUE H"8AE9"` is 35561. COMP, BINARY, COMP-3 and DISPLAY keep the picture limit. Conclusion: [semantic-rules.md](semantic-rules.md) (`comp-5 = "wraps"`).

- `reference/micro-focus/enterprise-developer-2.1-en/` and `enterprise-developer-11.0-ja/`: HRLHLHCLANU943 (the storage limits COMP-5 and COMP-X, "not affected by the TRUNC, COMP, and ALIGN Compiler directives"; an H value is a number laid out in machine order), HRLHLHCLANU014F002 (H"nn" numeric literals), HRLHLHPDF40R (VALUE within "the range of values indicated by the PICTURE clause or the USAGE clause", no truncation of non-zero digits).
- `visual-cobol-11.0-en/`: x8Z6XLzodKj7q_Fs5M9XZQ (VALUE clause, same rule). oeQ~lmEDunT01ly3h64sHA (format rules of another dialect) and tGuHT1MntqOzDg9S7O22DA (Report Section VALUE) say only "PICTURE clause"; NwOth74Esi1T1AIdlMUCvg is the ACUCOBOL USAGE page, not MF native.
- `visual-cobol-11.0-ja/`: HRCDRHCDIR73 (TRUNC names only COMP, BINARY and COMP-4) and HRCDRHCDIR20 (COMP-5"2").
- Examples with a VALUE above the 9s on COMP-X: `server-express-4.0-sp2/uiadis.htm` (`pic 9(2) comp-x value 126`), `uisckb.htm` (`pic 99 comp-x value 255`), the same in `object-cobol-4.1/`. No such example in the Visual COBOL or Enterprise Developer folders, and no COMP-5 example with an H VALUE in any folder.
- Compiler messages (`vcedmessages-12.0-en/`, COBCH*.html of VC 3.0–11.0 ja, SE 4.0 SP2 error pages): no message on a VALUE above the picture.

<a id="mf-dbcs-strictness"></a>

## Micro Focus DBCS"3": PIC N VALUE, MOVE to an alphanumeric item, comparisons

**Searched on 2026-12-22 (ledger T0190, T0193).** Under the directive `DBCS` the manuals forbid a quoted literal as the `VALUE` of a DBCS item and a comparison of a DBCS item with an alphanumeric one; both stay refused. On a DBCS item moved to a longer alphanumeric item they contradict each other, except with `NODBSPACE`, where a DBCS space is two single-byte spaces: then it is padded with x"20". Conclusion: [compatibility.md](compatibility.md#national-and-dbcs-items-of-micro-focus).

- `VALUE`: "if the category of the item is DBCS the literal in the VALUE clause must be of category DBCS" (VALUE Clause (DBCS), HRLHLHDBCS0X; Visual COBOL 11.0 en 6Tlwicy59myjFRX_0OWDvA; Mainframe Express 3.0 `lhdbcs0x.htm`).
- Quoted literals: "A nonnumeric literal is of category alphanumeric, not DBCS, regardless of whether it includes DBCS characters" (Mixed Literals, HRLHLHDBCS01S015; Visual COBOL 11.0 en FuJ~ooc9Kph9kw~JYp22Bw; Server Express 4.0 SP2 `lhdbcs01.htm`).
- Quoted NCHAR literals exist only with the directive `NCHAR` (`lhedbc01.htm`, ChaNz~ntN~q7s4oGmJTnsw), and "NCHAR and DBCS are mutually exclusive" (HRCDRHCDIR4J).
- MOVE (DBCS), HRLHLHDBCS16 (Visual COBOL 11.0 en jSj7xr8gYPnWsUpxtWCAAA, 12.0 6UlFPq15~cAD0ZgL729Pbw): items "can be mixed freely", "truncated or padded on the right with DBCS spaces".
- Mixed Data Items, 40QTXoFe5w1Rp8oV1~mJeQ: in an alphanumeric item with DBCS characters "Each space character is represented by the SBCS code for space".
- General MOVE, coCjRdkXPXzYULBDaoBD8g (Visual COBOL 12.0 Dia~MFEhXJ0FD4eLtnMpHQ; Server Express 4.0 SP2 `lhpdfa02.htm`; Object COBOL 4.1 `lrpdfa.htm`): "If either the sending or receiving item is a DBCS (USAGE DISPLAY-1) item, then both must be DBCS items".
- DBSPACE, HRCDRHCDIR2J: with `NODBSPACE` the double-byte space is two ASCII spaces, x"2020"; `DBSPACE` is the default above `MF"7"`. So the first two pages agree with `NODBSPACE` and not with `DBSPACE`.
- Relation conditions: "Each operand must be either a group item or of class DBCS" (HRLHLHDBCS0ZU902, BhBiya9FNlxj9YI324stIA); "Only the figurative constant SPACE(S) can be a DBCS literal" (HRLHLHDBCS01U777). `DBSPACE"MIXED"` only concerns comparisons with `SPACE`.
- The same texts, unchanged: Object COBOL 4.1, Net Express 3.0 to 5.1 WP1, Server Express 1.0 to 5.1 WP2 (also the Japanese 5.0 and 5.1), Mainframe Express 2.5 SP1 and 3.0, Enterprise Developer 2.1, Visual COBOL 3.0 to 11.0 in Japanese, 11.0 and 12.0 in English; Net Express 3.1 `atdbcs.htm` from the Wayback Machine (capture 20210622004630).
- Messages: COBCH0281 "Illegal use of DBCS field" and COBCH0215 (Visual COBOL 12.0 messages) add no rule.
- **Not found:** what fills half a DBCS space (an odd number of bytes), so that stays refused; any knowledge base article or forum thread on this MOVE (web searches of 2026-12-22, amc.rocketsoftware.co.jp, microfocus.com, community); the conversion table of the NCHAR MOVE.

<a id="native-floating-point-default"></a>
## Micro Focus: HOSTARITHMETIC, NATIVE-FLOATING-POINT and its default

**Searched on 2026-12-22 (ledger T0195, T0196).** Both directives are accepted: their pages ask for nothing which `run` does not do. The default of NATIVE-FLOATING-POINT is NONATIVE-FLOATING-POINT; the Japanese pages of Server Express which say otherwise are a slip of the translation.

- HOSTARITHMETIC: HRCDRHCDIR8C of Visual COBOL 8.0 and 11.0 (Japanese) and cyadir of Server Express 4.0 SP2 (Japanese) have the same text: default NOHOSTARITHMETIC, "$SET: 可能" for the whole program, high-order decimal digits cut for DISPLAY, COMP-3 and COMP-6 targets without ON SIZE ERROR, and the four cases left out. The Language Reference leaves the result undefined without ON SIZE ERROR (yaGIFm~isanvDJYFRzN45g of Visual COBOL 11.0) and keeps the target with it (X~izEPBZ_fizqEGvwTzZCw).
  - Since 2026-12-22 (T0211) it sets `run.size-error-decimal`, and the cases it leaves out end the program: see [below](#mf-size-error-without-phrase).
- NATIVE-FLOATING-POINT, its effect: "NATIVE-FLOATING-POINT を設定すると、MAINFRAME_FLOATING_POINT 環境変数の設定に関係なく、IEEE 形式の浮動小数点データ項目が使用されます" (HCOMCMFLTPS002 of Enterprise Developer 11.0); "この環境変数の設定は、NATIVE-FLOATING-POINT 指令によってオーバーライドできます" (HCOMCMFLTPS007); the same in English in chflpt.htm of Server Express 5.1 WrapPack 2.
- Its default, two answers:
  - NONATIVE-FLOATING-POINT: HRCDRHCDIRBD of Visual COBOL 4.0, 6.0, 8.0 and 11.0 and Enterprise Developer 3.0 (Japanese, amc.rocketsoftware.co.jp); Visual COBOL 8.0 in English (`visualcobol_dg4_80_html`).
  - NATIVE-FLOATING-POINT: cyadir of Server Express 4.0 SP2, 5.0 and 5.1 (Japanese, amc).
- The third party which decides: the English originals of the same releases on docs-be.rocketsoftware.com, rhcdirbd.htm of Server Express 5.1 WrapPack 2 (`serverexpress_dg_51wrappack2_html`) and of Net Express 5.1 WrapPack 1 (`netexpress_ug_51wrappack1_html`), both "Default: NONATIVE-FLOATING-POINT". So the Japanese Server Express pages dropped the "NO"; no erratum was found. Found with the search API of docs.rocketsoftware.com ("NATIVE-FLOATING-POINT"), which also lists the page in Enterprise Developer and Visual COBOL 7.0 to 10.0 bundles.
- Not reached: the Wayback Machine ("Temporarily Offline" for the CDX and the availability API); DuckDuckGo and Bing gave no results to a script.
- Saved in `reference/micro-focus/`: `server-express-5.1-wp2/rhcdirbd.htm`, `server-express-5.1-wp2/chflpt.htm`, `net-express-5.1-wp1/rhcdirbd.htm`, `visual-cobol-8.0-en/HRCDRHCDIRBD.html`, `server-express-{5.0,5.1}-ja/cyadir.htm`, `visual-cobol-{4.0,6.0}-ja/HRCDRHCDIRBD.html`, `enterprise-developer-3.0-ja/HRCDRHCDIRBD.html`.

<a id="mf-size-error-without-phrase"></a>
## Micro Focus: the stored value after a size error without ON SIZE ERROR

**Searched on 2026-12-22 (ledger T0209, T0211).** The value is undefined except for HOSTARITHMETIC decimal targets, TRUNC binary targets, and NOTRUNC binary items, COMP-X and COMP-5 within their bytes; the run ends the program in the other cases ([semantic-rules.md](semantic-rules.md#micro-focus)).

- `reference/micro-focus/`: the size error pages of the Language References of Net Express 3.0, 3.1, 4.0 and 5.1 WrapPack 1, Mainframe Express 2.5 SP1 and 3.0, Enterprise Developer 2.1 (English) and 3.0 to 11.0 (Japanese), Visual COBOL 8.0 and 11.0 (Japanese) and 11.0 (English): all say "undefined" (yaGIFm~isanvDJYFRzN45g, HRLHLHPDF60TU902; lrpdf6 10.1.5.2.1 of Net Express 3.0).
- The truncation table (e_tGrNvvqQi1SuyfwFUsHw, HRLHLHCLANU940): Net Express 3.0 to 4.0, Mainframe Express 2.5 SP1 and Enterprise Developer 2.1 to 2.3 (Japanese, HRLHLHCLAN01) give 7 for NOTRUNC "ADD 250"; Net Express 5.0 on, Mainframe Express 3.0, Enterprise Developer 2.1 (English) and 3.0 to 11.0 (Japanese), and Visual COBOL 11.0 give "undefined results". The later manuals win.
- TRUNC: HRCDRHCDIR73 and cyadir of Server Express 4.0 SP2: plain TRUNC cuts to the picture in decimal; with TRUNC"ANSI" an arithmetic statement without ON SIZE ERROR has an unpredictable result.
- COMP-X and COMP-5: gor1gbCfj_mv7KpGDb7mTQ (HRLHLHCLANU943): limited by the storage, the 9s decide the size error only with ON SIZE ERROR or NOT ON SIZE ERROR.
- HOSTARITHMETIC outside DISPLAY, COMP-3 and COMP-6, floating point, `**`, functions and 31 digits: nothing beyond HRCDRHCDIR8C and cyadir of Server Express 4.0 SP2.
- **Not found:** the value after a floating-point overflow (the Language Reference of every version, the messages of Object COBOL 4.1 and Server Express 2.0, cyadir); what the COMP directive does on overflow, which is only "defined (but nonstandard)" (cyadir of Object COBOL 4.1, HRCDRHCDIR1Z of Visual COBOL 11.0).
- Other dialects: Enterprise COBOL 6.4 Language Reference, SIZE ERROR phrases (page 296): "truncation rules apply"; RM/COBOL 12 Language Reference, page 202: "The values of resultant identifiers for which a size error condition exists are undefined"; cobc 3.2 `-std=default` measured on 2026-12-22 (GC-run.toml).
- The web was not needed: the reference folders already hold Visual COBOL 11.0 in English (docs.rocketsoftware.com map OVpiPhSQG8bK1nXYQiBpzg).

<a id="not-on-size-error-alone"></a>
## NOT ON SIZE ERROR without ON SIZE ERROR (2026-12-22, T0220)

Whether NOT ON SIZE ERROR alone leaves the targets unchanged differs by dialect: ISO1985, IBM and GnuCOBOL keep them; Micro Focus (except COMP-5 and COMP-X targets) and RM/COBOL treat it as no phrase. The rule is `run.not-on-size-error-alone`. For IBM, which T0220 first read as truncation, see [below](#not-on-size-error-alone-ibm).

- ANSI X3.23-1985 (FIPS PUB 21-2) 6.4.2, VI-68: "If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the values of the affected resultant identifiers are undefined. ... the NOT ON SIZE ERROR phrase, if specified, is ignored." VI-67: with ON SIZE ERROR "the values of the affected resultant identifiers remain unchanged". IV-37 lists "SIZE ERROR or NOT ON SIZE ERROR phrase" as conditional phrases.
- ISO/IEC FCD 1989:2001 (COBOL 2002 draft), Annex D.1 item 17, p. 824: "If a SIZE ERROR phrase is not specified and a NOT SIZE ERROR phrase is specified, checking for the size error condition is done. Justification: In the previous COBOL standard, the rules ... were not clear. ... Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified and SIZE ERROR was not." 14.8.4 rules 1-2 (p. 407) then keep the targets; rule 3b skips the NOT phrase; FLAG-85 g) (p. 52) flags such statements.
- ISO/IEC 1989:20xx CD 1.2 (2009, COBOL 2014 draft) 14.7.4, pp. 430-431: only "specified" and "not specified" (EC-SIZE); rule 3b and FLAG-85 NOT SIZE are gone. Not needed for the dialects here.
- NIST NC170A MPY-TEST-F2-23 (ANSI reference "V1-67 6.4.2"): MULTIPLY 999999 BY 999999 GIVING 2-digit targets with NOT ON SIZE ERROR alone expects the targets 0 (their value before; truncation gives 01) and the phrase not taken. The same in NC106A, NC171A to NC173A, NC175A to NC177A, NC202A, NC253A: these ten fail with "no-phrase".
- Micro Focus Visual COBOL 11.0 Language Reference: "ON SIZE ERROR Phrase Not Specified" (yaGIFm~isanvDJYFRzN45g): undefined, "the NOT ON SIZE phrase, if specified, is ignored"; "ON SIZE ERROR Phrase Specified" (X~izEPBZ_fizqEGvwTzZCw): "If a size error condition occurs, any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified"; V6~82dbDQqwsEQvtWxh6_A and KzS1vKYA3GXq1GkgcvzoqQ add nothing. The same text in Object COBOL 4.1 lrpdf6.htm 10.1.5.2.1-2 (s026, s027), Net Express 3.0 and Mainframe Express 3.0.
- Micro Focus exception, "COMPUTATIONAL-X and COMPUTATIONAL-5 Formats" (gor1gbCfj_mv7KpGDb7mTQ; lhclan.htm s043 of Server Express 4.0 SP2): "When either clause is present, only arithmetic results falling within this range, that is, not causing a size error, are stored."
- IBM Enterprise COBOL 6.4 Language Reference (SC27-8713-03), SIZE ERROR phrases, pp. 296-297: without ON SIZE ERROR "truncation rules apply"; nothing for NOT alone with a size error. Programming Guide 6.4 p. 34 the same; COBOL for OS/390 & VM 2.2, COBOL/VSE 1.1 and COBOL for Linux x86 1.2 are silent. ILE COBOL (IBM i 7.3, SC09-2539-09) p. 252 has the ANSI wording. This sentence covers statements with no SIZE ERROR phrase: with NOT ON SIZE ERROR alone IBM keeps the targets (NISTIR 5510 2.7.1, [below](#not-on-size-error-alone-ibm)).
- RM/COBOL Language Reference Manual, second edition (version 12), p. 202: undefined, "the NOT SIZE ERROR phrase, if specified, is ignored".
- GnuCOBOL 3.2, measured: MULTIPLY 999999 BY 999999 GIVING T PIC 99 and ADD 999999 TO U PIC 99, each with NOT ON SIZE ERROR alone, keep 00 and skip the phrase; without the phrase 01 and 99. The same with `-std=default`, `cobol85`, `cobol2002`, `cobol2014`, `ibm`, `mf` and `rm`.
- **Searched without more:** the Visual COBOL 11.0 pages of ADD, COMPUTE, DIVIDE, MULTIPLY and SUBTRACT (they link to the phrase pages); the local Visual COBOL 12.0 and Enterprise Developer 12.0 books; cyadir of Server Express 4.0 SP2 (Japanese); the Enterprise COBOL 6.4 Migration Guide; docs.rocketsoftware.com maps kqSEc7PNreRDjTSXypD2pg, nB056o8QN_tlVXpGJ0JQxA and zDdr5T1zcWtSWe2Dz9ygsA (404).

## Micro Focus NCHAR: the SBCS to DBCS table of MOVE

**Searched 2026-12-22 (ledger T0207; earlier T0190).** No manual of any edition has the table of "equivalent double-byte characters" which `MOVE` from an alphanumeric item to an NCHAR item uses (HRLHLHEDBC0Y); only spaces (HRCDRHCDIR4J) and the editing and figurative values (lhedbc01.htm, HRLHLHEDBC0N) are given. So that `MOVE` moves DBCS characters and spaces, and stops the program at any other character of one byte; `NCHAR"2"` is accepted.

- reference/micro-focus/visual-cobol-11.0-ja HRLHLHEDBC01..11, HRCDRHCDIR4J/2J/4S/8A/8V/2B; visual-cobol-12.0-en NCHAR chapter (toc-*.tsv, Q8RXrxa5yNKHQxz9qmk9Ng, NNUmctJq0hwcAD5_DVBjig, WeaAU78zqJdU3YG9caeVuA); net-express-5.1-wp1 and server-express-5.1-wp2 lhedbc01*.htm, lhedbc0n.htm, lhedbc0y.htm; server-express-5.0-ja lhedbc01.htm; object-cobol-4.1 cyadir.htm, prnals.htm; cobol-4.0.5-dgux changes.html; SE 4.0 SP2 cyswit.htm (Z switch: DBCS space → x"2020" on input only): conversion described, no table.
- net-express-5.0-ja PDFs (lrpubb.pdf etc.): pdftotext gives undecoded UTF-16 text, not searchable; the HTML of SE 5.0 ja has the same chapter.
- Wayback: microfocus.com/documentation/net-express/nx31books/atedbc.htm (capture 2025-09-10, text © 1996) and atexam.htm: same chapter, no table. CDX of amc.rocketsoftware.co.jp/manuals/ at 2026-12-22 14:40: "Internet Archive services are temporarily offline". amc.rocketsoftware.co.jp/manuals/ index: HTTP 403. microfocus.com nx31books pages: 404.
- Rocket white papers: amc.rocketsoftware.co.jp/pdf/products/COBOL/whitepaper/visualcobol/white_paper_059.pdf (MFWP05-2012-00MFC, Unicode) and white_paper_074.pdf (MFWPV3-2402-00MFB, UTF-8 Linux): DBCS space depends on the run-time locale; no table.
- Web searches 2026-12-22 (6): "Micro Focus COBOL NCHAR 1バイト文字 対応する 2バイト文字 変換 半角 全角 MOVE PIC N"; "\"NCHAR\" Micro Focus COBOL \"single-byte characters\" \"converted into the equivalent double-byte characters\" table"; "site:amc.rocketsoftware.co.jp NCHAR 全角 半角 変換 MOVE"; "Micro Focus COBOL 日本語 NCHAR\"2\" NCHAR\"1\" 違い 全角空白 PIC N 転記"; "マイクロフォーカス COBOL 英数字項目 から 日本語項目 転記 …"; "マイクロフォーカス COBOL FAQ 技術情報 PIC N 英数字 MOVE 半角カナ 全角 変換 NCHAR"; "community.rocketsoftware.com NCHAR PIC N MOVE PIC X …": only copies of the same MF pages, Fujitsu/Hitachi/IBM manuals (other vendors, not evidence for MF), opensource COBOL PR (not evidence). No KB article, Qiita or blog gives the MF table.
- Errata found: Shift-JIS "/" for NCHAR-EDITED printed x"851E" in every edition (invalid pair); EUC x"A1BF" corresponds to Shift-JIS x"815E".
- Searched again 2026-12-22 (ledger T0212), before the run-time form of the `MOVE`:
  - The Japanese "classic" books of Server Express 4.0 SP2 on amc.rocketsoftware.co.jp (`SE40SP2/classic/`): `atedbc.htm` (2 バイト文字支援機能の Micro Focus 拡張), `atdbcs.htm`, `atexam.htm` (examples, none with NCHAR), `prnals.htm` (各国語対応, DBCS support), `prcblr.htm` (library routines: CBL_NLS_*, case conversion, no SBCS to DBCS routine). The same chapter in `SE22/books/atedbc.htm` and `SE40/atedbc.htm`; the English `SE40SP2/lhedbc0y.htm`, `SE50/` and `SE51/lhedbc0y.htm` have the text of the local copies. No table.
  - The class library of Server Express 4.0 SP2: "asDoubleByte" of CharacterArray and of DBCSCharacterArray (`clchar1p.htm`, `cldbar3b.htm`), "asSingleByte", "asDBKatakana" (`clchar1s.htm`, `clchar1o.htm`): each page has an empty "Purpose". The 1996 sources of Personal COBOL 1.1 (`reference/micro-focus/personal-cobol-1.1`) have no `dbcsarry.cbl`.
  - Local `reference/micro-focus` (all editions, en and ja): "equivalent double-byte", "double-byte equivalent", "DBCS equivalent", full-width, zenkaku and hankaku: only HRLHLHEDBC0Y, HRLHLHEDBC0V and their older copies; in VC 11.0 ja the pages with 全角 or 半角 (HRCDRHCDIRCH, HRLHLHDBCS0ZU902/903, HRLHLHEDBC0I/0N/0T/0U/0Y) give no table. Object COBOL 4.1 `uiadis.htm`, `uiadcf.htm` (ADIS), `prcblr.htm`: none.
  - amc.rocketsoftware.co.jp/manuals/ roots of Net Express: `NE40`, `NE50`, `NE51` answer 403 (no file name found), `NE30`, `NE31` 404. Wayback CDX: "Temporarily Offline" again. Web search engines did not answer an automated client.
- Found on the way (for the other NCHAR rules, decided in T0212):
  - Literals: Net Express 5.1 WP1 (`lhedbc01.htm` "NCHAR Literals", "Figurative Constants") makes a quoted literal of DBCS characters only, and ZERO, HIGH-VALUE, LOW-VALUE and QUOTE (with Shift JIS and EUC values; SE 5.0 ja footnotes: SPACE affected by DBSPACE, QUOTE by APOST), NCHAR literals. Visual COBOL 11.0 ja `HRLHLHEDBC01S010` sends the literals of the NCHAR chapter to the DBCS chapter: `HRLHLHDBCS01S015` (a literal with DBCS characters is alphanumeric) and `HRLHLHDBCS01U777` (only SPACE is a DBCS literal). Refused where the two differ.
  - IS JAPANESE: Net Express 5.1 WP1 `lhedbc0u.htm`: "valid single-byte Katakana or double-byte characters, or ... all spaces"; Visual COBOL 11.0 ja `HRLHLHEDBC0U`: double-byte Japanese characters or half-width katakana, no spaces. Which pairs are "valid" is in neither.
  - ACCEPT format 1 (`HRLHLHEDBC0V`): no conversion, and for NCHAR-EDITED no validation or justification; the padding of a shorter line is not told.

<a id="procobol-cwh-prefetch-cobsql-twice"></a>

## Pro*COBOL: the options of chapter 14, CWH_SQL99, the range of PREFETCH, an option both in PREPROCESS(cobsql) and elsewhere

Searched on 2026-12-22 for [input.md](input.md#options-of-procobol) (ledger T0201, T0203, T0202). The guides are the Programmer's Guides 8.0.5 to 23 and the Developer's Guide 26 (G44201-03) in `reference/oracle`, read with pdftotext.

- **The options of chapter 14.** Table 14-2 of each guide and the pages 14.8.1 to 14.8.60 of 26. Every name in a table is decided in `cobaltite_rules::oracle` (`OPTIONS`); no other name is in any table. 14.3 of 26 (14-3 of 10.2, the same in 8.0.5) lets a name be abbreviated "unless the abbreviation is ambiguous", and lets the options of YES or NO take TRUE or FALSE and 1 or 0; that sentence is in every guide searched (`pdftotext` of 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23, 26, and `ch06.htm` of Precompilers 1.8), with no release which lacks it (2026-12-22). The release of each option is that of the first guide whose syntax has it: CHARSET_PICX and CHARSET_PICN 10.2; DB2_ARRAY, FILE_ID, IMPLICIT_SVPT, MAX_ROW_INSERT, OUTLINE, OUTLNPREFIX, PICN_ENDIAN, RUNOUTLINE, STMT_CACHE 11.1; CWH_SQL99 11.2; the PLAN_ options 12.1.
- **Searched without result.** What HOST=COB74 changes beyond "COB74 refers to the 1974 version" (26, 14.8.21; nothing in 8.0.5 to 26). A maximum of PREFETCH on its option page (none in any guide). Host-table truncation with DBMS=NATIVE and MODE=ORACLE beyond 7.4.6 of 26 (nothing).
- **CWH_SQL99.** Found in 11.2 to 26 only: 11.2 What's New xxvii ("By default, CWH_SQL99, is set to YES and held cursors are closed after ROLLBACK. Set CWH_SQL99 to NO for backward compatible behavior"), Table 14-2 and E-18 DECLARE CURSOR; 26 Table 14-2 and E.14. No guide has a page of the option; Table 14-2 has no asterisk and E-18 calls it a "command-line option". Not in 11.1 or earlier.
- **PREFETCH.** Not in 8.0.5; new in 8.1.3 (9.2, xli; 8.1.5, A-2). One section in chapter 5 with 0 to 9999 in 8.1.5 to 10.2 (8.1.5, 5-20; 9.2, 5-18; 10.2, 5-13). From 11.1 on a second section, under Scrollable Cursors, with 0 to 65535 (11.1, 5-16; 26, 5.6.3), beside the first (11.1, 5-13; 26, 5.5.9); the Japanese 11.1 (pco05sql.htm) and 26 (LNPCB370, LNPCB378) have the same pair. The option page has no range in any guide (8.1.5, 14-36; 10.2, 14-26; 11.1, 14-29; 26, 14.8.50). Pro\*C/C++ 9.2 (pc_10opt.htm) gives 0 to 65535, but it is another product.
- **An option both in PREPROCESS(cobsql) and elsewhere.** Enterprise Developer 11.0 qfm1742952511753 and its pages with "cobsql" (55); Visual COBOL 12.0 vpw1742952351254, which only recommends one place; dbcsql.htm of Server Express 4.0 SP2 (Japanese), Net Express 5.0 and Server Express 5.1, which order COBSQL's own reading; Pro\*COBOL 26, 14.3.1, which orders the levels; one web search (BKDBDBCSQLS005 of Visual COBOL 4.0 to 7.0 and Enterprise Developer 4.0, pco14opt of Oracle 9.2 and 10g). None says which value counts when one option is given twice.
<a id="mf-directive-audit-2026-12-22"></a>

## Micro Focus: the refusals of directives audited again (2026-12-22)

The audits T0198 and T0199 checked each refused directive of Micro Focus against its page; what they found was taken in T0204 ([compatibility.md](compatibility.md), "Refusals audited again"). This is what was searched and what it answered.

- CHECKDIV of Visual COBOL 12.0, Z6vC1BSsRIsd7rmAXRBZ4A (docs.rocketsoftware.com, map kqSEc7PNreRDjTSXypD2pg; fetched 2026-12-22, now in `reference/micro-focus/visual-cobol-12.0-en/`): with CHECKDIV, `"ANSI"` or `"ISO2002"` a division by zero "continues with an undefined result"; with NOCHECKDIV "the behavior is undefined"; `"ILZERO"` only "when compiling for JVM COBOL code"; `$SET: Initial`.
- CURRENCY-SIGN: HRCDRHCDIR2B of Visual COBOL 11.0 forbids "a valid PICTURE clause symbol" without listing them; the list taken is that of the CURRENCY SIGN clause, SPECIAL-NAMES, UzGKIpm87v9hkZzljl_NVA of Visual COBOL 11.0 (English), whose dialect-dependent parts (`C`, `L`, `R`, lower case) are refused here.
- BS2000: HRCDRHCDIR1K is silent on what changes; lhdsni01 of Server Express 4.0 SP2 and Net Express 5.0 ("Siemens BS2000 COBOL Syntax Support") lists the syntax and refers to the manual of Siemens for the rest.
- DBCHECK: HRCDRHCDIR2H, "$SET: 最初の行", which is "Initial" in English (lEF4ca4sYyeWktZC6C4gow of Visual COBOL 12.0).
- Searched without result:
  - the English text of the COMP directive (`"UNPACKED"`, `"PACKED"`) in all folders of `reference/micro-focus` but the Japanese ones: none, so `COMP"UNPACKED"` stays refused (the bytes of its digits and sign are not told) and `COMP"PACKED"` is taken from the Japanese page alone (HRCDRHCDIR1Z: two digits a byte, a sign nibble if signed), for signed items only (an unsigned item has no sign nibble; T0205);
  - a definition of "print file" (FDCLEAR"3") in Server Express 4.0 SP2, Net Express 5.0, Enterprise Developer 2.1 (English) and Visual COBOL 11.0 (English and Japanese): none, only ADV (HRCDRHCDIR7J) and FILETYPE (HRCDRHCDIR37) use the term;
  - SEQUENTIAL"ANSI" in cyadir of Server Express 4.0 SP2: nothing more than "ANSI-conforming record sequential";
  - which of LITVAL-SIZE (HRCDRHCDIR47) and the system area (HRLHLHPDF804) counts with addresses of 8 bytes: neither page tells, so LITVAL-SIZE is refused then.

## Micro Focus: COMP without a value, NOKEYCHECK, SWITCH-TYPE"2" and STICKY-LINKAGE"2" (T0216, 2026-12-22)

What each page answers, and where the rest was looked for; the conclusions are in [compatibility.md](compatibility.md), "Run-time directives, second batch".

- COMP, HRCDRHCDIR1Z of Visual COBOL 11.0 (the same in 8.0): without a value the code for binary COMP items "behaves in a way which is not that of ANSI in the case of numeric overflow", to be used only where no overflow happens or a "defined (but nonstandard)" behaviour is wanted. cyadir of Object COBOL 4.1 has the same words (searched for T0209). Neither states the behaviour, so an overflow of a binary item is refused.
- Why "treating COMP items as COMP-X" does not define it:
  - HRCDRHCDIR1Z and cyadir of Object COBOL 4.1 say the compact code comes "for some statements involving COMP data items" by treating them as COMP-X. Neither names the statements.
  - A number above the picture which fits the storage is kept whole by COMP-X (HRLHLHCLANU943) and cut by ANSI. Which of the two a given statement gives is not stated.
  - Neither page says the COMP-X treatment is the "defined (but nonstandard)" behaviour on overflow, nor what happens past the storage.
- Why MOVE and the other stores are refused too, not only arithmetic:
  - prwrit of Object COBOL 4.1 (a guide on tuning) says COMP "prevents code checking for numeric overflow" and "changes the behavior of arithmetic on data items defined as USAGE COMP".
  - The directive pages speak of "statements involving COMP data items", which includes MOVE, ACCEPT and INITIALIZE. prwrit names arithmetic, but it does not say that other statements are unchanged.
  - So every store into a binary item is refused if the number does not fit. One that fits is stored as without the directive, as both readings agree there.
- Why COMP-4 and BINARY count as COMP items: HRLHLHPDF40Q (USAGE clause) of Visual COBOL 11.0 says USAGE IS BINARY and USAGE IS COMPUTATIONAL-4 are each "equivalent to USAGE IS COMPUTATIONAL". COMP-5 and COMP-X are not affected by COMP (HRLHLHCLANU943).
- Stores which the run-time system makes and not the code of the program are left as they are: EXEC SQL host variables (converted by the SQL library) and screen ACCEPT. The pages speak of the code which the compiler produces.
- KEYCHECK:
  - HRCDRHCDIR3Z of Visual COBOL 11.0 and cyadir of Server Express 4.0 SP2: with NOKEYCHECK the keys are not checked at OPEN, and I/O which names a key that does not match gets 3/9.
  - mgfile of Server Express 4.0 SP2: with KEYCHECK off the file handler still checks that the keys of the program are a subset of those of the file, so a program may name only some of the alternate keys.
  - lhpdf209 of Server Express 4.0 SP2: the keys have to be those with which the file was created, "configurable in some environments".
  - None tells what I/O which names no key does with a file whose keys do not match, so that OPEN is refused.
- SWITCH-TYPE:
  - HRCDRHCDIR6V of Visual COBOL 11.0: "2" shares the switches in the run unit, but "if A ends before B is called, what A changed is lost".
  - HRLHLHPDF60J (switch-status condition) of Visual COBOL 11.0, and of Enterprise Developer 3.0 to 11.0: with "2" the condition can be tested in any element of the run unit.
  - Neither tells what is left of a lost change, so reading it is refused.
- STICKY-LINKAGE, HRCDRHCDIR6S of Visual COBOL 11.0: "2" is told in full, with an example, which is the test.

<a id="dbspace-mixed"></a>

## Micro Focus: DBSPACE"MIXED" (T0228, 2026-12-22)

Researched on 2026-12-22 (ledger T0228). Only HRCDRHCDIR2J defines `DBSPACE"MIXED"`: comparisons for equal or not equal in IF, EVALUATE and PERFORM UNTIL of a data item with SPACE, or of two data items of different lengths; undefined with `CHARSET(EBCDIC)`. Cobaltite executes these and refuses at run time any other comparison where the rules of the page would change the result. Conclusion: [compatibility.md](compatibility.md#national-and-dbcs-items-of-micro-focus).

- HRCDRHCDIR2J (Visual COBOL 11.0 ja): the three rules (PIC G/N by pairs; alphanumeric with both spaces, DBCS spaces not aligned but within the item; the rest of the longer item), the statements IF, EVALUATE, PERFORM UNTIL, and EBCDIC undefined. Its description of the directive as a whole makes SPACE the system's DBCS space, which `MIXED` as a form of `DBSPACE` shares.
- HRLHLHDBCS01S008 (ED 2.1 en, ED 10.0 and 11.0 ja): the DBCS space depends on DBCS and DBSPACE; nothing on MIXED.
- COBOL 4.0.5 for DG/UX `changes.html`: NCHAR(2) DBSPACE as defaults; nothing on MIXED.
- No other page in `reference/` names `DBSPACE"MIXED"`; none tells whether a directive which sets DBSPACE as its dependency keeps MIXED.
- Web: the English page on docs.rocketsoftware.com is served only by script (the HTML has no text); microfocus.com redirects. Nothing more found.

<a id="convspace-utf8"></a>

## CONVSPACE and NODBSPACE with U+3000 in a source in UTF-8

Researched on 2026-12-22 (ledger T0218). No page tells how many single-byte spaces CONVSPACE makes of U+3000 in a source in UTF-8, where it has three bytes and so three columns ([utf8-source-columns](#utf8-source-columns)). Cobaltite keeps it there, where `NODBSPACE` and `CONVSPACE` would convert it, and refuses it where the number of spaces matters (sequence number or indicator area, a literal, before other text of the line); in a DBCS code it stays two spaces.

- CONVSPACE "converts double-byte space characters in COBOL source files to single-byte spaces on input" and "only has an effect when the DBSPACE Compiler directive is off": no number, no encoding.
  - Visual COBOL 8.0 and 11.0 (Japanese, `HRCDRHCDIR26`, local); cyadir of Object COBOL 4.1, Server Express 2.0, 4.0 SP2 and 5.1 (local); Enterprise Developer 12.0 English (`flt1742953116941_1`, docs-be.rocketsoftware.com, fetched 2026-12-22): the same text.
- DBSPACE: with `NODBSPACE` "the double-byte space character was two ASCII space characters (x"2020")". That is two bytes for the two of a DBCS code; nothing on UTF-8.
  - Visual COBOL 11.0 Japanese `HRCDRHCDIR2J` (local); Enterprise Developer 12.0 English `scz1742953135728_1` (fetched 2026-12-22).
- `SOURCE-ENCODING` (Visual COBOL 12.0, `eY4vVVGe4sV0CftO_viVtA`, `reference/micro-focus/t0172/`): encodings only, nothing on double-byte spaces.
- The two pages of Enterprise Developer 12.0 are saved to `reference/micro-focus/t0218/`.
- Searched without a result: "UTF" in the pages above (only the character set of the HTML, and UTF-16 for national data in cyadir of Server Express 4.0 SP2).
- Not taken: three spaces, one for each byte as x"2020" has. That would keep the columns, but no page says it; with two the rest of the line would move one column to the left of the areas.
- Tests: `double_byte_spaces_of_the_source` (crates/cobaltite-interp/tests/micro_focus.rs).

<a id="not-on-size-error-alone-ibm"></a>

## IBM: NOT ON SIZE ERROR alone at a size error, third-party sources and errata (2026-12-22, T0225)

The evidence supports "keep" for IBM Enterprise COBOL: IBM's own COBOL/370 was certified against CCVS85 4.2, whose NC170A and nine other programs expect the targets unchanged, with no nonconformities. No IBM text says this in words; the Language Reference only says "truncation" when "the ON SIZE ERROR phrase is not specified". This adds to the record of [NOT ON SIZE ERROR without ON SIZE ERROR](#not-on-size-error-alone) (T0220).

- **ANSI X3.23b-1993 = ISO 1989:1985/Amd 2:1994**, the correction amendment which IBM claims (FIPS PUB 21-4B, `reference/iso/fips-21-4b-ansi-x3.23b-1993.pdf`). Its changes to section VI do not touch 6.4.2 (VI-67, VI-68). It adds only B-28 item 45 and B-35 item 8, "Size error condition without ON SIZE ERROR phrase": "If a size error condition occurs and an ON SIZE ERROR phrase has not been specified, the program will continue and the value of any affected resultant identifier is undefined." The justification is about transfer of control and does not name NOT ON SIZE ERROR. So the amendment does not settle NOT alone; FCD 1989:2001 D.1 item 17 still calls the rules "not clear".
- **NIST Validated Products List 1994 No. 4** (NISTIR 5510, October 1994) and **1995 No. 4** (NISTIR 5731), `reference/iso/nistir-*.pdf`:
  - 2.5: the current COBOL suite is "COBOL 85 (CCVS85) 4.2 PB93-504918".
  - 2.4: a certificate can be extended without retesting only if "no new version of the validation system has been officially released during the interim period".
  - 2.7.1, "Language processors with certificates – no nonconformities", page 2-8 of both: "IBM SAA AD/CYCLE COBOL/370 Version 1 Release 1", High subset, NIST-94/1081 and NIST-94/1082 (1994), NIST-94/1923 (expiry 6/1/96).
  - NC170A of CCVS85 4.2 ("COBOL 85 VERSION 4.2, Apr 1993"), MPY-TEST-F2-23: MULTIPLY 999999 BY 999999 GIVING a PIC 99 target with NOT ON SIZE ERROR alone must leave it 0; truncation gives 01. NC is the nucleus, which every subset tests.
  - So COBOL/370, the ancestor of Enterprise COBOL, kept the targets. The VSRs (with the test details) were not found online, so the version used is inferred from the dates and rule 2.4.
- **NISTIR 5103** (VPL 1993 No. 1): COBOL/370 V1R1 NIST-93/1021 and 93/1022, High, no "Yes" under NONCONFORMITIES; the suite then listed is CCVS85 3.1, so it does not show the NOT-alone tests.
- **IBM Language References, every edition here, have the same sentence**: "If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply and the value of the affected resultant identifier is computed." COBOL/VSE 1.1 (SC26-8073-02), COBOL for OS/390 & VM 2.2 (SC26-9046-04), Enterprise COBOL 3.2, 3.4, 4.1, 4.2, 5.2, 6.1, 6.2, 6.3 and 6.4 (pp. 296-297), COBOL for Linux x86 1.2, and Enterprise COBOL 6.5 online (`SS6SG3_6.5/lr/ref/rlpdssiz.html`, fetched 2026-12-22). None has a sentence for NOT alone with a size error.
- **Hints in the same books which point to checking:** the imperative-statement list counts ADD, COMPUTE, DIVIDE, MULTIPLY and SUBTRACT as imperative only "Without the ON SIZE ERROR or the NOT ON SIZE ERROR phrase" (6.4 LR); Table 32 speaks of "a SIZE ERROR clause"; Appendix H claims ISO 1989:1985 with AMD1 and AMD2, "All required modules are supported at the highest level".
- **IBM i (not z/OS):** COBOL/400 V3R0M5 Reference p. 189: without ON SIZE ERROR "the value of the affected resultant identifier is unpredictable"; ILE COBOL 7.3 p. 252 has the ANSI wording. COBOL/400 V2R2 (NIST-92/2071) and V3R1 (NIST-94/2121) are also listed, Intermediate, without nonconformities.
- **Searched without result:**
  - local `reference/ibm`: Enterprise COBOL 6.4 Programming Guide (p. 34 "If you do not specify the ON SIZE ERROR phrase, the assignment is carried out with truncation"; "Handling errors in arithmetic operations" names ON SIZE ERROR only), 6.2 and 4.2 Programming Guides, 6.4 Migration Guide and COBOL for OS/390 & VM 2.2 Migration Guide (only the DIVIDE and MULTIPLY intermediate-result change), 6.4 Performance Tuning Guide, FLAGSTD categories (6.4 PG Table 125: no category for NOT SIZE), OS/VS COBOL 2.4 (no NOT phrases), the Japanese 3.1 and 6.1 LRs (pdftotext loses the Japanese text);
  - COBOL/VSE Migration Guide GC26-8070-00 (public.dhe.ibm.com): DIVIDE and MULTIPLY intermediate results only;
  - IBM COBOL for MVS & VM Release 2 announcement (public.dhe.ibm.com `cobolwpl.txt`): "meets the specifications of ... FIPS Publication 21-3", nothing on SIZE ERROR;
  - `reference/ibm/support` APARs and the web for APARs (PH47833, PH48674, PH49828: ON SIZE ERROR not executed for 19-digit binary/packed results; none on NOT ON SIZE ERROR alone);
  - VS COBOL II Language Reference GC26-4047: not on bitsavers (`pdf/IndexByDate.txt`), not found by web search; COBOL/370 Language Reference: not found;
  - NISTIR 5693 (VPL 1995 No. 3): 404 at nvlpubs; the VSRs NIST-94/1081, 1082, 1923: not found (NTIS, DTIC, web);
  - web searches (2026-12-22, 7): IBM docs, IBM-MAIN, ibmmainframes, tutorials (mainframestechhelp, ibmmainframer, datafield.dev, srinimf): none states what IBM does with NOT alone at a size error;
  - ibm.com/docs API (`/docs/api/v1/content/...`): 403 to curl; the page was read with a fetch tool instead.

## Micro Focus: RWHARDPAGE and late Initial directives (T0217, 2026-12-22)

`RWHARDPAGE` is carried out where its page is clear; late Initial directives are refused. Pages read (Visual COBOL 11.0, Japanese, amc.rocketsoftware.co.jp):

- HRCDRHCDIR5T (`RWHARDPAGE`): 「最後の項目がページ上に印刷された後、報告書作成機能制御モジュールに、通常の複数の空白行の代わりにフォーム フィードを実行させます。これにより、用紙の位置が、次のページの印刷に備えて整えられます。」 Default `NORWHARDPAGE`; "$SET: 最初の行"; a note on `CODE IS`. The first sentence sets no condition, so a full page gets the form feed too; the second gives its purpose, the next page.
- HRCDRHCDIR6Y (`TERMPAGE`, the default): 「レポート ファイルの最後のページの残り部分を、1 ページの最大行数に達するまで空白行で埋めます。」 They do not conflict: `RWHARDPAGE` replaces the empty lines that ready the paper for a next page, `TERMPAGE` speaks of the last page of the file, which has no next page. Both are carried out: a form feed between pages, empty lines at the end. (The first version of T0217 refused both cases; the pre-review asked to read the pages again.)
- HRCDRHCDIR0X (コンパイラ指令の読み方): "最初の行" allows the directive only in a `$SET` before the first line of COBOL code.
- The 10 pages with "初期": 1F 1G 1M 1U 2F 2P 3M 5H 5I 7Z; the refusal quotes the word of each page.
- Scan of the 337 `HRCDRHCDIR*.html` pages of the same manual for the `$SET` line: 125 give "最初の行" and 10 "初期", 135 directive names in all (the table `INITIAL` in options.rs).
- Left: HRCDRHCDIR2S (`DIRECTIVES-IN-COMMENTS`, a change to reading the source; done by T0226, see [Micro Focus: DIRECTIVES-IN-COMMENTS](#micro-focus-directives-in-comments-t0226-2026-12-22)), HRCDRHCDIR64 (`SPZERO`: no list of the operations it covers; "$SET: 任意"; done by T0227, see [Micro Focus: SPZERO](#mf-spzero)), HRCDRHCDIR2J (`DBSPACE"MIXED"`: new comparisons with `SPACE`, undefined with `CHARSET(EBCDIC)`; done by T0228, see [Micro Focus: DBSPACE"MIXED"](#dbspace-mixed)).

## Micro Focus: DIRECTIVES-IN-COMMENTS (T0226, 2026-12-22)

The `$SET` first in a comment line with an asterisk in column 7 is processed while the directive holds; other comment lines with `$SET` are refused, as no page names them. This settles the HRCDRHCDIR2S item left by T0217 above.

- Visual COBOL 8.0 and 11.0 (ja), HRCDRHCDIR2S: default NODIRECTIVES-IN-COMMENTS, phase syntax check, "$SET: 任意"; `$SET` is processed in a comment line "(7 桁目にアスタリスクがある場合)" when it is the first thing on the line.
- Object COBOL 4.1 `cyadir` (en): the same text in English, "processed even if the line is a comment line (asterisk in column 7)"; Server Express 1.0 to 5.1 `cyadir` and Object COBOL Developer Suite 4.1.40 and 4.2 have the page; the text of Server Express 4.0 SP2 is the same.
- HHBUCHCOMP08 of Visual COBOL 11.0: the `$` of an ordinary `$SET` line must be in column 7; it says nothing of comment lines.
- Net Express 3.1 and 4.0 `dbxdbi`: `$$XDB` in comments is picked up by the XDB SQL Option preprocessor only with this directive; XDB is not supported here, so nothing follows from it.
- Visual COBOL 9.0 (en, UNIX) GUID-D6A9BC2F (MFUPP): the directive can hide `$SET` lines from dialects other than MF; no rule beyond the page.
- Searched and not found: any page on a `/` comment line, on free format (comment lines with `*` or `/` in column 1), or on `$IF`/`$DISPLAY` in comment lines with this directive. The first two are refused; the last stay comments, as the page names only `$SET`.

<a id="mf-spzero"></a>

## Micro Focus: SPZERO (T0227, 2026-12-22)

`SPZERO` makes a statement compiled under it take space characters in a numeric item of `USAGE DISPLAY` as zeros when it uses the item's value (arithmetic, numeric comparison, MOVE to a numeric item); the bytes stay spaces, so `DISPLAY` and `STRING` show spaces. No manual lists the operations, speaks of other usages or of programs with different settings in one run unit, and two wordings differ on spaces among digits (all spaces only in Server Express 2.0.11 to 5.1; any space in the others, the later ones included). Searched on 2026-12-22.

- Visual COBOL 8.0 for Eclipse (Windows), in English, `HRCDRHCDIR64` (docs-be.rocketsoftware.com, `visualcobol_dg4_80_html`), and Visual COBOL 7.0 (`visualcobol_dg2_70_html`, the same text): "Causes space characters in numeric data items of USAGE DISPLAY to be treated as zeros." "SPZERO is deprecated, and provided for backward compatibility only; use SIGN-FIXUP instead." "This directive can adversely affect the performance of generated code." Default NOSPZERO, Phase Both, $SET Any. "With NOSPZERO, space characters in numeric data items give unpredictable results." "For JVM COBOL, SPZERO combined with either HOST-NUMMOVE or HOST-NUMCOMPARE is an invalid combination of directives, and is rejected during compilation. For native COBOL, the combination is permitted." Saved as `reference/micro-focus/t0227/vc80-en-HRCDRHCDIR64.json`.
- The same in Japanese, `HRCDRHCDIR64` of Visual COBOL 3.0, 6.0, 10.0, 11.0 and Enterprise Developer 11.0 (amc.rocketsoftware.co.jp, `/manuals/{VC30,VC60,VC100,VC110,ED110}/Eclipse/`): 「USAGE DISPLAY の数値データ項目内にある空白文字をゼロとして扱われるようにします。」; Enterprise Developer 2.2 and 2.3 (`/manuals/{ED22,ED23}/html/`): 「USAGE DISPLAY の数字データ項目の空白文字を 0 として扱う。」
- Server Express 5.0 (`sx50/rhcdir64.htm`, Wayback 2006-11-03), Net Express 5.0 and 5.0 WebSync 3 (`nx50/`, `nx50ws03/rhcdir64.htm`, Wayback 2006-10-18, 2007-12-02; "deprecated in Net Express 5.0 onwards"), Reuze Developer 6.0 (`reuze/60d/rhcdir64.htm`, "The .NET framework does not support SPZERO or SIGN-FIXUP"): the English sentence above; Phase Both, $SET Any.
- Object COBOL 4.1, Object COBOL Developer Suite 4.1.40 and 4.2, Server Express 1.0 and 2.0 (`reference/micro-focus/*/cyadir.htm`): the same sentence; Phase "Both (16-bit COBOL system) Generate (32-bit COBOL systems)" in OC 4.1 and OCDS 4.2, "Generate" in SE 1.0. The OC 4.1 legend: "$SET: Shows whether you can put the directive on a $SET statement in your source program; "Initial" in this entry means it is only allowed on a $SET statement before the first line of COBOL code."
- Other wording in Server Express 2.0.11 SP1 and 2.2 SP1 (`cyadir.htm`, English): "If a numeric data item of USAGE DISPLAY consists of all space characters, causes the space characters to be treated as zeros." The Japanese Server Express 4.0 SP2, 5.0 and 5.1 (`cyadir.htm`) translate this: 「USAGE DISPLAY の数字データ項目がすべて空白文字である場合に、その空白文字が 0 として扱われるようにします。」 The English Server Express 5.0 page and every later manual have the general sentence again.
- Server Express 4.0 SP2 `cyswit.htm` (run-time switch F): SPZERO is one of the directives to use when the code with invalid numeric data cannot be changed, as in Visual COBOL 8.0 and 11.0 `HRRTRHRTSW0E`: 「SPZERO - USAGE DISPLAY の数字データ項目内にある空白文字をゼロとして扱われるようにします。この指令は非推奨です (SIGN-FIXUP を推奨)。」
- Micro Focus COBOL for UNIX, User Guide chapter 15, reprinted for HP MPE/iX 5.0 (`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/user-guide-15.htm`), "Initialization": arithmetic on a Working-Storage item of spaces: "Usage DISPLAY: If run-time checking for compatible data is enabled, a run-time error 163 "Illegal character in numeric field" occurs. The results are unpredictable for code run with run-time checking disabled, unless the SPZERO directive has been used." "Any other usage: Results are unpredictable."
- COBOL 4.0.5 and Object COBOL 4.1.10 for DG/UX, `changes.html`: RM once set SPZERO "to allow emulation of RM/COBOL's behavior when comparing uninitialized numeric items with zero. Under RM/COBOL this comparison will be true, but under the Micro Focus COBOL system, with the SPZERO directive not set, this comparison in generated code will be false." SPZERO "would cause numeric items containing alphanumeric values not to have their most significant half-byte validated in comparison operations in generated code"; that setting by RM "has been overridden". Server Express 4.0 SP2 `cgrmsc.htm`: RM sets NOTRUNC, OLDINDEX, NOOPTIONAL-FILE, RETRYLOCK, ALIGN"2" and SEQUENTIAL"LINE" (no SPZERO); NORM resets "to NOSPZERO, TRUNC"ANSI", …".
- Rocket community, "The content of the field is spaces when using the SPZERO directive" (old KB 3871, 2013): "The SPZERO directive treats spaces or undefined numeric data items as zeroes, 'internally'. This allows the data item to be used in IF statements, MOVEs and calculations. Perform a literal move to the data item to be able to STRING and DISPLAY the zeroes." Saved as `reference/micro-focus/t0227/rocket-community-22024-kb3871.html`.
- Visual COBOL 11.0 `GUID-BF6AE898` (NUMPROC): NUMPROC"ACOS" with SPZERO is a severe error COBCH1266 (NUMPROC is refused here already). `HRCDRHCDIR98` (SIGN-FIXUP), which replaces SPZERO, covers MOVE and comparisons only with HOST-NUMMOVE and HOST-NUMCOMPARE; Phase Syntax check, $SET first line.
- The dialect pages of Visual COBOL 11.0 (`HRCDRHCDIRB0` to `BC`, `GUID-890698BF`) and Server Express 4.0 SP2 `cyadir.htm` set NOSPZERO for every DIALECT.
- Searched without result: every other local `reference/micro-focus` folder (Personal COBOL 1.1, Level II COBOL, Mainframe Express, Net Express 3.0 to 6.0, the Language References of Visual COBOL 3.0 to 11.0, among them "Incompatible Data" `HRLHLHDPF60RU033` and the RM chapter `BKCGCGRMCIS002F*`); `www.microfocus.com/documentation/{server-express/sx40,sx51,sx51ws02,sx20books,net-express/nx31books,nx40,nx50,nx51ws01}/…` (404); Wayback CDX for `supportline.microfocus.com/documentation/books/*` `cyadir`/`rhcdir64` (captures only of `nx50`, `nx50ws03`, `sx50`, `oc41books`, `ocds4140`, `ocds42`, `sx2011sp1`, `sx20books`, `sx22sp1`; none of `sx40`, `sx40sp2`, `sx51`, `nx40`); web searches "Micro Focus SPZERO compiler directive "space characters" numeric USAGE DISPLAY treated as zeros", "SPZERO deprecated directive site:docs.rocketsoftware.com", ""SPZERO" Micro Focus community spaces numeric field comparison MOVE COMP-3": no page lists the statements, says what a space among digits or a space in a separate sign position gives, speaks of packed items, or of programs with different settings in one run unit.

## IBM, GnuCOBOL and Micro Focus: directives audited without result (T0200, 2026-12-22)

The audit T0200 of the refused IBM, GnuCOBOL and OpenESQL directives found no page for these; they stay refused.

- `CBL` and `PROCESS` statements of Micro Focus: a grep of `reference/micro-focus/**/*.htm*` for "CBL 文", "PROCESS 文", "CBL/PROCESS" and "PROCESS statement" found only entries of the contents (`mf-toc.html`) of Enterprise Developer 5.0 to 11.0, none about directives of Micro Focus. A web search found only the IBM PROCESS (CBL) pages and the Micro Focus `$SET` page (HHBUCHCOMP08).
- `>>TURN`, `>>PROPAGATE`, `>>CALL-CONVENTION`, `LEAP-SECOND` for Micro Focus: no hit in the pages of Visual COBOL 8.0 and 11.0 (Japanese) or in `toc.tsv`.
- The Db2 SQL processing options of IBM `SQL('...')` (`APOSTSQL`, `DATE`, `DEC`, `STDSQL`, `CONNECT`, ...): no Db2 for z/OS manual is in `reference/`; none was fetched in that read-only task.

## CICS: NOLENGTH, and FUNCTION and OPTION of CICSECM (T0229, 2026-12-22)

What `NOLENGTH` and `CICSECM(FUNCTION=..., OPTION=...)` do is in [cics.md](cics.md#nolength). This is what was searched.

- CICS TS 5.3 Application Programming Guide SC34-7401-00: p. 89 (`LENGTH`), p. 91 (`NOLENGTH`), the COBOL note on reference modification (p. 38) and the C note "In effect, NOLENGTH is implicit for C programs" (p. 48).
- CICS TS 5.3 Application Programming Reference SC34-7402-00, p. 10, "LENGTH options in CICS commands": the translator "defaults certain lengths"; p. 200, `RESOURCE` of `ENQ` without `LENGTH` is an address.
- Not found: whether `NOLENGTH` also stops the translator from generating `FLENGTH` (searched both books for "NOLENGTH", "default length", "FLENGTH"). Commands that leave out `FLENGTH` are refused with `NOLENGTH`.
- Enterprise Developer 11.0 (Japanese): HRCORHCPRE02 (`FUNCTION`), HRCORHCPRE05 (`OPTION`), COBEC0016 and COBEC0017 ("an Unsupported Function abend call or a 'no-op' call"), HCOMCMDEVES009 (abend code `FUNC` for `FUNCTION=ABEND`). The unsupported commands are those marked "command not supported" in `reference/micro-focus/other-books/cics-support.tsv`.
- Which options `CICSECM(OPTION=...)` governs (pre-review of T0229): HRCORHCPRE05 speaks of "サポートされていないオプション"; the messages tell options that are ignored (COBEC0019I, COBEC1214I: "treated as comments"), not supported (COBEC0020W, COBEC1213E: a comment, an abend or a no-op "depending on the options specified by the user") and not valid (COBEC0021E, COBEC1210E: an error). In cics-support.tsv the options of supported commands are 完全サポート, 部分的サポート or 構文チェック; 構文許容 (620 rows) is only on options of unsupported commands. Not found: a page that names an option of a supported command as not supported, or that says whether an option absent from a command's page is not valid or not supported. The six such options that Cobaltite executes for IBM are refused for Micro Focus.

## OpenESQL: BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, TRANSACTION=AUTO and ESQLVERSION=2.0 (T0234, 2026-12-23)

What these options do is in [input.md](input.md#openesql). This is what was read, and what is still open.

- Enterprise Developer 11.0 (Japanese): HRDBRHSQLO08 (`BEHAVIOR`: UNOPTIMIZED "未確定カーソルの更新およびスクロールが可能"; its tables of primitive directives have columns for OPTIMIZED, MAINFRAME, JCL, ANSI and CICS only), GUID-A6D23CA1 and GUID-773F494B (with UNOPTIMIZED `CLOSE_ON_COMMIT` and `CLOSE_ON_ROLLBACK` are ignored and the cursors stay open), HRDBRHSQLO05 (`ANSI92ENTRY` closes cursors without HOLD at the end of a transaction), HRDBRHESQL0Y (`SET SCROLLOPTION` needs UNOPTIMIZED; default DYNAMIC, KEYSET with `ESQLVERSION=2.0`, FORWARD if the driver has no DYNAMIC).
- Enterprise Developer 2.3 (Japanese): GUID-643BE97C ("読み取り専用として明示的に指定されたデータ アクセス以外のすべてに対してスクロール可能かつ更新可能") and GUID-F83D3B45 (UNOPTIMIZED for programs with SET CONCURRENCY, SET SCROLLOPTION, SET CURSORTYPE or FETCH after COMMIT).
- Enterprise Developer 11.0 (Japanese): HRDBRHSQLO06 (`AUTOCOMMIT`: every statement committed; `SET AUTOCOMMIT` overrides it; `BEGIN TRANSACTION` starts a transaction until the next COMMIT or ROLLBACK), GUID-89019343 (`TRANSACTION=AUTO` the same), HRDBRHSQLO0K (`ESQLVERSION=2.0` sets AUTOCOMMIT and CURSORCASE, and SET CONCURRENCY=OPTCC, SET SCROLLOPTION=KEYSET).
- Not found: whether a cursor declared `FOR READ ONLY` scrolls with UNOPTIMIZED (a scrolling `FETCH` of it is refused); what a primitive directive does after UNOPTIMIZED (refused); which of ANSI92ENTRY and UNOPTIMIZED wins (refused); whether the commit of autocommit mode closes the open cursors (a `FETCH` then needs its own answer). GEN-SQLCA: see the next section.

<a id="openesql-gen-sqlca"></a>

## OpenESQL: GEN-SQLCA (T0237, T0322, 2026-12-23)

GEN-SQLCA gives a program without its own SQLCA, SQLCODE or SQLSTATE the SQLCA of `EXEC SQL INCLUDE SQLCA`. What it does is in [input.md](input.md#openesql). Where the program declares its own SQLCODE or SQLSTATE, the manuals together tell what happens (T0322): the generated SQLCA keeps those two fields under names the program cannot use, and after each `EXEC SQL` statement their values are copied into the program's items. Cobaltite does this since T0325, with the pictures of Db2 (tests `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`, `gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`).

- GUID-F3AFCCF2 (Enterprise Developer 7.0 and 8.0 English, 3.0 to 11.0 Japanese; the same text in English as tlz1743705309072 of 9.0, rdc1743377755734 of 10.0 and yez1742952524397 of 11.0 and 12.0): "Generates an SQLCA equivalent to coding an EXEC SQL INCLUDE SQLCA statement". Its Comments: if the program defines SQLCODE (SQLSTATE), "the generated copybook defines SQLCODE and ensures that SQLCODE is updated"; if not, "the generated copybook defines them"; "equivalent to STDSQL(YES) on mainframe DB2 z/OS".
- HRDBRHSQLE01 (Enterprise Developer 11.0 Japanese): COBES0003, "More than one definition exists of one or more of the following fields: SQLCA, SQLCODE, or SQLSTATE"; COBES0004, nested or multi-source programs are not supported.
- HRDBRHESQL15 (Visual COBOL 11.0 Japanese): the layout of the SQLCA, 136 bytes, the same as the copybook which Cobaltite brings.
- BKDBDBESQLS015 (Visual COBOL 11.0 Japanese): without `INCLUDE SQLCA` the compiler still allocates an SQLCA that the program cannot reach, and copies its SQLCODE and SQLSTATE into items of those names the program declares.
- BKDBDBDATAS003 and BKDBDBDATAS004 (SQLCODE and SQLSTATE variables): nothing on GEN-SQLCA beyond the link to it.
- `EXEC SQL INCLUDE SQLCA` together with GEN-SQLCA, and any other name of the SQLCA (SQLERRD, SQLWARN0 ...) that the program declares: the page calls the added SQLCA "equivalent to coding an EXEC SQL INCLUDE SQLCA statement", so the SQLCA, or that name, is then declared twice (COBES0003 for the SQLCA), and no page tells which one the names mean. Refused (test `gen_sqlca_of_open_esql_guid_f3afccf2`).

The program's own SQLCODE and SQLSTATE with GEN-SQLCA (T0322). The STDSQL(YES) that GUID-F3AFCCF2 calls equivalent is described in Db2 for z/OS, now in `reference/ibm/`:

- Db2 12 for z/OS SQL Reference, SC27-8859-02 (2017), "SQL standard language" (db2z_sqlstandardlanguage), p. 334-335:
  - "When STDSQL(YES) is specified, the Db2 precompiler or coprocessor automatically generates an SQLCA that includes the variable name SQLCADE instead of SQLCODE and SQLSTAT instead of SQLSTATE."
  - "After each SQL statement executes, Db2 assigns status information to SQLCODE and SQLSTATE": "Db2 assigns the value in SQLCADE to SQLCODE", "Db2 assigns the value in SQLSTAT to SQLSTATE"; with neither declared, SQLCADE goes to SQLCODE.
  - "SQLCODE should be defined as a fullword integer and SQLSTATE should be defined as a 5-byte character string. SQLCODE and SQLSTATE cannot be part of any structure."
  - "An SQLCA must not be defined in your program, either by coding its definition manually or by using the INCLUDE SQLCA statement." An INCLUDE SQLCA is ignored with a warning; a hand-coded SQLCA, SQLCADE or SQLSTAT conflicts with the generated one at compile time.
- Db2 12 for z/OS Application Programming and SQL Guide, SC27-8845-02 (2017):
  - "Defining the SQL communications area, SQLSTATE, and SQLCODE in COBOL" (db2z_definesqlcommunicationcobol), p. 323-324: "For COBOL programs, when you specify STDSQL(YES), you must declare an SQLCODE variable. Db2 declares an SQLCA area for you in the WORKING-STORAGE SECTION." SQLCODE is declared "as PIC S9(9) BINARY, PIC S9(9) COMP-4, PIC S9(9) COMP-5, or PICTURE S9(9) COMP", SQLSTATE "as PICTURE X(5)"; "Do not declare an SQLSTATE variable as an element of a structure."
  - p. 195: "If you specify the STDSQL(YES) precompiler option, these host variables receive the return codes, and you should not include an SQLCA in your program."
  - Table 141 (db2z_descriptionprocessingoptions), p. 928: STDSQL(YES) "indicates that the precompiled SQL statements in the source program conform to certain rules of the SQL standard"; it implies NOFOR.
- Db2 13 for z/OS on ibm.com/docs (SSEPEK_13.0.0, the same two topics), read only through a summarising fetch tool: the same rules. Not downloadable (403).
- The copy into the program's items is as old as OpenESQL. Net Express 3.0 `dbesql.htm` (OpenESQL): "if you declare either of the data items sqlcode or sqlstate separately, the COBOL Compiler generates code to copy the corresponding fields in the SQLCA to the user-defined fields after each EXEC SQL statement". Server Express 4.0 SP2 `dbesql.htm` has the same sentence, and BKDBDBESQLS015 of Visual COBOL 11.0 the same in Japanese.
- Net Express 3.0 `dbedb2.htm` (DB2 ECM): the same copy, "provided for ANSI compatibility".
- Net Express 3.0 `dbesql.htm` and BKDBDBESQLS015 (注): SQLCA, SQLCODE and SQLSTATE need not be declared as host variables.

Reading:

- The name `SQLCODE` (`SQLSTATE`) means the program's item. The generated SQLCA holds its field under another name (SQLCADE, SQLSTAT in Db2), so there is no second definition (COBES0003).
- After each `EXEC SQL` statement the item receives the value of the SQLCA's field: GUID-F3AFCCF2 "updated appropriately on every SQL statement", BKDBDBESQLS015 "各 EXEC SQL 文の実行後", Db2 "After each SQL statement executes".
- The one of the two that the program does not declare is defined by the generated SQLCA ("If SQLCODE or SQLSTATE is not defined in the application, the generated copybook defines them"). Db2 then has no SQLSTATE at all; for OpenESQL the Micro Focus page wins.
- The other fields (SQLERRD, SQLWARN0, SQLERRM ...) are those of the SQLCA, as with INCLUDE SQLCA: Db2 renames only SQLCODE and SQLSTATE.
- Picture and usage: no Micro Focus page states them. The Db2 rules are what "equivalent" points to: SQLCODE `PIC S9(9)` with BINARY, COMP, COMP-4 or COMP-5; SQLSTATE `PIC X(5)`; neither inside a group. Any other declaration stays refused.
- A DECLARE SECTION, which Db2 requires with STDSQL(YES), is not needed: Micro Focus says these items need not be host variables.
- Still refused: a reference to SQLCADE or SQLSTAT (no Micro Focus page names the renamed fields); `EXEC SQL INCLUDE SQLCA` with GEN-SQLCA (Db2 ignores it with a warning, but no Micro Focus page says so, and COBES0003 names a second SQLCA an error); other SQLCA names declared by the program (neither manual speaks of them).
- So implementing the copy is warranted, for SQLCODE and SQLSTATE at level 01 or 77 with the Db2 pictures above.

Searched without result (2026-12-23):

- ibm.com/docs, Db2 13 and 12 (`/docs/api/v1/content/SSEPEK_13.0.0/...`, `/docs/en/SSEPEK_13.0.0/pdf/db2z_13_apsgbook.pdf`, `db2z_13_sqlrefbook.pdf`, the topic URLs): 403 to curl, with and without browser headers.
- web.archive.org (availability API and CDX for `db2z_sqlstandardlanguage`): "Temporarily Offline".
- public.dhe.ibm.com `ps/products/db2/info/vr{11,12,13}/pdf/en_US/db2z_<v>_{apsgbook,sqlrefbook}.pdf`: 404.
- publib.boulder.ibm.com `epubs/pdf/`: `dsnsqo00`, `dsnapo00`, `dsnsqq00`, `dsnapq00`, `dsnsqp03`, `dsnapp03` 404. Found there, besides the two kept: DB2 10 (`dsnsqm00`, `dsnapm00`), DB2 11 (`dsnsqn00`, `dsnapn00`) and Db2 12 editions -00 and -01; the latest Db2 12 editions (-02) were kept.
- Micro Focus pages in `reference/micro-focus/` (all versions) for `STDSQL`, `SQLCADE` and `SQLSTAT`: only GUID-F3AFCCF2 and its English copies; SQLCADE nowhere.
- BKDBDBDATAS003, BKDBDBDATAS004: nothing on pictures of SQLCODE or SQLSTATE.

<a id="mf-cobol-32j"></a>

## Micro Focus: COBOL 3.2 and 3.2J for Solaris (T0238, 2026-12-23)

What was found is in [dialect-versions.md](dialect-versions.md#cobol-32-and-32j). This is where it was looked for. The manuals of 3.2 are English ones that other vendors printed; nothing of the Japanese edition 3.2J was found.

Found:

- typewritten.org, `Manual/Sun/thirdparty/MicroFocus/COBOL_3.2/`: the on-disk notes of Micro Focus COBOL V3.2.20 for Solaris 2.3 on SPARC (`main.1`, `changes.1`, `dun.1`, `early.1`, `earlfeat.1`, `file.1`, `osx.1`, `signals.1`). Kept in `reference/micro-focus/cobol-3.2-sun/`.
- typewritten.org, `Manual/DG/unbundled/DG:UX/MicroFocus_COBOL_3.2.20/`: the same notes for DG/UX, with those of the Toolbox (`tbx_*`) and `coopanim`. Kept in `reference/micro-focus/cobol-3.2.20-dgux/`.
- 3kranger.com, HP's reprint for MPE/iX 5.0. Five books were fetched whole into `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/`; before, only some pages were here:
  - Language Reference, `BB243390047.15064`, 87 pages, Issue 14 April 1994;
  - Language Reference - Additional Topics, `BB243390048.15065`, 71 pages;
  - User Guide, `BB243390049.15066`, 73 pages;
  - Getting Started, `BB243390050.15067`, 52 pages;
  - Compatibility Guide, `BB243390051.15068`, 106 pages.
  - The numbers around them (`BB243390044` to `46` and `52` to `54`) answer 404. There is no COBOL System Reference among them.
- Wayback Machine, `www.microfocus.co.jp/broch.txt` (capture 1999-02-21): the catalogue request form of Micro Focus Japan. It lists "Micro Focus COBOL V3.1J for UNIX", "V3.1J for Windows NT", "V5.0J for Windows 32bit" and others, but no 3.2J.

Searched without result:

- Web searches, in English and Japanese: "Micro Focus COBOL" "3.2J" Solaris; マイクロフォーカス COBOL 3.2J; "COBOL V3.2J" OR "COBOL 3.2J"; "MF COBOL" 3.2 日本語 Solaris; "Sun日本語COBOL"; Micro Focus "COBOL System Reference" 1993/1994. None of them gave a manual or a product page of 3.2J. They found "MF COBOL for AIX V4.1J" (an IBM Japan announcement, whose page now redirects to the IBM Japan home page) and "Micro Focus COBOL V3.1J (Windows 95/NT)" on support.nec-lavie.jp, which answers 403 and is not in the Wayback Machine.
- Wayback CDX of `microfocus.co.jp` up to 2003: product pages only from 2002 (`parev41j.asp`, `parev50j.asp`, `parev61j.asp`, `servex.asp`), manuals only of Net Express (`/manuals/NE`, `/manuals/NE40`).
- `www.microfocus.co.jp/support/manuals.asp`: the domain is now parked. `www.amc.rocketsoftware.co.jp/manuals/` answers 403, as a directory listing.
- typewritten.org, `Manual/Sun/`: under `thirdparty/MicroFocus/` there is only `COBOL_3.2`. The DG/UX folders `MicroFocus_COBOL_3.1.39` and `4.0.5` were already known.
- `reference/micro-focus/object-cobol-4.1/cyadir.htm`: NCHAR and JAPANESE with their default NONCHAR. This is the nearest directive reference of level 10, but of the international product.

What the pages of 3.2 leave open for the version `MF:3.2` (T0240, 2026-12-23):

- The eleventh column of Appendix D has no heading in HP's reprint (`language-reference-81.htm` to `-83.htm`). Its only value, `ER`, is read by the key "MFER Word reserved as part of Early Release syntax".
- `TYPEDEF` (`ER` in Appendix D) and `INVOKED` (`MFER`) are taken as `changes.1` gives them: at MF(10), and with MFOO. The notes say what the shipped release reserves.
- The mapping of file names (`dd_`, `COBDATA`): `changes.1` refers to the COBOL System Reference, which was not found, and the User Guide of the reprint (73 pages) does not describe it. In the run `MF:3.2` goes by its level, 10, which is the procedure of Object COBOL 4.1.

<a id="procobol-include-levels"></a>

## Pro*COBOL: INCLUDE= at more than one level

No page tells whether the folders of INCLUDE= given on the command line add to those of a configuration file or replace them, nor in which order they are searched if they add (T0248, 2026-12-23). So a member is taken only where all three readings give the same file ([input.md](input.md#procobol-include-option)).

- Programmer's Guide 19c: 14.7.24 INCLUDE (GUID-FEDE115B) and 2.3.3.2 Search Paths (GUID-29FE45D4) order only several INCLUDE= "on the command line"; 14.3.1 orders the levels of the value of an option (command line over user and system configuration files); 14.4.3 Configuration Files ("one option, with its associated value or values" a line) says nothing of INCLUDE. The same in 26 (14.8.24).
- Programmer's Guides 8.0.5 to 26 and Precompilers 1.8 (chapter 6): the same INCLUDE text; no "accumulate", "cumulative" or "multiple INCLUDE" about options.
- Getting Started for Windows 8.1.6, 9.0, 9.2, 10.1, 10.2 (2-2 or 2-3): `pcbcfg.cfg` has `include=ORACLE_BASE\ORACLE_HOME\precomp\public`, which lets the provided `.cob` files be included "without an explicit INCLUDE= option at the command line". This fits both readings.
- Pro\*C/C++ Programmer's Guide 9.2, INCLUDE: another precompiler, with `INCLUDE=(path_1,...)` and SYS_INCLUDE; not taken as evidence for Pro\*COBOL.

## Pro\*COBOL: the language and territory of the session (T0249, 2026-12-23)

What Cobaltite does is in [input.md](input.md#the-language-and-territory-of-the-session). This is what was read, and what is still open.

- Database Globalization Support Guide 19 and 23 (`reference/oracle/dl-nls/setting-up-19.html`, `-23.html`): GUID-86A29834 (the components of NLS_LANG; "If the language is not specified, then the value defaults to AMERICAN"; "If the territory is not specified, then the value is derived from the language value"; without `_` the value "is parsed as a language name"), GUID-1344B558 ("If the NLS_LANG parameter is not set, then the server session environment remains initialized with values of NLS_LANGUAGE, NLS_TERRITORY, and other NLS instance parameters"; the same in 9.2 and 10.2), GUID-7ADAF88C (ALTER SESSION overrides them), GUID-372A5104 (equal character sets: no conversion).
- Database Reference 19, NLS_LANGUAGE (GUID-0DD64F19) and NLS_TERRITORY (GUID-161ABCAF), the same in 23 and 26: the instance value "is overridden by a client-side value if the client uses the Oracle JDBC driver or if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined".
- Database Installation Guide 19, GUID-78A71337: "Oracle JDBC maps the default locale of the Java VM ... to the Oracle Database language and territory settings"; JDBC Developer's Guide 19: NLS_LANG "has no effect" on JDBC.
- NLS_LANG FAQ of Oracle (oracle.com, faq-nls-lang): item 5, `.WE8MSWIN1252` gives AMERICAN_AMERICA; item 4, `ITALIAN_.WE8MSWIN1252` gives ITALY; item 7, without NLS_LANG the values of NLS_INSTANCE_PARAMETERS. SQL*Plus User's Guide 19, 11.2 (GUID-EABC3386): the territory of the default language is AMERICA.
- Oracle8i NLS Guide 8.1.5 (1999): "If territory is not specified, the value defaults to America"; from 9.2 on "derived from the language value", and the later manuals win.

Searched without result:

- Which territory each language derives: `setting-up-19/23.html`, `loc-appendix-A-locale-data.html` (lists of languages and territories only, whose names have letters and blanks), Globalization Support Guide 19 "Customizing Locale Data" (Locale Builder names no default), the appendix of 8.1.5, the NLS_LANG FAQ (only ITALIAN, ITALY). So NLS_LANG without a territory is refused.
- Pro\*COBOL Programmer's Guide 19 (datatypes and host variables): nothing on NLS_LANG which is not set. Administrator's Reference 19 for Linux and UNIX: no default of NLS_LANG.
- 404: `19/jjdbc/JDBC-and-globalization-support.html`, `19/nlspg/programming-in-multilingual-environment.html`, `19/lnoci/oci-globalization-support.html`, `19/nlspg/database-globalization-support-guide.pdf`, `19/ladbi/setting-language-preferences-for-client-connections.html`.
- Not checked: the mapping of the locales of Java to languages and territories of Oracle (GDK LocaleMapper); Cobaltite sets the session itself after CONNECT, so it is not used.

<a id="mf-directive-files"></a>

## Micro Focus: files of directives (T0247, 2026-12-23)

`cobol.dir`, `$COBDIR/etc/cobopt` and the files which `DIRECTIVES` and `USE` name are read in the encoding of the sources (`--encoding`), such as Shift_JIS or EUC-JP. Bytes which are no characters of it are an error, never U+FFFD. Test `files_in_the_encoding_of_the_sources` in `crates/cobaltite-rules/src/directives.rs`.

- The manuals call such a file a "standard ASCII text file" (10.2.6.2.3 of cycobc, Server Express 4.0 SP2 in Japanese) and say nothing of other code sets. Its literals (`CONSTANT`, GUID-57C303C9) and comments can have Japanese characters, which the compiler of a Japanese system reads in the code set of the system, as it reads the sources.
- A byte order mark of UTF-8 is not taken away: no page tells that the compiler does so, and the first directive is then not understood.

The name of a file of directives in single quotes, as `USE'name'`, is refused: no page searched takes single quotes for a parameter of a directive, and the message names the pages. Test `names_of_files_in_single_quotes_hrcdrhcdir0x`.

- HRCDRHCDIR0X of Visual COBOL 11.0: a parameter is in double quotes, or in parentheses in their place.
- HHBUCHCOMP0A of Visual COBOL 8.0 and HHBUCHCOMP08 of Enterprise Developer 2.3: double quotes or parentheses; on the command line of UNIX also `=`.
- cycomp and cycobc of Server Express 4.0 SP2: `"parameter"`, `=parameter` and `(parameter)`. Their single quotes are those of the shell around the text of `-C` and around `COBOPT`, which `options_of_cob` already tests.
- Searched: every `reference/micro-focus/**/*.htm*` for a directive name followed by a parameter in single quotes; only JavaScript of the pages matched.
- cyadir of Object COBOL 4.1, Server Express 2.0 and 2.2 SP1: "Parameters for directives are shown in quotation marks (" "), although you can use parentheses instead"; on UNIX also `=`. No page here says that "quotation marks" may be apostrophes for a directive.
- Whether the compiler takes apostrophes as quotes for the parameters of other directives, as `OOCTRL'-W'`, was searched afterwards (T0254): it does not, by any page, and such a directive is refused; see [Micro Focus: quotes of the parameters of directives](#mf-directive-quotes).

A directive of `cobol.dir` which the compiler of the level rejects is passed over at Enterprise Developer 2.1 to 2.3 (levels 16 to 18) and Server Express 4.0 SP2, with the remark `PRT002`; at every other level it is refused. A rejection here is a directive which the books of the level do not have. Tests `rejected_directive_of_cobol_dir_hhbuchcomp09` in `crates/cobaltite-rules/tests/mf_directives.rs` and in `crates/cobaltite-semantics/tests/options.rs`, `directives_of_cobol_dir_itself_hhbuchcomp09` in `directives.rs`.

- Server Express 4.0 SP2 (10.2.6.2.1 of cycobc, Japanese) and Enterprise Developer 2.1, 2.2, 2.2 Update 1 and 2, and 2.3 (HHBUCHCOMP09, Japanese, under `/manuals/ED21/html/` and so on at amc.rocketsoftware.co.jp; 2.3 was already in `reference/`, the others fetched on 2026-12-23): a directive of `cobol.dir` which the compiler rejects is passed over and compilation goes on; one of the command line, or of a file of directives named there, ends it.
- Visual COBOL 3.0 to 11.0 and Enterprise Developer 3.0, 4.0, 6.0, 8.0, 10.0 and 11.0 (HHBUCHCOMP09, Japanese, fetched from amc.rocketsoftware.co.jp on 2026-12-23 into `reference/`): a directive of the command line or of a file of directives which the compiler rejects ends compilation; `cobol.dir` has no exception.
- Not found: the page of Net Express 5.1 to 6.0 (`NX51` answers 404, and the books of Net Express 5.1 WS1 and 6.0 here have no such sentence). English pages of Enterprise Developer 10.0 to 12.0 here mention rejected directives only for COBSQL (CSQL-I-006). So the other products of level 12 (Net Express 4.0 to 5.1, Server Express 4.0 SP1 and 5.0, given as `MF:12` too), levels up to 11 and levels 13 to 15 keep the refusal.
- What counts as a rejection: a directive which the books of the chosen level do not have (`missing_at_level` in `options.rs`: cyadir for level 12, the lists HRCDRHCDIR0W of Enterprise Developer 2.1 to 2.3 for 16 to 18, and the lists of changes for NATIONAL, COMMANDLINELINKAGE and EBCCOLSEQ). The compiler of that level does not know it, so it rejects it.
- What stays refused: a directive which the compiler takes and Cobaltite does not do; a wrong value, as `ALPHASTART"2"`, as the checks of values here follow the pages of later levels, not those of each level; a name in no list here, as no complete list of the names of every level is here; a directive of a file which `cobol.dir` names, as the pages speak only of `cobol.dir` itself.
- Where: `Directives::cobol_dir` (`directives.rs`) marks which directives of the first outside line are in `cobol.dir` itself; `Settings::apply_cobol_dir` and `passes_over_rejected_in_cobol_dir` (`options.rs`) pass them over; the semantics gives the remark `PRT002` (`lint.portability.cobol-dir-rejected`, [lint.md](lint.md)) on the first program.

<a id="mf-directive-quotes"></a>

## Micro Focus: quotes of the parameters of directives (T0254, T0255, 2026-12-23)

A parameter of a directive is in quotation marks `"…"` or parentheses `(…)`; in apostrophes, as `OOCTRL'-W'`, it is refused everywhere: in `$SET`, in `cobol.dir`, in a file of directives and in `-C` of `cob` (`$COBDIR/etc/cobopt`, `COBOPT`). The form `=parameter` is taken only from the options of `cob`, which make it parentheses. APOST and QUOTE do not change this. Tests `parameters_in_apostrophes_hrcdrhcdir0x` (`mf_directives.rs`), `equals_in_options_of_cob_cycomp` and `names_of_files_in_single_quotes_hrcdrhcdir0x` (`directives.rs`).

- Visual COBOL 12.0 (lEF4ca4sYyeWktZC6C4gow) and HRCDRHCDIR0X of 11.0: "Parameters for directives are shown in quotation marks (" "), although you can use parentheses instead unless otherwise stated." The same text is in HRCDRHCDIR0X of Visual COBOL 8.0 (Japanese), in cyadir of Server Express 4.0 SP2 (Japanese) and of Object COBOL 4.1 and Server Express 1.0 to 2.2. The books of Server Express add that on UNIX `=` can be used in their place.
- HHBUCHCOMP08 (`$SET`) of Visual COBOL 8.0 and of Enterprise Developer 2.3 and 3.0 (Japanese): only `"parameter"` or `(parameter)`; "parameter の前に等号 (=) を付けることはできません"; a parameter with spaces needs double quotes (二重引用符).
- 6.5.1 of cycomp, Server Express 4.0 SP2 (Japanese): on the command line of `cob` the forms are `"parameter"`, `=parameter` and `(parameter)`; `cob` maps `=` to parentheses ("cob は等号 … を、かっこを使用する形式 … にマップします"), as in `cob -C assign=external -C flag=ans85 pi.cbl`. In `$SET` or a file of directives the form with `=` cannot be used, only double quotes or parentheses.
- BKCYCYCOBCUSCO of Visual COBOL 8.0 (Japanese), the syntax of the options of `cob`: a whole parameter of an option may be in single or double quotes, and the command line, `cobopt` and `COBOPT` treat them alike. These are the quotes around the text of `-C`, which `options_of_cob` (`directives.rs`) takes. No page says whether `cob` takes away apostrophes inside that text, as in `-C "OOCTRL'-W'"`, so nothing rests on it, and such a directive is refused there too.
- HHBUCHCOMP0A of Enterprise Developer 2.3 (Japanese): files of directives, and `cobol.dir` (HHBUCHCOMP09), have the syntax of directives; it says nothing of apostrophes.
- APOST (HRCDRHCDIR19) and QUOTE change the figurative constant QUOTE and the delimiters of literals, not the syntax of directives (HRCDRHCDIR0X).
- Searched without result: HRCDRHCDIR0W and 0X on microfocus.com (403); the paths `VC23` and `ED23` at amc.rocketsoftware.co.jp (404); post 914 of the Rocket community, which has single quotes only around a whole option, never as `NAME'value'`; a web search.

## Pro\*COBOL: bytes as they are with the character set of the database (T0251, 2026-12-23)

ODPI-C can pass the bytes of host variables as they are: a connection takes the character set of NLS_LANG as its encoding, and then every text in and out is bytes of that set. JDBC has no such way, so Java keeps the refusal of [input.md](input.md#the-same-character-set-as-the-database). The crate oracle has the functions for it (`vendor/oracle/README.cobaltite.md`), and the Rust runtime uses them since T0252. This is what was read.

- ODPI-C (odpi-c.readthedocs.io, `structs/dpiCommonCreateParams.html`): `encoding` "Specifies the encoding to use for CHAR data ... Either an IANA or Oracle specific character set name is expected", `nencoding` the same for NCHAR; the default is `dpiContextCreateParams.defaultEncoding`, which is "UTF-8" when not set (`structs/dpiContextCreateParams.html`). The crate oracle 0.6.3 (`vendor/oracle/src/context.rs`) leaves the default, so Cobaltite connects in UTF-8 today.
- ODPI-C, the texts of a connection in that encoding: the SQL of `dpiConn_prepareStmt` ("as a byte string in the encoding used for CHAR data", `functions/dpiConn.html`), the user name and password, `dpiQueryInfo.name` (the column names), `dpiBytes.ptr` of CHAR values, and `dpiErrorInfo.message`, whose `encoding` "For OCI errors ... is the CHAR encoding used when the connection was created" (`structs/dpiErrorInfo.html`). `dpiVar_setFromBytes` takes the bytes as given (`functions/dpiVar.html`).
- The crate oracle 0.6.3 reads all of these as UTF-8 (`String::from_utf8_lossy` in `src/lib.rs` and `src/sql_value.rs`, `str::from_utf8` for CLOBs in `src/sql_type/lob.rs`) and has no setter for `encoding`. Passing bytes needs a patch: the encoding of the connector, statements from bytes, CHAR values and CLOBs as bytes, error messages and column names as bytes.
- The database's character set is known only after CONNECT (T0249's session block), but the encoding is fixed when ODPI-C connects. So the connection must take the character set of NLS_LANG always, as Pro\*COBOL's OCI does; with a different database character set Oracle then converts, not Cobaltite's tables.
- JDBC Developer's Guide 19, 4.4.3 "Class oracle.sql.CHAR" (GUID-CFA6BCB6): "All Oracle JDBC drivers handle all character data in the Java UCS2 character set. Using the oracle.sql.CHAR does not prevent conversions between the database character set and UCS2 character set"; GUID-98B72A83: "oracle.sql.CHAR is not an exact representation of the data in Oracle format. oracle.sql.CHAR is constructed from java.lang.String". Chapter 19 "Globalization Support": NLS_LANG "has no effect". So JDBC gives no bytes of the database for CHAR data; only SQL which casts to RAW (UTL_RAW) would, and that changes the statement. T0292 measured otherwise for a CHAR in the set of the database ([below](#jdbc-bytes)).
- A JA16SJIS database for the tests: gvenzl/oracle-free (the image of `tools/oracle-db.sh`) has a database made in advance and no setting of its character set (its README has none). oracle/docker-images, `OracleDatabase/SingleInstance/dockerfiles/23.26.0/Containerfile.free`, builds Oracle Free from the RPM of download.oracle.com, and its `createDB.sh` puts `ORACLE_CHARACTERSET` (default AL32UTF8) into `CHARSET` of `oracle-free-26ai.conf` before `oracle-free-26ai configure` makes the database. So `-e ORACLE_CHARACTERSET=JA16SJIS` on the first start of that image gives one. Tried on 2026-12-23 (T0253): `tools/oracle-db.sh` with `COBALTITE_ORACLE_CHARSET=JA16SJIS` builds it from commit e8be1c6e0738 with the RPM 23.26.4 (`--build-arg INSTALL_FILE_1`), and NLS_DATABASE_PARAMETERS then has NLS_CHARACTERSET JA16SJIS; tests/oracle-sjis runs against it.

<a id="jdbc-bytes"></a>

## Pro\*COBOL in Java: the bytes of CHAR and VARCHAR2 through JDBC (T0292, 2026-12-23)

The Oracle JDBC driver can keep the bytes, although its guide says that all character data goes through UCS2. It does so at a database in AL32UTF8, not at one in JA16SJIS (T0293, below). An `oracle.sql.CHAR` in the character set of the database is sent with its bytes as they are, and `getBytes` and `getCHAR` give the bytes of a column. Since T0292 the Java runtime sends the bytes of host variables this way, and since T0314 it gets those of CHAR data by `getBytes`; statement texts with such codes are still refused at a database of the set of NLS_LANG ([input.md](input.md#the-same-character-set-as-the-database)).

- Read: JDBC Developer's Guide 19 and 23 (`reference/oracle/jdbc-{19,23}-developers-guide/`), the same text in both.
  - 4.4.3 "Class oracle.sql.CHAR" (GUID-CFA6BCB6): all drivers handle character data in UCS2, and CHAR "does not prevent conversions"; its only use is "character data in the form of raw bytes encoded in an Oracle Globalization Support character set".
  - 19 "Globalization Support" (GUID-CE02B998): NLS_LANG has no effect; other character sets need orai18n.jar.
  - Neither says what `getBytes` of a CHAR column gives, nor whether `setCHAR` converts a CHAR in the set of the database.
- Measured with Oracle Database Free 23.26.4 (AL32UTF8 database) and ojdbc11 23.26.2 and 23.26.4 (test `jdbc_keeps_the_bytes_of_the_set_of_the_database`, cobaltite-cli tests/oracle.rs):
  - `setCHAR` of `new CHAR(X'8790', AL32UTF8)`, bytes which are no UTF-8, stores 87,90 (DUMP). `getBytes` and `getCHAR().getBytes()` give X'8790', `getString` U+FFFD U+FFFD.
  - `setBytes` on a VARCHAR2 binds a RAW, which the database stores as the hexadecimal characters `8790`.
  - A CHAR of another set goes through UCS2: `setCHAR` of `new CHAR(X'8790', JA16SJIS)` and of X'81E0' both store U+2252 (e2,89,92); X'ED40' and X'FA5C' both U+7E8A; X'85' is refused (ORA-17154). Without orai18n.jar a JA16SJIS CHAR is refused (ORA-17056). On the client, `new CHAR("≒", JA16SJIS)` has X'81E0'.
- Measured at a JA16SJIS database (T0293, port 1522 of `tools/oracle-db.sh`, Oracle Database Free 23.26.4, ojdbc11 23.26.4; test `jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6`, cobaltite-cli tests/oracle_sjis.rs): the driver keeps no bytes there.
  - Without orai18n.jar a JA16SJIS CHAR is refused (ORA-17056), also at a database of that set.
  - With it, `setCHAR` of a JA16SJIS CHAR converts through the characters: X'8790' and X'81E0' are both stored as 81,e0, X'ED40' as fa,5c.
  - `getBytes` and `getCHAR().getBytes()` give the column in UTF-8 (X'E28992' for 81,e0, X'E7BA8A' for fa,5c), with orai18n.jar or without, so Java cannot tell X'8790' from X'81E0' in a column.
  - So `setChars` (T0292) and the fetch by `getBytes` (T0314) keep the bytes only at a database in AL32UTF8. Used (T0323): Java takes the driver to keep them only at AL32UTF8 (`CobolDatabase.DRIVER_KEEPS`, the only set measured to); at a database in JA16SJIS it sends and gets texts as characters and refuses what would differ from `run`, and each program of tests/oracle-sjis does what `run` does or is refused in Java.
- Used (T0292): at a database of the set of NLS_LANG, Java binds the text of a host variable whose bytes are not ASCII as an oracle.sql.CHAR of those bytes (`Bind.sent`, `setChars` in `CobolDatabase.java`). Its log writes these bytes, and the text of a statement with its codes, as the log of ODPI-C does (`dynamic_text_with_other_codes_in_java_guid_372a5104`). Still refused there: codes in the texts of statements, and host variables in blocks of PL/SQL.
- Used (T0314): `getBytes` of CHAR, VARCHAR2 and LONG columns, of the texts of RETURNING (`getReturnResultSet`) and of OUT bind variables of blocks and CALL (`CallableStatement.getBytes`), as `Value.chars`; tests/oracle/samecharset-bytes.cbl checks each against `run` on 1521 (AL32UTF8).
- Searched for the text of a statement as bytes (T0314): the JDBC Developer's Guide 19 and 23 (`reference/oracle/jdbc-*`, chapters 4 and 19) have only `prepareStatement` and `prepareCall` with a `java.lang.String`, and say that all drivers handle character data in UCS2 (GUID-CFA6BCB6); no form of the text in bytes, so codes in it stay refused at a database of the set of NLS_LANG.

<a id="plane16-ja16sjis"></a>

## Pro\*COBOL: characters which JA16SJIS does not have (T0289, 2026-12-23)

Oracle converts a character which JA16SJIS does not have, also one of the private use planes 15 and 16, to the replacement character X'8148'. Cobaltite's table does the same, so no refusal is kept for these planes.

- Searched first: the Database Globalization Support Guide 19 and 23 give no mapping of JA16SJIS (Table A-4 only names the set), and no conversion of supplementary characters to it.
- Measured on Oracle AI Database 26ai Free 23.26.4 (gvenzl/oracle-free:23-slim, AL32UTF8, NCHAR AL16UTF16), 2026-12-23:

| Character | `UTL_I18N.STRING_TO_RAW(UNISTR(..), 'JA16SJIS')` | `CONVERT(TO_CHAR(..), 'JA16SJIS', 'AL32UTF8')` |
| --- | --- | --- |
| U+100041 (plane 16) | 8148 | 81,48 |
| U+F0000 (plane 15) | 8148 | |
| U+1F600 (emoji) | 8148 | |
| U+0E01 (Thai, BMP) | 8148 | |
| U+3042 (control) | 82A0 | |
| U+E000 (BMP private use) | F040 | |

- `TO_CHAR` of the plane-16 character gives X'8148' too, so the conversion from AL16UTF16 through the database set gives the same.
- Test: `characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104` (sql/oracle.rs) repeats this through the connection in JA16SJIS and checks Cobaltite's table against it.

<a id="two-code-characters"></a>

## Micro Focus and IBM: one character with two codes in names, REPLACING and literals (T0281, 2026-12-23)

A character with two codes in Shift_JIS, such as ≒ at X'8790' (NEC row 13) and X'81E0' (JIS X 0208), or 纊 at X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension), counts as two different characters. This holds in user-defined words, in the matching of COPY REPLACING and REPLACE, and in compile-time comparisons of alphanumeric and DBCS literals. The manuals compare representations, not characters. No page names the two codes themselves. For national literals the result is not known, because the manuals do not say which table converts them.

- User-defined words, Micro Focus (HRLHLHDBCS01S007, Enterprise Developer 2.1 in English and Visual COBOL and Enterprise Developer 3.0 to 11.0 in Japanese; `lhdbcs01` of Server Express 5.1 WrapPack 2): "Where a character exists in both the DBCS and SBCS character sets, its DBCS and SBCS representations will not be regarded as equivalent." The word is thus its representation, as in the case of one character with two codes in DBCS.
- REPLACING and REPLACE, Micro Focus (HRLHLHCOMP02 and HRLHLHCOMP03, Enterprise Developer 2.1): text matches "if, and only if, the ordered sequence of text-words ... is equal, character for character". Case is folded only for "the COBOL character set", not for DBCS letters (HRLHLHCOMP02: "each lower-case letter is equivalent to the corresponding upper-case letter as specified for the COBOL character set").
- DBCS and NCHAR relation conditions, Micro Focus (HRLHLHDBCS0ZU902 and HRLHLHEDBC0T): "the collating sequence used is based on the numeric values of the bit patterns representing the characters, interpreted as if they were binary numbers"; "No conversion, editing, or de-editing is done".
- Alphanumeric comparisons, Micro Focus (HRLHLHPDF60C): by "a specified collating sequence of characters", the native one unless PROGRAM COLLATING SEQUENCE names another.
- National literals, Micro Focus (HRLHLHCLANU014F003): the run-time value "results from converting the compile-time value of the literal to its runtime equivalent". The table is not named, so whether X'8790' and X'81E0' give the same UTF-16 is not stated. SOURCE-ENCODING (GUID-8D8BB85B) and RUNTIME-ENCODING (GUID-12D27CD2) do not name it either.
- IBM Enterprise COBOL 6.4 Language Reference: DBCS user-defined words, "DBCS-encoded uppercase and lowercase letters are not equivalent" (page 12); "DBCS comparisons ... The comparison is based on the binary collating sequence of the hexadecimal values of the DBCS characters" (page 277); REPLACE, "equal, character for character" (page 702). Source is EBCDIC with the CCSIDs of table 47 of the Programming Guide 6.4 (CODEPAGE, page 354), where the Shift_JIS pair does not arise.
- IBM COBOL for Linux on x86 1.2: DBCS comparisons are binary unless COLLSEQ(LOCALE) (Language Reference, "DBCS comparisons", page 250); the compile-time locale gives the code page of the source, such as IBM-943 (Programming Guide, chapter 10, pages 199 to 202). With COLLSEQ(LOCALE) the order is the locale's, which no page here describes for this pair.
- GnuCOBOL 3.2 (`cobc -std=default`, `mf` and `ibm`, run on 2026-12-23; evidence for GnuCOBOL only): `'≒'` at X'8790' and at X'81E0' compare unequal; REPLACE and COPY REPLACING with one code do not match the other; data-names that differ only in the code are two names.

Searched without result:

- `reference/micro-focus/**/*.htm*` (all versions, Japanese and English) for 外字, 機種依存, NEC 選定, IBM 拡張, 同一の文字, Windows-31J, MS932, CP932, IBM-943 and SJIS: only USAGE pages (機種依存性) and tools that save copybooks as SJIS (MDCLGEN, GUID-9F3D1A75).
- The directives NCHAR (HRCDRHCDIR4J), JAPANESE (HRCDRHCDIR8V), DBCS (HRCDRHCDIR2I) and DBCHECK (HRCDRHCDIR2H) of Visual COBOL 11.0: DBCHECK checks that a DBCS literal has valid 16-bit characters; none speaks of two codes.
- "Shift-JIS 文字エンコード" (GUID-5DA8A03E, under the deployment of JVM COBOL; ED110, VC80, VC100 and VC110 at amc.rocketsoftware.co.jp give the same page; saved in `reference/micro-focus/t0281/`): platforms "may support different Shift-JIS character sets"; nothing on equality. The microfocus.com address of it (`10252761.microfocus.com/documentation/cobol/30pu12/`) does not resolve.
- "サポートされている国別コード" (HHDATHCONF03, VC110 and VC30 at amc.rocketsoftware.co.jp): MFCODESET tables for EBCDIC and ASCII conversion at run time, not the compiler.
- The Japanese PDFs of Net Express 5.0 (`reference/micro-focus/net-express-5.0-ja`): pdftotext gives no readable Japanese, so they were not searched.
- The Japanese Language Reference of Enterprise COBOL 6.1 (SC43-3031-04): pdftotext gives no readable Japanese either.
- Two web searches (Japanese and English) for Micro Focus and NEC or IBM extended characters: only IBM's pages on IBM-943 and IBM-932 and general pages on Shift_JIS.

## NULL as an argument of CALL, and SQLROWIDGET in the default context (T0023, 2026-12-23)

GnuCOBOL takes `NULL` as an argument of `CALL`, except with `-std=cobol85` and `xopen`, and passes a null address for it; RM/COBOL allows it without telling what it passes; the manuals of Micro Focus, IBM, Fujitsu, Hitachi, ANSI 1985 and ISO allow it nowhere in the format which Cobaltite has. Pro\*COBOL's `NULL` for the default context of `SQLROWIDGET` is that null address, and its guide gives 0 `BY VALUE` for compilers without it ([compatibility.md](compatibility.md#null-as-an-argument-of-call), [input.md](input.md#sqlrowidget)).

- Pro\*COBOL Programmer's Guide 10.2, 4-26 and 4-27 (the same in 26ai, 4.8.1): "To use the default context, pass the figurative constant NULL as the first parameter in the call to SQLROWIDGET", and "If your compiler does not allow using the figurative constant NULL in a CALL statement, you can declare a variable with picture S9(9) COMP VALUE 0 and use that with the BY VALUE clause": what the routine gets is a null address.
- Micro Focus, HRLHLHPDF804 (the CALL statement) of Visual COBOL and Enterprise Developer 4.0 to 11.0 (Japanese, `reference/micro-focus/*/HRLHLHPDF804.html`): "literal-3, literal-4 および literal-5 は、表意定数であってはならない", the literals of BY REFERENCE, BY CONTENT and BY VALUE in the syntax diagram (GUID-53ED6D97 of 11.0). Enterprise Developer 2.1 and Server Express 6.0 (English): "Literal-1, literal-2, and literal-3 cannot be a figurative constant". The same page: OMITTED "is equivalent to passing a null address", "identical to BY VALUE 0".
- Micro Focus, HRLHLHCLANU014F004 (figurative constants) of Visual COBOL 11.0: NULL and NULLS are figurative constants, for pointers which hold no address.
- IBM Enterprise COBOL for z/OS 6.4 Language Reference, CALL statement, pp. 318 to 322: BY REFERENCE takes no literal; literal-2 of BY CONTENT "A figurative constant (except ALL literal or NULL/NULLS)"; literal-3 of BY VALUE a numeric literal, ZERO, one character or a single-byte figurative constant (SPACE, QUOTE, HIGH-VALUE, LOW-VALUE). COBOL for Linux on x86 1.2 Language Reference (SC28-3117-01): the same.
- Fujitsu NetCOBOL 12.2 Language Reference (B1WD-3477-04ENZ0), 6.4.6: BY REFERENCE and BY VALUE take identifiers; literal-2 of BY CONTENT "must be a nonnumeric literal, hexadecimal nonnumeric literal, or national nonnumeric literal".
- ISO/IEC 1989 CD 1.2 (2009), 8.4.2.10.2: NULL "may be used only as a sending operand in an INITIALIZE or a SET statement; as an argument in a program-prototype format CALL statement, a function-prototype format function activation, or a method invocation; or in a pointer-or-object-reference relation condition". There it "references a data item of category data-pointer that contains the null address" (8.4.2.10.3).
- GnuCOBOL 3.2, measured with cobc on 2026-12-23: `CALL 'CALLEE' USING NULL R`, `BY REFERENCE NULL`, `BY CONTENT NULL` and `NULLS`, with `-std=default`, `mf`, `ibm`, `cobol2014` and `rm`: the called program finds `ADDRESS OF` its parameter NULL. `BY VALUE NULL` makes C with `*(NULL)` which gcc refuses ("invalid use of void expression"), except with `-std=rm`. The GnuCOBOL manual shows `call "CBL_GC_HOSTED" using null "argc"`.
- Hitachi COBOL2002 言語 拡張仕様編 of 04-70 (3021-3-605-60), 16.3.2 (CALL with BY VALUE), syntax rule 3: a constant BY VALUE is an alphanumeric or numeric constant or ZERO; no NULL. Corrected by T0024 (2026-12-23): 25.4.5 of the same book allows NULL as the constant BY VALUE, and 25.1.4 (e) as well; only BY REFERENCE and BY CONTENT take none ([hitachi-call-constants](#hitachi-call-constants)).
- RM/COBOL Language Reference Manual, second edition (version 12): NULL "may only be used in VALUE clauses associated with a pointer data item, in relation conditions involving another pointer item, in the USING phrase of the CALL statement, ..." (p. 26); a literal without a phrase is passed BY CONTENT (p. 282); the format of CALL has BY REFERENCE and BY CONTENT, no BY VALUE, and OMITTED operands "have a null address" (p. 281); "A pointer is a 24-byte structure that includes address, offset, and length fields", implementation-dependent (p. 145). What a NULL passed BY CONTENT holds in those 24 bytes is not told, so it is not supported.
- IBM Enterprise COBOL for z/OS 6.4 Programming Guide, "Testing for OMITTED arguments", p. 567: "you can test whether an argument was passed as OMITTED by comparing the address of the corresponding parameter to NULL"; the Language Reference only says "Indicates that no argument is passed".
- ANSI X3.23-1985, 4.2.2.2.3 (IV-10): the figurative constants are ZERO, SPACE, HIGH-VALUE, LOW-VALUE, QUOTE and ALL literal (and symbolic characters); there is no NULL.
- GnuCOBOL 3.2, more runs of the same program with cobc on 2026-12-23: `-std=mvs`, `gcos`, `cobol2002`, `bs2000`, `acu`, `realia` and `mf-strict`: the null address (`NONE ABCD`, for `acu` and `realia` with `DISPLAY ... UPON SYSOUT`, as their `DISPLAY` opens the terminal). `-std=cobol85` and `xopen`: "'NULL' is not defined, but is a reserved word in another dialect". `-std=ibm-strict`: `USING NULL R` passes the null address, `BY CONTENT NULL` is "syntax error, unexpected Identifier, expecting CONTENT or REFERENCE or VALUE", as IBM's page has it; Cobaltite has no rules for `ibm-strict`.
- `compile --dialect gc` refused `01 MY-ROWID SQL-ROWID.` ("not supported: 01 MY-ROWID SQL-ROWID."): with GnuCOBOL each item without a VALUE gets a first value, and the handles of Pro\*COBOL, which are pointer items, went to the clearing with SPACE or ZERO, which a pointer cannot take, instead of starting null as pointers do. A defect of Cobaltite, fixed in crates/cobaltite-ir/src/lower.rs (`is_sql_handle`); the guide gives these items no VALUE (G 10.2, 4-12, E-7).

<a id="bms-namel-dbcs"></a>
## CICS BMS: NAMEL of a field with DBCS characters (T0295, 2026-12-23)

NAMEL, the length subfield of an input field, counts bytes here, also in a field of DBCS characters. This is inferred from LENGTH and GINIT: no page gives the unit of the length subfield in a DBCS field (the Guide speaks of "characters" without one), and every page that gives a unit for the field counts bytes.

- CICS TS 5.3 Application Programming Reference (SC34-7402-00), DFHMDF `LENGTH`: "specifies the length (1-256 bytes) of the field" (p. 940); `GINIT`: "the length must be even and is the number of bytes in the string (that is, not the number of DBCS characters)" (p. 939); `SOSI`: SO and SI "both occupy a single screen position" (p. 944).
- CICS TS 5.3 Application Programming Guide (SC34-7401-00), "Formatted screen input": "The length subfield tells how many characters were sent. A 3270 terminal sends only non-null characters" (p. 817). It does not speak of DBCS fields; the input subfield is the field of `LENGTH` bytes.
- Enterprise Developer 11.0 (Japanese), BMS painter messages, CASXB0012E: "When PS=8, LENGTH= must be even" (`reference/micro-focus/enterprise-developer-11.0-ja/CASXB0000-CASXB0019-JUMP-OFF.html`): a field of pure DBCS characters has its length in bytes.

Searched without result:

- SC34-7402-00 and SC34-7401-00 for DBCS, double-byte, SOSI, PS and "length subfield": nothing on the unit of the L subfield in a DBCS field.
- CICS/MVS 2.1.2 Application Programmer's Reference (SC33-0512-1, 1991) for DBCS, SOSI and "length field": the SOSI operand only.
- `reference/micro-focus/**` for DFHMDF pages with DBCS, SOSI or PS=8 (31 pages with DFHMDF): only the painter's DBCS property page (GUID-74BC8833, GUID-76F77551), SOSI of the terminal type (HRMTRHCSDS08) and the CASXB messages.

<a id="procobol-sql-text-not-nls"></a>

## Pro\*COBOL: SQL text when the source encoding is not the NLS_LANG set (T0301, 2026-12-23)

Pro\*COBOL does not convert the SQL text from the encoding of the source: Oracle's pages take the statement to be in the client character set of NLS_LANG, and Pro\*COBOL has no option which names an encoding of the source. With NLS_LANG in UTF8 or AL32UTF8 a source with characters above ASCII is outside what Pro\*COBOL supports. For the other pairs of sets no Pro\*COBOL page says what happens. Host variables are taken as bytes of the NLS_LANG set and converted by Oracle.

- **Pro\*COBOL and Unicode.** "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code." (Programmer's Guide 11.1, B28428-03, 4-30; the same in 11.2 to 23; 19, 4.9, GUID-E8EED541; 26, 4.10). Japanese 19: 「ロケールにUTF8を設定する場合は、ASCIIコードのみを使用してソース・コードを記述する必要があります」. Not in 8.0.5 to 10.2. The page says "locale", not NLS_LANG; the name UTF8 is the Oracle name of the set.
- **The statement is in the client character set.** "Being part of a SQL or PL/SQL statement, the text of any literal, with or without the prefix N, is encoded in the same character set as the rest of the statement. On the client side, the statement is in the client character set, which is determined by the client character set defined in NLS_LANG, or specified in the OCIEnvNlsCreate() call, or predefined as UTF-16 in JDBC. On the server side, the statement is in the database character set." and "When the SQL or PL/SQL statement is transferred from client to the database server, its character set is converted accordingly." (Database Globalization Support Guide 19, E96349-17, "NCHAR String Literal Replacement", GUID-50BE1BB8; the same in 10.2, B14225-02, and in the 23 page, G43222-10).
- **Other product, Pro\*C/C++.** "Pro*C/C++ does not use the Unicode OCI API for SQL text. As a result, embedded SQL text must be encoded in the character set specified in the NLS_LANG environment variable." (Globalization Support Guide 19, "Pro*C/C++ Programming with Unicode", GUID-302CBDBC; the same sentence in 9.2, A96529-01, and 10.2, B14225-02, and in the 23 page). The Globalization Support Guides of 9.2, 10.2, 19 and 23 do not name COBOL anywhere; that Pro\*COBOL's SQLLIB does the same is an inference.
- **NLS_LANG labels, it does not convert.** "The character set defined with the NLS_LANG parameter does NOT CHANGE your client's character set. It is used to let Oracle know what character set you are USING on the client side, so Oracle can do the proper conversion." (Oracle, NLS_LANG FAQ, faq-nls-lang). "When these settings are the same, Oracle Database assumes that the data being sent or received is encoded in the same character set as the database character set, so character set validation or conversion may not be performed. This can lead to corrupt data if the client code page and the database character set are different" (Globalization Support Guide 19, GUID-372A5104).
- **Host variables.** The table of 4.9.7 "Working With New Options" gives the "character set of host variables" of PIC X as NLS_LANG, or NLS_NCHAR with CHARSET_PICX=NCHAR_CHARSET when NLS_NCHAR is set (Programmer's Guide 19, GUID-1AEFC772). CHARSET_PICX: "the PIC X bind or define buffer is converted according to server-side Database Character Set" (19, 14.7.4, GUID-580951D4; CHARSET_PICN 14.7.5, GUID-974C52A4). No page converts a host variable from the encoding of the source; a VALUE literal is what the COBOL compiler made of the source bytes.
- **Options.** The options of chapter 14 (19: ASACC to XREF, CHARSET_PICX, CHARSET_PICN, NLS_LOCAL, PICX, PICN_ENDIAN) have none for the encoding of the source; NLS_LOCAL is about blank padding of multibyte host variables (14.7.35). Pro\*COBOL has no NLS_CHAR (that is Pro\*C).
- **Searched without a result.**
  - Programmer's Guides 8.0.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2, 19 and 26 (PDF in `reference/oracle/`) and the Japanese HTML of 19, for NLS_LANG, Globalization, character set, Unicode, code page, source, convert: only the pages above. 4.8 "Globalization Support" (GUID-77DA3012) says the set of NLS_LANG "specifies the encoding scheme used for the terminal"; 4.9.2 (GUID-B1D97B84) only gives the form N'...'.
  - Globalization Support Guide 19, "Supporting Multilingual Databases with Unicode" (https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/supporting-multilingual-databases-with-unicode.html): nothing on precompilers.
  - OCI Programmer's Guide 19, "OCI Programming Basics" and "Statement Functions" (`lnoci/OCI-programming-basics.html`, `lnoci/statement-functions.html`): OCIStmtPrepare2 gives the statement text and its length, no character set.
  - The 26 URL of "Programming with Unicode" (`.../26/nlspg/programming-with-unicode.html`) answers the same bytes as the 23 URL.
  - Web searches, 2026-12-23: "Pro*COBOL NLS_LANG source code character set embedded SQL text Shift-JIS" and 「Pro*COBOL ソースコード 文字コード NLS_LANG 埋込みSQL 変換 SJIS UTF8」: only the Programmer's Guides, Micro Focus pages on COBLANG and the NLS_LANG FAQ. My Oracle Support needs a login and was not tried.
- **Where the pages are.** Saved in `reference/oracle/dl-nls/`: `programming-with-unicode-19.html`, `-23.html`, `-10.2.htm`, `-9.2.htm` and `faq-nls-lang.html` (from https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html, the same for 23, https://docs.oracle.com/cd/B19306_01/server.102/b14225/ch7progrunicode.htm, https://docs.oracle.com/cd/B10501_01/server.920/a96529/ch6.htm and https://www.oracle.com/database/technologies/faq-nls-lang.html).
- **What this means for Cobaltite.**
  - Never convert the SQL text from the encoding of the source to the NLS_LANG set: no page does it.
  - NLS_LANG UTF8 or AL32UTF8 and a statement with a character above ASCII from a source in another encoding: refuse, citing GUID-E8EED541 (and GUID-302CBDBC).
  - Other pairs (for example a source in EUC and NLS_LANG JA16SJIS): the statement is taken as bytes of the NLS_LANG set (GUID-50BE1BB8), so sending the source bytes labeled as that set is what the pages describe, but a text which is not valid in that set is not described anywhere; refusing non-ASCII statement text whenever the two sets differ is the safe reading.
  - Host variables: the bytes as they are, labeled as the NLS_LANG set (GUID-1AEFC772), as T0251 does.

<a id="characters-written-as-another"></a>

## Characters whose code decodes to another one: ¥, ‾, − and the ISO-2022-JP half-width katakana (T0313, 2026-12-23)

Cobaltite writes no code for a character whose code from the encoder decodes to another character: ¥ (U+00A5), ‾ (U+203E) and − (U+2212) in Shift_JIS and EUC-JP, − and the katakana of half width in ISO-2022-JP ([input.md](input.md#characters-written-as-another)). No COBOL manual speaks of these characters; the encoding standards do.

- WHATWG Encoding Standard, version of 2026-12-21 (`reference/whatwg/encoding-standard.html`), 12.3.2 "Shift_JIS encoder": "If codePoint is U+00A5 (¥), then return byte 0x5C. If codePoint is U+203E (‾), then return byte 0x7E. … If codePoint is U+2212 (−), then set it to U+FF0D (－)." 12.1.2 "EUC-JP encoder" has the same three steps. The decoders (12.1.1, 12.3.1) return an ASCII byte as its code point, so X'5C' is U+005C and X'7E' U+007E; X'817C' and X'A1DD' are U+FF0D (index jis0208).
- The same standard, 12.2.2 "ISO-2022-JP encoder": ¥ and ‾ are X'5C' and X'7E' of the Roman state (JIS X 0201), which its decoder reads back as ¥ and ‾; − is set to U+FF0D there too, and a katakana of half width (U+FF61 to U+FF9F) to the code point of index ISO-2022-JP katakana, a katakana of full width of JIS X 0208 (ｱ to ア, U+30A2), as the state has no JIS X 0201 katakana.
- Microsoft CP932 to Unicode table 2.01 of 1998-04-15 (unicode.org `Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT`, `reference/unicode/vendors/CP932.TXT`): 0x5C is U+005C, 0x7E U+007E, 0x817C U+FF0D; U+00A5, U+203E and U+2212 are in no row.
- The Java runtime already had the codes of its decoder only (`Cobol.codesOf`, used by `bytesIn` and the names of the class library), so it refused the three while `encode_with` of cobaltite-core wrote X'5C', X'7E' and X'817C' (found by T0311). Core was changed; the bytes of Rust and Java now agree.
- Not used: the obsolete JIS X 0208 Shift_JIS table of unicode.org (`OBSOLETE/EASTASIA/JIS/SHIFTJIS.TXT`), which reads X'5C' as ¥ (JIS X 0201 Roman), as Cobaltite decodes Shift_JIS by the WHATWG standard, the mapping of CP932; a code is written only where the decoder Cobaltite uses gives the character back.

<a id="mf-backspace-replace-mode"></a>

## Micro Focus: Backspace in replace mode of an ACCEPT field (T0309, 2026-12-23)

In Micro Focus (Adis), Backspace in replace (overtype) mode moves the cursor back one character and puts there a character popped from the restore buffer: the characters which were typed over come back, the last one typed over first. It is not the value which the field had at that position when the `ACCEPT` began, and not the prompt character. An empty buffer, or a character not valid in the field, gives a space, or a zero in a numeric field. This is the default; option 2 of the ADISCTRL setting "Auto-restore during backspace in replacement editing mode" gives spaces instead.

- **Backspace Character.** "Moves the cursor to the unprotected character position logically preceding the current one, pushes the character there into the retype buffer and replaces it with one popped from the restore buffer. When in insert mode, removal is achieved by moving the remaining characters in the field along one position and popping a character from the overflow buffer to occupy the gap at the end." and "In either case, if the relevant buffer is empty or the next character is not valid for the field, a space or zero (according to type of field) is used." (Server Express 4.0 SP2, "Configuring Your Keyboard", Standard Adis Key Functions, `uikeyc.htm`; the same in Japanese as 機能 14：文字のバックスペース in Visual COBOL 11.0 and 8.0, BKCICIADISS043, 「その文字を再入力用のバッファーにプッシュし、復元用のバッファーから取得した文字に置き換えます」.)
- **What else fills the restore buffer.** Delete Character "Pushes the character currently under the cursor into the restore buffer" (not in numeric fields); Clear to End of Field and Clear Field push the characters they clear; Clear Screen empties the restore and retype buffers (same page). An insert which pushes a character off the end puts it in the overflow buffer (Insert Single Character, same page).
- **The setting.** "Auto-restore during backspace in replacement editing mode. Specify the action of the Backspace key in free-format fields, when in replacement editing mode": 1 "Auto-restore is enabled. Previously overtyped characters are restored, as characters are deleted. This is the default."; 2 "Auto-restore is disabled. Deleted characters are replaced by spaces." (Server Express 4.0 SP2, "Configuring Enhanced ACCEPT and DISPLAY", `uiadcf.htm`; the same in Object COBOL 4.1 `uiadcf.htm`; in Japanese 置換編集モードでのバックスペース中の自動復元 in Visual COBOL 11.0 and 8.0, BKCICIADCFS023.)
- **A number.** PIC 9(5) holding 00000: typing 1, 2, 4 gives 12400, then Backspace 12000 (Server Express 4.0 SP2, "Adis", `uiadis.htm`). The same page: "Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields", which T0320 takes to mean that Backspace and the clears work in them as in texts.
- **Not said.** Only the setting says that typing over pushes the old character into the restore buffer; how many characters the buffers hold; whether moving to another field empties them (only Clear Screen is named). Retype Character "Pops a character from the restore buffer", although Backspace pushes into the retype buffer; Visual COBOL 11.0 has the same wording (復元用のバッファー), so this stays unclear.
- **Other vendors, as context only.**
  - RM/COBOL 12 User's Guide, p. 213 (field editing keys) and p. 382 (TERM-INPUT, BACKSPACE): a destructive backspace, described without regard to replacement or insertion mode, which deletes the character left of the cursor, moves the rest left and puts the prompt character (a space without PROMPT) at the right end.
  - Hitachi COBOL2002 使用の手引 手引編 (3021-3-602-50), 12.2.2 キーの機能, p. 256: BackSpace 「現在カーソルが位置づけられているカラムの入力を取り消し，カーソルが左に 1 カラム移動します」, without saying what is left there; 3021-3-602-30 and -40 have the same list.
  - GnuCOBOL: measured with cobc 3.2 in [tools/screens](../tools/screens/README.md), as in [compatibility.md](compatibility.md#the-screen-of-gnucobol); not measured again here.
- **Searched without a result.**
  - `reference/micro-focus/**` (all editions, en and ja) for "replacement mode", "replace mode", "overtype", "insert mode", "auto-restore", "restore buffer", "retype buffer", 置換編集, 自動復元, 復元バッファ, 再入力バッファ: only the pages above; the English pages of Visual COBOL 10.0 and 11.0 here do not include the Adis books; Net Express 3.0 and 3.1 `fhdfed.htm` and Server Express 5.0 `rhsqst13.htm`, `rhsqus03.htm` are about editors and SQL tools.
  - Visual COBOL 11.0 ja BKCICIADCFS023 was not in `reference/`; fetched from https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/BKCICIADCFS023.html (200, the same bytes as the 8.0 copy).
  - ACUCOBOL-GT 8.1.3 Reference Manual, the nine Fujitsu PDFs and the other Hitachi PDFs in `reference/`: no Backspace.
- **What this means for Cobaltite.** Until T0320, `run` with `--dialect MF` put back the character which the field had at that position when the `ACCEPT` began, which differed after Delete or a clear, after typing over at places reached with cursor keys, and in insert mode. Since T0320 it keeps the restore and overflow buffers as above; the readings taken where the pages are silent, and what is refused, are in [compatibility.md](compatibility.md#the-screen-of-micro-focus).

<a id="procobol-orasfnmc-bytes"></a>

## Pro\*COBOL: the bytes of the file name in ORASFNMC (T0319, 2026-12-23)

No Pro\*COBOL page says in which bytes ORASFNMC holds the file name. Cobaltite takes the bytes of the name in the encoding of the source, as a literal has them, cut before a character, and marks the field not known where a character has no code or more than one ([input.md](input.md#the-oraca)).

- **What the Guide says.** "This string field holds the filename. At most, the first 70 characters are stored." and ORASFNML "holds the length of the filename stored in ORASFNMC" (Programmer's Guide 19, E96466-02, 8.4.5.9, 8-23); PIC X(70) in Figure 8-3 (8-20). Japanese 19 (F16159-02, `error-handling-and-diagnostics.html`): 「先頭から最長70文字分が保存されます」.
- **Why not NLS_LANG.** The name is that of the precompiled file, which only the generated program has when SQLLIB fills the ORACA; no data of the database is involved, and no page converts the program's own data to NLS_LANG.
- **Searched without a result.** Programmer's Guide 19 (English PDF and Japanese HTML): "ORASFNM", "filename", "file name", "INAME", "NLS_LANG"; no word on the generated code that holds the name, nor on its encoding.

<a id="acu-window-characters"></a>

## Micro Focus: the characters and colours of the window syntax of ACUCOBOL-GT (T0034, 2026-12-23)

The manuals of ACUCOBOL-GT tell how the colours of `DISPLAY WINDOW` count for the statements in the window, but not which characters draw `BOXED`, `DISPLAY LINE`, `DISPLAY BOX` and `SHADOW`: those are left to the terminal and to settings of the ACUCOBOL-GT run-time system, which Micro Focus does not have. The characters stay refused ([compatibility.md](compatibility.md#the-screen-of-micro-focus)).

- **Micro Focus.** "the line-drawing set of the terminal" or "equivalent ASCII characters" (BKUIUIWNSYS003F001 to F003 of Visual COBOL 11.0; uiwnsy of Server Express 4.0 SP2). Nothing on the look of a shadow, nor on what the colours of a window do to later statements.
- **Characters, ACUCOBOL-GT 8.1.3 Reference Manual.**
  - BOXED: "The terminal's line drawing set is used to draw the box. If the terminal does not have a line drawing set, hyphens and vertical bar characters are used." (DISPLAY WINDOW, BOXED Phrase 2, p. 6-148). Corners are not named.
  - DISPLAY LINE and DISPLAY BOX: "drawn using the best mode available on the display device", with "the appropriate intersection character" (General Rules 1 and 2, pp. 6-155, 6-158).
  - ACCEPT FROM SCREEN returns the segments as the codes X"01" to X"11"; its technical note converts them with INSPECT to " -|+++++++++|-|- " (pp. 6-95, 6-96). That is an example for the program, not what the run-time system draws.
- **Characters, ACUCOBOL-GT 8.1.3 Appendices.** DOS_BOX_CHARS gives the 13 segments of the Windows console run-time system, by default 196 179 218 191 192 217 193 195 194 180 197 223 220 when CODE_SYSTEM is not set (H-58, H-59); V23_GRAPHICS_CHARACTERS the codes of old UNIX run-time systems (H-184). No list for the terminals of UNIX.
- **Shadow.** "The way the shadow is displayed is determined by the SHADOW-STYLE setting of the SCREEN option in your runtime configuration file" (SHADOW Phrase, p. 6-151). The SCREEN option is in section 4.4.2 of the User's Guide (Appendices, H-137), which is not among the 8.1.3 books in the Wayback Machine. W$PALETTE says only that colours 1, 8, 9 and 16 "affect the rendering of window shadows" (Appendices, I-336).
- **Colours.**
  - COLOR of DISPLAY WINDOW: "These colors are used whenever the window is erased and as default colors for future ACCEPT and DISPLAY statements"; a colour not given is inherited from the current window (COLOR Phrase 1 and 2, pp. 6-148, 6-149).
  - HIGH, LOW and STANDARD "set the default intensity for any future ACCEPT/DISPLAY statements made to this window" (p. 6-149).
  - REVERSED "exchanges the window's foreground and background colors. This will affect every ACCEPT and DISPLAY statement in the new window" (p. 6-148). What happens to a colour or REVERSE-VIDEO given in such a statement is not said.
  - COLOR Phrase of the common screen options: a colour not given is "the corresponding default for the current subwindow" (rule 3, p. 6-26); its table has white 256 for the background (p. 6-25), where the page of Micro Focus has 25 (BKUIUIWNSYS003F003, also uiwnsy of Server Express 4.0 SP2).
  - WINDOW_INTENSITY, by default 1, makes the runtime use the intensity of COLOR in DISPLAY WINDOW (Appendices, H-198); Micro Focus has no such setting, and its page says the attributes of COLOR are "actioned".
- **Decided (T0330, 2026-12-23).** Executed as these pages say: the colours and the intensity of a window are those of its erasing and the defaults of its statements, inherited by a window in it; REVERSED exchanges the colours of every statement in the window, those it gives too ("every ... statement"). Refused: REVERSE-VIDEO and any intensity in a reversed window, and in WITH COLOR reverse video, underline, blink and a white background (25 or 256). See [compatibility.md](compatibility.md#the-screen-of-micro-focus).
  - Why the rules of ACUCOBOL-GT apply: Micro Focus calls the syntax that of ACUCOBOL ("Your COBOL system provides some support for ACUCOBOL windowing syntax", uiwnsy of Server Express 4.0 SP2; the book "ACUCOBOL-GT window syntax", BKUIUIWNSY of Visual COBOL 11.0). Where the pages of Micro Focus say otherwise, they win: 0 in WITH COLOR is the default run-time system attribute, white on black (BKUIUIWNSYS003F003; uidatt of Server Express 4.0 SP2), not the colour of the current window (p. 6-26, rule 3).
- **Searched without a result.**
  - ACUCOBOL-GT 8.1.3 User Interface Programming (Book 2): graphical controls only (BAR, FRAME, border styles), no characters of windows in text mode.
  - The extend release notes 9.0 to 10.2 in `reference/acucobol/`: BOXED only for entry fields (ECN-4274 of 9.2.3; 9.2.1).
  - The Wayback Machine list of `supportline.microfocus.com/documentation/books/acu/813/`: as PDFs only the Reference Manual, the Appendices and User Interface Programming.
- **Downloaded.** `reference/acucobol/acucobol-gt-8.1.3-appendices.pdf`.

<a id="ibm-6-5-manuals"></a>
## IBM Enterprise COBOL 6.5: the manuals and what changed from 6.4 (T0013, 2026-12-23)

Of Enterprise COBOL for z/OS 6.5 (2025), `reference/ibm/` now has the Migration Guide in English (GC27-8715-04, 31 May 2026 update) and the Language Reference in Japanese (© 1991, 2025), both from the Wayback Machine. The English Language Reference (SC27-8713-04) could not be had by a program. The reserved words are the same as in 6.4; three context-sensitive words were added.

- **Where the files came from.** `publibfp.dhe.ibm.com/epubs/pdf/igy6lr50.pdf`, `igy6mg50.pdf` and `igy6pg50.pdf` answer 404 (the names of 6.4 were `igy6lr40` and so on). `www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`, `mg.pdf`, `pgmvs.pdf`, `download/cobolv6r5_en.zip` and `Local_build_files/pdfversion.html` answer curl with an "IBM notice" page (HTTP 403). The IBM Support page "Enterprise COBOL for z/OS documentation library" (`ibm.com/support/pages/node/611415`) lists these addresses and SC27-8713-04 for the Language Reference.
- **Wayback Machine, 2026-12-23.** It has `docs/en/SS6SG3_6.5/pdf/mg.pdf` (2026-06-07), `pgmvs.pdf`, `msg.pdf` and `Ent_COBOL_zos_6_5_LPS.pdf`, and of `docs/ja/SS6SG3_6.5/pdf/` the files `lrmvs.pdf` (2026-06-08), `mg.pdf`, `pgmvs.pdf`, `cg.pdf`, `perfguide.pdf` and `msg.pdf`. It has no English `lrmvs.pdf`, under `SS6SG3_6.5` or `SS6SG3_6.5.0`, nor the zip of the documentation. The Japanese `mg.pdf` under 6.5 is the Migration Guide of 6.4 (GC27-8715-03, 2022) and was not kept. The Programming Guide was not fetched.
- **The summaries of changes stop at 6.4.** The "Summary of changes" of the 6.5 Migration Guide (pp. xvi-xvii) and of the 6.5 Language Reference online (`SS6SG3_6.5/lr/rlsummvs.html`, read with a web fetch) list 6.4 and its PTFs only. What 6.5 added is on the page "What's new in Enterprise COBOL for z/OS 6.5 and COBOL 6.5 with PTFs installed" (`SS6SG3_6.5/new/sum.html`, read with a web fetch).

What 6.5 added to the language, with the pages of the Japanese Language Reference (2025):

- `TYPEDEF` and `TYPE` clauses, user-defined types (p. 65; `TYPEDEF` p. 242, `TYPE` pp. 243-244). `TYPEDEF ... STRONG` and pointers restricted to a type came with PTF PH73209 (September 2026) and are only online.
- Qualification from the highest level down with `::`, as in `Move space to A::B::C` (pp. 49-50, 69-76), also of index names, as in `Set mytab2::idx1 to 7` (p. 79).
- `OPTIONAL` after `BY REFERENCE` in `PROCEDURE DIVISION USING` (pp. 267, 269) and the omitted-argument condition `data-name-1 IS [NOT] OMITTED` (p. 291).
- `COUNT BYTES identifier-11` in `JSON GENERATE` (pp. 379, 383).
- Two optional arguments of `FUNCTION ULENGTH` (pp. 669-670).
- VSAMDB files, JSON documents in VSAM (pp. 142-146 and the statements of files).
- Only online, PTFs after the Japanese edition: the directives `PUSH` and `POP` (PH73031), `MOVE` and comparisons of UTF-8 with numeric items (PH69556).
- Compiler options, not syntax: `ARCH(15)`, `ARCH(10)` removed, `ARCH(11)` the default; the same for `TUNE` (Migration Guide p. 187); `SMARTBIN(NAMES|NONAMES)`; `ADATA(EMBEDDED|SEPARATE)` (PH70635); `TERM(SOURCELINE)` (PH72005). `cjbuild` no longer prefixes "LIB" to a DLL written to a data set (Migration Guide p. 189).

Reserved words, 6.4 against 6.5:

- **The table of reserved words did not change.** The 61 potential reserved words and the 52 standard-only words of the 6.4 Language Reference (SC27-8713-03, Table 83, pp. 761-778) are the same as on the 6.5 page "Reserved words" (read with a web fetch). In the Japanese 6.5 Language Reference (pp. 773-787) the rows read have the same columns; the 49 rows whose word was printed in a font that pdftotext does not read without the CMap are as many as the words of 6.4 it lacks.
- **`TYPEDEF` stays a potential reserved word** in 6.5, though 6.5 has the clause: Japanese Language Reference p. 786, the page online, and the Migration Guide, where `TYPEDEF` and `::` are RFD, "reserved for future development" (Appendix B, pp. 295 and 298). `TYPE`, `OPTIONAL` and `OMITTED` were reserved in 6.4 already. `STRONG` is not in the table.
- **Context-sensitive words.** 6.4 (Table 84, p. 779) has 18. The Japanese 6.5 edition (p. 788) adds `IGNORING` (`JSON PARSE`); the page online adds `CODEPAGE` (`ENCODING` phrase) and `STRONG` (`TYPEDEF` clause) too. `CODEPAGE` and `IGNORING` are in the syntax of the 6.4 edition already, without being listed.

Searched without a result: the English 6.5 Language Reference at the addresses above and in the Wayback Machine under the locales en, de, zh, es, it, ko, pt-br and zh-tw (for fr the archive was offline).

<a id="national-items-of-other-dialects"></a>

## Other dialects: national, DBCS and PIC U items (T0042, 2026-12-23)

The manuals of NetCOBOL, COBOL2002, ILE COBOL, ACUCOBOL-GT, RM/COBOL, the ISO drafts and Enterprise COBOL 6.4 answer which encoding national, DBCS and `PIC U` items take; the conclusions are in [compatibility.md](compatibility.md#national-and-dbcs-items-of-other-dialects). Two points stay unclear.

- **Read in `reference/`, with an answer.**
  - NetCOBOL: Language Reference 12.2 (B1WD-3477-04ENZ0), 1.2.3.4, 1.2.4, 4.2.3.4, 5.4.4, 5.4.9 and 6.3.4; User's Guide V13.0 Windows (B1WD-3698-01Z0), 6.2.3, 6.2.4, 6.3, A.3.14, A.3.36, A.3.42 and M.4.1.
  - COBOL2002: 言語 拡張仕様編 04-70 (3021-3-605-60), 1.2, 1.2.1, table 1-1, 1.6.4, 1.6.5, 24.3.5 and 25.5.1; 使用の手引 手引編 (3021-3-602-50), chapter 27.
  - ILE COBOL Language Reference 7.3 (SC09-2539-09), pp. 7–11, 34, 180, 186 and 240.
  - ACUCOBOL-GT 8.1.3 Reference Manual (p. 5-52) and Appendices (B-10, B-11, H-44, H-107); release notes of extend 9.0 to 10.2 (ECN-4363 of 10.1).
  - RM/COBOL 12 Language Reference (pp. 124, 140) and User's Guide (p. 374).
  - ISO/IEC FCD 1989:2001 and CD 1.2 of 2009, 8.1.1.
  - Enterprise COBOL 6.4 Language Reference, pp. 7–8, and Programming Guide, CODEPAGE, pp. 353–354; for the refusal of `PIC U` (T0333) the Language Reference, pp. 176 (4 bytes a character), 195 (`DYNAMIC LENGTH`) and 207 (`BYTE-LENGTH`).
  - ANSI X3.23-1985 (FIPS PUB 21-2), 5.9.4, p. VI-29: five categories of data, none national (T0333).
- **Downloaded.** NetCOBOL V12.2 User's Guide Linux(64), J2UL-2305-03Z0, from resources.global.fujitsu (200, a PDF), for the default of `ENCODE` on Linux; saved as `reference/fujitsu/j2ul-2305-03z0.pdf`. The same file at software.fujitsu.com and www.fujitsu.com/jp answered with a Vercel security checkpoint page instead of the PDF, and the Wayback Machine had no capture (`2024id_`).
- **Searched without a result.**
  - ACUCOBOL-GT: the 8.1.3 Reference Manual and Appendices for "national", "PIC N", "DBCS", "double-byte", "UTF-16": no national item. extend-acucobol 9.2.5 pages at www.microfocus.com (BKRFRFDATAS043, BKUSUSCOMPUS2.2.10) redirected and then answered "Access Denied"; a web search found no page of docs.rocketsoftware.com on national items of ACUCOBOL-GT.
  - RM/COBOL 12: Language Reference and User's Guide for "national", "PIC N", "unicode", "UTF-16": only the terminal DBCS of TERM-ATTR.
  - COBOL2002: the national space without `-UniObjGen` and without `-JPN,V3JPNSpace` is given only by the example in 24.3.5, under an option that also names `-CompatiV3`; 1.2.1 and table 1-1 give it only for `-UniObjGen`. The encoding of `PIC N` in the EUC environment of AIX is not given (25.5.1 lists only functions). The 標準仕様編 is not in `reference/` (see [Hitachi: 標準仕様編](#hitachi-functions) above).
  - Hitachi and Fujitsu: no `PIC U` in any of their manuals in `reference/`.

<a id="ja16sjis-round-trip"></a>

## Pro\*COBOL: the codes of JA16SJIS where tables of Shift-JIS differ, and bytes which are none (T0328, 2026-12-23)

At a database in JA16SJIS with NLS_LANG in JA16SJIS, Oracle keeps every byte, also those which are no character, and `run` and compiled do the same; Java gets what the server converts to UTF-8, so it refuses what it cannot know, but it cannot see a first byte dropped at the end of a text.

- Searched first, Database Globalization Support Guide 19 (E96349-17), saved in `reference/oracle/dl-nls/`:
  - Table A-4 "Recommended ASCII Database Character Sets" (GUID-9529D1B5): JA16SJIS is "Shift-JIS 16-bit Japanese", MB, ASCII, UDC; JA16SJISTILDE "The same as JA16SJIS except for the way that the wave dash and the tilde are mapped to and from Unicode". The 23 guide says the same.
  - "Character Sets" of Appendix A (GUID-344E34CA): "Oracle Database does not document individual code page layouts"; the repertoire and code points are in Oracle Locale Builder. So the mapping of X'815F', X'817C', X'8191', X'8192' and X'81CA' is not in any guide; it was measured (`sql/nls.rs`, T0251).
  - "Character Sets with User-Defined Characters" (GUID-EB114CE0): Shift-JIS has 1880 code points for user-defined characters, X'F040' to X'F9FC' (Table 12-1), and JA16SJIS has 1880 (Table 12-2); "User-Defined Character Cross-References Between Character Sets" (GUID-F40ADCD2): "the Shift-JIS UDC value F040 and the IBM Host UDC value 6941 are mapped to the same Unicode PUA value E000".
  - "Data Conversion for Thin Drivers", Table 7-6 (Programming with Unicode, GUID-B53EF51C): for CHAR data of a database whose set is not US7ASCII, WE8ISO8859P1, WE8DEC or WE8MSWIN1252, "conversion between the UTF-16 encoding of a Java string and UTF-8 happens in the thin driver. Then, conversion between UTF-8 and the database character set happens in the database server."
- Measured on Oracle AI Database Free 23.26.4 in JA16SJIS (port 1522 of `tools/oracle-db.sh`), each code put in by `UTL_RAW.CAST_TO_VARCHAR2` and from a host variable, then fetched (tests/oracle-sjis `round-*`, `invalid-*`):

| Bytes | Stored | `run`, compiled | JDBC getString | Java |
| --- | --- | --- | --- | --- |
| 8160 815F 817C 8191 8192 | the same | the same | U+301C U+FF3C U+FF0D U+FFE0 U+FFE1 | the same bytes |
| F040 F9FC | the same | the same | U+E000 U+E757 | the same bytes |
| 81CA | 81CA | 81CA | U+FFE2 | refused: also X'EEF9', X'FA54' |
| 8540 | 8540 | 8540 | U+FFFD U+0040 | refused |
| 81AD | 81AD | 81AD | U+FFFD | refused |
| 8220 | 8220; 82 from a host variable, which strips the blank (PICX=VARCHAR2) | the same | U+FFFD | refused |
| EAA7 | EAA7 | EAA7 | U+4953 | refused |
| 4182 | 4182 | 4182 | U+0041 | X'4120': not yet |
| 82 | 82 | 82 | NULL | not yet |

- The characters which JDBC gets are those of `sql/nls.rs`, which were taken by UTL_I18N: CP932 and JA16SJIS agree on all codes tested but X'8160'.
- The defect: the server drops a first byte of JA16SJIS at the end of a text when it converts to UTF-8, and gives NULL for one alone, which Java cannot see in the value it gets; the column Java above is as T0328 found it. Queries now get the stored bytes from the server (T0337) and texts of host variables go as RAWs in `UTL_RAW.CAST_TO_VARCHAR2` (T0350), so `invalid-*` are the same in Java as in `run`, and `JAVA_NOT_YET` of tests/oracle_sjis.rs is empty. RETURNING and what a block gives back in a host variable come as their bytes too (DUMP, UTL_RAW.CAST_TO_RAW, T0353); LONG columns, columns of cursor variables, host tables which a block gives back and CALL with a text, which no wrap reaches, are refused, as the driver gives them only as characters ([java.md](java.md)).
- Tests: `two_codes_of_one_character_in_ja16sjis` and `jdbc_gets_what_the_server_converts_guid_b53ef51c` (apps/cobaltite-cli tests/oracle_sjis.rs).

<a id="hitachi-call-constants"></a>

## Hitachi COBOL2002: constants as arguments of CALL (T0024, 2026-12-23)

The CALL statement of the 標準仕様編 (10.8.4) is still not to be had, but 25.4.5 of the 拡張仕様編 says which constants CALL takes: `BY CONTENT` and `BY VALUE`, not `BY REFERENCE`, and `NULL` only `BY VALUE`. The earlier reading, constants only `BY VALUE` and no `NULL` (16.3.2), was wrong. Conclusion: [compatibility.md](compatibility.md#constants-as-arguments-of-call-in-cobol2002).

- **Found.**
  - 言語 拡張仕様編 of 04-70 (3021-3-605-60), 25.4.5 "CALL 文の引数指定の拡張", p. 502: `定数3` under `BY CONTENT`, `定数4` under `BY VALUE` in the format; syntax rule 1 "定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる"; general rule 3: `定数3` is received `[BY REFERENCE]`, "(a) 英数字定数：指定した定数と同じ長さの項目 (b) 数字定数／表意定数 ZERO：4 バイトの 2 進項目 (c) 浮動小数点定数：USAGE COMP-2 の項目". It refers to "標準仕様編 10.8.4 CALL 文".
  - The same text in 25.4.5 of 3021-3-605-40 (p. 426) and -50 (p. 503), 26.4.5 of 3020-3-D45-Q0 (2017; PDF and HTML page GD450550 with figure ZU352700.GIF) and 24.4.5 of 3020-3-D45-J0 (2013; HTML page GD450532, the same figure redrawn).
  - 25.1.4 表意定数（POINTER 項目）, general rule 1 (e): NULL can be written as "CALL 文，INVOKE 文の BY VALUE に指定する定数" (04-70 p. 484; 26.1.4 of -Q0, GD450535; 24.1.4 of -J0, GD450517).
  - 使用の手引 手引編 3021-3-602-50, 17.1.3 (2) "CALL 文での定数指定の引数", pp. 345-346, the same in -30 and -40: "数字定数，および ZERO は 4 バイトの 2 進形式", "浮動小数点数字定数は，倍精度浮動小数点形式", "AIX(32)，Linux(x86)の場合，NULL はポインタ（4 バイト 2 進形式）", "AIX(64)，Linux(x64)の場合，NULL はポインタ（8 バイト 2 進形式）"; table 17-1 says which receiving items each constant may have, `NULL` index, address and pointer items. It speaks of `BY VALUE` only and names no Windows size for `NULL`.
  - The other pages of 3020-3-D45-Q0 which name 10.8.4 add only: floating-point items in USING (6.8.2 (3)), items of 19 to 38 digits (21.9.5, 21.11.2), dynamic-length items (22.6.2), OLE objects (18.4 (2)), program names (26.1.6), `NULL` (26.1.4) and constants with leading underscores under `-UscoreStart` (26.4.6). 使用の手引 cites 10.8.4 (3) only for exceptions in CALL.
- **Searched without a result**, for 10.8.4 itself:
  - `reference/hitachi/` (the seven COBOL2002 PDFs), all text, for "10.8.4": only the references above.
  - Web searches, 2026-12-23: "COBOL2002 言語 標準仕様編 CALL文 10.8.4", "site:itpfdoc.hitachi.co.jp COBOL2002 CALL文 BY CONTENT 定数", "\"標準仕様編\" COBOL2002 日立 CALL文 PDF", "日立 COBOL85 言語 マニュアル CALL文 itpfdoc", "itpfdoc.hitachi.co.jp manuals link cobol_CDRM": only editions of the 拡張仕様編, 使用の手引 and ユーザーズガイド.
  - https://itpfdoc.hitachi.co.jp/manuals/link/cobol_CDRM3203A0/, the files of a CD-ROM: only `WUSERS2/c3D4290.PDF` (使用の手引 手引編 3000-3-D42-90, 2011, UNIX; its text layer has no usable Japanese) is known; the folder answers 302 to a listing which answers 401. Guessed names (`WUSERS1`, `WUSERS3`, `WLANG`, `WSTD`, `WEXT`, `WGRAM`, `WREF` and others, with `c3D40`…`c3D45` + `90`): 404. Wayback CDX for `itpfdoc.hitachi.co.jp/manuals/link/`: only that PDF and `WUSERS2.epub` under `cobol_CDRM3203A0`.
  - PDFs of 3000-3-D40, D41, D43 and D44 (editions 10 to 90 and A0 to M0) under https://itpfdoc.hitachi.co.jp/manuals/3000/: 404.
  - The searches of 2026-12-17 and -18 for 標準仕様編 ([hitachi-functions](#hitachi-functions)) were not repeated.
- **Downloaded.** `reference/hitachi/3020-3-d45-j0/` and `3020-3-d45-q0/`: the HTML pages above with their figures and the contents page GD450001.
- **What this means for Cobaltite.** Done in T0339: `calls.numeric-literals = "hitachi"` takes constants `BY CONTENT` and refuses them `BY REFERENCE`, and `calls.null-arguments = "pointer-by-value"` takes `NULL` only `BY VALUE`, with 25.4.5 as the reason ([compatibility.md](compatibility.md#constants-as-arguments-of-call-in-cobol2002)). Table 17-1 was then read from the rendered pages 345-346 of 3021-3-602-50, as its text layer has no Japanese.

<a id="ibm-numcheck-arith-extend-gnucobol-callfh-remove"></a>

## IBM NUMCHECK with ABD and ARITH(EXTEND) floating point, GnuCOBOL CALLFH and REMOVE (T0047, 2026-12-23)

`NUMCHECK` with `ABD` stays refused, for binary and for zoned or packed items; floating point with `ARITH(EXTEND)` is executed only where the manual makes it that of `ARITH(COMPAT)`. For GnuCOBOL, `CALLFH` alone and `CALLFH"EXTFH"` are accepted, other handlers and `REMOVE` stay refused ([compatibility.md](compatibility.md#options-in-the-source)).

- **NUMCHECK, what is told.** Programming Guide of 6.4 (SC27-8714-03), "NUMCHECK", pp. 388-392: checks of "sending data items", before the data is used in each statement; ZON, PAC, BIN (code "similar to ON SIZE ERROR", not COMP-5), ALPHNUM, LAX, MSG and ABD; checks found invalid at compile time give "a compile-time error-level message" and "the check is removed regardless of whether MSG or ABD is in effect"; "There may be fewer messages at higher OPT levels" (p. 389). "Checking for incompatible data", pp. 53-54: the class test also checks signs against NUMPROC.
- **NUMCHECK, Migration Guide of 6.4 (GC27-8715-03).** p. xl (changes of 6.3): "invalid data found at compile time will produce a compile-time error message and the check will be removed"; p. 172, the same; PH08642 on p. xli (redundant checks removed, some done at compile time), PH11667 (BIN with TRUNC(BIN)). The IGZ message of the abend is not named.
- **NUMCHECK, not told.** Whether a subscript, a reference modifier, an operand of DISPLAY or of a comparison, the object of OCCURS DEPENDING ON, PERFORM TIMES or VARYING, SET or GO TO DEPENDING ON is a "sending data item"; which checks the compiler finds at compile time and removes. Searched: the Programming Guides of 6.4 and 6.2 (SC27-8714-01), the Language Reference of 6.4 (no NUMCHECK), the Migration Guides of 6.4 and 6.5 (GC27-8715-04), the Performance Tuning Guide of 6.4 (SC27-9202-02, p. 22: "IS NUMERIC class tests ... whenever a numeric data item is used as a sender").
- **ARITH(EXTEND), what is told.** Programming Guide of 6.4, pp. 794-800, "Intermediate results and arithmetic precision" and "Floating-point data and intermediate results": in extended mode single precision "if all receivers and operands are COMP-1 data items and the expression contains no multiplication or exponentiation operations", long precision if they are COMP-1 or COMP-2 with at least one COMP-2 and no such operations, "in all other cases, extended precision"; in compatibility mode single precision on the same condition and long precision otherwise. So those two cases are computed alike with either option, which Cobaltite executes.
- **ARITH(EXTEND), not told.** How many hexadecimal digits each extended-precision operation keeps and how it rounds to them; how many digits a fixed-point receiver gets ("Conversions and precision" has 9 for COMP-1 and 18 for COMP-2 only); the results of the floating-point functions in extended precision. Searched as above; the Principles of Operation (SA22-7832-13) describes the instructions, not which ones the compiler uses.
- **GnuCOBOL CALLFH, measured with cobc 3.2** (Windows MSYS2 build): `cobc -C` with `$SET CALLFH`, `CALLFH"EXTFH"`, `CALLFH(EXTFH)`, `CALL-FH "EXTFH"` and `>>SET CALLFH"EXTFH"` generates no `cob_extfh_*` call, as without it, and so does `-fcallfh=EXTFH`; `CALLFH"MYFH"` and `CALLFH"extfh"` call that program for each OPEN, WRITE, READ and CLOSE (`cob_extfh_open (MYFH, …)`), and linking fails without it. `NOCALLFH` does not undo an earlier handler. The GnuCOBOL 3.2 manual has only "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module"; the test suite (`run_file.at`) compiles with `-fcallfh=EXTFH` "back to our own EXTFH entry point" and with a C handler `TSTFH`.
- **GnuCOBOL REMOVE, measured with cobc 3.2.** Any `$SET REMOVE` ("TITLE", (TITLE), a word which is not reserved; `-std=default`, `mf`, `ibm`) ends cobc with status 127 and no message on Windows, and with "unknown (signal)" and a floating point exception on Linux (EC2 build). The manual does not describe REMOVE (only `-fno-reserved=word`); `syn_misc.at` calls the form valid, in a test whose compile fails for other lines.

<a id="jdbc-stored-bytes-ja16sjis"></a>

## Pro\*COBOL in Java: a JDBC way to the stored bytes of CHAR data at a JA16SJIS database (T0334, 2026-12-23)

No setting of the thin driver gives the stored bytes of CHAR data at a JA16SJIS database. The server can give them: `UTL_RAW.CAST_TO_RAW` around each CHAR and VARCHAR2 column of the query returns every stored byte, X'4182', X'82' and X'8790' included.

- Searched, Oracle Database JDBC Developer's Guide 19:
  - 21.2.3 "About Defining Column Types", Table 21-1 (GUID-4E1011BD): a CHAR or VARCHAR2 column can be defined as CHAR or VARCHAR only, not as a binary type. `defineColumnType` is deprecated since 12.1.
  - 19 "Globalization Support" (GUID-CE02B998) and 4.4.3 "Class oracle.sql.CHAR" (GUID-CFA6BCB6), already in `reference/oracle/jdbc-19-developers-guide/`: no property that sets the character set of the client.
  - The Javadoc of `oracle.jdbc.OracleConnection`, 19 and 23: no documented property for the character set of the client. The class has the property `JDBCDriverCharSetId`, which is not in the Javadoc.
- Searched for the server side: PL/SQL Packages and Types Reference 19, UTL_RAW, "CAST_TO_RAW Function" (GUID-E837A246): "The data itself is not modified in any way, but its datatype is recast to a RAW datatype". Also SQL Language Reference 19:
  - DUMP (GUID-A05793C9): `start_position` and `length` select bytes of the internal representation.
  - SUBSTR (GUID-C8A20B57): SUBSTRB counts bytes.
  - SELECT (GUID-CFA006CA): `subquery_factoring_clause` with a list of column aliases.
- Measured on Oracle AI Database Free 23.26.4 in JA16SJIS (port 1522), with ojdbc11 23.26.4, without and with orai18n.jar:

| Way | X'4182' | X'82' | X'8790' |
| --- | --- | --- | --- |
| getBytes, getBinaryStream, getAsciiStream | 41 | NULL | E28992 (UTF-8) |
| defineColumnType VARBINARY, BINARY, RAW | 41 | NULL | E28992 |
| property `JDBCDriverCharSetId=832` | ORA-17056 without orai18n.jar; 41 with it | | |
| `UTL_RAW.CAST_TO_RAW(col)` | 4182 | 82 | 8790 |
| `UTL_I18N.STRING_TO_RAW(col)`, `DUMP(col, 16)` | 4182 | 82 | 8790 |

- Limits of the server route, measured:
  - A RAW has at most 2000 bytes in SQL: CAST_TO_RAW of a longer value is ORA-06502, and so is UTL_RAW.SUBSTR over it.
  - SUBSTRB turns half a character at either end into a blank, so the value cannot be cut in pieces with it: X'8790' across byte 2000 comes back as X'20' twice.
  - `DUMP(col, 16, start, length)` gives exact bytes. Its text is cut silently at 3996 characters, so at most about 1300 bytes per call. A start beyond the end gives NULL.
  - A CHAR column comes with its blanks, NULL stays NULL, and a NUMBER becomes its text.
- A query of unknown columns can be wrapped as `WITH W (C1, …, Cn) AS (<query>) SELECT …, UTL_RAW.CAST_TO_RAW(Ci), … FROM W`. Its columns come from `getMetaData` before execution, as the runtime already does for DATE and RAW. Measured:
  - It works with two columns of one name, `SELECT *`, a WITH of the query's own, UNION ALL, ORDER BY (the rows keep the order), FETCH FIRST, and bind variables.
  - FOR UPDATE inside the WITH is ORA-00907. After the outer query it works.
- More of the wrap, measured on both databases (ports 1521 and 1522) with a probe of T0337, 2026-12-23:
  - FOR UPDATE OF a column of the tables after the outer query is ORA-00904; OF its alias (Ci) works. NOWAIT, SKIP LOCKED, and ORDER BY inside the WITH with FOR UPDATE after it work.
  - A LONG column passes through the WITH. A CURSOR expression in the WITH is ORA-22902.
  - DUMP of NULL is the text `NULL`; the bytes are hexadecimal in lower case without a leading zero (`Typ=1 Len=2: a,41`).
  - `getPrecision` gives 10 for VARCHAR2(10 BYTE) and VARCHAR2(10 CHAR) alike, so the bytes of a column are not known from it.
  - Pinned by tests/oracle-sjis `raw-long`, `raw-cursor`, `raw-dynamic` and `raw-forupdate`; `raw-forupdate` checks with NOWAIT from a second connection which rows a join FOR UPDATE OF locks in `run`, which Java refuses.
- Blocks, RETURNING and sending, measured:
  - `RETURNING UTL_RAW.CAST_TO_RAW(col) INTO ?` gives the bytes; so does CAST_TO_RAW inside a block.
  - An OUT bind of a VARCHAR2 registered as VARBINARY is read as hexadecimal (ORA-06502).
  - Bytes sent with `setBytes` to `UTL_RAW.CAST_TO_VARCHAR2(?)` are stored unchanged: X'8790', X'4182' and X'82'.
- Test: `jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246` (apps/cobaltite-cli tests/oracle_sjis.rs, probe tests/jdbc/SjisRaw.java). The Java runtime takes this route for the CHAR and VARCHAR2 columns of queries since T0337 (`CobolDatabase.raw`).

<a id="ja16sjis-first-byte"></a>

## Pro\*COBOL: a first byte of JA16SJIS without its second (T0335, 2026-12-23)

Oracle converts a first byte of JA16SJIS which has no second byte by one rule for all 55 first bytes: before a byte which cannot follow it both are one U+FFFD, at the end of the text it is dropped, alone the text is NULL. `sql/nls.rs` does the same, but refuses one alone and one before blanks at the end.

- Searched first: the Database Globalization Support Guide 19 says nothing of bytes which are no character of a multibyte set, and Oracle "does not document individual code page layouts" (GUID-344E34CA). `sql/nls.rs` took the mappings with UTL_I18N (T0251), which gives an error for a first byte at the end, so it refused it as not known.
- T0328 measured the conversion of the server to UTF-8 for the JDBC thin driver at the database in JA16SJIS (Table 7-6, GUID-B53EF51C): X'4182' is A, X'82' NULL, X'8220' one U+FFFD ([above](#ja16sjis-round-trip)).
- Measured here what Pro\*COBOL gets: OCI with NLS_LANG in JA16SJIS sends host variables to Oracle AI Database Free 23.26.4 in AL32UTF8 (port 1521 of `tools/oracle-db.sh`), and the stored bytes are read with RAWTOHEX (tests/oracle `sjisend`, `sjislead`, `sjiscut`):

| Bytes of the host variable | Stored | For |
| --- | --- | --- |
| X'41' and a first byte | 41 | each of the 55 first bytes |
| a first byte, a byte X'00' to X'3F', X'7F', X'FD' to X'FF', and A | EFBFBD41 | all 3740 (55 × 68) |
| X'85', X'86', X'EB', X'EC' or X'EF', which are no character of their own, such a byte, and A | EFBFBD, the byte (EFBFBD for X'FD' to X'FF'), 41 | all 340 |
| X'82' in `PIC X(1)` | NULL | |
| X'8220' in `PIC X(2)` | NULL: the blank is taken away first (PICX=VARCHAR2, 10.2, 14-25), then X'82' is dropped | |
| X'82A082' | E38182 | also from a block of PL/SQL |

- Refused in `sql/nls.rs`, with these measurements in the message: a first byte alone, which a database of the set of NLS_LANG keeps (GUID-372A5104) while there is no character before it to tell which bytes change; and one before blanks at the end, as Pro\*COBOL takes the blanks of `PIC X` away before it sends, and Cobaltite reads the characters first (`host_text` of sql.rs), so that the two rules would give U+FFFD where Oracle has NULL.
- Not measured: JA16EUC, which stays refused (GUID-344E34CA); the interpreter of PL/SQL refuses U+FFFD in any text (sql/interpreted.rs), so `sjislead` runs only with the database.
- Tests: `a_first_byte_without_its_second_t0335` (sql/nls.rs); tests/oracle `sjisend` with `sjisend.interpreter`, `sjislead`, `sjiscut`.

## Separators of literals: spaces around `&`, the other vendors (T0321, 2026-12-23)

- **Micro Focus, current pages.** Concatenation Expressions (HRLHLHCLANU014F006, Enterprise Developer 2.1 to 11.0) has no word on spaces. Separators (HRLHLHCLANU904) lists what may follow a closing delimiter and come before an opening one; `&` is not among them.
- **Micro Focus, older pages.** The Language Reference of COBOL for UNIX, reprinted for MPE/iX 5.0 (`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-6.htm`, issue of April 1994), "Definition of the Concatenation Operator": "&", which must be immediately preceded and followed by the separator space. `lrclan` of Net Express 3.0 and `lhclan` of Mainframe Express 3.0 copy the current page, without a rule on spaces.
- **Other vendors.** ISO/IEC FCD 1989:2001 8.7.3 (p. 120); NetCOBOL V11.1 Language Reference 1.2.1 (p. 3); RM/COBOL 12 Language Reference Manual, Separators (p. 6, 7), where `&` is no separator.
- **Separators and operators of the other dialects.** ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4 (p. 2-8, 2-9), p. 6-6; RM/COBOL 12, p. 6, 7, 205; NetCOBOL V11.1, p. 2, 3, 242; ILE COBOL 7.3 (SC09-2539-09), p. 40, 228; NonStop COBOL 862332-003, p. 58, 274; IBM Enterprise COBOL 6.4, p. 50, 267.
- **Hitachi.** The COBOL2002 manuals in `reference/hitachi/` (3021-3-605 extensions, 3021-3-602 user's guide, 3000-3-D55, 3000-3-D70, 3020-3-D45) say nothing of separators but for options of VOS3 compatibility (`-V3RecEased,QuoteCheck`). The extensions volume refers the standard syntax to "COBOL2002 言語 標準仕様編"; its related manuals are 3021-3-600 to 3021-3-609 (the titles do not come out of the PDF), and 3021-3-604, the one of 600 to 605 not online, is taken to be that volume. On itpfdoc.hitachi.co.jp (2026-12-23) the HTML of 3021-3-600 (`3021360010`), 3021-3-601 (`3021360110`), 3021-3-603 (`3021360310`) and 3021-3-605 (`3021360560`) answer, but `manuals/3021/30213604NN/INDEX.HTM` for NN = 00 to 99 and `H03604NN.PDF` for NN = 00 to 60 give 404; the Wayback Machine CDX did not answer. The preface of 3021-3-605-60 (はじめに, `GD450002.HTM`) says that COBOL2002 "supports the main functions of the COBOL2002 standard (ISO/IEC 1989:2002)", and the higher level of ISO 85 with the COBOL85 options. So Hitachi is reported by ISO 2002 8.3.2 and 8.7, as the PM decided: an unknown rule is not accepted.

<a id="mf-pic-u"></a>

## Micro Focus: PIC U, UTF-8 items and the U functions (T0346, 2026-12-23)

Micro Focus has `PIC U` items of class UTF-8 in native COBOL from Visual COBOL and Enterprise Developer 6.0 on, which is level `MF"21"`; the U functions on alphanumeric UTF-8 text are older, from 2.2 Update 2 (level 18). So the grammar's `MF>=21` for `PIC U` is right, and the refusal of T0333 ("IBM only") is wrong for Micro Focus 6.0 and later: there it is a feature still to implement, with these pages. COBOL Server 2.3J (level 18) has no `PIC U`, but has the U functions.

- **When, by version** (Japanese manuals on amc, `VC<v>/Eclipse/`, and `reference/micro-focus/visual-cobol-<v>-ja/`):

| Feature | First version | Page |
| --- | --- | --- |
| `ULENGTH`, `UPOS`, `USUBSTR`, `USUPPLEMENTARY`, `UVALID`, `UWIDTH` on alphabetic or alphanumeric arguments of UTF-8 text | ED 2.2 Update 2 (2.1, 2.2, 2.2 Update 1: 404); in 2.3 | GUID-B1074B5A (ULENGTH) and siblings: "argument-1 must be alphabetic or alphanumeric, and must contain valid UTF-8 encoded characters" |
| `PIC U`, `BYTE-LENGTH`, `U"…"`, `UX"…"`, `GROUP-USAGE UTF-8`, MOVE, comparison, VALUE | 6.0 (5.0 has none of them) | What's New of 6.0 (GUID-60E2DD1E): "IBM の Enterprise COBOL バージョン 6.3 で導入された PIC U データ型がネイティブ COBOL でサポートされるようになりました" |
| U functions also on national (UTF-16) and UTF-8 arguments | 6.0 | GUID-60E2DD1E; ULENGTH of 11.0 |
| `DYNAMIC LENGTH` (PIC X or PIC U), `PIC U` in JVM COBOL | 7.0 | What's New of 7.0 (GUID-08188A1C); GUID-281996F7 |
| Directive `DISPLAY-PICU"ANSI"`/`"UTF8"` | 8.0 (no page and not in the list HRCDRHCDIR0W of 6.0 and 7.0) | What's New of 8.0 (GUID-44E3F22D); GUID-D7ABC936 |
| Level 21 = 6.0, 22 = 8.0, 23 = 10.0 | | directive MF, HRCDRHCDIR4E of 11.0 |

- **Rules** (11.0 unless named; the same pages of 6.0 to 10.0 have these sections too):
  - Storage: "各文字に必要な記憶域のバイト数は 4 バイトです", so `PIC U(4)` takes 16 bytes; unused bytes are padded with x'20', truncation happens on a character boundary (UTF-8 データ, GUID-ED574236 of 6.0 and 11.0). LENGTH of `PIC U(n)` is always n, though the storage is 4*n bytes (LENGTH, HRLHLHPDF70O).
  - `PIC U BYTE-LENGTH n`: exactly n bytes, padded with UTF-8 blanks or truncated; only one U; not with DYNAMIC LENGTH; the number of characters lies in [ceil(n/4), n] (PICTURE, HRLHLHPDF40G; GUID-ED574236). In a `GROUP-USAGE UTF-8` group only BYTE-LENGTH items; the group is treated as `PIC U BYTE-LENGTH` of its byte length (GROUP-USAGE, HRLHLHPDF40V).
  - USAGE: only UTF-8, implied when omitted; the allowed figurative constants and other clauses are listed (HRLHLHPDF40G, symbol U).
  - VALUE: a UTF-8 literal, an alphanumeric literal (converted to UTF-8) or a figurative constant; for fixed character length the characters, for BYTE-LENGTH the bytes must fit (VALUE, HRLHLHPDF40R).
  - Literals `U"…"`/`U'…'` with `\uhhhh` and `\U00hhhhhh` escapes (not D800–DFFF), `UX"…"` checked as valid UTF-8; class UTF-8 literals are native COBOL only (UTF-8 定数, GUID-03D75585). Figurative constants: SPACE UX'20', HIGH-VALUE UX'F48FBFBF', LOW-VALUE UX'00' (表意定数値, HRLHLHCLANU014F004).
  - MOVE: a non-UTF-8 sender is converted to UTF-8 first; UTF-8 to UTF-8 is not converted; not splitting a character on truncation is "プログラマーの責任" (MOVE, HRLHLHPDFA02). The overview says a UTF-8 item moves only to national or UTF-8 items and receives alphabetic, alphanumeric, national or UTF-8 (GUID-ED574236).
  - Comparison: the other operand is converted to UTF-8, the shorter is padded with UTF-8 blanks, characters compare by their hexadecimal value, PROGRAM COLLATING SEQUENCE has no effect (比較条件, HRLHLHPDF60C).
  - Functions taking UTF-8: BIT-OF, BYTE-LENGTH, DISPLAY-OF, HEX-OF, LENGTH, LOWER-CASE, NATIONAL-OF (default CCSID 1208), TRIM, UPPER-CASE and the six U functions (GUID-ED574236; HRLHLHPDF70E, HRLHLHPDF70S, HRLHLHPDF70Z, HRLHLHPDF71H). UNSTRING takes USAGE UTF-8 (HRLHLHPDFC0B).
  - `DISPLAY-PICU`: `ANSI` (default) converts `PIC U` items to code page 1252 before they are shown, `UTF8` shows them directly; set `UTF8` for a UTF-8 code page or a UTF-8 LANG on UNIX; 9.0 on adds "Enterprise Server 環境では DISPLAY-PICU"UTF8" を設定しないでください" (GUID-D7ABC936 of 8.0 and 9.0).
- **Unclear, for the implementing task.**
  - The reserved word table gives `BYTE-LENGTH` level 22 (8.0), but the PICTURE page of 6.0 already has the BYTE-LENGTH phrase ([dialect-versions.md](dialect-versions.md)).
  - What `DISPLAY-PICU"ANSI"` shows on UNIX in a locale other than UTF-8 (Shift_JIS, as in production): the page names only code page 1252.
  - The MOVE table of HRLHLHPDFA02 and the overview GUID-ED574236 must be read side by side for UTF-8 to alphanumeric.
- **Downloaded** to `reference/micro-focus/t0346/`: UTF-8 データ of 6.0 and 11.0, DISPLAY-PICU of 8.0 and 9.0, What's New of 6.0, 7.0 and 8.0, the directive lists of 7.0 and 8.0, ULENGTH of ED 2.2 Update 2.
- **Searched without a result.**
  - DISPLAY-PICU (GUID-D7ABC936) on amc: `VC60`, `VC70`, `ED60` and `VC120` answer 404; UTF-8 データ (GUID-ED574236) of `VC120` 404 (amc has no 12.0).
  - ULENGTH (GUID-B1074B5A) of `ED21`, `ED22` and `ED22U1` (`html/`) 404; the What's New of Visual COBOL 2.2 Update 2 (GUID-AD5D0C55) does not name the U functions.
  - No PIC U, USAGE UTF-8 or BYTE-LENGTH in the Language References of Visual COBOL 3.0 to 5.0 and Enterprise Developer 2.1 to 5.0 in `reference/`.
- **Tests that should pin this** (by the implementing or refusing task): each test names its page, at least HRLHLHPDF40G, GUID-ED574236, GUID-03D75585, HRLHLHPDF40R, HRLHLHPDFA02, HRLHLHPDF60C, HRLHLHPDF40V, HRLHLHPDF70O, GUID-D7ABC936 and HRCDRHCDIR4E (PIC U rejected below `MF"21"`, accepted from it); GUID-B1074B5A for the U functions from level 18.

<a id="rm-run-rules"></a>
## RM/COBOL: the rules for executing programs (T0040, 2026-12-24)

Six rules which every program needs are settled from the manuals of RM/COBOL 12; the other 22 are not told, and only what depends on one of them is refused ([RM-run.toml](../crates/cobaltite-rules/rules/RM-run.toml)).

- **Settled** (Language Reference Manual, second edition, "LRM"; User's Guide, second edition, "UG"):
  - `run.division-by-zero = "undefined"`: a division by zero "always causes a size error condition", and without SIZE ERROR the targets "are undefined" (LRM p. 202).
  - `run.invalid-zoned = "error"`, and so `run.zoned-moves = "by-value"`: "No checking is done ... results are undefined" (LRM p. 203, Incompatible Data).
  - `run.return-code = "s9(4)-binary"`: RETURN-CODE is `PICTURE S9999 COMP-4` (LRM p. 21); index data items hold occurrence numbers, as RM/COBOL "treats index data items as if they contained occurrence numbers" (LRM p. 407), in four bytes (UG p. 168).
  - `run.data-without-value = "spaces"`: the fill character, a space by default, is in the items of WORKING-STORAGE without a VALUE (the F Option, UG p. 205; FILL-CHARACTER, UG p. 367). EXTERNAL records are such items, so they are refused, as the rule has them as LOW-VALUES.
  - `run.length-digits = "as-needed"`: LENGTH OF "may be used wherever an integer literal may be used" (LRM p. 17; p. 149).
- **Not told**, so refused where needed:
  - `run.arithmetic`: 30 digits for the composite of operands but in COMPUTE (LRM pp. 201, 292), and "The maximum guaranteed precision for mathematical calculations is 36 decimal digits", 18 for exponentiation (UG p. 448). How many decimals a quotient keeps, and how a longer intermediate result is cut, is not told. An expression which only adds, subtracts and multiplies, with at most 30 digits in each result, is computed exactly by every value of the rule and runs; division, exponentiation and longer results are refused.
  - `run.comp-5`: COMP-5 is BINARY with the bytes of the machine (LRM pp. 143-144); none of the values fits. `run.program-names`: CALL finds a program whose name "matches" (UG p. 240), and the case is not told, while a program-name which is a word has its value in upper case (LRM p. 21). `run.accept`, `run.display-numbers`, `run.pointers`, the five `run.files.*` rules every file depends on, and the rules RM/COBOL has nothing for (functions, Debug, Report Writer, table SORT): see RM-run.toml.
- **Searched without an answer** for arithmetic: the Language Reference Manuals of 7.5, 8.0 and 9 and the User's Guides of 7.5, 8.0 and 9 in `reference/rm-cobol/` (the same 36 digits, UG of 7.5 and 8.0; "Arithmetic Statements" without intermediate results), the supplements of 11 and 12.07 to 12.14 and the readme of 10.01 (on arithmetic only a correction of Table 20, p. 204, and the fix 1066808 of SIZE ERROR for binary items with fewer bytes than their picture). The remark of DIVIDE that with more than 19 digits in the quotient and the dividend "the accuracy of the REMAINDER data item may be greater than that obtainable by the use of a COMPUTE statement" (LRM p. 316; 7.5 and 8.0 too) suggests a limit of COMPUTE but does not tell it.
- **Tests**: `run_rules_from_the_manuals` and `run_rules_not_told` (cobaltite-rules, `tests/rm_cobol.rs`); `programs_run_with_the_rules_of_rm_ug448`, `arithmetic_not_told_lrm_p201`, `incompatible_data_lrm_p203`, `bytes_of_index_data_items_lrm_p145`, `return_code_lrm_p21`, `refused_where_a_rule_is_not_told`, `files_not_told` (cobaltite-interp, `tests/rm_cobol.rs`).

<a id="cics-and-dli-points-no-manual-settles"></a>
## CICS and DL/I: points no manual settles (T0368, 2026-12-24)

The 55 places of CICS and DL/I in [unspecified-inventory.tsv](unspecified-inventory.tsv) were checked against CICS/MVS 2.1.2 (1991), which is evidence where CICS TS is silent: some are settled, 43 stay points of the registry ([unspecified-behaviour.md](unspecified-behaviour.md)), and the rest are no points.

- **Settled, now executed.**
  - The default action of OVERFLOW, SIGNAL, SESSBUSY and SYSBUSY is "ignore the condition", that of RTEFAIL and RTESOME "return control to the application program" (API reference of CICS TS 5.3, SC34-7402-00; CICS/MVS 2.1.2 Application Programmer's Reference, SC33-0512-1, pp. 218 and 262).
  - ENDINPT ends the task with the abend AEIH, NOTALLOC with AEYY (CICS/MVS 2.1.2 Messages and Codes, SC33-0514-2, p. 232). The pages of CICS TS in `reference/` do not list these codes.
  - The abend after a status of EXEC DLI under CICS is DH and the status: "xx is the HLPI status code" (SC33-0514-2, p. 263). The refusal names it now; that HANDLE ABEND gets it is not implemented yet ([todo.md](todo.md)).
- **Searched, not settled** (the points stay):
  - A second READ UPDATE: SC33-0512-1 pp. 84 and 99 give INVREQ when a READ UPDATE is outstanding, which the code had (INVREQ 28); it has no TOKEN, so `UCI031` and `UCI034` stay.
  - WRITE to a relative record number which has a record (`UCI032`): DUPREC speaks of keys in both manuals (SC34-7402-00 DUPREC 150; SC33-0512-1 p. 99).
  - REWRITE of an ESDS record with another length (`UCI033`): "The length of records in an ESDS or an RRDS can never be altered" (SC33-0512-1 pp. 81-82), with no condition.
  - The fields of the EIB (`UCI020`, `UCI021`): Appendix A of SC33-0512-1 describes them, but not their values outside the commands which set them.
  - Channels and containers, documents, WEB, SPOOL and START CHANNEL (`UCI003` to `UCI019`, `UCI022`, `UCI023`, `UCI035` to `UCI051`): not in CICS/MVS 2.1.2.
  - The other conditions without a default action or code (`UCI010`), such as NOSTG, NOJBUFSP, NOSPOOL, ALLOCERR, SPOLBUSY, TEMPLATERR: in neither manual.
  - BMS macros with characters of more than one byte (`UCI001`, `UCI002`): SC33-0512-1 has none; BMSCH1083W of Enterprise Developer says only that INITIAL is cut to LENGTH.
- **No points** (codes retired in `cics.toml` and `dli.toml`):
  - Storage for which Cobaltite has no room (`UCI008`, `UCI024` to `UCI026`, `UCI028`, `UCI038`): a limit of Cobaltite; the manuals give NOSTG and LENGERR.
  - What the description does not tell: the START requests of a remote system (`UCI011`), local queuing of START NOCHECK (`UCI012`), the order of roots of a database (`UDL002`, `UDL003`).
  - The bytes of the load module of a program of the run (`UCI027`).
- **Tests**: `points_of_cics_and_dli_are_these`, `cics_points_are_refused_at_every_level` (cobaltite-rules, `tests/unspecified_cics.rs`); `default_actions_of_conditions_sc33_0514_2`, `points_no_manual_settles_dfhp473` and the refusals pinned with `point` (cobaltite-interp, `tests/cics.rs`).

## Pro\*COBOL: points of EXEC SQL no manual settles (T0362, 2026-12-24)

The 27 points `USQ001` to `USQ047` of `crates/cobaltite-rules/unspecified/sql.toml` are refusals that existed before T0362, each with its page. T0362 moved them onto the registry, and retired `USQ013`, which no place reaches (unspecified-behaviour.md). What T0362 itself checked, and what it carried over unchecked, are kept apart below.

- **Checked in T0362, by reading** the Pro\*COBOL Programmer's Guide 26 (G44201-03):
  - 13.4.14 OPEN: at most 32 LOBs open; READ WRITE of a BFILE and WRITE after READ ONLY are errors; nothing on OPEN of a LOB or BFILE that is open already (`USQ006`, `USQ007`).
  - 13.4.17 WRITE and 13.4.19 polling: "Polling is begun by using FIRST, then NEXT to write subsequent pieces. The LAST keyword is used to write the final piece"; "No offset is needed in the LOB WRITE NEXT". Nothing on ONE or FIRST during a polling write, NEXT without FIRST, or NEXT and LAST with an offset (`USQ001` to `USQ003`).
  - 5.3.3 DML Returning Clause: the clause and its host variables; nothing on a statement that returns no row (`USQ013`).
- **Checked in T0362, by phrase search** of the guides 8.0.5 to 26 in `reference/oracle/` as text: "already open" occurs only for cursors and a PL/SQL sample; "without flushing" only for buffered INSERT (26, 7.15). The hits of the other phrases ("SQLDNUM", "RETURNED_LENGTH", "02112", "ORA-01405", "SQLROWIDGET") were counted, not read.
- **Carried over, not re-checked in T0362**: the pages which the refusal texts cite, written when each refusal was made: Pro\*COBOL Programmer's Guide 10.2 (13-5, 13-11, 13-16, 8-9, 8-20, 10-11 to 10-19, 11-5 to 11-9, 14-30), 23 (7-6, 8-9), the Programmer's Guide to the Oracle Precompilers 1.8, the Error Messages manuals (`USQ017`), the SQL Reference of Db2 for z/OS (`USQ029`) and the OpenESQL pages of Visual COBOL 11.0 (`USQ033`, `USQ044`, `USQ046`, `USQ047`).
- **Open**: reading those pages in the other releases, and a search of docs.oracle.com for the LOB points.
