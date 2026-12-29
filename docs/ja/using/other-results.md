# 以前の Cobaltite と違う結果

この文書は英語版 [`docs/using/other-results.md`](../../using/other-results.md) の翻訳です。正式なのは英語版です。

どのプログラムが以前の Cobaltite と違うものを計算し、書き、表示するか、そして何をするか。

関連：[ファイルに書かれた意味の規則](../execution/semantic-rules.md) · [Java への変換](../translation/java.md) · [文書の目次](../README.md#文書の目次)

| 影響を受けるプログラム | 以前の Cobaltite | 現在 | すること |
| --- | --- | --- | --- |
| IBM メインフレームの方言：[30 桁を超える途中の結果](#30-桁を超える途中の結果)、`ARITH(EXTEND)` では 31 桁 | `ON SIZE ERROR` を実行するか、実行が止まる。Java はすべての桁で計算 | 先頭の桁が失われ、警告が出て、実行は続く | 演算の順序を変える |
| GnuCOBOL：ファイルがそのために開かれていないときの、[短すぎるレコードの `WRITE` や `REWRITE`、または長すぎるレコードの `REWRITE`](#短すぎるか長すぎるレコード) | 状態 44 | `WRITE` は 48、`REWRITE` は 49、`READ` のない `REWRITE` は 43 | これらの状態も調べる |
| ほかのすべての方言：同じ場合と、長すぎるレコードの `WRITE` | 状態 44 | そこで `UFI056` により実行が止まる | 先にファイルを開くか、`--unspecified UFI056=unguaranteed` で GnuCOBOL の状態を受け入れる |
| Java：開いているファイルへの `WRITE` や `REWRITE` で、`OCCURS DEPENDING ON` がレコードを短くしすぎる場合 | レコードを書き、状態 00 | 書かず、状態 44。`run` と同じ。[Micro Focus と IBM では実行が止まる](occurs-count.md) | 変換し直し、ファイルも作り直す |
| Java：`DISPLAY … UPON ENVIRONMENT-VALUE` や `ENVIRONMENT-NAME` の [`ON EXCEPTION` と `NOT ON EXCEPTION`](#environment-value-の例外) | Micro Focus：どちらも実行しない。GnuCOBOL：拒否 | `run` と同じく実行 | 変換し直す |
| Java：[`PIC N` の項目](#java-での各国文字)と `ZERO` や `SPACE` の比較、字類条件、部分参照、`STRING`、`UNSTRING`、`INSPECT` | バイトを文字として扱う | 各国文字 1 つが 1 つの位置。`run` と同じ | 変換し直す |
| Java、IBM メインフレームの方言と Micro Focus の `ARITHMETIC"VSC2"` を除く：商の `PICTURE` に `P` がある [`DIVIDE … REMAINDER`](#商に-p-があるときの剰余) | 違う剰余 | 商が実際に持つ値による剰余 | 変換し直す |
| Java：Micro Focus の [`INIT-BY-TYPE` での指標名](#指標名の最初の値) | 別の値 | 1 | 変換し直す |
| Java：[`SYNCHRONIZED` が空けるバイト](#synchronized-が空けるバイト) | X'00' のところが空白 | `run` と同じ | 変換し直す |
| Java：IBM メインフレームの方言で、短いレコードを読んだ後に[レコード領域の一部へ `MOVE` する](#レコード領域の残り)場合 | 残りを定義済みとして扱う | 残りを使うところで実行が止まる。`run` と同じ | レコードにあるものだけを読むか、領域全体を埋める |
| Java：[クラスの名前が、変換後のコードが使う Java のクラスと同じになるプログラム](#java-のクラスの名前)、たとえば `SHORT`、`INTEGER`、`LOCAL-DATE` | javac がクラスを拒否 | クラスに番号が付く。`Short2` や `LocalDate2` | 番号の付いたクラスを起動する |

## 30 桁を超える途中の結果

**`ARITH(COMPAT)` では、文の途中の結果は最大 30 桁です。それを超えると先頭の桁が失われますが、桁あふれではありません。** Enterprise COBOL 6.5 の Programming Guide は、各段階が何桁を持つかと、"the program continues running" であることを述べています（付録 A、837-840 ページ）。`ON SIZE ERROR` は "applies only to final results, not to any intermediate results" です（Language Reference 6.4、297 ページ）。

最初の文の積は 31 桁なので、先頭の桁が失われます。2 番目の文は先に割ります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC 9(18) VALUE 20000000000005.
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           COMPUTE R = A * B / A
           DISPLAY R
           COMPUTE R = A / A * B
           DISPLAY R
           GOBACK.
```

`--dialect IBM` では次のように表示し、

```text
000000000000000005
000020000000000005
```

1 回の実行につき 1 度、次の警告を出します。

```text
warning: an intermediate result has more than 30 digits: its first digits are cut off
```

掛ける前に割ってください。最初の行に `CBL ARITH(EXTEND)` を書くと 31 桁になり、最初の文も正しくなります。`cobaltite java` はこのオプションを拒否します。

30 桁を超えるべき乗（`**`）は、まだこうなりません。べき乗の内部の結果が何桁かをマニュアルが述べていないため、桁あふれのままです。

## 短すぎるか長すぎるレコード

**GnuCOBOL では、ファイルの状態がレコードの長さより先です。** 出力用に開かれていないファイルへの `WRITE` は、長さに関係なく 48 になります。レコードを書けるか置き換えられる場合だけ、文字の足りないレコードが 44 になります。これは cobc 3.2 で測定したものです。

ISO は実装者に任せており、IBM と Micro Focus のマニュアルには書かれていません。そのため、ほかのすべての方言では、両方が成り立つところで実行が [`UFI056`](../unspecified-behaviour.md) により止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOSHORT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD 3 TO 5.
       01 R.
          02 C PIC 9.
          02 T PIC X OCCURS 2 TO 4 DEPENDING ON C.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           MOVE 1 TO C
           WRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

`--dialect GC`、または `--dialect IBM --unspecified URR060=unguaranteed --unspecified UFI056=unguaranteed` では、次のように表示します。以前の Cobaltite では 1 行目が 44 で、Java の 2 行目は 00 でした。`--dialect MF --unspecified URR060=unguaranteed` では 48 と 00 を表示します。そこでは、`RECORD VARYING … DEPENDING ON` の数値だけが有効でない長さを与えます。

`URR060=unguaranteed` がないと、`--dialect MF` や `IBM` では最初の `WRITE` で実行が止まります。反復回数が [`OCCURS` の最初の数より小さい](occurs-count.md)ためです。

```text
48
44
```

**長すぎるレコードも影響を受けます。** ここでは `N` が 9 文字を与えますが、ファイルのレコードは最大 5 文字です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOLONG.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'long.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 5 DEPENDING ON N.
       01 R PIC X(5).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 N PIC 9 VALUE 9.
       PROCEDURE DIVISION.
           WRITE R
           DISPLAY S
           REWRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

`--dialect MF` または `IBM` では、最初の `WRITE` で実行が `UFI056` により止まります。以前の Cobaltite では 3 回とも 44 でした。`--unspecified UFI056=unguaranteed` では次のように表示します。

```text
48
49
44
```

## ENVIRONMENT-VALUE の例外

**Java では、環境変数のための `DISPLAY` の句が実行されます。** 名前が選ばれていないときの値が例外です（HRLHLHPDF80D）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETTING.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(5) VALUE 'on'.
       01 W PIC X(7).
       PROCEDURE DIVISION.
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           DISPLAY 'MODE' UPON ENVIRONMENT-NAME
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           GOBACK.
```

`--dialect GC` や `MF` では次のように表示します。以前の Java は、Micro Focus では空の行を 2 つ表示しました。

```text
no name
set    
```

## Java での各国文字

**Java では、`PIC N` の項目の 1 文字が 1 つの位置です。** `ZERO` と `SPACE` は項目と同じ長さです（Enterprise COBOL 6.4 の Language Reference、75、277、358 ページ）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WIDE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC N(4).
       01 K PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           MOVE ZERO TO N
           IF N = ZERO DISPLAY 'zero' ELSE DISPLAY 'not zero' END-IF
           MOVE N'abcd' TO N
           IF N(2:2) = N'bc' DISPLAY 'bc' ELSE DISPLAY 'not bc' END-IF
           INSPECT N TALLYING K FOR CHARACTERS
           DISPLAY K
           GOBACK.
```

`--dialect IBM` では次のように表示します。以前の Java は `not zero`、`not bc`、`8` を表示しました。

```text
zero
bc
4
```

## 商に P があるときの剰余

**Java では、剰余は商の項目が持つ値によるものです。** 商 176 は `PIC 9(3)PP` では 100 で、1234 - 7 * 100 は 534 です。IBM メインフレームの方言では変わりません。商は中間の項目にあり、剰余は 2 です（338 ページ）。メインフレームと同じように計算する Micro Focus の `$SET ARITHMETIC"VSC2"` でも変わりません。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HUNDREDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC 9(3)PP.
       01 R PIC 9(3).
       PROCEDURE DIVISION.
           DIVIDE 1234 BY 7 GIVING T REMAINDER R
           DISPLAY T ' ' R
           GOBACK.
```

`--dialect GC` では次のように表示します。以前の Java は `00100 002` を表示しました。`--dialect MF` では `001 534` です。

```text
00100 534
```

## 指標名の最初の値

**Java では、`INIT-BY-TYPE` が有効なとき、`WORKING-STORAGE SECTION` の指標名は 1 から始まります**（GUID-FC6FFD2F）。

```cobol
      $SET INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRSTONE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          02 C PIC X OCCURS 3 INDEXED BY K.
       01 I PIC 9(9).
       PROCEDURE DIVISION.
           SET I TO K
           DISPLAY I
           GOBACK.
```

`--dialect MF` では次のように表示します。以前の Java は `538976288` を表示しました。

```text
000000001
```

## SYNCHRONIZED が空けるバイト

**Java では、空いたバイトは `run` と同じです。** このプログラムは、そのうち X'00' のものをピリオドで表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SLACK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 M.
          02 N PIC X VALUE 'N'.
          02 O PIC S9(4) COMP-5 SYNC.
       PROCEDURE DIVISION.
           INSPECT M REPLACING ALL LOW-VALUE BY '.'
           DISPLAY M
           GOBACK.
```

`--dialect GC` や `IBM` では次のように表示します。以前の Java は `N ..` を表示しました。

```text
N...
```

## レコード領域の残り

**Java では、レコード領域の一部への `MOVE` で残りが定義されることはありません。** 短いレコードの後の残りは "is undefined" で（Enterprise COBOL 6.4 の Language Reference、429 ページ）、使うところで実行が止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'rest.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           MOVE 'XY' TO R(4:2)
           DISPLAY R(1:5)
           DISPLAY R
           CLOSE F
           GOBACK.
```

`--dialect IBM` では最初の `DISPLAY` が次のように表示し、2 番目で実行が止まります。以前の Java は残りを空白として表示しました。

```text
ABCXY
```

メッセージ：

```text
R is used, but READ left it undefined
```

## Java のクラスの名前

**プログラムのクラスが、変換後のコードが使う Java のクラスを隠す場合は、名前の後に番号が付きます。** COBOL の名前は変わりません。`CALL` とメッセージはその名前を使います。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOCAL-DATE.
       PROCEDURE DIVISION.
           DISPLAY 'today'
           GOBACK.
```

変換して、番号の付いたクラスを起動します。

```sh
cobaltite java --dialect GC --classes -o out LOCAL-DATE.cbl
java -cp out LocalDate2
```

次のように表示します。

```text
today
```
