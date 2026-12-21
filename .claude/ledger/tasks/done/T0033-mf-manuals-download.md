---
id: T0033
title: "Finish the old Micro Focus manuals download; search them for run-time rules"
owner: manual-researcher
state: merged
priority: high
size: M
estimate_h: 3
actual_min: 38
progress: 100
started: 2026-12-21 22:47
finished: 2026-12-21 23:35
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-mf-manuals
branch: mf-manuals
depends: []
claims:
  - reference/README.md
  - reference/SHA256SUMS
  - reference/micro-focus/** (new downloads)
  - tools/mf-manuals/**
  - docs/{,zh/,ja/}evidence.md: a section of your own for this search (T0054 adds another; the merge keeps both)
evidence:
  - Server Express 2.0.11 SP1 lrpdf6.htm (38-digit register)
  - Mainframe Express 3.0 lhpdf603, lhpdfc0c, lhclan; OCDS 4.1.40 lrpdf3, cyadir
commits: [43c77f33a, 84314e229, bc7df6b98, ff9429022]
updated: 2026-12-21 23:45
---

## Brief

todo.md "Syntax of Micro Focus" and "Execute more of COBOL": check what tools/mf-manuals jobs.sh still has to fetch (Net Express 5.0–6.0, Server Express 2.0.11–6.0, Mainframe Express 2.0–3.0, Object COBOL Developer Suite 4.1.40/4.2, ED 2.1 infocenter, SEE 6.0 UNIX); finish it, add reference/README.md lines, remake SHA256SUMS. Then search the new books for the unknown MF run-time rules (semantic-rules.md#run-time-rules, MF-run.toml header) and for the functions of levels 13–15; record what was found with pages.

### PM additions (2026-12-21 22:50)

The worktree koopa-rs-mf-manuals is an older one, fast-forwarded to main 2bd51970e. Drive C had 17 GB free at 2026-12-21 22:45 after a cleanup: check `df -h /c` before large downloads and stop at 5 GB free. Run-time rules found: write each conclusion with page IDs under Notes for others (the PM routes it to an implementation task); do not change semantics or MF-run.toml yourself. No EC2 needed. Done = tests naming the manual page ID; docs en/zh/ja; compatibility.md rows if support changes; `cargo check --locked --tests` shows no new warnings for the crates touched; committed with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never commit red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 22:47 → 23:20 manual-researcher (33 min)
- 2026-12-21 23:21 → 23:25 manual-researcher (4 min)
- 2026-12-21 23:34 → 23:35 manual-researcher (1 min)
- 2026-12-21 23:26 → 23:34 reviewer (8 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-21 22:50 pm: estimated and dispatched (see PM additions)
- 2026-12-21 22:47 manual-researcher: started; C: 17 GB free

- 2026-12-21 23:05 manual-researcher: download state measured against tools/mf-manuals/cdx.txt (all 23 book jobs) and the two dl.js lists: everything listed is on disk except 22 files (16 pictures of Object COBOL 4.1, lhpdf60t of NE 5.0 and SE 4.0 SP2/5.0, lhdebu01/06 and lhpdf60t of MX 3.0). The temp work folder with the old gone/ lists was cleared, so these were retried (MF_TRIES=2): OC 4.1 and NE 5.0 answered 404/gone. progress 30 (brief steps: download, README, SHA256SUMS, search)
- 2026-12-21 23:05 manual-researcher: reference/SHA256SUMS: 937 lines have lost their folder (`*<id>.html`, Rocket topic ids), 4402 files on disk are not listed (2903 of SE 4.0 SP2, 760 SE 2.0, 419 NE 5.0, 74 SEE 6.0 UNIX, …). To remake from disk after the retry.
- 2026-12-21 23:05 manual-researcher: searched the books not in the MF-run.toml header (MX 2.5 SP1, MX 3.0, SE 2.0.11 SP1, OCDS 4.1.40/4.2, SE 4.0 SP1 en, ED 2.1 en, SEE 6.0 UNIX, NE 5.0 WS3, NE 5.1 WS1, NE 6.0, SE 4.0, SE 6.0) for sort.sort-return, declaratives, DISPLAY signs, floating point, division by zero, line sequential, recursion: same texts as already cited, nothing new. One version difference: SE 2.0.11 SP1 lrpdf6 says ARITHMETIC"MF" uses a register of 38 digits; all 24 other copies say 40. progress 60

- 2026-12-21 23:18 manual-researcher: retry done: MX 3.0 lhdebu01.htm and lhdebu06.htm fetched (Debug Module); the other 20 are 404/gone. README row of MX 3.0 updated.
- 2026-12-21 23:19 manual-researcher: SHA256SUMS remade from all of reference/ (75208 lines, every line ./path; 9.6 MB, was 9.2 MB); README checksum paragraph updated; evidence.md section mf-old-manuals-download in en/zh/ja; tools/mf-manuals/README.md notes the end.
- 2026-12-21 23:20 manual-researcher: committed 43c77f33a on mf-manuals. No code changed, so no cargo run; compatibility docs not touched, so manual_pages not needed. progress 100 (all four brief steps).
- 2026-12-21 23:21 manual-researcher: PM follow-ups; claims extended to docs/{,zh/,ja/}todo.md (download paragraph and one sentence of "Execute more of COBOL"), docs/{,zh/,ja/}semantic-rules.md (manuals searched), the header comment of MF-run.toml, reference/ibm/**
- 2026-12-21 23:25 manual-researcher: follow-ups committed. 84314e229: semantic-rules.md en/zh/ja manuals-searched list + ARITHMETIC"MF" 38 vs 40 fact under arithmetic = "40-digits"; MF-run.toml header comment only; todo.md download paragraphs (935-952) and the sentence in Execute more of COBOL removed, pointer to evidence.md#mf-old-manuals-download added. bc7df6b98: reference/ibm/cics-ts-5.{2,3}-{application-programming-reference,application-programming-guide,intercommunication-guide}-sc34-*.pdf (six PDFs, sizes match publibfp.dhe.ibm.com/epubs/pdf/dfh*.pdf); api-reference_pdf.pdf and dfhp4h01.pdf were HTML error pages, pdf/dfhp4h00.pdf a duplicate: skipped. compatibility.md line 470 already names CICS TS 5.2 and 5.3, so unchanged. No cargo run (comment-only TOML change).

- 2026-12-21 23:33 reviewer: verdict PASS (no confirmed bugs; 3 wording nits under Notes for others).
- 2026-12-21 23:35 manual-researcher: review nits fixed in ff9429022: evidence.md en/zh/ja book list (no SE 6.0, NE 6.0, SEE 6.0 UNIX; ED 2.1 = rest after HRLHLHPDF401), ja section in です/ます, README checksum time 23:25, README hash refreshed in SHA256SUMS.

- 2026-12-21 23:35 pm: review passed; nits fixed in ff9429022, checked; ready-to-merge.

- 2026-12-21 23:38 pm: in batch 187 (merge-tester)

- 2026-12-21 23:45 pm: merged in batch 187, main 4887141e7 pushed

## Result

Commit 43c77f33a (mf-manuals): docs/{,zh/,ja/}evidence.md section `mf-old-manuals-download`; reference/README.md (MX 3.0 row, checksum paragraph); reference/SHA256SUMS remade; tools/mf-manuals/README.md.

- Download: finished. Everything cdx.txt and list-ed21/list-see60ux list is on disk but 20 files the Wayback Machine does not have (16 pictures of OC 4.1, lhpdf60t of NE 5.0, SE 4.0 SP2, SE 5.0, MX 3.0). The README rows for these folders already existed.
- Run-time rules: the books not yet named in the MF-run.toml header (MX 2.5 SP1/3.0, SE 2.0.11 SP1, 4.0, 6.0, OCDS 4.1.40/4.2, SE 4.0 SP1 en, ED 2.1 en, SEE 6.0 UNIX, NE 5.0 WS3, 5.1 WS1, 6.0) give nothing new for sort.sort-return, files.declaratives-after-close, files.first-declarative, display-numbers, floating point, division-by-zero, line-sequential, recursion. No book of levels 13 to 15 came, so the function list stays open.
- Tests: none (no rule or code changed).
- Follow-ups 84314e229 (docs, MF-run.toml comment) and bc7df6b98 (six CICS TS 5.2/5.3 PDFs in reference/ibm with README rows and SHA256SUMS lines).

## Notes for others

- pm 2026-12-21 23:25: when done, also save the CICS TS 5.3 PDFs used by T0054 (SC34-7402-00, SC34-7401-00, SC34-7415-00; now only in a scratchpad) into reference/ibm with README and SHA256SUMS lines — the PM will ask you or create a task; do not start before your own work is committed.
- manual-researcher 2026-12-21 23:20 → PM: own work committed (43c77f33a). Not started on the CICS TS 5.3 PDFs: reference/ibm is outside my claims and the note says you will ask or create a task. Note: they have to come from T0054's scratchpad path, which I do not know.
- manual-researcher → PM (docs outside my claims): docs/todo.md lines ~936-945 (download "still going on") and the sentence in "Execute more of COBOL" that the download still brings books to search are done: replace with a pointer to docs/evidence.md#mf-old-manuals-download (en/zh/ja). The MF-run.toml header ("Mainframe Express is not here") and the "manuals searched" list in semantic-rules.md#run-time-rules (en/zh/ja) can add the books named in that section.
- manual-researcher → whoever does MF before 3.0 / per-version ARITHMETIC: Server Express 2.0.11 SP1 lrpdf6.htm: ARITHMETIC"MF" "evaluates each intermediate result using an internal floating-point register of 38 decimal digits"; the 24 other copies (NE 4.0 to 5.1 WP1, SE 2.2 SP1 to 5.1 WP2, MX 3.0, ED 2.1 HRLHLPDF603S005, VC 11.0/12.0) say 40. No MF-run.toml change proposed.
- manual-researcher → PM: .claude/rules/git-and-merging.md says SHA256SUMS is about 3.9 MB; it was 9.2 MB in main and is 9.6 MB now.
- reviewer 2026-12-21 23:33 → PM (review of 43c77f33a, 84314e229, bc7df6b98; no confirmed bugs):
  - Checked OK: SHA256SUMS paths = the files under the main checkout's reference/ exactly (75214 each, no extras either way, no duplicates, no path outside reference/; the worktree holds only tracked files); 32 sampled hashes OK incl. the six CICS TS PDFs, lhdebu01/06, SE 2.0.11 SP1 lrpdf6; every old entry keeps its hash except README.md and two sources.tsv; all 937 folderless hashes reappear with a folder. README rows: MX 3.0 updated, four rows for the six PDFs. MF-run.toml: comment lines only, no page IDs added. 38/40: quote exact; whole-reference grep gives 1×38 and 24×40, files as listed. todo.md (en only; no zh/ja todo exists): only the download paragraph and the one stale sentence removed. CJK spacing scan clean; anchors resolve. Trailers present. No secrets; only big tracked file is SHA256SUMS (9.6 MB).
  - Nit 1 (en/zh/ja evidence.md, mf-old-manuals-download, "books searched, which the header of MF-run.toml did not name yet"): Server Express 6.0, Net Express 6.0 and Studio Enterprise Edition 6.0 for UNIX are already named in that header ("Net Express 5.1 and 6.0, Server Express 5.1 and 6.0, … Studio Enterprise Edition 6.0 for UNIX were searched too"); Enterprise Developer 2.1 is named partly (up to HRLHLHPDF401). Wording, not a fact about the manuals.
  - Nit 2 (reference/README.md checksum paragraph): says "as of 2026-12-21 23:15", but bc7df6b98 (23:25) added the six CICS lines; the time could be moved.
  - Nit 3 (docs/ja/evidence.md new section): plain style (だ/である); the rest of the file is mostly です/ます.
  - For PM: .claude/rules/git-and-merging.md still says SHA256SUMS is about 3.9 MB; it is 9.6 MB now (the researcher noted it too).
