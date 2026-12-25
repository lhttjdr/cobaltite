---
id: T0531
title: "MF 2.1-2.2U2: REWRITE collection FROM a literal: the example allows it, the picture does not (GUID-54161CCB)"
owner: manual-researcher
priority: high
size: S
estimate_h: 1
actual_min: 21
progress: 100
state: merged
worktree:
branch:
depends: T0485
claims: research only (Result); then grammar follow-up
evidence:
  - ED 2.2/2.2U1/2.2U2 GUID-CE0C473B-4A8C-4FC8-A515-241E1E0F1459 (COBCH1644)
  - ED 2.1-2.3 GUID-54161CCB-2E3A-48D4-95BB-CDFB4E93930D (REWRITE Collection)
  - ED 2.1-2.2U2 pictures GUID-7FC564F6, GUID-129A6E5F, GUID-C13D0E12, GUID-81641E74
commits: []
updated: 2026-12-25 16:34
---

## Brief

From T0485 (tasks/T0485-mf-syntax-refused-3-8-16.md, Needs): GUID-54161CCB has the example `rewrite stringList from "ITEM REWRITE" key 0` in every version from 2.1, while the 2.1-2.2U2 picture allows only an identifier after FROM. T0485 accepts the literal from product 2.3. Search other 2.x books (class library, release notes, ja ED21/2.2 pages, Rocket KB) for which one is right at 2.1-2.2U2. If one settles it, follow it (grammar task). If the manual still contradicts itself, register a point per the UB policy (refuse by default, unguaranteed accept with a warning) in a grammar follow-up. Record the search in docs/evidence/README.md.

## Time
- 2026-12-25 16:13 → 16:34 manual-researcher (21 min)

## Log

- 2026-12-25 pm: created from T0485 report.
- 2026-12-25 16:13 manual-researcher: started; read T0485 log, reference README rows, stored 2.x pages and pictures.
- 2026-12-25 16:18 stored copies: GUID-54161CCB text identical 2.1-2.2U2 (sha cbb0f593…) and in 2.3 only whitespace differs; picture GUID-7FC564F6 2.1-2.2U2 (d84759bf…) = `REWRITE identifier-1 FROM identifier-2 KEY identifier-3`, 2.3+ (10119b88…, bytes of 3.0) adds source-literal/key-literal, INVALID KEY, END-REWRITE.
- 2026-12-25 16:20 sibling pages: the 2.1-2.2U2 pictures of READ (GUID-129A6E5F), WRITE (GUID-C13D0E12), DELETE (GUID-81641E74) collection draw identifiers only, while their own unchanged examples use `read stringList into val key 0` and `write stringList from "item 0"` (no KEY, though the picture draws KEY as required). Cobol.kg already accepts KEY literal from level 16 for all four (comment "as createStatement").
- 2026-12-25 16:22 amc tocView.html of ED21/ED22/ED22U1/ED22U2/ED23 walked; what's-new pages of 2.2, 2.2U1, 2.2U2, 2.3 (from ED23) read: no collection-syntax change listed (2.2U1 managed syntax: method-signature parameters, CONSTANT, STRING/UNSTRING/INSPECT on string; 2.3: TYPE OF generic, self::/super:: not needed, ATTRIBUTE-ID).
- 2026-12-25 16:25 web: microfocus.com/documentation redirects to OpenText 404; Wayback availability API: no capture of GUID-54161CCB or GUID-7FC564F6 under any infocenter/VC/ED path tried (CDX flaky: "Temporarily Offline", empty even for a known capture). Google 429 captcha, DDG captcha, Bing unrelated results; Yahoo! JAPAN worked.
- 2026-12-25 16:30 Yahoo! JAPAN `"REWRITE Collection 文"` → ED23U1 GUID-CE0C473B (COBCH1644). The same page is served by ED22, ED22U1 (feedback subject "Enterprise Developer for Eclipse 2.2") and ED22U2 ("2.2.2"), not ED21 (404); its parent GUID-2AE60433 (COBCH1641-1660) lists it in 2.2-2.3. Text: REWRITE with a literal FROM and a KEY "will update list at key 2".
- 2026-12-25 16:34 Result written; progress 100 (question answered for 2.2-2.2U2, 2.1 left to a decision with a recommendation).

## Result

**Conclusion.**

- **2.2, 2.2 Update 1, 2.2 Update 2: a literal after FROM is allowed.** Two pages of these builds show it, against one picture. One of them is the compiler message COBCH1644, which names the REWRITE with a literal as the correct form. So the picture GUID-7FC564F6@2.1-2.2U2 is incomplete there.
- **2.1: still contradictory in the strict sense.** Only the example on GUID-54161CCB shows the literal: COBCH1644 is not on the 2.1 site (404), and the 2.1 TOC lists COBCH16xx only up to 1611 and 1620. Still, the 2.1 pictures of all four collection statements leave out things their own unchanged examples use, so the pictures of that family are demonstrably incomplete. Cobaltite already accepts `KEY literal` from level 16 for READ, WRITE, DELETE and REWRITE of a collection, on the examples alone (Cobol.kg "from level 16, as createStatement"). Accepting FROM literal at 2.1 would follow the same rule. Refusing it while accepting `key 0` from the same example would be inconsistent.
- **Recommendation for the grammar follow-up.**
  - Accept `REWRITE collection FROM literal KEY …` from product 2.2 on (settled by GUID-CE0C473B).
  - At 2.1, either accept it like KEY literal (recommended, consistent), or register a UB point (refuse by default, unguaranteed accept with a warning). If it is refused at 2.1, the KEY-literal acceptance at level 16 has the same weakness and should get the same treatment. PM decision.

**Evidence** (amc = `https://www.amc.rocketsoftware.co.jp/manuals/<site>/html/<page>`):

- Enterprise Developer 2.2, 2.2 U1 (feedback subject "Enterprise Developer for Eclipse 2.2 Help Feedback"), 2.2 U2 ("… 2.2.2 …") and 2.3, GUID-CE0C473B-4A8C-4FC8-A515-241E1E0F1459, "COBCH1644 Cannot use KEY phrase with WRITE statement applied to lists": "You cannot use the KEY phrase in these circumstances, but you can use the KEY phrase with the REWRITE statement, which enables you to write to a specific location in your list." Example: `write stringlist from "New item" key 2 *> this is incorrect` / `rewrite stringlist from "New item" key 2 *> but this will update list at key 2`. Related links: WRITE Collection (GUID-9F37A708) and REWRITE Collection (GUID-54161CCB). SHA256: ED22 and ED22U1 3fe8ffd53e8f2e1628450c994ac13b54f86a8aa655caba977050d4e65222d433, ED22U2 7e57d7a3616d246ab3d0b141c622e178976f0ca541eae8ca758f19f3857c5500, ED23 5103c4bd745cbcf00c5875e685657563789bdc1e1b8ee176d344695de96ae3de. ED21: 404. Not yet in reference/: the follow-up should store it (README row and SHA256SUMS).
- Its parent page GUID-2AE60433-5DDB-4620-8FF9-E489F95449EF (COBCH1641 - COBCH1660) lists COBCH1644 in ED22, ED22U1, ED22U2 and ED23 (ED21: 404). The tocView.html of ED22 to ED22U2 does not link either page; the feedback subject dates them to those builds.
- Enterprise Developer 2.1 to 2.3, GUID-54161CCB-2E3A-48D4-95BB-CDFB4E93930D (REWRITE Collection 文, in reference/): "identifier は、リストまたは辞書集合タイプの名前です。" Example: `rewrite stringList from "ITEM REWRITE" key 0`. The text is byte-identical in 2.1 to 2.2U2; 2.3 differs only in whitespace.
- The picture GUID-7FC564F6-…-low.png: 2.1 to 2.2U2 (sha d84759bf…) `REWRITE identifier-1 FROM identifier-2 KEY identifier-3`; 2.3 on (10119b88…, bytes of 3.0): `REWRITE {collection-identifier FROM {source-literal | source-identifier} KEY {key-literal | key-identifier}} [INVALID KEY …] [NOT INVALID KEY …] [END-REWRITE]`.
- The same pattern in the sibling pages of 2.1 to 2.2U2, all in reference/:
  - READ Collection GUID-07B98262: the picture GUID-129A6E5F draws `READ identifier-1 INTO identifier-2 KEY identifier-3`, the example says `read stringList into val key 0`.
  - WRITE Collection GUID-9F37A708: the picture GUID-C13D0E12 draws `WRITE identifier-1 FROM identifier-2 KEY identifier-3` with KEY required, the example says `write stringList from "item 0"`.
  - DELETE Collection GUID-D45B9275: the picture GUID-81641E74 draws `DELETE identifier KEY identifier`.
- What's new pages (read from ED23): 2.2 GUID-BB691CCC, 2.2 U1 GUID-D006DDF0, 2.2 U2 GUID-AD5D0C55 and 2.3 GUID-333CECD0. None lists a change to the collection statements, so nothing says the literal was added in 2.3.

**Tests that should pin it (grammar follow-up):**

- `micro_focus_rewrite_collection_from_a_literal_guid_7fc564f6` (dialects.rs):
  - accepted at 2.2, 2.2U1 and 2.2U2, naming GUID-CE0C473B (COBCH1644) and GUID-54161CCB;
  - at 2.1: accepted (recommended) or the registered point at its default (refuse) and at `unguaranteed`, naming GUID-54161CCB and GUID-7FC564F6@2.1-2.2U2;
  - the FLAG"OSVS"/"DOSVS"/"VSC2" cases at 2.2 too.
- Also re-point the `before_2_3` expectation in `micro_focus_statements_by_level_and_drawing` for REWRITE (not for STRING, which is outside this task).
- `cargo test -p cobaltite-rules --test manual_pages`, once the docs cite GUID-CE0C473B.

**Search record, ready for docs/evidence/README.md** (section "Micro Focus 2.1 to 2.2 Update 2: REWRITE of a collection FROM a literal (T0531, 2026-12-25)"):

- reference/: `enterprise-developer-{2.1,2.2,2.2-u1,2.2-u2,2.3,2.3-u1,2.3-u2,3.0…11.0}-ja/GUID-54161CCB…` and the picture GUID-7FC564F6, compared by SHA256 (above). The sibling pages GUID-07B98262, GUID-9F37A708, GUID-D45B9275 and GUID-03EEDEF5 with their pictures. `enterprise-developer-2.1-en` has no JVM collection pages. `HRLHLHCLAN01`, `HRLHLHCPRO01` and `HRLHLHGLOS01` of 2.1 and 2.2U2: nothing on REWRITE of a list.
- amc with curl, 2026-12-25:
  - `manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/tocView.html`, walked for 集合, コレクション, リスト, 辞書, collection, dictionary, 新機能 and COBCH16xx. Hits: the six collection-statement pages, COBCH1606 and COBCH1607 (2.1; nothing on literals), and in ED23 the what's-new subtree.
  - What's new 2.2, 2.2 U1, 2.2 U2 and 2.3 (`ED23/html/GUID-BB691CCC…`, `GUID-D006DDF0…`, `GUID-AD5D0C55…`, `GUID-333CECD0…`), JVM COBOL support `GUID-DEAFFCA6…` and JVM code `GUID-9D20701D…`: no collection change.
  - `GUID-CE0C473B…` (COBCH1644) and `GUID-2AE60433…` on ED21 (404), ED22, ED22U1, ED22U2 and ED23 (200): the finding above.
- microfocus.com/documentation: `visual-cobol/{VC21,VC22,VC221,VC222,VC23}/EclWin/GUID-54161CCB…` and `enterprise-developer/{ed22,ed221,ed222,ed23}/ED-Eclipse/…` all redirect (301, 302) to `opentext.com/404` (444).
- Wayback Machine:
  - The availability API for GUID-54161CCB….html and GUID-7FC564F6…-low.png under `documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.{enterprisedeveloper,visualcobol}.{eclipsewin,eclipseux,vs2010,vs2012}/` and `www.microfocus.com/documentation/{visual-cobol/VC21…VC23/EclWin,enterprise-developer/ed22,ed23/ED-Eclipse}/`: no capture (23 checks) or an error (7).
  - CDX: "Temporarily Offline" for the prefix queries, and empty even for the known capture of ENUMID2010IMG-low.png (20130614123505), so CDX was not usable that day.
- WebSearch (standard), with the queries `"rewrite stringList from" COBOL`, `"REWRITE Collection 文" COBOL リスト 辞書`, `COBOL REWRITE 集合 列表 字典 "rewrite" "key 0" Micro Focus JVM COBOL`, `… "source-literal" "collection-identifier"`, `… Visual COBOL 2.2 collection syntax` and `site:community.rocketsoftware.com OR site:portal.microfocus.com …`. The hits were only VC 2.3 to 9.0 copies of GUID-54161CCB, 9F37A708 and 07B98262, with the same example. Nothing of 2.1 or 2.2, and no Rocket KB or community post.
- Browser (Playwright MCP, headless Chromium):
  - Google: 429, captcha.
  - DuckDuckGo (html and JS versions): image challenge.
  - Bing (URL and typed query): unrelated Japanese-market results.
  - Yahoo! JAPAN:
    - `"REWRITE Collection" "stringList" COBOL` → only academia.edu "Visual COBOL: A Developer's Guide to Modern COBOL" (2017; not a manual of 2.x, not opened).
    - `"REWRITE Collection 文"` → ED23U1 GUID-CE0C473B (COBCH1644), `ED23U1/vc23indx.html`, `ED23U1/ed23indx.html`. This led to the finding.

## Notes for others
- 2026-12-25 16:13 pm: dispatched (research, no worktree; Result only, evidence README edit allowed in main via a later docs task).
- 2026-12-25 16:34 manual-researcher → PM: the grammar follow-up needs (a) the decision for 2.1 (accept like KEY literal, recommended, or a UB point), (b) storing GUID-CE0C473B and GUID-2AE60433 of ED22/ED22U1/ED22U2/ED23 in reference/ with README row and SHA256SUMS, (c) the evidence README section (en/zh/ja) from the record above.
- 2026-12-25 16:35 pm: PM ruling: accept REWRITE collection FROM literal from 2.1 (manual example GUID-54161CCB from 2.1, COBCH1644 GUID-CE0C473B at 2.2-2.2U2; same basis as KEY literal from level 16). Readable ED22* pages count as page text (T0102: picture bytes alone date nothing). Grammar follow-up T0536. Research closed (no commit).
