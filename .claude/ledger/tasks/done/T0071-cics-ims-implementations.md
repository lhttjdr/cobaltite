---
id: T0071
title: "CICS and IMS: implementations, translator options, what differs (research)"
owner: manual-researcher
state: merged
priority: high
size: M
estimate_h: 2
actual_min: 15
progress: 100
started: 2026-12-21 23:58
finished: 2026-12-22 00:14
worktree:
branch:
depends: []
claims: []
evidence:
  - ED 11.0 ja BKMDMDINTRS007, BKMDMDINTRS009, HRCDRHCDIR9K, HRCORHCPRE01-07, GUID-32A6B455, HRCDRHCDIRB5, HCOMCMJCLOS027, HRJRRHJENV10, GUID-EA5A6DC3, GUID-0D26A918
  - VC 11.0 ja HRCDRHCDIR1T; ED 2.1 en HRLHLHCLANU943
  - CICS TS 5.3 APG SC34-7401-00 ch. 7 pp. 79-94; APR SC34-7402-00 Appendix A
commits: []
updated: 2026-12-22 00:48
---

## Brief

Question from the user (2026-12-21): for subsystems, is there the same kind of coupling as precompiler → database (docs/precompilers.md)? Are subsystems shared by all dialects, or do they need adapting? Cobaltite today runs CICS by the CICS TS manuals whatever --dialect is, in ASCII, and keeps Enterprise Developer differences only as notes (docs/cics.md "Enterprise Developer of Micro Focus", "Values and characters"); there is no setting of the implementation, unlike [database] kind (docs/input.md "A database for Pro*COBOL").

Answer for CICS (EXEC CICS, BMS) and IMS (EXEC DLI, CALL 'CBLTDLI', IMS TM):
1. Which implementations the manuals in reference/ cover (CICS TS for z/OS, Micro Focus Enterprise Developer / Enterprise Server, others found), and for commands Cobaltite supports (docs/cics.md "Commands") where an implementation's manual states different behaviour, not just support labels.
2. The translator: what turns EXEC CICS / EXEC DLI into CALLs in each implementation (separate translator, compiler option or directive of Micro Focus), and which translator options can change what a running program sees (as Pro*COBOL COMP5/FORMAT do for the generated COBOL).
3. Data representation: EBCDIC vs ASCII in Enterprise Developer (its CHARSET or similar settings and what CICS commands then see), binary byte order of EIB and PCB fields.
4. Whether the dialect matters at all (e.g. ED with ENTCOBOL emulation), or only the implementation.
5. Recommendation: does Cobaltite need a setting of the implementation, like [cics] kind = "cics-ts" | "enterprise-developer", and what would it switch.

Rules: manuals only (reference/ first, then amc.rocketsoftware.co.jp, IBM docs, the Wayback Machine); cite manual, version and page ID; never run or compare with vendor products. Research only: write NOTHING under docs/ (other tasks hold those files); put the search record and the conclusion in this task file (Log, Result), with the page IDs, so the PM can write docs/precompilers.md and cics.md from it. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-21 23:59 → 2026-12-22 00:14 manual-researcher (15 min)

## Log

- 2026-12-21 23:58 PM: entered and dispatched on the user's request ("直接调研吧")
- 2026-12-21 23:59 manual-researcher: started; read docs/precompilers.md, docs/cics.md (Commands, Values and characters, Enterprise Developer), the CHARSET"EBCDIC" notes of docs/compatibility.md, the CICS/ED rows of reference/README.md. progress 10 (counted by the 5 questions of the brief)
- 2026-12-22 00:00 manual-researcher: local ED 11.0 ja BKMDMDINTRS004/007, VC 11.0 ja HRCDRHCDIR1T (CHARSET), HRCDRHCDIR4I (NATIVE), HRCDRHCDIR61 (SIGN); ED 2.1 en HRLHLHCLANU943 (COMP-X stored like BINARY, high-order bytes first)
- 2026-12-22 00:02 manual-researcher: fetched from amc ED110: HRCDRHCDIR9K, BKMDMDINTRS009, HRCORHCPRE01-07, GUID-32A6B455, HRCDRHCDIRB5, HCOMCMJCLOS027, HRJRRHJENV10, GUID-426871B3, GUID-43FEF0F7, GUID-345C9D67, GUID-EA5A6DC3, GUID-0D26A918, GUID-4C77F9EC, GUID-DDCF8AB3, HCOMCMDEVES001, the BMS directive list (HRCORHBMSD01, PCOMP, BINARY, LEVEL, ALIGN). progress 60
- 2026-12-22 00:05 manual-researcher: CICS TS 5.3 APG SC34-7401-00 ch. 7 pp. 79-94 (integrated translator, translator options); APR SC34-7402-00 Appendix A (EIBCALEN PIC S9(4) COMP, EIBDATE COMP-3). progress 80
- 2026-12-22 00:08 manual-researcher: web: TXSeries 8.2/10.1 data conversion pages (IBM Docs gave index pages only); the MF_CHARSET text is the same in ED 2.3, 3.0 and 7.0. Cobaltite checked: XOPTS is handled nowhere (grep of crates, apps, docs); CHARSET"EBCDIC" is supported but refuses EXEC CICS and EXEC DLI (compatibility.md)
- 2026-12-22 00:10 manual-researcher: copied 22 fetched ED 11.0 ja pages into reference/micro-focus/enterprise-developer-11.0-ja/ (reference/ is gitignored; README and SHA256SUMS not edited, as the PM asked). List in Result. progress 95
- 2026-12-22 00:14 manual-researcher: Result written; state review. progress 100

- 2026-12-22 00:48 pm: research-only, results in this file, no commits; closed (follow-ups T0114–T0121)

## Result

### Conclusion

No implementation setting (`[cics] kind`) is needed now. What changes what a CICS or IMS program sees comes from three things: the program's character set (CHARSET, which some DIALECTs set), the translator or preprocessor options, and the few values that Enterprise Developer fixes. Cobaltite already has CHARSET, and the description already supplies those values. Translator options are the one piece still missing. Unlike EXEC SQL, there is no second axis like the database: CICS TS and ED implement one API, IBM's, and ED describes itself as a subset of it.

1. **Implementations in reference/.**
   - The manuals cover CICS TS for z/OS 5.2 and 5.3 (IBM), CICS/MVS 2.1.2 (1991), and Micro Focus/Rocket Enterprise Developer and Enterprise Server 11.0 ("CICS サポート コマンド" and the COBEC messages).
   - TXSeries (IBM's distributed CICS) also exists, but none of its manuals is in reference/, and the pages found say nothing about the encoding or byte order of the EIB.
   - For the commands that Cobaltite runs, ED states different behaviour only in these places:
     - fixed values: ASSIGN ABDUMP and ABPROGRAM give x"00", USERNAME gives spaces (already in cics.md);
     - options that are only syntax-checked and then ignored;
     - DELAY may differ by 1 second;
     - VERIFY PASSWORD has an extra failure case;
     - data tables are not supported (GUID-EA5A6DC3).
   - IMS in ED: GSAM record search arguments (RSA) and undefined-length GSAM records are not supported (GUID-0D26A918).
2. **Translator.**
   - CICS TS uses either the separate translator or the integrated translator of Enterprise COBOL. The integrated one needs the compiler options CICS, LIB, NODYNAM and RENT. EXEC DLI needs the translator option DLI, written as XOPTS(DLI). A batch DL/I program gives XOPTS without CICS.
   - ED uses the CICS ECM preprocessor, through the directive CICSECM (native COBOL only). The same ECM handles EXEC DLI with CICSECM(EXECDLI) and turns it into CBLTDLI calls.
   - CICS TS options that change what a running program sees:
     - LINKAGE/NOLINKAGE: DFHEIBLK and DFHCOMMAREA are inserted or not;
     - SYSEIB: the program uses the system EIB, the application EIB is not updated, and every command behaves as if NOHANDLE were coded;
     - LENGTH/NOLENGTH: a default LENGTH is generated or not;
     - SP, CPSM, FEPI, DLI and EXCI decide which command sets are accepted at all (without SP, the SPI commands are rejected at translate time).
   - EDF and DEBUG affect only the EDF debugging facility.
   - ED options with the same kind of effect:
     - LINKAGE=YES|NO: the same as IBM's LINKAGE;
     - FUNCTION=ABEND|NOOP: an unsupported command abends at run time or is treated as a comment (the default is a compile error);
     - OPTION=ABEND|NOOP|IGNORE: the same for unsupported options;
     - EXCI=YES|NO and EXECDLI.
   - ED's option list has no counterpart of SYSEIB or NOLENGTH.
3. **Data representation.**
   - CICS TS is always EBCDIC. The binary fields of the EIB are big-endian (EIBCALEN PIC S9(4) COMP), and EIBDATE and EIBTIME are packed decimal.
   - In ED the program's CHARSET decides, and the default is ASCII.
     - The Enterprise Server variable MF_CHARSET (A or E, default ASCII) chooses the server's character set.
     - Programs must be compiled with the matching CHARSET. If ASCII and EBCDIC programs are mixed, converting between them is the user's job.
     - DIALECT"ENTCOBOL" and the other mainframe dialects set CHARSET"EBCDIC". So an ED program compiled for Enterprise COBOL sees the EIB character fields, the DFHAID values and the file data in EBCDIC, as on z/OS.
   - Byte order:
     - Micro Focus stores COMP, BINARY and COMP-X with the high-order bytes first on every platform (ED 2.1 HRLHLHCLANU943). Only COMP-5 depends on the platform.
     - The IBM copybooks declare the binary fields of the EIB and the PCB as COMP. So they are big-endian in both implementations; only COMP-5 and Cobaltite's internal integers could differ.
     - No manual found shows ED's own DFHEIBLK copybook.
   - BMS: the BMS directives of ED (list in HRCORHBMSD01) have no character-set option.
4. **Dialect.**
   - The dialect matters only in two ways:
     - through CHARSET: DIALECT"ENTCOBOL", "MVS", "OS390", "OSVS", "VSC2x", "COB37x", "DOSVS" and "BS2000" set CHARSET"EBCDIC";
     - through AMODE: mainframe-format pointers and BLL cells (HCOMCMDEVES001).
   - ED's EXEC DLI supports both the OSVS and the VS COBOL II dialect (GUID-32A6B455).
   - No page found makes the meaning of a CICS command depend on the dialect.
5. **Recommendation.**
   - Do not add `[cics] kind`. The CICS TS manuals stay the specification, and ED-only facts stay notes, as now: ED describes itself as a subset of IBM's API, and its own differences are values that the description provides.
   - Take translator options as directives instead: IBM's `CBL XOPTS(...)` in the source and Micro Focus's `CICSECM(...)`.
     - Accept LINKAGE/NOLINKAGE (LINKAGE=YES/NO) and DLI/EXECDLI.
     - Refuse SYSEIB, NOLENGTH, FUNCTION=NOOP/ABEND, OPTION=NOOP/ABEND/IGNORE, EXCI and SP until they are implemented, each refusal naming its page.
     - Today XOPTS is handled nowhere.
   - Character set: follow CHARSET and the DIALECTs that set it. The real adaptation is to lift the current refusal of EXEC CICS and EXEC DLI under CHARSET"EBCDIC".
     - Then the EIB character fields, the DFHAID and DFHBMSCA values, and the data of the COMMAREA, TS and TD queues and files are EBCDIC.
     - They are converted only where data leaves the program (the screen and the output).
   - A `--dialect ibm` run in EBCDIC would match CICS TS exactly. Whether Cobaltite's IBM dialect runs in EBCDIC was not checked here; it is open.
   - Optional later: ED's FUNCTION and OPTION behaviour could become a `[cics]` setting for unsupported commands. Cobaltite's refusal already matches ED's default, a compile error.

### Evidence

- ED 11.0 ja BKMDMDINTRS007: "IBM CICS のコマンドレベル API の広範なサブセットがサポートされており…MSS のいくつかの CICS API は、メインフレームが返す値ではなく、固定されたデフォルト値を返します。"
- ED 11.0 ja BKMDMDINTRS009: "CICS コマンド構文は…CICS External Compiler Module (ECM) プリプロセッサによって認識されます…そのコマンドをプログラムの記述言語のネイティブ文に置き換えます。"
- ED 11.0 ja HRCDRHCDIR9K (CICSECM): "プログラム内の EXEC CICS 文を、CICS API ランタイム呼び出しに置き換えます。制約事項: この指令はネイティブ COBOL でのみサポートされます。" Default NOCICSECM.
- ED 11.0 ja, the CICSECM option pages:
  - HRCORHCPRE01 lists EXCI, EXECDLI, FUNCTION, HIDE, LINKAGE, OPTION and SEVERITY.
  - HRCORHCPRE02 FUNCTION: "FUNCTION=ABEND サポートされていない関数が実行時に異常終了する…FUNCTION=NOOP…コメントとして扱う…デフォルトでは…コンパイラ エラーとして扱います。"
  - HRCORHCPRE05 OPTION=ABEND|NOOP|IGNORE: "OPTION=IGNORE サポートされていない関数を実行時に無視する".
  - HRCORHCPRE04 LINKAGE=YES (the default) inserts DFHEIBLK and COMMAREA and updates the USING phrase.
  - HRCORHCPRE07 EXCI=YES|NO.
- ED 11.0 ja GUID-32A6B455 (EXEC DLI 文): "このプリプロセッサはこれらの文を CBLTDLI 呼び出しに変換します…Enterprise Developer は、OSVS および VS COBOL II 方言の両方をサポートします。重要: EXEC DLI 文を含む IMS コードをコンパイルするには、CICSECM EXECDLI 指令を指定する必要があります。"
- ED 11.0 ja HRCDRHCDIRB5 (ENTCOBOL DIALECT の設定): the list includes CHARSET"EBCDIC", DEFAULTBYTE"00", IBMCOMP, HOSTNUMMOVE and NOTRUNC, but not AMODE.
- VC 11.0 ja HRCDRHCDIR1T (CHARSET): "CHARSET"EBCDIC" を指定すると直ちに DEFAULTBYTE"0" が設定され、最後に SIGN"EBCDIC" および NATIVE"EBCDIC" が設定されます。" The default is CHARSET"ASCII".
- ED 11.0 ja HCOMCMJCLOS027 (ASCII/EBCDIC): "デフォルトでは、Enterprise Server は ASCII 文字セットを使用します…MF_CHARSET=E または MF_CHARSET=A…プログラムは、エンタープライズ サーバーの文字セットと一致する CHARSET コンパイラ指令を使用してコンパイルする必要があります…ASCII プログラムと EBCDIC プログラムは混合しないでください。"
- ED 11.0 ja HRJRRHJENV10: MF_CHARSET=A|E|ASCII|EBCDIC, default ASCII.
- ED 11.0 ja GUID-426871B3 (データ変換): CICS on the mainframe runs in EBCDIC. Most migrated applications are converted to ANSI or ASCII. An application that keeps EBCDIC on the server, with an ASCII client, needs data conversion macros.
- ED 11.0 ja GUID-43FEF0F7 and GUID-345C9D67: the SIT's Local CCSID (EBCDIC), and MFCCSIDMAP, which maps it to the ASCII CCSID for ASCII regions (conversion of containers and web data).
- ED 11.0 ja GUID-EA5A6DC3 (CICS 既知の問題点): DELAY may differ by 1 second. VERIFY PASSWORD returns NOTAUTH 2 in a failure case that the mainframe does not have. Data tables are not supported.
- ED 11.0 ja, IMS:
  - GUID-0D26A918 (IMS 既知の問題点): GSAM record search arguments and undefined-length records are not supported.
  - GUID-4C77F9EC: hexadecimal values in sources, MFS and DBD need care in ASCII/EBCDIC conversion.
  - GUID-DDCF8AB3: IMSDBUEA converts segments from EBCDIC to ANSI, following the layout in an .slf file.
- ED 11.0 ja HCOMCMDEVES001: mainframe-format pointers and CICS BLL cells can be redefined as PIC S9(9) COMP; AMODE controls this.
- ED 2.1 en HRLHLHCLANU943: "A COMPUTATIONAL-X item is always stored using the same storage scheme as BINARY items, that is with the high-order bytes stored at the lowest addresses…The storage of COMPUTATIONAL-5 items is operating system-specific."
- CICS TS 5.3 Application Programming Guide SC34-7401-00 (2015), chapter 7:
  - pp. 79-80, "The integrated CICS translator": "To use the integrated CICS translator for COBOL, the compiler options CICS, LIB, NODYNAM, and RENT must be in effect". The options usable with it are APOST/QUOTE, CPSM, CICS, DBCS, DEBUG, DLI, EDF, FEPI, GRAPHIC, LENGTH/NOLENGTH, LINKAGE/NOLINKAGE, NATLANG, SP and SYSEIB.
  - pp. 86-87, CICS: "The only way to indicate that there are no CICS commands is to use the XOPTS keyword without the option CICS". DLI: "You must specify it with the XOPTS option".
  - p. 89: LINKAGE.
  - p. 91: NOLENGTH and NOLINKAGE.
  - pp. 93-94: SP, whose commands without it "are rejected at translate time"; SYSEIB, which "allows programs to execute CICS commands without updating the application EIB…implies the use of the NOHANDLE option on all CICS commands".
- CICS TS 5.3 Application Programming Reference SC34-7402-00 (2015), Appendix A (p. ~889): EIBCALEN "COBOL: PIC S9(4) COMP."; EIBDATE "PIC S9(7) COMP-3".
- Cobaltite today:
  - the CHARSET"EBCDIC" paragraph of docs/compatibility.md refuses EXEC CICS and EXEC DLI under it;
  - docs/cics.md "Values and characters" says bytes are ASCII;
  - XOPTS is handled nowhere (grep of crates, apps and docs found nothing).

### Tests that should pin each conclusion

- The same EXEC CICS program run with `--dialect mf` and with the IBM dialect gives the same output. Cite BKMDMDINTRS007 and APR SC34-7402-00.
- XOPTS(NOLINKAGE) and CICSECM(LINKAGE=NO): no DFHEIBLK or DFHCOMMAREA is inserted (APG p. 91, NOLINKAGE; HRCORHCPRE04).
- One refusal test per option: SYSEIB (APG p. 94), NOLENGTH (APG p. 91), SP (APG p. 93), EXCI (APG p. 88; HRCORHCPRE07), FUNCTION= (HRCORHCPRE02), OPTION= (HRCORHCPRE05).
- EXEC DLI is accepted with XOPTS(DLI) and with CICSECM(EXECDLI) (APG p. 87; GUID-32A6B455).
- DIALECT"ENTCOBOL" sets CHARSET"EBCDIC", so today EXEC CICS is refused with it (HRCDRHCDIRB5, HRCDRHCDIR1T).
- Once that refusal is lifted: the bytes of EIBTRNID are EBCDIC and EIBCALEN is big-endian (HCOMCMJCLOS027, HRLHLHCLANU943, APR Appendix A).

### Searched without result (for docs/evidence.md; the PM copies it, I did not edit docs/)

- ED 11.0 ja:
  - no page of its own for the CICSECM option EXECDLI (HRCORHCPRE01 lists it, but nothing more);
  - no page with the layout of ED's DFHEIBLK copybook;
  - no BMS directive for the character set (the HRCORHBMSD01 list has none);
  - no CICSECM counterpart of SYSEIB or NOLENGTH (none in HRCORHCPRE01).
- TXSeries for Multiplatforms 8.2 (c_data_cnvrsn) and 10.1 (summary of data conversion; converting between EBCDIC and ASCII): IBM Docs returned only the index, nothing on the encoding or byte order of the EIB. 2026-12-22.
- Web searches, 2026-12-22:
  - "Enterprise Server MF_CHARSET EBCDIC CICS region CHARSET directive programs must match": the same text in ED 2.3, 3.0 and 7.0, nothing specific to CICS;
  - "Enterprise Developer CICS EBCDIC program DFHAID BMS mapset compile EBCDIC": found GUID-426871B3 and IBM's pages on CICS data conversion, nothing on the DFHAID values in ED.
- IBM IMS manuals: none in reference/. The byte order of the PCB rests on its COMP declarations and is not cited separately.

### Files added to reference/ (not committed; README and SHA256SUMS not edited)

All 22 files come from `https://www.amc.rocketsoftware.co.jp/manuals/ED110/Eclipse/<page>`, fetched 2026-12-22, and were saved in `reference/micro-focus/enterprise-developer-11.0-ja/`. The evidence above cites them. All are `.html`:

- BKMDMDINTRS009, BKMDMDINTRS010
- HRCDRHCDIR9K, HRCDRHCDIRB5, HRCDRHCDIRB8
- HRCORHCPRE01 to HRCORHCPRE07
- HCOMCMJCLOS027, HRJRRHJENV10
- GUID-426871B3, GUID-43FEF0F7, GUID-345C9D67, GUID-EA5A6DC3, GUID-C60B0BB9, GUID-0D26A918, GUID-4C77F9EC, GUID-DDCF8AB3

Commits: none (research only).

## Notes for others

- PM: the search record above ("Searched without result") still has to go into docs/evidence.md (and zh, ja). The 22 reference files need a README row and SHA256SUMS lines when you commit them.
