# 何も実行しないソース

Micro Focus のプログラムが状態 0 で終わって何も表示せず、今は拒否されるとき、または `check` がプログラムがないと言うときに、何をするかを示します。

関連：[CALL が見つけるプログラム](program-names.md) · [JSON 出力](json.md) · [グラフの出力](../ai/graph-export/units.md) · [文書の目次](../README.md#文書の目次)

**Micro Focus のソースが拒否されるのは、部またはその一部がプログラムやクラスの見出しより前にあるときだけです。** 以前はそのテキストが独立したプログラムとして実行されて何もせず、後ろのプログラムは始まりませんでした。**ほかのソースは以前と同じように動き、一部には新しい警告が出ます。**

| ソースにあるもの | 方言 | 以前の結果 | 今の結果 | すること |
| --- | --- | --- | --- | --- |
| 見出しより前の `CLASS-CONTROL`、`SPECIAL-NAMES`、`REPOSITORY`、`ENVIRONMENT DIVISION`、`DATA DIVISION`、または二つ目の `IDENTIFICATION DIVISION` | Micro Focus | 状態 0 で、何も実行しない | `run`、`compile`、`java`、`check`、`lint` が状態 1 で拒否する | [そのテキストを `PROGRAM-ID` の後ろに置く](#text-before-the-program) |
| 手続き部も `END PROGRAM` もないプログラム `SHOW` と、その後ろの別のプログラム | Micro Focus | 状態 0 で、何も実行しない | 同じで、警告が出る：`SHOW has neither a PROCEDURE DIVISION nor END PROGRAM before …, so it does nothing` | 何もしないプログラムなら `END PROGRAM SHOW.` を書く。そうでなければその `PROCEDURE DIVISION` を書く |
| 手続き部がないのに別のプログラムを含むプログラム `SHOW` | Micro Focus | 状態 0 で、何も実行しない | 同じで、警告が出る：`SHOW has no PROCEDURE DIVISION, so it does nothing, and … in it is not executed` | 内側のプログラムの前に `PROCEDURE DIVISION` を書く |
| 環境部またはデータ部だけのソース、またはそれに自分の `END PROGRAM` があるもの | Micro Focus | 状態 0 で、何も実行しない | 同じで、警告が出る：`a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)` | copybook なら直すものはない。そうでなければ `PROGRAM-ID` と `PROCEDURE DIVISION` を書く |
| 最後の `END PROGRAM` の後ろの文、または `PROGRAM-ID` のない別のプログラムのテキスト | すべて | `run` は拒否し、`check` と `lint` は何も言わなかった | `check`、`lint`、`analyze` も知らせる | プログラムに `PROGRAM-ID` を書くか、テキストを消す |
| プログラムがない：空のファイル、注記だけ、データ記述項だけ | すべて | `run` は拒否し、`check`、`lint`、`analyze` は何も言わなかった | `check`、`lint`、`analyze` が警告する：`there is no program`。状態は 0 のまま | copybook なら直すものはない。copybook の拡張子（`.cpy`）を付けるか、そのフォルダーを `-I` で指定すれば、何も出ない |

最初の行のソースを実行するスクリプトは、以前は状態 0 を、今は 1 を受け取ります。ほかの行では状態は変わりません。

<a id="text-before-the-program"></a>
## プログラムの前のテキスト

**プログラムの部の順序は一つだけです：見出し部、環境部、データ部、手続き部**（HRLHLHPDF101）。`CLASS-CONTROL` は環境部の段落です（HRLHLHOOXT04）。`SHOW.cbl` は拒否されます：

```cobol
       CLASS-CONTROL.
           Account IS CLASS "account".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```sh
cobaltite run --dialect MF SHOW.cbl
```

```text
SHOW.cbl:1:8: the text before PROGRAM-ID SHOW is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101), and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04); put it behind PROGRAM-ID SHOW
```

- **対処：** メッセージのとおり、そのテキストを `PROGRAM-ID` 段落の後ろに置きます。すると `SHOW.cbl` は `shown` を表示します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       CLASS-CONTROL.
           Account IS CLASS "account".
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- `ENVIRONMENT DIVISION` と `DATA DIVISION` も同じ場所に置きます。二つ目の見出し `IDENTIFICATION DIVISION` は消します。
- 注記、指令（`$SET`、`$IF`）、`REPLACE` はプログラムの前に書けます。
- テキストが copybook にあるときは、メッセージは copybook の行を示します。

## 今もプログラムであるもの

- **見出し部がない**プログラムの名前は、ファイルの名前です（HRLHLHPDFX01）。`PROCEDURE DIVISION` とその後の文が必要で、その前にほかの部があってもかまいません。
- **手続き部がない**プログラムは何もしません（HRLHLHPDF601）。名前と `END PROGRAM` があるとき、またはファイルにそれだけがあるときは、警告は出ません。
