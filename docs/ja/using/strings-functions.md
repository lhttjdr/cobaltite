# 関数や文字列の文が拒否されるとき（Micro Focus）

この文書は英語版 [`docs/using/strings-functions.md`](../../using/strings-functions.md) の翻訳です。正式なのは英語版です。

Micro Focus のプログラムが `NUMVAL-F` で止まるとき、または拒否されるとき、何を直すか。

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
