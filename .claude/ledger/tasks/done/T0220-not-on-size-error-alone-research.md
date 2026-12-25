---
id: T0220
title: Research - NOT ON SIZE ERROR without ON SIZE ERROR: which rule applies (COBOL 85, MF, IBM, NIST)
owner: manual-researcher
priority: 1
size: S
estimate_h: 0.5
actual_min: 11
progress: 100
state: merged
worktree: none (docs/evidence.md edits in main checkout only if no running task claims it; else record in Result)
branch: none
depends: []
claims: []
evidence: [ANSI X3.23-1985 VI-68, MF yaGIFm~isanvDJYFRzN45g, IBM LR 6.4 p.296, NIST NC170A MPY-TEST-F2-23, NC106A, NC171A-NC177A, NC202A, NC253A]
commits: []
updated: 2026-12-22 17:54
---

## Brief
T0211 (tasks/T0211-mf-size-error-refuse-undefined.md) treats a statement with NOT ON SIZE ERROR but without ON SIZE ERROR as if no size-error phrase were written (MF/IBM/RM refuse or cut; ISO1985 provisionally "keep"). NIST's ISO1985 programs (NC170A MPY-TEST-F2-23 and 9 others) expect the targets to stay unchanged in that case, which suggests that "the ON SIZE ERROR phrase is specified" covers either SIZE ERROR phrase. Read the exact text: COBOL 85 (VI-68, the general rules of the SIZE ERROR phrases and of each arithmetic statement), COBOL 2002/2014 if available, the MF page yaGIFm~isanvDJYFRzN45g and the MF Language Reference for "SIZE ERROR phrases", IBM Enterprise COBOL LR 6.4 (p.296 and "SIZE ERROR phrases"), RM LRM. Conclude per dialect: does NOT ON SIZE ERROR alone keep the targets unchanged? Give quotes and page IDs; the search record goes to docs/evidence.md (or the Result if the file is claimed). No vendor compilers.

## Time
- 2026-12-22 17:42 → 17:54 manual-researcher (11 min)

## Log
- 2026-12-22 17:42 manual-researcher: started; reading reference/ for SIZE ERROR rules
- 2026-12-22 17:44 manual-researcher: ANSI X3.23-1985 VI-67/VI-68 read (pdftotext); NIST NC170A MPY-TEST-F2-23 read in ../koopa/testsuite/cobol85
- 2026-12-22 17:47 manual-researcher: ISO/IEC FCD 1989:2001 14.8.4, FLAG-85 NOT SIZE, Annex D.1 item 17 found; 2014 CD 1.2 14.7.4 read
- 2026-12-22 17:50 manual-researcher: MF VC 11.0 LR (local) V6~82, yaGIFm, X~izEPBZ, KzS1v, gor1gb; OC 4.1 lrpdf6; SE 4.0 SP2 lhclan; IBM EC 6.4 LR pp.296-297, PG p.34, ILE 7.3 p.252, OS/390 2.2, VSE 1.1, Linux 1.2; RM 12 LRM p.202
- 2026-12-22 17:52 manual-researcher: cobc 3.2 measured, 7 -std values; Result written; progress 100 (all five dialects concluded)

## Result
Conclusion per dialect (does NOT ON SIZE ERROR alone keep the targets unchanged?):

- ISO1985: the 1985 text puts NOT-alone under "ON SIZE ERROR phrase is not specified" (values undefined, NOT ignored), but the committee of the next standard says the 1985 rules "were not clear" and that most implementors did check; NIST expects unchanged. Keep "keep": it lies within "undefined" and is what NIST and COBOL 2002 require. Cite NIST NC170A + FCD 1989:2001 D.1 item 17, not "open".
- MF: no, undefined (general rule) - EXCEPT COMP-X / COMP-5 targets: either phrase makes only results within the range of the 9s be stored (= target unchanged on size error).
- IBM Enterprise COBOL: no explicit sentence; the rule keys on "the ON SIZE ERROR phrase", named apart from NOT ON SIZE ERROR in the same section -> truncation. ILE COBOL (IBM i) says it outright (undefined, NOT ignored).
- RM: no, undefined, NOT ignored (ANSI wording).
- GC: yes, unchanged, for every -std (measured).

Evidence:

1. ANSI X3.23-1985 (FIPS PUB 21-2) 6.4.2, VI-68: "If the ON SIZE ERROR phrase is not specified and a size error condition exists after the execution of the arithmetic operations specified by an arithmetic statement, the values of the affected resultant identifiers are undefined. ... After completion of the arithmetic operations, control is transferred to the end of the arithmetic statement and the NOT ON SIZE ERROR phrase, if specified, is ignored." VI-67: "If the ON SIZE ERROR phrase is specified ... the values of the affected resultant identifiers remain unchanged". Syntax has two units, [ON SIZE ERROR imperative-statement-1] [NOT ON SIZE ERROR imperative-statement-2]; IV-37 lists "SIZE ERROR or NOT ON SIZE ERROR phrase" as conditional phrases.
2. ISO/IEC FCD 1989:2001 (COBOL 2002 draft) Annex D.1 item 17, p.824: "NOT SIZE ERROR phrase. If a SIZE ERROR phrase is not specified and a NOT SIZE ERROR phrase is specified, checking for the size error condition is done. Justification: In the previous COBOL standard, the rules about whether or not the size error checking was done if only the NOT SIZE ERROR phrase was specified were not clear. ... Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified and SIZE ERROR was not." With checking done, 14.8.4 rules 1-2 (p.407) keep the resultant items unchanged; rule 3b: "If the SIZE ERROR phrase is not specified but the NOT SIZE ERROR is specified, control is transferred to the end of the arithmetic statement and the NOT SIZE ERROR phrase is ignored." FLAG-85 directive g), p.52: "NOT SIZE: If a NOT SIZE ERROR phrase is specified for a statement and there is no SIZE ERROR phrase for the same statement, the statement shall be flagged."
3. ISO/IEC 1989:20xx CD 1.2 (2009, COBOL 2014 draft) 14.7.4 pp.430-431: only "SIZE ERROR phrase is specified" / "not specified" (-> EC-SIZE, fatal); rule 3b and FLAG-85 NOT SIZE are gone; no annex entry found. Not needed for current dialects.
4. NIST NC170A MPY-TEST-F2-23 (ANSI-REFERENCE "V1-67 6.4.2"): MULTIPLY 999999 BY 999999 GIVING 2-digit targets with only NOT ON SIZE ERROR; expects WRK-DU-2V0-1 = 0 (the initial value; truncation gives 01) and the NOT branch not taken. Same pattern in NC106A, NC171A-NC173A, NC175A-NC177A, NC202A, NC253A (T0211 log).
5. MF Visual COBOL 11.0 LR "ON SIZE ERROR Phrase Not Specified", yaGIFm~isanvDJYFRzN45g: "When a size error condition occurs, the value of those resultant-identifier(s) affected is undefined. ... After completion of the arithmetic operation, control is transferred to the end of the arithmetic statement and the NOT ON SIZE phrase, if specified, is ignored."
6. MF VC 11.0 LR "ON SIZE ERROR Phrase Specified", X~izEPBZ_fizqEGvwTzZCw: "If a size error condition occurs, any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified." Parent V6~82dbDQqwsEQvtWxh6_A: "the subsequent action depends on whether or not the SIZE ERROR phrase is specified". KzS1vKYA3GXq1GkgcvzoqQ (The NOT ON SIZE ERROR Phrase) covers only the no-error case. Same text in Object COBOL 4.1 lrpdf6.htm 10.1.5.2.1 (s026) / 10.1.5.2.2 (s027), and Net Express 3.0, Mainframe Express 3.0 lrpdf6.htm.
7. MF exception, VC 11.0 LR "COMPUTATIONAL-X and COMPUTATIONAL-5 Formats", gor1gbCfj_mv7KpGDb7mTQ (same in SE 4.0 SP2 lhclan.htm s043): "The number of "9"s in the PICTURE character string affect the run-time element if the item is a destination field in an arithmetic operation including an ON SIZE ERROR or NOT ON SIZE ERROR clause: the number of "9"s determines whether or not a size error condition is deemed to have arisen due to a decimal digit overflow. When either clause is present, only arithmetic results falling within this range, that is, not causing a size error, are stored."
8. IBM Enterprise COBOL 6.4 LR (SC27-8713-03) "SIZE ERROR phrases" pp.296-297: "If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply and the value of the affected resultant identifier is computed." / "If the NOT ON SIZE ERROR phrase has been specified and, after execution of an arithmetic operation, a size error condition does not exist, the NOT ON SIZE ERROR phrase is executed." No sentence for NOT alone with an error. Programming Guide 6.4 p.34: "If you do not specify the ON SIZE ERROR phrase, the assignment is carried out with truncation." Same silence: COBOL for OS/390 & VM 2.2 LR, COBOL/VSE 1.1 LR, COBOL for Linux x86 1.2 LR.
9. IBM ILE COBOL LR, IBM i 7.3 (SC09-2539-09) p.252 "SIZE ERROR Phrases": "If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the value of the affected resultant identifier is undefined. ... control is transferred to the end of the arithmetic statement and the NOT ON SIZE ERROR phrase, if specified, is ignored."
10. RM/COBOL LRM 2nd ed. (v12) p.202 "Size Error Condition": "If the SIZE ERROR phrase is not specified ...: The values of resultant identifiers for which a size error condition exists are undefined. ... control is transferred to the end of the arithmetic statement and the NOT SIZE ERROR phrase, if specified, is ignored."
11. GnuCOBOL 3.2 measured (cobc with COB_CONFIG_DIR): MULTIPLY 999999 BY 999999 GIVING T PIC 99 (T=0) and ADD 999999 TO U PIC 99 (U=0), each with only NOT ON SIZE ERROR -> T=00 U=00, NOT branch not taken; without phrase -> T=01 U=99. Same for -std=default, cobol85, cobol2002, cobol2014, ibm, mf, rm (evidence for GC dialects only).

Tests that should pin it:
- ISO1985 keep: name "NIST NC170A MPY-TEST-F2-23" and "ISO/IEC FCD 1989:2001 D.1 item 17" (with VI-68).
- MF NOT alone = no phrase (undefined -> T0211 rules): yaGIFm~isanvDJYFRzN45g, X~izEPBZ_fizqEGvwTzZCw.
- MF COMP-X/COMP-5 target with NOT alone keeps the target, size error by the count of 9s: new test naming gor1gbCfj_mv7KpGDb7mTQ.
- IBM NOT alone = truncation: Enterprise COBOL 6.4 LR p.296.
- RM NOT alone = undefined: RM/COBOL LRM v12 p.202.
- GC keep: cobc 3.2 measurement.

Searched without further result (2026-12-22): VC 11.0 LR statement pages ADD/COMPUTE/DIVIDE/MULTIPLY/SUBTRACT (EfOaID7A, tkVKrabV, E67xOtKP, N8sKev0D, oE~K4MSj) only link to the phrase pages; local visual-cobol-12.0-en and enterprise-developer-12.0-en: nothing more; SE 4.0 SP2 cyadir (ja): only that old dialects lack NOT phrases; IBM EC 6.4 Migration Guide: only the DIVIDE/MULTIPLY intermediate-result change; docs.rocketsoftware.com topic yaGIFm under map OVpiPhSQG8bK1nXYQiBpzg 200 (local copy used), maps kqSEc7PNreRDjTSXypD2pg, nB056o8QN_tlVXpGJ0JQxA, zDdr5T1zcWtSWe2Dz9ygsA 404. docs/evidence.md not edited (batch 200 merging): copy this record there later.

## Notes for others
- T0211: MF COMP-X/COMP-5 targets: per gor1gbCfj_mv7KpGDb7mTQ a statement with ON SIZE ERROR or NOT ON SIZE ERROR stores only results within the 9s of the PICTURE, so NOT alone keeps the target there; treating NOT alone as "no phrase" (refused/bytes) is wrong for these targets. ISO1985 "keep" should cite NIST NC170A + FCD 1989:2001 D.1 item 17.

- 2026-12-22 17:55 pm: verified Result present; relayed to T0211 (MF COMP-X/COMP-5 keep, ISO1985 citations, evidence.md copy). Closes when T0211 merges.
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.
