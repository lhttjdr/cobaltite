---
id: T0302
title: "DL/I segment texts and typed screen keys of the description in the source encoding"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0302-dli-screen-texts
branch: t0302-dli-screen-texts
depends: T0295
claims: crates/cobaltite-description (dli.rs, screens.rs), crates/cobaltite-runtime (screen-section field path), interp/native DL/I and screens
evidence: see T0295 Result
commits:
updated: 2026-12-23
---

## Brief

From T0295 (tasks/T0295-description-texts-source-encoding.md, Result, review round): two kinds of description texts still go in as UTF-8 for a non-UTF-8 source:
- DL/I `ims` segment texts (dli.rs:388). DL/I is parsed before the encoding is known, so it needs a re-read like `Description::with_cics_in`.
- Typed screen `keys` for ACCEPT (screens.rs:217-224). This needs an encoding hook in the screens trait, plus the screen-section field path in cobaltite-runtime.

Write both in the source encoding in the interpreter and native. Refuse characters with no code or two codes, by name. Use the core character helpers for any byte comparison (5C trail bytes). Add Shift_JIS and EUC-JP tests naming the pages, and widen the docs (input.md#texts-of-the-description, compatibility names row, en/zh/ja), which T0295 narrowed.

## Time

- 2026-12-23 09:13 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0295 Open; worktree from t0295-description-texts 1acc19e29 (not in main).
- 2026-12-23 09:26 runtime-engineer: DL/I: `dli::ims` takes `cics::Enc` (NotYet at parse, segment lengths and message lengths checked at re-read), `Description::with_ims_in` + `has_ims_texts_not_yet`; interp `prepare_dli` re-reads (refuses mixed source encodings), native `prepare_dli` too.
- 2026-12-23 09:26 runtime-engineer: screens: hook `screen_encoding` in the screens trait (interp: current program, native: meta); runtime `screen::Encoding` (fn pointers, runtime does not depend on core) for `Field::in_encoding`, starts/typed bytes via core `character_starts_with`/`encode_with` given by description `source_characters`; `line_on_screen` encodes per char; described key chars refused by name in `typed()` via `given::text_bytes`; terminal-typed unencodable char rings the bell. cargo check of 4 crates: 0 warnings. Progress 60% (code + tests + docs written; tests running).


## Result

## Notes for others
- 2026-12-23 09:15 pm: from T0295 re-review (tasks/T0295-*.md Log): web.rs host_type doc comment now attached to same_name; no test for a refused communication message (no/two codes); description-messages-shift-jis.cbl names no page; fix these alongside your work if you touch those files.
