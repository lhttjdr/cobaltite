# `VALUE OF FILE-ID` のあるファイルの名前が変わる場合

プログラムが古い版の Cobaltite と違うファイルを読み書きし、ファイル記述項に `VALUE OF FILE-ID` がある場合は、このページを見てください。

関連：[ファイルの状態](status.md) · [書き出したファイル](written-files.md) · [すべての文書](../README.md)

**Micro Focus では、`FD` の `VALUE OF FILE-ID` がファイルの名前を決めます。`ASSIGN` に別の名前があっても同じです。** 古い版の Cobaltite はこの句を無視し、`ASSIGN` の名前を使っていました。

## 影響を受けるプログラム

- 方言 `MF`（すべての版）：同じファイルの `ASSIGN` と `VALUE OF FILE-ID` の両方に名前があるプログラム。今は `VALUE OF FILE-ID` のファイルを開きます。`check`、`run`、`compile`、`java` は警告を出します（`check.files.file-id`）。下の例では `the file REPORT-FILE has the name in its VALUE OF FILE-ID, "described.dat", and not the one in ASSIGN, "assigned.dat"` です。この句のページは、句が `ASSIGN` をオーバーライドし、コンパイラがメッセージを出すと述べています（HRLHLHPDF40S、COBCH1658）。両方の名前が同じなら警告はありません。
- 方言 `RM` で、その規則にないファイルの規則（`run.files`）を規則ファイルで補って実行する場合：`ASSIGN TO DISC` のように `ASSIGN` に装置だけがあるプログラム。以前は `SELECT` の名前でしたが、今は `VALUE OF FILE-ID` の名前になります。`ASSIGN` に名前があれば変わりません。そちらが優先します（RM/COBOL Language Reference の 107 ページ）。
- GnuCOBOL とほかの方言は変わりません。`ASSIGN` の名前が有効です。
- `SORT` の作業ファイル（`SD`）の名前は使われません。

Micro Focus では、次のプログラムは以前は動きましたが、今は拒否されます。

- 名前のない `ASSIGN TO PRINTER` と `VALUE OF FILE-ID`：`PRINTER` はプリンターを、この句はファイルを表します。
- `VALUE OF FILE-ID` の項目が宣言されていない（`DIALECT"RM"` では `PIC X(256)` とみなされ、注記 `NAM002` が出ます。この指令のあるプログラムはまだ実行できません）、英数字項目でない、または `WORKING-STORAGE SECTION` にない場合。定数が数字の場合も同じです。

名前のない `ASSIGN TO DISK` は以前は拒否されましたが、今は `VALUE OF FILE-ID` の名前で動きます（HRLHLHPDF209）。

## 例

```cobol
       identification division.
       program-id. writes.
       environment division.
       input-output section.
       file-control.
           select report-file assign to "assigned.dat".
       data division.
       file section.
       fd report-file value of file-id is "described.dat".
       01 report-line   pic x(4).
       procedure division.
           open output report-file.
           move "DONE" to report-line.
           write report-line.
           close report-file.
           goback.
```

| 方言 | 書き出すファイル |
| --- | --- |
| `MF` | `described.dat` |
| `GC`、および古い版の Cobaltite の `MF` | `assigned.dat` |

## 対処

- `ASSIGN` のファイルを使い続けるには、`FD` から `VALUE OF FILE-ID` を取り除きます。
- どの方言でも `VALUE OF FILE-ID` のファイルを使うには、`ASSIGN` にも同じ名前を書きます。
- 古い版が `ASSIGN` の名前で書き出したファイルは元の場所に残ります。プログラムで読む場合は、名前を変えてください。
- この名前は `ASSIGN` の名前と同じようにマッピングされます。変数 `dd_described.dat` で別のファイルを指定できます。
