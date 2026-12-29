# `OCCURS DEPENDING ON` のある表でプログラムが止まる場合

実行が `the number of occurrences in … is …, and has to be from … to …` で終わり、以前の版の Cobaltite ではそうならなかったときに知っておくこと。

関連：[マニュアルが定めていない動作](../unspecified-behaviour.md) · [このような集団項目の `INITIALIZE`](initialize-depending.md) · [規則ファイル](rule-files.md) · [すべての文書](../README.md)

**`DEPENDING ON` の後の項目の値は、`OCCURS` の最初の数から 2 番目の数までのどれかでなければなりません。それ以外の値では、集団項目または表を使うところで実行が終わります。回数が小さいプログラムは、一つの設定で以前のように実行できます：`--unspecified URR060=unguaranteed`。** 以前の版の Cobaltite は 2 番目の数を超えたときだけ止まり、下限を 0 と表示していました。

## 影響を受けるプログラム

| 方言 | `OCCURS 2 TO 5` で値が 0 か 1 | `OCCURS 1 TO 5` で値が 0 | 根拠 |
| --- | --- | --- | --- |
| `MF`、すべての版 | 実行が終わる | 使える：反復はない | HRLHLHPDF40F の一般規則 4b。`JSON PARSE` の例は `1 to 5` に 0 を設定する（abk1742952287635） |
| `IBM` | 実行が終わる | 実行が終わる | Enterprise COBOL 6.4 Language Reference、p. 205 |
| `ISO:1985` | 実行が終わる | 実行が終わる | X3.23-1985、VI-27 |
| `RM` | 実行が終わる | 実行が終わる | RM/COBOL 12 Language Reference、p. 121 |
| `GC` と GnuCOBOL のほかの標準 | 使える | 使える | cobc 3.2、`-debug` なしで実測 |

- 値を見るのは、文が集団項目の長さを必要とするとき、または表を全体として使うときです：`MOVE`、`DISPLAY`、比較、それを送り出す `STRING` と `UNSTRING`、`INSPECT`、`FUNCTION LENGTH`、`INITIALIZE`、`CALL BY CONTENT`、`FROM` のない `WRITE`、`REWRITE`、`RELEASE`、`SEARCH`、表の `SORT`、添字 `ALL`。
- `JSON GENERATE`、`JSON PARSE`、`XML GENERATE`、`XML PARSE` は、その集団項目の長さを同じように調べます。`MF` では、初めの 3 つの文は使うどの表も調べ、集団項目の終わりにない表も調べます（[JSON と XML](json-tables.md)）。
- 次のものは、その前に正しい回数を必要としません：
  - 集団項目の `CALL BY REFERENCE`。呼ばれるプログラムは記憶域の全体を受け取り、回数を設定できます（HRLHLHPDF804、Enterprise COBOL 6.4 Language Reference、p. 206）。`IBM` では、レコードの中で集団項目の後に何もない場合だけです。`MF` では、`ODOSLIDE` を指定して集団項目の後に項目がある場合も同じです。ただし `ODOSLIDE` では、表の後ろにある引数そのものには正しい回数が必要です。その位置が回数で決まるからです。
  - 集団項目の `ADDRESS OF`。
  - `DEPENDING ON` の後の項目が中にある集団項目を変える文。最大の長さを使うからです：`MOVE`、`ACCEPT`、`READ INTO`、`RETURN INTO`、`STRING INTO`、`UNSTRING INTO`、そして先にレコードへ転記する `FROM` 付きの `WRITE`、`REWRITE`、`RELEASE`。
- `FROM` 付きの `WRITE`、`REWRITE`、`RELEASE` は、`FROM` の後のものをすべて書くようになりました。以前の版は、文の前にレコードが持っていた回数で、何も知らせずに切り捨てていました。例外は、標準 `ibm` と `mvs` の `GC`（`--rules GC,GC+IBM` と `--rules GC,GC+MVS`）、および `ODOSLIDE` 付きの `GC` です。これらは cobc 3.2 と同じく（実測）、今もその回数の分だけを転記し、レコードの残りは前の内容のままです。
- `amount(1)` のような一つの反復は、回数と照合しません。プログラムが回数を増やす前に値を入れられるようにするためです。これは既知の制限です。IBM では、そこでも回数が範囲内でなければなりません（Enterprise COBOL 6.4 Language Reference、p. 206）。
- 値が 2 番目の数を超えていると、`SEARCH` は直ちに実行を終えます。以前は先に反復を見つけることがありました。
- Micro Focus の指令でこれを変えるものはありません。`NOBOUND`、`BOUNDOPT`、`NOSSRANGE`、`ODOSLIDE` は、添字、部分参照、表の後ろにあるもののためのものです。

## 例

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 amounts.
          03 amount     pic 9 occurs 2 to 5 depending on used.
       procedure division.
           move "12345" to amounts.
           move 1 to used.
           display "amounts " amounts.
           goback.
```

| 方言 | 以前の版の Cobaltite | 現在 |
| --- | --- | --- |
| `MF`、`IBM`、`ISO:1985` | `amounts 1` | 実行が終わる：`the number of occurrences in AMOUNTS is 1, and has to be from 2 to 5` |
| `GC` | `amounts 1` | `amounts 1` |

`occurs 1 to 5` と `move 0 to used` の場合：

| 方言 | 以前の版の Cobaltite | 現在 |
| --- | --- | --- |
| `MF` | `amounts` と空白一つ | 同じ |
| `IBM`、`ISO:1985` | `amounts` と空白一つ | 実行が終わる：`the number of occurrences in AMOUNTS is 0, and has to be from 1 to 5` |

呼ばれるプログラムは回数を設定できるので、次のプログラムはどの方言でも動き、`amounts 123` を表示します：

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 0.
       01 amounts.
          03 amount     pic 9 occurs 2 to 5 depending on used.
       procedure division.
           call "fills" using used amounts.
           display "amounts " amounts.
           goback.
       end program shows.
       identification division.
       program-id. fills.
       data division.
       linkage section.
       01 how-many      pic 9.
       01 all-amounts   pic x(5).
       procedure division using how-many all-amounts.
           move 3 to how-many.
           move "12345" to all-amounts.
           goback.
       end program fills.
```

`FROM` で回数を受け取るレコードも同じです。ファイルのレコードが `01 line-out.`、`03 used pic 9.`、`03 amount pic 9 occurs 2 to 5 depending on used.` であれば、`used` がそれまで何であっても、`write line-out from "3123"` は `3123` を書きます。

## Micro Focus：後に何かが続く集団項目

**既定の `NOODOSLIDE` では、レコードの中で表の後に項目が続くと、その表を持つどの集団項目も常にすべての反復を持ちます。表で終わる集団項目も同じです。** HRLHLHPDF40F は「その表を含むすべての集団項目」と述べています。以前の版の Cobaltite は、この例の集団項目に回数どおりの長さを与えていました：

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 all-items.
          03 amounts.
             05 amount  pic 9 occurs 1 to 5 depending on used.
          03 last-one   pic x value "Z".
       procedure division.
           move "12345" to amounts.
           move 2 to used.
           display "amounts " amounts.
           goback.
```

| 方言 | 以前の版の Cobaltite | 現在 |
| --- | --- | --- |
| `MF` | `amounts 12` | `amounts 12345` |
| `$SET ODOSLIDE` のある `MF`、および `IBM` | `amounts 12` | 同じ |

- 影響を受けるもの：このような集団項目を全体として使う `MF` のプログラム。`MOVE`、`DISPLAY`、比較、`LENGTH OF` などです。この項目への `MOVE` は、すべての反復を埋めるようになります。
- 影響を受けないもの：表で終わるレコード、`amount(1)` のような一つの反復、別の項目が再定義しているだけの集団項目。
- 回数までの反復だけを使うには、その文字を書きます：`display amounts(1:used)`。
- 別の可変長の表の中にある可変長の表には `ODOSLIDE` が要ります（GUID-C0AA0079-7BA3-4751-8DDB-5B2578DA5EB6）。それがないと、外側の表の一つの反復は拒否されるようになります：`an OCCURS DEPENDING ON is in another one, which needs ODOSLIDE`。指令を設定してください。

## 表の要素である回数

**`IBM`、`RM`、`GC` では、`DEPENDING ON` の後の名前に添字を付けられません。このようなプログラムは実行前に拒否します。** 以前の版の Cobaltite は実行していました。

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9.
       01 counts.
          03 how-many   pic 9 occurs 2.
       01 amounts.
          03 amount     pic 9 occurs 1 to 5 depending on how-many(2).
       procedure division.
           move 3 to how-many(2).
           move how-many(2) to used.
           move "12345" to amounts.
           display "amounts " amounts.
           goback.
```

| 方言 | 以前の版の Cobaltite | 現在 | 根拠 |
| --- | --- | --- | --- |
| `IBM`、`RM`、`GC` | `amounts 123` | 拒否する：`HOW-MANY(2) cannot have a number of occurrences, as it is an element of a table` | Enterprise COBOL 6.4 Language Reference、PDF 233 ページ；RM/COBOL 12 Language Reference、メッセージ 0438；cobc 3.2：構文エラー |
| `MF` | `amounts 123` | 同じ | HRLHLHPDF40F |

- `$SET ODOSLIDE` のある `MF` は、`how-many` のある表の要素の長さが異なる場合、つまりその表の中に `DEPENDING ON` のある表がある場合だけ拒否します：`HOW-MANY(2) cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON`。回数の位置は固定でなければなりません（HRLHLHPDF40F）。
- 対処：表の外の項目を使って `depending on used` と書き、例のように、表を使う前に回数をそこへ転記します。こうすると、`cobaltite run` はこれらのどの方言でも実行できます。

## 対処

- プログラムをそのまま実行するには、`URR060` の点を受け入れます。回数をそのまま使い、警告を出します。コンパイラーが同じ動作をすることは、どのマニュアルも保証していません。一つの設定で、Micro Focus、IBM、COBOL 85 のすべてのプログラムに効きます：

```sh
cobaltite run --dialect IBM --unspecified URR060=unguaranteed shows.cbl
```

プロジェクトでは `cobaltite.toml` に書きます：

```toml
[unspecified]
rules = { URR060 = "unguaranteed" }
```

- プログラムが実際に使う最小の回数を `OCCURS` に書きます。たとえば `occurs 0 to 5 depending on used` です。表の大きさは変わらず、ここにあるどの方言も 0 を受け付けます。
- または、回数が小さすぎる間は集団項目を使わないようにします：`if used >= 2`。
- 0 より小さい回数と `OCCURS` の 2 番目の数より大きい回数では、この設定でも実行が終わります。反復がないときの `ALL` も同じです。
- `RM` ではこの設定は効きません。マニュアルがエラー（102）を定めているからです。そこでは、`--rules` か `cobaltite.toml` の `rules` で指定する規則ファイルで以前の結果になります。ほかの方言でも使え、警告は出ません：`extends` の後に `MF`、`IBM`、`ISO1985` のどれかを書きます。

`occurs.toml`：

```toml
format = 1
name = "OCCURS DEPENDING ON as before"
extends = ["RM"]

[run]
occurs-count = "up-to-maximum"
```
