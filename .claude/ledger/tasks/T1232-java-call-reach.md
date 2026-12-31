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
progress: 40
actual_min: 89
updated: 2026-12-31 16:18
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
- 2026-12-31 14:36 → 14:51 internal-designer (15 min)
- 2026-12-31 15:47 → 15:56 internal-designer (9 min)
- 2026-12-31 15:58 → 16:18 internal-designer (20 min)


## Where it stands
- Design committed on t1232: 10dd93ffb (design/unknown-contents.md "In Java", rows UKC-135 to 144), on main e36e5fc33. Matrix, proof, log in selfcheck/T1232-*.
- No product code. "## Cases

Rows UKC-135 to 149: situation, expected result and page in `design/unknown-contents.md` ("The rows of Java"). The run column is by the rule of main (read; the binary here is older).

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

Existing rows whose java column becomes yes: UKC-070, 071, 072, 073, 076, 081, 084, 091, 094, 095, 098, 102, 104, 106, 109, 110, 115, 116, 117, 118, 128 (no longer a defect), 130. Every other row stays `no`, with its sentence corrected where "F is used" is told.

One more row for the code, its number after 149: a program which is CALLed first with an argument of a short record and then with an item of WORKING-STORAGE and passes it on: the second CALL runs (the field `behind` is set to null).

## Work list for the code

Files claimed: `crates/cobaltite-java/src/{undefined.rs,calls.rs,Cobol.java}`, `texts.rs` (`bounds`), `World` where `carried` is kept; `crates/cobaltite-ir/src/undefined.rs` (`can_leave_short` takes an iterator; comments of `call_uses`) and `checks.rs` (comment of `Check::Behind`). No change in `sharing.rs`'s storage decisions or `shared_storage`. T1232 does not wait for T1125 (same hunks: `end_uses` and `call_forgotten` in `undefined_before`; T1125 rebases). Base: main e36e5fc33.

- Tests: `arithmetic_cases.rs:1170` (guide test: Java now as run for K and NOTTHERE), `files_and_calls.rs::undefined_passed_and_released` (UPASSP runs on), new tests for UKC-135 to 149 and the row above; programs under `apps/cobaltite-cli/tests/compile` with `.shows` where run and compiled are shown too.
- `three_ways/differences.tsv`: the 32 lines "not yet in Java: a CALL ..." go. `three_ways/messages.tsv`: the three lines for "F is used, but READ left it undefined" go; add `java<TAB>what is after <TAB> cannot be called here<TAB>not yet in Java: a longer parameter, for a CALL by a name in an item or by a pointer`.
- `design/cases/unknown-contents.tsv`: rows 135 to 149 (144 and 145 state defect), java column and sentences of 070 to 134.
- Guide `docs/using/other-results.md`, "A CALL with a part of a shorter record", en, zh, ja. The two table rows above it which say "run and compiled programs" become "also Java". The list under "**In Java** none of this holds yet" becomes (en):
  - **In Java** the same holds, but a parameter which the program called uses must not be longer than the item, or than the length written in its reference modification: by a literal the program is refused when it is translated (`CALL with K, which is shorter than B`), and by a name in an item or a pointer the run stops at the `CALL` (`cannot be called here`), also when the rest is filled. Describe the parameter with the length of the argument.
  - **`R(1:N)` with `N` less than the parameter:** the program called gets the bytes of the item behind the `N` characters when `R` is in a record of a file of a dialect of the IBM mainframe, or a parameter. Earlier versions of Java passed spaces there. Otherwise, as for an item of WORKING-STORAGE, Java still passes spaces where `run` and compiled programs pass the bytes: give the `CALL` the part with the length of the parameter, `R(1:3)`.

## Result (feasibility-checker, 2026-12-31)

**RETURN.** A and B are sound and designable (A 1.5-2 h; B 0.75-1.25 h after adding the RETURNING define noted below). Slice D as PM cut is not designable from assumption 4 as stated and costs more than 1-1.5 h.

- **Assumption 4 refuted in part:** lifting `shared_storage` (`calls.rs:2663`), `give` (`calls.rs:3139`) and `fits` (`calls.rs:1438`) does not make a longer parameter work. `Area.shareWith` still checks `size <= other.size` (`Cobol.java:6545`, as do the static `shareWith` and `shareFrom` at `:7532/:7540`); `shareFrom` throws `not supported in Java: CALL with a part of an item after which there are only N bytes` (existing test `crates/cobaltite-java/tests/refused_when_run.rs::part_of_linkage_item_shorter_than_the_parameter_hrlhlhclanu045f005_hrlhlhdpf602`, MF). `Area.characters` (`Cobol.java:6805`) throws `a record is used up to byte N of its storage, which has only M bytes`, not run's `beyond_parameter` words; `checkPassed` serves only NOBOUND reach, has no place name and no offset from the parameter's start. A longer parameter needs an Area that may extend past its storage and a use-time check giving run's words (`X goes up to byte N, but the program was called with something of M bytes`) for get/put/text/part/move/carry. This also affects Micro Focus (UKC-126 `undefined-call-longer-mf`), call-by-item programs (`fits` is not track-guarded; T1149's found row), and the guide test `arithmetic_cases.rs:1170`.
- **Assumption 5 refuted in part:** run's `leave` defines the RETURNING item on every program return (`cobaltite-interp/src/lib.rs:1786-1789`). Java defines it only when it copies back (`take_back`/`take_returned` → `put`) or the called program writes shared storage. If the returning parameter is unused (`p.name` is None, `give_returning:3026`) or shared and never written, Java emits no define; after switching to `call_forgotten_before` those marks stay and Java stops later where run runs. Slice B must add a define on return for these paths.
- **Assumption 2 holds with a design condition:** a called program has `tracks_undefined() == false` and `watched_area` refuses parameters (`is_watched` false), so `undefined_before`, `looks.rs` and `read_by_looks` all need a separate reach predicate guarded by `can_leave_short(all irs)` without enabling the rest of undefined tracking; parameter `Area`s exist. The record end must be available to the check: for an own argument use `Argument.end`/record extent, not `room()` (SAME RECORD AREA root may be longer, assumption 3); for a passed parameter, carry the caller's record end (not stored today) or clamp from the root record.
- **Other assumptions:** 1, 6, 7, 8, 9, 10 hold by reading (1: arguments are per-parameter after `repeated::arranged` and otherwise in order, and `call_one` zips them; 6: keep `call_forgotten` in `read_by_looks` for loop fields and add reach places only if emitted in look lambdas; 8: `text_behind` words and `u.file` from `readTo` match, drop the three `messages.tsv` lines).
- **Size:** A 1.5-2 h, B 0.75-1.25 h, D with the above 2.5-4 h, docs/tests/three_ways 1-1.5 h → **6-8 h**, not 4.5 h. Suggested: split D into its own task (T1232 = A+B, 2.5-3.5 h) and re-estimate D; or keep one task at 6-8 h with the Area-bound requirement written into the brief. T1125 order unchanged. No product code changed; worktree clean at 46a18a489; base origin/main bf7744ebb (no changes to relevant files).

## Cases

Rows UKC-135 to 144: situation, expected result and page in `design/unknown-contents.md` ("The rows of Java"). Today and source of the run column:

| Id | Java today | Java after | run (by the rule of main; the binary here is older) |
| --- | --- | --- | --- |
| 135, 141, 143 | F is used | run's words | as expected |
| 136 | runs | runs | runs |
| 137 | GH and a space | GHI | GHI |
| 138 | F is used | GHI | GHI |
| 139 | F is used | run's words | stops |
| 140 | G (wrong) | GH | GH |
| 142 | runs or F is used with a short record | runs | runs |
| 144 | GH and a space (defect, stays) | the same | GHI |

Existing rows whose java column becomes yes: UKC-070, 071, 072, 073, 076, 081, 084, 091, 094, 095, 098, 102, 104, 106, 109, 110, 115, 116, 117, 118, 128 (no longer a defect), 130; their programs are in `selfcheck/T1232-logs/rule-against-rows.log`. Every other row stays `no`: a longer used parameter or another refusal of Java stops a program of it (080, 085, 086, 087, 088, 089, 090, 092, 093, 096, 099, 100, 101, 103, 105, 107, 108, 111 to 114, 119, 120, 122 to 124, 132, 133, 134), with the sentence corrected where "F is used" is told.

## Work list for the code

Files claimed: `crates/cobaltite-java/src/{undefined.rs,calls.rs,sharing.rs,Cobol.java}`, comments of `crates/cobaltite-ir/src/{undefined.rs,checks.rs}` (call_uses, Check::Behind say "Java, not yet"), the tests and docs below. T1232 does not wait for T1125. Base: main e36e5fc33; delivery 306 touches other parts of calls.rs and Cobol.java.

- Code: as `design/unknown-contents.md` "In Java". `Translator::defines` stays private.
- Tests: `arithmetic_cases.rs:1170` (Java now as run for K and NOTTHERE; `java_stops`, `java_refuses`, `java_cannot` strings), `files_and_calls.rs::undefined_passed_and_released` (UPASSP runs on), new tests for UKC-135 to 143 in `crates/cobaltite-java/tests/files_and_calls.rs`, programs under `apps/cobaltite-cli/tests/compile` with `.shows` where run and compiled are to be shown too.
- `three_ways/differences.tsv`: the 32 lines with "not yet in Java: a CALL ..." go. `three_ways/messages.tsv`: the three lines for "F is used, but READ left it undefined" go; add `java<TAB>what is after <TAB> cannot be called here<TAB>not yet in Java: a longer parameter, for a CALL by a name in an item or by a pointer`.
- `design/cases/unknown-contents.tsv`: rows 135 to 144 (144 state defect), java column and sentences of 070 to 134.
- Guide, en, zh, ja, `docs/using/other-results.md`: the list under "**In Java** none of this holds yet" becomes, in en:
  - **In Java** the same holds, but where the parameter of the program called is longer than its argument and the program uses it: by a literal the program is refused when it is translated (`CALL with K, which is shorter than B`), and by a name in an item or a pointer the run stops at the `CALL`, as `cannot be called here`, also when the rest is filled. Describe the parameter with the length of the argument.
  - and the words "run and compiled programs" of the two table rows above it become "also Java".
