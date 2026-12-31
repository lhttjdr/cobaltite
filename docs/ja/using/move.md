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

## 複数の項目または集団のレベル 66

**GnuCOBOL 以外のすべての方言で、複数の項目または集団を改名するレベル 66 は、`MOVE` では集団項目です（`READ` と `RETURN` の `INTO`、`WRITE`、`REWRITE`、`RELEASE` の `FROM` も）。変換せずにバイトを移します。**（Micro Focus：HRLHLHPDF40L。Enterprise COBOL 6.4 Language Reference、PDF の 257 ページ。X3.23-1985、FIPS 21-2 の PDF の 271 ページ。）`run`、コンパイルしたプログラム、Java のどれでも同じです。

- 数や編集項目へ移すと、古い版ではその文字を数としたか、エラー 163 で止まりました。
- 数をそこへ移すと、古い版では数字が入りました。今はバイトが入ります。`COMP-3` のバイトや、最後の桁に符号の付いた数字です。-12345 の入った `PIC S9(5)` のレコードからの `READ F INTO K` は、古い版では `12345`、今は IBM で `1234u` になります。
- 数字のレコードへの `WRITE R FROM K` は、`K` が `"12  "` のとき古い版では止まりました。今はこの 4 文字を書きます。
- 集団を改名するレベル 66 は、`MOVE` に限らず、その集団のすべての属性を持ちます。[ほかに変わること](#集団を改名するレベル-66-がほかに集団として扱われる場所)は下にあります。
- 基本項目 1 つを改名するレベル 66 は、以前と同じくその項目と同じです。GnuCOBOL では何も変わりません。cobc 3.2 はレベル 66 を英数字項目とします（実測）。

数が必要なら、同じ記憶域を再定義する `PIC X` の項目を移します。次のプログラムは `[123  ]` と `[00123]` を表示します：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 r.
   05 b pic x(2) value "12".
   05 c pic x value "3".
66 a renames b thru c.
01 x redefines r pic x(3).
01 n pic 9(5).
procedure division.
move a to n
display "[" n "]"
move x to n
display "[" n "]"
goback.
```

### 集団を改名するレベル 66 がほかに集団として扱われる場所

**集団 `G` だけを改名するレベル 66 の `K` は、次の文で `G` と同じになります。古い版は基本項目として扱いました。** 複数の項目を改名するものは以前からそうでした。

| 文 | 古い版 | 現在 | すること |
| --- | --- | --- | --- |
| IBM：各国語項目 `N` との `IF K = N` | `K` の文字を変換した。`"ab  "` は `N"ab"` と等しかった | バイトを比較する。等しくない | `G` を再定義する `PIC X` の項目と比較する |
| Micro Focus：DBCS 類の項目 `D` との `IF K = D` | 拒否 | バイトを比較する | 何もしない |
| Micro Focus の `DBSPACE"MIXED"`：`IF K = SPACES`、または長さの違う項目と `K` の比較 | DBCS の空白で結果が決まるところで止まった | データ項目についてページが述べるとおりに比較する | 何もしない |
| Micro Focus：`K` とビットデータ項目との間の `MOVE` | 文字 `0` と `1` | バイト | `G` を再定義する `PIC X` の項目を移す |
| Micro Focus：`INITIALIZE … REPLACING BOOLEAN BY K` | 文字 `0` と `1` | 拒否（`UDT056`） | `G` を再定義する `PIC X` の項目を書く |
| Micro Focus：4 バイトより短い `K` での `EXIT PROGRAM GIVING K`、または呼ばれたプログラムの `GOBACK GIVING K` | `CALL` まで動き、その後の `RETURN-CODE` は不明だった | 実行前に拒否：`K after GIVING has to have the 4 bytes of the system area` | `PIC S9(9) COMP-5` の項目を使う |
| Micro Focus：`UCA041=unguaranteed` での `STOP RUN GIVING K` | 文字の表す数。`"0012"` は 12 | `COMP-5` としてのバイト。48 | `PIC S9(9) COMP-5` の項目を使う |

### renames-moves のない規則ファイル

**方言を継承しない規則ファイルで、このようなレベル 66 と文字とビットデータ項目以外の項目との間で `MOVE` するプログラム、`CHAIN USING` に渡すプログラム、または集団を改名するレベル 66 を[上の文](#集団を改名するレベル-66-がほかに集団として扱われる場所)で使うプログラムを扱うには、`renames-moves` が必要です。** 以前は動いたものも、実行前に拒否します。ほかのプログラムはこの規則がなくても動きます。メッセージに次の文があります。

```
there is no rule for run.renames-moves
```

- **対処：** 規則を加えるか、方言を継承します。`"alphanumeric"` は GnuCOBOL 用、`"group"` はほかのすべての方言用です：

```toml
[run]
renames-moves = "group"
```
