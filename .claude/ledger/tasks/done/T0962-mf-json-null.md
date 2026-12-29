---
id: T0962
title: Micro Focus - INDICATING and JSON NULL of JSON GENERATE and PARSE are refused
short: MF JSON NULL
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0962-on-t0974
branch: t0962-t0989-t0988
depends: [T0889]
claims: [crates/cobaltite-ir/src/markup.rs, JSON runtime]
progress: 100
batch: 295
---

## Brief

The grammar takes INDICATING / JSON NULL from level 24, but markup.rs:660 refuses. The vendor shows the results: JdHdBvKlJsXwZL1TP2SDCw, 2MMdzBA9ZEfmKR0qZPvdww (VC 11.0): `{"GRP1":{"DATA-1":"not null","DATA-2":null,"DATA-3":null}}`, `ITEMA-IS-NULL: Y`, ITEMA `0000`. The first output of JdHd… has misprinted braces: do not pin it. Also JSON `b1(all)` and WITH DETAIL (ap9ZLBEBQgJvQ8RYDXbucA). run, compiled, Java. Evidence and program of each: /home/demo/.cobaltite/patches/examples/micro-focus.tsv and the task file of T0950. Try each on the newest build first (T0950 used an older one).

## Evidence

Read, no program of Micro Focus was run. State `defect` = the page gives the result and we refuse today; checked with the build of the main checkout. `no-test` = we do it today and no test was looked for.

**Conclusion**
- **Release**: INDICATING, IGNORING, CONVERTING ... NULL and anonymous arrays came with 11.0, level 24 (cr3SCeRhPDPy3KgIJ8~e8Q). The grammar has this already. `WITH DETAIL` is as old as JSON PARSE (5.0, level 20). The pages of 12.0 say the same as those of 11.0.
- **The work is small**: the same phrases run for IBM 6.4 today (`indicating`, `converting`, `ignoring` in `crates/cobaltite-ir/src/markup.rs`, and the run time in `crates/cobaltite-description/src/markup.rs`). With `--dialect ibm` programs like the ones of the pages gave null, `Y`/`N`, spaces and zeros as they should. For Micro Focus the refusal "is not in the statements for JSON of Micro Focus" in `phrases_for` is what stops them; its comment is right up to 10.0 only.
- `docs/dialects/compatibility/execution.md`, "JSON of Micro Focus", says that these phrases do not exist: wrong from 11.0 on.
- **WITH DETAIL** does not change data, JSON-CODE or JSON-STATUS. What it writes is known in its words only.
- **UXJ002** can be settled for JSON: two pages against one, see the row.

**Cases** (form of `design/README.md`; ids and columns to be fitted to the area's table)

```tsv
id	situation	expected	source	run	compiled	java	test	state
JSN-001	GENERATE ... INDICATING ELEM1 IS JSON NULL USING 88NULL ALSO ELEM2 IS JSON NULL USING 88NULL2; the parents are 'T' and 'F', both conditions VALUE 'T'	{"GRP1":{"GRPA":{"ELEM1":null,"ELEM2":"hello2"},"GRPB":{"ELEM3":"hello3","ELEM4":"hello4"}}}: the two indicator items are not in the text	JdHdBvKlJsXwZL1TP2SDCw (VC 11.0), nqVuEKIi8iZSS8FeVJIMEA (VC 12.0): example, output given	no	no	no		defect
JSN-002	GENERATE ... INDICATING DATA-1 IS JSON NULL USING "Y" IN NULL-INDICATOR ALSO DATA-2 ... USING "Z" IN NULL-INDICATOR, indicator "Y", DATA-2 spaces	DATA-1 null, DATA-2 " " and no NULL-INDICATOR. As valid JSON: {"GRP1":{"DATA-1":null,"DATA-2":" "}}	JdHdBvKlJsXwZL1TP2SDCw (VC 11.0), nqVuEKIi8iZSS8FeVJIMEA (VC 12.0): the printed text has misplaced braces, {"GRP1":{"DATA-1":null},{"DATA-2":" "}}, so the braces are by the rules of the statement and not by the example	no	no	no		defect
JSN-003	GENERATE ... CONVERTING DATA-2 TO JSON NULL USING SPACES ALSO DATA-3 TO JSON NULL USING ZEROES; DATA-1 'not null', DATA-2 spaces, DATA-3 PIC 9(4) 0	{"GRP1":{"DATA-1":"not null","DATA-2":null,"DATA-3":null}}	JdHdBvKlJsXwZL1TP2SDCw (VC 11.0), nqVuEKIi8iZSS8FeVJIMEA (VC 12.0): example, output given	no	no	no		defect
JSN-004	GENERATE ... CONVERTING with a value which does not match	the item as normal	c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0): "otherwise ... generated as normal"	no	no	no		defect
JSN-005	GENERATE: condition-name with several values or a range (88 X VALUE 'A' 'C' THRU 'E')	null for each of these values	c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0): "can be specified with multiple values or value ranges"	no	no	no		defect
JSN-006	GENERATE: CONVERTING of one item to BOOLEAN and to NULL	true, false or null by its value	c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0): "Tip: identifier-7 ... and identifier-8 ... may reference the same data item"	no	no	no		defect
JSN-007	GENERATE: an indicator which is not PIC X, or not subordinate to identifier-2; a literal of two characters	an error before the program runs	c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0): syntax rules	no	no	no		defect
JSN-008	GENERATE: the item and its indicator in one table (GRP OCCURS 2), or each a table of 2 in one group	null by the indicator of the same occurrence	form not on the pages for GENERATE; IBM 6.4 Language Reference, p. 374-375, examples 2 and 3, with output. VC 11.0 names the phrases as "IBM Enterprise COBOL v6.4 emulation" (cr3SCeRhPDPy3KgIJ8~e8Q)	no	no	no		defect
JSN-009	PARSE {"group1":{"itema":null}} INDICATING ITEMA IS JSON NULL USING 'Y' AND 'N' IN ITEMA-IS-NULL	ITEMA-IS-NULL: Y	2MMdzBA9ZEfmKR0qZPvdww (VC 11.0), fyd7IHEiSY4mxejhHDXdiQ (VC 12.0): example, output given	no	no	no		defect
JSN-010	The same with a value which is not null	ITEMA-IS-NULL is 'N' and ITEMA has the value	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0): "if no null value is found literal-3 is used"	no	no	no		defect
JSN-011	PARSE INDICATING ... USING cond-1 (VALUE 'T' WHEN SET TO FALSE 'F'); USING cond-2 AND cond-3; several VALUE literals	null: the first VALUE of cond-1 or cond-2; else the FALSE value of cond-1 or the first VALUE of cond-3	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0)	no	no	no		defect
JSN-012	PARSE INDICATING ... USING cond-1 without WHEN SET TO FALSE; cond-2 and cond-3 of different items; item and indicator in different dimensions	an error before the program runs	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0): syntax rules	no	no	no		defect
JSN-013	PARSE INDICATING ... USING 'Y' AND 'N' without IN, or cond-1 with IN	the picture allows both; the rule has identifier-10 only with literals and gives no indicator without it: an error	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0)	no	no	no		defect
JSN-014	PARSE {"grp1":{"itema":null,"itemb":null}} CONVERTING ITEMA FROM NULL USING ZEROS ALSO ITEMB FROM NULL USING SPACE; both filled with "A" before	ITEMA: 0000 and ITEMB all spaces	2MMdzBA9ZEfmKR0qZPvdww (VC 11.0), fyd7IHEiSY4mxejhHDXdiQ (VC 12.0): example, output given; the quoted spaces of ITEMB are cut by the page, the item has 10	no	no	no		defect
JSN-015	CONVERTING ... NULL USING a literal or an item, in GENERATE and PARSE	an error: only SPACE, ZERO, LOW-VALUE and HIGH-VALUE in their forms. The grammar takes more	c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0); rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0): fig-constant-1	no	no	no		defect
JSN-016	PARSE with null and none of the phrases	the item is unmodified, JSON-STATUS 32, JSON-CODE 0	XFDxownIyb4srCaYz71Jpw (VC 11.0), MJXa1O4yo7HArDX8IWBBiQ (VC 12.0); rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0): Note	yes	not looked at	not looked at		no-test
JSN-017	PARSE {"mt":{"myTable":[null, null, 21, null,66]}}	only occurrences 3 and 5 are set, JSON-STATUS 64	Te7r39ko5rMv~XQbY~dwAg (VC 11.0): example; XFDxownIyb4srCaYz71Jpw (VC 11.0), MJXa1O4yo7HArDX8IWBBiQ (VC 12.0)	yes	not looked at	not looked at		no-test
JSN-018	PARSE IGNORING JSON NULL FOR ALL	null leaves the item unmodified and JSON-STATUS does not get 32	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0): IGNORING against the default in the Note	no	no	no		defect
JSN-019	PARSE IGNORING JSON NULL FOR A ALSO NULL FOR B	the same for these two; another null gives 32: "effects ... are cumulative"	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0)	no	no	no		defect
JSN-020	PARSE IGNORING ... ALL with CONVERTING or INDICATING of an item	the item is converted or indicated all the same	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0)	no	no	no		defect
JSN-021	PARSE IGNORING NULL FOR A with INDICATING or CONVERTING of A	an error before the program runs	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0): "must not be subject to the INDICATING or CONVERTING phrases"	no	no	no		defect
JSN-022	PARSE with INDICATING or CONVERTING and null: JSON-STATUS, and the item itself with INDICATING	JSON-STATUS without 32 and the item unmodified is what the path of IBM does here; no page of either vendor says it	searched, see below	no	no	no		unsettled
JSN-023	PARSE with INDICATING, and no name for the item in the text	the sentence "if no null value is found literal-3 is used" can be read so, but is about a value which was found; refused today by UXJ024	rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0)	no	no	no		unsettled
JSN-024	GENERATE T FROM B1 NAME B1 OMITTED, B1 OCCURS 2 with C1 PIC 9, ACT = '12'	an anonymous array. The text is not printed; by the rules of names and arrays [{"C1":1},{"C1":2}], which we write today	ap9ZLBEBQgJvQ8RYDXbucA (VC 11.0), 6OTW637OUO54w6FTY0FqHQ (VC 12.0): form; c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0): "an anonymous array is generated with all occurrences"	yes	not looked at	not looked at		no-test
JSN-025	GENERATE T FROM B1(ALL) NAME B1 OMITTED	the same as without (ALL). Today: "the subscript ALL is only for arguments of functions"	ap9ZLBEBQgJvQ8RYDXbucA (VC 11.0), 6OTW637OUO54w6FTY0FqHQ (VC 12.0), c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0)	no	no	no		defect
JSN-026	PARSE T INTO B1(ALL) NAME B1 OMITTED	all occurrences, as without (ALL)	ap9ZLBEBQgJvQ8RYDXbucA (VC 11.0), 6OTW637OUO54w6FTY0FqHQ (VC 12.0), rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0)	no	no	no		defect
JSN-027	A table in a table: FROM C(2) and FROM C(2 ALL)	all occurrences of the last dimension: "only the last subscript can be omitted or replaced with ALL"	c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0), rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0)	no	no	no		defect
JSN-028	FROM C(ALL 2), B1(ALL) of an item which is no table, (ALL) without OMITTED	the first two: an error. The third is not told: the sentence stands with NAME ... OMITTED	c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0)	no	no	no		unsettled
JSN-029	PARSE ... WITH DETAIL, {"msg":{"SND":9,"pid":1289,"txt":"Hello World!"}} INTO msg, everything matches	as without it, no message: PID is 1289, Message text is 'Hello World!'	ap9ZLBEBQgJvQ8RYDXbucA (VC 11.0), 6OTW637OUO54w6FTY0FqHQ (VC 12.0): example; rO5PKRtYxXpyRfrc_2cbqw (VC 11.0), 5REaL_eZtlBY1RU2381z3w (VC 12.0): messages only for conditions	no	no	no		defect
JSN-030	PARSE ... WITH DETAIL SUPPRESS pid, pid 1300 before	pid stays 1300, JSON-STATUS 2 and a message	f9Gu28s2yme4ufQn9E818A (VC 11.0): example	no	no	no		defect
JSN-031	PARSE ... WITH DETAIL where no name matches (COBOL-STRUCTURE into basic-person-info)	JSON-CODE 106 and JSON-STATUS 3, target unmodified, no NOT ON EXCEPTION; messages. Without WITH DETAIL we give 106 and 3 today	tutorial Parsing a JSON Text String, tQIgrqufnvI7FyVRPfw_~g and d~fBcy40Hk8iH1ApC6vUmw (VC 12.0): "The '106' is a fatal conversion error and the 3 is the reason"	no	no	no		defect
JSN-032	The messages of WITH DETAIL	one for each condition, the text as in the lists of codes: "JSON PARSE on line <line-num>, no JSON name matched <name>." Not told: number or prefix, the device, the order, and how the line is counted	XFDxownIyb4srCaYz71Jpw (VC 11.0), MJXa1O4yo7HArDX8IWBBiQ (VC 12.0); fuBtLnZ~pzGPW_x~V7aQ5g (VC 11.0) for the exceptions	no	no	no		unsettled
JSN-033	GENERATE of a table with OCCURS DEPENDING ON 0 (UXJ002, refused today)	"children":{"child":[]}: an empty array, also where it is all that its group has	4_OGR3xoaOTVBwD4L7iZpw (VC 12.0), the text for the tutorial, whose program tf_JU~bAo9Uo5bbSaDV87Q moves 0 to NUM-OF-CHILDREN; c5hUvFM3~REdTprn24lLIg (VC 11.0), bo4qNheOXKz7ZQdSPlaI1g (VC 12.0): "always retained ... {"table-name":[]}". Against it G6sqzoISZJbb2qBNAcOiyQ (Appendix B): the group is null	no	no	no		defect
JSN-034	The phrases below level 24, and ALL as a subscript here	refused by the version: "They now also have NULL support", "anonymous arrays" are new in 11.0	cr3SCeRhPDPy3KgIJ8~e8Q (VC 11.0), Cumulative Changes 12.0	yes	not looked at	not looked at		no-test
```

**For the PM**: WITH DETAIL needs a registered point for the form and the device of its messages; where nothing is to be reported it can run at once. UXJ002 can be a task of its own.

**Searched**
- `reference/micro-focus`: all 16 pages with JSON of Visual COBOL 11.0 and the 18 of 12.0. The Japanese pages of 5.0 to 11.0 have none of the null phrases.
- New, from docs.rocketsoftware.com (12.0 for Eclipse on Windows): the tutorials on JSON GENERATE and JSON PARSE with their programs and data. They show the output of the first run as a picture (Justin, Case, 0024, TOWN OF POSTALADDRESS OF COBOL-STRUCTURE = Westminster), and only speak of the messages of WITH DETAIL. The page for Visual Studio (urd1742952287901) has the same one picture. Copies: `/home/demo/.cobaltite/patches/batch294/reference/visual-cobol-12.0-en/`, to go into `reference/` with a row in its README and SHA256SUMS.
- Titles of the messages (`vcedmessages-12.0-en/toc.json`): no run-time message of JSON PARSE; COBCH1892 and COBCH2375 only.
- IBM 6.4 Language Reference, p. 373-390, for the null phrases: it does not say what JSON-STATUS is with INDICATING or CONVERTING either; its chapter "Handling JSON null values" is in the Programming Guide of 6.4, which is not in `reference/`.
- WebSearch, English, no browser: pages of the same manuals and messages of IBM (IGZ0321I, IGZ0322I), nothing on those of Micro Focus. microfocus.com answers 403.

Also: a registered point for the texts of WITH DETAIL (number, prefix, device, order); UXJ002: the statement page and the tutorial give `[]` for a table with 0 occurrences, one appendix `null` for its group: weigh them. Take the 8 pages of `~/.cobaltite/patches/batch294/reference/visual-cobol-12.0-en/` into `reference/` with their checksums and editions.

## Log
- 2026-12-29 05:27 manual-researcher: section Evidence written (pages, cases, what no page tells); no code, state unchanged.

- 2026-12-29 08:37 Case table (69 rows: 62 defect, 4 unsettled, 3 no-test) and design page written, uncommitted: design/cases/json-null.tsv, design/json-null.md. No code. Waits for the review of the table. "Now" was tried with target/debug/cobaltite of 00:53 (MF: refused; the path of IBM 6.4, which would be used: runs).
- The Programming Guide of IBM 6.4 is in reference/ now: p. 614-615 and 621 have both phrases with output, but not JSON-STATUS.
- Found in the shared code: a second INDICATING or CONVERTING NULL for one item is lost without a word; in an array shorter than its table the indicators of the missing occurrences stay as they were; `uses` has "set or used" for the items of all these phrases.
- Not here: WITH DETAIL (T0988) and a table without occurrences (T0989) are in the applied patches.
- 2026-12-29 08:53 runtime-engineer: review 1 read, no code yet (T0965 and T0974 go first). Decided for the code:
  - The examples of both pages (JdHd..., 2MMd...) name neither NAME/SUPPRESS of the indicator nor its name in the text: both become points.
  - JSON-STATUS can only be read by the program, so "not told" is a value which S9(9) cannot have (4 bytes X"80"), put by JSON PARSE; the check is at each operation, end and leaf condition that reads the register, as `hostfd` does it for run, compiled and Java.
  - `Element` gets lists for indicators and constants, and the names of the indicators of its group; new codes from UXJ032, one for each vendor.

- 2026-12-29 09:26 Table corrected (86 rows), code for run, compiled and Java, tests, guide (en, zh, ja) written. NOT compiled, not committed. Patch ~/.cobaltite/patches/batch294/t0962.patch, on 2c4b76e1e + T0989.patch + T0988.patch (tree dfade5142). precheck.py text: nothing found. Points UXJ032 to 042.
- To run: check of the workspace; runtime undefined; interp markup, unspecified_markup; java markup, unspecified (generate first); semantics uses; cli compile; rules (all).
- 2026-12-29 10:07 Compiled on a pool machine; T0989 and the WITH DETAIL part of T0988 are in the same tree and were compiled and corrected with it. Pass: check without warnings; core, parser, runtime, interp, semantics, ir, lint, rules; java markup; cli compiled_programs_do_what_run_does. Not finished: all of java, cli lint, format and graph, golden full (log: /tmp/claude-1000/s/124976812947/scratchpad/r7.log). Not committed. Patches: batch294/t0962.patch (on T0989 + T0988), batch294/t0962-with-t0989-t0988-on-2c4b76e1e.patch (all three; tree d9e33ceb3).
- Left: one commit each for T0989, T0988 (part) and T0962 on the merged tree: conflicts with T0974 in `element` of ir/markup.rs and in dialect_questions.tsv (12 here).
- 2026-12-29 10:23 Commit 6bf9cb7db on 5253081d9 (T0988), ca212ff33 (T0989), 6413924f5. The name of an indicator in the text is compared without its #. Tests on the tip 6bf9cb7db: check without warnings; interp markup, rules, java markup and unspecified, cli compile and check_for: 555 passed. The tip only was run, not each commit. No grammar change, so no golden.
- 2026-12-29 10:26 Also passed: cli format and graph, semantics uses, runtime, ir (372); precheck text ok. The markup, rules, java and compile runs were on a tree which differs from 6bf9cb7db only in the data of one test of format.rs.
- 2026-12-29 10:50 Review point corrected in cb783bead, on 6bf9cb7db: subscripts of condition-names are taken again (BOOLEAN and INDICATING, both dialects, tested in run, compiled and Java); JNU-016, 037, 087, JOD-069 and the guides corrected. Found: the compiled case json-null-mf ended with UXJ027 before its end, hidden as `.shows` found "12" in the error message; corrected. Tests: interp and Java markup, all of rules, cli compile (compiled_programs), check_for.
- 2026-12-29 12:48 PM: closed, in main with 6bf9cb7db, cb783bead.

## Time

- 2026-12-29 09:05 → 2026-12-29 09:26 runtime-engineer
- 2026-12-29 08:26 → 2026-12-29 08:37 runtime-engineer
- 2026-12-29 09:29 → 2026-12-29 10:23 runtime-engineer (with T0989 and T0988)
- 2026-12-29 10:34 → 2026-12-29 10:50 runtime-engineer (the point of the review)

## Result

INDICATING, IGNORING, CONVERTING ... NULL and `b1(ALL)` run for Micro Focus as for IBM. What no page tells is a point (UXJ032 to 042) at its default refused. Commit 6bf9cb7db, tested.

Affected: IBM programs which ran: JSON-STATUS read after an indicated null (gave 0), an array shorter than its table with INDICATING, the name of the indicator in the text, NAME/SUPPRESS of the indicator, contradictory phrases for one item, ZERO for an alphabetic item at PARSE: all refused now, most can be accepted by policy. Micro Focus: refused before. docs/using/json-null.md (en, zh, ja) has old, new and the remedy, with a tested example.

## Notes for others

### PM decision, 2026-12-29

The four proposals are accepted, unless the review finds a page: 1. JSON-STATUS after an indicated null is a point only where the program reads JSON-STATUS or has WITH DETAIL. 2. No value in the text for an indicated item, or a short array: a point, `unguaranteed` sets the "not null" value. 3. One indicator for two items at PARSE, SUPPRESS with INDICATING, two constants for one item: refused at every level. 4. `(ALL)` without NAME ... OMITTED: refused at every level. The second INDICATING or CONVERTING NULL that is lost without a word, IBM too, is corrected here.

## Review 1 (RETURN)

T0962 case table: **RETURN**, by reading only. The examples (JNU-006, 017, 026, 041) match the pages of both vendors. LR and PG are IBM 6.4.
**The four decisions**
1. **No. 2 (JNU-039): split it; the missing name is settled, so run it.** Both vendors know two cases only: null found, or "if no null value was found" the other value (rO5PKRtYxXpyRfrc_2cbqw; LR p. 386-387: "whether a JSON null value was encountered or not"). A missing name is "not found": N, item unchanged, JSON-STATUS 1. Optional fields are everyday JSON, so the default must not stop there; UXJ024 (MF) and UXJ006 (IBM) lose this case. The short array stays a point: PG p. 612 says the items of a missing occurrence "are not assigned", and the indicator can be one of them.
2. **No. 1 (JNU-038): open, but `unguaranteed` 0 is the weaker value.** Code 32 says "unmodified because of value null", which is true here, and the notes give 32 for nulls not ignored: I would take 32 (64 in a table). Raise the point when the status is read, as decided for RETURN-CODE in T1022; else a program that reads JSON-STATUS only after another PARSE stops too.
3. **No. 3 (JNU-040) and no. 4 (JNU-063): no page settles them, keep.** But the same phrase written twice with the same values is harmless: a row, and it runs.
**Wrong or unsupported rows**
4. **JNU-052** contradicts 038: IGNORING ALL excepts A, so A's status is the same open point, not 0. **JNU-046:** no page says CONVERTING clears 32; mark it `ours:`.
5. **JNU-013:** c5hUvFM3~REdTprn24lLIg forbids NAME and SUPPRESS of an item which GENERATE ignores, and IBM calls the indicator "otherwise ignored". So "no effect" is not settled: an error or a point. PARSE has no such row.
6. **JNU-035:** the text "should not" (IBM "shall not") contain the indicator's name, so status 2 is our conclusion: `ours:` or a point.
7. **JNU-015, and "the item itself" in 014:** no page forbids these for GENERATE. They need a code, or `ours:` with the reason. **JNU-012:** SUPPRESS WHEN before the indicator is `ours:` too.
8. **JNU-069** is one row for a whole vendor. Split it: missing name, short array, indicator outside the group, two phrases for one item, IGNORING with CONVERTING BOOLEAN (IBM allows it, MF does not, 054), and JSON-STATUS, where IBM programs get 0 today without a word. The guide must tell IBM users what changes.
9. **JNU-065:** say whether the program runs below level 24 after the warning.
**Missing rows**
10. PARSE: null for the parent group of an indicated item, or that group missing; null in place of the whole array of a table with INDICATING or CONVERTING; an exception after an indicator was set (JSON-CODE, ON EXCEPTION, which indicators stay).
11. Both: the condition under a FILLER PIC X; NAME OF the indicated item; an OCCURS DEPENDING ON table with indicators; generic SUPPRESS WHEN SPACE with INDICATING.
12. Item kinds for CONVERTING: PIC N, numeric-edited, COMP-5, signed DISPLAY, PIC 9 with LOW-VALUE, and PARSE ZERO into PIC X.
**Java:** refused today in 64 rows; `CobolMarkup.java` already reads the null fields, but holds one indicator and one constant for each item. JNU-010, 021 and 033 need lists there and in Rust. Test each row in run, compiled and Java, the points at both levels.

## Review 2 (RETURN)

Reviewed by reading, 10:27 to 10:33. New code was not run. "Tried" = the old binary `/home/demo/Workspaces/koopa-rs/target/debug/cobaltite` of 00:53. Paths are relative to /home/demo/Workspaces/koopa-rs-t0962-on-t0974.

**T0989 ca212ff33: PASS.** Points of Reviews 1 and 2 are answered. Run and Java agree by reading.
- Note: JOD-069 (design/cases/json-after-odo.tsv:61) says GENERATE with SUPPRESS of the table runs. Its own test (micro_focus.rs:401) and the design page say it ends with the range message. Correct the row.
- Note: docs/using/json-tables.md says "when one of these statements uses the table". Add that GENERATE also stops for a suppressed table.

**T0988 part 5253081d9: PASS.** Both Review 2 points are done (the anchor is there, `thread_local!` moved). UXJ030 is tested at the default and at unguaranteed, and at the default in a compiled program.

**T0962 6bf9cb7db: RETURN, one point.**
1. Confirmed: valid code is refused, and nobody is told. `flag()` in crates/cobaltite-ir/src/markup.rs:898-901 refuses every subscripted condition-name. CONVERTING ... BOOLEAN uses `flag()` too, so Micro Focus programs that ran also stop.
   - Program: `01 G. 05 T OCCURS 2. 10 F PIC X. 88 F-YES VALUE 'T' FALSE 'F'.` with `JSON GENERATE D FROM T(I) CONVERTING F TO JSON BOOLEAN USING F-YES(I)`.
   - Tried: it ran for IBM and MF with the right text, and so did `JSON PARSE ... USING F-YES(1)`. `INDICATING F ... USING N-NULL(I)` ran for IBM. By the code, all now end before the run with "cannot have a subscript".
   - Page: IBM 6.4 Language Reference p. 71: if the conditional variable needs subscripts, a reference to its condition-names "also requires the same combination of subscripting" (also p. 248). The two Micro Focus statement pages forbid subscripts for other identifiers, not for condition-names. JNU-016 rests only on examples without a subscript.
   - json-null.md does not list it, "Micro Focus: refused before" in Affected is wrong for BOOLEAN, and only INDICATING is tested.
   - Smallest correction: remove the subscript part of the check (as on main), keep that for reference modification, change JNU-016/037 and the two `TN-NULL(1)` test lines, and add a BOOLEAN test for both dialects.

**IBM programs that stop now: the pages support it.**
- JSON-STATUS: p. 386 has 32 for nulls that are not ignored and nothing for INDICATING, so the old 0 has no page. A point is right.
- Short array: open (Programming Guide p. 612, by Review 1; I did not reopen it). Name of the indicator in the text: "shall not" (p. 387).
- Old, new and remedy are in the guide in en, zh and ja. The JSON-STATUS example is tested; the short array has a test but no guide example.

Notes on T0962, not holding up:
- json-null.md says the run ends where JSON-STATUS is read. If a contained program reads it, the run ends at the JSON PARSE (AtOnce). Only unspecified-behaviour.md:898 says so; add half a sentence.
- Doubt: `WRITE ... ADVANCING JSON-STATUS` after such a null. Run does not check the mark there (undefined.rs `uses` has no Write), while Java's `told` stops.
- Doubt, exotic: Java, `INTO T(2)` with an indicator in a REDEFINES of T's record whose table has another stride. `is_inside` in crates/cobaltite-java/src/markup.rs counts it as in the group, so the offset may differ from run.

Proposed line for cases.md: "A check added to a helper: list every phrase that calls it, and try each on the old binary in each dialect."
