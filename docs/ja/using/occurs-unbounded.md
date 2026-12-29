# 最大回数のない表：`OCCURS UNBOUNDED`

大きさが実行時に決まる表の使い方と、Cobaltite がそれを拒否したときに直すところ。

関連：[反復の回数](occurs-count.md) · [各方言で実行できるもの](../dialects/compatibility/execution.md) · [すべての文書](../README.md)

**`OCCURS UNBOUNDED` のある表は自分の記憶域を持ちません。`LINKAGE SECTION` に置き、記憶域は引数のもの、または `SET ADDRESS OF` が与えるものです。その記憶域を超えると実行が終わります。** `run`、`compile`、`java` の動作は同じです。

## 使える方言

| 方言 | 最初の版 | 根拠 |
| --- | --- | --- |
| `MF` | Visual COBOL と Enterprise Developer の 3.0 | HRLHLHPDF40F |
| `IBM` | Enterprise COBOL 5.1 | Enterprise COBOL 6.5 Language Reference、pp. 208–210 |
| `GC` とその各標準 | ここにあるすべての版 | cobc 3.2 で実測 |

- `MF` の 2.3 Update 2 まで、`ISO:1985`、そのほかの方言では拒否します：`which this dialect or release does not have`。

## 例

`MF`、`IBM`、`GC` で `amounts 123` と `total 06` を表示します：

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9(4) value 3.
       01 needed        pic 9(4).
       01 at-table      pointer.
       linkage section.
       01 amounts.
          03 amount     pic 9 occurs 1 to unbounded depending on used.
       procedure division.
           compute needed = used * length of amount(1).
           allocate needed characters returning at-table.
           set address of amounts to at-table.
           move 1 to amount(1).
           move 2 to amount(2).
           move 3 to amount(3).
           display "amounts " amounts.
           call "adds" using used amounts.
           goback.
       end program shows.
       identification division.
       program-id. adds.
       data division.
       working-storage section.
       01 i             pic 9(4).
       01 total         pic 99 value 0.
       linkage section.
       01 how-many      pic 9(4).
       01 numbers.
          03 one-number pic 9 occurs 1 to unbounded
                        depending on how-many.
       procedure division using how-many numbers.
           perform varying i from 1 by 1 until i > how-many
             add one-number(i) to total
           end-perform.
           display "total " total.
           goback.
       end program adds.
```

- `ALLOCATE` にはバイト数が必要です。反復の分と、レコードの中で表の前にあるものの分です。
- 記憶域に入るより大きい回数では実行が終わります。`DISPLAY` の前に `move 9 to used` を実行した場合：`AMOUNTS goes up to byte 9, but there are only 3 bytes from the address of its record on`。
- Java では、`STRING` のように必ずしもすべての作用対象を使わない文でも実行が終わりますが、メッセージは異なります。`WORKING-STORAGE SECTION` に `01 shown pic x` があるとき、`move 9 to used` の後の `string amount(9) delimited by size into shown` では `a record is used up to byte 9 of its storage, which has only 3 bytes` になります。対処は同じで、記憶域を十分に取るか、回数を直します。

## 拒否されるものと書き方

このときは何も実行しません。

| メッセージ | 書き方 |
| --- | --- |
| `has OCCURS UNBOUNDED, which only an item of the LINKAGE SECTION can have` | レコードを `LINKAGE SECTION` に移し、上のように記憶域を与える。または最大回数を書く：`occurs 1 to 1000 depending on used` |
| `cannot be passed BY CONTENT, as it has OCCURS UNBOUNDED` | `BY REFERENCE` で渡す |
| `cannot be in ALLOCATE, as it has OCCURS UNBOUNDED` | 上のように `ALLOCATE … CHARACTERS` と `SET ADDRESS OF` を使う |
| `has OCCURS UNBOUNDED and the number of its occurrences in it`（`MF`、`GC`） | `DEPENDING ON` の後の項目が中にある集団項目の全体を、文（`EXEC CICS` や `EXEC DLI` の `INTO` も）が変えている。先に回数を設定し、それから反復を一つずつ設定する。またはその項目をレコードの外で宣言する |
| `the index … of a table of more than 65535, with OLDINDEX` | `OLDINDEX` を外す。または最大回数を書く |

- `IBM` では、回数が中にある集団項目も全体を変えられます。長さは文が始まったときの回数で決まります（p. 210）。
- `MF` では長さを述べるページがないので、`URR069` の点です（[マニュアルが定めていない動作](../unspecified-behaviour.md)）。`--unspecified URR069=unguaranteed` は文の前の回数で長さを決め、警告を出します。
- まだできないもの：ほかの表の中のこのような表、この集団項目の `INITIALIZE` と `XML PARSE`。Java ではさらに、一つのレコードの中の二つのこのような表、この表の `SORT`、文字の関数の添字 `ALL`（`function max(e(all))`）、`SSRANGE"3"` のときに実行時の長さが 0 になり得る、集団項目や反復の部分参照（`l(1:cnt)`）、メソッドや `INVOKE` でのこのような集団項目。

## 以前の版の Cobaltite との違い

- `OCCURS UNBOUNDED` のあるプログラムは拒否していましたが、実行できるようになりました。
- 最大回数のある表とその他のパラメーターの終わりは以前と同じで、そのようなプログラムが止まることはありません。
- Java では、`OCCURS` のある `EXTERNAL` レコードの三つ目以降の反復のアドレスと、`EXTERNAL` レコードを短く記述したプログラムが渡したアドレスから、`run` と同じくレコード全体に届きます。前者は以前、`a record is used, but its address is not that of any storage` で実行が終わっていました。変更は要りません。
- この句が `LINKAGE SECTION` の外にあると、`cobaltite check` がエラーを報告します。
- 回数、長さ、位置に最大の値がないとき、`cobaltite layout` は `*` を表示し、グラフには `unbounded` が付きます（[グラフ](../ai/graph-export/README.md)）。
- `IBM` では、表の要素の `LENGTH OF` に添字は要りません。たとえば `length of amount * used` で、値は一つの反復の長さです（Enterprise COBOL 6.5 Language Reference、p. 23）。以前は拒否していました。
