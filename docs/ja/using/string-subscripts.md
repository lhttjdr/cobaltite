# `STRING`、`UNSTRING`、`INSPECT` が自分の添字を変えるとき

この文書は英語版 [`docs/using/string-subscripts.md`](../../using/string-subscripts.md) の翻訳です。正式なのは英語版です。

方言 IBM、ISO 1985、Micro Focus のプログラムで、`STRING`、`UNSTRING`、`INSPECT TALLYING` の後の結果が古い版の Cobaltite と違うときに知っておくこと。

関連：[規則](../execution/semantic-rules.md) · [自分の規則ファイル](rule-files.md) · [文書の目次](../README.md#文書の目次)

**すべての作用対象の添字、部分参照、長さ、関数は、文が何かを変える前に一度だけ評価されます。** 古い版の Cobaltite は、その一部を文の途中で評価していました。

## 影響を受けるプログラム

作用対象が依存する項目を、その文自身が変える場合だけです。

- `UNSTRING ... INTO N PART(N)`。`DELIMITER IN`、`COUNT IN`、`POINTER`、`TALLYING` の項目の添字が `N` の場合も同じです。
- `STRING ... INTO R` で、送り出し項目、区切り、ポインタの添字や長さが `R` の一部である場合。

| 方言 | 規則 | 出典 |
| --- | --- | --- |
| `IBM` | 最初に一度 | Enterprise COBOL 6.4 Language Reference の 487、498、499 ページ |
| `ISO:1985` | 最初に一度 | X3.23-1985、XVII-68 と XVII-69 |
| `MF` | 最初に一度 | `UNSTRING` は HRLHLHPDFC0B の規則 22。`STRING` は指令 `OLDSTRSUB` の既定値が `NOOLDSTRSUB` であることから導いたもの |
| `GC` | 各作用対象の番が来たとき。ポインタは一度だけ、`DELIMITER IN` と `COUNT IN` はその部分を転記する前 | GnuCOBOL 3.2 で測定 |
| `RM` | マニュアルに記述がないため、結果に影響する場合は拒否 | RM/COBOL Language Reference 8.0 の第 6 章 |

## 例

最初の部分が、2 番目の部分を入れる欄の番号です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLUMNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(5) VALUE "3,ABC".
       01  N PIC 9 VALUE 1.
       01  POS PIC 99 VALUE 1.
       01  ALL-PARTS VALUE "---------".
           05  PART PIC X(3) OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           UNSTRING TEXT-IN DELIMITED BY "," INTO N PART(N)
           DISPLAY N " " ALL-PARTS
           STOP RUN.
```

`IBM`、`ISO:1985`、`MF` では `3 ABC------` を表示します。文の開始時に `N` が 1 だったからです。`GC` では `3 ------ABC` を表示します。

**文の前に添字が有効な値でないプログラムは停止します。** このプログラムの `N` が 1 ではなく 0 の場合、`IBM`、`ISO:1985`、`MF` では何も表示せず、`a subscript of PART is 0, and has to be from 1 to 3` で終了します。古い版は `GC` と同じく `3 ------ABC` を表示していました。下のように 2 つの文に分けてください。

## 書き方

ポインタを使って 2 つの文に分けると、2 番目の文は新しい `N` で始まります。上の `UNSTRING` の代わりに次の行を書くと、どの方言でも `3 ------ABC` を表示します。

```cobol
           UNSTRING TEXT-IN DELIMITED BY "," INTO N
               WITH POINTER POS
           UNSTRING TEXT-IN DELIMITED BY "," INTO PART(N)
               WITH POINTER POS
```

`STRING` では、文の前に添字を別の項目へ転記するか、同じように 2 つの文に分けます。

プログラムを変えずに GnuCOBOL と同じ結果にするには、[自分の規則ファイル](rule-files.md)の `[run]` に `string-subscripts = "in-turn"` を設定します。その場合はマニュアルのとおりではなくなります。

## `INSPECT TALLYING`

**カウンタが複数ある `INSPECT ... TALLYING` で、その 1 つが後の句、または同じ文の `REPLACING` 句の添字になっている場合も同じです。** RM/COBOL にも規則があります。

| 方言 | 規則 | 出典 |
| --- | --- | --- |
| `IBM` | 最初に一度 | Enterprise COBOL 6.4 Language Reference の 360 ページ |
| `ISO:1985` | 最初に一度 | X3.23-1985、VI-96、規則 4。`REPLACING` 句は VI-99、規則 15 |
| `MF` | 最初に一度 | HRLHLHPDF90C |
| `RM` | 最初に一度 | RM/COBOL Language Reference 8.0 の 6-100 ページ、規則 4 |
| `GC` | 句を 1 つずつ | GnuCOBOL 3.2 で測定 |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(4) VALUE "AABB".
       01  I PIC 9 VALUE 1.
       01  ALL-N VALUE "000".
           05  N PIC 9 OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           INSPECT TEXT-IN TALLYING I FOR ALL "A" N(I) FOR ALL "B"
           DISPLAY I " " ALL-N
           STOP RUN.
```

`IBM`、`ISO:1985`、`MF`、`RM` では `3 200` を表示します。文の開始時に `I` が 1 だったからです。`GC` では `3 002` を表示します。どの方言でも GnuCOBOL と同じ結果にするには、カウンタごとに `INSPECT` を 1 つずつ書き、`REPLACING` も別の文にします。

同じ文に `REPLACING` がある場合：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LETTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(4) VALUE "AAxB".
       01  I PIC 9 VALUE 1.
       01  ALL-LETTERS VALUE "PQR".
           05  LETTER PIC X OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           INSPECT TEXT-IN TALLYING I FOR ALL "A"
               REPLACING ALL "x" BY LETTER(I)
           DISPLAY I " " TEXT-IN
           STOP RUN.
```

`IBM`、`ISO:1985`、`MF`、`RM` では `3 AAPB`、`GC` では `3 AARB` を表示します。`IBM` と `MF` については推論です。マニュアルは `INSPECT` 全体について「一度だけ」とし、同時に 2 つの句は 2 つの文として働くとしています。

## 拒否される場合

**次のプログラムは以前の版では動きましたが、今は開始前に拒否され、何も表示も書き込みもしません。** 以前の結果は、その方言の結果と同じとは限りませんでした。2 つの文に分けるか、文の前に値を別の項目へ転記します。

| 方言 | 場合 | メッセージ |
| --- | --- | --- |
| `GC` | 探す文字列や `BEFORE`、`AFTER` の後の文字列が前の句のカウンタに依存する `INSPECT TALLYING` | `INSPECT TALLYING with P in a phrase after one whose counter changes it` |
| `GC` | 1 つの `DELIMITED BY` の前に項目が複数あり、その区切りの位置を文が変え得る `STRING` | `STRING with several items before DELIMITED BY A, whose place this STRING can change` |
| `GC` | 同じ形で、`DELIMITED BY` の後が関数であり、その値を文が変え得る場合 | `STRING with several items before DELIMITED BY a function, whose value this STRING can change` |
| `RM` | 作用対象の位置が依存するものを変える `STRING` と `UNSTRING` | `there is no rule for run.string-subscripts` |
| `IBM`、`ISO:1985`、`MF`、`RM` | `TALLYING` と `REPLACING` のある `INSPECT` で、`REPLACING` の後の関数がカウンタに依存する場合 | `INSPECT with TALLYING and REPLACING, with a function after REPLACING which depends on a counter` |

次のものは Java への変換だけが拒否します。`run` とコンパイルしたプログラムは実行します。

- `GC` で、作用対象の位置が途中で変わる `STRING` と `UNSTRING`。
- `IBM`、`ISO:1985`、`MF` で、文が変える添字、位置、長さの項目が、`PICTURE` に `P` を持つか、18 桁を超える場合。

**2 つのパラメータは別々の項目とみなします。** `CALL` が両方に同じ項目を渡すと、上の `GC` と `RM` の拒否はそれを見つけられず、結果がコンパイラと異なることがあります。パラメータごとに別の項目を渡してください。

## 存在しない作用対象

**`STRING` と `UNSTRING` は、存在しない作用対象に達したときだけ止まります。** 範囲外の添字、部分参照、繰り返し回数と、アドレスのない `LINKAGE SECTION` の項目がこれに当たります。文が達しないのは次のものです。

- `STRING` のあふれの後の送り出し項目と区切り。`POINTER` が受け取り側の中にないときは、すべての送り出し項目と区切り。
- `UNSTRING` で、入れる部分が残っていない受け取り側と、その `DELIMITER IN` と `COUNT IN`。
- `POINTER` がテキストの中にないときの、`UNSTRING` の区切り、受け取り側、`TALLYING IN` の項目。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NO-ROOM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(6) VALUE "abcdef".
       01  K PIC 9 VALUE 0.
       01  ALL-PARTS VALUE "pqr".
           05  PART PIC X OCCURS 3 TIMES.
       01  R PIC X(3).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           STRING TEXT-IN PART(K) DELIMITED BY SIZE INTO R
               ON OVERFLOW DISPLAY "NO ROOM " R
           END-STRING
           UNSTRING TEXT-IN DELIMITED BY "," INTO R PART(K)
           DISPLAY R " " ALL-PARTS
           STOP RUN.
```

`IBM`、`ISO:1985`、`MF`、`GC` では `NO ROOM abc` と `abc pqr` を表示します。`PART(K)` を入れる場所も、`PART(K)` に入れる部分もないからです。`R` が 7 文字なら文は `PART(K)` に達し、`a subscript of PART is 0, and has to be from 1 to 3` で実行が止まります。

- **影響を受けるプログラム：** 古い版の `cobaltite java` で変換した、この 4 つの方言のプログラムです。このような文で、上のメッセージか `a record is used, but it has no address` で止まりました。変換し直してください。下の「Java でまだそうならない場合」を除き、`run` やコンパイルしたプログラムと同じく、実行が続きます。このために文の前に `IF K > 0` のような検査を書く必要はありません。
- **関数は最初に評価されます。** `IBM`、`ISO:1985`、`MF` では、あふれの後の関数も同じです。そのため `STRING TEXT-IN FUNCTION UPPER-CASE(PART(K)) DELIMITED BY SIZE INTO R` は、`POINTER` が受け取り側の中にない場合を除いて止まります。`GC` では、順番が来たときに評価されます。
- **`GC` でまだそうならない場合：** [入力の記述](input/README.md)に `rest = "unknown"` があるときのように、内容の分からないバイトがあると、`run` とコンパイルしたプログラムは止まります。文の前にすべての作用対象を調べるからです。
- **Java でまだそうならない場合（`STRING` のみ）：** 項目の文字が分からないとき、たとえば `B` が `CBL_ALLOC_MEM` の新しいメモリーから `MOVE` されたとき、Java はそれらを先に調べる場所で止まることがあり、メッセージは項目または関数の結果を示します。`P` が 0 のときの `STRING FUNCTION TRIM(B) DELIMITED BY SIZE INTO R POINTER P` や、あふれの後の `B DELIMITED BY ","` は `B is used, but what is in it is not known` で止まります。あふれの後の `FUNCTION UPPER-CASE(B) DELIMITED BY ","` では `the result of the function is used, but what is in it is not known` です。それ以外では、`STRING W DELIMITED BY SIZE B DELIMITED BY SIZE INTO A` のように Java は `run` と同じく続きます。`UNSTRING` にこのような停止はなく、T が分からない `UNSTRING W DELIMITED BY "," INTO A T` も `run` と同じく続きます。先に `B` に値を入れるか、文を `IF P > 0` で囲んでください。
- **`STRING` の受け取り側と `UNSTRING` の送り出し側は、どの場合も存在しなければなりません。** `POINTER` がテキストの中にないときも同じです。
