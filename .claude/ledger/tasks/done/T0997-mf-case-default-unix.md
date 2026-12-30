---
id: T0997
title: Micro Focus - CASE is the default on UNIX
short: MF：UNIX 上程序名区分大小写
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-c-t0997-names
branch: t0997-names-code
depends: [T0967, T0987, T0886]
claims: [rules of CASE and FOLD-CALL-NAME, names of programs]
progress: 100
actual_min: 195
commits: [a6cd3a9dd, b3be935ec, 9e5eb39d2, 45495cd67, a8967c4bf, 817121c9b, 00d007f09, 0e99ec5a9, 494871194]
batch: 299
updated: 2026-12-30 11:07
---

## Brief

HRCDRHCDIR1R says that CASE is the default on UNIX; Server Express 4.0 SP2 has NOCASE, and HRCDRHCDIR3F speaks of upper-case names. Research by version and platform: the default, what CASE does to PROGRAM-ID, CALL literal, ENTRY and CANCEL, and how FOLD-CALL-NAME goes with it. Then implement for platform = unix with the versions whose page says it. Affected: CALL "s" no longer finds S (calls-128); the guide says who, old, new and what to set.

## Log
- 2026-12-30 08:16 runtime-engineer: **take 494871194, not 0e99ec5a9**: that commit was red in unit_test.rs (every_jvm_is_started_without_a_performance_file), as its new Java run lacked the options which every JVM of the tests has. I had not run that test. Corrected: name_letters 11 and unit_test 20 passed.
- 2026-12-30 07:57 runtime-engineer: **handed in 0e99ec5a9** on t0997-names-code: CALLS-1358 run in Java (second.cbl with a description without SUB): the same as run and compiled, the row stays yes; it names the WHENEVER ... DO CALL program, which crates/cobaltite-java/tests/sql.rs runs in Java.
  name_letters 11 passed, whenever_do_call_settles in Java 1 passed, design_cases 5 passed.
- 2026-12-30 07:41 runtime-engineer: **handed in 00d007f09** on t0997-names-code: the two texts after the pass (design section 7, self-check line 12); docs_contents, manual_pages, design_cases passed. (A message to the PM ends my run, so while T1108 goes on a hand-in is told here.)
- 2026-12-30 07:37 runtime-engineer: return 1 of the code review (6 points and the doubt) corrected: 817121c9b on t0997-names-code, ready for the next review. 3296 tests in 76 binaries passed, precheck against c935aa488 ok, 0 results of run changed. New programs: calls-1282-, 1294-, 1299-, 1300-, 1304-, 1318-, 1350-… in name_letters_cases.txt, 4 functions in name_letters.rs. Lines "return 1" to "return 6" of selfcheck/T0997-code.tsv.
- 2026-12-30 07:05 runtime-engineer: Q1 of B298 is in a8967c4bf (written in 9e5eb39d2): a program without PROGRAM-ID has the name of its file as the file is written, with CASE; rows CALLS-1356 and 1357, program calls-1356-phrase.
- 2026-12-30 07:04 runtime-engineer: handed to the code review, a8967c4bf. P15 and P16 answered; for P16 Java had two defects of its own ("active" of the first program always 0; the names of the programs given only before "invoke"). Precheck against c935aa488 ok.
- 2026-12-30 05:57 runtime-engineer: second part committed (9e5eb39d2), with Q1 of B298 (name of the file with CASE, CALLS-1356, 1357) and ON EXCEPTION beside a description (CALLS-1358). main d7647f1db merged, not yet compiled. The control runs: 45 conditions switched off one at a time in a copy on the pool. Hand-in expected about 07:00 (the suites need about 45 min after it). cobc 3.2 measured here: sub1, none (CALLS-1359).
- 2026-12-30 05:32 runtime-engineer: hand-in expected about 06:30: left are a note of Java that is untrue in one branch (2 red in unit_test.rs), the `told` lines of the self-check, the merge of main cd678f834, and the last run (the suites took about 45 min, the comparison with main on top).
- 2026-12-30 05:24 runtime-engineer: first part committed (b3be935ec), its suites green. Second part (UCA082 in run, compiled, Java, check, guide) written and green in all three ways: call_cases 915, name_letters_cases, levels, guide; whole suites of rules, runtime, description, semantics, graph, lint, backend, java green, interp runs. Found by the self-check: WHENEVER ... DO CALL as a reader, a program entered while nothing is settled (CALL pp) in Java, refused_calls narrower than the design. Left: comparison with the tree below, precheck, commit. progress counts rows with a green test.
- 2026-12-30 04:23 runtime-engineer: design merged (90cbc77e2, union of the rows). Written, not compiled, not committed: values of run.program-names with CASE and FOLD-CALL-NAME, the lookup by what names the program (By), Java labels of contained programs. All readers of a program name listed in selfcheck/T0997-code.tsv (28); 6 have no row yet. Prototypes wait for the points of the review.
- 2026-12-30 00:33 internal-designer: second review corrected, 66ef2c9f3: CALLS-1336 runs, 1335 is UCA082, new rows 1353 and 1354.
- 2026-12-30 00:30 internal-designer: the seven points of the design review corrected, a5a1cbee9; rows CALLS-1280 to 1352; row-ids up to 1359. Not yet by design: CALLS-1345 (prototype by one reading, run settled the other way).
- 2026-12-30 PM: both refinements of D1 are confirmed: CANCEL of a program not yet entered is no point; a CALL without a phrase is the point too where a description of the input or a library routine answers the name. Before the code registers UCA082 the web search is done by manual-researcher (WebSearch).
- 2026-12-30 00:21 internal-designer: design committed, a4561589f in t0997-names: design/mf-names-of-programs.md, rows CALLS-1280 to 1334, 55 programs in design/probes/names-of-programs. Compiled programs only read, not tried (the native library on the devbox is stale). Guide lines in zh and ja below.
- 2026-12-30 PM: D1 is decided as proposed in studies/T0997.md, "Second check", points 1 to 4 (a CALL without the phrase settles the reading; else both agree or the settled one finds it; otherwise the point). D2 stands. Design next.
- 2026-12-29 PM, after the check (replaces D1 and D2 above): D2: contained programs are found in any case, no point. D1: with CASE a CALL finds a program if either reading of an unquoted name (as written, or in capitals) finds it: where only one of them finds it, the other reading would only end in "not found", so no working program gets another result, and it runs. A registered point refuses only where the two readings find two different programs. Quoted names count as written. Estimate 6 h; code starts on the joined tree with T0886. T1150 says that `run` takes the names of generated code.
- 2026-12-29 PM, decisions on studies/T0997.md: cut in three (this task: explicit CASE in run, compiled, Java; T1149; T1150). D1 and D2, where pages stand against each other: the name as written is used; only where the letters decide (the program is found by the other rule and not by this, or both exist) a registered point refuses with both pages named; nothing is refused where both rules find the same program. D3: as the page says, no platform added, if the check finds nothing against it. D4: refused where the letters decide. D5: ids stay in capitals, two names told as ambiguous.
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.
- 2026-12-29 23:44 task-investigator: study written, studies/T0997.md. Three slices, about 9 h instead of 3. calls-128 does not change; calls-251 and MDR-095 do. State set back to planned: the feasibility check is next.

## Time
- 2026-12-30 04:15 → 2026-12-30 07:04 runtime-engineer (code, 169 min, waits for the pool included)
- 2026-12-30 00:32 → 2026-12-30 00:33 internal-designer (design, third round, 1 min)
- 2026-12-30 00:24 → 2026-12-30 00:30 internal-designer (design, second round, 6 min)
- 2026-12-29 06:56 → 07:04 manual-researcher (research, worktree koopa-rs-t0997-mf-research)
- 2026-12-29 23:36 → 2026-12-29 23:44 task-investigator (study, 8 min)
- 2026-12-30 00:02 → 2026-12-30 00:21 internal-designer (design, 19 min)

## Result

Code (branch t0997-names-code, tip a8967c4bf, on main c935aa488): CASE and FOLD-CALL-NAME as values of run.program-names in run, compiled and Java; contained programs in any letters; ENTRY by the caller's rules for Micro Focus; UCA082 at CALL, CANCEL, SET TO ENTRY, call prototypes, and "active" and "finalize" of an entryCallback; UDI005 retired; check has run.program.letters. Rows CALLS-1280 to 1359, but 1334 (T1149). Proof: selfcheck/T0997-code.tsv; logs: ~/.cobaltite/scratch-moved/T0997/ (run14.log, precheck2.log).

Left:
- CALLS-251 (the default under UNIX) is T1150, CALLS-1334 (index) T1149.
- With CASE the name as written is not cut by IDENTIFIERLEN (crates/cobaltite-ir/src/lower.rs, written_name), as before.
- refused_calls refuses before the run in fewer cases than the design: the statement is then refused when it is reached.
- Java, `World::is_routine` (crates/cobaltite-java/src/calls.rs): beside `PROGRAM-ID. cbl_or.`, once a CALL has settled capitals, `CALL "cbl_or"` is the routine, but its arguments are looked at for undefined data as those of a program. Java decides that while translating, in six places (missing.rs, undefined.rs, calls.rs), so both would have to be written there: not small, not done.
- 45 conditions were switched off one at a time: 24 turned a test red, the rest are named as read, removed or equivalent in the self-check.

Research (docs/evidence/micro-focus.md#mf-case-default):
- Default CASE on UNIX: ED 2.1 and VC 2.3 U2 on (HRCDRHCDIR1R; 12.0 ZI9nTLkvEcSySgtPj1DL6w). NOCASE: Object COBOL, Server Express 1.0 to 5.1 (cyadir), Windows.
- With CASE a literal keeps its case (HRLHLHCLANU005): CALL "s" does not name S. Contained programs: case-insensitive always (HRLHLHPDFX02). FOLD-CALL-NAME"UPPER"/"LOWER" makes both sides equal (HRCDRHCDIR3F); refusing it together with CASE is not needed for the default, and would refuse it everywhere on UNIX: allow it.
- Not settled: unquoted PROGRAM-ID in lower case with CASE (s or S): needs a point. Capital letters are the same in both readings.
- Tests: MDR-095, CALLS-128 (unix: not found; windows: found), contained program, CANCEL, FOLD-CALL-NAME, Server Express level on unix = found.

## Notes for others

### Guide lines for docs/using/program-names.md (the English ones are in the design page, "Text for the guide")

zh, rows of the table:

| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，并且有带 `ON EXCEPTION` 的 `CALL "sub"` 或 `CALL "SUB"`，或者对它的 `CANCEL`、`SET … TO ENTRY` | Micro Focus | 名字按原样使用 | 在该语句处拒绝，编号 `UCA082`；如果之前有不带 `ON EXCEPTION` 的 `CALL` 找到过该程序，则不拒绝 | [给程序名加引号](#small-letters-with-case) |
| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，同时另有同名的程序 `SUB`、库例程，或者输入描述中对该名字的应答 | Micro Focus | 名字按原样使用 | 在该语句处拒绝，编号 `UCA082` | [给程序名加引号](#small-letters-with-case) |
| 使用 `NOCASE` 的文件中有带 `ON EXCEPTION` 的 `CALL`，被调用的 `PROGRAM-ID. sub.` 在使用 `CASE` 的文件中 | Micro Focus | 执行 `ON EXCEPTION` | 在该语句处拒绝，编号 `UCA082` | 写成 `PROGRAM-ID. "SUB".`，或者两个文件使用相同的指令 |
| 有 `CASE`，用大小写不同的名字指内含程序 | Micro Focus | 找不到，或者调用了独立程序 | 调用内含程序（HRLHLHPDFX02） | 给独立程序换一个名字 |
| 有 `CASE`，调用原型是 `"f"`，而语句是 `CALL "F"` | Micro Focus | 原型有效 | 原型无效 | 使用相同的大小写 |
| 不同文件分别使用 `CASE` 和 `NOCASE`，并且 `CALL` 一个 `ENTRY` | Micro Focus | 按 `ENTRY` 所在文件的规则查找 | 按 `CALL` 所在文件的规则查找 | 两个文件使用相同的指令 |
| 不使用 `CASE` 的 `FOLD-CALL-NAME"LOWER"`，并且 `SET … TO ENTRY` 的名字中有大写字母 | Micro Focus | 找到该程序 | 在该语句处拒绝，编号 `UCA082`：该指令不影响这个名字（HRCDRHCDIR3F） | 名字写成小写 |
| `CASE` 与 `FOLD-CALL-NAME` 同时使用 | Micro Focus | 以 `UDI005` 拒绝 | 按指令转换名字的大小写（HRCDRHCDIR3F） | 无需修改 |

zh, section:

**使用 `CASE` 时，含小写字母的程序名要加引号。**不加引号时，一页手册说名字保持原样（HRCDRHCDIR1R），另一页说转换为大写（HRLHLHCLANU005）。如果语句的结果取决于这一点，运行会在该语句处停止。

- **解决办法：**写成 `PROGRAM-ID. "sub".` 和 `END PROGRAM "sub".`，调用原型也一样。
- 或者对所有文件设置 `FOLDCALLNAME"UPPER"`。`CALL`、`CANCEL`、`ENTRY` 和 `PROGRAM-ID` 中的名字都会变成大写；`SET … TO ENTRY` 中的名字需要自己写成大写。
- 或者对所有文件设置 `NOCASE`，前提是没有两个名字只差大小写。
- 不带 `ON EXCEPTION` 的 `CALL` 如果找到程序就会运行：假如程序是另一个名字，运行本来就会在那里结束。之后的语句都采用同一个名字，因此大小写不同的 `CALL` 找不到程序。
- `cobaltite check --json --for run,compile` 会在运行之前指出这些语句，ID 为 `run.program.letters`。
- 要接受按原样书写的名字，把 `UCA082` 设为 `unguaranteed`。转换为 Java 时会拒绝这个级别。

ja, rows of the table:

| `CASE` があり、`PROGRAM-ID. sub.` に引用符がなく、`ON EXCEPTION` 付きの `CALL "sub"` か `CALL "SUB"`、またはそのプログラムの `CANCEL` か `SET … TO ENTRY` がある | Micro Focus | 名前を書いたとおりに扱った | その文で `UCA082` として拒否する。それより前に `ON EXCEPTION` のない `CALL` がそのプログラムを見つけていれば拒否しない | [名前を引用符で囲む](#small-letters-with-case) |
| `CASE` があり、引用符のない `PROGRAM-ID. sub.` のほかに、その名前のプログラム `SUB`、ライブラリルーチン、または入力の記述の応答がある | Micro Focus | 名前を書いたとおりに扱った | その文で `UCA082` として拒否する | [名前を引用符で囲む](#small-letters-with-case) |
| `NOCASE` のファイルに `ON EXCEPTION` 付きの `CALL` があり、呼ばれる `PROGRAM-ID. sub.` が `CASE` のファイルにある | Micro Focus | `ON EXCEPTION` を実行した | その文で `UCA082` として拒否する | `PROGRAM-ID. "SUB".` と書くか、両方のファイルに同じ指令を指定する |
| `CASE` があり、内部プログラムを大文字と小文字の違う名前で指す | Micro Focus | 見つからないか、独立したプログラムを呼んだ | 内部プログラムを呼ぶ（HRLHLHPDFX02） | 独立したプログラムの名前を変える |
| `CASE` があり、呼び出しプロトタイプが `"f"` で、文が `CALL "F"` である | Micro Focus | プロトタイプが効いた | 効かない | 大文字と小文字をそろえる |
| ファイルごとに `CASE` と `NOCASE` が違い、`ENTRY` を `CALL` する | Micro Focus | `ENTRY` のあるファイルの規則で探した | `CALL` のあるファイルの規則で探す | 両方のファイルに同じ指令を指定する |
| `CASE` のない `FOLD-CALL-NAME"LOWER"` で、`SET … TO ENTRY` の名前に大文字がある | Micro Focus | プログラムが見つかった | その文で `UCA082` として拒否する。この指令はその名前に影響しない（HRCDRHCDIR3F） | 名前を小文字で書く |
| `CASE` と `FOLD-CALL-NAME` を一緒に使う | Micro Focus | `UDI005` として拒否した | 指令のとおりに名前の大文字と小文字をそろえる（HRCDRHCDIR3F） | 変更は不要 |

ja, section:

**`CASE` を使うときは、小文字を含むプログラム名を引用符で囲みます。**引用符がない場合、名前は書いたとおりだとするページ（HRCDRHCDIR1R）と、大文字になるとするページ（HRLHLHCLANU005）があります。結果がこの違いで変わる文では、実行がそこで止まります。

- **対処：**`PROGRAM-ID. "sub".` と `END PROGRAM "sub".` と書きます。呼び出しプロトタイプも同じです。
- または、すべてのファイルに `FOLDCALLNAME"UPPER"` を指定します。`CALL`、`CANCEL`、`ENTRY`、`PROGRAM-ID` の名前は大文字になります。`SET … TO ENTRY` の名前は自分で大文字で書きます。
- または、大文字と小文字だけが違う名前がなければ、すべてのファイルに `NOCASE` を指定します。
- `ON EXCEPTION` のない `CALL` は、プログラムが見つかれば実行されます。もう一方の名前なら、実行はそこで終わるはずだからです。その後の文も同じ名前を使うので、大文字と小文字の違う `CALL` ではプログラムが見つかりません。
- `cobaltite check --json --for run,compile` は、これらの文を実行前に ID `run.program.letters` で知らせます。
- 書いたとおりの名前を受け入れるには、`UCA082` を `unguaranteed` にします。Java への変換はこの水準を拒否します。

## Decisions (pm, 2026-12-29 07:05)
CASE at platform = unix from ED 2.1 and VC 2.3 U2 on; FOLD-CALL-NAME goes with CASE and folds both sides; an unquoted lower-case PROGRAM-ID with CASE is a registered point. Without platform: refused only where a name differs in case.

## Review 1 (RETURN)

T0997 design review (a4561589f): **RETURN**. Nothing was run compiled or as Java; both are only read. My trial programs are in /tmp/claude-1000/s/124976812947/scratchpad/t0997-design-review.
1. **Call prototypes and `CALL pp` of a program prototype are missing; wrong results today.** `semantics/src/prototypes.rs` (`called`, `externalized`, the filter `s.name == name`) takes names in capitals, and `ir/src/calls.rs:808` calls by that name. Tried with CASE: prototype `"f"` (`DELIMITED`) and `CALL "F" USING B` show `M ab`; without the prototype `M zz` (q1/q3.cbl), no word. `pp AS "sub"` with `CALL pp` does not find program `"sub"` (p5.cbl). In the new design it would find an unquoted `sub` in capitals and settle the wrong reading. Needs the rule for quoted and unquoted prototypes, and rows.
2. **Certain results are refused once a reading is settled** (`judge` rows 2 and 4). Row 7 says a program that works has that reading, so every later statement is decided: CALLS-1286 is "none", CALLS-1298 is `e` (both end with status 0 today, tried). Simpler rule: settled means `Goes` by that reading; points only while nothing is settled. `Point(Settled)` and its text go; CALLS-1283 becomes "there is no program". This changes point "otherwise the point" of D1, so **the PM decides**.
3. **"Programs which change" is incomplete, and one sentence is wrong.** Missing: CALLS-1286 and 1298 (if 2 is not taken), 1289, 1299, 1300, 1301, 1331. "A source with NOCASE changes only by the row on ENTRY" is contradicted by CALLS-1304 and 1305 (NOCASE caller; 1305 shows "none" today and would stop). The guide text lacks the same cases: routine, description, `CALL "SUB"` beside `"SUB"`, NOCASE caller.
4. **`unguaranteed` can go on unchecked.** With two findings `refused_calls` "says nothing, and the statement ends in the point", but at that level it goes on as written, with convention, RETURNING first and shared storage unchecked. Check the program of each half, or check again at the statement; add a row with RETURNING.
5. **ADDRESS OF PROGRAM (T1108) has no place here.** `By` has only Call, Cancel and Set; `look` also finds contained programs and entry points, which that form must not. T1108's `outermost_program` compares only `name()`, so an open program would give NULL. State the `By`, an outer-only search, that not found goes on (row 8), and whether FOLD-CALL-NAME applies.
6. **FOLD-CALL-NAME and SET.** The table cites HRCDRHCDIR3F (ED 2.1 ja) for "does not change SET … TO ENTRY"; that page does not say it, ED 2.2 U2 ja and VC 11.0 ja do. `lower-case` (NOCASE with "LOWER") still folds the SET name, against that sentence, without a reason or a row (today `SET P TO ENTRY "SUB"` finds `sub`, s1.cbl). Give the ground, or a point.
7. **Coder would guess:** which half's text and program `Both` names when a half finds several programs or an entry; and `CANCEL` when a half finds several programs (row 5 or 6), which has no case row.
Checked and right: the pages for CASE, folding of unquoted names, contained programs and CANCEL; ENTRY by the caller's rules (names are stored by their own file's rules); Java's `isEntered` (an ENTRY needs its program called first, Java refuses CICS); one reading per run; no clash of row numbers or UCA082 in the T0886 and T1108 worktrees. Size: two commits are fine; put prototypes with quoted names in the first.
Outside the task: none.

## Review 2 (RETURN)

T0997 design, round 2 (a5a1cbee9): **RETURN**, for one point: `SET … TO ENTRY` under NOCASE with FOLDCALLNAME"LOWER". Probes run with the old `target/debug/cobaltite`; compiled and Java only read.
1. **CALLS-1335 and 1336: the page does not carry them.** HRCDRHCDIR3F (VC 11.0 ja; 12.0 en `lnj1742953131779_2`) says only that FOLD-CALL-NAME does not affect the name in the SET. The design then lets NOCASE put that name in capitals, but not the PROGRAM-ID of the same source. HRCDRHCDIR1R (VC 11.0 ja) has NOCASE convert external symbols, Program-IDs named among them, in the later phase (generate; FOLD is syntax check). The FOLD page also says that .obj code needs CASE. So there are two consistent readings:

| Reading | Program | SET "sub" | SET "SUB" |
| --- | --- | --- | --- |
| NOCASE has no effect (as in .int, study A4) | `sub` | found | not found |
| NOCASE converts last | `SUB` | found | found |

   - **1336** is found by both readings: it must run as today (`sub N=1`, tried). UCA082 there refuses a certain result, in a source without CASE.
   - **1335** is the open one: found or not found. "Not found" is no page's answer, and with ON EXCEPTION at the `CALL P` it would be a wrong result without a word. Make it the point (or keep today's result with a reason, if the PM decides so).
   - **To change:** the `lower-case` line and `pointed` (compare "both folded to capitals" with "SET as written against the folded program"), the `NameOfSet` text, `what` and `unguaranteed` of UCA082, the second open point under "What the pages say", the NOCASE table, the guide row, and the commit split (1335 moves to the second commit, 1336 to the first). `ENTRY` names and `ADDRESS OF PROGRAM` follow the same comparison. Add a row for `"SUB"` with ON EXCEPTION at the `CALL P`.
2. **Minor:** CALLS-1351 (`CALL pp` with ON EXCEPTION, "none" today, then UCA082) is not in "Programs which change"; the `CALL pp` line there says only "no program → called".
**My seven points:** 1 to 5 and 7 are answered: prototypes, the settled reading (`judge` line 1), the list of changed programs (but for item 2), the check at the statement for `unguaranteed` (CALLS-1352), `By::Address`, and the words and the CANCEL of several programs (CALLS-1338). Of point 6 the citation is right now; the rest is item 1. CALLS-1345 as "not yet" is accepted as decided; its message should also name the remedy (quotation marks in the prototype), which it lacks.
The next round needs only item 1 and these two lines.
