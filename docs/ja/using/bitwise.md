# B-AND、B-OR、B-XOR、B-NOT の作用対象が拒否されるとき（Micro Focus）

この文書は英語版 [`docs/using/bitwise.md`](../../using/bitwise.md) の翻訳です。正式なのは英語版です。

ビット演算子のある算術式を `run`、`compile`、`java` が拒否するとき、何を直すか。

関連：[数](numbers.md) · [厳格モード](strict.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [文書の目次](../README.md#文書の目次)

**作用対象は、符号も小数もない `COMP-5` または `COMP-X` の項目か、数字定数でなければなりません**（HRLHLPDF603S002）。対処はほとんどの場合同じで、値を先にそのような項目に入れます。

| 作用対象 | どうなるか | 何を書くか |
| --- | --- | --- |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-1`、`COMP-2`、関数 | 実行の前に拒否。ページが許していません | `COMP-5` の項目へ `MOVE` し、その項目を作用対象にする |
| 符号付きの項目、または負の定数 | 実行の前に拒否。点 `UAR016` | 負にならないなら、符号のない `COMP-5` の項目へ `MOVE` する |
| 計算した作用対象。例は `A B-AND B - 1` | 値が 0 より小さければ、プログラムはその文で止まる。点 `UAR016`。作用対象の中で最大の項目に入らない値でも止まる。点 `UAR017`。`B-AND` は結果が入らないときだけ止まる | どちらも起きないなら、直す必要はない。起きるなら、値の入る `COMP-5` の項目へ `COMPUTE` し、その項目を作用対象にする |
| 定数、または `+`、`-`、`*`、`/`、`**` の計算結果に対する `B-NOT` | 実行の前に拒否。点 `UAR017` | その値を持つ項目に `B-NOT` を使う。項目の大きさで決まる。`B-NOT (A B-OR B)` は実行でき、大きいほうの項目の大きさになる |
| 作用対象のどの項目より大きい定数との `B-OR`、`B-XOR`。例は 2 バイトの `A B-OR 70000` | 実行の前に拒否。点 `UAR017` | 定数を、それが入る項目へ `MOVE` する |
| 小数のある項目、PICTURE に `P` のある項目、または商 | 実行の前に拒否。点 `UAR018` | 先に `COMPUTE` で `COMP-5` の整数項目に入れる |
| 別の単項演算子と隣り合う `B-NOT`。例は `- B-NOT A` と `B-NOT - A` | 実行の前に拒否。許されていません（HRLHLPDF603S003） | `- (B-NOT A)` と書く。`B-NOT (- A)` は符号付きの作用対象なので、上の行のとおり |
| 8 バイトを超える項目、または 127 ビットを超える計算結果 | 項目は実行の前に、計算結果はその文で拒否。未対応 | 今のところ方法はない |

6.0 から 12.0 の版のページにある例は、最初の行のとおり拒否されます。`n2 b-or n1` があり、`n1` は `DISPLAY` です。2.1 から 5.0 のページの例は `COMP-5` の `n3` を使っていて、実行できます。

この 3 つの点の結果を述べるページはないので、`--unspecified` のどのレベルでも受け付けません（[一覧](../unspecified-behaviour.md)）。

次のプログラムは拒否されます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FLAG-N PIC 9(4) COMP.
       01 FLAG-D PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 6 TO FLAG-N
           COMPUTE FLAG-D = FLAG-N B-AND 3
           DISPLAY FLAG-D
           GOBACK.
```

メッセージは次のとおりです。

```text
of USAGE COMP, is an operand of a bitwise operator, which takes only COMP-5 and COMP-X items and numeric literals
```

`COMP-5` の項目を使うと `0002` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FLAG-N PIC 9(4) COMP.
       01 FLAG-B PIC 9(4) COMP-5.
       01 FLAG-D PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 6 TO FLAG-N
           MOVE FLAG-N TO FLAG-B
           COMPUTE FLAG-D = FLAG-B B-AND 3
           DISPLAY FLAG-D
           GOBACK.
```

和に対する `B-NOT` には文を分けます。`COMPUTE` の代わりに次の行を書くと `0008` を表示します。

```cobol
           ADD 1 TO FLAG-B
           COMPUTE FLAG-D = B-NOT FLAG-B B-AND 15
```

## 順序と大きさ

- 括弧がないときの順序は、`B-NOT` と符号、`**`、`*` と `/`、`+` と `-`、`B-AND`、`B-XOR` と `B-EXOR`、`B-OR` で、比較はそのすべての後です（HRLHLPDF603U007）。したがって `A B-AND B = A` は `A B-AND B` を `A` と比べます。
- `B-NOT` は PICTURE の桁ではなく、項目のバイトのすべてのビットを反転します。2 バイトの 2 に対する `B-NOT` は 65533 です。括弧の中の `B-AND`、`B-OR`、`B-XOR` に対しては、その中で最も大きい項目のバイト数になります。
- `E(I B-OR 1)` のように添字にも書けます。作用対象の規則は同じです（HRLHLHCLANU045F002）。
- これらの演算子は Server Express 4.0 SP2 と Net Express 5.0 で入りました。それより前の版では[厳格モード](strict.md)が報告します。
