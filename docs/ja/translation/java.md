# Java への変換：その仕組み

この文書は英語版 [`docs/translation/java.md`](../../translation/java.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `5bec3e5e` です。

COBOL を Java にどう変換するかを、`crates/cobaltite-java` を変更する人向けに説明します。

関連：[native](native.md) · [compatibility](../dialects/compatibility/README.md) · [文書の目次](../README.md#文書の目次)

`crates/cobaltite-java` を変更する人のための文書です。サポートされているものは [compatibility.md](../dialects/compatibility/README.md#java-への変換) にあります。

## 目標

- Java のコードは人が読み、保守するためのものです。COBOL を実行する手段ではありません：それは `cobaltite run` の役目です。
- 段落はメソッドに、集団項目はクラスに、レベル 88 はメソッド `isXxx()` になり、注記は残します。COBOL のためにコードが醜くなる場合、醜くなるのはその箇所だけです。
- プログラムが黙って別のことをすることは決してありません。可能な場合は注記を付けます。サポートしないものはエラーで拒否し、おおまかに変換することは決してしません。
- 仮定にすぎない規則は、`compile` と同じく変換のときにエラー出力に示し、Java のコードには書きません。
- ランタイムはできるだけ小さくします：`Cobol.java` と、プログラムが必要とする `CobolFile.java`、`KeyedFile.java`（索引ファイルと相対ファイル）、`CobolSort.java`、`HexFloat.java`（IBM の浮動小数点）、`Functions.java`（`SQRT`、`RANDOM` など）、`CobolMarkup.java`（JSON と XML）です。`main` はすべての実行で入力の記述を読むため、`main` のあるプログラムには `CobolDescription.java` と、それが使う `CobolSql.java`、`CobolDatabase.java`、`Unspecified.java`、`HexFloat.java`、`Functions.java` も必要です。

## 何がどこから来るか

構造は構文木から、意味は `cobaltite_ir::lower()` から来ます。両者はソース中の位置と、それを取り込んだ文（`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE`）で対応付けます。そのため `PROCEDURE DIVISION` に何度も取り込まれた同じファイルは、複写ごとに別の位置になります（`syntax.rs` の `position`。IR の `source_place` と同じ）。何が正しいかはインタプリタが決め、テストはインタプリタと比較します。

プログラムは互いに呼び出しうるので、`translate()` はすべてのプログラムを一度に受け取ります：

1. すべてを変換（lower）します。Java に対応するものがないコンパイラの規則を必要とするものは、その規則の名前とともに拒否します（`rules.rs`）。ソース単位中のすべてのプログラムのデータ項目には、ほかのどれとも重ならない番号を付けます（`nest.rs`）。
2. `World`（`calls.rs`）は名前、クラス、誰が誰を呼び出すかを持ちます。再帰は拒否します。どのパラメータが記憶域を共有するかも求めます（`sharing.rs`）。
3. すべてのプログラムの単位（`procedures.rs`）とフィールド（`data.rs`）を求めます。入れ子のプログラムのものは、それを囲むものの後です。
4. メソッドを書きます。入れ子のプログラムのものが先です。これが終わって初めて、どの集団項目が全体として使われ、そのため `text()` と `set()` を必要とするかが分かります（`stored.rs`）。
5. 宣言とクラスを書きます。

## 決めたこと

### EXEC SQL

- `EXEC SQL` は純粋な Java のままです：JNI もネイティブ・ライブラリも使いません。
- EXEC SQL の規則は二つの実装を持ちます：
  - Rust の `cobaltite_description::sql`。`cobaltite run` とコンパイルされたプログラムが使います；
  - Java の `CobolSql.java` と `CobolDescription.java`。
- Java の実装はメソッドごとに Rust の実装に従い、コメントに Rust のメソッド名（`Memory::bytes` など）を書き、エラーのテキストと入力の記述が記録するテキストも同じです。
- 共有するテストが両者を同じに保ちます：
  - `crates/cobaltite-interp/tests/sql/cases.rs` に EXEC SQL のテストがあり、どれもマニュアルのページに対応付けられています；
  - `crates/cobaltite-java/tests/sql.rs` はそのファイルをインクルードします：各テストはまずインタプリタで実行され、次にそのプログラムが Java に翻訳されて実行されます；
  - 表示する内容、実行が終わる理由、記述が各文について記録するもの（文のテキスト、動的 SQL 文、ホスト変数の値、SQLCODE）は、バイト単位で同じでなければなりません。
- Java がまだ実行しないテストは `crates/cobaltite-java/tests/sql.rs` の `NOT_YET` に理由とともにあります。`not_yet_are_tests` が、それぞれの名前が `cases.rs` のテストであることを検査します。
- 入力の記述は、環境変数 `COBALTITE_INPUT` が示すファイル（コンパイルされたプログラムと同じ）、またはシステム・プロパティ `cobaltite.input` が示すファイルです。それがないと、`EXEC SQL` を含むプログラムは開始前に終わります。`run` と同じです。
- 入力の記述があるとき、プログラムは `run` やコンパイルされたプログラムと同じようにファイルを見つけます（[入力](../using/input/README.md)、キー `files` と `other-files`）。`EXEC SQL` がなくても同じです。
  - `files` は、ファイルが ASSIGN された名前でその場所を示します。パスは記述のフォルダーからで、名前は同じ大文字小文字でも、ASCII の大文字小文字だけが違っても構いません。
  - `other-files = "environment"` がないと、`files` が場所を示さないファイルを開くと `run` のメッセージで実行が終わります。それまでにプログラムがしたことはそのままです。
  - それがあれば、そのようなファイルは記述がないときと同じく名前で見つけます。
  - 記述が与えられていれば、`main` は必ずプログラムの開始前にそれを読みます（`CobolDescription.describe`）。Java が拒否するものは、何も実行しないうちに拒否します。翻訳したプログラムの `main` を通らずに動くプログラム（別に翻訳して Java のコードから始めるものなど）は、最初の文の前に記述を読みます（`run` の先頭の `Cobol.describe`）。
  - 記述があるとき、日付と時刻は `run` と同じくその `now` です（`Cobol.time`）。ある時刻で止まったもの、または `"computer"` です。`now` がなければ、日付や時刻を求めるプログラム（`ACCEPT FROM DATE` など、`CURRENT-DATE`、`WHEN-COMPILED`、`SECONDS-PAST-MIDNIGHT`）はそこでインタプリタのメッセージで終わります。止まった時刻を進める `tick` は拒否します（テスト `description_without_sql_files_or_stop_docs_using_input`）。
  - テスト：`files_which_the_description_places_docs_using_input`（`crates/cobaltite-java/tests/files_and_calls.rs`）。同じプログラムをインタプリタと Java で実行します。
- 各文は IR から作る `CobolSql.Statement` 定数です。実行すると、生成されたコードが各ホスト変数の `Cobol.Area` を `CobolSql` に渡し、`CobolSql` がプログラムと同じようにそのバイトを読み書きします。
- 値が不明なバイト（`UNSAFE_NULL=YES` や ORACA の統計値など）は、読まれる箇所でプログラムを終了させます。インタプリタと同じです。
- ASCII 以外の文字のデータ：データ項目のバイトは 1 バイトごとに 1 つの Java の `char`（X'00' から X'FF'）で、`DISPLAY` はそのバイトをそのまま書きます（`Cobol.outPrint`、`Cobol.errPrint`）。そのためバイトはインタプリタと同じです。リテラル、figurative 定数、初期値にはどのバイトも置けます。
- national データの使い方のうち 2 つは変換の時点で拒否します：national 編集項目への `MOVE` と、`USAGE NATIONAL` の数値を単独で使うことです。集団の一部としては変換します。
- national 項目（`PIC N`、UTF-16、上位バイトが先）と Oracle クライアントの文字セット：`PIC N` の項目は UTF-16 のバイトを持ち、そこへの `MOVE` とそれとの比較はインタプリタと同じく変換します（`Cobol.nationalOf`、`Cobol.nationalPad`、`Cobol.compareNational`：national でないテキストは UTF-8、短い方の後ろには national の空白 X'0020' を補います）。`NLS_LANG` と `NLS_NCHAR` の文字セットは `sql/nls.rs` と同じです（Pro\*COBOL Programmer's Guide 12.2、4.33、4.34）：US7ASCII、AL32UTF8、UTF8、JA16SJIS、JA16SJISTILDE、JA16EUC、JA16EUCTILDE、AL16UTF16。日本語の文字セットは Oracle AI Database 26ai Free 23.26.4.0.0 の写像です：JDK の文字セット `windows-31j` と `EUC-JP` の写像に、`nls.rs` が述べる TILDE の文字セットの波線などの写像、`ONE_WAY_SJIS` と `ONE_WAY_EUC` の片方向のコード、Shift_JIS の利用者定義文字 X'F040' から X'F9FC'、および X'EAA5' から X'EAFC' と文字のないバイトの拒否を加えたものです。テスト：データベースとともに動くプログラム nls、varsend、descvals、および `cases.rs` の `literals_in_the_encoding_of_the_source`、`host_text_in_the_character_set_of_the_client`、`var_and_arraylen_of_pro_cobol`、`ansi_types_of_bytes`、`warnings_of_pro_cobol`、`oracle_method_4`。
- 最初のプログラムのパラメータ（記述の `parm` と `parameters`。`given.rs` と同じように埋めます）：
  - `main` はパラメータの領域を `CobolSql.parameters` に渡し、そこで記述の値を入れ、残りは `rest` に従って空白、LOW-VALUE、初期値または値の分からないバイトにします；
  - `parm` と `parameters` のテキストは、その文字のソースのエンコーディングでのバイトとして入ります。インタプリタとネイティブコードと同じです（`given::text_bytes`、`give_in`；GUID-12D27CD2）。そのエンコーディングにコードがない文字、または複数ある文字（∪ は Shift_JIS の X'81BE' と X'879B'）は同じメッセージで拒否します（`CobolSql.textBytes`。Shift_JIS と EUC-JP のコードは `Cobol.nameOf` から作ります）。`parm` の長さはプログラムの開始時にそのバイトで数え、記述を読むときは文字で数えます。national 項目には UTF-16 が入ります。UTF-8、Shift_JIS、EUC-JP、ISO-8859-1、US-ASCII 以外のエンコーディングでは ASCII 以外のテキストを拒否します。Java は `not supported in Java` のメッセージで拒否しますが、インタプリタは書き込みます。Shift_JIS の外字（U+E000 から U+E757）は cobaltite-core と同じく X'F040' から X'F9FC' に戻します。¥、‾、− は復号して戻るコードがないため、cobaltite-core と同じく拒否します。メッセージはデータ項目の名前を記述での書き方で示し、テキストは Rust の `{:?}` と同じように書きます（`CobolSql.printable`：Rust がエスケープするコードポイントの表で、テスト `debug_escapes_what_rust_escapes` がそれをビルドする Rust と照合します）。テスト：`crates/cobaltite-java/tests/sql.rs` の `description_texts_*`。インタプリタと照合し、ソ（X'835C'）と表（X'955C'）を含みます；
  - 項目はインタプリタと同じ、IR のデータの `given::Item` で、種類、表、BASED のレコードを持ちます。そのため値は `given::give_in` と同じように入ります：
    - 数値は数値項目に入り、浮動小数点の項目は数値だけを受け取ります；
    - JUSTIFIED RIGHT の項目にはテキストが右端に入ります；
    - ポインタとオブジェクト参照はそのバイトだけを受け取り、`rest = "spaces"` と `"initialized"` では NULL になります；
    - 添字は出現を指定し、`rest = "initialized"` はすべての数値項目、浮動小数点項目、数字編集項目の各出現に ZERO を入れます（`Z9` は ` 0`）；
    - 名前はプログラムの文字のままで、メッセージでも同じです；
    - ほかの領域の名前や、埋めているパラメータより後のパラメータの名前は、インタプリタと同じ言葉で拒否します。
    テスト：`crates/cobaltite-java/tests/sql.rs` の `description_parameters_*`。インタプリタと照合します；
  - プログラムは記述が与えるものだけで呼ばれます：`parm` では長さの 2 バイトとテキストのバイト、`parameters` では各レコードのバイト（その後のより長い REDEFINES はそれを超えます）で、末尾で省いたパラメータはありません。`Cobol.reach` が、文が読み書きするパラメータの各場所をインタプリタの `range_at` と同じように検査します。文が必ず達する場所は文の前に、ほかの場所はオペランドを評価するところで検査します。たとえば `K > 0 AND T(K)` の後半や、`STRING` のあふれる前の項目です。メッセージも同じです：`C goes up to byte 102, but the program was called with something of 6 bytes`、`Q is used, but the program was called without it`。テスト：`crates/cobaltite-java/tests/sql.rs` の `description_parm_shorter_than_the_parameter` と `description_parameters_shorter_than_their_area`；
  - 値の分からないバイトは私用領域の文字（`\uE000` から）で、理由ごとに一つです。そのため MOVE、STRING、UNSTRING、INSPECT はほかの文字と同じようにそれを運びます；
  - インタプリタが検査するところ（インタプリタの `unknown.rs` と `strings.rs`）では Java も検査します。データ項目を読む文の前（`Cobol.known`。添字、部分参照、アドレスによってその場所がないことがあれば `Cobol.knownIfFound` で、ない場所は文に任せます）、条件の中、そして STRING、UNSTRING、INSPECT、TRIM が比較や区切りをするところです。メッセージはインタプリタと同じくデータ項目の名前を示します；
  - SQL 側はこれらの文字を値の分からない範囲として扱い、PART 付きの部分テキストに使います；
  - これらの検査があるのはパラメータを持つ最初のプログラムだけで、ほかのプログラムの翻訳は変わりません。
  記述がないとき、最初のプログラムにはパラメータが 1 つもありません。`main` がそれを `argumentsGiven` に入れ、実行はパラメータを使う文または比較の位置で `P is used, but the program was called without it` を出して終わります（HRLHLHPDF620S001）。そのようなパラメータの `ADDRESS OF` は `NULL` です。バイトを一つも使わないためです。あふれた後の `STRING` のように、すべての作用対象を使うとは限らない文は、パラメータに達したときだけそれを使います。記述があるとき、記述が与えないパラメータも同じです。プログラムのクラスを自分で呼ぶ Java のコードには影響しません。テスト：`crates/cobaltite-java/tests/first_without_parameters.rs`、`refused_when_run.rs`。
  テスト：`cases.rs` の `text_known_in_part`。
- Java は当面 `plsql = "interpreter"` を拒否し続けます。データベースと記述の応答（`"database"` と `"mock"`）は Java でも PL/SQL のブロックを実行し、PL/SQL のインタープリターは任意で二番目のものです。

### JSON と XML

`JSON GENERATE`、`JSON PARSE`、`XML GENERATE` は、Java でも `cobaltite run` と同じ動作をします。`cobaltite_description::markup` の規則を、`CobolMarkup.java` にメソッド単位でもう一度書いています。

- 文はクラスの定数で、serde が書き出す JSON から作ります。項目の名前、種類、位置を持つので、文のコードは集団の記憶域を渡すだけです。
- これらの文のレコードは、`EXEC SQL` のレコードと同じく `Cobol.Area` です。
- `JSON-CODE`、`JSON-STATUS`、`XML-CODE` は、最も外側のプログラムのフィールド `jsonCode`、`jsonStatus`、`xmlCode` です。`ON EXCEPTION` はそれらを調べる `if` になります。
- どのマニュアルでも決まらない動作は、文と一緒に保持しているインタプリタの文で拒否します。
- 入力の記述のために記憶域に不明なものが残っている間、これらの文はインタプリタと同じく実行を終了させます。`Cobol.Area` の外にあるコピーだけが残っている場合、Java はそれを検出しません。

次のものは変換の時点で拒否します：

- `XML PARSE`
- 位置や長さが末尾にない `OCCURS DEPENDING ON` に依存する項目
- 長さが項目に依存する集団の一部分
- GnuCOBOL での `DISPLAY` の `NOT ON EXCEPTION`。`END-DISPLAY` がないと、外側の文の句を取ってしまいます

インタプリタのテストが、そのまま Java のテストです：

- `crates/cobaltite-interp/tests/markup/cases.rs` と `unspecified.rs` にテストがあり、cobc 3.2 で実測した文は `cobc.txt` にあります。
- `crates/cobaltite-java/tests/markup.rs` は両方のファイルを取り込み、各プログラムを両方で実行して、表示した内容と終了の理由を比較します。その `REFUSED` は、変換が拒否するプログラムを含むテストの一覧です。

### JDBC によるデータベース

`[database]` とその `connect` があると（[input.md](../using/input/databases.md#procobol-のデータベース)）、Java ランタイムは Pro\*COBOL の文を Oracle JDBC ドライバで実行します（`CobolDatabase.java`）。送るテキストとバインド変数、およびその順序は、`run` が ODPI-C で送るものと同じです。ドライバが OCI と同じことをできないところでは、プログラムは理由とともに拒否され、代わりのものは作りません。

- **ドライバ**は Cobaltite に含まれません。`ojdbc11.jar`（JDK 17 以降）をクラスパスに置きます。ないと、`[database]` の `connect` のあるプログラムは、データベースに渡す最初の文で、その旨を言って終わります。テストは Maven Central の ojdbc11 23.26.4.0.0（`https://repo1.maven.org/maven2/com/oracle/database/jdbc/ojdbc11/23.26.4.0.0/ojdbc11-23.26.4.0.0.jar`、SHA-1 `109dbf464e05f2f1770ea05df582170f069c2d29`、Oracle Free Use Terms and Conditions）で、Oracle Database Free 23.26.4 に対して行いました。
- **`plsql`** は Rust と同じです。`"database"`（`connect` があるときの既定）ではデータベースが PL/SQL のブロックを実行し、`"mock"`（ないときの既定）では記述の応答がその代わりになります。`"interpreter"` は拒否されます。PL/SQL インタプリタは Java ランタイムにありません。
- **`kind = "oracle:V"`**：CONNECT は `run` と同じくサーバのメジャー・バージョンを確かめます。Java はドライバの `DatabaseMetaData` から読みます。
- **テスト**は `apps/cobaltite-cli/tests/oracle.rs` の `in_java_with_the_database`（`tools/oracle-test.sh`）です。
  - `apps/cobaltite-cli/tests/oracle` の各プログラムを翻訳し、`javac` でコンパイルし、データベースとともに実行します。
  - 出力は `<name>.out`、ドライバのメッセージの書き方が違うところでは `<name>.jdbc.out`（下記）でなければなりません。
  - 両ランタイムは送ったものをログに書きます。`run` は `COBALTITE_DATABASE_LOG`、Java はシステム・プロパティ `cobaltite.database.log` です。二つのログは同じでなければならず、各 ROWID は表を作り直すたびに変わるので `ROWID` とします。
  - Java が拒否するものは理由とともに `REFUSED_IN_JAVA` にあります。
- **文のテキストのコード**（`CobolSql.Codes`、`Sql::codes`）：Java は `run` と同じく、NLS_LANG の文字セットで複数のコードを持つ文字について、ソースまたは動的 SQL のホスト変数が持つコードを保持します。たとえば ≒ の X'8790' です（Pro\*COBOL Programmer's Guide 12.2、4-33）。JDBC はテキストを文字として受け取ります。別の文字セットのデータベースはそのコードをその文字に変換するので、Java は `run` と同じようにテキストを実行します。NLS_LANG と同じ文字セットのデータベースはコードをそのまま保持するので（GUID-372A5104）、Java はそこでそのようなテキストを拒否します（`codesKept`）。ドライバは文のテキストを `java.lang.String` としてしか受け取らず（`prepareStatement`、`prepareCall`）、UCS2 から変換します（JDBC Developer's Guide 19 と 23、4.4.3、GUID-CFA6BCB6）。`oracle.sql.CHAR` がバイトを保つのはバインド値のときだけです（[根拠](../evidence/sql.md#jdbc-bytes)）。
- **ホスト変数のバイト**（`Bind.sent`）：バイトが ASCII でないバインド変数のテキストは、ホスト変数のバイトを保持します。NLS_LANG と同じ文字セットで AL32UTF8 のデータベース（ドライバがバイトを保つと実測済み、`CobolDatabase.DRIVER_KEEPS`）はそれをその文字セットの `oracle.sql.CHAR` として受け取り、ドライバはそのまま送るので、その文字セットの文字でないバイト（AL32UTF8 の X'FF'。`sentChars`、`tests/oracle/samecharset-bytes.cbl`、Method 4 のバインド変数は `samecharset-bnddv.cbl`）もそこでは拒否しません。PL/SQL ブロックの中では引き続き拒否します。CLOB への LOB WRITE のバッファも拒否します。ドライバは CLOB を文字としてしか受け取らないためです（`Clob.setString`、`samecharset-lobwrite.cbl`）。ログは `run` と同じくそのバイトとコード付きの文のテキストを書き、`dynamic_text_with_other_codes_in_java_guid_372a5104` が二つのログを比べます。接続の文字セットの Oracle ID が得られないときは、文を拒否し、文字として送ることはしません。テスト：`cases.rs` の `dynamic_text_with_its_codes_guid_372a5104` と `tests/oracle.rs` の `dynamic_text_with_other_codes_in_java_guid_372a5104`。
- **ドライバがバイトを変換する、NLS_LANG と同じ文字セットのデータベース**：JA16SJIS のデータベースでは、ドライバは `oracle.sql.CHAR` のバイトを文字を経由して格納し、X'8790' を X'81E0' として格納し、列を UTF-8 で返します（[根拠](../evidence/sql.md#jdbc-bytes)）。ほかの文字セットは実測していないので、バイトを保つのは AL32UTF8 だけとみなします。そこではランタイムはテキストを文字として送ります（`setString`、orai18n.jar は不要）。ただし文字ではバイトが保たれないテキストはそのまま送ります。
  - コードが文字から戻らない（X'8790'、X'ED40'）か、文字でない（単独の X'82'、X'4182'）ホスト変数のテキストは、そのバイトの RAW として `NVL(UTL_RAW.CAST_TO_VARCHAR2(:n), :En)` に入れて送ります。`:En` は空のテキストで、そのバインドにより式は run のバインドと同じく最大 32767 バイトになります（PL/SQL Packages and Types Reference、UTL_RAW）。データベースはそのバイトをそのまま受け取り、NLS_LANG がデータベースの文字セットのときの OCI と同じです（GUID-372A5104）。`CobolDatabase.asBytes` がテキストのそのようなバインド変数ごとにこの関数をかぶせます。引用符は `bound` と同じ方法で読むので（`quoteEnd`）、両者は同じ印を見ます。コメントの中でも同じです。ログには `run` が送るテキストを書きます（`invalid-*`）。
  - ホスト表の行：ある行のテキストをこう送るとき、その列のすべての行のテキストもこう送ります（`bytesSent`）。そこでバイトが分からないテキストは、NLS_LANG の文字セットでのその文字のバイトとして送り（`rawBytes`）、X'8790' の隣の X'82A0' はそのバイトとして送ります（`table-82a0`）。
  - 拒否：RAW の 2000 バイトを超えるそのようなテキスト（`long-8790`、`table-long`）、その文字セットにない文字、そして PL/SQL ブロックや CALL の中で文字ではバイトが保たれないテキスト。そのバインド変数は値を返すことがあるためです（`call-8790`）。文字でバイトが保たれるテキストはブロックへ文字として送ります（`block-82a0`）。ブロックのホスト表の要素は拒否しません。バイトとして送ります（`blocktable-8790`、下記）。
  - orai18n.jar がないとき、ORA-17056 で失敗した接続は理由を示して拒否します。JVM で一度ログオンが成功した後、ojdbc11 23.26.4 は同じ JVM で JA16SJIS のデータベースへの 2 回目のログオンに失敗するためです。AT のデータベースなどがそうです（「ORA-17056: Non supported character set」、実測）。最初のログオンのときは、メッセージはそれが最初であると言います。orai18n.jar があれば両方つながります。テストは各プログラムをそれがある場合とない場合の両方で実行します（`second-logon.without-orai18n.out`）。

  - 問い合わせ（カーソル、SELECT INTO、動的 SQL）の CHAR と VARCHAR2 の列は、データベースが持つバイトとしてサーバーから受け取ります。ドライバにはそれを返す方法がないためです（[根拠](../evidence/sql.md#jdbc-stored-bytes-ja16sjis)）。問い合わせを `WITH COBALTITE_RAW (C1, ..., Cn) AS (query) SELECT ... FROM COBALTITE_RAW` で包み、そのような列はそれぞれ `UTL_RAW.CAST_TO_RAW(Ci)`（GUID-E837A246）、RAW の 2000 バイトを超えうるときは 1000 バイトごとの `DUMP(Ci, 16, start, 1000)`（GUID-A05793C9）にします。for_update_clause は外側の問い合わせの後に置きます。そこでは OF は WITH の列しか指定できません（ORA-00904）。OF はどの表の行をロックするかを決めるだけです（GUID-CFA006CA）。そのため 1 つの表の問い合わせでは OF を省きます（`CobolDatabase.forUpdate`）。コメントはテキストに残し、単語はコメントを除いて読みます。ログには問い合わせそのもののテキストを書きます（`CobolDatabase.raw`）。
  - RETURNING は、文字のホスト変数に入る各テキストをデータベースが持つバイトとして受け取ります（`returning-4182`、`returning-8790`）。returning_clause のそのような式 `e` はそれぞれ `DUMP(TO_CHAR(e), 16, start, 1000)` 33 個として返します。MAX_STRING_SIZE = EXTENDED のときの VARCHAR2 の 32767 バイトの分です（`CobolDatabase.returnedRaw`、GUID-A05793C9）。
    - TO_CHAR はどの値もデータベースの文字セットのテキストにします。Oracle が文字のホスト変数のために変換するのと同じです。CHAR データはそのまま、NUMBER や DATE はセッションの NLS 書式になります。
    - TO_CHAR が返すテキストはそれより長くならないので、文の実行後に拒否するものはありません。ランタイムが読んだ式の数が INTO と違う returning_clause は実行前に拒否します。
    - ログにはプログラムのテキストを書きます。
  - ブロックは各テキストを、包みの変数の `UTL_RAW.CAST_TO_RAW(Qk)`、つまり PL/SQL が持つバイトとして返します（GUID-E837A246、`block-4182`）。
  - ブロックの中の VARCHAR2 のホスト表（Programmer's Guide 10.2、6-10 から 6-13）は、ブロックの包みの局所表 `Qk` にします。そのため要素はバイトとして入り、バイトとして戻ります（`blocktable-4182`、`blocktable-8790`）。
    - ブロックの前に、要素はそのバイトの 16 進文字を持つバインドされた表から `UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW(..))`（UTL_RAW、GUID-E972F35F）で作ります。16 進文字はドライバがそのまま送ります。ブロックの後に `RAWTOHEX(UTL_RAW.CAST_TO_RAW(..))`（GUID-E837A246）で別のバインドされた表へ、同じ添字で戻します。
    - 要素のバイトはそのホスト変数のバイトで、X'8790' と X'ED40' も同じです。要素が 16383 バイトを超えうるときは、その 16 進文字が PL/SQL の VARCHAR2 に入らないので、超えるバイトを `UTL_RAW.CONCAT`（GUID-D193E419）と `UTL_RAW.SUBSTR`（GUID-B10F57A2）で 2 つ目の表に入れて送り、受け取ります（`blocktable-long`）。
    - 局所表の要素は 2 バイト文字 8000 個分の 16000 バイト、もっと必要なら 32767 バイトで、`run` のバインドと同じです（32767 バイト目は三つ目の表で送受信します）。表はブロックの中に何度あってもかまいません。要素 `:k(i)` やメソッド `:k.COUNT` によらず表全体を使うブロックは、実行前に拒否します。局所表は独自の型で、パラメータの型ではないためです（`blocktable-whole.java.out`）。
  - ブロックの中の CHARF のホスト変数（PICX の既定値）は、どのデータベースでも包みの変数 `CHAR(n BYTE)` にし、CHARF のホスト表はそのような要素の局所表にします。大きさはデータ項目のバイト数で、`run` のバインドと同じです（Programmer's Guide 19c、4.1.2.2 GUID-C6E97CC3、6.6 GUID-F737A34F、`block-4182`、`blocktable-charf`、`raw_route_host_tables_of_blocks_t0358`）。
    - ドライバは CHAR の表をバインドできません。要素は VARCHAR2 の表を通して、JA16SJIS のデータベースでは 16 進文字として送り、受け取ります。
    - ブロックがデータ項目より長い値を与えるときは、`run` と同じく `USQ051` です（`a_longer_value_for_a_charf_table_in_a_block_usq051`）。
    - NLS_LANG がデータベースと違う文字セットのとき、ブロックが読むだけのものは、その値のデータベースの文字セットでのバイト数の CHAR にします。ブロックが値を与えうるものは、`USQ051=measured` でもブロックの実行前に拒否します。そこでのバインドの大きさを PL/SQL が示さないためです。要素のバイト数がその文字セットで異なる表も拒否します。
    - 値がデータベースの文字セットの不完全な文字で終わるとき（JA16SJIS の X'82' や AL32UTF8 の X'E3' など）、`run` ではそのまま入りますが、Oracle は CHAR の変数からその文字を落とします（`a_charf_which_ends_with_an_incomplete_character_in_a_block_guid_c6e97cc3`）。ブロックが読むだけのホスト変数は、このときブロックの `IN CHAR` パラメーターにします。その文字は残り、空白を補って比較されます。ブロックが値を与えうるホスト変数と、ブロックに入るホスト表の要素は、ブロックの実行前に拒否します。
    - ブロックの実行前に拒否するもの：全体として使う CHARF のホスト表と、`EXEC SQL VAR` の CHARZ や LONG のホスト表（`host_tables_of_char_which_java_refuses_in_a_block_guid_f737a34f`）。NLS_LANG もデータベースも JA16SJIS のときは、全体として使う STRING、VARCHAR、LONG VARCHAR のホスト表も拒否します（`host_tables_of_string_varchar_and_charz_in_a_block_6_11`）。CALL の前に拒否するもの：CALL が値を与えるか、データベースがパラメータの向きを示さない CHARF のホスト変数。CALL には自分の変数がなく、JDBC にバイト単位の大きさの CHAR のバインドがないためです（`a_longer_value_by_call_usq051`、`binds_a_block_may_give_values_in_java_guid_edb24807`）。
  - ドライバがバインドできるテキストや数値のホスト表も、ブロックが要素を読むか、複数の箇所で使うなら局所表にし、要素はドライバがそのまま送り、受け取ります（`host_tables_of_limit_and_bulk_collect_t0686`、`a_host_table_which_a_block_only_gives_values_t0656`）。読まれるだけの表をドライバは取り戻せず、失敗するか、表とは違う文字を返します。また、プレースホルダは 1 回しかバインドできません（ORA-17041）。
    - ブロックが読むだけの表はまったく戻しません。ホスト変数はそのままです。
    - ただ一つの箇所が値を得るときと、ブロックが表全体を使うとき（パラメータの型が必要です）は、ドライバが表そのものをバインドします。全体としては INTO の対象にしか使わず（`FETCH ... BULK COLLECT INTO` など）、ほかの箇所で読む表は局所表です。
  - ブロックの中の RAW、VARRAW、LONG VARRAW のホスト表は、どのデータベースでも `RAW(32767)` の局所表にし、要素の 16 進文字を三つのバインドした表で送受信します（三つ目は 32767 バイト目のためです）。ドライバがバインドする PL/SQL 表は数値とテキストだけのためです（[証拠](../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)）。全体を使うブロックは実行前に拒否し、`run` は実行します（`a_host_table_of_raw_in_a_block_t0656`）。
  - ブロックが要素に値を与えるだけなら、このような局所表（テキストまたは RAW）には何も送り込みません。Oracle はそのとき表を OUT とし、値を得た最後の要素より前の要素は `run` と同じく NULL で戻ります（`a_host_table_which_a_block_only_gives_values_t0656`）。
    - 要素に長すぎる値は、ブロックの例外ハンドラが処理を続けると局所表に NULL を残しますが、`run` ではホスト変数は元のままです。そのため、例外ハンドラを持つブロックの後に要素が NULL なら、その原因が何であっても、数値の表とドライバがそのままバインドする表を除き、Java はブロックの実行後に拒否します。例外を宣言するだけのブロックにハンドラはありません（`an_element_which_is_null_after_a_block_with_a_handler_in_java`、`the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3`）。
  - 呼び出しの引数については、Java はパラメータのモードを調べます。`run` には必要ありません（`the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054`、[証拠](../evidence/sql.md#jdbc-parameter-modes)）。
    - ブロックが宣言するサブプログラムは、その宣言から。
    - ストアドのものは、`DBMS_UTILITY.NAME_RESOLVE`（シノニムも解決します。PL/SQL Packages and Types Reference 19、GUID-4A02342B）が見つけるオブジェクトの `ALL_ARGUMENTS.IN_OUT`（Database Reference 19、2.72、GUID-1F535054）から。ブロックの実行のたびに、すべての引数について 1 回だけ、ブロック自身から分からないときに限って問い合わせます。プログラムの実行中にルーチンが置き換えられることがあるため、結果は保持しません。
    - それ以外は、データベースにブロックをコンパイルさせます。IN パラメータは分かりますが、OUT と IN OUT は区別できません。
  - モードが分からないのは、データベース・リンクのルーチン、その位置またはその名前のパラメータのモードが異なるオーバーロードされたルーチン、ブロックがほかのものに使っているかもしれない名前です。そのとき Java は次のものを拒否します。
    - ブロックの実行前に、全体として使うホスト表。要素 `:k(i)` は、ブロックの中でパラメータの型の表にコピーできます。
    - ブロックの実行後に、局所表の要素のうち、元のまま戻り、ブロックの最大の添字より前にあるもの。それより後の値のある要素は、どちらでもそのままです。
    - `FOR J IN 1 .. 3 LOOP P(:V(J)); END LOOP` のようなループは、数字の添字と同じく要素を示します。各要素の値はその呼び出しが残したものなので、どれも拒否しません。境界は数字か、ブロックが読むだけのホスト変数で、ループとその中の呼び出しは確かに実行されるものに限ります。つまり `IF`、`CASE`、別のループ、サブプログラムの中になく、ブロックに例外ハンドラがなく、`EXIT`、`CONTINUE`、`GOTO`、`RETURN` で抜けることもありません。
    - それ以外の添字の `P(:V(I))` では最大の添字が分からないので、元のまま戻る要素はどれも拒否します。
  - LONG の列（SQL のどの関数も受け付けません）とカーソル変数（その問い合わせはそれを開いたブロックの中にあります）は DBMS_SQL で読み、各テキストを PL/SQL が持つバイトとして受け取ります（`longcolumn-4182`、`curvar-4182`、`dbms-4182`、PL/SQL Packages and Types Reference 19、DBMS_SQL）。
    - LONG の列を持つ問い合わせはブロックの中で REF CURSOR として開き、カーソル変数はそのブロックの包みの局所 REF CURSOR にします。その後 TO_CURSOR_NUMBER で DBMS_SQL のカーソルにします（GUID-C105E213）。
    - DESCRIBE_COLUMNS2（GUID-D78D23FA）で型を得ます（式の列名のように 32 バイトを超える列名では、DESCRIBE_COLUMNS（GUID-E7924792）は ORA-06502 になります）。CHAR、VARCHAR2、LONG の列があり、ほかは NUMBER の列だけのとき、そこで各列を定義します（DEFINE_COLUMN、GUID-7D8E4D94）。各テキストは LONG も含めて 32767 バイトの VARCHAR2 として定義します。それ以外は TO_REFCURSOR（GUID-6006977D）で REF CURSOR に戻します。
    - 各 FETCH は FETCH_ROWS を持つブロックで、各テキストを `UTL_RAW.CAST_TO_RAW`（GUID-E837A246）として、PIC N へは TO_NCHAR として返します。32767 バイトを超える LONG（COLUMN_VALUE が「切り捨て前」の actual_length か column_error の ORA-01406 で示します、GUID-4BD2A96C）は、バイトを受け取る前に拒否します（`longbig-4182`。40000 バイトの LONG では actual_length が 32767 で ORA-01406 になりました（Oracle Free 23.26.4 で実測）。そのためメッセージは「32767 バイトを超える」と言います）。PIC N への LONG は、行があるときだけ拒否します。`run` と同じです（`picn-long-4182`）。
    - これらのブロックでのエラーからは SYS.DBMS_SQL とブロック自身の ORA-06512 の行を除きます。OCI は問い合わせをそのまま実行し、SQLERRMC にその行はないためです。問い合わせが呼ぶ関数の行は `run` と同じく残ります（`dbms-error-4182`）。TO_CURSOR_NUMBER の後のエラーは、送出する前にそのカーソルを閉じます。
    - これらの行は最も内側の呼び出しから外へ並ぶので、除くのは最後の行だけです。末尾の単位名のない行（ランタイムのブロック）、その前の SYS.DBMS_SQL の行です。それより前の単位名のない行（プログラムのブロックが動的 SQL で開いた問い合わせの WITH の関数の行）は残ります（`curvar-with-4182`）。そのような関数を持つカーソルの問い合わせは、ランタイム自身のブロックでは開きません。そこでは行を関数の行と区別できないためです。ほかの問い合わせと同じに扱います（`raw`、CHAR データがあればそこで拒否、`raw-withfunction`）。
    - LONG は DEFINE_COLUMN_LONG と COLUMN_VALUE_LONG では読みません。FETCH_ROWS が定義と別の呼び出しで実行されるとき（各 FETCH がそうです）、2 行目の LONG が NULL である 2 行について、1 行目のバイトを返しませんでした（Oracle Free 23.26.4 で実測）。
    - NOT FOUND の後は FETCH_ROWS を送りません。DBMS_SQL はそのとき ORA-01002 を出すためです（Oracle Free 23.26.4 で実測）。CLOSE は CLOSE_CURSOR を送ります。
    - DBMS_SQL は、グループ関数が NULL を無視したことを知らせません。グループ関数のある問合せの SQLWARN2 は、このとき点 `USQ115` です（[わからないフラグ](../using/input/sqlca.md#わからないフラグ)。テスト `flags_of_rows_which_java_gets_through_dbms_sql_8_9_usq115`）。
    - 閉じたカーソル変数（`curvar-shared`）や、COMMIT WORK（データベースではカーソルを開いたままにします）の後にブロックがもう一度開いたカーソル変数（`curvar-commit`）はその行を失います。それを開いたブロックの文は、その REF CURSOR をほかのカーソル変数がまだ読むことがあるので、どれも読まなくなったときにだけ閉じます。
  - 拒否：ドライバが文字としてしか返さず、ランタイムの包みも届かないもの。そのようなテキスト末尾の JA16SJIS の第 1 バイトは、サーバーがドライバ向けに UTF-8 へ変換するときに落とすので（GUID-B53EF51C）、跡を残さずに失われます。NULL は拒否しません。
    - スクロール可能なカーソルの LONG の列、WITH に関数を持つ問い合わせの LONG の列、またはロケータや CHAR、VARCHAR2、LONG、NUMBER 以外の型の列と並ぶ LONG の列（`longscroll-4182`、`longwith-4182`、`longdate-4182`）。スクロール可能なカーソルでは、`run` は FETCH FIRST で SQLCODE -24390 を得ます（`longscroll-4182.out`）。Java はその FETCH を拒否します。
    - そのようなほかの型の列と並ぶカーソル変数の CHAR データの列（`dbms-4182.java.out`）。
    - テキストのバインド変数を持つ CALL。ルーチンの変数をそのままバインドするので、関数をかぶせられません。静的なもの、動的なもの（PREPARE と EXECUTE USING）、カーソル変数と並ぶもの（`call-82a0`、`call-dynamic-82a0`、`call-curvar-82a0`、`.java.out`）。
  - 拒否：複数の表の問い合わせの FOR UPDATE（結合の WITH の FOR UPDATE がロックする行が、問い合わせ自身がロックする行と同じかはわかりません、`raw-forupdate.java.out`）と、WITH に関数を持つ問い合わせ（Oracle は別の WITH の中では受け付けません、`raw-withfunction`）。
  - データベースが文字として持つもの（CLOB、NCHAR、NVARCHAR2、Oracle が作るテキスト）は、Oracle が各文字の一つのコードを返し（U+2252 は X'81E0'）、Java も同じです（`Value.held`、`held-8790.cbl`）。
  - テスト：`tests/oracle-sjis` の 68 のプログラム（`tests/oracle_sjis.rs` の `two_codes_of_one_character_in_ja16sjis`）。それぞれ Java で `run` と同じになるか拒否されます（`<name>.java.out`）。
- **メッセージと列名**：ドライバはエラーのメッセージ（SQLERRMC、`CALL "SQLGLM"`）と DESCRIBE の列名をどのデータベースでも文字として返しますが、Pro*COBOL は NLS_LANG と同じ文字セットのデータベースが持つバイトを受け取ります（GUID-372A5104）。そこでは Java は複数のコードを持つ文字や U+FFFD を含むものを拒否します（`charactersOfTheDatabase`）。対象は SQLERRMC や MSG-TEXT に入る部分だけです。テストは `tests/oracle-sjis` の `glm-8790.cbl`、`glm-long.cbl`（SQLERRMC の 70 バイトより後なので拒否しない）、`name-8790.cbl` です。
- **データベースからのテキストのバイト**（`Value.chars`、Rust の `Value::Chars`）：NLS_LANG と同じ文字セットで AL32UTF8 のデータベース（`Database.carriesBytes`）では、ランタイムは `getBytes` でデータベースが持つバイトを受け取ります（[根拠](../evidence/sql.md#jdbc-bytes)）。対象は CHAR、VARCHAR2、LONG の列、RETURNING のテキスト、ブロックや CALL がバインド変数に返す値です。`run` と同じ経路を通ります。
  - PIC X、VARCHAR、文字の外部データ型（テスト済みは CHARF と STRING）にはそのまま入り、文字の前で切られ、標識変数はバイト数を持ちます（Pro\*COBOL Programmer's Guide 10.2、4-19）。Method 4 と ANSI 記述子でも同じで、WHERE CURRENT OF の ROWID は ASCII なのでそのまま使えます。
  - 数値、EXEC SQL VAR の NUMBER、VARNUM、DATE には文字として厳密に読みます。その文字セットの文字でないバイトや、文字の唯一のコードでないコードは拒否します（12.2、4-33、4-34。テスト済みは数値）。PIC N に入る列は代わりに各国語文字セットで定義します（各国語の form of use 付きの `defineColumnType`、`getNString`）。`run` と同じです（14.8.5、[文字セット](../using/input/sqlca.md#文字セット)）。
  - バイトとしないもの：NCHAR と NVARCHAR2（どちらのランタイムでも各国語データ）、DATE と RAW（データベースがテキストにする）、CLOB（ドライバは文字でしか返さない（`getString` と LOB READ）ので、バイトが分からなければ拒否、`Value.charData`）、ブロックが返すホスト表の要素（ドライバは文字で返す（`getPlsqlIndexTable`）ので、バイトが分からなければ `tableTexts` が拒否）。テスト：`tests/oracle/samecharset-table.cbl`。その X'FF' を `run` とコンパイル後のプログラムはバイトとして受け取り、Java は拒否します。
  - テスト（AL32UTF8 で UTF-8 でない X'E38182FF'）：
    - `tests/oracle/samecharset-bytes.cbl`：SELECT、FETCH、RETURNING、ブロック、VARCHAR、切り捨て。`run`、コンパイル、Java で同じ。
    - `tests/oracle/samecharset-paths.cbl`：UPDATE と DELETE の WHERE CURRENT OF、EXEC SQL VAR の CHARF と STRING、Method 4、文字の CLOB を SELECT と LOB READ で。
    - `tests/oracle/samecharset-ansi.cbl`：ANSI 記述子への FETCH INTO と GET DESCRIPTOR DATA。
    - `tests/oracle/samecharset-clob.cbl` と `samecharset-lobread.cbl`：U+FFFD を持つ CLOB。Java だけが拒否。
    - `tests/oracle/samecharset-bytes-picn.cbl`：各国語文字セットで PIC N へ。X'FF' は Oracle の変換どおり U+FFFD。三つとも同じ。
    - `tests/oracle/samecharset-number.cbl`：数値へ。三つとも SQLCODE -3400。

**PL/SQL のブロックは、ランタイム自身のブロックの中に入れて送ります。** JDBC はブロックに複数回現れるプレースホルダをバインドできず（番号では ORA-17041、各箇所をバインドすると ORA-01006）、ブロックが読むだけのバインド変数には NULL を返します。OCI ではそのままです。そこで各プレースホルダ `:k` を同じ長さのローカル変数 `Qk` にし、その型で宣言して、ランタイム自身のバインド変数で設定し、取り戻します。

```sql
DECLARE Q1 NUMBER := :i1; Q2 VARCHAR2(8191 CHAR) := :i2; BEGIN <ブロック、:k を Qk に> :o1 := Q1; :o2 := Q2; END;
```

- 前置部分はブロックの 1 行目に置きます。そのためエラーの行はプログラムのブロックの行のままで、列はランタイムが `run` と同じものにします。SQL 文の中のエラーでは、PL/SQL がその文から作るテキストの列です。そこではバインド変数がそれぞれ `:B1 ` になります（Oracle Database Free 23.26.4 で実測、`the_column_of_an_error_in_sql_of_a_block_t0626`）。
- 自身の RETURN 文を持つブロックは、局所プロシージャの本体にします：`PROCEDURE COBALTITE_RB IS BEGIN <ブロック> END; BEGIN COBALTITE_RB; :o1 := Q1; END;`。RETURN は "exits its own block and all enclosing blocks"（PL/SQL Language Reference 19、8）で、そのままでは値が戻らないためです（`a_block_which_ends_by_return_gives_its_values_back`）。不完全な文字で終わる CHARF のために `IN CHAR` パラメーターを持つブロックも同じです。エラーからはこの呼び出しの ORA-06512 の行を除きます。このようなブロックの `DBMS_UTILITY.FORMAT_CALL_STACK` は `run` より 1 行多く、ほかのブロックでは `run` と同じ行です（`a_block_without_return_has_the_call_stack_of_run`）。
- `Q` は、ブロックのどの名前も後に数字を付けて使っていない文字です。すべての文字がそう使われているブロックは拒否されます。
- ブロックが設定した値は、ブロックがエラーなく終わったときだけ取り戻します。ODPI-C も同じで、execute が成功した後でだけバインド変数を読みます。`:N` を設定してからエラーになるブロックでは、`N` は元のままです（`tests/oracle/plsql.cbl` の最後のケース）。
- カーソル変数と、局所表（上記）にしないホスト表は、そのままバインドします。ブロックに複数回現れるものは拒否されます。

**エラーのメッセージはドライバのものです。** 変えずに、そのまま記録します。

- JDBC は `ORA-n: text`、空行、エラーのページの URL と書きます。OCI は `ORA-n: text` の後に `Help: ` と URL を書きます。
- そのため、テキストがおよそ 70 文字より短いと `SQLERRMC` の最初の 70 文字が異なります。JDBC では `ORA-00922: missing or invalid option\n\nhttps://docs.oracle.com/error-he`、ODPI-C では `ORA-00922: missing or invalid option\nHelp: https://docs.oracle.com/err` です。`SQLCODE` は同じです。これが出るプログラムは commit、forupdate、hosttab、loop、plsql、subquery です（それぞれの `.jdbc.out`）。rowidget-delete の `.jdbc.out` は拒否です。ドライバは DELETE の後に ROWID を返しません。
- ORA-17000 から ORA-17999 はドライバ自身のエラーで（JDBC Developer's Guide 23、"JDBC Error Messages"）、データベースのものではありません。ODPI-C の DPI- エラーと同じく拒否します。

**行の取り出し。** 行は 1 行ずつ取り出します。DATE、RAW、BINARY_FLOAT、BINARY_DOUBLE は、データベースが作るテキストとして受け取ります。文字のホスト変数と同じで、`cobaltite run` とも同じです。

- DATE はセッションの NLS 書式で（Pro\*COBOL Programmer's Guide 23、4.12）、RAW と LONG RAW は 16 進文字で（4.13.5）、BINARY_FLOAT 1.5 は `1.5E+000` になります。`Float.toString` の結果ではありません。
- カーソル：ドライバの `defineColumnType` で DATE と RAW をテキストとして、LONG RAW を LONG として定義します。BINARY_FLOAT と BINARY_DOUBLE の定義はドライバが無視するため（`getString` は `1.5`、ojdbc11 23.26.4 で実測）、下のカーソル変数と同じく変換します。
- ブロックが開いたカーソル変数：ドライバはその列を定義し直しません（ORA-17028、ojdbc11 23.26.4 で実測）。そこで `CobolDatabase.convertedCell` が DATE、BINARY_FLOAT、BINARY_DOUBLE をそのまま（`getOracleObject`）`SELECT CAST(:1 AS VARCHAR2(4000)) FROM DUAL` に送り返し、`PIC N` に入るものは `NVARCHAR2` にします。RAW と LONG RAW は Java 自身が 16 進文字にします。この問合せはデータベースのログに書きません。`run` はそのような問合せをしないためです（`tests/oracle/curvar-text.cbl`、`picn-curvar-*.cbl`）。
- `EXEC SQL VAR ... IS RAW`、`VARRAW`、`LONG RAW`、`LONG VARRAW` のホスト変数に入る RAW または LONG RAW の列は定義せず、`getBytes` でそのバイトを受け取ります。`run` と同じで、カーソル変数でも同じです。同じカーソルまたはカーソル変数の別の FETCH と違う入れ方をする FETCH は、`run` と同じく拒否します。RETURNING ... INTO はそのようなホスト変数に RAW（`Types.VARBINARY`）を登録してバイトを受け取ります。`run` と同じです。PL/SQL ブロックでは包んだブロックの局所変数 `RAW(32767)` になり、CALL では RAW として登録し、バイトは `run` と同じく戻ります。ただし 32767 バイトを超えるものは、ブロックを送る前に Java が拒否します。VARRAW や LONG VARRAW の集団項目は `run` と同じくバイトとその数を受け取ります。ただし受け取るバイトがデータ域より少ないときは Java は文を拒否します（USQ078。Java とコンパイルしたプログラムの制限で、`run` は残りを未知と印を付け、それを読むプログラムだけを拒否します）。Java ランタイムは未知の印を項目全体で持つためで、正確な印が解決策です。TYPE が 15、23、24、95 の ANSI 記述子の項目は、OPEN でテキストとして定義した列の 16 進文字が表すバイトを受け取ります。`run` と同じです。DATA がなく GET DESCRIPTOR で読むそのような TYPE の項目と、そのような SELDVTYP の SQLDA のバッファも同じです（[sql.md](../using/input/sql.md#procobol-の-exec-sql-var-と-arraylen)）。
- PL/SQL の外で 32766 文字を超える CHARF のバインド変数（LONG 列向けなど）は、Java では文を送る前に拒否します（「not supported in Java yet」）。Java は CHARF を setFixedCHAR でバインドし、Oracle JDBC ドライバはそれが 32766 文字を超えると失敗します（ORA-17157）。ほかのテキストをバインドする setString と setCHAR は 40000 文字を受け付けます（ojdbc11 で Oracle Database Free にて実測、`the_text_binds_of_the_jdbc_driver_ora_17157`）。`run` とコンパイルしたプログラムは ODPI-C でバインドし、応答を使うときは Java も `run` と同じです（`tests/oracle/indminus2-long.cbl`）。
- Java が文を送る前に拒否するほかの長いテキスト（「not supported in Java yet」、[interpreters.md](../using/input/interpreters.md)）：
  - ブロックか CALL の 32767 バイトを超えるテキストか CHARF。
  - 16383 文字を超える、または UTF-8 で 32764 バイトを超える PIC N。
  - run が 32767 バイト以下でバインドし、データベースの文字集合では 32767 バイトを超えるテキスト。
- SQL 文では、Java はテキストのバインドの大きさをドライバに伝え、それを含む式が `run` と同じ長さになれるようにします（`the_declared_size_of_a_text_bind_t0623`）。PL/SQL ブロックの中でも同じです（`a_text_bind_in_sql_of_a_block_t0626`。拒否するものは [interpreters.md](../using/input/interpreters.md) にあります）。
- JA16SJIS のデータベースでは、ブロックの 16383 文字を超えるテキストに orai18n.jar が必要です（ないとドライバが ORA-17056 で失敗します。`a_text_in_the_set_of_the_database_t0605`）。
- `n` が 0 以下の `FETCH ABSOLUTE n` は OCI と同じく NOT FOUND です。JDBC なら負の `n` を末尾から数えます。

**バインド変数の型。** バインド変数は、OCI と同じくデータベースが受け取る型で送られます（`BindKind`）。`Text` は VARCHAR2、`Number` は NUMBER、`EXEC SQL VAR ... IS DATE` または `... IS BOOLEAN` のホスト変数（Pro\*COBOL Programmer's Guide 10.2、4-4、4-34；23、4.1.2.24）は DATE（`java.sql.Timestamp`）または BOOLEAN です。1 年より前の DATE は拒否されます。`java.sql.Timestamp` に紀元前の年がないためです。ブロックの包装（`CobolDatabase.wrapped`）では、バインド変数のローカル変数はその型で宣言します：`NUMBER`、`DATE`、`BOOLEAN`、各国語テキストは `NVARCHAR2(16383)`、テキストは OCI を通したときに PL/SQL が持つバイト数の VARCHAR2 です。NLS_LANG とデータベース文字セットがともに AL32UTF8 なら `VARCHAR2(32764 BYTE)`、ともに JA16SJIS なら `VARCHAR2(16382 BYTE)`、文字セットが違えば `text_bind` のバイト数、実測していない文字セットのデータベースでは `VARCHAR2(8191 CHAR)` です。データベースのログは型を名前で書きます：`["5","Number"]`。ブロック内の DATE や BOOLEAN のホスト表は Rust と同じく拒否されます。

**最後の行の ROWID（`SQLROWIDGET`）。** OCI は `INSERT`、`UPDATE`、`DELETE` が最後に変更した行の ROWID を `OCI_ATTR_ROWID` に保ちます（Pro\*COBOL Programmer's Guide 10.2、4-27）。JDBC にはそのような属性がありません。ドライバは DML returning で ROWID を得ます（Oracle JDBC Developer's Guide 19c、"Retrieval of Auto-Generated Keys"、3-4 から 3-6；23、"DML Returning"、4.6）：

- `INSERT ... VALUES` と `UPDATE` は `Statement.RETURN_GENERATED_KEYS` で実行し、ドライバ自身が `RETURNING ROWID INTO :1` を付けます。データベースのログのテキストはプログラムのものです。ojdbc11 23.26.4.0.0 と Oracle Database Free 23.26.4 で実測：`INSERT ... VALUES` は挿入した行の ROWID、`UPDATE` は処理順に変更した各行の ROWID を返します。その最後のものが OCI の与える ROWID です（5 行の `UPDATE ... WHERE K >= 1` では 5 の行、`WHERE K <= 2` では 2 の行で、OCI と同じ）。
- プログラムが `SQLROWIDGET` を呼ぶときだけ、生成された `main` が `CobolSql.rowidUsed` を設定します。ほかのプログラムはこのフラグなしで実行します。
- 対応しないため、その後の `SQLROWIDGET` は拒否されます（データベースが ROWID を返さなかった場合と同じ）：`DELETE`（ドライバはキーを返さない）、`INSERT ... SELECT` と `INSERT ALL`（フラグ付きでは ORA-03048 と ORA-03049 で失敗。ドライバが Oracle の受け付けない位置に `RETURNING ROWID` を付けるため）、`RETURNING`（自動生成キーと併用できない、23、4.6.4）、PL/SQL のブロック、`CALL`、問い合わせ（OCI も返さない）、ホスト表（`execute_many`）。
- まだ翻訳しないもの：既定の実行時コンテキスト、つまり `BY VALUE` の 0 か、`OMITTED` や `NULL` の null アドレス（[input.md](../using/input/sql.md#sqlrowidget)）。`CobolSql.sqllib` は引数の渡し方をまだ知らされないからです。

**データベースとともに使う LOB。** OCI では LOB のロケータはデータベースの LOB です（`BindKind::Locator`）。JDBC ではドライバの `oracle.sql.BLOB`、`CLOB`、`NCLOB`、`BFILE` です。LOB の文は `oracle.rs` と同じく PL/SQL のブロックで `DBMS_LOB` を呼びます（Pro\*COBOL Programmer's Guide 10.2、13-8 から 13-19）。テストはプログラム lob、loberr、lobfile、lobload です。データベースとともに使うと、Java も同じものを表示し、データベースのログに同じ行を書きます。LOB のロケータのホスト表（プログラム lobtab）は Java ではまだ実装していないので拒否します。Rust は行います。ojdbc11 23.26.4.0.0 と Oracle Database Free 23.26.4 で実測：

- ドライバはバインド変数がブロックに初めて現れる順にバインドします。OCI と同じなので、`CobolDatabase` の包装は LOB を最初（`:1`）に置きます。
- ブロックが変更する LOB のバインド変数（IN OUT）は OUT として登録し、IN としてもバインドします。IN だけのものは登録せず、読み返しもしません。IN だけでバインドした一時 LOB では `DBMS_LOB.WRITE` が ORA-22922 で失敗し、値が一時 LOB である IN の LOB パラメータではドライバ自身の `getObject` が失敗します（`ArrayIndexOutOfBoundsException`）。そのため `APPEND`、`ASSIGN`、`COPY` は変更先だけを返します。
- `EMPTY_BLOB()`、`EMPTY_CLOB()`、`CAST(EMPTY_CLOB() AS NCLOB)` が `ALLOCATE` の空の LOB を与えます。最後のものをドライバは `oracle.sql.CLOB` として返すので、`oracle.sql.NCLOB(CLOB)` で包みます。BFILE は `oracle.sql.BFILE` で、ドライバの `setBfile` でバインドします。DIRECTORY と FILENAME はドライバの `getDirAlias` と `getName` から取ります。
- `RETURNING ... INTO` でロケータに入れるときは LOB の型の戻りパラメータを登録します。`RETURNING`、`SELECT INTO`、ロケータへの `FETCH` が得る LOB は、それぞれの行のロケータです。
- BFILE の `CHUNKSIZE` は Rust と同じく Pro\*COBOL Programmer's Guide 10.2、Table 13-3 の理由で拒否します。`DBMS_LOB.GETCHUNKSIZE` 自体が BFILE を受け付けません（PLS-00306）。
- Rust の OCI と同じく、データベースとともに使う `ENABLE BUFFERING`、`DISABLE BUFFERING`、`FLUSH BUFFER` は拒否します。LOB Buffering Subsystem（Pro\*COBOL Programmer's Guide 10.2、13-7）はどちらのクライアントにもないためです。

**ドライバが OCI と違うことをするため Java で拒否するもの**（ojdbc11 23.26.4.0.0 で実測）：

| もの | OCI | JDBC |
|---|---|---|
| TIMESTAMP または INTERVAL の列を文字に | セッションの NLS 書式（Programmer's Guide 23、4.12） | ドライバ自身の書式。`defineColumnType` は効かない。`TO_CHAR` でテキストにできる |
| BLOB の列を文字に | ORA-00932（SQL Language Reference 23、Table 2-9） | ドライバ自身のエラー ORA-17004 |
| `CALL` の IN パラメータ | バインド変数は値を保つ | NULL。ルーチンが NULL を設定した場合と同じ。そのため Java は `CALL` の前に、値のあるバインド変数のパラメータが IN かどうかを `DBMS_SQL.PARSE` でデータベースに問い合わせ、ほかのものだけを OUT パラメータとして登録する。データベースが示さないときは、`CALL` を実行前に拒否する。テキストに SQL だけが持つ関数（`DECODE` など）がある `CALL` は、実行前に拒否し、`CASE` で解決する。PICX=CHARF の `PIC X` ではブロックにもする（[PREPARE した CALL](../using/input/databases.md#procobol-prepared-call)、`a_prepared_call_with_the_database_6_16_9_22`、`parameters_of_a_call_which_the_database_does_not_tell_9_23`） |
| ブロックが読むだけの空のテキスト（長さ 0 の VARCHAR、`PICX=VARCHAR2` で空白だけの PIC X）、または長さ 0 の VARRAW | 空のまま | PL/SQL と同じく NULL。ブロックが読むだけなら Java は空のままにし、呼び出しの引数ではパラメータのモード（上記）で判断します。OUT や IN OUT の引数になるホスト表の要素は、`run` で NULL になるところで NULL です。モードが分からないとき、空のテキストはブロックの後で拒否します。そのような局所表の空の要素も同じです。ただし、ブロックのコンパイルでパラメータが IN でないと分かり、その要素かそれより後の要素を呼び出しが確かに使ったときは除きます（`an_empty_text_which_a_block_only_reads_t0662`） |
| `DELETE`、`INSERT ... SELECT`、`RETURNING`、ホスト表の後の `SQLROWIDGET` | その行の ROWID（`OCI_ATTR_ROWID`） | ROWID なし：呼び出しで拒否 |
| `DESCRIBE OUTPUT` の `NCHAR` と `NVARCHAR2`（プログラム ansinat） | バイト数の OCTET_LENGTH（`OCI_ATTR_DATA_SIZE`；Programmer's Guide 10.2、10-12、10-13） | バイト数を返さない：拒否 |
| ブロックが読むだけのホスト表 | 要素はそのまま | 局所表か IN パラメータで同じ結果。ドライバは取り戻せないので、全体として使い、モードが分からない表はブロックの実行前に拒否（`an_empty_text_which_a_block_only_reads_t0662`） |
| VARCHAR2 の PL/SQL 表に対する CHARF（`PICX=CHARF`）のホスト表 | PLS-00418（Programmer's Guide 10.2、6-11、Table 6-1） | 全体として使うとブロックの前に拒否。ドライバは VARCHAR2 の表としてバインドするため |
| 行数が知らされない、ホスト表付きの `INSERT`、`UPDATE`、`DELETE`、`MERGE` | `SQLERRD(3)` | `Statement.SUCCESS_NO_INFO` |

### 数値と算術

- **数値**は、その値の範囲によって `int`、`long`、`BigDecimal` になります。テキストは末尾の空白なしで保持します。
- **`COMP-1` と `COMP-2`** は、GnuCOBOL の規則により `float` と `double` です。
  - Java は各結果を丸めてしまうので、それらから計算するものは全桁を持つ `BigDecimal` です（`Cobol.exact`）。収まらない部分は `Cobol.toDouble` が切り捨てます。
  - そのような数値が小数点以下を何桁持つかはプログラムしか知らないので、それを必要とする商は `Cobol.quotient` であり、その構成要素は `setScale` で小数桁を得ます（`Translator::exact`）。
  - `Cobol.compareFloating` は、わずかに異なっていても等しいとみなす二つのデータ項目またはリテラルのためのものです。
  - 文字としては、それらは数値のバイトです（`stored.rs` の `Format`）。
  - Micro Focus では `DISPLAY` はそれらを指数付きで、8 桁と 18 桁で表示します。たとえば `-.12500000E-01` です（`Cobol.showWithExponent`）。
  - Micro Focus では、それらによる計算と比較を IR が拒否します。どのように行われるかを示すマニュアルがないためです（[semantic-rules.md](../../execution/semantic-rules.md)）。したがってそれらは転記され、表示され、集団項目の中で使われるだけです。
- **IBM の浮動小数点**は 16 進であり、`HexFloat`（`hexadecimal.rs`）です。式の中の何かが浮動小数点である場合、または結果を受け取るデータ項目が浮動小数点である場合、IBM と同じく、式全体を浮動小数点で計算します。`SQRT` などの関数も同様です。両者とも最も近い数値に丸めるので、桁はインタプリタが持つものと同じです。IBM でサイズエラーになる箇所には `HexFloat.SizeError` があり、プログラムを終了させるか、`ON SIZE ERROR` のために捕捉されます。`HexFloat` は作られたもとのバイトを保持します。集団項目の `MOVE` は、どの結果も持たないバイトを与えうるからです。
- **厳密な結果を持たない関数**（`SQRT` など）は `Functions.java` にあり、インタプリタが GnuCOBOL について持つ桁を使います：最大 96 桁で、`elementary.rs` と同じように計算します。`HexFloat` も同じ級数を使い、自分の桁に丸めます。Micro Focus では十三の関数（`SQRT`、`EXP`、`EXP10`、`LOG`、`LOG10`、`MEAN`、`MEDIAN`、`MIDRANGE`、`VARIANCE`、`STANDARD-DEVIATION`、`ANNUITY`、`PRESENT-VALUE`、`RANDOM`）の各結果を 40 桁のレジスタで計算します。`Functions.mfMean`、`mfMedian`、`mfMidrange`、`mfVariance`、`mfStandardDeviation`、`mfAnnuity`、`mfPresentValue`、`mfPresentValueOfAll`（`Cobol.forty` と `Cobol.fortyQuotient` を使います）がそのためのもので、初等関数は上記のとおり計算して `Cobol.forty` で 40 桁に切り詰めます。十三の関数のどれもが `Cobol.thirtyNine` で 39 桁に切り詰められます。ほかの Micro Focus の算術は 40 桁のままです。
- **べき乗**で指数が整数リテラルでないものは、GnuCOBOL では `Functions.power` です。整数の指数では全桁を、それ以外では関数の桁を使います。`exact.rs` と同じです。負の数の小数を含むべき乗は `Functions.NoPower` であり、ゼロ除算と同じように捕捉されます。`ON SIZE ERROR` がある場合、文は `try` の中にあります（`compute_parts_checked`）。0 の 0 乗は 1 として格納しますが、そこではやはりサイズエラーです：そのとき `Functions.power` は `Functions.zeroPower` を設定し、文は事前にそれを false にします。
- **添字 ALL** はすべての出現のストリームで、関数のために配列にします（`functions.rs` の `every`）。
  - IBM では、合計の各段階は、最大桁数（30）から引数の小数桁を除いた桁数より多くの整数桁を持ちません。インタプリタと同じです。合計や範囲がそれより多くの桁を持ちうる場合、`HexFloat.carriedSum` と `HexFloat.carried` が先頭の桁を切り捨て、警告を出します（[影響](../using/other-results.md#30-桁を超える途中の結果)）。
  - IBM では、それ以外の引数はほかの場所と同じく、各段階の桁で計算します。
  - IBM が関数を浮動小数点で計算する場合（浮動小数点のデータ項目や、`MEAN` などの場合）、それは `HexFloat[]` です（`hexadecimal.rs` の `every_hexadecimal`、`all_arguments`）。
- **数値を返す関数の DISPLAY** は、GnuCOBOL と同じように `Cobol.shownComputed` で表示します：それを収める余地のある 2 進数の桁、または必要なだけの桁です。`MAX`、`MIN`、`MEDIAN` は、それが該当する引数を表示します。添字 ALL が表すものも同様です：`shown_arguments` は、各引数について `DISPLAY` が示すものの `String[]` を作り、そこでは出現の経路がデータ項目の代わりになります（`occurrence`）。`MEDIAN` がそうなるのは引数の数が奇数の場合だけで、同じ値の最初のものです（`Functions.shownMedian`）。
- **RANDOM** はインタプリタと同じ数を返します。1 回の実行のすべてのプログラムは一つの状態から進み、その状態は最初 0 です。文ごとにちょうど 1 回呼び出されます。`DISPLAY` が `MAX` や `MIN` の引数を示し、その中に `RANDOM` がある場合、まず位置を計算し、その後状態を戻して、表示するもののために引数を再び計算します。インタプリタと同じです（`Functions.pickedAgain`）。
- **コンパイラの規則**は、それが問題になる箇所で `self.ir.rules` として問い合わせます。
  - 厳密な算術（GnuCOBOL）では、商は受け取り側が必要とする小数桁を持ち、除数が 100 のようなリテラルの場合は全桁を持ちます。そこからほかのものを計算する場合、商は 38 桁の小数を持ち、被除数が除数より多くの小数桁を持つ場合はさらに多く持ちます（`decimals_of`）。それが `NUMVAL` などの関数の結果に依存する場合は、浮動小数点の場合と同じく、プログラムが調べます。
    - そこでは何も変えないゼロ除算は `if` になります。さらに、プログラムを終了させうる関数、時間のかかる関数、または `RANDOM` がある場合は、事前に何も検査できません：そのときは `Functions.DivisionByZero` になり、捕捉されます（`unless_any_is_zero`）。
    - Micro Focus（`run.division-by-zero = "undefined"`、`CHECKDIV"ANSI"`、`CHECKDIV"ISO2002"` または `NOCHECKDIV` から）では、`ON SIZE ERROR` のないゼロ除算の結果は未定義です（Z6vC1BSsRIsd7rmAXRBZ4A、HRCDRHCDIR1U）。そのとき `if` には `else` が付き、インタプリタの拒否を投げます（`refuse_otherwise`）。`Functions.DivisionByZero` を捕捉したときもそれを投げ、捕捉されるのは `Functions.NoPower` だけです。
    - `MOD` と `REM` の 0 は、`ON SIZE ERROR` があっても、そこでプログラムを終了させます。
  - Micro Focus では、各結果は商も含めて 40 桁に切り詰められ（`Cobol.forty`、`Cobol.fortyQuotient`）、その `COMP-5` と `COMP-X` は結果がバイトに収まる間は結果全体を保持し（`stored_as`）、それを超える `ON SIZE ERROR` なしの桁あふれはプログラムを終わらせます（下記）。`ON SIZE ERROR` は PICTURE で判断します。
    - `BINARY(n)`、`COMP-5(n)`、`COMP-X` は IR が格納するとおりに宣言します（`number_of_item`）。
    - べき乗は正確に計算してから 40 桁に切り詰め、指数が負なら 1 をそれで割ります（`Functions.fortyPower`）。0 の 0 以下のべき乗は `Functions.NoPower` で、サイズエラーとして捕捉されます。
- **受け取り側が複数ある桁あふれ**は `boolean sizeError` を設定し、最後にそれで `ON SIZE ERROR` を選びます。収まらない受け取り側や、それ自身の除算がゼロ除算になる受け取り側はそのままで、ほかは格納されます。`ADD` と `SUBTRACT CORRESPONDING` は各組でこのフラグを共有します。`ROUNDED` か `ON SIZE ERROR` のある `DIVIDE ... REMAINDER` は 2 回除算します。剰余は丸めていない商のものだからです。商が桁あふれした後も剰余を格納するのは GnuCOBOL だけです（`divide_by_store`）。`P` のある PICTURE では、その数字だけを検査して格納し、数字編集項目では PICTURE の小数点より前の桁数で検査します（`checked_value`）。
- **値が未定義になる `ON SIZE ERROR` なしの桁あふれ**は、`run` のメッセージでプログラムを終わらせます（IR の `Unchecked`、[semantic-rules.md](../execution/semantic-rules.md#micro-focus)）。
  - そのような文を翻訳する間、`Translator::unchecked` がその受け取り側を示します。
  - 格納で桁が多すぎうる箇所では、`stored_as` が値を `Cobol.undefined`（小数点より前の桁数）か `Cobol.undefinedBytes`（`COMP-5`、`COMP-X`：そのバイト）に通し、`edited` は `Cobol.undefined` に通します。収まらない定数は `Cobol.undefinedInt`、`undefinedLong`、`undefinedBig` になります。これらは `statements::Undefined` のメッセージを投げます。
  - このとき 4 バイトの `COMP-5` 項目への合計は `int` では計算しません。折り返してしまうからです。
- **数字編集項目から数値への `MOVE`** は `Cobol.deEdit` で、インタプリタの `Editing::number` の移植です。`Editing::symbol_codes` が与える PICTURE の記号を受け取るので、PICTURE はインタプリタのランタイムで一度だけ読まれます（`de_edited`）。数値をこのような項目に入れる `Cobol.edit` は `Editing::edit_by_symbols` の移植で、同じ記号のコードと PICTURE の桁数とスケールを受け取ります（`edited`）。
- **Micro Focus の `HOST-NUMMOVE` と `HOST-NUMCOMPARE`**（HRCDRHCDIR8U、HRCDRHCDIR8T）：`USAGE DISPLAY` の数値項目の `MOVE`（`INTO` と `FROM` も）とそのような項目との比較は、文字が有効な数値でないとき、`run` と同じくプログラムを停止させます。有効な数値は指令がないときと同じく転記・比較されます。Java が文字ではなく数値として持つ項目（領域にないもの）は有効な数値しか取り得ないので、検査は書かず、その `NUMERIC` のクラス条件は真です。IR はこの検査を `MOVE` では `Operation::Fail`（`check_moved`）、比較では `Condition::Fail` として降ろし、Java は `MOVE` のところで検査を書き（`host_num_move_guard`）、`Condition::Fail` を `Cobol.fail` として翻訳します。テスト `host_nummove_and_host_numcompare_hrcdrhcdir8u_8t` は同じプログラムをインタプリタと Java で動かし、失敗のメッセージを比べます。

### 制御の流れ

- **PERFORM と GO TO：** 実行（PERFORM）されるだけの段落はメソッドです。単なる早期リターンでないジャンプがある場合、メソッドは次の段落を返し、ループがそれで続きます。
- **戻る前に再び実行される PERFORM** は、Java では GnuCOBOL と同じく、それぞれ自分の場所に戻ります。Micro Focus、GnuCOBOL、ISO:1985 では、インタプリタも同じです。ほかの方言では、インタプリタは Enterprise COBOL と同じように動作し、注記（`AGAIN`）がその違いを知らせます。
- **`--rules GC,GC+IBM` と `GC,GC+MVS` では**、有効な PERFORM のどれの終わりでも戻ります。最も内側以外の終わりに来うるプログラムでは、`Cobol.AnyEnd` が有効な PERFORM を持ち、例外 `Cobol.CameBack` が、戻る PERFORM のところまでメソッドを抜けます。ほかのプログラムでは、PERFORM は上のとおりの呼び出しです。
- **AFTER のある PERFORM WITH TEST AFTER VARYING** は `while (true)` で、最後に最も内側の項目から検査し、`continue` で続けます（`perform_varying_after`）。
- **`SEARCH`** は、インタプリタと同じく（`cobaltite-ir/src/searching.rs`）`while (true)` のループです。索引が開始時の出現回数を超えると `AT END`、各 `WHEN` を順に調べ、そのあと索引と `VARYING` の項目が進みます。`SEARCH ALL` は `low` と `high` で表の残りをキーごとに半分にします。`WHEN` の中の `EXIT PERFORM` はラベルでインラインの `PERFORM` を抜けます。
- **ALTER** は、変える `GO TO` のある段落のフィールドに段落の定数を入れます。フィールドが `null` なら最初の行き先です。`GO TO` はそれが `null` でなければほかのジャンプと同じくそれを返し、名前のない `GO TO` はそれまで何もしません（`procedures.rs`）。
  - 規則が独立セグメントを新しくする場合（IBM、Micro Focus、規格）、そのような `GO TO` が独立セグメントにあれば、フィールド `segment` に制御のあるセグメントを持ちます（なければ 0）。
  - 50 以上のセグメントの各段落は、制御がほかのセグメントから（`PERFORM`、`GO TO`、前のセグメントの終わりから）入ってきたときにその `GO TO` を新しくし、自分の番号を入れます。ほかの段落は 0 を入れます。
  - 実行したものから戻った制御は、インタプリタと同じく、新しくせずにそのセグメントに戻ります。
- 呼び出されたプログラムの中の **STOP RUN** は例外 `StopRun` です。`GOBACK` は `return`、または実行中の段落の中にある場合は例外 `GoBack` です。
- 翻訳したプログラムの**終了コード**は `cobaltite run` と同じです。
  - `StopRun` は、実行がどのプログラムから始まったかにかかわらず、実行を終えたプログラムの RETURN-CODE を持ちます（HRLHLHPDFC06）。`main` はその値か、最初のプログラムが終わりまで進んだときに返す値を取り、ファイルを閉じて `Cobol.ends` を呼びます。
  - Micro Focus のクラスライブラリも実行を終えることがあります（システム例外ハンドラー）。ライブラリは RETURN-CODE を知らないので、ライブラリを呼んだプログラムやメソッドの `run` が自分の値を `StopRun` に渡します（`StopRun.in`）。
  - Micro Focus の実行時エラーは 255、Windows では 32 で終わり、ほかのエラーはどれも 3 で終わります。RETURN-CODE の値にはよりません：[規則](../using/status.md#a-run-time-error-ends-with-255)。
  - `GOBACK` の `GIVING` の後の項目が状態になれないとき（`UCA041`）、そのプログラムが最初に実行されるなら、`main` は最初の文の前にそのメッセージで終わります（[代わりに何を書くか](../using/status.md)）。
  - UNIX ではシステムが下位 8 ビットだけを残します。300 は 44 になります。
  - 終了コードが 0 でない場合、テストはそれをプログラムの表示の後に書きます（`tests/common/mod.rs` の `with_code`）。そのため、インタプリターとのどの比較も終了コードを比べます。ケースは `design/cases/calls.tsv` にあります。
- **長いテキスト** は、いくつかの定数の `String.join` になります。Java の定数は 65535 バイトまでだからです。長い `EXEC SQL` 文や PL/SQL のブロック、`VALUE`、`DISPLAY` や `STRING` のリテラル（間に項目があるものも）が当たります。テスト：`statements_longer_than_a_constant_of_java_6_6`、`texts_longer_than_a_constant_of_java`、`literals_with_items_between_them_longer_than_a_constant_of_java`。
- **リテラル付きの STOP** は `Cobol.pause(text)` です。インタプリターと同じく、テキストを表示して標準入力の 1 行を待ちます（IBM SC27-8713-03、457 ページ：リテラルはオペレーターに伝えられ、オペレーターの介入の後に続きます）。入力の記述（`COBALTITE_INPUT`）があるときはすぐに続けます。これはインタプリターで `accept = "standard-input"` のない記述と同じです。`main` はプログラムの開始前に記述を読み、このキーはそこで、何も実行しないうちに拒否します。別に翻訳して、その `main` を通らずに（Java のコードなどから）始めたプログラムは、最初の文の前に記述を読みます（`Cobol.describe`、テスト `stop_with_a_literal`）。画面を使う実行では拒否します。Java には画面がありません。
- **実行時エラー** はインタプリターと同じくどこで起きたかを伝え、標準エラーに `<ファイル>:<行>:<桁>: <テキスト>` を出します。各クラスにはフィールド `COBOL_LINES` があり、Java ソースの行ごとに、その翻訳元の COBOL 文の位置を与えます（ファイル名は `cobaltite java` に与えたもの、コピーブックはプログラムのフォルダーからの相対パス）。`main` が例外を捕らえ、`Cobol.failed` がその中で翻訳されたクラスの最初のフレームを探します。クラスライブラリーが起動したプログラムやメソッドが最初の文の前に失敗したときは、クラスライブラリーを呼び出した文を伝えます。ゼロ除算、表の範囲外の添え字、項目の範囲外の部分参照は、見つけるのが Java のライブラリーでも、文言はインタプリターと同じです：フィールド `COBOL_SUBSCRIPTS` に、各文の添え字付きの項目があります。1 つの文に大きさが同じで添え字の異なる表が複数あるときは、メッセージはそのすべてを挙げます（`a subscript of A or B is 4`）。`int` より桁が多くなりうる添え字、位置、反復回数は、`int` にする前に調べる（`Cobol.occurrence`、`Cobol.position`）ので、4294967297 が 1 とみなされることはありません。位置のメッセージだけは Java 独自の文言です。Micro Focus で BOUND のとき、表の中の表の添え字は、最も外側の表の中であれば自分の範囲の外に出られます（HRCDRHCDIR1H）：レコードが `Cobol.Area` なら、`Area.reachInTable` がその位置だけを調べます。Java の配列である表は配列のままで、そこで実行が終わります。まだ対応していません（テスト `table_cases`、TABLE-009、414 から 416、449、546 から 550、556）。NOBOUND と NOBOUNDOPT を指定すると、添え字はレコードの残りの部分にも届きます：そのような添え字のあるレコードは `Cobol.Area` になり、`Area.reach` が 1 つの位置のすべての添え字をまとめて調べます。そのような表を持つパラメーターは、引数の記憶域そのものです（テスト `table_cases`、TABLE-055、421 から 425、540 から 545）。
  - 文の一部で起きたエラーは、その部分の位置を持ちます。その部分は Java ソースで独立した行になります：`SEARCH` と `EVALUATE` の `WHEN`、`SORT` と `MERGE` のファイルです。
  - プログラムが返したものを `CALL` が受け取れないときは、到達した `GOBACK` または `EXIT PROGRAM` の位置になります。別のソースにあっても同じです。それが起こりうるプログラムだけが、位置をフィールド `leftAt` に持ちます。文の終わりまで進んだプログラムでは、その最後の文字の位置になります。

### プログラムと呼び出し

- **設定の違うソース**：一緒に翻訳するファイルは、プロジェクトの `[[override]]` が与えるとおり、方言、規則、エンコーディングが違ってもかまいません。各プログラムは自分のファイルの規則で解析し、`translate` は各ソースを、スレッドのソースエンコーディングをそのソースのものにして下降します（`Options::encodings`）。`cobaltite run` が各ファイルを読んだ直後に下降するのと同じで、それぞれのリテラルはそれぞれのエンコーディングのバイトを持ちます。実行単位全体に効く規則が 2 つあり、インタプリターは実行の最初のプログラムから取ります（`cobaltite_interp::run_in`）：`run.invalid-zoned` と `run.zoned-moves`（`run_unit.rs`）。
  - `main` は、実行を始める自分のプログラムの規則で `Cobol.readsLowBits` と `Cobol.stopsWith163` を設定します。
  - 呼ばれるプログラムは、それに届く実行を始めるプログラムの規則で翻訳します。どの記憶域を領域にするか（`areas.rs`）と、ゾーン形式の数の MOVE の前の検査（`zoned_move_guard`）がそれに従います。
  - それらのプログラムのうち 2 つでこの規則が違うときは、呼ばれるプログラムを拒否します。その Java コードは実行がどこから始まったかを知り得ないためです。
  - プログラムが INVOKE するクラスは、そのメソッドとともに、そのプログラムから届くものとします。参照のオブジェクト、コールバック、クラスライブラリはどのクラスでもありうるため、すべてのクラスです。
  - 一緒に翻訳したプログラムのどれからも実行が始まらないプログラムは、実行を始めるプログラムが分からないので自分の規則を保ちます。違う規則のプログラムに届くものは拒否します。1 つの実行が両方を持つことはできないためです。
  - テスト：`crates/cobaltite-java/tests/mixed_sources.rs`。各ケースをインタプリターと Java で実行します。
- **CALL：** 呼び出されるクラスは一つのオブジェクト `program` を持ちます。呼び出しの間でデータを保持するからです。パラメータはそのフィールドです：呼び出し側はそれを設定し、`run()` を呼び出し、そこで変更されうるものを取り戻します。それはコピーですが、ほかの何からも見えない間は記憶域そのものと同じです。
- **記憶域を共有するパラメータ：** 呼び出しの間に引数の記憶域がほかの名前からも見え、その一方がそれを変更するとき、両方を `Cobol.Area` にし、パラメータは `shareWith` でもう一方の場所を得ます（`sharing.rs`）。`CALL` と `INVOKE` の両方で、それらが呼び出すプログラムを通す場合も同じです：
  - 同じ記憶域が二度渡される場合。SAME RECORD AREA のファイルのレコードも含みます。
  - プログラムやメソッドが自分の名前で使う `GLOBAL` と `EXTERNAL` の項目、およびオブジェクトのデータ。
  - 再帰的なプログラムが再び呼ばれるときの `WORKING-STORAGE`。
- **呼び出しから戻るもの：** まず写しであるパラメータ、次にプログラムが返す値です。そのため、引数であり `GIVING` の後にもある項目や、引数としての `RETURN-CODE` は、返された値になります。
  - EXEC SQL がパラメータに設定した値も戻ります。
  - 添字付きの引数は `CALL` の時点の要素です。呼び出しが変える可能性のある添字は局所変数に保存します。
  - `CALL` の間に実行されうるものは一か所で求めます（`executed.rs`）。直接または間接に呼ぶプログラムとメソッド、そこで実行される `GLOBAL` 宣言部分とそれが呼ぶものです。
  - そのような宣言部分、メソッド、またはクラスライブラリの entryCallback が、実行中に呼ぶか取り消す可能性のあるプログラムは数えます（`Cobol.enters`）。最初のプログラムと `cobaltite test` のテストスイートも同じです。実行はインタプリタと同じように終わります。`CALL` だけで再び呼ばれうるプログラムは、`RECURSIVE` でなければ拒否します。
  - ポインターの指す場所にあるレコードは、どれかのプログラムがアドレスを取った記憶域のどれでもありえます。呼ばれるプログラムにそのようなレコードがあれば、アドレスを取られた引数はそのプログラムと共有します。`LINKAGE` の `GLOBAL` レコードに対する `SET ADDRESS OF` と `ADDRESS OF` は、含まれるプログラムでは拒否します。
  - Micro Focus では、内部プログラムごとに自分の `RETURN-CODE` を持ちます（HRLHLHCLANU020）。
  - 次のものは拒否します：共有が必要なオブジェクト参照と、引数としての `RETURN-CODE` のうち、二度渡すもの、または（IBM と GnuCOBOL で）内部プログラムもそれを使うもの。名前で使う場合のほか、それを設定する `RETURNING` も `GIVING` もない `CALL` と、それを読む `STOP RUN` やさらに内側のプログラムの終わりも含みます。`GLOBAL` の指標名、`JSON-CODE`、`JSON-STATUS`、`XML-CODE`、`LINAGE-COUNTER` も同じように拒否します。`INVOKE` と、項目にある名前の `CALL` では、実行した時点で実行が終わります（[対処](../using/java-calls.md#return-code-for-a-contained-program)）。
- **ゾーン形式の数を持つパラメータ**（単独でもグループの中でも）は `Cobol.Area` です。プログラムが呼ばれるとき実引数に数が入っているとは限らず、`BY CONTENT` のコピーはその一部しか埋めないこともあるためです。そのバイトはプログラムがパラメータを読む所でだけ読まれるので、数でない数はそこで `run.invalid-zoned` によりプログラムを終わらせます。インタプリタと同じです。
- **パック 10 進数を持つパラメータ**も同じ理由で `Cobol.Area` です。`CALL` に渡された `VALUE` のない項目のバイトは `run.data-without-value` によるもので、Micro Focus では空白（`DEFAULTBYTE"32"`、HRCDRHCDIR2L）であり、パック 10 進数ではありません。プログラムがどの経路でも、読み得る所や終わる前にそのすべてへ数を格納する場合（`assigned.rs` の `sets_parameter_first`）だけはフィールドのままです。そのとき `CALL` は実引数のバイトをまったく渡さず、プログラムが格納したものを受け取ります。呼び出し側のそのような項目もそれ自体が領域にあり、ゾーン形式の数と同じくバイトをそのまま渡します。テスト: `tests/micro_focus.rs` の `packed_without_value`。
- **パック数字の使わない半バイト**（`unused_half.rs`）：GnuCOBOL の規則では、桁数を超える `ADD` がそこに数字を残します。そのために数が `Cobol.Area` に入るのは、プログラムがその半バイトを見られる場合だけです。つまり、それを含む集団や別の記述が使われるか、パック項目へ `MOVE` される場合、それによって実行が終わりうる比較に使われる場合、`SORT` のキーになる場合です。`Cobol.addedPacked` と `Cobol.movedPacked` がそこへ格納し、`Cobol.keyWithHalf` がキーで数え、`Cobol.compared` が小数のあるものなど未対応の二つのパック項目の比較で実行を終えます。その半バイトの扱いは `main` が伝えます。Java のコードが起動するときは、最初のプログラムの `run` が伝えます。制限：その規則は JVM の中でずっと残ります。同じ JVM で GnuCOBOL のプログラムの後に `run` で起動した IBM や Micro Focus のプログラムも、何も知らせずにその半バイトを除きます。そのプログラムの `main` で起動するか、別の JVM で起動してください。UAR022 も残ります。Micro Focus のプログラムの後に同じ JVM で動く別の方言のプログラムは、`main` で起動しても、ゼロに切り捨てられた負の数の符号を保ち、UAR022 で止まることがあります。別の JVM で実行してください。テスト：`arithmetic_cases` の NUM-594 ～ NUM-690 と、`programs.rs` の `unused_half_byte_without_main_uar020_uar027`。
- **パラメータより引数の少ない CALL**（`missing.rs`）：プログラムは実行され、引数のないパラメータを使う所で、インタプリタと同じメッセージで実行が終わります（HRLHLHPDF620S001、HRLHLHPDF804）。
  - 呼び出し側がプログラムのフィールド `argumentsGiven` を設定し、`Cobol.given` が検査します。検査は MOVE、SET、DISPLAY、INITIALIZE、ACCEPT、INSPECT、算術文、GO TO DEPENDING、EVALUATE の `switch` の前にあり、条件では比較ごとにあります。そのため AND と OR が飛ばすものはインタプリタと同じです。
  - このフィールドがあるのは、どれかの CALL が少ない引数で呼び出すプログラムだけです。
  - 制御が必ずしも届かないほかの所でプログラムがそのパラメータを使うなら、CALL を拒否します。ほかの文（CALL の引数、STRING、UNSTRING、READ INTO、PERFORM TIMES、EXEC SQL など）、除算、べき乗、関数、ON SIZE ERROR のある計算、ファイルの記述、中にあるプログラムです。
  - プログラムを呼び出すクラスライブラリのクラス（Callback など）を使うときも拒否します。メソッドが使うより少ない引数での INVOKE も拒否します。
  - テスト：`crates/cobaltite-java/tests/micro_focus.rs` の `fewer_arguments_*`。
- **データ項目にある名前の CALL** は、パラメータが合い、すでに活動中であることがありえない、与えられたすべてのプログラムに対する `switch` です。注記がそれらの名前を挙げます。IBM では、データ項目は、このプログラムの中のプログラムをその名前で、ほかのプログラムの中にないプログラムをそのモジュールの名前で見つけます。後者は `Cobol.calledName` によります。両者が同じ場合、`Cobol.calledApart` がモジュールの名前の前に `/` を付け、`switch` のうち他のプログラムの中にないプログラムの `case` のラベルもそうします。
- **与えられたプログラムにないリテラル名の CALL** は、そのプログラムを記述する入力の記述がないときの `cobaltite run` と同じです（`calls.rs` の `not_given`）。`ON EXCEPTION` か `ON OVERFLOW` があればそれを実行し、なければ "there is no program" で実行を終えます。コンパイラのライブラリのルーチンは[実行されるか、そこで実行を終えます](../using/library-routines.md)。その前に、インタプリタの `check_known` と同じく、渡す項目に分からないバイト（入力の記述が一部しか与えないパラメータ、または EXEC SQL が残したもの）があれば実行を終えます。プログラムが入力の記述とともに実行されるとき（Java では入力の記述は呼び出しを記述できず、`calls` は拒否します）は、インタプリタと同じく、`ON EXCEPTION` があってもそこで "there is no program …, and nothing about it in the description of the input" で実行を終えます。どの与えられたプログラムでもない名前が項目にある `CALL` も同じです（テスト `description_without_sql_files_or_stop_docs_using_input`）。入力の記述がそのプログラムを記述しうるため、翻訳は注記を出します。IMS（`CBLTDLI`、`AIBTDLI`）と IBM MQ（`MQ...`）の呼び出しは拒否します。
- **IBM のリテラルと NODYNAM による CALL**：プログラムのクラスは、プログラムが存在する間、どのように呼び出されたかを `calledDynamically` に保持します。そのようにも動的にも呼び出されるプログラムは二重に存在することになるので、それが起きた時点で拒否します。
- 一緒に与えられたプログラムの `CALL` の **ON EXCEPTION** は注記とともに省きます：それらのプログラムはすべて揃っているからです。
- **CANCEL** は新しいオブジェクトを作ります。プログラムのファイルは、その前に `closeFiles()` で閉じます。名前がデータ項目にある場合は、`CALL` と同じく `switch` です。
- **入れ子のプログラム**は内部クラスで、それを囲むプログラムの中に一つのオブジェクトを持ちます。そのため、囲むプログラムと同じように GLOBAL データをフィールドとして使います。ソース単位の中で同じ名前を二度使うことはありません。ただし `run` と `closeFiles` は除きます。
- **LOCAL-STORAGE** は、`run()` が最初に `startLocalStorage()` で設定するフィールドです。呼び出しごとに自分の記憶域を持つプログラム（`LOCAL-STORAGE SECTION` のある Micro Focus、`RECURSIVE` の IBM、メソッド）で、`LOCAL-STORAGE` または `LINKAGE` の表の指標と、プログラムがその指標を見るときに添えるフィールド `xIsSet` も同じフィールドです。
- **再帰的なプログラム**もオブジェクトは一つです。
  - 自分自身を呼び出す最初のプログラムが再帰的なら、`main` があり、`run` と同じように実行を始めます。
  - まだ対応していないもの：どのクラスにも `main` がない実行。最初のプログラムが実行内の別のプログラムから呼び出され、ほかのプログラムもすべて呼び出される場合です。`cobaltite java` は `A is called by a program of the run, so no class has a main and none can start a run; start it by a program which calls it` と知らせます。
  - 実行中でありうるプログラムの `CALL` は、実行中の呼び出しが自分のものとして持つものを `saveFrame()` で保持します：LOCAL-STORAGE と、`DECLARE` およびパラメータ付きの節の項目（`startLocalStorage()` が作ったオブジェクト）、呼び出しごとの指標と `xIsSet`、パラメータと RETURNING の後の項目（集団項目や領域はその文字）、LINKAGE のレコードの場所、ループのカウンタと文が保持するもの（`PERFORM … TIMES` の回数、節の結果）、および `ALTER` のフィールドとセグメントのフィールドです。プログラムの実行中の呼び出しがないとき、`saveFrame()` は null を返すので、新しい呼び出しはプログラムが最後に抜けたときの状態で始まり、`ALTER` とセグメントもそのまま残り、`restoreFrame()` は何もしません（`Cobol.isRunning`）。
  - 呼び出しの後、返されたものをローカル変数に取り、`restoreFrame()` でフレームを戻してから、呼び出し側の項目に格納します。それがフレームの項目である場合があるからです（`recursion.rs`）。
  - 中のプログラムはそれぞれオブジェクトを一つ持ちます。インタプリタがそれらに記憶域を一つしか持たないためです。
  - ポインタを使うもの、または節の `BY REFERENCE` のパラメータを持つものの呼び出しは拒否します。インタプリタがそのようなフレームにアドレスを与えないためです。
- Micro Focus の**パラメータ付きの節**は、ほかの節と同じくメソッドです。パラメータ、RETURNING の項目、DECLARE の項目はフィールドです。PERFORM（関数としての節も）は、引数をローカル変数に計算し、節のフィールドを別のローカル変数に保持し、パラメータを設定してメソッドを呼び、フィールドを元に戻します。そのため節は自分自身を実行できます（`sections.rs`）。`BY REFERENCE` のパラメータは、引数（これも領域です）の記憶域を共有する `Cobol.Area` で、フレームが戻されるまでそうなので、節が引数の名前で変えたものも見えます。`BY CONTENT` は写します。制御がそのような節に入ると `IllegalStateException` を投げます。
- **RETURN-CODE** は、IBM と GnuCOBOL では、あるプログラムとその中のプログラムで一つのフィールドです。Micro Focus ではプログラムごとに自分のフィールドがあり（HRLHLHCLANU020）、クラスには一つあります。それぞれ自分のフィールドを持つプログラムの間では、いずれかのプログラムがそれを使う場合、または `GIVING` のない `CALL` が、`GOBACK` か `EXIT PROGRAM` の後に `GIVING` があるプログラムを呼ぶ可能性がある場合（Micro Focus）、各呼び出しの後に引き渡されます。GnuCOBOL の規則では、見出しに `RETURNING` のないプログラムの `CALL ... RETURNING` は、そのフィールドを項目に転記し、呼び出す側のものは変わりません。二つの方言のように両者の記述が違うときは、フィールドは `MOVE` と同じように数を受け取るので、IBM のプログラムには 4 桁が残ります。Micro Focus のプログラムが `GIVING` で別の方言の呼び出す側に返す数は、まだです（呼び出す側の `RETURN-CODE` も、`RETURNING` の後の項目も。後者は呼ばれたプログラムの `RETURN-CODE` を受け取ります）。Micro Focus のプログラムは、`run` と同じく、別の方言のプログラムの `CALL` で実行を終了します（[ガイド](../using/calls.md#return-code-of-a-program-of-another-dialect)）。
- **Micro Focus のシステム領域：** 見出しに `RETURNING` がなく、`GOBACK` か `EXIT PROGRAM` の後に `GIVING` があるプログラムは、与えた数を `givenArea` に保持し、`systemArea()` はそれを、なければそのプログラムの RETURN-CODE を返します。
  - 呼び出しの後、`GIVING` か `RETURNING` の後の項目がそれを受け取り、なければ呼び出した側の RETURN-CODE が受け取ります。最初に実行されるプログラムはそれを `Cobol.ends` に渡します。
  - `STOP RUN GIVING` は、その数を持つ `Cobol.StopRun` を投げます。`GIVING` のない `STOP RUN` が RETURN-CODE を持って投げるのと同じです。
  - `COMP-5` の整数はその値として、ほかの項目はそのバイトとして与えます。`givenArea` はそれを領域の大きさの `COMP-5` と同じように持ちます。`GIVING ADDRESS OF` はアドレスを与えます。
  - `givenKind` は、インタプリタと同じ区別で、与えたものの型と用途を示します：`CALL` の `GIVING` の後の項目は同じでなければならず、違えばプログラムは終わり、同じならそのバイトを受け取ります（`calls.rs` の `area_kind`）。
  - `CALL` の `RETURNING` の後の項目がオブジェクト参照なら拒否します。見出しに `RETURNING` があるときも、`GOBACK` や `EXIT PROGRAM` の `GIVING` の後がオブジェクト参照のときも同じです。
  - 見出しに `RETURNING` があるとき、その項目は `CALL` または `INVOKE` の項目の記憶域です（HRLHLHDPF602）。Java は呼び出しの前にそれをプログラムのフィールドまたは領域へコピーし、後で戻します（`calls.rs` の `give_returning` と `take_back`）。プログラムが先に項目を設定するときは、最初のコピーを省きます。添字は呼び出しの前に局所変数に保存します。レコードがポインターの指す場所にあるとき、項目は、プログラムやメソッドが動く前にそこの記憶域の中になければなりません（`pointers.rs` の `check_returned_is_there`）。なければ `run` と同じく、実行はその文で終わります。プログラムから別の名前で項目が見えるときは、パラメータと同じく両方が一つの `Cobol.Area` です（`sharing.rs`）。オブジェクト参照は常にコピーします。同じものが `INVOKE` の `USING` と `RETURNING` の両方の後にあり、メソッドが返すものを設定した後でパラメータを使う可能性があれば拒否します。
  - 見出しに `RETURNING` のある最初のプログラムは、`run` と同じく拒否します（[直し方](../using/calls.md#a-program-with-returning-which-was-given-first)）。`check --for java` は `Options::is_part` を設定し、拒否しません。
  - RETURN-CODE は与えたものの `MOVE` としてそれを受け取ります。文字や編集数字でも同じです。符号のない 8 バイトの 2 進項目（`P64`）は下位 64 ビットを与えます。
  - `RETURNING` の項目を最初のパラメータにする呼び出し規則 1024（HHMXCHMIXL19）は拒否します：Micro Focus の `DEFAULTCALLS` はネイティブ COBOL だけのものです（HRCDRHCDIR2M）。
  - 呼び出しプロトタイプ（`PROGRAM-ID. X IS EXTERNAL.`）は変換しません。`CALL` はインタプリタと同じく、`BY VALUE` か `BY REFERENCE` か、および定数の大きさをプロトタイプから取ります（[Micro Focus の呼び出しプロトタイプ](../dialects/compatibility/execution.md#call-prototypes-of-micro-focus)）。`DELIMITED` の複写と、`BY VALUE` または `RETURNING` の後の大きさの違う 2 進項目の複写は拒否します。
- **スイッチ**は `CobolSwitches.on` で、インタプリタで一回の実行のすべてのプログラムが共有するのと同じく、すべてのプログラムが共有します。スイッチを使うプログラムがあるときだけ作られる独立したクラスで、初期値は `cobaltite java --switches` が与えます。ネイティブコードが `compile --switches` の値を持つのと同じです。`SET` で変わります。

### ソースのエンコーディングでの名前

プログラム、入口点、メソッド、ファイルの名前は、`cobaltite run` と同じくソースのエンコーディングで厳密に読みます（`encoded.rs`）。

- リテラルは変換時に `Program::name_of_bytes` で読みます。そのエンコーディングの文字でないバイトは、そのバイトを示して拒否します。
- 項目は実行時に読みます。`Cobol.programName`、`Cobol.fileName`、`Cobol.methodName` が `Cobol.nameOf` を呼びます。これは純粋な Java による WHATWG エンコーディング標準のデコーダーで、UTF-8、Shift_JIS、EUC-JP（と ISO-8859-1、US-ASCII）を読みます。JDK の `windows-31j` と `EUC-JP` は jis0208 と jis0212 の表としてだけ使います。ほかのエンコーディングは実行時に名前を読むところで拒否します。
- テスト `decoders_are_those_of_cobaltite_core`（`tests/names_in_source_encoding.rs`）は、1 バイトと 2 バイトのすべての列（EUC-JP では 3 バイトも）について `Cobol.nameOf` と cobaltite-core の `decode_strict_with` を比べます。同じ文字になるか、同じ位置で同じバイトを拒否します。
- エラーの文はインタプリターと同じです：`not supported: the name of the program in N: bytes X'8EFF' at offset 0 are no character of EUC-JP, the encoding in which the source is read`。
- `Cobol.Objects` はメソッド名をその UTF-8 のバイト（1 バイト 1 文字）で持ち、ASCII の英字だけ大文字小文字を区別せずに比べます。インタプリターと同じです。
- メソッドや入口点を名指すメッセージは、そのバイトから厳密に読んだ文字を示し、インタプリターの文とバイト単位で同じです。`does not understand "出金"` や、Callback と entryCallback のメッセージ（`"invoke" of an entryCallback for "未定"`）です。テスト `messages_show_japanese_method_names_clcalb06` が Shift_JIS と EUC-JP で比べます。
- データ名やクラスのファイルを名指すメッセージも、その文字を示し、インタプリターの文とバイト単位で同じです。INVOKE の引数（`"becomes" with 依存`）、INVOKE と Callback の RETURNING の後の項目、Callback が呼ぶメソッドの BY VALUE のパラメーターとその RETURNING の項目、クラス `口座`（`an object of 口座 does not understand "出金"`）です。
  - 変換器はデータ名をその文字として Java のソースに書きます（`\uXXXX`）。
  - クラスのファイル名はその UTF-8 のバイト（1 バイト 1 文字）のまま持ちます。クラス拡張の CALL がそれを比べるためです。メッセージでは厳密に読みます。
  - テスト `messages_show_japanese_data_and_class_names_hrlhlhdbcs01s007` が Shift_JIS と EUC-JP で比べます。
- 文と実行時の検査のメッセージも、データ名をその文字で示します。ポインター（`指標 would point outside the record which it points into`）、ポインターによる CALL（`the program in 手続 is called, but it is NULL`）、符号付きの数の INSPECT、不明または未定義のバイトの検査、STRING と UNSTRING、単体テストのルーチン、ファイル名やプログラム名を含む拒否です。
  - 比較にも使う名前は UTF-8 のバイトのままです。EXTERNAL のレコードとファイルのキー、未定義のバイトを持つプログラム、SQL のパラメーター名です。
  - クラスライブラリは CLASS-ID の名前とクラスのファイル（`className`、`display`）を、インタプリターと同じく文字として小文字にして比べます。Java は以前その UTF-8 のバイトを小文字にしていたため、X'C0' から X'DE' も変わりました（クラス `口座Α` のギリシャ文字 `Α`）。
  - テスト `messages_of_statements_show_japanese_data_names_hrlhlhdbcs01s007` と `class_names_for_people_are_compared_as_characters_clbase06` が Shift_JIS と EUC-JP で比べます。
  - クラスライブラリがプログラムに返すクラス名（`className`、`description`、`display`、`Name`）と `whatdidntIUnderstand` のメッセージは、インタプリターと同じく UTF-8 ではなくソースのエンコーディングです。`bytesForPeople` は cobaltite-runtime の `text_in_encoding` と同じように文字を符号化し（EUC-JP では JIS X 0212 を書きません）、コードが一つに決まらない文字は同じメッセージで拒否します（テスト `class_names_in_the_encoding_of_the_source_clbase06`）。
  - `tests/messages_in_source_encoding.rs` は、ほかの箇所ごとにプログラムを Shift_JIS で Java とインタプリターで動かします。EXTERNAL レコード、入口点、ポインター、FREE、READ の後の未定義のバイト、不明なパラメーター、CALL のシステム領域です。アドレスのない LINKAGE のレコードの項目を、そのアドレスを取るプログラムに渡すと、インタプリターと同じくレコードの名前で拒否します。システム領域で返されたものの型と用途を持たない RETURNING の項目は、インタプリターと同じく RETURN-CODE または GIVING の項目を名指しします（以前は「the system area」）。
  - 呼ばれるプログラムのオブジェクトの変数は、名前に大文字小文字がないとき（`副`）、クラスと同じ名前にしません。クラスを隠していたためです。
  - 変換後のコードやそのランタイムが単純名で使う Java のクラスと同じ名前になるクラスには、番号が付きます。プログラム `SHORT` は `Short2` で、`String2`、`BigDecimal2` も同様です。集団項目のクラスと、項目 `JAVA` のフィールドも同じです（テスト `programs_and_groups_named_as_classes_of_java`）。
- UNIX では ASCII を超えるファイル名はプログラムのバイトのままファイルシステムに渡ります。Java はパスを文字でしか渡せず、JVM がファイル名のエンコーディング（`sun.jnu.encoding`）でバイトにします。ファイル名のマッピングの後、`CobolFile` は名前のうちそのままファイルシステムに渡る各部分を確かめます。JVM がそこからプログラムのバイトを作れなければ拒否します（UTF-8 の JVM で動く Shift_JIS のプログラムなど）。そのエンコーディングのロケールで Java を動かしてください。Windows では名前は文字のまま渡ります。どちらになるかは動かすマシンで決まり、ルールの `platform` では決まりません。環境変数がマッピングする要素は関係ありません。`dd_フォルダ` を ASCII のパスにすれば、`フォルダ/a.txt` はどの JVM でも開けます。
- ISO-2022-JP で読むプログラムの ASCII を超えるリテラルのファイル名は、プログラムを変換するとき、動かす前に拒否されます。その漢字は ESC $ B の後の ASCII のバイトで（WHATWG Encoding Standard 12.2.1）、`Cobol.nameOf` は読めません。インタープリターはそのバイトをファイルシステムに渡し、JVM が作る UTF-8 は渡しません。テスト `assign_file_names_in_iso_2022_jp_refused_bkfhfhnameu002`（crates/cobaltite-java/tests/names_in_source_encoding.rs）。
- OPEN と SORT の `USING`、`GIVING` はこのようにファイル名を渡します。ファイルの場所を与える環境変数（`dd_`、`DD_`、`COBDATA`）の値は、UNIX でそのエンコーディングの文字でないバイトがあれば拒否します。JVM はそれを U+FFFD として持ち、別のバイトを渡すからです。
- クラスライブラリがデータから受け取る名前も同じく読みます。実行のなかに UTF-8 以外のエンコーディングのプログラムがあるとき、プログラムが `INVOKE` の前に設定する `Cobol.Objects.encoding` によります。"respondsTo"（clbeha0m）と "implements"（clbeha0b）のメッセージ、Callback（clcalb06）と SortedCollection のメッセージ、entryCallback の入口点（clentr09）です。
- プログラムが設定する環境変数（`DISPLAY UPON ENVIRONMENT-NAME` と `ENVIRONMENT-VALUE`、HRLHLHPDF80D。GnuCOBOL の `SET ENVIRONMENT`）は実行単位の `Cobol.Environment` で、ファイル名のマッピングはシステムの変数より先にそれを読みます（BKFHFHNAMEU002）。`cobaltite run` と同じです。名前は与えたときに、値はそれでファイルをマッピングするときに、そのファイルを開くプログラムのエンコーディングで読みます（ファイルの `namesIn`）。UNIX ではそのバイトが JVM の作るバイトと同じでなければなりません。ファイル名と同じです。
- UNIX ではインタプリターは変数名をプログラムのバイトで、Java は文字で持ちます。
  - 実行環境の ASCII を超える名前は、JVM が各変数名から作るバイトで探します。JVM が U+FFFD として読んだ変数名があれば、それが探す変数かもしれないので、名前を拒否します。
  - ソースのエンコーディングで複数のコードを持つ文字（Shift_JIS の X'ED40' と X'FA5C' はどちらも U+7E8A）は、プログラムが設定する変数名、環境で探す変数名、ファイル名の一部にあれば拒否します。プログラムがどちらのバイトを与えたか Java には分からないからです（`Cobol.bytesIn`、テスト `variables_with_a_character_of_two_codes_are_refused_hrlhlhpdf80d`）。
- コンポーネントフレームワークはシグナル、ソケット、メソッドの名前をソースのエンコーディングで読み、前の名前と同じ文字で別のバイトの名前を拒否します。Callback と entryCallback の `getMessage` はプログラムが与えたバイトを返します（clentr06）。インタプリターと同じです（テスト `component_signals_in_japanese_clbase0a`、`get_message_gives_the_bytes_of_the_program_clentr06`）。
- 未対応：引数、コマンド行、環境変数からの `ACCEPT`、`DISPLAY UPON ARGUMENT-NUMBER` と `COMMAND-LINE` は拒否します。
- `tests/names_in_source_encoding.rs` はインタプリターの `run_time_names_*` のプログラムを両方で動かし、表示と書き出しを比べます（`check_groups`）。Java が拒否してインタプリターが実行するもの（UTF-8 の JVM での Shift_JIS や EUC-JP のプログラムの ASCII を超えるファイル名の部分、複数のコードを持つ文字のある名前）は、その拒否を固定します。

### Micro Focus のネイティブ OO COBOL

**Micro Focus のネイティブ OO COBOL**（`objects.rs`）：クラスは Java のクラスで、その唯一のオブジェクト `program` がクラスの WORKING-STORAGE を持ち、その `KIND` が実行時ライブラリの `Cobol.Objects` に、オブジェクトの作り方とメソッドを伝えます。

- CLASS-OBJECT 段落は内部クラス `Factory`、OBJECT 段落は `Instance` です。インタプリタと同じく、各オブジェクトと各クラスオブジェクトは、その階層の各クラスについて一つずつ持ちます。
- メソッドはこれらの内部クラスで、呼び出しのたびにその新しいオブジェクトになるので、メソッドは自分自身を呼び出せます。
- オブジェクト参照は `long` で、オブジェクトの 1 からの番号、ないときは 0 です。そのため "hash" はインタプリタと同じ値を返します。
- `INVOKE` は `Cobol.Objects` にメソッドを尋ね、Base、Behavior、NilObject、CharacterArray、ByteArray、コレクションの Dictionary、IdentityDictionary、Bag、Array、OrderedCollection、ValueSet、IdentitySet、それに Association と組み込みクラスのメソッドもそこで、cobaltite-runtime のクラスライブラリと同じように、同じメッセージで実行されます。
  - 引数としての CLASS-CONTROL のクラスは、`Cobol.Objects.libraryClass` が与えるローカル変数です。
  - クラスライブラリのメソッドは `Cobol.Area` の中で引数を読み、`RETURNING` の後の項目に文字を入れるので、`INVOKE` の各データ項目は `Cobol.Area` を持ちます。
  - クラスライブラリのメソッドへのリテラルの引数は、BY CONTENT がコピーするとおり、それ自身の `Cobol.Area` に入ります。
  - その名前を持ちうるメソッドは、プログラムと同じように呼ばれます。`doesNotUnderstand` は引数なしで、`Cobol.Objects.understanding` と `understood` の間で呼ばれ、それらが "whatdidntIUnderstand" のためにメッセージを保ちます。
- メソッドの WORKING-STORAGE はそのすべての呼び出しが共有し（OOCTRL(-W)）、そのクラスの静的フィールドです。-W のときのオブジェクトやクラスオブジェクトの WORKING-STORAGE も、そのすべてのオブジェクトが共有する静的フィールドです。
- クラスの `PROCEDURE DIVISION` はその `KIND` の `initialize` で、最初のメッセージの前に、継承元のクラスのものから実行されます。
- `WITH DATA` で継承するクラスの段落は、もう一方のクラスの段落を拡張し、コピーされた項目はそのクラスのフィールドです。
- クラス拡張は、拡張するクラスを `extended` とする `KIND` を持ち、そのクラスは `extensions` にそれを挙げます。
  - その名前をリテラルまたは項目で `CALL` すると `Cobol.Objects` に登録され、以後クラスのメソッドの後にそのメソッドが探されます。登録の前にそのメソッドが呼ばれたとき、またはクラスが拡張と合わせて同じ名前のメソッドを二つ持つときは、インタプリタと同じエラーになります。
  - そのメソッドの呼び出しは、オブジェクトのために作られた拡張の新しい `Factory` または `Instance` の中で行われます。拡張は自分のデータを持ちませんが、`WITH DATA` のときは拡張するクラスのデータを指します。
  - その中の `SUPER` はそのクラスです。
- SortedCollection、Callback、entryCallback、ExceptionManager は COBOL で書かれたメソッドを実行します：ソートメソッドと "lessThanOrEqual"（opfwcl、rhclex05）、Callback のメソッド（clcalb05）、entryCallback のプログラム（clentr08）、例外ハンドラ（clexpt06、20.2）。
  - そのときメソッドやプログラムは `Cobol.Objects.Entered` を実装し、実行時ライブラリはそれを通じて引数を渡して呼び出します。
  - オブジェクト参照の引数は、それを読み書きする方法を持ちます。Callback がそのアドレスを保持するからです。
  - `INVOKE` が設定する `Cobol.Objects.entries` は、entryCallback が呼び出せるプログラムを、そのプログラムが探すとおりに与えます。

拒否するもの：

- `WITH DATA` で継承する集団項目・表・再定義
- クラス拡張の `PROCEDURE DIVISION`（IR も拒否します）
- データに集団項目や表を持つオブジェクトの "copy"（実行時）
- 同じ段落の中で名前が大文字小文字だけ異なる二つのメソッド
- 実行時に：Callback または entryCallback の "invoke" の `RETURNING` の後の、オブジェクト参照でないデータ項目。メソッドはその `RETURNING` を共有することになります。
- `INVOKE` の `ON EXCEPTION`：Micro Focus の一般形式にはなく（HRLHLHPDF90D）、IR が拒否します。それを持つほかのマニュアルは見つかりませんでした。調べたのは amc.rocketsoftware.co.jp の Server Express 4.0 SP2 のマニュアルで（`lrpdf9` と `lrooxt` はなく、`opclap` は Base の `doesNotUnderstand` が例外を起こすとだけ述べています）、検索語は "Micro Focus COBOL INVOKE statement "ON EXCEPTION" object oriented" です。
- IBM のオブジェクト指向 COBOL。z/OS ではそのクラスは Java のクラスで、メソッドはシグネチャで区別され、それらのための Java コードはそのクラスに合わせて書く必要があるからです。

### ポインタ

**ポインタ**は `long` の数値で、インタプリタが与えるアドレスです（`pointers.rs`、`Cobol.Addresses`）。

- 記憶域のひとまとまり（レコード）は、プログラムが初めてそのアドレスを求めたときにアドレスを得ます：0x10000 から始まり、前のものの終わりを 16 に切り上げた後さらに 16 バイト空けた位置です。そのため同じプログラムは Java でも `cobaltite run` と同じアドレスを表示します。
- プログラムがアドレスを取るレコードと、ポインタが指すレコードは `Cobol.Area` です。`LINKAGE SECTION` のレコードは `Cobol.Area.unset` で始まり、`pointTo` がそのアドレスの記憶域を見つけます。インタプリタと同じく、そこに収まる必要はありません：使われる部分だけがそこにあればよいので、部分参照の部分は単独で読み書きします。
- Micro Focus で `STICKY-LINKAGE` がなければ、`LINKAGE SECTION` のパラメーターでないレコードのリンクを解除します（HRCDRHCDIR6S）。プログラムの `run()` と `enterAt` が呼び出しのたびに解除します。
- Micro Focus では、プログラムのポインタが指すレコードの領域は専用のクラスを持つので、アドレスのない状態でバイトを使うと、`cobaltite run` と同じくレコードの名前が示されます。`ADDRESS OF` と `SET ADDRESS OF` はバイトを使いません。
- レコードへの `CALL ... RETURNING` や `GIVING ADDRESS OF` は、プログラムが返したアドレスをそのレコードに与えます。
- どの記憶域のものでもないアドレスや、なくなった記憶域のアドレスは、使われたところでプログラムを終わらせます。
- `DISPLAY` は GnuCOBOL では `0x` と 16 桁の 16 進数字を、ほかでは 10 桁の数字を表示します。アドレスは符号なしの数として比べ、`SET UP BY` と `DOWN BY` は加算で、Micro Focus ではレコードの中だけです。
- 集団項目やバイトで持つレコードの中では、ポインタは規則のバイト順でアドレスのバイトを持ち、4 バイトのポインタにアドレスが収まらなければプログラムが終わります。
- `CANCEL` の後、および呼び出しの後の `LOCAL-STORAGE` では、`forgetStorage()` と `forgetLocalStorage()` がその記憶域のアドレスを忘れます。
- プログラムがアドレスを使うパラメータは引数のある場所にあります：呼び出す側が引数のアドレスを求め（そのため引数のレコードは `Cobol.Area` です）、パラメータは `run()` の前にレコードの順に `pointTo` でそれを得ます。インタプリタがプログラムの開始時にするのと同じです。
  - そのためプログラムがそこに入れたものは呼び出し側ですぐに見え、ない引数は `NULL` になり（IBM ではアドレスのない引数でプログラムが終わります）、パラメータへの `SET ADDRESS OF` はプログラムが見る場所を変えるだけです。
  - それに渡す `BY CONTENT` や `BY VALUE` の写しは、自分のアドレスを持つ新しい `Cobol.Area` で、`run()` の後で忘れられます。
- アドレスが使われるパラメータに渡すだけのパラメータは、引数と、それがある記憶域のひとまとまりと一緒に共有し（`Cobol.shareWith(parameter, area, first, size)`）、`Cobol.addressShared` がそのひとまとまりからアドレスを与えます。
  - アドレスが使われるパラメータ付きの節のパラメータも同じで、その `BY CONTENT` の写しは引数ごとの `Cobol.copyAt` で、インタプリタと同じく毎回同じ記憶域です。
  - 拒否するもの：ポインタが指すレコードをそのようなパラメータに渡していくこと（どの記憶域にあるかわからないため）。
- `ALLOCATE` は新しい記憶域（ゼロ、または `INITIALIZED` が入れるもの）を、自分のアドレスを持つ `Cobol.Area` として与えます。インタプリタと同じく全部で 2^30 バイトまでで、空きがなければ（ヒープにない場合も）ポインタは `NULL` になります。その文字は Java の `char` の配列 1 つで、ゼロで直接作られ、写しは作りません。そのため最大の `ALLOCATE`（2^30 文字）はヒープを 2 GiB 使います。
- `FREE` はそのアドレスを忘れ、ポインタを `NULL` にします。`ALLOCATE` が与えたのではないアドレスではプログラムが終わりますが、GnuCOBOL では何も起きません。ポインタが指すレコードの中の引数はパラメータと共有するので、その記憶域が解放されると呼ばれたプログラムでもなくなります。
- `SET ... TO ENTRY` は同じ数からプログラムにアドレスを与え（毎回同じ）、アドレスからプログラムへの表に記録し、ポインタによる `CALL` はそこでプログラムを見つけます。`CANCEL` はそれを無効にしますが、GnuCOBOL では無効にしません。ほかのプログラムの中のプログラムはアドレスを持たず拒否し、未知の名前も拒否します（GnuCOBOL では `NULL`）。
- [MF] `ADDRESS OF PROGRAM` は `calls.rs` の `outermost_address` が扱います。定数は翻訳時に決まり、項目の名前は独立したすべてのプログラムを並べた `switch` で決まります。`0L` は `NULL` で、項目の名前の警告は `Cobol.noted` が持ちます。条件では、そこに来る前に何も実行できないので、項目の名前は拒否します。ポインターの `CALL` は、同じ名前の内部プログラムがあっても、独立したすべてのプログラムを見つけます。

インタプリタがアドレスを与える箇所（`crates/cobaltite-interp/src`）と、Java で与える箇所：

| 箇所 | インタプリタ | Java |
| --- | --- | --- |
| 項目の `ADDRESS OF`：`SET`、比較、`INITIALIZE ... REPLACING DATA-POINTER`、`CALL ... ADDRESS OF` | `pointers.rs` の `address`、`address_at` | `pointers.rs` の `pointer_value` が作る `Cobol.address`、`Cobol.addressIn` |
| プログラムがアドレスを使うパラメータ、プログラムの開始時 | `pointers.rs` の `tell_addresses` | `calls.rs` の `tell_addresses`：`run()` の前の `pointTo` |
| `GOBACK` と `EXIT PROGRAM` の `GIVING ADDRESS OF`（Micro Focus） | `address` | `calls.rs` の `give_back` |
| `ALLOCATE` | `pointers.rs` の `new_storage` | `pointers.rs` の `allocate` が作る `Cobol.Addresses.allocate` |
| `SET ... TO ENTRY`、プログラムの `ADDRESS OF` | `pointers.rs` の `address_of_program` | `calls.rs` の `program_address` が作る `Cobol.Addresses.ofProgram`、入口点は `ofEntry` |
| Pro*COBOL の `CALL "SQLADR"` | `sql.rs` | `sql.rs` の `sqllib`：引数の `Cobol.address` を `CobolSql.sqllib` に渡す |
| `EXEC CICS ADDRESS`、`GETMAIN`、`DFHCOMMAREA` | `cics.rs` | ✘ Java に `EXEC CICS` はない |
| DL/I の PCB | `dli.rs` | ✘ Java に `EXEC DLI` はない |

### データと記憶域

- **複数の見方をされる記憶域**は、文字を持つ `Cobol.Area` です（`areas.rs`）：ファイルの複数のレコード、複数のデータ項目が使われる `REDEFINES`、`RENAMES`、そして `IS NUMERIC` の場合や集団項目への `MOVE HIGH-VALUES` の後のように、数値でないことがありうる数値項目です。各記述は、そのデータ項目を取得・設定するメソッドを持つクラスです。それ以外のデータはすべてフィールドのままで、片側しか使われない `REDEFINES` もそうです。どちらの名前も使われないときでも、最初のバイトが数値でない数値項目は領域になります。その集団がそのバイトを持つためです。
- **`VALUE` のないデータ**の初期値は、インタプリタが与えるバイトです：IBM では `LOW-VALUES`、GnuCOBOL では規則 `initialized` が入れるもの。テキストはその文字で、たとえば `"\000".repeat(8)` です。
  - バイトが数値でない `DISPLAY` または `COMP-3` の数値項目は、プログラムが使う前に必ず設定するなら、フィールドのままです。これは Java が変数の確実な代入を調べるのと同じ方法で調べます（`assigned.rs`）。`PERFORM` の後で未設定でありうるのは、`PERFORM` の前と手続きの終わりの両方で未設定でありうるものだけなので、プログラムの最初に一度実行された段落は後の `PERFORM` に影響しません。
  - 値だけで使われる数値（算術、数値の比較、数値への `MOVE` にだけ現れるもの、`only_by_value`）は常にフィールドで、初期値はインタプリタが `Number::get` でそのバイトから読む値です。プログラムが最初からやり直すときも同じです。ただし、規則が符号を保つとき（`run.sign-of-zero`）の負の符号の付いたゼロは別で、フィールドでは表せません。
  - そうでなければ `Cobol.Area` に入り、理由を述べるコメントが付きます：ある経路で設定される前に使われうる、またはそれがわからない。
  - occurrence が 64 個以下の表は、添字がすべて数値のところで一つずつ調べます。
  - それより大きい表の中、`REDEFINES`、`GLOBAL`、`EXTERNAL` を持つもの、`CALL` に渡されるもの、行の `ACCEPT`、`STRING`、`UNSTRING`、`INSPECT REPLACING`、ファイル、またはその集団項目やその一部への、数値を全体に格納するのではない書き込みで変更されるもの、ポインタや `ALTER` のあるプログラムの数値項目がそうです。
  - `BINARY`、`COMP-5`、浮動小数点はどのバイトでも数値なので、フィールドのままです。
- **`PICTURE` を超える値を持つ `BINARY`** は、インタープリターと同じく全バイトの数値になります。Micro Focus の `TRUNC`（HRCDRHCDIR73）と IBM の `TRUNC(STD)` は格納時に桁を切り捨て、読み取り時には切り捨てません。
  - 数値の格納以外の方法で設定されうる項目だけが、バイトに基づく型と範囲を持ちます（`filled.rs`、`Program::filled`）。このとき `9(9) COMP` は `long`、`9(18) COMP` は `BigDecimal` です。ほかの項目は `PICTURE` に基づくままです。
  - 対象は、`REDEFINES` や `RENAMES` のある項目、文字を受け取る集団の中の項目、読み込まれるレコードの中の項目、`EXTERNAL` の項目、ポインターが指しうる項目、`LINKAGE SECTION` の項目、`BY REFERENCE` で渡す項目、`RETURNING` の後の項目、`VALUE` がなく設定前に使われうる項目です。
  - IBM の規則では、中間結果の桁数は `PICTURE` で決まります。それを超えると桁あふれです。`ON SIZE ERROR` があれば事前に検査し（`size_tests`）、なければ実行が終わります（`HexFloat.limited`）。このような項目の `ABS`、`MAX`、`MIN` などの関数でも同じです。段階の桁数が上限（30 または 31）に達しているときは、超えても桁あふれではありません。`HexFloat.carried` が先頭の桁を切り捨てます（`cuts_digits`）。`SUM` と `RANGE` の各段階（`limited_steps`）と、`REMAINDER` 付きの `DIVIDE` の商、積、差も同じです（`carried_quotient`、`carried_remainder`。インタプリタの `limited_division` と同じ）。`PICTURE` または 2 進項目のバイトがそれだけの桁を許すときだけ書き出します。
  - Micro Focus の `ARITHMETIC"OSVS"` と `"VSC2"`（HRCDRHCDIR1A）では、このとき何も格納せずに実行を続けます。項目による除算も含む場合は `try` で順序を保ち、先に起きたゼロ除算だけが実行を終わらせます。そこでは、`SUM` と `RANGE` の途中の桁数が多すぎうる場合、`ON SIZE ERROR` がなければ翻訳を拒否します。
  - 8 バイトを超える `BINARY (n)`（HRLHLHPDF40Q）は `BigDecimal` です。符号なしの 16 バイトで最上位ビットが 1 の数値は、インタープリターと同じく読み取り時に実行を終わらせます（[意味規則](../execution/semantic-rules.md)を参照）。そのため、このような `COMP-5` の項目は常に領域に置かれ（`find_areas`）、`BINARY` の項目は `CALL` がそのバイトを設定しうる場合に置かれます。`CALL` は文字を渡すだけで、数値としては読み取りません。
  - Micro Focus の 19 から 38 桁の `COMP`、`COMP-5`、`COMP-X` と、`X(9)` から `X(16)` も同じです（HRLHLHCLANU935、HRLHLHCLANU943。テスト `binaries_of_19_to_38_digits_hrlhlhclanu935_hrlhlhclanu943`）。
  - `TALLYING` のカウンターに収まらなければ実行が終わります（`counting_range`）。`COMP` と Micro Focus の `COMP-5`（HRLHLHCLANU943）は `PICTURE` まで、IBM と GnuCOBOL の `COMP-5` はバイトまでです。
  - `POINTER` と `GO TO DEPENDING ON` はこのような項目を受け付けます。`int` でない数値は位置でも手続きの番号でもなく（`Cobol.intOrZero`）、ポインターはそのまま残ります。添字に使うと実行が終わります（`Cobol.occurrence`）。`int` より桁の多いほかの `POINTER`（`PIC 9(12)` など）も同じです（`tests/programs.rs` のテスト `pointers_of_twelve_digits`）。
  - `CALL` の `RETURNING` が受け取る数は、インタープリターと同じく `MOVE` として格納するので、大きすぎる数は `PICTURE` で切られます（`calls.rs` の `take_returned`、テスト `filled_in_other_ways_hrcdrhcdir73`）。
  - 別々に翻訳したプログラムは互いを呼び出しません（与えたプログラムにないリテラル名の `CALL` を参照）。そのため、USQ097 のレベルが異なるクラスの間でこのような項目が渡ることはありません。
  - テスト：`tests/filled_binaries.rs`。
- `MOVE`（ゾーン 10 進数への `ZERO` の `MOVE` は除く）、`ACCEPT`、`STRING`、`UNSTRING`、`INSPECT` によって任意の文字を受け取る集団項目の中の**数値**と、プログラムが読み込むレコードの中の数値は、インタプリタと同じく文字を保持するように、`Cobol.Area` に入ります（`areas.rs` の `items_with_any_characters`）。数値は使われるときにだけ調べます。ゾーン 10 進数はその文字として表示・転記され（`xxxText()`）、集団項目から数値への `MOVE` はそこに文字を入れます（`setXxxText`）。それ以外の箇所、たとえば入れ子のプログラムが読み込むレコードでは、そのような数値の中の空白は 0 になり、数字でないそれ以外の文字はプログラムを終了させます。それぞれに注記があります。
- **OCCURS DEPENDING ON を持つ集団項目**は、常に表全体を持ちます。集団項目が全体として使われる箇所で、そのテキストだけを `substring` で切り詰めます。ただし、レコードがすべて同じ長さのファイルへの `WRITE` と `REWRITE` は、レコード領域の全体を書きます（`writes_whole_area`）。`INITIALIZE` は、出現数を引数とするメソッドです。
- **Micro Focus の `USAGE NCHAR` と `JAPANESE`** は、英数字項目と同じく、そのバイトを持つフィールドです。それらを単独で使うものはすべて IR が拒否するので、それらを使うのはそれらを含む集団項目だけです（`data.rs` の `is_text`）。
- **複数のデータ項目への MOVE** は、それぞれについて転記するものを取り直します。そのうちの一つを設定することでそれが変わりうる場合は、最初の項目の前に一度だけ取り、ローカル変数に入れます（`sent.rs`）：
  - 送り出し側の添字、部分参照、関数は一度だけ評価します（Enterprise COBOL 6.4 言語解説書 429 ページ "MOVE statement"、HRLHLHPDFA02）。
  - 送り出し側が受け取り側の項目と記憶域を共有する場合（名前によっても、ポインタによっても）、後の項目が何を受け取るかを述べたマニュアルはありません。Java はインタプリタと同じにします。
  - GnuCOBOL の規則では、添字も部分参照もない項目は読み直します。cobc 3.2 で測定した結果です。
- **Micro Focus で、転記するものの途中から始まりうる項目への MOVE** は、プログラムの実行時に距離を調べます（HRCDRHCDIR8G）。`BYTE-MODE-MOVE` がなければ実行を終わらせ（`Cobol.notWithin`）、あれば文字を一つずつ転記します（`Cobol.movedOver`）。`READ INTO` も同じです。転記するのはその時点でそこにある文字で、同じ `MOVE` の別の項目の後でも同様です（[例](../using/java-calls.md#move-within-the-sender)）。
- **GnuCOBOL のゾーン 10 進数** を、それとバイトを共有する項目へ MOVE すると、インタプリタと同じく実行が終わります（`run.zoned-moves`）。ポインタだけがそれを示す場合は、プログラムの実行時に調べます（`Cobol.shareBytes`）。
- **ポインタが届きうる数値** は、ほかの記述が設定できるため、その文字を保持します（`is_at_address`）。
- **REPLACING のある INITIALIZE**（`BY` の後がリテラル）と、編集項目の INITIALIZE は、IR が持つバイトをそれが覆う各項目に入れます（`initialize_replacing`）。各項目の添字は `INITIALIZE` の後に指定した項目のもので、その項目自身は `OCCURS` を持てます。2 行以上になるときは、最初の行が添字を変えることがあるので、添字を局所変数に入れます（`found_once`）。項目ごとに求め直す GnuCOBOL では入れません。バイトで持つ集団項目では、その領域に直接入れます。`OCCURS` か `REDEFINES` を含む集団項目は、そのためにバイトで持ちます（`find_areas`）。IR はすべての出現のバイトを持ち、ほかを再定義する項目のバイトは持ちません。`BY` の後が項目の場合は、IR の `MOVE` です。IR は表の中の項目の各出現にそのアドレスで転記し、`INITIALIZE` の後の集団項目の添字しか持ちません。Java は残りの添字を、そのアドレスと `Datum` の表から数値として補い（`element_of`。GLOBAL 項目では、それを持つプログラムの `Datum`）、求められない場合は拒否します。そうした `MOVE` が運ぶ未定義の印も同じ出現に付きます。Micro Focus の FASTINIT で、表の最初の要素が `FILLER` 項目かポインタをほかの要素に写す場合、`BY` の後が項目なら拒否します。写す先の集団項目がないためです。
- Micro Focus の **FASTINIT**：IR は `INITIALIZE` の前に、表の最初の要素の `FILLER` 項目をほかの要素に写します。このときレコードは `Cobol.Area` で、これらの写しはそのバイトの写しです（`fast_copy`、`cobaltite_ir::undefined::first_element_copy`）。未定義のバイトと未知のバイトの印を伴い、`Cobol.copyMarks` が元の部分の印を `ACCEPT ... FROM ENVIRONMENT` や NULL の印も含めて受け側に付けます。元はそのバイトを使うものとは見ません（HRLHLHPDF90B）。
- **`PROGRAM COLLATING SEQUENCE`** はフィールド `collation` で、各文字の位置と各位置の最初の文字を持つ `Cobol.Order` です。文字の比較はこれを使い（`collation.compare(a, b)`）、文字の `MAX`、`MIN`、`ORD-MAX`、`ORD-MIN` も同様です。`run.ord-and-char` が `by-sequence` なら `ORD` と `CHAR` も使います。`SORT` や `MERGE` のキーは文の順序、なければプログラムの順序を取ります。
- **WHEN-COMPILED** は `cobaltite run` と同じくプログラムが開始された時刻です：`Cobol.STARTED` で、`Cobol` が読み込まれた時刻を取ります。プロパティ `cobaltite.clock` はテストのためにその時計を固定します。
- **日付と時刻**は `Cobol.clock` から来るので、テストで設定できます。

### 文字列

- **STRING** はテキストの和で、`Cobol.insert` でその受け取り側に入れます。直前の行が受け取り側、または `INSPECT TALLYING` のカウンタをクリアするだけの場合、文自身がそれを設定します（`take_clearing`）。後のデータ項目、区切り文字、または POINTER の項目が受け取り側の中にありうる場合は、`Cobol.Stringing` がインタプリタと同じく一つずつ入れます（`string_by_items`）。その場合に何が正しいかを述べたマニュアルはありません。順に評価する GnuCOBOL では、添字、長さ、または関数の引数が名前によって受け取り側の中にある場合は拒否します。添字が項目にあるものなど、実行を止めうる項目、区切り文字、関数も、文がそこに達するとは限らない場合（あふれが起こりうる位置の後、または `POINTER` があるとき）は同じ方法で入れ、`if (!string.overflows())` の中に置きます。
- **UNSTRING** は、オブジェクト `Cobol.Pieces` から断片を取り出します。文が一度だけ評価する添字は、その前のローカル変数になります。実行を止めうる受け取り側は `if (pieces.hasNext())` の中に置き、`POINTER` があるときはそのような区切り文字も同じです。**INSPECT** は、どの指定もほかの指定から何かを奪わない場合は `String.replace`、`Cobol.count` などを使い、それ以外では `Cobol.tally` と `Cobol.replacing` を使います。
- **INSPECT** は、符号付きの数値では符号を除いた数字を、インタプリタと同じく数えます（`inspected`）。そのような数値（ゾーン 10 進数だけが許されます）の `REPLACING` と `CONVERTING` は、`Number::put_characters` と同じく数字を変え、ゼロになっても符号を保ちます。数字でない文字が入るとプログラムは終わります。Java の数値には負のゼロがないので、この数値は文字を持ちます。`Cobol.Area` にあり（`items_with_any_characters`）、`Cobol.fieldDigits` と `Cobol.putDigits` が読み書きします。
- **PICTURE に `P` のある数値**：`DISPLAY` は、ランタイムの `moves.rs` の `display` と同じく、数字に `P` の表すゼロかその前の小数点を付けて表示します（`Cobol.showScaled`）。`P` のある編集項目から数値への `MOVE` は、表示している数を `P` のゼロも含めて取ります（負のスケールの `Cobol.deEdit`）。Micro Focus の規則（`run.display-numbers = "micro-focus"`）では、`DISPLAY` は格納されている数字だけを、`P` のゼロも小数点も付けずに表示します。ほかの数値と同じく USAGE DISPLAY に変換され（HRLHLHPDF80D）、`P` は項目の文字ではないためです（HRLHLHPDF40G）。`moves.rs` の `display_as` も同じです。
- 大きくなりすぎた**カウンタとポインタ**は、`Cobol.counted` でプログラムを終了させます。

### ファイルと報告書

- **ファイル：** `read()` は終わりで null を返します。Micro Focus の `FDCLEAR` では、各 `write` の後、レコード領域は `DEFAULTBYTE` のバイトになります。キーを持つファイルでは `INVALID KEY`、`NOT INVALID KEY` と宣言部分の前です（`clear_record`）。キーが無効な `write` と、ファイルの境界を超える `write` は、領域を変えません（`leavesRecordArea()`）。`WRITE ... FROM` と `READ ... INTO` でしか使われないレコードは、集団項目か普通の文字列ならフィールドを持ちません。`MOVE` で文字が変わらないためです。数字、編集項目、`JUSTIFIED` のレコードはフィールドを持ち、`MOVE` の規則で転記します。
- **RECORD VARYING ... DEPENDING ON：** `length()` は読み込んだものの長さを返し、`withLength(n)` は `write` の前に来ます。書き出すのは、COBOL と同じくレコード領域の先頭部分なので、複数の長さのレコードは `Cobol.Area` です。
- **キーを持つファイル**は `KeyedFile`（`keyed.rs`）で、キーを指示されてから何をするかを指示されます：`c.at(id).find()`。`try` 付きのメソッドは、COBOL が `INVALID KEY` を持つ箇所で false を返します。`try` なしのメソッドはプログラムを終了させるか、`FILE STATUS` を設定するだけです。`READ PREVIOUS`（`readPrevious()`）は、インタプリタと同じく、読み込みの現在位置から進みます。`KeyedFile.Reading` はインタプリタの状態をそのまま写しています。Micro Focus では、`locksRecords(...)` が `LOCK MODE` と指令に従ってファイルがレコードをどうロックするかを示し、`reading(...)` が `READ` のロックの句を渡します。`UNLOCK`（`unlock(...)`）はそのロックを解除し、`COMMIT` と `ROLLBACK` はすべてのファイルのロックを解除します（`CobolFile.freeAllRecords()`）。GnuCOBOL にはレコードのロックがなく、`UNLOCK` は `FILE STATUS` を設定するだけです。
- **ファイルの規則**は、インタプリタと同じく、それぞれ独立に従います：`asGnuCobol()` は GnuCOBOL の状態コード（`files.status`）、`counted()`、`varying()` または `headed(...)` はレコードの前の長さ（`files.length-of-record`。キーを持つファイルも同じで、`headed()` の索引ファイルは `run` が書くものと同じバイトです）、`ofMicroFocus()` は行（`files.line-sequential`）、`over(...)` と相対ファイルの `keepsRest()` は領域の残り（`files.rest-of-area`）です。そのため規格は、IBM の状態コードと GnuCOBOL の長さと領域を併せ持てます。
- `LOCK`、`NO REWIND`、`REEL` または `UNIT` を伴う **`CLOSE`** は `closeWithLock()`、`closeNoRewind()` または `closeReel()`、`OPEN … NO REWIND` は `noRewind()` です。状態コードはインタプリタと同じです：`LOCK` で閉じたファイルを再び開くと 38、テープでないファイルは 07 になります。
- **名前がデータ項目にあるファイル**は、開く前に毎回名前を指示されます：`f.named(path).openInput()`。
- **OPTIONAL ファイル**はそのことを指示されます（`optional()`）。存在しないファイルは、入力ではレコードを持たず、それ以外では作られます。インタプリタと同じです。そのとき `OPEN` の状態は "05" です。`OUTPUT` については GnuCOBOL の行順ファイルの場合だけです。cobc と同じく、ディレクトリがない GnuCOBOL の I-O ファイル（順ファイルまたは相対ファイル）と、I-O で開いた行順ファイルは作られません：それらはレコードを持たず、`REWRITE` は "43"、相対ファイルへの `WRITE` は "24" を返します。GnuCOBOL では、存在しないファイルに対するキーによる最初の `READ` は終わりを知らせます。
- **レコード領域の残り**は、短いレコードを読み込んだとき、GnuCOBOL の規則により元のままです。そのため `read()` の前に `over(area.text())` がそこにあるものを知らせます。`READ ... INTO` は読み込んだものだけを受け取ります（`whole(text)`）。相対ファイルでは、レコードの長さとともに領域全体を保持します。
- ファイルの終わりにある**完全でない固定長レコード**は、GnuCOBOL と ISO 1985 の規則により読み込まれ、実行は続きます。各 `READ` には、プログラムのレコードの内容を渡す `over(…)` が付きます。`INTO` と `FROM` だけがレコードを指定し、プログラムにそのフィールドがない場合は、ファイルが自分で保持します：`keepsRecord()`。
- IBM で、短いレコードの後に **READ が未定義のまま残したバイト**は、インタプリタがプログラムを終了させる箇所で、`cobaltite_ir::undefined` の規則によりプログラムを終了させます（`undefined.rs`）。そのようなファイルのレコードは領域であり、`Cobol` は領域の未定義バイトを保持します：`READ` の後の `Cobol.readTo`、文が使うものに対する `Cobol.used`（文の開始時に検査します）、条件の中の `Cobol.defined`、`WRITE` と `REWRITE` の前の `checking`、そして `INITIALIZE` の前の `Cobol.passedOver` です。これは印をそのまま残し、そのようなバイトを使うときに知らせます。文が入れないバイトの印を消す文はありません。領域に入れたものはもう未定義ではありません。そのようなデータ項目の一部への `MOVE` は、その部分だけに入れます。
- **そのようなレコードの一部を渡す `CALL`** は、プログラムに入る前に、引数の後ろにあるものを `Cobol.usedBehind` で調べます。範囲は、呼ばれたプログラムの仮引数が届くところまでです。より長い仮引数へ渡される仮引数には `behindA` のような二つ目のフィールドがあり、`CALL` ごとに、引数から後ろのレコードをそこに入れます（`undefined::carried`）。より長い仮引数へ渡す `R(1:N)` のような一部は、レコードの中でその後ろにあるバイトを受け取ります（`Cobol.charactersFrom`）。まだできないもの：呼ばれたプログラムが使う、より長い仮引数（[手引き](../using/other-results.md#短いレコードの一部を渡す-call)）。
- **`SAME RECORD AREA`**：これを共有するファイルのレコードは一つの `Cobol.Area` にあり、大きさは最大のレコードです。小さいレコードはその一部です。プログラムがほかのファイルのレコード名しか使わない場合も、`READ` はこの領域に入れます。`SORT` ファイルのレコードも同じです。`SELECT` の順序にかかわらず、領域は最初に記述されたレコードの前で宣言します。
- **レコードより文字数の多い `RECORD CONTAINS`**（`has_longer_area`）：レコードは句と同じ長さの `Cobol.Area` で、インタプリターの記憶域と同じです。最初のレコードの後のバイトは、初めはインタプリターと同じです。すべてのレコードが句の長さのとき（IBM と、`RECMODE"F"` の Micro Focus）、短いレコードの `WRITE` と `REWRITE` は領域全体をファイルに書きます。これがある `SORT` ファイルはまだ拒否します。
- **`EXTERNAL`** のレコードは領域で、その記憶域は `Cobol.external(record, name, size, byteAtFirst, program, canBeShorter, nulls...)` が与えます。最初のプログラムが作り、Micro Focus ではそのプログラムの `DEFAULTBYTE` のバイトで埋めます。オブジェクト参照だけは null です（`nulls` がそれぞれの位置と大きさを持ちます）。ほかの方言ではバイト 0 です。ほかのプログラムは長さが許す限り同じものを受け取ります。それを長く（規則が許さないときは短く）記述したプログラムは、最初に呼ばれたとき、何も実行せずにインタプリターと同じメッセージで実行を終えます（`the EXTERNAL record 共有 has 6 bytes in 副, but 4 bytes in the program before`）。そのオブジェクトはこのときクラスの初期化で作られ、`main` は `ExceptionInInitializerError` の中の失敗を伝えます（`Cobol.failed`）。まだ呼ばれていないプログラムの `CANCEL` は、インタプリターと同じく何もせず、そのクラスにも触れません（`Cobol.isLoaded`）。`EXTERNAL` ファイルは一つの `CobolFile` で、`CobolFile.external(name, () -> ...)` が最初のプログラムのために作ります。各プログラムはそれでも自分の `FILE STATUS` を設定し、自分の宣言部分を持ちます。
- **`LINAGE`**：`OPEN` の前に毎回、ファイルはその時点の句の値 `f.paged(lines, footing, top, bottom)` を受け取ります。`WRITE` の前には、次のページに移るときだけ受け取ります（`if (f.turnsPage(1)) { f.paged(...); }`）。ランタイムの `write_on_page` と同じくページと `LINAGE-COUNTER`（`f.linageCounter()`）を自分で持ちます。`END-OF-PAGE` 付きの `WRITE` はその後に `f.isAtEndOfPage()` を調べ、エラーがなくページの終わりに達しなかった `WRITE` のあとに `NOT END-OF-PAGE` が来ます。
- **ファイルのエラーの宣言部分**は、クラス `CobolFile.Declarative` のフィールドで、その節を実行します。文は、プログラムがそのファイルのために持つ宣言部分をファイルに指示します：`f.declaring(errors).openInput()`。`f.declare()` はそのとき必要なもの、つまりファイルを開いたモードに対する最初のものを実行します。実行した場合、文の残りは省かれます：`if (!f.declare()) { ... }`。`unexpected()` は、文にそのための指定がないので、ファイルの終わりや無効なキーがエラーであることを示します。ファイルを持つプログラムを囲むプログラムの `USE GLOBAL` のものは、そのプログラムのクラスのフィールドで、そのクラスはこのプログラムのクラスを囲んでいます：`Outer.this.errUse`。Micro Focus 以外のすべての方言では `Outer.this.errUse.apart()` で、自分の PERFORM と `TIMES` の回数を持ちます。
- **ファイルのエラーの宣言部分**は、クラス `CobolFile.Declarative` のフィールドで、その節を実行します。文は、プログラムがそのファイルのために持つ宣言部分をファイルに指示します：`f.declaring(errors).openInput()`。`f.declare()` はそのとき必要なもの、つまりファイルを開いたモードに対する最初のものを実行します。実行した場合、文の残りは省かれます：`if (!f.declare()) { ... }`。`unexpected()` は、文にそのための指定がないので、ファイルの終わりや無効なキーがエラーであることを示します。ファイルを持つプログラムを囲むプログラムの `USE GLOBAL` のものは、そのプログラムのクラスのフィールドで、そのクラスはこのプログラムのクラスを囲んでいます：`Outer.this.errUse`。Micro Focus では `SORT` と `MERGE` も `USING` と `GIVING` の各ファイルについて `f.declare()` を呼びます。手続きが戻った後に文が先へ進むかどうかは `CobolSort.goOn` が決めます（`UFI043`）。
- **SORT** は `CobolSort`（`sorting.rs`）で、メモリ上のリストです。各キーは、レコードのテキストから自分の部分を取り出す比較子です。ゾーン形式の数はインタプリタと同じ読み方で読みます（`Cobol.fromZoned`）。文字が数字でないときも同じで、規則 `run.invalid-zoned` により、GnuCOBOL では各文字の最後の 4 ビットを取り、その他ではプログラムが終わります（Micro Focus ではエラー 163）。プログラムの main メソッドがこの規則に従って `Cobol.readsLowBits` と `Cobol.stopsWith163` を設定します。レコードの長さが異なる場合、各レコードは自分に属する末尾の空白を保持しますが、GnuCOBOL の規則（`asGnuCobol`）では、すべて領域と同じ長さです。
- **報告書**（`reports.rs`）：IR は報告書の文を他の操作から作り、どの項目にも属さない場所（`ReportStorage`）を使います。LINE-COUNTER、PAGE-COUNTER、SUM のカウンタ、コントロールについて分かっていることはフィールドです。印刷される各行は `Cobol.Area` で、その項目は領域の項目と同じようにメソッドを持ちます。IR の各ルーチン（グループを印刷するものなど）はメソッドです。制御が戻る場合、そのブロックはループ内の `switch` の case になり、そうでなければ順に並びます。`GENERATE` が加えるものは、`SUM` のある記述項の位置で探します。記述項がコピーブックにあっても同じです。`CobolFile.print` と `printPage` は、インタプリタと同じように行を印刷し、次のページに進みます。

## テスト

- `programs.rs`、`files_and_calls.rs`、`nested_and_shared.rs`、`keyed_and_sorted.rs` は機能ごとのプログラムを持ち、クラス全体をテキストとして比較することもします。
- `hexadecimal.rs` は IBM の浮動小数点用、`gnucobol.rs` は GnuCOBOL の規則用のものを持ち、ランダムなプログラムも、拒否されなければそれらで比較します。
- `random.rs` は、ランダムなデータ、文字列、制御の流れ、レコード、複数の記述や長さを持つレコード、入れ子のプログラム、レコードの長さが異なるファイル、キーを持つファイルを使うプログラムを作ります。`COBALTITE_FUZZ` はその数、`COBALTITE_SEED` は開始点です。

これらには JDK（17 以降）が必要です。`COBALTITE_COBC` に `cobc` のパスを指定すると、注記 `AGAIN` を持つプログラムを GnuCOBOL と比較します。指定しなければそれらは省きます。

`COBALTITE_NIST_JAVA=1` を指定すると、`apps/cobaltite-cli/tests/nist.rs` は COBOL 85 テストスイートのプログラムも変換し、その報告を `cobaltite run` のものと比較します。そのファイルの冒頭を参照してください。入力の記述のあるプログラムは `COBALTITE_INPUT` で記述を受け取ります。NC214M の記述は日付と時刻を止める（`now`）ので、それを表示する報告も丸ごと比較します。
