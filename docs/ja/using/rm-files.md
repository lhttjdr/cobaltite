# RM/COBOL 向けの Micro Focus プログラムのファイル

`FILETYPE"21"` のときに Micro Focus のプログラムが受け取る状態と、`INTEROP=RM`、`SELECT` の `CODE-SET`、`CLOSE WITH NO REWIND` の働きです。

関連：[索引ファイル](indexed-files.md) · [マニュアルで決まらない動作](../unspecified-behaviour.md) · [すべての文書](../README.md)

## `FILETYPE"21"` のときのファイル状態

**`FILETYPE"21"` では、すべてのファイルの `FILE STATUS` の項目に RM/COBOL の状態が入ります**（BKCGCGRMSCS003）。Enterprise Developer 2.3 からです。`IDXFORMAT"21"` だけでは変わりません。

| 指令なし | 指令あり | 状況 |
| --- | --- | --- |
| 9/065 | `93` | ファイルがほかで使われている |
| 9/068 | `99` | レコードがほかでロックされている |
| 39、44 | `98` | キーかレコードの長さがファイルと違う |
| 35、37、38、41、42、43、46 ～ 49 | 同じ | |

`93`、`98`、`99` は 2 文字なので、プログラムで `"93"` と比較できます。9/065 の 2 バイト目は数です。

**Micro Focus の一覧には、すべての状態があるわけではありません。一覧にない 2 桁の状態（10、22、30、34 など）を、Cobaltite は指令がないときのままにします。これはこのページについての私たちの解釈です。** RM/COBOL 自身にも同じ意味の状態があります（User's Guide 12、付録 A）。ファイルの状態が 30 か 34 になると、エラー出力がファイルごとに一度知らせます。

ディスクが一杯（9/007）、フォルダーがない（9/009）、ファイルの末尾のレコードが不完全（9/018）、フォルダーをファイルとして開いた（9/021）、開いているファイルの `DELETE FILE`（9/029）、索引ファイルの破損（9/041）、パイプの切断（9/042）、相対レコード 0 の `WRITE`（9/129）には、RM/COBOL の状態を述べるページがありません。実行はそこで `UFI061` で終わります。`--unspecified UFI061=unguaranteed` を指定すると、RM/COBOL 自身の状態（User's Guide 12、付録 A）が項目に入ります。

| エラー | 指令がないとき | `unguaranteed` |
| --- | --- | --- |
| ディスクが一杯、順ファイル | 9/007 | `34` |
| ディスクが一杯、相対ファイルまたは索引ファイル | 9/007 | `24` |
| ファイルを作る `OPEN` で、フォルダーがない | 9/009 | `35` |
| ファイルの末尾のレコードが不完全 | 9/018 | `98` |
| フォルダーの `OPEN OUTPUT` | 9/021 | `30`（当方の推測） |
| 開いているファイルの `DELETE FILE` | 9/029 | `41` |
| 索引ファイルの破損 | 9/041 | `98` |
| パイプの切断 | 9/042 | `30`（当方の推測） |
| 相対レコード 0 の `WRITE` | 9/129 | `24` |

付録に、パイプの切断と、ファイルの代わりにフォルダーがある場合はありません。オペレーティングシステムのエラーは 30 とされています。

### 例

```cobol
       identification division.
       program-id. rmstat.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat" file status is s.
           select g assign to "f.dat" file status is t.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       fd g.
       01 q             pic x(4).
       working-storage section.
       01 s             pic xx.
       01 t             pic xx.
       procedure division.
       main-paragraph.
           open output f.
           open input g.
           display s "/" t.
           close f.
           stop run.
```

| オプション | 表示 |
| --- | --- |
| なし | `00/9A` |
| `--directives 'FILETYPE"21"'` | `00/93` |

`9A` は 9/065 です。番号 65 のバイトは文字 `A` です。

### これまで動いていたプログラム

| プログラム | 以前 | 現在 | 対処 |
| --- | --- | --- | --- |
| `FILETYPE"21"` があり、そのファイルに `FILE STATUS` も `USE` 手続きもなく、使用中のファイルで終わるもの | `failed with the status 9/065` | `failed with the status 9/051` | 変わるのはメッセージだけです。以前の文字列を探している箇所を直してください。ロックされたレコードは `9/068` ではなく `9/057`、キーや長さの違いは `39` と `44` ではなく `9/056` です |
| `EXTERNAL` ファイルを別のプログラムと共有し、一方に `FILETYPE"21"` があり他方になく、指令のないプログラムがそのファイルに `FILE STATUS` を持つもの | 実行 | 2 つ目のプログラムを呼び出すときに拒否：`not supported: the option FILETYPE"21", by which the statuses are those of RM/COBOL is not the same for the EXTERNAL file …`。Java では変換のときに拒否：`not supported in Java: the EXTERNAL file …, as its description is not the same in all programs` | そのファイルを持つすべてのプログラムに指令を付けるか、どれにも付けないでください |

`9/051` は `93` です。メッセージは 2 文字目をそのバイトの番号で示します（BKCGCGRMSCS003）。

### 引き続き拒否するもの

- 2.2 Update 2 での `FILE STATUS` と `FILETYPE"21"`。この版のページは、これらの状態について `COBFSTATCONV` だけを挙げています。
- 2.2 Update 2 までの `FILE STATUS` と `RM`。
- `SELECT` より後にある別の値の `FILETYPE`。`SELECT` の前に設定してください。
- `FILE STATUS` のある `EXTERNAL` ファイルで、プログラムによって `FILETYPE"21"` が違う場合。すべてのプログラムで同じにしてください。

## `extfh.cfg` の `INTEROP=RM`

`INTEROP=RM` では、RM/COBOL のファイル ハンドラーがファイルを扱います（GUID-D5474B13）。どのタグの下でも有効で、`IDXFORMAT` より優先します。

| プログラムが開くファイル | 結果 |
| --- | --- |
| レコード順で、レコードの長さが同じ | 実行。バイトは同じ |
| 行順、またはプリンター用 | 実行の開始時に拒否：`UFI062` |
| レコードの長さが変わるレコード順、相対、索引 | 実行の開始時に拒否 |

Java に変換したプログラムは、以前は `INTEROP` を読みませんでした。現在は `run` やコンパイルしたプログラムと同じように停止します。

| `extfh.cfg` の行 | Java、以前 | Java、現在 | 対処 |
| --- | --- | --- | --- |
| `INTEROP=ACU` | 無視し、プログラムは実行 | 実行の開始時に拒否：`what INTEROP=ACU does is not done here (GUID-D5474B13)` | この行を取り除く |
| `INTEROP=RM` で、上の表で拒否されるファイルをプログラムが開く | 無視し、プログラムは実行 | 実行の開始時に拒否：`not supported: opening F, a relative file, as the file handler configuration file …` | この行を取り除く |

ファイルを Micro Focus のもののままにするには、`extfh.cfg` からこの行を取り除きます。`INTEROP=ACU` は拒否します。小文字の `rm` など、ほかの値はページのとおり無視します。

## `SELECT` の `CODE-SET`

この句は `DIALECT"RM"` のときだけあります（GUID-B364669E）。この方言でなければ、プログラムは実行の前に拒否されます。句を `FD` に移してください。

## 行順ファイルの `CLOSE ... WITH NO REWIND`

プログラムは実行され、ファイルは閉じられます。Micro Focus のコンパイラがこの句を持つのはレコード順ファイルだけで（HRLHLHPDF807）、行順ファイルで受け付けるのは `DIALECT"RM"` のときだけです（sjz1742952238557）。`check` は警告 `FIL002` で知らせます。この句は削除してください。
