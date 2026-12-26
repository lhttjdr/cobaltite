---
id: T0687
title: Micro Focus - file formats of RM/COBOL (FILETYPE"21", IDXFORMAT"21"), research
state: merged
priority: high
owner: manual-researcher
size: M
estimate_h: 0.6
actual_min: 24
progress: 100
depends: []
started: 2026-12-26 17:00
updated: 2026-12-26 17:24
finished: 2026-12-26 17:24
---

## Brief

The user asked on 2026-12-26 for this research: the docs say no manual describes the files that DIALECT"RM" reads and writes (FILETYPE"21"), so T0598 would have to refuse them. Find the byte layout of RM/COBOL sequential, line sequential, relative and indexed files in the RM/COBOL manuals of all versions, the Micro Focus and Rocket pages, knowledge bases, and open tools or descriptions by others. Record the evidence class and the licence of each source.

## Time

- 2026-12-26 17:00 → 17:24 (24 min) manual-researcher

## Log

- 2026-12-26 17:00 pm: created on the user's request; dispatched.
- 2026-12-26 17:15 manual-researcher: found: the RM guide describes fixed sequential, line sequential, sizes of variable and relative overhead (pp. 248-254) and the arithmetic of indexed blocks (pp. 258-263); MF pages: File Handler keeps sequential and relative unless INTEROP=RM (GUID-8F9ACEE9, GUID-D5474B13), so only indexed files are RM format by default; wotsit.org RM-COBOL.txt (S. Williamson, 1996) gives the block layout, it agrees with the arithmetic of the manual. rm-decode (Delphi) is GPL-2: only its licence and readme read. Progress 50 (steps of the brief).
- 2026-12-26 17:24 manual-researcher: read User's Guide 12.20 (Visual COBOL writes real RM indexed files, PDF pp. 435, 504), rebuild /s and /t (no RM), archive.org and bitsavers. Result written; no tracked file changed. Progress 100.

## Result

### Conclusion

1. **`DIALECT"RM"` does not make every file an RM file.** By the more specific Micro Focus pages only **indexed** files are RM format by default. Record sequential, line sequential and relative files stay in the formats of the File Handler, unless `INTEROP=RM` is set in extfh.cfg. So `FILETYPE"21"` need not refuse a program without indexed files.
2. **Indexed, version 0 and 2: described only by third parties**, and the description agrees with the arithmetic of the RM/COBOL manual. **Version 3 and 4: not found.** 4 is the default of RM/COBOL since 7.5, so most newer files are not readable by what was found. Which version Visual COBOL creates was not found.
3. **Fixed binary sequential and line sequential: described by the manual.** Variable binary sequential and relative: the manual gives only the size of the overhead; the content is from third parties (sequential) or not found (relative).
4. No conversion tool of Micro Focus for RM files was found in the pages read: rebuild `/s` and `/t` do not list RM.

| Organization | Under DIALECT"RM" by default | RM format: evidence |
| --- | --- | --- |
| Fixed binary sequential | File Handler | manual: no structure, records back to back (User's Guide 12, p. 248; 12.20, PDF p. 300) |
| Line sequential | File Handler | manual: LF or CR LF, SUB ends the file, tab stops, trailing spaces by device name (same pages) |
| Variable binary sequential | File Handler | manual: 8 bytes of overhead (p. 248). Third party: 4-byte length before and after the record. Byte order: one weak statement (little-endian) |
| Relative | File Handler | manual: slot = longest record + 4 bytes (p. 254). Content, byte order, deleted and never-written slots: not found |
| Indexed, version 0 and 2 | RM format 21 | third party (wotsit.org 1996), agrees with manual pp. 258-263 |
| Indexed, version 3 and 4 | RM format 21 | manual gives sizes only (18 bytes per data block in place of 8, minimum block 266 in place of 256). Layout not found |

### Micro Focus pages

- GUID-8F9ACEE9-2CCE-4600-A88C-6E2C3805876A (Configuring Access to RM/COBOL Indexed Data Files; ED 2.3 U1 en, VC 5.0, 8.0, 11.0 ja): "By default, the File Handler handles all sequential and relative data files, but if you want to handle them through the RM/COBOL file handler, use the INTEROP=RM configuration option". ACUFH=ON (default); under Enterprise Server also ESACUFH=ON (default OFF).
- GUID-D5474B13-482F-41BE-B3B6-F3ED9E9F18A3 (INTEROP): RM is for all organizations of the folder.
- nip1742952235334_1 (FILETYPE, ED 12.0): "Specifies the file format to use when creating files"; 21 = RM; `FILETYPE"integer"` sets `IDXFORMAT"integer"`; `DIALECT"RM"` sets `FILETYPE"21"`; other than indexed files need CALLFH.
- **Conflict:** sjz1742952238557 / GUID-DE0AF376 says without naming an organization "You need to set the FILETYPE"21" directive for I/O with existing RM/COBOL format files or convert those files". My reading: the pages which name the organization win. An answer on community.microfocus.com (forumid-18/355228) says the same: "For non-indexed files you need to use the INTEROP=RM option in an extfh.cfg file".
- uxs1742952241456 / BKCGCGRMSCS003: RM status codes always with FILETYPE 21, else COBFSTATCONV=rmstat (HRFLRHEXFH0V). 9/071 is 98 "Bad indexed file format"; 9/139 is 98 "Record length or key inconsistent".
- GUID-ED82F5B9-1C92-4704-AD3B-C8A62D4A38FF: record 64 MB, 1 + 119 keys, 16 segments, 250 bytes a key. GUID-7DAF141C-B9B2-4DBD-95C7-0F351283BE40: recover1 comes with the product. GUID-85A6C6DB: the data files can go on being used.
- HRFLRHREBU0J and HRFLRHREBU0K (VC 11.0 ja), rebuild `/s` and `/t`: btrv, c-isam, lii, mf, mf4, mf8, mf12 (and esds, xesds for `/t`); no RM. GUID-54FA2946-BA9F-4D1C-B83B-3706EA06692D: the data file editor does not support RM/COBOL files.
- Versions: pages with format 21 from 2.3 Update 1 on; a community thread uses IDXFORMAT 21 in January 2013. No page read limits a version to reading.
- **New, RM/COBOL User's Guide 12.20 (October 2025), PDF pp. 435 and 504** (IGNORE-BLOCK-CONTAINS): Visual COBOL creates RM indexed files, and both products "inter-operate on the same RM indexed file"; Visual COBOL records no BLOCK CONTAINS attribute in the file. So it writes the real format, not one of its own.
- extend 9.2.5 BKTRTRAREMS004: line sequential and fixed binary sequential files of RM/COBOL-85 are directly usable by ACUCOBOL-GT; relative and variable ones must be rewritten by an RM program (005-007). BKTRTRAREMS008: vutil -convert for indexed files.

### Indexed file, version 0 and 2 (numbers big-endian; offsets from 0)

Sources: **W** = wotsit.org RM-COBOL.txt (S. Williamson, May 1996, tested by him with versions 3-5 of RM/COBOL); **M** = RM/COBOL User's Guide 12; **D** = my own reading of a hex dump posted in Tek-Tips 1829121. W counts offsets from 1; they are converted here.
Certainty: high = W and M or D agree; medium = W only; low = inferred.

Every block: byte 1 is the type. 1 header, 5 index, 6 data, 7 "current data", 8 "blank record" (W); 2-4 unknown. Certainty medium.

| Header offset | Bytes | Field | Source, certainty |
| --- | --- | --- | --- |
| 6 | 4 | `RMKF` | W, D; high. Fujitsu indexed files have the same mark, so it is no proof of an RM file |
| 10 | 6 | version, minimum read version, minimum write version | D: `00 02 00 00 00 02`, fits M p. 261 (version 2: write 2, read 0); low, one sample |
| 16 | 2 | minimum record length | W; medium |
| 18 | 2 | maximum record length | W; medium |
| 20 | 1 | data compression, 2 = on | W; medium |
| 21, 22 | 1, 1 | space character, zero character | W; medium |
| 23 | 1 | key compression | W; medium |
| 24 | 1 | "Key Number Code" (W); number of keys (D: 0x0c with 12 keys) | low |
| 26 | 2 | block size | W, D; high |
| 28 | 2 | block increment | W; medium |
| 30 | - | BLOCK CONTAINS | W; medium |
| 40 | 2 | allocation increment | W; medium |
| 44 | 2 | index blocks | W; medium |
| 52 | 2 | records | W; medium. A file can have more than 65535, so the field is probably wider |
| 54 | 1 | integrity flag (open or closed) | W; medium |
| 256 + 36n | 2 + 2 | key n: position, length | W; size 36 and start 256 by M p. 261: high. The other 32 bytes: not found |
| 260 | 2 | empty blocks | W; medium. It is inside the descriptor of key 0 |

Index block (type 5): byte 0 key number; 4 (2) next index block; 6 (2) characters used; entries from 12.
- Leaf entry: block number, sequence in the block, repeated key characters, characters following, key characters. W gives the block number 2 bytes from its second half on; with the 4 bytes of D the entry has 7 bytes, as M p. 262 (TO + 2 + 1). Medium.
- A tree entry has no sequence byte (M p. 262). Where the 4 bytes of a key with duplicates are in an entry: not found.

Data block (type 6): 6 (2) characters used; records from 8 (M p. 259: overhead 8, high).
- Record: null, sequence (1), then one field per alternate key with duplicates, length (2), data.
- That field has **4** bytes (M p. 258, and D: 11 values of 4 bytes for 11 such keys); W's 3 bytes are wrong. High. Its meaning (probably a number of the duplicate): not found.

Compression of data (W; medium): 1-127 that many literal bytes; 128-191 n-126 spaces; 192-207 n-190 zeros; 208-231 n-210 nulls; 232-255 the next byte n-230 times.
- The limits 127 and 65 agree with M pp. 258 and 263 (max/127, min/65): high for literals and spaces.
- The null range starts with counts below 1 for 208-210: a mistake in W, or other codes. Low; a reader must refuse 208-210.

Not found: root block and height, duplicates flag and segments of a key, code set and collating tables, list of empty blocks, first unused block, second KIB, log blocks, and all of version 3 and 4.

### What Cobaltite could do

- **Runs, by the manuals:** programs with `DIALECT"RM"` and no indexed file; sequential, line sequential and relative files as now. With `INTEROP=RM`: fixed binary sequential and line sequential.
- **An indexed file the program creates itself:** Cobaltite already keeps indexed files of `IDXFORMAT"0"` and `"8"` in a format of its own (cobaltite-ir files.rs, near line 807). The same for 21 would let such programs run, but no other RM or Visual COBOL program could read the file. It needs a registered point and a decision of the user.
- **Reading version 0 and 2:** possible by scanning the data blocks and building the index anew, as recover1 does ("reads data blocks and writes node blocks", M p. 645). It does not need the parts of the index not found, but needs the keys from the program and a rule for the order of duplicates.
- **Stays refused:** writing RM indexed files, version 3 and 4, split keys, code sets and collating sequences in the file, an `RMKF` file with a field that does not check; with `INTEROP=RM` variable sequential and relative.

### Proposed split of T0598 (hours are my estimate)

| Part | Content | Size |
| --- | --- | --- |
| a | FILETYPE"21" accepted; refuse at the OPEN of an indexed file, not the whole program | S, 1 h |
| b | RM status codes, LOCK MODE AUTOMATIC/RETRYLOCK, RECORD DELIMITER, CODE-SET in SELECT, NO REWIND | M, 4 h |
| c | INTEROP=RM for fixed and line sequential; refuse variable and relative | S, 1.5 h |
| d | Indexed files with 21 in Cobaltite's own format; refuse an existing `RMKF` file. After decision 1 | S, 1.5 h |
| e | Convert or read `RMKF` version 0/2 (scan of data blocks). After decision 2, and only with a sample file | L, 6 h |

a, b and c rest on manuals alone. Order: a, b, d, c, e. T0598's note stays valid: other directives of the DIALECT"RM" list still refuse the program.

### Decisions for the user

1. May indexed files with format 21 be kept in Cobaltite's own format (with a warning), as for 0 and 8?
2. May the wotsit.org text be a basis? It is given "as-is", without a licence. The facts could be used without copying the text. Tek-Tips 1829121 posts a structure its author took from **rm-decode, GPL-2**; I read only the licence and readme of rm-decode, but I did read that post. The hex dump used for D is in the same thread, and its terms of use are not known.
3. Is there an RM indexed file of the user's own? It would settle version, byte order and duplicates. Its file name or data need not leave the machine.

### Tests which pin each conclusion

- a: `filetype_21_leaves_other_than_indexed_files_guid_8f9acee9`; `filetype_21_refuses_the_open_of_an_indexed_file_nip1742952235334`; change `dialect_rm_by_version_guid_ffb75d4d`.
- b: one test per row of BKCGCGRMSCS003 that a program can reach.
- c: `interop_rm_fixed_and_line_sequential_guid_d5474b13` (User's Guide 12, p. 248); `interop_rm_refuses_variable_and_relative_guid_d5474b13` (pp. 248, 254).
- d: `an_rmkf_file_is_refused_guid_8f9acee9`.
- e: compression limits (User's Guide 12, pp. 258, 263), 4 bytes per duplicate key (p. 258), refusal of version 3 and 4 (pp. 268-269).

### For docs/evidence/README.md (text; to be put in after the merge, with zh and ja)

**RM/COBOL: the format of its data files (T0687, 2026-12-26)**

- `reference/rm-cobol/`, all user's guides 7.5 to 12 and supplements: sizes and terms (Chapter 8; rmmapinx, recover1), no layout. User's Guide 12.20 (docs-be.rocketsoftware.com, October 2025): the same, and the interoperation with Visual COBOL. CodeBridge guide 12.20: searched by words only, no file format.
- `reference/micro-focus/`, docs.rocketsoftware.com, amc.rocketsoftware.co.jp (ED 2.3 U1; VC 5.0, 8.0, 11.0): the pages above, no layout. The folder `VC230U2` gave 404 for ten pages (its name is `VC23U2/Eclipse`; not tried again).
- ACUCOBOL-GT 8.1.3, extend 9.2.5 (web.archive.org): conversion, no layout. Fujitsu manuals in `reference/`: no `RMKF`. GnuCOBOL manual: `COB_VARSEQ_FORMAT` 0-3, none named RM.
- wotsit.org (web.archive.org, 1999): `rm-cobol.zip`, the layout of indexed files.
- liant.com (web.archive.org): FAQ datafiles and fileversions, Conversion Guide, guide 7.0 for Windows, rmcobv7.pdf, newsletters of 1996 and 1999 (searched by words): no layout. rminfo.pdf and q498_news.pdf could not be fetched.
- Tek-Tips (web.archive.org, as the live site has a browser check): 791856 and 898701 (Tom Morrison of Liant: 4-byte length before and after a variable record), 1829121 (header, dump). 30395 and 630417 are not archived.
- comp.lang.cobol: d71wioRLM_w, v9uGyYCMvvA, 8qAhy2lHaUk, 2jFZDjNuo_k: "proprietary" (Liant, 1996); `RMKF` is also of Fujitsu.
- janes.demon.co.uk, rm-decode (1998): GPL-2, source not read.
- archive.org, titles only: a user's guide of RM/COBOL-85 5.24 and three books; not opened. bitsavers index: nothing of RM/COBOL.
- WebSearch, about 19 queries in English and Japanese: the hits above. Yahoo! JAPAN, one query: GUID-54FA2946. Bing through a browser, 8 queries (one Chinese, one Japanese): nothing of use.
- **No answer, so not searched:** Google (429), DuckDuckGo (8 queries, no results shown; probably blocked), SourceForge (403), grep.app and Reddit (human check), narkive (503), microfocus.com (444, Access Denied), supportline (no answer), jrecord pages (403).
- GitHub, 10 repository searches: no reader of RM files seen; not all hits were looked at. gchiesa/php-mfcobol is GPL-2, not opened.
- Not looked at: Experts-Exchange; manuals of Relativity, Open File Manager, Parkway, Easysoft, Data Junction, FlexGen, Veryant (one common web query, no hit).

### Downloads for reference/ (in the scratchpad)

Folder `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/dl/`; it can be cleared by a restart, so copy soon.
- `web/rmcobol_userguide_v12.20.pdf`, `web/rmcobol_codebridge_userguide_v12.20.pdf`, `web/cnvguide-liant.pdf`, `web/liant_download_pdf_RMCUGWin_70.pdf`, `web/a_BKTRTRAREMS00*.html`.
- `mf/`: the RM pages of VC 5.0, 8.0, 11.0 not yet in `reference/`; `last/HRFLRHREBU0J.html`, `HRFLRHREBU0K.html`, `GUID-54FA2946-*.html`.
- `web/wz-rm-cobol/RM-COBOL.txt` only after decision 2. Not `rm-decode.zip`.
- 2026-12-26 17:26 pm: the downloads are kept in C:/Users/lhttjdr/.cobaltite/pending-reference/T0687 until they go into reference/ with the first code task.
- 2026-12-26 17:26 pm: accepted (24 min). Decided: files of format 21 use our own indexed format with a warning, as 0 and 8 do now (T0695); wotsit.org (no licence) and rm-decode (GPL) are no basis for now (T0696, low). Evidence text and pages go in with T0693; this file moves to done with it.
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
