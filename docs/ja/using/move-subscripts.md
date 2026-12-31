# `MOVE`、`INITIALIZE`、`SET` が自分の添字を変えるとき

この文書は英語版 [`docs/using/move-subscripts.md`](../../using/move-subscripts.md) の翻訳です。正式なのは英語版です。

複数の項目への `MOVE` の後や、`CORRESPONDING` を指定した `MOVE`、`ADD`、`SUBTRACT` の後、`INITIALIZE` や `SET` の後の結果が古い版の Cobaltite と違うとき、またはそこで止まるときに知っておくこと。

関連：[`STRING`、`UNSTRING`、`INSPECT`](string-subscripts.md) · [記憶域を共有する作用対象](overlapping-operands.md) · [結果が違うその他のもの](other-results.md) · [文書の目次](../README.md#文書の目次)

**`MOVE` の送出し側は、最初の受取り側に入る前に一度だけ決まります。受取り側は、左から右へ、それぞれの番になったときに決まります。** 古い版の Cobaltite は、数字項目と集団項目のように受取り側の種類が分かれるとき、送出し側をもう一度求めていました。

## 影響を受けるプログラム

`MOVE` が、送出し側の位置を決めるもの、または送出し側そのものを自分で変え、その後に別の種類の受取り側がある場合です。

- `MOVE N(I) TO I SHOWN` で、`I` が数字項目、`SHOWN` が集団項目、編集項目、各国語項目のいずれかの場合。
- Micro Focus の `TRUNC"ACU"` では、`B` が `COMP-5` の `MOVE A TO B N(B)` も該当します。`N(B)` は新しい `B` で決まります。
- `CORRESPONDING` を指定した `MOVE`、`ADD`、`SUBTRACT` で、最初の組が集団項目の添字を変える場合：[下記](#corresponding)。
- 自分の作用対象の添字を変える `INITIALIZE`：[下記](#initialize)。
- 受取り側が複数の `SET` で、その 1 つが送るものか、後の受取り側の添字を変える場合：[下記](#set)。

| 方言 | 送出し側 | 出典 |
| --- | --- | --- |
| `IBM` | 最初の受取り側の前に一度 | Enterprise COBOL 6.4 Language Reference 401 ページ |
| `ISO:1985`、`RM` | 最初の受取り側の前に一度 | X3.23-1985 VI-103 |
| `MF` | 最初の受取り側の前に一度 | HRLHLHPDFA02 |
| `GC` | 添字も部分参照もない項目は受取り側ごとに読み直し、ほかは一度 | GnuCOBOL 3.2 で実測 |

## 例

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLUMN-OF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  NUMBERS VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       01  I PIC 9 VALUE 2.
       01  SHOWN.
           05  FILLER PIC X.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE N(I) TO I SHOWN
           DISPLAY I " " SHOWN
           STOP RUN.
```

どの方言でも `3 3` と表示します。`N(2)` が両方に入ります。古い版は `SHOWN` に `N(3)` を使い、`3 5` と表示していました。

2 番目の結果が必要なら、文を 2 つ書きます。上の `MOVE` の代わりに次を書くと `3 5` と表示します。

```cobol
           MOVE N(I) TO I
           MOVE N(I) TO SHOWN
```

<a id="corresponding"></a>
## `CORRESPONDING` を指定した `MOVE`、`ADD`、`SUBTRACT`

**集団項目の添字は、その最初の組の前に一度だけ決まります。** 古い版は組ごとに求め直し、メッセージなしで違う結果になっていました。一度だけなのは添字だけです。各組が送る内容は、その番のときのものです。

- 出典：Enterprise COBOL 6.4 Language Reference 67、787 ページ、X3.23-1985 IV-18。Micro Focus のページには別の記述がないので、同じです。
- `TO` の後に集団項目が複数あるときは、それぞれの番に決まります。送出し側は全体で一度、`RM` では受取り側ごとに一度決まります。
- `GC` では以前と同じく組ごとに求め直します：GnuCOBOL 3.2 で実測。

次の例では、最初の組が `I` を変えます。`I` は表の最初の数字です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAIRS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  PLACES VALUE "123456".
           05  PLACE-OF OCCURS 3 TIMES.
               10  FIRST-N PIC 9.
               10  SECOND-N PIC 9.
       01  I REDEFINES PLACES PIC 9.
       01  NEW-ONES.
           05  FIRST-N PIC 9 VALUE 2.
           05  SECOND-N PIC 9 VALUE 7.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE CORRESPONDING NEW-ONES TO PLACE-OF(I)
           DISPLAY PLACES
           STOP RUN.
```

`IBM`、`ISO:1985`、`MF`、`RM` では `273456` と表示します。2 つの数はどちらも `PLACE-OF(1)` に入ります。古い版は `GC` と同じく `223756` と表示していました。

以前の結果が必要なら、組ごとに文を書きます。`MOVE CORRESPONDING` の代わりに次を書くと、どの方言でも `223756` と表示します。

```cobol
           MOVE FIRST-N OF NEW-ONES TO FIRST-N OF PLACE-OF(I)
           MOVE SECOND-N OF NEW-ONES TO SECOND-N OF PLACE-OF(I)
```

<a id="initialize"></a>
## `INITIALIZE`

**`INITIALIZE` は、最初の項目を設定する前に、すべての作用対象の添字と部分参照を一度だけ求めます（`MF`、`IBM`、`ISO:1985`、`RM`）。** 古い版の Cobaltite は、後の項目で求め直していました。`GC` は変わりません。

- 出典：X3.23-1985 IV-18 と VI-93、Enterprise COBOL 6.4 Language Reference 67、352 ページ、RM/COBOL 12 Language Reference PDF 195、350 ページ、Micro Focus は HRLHLHPDF90B。このページには `BY` の後の項目についての記述がないので、標準に従います。
- `BY` の後の項目の内容は、これまでどおり各項目の番のときのものです。一度だけ求めるのはその位置だけです。

影響を受けるのは、項目または `BY` の後の項目の添字、位置、長さを自分で変える文です。

| 文 | 以前 | 現在 |
| --- | --- | --- |
| `INITIALIZE K N(K)`：複数の項目があり、その 1 つが後の項目の添字であるもの | 新しい `K` の `N` | 文の実行前の `K` の `N` |
| `I` が `G(I)` の記憶域にある `INITIALIZE G(I) REPLACING NUMERIC BY V`。`BY V(I)` も同じ | 最初の変更より後の項目は、別の要素のものだった | すべて同じ要素のもの |
| `MF`：このような集団項目がビットデータ項目、ポインター、オブジェクト参照を持つもの、または `FASTINIT` を使うもの。`BY` の後が項目の `VALUE`。英数字定数による `NCHAR BY`。指令 `COMP` での数値による `NUMERIC BY` | 同上、または実行が止まった | すべて同じ要素のもの |
| 上のどれかで、新しい添字だけが有効でないもの | 実行が止まった | 実行できる |
| 上のどれかで、文の実行前の添字を使い、それが有効でないもの：0、表の範囲外、短すぎるパラメーターの終わりより後、まだ数値のない項目（`ISO:1985` では 0）、内容の分からない項目 | 新しい添字で実行した | その `INITIALIZE` で**実行が止まる** |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RESETS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  K PIC 9 VALUE 3.
       01  ALL-N VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       PROCEDURE DIVISION.
           INITIALIZE K N(K) REPLACING NUMERIC BY 2
           DISPLAY K " " ALL-N
           GOBACK.
```

`IBM`、`ISO:1985`、`MF`、`RM` では `2 13242` と表示します。設定されるのは `N(3)` です。古い版は `GC` と同じく `2 12542` と表示していました。

以前の結果が必要なら、項目ごとに `INITIALIZE` を書きます。上の `INITIALIZE` の代わりに次を書くと、`K` がその前に 0 でも、値がなくても、どの方言でも `2 12542` と表示します。

```cobol
           INITIALIZE K REPLACING NUMERIC BY 2
           INITIALIZE N(K) REPLACING NUMERIC BY 2
```

- 同じ集団項目の中でも同じです。`INITIALIZE A(I) REPLACING NUMERIC BY V` の後に `INITIALIZE B(I) REPLACING NUMERIC BY V` と書きます。
- `MF`：`K` が [`CBL_ALLOC_MEM`](library-routines.md) の新しいメモリーにあり、まだ何も入れていないとき、`INITIALIZE K N(K)` は [`UCA072`](../unspecified-behaviour.md#登録済みの点) で止まります。`K` を設定する前に読むためです。上の 2 つの文なら、この場合も実行できます。[入力の記述](input/README.md)に `rest = "unknown"` があるパラメーターでも同じで、`K is used, but what is in it is not known` となります。
- `--debugging` を使う `MF` と `ISO:1985`：このような項目（`INITIALIZE N(K) K` や、`I` を中に持つ `G(I)` も含む）に対する `USE FOR DEBUGGING` の節は、以前は新しい添字の要素の `DEBUG-SUB-1` と `DEBUG-CONTENTS` を受け取っていました。今は、設定された要素のものを受け取ります。
- Micro Focus の `FASTINIT` では、文の実行前の添字が指す要素だけが変わります。以前の結果は 2 つの要素の一部ずつを変えたもので、別の書き方はありません。
- 誤りが 2 つある文では、報告される誤りが変わることがあります。有効な数値のない添字は、範囲外の反復回数より先に報告されます。

<a id="set"></a>
## `SET`

**`SET` は、最初の受取り側を変える前に、送るものを一度だけ取り出します（`MF`、`IBM`、`ISO:1985`、`RM`、`HITACHI`）。** 古い版の Cobaltite は、指標名と指標データ項目ごとに求め直していました。`GC` は変わりません。GnuCOBOL 3.2 は受取り側ごとに求め直します（実測）。

| 受取り側 | 送るもの | 後の受取り側の添字 | 出典 |
| --- | --- | --- | --- |
| 指標名と指標データ項目、`TO`、`UP BY`、`DOWN BY` | 最初の受取り側の前に一度 | 前の受取り側が変えた後のもの | HRLHLHPDFC03、Enterprise COBOL 6.4 Language Reference 470 ページ、ANSI X3.23-1985 VI-128、RM/COBOL 12 Language Reference 195、423 ページ。`HITACHI` と `HITACHI64` は、マニュアルが標準を参照しているため ISO/IEC FCD 1989:2001 の 549 ページ |
| ポインタ | 一度 | `MF`：変えた後のもの。`IBM`：文の実行前のもの | HRLHLHPDFC03 には記述がないため ISO/IEC FCD 1989:2001 550 ページ、Enterprise COBOL 6.4 95 ページ |
| オブジェクト参照 | 一度 | 文の実行前のもの | Enterprise COBOL 6.4 95 ページ。`MF` はページに記述がないため ANSI X3.23-1985 IV-18 |

影響を受けるのは、受取り側が複数の `SET` で、前の受取り側が、送る項目またはその添字を変えるものです。後の受取り側の添字の記憶域にある、`IBM` のポインタと、`IBM` と `MF` のオブジェクト参照も該当します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T. 05 E PIC X OCCURS 9 INDEXED BY IX.
       01 TT. 05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.
       01 N PIC 9.
       PROCEDURE DIVISION.
           SET JX TO 3
           SET TI(1) TO JX
           SET JX TO 2
           SET TI(3) TO JX
           SET JX TO 1
           SET JX IX TO TI(JX)
           SET N TO IX
           DISPLAY N
           GOBACK.
```

`MF`、`IBM`、`ISO:1985`、`RM`、`HITACHI` では `3` と表示します。どちらにも `TI(1)` が入ります。古い版は `GC` と同じく `2` と表示しました。`HITACHI` では、数を `DISPLAY` で表示するため、ここで `--unspecified URR070=unguaranteed` が必要です。

以前の結果が必要なら、受取り側ごとに `SET` を書きます。受取り側が 2 つの `SET` の代わりに次のように書くと、どの方言でも `2` と表示します。

```cobol
           SET JX TO TI(JX)
           SET IX TO TI(JX)
```

<a id="what-stops-now"></a>
## 止まるようになったもの

**`IBM` と `MF` では、番になったときに決まる受取り側が、そのとき送出し側の記憶域にあると、実行が止まります。** 次のプログラムは古い版では動きました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRST-OF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  NUMBERS VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       01  FIRST-N REDEFINES NUMBERS PIC 9.
       01  I PIC 9 VALUE 2.
       01  SHOWN.
           05  FILLER PIC X.
       01  KEPT PIC 9.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE FIRST-N TO I SHOWN N(I)
           DISPLAY I " " SHOWN " " NUMBERS
           STOP RUN.
```

`N(I)` の番になったとき `I` は 1 で、`N(1)` は `FIRST-N` です。実行はそこで止まり、[`URR061`](overlapping-operands.md) を示します。`I` と `SHOWN` はすでに変わっています。先に数を別の項目に移してください。その `MOVE` の代わりに次を書くと `1 1 13542` と表示します。

```cobol
           MOVE FIRST-N TO KEPT
           MOVE KEPT TO I SHOWN N(I)
```

次のものも止まります。

| 方言 | 内容 | メッセージ | 対処 |
| --- | --- | --- | --- |
| `BYTE-MODE-MOVE` を指定した `MF` | `MOVE P TO G1 N G2` で、`CALL` またはアドレスにより集団項目 `G1` と `G2` が `P` の中の先頭バイトより後にある場合。以前は動き、`N` と `G2` には `G1` が変えた後の `P` が入った | `not supported: a MOVE from P, of which a copy is sent, to an item which starts within it` | 以前の結果が必要なら、`MOVE P TO G1` の後に `MOVE P TO N G2`。すべてに元の `P` が必要なら、`MOVE P TO W` の後に `MOVE W TO G1 N G2` |
| `MF`、Java だけ | 関数を `RETURN-CODE` と、`RETURN-CODE` を添字とする編集項目に `MOVE` する場合。例：`MOVE FUNCTION INTEGER(X) TO RETURN-CODE E(RETURN-CODE)`。Java にその結果を入れる変数がないため未対応。以前は動いたが、誤った要素を変えた | `not supported in Java: MOVE of a function to E, which is edited or in floating point, and to RETURN-CODE, which numbers it` | 先に関数を数字項目 `V` に移し、`MOVE V TO RETURN-CODE E(RETURN-CODE)` と書く |
| `MF` | 添字の中の関数の引数が、`LINKAGE` の項目の後ろまで続く部分で、長さが実行時にしか分からず、文がそれを変えるかもしれない場合 | `not supported yet: Q(1:2) is longer than the copy of 1 characters which this statement needs of it` | [下記](#a-part-behind-the-end-of-its-item) |

<a id="a-part-behind-the-end-of-its-item"></a>
### 項目の後ろまで続く部分

`Q` が `N` より短い `LINKAGE` の項目で、`M` が `Q` かもしれないとき、`MOVE C(FUNCTION NUMVAL(Q(1:N))) TO M G` は `M` を変える前に止まります。`STRING`、`UNSTRING`、`INSPECT` の中のこのような関数でも同じです。先に関数を計算してください：`COMPUTE V = FUNCTION NUMVAL(Q(1:N))` の後に `MOVE C(V) TO M G`。

このような部分そのものを数字項目、集団項目、編集項目に送る `MOVE`、たとえば `MOVE L(1:N) TO M G` は、写しが要らないので続きます。

## 動くようになったもの

古い版は次のものを実行前に拒否するか、途中で止まりました。

- `I` と表 `C` が同じレコードにある `MOVE C(I) TO I G`。
- `A` が数字項目、`G` が集団項目の `MOVE A TO A G`。`G` には `A` の文字が符号も含めてそのまま入ります。
- 最初の組が集団項目の添字を大きくしすぎる `MOVE CORRESPONDING`。その値はもう使われません。
- GnuCOBOL：`P` が `USAGE DISPLAY` の数字の表で、`V` が `P(I)` とバイトを共有する `MOVE P(I) TO N V`。`V` には、cobc 3.2 と同じく前の数字が入ります。
- `NUMVAL` のような小数を持ち得る関数が添字にあり、その引数を文が変える `STRING` と `UNSTRING`。

`MF` では、`MOVE` が送出し側を変え、その後で送出し側の先頭バイトより後、その中から始まる集団項目に文字を移す場合は、引き続き拒否します：`moving A to itself or to what is in the same record, and then its characters to R, which can start within it`。`A` を別の項目に移し、それを送ってください。
