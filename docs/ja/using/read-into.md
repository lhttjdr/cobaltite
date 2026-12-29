# `RECORD VARYING` があるときに `READ INTO` の結果が変わる場合

方言が IBM、ISO 1985、Micro Focus のプログラムで、`READ ... INTO` や `RETURN ... INTO` の結果が Cobaltite の古い版と違うときに知っておくことです。

関連：[この規則](../execution/semantic-rules.md) · [独自の規則ファイル](rule-files.md) · [すべての文書](../README.md)

**`FD` または `SD` に `RECORD VARYING` があると、`INTO` はレコードを集団項目として転記します。文字だけを移し、変換はしません。** Cobaltite の古い版は、`MOVE` と同じようにレコードの種類に従って変換していました。

## 影響を受けるプログラム

- 方言：`IBM`、`ISO:1985`、`MF`。GnuCOBOL は[下](#gnucobol)を参照。
- ファイルに `RECORD VARYING` があるもの。Micro Focus の行順ファイルではこの句に効果がないので、`INTO` は変換します。
- 結果が変わる可能性があるのは、次の二つの場合です：
  - `INTO` の後の項目が基本項目で、数字項目、編集項目、または `JUSTIFIED` 付きのとき。レコードは基本項目でも、集団項目でも、複数の記述があっても同じです。
  - レコードが数字項目または編集項目で、`INTO` の後の項目が集団項目ではないとき。
- Micro Focus の方言では、句の許す長さが `FD` に書かれたレコードより長いと、以前は実行時エラー 163 で止まることもありました。今は処理が続きます。

これはマニュアルの定めです：Enterprise COBOL 4.2 と 6.5（READ と RETURN）と X3.23-1985（VII-45）。Micro Focus では `RETURN` のページに同じ規則があり（HRLHLHPDFB04）、`READ` のページには記述がないので、規格に従います。

## 例

このプログラムは `READ` の後の `amount` の内容を表示します：

```cobol
       identification division.
       program-id. shows.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f record varying from 2 to 4.
       01 r             pic 9(4).
       working-storage section.
       01 amount        pic 9(8).
       01 amount-x redefines amount pic x(8).
       procedure division.
       main-paragraph.
           open output f.
           move 1234 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display amount-x ".".
           close f.
           stop run.
```

| 結果 | 表示 |
| --- | --- |
| 現在、集団項目の転記 | `1234    .` |
| `into-with-varying = "move"` のとき、古い版と同じ | `00001234.` |

## 対処

- レコードを変換したいときは、`INTO` を取り除き、`READ` の後に `MOVE` を書きます：`read f.` と `move r to amount.`。これはどのコンパイラーでも同じ結果になります。
- プログラムを変えずに古い結果を得るには、`--rules`、または `cobaltite.toml` の `rules` で規則ファイルを指定します。`extends` にはお使いの方言 `IBM`、`ISO1985`、`MF` を書きます。

`into.toml`：

```toml
format = 1
name = "INTO as before"
extends = ["IBM"]

[run.files]
into-with-varying = "move"
```

コマンドラインでは：

```sh
cobaltite run --rules into.toml --dialect IBM shows.cbl
```

## GnuCOBOL

**方言 `GC` では、`READ` と `RETURN` の `INTO` は、cobc 3.2 と同じく、どのファイルでもレコードの文字を転記します。** 古い版の Cobaltite は数を転記していたので、レコードが小数、符号、または `DISPLAY` 以外の用途を持つ 1 つの数字項目のとき、結果が変わります。

```cobol
       identification division.
       program-id. price.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display "into: " amount.
           move r to amount.
           display "move: " amount.
           close f.
           stop run.
```

`into: 123.00` と `move:  12.30` を表示します。古い版はどちらも 12.30 でした。符号のあるレコードや `COMP-3` のレコードはゼロになり、受取り側が `USAGE DISPLAY` の整数なら[プログラムが止まります](characters-to-numbers.md#プログラムが止まるとき)。cobc はそこで数を得られないためです。数がほしいときは、`INTO` のない `READ` の後に `MOVE` を書きます。
