---
id: T1137
title: INITIALIZE whose subscript lies in what it changes: what the pages say, and the point
short: INITIALIZE 下标在被改内容内
state: ready-to-merge
priority: high
size: S
estimate_h: 3.5
owner: engineer (Claude)
worktree: ../koopa-rs-c-t1137-initialize
branch: t1137-initialize-code
depends: [T1126]
claims: []
progress: 100
actual_min: 171
batch: 298
---

## Brief

Taken out of T1126. Question: INITIALIZE G(I) / GE(I) where the subscript is in the storage the statement changes: evaluated once before, or again for each elementary item? Micro Focus, IBM, ISO 1985, GC. Start: docs/evidence/README.md#subscripts-by-the-general-rule and design/evaluate-when.md section 6 in worktree koopa-rs-t1126-evaluate-when (db5729cb4), review 2 in tasks/T1126 points 1 and 2. First the full search (skill evidence-search: vendor examples, other versions, web in three languages), then design and rows: a refusal asks what is certainly the same storage, so that a table and its subscript as two parameters still run; rows for both in LINKAGE and only one; code, message and --unspecified example. Then the loops of README, Stages.

Rows taken out of T1126: ~/.cobaltite/patches/batch297/t1126/part-b/initialize-for-T1137.tsv

## Log
- 2026-12-30 PM: decided 1a, 2a (IBM, ISO:1985, RM, MF; C of the old K), 3a, 4a. Slices 1 and 2 here, coded after T1126; GC later. Also here: Java, `INITIALIZE A(I) REPLACING NUMERIC-EDITED BY 5` drops the subscript and javac rejects it (statements.rs:774).

- 2026-12-30 00:06 task-investigator: study written, studies/T1137.md. progress 100 % is of loop 0 only. Pages read, cobc 3.2 measured, run and Java tried, web searched. No code, no commit.

- 2026-12-30 00:44 internal-designer: design written, design/evaluate-when.md section 12, rows WHN-200 to 249 (243 not used), T1126 tip a743dbf69 merged. Programs tried with run (5 dialects) and Java: ~/.cobaltite/scratch-moved/T1137/design. Compiled programs only read. progress 30 % = design done, code and unit test open.

- 2026-12-30 00:52 internal-designer: review 1 answered, all five points; rows WHN-243 and 250 to 258 added, so 59 rows (200 to 258). Not reviewed again.

- 2026-12-30 01:05 internal-designer: review 2 answered; rows WHN-259 to 262, 63 in all. The looks of Java with GnuCOBOL are T1118 (its review 5, point 2); section 12 links to calls.md for it.
- 2026-12-30 05:01 engineer: merged t1137-initialize (aac9d113d); code, rows, guide in en, zh, ja written; all rows right with run, compiled and Java where these have the form (83 programs). Compared with 260b00775 on 683 programs (`~/.cobaltite/scratch-moved/T1137/code/trial1.log`). Found by the self-check: USE FOR DEBUGGING of ISO 1985 compared the text of a held subscript; corrected with a test in debugging.rs. progress 85 % = code and rows done; comparison of results_of_run with the base, precheck and commit open.
- 2026-12-30 05:29 engineer: committed eebb2aed8 and 342aa0ad6; precheck ok but for `results`, whose 4 programs are those of 260b00775. progress 95 % = code and unit test done, not reviewed.
- 2026-12-30 05:48 engineer: reviews answered, 18cb70ea2 on the merge of cd678f834 (61eeecde7). Debugging section by HRLHLHDEBU0A and XV-8; also for `INITIALIZE C(K) K` and a group with its subscript in it, wrong on main too. Rows 263 to 269 (264 and 268: memory of CBL_ALLOC_MEM, case 43 of it/B298.md). GnuCOBOL measured: `~/.cobaltite/scratch-moved/T1137/code/cobc/results.txt`. precheck against cd678f834: all ok.
- 2026-12-30 06:14 engineer: 47770e949, the two points of the design review. No WHN id was left: 266 took the form of 267 (group), 263 that with two subscripts, and WHN-267 is now the defect row (ALL REFERENCES OF an item of which nothing is set). evaluate_when 14/14, design_cases 5/5, docs_contents 3/3.
- 2026-12-30 06:18 engineer: 0400cf0ff, unit test review: WHN-269 (third statement) in all three ways, WHN-248 with lint and executed; columns of all rows 200 to 269 compared with what their tests run: no other gap. Log: round5.log.
- 2026-12-30 07:24 engineer: on batch298: f679a708f (D right behind T in five programs), ebc859184 (three_ways reads evaluate_when_programs.txt, floating_moves.txt and ISO:1985), 3f31eb017 (what is gone from the list, by test; file_cases.txt, which ebc859184 had lost). Logs: `~/.cobaltite/scratch-moved/T1137/b298/`.
- 2026-12-30 07:59 engineer: 610184bb1 on batch298, integration case 42: Java found the place of a `Fill` again for each line. Rows WHN-320 to 327 (row-ids.md needs 320 to 329 for T1137; 327 is the GnuCOBOL defect, measured). Logs: b298/fill.log, fill2.log.
- 2026-12-30 08:06 engineer: b2407d84e on batch298: Java with GnuCOBOL finds the place for each piece as before (WHN-327: Java right, run and compiled the defect; without REPLACING all three), messages by held_at (WHN-320d, e).

## Time

- 2026-12-29 23:42 → 2026-12-30 00:06 task-investigator (study)
- 2026-12-30 00:18 → 2026-12-30 00:44 internal-designer (design; includes a stop by the usage limit, length not known)
- 2026-12-30 00:47 → 2026-12-30 00:52 internal-designer (design, after review 1)
- 2026-12-30 00:59 → 2026-12-30 01:05 internal-designer (design, after review 2)
- 2026-12-30 04:15 → 2026-12-30 05:29 engineer (code of slices 1 and 2) (74 min)
- 2026-12-30 05:33 → 2026-12-30 05:48 engineer (after the reviews of code and design) (15 min)
- 2026-12-30 05:49 → 2026-12-30 06:10 engineer (kind `control` of the self-check) (21 min)

## Result

Loop 0: [studies/T1137.md](../studies/T1137.md). Once for IBM, ISO 1985/2002 and RM by the general rule; Micro Focus by ANSI only; GC again for each item, measured. Four decisions in section 8, one of them for T1126.

Design: branch t1137-initialize, 3481bf3fb Merge t1126-evaluate-when into t1137-initialize; 42fdc229f Design: INITIALIZE finds its subscripts once, for one and several items and the item after BY. Not reviewed.

Code: branch t1137-initialize-code, aac9d113d (merge of the design), eebb2aed8, 342aa0ad6, 61eeecde7 (merge of cd678f834), 18cb70ea2, 47770e949, 0400cf0ff. Self-check: selfcheck/T1137-code.tsv; logs and scripts: `~/.cobaltite/scratch-moved/T1137/code/`.

- `crates/cobaltite-ir/src/initialize.rs` (new): the steps and what is held for them. `held.rs`: `Found`, `NowHeld`. `when.rs`: the answer and the check of the finished list. Java: `held.rs`, `looks.rs`, `statements.rs` (`initialize_replacing`, `elementary_of_one`).
- Tests: `evaluate_when` 13 of 13 (86 programs of the rows 200 to 262, WHN-242 waits); IR 21 of 21; debugging 12 of 12; the related suites of interp, cli, java and rules green. `three_ways` is red for one line of differences.tsv whose program the base has changed (`gnucobol.rs::zoned_moves_to_characters#c2654949`).
- Changed in the design after its pass, to be read again: rows 207, 223, 236, 244 to 246 have further programs (points P3, P5, P8 to P10); rows 217, 218, 256 and 257 run in Java; the known limit on the looks of Java with GnuCOBOL is gone, as T1118 is in the tree; the text of the steps names the types.
- After the reviews: section 12 of the design has a part "USE FOR DEBUGGING" and rows 263 to 269, to be read by the design reviewer. All ids to WHN-269 are used.

## Notes for others

- PM, base 260b00775: 4 programs have another result and no `Changed-results:` line (`gnucobol.rs::corresponding#cac2f001`, `options.rs::blank_when_zero_of_no_number_hrlhlhpdf404`, 3 programs), and the line of differences.tsv above. Both belong to batch 297.
- PM, not yet: USE FOR DEBUGGING with other statements which change their own subscript, as `MOVE T(I) TO I`, gets the item of the new subscript with MF and ISO 1985 (execution.md says so); by XV-8, rule 14, it is that of the reference. And ALL REFERENCES OF an item of which an INITIALIZE sets nothing.
- PM, found, also on the base: Java with GnuCOBOL, INITIALIZE REPLACING NUMERIC BY an item PIC S9(3) with the characters 1A2 (row cat-sign in trial1.log): `run` shows A2A2, Java 1212, with no message.

- PM: row-ids.md needs WHN 200 to 262 for T1137.

## Guide lines

For the code commit; `design/` is English only, so they stand here. The program, its results and the two ways out are in `design/evaluate-when.md`, section 12, "The guide".

`docs/using/move-subscripts.md`, part "INITIALIZE":

- en: **`INITIALIZE` finds the subscripts and the reference modification of all its operands once, before it sets the first item (`MF`, `IBM`, `ISO:1985`, `RM`).** Older versions of Cobaltite found them again for later items. Affected is a statement which changes, by itself, the subscript of one of its items or of the item after `BY`. Where that subscript is used and not valid before the statement, such as 0 or an item without a value (which is 0 with `ISO:1985`), the run now stops at the `INITIALIZE`. For the result of before, write one `INITIALIZE` for each item, also within one group. With `FASTINIT` of Micro Focus, only the occurrence of before the statement is changed now; there is no other way to write the old result. `GC` is unchanged.
- zh: **`INITIALIZE` 在设置第一个项之前，一次性求出所有操作数的下标和引用修改（`MF`、`IBM`、`ISO:1985`、`RM`）。** 旧版 Cobaltite 对后面的项会重新求值。受影响的是自己改变了某个项或 `BY` 后面的项的下标的语句。如果该下标会被用到，而它在语句执行前无效（例如为 0，或该项没有值；在 `ISO:1985` 中没有值即为 0），程序现在会停在这条 `INITIALIZE`。要得到以前的结果，请为每个项各写一条 `INITIALIZE`，同一个组内也是如此。使用 Micro Focus 的 `FASTINIT` 时，现在只改变语句执行前所指的那个表元素；以前的结果没有替代写法。`GC` 不变。
- ja: **`INITIALIZE` は、最初の項目を設定する前に、すべてのオペランドの添字と部分参照を一度だけ評価します（`MF`、`IBM`、`ISO:1985`、`RM`）。** 以前の Cobaltite は、後の項目で評価し直していました。影響を受けるのは、項目または `BY` の後の項目の添字を自分で変更する文です。その添字が使用され、文の実行前に有効でない場合（0 や、値のない項目など。`ISO:1985` では値のない項目は 0）、実行はその `INITIALIZE` で停止します。以前の結果が必要なら、同じ集団の中でも、項目ごとに `INITIALIZE` を書いてください。Micro Focus の `FASTINIT` では、文の実行前の添字が指す要素だけが変更されます。以前の結果を得る別の書き方はありません。`GC` は変わりません。

`docs/using/other-results.md`, two rows:

- en: `| IBM, ISO 1985, RM/COBOL and Micro Focus: [INITIALIZE which changes a subscript of its own operands](move-subscripts.md) | Later items had the changed subscript | All have the one of before the statement; the run stops if that is not valid | Write one INITIALIZE for each item where the changed one is wanted |`
- en: `| Java: INITIALIZE REPLACING by a literal of an item in a table | javac refused the class, or the translation was refused | As with run | Translate again |`
- zh: `| IBM、ISO 1985、RM/COBOL 和 Micro Focus：[改变自身操作数下标的 INITIALIZE](move-subscripts.md) | 后面的项使用改变后的下标 | 全部使用语句执行前的下标；如果它无效，程序停止 | 需要改变后的下标时，为每个项各写一条 INITIALIZE |`
- zh: `| Java：对表中的项执行 INITIALIZE REPLACING BY 字面量 | javac 拒绝该类，或翻译被拒绝 | 与 run 相同 | 重新翻译 |`
- ja: `| IBM、ISO 1985、RM/COBOL、Micro Focus：[自分のオペランドの添字を変更する INITIALIZE](move-subscripts.md) | 後の項目は変更後の添字を使用 | すべて文の実行前の添字を使用。それが有効でなければ実行は停止 | 変更後の添字が必要なら、項目ごとに INITIALIZE を書く |`
- ja: `| Java：表の中の項目に対する、定数による INITIALIZE REPLACING | javac がクラスを拒否、または変換が拒否された | run と同じ | 変換し直す |`

## Review 1 (RETURN)

T1137 slices 1 and 2, design review (`/home/demo/Workspaces/koopa-rs-t1137-initialize/design/evaluate-when.md` section 12, WHN-200 to 249): **RETURN**
1. **Refuses certain results.** "What is held is evaluated although no item needs it" newly stops programs that run today. Trials: `INITIALIZE G REPLACING NUMERIC BY 0 ALPHANUMERIC BY CX(GK)`, G only digits, GK in G without a value: `00` (MF, IBM, ISO 1985, RM; Java MF). `INITIALIZE KN CX(KN) REPLACING NUMERIC BY 3`, CX PIC X, KN without a value: runs in all four.
   - Worst case: G and LK are two different parameters, LK OMITTED, `INITIALIZE G REPLACING NUMERIC BY 7 ALPHANUMERIC BY C(LK)`. It gives `7` today (MF, IBM). `can_share` holds LK, so by reading the run would stop, though nothing overlaps.
   - It is also uneven: an unused subscript of 0 would still run, as the range is looked at on use, but an invalid number stops. No row, no guide line. Hold only what an operation of the second pass uses (an item of that category exists, identifier-1 is set), with rows for BY and for identifier-1; or ground the stop on a page and list it.
2. **Stops, rows 207 to 209:** the stop itself is grounded (IV-18, IBM p. 67, RM PDF p. 195). But "an item which has no number yet" has rows for MF and IBM only. `C(KN)` today: RM stops for the invalid number, ISO 1985 with "a subscript of C is 0". Both need a row and a guide line.
3. **Remedies not tested:** WHN-249 runs the two statements with K = 3 only, not for the stops (K = 0, KN without a value). "Within one group, write one INITIALIZE for each item" has no row, and cannot give the old result of FASTINIT (WHN-223), whose copies are FILLER. Say so, or give another way out.
4. **List of changed programs is wrong:** WHN-224 is missing. 226 and 238 have several identifier-1 and belong in the second line. 229 stops today, so it belongs under "the run stopped, now runs".
5. **Forms without a row:** `DATA-POINTER BY ADDRESS OF XE(K)` and `OBJECT-REFERENCE BY O(K)`, with K set by the same statement. Both take the item of the new K today (tried, MF). They are the `Address::Of` and `from` arms the design adds; 226 has only `Address::In`, 228 only a plain N. NCHAR by an alphanumeric literal is in the table of kinds, also without a row.
Held up: "once" is on the page for ISO 1985, IBM and RM; MF has HRLHLHPDF90B for identifier-1 and ANSI only for the item after BY, and the design says so. No page of INITIALIZE says otherwise (VI-92/93, IBM pp. 351-352, RM p. 334 = PDF 350); p. 787 is quoted rightly and marked as a conclusion.
Also right: the results I worked out by hand (about 25 rows), REPLACING BY an item in the group (214, 239, 240), DEPENDING ON (237; variably located items are refused already), reference modification, GC unchanged. `check` finds nothing for WHN-248; `analyze` not tried. Length 0 has no row; not tried.
Codable: yes, from the page and the T1126 code (`hold_subscripts`, `check_after_held`, `after_held`, `initialize_replacing` fit), but for point 1. Size: one reading, no cut. Compiled only read.
Outside the task: none.

## Review 2 (RETURN)

T1137 slices 1 and 2, design round 2 (bb92e409c): **RETURN**, for point 1.
1. **New with this version, wrong result (MF):** "Within one step nothing is held: an operation is right by itself" is false for a step with several receivers. One `Move` to several bit items and one `Point` to several pointers find each receiver at its turn. Tried with `run`, three GE, I = 1 on the first byte of G:
   - GE of two `PIC 1(8) BIT`, `INITIALIZE GE(I)`: stops, "a subscript of B2 is 0". With `REPLACING BOOLEAN BY B"00000010"`, B2(2) is set instead of B2(1).
   - `$SET NOP64`, GE of two pointers, `REPLACING DATA-POINTER BY Q`, Q NULL: stops, "a subscript of P2 is 0".
   No `Fill` or other step comes before, so nothing is held, and `check_turns` compares operations only, so it is silent. Round 1 held these through `is_several`. `changed` must include the receivers before the last one of the last step that uses the subscript, in `check_turns` too. Needs a row for bits and one for pointers, and both in the list of changed programs.
2. **Small, same edit:** part 2 lists what a step sends without the source of a FASTINIT copy. It has the subscript of identifier-1, so it must get the held place too; else the second copy can read from another occurrence. WHN-223 has one copy only: add a row with three elements.
**Round 1, points 1 to 5: answered.** WHN-243 and 250 to 258 agree with the rule and my hand results; the list of changed programs is right but for point 1.
**T1118's case, `INITIALIZE I X OF HE(I) REPLACING NUMERIC DATA BY 1`** (tried: `run` goes on in MF, IBM, GC; Java stops, for the subscript with I = 0, for the length with I = 5 and a short parameter):
- MF, IBM (by the rule also ISO 1985, RM): covered by the rule. I is held, so `run` stops too: I = 0 is WHN-207. A too short parameter has no row; WHN-235 and 236 have it whole or missing. Add one with I = 5.
- **GnuCOBOL: not covered.** Nothing is held, "the looks stay where they are", so Java still stops where `run` goes on. This is an old defect of the looks, so it belongs to T1118 (its review 5, point 2) and does not count here. It needs a `defect` row and a "not yet" line there; section 12, Known limits, should link to it.
