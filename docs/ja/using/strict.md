# 厳格モードが後の版の構文を報告するとき（Micro Focus）

設定した版にはその形がなく、後の版で加わったものだと `--strict` が報告したときに、何を書き、何を設定するか。

関連：[版ごとの構文と根拠](../dialects/compatibility-notes/diagrams.md#レベル-11-と-12-の本) · [版による違い](../dialects/dialect-versions.md) · [すべての文書](../README.md)

**`--strict`、または `cobaltite.toml` の `strict = true` で調べ、設定した版がプログラムの使う形より古いときに影響があります。**

| 厳格モードの設定 | `check` と `lint` | `run`、`compile`、`java` |
| --- | --- | --- |
| コマンドラインの `--strict` | その形を問題として数える | メッセージを出して止まる。何も実行も変換もしない |
| `cobaltite.toml` の `strict = true` と `--project` | その形を問題として数える | メッセージを警告として出し、プログラムを実行または変換する |
| どちらもない | 報告しない | 報告しない |

- **プロジェクトの `strict = true` は `run`、`compile`、`java` を止めません。** プログラムを止めたいときは、先に `cobaltite check --project .` を実行してください。`--strict` は `--project` と一緒には使えません。
- `--dialect MF` のように版を付けないときは、このページのことは何も報告しません。
- `run`、`compile`、`java` は別の理由で版を拒否することがあります：[記憶域の規則がわからない版](#記憶域の規則がわからない版)。

## どの形がどの版からあるか

| 形 | いつから | それより前の書き方 |
| --- | --- | --- |
| レベル 78 の値の括弧、`EXCLUSIVE OR`、`NOT`、`SIZE OF`、数字の `LENGTH OF` | 5.0（レベル 20） | [段階ごとの定数と `LENGTH OF`](#レベル-78-の定数) |
| `ENCODING` または `VALIDATING` のある `XML PARSE` | Visual COBOL R4（レベル 16） | その句のない `XML PARSE` |
| `RETURNING NATIONAL` のある `XML PARSE` | レベル 14 | その句のない `XML PARSE` |
| `ASSEMBLY-ATTRIBUTES` | Net Express 5.0、Server Express 5.0 | 代わりはありません。マネージド COBOL の構文です |
| 添字としての算術式。例は `E(J * 2)` | Server Express 4.0 SP1 | `COMPUTE` で項目に入れ、その項目を添字にする。`E(J + 1)` はどの版でも受け付けます |
| 算術式の `B-AND`、`B-OR`、`B-XOR`、`B-EXOR`、`B-NOT` | Server Express 4.0 SP2、Net Express 5.0 | ライブラリ ルーチン `CBL_AND`、`CBL_OR`、`CBL_XOR`、`CBL_NOT` の `CALL`（[その動作](library-routines.md)） |
| `CALL` や `INVOKE` の引数としての算術式 | Net Express 4.0（レベル 12） | `COMPUTE` で項目に入れ、その項目を引数にする |
| `AS NESTED` または `AS` とプロトタイプのある `CALL` | Net Express 4.0（レベル 12） | 名前だけの `CALL` |
| `INVOKE` の `OMITTED` | Net Express 4.0（レベル 12） | 引数を書く |
| 表の `VALUE … FROM` | Net Express 4.0（レベル 12） | 要素への `MOVE` |
| `INHERITS` の後の複数のクラス | Net Express 4.0（レベル 12） | 一つのクラス |

## レベル 78 の定数

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-NO PIC X(4).
       78 MAX-LEN VALUE (2 + 3) * 4.
       78 CODE-LEN VALUE SIZE OF CODE-NO.
       PROCEDURE DIVISION.
           DISPLAY MAX-LEN " " CODE-LEN
           STOP RUN.
```

```sh
cobaltite check --strict --dialect MF:VC-2.3 SIZES.cbl
```

```
… (: … (MFLEVEL 18) does not have this …, which came with 20.
… SIZE: … (MFLEVEL 18) does not have this …, which came with 20.
```

- **お使いのコンパイラがこのプログラムを受け付けるなら、** 設定した版が古すぎます。お使いの版を `cobaltite.toml` かコマンドラインで設定してください：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-5.0"
strict = true
rules = ["MF"]
```

```sh
cobaltite check --project . SIZES.cbl
cobaltite run --project . SIZES.cbl
cobaltite check --strict --dialect MF:VC-5.0 --rules MF SIZES.cbl
cobaltite run --strict --dialect MF:VC-5.0 --rules MF SIZES.cbl
```

  5.0 では `run`、`compile`、`java` に `rules` か `--rules` が必要です。[下](#記憶域の規則がわからない版)を見てください。

- **版が正しいなら、** そのコンパイラにはこの形がありません。括弧の中をそれぞれ別の定数にし、`SIZE OF` は `LENGTH OF` と書いてください。二つの行の代わりに次の行を書けば、どの版でも同じ値になります：

```cobol
       78 PART-LEN VALUE 2 + 3.
       78 MAX-LEN VALUE PART-LEN * 4.
       78 CODE-LEN VALUE LENGTH OF CODE-NO.
```

- **括弧を取るだけにしないでください。** 演算子は左から右へ計算されるので、`4 * 2 + 3` は `4 * (2 + 3)` と同じではありません。
- **何も報告させないときは、** `--strict` を外すか `strict = false` と書きます。その版のコンパイラがプログラムを拒否するかもしれないことは、もう知らされません。

## 記憶域の規則がわからない版

**2.1 より前と 3.0 から 7.0 では、厳格モードかどうかにかかわらず、`run`、`compile`、`java` はデータの格納方法も尋ねます。`[source]` に `rules = ["MF"]` と書くか、`--rules MF` を付けてください。** ないときは次のメッセージを出して止まり、`check` は同じメッセージを警告として出します：

```
The storage rules of … are not known: give them with …
```

- 2.1 から 2.3 Update 2 と 8.0 から 12.0 では記憶域のページを読んであるので必要ありません。版を付けないときも必要ありません。そこでは `rules = ["MF"]` と `--rules MF` は何も変えないので、残しておいてかまいません。
- **この選択の意味：** データは `MF` の規則、つまり 11.0 の規則で置かれます。用途ごとのバイト数、符号、境界調整です。お使いの版が同じかどうかは誰も確かめていません。違う場合、ファイルのレコード、集団項目、ほかのプログラムに渡すデータのバイトが、お使いのコンパイラと異なることがあります。
- お使いの版の格納方法が違うとわかっているときは、`MF` の代わりに自分の[規則ファイル](../execution/semantic-rules.md)を指定してください。
- `rules` と `--rules` は、厳格モードが報告する内容を変えません。
