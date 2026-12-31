# 関数や文字列の文が拒否されるとき

この文書は英語版 [`docs/using/strings-functions.md`](../../using/strings-functions.md) の翻訳です。正式なのは英語版です。

Micro Focus のプログラムが `NUMVAL-F` で止まるとき、または `STRING`、`UNSTRING`、文字の関数で拒否されるとき、何を直すか。IBM、ISO 1985、RM/COBOL、GnuCOBOL については[その節](#ibmiso-1985rmcobolgnucobol-のプログラム)を見てください。

関連：[ファイルに書かれた意味の規則](../execution/semantic-rules.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [文書の目次](../README.md#文書の目次)

## 指数に符号のない数を NUMVAL-F に渡す

**プログラムは実行中にその文で止まります。それまでに表示したもの、書いたものは残ります。** 指数に符号を付けてください。`1.5E3` ではなく `1.5E+3` と書きます。

- 影響を受けるもの：`1.5E3` のようなテキストを `NUMVAL-F` に渡す Micro Focus のプログラム。指数のないテキストと、ほかの方言には影響しません。
- 以前の結果は 1500 でしたが、今は結果がありません。`NUMVAL-F` のページは指数の符号を必須としており（GUID-5166B535）、ほかの形の引数の結果は不定です（HRLHLHPDF790）。
- 指数があり、その前が 16 桁を超える数も同じです（例：`12345678901234567E+0`）。ページが認めるのは 16 桁までです。以前の結果はすべての桁を持っていました。このような数は指数なしで書いてください。
- `TEST-NUMVAL-F` で前もって調べられます。テキストが数なら 0、そうでなければ最初の誤りの位置で、ここでは 5 です。

次のプログラムは止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT-X PIC X(8) VALUE "1.5E3".
       01 AMOUNT-N PIC 9(5)V99.
       PROCEDURE DIVISION.
           COMPUTE AMOUNT-N = FUNCTION NUMVAL-F(AMOUNT-X)
           DISPLAY AMOUNT-N
           GOBACK.
```

`run` のメッセージは次のとおりです。

```text
NUMVAL-F cannot get a number from "1.5E3   "
```

`VALUE "1.5E+3"` にすると `0150000` と表示します。

## Micro Focus のマニュアルが許さない項目を使う STRING、UNSTRING、関数

**プログラムは実行前に拒否され、何も表示せず、何も書きません。** `check` はそれぞれの場所をエラーとして報告し、`run`、`compile`、`java` は同じメッセージでプログラムを拒否します。

- 影響を受けるもの：次の 4 つの書き方のどれかがある Micro Focus のプログラム。ほかの方言には[それぞれの規則](#ibmiso-1985rmcobolgnucobol-のプログラム)があります。
- STRING、UNSTRING、REVERSE、UPPER-CASE、LOWER-CASE の規則は、Object COBOL 4.1、Net Express 3.0 ～ 5.1、Server Express 1.0 ～ 5.1、Visual COBOL と Enterprise Developer 2.1 ～ 12.0 のマニュアルにあります。TRIM の規則は 7.0 ～ 12.0 のマニュアルにあります。エラーは Micro Focus のすべての方言で出ます。
- `OCCURS DEPENDING ON` のある集団項目のように長さが一定でないときは、`POINTER` を検査しません。
- `COMP-5` と `COMP-X` の項目、`NOTRUNC` のときの `COMP` の項目は、PICTURE ではなくバイトで判断します。実行中に、`PICTURE` が `9` の `COMP-5` または `COMP-X` の項目の位置が PICTURE の桁数を超えると、そこで止まります。桁数を十分に取ってください。

| 書き方 | 以前の結果 | 直し方 | ページ |
| --- | --- | --- | --- |
| 集団項目への `STRING ... INTO` | 集団項目にテキストとして入った | 集団項目の一部 `ORDER-G(1:6)`、または基本項目を書く | HRLHLHPDFC07 |
| テキストの長さに 1 を加えた値には桁数が足りない `POINTER` | 実行され、位置が入らなくなった所で止まった | 桁数の足りる項目を使う | HRLHLHPDFC07、HRLHLHPDFC0B |
| `DELIMITED BY` のない `UNSTRING` の `DELIMITER IN` または `COUNT IN` | 個数は受け取り側の長さだった | 取り除くか、`DELIMITED BY` を加える | HRLHLHPDFC0B |
| 数に対する `REVERSE`、`UPPER-CASE`、`LOWER-CASE`、`TRIM` | 数字を文字として扱った | その数を再定義する英数字項目、または数の一部 `AMOUNT(1:4)` を使う | HRLHLHPDF71A、HRLHLHPDF71H、HRLHLHPDF70S、GUID-9DE0BF67 |

次のプログラムは拒否されます。以前は `AB12C3044321` と表示しました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-G.
          05 ORDER-ID PIC X(4).
          05 ORDER-TY PIC X(2).
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 POS PIC 9 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       PROCEDURE DIVISION.
           STRING "A1" "B2" "C3" DELIMITED BY SIZE INTO ORDER-G
           UNSTRING LINE-X INTO ORDER-ID COUNT IN CNT POINTER POS
           DISPLAY ORDER-G CNT FUNCTION REVERSE(AMOUNT)
           GOBACK.
```

メッセージは次のとおりです。

```text
ORDER-G is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)
COUNT IN CNT is in an UNSTRING without DELIMITED BY, which it needs (HRLHLHPDFC0B)
POS cannot hold 13, 1 more than the size of LINE-X, as the POINTER of UNSTRING has to (HRLHLHPDFC0B)
AMOUNT is a number, but the argument of REVERSE has to be of letters or other characters (HRLHLHPDF71A)
```

次のプログラムは受け付けられ、同じ内容を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-G.
          05 ORDER-ID PIC X(4).
          05 ORDER-TY PIC X(2).
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 POS PIC 99 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       01 AMOUNT-X REDEFINES AMOUNT PIC X(4).
       PROCEDURE DIVISION.
           STRING "A1" "B2" "C3" DELIMITED BY SIZE INTO ORDER-G(1:6)
           UNSTRING LINE-X INTO ORDER-ID POINTER POS
           MOVE LENGTH OF ORDER-ID TO CNT
           DISPLAY ORDER-G CNT FUNCTION REVERSE(AMOUNT-X)
           GOBACK.
```

表示は次のとおりです。

```text
AB12C3044321
```

<a id="approximate-functions"></a>

## 近似結果を返す関数（UAR012）

**ARITHMETIC"MF" では、数値関数の結果は 39 桁で、40 桁のレジスタで計算し、39 桁目で切り捨てます。`MEAN`、`MEDIAN`、`MIDRANGE` は実行します。十の関数は点 `UAR012` で、既定では拒否します。六つの三角関数はどのレベルでも拒否します。**

- 影響を受けるプログラム：これらの関数の一つを使う、ARITHMETIC"MF" の Micro Focus プログラム。ほかの方言は影響を受けません：そこでは `MEAN(1 2 4) * 3` は IBM で 7.0000、GnuCOBOL で 6.9999 になります。
- `MEAN`、`MEDIAN`、`MIDRANGE` はそれぞれのページで定まっており（smh1742952184402、fzh1742952184503、alv1742952184588）、設定は要りません。`E` と `PI` は点ではありません：それぞれのページが 18 桁の小数を示しています（xjn1742952182451、jaz1742952185536）。
- 既定と `measured` では、実行の前に `SQRT`、`LOG`、`LOG10`、`EXP`、`EXP10`、`VARIANCE`、`STANDARD-DEVIATION`、`ANNUITY`、`PRESENT-VALUE`、`RANDOM` を拒否します。39 桁のうち何桁が正しいか、また `RANDOM` がどの数を返すかを述べるページがないためです（[マニュアルが定めていない動作](../unspecified-behaviour.md)）。`--unspecified UAR012=unguaranteed` で受け入れます。`cobaltite.toml` に書いて `cobaltite run --project . ROOT.cbl` でも同じです。警告には `UAR012` と `39-digits` が含まれ、桁の精度と `RANDOM` の数は独自のものです。
- `SIN`、`COS`、`TAN`、`ASIN`、`ACOS`、`ATAN` は、`UAR012=unguaranteed` でも含め、どのレベルでも拒否します。結果が COMP-2 で、まだ実装していないからです（HRLHLHCLANU038、pzm1742953020927）。
- 39 桁目は丸めずに切り捨てます。ページはどちらか述べておらず、レジスタは切り捨てます（HRLHLPDF603S005、zqh1742953045959）。
- 結果が 39 桁を超える厳密な数値関数はまだ定まっていません：39 桁を超えるときの切り捨てやサイズエラーを述べるページがありません。

結果が変わったプログラム：

| プログラム | 以前 | 現在 |
| --- | --- | --- |
| `FUNCTION MEAN(1 2 4)` と ARITHMETIC"MF"、既定 | 拒否（UAR012） | `     2.3333`、設定不要 |
| `(1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38`、`PIC 9V9(4)`、`UAR012=unguaranteed` | `10000`（1.0000、3 が 38 個） | `01000`（0.1000、3 が 39 個）、既定でも同じ |
| `(FUNCTION SQRT(2) - 1) * 10 ** 38 ROUNDED`、`PIC 9(38)`、`UAR012=unguaranteed` | `41421356237309504880168872420969807857`（40 桁） | `41421356237309504880168872420969807856`（39 桁） |
| `FUNCTION SIN(1)` を `ROUNDED` なしで `PIC 9V9(17)` に、`UAR012=unguaranteed` | 実行し、`084147098480789650` を表示 | どのレベルでも拒否 |

次のプログラムは既定で実行し、`     2.6667` を表示します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AVERAGE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION MEAN(1 2 5)
           DISPLAY SHOWN
           GOBACK.
```

次のプログラムは既定で拒否され、メッセージは `not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus` で始まります。メッセージには点 `UAR012` と調べた内容が続きます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROOT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION SQRT(2)
           DISPLAY SHOWN
           GOBACK.
```

コマンド `cobaltite run --dialect MF --unspecified UAR012=unguaranteed ROOT.cbl` は警告付きで `     1.4142` を表示します。次の `cobaltite.toml` を置いて `cobaltite run --project . ROOT.cbl` でも同じです：

```toml
[source]
dialect = "mf"

[unspecified]
rules = { UAR012 = "unguaranteed" }
```

次のプログラムは既定で拒否され、`--unspecified UAR012=unguaranteed` と `UAR012=measured` でも拒否されます。メッセージは `not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet` です：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SINE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION SIN(1)
           DISPLAY SHOWN
           GOBACK.
```

本文では、`PIC 9V9(4)` の `COMPUTE N = (1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38` は `01000`（0.1000、3 が 39 個）を表示します。

<a id="names-of-functions"></a>

## プログラムの名前が関数と同じとき

**`REPOSITORY` 段落に `FUNCTION ALL INTRINSIC` があるプログラムは、自分の名前（項目、条件、指標、定数、手続き、ファイル、呼び名、符号系などの名前）が組込み関数と同じだと拒否されます。** この段落に `INTRINSIC` 付きで書いた関数も同じです。マニュアルのページが禁じています（HRLHLHPDF206）。

- 影響があるもの：この段落とこのような名前がある Micro Focus のプログラム。Net Express 3.1 と Server Express 2.0 から。それより前の版では、この段落に関数はありません。
- 数えるのは、設定した版の Micro Focus にある関数だけです。`CURRENCY-SYMBOL` と `SUBSTITUTE` は使えます。`ULENGTH` はレベル 18 より前なら使えます。レベル 13 に `BOOLEAN-OF-INTEGER` と `INTEGER-OF-BOOLEAN` があるかどうかはわかりません。この 2 つの名前はそこでは拒否し、メッセージで理由を示します。
- この段落があるプログラムに含まれるプログラムにも影響します。
- ほかのプログラムには影響しません。この段落がなければ、`RANGE` は普通の名前です。

次のプログラムは何も実行せずに拒否します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RANGES.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       REPOSITORY.
           FUNCTION ALL INTRINSIC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RANGE PIC 9(3) VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY RANGE
           GOBACK.
```

```text
RANGE cannot be a name of the program, as the REPOSITORY paragraph has it as an intrinsic function (HRLHLHPDF206)
```

項目の名前を変えるか、`FUNCTION` を付けずに使う関数だけを書いてください。次の段落にすると `007` を表示します：

```cobol
       REPOSITORY.
           FUNCTION UPPER-CASE INTRINSIC.
```

## IBM、ISO 1985、RM/COBOL、GnuCOBOL のプログラム

**IBM、ISO 1985、RM/COBOL のプログラムに、そのマニュアルが禁じる作用対象があると、実行前に拒否され、何も表示せず、何も書きません。** `check` はそれぞれの場所をエラーとして報告します。GnuCOBOL は cobc 3.2 と同じく、これらの書き方をすべて受け付けます。

| 書き方 | 以前の結果 | 直し方 | IBM | ISO 1985 | RM/COBOL 12 |
| --- | --- | --- | --- | --- | --- |
| 受け取り側の長さに 1 を加えた値には桁数が足りない `STRING` の `POINTER` | 実行され、位置が入らなくなった所で止まった | 桁数の足りる項目を使う | SC27-8713-03、458 ページ | X3.23-1985、VI-131 | PDF 441 ページ |
| `UNSTRING` の `POINTER` で同じもの | 同じ | 同じ | 466 ページ | VI-136 | エラーではない |
| `DELIMITED BY` のない `UNSTRING` の `DELIMITER IN` または `COUNT IN` | 個数は受け取り側の長さだった | 取り除くか、`DELIMITED BY` を加える | 467 ページ | VI-136 | PDF 448 ページ |
| 数に対する `REVERSE`、`UPPER-CASE`、`LOWER-CASE`、`TRIM` | 数字を文字として扱った | その数を再定義する英数字項目を使う | 627、663、589、657 ページ | X3.23a-1989、A-67、A-51 | 関数がない |
| `STRING ... INTO A(2:3)`、`UNSTRING A(1:4)` | その部分を使った | その項目を再定義する集団項目の中に、その部分の基本項目を書く | エラーではない | VI-131、VI-136 | PDF 441、448 ページ |

次のプログラムは拒否されます。以前は IBM と ISO 1985 で `AB12044321` と表示しました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 ORDER-ID PIC X(4).
       01 POS PIC 9 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       PROCEDURE DIVISION.
           UNSTRING LINE-X INTO ORDER-ID COUNT IN CNT POINTER POS
           DISPLAY ORDER-ID CNT FUNCTION REVERSE(AMOUNT)
           STOP RUN.
```

IBM のメッセージは次のとおりです。ISO 1985 のメッセージはその規格のページを示します。

```text
COUNT IN CNT is in an UNSTRING without DELIMITED BY, which it needs (SC27-8713-03, p. 467)
POS cannot hold 13, 1 more than the size of LINE-X, as the POINTER of UNSTRING has to (SC27-8713-03, p. 466)
AMOUNT is a number, but the argument of REVERSE has to be of letters or other characters (SC27-8713-03, p. 627)
```

次のプログラムは受け付けられ、同じ内容を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 ORDER-ID PIC X(4).
       01 POS PIC 99 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       01 AMOUNT-X REDEFINES AMOUNT PIC X(4).
       PROCEDURE DIVISION.
           UNSTRING LINE-X INTO ORDER-ID POINTER POS
           MOVE 4 TO CNT
           DISPLAY ORDER-ID CNT FUNCTION REVERSE(AMOUNT-X)
           STOP RUN.
```

表示は次のとおりです。

```text
AB12044321
```

### 小数のある位置

`N` に小数があるとき、`A(N:1)` や `A(1:N)` の動作は方言によって違います。

| 方言 | 規則 | `N` が 2.6 のとき |
| --- | --- | --- |
| IBM | 固定小数点では切り捨て、浮動小数点では丸める（SC27-8714-03、110 ページ）。浮動小数点でちょうど .5 で終わる値では実行が止まる。点 `UAR023` | 2、浮動小数点では 3 |
| ISO 1985 | 整数でなければならないので、そこで実行が止まる（X3.23-1985、IV-23） | 止まる |
| RM/COBOL | そこで実行が止まる。点 `UAR024`（Language Reference 12、PDF 199 ページ） | 止まる |
| GnuCOBOL | cobc 3.2 と同じく、作用対象と商をそれぞれ切り捨てる | 2 |

- **ISO 1985 の式**は全体の値で判断します。`K PIC 9 VALUE 5` のとき、`A(K / 2 * 2:1)` は以前と同じく `A(5:1)` です。`A(K / 2:1)` は `a start or length of reference modification is 2.5` で止まり、`A(K / 3 * 3:1)` は 3 分の 1 に最後の桁がないので `4.99999999999999` で止まります。どちらも以前から別のメッセージで止まっていました。このような位置は、先に整数項目に計算するか、`FUNCTION INTEGER` を使ってください。
- **GnuCOBOL で結果が変わるもの：** 小数のある数から計算した位置と、除算のある位置。`W` が 1.5 のとき、`A(W + W:1)` は `A(2:1)` です。以前は `A(3:1)` でした。商に小数が出る整数も同じです。`K` が 5 のとき、`A(K / 2 * 2:1)` は `A(4:1)` で、以前は `A(5:1)` でした。和が必要なら、先に位置を整数項目に計算してください。
- **GnuCOBOL で実行前に拒否するもの：** 位置に書いた小数のある定数（`A(1.5:1)` など）と、`USAGE DISPLAY` でない小数のある項目。cobc 3.2 は小数点を除いた数字を取り、項目の外を読みます。以前は、計算した位置が項目の中の整数になれば動きました。`K` が 5 のとき、`A(K * 0.6:1)` は `A(3:1)` でした。
- **どの方言でも正しくするには、** 自分で切り捨てるか丸めてください：`COMPUTE POS ROUNDED = N`（`POS` は整数項目）。
- 以前は、このような位置があると、多くのプログラムが `A(0:1) is not within its 6 characters` のようなメッセージで止まりました。

### 今は動くもの

- **`UNSTRING`** は、IBM、ISO 1985、GnuCOBOL で、`UNSTRING FUNCTION UPPER-CASE(S)` のように文字を返す関数を分解できます。GnuCOBOL では定数も書け、どの `USAGE` の数にも編集項目にも入れられます。受け取り側が浮動小数点のとき、数字以外の文字を含む部分で実行が止まります。
- **`NUMVAL`、`NUMVAL-C`、`NUMVAL-F`** は `DECIMAL-POINT IS COMMA` のときも使えます。`NUMVAL("1,5")` は IBM、ISO 1985、GnuCOBOL で 1,5 です（`NUMVAL-F` は ISO 1985 にはありません）。`NUMVAL("1.5")` は、IBM と ISO 1985 では実行が止まり、ピリオドを読み飛ばす GnuCOBOL では 15 です。
- GnuCOBOL の **`STRING`** は、編集項目と `JUSTIFIED` の項目に文字をそのまま入れます。RM/COBOL の `STRING` は `USAGE DISPLAY` の数を受け取り側にできます。
- Java で未対応：浮動小数点の項目への `UNSTRING`、編集項目または `JUSTIFIED` の項目への `STRING`、関数 `TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`。
