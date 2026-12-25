---
id: T0302
title: "DL/I segment texts and typed screen keys of the description in the source encoding"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 31
progress: 100
state: merged
worktree: ../koopa-rs-t0302-dli-screen-texts
branch: t0302-dli-screen-texts
depends: T0295
claims: crates/cobaltite-description (dli.rs, screens.rs), crates/cobaltite-runtime (screen-section field path), interp/native DL/I and screens
evidence: see T0295 Result
commits: 62a9aede7 2b7f47c1f (t0302-dli-screen-texts)
updated: 2026-12-23
---

## Brief

From T0295 (tasks/T0295-description-texts-source-encoding.md, Result, review round): two kinds of description texts still go in as UTF-8 for a non-UTF-8 source:
- DL/I `ims` segment texts (dli.rs:388). DL/I is parsed before the encoding is known, so it needs a re-read like `Description::with_cics_in`.
- Typed screen `keys` for ACCEPT (screens.rs:217-224). This needs an encoding hook in the screens trait, plus the screen-section field path in cobaltite-runtime.

Write both in the source encoding in the interpreter and native. Refuse characters with no code or two codes, by name. Use the core character helpers for any byte comparison (5C trail bytes). Add Shift_JIS and EUC-JP tests naming the pages, and widen the docs (input.md#texts-of-the-description, compatibility names row, en/zh/ja), which T0295 narrowed.

## Time

- 2026-12-23 09:13 → 09:34 runtime-engineer (21 min)
- 2026-12-23 09:39 → 09:49 runtime-engineer (review round, 10 min)

## Log

- 2026-12-23 pm: created from T0295 Open; worktree from t0295-description-texts 1acc19e29 (not in main).
- 2026-12-23 09:26 runtime-engineer: DL/I: `dli::ims` takes `cics::Enc` (NotYet at parse, segment lengths and message lengths checked at re-read), `Description::with_ims_in` + `has_ims_texts_not_yet`; interp `prepare_dli` re-reads (refuses mixed source encodings), native `prepare_dli` too.
- 2026-12-23 09:26 runtime-engineer: screens: hook `screen_encoding` in the screens trait (interp: current program, native: meta); runtime `screen::Encoding` (fn pointers, runtime does not depend on core) for `Field::in_encoding`, starts/typed bytes via core `character_starts_with`/`encode_with` given by description `source_characters`; `line_on_screen` encodes per char; described key chars refused by name in `typed()` via `given::text_bytes`; terminal-typed unencodable char rings the bell. cargo check of 4 crates: 0 warnings. Progress 60% (code + tests + docs written; tests running).
- 2026-12-23 09:30 runtime-engineer: first test run: 2 interp failures (messages needed `now`; refused case "表02ソ表表" was still 10 bytes, test miscounted) and compile dli-texts-shift-jis-mf (needed `now`); fixed the tests.
- 2026-12-23 09:34 runtime-engineer: EC2: runtime --lib screen 11/11; description 28/28; interp dli_and_screen_texts_in_source_encoding 5/5, dli 18/18, screens 15/15, screens_gnucobol 2/2, description_texts_in_source_encoding 13/13, cics_names_in_source_encoding 15/15; native (no unit tests) ok; cli --test compile 12/12 (280 programs, native equals run); rules manual_pages 2/2; `cargo check --locked --workspace --tests` 0 warnings. Committed 62a9aede7. Progress 100% (all Done items met).


- 2026-12-23 09:49 runtime-engineer: review round (5 items) done in 2b7f47c1f: (1) cursor()/Delete step to the character start (`character_start`); (2) Backspace while typing over restores whole original characters (`Field::restore`; spaces where an original character began before, or something was typed since); (3) insert cuts with `cut_to` (no half character); (4) host_type doc comment moved, compile case description-messages-refused-shift-jis, page names (GUID-12D27CD2; atcomm SE 4.0 SP2) in description-messages-shift-jis.cbl; (5) interp tests ims_texts_with_sources_in_different_encodings_refused_guid_12d27cd2 and ims_texts_message_length_counted_in_the_encoding_of_the_source_guid_12d27cd2. Docs: GUID-12D27CD2 as the basis for PIC X texts, not IMS evidence. EC2: runtime --lib screen 12/12 (texts_in_... expectation changed: cursor 4 on 表's first byte, Backspace restores EF), description 28/28, interp dli_and_screen 8/8, dli 18/18, screens 15/15, communication 10/10, description_texts 13/13, cli compile 12/12 (incl. new screens-keys-cut-shift-jis-mf, description-messages-refused-shift-jis), manual_pages 2/2, workspace check 0 warnings.
## Result

Done (commits 62a9aede7, 2b7f47c1f review fixes; branch t0302-dli-screen-texts, on t0295-description-texts 1acc19e29):
- DL/I: `ims` texts (segments of `records`, `messages`) go into data in the source encoding. `dli::ims` takes `cics::Enc`; `Description::with_ims_in` re-reads like `with_cics_in` (segment and message lengths checked then); interp `prepare_dli` (refuses programs with different source encodings when the texts are not ASCII) and native `prepare_dli` call it. Unencodable character refused by name: `not supported: records has '∪', for which Shift_JIS, ...`.
- Screens: `screen_encoding` in the screens trait (interp current program, native meta); `cobaltite_runtime::screen::Encoding` (fn pointers; runtime still does not depend on cobaltite-core) set on MF fields by `Field::in_encoding` from description `screens::source_characters` (core `character_starts_with`/`encode_with`): typing, Left/Right, Backspace, Delete over whole characters incl. 5C trail bytes; typing over the last character starts at its first byte. `line_on_screen` encodes per character. Described key with a character without one code refused in `typed()`: `not supported: "∪" for value 1 of `keys` has '∪', ...`; on a real terminal it rings the bell. GnuCOBOL fields already refuse non-ASCII.
- Tests: interp ims_texts_* (3) and screen_keys_* (2), Shift_JIS + EUC-JP (GUID-12D27CD2, HRLHLHPDF801); runtime texts_in_the_encoding_of_the_source_guid_12d27cd2 (表 X'955C'); compile cases dli-texts-shift-jis-mf (ソ X'835C', 表 X'955C'), screens-keys-shift-jis-mf, screens-keys-refused-mf.
- Docs en/zh/ja: input.md#texts-of-the-description (the "Not yet" line replaced), compatibility names row.

Open:
- The text dump of the screen (`Screen::text`, written with described keys) decodes UTF-8 lossily, so Shift_JIS on the screen shows as U+FFFD there; DL/I output messages with non-UTF-8 bytes are printed as X'..' (`quoted`). Display only, not data; not in this task.
- Java: no DL/I or screens there.

## Notes for others
- 2026-12-23 09:15 pm: from T0295 re-review (tasks/T0295-*.md Log): web.rs host_type doc comment now attached to same_name; no test for a refused communication message (no/two codes); description-messages-shift-jis.cbl names no page; fix these alongside your work if you touch those files.
- 2026-12-23 09:35 pm: 62a9aede7 verified; sent to rules-reviewer.
- 2026-12-23 09:39 pm: review handed back (reviewer 09:35-09:55, 20 min): (1) Delete leaves half a character; (2) Backspace restores one byte; (3) insert truncation cuts a character; (4) T0295 follow-ups not done; (5) dli refusal and 32763 limit untested; GUID-12D27CD2 wording. Sent back to author.
- 2026-12-23 09:50 pm: 2b7f47c1f verified; re-review sent.
- 2026-12-23 09:51 pm: re-review passed (8 min); ready-to-merge, batch 219. Backspace restoring the value before typing (not the original) -> T0309.
- 2026-12-23 10:07 pm: merged in batch 218b (main 789470cce, 2927/0, NIST unchanged).
