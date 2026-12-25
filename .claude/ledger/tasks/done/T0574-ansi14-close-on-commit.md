---
id: T0574
title: "MODE=ANSI14 without CLOSE_ON_COMMIT: pages disagree whether COMMIT/ROLLBACK closes all explicit cursors (3-10, 3-12, 14-11 vs Table 14-1)"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.5
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0574-ansi14-close-on-commit
branch: t0574-ansi14-close-on-commit
depends: T0559
commits: [458296e54]
claims: research first; then crates/cobaltite-description/src/sql.rs (Session::closes_cursors comment/behaviour), Java CobolSql closesCursors, docs/evidence/sql.md
---

## Brief

From the T0559 re-review (tasks/T0559-open-open-cursor-ansi.md, Log 21:06 reviewer). Pro*COBOL Programmer's Guide pages 3-10, 3-12 and 14-11 say all explicit cursors close on COMMIT/ROLLBACK under ANSI modes, but Table 14-1 gives CLOSE_ON_COMMIT=NO for ANSI14. The code treats COMMIT under ANSI14 as a certain close (T0552 settled CLOSE -2114, and since T0559 OPEN and the REQUEST replacement), while the comment at Session::closes_cursors (sql.rs:414-421) says ANSI14 marks what "may be closed". Search other versions (Pro*COBOL 8.x-23ai, Pro*C, Precompilers guide), errata and the web with the browser (one Playwright user at a time). If settled, record it in docs/evidence/sql.md and have the code and comment follow it; if the pages stay in conflict, register a USQ point (refuse by default) with tests at its places in run and Java. Docs en/zh/ja.

## Time
- 2026-12-25 21:07 → 21:22 manual-researcher (15 min)
- 2026-12-25 21:23 → 21:25 reviewer (2 min)

## Log

- 2026-12-25 pm: created from the T0559 re-review.

- 2026-12-25 21:12 manual-researcher: reference/ done: Pro*COBOL 8.0.3-26ai (en, ja 26), Precompilers 1.8 (1997), Pro*COBOL 1.8 supplement, Pro*C 9.2 options, release notes 12.1-23. 1.8 (before CLOSE_ON_COMMIT): ANSI|ANSI14 close all, consistently (ch04, ch06 MODE, ch07). From 8.0 Table of macro/micro gives ANSI14 -> CLOSE_ON_COMMIT=NO while ch.3 COMMIT/ROLLBACK keep ANSI14 closing; 8.0.3/8.0.5 CLOSE_ON_COMMIT note excludes only ANSI13|ORACLE; 8.1.5-10.2 only ORACLE; sentence dropped from 11.1. Pro*C has no ANSI14. progress 50 (reference done, web next).

- 2026-12-25 21:20 manual-researcher: web done. New: Developer's Guide to the Oracle Precompilers 26 (G44321-01, zzpre): 6.7.47 MODE, 4.4.4, 7.5 say ANSI|ANSI14 close all (7.4 bullet has a slip "ANSI13|ORACLE"); no macro table. Kept in reference/oracle/precompilers-26-developers-guide/. Google 429 and DuckDuckGo challenges (not bypassed), Bing unrelated results, Yahoo! JAPAN used (en/ja/zh). 12.2 Table 14-1 rechecked: NO for ANSI14.
- 2026-12-25 21:22 manual-researcher: commit 458296e54 (docs only: docs/evidence/{sql,README}.md en/zh/ja, compatibility table row 26 en/zh/ja, reference/README.md + SHA256SUMS; the last two and the compatibility row are required by docs.md/evidence.md when a manual is added). progress 100 (research and record done; code part is the PM's USQ decision).

- 2026-12-25 21:25 reviewer: PASS for 458296e54 (docs only). Checked: SHA256SUMS lines match the three saved zzpre files; reference/README row follows the format; quotes verified in local copies (zzpre 26 6.7.6/6.7.47/4.4.4/7.4/7.5 and their ZZPRE-GUID ids; Pro*COBOL 26 PDF 3.6/3.7/5.5.1/5.5.4/14.3.2 Table 14-1/14.8.6, GUIDs mapped via the ja 26 HTML; 19c pages 3-11, 3-13, 14-4, 14-14; 10.2 note "When MODE=ORACLE", gone in 11.1); compatibility row 26: no mark changed, no page ID cited, so no manual_pages test needed; en/zh/ja agree, CJK spacing fine. Non-blocking: sql.md (en/zh/ja) lists 6.7.47 MODE as an ANSI14 close-all source, but the sentence sits under "When MODE=ANSI ... the following changes go into effect"; ANSI14 is on the close-all side only because the parenthesis excludes just ANSI13|ORACLE (4.4.4 and 7.5 name ANSI14 explicitly). Worth one clause when T0575 touches the section.

## Result

**Still in conflict — not settled.** Register a USQ point (refuse by default) for MODE=ANSI14/ISO14 without CLOSE_ON_COMMIT: whether COMMIT/ROLLBACK closes all explicit cursors not WITH HOLD, or only FOR UPDATE / CURRENT OF ones. ANSI (all) and ANSI13/ORACLE (FOR UPDATE/CURRENT OF only) are not in doubt.

- Close all: Pro*COBOL 26ai G44201-03 3.6 COMMIT (LNPCB-GUID-F6D78EC6; 19c 3-11) "If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed."; 3.7 ROLLBACK (LNPCB-GUID-C323E4D2; 19c 3-13); same 8.0.3–26ai. Precompilers 26 G44321-01 6.7.47 MODE (ZZPRE-GUID-6D682FBD), 4.4.4 (ZZPRE-GUID-9ABBDACE), 7.5 (ZZPRE-GUID-73E5DA28); Precompilers 1.8 (1997) ch04/06/07; Pro*COBOL 8.0.3/8.0.5 CLOSE_ON_COMMIT note "(When MODE={ANSI13|ORACLE} ... only CURRENT OF)".
- Only FOR UPDATE/CURRENT OF: 14.3.2 (LNPCB-GUID-B8F5D2F9) Table 14-1 (19c 14-4) ANSI14|ANSI13|ISO14|ISO13 -> CLOSE_ON_COMMIT=NO (8.0.5 Table 7-1 onward, ja same), with 14.8.6 (LNPCB-GUID-839B1E64; 19c 14-14) and 5.5.4 (LNPCB-GUID-7EFA839A) defining NO.
- Why neither wins: both in the same edition since 8.0 (no "later wins"); a reconciling reading (MODE closes apart from the micro option) fails because for ANSI, CLOSE_ON_COMMIT=NO keeps cursors open (5.5.1 LNPCB-GUID-925C6FC9) and no page says ANSI14 differs; SQL-02114 covers only CLOSE of a closed cursor; Pro*C has no ANSI14; not measurable (SQLLIB).
- Tests to pin (PM's code task): a USQ point at Session::closes_cursors (Rust) and closesCursors (Java) for oracle mode ANSI14 with CLOSE_ON_COMMIT unset, reached by COMMIT and by ROLLBACK, followed by OPEN/FETCH/CLOSE of the cursor: refusal message at the default level and accepted with a warning at unguaranteed, test names citing LNPCB-GUID-F6D78EC6, LNPCB-GUID-C323E4D2, LNPCB-GUID-B8F5D2F9, LNPCB-GUID-839B1E64; plus ANSI14 with CLOSE_ON_COMMIT=YES/NO given explicitly (settled by 14.8.6: YES all, NO only FOR UPDATE/CURRENT OF) and ANSI13 unchanged. The current code treats ANSI14 COMMIT as a certain close (T0552/T0559) — that must change to the USQ refusal.
- Commit: 458296e54 in t0574-ansi14-close-on-commit. Docs: docs/evidence/sql.md#procobol-ansi14-close-on-commit-t0574, docs/evidence/README.md (same anchor), zh/ja; compatibility row 26 en/zh/ja; reference/README.md, SHA256SUMS. No code changed; no tests run (docs only; evidence folder is outside manual_pages checks, compatibility edit cites no page ID).

## Notes for others
- 2026-12-25 21:07 pm: research dispatched now (code part waits for T0559 to merge).
- 2026-12-25 21:23 pm: 458296e54 verified (docs); review dispatched. Not settled -> USQ080 registered with T0575 (code, after T0559 merges).
- 2026-12-25 21:25 pm: review PASS (a60e739c29488ef15); ready-to-merge at 458296e54.
- 2026-12-25 23:15 pm: merged in batch 272 (main ea4d11447).
