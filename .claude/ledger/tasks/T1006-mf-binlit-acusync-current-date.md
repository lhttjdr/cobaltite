---
id: T1006
title: Micro Focus - BINLIT NUMERIC, ACUSYNC and the forms of CURRENT-DATE: the page gives the result, we refuse
short: MF：3 个指令的结果未实现
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1006-directives
branch: t1006-directives
depends: [T0967, T0968]
claims: [rules of BINLIT, ACUSYNC, CURRENT-DATE; layouts]
progress: 0
batch: 295
---

## Brief

Defects 27 to 29 of T0896: MDR-149 BINLIT"NUMERIC", the default, b"101" is the number 5 (GUID-9B910ADC); MDR-314 ACUSYNC, a group with a DOUBLE SYNC item is padded to a multiple of 8 (GUID-363C40C7); MDR-146 and 147 CURRENT-DATE as DDMMYY, MMDDYY by default (HRCDRHCDIR2C).

## Log

- 2026-12-29 10:41 runtime-engineer: started without a machine; one worktree and branch for T1004 and T1006
- 2026-12-29 10:54 codes UDI080 (numeric b"" as text or over 64 digits), UDI081 (ACUSYNC with MFSYNC"2"/"4" and an item of 8 bytes), UDI082 (CURRENT-DATE with four digits of the year) taken. Worktree koopa-rs-t1006-directives (branch t1006-directives, on 920245bf0 of koopa-rs-join-directives-294 with t0997-mf-research), as the table and runner of the directives are only there.

## Time

- 2026-12-29 10:53 → (open) runtime-engineer

## Result

## Notes for others

- 2026-12-29 07:22 manual-researcher: evidence is in commit 17d35b952 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-binlit-acusync-current-date.
  Cases to pin:
  - BINLIT (GUID-9B910ADC): b"101" is 5 by default and with "NUMERIC"; boolean with "BOOLEAN" and behind an item of PIC 1. Not told: the most digits, the size as text.
  - ACUSYNC (GUID-363C40C7, BKRFRFDATAS046): DOUBLE SYNC and PIC X, in both orders, 16 bytes; COMP SYNC of 1-2, 3-4 and 5-8 bytes; a nested group and OCCURS; without the directive as today. Not told: with NOIBMCOMP or a lower MFSYNC.
  - CURRENT-DATE (HRCDRHCDIR2C, HRLHLHCLANU020): MM/DD/YY by default, DD/MM/YY with DDMMYY, X(8), lower case value too. Not told: DDMMYYYY and MMDDYYYY of Server Express 2.0 to 5.1 in X(8).

### PM, 2026-12-29

Research accepted (17d35b952). The silent points become registered points, refused by default; what is settled is coded.

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, aa8b37f1f). A row moves with its id into the table of its area, with its case program, when it is coded. MDR-533 to 555; evidence `#mf-binlit-acusync-current-date`. ACUSYNC works with NOIBMCOMP too (read from directive ACU and "always"). New points: b"" as text or over 64 digits; ACUSYNC with MFSYNC"2"/"4" and 8 bytes; years of four digits. MDR-437 goes.
