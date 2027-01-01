# 実行の状態が拒否されるとき（Micro Focus）

`STOP RUN` または `GOBACK` の `GIVING` か `RETURNING` の後の項目を Cobaltite が拒否するとき、何を直し、何を設定するか。また、[Micro Focus の実行時エラーは 255 で終わり](#a-run-time-error-ends-with-255)、3 ではなくなりました。

関連：[GIVING の後に書けるもの、その根拠](../dialects/compatibility/execution.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [文書の目次](../README.md#文書の目次)

**実行の状態には `COMP-5` の項目が必要です。普通は `PIC S9(9) COMP-5` で、Visual COBOL 3.0 からは `RETURN-CODE` と同じ大きさです。** マニュアルは "the type and usage that is expected by the operating system" を求めており（HRLHLHPDFC06）、ほかの項目からシステムが何を受け取るかは述べていません。

影響を受けるもの：

- どのプログラムでも `STOP RUN GIVING`。
- 最初に実行されるプログラムの `GOBACK GIVING` と、`EXITPROGRAM"GOBACK"` があるときのそのプログラムの `EXIT PROGRAM GIVING`。
- 影響を受けないもの：ほかのプログラムから呼び出されたプログラムの `GOBACK GIVING` と `EXIT PROGRAM GIVING`、整数、どの大きさの `RETURN-CODE` も、`GIVING` のない文、それに [`cobaltite test`](../execution/mfunit.md) のテスト ケースが返すもの。テスト ランナーが呼び出すからです。
- `run` とコンパイルしたプログラムでは、内容の分からない項目は状態になりません。たとえば標識変数なしに NULL を受け取った後の項目です（[OpenESQL](input/openesql.md#null-without-an-indicator)、UNSAFE_NULL=YES の [Pro\*COBOL](input/sqlca.md#数値とテキストの結果が変わるプログラム)）。それを返すところで、メッセージとともに実行が終わり、状態は 3 です。

何も実行されません。`run`、`compile`、Java に翻訳したプログラムは、最初の文の前にメッセージを出します。実行が決して達しない `GOBACK GIVING` も同じで、最初に実行されるプログラムを止めます。`X(1:N)` のように計算で決まる長さだけは、その文に達したときに比べます。

そのソースをまったく実行できないとき（`STOP RUN` の場合と、`compile` のすべての場合）、終了コードは 1 です。最初に実行されるプログラムとしてだけ拒否するとき、`run` と Java の終了コードは 3 です。

<a id="from-the-message-to-the-remedy"></a>
## メッセージから対処へ

| メッセージにあるもの | 理由 | すること |
| --- | --- | --- |
| `… after GIVING as the status of the run, as it is not COMP-5`（`UCA041`） | 項目が `COMP`、`COMP-3`、`DISPLAY`、集団項目、文字、または項目の一部 | [COMP-5 の項目か RETURN-CODE を使う](#the-item-is-not-comp-5)、または [`UCA041` を受け入れる](#accept-the-point) |
| `… as it is not an integer`（`UCA041`） | `COMP-5` の項目の `PICTURE` に小数部か `P` がある | 整数を使う。対処は 1 行目と同じ |
| `… as it is not COMP-5 and cannot be moved to a number` | 項目がポインターかアドレス | 数字を渡す |
| `… and a program which called this one can only get … bytes`（`UCA041`） | 項目が `COMP-5` ではなく、状態の大きさだがアドレスの大きさではない | 対処は 1 行目と同じ。受け入れると状態になるが、このプログラムを呼び出したプログラムは受け取れない |
| `… has to have the … bytes of the status of the run` | 項目が状態より長いか短い | [PICTURE か指令を直す](#the-item-has-another-size) |
| `… does not fit in the … bytes of the status of the run` | 整数が大きすぎる | もっと小さい整数にする |
| `… has to have the … bytes of the system area` | 項目がアドレスより長いか短く、状態にも合わない | [PICTURE を直す](#the-item-has-another-size) |

<a id="the-item-is-not-comp-5"></a>
## 項目が COMP-5 ではない

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
not supported: RC after GIVING as the status of the run, as it is not COMP-5 (UCA041 …)
```

- **対処 1：** 項目を `01 RC PIC S9(9) COMP-5 VALUE 4.` と記述します。
- **対処 2：** 項目はそのままにして、数字を `RETURN-CODE` に入れます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           MOVE RC TO RETURN-CODE
           GOBACK.
       END PROGRAM JOB.
```

<a id="the-item-has-another-size"></a>
## 項目の大きさが違う

**大きさはリリースによって違います（`--dialect MF:VC-2.3`）。** `MF` だけなら最新のリリースです。

| リリース | 項目の大きさ |
| --- | --- |
| Visual COBOL 3.0 以降 | `RETURN-CODE` の大きさ。指令 `RTNCODE-SIZE` が決め、2、4（`NOP64` での既定）、8 バイト。IBM の方言は 2 を、`P64` は 8 を設定する |
| 3.0 より前、Server Express、Net Express | `RTNCODE-SIZE` に関係なく 4 バイト。アドレスが 8 バイトのとき（`P64`）は 8 バイトでもよい |

**64 ビットの UNIX では Micro Focus の既定は `P64` なので、そこでの大きさは 8 バイトです**（[証拠](../../evidence/micro-focus.md#mf-p64-default)）。このようなプログラムでは、[規則ファイル](copybooks.md#プラットフォームを設定する)に `platform = "unix"` を書きます（[何が変わるか](directives.md#ポインターと-return-code-の大きさ)）。同じプラットフォームでは、レベル 16 以降と `MF` だけのときにプログラム名の既定が `CASE` になります（[プログラム名](program-names.md#the-default-on-unix)）。

```cobol
      $SET RTNCODE-SIZE"2"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP-5 VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)
```

- **対処：** 2 バイトなら `PIC S9(4) COMP-5`、4 バイトなら `PIC S9(9) COMP-5`、8 バイトなら `PIC S9(18) COMP-5` にするか、別の `RTNCODE-SIZE` を使います。
- ほかのプログラムから呼び出されたプログラムが返す項目の大きさは、`RTNCODE-SIZE` に関係なく、アドレスの大きさ、つまり 4 か 8 バイトです。1 つのプログラムを両方の形で使い、二つの大きさが違うときは、`RETURN-CODE` を使ってください。

<a id="in-a-test-suite"></a>
## テスト スイートの場合

**`cobaltite test` はスイートを呼び出すので、そこでは `GOBACK GIVING` や `EXIT PROGRAM GIVING` の後の項目は `COMP-5` でなくてもかまいません。** テスト ケースの戻りコードは、その項目を数字に `MOVE` した値です。

次の 2 つは、今もスイート全体を拒否します。

- 大きさがアドレス（4 または 8 バイト）と違う項目。`RTNCODE-SIZE` が何であっても同じです。
- `COMP-5` でない項目の `STOP RUN GIVING`（`UCA041`）。

スイートの結果が、以前の Cobaltite と違うことがあります。

| テスト ケースの中 | 以前 | 今 |
| --- | --- | --- |
| `EXIT PROGRAM` | 次の文へ進む。ただし `--compiled` と `--java` では違う | テスト ケースを終える |
| 小数部のある項目の `GOBACK GIVING`（`PIC S9(7)V99 COMP-5` の 5.99） | そのバイト、599 | 整数部、5 |
| `COMP-5` でない項目の `GOBACK GIVING` | バイトを `COMP-5` の数値として | その数値 |

```cobol
       PROGRAM-ID. SUITE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           GOBACK.
       ENTRY "MFUT_CODE".
           EXIT PROGRAM GIVING RC.
           DISPLAY "not reached".
       END PROGRAM SUITE.
```

```
MFUT_CODE: failed
  RETURN-CODE 4
```

<a id="the-exit-status-of-a-translated-java-program"></a>
## Java に翻訳したプログラムの終了コード

**どの方言でも、翻訳したプログラムは `cobaltite run` と同じ終了コードで終わります。** 影響を受けるのは、呼び出されたプログラムが 0 でない `RETURN-CODE` を持って `STOP RUN` で実行を終える Java プログラムです。

| 呼び出されたプログラムの中 | 以前の Cobaltite が翻訳した Java | 今 |
| --- | --- | --- |
| `MOVE 4 TO RETURN-CODE` と `STOP RUN` | 終了コードが 0 のことがある | 4 |

プログラムを翻訳し直し、それを起動するスクリプトを確かめてください。0 を成功とみなしていたステップは、今はこのコードを受け取ります。仕組みは [java.md](../translation/java.md) にあります。

<a id="a-translated-java-program-with-a-record-without-storage-or-external-numbers"></a>
## Java に翻訳したプログラムの記憶域のないレコードと EXTERNAL の数値項目

**次の 2 つの場合に、Java プログラムは `cobaltite run` と同じ動作をします。以前は違っていました。** プログラムを翻訳し直してください。IBM と Micro Focus が対象です。

| プログラムの中 | 以前の Cobaltite が翻訳した Java | 今、`run` と同じ | すること |
| --- | --- | --- | --- |
| `LINKAGE SECTION` のレコードに `SET ADDRESS OF ... TO NULL` を行った後、`CALL` でそれを渡し、呼び出されたプログラムはそのパラメータを使わない | `CALL` を実行した | 実行が `CALL` で終わる：`L is used, but it has no address` | `CALL` の前にレコードにアドレスを与えるか、その引数を外す |
| 何も設定していない `EXTERNAL` のレコードの数値項目に対する `DISPLAY`、`ACCEPT`、`INSPECT` | 実行が終わった | 文字をそのまま使う | 何もしなくてよい |

<a id="external-records-and-record-areas-of-micro-focus-without-a-value"></a>
## Micro Focus の値のない EXTERNAL レコードとファイルのレコード領域

**`WORKING-STORAGE SECTION` の `EXTERNAL` レコードは、何も設定されていなければ `LOW-VALUES` ではなく空白で始まります。ファイルのレコード領域も同じで、`EXTERNAL` のファイルと整列用ファイル（`SD`）も含みます。** `VALUE` のないほかのデータと同じく `DEFAULTBYTE` のバイトを持ち、`cobaltite run`、コンパイルしたプログラム、Java のどれでも同じです。影響を受けるのは、設定する前にこのようなレコードを使うか、一部だけを設定したレコードを書き出す Micro Focus のプログラムです。コンパイルと翻訳をやり直してください。

これらのレコードのオブジェクト参照は、これまでどおり null です。ポインターはほかのレコードのものと同じく `DEFAULTBYTE` のバイトを持つので、既定では `NULL` ではありません。

| プログラムの中 | 以前の Cobaltite | 今 | すること |
| --- | --- | --- | --- |
| このようなレコードの `05 P POINTER` を、何も設定しないうちに `IF P = NULL` で調べる | 真 | 偽 | 最初に実行されるプログラムで `SET P TO NULL` とする |
| `01 STATE EXTERNAL PIC X(4)` があり、最初の呼び出しかどうかを `IF STATE = LOW-VALUES` で調べる | 真 | 偽 | `STATE = SPACES` で調べるか、`DEFAULTBYTE"0"` を設定する |
| `01 COUNTS EXTERNAL` に `05 C1 PIC 9(4) COMP-5` があり、`DISPLAY C1` を行う | 00000 | 08224 | 最初に実行されるプログラムで `MOVE 0 TO C1` を行うか、`DEFAULTBYTE"0"` を設定する |
| `MOVE "ABCD" TO NAME-OF` と `WRITE R` を行い、`R` の別の項目 `REST` には何も設定しない | ファイルの `REST` は `X"00"` | ファイルの `REST` は空白 | ファイルを読む側が以前の値を必要とするなら `MOVE LOW-VALUES TO REST` を行うか、`DEFAULTBYTE"0"` を設定する |
| 同じことを `ORGANIZATION LINE SEQUENTIAL` のファイルで行う | `REST` の 1 バイトごとに、ファイルでは `X"0000"` | `REST` がレコードの終わりにあれば、終わりの空白は書かれないので何も書かれない。後に別の項目があれば空白 | 同じ |
| 空のファイルの `READ` で `AT END` になった後、そのレコード `R` を `IF R = LOW-VALUES` で調べる | 真 | 偽 | ファイル状態を調べるか、`AT END` で設定するスイッチを使う。ファイルの終わりの後のレコードの内容は当てにできない |

プログラムの前に `$SET DEFAULTBYTE"0"` を書くと以前の値になります。そのプログラムの `VALUE` のないほかのデータにも効きます。`CHARSET"EBCDIC"` のように `DEFAULTBYTE"0"` を設定する方言や指令では変わりません。

## より短い EXTERNAL レコードを再定義するレコード

**Micro Focus では、長いほうのレコードも `EXTERNAL` レコードの領域になり、そのレコードを持つすべてのプログラムに同じ長さの再定義が必要です**（HRLHLHPDF409）。ほかの方言では許されません：X3.23-1985（VI-38）、Enterprise COBOL 6.4（Language Reference の p. 226）、GnuCOBOL（cobc 3.2 で実測）。次の例では、`01 E PIC X(3) EXTERNAL` を 7 バイトのレコード `G` が再定義します。

| プログラム | 以前の Cobaltite | 現在 | すること |
| --- | --- | --- | --- |
| `MF`、どのプログラムにも `G` がある | 異常終了したり、ほかのデータを変えたりすることがあった | 動く | なし |
| `MF`、呼び出されるプログラム `S` に `G` がない | `CALL` を実行した | 実行が `CALL` で終わる：`the EXTERNAL record E has 3 bytes in S, but 7 bytes in the program before` | `S` に同じ `G` を書くか、どのプログラムでも `E` を `G` と同じ長さにする |
| ほかのすべての方言 | `MF` と同じ | 実行前に拒否：`G has 7 bytes, and cannot have more than the EXTERNAL record E, which it redefines and which has 3` | どのプログラムでも `E` を `G` と同じ長さにする |

<a id="a-run-time-error-ends-with-255"></a>
## Micro Focus の実行時エラーは 255 で終わる

**実行時エラーで終わる Micro Focus のプログラムの終了コードは 255、Windows では 32 で、Micro Focus と同じです（Server Express 2.0 の emrunt 4.2.6）。** Windows の数は Server Express のものです。その後のマニュアルには数がなく、Cobaltite は同じ数を使います。`cobaltite run`、コンパイルしたプログラム、Java のどれも同じです。影響を受けるのは、このようなプログラムの後で 3 を調べるスクリプトです。プログラムをコンパイルし直し、翻訳し直してください。以前に作ったものは 3 のままです。

| 実行の終わり方 | 以前 | 現在 |
| --- | --- | --- |
| 実行時エラー：エラー 163、プログラムがない、渡されていないパラメータ、戻る前にもう一度呼び出されたプログラム、ゼロ除算（`CHECKDIV"OSVS"` など）、項目の範囲外の添え字や部分参照、`FILE STATUS` のないファイルのエラー、終わりのない `PERFORM` や呼び出し、書けない出力（Java ではまだで、何も伝えずに失われる）、読めない入力 | 3 | 255。Windows か、規則に `platform = "windows"` があるときは 32 |
| 実行を終わらせるほかのすべて：`not supported`、`not yet:`、内容が分からないもの、`NOBOUND` のときの添え字（`CALL` か `SET ADDRESS` が与えた記憶域の外に出るときだけ 255）、入力の記述に足りないもの。まだ対応していないものとして、NULL のポインターの `CALL`、関数の誤った引数、クラスライブラリーと `INVOKE` のエラー | 3 | 3 |
| 何も実行していない：入力の記述、メッセージ制御システム、設定がないか誤っている | 3 | 3 |
| ほかの方言のプログラムを起動した | 3 | 3 |

両方を区別するスクリプト：

```sh
cobaltite run --dialect mf pay.cbl
case $? in
  0) echo "done" ;;
  255) echo "run-time error" ;;
  3) echo "stopped by Cobaltite, or before the run" ;;
  *) echo "the program gave a return code" ;;
esac
```

- 「0 でない」ことだけを調べるスクリプトは変更しなくてかまいません。
- **255 はほかの意味のこともあります。** `MOVE -1 TO RETURN-CODE` も 255 になり、`STOP RUN GIVING 3` は 3 になります。どちらかは [`run --json`](json.md) の `end` が `returned` か `error` で示します。
- **`ssh` は接続に失敗すると 255 で終わり**、そうでなければプログラムの終了コードを返します。区別が必要なら、相手のマシンで終了コードをファイルか出力に書いてください。
- **`xargs` は 255 で止まり**、残りのプログラムを起動しません。3 の後は続けます。続けるには、プログラムを `sh -c '… || exit 1'` で囲んでください。

<a id="the-exit-status-on-windows"></a>
## Windows での終了コード

**Windows は戻りコードの全体を受け取り、Linux と macOS は下位 8 ビットだけを残します。** `cobaltite run`、コンパイルしたプログラム、Java のどれも同じです。影響を受けるのは、Windows で `cobaltite run` かコンパイルしたプログラム（`cobaltite compile`）を起動するか、`run --json` の `exit` を読むスクリプトのうち、プログラムの戻りコードが負か 255 より大きいものです。

| プログラムの中 | Linux、macOS | Windows | 以前の Cobaltite の `run` とコンパイルしたプログラム（Windows） |
| --- | --- | --- | --- |
| `MOVE 300 TO RETURN-CODE` | 44 | 300 | 44 |
| `MOVE 256 TO RETURN-CODE` | 0 | 256 | 0 |
| `MOVE -1 TO RETURN-CODE` | 255 | -1 | 255 |

数の全体を受け取るには、プログラムをコンパイルし直してください。終了コードをこのような数と比べるスクリプトを確認してください。0 から 255 の戻りコードはどのシステムでも同じなので、この範囲を使ってください。

<a id="accept-the-point"></a>
## この点を受け入れる

**レベル `unguaranteed` では、項目を `COMP-5` の項目に `MOVE` した結果が状態になり、警告が出ます。** Micro Focus のコンパイラが同じ動作をする保証はありません。1 つのコマンドだけなら次のように書きます。

```
cobaltite run --dialect MF --unspecified UCA041=unguaranteed JOB.cbl
```

プロジェクト全体なら `cobaltite.toml` に書きます。

```toml
[unspecified]
rules = { UCA041 = "unguaranteed" }
```

`measured` では受け入れられません。Micro Focus には測定してよい情報源がないからです。詳しくは[設定](../unspecified-behaviour.md#設定)を見てください。
