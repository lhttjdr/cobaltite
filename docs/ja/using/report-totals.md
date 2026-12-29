# レポート名を書いた `GENERATE`

レポートの合計が古い版の Cobaltite と違う場合や、プログラムが `GENERATE` で `the report SALES-LIST has more than one DETAIL, and then GENERATE has to name one of them and not the report` と拒否される場合に読んでください。

関連：[レポート機能のうち動くもの](../dialects/compatibility/execution.md) · [すべての文書](../README.md)

**レポート名を書いた `GENERATE` は DETAIL を印刷しませんが、それ以外のことはすべて行うようになりました。`SUM … UPON` は加算され、その DETAIL の `USE BEFORE REPORTING` も実行されます。** 古い版はどちらもメッセージなしに省いていたので、このような合計は小さすぎ、多くは 0 でした。

**DETAIL が二つ以上あるレポートでは、そのうちの一つの名前を書く必要があります。** そうでないプログラムを、`MF` と `ISO:1985` は実行の前に拒否します。`IBM` と `GC` では動きます。

## 影響を受けるプログラム

| プログラムにあるもの | 古い版の Cobaltite | 現在 | 出典 |
| --- | --- | --- | --- |
| レポートの `GENERATE` と、ただ一つの DETAIL への `SUM … UPON` | 加算しない | 加算する | HRLHLHRWRI11、一般規則 11。X3.23-1985、XIII-58 |
| レポートの `GENERATE` と、ただ一つの DETAIL の `USE BEFORE REPORTING` | 手続きを実行しない | 合計に加算した後で実行する | 同上 |
| `MF`、`ISO:1985`：レポートの `GENERATE` と、二つ以上の DETAIL | 動く。`UPON` のない `SUM` は加算し、`SUM … UPON` は加算しない | 合計が正しかったプログラムも含めて拒否する | HRLHLHRWRI11、構文規則。X3.23-1985、XIII-56 |
| `IBM`：同じ場合 | 同じ | 動く。DETAIL ごとに `GENERATE` があるのと同じように加算し、複数の DETAIL の `SOURCE` である項目は、その DETAIL ごとに一度ずつ加算する。DETAIL の一つに `USE BEFORE REPORTING` があれば、実行するかどうかを述べるマニュアルがないので拒否する | COBOL Report Writer Precompiler、SC26-4301-03、214 ページ |
| `GC`：同じ場合 | 同じ | 動く。`UPON` があっても、どの項目も一度加算する | cobc 3.2、実測 |
| `IBM`：DETAIL が二つ以上あり、`UPON` のない `SUM` の項目がその一部だけの `SOURCE` である場合 | どの DETAIL の `GENERATE` でも加算する | それを `SOURCE` に持つ DETAIL の `GENERATE` だけが加算する | COBOL Report Writer Precompiler、SC26-4301-03、183 ページ |
| 同じ DETAIL を二度書いた `UPON` | 一度加算する | 二度加算する。`GC` は cobc 3.2 と同じく、`UPON` の後の二つ以上の名前を拒否する | HRLHLHRWRI10。X3.23-1985、XIII-54 |

影響を受けないもの：DETAIL の名前を書いた `GENERATE`（最後の二行の場合を除く）と、DETAIL が一つ以下のレポートにある `UPON` のない `SUM`。

## 例

```cobol
       identification division.
       program-id. sales.
       environment division.
       input-output section.
       file-control.
           select list-file assign to "sales.txt"
               organization line sequential.
       data division.
       file section.
       fd list-file report is sales-list.
       working-storage section.
       01 branch       pic 9 value 1.
       01 amount       pic 9(4) value 100.
       report section.
       rd sales-list control is branch.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 type control footing branch line plus 1.
          03 column 1  pic x(6) value "total".
          03 column 8  pic zzz9 sum amount upon sale.
       procedure division.
           open output list-file.
           initiate sales-list.
           generate sales-list.
           move 250 to amount.
           generate sales-list.
           terminate sales-list.
           close list-file.
           goback.
```

`sales.txt` には合計だけがあります：

| 古い版の Cobaltite | 現在 |
| --- | --- |
| `total     0` | `total   350` |

`IBM` では、例に `amount` を持たない二つ目の DETAIL `other` を加え、`upon sale` を除き、一つ目の `generate` を `generate sale`、二つ目を `generate other` にすると、合計は以前の `total   350` から `total   100` に変わります。`upon sale other` と書けば、また `total   350` になります。

## 対処

- **合計が変わった場合**：プログラムの変更は要りません。新しい合計がマニュアルのとおりの値です。古い版がこのようなプログラムで印刷したレポートは作り直してください。
- **`IBM` が一部の DETAIL でだけ加算する項目を、すべてで加算したい場合**：`UPON` の後にすべての DETAIL の名前を書きます。
- **プログラムが拒否される場合**：レポート名の代わりに DETAIL の名前を書きます。その行を印刷したくないときは、印刷を抑止します。例では、`generate sales-list` を `generate sale` に替え、手続き部の初めを次のように書くと、同じファイルになります：

```cobol
       procedure division.
       declaratives.
       hide section.
           use before reporting sale.
       hide-it.
           suppress printing.
       end declaratives.
       main section.
       start-it.
           open output list-file.
```
