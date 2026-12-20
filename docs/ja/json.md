# 機械可読の出力（`--json`）

`cobaltite check --json`、`cobaltite lint --json`、`cobaltite run --json`、`cobaltite test --json` は結果を 1 つの JSON 文書として標準出力に書きます。ツールや、COBOL を開発する AI エージェントのためのものです。位置と名前の書き方は CFG/DFD のエクスポート（graph-export.md の "Ids" と "Positions"）と同じなので、両者を突き合わせられます。

テストは `apps/cobaltite-cli/tests/json.rs` にあります。

## check の文書

```json
{
  "version": 1,
  "command": "check",
  "files": ["src/MAIN.cbl"],
  "diagnostics": [
    {
      "severity": "error",
      "kind": "problem",
      "id": null,
      "text": "UNDEFINED-ONE is not defined",
      "position": {
        "file": "src/INNER.cpy", "line": 1, "column": 22, "end_line": 1, "end_column": 34,
        "copy": [
          { "file": "src/MAIN.cbl", "line": 7, "column": 12 },
          { "file": "src/OUTER.cpy", "line": 2, "column": 14 }
        ]
      }
    }
  ],
  "summary": { "errors": 1, "warnings": 0, "infos": 0 },
  "exit": 1
}
```

- `version`：形式の版で、現在は 1 です。
  - フィールドの意味が変わるか、フィールドがなくなるときだけ変わります。
  - 新しいフィールドは版を変えずに加わることがあるので、読む側は知らないフィールドを無視してください。
- `command`：`check`（lint では `lint`。[lint の文書](#lint-の文書) を参照）。
- `files`：検査したファイル。位置の `file` と同じ書き方です。
- `diagnostics`：ファイルの順に並びます。
  - 各ファイルでは、まず構文解析器のもの、次に検査のものです。
  - 最後にファイル間の呼び出しのものが来ます。
- `summary`：重大度ごとの診断の数。
- `exit`：終了コードで、プロセスの終了コードと同じです。
- 文書は 1 行で書かれ、標準出力にはほかに何も書かれません。標準エラーに書かれるのは、文書ができる前に終わるとき（終了コード 2 と 3）だけです。

## 診断

| フィールド | 内容 |
|---|---|
| `severity` | `error`、`warning`、`info` のいずれか |
| `kind` | テキスト出力の語：`syntax`、`dialect`、`preprocessing`、`problem`、`uncertain`、`remark`、`lint` |
| `id` | メッセージの ID。注意（remark）はその lint 規則、`lint` の結果はルールの ID（`lint.<group>.<name>`、[lint.md](lint.md) を参照）。ほかのメッセージにはまだ ID がなく `null` |
| `text` | メッセージ。テキスト出力と同じ |
| `position` | 位置（下記）。ファイル内に位置がないときは `file` と `copy` だけ |

種類と重大度の対応：

| 種類 | 重大度 | 終了コード 1 に数えるか | 内容 |
|---|---|---|---|
| `syntax` | `error` | ファイルを解析できなかったとき | 構文解析器のエラーと "Could not parse FILE" |
| `syntax` | `warning` | いいえ | 構文解析器の警告 |
| `dialect` | `error` | はい | `--strict` が見つけ、check が問題として数えるもの |
| `preprocessing` | `warning` | いいえ | 前処理の問題。copybook が見つからないなど |
| `problem` | `error` | はい | 確かな問題 |
| `uncertain` | `warning` | いいえ | copybook の欠落や未対応の構文によるかもしれない問題 |
| `remark` | `info` | いいえ | 注記 |
| `lint` | ルールの重大度 | `error` と `warning` がはい | linter のルールの結果（`lint --json`、[lint.md](lint.md) を参照） |

ID、関連する位置、修正は予約済みです：

- ID は小文字で、名前空間の間をドットで区切ります：`<tool>.<group>.<name>`。
  - check 自身のメッセージは `check.<group>.<name>`、linter のものは `lint.<group>.<name>` になります。
  - 一度付けた ID は変えず、なくなった ID は再び使いません。
- `related`（あるとき）：`[{"position": P, "text": "..."}]`。
- `fixes`（あるとき）：`[{"text": "...", "edits": [{"position": P, "replacement": "..."}]}]`。
  - edit は `line`/`column` から `end_line`/`end_column` までの文字を置き換えます。両端を含みます。
  - replacement が空なら削除です。
  - 挿入は、同じ行で `end_column` = `column` - 1 とします。

## 位置

| フィールド | 内容 |
|---|---|
| `file` | テキストのあるファイル。プロジェクト（`--project`）からの、なければ現在のフォルダーからの相対パスで、区切りは `/`。テキストが copybook にあるときはその copybook。そのフォルダーの外のファイルは完全なパスのまま |
| `line`、`column` | テキストの始まり。どちらも 1 から数えます。column は物理行の中の文字の位置で、文字単位（UTF-8 のバイト単位ではない）で数えます。固定形式では A 領域は 8 桁目から始まります |
| `end_line`、`end_column` | 最後の文字（含む）。分からないとき、またはテキストが別の copybook で終わるときは省略 |
| `copy` | テキストが経由した COPY 文（と EXEC SQL INCLUDE 文）。プログラムにあるものが先です。各要素はその文の `{"file", "line", "column"}`。テキストが copybook から来ていなければ `[]` |

COPY の連鎖には `--preprocess` が必要です。これがないと copybook は読まれず、その中のテキストは検査されません。

## 終了コード

| コード | `check` |
|---|---|
| 0 | 数えるものがない：確かな問題がなく、すべてのファイルを解析できた |
| 1 | 確かな問題、`dialect` の診断、または解析できないファイルがある |
| 2 | コマンド行か記述が誤っている。何も検査せず、文書はない |
| 3 | ファイルを読めない、または出力を書けない。文書はない |

`--json` の有無で終了コードは変わりません。`check`、`lint`、`run`、`test` 以外のコマンドに `--json` を付けると、コード 2 で拒否されます。

## lint の文書

`cobaltite lint --json` は、`"command": "lint"` の check の文書を出します（[lint.md](lint.md) の「出力」）。

- `diagnostics` は check の診断（`problem`、`uncertain`、`syntax`、`dialect`、`preprocessing`。書き方は check と同じで `id` は null）と、ルールの結果です。ルールの結果は `kind` が `lint`、`id` がルール、`severity` が設定でのその重大度です（`error`、`warning`、`info`。`off` のルールは出ません）。check の注意は `remark` の診断ではなく、ルールの結果です。
- `files` と `summary` は check と同じです。`exit`：エラー、または重大度が error か warning の結果があれば 1。info は数えません。
- 順序：各ファイルの中で、構文解析器の診断、エラーと uncertain の結果、ルールの結果。ファイルの後は、ファイルの間（呼び出し）の結果、最後に各ファイルで何も無効にしなかった抑止コメント（`lint.meta.unused-allow`、`lint.meta.bad-allow`）です。

## run の文書

```json
{
  "version": 1,
  "command": "run",
  "files": ["FAIL.cbl"],
  "diagnostics": [],
  "end": "error",
  "return_code": null,
  "failure": {
    "text": "there is no program \"NOT-THERE\"",
    "position": { "file": "FAILING.cpy", "line": 1, "column": 12 }
  },
  "output": "BEFORE\n",
  "errors": "",
  "exit": 3
}
```

- `version`、`command`（`run`）、`files`、`exit` は check の文書と同じです。
- `diagnostics`：
  - ソースを読むときの診断。check と同じです。
  - `not-executable`：ソースにある、実行できないもの。
  - そのあとに位置のない `info`：`assumed` はプログラムの動作が仮定にすぎない規則に依存すること、`unused` は入力の記述にあってプログラムが使わなかったもの。
- `end`：実行の終わり方。

| `end` | 何が起きたか | `exit` |
|---|---|---|
| `returned` | 実行単位が終わった：STOP RUN、または最初のプログラムの GOBACK | 戻りコードの下位 8 ビット |
| `error` | プログラムが誤ったこと、または未対応のことをした。`failure` が何をどこでかを示す | 3 |
| `input` | 入力の記述がプログラムに合わない。何も実行していない | 3 |
| `output` | プログラムの表示を書けなかった | 3 |
| `not-run` | ソースに誤り、または実行できないものがある。何も実行していない | 1 |

- `return_code`：実行単位が終わったときの戻りコード（RETURN-CODE）。それ以外は `null`。
- `failure`：`error`、`input`、`output` のとき `{"text", "position"}`、それ以外は `null`。
  - 実行時エラーの位置には `copy` がありません。実行するプログラムがまだ COPY 文を保持していないためです。
  - 残りの 2 つの position は `null` です。
- `output`：プログラムが標準出力に表示したもの。`errors`：UPON SYSERR（標準エラー）に表示したもの。
  - バイトが UTF-8 でないときはそのフィールドが `null` になり、`output_hex` または `errors_hex` にバイトが 16 進で入ります。
- `--json` のとき、ACCEPT は引き続き標準入力を読み、標準入出力が端末でもコンソールは使いません。

run の終了コードは戻りコードなので、1、2、3 が戻りコードのこともあります。どれかは `end` で分かります。`--json` がなくても終了コードは同じです。コマンド行か記述の誤りは 2、ソースを読めないときは 3 で、どちらも文書はありません。

## test の文書

`cobaltite test --json` は Micro Focus Unit Testing Framework のテスト ケースを `--json` なしと同じように実行し（mfunit.md）、標準出力の行の代わりに各テスト ケースを文書に書きます。レポートは引き続きランナーのオプションどおりに書かれます。

```json
{
  "version": 1,
  "command": "test",
  "files": ["suite.cbl"],
  "diagnostics": [],
  "cases": [
    { "name": "MFUT_Passes", "outcome": "passed", "return_code": 0, "messages": [], "error": null,
      "millis": 3, "output": "fine\n", "errors": "" },
    { "name": "MFUT_Asserts", "outcome": "failed", "return_code": 0, "messages": ["Condition 6 has failed."],
      "error": null, "millis": 1, "output": "", "errors": "" },
    { "name": "MFUT_Errs", "outcome": "errored", "return_code": null, "messages": [],
      "error": { "text": "there is no program \"NoSuchProgram\"", "position": { "file": "suite.cbl", "line": 19, "column": 8 } },
      "millis": 1, "output": "", "errors": "before\n" }
  ],
  "summary": { "run": 3, "passed": 1, "failed": 1, "errored": 1 },
  "exit": 1
}
```

- `version`、`command`（`test`）、`files`、`exit` は check の文書と同じです。
- `diagnostics`：run の文書と同じです。
- `cases`：実行した順のテスト ケース。

| フィールド | 内容 |
|---|---|
| `name` | エントリポイントの名前。レポートと同じ |
| `outcome` | `passed`、`failed`、`errored` のいずれか |
| `return_code` | テスト ケースの RETURN-CODE。errored のときは `null` |
| `messages` | 単体テスト ルーチン（MFU-ASSERT-FAIL-Z など）のメッセージ。順に並ぶ |
| `error` | errored のとき `{"text", "position"}`、それ以外は `null` |
| `millis` | 実行時間（ミリ秒） |
| `output`、`errors` | 表示したもの、UPON SYSERR に表示したもの。run の文書と同じ |

- 戻りコードが 0 でない（`-ignore-return-code` がない場合）か、単体テスト ルーチンのメッセージがあると、テスト ケースは failed です（GUID-338FFB06）。
- `--compiled` と `--java` では各テスト ケースが別プロセスで実行され、その出力も文書に入ります。
  - このときエラーの position は `null` で、text は `--json` なしと同じく位置で始まります。
- `summary`：実行、成功、失敗、エラーのテスト ケースの数。

終了コードはランナーのもの（GUID-C5A44CCA、mfunit.md）で、`--json` の有無で変わりません：

| コード | `test` | 文書 |
|---|---|---|
| 0 | すべて成功 | あり |
| 1 | 失敗またはエラーが 1 つ以上 | あり |
| 36 | ソースに誤りがある | あり。診断を含み、テスト ケースはなし。読んだあとコンパイル（`--compiled`）や翻訳（`--java`）ができないときはなし |
| 32、34、35、38、42 | 無効な引数、テスト スイートがない、そのテスト ケースがない、レポートを書けない、拒否されるもの | なし。理由は標準エラーに書かれる |
