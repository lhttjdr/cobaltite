# 文字を数へ MOVE するとき（GnuCOBOL）

方言 `GC` では、文字を数へ `MOVE` すると cobc 3.2 と同じ数になります。古い版の Cobaltite は文字を 1 つずつ数字とみなしていたため、空白、符号、小数点のある文字を転記するプログラムは結果が変わります。

関連：[数値](numbers.md) · [規則](../execution/semantic-rules.md) · [すべての文書](../README.md)

```cobol
       identification division.
       program-id. amounts.
       data division.
       working-storage section.
       01 typed         pic x(6).
       01 pieces        pic 9(6).
       01 amount        pic s9(4)v99.
       procedure division.
       main-paragraph.
           move "12" to typed.
           move typed to pieces.
           display "pieces: " pieces.
           move " -1.5" to typed.
           move typed to amount.
           display "amount: " amount.
           stop run.
```

`pieces: 000012` と `amount: -0001.50` を表示します。古い版は `pieces: 120000` を表示し、金額も別の数でした。

## 影響を受けるプログラム

- `--dialect GC` で、英数字項目、その一部、関数の結果を数字項目や数字編集項目へ転記するか、`UNSTRING` で数字項目に入れるプログラム。
- `READ INTO` と `RETURN INTO`。[レコードの文字](read-into.md#gnucobol)を転記します。
- `RETURN-CODE` と `SORT-RETURN` には[独自の規則](#return-code-と-sort-return)があります。
- 影響を受けないもの：数字だけの文字、浮動小数点の受取り側（`COMP-1`、`COMP-2`）、ほかの方言。

## 数とみなされるもの

- 数字。前に `+` か `-` を 1 つ、小数点を 1 つ置けます。
- 空白、タブ、行末、コンマはどこにあってもよく、無視されます。`DECIMAL-POINT IS COMMA` ではコンマが小数点になり、ピリオドが無視されます。一部のプログラムだけにこの句があるときは、`MOVE` のあるプログラムの句に従います。
- それ以外の文字は、`COMP`、`COMP-3`、`COMP-5` の項目、小数のある項目、数字編集項目ではゼロになります。

## プログラムが止まるとき

`12-` のように数でない文字を、`USAGE DISPLAY` の整数へ転記するとき：

```text
not supported: a MOVE of characters which are no number to an integer of USAGE DISPLAY
```

cobc はほかの文字の位置によって、数字の一部かゼロをそこに残します。そのため、推測せずにプログラムを止めます。数は `NUMVAL` で取り出してください。数字の後の符号も読み取ります：

```cobol
       identification division.
       program-id. credit.
       data division.
       working-storage section.
       01 typed         pic x(6) value "12-".
       01 pieces        pic s9(6).
       procedure division.
       main-paragraph.
           compute pieces = function numval(typed).
           display "pieces: " pieces.
           stop run.
```

`pieces: -000012` を表示します。

次の場合も拒否し、何も実行しません：

- `MOVE "-5" TO N`：引用符付きで、数字以外を含む定数を、`USAGE DISPLAY` の整数か `COMP-3` の項目へ転記するとき。何も実行しません。引用符のない数 `MOVE -5 TO N` を書いてください。
- **符号付きの数、または符号のある数字編集項目を引数とする文字関数の結果。** 例えば `N PIC S9(3)` のときの `MOVE FUNCTION UPPER-CASE(N) TO M` を、数字項目や数字編集項目へ転記するとき。cobc は関数と受取り側によって符号を残したり失ったりします。数をそのまま転記してください：`MOVE N TO M`。PICTURE に通貨記号、`*`、`/`、`V`、`P` のある編集項目も拒否します。数字、空白、コンマ、小数点だけの編集項目は実行します。

## RETURN-CODE と SORT-RETURN

**9 文字以下の英数字項目は、そこでは別の数になります。** cobc は各文字を 1 桁の数字とみなし、空白も 0 として数えます。

```cobol
       identification division.
       program-id. codes.
       data division.
       working-storage section.
       01 typed         pic x(5) value "12".
       01 pieces        pic 9(5).
       procedure division.
       main-paragraph.
           move typed to return-code.
           display "at once: " return-code.
           move typed to pieces.
           move pieces to return-code.
           display "by a number: " return-code.
           move 0 to return-code.
           stop run.
```

`at once: +000012000` と `by a number: +000000012` を表示します。

- **対処：** 上のプログラムのように、文字を先に数字項目へ転記し、それを `RETURN-CODE` へ転記してください。
- 10 文字以上の項目と、`TRIM` などの関数の結果は、ほかの受取り側と同じ数になります。
- **拒否するもの：** 9 文字以下の項目の一部。例えば `MOVE typed(1:2) TO RETURN-CODE`。cobc はその部分の外の文字を使うためです。引用符付きで、数字以外を含む定数も拒否します。
