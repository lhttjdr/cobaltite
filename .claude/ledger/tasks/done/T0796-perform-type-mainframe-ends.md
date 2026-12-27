---
id: T0796
title: Micro Focus - PERFORM-TYPE with a mainframe type: the end of a section and of its last paragraph are different places from 5.0 on, refused today at every level
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 23
progress: 100
updated: 2026-12-27
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0798-joined
branch: t0798-joined
depends: [T0396]
claims: [performs.rs]
commits: [14aa09c47]
---

## Brief

HRCDRHCDIR53 from 5.0 on and the English rhcdir53 of REUZE 6.0d: different places. The Japanese pages of 2.1 to 4.0 say the same place. Carry out 5.0 and later by the page. For 2.1 to 4.0 look for an English page (docs of the same releases, Net Express and Server Express); if the pages stay in conflict, registered point (default refuse), not a guess. perform_types tests at MF:5.0 and MF:4.0, run and Java.

## Time

- 2026-12-27 04:21 – 04:33 (12 min)
- 2026-12-27 08:01 – 08:04 (3 min)
- 2026-12-27 09:31 → 09:55, with T0797 and T0798 runtime-engineer (8 min)

## Log

- 2026-12-27 04:21 pm: created from the report of T0396.
- 2026-12-27 08:08: code, tests and docs written, needs EC2. The usage limit stopped the work from 04:41 to 08:00.
- Commands on EC2, after the three patches (T0796, T0797, T0798 in this order on main 138c32b26; also apply with --3way on b0bfca94a):
  - `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump`, copy `crates/cobaltite-rules/tests/options_dump/hashes.tsv` back and read its diff (T0798)
  - `cargo check --locked --workspace --tests`
  - `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-semantics` (has manual_pages, dialect_questions, mf_directives)
  - `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus --test micro_focus_dialects --test mf_run_time_directives --test options --test micro_focus_defaults`
  - `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus perform_type_is_refused_hrcdrhcdir53`
  - `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test guide_directives`
  - `cargo test --locked --no-fail-fast -p cobaltite-lint --test lint`
- 2026-12-27 08:24: review point done, the row of the Japanese Server Express 5.0 page is in the evidence table; patch refreshed.
- 2026-12-27 08:27: joined on dcab5fcc4 with T0798, see the Log of T0798.
- 2026-12-27 10:28 runtime-engineer: joined commit 14aa09c47 on 6f8f33bc9 (tip of batch283, so that the options dump has only our rows). The first run failed in 4 tests: MF:3.0, 4.0, 5.0 and SX2.0 need --rules MF for the storage rules; the guide (en, zh, ja), its test and the two compile cases now name them. Then rules, semantics, interp, java, lint, cli compile (373 programs) and guide_directives green, workspace check without warnings.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Patch `C:/Users/lhttjdr/.cobaltite/patches/T0796.patch` (from main 138c32b26). Nothing compiled.

- The refusal is gone. The ends are separate places from Server Express 4.0 SP2 on, the same place up to level 11, NE4.0 and SX4.0SP1. Only accepts more; no program stops which runs today.
- **To check in review: 2.1 to 4.0 are carried out as separate, not as a registered point.** No English page of 2.1 to 4.0 was found. The Japanese sentence of 2.1 to 4.0 is word for word that of the Japanese Server Express 5.1 page, whose English original says separate, and the English pages before and after agree. If that is not enough, a point (UDI073 is free) for 2.1 to 4.0 has to be added.
- NE3.0 to NE4.0 have no page of their own; taken from Server Express before and at 4.0.
- Rule: `Rules::mf_section_ends_with_its_last_paragraph`. Record: `docs/evidence/micro-focus.md#mf-perform-type-section-ends`.
- Three HRCDRHCDIR53 pages (7.0, 8.0, Remote Development Option 1.0) added to `reference/` with checksums, synced to S3.

## Notes for others

### Review

2026-12-27 08:15, reviewer, by reading only; nothing compiled or run. Verdict: **PASS**.

- Both texts are as the author says. The mainframe sentence of the Japanese 2.1, 2.3 Update 2 and 4.0 pages (節の終わりは、その節の最後の段落の終わりと同じ場所とみなされる。) is word for word that of the Japanese Server Express 5.1 page (other-books/t0420/amc-SE51-rhcdir53.htm); the English 5.1 WrapPack 2 page has "a separate point" for these types too. English 4.0 has the same point, 4.0 SP2, the Remote Development Option, 7.0 and 8.0 a separate one. Separate for 2.1 to 4.0 is accepted.
- Expectations walked through for the three programs, as one place and as two, with OSVS, RM and MF: right, the depth of two included. run and compile use the same `Buckets::returning`; Java refuses, with a test.
- Small, does not block: the Japanese page of Server Express 5.0 (amc-SE50-rhcdir53.htm) has no sentence on the section for the mainframe types. The evidence table should say so; 5.0 lies between 4.0 SP2 and 5.1.

2026-12-27 10:30 reviewer, what differs from the passed patch in t0798-joined, by reading only; nothing compiled or run: **PASS**. `--rules MF` with MF:3.0, 4.0, 5.0 and SX2.0 is what a user needs too: `run` has storage rules only at the versions of STORAGE_CHECKED (cobaltite-rules lib.rs), and a project asks the same unless `rules` is given. The two compile cases name it.
