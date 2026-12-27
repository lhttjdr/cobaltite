---
id: T0798
title: Micro Focus - values taken at every level although the pages name a version: SSRANGE 2 and 3, COMP-6 3, IDXFORMAT 16; two reasons in messages
state: merged
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.7
actual_min: 26
progress: 100
updated: 2026-12-27
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0798-joined
branch: t0798-joined
depends: [T0396]
claims: [options.rs values, files.rs IDXFORMAT message]
commits: [14aa09c47]
---

## Brief

Items 3, 4, 5 and 7 of the Result of T0396: SSRANGE"3" came with 3.0 (Cumulative Changes 12.0); COMP-6"3" and SSRANGE"2" on the page from 5.0; IDXFORMAT"16" documentary from 6.0; DEFAULTBYTE"255" forbidden from 5.0 only; PROTECT-LINKAGE not supported on UNIX from 5.0. Where no page says when a value came, say so in the message.

## Time

- 2026-12-27 04:36 – 04:41 (5 min)
- 2026-12-27 08:06 – 08:08 (2 min, with the user guide)
- 2026-12-27 08:15 – 08:24 (9 min, after the review)
- 2026-12-27 08:25 – 08:27 (2 min, joined tree and the missing test)
- 2026-12-27 09:31 → 09:55, with T0796 and T0797 runtime-engineer (8 min)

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
- 2026-12-27 08:24: review points 1 to 4 done, needs EC2. The patches are refreshed. Additional commands, before the others:
  - `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`, copy `crates/cobaltite-java/src/Unspecified.java` back, then once without the variable
  - `cargo test --locked --no-fail-fast -p cobaltite-cli --test unspecified`
- 2026-12-27 08:27: T0796, T0797 and T0798 joined on dcab5fcc4 (worktree koopa-rs-t0798-joined, uncommitted), saved as `C:/Users/lhttjdr/.cobaltite/patches/T0796-T0798-joined.patch`; needs EC2. The three old patches are kept and do not have the new test.
  - Both sides kept in directives.toml, the three unspecified-behaviour pages (436 points, UDI 53, counted in the registry) and reference/SHA256SUMS. Compared by file with both sides: the added and removed lines are the same but for those counts and the line numbers of the inventory; no test name of either side is missing.
  - New test for cobol.dir and --directives: `values_from_outside_the_source_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hhbuchcomp09` in guide_directives.rs.
  - Seven rows of the inventory (UDI003, 011, 013, 042, 044, 060, 072) point to an empty line or a brace in dcab5fcc4 already; left as they are.
  - Commands on EC2 for the joined tree, first the two which write (`COBALTITE_WRITE_OPTIONS_DUMP`, `COBALTITE_WRITE_UNSPECIFIED`), then all the others above; `ec2.sh t0798-joined '<command>'`.
- 2026-12-27 10:28 runtime-engineer: joined commit 14aa09c47 on 6f8f33bc9 (tip of batch283, so that the options dump has only our rows). The first run failed in 4 tests: MF:3.0, 4.0, 5.0 and SX2.0 need --rules MF for the storage rules; the guide (en, zh, ja), its test and the two compile cases now name them. Then rules, semantics, interp, java, lint, cli compile (373 programs) and guide_directives green, workspace check without warnings.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Patch `C:/Users/lhttjdr/.cobaltite/patches/T0798.patch` (on T0797.patch). Nothing compiled.

- SSRANGE"3" from 3.0, refused before. SSRANGE"2" before 3.0 is the point UDI073 and COMP-6"3" before 2.2 Update 2 the point UDI074: refused by default, `unguaranteed` takes the value with a warning. Search: `docs/evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6`; IDXFORMAT"16" from 6.0, DEFAULTBYTE"255" below 5.0 and PROTECT-LINKAGE on UNIX from 5.0 with their own reasons (all three were refused before too).
- **Stops programs which run on main today:** a version before 3.0 with SSRANGE"2" or "3", or before 2.2 Update 2 with COMP-6"3". User guide: `docs/using/directives.md#values-which-came-with-a-later-version`.
- Differs from the brief: HRCDRHCDIR6Q of the Visual Studio 2017 books of 3.0 and 4.0 has "2" and "3" already, so "2" is taken from 3.0, not 5.0; GUID-338E190E of 2.2 Update 2 names COMP-6"3", so from there, not 5.0. No page tells when either came; the messages say so.
- On b0bfca94a the patch conflicts in `unspecified/directives.toml` and `docs/{,zh/,ja/}unspecified-behaviour.md` (both sides add points): take both, and add up the count of the points.
- `Unspecified.java` is still that of main: regenerate it.
- `options_dump/hashes.tsv` is still that of main: regenerate it first, or `options::dump` fails.

## Notes for others

### Review

2026-12-27 08:15, reviewer, by reading only; nothing compiled or run. Verdict: **RETURNED**, for SSRANGE"2" and COMP-6"3". The rest is right.

To fix:

1. SSRANGE"2" before 3.0 (`options.rs:855`, `SSRANGE_2_FROM_3_0`) is refused as if it came with 3.0. What is known speaks against that:
   - "What was new in 3.0" says "SSRANGE - this directive now has an additional option (3)" (visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf, and the one of 10.0 from Net Express). Only 3 is new there, and no other list of either book names SSRANGE. So 2 was probably there before.
   - The pages of 2.1 to 2.3 Update 2 list only 1, but so do the Eclipse pages of 3.0 and 4.0, which have 3. Their list does not prove that a value is missing.
   - It is a point which no manual settles: register it (UDI, default refuse, `unguaranteed` takes it, as it does the same as 1 at run time here). The message says that the page lists only 1, and that the list of changes of 3.0 names only 3 as new.
2. COMP-6"3" before 2.2 Update 2: the message itself says that no page tells when 3 came. The same kind of point, not a fixed refusal. From 2.2 Update 2 on it is taken, which is right (GUID-338E190E).
3. Guide `docs/using/directives.md`, en, zh and ja, is wrong for both: "No level of --unspecified accepts the cases of this page: the manuals settle them", "2.3 Update 2 has only SSRANGE"1"", and "If the version is right, your compiler does not have the value". With the points: give the code and the level to set. The same in dialect-versions.md, compatibility/README.md and the tests `values_by_product_...` and `values_which_came_with_a_version_...`.
4. The search is not in docs/evidence: the two books of changes with their sentence, the pages by release, and that the Eclipse pages of 3.0 and 4.0 are older than their product.

Right as they are: SSRANGE"3" from 3.0 on, the versions before refused (the list of changes says so); DEFAULTBYTE"255", IDXFORMAT"16" and PROTECT-LINKAGE on UNIX, checked on the pages of 4.0, 5.0 and 6.0; UDI040 stays for the other platforms.

2026-12-27 08:26, reviewer, second look, by reading only; nothing compiled or run. Verdict: **RETURNED**, for one missing test. All four findings are done.

- To fix: no test gives SSRANGE"2" or COMP-6"3" from outside the source. Every new test uses $SET (`Place::BeforeAll` in options.rs, PART.cbl in guide_directives.rs). Add cobol.dir and `--directives`: refused at the default and at `measured`, taken with the warning at `unguaranteed`; SSRANGE"3" in cobol.dir refused at every level. By reading it works: `Settings::apply_passing` is the one place for all of them, and `run` takes the notices after the analysis.
- In order: UDI073 and UDI074 at all levels by $SET, SSRANGE"3" before 3.0 refused at `unguaranteed` too, the guide and the search record in en, zh and ja, the count of points (417), no clash with UDI070 to UDI072 of b0bfca94a.

2026-12-27 10:30 reviewer, what differs from the passed patch in t0798-joined, by reading only; nothing compiled or run: **PASS**. `--rules MF` with MF:3.0, 4.0, 5.0 and SX2.0 is what a user needs too: `run` has storage rules only at the versions of STORAGE_CHECKED (cobaltite-rules lib.rs), and a project asks the same unless `rules` is given. The guide says so in en, zh and ja, for the command line and cobaltite.toml, and its test runs both.
