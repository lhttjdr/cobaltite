# VALUE に数が 2 つあって拒否されるとき

この文書は英語版 [`docs/using/value.md`](../../using/value.md) の翻訳です。正式なのは英語版です。

`VALUE 10 -1` や `VALUE 1 1` のあるプログラムが、古い版の Cobaltite では動いたのに拒否されるとき、何を直すか。

関連：[規則とそのページ](../dialects/compatibility/README.md) · [PERFORM、NOT、SET TO TRUE が思ったように動かないとき](control-flow.md) · [文書の目次](../README.md#文書の目次)

**演算子は前後を空白で区切るので、`10 -1` は 10 と -1 の 2 つの数です。** 値を 2 つ持てるのは条件名（レベル 88）だけです。ほかは `run`、`compile`、`java` が拒否し、何も実行しません。

## 影響を受けるプログラム

| プログラムにあるもの | `--dialect` | 古い版 | 今 |
| --- | --- | --- | --- |
| `78 K VALUE 10 -1` | MF | `K` は 9 | `10 -1 in the VALUE of K is two numbers: an operator has a space after it (HRLHLPDF603S001), as in 10 - 1` |
| `01 N PIC 9 VALUE 1 1` | MF、IBM、ISO 1985、RM | `N` に値が入らず、メッセージもない | `the VALUE of N has more than the one literal which that of a data item can have` |
| 同じもの、または `VALUES ARE 1 2 3` のある表 | GnuCOBOL とその他 | 同じ | `not supported: the VALUE of N with several literals, FROM or REPEATED` |
| `88 A VALUE 1 -1` | すべて | 拒否 | 動く：`A` は 1 と -1 で真 |

`--dialect GC` では、`78 K VALUE 10 -1` は cobc 3.2 と同じく以前のまま 9 です。

## 直し方

- レベル 78 では空白を入れます。`78 K VALUE 10 - 1` は 9 です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUES1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 K VALUE 10 -1.
       PROCEDURE DIVISION.
           DISPLAY K
           STOP RUN.
```

- データ項目には、持たせる値を 1 つだけ残します：`VALUE 1`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUES2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1 1.
       PROCEDURE DIVISION.
           DISPLAY N
           STOP RUN.
```

- 表では、`MOVE` で要素ごとに値を入れるか、集団項目に値を書いて再定義します。
