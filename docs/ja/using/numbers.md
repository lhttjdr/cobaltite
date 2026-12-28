# 数の MOVE や比較でプログラムが止まるとき（Micro Focus）

この文書は英語版 [`docs/using/numbers.md`](../../using/numbers.md) の翻訳です。正式なのは英語版です。

2 進項目の値が PICTURE より多い桁を持つためにプログラムが止まるとき、何を直し、何を設定するか。

関連：[ファイルに書かれた意味の規則](../execution/semantic-rules.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [文書の目次](../README.md#文書の目次)

**プログラムは実行中にその文で止まります。それまでに表示したもの、書いたものは残ります。** `run`、コンパイルしたプログラム、Java のどれも同じです。最もよい対処は[先に DISPLAY の項目へ MOVE する](#すべての桁を残す)ことで、すべての桁が残ります。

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
