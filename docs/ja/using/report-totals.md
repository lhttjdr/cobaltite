# レポート名を書いた `GENERATE`

レポートの合計が古い版の Cobaltite と違う場合や、プログラムが `GENERATE` で `the report SALES-LIST has more than one DETAIL, and then GENERATE has to name one of them and not the report` と拒否される場合に読んでください。二つのレポートに同じ名前の集団がある場合は、[下の節](#二つのレポートに同じ名前がある場合)を見てください。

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

## 二つのレポートに同じ名前がある場合

**二つのレポートに同じ名前の集団や合計があるときは、`OF` か `IN` の後にレポート名を書いて、どちらのレポートのものかを示します。** `GENERATE`、`UPON` の後、`USE BEFORE REPORTING` に書けるほか、`SUM` のある項目には、それを使うどの場所でも書けます。文では、書かないと `SALE is ambiguous: it has 2 definitions` と拒否されます。レポートの中では、`UPON sale`、`SUM sold`、`SOURCE sold` は自分のレポートのものを指します。ただし `GC` はここでも `UPON sale` と `SUM sold` を拒否し、`SUM` のある項目の `SOURCE` は常に拒否します。cobc 3.2 では最後に印刷した値が入っているためです。`IBM` は `SOURCE sold` を拒否します。マニュアルが自分のレポートを指すと述べているのは `SUM` と `UPON` だけだからです。

```cobol
       identification division.
       program-id. regions.
       environment division.
       input-output section.
       file-control.
           select north-file assign to "north.txt"
               organization line sequential.
           select south-file assign to "south.txt"
               organization line sequential.
       data division.
       file section.
       fd north-file report is north-list.
       fd south-file report is south-list.
       working-storage section.
       01 amount       pic 9(4) value 100.
       01 shown        pic zzz9.
       report section.
       rd north-list control is final.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 total type control footing final line plus 1.
          03 column 1  pic x(6) value "total".
          03 sold column 8 pic zzz9
             sum amount upon sale of north-list.
       rd south-list control is final.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 total type control footing final line plus 1.
          03 column 1  pic x(6) value "total".
          03 sold column 8 pic zzz9
             sum amount upon sale of south-list.
       procedure division.
       declaratives.
       last-line section.
           use before reporting total of south-list.
       show-it.
           move sold of south-list to shown
           display "south:" shown.
       end declaratives.
       main section.
       start-it.
           open output north-file south-file
           initiate north-list south-list
           generate sale of north-list
           move 250 to amount
           generate sale of south-list
           generate sale of south-list
           terminate north-list south-list
           close north-file south-file
           goback.
```

`south: 500` と表示します。`north.txt` には 100 の売上と合計 100、`south.txt` には 250 の売上二つと合計 500 が入ります。

| 名前 | `MF`、`ISO:1985` | `IBM` | `GC` |
| --- | --- | --- | --- |
| 集団：`sale of north-list` | レポート名 | レポート名 | 修飾できない。cobc 3.2 と同じく `is not defined` |
| `SUM` のある項目：`sold of south-list` | その集団、集団の中の名前のある行、レポート名。内側から外側の順に続けて書いてもよい：`sold of total of south-list` | レポート名だけ | その集団を、`SUM` 句で。文では、cobc 3.2 では最後に印刷した値が入っているので拒否する |
| 出典 | HRLHLHRWRI17、HRLHLHRWRI10、HRLHLHRWRI1C、HRLHLHRWRI0Q。X3.23-1985、XIII-22、52、66 | SC26-4301-03、51、168、213、312 ページ | 実測 |

`GC` では、集団に別々の名前を付けてください。

**影響を受けるプログラム：** 古い版は修飾した名前を拒否していました。次のプログラムは以前は動き、今は拒否されます：

| プログラムにあるもの | 古い版の Cobaltite | 現在 | 書き方 |
| --- | --- | --- | --- |
| `MF`、`ISO:1985`、`GC`：`MOVE sold OF total` で、WORKING-STORAGE の集団 `total` に項目 `sold` があり、レポートの集団 `total` にも `SUM` のある項目 `sold` がある場合 | WORKING-STORAGE の項目を使う | `SOLD OF TOTAL is ambiguous: it has 2 definitions`（HRLHLHCLANU045F001） | `SUM` のある項目に別の名前を付ける |
| `MF`、`ISO:1985`：`SUM` のある項目 `sold` が別のレポートにだけある場合の `SOURCE sold` | 別のレポートの合計を印刷する | `SOLD is an item with SUM of another report, which SOURCE cannot name`（HRLHLHRWRI0Z。X3.23-1985、XIII-51） | その行を印刷する前に `move sold to carried` とし、`source carried` と書く |
| `MF`、`ISO:1985`：別のレポートの `SUM` のある項目を書いた `CONTROL IS sold` | 動く | `SOLD is an item with SUM, which cannot be a control`（HRLHLHRWRI0N。X3.23-1985、XIII-15） | 同じようにして `control is carried` と書く |

`IBM` では三つとも以前と同じように動きます（SC26-4301-03、158 と 312 ページ）。Java は `IBM` の三つ目を拒否します。それぞれの `GENERATE` の前に `move sold to carried` とし、`control is carried` と書いてください。

### 別のレポートが印刷するものの合計

**`IBM` と `GC` で未対応のもの：** 別のレポートを指す `SUM` と `UPON`。たとえば `south-list` の中の `sum sold of north-list` や `upon sale of north-list` です。`IBM` には両方あります（SC26-4301-03、175 と 282 ページ）。cobc 3.2 はレポート名のない形を受け付けますが、項目が最後に印刷されたときの値を加え、`UPON` を無視します。プログラムは実行の前に拒否されます。`MF` と `ISO:1985` では、このような合計はプログラムの誤りです。

代わりに WORKING-STORAGE の項目を二つ使います。ここでは `carried` と `all-sold` で、どちらも `pic 9(4) value 0` です。`south-list` の合計には `source all-sold` と書きます：

```cobol
       procedure division.
       declaratives.
       add-north section.
           use before reporting total of north-list.
       add-it.
           add sold of north-list to carried.
       south-total section.
           use before reporting total of south-list.
       take-it.
           move carried to all-sold
           move 0 to carried.
       end declaratives.
```

- 二つ目の節は、どの合計も 0 から始めるためのものです。`SUM` は印刷の後に自動でそうします（169 ページ）。これがないと、`south-list` の二つ目の集団に一つ目の金額も入ります。
- `upon sale of north-list` の代わりにするときは、一つ目の節を除き、それぞれの `generate sale of north-list` の後に `add amount to carried` と書きます。`GC` は文の中の `sold` を拒否するので、この形だけが使えます。集団の名前は別々にします。
- `IBM` で、同じレポートの `SUM` のない項目を `sum` に書いた場合：代わりにその `source` を書き、`upon` で DETAIL を示します（167 ページ）。
