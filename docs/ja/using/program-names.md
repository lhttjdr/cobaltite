# CALL が見つけるプログラム

`CALL` がプログラムを見つけないとき、以前の Cobaltite と違うプログラムを見つけるとき、`PROGRAM-ID` の `AS` や `CANCEL` が拒否されるときに、何を直すかを示します。

関連：[プロトタイプのために CALL が拒否されるとき](calls.md) · [自分の規則ファイル](rule-files.md) · [規則](../execution/semantic-rules.md) · [文書の目次](../README.md#文書の目次)

**影響があるのは、`PROGRAM-ID` に `AS` があるソース、内側のプログラムが自分の名前を呼び出すソース、存在しないプログラムや `MQCONN` のような実行時システムのルーチンの `SET … TO ENTRY` があるソース、そして Java では、まだ戻っていないプログラムの `CANCEL` があるソース、`entryCallback` が `INITIAL` のプログラムを呼び出すソース、同じ名前のプログラムが二つあるソース、Micro Focus では指令 `CASE` か `FOLD-CALL-NAME"LOWER"` を使うソース、またはソースファイルの名前で `CALL` や `CANCEL` をするソースだけです。** 以前の Cobaltite は `AS` を無視していました。指令 `MAPNAME` が変える名前など、`AS` のそのほかの影響は [AS の後に名前があるプログラム](calls.md#a-program-with-a-name-after-as)にあります。

| ソースにあるもの | 方言 | 以前の結果 | 今の結果 | すること |
| --- | --- | --- | --- | --- |
| `S2 AS "EXTY"` と `CALL "S2"` | すべて | そのプログラムを呼び出した | `there is no program "S2"` | [`"EXTY"` を呼び出す](calls.md#a-program-with-a-name-after-as) |
| `S2 AS "EXTY"` と `CALL "EXTY"` | すべて | プログラムが見つからず、`ON EXCEPTION` を実行した | そのプログラムを呼び出す | `CALL` が別のプログラムを指していなければ、直すものはない |
| 内側のプログラムの `AS` | GnuCOBOL 以外 | `AS` を無視した | 拒否：`AS "…" in the PROGRAM-ID of …, which is in another program and cannot have it` | [`AS` を取り除く](#as-in-a-contained-program) |
| `S2 AS "EXTY"` と別のプログラム `EXTY` があり、名前 `"EXTY"` を使う文がある | すべて | `EXTY` を呼び出した | 拒否：`there are several programs EXTY` | [どちらかの名前を変える](#as-with-the-name-of-another-program) |
| 同じ `AS` を持つ同じプログラムの写しが二つあり、`AS` の後の名前を使う文がある | すべて | プログラムが見つからず、`ON EXCEPTION` を実行した | そこで実行が止まる：`there are several programs EXTY` | [写しを一つだけコマンドに渡す](#without-as) |
| 同じ名前の二つのプログラム、または同じ名前の二つの `ENTRY` | すべて、Java で | 翻訳を拒否した | `cobaltite run` と同じく、その名前を使う文に来たときにだけ実行が止まる | [どちらかの名前を変える](#without-as) |
| 自分の名前を呼び出す内側のプログラム | すべて | [その節](#a-contained-program-which-calls-its-own-name)を参照 | | |
| 存在しないプログラムの `SET … TO ENTRY` | Micro Focus | `SET` で実行が止まった | 実行が続き、そのアドレスの `CALL` で止まる | [プログラムを加える](#set-to-entry-of-a-missing-program) |
| `MQCONN` のような実行時システムのルーチンの `SET … TO ENTRY` と、そのポインターの `CALL` | Micro Focus | `CALL` が `there was no program "MQCONN"` で実行を止めた | 実行前に警告し、`CALL` はルーチンの名前を示して実行を止める | [代わりの書き方](#set-to-entry-of-a-routine) |
| まだ戻っていないプログラムの `CANCEL` | すべて、Java で | `CANCEL` は何もしなかった | `cobaltite run` と同じく、そこで実行が止まる：`MAIN is cancelled before it came back`。IBM では、主プログラムのように動的な `CALL` で呼び出されていないプログラムはそのまま | その `CANCEL` を取り除く |
| `entryCallback` が呼び出す `INITIAL` のプログラム | Micro Focus、Java で | 呼び出しごとに前の呼び出しの値が残っていた | `cobaltite run` と同じく、呼び出しごとに初期値から始まる（HRLHLHPDFX02） | 直すものはない。値を残すには `INITIAL` を取り除く |
| `CASE` があり、`PROGRAM-ID. sub.` に引用符がなく、`ON EXCEPTION` 付きの `CALL "sub"` か `CALL "SUB"`、またはそのプログラムの `CANCEL` か `SET … TO ENTRY` がある | Micro Focus | 名前を書いたとおりに扱った | その文で `UCA082` として拒否する。それより前に `ON EXCEPTION` のない `CALL` がこの種のプログラムを見つけていれば拒否しない | [名前を引用符で囲む](#small-letters-with-case) |
| `CASE` があり、引用符のない `PROGRAM-ID. sub.` のほかに、その名前のプログラム `SUB`、ライブラリルーチン、または入力の記述の応答がある | Micro Focus | 名前を書いたとおりに扱った | その文で `UCA082` として拒否する | [名前を引用符で囲む](#small-letters-with-case) |
| `CASE` があり、実行中の `PROGRAM-ID. sub.` に引用符がなく、名前が `sub` か `SUB` の `entryCallback` に `active` か `finalize` を使う | Micro Focus | 名前を書いたとおりに扱った | その `INVOKE` で `UCA082` として拒否する。それより前に `ON EXCEPTION` のない `CALL` がこの種のプログラムを見つけていれば拒否しない | [名前を引用符で囲む](#small-letters-with-case) |
| `CASE` があり、`PROGRAM-ID. sub.` に引用符がなく、`ON EXCEPTION` のない `CALL "SUB"` がある | Micro Focus | `there is no program "SUB"` | そのプログラムを呼ぶ | 変更は不要 |
| `CASE` があり、引用符のない呼び出しプロトタイプ `f` のほかにプログラム `"f"` か `"F"` がある | Micro Focus | プロトタイプが効いた | `CALL` で `UCA082` として拒否する | [プロトタイプの名前を引用符で囲む](#small-letters-with-case) |
| `NOCASE` のファイルに `ON EXCEPTION` 付きの `CALL` があり、呼ばれる `PROGRAM-ID. sub.` が `CASE` のファイルにある | Micro Focus | `ON EXCEPTION` を実行した | その文で `UCA082` として拒否する | `PROGRAM-ID. "SUB".` と書くか、両方のファイルに同じ指令を指定する |
| `CASE` があり、`PROGRAM-ID` のないプログラムのファイル名に小文字がある（`sub.cbl` など） | Micro Focus | 名前は `SUB` だった | 名前はファイル名の書き方どおりの `sub`（HRLHLHPDFX01、HRCDRHCDIR1R） | `CALL "sub"` と書くか、`NOCASE` を使う |
| `CASE` があり、内部プログラムを大文字と小文字の違う名前で指す | Micro Focus | 見つからないか、独立したプログラムを呼んだ | 内部プログラムを呼ぶ（HRLHLHPDFX02） | 独立したプログラムの名前を変える |
| `CASE` があり、呼び出しプロトタイプが `"f"` で、文が `CALL "F"` である | Micro Focus | プロトタイプが効いた | 効かない | 大文字と小文字をそろえる |
| ファイルごとに `CASE` と `NOCASE` が違い、`ENTRY` を `CALL` する | Micro Focus | `ENTRY` のあるファイルの規則で探した | `CALL` のあるファイルの規則で探す | 両方のファイルに同じ指令を指定する |
| `CASE` のない `FOLD-CALL-NAME"LOWER"` で、`SET … TO ENTRY` の名前に大文字がある | Micro Focus | プログラムが見つかった | その文で `UCA082` として拒否する。この指令はその名前に影響しない（HRCDRHCDIR3F） | 名前を小文字で書く |
| `CASE` があり、`PROGRAM-ID. "sub".` を引用符で囲み、文が `CALL "SUB"` である | Micro Focus、`check` と `lint` | 引数を `sub` の引数と比べ、コマンドが失敗することがあった | 実行時にどのプログラムも呼び出さないので、引数については何も知らせない | [何もしない](#arguments-with-case) |
| `CASE` があり、大文字と小文字だけが違う二つのプログラム `"sub"` と `"SUB"` がある | Micro Focus、`check` と `lint` | 引数については何も知らせなかった | 実行時に呼び出すプログラムの引数と比べ、エラーになることがある | [引数を直す](#arguments-with-case) |
| `CASE` があり、`CALL` の項目に入っている名前がプログラムと大文字と小文字で違う | Micro Focus、`check`、`lint`、グラフ | 引数を比べ、コマンドが失敗することがあった | 何も知らせず、グラフでは `not-found` になる | [何もしない](#arguments-with-case) |
| `CASE` があり、一つの項目に `"sub"` と `"SUB"` が入る。または、値を再定義する表に小文字の名前がある | `check`、`lint`、グラフ。表についてはすべての方言 | 引数については何も知らせなかった | それぞれのプログラムの引数と比べ、エラーになることがある | [引数を直す](#arguments-with-case)。GnuCOBOL で表の名前と `PROGRAM-ID` の大文字と小文字が違うときは何もしない。実行時はどのプログラムも呼び出さないが、`check` はまだそれを知らない |
| `CASE` があり、`CALL` の名前がプログラムや `ENTRY` と大文字と小文字で違う | Micro Focus、`analyze` のグラフ | そこへの辺 `CALLS` があった。`"sub"` と `"SUB"` があれば両方に向かい、`ambiguous` だった | 実行時に呼び出すプログラムへの辺だけがある。なければ `not-found` | [グラフの索引を作り直す](#arguments-with-case) |
| `CASE` と `FOLD-CALL-NAME` を一緒に使う | Micro Focus | `UDI005` として拒否した | 指令のとおりに名前の大文字と小文字をそろえる（HRCDRHCDIR3F） | 変更は不要 |
| `ON EXCEPTION` のある `CALL "FOO"` で、`FOO.cbl` の最初のプログラムの `PROGRAM-ID` が別の名前である | Micro Focus | `ON EXCEPTION` を実行した | そのプログラムを呼び出す | [何もしない。またはファイルの名前を変える](#a-program-called-by-the-name-of-its-file) |
| 同じで `ON EXCEPTION` がない | Micro Focus | 実行が止まった：`there is no program "FOO"` | そのプログラムを呼び出す | 何もしない |
| 一回の実行で、一つのプログラムに `PROGRAM-ID`、ポインタ、または主プログラムとして入り、ファイルの名前でも入る | Micro Focus | ファイルの名前では何も見つからなかった | 実行が止まる：`UCA083` | [名前を一つにする](#a-program-called-by-the-name-of-its-file) |
| `PROGRAM-ID` かポインタで入ったプログラムの、ファイルの名前による `CANCEL` | Micro Focus | 何もしなかった | 実行が止まる：`UCA083` | [`PROGRAM-ID` を書くか、`CANCEL` を取り除く](#a-program-called-by-the-name-of-its-file) |
| 別々のフォルダーに二つの `FOO.cbl` があり、`CALL "FOO"` がある | Micro Focus | `ON EXCEPTION` を実行した | 実行が止まる：`there are several programs FOO` | [コマンドには一つだけ渡す](#a-program-called-by-the-name-of-its-file) |
| UNIX、`CASE`、`bar.cbl` に `PROGRAM-ID. BAR.` があり、`CALL "BAR"` と `CALL "bar"` がある | Micro Focus | `"bar"` では `ON EXCEPTION` を実行した | 二つめで実行が止まる：`UCA083` | [大文字と小文字をそろえる](#a-program-called-by-the-name-of-its-file) |
| Java で、`CALL "FOO"` の `FOO.cbl` の最初のプログラムに、パラメーターではないのにアドレスを与えられる `LINKAGE SECTION` のレコードがある | Micro Focus、Java で | `ON EXCEPTION` を実行した。または実行が止まった：`there is no program "FOO"` | 翻訳が拒否される：`not supported in Java: records of the LINKAGE SECTION which are not parameters and get an address, which each call of Micro Focus unlinks without STICKY-LINKAGE` | `cobaltite run` か、コンパイルしたプログラムを使う |
| ファイルの名前による `CALL` の引数 | Micro Focus、`check` と `lint` | 何も知らせなかった | 比べるので、エラーになることがある | 引数を直す |
| `extends` も `finding-programs` もない規則ファイル | すべて | プログラムを実行した | 内側のプログラムがあるソースを拒否する | [規則を加える](#a-rule-file-without-the-rule) |

<a id="as-in-a-contained-program"></a>
## 内側のプログラムの AS

**`AS` を書けるのは、ほかのプログラムの中にないプログラムだけです**（Micro Focus：HRLHLHPDFX02）。そのプログラムは、`AS` の後の名前で見つかります。GnuCOBOL では内側のプログラムにも `AS` を書けます。`INNER.cbl` は拒否され、何も実行されません。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "INNER"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER AS "EXTI".
       PROCEDURE DIVISION.
           DISPLAY "found"
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF INNER.cbl
```

```
AS "EXTI" in the PROGRAM-ID of INNER, which is in another program and cannot have it
```

- **直し方：** `AS "EXTI"` を取り除きます。`CALL "INNER"` はそのままです。

<a id="as-with-the-name-of-another-program"></a>
## 別のプログラムと同じ名前の AS

**あるプログラムの名前が別のプログラムの `AS` の後の名前と同じなら、その名前を使う文は実行の前に拒否されます。** 一つの実行の中で、ほかのプログラムに含まれない二つのプログラムは同じ名前を持てません（HRLHLHCLANU008）。ここでどちらを指すかを示すページもありません。名前が項目にあれば、その文に来たときに実行が止まります。`TWO.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           DISPLAY "start"
           CALL "EXTY"
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S2 AS "EXTY".
       PROCEDURE DIVISION.
           DISPLAY "S2"
           GOBACK.
       END PROGRAM S2.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTY.
       PROCEDURE DIVISION.
           DISPLAY "EXTY"
           GOBACK.
       END PROGRAM EXTY.
```

```sh
cobaltite run --dialect MF TWO.cbl
```

```
there are several programs EXTY
```

- **直し方：** プログラム `EXTY` を呼び出すには `AS "EXTY"` を取り除きます。または、どちらかに別の名前を付けます。
- 名前 `EXTY` を使う文がなければ、この二つのプログラムは拒否されません。
- Java への翻訳が拒否する文は `cobaltite run` と同じで、ほかは拒否しません。

<a id="without-as"></a>
**`AS` がなければ、同じ名前の二つのプログラムは、その名前を使う文に来たときにだけ実行を止めます。** Java でも同じです。二つのファイルが同じプログラムの写しをそれぞれ持つことがあるからです。同じ `AS` を持つ二つの写しも同じ扱いです。実行の前に、`check` がそのような文をすべて示します。

```sh
cobaltite check --json --for run,compile --dialect MF TWO.cbl
```

`TWO.cbl` の `PROGRAM-ID. S2 AS "EXTY".` を `PROGRAM-ID. EXTY.` に替えると、実行は `start` を表示して `CALL` で止まり、`check` は ID が `run.program.shared-name` の警告を出します。

```
there are several programs EXTY, so a run which gets to this statement ends there: two programs of a run which are not in others cannot have the same name (HRLHLHCLANU008)
```

- **直し方：** そのプログラムがあるファイルを一つだけコマンドに渡すか、どちらかのプログラムに別の名前を付けます。
- ほかのプログラムに含まれる二つのプログラムには、警告が別の理由を示します。一つの翻訳単位の中で同じ名前を持てないためです（HRLHLHPDFX02）。
- 二つのプログラムに同じ名前の `ENTRY` があるときも、Java を含めて同じように実行が止まります：`there are several entry points …`。

<a id="a-contained-program-which-calls-its-own-name"></a>
## 自分の名前を呼び出す内側のプログラム

**内側のプログラム `T` の `CALL "T"` が `T` 自身を見つけるかどうかは、`T` が再帰的かどうかで決まります**（HRLHLHCLANU008）。自身を見つけなければ、同じ名前の独立したプログラムを見つけるか、何も見つけません。

| 内側のプログラム | 方言 | 以前の結果 | 今の結果 | すること |
| --- | --- | --- | --- | --- |
| 再帰的で、`COMMON` がない | GnuCOBOL 以外 | 独立した `T` を呼び出したか、見つからなかった | 自分を呼び出す | 独立したプログラムを呼び出すには、それに別の名前を付ける |
| `COMMON` があり、再帰的でない | GnuCOBOL 以外 | 実行が止まった：`T is called again before it came back, but it is not RECURSIVE` | 独立した `T` を呼び出す。なければ `there is no program "T"` | 自分を呼び出すはずなら、再帰的にする |
| どちらでもない | GnuCOBOL | 独立した `T` を呼び出したか、見つからなかった | 自分を呼び出し、実行が止まる：`T is called again before it came back, but it is not RECURSIVE` | 独立したプログラムに別の名前を付ける。cobc 3.2 も内側のプログラムを呼び出す |

Micro Focus では、`LOCAL-STORAGE SECTION` のあるプログラムと、再帰的なプログラムの中のプログラムが再帰的です。`SCOPE.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "T"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       PROCEDURE DIVISION.
           ADD 1 TO N
           DISPLAY "inner " N
           IF N < 2 CALL "T" END-IF
           GOBACK.
       END PROGRAM T.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       PROCEDURE DIVISION.
           DISPLAY "separate"
           GOBACK.
       END PROGRAM T.
```

```sh
cobaltite run --dialect MF SCOPE.cbl
```

```
inner 1
inner 2
```

以前の Cobaltite は `inner 1` と `separate` を表示しました。その結果が必要なら、独立したプログラムの `PROGRAM-ID` と `T` の中の `CALL` を、`T2` のような別の名前にします。

<a id="set-to-entry-of-a-missing-program"></a>
## 存在しないプログラムの SET TO ENTRY

**Micro Focus では、存在しないプログラムの `SET … TO ENTRY` はエラー手続きのアドレスを与えます**（HRLHLHPDFC03）。`SET` の後の文は実行され、そのアドレスの `CALL` で実行が止まります。アドレスは `NULL` ではありません。`ENTRY.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       PROCEDURE DIVISION.
           SET P TO ENTRY "NOPE"
           DISPLAY "after SET"
           CALL P
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF ENTRY.cbl
```

```
after SET
P is called, but there was no program "NOPE" when SET gave it the address (HRLHLHPDFC03)
```

以前の Cobaltite は `there is no program "NOPE"` で `SET` のところで止まり、`after SET` を表示しませんでした。

- **直し方：** その名前のプログラムもコマンドに渡すか、名前を直します。

<a id="set-to-entry-of-a-routine"></a>
## 実行時システムのルーチンの SET TO ENTRY

**Micro Focus では、ポインターで実行時システムのルーチンを呼び出せません**。`MQCONN`、`CBLTDLI`、`SQLADR`、`CBLDCRPC`、`MFU_ASSERT_FAIL` などです。`SET` は `NULL` ではないアドレスを与え、その後の文は実行されます。ポインターの `CALL` で実行が止まり、`ON EXCEPTION` があっても同じです。`ROUTINE.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       01 LEN PIC S9(9) COMP VALUE 1794.
       01 PRE PIC S9(9) COMP VALUE 0.
       01 SCA PIC S9(9) COMP VALUE 0.
       PROCEDURE DIVISION.
           SET P TO ENTRY "SQLPRC"
           DISPLAY "address set"
           CALL P USING LEN PRE SCA
           DISPLAY PRE
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF --sql oracle ROUTINE.cbl
```

```
address set
P is called, but it has the address that SET ... TO ENTRY gave for "SQLPRC", a routine of the run-time system, which no pointer can call in Cobaltite
```

名前が定数なら、`run`、`test`、`compile`、`java` と、`--for run` または `compile` を付けた `check --json` が最初の文の前に警告します。`--json` では ID は `run.program.routine-address` です。名前が項目にあれば、`CALL` だけが知らせます。

```
warning: SET ... TO ENTRY "SQLPRC", a routine of the run-time system, which no pointer can call in Cobaltite. A CALL of this address ends the run
```

- **直し方：** `CALL` に名前を書きます。ここでは `CALL "SQLPRC" USING LEN PRE SCA` で、`+000000007` を表示します。このような `CALL` に必要なものと、実行できるところは下の表にあります。
- または、その名前のプログラムもコマンドに渡します。ポインターはそのアドレスを受け取ります。
- または、`run` とコンパイルしたプログラムでは、入力の記述の [`[[calls]]`](input/README.md#呼び出し) でその名前に答えます。`MFU…` のルーチンではできません。Pro\*COBOL のプログラムでは、SQLLIB のルーチンそのものが実行され、答えは使われません。`compile` はその記述を知らないので、それでも警告します。
- ポインターを設定するか比較するだけのプログラムは、最後まで実行されます。

| ルーチン | 名前による `CALL` に必要なもの | `run` | コンパイル | Java |
| --- | --- | --- | --- | --- |
| `SQLADR`、`SQLPRC` など SQLLIB のルーチン | Pro\*COBOL のプログラム：`--sql oracle` | はい | はい | はい |
| `CBLTDLI`、`AIBTDLI` | 入力の記述の [`ims`](input/README.md#ims) | はい | はい | いいえ |
| `MQCONN` など MQI の呼び出し | 入力の記述の [`[mq]`](../execution/communication.md#ibm-mq-the-mode-ibm-mq) とキューマネージャー | はい | はい | いいえ |
| `CBLDCRPC` など OpenTP1 のルーチン | 入力の記述の [`[opentp1]`](input/README.md#opentp1)（コンパイルしたプログラムは単一プロセス部分のみ） | はい | はい | いいえ |
| `MFU_ASSERT_FAIL` など単体テストのルーチン | [`cobaltite test`](../execution/mfunit.md) のテストケース | `test` | `test --compiled` | `test --java` |

`MQSUB`、`CBLDCADT`、`MFU_GET_FILE` のように、名前による `CALL` も拒否されるルーチンがあります。それらにはほかの直し方だけが役立ちます。

<a id="address-of-program"></a>
## ADDRESS OF PROGRAM

**Micro Focus の `ADDRESS OF PROGRAM` は、その名前の独立したプログラムのアドレスを返し、なければ `NULL` を返します**（HRLHLHCLANU045F012）。レベル 12（Net Express 4.0、Server Express 4.0）から使えます。`SET` の値と、`=` と `NOT =` の条件に書けます。`EVALUATE` の主体や `WHEN` の後ろ、`INITIALIZE … REPLACING PROGRAM-POINTER` の `BY` の後ろにも書けます。`ADDRESS.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       01 N PIC X(8) VALUE "RATE".
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF PROGRAM N
           IF P = NULL
               DISPLAY "no RATE"
           ELSE
               CALL P
           END-IF
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF ADDRESS.cbl
```

```
no RATE
```

```
warning: ADDRESS OF PROGRAM N: no separate program "RATE" was given, so its value is NULL (HRLHLHCLANU045F012) (reached 1 times)
```

- **この警告**は、プログラムをコマンドに渡していないために `NULL` になったことを示します。名前が定数なら最初の文の前に、項目にあれば実行の後に出ます。ID は `run.program.not-given` です。
- **見つかるもの：** ほかのプログラムに含まれないプログラムだけです。内部プログラムや `ENTRY` の名前では `NULL` になります。`SET … TO ENTRY` は `ENTRY` を見つけます。
- **そのプログラムを `CANCEL` した後**にポインターを `CALL` すると、実行が止まります（HRLHLHPDF804）。ポインターを設定し直してください。
- **名前の大文字と小文字**は `SET … TO ENTRY` と同じです。`CASE` では[小文字](#small-letters-with-case)を参照し、`FOLD-CALL-NAME"LOWER"` では名前を小文字で書いてください。
- **ルーチン：** ライブラリのルーチンや `MQCONN` のような実行時システムのルーチンでは、実行がそこで止まります。Cobaltite ではポインターで呼び出せません。
- **まだ対応せず、実行の前に拒否するもの：** `CALL` や `INVOKE` の引数、`GIVING` の後、プログラムプロトタイプ、国際文字の定数や項目（`NSYMBOL"NATIONAL"` での `N"S"` など）。Java では、条件の中で名前が項目にある場合も同じです。先に `SET` でアドレスをポインターに入れてください。

<a id="small-letters-with-case"></a>
## CASE を使うときの小文字

**`CASE` を使うときは、小文字を含むプログラム名を引用符で囲みます。** 引用符がない場合、名前は書いたとおりだとするページ（HRCDRHCDIR1R）と、大文字になるとするページ（HRLHLHCLANU005）があります。結果がこの違いで変わる文では、実行がそこで止まります。`SMALL.cbl`：

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "sub" ON EXCEPTION DISPLAY "none" END-CALL
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --dialect MF SMALL.cbl
```

```
CALL of sub, which finds the program sub only if its name is sub and not SUB: without quotation marks and with CASE no page settles which it is (HRCDRHCDIR1R, HRLHLHCLANU005); PROGRAM-ID "sub" or PROGRAM-ID "SUB" does
```

- **対処：** `PROGRAM-ID. "sub".` と `END PROGRAM "sub".` と書きます。呼び出しプロトタイプも同じです。すると `SMALL.cbl` は `sub` と `none` を表示します。
- または、大文字と小文字だけが違う名前がなければ、すべてのファイルに `FOLDCALLNAME"UPPER"` を指定します。`CALL`、`CANCEL`、`ENTRY`、`PROGRAM-ID` の名前は大文字になります。`SET … TO ENTRY` の名前は自分で大文字で書きます。
- または、大文字と小文字だけが違う名前がなければ、すべてのファイルに `NOCASE` を指定します。
- `ON EXCEPTION` のない `CALL` は、プログラムが見つかれば実行されます。もう一方の名前なら、実行はそこで終わるはずだからです。その後の文も同じ名前を使うので、大文字と小文字の違う `CALL` ではプログラムが見つかりません。
- `cobaltite check --json --for run,compile` は、これらの文を実行前に ID `run.program.letters` で知らせます。
- 書いたとおりの名前を受け入れるには、`UCA082` を `unguaranteed` にします。Java への変換はこの水準を拒否します。

<a id="arguments-with-case"></a>
### check、lint、グラフでの引数

**`check` と `lint` は、名前の大文字と小文字に従って、`CALL` の引数を実行時に呼び出すプログラムと比べます。** `LETTERS.cbl` は実行すると `none` を表示するので、`A` については何も知らせません。

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           CALL "SUB" USING A ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. "sub".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           DISPLAY L
           GOBACK.
       END PROGRAM "sub".
```

```sh
cobaltite check --dialect MF LETTERS.cbl
```

`CALL "sub"` にするとプログラムが呼び出され、コマンドは次のメッセージで失敗します。

```
SUB uses 5 bytes of L, but A has only 2 bytes
```

- `"sub"` と `"SUB"` の二つがあるときは、大文字と小文字が `CALL` と同じプログラムと比べます。
- 引用符のない `PROGRAM-ID. sub.` は、`CALL "sub"` にも `CALL "SUB"` にも当てはまります。`UCA082` を `unguaranteed` にすると名前は `sub` になり、`ON EXCEPTION` のある `CALL "SUB"` では、実行時と同じくプログラムが見つかりません。
- Micro Focus のファイルとほかの方言のファイルの間では、それぞれの名前が自分のファイルの規則に従います。`CASE` では、`CALL "sub"` は IBM のファイルの `PROGRAM-ID. SUB.` を見つけません。
- プログラムは、別のプログラムにある同じ名前の `ENTRY` より先に見つかります。これは実行時と同じで、`NOCASE` でも同じです。以前は何も知らせませんでしたが、引数をそのプログラムと比べるようになりました。
- `cobaltite analyze` のグラフも同じ規則でつなぎます。`LETTERS.cbl` には辺 `CALLS` がなく、その `CALL` の `unknown` に `not-found` があり、見つからないプログラムは `missing:SUB` です。`CALL "sub"` にすると、辺は `program:SUB` に向かいます。id は大文字です。ソースの変更は不要ですが、以前のグラフから作った索引は作り直してください。以前の下層は拒否されるので、`analyze -o` で新しく書いてください。
- 未対応：GnuCOBOL のファイルどうし、`PGMNAME(LONGMIXED)` を使う IBM のファイルどうしの名前の大文字と小文字。そこでは `check`、`lint`、グラフはどの書き方のプログラムとも比べるので、どのプログラムも受け取らない引数について知らせることがあります。
- 項目に入っている名前も、`VALUE`、`MOVE`、定数、表のどれから来ても、大文字と小文字で決まります。`LETTERS.cbl` に `01 PGM PIC X(8).` を加えると、次の文は同じメッセージを出し、`MOVE "SUB"` では何も出しません。

```cobol
           MOVE "sub" TO PGM
           CALL PGM USING A ON EXCEPTION DISPLAY "none" END-CALL
```

- `"sub"` と `"SUB"` を受け取る項目は両方のプログラムを指し、引数はそれぞれと比べます。`CAL001` は名前を書いたとおりの大文字と小文字で示します：`it can name sub`。

<a id="a-program-called-by-the-name-of-its-file"></a>
## ファイルの名前で呼び出すプログラム

**Micro Focus では、ほかに何もその名前を持たなければ、`CALL` と `CANCEL` はソースファイルの名前（拡張子を除く）も受け取ります。** その名前のプログラム、`ENTRY`、ルーチンがなく、入力の記述にも答えがない場合です。呼び出すのは、`PROGRAM-ID` が何であっても、ファイルの最初のプログラムです。`MAIN.cbl`：

```cobol
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "ORDERS" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
```

と `ORDERS.cbl`：

```cobol
       PROGRAM-ID. TAKE-ORDER.
       PROCEDURE DIVISION.
           DISPLAY "order"
           GOBACK.
```

```sh
cobaltite run --dialect MF MAIN.cbl ORDERS.cbl
```

実行すると次を表示します。

```
order
```

- 一回の実行では名前は一つです。`CALL "ORDERS"` の後の `CALL "TAKE-ORDER"` は実行を止めます。一つのファイルの二つの名前がどうなるかを、ページが定めていないためです。

```
not supported: CALL of TAKE-ORDER, the name of a program which this run has under its file name ORDERS: what two names for one file give depends on the operating system (HRLHLHPDF804); use one of the two names in every CALL and CANCEL
```

- **対処：** すべての `CALL` と `CANCEL` に同じ名前を書きます。`CANCEL` の後は、どちらの名前でも呼び出せます。
- もう一方の名前で `CANCEL` しても同じように止まります。`CALL "ORDERS"` の後の `CANCEL "TAKE-ORDER"`、また `CALL "TAKE-ORDER"` の後の `CANCEL "ORDERS"` です。ポインタによる `CALL` や主プログラムも同じです。ファイルの名前で、読み込まれていないプログラムを `CANCEL` しても何も起きません。
- 意図したプログラムでなければ、ファイルの名前を変えるか、コマンドに渡さないでください。
- UNIX ではファイルの大文字と小文字を区別し、`CASE` がなければ `CALL` の名前は大文字になります。`CALL "orders"` は `ORDERS.cbl` を見つけ、`orders.cbl` は見つけません。Windows では `CASE` のときだけ区別します。規則にプラットフォームがなければ UNIX と同じです。
- `SET … TO ENTRY` と `ADDRESS OF PROGRAM` はファイルの名前を受け取りません。コマンドで、または `IDENTIFICATION DIVISION` の前で `PROGID-INT-NAME` を指定するか、`INT`、`GNT`、`OBJ` で別の名前を与えると、ファイルは自分の名前を持ちません（[指令](directives.md#プログラムの途中の指令)）。
- 未対応：ファイルの名前による [`CHAIN`](calls.md#chain-文)（拒否します）。`CALL "FOO.int"` のような、名前の中のフォルダーと拡張子。プロジェクトの索引（`find`、`export`）と言語サーバーはファイルの名前を知りません。呼ばれていないプログラムの `ENTRY` は実行を終わらせます。`entryCallback` の `"active"` と `"finalize"` はプログラム自身の名前だけで探します。`CASE` があるとき、`SUB.cbl` の `PROGRAM-ID. sub.` と句のある `CALL "SUB"` は UCA082 です。与えられたソースはすべて読み込まれていると見なします。`CALL` の句の中身は、句が実行されない場合も実行前に調べるので、拒否されることがあります。

<a id="a-rule-file-without-the-rule"></a>
## 規則のない規則ファイル

**方言を継承しない規則ファイルで、内側のプログラムがあるソースを扱うには、`finding-programs` が必要です。** ないときは、メッセージに次の文があります。

```
there is no rule for run.finding-programs
```

- **直し方：** この規則を加えるか、方言を継承します。`"gnucobol"` では、GnuCOBOL と同じく、内側のプログラムに `AS` を書くことができ、内側のプログラムは常に自分の名前で自分を見つけます。それ以外は `"standard"` です。

```toml
[run]
finding-programs = "standard"
```
