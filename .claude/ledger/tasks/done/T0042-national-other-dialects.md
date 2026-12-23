---
id: T0042
title: "National, DBCS and PIC U items for dialects other than IBM/GC/MF"
owner: manual-researcher
state: merged
priority: low
size: M
estimate_h: 1.0
actual_min: 15
progress: 100
started: 2026-12-23 14:08
finished: 2026-12-23 14:23
worktree: ../koopa-rs-t0042-national-dialects
branch: t0042-national-dialects
depends: []
claims: [docs/evidence.md, docs/semantic-rules.md, docs/compatibility.md, docs/todo.md, reference/]
  - docs/evidence.md
evidence:
  - NetCOBOL LR 12.2 5.4.4, 5.4.9; UG V13.0 Win 6.2.3, M.4.1; UG V12.2 Linux(64) 6.2.3
  - COBOL2002 拡張仕様編 04-70 1.2, 1.2.1, 1.6.4, 1.6.5, 24.3.5; 使用の手引 -50 27.1.1, 表27-2/27-3
  - ILE COBOL 7.3 pp. 7-11, 34, 240; IBM EC 6.4 LR p. 8, PG pp. 353-354 (CODEPAGE, table 47)
  - ACU 8.1.3 p. 5-52, H-44; RM 12 LR pp. 124, 140, UG p. 374; ISO FCD 2001 / CD 2009 8.1.1
commits: [56ee2f79a]
updated: 2026-12-23 14:23
---

## Brief

todo.md "Execute more of COBOL": find out what other dialects do with national items, and for DBCS items and PIC U which code page to take.

## Time
- 2026-12-23 14:08 → 14:23 manual-researcher (15 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 14:08 manual-researcher: started; reading todo.md, semantic-rules.md, reference/

- 2026-12-23 14:17 manual-researcher: evidence collected: NetCOBOL 12.2 LR (1.2.3.4, 1.2.4, 4.2.3.4, 5.4.4, 5.4.9, 6.3.4), NetCOBOL V13 UG Windows 6.2.3/6.2.4/A.3.14/A.3.42/M.4.1/A.3.36, V12.2 UG Linux 6.2.3 (downloaded, reference row + SHA); COBOL2002 拡張仕様編 04-70 1.2/1.2.1/表1-1/1.6.4/1.6.5/24.3.5, 使用の手引 -50 27.1.1/表27-2/表27-3; ILE 7.3 pp.7-11,34,180,186,240; ACU 8.1.3 (no national; CODE_SYSTEM H-44, LC_ALL H-107), extend 10.1 ECN-4363; RM 12 LR p.124/140, UG p.374; ISO FCD 2001 / CD 2009 8.1.1; IBM 6.4 LR p.8, PG pp.353-354 (CODEPAGE, Table 47). progress 60 (evidence done; docs en/zh/ja + evidence.md + todo left)
- 2026-12-23 14:22 manual-researcher: commit 56ee2f79a (compatibility.md new #### National and DBCS items of other dialects + table rows, en/zh/ja; evidence.md section national-items-of-other-dialects en/zh/ja; todo.md item narrowed; reference README row + SHA256SUMS for j2ul-2305-03z0.pdf). No cargo: no MF/GUID page IDs cited, so manual_pages unaffected. progress 100 (all steps of the brief)

## Result

Commit 56ee2f79a in t0042-national-dialects (docs only, no tests run: none touched; the new text cites no HR/BK/HH/GUID IDs, so cited_pages_are_tested is unaffected).

- NetCOBOL: PIC N national of USAGE DISPLAY only; ENCODING clause or ENCODE option: Windows default SJIS (2 bytes), Linux(64) default UTF-16LE; UTF-32 possible; national space NX"8140"/NX"3000"; mixed encodings need MOVE CONV.
- COBOL2002: PIC N implicit USAGE NATIONAL, SJIS by default, UTF-16 with -UniObjGen (BE on AIX, LE on Linux; -UniEndian); space U+3000 with -UniObjGen; without it only an example (24.3.5, X'20 vs X'8140 with -JPN,V3JPNSpace) - left ◐; EUC encoding of PIC N unstated.
- ILE: national UCS-2 CCSID 13488 (NTLCCSID), PIC N DBCS unless PROCESS NATIONAL. ACU 8.1.3 and RM 12: no national items (DBCS only in alphanumeric data / terminal). ISO 2002/2014: implementor-defined.
- IBM: PIC U always UTF-8 CCSID 1208; DBCS items in the DBCS part of the CODEPAGE CCSID (table 47 mixed EBCDIC; default 1140 has none).
- Docs: compatibility.md (en/zh/ja), evidence.md (en/zh/ja), todo.md, reference/README.md, reference/SHA256SUMS.
- Open (in todo.md): refusal message in crates/cobaltite-ir/src/national.rs still says "it is not known what others do"; PIC U of IBM not executed; COBOL2002 SJIS national space only by example.

## Notes for others
- 2026-12-23 14:23 manual-researcher: implementation follow-up (not done, outside claims): crates/cobaltite-ir/src/national.rs needs_national() reason for other dialects should name the dialect option (NetCOBOL ENCODE, NetCOBOL LR 12.2 5.4.4 / UG 6.2.3; COBOL2002 -UniObjGen, 拡張仕様編 1.2) or say the dialect has no national items (ACU 8.1.3 p. 5-52, RM 12 LR p. 124), with a test naming those pages. IBM PIC U (EC 6.4 LR p. 8, UTF-8 CCSID 1208) could be executed. See docs/compatibility.md#national-and-dbcs-items-of-other-dialects.
- 2026-12-23 14:08 pm: dispatched from main 10d348720 (free slot after T0035).
- 2026-12-23 14:23 pm: 56ee2f79a verified; docs-only, accepted; follow-up T0333.
- 2026-12-23 15:00 pm: merged in batch 228 (main 1f379949a, 3015/0, oracle 44+10+4).
