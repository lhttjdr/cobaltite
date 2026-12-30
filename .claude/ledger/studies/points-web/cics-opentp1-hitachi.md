# CICS (43), OpenTP1 (32), DL/I (1), MQ (1), Hitachi COBOL2002 (2 questions): search of 2026-12-30

Of 77 points: **6 settled, 14 narrowed, 57 open**. No published run result was found for any of them; all that is new comes from pages of IBM and Hitachi. Both questions on Hitachi COBOL2002 stay open.

Short names:
- **API** = CICS TS 5.3 API Reference SC34-7402-00, **APG** = its Programming Guide SC34-7401-00, **IG** = its Internet Guide SC34-7416-00 (all in `reference/ibm`; printed pages).
- **MC** = CICS TS 5.2 Messages and Codes Vol 1, GC34-7283-00, https://publibfp.dhe.ibm.com/epubs/pdf/dfhg4g00.pdf (not in `reference/`).
- **VSAM** = z/OS 2.1 DFSMS Macro Instructions for Data Sets SC23-6852-01 (`reference/ibm`).
- **RB** = Redbook SG24-7227, Channels and Containers, https://www.redbooks.ibm.com/redbooks/pdfs/sg247227.pdf
- **RDz** = Developer for System z 7.6, "Errors that do not cause a message", https://public.dhe.ibm.com/ps/products/wsed/fixes/v7.6.0.1/topics/cics_errorsthatdonotcausemessages.html

## 1. Settled

| Code | What holds | Evidence | Effect |
| --- | --- | --- | --- |
| UCI051 | COMMAREA with CHANNEL is an error of the translator | APG 307: "COMMAREA and CHANNEL are mutually exclusive." RB 70: "You can pass one or the other, but not both." RDz: XCTL, RETURN "cannot use the CHANNEL keyword with the COMMAREA or LENGTH keywords", "flagged when you translate". MC 664, DFH7230I E: the first option is accepted, the other ignored | Stays an error, now with a page; no program runs that did not. START: only RB (its next item) puts START with the others |
| UCI036 | STARTCODE is `S` | API 64: "S: START command that did not pass data in the FROM option. It might or might not have passed a channel." | Runs |
| UCI035 | RETRIEVE raises ENDDATA | API 541: "issued by a task that is started by a START command that did not specify any of the data options FROM, RTRANSID, RTERMID, or QUEUE"; START CHANNEL has none of them | Runs |
| UCI031 | the task ends with abend AFCG | MC 109: "Two successive READ UPDATE requests against the same record by the same transaction without an intervening REWRITE, DELETE or UNLOCK" (RLS, coupling facility tables); non-RLS: "conflicting requests against the same CI". APG: concurrent updates fail in one CI "irrespective of the TOKEN". Without TOKEN on both, INVREQ 28 stays | Runs to the abend |
| UCI023 | a second report is allowed, kept apart by TOKEN | APG 767: "it can have more than one open at a time; operations on different files are kept separate by the token." API 667 has SPOLBUSY 8 "Interface already in use by current task" for OUTPUT too, with no word on when; the guide's sentence is explicit | Runs |
| UCI049 | a trailing header may be any but Transfer-Encoding, Trailer, Content-Length (INVREQ 44); without a Trailer header INVREQ 70; after CHUNKEND 78 | IG 91: "You can send any headers as trailing headers, except the Transfer-Encoding, Trailer, and Content-Length headers"; IG 92; API 843 (codes) | Chunked answers with trailers run |

## 2. Narrowed

| Code | What holds now | Still open | Evidence |
| --- | --- | --- | --- |
| **UCI010** | Abend codes for 22 conditions which `CODES` in `commands.rs` lacks: ESCERROR AEXF, NOTPOSS AEXU, PROCESSBUSY AEZF, ACTIVITYBUSY AEZG, PROCESSERR AEZH, ACTIVITYERR AEZI, CONTAINERERR AEZJ, EVENTERR AEZK, TOKENERR AEZL, NOTFINISHED AEZM, POOLERR AEZN, TIMERERR AEZO, SYMBOLERR AEZP, TEMPLATERR AEZQ, NOTSUPERUSER AEZR, CSDERR AEZS, DUPRES AEZT, CCSIDERR AEZW, TIMEDOUT AEZX, CODEPAGEERR AEZY, INCOMPLETE AEZZ, EXPIRED AEI4 | NOSPOOL, ALLOCERR, SPOLBUSY, STRELERR and others not in the table. NOSTG and NOJBUFSP: API gives a default action at some commands (ignore, terminate, suspend); to be read per command | MC 89, AEIA. Its table prints AEXP for SYMBOLERR; its own entry AEZP and the 3.2 table (GC34-6827-04) say AEZP. EXPIRED is in `IGNORED` today: compare with its command page before changing |
| UCI020 | EIBAID, EIBCPOSN, EIBCALEN are binary zeros until something sets them | EIBTASKN (a number exists, unknown) | API 887: "All fields contain binary zeros in the absence of meaningful information." |
| UCI021 | the same: zeros where there is no conversation | EIBRECV, EIBCOMPL, EIBEOC, EIBFMH after a terminal RECEIVE | API 887, 888 |
| **UCI032** | VSAM reports a duplicate for an occupied slot, with the code of a duplicate key; so DUPREC 150 | no CICS page says it of an RRN; the step from VSAM to DUPREC is ours | VSAM 59: "duplicate key or RRN checking … fails with the duplicate key/RRN error status"; VSAM 71 (RRDS example, FDBK=8); VSAM 133: 8 = "store a record with a duplicate key" |
| **UCI033** | file with fixed-length records: LENGERR 14 | variable length: see "To read later" | API 557 |
| UCI034 | AFCG by likeness to UCI031 | the page names READ UPDATE, not READNEXT UPDATE | MC 109 |
| UCI005 | INVREQ in any case | RESP2 1 or 2 | API, PUT CONTAINER |
| UCI006 | INTOCCSID, INTOCODEPAGE and CONVERTST are branches of one choice in the syntax, so both together are no valid command | how it is told (DFH7230 likely) | API 284 |
| UCI014, UCI015 | DUPREC: TOP is "pre-defined", FROMDOC copies "all bookmarks" | whether FROMDOC raises it or drops the second | API 178-180: DUPREC "The bookmark has already been defined." |
| UCI045 | USER protocol: STATUSCODE, STATUSTEXT, CLOSESTATUS are ignored | MEDIATYPE; STATUSLEN and LENGTH only follow from STATUSTEXT | IG 202, 203 |
| UCI046, UCI047 | not allowed; the one fitting code is INVREQ 75 "Invalid send sequence" | no page ties the code to these cases | IG 90: "you cannot send any different messages … until the final empty chunk is sent"; API 823 |
| UTP006 | a UAP which ends without `CLOSE` counts as ended abnormally, so STOP RUN in a service program would be an abnormal end (client: 00307 etc.) | PCBL0030 still says the operation is not guaranteed | 3000-3-D55-A0, `CBLDCRPC('CLOSE')` (PCBL0115): "UAP の異常終了と見なされて" |

## 3. Hitachi COBOL2002

**DISPLAY of signed, COMP and COMP-3: open.** No printed run was found. Two things look like answers and are not:
- `B = +200000000000000` (3021-3-602-50 p. 674) and `B = +9987654321` (3021-3-605-60, 6.5): B is `PIC 9(1)V9(14)` and `PIC 9(1)V9(9)`, without a sign, and no DISPLAY is shown. It is a notation of the value.
- The test debugger shows packed items as `+0111` with `00111C` (command DISPLAY DATA, WOP20126, 3021-3-603-20, figures TD050302 and TD050303). It is the debugger, not the statement, and only positive values.

New for storage: 3021-3-602-50, 36.10, table 36-4 (p. 994), DISPLAY … IN DATA DUMP: external decimal +123 = `313233`, packed +123 = `123c`, binary 10 = `0a000000` on little-endian. It agrees with T0614 (positive zone 3) and has no negative value. IN DATA DUMP itself can be executed for these types.

**Variable sequential files: layout open.** Nothing new on the 128 bytes or on whether the 4 bytes count themselves. An empty relative file with variable records is 128 bytes long (OPR20543, example): the header alone.

## 4. Open, with places searched

How deep: usual = several searches and pages; seldom = one search; hardly = only what other searches showed.
- **Usual, open**: UCI009 (API 285: FLENGTH is the maximum accepted; LENGERR 11 speaks of the whole container), UCI013 (APG 697 leaves the name in the text for a *template*; DOCUMENT INSERT SYMBOL is not told), UCI039, UCI043.
- **Seldom**: UCI001, 002, 004, 022, 029, 030, 037, 040 (API 777: INVREQ 3 only for HTTPMETHOD, HTTPVERSION, PATH), 042, 044, 050.
- **Hardly**: UCI003, 007, 016, 017, 018, 019, 041, 048. UCI052 is about the place of an item in the program's own record, not about CICS.
- **UDL004**: a copy of IBM's list on mainframe230.blogspot.com has status V6, "the concatenated key length is missing or invalid … must be a positive integer". A shorter key is not told; V6 is not in the IMS 6 list read here.
- **UMQ001**: one search; nothing on COBOL and the MQI.
- **OpenTP1, the other 31**: new here was the message manual 3000-3-D56-50 (KFCA messages, abort codes), searched by words for atomic_update, the order of calls, `dc_rpc_open`, `dc_rpc_mainloop`, `exit`, open transactions: nothing on the points. Three searches (Japanese, English, Chinese) for programs, logs and blogs gave only manuals.

## To read later

- UCI033: https://www.ibm.com/support/pages/illogic-rather-lengerr-rewrite-variable-length-esds-file-cics-ts ("ILLOGIC rather than LENGERR on rewrite of variable length ESDS file in CICS TS"). It answers the point by its title. 403 here; not read, so nothing is concluded from the search engine's summary. The user could open it in a browser.
- ibm.com/docs (CICS TS 6.x: GET CONTAINER, WRITE, AFCG): 403 to curl. One page there, RETRIEVE of 6.x, was read with WebFetch in the same step in which curl got the 403; none after it. UCI035 rests on API 541, not on it.
- community.rocketsoftware.com: nothing wanted by this group; no request was made.

## 5. Text for docs/evidence (cics-mq.md, English)

> **CICS, searched again.** Settled: COMMAREA with CHANNEL (SC34-7401-00 p. 307), STARTCODE and RETRIEVE after START CHANNEL (SC34-7402-00 pp. 64, 541), a second READ UPDATE of a record (AFCG, GC34-7283-00 p. 109), two open reports (SC34-7401-00 p. 767), trailing headers (SC34-7416-00 pp. 91, 92). The abend codes of conditions are in GC34-7283-00 p. 89 (AEIA). Read without an answer: SC34-7416-00 chapters 2, 6 and 11, SG24-7227, SC41-5454-02 (CICS for iSeries: DUPREC speaks of keys only), APARs PH00855, PM79274, PM00489, and threads of VSE-L and IBM-MAIN on ILLOGIC and AFCG. ibm.com/docs and one support note on REWRITE of an ESDS answered 403.

> **Hitachi, searched again.** DISPLAY of signed, COMP and COMP-3 numbers and the 128 bytes of the header: Japanese, English and Chinese searches for run results, dumps, conversion tools and GitHub projects gave only the manuals. 3021-3-602-50 table 36-4 has the bytes of positive values. The outputs with `+` on its p. 674 are of items without a sign and show no DISPLAY.

## 6. Tests which should pin the settled ones

One for each row of section 1, named by its page: `commarea_and_channel_sc34_7401_p307`, `startcode_and_retrieve_after_start_channel_sc34_7402_p64_p541`, `second_read_update_afcg_gc34_7283_p109` (with TOKEN; without it INVREQ 28), `two_reports_open_sc34_7401_p767`, `trailing_headers_sc34_7416_p91` (allowed, 44, 70, 78); for UCI010 a table test of the 22 codes, GC34-7283-00 p. 89.
