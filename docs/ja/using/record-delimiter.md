# `RECORD DELIMITER` でプログラムが止まるとき

Micro Focus のプログラムが `UFI053` で拒否されたときに知っておくことです。

関連：[この点](../unspecified-behaviour.md) · [すべての文書](../README.md)

**`RECORD DELIMITER IS LINE-SEQUENTIAL` または `BINARY-SEQUENTIAL` でファイルの種類が変わる可能性があると、プログラムは止まります。** Cobaltite の古い版は、何も知らせずにこの句を無視していました。

## 影響を受けるプログラム

- 方言：バージョンなしの `MF`、`MF:VC-4.0` 以降のすべての版、`MF:LEVEL-19` 以降。Visual COBOL 3.0 まではこの句に効果がないので、何も変わりません。ほかの方言に影響はありません。
- ファイルが順ファイルで、`ORGANIZATION` が `SEQUENTIAL` か、書かれていないもの。
- 句の示す種類がファイルの種類と違うもの：レコード順ファイルに `LINE-SEQUENTIAL` がある場合と、指令 `SEQUENTIAL"LINE"` か `RM` で行順になったファイルに `BINARY-SEQUENTIAL` がある場合です。

プログラムは実行の前に拒否されます。ファイルを一度も開かない場合も同じです。メッセージにはファイルの名前が入ります：

```text
not supported: RECORD DELIMITER IS LINE-SEQUENTIAL of F
```

Micro Focus の 4.0 以降のページは互いに矛盾しています。句のページは、編成を指定する別の方法だとしています（HRLHLHPDF209）。RM/COBOL のこの句のページは、`DIALECT"RM"` のときだけそうなるとしています（GUID-C343BC7C）。8.0 と 11.0 の RM/COBOL のプログラムについてのページも、この指令がなければ編成を指定しないとしています（GUID-DE0AF376）。

## 例

```cobol
       identification division.
       program-id. delim.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat"
             record delimiter is line-sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       procedure division.
       main-paragraph.
           open output f.
           move "ab" to r.
           write r.
           move "c" to r.
           write r.
           close f.
           stop run.
```

| ファイルの句 | UNIX での `f.dat` |
| --- | --- |
| `record delimiter is line-sequential` | `UFI053` で拒否 |
| 同じ句で `--unspecified UFI053=unguaranteed` を指定 | `ab  c   ` |
| `organization is line sequential` | `ab` と `c` がそれぞれ 1 行 |
| `organization is record sequential` | `ab  c   ` |

## 対処

- ファイルの種類を `ORGANIZATION` で書き、`RECORD DELIMITER` を取り除きます。Micro Focus もそう勧めています（GUID-DE0AF376）。どちらが正しいかは既存のファイルで分かります。行順ファイルには改行があり、レコード順ファイルにはありません。
- プログラムを変えずに古い結果を得るには、この句の効果をなくします。プログラムは警告を出して実行されます：

```sh
cobaltite run --dialect MF --unspecified UFI053=unguaranteed delim.cbl
```

## 関連する拒否

`ORGANIZATION BINARY SEQUENTIAL` と指令 `SEQUENTIAL"ADVANCING"` を一緒に使うと、`UFI054` で拒否します。どちらに従うかを述べるページがないためです。レコード順ファイルなら `ORGANIZATION RECORD SEQUENTIAL` と書くか、`--unspecified UFI054=unguaranteed` を指定します。後者ではファイルはレコード順になります。これまで動いていたプログラムに影響はありません。
