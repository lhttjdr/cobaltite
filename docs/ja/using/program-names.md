# CALL が見つけるプログラム

`CALL` がプログラムを見つけないとき、以前の Cobaltite と違うプログラムを見つけるとき、`PROGRAM-ID` の `AS` や `CANCEL` が拒否されるときに、何を直すかを示します。

関連：[プロトタイプのために CALL が拒否されるとき](calls.md) · [自分の規則ファイル](rule-files.md) · [規則](../execution/semantic-rules.md) · [文書の目次](../README.md#文書の目次)

**影響があるのは、`PROGRAM-ID` に `AS` があるソース、内側のプログラムが自分の名前を呼び出すソース、存在しないプログラムや `MQCONN` のような実行時システムのルーチンの `SET … TO ENTRY` があるソース、そして Java では、まだ戻っていないプログラムの `CANCEL` があるソース、`entryCallback` が `INITIAL` のプログラムを呼び出すソース、同じ名前のプログラムが二つあるソース、Micro Focus では指令 `CASE` か `FOLD-CALL-NAME"LOWER"` を使うソース、ソースファイルの名前で `CALL` や `CANCEL` をするソース、複数のファイルのプログラムが同じ `PROGRAM-ID` を持つソース、または UNIX でレベル 16 以降と `MF` だけのときの既定の `CASE` が当たるソースだけです。** 以前の Cobaltite は `AS` を無視していました。指令 `MAPNAME` が変える名前など、`AS` のそのほかの影響は [AS の後に名前があるプログラム](calls.md#a-program-with-a-name-after-as)にあります。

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
| `CASE` があり、`PROGRAM-ID. sub.` に引用符がなく、`CALL "sub"`、`CANCEL "sub"`、`SET … TO ENTRY "sub"` または `ADDRESS OF PROGRAM "sub"` がある | Micro Focus | その文で実行が止まり、`UCA082` | そのプログラムを見つける | 変更は不要 |
| `CASE` があり、`PROGRAM-ID. sub.` に引用符がなく、`ON EXCEPTION` 付きの `CALL "SUB"`、`CANCEL "SUB"`、`SET … TO ENTRY "SUB"` または `ADDRESS OF PROGRAM "SUB"` がある | Micro Focus | その文で実行が止まり、`UCA082` | 見つからない：`ON EXCEPTION` を実行し、`CANCEL` は何もせず、`SET` は誤り処理のアドレスを与え、その `CALL` は `there was no program "SUB" when SET gave it the address` と告げ、`ADDRESS OF PROGRAM` は警告付きで `NULL` を与える | [同じ大文字と小文字で書くか、`NOCASE` を使う](#small-letters-with-case) |
| `CASE` があり、`PROGRAM-ID. sub.` に引用符がなく、`ON EXCEPTION` のない `CALL "sub"` または `CALL "SUB"` がある | Micro Focus | `CALL "sub"` は止まり、`CALL "SUB"` はプログラムを呼んだ | `CALL "sub"` は呼び、`CALL "SUB"` は実行を終わらせる：`there is no program "SUB"` | [同じ大文字と小文字で書くか、`NOCASE` を使う](#small-letters-with-case) |
| `CASE` または UNIX の既定で、引用符のない `PROGRAM-ID. sub.` と、定数か項目による `CHAIN "SUB"` | Micro Focus | プログラムに移った | 見つからない：`ON EXCEPTION` を実行。なければ実行が終わる：`there is no program SUB` | [同じ大文字と小文字を書くか `NOCASE`](#the-default-on-unix) |
| `CASE` があり、`PROGRAM-ID. sub.` のほかに `PROGRAM-ID "SUB"` または引用符のない `PROGRAM-ID SUB` があり、`CALL "SUB"` がある | Micro Focus | `UCA082`、または別のプログラムを呼んだ | 名前は大文字と小文字で別：`SUB` を呼ぶか、どちらも見つからない | 変更なし、または別の名前にする |
| `CASE` があり、引用符のない呼び出しプロトタイプ `f` で、`CALL "f"` または `CALL "F"` がある | Micro Focus | プログラム `"f"` のとなりで `"f"` を呼んでも、`CALL "F"` でも `UCA082` | プロトタイプの名前は一つ `f`：`CALL "f"` のときだけ効く | [同じ大文字と小文字で書くか、プロトタイプを引用符で囲む](#small-letters-with-case) |
| `FOLD-CALL-NAME"LOWER"`、`"UPPER"`、`NOCASE` または `CASE` と一緒に使い、別の呼び出しプロトタイプまたはプログラムプロトタイプがある | Micro Focus | プロトタイプの名前がプログラムの名前と違った | どちらの名前もそれぞれのファイルの規則に従い、一致する | 変更は不要 |
| `CASE`、`MAPNAME`、`PROGRAM-ID. sub-1.`、`CALL "SUB-1"` がある | Micro Focus | プログラムを呼んだ | `there is no program "SUB01"`：`MAPNAME` は `sub01` を与え、`CALL "SUB-1"` は `SUB01` を指す | `CALL "sub-1"` と書く |
| `NOCASE` のファイルに `ON EXCEPTION` のない `CALL` があり、呼ばれる `PROGRAM-ID. sub.` が `CASE` のファイルにある | Micro Focus | プログラムを呼んだ | 見つからない：`NOCASE` のファイルは `SUB` を求め、プログラムは `sub` | `PROGRAM-ID. "SUB".` と書くか、両方のファイルに同じ指令を指定する |
| `NOCASE` のファイルに `ON EXCEPTION` 付きの `CALL` があり、呼ばれる `PROGRAM-ID. sub.` が `CASE` のファイルにある | Micro Focus | `ON EXCEPTION` を実行した | `ON EXCEPTION` を実行する：`NOCASE` のファイルは `SUB` を求め、プログラムは `sub` | `PROGRAM-ID. "SUB".` と書くか、両方のファイルに同じ指令を指定する |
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
| `RATES.cbl` とその写し `RATES-OLD.cbl` のように、複数のファイルのプログラムが同じ `PROGRAM-ID` を持ち、`"RATES"` の `CALL`、`CANCEL`、`CHAIN` がある | Micro Focus | 実行が止まった：`there are several programs RATES` | `RATES.cbl` のプログラムを使う。写しが読み込まれている間は実行が止まる | [何もしない、またはそれぞれに別の `PROGRAM-ID` を付ける](#a-copy-of-a-program) |
| 同じファイルで、実行が到達しない `CALL "RATES"` がある | Micro Focus | 最後まで実行した | 見つかったプログラムについて実行の前または Java への変換で拒否するものは、すべてこの `CALL` でも拒否する。たとえば、呼び出し規約が違うとき（`UCA019`）や、Java で引数がパラメーターより短いとき | [`CALL` を直すか、`RATES.cbl` を渡さない](#a-copy-of-a-program) |
| 同じファイルで、`"RATES-OLD"` を持つ項目の `CALL` がある | Micro Focus、Java | 実行が止まった：`RATES-OLD cannot be called here` | 写しを呼び出す | 何もしない |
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
**`AS` がなければ、同じ名前の二つのプログラムは、その名前を使う文に来たときにだけ実行を止めます。** Java でも同じです。二つのファイルが同じプログラムの写しをそれぞれ持つことがあるからです。同じ `AS` を持つ二つの写しも同じ扱いです。Micro Focus の `CALL`、`CANCEL`、`CHAIN` は、その名前のファイルがあれば、そのファイルのプログラムを使います：[プログラムの写し](#a-copy-of-a-program)。実行の前に、`check` がそのような文をすべて示します。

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
- **名前の大文字と小文字**は `SET … TO ENTRY` と同じです。`CASE` では名前は書いたとおり（[小文字](#small-letters-with-case)）、`FOLD-CALL-NAME"LOWER"` では名前を小文字で書きます。`NOCASE` と `FOLD-CALL-NAME"LOWER"` では、大文字は `UCA082` の点です。
- **ルーチン：** ライブラリのルーチンや `MQCONN` のような実行時システムのルーチンでは、実行がそこで止まります。Cobaltite ではポインターで呼び出せません。
- **まだ対応せず、実行の前に拒否するもの：** `CALL` や `INVOKE` の引数、`GIVING` の後、プログラムプロトタイプ、国際文字の定数や項目（`NSYMBOL"NATIONAL"` での `N"S"` など）。Java では、条件の中で名前が項目にある場合も同じです。先に `SET` でアドレスをポインターに入れてください。

<a id="small-letters-with-case"></a>
## CASE を使うときの小文字

**`CASE` を使うとき、引用符のない `PROGRAM-ID` やプロトタイプは書いたとおりです。** `HRCDRHCDIR1R` は外部名をそのままにします。COBOL for UNIX on HP MPE/iX 5.0 のユーザーガイドの例（`user-guide-24`）は `program-id. mainprog.` を `CALL "mainprog"` で呼び、`CALL "MAINPROG"` では呼びません。`CALL "sub"` は `PROGRAM-ID. sub.` を見つけ、`CALL "SUB"` はプログラムを見つけません。`SMALL.cbl`：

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
sub
none
```

`ON EXCEPTION` のない `CALL "SUB"` は実行を終わらせます。`CAPITALS.cbl`：

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "SUB"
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
cobaltite run --dialect MF CAPITALS.cbl
```

```
there is no program "SUB"
```

```sh
cobaltite check --json --for run,compile --dialect MF SMALL.cbl
```

- **対処：** 同じ大文字と小文字で書くか、大文字と小文字だけが違う名前がなければ、すべてのファイルに `NOCASE` を指定します。`SMALL.cbl` は `CALL "sub"` で `sub` と `none` を表示し、`$SET CASE` を `$SET NOCASE` にすると `sub` と `sub` を表示します。
- `PROGRAM-ID. "sub".` と `END PROGRAM "sub".` は名前を書いたとおりの `sub` にします。`CASE` では、引用符がなくても同じです。
- `FOLD-CALL-NAME"UPPER"` または `"LOWER"` を `CASE` と一緒に使うと、`CALL`、`CANCEL`、`ENTRY`、`PROGRAM-ID` の名前は折り返され、`SET … TO ENTRY` の名前は書いたとおりです。`CASE` なしのときだけ、その `SET` の大文字を含む名前が `UCA082` の点になります。
- 内部プログラムはどの大文字と小文字でも見つかります（HRLHLHPDFX02）。
- `cobaltite check --json --for run,compile` は、`CASE` の `CALL`、`CANCEL`、`SET` には `run.program.letters` の警告を出しません。警告するのは、`NOCASE` と `FOLD-CALL-NAME"LOWER"` で `SET … TO ENTRY` または `ADDRESS OF PROGRAM` の名前に大文字があるときだけです。
- `UCA082` のどのレベルも `CASE` の文を変えません。名前は常に書いたとおりです。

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
- 引用符のない `PROGRAM-ID. sub.` は `CALL "sub"` にだけ当てはまります。`CALL "SUB"` はプログラムを見つけず、`check` は引数について何も知らせません。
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

### UNIX の既定を check、lint、グラフで

**UNIX で既定の `CASE`（`platform = "unix"`）のときは、`check` と `lint` は実行が呼ぶプログラムと `CALL` の引数を比べ、グラフも同じ辺を持ちます。** `cobaltite check --rules unix.toml SHORT.cbl` は `SUB uses 5 bytes of L, but A has only 2 bytes` で失敗します。`CALL "SUB"` では何も告げず、グラフは `not-found` です。`SHORT.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           CALL "sub" USING A
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           DISPLAY L
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite check --rules unix.toml SHORT.cbl
```

`find`、`export`、言語サーバーの検索、`lint` の規則 `SCP003` と `SCP004` は、既定でも名前の文字の区別をしません。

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
- 未対応：ファイルの名前による [`CHAIN`](calls.md#chain-文)（拒否します）。`CALL "FOO.int"` のような、名前の中のフォルダーと拡張子。プロジェクトの索引（`find`、`export`）と言語サーバーはファイルの名前を知りません。呼ばれていないプログラムの `ENTRY` は実行を終わらせます。`entryCallback` の `"active"` と `"finalize"` はプログラム自身の名前だけで探します。与えられたソースはすべて読み込まれていると見なします。`CALL` の句の中身は、句が実行されない場合も実行前に調べるので、拒否されることがあります。

<a id="a-copy-of-a-program"></a>
### プログラムの写し

**同じ `PROGRAM-ID` のプログラムが複数あるとき、Micro Focus の `CALL`、`CANCEL`、`CHAIN` は、ファイルがその名前であるものを使います。** 呼び出すときに読み込まれるプログラムは、ファイルの名前で見つかるためです（Server Express 2.0 の `prcall` 2.1.1.1）。コマンドでのファイルの順序は関係ありません。`START.cbl`：

```cobol
       PROGRAM-ID. START-RATES.
       PROCEDURE DIVISION.
           CALL "RATES"
           STOP RUN.
```

`RATES.cbl`：

```cobol
       PROGRAM-ID. RATES.
       PROCEDURE DIVISION.
           DISPLAY "rates"
           GOBACK.
```

その写し `RATES-OLD.cbl` は、同じ `PROGRAM-ID. RATES.` で `old rates` を表示します。

```sh
cobaltite run --dialect MF START.cbl RATES.cbl RATES-OLD.cbl
```

実行すると次を表示します。

```
rates
```

- 写しは、そのファイルの名前 `CALL "RATES-OLD"` で呼び出します。`CALL "RATES"` の後でも呼び出せます。
- 写しが読み込まれている間は、`CALL "RATES"` が実行を止めます。`CANCEL "RATES"` も同じです。`CALL "RATES"` の前に `CALL "RATES-OLD"` があると、`old rates` を表示して止まります。

```
not supported yet: CALL of RATES, the program of the file RATES, while this run has another program RATES, that of the file RATES-OLD: which of the two the name finds then is not followed; give each of them a PROGRAM-ID of its own
```

- **対処：** それぞれに別の `PROGRAM-ID` を付けます。ここでは `RATES-OLD.cbl` に `PROGRAM-ID. RATES-OLD.` と書きます。または、`CALL "RATES"` の前に `CANCEL "RATES-OLD"` を書きます。
- 主プログラムは最初から読み込まれています。`RATES.cbl` と同じ `PROGRAM-ID` で、ファイルの名前が違えば、`CALL "RATES"` は同じように止まります。
- `PROGRAM-ID` のないプログラムは、ファイルの名前がその名前です。その名前のファイルにあるものとして扱います。
- どれかをファイルから決められないときは、これまでどおり `there are several programs RATES` で止まります。その名前のファイルがないとき、別々のフォルダーに二つあるとき、そして、`PROGID-INT-NAME` を使う、ソースの二つめ以降のプログラムである、`RATES.old.cbl` にあるなどの理由で、どれかのプログラムにファイルの名前がないときです。
- `SET … TO ENTRY`、`ADDRESS OF PROGRAM`、`entryCallback` の `"active"` と `"finalize"`、OpenTP1 のサービスはファイルを指しません。プログラム `RATES` が二つあれば、実行を止めます。
- 見つかったプログラムについて実行の前または Java への変換で拒否するものは、実行が到達しない `CALL "RATES"` でも、`RATES.cbl` だけのときと同じくすべて拒否します。たとえば、`RATES.cbl` の呼び出し規約が 1024 で、`CALL` がそうでなければ、何も実行しません。

```
not supported: RATES has the call convention 1024, but is called with 0, by which the COBOL system may become corrupt (HRLHLHPDF804, HRLHLHDPF602)
```

- **対処：** `CALL` か `RATES.cbl` を直します。写しのほうが目的のプログラムなら、`RATES.cbl` をコマンドに渡さないでください。`RATES-OLD.cbl` がただ一つのプログラム `RATES` になります。
- `check`、`lint`、グラフは、実行と同じプログラムを使います。引数はそのパラメーターと比べるので、これまで何も示さなかったところがエラーになることがあります。

<a id="the-default-on-unix"></a>
## UNIX での既定

**UNIX では、レベル 16 以降と `MF` だけのとき、Micro Focus の既定は `CASE` です（HRCDRHCDIR1R）。** Windows とレベル 15 まででは既定は `NOCASE` です。既定をオンにするのはプラットフォームです：規則ファイルに `platform = "unix"` を書き（[プラットフォームを設定する](copybooks.md#プラットフォームを設定する)）、`--rules unix.toml` か `cobaltite.toml` の `rules = ["unix.toml"]` で指定します。ソース、コマンド行、`cobol.dir`、`cobaltite.toml`、規則ファイルのどれにも `CASE` も `NOCASE` もなければ、既定は `CASE` です。`cobaltite rules` は規則ファイルだけを示すので、`run.program-names` は `any-case` のままです（[値の出どころ](rule-files.md#値の出どころ)）。

`DEFAULT.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

`unix.toml` では `NONE` と `DONE` を、`windows.toml` では `IN S` と `DONE` を、プラットフォームなしでも `IN S` と `DONE` を示します：

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

```toml
format = 1
name = "windows-mf"
extends = ["MF"]
platform = "windows"
```

```toml
format = 1
name = "plain-mf"
extends = ["MF"]
```

```sh
cobaltite run --rules unix.toml DEFAULT.cbl
```

```sh
cobaltite run --rules windows.toml DEFAULT.cbl
```

```sh
cobaltite run --dialect MF DEFAULT.cbl
```

UNIX でレベルごとに（`--rules unix.toml`）：レベル 12 と 15 は `IN S`、レベル 16、17、18、24 と `MF` だけは `NONE` です：

```sh
cobaltite run --rules unix.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:LEVEL-24 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF DEFAULT.cbl
```

Windows とプラットフォームなしでは、どのレベルでも `IN S` のままです：

```sh
cobaltite run --rules windows.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:LEVEL-24 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF DEFAULT.cbl
cobaltite run --rules plain.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules plain.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --dialect MF:LEVEL-24 DEFAULT.cbl
```

Without a platform and with `MF` alone the same program, saved as `ALONE.cbl`, also shows `IN S` and `DONE`, with the warning which names `run.program-names`:

```sh
cobaltite run --dialect MF ALONE.cbl
```

既定に優先するものは `IN S` を示します：プログラムの前の `NOCASE`、`--directives NOCASE`、`cobaltite.toml` の `NOCASE`、`cobol.dir` の `NOCASE`、規則ファイルの `run.program-names = "any-case"`。`NOCASE.cbl`：

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

```sh
cobaltite run --rules unix.toml NOCASE.cbl
```

```sh
cobaltite run --rules unix.toml --directives NOCASE DEFAULT.cbl
```

```sh
cobaltite run --rules unix.toml --directives CASE DEFAULT.cbl
```

```toml
format = 1
name = "anycase"
extends = ["MF"]
platform = "unix"

[run]
program-names = "any-case"
```

```sh
cobaltite run --rules anycase.toml DEFAULT.cbl
```

プロジェクトの `cobaltite.toml` の `[source]` の下に `directives = ["NOCASE"]` と `rules = ["unix.toml"]` を書くと、`cobaltite run --project . PROJ.cbl` は `IN S` を示します。フォルダーの `cobol.dir` に `NOCASE` があると、`cobaltite run --rules unix.toml COBDIR.cbl` は `IN S` を示します。

プログラムの前でもプログラムの中でも `$SET CASE` は設定を変えないので受け入れられます：`INSIDE.cbl` は `unix.toml` で `A B` を示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           DISPLAY "A B"
      $SET CASE
           GOBACK.
       END PROGRAM M.
```

```sh
cobaltite run --rules unix.toml INSIDE.cbl
```

プログラムの中の `$SET NOCASE` は拒否されます：`NOCASE` をプログラムの前か外に移すか、既定のままにします（[指令](directives.md#プログラムの途中の指令)）。

### 変わるもの

`platform = "unix"`、レベル 16 以降または `MF` だけ、そして `CASE`、`NOCASE`、規則ファイルの `run.program-names` の値がないとき：

| ソース | 以前 | 今 | どうするか |
| --- | --- | --- | --- |
| 大文字と小文字の違う独立したプログラムや `ENTRY`、`ON EXCEPTION` 付き | 見つかる | フレーズを実行：`there is no program "…"` | 同じ大文字と小文字を書くか、全ファイルで `NOCASE` |
| 同じもの、フレーズなし | 見つかる | 実行が終わる：`there is no program "…"` | 同じ大文字と小文字、または `NOCASE` |
| 大文字と小文字の違う `CANCEL` | 取り消す | 何もしない | 同じ大文字と小文字、または `NOCASE` |
| 大文字と小文字の違う `SET ... TO ENTRY` | 見つかる | エラー手続きのアドレスを返す。その `CALL` は `P is called, but there was no program "…" when SET gave it the address (HRLHLHPDFC03)` で止まる | 同じ大文字と小文字、または `NOCASE` |
| 大文字と小文字の違う `WHENEVER ... DO CALL`（Pro\*COBOL） | 見つかる | `DO CALL` はフレーズなしの `CALL`：実行は `there is no program "…"` で終わる | 同じ大文字と小文字、または `NOCASE` |
| 大文字と小文字の違う呼び出しプロトタイプやプログラムの `AS` 名 | 見つかる | 書いた名前だけに数える：`CALL "F"` はプロトタイプ `f` に数えず、`pp AS "sub"` は `sub` を呼ぶ | 同じ大文字と小文字、プロトタイプに引用符、または `NOCASE` |
| `MAPNAME` と `sub-1`、`CALL "sub-1"` か `CALL "SUB-1"` | どちらも `sub-1` を見つける | `CALL "sub-1"` は `sub01` に写像されて見つかる。`CALL "SUB-1"` は `SUB01` で、`sub01` ではない：実行は `there is no program "SUB01"` で終わる | `CALL "sub-1"`、または `NOCASE` |
| `TRUNCCALLNAME"8"` と `abcdefghij` | `CASE` を書いたときと同じ | `CASE` を書いたときと同じ：`abcdefghij` の `CALL "abcdefghij"` は実行前に拒否され、`abcdefgh` だけなら `abcdefgh` を見つける | 別の名前、または `NOCASE` |
| 大文字と小文字の違う `entryCallback` の `active` と `finalize` | 大文字と小文字に関係なく真 | 書いた名前の大文字と小文字で：`sub` の `active` は `"sub"` で真、`"SUB"` で偽 | 同じ大文字と小文字、または `NOCASE` |
| 大文字と小文字の違う `CHAIN`（定数か項目） | 見つかる | 見つからない：`ON EXCEPTION` を実行。なければ実行が終わる：`there is no program …` | 同じ大文字と小文字、または `NOCASE` |
| 大文字と小文字の違う `ADDRESS OF PROGRAM` | 見つかる | NULL で、警告 `ADDRESS OF PROGRAM "SUB": no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)` | 同じ大文字と小文字、または `NOCASE` |
| 値の大文字と小文字が違う項目の `CALL` | 見つかる | 見つからない | 値を同じ大文字と小文字にするか、`NOCASE` |
| 大文字と小文字の違う、`PROGRAM-ID` のないファイル | 見つかる | 見つからない（ファイル名は書いたとおり） | 書いたとおりのファイル名、または `NOCASE` |
| 大文字と小文字だけが違う二つのプログラム | 停止：複数のプログラム | それぞれの大文字と小文字で | 何もしない、またはもっと名前を変える |
| 引用符なしの `PROGRAM-ID. sub.` と `CALL "SUB"` | 見つかる | 見つからない：`there is no program "SUB"`。`CALL "sub"` は見つかる | `CALL "sub"`、または `NOCASE` |
| `FOLD-CALL-NAME"UPPER"` と `sub` の `SET ... TO ENTRY "sub"` | 見つかる | `CALL P` で止まる：`P is called, but there was no program "sub" when SET gave it the address (HRLHLHPDFC03)` | `SET` に同じ大文字と小文字、または `NOFOLDCALLNAME` |
| `FOLD-CALL-NAME"LOWER"` と `SET ... TO ENTRY "SUB"` か `"ENT"` | `UCA082` で停止 | `CALL P` で止まる：`P is called, but there was no program "SUB" when SET gave it the address (HRLHLHPDFC03)` | `SET` に同じ大文字と小文字、または `NOFOLDCALLNAME` |
| `DIALECT"ENTCOBOL"` か `DIALECT"ANS85"` と `S` の `SET ... TO ENTRY "s"` | 見つかる | `CALL P` で止まる：`P is called, but there was no program "s" when SET gave it the address (HRLHLHPDFC03)` | `SET` に同じ大文字と小文字、または方言の後で `NOCASE` |
| 大文字と小文字の違う名前を答える入力の記述 | 答える | `CALL` はプログラムを見つけず、実行が終わる。記述がその名前を示さないので、`ON EXCEPTION` があっても同じ | 記述に大文字と小文字が同じ名前を書くか、`NOCASE` |
| プログラムの開始後の `$SET CASE` | 拒否：プログラムの前ではない | 受け入れ（何も変えない） | なし |
| プログラムの開始後の `$SET NOCASE` | 受け入れ | 拒否：`not supported: the option NOCASE, which is not before a program: its page lets it be in any $SET (HRCDRHCDIR1R), but only one before a program is done here` | `NOCASE` をプログラムの前か外に移す |

書いたとおりに実行する対処：

- 実行の全ファイルで `NOCASE` を設定する。`TWO-M.cbl` と `TWO-S.cbl`：

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.
```

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

```sh
cobaltite run --rules unix.toml TWO-M.cbl TWO-S.cbl
```

同じ二つのファイルで `$SET NOCASE` を外すと、`unix.toml` では `NONE`、なしでは `IN S` を示します。

- `PROGRAM-ID` に引用符を付け、`CALL` に同じ大文字と小文字を書く。`QSUB.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "sub"
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. "sub".
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM "sub".
```

```sh
cobaltite run --rules unix.toml QSUB.cbl
```

- `CALL` に同じ大文字と小文字を書く。`SAME.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "sub"
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --rules unix.toml SAME.cbl
```

引用符だけでは `CALL "SUB"` は `sub` を見つけません。

ほかの方言は `platform = "unix"` でも独自の規則のままです：GnuCOBOL は `NONE`、IBM と ISO 1985 は `IN S`、Micro Focus の規則を使う ACUCOBOL-GT は `NONE` を示します：

```toml
format = 1
name = "gc-unix"
extends = ["GC"]
platform = "unix"
```

```toml
format = 1
name = "ibm-unix"
extends = ["IBM"]
platform = "unix"
```

```toml
format = 1
name = "iso-unix"
extends = ["ISO1985"]
platform = "unix"
```

```sh
cobaltite run --dialect GC --rules gc-unix.toml DEFAULT.cbl
cobaltite run --dialect IBM --rules ibm-unix.toml DEFAULT.cbl
cobaltite run --dialect ISO:1985 --rules iso-unix.toml DEFAULT.cbl
cobaltite run --dialect ACU --rules unix.toml DEFAULT.cbl
```

**`CHAIN` は `CALL` と同じように名前を取ります。** 既定のとき、または `CASE` を書いたとき、`CHAIN.cbl` は `none` を二度示して実行を終えます。`CHAIN "sub"` と書くか、プログラムの前に `$SET NOCASE` を書くと `sub` を示します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC X(3) VALUE "SUB".
       PROCEDURE DIVISION.
           CHAIN "SUB" ON EXCEPTION DISPLAY "none" END-CHAIN
           CHAIN N ON EXCEPTION DISPLAY "none" END-CHAIN
           CHAIN "SUB"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --rules unix.toml CHAIN.cbl
```

```
there is no program SUB
```

**中間コード（`.int`）：** そこで `CASE` が何をするかを述べたページはありません。この指令は Generate 段階のもので（HRCDRHCDIR1R）、ベンダーのコミュニティの回答（KB 3791）は、その段階の指令は `.int` では効かないと述べています。Cobaltite は、生成されたコードと同じ名前を使います。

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
