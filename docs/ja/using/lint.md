# リンター

`cobaltite lint` の設計とルールです。

関連：[使われない値](unused-values.md)、`DAT001` と `DAT003` が古い版と違う理由 · [formatter](formatter.md) · [json](json.md) · [semantic-rules](../execution/semantic-rules.md) · [文書の目次](../README.md#文書の目次)

`cobaltite lint` は、正しい COBOL だが疑わしい、危険な、またはスタイルに反するコードを、`SQL003` のような安定したルールのコード付きで報告します。先に `cobaltite check` の解析を実行するので、`check` のエラーも一緒に報告します。`check` 自体の結果は変わりません。このページは設計です：何がリントで何がそうでないか、ルールとその設定、ソース内の抑止、出力。

状態：[手順](#手順)の 1 から 5 は完了し、最初の 7 ルールと後のルールのうち 17 つができています。ルールは少しずつ加え、それぞれ自分のテストで固定します。[ルール](#ルール)の表がどれがあるかを示します。

## エラーとリント

`check` が報告するものは、今の種類と重大度のままです。正しいが疑わしいものだけがリントです：

| `check` が今報告するもの | 種類 | リントか |
|---|---|---|
| 構文解析できないソース | syntax error | いいえ：常にエラー |
| 選んだ方言にない構文（`--strict`） | dialect | いいえ：方言のチェックが決める |
| 失敗した COPY、REPLACE、指令 | preprocessing | いいえ |
| 誤ったプログラム（`Certainty::Sure`）：未定義の名前、誤った型や長さ、引数の不一致 | problem | いいえ：常にエラーで、抑止できない |
| Cobaltite が判断できないもの（`Certainty::Unsure`）：見つからない、または読んでいない copybook（[コピーブック](copybooks.md#処理されなかった-copy-はプログラムを止める)）、未対応の構文 | uncertain | いいえ：プログラムではなく Cobaltite についてのもの |
| コンパイルできるが何もしないもの（`Certainty::Remark`） | remark | はい：それぞれ下のルールのコードを持つ |

したがって：

- エラーと uncertain は無効にも抑止にもできません。リントの設定が欠陥を隠すことはありません。
- `check` の remark はリントのルールになり、コードは[表](#ルール)のとおりです。`check` は今と同じく出力し、コードを付けます。`lint` ではほかのルールと同じように設定できます。

## ルール

各ルールが持つもの：

- **コード：** グループの 3 文字と 3 桁の数字で、`SQL003` のように ruff のコードと同じ形です。各グループはここの表の順に `001` から数えます。一度付けたコードは変えず、再利用しません：廃止したルールも表にコードを残し、廃止と記します。グループ：`FLW` flow、`DAT` data、`SQL` sql、`SCP` scope、`STY` style、`SIZ` size、`CPY` copy、`CIC` cics、`FIL` file、`NAM` names、`CAL` call、`PRT` portability、`MET` meta。
- **名前：** `lint.<group>.<name>`。小文字で、ルールが何についてかを示します。これも変えず、再利用しません。
- **出典：** ルールの根拠の出どころ：`ISO`（標準）、`MF`、`IBM`、`CICS`、`Oracle`（コンパイラーや製品のマニュアル）、`check`（`check` の解析）、`style`（スタイル）、または `lint`（linter 自身のコメント）。
- **既定の重大度：** `error`、`warning`、`info` または `off`。
- **根拠：** マニュアルのページ、規格、または「スタイル」。スタイルのルールはそう書きます。未定義や廃要素だと言うルールはそのページを示し、テストもそのページを示します。
- **テスト：** 報告されるプログラムと、似ているが報告されないプログラムを少なくとも一つずつ、`crates/cobaltite-lint/tests` に置きます。

`cobaltite lint --list-rules` は 1 行に 1 つのルールを、タブ区切りでコード、名前、既定値、出典、内容、根拠の順に一覧します。テストがそれとこの表を比べるので、両者はずれません。

ルールを指す所、つまり `--rule`、`[lint] rules`、抑止コメントでは、コード（大文字小文字は問わない）、名前、または ruff の `select` のようにコードの頭を書けます：グループ（`SQL`）やグループと数字の一部（`SQL0`）は、コードがそれで始まるすべてのルールを選びます。

### `check` の remark のルール

既にあるもので、コードと設定を付けます。`check` は各 remark をコード付きで出力します：`remark: text [FLW001]`。

| コード | 名前 | 既定 | 出典 | 内容 | 根拠 |
|---|---|---|---|---|---|
| `FLW001` | `lint.flow.never-executed` | warning | check | どの経路からも到達しない段落、節、文（`EXIT`、`CONTINUE`、`GO TO`、`NEXT SENTENCE`、`GOBACK`、`STOP RUN`、または `RESP` も `NOHANDLE` もない `EXEC CICS` の `RETURN`、`XCTL`、`ABEND` だけのものは除く。形式上置かれることが多いため） | `check` の制御フロー解析 |
| `DAT001` | `lint.data.never-used` | warning | check | 項目に与えた後、使われない値。Micro Focus：プログラムが、受け取った項目から[隣のこの項目に届く](unused-values.md#指摘に付く語句プログラムに渡した記憶域)ことがあれば、後に `, unless it is reached through A, which T gets` が付く。`DAT002` と `DAT003` も同じ | `check` のデータフロー |
| `DAT002` | `lint.data.used-before-set` | warning | check | どの文も値を与える前に使われ、`VALUE` もない項目。1 つの CALL が同じ項目を複数の位置で渡し、呼ばれるプログラムがそのどれかに値を与える場合は報告しない（プログラム内の順序は調べない）。見出しに `RETURNING` のないプログラムが `RETURNING` の後の項目に値を与えるのは終了時なので、これは数えない（`CALL 'SUB' USING A RETURNING A`）。`XML PARSE` の処理手続きでは、あるイベントが残した値は次のイベントで有効である。そこにある `DISPLAY A. MOVE 1 TO A.` は報告しない（Enterprise COBOL 6.4 Language Reference SC27-8713-03、491、493 ページ） | `check` のデータフロー |
| `DAT003` | `lint.data.never-set` | warning | check | 使われるが、何も値を与えない項目 | `check` のデータフロー |
| `DAT004` | `lint.data.impossible-value` | warning | check | 条件名の値で、その項目が取りえないもの | `check` |
| `DAT005` | `lint.data.never-equal` | warning | check | 項目が決して持ちえない定数との等価比較 | `check` |
| `DAT006` | `lint.data.truncated` | warning | check | 行き先で符号、小数、上位の桁または文字を失う値 | `check` |
| `DAT007` | `lint.data.not-a-number` | warning | check | 数字項目に対する、数でない値 | `check` |
| `DAT008` | `lint.data.subscripts` | warning | check | 必要より添字の少ない表の項目。最初の出現とみなすコンパイラーもある。すべての出現を指すところでは出さない：`LENGTH OF`、`SEARCH`、JSON と XML の `NAME`、`TYPE`、`SUPPRESS`、`CONVERTING` の各句、RM/COBOL の `COUNT OF` | `check` |
| `DAT009` | `lint.data.undefined-after-constant` | warning | check | 定数の条件の後の未定義の名前。cobc は警告だけを出す | `check` |
| `CAL001` | `lint.call.unknown-program` | info | check | 呼ぶプログラムがすべては分からない `CALL` | `check` |
| `CAL002` | `lint.call.arguments` | warning | check | 分かる範囲で、呼ばれるプログラムのパラメーターに合わないかもしれない引数。`EXEC CICS` があり `USING` のないプログラムは報告しない。CICS のトランスレーターが、ソースには見えないパラメーター `DFHEIBLK` と `DFHCOMMAREA` を付けるので、渡した引数は読まれも書かれもするものとして扱う | `check` |
| `CAL003` | `lint.call.library-routine` | warning | check | Cobaltite にないコンパイラのライブラリのルーチンの `CALL` か `SET ... TO ENTRY`：実行はそこで終わる。`CALL` は `ON EXCEPTION` があっても同じ | 各ルーチンのページ（テキストに示す）。[ライブラリのルーチン](library-routines.md) |
| `PRT001` | `lint.portability.not-all-compilers` | warning | check | すべてのコンパイラーができるわけではないこと：ある種のデータの転記、比較、計算、受け渡し | `check`、各コンパイラーの規則による |
| `CIC001` | `lint.cics.commarea` | warning | check | 収まらないかもしれない COMMAREA、コンテナー、`START` のデータ | `check` |
| `SQL001` | `lint.sql.oracle-ifdef` | info | check | どこでも定義されていない `EXEC ORACLE IFDEF` と `IFNDEF` の記号 | `check` |
| `SQL002` | `lint.sql.values-first-element` | warning | Oracle | `VALUES` でホスト表とスカラーを混ぜ、最初の要素だけが使われるもの | Pro\*COBOL Programmer's Guide 10.2、7-10 |
| `SQL009` | `lint.sql.for-literal` | warning | Oracle | ホスト表を使う文の `FOR` にリテラルを書いたもの（`FOR 25 INSERT`）：あるページは不正とし、各文の構文にはある。実行はする。リリース 8.0（`run` が拒否する）と、記述子を使う `FOR` は対象外 | Pro\*COBOL Programmer's Guide 10.2、7-13、E-40 |
| `SQL007` | `lint.sql.cobsql-type` | info | MF | `PREPROCESS(cobsql)` の最後の `COBSQLTYPE` の値が誤りで、COBSQL が Oracle を使うもの：メッセージ CSQL-I-003 | Visual COBOL 12.0、CSQL-I-003 (xqe1742952536056)。COBSQLTYPE (pbg1742952534367) |
| `PRT002` | `lint.portability.cobol-dir-rejected` | warning | MF | 選んだレベルのコンパイラにない `cobol.dir` の指令。2.3 Update 1 より前の Enterprise Developer 2.1～2.3 と Server Express 4.0 SP2 のコンパイラはそれを飛ばしてコンパイルを続け、Cobaltite も同じです。ほかのレベルではそのような指令を拒否します | Enterprise Developer 2.1～2.3 の HHBUCHCOMP09。Server Express 4.0 SP2 cycobc の 10.2.6.2.1 |
| `PRT003` | `lint.portability.not-in-set` | warning | MF | `$SET` の指令で、ページがそこでの指定を認めないもの：2.2 Update 1 までの、4 より小さい `INTLEVEL` と `NOINTLEVEL`、および何も変えない `ARITHMETIC`（`"MF"` など）。2.2 Update 2 から 2.3 Update 2 では、値が無視されるすべての `INTLEVEL`。また、ページがその場所での `$SET` を認めないほかの指令（[一覧](directives.md#プログラムの途中の指令)）も同じです：`INT`、`REFNO`、`NOWB`、`NODOTNET`、`NOILGEN`、`NOJVMGEN`、`NOILINCREMENTALBUILD`、11.0 より前の `NOJVMCLASSPATH`、および `LIST"filename"`、`LIST()`、`PRINT"filename"`、`PRINT()` の形。これらは受け付けます。2.2 Update 1 までの、4 以上の `INTLEVEL` と、何かを変える `ARITHMETIC` は拒否します。`P64` や外部で指定した高い `INTLEVEL` の後の低い値は、2 進項目を 18 桁までに戻します。それより長い項目はその場所で拒否します | HRCDRHCDIR0X（`不可`、`なし`）、HRCDRHCDIRCR、HRCDRHCDIRBL、GUID-A042F670、GUID-1DEEB8CC、HRCDRHCDIR43、HRCDRHCDIR57、GUID-26225580、GUID-6508FD4C。Enterprise Developer 2.1 から 2.3 Update 2 の HRCDRHCDIR3T、2.2、2.2 Update 1、Studio Enterprise Edition 6.0 SP1 の HRCDRHCDIR1A。REUZE Developer 6.0d の rhcdir1a。Object COBOL 4.1 と Server Express 1.0 から 5.1 の cyadir |
| `PRT004` | `lint.portability.assigned-word` | warning | MF | `ASSIGN TO` の後にあり、プログラムのほかの場所にない語。2.3 Update 1、2.3 Update 2、6.0 ではファイルの名前として扱うが、ほかの版ではデータ項目。名前をリテラルで書くか、項目を宣言して値を入れる。[ASSIGN](input/README.md#assign) を参照 | 2.3 Update 1、2.3 Update 2、6.0 の HRCDRHCDIR1D。2.3、3.0 から 5.0、7.0 から 11.0 の HRCDRHCDIR1D。HRLHLHPDF209 |
| `DAT011` | `lint.data.empty-group` | warning | MF | 従属項目のない集団項目。`DIALECT"RM"` では長さが 0 です | `DIALECT"RM"` の COBCH0217 と COBCH0256（sjz1742952238557） |
| `DAT012` | `lint.data.odd-hexadecimal` | warning | MF | 桁数が奇数の 16 進定数 `X"…"`。前にゼロを 1 個補います：`X"0"` は `X"00"` です | メッセージ 1080（Server Express 4.0 SP2 の emsynt）。HRLHLHCLANU014F001 |
| `DAT013` | `lint.data.empty-literal` | warning | MF | 文字のない英数字定数 `""` と `c""`。空白 1 文字です | メッセージ 1010（Server Express 4.0 SP2 の emsynt。COBCH1010、qbf1742953214218）と COBCH1178（son1742953227627） |
| `DAT014` | `lint.data.part-beyond-item` | warning | MF | 開始位置と長さがリテラルで、`LINKAGE SECTION` の項目の終わりを越える部分参照（`PIC X` の `L(1:10)` など）。項目の後ろにあるバイトを使います。`SSRANGE"2"` と `"3"` ではエラーです。[SSRANGE](directives.md#ssrange) を参照 | Rocket Messages 12.0 の COBCH1111（jvq1742953222662）。HRLHLHCLANU045F005。HRCDRHCDIR6Q |
| `FIL002` | `lint.file.close-no-rewind` | warning | MF | 行順ファイルの `CLOSE ... WITH NO REWIND`。コンパイラが受け付けるのは `DIALECT"RM"` のときだけです。この句は何もしないので、削除してください | Enterprise Developer 11.0 の HRLHLHPDF807（レコード順ファイルだけ）。sjz1742952238557（`DIALECT"RM"` がないと行順ファイルには書けない） |
| `FIL003` | `lint.file.plain-write` | warning | MF | ディスク上のレコード順ファイルに `ADVANCING` なしで書く `WRITE`。プログラムのほかの `WRITE` は同じファイルにこの句付きで書いている。レコード領域だけが書かれ、新しい行は始まらない。プリンター、`LINAGE`、可変形式、EBCDIC のデータは除く。[ファイル](files.md#どの-write-か)を参照 | Enterprise Developer 2.1 の HRLHLHPDFC0E。COBOL for UNIX 5.0 の system-reference-2-54 |
| `NAM002` | `lint.names.implicit-data-name` | warning | MF | データ部で定義されていないデータ名。`DIALECT"RM"` は作業場所節に項目を仮定します | sjz1742952238557。RM/COBOL Language Reference Manual 第 2 版、69、70、78、79、81、83、88、105、107、120 ページ |

抑止コメント自体もルールの結果です：

| コード | 名前 | 既定 | 出典 | 内容 | 根拠 |
|---|---|---|---|---|---|
| `MET001` | `lint.meta.unused-allow` | warning | lint | 何も無効にしない抑止コメント | このページ |
| `MET002` | `lint.meta.bad-allow` | error | lint | ルールを書いていない、または決まった形でない抑止コメント | このページ |

### 最初のルール

この順に作ります。テストが入ったら完了です：7 つとも済みです。

| コード | 名前 | 既定 | 出典 | 内容 | 根拠 |
|---|---|---|---|---|---|
| `FLW002` | `lint.flow.alter` | warning | ISO | `ALTER` | ANSI X3.23-1985 の廃要素（付録 C）で、ISO/IEC 1989:2002 にはない。GnuCOBOL 3.2 の `config/cobol85.conf`（`alter-statement: obsolete`）と `cobol2002.conf`（`unconformable`） |
| `FLW003` | `lint.flow.go-to` | off | style | `GO TO` | スタイル |
| `FLW004` | `lint.flow.fall-through` | info | style | `PERFORM` で実行され、次の段落またはプログラムの終わりにも落ちていく段落。一つの `PERFORM` が両方の段落を実行する場合（`THRU`、または指定した節の中の段落）は報告しない | スタイル。`check` の制御フロー解析が見つける |
| `DAT010` | `lint.data.unreferenced` | info | style | どの文からもほかの項目からも参照されないデータ項目 | スタイル |
| `SCP001` | `lint.scope.implicit-end` | info | style | `IF`、`EVALUATE`、`READ` など範囲終了符を持つ文が、`END-` ではなく終止符で終わるもの | スタイル。明示範囲終了符は ISO 1989:1985 から |
| `SQL003` | `lint.sql.no-where` | warning | style | 埋め込み SQL で、自分の `WHERE` がない `UPDATE` か `DELETE`（`WHERE CURRENT OF` はあるものとみなす）で、対象のインライン・ビューにも `WHERE` がない（それが変える行を選ぶ） | スタイル：すべての行を変える |
| `SQL004` | `lint.sql.select-star` | warning | style | 列が `INTO` かカーソルでホスト変数に入る `SELECT *` か `SELECT t.*`。副問合せと `INSERT ... SELECT` のは除く | スタイル：列が変わるとホスト変数が合わなくなる |

### 後のルール

次の後のルールは完了しています：

| コード | 名前 | 既定 | 出典 | 内容 | 根拠 |
|---|---|---|---|---|---|
| `STY001` | `lint.style.magic-number` | off | style | 手続き部の 0 と 1 以外の数字定数、および `allowed` にないもの | スタイル |
| `SIZ001` | `lint.size.nesting` | warning | style | 入れ子が `max-depth` より深い文（`IF`、`EVALUATE`、インラインの `PERFORM`、`SEARCH`） | スタイル |
| `SIZ002` | `lint.size.paragraph` | warning | style | 行数が `max-lines` より多い段落 | スタイル |
| `SQL005` | `lint.sql.unchecked` | warning | style | 有効な `WHENEVER SQLERROR`（段落へ移る、実行する、止める）がなく、次の SQL 文までに制御が届く `SQLCODE` か `SQLSTATE` の検査もない埋め込み SQL。`PERFORM` が実行する段落の中、その `PERFORM` の後、その `UNTIL` の検査も数える（`WITH TEST AFTER` の検査は、実行する文の後で初めて行われる）。`WS-SQLCODE` のような別の項目は数えない。プログラムの条件が検査する項目へのそれらの `MOVE` も、それらの条件名（レベル 88）も数える。`WHENEVER` はソースファイルの中でその後のすべての文に効き、次のプログラムにも及ぶ。宣言（`DECLARE`、`VAR`、`INCLUDE`）は報告しない | スタイル：エラーが扱われない。WHENEVER は Pro*COBOL Programmer's Guide 10.2, 8-15 |
| `FLW005` | `lint.flow.go-to-out-of-range` | warning | MF | 実行中の `PERFORM` の範囲内から範囲外への `GO TO` | スタイル：そのときどの `PERFORM` から戻るかはコンパイラーと設定で違う（HRCDRHCDIR6T、PERFORM-TYPE。docs/dialects/compatibility/README.md） |
| `CPY001` | `lint.copy.replacing-clash` | warning | style | `COPY ... REPLACING` の結果、プログラムのほかの名前と同じになる名前 | スタイル：二つの名前が同じになる |
| `SQL006` | `lint.sql.host-length` | warning | Oracle | `SELECT ... INTO` か `FETCH INTO` で受ける VARCHAR2 または CHAR の列の `CHAR_LENGTH` より文字数の少ない文字型ホスト変数 | Pro*COBOL Programmer's Guide 10.2, 4-19（テキストはホスト変数に切られる）。データベースが必要 |
| `CIC002` | `lint.cics.resp-unchecked` | warning | CICS | 例外条件を返しうる `EXEC CICS` コマンドで、`RESP`、`RESP2`、`NOHANDLE` がなく、プログラムにも `HANDLE CONDITION` も `IGNORE CONDITION` もないもの。`XCTL` と、`TRANSID`、`COMMAREA`、`CHANNEL`、`INPUTMSG`、`IMMEDIATE` のある `RETURN` はこれに当たり、それらのない `RETURN` は当たらない | CICS TS 5.3 Application Programming Reference（SC34-7402-00）547–549、882 ページ。CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1、1991）1.5 節 42–44 ページ：`RESP`、`NOHANDLE`、`HANDLE CONDITION` がなければ、ほとんどの条件の標準動作はタスクの異常終了。スタイル：条件が扱われない |
| `CIC003` | `lint.cics.resp2-without-resp` | warning | CICS | `RESP` なしで `RESP2` がある `EXEC CICS` コマンド | CICS TS for z/OS、RESP and RESP2 options：`RESP2` は `RESP` があるときだけ指定できる。スタイル：コマンドが誤り |
| `FIL001` | `lint.file.status-unchecked` | warning | ISO | `FILE STATUS` を持つファイルの入出力文の後、同じファイルの次の入出力文までに、状態またはその一部を検査する到達可能な文がないもの。`PERFORM` が実行する段落の中、その `PERFORM` の後、その `UNTIL` の検査も数える（`WITH TEST AFTER` の検査は、実行する文の後で初めて行われる）。プログラムの条件が検査する項目への状態の `MOVE` も数える | ISO/IEC FCD 1989:2001（COBOL 2002）、9.1.13 と 12.3.4.7：`CLOSE`、`DELETE`、`OPEN`、`READ`、`REWRITE`、`START`、`UNLOCK`、`WRITE` の I-O 状態は `FILE STATUS` の項目にある。スタイル：状態が検査されない |
| `SCP002` | `lint.scope.missing-end-program` | warning | MF | 他のソース単位を含む、他のソース単位に含まれる、または他のソース単位に先行するのに `END PROGRAM` がないプログラム | Micro Focus Language Reference（Enterprise Developer 10.0 の HRLHLHPDF102）、End markers、構文規則：他のソース単位を含む、含まれる、または先行するソース単位には終了見出しが必要。スタイル：コンパイラーが必要とする |
| `NAM001` | `lint.names.duplicate-procedure` | warning | ISO | 同じ節（節にないときは同じプログラム）の別の段落と同じ名前の段落、またはプログラムの別の節と同じ名前の節 | ISO/IEC FCD 1989:2001（COBOL 2002）、8.4.1.1.2 規則 5：明示的に参照される段落名は同じ節の中で重複してはならない。スタイル：二つの手続きが同じ名前になる |
| `FLW006` | `lint.flow.repeated-when` | warning | style | 同じ文の前の `WHEN` と同じ値を持つ `EVALUATE` の `WHEN`（先のものが選ばれる） | style：`WHEN` は順に調べられ、最初に一致したものが取られる |
| `STY002` | `lint.style.evaluate-no-other` | info | style | `WHEN OTHER` のない `EVALUATE` | style：どの `WHEN` にも一致しないと、その `EVALUATE` の文は実行されない |
| `SCP003` | `lint.scope.exit-program-main` | warning | ISO | 主プログラム（`STOP RUN` を含むもの）の `EXIT PROGRAM` | ISO/IEC FCD 1989:2001（COBOL 2002）、EXIT PROGRAM：呼び出されていないプログラムでは何もしない；style：プログラムの終わりに見えるがそうではない |
| `SCP004` | `lint.scope.main-no-stop-run` | info | style | `STOP RUN` も `GOBACK` もない主プログラム | style：手続き部の終わりに達して終わる。終わりを明示する |
| `CIC004` | `lint.cics.handle-after-command` | warning | CICS | `RESP`、`RESP2`、`NOHANDLE` を付けず、`HANDLE CONDITION` や `IGNORE CONDITION` が有効になる前に実行されうる `EXEC CICS` コマンド | CICS TS for z/OS、HANDLE CONDITION：それに続くコマンドに適用される；CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1、1991）、1.5、pp. 42-44：`RESP`、`NOHANDLE`、`HANDLE CONDITION` がなければ、ほとんどの条件の標準動作はタスクの終了；style：条件が扱われていない |
| `SQL008` | `lint.sql.identification-area` | info | Oracle | 固定形式（Pro\*COBOL の FORMAT=ANSI）の `EXEC SQL` または `EXEC ORACLE` のブロックの行で、識別領域（73 から 80 桁目）にあるテキスト。これは無視される | Pro\*COBOL Programmer's Guide 8.0.5、3-2：「columns 73 through 80 are ignored」 |

いま候補はありません。

**`lint.sql.host-length` のデータベース：** `SELECT ... INTO` とカーソルの `FETCH INTO` で、選択リストがすべて
単純な列参照のとき、選択リストの列と順に文字型ホスト変数（`PIC X`、`A`、英数字編集型：`PICTURE` の文字桁数）を
比べます。`VARCHAR2` または `CHAR` の列で、`CHAR_LENGTH` がホスト変数の文字数より大きいものだけを調べます。
`NUMBER` の列と数値型ホスト変数はまだ調べません。長さは `ALL_TAB_COLUMNS` の `CHAR_LENGTH` と `DATA_LENGTH` から取るので、このルールにはデータベースが必要です。表は `SCOTT.EMP` のようにプログラムが書いたスキーマのもの、書いていなければ接続ユーザーのスキーマのものです。`FROM` や `WITH` の問い合わせの列、データベース・リンク（`@`）の表の列、`PIVOT`、`UNPIVOT`、`MATCH_RECOGNIZE`、`HIERARCHIES` または列名のリストが付いた表の列は調べません：

- `cobaltite lint --sql oracle --input <desc.toml>`：記述ファイルの `[database]` に `connect` があること。
  `--input` がない、`connect` がない、ルールが `off` のときは何もせず、接続もしません。`--project` で
  `sql = "oracle"` にしたファイルはまだ調べません。
- 資格情報はファイルに書かず、環境変数 `COBALTITE_DATABASE_USER` と `COBALTITE_DATABASE_PASSWORD` で与えます。
  どちらかがなければ lint はその旨を出して終了コード 2 で止まり、接続できない、または拒否されたときは終了コード 3 で止まります。
- cargo の feature `oracle` が必要です。ほかの Oracle のテストと同じく、`COBALTITE_ORACLE` がないと `ignored` になり、その旨を出します（`tools/oracle-test.sh`）。

<a id="lint-sql-identification-area"></a>

**`lint.sql.identification-area`（`SQL008`）：** 固定形式の `EXEC SQL` または `EXEC ORACLE` のブロックの行で、識別領域（73 から 80 桁目）にあるテキストを示します。72 桁目で切れた文は残りなしで読まれるからです。Pro\*COBOL は FORMAT=ANSI でこれらの桁を無視し、Cobaltite も同じです（[FORMAT](input/procobol-options.md#comp5-と-format)）。構文解析は、`END-EXEC` そのものが 72 桁目を越えるときだけ警告します。文に終わりがなくなるからです。

- 根拠：「You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)」（Pro\*COBOL Programmer's Guide 8.0.5、3-2）。後のガイドは括弧内を削り、これらの桁に触れません。
- 1 行に 1 件、識別領域の始まる位置に、そのテキストを添えて報告します。その前のテキストが空白なしで識別領域まで続くときは、語がそこで切れているかもしれないことを付け加えます。
- 識別領域は行を読む桁（バイト、タブ）で数え、80 桁目より後も含みます。
- 文としての `EXEC ORACLE`（`OPTION`）は `EXEC SQL` と同じに調べます。1 行の指令（`EXEC ORACLE IFDEF ... END-EXEC.`）は行の残りを注釈とするので、報告はその指令の位置に置き、73 桁目からのテキストを示します。
- ブロック内の注釈行（テキストがすべて注釈）とブロック外の行には報告しません。ブロック外の 73 から 80 桁目はコンパイラの識別領域です。
- 既定値は info です。これらの桁には一連番号や変更記号がよく入るためです。`--rule SQL008=warning` でコマンドを失敗させます。
- 固定形式の行には 72 桁目の後に `*>` を置く場所がないので、`allow-next`、`allow-paragraph`、`allow-file` で止めます。
- テスト `sql_identification_area_by_programmers_guide_805_page_3_2` と `sql_identification_area_of_exec_oracle_by_programmers_guide_805_page_3_2`（crates/cobaltite-lint/tests/sql.rs）。

## 設定

設定は `cobaltite.toml` の `[lint]` 節に書き、ほかのコマンドと同じく `--project` で読みます：

```toml
[lint]
# ある出典のすべてのルールの重大度："error"、"warning"、"info" または "off"。
sources = { style = "info" }
# コード、コードの頭、または名前でルールの重大度を設定する。書かないルールは既定のまま。
rules = { FLW003 = "warning", SQL004 = "off", SIZ = "info" }

# 一部のファイルだけ：[lint] の後なので、そのファイルではこちらが勝つ。
[[override]]
files = "old/**"
lint = { rules = { FLW003 = "off" } }
```

- ファイルごとの順序：既定値、次に `[lint]` と `files` がそのファイルに合う各 `[[override]]` の `sources`、次に同じ順でそれらの `rules`、最後にコマンド行の `--rule CODE=severity`（何度でも指定できる）。そのため、個別に指定したルールはその出典より優先します。
- ルールのコード、コードの頭、名前のどれでもないもの、[ルール](#ルール)にない出典、4 つのどれでもない重大度は `cobaltite.toml` の誤りです。どのファイルを読む場合でも、`check` と `lint` は終了コード 2 で止まります。
- `check` のエラーや uncertain の設定も同じ誤りです。ここにコードはありません。
- `--project` があると、`check` と `lint` は各ファイルをプロジェクトのそのファイル用の設定（形式、方言、コピーブック、SQL など）で読みます。`run` と同じです。同じことを言うコマンド行のオプションは、ほかのコマンドと同じく拒否します。
- `--grammars` と `--word-length` もその一つで、`--project` を取るどのコマンドでも、フォルダーが存在しないときも拒否します：プロジェクトはそれを `[parser]` の `grammars` と `word-length` で与え、メッセージもそう伝えます（テスト `grammars_with_a_project_are_refused`）。
- `[lint]` は `check` の出力を変えません。
- オプションを持つルールは `[lint.options."CODE"]` にコードか名前で書きます：`SIZ002` の `max-lines`（既定 100）、`SIZ001` の `max-depth`（既定 5）、`STY001` の `allowed`（数の一覧、既定は空。0 と 1 は常に許します）。オプションのないルールに書いたもの、ないオプション名、型の違う値、最小値（1）より小さい数は、ルールでないコードと同じくファイルの誤りです。`[[override]]` もそのファイル用のオプションを取ります。
- 未対応：通常以外の改行（`[parser]` の `line-endings`、`sticky-line-endings`）。`--project` のとき `check` と `lint` はこれを拒否します。その構文解析器は 1 ファイルごとにこの設定を取れないからです。

## ソース内の抑止

コメントで、ソースの一部のルールを無効にします。普通のコメントなので、どのコンパイラーも無視します：

- 固定形式ではコメント行：標識領域の `*`。すべての方言が受け付けます（Micro Focus の `MFCOMMENT` でも同じ、HRCDRHCDIR4F）。
- 行内の `*>` は、それを持つ方言でだけ使います。構文解析もその方言でだけ受け付けます。

コメント記号の後のテキスト：

| テキスト | 無効にする範囲 |
|---|---|
| 行末の `*>` の後の `cobaltite-lint: allow CODE[, CODE...]` | その行 |
| 単独行の `cobaltite-lint: allow-next CODE[, CODE...]` | 次のコメントでない行 |
| 段落か節の中の `cobaltite-lint: allow-paragraph CODE[, CODE...]` | その段落か節 |
| どこでもよい `cobaltite-lint: allow-file CODE[, CODE...]` | そのファイル、またはそれがある copybook |

```cobol
      * cobaltite-lint: allow-next FLW003
           GO TO 9000-ABEND.
```

- ルールは一つずつ、コード、コードの頭（`SQL`）または名前で書きます。「all」はありません。ルールでないものはエラーとして報告します（`MET002`）。
- 何も無効にしない抑止はそれ自体を `MET001`（warning）として報告し、古くなった抑止が見つかるようにします。挙げたルールがすべて設定で無効なら報告しません。
- `check` のエラーと uncertain は抑止できません。

## 出力

- **テキスト：** `check` と同じ：`file:line:column: severity: text [CODE]`。
- **JSON：** `cobaltite lint --json`。`check --json` の文書で、`"command":"lint"` です。各結果はルールのコードを `id` とし、`name`、`group`、`source`、`severity`、`position` を持ち、書き方は `check --json` と同じで、位置は制御フローとデータフローのエクスポートと同じです：行は 1 から、桁は文字で数え、`copy` は `COPY` 文の連鎖です。ルールは `related`（たとえば落ちていく段落の `PERFORM`）を、直し方が確かなときは `fixes` を付けられます。
- **終了コード：**
  - 0 何もない。
  - 1 エラー、または重大度 error か warning のリントの結果がある。
  - 2 設定かコマンド行が誤り。
  - 3 ファイルが読めない。

  重大度 info の結果も、プログラムのないソースのように `check` が確かとしないものも、[単独で読めない copybook](source-units.md#a-copybook-which-is-a-part-of-an-entry) も、終了コードを変えません。

## 実装の場所

- **crate：** `crates/cobaltite-lint`。ルールの各グループは `src/rules/` に自分のファイルを持ち（「ルールの書き方」を参照）、名前、コード、既定値、根拠、見つける関数を持ちます。`cobaltite-semantics` のモデル（`Program`、その制御フローとデータフロー、構文木）をたどります。
- **設定：** `cobaltite-project` の `Config` の `[lint]` フィールド。
- **コマンド：** `apps/cobaltite-cli` の `check` と並ぶ `lint`。
- **後で：** 言語サーバーが結果を表示し、ルールのコードを診断のコードにします。

## ルールの書き方

各ルールは `crates/cobaltite-lint/src/rules/` の所属グループのファイルに置きます。1 人 1 ファイルです：

- `flow.rs`、`scope.rs`、`sql.rs`、`data.rs`、`size.rs`、`style.rs`、`copy.rs`、`cics.rs`、`file.rs`、`names.rs` は各グループのルール、`meta.rs` は linter 自身についてのルールの名前、`mod.rs` は各グループの関数を順に呼びます。新しいグループは新しいファイルで、`rules/mod.rs` に `pub mod <group>;` を加えます。
- `crates/cobaltite-lint/src/lib.rs` の `RULES` 表と `RuleOption` が登録表です。編集するのは linter の担当者だけです（`rules/mod.rs` も）：新ルールはここに名前、コード、出典、既定の重大度、`what`、`basis`、オプションを登録します。
- ルールは `(name, node, text)` を返します。node が結果の位置で、その最初のトークンの行と桁が出力の位置です。重大度、`off`、抑止コメント、`--rule` は `lib.rs` の `finding()` が扱うので、ルール自身は見ません。モデルのルールは `check` の注意と同じく、欠けのあるプログラム（`flow.complete`、`gaps`）を飛ばします。

同じ変更で次も書きます：

- **名前とコード：** グループのファイルに `pub const X: &str = "lint.<group>.<name>";` を宣言し（小文字、名前に `-`、グループはファイル名）、`rules/mod.rs` で再公開します。`RULES` にはそのグループの次の空いたコード（新しいグループは `GROUPS` に自分の 3 文字を持つ）と出典を書きます。どちらも変えず、再利用しません。
- **根拠：** マニュアルのページ（`HRLHLHPDF…`、`HRCDRHCDIR…`、`GUID-…` などの ID とその内容）、標準（ANSI X3.23-1985 付録 C など）、「実測」とその方法、または「スタイル」と数語の理由。ベンダーのコンパイラーとは比較しません（GnuCOBOL はどの `-std` でも可）。文書やルールで引用したページは `cargo test -p cobaltite-rules --test manual_pages` が調べるので、テストにその ID を書きます。
- **オプション：** オプションを持つルールは `RULES` に `RuleOption`（名前、説明、既定値、最小値）として書き、`settings.int`/`settings.ints` で読み、既定値と拒否される値をテストします。
- **文書、同じコミットで：** `docs/using/lint.md`、`docs/zh/using/lint.md`、`docs/ja/using/lint.md` の[ルール](#ルール)の表に行を加えます：`| `CODE` | `name` | 既定 | 出典 | 内容 | 根拠 |`。`the_docs_have_the_rules` が名前、既定値、出典を `RULES` と比べ、`every_remark_has_a_rule` と `codes_and_sources` が名前とコードの形と一意性を調べます。[設定](#設定) にオプションを書きます。
- **テスト：** `crates/cobaltite-lint/tests/<group>.rs` で `mod common; use common::*;` を使います（`lint`、`lint_with`、`lint_options`、`lint_in` は行、名前、重大度を返します）。見つけるもの、見つけないもの、コメントで消えることをテストし、テストのコメントに根拠を書きます。CLI の通しのテスト（`--project`、`--rule`、`--json`）は新しいファイル `apps/cobaltite-cli/tests/lint_<group>.rs` に置きます：`--json` では `id` がルールのコード、`kind` が `"lint"`、位置は `check --json` と同じです。
- **コミットの前に：** まず `main` を合流し、小さな単位で頻繁に。`cargo check --tests` に警告がないこと、`cobaltite-lint` と `cobaltite-cli` のテストを通すこと、sha を報告すること。

## 集団で修飾した名前と、関数として使う節

**`FILE STATUS` の項目を `G::ST` のように `::` で書いても `FIL001` は見つけるので、これを error とする `lint` はそのプログラムで失敗することがあります。** Micro Focus の 9.0 以降のレベルが対象です。例 `SHOW.cbl`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN "show.dat" FILE STATUS IS G::ST.
DATA DIVISION.
FILE SECTION.
FD F.
01 R PIC X(10).
WORKING-STORAGE SECTION.
01 G.
    05 ST PIC XX.
PROCEDURE DIVISION.
    OPEN OUTPUT F
    MOVE "A" TO R
    STOP RUN.
```

```
cobaltite lint --dialect MF --format free --rule FIL001=error SHOW.cbl
```

```
SHOW.cbl:15:5: error: OPEN of file F has no test of FILE STATUS ST which control reaches after it [FIL001]
```

`OPEN` の後で状態を調べるか、`--rule FIL001=off` でルールを止めます：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN "show.dat" FILE STATUS IS G::ST.
DATA DIVISION.
FILE SECTION.
FD F.
01 R PIC X(10).
WORKING-STORAGE SECTION.
01 G.
    05 ST PIC XX.
PROCEDURE DIVISION.
    OPEN OUTPUT F
    IF ST NOT = "00" DISPLAY "no file" END-IF
    MOVE "A" TO R
    STOP RUN.
```

ほかの点：

| プログラム | Cobaltite の動作 |
| --- | --- |
| `DEPENDING ON N OF G` または `G::N`、N は G の中で表の前にある | メッセージなし。`ODOSLIDE` でも実行する |
| プラットフォームの指定がない `MOVE RETURN-CODE TO N OF G` | 実行する。受け取り側が集団そのものの場合だけ拒否する |
| ユーザー関数の中の `SET G::C TO TRUE` | 実行する |
| `cobaltite analyze` での同じ名前 | 文が読むのは N で、G ではない。`SEARCH G::T` は T の指標を使う |
| どの経路からも到達しない `STOP "WAIT FOR TAPE"` | `FLW001` を出す。文字列を表示して続行する文だから |
| `DECLARE D AS BINARY-LONG = PLUS(3)`、PLUS は節 | PLUS は実行されるものと数える。`FLW001` は出さず、その中の文には `DAT003` などほかの remark を出す |

## 項目の中のプログラム名

`CALL PGM` は、項目の中にある名前のプログラムを呼ぶ。`check`、`lint`、グラフ、索引は、`VALUE` 句と `MOVE` 文が項目に与える名前を、文の場所によらず使う。項目の一部への `MOVE`、たとえば `MOVE "B" TO PGM (4:1)` は、名前のそのバイトを変える。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 PGM PIC X(8) VALUE "SUBA".
01 OTHER PIC X(8) VALUE "SUBA".
01 A PIC X(2) VALUE "ab".
PROCEDURE DIVISION.
    MOVE "B" TO PGM (4:1).
    CALL PGM USING A.
    MOVE "X" TO OTHER (1:1).
    MOVE "SUBB" TO OTHER (1:4).
    CALL OTHER USING A.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. SUBA.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC X(2).
PROCEDURE DIVISION USING L.
    DISPLAY "SUBA " L.
    GOBACK.
END PROGRAM SUBA.
IDENTIFICATION DIVISION.
PROGRAM-ID. SUBB.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC X(2).
PROCEDURE DIVISION USING L.
    DISPLAY "SUBB " L.
    GOBACK.
END PROGRAM SUBB.
```

`PGM` には `VALUE` があり、部分の位置は一つなので、SUBA と SUBB になりうる。`CALL` の引数は両方と比べる。`OTHER` は重なり合う二つの部分を受け取り、最後にどのバイトが残るかは文の順序で決まるので、名前のすべてはわからない。`check` はそれを知らせ、何も比べない：

```text
SHOW.cbl:13:10: remark: the programs which OTHER names are not all known: OTHER is given values in parts; it can name SUBA [CAL001]
```

| 項目が受け取るもの | `check` と `lint` が知らせること |
|---|---|
| 一つの位置の部分で、`VALUE` がある | なし。引数がどれかのプログラムに合わなければ `CAL002`：引数を直す。`MOVE SPACE TO PGM (4:1)` は名前 SUB を与える |
| 二つの位置の部分、部分と全体への `MOVE`、または集団の中の両方とも変わる二つの項目による接頭部と接尾部 | `CAL001`。グラフのこの文に `CALLS` はない |
| 変数による部分、`PGM (N:1)` | `CAL001` |

以前の版の Cobaltite との違い。すべての方言に当てはまる：

| ソースにあるもの | 以前の結果 | 結果 | すること |
|---|---|---|---|
| 一つの位置の部分への `MOVE`、たとえば `MOVE "B" TO PGM (4:1)` | 引数をプログラム B と比べ、`check` が状態 1 で終わることがあった | SUBA と SUBB と比べる | 何もしない。または SUBB の引数を直す |
| `MOVE SPACE TO PGM (4:1)` | 何も知らせなかった | SUB と比べ、`check` が状態 1 で終わることがある | 引数を直す |
| 両方とも変わる接頭部と接尾部（`VALUE SPACES` でも）、または二つの位置の部分 | 組み合わせられるすべての名前と引数を比べた | `CAL001`。何も比べず、グラフに `CALLS` はない | 比べるには、項目に名前の全体を与える |
| `VALUE` のある項目を再定義する項目 | その名前はわからなかった | 名前の一つになる | 何もしない。または引数を直す |

実行はどの場合も同じである。プログラムがわかるようにするには、項目に名前の全体を与える：

```cobol
    MOVE "SUBB" TO OTHER.
```

## 添字の中の部分参照

**`check` と `lint` は `T(FUNCTION NUMVAL(P(1:1)))` について `T(2)` と同じことを報告します。部分参照は P のものだからです（HRLHLHCLANU045F005）。** 状態 0 で終わっていた `check` が、一部のプログラムでは 1 で終わります。実行結果の違いは[ほかの結果](other-results.md#添字の中の部分参照)にあります。

| 方言 | 問題として報告すること | すること |
| --- | --- | --- |
| Micro Focus | そのような数へ移す文字、または `INITIALIZE` で入れる文字：`"ab" does not represent an integer, so zero is moved to T (HRLHLHPDFA02)` | `ZERO` か数を移す |
| Micro Focus、IBM、GnuCOBOL | そのようなポインターや指標の `MOVE`、指標とポインターの間の `SET`、文字との比較。IBM と GnuCOBOL ではポインターと数の比較も | `SET` を使い、別のポインターか指標と比較する |
| IBM、GnuCOBOL。Micro Focus は `PIC A` との間 | 小数のあるそのような数または浮動小数点数の、文字への `MOVE` | `USAGE DISPLAY` の整数か編集項目を使う |
| IBM | 2 進、パック 10 進または小数のあるそのような数と `PIC X` の項目の比較 | 同じ |
| IBM、GnuCOBOL。Micro Focus はポインターと指標 | `USAGE DISPLAY` でないそのような項目の `STRING` | `USAGE DISPLAY` の項目に移す |
| Micro Focus、IBM、GnuCOBOL | 長さの違う要素を使う `INSPECT … REPLACING ALL "a" BY X(…)` | 同じ長さの文字列を使う |
| Micro Focus、IBM | どの用途でも、そのような数の `UPPER-CASE`、`REVERSE`、`TRIM` | `PIC X` の項目を使う |
| IBM、GnuCOBOL | そのような数字編集項目への `MOVE SPACES` | `MOVE ZERO`、または `PIC X` の項目を使う |
| Micro Focus、IBM、GnuCOBOL | `CALL` のそのような引数が 2 進で、仮引数が 2 進でない | 仮引数を引数と同じに記述する |
| Micro Focus、IBM、GnuCOBOL | `CALL` のそのような引数の小数部の桁数が仮引数と違う、または後ろに続く記憶域を含めても、プログラムが使うバイト数に足りない | 引数を仮引数と同じに記述する |
| Micro Focus | ライブラリのルーチンのそのような引数が、ページの定める長さより短い：`CALL "CBL_CHECK_FILE_EXIST" with an item for file-details which is shorter than its 16 bytes` | その長さの項目を使う。短いものは実行でも拒否する |
| Micro Focus、IBM、GnuCOBOL | プログラムが仮引数のそのような要素を使い、引数がその前で終わる。仮引数がそこで添字、部分参照の始まり、関数の引数である場合も | 引数を仮引数と同じ長さにする |

このプログラムでは `cobaltite check` は状態 1 で終わります。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 A PIC X(5) VALUE "abcde".
01 G.
   05 LN PIC S9(9) COMP-5 OCCURS 3 VALUE 3.
PROCEDURE DIVISION.
    CALL "SHOWN" USING LN(FUNCTION NUMVAL(P(1:1)))
    CALL "SHOWT" USING A
    STOP RUN.
END PROGRAM SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOWN.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION USING L.
    DISPLAY L
    GOBACK.
END PROGRAM SHOWN.
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOWT.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "131".
LINKAGE SECTION.
01 L.
   05 F PIC X(4).
   05 T PIC X(3) OCCURS 3.
PROCEDURE DIVISION USING L.
    DISPLAY T(FUNCTION NUMVAL(P(1:1)))
    GOBACK.
END PROGRAM SHOWT.
```

```text
SHOW.cbl:10:24: problem: LN(FUNCTION NUMVAL(P(1:1))) is binary, but L of SHOWN is DISPLAY
SHOW.cbl:11:24: problem: SHOWT uses 7 bytes of L, but A has only 5 bytes
```

SHOWN の `L` を `PIC S9(9) COMP-5`、`A` を `PIC X(13)` にすると、何も報告せず、状態 0 で終わります。

## MF、Pro*COBOL、CICS のコードでの検証

各ルールの既定の設定で、Micro Focus と Pro*COBOL 向けの NIST でないコードに linter を実行しました。コーパスは解析できた 355 本のプログラムで、解析できなかった 8 本は除きました。ルールは合わせて 35,272 件を報告しました。偽陽性は 6 つのルールで修正し、残りは見つかったコードに対する妥当な結果です。生成したコーパスは `parse_speed write-corpus DIR 200 120` で、24 個の登録集原文を 1 回だけ数えると 25,252 行です。

| コーパス | ファイル | 解析できた | lint の結果 | 結果のあったルール |
|---|---:|---:|---:|---:|
| 生成した Pro*COBOL プログラム、各約 120 行、MF、共有の登録集原文、EXEC SQL | 200 | 200 | 34,167 | 7 |
| `apps/cobaltite-cli/tests/oracle` の Pro*COBOL のサンプル、それぞれのオプション付き | 38 | 38 | 755 | 6 |
| `crates/cobaltite-interp/tests` と `crates/cobaltite-java/tests` の文字列リテラルにある完全なプログラム、重複を除き、テストが読むとおり MF・GC・RM の方言、自由形式 | 125 | 117 | 350 | 11 |

| ルール | 既定 | 生成 | Oracle | テストのソース | 合計 | 内容 |
|---|---:|---:|---:|---:|---:|---|
| `DAT010` | info | 28,322 | 4 | 36 | 28,362 | 参照されないデータ項目。共有の登録集原文のレコードは、プログラムが使わない多くの項目を持つ |
| `SCP001` | info | 1,600 | 38 | 191 | 1,829 | `END-` で終えない文。テストのプログラムは短く、文を句点で区切る |
| `DAT003` | warning | 1,725 | 0 | 1 | 1,726 | 使われて値を与えられない項目。生成したプログラムでは SQL が送るレコードの項目が設定されず、テストの 1 つは値のない `COMP-2` に足す |
| `SQL005` | warning | 800 | 695 | 5 | 1,500 | エラー処理のない SQL。生成したエラーの段落は `WHENEVER SQLERROR CONTINUE` の後に `ROLLBACK` を実行し、Pro*COBOL のサンプルはエラーを検査しないテスト |
| `DAT001` | warning | 1,113 | 3 | 5 | 1,121 | 使われない値。読まれる前に上書きされるか、読まれない。生成したプログラムとサンプル 3 本にある |
| `FLW001` | warning | 600 | 0 | 3 | 603 | 実行されない段落と節。生成した各プログラムは PERFORM されないエラーの段落を 3 つコピーする |
| `FIL001` | warning | 0 | 0 | 87 | 87 | 入出力の後に `FILE STATUS` を検査しない。テストのプログラムは状態を表示するが検査しない |
| `SCP004` | info | 0 | 0 | 19 | 19 | ほかのコードから呼ばれず、`LINKAGE SECTION` もパラメーターもない、`STOP RUN` も `GOBACK` もないプログラム。手続き部の終わりで終わる |
| `SQL003` | warning | 0 | 11 | 1 | 12 | `WHERE` のない `UPDATE` か `DELETE`。サンプルは 1 行の表の行やすべての行を意図して変える |
| `CAL002` | warning | 7 | 0 | 0 | 7 | 大きさの違うレコードをプログラムに渡す。生成したレコードの大きさが違う |
| `FLW002` | warning | 0 | 4 | 1 | 5 | 廃止された `ALTER` |
| `STY002` | info | 0 | 0 | 1 | 1 | `WHEN OTHER` のない `EVALUATE` |

ほかの既定で有効なルールは何も見つけませんでした。CICS のルールは、コーパスに CICS のプログラムがないため試していません。

修正した偽陽性：

- `SCP003` と `SCP004` は、入れ子でないすべてのプログラムを主プログラムと見なしていました。今は、ほかのプログラムから呼ばれるプログラム、`LINKAGE SECTION` かパラメーターがあるプログラムは副プログラムとして除外します。`SCP003` は `STOP RUN` があるプログラムの `EXIT PROGRAM` だけを報告し、`SCP004` は `EXIT PROGRAM` があるプログラムも除外します。`SCP003` は 6 本から 0 本に、`SCP004` は 31 本から 19 本になりました。
- `CAL001` は、プログラム名としての国家文字または DBCS のリテラル（`CALL G"日本"`、`CALL N'SUB'`）を知りませんでした。今はプログラム名として解釈します。2 件から 0 件になりました。
- `DAT001` と `DAT003` は、`DESCRIBE` や `OPEN ... USING DESCRIPTOR` などが使う Pro*COBOL の記述子の項目で、名前をコロンなしで書くもの（`INTO BNDDSC`）を報告しました。また、アドレスを記述子に保持させる `SET DESCRIPTOR ... REF` のインジケーターも報告しました。今は SQL がほかのホスト変数と同じく記述子の項目を使うとみなし、`REF` のホスト変数は後の文が読み書きするとみなします。
- `SQL003` は、`WHERE` を内側に持つ `DELETE FROM (SELECT ... WHERE ...)` を報告しました。そのインライン・ビューはすべての行を変えません。今は対象のインライン・ビューの `WHERE` も数えます。

### CICS のルール

`CIC001` から `CIC004` を既定の設定で EXEC CICS のプログラムに実行しました。409 本が解析でき、69 本は除きました。合わせて 482 件を報告し、偽陽性はありませんでした。

| コーパス | ファイル | 解析できた | CIC の結果 | `CIC001` | `CIC002` | `CIC003` | `CIC004` |
|---|---:|---:|---:|---:|---:|---:|---:|
| リポジトリの EXEC CICS プログラム：`apps/cobaltite-cli/tests/compile`（`refused` の下も含む）と `apps/cobaltite-cli/tests/graph` のサンプル。テストが読むとおり固定形式または自由形式 | 20 | 20 | 68 | 0 | 67 | 0 | 1 |
| `parse_speed write-cics DIR 140` で生成した EXEC CICS プログラム（`tests/common/cics_corpus.rs`）：140 本のプログラムと、それらが LINK する `CICSUB` プログラム。自由形式、`--dialect ibm` | 141 | 141 | 70 | 10 | 20 | 10 | 30 |
| `crates/cobaltite-interp/tests` とほかのテスト群の文字列リテラルにある EXEC CICS プログラム：`CICS{...}` を展開し、各手続きをそのテストの DATA と LINKAGE で包み、重複を除いたもの。自由形式、`--dialect ibm` | 317 | 248 | 344 | 0 | 343 | 1 | 0 |

結果はどれも妥当です：

- `CIC001`（10 件）：生成したプログラムのパターン 13 は 4 バイトを `CICSUB` に渡しますが、`CICSUB` は DFHCOMMAREA を 100 バイトと宣言し、10 バイトを使います。
- `CIC002`（430 件）：RESP、RESP2、NOHANDLE がなく、プログラムに HANDLE CONDITION も IGNORE CONDITION もないコマンド。サンプルとテストのプログラムは小さく、扱いを書いていません。生成したプログラムのパターン 10 には HANDLE AID だけがあります。
- `CIC003`（11 件）：生成したプログラムのパターン 4 は RESP なしで RESP2 を付け、テストの 1 つも同様です。
- `CIC004`（31 件）：生成したプログラムのパターン 5・7・11 は、扱いの前、取り消した後、設定されない経路でコマンドを実行します。`cics-handle-ibm.cbl` のプログラム HNDB は HANDLE CONDITION の前に ASSIGN を実行します。

ルールの変更は要りませんでした。

## 手順

1. この設計（en/zh/ja）。
2. 完了：crate、テキスト出力の `cobaltite lint`、`--rule` と `--list-rules`、抑止コメント、`check` の remark のコード。
3. 完了：`cobaltite.toml` の `[lint]`（`[[override]]` でも）と、`check` と `lint` の `--project`。各ファイルをプロジェクトのそのファイル用の設定で読む。
4. 完了：最初のルール。それぞれテスト付きです。
5. 完了：`lint` の JSON 出力。`check --json` の文書で、`"command": "lint"`（docs/using/json.md）。
6. 後のルール。完了：`lint.style.magic-number`、`lint.size.nesting`、`lint.size.paragraph`、`lint.sql.unchecked`、`lint.flow.go-to-out-of-range`、`lint.copy.replacing-clash`、`lint.sql.host-length`、`lint.cics.resp-unchecked`、`lint.cics.resp2-without-resp`、`lint.file.status-unchecked`、`lint.scope.missing-end-program`、`lint.names.duplicate-procedure`。
