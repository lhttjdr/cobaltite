---
id: T1232
title: "Java: a CALL uses the bytes of its arguments, and the rest of the record only as far as the program called reaches"
short: "Java：CALL 只用到的字节（IBM 短记录）"
state: doing
priority: high
size: S
estimate_h: 3
sprint: 306
depends: [T0048]
claims: []
progress: 25
actual_min: 45
updated: 2026-12-31 14:44
kind: code
phases: [study, design, code, unit]
---

## Brief

Split off T0048 slice 1: review 1, points 1 to 3 (selfcheck/T0048-review-1.md). Until then Java stops as today.
- 2026-12-30 pm: UKC-128 (undefined bytes shown in silence after ON EXCEPTION, Java) belongs here too.
- From T1125: Java still takes marks before CALL (call_forgotten); same rule as in run after T0048.

## Time
- 2026-12-31 14:04 → 14:21 task-investigator (17 min)
- 2026-12-31 14:30 → 14:30 feasibility-checker (26 min)
- 2026-12-31 14:31 → 14:33 task-investigator (2 min, study revised after return)
- 2026-12-31 14:36 → (open) internal-designer


## Where it stands
- Study revised after feasibility RETURN: studies/T1232.md now covers T1232 = A+B (reach check for lengths that fit + RETURNING marks), estimate 3 h; slice D moved to T1295 (3.5 h, depends T1232); B adds a define on return (run's leave, interp lib.rs:1786-1789; Java give_returning:3026 p.name None / shared never written); A4 refuted and recorded.
- No product code changed; trials in /tmp/T1232-study/.
- Next: resubmit study at gate; feasibility pass, then design.

## Log
- 2026-12-31 14:05 task-investigator: read T1232, T0048 study/design/rows/review 1, T1125 study and reviews, T1243/T1149 found.md:121; read crates/cobaltite-ir/src/undefined.rs, checks.rs, cobaltite-java (undefined.rs, looks.rs, calls.rs, repeated.rs, Cobol.java), interp/llvm/native and runtime undefined texts, guides and three_ways differences.
- 2026-12-31 14:20 task-investigator: tried 20 IBM programs of apps/cobaltite-cli/tests/compile and T0048-review/ with target/debug/cobaltite (12-30 12:41, older than T0048 slice 1 and batch 302; Java undefined/CALL code read unchanged) in /tmp/T1232-study: Java stops at first CALL with part of a short record (F is used), refuses used longer parameters at translation (CALL with X, which is shorter than N), shows undefined R2 in silence after ON EXCEPTION; found Java lacks a reach check in a called program (tracks_undefined per program, watched_area refuses parameters) and refuses longer parameters in shared_storage/give/fits.
- 2026-12-31 14:21 task-investigator: study written in studies/T1232.md: 2 pages summary, 6 pages that say Java lacks it, code places in ir/interp/llvm/native/runtime/java/check-lint-graph, neighbours, affected (UKC-128 stops programs that run today; 32 three_ways differences lines go), 10 assumptions, cut A+B+D, estimate 3.5-5 h (was 2 h), 5 decisions. progress 15 (study written; feasibility and design remain).
- 2026-12-31 14:25 pm: study PM decisions: one task with cut A+B+D (lists + reach check fitting sizes; RETURNING marks; longer parameter not refused at translate, share record root), estimate 4.5 h; T1125 stays blocked (its uncommitted code not in main; re-evaluate later); rows UKC 135-180 registered; longer-parameter defined-rest scope per page.
- 2026-12-31 14:30 feasibility-checker (26 min): read worktree t1232 at 46a18a489 (origin/main bf7744ebb touches no relevant path); checked assumptions 1-10 by reading IR/Java/interp/design/tests. Assumption 1 holds (arguments ordered by parameter after repeated::arranged or already in order; zip with parameters); 2 feasible with design care (tracks_undefined/undefined_before/read_by_looks gated per program; add separate reach predicate guarded by can_leave_short(all), bypass watched_area; parameter Areas exist; record end must travel with Area for SAME RECORD AREA/parts); 3 holds only if reach clamps to the argument's record end (Argument::end / record extent, or carried for a passed parameter), not room() (SAME RECORD AREA root can be longer); 4 REFUTED as stated: lifting shared_storage:2663/give:3139/fits:1438 is not enough; shareWith:6545 checkPart and shareFrom:7540 throw when parameter > storage (existing refused_when_run.rs::part_of_linkage_item_shorter_than_the_parameter expects it; MF), characters():6805 throws a different message than beyond_parameter, checkPassed only serves NOBOUND reach and has no item name/offset; longer parameter needs an Area allowed past its storage and use-time beyond_parameter words ("X goes up to byte N, but the program was called with something of M bytes"), for all paths (put/get/text/part/carry), and it reaches MF (UKC-126 longer-mf, refused_when_run) and call-by-item/T1149 cases; 5 REFUTED in part: run's leave defines the RETURNING item on every program return, but Java defines only on copy-back/write; a shared or unused (p.name None) RETURNING item never written keeps marks after call_forgotten_before → Java stops later where run runs; slice B needs explicit defines at return; 6 holds (keep call_forgotten in read_by_looks; reach-check places need read_by_looks only if emitted in look lambdas); 7 holds if new predicate separate from tracks_undefined; 8 holds (exact text_behind + file name from readTo; remove messages.tsv lines 30-32); 9,10 hold. Size: A 1.5-2h, B 0.75-1.25h, D with the above 2.5-4h, docs/tests 1-1.5h → 6-8h, not 4.5h. Verdict: RETURN (D not designable from assumption 4 as stated; re-scope/split D or estimate up).

- 2026-12-31 14:33 task-investigator: study revised per feasibility return: T1232 = A+B (estimate 3 h, A 1.5-2 h, B 0.75-1.25 h), D -> T1295 (3.5 h); assumptions 1-3, 6-10 as feasibility; 4 refuted (shareWith checkPart 6545, shareFrom 7540, characters 6805, checkPassed 6644; MF UKC-126, parts, T1149); 5 refuted in part (leave interp lib.rs:1786-1789; Java adds define on return for p.name None give_returning:3026 and shared-never-written); affected restricted to rows T1232 fixes, messages.tsv lines 30-32 and differences.tsv 32 lines; rows UKC-135-180 to T1232, T1295 needs a range; resubmitting study.
- 2026-12-31 14:35 feasibility-checker: re-checked revised study; return points met (A4 refuted and recorded, D split to T1295, B define-on-return gap recorded, A+B 3 h plausible); PASS study gate; points P1-P12 in selfcheck/T1232-points.md.

## Result (feasibility-checker, 2026-12-31)

**RETURN.** A and B are sound and designable (A 1.5-2 h; B 0.75-1.25 h after adding the RETURNING define noted below). Slice D as PM cut is not designable from assumption 4 as stated and costs more than 1-1.5 h.

- **Assumption 4 refuted in part:** lifting `shared_storage` (`calls.rs:2663`), `give` (`calls.rs:3139`) and `fits` (`calls.rs:1438`) does not make a longer parameter work. `Area.shareWith` still checks `size <= other.size` (`Cobol.java:6545`, as do the static `shareWith` and `shareFrom` at `:7532/:7540`); `shareFrom` throws `not supported in Java: CALL with a part of an item after which there are only N bytes` (existing test `crates/cobaltite-java/tests/refused_when_run.rs::part_of_linkage_item_shorter_than_the_parameter_hrlhlhclanu045f005_hrlhlhdpf602`, MF). `Area.characters` (`Cobol.java:6805`) throws `a record is used up to byte N of its storage, which has only M bytes`, not run's `beyond_parameter` words; `checkPassed` serves only NOBOUND reach, has no place name and no offset from the parameter's start. A longer parameter needs an Area that may extend past its storage and a use-time check giving run's words (`X goes up to byte N, but the program was called with something of M bytes`) for get/put/text/part/move/carry. This also affects Micro Focus (UKC-126 `undefined-call-longer-mf`), call-by-item programs (`fits` is not track-guarded; T1149's found row), and the guide test `arithmetic_cases.rs:1170`.
- **Assumption 5 refuted in part:** run's `leave` defines the RETURNING item on every program return (`cobaltite-interp/src/lib.rs:1786-1789`). Java defines it only when it copies back (`take_back`/`take_returned` → `put`) or the called program writes shared storage. If the returning parameter is unused (`p.name` is None, `give_returning:3026`) or shared and never written, Java emits no define; after switching to `call_forgotten_before` those marks stay and Java stops later where run runs. Slice B must add a define on return for these paths.
- **Assumption 2 holds with a design condition:** a called program has `tracks_undefined() == false` and `watched_area` refuses parameters (`is_watched` false), so `undefined_before`, `looks.rs` and `read_by_looks` all need a separate reach predicate guarded by `can_leave_short(all irs)` without enabling the rest of undefined tracking; parameter `Area`s exist. The record end must be available to the check: for an own argument use `Argument.end`/record extent, not `room()` (SAME RECORD AREA root may be longer, assumption 3); for a passed parameter, carry the caller's record end (not stored today) or clamp from the root record.
- **Other assumptions:** 1, 6, 7, 8, 9, 10 hold by reading (1: arguments are per-parameter after `repeated::arranged` and otherwise in order, and `call_one` zips them; 6: keep `call_forgotten` in `read_by_looks` for loop fields and add reach places only if emitted in look lambdas; 8: `text_behind` words and `u.file` from `readTo` match, drop the three `messages.tsv` lines).
- **Size:** A 1.5-2 h, B 0.75-1.25 h, D with the above 2.5-4 h, docs/tests/three_ways 1-1.5 h → **6-8 h**, not 4.5 h. Suggested: split D into its own task (T1232 = A+B, 2.5-3.5 h) and re-estimate D; or keep one task at 6-8 h with the Area-bound requirement written into the brief. T1125 order unchanged. No product code changed; worktree clean at 46a18a489; base origin/main bf7744ebb (no changes to relevant files).
