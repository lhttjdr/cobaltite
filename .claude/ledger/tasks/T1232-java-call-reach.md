---
id: T1232
title: "Java: a CALL uses the bytes of its arguments, and the rest of the record only as far as the program called reaches"
short: "Java：CALL 只用到的字节（IBM 短记录）"
state: merge-queue
priority: high
size: S
estimate_h: 3
owner: java-engineer
worktree: koopa-rs-t1232
batch: 311
depends: [T0048]
claims: []
progress: 100
actual_min: 186
updated: 2027-01-01 08:01
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Split off T0048 slice 1: review 1, points 1 to 3 (selfcheck/T0048-review-1.md). Until then Java stops as today.
- 2026-12-30 pm: UKC-128 (undefined bytes shown in silence after ON EXCEPTION, Java) belongs here too.
- From T1125: Java still takes marks before CALL (call_forgotten); same rule as in run after T0048.

## Time
- 2026-12-31 14:04 → 14:21 task-investigator (17 min)
- 2026-12-31 14:30 → 14:30 feasibility-checker (26 min)
- 2026-12-31 14:31 → 14:33 task-investigator (2 min, study revised after return)
- 2026-12-31 14:36 → 14:51 internal-designer (15 min)
- 2026-12-31 15:47 → 15:56 internal-designer (9 min)
- 2026-12-31 15:58 → 16:18 internal-designer (20 min)
- 2026-12-31 16:26 → 16:40 internal-designer (14 min)
- 2026-12-31 16:46 → 16:51 internal-designer (5 min)
- 2027-01-01 06:33 → 07:51 java-engineer (78 min)


## Where it stands
- Code committed on t1232 (on batch310 e438ac095a): 13806f41b3 join, 05544b8413 code, f0f3e8be67 one row more. Worktree clean.
- Precheck of 05544b8413 against e438ac095a green; the list of tests-for.py of f0f3e8be67: selfcheck/T1232-logs/suites.log.
- Next: code review. Free for T1184, T1185, T1186, T1295 after its pass. Shared places touched: see Result.

## Log
- 2026-12-31 14:05 task-investigator: read T1232, T0048 study/design/rows/review 1, T1125 study and reviews, T1243/T1149 found.md:121; read crates/cobaltite-ir/src/undefined.rs, checks.rs, cobaltite-java (undefined.rs, looks.rs, calls.rs, repeated.rs, Cobol.java), interp/llvm/native and runtime undefined texts, guides and three_ways differences.
- 2026-12-31 14:20 task-investigator: tried 20 IBM programs of apps/cobaltite-cli/tests/compile and T0048-review/ with target/debug/cobaltite (12-30 12:41, older than T0048 slice 1 and batch 302; Java undefined/CALL code read unchanged) in /tmp/T1232-study: Java stops at first CALL with part of a short record (F is used), refuses used longer parameters at translation (CALL with X, which is shorter than N), shows undefined R2 in silence after ON EXCEPTION; found Java lacks a reach check in a called program (tracks_undefined per program, watched_area refuses parameters) and refuses longer parameters in shared_storage/give/fits.
- 2026-12-31 14:21 task-investigator: study written in studies/T1232.md: 2 pages summary, 6 pages that say Java lacks it, code places in ir/interp/llvm/native/runtime/java/check-lint-graph, neighbours, affected (UKC-128 stops programs that run today; 32 three_ways differences lines go), 10 assumptions, cut A+B+D, estimate 3.5-5 h (was 2 h), 5 decisions. progress 15 (study written; feasibility and design remain).
- 2026-12-31 14:25 pm: study PM decisions: one task with cut A+B+D (lists + reach check fitting sizes; RETURNING marks; longer parameter not refused at translate, share record root), estimate 4.5 h; T1125 stays blocked (its uncommitted code not in main; re-evaluate later); rows UKC 135-180 registered; longer-parameter defined-rest scope per page.
- 2026-12-31 14:30 feasibility-checker (26 min): read worktree t1232 at 46a18a489 (origin/main bf7744ebb touches no relevant path); checked assumptions 1-10 by reading IR/Java/interp/design/tests. Assumption 1 holds (arguments ordered by parameter after repeated::arranged or already in order; zip with parameters); 2 feasible with design care (tracks_undefined/undefined_before/read_by_looks gated per program; add separate reach predicate guarded by can_leave_short(all), bypass watched_area; parameter Areas exist; record end must travel with Area for SAME RECORD AREA/parts); 3 holds only if reach clamps to the argument's record end (Argument::end / record extent, or carried for a passed parameter), not room() (SAME RECORD AREA root can be longer); 4 REFUTED as stated: lifting shared_storage:2663/give:3139/fits:1438 is not enough; shareWith:6545 checkPart and shareFrom:7540 throw when parameter > storage (existing refused_when_run.rs::part_of_linkage_item_shorter_than_the_parameter expects it; MF), characters():6805 throws a different message than beyond_parameter, checkPassed only serves NOBOUND reach and has no item name/offset; longer parameter needs an Area allowed past its storage and use-time beyond_parameter words ("X goes up to byte N, but the program was called with something of M bytes"), for all paths (put/get/text/part/carry), and it reaches MF (UKC-126 longer-mf, refused_when_run) and call-by-item/T1149 cases; 5 REFUTED in part: run's leave defines the RETURNING item on every program return, but Java defines only on copy-back/write; a shared or unused (p.name None) RETURNING item never written keeps marks after call_forgotten_before → Java stops later where run runs; slice B needs explicit defines at return; 6 holds (keep call_forgotten in read_by_looks; reach-check places need read_by_looks only if emitted in look lambdas); 7 holds if new predicate separate from tracks_undefined; 8 holds (exact text_behind + file name from readTo; remove messages.tsv lines 30-32); 9,10 hold. Size: A 1.5-2h, B 0.75-1.25h, D with the above 2.5-4h, docs/tests 1-1.5h → 6-8h, not 4.5h. Verdict: RETURN (D not designable from assumption 4 as stated; re-scope/split D or estimate up).

- 2026-12-31 14:33 task-investigator: study revised per feasibility return: T1232 = A+B (estimate 3 h, A 1.5-2 h, B 0.75-1.25 h), D -> T1295 (3.5 h); assumptions 1-3, 6-10 as feasibility; 4 refuted (shareWith checkPart 6545, shareFrom 7540, characters 6805, checkPassed 6644; MF UKC-126, parts, T1149); 5 refuted in part (leave interp lib.rs:1786-1789; Java adds define on return for p.name None give_returning:3026 and shared-never-written); affected restricted to rows T1232 fixes, messages.tsv lines 30-32 and differences.tsv 32 lines; rows UKC-135-180 to T1232, T1295 needs a range; resubmitting study.
- 2026-12-31 14:35 feasibility-checker: re-checked revised study; return points met (A4 refuted and recorded, D split to T1295, B define-on-return gap recorded, A+B 3 h plausible); PASS study gate; points P1-P12 in selfcheck/T1232-points.md.
- 2026-12-31 16:18 internal-designer: design done (10dd93ffb). Assumption 2 did not hold: a passed-on parameter is a String copy, so it is shared (Sharing::rest). Java R(1:N) shorter than the parameter gives other bytes than run today: fixed in runs with a tracked file by the same sharing, stays without one (UKC-144, for T1295). Rule by hand against the rows: see selfcheck/T1232-logs.
- 2026-12-31 16:40 internal-designer: review 1 (P13 to P15) answered. The sharing of design 1 is dropped: a passed-on parameter gets a second field with a view of the record, R(1:N) a wider copy. can_leave_short takes an iterator. Commit a928b269b, docs tests green, rule by hand against the rows.
- 2026-12-31 16:51 internal-designer: review 2 (P16 to P18) answered: written part checked first, record bytes past the item, recursion told, rows UKC-150 to 156.
- 2027-01-01 06:35 java-engineer: joined batch310. What T1125 answered already: the item of RETURNING (call_forgotten_before in undefined_before, marks off where it gets its value). Open were the lists before the CALL, the reach check and the longer copy of R(1:N). T1135 and T1309 touch none of it. Every rule of the design still fits.
- 2027-01-01 06:52 java-engineer: code compiles; 37 programs of the rows, then 45, right in the three ways; 30 programs of three_ways do not differ any more.
- 2027-01-01 07:18 java-engineer: precheck green (920 s, 85 + 29 + 56 + 2 + 1 tests). `slides` of the design left out: Java refuses each such item before (UKC-167). The fields behind are part of saveFrame, not saved beside arguments_given.

## Result (java-engineer, 2027-01-01)

- **Code** (05544b8413): `undefined.rs` of cobaltite-java has all of it: `carried` (which parameters have the field `behind`), `storage_behind`, `start_after`, `check_behind`, `give_behind`, `text_to_parameter`. Shared places: `call_one` (three lines before `keeps_given = false`, one arm of the arguments), `World` and `Interface` one field each more, `frame_methods` one line, `Cobol.java` `behindFrom`, `usedBehind`, `charactersFrom`, `leftUndefined`. In the IR `can_leave_short` takes an iterator; nothing else but comments.
- **Rows:** UKC-135 to 170 (short_record_cases.txt, 45 programs, `call_cases.rs::short_record_cases`). UKC-157 to 170 are more programs of the same rules, one for each condition. 21 rows of UKC-070 to 134 have java yes now. Of the new ones UKC-149, 165, 167, 170 are java no; UKC-144, 145, 156, 166 are defects of Java which the design leaves, told in the guide.
- **Affected** (Java, IBM mainframe dialects, a file whose records can be shorter): R(1:N) for a longer parameter gives the bytes of the record where it gave spaces; a recursive program which reads a shorter record while a program called holds a part of it and passes it to a longer parameter stops. Both have a line in docs/using/other-results.md. A CALL with a part of a shorter record goes on where it stopped.
- **For T1295:** UKC-144, 145, 156, 165, 166, 170 and the java no of UKC-085 to 089, 092, 093, 096, 099 to 101, 103, 105, 107, 108, 119.

## Result (feasibility-checker, 2026-12-31)

**RETURN.** A and B are sound and designable (A 1.5-2 h; B 0.75-1.25 h after adding the RETURNING define noted below). Slice D as PM cut is not designable from assumption 4 as stated and costs more than 1-1.5 h.

- **Assumption 4 refuted in part:** lifting `shared_storage` (`calls.rs:2663`), `give` (`calls.rs:3139`) and `fits` (`calls.rs:1438`) does not make a longer parameter work. `Area.shareWith` still checks `size <= other.size` (`Cobol.java:6545`, as do the static `shareWith` and `shareFrom` at `:7532/:7540`); `shareFrom` throws `not supported in Java: CALL with a part of an item after which there are only N bytes` (existing test `crates/cobaltite-java/tests/refused_when_run.rs::part_of_linkage_item_shorter_than_the_parameter_hrlhlhclanu045f005_hrlhlhdpf602`, MF). `Area.characters` (`Cobol.java:6805`) throws `a record is used up to byte N of its storage, which has only M bytes`, not run's `beyond_parameter` words; `checkPassed` serves only NOBOUND reach, has no place name and no offset from the parameter's start. A longer parameter needs an Area that may extend past its storage and a use-time check giving run's words (`X goes up to byte N, but the program was called with something of M bytes`) for get/put/text/part/move/carry. This also affects Micro Focus (UKC-126 `undefined-call-longer-mf`), call-by-item programs (`fits` is not track-guarded; T1149's found row), and the guide test `arithmetic_cases.rs:1170`.
- **Assumption 5 refuted in part:** run's `leave` defines the RETURNING item on every program return (`cobaltite-interp/src/lib.rs:1786-1789`). Java defines it only when it copies back (`take_back`/`take_returned` → `put`) or the called program writes shared storage. If the returning parameter is unused (`p.name` is None, `give_returning:3026`) or shared and never written, Java emits no define; after switching to `call_forgotten_before` those marks stay and Java stops later where run runs. Slice B must add a define on return for these paths.
- **Assumption 2 holds with a design condition:** a called program has `tracks_undefined() == false` and `watched_area` refuses parameters (`is_watched` false), so `undefined_before`, `looks.rs` and `read_by_looks` all need a separate reach predicate guarded by `can_leave_short(all irs)` without enabling the rest of undefined tracking; parameter `Area`s exist. The record end must be available to the check: for an own argument use `Argument.end`/record extent, not `room()` (SAME RECORD AREA root may be longer, assumption 3); for a passed parameter, carry the caller's record end (not stored today) or clamp from the root record.
- **Other assumptions:** 1, 6, 7, 8, 9, 10 hold by reading (1: arguments are per-parameter after `repeated::arranged` and otherwise in order, and `call_one` zips them; 6: keep `call_forgotten` in `read_by_looks` for loop fields and add reach places only if emitted in look lambdas; 8: `text_behind` words and `u.file` from `readTo` match, drop the three `messages.tsv` lines).
- **Size:** A 1.5-2 h, B 0.75-1.25 h, D with the above 2.5-4 h, docs/tests/three_ways 1-1.5 h → **6-8 h**, not 4.5 h. Suggested: split D into its own task (T1232 = A+B, 2.5-3.5 h) and re-estimate D; or keep one task at 6-8 h with the Area-bound requirement written into the brief. T1125 order unchanged. No product code changed; worktree clean at 46a18a489; base origin/main bf7744ebb (no changes to relevant files).

## Cases

Rows UKC-135 to 156: situation, expected result and page in `design/unknown-contents.md` ("The rows of Java"). The run column is by the rule of main (read; the binary here is older).

| Id | Java today | Java after | run |
| --- | --- | --- | --- |
| 135, 141, 143 | F is used | run's words | as expected |
| 136 | runs | runs | runs |
| 137 | GH and a space | GHI | GHI |
| 138 | F is used | GHI | GHI |
| 139 | F is used | run's words | stops |
| 140 | G | GH | GH |
| 142 | runs / F is used | runs / run's words | runs / stops |
| 144, 145 | a space for a byte (defect, stays) | the same | the byte |
| 146, 147, 148 | runs | runs | runs |
| 149 | refused when translated | the same | XYZJKL |
| 150, 151 | stops, not within | the same | the same |
| 152 | runs | run's words | stops |
| 153 | F is used at the second CALL | runs | runs |
| 154 | F is used | run's words at the outer CALL | stops |
| 155 | H and spaces | HIJ | HIJ |
| 156 | H and spaces (defect, stays) | the same | HIJ |

Existing rows whose java column becomes yes: UKC-070, 071, 072, 073, 076, 081, 084, 091, 094, 095, 098, 102, 104, 106, 109, 110, 115, 116, 117, 118, 128 (no longer a defect), 130. Every other row stays `no`, with its sentence corrected where "F is used" is told.

## Work list for the code

Files claimed: `crates/cobaltite-java/src/{undefined.rs,calls.rs,Cobol.java}`, `measured_part` in `calls.rs` before the wider copy, `World` where `carried` is kept; `crates/cobaltite-ir/src/undefined.rs` (`can_leave_short` takes an iterator; comments of `call_uses`) and `checks.rs` (comment of `Check::Behind`). No change in `sharing.rs`'s storage decisions or `shared_storage`. T1232 does not wait for T1125 (same hunks: `end_uses` and `call_forgotten` in `undefined_before`; T1125 rebases). Base: main e36e5fc33.

- Tests: `arithmetic_cases.rs:1170` (guide test: Java now as run for K and NOTTHERE), `files_and_calls.rs::undefined_passed_and_released` (UPASSP runs on), new tests for UKC-135 to 156; programs under `apps/cobaltite-cli/tests/compile` with `.shows` where run and compiled are shown too.
- `three_ways/differences.tsv`: the 32 lines "not yet in Java: a CALL ..." go. `three_ways/messages.tsv`: the three lines for "F is used, but READ left it undefined" go; add `java<TAB>what is after <TAB> cannot be called here<TAB>not yet in Java: a longer parameter, for a CALL by a name in an item or by a pointer`.
- `design/cases/unknown-contents.tsv`: rows 135 to 156 (144, 145 and 156 state defect), java column and sentences of 070 to 134.
- Guide `docs/using/other-results.md`, "A CALL with a part of a shorter record", en, zh, ja. The two table rows above it which say "run and compiled programs" become "also Java". The list under "**In Java** none of this holds yet" becomes (en):
  - **In Java** the same holds, but a parameter which the program called uses must not be longer than the item, or than the length written in its reference modification: by a literal the program is refused when it is translated (`CALL with K, which is shorter than B`), and by a name in an item or a pointer the run stops at the `CALL` (`cannot be called here`), also when the rest is filled. Describe the parameter with the length of the argument.
  - **`R(1:N)` with `N` less than the parameter:** the program called gets the bytes of the item behind the `N` characters when `R` is in a record of a file of a dialect of the IBM mainframe, or a parameter. Earlier versions of Java passed spaces there. Java still passes spaces where `run` and compiled programs pass the bytes for an item of WORKING-STORAGE, and for a part of an item of a parameter which goes beyond the item, as `A1(2:N)` with `A2` behind it: give the `CALL` the part with the length of the parameter, `R(1:3)`.

- 2026-12-31 16:52 pm: design PASSED (77ba0758c). Code waits for the push of delivery 306 and for T1125 (undefined.rs, looks.rs). For the engineer: P19 (leave the shared_storage path of CALL 'SUB' USING R(1:N) R as it is); guide text: the bytes of the record, not of the item; R(5:N) past the end of the record gives spaces where run stops: half a sentence.
