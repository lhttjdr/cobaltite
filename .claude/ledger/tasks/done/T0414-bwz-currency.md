---
id: T0414
title: "MF: NOBWZSTAR silently ignored on PIC *; currency symbol default takes backslash and yen"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 22
progress: 100
started: 2026-12-25 02:18
finished: 2026-12-25 02:32
commits: [91c41e759, 87e7bb92e, 7cf48275c]
updated: 2026-12-25 02:44
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0414-bwz-currency
branch: t0414-bwz-currency
depends: none
claims: crates/cobaltite-semantics or ir picture handling (picture.rs ~80 and the BLANK WHEN ZERO check), tests, docs (en/zh/ja)
---

## Brief

(1) With NOBWZSTAR, BLANK WHEN ZERO on a PIC ***9 item is silently ignored (shows ***0, no diagnostic); HRCDRHCDIR1L (ED 2.3) and SE 2.0 cyadir say the clause is rejected then; with BWZSTAR the item is blanked. Fix: refuse at the clause with the page under NOBWZSTAR, execute under BWZSTAR, test both. Check the default per level. (2) Without CURRENCY-SIGN, picture.rs:80 also takes backslash and ¥ as currency symbols; HRCDRHCDIR2B gives $ only (default). Fix per the pages (CURRENCY-SIGN values, the SPECIAL-NAMES CURRENCY SIGN clause untouched), tests at default and with CURRENCY-SIGN"92"; check other dialects are not changed without their own page.

## Time

- 2026-12-25 02:41 → 02:44 runtime-engineer (3 min, message)

- 2026-12-25 02:35 → 02:40 runtime-engineer (5 min, review fixes)

- 2026-12-25 02:18 → 02:32 runtime-engineer (14 min)
- 2026-12-25 02:33 → 02:46 reviewer (13 min, review)

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).
- 2026-12-25 02:30 runtime-engineer: evidence re-read (SE 1.0-2.2 SP1 cyadir "rejected"; ED 2.1-11.0 HRCDRHCDIR1L 使用できない; SE 4.0 SP2/5.x ja 無効 read as rejected; HRCDRHCDIR2B default "36" in ED 2.1-2.3U2). Code: semantics check check.data.bwz-star at the clause (all data-division sections), silent drop in ir kind_by_picture removed; MF default currency [$] in build.rs pictures() (other dialects unchanged, no page). Tests + docs (options.md, json.md, evidence/micro-focus.md, en/zh/ja) written; progress 70 (code+docs done, tests pending).

- 2026-12-25 02:32 runtime-engineer: EC2 -p cobaltite-semantics -p cobaltite-interp -p cobaltite-ir → 62 binaries, 1301 passed, 0 failed; cobaltite-rules manual_pages + cobaltite-cli json (ids_in_the_docs) passed; cargo check --workspace --tests 0 warnings. Commit 91c41e759. progress 100 (both brief items done, tested, documented).

- 2026-12-25 02:45 reviewer: MUST-FIX. (a) build.rs currency() (~l.499): `if self.pictures.currency == pictures(&settings).currency { clear }` now misfires for MF, whose default is ['$']: `CURRENCY SIGN IS "$" CURRENCY SIGN IS "E"` (repeatable, `...` in the MF SPECIAL-NAMES diagram) clears the explicit $ at the second clause, so a `$$9` picture is then refused; it was safe while the default had three symbols. Track "a clause was seen" instead of comparing, and add a test. (b) micro_focus.rs currency_sign_default checks only is_err() for `\\\9` and `¥¥¥9` (default) and `$$$9` (CURRENCY-SIGN"92"): assert the message. Shift_JIS: the decoder maps X'5C' to U+005C (cobaltite-core util.rs:975-996), so a 0x5C picture under CURRENCY-SIGN"92" is accepted, and ¥ U+00A5 (possible only in a UTF-8 source) is refused correctly. Nit: pin this with a Shift_JIS source test (lowered_in in currency_signs.rs) and add one sentence to the docs. OK: the BWZ check, the lower.rs removal, ids/json docs, en/zh/ja, and the 無効/使用できない reading (the ED 2.1-11.0 page leads; the SE ja wording is recorded as ambiguous).

## Result

Commit 91c41e759 on t0414-bwz-currency.
- (1) NOBWZSTAR: new check id check.data.bwz-star (Sure, at the BLANK WHEN ZERO clause; all data-division sections incl. screen/report) in semantics build.rs `blank_when_zero_with_star`; the silent drop in ir lower.rs kind_by_picture removed. BWZSTAR (default, all levels per HRCDRHCDIR1L 2.1-11.0) still blanks. Tests: interp micro_focus no_bwz_star (default, BWZSTAR, NOBWZSTAR refused once, ZZ9 still runs), no_bwz_star_in_screens; semantics options blank_when_zero_with_star_hrcdrhcdir1l (id, certainty, node).
- (2) Currency: build.rs pictures(): MF default [$] (HRCDRHCDIR2B "36"); other dialects keep [$, \\, ¥] (not changed, no page checked). Test interp currency_sign_default (default $ ok, \\ and ¥ refused; CURRENCY-SIGN"92" \\ ok, $ refused). SPECIAL-NAMES CURRENCY SIGN untouched.
- Docs en/zh/ja: dialects/compatibility/options.md (NOBWZSTAR line, currency default bullet), using/json.md (id row), evidence/micro-focus.md (new section mf-bwzstar-currency-2026-12-25). compatibility/README.md has no row for these directives: unchanged.
- Not run: golden/NIST (no grammar/core change). options.rs not touched.
- Open: IBM (and GC) default currency still includes \\ and ¥; IBM likely $ only (CURRENCY option, Programming Guide) but not checked here: a follow-up task if wanted.

- 2026-12-25 02:40 runtime-engineer: review fixes in 87e7bb92e: (a) Program.currency_by_clause, only the first CURRENCY SIGN clause clears the default (test currency_signs repeated_clauses_after_the_default_sign_hrlhlhpdf205, $ then F and F then $; E is a picture symbol, refused by HRLHLHPDF205); (b) micro_focus currency_sign_default asserts "the length of E is not known: unsupported symbol X in picture ..."; nit: currency_signs currency_sign_92_in_shift_jis_hrcdrhcdir2b (byte 0x5C edited, $ refused with text) + one sentence in options.md en/zh/ja. EC2: -p semantics -p interp -p ir 62 binaries 1302 passed + fixed test rerun (currency_signs 10/10, micro_focus 169/169); check --workspace --tests 0 warnings.

- 2026-12-25 02:44 runtime-engineer: 7cf48275c: PictureSettings.currency_rule (MF only, cleared by the first CURRENCY SIGN clause) appended to "unsupported symbol $|\\|¥ in picture …": ", which is no currency symbol without CURRENCY-SIGN, whose default is \"36\", that is $ (HRCDRHCDIR2B)" / "with CURRENCY-SIGN\"92\", that is \\ alone (HRCDRHCDIR2B)"; other dialects unchanged. EC2 semantics+interp+ir all 62 binaries 1303 passed 0 failed; check 0 warnings.

## Notes for others
- 2026-12-25 02:33 pm: verified 91c41e759; review dispatched (check Shift_JIS 0x5C yen/backslash with CURRENCY-SIGN"92").
- 2026-12-25 02:35 pm: review must-fix (repeated CURRENCY SIGN regression, message asserts) + SJIS nit sent back.
- 2026-12-25 02:42 pm: must-fix verified (87e7bb92e); one more round: page-citing MF currency message, full semantics/interp/ir rerun.
- 2026-12-25 02:44 pm: verified 7cf48275c (page-citing message; 1303 passed, 0 failed); ready-to-merge (batch 243).
- 2026-12-25 03:06 pm: merged in batch 243, main be5c393f4 (3256 passed, golden 3/3, NIST same, oracle 84, mq 21).
