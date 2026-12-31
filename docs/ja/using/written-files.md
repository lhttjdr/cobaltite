# コマンドが上書きするファイル

`-o` がどのファイルを上書きするか、コマンドが書き込みを拒否したときに何をするか。

関連：[analyze の出力フォルダ](../ai/graph-export/README.md#出力フォルダ) · [coverage](../execution/coverage.md) · [formatter](formatter.md) · [すべての文書](../README.md)

**コマンドが上書きするのは、自分の以前の出力、空のファイル、`-o` が直接指定したファイルだけです。ほかのファイルと、コマンドが読むファイルの上書きは拒否します**。多くのファイルは形式だけで見分けるので、[一部のファイルでは変更した内容が失われます](#気づかれない場合)。最初のファイルを書く前にすべてを調べるので、拒否されたときは何も書かれていません。同じコマンドは同じフォルダへ何度でも実行できます。

| コマンド | ファイル | 上書きする条件 |
| --- | --- | --- |
| `java -o <folder>` | `<Class>.java` とランタイム（`Cobol.java` など） | 誰も変更していない |
| `java --classes -o <folder>` | `<Class>.class` も | cobaltite の `<Class>.java` が隣にある |
| `probe -o <folder>` | `PROBE01.cbl` など | 誰も変更していない |
| `export -o <folder>` | `calls.csv` など | 最初の行が `export` の列名である。[以前のバージョン](contained-calls.md#何が変わるか)の列名でもよい |
| `export` と `find` の `--index <file>` | 実行の間に残す索引 | その種の索引である |
| `parse -o <file or folder>` | `<name>.xml` | `parse` が書いた木である。同じ名前のソースが 2 つあれば拒否する |
| `test` | テキストの報告、JUnit の報告、`--coverage` ではカバレッジのファイル | その種のファイルである |
| `coverage report --format html` | `index.html`、`f0.html` など | その種の報告である |
| `coverage merge`、`coverage dump`、`coverage jacoco`、`run --coverage`、`COBALTITE_COVERAGE` | カバレッジのファイル | カバレッジのファイルである |
| `-Dcobaltite.record=<file>` を付けた Java のプログラム | [記録](../execution/coverage.md#記録を付けて実行する)。実行ごとに足す | その記録である。そうでなければ、実行はそれを知らせて続ける |
| `compile -o <program>` | プログラム。`--emit-llvm` では `<program>.ll` | プログラムである。cobaltite の LLVM IR である |
| `sql -o`、`probe <files> -o`、ほかの形式の `coverage report -o` | 指定したファイル | 常に上書きする。ただしコマンドが読むものは除く |
| `format` | ソース | 常に上書きする。それが目的である。`--check` は何も書かない |

`analyze` はファイルの削除もするので、[独自の規則](../ai/graph-export/README.md#出力フォルダ)があります。

プロジェクトの `.cobaltite/` と `.cobaltite-analyze/` は、実行の間に残すものを置く cobaltite のフォルダです。自分のファイルを置かないでください。中の `index.json` と `names.json` は、内容が何であっても書き直されます。

## 気づかれない場合

- **手で変更した `export` の CSV、`parse` の XML、HTML のページ、`test` の報告**は、次に同じ場所へ書くと変更が失われます。変更したものは別の名前で残してください。
- **cobaltite の Java ソースの隣にある、同じ名前の自分のクラスファイル**（cobaltite の `Hello.java` の隣にある自分の `Hello.class` など）は、`java --classes` が上書きします。

## コマンドが拒否したとき

```
out/Hello.java: this file is not from cobaltite, or was changed since. Nothing was written; move it away, or give another place
```

終了コードは 2 です（`coverage report --format html` と `coverage dump` は 3、`coverage jacoco` は 1、`test` は 38）。別のフォルダを指定するか、そのファイルを移してください：

```
cobaltite java -o out2 hello.cbl
```

- **変更した Java のクラスや probe のプログラム**：末尾の 2 行のコメントで、変更されたかどうかが分かります。新しい変換が必要なら、自分のファイルを移し、もう一度変換して、両方を比べてください。Git による改行の変更は数えません。
- **1 つのコマンドの 2 つのファイルが同じ場所にある場合**（例：`export -o out --index ./out/calls.csv`）：パスの書き方にかかわらず `two of the files to write have this name` と表示されます。以前の Cobaltite は `--index ./out/calls.csv` に対して 0 で終了し、索引は表で上書きされていました。索引に別の名前を付けてください。
- **この 2 行を書かない cobaltite が作った Java のクラスと probe のプログラム**は、新しい内容が同じときだけ上書きします。一度削除してください。Java のクラスは `.class` ファイルも一緒に削除します。

`run` とコンパイルしたプログラムは、カウントを書く場所にほかのファイルがあるとき、プログラムを通常どおり実行し、最後に知らせます：

```
counts.json: not a file of cobaltite coverage, so it was left as it is and the counts were not written
```
