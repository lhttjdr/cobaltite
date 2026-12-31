# T1213: text of the guide for the engineer (docs/using/other-results.md, en, zh, ja)

Tried on the branch (9e041c978) and with cobc 3.2: selfcheck/T1213-logs/rule-against-rows.log. In both examples the program shows `end`, corrected `debug` and `end`, with `GC` and `RM`.
The guide test `guide_on_debugging_lines_hrlhlhpdf203` takes the first ```cobol block of the section; the two new ones come behind it. Extend the test: the second and third block run with GC and RM and show `end`; with the remedy (second: ENVIRONMENT, CONFIGURATION and SOURCE-COMPUTER moved to column 8; third: `PC.` becomes `PC WITH DEBUGGING MODE.`) `debug`, `end`; RM: DBL-109 to 111 have the rest. Its comparison of quoted messages: cut W1 behind "is read as a comment" on both sides (DBL-124 and 125 have the reason behind it), and W5 is new in the guide.

## 1. Table "What changes for a program"

Replace the row "RM/COBOL: a `WITH DEBUGGING MODE` which `REPLACE` ... takes away ..., or a program with it whose ..." by these six (the 5th is of Micro Focus, IBM and ISO 1985). In the rows on a comment-entry and on the pseudo-text only the link changes.

en:
| RM/COBOL: [a `WITH DEBUGGING MODE` which `REPLACE` or `COPY REPLACING` takes away](#debugging-lines), with debugging lines behind | The lines were executed | Refused before the run | Take the clause itself out of the source or the copybook |
| RM/COBOL: a program with the clause whose `PROGRAM-ID` or `END PROGRAM` `REPLACE` makes, and behind it one without the clause and with [debugging lines](#debugging-lines) | The first program ran | Refused before the run | Write the name of the program and its end in the source or in the copybook |
| RM/COBOL: a program behind one `WITH DEBUGGING MODE`, itself without the clause, with a wrong statement on a [debugging line](#debugging-lines) | The file was refused | These lines are comments, and the first program runs | Nothing |
| RM/COBOL: a [debugging line](#debugging-lines) before the `OBJECT-COMPUTER` paragraph | Before `WITH DEBUGGING MODE` it was refused; behind it, it was program text | It is a comment; refused only where a copybook or `REPLACE` brings that paragraph | Put the line behind `OBJECT-COMPUTER` if it is to count |
| Micro Focus, IBM and ISO 1985: [a `WITH DEBUGGING MODE` which `REPLACE` or `COPY REPLACING` takes away](#debugging-lines), where the only debugging lines are `COPY`, `REPLACE` or `EXEC SQL INCLUDE` | These were carried out, and nothing told it | Refused before the run | Take the clause itself out of the source or the copybook |
| GnuCOBOL and RM/COBOL: [`WITH DEBUGGING MODE` in a comment-entry](#debugging-lines-without-effect), as in area B behind `AUTHOR` or `REMARKS`, with debugging lines | The lines were executed | They are comments, as with cobc 3.2 | Begin `ENVIRONMENT DIVISION` in area A |
| GnuCOBOL and RM/COBOL: [`WITH DEBUGGING MODE` in the pseudo-text of a `REPLACE`](#debugging-lines-without-effect) behind `SOURCE-COMPUTER`, with debugging lines | The lines were executed | They are comments | Write the clause in `SOURCE-COMPUTER` |

zh:
| RM/COBOL：[`WITH DEBUGGING MODE` 被 `REPLACE` 或 `COPY REPLACING` 去掉](#调试行)，且其后有调试行 | 执行了这些行 | 运行前拒绝 | 从源程序或副本文件中删除子句本身 |
| RM/COBOL：有该子句的程序的 `PROGRAM-ID` 或 `END PROGRAM` 由 `REPLACE` 生成，其后的程序没有该子句而有[调试行](#调试行) | 第一个程序可以运行 | 运行前拒绝 | 把程序名和程序结束标记直接写在源程序或副本文件中 |
| RM/COBOL：位于 `WITH DEBUGGING MODE` 程序之后，自身没有该子句，且[调试行](#调试行)上有错误语句的程序 | 拒绝整个文件 | 这些行是注释，第一个程序可以运行 | 无需处理 |
| RM/COBOL：`OBJECT-COMPUTER` 段落之前的[调试行](#调试行) | 在 `WITH DEBUGGING MODE` 之前时被拒绝；在其后时是程序文本 | 它是注释；只有当该段落来自副本文件或 `REPLACE` 时才拒绝 | 如果该行要生效，把它放到 `OBJECT-COMPUTER` 之后 |
| Micro Focus、IBM 和 ISO 1985：[`WITH DEBUGGING MODE` 被 `REPLACE` 或 `COPY REPLACING` 去掉](#调试行)，且调试行只有 `COPY`、`REPLACE` 或 `EXEC SQL INCLUDE` | 执行了这些语句，也没有任何报告 | 运行前拒绝 | 从源程序或副本文件中删除子句本身 |
| GnuCOBOL 和 RM/COBOL：[`WITH DEBUGGING MODE` 在注释项中](#不起作用的调试行)，例如 `AUTHOR` 或 `REMARKS` 之后的 B 区，且有调试行 | 执行了这些行 | 它们是注释，与 cobc 3.2 相同 | 让 `ENVIRONMENT DIVISION` 从 A 区开始 |
| GnuCOBOL 和 RM/COBOL：[`WITH DEBUGGING MODE` 只在 `SOURCE-COMPUTER` 之后的 `REPLACE` 的伪文本中](#不起作用的调试行)，且有调试行 | 执行了这些行 | 它们是注释 | 把该子句写在 `SOURCE-COMPUTER` 中 |

ja:
| RM/COBOL：[`REPLACE` か `COPY REPLACING` が取り除く `WITH DEBUGGING MODE`](#デバッグ行)があり、その後にデバッグ行がある | これらの行を実行した | 実行前に拒否 | 句そのものをソースか登録集から取り除く |
| RM/COBOL：この句があり `PROGRAM-ID` か `END PROGRAM` を `REPLACE` が作るプログラムと、その後の、句がなく[デバッグ行](#デバッグ行)があるプログラム | 最初のプログラムが動いた | 実行前に拒否 | プログラムの名前と終わりをソースか登録集に直接書く |
| RM/COBOL：`WITH DEBUGGING MODE` のプログラムの後にあり、自身にはこの句がなく、[デバッグ行](#デバッグ行)に誤った文があるプログラム | ファイル全体を拒否 | これらの行は注記で、最初のプログラムは動く | 不要 |
| RM/COBOL：`OBJECT-COMPUTER` 段落より前の[デバッグ行](#デバッグ行) | `WITH DEBUGGING MODE` より前では拒否し、後ではプログラムテキストだった | 注記。その段落を登録集か `REPLACE` がもたらすときだけ拒否 | 行を効かせるには `OBJECT-COMPUTER` の後に置く |
| Micro Focus、IBM、ISO 1985：[`REPLACE` か `COPY REPLACING` が取り除く `WITH DEBUGGING MODE`](#デバッグ行)があり、デバッグ行が `COPY`、`REPLACE`、`EXEC SQL INCLUDE` だけのもの | これらの文を実行し、何も報告しなかった | 実行前に拒否 | 句そのものをソースか登録集から取り除く |
| GnuCOBOL と RM/COBOL：`AUTHOR` や `REMARKS` の後の B 領域のように、[注記項の中に `WITH DEBUGGING MODE`](#効かないデバッグ行) があり、デバッグ行がある | これらの行を実行した | cobc 3.2 と同じく注記 | `ENVIRONMENT DIVISION` を A 領域から始める |
| GnuCOBOL と RM/COBOL：`SOURCE-COMPUTER` の後の [`REPLACE` の仮原文の中だけに `WITH DEBUGGING MODE`](#効かないデバッグ行) があり、デバッグ行がある | これらの行を実行した | 注記 | 句を `SOURCE-COMPUTER` に書く |

## 2. Section "Debugging lines", first paragraph: one sentence behind that on GnuCOBOL

en: With RM/COBOL the lines before the `OBJECT-COMPUTER` paragraph are comments, those behind `WITH DEBUGGING MODE` too (RM/COBOL 12 Language Reference, pp. 31, 32).
zh: 对 RM/COBOL，`OBJECT-COMPUTER` 段落之前的行是注释，即使在 `WITH DEBUGGING MODE` 之后也是如此（RM/COBOL 12 Language Reference，第 31、32 页）。
ja: RM/COBOL では、`OBJECT-COMPUTER` 段落より前の行は `WITH DEBUGGING MODE` の後でも注記です（RM/COBOL 12 Language Reference、31、32 ページ）。

The same sentence, shorter, in docs/dialects/compatibility/execution.md (en, zh, ja) behind "and for Hitachi it is only a note": en `; with RM/COBOL the lines before OBJECT-COMPUTER are comments`, zh `；对 RM/COBOL，OBJECT-COMPUTER 之前的行是注释`, ja `。RM/COBOL では OBJECT-COMPUTER より前の行は注記です`.

## 3. The table of messages

The row on "stands before WITH DEBUGGING MODE": behind the table the line below. New row behind the last one:

en: | `the debugging line in line 12 is read as program text, though it stands before the OBJECT-COMPUTER paragraph of its program, which comes from a copybook or REPLACE` | RM/COBOL only: write that paragraph itself in the source, or put the line behind it |
zh: | （同一消息） | 只用于 RM/COBOL：把该段落直接写在源程序中，或把该行放到它之后 |
ja: | （同じメッセージ） | RM/COBOL だけ：その段落をソースに直接書くか、行をその後に置く |

Behind the table: en "The first of them is not told for RM/COBOL, where such a line is a comment." zh "第一条消息不用于 RM/COBOL：在那里这种行是注释。" ja "最初のメッセージは RM/COBOL では出ません。そこではこの行は注記です。"

## 4. New subsection at the end of the section

en:

### Debugging lines without effect

With GnuCOBOL and RM/COBOL these programs run without their debugging lines, and nothing tells it. The words `WITH DEBUGGING MODE` are there, but not as the clause.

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

对 GnuCOBOL 和 RM/COBOL，下面的程序不执行调试行就运行，也没有任何报告。其中写有 `WITH DEBUGGING MODE`，但它不是子句。

在注释项中：`AUTHOR` 之后 B 区的内容仍是它的文本，所以这个程序没有 ENVIRONMENT DIVISION。

（程序 1）

只显示 `end`。让 `ENVIRONMENT DIVISION`、`CONFIGURATION SECTION` 和 `SOURCE-COMPUTER` 从第 8 列开始，就显示 `debug` 和 `end`。

在 `REPLACE` 的伪文本中：那是用于其他位置的文本。

（程序 2）

同样只显示 `end`。写成 `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`，就显示 `debug` 和 `end`。

ja (the same two programs):

### 効かないデバッグ行

GnuCOBOL と RM/COBOL では、次のプログラムはデバッグ行なしで動き、何も報告しません。`WITH DEBUGGING MODE` という語はありますが、句ではありません。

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
