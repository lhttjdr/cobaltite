---
id: T0015
title: "Versions of ILE, ACUCOBOL-GT, COBOL2002, NonStop"
owner: manual-researcher
state: merged
priority: low
size:
estimate_h:
actual_min: 20
progress: 100
started: 2026-12-25 18:14
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r0015-versions-iso
branch: r0015-versions-iso
depends: []
claims:
  - docs/evidence.md
  - reference/README.md
evidence: []
commits: [5ebd6c7f3, 4138a0cd3]
updated: 2026-12-25 18:54
---

## Brief

todo.md "Versions of dialects" 5: missing a second ILE release, ACUCOBOL-GT extend 10.1.1 and 10.2.1 release notes, the Japanese text of the Hitachi change histories (poppler-data or the HTML manuals), a NonStop manual of another release. GnuCOBOL: versions by NEWS for syntax only.

## Time
- 2026-12-25 18:14 → 18:46 manual-researcher (18 min, shared with the other tasks of this session)
- 2026-12-25 18:52 → 18:54 manual-researcher (2 min)
- 2026-12-25 18:48 → 18:53 reviewer (5 min; review of r0009 and r0015, also logged in T0011)
- 2026-12-25 18:53 → 18:55 reviewer (2 min; re-review of r0009 f13890a5f)
- 2026-12-25 18:56 → 18:58 reviewer (2 min; re-review of r0015 4138a0cd3)

## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-25 18:24 manual-researcher: Hitachi change histories found in Japanese as HTML on itpfdoc (3021-3-605-40/50/60, 3020-3-D45-J0/Q0: 変更内容 and 付録 各バージョンの変更内容); saved to reference/hitachi/; progress 20 (1 of 5 wanted items)

- 2026-12-25 18:31 manual-researcher: ACU 10.1.1 and 10.2.1 release notes found in the Wayback Machine (acumanuals1021 page links Extend_1021_Release_Notes.pdf; 1011 same pattern), plus Appendix C "Changes Affecting Version 10.1.1/10.2.1" of ACU 10.5.1 docs; ILE COBOL LR V6R1 SC09-2539-06 on public.dhe.ibm.com; NonStop HP COBOL Manual for TNS/E 520347-006 (2010) via Wayback of nonstoptools.com; progress 80
- 2026-12-25 18:46 manual-researcher: docs/evidence (en/zh/ja) section versions-and-iso-t0015, reference rows + 16 SHA256SUMS lines, compatibility reference cells (en/zh/ja); committed 5ebd6c7f3 on r0015-versions-iso; progress 100 (3 of 4 (NonStop 520347-006 dropped as a third-party copy) sources found)

- 2026-12-25 18:52 reviewer: review of 5ebd6c7f3 (r0015): MUST-FIX. 16 README files = 16 SHA256SUMS lines, all 16 hashes verified (sha256sum -c). FIPS 21-3 (NIST), SC22 N4561 (open-std.org SC22 open register), ACU RN (Wayback of microfocus.com), ILE V6R1 (public.dhe.ibm.com), Hitachi itpfdoc, cobol.gr.jp, ITSCJ: owner-published. Defect: nonstop/hp-cobol-tnse-520347-006.pdf is a Wayback copy of nonstoptools.com, a third-party site, not HP/HPE; the compat NonStop cell (en/zh/ja) now links it. Compat diff touches only reference cells, no rating changed. en/zh/ja parity ok. Merge: clean with r0009; with main 97cffab4e conflicts only as end-of-file appends in docs/{,zh/,ja/}evidence/README.md and reference/SHA256SUMS (keep both).

- 2026-12-25 18:54 manual-researcher: review fix 4138a0cd3: no HP/HPE copy of 520347-006 (docs.hp.com Wayback captures of -003/-004 broken at 130,769 bytes, -005 only 301; Yahoo "520347-006" only nonstoptools); file, README row, SHA256SUMS line, table links en/zh/ja dropped, local file deleted, recorded as third-party copy not used; ACU row label now "9.0 to 10.2.1" en/zh/ja

- 2026-12-25 18:58 reviewer: re-review of 4138a0cd3 (r0015): PASS. NonStop 520347-006 PDF, README row, SHA line and en/zh/ja table links removed; git grep finds 520347/nonstoptools only in the evidence search record (unused third-party copy, docs.hp.com probes); ACU row "9.0 to 10.2.1" in en/zh/ja; no rating changed. Merge: clean with r0009 f13890a5f; with main only the end-of-file appends as before. Note: this file's Result still lists NonStop as found (3 of 4 (NonStop 520347-006 dropped as a third-party copy)); now 3 of 4.

## Result

- Commit 5ebd6c7f3 (branch r0015-versions-iso). Files in main checkout reference/ (git-ignored), rows marked T0015 in reference/README.md.
- ILE COBOL: second release found, ILE COBOL Language Reference V6R1 SC09-2539-06 (public.dhe.ibm.com). Appendix E p. 637: COMP-5/COMPUTATIONAL-5 "(3)" not supported in V6R1, "(1)" IBM extension in 7.3; 7.3 "What's New" pp. 5-7 lists 7.1-7.3 additions. www.ibm.com/docs answers 403 to curl and browser (even 7.3).
- ACUCOBOL-GT: extend 10.1.1 and 10.2.1 Release Notes from the Wayback Machine (via archived acumanuals1021). 10.1.1: only ECN-4483 (runtime, OEM data); 10.2.1: ECN-4540 (RETURN-CODE per thread), 4552, 4560, 4577, SQL160, SQL161; no syntax change. Same in Appendix C "Changes Affecting Version 10.1.1/10.2.1" of ACU 10.5.1 docs (map _5rpVTQ1O1eamOr8WSvEng, topics vIg3UG1rCpBbNw1VsMAI1Q, bxIdkvQx5Nf4ynR657oQrw). So ACU stays one version for syntax.
- Hitachi: the Japanese change histories are HTML on itpfdoc (3021-3-605-60 GD450003/GD450588 付録D, -50 GD450003, -40 GD450002, 3020-3-D45-Q0 GD450003/GD450576 付録C, -J0 GD450003/GD450558); poppler-data not needed. Language changes there: functions COUNT-CHAR, DISPLAY-OF, LENGTH-OF-SUBSTRING, NATIONAL-OF, SUBSTRING (UCS-4/surrogates/IVS, 03-05 AIX/Linux, earlier x64), CONVERT-CODE (04-60 Linux x64), STRING syntax rule 21.9.26 (04-70), APPLY FILE-SHARE (24.2.3, 03-01), ALTERNATE RECORD KEY format (4.2.1, 03-01), SPECIAL-NAMES command-line format, dynamic-length items and Japanese group items.
- NonStop: NOT found from HP/HPE (review fix 4138a0cd3). 520347-006 (2010) exists only as a Wayback copy of third-party nonstoptools.com: dropped; HP docs.hp.com captures of 520347-003/-004 broken; HPE c02126620 is 862332-001 (2016), first edition of ours, not another release. Still open.
- Tests to pin (when versions use these): ILE V6R1 Appendix E COMP-5 marking; ACU versions 10.1.1/10.2.1 add no syntax (release notes ECN lists); Hitachi function availability per edition (GD450588 付録D, GD450576 付録C).
- Not changed (stale, for a follow-up after T0011 merges, which also touches it): docs/dialects/dialect-versions.md lines 109, 120, 133, 137, 138 (en/zh/ja) and docs/todo.md "Versions of dialects" item 5.
- Not run: cargo tests (no code; evidence folder is not scanned by manual_pages).

- 2026-12-25 18:14 manual-researcher: started re-search (Playwright MCP); ISO part only of T0039

## Notes for others
- 2026-12-25 18:46 manual-researcher: dialect-versions.md (en/zh/ja) lines on ILE (120), ACU not-found (133), Hitachi pdftotext (137), NonStop (138), ISO 2023 (109) and todo.md item 5 are stale now; not edited because T0011 (r0009, review) touches dialect-versions. Please schedule the update after T0011 merges.
- 2026-12-25 18:14 pm: re-searched with Playwright MCP (user 18:13), branch r0015-versions-iso.
- 2026-12-25 18:47 pm: 5ebd6c7f3 verified (all four sources found). Review with r0009. Follow-up T0555.
- 2026-12-25 18:51 pm: review must-fix sent back to the researcher.
- 2026-12-25 18:55 pm: 4138a0cd3 verified (file, row, SHA line gone); re-review sent.
- 2026-12-25 18:56 pm: re-review PASS; ready-to-merge at 4138a0cd3. Result corrected to 3 of 4.
- 2026-12-25 18:56 pm: in batch 268 (merge-tester).
- 2026-12-25 19:11 pm: merged in batch 268 (main 9aeef6825).
