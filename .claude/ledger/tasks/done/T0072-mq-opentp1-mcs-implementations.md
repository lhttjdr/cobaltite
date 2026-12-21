---
id: T0072
title: "IBM MQ, OpenTP1 and the communication module: dialects, implementations, data (research)"
owner: manual-researcher
state: merged
priority: high
size: M
estimate_h: 2
actual_min: 19
progress: 100
started: 2026-12-21 23:58
finished: 2026-12-22 00:17
worktree:
branch:
depends: []
claims: []
evidence: []
commits: []
updated: 2026-12-22 00:48
---

## Brief

Question from the user (2026-12-21): for subsystems, is there the same kind of coupling as precompiler → database (docs/precompilers.md)? Are subsystems shared by all dialects, or do they need adapting? Cobaltite today runs CICS by the CICS TS manuals whatever --dialect is, in ASCII, and keeps Enterprise Developer differences only as notes (docs/cics.md "Enterprise Developer of Micro Focus", "Values and characters"); there is no setting of the implementation, unlike [database] kind (docs/input.md "A database for Pro*COBOL").

Answer for IBM MQ (MQI CALLs, CMQV and other copybooks), Hitachi OpenTP1 (CALL services, XATMI/TX) and the communication module of COBOL (CD, SEND, RECEIVE, ENABLE, DISABLE, PURGE; crates/cobaltite-mcs):
1. Which compilers/dialects each is documented for (MQ: IBM COBOL, Micro Focus; OpenTP1: Hitachi COBOL2002, others?; the communication module: which standards and dialects still have it), and whether a program depends on the dialect or only on the product.
2. Implementations and platforms (MQ on z/OS and distributed; OpenTP1 versions), and what differs for a COBOL program.
3. Data representation: MQ message encoding and character set (MQMD Encoding, CodedCharSetId, conversion by MQGET with MQGMO_CONVERT), byte order of binary fields in the copybooks; OpenTP1 parameter areas.
4. Whether a precompiler/translator is involved (none expected: plain CALL), and any compiler options the manuals require.
5. Recommendation: settings Cobaltite would need (implementation, encoding), and the order of work.
Look in reference/hitachi for OpenTP1 manuals first; record what is missing.

Rules: manuals only (reference/ first, then amc.rocketsoftware.co.jp, IBM docs, the Wayback Machine); cite manual, version and page ID; never run or compare with vendor products. Research only: write NOTHING under docs/ (other tasks hold those files); put the search record and the conclusion in this task file (Log, Result), with the page IDs, so the PM can write docs/precompilers.md and cics.md from it. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-21 23:59 → 2026-12-22 00:17 manual-researcher (19 min)

## Log

- 2026-12-21 23:58 PM: entered and dispatched on the user's request ("直接调研吧")
- 2026-12-21 23:59 manual-researcher: started; read brief, docs/precompilers.md; reference/ has no MQ, OpenTP1 or MCS-specific manual (grep OpenTP1/MQSeries/MQGET over reference/: only SE 4.0 SP2 thesmc13.htm ESMAC trace note, Object COBOL 4.1 prwrit.htm SERIAL/thread_safe for MQSeries Three Tier, ED 11.0 ja TOC entries for MQ listener and MQ-IMS bridge)
- 2026-12-22 00:10 manual-researcher: MQ evidence collected from IBM MQ docs 9.2/9.3/9.4/10.0 and MF ED 11.0 ja (see Result); progress 40% (brief steps: MQ items 1-4 done; OpenTP1, MCS, recommendation left)
- 2026-12-22 00:12 manual-researcher: correction to 23:59 line: reference/hitachi/3000-3-d55-a0.pdf (OpenTP1 V7 COBOL reference, saved gitignored by T0066, registration pending in T0106) is there; read with COBOL2002 user's guide 3021-3-602-50 and extension spec 3021-3-605-60; ISO FCD 1989:2001 Annex A; Fujitsu NetCOBOL V11.1 LRM; ACUCOBOL-GT 9.2.5 MQ page via Wayback. progress 85%
- 2026-12-22 00:15 manual-researcher: Result written; nothing downloaded into reference/, nothing under docs/, no commits. progress 100%

- 2026-12-22 00:48 pm: research-only, results in this file, no commits; closed (follow-ups T0114–T0121)

## Result

### Conclusion

1. Subsystems are bound to the product and its platform, not to the COBOL dialect. The coupling to the compiler is in **data representation** (byte order of COMP/BINARY, TRUNC) and in the link library. It works like precompiler options such as Pro*COBOL `COMP5`, not like `--dialect`. One exception: Hitachi's `CD`/`SEND`/`RECEIVE` are OpenTP1 statements, not the ISO communication module (point 4).
2. **IBM MQ**: plain `CALL 'MQxxx'` with IBM's copybooks (CMQV, CMQxxV/L). No precompiler. Documented for IBM COBOL on z/OS, IBM i (ILE), AIX and Linux x86; for Micro Focus COBOL on Windows, Linux and AIX; for ACUCOBOL-GT through its runtime. The program depends on the platform and the queue manager (z/OS stubs and CICS adapter, server vs client library). The COBOL structures always use the COBOL compiler's binary. On x86, IBM's COBOL lib expects big-endian binary: IBM COBOL for Linux is built with `BINARY(BE)`, and Micro Focus COMP is big-endian. So MQENC_NATIVE for "Micro Focus COBOL on Windows" is 17 (integer normal = big-endian), not the 546 of C on x86. MQMD numerics are in the COBOL encoding, but MQMDE numerics are in the queue manager's.
3. **OpenTP1**: Hitachi only (COBOL85 / COBOL2002). There are three interfaces:
   - the CALL interface `CBLDCxxx`, binary as `PIC S9(9) COMP`;
   - the X/Open XATMI/TX COPY files, binary as `COMP-5`;
   - the DML: `CD`/`RECEIVE`/`SEND`/`DISABLE`/`COMMIT`/`ROLLBACK`, from CODASYL 1981, TP1/Server Base only.
   RPC stubs are C sources generated by `stbmake` (C compiler; no COBOL precompiler). Hitachi COMP is native: little-endian on Linux and Windows, big-endian on AIX. With COBOL2002 `-BigEndian,Bin`, binary items passed to C or service routines must be COMP-5. RPC data is passed without any conversion of codes or number formats.
4. **Communication module (ISO 1985)**: optional, and obsolete in ISO 2002 (Annex A: "to be deleted from the next revision").
   - Micro Focus up to level 12 (COMS85), as docs/communication.md already says.
   - None in IBM, and none in Fujitsu NetCOBOL V11.1 (its "ten modules" have no communication module).
   - GnuCOBOL parses it only.
   - Hitachi COBOL2002 has a different "data communication function": the same verbs, plus COMMIT and ROLLBACK. The ext. spec only parses it, and its meaning is defined by OpenTP1 (VOS3 COBOL85 interface).
   So for `CD` the dialect does choose the implementation: ISO MCS (cobaltite-mcs) for ISO:1985/GC/MF:≤12/RM, OpenTP1 DML for HITACHI. Today there is no HITACHI-run.toml, so Hitachi `CD` has no defined execution.
5. **Encoding/CCSID (MQ)**: MQGET with MQGMO_CONVERT converts only built-in formats (MQFMT_STRING, PCF, headers…). MQFMT_NONE is never converted (MQRC_FORMAT_ERROR warning). Application formats need a data-conversion exit; CSQUCVX/crtmqcvx take C structure definitions. MQCCSI_Q_MGR resolves to the queue manager CCSID for server apps and to the client locale for client apps.

### Evidence

IBM MQ (IBM Documentation, product SSFKSJ):
- 9.4 "IBM MQ data definition files" q023730_: COBOL copy files at `MQ_INSTALLATION_PATH/inc/` (AIX, Linux), `QMQM/QCBLLESRC` (IBM i), `\Tools\cobol\copybook (for Micro Focus COBOL)` and `\VAcobol (for IBM VisualAge COBOL)` (Windows), `thlqual.SCSQCOBC` (z/OS). V suffix: "with default values set"; L: "without initialized values".
- 9.4 "Coding MQI apps in COBOL" q023750_: "The copy file CMQV contains declarations of the named constants as level-10 items"; compiler option APOST; "Align your IBM MQ structures on word boundaries" (4/8/16 bytes for 32/64/128-bit); "Signaling is available only with IBM MQ for z/OS."
- 9.2 "Preparing COBOL programs in Linux" q028500_: IBM COBOL for Linux on x86 `cob2 … -q"BINARY(BE)" -q"FLOAT(BE)" -q"UTF16(BE)" -lmqmcb`; Micro Focus `cob64 -xvP amqsput.cbl -L …/lib64 -lmqmcb` (server) / `-lmqicb` (client), `_r` threaded; copybooks `inc/cobcpy32`, `inc/cobcpy64`.
- 10.0 "Preparing COBOL programs in AIX" q028360_ (ja URL): "IBM COBOL Set or Micro Focus COBOL"; no BINARY(BE) (AIX is big-endian).
- 9.2 "Preparing COBOL programs in Windows" q028680_: Micro Focus `cobol amq0put0 LITLINK`; for CICS for Windows `COBOPTS=/LITLINK /NOTRUNC`; libraries mqmcb.lib (server), mqiccb.lib (client); `Tools\cobol\CopyBook64`.
- 9.2 "MQENC_* (Encoding)" q091390_: MQENC_NATIVE 273 (AIX, IBM i), 546 (Linux x86, Windows), 785 (z/OS), "Micro Focus COBOL on Windows" 17 (X'00000011').
- 9.3 "Binary-integer encoding" q103960_: MQENC_INTEGER_NORMAL: "the most significant byte has the lowest address"; REVERSED: "with the bytes arranged in reverse order".
- 9.3 "MQMDE - Message descriptor extension" q097780_: "On Windows, applications compiled with Micro Focus COBOL use a value of MQENC_NATIVE that is different from the queue manager's encoding … numeric fields in the MQMD structure on the MQPUT, MQPUT1, and MQGET calls must be in the Micro Focus COBOL encoding, numeric fields in the MQMDE structure must be in the queue manager's encoding."
- 9.2 "Encoding (MQLONG)" q097480_: "The encoding is the default for the programming language and machine on which the application is running"; input/output with MQGMO_CONVERT.
- 9.3 "CodedCharSetId" q097460_: MQCCSI_Q_MGR, MQCCSI_INHERIT ("For MQMD only … same meaning as MQCCSI_Q_MGR"), MQCCSI_EMBEDDED; with MQGMO_CONVERT the target CCSID is input; client applications use the client's locale code page.
- 9.3 "Format" q097520_: MQFMT_NONE cannot be converted; MQFMT_STRING "can be converted if the MQGMO_CONVERT option is specified".
- 9.1 "Utility for creating conversion-exit code" q108110_ (search result): CSQUCVX input is C structure definitions.
- z/OS stubs: CSQBSTUB (batch), CSQBRSTB (RRS), CSQCSTUB (CICS, "language-independent", SCSQLOAD), CSQQSTUB (IMS); dynamic calls (9.3 q028780_ and neighbours, from search results only, not opened).
- ACUCOBOL-GT (extend 9.2.5) "Adding WebSphere MQ Calls to Your ACUCOBOL-GT Program" BKITITMIDDS005 (Wayback): "These routines can be called directly from COBOL"; on UNIX/Linux the `BY VALUE`/`BY REFERENCE` qualifiers are required.
- Micro Focus ED 11.0 ja (amc ED110/Eclipse): GUID-6F788DBC-C733-47B2-9246-A192AC4C5F0B "WebSphere MQ サポート" (ES supports MQ-IMS bridge and IMS trigger monitor; needs a WebSphere MQ client or server installed); GUID-AA691F56-7670-4787-9353-CC3A085301FA (MQ listener queues). These cover only ES region configuration; there is no MF directive for MQ programs.

OpenTP1 / Hitachi (local PDFs):
- OpenTP1 V7 プログラム作成リファレンス COBOL 言語編 3000-3-D55-A0 (2024-04, TP1/Server Base 07-60):
  - 1.1.2 コーディング規約 (p.37-38): "COBOL85 または COBOL2002 の様式に従ってください"; data areas must start at even addresses (bus error); VALUE above the PICTURE digits for binary items requires `Vx` (COBOL85) or `-BinExtend` (COBOL2002); "RETURN-CODE 特殊レジスタは設定していません"; Windows (TP1/LiNK): "Windows で使う COBOL コンパイラの仕様に従ってください".
  - Chapter 2 説明形式 (p.71): "コーディングする COBOL 言語として，COBOL85 と COBOL2002 が使えます"; "ここで示す形式は，COBOL85 と COBOL2002 で共通です".
  - CBLDCRPC('CALL') (p.317-323): `PIC S9(9) COMP` fields; "入力パラメタ，入力パラメタ長，応答の長さは … そのままサービスプログラムに渡されます。文字コードや数字の表記形式を変えたい場合は，クライアント UAP，または要求されたサービスプログラムの処理で変換してください". The same appears on p.79.
  - 1.3.2 XATMI stub (p.56-57): X_COMMON `long` = `PIC S9(9) COMP-5`, `short` = `PIC S9(4) COMP-5`.
  - The `stbmake` stub is a C source compiled with a C compiler (1.2).
  - Chapter 3 DML (p.419-422): "DML は，TP1/Server Base の場合にだけ使えます。TP1/LiNK では，DML は使えません"; `CD 通信記述名 FOR {INPUT|OUTPUT|I-O} [STORAGE|JOURNAL|PROGRAM|COMMAND]`, `RECEIVE … {SEGMENT|MESSAGE}`, `SEND … BEFORE RECEIVING MESSAGE`, `COMMIT.`, `ROLLBACK [WITH STOPPING]`; acknowledgement: DML is based on "CODASYL COBOL (1981) の通信節，RECEIVE 文，SEND 文，COMMIT 文，及び ROLLBACK 文".
  - Chapter 4: COBOL COPY files in `$DCDIR/include/COBOL/` (p.457), with TX/XATMI items as COMP-5.
- COBOL2002 使用の手引 手引編 3021-3-602-50 (04-70, AIX and Linux x86_64):
  - 22.1 (p.503): data communication function with OpenTP1 as online control program, "メインフレーム（VOS3）COBOL85 のデータコミュニケーション機能と同じインタフェース"; statements RECEIVE, SEND, ENABLE, DISABLE, COMMIT, ROLLBACK; "厳密な意味については，オンラインコントロールプログラム側で規定".
  - 22.2: DC simulation with the pseudo-OpenTP1 library `-lcbl2kdc`.
  - 29.3 (p.679): with `-BigEndian,Bin` on Linux, binary items for service routines must be COMP-5.
  - 32 (-BigEndian option, "Linux で有効"): Windows and Linux are little-endian; HP-UX, AIX and Solaris big-endian. `-BigEndian,Bin` makes BINARY/COMP/COMP-4 big-endian; binary items exchanged with C must be COMP-5. `-Comp5`: "COMP-5 は，-BigEndian,Bin オプションの対象にはなりません".
- COBOL2002 言語 拡張仕様編 3021-3-605-60 (04-70), chapter 8 データコミュニケーション機能 (p.138-145): "このシステムでは，OpenTP1 を対象とする … この章では，このシステムで行う構文解析についてだけを記述する"; "-OpenTP1 オプションは，Windows COBOL2002 で使用できる"; CD general rule 2: "各句の意味は，オンラインコントロールプログラム側で定める".

Communication module:
- ISO/IEC FCD 1989:2001 (reference/iso/iso-iec-fcd-1989-2001.pdf), Annex A (normative) "Communications facility": "an optional element … it is an obsolete element and is to be deleted from the next revision of standard COBOL".
- Fujitsu NetCOBOL V11.1 Language Reference B1WD-3304-05ENZ0, chapter 2 "COBOL Modules": "COBOL has the following ten modules"; the list has no communication module (Presentation File module instead).
- docs/communication.md already holds MF (atcomm SE 4.0 SP2, COMS85, COBCH1895), IBM (none) and GC (cobc 3.2 parses only).

### Recommendation (settings and order)

1. Keep `--dialect` for syntax and for the representation of COMP/BINARY. It already decides the MQ/OpenTP1 structure layout: MF COMP is big-endian, Hitachi COMP native unless `-BigEndian,Bin`. Missing piece: a Hitachi `-BigEndian,Bin`/`-Comp5` option equivalent, if Hitachi runs are taken on.
2. MQ, if ever executed: a section like `[database]`, e.g. `[mq] kind = "mock" | "client"`, `platform = "zos" | "windows" | "linux-x86" | "aix" | "ibmi"` (gives MQENC_NATIVE and which stubs/headers exist), `ccsid` (queue manager CCSID), `connection = "server" | "client"` (MQCCSI_Q_MGR resolution).
   - MQENC_NATIVE comes from platform plus compiler: 17 for MF on Windows. For MF on Linux, IBM documents no value; refuse until found.
   - Do not copy IBM copybooks (licence); take them from the user's MQ installation via the copybook path.
   - Order: (a) recognise MQ CALLs and the copybooks in CFG/DFD for the indexer (priority 1, no runtime needed); (b) an in-process mock queue manager (string/none formats, MQMD numerics in the program's binary order, MQGMO_CONVERT only for MQFMT_STRING between CCSIDs Cobaltite knows; otherwise refuse with the page ID); (c) a real queue manager only if the user decides so (as Oracle for Pro*COBOL).
3. OpenTP1: T0066 already executes the CALL services (ready-to-merge). Still to do: `[opentp1] version` (07-xx, from the manual edition) and the RPC rule "no conversion" (pins p.323). DML/`CD` under `--dialect HITACHI` must go to OpenTP1 semantics or be refused, never to cobaltite-mcs. Add a HITACHI-run rule `communication = "none"` (refused with 3021-3-605-60 ch.8 and 3000-3-D55-A0 ch.3) until the DML is implemented.
4. MCS: no new setting. The dialect choice already holds: standard for ISO:1985/GC/MF≤12/RM, none for IBM, Fujitsu and MF≥13. Add Fujitsu `communication = "none"` with B1WD-3304-05ENZ0 ch.2, if FUJITSU run rules exist.

### Tests that should pin these (each names the page)

- IBM MQ: `mq_native_encoding_mf_windows_is_17` (q091390_); `mq_integer_normal_is_big_endian` (q103960_); `mq_mqmde_in_queue_manager_encoding` (q097780_); `mq_format_none_not_converted` (q097520_); `mq_ccsid_q_mgr_resolved` (q097460_); `mq_copybooks_not_bundled` / copybook search path (q023730_). Write these only once MQ is implemented; until then a refusal test naming q023750_.
- OpenTP1: `opentp1_rpc_data_not_converted` (3000-3-D55-A0 CBLDCRPC('CALL') p.323); `opentp1_dc_binary_comp_xatmi_comp5` (1.3.2 p.57 and ch.4 p.457); `opentp1_return_code_not_set` (1.1.2 p.38); `hitachi_cd_refused_until_dml` (3021-3-605-60 ch.8; 3000-3-D55-A0 ch.3 p.419); `hitachi_bigendian_bin_comp5_exempt` (3021-3-602-50 ch.32 -Comp5/-BigEndian).
- MCS: `iso2002_communication_obsolete` (ISO FCD 1989:2001 Annex A); `fujitsu_has_no_communication_module` (B1WD-3304-05ENZ0 ch.2).

### Searched without result (for docs/evidence.md, 2026-12-21/22)

- reference/ (all vendors), grep for OpenTP1, MQSeries, WebSphere MQ, MQGET, MQCONN. Found only SE 4.0 SP2 thesmc13.htm (ESMAC trace note), Object COBOL 4.1 prwrit.htm (SERIAL/thread_safe for "MQSeries Three Tier"), and ED/VC ja TOCs (ES MQ listener, MQ-IMS bridge). No MF page tells how a COBOL program calls MQ or gives MQ directives.
- ibm.com/docs with curl: an "IBM notice: The page you requested cannot be displayed" error page (bot block). The pages were read with WebFetch instead, so nothing was saved to reference/.
- microfocus.com/documentation (ES for .NET MQI page GUID-18144D1A-374C-4262-B077-9A03BDEC62D0, ED 5.0) and the ACUCOBOL page: 403. dl.microfocus.com redirects to a 403. The ACUCOBOL page was read from the Wayback Machine (id_ 2024).
- IBM MQ 9.4 "Preparing COBOL programs in Linux" via the topic URL returned only the TOC, so the 9.2 page q028500_ was used. MQENC_NATIVE for Micro Focus COBOL on Linux/AIX: not stated on q091390_. Still open.
- Whether CSQUCVX/crtmqcvx accept COBOL: only C is documented (search result, page not opened).
- ISO/IEC 1989:2014 sample: no text on the communication facility (sample only).

Downloads: none. reference/hitachi/3000-3-d55-a0.pdf was saved by T0066 and is registered by T0106.

## Notes for others
- PM: for docs/precompilers.md / cics.md / communication.md, the Result above is the source. Proposed: a HITACHI-run rule `communication = "none"` (and Fujitsu the same) as small follow-up tasks with the tests listed; MQ only as CFG/DFD recognition first.
