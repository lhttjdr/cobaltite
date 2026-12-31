# Search records: CICS, IMS and IBM MQ

English · [简体中文](../zh/evidence/cics-mq.md) · [日本語](../ja/evidence/cics-mq.md)

Part of [Search records](README.md). Related: [all docs](../README.md)

<a id="cics-five-options-of-enterprise-developer"></a>

## CICS: five options which Enterprise Developer supports

Searched on 2026-12-21 for what CICS does with `SYSID` of another system, `WRITE` with `RBA` and `XRBA`, `TOKEN` of `READNEXT` and `READPREV`, `SET` of `SEND MAP` and the conversion of containers. The conclusions are in [cics.md](../execution/cics.md#five-options-of-enterprise-developer).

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

Searched on 2026-12-22 for the code pages of `FROMCODEPAGE` and `INTOCODEPAGE`, the value of `CONVERTST(NOCONVERT)` and the byte orders of the CCSIDs 1201 and 1202 (ledger T0061). The conclusions are in [cics.md](../execution/cics.md#conversion-of-containers).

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

<a id="cics-ims-implementations"></a>
## CICS and IMS: implementations and translator options

**Searched on 2026-12-22 without result** (ledger T0071). No manual found gives ED's EXECDLI option, the layout of ED's DFHEIBLK, a character-set directive for BMS, ED counterparts of `SYSEIB` and `NOLENGTH`, or the encoding of the EIB in TXSeries. The conclusions are in [precompilers.md](../execution/precompilers.md#subsystems-the-product-decides-not-the-dialect).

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

**Searched on 2026-12-21 and 2026-12-22 without result** (ledger T0072). No Micro Focus page tells how a COBOL program calls MQ or gives MQ directives, and the IBM MQ page on encodings, q091390_, does not give MQENC_NATIVE for Micro Focus COBOL on Linux or AIX. The conclusions are in [precompilers.md](../execution/precompilers.md#subsystems-the-product-decides-not-the-dialect).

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

<a id="ibm-mq-calls"></a>

## IBM MQ: the pages of the MQI calls

The parameters of the 14 MQI calls that the graph export recognises, of MQBACK, MQCMIT, MQINQ and MQSET, and the layout of MQOD are read from IBM MQ 9.4.x (ledger T0137, 2026-12-22). The first search, for T0114, found only MQCLOSE and MQBUFMH. The 7 calls MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT and MQSUBRQ followed (ledger T0149, 2026-12-22). Since ledger T0588 (2026-12-26) the graph export recognises all 25 calls of the table below.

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

- **MQOD, IBM MQ 9.4.x q098100_ (COBOL declaration) and q098105_ (field details):** StrucId PIC X(4), Version and ObjectType PIC S9(9) BINARY, then MQOD-OBJECTNAME PIC X(48), ObjectQMgrName X(48), DynamicQName X(48), AlternateUserId X(12); then RecsPresent, KnownDestCount, UnknownDestCount, InvalidDestCount, ObjectRecOffset and ResponseRecOffset PIC S9(9) BINARY, ObjectRecPtr and ResponseRecPtr POINTER, AlternateSecurityId X(40), ResolvedQName X(48), ResolvedQMgrName X(48), three MQCHARV groups (ObjectString, SelectionString, ResObjectString) and ResolvedType PIC S9(9) BINARY. The structure versions of these fields are below.
  - ObjectName: "This is the local name of the object as defined on the queue manager identified by ObjectQMgrName"; "an input/output field for the MQOPEN call when ObjectName is the name of a model queue", "an input-only field in all other cases"; length MQ_Q_NAME_LENGTH.
  - The pages state no byte offsets. From the declaration: ObjectName is bytes 12-59 (offset 12, length 48); the version-1 fields end at 168; after ObjectRecPtr the offsets depend on the size of a POINTER (below).
- **The 7 further calls, IBM MQ 9.4.x (ledger T0149, 2026-12-22):** COBOL declarations on the call pages.
  - Handles and counts PIC S9(9) BINARY; Hmsg PIC S9(18) BINARY (MQDLTMP, MQINQMP, MQSETMP; the MQDLTMH page declares no HMSG); Value PIC X(n).
  - Option structures by COPY: CMQCTLOV (MQCTL), CMQDMHOL (MQDLTMH, the L file without initial values), CMQDMPOV, CMQCHRVV (Name), CMQIMPOV, CMQPDV, CMQSMPOV, CMQSTSV, CMQSROV.
  - MQSUBRQ: the only valid Action is MQSR_ACTION_PUBLICATION. MQSTAT: the reconnection types are valid only for client connections. MQSETMP: MQTYPE_FLOAT32 and MQTYPE_FLOAT64 are not supported with IBM COBOL for z/OS. MQCTL: MQOP_START is not supported in CICS on z/OS or with a nonthreaded library.
- **MQCB_FUNCTION (q101730_), ledger T0588, 2026-12-26:** read in the whole book `reference/ibm-mq/mq94.refdev.pdf` (IBM MQ 9.4 Developing Applications Reference, pp. 622-623): "No entry point called MQCB_FUNCTION is provided by the queue manager"; the definition only describes the parameters passed to the callback that MQCBD names: Hconn (MQHCONN) input, MsgDesc (MQMD) input, GetMsgOpts (MQGMO) input, Buffer input, Context (MQCBC) input/output. The page has no COBOL invocation. So it is no call of the MQI in the graph export, and the mode "ibm-mq" still refuses MQCB.
- **The size of a POINTER in MQOD and the option structures, ledger T0602, 2026-12-26:** read in `reference/ibm-mq/mq94.refdev.pdf`. No page gives one size; it is that of the platform.
  - MQOD_CURRENT_LENGTH: "(value differs by platform or version)" (p. 100).
  - MQPTR: "A pointer must be aligned on its natural boundary; this is a 16-byte boundary on IBM i, and an 8-byte boundary on other platforms" (p. 182).
  - "Coding standards on 64-bit platforms": pointer 4 bytes in 32-bit AIX and Linux applications, 8 bytes in 64-bit ones (p. 972).
  - "Rules for mapping the MQI structures consistently" (p. 199) and the note to the MQCHARV declaration (p. 238): where COBOL has no pointers, the pointer fields are declared as byte strings "of the appropriate length", a length the pages do not give.
  - Conclusion: the copybook declares the field POINTER, so in the graph export it is as long as a POINTER in the storage rules of the program (IBM 4, Micro Focus 4 or 8 with P64); where those rules give no size, a group with a POINTER in it has no length and none of its fields is told apart, only the argument as a whole. With byte strings of another length in place of the POINTERs, no field from the first pointer on is told apart.
- **MQOD versions (q098100_ p. 438, q098105_ pp. 442-452):** the field table says "The remaining fields are ignored if Version is less than MQOD_VERSION_2" after AlternateUserId, "... MQOD_VERSION_3" after ResponseRecPtr and "... MQOD_VERSION_4" after ResolvedQMgrName. The field details of KnownDestCount, UnknownDestCount and InvalidDestCount say "ignored if Version is less than MQOD_VERSION_1" instead; the table wins here, as a version-1 MQOD has 168 bytes and these fields lie after them.
  - Directions from the field details: ObjectRecPtr, ResponseRecPtr, AlternateSecurityId input; ResolvedQName, ResolvedQMgrName output; ObjectString input.
  - Inferred from the wording, as the page calls them neither input nor output fields: SelectionString input ("If SelectionString is provided in these cases, the call fails", p. 451); ResObjectString output ("If this field is omitted (that is ResObjectString.VSBufSize is zero) then the ResObjectString will not be returned, but the length will be returned in ResObjectString.VSLength", pp. 451-452); ResolvedType output ("The type of the resolved (base) object being opened", p. 452).
- **Option structures of the 7 calls (ledger T0602, 2026-12-26):** read in `mq94.refdev.pdf`; page IDs from the child list of q093560_. The field-details child pages could not be opened to get their IDs: `www.ibm.com/docs` answered the browser with HTTP 403 and the Wayback Machine was offline. Each structure has its COBOL declaration and field details in the book.
  - MQCTLO (q095800_, pp. 291-294): StrucId X(4), Version, Options, Reserved S9(9) BINARY, ConnectionArea POINTER. StrucId, Version, Options input; Reserved "a reserved field. The value must be zero" (no direction, no edge); ConnectionArea "an input and output field to the callback function". The overview calls MQCTLO "an input and output parameter on the MQCTL call"; the MQCTL page (q101790_) says input.
  - MQDMHO (q096320_, pp. 310-312) and MQDMPO (q096430_, pp. 312-315): StrucId X(4), Version, Options S9(9) BINARY, all "always an input field".
  - MQIMPO (q097210_, pp. 367-376): StrucId X(4), then Version, Options, RequestedEncoding, RequestedCCSID, ReturnedEncoding, ReturnedCCSID S9(9) BINARY. StrucId, Version, Options input; ReturnedEncoding and ReturnedCCSID "On output"; RequestedEncoding and RequestedCCSID (p. 375) state no direction, but Options says "set to the input value of RequestedCCSID and RequestedEncoding" (p. 371): input. The COBOL declaration (p. 368) gives MQIMPO-RESERVED1 no PICTURE, MQIMPO-RETURNEDNAME only VSPTR, VSOFFSET and VSCCSID, and MQIMPO-TYPESTRING PIC S9(9) BINARY, though TypeString is MQCHAR8: the places from Reserved1 on cannot be taken from it.
  - MQSMPO (q100270_, pp. 555-559): StrucId X(4), Version, Options, ValueEncoding, ValueCCSID S9(9) BINARY, all "always an input field".
  - MQSRO (q100400_, pp. 559-561): StrucId X(4), Version, Options, NumPubs S9(9) BINARY. StrucId, Version input; NumPubs "an output field"; Options states no direction; "One of the following options must be specified" (p. 561): input, inferred.
  - MQSTS (q100520_, pp. 562-571): StrucId X(4); Version, CompCode, Reason, PutSuccessCount, PutWarningCount, PutFailureCount, ObjectType S9(9) BINARY; ObjectName, ObjectQMgrName, ResolvedObjectName, ResolvedQMgrName X(48); then ObjectString and SubName (MQCHARV), OpenOptions, SubOptions S9(9) BINARY, "ignored if Version is less than MQSTS_VERSION_2". StrucId and Version input, all others output.
  - MQCHARV (q094690_, pp. 237-241): VSPTR POINTER, VSOFFSET, VSBUFSIZE, VSLENGTH, VSCCSID S9(9) BINARY (p. 238). As an output field (p. 240): VSBufSize "must be initialised with the length of the buffer provided"; VSPtr or VSOffset "specify the variable length string"; so these three are read. VSLength is returned (p. 451). VSCCSID is "the character set identifier of the variable length string"; whether the call reads or returns it in ResObjectString and MQSTS is not said, so the graph export has both.
- **Not read:** MQPD (q098510_) and the MQCHARV Name parameter as structures of the graph export. The structures MQMD, MQPMO, MQGMO, MQCNO, MQCSP and MQSD are in [IBM MQ: structures and the Encoding field](#ibm-mq-structures).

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
- **The byte order of the integer fields of the structures (ledger T0150, 2026-12-23):** no page states in which byte order the MQI takes them from a COBOL program. The mode "ibm-mq" reads each field as the program declares the item there (BINARY most significant byte first, COMP-5 in the order of the machine, by the rules of the dialect) and gives the C client the MQLONG of the machine which the C declaration on each page has, so the MQI gets the value the program holds. A field with no binary item of its size declared there is refused ([communication.md](../execution/communication.md#ibm-mq-the-mode-ibm-mq)).

<a id="ibm-mq-client-ccsid"></a>
## IBM MQ: the CCSID of the C client

No page was found which says how the C client chooses the CCSID it puts for MQCCSI_Q_MGR (0), so the mode "ibm-mq" refuses an MQPUT or MQPUT1 with it, and an MQGET with MQGMO_CONVERT ([communication.md](../execution/communication.md#ibm-mq-the-mode-ibm-mq)).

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
- **`mq94.reference.pdf`:** API reason codes from p. 1135; 2008 (p. 1140) and 2022 (p. 1147) say MQINQ fills as many attributes as there is room for (measured with the C client 9.4.5.1: with an IntAttrCount above the number of integer selectors it writes 0 into the excess elements, which p. 689 of the Developing Applications Reference has unchanged; excess characters stay); 2093-2096 (p. 1178) name the open option a context option needs.

**Not settled by any page (searched 2026-12-24 in the three PDFs and on the topic pages):**

- MQCMIT or MQBACK with no unit of work in progress: q101750_ and q101690_ do not say what they return; nor does reason code 2012 (reference p. 1142).
- The bytes of a generated MsgId and CorrelId after "AMQ" and the queue manager name: "a product-specific implementation of a unique string" with "a value derived from the system clock" (refdev pp. 409-411). Only uniqueness is specified.
- The order of checks when several errors apply: "the particular error reported depends on the implementation" (refdev p. 846).
- MQBEGIN depends on the environment: 2012 in an MQI client, 2121 (warning) with no external resource managers (q101700_, reference p. 1142).
- The context fields the queue manager takes from the environment (UserIdentifier, AccountingToken, PutApplType, PutApplName; refdev pp. 413-419): the pages give their source per platform, not values a mock could know.

<a id="ibm-mq-developers-licence"></a>
## IBM MQ: the licence of IBM MQ Advanced for Developers

Checked on 2026-12-22 for [communication.md](../execution/communication.md#ibm-mq-against-a-real-queue-manager) (ledger T0116, widened in T0130): may the free developer edition run in a container on the build machine on EC2 for automated tests, and may its clients be used there?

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

## CICS: NOLENGTH, and FUNCTION and OPTION of CICSECM (T0229, 2026-12-22)

What `NOLENGTH` and `CICSECM(FUNCTION=..., OPTION=...)` do is in [cics.md](../execution/cics.md#nolength). This is what was searched.

- CICS TS 5.3 Application Programming Guide SC34-7401-00: p. 89 (`LENGTH`), p. 91 (`NOLENGTH`), the COBOL note on reference modification (p. 38) and the C note "In effect, NOLENGTH is implicit for C programs" (p. 48).
- CICS TS 5.3 Application Programming Reference SC34-7402-00, p. 10, "LENGTH options in CICS commands": the translator "defaults certain lengths"; p. 200, `RESOURCE` of `ENQ` without `LENGTH` is an address.
- Not found: whether `NOLENGTH` also stops the translator from generating `FLENGTH` (searched both books for "NOLENGTH", "default length", "FLENGTH"). Commands that leave out `FLENGTH` are refused with `NOLENGTH`.
- Enterprise Developer 11.0 (Japanese): HRCORHCPRE02 (`FUNCTION`), HRCORHCPRE05 (`OPTION`), COBEC0016 and COBEC0017 ("an Unsupported Function abend call or a 'no-op' call"), HCOMCMDEVES009 (abend code `FUNC` for `FUNCTION=ABEND`). The unsupported commands are those marked "command not supported" in `reference/micro-focus/other-books/cics-support.tsv`.
- Which options `CICSECM(OPTION=...)` governs (pre-review of T0229): HRCORHCPRE05 speaks of "サポートされていないオプション"; the messages tell options that are ignored (COBEC0019I, COBEC1214I: "treated as comments"), not supported (COBEC0020W, COBEC1213E: a comment, an abend or a no-op "depending on the options specified by the user") and not valid (COBEC0021E, COBEC1210E: an error). In cics-support.tsv the options of supported commands are 完全サポート, 部分的サポート or 構文チェック; 構文許容 (620 rows) is only on options of unsupported commands. Not found: a page that names an option of a supported command as not supported, or that says whether an option absent from a command's page is not valid or not supported. The six such options that Cobaltite executes for IBM are refused for Micro Focus.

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

<a id="cics-and-dli-points-no-manual-settles"></a>
## CICS and DL/I: points no manual settles (T0368, 2026-12-24)

The 55 places of CICS and DL/I in [unspecified-inventory.tsv](../unspecified-inventory.tsv) were checked against CICS/MVS 2.1.2 (1991), which is evidence where CICS TS is silent: some are settled, 43 stay points of the registry ([unspecified-behaviour.md](../unspecified-behaviour.md)), and the rest are no points.

- **Settled, now executed.**
  - The default action of OVERFLOW, SIGNAL, SESSBUSY and SYSBUSY is "ignore the condition", that of RTEFAIL and RTESOME "return control to the application program" (API reference of CICS TS 5.3, SC34-7402-00; CICS/MVS 2.1.2 Application Programmer's Reference, SC33-0512-1, pp. 218 and 262).
  - ENDINPT ends the task with the abend AEIH, NOTALLOC with AEYY (CICS/MVS 2.1.2 Messages and Codes, SC33-0514-2, p. 232). The pages of CICS TS in `reference/` do not list these codes.
  - The abend after a status of EXEC DLI under CICS is DH and the status: "xx is the HLPI status code" (SC33-0514-2, p. 263). The refusal names it now; that HANDLE ABEND gets it is not implemented yet (T0470).
- **Searched, not settled** (the points stay):
  - A second READ UPDATE: SC33-0512-1 pp. 84 and 99 give INVREQ when a READ UPDATE is outstanding, which the code had (INVREQ 28); it has no TOKEN, so `UCI031` and `UCI034` stay.
  - WRITE to a relative record number which has a record (`UCI032`): DUPREC speaks of keys in both manuals (SC34-7402-00 DUPREC 150; SC33-0512-1 p. 99).
  - REWRITE of an ESDS record with another length (`UCI033`): "The length of records in an ESDS or an RRDS can never be altered" (SC33-0512-1 pp. 81-82), with no condition.
  - The fields of the EIB (`UCI020`, `UCI021`): Appendix A of SC33-0512-1 describes them, but not their values outside the commands which set them.
  - Channels and containers, documents, WEB, SPOOL and START CHANNEL (`UCI003` to `UCI019`, `UCI022`, `UCI023`, `UCI035` to `UCI051`): not in CICS/MVS 2.1.2.
  - The other conditions without a default action or code (`UCI010`), such as NOSTG, NOJBUFSP, NOSPOOL, ALLOCERR, SPOLBUSY, TEMPLATERR: in neither manual.
  - BMS macros with characters of more than one byte (`UCI001`, `UCI002`): SC33-0512-1 has none; BMSCH1083W of Enterprise Developer says only that INITIAL is cut to LENGTH. Neither speaks of a stateful encoding: the escape sequences of ISO-2022-JP (T0567) are refused at the same two points, as nothing tells what column 72 or a cut after ESC $ B then means.
- **No points** (codes retired in `cics.toml` and `dli.toml`):
  - Storage for which Cobaltite has no room (`UCI008`, `UCI024` to `UCI026`, `UCI028`, `UCI038`): a limit of Cobaltite; the manuals give NOSTG and LENGERR.
  - What the description does not tell: the START requests of a remote system (`UCI011`), local queuing of START NOCHECK (`UCI012`), the order of roots of a database (`UDL002`, `UDL003`).
  - The bytes of the load module of a program of the run (`UCI027`).
- **Tests**: `points_of_cics_and_dli_are_these`, `cics_points_are_refused_at_every_level` (cobaltite-rules, `tests/unspecified_cics.rs`); `default_actions_of_conditions_sc33_0514_2`, `points_no_manual_settles_dfhp473` and the refusals pinned with `point` (cobaltite-interp, `tests/cics.rs`).

<a id="cics-key-length-after-zero"></a>
## CICS: the key length after KEYLENGTH(0)

Not settled (`UCI053`). The reference says zero (CICS/ESA 4.1 SC33-1170 p. 190, TS 4.2 SC34-7159-02 pp. 429-430, 5.2 pp. 454-455, 5.3 SC34-7402-00 pp. 459-460), the guide one (4.1 SC33-1169-01 p. 184, 5.2 pp. 585-586, 5.3 SC34-7401-00 pp. 595-597; CICS for iSeries V5 SC41-5454 p. 120). CICS/MVS 2.1.2 (SC33-0512-1, pp. 80, 97) is silent.

- `KEYLENGTH(0)` with `EQUAL` is "unpredictable" (`UCI054`): SC34-7402-00 pp. 459, 533, 694. P. 697 adds that `NOTFND` "can also occur".
- Searched without result: the web in English, Japanese and Chinese (`READNEXT KEYLENGTH(0) current key length`, "generic key length of one", APARs, CICS-L, IBM-MAIN), comp.lang.cobol to 2013. No output of a program, APAR or post decides. ibm.com/docs (5.4 and later) and ibmmainframes.com answered 403.

<a id="cics-entry-sequenced-gteq"></a>
## CICS: an address without a record in an entry-sequenced file

Settled: `ILLOGIC`, with `GTEQ` and without.

- CICS/MVS 2.1.2 Application Programmer's Reference (SC33-0512-1) p. 80, for `STARTBR` and for `READ`; the same in CICS for iSeries V5 (SC41-5454) pp. 118, 120.
- "Positioning for a browse in an ESDS is identical to that for reading" (CICS/ESA 4.1 guide, SC33-1169-01, p. 184), so `RESETBR` and a changed `RIDFLD` too.
- CICS TS 5.3 guide (SC34-7401-00) p. 592: "There is no equivalent to the GENERIC or GTEQ options" there. VSAM has the reason code 32 for it (SC23-6852-01, p. 135). The general `NOTFND` 80 of CICS TS (SC34-7402-00, p. 697) names no such file.

<a id="cics-browse-after-notfnd"></a>
## CICS: a browse after NOTFND

Not settled (`UCI056`): which identifier, key length and options CICS holds after `NOTFND` of `READNEXT`, `READPREV` or `RESETBR`, and whether `ILLOGIC` of `RESETBR` ends the browse.

- A changed `RIDFLD` repositions the browse: SC34-7402-00 pp. 457, 467-468, SC34-7401-00 pp. 596, 598, without an exception for `NOTFND`. `ILLOGIC` ends it for `READNEXT` (p. 463) and `READPREV` (p. 474); the page of `RESETBR` (p. 534) does not say so.
- CICS/MVS 2.1.2 (SC33-0512-1) p. 95: "you must include a RESETBR command to reset, or an ENDBR command to terminate, the browse" after `NOTFND`. The later pages win for a changed `RIDFLD`.
- Enterprise Developer 11.0 (HRRHCAPIAR02, HRRHCAPIAS2G) fully supports the commands and gives no rules of its own.

<a id="cics-and-dli-short-concatenated-key"></a>
## EXEC DLI: an area shorter than the concatenated key

**KEYFEEDBACK is settled: the key is cut. For KEYS no page tells what a shorter key does, so it is the point `UDL004`.**

- KEYFEEDBACK: "If the area is not long enough, the key is truncated" (EXEC DLI Commands for CICS and IMS, IMS 9, SC18-7811-02, p. 38; the same at every Get command). DIBKFBL then "indicates the actual length of the full concatenated key" (p. 8). IMS 10 Application Programming Guide, SC18-9698-01, pp. 326 and 327, says both too. CICS/MVS 2.1.2 (SC33-0512-1, p. 105) has the key truncated as well, but DIBKFBL as "the actual length of the key returned to the KEYFEEDBACK area"; the later manuals are clear, and count.
- KEYS and KEYLENGTH, read without an answer:
  - SC18-7811-02 p. 40: KEYLENGTH "Specifies the length of the concatenated key when you use the KEYS option", optional for IBM COBOL; nothing on another length. The same text in IMS 13 Application Programming APIs, SC19-3647-01.
  - The examples in COBOL, PL/I and assembler of SC18-7811-02 and of SC18-9698-01 (pp. 306 to 310): `KEYS(CONKEYB) KEYLENGTH(8)` with a key of 8 bytes, never a shorter one.
  - SC18-7811-02 p. 103: KEYS is the option for the command code C. The page of that command code (SC19-3647-01, p. 215) has the key within parentheses, and no word on a short one.
  - The status AJ (IMS/ESA 6 Messages and Codes, GC26-8739-05, p. 1021): for calls, "The specified size for the SSA is too small" among the reasons; for commands only an ISRT of a logical child with a path command. So AJ for a short KEYS would be a guess.
  - CICS/MVS 2.1.2, SC33-0512-1, pp. 102 to 105, its examples with `KEYS(CONKEYB) KEYLENGTH(8)`, and SC33-0514-2: the syntax and that KEYS goes with the highest segment, no word on a short key.
  - Enterprise Developer 11.0, GUID-32A6B455: the syntax only.
- The web, in English, Japanese and Chinese (`EXEC DLI KEYS KEYLENGTH shorter than concatenated key`, `EXEC DLI KEYLENGTH 連結キー 状況コード AJ`, `EXEC DLI KEYLENGTH 连接键 状态码 AJ`, and the same for the command code C):
  - Yahoo! JAPAN: the IBM pages above in other versions, and lists of status codes, whose AJ is "SSA specified for the call is invalid".
  - Bing gave nothing on DL/I. Google and DuckDuckGo asked for a captcha. The browser of the search was not available.
  - ibm.com/docs (IMS 12, 15.3 and 15.4) answered 403, so its page of AJ was not read.

<a id="cics-and-dli-first-and-last"></a>
## DL/I: F and L in one search argument of ISRT

Not settled (`UDL005`), and only for `insert = "here"`.

- IMS/VS 1.2 Application Programming Reference (SH20-9026-4, 1976) p. 3.5 has a table of what `F` and what `L` does with each insert rule: `F` overrides HERE, not LAST; `L` overrides FIRST and HERE. It has no line for both, so with FIRST and LAST the last place is certain, and with HERE none is. IMS 13 (SC19-3647-01) pp. 28, 218-220 says the same of each.
- Silent on both together: SH20-9026-8 (1981) pp. 105, 122-123; IMS/ESA 6 (SC26-8727-05) pp. 32, 109; IMS 9 (SC18-7809-00) pp. 205, 238; IMS 14 pp. 25, 199-200. The status `AJ` in IMS 13 Messages and Codes 4 speaks of codes which are not valid for the call and of search arguments against each other, not of two codes in one.
- With `EXEC DLI` only one of `FIRST` and `LAST` can be written (SC18-7811-02 p. 53).
- The web in English, Japanese and Chinese ("F and L", "*FL", IMS-L, コマンドコード F L 同時指定): nothing. ibm.com/docs answered 403, so IMS 15 is unread.
