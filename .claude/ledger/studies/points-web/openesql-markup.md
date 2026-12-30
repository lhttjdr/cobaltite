# OpenESQL (`sql`, MF) and `markup` (XML, JSON): what the web and the pages give (T1208, 2026-12-30)

81 points: 3 were settled earlier today (UXJ001, USQ081, USQ085). Of the other 78: **4 settled, 8 narrowed, 66 open**.
"RC" is community.rocketsoftware.com; the number is that of the thread. "Run" is a published result, "KB" a sentence of the vendor.

## 1. Settled

| Code | What holds, value to take | Evidence | Against, or left | Effect on programs |
| --- | --- | --- | --- | --- |
| UXJ023 XML PARSE of MF, not well formed | **The page cited in the point has the table.** XMLSS: `XML-CODE` = return code (high halfword) and reason code (low), `000C` not well formed, `0010` fatal; a reason with a sentence for each fault (3000 duplicate attribute, 3020 no `=`, 3021 no quote, 3030, 3031, 3034, 3036, 3061 entity, 3068 `]]>`, 8406 CDATA, 8415, 8429, 8432 …) | HRLHLHAXME01 (`visual-cobol-9.0-ja`), `6zsI5x9Dtja0k0q7HspO5w` (12.0). Published codes fit it: RC 7624 (KB KM000017084, 2023-05-10) `<MYTAG>SOMEONE’S CODE</MYTAG>` with X"92" gives +000798818 = 000C3062; RC 181 (2017-10-30, 2.3 U2 and 3.0) encoding Windows-1252 gives 791043 = 000C1203 | Where two lines fit, the page does not choose: X"92" in content gives 3062, not 3030 "incorrect character in element content". Those pairs stay a point. The end of the text inside a tag has no line of its own but 8415 | `ON EXCEPTION` of every program which gets a bad document; refused today |
| UXJ005 the same of IBM | The same scheme; the list is that of z/OS XML System Services, to which the Programming Guide sends the reader | PG 6.4 pp. 645, 809 ("documented as hexadecimal values in the z/OS XML System Services User's Guide"); that guide, appendix B "Reason Codes Listed by Value" (V1R10, gxlza120.pdf on publibfp.boulder.ibm.com); IBM support swg21294607 decodes 798768 = 000C 3030 "incorrect character is found in element content" | As above, where two reasons fit | As above |
| USQ055 end of a run with changes not committed | **rollback**, today's value of `unguaranteed` | Run: RC 5283 (2016-11-11, Visual COBOL 2.3.2, Windows 10, MySQL): two INSERT, one DELETE, `STOP RUN`, no COMMIT: "after stop run... I only see the original row. If I re-run my prog it starts again as though only the original one row is there". Moderator: "You are not committing your changes". KB 7009 (RC 6252): "The default behavior will be to rollback" | None. The run was in the debugger | Programs without COMMIT; warning can go |
| UXJ013 names which start with `xml` | Written as they are, no `_` | Run: RC 4935 (2011-02-15, Visual COBOL 2010 R3): `<XML-DATA><XML-DATA-REC><XML-DATA-DETAIL><XML-NUMBER>0001</XML-NUMBER><XML-STRING>TEST1</XML-STRING>…` from `01 XML-DATA`, `07 XML-NUMBER` | No newer run; no page says otherwise | Refused today; such names are common (`XML-DATA`) |

## 2. Narrowed

| Code | What is known now | Evidence | Still open |
| --- | --- | --- | --- |
| UXJ028 prefix not declared, MF | On an attribute: 000C3002 = 798722, an exception, not the warning of IBM | same pages of MF: 3002 `XRSN_NS_ATTR_PREFIX_NOT_DECL`, "Namespace prefix on attribute not declared" | On an element: the list of MF ("a subset") lacks 3003 of z/OS |
| UXJ006 JSON PARSE of IBM | A value for a table which is no array: 104. A text which does not start with `{`: 100 | APAR PH58489: the routine "expected an opening square bracket" and gave IGZ0339W (= 104, PG 6.4 pp. 820-822); its PTF changes only `null`. IGZ0335W (= 100): community.openmainframeproject.org/t/json-parse-issue-not-recognizing/6425 (2021-05-19) "X’C0’ found but expecting left Curly bracket" | One number written in two ways (4 or 103). With 108 in 6.4 a `[` at the start is another case |
| USQ058 DISCONNECT, CONNECT RESET | rollback, as USQ055 | KB 7009 names no statement which ends the changes | No run with DISCONNECT |
| USQ098 scope of SET OPTION | For QUERYTIME: "used for all subsequent SQL operations within that thread, hence any subprograms will effectively inherit that setting", also with several connections | KB 6919 (RC 11372, 2013-02-15) | DATE, TIME and the others are not named. It speaks **against** our `source-file`; `run unit` is nearer. Decision |
| USQ083 text after a cut value | `String data - right truncation`, SQLCODE +1, 01004, in MFSQLMESSAGETEXT | Run: RC 1629 (2022-09-21, nvarchar(60) and (2) into PIC X, through JDBC, version not told) | Whether OpenESQL or the JDBC driver wrote it; through ODBC KB 2203 (RC 15286) has "String data, right truncation" |
| UXJ009 NAMESPACE and attributes, IBM | Declaration first | PG 6.4 p. 673, "Output from program XGFX": `<po:purchaseOrder xmlns:po="http://www.example.com" orderDate="1999-10-20" …` | It was printed from the events of XML PARSE, whose order may be that of the parser. Good for `unguaranteed`; UXJ017 (MF) by likeness only |
| UXJ008 WITH XML-DECLARATION, MF | Visual COBOL 2010 R3 with PIC X: `<?xml version="1.0" ?>`, no encoding, no new line | Run: RC 4935 | From 2.1 on the page has "and an encoding declaration" (HRLHLHPDFC0G, `ing1742952209674`): the page wins there, and its value for PIC X is not told |
| UXJ025 characters not ASCII, MF | XML GENERATE leaves the bytes of the item | Run by a moderator: RC 4082 (2014-02-04, Server Express 5.1 WrapPack 8): `<MYITEM1><MYITEM2>MILINOVIÄ</MYITEM2></MYITEM1>` from `VALUE "MILINOVIÄ"` | The code page is not told; the asker lost the `<` after the last character on Linux (a defect); nothing for JSON, nothing newer |

## 3. New facts beside the points (for the PM)

- **Wrong today, MF: an empty attribute.** `<a b="" c="x"/>` gives `ATTRIBUTE-NAME` and no `ATTRIBUTE-CHARACTERS` with XMLSS; with COMPAT both, XML-TEXT with spaces.
  A moderator of the vendor reproduced it (RC 1377, 2022-03-09, Visual COBOL 6.0, Linux). Our build tells both events with an empty text (`xml.rs:648`; program tried with `--dialect MF`).
  "Chances are that this will have to be raised as a defect and fixed in a subsequent version": later versions may differ. RC 18876 is on the same subject and was not read.
- IBM, empty attribute with COMPAT: `ATTRIBUTE-NAME`, then `ATTRIBUTE-CHARACTERS` with an empty text (APAR PI54586). RC 1377 says that z/OS told neither event; its mode is not told.
- IBM, characters which XML cannot have: refused by us, but PG 6.4 p. 818 has 417 and `hex.`, and APAR PM71757 the output `<G hex.B="00"></G>` for an attribute. For MF (UXJ003) this is likeness only.
- IBM, `null` for a group: nothing changes, JSON-STATUS 33 with IGZ0326I and IGZ0321I for the item below (APAR PH24466). To compare with ours; it does not have INDICATING (UXJ033).
- IBM, receiver too small: `LEN` 0070 for a PIC X(70) and a text cut at 70 (cobolcookbook1.wordpress.com, 2023-05-19, 6.4). It confirms "taken to be the size of the receiver" in `execution.md`.
- `XMLPARSE"COMPAT"` is refused by us; the same page has its codes 1 to 310, and RC 147 (KB 4435) its events for `&amp;` and `&#38;`.
- 14608 (2023-07-26, COBOL Server 8, moderator): at StopRun "all connections (including the bound ones) are closed and cleaned".

## 4. Still open (66), and how much was searched

- **Usual programs, several queries each:** USQ059, 072, 130 (connections), 086, 087, 089 (tables; the code of the OpenESQL Assistant in RC 13632 takes rows only while SQLSTATE is below 02000); UXJ002, 003, 004, 012, 018, 024, 027.
- **One query:** USQ046, 102, 135, 136; UXJ010, 011, 016, 017, 032 to 035.
- **No query of their own,** only their words in the 478 threads of RC which were fetched (less than the brief asks for those that are met seldom): USQ033, 044, 047, 063, 064, 065, 074, 075, 079, 082, 084, 088, 090, 092, 103, 112, 114, 131; UXJ021, 022, 029, 030.
- **Hardly met, only on the way:** USQ091, 094, 099, 100, 101, 110, 111, 113; UXJ014, 015, 019, 020, 036 to 042.

**Known by title, not read, so not counted.** The site refused (403) after a burst of 5 requests at a time, and again after about 10 slow ones; the fetching was ended there. Read these later, a few a day:

| Thread of RC | For |
| --- | --- |
| 21549 SQLCODE +1 with FETCH PREVIOUS using arrays | USQ089 (a search engine shows 01S06, SQLCODE 1, SQLERRD(3) 5) |
| 20286 FETCH PREVIOUS and FETCH PRIOR with Oracle OCI | USQ046 |
| 6022, 18635, 20258, 22924 connection name not found, -19702 | USQ059, 072, 130 |
| 20742 how to set the application name | USQ102 |
| 24390, 28329 timestamps, ADO against ODBC | USQ135, 074 |
| 19490 "XML PARSE fails with 3002 or 1053012", 20573, 21184, 18876, 23664 | UXJ023, 028, 025, empty attributes |

About 227 more threads with SQL, XML or JSON in their title were not read either. The old addresses of two at community.microfocus.com answer with a bot check; not passed.

## 5. Text for docs/evidence

> **XML PARSE of a document which is not well formed (`UXJ005`, `UXJ023`, `UXJ028`).** The codes are in the pages: Micro Focus HRLHLHAXME01 and `6zsI5x9Dtja0k0q7HspO5w` (return and reason codes of XMLSS, codes of COMPAT); IBM Programming Guide 6.4 pp. 645 and 809 with appendix B of the z/OS XML System Services User's Guide (gxlza120.pdf). Published codes agree: 798818 and 791043 (community.rocketsoftware.com 7624, 181), 798768 (IBM swg21294607). Not told: which reason comes where two fit; an element prefix which is not declared, for Micro Focus.
>
> **Changes without COMMIT at the end of a run (`USQ055`).** They are rolled back: a published run with Visual COBOL 2.3.2 and MySQL (community.rocketsoftware.com 5283, 2016) and KB 7009 (6252). No run with DISCONNECT (`USQ058`).
>
> **XML GENERATE of Micro Focus (`UXJ008`, `UXJ013`, `UXJ025`).** Output published from Visual COBOL 2010 R3 (4935, 2011): names which start with XML are unchanged, and the declaration is `<?xml version="1.0" ?>`; from 2.1 on the page has an encoding too, without its value. Server Express 5.1 WrapPack 8 (4082, 2014) leaves `Ä` as it is.
>
> **Searched without a result for the other points:** WebSearch in English, Japanese, Chinese and Portuguese; threads of community.rocketsoftware.com chosen by title from its sitemap (part of them: the site then refused); the fix list of Enterprise COBOL and its APARs on XML and JSON; cobolcookbook1.wordpress.com; archive.midrange.com. Not opened: ibmmainframes.com and ibmmainframeforum.com (browser check), community.microfocus.com (bot check). IBM fix SI43161 of ILE COBOL names XML GENERATE with a decimal comma in its title only (`UXJ010`).
