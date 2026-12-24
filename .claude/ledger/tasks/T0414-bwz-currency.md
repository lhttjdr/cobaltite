---
id: T0414
title: "MF: NOBWZSTAR silently ignored on PIC *; currency symbol default takes backslash and yen"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0414-bwz-currency
branch: t0414-bwz-currency
depends: none
claims: crates/cobaltite-semantics or ir picture handling (picture.rs ~80 and the BLANK WHEN ZERO check), tests, docs (en/zh/ja)
---

## Brief

(1) With NOBWZSTAR, BLANK WHEN ZERO on a PIC ***9 item is silently ignored (shows ***0, no diagnostic); HRCDRHCDIR1L (ED 2.3) and SE 2.0 cyadir say the clause is rejected then; with BWZSTAR the item is blanked. Fix: refuse at the clause with the page under NOBWZSTAR, execute under BWZSTAR, test both. Check the default per level. (2) Without CURRENCY-SIGN, picture.rs:80 also takes backslash and ¥ as currency symbols; HRCDRHCDIR2B gives $ only (default). Fix per the pages (CURRENCY-SIGN values, the SPECIAL-NAMES CURRENCY SIGN clause untouched), tests at default and with CURRENCY-SIGN"92"; check other dialects are not changed without their own page.

## Time

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).

## Result

## Notes for others
