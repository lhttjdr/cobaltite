# `WRITE FROM` が止まる、または結果が変わる場合

`WRITE ... FROM`、`REWRITE ... FROM`、`RELEASE ... FROM` のあるプログラムが拒否される、止まる、または Cobaltite の古い版と違う数を書くときに知っておくことです：[影響を受けるプログラム](#影響を受けるプログラム)と、[数でない文字](#数でない文字)、[英字と数](#英字と数)、[`TRUNC"ACU"`](#truncacu) への対処。

関連：[`READ INTO`](read-into.md) · [`MOVE` にできること](move.md) · [すべての文書](../README.md)

**`FROM` は、項目や定数をレコードに `MOVE` し、その後で `FROM` のない文を実行することです。** `MOVE` が拒否するものは拒否され、`MOVE` に効く指令は `FROM` にも効きます。古い版はこの規則の一部を抜かしていました。根拠：Enterprise COBOL 6.5 の WRITE、REWRITE、RELEASE（443、445、487 ページ）、Micro Focus の HRLHLHPDFC0E、HRLHLHPDFB05、HRLHLHPDFB03、X3.23-1985 の VII-48、VII-53、XI-13。GnuCOBOL も同じです（cobc 3.2）。

## 影響を受けるプログラム

`FROM` は三つの文のすべてを指します。

| 影響を受けるもの | 古い版 | 今 | 対処 |
| --- | --- | --- | --- |
| `HOST-NUMMOVE` を付けた `MF`：`USAGE DISPLAY` の数字項目で、文字が数でないもの | その文字を書くか、エラー 163。開いていないファイルは状態 48 | 何も書かないうちに実行が止まる。ファイルが開いていなくても同じ | [下](#数でない文字) |
| `IBM`、`MF`、`GC`：`PIC A` の項目を数のレコードへ | 数字なら動き、英字なら止まった | 実行前に拒否 | 項目を `PIC X` に、[下](#英字と数) |
| `IBM`、`MF`、`GC`：整数、編集された数、数字定数、`ZERO` を `PIC A` のレコードへ。`ISO:1985` では定数と `ZERO` | 文字を書いた | 実行前に拒否 | レコードを `PIC X` に、[下](#英字と数) |
| `IBM`、`MF`：指標データ項目か指標名、または `USAGE INDEX` のレコード | 値を書いた | 実行前に拒否 | `SET` で整数の項目に指標を入れ、そこから書く |
| `MF`：オブジェクト参照 | アドレスを書いた。Java はコンパイルできないクラスを作った | 実行前に拒否 | オブジェクトにはファイルに書く文字がない。メソッドが返すものを書く |
| `TRUNC"ACU"` を付けた `MF`：`COMP-5` のレコードの PICTURE より桁の多い数 | すべて書いた。レコードのバイトに必ず入る桁数より多い数（たとえば `S9(9)` から `S9(5)`）は `java` が拒否した | PICTURE の桁だけ。Java も同じ | [下](#truncacu) |
| `IBM`、`MF`：数を返す関数、たとえば `FUNCTION MAX(3 2.5)` | 未対応として拒否 | ページを示して拒否 | 数字項目に移し、そこから書く |
| `ISO:1985`：同じ関数 | 未対応として拒否 | ページを示さずに拒否 | 数字項目に移し、そこから書く |
| `GC`：同じ関数 | 拒否 | cobc 3.2 と同じく動く | 何もしない |
| `DBCS(3)` を付けた `MF`：`G"..."` と `N"..."`。`run` では `USAGE BIT` の項目も | 拒否 | 動く | 何もしない |

- Micro Focus の `NOIOCONV` では、項目からの `WRITE FROM` は集団項目の転記です。`MOVE` が許すかどうかも `HOST-NUMMOVE` も調べませんが、この頁の規則で拒否が残るのはオブジェクト参照だけです。レコードと記憶域を共有する項目は、引き続き [`URR061`](overlapping-operands.md) で拒否します。リテラルとレベル 78 の定数は項目ではないので、指令がないときと同じく転記します。`REWRITE` と `RELEASE` は変換します。
- `--strict` を付けると、`IBM` と `ISO:1985` は、以前からの `RELEASE` と同じく、定数からの `WRITE FROM` と `REWRITE FROM` を拒否します。`SPACES` や `ZERO` のような表意定数も同じです。書式には一意名しかないためです。`--strict` がなければ動きます。対処：定数をレコードに `MOVE` し、`FROM` のない文を書きます。
- `ISO:1985` では、`PIC A` の項目から数へ、数から `PIC A` のレコードへの転記は今も動きます。`check` は、すべてのコンパイラにできることではないと伝えます。
- `JUSTIFIED` の付いたレコード：[`READ INTO`](read-into.md#justified-の付いた項目やレコード)を参照。

## 数でない文字

`MF` と `--directives HOST-NUMMOVE` では、このプログラムは `WRITE` で止まり、ファイルにレコードはありません：

```cobol
       identification division.
       program-id. checked.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic x(6).
       working-storage section.
       01 code-x.
       05 code-n        pic 9(4).
       procedure division.
       main-paragraph.
           move "1a2b" to code-x.
           open output f.
           write r from code-n.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

```text
not supported: moving CODE-N with HOST-NUMMOVE, as its characters are not a valid number
```

古い版は `1a2b` を書きました。対処は次のどちらかです：

- 文字をそのまま書くには、項目を含む集団項目から書きます：`write r from code-x`。プログラムは `1a2b  .` を表示します。
- 数だけを書くには、先に項目を調べます：`if code-n is numeric` の後に `WRITE`。

## 英字と数

`IBM`、`MF`、`GC` では、`check`、`run`、`compile`、`java` がこのプログラムを拒否します：

```cobol
       identification division.
       program-id. letters.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(4).
       working-storage section.
       01 code-a        pic a(4).
       procedure division.
       main-paragraph.
           move "0123" to code-a.
           open output f.
           write r from code-a.
           close f.
           open input f.
           read f.
           display r.
           close f.
           stop run.
```

```text
code-a is alphabetic, so it cannot be moved to r, which is numeric: WRITE FROM moves it as MOVE does; an item with PICTURE X is moved as an integer
```

項目を `pic x(4)` と記述します。プログラムは `0123` を表示します。

次のプログラムも同じです：

```cobol
       identification division.
       program-id. toletters.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic a(6).
       working-storage section.
       01 amount        pic 9(4).
       procedure division.
       main-paragraph.
           move 12 to amount.
           open output f.
           write r from amount.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

```text
amount is numeric, so it cannot be moved to r, which is alphabetic: WRITE FROM moves it as MOVE does; a record with PICTURE X takes it
```

レコードを `pic x(6)` と記述します。プログラムは `0012  .` を表示します。

## `TRUNC"ACU"`

`MF` と `--directives TRUNC"ACU"`（`DIALECT"ACU"` も設定します）では、`FROM` は `MOVE` と同じように、数を `COMP-5` のレコードの桁数に切り捨てます（GUID-04C1CFF2）。このプログラムは `     34567` を表示します。古い版は `   1234567` でした：

```cobol
       identification division.
       program-id. digits.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic s9(5) comp-5.
       working-storage section.
       01 amount        pic s9(9).
       01 shown         pic -(9)9.
       procedure division.
       main-paragraph.
           move 1234567 to amount.
           open output f.
           write r from amount.
           close f.
           open input f.
           read f.
           move r to shown.
           display shown.
           close f.
           stop run.
```

数の桁数でレコードを記述します。`pic s9(9) comp-5` なら `   1234567` を表示します。集団項目のレコードにはバイトがそのまま入り、切り捨てはありません。
