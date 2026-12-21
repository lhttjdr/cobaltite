---
id: T0106
title: "reference/: README rows and SHA256SUMS lines for the PDFs saved by this round's research tasks"
owner: manual-researcher
state: merged
priority: high
size: S
estimate_h: 0.5
actual_min: 19
progress: 100
started: 2026-12-22 01:04
finished: 2026-12-22 01:29
worktree: ../koopa-rs-t0106-reference-registration
branch: t0106-reference-registration
depends: []
claims: [reference/README.md, reference/SHA256SUMS, docs/{,zh/,ja/}compatibility.md (IBM rows, OS/VS paragraph)]
  - reference/README.md
  - reference/SHA256SUMS
evidence: []
commits: [e72e4749a, aca4afd0d, bd721d119]
updated: 2026-12-22 01:30
---

## Brief

Research tasks save manuals into the main checkout's reference/ (git-ignored) but may not touch README.md/SHA256SUMS while others do. After batch 188 is pushed, on a branch from main: add README rows and SHA256SUMS lines (sorted, same format) for every file listed under "Notes for others" of T0066 (reference/hitachi/3000-3-d55-a0.pdf, 3000-3-d70-50.pdf; hashes and URLs there), and of T0063 (reference/micro-focus: visual-cobol-11.0-ja 7 pages, visual-cobol-12.0-en 26, enterprise-developer-12.0-en 236, new folder vcedmessages-12.0-en; each folder has a sources.tsv), T0069 if any. T0070 registered its own 13 pages in its branch. Verify each hash against the file; recompute the line of reference/micro-focus/visual-cobol-12.0-en/sources.tsv (extended by T0063 after T0070 hashed it). T0071/T0072 (other session) register their own files; T0104 later. One commit, trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No EC2. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-22 01:04 → 2026-12-22 01:14 manual-researcher (10 min)
- 2026-12-22 01:15 → 2026-12-22 01:22 manual-researcher (7 min)
- 2026-12-22 01:28 → 2026-12-22 01:29 manual-researcher (2 min)
- 2026-12-22 01:23 → 2026-12-22 01:27 reviewer (4 min)

## Log

- 2026-12-22 00:04 pm: created; waits for batch 188 and the end of T0063/T0069/T0070

- 2026-12-22 00:51 pm: also register the reference pages fetched by T0063 (see tasks/T0063-openesql-odbc.md)

- 2026-12-22 01:03 pm: dispatched; worktree from main 86b95394a. Also register T0107's 12 files in reference/ibm (tasks/done/T0107-*.md Notes) and T0071's 22 ED 11.0 ja pages in reference/micro-focus/enterprise-developer-11.0-ja/ (tasks/done/T0071-*.md). T0104 waits for this.

- 2026-12-22 01:04 manual-researcher: started; reading notes of T0066, T0063, T0107, T0071

- 2026-12-22 01:11 manual-researcher: 389 unregistered files found (find vs SHA256SUMS): hitachi 2, ibm 12, ED 11.0 ja 22, VC 11.0 ja 7, VC 12.0 en 38 (26 pages + 12 toc tsv), ED 12.0 en 240 (236 + 4 toc tsv), vcedmessages 68; given hashes of T0066 (2) and T0107 (12) all match; 3 stale sources.tsv lines (VC 11.0 ja, VC 12.0 en, ED 12.0 en) recomputed; self line ./README.md was stale since ff9429022, recomputed; README rows added (5 MF, 10 IBM, 2 Hitachi) and IBM not-found sentence updated. progress 80 (by steps: find, hash, rows, verify, commit)

- 2026-12-22 01:14 manual-researcher: all 75616 file lines verified with sha256sum -c (0 failures), README self line checked; no file under reference/ left unlisted; committed e72e4749a on t0106-reference-registration. progress 100

- 2026-12-22 01:15 pm: e72e4749a verified. Sent back: compatibility.md IBM reference cells, OS/VS paragraph, new rows (manual numbers, no page IDs)

- 2026-12-22 01:15 pm: claims extended to docs/{,zh/,ja/}compatibility.md (IBM rows, OS/VS paragraph); manual-researcher resumed

- 2026-12-22 01:22 manual-researcher: compatibility.md en/zh/ja: row 3.x/4.1 Reference ✘→◐ (LRs 3.2 SC27-1408-01, 3.4 SC27-1408-03, 4.1 SC23-8528-00; none of 3.1/3.3); row OS/VS COBOL Reference ✘→◐ (GC26-3857-3); new row COBOL for OS/390 & VM 2.2 / VSE/ESA 1.1 (◐ ◐ ◐, Reference ✔: whole LRs and guides). ARITHMETIC"OSVS" paragraph: GC26-3857-3 Appendix D "Intermediate Results" pp. 419-421 with Figure 105 (30 digits at most) states the rules, and HRLHLPDF603S005 (already cited) points to "appendices of the IBM VS COBOL for OS/VS manual"; sentence now says the refusal stays only because nothing implements them; the old quote "the rules differ slightly ..." was not verbatim, replaced by the page text. No new page IDs. Commit aca4afd0d. manual_pages not run (no EC2; no new IDs)

- 2026-12-22 01:23 pm: aca4afd0d verified; sent to review. ARITHMETIC"OSVS" follow-up → T0128
- 2026-12-22 01:26 reviewer: verdict PASS, no confirmed bugs. SHA256SUMS: C-sorted by hash, no duplicate paths, every line `<64 hex> *./path`; the 392 added file lines verified with sha256sum -c against the main checkout (0 failures); ./README.md line = hash of the branch README; find vs list: 0 unlisted, 0 listed-but-missing. README rows: 5 MF (ED 11.0 ja 22, VC 11.0 ja 7, VC 12.0 en 26+12, ED 12.0 en 236+4, vcedmessages 68), 10 IBM (9 PDFs + 1 support row of 3), 2 Hitachi: counts match. compatibility.md: 3.x/4.1 ◐ and OS/VS ◐ honest (3.1/3.3 and VS COBOL II missing); new OS/390 & VM 2.2 / VSE/ESA 1.1 Reference ✔ fits the column definition (whole LRs + guides of both). HRLHLPDF603S005 quote verbatim (ED 2.1 en page); GC26-3857-3 App. D pp. 419-421, Figure 105 on p. 421, 30-digit cap confirmed in the text layer; cyadir quote "Truncate ..." verbatim (OC 4.1, SX 1.0-2.2 SP1). zh/ja agree with en, CJK spacing right. Doubts, not blocking: (1) no cargo test pins any row's Reference cell (manuals git-ignored; README + SHA256SUMS are the only pin), so the new ✔ is pinned like the existing ones, not by a test; (2) the English quote is from ED 2.1 en while the paragraph cites Visual COBOL 8.0 (only the Japanese 8.0 page is here); (3) README not-found sentence "3.x other than 3.2 and 3.4, 5.1 and 6.5" reads ambiguously; (4) for T0128: the same page also points to the COBOL for OS/390 & VM V2R2 Programming Guide, now present (igypg205)

- 2026-12-22 01:27 pm: review passed; doubts 2-3 (citation of the quote, README sentence) sent back; doubt 1 accepted (Reference cells are pinned by README+SHA256SUMS like the others); doubt 4 → T0128

- 2026-12-22 01:29 manual-researcher: pm fixes: compatibility.md en/zh/ja cites HRLHLPDF603S005 of Enterprise Developer 2.1 (English, quoted) and of Visual COBOL 8.0 (Japanese), HRCDRHCDIR1A of VC 8.0 ja; reference/README.md not-found sentence now 'Enterprise COBOL 3.1, 3.3, 5.1 and 6.5 (3.2, 3.4 and 4.1 are here)', ./README.md SHA256SUMS line recomputed and checked. Commit bd721d119

- 2026-12-22 01:30 pm: fixes bd721d119 checked; ready-to-merge (batch 190)

## Result

Commits e72e4749a, aca4afd0d, bd721d119 (branch t0106-reference-registration): reference/README.md +17 rows (5 Micro Focus, 10 IBM, 2 Hitachi) and the IBM not-found sentence; reference/SHA256SUMS +392 lines, 4 recomputed (sources.tsv of VC 11.0 ja, VC 12.0 en, ED 12.0 en; ./README.md, stale since ff9429022). 389 files registered: hitachi 2, ibm 12 (T0066, T0107 hashes matched as given), ED 11.0 ja 22 (T0071), VC 11.0 ja 7, VC 12.0 en 38, ED 12.0 en 240, vcedmessages-12.0-en 68 (T0063). T0069, T0072: no files. Verification: sha256sum -c over all 75616 file lines, 0 failures; find vs SHA256SUMS, nothing unlisted. aca4afd0d: compatibility.md (en/zh/ja) IBM rows 3.x/4.1 and OS/VS ◐, new row OS/390 & VM 2.2 / VSE/ESA 1.1, ARITHMETIC"OSVS" sentence corrected (rules in GC26-3857-3 App. D; still refused, not implemented). Open: options.rs refusal message (Notes for others).

## Notes for others
- PM: compatibility.md rows done in aca4afd0d (claims extended).
- PM: T0069 saved no files; T0072 none listed.
- PM (not my claims): crates/cobaltite-rules/src/options.rs:2558-2562, the comment and the refusal message of ARITHMETIC"OSVS" ("are not in the manuals here") are now untrue: GC26-3857-3 Appendix D (pp. 419-421, Figure 105) gives the rules that HRLHLPDF603S005 points to. Follow-up: implement ARITHMETIC"OSVS" like "VSC2" (with the same 18-digit and floating-point refusals of HRLHLPDF603S005), or at least reword the message to "not implemented"; Figure 105 must be read from the page image (OCR garbled).

- 2026-12-22 02:45 pm: merged in batch 190 (main ef4ee06f5).
