# T1213: text of the guide for the engineer (docs/using/other-results.md, en, zh, ja)

Tried on the branch (9e041c978) and with cobc 3.2: selfcheck/T1213-logs/rule-against-rows.log. In both examples the program shows `end`, corrected `debug` and `end`, with `GC`. RM/COBOL is read as before and is in no example.
The guide test `guide_on_debugging_lines_hrlhlhpdf203` takes the first ```cobol block of the section; the two new ones come behind it. Extend the test: the second and third block run with GC and show `end`; with the remedy (second: ENVIRONMENT, CONFIGURATION and SOURCE-COMPUTER moved to column 8; third: `PC.` becomes `PC WITH DEBUGGING MODE.`) `debug`, `end`. Its comparison of quoted messages: cut W1 behind "is read as a comment" on both sides (DBL-124 and 125 have the reason behind it).

## 1. Table "What changes for a program"

- Delete the row "RM/COBOL: a `WITH DEBUGGING MODE` which `REPLACE` ... takes away ..., or a program with it whose ...", in all three.
- In the row "Micro Focus, IBM, ISO 1985 and RM/COBOL: `WITH DEBUGGING MODE` which `REPLACE` or `COPY REPLACING` makes" the dialects are "Micro Focus, IBM and ISO 1985" (zh "Micro Focus、IBM 和 ISO 1985", ja "Micro Focus、IBM、ISO 1985").
- In the row on `COPY` or `REPLACE` in column 8: "with the clause, not with RM/COBOL" (zh "有该子句（RM/COBOL 除外）", ja "句があるもの（RM/COBOL を除く）").
- The first row below is new; the other two replace those on a comment-entry and on the pseudo-text.

en:
| Micro Focus, IBM and ISO 1985: [a `WITH DEBUGGING MODE` which `REPLACE` or `COPY REPLACING` takes away](#debugging-lines), where the only debugging lines are `COPY`, `REPLACE` or `EXEC SQL INCLUDE` | These were carried out, and nothing told it | Refused before the run | Take the clause itself out of the source or the copybook |
| GnuCOBOL: [`WITH DEBUGGING MODE` in a comment-entry](#debugging-lines-without-effect), as in area B behind `AUTHOR` or `REMARKS`, with debugging lines | The lines were executed | They are comments, as with cobc 3.2 | Begin `ENVIRONMENT DIVISION` in area A |
| GnuCOBOL: [`WITH DEBUGGING MODE` in the pseudo-text of a `REPLACE`](#debugging-lines-without-effect) behind `SOURCE-COMPUTER`, with debugging lines | The lines were executed | They are comments | Write the clause in `SOURCE-COMPUTER` |

zh:
| Micro Focus、IBM 和 ISO 1985：[`WITH DEBUGGING MODE` 被 `REPLACE` 或 `COPY REPLACING` 去掉](#调试行)，且调试行只有 `COPY`、`REPLACE` 或 `EXEC SQL INCLUDE` | 执行了这些语句，也没有任何报告 | 运行前拒绝 | 从源程序或副本文件中删除子句本身 |
| GnuCOBOL：[`WITH DEBUGGING MODE` 在注释项中](#不起作用的调试行)，例如 `AUTHOR` 或 `REMARKS` 之后的 B 区，且有调试行 | 执行了这些行 | 它们是注释，与 cobc 3.2 相同 | 让 `ENVIRONMENT DIVISION` 从 A 区开始 |
| GnuCOBOL：[`WITH DEBUGGING MODE` 只在 `SOURCE-COMPUTER` 之后的 `REPLACE` 的伪文本中](#不起作用的调试行)，且有调试行 | 执行了这些行 | 它们是注释 | 把该子句写在 `SOURCE-COMPUTER` 中 |

ja:
| Micro Focus、IBM、ISO 1985：[`REPLACE` か `COPY REPLACING` が取り除く `WITH DEBUGGING MODE`](#デバッグ行)があり、デバッグ行が `COPY`、`REPLACE`、`EXEC SQL INCLUDE` だけのもの | これらの文を実行し、何も報告しなかった | 実行前に拒否 | 句そのものをソースか登録集から取り除く |
| GnuCOBOL：`AUTHOR` や `REMARKS` の後の B 領域のように、[注記項の中に `WITH DEBUGGING MODE`](#効かないデバッグ行) があり、デバッグ行がある | これらの行を実行した | cobc 3.2 と同じく注記 | `ENVIRONMENT DIVISION` を A 領域から始める |
| GnuCOBOL：`SOURCE-COMPUTER` の後の [`REPLACE` の仮原文の中だけに `WITH DEBUGGING MODE`](#効かないデバッグ行) があり、デバッグ行がある | これらの行を実行した | 注記 | 句を `SOURCE-COMPUTER` に書く |

## 2. Section "Debugging lines", first paragraph: one sentence behind that on GnuCOBOL

en: RM/COBOL is not done yet: the clause holds to the end of the file too, lines before it are refused, and those between it and the `OBJECT-COMPUTER` paragraph are program text, though by its manual they are comments (RM/COBOL 12 Language Reference, pp. 31, 32, 61).
zh: RM/COBOL 尚未完成：该子句也到文件末尾为止，它之前的行被拒绝，它与 `OBJECT-COMPUTER` 段落之间的行是程序文本，而按其手册这些行是注释（RM/COBOL 12 Language Reference，第 31、32、61 页）。
ja: RM/COBOL はまだ対応していません。句の効力はファイルの終わりまでで、句より前の行は拒否し、句と `OBJECT-COMPUTER` 段落の間の行はプログラムテキストです。マニュアルではこれらは注記です（RM/COBOL 12 Language Reference、31、32、61 ページ）。

IBM and ISO 1985, one more sentence:
en: For IBM and ISO 1985 a `COPY` or `REPLACE` on such a line is not done without the clause; by their manuals it is (not yet).
zh: 对 IBM 和 ISO 1985，没有该子句时不处理这种行上的 `COPY` 或 `REPLACE`；按其手册应处理（尚未支持）。
ja: IBM と ISO 1985 では、句がないとき、この行の `COPY` や `REPLACE` を処理しません。マニュアルでは処理します（未対応）。

docs/dialects/compatibility/execution.md (en, zh, ja): behind "with cobc it is also for all programs which come after it in the file" add en ` (and with RM/COBOL, not yet by its manual)`, zh `（RM/COBOL 也是如此，尚未按其手册）`, ja `（RM/COBOL も同じで、マニュアルどおりにはまだなっていない）`.

## 3. The table of messages

No new message. The sentence before the table: en "Not with GnuCOBOL, Hitachi and RM/COBOL: these are refused before the run, and `check` tells them too." zh "下列情况在运行前拒绝，`check` 也会报告（GnuCOBOL、Hitachi 和 RM/COBOL 除外）：" ja "次のものは実行前に拒否し、`check` も報告します（GnuCOBOL、Hitachi、RM/COBOL を除く）。"
The sentence on column 8: en "`COPY`, `REPLACE` and `EXEC SQL INCLUDE` can begin in column 8 of such a line, but not with RM/COBOL." zh "`COPY`、`REPLACE` 和 `EXEC SQL INCLUDE` 可以从这种行的第 8 列开始（RM/COBOL 除外）。" ja "`COPY`、`REPLACE`、`EXEC SQL INCLUDE` は、この行の 8 桁目から始められます（RM/COBOL を除く）。"
The sentence behind the first example: "With `--dialect GC` it shows `debug 2` too" stays; "With the other dialects but Hitachi" becomes "With Micro Focus, IBM and ISO 1985" (zh "使用 Micro Focus、IBM 和 ISO 1985 时", ja "Micro Focus、IBM、ISO 1985 で").

## 4. New subsection at the end of the section

en:

### Debugging lines without effect

With GnuCOBOL these programs run without their debugging lines, and nothing tells it. The words `WITH DEBUGGING MODE` are there, but not as the clause.

In a comment-entry: what stands in area B behind `AUTHOR` is still its text, so this program has no ENVIRONMENT DIVISION.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINPROG.
       AUTHOR. J. SMITH.
           ENVIRONMENT DIVISION.
           CONFIGURATION SECTION.
           SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       PROCEDURE DIVISION.
      D    DISPLAY "debug"
           DISPLAY "end"
           STOP RUN.
```

It shows only `end`. Begin `ENVIRONMENT DIVISION`, `CONFIGURATION SECTION` and `SOURCE-COMPUTER` in column 8, and it shows `debug` and `end`.

In the pseudo-text of a `REPLACE`: that is text for another place.

```cobol
       PROGRAM-ID. MAINPROG.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC.
       REPLACE ==OLD-MODE== BY ==WITH DEBUGGING MODE==.
       PROCEDURE DIVISION.
      D    DISPLAY "debug"
           DISPLAY "end"
           STOP RUN.
```

It shows only `end` too. Write `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`, and it shows `debug` and `end`.

zh (the same two programs):

### 不起作用的调试行

对 GnuCOBOL，下面的程序不执行调试行就运行，也没有任何报告。其中写有 `WITH DEBUGGING MODE`，但它不是子句。

在注释项中：`AUTHOR` 之后 B 区的内容仍是它的文本，所以这个程序没有 ENVIRONMENT DIVISION。

（程序 1）

只显示 `end`。让 `ENVIRONMENT DIVISION`、`CONFIGURATION SECTION` 和 `SOURCE-COMPUTER` 从第 8 列开始，就显示 `debug` 和 `end`。

在 `REPLACE` 的伪文本中：那是用于其他位置的文本。

（程序 2）

同样只显示 `end`。写成 `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`，就显示 `debug` 和 `end`。

ja (the same two programs):

### 効かないデバッグ行

GnuCOBOL では、次のプログラムはデバッグ行なしで動き、何も報告しません。`WITH DEBUGGING MODE` という語はありますが、句ではありません。

注記項の中：`AUTHOR` の後の B 領域にあるものはまだその文なので、このプログラムに ENVIRONMENT DIVISION はありません。

（プログラム 1）

`end` だけを表示します。`ENVIRONMENT DIVISION`、`CONFIGURATION SECTION`、`SOURCE-COMPUTER` を 8 桁目から始めると、`debug` と `end` を表示します。

`REPLACE` の仮原文の中：それは別の場所のためのテキストです。

（プログラム 2）

これも `end` だけを表示します。`SOURCE-COMPUTER. PC WITH DEBUGGING MODE.` と書くと、`debug` と `end` を表示します。

## 5. Tests to add for cells which say yes

- DBL-082, `exec_sql_on_debugging_lines`: run, compiled and Java with a description of the input. With the clause: `[[sql]] statement = "SELECT A INTO :N FROM T WHERE B = :K"`, `sqlcode = 0`, `rows = [[7]]`, then `statement = "COMMIT"`, `sqlcode = 0`; shows `0007`. Without it: `statement = "SELECT A INTO :N FROM T"`, `rows = [[5]]`; shows `0005`. `run --input <file>`; compiled and Java by `COBALTITE_INPUT`. An answer of the other text ends the run, so nothing else passes. Tried in all three ways: main gives these values.
- DBL-097, `sql_comments_in_column_8`: the same `run --input` with the second description and `DISPLAY N` before STOP RUN shows `0005`; the function calls only `ir` and `check` today. Compiled and Java stay `read`.
- DBL-070, 071, 072, 075: `check` is now `n/a`, as these rows are about other commands and the editor. DBL-073: `run` is now `n/a`, as it is about `format`.
- `rows_and_programs`: `ISO:2002` is `ISO 2002` in the rows, as `ISO:1985` is `ISO 1985`.
- `tests/debugging.rs` of cobaltite-parser goes through every dialect: the place beside the reach, by the table of the page.
- DBL-133: a third source with `--dialect RM` in `replace_and_include_in_column_8_hrlhlhcomp03`, refused in run, compiled and Java. DBL-097: RM leaves the list of dialects.
- RM/COBOL as a whole: `results_of_run` may name no program of RM/COBOL as changed.
