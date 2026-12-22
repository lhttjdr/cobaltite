---
id: T0190
title: Feedback: MF DBCS strictness (PIC N VALUE alnum, MOVE to shorter alnum, comparisons)
owner: manual-researcher
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 1
actual_min: 40
progress: 100
state: merged
worktree: none (research; records go to docs/evidence.md via a later docs commit)
branch: none
depends: []
claims: []
evidence: user feedback 2026-12-22 (screenshot of downstream report: 263 programs, 217 accepted, ~40 refused on purpose; run with --sql oracle:19 --directives "DBCS 3" NOEOF-1A --precompiler-option IRECLEN=200 ORECLEN=200)
commits: []
updated: 2026-12-22
---
## Brief
~15 downstream programs refused, compiled with MF directive DBCS(3):
- 'an item of class DBCS needs a DBCS literal or SPACE as its VALUE' (8 programs): PIC N(n) with alphanumeric literal VALUE.
- 'moving X to Y, which would be padded with DBCS spaces as the page says, which an alphanumeric item does not have' (5): MOVE between DBCS and a shorter alphanumeric item.
- 'an item of class DBCS can only be compared with another, a group, a DBCS literal or SPACE' (1).
Search MF manuals (Visual COBOL / Server Express / Net Express, DBCS and NCHAR directives, DBCS(3), Japanese manuals at amc.rocketsoftware.co.jp, older MF manuals in reference/micro-focus) for what MF does with each of these under DBCS(1/2/3). User asks for a lenient mode; only a documented behaviour may be executed.
Research only: find what the manuals say (page IDs), what was searched, and propose the exact behaviour Cobaltite could implement (or a user-declared option, if manuals are silent). No code. Write findings in Result; search records as a draft for docs/evidence.md in Notes.
## Time
- 2026-12-22 12:31 → 12:46 manual-researcher (15 min)
- 2026-12-22 12:47 → 12:53 manual-researcher (6 min)
- 2026-12-22 13:47 → 13:53 manual-researcher (6 min)
- 2026-12-22 13:53 → 14:06 manual-researcher (13 min)
## Log
- 2026-12-22 12:31 manual-researcher: started; reading refusal sites and reference/micro-focus
- 2026-12-22 12:40 manual-researcher: VALUE/compare strict under DBCS (HRLHLHDBCS0X, HRLHLHDBCS01S015, HRLHLHDBCS0ZU902); MOVE pages conflict (HRLHLHDBCS16 vs 40QTXoFe5w1Rp8oV1~mJeQ vs coCjRdkXPXzYULBDaoBD8g); NCHAR exclusive with DBCS (HRCDRHCDIR4J)
- 2026-12-22 12:46 manual-researcher: Result and evidence draft written; progress 100 (all 3 cases answered with pages); state review
- 2026-12-22 12:53 manual-researcher: follow-up search (PM): conflict on DBCS->longer alnum padding unchanged OC 4.1 .. VC 12.0, en and ja; odd pad silent everywhere; records appended to Notes; conclusion of Result unchanged
- 2026-12-22 13:53 manual-researcher: production defaults (PM): DIALECT"MF" default sets DBCS"3"+DBSPACE (HRCDRHCDIRB7) vs NODBCS on UNIX (HRCDRHCDIR2I); NSYMBOL"DBCS", NONCHAR; same three rules apply; DBSPACE search partly (PCW 1.1 nothing), rest not done
- 2026-12-22 14:06 manual-researcher: B7 vs 2I: reading key HRCDRHCDIR0X + UNIX editions (VC 5.0/9.0 EclUNIX NODBCS) + SE 4.0 SP2 (NODBCS, DIALECT"ANS85") favour NODBCS on UNIX; 9 web searches, no errata/KB/third-party; NODBCS meaning for PIC N still undocumented; Notes "Fourth round"
## Result
Conclusion: under DBCS"3" (without NCHAR/JAPANESE, which the manuals call mutually exclusive with DBCS) the MF manuals forbid two of the three cases outright and leave the third (padding) contradictory, except under NODBSPACE. No documented "lenient mode" exists for DBCS"3"; the lenient rules the user wants are those of the NCHAR chapter, which applies only when the program is compiled with NCHAR/JAPANESE instead of DBCS.

1. PIC N VALUE 'alnum literal' (8 programs): keep the refusal. Evidence:
   - VALUE Clause (DBCS), VC 11.0 en `6Tlwicy59myjFRX_0OWDvA` = ED 2.1 en / VC 3.0-11.0 ja `HRLHLHDBCS0X`, MFE 3.0 `lhdbcs0x.htm`: "if the category of the item is DBCS the literal in the VALUE clause must be of category DBCS."
   - Mixed Literals, VC 11.0 en `FuJ~ooc9Kph9kw~JYp22Bw` = `HRLHLHDBCS01S015` (ja: 「文字定数の項類は英数字であり、DBCS 文字の有無にかかわらず DBCS ではない。」), SE 4.0 SP2 `lhdbcs01.htm`: "A nonnumeric literal is of category alphanumeric, not DBCS, regardless of whether it includes DBCS characters." So 'ＡＢＣ' without G/N is not a DBCS literal.
   - PICTURE Clause (DBCS) `xomU5QgjBaoeyd~eO_RUfg` [MF]: PIC N is class DBCS under DBCS ("DISPLAY-1 is optional for PIC N"); NSYMBOL (ja `HRCDRHCDIR8A`) default NSYMBOL"DBCS" makes PIC N DISPLAY-1.
   - Only under NCHAR: NCHAR Literals (SE 4.0 SP2 `lhedbc01.htm`, "Rocket COBOL Extensions for DBCS" `ChaNz~ntN~q7s4oGmJTnsw`): "An NCHAR literal is a character-string delimited at both ends by quotation marks or apostrophes ... any allowable character in the computer's DBCS character set" (no prefix); VALUE (NCHAR) `11jP3WvYALZpE9SAOnBsOQ` still needs an NCHAR literal; NCHAR directive (ja `HRCDRHCDIR4J`) 「NCHAR および DBCS は、相互排他的な指令です。」
   - Better refusal text: add that a quoted literal is alphanumeric under DBCS (cite `HRLHLHDBCS01S015`) and that a G"…"/N"…" literal or the NCHAR directive is what MF documents.
2. MOVE DBCS item to a longer alphanumeric (5 programs; the code refuses when the receiver is longer, i.e. would be padded): the manuals contradict each other.
   - MOVE (DBCS) `jSj7xr8gYPnWsUpxtWCAAA` = `HRLHLHDBCS16`, MFE 3.0 `lhdbcs16.htm` [MF]: "Items of class DBCS, category alphanumeric, and category alphabetic can be mixed freely." / "truncated or padded on the right with DBCS spaces" (ja: 「受信項目の右側に全角の空白が埋め込まれる」).
   - Mixed Data Items `40QTXoFe5w1Rp8oV1~mJeQ`: in alphanumeric items holding DBCS characters "Each space character is represented by the SBCS code for space."
   - General MOVE statement, VC 11.0 en `coCjRdkXPXzYULBDaoBD8g` (and SE 4.0 SP2 `lhpdfa02.htm` [VSC2][MF]): "If either the sending or receiving item is a DBCS (USAGE DISPLAY-1) item, then both must be DBCS items"; table: Non-NCHAR DBCS -> Alphanumeric "No/4e". This contradicts even the moves Cobaltite already executes (DBCS -> shorter/equal alnum).
   - NCHAR chapter MOVE `ASaMQchGp~OmdZ2nUkY8IA` (only with NCHAR): NCHAR -> alphanumeric "moved, unchanged ... truncated or padded on the right with SBCS spaces."
   - DBSPACE (ja `HRCDRHCDIR2J`): with NODBSPACE "2 バイトの空白文字は、2 字の ASCII の空白文字 (x"2020") になります"; default DBSPACE when MF"integer" > 7; DBCS"3" itself does not set it (DBCS ja `HRCDRHCDIR2I`).
   - Proposal: (a) with NODBSPACE execute: pad with x"20" bytes (DBCS space = SBCS spaces, so MOVE (DBCS) and Mixed Data Items agree, any parity); (b) with DBSPACE keep the refusal, but reword it to cite the conflict (`HRLHLHDBCS16` DBCS spaces vs `40QTXoFe5w1Rp8oV1~mJeQ` SBCS spaces vs `coCjRdkXPXzYULBDaoBD8g` not allowed) and name a user option. Optional user-declared setting (not a manual behaviour, must be opt-in and reported as such), e.g. `[micro-focus] dbcs-to-alphanumeric-padding = "dbcs-space" | "sbcs-space" | "refuse"` (default refuse), each value pinned by a test naming the page it follows. Odd padding with "dbcs-space" stays refused (half a DBCS space, no page).
3. DBCS comparison with an alphanumeric operand (1 program): keep the refusal.
   - Relation Conditions (DBCS) `BhBiya9FNlxj9YI324stIA` = `HRLHLHDBCS0ZU902`, MFE 3.0 `lhdbcs0z.htm`: "Each operand must be either a group item or of class DBCS."
   - Figurative Constants `HRLHLHDBCS01U777`: "Only the figurative constant SPACE(S) can be a DBCS literal."
   - DBSPACE"MIXED" (`HRCDRHCDIR2J`) only widens comparisons with SPACE (already allowed), not with alphanumeric data.
   - NCHAR Relation Conditions `6bbi5lBF0cN6sXn_1w_1QA` has no "each operand" rule, but only applies with NCHAR.

Recommendation for the PM/user: ask downstream whether their real build uses NCHAR/JAPANESE (Japanese MF shops usually do) rather than DBCS"3". If so, the right work item is NCHAR-chapter support (quoted all-DBCS literal = NCHAR literal; NCHAR -> alnum padded with SBCS spaces; alnum -> NCHAR converts SBCS to DBCS equivalents, which needs a documented conversion table, not yet found), all with page IDs above. Under DBCS"3" only item 2(a) is executable from the manuals.

Tests to pin (one per conclusion, each naming the page):
- `dbcs_value_quoted_literal_is_alphanumeric_refused` (HRLHLHDBCS0X, HRLHLHDBCS01S015): PIC N VALUE '…' refused; VALUE N"…"/G"…"/SPACE accepted.
- `dbcs_move_to_longer_alphanumeric_nodbspace_pads_sbcs` (HRLHLHDBCS16, HRCDRHCDIR2J, 40QTXoFe5w1Rp8oV1~mJeQ): NODBSPACE, even and odd pads, receiver gets x"20".
- `dbcs_move_to_longer_alphanumeric_dbspace_refused` (HRLHLHDBCS16, 40QTXoFe5w1Rp8oV1~mJeQ, coCjRdkXPXzYULBDaoBD8g): message names the conflict.
- if the option is added: one test per value of the option.
- `dbcs_compare_with_alphanumeric_refused` (HRLHLHDBCS0ZU902, HRLHLHDBCS01U777).
- `nchar_and_dbcs_mutually_exclusive` only when NCHAR support is taken up (HRCDRHCDIR4J).

Follow-up 12:53: the wider search (all versions, ja, amc, Wayback, web) changes nothing; see Notes.
No code, no commits, no EC2.

### Production defaults (new fact 2026-12-22: VC cob64, COBFLAGS COPYLIST HOSTARITHMETIC NOBWZSTAR NODBCHECK NATIVE-FLOATING-POINT NOQUERY STDERR; no DBCS/NCHAR given)
Conclusion: under the VC defaults the DBCS chapter applies all the same, so the three cases fall under the same rules as above. Each default and the page it comes from:
- `DIALECT"MF"` is the default (HRCDRHCDIR2P), and its list sets `DBCS"3"`, `DBSPACE` and `DBCHECK` (HRCDRHCDIRB7, VC 8.0 and 11.0 ja; the production `NODBCHECK` overrides `DBCHECK`).
- Against that, the DBCS page gives the default as `DBCS"3"` (Windows) or `NODBCS` (UNIX). VC 5.0, 8.0 and 11.0 ja `HRCDRHCDIR2I` all say 「DBCS"3" (Windows) または NODBCS (UNIX)」. cob64 suggests UNIX, so the two pages conflict for this user. This is already recorded in docs/compatibility.md ("National and DBCS items of Micro Focus"), where Cobaltite refuses DBCS items on UNIX unless the program or the options give DBCS/NODBCS. That is why downstream had to add DBCS"3". No page describes what `NODBCS` does with PIC N; uxMmQaJOlcy6rT_Ig6P1lA only says the DBCS directive "makes your COBOL compiler recognize two data categories in which data is stored in DBCS".
- `NCHAR` default is `NONCHAR` (HRCDRHCDIR4J); `JAPANESE` default is `NOJAPANESE` (HRCDRHCDIR8V). So the NCHAR chapter does not apply.
- `NSYMBOL` default is `NSYMBOL"DBCS"` (HRCDRHCDIR8A, VC 5.0/8.0/11.0 ja). PIC N without USAGE is DISPLAY-1, i.e. DBCS, and an N"…" literal is a DBCS literal. PICTURE clause, VC 11.0 en `CO0sjK6eooh6Hh~bp4JtFQ`: "represents a DBCS character when USAGE DISPLAY-1 is specified, or when no USAGE clause is specified and the NSYMBOL"DBCS" Compiler directive is in effect".
- `DBSPACE`: set by DIALECT"MF" (HRCDRHCDIRB7) and the default above MF"7" (HRCDRHCDIR2J). The DBCS space is the system's (X'8140' in Shift JIS), not x"2020". So option 2(a) of the Result (NODBSPACE) does not apply to this user; the padding conflict stands for them.
- `SOURCETABSTOP` default is "8" on the command line, "4" in the IDE (HRCDRHCDIRCE); cob64 is the command line, so "8".
- `EOF-1A` default is EOF-1A on Windows, NOEOF-1A on UNIX (GUID-F58A04C3).
- `DBCHECK` default is on (HRCDRHCDIR2H). Production gives `NODBCHECK`, so DBCS literals are not checked for valid 16-bit characters (no message 1048).
What each construct is under these defaults:
- PIC N (no USAGE): class DBCS (NSYMBOL"DBCS" + DBCS"3").
- G"…" and N"…": DBCS literals (GEoubXVR_PHJ8~9u6TyH7A, "N" literal 27YnmVgN9PuC0ktMp_jxfQ: "equivalent to the DBCS literal").
- Shift-JIS bytes inside '…': a mixed literal of category alphanumeric, "not DBCS, regardless of whether it includes DBCS characters" (FuJ~ooc9Kph9kw~JYp22Bw = HRLHLHDBCS01S015).
- Shift-JIS bytes in comments: "SBCS and DBCS characters can be mixed freely in comments and comment-entries" (K8_HEB6pEp2gHPA_87vnYg). In alphanumeric data: allowed, treated as alphanumeric bytes (Mixed Data Items 40QTXoFe5w1Rp8oV1~mJeQ).
- PIC N VALUE '…': not allowed (6Tlwicy59myjFRX_0OWDvA = HRLHLHDBCS0X, with HRLHLHDBCS01S015). Same as case 1 above.
- MOVE PIC N ↔ alphanumeric: mixing allowed, bytes unchanged (jSj7xr8gYPnWsUpxtWCAAA = HRLHLHDBCS16). The padding of a longer alphanumeric receiver conflicts with DBSPACE in effect, as in case 2 above. The general MOVE page coCjRdkXPXzYULBDaoBD8g forbids the move altogether.
- Comparisons: each operand a group or class DBCS; SPACE allowed (BhBiya9FNlxj9YI324stIA = HRLHLHDBCS0ZU902, HRLHLHDBCS01U777). Same as case 3 above.
Version note: VC 11.0 en LR = VC 12.0 en LR for these pages (the 12.0 MOVE pages are byte-for-byte the same text). Directive pages were read in the ja editions 5.0/8.0/11.0, which agree. microfocus.com/documentation/visual-cobol/vc{80,90,100}/EclUNIX/HRCDRHCDIR2I.html, HRCDRHCDIRB7, HRCDRHCDIR4P answered HTTP 444 (2026-12-22).
Suggestion for the PM: Cobaltite could accept "platform = unix" plus the DIALECT"MF" list as giving DBCS"3"/DBSPACE. That is a design decision on the HRCDRHCDIR2I vs HRCDRHCDIRB7 conflict, already documented; it is not new evidence.
Tests to pin: `mf_defaults_dialect_mf_sets_dbcs3_dbspace` (HRCDRHCDIRB7, HRCDRHCDIR2I), `mf_nsymbol_default_pic_n_is_dbcs` (HRCDRHCDIR8A, CO0sjK6eooh6Hh~bp4JtFQ), `mf_quoted_sjis_literal_is_alphanumeric` (HRLHLHDBCS01S015), `mf_sourcetabstop_default_8` (HRCDRHCDIRCE), `mf_eof1a_default_by_platform` (GUID-F58A04C3); several may already exist (compatibility.md cites these pages).

## Notes for others
Draft for docs/evidence.md (and zh/ja), section "MF DBCS"3": PIC N VALUE, MOVE to alphanumeric, comparisons (T0190, 2026-12-22)":
- reference/micro-focus/visual-cobol-11.0-en (toc-language-reference.tsv, DBCS chapter and Rocket DBCS extensions chapter): VALUE (DBCS) 6Tlwicy59myjFRX_0OWDvA, Mixed Literals FuJ~ooc9Kph9kw~JYp22Bw, Mixed Data Items 40QTXoFe5w1Rp8oV1~mJeQ, MOVE (DBCS) jSj7xr8gYPnWsUpxtWCAAA, Relation Conditions BhBiya9FNlxj9YI324stIA, general MOVE coCjRdkXPXzYULBDaoBD8g, NCHAR VALUE/MOVE/relation 11jP3WvYALZpE9SAOnBsOQ / ASaMQchGp~OmdZ2nUkY8IA / 6bbi5lBF0cN6sXn_1w_1QA, chapter intro ChaNz~ntN~q7s4oGmJTnsw: strict for DBCS; MOVE pages contradict each other on DBCS<->alnum.
- enterprise-developer-2.1-en and visual-cobol-3.0..11.0-ja HRLHLHDBCS0X/16/0ZU902/01U777/01S015: same text as VC 11.0 en.
- mainframe-express-3.0 lhdbcs0x/0z/16.htm, server-express-4.0-sp2 lhdbcs01.htm/lhedbc01.htm/lhpdfa02.htm (dialect icons): mixing and relaxed editing are [MF]; general MOVE "both must be DBCS items" is [VSC2][MF]; no other relaxation.
- visual-cobol-11.0-ja directives DBCS HRCDRHCDIR2I, DBSPACE HRCDRHCDIR2J, NCHAR HRCDRHCDIR4J, JAPANESE HRCDRHCDIR8V, NSYMBOL HRCDRHCDIR8A, OLDSTRMIX HRCDRHCDIR4S: NCHAR/JAPANESE exclusive with DBCS; no directive relaxes VALUE or comparisons under DBCS.
- vcedmessages-12.0-en toc.json titles (DBCS/VALUE): COBCH0281 "Illegal use of DBCS field" (ilj1742953160672) and COBCH0215 (ios1742953155760), fetched 2026-12-22 from docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<id>.html: no severity, no rule beyond the LR.
- Web search "Micro Focus COBOL PIC N VALUE alphanumeric literal DBCS"3" error" (2026-12-22): only microfocus.com copies of the same LR pages and COBCH1048/1091; nothing new.
- Not found anywhere: the SBCS->DBCS conversion table of NCHAR MOVE ("equivalent double-byte characters"); what fills half a DBCS space.
Follow-up search 2026-12-22 (MOVE DBCS -> longer alphanumeric under DBSPACE, odd pad). No manual or edition resolves the conflict; all three texts are unchanged from the 1990s to 12.0:
- reference/micro-focus, grep "padded on the right with|padded with DBCS|DBCS spaces" over all folders: hits in ED 2.1 en, MFE 2.5 SP1/3.0, NX 3.0/3.1/4.0/5.0/5.1 WP1, OC 4.1, OC 4.1.20 unix, OCDS 4.1.40/4.2, SE 1.0/2.0/2.0.11 SP1/2.2 SP1/4.0 SP1/4.0 SP2/5.0/5.1 WP2, SE EE 6.0 unix, VC 11.0/12.0 en.
- General MOVE "both must be DBCS items" and table DBCS -> alnum "No/4e" (only "DBCS receiving ... padded with DBCS spaces"): OC 4.1 lrpdfa.htm (rule 3, [VM] icon) through SE 4.0 SP2 lhpdfa02.htm ([VSC2][MF]), studio EE 6.0 HRLHLHPDFA02, VC 11.0 coCjRdkXPXzYULBDaoBD8g, VC 12.0 Dia~MFEhXJ0FD4eLtnMpHQ (same wording).
- MOVE (DBCS) "mixed freely" [MF] + "padded on the right with DBCS spaces": MFE 3.0 lhdbcs16.htm, NX 5.0/5.1 WP1, SE 4.0 SP1/5.0/5.1 WP2 lhdbcs16.htm, SE 4.0 SP2 lhdbcs01.htm, ED 2.1 en HRLHLHDBCS16, VC 11.0 jSj7xr8gYPnWsUpxtWCAAA, VC 12.0 6UlFPq15~cAD0ZgL729Pbw (identical to 11.0); NX 3.1 nx31books/atdbcs.htm 4.15.8 (Wayback capture 20210622004630, fetched 2026-12-22): same.
- Japanese: SE 5.0-ja and 5.1-ja lhdbcs01.htm (Shift_JIS): MOVE 「自由に混在させてよい」「受取り側項目の右側部分に全角の空白が埋められる」; 混合データ項目 「空白は半角で表わされる」 — same conflict. ED 2.1-11.0 ja and VC 3.0-11.0 ja HRLHLHDBCS16 (all 19 copies): 「受信項目の右側に全角の空白が埋め込まれる」, same.
- NX 5.0 ja PDFs (lrpubb.pdf, atpubb01.pdf): pdftotext lacks the Adobe-Japan1 CMap, text garbled, not readable here; the same content is in the SE 5.x ja HTML above.
- amc.rocketsoftware.co.jp (2026-12-22): VC120/Eclipse/HRLHLHDBCS16.html, ED120/Eclipse/HRLHLHDBCS16.html, VC120/Eclipse/mf-toc.html, NE50/lhdbcs01.htm, NE50/books/, NE51/books/, NE50/mf-toc.html: 404. SE40SP2/lhdbcs01.htm: 200, same bytes as reference. SE40/lhdbcs01.htm: 200, same text. SE40SP2/atdbcs.htm, atdbcs01.htm: 404.
- microfocus.com/documentation/net-express/nx31books/atdbcs.htm: 404 live; Wayback as above.
- Odd pad: no page in VC 11.0 en/ja (grep "odd number|half of|split" + DBCS, 「奇数」) speaks of it. The only related sentence is Mixed Data Items / Mixed Literals: "It is the programmer's responsibility to ensure that the two halves of a DBCS code do not get separated" (bytes moved as they are; covers truncation, not padding).
- Web searches (2026-12-22): "Micro Focus knowledge base MOVE PIC N DISPLAY-1 to PIC X padding DBCS space alphanumeric"; "community.rocketsoftware.com OR portal.microfocus.com DBSPACE DBCS MOVE alphanumeric "DBCS space" padding": only copies of the same LR pages (HRLHLHDBCS16, HRLHLHPDFA02, NCHAR HRLHLHEDBC0Y) and IBM pages; no KB article, no forum thread. reference/micro-focus/community (7 threads) and web/ have nothing on DBCS.
Third round 2026-12-22 (13:47-13:53):
- reference/micro-focus/personal-cobol-1.1 (PCW 1.1, 1996), grep dbcs|DBSPACE|double byte|8140: only oocobol.err 91 "Invalid double byte character string" and the class DBCSCharacterArray (chararry.cbl). Nothing on MOVE padding.
- visual-cobol-{5.0,8.0,11.0}-ja HRCDRHCDIR2I/2J/2H/4J/8A/8V/CE/26, HRCDRHCDIR2P, HRCDRHCDIRB7 (8.0, 11.0), GUID-F58A04C3: the defaults listed in Result.
- microfocus.com/documentation/visual-cobol/vc80|vc90|vc100/EclUNIX/HRCDRHCDIR2I.html, vc80 HRCDRHCDIRB7/HRCDRHCDIR4P: HTTP 444.
- Not done (priority moved to the production defaults): KB/community Wayback, COBOL/2, Workbench, Toolset, MF COBOL 3.x/4.x Japanese editions, release notes, the DBSPACE page in every version, and another extractor for the NE 5.0 ja PDFs.
Fourth round 2026-12-22 (13:53-14:06): HRCDRHCDIRB7 vs HRCDRHCDIR2I, and third-party/errata search.
- How a DIALECT list applies: VC 11.0 ja HRCDRHCDIR0X ("how to read the directives") says each page's Default is the directive's default, and 「DIALECT 指令を特定の値に設定すると、一部の指令に値が設定されて、デフォルト値や、ユーザーが設定した値がオーバーライドされる場合があります」. So the list applies when DIALECT is set to a value. VC 9.0 Eclipse UNIX HRCDRHCDIR2P (Wayback 20250419083345): "Default: DIALECT"MF"" ... "Depending on the setting of dialect, various other Compiler directives are set by default" ... "ALIGN"2 OPT" DIALECT"MF" This also sets ALIGN to ALIGN"8 OPT", since the MF dialect sets the directives to their default values." The same text is in VC 11.0 ja HRCDRHCDIR2P. Whether the *default* DIALECT"MF" applies its list is not stated.
- UNIX editions: VC 9.0 Eclipse UNIX HRCDRHCDIR2I (Wayback 20250429075942) and VC 5.0 Eclipse UNIX HRCDRHCDIR2I (Wayback 20220516123603): "Default: NODBCS" (no Windows value shown). The UNIX edition of HRCDRHCDIRB7 (MF dialect list) has no capture in CDX for vc*/EclUNIX. The Wayback fetch of vc90/EclUNIX/HRCDRHCDIRB7.html gave 404; later CDX queries gave "Temporarily Offline".
- Server Express 4.0 SP2 (UNIX, Japanese cyadir.htm, Shift_JIS): DBCS 「デフォルト値 NODBCS」; DIALECT 「デフォルト値 DIALECT"ANS85"」. In the DIALECT table the ANS85/BS2000/ISO2000 columns have NODBCS NODBSPACE, the MF column has DBCS"3" DBSPACE. So on the UNIX product before VC the default dialect's list agreed with NODBCS. VC changed the DIALECT default to "MF" but kept the NODBCS (UNIX) default on HRCDRHCDIR2I. MF directive: SE EE 6.0 SP1 unix HRCDRHCDIR4E "Default: MF"12" (Dialect) ... MF"7" sets DBCS"2" immediately. If integer > 7, sets DBCS"3" and DBSPACE immediately." VC 11.0 ja HRCDRHCDIR4E (now LANGLEVEL, default LANGLEVEL"24") 「integer > 7 の場合は、DBCS"3" および DBSPACE が直ちに設定されます」 (on being specified).
- SE 4.0 SP2 mgdirs.htm: the DIALECT directive replaces USE/.dir files; "the Compiler directives required by that dialect are then set for you". Nothing on DBCS defaults.
- Release notes / upgrade guides (reference/micro-focus/visual-cobol-10.0-en, -11.0-en, -2.0-en PDFs): nothing on DBCS/DIALECT defaults or errata. One hint: Upgrading_to_VC_for_VS_100.pdf, "Treatment of DBCS literals": under NCHAR in Net Express an all-DBCS quoted literal was NCHAR; "In Visual COBOL, all literals that are surrounded by quotes without any character specified (B", N", etc...) are always treated as alphanumeric. Note: In the following scenario, the literal is still treated as a NCHAR literal: 01 data-item pic N value "dbcs-charaters"." This is the NCHAR context, not DBCS"3"/NODBCS. It is MF's own statement that PIC N VALUE "…" is accepted under NCHAR in VC.
- Cumulative_changes_NX_to_VC_for_VS.pdf: DBSPACE gained "MIXED" (no padding rule).
- microfocus.com live: vc{80,90,100}/EclUNIX/HRCDRHCDIR2I.html → HTTP 444; daanalytics.microfocus.com VC40/EclUNIX/* → 404; 10252761.microfocus.com sxrdo → no answer.
- Web searches 2026-12-22, each answered only with MF doc pages (HRCDRHCDIR2I 6.0 EclWin "DBCS"3" (Windows) or NODBCS (UNIX)", VC 3.0/4.0 "NODBCS", NSYMBOL VC23 default DBCS) and no third-party resolution:
  1. Micro Focus Visual COBOL DBCS directive default NODBCS UNIX DIALECT"MF" DBCS"3"
  2. Visual COBOL UNIX PIC N 日本語 DBCS 指令 コンパイル エラー NODBCS
  3. Micro Focus COBOL migration Windows to UNIX DBCS directive default difference PIC N
  4. "DBCS" "NODBCS" Micro Focus COBOL Linux 日本語 PIC N 既定値
  5. Micro Focus COBOL "DIALECT" default directives "set by default" DBCS UNIX "cobol.dir" release notes documentation correction (found cobol.dir page HHBUCHCOMP09: a system-wide file can override defaults; it reads $COBDIR/etc/cobol.dir)
  6. Micro Focus COBOL Server Express UNIX "DBCS" directive PIC N compile error stackoverflow OR tek-tips (no SO/tek-tips thread; one HPE community thread on the MF compiler, unrelated)
  7. COBOL 全角 空白 埋め PIC N PIC X 転記 Micro Focus 半角 全角 パディング (only Fujitsu/Hitachi manuals, not evidence for MF)
  8. Qiita OR Zenn "Visual COBOL" OR "Server Express" DBCS 指令 日本語 PIC N コンパイル (no Qiita/Zenn hits)
  9. Micro Focus knowledgebase "DBSPACE" OR "DBCS space" MOVE "PIC X" receiving padded x"8140" (no KB article)
- No errata, no KB article and no community post found for either conflict.
- Partial conclusion on B7 vs 2I: the reading key (HRCDRHCDIR0X), the UNIX editions (VC 5.0/9.0 EclUNIX "Default: NODBCS") and SE 4.0 SP2 (UNIX) all support NODBCS for a UNIX compile that sets neither DIALECT nor MF/LANGLEVEL. Not settled: HRCDRHCDIR2P's "the MF dialect sets the directives to their default values" with the B7 list (written once for all platforms; its UNIX edition is not captured). Still no page says what NODBCS does with PIC N / N"…". Also possibly relevant: $COBDIR/etc/cobol.dir (HHBUCHCOMP09) can hold site directives; asking downstream for its content is a question to them, not a compiler probe.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
