---
id: T0111
title: "Licence of the NIST COBOL 85 suite data and of the built-in copybooks (research)"
owner: manual-researcher
state: review
priority: high
size: S
estimate_h: 1
actual_min: 18
progress: 100
started: 2026-12-22 01:04
finished: 2026-12-22 01:22
worktree: ../koopa-rs-t0111-nist-licence
branch: t0111-nist-licence
depends: []
claims: [docs/{,zh/,ja/}evidence.md (new section only)]
  - docs/{,zh/,ja/}evidence.md: a section of your own
evidence:
  - NIST cobol_form.htm (Wayback 1997-06-16..2023-05-31) "product of the National Computing Centre, UK"
  - 17 U.S.C. 101, 105
  - NTIS PB89151310 (CCVS 85 User Guide 2.0, 1986), tape PB89-151260
  - Pro*COBOL Programmer's Guide 23 front matter; Supplement 1.8 A42524-1
  - CICS TS 5.3 SC34-7402-00 copyright page; Net Express 3.0 pages (c) 1998 Micro Focus
commits: [a4f18c6a1]
updated: 2026-12-22 01:23
---

## Brief

User decision 2026-12-22 (relayed): leave the two NIST programs in crates/cobaltite-cobol/tests/data and the built-in copybooks out of publishing until their licence is known. Find the actual licence: is the NIST COBOL 85 test suite a US government work, how is it distributed publicly (NIST site, mirrors, GnuCOBOL's copy and what it says); where the built-in copybooks (crates/cobaltite-copybooks) come from and under what terms. Record the search and conclusion in evidence.md (en/zh/ja); the conclusion decides whether they may come back (T0112 removes them meanwhile). Keep the Koopa attribution. No EC2. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 01:04 → 01:22 manual-researcher (18 min)

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:03 pm: dispatched; worktree from main 86b95394a. 
- 2026-12-22 01:04 manual-researcher: started; reading copybooks crate and evidence.md
- 2026-12-22 01:19 manual-researcher: NIST page (Wayback captures 1997-2023 of itl.nist.gov/div897/ctg/cobol_form.htm): "The COBOL85 test suite is a product of the National Computing Centre, UK"; no licence on it; live URL now redirects to nist.gov/itl. Programs print "CCVS85 4.2 COPY - NOT FOR DISTRIBUTION", "FOR OFFICIAL USE ONLY", "COPYRIGHT 1985" (NC215A and SQ101M too). GnuCOBOL 3.2 and Debian gnucobol3 3.2-4 do not ship newcob.val; GCC 2003/2025 threads: "not public domain", "neither license nor copyright notice". Koopa README: "licensing is unclear".
- 2026-12-22 01:19 manual-researcher: copybooks classified by header: 6 own text (cics 2, le 2, mfunit 2), 1 Apache-2.0 (CMQV from mq-mqi-nodejs; upstream has no NOTICE), 36 reproduced from vendor-printed declarations (oracle 5, db2 2, hirdb 5, openesql 1, dialog 3, mq 14, xopen 6). progress 70% (research done; docs en/zh/ja + commit left)
- 2026-12-22 01:22 manual-researcher: commit a4f18c6a1 in t0111-nist-licence: new section `#nist-suite-and-copybooks-licence` in docs/{,zh/,ja/}evidence.md (59 lines each, additions only, CRLF kept). No code change, so no test and no cargo run. progress 100%.

- 2026-12-22 01:23 pm: a4f18c6a1 verified; sent to review

## Result

Commit a4f18c6a1 (branch t0111-nist-licence): docs/evidence.md, docs/zh/evidence.md, docs/ja/evidence.md, section "Licences: the NIST COBOL 85 test suite and the built-in copybooks" (anchor `nist-suite-and-copybooks-licence`).

Conclusions:
- NIST CCVS85 is not a US Government work (NIST: "a product of the National Computing Centre, UK"; 17 U.S.C. 101/105). No licence was found anywhere (NIST, NTIS, GnuCOBOL, Debian, GCC, Koopa). The programs print "CCVS85 4.2 COPY - NOT FOR DISTRIBUTION" / "FOR OFFICIAL USE ONLY" / "COPYRIGHT 1985", NC215A.CBL and SQ101M.CBL included. Who holds the rights now is unknown (NCC went into administration; assets passed to a new NCC Ltd, Companies House 04225835). So NC215A/SQ101M should not come back; fetch at test time (GnuCOBOL and GCC do the same).
- Built-in copybooks (43):
  - 6 own text: cics/DFHAID, cics/DFHBMSCA, le/CEEIGZCT, le/IGZIGZCT, mfunit/mfunit, mfunit/mfunit_prototypes. Nothing found against publishing them under BSD-3-Clause.
  - 1 Apache-2.0: mq/CMQV.cpy. Terms met (LICENSE-APACHE, copyright line, change statement; upstream has no NOTICE).
  - 36 reproduce vendor-printed declarations, no licence found: oracle 5, db2 2, hirdb 5, openesql 1, dialog-character 2, dialog/DS-CNTRL.MF (MF's own copybook as expanded in a newsgroup listing), mq 14, xopen 6. Whether interoperability layouts can be protected is a legal question; manuals do not answer it.

Tests: none (docs only). Tests that should pin the decisions once T0112 / the copybook decision lands:
- a test that crates/cobaltite-cobol/tests/data holds no CCVS85 program (e.g. no file containing "NOT FOR DISTRIBUTION"), naming evidence.md#nist-suite-and-copybooks-licence;
- a test that every file under crates/cobaltite-copybooks/builtin has a header naming its source, and that the files allowed for publishing are exactly the 6 own-text ones plus CMQV (with LICENSE-APACHE present).

## Notes for others

- PM / user: the 36 vendor-derived copybooks need a decision (legal question; research cannot settle it). The 6 own-text ones plus CMQV can be published.
- Owner of crates/cobaltite-copybooks/Cargo.toml: `license.workspace` gives only BSD-3-Clause, but the crate contains builtin/mq/LICENSE-APACHE (CMQV.cpy). Consider `license = "BSD-3-Clause AND Apache-2.0"` for this crate.
- Owner of reference/ (T0106?): the NIST cobol_form.htm captures (Wayback 19970616171016, 20230531110710) and vpl/newvplnotice.htm (20010129105100) could be stored in reference/ with README rows and SHA256SUMS lines; not done here because reference/ is outside this task's claims.
