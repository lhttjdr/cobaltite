---
id: T0997
title: Micro Focus - CASE is the default on UNIX
short: MF：UNIX 上程序名区分大小写
state: review
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0997-names
branch: t0997-names
depends: [T0967, T0987]
claims: [rules of CASE and FOLD-CALL-NAME, names of programs]
progress: 0
actual_min: 19
batch: 298
---

## Brief

HRCDRHCDIR1R says that CASE is the default on UNIX; Server Express 4.0 SP2 has NOCASE, and HRCDRHCDIR3F speaks of upper-case names. Research by version and platform: the default, what CASE does to PROGRAM-ID, CALL literal, ENTRY and CANCEL, and how FOLD-CALL-NAME goes with it. Then implement for platform = unix with the versions whose page says it. Affected: CALL "s" no longer finds S (calls-128); the guide says who, old, new and what to set.

## Log
- 2026-12-30 PM: both refinements of D1 are confirmed: CANCEL of a program not yet entered is no point; a CALL without a phrase is the point too where a description of the input or a library routine answers the name. Before the code registers UCA079 the web search is done by manual-researcher (WebSearch).
- 2026-12-30 00:21 internal-designer: design committed, a4561589f in t0997-names: design/mf-names-of-programs.md, rows CALLS-1280 to 1334, 55 programs in design/probes/names-of-programs. Compiled programs only read, not tried (the native library on the devbox is stale). Guide lines in zh and ja below.
- 2026-12-30 PM: D1 is decided as proposed in studies/T0997.md, "Second check", points 1 to 4 (a CALL without the phrase settles the reading; else both agree or the settled one finds it; otherwise the point). D2 stands. Design next.
- 2026-12-29 PM, after the check (replaces D1 and D2 above): D2: contained programs are found in any case, no point. D1: with CASE a CALL finds a program if either reading of an unquoted name (as written, or in capitals) finds it: where only one of them finds it, the other reading would only end in "not found", so no working program gets another result, and it runs. A registered point refuses only where the two readings find two different programs. Quoted names count as written. Estimate 6 h; code starts on the joined tree with T0886. T1150 says that `run` takes the names of generated code.
- 2026-12-29 PM, decisions on studies/T0997.md: cut in three (this task: explicit CASE in run, compiled, Java; T1149; T1150). D1 and D2, where pages stand against each other: the name as written is used; only where the letters decide (the program is found by the other rule and not by this, or both exist) a registered point refuses with both pages named; nothing is refused where both rules find the same program. D3: as the page says, no platform added, if the check finds nothing against it. D4: refused where the letters decide. D5: ids stay in capitals, two names told as ambiguous.
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.
- 2026-12-29 23:44 task-investigator: study written, studies/T0997.md. Three slices, about 9 h instead of 3. calls-128 does not change; calls-251 and MDR-095 do. State set back to planned: the feasibility check is next.

## Time
- 2026-12-29 06:56 → 07:04 manual-researcher (research, worktree koopa-rs-t0997-mf-research)
- 2026-12-29 23:36 → 2026-12-29 23:44 task-investigator (study, 8 min)
- 2026-12-30 00:02 → 2026-12-30 00:21 internal-designer (design, 19 min)

## Result

Research (docs/evidence/micro-focus.md#mf-case-default):
- Default CASE on UNIX: ED 2.1 and VC 2.3 U2 on (HRCDRHCDIR1R; 12.0 ZI9nTLkvEcSySgtPj1DL6w). NOCASE: Object COBOL, Server Express 1.0 to 5.1 (cyadir), Windows.
- With CASE a literal keeps its case (HRLHLHCLANU005): CALL "s" does not name S. Contained programs: case-insensitive always (HRLHLHPDFX02). FOLD-CALL-NAME"UPPER"/"LOWER" makes both sides equal (HRCDRHCDIR3F); refusing it together with CASE is not needed for the default, and would refuse it everywhere on UNIX: allow it.
- Not settled: unquoted PROGRAM-ID in lower case with CASE (s or S): needs a point. Capital letters are the same in both readings.
- Tests: MDR-095, CALLS-128 (unix: not found; windows: found), contained program, CANCEL, FOLD-CALL-NAME, Server Express level on unix = found.

## Notes for others

### Guide lines for docs/using/program-names.md (the English ones are in the design page, "Text for the guide")

zh, rows of the table:

| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，并且有带 `ON EXCEPTION` 的 `CALL "sub"`、`CANCEL "sub"` 或 `SET … TO ENTRY "sub"` | Micro Focus | 找到该程序 | 在该语句处拒绝，编号 `UCA079` | [给程序名加引号](#small-letters-with-case) |
| 有 `CASE`，用大小写不同的名字指内含程序 | Micro Focus | 找不到，或者调用了独立程序 | 调用内含程序（HRLHLHPDFX02） | 给独立程序换一个名字 |
| `CASE` 与 `FOLD-CALL-NAME` 同时使用 | Micro Focus | 以 `UDI005` 拒绝 | 按指令转换名字的大小写（HRCDRHCDIR3F） | 无需修改 |

zh, section:

**使用 `CASE` 时，含小写字母的程序名要加引号。**不加引号时，一页手册说名字保持原样（HRCDRHCDIR1R），另一页说转换为大写（HRLHLHCLANU005）。如果语句的结果取决于这一点，运行会在该语句处停止。

- **解决办法：**写成 `PROGRAM-ID. "sub".` 和 `END PROGRAM "sub".`。
- 或者对所有文件设置 `FOLDCALLNAME"UPPER"`。`CALL`、`CANCEL`、`ENTRY` 和 `PROGRAM-ID` 中的名字都会变成大写；`SET … TO ENTRY` 中的名字需要自己写成大写。
- 或者对所有文件设置 `NOCASE`，前提是没有两个名字只差大小写。
- 不带 `ON EXCEPTION` 的 `CALL` 可以运行：如果程序是另一个名字，运行本来就会在那里结束。之后的语句都采用同一个名字。
- `cobaltite check --json --for run,compile` 会在运行之前指出这些语句，ID 为 `run.program.letters`。

ja, rows of the table:

| `CASE` があり、`PROGRAM-ID. sub.` に引用符がなく、`ON EXCEPTION` 付きの `CALL "sub"`、`CANCEL "sub"` または `SET … TO ENTRY "sub"` がある | Micro Focus | プログラムが見つかった | その文で `UCA079` として拒否する | [名前を引用符で囲む](#small-letters-with-case) |
| `CASE` があり、内部プログラムを大文字と小文字の違う名前で指す | Micro Focus | 見つからないか、独立したプログラムを呼んだ | 内部プログラムを呼ぶ（HRLHLHPDFX02） | 独立したプログラムの名前を変える |
| `CASE` と `FOLD-CALL-NAME` を一緒に使う | Micro Focus | `UDI005` として拒否した | 指令のとおりに名前の大文字と小文字をそろえる（HRCDRHCDIR3F） | 変更は不要 |

ja, section:

**`CASE` を使うときは、小文字を含むプログラム名を引用符で囲みます。**引用符がない場合、名前は書いたとおりだとするページ（HRCDRHCDIR1R）と、大文字になるとするページ（HRLHLHCLANU005）があります。結果がこの違いで変わる文では、実行がそこで止まります。

- **対処：**`PROGRAM-ID. "sub".` と `END PROGRAM "sub".` と書きます。
- または、すべてのファイルに `FOLDCALLNAME"UPPER"` を指定します。`CALL`、`CANCEL`、`ENTRY`、`PROGRAM-ID` の名前は大文字になります。`SET … TO ENTRY` の名前は自分で大文字で書きます。
- または、大文字と小文字だけが違う名前がなければ、すべてのファイルに `NOCASE` を指定します。
- `ON EXCEPTION` のない `CALL` は実行されます。もう一方の名前なら、実行はそこで終わるはずだからです。その後の文も同じ名前を使います。
- `cobaltite check --json --for run,compile` は、これらの文を実行前に ID `run.program.letters` で知らせます。

## Decisions (pm, 2026-12-29 07:05)
CASE at platform = unix from ED 2.1 and VC 2.3 U2 on; FOLD-CALL-NAME goes with CASE and folds both sides; an unquoted lower-case PROGRAM-ID with CASE is a registered point. Without platform: refused only where a name differs in case.
