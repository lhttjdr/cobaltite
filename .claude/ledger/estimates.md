# Estimates and actual time

The PM's record for calibrating estimates. Only the PM writes here.

## Sizes

What each size means, in active hours (agent time, excluding downtime).
The PM revises these from the history below.

| Size | Active hours | Typical |
| --- | --- | --- |
| S | ≤ 1 (research, docs, "check against a page": ≤ 0.5) | One rule or refusal with its test; a doc fix in three languages; one search |
| M | 1–3 (research, docs, "check against a page": 0.5–2) | One statement or option end to end with tests; a manual search across versions |
| L | 3–8 | A feature over several crates, or a batch of diagram specs |
| XL | > 8 | Must be split before dispatch |

## Factors

actual ÷ estimate, by kind of work and owner. Rolling median of the last 10 finished tasks of each kind.
New estimates are the raw guess × this factor. 1.0 until there is history.

| Kind / owner | Tasks | Median factor | Notes |
| --- | --- | --- | --- |
| research (manual-researcher) | 7 | 0.18 (applied from 2026-12-22) | T0033 T0054 T0100 T0066 T0070 T0107 (T0063 pending) |
| grammar (grammar-engineer) | 1 | 0.18 (not applied yet) | T0037 |
| T0106 | research | S | 0.5 | 0.32 | 0.63 | 2 | registration plus two review doubts |
| T0110 | runtime | M | 2 | 0.52 | 0.26 | 2 | follow-ups already scoped by T0054 |
| T0111 | research | S | 1 | 0.42 | 0.42 | 2 | line-range dispute settled by PM |
| T0112 | grammar | M | 1.5 | 0.42 | 0.28 | 3 | consistency and todo additions after review |
| T0114 | runtime | M | 2 | 0.55 | 0.28 | 2 | MQ export; pages for calls split off to T0137 |
| T0132 | grammar | S | 0.4 | 0.33 | 0.83 | 3 | fragments replaced by own text after user decision |
| T0027 | runtime | M | 1 | 0.62 | 0.62 | - | batch 191 |
| T0060 | runtime | M | 3 | 0.52 | 0.17 | - | batch 191 |
| T0061 | runtime | S | 1 | 0.67 | 0.67 | - | batch 191 |
| T0101 | grammar | L | 4 | 1.42 | 0.35 | - | batch 191 |
| T0104 | research | S | 0.5 | 0.85 | 1.70 | - | batch 191 |
| T0124 | procobol | L | 3 | 0.62 | 0.21 | - | batch 191 |
| T0142 | java | M | 0.5 | 0.27 | 0.53 | - | batch 191 |
| T0128 | runtime | M | 0.8 | 1.25 | 1.56 | - | batch 191 |
| T0129 | research | M | 0.4 | 0.75 | 1.88 | - | batch 191 |
| T0130 | research | M | 0.4 | 0.65 | 1.63 | - | batch 191 |
| T0131 | research | M | 0.4 | 0.77 | 1.92 | - | batch 191 |
| T0137 | research | S | 0.4 | 0.18 | 0.46 | - | batch 191 |
| T0138 | runtime | M | 0.8 | 0.28 | 0.35 | - | batch 191 |
| T0139 | research | S | 0.2 | 0.45 | 2.25 | - | batch 191 |
| T0141 | research | S | 0.2 | 0.23 | 1.17 | - | batch 191 |
| T0109 | procobol | M | 1.5 | 0.62 | 0.41 | 1 | Oracle Free runs plus a second defect found (COMP-5 SQLDA NULL bit) |
| T0063 | research | M | 1 | 0.62 | 0.62 | 3 | 9 review findings, one re-review round |
| T0121 | docs | S | 0.5 | 0.13 | 0.27 | 3 | copy of existing records; two small review rounds |
| T0125 | docs | M | 2 | 0.10 | 0.05 | 2 | openers for 75 files written by script-like pass |
| T0126 | docs | L | 4 | 0.23 | 0.06 | 4 | 4 SVGs in 10 min; two review rounds |
| runtime (runtime-engineer) | 4 | 0.26 (applied from 2026-12-22) | T0032 T0058 T0059 T0006 |
| java (java-engineer) | 0 | 1.0 | |
| procobol (procobol-engineer) | 2 | 0.66 (not applied yet) | T0069 0.90, T0109 0.41 |
| docs (docs-writer) | 4 | 0.08 (applied from 2026-12-22) | T0001 T0121 T0125 T0126 |
| review (rules-reviewer) | 0 | 1.0 | |
| merge batch (merge-tester) | 3 | — | 187 ~15 min; 188 red run; 188 rerun 10 min, box 12 min |

## Throughput

Active agent hours per calendar day, for turning remaining hours into a date. Rolling over the last 7 days with work.

| Date | Active hours | Agents in parallel (max) | Downtime noted |
| --- | --- | --- | --- |
| 2026-12-21 | ≥ 1.9 (closed sessions only; T0006/T0037 open) | 6 | none recorded |
| 2026-12-22 | partial, recompute at day end | 5 | none recorded |

## History

One row per finished or dropped task, appended by the PM.

| Id | Kind | Size | Estimate h | Actual h | Factor | Sessions | Why it differed |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T0001 | docs | M | 2.5 | 0.28 | 0.11 | 2 | moving text between docs; review fixes 2 min |
| T0032 | runtime | M | 3 | 0.18 | 0.06 | 2 | behaviour already implemented, only tests missing |
| T0033 | research | M | 3 | 0.63 | 0.21 | 3 | download mostly done before; search found nothing new; two follow-ups |
| T0054 | research | M | 2 | 0.30 | 0.15 | 3 | single-topic research; review fix (EIBRCODE bytes) |
| T0100 | research | S | 0.3 | 0.05 | 0.17 | 1 | one PDF registered |
| T0066 | research | M | 1 | 0.28 | 0.28 | 2 | two review fixes |
| T0070 | research | M | 1 | 0.32 | 0.32 | 2 | three review fixes |
| T0107 | research | M | 1.5 | 0.27 | 0.18 | 2 | downloads quick |
| T0069 | procobol | S | 0.5 | 0.45 | 0.90 | 3 | research + user decision (FORMAT default) + review fixes |
| T0058 | runtime | M | 2 | 0.55 | 0.28 | 3 | research of T0054 ready; three review fixes |
| T0059 | runtime | M | 1.5 | 0.43 | 0.29 | 2 | review: UPDATE without TOKEN must refuse statically |
| T0006 | runtime | L | 7 | 1.58 | 0.23 | 4 | Java parity and review fixes; class library source already local |
| T0037 | grammar | L | 7 | 1.25 | 0.18 | 3 | batch 188 red (bare CATCH level), fixed in 1 session |
| T0113 | grammar (measurement) | L | 4 | 1.43 | 0.36 | 2 | measurement only; one review round (copybook rerun) |
| T0145 | runtime | M | 0.8 | 0.60 | 0.75 | 2 | algorithm rewrite; review asked for 4 fixture cases (+3 min) |
| T0140 | runtime (tools) | L | 1.5 | 0.38 | 0.26 | 2 | setup scripts; licence wait excluded |
| T0147 | runtime | S | 0.3 | 0.28 | 0.94 | 2 | BOM refusal added after review |
| T0149 | research | M | 0.3 | 0.40 | 1.33 | 2 | 16 extracts, offsets summed; one docs fix round (CJK parens, MQCSP) |
| T0157 | procobol | S | 2 | 0.40 | 0.20 | 2 | counts_bytes helper existed; mostly tests |
| T0123 | procobol | M | 2 | 1.90 | 0.95 | 4 | several review rounds on encoding refusals |
| T0154 | research | S | 0.4 | 0.43 | 1.08 | 2 | one docs fix round |
| T0068 | research | M | 1 | 0.40 | 0.40 | 1 | pages found quickly |
| T0153 | research | S | 0.2 | 0.15 | 0.75 | 1 | |
| T0134 | runtime | M | 0.8 | 1.32 | 1.65 | 3 | review rounds (leak findings) |
| T0143 | java | M | 0.5 | 0.73 | 1.47 | 2 | cross-check edge cases |
| T0036 | grammar | M | 1.2 | 0.52 | 0.43 | 2 | coverage counts pinned, cells downgraded to ◐ |
| T0158 | runtime | S | 0.6 | 0.35 | 0.58 | 1 | |
| T0148 | runtime | M | 0.6 | 0.72 | 1.19 | 2 | one review round |
| T0166 | runtime | L | 4 | 0.57 | 0.14 | 2 | format proposal (T0156) had already settled design |
| T0164 | runtime | S | 0.6 | 0.32 | 0.53 | 1 | |
| T0165 | grammar | S | 0.8 | 0.47 | 0.58 | 2 | one review round; counts pinned per level |
| T0119 | runtime | M | 1.2 | 1.23 | 1.03 | 4 | four review rounds on EIB leaks (CALL by position, REDEFINES, GLOBAL) |
| T0168 | runtime | S | 1 | 0.43 | 0.43 | 2 | LSP needed no change; one small fix round |
| T0146 | grammar | S | 0.3 | 0.47 | 1.56 | 2 | measurement runs; refusal already existed |
| T0170 | runtime | M | 1.2 | 0.62 | 0.51 | 3 | position-join redesigned to token stream after review |
| T0167 | grammar | M | 1.5 | 1.00 | 0.67 | 2 | review found unapplied -INC still running; TRUNCINC |
| T0171 | runtime | S | 0.4 | 0.32 | 0.79 | 3 | leak via pointer arithmetic found in review |
| T0169 | runtime | M | 1.5 | 1.05 | 0.70 | 4 | wider MF search in parallel; PM exemption bug (literal at 72) |
| T0102 | grammar+research | L | 7 | 2.48 | 0.35 | 5 | research split out and run in parallel; one fix round |
| T0122 | procobol | L | 2.5 | 0.78 | 0.31 | 3 | half-run hole in $SET found in review; part of the plan moved to T0162/T0163 |
| T0174 | runtime | S | 0.6 | 0.63 | 1.06 | 3 | described-routine decision mid-task; EC2 stop |
| T0175 | runtime | M | 1.2 | 0.75 | 0.63 | 3 | research (T0172) settled scope; IBM ✔ downgraded in review |
| T0103 | grammar | L | 6 | 2.32 | 0.39 | 6 | research verdicts ready; 5 review rounds, each a few labels |
| T0120 | runtime | M | 2 | 0.58 | 0.29 | 3 | IBM is ASCII: scope shrank to MF CHARSET; one review round |
| T0155 | runtime | M | 0.8 | 0.65 | 0.81 | 3 | review found Point leak and back-end mismatch |
| T0162 | procobol | M | 2 | 0.67 | 0.33 | 3 | design from T0122; review: --input scan, swallowed error |
| T0173 | grammar | S | 0.4 | 0.70 | 1.75 | 3 | research+impl in one id; review added free-format refusal |
| T0176 | procobol | S | 0.8 | 0.33 | 0.42 | 2 | clean; two pinning tests from review |
| T0177 | grammar | S | 0.8 | 0.57 | 0.71 | 3 | review added MF N/G continuation and blank-line bypass |
| T0179 | runtime | S | 1 | 0.43 | 0.43 | 3 | given already central; review: COMMAND-LINE-LINKAGE |
| T0180 | runtime | S | 0.5 | 0.17 | 0.33 | 2 | removal of a refusal plus tests |
- 2026-12-22 T0211 (M, est 1.2 h, actual 2.38 h, f 1.99): 4 review rounds, NOT-alone research (T0220) mid-task, then batch 201 red on IBM NIST (own run had only samples), fixed after research T0225.
- 2026-12-22 T0216 (M, est 1.2 h, actual 0.92 h, f 0.76): two pre-reviews (E0502, unhooked COMP stores); merge of T0211 in the test round.
- 2026-12-22 T0218 (S, est 0.4 h, actual 0.88 h, f 2.2): pre-review 2 fixes, then a core subtoken fix found by tests, then 2 delta-review fixes (column 74, free format).
- 2026-12-22 T0219 (S, est 0.6 h, actual 0.42 h, f 0.69): one race fix after pre-review.
- 2026-12-22 T0221 (S, est 0.3 h, actual 0.43 h, f 1.44): pre-review 3 fixes; delta review caught a stray sed hunk.
- 2026-12-22 T0133 (S, est 0.7 h, actual 0.18 h, f 0.26): cause found by reading; two small review fixes.
- 2026-12-22 T0223 (S, est 0.4 h, actual 0.1 h, f 0.25): same fix as T0133, by its author.
- 2026-12-22 T0152 (S, est 0.4 h, actual 0.5 h, f 1.25): pre-review found a real bug (undefined marks) and 3 test gaps.
- 2026-12-22 T0209 research (est 0.5, actual 0.2, f 0.4); T0220 research (est 0.5, actual 0.18, f 0.37); T0225 research (est 0.3, actual 0.3, f 1.0: third-party search, NIST VPL found).
- 2026-12-22 T0217 (M, est 1.3 h, actual 0.63 h, f 0.49): scope split (first group only), one pre-review round.
- 2026-12-22 T0224 (S, est 0.3 h, actual 0.7 h, f 2.33): grew to native + compile fixture; pre-review caught test data that could not produce status 39.
- 2026-12-22 T0206 (S, est 0.8 h, actual 0.3 h, f 0.38): split first; defects with known pages and a cobc measurement.
- 2026-12-22 T0226 (S, est 0.6 h, actual 0.65 h, f 1.08): grammar + preprocessing, one pre-review round.
- 2026-12-22 T0227 research (est 0.3, actual 0.28, f 0.94).
- 2026-12-22 T0230 docs (est 0.2, actual 0.07, f 0.33).
- 2026-12-22 T0232 (M, est 0.8 h, actual 0.55 h, f 0.69): research done first; two small pre-review fixes; one real bug found by its own EC2 run.
- 2027-01-01 delivery 308: T0702 (est 5 h, actual 7.5 h, f 1.50, with T1209 in it, est 2 h): four review rounds, record lengths of a second SELECT found late. T1140 (3.5, 3.9, f 1.11). T1144 (4.5, 7.0, f 1.55): the order of STICKY-LINKAGE came up in review. T1280 (0.5, 0.4, f 0.83): became a change of docs. T1125 (est 7), T1217, T1298 (2 each), T1396 (2): time not summed in the file.
- 2027-01-01 delivery 309: T1178 (est 2 h, actual 6.0 h, f 2.98): message for entries from COPY, three reviews. T1156 (5, 3.8, f 0.76). T1276 (2, 6.1, f 3.06): the tail of a longer REDEFINES, two returns on one sentence. T1150 (3, 4.6, f 1.52), T1286 (2, 0.6, f 0.29). T1268 (7), T1316 (3), T1318 and T1277 (1.5 each): time not summed.
- 2027-01-01 delivery 310 (pushed 11:57): T1135 (est 4 h, actual 4.7 h, f 1.17), T1279 (5, 5.15, f 1.03), T1386 (1, 0.47, f 0.47), T1409 (1, 0.52, f 0.52 — speed regression fix, a correction inside the delivery), T1265 (6), T1278 (2), T1291 (2), T1305 (3), T1309 (5.5), T1310 (4.5), T1323 (1.5), T1331 (3), T1334 (1), T1336 (2.5), T1369 (5), T1385 (1.5): time not summed in the files.

## Retrospectives

**Mandatory, within 1 hour of each delivery push:** after `pm delivery push B###`, write the batch retrospective here — History rows for the tasks of the batch and a `## Retrospective of batch <N> (<YYYY-MM-DD HH:MM>)` section — then recompute the factor and throughput tables. The push time is `pushed` in `pm delivery show B###`; the retrospective is due by push + 60 min (its time is the commit time of the change to this file). Each push gets its own retrospective. Check (review 2027-01-03, daily-kpt): every push of the sprint has its retrospective within 60 min.

After each finished task (one line) and each batch (a short paragraph): what made estimates wrong,
and the rule changed because of it (sizes, factors, how tasks are split, what briefs must contain).
Newest last, dated.
- 2026-12-21 T0032 (runtime, M): estimate 3 h, actual 10 min (factor 0.06). The four Adis behaviours were already implemented; only tests were missing. Rule: for "check X against manual page" items, ask first whether the code already does it (a quick grep in the brief) and size such tasks S.
- 2026-12-21 T0001 (docs, M): estimate 2.5 h, actual 15 min (factor 0.1). Moving text between docs is faster than sized; docs moves of this kind are S.
- 2026-12-21 T0054 (research, M): estimate 2 h, actual 18 min (factor 0.15). Third task far under its estimate today; my M (1–3 h) is too big for single-topic research and doc moves. After T0006/T0037/T0033 finish, recompute: likely the S/M bounds halve.
- 2026-12-21 T0033 (research, M): estimate 3 h, actual 33 min (factor 0.18) for the main part; follow-ups (doc pointers, CICS PDFs) sent back to the same agent.
- 2026-12-21 T0058 (runtime, M): estimate 2 h, actual 21 min (factor 0.18) incl. EC2 tests; the research of T0054 made implementation quick. Research-first split works: keep it.

### Batch 187 retrospective (2026-12-21 23:55)

Five tasks finished today, all at 6–21% of their estimates (median |factor − 1| = 0.85). Causes: (1) two tasks found the work already done or nearly done (T0032, T0033), which a 5-minute grep before sizing would have shown; (2) single-topic research and doc moves take 15–40 min, not 1–3 h; (3) the research-first split made T0058 fast. Changes: S is now ≤ 0.5 h and M 0.5–2 h for research, docs and "check against a page" work; briefs for such tasks include a quick grep of the code/docs by the PM before sizing. Factors are not applied until 3 tasks of a kind are done, so one special case does not distort them. Review caught a real bug in T0058 and a false doc claim in T0054: keep reviewing every branch.
- 2026-12-21 T0006 (runtime, L): estimate 7 h for the whole task; this session 66 min took refusals 441 → 98 (progress 33 → 60%). The remaining causes need the back ends (IR, native, Java): about 8–10 h by the agent; to be split into tasks per cause after review.
- 2026-12-22 T0066 (research, M→1 h): actual 12 min; research of a well-indexed manual set is S.
- 2026-12-22 T0069 (research, S 0.5 h): actual 14 min (factor 0.47); first estimate on the new research bounds, close.
- 2026-12-22 T0059 (runtime, M 1.5 h): actual 12 min incl. EC2 (factor 0.13).
- 2026-12-22 batch 188 red: T0037 ran only a subset of parser tests (diagrams, golden) and missed the dialects test. Rule for grammar briefs: run every cobaltite-parser test binary, not only the ones named.
- 2026-12-22 T0070 (research, 1 h): actual 16 min (factor 0.27).
- 2026-12-22 T0063 (research, 1 h): actual 20 min (factor 0.33).

### 2026-12-22 batch 188 retrospective

Batch 188 (10 tasks) merged green on the second run; the first run was red because the T0037 brief did not require every cobaltite-parser test binary (rule already added). Factors of the 10 tasks: 0.15–0.32, one outlier 0.90 (T0069, which waited on research, a user decision and three review rounds within its sessions). Median |factor − 1| of the last 10 finished tasks: 0.75 (previous retro 0.85): going down, still far off. Cause: my raw sizes stay about 4× too high for every kind, even after halving the research bounds. Changes: factors are now applied (research 0.18 over 7 tasks, runtime 0.26 over 4); grammar, procobol and docs stay raw until 3 tasks each. Review rounds add 10–30 % to a task: keep them in the estimate. The 10-minute merge rerun shows a full merge test costs ~12 box-minutes.

### 2026-12-22 batch 189 retrospective

Batch 189 (5 tasks) green on the second full run; the first failed on a NIST Java GC javac cascade under load (T0133). Docs tasks are the worst estimated: 0.05–0.27 (four tasks, factor now 0.08 applied). Research with many review findings (T0063 0.62) and Pro*COBOL with real-database runs (T0109 0.41) come closest. Median |factor − 1| of the last 10 finished: 0.73 (previous 0.75). Change: docs tasks are sized by files touched, not by doc length (S ≤ 20 files, M ≤ 100); reviews are budgeted at +10 min each.


### 2026-12-22 batch 190 retrospective

Batch 190 (6 tasks: T0106, T0110, T0111, T0112, T0114, T0132) green on the first full run in 15 min of merge-tester time; the javac flake did not recur. Estimates of runtime and grammar tasks still run at 0.26–0.28 of the raw guess; small research and fixes with a user decision come closest (T0132 0.83, T0106 0.63). Median |factor − 1| of the last 10 finished: 0.72 (previous 0.73). Change: apply the grammar factor 0.18–0.28 from now on (median of 4 now), and count each review round that sends a task back as +15 min in the estimate, since three of this round's four reviews requested changes.

### 2026-12-22 batch 191 retrospective

Batch 191 (15 tasks incl. T0060/T0137 by containment) green on the first full run in 10 min; 2326 passed. Most tasks needed one or two review rounds that sent them back (T0128 three, T0123 and T0134 more): review-driven rework is now the largest share of actual time, not first implementation. Research tasks remain near factor 0.2-0.4; implementation with real edge cases (OSVS arithmetic, method 4) took 2-3x the first session. Change: estimates for implementation tasks touching numeric or undefined-data semantics get +50% for review rounds; reviewers are asked for "wrong result or leak" findings first so blocking issues come in the first round.


### 2026-12-22 batch 192 retrospective

Batch 192 (T0113, T0145, T0140, T0147, T0149) green on the first full run, about 25 min of merge-tester time; 2334 passed, NIST Java 0 different. Factors 0.26–1.33: small research and fixes with a review round now land near 1 (T0147 0.94, T0149 1.33), while measurement and tooling tasks still come in far under (0.26–0.36). Off most: tasks with hidden scope — T0102 (1.4 h → 7 h, 55 families), T0122 (4 h → 7 h, options parser cannot read NAME=value), T0144 (3 h → L, split), T0157 (0.8 h → 2 h, the reader of every dialect counts display width). Cause: briefs sized from the todo line without a 5-minute look at the code. Change: before sizing an implementation task the PM (or a short research step) greps the code paths named in the brief; tasks touching a shared reader (cobaltite-cobol) or the options parser start at M. Median |factor − 1| of the last 10 History rows: 0.68 (previous 0.72), going down. Wrap-up at the end of a round cost little: handed-back tasks recorded their remaining plan in Result.
Batch 192 merged green on the first run (see board history); notes above for 191 still apply.

### 2026-12-22 batch 193 retrospective

Batch 193 (12 tasks incl. T0123/T0148/T0164 by containment) green on the first full run: 2356 passed, NIST 0 different. Median |factor−1| over these 12: 0.47 (batch 192: 0.68). Overestimates came where a prior design or helper already existed (T0166 after the T0156 proposal, T0157 with counts_bytes): factor 0.14–0.2. Underestimates remain review-driven (T0134, T0143, T0123). Change: when a proposal task precedes an implementation task, size the implementation one step smaller; keep +50% for review rounds on runtime/Java semantics.

### 2026-12-22 batch 194 retrospective

Batch 194 (5 tasks) green on the first full run: 2385 passed, NIST 0 different; merged early (without T0167/T0169) to unblock the COBSQL chain. Median |factor−1| over the 5: 0.49 (batch 193: 0.47, flat). Every task needed at least one review round; two reviews found wrong results the implementer's tests did not cover (T0170 continuation/REPLACE, T0167 unapplied -INC still running). Change: briefs for text/column/preprocessing work must list the edge inputs to test up front (continuation, COPY REPLACING/REPLACE, free/fixed, comment lines, tabs, multibyte), so the first round covers them.

### 2026-12-22 batch 195 retrospective

Batch 195 (T0167, T0171, T0169) green on the first run, 2396 passed; one merge-induced compile fix (columns_for arity), caught early by T0102's own merge and relayed. Median |factor−1| of the 3: 0.30 (194: 0.49). Review rounds still dominate actual time (T0169 four rounds, one caused by a PM-decided exemption that was not checked against continued literals). Change: before deciding an exemption myself, ask the reviewer to check it against the edge-input list in the same round instead of after the fix.

### 2026-12-22 batch 196 retrospective

Batch 196 (T0102, T0122, T0174, T0175) green on the first run, 2419 passed, NIST unchanged; no conflicts. Median |factor−1| of the 4: 0.51 (195: 0.30). Large tasks were overestimated again (T0102 0.35, T0122 0.31) because research was split off and part of the scope moved to follow-up tasks; small CICS tasks keep landing near 1.0 because review finds a leak each round. The EC2 box stopping at its 3 h limit (07:13) cost about 1.5 h of wall time with four tasks waiting; the stale id file made the restart fail once. Change: L tasks whose research is a separate task get the factor of their kind after the split (≈0.4); before a long round, check the box's remaining time and plan the batch to finish inside it.

Batch 197 (9 tasks: T0103 T0120 T0155 T0162 T0163-part T0173 T0176 T0177 T0179 T0180; T0178 dropped from the batch: its host-variable refusal changed the scan snapshot by 1073 lines; T0181 held for missing refusal tests) green on the second run (first red caused by T0178 alone): 207 binaries, 2464 passed, golden full 510/459, NIST unchanged; box terminated 11:07, about 1 h 50 min up. Median |factor−1| of the 9: 0.61 (196: 0.51), worse — every miss is an overestimate (median factor 0.43): agents now finish S/M fixes in 10–40 min, and review rounds cost 2–7 min each. Change: raw estimates for runtime/procobol/grammar fixes get ×0.5 until the factor median of the last 10 is near 1; reviews in the same round as the fix (done today) keep rework inside the round. Also: a refusal that can change a repository-wide snapshot (scan) must name that test in the brief.

### 2026-12-22 batch 198 history and retrospective

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0178 | 1.0 | 48 | 0.80 | two review rounds + scan corpus fix |
| T0181 | 1.0 | 36 | 0.60 | refusal tests for compile/Java added |
| T0182 | 0.8 | 45 | 0.94 | golden full + one review fix round |
| T0183 | 0.5 | 15 | 0.50 | passed review first time |
| T0184 | 0.5 | 15 | 0.50 | passed; found pre-existing CICS leak → T0188 |
| T0185 | 0.5 | 8 | 0.27 | docs-only conclusion |
| T0186 | 0.8 | 19 | 0.40 | one review fix round |
| T0187 | 0.5 | 8 | 0.27 | passed first time |

Batch 198 (8 tasks) green on the first run in 8 min of EC2: 207 binaries, 2486 passed, golden full exit 0, NIST unchanged; conflicts only in docs. Median |factor−1| 0.50 (197: 0.61), better but still all overestimates (median factor 0.50). Small tasks with one-line scope (T0185, T0187) take under 10 min. Change: S tasks with a known file and no research get a raw 0.25 h; keep ×0.5 for M fixes. Merge test was fast because target dirs were warm; cost: box up since 11:41 at $1.92/h, kept up past the batch only for T0188 (deadline 13:15).

### 2026-12-22 batch 199 history and retrospective

| Task | Kind | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0188 | runtime | 1.5 | 95 | 1.06 | three review rounds (leaks of what is sent) |
| T0192 | runtime | 0.5 | 11 | 0.37 | passed first time |
| T0193 | runtime | 0.5 | 17 | 0.57 | one doubt round |
| T0194 | procobol | 0.75 | 54 | 1.20 | two review rounds + host-name rule narrowed by research |
| T0196 | runtime | 1.2 | 47 | 0.65 | first EC2 run failed (columns, message) |
| T0197 | grammar | 0.25 | 18 | 1.20 | consistency fix across commands |
| T0202 | procobol | 1.5 | 47 | 0.52 | one round, 6 bugs |
| T0210 | runtime | 1.0 | 28 | 0.47 | first cut only (65%); rest in T0212 |
| T0189 | research | 1.0 | 29 | 0.48 | |
| T0190 | research | 1.0 | 40 | 0.67 | conflict unresolved, moot for user |
| T0191 | research | 1.0 | 13 | 0.22 | |
| T0195 | research | 0.5 | 12 | 0.40 | |
| T0201 | research | 1.0 | 13 | 0.22 | |
| T0203 | research | 0.5 | 14 | 0.47 | |
| T0207 | research | 0.75 | 21 | 0.47 | |

Batch 199 (8 of 9 tips; T0204 dropped, red: a Java test still expected the old SSRANGE text changed in its review fix) green on the second run: 208 binaries, 2540 passed, golden full 510/459 files, NIST unchanged. Box 0.85 h ≈ $1.8. The new flow (code while the box is down, pre-review, then test + quick delta reviews while it is up) kept the box to one short round. Median |factor−1| of the 8 implementation tasks: 0.39 (198: 0.50); implementation median factor 0.61, research median 0.47. Overestimates of S tasks persist; tasks with several review rounds (T0188, T0194) ran over. Changes: research S raw 0.5 h (not 1.0); implementation raw guess +0.25 h per expected review round on leak-type or rule-narrowing work; review fixes that change a message text must grep the tests of all back ends for the old text (brief line added for T0204-type fixes).

### 2026-12-22 batch 200 history and retrospective

| Task | Kind | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0204 | runtime | 1.2 | 43 | 0.60 | review round + one-line Java test fix after drop |
| T0205 | runtime | 2.0 | 46 | 0.38 | scope split (T0216, T0217); one pre-review fix |
| T0208 | grammar | 0.5 | 28 | 0.93 | pre-review doubt fixed (shared syntax_of) |
| T0212 | runtime | 1.5 | 71 | 0.79 | L in fact; pre-review bug (NCHAR-EDITED category) |
| T0213 | runtime | 0.25 | 12 | 0.80 | clean |
| T0214 | procobol | 0.5 | 29 | 0.97 | scope grew (TRUE/FALSE, 1/0) |
| T0215 | grammar | 0.6 | 24 | 0.67 | PM decision on bytes |
| T0198 | research | 1.0 | 16 | 0.27 | |
| T0199 | research | 1.0 | 10 | 0.17 | |

Batch 200 (7 tasks; T0211 pulled after a re-review bug, committed later for the next batch) green on the first full run: 208 binaries, 2572 passed, golden full 510/459, NIST unchanged. Box 0.92 h ≈ $2.0 for 7 tasks + 1 extra. All code was written and pre-reviewed with the box down; pre-reviews caught one compile error (T0211), two wrong executions (T0212 category, T0211 NOT-alone) and one cross-component inconsistency (T0208) before any EC2 minute. Median |factor−1| of the last 10 implementation tasks: 0.27 (199: 0.39); implementation median factor 0.73, research 0.2-0.3. Changes: implementation factor 0.61 → 0.73; research S raw 0.5 h × 0.3; tasks whose brief lists more than ~6 directives are split before dispatch (T0205 had 13); keep the "code while down → pre-review → one box round" flow.
- 2026-12-22 T0135 (S, est 1.1 h, actual 0.13 h, f 0.12): already done by T0176/T0178; stale backlog item. Retro: before dispatching an old backlog item, grep tasks/done Results for its goal.
- 2026-12-22 retro (batch 201 red): T0211 changed arithmetic for IBM but its EC2 list had only IBM NIST samples; the full IBM run in the batch found 35 failures. Rule: a task that changes a dialect rule shared by NIST programs runs that dialect's NIST in full (COBALTITE_GOLDEN=full) in its own test round. Also: merge-tester took the box down when red; brief should say "keep the box up if red and a fix is expected within the round".

Batch 201 (8 tasks + 3 research) red on the first full run (IBM NIST, 35 subtests: T0211 set IBM NOT ON SIZE ERROR alone to truncate from the literal LR p.296), green on the second after research T0225 (NISTIR 5510: COBOL/370 certified against CCVS85 4.2, so keep): 181 binaries, 2629 passed, golden full, NIST unchanged (IBM 380 Java / 392 compiled). Box: two rounds, 0.62 h + 0.3 h, about $2.1 with tax. Median |factor-1| of the 8 implementation tasks: 0.59 (200: 0.27), worse: tasks with several review rounds ran 1.4-2.2x, protocol fixes by a warm author ran 0.25x; median factor 1.0. Changes: implementation factor 0.73 -> 0.8; a task that changes a dialect rule exercised by NIST runs that dialect's NIST in full in its own round; merge-tester keeps the box up when red and one small fix is expected; research agents edit a task worktree, never the main checkout (T0225 had to be moved by hand); old backlog items are checked against tasks/done Results before dispatch (T0135 was already done).

Batch 202 (T0217, T0224) green on the first full run: 2635 passed, golden full, NIST unchanged; box about 0.35 h, about $0.75 with tax. Pre-reviews caught one impossible test (T0224) and two over-cautious refusals (T0217 RWHARDPAGE) before any EC2 minute. Small follow-ups that grow across back ends (T0224: interp then native then fixture) run 2x+; change: briefs for a refusal name every back end that shares the path (interp, native, Java) up front.

Batch 203 (T0206 T0226 T0230 T0232 + research T0227) green on the first full run: 2652 passed, golden full, NIST unchanged; box about 0.35 h, about $0.75 with tax. Median |factor-1| of the 4 implementation/docs tasks: 0.46 (202: two tasks, 0.92). Tasks preceded by a research task (T0232 after T0227) or split before dispatch (T0206) landed under the estimate; grammar work (T0226) near 1.0. Today 4 batches (200-203) went through with about 2.6 h of box time, about $6 with tax in total for the day after 15:00. Change: keep research-before-implementation for directives whose page is vague; keep the >6-items split rule.

Batch 204 (T0228, T0229) green on the first full run: 2663 passed, golden full, NIST unchanged (Java 380/383/382, compiled 392/403/403); box about 0.6 h, about $1.3 with tax. T0228 was sized S (1.0 h) but was M across five back ends (about 1.5 h actual, two review rounds); T0229 was under-sized for its OpenESQL half, which was split to T0234 (3.6 h) once the author measured it, and its CICS half came in at about 0.8 h as estimated. Change: a task that adds a runtime comparison or operator is M at least, because interp, LLVM, native and Java each need it and a cross-check; and an option audit task is split by area (CICS vs OpenESQL) before dispatch.

Batch 205 (T0231, T0161) green on the first full run: 2674 passed, golden full, NIST unchanged. T0231 about 0.3 h against 0.5 h (factor 0.6), two review rounds; T0161 about 0.35 h against 1.6 h (factor 0.2): LSP features on an existing model API are small. T0159 re-scoped after design (per-program cache cannot help one-program files), estimate 1.6 → 3.0 h. Change: LSP feature tasks on existing APIs are S (≤ 0.5 h); performance tasks start with a profile on the box before sizing.

Batch 206 (T0159, T0235) green on the first full run: 2677 passed, golden full, NIST unchanged. T0159: 3.0 h re-estimate, about 0.6 h actual (factor 0.2): one profile on the box found the main superlinear lookup at once; the remainder (uses::analyze) is T0236. T0235: 0.4 h estimate, about 0.2 h: the premise was wrong and only docs and a pinning test were needed. One box round (about 0.75 h, $1.7) carried five tasks and two batches by overlapping the profile with the merge test. Median |factor − 1| of the last 10 finished: about 0.6 (mostly over-estimates). Change: performance tasks are sized after the profile, not before; tasks born from a review note get a 10-minute premise check by the author before sizing.

Batch 207 (T0234, T0236) green on the first full run: 2688 passed, golden full, NIST unchanged. T0234: 3.6 h estimate (GEN-SQLCA split off to T0237), about 0.7 h actual over three review rounds (factor about 0.2 on the narrowed scope); review found a real per-connection bug each round, worth the rounds. T0236: 1.6 h estimate, about 0.5 h actual (factor 0.3); a design with the old code kept under cfg(test) for equivalence tests made review fast and the equality run clean. Change: for algorithm rewrites, require the old code under cfg(test) plus an equality test on the corpus as standard.

Batch 208 first run red (2 failures, one per task tip). T0239's author filtered with `-p A -p B --test x`: the `--test` filter applies to every package, so interp ran only tests/micro_focus.rs and missed micro_focus_dbcs.rs. Change for briefs: run whole packages without --test filters when claiming "interp passed", or list each binary by name and count result lines. T0241's doc example broke a docs-reading test elsewhere (rules files.rs): briefs touching docs/semantic-rules.md examples must run -p cobaltite-rules --test files.

## Batch 209 (2026-12-23 04:07)

- T0242 est 0.5 h, actual ~0.7 h (38 min agent + pm): scope grew (unset platform refused, LF pinning).
- T0248 est 1.0 h, actual ~0.55 h (31 min).
- T0249 est 1.5 h, actual ~0.85 h (51 min).
- Retro: research-only audits (T0244 6 min, T0245 8 min vs 0.6-0.8 h) are XS: size them 0.15 h. A box stopped itself during setup (idle check counted setup); fixed in setup.sh. Merge found a pre-existing test race (dialog.rs shared rules file), fixed in c10451df3.
- Lesson 2026-12-23 batch 210: a change to emitted Java must run every cobaltite-java test binary (javac -Werror), not filtered ones.

## Batch 210 (2026-12-23 05:18)

- T0246 est 1.5 h, actual ~0.85 h incl. a red-batch fix (redundant javac cast; filtered Java tests missed it).
- T0247 est 0.8 h, actual ~0.4 h. T0251 est 1.4 h, actual ~0.45 h. T0258 est 0.7 h, actual ~0.1 h.
- Retro: estimates still high by ~2x for well-briefed S/M tasks; next factor recompute should lower it. Red batch cost one rerun (~12 min box).

## Retrospective 2026-12-24 (round 03:52–06:13, batches 233–236)

| Task | Kind | Estimate h | Actual min | Factor | Why |
| --- | --- | --- | --- | --- | --- |
| T0352 | procobol rework | 3.5 | 152 | 0.72 | two review rounds, real-DB measurement changed expectations |
| T0341 | grammar | 3.5 | 62 | 0.30 | one review round |
| T0353 | java | 3.0 | 54 | 0.30 | one review round |
| T0357 | java | 3.5 | 50 (open) | ≥0.24 | blocked on box after review |
| T0040 | runtime/rules | 2.0 | 36 | 0.30 | |
| T0359 | runtime (UB core) | 4.0 | 23 | 0.10 | design already done in T0356 |
| T0356 | design/inventory | 3.0 | 13 | 0.07 | grep-driven inventory |
| T0354 | ops script | 1.0 | 30 (live test open) | 0.50 | |
| T0029 | impl | M | 2.0 | 2.15 | 1.08 | 3 | three review rounds (refusal tests at their place, STOP literal reworked to read the description before the run) |
| T0358 | impl | M | 1.5 | 1.68 | 1.12 | 3 | review round 2: COMMIT WORK reopen path needed a program; one must-fix was the reviewer's miss |
| T0382 | infra | S | 1.5 | 1.10 | 0.73 | 2 | timings skewed by Oracle lock waits from T0358; 4-lane script worked first time |

- Median factor of these 8: ≈0.30; median |factor − 1| ≈ 0.70 (12-23: ≈0.65). Estimates are still far too high.
- Change: implementation tasks get raw guess × 0.35; design/inventory/research × 0.15; reworks after a red review keep × 0.7.
- Time lost: ~4 h wall clock 20:00–23:50 (12-23) and 00:03–03:52 waiting for box approval; reviews found real defects in 6 of 8 tasks (all fixed before merge), so the review step stays.
- Cost: 12-24 so far ~$5.4 (one 2.35 h box + $0.5 aborted box). Batching three merges on one box worked; the box stopped itself on idle as intended.

### Retrospective 2026-12-24 14:00 (batch 238)

- Over estimate: T0029 (×1.08) and T0358 (×1.12). In both, the cause was review rounds, not coding. Change: Java tasks that refuse something are estimated with one extra review round (+0.3 h).
- Under estimate: T0382 (×0.73).
- Spot reclaim at 11:05 cost about 1.4 h of wall clock: the restart failed, and an AMI plus a new box in another zone took about 1 h. That is downtime, so it is not counted in actual time.
- Merge test now takes 592–748 s with full-merge4.sh, down from about 951 s serial. The long pole is oracle_sjis at about 560 s (T0383).
- Running the merge test in parallel with the re-review saved about 10 min of box time. Keep doing this when the review only checks fixes.
- Cost: box up 12:29–13:55 (about $2.1); 12-24 total about $10.7.

### History 2026-12-25 (batches 239, 240)

| Task | Kind | Size | Est h | Actual h | Factor | Note |
| --- | --- | --- | --- | --- | --- | --- |
| T0343 | docs | M | 2.0 | 0.78 | 0.39 | scripted split; review fixes 12 min |
| T0383 | infra | S | 1.0 | 0.25 | 0.25 | one lock fix after review |
| T0384 | research | S | 1.0 | 0.35 | 0.35 | premise wrong, turned into research |
| T0385 | research | S | 1.5 | 0.43 | 0.29 | missed the NCHAR literal rule (fixed by T0390) |
| T0386 | research | M | 2.0 | 0.60 | 0.30 | scripted comparison |
| T0389 | impl | S | 1.5 | 0.78 | 0.52 | docs fix after review |
| T0390 | impl | M | 2.0 | 0.45 | 0.23 | two review rounds (hex, constant-name) |
| T0395 | research | M | 3.0 | 0.30 | 0.10 | scripted field diff |

Retrospective 2026-12-25 00:40 (batches 239, 240):
- Research and docs with scripts finish at 0.1–0.4 of the estimate. New rule: research M = 1.0 h, scripted docs moves = 1.0 h.
- Impl tasks with review rounds: 0.2–0.5. The time is in review returns (refusal tests missing, docs boundary text), not in code. Briefs now list "each refusal tested at its place, by form" up front.
- Over estimate: T0387 (3.0 h estimated, 1.3 h so far, scope grew by the scalar decision).
- Merge test: 254–757 s; 254 s when the Oracle lane did not wait for the lock.
- Box idle-stopped once at 23:27 between rounds; restart needed approval (about 14 min lost, downtime).
- Median |factor − 1| of the last 10 finished: about 0.7 (estimates far too high). Next: halve the research and docs sizes.

### 2026-12-25 batch 242 (main 6fc7a3406)
| task | kind | est h | actual min | factor | note |
| --- | --- | --- | --- | --- | --- |
| T0387 | procobol | 3.0 | 107 | 0.59 | scope grew (scalars), Oracle lock waits, 3 review rounds, author stuck once |
| T0399 | runtime | 2.0 | 26 | 0.22 | defaults clear from pages; PM box stop cost ~10 min wait (not counted) |
| T0404 | grammar | 1.5 | 28 | 0.31 | product marks needed kg change; box stop interrupted tests |
| T0405 | research | 1.0 | 13 | 0.22 | already researched in T0189; only new pointers |
| T0406 | research | 1.0 | 17 | 0.28 | clear MF pages |
Retro: research and small rules tasks keep landing at 0.2-0.3; halve S research to 0.5 h. Mistake: PM stopped the box between an agent's EC2 steps (rule fixed in pm.md). Median |factor-1| of last 10 ~0.7 (no improvement: estimates still too high).

### Batch 243 (2026-12-25, main be5c393f4)

| Task | Size | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0400 | M | 2.0 | 19 | 0.16 | one review return (SIGN"ROCKET") |
| T0407 | S | 1.5 | 19 | 0.21 | |
| T0410 | M | 2.5 | 38 | 0.25 | code collision fix |
| T0414 | S | 1.0 | 22 | 0.37 | two review returns |
| T0417 | S | 1.0 | 10 | 0.17 | |

Retro: runtime S/M fixes keep coming in at 0.15–0.4; T0408 left the batch red because a registry addition did not update the registry count test — briefs adding a point must name tests/unspecified_<scope>.rs. Batch merge itself 40 min (one red rerun).

### Batch 244 (2026-12-25, main 518d98092)

| Task | Size | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0401 | M | 3.0 | 49 | 0.27 | one review return (COMP5 after 2.2U2, levels < 16) |
| T0408 | S | 1.5 | 41 | 0.46 | red alone in batch 243 (registry count test) |
| T0415 | S | 1.0 | 49 | 0.82 | three review rounds; scope grew (project route, check warning, FUJITSU) |
| T0418 | S | 1.0 | 26 | 0.43 | two review returns (kept refusals untested; wrong page) |

Retro: review returns are now the main cost driver (T0415 3 rounds). Briefs must list every route a refusal applies to (CLI, project, check, LSP, GUI) and require a test at each. Median |factor−1| of last 10 ≈ 0.7 (estimates still about 3× too high for S/M fixes; halve S fix estimates to 0.5 h).

### Batches 245–246 (2026-12-25, main 2293a7260, 9f3b6692f)

| Task | Size | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0419 | M | 2.0 | 64 | 0.53 | one review return (version-blind refusal, COPYPATH($COBCPY), cache) |
| T0424 | M | 2.0 | 34 | 0.28 | browser research; found the AMC white paper WebSearch missed |
| T0413 | S | 1.5 | 95 | 1.06 | three review rounds; brief said binary64, page said 40-digit register; FP-ROUNDING rule 2 not in brief |
| T0423 | S | 1.0 | 37 | 0.62 | defect confirmed; GC policy point UDT044 added after review |

Retro: two batches in one box round (20 min of merging). Review rounds remain the cost driver; the policy point (refuse/measured/unguaranteed) must be in the brief whenever a GC measurement is involved. Median |factor−1| of last 10 ≈ 0.55 (down from 0.7).

### Batch 247 (2026-12-25, main a5d096140)

| Task | Est h | Actual min | Factor | Why |
| --- | --- | --- | --- | --- |
| T0411 | 2.5 | 149 | 0.99 | Two review returns: global flag, then decision applied per command and before diagnostics |
| T0416 | 2.0 | 67 | 0.56 | One return: OPEN-time refusal moved to run start |
| T0421 | 0.5 | 9 | 0.30 | Docs only |
| T0427 | 0.5 | 24 | 0.80 | One return: ended flag |
| T0428 | 1.0 | 33 | 0.55 | One return: level-88 regression at <=15 |

Retro: high priority is done (240/240). Review returns were again the cost driver: T0411 grew because "every command" was not listed in the brief (run/compile/java/test, check/lint/flow/uses/layout, analyze/export/index, and "before any diagnostic"). Briefs for a decision taken at read time must list every entry path and say "decide before any message". Merge brief miscounted points (228 vs 229): give the count as "recompute", not a number. Median |factor-1| of the last 10 (T0419 T0424 T0413 T0423 + these 5 + T0418): about 0.45, down from 0.55.

### Batch 248 (2026-12-25 06:40, main f863807b4)

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0425 | 1.0 | 16 | 0.27 | small scoped export change |
| T0430 | 0.5 | 26 | 0.87 | research + refusal both back ends |
| T0433 | 3.0 | 28 | 0.16 | 2.3 already transcribed; was a counting artefact |
| T0435 | 2.0 | 45 | 0.38 | browser search found 9 manuals fast |
| T0432 | 0.2 | 3 | 0.25 | 4 anchors |

Retro: T0433 overestimated because the gap was a counting artefact, not missing transcription — check the real hole count before sizing diagram tasks. Merge test 266 s, conflicts only in shared append-only evidence README (expected). Median |factor-1| of last 10 ≈ 0.55 (pulled up by tiny/over-scoped tasks); size S tasks at 0.5 h minimum is too high for one-line work: use 0.2 h.

### Batch 249 (2026-12-25 07:18, main 76f821b9c; first run red, rerun green)

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0420 | 2.0 | 47 | 0.39 | one review round |
| T0391 | 1.5 | 44 | 0.49 | one review round, Oracle runs |
| T0372 | 4.0 | 48 | 0.20 | two rounds; its fix broke the batch (lowercased encoding name) |
| T0436 | 1.0 | 22 | 0.37 | follow-ups after a passing review |
| T0429 | 0.5 | 40 | 1.33 | two review rounds, merge of main |
| T0437 | 1.0 | 4 | 0.07 | docs table only |
| T0434 | 1.5 | 41 | 0.46 | 76 pages fetched |

Retro: one red batch run (~25 min of box) from a fix whose task tests did not cover the cli Oracle refusal path. Change: briefs for Java/cli changes must name `tools/oracle-test.sh` cli oracle when messages pass through run.rs. Also a fix commit landed on a detached HEAD — briefs now say "commit on the branch". Estimates remain ~2x high for M tasks (median factor ~0.4); review rounds dominate actual time. Median |factor-1| of last 10 ≈ 0.6.

### Batch 250 (2026-12-25 08:08, main ea21fdb64)

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0422 | 1.0 | 13 | 0.22 | research settled it; one review round (tests per dialect) |
| T0426 | 2.0 | 99 | 0.83 | four review rounds: Based branch, rule 1c, GC points, Java/compiled parity, SET ADDRESS |
| T0443 | 1.0 | 20 | 0.33 | research; widened once |

Retro: T0426's rounds came from scope the brief did not name (compiled/Java parity, SET ADDRESS). Briefs for parameter/condition semantics must name: run, compiled and Java; every way the address of a parameter can change. Reviewers catch "refusal for manual-silent behaviour must be a registered point" repeatedly (T0403, T0431) - briefs now say: a new refusal where no manual settles it is a registered unspecified point with default + non-default tests.

### Batch 251 (2026-12-25, main 95fe27ee2)

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0438 | 2.0 | 49 | 0.41 | NE 3.0 reading, split part (a) |
| T0403 | 1.5 | 69 | 0.77 | two review returns (nested GLOBAL, level 88 as UNC019) |
| T0440 | 2.5 | 50 | 0.33 | one review return (misread brace, docs bullet) |

Retro: reading tasks land near 0.35-0.4; tasks whose refusal becomes a registered point take two review rounds (T0403), so give them factor 0.7. Batch green at first run (3360 tests). Push blocked by a full C: drive on the workstation (not a build); repaired by checking out the merged files, then fast-forward. New rule for the PM: check `df -h /c` before a merge-tester run and at each 进度; delete merged worktrees after each batch (110 had piled up, ~8 GB).

### Batch 252 (2026-12-25, main c5c3ee058)

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0431 | 2.0 | 47 | 0.39 | blocked on T0443 research first; merge with T0403 registry |
| T0446 | 2.0 | 18 | 0.15 | one review return (vacuous test, EXEC ORACLE) |
| T0380 | 2.0 | 59 | 0.49 | three review returns + one batch failure (registry scan needs literal decide codes) |
| T0448 | 1.0 | 22 | 0.37 | research; PM decision (a) |
| T0449 | 1.0 | 21 | 0.35 | research; copybook text not found |
| T0451 | 1.0 | 18 | 0.30 | docs; created T0452-T0475 |

Retro: all high-priority tasks are merged (248/248). Batch 252 went red once on a branch-only defect (T0380 hid registry codes behind a helper); the briefs for registry points now say "ask with literal codes". Merge-tester reported a false "commit not found" before reading its own output; rerun cost ~5 min. Median |factor-1| of the last 10 finished: about 0.62 (estimates still 2-3x too high for S/M tasks): lower the S size to 0.75 h and M to 1.5 h raw.

## Batch 253 (2026-12-25, main 723de19b3)

| Task | Size | Estimate h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0476 | M | 2.0 | 41 | 0.34 | 2 review rounds (check reported UCA017 wrong; UDI008 untested) |
| T0450 | S | 1.0 | 21 | 0.35 | folded into T0476 |
| T0454 | M | 1.5 | 23 | 0.26 | author found own cut bug before review |
| T0456 | M | 1.5 | 27 | 0.30 | 3 review looks (strict encode; unreachable refusal) |

Retro: all four came in at 0.26-0.35, again below the lowered sizes of batch 252; the extra review rounds cost little agent time but added wall-clock. Merge test 286 s for the full suite (T0382 effect holds). Change: keep S 0.75 h / M 1.5 h raw, but apply factor 0.35 for code-only tasks with a clear manual page; recompute after batch 254.

## Batch 254 (2026-12-25, main 70ef8562f)

| Task | Size | Estimate h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0453 | M | 1.5 | 39 | 0.43 | 1 review round (docs wrong on interpreter, 2 refusals untested) |
| T0462 | M | 2.0 | 52 | 0.43 | grammar; golden full in task; out-of-claims findings -> T0480 |
| T0447 | M | 1.5 | 46 | 0.51 | review found UNIX limit on the page; CSTART added in scope |

Retro: factors 0.43-0.51, closer to 1 than batch 253 because review rounds added real work (missing tests, a page note). Median |factor-1| of last 10 ≈ 0.63 (no better). The recurring cause is review finding untested refusals and page notes ("Comments" sections) the author missed. Change: code briefs now say "read the whole page including Comments/Restrictions for platform limits" and the testing self-check stays mandatory. Factor for code tasks stays 0.35-0.45.

### Batch 256 (2026-12-25 12:25, main f0f88393e)

| Task | Size | Est h | Actual min | Factor | Why |
| --- | --- | --- | --- | --- | --- |
| T0471 | S | 1 | 39 | 0.65 | 1 review round; unmeasured orders moved to T0481 |
| T0393 | S | 1.5 | 15 | 0.17 | claims check only, pages already stored |
| T0483 | S | 1.5 | 18 | 0.20 | research; pages consistent 3.2-12.0 |
| T0361 | M | 3.0 | 43 | 0.24 | 2 review rounds but small fixes; follow-ups split off (T0492-T0496) |
| T0480 | M | 1.5 | 73 | 0.81 | shared tokenizer change broke REPLACING; found only at re-review |

Retro: research and claims checks run at ~0.2 of estimate: halve their raw estimates (S research 0.75 h). Code touching shared code (tokenizer) took 0.8: callers must be checked before review (brief rule added 12:04). Median |factor-1| of last 10 ≈ 0.6, still not improving; the spread is by kind, so use per-kind factors: research 0.2, code-only clear page 0.35, shared-code 0.8.

### Batch 257 (2026-12-25 12:53, main d2e1916dd)

| Task | Size | Est h | Actual min | Factor | Why |
| --- | --- | --- | --- | --- | --- |
| T0486 | M | 2.5 | 31 | 0.21 | only 1 of 19 images on Wayback; rest deferred by evidence rule; 1 small review fix |
| T0495 | M | 1.5 | 25 | 0.28 | research, pages consistent |
| T0243 | S | 0.5 | 53 | 1.77 | code part estimated as small; grew to 24 files (Edition through IR/native/Java) + 2 review rounds |
| T0445 | M | 1.5 | 50 | 0.56 | 2 review rounds (untested big-endian change, zh/ja evidence missed) |
| T0482 | S | 0.75 | 14 | 0.31 | 1 review fix (known line was sourced) |

Retro: T0243 is the first big overrun: the code part was sized from the research Result without counting the plumbing (config edition through IR, native meta, Java refusal). Rule: size code from the list of crates it must cross, not from the number of rules. Research/diagram tasks stay ~0.25. Review rounds still cost 10-20 min per task, mostly for missing tests of changed behaviour and zh/ja omissions: add "zh/ja of every changed doc, including evidence" to the self-check line of briefs.

### Batch 258 (2026-12-25 13:15, main fef5e85fd)

| Task | Size | Est h | Actual min | Factor | Why |
| --- | --- | --- | --- | --- | --- |
| T0144 | L | 5 (raised from 3) | 119 | 0.40 | 3 review rounds: autocommit data loss, ~20 untested refusals |
| T0481 | S | 0.75 | 31 | 0.69 | measuring on Oracle + one extra refusal found |
| T0496 | M | 2 | 28 | 0.23 | registry work; NUMPROC pages fetched in round 2 |

Retro: review rounds dominate (T0144: 3 rounds). Untested refusals remain the top review finding; briefs already say it, so the self-check is not being done. Next briefs: ask the author to list every refusal added with the test that reaches it in Result (a table), so the gap is visible before review.

- 2026-12-25 batch 259 (main cd52e41c3, 3492 unit, Oracle 98): T0484 est 2.5 h, actual 52 min, factor 0.35 (2 review rounds; MF level confusion 19/20 corrected by author). T0463 est 3 h, actual 103 min, factor 0.57 (3 review rounds: literals, key contract, date not hashed). Retro: both had review returns for docs/edge cases the brief's checklist covers; cache-key correctness (AI loop) needs an explicit line in briefs that touch index_cache.
- 2026-12-25 batch 260 (main dc4fe1c8c, 3503 unit, Oracle 106; first run red: T0455 test db lacked T0501's raws param, merge fix 3721bd05d). T0455 est 2 h, actual 120 min, factor 1.00 (4 review rounds: docs, point registration, literal decide, per-element path). T0501 est 5 h, actual 37 min, factor 0.12 (clear page, one review). T0500 est 1.5 h, actual 44 min, factor 0.49 (one-off Oracle failure cost a round). Retro: shared-trait changes (Database::open params) break other branches' test doubles at merge; briefs that change a trait must say "grep all impls incl. tests in other open branches' areas" and the PM should batch trait changers with care. Box hit the 3 h cap at 14:06 right after the test: start merges earlier in a round.
- 2026-12-25 batch 261 (main e293fbb5e, 3529 unit, Oracle 107, green first run): T0509 est 1.5 h, actual 29 min, factor 0.32 (one review pass). T0499 est 2.5 h, actual 43 min, factor 0.29 (one return: version-dependent OPEN OUTPUT the brief did not flag). Retro: second shared-signature change (creating flag) merged clean because the author grepped callers; keep that line in briefs.
- 2026-12-25 batch 262 (main 7052c33a7, 3533 unit, Oracle 108, green first run): T0508 est 1 h, actual 60 min, factor 1.00 (2 review rounds; measured Oracle order and per-context locks were not in the brief). T0515 est 1 h, actual 6 min, factor 0.10. T0507 est 1 h, actual 15 min, factor 0.25 (found and fixed a CLASS defect). Retro: S tasks with a clear page finish at 0.1-0.3; tasks that measure Oracle behaviour run near 1.0 because review finds state-keying gaps; size those as M.

### Batch 263 (2026-12-25 16:03, main 7810f2180)
| Task | Est h | Actual min | Factor |
| --- | --- | --- | --- |
| T0520 | 1.5 | 36 | 0.40 |
| T0516 | 1.5 | 20 | 0.22 |
| T0517 | 2 | 6 | 0.05 |
| T0519 | 1.5 | 29 | 0.32 |
Retro: the RAW chain went quickly once the page was clear; T0517 was nearly done inside T0516. Running the batch as soon as reviews pass, instead of waiting for a fixed time, unblocked T0518/T0525 about an hour earlier. Disk C 99% (7.8 GB free) is a risk; clean worktrees at once.

### Batch 264 (2026-12-25 16:20, main c15f90841)
| Task | Est h | Actual min | Factor |
| --- | --- | --- | --- |
| T0510 | 3 | 43 | 0.24 |
| T0503 | 1.5 | 38 | 0.42 |
Retro: both needed one review return (T0503 registered a point before its search was finished; T0510 refused after execution). Briefs already say "search first" and "nothing runs before a refusal"; the returns were caught in review within 30 min, so no change of process. Pre-assigning USQ codes to parallel branches avoided renumbering at merge.

### Batch 265 (2026-12-25 16:52, main 6c6a8c9d7)
| Task | Est h | Actual min | Factor |
| --- | --- | --- | --- |
| T0485 | 3.5 | 78 | 0.37 |
| T0473 | 2.5 | 51 | 0.34 |
Retro: T0485 needed three review rounds (level 18 includes product 2.2U2: the briefs for MF grammar must say "check every product of the level, not only the level number"). T0473's one return was a false alarm by the reviewer, settled in 3 min. Oracle task-slot lock is now the bottleneck with 5 Pro*COBOL tasks testing at once.

### Batch 267 (2026-12-25 18:37, main 1b7641b8d)

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0511 | 3 | 35 | 0.19 | |
| T0525 | 2.5 | 58 | 0.39 | |
| T0518 | 1.5 | 62 | 0.69 | one review return (text into RAW) |
| T0523 | 1.5 | 46 | 0.51 | one review return |
| T0524 | 2 | 25 | 0.21 | |
| T0527 | 1.5 | 20 | 0.22 | |
| T0528 | 1.5 | 21 | 0.23 | |
| T0521 | 1.5 | 11 | 0.12 | |
| T0529 | 3 | 46 | 0.26 | one review return |
| T0505 | 1.5 | 21 | 0.23 | two review returns (small) |
| T0536 | 1 | 16 | 0.27 | |
| T0538 | 2 | 29 | 0.24 | |

Retro: the batch was deferred once (17:17) because 8 tips sat on a pre-266 main and the registry conflicts needed about 20 minutes of resolving, more than the time left in the round. Change: start a batch of registry-touching tips early in a round, never in its last 45 minutes. The median factor of the last 10 is about 0.24; review returns push it toward 0.5–0.7. The median |factor − 1| is about 0.76: estimates are still about 4× too high, so the raw guesses should be cut further (factor 0.25 for S/M Pro*COBOL and MF tasks).

### Batch 268 (2026-12-25 19:25, main 9aeef6825)

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0530 | 3 | 50 | 0.28 | one review return |
| T0550 | 0.7 | 15 | 0.36 | review must-fix withdrawn |
| T0011 | – | 4 | – | research, one docs return |
| T0015 | – | 20 | – | research, third-party copy dropped on review |

Retro: research branches each needed one return for reference hygiene (missing table links, third-party copy); briefs for research now state "owner-published only, link every saved file from the table it supports". Merge took 665 s, unchanged.

### Batch 269 (2026-12-25 19:40, main 88b4df16d)

| Task | Est h | Actual min | Factor | Note |
| --- | --- | --- | --- | --- |
| T0532 | 1.5 | 106 | 1.18 | three review returns (compiled-program test, a doc line reported but not committed) |
| T0533 | 1 | 45 | 0.75 | one return |
| T0534 | 1.5 | 11 | 0.12 | |
| T0535 | 2.5 | 53 | 0.35 | two returns (US7ASCII parity, evidence record) |
| T0543 | 1.5 | 32 | 0.36 | one return (level texts) |
| T0038 | – | 50 | – | research |

Retro: review returns dominate (T0532 1.18). Most returns were "a claim or a refusal not pinned at its place" and "reported but not committed". Briefs now ask authors to verify each claimed change with git show --stat before reporting. Merge 711 s with registry conflicts resolved in one pass.

### Batch 270 (2026-12-25 20:20, main 5b64b76ce)
| Task | Size | Est h | Actual | Note |
| --- | --- | --- | --- | --- |
| T0552 | S | 0.8 | 58 min | batch 270 |
| T0540 | S | 2 | 39 min | batch 270 |
| T0546 | S | 2 | 25 min | batch 270 |
| T0539 | S | 2 | 60 min | batch 270 |
| T0554 | S | 0.5 | 7 min | batch 270 |
| T0555 | M | 1 | 7 min | batch 270 |
| T0557 | S | 1 | 14 min | batch 270 |
Retro: first run red through T0552 (USQ077 changed an old expectation in input.rs the author had not grepped); rerun green in 705 s. Rule kept: authors grep the whole repo for replaced refusal texts. Units 3629, Oracle 126.

Retro 2026-12-25 21:28 batch 271: red on two tasks whose own runs missed the failing suites. T0548 (grammar) ran core/grammars/kg/parser/semantics/interp + golden but not cobaltite-java and cli mq_mode, which hold programs using SD/REPORT as names. T0551 and T0541 both measured a JDBC text limit on separate branches and disagree. Change: grammar briefs must also list -p cobaltite-java and cli mq_mode; two tasks touching the same runtime limit (Jdbc/CobolDatabase) are serialized, the second merging the first before review.

### Batch 271b (2026-12-25 22:05, main 45294fdc8)
| Task | Size | Est h | Actual | Note |
| --- | --- | --- | --- | --- |
| T0541 | S | 1 | 41 min | batch 271b |
| T0544 | S | 1.5 | 26 min | batch 271b |
| T0542 | S | 1 | 8 min | batch 271b |
| T0556 | S | 0.6 | 33 min | batch 271b |
| T0558 | S | 1 | 14 min | batch 271b |
| T0497 | S | 1 | 41 min | batch 271b |
| T0478 | S | 0.75 | 18 min | batch 271b |
| T0394 | S | 1.0 | 18 min | batch 271b |
| T0547 | S | 0.5 | 21 min | batch 271b |
| T0559 | S | 1 | 38 min | batch 271b |
Retro: batch 271 red (T0548 reserved words in test programs; T0551 vs T0541 JDBC limit); 271b red twice with T0461 (intermittent -1012 in cli oracle), green without it. Units 3651, Oracle 130. Lesson: Java runtime changes touching run() startup must run cli --features oracle tests before review.

### Batch 272 (2026-12-25 22:08-23:13, ~65 min, 3 full runs)

- Merged T0548 T0378 T0574 (main ea4d11447). T0551 out (USQ077 conflict in its test). Runs 1-2 hit the Oracle -1012 flake (T0582).
- Retro: the -1012 flake under full-merge4 cost two extra full runs here and made me drop T0461 wrongly from 271b. Rule: a tip whose tests do not reach the failing code is not dropped for an Oracle flake; rerun, and keep oracle.log.

### Batch 273 (2026-12-25 23:19-23:39, ~20 min, 1 full run)

- Merged T0512 T0566 T0568 T0461 T0567 (main 91307ac59). No Oracle flake this run. Merge-tester added 290c22bba: T0567 had not regenerated Unspecified.java.
- Retro: a task adding registry points must regenerate Unspecified.java and the doc totals itself; add to briefs that register points.

### Batch 274-276 (2026-12-26 00:18-01:06)
- 274: T0578 T0579 merged (321bf9908); T0551 dropped (JDBC probe row varied under load: Oracle cursor sharing, fixed in 108c0a712).
- 275: T0581 T0582 T0576 merged first run (38dfd64b1); 0 listener refusals at PROCESSES 400.
- 276: T0551 T0588 T0594(+T0592) T0597 merged first run (a480da89b); full-merge4.sh now prints the listener report.
- Retro: a probe that runs one statement text at several bind lengths can flip under load (shared cursor): probe statements get unique text (rule for oracle tests). PM sent a fix to a reviewer agent by mistake (lost ~5 min): check the agent's role before SendMessage. Box idle-stopped between batches (no cargo 8 min): start the merge test before the last task leaves EC2.

### Batch 277 (2026-12-26 02:39, main c89bf5c76)
| Task | Size | Est h | Actual | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0564 | M | 2 | 67 min | 0.56 | Fujitsu, ILE and others done too; one review return |
| T0580 | M | 3 | 41 min | 0.23 | passed review at once |
| T0589 | S | 4 | 50 min | 0.21 | two review returns |
| T0602 | M | 3 | 28 min | 0.16 | one review return |
| T0603 | M | 3 | 44 min | 0.24 | one review return |
| T0618 | S | 0.8 | 9 min | 0.19 | |
Retro: green on the first run, 863 s, 3743 unit tests, Oracle 137. Median |factor - 1| of the 6: 0.78, still far over: runtime M tasks take 0.5-1 h, so new M runtime tasks are estimated at 1 h. Causes of the review returns: a new refusal without a point code (T0603), a transaction rule of the same page not followed to the commit (T0589), a manual cited but not in reference/ (T0589). Briefs now say: a refusal for silence of the manual is registered at once; a cited manual is in reference/ in the same batch; read the whole page of a status code, not only its row.

### Batch 278 (2026-12-26 03:23, main 5c52be314)
| Task | Size | Est h | Actual | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0605 | M | 3 | 89 min | 0.49 | one review return (default PICX in a block untested); multi-byte tests found a second defect |
| T0577 | S | 0.7 | 20 min | 0.48 | the hole of the brief did not reproduce; wrong codes found beside it |
Retro: green on the first run, 897 s, 3747 unit tests, Oracle 139. Median |factor - 1| of the last 8: 0.77. A finished commit (T0621) sat 5 min unseen because its agent went on with a second task: with two tasks in one worktree the brief must ask for a report after the first. Oracle text tests must include double-byte data from the start.

### Batch 279 (2026-12-26 05:28, main d6a30128a)
| Task | Size | Est h | Actual | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0621 | S | 0.4 | 10 min | 0.42 | missed batch 278 by minutes |
| T0619 | M | 1 | 52 min | 0.87 | three review rounds; its word list was missing in the language server, found by the batch |
| T0607 | M | 1.5 | 53 min | 0.59 | 7 review points, green on the first run |
| T0596 | M | 1.5 | 57 min | 0.63 | two review returns |
| T0622 | S | 0.7 | 37 min | 0.88 | two review returns, graph defects found beside it |
| T0631 | S | 0.4 | 9 min | 0.37 | follow-up of T0622 |
| T0623 | S | 0.7 | 37 min | 0.88 | Oracle at JA16SJIS found a lost byte which review had passed |
| T0571 | M | 0.7 | 48 min | 1.14 | the reason of the brief did not hold; the CALL exception had no effect in Oracle |
| T0545 | S | 0.5 | 14 min | 0.47 | one test wrong |
| T0624 | M | 1 | 37 min | 0.62 | 5 review points; new warning channel |
| T0575 | S | 0.7 | 20 min | 0.48 | passed at once |
| T0561 | S | 0.7 | 34 min | 0.81 | 8 review points in two rounds; Method 4 split off (T0632) |
| T0606 | S | 0.4 | 5 min | 0.21 | passed at once |
| T0620 | S | 0.4 | 2 min | 0.08 | docs only |
| T0636 | S | 0.4 | 33 min | 1.38 | from T0629; scope grew to FLAG* and ANS85 |
| T0604 | M | 0.8 | 40 min | 0.83 | 7 review points |
| T0638 | S | 0.5 | 11 min | 0.37 | follow-up of T0604 |
| T0629 | S | 0.4 | 13 min | 0.54 | research |
Sum: 12.7 h estimated, 8.5 h actual, ratio 0.67; median factor 0.60, median |factor - 1| 0.40 (batch 278: 0.77).
Box: 04:17 to 05:29, 1.2 h, about 2.5-3.5 USD, for 17 tasks (approved: 2-2.5 h, 4-7 USD). Two full runs (835 s, 787 s); the first failed in one test.
Retro: writing and reviewing everything before the box starts works: 7 of 9 worktrees needed no change of product code after the first compile, and reading alone caught tests that would have failed. What reading did not find, Oracle did (T0623, T0571): text binds need both databases. Rules: (1) a new file in words/ needs the cobaltite-lsp tests in the task itself; (2) builds of several worktrees go to /dev/shm (loginctl enable-linger, else logind wipes it); (3) merge conflicts are resolved while the last tasks are still tested; (4) the last tip came 17 min after the others: give Oracle tasks the box first.

### Batch 280 (2026-12-26 10:30, main df52d6b2f)
| Task | Size | Est h | Actual | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0601 | M | 2 | 7 min | 0.06 | the cap was right already |
| T0632 | M | 1.4 | 31 min | 0.37 | |
| T0633 | S | 0.5 | 23 min | 0.77 | two defects found by the first test run |
| T0634 | S | 0.8 | 17 min | 0.35 | |
| T0635 | S | 0.5 | 25 min | 0.83 | |
| T0637 | S | 0.6 | 39 min | 1.08 | green on the first compile |
| T0640 | M | 0.8 | 71 min | 1.48 | three review rounds; a time limit designed in and taken out again |
| T0641 | M | 1 | 51 min | 0.85 | LOCKING of MS missed at first |
| T0643 | S | 0.4 | 6 min | 0.25 | |
| T0644 | S | 0.3 | 2 min | 0.11 | tests only |
| T0645 | S | 0.4 | 5 min | 0.21 | |
| T0646 | S | 0.3 | 15 min | 0.83 | Oracle confirmed ORA-00908 |
| T0647 | S | 0.5 | 14 min | 0.47 | the PM changed the unsigned rule twice |
| T0648 | S | 0.5 | 22 min | 0.73 | |
| T0649 | S | 0.5 | 50 min | 1.67 | carries the EC2 time of the 8 tasks of its worktree |
Sum: 10.5 h estimated, 6.3 h actual, ratio 0.60; median factor 0.73, median |factor - 1| 0.53 (batch 279: 0.40).
Box: 09:31 to 10:32, 1.0 h, about 2-3 USD, for 15 tasks (approved: 1.2-2 h, 2.5-6 USD). One full run, green at once (900 s). About 2 h of downtime before it (usage limit, 06:2x to 08:28).
Retro: less exact than batch 279: tiny follow-ups (2 to 7 min) were estimated at 0.3 to 0.4 h; from now 0.15 h for a follow-up in code the same agent has open. The unsigned rule went back and forth because the readmes in reference/ were not searched before the decision: before a rule on Pro*COBOL data types is decided, search the readmes too. A behaviour that depends on time is no refusal: wait and warn. Late fixes during the test run were re-reviewed in parallel with the full run, which cost no box time.

### Batch 281 (2026-12-26 17:18, main 100506891)
| Task | Size | Est h | Actual | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0513 | M | 2.5 | 69 min | 0.46 | PostgreSQL drives CALL differently: three rounds on the box |
| T0526 | S | 2 | 27 min | 0.23 |  |
| T0569 | S | 1.5 | 12 min | 0.13 |  |
| T0595 | M | 3 | 59 min | 0.33 |  |
| T0609 | M | 2.5 | 55 min | 0.37 | two reviews |
| T0611 | S | 0.5 | 6 min | 0.20 |  |
| T0616 | M | 3.5 | 62 min | 0.30 | four reviews |
| T0626 | S | 0.8 | 15 min | 0.31 |  |
| T0628 | M | 1.5 | 3 min | 0.03 | narrowed to piece A; B to D are T0666 to T0675 |
| T0650 | M | 1 | 39 min | 0.65 |  |
| T0653 | S | 0.4 | 21 min | 0.87 |  |
| T0655 | S | 0.4 | 17 min | 0.71 |  |
| T0656 | S | 0.7 | 39 min | 0.93 | last fix 25 min before the end of the box |
| T0660 | M | 1.2 | 66 min | 0.92 |  |
| T0661 | S | 0.7 | 71 min | 1.69 | five reviews; recursion and shared storage in Java |
| T0662 | S | 0.3 | 109 min | 6.06 | carries the 99 EC2 minutes of its six tasks |
Sum: 22.5 h estimated, 11.2 h actual, ratio 0.50; median factor 0.46, median |factor - 1| 0.67 (batch 280: 0.53; both without T0628, which was narrowed).
Box: 14:32 to 17:19, 2.8 h, about 5.5-8 USD, for 16 tasks (approved: 1.2-2.5 h, 2.5-7 USD): over the estimate. Two full runs and one reduced run, all green.
Retro: the six Pro*COBOL tasks took 99 minutes on the box, ten times the others, and held up the merge; four worktrees were ready after 30 minutes. Reading finds no difference between drivers or between Java and run at Oracle. From now: Oracle tasks get an EC2 estimate of their own (15 minutes for each task with Java), at most three in one worktree, and a refusal that a review asks for is checked against main for programs it stops (the keepEmpty refusal came from a review and was a regression). A fix can be tested on the merged tree before its commit when the trees are compared after it: it saved about 10 minutes.

### Batch 282 (2026-12-26 20:35, main bb79e92c7)
| Task | Size | Est h | Actual | Factor | Note |
| --- | --- | --- | --- | --- | --- |
| T0689 | M | 2.6 | 69 min | 0.44 | rules as data, steps 0 and 1 |
| T0677 | S | 0.6 | 29 min | 0.81 |  |
| T0678 | S | 0.8 | 25 min | 0.52 |  |
| T0679 | S | 0.8 | 23 min | 0.48 |  |
| T0676 | M | 1.5 | 53 min | 0.59 |  |
| T0685 | S | 0.6 | 71 min | 1.97 | several reviews |
| T0663 | S | 0.5 | 54 min | 1.80 | several reviews |
| T0684 | S | 0.3 | 35 min | 1.94 |  |
| T0686 | S | 0.6 | 96 min | 2.67 | Oracle, a run lost to a wrong upload |
| T0657 | S | 1 | 17 min | 0.28 | research |
| T0692 | S | 0.6 | 36 min | 1.00 | research |
| T0701 | S | 1.0 | 6 min | 0.10 | pm |
| T0724 | M | 1 | 10 min | 0.17 | docs |
| T0687 | S | 0.6 | 24 min | 0.67 | research |
Sum: 12.5 h estimated, 9.1 h actual, ratio 0.73; median factor 0.63, median |factor - 1| 0.64 (batch 281: 0.67).
Box: 18:36 to 20:37, 2.0 h, about 4-6 USD, for 9 tasks of the batch and the tests of about 10 tasks of the next one (approved: 2.5-3 h, 5-9 USD). Two full runs: in the first only docs_contents failed, because COBALTITE_WRITE_OVERVIEW=1 rewrote the pages while that test read them.
Retro: CPU use was about 21 % in the first hour (returns of reviews, one upload of a plain HEAD because drive C was full, no code of the next batch ready), about 60 % after it. From now: the next batch is written before the start; a return that takes over 15 minutes leaves the batch; the overview runs before the tests, never beside them. Pro*COBOL fixes at a real database took 2 to 2.7 times their estimate, other code about half: small Oracle tasks are estimated at 1.2 h, not 0.6.

### Batch 283 (2026-12-27 02:55, main d97682a06)
| Task | Size | Est h | Actual | Factor |
| --- | --- | --- | --- | --- |
| T0743 | S | 0.4 | 33 min | 1.38 |
| T0744 | S | 0.5 | 47 min | 1.57 |
| T0668 | S | 0.15 | counted elsewhere | - |
| T0712 | S | 0.3 | 5 min | 0.28 |
| T0715 | S | 0.4 | 15 min | 0.63 |
| T0716 | S | 0.4 | 5 min | 0.21 |
| T0736 | S | 0.3 | 6 min | 0.33 |
| T0745 | S | 0.3 | 5 min | 0.28 |
| T0713 | S | 0.4 | 28 min | 1.17 |
| T0730 | M | 1.5 | 42 min | 0.47 |
| T0725 | L | 3 | 89 min | 0.49 |
| T0755 | S | 0.4 | 34 min | 1.42 |
| T0639 | S | 0.5 | counted elsewhere | - |
| T0762 | S | 0.5 | 56 min | 1.87 |
| T0754 | S | 0.4 | 39 min | 1.63 |
| T0759 | S | 0.8 | 70 min | 1.46 |
| T0703 | L | 3 | 126 min | 0.70 |
| T0761 | S | 0.8 | 12 min | 0.25 |
| T0760 | S | 0.6 | 43 min | 1.19 |
| T0768 | S | 0.8 | 24 min | 0.50 |
| T0756 | S | 0.4 | 10 min | 0.42 |
| T0681 | S | 0.6 | 29 min | 0.81 |
| T0682 | S | 1.2 | 56 min | 0.78 |
| T0770 | S | 0.8 | 23 min | 0.48 |
| T0746 | M | 1.2 | 90 min | 1.25 |
| T0753 | XS | 0.2 | 3 min | 0.25 |
| T0763 | M | 2 | 39 min | 0.33 |
| T0777 | M | 1.5 | 107 min | 1.19 |
Sum: 23.4 h estimated, 17.3 h actual, ratio 0.74; median factor 0.66, median |factor - 1| 0.51
(batch 282: median |factor - 1| 0.64; counting shares of shared sessions.)
Box: 00:45 to 02:51, 2.1 h, Spot 1.38 USD an hour, about 3.2 USD with tax, for 28 tasks merged and 11 tested on their own lines (approved: 3 h, 4-9 USD). CPU 56 % on average, 5-minute values between 5 and 100. Spot took the box 4 minutes into the last full test; the early full test (d97682a06) was the version pushed.
Retro: the early full test, run while two lines were still open, saved the round: 28 tasks are in main although the box was lost. From now: every round runs a full test as soon as most lines are in, tags it, and joins late lines after it. Loss of time: a file-lock test waited for itself for about 50 minutes, noticed late because only the total CPU was watched. From now: at each check look at the age of each line's own process; a test which waits for a lock has a time limit in the test.

### Batches 284 to 286 (2026-12-27 13:10, main 91fe02e7a)

49 tasks closed: 59.9 h estimated, 26.4 h actual, ratio 0.44; median factor 0.47, median |factor - 1| 0.56 (batch 283: 0.51). Per task: `estimate_h` and `actual_min` in tasks/done/.
Over the estimate: T0752 2.26 (three review rounds), T0799 1.83 and T0813 1.38 (research which grew), T0667 1.54 (the owner of a lock on Windows), T0782 1.31, T0786 1.29. Far under it: strict-mode tasks (T0487, T0489, T0490: 0.18 to 0.30) and joined SQL tasks (0.17 to 0.25).
Box: 09:30 to about 12:12, 2.7 h, Spot 1.38 USD an hour, about 4 USD with tax (approved: 3 h, 3-6 USD). CPU 63 % on average (batch 283: 56 %), 5-minute values between 26 and 100 until 12:00.
Retro:
- The usage limit cut all agents off at 12:01, a minute after the last full test; nothing was lost, but the box ran idle until it stopped itself, and the push waited an hour. From now: from the start of the last full test, only the merger and at most two others work.
- Two of three full tests were red by a test and not by the product (a statement left in the shared pool of Oracle; a wait of 200 ms on a loaded machine). From now: reviewers ask of each new test whether it holds on a second run at the same database and on a loaded machine.
- Main 56246a6e8 was red on GitHub's Windows machine (T0829), which no run here had shown. From now: lock and file tests are run on this workstation too, before the push, when a batch changes them.
- Strict-mode tasks: use 0.3 x the raw guess; review of a mark needs the examples of the manuals of the versions it excludes.

### Batch 287 (2026-12-27 14:56, main 2e8aa757f)

12 tasks closed: 7.7 h estimated, 6.4 h actual, ratio 0.83; median factor 0.70, median |factor - 1| 0.38 (batches 284 to 286: 0.56). Per task: tasks/done/.
Over the estimate: T0818 2.42 (three review rounds about where NULL may stand), T0832 1.30 (second full test).
Box: 13:19 to 15:01, 1.7 h, Spot 1.38 USD an hour, about 2.6 USD with tax (approved: 3 h, 3-6 USD). CPU 55 % on average; 18 to 41 % until 13:50, 62 to 92 % from 14:00.
Retro:
- The first full test was red by a rule about the structure of the policy questions (`no_new_questions_for_the_dialect`), which the author had not run. From now: whoever adds or moves a policy point runs `-p cobaltite-rules` whole before committing.
- GitHub's Windows machine stopped a test at its own limit of 600 s, because programs were compiled while a file was held (T0843). From now: a test with a time limit does its slow preparation before the limit starts.
- The first 23 minutes of the round had the CPU at about 30 %: patches were still being corrected after the reviews. From now: the start is asked for when all patches of the round have passed their review.

### Batch 288 (2026-12-27 17:37, main 279f4e789)

23 tasks closed (22 and the merge). Sum: 14.7 h estimated, 14.8 h actual, ratio 1.00; median factor 1.04, median |factor - 1| 0.40. Per task: tasks/done/.
Over the estimate: T0833 to T0843 found by reviews were small on paper and grew by further findings (T0837 1.87: COBDIR with several paths; T0841 1.79; T0839 1.81: three reviews). Under it: T0674.
Box: 16:10 to 17:38, 1.5 h, Spot 1.38 USD an hour, about 2.3 USD with tax (approved: 3 h, 3-5 USD). CPU 39 % on average (batch 287: 55 %), 10-minute values between 16 and 80.
Retro:
- All patches were reviewed before the start, and the whole round took 1.5 h from start to push: the shortest for more than 20 tasks. The start can be asked for as soon as the last review runs.
- The CPU was low all the same: tests written with the box off get their first corrections on it, by one agent for each line, each waiting for the next run. From now: while the box is up, a line runs its whole list in one go, collects all failures and corrects them together; the first full test of what is in runs beside it.
- Reviews of a patch found faults which main had already (screens stopped after CONNECT, cobol.dir left out in silence). From now: the brief of a review asks for "the same fault elsewhere, on main too".
- The connection was lost for 10 minutes (new address after a restart of the router); the test went on at the box. T0852 makes the full test independent of the connection.
- One red test came from the JVM (T0852), none from the product.

### Batch 289 (2026-12-27 21:43, main 3d3c97cf4)

7 tasks closed, and parts of T0690 (steps 1 and 2 of 5, 30 min), T0844 (A and B, 87 min) and T0842 (first part, 74 min). Closed: 3.7 h estimated, 3.7 h actual, ratio 0.99; median factor 1.08, median |factor - 1| 0.79 (batch 288: 0.40), on seven small tasks. Per task: tasks/done/.
Over the estimate: T0850 1.83 (four looks of the reviewer, a new author), T0704 3.17 (its time has the EC2 run of the whole chain T0697 to T0706; the three tasks T0704 to T0706 together 0.73). Under it: T0697 0.42, T0705, T0706.
Box: 19:59 to 21:36, 1.6 h, Spot 1.38 USD an hour, about 2.5 USD with tax (approved: 3 h, 3-5 USD). CPU 40 % on average; 60 to 71 % from 20:15 to 20:45, under 15 % from 20:45 to 21:05.
Retro:
- The merged tree was built before the start and tested complete while the authors ran their lists: all failures between tasks were known 35 minutes after the start. Keep it.
- The 20 idle minutes were the wait for one line (three PL/SQL tasks in one worktree, a probe on Oracle first). From now: tasks which wait for a probe have a worktree of their own, and the probe is run at the end of the round before.
- The late review found a wrong error number after the tests were green. From now: what a probe changes gets its case for each measured line, before the commit.
- The estimate of a chain in one worktree is compared as a sum, not by task.

### Batch 290 (2026-12-29 00:09, main cc7372aff)

9 tasks closed: 18.8 h estimated, 42.5 h actual, ratio 2.26; median factor 2.71, median |factor - 1| 1.71. By task: T0690 2.62, T0693 5.61, T0844 2.71, T0707 1.66, T0855 3.44, T0842 3.34, T0856 3.67, T0608 1.52, T0599 1.30.
Cost: pool about 3.9 USD on 12-28, 0.3 USD until the push on 12-29; the 128-core box ran 2 minutes to save its data and is destroyed.
Retro:
- Every task was over its estimate. Causes: a move of the development machine and a change of model in the middle, builds on 4 cores until the pool was there, and several rounds of review of large diffs (T0844, T0707, T0842).
- The merged tree was compiled and tested as a whole only at the end: 18 failures between tasks appeared late. Changed: testing.md, whole workspace on the pool as soon as the merged tree compiles.
- What only a real Oracle shows (error numbers beside a CLOB) came out in the last full run. Changed: a PL/SQL task runs by_oracle on the pool before its first review.
- The PM waited for the test instead of starting the next batch. Changed: the next batch starts when the full test starts, from the tip of the batch.
- The split full test takes 13 to 17 minutes on 3 pool machines, so no large box is needed.

### Review returns (2026-12-29, asked by the user)

Basis: the review verdicts of batch 290. One of 9 tasks (T0693) passed its first review.

| Cause | Seen in |
| --- | --- |
| Sent to review without having been compiled or run (no machine at the time) | compile errors in T0608, T0707, T0842, T0844; a rule file that cannot be read and a failing test in T0690 |
| A case next to the one worked on was not thought of | T0707 (WRITE FROM, ADDRESS OF in conditions, GIVING), T0842 (IN, BETWEEN, CASE, LIKE), T0844 (close order, second SELECT, Java), T0599, T0862 |
| A claim or refusal without a test at its place, or called measured without a measurement | T0608, T0707, T0842, T0844 |
| Docs or inventory not in step | T0608, T0690, T0707, T0844, T0855 |

The self-check of testing.md named the last two before and did not prevent them: a sentence is no gate. Changed: case table before the code, looked at by the reviewer; no review without a compiled commit and its counts; precheck.sh (T0863); all findings in the first round.
Measure: share of tasks passing the first review, 11 % in batch 290; aim 50 % in batch 291.

### Batch 291 (2026-12-29 03:13, main 34af1c436)

13 tasks, and step 1 of T0864 and part of T0698. Full test split in the pool: 1012 s, 5182 passed; build 166 s, running 759 s.

| Task | Size | Estimate h | Actual | Factor |
| --- | --- | --- | --- | --- |
| T0862 | S | 0.8 | 23 min | 0.48 |
| T0853 | M | 2 | 37 min | 0.31 |
| T0773 | M | 2 | 11 min | 0.09 |
| T0670 | S | 0.5 | 31 min | 1.03 |
| T0675 | M | 0.6 | 38 min | 1.06 |
| T0652 | S | 0.2 | 8 min | 0.67 |
| T0658 | S | 0.2 | 8 min | 0.67 |
| T0867 | S | 0.6 | 84 min | 2.33 |
| T0570 | S | 1 | 89 min | 1.48 |
| T0659 | S | 0.5 | 40 min | 1.33 |
| T0905 | S | 1.5 | 56 min | 0.62 |
| T0858 | S | 0.4 | 40 min | 1.67 |
| T0866 | S | 0.7 | 99 min | 2.36 |

Median |factor - 1| of the last 10: 0.36.

- First review passed: 5 of 15 (batch 290: 11 %; aim was 50 %). Main reason of a return: a case nobody had written down.
- Actual times of small tasks (0.2 to 0.7 h) are up to three times the estimate where a review came back: T0866, T0867, T0570. A task with a behaviour change is estimated at 1 h at least.
- Two red Oracle tests were wrong in the test: `compile` without `native::options()`, hidden by old builds in the target folder. A fresh folder shows it: the reviewer looks at every `compile` call of a new test.
- Lost time: no sccache on the machines, more than 3 builds each, full disks; 22 agents wrote while 2 machines worked. Changed: `pool-queue.md` names the place of each task, `~/.cobaltite/pool-watch.sh` runs all the time and wakes the PM at an idle or overloaded machine, T0931 shares the builds.

### Batch 292 (2026-12-29 05:57, main 3f53c385f)

27 tasks. Full test split in the pool: 1344 s (786 s debug, 649 s release, the rest Oracle), 5337 debug tests; 5 failures, all in tests or scripts, corrected and run again on the final tree; COBOL 85 equal in three dialects, in Java and compiled. ODBC 67 passed.

| Task | Size | Estimate h | Actual | Factor |
| --- | --- | --- | --- | --- |
| T0873 | L | 4 | 67 min | 0.28 |
| T0889 | M | 3 | 50 min | 0.28 |
| T0878 | L | 4 | 135 min | 0.56 |
| T0923 | M | 3 | 97 min | 0.54 |
| T0888 | L | 5 | 101 min | 0.34 |
| T0859 | M | 1 | 244 min | 4.07 |
| T0875 | S | 2 | 39 min | 0.33 |
| T0854 | S | 0.5 | 103 min | 3.43 |
| T0865 | S | 0.7 | 102 min | 2.43 |
| T0920 | M | 4 | 121 min | 0.50 |
| T0915 | M | 5 | 57 min | 0.19 |
| T0882 | M | 2 | 149 min | 1.24 |
| T0710 | M | 1.2 | 159 min | 2.21 |
| T0868 | S | 0.8 | 79 min | 1.65 |
| T0932 | S | 0.4 | 12 min | 0.50 |
| T0938 | S | 1 | 35 min | 0.58 |
| T0946 | S | 0.5 | 8 min | 0.27 |
| T0897 | M | 2 | 78 min | 0.65 |
| T0698 | S | 0.6 | 149 min | 4.14 |
| T0906 | S | 2 | 75 min | 0.62 |
| T0926 | S | 2.5 | 62 min | 0.41 |
| T0864 | M | 1.5 | 169 min | 1.88 |
| T0891 | M | 2 | 55 min | 0.46 |
| T0894 | M | 2 | 45 min | 0.38 |
| T0871 | M | 2 | 26 min | 0.22 |
| T0951 | M | 3 | 39 min | 0.22 |
| T0950 | M | 3 | 62 min | 0.34 |

Median |factor - 1| of the last 10: 0.64 (batch 291: 0.36), so worse. Median factor of the batch: 0.50.

- First review passed: 3 of 24.
- Estimates: new tasks of audits, tools and research take a third to a half of the estimate; behaviour changes which came back from a review two to four times (T0859, T0854, T0698, T0710). Changed: audits and research at 1 h; a behaviour change with versions or files at 2 h at least.
- The 5 failures of the full test came from merging: a list of known differences and an old state in a table which another task had made true, a java start without the common option, and the Oracle part without the native runtime (hidden in full folders). Changed: tools/oracle-test.sh and pool-lane.sh build it; flow_trace, unit_test and design_cases are run on the merged tree before the full test.
- Lost time: the shared machine at a load of 200 to 360 with 13 to 22 runs, precheck there took 7 to 12 minutes instead of 2.

### Batch 294 (pushed 2026-12-29 12:47, 341613ef3; 71 tasks closed, 28 of them older ones which were done and not closed)

- Its code was complete at about 10:00; the corrections and the last comparison took almost three hours: lists of known differences written by hand, a correction which had to be taken out again (f206bc639), and a Spot machine taken back in the middle of the last run.
- In the last 24 hours 268 tasks were added and 73 closed (before the 71 were closed): every finding became a task, no limit on tasks in work, batches of over 100. Changed: README "Convergence" (at most 40 in work, classes A/B/C, two review rounds, 25 to 40 tasks in a batch), six tasks for the roots, `burn.py` in every report.
- Machines with 12 runs at once were slower for all: at most 5 now; one changed case takes 8 s instead of a whole table (374 to 558 s).
- A finished task is closed when its batch is pushed, by a script which checks its commits.

### Batch 295 (pushed 2026-12-29 15:58, c4fe90c5e; 32 tasks closed, 90.5 h estimated; 10 dropped ones filed)

- First reviews passed: 34 of 99 (batch 291: 3 of 24).
- The full test (3 machines, 31 minutes) found one defect which no task had seen: a refused program with a CALL of a file routine never ended (T1022 with the order of the lowering). Its author had run the tests of the area, not those of the class library. Changed: `tests-for.tsv` names pcw for `cobaltite-ir/src/lower.rs`.
- The rest was red for lists: 50 lines of known differences and one expectation of an Oracle sample.
- The first rerun of what was red was green without having run: the manuals were not on the machine (two tests skip) and three_ways took a sample of 351 of 34628 programs. Seen by the seconds. It cost 15 minutes. Changed: `pool-run.sh` brings the manuals and warns, skill `ec2` says how to read a green result.
- Actual minutes are missing in most of these tasks, so no factor is computed from them.
- Found while batch 296 was joined: nine reviewed tasks in four worktrees and T0885 (returned three times, corrected at 07:03, never given a machine) were on no list. Cause: the list of a batch was written from reports, not from the ledger. Changed: before a batch is joined, every task in work which the list does not name is looked up (a script, 1 minute), and `progress.py` counts a batch by the tasks' own `batch:`.

### Batch 296 (pushed 2026-12-29 21:08, 62060e865 and 6ca964923; 78 tasks closed, 199.3 h estimated)

- Time is recorded in 17 of the 78: median factor 0.42, median |factor - 1| 0.59. The research and row tasks took 0.03 to 0.25, those with several returns 1.2 to 1.7 (T0885 1.74, T0907 1.33, T0911 1.24). Changed: a task without a closed session under "## Time" goes back to its author at the review.
- Full test: 31 minutes on 3 machines, 20 on 4. My estimate for 4 was 12. three_ways beside an Oracle suite is the longest part (T0931 parts them).
- The full test was green on two wrong GnuCOBOL results. The comparison of the results of run with the old command found them, and about 170 programs which were compared only as refused. Changed: every changed result gets its cause and task before the push, not after it.
- Two tasks counted for the batch were not in it, or only in part (T1017, T1123): seen when the join list was compared with the ledger at the end. Changed: that comparison belongs before the join.
- Case tables reviewed before the code (T0922, T0886, T0913, T1133) found wrong briefs and wrong expectations before anything was compiled. From batch 297 on this is the rule for every task with new behaviour; after a second return the PM splits the task or gives it to another author.

### Batch 297, first part (pushed 2026-12-30 03:13, 6a6b5bda6; 8 tasks closed, 32.2 h estimated)

- Pushed 6 hours after batch 296, while six other tasks of the batch were still returned: what was through no longer waits for the last. Kept as a rule (README, "Convergence").
- Full test 20 minutes on 3 machines (31 before) with the cache of javac. It found one defect which the unit test did not run: a packed MOVE of GnuCOBOL in Java (T1133), seen only by three_ways. Changed: a change of a number's bytes in Java runs three_ways for all dialects in its unit test.
- The correction after the full test cost 20 minutes more, as the rest ran after three_ways and on one shared machine.
- The first whole run of 297b left out three_ways to save time, and the full test was then red only there: 20 lines, one more round of about 25 minutes. Changed: the first run of a joined tree has three_ways in it.

### Batch 297, second part (pushed 2026-12-30 05:28, cd678f834; 9 tasks closed, 40 h estimated; with it slice C of T0739)

- First reviews passed in batch 297 (18 tasks): design 5, code 6, unit test 11. Returns: 53, 29, 10. Half of all came from five tasks (T1126, T1017, T0886, T1009, T1118), which changed the same statements in run, compiled and Java at the same time. Changed (user, 2026-12-30): the points of the review are written before the work, and nothing is handed over without a self-check with proof; the bar of the review stays.
- Of those returns the ones after the join found real wrong results: a file emptied before the stop (Java), a stop lost, two GnuCOBOL results. They came where two tasks met. Changed: tasks which change one function go one after the other, not beside each other.
- From "all code there" (03:00) to the push 2 h 28 min: corrections of the seams 70 min, full test 19, the lines of three_ways 55 (they were left out of the first run of the joined tree). Next time the first run is whole.
- Windows: the job of GitHub ends at 120 minutes and never reaches interp and java. The split waits for the user's scope.

## Retrospective of batch 298 (2026-12-30 08:38)

| Task | Kind | Estimate h | Actual min | Factor | Returns design / code / unit |
| --- | --- | --- | --- | --- | --- |
| T1063 | impl | 3.0 | 219 | 1.22 | 4 / 2 / 0 |
| T1137 | impl | 3.5 | 171 | 0.81 | 4 / 1 / 1 |
| T1132 | impl | 4.0 | 211 | 0.88 | 4 / 2 / 0 |

Median of |factor - 1|: 0.19. Passed at the first review: design 0 of 3, code 0 of 3, unit 2 of 3. The estimates of these tasks are good; the loss is in the four rounds of design each. What changes: tasks of one rule only (T1161 passed the code at its first review), the review points written before the work, and a reader before the hand-over; to be judged with batch 299. The full test lost nist to want of memory: the lane now stops databases it does not use. A wrong Java result (WHN-320) was found by an integration case, not by the unit test: cases where tasks meet are worth their time.

## Retrospective of batch 299 (2026-12-30 11:07)

| Task | Estimate h | Actual min | Factor | First review: design / code / unit |
| --- | --- | --- | --- | --- |
| T0997 | 6 | 195 | 0.54 | return / return / return |
| T1165 | 2 | 245 | 2.04 | return / return / return |
| T1169 | 1.5 | 357 | 3.97 | return / return / return |
| T1170 | 1.5 | 252 | 2.80 | return / return / return |
| T1161 | 1 | 48 | 0.80 | return / pass / pass |
| T0651 and T0816 | 0.8 | 98 | 2.04 | pass, return / pass, pass / return, pass |
| T1174 | 1.5 | 45 | 0.50 | return / return / pass |

- Eight tasks, 28 min from the cut to the end of the full test, 46 min to the push. Full test: three red, all in tests. Integration cases: no wrong result of a program, one fault of the join (T0997 with T1161) found by the review of the cases, before any test.
- The four tasks which began with points written before the work (T1161, T0651, T0816, T1174) passed the first review in 1 of 4 designs, 3 of 4 codes, 3 of 4 unit tests; the four older ones in none of 12. Small tasks of one rule cost 45 to 100 min, the older ones 195 to 357.
- What is left are designs: a place beside the rule was not looked at (another level of the product, another clause, a neighbour in the same `match`, a rule file of the user). So the study has a table first: every form of the diagram x every place that asks x dialects or levels (rule in cases.md, asked by the PM in each brief since T1172).
- Machines now refuse two kinds of return by themselves: a red or old log (gate.py), a column `yes` without a call (precheck).

## Retrospective of batch 300 (2026-12-30 12:05)

| Task | Estimate h | Actual min | Factor | First review: design / code / unit |
| --- | --- | --- | --- | --- |
| T0374 | 1 | 83 | 1.38 | pass / return / return |
| T1151 | 1.5 | 105 | 1.17 | return / return / return |
| T1108 | 4 | 187 | 0.78 | (night) / return / return |
| T1172 | 1 | 183 | 3.05 | return / return / return |
| T1173 | 1.5 | 17 | 0.19 | return / pass / pass |

- Five tasks, 39 min from the cut to the push, 59 min after the push of batch 299. Four of the five were left from 299: cutting the batch at what was ready, and not waiting, brought two pushes in an hour.
- The tests of the joined tree before the full test (data tables, three_ways of the changed files, unit_test every_jvm) found four of the six red ones for a few cents; the full test had two, both in tests.
- T1172 took four rounds: its question had four dialects, each with its own book. The estimate was for one. An estimate counts dialects x clauses from now on.
- Memory: the debug lane had 313 JVMs at once and 1 GB left; it gets 16 GB of swap by itself now.

- 2026-12-30 12:28 user: the 17 old wish tasks (T0014 T0026 T0030 T0045 T0050 T0052 T0053 T0062 T0064 T0067 T0329 T0439 T0584 T0585 T0586 T0699 T0700) are NOT closed; do not ask again.

### Batch 301, pushed 2026-12-30 16:03 (c7a885a17)

| Task | Estimate h | Actual min | Factor | Reviews |
| --- | --- | --- | --- | --- |
| T1123 | 4.5 | 150 | 0.56 | return / return / pass |
| T1127 | 3 | 296 | 1.64 | return x 5 (design), 3 (code), 2 (unit) |
| T1171 | 1 | 82 | 1.37 | return / return / pass |
| T1175 | 3 | 90 | 0.50 | return / pass |
| T1176 | 1.5 | 103 | 1.14 | return / return / pass |
| T1177 | 3 | 77 | 0.43 | pass / return / return / pass |

- Median distance of the factor from 1: 0.47. Tasks on a common root (T1127) take longer than said, tasks on tests and tables (T1175, T1177) half.
- From the end of the full test (14:33) to the push 90 minutes: 28 the last fix, 25 a retest which did not start because the disk was full and then shared its machine, 20 the usage limit of the model (all agents stood from about 15:20 to 15:40). Change: a retest of a batch gets a machine of its own, and finished folders are cleaned before the full test, not after a refusal.
- The full test had five red ones, two of them faults of the product, both found by three_ways and source_units; each had passed its own unit test. Cause of both: programs of another task's table. The joined tree gets the whole tables and three_ways of its area before the full test (batch 302: done at once, one red found within 15 minutes).

### Batch 305, pushed 2026-12-31 13:00 (b5e9126f3; 17 tasks closed, tree e6eefb1fa code + 2 docs commits)

| Task | Estimate h | Actual min | Factor | Reviews |
| --- | --- | --- | --- | --- |
| T1187 | 1.5 | 168 | 1.87 | design x 7, code returns, pass |
| T1188 | 4.5 | 206 | 0.76 | return / return / pass |
| T1190 | 1.5 | 251 | 2.79 | return / pass |
| T1191 | 2.5 | 24 | 0.16 | pass |
| T1194 | 2 | 339 | 2.83 | return / pass |
| T1226 | 1.25 | n/a | n/a | return / pass |
| T1227 | 2.5 | 110 | 0.73 | return / pass |
| T1230 | 0.5 | n/a | n/a | return / pass |
| T1236 | 7.5 | 195 | 0.43 | returns / pass |
| T1250 | 5 | 482 | 1.61 | design returns, code returns, pass |
| T1256 | 6 | 268 | 0.74 | code, unit returns |
| T1257 | 3 | 303 | 1.68 | code returns |
| T1258 | 2 | 303 | 2.52 | code returns |
| T1260 | 4 | 392 | 1.63 | code, unit returns |
| T1261 | 1 | 134 | 2.23 | return / pass |
| T1269 | 1.5 | 136 | 1.51 | return / pass |
| T1271 | n/a | n/a | n/a | code returns x 7, unit return |

## Retrospective of batch 305 (2026-12-31 13:00)

- Median distance of the factor from 1 (14 tasks with numbers): 0.62. Small tasks about a rule or a message (T1194, T1190, T1258, T1261, T1187) took 1.9 to 2.8 times the estimate: each has several fronts (Rust, Java, documented words, case rows). T1191 and T1236 were over-estimated.
- From the green full test (11:14) to the push (13:02): 108 minutes for three integration evidences that the merged tree lacked: ODBC suite (37 + 99 tests, 5 min with cache), the ignored release cost test (237 s), and `precheck.sh` on the merged tree. The last ran its tests step 3936 s on one 16-core machine because the whole batch touches every crate; a `--no-tests` copy would have taken 9 min and a 32-core machine half the time. Next sprint: run the integration cases' commands while the docs check runs, not after it; use `precheck.sh --no-tests` when only docs changed after the full test; use a 32-core machine or the 4 machines of the full test.
- The full merge test took six runs: 1 red of 13 (join faults, fixed in the merge), 1 real red (Java KeyedFile length fallback from T1227's base), and 3 lost to Spot reclaims or the 900 s per-binary watchdog. `pool-merge.sh` now starts a new machine for a lost one and forwards PM_LIMIT (not needed in the green run 6, used later).
- Returns: 106 return events recorded on the day across tasks of 303/304/305/306; T1271 alone had 7 code returns and T1187 7 design returns (large tasks cut too late, reviews each time finding one more untrue row or sentence).
- Lesson for briefs: design and code checks must name the statement lists outside the slice (T1146), the shared name helper (T1134 CHAIN item), and the level-88 rule (T1253 COMP-5) before coding starts.


### Batch 306, pushed 2026-12-31 18:01 (73113778d; 13 tasks and T1296)

| Task | Estimate h | Actual min | Factor | Returns |
| --- | --- | --- | --- | --- |
| T1193 | 6.5 | n/a | n/a | design 4, code 5 |
| T0683 | 0.5 | 121 | 4.03 | design 3 |
| T1287 | 4.5 | 131 | 0.49 | design 2 |
| T0613 | 3 | 173 | 0.96 | design 2 |
| T1290 | 3 | 142 | 0.79 | design 3, code 1 |
| T1155 | 4 | 340 | 1.42 | study 1, design 3, code 1 |
| T1251 | 7 | 209 | 0.50 | design 4, code 1 |
| T1289 | 2.5 | 219 | 1.46 | design 2, code 1 |
| T1145 | 2 | 304 | 2.53 | design 1, code 2 |
| T0504 | 7 | 257 | 0.61 | study 1, design 2, code 1 |
| T1221 | 3 | 478 | 2.66 | design 4, code 2 |
| T1146 | 6 | 406 | 1.13 | study 1, design 2, code 2 |
| T1134 | 6 | 228 | 0.63 | study 1, design 3, code 1, unit 1 |

## Retrospective of batch 306 (2026-12-31 18:10)

- Median distance of the factor from 1 (12 tasks with numbers): 0.44. Tasks passed without any return: 0 of 13.
- Three full tests. The first two were red with faults which a quick check of the joined areas finds in minutes: now a join check after each merge and a quick check before the full test.
- From the green full test (17:36) to the push (18:01): 25 minutes, all for a precheck begun after the full test and lost twice (Spot, full disk). For 307 the precheck of the joined tree ends before the full test starts, and the PM takes only what comes after it (results.tsv, docs) as reason for another run.
- A finding of the text check was called harmless by the PM and by the test review, and was real (one sentence of three languages). A finding of a check is read to its end in all three languages.
- The Windows run on GitHub had failed at the checkout since 305 (a file named con.cbl) and nobody read it: the run is read after each push, and precheck knows the names now.


### Batch 307, pushed 2026-12-31 21:00 (29a360b0dc; 9 tasks and T1304)

| Task | Estimate h | Actual min | Factor | Returns |
| --- | --- | --- | --- | --- |
| T1182 | 4.5 | 320 | 1.19 | design 2, code 2 |
| T1195 | 5 | n/a | n/a | design 3, code 2 |
| T1203 | 2.5 | 211 | 1.41 | design 1, code 3, unit 1 |
| T1213 | 2 | 271 | 2.26 | design 3, code 3, unit 1 |
| T1223 | 7 | 155 | 0.37 | design 1, code 2, unit 1 |
| T1242 | 3 | 268 | 1.49 | design 1, code 1 |
| T1253 | 2 | 298 | 2.48 | design 2, code 2 |
| T1270 | 3 | 391 | 2.17 | study 1, code 3 |
| T1254 | 5 | n/a | n/a | design 1, code 2, unit 1 |
| T1304 | 4 | n/a | n/a | none |

## Retrospective of batch 307 (2026-12-31 21:05)

- Median distance of the factor from 1 (7 tasks with numbers): 0.63. Without any return: 1 of 10.
- From the push of 306 (18:01) to that of 307: 3 h. The gate stopped the first tree after 5 minutes on one machine (4 reds) and passed the second; 306 had needed two whole tests for the same.
- The full test ran on 3 places in place of 4, so the debug lane was on one machine: load 1200, two false reds. 4 places are free before the start.
- One real red (Java random) had been red in the join check of 19:22, behind a compiler warning; the warning was corrected and the test not run again. A corrected red is run again until it is green, before the full test.
- The reruns after the corrections took 45 minutes: three heavy tests of three_ways under one lock on a machine shared with another rerun, and a wrong test name (design_cases is in cobaltite-rules) which stopped the rest of three commands. For 308: the list of rerun commands is tried with `--no-run` first; three_ways alone on its machine.
- Times told to the user: 21:00, 21:30, 20:30, 22:00, 21:00 to 21:20; pushed 21:00. A time with a second one for one more round was right.
- 2027-01-01 00:51 pm: the usage limit of the account stopped all agents 00:35 to 00:50; resumed in waves, at most about 12 at once (374 agents worked on 2026-12-31).

## Retrospective of batch 308 (2027-01-01 06:29)

- From the push of 307 (21:00) to that of 308: 9.5 h. Tests and reviews of the functions were ready at 02:31; four hours went into the speed row, 50 minutes into the usage limit, and 95 minutes (04:55 to 06:29) into a question to the user which the standing permission had answered: the bound was met. All gates and bounds met: push at once.
- The speed row was forgotten until 02:31; planned suites which the script does not run start beside the full test (rule in ec2-round; 310 has beside310.sh and speed310.sh).
- 7.9 % was measured between builds at paths of different lengths; one commit built twice differs by 5 %. Speed is judged by instruction counts first, then by time of builds at paths of one length. In 309 the same count found a real fault at once (5 % in `place`).
- 34 finished tasks waited for a push: 320 hours of waiting in 24 h (view /load). A delivery takes in at most what is ready, and is pushed before the next is formed.
- Estimates: the median of actual to estimate of all kinds is 0.5 over 7 days (view /estimates, 504 tasks), but the large tasks of this delivery were 1.1 to 1.55. New factors: S and research 0.5, M and L with a design of behaviour 1.3.

## Retrospective of batch 309 (2027-01-01 07:49)

- 80 minutes after 308. Its full test had run beside 308's (03:42); what came after were corrections: one real red (own_grammar, T1268), and `check` 6 % slower, found only by the count of instructions. A task which works on the analysis of names measures `check` before its hand-in (bisect-check.sh): the bound now stands in the briefs of T1285 and T1262.
- No machine time for a fourth place: a lane was run apart; 8 binaries killed for load were green alone. 310 is planned for three machines.
- Pushed within three minutes of the passed review, without a question.

## Retrospective of batch 310 (2027-01-01 11:57)

- First delivery of the sprint 2027-01-01. From 309 (07:48) to 310: 4 h 9 min. Full test 07:26 ended 08:06, `pm_green=no` for three_ways (one real: UNSTRING exit 3 vs 255 in Java, corrected ef1febf3bd; 18 known lines) and six killed binaries (five green alone; into_moves messages red, corrected 4b2cd3e09b). Then the review returned for two missing speed rows; the second speed run revealed a real regression in analyze (+2422 %) introduced by T1268 in 309. Found at 10:56, bisected 10:58-11:13, fixed and measured 11:15-11:40, joined and pushed 11:57 (1 h after the discovery).
- The speed row: it had run last and on a machine with too little time both attempts; the instruction counts go first (as in 309) and every row must end within the run.
- A correction inside a delivery (T1409, 4b2cd3e09b, ef1febf3bd) has no gate loops: the task stays batch: -, reviewed by a quick review without gate step; gate.py's phases=[code,unit] is not honoured, so such tasks must not carry batch: ###.
- Provider change 09:43: all agents stopped; resuming on the old model failed (402 credits); fresh agents on the new model read the task files and the worktrees and went on. The HANDOVER.md written before the change was enough.
- Estimates: T1135 4 -> 4.7, T1279 5 -> 5.15 (small ones near 1), T1386 and T1409 about 0.5 (they are tool/fix tasks, no loops).

## Retrospective of batch 314 (2027-01-02 13:20)

- Sprint 2027-01-02 started 09:00 with goal "B314 (7 tasks + 1g-1) and T1450/T1451 delivered". B314 opened 09:10 with T1379 T1430 T1444 T1445 T1446 T1447 T1448 joined; it-design passed round 2 at 10:05; merge + full test 09:20-12:35 (3 h 15 min, one run pm_green=yes, 2134 s, 430 binaries 8384 passed); it 12:28-13:00 (cases 516-537, 199 checks); docs check 13:05-13:18; pushed 13:20, 18 min before the 13:38 hard stop. Start to push: 4 h 20 min.
- The merge carried 8 branches + t1297-next: migration renumbering 0006-0009 and API unions were the heavy part; the full test still ran green on the first pass because the integration design (B314-1 round 2) had named every meeting (migrations, KINDS 37, commands.txt, trial.py, board_today.py, frame.tsx/routes.tsx).
- Incident: T1460-2 design commit 45c5711b61 landed executable case rows on main marked java yes for code not yet written -> main red for ~30 min (fixed by 70c5bf98d0). Rule added to testing.md the same hour: design commits never land executable rows marked yes; gate in T1467.
- After the push the running pm-server (33d6257cf7) refused the new roles.toml (`file` permission) and fell back to the previous roles; `tools/pm/install.sh` rebuilt and installed 3b17c0d807 in ~2 min. Post-push reinstall is now the first step whenever a push touches roles.toml or API fields.
- Estimates for the delivery tasks were set the day before and held: B314-2 3 h (actual ~3 h 15), B314-3 ~40 min (actual ~32), B314-4 ~20 min (actual ~13). The tasks done after the push (T1450, T1451, T1452, T1453, T1458, T1406, T1460) had 2-3 rounds of review each, mostly on claims in selfcheck rows — the same pattern the KPT names; T1447/T1446/T1448 in this batch.
- Cost: 14.2 USD of 45 by 13:25 (three 32-core Spot machines for the full test and the it cases, one for T1460-3); 0 machine left idle.
