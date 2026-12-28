# コマンドが上書きするファイル

`-o` がどのファイルを上書きするか、コマンドが書き込みを拒否したときに何をするか。

関連：[analyze の出力フォルダ](../ai/graph-export/README.md#出力フォルダ) · [coverage](../execution/coverage.md) · [formatter](formatter.md) · [すべての文書](../README.md)

**コマンドが上書きするのは、自分の以前の出力、空のファイル、`-o` が直接指定したファイルだけです。ほかのファイルと、コマンドが読むファイルの上書きは拒否します。** 最初のファイルを書く前にすべてを調べるので、拒否されたときは何も書かれていません。同じコマンドは同じフォルダへ何度でも実行できます。

| コマンド | ファイル | 上書きする条件 |
| --- | --- | --- |
| `java -o <folder>` | `<Class>.java` とランタイム（`Cobol.java` など） | 誰も変更していない |
| `probe -o <folder>` | `PROBE01.cbl` など | 誰も変更していない |
| `export -o <folder>` | `calls.csv` など | 最初の行が `export` の列名である |
| `parse -o <file or folder>` | `<name>.xml` | `parse` が書いた木である。同じ名前のソースが 2 つあれば拒否する |
| `test` | テキストの報告、JUnit の報告、`--coverage` ではカバレッジのファイル | その種のファイルである |
| `coverage report --format html` | `index.html`、`f0.html` など | その種の報告である |
| `coverage merge`、`coverage dump`、`coverage jacoco`、`run --coverage`、`COBALTITE_COVERAGE` | カバレッジのファイル | カバレッジのファイルである |
| `compile -o <program>` | プログラム。`--emit-llvm` では `<program>.ll` | プログラムである。cobaltite の LLVM IR である |
| `sql -o`、`probe <files> -o`、ほかの形式の `coverage report -o` | 指定したファイル | 常に上書きする。ただしコマンドが読むものは除く |
| `format` | ソース | 常に上書きする。それが目的である。`--check` は何も書かない |

`analyze` はファイルの削除もするので、[独自の規則](../ai/graph-export/README.md#出力フォルダ)があります。

## コマンドが拒否したとき

```
out/Hello.java: this file is not from cobaltite, or was changed since. Nothing was written; move it away, or give -o another place
```

終了コードは 2 です（`coverage report --format html` と `coverage dump` は 3、`coverage jacoco` は 1、`test` は 38）。別のフォルダを指定するか、そのファイルを移してください：

```
cobaltite java -o out2 hello.cbl
```

- **変更した Java のクラスや probe のプログラム**：末尾の 2 行のコメントで、変更されたかどうかが分かります。新しい変換が必要なら、自分のファイルを移し、もう一度変換して、両方を比べてください。Git による改行の変更は数えません。
- **この 2 行を書かない cobaltite が作った Java のクラスと probe のプログラム**は、新しい内容が同じときだけ上書きします。一度削除してください。

`run` とコンパイルしたプログラムは、カウントを書く場所にほかのファイルがあるとき、プログラムを通常どおり実行し、最後に知らせます：

```
counts.json: not a file of cobaltite coverage, so it was left as it is and the counts were not written
```
