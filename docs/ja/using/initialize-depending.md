# `OCCURS DEPENDING ON` のある集団項目の `INITIALIZE` の結果が変わる場合

`INITIALIZE` の結果が Cobaltite の古い版と違うとき、または今は拒否されるときに知っておくことです。

関連：[方言の版](versions.md) · [マニュアルで決まらない動作](../unspecified-behaviour.md) · [規則ファイル](rule-files.md) · [すべての文書](../README.md)

**`OCCURS DEPENDING ON` のある集団項目の `INITIALIZE` がいくつの反復を設定するか、また許されるかどうかは、方言とその版によります。** Cobaltite の古い版は常に現在の回数までの反復を設定し、どの方言でも実行していました。

## 影響を受けるプログラム

`INITIALIZE` の後の項目、またはその下位の項目に `OCCURS DEPENDING ON` があるものです：

| 方言 | `ODOSLIDE` がないとき | `ODOSLIDE` があるとき | 根拠 |
| --- | --- | --- | --- |
| 版を付けない `MF` と、7.0 以降 | ありうるすべての反復を設定する | 拒否する | HRLHLHPDF90B |
| Micro Focus の Net Express 4.0 と Server Express 4.0 SP1 から 6.0 まで | その集団への `MOVE` と同じく、現在の回数までの反復を設定する | `URR059` を受け入れない限り拒否する | HRLHLHPDF90B、lrpdf9 |
| Micro Focus の Net Express 3.1 と Server Express 2.2 まで | 拒否する | 拒否する | lrpdf9 |
| `IBM` | 集団項目は拒否する。`amount(2)` のような一つの反復は使える | – | Enterprise COBOL 6.4 Language Reference、p. 351 |
| `ISO:1985` | 拒否する | – | X3.23-1985、VI-91 |

- ほかのすべての方言は以前と同じです。
- `DEPENDING ON` の後の項目が集団の中にあれば、実行される方言では、以前と同じくすべての反復を設定します。
- 反復の回数は、すべてを設定する場合も、`OCCURS` が許す値でなければなりません：[どの値が使えるか](occurs-count.md)。
- Net Express 4.0 から 6.0 までのページには、このような項目を禁止する規則と、いくつの反復を設定するかを述べる規則の両方があります。Cobaltite は後者に従います。コンパイラーはプログラムを拒否するかもしれません。

## 例

このプログラムは、五つの反復のうち二つを使っているときに `INITIALIZE` を実行し、その後で五つすべてを表示します：

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 amounts.
          03 amount     pic 9 occurs 1 to 5 depending on used.
       procedure division.
           move "12345" to amounts.
           move 2 to used.
           initialize amounts.
           move 5 to used.
           display amounts.
           goback.
```

| 方言 | 表示 |
| --- | --- |
| `MF`、`MF:VC-11.0` | `00000` |
| `MF:VC-2.3-U2`、および Cobaltite の古い版の `MF` | `00345` |

`345` は Cobaltite が残す内容で、マニュアルは保証していません。回数を小さくすると、それを超える反復の内容は予測できません（HRLHLHPDF40F）。

次のものは実行の前に拒否します：

| 方言 | メッセージ |
| --- | --- |
| プログラムの前に `$SET ODOSLIDE` がある `MF` | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON, with ODOSLIDE (HRLHLHPDF90B)` |
| `MF:NE-3.1` と `--rules MF` | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON (ANSI X3.23-1985, VI-91, syntax rule 4, and lrpdf9 of Micro Focus)` |
| `IBM` | `INITIALIZE cannot be used for AMOUNTS, a group with an OCCURS DEPENDING ON (Enterprise COBOL, INITIALIZE statement: a variable-length item)` |
| `ISO:1985` | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON (ANSI X3.23-1985, VI-91, syntax rule 4, and lrpdf9 of Micro Focus)` |

## 対処

- 反復を一つずつ設定します：`perform varying i from 1 by 1 until i > used` の中に `move 0 to amount(i)` を書きます。これを拒否する方言はありません。Cobaltite では回数を超える内容はそのまま残りますが、コンパイラーでも同じだとは考えないでください。
- すべての反復を消すには、ループの前に回数を最大値にします。
- コンパイラーが 7.0 より古いときは、`--dialect MF:VC-2.3-U2` のように版を指定するか、`cobaltite.toml` の `dialect` で指定します。
- `ODOSLIDE` があり、版が Net Express 4.0 から 6.0 までのときは、`--unspecified URR059=unguaranteed` が警告を出して受け入れます。現在の回数までの反復を設定します。
- プログラムを変えずに古い結果を得るには、`--rules`、または `cobaltite.toml` の `rules` で規則ファイルを指定します。`IBM` と `ISO:1985` では、`extends` の後に `IBM` か `ISO1985` を書きます。`ODOSLIDE` があるときは `--unspecified URR059=unguaranteed` も必要です。

`initialize.toml`：

```toml
format = 1
name = "INITIALIZE as before"
extends = ["MF"]

[run]
initialize-depending = "as-receiver"
```
