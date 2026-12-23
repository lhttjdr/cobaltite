---
id: T0305
title: "Encoding passed explicitly: no thread-based Options default, editor text honours [[override]], encoded_length refuses unknown labels"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0305-encoding-explicit
branch: t0305-encoding-explicit
depends: T0298
claims: crates/cobaltite-semantics/src/lib.rs (Options::of, Default, encoding doc), crates/cobaltite-backend/src/convert.rs (~538), apps/cobaltite-cli/src/reading.rs (~258), crates/cobaltite-core/src/util.rs (encoded_length ~588) and their tests
evidence: T0298 review (tasks/T0298-bom-followups.md Log 09:30): doubts 1 and 3, plus encoded_length counting in UTF-8 for an unknown label
updated: 2026-12-23 09:31
---

## Brief

From the T0298 review:
1. `Options::of`/`Default` (semantics lib.rs:418) still take `source_encoding()` of the current thread, and `None` means both "UTF-8" and "not given". Make the encoding explicit: no thread read; "not given" must be impossible or refused for real callers. Fix the doc comment at lib.rs:93-98.
2. Editor text (backend convert.rs:538): `Retained.encoding` takes the mark from the file on disk and `settings.encoding`. Check that a project `[[override]]` for the program file is honoured, as the old `file_encoding` did; fix it if not. Write the logic once and share it between convert.rs and cli reading.rs:258.
3. `cobaltite_core::util::encoded_length` (util.rs:588) counts in UTF-8 when the label is unknown. That is a hiding fallback: refuse instead (or make an unknown label impossible), and test it.
Done: tests for each item (an override with Shift_JIS for an unsaved editor buffer; unknown label refused); 0 warnings; related tests green on EC2; docs if behaviour visible to users changes (en/zh/ja); committed, never red.

## Time
- 2026-12-23 09:31 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from the T0298 review; dispatched from t0298-bom-followups 4159d81f4 (review passed, not in main yet).

## Result

## Notes for others
