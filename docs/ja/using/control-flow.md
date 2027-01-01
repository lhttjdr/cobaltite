# PERFORM、NOT、SET TO TRUE が思ったように動かないとき（Micro Focus）

この文書は英語版 [`docs/using/control-flow.md`](../../using/control-flow.md) の翻訳です。正式なのは英語版です。

`PERFORM`、字類条件、略記した条件、`SET` についての Micro Focus の規則のために、プログラムが予想と違う動きをするとき、または止まるときに、何を直すかを示します。

関連：[規則とそのページ](../dialects/compatibility/README.md#micro-focus-の-perform略記した条件set-to-true) · [CALL が拒否されるとき](calls.md) · [文書の目次](../README.md#文書の目次)

**`--dialect MF` では、`run`、コンパイルしたプログラム、Java のどれでも Micro Focus のページに従います。** ほかの方言には別の規則があるので、プログラムが書かれたコンパイラの方言を選んでください。`--dialect GC` でも、cobc 3.2 と同じように、外へ出た `PERFORM` は有効なまま残ります。ただし、自分自身の中でもう一度実行された `PERFORM … TIMES` の回数は、全体で一つです。`--dialect ISO:1985` は `GC` と同じです。規格がこれを定義していないためです。`--rules GC,GC+IBM` と `GC,GC+MVS` では、cobc 3.2 の `-std=ibm` と `-std=mvs` と同じように、外側の `PERFORM` を含め、[有効な範囲のどれかの終わりに来ると戻ります](#cobc--stdibm-と--stdmvs-の規則の場合)。

## 影響を受けるプログラム

| プログラムにあるもの | 動作 |
| --- | --- |
| `not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). …`、または `ALTER in a method, as …` | [`LOCAL-STORAGE` の項目で `GO TO … DEPENDING ON` を書くか、`IF` にする](#ibm-が拒否する-alter) |
| `PERFORM` の範囲の外への `GO TO` | [その `PERFORM` は有効なまま](#go-to-で-perform-の外へ出る) |
| 自分自身を実行する手続き | 動き、どの `PERFORM` も自分の場所に戻る |
| 略記した条件の `>=`、`<=`、`<>`、`EXCEEDS`、`EQUALS`、`UNEQUAL` の前の `NOT` | [`NOT` は一つの比較にだけ効く](#略記した条件の-not)。`--dialect IBM` でも同じ |
| `JUSTIFIED` の項目または編集項目への `SET … TO TRUE` | [定数を `VALUE` と同じように置く](#set-to-true)。`--dialect IBM` と `RM` でも同じ |
| 英字項目の `NUMERIC`、または数字項目と `CLASS` 句の名前 | 実行前に拒否する：[代わりに書くもの](#メッセージから直し方へ) |
| `COMP`、`COMP-5`、`COMP-X` の項目の `NUMERIC` | 実行できる。値が `PICTURE` の範囲を超えていれば、そこで止まる |

## 以前のビルドと現在の結果

次のプログラムは Cobaltite の以前のビルドで動き、現在は別の結果になるか、止まるか、または動くようになりました。コンパイルしたプログラムと Java も同じです。

| プログラム | `--dialect` | 以前 | 現在 |
| --- | --- | --- | --- |
| 自分自身を 3 段まで実行し、その後 `B` を表示する段落 | MF, GC, ISO:1985 | `B` が 2 回 | `B` が 3 回 |
| `GO TO` で外へ出た後にもう一度実行した `PERFORM`。後で制御が `GO TO` または順次実行でその終わりに来る | MF, GC, ISO:1985 | 次の段落へ進む | 外へ出た `PERFORM` の後に戻る |
| `O` が `P` を実行し、`P` が `GO TO O` で外へ出て、`O` が 2 回目に自分の終わりに来る（[例](#go-to-で作ったループの中の-perform)） | MF, GC, ISO:1985 | `PERFORM O` の後に戻る | `O` の次の段落へ進む |
| 1 回の実行の中で `GO TO` により `PERFORM` の外へ 10,000,000 回出る。大きなファイルのレコードのループなど | MF, GC, ISO:1985 | 最後まで動く。Java では数千回でスタックオーバーフローになって終わる | エラー 154 の文言で止まる。Java ではもっと早く、512 MB のスタックがいっぱいになったときに止まる |
| `PERFORM P 3 TIMES` で、`P` が呼ぶ内側のプログラムが `GLOBAL` の宣言手続きを必要とし、それが同じ `PERFORM` を実行する場合。`run` とコンパイルしたプログラム | すべて | 1 回目の後で終わる | 3 回実行される |
| `LOCAL-STORAGE SECTION` のあるプログラムが自分を呼び出し、`ALTER J TO PROCEED TO P2` で GO TO を変える | MF | 1 回の呼び出しの変更がほかの呼び出しに見えた | 各呼び出しは書かれたとおりの GO TO で始まり、内側の呼び出しの後も自分の変更を持つ |
| 同じく独立セグメント（50 以上）にある場合 | MF | 内側の呼び出しの後で変更が失われた | 変更が残る |
| メソッドの `ALTER`、2 回の `INVOKE`、`run` とコンパイルしたプログラム | MF | 変更が次の `INVOKE` まで残った | 各 `INVOKE` は書かれたとおりの GO TO で始まる。状態をオブジェクトの項目に保存する |
| `RECURSIVE` のあるプログラムかメソッドの `ALTER` | IBM | 実行できた | 実行前に拒否：`not supported: ALTER in R, which is RECURSIVE, …`。[どうするか](#ibm-が拒否する-alter) |
| 自分を際限なく呼び出す `RECURSIVE` プログラム、`LOCAL-STORAGE SECTION` のあるプログラム、またはメソッド | すべて | メモリやスタックがいっぱいになると異常終了する | 止まり、メッセージにプログラムの名前が出る |
| `IF A = 9 OR NOT >= 5 OR 3`（`A` は 5） | MF, IBM | 偽 | 真 |
| `IF A NOT >= 5 OR 3`（`A` は 5） | MF, IBM | 偽 | 真 |
| `IF A = 9 OR NOT EXCEEDS 4 OR 3`（`A` は 5）。`NOT EQUALS 5 OR 5`、`NOT UNEQUAL TO 7 OR 3`、`NOT <> 7 OR 3` も同じ | MF, IBM | 偽 | 真 |
| `SET XA TO TRUE`（`X` は `PIC X(3) JUSTIFIED`、`XA` は `VALUE "A"`） | MF, IBM, RM | `[  A]` | `[A  ]` |
| `SET E7 TO TRUE`（`E` は `PIC ZZ9`、`E7` は `VALUE "7"`） | MF, IBM, RM | `[  7]` | `[7  ]` |
| `SET EZ TO TRUE`（`E` は `PIC ZZ9`、`EZ` は `VALUE ZERO`） | MF, IBM, RM | `[  0]` で、`IF EZ` は偽 | `[000]` で、`IF EZ` は真 |
| `SET EF TO FALSE`（`E` は `PIC ZZ9`、`EF` は `VALUE 5 FALSE ZERO`） | MF, IBM, RM, GC | 拒否 | `[000]`。GC では `[  0]` |
| `SET E0 TO TRUE`（`E` は `PIC ZZ9 BLANK WHEN ZERO`、`E0` は `VALUE 0`） | MF | 空白 | 実行前に拒否（`UDT061`） |
| `IF G ALPHABETIC`（集団 `G` の長さは 0） | MF | 真 | そこで止まる（`UDT060`） |
| 二つの文の間の `$SET OLDNEXTSENTENCE` | MF | 拒否 | その後の `NEXT SENTENCE` は `CONTINUE` と同じ働き |
| プログラムの前の `OLDNEXTSENTENCE`。Java の場合で、`SEARCH` の `WHEN` の中の `NEXT SENTENCE` も含む | MF | 次の完結文へ進む | `run` やコンパイルしたプログラムと同じく、`CONTINUE` と同じ働き |
| `ADD 1 TO A`（`A` は `PIC 9(3) BLANK WHEN ZERO` なので数字編集項目、HRLHLHPDF404） | すべて | `run` は拒否し、`cobaltite check` は何も報告しない | `check` が `A is numeric-edited, so it cannot be used in arithmetic` と報告する |
| `IF N NUMERIC`（`N` は英字項目 `PIC A(2)`） | MF | 文字を調べる | 実行前に拒否（HRLHLHPDF60H） |
| `IF N IS HEX`（`HEX` は `CLASS` 句の名前、`N` は `PIC 9(2)`） | MF | 文字を調べる | 実行前に拒否（HRLHLHPDF60H） |
| `IF B NUMERIC`（`B` は `COMP`、`COMP-5`、`COMP-X`） | MF | 拒否 | 真。値が `PICTURE` の範囲を超えていれば、そこで止まる（`UDT068`） |
| `WHEN NUMERIC`、`WHEN NOT ALPHABETIC`、`WHEN IS HEX` | MF | 拒否 | `EVALUATE` の対象を調べる |
| `WHEN KANJI`、`WHEN DBCS`（その語が項目の名前である場合） | MF, IBM | 項目と比べる | 実行前に拒否する。Micro Focus（HRLHLHARES01U005）と IBM（Enterprise COBOL 6.4 Language Reference、765、769 ページ）ではこれらは予約語。項目の名前を変える |
| `WHEN JAPANESE`（その語が項目の名前である場合） | MF | 項目と比べる | 実行前に拒否する。Micro Focus ではこれは予約語（HRLHLHARES01U005）。項目の名前を変える |
| `SET YES TO FALSE`（`YES` は `VALUE "Y" FALSE "N"`） | MF, IBM, RM | 拒否 | `N` |
| Java の場合：節の続きがまだある所の `EXIT SECTION`、名前なしの `GO TO`、`"MF"` 以外の `PERFORM-TYPE` | MF | 拒否 | `run` と同じ |
| Java で：節の最後の段落にある `EXIT SECTION` を、その段落の `PERFORM`、またはその段落で終わる `PERFORM … THRU` が実行するとき | すべて | その `PERFORM` に戻る | `run` と同じく、節の後へ進む：そこで戻るのは節の `PERFORM` だけ |

1 行目、2 行目、4 行目、5 行目は `--rules GC,GC+IBM` と `GC,GC+MVS` にも当てはまります。次の行はこの二つだけのものです。

| プログラム | 以前 | 現在 |
| --- | --- | --- |
| 内側の `PERFORM` から `GO TO` で外へ出たか、内側の範囲がもっと先まで続いていて、制御が外側の `PERFORM` の終わりに来る（[例](#cobc--stdibm-と--stdmvs-の規則の場合)） | 次の段落へ進む | 外側の `PERFORM` の後に戻る |

`ADD` の行では、数字項目で計算してから結果を転記します：`ADD 1 TO N` `MOVE N TO A`。最初の `SET` で以前の結果にするには、`MOVE "A" TO X` と書きます。`NOT` では、条件を省略せずに書きます。外へ出る `PERFORM` では、[その範囲を終わらせます](#go-to-で-perform-の外へ出る)。こうすれば、長い実行でもエラー 154 になりません。

## メッセージから直し方へ

| メッセージの文 | すること |
| --- | --- |
| `PERFORM nested too deeply: 10000000 of them have not come back; …`、Java では `PERFORM or CALL nested too deeply: …` | `GO TO` で出ずに、[範囲を終わらせる](#go-to-で-perform-の外へ出る) |
| `… is called again before it came back, and there is no room for one more call: …` | プログラムが際限なく、または非常に深く自分を呼び出しています。再帰を終える条件を確かめてください。[呼び出しの深さの上限](#呼び出しの深さの上限)も参照してください |
| `not supported: SET of a condition-name of …, which has BLANK WHEN ZERO, with the numeric literal 0 (UDT061 …` | [`MOVE` にするか、この点を設定する](#set-to-true) |
| `not supported: a class condition for …, a group which has the length 0 (UDT060 …` | 集団が空でないことを先に調べる：`IF N > 0 AND G ALPHABETIC`（`N` は `DEPENDING ON` の後の項目）。Micro Focus の二つのページが矛盾しているので、設定はない |
| `N cannot have this class condition`（英字項目の `NUMERIC`） | 同じ文字を英数字項目として調べる：`IF N(1:2) NUMERIC`（`N` の長さを書く） |
| `N cannot have this class condition`（数字項目と字類名） | `NUMERIC` は数字を調べる。ほかの字類では、`N` を再定義した英数字項目を調べる |
| `not supported: … tested for the class NUMERIC, with a value which its PICTURE cannot have (UDT068 …` | 代わりに数を限度と比べる（`IF B > 9999`）か、`--unspecified UDT068=unguaranteed` で数字として受け入れる |
| `not supported: a class condition for the function which is the subject of this WHEN` | 関数の値を項目に転記し、`EVALUATE` の後にその項目を書く |
| `YES has no FALSE phrase in its VALUE clause, and cannot be set to FALSE` | その句を加える（`88 YES VALUE "Y" FALSE "N".`）か、`MOVE` にする |
| `not supported in Java: a PERFORM which comes back after the one it was executed in, with PERFORM-TYPE other than "MF"` | `cobaltite run` か `compile` で実行するか、`GO TO` で `PERFORM` の外へ出ないようにする |
| `not supported in Java yet: PERFORM-TYPE other than "MF" in a program with …` | `cobaltite run` か `compile` で実行する。`DECLARATIVES`、`ENTRY`、パラメーター付きの節があると、Java には `PERFORM-TYPE"MF"` しかない |

## GO TO で PERFORM の外へ出る

範囲の終わりが認識されるのは、最後に実行されてまだ戻っていない `PERFORM` だけです。そのため、次のプログラムで `GO TO` により `CHECK-N` の外へ出ると、`STEP-1-EXIT` の終わりは認識されません。制御は `CHECK-N` へ進み、`OK`、`CHECKED`、`BACK` が表示されます。

```cobol
       PROGRAM-ID. STEPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM STEP-1 THRU STEP-1-EXIT
           DISPLAY 'BACK'
           STOP RUN.
       STEP-1.
           PERFORM CHECK-N
           DISPLAY 'CHECKED'.
       STEP-1-EXIT.
           EXIT.
       CHECK-N.
           ADD 1 TO N
           IF N = 1 GO TO STEP-1-EXIT.
           DISPLAY 'OK'.
```

どの範囲もそれ自身で終わらせ、その後で結果を調べてください。次のプログラムは `BACK` だけを表示します。

```cobol
       PROGRAM-ID. STEPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM STEP-1 THRU STEP-1-EXIT
           DISPLAY 'BACK'
           STOP RUN.
       STEP-1.
           PERFORM CHECK-N THRU CHECK-N-EXIT
           IF N = 1 GO TO STEP-1-EXIT.
           DISPLAY 'CHECKED'.
       STEP-1-EXIT.
           EXIT.
       CHECK-N.
           ADD 1 TO N
           IF N = 1 GO TO CHECK-N-EXIT.
           DISPLAY 'OK'.
       CHECK-N-EXIT.
           EXIT.
```

### GO TO で作ったループの中の PERFORM

ここでは 1 回目に `GO TO O` で `P` の外へ出ます。2 回目の `PERFORM P` は戻りますが、`O` が終わるときに 1 回目のものがまだ有効なので、`O` の終わりは認識されません。`O` と `N` が表示され、`BACK` は表示されません。

```cobol
       PROGRAM-ID. AGAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM O
           DISPLAY 'BACK'
           STOP RUN.
       O.
           ADD 1 TO I
           PERFORM P
           DISPLAY 'O'.
       N.
           DISPLAY 'N'
           STOP RUN.
       P.
           IF I = 1 GO TO O.
```

ループは `GO TO` を使わずに書いてください。次のプログラムは `O` と `BACK` を表示します。

```cobol
       PROGRAM-ID. AGAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM O
           DISPLAY 'BACK'
           STOP RUN.
       O.
           PERFORM WITH TEST AFTER UNTIL I > 1
               ADD 1 TO I
               PERFORM P
           END-PERFORM
           DISPLAY 'O'.
       N.
           DISPLAY 'N'
           STOP RUN.
       P.
           CONTINUE.
```

### cobc -std=ibm と -std=mvs の規則の場合

`--rules GC,GC+IBM` と `GC,GC+MVS` では、有効な `PERFORM` のどれについても範囲の終わりが認識されます。制御は、そこで終わる最後の `PERFORM` の後に戻り、それより後に実行された `PERFORM` は終わります。そのため、上の最初の例は `BACK` だけを表示し、`GO TO O` のある例は `O` と `BACK` を表示します。節の終わりとその最後の段落の終わりは、別の場所です。

- `SORT` の手続きが外側の `PERFORM` の終わりに来ると、その文も一緒に終わります。同じ `SORT` をもう一度実行すると、`… is sorted again before that came to its end` で止まります。
- 内側のプログラムのために実行された `GLOBAL` の宣言手続きは、自分の `PERFORM` を持ちます。そのプログラムが呼ばれたときに有効だった `PERFORM` は、宣言手続きの中では戻りません。
- `EXIT SECTION` は節の終わりへ進み、その最後の段落の終わりには来ません。その段落の `PERFORM` はそこでは戻りません。
- `DECLARATIVES` の外への `GO TO`、`RECURSIVE`、`XML PARSE` は、`--dialect GC` と同じく、プログラムが動く前に拒否されます。

## 呼び出しの深さの上限

**呼び出しの回数に決まった上限はありません。まだ戻っていない呼び出しのために、もう 1 回分の空きがなくなると実行が終わります。** Micro Focus が上限として挙げるのは、オペレーティングシステムのスタック領域だけです（Server Express 2.0 の prlimi、4.1.2）。

| 方法 | 上限 | 増やすには |
| --- | --- | --- |
| `cobaltite run` | まだ戻っていないすべての呼び出しで 1 GiB。`LOCAL-STORAGE SECTION` のあるプログラムを再び呼び出すと、1 回ごとにその `LOCAL-STORAGE`、指標、文が保存する内容の大きさを使う | 設定はない |
| コンパイルしたプログラム | スタック。使うのは最大 1 GiB | Linux と macOS では `ulimit -s`。1 GiB まで有効で、それより大きい値や `unlimited` にしても増えない |
| コンパイルしたプログラム | 1 つのプログラムのまだ戻っていない呼び出しで、`LOCAL-STORAGE`、指標、文が保存する内容が合計 1 GiB | 設定はない |
| Java | 512 MB のスタック | 設定はない |
| Java | ヒープ。呼び出しごとの `LOCAL-STORAGE` が入る | `java -Xmx…` |

設定がない場合は、`LOCAL-STORAGE` を小さくするか、呼び出しの代わりにループを使ってください。

## 略記した条件の NOT

`NOT` は、`GREATER`、`>`、`LESS`、`<`、`EQUAL`、`=` の前でだけ演算子の一部です。別の意味にしたいときは、条件を省略せずに書いてください。

| 書き方 | 意味 |
| --- | --- |
| `A = 9 OR NOT >= 5 OR 3` | `A = 9 OR NOT (A >= 5) OR A >= 3` |
| `A NOT >= 5 OR 3` | `NOT (A >= 5) OR A >= 3` |
| `A = 9 OR NOT EXCEEDS 4 OR 3` | `A = 9 OR NOT (A > 4) OR A > 3` |
| `A = 9 OR NOT > 5 OR 3` | `A = 9 OR NOT (A > 5) OR NOT (A > 3)` |

## SET TO TRUE

条件名の定数は、`VALUE` 句と同じように置きます。`JUSTIFIED` の項目では左から置き、編集項目では編集しません。数字定数は編集しますが、`ZERO` という語は編集しません。`PIC ZZ9` では `000` です。`SET … TO FALSE` は `FALSE` の後の定数を同じように置きます。右に寄せたり編集したりするには、代わりに `MOVE` を書いてください。

`BLANK WHEN ZERO` のある項目への数字定数 0 は、既定では拒否します。項目がゼロになるか空白になるかをページが述べていないためです（[UDT061](../unspecified-behaviour.md#登録済みの点)）。

- いちばんよいのは、その項目への `MOVE 0 TO` です。空白になります。
- ソースを変えずに空白にすることもできます。警告が出て、Micro Focus が同じことをする保証はありません。

```sh
cobaltite run --dialect MF --unspecified UDT061=unguaranteed PROG.cbl
```

プロジェクトでは `cobaltite.toml` に書きます。

```toml
[unspecified]
rules = { UDT061 = "unguaranteed" }
```

## IBM が拒否する ALTER

**IBM は `RECURSIVE` のあるプログラムとメソッドで `ALTER` を拒否する。** そのページは言う："Do not use the ALTER statement in programs that have the RECURSIVE attribute, in methods, or in programs compiled with the THREAD option"（Enterprise COBOL 6.4 Language Reference、317 ページ）。Cobaltite は何かが動く前に拒否する。`run`、コンパイルしたプログラム、Java、`check --for` のすべてで同じである：

```
not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF
```

変更前のプログラム（CTL-411）は拒否される：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. R IS RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           PERFORM J THRU PX
           ALTER J TO PROCEED TO P2
           GOBACK.
       J.
           GO TO P1.
       P1.
           DISPLAY "P1" GO TO PX.
       P2.
           DISPLAY "P2".
       PX.
           EXIT.
       END PROGRAM R.
```

変更後は `GO TO P1 P2 P3 DEPENDING ON W` と `LOCAL-STORAGE` の `01 W PIC 9 VALUE 1.` を使う（`ALTER` の代わりに `MOVE 2 TO W`）：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. R.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 W PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           ADD 1 TO D
           MOVE D TO W
           GO TO P1 P2 P3 DEPENDING ON W
           GOBACK.
       P1.
           DISPLAY "P1" GOBACK.
       P2.
           DISPLAY "P2" GOBACK.
       P3.
           DISPLAY "P3" GOBACK.
       END PROGRAM R.
```

状態 0 で実行され、`P1` を表示する。
