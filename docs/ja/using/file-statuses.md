# 変わった Micro Focus のファイル状態

Micro Focus のプログラムが古い版の Cobaltite と違うファイル状態を受け取るとき、または `OPEN` や `REWRITE` で止まるときに知っておくこと。

関連：[マニュアルが決めていない点](../unspecified-behaviour.md#登録済みの点) · [数](numbers.md) · [すべての文書](../README.md)

**読み取り専用のファイル、存在しないフォルダー、ファイルの終わりの不完全なレコードは、マニュアルどおりの状態になります。** `run`、コンパイルしたプログラム、Java で同じで、方言 `MF` とその各版が対象です。ほかの方言は、読み取り専用でマウントしたファイルシステムを除いて変わりません。

## 影響を受けるプログラム

| 状況 | 古い版 | 現在 |
| --- | --- | --- |
| 読み取り専用の、または読み取り専用でマウントしたファイルシステムにある索引ファイルや相対ファイルの `OPEN I-O` または `EXTEND` | 00 になり、変更は `CLOSE` で失われた | 37（HRLHLPDF613U907） |
| 読み取り専用でマウントしたファイルシステムでの `OPEN OUTPUT` やファイルを作る `OPEN`、順ファイルの `I-O` と `EXTEND` | 30 | 37（すべての方言） |
| 存在しないフォルダーでの `OPEN OUTPUT`、またはファイルを作る `I-O` や `EXTEND` | 30 | 9/009（HRERRHRERR0B） |
| 全レコードが同じ長さのファイルで、短い最後のレコードの `READ` | 04 になり、レコードは使われた | 9/018：`READ` は失敗し、`INTO` は何も転記せず、レコード領域の内容はどのページも述べていないので使わないでください。次の `READ` は 46（HRLHLPDF613U908） |
| 行順ファイルの行を、より短い行で `REWRITE` | プログラムが止まった | 点 UFI009 で止まる。または状態 00（HRLHLHPDFB05） |
| 存在しないフォルダーで、`INPUT` のようにファイルを作らない `OPEN` | 35 | 点 UFI055 で止まる。または 35 |

- `FILE STATUS` も、そのファイルの `USE` 手続きもないプログラムは、成功でない状態で止まります。
- `if st = "30"` や `if st = "04"` のような判定では、これらの場合を見つけられなくなります。
- `SORT USING` と `MERGE USING` も同じようにファイルを読みます。
- `R` を付けた `INDD` のファイルからの `ACCEPT` も同じように読みます。最後のレコードが短すぎると、実行は `failed with the status 9/018` で終わります。以前の版では項目の残りを空白で埋めていました。

## 9 で始まる状態

最初のバイトは文字 `9`、2 番目のバイトは 2 進数です。`9/009` は `9` と値 9 のバイトなので、状態を `DISPLAY` しても数字は見えません。次のプログラムはそれを表示します。

```cobol
       identification division.
       program-id. opens.
       environment division.
       input-output section.
       file-control.
           select f assign to "reports/today.dat" file status is st.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       working-storage section.
       01 st.
          03 st-1       pic x.
          03 st-2       pic x.
          03 st-number redefines st-2 pic x comp-x.
       01 shown         pic 999.
       procedure division.
           open output f
           if st-1 = "9"
              move st-number to shown
              display "status 9/" shown
           else
              display "status " st
           end-if
           goback.
```

フォルダー `reports` がなければ、`status 9/009` と表示します。

何をするか：

- **9/009**：実行の前にフォルダーを作ります。
- **37**：ファイルを書き込み可能にします。読むだけのプログラムなら `INPUT` で開くこともできます。
- **9/018**：ファイルの長さがレコード長の倍数ではありません。まず、`FD` の記述がファイルのレコードと合っているかを確かめます。行末のあるテキストには `ORGANIZATION LINE SEQUENTIAL` が必要です。

## 結果を述べるページがない場合

次の 2 点では、既定でプログラムがメッセージを出して止まり、その前に何も変更しません。`--unspecified <コード>=unguaranteed` で、警告付きで受け入れます。

| 点 | 述べられていないこと | `unguaranteed` のとき | 設定を変えないとき |
| --- | --- | --- | --- |
| UFI009 | `REWRITE` の後、長い古い行の残りがどうなるか | 行の終わりまで空白 | 行を新しいファイルに書く |
| UFI055 | 状態が 35 か 9/009 か | 35 | フォルダーを作るか、`SELECT OPTIONAL` と書く（05 になる） |

UFI009 の例です。ファイル `list.txt` には行 `open item` があります。

```cobol
       identification division.
       program-id. marks.
       environment division.
       input-output section.
       file-control.
           select f assign to "list.txt" organization line sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(10).
       procedure division.
           open i-o f
           read f
           move "done" to r
           rewrite r
           close f
           display "changed"
           goback.
```

次のように始まるメッセージで止まります。

```text
not supported: REWRITE by a shorter one of the line of the file F which was read last (UFI009 
```

この点を受け入れると `changed` と表示し、行は `done` と 5 個の空白になります。

```sh
cobaltite run --dialect MF --unspecified UFI009=unguaranteed marks.cbl
```
