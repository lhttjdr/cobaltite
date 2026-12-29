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
