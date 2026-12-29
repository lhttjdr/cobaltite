# 関数や文字列の文が拒否されるとき（Micro Focus）

この文書は英語版 [`docs/using/strings-functions.md`](../../using/strings-functions.md) の翻訳です。正式なのは英語版です。

Micro Focus のプログラムが `NUMVAL-F` で止まるとき、または `STRING`、`UNSTRING`、文字の関数で拒否されるとき、何を直すか。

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

## マニュアルが許さない項目を使う STRING、UNSTRING、関数

**プログラムは実行前に拒否され、何も表示せず、何も書きません。** `check` はそれぞれの場所をエラーとして報告し、`run`、`compile`、`java` は同じメッセージでプログラムを拒否します。

- 影響を受けるもの：次の 4 つの書き方のどれかがある Micro Focus のプログラム。ほかの方言のプログラムには影響しません。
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
