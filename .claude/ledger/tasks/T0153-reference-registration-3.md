---
id: T0153
title: "reference/: register files saved after batch 191 (Unicode ch. 3, MQ structure pages, ...)"
owner: manual-researcher
priority: 3
size: S
estimate_h: 0.2
actual_min: 9
progress: 100
started: 2026-12-22 04:16
finished: 2026-12-22 04:25
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0153-reference-registration
branch: t0153-reference-registration
depends: []
claims: [reference/README.md, reference/SHA256SUMS]
evidence: []
commits: [9eeced0d2]
updated: 2026-12-22 04:25
---
## Brief

Register in reference/README.md and SHA256SUMS (sorted, sha256sum -c) the files saved after T0104 closed. Collected so far:
- reference/unicode/unicode-15.0-ch03.pdf, https://www.unicode.org/versions/Unicode15.0.0/ch03.pdf, SHA-256 cca252ce22090e0825d20621de504070636d9fe1bb5ba5d4271c9b7281635030, fetched 2026-12-22 (T0147).
- T0149: 16 extracts in reference/ibm-mq/, list with URL and SHA-256 in tasks/T0149-mq-structure-pages.md Notes.
Branch from main after batch 191.

## Time
- 2026-12-22 04:16 → 04:25 manual-researcher (9 min)

## Log
- 2026-12-22 04:16 manual-researcher: started; reading T0149/T0154/T0068 notes for file lists

- 2026-12-22 04:20 manual-researcher: 43 files hashed in main checkout; MQ and Unicode SHA-256 equal the values in T0149 Notes and the brief; all files exist, PDFs start with %PDF, titles match rows
- 2026-12-22 04:23 manual-researcher: PM request: fetched string-split/ltrim/rtrim/trim-transact-sql (view ver17, HTTP 200) into reference/microsoft/sql-server-tsql/, added to sources.tsv
- 2026-12-22 04:25 manual-researcher: commit 9eeced0d2; sha256sum -c SHA256SUMS in main checkout reference/: all OK, sort -c OK; progress 100 (all files of the brief and Notes registered)

## Result
Commit 9eeced0d2 on t0153-reference-registration: reference/README.md +21 rows (16 MQ, 2 MF t0154, 1 Oracle t0154, Unicode ch03, microsoft/sql-server-tsql/* 23 pages), reference/SHA256SUMS +48 lines (sorted). Removed the stale `./README.md` line from SHA256SUMS (README is tracked and changes each commit, so it never matched; now `sha256sum -c` passes fully). Licence notes: Unicode terms 3.4 (personal/internal use), MicrosoftDocs/sql-docs CC BY 4.0. No cargo (not needed). Docs: none besides reference/README.md.

## Notes for others

- 2026-12-22 PM: add to the registration list: from T0154 (tasks/T0154-euc-halfwidth-kana-columns.md Notes) reference/micro-focus/t0154/vc80-en-HRCDRHCDIRCH.html, msg12-{nlk1742953220937,rmb1742953221009,oan1742953221084}.json, reference/oracle/t0154/J06341-01.pdf (+ j.txt); from T0068 (tasks/T0068-tsql.md) reference/microsoft/sql-server-tsql/ (19 pages, sources.tsv has the URLs).
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 PM: checked (README +21 rows, SHA256SUMS +48, sha256sum -c passes; ./README.md line removed: tracked file, never matched; no code reads SHA256SUMS). Registration only -> ready-to-merge without separate review.
