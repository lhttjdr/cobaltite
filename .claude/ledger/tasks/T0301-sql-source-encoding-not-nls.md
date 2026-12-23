---
id: T0301
title: "EXEC SQL text when the source encoding is not the NLS_LANG set"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 6
progress: 40
state: running
worktree: ../koopa-rs-t0301-sql-text
branch: t0301-sql-text
depends: T0279
claims: description sql.rs (statement text), nls.rs, java CobolSql (statement text)
evidence: T0274 note; T0279 review R2 (tasks/T0279-literal-bytes-sql.md, Log 09:01)
commits: [da70b87f3 (t0301-research, evidence only)]
updated: 2026-12-23 09:33
---

## Brief

From the T0279 review, R2: a Shift_JIS source with ≒ as X'81E0', NLS_LANG AL32UTF8 and an AL32UTF8 database used to be refused. Now it runs and sends E28992, while Pro*COBOL sends the source bytes labeled as the NLS_LANG set. Every non-ASCII character of a source whose encoding is not the NLS_LANG set has the same gap. Research what Pro*COBOL does (Programmer's Guide, NLS chapter: is the source text converted, or sent as bytes?). Then do exactly that, or refuse non-ASCII statement text when the source encoding is not the NLS_LANG set, with the page. Rust and Java must be equal. Tests and docs in en/zh/ja.

## Time
- 2026-12-23 09:11 → 09:17 manual-researcher (6 min)
- 2026-12-23 09:33 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from the T0279 review R2.
- 2026-12-23 09:11 manual-researcher: research part started (Pro*COBOL guide NLS chapter, options, Globalization guide).
- 2026-12-23 09:17 manual-researcher: evidence committed da70b87f3 (t0301-research); progress 40 = research done, code part (refusal + tests + docs) open; state blocked on T0279 for the code.

- 2026-12-23 09:33 procobol-engineer: code part started in koopa-rs-t0301-sql-text from main 8b5dbcda5.

## Result

Research part (manual-researcher, 2026-12-23), commit da70b87f3 in branch t0301-research (worktree ../koopa-rs-t0301-research), docs/evidence.md#procobol-sql-text-not-nls en/zh/ja; 5 pages saved in reference/oracle/dl-nls/ with README row and SHA256SUMS.
- No conversion: the statement is in the NLS_LANG client set (Globalization Support Guide 19 GUID-50BE1BB8; Pro*C/C++ SQL text must be in the NLS_LANG set, GUID-302CBDBC; NLS_LANG FAQ: NLS_LANG does not change the client set). No Pro*COBOL option names a source encoding.
- NLS_LANG UTF8/AL32UTF8 + non-ASCII source: unsupported, Pro*COBOL Guide 11.1-26 GUID-E8EED541 -> refuse.
- Other set pairs: no Pro*COBOL page; bytes are taken as the NLS_LANG set; recommended: refuse non-ASCII statement text whenever source encoding != NLS_LANG set.
- Host variables: PIC X data charset = NLS_LANG (GUID-1AEFC772), Oracle converts (CHARSET_PICX GUID-580951D4): send bytes as is (as T0251).
- Tests to write in the code part: refusal (GUID-E8EED541, GUID-302CBDBC), ASCII statement with differing sets runs, host-variable bytes unchanged (GUID-1AEFC772), Rust and Java equal.
- Code part still open; waits for T0279 (depends).

## Notes for others
- 2026-12-23 09:10 pm: research part dispatched to manual-researcher now (code waits for T0279).
- 2026-12-23 09:18 pm: research da70b87f3 verified. Decision (design.md "refuse what is unknown"): broader refusal - refuse non-ASCII static/dynamic statement text whenever the source encoding differs from the NLS_LANG set (UTF8/AL32UTF8 case cites GUID-E8EED541, GUID-302CBDBC; other pairs: no page says what happens, see evidence.md#procobol-sql-text-not-nls). Code part to procobol-engineer after batch 217 merges; branch from new main and merge t0301-research.
- 2026-12-23 09:32 pm: T0279 merged; code part dispatched from main 8b5dbcda5 (merge t0301-research).
