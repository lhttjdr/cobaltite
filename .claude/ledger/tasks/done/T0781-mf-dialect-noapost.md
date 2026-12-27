---
id: T0781
title: Micro Focus - DIALECT"MF" before Server Express 4.0 sets NOAPOST, which run refuses as not supported
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0781-noapost
branch: t0781-noapost
depends: [T0777]
claims: [APOST and QUOTE in crates/cobaltite-rules options]
commits: [b0bfca94a]
---

## Brief

Found in T0768 at MF:SX2.2: a valid directive stops the program. Look what APOST, NOAPOST and QUOTE do by version (the figurative constant QUOTE), which are carried out already, and carry out NOAPOST where it names what holds anyway. Run, compiled and Java; docs in en/zh/ja.

## Time

- 2026-12-27 02:55 → 2026-12-27 03:02 runtime-engineer
- 2026-12-27 03:18 → 2026-12-27 03:19 runtime-engineer (after the review)

## Log

- 2026-12-27 01:39 pm: created from the report of T0768.

- 2026-12-27 02:55 pm: dispatched, code first (box off).

- 2026-12-27 03:40 pm: review PASS; waits for the EC2 round.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 04:40 runtime-engineer: tested on EC2 and committed as b0bfca94a (all four tasks). rules, semantics, grammars, cobol, ir, interp, parser; java micro_focus, pointers, unspecified; cli compile, guides, unspecified; golden full 3/3; check without warnings.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Code, tests and docs done, nothing compiled (box off): `patches/T0781.patch` on 138c32b26.

- cyadir of Server Express 2.0 / 2.2 SP1: the list of DIALECT"MF" has NOAPOST and QUOTE. APOST has no NO form there, its opposite and default is QUOTE. So NOAPOST in the list has no effect; by itself it stays refused.
- MF"11" in the same list was the next refusal: the level of the product itself, no effect.
- On EC2: options dump to regenerate (`COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump`; rows with DIALECT"MF"), then `-p cobaltite-rules`, interp micro_focus_dialects, java `quote_with_dialect_mf`, cli compile (dialect-mf-sx22-quote-mf) and guide_copybooks.

After the review, text only (`T0781.patch` refreshed): the reason for MF"11" is corrected in options.rs (comment and test), micro_focus_dialects.rs, dialect-versions.md and evidence/micro-focus.md (en, zh, ja): default MF"10", MF"11" needs EARLY-RELEASE, no effect here as these products are read with the words of level 11.

### Review

2026-12-27 03:20 cobol-reviewer, by reading only: **RETURNED**, for one wrong statement (text only; the code can stay).

- Confirmed. MF"11" is not a default, as `options.rs:1905` ("the level of the product itself"), `options.rs:6907`, `dialect-versions.md:301` and `evidence/micro-focus.md:1111` (zh, ja too) say or imply ("sets the defaults"). cyadir 2.2 SP1, MF: "Default: MF"10"", MF"11" adds the Early Release words, and "It is not possible to set MF"11" unless EARLY-RELEASE has already been set". That it changes nothing here is still right, for another reason: Cobaltite reads these products with the words of level 11 with or without the directive, and DBCS"3" and DBSPACE, which MF"11" sets, are in the list too. Write that reason and the contradiction of the page in the comment and the evidence (en, zh, ja); the docs do not mention the handling of MF"11" at all now.
- Good: NOAPOST. cyadir 2.0 and 2.2 SP1: APOST has no NO form, default QUOTE, "The opposite of this directive is the directive QUOTE"; the table of MF has NOAPOST and QUOTE. The lists in the code are those of the pages, entry by entry (2.2 SP1).
- Good: NOAPOST by itself stays refused, tested in `options.rs` and before the run in `micro_focus_dialects.rs`; APOST before and after the dialect in run, Java and compile; ANS85 still refused with its test.
- Open until the box is up: that no other entry of the list is refused is by reading (NOCOMP, SEG, TERMPAGE, NATIVE, NONESTCALL looked up); `options::dump` to regenerate.

2026-12-27 03:40 cobol-reviewer, second round, by reading only (changes after the findings): **PASS**.

- The reason for MF"11" is right now in `options.rs` (list of DIALECT and its test), `micro_focus_dialects.rs`, `dialect-versions.md` and `evidence/micro-focus.md`, the same in en, zh and ja: not the default, needs EARLY-RELEASE by its page, no difference here because the words of level 11 are read anyway and DBCS"3" and DBSPACE are in the list.
- "Changes nothing" stops being true with T0786: after MF"9" the ignored entry leaves the names cut. Recorded there, to be fixed there.
- Not run: tests and `options::dump`.

## Notes for others

- `run` refuses MF"n" / MFLEVEL"n" / LANGLEVEL"n" given by a program for every n but LANGLEVEL"24" ("not supported: the option MF\"12\""), though the grammar carries out their reserved words (HRCDRHCDIR4E). Valid Micro Focus code stopped; own task.
