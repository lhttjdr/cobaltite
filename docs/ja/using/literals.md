# `O"52"` でプログラムが止まるとき（Micro Focus）

この文書は英語版 [`docs/using/literals.md`](../../using/literals.md) の翻訳です。正式なのは英語版です。

データ項目 `O` のすぐ後に定数がある Micro Focus のプログラムが、古い版の Cobaltite では動いたのに拒否されるとき、何を直すか。

関連：[Micro Focus の定数](../dialects/compatibility/README.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [文書の目次](../README.md#文書の目次)

**`--dialect MF` では、文字 `O` のすぐ後に引用符があると 8 進定数と読み、拒否します。** マネージ COBOL のページがこの形で書いており（Visual COBOL 12.0 の Nskd_n6eAYpo1iRdMHiGag）、ネイティブ COBOL にあるかを述べたページはありません。ほかの方言は以前と同じです。

## 影響を受けるプログラム

| プログラムにあるもの | 古い版 | 現在 |
| --- | --- | --- |
| データ項目 `O` と、空白のない `DISPLAY O"52"` | 項目と定数を表示：`252` | `not supported: the octal literal O"52"`、コードは `UDT064`。何も実行しない |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOGETHER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O PIC X VALUE "2".
       PROCEDURE DIVISION.
           DISPLAY O"52"
           STOP RUN.
```

## 対処

- 項目を指すなら、間に空白を入れます。プログラムは `252` を表示します。

```cobol
           DISPLAY O "52"
```

- 8 進の数を指すなら、16 進で書きます。`o"52"` の数は `h"2a"` です。
