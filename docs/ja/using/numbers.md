# 数の MOVE や比較でプログラムが止まるとき（Micro Focus）

この文書は英語版 [`docs/using/numbers.md`](../../using/numbers.md) の翻訳です。正式なのは英語版です。

2 進項目の値が PICTURE より多い桁を持つためにプログラムが止まるとき、[`MOVE` の指標](#指標の-move)のために拒否されるとき、[文字定数](#文字定数の数への転記)や[数字編集項目](#数字編集項目の数への転記)が数としてゼロになるときに、何を直し、何を設定するか。そのほかに Micro Focus のどの数がプログラムを止めるか、また[負の符号を持つゼロ](#負の符号を持つゼロ)がどう表示されるか。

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
- `check` はこれを ID `check.moves.not-integer` のエラーとして報告します。調べるのは `MOVE` と `INITIALIZE … REPLACING` です。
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
| 集団項目の `PICTURE` 句。たとえば `01 A PIC X(3).` の後に `02 B PIC X.` がある場合 | 動き、PICTURE は無視された。`A` の長さは `B` の長さだった | どの方言でも実行の前に拒否：`A cannot have a PICTURE clause, as it has items in it`。句を取り除くか、下の項目のレベル番号を変える |
| `PIC **9` のように PICTURE に `*` がある項目の `BLANK WHEN ZERO`、レベル 11 までの版（`--dialect MF:SX-2.2`、`MF:NE-3.1`、`MF:OC-4.1`） | 動き、ゼロのとき項目は空白になった | 実行前に拒否される。これらの版の省略値は `NOBWZSTAR` だから：`BLANK WHEN ZERO cannot be given for the picture **9, which has *`。`BWZSTAR` を指定する（レベル 11）か、句を取る。Object COBOL 4.1 以前では `BWZSTAR` も `EARLY-RELEASE` が要るので拒否される |
| `S` の付いた数字項目（`SIGN SEPARATE` も）、`DISPLAY` でない `USAGE` の項目、`X(3)` のような PICTURE の項目（`PICTURE` がなく `VALUE "ABC"` だけの項目も）、集団項目の `BLANK WHEN ZERO`。データ項目、報告書、画面のどれでも | `S` の付いた項目や、たいていの 2 進・パック 10 進項目に値を入れると異常終了した。`SIGN SEPARATE` では 5 も -5 も `S05` と表示した。値を入れなければ動いた。`COMP-1`、`INDEX`、`POINTER`、`X(3)`、集団項目も動いたが、句は働かなかった。IBM と RM/COBOL の短い `COMP` 項目も動いた。`cobaltite java` は異常終了しなかった。`S99` は 1 文字長い `S05` と表示し、`PIC 99 COMP` のあるプログラムのクラスは `javac` が拒否した | どの方言でも[実行前に拒否される](#符号や-usage-のある-blank-when-zero) |
| `PIC SZZ9`、`S9,999`、`S99CR`、`SX(3)`：`9`、`V`、`P` 以外の記号と `S` | 最初に値を入れたときに異常終了した。値を入れなければ動いた | どの方言でも[実行前に拒否される](#符号や-usage-のある-blank-when-zero) |
| `cobaltite java`：Z がゼロで A の文字が数でないときの `DIVIDE A BY Z GIVING R ON SIZE ERROR …`、方言が Micro Focus か IBM の場合 | `ON SIZE ERROR` 句が実行された | `run` やコンパイルしたプログラムと同じく、プログラムが止まる：A を先に読む（Micro Focus ではエラー 163）。A にほかの文字が入り得るなら、`DIVIDE` の前に `IF A NUMERIC` で調べる |

## 負の符号を持つゼロ

負の数の桁が切られてゼロになっても、符号は残ります："It is possible, therefore, for the numeric value to be zero but for the sign to be negative"（HRLHLHDPF60RS005）。`MOVE`、`COMPUTE`、そのほかの算術文がそうで、符号付きの `DISPLAY` と `COMP-3` の項目、`+`、`-`、`CR`、`DB` を持つ編集項目に当てはまります。

影響を受けるのは、-1 と 0 の間の数を小数部のない項目に入れるプログラムや、小さな負の金額を小数部の桁が少ない項目に入れるプログラムです。

| すること | 古い版 | 現在 |
| --- | --- | --- |
| `-0.04` を `PIC ---9` に入れる | `   0` | `  -0` |
| `-0.04` を `PIC 9.9CR` に入れる | `0.0  ` | `0.0CR` |
| `-0.04` を `PIC S9` に入れて `DISPLAY` で表示する | `0+` | `0-` |
| `PIC S9 COMP-3` に入れた `-0.04` のバイト | `X"0C"` | `X"0D"` |

このようなゼロは比較ではゼロに等しく、符号付きの別の数への `MOVE` では符号も移ります。符号を表示する編集項目へ `MOVE` するとプログラムは止まります。そこで負として扱うかを述べるページがないためです（[UAR022](../unspecified-behaviour.md#登録済みの点)）。次のプログラムは `  -0` を表示し、`SHOWN` への 2 つ目の `MOVE` で止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(3).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE -0.04 TO SHOWN
           DISPLAY SHOWN
           MOVE -0.04 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

メッセージは次のとおりです。

```text
not supported: moving zero with the sign of a negative number to or from a numeric-edited item (HRLHLHPDF40G, HRLHLHDPF60RS005)
```

符号のないゼロにするには、先にその項目で計算します。`ADD 0` の結果はゼロで、負ではありません。次のプログラムは `  -0` と `   0` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(3).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE -0.04 TO SHOWN
           DISPLAY SHOWN
           MOVE -0.04 TO AMOUNT
           ADD 0 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

`--unspecified UAR022=unguaranteed` は、プログラムを直さずに同じ結果にし、警告を出します。

## そのほかの、止まる数や拒否される数

| プログラムにあるもの | 古い版 | 現在 | 何をするか |
| --- | --- | --- | --- |
| `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` の、文字や集団項目への `MOVE` | 符号なしの最後の 2、4、9、18 桁：`BINARY-LONG` の -12 は `000000012`、2147483647 は `147483647` になりました。集団項目へはそのバイト | 受取り側は数字項目か数字編集項目でなければならないので（HRLHLHPDFA02）、実行の前に拒否します | 下のように、先に編集項目へ `MOVE` する |
| 4.0 以降の、`PIC X(8)` の `COMP-X` や `COMP-5` の文字への `MOVE`、文字との比較 | 18 桁で実行しました。さらに古い版の `MOVE` は 20 桁です | 18 桁か 19 桁かが決まらないので、実行の前に拒否します（[UAR021](../unspecified-behaviour.md#登録済みの点)）。`unguaranteed` では 18 桁です | 先に 20 桁の `DISPLAY` の項目へ `MOVE` する |
| 桁数が偶数の `COMP-3` で、最初の半バイトがゼロでないもの。たとえば `PIC 9(4)` の `X"12345F"` | `run` では 12345 になり、Java では止まりました | その数を読むところでプログラムが止まります（[UAR020](../unspecified-behaviour.md#登録済みの点)）。`unguaranteed` では 2345 です | データを直すか、項目を 1 桁多く記述する |
| `UAR001=unguaranteed` で、`4 ** F` のように `COMP-1` か `COMP-2` の項目を指数にする | 指数から小数点が落ちました：1.5 は 15 になりました | 項目の内容が整数でないかもしれないので、実行の前に拒否します（[UAR004](../unspecified-behaviour.md#登録済みの点)）。どの段階でも受け入れません | 内容が整数なら、先に `PIC 9(4)` のような項目へ `MOVE` し、それを指数にする：内容が 2 なら `4 ** E` は 16 です |

**最初の受取り側は十分な大きさが必要です。足りないと、桁や符号が何の知らせもなく失われます。**

- `BINARY-CHAR` は 3 桁、`BINARY-SHORT` は 5 桁、`BINARY-LONG` は 10 桁、`BINARY-DOUBLE` は 20 桁までです。`PIC X(8)` の項目は 20 桁までです。
- `-` を持つ編集項目は符号を残します。符号付きの `DISPLAY` の項目は、文字へ転記すると符号を失います。

次のプログラムは `-2147483647` と `00000000000000000012` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DIGITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 COUNT-L BINARY-LONG VALUE -2147483647.
       01 COUNT-X PIC X(8) COMP-X VALUE 12.
       01 COUNT-E PIC -(10)9.
       01 COUNT-D PIC 9(20).
       01 TEXT-X PIC X(20).
       PROCEDURE DIVISION.
           MOVE COUNT-L TO COUNT-E
           MOVE COUNT-E TO TEXT-X
           DISPLAY TEXT-X
           MOVE COUNT-X TO COUNT-D
           MOVE COUNT-D TO TEXT-X
           DISPLAY TEXT-X
           GOBACK.
```

## 符号や USAGE のある BLANK WHEN ZERO

**`BLANK WHEN ZERO` を書けるのは、`S` のない `DISPLAY` の数字項目と、`*` のない数字編集項目だけです**（HRLHLHPDF404、HRLHLHPDF40Q）。Micro Focus は `BWZSTAR` のとき `*` も受け付けます。ほかの方言では、`*` のあるプログラムはまだ拒否されません。それ以外は、どの方言でも実行前に拒否されます。次のプログラムは拒否されます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLANKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(4) COMP BLANK WHEN ZERO.
       PROCEDURE DIVISION.
           MOVE -12 TO AMOUNT
           DISPLAY AMOUNT
           GOBACK.
```

メッセージは次のとおりです。

```text
AMOUNT cannot have BLANK WHEN ZERO, as its USAGE, its own or that of a group around it, is not DISPLAY: show the number through an item with an edited picture, such as ZZ9 BLANK WHEN ZERO
```

数の項目から句を取り、編集用の PICTURE の項目で表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLANKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(4) COMP VALUE -12.
       01 SHOWN PIC -(4)9 BLANK WHEN ZERO.
       PROCEDURE DIVISION.
           MOVE AMOUNT TO SHOWN
           DISPLAY "[" SHOWN "]"
           MOVE 0 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY "[" SHOWN "]"
           GOBACK.
```

`[  -12]` と `[     ]` を表示します。

- `-(4)9` と `-9(4)` は符号を示し、`S9(4)` より 1 バイト長くなります。レコードの中の項目では、レコードの配置が変わります。負にならない数は `S` を取るだけで済みます。
- `COMP` の集団の中では、項目に `USAGE DISPLAY` を書きます。
- 集団項目（報告書と画面の集団も）では、その中の数の項目それぞれに句を書きます。
- `COMP-1` と `COMP-2`：`ZZ9.99 BLANK WHEN ZERO` のような編集用の PICTURE の項目に転記します。
- `INDEX`：`SET N TO X` のあと、数字項目 `N` を編集項目に転記します。`POINTER`：表示する数がないので、句を取ります。
- `X(3)` のような PICTURE や、`PICTURE` のない `VALUE "ABC"`：句を取るか、`ZZ9` のような数の PICTURE を書きます。
- GnuCOBOL：`FROM` や `USING` で数を表示し、`PICTURE` のない画面項目：数の PICTURE を書きます。
- `PIC SZZ9` は句がなくても拒否されます。`-ZZ9` か `+ZZ9` と書いてください。
- `ISO:1985`：`S` についてのメッセージは [`UDT072`](../unspecified-behaviour.md#登録済みの点) を挙げます。1985 年の規格が、許されるかどうかを述べていないためです。`--unspecified` のどの段階でも受け入れません。
- RM/COBOL：符号を末尾の `+` にするコンパイルオプション S は、まだサポートしていません。`9(4)+` と書いてください。
