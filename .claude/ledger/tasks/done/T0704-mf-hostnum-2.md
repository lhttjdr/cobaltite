---
id: T0704
title: Micro Focus - HOSTNUMMOVE"2" and HOSTNUMCOMPARE"2" as the form without a value
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 57
progress: 100
depends: [T0689, T0690]
started: 2026-12-27 19:01
updated: 2026-12-27 20:43
claims: [crates/cobaltite-rules/src/options.rs]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0704-mf-directives
branch: t0704-mf-directives
---

## Brief

Row a of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). Brings the search record (section 5, en, zh, ja) and the files of C:/Users/lhttjdr/.cobaltite/pending-reference/T0692 into the repo; check first whether the community pages may be stored in a public repo, else cite only.

## Time

- 2026-12-27 19:01 → 19:16 runtime-engineer (without 19:05 to 19:10, which went to T0690)
- 2026-12-27 19:37 → 19:41 runtime-engineer (points of the review)
- 2026-12-27 20:00 → 20:43 runtime-engineer (EC2 run of the whole chain T0697 to T0706)

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.
- 2026-12-27 19:16 runtime-engineer: written, NOT COMPILED. T0704.patch goes from tree 88306ceba to d6a13cbba. HOST-NUMMOVE"2" and HOST-NUMCOMPARE"2" do what the form without a value does; "1" is refused with its reason.
- 2026-12-27 19:16 runtime-engineer: community pages are cited only: none has terms which let them be passed on. The 12 pages are in the ignored folder reference/micro-focus/community of the main checkout, the PDFs in enterprise-developer-7.0-en and web; reference/README.md and SHA256SUMS list them. PM: S3 sync.
- 2026-12-27 19:16 runtime-engineer: rows of hashes.tsv which change, and why: HOSTNUMMOVE"2" (taken), HOSTNUMMOVE"1" and HOSTNUMCOMPARE"1" (own reason), HOSTNUMCOMPARE"2" (new in mf.txt). Not written by hand.
- 2026-12-27 19:16 runtime-engineer: no fact of this task has a place in the format of MF.toml (which values a release has is as before), so the arms stay in options.rs for step 3.
- 2026-12-27 19:45 runtime-engineer: points of the review done, NOT COMPILED: "1" is taken for both directives like the form without a value (decision of the PM); Server Express 2.0 is in the list; docs/evidence tells what thread 2958 says (en, zh, ja).
- 2026-12-27 19:45 runtime-engineer: the three patches renewed on 88306ceba: T0704.patch gives tree d8ca2723f, T0705.patch 77824c078, T0706.patch 79146f76f; applied in this order they give the worktree.
- 2026-12-27 19:45 runtime-engineer: rows of hashes.tsv now: HOSTNUMMOVE"1" and "2" and HOSTNUMCOMPARE"1" (taken), HOSTNUMCOMPARE"2" (new, taken). This replaces the list of 19:16.
- 2026-12-27 20:09 runtime-engineer: EC2, tree ab7047a42: options::dump differs in 196 options. All texts of both trees compared (13.5 million): direct changes only in COBFSTATCONV, HOSTNUMMOVE and HOSTNUMCOMPARE with "1" and "2", COMS85 and DIALECT"ANS85" (13 to 19 and 2.1 to 4.0 only), the mainframe DIALECTs, their lists, and the new field. Every other option differs only after DIALECT"ANS85", which is taken there now. No unexpected row.
- 2026-12-27 20:43 runtime-engineer: union of the lists on EC2 (tree ab7047a42): check 0 warnings; 14 library crates and 14 test targets of the CLI; 3 failures in all, all of them tests and corrected; those three and cobaltite-rules rerun green. Corrected: the compile case takes MF:VC-2.3-U2 (5.0 has no known storage rules); Java refuses each MOVE and comparison with these directives, also of valid numbers (Operation::Fail is not translated), as on main: the test and option-effects.md (en, zh, ja) say so now. The patch has its rows of hashes.tsv; tree 1a539aec0.

- 2026-12-27 21:43 pm: merged with batch 289, main 3d3c97cf4.

## Result

HOST-NUMMOVE and HOST-NUMCOMPARE take "1" and "2" like the form without a value: valid numbers as without them, other characters stop the program. Tests in options.rs, interp, Java and the compile case host-num-2-mf. Tested on EC2.

### To run on EC2 (once, after the three patches; each alone if one fails)

Apply on main 07a061646 + T0697 + T0690-1 + T0690-2 (tree 88306ceba): T0704, T0705, T0706.patch in this order.

1. `cargo check --locked --workspace --tests` (0 new warnings).
2. `cargo test --locked -p cobaltite-rules --lib options::dump` without the write variable: it must fail only for the rows named in the log of the three tasks. Then `COBALTITE_WRITE_OPTIONS_DUMP=1` with the same command, and commit hashes.tsv.
3. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-runtime` (has manual_pages, mf_directives, unspecified).
4. `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus --test micro_focus_dialects --test micro_focus_defaults --test communication`
5. `cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects`
6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test guide_directives --test rules --test detect --test unspecified --test two_runs --test guide_assign --test guide_shells`
7. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus`

## Review

2026-12-27 19:36 reviewer: **RETURNED**. By reading only; nothing compiled.

1. `HOST-NUMCOMPARE"1"`: the reason of the refusal is wrong (options.rs:5075; option-effects.md:668, zh, ja). It says that no book tells which comparisons are affected. cyadir tells it, in each version cited (Object COBOL 4.1, Server Express 1.0 to 2.2 SP1): integer items of USAGE DISPLAY against alphanumeric literals or figurative constants; with ZWB only unsigned items, with NOZWB signed ones too. The sentence below the table of values, so for "1" and "2", adds: "The HOST-NUMCOMPARE directive only affects comparisons where the numeric data item contains nonnumeric data at the time of the comparison".
2. The pages support taking "1" like "2", for both directives. Refusing it is not consistent:
   - HOST-NUMMOVE: cyadir says "Specifying HOST-NUMMOVE with no parameter is the same as specifying HOST-NUMMOVE"1"". The patch takes the form without a value at these versions and refuses "1", which is the same. Of "1" only the result of moving invalid data is not told, and that MOVE stops the program in any case.
   - HOST-NUMCOMPARE: by the sentence in point 1, valid numbers compare as without it, and the others stop the program.
   - So: take "1", change the tests in options.rs, mf_directives.rs and interp (valid and invalid number with "1"), the docs, and the list of expected rows. If the PM keeps the refusal of row a, points 1 and 3 are still to be done, and the doc has to say why the form without a value is taken.
3. The sentence about the form without a value is also in cyadir of Server Express 2.0, not only 2.0.11 SP1 and 2.2 SP1 (comment before options.rs:5070; option-effects.md:669, zh, ja).
4. docs/evidence/micro-focus.md#mf-entcobol-directives says that thread 2958 tells something, but not what: without a value HOST-NUMCOMPARE is "1" in Object COBOL, and as NOHOST-NUMCOMPARE in Server Express. Add it (en, zh, ja).

Right: "2" in all versions; the refusals are reached in run, compiled and Java tests; no registered point, so no level to test; community pages are only cited, and reference/ is ignored by git except README.md and SHA256SUMS; the inventory changes only line numbers. No compile error found.
Expected rows of hashes.tsv: the four named are right for the patch as it is. With point 2 the rows of "1" change to taken.

2026-12-27 19:48 reviewer, second look (tree d8ca2723f): **PASS**. By reading only; nothing compiled. Points 1 to 4 are done. "1" is taken for both directives, with tests for a valid and an invalid number in interp, HOST-NUMMOVE also in Java, and the values in options.rs and mf_directives.rs; "3" is still refused.
