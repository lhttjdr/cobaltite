# JSON や XML で表の出現が少なすぎるとき

Micro Focus のプログラムが `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` で止まり、出現の数についてのメッセージが出るときに知っておくことです。

関連：[Micro Focus の JSON](../dialects/compatibility/execution.md#micro-focus-の-json) · [すべての文書](../README.md)

**これらの文が表を使うとき、`DEPENDING ON` の後の項目は `OCCURS` の下限から上限まででなければなりません。`JSON GENERATE` では、`SUPPRESS` で表を省くときも同じです。** 古い版の Cobaltite は、ここで 0 から上限までのどの数も受け付けました。マニュアルはこの範囲を求めています（HRLHLHPDF40F、一般規則 4b）。

## 影響を受けるプログラム

- 方言 `MF` だけで、`OCCURS 2 TO 5` のように下限が 2 以上の表だけです。
- これまで動いていたのは、表が集団項目の最後の項目であるプログラムと、指令 `ODOSLIDE` があって表の後にほかの項目があるプログラムです。`ODOSLIDE` がないとき、表の後に項目がある集団項目は、これまで出現の数にかかわらず拒否されていました。
- 上限を超える数では、これまでどおり実行が終わります。表が集団項目の末尾にあるとき、メッセージは集団項目の名前になります：`the number of occurrences in G is 6, and has to be from 2 to 5`。
- `1 TO` と `0 TO` は出現 0 も受け付けます。`JSON GENERATE` は Micro Focus のチュートリアルのとおり `[]` を書きます。

## 例

```cobol
       identification division.
       program-id. counts.
       data division.
       working-storage section.
       01 n       pic 9 value 1.
       01 g.
          05 t    pic x occurs 2 to 5 depending on n value "v".
       01 d       pic x(40).
       procedure division.
           json generate d from g
           display function trim(d)
           stop run.
```

| 版 | 結果 |
| --- | --- |
| 現在 | 実行が `the number of occurrences in G is 1, and has to be from 2 to 5`（`URR060`）で終わる |
| 古い版 | `{"g":{"t":["v"]}}` |

## 対処

項目が実際に取る最小の数を書きます：`occurs 1 to 5`。するとプログラムは `{"g":{"t":["v"]}}` を表示します。領域は常に上限の分があるので変わりません。

プログラムを変えずに、[ほかの文](occurs-count.md)と同じく `--unspecified URR060=unguaranteed` で実行することもできます。小さい数をそのまま使い、警告を出し、同じテキストを表示します。コンパイラーが同じ動作をすることは、どのマニュアルも保証していません。0 より小さい数と上限を超える数では、この設定でも実行が終わります。`XML GENERATE` では 0 でも終わります（`UXJ002`）。空の表に何を書くかをどのマニュアルも述べていないからです。

## 受け取り側が表の使われていない領域にあるとき

受け取り側、`COUNT` の項目、`JSON PARSE` のテキストが、`REDEFINES` によって、表が今持っていない出現の領域にあるときも、プログラムは止まります。`ODOSLIDE` のない `MF` で、レコードの中で表の後に項目が続く場合だけのことで、表の下限にはよりません。そのとき集団項目は常にすべての出現を持つので（HRLHLHPDF40F）、受け取り側は集団項目と重なり、文はそれを禁じています（c5hUvFM3~REdTprn24lLIg）。その項目が集団項目の中にあっても後にあっても同じです。レコードが表で終わるときだけ、集団項目は最後の出現で終わり、その後の領域は使えます。

```cobol
       identification division.
       program-id. unused.
       data division.
       working-storage section.
       01 n       pic 9 value 1.
       01 g.
          05 t    pic x(40) occurs 1 to 3 depending on n.
          05 k    pic x value "k".
       01 r redefines g.
          05      pic x(80).
          05 d    pic x(40).
       procedure division.
           move "v" to t(1)
           json generate d from g
           display function trim(d)
           stop run.
```

| 版 | 結果 |
| --- | --- |
| 現在 | 実行が `D overlaps another item of the same statement` で終わる |
| 古い版 | 実行前に拒否。`ODOSLIDE` なしで表の後ろに項目がある集団項目はすべて同じ |

対処：集団項目の外の項目、たとえば `01 d pic x(40).` を受け取り側にします。するとプログラムは `{"g":{"t":["v"],"k":"k"}}` を表示します。

次のプログラムでは、その項目が集団項目の後にあり、古い版はこれを実行していました：

```cobol
       identification division.
       program-id. behind.
       data division.
       working-storage section.
       01 n          pic 9 value 1.
       01 rec.
          03 g.
             05 t    pic x(40) occurs 1 to 3 depending on n.
          03 k       pic x value "k".
       01 r redefines rec.
          05         pic x(80).
          05 d       pic x(40).
       procedure division.
           move "v" to t(1)
           json generate d from g
           display function trim(d)
           stop run.
```

| 版 | 結果 |
| --- | --- |
| 現在 | 同じメッセージで実行が終わる |
| 古い版 | `{"g":{"t":["v"]}}` |

対処は同じで、プログラムは再び `{"g":{"t":["v"]}}` を表示します。
