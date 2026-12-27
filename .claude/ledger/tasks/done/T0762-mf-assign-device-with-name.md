---
id: T0762
title: Micro Focus - ASSIGN TO DISK, KEYBOARD or DISPLAY followed by a name is refused, though the keyword is then ignored
state: merged
updated: 2026-12-27 01:16
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0721-printer-unix
branch: t0755-assign-names
commits: [a312588a9, cbabbc7de]
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 56
progress: 100
depends: [T0755]
---

## Brief

HRLHLHPDF209 says the keyword is ignored when a name follows. Valid code is refused. Run, compiled and Java, by version; with ASSIGN"EXTERNAL" and "DYNAMIC"; several names (T0755). Worktree koopa-rs-t0721-printer-unix, patch of its own on T0755.

## Time

- 2026-12-26 20:24 → 2026-12-26 20:43 runtime-engineer (with the returns of T0755 and T0639)
- 2026-12-26 20:50 → 2026-12-26 21:07 runtime-engineer (return of the review)
- 2026-12-26 21:07 → 2026-12-26 21:09 runtime-engineer (user guide)
- 2026-12-27 00:34 → 2026-12-27 00:38 runtime-engineer (guide examples, with T0755)
- 2026-12-27 00:45 → 2026-12-27 01:16 runtime-engineer (EC2, T0755 and T0762 together, half each)

## Log

- 2026-12-26 20:24 pm: created from the report of T0755.
- 2026-12-26 20:43 runtime-engineer: returns of T0755 and T0639 done first (T0755.patch), then code, tests and docs of this task; blocked: needs EC2.
- 2026-12-26 21:07 runtime-engineer: the three points of the review done, T0762.patch refreshed; blocked: needs EC2.

- 2026-12-26 21:09 runtime-engineer: user guide: section "ASSIGN" of docs/using/input/README.md (en, zh, ja), "A device before the name" with UFI029; both patches refreshed, they apply in order on 3a48bace3.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Patch C:/Users/lhttjdr/.cobaltite/patches/T0762.patch, on top of T0755.patch (refreshed: user guide). 38 files. Nothing compiled or tested; only the syntax read by rustfmt. The worktree has both, uncommitted.

- DISK, DISK FILE, FILE, KEYBOARD and DISPLAY before a name are ignored, also after EXTERNAL and DYNAMIC; there PRINTER too (HRLHLHPDF209, lrpdf2). The organization is that of the other clauses and SEQUENTIAL.
- UFI029: KEYBOARD and DISPLAY with a name in OC4.1, SX2.0, SX2.2, SX4.0SP1, SX4.0SP2, SX5.0 and levels 10 and 11. More versions than the task named: the mirror has prdevc of Server Express 2.2, 4.0 SP1, 5.0 and 5.1 (15.2.3, the same text), now in reference/. Refused by default, line sequential at unguaranteed; not asked with ORGANIZATION LINE SEQUENTIAL or SEQUENTIAL"LINE". Rule: Rules::mf_console_devices_disagree of cobaltite-rules.
- Neither page: before 3.2 as 3.2, levels 13 and 14 by lhpdf209 of REUZE 6.0d, 15 as 14; level 12 alone stands for NE5.1, so ignored.
- `ASSIGN TO N OF G` in strict mode: RM (p. 80 of the Language Reference 12 says it of the clause), ACU (pp. 4-26, 5-11) and Fujitsu (pp. 116, 27) by their general rule on qualification; Hitachi excluded, no page here. One test for all of them.
- Sort files: format 5, HRLHLHPDF210IMG of HRLHLHPDF209, has no device; named in the test, the code and the docs.
- Refused: KEYBOARD, DISPLAY, FILE for relative or indexed files, any device for a sort file, a qualifier after EXTERNAL (BKFHFHNAMES006), UFI026 with ASSIGN"EXTERNAL".
- The item of ASSIGN TO DYNAMIC is resolved with ASSIGN"EXTERNAL" too (no test of its own).
- reference/: 4 new pages with sources.tsv and SHA256SUMS lines, besides the 15 pages of 12.0. Not yet in the S3 backup.

### Review

2026-12-26 reviewer: RETURN, T0762.patch on T0755.patch on 3a48bace3, by reading only; nothing compiled, no compile error seen.

1. crates/cobaltite-ir/src/files.rs, describe_file (Device::Console): KEYBOARD or DISPLAY with a name makes the file line sequential in every version, without a notice, even with ORGANIZATION SEQUENTIAL written. The pages do not settle that:
   - Only prdevc of Object COBOL 4.1, Server Express 2.0 and 4.0 SP2 has it, of "the standard input device ... treated as a file". A search of the HTML manuals in reference/micro-focus for the two words found no such page of another version.
   - HRLHLHPDF209 (2.1 to 11.0) and lrpdf2 of the first two say of a name after the word "that keyword is ignored", and that without ORGANIZATION the file is sequential.
   - PRINTER is no proof: that it holds with a name has pages of its own (HHFLCHFILE0F, BKFHFHORGSS006).
   The readings give other bytes ("AB  " or "AB" and a line feed). Neither should be taken silently: make it a registered point, refused by default, with one reading for unguaranteed (line sequential is the one with a page). With ORGANIZATION LINE SEQUENTIAL both agree: accept. Test the default and a non-default level, in Java and compiled too; correct the docs, which say "inferred".
2. crates/cobaltite-grammars/kg/Cobol.kg, assignToClause: strict mode of ACU, RM, FUJITSU and HITACHI now takes ASSIGN TO N OF G too, with no page named and no test (the test has MF, GC and IBM). Name the pages or exclude them, and test each.

In order: the qualifier is optional after a name and no clause that can follow starts with OF or IN, so no other form should parse otherwise (golden full has to show it); DISK is ignored as every page says; UFI026 refused at every level, see T0755; en, zh and ja; the SHA256SUMS lines are those of the 15 pages and sources.tsv, and all 16 sums are right.
Not checked: the format drawing for sort files, on which the refusal of a device for a sort file rests.
- 2026-12-26 20:50 pm: review RETURN, sent. Decided by version: ignored where HRLHLHPDF209 says so, UFI029 where prdevc of the same version disagrees.
- 2026-12-26 21:07 pm: second review started; user guide section asked for.
- 2026-12-26 21:10 pm: user guide section ASSIGN written; join with T0759 at the merge; count the points in unspecified-behaviour.md once.

2026-12-26 reviewer, second pass, T0762.patch of 21:09 on T0755.patch of 21:09, by reading: PASS. No compile error seen. T0755.patch changed too, only in docs/using/input/README.md (en, zh, ja: the section ASSIGN); that is read here as well.

- UFI029: prdevc 15.2.3 of Server Express 2.2, 4.0 SP1, 5.0 and 5.1 has the same sentence, "KEYBOARD は、標準入力デバイスを行順編成の…", so the wider list is right. Level 10 stands for Object COBOL 4.1 and level 11 for Server Express 2.2. Tested at the default, measured and unguaranteed in the interpreter, at the default and unguaranteed in Java and compiled, and for every release in releases.rs.
- Nearest version: right. All language references found say "ignored", and only prdevc speaks against it, so a version without prdevc has nothing against the word being ignored. For 13 and 14 there is a page after all: reuze-developer-6.0d/lr/lhpdf209.htm has the sentence. Name it in the docs in place of the inference.
- Strict mode: enough. RM says it of the ASSIGN clause itself; ACU (p. 4-26, a data item; p. 5-11, rule 2 of qualification) and Fujitsu (p. 116; the same rule on p. 27) by a general rule with no exception for ASSIGN. IBM and Hitachi object, tested.
- Guide: who is affected, message, what to set and an example, for UFI026 and UFI029, in three languages.
- All 24 SHA256SUMS lines match the files.
Small, not blocking: the comment of a_name_after_a_device_in_assign_hrlhlhpdf209 in crates/cobaltite-java/tests/micro_focus.rs still says the file "is line sequential with the last two (15.2.3 of prdevc)", against the test below it.
- 2026-12-26 21:14 pm: second review PASS; waits for the EC2 round.
- 2026-12-27 00:35 pm: guide examples to correct (--rules MF, --project .); sent to the author.
- 2026-12-27 00:38 runtime-engineer: comment of the Java test and REUZE lhpdf209 for levels 13 and 14 done; guide UFI029: --rules MF, [source] with rules, --project .; its examples run by guide_assign.rs. T0762.patch refreshed (39 files); T0755 then T0762 on 3a48bace3 give the tree of the worktree. Nothing compiled. EC2 besides: `-p cobaltite-cli --test guide_assign --test unspecified`. The guide test of T0759 reads only its own two subsections, not these: at the merge both tests are needed.
- 2026-12-27 00:38 pm: guide examples corrected, own test guide_assign.rs; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 01:16 runtime-engineer: tested on EC2, commit cbabbc7de. Compile error fixed (rules of the program, not RunRules). Final state: check 0 warnings, all related tests green, golden full 3/3; failing tests of the first run corrected and run again. Behaviour as reviewed. Guide UFI029: a program which writes lines also needs `platform` in a rule file, so the examples have unix.toml in place of --rules MF alone.
- 2026-12-27 01:16 pm: committed, tests green; short re-review of what changed.

2026-12-27 reviewer, commits a312588a9 and cbabbc7de against the reviewed patches, by reading: PASS. The guide with unix.toml says the same in en, zh and ja, and guide_assign.rs runs its examples and compares the three pages. The rest that changed is in order: UFI029 asks the version of the program's settings, so --rules does not hide it; levels 13 and 14 cite lhpdf209 of REUZE Developer 6.0d; the Java comment; two rows in hashes.tsv, both of empty values of PRINT-EXT and ASSIGN-PRINTER.
- 2026-12-27 01:18 pm: re-review PASS.
