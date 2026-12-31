---
id: T1155
title: Registered points that reach most programs: UAR012 (SQRT, MEAN), UXJ001, USQ081
short: 影响面大的未定点
state: running
priority: high
size: S
estimate_h: 4
actual_min: 138
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1155
branch: t1155
depends: []
claims: []
progress: 70
batch: 303
updated: 2026-12-31 08:18
---

## Brief

From studies/T0964.md, decision 5: a study of each, whether a page or a vendor example settles or narrows it.

## Log
- 2026-12-30 13:14 manual-researcher: study of the points in studies/points-2026-12-30.md (results, pages, decisions D1 to D5). No code.
- 2026-12-31 06:05 task-investigator: loop 0 study begins; read T0964, points-2026-12-30, registry (arithmetic.toml UAR012, markup.toml UXJ001, sql.toml USQ081), pages in reference/ and the code places; trials with the 12-30 binary in /tmp/T1155. progress 10% (study started).
- 2026-12-31 06:10 task-investigator: studies/T1155.md written (80 lines, 8 sections); pages verified in reference/ (UAR012 representation 0POvd.../HRLHLHCLANU038; UXJ001 acp/gla/mki; USQ081 vid/dbhost/BKDBDBHOSTS009); run, Java and compiled trials in /tmp/T1155; cut into three S/M slices 2-2.5, 1.5-2, 1.5-2 h (estimate 4 h too low); 8 decisions D1-D8; gate submitted. progress 100% (study written).
- 2026-12-31 06:24 feasibility-checker: study RETURN (gates.tsv); "Checked" added to studies/T1155.md (A1 proved; A2 refuted in part: Exact::quotient stops at 38 decimals, MEAN(0 0 1) gives 38 threes not 40, needs Forty register + 39 cut; A4 bigger than stated: no COMP-2 function result in the expression model, D1(a) is UAR001 work; A6 refuted in part: document scan refuses CDATA/comment `&` today, parser must decide; A9 incomplete: given_back/answer.sets path and Answer.rows plumbing; A10 open: new pool image untried). R1: 0POvd... covers every numeric function; SUM of 11 38-digit items gives 40 digits at MF today. R2: Table 2 settles `&#` (national-character events); UXJ001 retired, refusal only as "not yet" (XML-NTEXT refused for MF). R3: MF undeclared `&` is UXJ023 not UXJ005/UXJ041. R4: told places execution.md en/zh/ja, evidence micro-focus.md, Unspecified.java regeneration, strings_cases, design rows. R5: USQ081 given_back path + Answer plumbing. R6: is_approximate drives IBM float; add MF-only predicate. R7: check JSON diagnostics. D1(b), D2(a), D3(a), D4(a-as-not-yet) or own task, D5(a), D6(a), D7(a), D8(a); estimates 6.5-9 h total. Points P1-P12 in selfcheck/T1155-points.md.
- 2026-12-31 07:20 task-investigator: study revised for R1-R7 and PM decisions D1(b), D2(a), D3(a), D4(a), D5(a), D6(a), D7(a), D8(a); A2/A3/A4/A6/A9 corrected from Checked; R1 new point D9; R2/R3 UXJ001 retired, `&#` unregistered "not yet", UXJ023; R4/R7 told places, Unspecified.java, check JSON; R5 two ODBC paths + Answer plumbing + indicated_length -2; estimates 2.5-3.5 / 2-2.5 / 2-3.5 h = 6.5-9 h; gate resubmitted for study review.
- 2026-12-31 07:23 feasibility-checker: study round 2 PASS (gates.tsv); "Second look" added to studies/T1155.md: R1-R7 and D1(b)-D9 in the study, A2/A3/A4/A6/A9 corrected, A10 open; slice 1 can be designed alone (2.5-3.5 h). Note for design: trig refusal is a not-implemented refusal, not a UAR012 value; row-id range to register in row-ids.md.
- 2026-12-31 07:43 internal-designer: slice 1 design submitted; branch t1155 fast-forwarded from 6ff4e4089 to 00b081d2e; commit f6eafee40 (design/strings-functions.md, design/move-arithmetic.md, design/cases/strings-functions.tsv STF-132/133/134/135/144/145/146/147, new design/cases/unspecified-arithmetic.tsv UAR-041..053); matrix 29 rows, proof whole P1-P12, rule-against-rows.log + today.log; docs design_cases 5/5 docs_contents 3/3 manual_pages 3/3; gate submitted. Note P1 parenthetical: MEAN(0 0 1) 39 threes gives 0.1000 (01000), not 0.0100 (that is 40 digits before the 39 cut); design and log state 0.1000. progress 70% (study+design done; code+unit remain).
- 2026-12-31 08:13 internal-designer: design returned round 2 (3 findings on the new exact-function point: Form width cap, expected value wrong, STF-145 row); PM decision drops the point and STF-397 from slice 1 (exact functions over 39 digits stay a separate task); fixed in efcb991dd; docs 11/11; proof whole; resubmitted.
- 2026-12-31 08:03 internal-designer: design returned with 13 findings; fixed in 78dfb2e98: MIDRANGE 5.0000, UAR-046 STF-148 extended, UAR028 new point (default refuse, unguaranteed cut 39, STF-397), Java mf methods details (fortyQuotient pv, checks, RANDOM wrap, mf* choice), Forty::result rule, arithmetic.toml searched/old MEAN, RANDOM words test, inventory one message, docs/translation/java + semantic-rules + guide changed table/SINE test, proof lines, matrix check/lint/graph levels (33 rows); docs 11/11; resubmitted. PM correction: rows renumbered UAR-041..053 (point code UAR028 kept; row-ids.md), STF-397 registered in row-ids.md; commit b08a783c1 on t1155; resubmitted 08:06.

- 2026-12-31 08:28 runtime-engineer: code slice 1 written: Forty::result and 39-digit cut in calls.rs (is_approximate_decimal/is_untold_approximation/is_trigonometric; is_approximate unchanged); ir/functions.rs trig refusal every level, UAR012 for ten functions with new wording and RANDOM its own; Java Cobol.thirtyNine, Functions.mf* methods, functions.rs approximated; registry UAR012 39-digits/what/searched/why, inventory, Unspecified.java, docs en/zh/ja (guide, translation/java, semantic-rules, unspecified-behaviour, compatibility, evidence), strings_cases.txt STF-132..148, micro_focus/check_for/strings_dialects/strings_cases tests; compiled; pool tests queued on i-07b1f5893076ae67f; progress 75% (code written, tests not yet run).
- 2026-12-31 09:06 runtime-engineer: pool results: runtime forty 3/3 (after fixing test expectation 15000), micro_focus 3/3, gnucobol approximations 1/1, java unspecified 2/2, strings_cases STF-132..148 8/8 (compiled and Java; after fixing STF-148 to keep e pic -99 and add m -(5)9.9(4)), guide UAR012 1/1 (after adding [source] dialect = "mf" to the cobaltite.toml of the guide), strings_dialects fixed rposition block selection; check_for fixed assertion to line 7 not text "MEAN"; rerun running; progress 85% (tests green for core rows).
- 2026-12-31 09:12 runtime-engineer: gap found in check --for UAR-053: accepted notices of a lowering which also has an error were dropped (lower_as returned Err without the lowerer notices); fixed at the source: lower_debugging_noting/lower_suite_noting return the accepted notices of failed programs (ir/lower.rs, ir/lib.rs), run.rs::each reports them on Err so check --for at UAR012=unguaranteed has the SQRT warning beside SIN not-executable; reader proof line added; check_for rerun queued; progress 88%.
- 2026-12-31 09:34 runtime-engineer: commit 451debbef on t1155 (based on merge 7a6e4b99b of origin/next d1f24ca23 into design tip 8474d0433); design/cases/unspecified-arithmetic.tsv UAR-047 compiled/java cells to read (the named micro_focus test is run-only; shared lowering), precheck notes clean locally; check_for rerun green 1/1 after reporting accepted notices beside an error; precheck.sh d1f24ca23 running in pool from 09:38 (commit ok, text ok, check ok, clippy ok, rules ok, results ok, tests running).
- 2026-12-31 10:08 runtime-engineer: first precheck on 451debbef (base d1f24ca23): commit ok, text ok, check ok (131 s), clippy ok (63 s), rules ok (29 s), results ok (407 s), tests FAILED (474 s) only the_table_has_the_cases: STF-148 title had 5 pages and design/cases/strings-functions.tsv 8 (the new 70U/V/W); fixed title in strings_cases.txt commit 618204020; docs 5/3/3 green; correction precheck queued (pool Spot machines were ended between runs; retried).
## Time
- 2026-12-31 05:56 → 06:10 task-investigator (14 min)
- 2026-12-31 06:11 → 06:24 feasibility-checker (13 min)
- 2026-12-31 07:20 → 07:23 feasibility-checker (3 min)
- 2026-12-31 06:24 → 07:20 task-investigator (56 min)
- 2026-12-31 07:24 → 07:43 internal-designer (19 min)
- 2026-12-31 07:43 → 08:03 internal-designer (20 min)
- 2026-12-31 08:03 → 08:06 internal-designer (3 min)
- 2026-12-31 08:06 → 08:13 internal-designer (7 min)
- 2026-12-31 08:13 → 08:17 internal-designer (4 min)
- 2026-12-31 08:18 → (open) runtime-engineer

## Result
- Design round 4: four stale proof lines fixed (12 exact SUM unchanged, 22 no form>39 wrapper, 28 cut condition/ids/Forty typo, 36 cause) and second cause line added; guide plan now says exact functions over 39 digits are "not yet" decided with the reason (docs conclusions only); commit 8474d0433 on t1155; docs 11/11; proof whole; resubmitted 08:17.
- Design round 3 (PM decision): UAR028 and STF-397 dropped from slice 1 (exact functions over 39 digits unchanged, separate task); slice 1 is UAR012 only: MEAN/MEDIAN/MIDRANGE 39-digit cut, 10 approximations UAR012=39-digits, trig refused every level, Java/guides; rows UAR-041..047,049..053 (12), STF-146/148 extended, STF-145 restored unchanged; matrix/proof/logs cleaned; commit efcb991dd on t1155; docs 11/11; proof whole (37 lines + cause); resubmitted 08:13.
- Design round 2, commit 78dfb2e98 on t1155: 13 findings fixed (MIDRANGE 5.0000, STF-148 extended, Java mf methods including fortyQuotient/validity/RANDOM wrap, docs/translation/java and semantic-rules plans, guide changed table and SINE test, registry searched/what, RANDOM words test, inventory one message, proof lines, matrix check/lint/graph levels); its addition of an exact-function point was dropped in round 3.
- Design round 1 (UAR012 without COMP-2 trig), commit f6eafee40 on t1155 (base 00b081d2e): MEAN/MEDIAN/MIDRANGE settled with 39-digit decimal result computed in the 40-digit register (Forty) and cut at 39; ten UAR012 functions (SQRT, LOG, LOG10, EXP, EXP10, VARIANCE, STANDARD-DEVIATION, ANNUITY, PRESENT-VALUE, RANDOM) refused default/measured, accepted at unguaranteed with value 39-digits and warning; SIN/COS/TAN/ASIN/ACOS/ATAN refused at every level (COMP-2, not implemented; UAR012=unguaranteed trig programs stop); COMP-2 argument unchanged (UAR001); exact functions over 39 digits as UAR028 (default refuse, unguaranteed cut 39; UAR-048 refused); is_approximate not narrowed (is_approximate_decimal, is_untold_approximation, is_trigonometric); Java mf methods and Cobol.thirtyNine; guide section + docs/evidence/inventory/compatibility plan in design page. UAR-041..053, STF rows updated, probes (mean 1/3 -> 0.1000, sqrt2 ...856, annuity 01000, variance 01000, present-value 00100). Proof whole.
- studies/T1155.md revised after R1-R7 and PM decisions D1(b), D2(a), D3(a), D4(a), D5(a), D6(a), D7(a), D8(a): A2 refuted in part (Exact::quotient 38 decimals; 39-digit result needs Forty intermediates + 39-digit cut in Rust and Java), A3/R6 is_approximate kept for IBM/GC float with an MF-only predicate, A4/D1(b) no COMP-2 function result (trig refused at every level; `UAR012=unguaranteed` trig programs stop, Affected + guide), A6/R2/R3 parser decides references; UXJ001 settled and retired, `&#` refused as unregistered "not yet" with XML-NTEXT limit, MF undeclared `&` is UXJ023, CDATA/comment `&` runs; A9/R5 USQ081 two paths (`put_row`, `given_back`/`answer.sets`) and `Answer.rows` plumbing, `indicated_length` -2; R1 exact functions over 39 digits new point (D9); R4/R7 told places, check JSON, `Unspecified.java` regeneration; A10 new pool image untried. Slices 2.5-3.5, 2-2.5, 2-3.5 h (6.5-9 h total); gate resubmitted.

## Notes for others
- 2026-12-30 pm: section 1 (MEAN, MEDIAN, MIDRANGE, UXJ001) and 2 (UAR012 trigonometric) of studies/points-2026-12-30.md; D2: the refusal stays, unguaranteed with 39 digits.
