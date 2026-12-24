---
id: T0386
title: "Audit: every Japanese MF edition on amc.rocketsoftware.co.jp/support/manuals.asp against reference/ and against what the diagrams, directives and rules cite"
owner: manual-researcher
priority: high
size: M
estimate_h: 2.0
actual_min: 36
progress: 100
state: merged
started: 2026-12-24 23:09
updated: 2026-12-24 23:45
finished: 2026-12-24 23:45
commits: [f7cdffc7c]
worktree: ../koopa-rs-t0386-mf-ja-coverage
branch: t0386-mf-ja-coverage (reference/ and a report file under tools/ or crates/cobaltite-parser/tests/diagrams only; no docs/** until T0343 merges)
depends: []
claims: reference/micro-focus/*-ja (new downloads), crates/cobaltite-parser/tests/diagrams/*.tsv (new report only)
---

## Brief

The user asks for every Japanese edition of the manuals to be checked, and for the syntax diagrams and the rest to be verified against them. The index https://www.amc.rocketsoftware.co.jp/support/manuals.asp lists VC and ED 2.2J, 2.2J U1/U2, 2.3J, 2.3J U1/U2, 3.0J, 4.0J and 5.0–11.0 (Eclipse, VS2017/2019/2022).

What exists:
- reference/micro-focus/{visual-cobol,enterprise-developer}-*-ja: partial copies. For example, ED 2.3-ja has 492 HRLHLH pages and 3.0-ja has 898.
- The MF syntax diagram specs in crates/cobaltite-parser/tests/diagrams/mf (860 files; see its README) carry `versions:` from 2.1 to 12.0. Most say 2.1-12.0.

Goal: say exactly what has NOT been checked, edition by edition, so the PM can split the follow-up work:
1. For each edition on the index (including the Updates: 2.2 U1/U2, 2.3 U1/U2, and the per-IDE books of 5.0+ where they differ), compare its Language Reference and directive pages (HRLHLH*, HRCDRH*, and the DBCS/NCHAR chapter) with what reference/ holds. Download what is missing (README row + SHA256SUMS line).
2. For the syntax diagrams: list every image whose bytes differ between editions and which no spec covers for that edition. A spec's `versions:` claims an edition, so check that the image of that edition is the same, or is covered by an @version file. Use mf-12.0-differs.tsv as the model; write the result as crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv (image, edition, page, kind, difference).
3. For the directives (crates/cobaltite-rules/rules/MF*.toml and the directive tables), list the directive pages whose text differs between editions. A size or hash difference is enough as a first pass; give the list.
Do NOT edit docs/** (T0343 is splitting the docs). Never run or compare with a vendor compiler. T0385 covers the NCHAR text questions; do not repeat them.
Done:
- the downloads are committed;
- the differs TSV is committed;
- the task Result has a table per edition (pages on index / held / downloaded now / image differences / directive differences) and a proposed split of the follow-up work.

## Time
- 2026-12-24 23:09 → 23:45 manual-researcher (36 min)

## Log

- 2026-12-24 pm: created from the user's request ("其他版本的日文手册也都查一遍，语法图等等都要核对的"); dispatched.
- 2026-12-24 23:09 manual-researcher: started; worktree ../koopa-rs-t0386-mf-ja-coverage created from main 627dbd7c4.
- 2026-12-24 23:19 manual-researcher: index enumerated: 75 site/IDE books (ED21..ED23U1 html[/html2], ED23U2/VC23U2..ED40/VC40 Eclipse+VS2012-2017, 5.0-11.0 per IDE mf-toc). LR root GUID-D84DDFBC (2.3U1+), directive pages HRCDRH*. VS page lists equal Eclipse from 3.0 on. Fetched (main checkout reference/, ignored): ED 2.3U1, ED 2.3U2, VC 2.3U2 LR+directives+links (about 1480 files each, new folders); directive book (337-344 pages) into every held 2.1-11.0 folder. progress 35 (enumeration+primary downloads of 5 steps)
- 2026-12-24 23:39 manual-researcher: diagram claims checked (node script, scratchpad): 13895 claims of 860 specs, 13556 hold; 2.3 U1/U2 1713 carried claims, 1618 hold; 434 rows -> crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv. Directive pages: 351 pages x 26 editions hashed; text changes per step counted -> tools/mf-manuals/ja-editions-directives.tsv. VS books (newest VS of each edition) compared with Eclipse: 30-ish LR and about 76 directive pages differ per edition (.NET/ILGEN text where Eclipse has JVM); stored in <product>-<v>-<ide>-ja. progress 75 (downloads, two reports done; README/SHA256SUMS, commit, Result left)
- 2026-12-24 23:45 manual-researcher: committed f7cdffc7c (README 5 rows, SHA256SUMS, mf-ja-editions-differs.tsv, tools/mf-manuals/ja-editions-directives.tsv); Result written; state review. progress 100 (all three goals of the brief done).

## Result

Commit f7cdffc7c on t0386-mf-ja-coverage: reference/README.md (5 rows), reference/SHA256SUMS (+18 600 lines, 22 sources.tsv lines updated), `crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv` (434 rows), `tools/mf-manuals/ja-editions-directives.tsv` (351 pages; under tools/ as the branch note allows, it is not a diagram report). Copies are in the main checkout's reference/micro-focus (ignored). The scripts, page lists and the index are in reference/micro-focus/other-books/t0386/. No docs, no code, no tests changed. Nothing was run on EC2.

Index (manuals.asp, 2026-12-24): VC/ED 2.1, 2.2, 2.2U1, 2.2U2, 2.3 and 2.3U1 share one `html/` folder per manual (2.3 and 2.3U1 also have `html2/`, the VS book). From 2.3U2 on each manual has a folder per IDE (2.3U2: Eclipse, VS2012/13/15; 3.0: plus VS2017; 4.0: VS2013/15/17; 5.0-7.0: VS2017/19; 8.0: VS2017/19/22; 9.0-11.0: VS2022). LR root GUID-D84DDFBC (2.3U1 on) or HRLHLHPREF; directives = the `HRCDRH*` pages of the contents.

| Edition | LR pages on index | directive pages on index | files held before | downloaded now | picture claims not holding (all / not noted) | directive pages changed from the previous edition (tokens / wording only) |
|---|---|---|---|---|---|---|
| ED 2.1 | (toc.tsv) 418 | 341 | 1656 | 502 | 29 / 4 | - |
| ED 2.2 | (toc.tsv) 418 | 344 | 1584 | 515 | 32 / 4 | 6 / 8 |
| ED/VC 2.2U1 | (toc.tsv) 410 | 344 | 1618 | 515 | 32 / 4 | 21 / 2 |
| ED/VC 2.2U2 | (toc.tsv) 433 | 342 | 1727 | 509 | 29 / 5 | 39 / 4 |
| ED 2.3 | (toc.tsv) 433 | 344 | 1752 | 504 | 19 / 4 | 33 / 1 |
| ED/VC 2.3U1 (new) | 456 | 344 | 0 | 1794 | 23 / 23 (2.3 claims carried) | 81 / 250 |
| ED 2.3U2 (new) | 457 | 344 | 0 | 1794 | 36 / 36 (2.3 claims carried) | 62 / 42 |
| VC 2.3U2 (new) | 464 | 342 | 0 | 1802 | 36 / 36 (2.3 claims carried) | VC vs ED: 15 differ |
| ED 3.0 | 888 | 343 | 1894 | 452 | 9 / 5 | 25 / 44 |
| VC 3.0 | 888 | 341 | 2075 | 414 | 13 / 3 | VC vs ED: 34 differ |
| ED 4.0 | 890 | 343 | 1825 | 520 | 20 / 9 | 27 / 4 |
| VC 4.0 | 890 | 339 | 2093 | 393 | 20 / 9 | VC vs ED: 29 differ |
| ED 5.0 | 908 | 341 | 1936 | 484 | 17 / 8 | 201 / 133 |
| VC 5.0 | 908 | 337 | 2228 | 346 | 15 / 6 | VC vs ED: 61 differ |
| ED 6.0 | 920 | 341 | 1988 | 464 | 9 / 0 | 55 / 71 |
| VC 6.0 | 920 | 337 | 2246 | 335 | 9 / 0 | VC vs ED: 27 differ |
| ED 7.0 | 924 | 341 | 2008 | 464 | 9 / 0 | 6 / 6 |
| VC 7.0 | 924 | 337 | 2172 | 336 | 9 / 0 | VC vs ED: 29 differ |
| ED 8.0 | 936 | 341 | 2059 | 464 | 0 / 0 | 7 / 1 |
| VC 8.0 | 936 | 337 | 2683 | 257 | 0 / 0 | VC vs ED: 29 differ |
| ED 9.0 | 951 | 341 | 2098 | 458 | 2 / 1 | 7 / 8 |
| VC 9.0 | 951 | 337 | 2225 | 454 | 2 / 1 | VC vs ED: 29 differ |
| ED 10.0 | 936 | 341 | 2060 | 464 | 4 / 0 | 10 / 8 |
| VC 10.0 | 936 | 337 | 2191 | 460 | 4 / 0 | VC vs ED: 28 differ |
| ED 11.0 | 936 | 341 | 3185 | 461 | 28 / 0 (english-only) | 2 / 0 |
| VC 11.0 | 936 | 337 | 3122 | 0 | 28 / 0 (english-only) | VC vs ED: 28 differ |

Visual Studio books (newest IDE of each edition, LR + directive pages fetched and compared with Eclipse): the page lists are the same as Eclipse from 2.3U2 on; 4 (2.3 html2) to 122 (9.0) pages differ in text per edition, mostly ILGEN/.NET where Eclipse says JVMGEN/JVM (for example HRLHLHARES01U005, HRCDRHCDIR0H). Their pictures have the Eclipse bytes, except that the VS pages of ED 3.0 (9) and 4.0 (5) draw HRLHLHPDF306IMG, 901, 902, C19, C20 and others where the Eclipse pages draw lrpdf…. The differing pages are in `<product>-<v>-<ide>-ja`.

Key findings
- Diagrams: 13895 claims (860 specs), 13556 hold; 277 2.x claims rest on an lrpdf picture that a comment names. Not noted and not English, outside 2.3U1/U2: XMLS01/02/09/13 unshown in 2.1-2.3 (the 2.x pages do not show them); GUID-09861D8F bytes in 2.2U2; in 3.0-5.0 HRLHLHPDF325IMG (page shows lrpdf325), HRLHLHPDFB06-B10 (page shows lrpdfb17, which is 404 in 5.0), lrpdfc48, HRLHLHPDF901/902 (4.0), GUID-6503CD8F@3.0-5.0 and GUID-49AC93D0@3.0-5.0 missing in 5.0; GIF-vs-PNG not comparable for HRLHLHPDF206/208/209/210/301 in 4.0-5.0; GUID-0B8BD1F7 unshown in 9.0.
- 2.3 Update 1/2 (not versions of the book; production is COBOL Server 2.3J): of the 2.3 claims, GUID-5654E958, GUID-63DF25DD and HRLHLHPDF605IMG have other bytes in 2.3U1 and 2.3U2; HRLHLHPDFC05/06/07/25/46/47 and GUID-56C6A560 are missing in 2.3U2 (the SERVICE/JVM chapter redrawn); 20 (U1) and 52 (U2) more are served but not shown.
- English-only (51): specs whose 9.0/10.0/11.0 claim rests on English pages; the Japanese edition does not show the picture.
- Directives: 346 of 351 pages changed somewhere between 2.1 and 11.0; 299 are cited by code. The big steps are 2.3→2.3U1 (retranslation, 81 with word changes), 4.0→5.0 (201) and 5.0→6.0 (55). Example: NCHAR (HRCDRHCDIR4J) changes only in case of X"20" (4.0→5.0); SPZERO gains SIGN-FIXUP and HOST-NUM* text in 4.0.

Not checked
- VS books other than the newest per edition (VS2012/13/15 of 2.3U2-4.0, VS2017 of 5.0-8.0, VS2019 of 8.0): page lists equal Eclipse, bytes not compared.
- Books other than the LR and the directives, except the pages that specs cite (JVM reference, OpenESQL, windowing syntax were fetched only for those pages).
- The NE/SE entries of the index (SE 2.0, SE40SP2, NE40, NE PDFs, NE51 CHM): outside the VC/ED scope; T0385 searched them for NCHAR.
- The directive differences are a hash/word-set first pass; none was read.

Proposed split of the follow-up
1. (M, high) 2.3 Update 1/2 as versions: decide whether `2.3U1`/`2.3U2` join VERSIONS of tests/diagrams.rs (production 2.3J: which update?), then settle the 23 + 36 + 36 rows of mf-ja-editions-differs.tsv for them (@version files for the SERVICE/JVM pictures and GUID-5654E958, GUID-63DF25DD, HRLHLHPDF605IMG).
2. (S-M) 3.0-5.0 claims not holding (about 45 rows, list above): `image:` lines or @3.0-5.0 files for lrpdf325, lrpdfb17, lrpdfc48, 901/902; read the GIF/PNG pairs.
3. (S) 2.x rows: XMLS01/02/09/13 (the 2.x pages do not show them; what do they draw?), GUID-09861D8F in 2.2U2; review the 18 "bytes (noted)" and 111 "unshown (noted)" notes.
4. (S) 51 english-only rows: mark the Japanese editions as lacking, or move the claim to an English note.
5. (L, split by letter range) directive text: read the token changes of the 299 cited pages (ja-editions-directives.tsv), first the 22 pages that MF.toml and MF-run.toml cite and every page whose 2.3 or 2.3U2 text differs from 11.0 in words; record for each value the editions it holds for.
6. (S) VS books: decide whether the .NET text matters (Cobaltite targets native/UNIX); if so, compare the remaining VS variants by bytes.
7. (S, PM after T0343) docs: evidence.md search record (this index and its layouts), dialect-versions.md and compatibility.md rows for 2.3U1/U2 and the VS books (en/zh/ja).

## Notes for others
- PM: the directive report is at tools/mf-manuals/ja-editions-directives.tsv (the branch note allows tools/; claims named only diagrams/*.tsv). docs (evidence.md, dialect-versions.md, compatibility.md) not touched, to be routed after T0343. T0385 commit 9005e1ca7 also appends SHA256SUMS lines (visual-cobol-2.3-ja only): a merge of both tips may need the appended tails joined.
- 2026-12-24 23:47 pm: f7cdffc7c verified (research/reference only); tools/ path OK; ready-to-merge in batch 239 (SHA256SUMS tail joins with T0385). 2.3U1/2.3U2 become diagram versions (T0392). Follow-ups T0392-T0397; docs item added to T0388.
- 2026-12-24 23:49 pm: batch 239 dispatched to merge-tester.
- 2026-12-25 00:07 pm: merged in batch 239 (main 6fed997bb, pushed).
