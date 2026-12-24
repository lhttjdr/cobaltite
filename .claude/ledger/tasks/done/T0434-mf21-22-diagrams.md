---
id: T0434
title: "MF 2.1, 2.2, 2.2U1, 2.2U2 syntax diagrams: finish the transcription"
owner: grammar-engineer
priority: high
size: L
estimate_h: 1.5
actual_min: 41
progress: 100
state: merged
worktree: ../koopa-rs-t0434-mf21-22-diagrams
branch: t0434-mf21-22-diagrams
depends: [T0433]
claims: [crates/cobaltite-parser/tests/diagrams/mf/**, crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv, crates/cobaltite-parser/tests/diagrams.rs, docs/dialects/syntax-diagrams*, docs/*/dialects/syntax-diagrams*, docs/dialects/compatibility-notes/diagrams.md]
commits: [59dc19df4, 727fd1785, 2637803fb]
updated: 2026-12-25 07:11
---

## Brief

Goal: finish the syntax diagrams of Micro Focus 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2, whose Japanese Language References are complete in reference/micro-focus/ (enterprise-developer-2.1-ja, -2.2-ja, -2.2-u1-ja, -2.2-u2-ja; 2.1 also in English) but which the overview shows "transcribed in part" (2.3U2: 577 of 677 families; 2.3/2.3U1: 571/575; 2.2U2: 564; 2.2U1: 558; 2.1/2.2: 547).

For each of the 677 families that does not yet name the version: read the picture of that version's page and either add the version to the spec (same syntax), add an @version spec file (different syntax), or mark the version as not having the diagram (the existing before:/versions mechanism). Also settle that version's rows in tests/diagrams/mf-ja-editions-differs.tsv (kinds: bytes, unshown, image-missing, format, english-only).

Start from:
- crates/cobaltite-parser/tests/diagrams.rs: lines 171 (2.x checks), 1940 (PARTIAL_OPEN), 2174 (the "in part" count).
- crates/cobaltite-parser/tests/diagrams/README.md (spec format), mf-ja-editions-differs.tsv header.
- docs/dialects/compatibility-notes/diagrams.md#micro-focus-diagrams (which books are here).
- Prior work: tasks/done/T0392-mf-23-updates-diagram-versions.md, tasks/done/T0103-mf-2x-partial-open.md.

Rules: the manual page is the evidence; a picture that cannot be read (missing image, GIF only) is recorded as such, not guessed. A family the version does not have needs strict mode to report it at that level (PARTIAL_OPEN) or a known: line with the page. If the grammar must change, the change is a separate commit and needs golden full.

Done: every family names the version or says why not; the version's differs rows settled or explained; overview regenerated (COBALTITE_WRITE_OVERVIEW=1, docs en/zh/ja copied back); compatibility README cell for these versions updated in en/zh/ja if they become complete; diagrams test and manual_pages green on EC2; 0 warnings; committed with the trailer. Box: write code first; record "waiting for box" in the Log when only tests are left (each box start needs the user's approval through the PM).

## Time

- 2026-12-25 06:29 → 07:05 grammar-engineer (36 min)
- 2026-12-25 07:06 → 07:11 reviewer (5 min, review)

## Log

- 2026-12-25 04:54 pm: created at the user's request (priority high).

- 2026-12-25 06:35 grammar-engineer: scan with the T0433 scripts (fam, gap, named, cov, miss): 130/130/119/113 families do not name 2.1/2.2/2.2U1/2.2U2, all later with before:, no hole; no picture of the four folders has the bytes of a spec not naming the version. Unknown pictures: HRLHLHPDF603IMG/625IMG (HRLHLHDPF602), atarmf01-08 and HRLHLHDRMF03IMG (not in the folders), a_left/a_right (navigation), pages of other books. progress 25
- 2026-12-25 06:45 grammar-engineer: fetched atarmf01-08 and HRLHLHDRMF03IMG from ED21-ED22U2 (same bytes in all; atarmf = SE 4.0 SP2-5.1). Read by eye: atarmf = the syntax of the DRMF specs (2.2U2 one-page chapter keeps POS, U915/U916 drop it); DRMF03IMG = VALUE OF LABEL [IS] literal, a 2.x-only family (2.3 has no U906) -> new spec + lists/old.tsv; diagrams.rs check now counts families ended before a partial version and requires an older list. PDF603IMG/625IMG same syntax as GUID-429DB6B2/A39F9673 (the A39F9673 note said the Japanese 2.1-2.3 do not draw it: corrected). progress 50
- 2026-12-25 06:50 grammar-engineer: asked the site for the page of every family not naming a version (224 pages for 2.1-2.2U2, 168 for 2.3-2.3U2): found GUID-A20DC585 (JVM PERFORM) in ED21-ED23U2, VC23U2, ED30 drawing GUID-F6C97724 with 4.0 bytes (ED23: picture 404) -> F6C97724 names 2.1-4.0 (before: removed; 3.0 coverage changes), ATTACH/DETACH pages in ED23 -> GUID-75666983/DB8D444E name 2.3; HRLHLHPDF60F exists in 2.1-2.3U2 (T0433 note corrected, before: holds); GUID-FF194F09 of ED22U2 draws C3B69CFA/D82F2E72 with other bytes = syntax of lrpdfb14-16 (noted). 76 files stored locally, rows in reference/README.md and SHA256SUMS. progress 75
- 2026-12-25 06:59 grammar-engineer: claims extended for what the work needed (no running task holds them): crates/cobaltite-parser/tests/diagrams/{lists/old.tsv,README.md}, docs/{,zh/,ja/}dialects/compatibility/README.md and compatibility-notes/diagrams.md zh/ja, own section in docs/{,zh/,ja/}evidence/micro-focus.md, own row in reference/README.md, lines appended to reference/SHA256SUMS.
- 2026-12-25 07:02 grammar-engineer: EC2 (ec2.sh t0434-mf21-22-diagrams, CARGO_INCREMENTAL=0, no release): first run 7 failures = the 6 DRMF03 sentences (LABEL is ACU/RM only; DIALECT"RM" refused, same reason as DRMF01/07 -> known: refused) + MF_COVERAGE 3.0 (now 587 diagrams, 4594 sentences; compat table row updated en/zh/ja). Overview regenerated and copied back (6 files changed, rest CRLF noise). Final: cargo check -p cobaltite-parser --tests 0 warnings; diagrams 10/10; rules manual_pages 3/3, docs_contents 3/3. target/tmp deleted. Counts: 2.1/2.2 549, 2.2U1 560, 2.2U2 566, 2.3 574, 2.3U1 576, 2.3U2 578 of 678; 1 ended before 2.3.
- 2026-12-25 07:03 grammar-engineer: commit 59dc19df4 (39 files). ec2.md line removed (others still in use, box left up). progress 100
- 2026-12-25 07:05 grammar-engineer: merged the T0433 review commit 62d9e88b6 as the PM note asked (727fd1785): conflict in HRLHLHPDF607IMG.ebnf kept the T0434 lines (the Japanese sites have HRLHLHPDF60F, which the review line denied); diagrams.md intro en/zh/ja now says 2.1 to 2.3U2 read. Rerun on EC2: diagrams 10/10, docs_contents 3/3, manual_pages 3/3; target/tmp deleted.

- 2026-12-25 07:11 reviewer: verdict PASS (review of 59dc19df4, 727fd1785). Checked: check() new `ended` branch only fires when every named version is before the partial version and needs an `older` list row; a family named before and after but not at v still fails; families truncated by mistake would also drop the pinned MF_COVERAGE counts of 3.0+, so no hole. Counts consistent: 549+129, 560+118, 566+112, 574+103+1, 576+101+1, 578+99+1 = 678; MF_COVERAGE 3.0 (587, 4594) = en/zh/ja table 585/587, 4495/4594 = overview (861 specs, old 350/350). DRMF03 known: refused rest on the DIALECT"RM" refusal like DRMF01/07. 76 SHA256SUMS lines all verify against the main checkout reference/ (gitignored, largest 34 KB), README row present. zh/ja in step, no CJK spacing faults in added prose, no CRLF-only churn (--ignore-cr-at-eol stat identical), trailers right; merge kept T0434 HRLHLHPDF607 lines with the site evidence. Non-blocking: (1) compat note 7 and the 2.1 row now say "manual ⁷" without saying that the ~20 pictures of the English 2.1 book (in its source column) were not read, nor that ED23 serves no GUID-F6C97724 picture (2.3 named by inference, image-missing row): add one line to note 7 en/zh/ja; (2) old.tsv versions column is not cross-checked with the spec versions (free text); (3) 2.2U2 has two pictures for DRMF06/07 (POS kept in atarmf, dropped in U915/U916): spec follows the pages, moot while DIALECT"RM" is refused.
- 2026-12-25 07:10 grammar-engineer: review follow-up (docs only, no EC2): note 7 of compatibility/README.md en/zh/ja gets one line: the ~20 pictures of the English 2.1 book were not read (the Japanese books are the source), and 2.3 of GUID-F6C97724 is named by inference (ED23 serves no picture). Commit 2637803fb.

## Result

Commits 59dc19df4 and merge 727fd1785 (T0433 review 62d9e88b6) on t0434-mf21-22-diagrams. Tests on EC2: parser check 0 warnings, diagrams 10/10, rules manual_pages 3/3, docs_contents 3/3. 2.1, 2.2, 2.2U1, 2.2U2 settled family by family (549/549/560/566 of 678); the differs rows of these versions are all noted. Besides: new family HRLHLHDRMF03IMG (2.1-2.2U2 only; check of diagrams.rs extended to families that ended), GUID-F6C97724 names 2.1-4.0 (touches 2.3-2.3U2 and 3.0: MF_COVERAGE 3.0 and the compat coverage row change), GUID-75666983/DB8D444E name 2.3. Not read: the English 2.1 book (enterprise-developer-2.1-en) has about 20 pictures with names the specs do not use, many not downloaded; the brief covers the Japanese books only. Details: Log 06:35-07:03.

## Notes for others

- 2026-12-25: from T0433 (tasks/T0433-mf23-diagrams.md Result): 2.3/2.3U1/2.3U2 have no missing family; the rest start later with before:. Expect the same pattern for 2.1-2.2U2; re-estimate before starting.
- 2026-12-25 06:28 pm: dispatched, branched from T0433 tip 186112238 (in review). Box is up now (approved round 06:18).
- 2026-12-25 06:33 pm: note: T0433 will add one docs commit on top of 186112238; merge it into this branch before committing.
- 2026-12-25 07:06 pm: 59dc19df4 727fd1785 verified (branch, clean, trailer); review dispatched.
- 2026-12-25 07:10 pm: review pass; note 7 one-line addition requested (EN 2.1 pictures not read; 2.3 F6C97724 by inference).
- 2026-12-25 07:11 pm: 2637803fb checked (note 7, 3 lines); ready-to-merge.
- 2026-12-25 07:19 pm: merged in batch 249 (main 76f821b9c), moved to done.
