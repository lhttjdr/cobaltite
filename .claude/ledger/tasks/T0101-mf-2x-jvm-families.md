---
id: T0101
title: "MF 2.1–2.3: the remaining 18 JVM families (2.x images differ from 3.0, or other/no image)"
owner: grammar-engineer
state: running
priority: high
size: L
estimate_h: 4
actual_min: 0
progress: 45
started: 2026-12-22 01:27
finished:
worktree: ../koopa-rs-t0101-mf-2x-jvm
branch: t0101-mf-2x-jvm
depends: [T0037]
claims: [crates/cobaltite-parser/tests/diagrams (MF JVM specs), diagrams.rs comments, docs/{,zh/,ja/}evidence.md (T0037 section), docs/{,zh/,ja}/syntax-diagrams*]
  - crates/cobaltite-parser/tests/diagrams/mf/** (JVM families)
  - docs/{,zh/,ja/}evidence.md: T0037 section
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: []
updated: 2026-12-22 02:10
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). 17 JVM families whose 2.x images differ from 3.0 and 29 whose pages show another image or none (counts from T0037): give each its 2.x versions or a reasoned before:, with page sources. Missing Wayback captures: record in evidence.md. Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

### PM additions (2026-12-21 23:57): from the T0037 review (tasks/T0037-mf-2x-partial.md, Notes for others)

Also fix in this task: (a) evidence.md en/zh/ja: say that "what 2.1 has, 2.2 to 2.3 keep" is inferred (the Japanese 2.2–2.3 pictures lag the English); (b) stale comments in crates/cobaltite-parser/tests/diagrams.rs lines ~78–79 and the doc comment of `carry_known`; (c) evidence.md: 67 + 17 + 29 = 113 of 85 families — say the groups overlap; (d) the EXTENSION known line can cite the English 2.1 page HRLHLHPDFX11. Claims add: docs/{,zh/,ja/}evidence.md (T0037 section), diagrams.rs comments.

## Time
- 2026-12-22 01:27 → (open) grammar-engineer

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main

- 2026-12-22 01:28 grammar-engineer: started; reading T0037 state, diagrams.rs, mf JVM specs

- 2026-12-22 02:10 grammar-engineer: fetched the 42 JVM pages of ED21..ED23 and VC30 (amc) and hashed the images: 17 families with other bytes in 2.1-2.2U2, 11 with no page in some 2.x, 14+3 on the expression page GUID-CF8F85BD which 2.x does not draw; Wayback CDX of the ED infocenter (16075 GUID captures) has none of the 42 pages or 85 images. Specs written: 15 @2.x transcriptions, 3 version extensions, 21 before: lines (sources: managed pages of ED21, English 2.1 LR, Cumulative Changes VC for VS 10.0 pp. 57,71,79,84,88,91). Progress 45% (research + specs done; tests, PARTIAL_OPEN, docs open). EC2 test next.

## Result

## Notes for others
