# 数の MOVE や比較でプログラムが止まるとき（Micro Focus）

この文書は英語版 [`docs/using/numbers.md`](../../using/numbers.md) の翻訳です。正式なのは英語版です。

2 進項目の値が PICTURE より多い桁を持つためにプログラムが止まるとき、[`MOVE` の指標](#指標の-move)のために拒否されるとき、[文字定数](#文字定数の数への転記)や[数字編集項目](#数字編集項目の数への転記)が数としてゼロになるときに、何を直し、何を設定するか。

関連：[ファイルに書かれた意味の規則](../execution/semantic-rules.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [文書の目次](../README.md#文書の目次)

以前の版で動いた、または止まったプログラムは、今は結果が違うことがあります。[以前の版と今](#以前の版と今)を見てください。

**2 進項目の場合、プログラムは実行中にその文で止まります。それまでに表示したもの、書いたものは残ります。** `run`、コンパイルしたプログラム、Java のどれも同じです。最もよい対処は[先に DISPLAY の項目へ MOVE する](#すべての桁を残す)ことで、すべての桁が残ります。

## 止まるプログラム

次の 2 つがともに当てはまると、2 進項目はプログラムを止めます。

- 値の桁が PICTURE の 9 の数より多い。たとえば `PIC 9(4) COMP-5` のバイトには 65535 まで入ります。
- 文字（英数字項目、集団項目）に転記するか、文字と比較する。

このような値を持ち得るのは次の項目です。

- PICTURE が 9 の `COMP-5` と `COMP-X`
- 指令 `NOTRUNC` のときの `COMP`、`BINARY`、`COMP-4`
- 既定の `TRUNC` のときの同じ項目で、項目そのものへの `MOVE` によらずにバイトが入ったもの：集団項目、`REDEFINES`、読み込んだレコードを通した場合
- 38 桁を超える `PIC X(16)` の `COMP-X` と `COMP-5`

`DISPLAY`、算術、数との比較、数の項目への `MOVE` には影響しません。

次のプログラムは止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-N PIC 9(4) COMP-5.
       01 CODE-X PIC X(5).
       PROCEDURE DIVISION.
           MOVE 65535 TO CODE-N
           MOVE CODE-N TO CODE-X
           DISPLAY CODE-X
           GOBACK.
```

メッセージは次のとおりです。

```text
not supported: moving a binary item with the value 65535 to characters, or comparing it with them, as its picture or its type has 4 digits and no page tells what becomes of the others
```

文字がどの桁を受け取るかを述べる Micro Focus のページはないので、これは [UAR013](../unspecified-behaviour.md#登録済みの点) の点です。

## すべての桁を残す

先に 9 の数が足りる `DISPLAY` の項目に転記し、それを文字の項目に転記します。次のプログラムは `65535` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-N PIC 9(4) COMP-5.
       01 CODE-D PIC 9(5).
       01 CODE-X PIC X(5).
       PROCEDURE DIVISION.
           MOVE 65535 TO CODE-N
           MOVE CODE-N TO CODE-D
           MOVE CODE-D TO CODE-X
           DISPLAY CODE-X
           GOBACK.
```

比較では、その `DISPLAY` の項目を比較するか、数と比較します。

## 最後の桁だけを使う

プログラムを変えずに実行するには、この点を受け入れます。文字は PICTURE と同じ数だけ最後の桁を受け取ります。ここでは `5535` です。前の桁は失われ、警告が出て、Micro Focus が同じことをする保証はありません。

```sh
cobaltite run --dialect MF --unspecified UAR013=unguaranteed CODES.cbl
```

プロジェクトでは `cobaltite.toml` に書きます。`cobaltite run --project . CODES.cbl` がそれを読みます。

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UAR013 = "unguaranteed" }
```

## 指標の MOVE

**指標名と `USAGE INDEX` の項目は、送り出し側でも受け取り側でも `MOVE` の作用対象になりません。プログラムは実行前に拒否されます。** 次のプログラムがそうです。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X OCCURS 5 INDEXED BY I.
       01 KEPT USAGE INDEX.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           SET I TO 2
           MOVE I TO N
           DISPLAY N
           GOBACK.
```

メッセージは次のとおりです。

```text
I is an index, which cannot be an operand of MOVE, only of SET (HRLHLHPDFA02)
```

`SET` を使い、受け取る項目を先に書きます。次のプログラムは `002` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X OCCURS 5 INDEXED BY I.
       01 KEPT USAGE INDEX.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           SET I TO 2
           SET N TO I
           DISPLAY N
           GOBACK.
```

- 指標を `USAGE INDEX` の項目に取っておくには `SET KEPT TO I`、戻すには `SET I TO KEPT` と書きます。
- `USAGE INDEX` の項目を含む集団項目の `MOVE` には影響しません。

## 文字定数の数への転記

**整数でない定数はゼロになり、警告が出て、プログラムは続きます。** 文字は符号なし整数として数に転記されるので、その中の点は小数点ではありません。次のプログラムは `00` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC 9V9.
       PROCEDURE DIVISION.
           MOVE "1.5" TO R
           DISPLAY R
           GOBACK.
```

警告は次のとおりです。

```text
warning: "1.5" does not represent an integer, so zero is moved to R (HRLHLHPDFA02)
```

- 数は引用符なしで書きます：`MOVE 1.5 TO R`。
- `check` はこれを ID `check.moves.not-integer` のエラーとして報告します。調べるのは `MOVE` だけで、`INITIALIZE … REPLACING` では `run`、`compile`、`java` だけが警告を出します。
- 指令 `RM` を使うと文字をそのまま転記するので、警告も拒否もありません。
- 38 文字を超える文字では、最後の 38 文字を使います。

### 符号や空白の付いた数字

**`"-5"` や `" 12"` は、その文が実行されない場合でも、プログラムの実行前に拒否します。** 整数を表すかどうかを述べるページがないためです（[UAR014](../unspecified-behaviour.md#登録済みの点)）。どの段階でも受け入れません。次のプログラムは拒否されます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LEVELS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(3).
       PROCEDURE DIVISION.
           MOVE "-5" TO N
           IF N = -5 DISPLAY "MINUS FIVE" END-IF
           GOBACK.
```

メッセージは次のとおりです。

```text
not supported: moving "-5" to N, as no page tells whether digits with a sign or with spaces represent an integer (HRLHLHPDFA02)
```

数をそのまま書いてください：`MOVE -5 TO N`。

### 定数を伴う ALL

**数への `MOVE ALL "12"` は、文字を項目の大きさまで繰り返します。** USAGE が `DISPLAY` でも `NATIONAL` でもない `COMP-3` などの数では、その大きさを述べるページがないので、結果がそれによって変わる場合は拒否します（[UAR015](../unspecified-behaviour.md#登録済みの点)）。`ALL "0"` は常にゼロです。次のプログラムは拒否されます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILLED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3) COMP-3.
       01 D PIC 9(3).
       PROCEDURE DIVISION.
           MOVE ALL "12" TO N
           MOVE N TO D
           DISPLAY D
           GOBACK.
```

メッセージは次のとおりです。

```text
not supported: MOVE ALL to N, as no page tells how many character positions a number has which is not of USAGE DISPLAY or NATIONAL (HRLHLHCLANU014F004)
```

数をそのまま書いてください：`MOVE 121 TO N`。

## 数字編集項目の数への転記

項目の中の文字が PICTURE に合わないとき、たとえばその項目を含む集団項目へ `MOVE` した後では、数はゼロになり（HRLHLHPDFA02）、何も知らせません。次のプログラムは `000` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 E PIC ZZ9.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           MOVE "N/A" TO G
           MOVE E TO N
           DISPLAY N
           GOBACK.
```

プログラムがそれを知る必要があるなら、`MOVE` の前に文字を調べてください。

`$SET DE-EDIT"1"` では PICTURE を見ずに数字をそのまま使い、先頭の空白を含むほかの文字があると、プログラムは止まるか拒否されます：`UDI033`。そのときの数を述べるページがないため、どのレベルでも受け入れられません（HRCDRHCDIR2K）。`SCREEN SECTION` の `FROM` や `USING` のある項目も同じで、画面の編集項目を `ACCEPT` で数字項目に入れることは拒否します。そのような `MOVE` では指令を外すか、その前に `$SET DE-EDIT"2"`、後に `$SET DE-EDIT"1"` を書いてください。

## 数字編集項目の条件名

**レベル 88 の値が数のときは、`SET` でも `IF` でも編集した文字として扱います**（HRLHLHPDF40R）。次のプログラムは `[  7]` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E PIC ZZ9.
          88 IS-SEVEN VALUE 7.
       PROCEDURE DIVISION.
           SET IS-SEVEN TO TRUE
           IF IS-SEVEN DISPLAY "[" E "]" END-IF
           GOBACK.
```

- 値が文字のときはそのまま使います。`VALUE "7"` は `7` と二つの空白を項目に入れます。
- 符号の付いた数は実行前に拒否します。符号付きの数字項目だけが持てる値だからです。

## 以前の版と今

| プログラムの書き方 | 以前の版 | 今 |
| --- | --- | --- |
| 指標名または `USAGE INDEX` の項目からの `MOVE`、それらへの `MOVE` | 動き、出現番号を転記した | 実行前に拒否される：[`SET`](#指標の-move) と書く |
| `MOVE "-5" TO N`、`" 12"` と `"12 "` も同じ | その文で "this is not a valid number" と示して止まった。その文に達しなければ動いた | [実行前に拒否される](#符号や空白の付いた数字)（UAR014）：引用符のない数を書く |
| `MOVE "1.5" TO R` | 同じメッセージでその文で止まった | [警告が出てゼロになり](#文字定数の数への転記)、プログラムは続く。`check` は誤りを報告し、1 で終わる |
| `N/A` のような文字の入った編集項目の、数への転記 | エラー 163（COBRT163）で止まった | [何も示さずゼロになる](#数字編集項目の数への転記)：止まることに頼っていたプログラムは `MOVE` の前に文字を調べる |
| 31 文字を超える文字列の、数への転記 | 最後の 31 文字だけを数えた | 最後の 38 文字を数える |
