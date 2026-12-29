# ファイルの `SORT` や `MERGE` でプログラムが止まる場合

`check` や実行が `SORT and MERGE of a file cannot be in …` や `MERGE names the file … twice` を報告するとき、または `USING` や `GIVING` のファイルでエラーが起きた後の進み方が以前の版の Cobaltite と違うときに知っておくこと。

関連：[`check` のメッセージ](json.md) · [`OCCURS DEPENDING ON` のある集団項目](occurs-count.md) · [すべての文書](../README.md)

**ファイルの `SORT` や `MERGE` は、宣言部分にも、`INPUT PROCEDURE` や `OUTPUT PROCEDURE` の中にも書けません。`USING` や `GIVING` のファイルでエラーが起きると、そのファイルの `USE` 手続きを実行します。** 以前の版の Cobaltite はこのような `SORT` を実行し、エラーのときは `USE` 手続きがあっても実行を終えていました。

## 影響を受けるプログラム

方言は `MF`、`IBM`、`RM`、`ISO:1985` です。`GC` で変わるのは一つだけです：`SORT` の後に、閉じたファイルを `READ` すると、モードを指定した `USE` 手続きは `SORT` がそのファイルを開いたモードのものになります。cobc 3.2 と同じです（実測）。表の `SORT` は、これらのどこにでも書けます。

| プログラムの中 | 以前の版 | 現在 |
| --- | --- | --- |
| 宣言部分でのファイルの `SORT` や `MERGE` | 実行した | `check`、`run`、`compile`、`java` が拒否する |
| 同じものが `INPUT PROCEDURE` や `OUTPUT PROCEDURE` の中 | 実行した | この 4 つが拒否する |
| 同じものが、その手続きから `PERFORM` する段落の中 | 実行した | そこで実行が終わる：`the SORT or MERGE of … is executed in a procedure of that of …, where there can be none` |
| 同じものが、その手続きを `GO TO` や `GOBACK` で抜けた後（下記） | 実行した | そこで同じメッセージで実行が終わる |
| 同じファイル名が 2 回ある `MERGE` | 実行した | この 4 つが拒否する |
| `USE` 手続きのある、`USING` や `GIVING` のファイルのエラー | `… for SORT failed with the status …` で実行が終わった | `USE` 手続きを実行する |
| 同じで `USE` 手続きがない | 実行が終わった | 以前と同じ |

- `MF` では、`USE` 手続きが終わりに達すると `SORT` は続きます。続き方、`SORT-RETURN` の 16 による終わり方、実行が止まる場合は[ファイル](files.md)にあります。
- ほかの方言では、そこで実行が終わります：`not supported: SORT and MERGE after the USE procedure for … came to its end, …`。`IBM` では、手続きが `SORT-RETURN` に 16 を入れると、実行ではなく `SORT` が終わり、その次の文に進みます。
- このような手続きが呼び出すプログラムの中の `SORT` は、拒否せずに実行します。既知の制限です。

マニュアルが根拠です：Micro Focus の `SORT` と `MERGE` のページ（HRLHLHPDFC04、HRLHLHPDFA01）と `SORT-RETURN` のページ（HRLHLHCLANU020）、Enterprise COBOL 6.4 Language Reference の p. 396 と pp. 447-453、RM/COBOL 12 Language Reference の p. 346 と p. 410。X3.23-1985 の規則も同じです。

## 例

2 番目の `SORT` が最初の `SORT` の `OUTPUT PROCEDURE` の中にあります：

```cobol
       identification division.
       program-id. shows.
       environment division.
       input-output section.
       file-control.
           select a assign to "a.dat".
           select b assign to "b.dat".
           select s1 assign to "s1.tmp".
           select s2 assign to "s2.tmp".
       data division.
       file section.
       fd a.
       01 ar            pic 9(2).
       fd b.
       01 br            pic 9(2).
       sd s1.
       01 r1            pic 9(2).
       sd s2.
       01 r2            pic 9(2).
       procedure division.
       main-section section.
       main-paragraph.
           open output a.
           move 3 to ar.
           write ar.
           move 1 to ar.
           write ar.
           close a.
           sort s1 ascending key r1 using a output procedure show-all.
           stop run.
       show-all section.
       show-paragraph.
           sort s2 descending key r2 using a giving b.
           return s1 at end stop run end-return.
           display r1.
           return s1 at end stop run end-return.
           display r1.
```

`check`、`run`、`compile`、`java` は `SORT and MERGE of a file cannot be in a procedure of a SORT or MERGE` を報告します。

## `GO TO` や `GOBACK` で抜けた手続き

`SORT` は、最後の手続きが終わりに達したときにだけ終わります。`GO TO` で手続きを抜けると、プログラムはまだその中にあるので、別のファイルの `SORT` や `MERGE` で実行が終わります。手続きの中で `GOBACK` や `EXIT PROGRAM` を実行し、次の `CALL` でそのプログラムが別のファイルをソートするときも同じです。

例から 2 番目の `SORT` を除き、手続きを次のものにします：

```cobol
       show-all section.
       show-paragraph.
           return s1 at end go to after-sort end-return.
           display r1.
           go to show-paragraph.
       after-section section.
       after-sort.
           sort s2 descending key r2 using a giving b.
           display "sorted".
           stop run.
```

| 以前の版 | 現在 |
| --- | --- |
| `01`、`03`、`sorted` | `01`、`03` の後に実行が終わる：`the SORT or MERGE of S2 is executed in a procedure of that of S1, where there can be none` |

手続きを終わりまで実行させ、続きは最初の `SORT` の後に書きます。ここでは `sort s2 …` の行を `sort s1 …` の行の後に置き、手続きを次のようにします：

```cobol
       show-all section.
       show-paragraph.
           return s1 at end go to show-end end-return.
           display r1.
           go to show-paragraph.
       show-end.
           exit.
```

- 呼び出されるプログラムでは、`GOBACK` を手続きの中ではなく `SORT` の後に書きます。
- Micro Focus では、手続きの中の `move 16 to sort-return` でも、次の `RETURN` か `RELEASE` で `SORT` が終わります。

## 対処

- 2 番目の `SORT` を最初の `SORT` の前か後に書きます。例ではその行を `sort s1` の前に移すと、プログラムは `01` と `03` を表示します。
- その手続きが返すレコードが必要なら、手続きの中でファイルに書き、最初の `SORT` の後でそのファイルを整列します。
- `MERGE` では、各ファイルを 1 回だけ書きます。読むファイルに上書きするには、`GIVING` の後に別のファイルを書き、後で名前を変えます。
- `USING` や `GIVING` のファイルの `USE` 手続きでは、`stop run` でプログラムを終えます。`MF` と `IBM` では `move 16 to sort-return` で `SORT` を終えることもできます。`MF` の `MERGE` では `stop run` だけです。`RM` と `ISO:1985` に `SORT-RETURN` はありません。
