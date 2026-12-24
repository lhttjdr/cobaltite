---
id: T0434
title: "MF 2.1, 2.2, 2.2U1, 2.2U2 syntax diagrams: finish the transcription"
owner: grammar-engineer
priority: high
size: L
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0434-mf21-22-diagrams
branch: t0434-mf21-22-diagrams
depends: [T0433]
claims: [crates/cobaltite-parser/tests/diagrams/mf/**, crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv, crates/cobaltite-parser/tests/diagrams.rs, docs/dialects/syntax-diagrams*, docs/*/dialects/syntax-diagrams*, docs/dialects/compatibility-notes/diagrams.md]
---

## Brief

Goal: finish the syntax diagrams of Micro Focus 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2, whose Japanese Language References are complete in reference/micro-focus/ (enterprise-developer-2.1-ja, -2.2-ja, -2.2-u1-ja, -2.2-u2-ja; 2.1 also in English) but which the overview shows "transcribed in part" (2.3U2: 577 of 677 families; 2.3/2.3U1: 571/575; 2.2U2: 564; 2.2U1: 558; 2.1/2.2: 547).

For each of the 677 families that does not yet name the version: read the picture of that version's page and either add the version to the spec (same syntax), add an @version spec file (different syntax), or mark the version as not having the diagram (the existing before:/versions mechanism). Also settle that version's rows in tests/diagrams/mf-ja-editions-differs.tsv (kinds: bytes, unshown, image-missing, format, english-only).

Start from:
- crates/cobaltite-parser/tests/diagrams.rs: lines 171 (2.x checks), 1940 (PARTIAL_OPEN), 2174 (the "in part" count).
- crates/cobaltite-parser/tests/diagrams/README.md (spec format), mf-ja-editions-differs.tsv header.
- docs/dialects/compatibility-notes/diagrams.md#micro-focus-diagrams (which books are here).
- Prior work: tasks/done/T0392-mf-23-updates-diagram-versions.md, tasks/done/T0103-mf-2x-partial-open.md.

Rules: the manual page is the evidence; a picture that cannot be read (missing image, GIF only) is recorded as such, not guessed. A family the version does not have needs strict mode to report it at that level (PARTIAL_OPEN) or a known: line with the page. If the grammar must change, the change is a separate commit and needs golden full.

Done: every family names the version or says why not; the version's differs rows settled or explained; overview regenerated (COBALTITE_WRITE_OVERVIEW=1, docs en/zh/ja copied back); compatibility README cell for these versions updated in en/zh/ja if they become complete; diagrams test and manual_pages green on EC2; 0 warnings; committed with the trailer. Box: write code first; record "waiting for box" in the Log when only tests are left (each box start needs the user's approval through the PM).

## Time

- 2026-12-25 06:29 → (open) grammar-engineer

## Log

- 2026-12-25 04:54 pm: created at the user's request (priority high).

## Result

## Notes for others

- 2026-12-25: from T0433 (tasks/T0433-mf23-diagrams.md Result): 2.3/2.3U1/2.3U2 have no missing family; the rest start later with before:. Expect the same pattern for 2.1-2.2U2; re-estimate before starting.
- 2026-12-25 06:28 pm: dispatched, branched from T0433 tip 186112238 (in review). Box is up now (approved round 06:18).
- 2026-12-25 06:33 pm: note: T0433 will add one docs commit on top of 186112238; merge it into this branch before committing.
