# COMP-1 や COMP-2 の MOVE で 8.7 が 8.6 になるとき（Micro Focus）

この文書は英語版 [`docs/using/floating-moves.md`](../../using/floating-moves.md) の翻訳です。正式なのは英語版です。

浮動小数点項目から数への `MOVE` で最後の桁が 1 小さくなることがある理由と、代わりに何を書くか。

関連：[numbers](numbers.md) · [ファイルに書かれた意味の規則](../execution/semantic-rules.md) · [文書の目次](../README.md#文書の目次)

**`MOVE` は項目が持つ 2 進の数を切り捨て、丸めません。** Micro Focus も自分のプログラムについて同じことを述べています："COBOL does not round numbers by default" とあり、2.3 は `COMP-2` の項目を通すと 2.29 と表示されます（"Avoiding Data Inaccuracies"、[証拠](../../evidence/micro-focus.md#mf-move-floating)）。メッセージは出ません。`run`、コンパイルしたプログラム、Java は同じ動作です。

## 小さくなる結果

10 進の小数のほとんどは、2 進では正確に表せません。8.7 を入れた `COMP-1` の項目は 8.69999980926513671875 なので、次のプログラムは `8.6` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

- 受取り側の小数の桁数が数と同じなら、小数が 1 桁か 2 桁の数の約 4 割が該当します。
- 正確に表せる数には影響しません：12.5、0.25、整数。
- `INITIALIZE … REPLACING`、`MOVE CORRESPONDING`、`READ … INTO`、`WRITE … FROM` は、その中の `MOVE` と同じく切り捨てます。
- `--dialect IBM` では丸め、`--dialect GC` では切り捨てます。

## 数を 10 進で持つ

金額にはこれが最もよい対処です。10 進の PICTURE を持つ項目は 8.7 そのものを持ち、次のプログラムは `8.7` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC S9(7)V99 COMP-3.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

## 数を丸める

項目を `COMP-1` か `COMP-2` のままにする必要があれば、`ROUNDED` を付けた `COMPUTE` を使います。`ROUNDED` のない `COMPUTE` は `MOVE` と同じく切り捨てます。次のプログラムは `8.7` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           COMPUTE SHOWN ROUNDED = RATE
           DISPLAY SHOWN
           GOBACK.
```

式がこの項目だけなので、設定は要りません。

## 項目で計算する

浮動小数点項目を使うほかの算術と、それとの比較は、点 [UAR001](../unspecified-behaviour.md#登録済みの点) です。項目の何桁が演算に加わるかを述べたページがないので、既定では拒否します。次の設定があれば、このプログラムは `17.4` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 99.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           COMPUTE SHOWN ROUNDED = RATE * 2
           DISPLAY SHOWN
           GOBACK.
```

コマンドでの設定：

```sh
cobaltite run --dialect MF --unspecified UAR001=unguaranteed PRICE.cbl
```

プロジェクトでは `cobaltite.toml` に書きます。`cobaltite run --project . PRICE.cbl` がそれを読みます。

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UAR001 = "unguaranteed" }
```

## 項目が持つ値

`MOVE`、`VALUE`、`INITIALIZE`、データベースの列は、最も近い 2 進の数を `COMP-1` や `COMP-2` の項目に入れます。それは 10 進の数より少し大きいことも小さいこともあります。1.1 を入れた `COMP-2` の項目は 1.100000000000000088… で、` .110000000000000009E 01` と表示され、`PIC 9V9` には 1.1 を渡します。

## 以前のビルドと現在の結果

以前のビルドの Cobaltite は、ゼロから遠ざからない側の隣の 2 進の数を入れていました。そのため `--dialect MF` では、最も近い 2 進の数が元の数より大きい 10 進の数（1.1 や 0.1 など）を `COMP-1` や `COMP-2` の項目に入れるプログラムは、別の結果になります。コンパイルしたプログラムと Java も同じです。

| プログラム | 以前 | 現在 |
| --- | --- | --- |
| `MOVE 1.1 TO D` と `MOVE D TO N`。`D` は `COMP-2`、`N` は `PIC 9.9` | `1.0` | `1.1` |
| `MOVE 1.1 TO D` と `DISPLAY D` | ` .109999999999999987E 01` | ` .110000000000000009E 01` |
| `MOVE 1.1 TO F` と `DISPLAY F`。`F` は `COMP-1` | ` .10999999E 01` | ` .11000000E 01` |
| `COMPUTE N = D` と `COMPUTE N ROUNDED = D`。`D` は `COMP-1` か `COMP-2` | 拒否（`UAR001`） | 動く |
| `MOVE 0.1 TO D` の後の `IF D > 0.1`。`UAR001=unguaranteed` を使う場合 | 偽 | 真 |

正確に表せる数と、最も近い 2 進の数が元の数より小さい数（8.7 など）の結果は以前と同じです。以前の結果にする設定はありません。最後の桁が大事なところでは[数を 10 進で持って](#数を-10-進で持つ)ください。

## 外部浮動小数点項目

Micro Focus には外部指数を持つデータ項目があります。例えば `PIC +9.9(3)E+99` や `PIC -9.9(3)E-99` で、そのバイトは符号、仮数、`E`、指数の符号、2 桁の数字です（HRLHLHPDF40G）。`run`、コンパイルしたプログラム、Java は Micro Focus の規則でこれらを使えます：大きさ、外部形式の文字列定数を `VALUE` に書くこと（HRLHLHPDF40R）、数値、数値編集項目、`COMP-1`、`COMP-2`、ほかの外部浮動小数点項目との正確な `MOVE`、集団の移動は文字として、`DISPLAY` は保存されたバイト、参照修飾は英数字項目として（HRLHLHCLANU045F005）、`CALL` の `BY REFERENCE` と `BY CONTENT`。

次のプログラムは `+1.250E+01` と `00012500` を表示します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 SHOWN PIC 9(5)V9(3).
       PROCEDURE DIVISION.
           MOVE 12.5 TO RATE
           DISPLAY RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

### `JUSTIFIED` は拒否します

HRLHLHPDF40G と HRLHLHPDF40B は外部浮動小数点項目に `JUSTIFIED` を許さないので、実行前に `RATE cannot have JUSTIFIED, as its picture +9.9(3)E+99 is an external floating-point item: leave the clause out` で拒否します。句を外してください：`JUSTIFIED` は外部浮動小数点項目に効きません（HRLHLHPDF40G）。IBM と GnuCOBOL のプログラムは、その PICTURE が対応していない旨のメッセージのままです。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99 JUSTIFIED.
       PROCEDURE DIVISION.
           DISPLAY "X"
           GOBACK.
```

### まだ拒否するもの

次のプログラムは `run`、コンパイルしたプログラム、Java で同じ文言と終了状態（実行前は 1、`MOVE` では 3）で止まります。`not yet:` で始まるメッセージは、Micro Focus のどのページも結果を述べていないことを示します。ページの規則（`JUSTIFIED`、クラス条件、`REMAINDER` 付きの `DIVIDE`）は `not yet:` を付けずにそのページの文言のままです。

- 外部形式の文字列定数ではない `VALUE`（数値定数、`ZERO`、`SPACES`、PICTURE の形式に合わない文字列など）。次のプログラムは `not yet: the VALUE of RATE is not yet a text literal of its external form (HRLHLHPDF40R)` で止まります：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99 VALUE 12.5.
       PROCEDURE DIVISION.
           DISPLAY RATE
           GOBACK.
```

- 英数字または英数字編集のデータと外部浮動小数点項目の間の基本 `MOVE` はどちらの向きも拒否します（HRLHLHPDFA02）。項目へ移すときは `not yet: this MOVE to RATE, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02)`、項目から移すときは `not yet: this MOVE from RATE, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)` で止まります。集団の移動と、項目を再定義したデータ項目への文字列の移動はバイトだけを移します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 TEXT PIC X(10).
       PROCEDURE DIVISION.
           MOVE TEXT TO RATE
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 TEXT PIC X(10).
       PROCEDURE DIVISION.
           MOVE RATE TO TEXT
           GOBACK.
```

- ゼロ：数字も符号も述べたページがありません。次のプログラムは `not yet: MOVE of zero to the external floating-point item RATE: no page tells the digits or the sign of zero`、全てゼロのバイトは `not yet: MOVE from the external floating-point item RATE, which is zero: no page tells the value or the sign of zero` で止まります：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           MOVE 0 TO RATE
           GOBACK.
```

- 最後の桁が切り捨てられるか丸められる値：PICTURE より桁の多い値、または最初に捨てる桁が 5 以上の 2 進値。次のプログラムは `not yet: MOVE of 1.2345 to RATE, which has 4 digit positions: the last digit would be cut or rounded, and no page tells which` で止まります。最初に捨てる桁が 0 から 4 の値は実行されます（4 桁への 1.2341 など）：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           MOVE 1.2345 TO RATE
           GOBACK.
```

- `COMP-1` と `COMP-2` の読みで桁が異なる値：HRLHLHPDFA02 は「等価な内部浮動小数点値」を通して変換し、どちらであるかを述べたページがありません。次のプログラムは `not yet: MOVE of a value to RATE, whose picture +9(15)V9E-99 has 16 digits: COMP-1 and COMP-2 do not give the same digits, and no page tells which is the equivalent internal floating-point value (HRLHLHPDFA02)` で止まります：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9(15)V9E-99.
       PROCEDURE DIVISION.
           MOVE 0.1 TO RATE
           GOBACK.
```

- 指数が ±99 を超える、または `COMP-1`、`COMP-2` のオーバーフロー、アンダーフロー。次のプログラムは `not yet: MOVE of a value to RATE: the exponent must be a PIC 99 (HRLHLHPDF40G)` で止まります。オーバーフローは `overflow (COMP-1)`、アンダーフローは `underflow (COMP-1)` で止まります：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC -.9(4)E-99.
       01 SOURCE PIC +9.9(3)E+99.
       01 SOURCE-X REDEFINES SOURCE PIC X(10).
       PROCEDURE DIVISION.
           MOVE "+1.000E+99" TO SOURCE-X
           MOVE SOURCE TO RATE
           GOBACK.
```

- PICTURE の形式に合わないバイト：符号、数字、小数点、`E`、指数の符号、指数の桁のいずれかが合いません。次のプログラムは `not yet: MOVE from the external floating-point item RATE, whose bytes +1.2A0E+02 are not those of its picture +9.9(3)E+99: RATE has 'A' in a digit position` で止まります：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 RATE-X REDEFINES RATE PIC X(10).
       01 NUMBER PIC 9(4).
       PROCEDURE DIVISION.
           MOVE "+1.2A0E+02" TO RATE-X
           MOVE RATE TO NUMBER
           GOBACK.
```

- 算術（`ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE`、`PERFORM VARYING`）、比較、`EVALUATE`、レベル 88 の判定、`INITIALIZE`、`INSPECT`、`SORT` や `MERGE` のキー、`ACCEPT`、`STRING`、`UNSTRING`、`SEARCH`、`CALL BY VALUE`、組み込み関数、JSON と XML、`EXEC SQL` のホスト変数、画面と帳票の項目。ページは浮動小数点項目を数値オペランドとして許しますが精度を述べていないので、次のプログラムは `not yet: ADD with the external floating-point item RATE: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic with an external float (slice 2)` で止まります。`REMAINDER` 付きの `DIVIDE` は HRLHLHPDF80E により拒否します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           ADD 1 TO RATE
           GOBACK.
```

- クラス条件：HRLHLHPDF60H が外部浮動小数点項目に禁じています。次のプログラムは `RATE cannot be used in a class condition, as class conditions cannot be used for external floating-point items` で拒否します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           IF RATE IS NUMERIC DISPLAY "Y" END-IF
           GOBACK.
```

算術以外で数値を取る文（`PERFORM RATE TIMES`、`GO TO ... DEPENDING ON RATE`、`SET RATE UP BY 1`、`SET ... UP BY RATE`、`WRITE ... ADVANCING RATE`、ポインタの `UP BY RATE`、サイズに `RATE` を使う `ALLOCATE`、`LINAGE IS RATE LINES`）は、実行前に `not supported: RATE has the picture +9.9(3)E+99` で拒否します。Micro Focus では、`DECIMAL-POINT IS COMMA` のあるプログラムで実際の小数点を持つ外部浮動小数点項目は、実行前に `not yet: RATE is an external floating-point item with an actual decimal point, and the program has DECIMAL-POINT IS COMMA: no page tells whether its point byte is a comma (HRLHLHPDF40G)` で拒否します。仮定小数点（`V`）の項目は実行できます。IBM と GnuCOBOL は、その PICTURE に対応していない旨の拒否のままです。

`check` と `lint` は次のスライスまでこの項目を浮動小数点として扱います。`check --for run,compile,java` はこれらの拒否を報告します。IBM と GnuCOBOL は、その PICTURE が対応していない旨のメッセージのままです。
