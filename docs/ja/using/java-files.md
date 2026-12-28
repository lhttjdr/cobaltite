# 変換したプログラムが書いた、長さの異なるレコードの索引ファイル

Micro Focus の方言のプログラムで、Java に変換したプログラムが書いた索引ファイルを開くと 39 になるときに、何をするか。

関連：[Java への変換](../translation/java.md) · [互換性](../dialects/compatibility/README.md) · [すべての文書](../README.md)

**`run`、コンパイルしたプログラム、Java に変換したプログラムは同じ索引ファイルを書き、互いのファイルを読めます。Java のランタイムが古い形式で書いたファイルは、一度変換する必要があります。**

- 対象：`FD` に `RECORD VARYING` または `RECORDING MODE V` があり、古い `KeyedFile.java` を持つ変換後のプログラムが書いた索引ファイル。古い形式では、どのレコードも後ろに空白を補った最長の長さで、ファイルにヘッダーがありません。
- 対象外：すべてのレコードが同じ長さのファイル、順ファイル、`run` またはコンパイルしたプログラムが書いたファイル。
- 相対ファイルはそのまま読めます。古いランタイムはどのレコードも最長の長さにしたので、そのレコードを書き直すまで、`READ` はその長さを返します。

このようなファイルでは `OPEN` の `FILE STATUS` が 39 になり、エラー出力がそのファイルとこのページを示します。レコードは読み込みません。

```text
warning: f.dat is an indexed file whose records all have 6 characters, not one with records of several lengths. Older versions of the Java runtime wrote such files: docs/using/java-files.md tells how to convert it
```

`FILE STATUS` の項目がなければ、実行は続いて次のメッセージで終わります。

`opening F (f.dat) failed with the status 39`

## ファイルを変換する

1. すべてが同じ `KeyedFile.java` を持つように、プログラムを変換し直します。
2. 次のようなプログラムでファイルを複写します。古いファイルは同じ長さ（最長の長さ）のレコードとして、新しいファイルはお使いのプログラムと同じように記述します。**どちらにも、副キーを含めてプログラムのすべてのキーを書きます**。一つでも欠けると、古いファイルの `OPEN` が 39 になることがあります。
3. 古いファイルを新しいファイルに置き換えます。

```cobol
       identification division.
       program-id. convert.
       environment division.
       input-output section.
       file-control.
           select old-file assign to "old.dat"
               organization indexed access dynamic
               record key old-key
               alternate record key old-name with duplicates.
           select new-file assign to "new.dat"
               organization indexed access dynamic
               record key new-key
               alternate record key new-name with duplicates.
       data division.
       file section.
       fd old-file.
       01 old-record.
          03 old-key      pic x(2).
          03 old-name     pic x(2).
          03 filler       pic x(2).
       fd new-file record varying from 4 to 6 depending on n.
       01 new-record.
          03 new-key      pic x(2).
          03 new-name     pic x(2).
          03 filler       pic x(2).
       working-storage section.
       01 n               pic 9(4).
       01 at-end          pic x value "n".
       procedure division.
           open input old-file output new-file
           move low-values to old-name
           start old-file key >= old-name
               invalid key move "y" to at-end
           end-start
           if at-end = "n"
               read old-file next at end move "y" to at-end end-read
           end-if
           perform until at-end = "y"
               perform varying n from 6 by -1
                   until n = 4 or old-record(n:1) not = space
               end-perform
               write new-record from old-record
               read old-file next at end move "y" to at-end end-read
           end-perform
           close old-file new-file
           goback.
```

- **副キーがない場合**：二つの `alternate record key`、`start` 文、最初の `read` を囲む `if` を取り除きます。
- **`DUPLICATES` 付きの副キー**：同じ値のレコードが書かれた順のまま残るのは、古いファイルをそのキー（ここでは `old-name`）で読んだときだけです。そのようなキーが複数あるときは、順序が大切なキーで読んでください。ほかのキーでは、同じ値のレコードは複写した順になります。


古い形式はレコードの長さを持ちません。例では末尾の空白を取り除いています。末尾の空白がレコードの一部であるなら、レコードの種類などのデータから `n` を設定してください。
