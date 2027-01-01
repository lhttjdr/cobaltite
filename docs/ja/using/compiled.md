# コンパイルしたプログラムが以前と違うとき（`cobaltite compile`）

`cobaltite compile` で作ったプログラムが止まるか、以前の Cobaltite で作ったものと違うものを表示するときに知っておくことです。最後の行を除き、次のどの場合も `cobaltite run` は以前と同じで、コンパイルしたプログラムがそれと同じになりました。

関連：[コンパイルしたプログラム](../translation/native.md) · [プログラムの入力](input/README.md) · [文書の目次](../README.md#文書の目次)

| プログラム | 以前 | 現在 | 対処 |
| --- | --- | --- | --- |
| `EXEC CICS` か `EXEC DLI` があるか、最初のプログラムに `DFHCOMMAREA` があり、入力の記述なしで始めた | 最初の `EXEC` まで動いた。`EXEC` に達しなければ最後まで動き、終了コードはプログラムのものだった | 何も実行せずに終わる。終了コードは 3。実行が `EXEC` に達しない場合も同じ | [入力の記述を渡す](#入力の記述のない-cics-や-dli) |
| IBM と、Micro Focus の可変形式のファイル、装置、プロセス：レコード順の `EXTERNAL` のファイルを、あるプログラムは `ADVANCING` 付きで、別のプログラムはなしで書く | ファイルに書いた | `ADVANCING` のない `WRITE` で終わる。終了コードは 3 | [すべてのプログラムで `ADVANCING` を書く](#external-のファイルと-advancing) |
| 再帰するプログラムで、パラメーターが前の呼び出しの `LOCAL-STORAGE SECTION` にある | 内側の呼び出しが戻った後、パラメーターの値が `X'00'` になった | パラメーターの値は変わらない | 不要 |
| GnuCOBOL：アドレスのないレコードを引数にする | 終わった：`L is used, but it has no address` | cobc 3.2 と同じく、プログラムはアドレス `NULL` を受け取る | 不要 |
| 以前の Cobaltite でコンパイルしたプログラム（ランタイムのバージョン 60） | 動いた | 何も実行する前に終わる。終了状態は 3：`the program was compiled for version 60 of the runtime, which is 61`。`LOCAL-STORAGE SECTION` のないプログラムも同じ | [コンパイルし直す](#compiled-by-an-earlier-cobaltite) |

## 入力の記述のない CICS や DL/I

**プログラムは `EXEC CICS is only executed with a description of the input, which has what it gives` を出して終わります**。`EXEC DLI` でも同様です。[入力の記述](input/README.md)は環境変数で渡します：`COBALTITE_INPUT=case.toml ./program`。一緒にコンパイルしたすべてのプログラムが対象で、その実行で呼ばれないものも含みます。必要なものだけをコンパイルするか、入力の記述を渡します。

`EXEC CICS` や `DFHCOMMAREA` のあるプログラムには、その中に `[cics]` が必要です。COMMAREA を読むなら、それも書きます：

```toml
format = 1

[cics]
commarea = { value = '0012' }
```

## 行番号のないメッセージのファイル名

**プログラム全体についての `:0:0:` の付いたメッセージは、`cobaltite compile` に渡したとおりのソース名を示します**。`cobaltite run` と同じです。以前に作ったプログラムは、その完全なパスか、コピーブックの完全なパスを示しました。影響を受けるのは、エラー出力でそのパスを探すスクリプトです。プログラムをコンパイルし直し、渡したとおりの名前で探してください：

```text
sub/orders.cbl:0:0: the program needs CICS, but there is no `cics` in the description of the input
```

## EXTERNAL のファイルと ADVANCING

**実行するプログラムの一つが `ADVANCING` 付きでそのファイルに書くなら、IBM では、別のプログラムの句のない `WRITE` で実行が終わります。Micro Focus でそうなるのは、ファイルがディスク上にないか、固定形式でないプログラムがある場合だけです。**

- IBM：マニュアルがそう求めています（Enterprise COBOL 6.4 Language Reference の 474 ページ）。
- Micro Focus：すべてのプログラムがディスク上のファイルを[固定形式のレコード](files.md#advancing-のある-write-とない-write-が混在する帳票)で記述していれば、書きます。句のない `WRITE` はレコード領域だけを書きます（HRLHLHPDFC0E）。このファイルでは `UFI052` を問いません。`cobaltite run` も同じように変わりました：
  - 設定がないとき、以前に作ったプログラムはそこで止まりました。現在はファイルに書きます。
  - `UFI052=unguaranteed` を設定していたとき、以前は句のないレコードが `AFTER ADVANCING 1 LINE` と同じく新しい行に入り、警告が出ました。現在はすでにある内容のすぐ後に入り、警告は出ません。行を保つには、これらの `WRITE` すべてに `AFTER ADVANCING 1 LINE` と書いてください。プログラムが一つのソース ファイルにあれば、`check` と `lint` が [`FIL003`](files.md#どの-write-か) で示します。
- Micro Focus で、あるプログラムで可変形式のファイル、または装置やプロセス：何が書かれるかを述べたページがないので、既定では拒否します（`UFI052`）。
  - `ASSIGN TO PRINTER` のファイルには影響しません。そこでは句のない `WRITE` は `AFTER ADVANCING 1 LINE` と同じです（HRLHLHPDFC0E）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO OUTF.
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           DISPLAY "OPEN"
           WRITE R FROM "aaaa"
           CALL "S"
           WRITE R FROM "cccc"
           CLOSE F
           DISPLAY "END"
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO OUTF.
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           WRITE R FROM "bbbb" AFTER 1
           WRITE R FROM "eeee"
           GOBACK.
       END PROGRAM S.
```

`--dialect IBM` の場合：

| 結果 | 表示 |
| --- | --- |
| 現在 | `OPEN`、続いて `writing without ADVANCING to the EXTERNAL file F, which another program writes with ADVANCING` |
| 以前 | `OPEN`、`END` |

`--dialect MF` で、両方のプログラムの `OUTF` を `"OUTF"` と書くと、`OPEN` と `END` を表示します。ファイル `OUTF` の内容は次のとおりです。`<LF>` は x"0A" です：

| 結果 | バイト |
| --- | --- |
| 現在 | `aaaa<LF>bbbbeeeecccc<LF>` |
| 以前の `UFI052=unguaranteed` の場合と、現在、句のないすべての `WRITE` に `AFTER ADVANCING 1 LINE` と書いた場合 | `<LF>aaaa<LF>bbbb<LF>eeee<LF>cccc<LF>` |

**対処：** すべてのプログラムで、この句のないすべての `WRITE` に `AFTER ADVANCING 1 LINE` と書きます。IBM では、句のない `WRITE` はその意味です。

Micro Focus では、拒否されるプログラムを変えないこともできます。その場合、ファイルには以前と同じく `AFTER ADVANCING 1 LINE` として書き、警告を出します：

```
cobaltite compile --dialect MF --unspecified UFI052=unguaranteed program.cbl -o program
```

<a id="compiled-by-an-earlier-cobaltite"></a>
## 以前の Cobaltite でコンパイルしたプログラム

**以前の Cobaltite の `cobaltite compile` で作ったプログラムは、何も実行する前に終わり、終了状態は 3、メッセージは `the program was compiled for version 60 of the runtime, which is 61`**（バイナリーとそのランタイムのバージョン）。すべての方言が影響を受け、`LOCAL-STORAGE SECTION` のないプログラムも同じです：すべてのコンパイル済みプログラムに書かれるメタデータにバージョンと新しい `unset` の一覧があります。プログラムをコンパイルし直してください。
