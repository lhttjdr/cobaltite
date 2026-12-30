# データベース

[English](../../../using/input/databases.md) · [简体中文](../../../zh/using/input/databases.md) · 日本語

この文書は英語版 [`docs/using/input/databases.md`](../../../using/input/databases.md) の翻訳です。正式なのは英語版です。

[プログラムの入力の記述](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

## Pro\*COBOL のデータベース

`[database]` は、Pro\*COBOL（`--sql oracle`）の文をどの Oracle Database に渡すか、PL/SQL のブロックを何が実行するかを指定します：

```toml
[database]
kind = "oracle:23"                    # "oracle"、またはサーバーのメジャー・バージョン付き
connect = "//localhost:1521/FREEPDB1" # USING のない CONNECT の接続先
plsql = "database"                    # "database"、"interpreter" または "mock"
```

- `kind` は `"oracle"`、または `"oracle:"` とメジャー・バージョンで、たとえば `"oracle:23"` です。Oracle AI Database 26ai はリリース 23.26 で、メジャー・バージョンは 23 です。
  - バージョンがあれば、`CONNECT` がサーバーのメジャー・バージョンを確かめ、違えば両方のバージョンをメッセージに示して拒否します。
- `connect` があれば、文はデータベースが実行します。
  - プログラムの `CONNECT ... USING` が `connect` より優先します。
  - 旧名 `default` はエラーで、`connect` を使うようメッセージが示します。
- `connect` がなければ、ファイルの答え（`[[sql]]`、`other-sql`）がデータベースの代わりになり、答えのない文は拒否します。
- `plsql` は PL/SQL のブロックを何が実行するかを指定します：
  - `"database"`、`connect` があるときの既定値：データベース。`connect` がなければ拒否します。
  - `"interpreter"`：Cobaltite 自身のインタープリター。[PL/SQL インタープリター](interpreters.md#plsql-インタープリター)を参照。
  - `"mock"`、`connect` がないときの既定値：ファイルの答え。
- `connect` があるとき、ファイルに `[[sql]]` と `other-sql` は書けません。ただし `plsql = "mock"` では書けて、ブロックに答えます。
- `[database.session]` は、データベースがないときのインタープリターに USER、UID、SYS_CONTEXT('USERENV', ...) の値を与えます。`plsql = "interpreter"` が必要で、`connect` と一緒に書くとエラーです。[PL/SQL インタープリター](interpreters.md#plsql-インタープリター)を参照。
- テスト：`a_description_with_a_database`（crates/cobaltite-description）、`a_database_for_pro_cobol`（crates/cobaltite-interp/tests/sql）、Oracle Database Free で実行する `the_version_of_kind_is_that_of_the_server`。

Oracle のクライアントが必要とすることのある ORACLE_HOME は、そこにある `pcbcfg.cfg` のオプションもプログラムに効かせます。設定のないマシンと結果が違う場合や、`COMP-5= no` が拒否される場合は、[ORACLE_HOME が設定されている場合](procobol-options.md#procobol-oracle-home) を参照してください。

`CONNECT :USR IDENTIFIED BY :PWD [USING :DB]`、または `user/password` を持つ `CONNECT :USR-PWD` は、プログラムが書いたとおりに接続します。データベースは各文のテキストを受け取り、ホスト変数はバインド変数になります。数値項目は `NUMBER`、それ以外はテキストで、標識が負なら NULL です。データベースが返したものは、答えと同じようにホスト変数、SQLCA、`SQLSTATE` に入ります。エラー `ORA-n` は `SQLCODE` `-n` になり、そのメッセージを持ち、`SQLSTATE` は Programmer's Guide の表 8-4 によります。

データベースに送るものは記録できます。環境変数 `COBALTITE_DATABASE_LOG` がファイルを示すと、`run` とコンパイルしたプログラムは呼び出しごとに JSON を 1 行書きます。たとえば `["execute","UPDATE T SET N = :1",[["5","Number"]]]` で、テキスト、各バインド変数の値（NULL は null）、送る型（`Text`（VARCHAR2）、`Number`、`Date`、`Boolean`、`Raw`（RAW。バイトの 16 進文字）、および LOB のロケータでは `Blob`、`Clob`、`Nclob`、`Bfile`）です。JDBC による Java の翻訳は、システム・プロパティ `cobaltite.database.log` で同じ行を書きます（[java.md](../../translation/java.md#jdbc-によるデータベース)）。

ログにはデータベースが受け取るバイトを書きます。ASCII のテキストは JSON 文字列、それ以外のテキスト（文、値、ホスト表の要素、CLOB の断片）は `["bytes","<hex>"]` で、接続の文字セットである NLS_LANG の文字セット（ないときは UTF-8）でのバイトです。たとえば JA16SJIS の X'8790' は `["bytes","8790"]` です（Pro*COBOL Programmer's Guide 12.2、4-33。Globalization Support Guide 19、GUID-372A5104）。NCLOB のテキストは UTF-8 で送るので JSON 文字列です。`plsql = "interpreter"` のときのログは、UTF-8 で接続するインタプリタの内部接続のものなので、テキストは UTF-8 のバイトです。

- `OPEN` は問合せを実行し、行を先読みします：[先読みする行](#先読みする行)を参照してください。`SQLERRD(3)` はそれまでに `FETCH` が取り込んだ行数です。
- 日付・時刻・間隔・LOB・RAW・BOOLEAN の列は、文字ホスト変数に入るときにデータベースが変換します。Pro\*COBOL が文字ホスト変数に対して行う変換と同じです：
  - `DATE`、`TIMESTAMP`、`TIMESTAMP WITH TIME ZONE`、間隔は、セッションの形式のテキストです：`NLS_DATE_FORMAT`、`NLS_TIMESTAMP_FORMAT`、`NLS_TIMESTAMP_TZ_FORMAT`（Pro\*COBOL Programmer's Guide 10.2 の 4-36「Explicit Control Over DATE String Format」、23 の 4.12）。文字ホスト変数を `DATE` 列に入れるときも、データベースが同じ形式で変換します（10.2、4-36）。
  - `CLOB` と `NCLOB` はそのテキスト全体です（SQL Language Reference 23、Table 2-9）。ほかのテキストと同じくホスト変数に合わせて切られ、標識変数にはその長さが入ります（G 4-19）。5000 文字の CLOB に Oracle Free は 5000 を返しました。
  - `RAW` と `LONG RAW` は 16 進の文字になります。`RAWTOHEX` が返すものと同じです（Pro\*COBOL Programmer's Guide 23、4.13.5）。
  - `BLOB` には文字への変換がなく（Table 2-9）、データベースは ORA-00932 を返します。
  - Oracle 23 の `BOOLEAN` は `PIC 9` には 1 か 0、`PIC X` には `TRUE` か `FALSE` になります（23、5.4）。
  - テスト：apps/cobaltite-cli/tests/oracle/datetime.cbl。
- 各接続はそれぞれのセッションで、トランザクションと NLS の設定を別に持ちます：既定の接続と、各実行時コンテキストでの `AT` の名前ごとの接続です（G 3-3 から 3-6、12-7）。
  - `AT name CONNECT ...`、`CONNECT ... AT name USING ...`、`AT :host` は、その名前の接続に接続し、それを使います（3-3 から 3-5、E-12、19c の E.9 CONNECT、GUID-8E024106）。`AT` のホスト変数は名前を与えるもので、バインド変数ではありません。`CONNECT ... AT` だけでは既定の接続はできません。
  - `AT a CONNECT ... AT b ...` のように CONNECT の前と中の両方に AT があるものは、プログラムの実行前に拒否します。AT はどちらか一方です（19c の E.9 CONNECT、GUID-8E024106、3-4）。
  - `OPEN`、`FETCH`、`CLOSE` は、そのカーソルの `DECLARE` の接続で実行します（3-5）。
  - `COMMIT`、`ROLLBACK`、`RELEASE` は自分の接続のトランザクションを終えます。`RELEASE` はその接続だけを終えます。
  - ない接続や終わった接続での文は、最初の `CONNECT` の前の文と同じく ORA-01012「not logged on」になります。
  - `CONTEXT USE :c` の後の文はその実行時コンテキストの接続を使い、あるコンテキストのカーソルは別のコンテキストのものではありません（12-7）。
  - テスト：apps/cobaltite-cli/tests/oracle/at.cbl、apps/cobaltite-cli/tests/oracle.rs と crates/cobaltite-interp/tests/sql/cases.rs の `connect_at_a_database_using_guid_8e024106`。
- `SCROLL` を宣言したカーソルは OCI のスクロール可能カーソルです（Pro\*COBOL Programmer's Guide 23、5.6.1.3）。
  - `FIRST`、`PRIOR`、`NEXT`、`LAST`、`CURRENT`、`ABSOLUTE n`、`RELATIVE n` 付きの `FETCH` は、カーソルをその行へ移動してその行を取り出します。行番号は 1 から始まり、`CURRENT` は `RELATIVE 0` です（OCI Programmer's Guide 19c の「About Using Scrollable Cursors in OCI」、OCIStmtFetch2）。`BEFORE` と `AFTER` は Db2 のもので、拒否します。
  - 行を取り出さない `FETCH` は NOT FOUND です：+1403、MODE=ANSI、ANSI14、ANSI13 では +100。Oracle Database Free は `ABSOLUTE 0` と `ABSOLUTE -1` にも NOT FOUND を返します。
  - `SQLERRD(3)` は `OPEN` 以来そのカーソルが取り出した最大の行番号です（同じ実行時ライブラリの Pro\*C/C++ Programmer's Guide 19c、8.4.4）。
  - 行を越える `FETCH` の後のカーソルの位置は、応答でもデータベースでも拒否します。どのマニュアルも述べていないからです。ODPI-C を通して Oracle Free は、5 行を越える `NEXT` の後、`CURRENT` に NOT FOUND、`PRIOR` に 4 行目を返しましたが、それは ODPI-C 自身の数え方（`dpiStmt_scroll`）で、Oracle のものではありません。調べたが記述がなかったもの：OCI Programmer's Guide 19c の `OCIStmtFetch2`、Pro\*C/C++ Programmer's Guide 19c の 6.6.1.3、8.4.4、Pro\*COBOL Programmer's Guide 8.1.5 から 26 の 23、5.6.1.3。位置に依存しない `FETCH`（`FIRST`、`LAST`、`ABSOLUTE`）はそのまま行います。
  - テスト：apps/cobaltite-cli/tests/oracle/scroll.cbl と oracle-refused/scroll-beyond.cbl。
- 行を一つも処理しない文：
  - 行を一つも処理しない `UPDATE` と `DELETE` は NOT FOUND です：+1403、MODE=ANSI、ANSI14、ANSI13 では +100（G 8-7、8-15）。静的 SQL でも動的 SQL でも同じです。
  - 行を一つも挿入しない `INSERT` は、MODE=ANSI、ANSI14、ANSI13 では +100（8-7）、MODE=ORACLE では正常終了です。
  - 行を一つも処理しない `MERGE` は正常終了です。マニュアルに `MERGE` はありません。
- `RETURNING` または `RETURN ... INTO` 付きの `INSERT`、`UPDATE`、`DELETE` は、データベースが返す値を `INTO` のホスト変数に入れます。`SELECT ... INTO` が行を受け取るのと同じです（G 5-7、E-24、E-42、E-65）。
  - NULL は標識変数を -1 にします。
  - 行がなければホスト変数はそのままで、`UPDATE` と `DELETE` は NOT FOUND です。
  - 2 行以上は、応答でもデータベースでも拒否します。そのとき表でないホスト変数が何を受け取るかは、サーバーではなく Pro*COBOL の実行時ライブラリ SQLLIB が決めます：サーバーはすべての行を返し、ODPI-C はエラーなしにすべてを受け取ります。調べたが記述がなかったもの：
    - Programmer's Guide 8.1.5 から 26 の「DML Returning Clause」（10.2 の 5-7、23 の 5.3.3）。8.0.5 には RETURNING がありません。
    - 付録 E の DELETE、INSERT、UPDATE（10.2 の E-24、E-42、E-65）。
    - SQL Language Reference 23 の returning_clause。複数行ではバインド配列を使います。
    - 同じ実行時ライブラリの Pro*C/C++ Programmer's Guide：19c（6.4）と 23ai の「The DML Returning Clause」。複数行について述べているのは ANSI 動的 SQL だけです。8.0、8.1.5、9.2、19c の「Host Arrays」。
    - SELECT_ERROR、SQL-02112、ORA-01422（Pro*COBOL と Pro*C の Guide、Error Messages 8.0.5 から 21）：どれも `SELECT ... INTO` だけについてです。
    - Programmer's Guide to the Oracle Precompilers 1.8 と Pro*COBOL Supplement 1.8：RETURNING がありません。
    - OCI Programmer's Guide 9.2 と 19c の「Array Interface for DML RETURNING Statements」：1 行のバッファが複数行を受けると OCI_SUCCESS_WITH_INFO で、DML は完了しています。SQLLIB がそれを伝えるか、ホスト変数にどの行が残るかは、どのページも述べていません。
- `CURRENT OF` はカーソルが最後に取り出した行です（G 4-6、5-12）。
  - `CURRENT OF` が指すカーソルに `FOR UPDATE` がなければ、Pro*COBOL と同じく付け加えます（3-16）。その問合せは各行の ROWID も一緒に返します。
  - ホスト表への `FETCH` の後は、その `FETCH` が返した最後の行です。`FOR n` のときも、行が足りず NOT FOUND になる最後のバッチでも同じです：CURRENT OF は「to the latest row returned by a FETCH statement」を指します（7-13）。指すのは 1 行で、バッチ全体ではありません：`UPDATE` や `DELETE` 自体のホスト表は拒否します（7-5）。バッチの各行を変えるには、ガイドは ROWID をホスト表に取り出します（7-14）。テスト：`current_of_after_a_fetch_of_host_tables_7_13`。
  - トランザクションが終わった後の `FOR UPDATE` カーソルからの `FETCH` は ORA-01002「fetch out of sequence」です（3-16）。何が終わらせたかは問いません。`COMMIT`、`ROLLBACK`、データ定義文のほか、PL/SQL ブロック、プロシージャ、別のプログラムの中の `COMMIT` でも同じです。このようなカーソルの行は[先読み](#先読みする行)しません。テスト：`no_row_of_a_cursor_for_update_after_commit_or_rollback_3_16`、`a_cursor_for_update_is_answered_by_the_database_3_16`。
  - Java では、`SCROLL` を指定した `FOR UPDATE` カーソルの行は JDBC ドライバーの中にあります。`COMMIT`、`ROLLBACK`、データ定義文、またはそれらをテキストに含むブロックの後の `FETCH` は、同じく ORA-01002 です。ほかの PL/SQL ブロック、`CALL`、`ROLLBACK TO` の後は、トランザクションが終わったかどうかはデータベースにしか分かりません。ドライバーがまだ取得していない行の `FETCH` は ORA-01002 になり、すでに持っている行の `FETCH` は「not supported in Java」で止まります。そのような文の後でカーソルを開き直すか、`SCROLL` なしで宣言してください。テスト：`a_scrollable_cursor_for_update_after_a_procedure_in_java_3_16`。
  - 動的 SQL では `CURRENT OF` を使えません（5-13）。データベースが ORA-03001 で文を拒否します。
  - 開いていないカーソルや現在の行がないカーソルへの `CURRENT OF` は、SQL-02118「Invalid row for a WHERE CURRENT OF operation」、SQLSTATE 24000 で、行を変更しません。まだ `FETCH` していないか、直前の `FETCH` で行が見つからなかったとき、カーソルに現在の行はありません。マニュアルは「results in an error and processes no rows」とだけ述べています（5-12）。コードは Database Error Messages、SQLSTATE は Table 8-4 によります。
  - `CONTEXT USE` の実行時コンテキストはそれぞれ自分のカーソルを持ち（12-6、12-7）、現在の行も別々です。カーソルの名前が同じでも変わりません（`PST327` から `PST329`）。**影響を受けるプログラム：** 以前のバージョンでは、`CURRENT OF` はどのコンテキストかを問わず最後の `FETCH` の行を使い、その行を変更することがありました。プログラムの変更は不要です。そのようなプログラムが変更したデータを確認してください。
  - 複数の表のカーソル（結合、表の並び、`UNION`）への `CURRENT OF` は、応答でもデータベースでも許されません：「You cannot use the CURRENT OF clause with a cursor declared with a join」（5-12）。テスト：apps/cobaltite-cli/tests/oracle-refused。
- `SELECT ... INTO` は受け取れる数より 1 行多く取り出します。0 行なら「見つからない」、2 行なら `-2112` と `21000`（表 8-4 の SQL-02112）、`SELECT_ERROR=NO` なら最初の行です。
- PL/SQL ブロック（`EXECUTE BEGIN ... END; END-EXEC`）と `CALL` は、ホスト変数に代入した値を返します。ブロックの中では、1 つのホスト変数はどこにあっても 1 つのバインド変数です。`CALL` は SQL の CALL で、そのままデータベースに渡します（G E-9）。そのため存在しない名前は ORA-06576 になります。`INTO` があれば、関数が返す値は問合せの行と同じようにそのホスト変数に入ります。NULL も同じです（6-16）。動的 SQL の `CALL` も同じ動作です：[PREPARE した CALL](#procobol-prepared-call)。
- `COMMIT`、`ROLLBACK`、`RELEASE` はトランザクションと接続を終えます。`COMMIT COMMENT 'text'`（`RELEASE` 付きも）、`ROLLBACK TO SAVEPOINT`、そして不確定な分散トランザクションを終えて現在のトランザクションには影響しない `COMMIT` と `ROLLBACK FORCE`（G E-11、E-56）は、そのままデータベースに渡します。SQL Language Reference 23（COMMIT の FORCE Clause）には `FORCE 'text', integer` がありますが、Oracle Database Free 23 はこれに ORA-00922 を返します。方法 1 から 3 の動的 SQL も実行します。テキストは [`PREPARE`](#prepare) でデータベースが解析します。

- `EXEC SQL VAR` のホスト変数への `FETCH`：得た値は、答えのときと同じく外部データ型を通ります（G 4-34 から 4-38）。カーソルの問合せのホスト変数も同じです。
- 文が送る `VAR` のホスト変数はそのテキストか数値です。
  - `NUMBER` と `VARNUM` は、そのバイトが表す数を送ります（4-7、4-8、4-38 の Table 4-13）。
  - `RAW`、`LONG RAW`、`VARRAW`、`LONG VARRAW` は、そのバイトを RAW として送り、Oracle は変換なしに受け取ります（Pro\*COBOL Programmer's Guide 10.2、4-31 ページの表 4-9。23、4.1.2.15、4.1.2.22）。その `DUMP` は型 23 になります（varmf.cbl）。SELECT INTO や FETCH がそれらに入れる RAW または LONG RAW の列は、バイトとして受け取ります（[sql.md](sql.md#procobol-の-exec-sql-var-と-arraylen)）。
  - `ROWID` は、文がそこに入れた ROWID のテキストを、埋めた空白なしで送ります。マニュアルはそのバイトについて何も述べず（「you can assume nothing about its contents」、4-7）、データベースは ROWID をテキストで返します（4-14 の Table 4-7、注 6）。Oracle Free は `WHERE ROWID =` でそれを受け付けました。
  - 記述の応答は、`RAW`、`LONG RAW`、`VARRAW`、`LONG VARRAW` をバイトとして比べます。UTF-8 のテキストになるバイトは `with` のそのテキストと一致し、どのバイトも `{ hex = "..." }` と一致します（X'0102ABFF' や、Shift_JIS で読んだソースの 日 のバイト `{ hex = "93FA" }` など）。U+FFFD としては読みません（ほかのバイトも同じになるため）。比べない文はそのまま進みます（varsend.cbl）。`ROWID` はその ASCII のテキストで、ほかのバイトはバイトを示して拒否されます（テスト `raw_bytes_compared_as_bytes_and_rowid_as_ascii_g_4_6`。Java 変換もこれを実行します）。
  - `DATE` はその 7 バイト（4-4）からデータベースの DATE として送ります。`BOOLEAN` は BOOLEAN として送り、"TRUE"、"true" と 0 以外の整数は TRUE、"FALSE"、"false" と 0 は FALSE です（Programmer's Guide 23、4.1.2.24）。PL/SQL ブロックも同じ型で返します。Oracle Free は `INSERT` と `WHERE` でそれらを受け付け、1 を足した DATE と BOOLEAN の `NOT` を返しました。そのあと BOOLEAN の `PIC X(5)` は `FALSE` です。
  - 拒否するもの：PL/SQL ブロックの raw 系（文字が返ってくるため）、そしてブロックの `DATE` か `BOOLEAN` のホスト表（文字の PL/SQL 表にバインドされてしまうため）。
  - テスト：tests/oracle/varsend、varrowid、vardate（PL/SQL のインタプリタでも）。crates/cobaltite-interp/tests/sql/cases.rs の `var_rowid_of_pro_cobol`。
- ホスト表への `FETCH` は、表の要素数か `ARRAYLEN` が示す数の行を得ます。行が少ない最後のバッチは NOT FOUND で終わり、`SQLERRD(3)` はそれまでのすべての行を数えます（G 7-4 から 7-7）。テスト：tests/oracle/fetchvar。
  - ある行でエラーになると、`SELECT INTO` とカーソル変数でも、その前の行は表に残り、`SQLERRD(3)` はそれらを数えます（7-6、8-6）。テスト：tests/oracle/sqlrows。
- 行のエラーはその行を取り出す文で出ます：[先読みする行](#先読みする行)。
- ホスト表を使う `INSERT`、`UPDATE`、`DELETE`、`MERGE`（動的 SQL の `USING` のホスト表も）は、すべての要素か `FOR :n` が示す要素について 1 回だけ実行します（G 7-9 から 7-12）。`VALUES` の集団項目はその項目として送ります（[集団項目と FOR](sql.md#procobol-groups-and-for)）。
  - `SQLERRD(3)` は全要素で処理した行数の合計です。エラーはその行で止まり、そのとき `SQLERRD(3)` はその前までの行数です（7-6）。2 行目でキーが重複すると、Oracle Free は 1 を返しました。
  - どの要素でも行が見つからない `UPDATE` と `DELETE` は、ホスト表がないときと同じく NOT FOUND です（8-7、8-15）。
  - ホスト表は `CURRENT OF` と一緒には使えません（7-5、7-11）。`FOR` も、ホスト変数が表でない場合を含めて使えません。現在の行は 1 行だけだからです（7-13）。プログラムは実行前に拒否されます（`PST321` から `PST324`）。`FOR` を外してください。リテラルの中の `WHERE CURRENT OF` は `CURRENT OF` ではありません（`PST325`）。以前のバージョンは、ホスト表を使うそのような文を拒否しました。
- ホスト表への `SELECT INTO` は、最も小さい表の要素数だけ行を得ます（7-5、7-7）。
  - 行がなければ、ホスト表がないときと同じく NOT FOUND です。それより多い行は SQL-02112、`SELECT_ERROR=NO` なら先頭の行です（7-5、14-40）。
  - 表の要素数より少ないが 0 でない行は、データベースでは拒否します。そのとき Pro\*COBOL が何を返すかをどのマニュアルも述べていないためです。応答では `sqlcode` が要ります。`FETCH` ならそのとき NOT FOUND です（7-6）。調べたが記述がなかったもの：Pro\*COBOL Programmer's Guide 8.1.5 から 26 の「Selecting into Tables」（10.2、7-5）、Pro\*C/C++ Programmer's Guide 19c の 8.4、OCI Programmer's Guide 19c の `OCIStmtExecute`。
  - SQL-02112 の後の `SQLERRD(3)` は不明です。プログラムがそれを読むと、理由とともに実行が終わります。応答でもデータベースでも同じです。マニュアルはエラーの後は「undefined」とし、例外は「during a table operation」のエラーで、そのときはエラーの行より前に処理した行数です。しかし SQL-02112 がそのようなエラーか、どの行でかは述べていません。調べたもの：Pro\*COBOL Programmer's Guide 8.0.5、10.2、23（7-5 から 7-7、8-9、SELECT_ERROR 14-27）、Programmer's Guide to the Oracle Precompilers 1.8（8 章、9 章）、Error Messages 8.0.5 と 19 の SQL-02112（ORA-02112）。テスト：`more_precompiler_options`。表がないときは、ほかのエラーの後と同じく前の文の値のままです。
- テスト：tests/oracle/tables と oracle-refused/select-fewer。
- PL/SQL ブロックの中のホスト表は、ブロックが呼ぶプロシージャの PL/SQL 表（`INDEX BY BINARY_INTEGER`）に IN、IN OUT、OUT としてバインドされ、ブロックは 1 回実行されます（6-10 から 6-12）。
  - すべての要素、または `ARRAYLEN` が示す数の要素が渡されます（6-12）。
  - ブロックの後、ホスト表は PL/SQL 表にある数の要素を受け取り、その後の要素は値を保ちます。Oracle Free は Sample Program 9（6-18 から 6-21）でそうしました。1 行の最後のバッチは前のバッチの 2 行を残しました。
  - 数値のホスト表は NUMBER の表です。`PIC X` のものは CHARF で、「can only be mapped to PL/SQL tables of type CHAR」、`PICX=VARCHAR2` なら VARCHAR2 です（6-11、Table 6-1）。既定のまま VARCHAR2 の表に渡すと、Oracle Free は ORA-06550 と PLS-00418「array bind type must match PL/SQL table row type」を返します。
  - 動的 SQL は `ARRAYLEN ... EXECUTE` があるときにこのようにバインドします（6-13）。
  - ないときはブロックが「will be executed multiple times」、要素ごとに一回実行されます（6-13）。
    - 実行回数は最も小さい表の要素数、または `ARRAYLEN` の指定する数です。各回はそれぞれの要素を取ります。
    - 各回が返す値はその回の要素に入ります。
    - エラーはその回で止めます。それまでの回の要素は返された値を保ちます。「processing stops at the row that caused the error」（7-6）だからです。Oracle Free は二回目に ORA-00001 を返し、一回目の行は挿入されていました。
    - 表と並ぶスカラーは `USQ134` です（[PREPARE](#prepare)）。
    - ほかのブロックと同じく `SQLERRD(3)` は設定しません。
    - テスト：tests/oracle/dynblock（6-13 の例）。
  - テスト：tests/oracle/calldemo（Sample Program 9 の指示どおり `PICX=VARCHAR2`）と calldemo-charf。
- カーソル変数（`SQL-CURSOR`）は、データベースがあるときも応答のときと同じように動きます：PL/SQL ブロックか、それが呼ぶプロシージャが開き、`FETCH` と `CLOSE` が使います（6-23 から 6-25）。
  - ブロックはそれを REF CURSOR としてバインドします。ブロックの後、それはデータベースのカーソルで、`FETCH` のたびにそこから自分の行を取ります。プログラムのカーソルと同じです。
  - `FETCH` は 1 行を、ホスト表には表の要素数だけの行を取ります。最後の行の後は NOT FOUND で、`SQLERRD(3)` はそれまでのすべての行を数えます（6-24、7-6）。`FREE` でも閉じます。
  - 拒否するもの：まだ開いているカーソル変数を渡されたブロック。IN としても渡すことになり、それはまだ実装していないためです。Sample Program 11 のように、先に閉じてください。
  - データベースがないときと同じく拒否するもの：動的 SQL のカーソル変数（6-27）。
  - テスト：tests/oracle/curvar（Sample Program 11 とその `OPEN_CUR`、次にブロックの中の `OPEN :cv FOR`）と oracle-refused/curvar-open。
- ユニバーサル ROWID（`SQL-ROWID`）は、データベースが ROWID として返すテキストです。`SELECT ROWID INTO` と PL/SQL ブロックがそれを設定し、`WHERE ROWID = :rid` がそれを送り返し、データベースが変換します（4-25、4-26）。
  - ヒープ表の物理 ROWID でも、索引構成表の論理 ROWID でも動きます。
  - ほかのテキストと同じく、最大 32767 バイトでバインドします。PL/SQL はそれを `VARCHAR2` として扱います。ROWID は「requires from 18 to 4000 bytes」です（4-14 の Table 4-7、注 6）。32767 バイトを超えるバインドはブロックの SQL では `CLOB` で、Oracle Free 23 は ROWID をそこに入れると ORA-00932 を返します。
  - テスト：tests/oracle/rowid（静的 SQL、ブロック、`USING` に ROWID のある動的 SQL のブロック）。
- ANSI 動的 SQL の記述子と方法 4 の SQLDA は、データベースがあるときも応答のときと同じように動きます。
  - `DESCRIBE INPUT` と `DESCRIBE BIND VARIABLES` は、データベースがないときと同じく文のテキストから名前を取ります。
  - `DESCRIBE BIND VARIABLES` は、`SQLDNUM` までの表を設定します。見つかった変数より後ろでは、データ型コードと名前の長さは 0 です（11-11、11-23 の Figure 11-5）。
  - `DESCRIBE OUTPUT` と `DESCRIBE SELECT LIST` は、問合せを実行せずにデータベースに記述させます（OCI の describe only）。
  - `USING DESCRIPTOR` は項目やバッファの値を外部データ型に従って送ります（11-12 の Table 11-2）：NUMBER、INTEGER、FLOAT、VARNUM、DECIMAL、DISPLAY は NUMBER として。文字型と ROWID（11）はテキスト（VARCHAR2）としてで、ROWID のテキストはデータベースが ROWID にします（4-6、4-7、4-25）。DATE（12）は DATE として、7 バイトの値から（4-4 の Table 4-3）。RAW（23）、LONG RAW（24）、VARRAW（15）、LONG VARRAW（95）は RAW として、バイトそのもの（VARRAW と LONG VARRAW は長さフィールドを含む）。ホスト変数はその外部データ型のもので、`EXEC SQL VAR` で与えるか、11-12 の Table 11-2 の COBOL データ型です（PIC X(n)。バイトはその型の形式で、4-4、4-6 から 4-8。ROWID はそのテキスト、4-25、4-26）。`TYPE_CODE=ANSI` のときも、Oracle のコードの負の数がこれらの型を表します（10-3）。
  - `FETCH ... INTO DESCRIPTOR` と `FETCH ... USING DESCRIPTOR` は行を取り、最後の行の後は NOT FOUND です（11-27）。
  - テスト：tests/oracle/ansidyn（Sample Program 12、10-21 から 10-25）、method4（Sample Program 10 に、`INTEGER` のバインドによる `UPDATE` を加えたもの）、descvals（ROWID、DATE、RAW、VARRAW、LONG RAW の値、NULL を含む）。
- 記述子や SQLDA のある `FOR n`、つまり Oracle の一括操作（10-7、「Using Host Tables with Method 4」11-29 から 11-33）は、各項目から 1 行に 1 つずつ n 個の値を取ります：
  - 準備した `INSERT`、`UPDATE`、`DELETE`、`MERGE` の `FOR n EXECUTE` は、n 行のバインドの 1 回の実行です。ホスト表と同じです（7-9 から 7-12）。`SQLERRD(3)` は処理した行数です。
  - `FOR n FETCH ... INTO DESCRIPTOR` と `FOR n FETCH ... USING DESCRIPTOR` は n 行を取り出します。行の足りない最後のバッチは「no data found」で、`SQLERRD(3)` はそこまでの行数です。ホスト表と同じです（7-7、8-6）。
  - 標識変数が -1 なら NULL を送り、取り出した NULL は標識変数を -1 にします。
  - テスト：tests/oracle/ansifor と method4for（プログラム DYN4INS のとおり、11-29 から 11-31）。データベースでも、応答でも、Java でも実行します。
- `DESCRIBE` が列ごとに与えるもの（データベースから）：
  - TYPE：11-11 の Table 11-1 のコード。10.2 から 26 のガイドで同じです：`VARCHAR2` 1、`NUMBER` 2、`DATE` 12、`RAW` 23、`CHAR` 96。
  - LENGTH と OCTET_LENGTH：`VARCHAR2`、`CHAR`、`RAW` はバイト単位の最大長です（11-6、10-12）。`NUMBER` は 22 で、OCI がそれで記述する長さです（OCI Developer's Guide 19c、Table 8-13、`OCI_ATTR_DATA_SIZE`）。`DATE` は 7、「fixed at 7 bytes」です（4-2 の Table 4-1）。
  - `NUMBER` の PRECISION と SCALE はデータベースが与えるとおりです：精度のないものに Oracle Free は 0 と -127 を与えました。`SELDVLN` はそれを下位 2 バイトに持ち（11-7）、INTERNAL_LENGTH はそれと同じ値です（10-13）。
  - NULLABLE と `SELDVTYP` の NULL ビット（11-15）はデータベースのとおりです。NATIONAL_CHARACTER は `VARCHAR2` と `CHAR` が 1、ほかは 0 です（10-13）。
  - ANSI 記述子の `NCHAR` と `NVARCHAR2`：TYPE は 96 と 1、LENGTH は文字数、OCTET_LENGTH と INTERNAL_LENGTH はバイト数、NATIONAL_CHARACTER は 2 です（10-12 の Table 10-4、10-13、Table 10-5）。AL16UTF16 の NCHAR(5) と NVARCHAR2(10) に、Oracle Free は 10 と 20 バイトを返しました。テスト：tests/oracle/ansinat。
  - CHARACTER_SET_NAME は設定しません。どの名前になるかをどのガイドも書いていないためです（10-13）。その GET は拒否します。
- データベースがあるときに拒否するもの（それぞれ調べたページを記します）：
  - `LONG`、`ROWID`、`LONG RAW` の `DESCRIBE`：その長さをどのガイドも書いておらず（10-12、11-6、11-7、4-2 の Table 4-1）、OCI も書いていません（Table 8-13）。
  - `FLOAT`：SQLPRC と SQLPR2 で精度が違います（11-14、Table 11-4）。
  - Method 4 の SQLDA（`DESCRIBE SELECT LIST`）に入る `NCHAR` と `NVARCHAR2`：NCHAR の列は ANSI 動的 SQL の Oracle 拡張で（10.4）、Method 4 についてガイドは `CHAR` の `SELDVLN` がバイト数であることしか述べていません（11-8）。調べたもの：Pro\*COBOL Programmer's Guide 10.2、23、26 の第 11 章。テスト：tests/oracle-refused/describe-nchar-method4。
  - Table 11-1 にない型。`TIMESTAMP`、`CLOB`、`BINARY_FLOAT` など。
  - `TYPE_CODE=ANSI` での `DESCRIBE OUTPUT`：コードは「when ANSI type exists」なら ANSI のものですが（10-9 の Table 10-3）、`NUMBER`、`CHAR`、`DATE` の列がどれになるかをどのガイドも書いていません。調べたもの：Pro\*COBOL Programmer's Guide 10.2 から 26（10-3、10-9、10-12）、Pro\*C/C++ Programmer's Guide 19c（14.2、14.4、14.5.3）。
  - n が 1 より大きい、記述子や SQLDA のある `FOR n OPEN`：問合せの各バインド変数が n 個の値を受け取りますが、問合せがそれをどう使うかをどのガイドも書いていません。`SELECT` では「its meaning is unclear」なので `FOR` は使えず（7-13）、`OPEN` についてガイドはサイズしか書いていません（10-7）。調べたもの：Pro\*COBOL Programmer's Guide 10.2（7-12、7-13、10-7、11-29 から 11-33）。スクロール可能カーソルの `FETCH` の `FOR` も拒否します。
  - 記述子や SQLDA のある PL/SQL ブロック。
  - テスト：tests/oracle-refused/describe-rowid、typecode-ansi、descriptor-for-open。
- コンパイルしたプログラムは、`SET DESCRIPTOR` が与えた項目（`DATA`、`INDICATOR`、`RETURNED_LENGTH`）をそのアドレスで保ち、後の文で使います（10-4、10-5）。テスト：tests/compile/sql-ansi-descriptors-ibm。

まだ対応しておらず、理由とともに拒否するもの：上記以外の文のホスト表、そして `SELECT INTO` や `FETCH` 以外で取得する LOB のロケータ（下記）。

データベースがあるとき、LOB のロケータはデータベースの LOB を指します（G 10.2、13-5〜13-19）。テスト：tests/oracle/lob。データベースと lob.toml の回答の両方で実行します。

- `SELECT INTO` と `FETCH` で取得します。2 行以上なら SQL-02112 で、どのロケータも LOB を得ません（Table 8-4）：ホスト表がなければ単一のロケータに、ロケータのホスト表なら各行の LOB を要素ごとに 1 つずつです（7-5、7-6、13-6。tests/oracle/lobtab）。プログラムの `FETCH` がロケータへ取り込む列は、カーソルを開くときにロケータとして取得します。
- 文が送るロケータのホスト表は、`INSERT` や `UPDATE` のホスト表と同じく要素ごとに 1 つのロケータです（7-10。tests/oracle/lobtab）。その要素は `ALLOCATE :table` が `FOR` の示す数だけ、または全部に与えるハンドルです（13-6）。
- `ALLOCATE` が与える BLOB、CLOB、NCLOB はデータベース上で空で、どの表のものでもありません（13-5）。回答でも同じく空の LOB です。`FREE` はそれを捨てます。
- 文がロケータを送るときは、それが持つデータベースの LOB を送り、LOB がなければそのロケータの型の NULL を送ります（13-5、13-8）。`RETURNING ... INTO` のロケータは、その行の LOB を得ます（5-7、13-5）。
- LOB の文はデータベースで動きます：`DESCRIBE`、`READ`、`WRITE`、`WRITE APPEND`、`TRIM`、`ERASE`、`APPEND`、`COPY`、`ASSIGN`、`OPEN`、`CLOSE`、`CREATE TEMPORARY`、`FREE TEMPORARY`。crate は CLOB の位置を UTF-16 の単位で数えるため、PL/SQL のブロックで DBMS_LOB を通します。`ASSIGN` は PL/SQL の代入で、一時 LOB はコピーされます（13-9）。
- データベースのエラーはそのまま SQLCODE になり、回答のときは拒否します（コードは下記）。
- 理由とともに拒否するもの：
  - PL/SQL ブロックのロケータのホスト表。Pro*COBOL Programmer's Guide 10.2 の Table 6-1（6-11）に LOB の PL/SQL 表がないためです。また、PL/SQL の解釈実行でブロックのバインド変数にロケータを使う場合。その LOB は入力記述かデータベースの Pro\*COBOL ロケータの LOB で、インタープリターが持つ LOB ではないためです（Pro\*COBOL はブロックで SQL-CLOB ロケータをバインドします：Oracle Database Free 23.26.4 で実測すると `DBMS_LOB.SUBSTR(:L, 10, 1)` がそのテキストを読み、SQLCODE は 0。13-5〜13-8）；
  - LOB Buffering Subsystem（`ENABLE BUFFERING`、`DISABLE BUFFERING`、`FLUSH BUFFER`；13-7）。ODPI-C にバッファリングがないためです。
- `FILE SET` は tests/oracle/lobfile でテストします。その BFILE ロケータの DIRECTORY はデータベースのオブジェクトでなく、ファイルも計算機にありません。`FILE SET` と `DESCRIBE` が返すもの、および文が送り、問合せが取得し、`RETURNING ... INTO` が返す BFILE を確かめます。
- `LOAD FROM FILE` と `FILE CLOSE ALL` は tests/oracle/lobload でテストします。BFILE はディレクトリ・オブジェクト `CBL_LOB_DIR` の `image.gif` で、そのディレクトリ・オブジェクトと `HELLO` を持つファイルを `tools/oracle-db.sh` がコンテナに作ります。これを BLOB に、また CLOB にも読み込みます：データベースはファイルのバイトを AL16UTF16 として扱います（下記）。

Oracle Database Free 23 で `oracle` crate（OCI）を通して実測した結果：

- 末尾の後に書くと、CLOB は空白で、BLOB はゼロのバイトで隙間を埋めます。回答と同じです（13-10、13-12）。
- マニュアルがエラーとだけ述べてコードを挙げないもの：長さを超える TRIM は ORA-22926、2 回目の OPEN は ORA-22293、開いていない LOB の CLOSE は ORA-22289、末尾の後の READ は ORA-01403。データベースがあるときはこれが SQLCODE になり、回答のときは拒否します。DBMS_LOB を通すと、オフセット 0 は ORA-21560 です。Cobaltite は回答のときと同じくオフセット 0 を拒否します。テスト：tests/oracle/loberr。toml がないので、データベースがなければ拒否されます。
- 量 0 の LOAD FROM FILE と COPY は ORA-21560（BFILE が開いているかどうか、そのファイルがあるかどうかにかかわらず、また LOB が READ ONLY で開いていても行がロックされていなくても）、BFILE を一度も開いていないセッションの FILE CLOSE ALL は ORA-22289 を返しました。DBMS_LOB の記載どおりで、応答も同じものを返します（[LOB](sql.md#procobol-の-lob)）。テスト：`lob_points_measured_usq006_usq007_usq008`。
- `FOR UPDATE` なしの `SELECT` で得たロケータに書けたのは、同じトランザクションの前の `SELECT ... FOR UPDATE` がその行をロックしていたからです：データベースは LOB に書くときに行のロックを見ます。どの文がロックしたかは問わず、どの文もロックしていなければ ORA-22920 になります（13-5；測定）。回答はロケータを得た文しか知らないので、この書き込みを拒否します。テスト：tests/oracle/loberr、`lob_points_measured_usq060_usq061`。
- 表の CLOB のチャンクサイズは 8060 でした。テスト：tests/oracle/loberr。
- 一時 LOB は `INSERT ... VALUES` にバインドでき、その値が挿入されます。テスト：tests/oracle/loberr。
- `ALLOCATE` が与える空の NCLOB は `CAST(EMPTY_CLOB() AS NCLOB)` です。`TO_NCLOB(EMPTY_CLOB())` は一時 LOB で、`ISTEMPORARY` は一時 LOB として返します。テスト：tests/oracle/lob。
- `LOAD FROM FILE` で CLOB に読み込むとき、データベースはファイルのバイトを AL16UTF16、つまりビッグ・エンディアンのバイト対として扱いました：`AB` は U+4142、`ABCD` は U+4142 U+4344、`HELLO` は U+4845 U+4C4C になり、余った 1 バイトは捨てられました。マニュアルは文字セットの変換をしないと述べています（13-14）。テスト：tests/oracle/lobload。

プログラマーズ・ガイド 12.1（日本語版、`reference/` の HTML）のサンプル・プログラムは、`apps/cobaltite-cli/tests/oracle.rs` のテスト `samples_of_the_guide` が `run` で Oracle Database Free に対して実行します。このテストは `tools/oracle-test.sh` が実行します。テストはガイドからプログラムを取り出し、DEPT 表と EMP 表とその行（「DEPT表およびEMP表のサンプル」）、CALLDEMO.SQL と SAMPLE11.SQL のパッケージも取り出します。各プログラムの前に、これらをユーザー SCOTT にもう一度作ります。サンプルは SCOTT/TIGER でログオンし、このユーザーは `tools/oracle-db.sh` が作ります。そのうえで `<name>.in` を入力し、各プログラムの表示を `tests/oracle-samples/<name>.out` と比べます。ガイドがないときは、テストは失敗し、探した場所を示します。

- 実行し、ガイドの行に対して Oracle と同じことをするもの：1、2、3、6、7、8、9、10、11、14。サンプル・プログラム 2 は TURNER のところで ORA-01405 で止まります。ガイドでは TURNER の COMM が NULL で、プログラムは標識変数なしにそれをフェッチするためです。
- 10 と 12 は、入力した INSERT、UPDATE、DELETE、CREATE TABLE でも実行し、コンパイルしたプログラムと Java でも実行します。`OPEN` が[それらを実行します](#問合せでない文の-open)。
- 拒否するところまで実行するもの：
  - 4 は、イメージを表示するところまで。標識変数がなく、ホスト変数より長い LONG RAW は、ガイドの 4-20 ではエラー、5-5 ではエラーではありません。
  - 問合せを入力した 12 は、`GET DESCRIPTOR` で PRECISION を取るところで拒否します。どの `SET DESCRIPTOR` もそれを設定していないためです。
- 本文の修正は一つです。ガイドは 1 と 4 の最初の注釈行を、6 桁の一連番号領域なしに組んでいるため、`*` が 1 桁目にあります。テストはほかのサンプルと同じく 7 桁目に置きます。
- 拒否するもの：ORACON と、12 章の ORATHRD2、THREAD-1、THREAD-2。Micro Focus のスレッドの `START` が必要で、それを拒否するためです。使っている実行時コンテキストはできています（ユニット 9。[ハンドルと実行時コンテキスト](sql.md#procobol-のハンドルと実行時コンテキスト)）。
- 実行しないもの：サンプル・プログラム 5 は Oracle Forms のユーザー・エグジットです（8.0.5 のガイドの 13-9、8.1.5 の 12-9。それ以降のガイドにサンプル・プログラム 5 はありません）。サンプル・プログラム 13 については、ガイドは "See SAMPLE13.PCO in the demo directory" としか書いておらず（12.2 の 2.4.1.2 "Nested Program Example"、2-20）、本文がありません。

### PREPARE

`PREPARE` ではデータベースがテキストを解析します。そのため、テキストの誤りは `EXECUTE` や `OPEN` より前に、`PREPARE` のエラーになります（Pro\*COBOL Programmer's Guide 10.2、9-4、9-14、E-55）。

| テキスト | `PREPARE` | `EXECUTE`、`OPEN`、`DESCRIBE` |
| --- | --- | --- |
| 問合せ、INSERT、UPDATE、DELETE、MERGE | -900、-904、-942 などのエラーを返し、その位置を SQLERRD(5) に入れます | 実行し、開き、または記述します |
| PL/SQL ブロックまたは `CALL` | -6550 などのエラーを返します。プレースホルダーがあると構文エラーだけです。値がなければ、データベースはほかの誤りを判断できません | 名前の誤りはここで返します |
| プレースホルダーのないデータ定義文（CREATE、DROP、GRANT、TRUNCATE など） | 実行してコミットするか、そのエラーを返します（Precompilers 1.8、10 章、Pro\*COBOL 8.0.3、11 章） | 最初の `EXECUTE` または `OPEN` は 0 を返し、何もしません。2 回目と、MODE=ANSI では `COMMIT` や `ROLLBACK` の後の最初の実行は拒否します（`USQ122`、[規定されていない動作](../../unspecified-behaviour.md)） |
| ALTER SESSION、ALTER SYSTEM、COMMIT、ROLLBACK など | 解析だけします | 実行します |
| 接続がないときのすべてのテキスト | -1012 | -1012 |
| エラーになった `PREPARE` の後 | | -1003、"no statement parsed"、SQLSTATE 24000（Database Error Messages 19、72-14）。同じ名前の文が前に `PREPARE` できていても同じです |

- `plsql = "mock"` または `"interpreter"` では、PL/SQL ブロックと、PROCEDURE、FUNCTION、PACKAGE の CREATE と DROP を `PREPARE` で解析しません。`"interpreter"` では `CALL` も解析しません。これらのエラーは `EXECUTE` で返します。接続がないときは、これらも -1012 です。
- ある接続で開いているカーソルの文を別の接続で `PREPARE` したとき、またそのカーソルを別の接続で `OPEN` したときは、SQL-02122、SQLSTATE 82117 です（Database Error Messages 19、154-3）。MODE=ANSI、ANSI14、ANSI13 では SQL-02117 も当てはまるため、この `OPEN` を拒否します。
- データ定義文を、`PREPARE` とは別の接続で `EXECUTE` または `OPEN` すると拒否します。その接続では実行されていないためです（3-6）。その接続で準備してください。
- それ以外の文を、`PREPARE` とは別の接続で `EXECUTE`、`OPEN`、`DESCRIBE` すると `USQ126` で、既定では拒否します。接続は `AT` のもので、そのホスト変数はそれまでに別の値になっていることがあります。空白だけのホスト変数は既定の接続です（E-56）。そこに接続がなければ -1012 です。
- MODE=ANSI または ISO では、`PREPARE` の後にその接続でトランザクションが終わると、問合せでない文の `EXECUTE`、`OPEN`、`DESCRIBE` は `USQ127` で、既定では拒否します。もう一度 `PREPARE` する必要がないとガイドが述べているのは、ほかのモードについてだけです（9-10）。問合せはこの点の対象ではありません（C-6）。8.1 より前の Pro\*COBOL では、どの文も対象になりません（8.0.5、11-14）。
  - トランザクションを終えるもの：`COMMIT`、`ROLLBACK`、データ定義文（E-57）、`REQUEST END`、ORA-02091 で終わった `COMMIT`、そしてテキストに `COMMIT` か `ROLLBACK` がある PL/SQL ブロックです。ブロックの `EXECUTE IMMEDIATE` の後のリテラルに、これらかデータ定義文がある場合も含みます。そこが実行されたかどうかは問いません。`PRAGMA AUTONOMOUS_TRANSACTION` のあるブロックや、ブロックで宣言したそのようなサブプログラムは、自分のトランザクションだけを終え、プログラムのトランザクションは続きます（PL/SQL Language Reference 19、第 6 章）。
  - 見えないもの：ストアド プロシージャの中の `COMMIT` と、ブロックが変数に持つテキストです。その場合、文は警告なしで実行されます。
  - `COMMIT` のプログラムと `EXECUTE` のプログラムのどちらかが MODE=ANSI であれば対象です。どちらの MODE によるかを述べるページはありません。
- RELEASE_CURSOR=YES では、`PREPARE` の後に一度実行した文の `EXECUTE`、`OPEN`、`DESCRIBE` は `USQ129` で、既定では拒否します。8.1.6 以降は "the statement has to be prepared again before each execution" です（9-4）。8.1.5 までの Pro\*COBOL では実行します（8.1.5、9-6）。
  - `EXECUTE` のとき、またはカーソルの `OPEN` のときに有効なオプションによります。インラインの指定も同じです（14-6、14-7、14-26）。カーソルは `CLOSE` で文を解放します。開いているカーソルを `CLOSE` せずにもう一度 `OPEN` する場合は実行します（C-6、C-8）。
  - トランザクションの終わりがカーソルを閉じるときは、`CLOSE` と同じに扱います。MODE=ANSI または CLOSE_ON_COMMIT=YES のとき、および `FOR UPDATE` か `CURRENT OF` のカーソルではどのモードでもそうです（3-11、3-12）。ループの中で `COMMIT` の後に `OPEN` する場合もこれに当たります。
  - エラーで終わった `EXECUTE` や `OPEN` も実行と数えます。たとえば ORA-00054 の後は、もう一度試す前に `PREPARE` し直してください。
  - HOLD_CURSOR=YES を一緒に指定しても変わりません（Table C-1）。
  - 静的な文、自分の問合せを持つカーソル、`EXECUTE IMMEDIATE` は、このオプションがないときと同じです。
- 問合せの `EXECUTE` と `EXECUTE IMMEDIATE` は `USQ133` で、既定では何も実行せずに拒否します。ガイドによれば文は "must not be a query" で（9-3、9-6、9-10）、実行した場合の結果を述べるページはありません。準備済みの文にカーソルを宣言し、`OPEN` と `FETCH` を使ってください（9-14）。`--unspecified USQ133=unguaranteed` を指定すると問合せを実行し、SQLCODE は 0 で、行は捨てます。`FOR` またはホスト表を使う場合は拒否のままです。`PREPARE` のエラー（-1003）と、接続がない場合の -1012 が先に返ります。
- `EXECUTE ... USING` にホスト表と単独の項目が並ぶ場合は `USQ134` で、既定では実行前に拒否します。両者は "must be either all scalars or all arrays" で（E-30）、両方が並ぶときに `EXECUTE` が何をするかを述べるページはありません。すべてを表にするか、すべてを単独の項目にしてください。`--unspecified USQ134=unguaranteed` を指定すると、各表の最初の要素で 1 レコードを処理します。`ARRAYLEN ... EXECUTE` では単独の項目を使えます（6-13）。
- テキストはホスト変数から取るか、文の中に直接書きます。ホスト変数はコロンの有無を問わず（「`PREPARE S FROM MY-STMT` … is also correct」、9-14）、直接書くテキストは引用符の有無を問いません（「The quotes may be omitted」、E-55）。例：`PREPARE S FROM SELECT ENAME FROM EMP WHERE DEPTNO = :D`。
  - 引用符のないテキストの `:D` は、引用符がある場合と同じくプレースホルダーで（E-55）、値は `USING` から受け取ります。
  - COMMON_PARSER=YES では、コロンのない名前を拒否します（11.2、14-33）。`EXECUTE IMMEDIATE` で引用符を省けるのは INSERT、UPDATE、DELETE と PL/SQL ブロックです（E-32）。例：`EXECUTE IMMEDIATE BEGIN DELETE FROM T; END;`。
- 開いているカーソルの文をもう一度 `PREPARE` した後は、そのカーソルの `FETCH` と `WHERE CURRENT OF` を、`OPEN` が成功するまで拒否します。プログラムはカーソルを開き直す必要があります（C-6）。同じテキストの `PREPARE` でも同じです。
- `OPEN` がエラーになった後、カーソルは開いていません。前に開いていた場合も同じです。`FETCH` と `CLOSE` は `USQ077`、`CURRENT OF` は SQL-02118 です（5-12）。
- Java の `PREPARE` は、パッケージ DBMS_SQL と DBMS_UTILITY を使います。JDBC では解析だけを行えないためです。接続のユーザーがこれらを呼び出せないときは拒否します。
- 記述子のある `CALL` と、Java では引数に値がある `CALL` も、DBMS_SQL でデータベースに問い合わせます：[PREPARE した CALL](#procobol-prepared-call)。

**影響を受けるプログラム。** 以前のバージョンの `PREPARE` は、テキストを保持して 0 を返すだけでした。例は `apps/cobaltite-cli/tests/oracle-statements/` のプログラムで、新しい結果を示します。

| プログラムの書き方 | 以前の結果 | 新しい結果 | 対処 | 例 |
| --- | --- | --- | --- | --- |
| SQLCODE を `EXECUTE` や `OPEN` の後でだけ調べる | そこでテキストのエラー | そこでは -1003。テキストのエラーは `PREPARE` で返る | `PREPARE` の後で SQLCODE を調べるか、そこで WHENEVER SQLERROR を有効にする | `PST194` |
| データ定義文を準備し、後で実行する、または実行しない | `EXECUTE` で実行、または実行されない | `PREPARE` で実行し、トランザクションをコミットする | 実行したい場所で準備するか、`EXECUTE IMMEDIATE` を使う | `PST187` |
| データ定義文を 1 回準備して何度も実行する（ループの中の TRUNCATE など） | 毎回実行 | `PREPARE` で 1 回だけ実行し、2 回目の `EXECUTE` でプログラムが止まる（`USQ122`） | 毎回準備し直すか、`EXECUTE IMMEDIATE` を使う | `PST213`、`PST201` |
| テキストが使う表を作る前、または CONNECT の前に準備する | 0 | -942 または -1012 | `PREPARE` をそれらの後に移す | `PST184` |
| `AT` 付きでカーソルを宣言し、その文に `AT` 付きの `DECLARE STATEMENT` がない | テキストはカーソルの接続で実行 | テキストは既定の接続で解析する。そこで -1012 または -942、`OPEN` で -1003 | 9-21 が求める `EXEC SQL AT ... DECLARE ... STATEMENT` を加える | `PST214` |
| `AT` とホスト変数のカーソルを、`CLOSE` せずに別の接続で開く | MODE=ORACLE では 0、MODE=ANSI では -2117 | MODE=ORACLE では -2122、MODE=ANSI ではプログラムが止まる | 先にカーソルを `CLOSE` する（3-6） | `PST212` |
| NULL を ANSI 記述子に取り出す | `FETCH` で -1405 | `FETCH` は 0。INDICATOR のない `GET DESCRIPTOR` で -1405 | `GET DESCRIPTOR` で INDICATOR を取り出す（[記述子](sql.md)） | `PST215` |
| カーソルの文を準備し直した後、開いているカーソルから取り出す | 古いテキストの行 | `FETCH` でプログラムが止まる | `PREPARE` の後でカーソルを `OPEN` し直す | `PST205` |
| カーソルの文を準備し直した後、そのカーソルの `WHERE CURRENT OF` で行を変更する | 古いテキストの行を変更 | `UPDATE` または `DELETE` でプログラムが止まる | `PREPARE` の後でカーソルを `OPEN` し直し、`FETCH` する | `PST217` |
| 開いているカーソル（自分の問合せを持つものも含む）の 2 回目の `OPEN` がエラーになった後も使い続ける | `FETCH` は最初の `OPEN` の行、`CLOSE` は 0 | `FETCH` または `CLOSE` でプログラムが止まる（`USQ077`）。`CURRENT OF` は -2118 | `OPEN` の後で SQLCODE を調べ、成功したときだけ続ける | `PST219`、`PST218` |
| 準備したデータ定義文を `PREPARE` とは別の接続で実行する、または開く | そこで実行 | `EXECUTE` または `OPEN` でプログラムが止まる | その接続で準備するか、`AT` 付きの `EXECUTE IMMEDIATE` を使う | `PST202`、`PST203` |
| 開いているカーソルの文を別の接続で準備する | 0 | -2122。カーソルとその文はそのまま | 先にカーソルを `CLOSE` するか、別の文名を使う | `PST191` |
| MODE=ANSI または ISO で、トランザクションが終わった後に準備済みのデータ定義文を実行する | `EXECUTE` で実行 | `PREPARE` で実行し、`EXECUTE` でプログラムが止まる（`USQ122`） | `COMMIT` の後で準備し直すか（9-10）、`EXECUTE IMMEDIATE` を使う | `PST210` |
| MODE=ANSI14 または ANSI13 で、トランザクションが終わった後に準備済みのデータ定義文を実行する | `EXECUTE` で実行 | `PREPARE` で実行し、最初の `EXECUTE` は 0 を返して何もしない | 実行したい場所で準備するか、`EXECUTE IMMEDIATE` を使う | `PST314` |
| MODE=ANSI または ISO で、`COMMIT` や `ROLLBACK` の後に `PREPARE` し直さずに文をもう一度実行する（ループの中の INSERT など） | 実行 | トランザクションが終わった後の最初の `EXECUTE`、`OPEN` または `DESCRIBE` でプログラムが止まる（`USQ127`） | `COMMIT` のたびに `PREPARE` し直すか、`--unspecified USQ127=unguaranteed` を指定する（警告を出して実行する） | `PST296`、`PST297`、`PST298` |
| RELEASE_CURSOR=YES で、`PREPARE` し直さずに、文をもう一度実行する、実行した後に `DESCRIBE` する、または `CLOSE`、カーソルを閉じた `COMMIT` や `ROLLBACK`、エラーになった `OPEN` の後にそのカーソルをもう一度開く | 実行 | その `EXECUTE`、`DESCRIBE`、`OPEN` でプログラムが止まる（`USQ129`） | `EXECUTE` や `OPEN` のたびに `PREPARE` し直すか、RELEASE_CURSOR=NO を使うか、`--unspecified USQ129=unguaranteed` を指定する（警告を出して実行する） | `PST332`、`PST333`、`PST334`、`PST337`、`PST339`、`PST346`、`PST347`、`PST360`、`PST361` |
| `COMMIT` など、コミットする文が ORA-02091 "transaction rolled back" で終わった後も処理を続ける | トランザクションが続いているものとして、カーソルと LOB ロケータを使う | `ROLLBACK` の後と同じ。11.2 以降のリリースでは、WITH HOLD のカーソルの `FETCH` でプログラムが止まり（`USQ077`）、LOB ロケータを使う文でも止まる | `COMMIT` の後で SQLCODE を調べる。カーソルは `OPEN` し直し、LOB は問い合わせ直す | `PST317` |
| `AT` のホスト変数が変わった後など、文を `PREPARE` とは別の接続で実行する、開く、または記述する | そこで実行 | そこでプログラムが止まる（`USQ126`） | その接続で `PREPARE` するか、`--unspecified USQ126=unguaranteed` を指定する（警告を出してそこで実行する） | `PST280`、`PST291`、`PST281` |
| `EXECUTE` または `EXECUTE IMMEDIATE` で問合せを実行する | Java では 0、応答を使う場合はどの方法でも 0。データベースでは `run` とコンパイルしたプログラムがクライアントのエラーで止まった | そこでプログラムが止まる（`USQ133`） | カーソルを使うか、`--unspecified USQ133=unguaranteed` を指定する（警告を出して問合せを実行し、行は捨てる） | `PST348`、`PST349`、`PST355`、`PST350` |
| `DESCRIBE BIND VARIABLES` の後に、SQLDA の `SQLDFND` より後ろで `SQLDNUM` までの要素を読む | プログラムが前に入れた値のまま | データ型コードと名前の長さは 0（11-11、11-23） | `DESCRIBE` の前ではなく後で設定する | `PST367` |
| 問合せでない準備済みの文のカーソルを開く | データベースではプログラムが止まる。応答では `rows` のある応答を使う | その文を実行する（[下記](#問合せでない文の-open)）。応答ではその文の応答を使う | データベースでは不要。応答ではその文に `row-count` を与える | `PST195` |

`PST194` は `not prepared` を表示します。

```cobol
           EXEC SQL PREPARE S1 FROM
             'DELETE FROM NO_SUCH_TABLE' END-EXEC.
           IF SQLCODE < 0
             DISPLAY "not prepared"
           ELSE
             EXEC SQL EXECUTE S1 END-EXEC
           END-IF.
```

`PST213` は毎回、表を空にします。

```cobol
           PERFORM 2 TIMES
             EXEC SQL INSERT INTO CBL_PS213 VALUES (1, 'a')
               END-EXEC
             EXEC SQL PREPARE S1 FROM 'TRUNCATE TABLE CBL_PS213'
               END-EXEC
           END-PERFORM.
```

`PST297` は、MODE=ANSI で必要なように、`COMMIT` のたびに文を準備し直します。

```cobol
           PERFORM 2 TIMES
             EXEC SQL PREPARE S1 FROM
               'INSERT INTO CBL_PS297 VALUES (1, ''a'')' END-EXEC
             EXEC SQL EXECUTE S1 END-EXEC
             EXEC SQL COMMIT END-EXEC
           END-PERFORM.
```

`PREPARE` をループの前に置くと、2 回目の `EXECUTE` でプログラムが止まります（`PST296`）。メッセージは "as COMMIT ended the transaction after the PREPARE of S1" です。`--unspecified USQ127=unguaranteed` を指定するか、`cobaltite.toml` の `[unspecified]` に `rules = { USQ127 = "unguaranteed" }` と書くと実行され、2 行とも入ります（`PST298`）。

`PST212` は同じカーソルを 2 つの接続で開きます。

```cobol
           MOVE "DB1" TO DBN.
           EXEC SQL AT :DBN DECLARE C1 CURSOR FOR SELECT 1 FROM DUAL
             END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE "DB2" TO DBN.
           EXEC SQL OPEN C1 END-EXEC.
```

### 問合せでない文の OPEN

カーソルの準備済みの文が問合せでないとき、`OPEN` は `EXECUTE` と同じようにその文を実行します（Pro\*COBOL Programmer's Guide 10.2、11-22、11-25）。ガイドのサンプル・プログラム 10 と 12 は、入力されたどの文にもこの形を使います。

- `USING` のホスト変数または記述子は、その文のものです。
- SQLCODE と `SQLERRD(3)`（処理された行数）は、その文の結果です。`DESCRIBE SELECT LIST` は 0 項目になります（11-25）。
- `OPEN` のたびにもう一度実行します。`CLOSE` は 0 になります。
- データ定義文は `PREPARE` で実行済みなので、その後の最初の `OPEN` は何もしません。2 回目は、2 回目の `EXECUTE` と同じように拒否します。
- このようなカーソルの `FETCH` は拒否します。結果を述べたページがないためです。
- 記述ファイルの応答を使うときは、`rows` のある応答ではなく、その文の応答（`row-count` 付き）を使います。

<a id="procobol-prepared-call"></a>

### PREPARE した CALL

`PREPARE` や `EXECUTE IMMEDIATE` のテキストにある `CALL` は、`EXEC SQL` の `CALL` と同じです（Pro\*COBOL Programmer's Guide 10.2、6-16）。ルーチンが OUT や IN OUT のパラメータに与える値と、`INTO` のある関数の値は、`USING` のホスト変数に入ります（9-22）。そのカーソルの `OPEN` も同じです（11-22）。

```cobol
01 RATE-NO PIC S9(4) COMP VALUE 7.
01 RATE PIC S9(3)V99 COMP-3 VALUE 0.
01 RATE-I PIC S9(4) COMP.
01 SHOWN PIC Z9.99.
01 STMT PIC X(40).
PROCEDURE DIVISION.
    MOVE "CALL SET_RATE(:NO, :NEW)" TO STMT.
    EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
    EXEC SQL EXECUTE S1 USING :RATE-NO, :RATE:RATE-I END-EXEC.
    IF SQLCODE = 0 AND RATE-I = 0
        MOVE RATE TO SHOWN
        DISPLAY SHOWN.
    STOP RUN.
```

- データベースでは、`SET_RATE` が 2 番目のパラメータに 1.08 を与えると、プログラムは ` 1.08` を表示します。
- `plsql = "interpreter"` では、プロシージャはプログラムが作成したものです。
- 記述の回答では、戻る値を `sets` に書きます。名前はホスト変数名かプレースホルダ名です。

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = "CALL SET_RATE(:NO, :NEW)"
sqlcode = 0
sets = { RATE = 1.08 }
```

拒否するものと、代わりの書き方：

| 場合 | メッセージ | 書き方 |
| --- | --- | --- |
| データベースかインタプリタで、`USING` にホスト表がある | `and blocks of PL/SQL; for a CALL write the block BEGIN ...; END; in its place` | `BEGIN P(:A); END;` |
| データベースかインタプリタで記述子か SQLDA を使い、パラメータが OUT か IN OUT、またはデータベースを使うときはデータベースがそれを示さない。`CALL` の実行前に拒否 | `a CALL with a descriptor or an SQLDA which gives the place-holder :A a value, or may give it one: name the host variables in USING` | `USING :V:I` |
| データベースを使うとき、`CALL` のテキストに SQL だけが持つ関数（`DECODE` など）があり、記述子を使う。すべてのパラメータが IN でも同じ。`CALL` の実行前に拒否 | `a CALL with a descriptor or an SQLDA whose text has a function which only SQL has, as DECODE, so that the database does not tell its parameters: write the function in PL/SQL, as CASE for DECODE, and name the host variables in USING` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` と `USING :V:I` |
| データベースを使うとき、同じで、`USING` に NULL テキストか短い `VARRAW` がある。静的でも PREPARE でも同じ。`CALL` の実行前に拒否 | `whether the CALL only reads a host variable, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` |
| 回答：`USING` にホスト変数、記述子または SQLDA があり、`other-sql` しかない。すべてのパラメータが IN でも同じ | `the description of the input has no answer for` | 上のような回答。記述子か SQLDA では `sets` を書かない |
| データベースを使う Java：PICX=CHARF の `PIC X` を OUT か IN OUT のパラメータに渡す。静的な CALL も同じ | `for which the JDBC driver has no CHAR bind of a size in bytes; write the block BEGIN ...; END; in its place` | `BEGIN P(:A); END;` |
| データベースを使う Java：データベースが向きを示さないパラメータに値を渡す。静的な CALL も同じ | `which the database does not tell, as where the user may not call DBMS_SQL: write the block BEGIN ...; END; in its place` | 同じ |
| データベースを使う Java：そのような `CALL` のパラメータに値を渡す。静的な CALL も同じ | `which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` |
| データベースを使う Java：そのような `CALL` のパラメータに PICX=CHARF の `PIC X` を渡す。静的な CALL も同じ | `write the function in PL/SQL, as CASE for DECODE, and write the block BEGIN ...; END; in its place` | `EXECUTE BEGIN P(CASE WHEN 1 = 1 THEN 2 END, :A); END; END-EXEC.` |
| 問い合わせのときはコンパイルできなかった `CALL` が、実行では成功した | `as the database compiled it when it ran, but not when it was asked` | 同じ。記述子なら `USING :V:I` |

- データベースには `DBMS_SQL.PARSE` で問い合わせます。これは `CALL` をコンパイルするだけで、実行しません。記述子のある `CALL` の前と、Java では引数に値がある `CALL` の前に毎回問い合わせます。DBMS_SQL を呼び出せないユーザーでは、上のように拒否します。
- データベースを使うとき、テキストに SQL だけが持つ関数（`DECODE`、`DUMP`、`VSIZE` など）がある `CALL` は PL/SQL ブロックではありません。問い合わせは PLS-00204 になり、どのパラメータも示しません。`CALL` 自体を解析しても示しません。そのため、パラメータを知る必要があるところでは `CALL` の実行前に拒否します：記述子、Java で値があるか PICX=CHARF の `PIC X`、および `USING` に NULL テキストか短い `VARRAW` がある場合です。関数を PL/SQL で書き、`DECODE` は `CASE` にします。そうすれば問い合わせがコンパイルでき、`CALL` が実行されます。`plsql = "interpreter"` では、そのような `CALL` は実行され、ORA-06550 PLS-00204（SQLCODE -6550）になります。PLS-00204 の問い合わせはデータベースのものだけです。
- 回答を使い、`USING` にホスト表があって `other-sql` しかないとき、表は元のままで、SQLCODE は `other-sql` の値です。

結果が変わるプログラム：

| プログラム | 以前の結果 | 新しい結果 | 対処 |
| --- | --- | --- | --- |
| データベースを使うとき、PREPARE した `CALL` を実行し、プロシージャが値を与える | 項目は元の値のまま、SQLCODE 0 | 項目に値が入る。標識変数なしの NULL は SQLCODE -1405 | NULL になりうるときは標識変数を付ける |
| 同じこと、または `EXECUTE IMMEDIATE 'CALL ...'` を、`plsql = "interpreter"` で `connect` なしに行う | 回答か `other-sql` が代わりになった | プロシージャを実行し、そのエラーも出る。プログラムが作成していないものは -6576 | プログラムでプロシージャを作成するか、回答を使うために `plsql = "mock"` にする |
| `USING` にホスト変数（ホスト表ではない）、記述子または SQLDA がある PREPARE した `CALL` を実行し、`other-sql` しかない | `other-sql` の SQLCODE | 実行が止まる：回答がない | 回答を加える。ホスト変数なら `sets` を書き、記述子か SQLDA なら書かない |
| PREPARE した `CALL` が、VARYING か `VAR ... IS VARCHAR` に、長さフィールドの値より多い文字を与える | 値は失われた | 実行が止まる、`USQ096` | その前に宣言の長さを長さフィールドに `MOVE` する |
| PREPARE した `CALL` の 2 つの OUT パラメータに 1 つの項目を渡し、違う値を受け取る | 値は失われた | 実行が止まる、`USQ125` | それぞれに別の項目を渡す |
| データベースかインタプリタで、記述子か SQLDA を使う PREPARE した `CALL` を `EXECUTE` か `OPEN` で実行し、プロシージャが値を与える | 何も戻らなかった | `CALL` の前に止まる | `USING` にホスト変数を書く |
| ホスト表を使う PREPARE した `CALL` を、`connect` のないインタプリタにより行う | プロシージャは動かなかった | 止まる | `BEGIN P(:A); END;` |
| データベースを使うとき、テキストに SQL だけが持つ関数（`DECODE` など）がある `CALL` を実行する：記述子（すべてのパラメータが IN でも同じ）、または Java で値があるか PICX=CHARF の `PIC X` | 実行した | `CALL` の前に止まる | 関数を PL/SQL で書き、`DECODE` は `CASE` にし、`USING` にホスト変数を書く。Java では `CASE` を書き、PICX=CHARF の `PIC X` ではブロックにする |
| データベースを使うとき、NULL テキストか短い `VARRAW` を、テキストに SQL だけが持つ関数（`DECODE` など）がある `CALL` のパラメータに渡す | 実行した。NULL テキストは空白になり、静的な `CALL` の短い `VARRAW` は `USQ078` で止まった | `CALL` の前に止まる | 関数を PL/SQL で書き、`DECODE` は `CASE` にする |
| Java に翻訳し、`CALL` の IN パラメータに値を渡す、または値のある項目に OUT パラメータから NULL を受け取る。静的な CALL も同じ | `CALL` の実行後に止まった | 続行する | 翻訳し直す |
| Java に翻訳し、`CALL` の OUT パラメータの項目に値があり、ユーザーが DBMS_SQL を呼び出せない | 実行した | `CALL` の前に止まる | `BEGIN P(:A); END;` にするか、ユーザーに権限を与える |
| そのようなユーザーが、記述子で PREPARE した `CALL` を実行する | 実行したが、戻る値は失われた | すべてのパラメータが IN でも、`CALL` の前に止まる | `USING` にホスト変数を書くか、権限を与える |

テスト：`the_guide_of_a_prepared_call`、`a_prepared_call_with_answers_6_16_9_22`、`a_prepared_call_by_the_interpreter_6_16_9_22`、`a_prepared_call_with_the_database_6_16_9_22`、`parameters_of_a_call_which_the_database_does_not_tell_9_23`。

### データベースを使うテスト

インタプリタとコンパイルしたプログラムには cargo のフィーチャー `oracle` が必要で、実行時には Oracle Instant Client が必要です。`tools/oracle-test.sh` はコンテナで Oracle Database Free を起動し、`apps/cobaltite-cli/tests/oracle` のプログラムをそれで実行します（インタプリタとコンパイル後の両方）。データベースの代わりに各プログラムの答えでも実行し、どれも同じ結果になります。答えのないプログラムはデータベースだけが決めるもので、データベースがなければ拒否します。コンテナはその実行だけのもので、空いているポートを使います。`COBALTITE_ORACLE_KEEP=1` を設定すると、次の実行のために残るコンテナ `cobaltite-oracle` を使います。PL/SQL インタープリターのケースも Oracle で実行します。`tools/oracle-db.sh` だけを実行すると、データベースを起動して残します（コンテナ `cobaltite-oracle`）。ケースを測ったときと同じ Oracle Database Free 23.26.4 を、固定したイメージで使います。完全なマージテストは同じデータベースで同じテストを実行しますが、このスクリプトを使わず、自分で `cargo` を起動します。

JA16SJIS のデータベースは 2 つ目のコンテナで、`tests/oracle_sjis.rs` のためのものです。`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh` は、そのマシンで最初に実行したときに oracle/docker-images からイメージを作り（30 〜 40 分ほど。gvenzl のイメージは AL32UTF8 だけ）、コンテナ `cobaltite-oracle-ja16sjis` をポート 1522 で残します。接続文字列は `COBALTITE_ORACLE_JA16SJIS` にあります。`COBALTITE_ORACLE_JA16SJIS=start` を設定すると `tools/oracle-test.sh` もこれを起動します。このデータベースがなければ、これらのテストはスキップします。

`tools/oracle-test.sh` は、これらのコンテナの中にスイートごとのデータベース（PDB）を作ります。そのため、スイートどうしも、別の実行どうしも、互いの表に触れません。複数の実行が同じコンテナを同時に使えます。

| スイート | テスト | データベース |
| --- | --- | --- |
| `plsql` | `cobaltite-description` のケース | AL32UTF8、JA16SJIS |
| `oracle` | `apps/cobaltite-cli/tests/oracle.rs` | AL32UTF8、JA16SJIS |
| `sjis` | `apps/cobaltite-cli/tests/oracle_sjis.rs` | JA16SJIS |
| `settings` | `apps/cobaltite-cli/tests/settings.rs` | AL32UTF8 |

- `tools/oracle-pdb.sh` がテストの前にこれらを作り、それぞれにユーザー COBALTITE と SCOTT を置きます。テストの後に消し、テストが失敗したときも消します。1 つに約 8 秒、新しいマシンでの最初の 1 つは最大 2 分かかります。
- データベースの名前には、その実行のプロセスが入ります。プロセスがもうないデータベースは途中で失われた実行が残したもので、次の実行が消します。続いている実行のものは残ります。
- Oracle Database Free が持てるデータベースは 18 個で（MAX_PDBS）、FREEPDB1 もその 1 つです。空きが足りない実行は最大 20 分待ち（`COBALTITE_ORACLE_PDB_WAIT`）、その後は、いまあるデータベースを示して失敗します。
- `COBALTITE_ORACLE_SUITES="plsql settings"` は、そのスイートだけを実行します。
- スイートは順に実行します。`RUST_TEST_THREADS` と `COBALTITE_TEST_JOBS` を設定しなければ、同時に動くのは各スイートで最大 12 のテスト、1 つのテストの中で最大 6 つのプログラムです。
- `tools/oracle-pdb-test.sh` は、動いているコンテナでこれらをテストします。
- `tools/oracle-db.sh` だけを実行したときの接続先は FREEPDB1 で、使う人すべてが共有します。

`COBALTITE_ORACLE_SLOT` は、コンテナの 2 つの組から 1 つを選びます。より多くのデータベースを同時に使うためのものです。イメージは共有なので、2 つ目の組のために作るものはありません。

| スロット | コンテナ | ポート |
| --- | --- | --- |
| `task`（既定） | `cobaltite-oracle`、`cobaltite-oracle-ja16sjis` | 1521、1522 |
| `merge` | `cobaltite-oracle-merge`、`cobaltite-oracle-merge-ja16sjis` | 1531、1532 |

各インスタンスの PROCESSES は 400 以上です（`COBALTITE_ORACLE_PROCESSES`）。同時に動くテストの CONNECT が拒否されないためです。イメージでは 200 で、その約 90 はバックグラウンド プロセスです。すべて使われると、リスナーは CONNECT を TNS-12516 で拒否し、プログラムは接続なしで続き、次の文が ORA-01012 で失敗します。負荷の高いマシンでのマージのテストで起きました（実測と根拠は[証拠](../../evidence/README.md#oracle-のテスト用データベース負荷の下で拒否される-connect-とその後の-ora-01012t05822026-12-25)）。

- `tools/oracle-db.sh` は PROCESSES を spfile に書き、インスタンスを起動し直します。コンテナごとに 1 回で、コンテナはその値を保ちます。テストの実行がそこにデータベースを持っている間や、テストのユーザーが接続している間は、これを拒否します。
- `tools/oracle-test.sh` は最後に、実行の間にリスナーが記録した TNS の拒否と、各インスタンスが起動してから最も多かったプロセス数とセッション数を示します。この数には、同じコンテナでの別の実行も入ります。このマシンで動くそのスロットのコンテナだけが対象で、この報告が実行を止めたり終了コードを変えたりすることはありません。

データベースのテストは 1 つずつではなく同時に実行します。`tests/oracle` の各プログラムは自分の表（`CBL_...`）を作って消し、プログラムを実行するテストは最大 6 スレッドでそれを行い（`COBALTITE_TEST_JOBS`）、表を共有するプログラム（`nothing` と `nothing-ansi`）は順に実行します。`with_the_database_and_with_the_answers` と `in_java_with_the_database` は同じプログラムをユーザー COBALTITE で実行し、互いを待ちます：`loop` と `tables` がデータベースのエラーにスキーマ名を出す（`COBALTITE.CBL_EMP_PK`）ため、このユーザーは変えられません。

EC2 ビルド マシンでの実測：

- 変更前、プログラムを 1 つずつ実行して 330 秒：`in_java_with_the_database` 162 秒、`with_the_database_and_with_the_answers` 131 秒、`refused_with_the_database` 21 秒、`samples_of_the_guide` 9 秒、`host_length_with_the_database` 2.5 秒、`cobaltite-description` のケース 2 秒。
- 変更後、すべて同時に実行：`apps/cobaltite-cli/tests/oracle` 24–30 秒、`cobaltite-description` のケース 1 秒。

### 先読みする行

データベースを使うとき、`OPEN` は `PREFETCH` のとおりに行を先読みします（Programmer's Guide 10.2、5-13、14-26）。プログラムは同じ行を同じ順に受け取りますが、問合せの中のゼロ除算のような行のエラーは、その行を含むまとまりを取り出す文で出て、そのまとまりの行は失われます。次の `FETCH` は ORA-01002 です。

| `PREFETCH` | `OPEN` が取り出す行 | 1、2、3、4 行目のエラーが出るところ |
| --- | --- | --- |
| 1。リリース 8.1 からの既定値 | 1 行目 | `OPEN`、2 回目の `FETCH`、2 回目の `FETCH`、4 回目の `FETCH` |
| 0。リリース 8.0 では常にこれ | なし | その行の `FETCH` |
| n | 1 から n 行目。その後は、残りがないとわかった `FETCH` ごとに n + 1 行 | |

- グループ関数が NULL を無視した警告（SQLWARN2）も同じで、そのまとまりから取り出す最初の `FETCH` で出ます。`GROUP BY` に `ORDER BY` を付けたときのように、データベースが最初のグループを返す前にすべてのグループを作る場合は、最初の `FETCH` で出ます。
- 選択リストの `NEXTVAL` は、先読みした行についても順序を進めます。どの `FETCH` も取り込まない行も同じです。
- ホスト表への `FETCH`、LONG 型か LOB 型の列、`SELECT INTO`、カーソル変数では先読みしません。
- `FOR UPDATE` カーソルと `CURRENT OF` が指すカーソルでは、`PREFETCH` の値にかかわらず先読みしません。行のエラーはその行の `FETCH` で出て、トランザクションが終わった後に行が渡されることはありません（3-16）。`WHERE` の中のエラーは、行をロックする `OPEN` で出ます。
- **影響を受けるプログラム：** 以前のバージョンでは、`run` とコンパイルでは `OPEN` が 0 を返し、行のエラーはその行の `FETCH` で出ました。Java では最初の行のエラーがすでに `OPEN` で出ていました。最初の行のエラーを `FETCH` で待つプログラムは、それを `OPEN` で受け取り、カーソルは開いていません。`OPEN` の後で SQLCODE を調べないプログラムは、そのカーソルの次の `FETCH` か `CLOSE` で止まります。これは点 [`USQ077`](../../unspecified-behaviour.md#exec-sql-の点) で、メッセージに原因が入ります：

  ```text
  not supported: FETCH C1 INTO :K, as the cursor C1 is not open: its OPEN, which fetches rows ahead and has their errors, ended with ORA-01476 (PREFETCH=1, 14-26; test SQLCODE after OPEN, or set PREFETCH=0): a program cannot fetch from a closed cursor ...
  ```

  `OPEN` の後でも SQLCODE を調べるか、オプションを無効にして `FETCH` でエラーになるようにします。`--precompiler-option PREFETCH=0` を使うか、ソースではその `OPEN` より前に書きます（5-13）：

  ```cobol
             EXEC ORACLE OPTION (PREFETCH=0) END-EXEC.
  ```

  `--unspecified USQ077=unguaranteed` では続行し、`FETCH` は ORA-01001、`CLOSE` は 0 になります。

- 何行を先読みするかをどのページも述べていないとき、行のエラーは点 [`USQ121`](../../unspecified-behaviour.md#exec-sql-の点) です。スクロール可能カーソル、0 以外の `MEMFORPREFETCH`、1 行の `FETCH` とホスト表への `FETCH` の両方があるカーソル、プログラムに `FETCH` がないカーソルが当たります。プログラムはその行の `FETCH` で止まります。`PREFETCH=0` にすれば疑問はなくなり、`--unspecified USQ121=unguaranteed` ではその `FETCH` でエラーになります。
- `OPEN` が n 行を取り出すことはガイドにあります（5-13、14-26）。次の点は Oracle Database Free 23.26.4 とそのクライアントで測っただけです（design/probes/procobol-sqlca）：その後のまとまりが n + 1 行であること、どの文が行のエラーや警告を受けるか、それとともに失われる行、どの `FETCH` も取り込まない行の `NEXTVAL`。
- テスト：`rows_which_an_open_fetches_ahead_14_26_5_13_usq121`、`no_row_of_a_cursor_for_update_after_commit_or_rollback_3_16`、`a_cursor_for_update_is_answered_by_the_database_3_16`、tests/oracle/sqlrows。

## COBOL でよく使うデータベース

プログラムがこのうちどれに接続するかは、方言ではなくプリコンパイラが決めます。[precompilers.md](../../execution/precompilers.md) を参照してください。

COBOL プログラムがデータに使うもの、アクセス方法、手続き型言語（あれば）：

| データベース | COBOL からのアクセス | 手続き型言語 |
|---|---|---|
| Oracle | Pro\*COBOL（`EXEC SQL`） | PL/SQL |
| Db2 for z/OS と Db2 LUW | COBOL の SQL プリコンパイラー | SQL PL |
| Informix | ESQL/COBOL | SPL |
| PostgreSQL | GnuCOBOL の OCESQL、ODBC または JDBC | PL/pgSQL（ほかの PL/\* も） |
| MySQL、MariaDB | OCESQL、ODBC または JDBC | ストアド プログラム（SQL/PSM 風） |
| SQL Server、Sybase | Micro Focus OpenESQL（ODBC）、T-SQL 方言 | T-SQL |
| SQLite | GnuCOBOL などが SQL インターフェースや拡張で | 独自のものはない |
| IMS | COBOL から DL/I 呼び出し | なし（DL/I で SQL ではない） |
| IDMS | IDMS の COBOL 方言の DML | なし（その DML） |
| CICS 下の VSAM、Micro Focus・ACUCOBOL-GT Vision・RM/COBOL のファイル | ファイル入出力とランタイム呼び出し | なし |
| Fujitsu NetCOBOL、Hitachi COBOL2002 | ODBC または JDBC で上記のデータベースへ、Hitachi は HiRDB も | データベースによる |

Cobaltite の PL/SQL インタープリターが扱うのは Oracle の PL/SQL、つまり Pro\*COBOL のブロックだけです。ほかのデータベースの手続き型言語は実行しません。Db2 SQL PL と Informix・Teradata の SPL はそれぞれの言語、OpenESQL 経由の T-SQL は Micro Focus OpenESQL の SQL（下記「OpenESQL」）、PostgreSQL の PL/pgSQL や MySQL のストアド プログラムは Cobaltite が解釈せず、ISO/IEC 9075-4（SQL/PSM）という標準の手続き型言語もこれらのデータベースのそのままの言語ではありません。

各地の COBOL プログラムを読み、実行し、テストする汎用ツールを作るなら、COBOL プログラムでの使用量に応じた対応の順は次のとおりです：

1. Oracle PL/SQL（Pro\*COBOL）：このリポジトリのインタープリターです。プロシージャー、関数、パッケージ、カーソル、コレクション、ブロック内の静的 SQL を扱います。
2. Db2 SQL PL（Db2 for z/OS と Db2 LUW）：メインフレーム COBOL の最大の SQL データベースです。複合文、例外ハンドラー、カーソル、動的 SQL は PL/SQL に近いですが、意味論・SQLCODE・SQLSTATE は Db2 のものなので、PL/SQL インタープリターの一つのモードではなく独立したインタープリターにします。
3. Micro Focus OpenESQL とそのオプション、および SQL Server が受ける T-SQL：これはプリコンパイラーの SQL と文（下記「OpenESQL」）で、手続き型言語ではありません。T-SQL インタープリターは COBOL が呼ぶストアド プロシージャー（変数、IF と WHILE、TRY/CATCH、関数、一時表）だけを、実測の必要に応じて広げます。
4. Informix SPL（ESQL/COBOL）：Informix のストアド プロシージャーで、古い金融システムに残っています。
5. PostgreSQL の PL/pgSQL、続いて MySQL・MariaDB のストアド プログラム：COBOL では少なく、オープンソースのデータベースへの移行で主に見られます。
6. ISO/IEC 9075-4（SQL/PSM）：これをそのまま実行するデータベースはなく、標準の参照にとどめます。
7. IMS DL/I、IDMS DML、VSAM とベンダーのファイル（Micro Focus、ACUCOBOL-GT Vision、RM/COBOL）：手続き型言語ではありません。汎用ツールに必要なのは呼び出し、DML 方言、ファイルの意味論で、CICS と IMS などの章および入力の説明にあります。

Pro\*COBOL の枠組み（ホスト変数、SQLCA、答え、埋め込み SQL）は共通です。手続き型言語ごとに別の crate とし、それぞれのデータベースのマニュアルとエラーコードに従います。このリポジトリでは Oracle Database Free 23.26.4 で照合し、PostgreSQL と MySQL/MariaDB はオープンソースのデータベースとして実行して照合できます。Db2、SQL Server、Informix、メインフレームのシステムは、それぞれのマニュアル、エラーコード、実際のプログラムのサンプルに従います。
