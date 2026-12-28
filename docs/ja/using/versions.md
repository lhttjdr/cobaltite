# Micro Focus のバージョンの名前

Micro Focus のバージョンの書き方と、設定に古い形の名前（`MF:2.3U2` など）があるときに何に直すか。

関連：[バージョン間の違い](../dialects/dialect-versions.md) · [規則ファイル](../execution/semantic-rules.md) · [すべての文書](../README.md)

**設定に古い名前があると拒否され、検査も変換も実行もされません。メッセージが示す名前に置き換えてください。** 対象は `MF:` の後にバージョンが付いた名前だけです。`MF` だけなら最新のバージョンを表します。ほかの方言の名前は変わりません。

| 名前がある場所 | メッセージ |
| --- | --- |
| コマンドラインの `--dialect` | `Unknown dialect: MF:2.3U2. It is now called MF:VC-2.3-U2.` |
| `cobaltite.toml` の `[source]` または `[[override]]` の `dialect` | `unknown version in dialect = "MF:2.3U2", it is now called "MF:VC-2.3-U2"` |
| `cobaltite.toml` の `[source]` または `[[override]]` の `syntax` | ``unknown syntax `MF:2.3U2`, it is now called `MF:VC-2.3-U2` `` |
| 規則ファイルの `syntax` | `syntax is MF:2.3U2, which is now called MF:VC-2.3-U2` |
| 自分で書いた文法（`--grammars`、または `cobaltite.toml` の `[parser]` の `grammars`）の印 | ``unknown dialect `MF<2.3U1`, it is now called `MF<VC-2.3-U1` `` |

- 出力の名前も新しい形です。これを読むプログラムにも同じ変更が要ります。
  - `detect` と `dialects` の一覧
  - `export` と索引の JSON の `storage_unknown`。記憶域の規則がわかっているバージョンを挙げます
  - バージョンを挙げるメッセージ。記憶域の規則がわからないとき、あるバージョンに関数がないときなど
- 自分で書いた文法では、製品を表す印は `MF<VC-2.3-U1` のように新しい名前を使います。レベルを表す印は `MF>=19` のように数字のままです。

## 例

`cobaltite.toml` では：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-2.3-U2"
```

コマンドラインでは：

```sh
cobaltite check --dialect MF:VC-2.3-U2 PROG.cbl
```

## 古い名前と新しい名前

最初のハイフンの前は製品です。`OC` は Object COBOL、`NE` は Net Express、`SX` は Server Express、`VC` は Visual COBOL と Enterprise Developer です。`LEVEL` は指令 `MFLEVEL` のレベルで、そのレベルを持つ製品があれば、その最新のものを表します。`MF:LEVEL-18` は `MF:VC-2.3-U2` です。大文字と小文字は区別しません。

`MF:NE-5.1-WP7` や `MF:VC-2.3-U2-HF07` のように一覧にないパッチは、その前のリリースとして扱い、警告を出します。パッチとその変更点や、自分のリリースの加え方は、[自分の規則ファイル](rule-files.md#一覧にないパッチ)を参照してください。

| 製品 | 古い名前 | 新しい名前 |
| --- | --- | --- |
| COBOL 3.2 | `MF:3.2` | `MF:COBOL-3.2` |
| Object COBOL 4.1 | `MF:OC4.1` | `MF:OC-4.1` |
| Net Express 3.0 | `MF:NE3.0` | `MF:NE-3.0` |
| Net Express 3.1 | `MF:NE3.1` | `MF:NE-3.1` |
| Server Express 2.0 | `MF:SX2.0` | `MF:SX-2.0` |
| Server Express 2.2 | `MF:SX2.2` | `MF:SX-2.2` |
| Net Express 4.0 | `MF:NE4.0` | `MF:NE-4.0` |
| Server Express 4.0 SP1 | `MF:SX4.0SP1` | `MF:SX-4.0-SP1` |
| Server Express 4.0 SP2 | `MF:SX4.0SP2` | `MF:SX-4.0-SP2` |
| Net Express 5.0 | `MF:NE5.0` | `MF:NE-5.0` |
| Server Express 5.0 | `MF:SX5.0` | `MF:SX-5.0` |
| Net Express 5.1 | `MF:NE5.1` | `MF:NE-5.1` |
| Enterprise Developer 2.1 | `MF:2.1` | `MF:VC-2.1` |
| Visual COBOL と Enterprise Developer 2.2 | `MF:2.2` | `MF:VC-2.2` |
| Visual COBOL と Enterprise Developer 2.2 Update 1 | `MF:2.2U1` | `MF:VC-2.2-U1` |
| Visual COBOL と Enterprise Developer 2.2 Update 2 | `MF:2.2U2` | `MF:VC-2.2-U2` |
| Visual COBOL と Enterprise Developer 2.3 | `MF:2.3` | `MF:VC-2.3` |
| Visual COBOL と Enterprise Developer 2.3 Update 1 | `MF:2.3U1` | `MF:VC-2.3-U1` |
| Visual COBOL と Enterprise Developer 2.3 Update 2 | `MF:2.3U2` | `MF:VC-2.3-U2` |
| Visual COBOL と Enterprise Developer 3.0 | `MF:3.0` | `MF:VC-3.0` |
| Visual COBOL と Enterprise Developer 4.0 | `MF:4.0` | `MF:VC-4.0` |
| Visual COBOL と Enterprise Developer 5.0 | `MF:5.0` | `MF:VC-5.0` |
| Visual COBOL と Enterprise Developer 6.0 | `MF:6.0` | `MF:VC-6.0` |
| Visual COBOL と Enterprise Developer 7.0 | `MF:7.0` | `MF:VC-7.0` |
| Visual COBOL と Enterprise Developer 8.0 | `MF:8.0` | `MF:VC-8.0` |
| Visual COBOL と Enterprise Developer 9.0 | `MF:9.0` | `MF:VC-9.0` |
| Visual COBOL と Enterprise Developer 10.0 | `MF:10.0` | `MF:VC-10.0` |
| Visual COBOL と Enterprise Developer 11.0 | `MF:11.0` | `MF:VC-11.0` |
| Visual COBOL と Enterprise Developer 12.0 | `MF:12.0` | `MF:VC-12.0` |
| `MFLEVEL` のレベル | `MF:1` から `MF:24` | `MF:LEVEL-1` から `MF:LEVEL-24` |
