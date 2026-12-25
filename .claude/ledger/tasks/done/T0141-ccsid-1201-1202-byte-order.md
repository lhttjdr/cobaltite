---
id: T0141
title: CCSID 1201 and 1202 byte order (CICS container conversion, 1200 family)
owner: manual-researcher
priority: 2
size: S
estimate_h: 0.2
actual_min: 14
progress: 100
started: 2026-12-22 02:46
finished: 2026-12-22 02:57
state: merged
worktree: ../koopa-rs-t0141-ccsid-1201
branch: t0141-ccsid-1201
depends: []
claims: [docs/{,zh/,ja/}evidence.md #cics-container-conversion (1200 family only)]
evidence: [CICS Intercommunication Guide 5.3 ch. 35 dfht8kn, T0061 82696b083 search record in evidence.md#cics-container-conversion]
commits: [f6666b8c5, 715707e8d]
updated: 2026-12-22 03:10
---
## Brief

T0061 left the 1200/1201/1202 transforms refused: CICS pages say 1200 is big-endian unless a BOM says otherwise, but no page found gives the byte order of 1201 and 1202. Find an IBM source: CDRA (SC09-2190), z/OS Unicode Services User's Guide (SA38-0680), IBM Globalization CCSID pages, CICS TS docs in other languages, Wayback (was offline 2026-12-22, retry). Already searched: see T0061's record in evidence.md#cics-container-conversion (branch t0061-cics-container-conv). Done: conclusion with page IDs in evidence.md en/zh/ja, files saved to reference/ibm (listed in Notes for registration), committed with the trailer.

## Time
- 2026-12-22 02:46 → 02:57 manual-researcher (11 min)
- 2026-12-22 03:09 → 03:10 manual-researcher (3 min)

## Log
- 2026-12-22 02:46 manual-researcher: started; creating worktree
- 2026-12-22 02:50 manual-researcher: found CICS TS 5.3 Internet Guide SC34-7416-00 App. A Table 27 p.396: 1201 utf-16be, 1202 utf-16le (same in 5.2 SC34-7281-00, 5.6 dfhtldy)
- 2026-12-22 02:54 manual-researcher: Wayback back online; IBM Globalization CCSID 1200/1201/1202 docs: 1201 "Data is big endian order" (ES 7200), 1202 "Data is in little endian order" (ES 720B); es.html defines 7200/720B
- 2026-12-22 02:57 manual-researcher: evidence.md en/zh/ja updated, commit f6666b8c5; progress 100 (all steps of brief)

- 2026-12-22 03:08 reviewer: f6666b8c5 checked against reference/ibm: Table 27 (p.395-396; the rows 1200/1201/1202 are on 396) and the 5.2 rows match; ccsid1200/1201/1202.html and es.html quotes (7200 BE, 720B LE, PUA text) match; zh/ja match en, CJK spacing OK. Changes needed: (1) "A transform between them [1200, 1201] leaves the bytes as they are" overclaims: dfhp3_dcprep says CICS respects a BOM in inbound 1200 data, so 1200 data with a little-endian BOM (or any BOM) converted to 1201 does not keep its bytes; PUA identity is also an inference. The Result suggests a test "1200<->1201 identity", which needs a BOM-free condition or a refusal. (2) The appendix command list leaves out WEB READ FORMFIELD and WEB STARTBROWSE FORMFIELD (minor). Not in claims but now stale in the same branch: docs/cics.md:697 (en/zh/ja) "but not which byte order 1201 and 1202 have" and todo.md:791 "for 1201 and 1202 their byte orders"; the PM should widen the claims or give them to the T0061 follow-up. Verdict: changes requested (one sentence plus stale cross-references).

- 2026-12-22 03:10 manual-researcher: review fixes (1200/1201 unchanged only without BOM, marked as inference; FORMFIELD commands added), commit 715707e8d

## Result
- Conclusion: CCSID 1201 = UTF-16 big-endian, 1202 = UTF-16 little-endian, 1200 = UTF-16 big-endian (BOM aside). 1200 vs 1201 differ only in BMP PUA definition, so 1200<->1201 keeps the bytes only for 1200 data without a BOM (inference, dfhp3_dcprep respects inbound BOMs); 1202 is a byte swap of each 16-bit unit.
- Evidence: CICS TS 5.3 Internet Guide SC34-7416-00 Appendix A "HTML coded character sets", Table 27, p.396; 5.2 SC34-7281-00 same; CICS TS 5.6 dfhtldy; IBM Globalization CCSID pages 1201/1202 (+1200) and es.html (7200 BE, 720B LE).
- Commits f6666b8c5, 715707e8d (review fixes) in t0141-ccsid-1201: docs/{,zh/,ja/}evidence.md#cics-container-conversion new subsection. No code, no tests run (docs only; manual_pages does not scan evidence.md).
- Open: whether a BOM at the start of 1201/1202 data is honoured or stripped (dfhp3_dcprep 5.3 p.296 speaks only of 1200). Tests for T0061 follow-up should pin: 1200<->1201 identity, 1202 byte swap, citing SC34-7416-00 Table 27 (dfhtldy).

## Notes for others
- PM: register in reference/README.md and SHA256SUMS (files already in main checkout reference/ibm):
  - ibm/cics-ts-5.3-internet-guide-sc34-7416-00.pdf  de808ff6c0ad4555b09937241a62833aadfff18fd74f13abdec2ed9b6994700d  https://publibfp.dhe.ibm.com/epubs/pdf/dfhtlh00.pdf  2026-12-22
  - ibm/cics-ts-5.2-internet-guide-sc34-7281-00.pdf  b72f81b18e1baf136592fca31238e814f9fd8266713eccd1cf417a5d3b2157f4  https://publibfp.dhe.ibm.com/epubs/pdf/dfhtlg00.pdf  2026-12-22
  - ibm/globalization-ccsid/ccsid1200.html  d94b541128d1e0eccbc1c111dbab798e1a1a1b8e2cd37efd185ba229d79ddafd  http://web.archive.org/web/20160327041543id_/http://www-01.ibm.com/software/globalization/ccsid/ccsid1200.html
  - ibm/globalization-ccsid/ccsid1201.html  4900e72249d742c03357ed0316f922ff4bfa4d4b2f5504caebffd542e7bb5a2e  http://web.archive.org/web/20141130004944id_/http://www-01.ibm.com/software/globalization/ccsid/ccsid1201.html
  - ibm/globalization-ccsid/ccsid1202.html  1cf180b8a0140cd446de3412bff47b48f30feaebdb71c88cf3922ae1f53904fb  http://web.archive.org/web/20160616150032id_/http://www-01.ibm.com:80/software/globalization/ccsid/ccsid1202.html
  - ibm/globalization-ccsid/es.html  20111d1ed9a093fa906bae61a35993181f7f58521e6ef2c5696284adac6ac36c  http://web.archive.org/web/20180405114453id_/http://www-01.ibm.com/software/globalization/ccsid/es.html
  - ibm/globalization-ccsid/unicode_ccsid_notes.html  f0417d7c9e08e46dcb3b0d6a3231a02a3024646b49b3a6d7253aa87843e9a3ec  http://web.archive.org/web/20180405123113id_/http://www-01.ibm.com:80/software/globalization/ccsid/unicode_ccsid_notes.html
- T0061 / follow-up: 1200/1201/1202 transforms can now be implemented (see Result). Also: evidence.md section edited by both T0061 (82696b083) and this branch; f6666b8c5 sits on top of 82696b083 so it merges cleanly after T0061.

- 2026-12-22 05:15 pm: wording fixes 715707e8d checked by PM against the review; ready. Registration is in T0104.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
