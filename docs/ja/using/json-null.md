# JSON の null

Micro Focus と IBM の `JSON GENERATE` と `JSON PARSE` が `null` をどう扱うか、また `INDICATING`、`IGNORING`、`CONVERTING ... NULL` をすでに使っている IBM のプログラムで何が変わるかを説明します。

関連：[XML と JSON](../dialects/compatibility/execution.md#xml-と-json) · [マニュアルが定めない動作](../unspecified-behaviour.md) · [すべての文書](../README.md)

**Micro Focus では、これらの句が Visual COBOL 11.0 のとおりに動くようになりました。** これまではどれも拒否していました（c5hUvFM3~REdTprn24lLIg、rO5PKRtYxXpyRfrc_2cbqw）。添字 `ALL` も使えます：`JSON GENERATE d FROM b1(ALL) NAME b1 OMITTED`（ap9ZLBEBQgJvQ8RYDXbucA）。

**IBM では、`INDICATING` のある項目が null だった後に `JSON-STATUS` を読むプログラムが、読むところで止まるようになりました。** 古い版は 0 を返しましたが、この値を述べるページはありません。

## 例

```cobol
       identification division.
       program-id. jsonnull.
       data division.
       working-storage section.
       01 g.
          05 a       pic x(3) value "old".
          05 a-null  pic x.
       01 d          pic x(40).
       procedure division.
           move '{"g":{"a":null}}' to d
           json parse d into g
             indicating a is json null using "Y" and "N" in a-null
           end-json
           if json-status = 0 display "all there" end-if
           display a a-null
           stop run.
```

| 版と設定 | 結果 |
| --- | --- |
| 現在、`MF` と `IBM` | 実行が `if` で終わり、メッセージは `not supported: JSON-STATUS after a JSON PARSE with a null for an item which has INDICATING`、コードは Micro Focus では `UXJ032`、IBM では `UXJ033` です |
| `--unspecified UXJ=unguaranteed` | `JSON-STATUS` は 32 になり、プログラムは `oldY` を表示します |
| 古い版、`IBM` | `all there`、続いて `oldY` |

直し方：標識の項目を調べます。`if a-null = "N" display "all there" end-if` と書くと、プログラムは `oldY` を表示します。`JSON-STATUS` を読まないプログラムはこれまでどおり動きます。内側のプログラムが読むときは、実行は `JSON PARSE` で終わります。

## 影響を受けるプログラム

これまで動いていて、今は止まるか結果が変わる IBM のプログラムです。2 列目には、同じ場所の Micro Focus のコードも示します。

| プログラム | コード | 古い版 | 現在の結果と直し方 |
| --- | --- | --- | --- |
| 標識の付いた null の後に `JSON-STATUS` を読む | `UXJ033`、`UXJ032` | 0 | 実行がそこで終わります。標識の項目を調べるか、32（表の中では 64）を受け入れます |
| 配列が表より短く、表かその中の項目に `INDICATING` がある | `UXJ035`、`UXJ034` | 残りの出現の標識はそのまま | 実行がその文で終わります。`unguaranteed` は「null ではない」の値を入れます |
| テキストに標識の項目の名前がある | `UXJ042`、`UXJ041` | `JSON-STATUS` は 2 | 実行がその文で終わります。`unguaranteed` ではこれまでと同じです |
| 標識の項目に `NAME` か `SUPPRESS` を書く | `UXJ040`、`UXJ039` | 効果なし | 実行前に拒否します。その句を取り除くか、効果がないことを受け入れます |
| `JSON PARSE` で、一つの標識を二つの項目に使う、`INDICATING` のある項目に `SUPPRESS` を書く、または一つの項目に定数を二つ書く | `UXJ037`、`UXJ036` | どれか一つの句だけが有効 | どのレベルでも実行前に拒否します。項目ごとに句を一つだけ書きます |
| `JSON PARSE` で、英字項目に `CONVERTING ... NULL USING ZERO` を書く | なし | ゼロが入る | `MOVE` が許さないので、実行前に拒否します |
| 条件名に部分参照を付ける（`n-null(1:1)` など）。`BOOLEAN` の `USING` の後も同じで、`BOOLEAN` を使う Micro Focus のプログラムも対象です | なし | 無視していました | 実行前に拒否します。部分参照を取り除きます |
| 一つの項目に、矛盾しない句が二つある（標識が二つなど） | なし | 二つ目が失われる | 両方が有効です |

次の場合は、これまで拒否していましたが、今は動きます：`INDICATING` のある項目の名前がテキストにない `JSON PARSE`（標識には「null ではない」の値が入ります）と、集団項目の外にある標識。

点を受け入れるには、`--unspecified UXJ033=unguaranteed` と書くか、`cobaltite.toml` の `[unspecified]` にコードを書きます。受け入れた点ごとに警告が出ます。

## SUPPRESS が集団項目に何も残さないとき（Micro Focus）

**`SUPPRESS` が `FROM` の集団項目の中をすべて除くと、`JSON GENERATE` はその集団項目に `{}` を書き、3.0 では `null` を書きます**（Visual COBOL と Enterprise Developer 3.0、4.0 の GUID-EA039140、Visual COBOL 12.0 の bo4qNheOXKz7ZQdSPlaI1g）。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 A PIC X(3) VALUE SPACES.
   05 H.
      10 B PIC 9 VALUE 0.
01 T PIC X(60).
01 N PIC 99.
PROCEDURE DIVISION.
JSON GENERATE T FROM G COUNT IN N SUPPRESS A B
DISPLAY T(1:N) " " N
STOP RUN.
END PROGRAM M.
```

| 方言 | プログラムの表示 |
| --- | --- |
| `MF`、および `MF:VC-4.0` 以降 | `{"G":{}} 08` |
| `MF:VC-3.0` | `{"G":null} 10` |
| Cobaltite の古い版、`MF` | 実行がその文で終わり、メッセージは `not supported: SUPPRESS which leaves nothing of G` でした |

- `WHEN` のある `SUPPRESS` も、文の実行時にすべての条件が真なら同じです。
- `G` の中で何も残らない集団項目 `H` は、3.0 でも省きます。
- 受け取り項目には、`SUPPRESS` の前のテキストが入る大きさが必要です。これはどの `SUPPRESS` でも同じです。
- 組み込みの規則では、これまで動いていたプログラムの結果は変わりません。IBM と GnuCOBOL が書くものも同じです。[この規則のない規則ファイル](#json-all-suppressed-のない規則ファイル)だけが、一部のプログラムを止めます。

### json-all-suppressed のない規則ファイル

**方言を継承しない規則ファイルで、`SUPPRESS` のある `JSON GENERATE` を扱うには、`json-all-suppressed` が必要です。** このようなプログラムは、`SUPPRESS` が何かを残すときも含めて以前は動きましたが、今は実行前に拒否します。`SUPPRESS` がなければ動きます。メッセージに次の文があります。

```
there is no rule for run.json-all-suppressed
```

- **直し方：** 規則を加えるか、方言を継承します。`"null"` は Visual COBOL と Enterprise Developer 3.0 のもの、`"empty-object"` はそのほかすべてのものです。

```toml
[run]
json-all-suppressed = "empty-object"
```
