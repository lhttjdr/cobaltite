# 複数の項目への MOVE が別の値になるとき（GnuCOBOL）

この文書は英語版 [`docs/using/move.md`](../../using/move.md) の翻訳です。正式なのは英語版です。

GnuCOBOL の方言のプログラムを `run` で、またはコンパイルして実行した結果が、古い版の Cobaltite と違うときに知っておくことです。

関連：[意味の規則](../execution/semantic-rules.md) · [Java への翻訳](../translation/java.md) · [文書の目次](../README.md#文書の目次)

**複数の項目への MOVE は、cobc 3.2 と同じように、受け取り側の項目ごとに送り出し側の項目を読み直します。** 次のすべてが成り立つとき、項目の値が以前と変わります。

- `MOVE` に受け取り側の項目が 2 つ以上ある。
- 送り出し側の項目に添字も部分参照もない。
- 前にある受け取り側の項目が、`REDEFINES`、同じ集団、またはポインターによって、送り出し側の項目と記憶域の一部を共有する。または、送り出し側の項目が `OCCURS DEPENDING ON` で長さの決まる集団で、前にある受け取り側の項目が `DEPENDING ON` の後の項目である。

| 方法 | 古い版 | 現在 |
| --- | --- | --- |
| `run`、コンパイルしたプログラム | すべての項目が文の前の値 | 項目に値が入る時点でそこにあるもの |
| Java のプログラム | 現在と同じ。ただし、送り出し側の項目の長さを `OCCURS DEPENDING ON` が決めるときは、文の前の値 | 項目に値が入る時点でそこにあるもの |

ほかの方言では、これまでどおり送り出し側の項目を 1 回だけ読みます。添字か部分参照のある項目は、GnuCOBOL でも同じです。

## 例

次のプログラムは `ababcdef/ababcdef` を表示します。`b` への転記が `x` を変え、`y` は新しい値を受け取ります。古い版は `abcdefgh/ababcdef` を表示しました。

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 x pic x(8) value 'abcdefgh'.
01 r redefines x.
 05 filler pic xx.
 05 b pic x(6).
01 y pic x(8).
procedure division.
move x to b y. display y '/' x. stop run.
```

`OCCURS DEPENDING ON` のある集団は、長さも決め直します。次のプログラムは `3bc   /3bc   /3` と `5bcde /5bcde /5` を表示します。古い版は `3bcdef/3bcdef/3` と `5b    /5b    /5` を表示しました。2 行目では `x` が長くなり、その記憶域にあった内容を再び含みます。

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 n pic 9 value 6.
01 x.
 05 e pic x occurs 1 to 6 depending on n.
01 y pic x(6).
01 w pic x(6).
procedure division.
move '3bcdef' to x. move x to n y w. display y '/' w '/' n.
move 2 to n. move '5b' to x. move x to n y w. display y '/' w '/' n. stop run.
```

前にある項目が反復回数を表の最大値より大きくすると、そのような回数で集団を使うほかの場所と同じように、そこで実行が止まります。古い版は文の前の長さのまま続行しました。

**すること：** すべての項目に最初の値を入れたいときは、先に別の項目へ移してください。次のプログラムは `abcdefgh/ababcdef` を表示します。

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 x pic x(8) value 'abcdefgh'.
01 r redefines x.
 05 filler pic xx.
 05 b pic x(6).
01 y pic x(8).
01 keep pic x(8).
procedure division.
move x to keep. move keep to b y. display y '/' x. stop run.
```
