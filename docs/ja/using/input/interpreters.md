# PL/SQL と T-SQL のインタープリター

[English](../../../using/input/interpreters.md) · [简体中文](../../../zh/using/input/interpreters.md) · 日本語

この文書は英語版 [`docs/using/input/interpreters.md`](../../../using/input/interpreters.md) の翻訳です。正式なのは英語版です。

[プログラムの入力の記述](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

## PL/SQL インタープリター

PL/SQL は Oracle が自らの手続き型 SQL（procedural SQL）に付けた固有名で、一般名ではありません。下記の `plsql = "interpreter"` は Oracle の PL/SQL だけを対象にします。SQL 標準の手続き型言語は SQL/PSM（ISO/IEC 9075-4）で、ほかのデータベースはそれぞれ違う名前を使います：

- PostgreSQL：PL/pgSQL（ほかに PL/Python、PL/Perl、PL/Tcl など、総称 PL/*）；
- SQL Server と Sybase：T-SQL（ストアド プロシージャは言語の一部）；
- Db2：SQL PL；MySQL と MariaDB：ストアド プログラム（stored programs / stored routines）、SQL/PSM 風；
- Informix：SPL（SQL/PSM も対応）；Teradata：SPL；SAP HANA：SQLScript；Snowflake：Snowflake Scripting；BigQuery：GoogleSQL scripting。

`plsql = "interpreter"` なら、データベースの代わりに Cobaltite 自身のインタープリター（crates/cobaltite-plsql）が PL/SQL のブロックを実行します：

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"
```

- インタープリターを使うのはこのときだけです。`[database]` がないとき、または `plsql` がほかの値のときは、ブロックもほかの文と同じように扱います（`connect` があればデータベース、なければ答え）。
- `connect` があればほかの文はデータベースへ行き、なければファイルの答えが返します。
- インタープリターのバージョンは `kind` によるもので、Pro\*COBOL のリリースにはよりません。19、21、23、26 に対応します。19 と 21 の文面はそれぞれの Error Help のページと Database Error Messages から取り、23 と 26 の文面は Oracle AI Database 26ai Free（23.26.4）で測りました（[evidence.md](../../evidence/plsql.md#plsql-versions)）。`kind` にバージョンがないとき、またはほかのバージョンのときは、対応するバージョンを示して拒否します。19 では、21c で入った `FOR` の拡張イテレーターと限定式の `OTHERS` を拒否します。
- ブロック内の静的 SQL も同じく、データベースか答えに渡します（下記）。
- ストアド プロシージャ、関数、パッケージ（Pro\*COBOL 6-16 の CREATE [OR REPLACE] PROCEDURE、
  FUNCTION、PACKAGE、PACKAGE BODY と DROP）は接続のセッションに保存し、ブロックがそれらを呼び、
  SQL の CALL も、動的 SQL のものを含めて実行します（[PREPARE した CALL](databases.md#procobol-prepared-call)）。それらの中の SQL 文はブロックと同じように実行し、ブロックとパッケージのオーバーロードは
  引数の型で選びます（[evidence.md](../../evidence/plsql.md#plsql-stored)、
  [evidence.md](../../evidence/plsql.md#plsql-overloads)）。NOCOPY、AUTHID、OR REPLACE と EDITIONABLE 以外の
  CREATE の句は拒否します。
- インタープリターにあるのは、プログラム自身が作成した単位だけです。データベースにしかない単位の使用や DROP は、名前を示して拒否します：`…, which the database has and the interpreter of PL/SQL does not`。そのような単位の CREATE OR REPLACE も拒否します。OR REPLACE のない CREATE と、別の種類の CREATE は ORA-00955 です。スキーマの表やほかのオブジェクトと同じ名前のときも同じです。そのようなブロックは `plsql = "database"` で実行できます。
- プロシージャ、関数、パッケージの名前はそれぞれ 1 つです。CREATE OR REPLACE はパラメーターが違っても置き換え、同じ名前の別の種類は ORA-00955 です。
- CREATE と DROP は、`connect` のデータベースでそれまでの変更をコミットします。失敗したときも同じですが、名前がないとき（ORA-04050）はコミットしません。
- コンパイルできない単位も、Oracle と同じく存在します。CREATE は警告で終わり（[SQLWARN5](sql.md)）、CALL すると ORA-06575、ブロックで使うと PLS-00905 です。データベースにはその単位がないため、USER_ERRORS にエラーはありません。本体がない、または本体がコンパイルできないパッケージの使用は拒否します。プログラム自体では、プログラムが作成した単位を EXECUTE IMMEDIATE の CALL で呼び出すとそれを実行します。ブロックの中では、そのような EXECUTE IMMEDIATE は拒否され、ブロックの中でその単位を直接呼び出します。
- エラーで終わったブロックや拒否されたブロックが `connect` のデータベースに加えた変更は、最後の COMMIT か ROLLBACK より後のものが残りません。Oracle と同じです。CALL と EXECUTE IMMEDIATE のブロックも同じです。ただし、どのハンドラーも受け取らない NO_DATA_FOUND でサブプログラムが終わったとき、CALL の結果を述べたマニュアルはありません。これは `UPL003` の点で、拒否します。`--unspecified UPL003=measured` は Oracle Database Free 23.26.4 と同じく、エラーとせず、変更は残り、ホスト変数は値を受け取りません。そのためにインタープリターは `COBALTITE$BLOCK1` などの名前のセーブポイントを設定します（[evidence.md](../../../evidence/plsql.md#plsql-transactions)）。EXECUTE IMMEDIATE で呼び出したデータベースのプロシージャが COMMIT を行うと、その後で失敗したブロックは両方のエラー（ORA-01086）を示して拒否されます。COMMIT の後の変更は、プログラムが ROLLBACK するまで残ります。
- 書式のない変換はセッションに従います（[evidence.md](../../../evidence/plsql.md#plsql-territories)）：
  - `connect` があるときは、日付とタイムスタンプの書式、小数点文字、通貨記号、週の最初の曜日、タイム ゾーンは NLS_LANG と ALTER SESSION によります。ALTER SESSION は、プログラムからでもブロックの EXECUTE IMMEDIATE からでもかまいません。
  - `connect` がないときは NLS_LANG の地域によります。NLS_LANG がなければ AMERICA です。マニュアルに書かれた設定はそのまま使います：AMERICA の書式と文字、JAPAN と GERMANY の小数点文字と桁区切り、GERMANY の通貨記号と週の最初の曜日、FRANCE の小数点文字。
  - 残りは `UPL004` の点で、拒否します：AMERICA 以外の地域の日付とタイムスタンプの書式、AMERICA の週の最初の曜日（`TO_CHAR(D, 'D')`）、CHINA と UNITED KINGDOM のすべての設定。`--unspecified UPL004=measured` は Oracle Database Free 23.26.4 の設定を使い、警告を出します。それ以外の地域では、これらが必要な変換をどのレベルでも拒否します。
  - `connect` がないときは、NLS のパラメーターか TIME_ZONE の ALTER SESSION の後も、設定がわからなくなるため、そのような変換を拒否します。ブロックの EXECUTE IMMEDIATE でそのような文や DBMS_SESSION の CALL を実行すると拒否します。
  - 拒否するもの：日付の言語が AMERICAN でないときの月と曜日の名前、AM、AD。言語に従ってテキストを比較する NLS_COMP と NLS_SORT。GREGORIAN 以外の暦。NLS_LENGTH_SEMANTICS = CHAR のときの CHAR と VARCHAR2。
  - データベースの DATE と TIMESTAMP の列は、時刻と世紀も含めてそのまま変数に入ります。VARCHAR2 にはセッションの書式で入ります。西暦 1 年より前の日付は拒否されます。
  - WITH TIME ZONE と WITH LOCAL TIME ZONE の列は、セッションの書式（NLS_TIMESTAMP_TZ_FORMAT、NLS_TIMESTAMP_FORMAT）のテキストで来ます。DATE か TIMESTAMP の変数に入れるとき、書式に世紀と紀元の付いた年（SYYYY。YYYY は西暦 44 年と紀元前 44 年で同じ）がないか、値のほかの部分が欠けていれば拒否します。既定の書式がそうです。TIMESTAMP の変数への RETURNING INTO も同じです。リストに単独で書いた SYSTIMESTAMP と CURRENT_TIMESTAMP は、世紀がわかるため受け付けますが、UNION、INTERSECT、MINUS、EXCEPT のある問合せでは受け付けません。問合せで完全な書式の TO_CHAR を使うか、`ALTER SESSION SET NLS_TIMESTAMP_TZ_FORMAT = 'SYYYY-MM-DD HH24:MI:SS.FF TZR'` を実行してください。
  - エラーのメッセージは、NLS_LANGUAGE にかかわらず英語です。
- 影響を受けるプログラム：`plsql = "interpreter"` を使い、次のどれかに頼っていたもの。「以前」は、この規則がない版の結果です。

  | プログラム | 以前 | 現在 | 対処 |
  | --- | --- | --- | --- |
  | プロシージャやファンクションを別のパラメーターで作成し直す | CREATE OR REPLACE がオーバーロードを追加した | 前のものを置き換える。前のパラメーターでの呼び出しは PLS-00306（SQLCODE -6550） | 名前を分けるか、パッケージに入れる |
  | コンパイルできない単位を作成する | CREATE は SQLCODE -6550 で終わった | SQLCODE は 0、SQLWARN5 は `W`。CALL は ORA-06575 | SQLWARN5 を調べる |
  | コミットしていない変更があるときに単位の CREATE か DROP を行う | 変更はコミットされなかった | コミットされ、その後の ROLLBACK では取り消せない | 変更の前に CREATE と DROP を行う |
  | NLS_LANG の地域が AMERICA 以外か、ALTER SESSION があり、書式なしで変換する | AMERICA の書式 | セッションの書式。`connect` がなく、書式を述べたマニュアルがないときは拒否（`UPL004`） | TO_CHAR と TO_DATE に書式を書くか、`measured` を使う |
  | `connect` がなく、NLS_LANG がないか地域が AMERICA で、書式要素 D を使う | 日曜日は 1 | 拒否（`UPL004`） | `measured` か `connect` を使う |
  | CREATE の最後の END に `;` がない | `;` を補った | コンパイルできない単位になる（SQLWARN5 は `W`） | `END;` と書く |
  | `connect` のスキーマにある名前で単位を作成する | インタープリターが自分の単位を持った | ORA-00955。同じ種類の OR REPLACE は拒否 | 別の名前にするか、`plsql = "database"` を使う |
  | NO_DATA_FOUND で終わるプロシージャを CALL する | SQLCODE -1403 で、変更は残った | 拒否（`UPL003`） | プロシージャの中で処理するか、`measured` を使う |
  | `connect` があり、タイム ゾーン付きの列を TIMESTAMP か DATE の変数に入れる | 世紀が誤ることがあった | セッションの書式に欠けた部分があれば拒否 | 問合せで TO_CHAR を使うか、SYYYY のある書式にする |
  | EXECUTE IMMEDIATE の USING IN OUT にホスト変数を書く。または別の EXECUTE IMMEDIATE のテキストの中で、そこにバインド変数を書く | 新しい値を得た。Oracle Database Free では古い値のまま | 拒否（`UPL005`） | USING にはブロックの変数を書き、その後で `:H := V;`。または `measured` で古い値、`unguaranteed` で新しい値 |

  - 次のプログラムは、`NLS_LANG = "JAPANESE_JAPAN.AL32UTF8"` と `--unspecified UPL004=measured` のとき、その下の行を表示します。このオプションがないと、最後のブロックで終わります。以前は `GREET     0`、`WRONG -6550`、`31-DEC-99` でした：

    ```cobol
               EXEC SQL CREATE OR REPLACE PROCEDURE GREET(A VARCHAR2) IS
                 BEGIN NULL; END; END-EXEC
               EXEC SQL CREATE OR REPLACE PROCEDURE GREET(A VARCHAR2,
                 B VARCHAR2) IS BEGIN NULL; END; END-EXEC
               EXEC SQL EXECUTE BEGIN GREET('Ann'); END; END-EXEC
               MOVE SQLCODE TO SHOWN
               DISPLAY "GREET" SHOWN
               EXEC SQL CREATE PROCEDURE WRONG IS
                 BEGIN NOWHERE; END; END-EXEC
               MOVE SQLCODE TO SHOWN
               DISPLAY "WRONG" SHOWN " " SQLWARN5
               EXEC SQL EXECUTE
                 BEGIN :TODAY := DATE '1999-12-31'; END;
               END-EXEC
               DISPLAY TODAY
    ```

    ```
    GREET -6550
    WRONG     0 W
    99-12-31
    ```

  - テスト：`the_example_of_units_and_formats_by_the_interpreter`（`apps/cobaltite-cli/tests/guide_sqlerrd.rs`）。
- パラメーターが PLS_INTEGER と NUMBER で異なるオーバーロードを、NULL を引数とする NVL や GREATEST など（`P(NVL(NULL, 5))`）で呼び出すと拒否します：
  `a call of the overloaded P with an argument whose type is not known before it runs, such as a CASE with results of different types, or a function whose numeric type was not measured`。値を必要な型の変数に入れて、その変数を渡してください。
- サブプログラムのパラメーターが `OUT CHAR` か `IN OUT CHAR`（または NCHAR）で、引数が CHAR でないときは、ブロックの実行前に拒否します。ストアド サブプログラムと CALL も同じです：
  `not supported yet in PL/SQL: an OUT or IN OUT parameter of CHAR or NCHAR whose argument is of another type, as no manual tells its length`（`UPL001`）。
  - `--unspecified UPL001=measured` は Oracle Database Free と同じく引数の長さを取り、警告を出します（[マニュアルが定めない動作](../../unspecified-behaviour.md#plsql-インタープリターの点)）。これはブロックの変数に使えます。ホスト変数は 8191 文字以上でバインドするため、空白で埋めた値がホスト変数より長くなり、[切り詰めます](sql.md#ブロックが返すテキスト)。`plsql = "database"` でも同じです。標識変数があるときは、そのバインドの長さが標識変数に入ることになるため、ブロックの実行後に拒否します。標識変数を外すか、必要な長さの CHAR 変数をホスト変数に代入してください。引数がテキストでないときはそれでも拒否します。
  - 該当するもの：VARCHAR2 の変数と、CHAR でないホスト変数、つまり `PICX=VARCHAR2` のときの `PIC X` と VARCHAR。
  - 該当しないもの：`PICX=CHARF`（既定）のときの `PIC X`、CHAR の変数、`IN CHAR` のパラメーター。
  - NAME が `PIC X(5)` のとき、次のブロックは `PICX=VARCHAR2` で拒否されます：

  ```cobol
  EXEC SQL EXECUTE
    DECLARE
      PROCEDURE GIVE(X OUT CHAR) IS BEGIN X := 'AB'; END;
    BEGIN
      GIVE(:NAME);
    END;
  END-EXEC
  ```

  - 対処：必要な長さの CHAR の変数を渡します。次のブロックはどちらの PICX でも動きます：

  ```cobol
  EXEC SQL EXECUTE
    DECLARE
      C CHAR(5);
      PROCEDURE GIVE(X OUT CHAR) IS BEGIN X := 'AB'; END;
    BEGIN
      GIVE(C);
      :NAME := C;
    END;
  END-EXEC
  ```

  - パラメーターを VARCHAR2 に変える、または `PICX=CHARF` でコンパイルする、という方法もあります。
  - 検索の記録：[evidence.md](../../evidence/plsql.md#plsql-char-parameters)。テスト：`a_char_out_parameter_of_another_type_in_the_guide`（cobaltite-interp）。
- DBMS_LOB はデータベースや回答なしでブロックの内部の LOB を扱います：CLOB、BLOB、NCLOB の変数、一時 LOB（CREATETEMPORARY と FREETEMPORARY）、CLOB や NCLOB へのテキストの代入、OPEN、CLOSE、ISOPEN、GETLENGTH、READ、WRITE、WRITEAPPEND、APPEND、ERASE、TRIM、SUBSTR、INSTR、COPY、COMPARE（[evidence.md](../../evidence/plsql.md#plsql-dbms-lob)）。ブロックのバインド変数が LOB のロケータなら拒否します。その LOB は入力記述かデータベースのものだからです。
- `||`、LENGTH、INSTR と SQL の文字関数は CLOB と NCLOB を受け付け、比較、IN、BETWEEN、LIKE、CASE のセレクタは CLOB を空白詰めでないテキストとして比べます。UPPER、LOWER、NLS_UPPER、NLS_LOWER、SUBSTR、REPLACE、TRIM、LTRIM、RTRIM、LPAD、RPAD、CONCAT、REGEXP_SUBSTR、REGEXP_REPLACE は CLOB を返します（NCLOB なら NCLOB）。TO_CHAR、INITCAP、NLS_INITCAP、TRANSLATE、SOUNDEX、COMPOSE、DECOMPOSE、NLSSORT、SUBSTRC、SUBSTR2、SUBSTR4 は先に CLOB を VARCHAR2 に変換し、32767 バイトを超えると ORA-06502 です。`||` の結果も LOB で、32767 バイトを超えることもできます。EXECUTE IMMEDIATE と OPEN FOR は CLOB を受け付け、EMPTY_CLOB()、TO_CLOB、TO_NCLOB、TO_BLOB は LOB を返します（[evidence.md](../../evidence/plsql.md#plsql-dbms-lob)）。
  - 文字のない結果は空の CLOB で、Oracle と同じく NULL ではありません：`REPLACE(C, 'banana', '') IS NULL` は FALSE です。
  - CLOB とテキスト、RAW、ROWID 以外の値との比較は、Oracle と同じく PLS-00306 です。IN、BETWEEN、CASE で CLOB と並べられるのはテキスト、CLOB、NCLOB だけで、ほかの型（RAW と ROWID も含む）は IN では PLS-00383、BETWEEN では PLS-00392、CASE では PLS-00615 です。LIKE は数値、日付、RAW、ROWID をそのテキストとして扱います。
  - CLOB の LENGTHB、INSTRB、SUBSTRB は AL32UTF8 と JA16SJIS で ORA-22998 です。
  - 未計測のものでは、ブロックは `not supported yet in PL/SQL: …` で終わります：CLOB または BOOLEAN とレコードまたはコレクションの IN、BETWEEN、CASE、レコードとコレクションの LIKE、U+FFFF を超える文字を切るか最初の文字より前から始まる SUBSTR、空の CLOB の、または 1 未満か 1000000 を超える文字数への LPAD と RPAD、日付との GREATEST と LEAST、解放済みの CLOB の REGEXP_COUNT 以外の REGEXP 関数、ほかのデータベース文字集合での LENGTHB、INSTRB、SUBSTRB（[evidence.md](../../evidence/plsql.md#plsql-dbms-lob)）。これらの場合は VARCHAR2 を使ってください：`V := C; IF V = 'abc' THEN …`。
  - BOOLEAN が IN や BETWEEN の最初の値、または CASE のセレクタで、相手が数値かテキストなら、Oracle は変換します（`TRUE IN (1)` は TRUE）。これは未実装で、ブロックは `not supported yet in PL/SQL: …` で終わります。BOOLEAN は TRUE か FALSE と比べてください。
- CLOB は数値に変換できません。`N` が NUMBER のとき、Oracle と同じく `N := C || '1'` は PLS-00382、`(C || '1') + 1` と `ABS(C || '1')` は PLS-00306 です。`C` が NULL でも同じです。VARCHAR2 を使ってください：`V := C || '1'; N := V;`。`||` に BLOB があると PLS-00306 です。
- タイムゾーン：TIMESTAMP WITH TIME ZONE と TIMESTAMP WITH LOCAL TIME ZONE の変数とオフセットの付いたリテラル、SESSIONTIMEZONE、DBTIMEZONE、SYSDATE、CURRENT_DATE、CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP、FROM_TZ、SYS_EXTRACT_UTC、TZ_OFFSET、AT TIME ZONE、AT LOCAL、および TIMEZONE_HOUR、TIMEZONE_MINUTE、TIMEZONE_REGION、TIMEZONE_ABBR の EXTRACT（[evidence.md](../../evidence/plsql.md#plsql-time-zones)）。ブロックか保存サブプログラムのテキストにタイムゾーンの語があるとき、インタプリタはデータベースからセッションとデータベースのタイムゾーンを読みます。データベースがなければどちらも `+00:00` です。SYSDATE と SYSTIMESTAMP はデータベースサーバーの時刻なので、`plsql = "interpreter"` でも `"database"` でもプログラムの結果は同じです。データベースがなければこのマシンの時計を `+00:00` で使います。オフセットが必要な場所ではタイムゾーンの地域名（Europe/Paris、US/Eastern）を拒否します。データベースのタイムゾーンファイルが必要だからです。
- まだしていないことと、マニュアルが書いていないことは `not supported yet` で拒否し、推測しません（[evidence.md](../../evidence/plsql.md#plsql-number-arithmetic)）。
- エラーのメッセージは `kind` のリリースの文面です。19 と 21 には `Help:` 行がなく、23 と 26 にはあります（[evidence.md](../../evidence/plsql.md#plsql-versions)）。
- テスト：`blocks_of_pl_sql_by_the_interpreter`（crates/cobaltite-interp/tests/sql）、apps/cobaltite-cli/tests/oracle/plsql（答えとインタープリターで、またデータベースで実行）。

ブロック内の静的 SQL（SELECT INTO、WITH 句付きのものも含む。INSERT、UPDATE、DELETE、MERGE、COMMIT、ROLLBACK、SAVEPOINT、LOCK TABLE、SET TRANSACTION）は、`connect` があればデータベースが実行します。なければ入力の記述の答えに渡し、答えのない文は拒否します。

- データベースがあるときは、Oracle と同じくブロックのコンパイル時にデータベースが各文を解析します：列でない PL/SQL の名前はバインド変数になり（LR 23、付録 B）、SQL のコンパイルのエラー（ORA-00904、ORA-00942、ORA-00932 や、構文エラーの ORA-00936、ORA-00907、ORA-00923、ORA-03047、ORA-03049 など）は Oracle の行、列、メッセージで返します。ORA-00979 と ORA-00937 は Oracle と同じく実行時に発生します。どのページにもないその他のコンパイルのエラーは拒否します（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- 答えを使うときは、ブロック内の文の文面（バインド変数はホスト変数の名前で書く）と `with` で答えを探します。問合せは `rows` を受け取り、INSERT、UPDATE、DELETE、MERGE には `row-count` が必要です。RETURNING INTO のある INSERT、UPDATE、DELETE は `rows`（返した値）と `row-count` を受け取ります。エラーは `sqlcode` と `message`（SQLERRM が返す）で書きます。文中の PL/SQL の変数はそのバインド変数で、`with` で名前により照合します（同じ名前の表の列は答えのテキストに書きます）：
  ```toml
  [[sql]]
  statement = "SELECT S INTO :NAME FROM T WHERE K = :N"
  with = { N = 2 }
  rows = [["two"]]
  ```

- `columns` 付きの答え（下記の `DESCRIBE OUTPUT` と同じ）は、データベースがないときの SQL の問合せの列も示します：表（`SELECT * FROM T`）、明示カーソル、カーソル FOR ループの暗黙レコードの `%ROWTYPE` はそこからフィールドを得ます。そのような答えがないと `%ROWTYPE` は理由付きで拒否します。
- SELECT INTO は行がなければ NO_DATA_FOUND を、二行以上なら TOO_MANY_ROWS を発生させます。SQL%ROWCOUNT、SQL%FOUND、SQL%NOTFOUND、SQL%ISOPEN は Oracle と同じです。列とターゲットの数が違うときは、ターゲットの後ろのトークン（FROM、WHERE、またはセミコロン）の位置に ORA-00947 か ORA-00913 が出ます。
- 行のない SELECT INTO（NO_DATA_FOUND）の後、その変数は前の値のままです。Example 12-3（LR 23、12-8）は、そのような値を例外ハンドラーで表示し、結果も示しています。ホスト変数と EXECUTE IMMEDIATE の INTO も前の値のままです。これは Oracle Database Free 23.26.4 で測った結果です。前の値が残るのは、行のない SELECT INTO だけです。
- TOO_MANY_ROWS、ORA-06502、添字が発生させた NO_DATA_FOUND（連想配列にない要素）など、ほかの例外を発生させた SELECT や FETCH の後と、RETURNING INTO のある INSERT、UPDATE、DELETE、MERGE が一行も処理しなかった後は、INTO の変数の値は決まっていません（LR 23、7-2）。これは点 `UPL002` です：
  - ブロックは、そのような変数を読むところで終わります。先に値が入るか、読まれなければ影響はありません。OUT パラメーターはそのまま渡します。
  - ブロックがそのまま残したホスト変数の値は不明です。`run` とコンパイルしたプログラムは、それを参照するところで終わります。
  - `--unspecified UPL002=measured` は Oracle Database Free 23.26.4 が残す値を取り、警告を出します。二行以上なら最初の行ですが、ホスト変数は前の値のままです。RETURNING INTO で行がなければ前の値です。
  - 影響を受けるのは、例外ハンドラーがホスト変数に値を入れず、その後でプログラムがそれを参照する場合です。次のプログラムは二つ目の `DISPLAY` で、下のメッセージを出して終わります。この検査のない版は、マニュアルが保証しない値で続行します：

    ```cobol
               EXEC SQL EXECUTE
                 BEGIN
                   SELECT NAME INTO :CUST-NAME FROM CUST WHERE CITY = :CITY;
                 EXCEPTION
                   WHEN TOO_MANY_ROWS THEN :HOW-MANY := 2;
                 END;
               END-EXEC
               DISPLAY "FOUND " HOW-MANY
               DISPLAY CUST-NAME
    ```

    ```
    CUST-NAME is used, but what is in it is not known, as it comes from what the block of PL/SQL left in :CUST-NAME, as a variable of INTO has no defined value after a SELECT or FETCH which raised an exception
    ```

    ブロックが一行を見つけたときだけ変数を参照するか、`:CUST-NAME := ' ';` のように例外ハンドラーで値を入れてください。プログラムを変えない場合、`measured` は Oracle Database Free と同じように続行します。
  - `SELECT INTO`、`FETCH`、`EXECUTE IMMEDIATE ... INTO` のターゲットの添字が NO_DATA_FOUND を発生させ、例外ハンドラーがそのターゲットを読むプログラムも影響を受けます。次の例では、問合せには一行ありますが、`PLACES(9)` がありません。ブロックは例外ハンドラーで終わります。この検査のない版は続行し、`none` を表示します：

    ```cobol
               EXEC SQL EXECUTE
                 DECLARE
                   TYPE T_PLACES IS TABLE OF PLS_INTEGER
                     INDEX BY PLS_INTEGER;
                   TYPE T_NAMES IS TABLE OF VARCHAR2(5)
                     INDEX BY PLS_INTEGER;
                   PLACES T_PLACES;
                   NAMES T_NAMES;
                 BEGIN
                   NAMES(1) := 'none';
                   SELECT NAME INTO NAMES(PLACES(9)) FROM CUST
                     WHERE CITY = :CITY;
                 EXCEPTION
                   WHEN NO_DATA_FOUND THEN :CUST-NAME := NAMES(1);
                 END;
               END-EXEC
               DISPLAY CUST-NAME
    ```

    ```
    the block reads NAMES, but a variable of INTO has no defined value after a SELECT or FETCH which raised an exception
    ```

    文の前に添字を調べるか（`IF PLACES.EXISTS(9) THEN`）、例外ハンドラーでターゲットを読まずに値を入れてください（`:CUST-NAME := 'none';`）。`measured` では `none` を表示します。
  - テスト：`single_handler_for_multiple_exceptions_12_8`、`variables_of_into_undefined_7_2`（`crates/cobaltite-plsql/tests/sessions.rs`）、`variables_of_into_undefined_7_2_upl002`（`crates/cobaltite-interp/tests/sql/cases.rs`）、`host_variables_of_a_block_not_known_in_a_compiled_program_7_2_upl002`（`apps/cobaltite-cli/tests/compile.rs`）、`the_example_of_a_variable_of_into_7_2`（`apps/cobaltite-cli/tests/guide_sqlerrd.rs`）。
- WITH 句付きの SELECT INTO は問合せで、WITH 句の中の PL/SQL の変数もほかの場所と同じくバインド変数です。LOCK TABLE と SET TRANSACTION は行を変えません：SQL%ROWCOUNT は 0、SQL%FOUND は FALSE で、答えを使うときも `row-count` は要りません。ブロックのコンパイル時にデータベースがこの二つの文を解析し、SET TRANSACTION がトランザクションの最初の文でなければデータベースは ORA-01453 を返します（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- BULK COLLECT INTO コレクション（LR 23 第 13 章「BULK COLLECT Clause」）：問合せのすべての行が各コレクションの要素を置き換えます（連想配列は持っていた添字を失い、null のネストした表や varray は初期化されます）。行がないときは例外を発生させず、コレクションは空で not found になります。SQL%ROWCOUNT は行数です。列は代入と同じように要素の型に変換されます（数値は VARCHAR2 へ、数のテキストは NUMBER へ）。ホスト表 `:T` を丸ごと使うときも、ほかのコレクションと同じく対象になります。VARCHAR2 で索引付けした連想配列はターゲットの位置に PLS-00657、続けて ORA-03056 と Statement ignored を返します。コレクションでない対象は PLS-00497 で、ORA-03056 が付きます（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- INSERT、UPDATE、DELETE の RETURNING ... INTO（LR 23 第 14 章「RETURNING INTO Clause」）：値は代入と同じように変換されて変数、レコード、ホスト変数に入ります。行がないときは SQL%ROWCOUNT は 0 で、ターゲットの値は未定義です（上の `UPL002`）。二行以上は TOO_MANY_ROWS（ORA-01422、「DML Returning: Too many rows」付き）です：最初の行がターゲットに入り、文の変更は失敗した PL/SQL の文と同じく取り消され、SQL%ROWCOUNT は UPDATE と DELETE で 2（三行でも同じ）、MERGE で 0 です（動的 MERGE。RETURNING INTO のある静的 MERGE は拒否します）。データベースは `RETURNING expr INTO :placeholders` を受け取り、値を返します。宣言されていないターゲットはターゲットの位置に PLS-00201、定数は PLS-00403 で、どちらも ORA-03057 が付きます。RETURNING の式よりターゲットが少ないか多いときは、文の後ろのセミコロンの位置に ORA-00947 か ORA-00913 が付き、レコードのフィールド数も同じです。レコードがほかのターゲットと一緒にあると（BULK COLLECT INTO のレコードのコレクションも同じ）、DML 文の位置に PLS-00494、最初のターゲットの位置に ORA-03057 で、値の数より先に調べます。レコードの前に誤ったターゲットがあるとそのエラーだけです。数値、テキスト、日付以外の型のターゲットは拒否します（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- RETURNING ... BULK COLLECT INTO コレクション（LR 23 第 13 章「BULK COLLECT Clause」、第 14 章「RETURNING INTO Clause」）。静的 DML、FORALL、`EXECUTE IMMEDIATE ... RETURNING BULK COLLECT INTO` で使えます。規則：
  - 各コレクションはすべての行の値を要素の型に変換して受け取り、全体が置き換わります。二行以上はエラーではなく、行がないときはコレクションが空で SQL%ROWCOUNT は 0 です。
  - FORALL ではすべての反復の行がまとめて入り、ある反復が失敗してもそれより前の反復の行は入ります。
  - 要素の型：数値、テキスト、DATE、RAW、BOOLEAN。
  - VARRAY の LIMIT より多い行は ORA-22165 です。VARRAY は入る要素を保ち、文（FORALL ではその反復）は取り消され、SQL%ROWCOUNT にはその行も入ります。
  - コンパイル時：スカラーかレコードのターゲットは PLS-00497、VARCHAR2 をキーとする連想配列は PLS-00657、宣言されていないターゲットは PLS-00201、定数は PLS-00308 と PLS-00403 です。静的 DML ではどれにも ORA-03057 が付きます。
  - ターゲットが少なすぎるか多すぎるときは、セミコロンの位置に ORA-00947 か ORA-00913 です。
  - 詳しくは [evidence.md](../../evidence/plsql.md#plsql-static-sql)。
- FORALL（LR 23 第 13 章「FORALL Statement」）：INSERT、UPDATE、DELETE、MERGE が各添字について実行されます。反復変数は DML 文の中でコレクションの添字 `a(i)` としてだけ使え、配列としてバインドされます（ほかの場所ではその位置に PLS-00430、文の位置に PLS-00435。まったくないときは PLS-00435 だけ）。範囲は `low .. high`、コレクションの `INDICES OF` [BETWEEN]、PLS_INTEGER のコレクションの `VALUES OF` です。SQL%ROWCOUNT はすべての反復の行数です。エラーが起きると止まり、それまでの反復の行は残り、後の反復は実行されません。SQL%BULK_ROWCOUNT(i) は最後の FORALL の添字 i の反復の行数です（その範囲外は ORA-06532、FORALL の前は ORA-06531）。
  - `SAVE EXCEPTIONS` は各反復のエラーを保存して続けます。エラーが一つでもあると、反復の後で ORA-24381 "error(s) in array DML" を発生させます。SQL%BULK_EXCEPTIONS.COUNT はその数、SQL%BULK_EXCEPTIONS(i).ERROR_INDEX は 1 から数えた反復の番号（INDICES OF でも同じ）、`.ERROR_CODE` は正の ORA エラーコードです。NULL の添字は ORA-06502、1 から COUNT の外の添字は ORA-06532、FORALL より前はどちらも ORA-06531 です。
  - 下界が上界より大きい範囲は何もしません：SQL%ROWCOUNT、SQL%BULK_ROWCOUNT、SQL%BULK_EXCEPTIONS はそのままです。空のコレクションの `VALUES OF` は反復せず、SQL%ROWCOUNT は 0、SQL%FOUND は FALSE、SQL%BULK_ROWCOUNT と SQL%BULK_EXCEPTIONS は空です。
  - INDICES OF と VALUES OF（LR 23 第 14 章「FORALL Statement」、14-106 と 14-107）：各エラーの後にはキーワード INDICES または VALUES の位置に `PL/SQL: Statement ignored` が付き、DML 文は検査されません。宣言されていない名前はその位置で PLS-00201、コレクションでない変数や VARCHAR2 で索引付けした連想配列はその位置で PLS-00668 です。VALUES OF はどの要素の VARRAY も受けず（その型の VARRAY の位置で PLS-00707）、要素が PLS_INTEGER、BINARY_INTEGER またはその副型でないコレクションも受けません（その型の TABLE の位置で PLS-00667）。
  - コレクションにない要素（キーがない、削除された要素、末尾を超える、VARRAY の添字 0、初期化されていないコレクション）は、コレクションの種類を問わず、その反復の位置で ORA-22160 "element at index [i] does not exist" です：SQL%ROWCOUNT はそれまでの反復の行数です。`VALUES OF` の NULL の値も同じくその反復の位置で ORA-22160 "element at index [null] does not exist" です。`SAVE EXCEPTIONS` はどちらもほかのエラーと同じく保存します。
  - FORALL の中のスカラーまたはレコードへの RETURNING INTO：最初の反復は一行を返せますが、後の反復は返せません。後の反復が行を返すと（最初の反復に行がなくても）TOO_MANY_ROWS で、その変更は取り消され、ターゲットは最初の反復が入れた値のままです。このとき SQL%ROWCOUNT は UPDATE と DELETE で 1、INSERT と MERGE で 0 加わります。SAVE EXCEPTIONS 付きでは、そのような反復はそれぞれコード 1422 で保存されます。
  - FORALL を止めたエラーの後、その反復と後の反復の SQL%BULK_ROWCOUNT は 0 です（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- UPDATE と DELETE の WHERE CURRENT OF（LR 23 第 14 章「UPDATE Statement Extensions」「DELETE Statement Extension」、第 7 章 7-53「SELECT FOR UPDATE and FOR UPDATE Cursors」）：カーソルは FOR UPDATE で宣言した明示カーソルでなければならず、文は最後の FETCH が取った行を変更します。もう一度 FETCH しなくても、COMMIT や ROLLBACK の後でも同じ行です。FETCH の前、または行を取らなかった FETCH の後は ORA-01410、開いていないか閉じたカーソルは ORA-01001 です。FOR UPDATE のないカーソルは PLS-00404、宣言されていないものは PLS-00201、カーソル変数は PLS-00413 で、どれも名前の位置に ORA-03058 と SQL Statement ignored が付きます。データベースがあるときはカーソル問合せが ROWID をもう一列選び、文は `ROWID = :placeholder` になり、答えを使うときはカーソル問合せがその列を返し、UPDATE や DELETE の答えは書かれたとおりの文です。保存サブプログラムも同じ経路です（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- 静的 SQL は DATE、TIMESTAMP、RAW、ROWID、BOOLEAN の変数と列を受け付けます（LR 23 第 4 章）：SELECT INTO、BULK COLLECT、RETURNING INTO はそれらをその型の変数に入れ（データベースの DATE と TIMESTAMP はそのまま、RAW は十六進の文字で 2n を超えると ORA-06502 "raw variable length too long"、ROWID はその文字、BOOLEAN）、RAW、DATE、BOOLEAN の変数は SQL の中でその型としてバインドされます。答えを使うときは値のテキストが同じように入り、保存サブプログラムも同じです（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- ブロックのテキストのバインド変数は 8191 文字（32764 バイト）を持ちます：その `LENGTH(:1)` は 8191、SELECT INTO で列や ROWID を書き込み、`WHERE ROWID = :1` は ORA-01410、`WHERE DUMMY = :1` は ORA-01722、空白で 8191 文字にした日付のテキストを DATE 変数に入れるとその日付と等しくなります（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- NCHAR と NVARCHAR2 の変数（国家文字セット AL16UTF16、長さは文字数）と、式の中の SOUNDEX、COMPOSE、DECOMPOSE、NCHR、CAST（SQL Language Reference 23 第 7 章、表 7-1、61 ページ）。CAST は `CAST(expr AS type)` で、PL/SQL では型に長さ、精度、スケールを書けません。INTEGER、SMALLINT、DECIMAL、NUMERIC への数の CAST は整数に丸めます。既定の PLSQL_OPTIMIZE_LEVEL である 2 の Oracle と同じく（0 と 1 では Oracle は丸めます）、テキストの CAST だけを、または `+ 0` のように値を変えないリテラルと一緒に、数値のホスト変数に直接入れるとき、関数の値やコンストラクターの引数にするときは丸めません。`:HV := CAST('12.5' AS INTEGER)` は 12.5 になります。13 にするには、ブロックに `N NUMBER` を宣言し、`N := CAST('12.5' AS INTEGER); :HV := N;` と書いてください。ループの中や GOTO のあるブロックにあるとき、または同じテキストになり得るこの CAST がほかにもあるときは、ブロックは終わります（`…: Oracle computes it once …`）。Oracle は最初のものに 12.5、残りに 13 を返すためです。Oracle が一部の場合だけ丸める場所（パラメーターや外側のサブプログラムの変数に入れるとき、OTHERS に使うとき、`+`、`-`、`*`、`/` のもう一方のオペランドがリテラルでないとき、NVL、NVL2、TO_NUMBER の中）では、ブロックが終了します：`not supported yet in PL/SQL: a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC with digits after the point, or more than 38 before it, which goes straight into a NUMBER …: Oracle does not always round it there. Put it into a variable of the block first`。N が NULL でなく、T が長すぎるか、数でないか、プログラムの関数である `RETURN NVL(N, CAST(T AS INTEGER))` でも、ブロックが終了します。パラメーターや外側のサブプログラムの変数に入れるとき、NVL を NVL2 か TO_NUMBER の中で使うとき、コンストラクターで演算子と一緒に、または NVL の中で使うときも同じです：`not supported yet in PL/SQL: a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC in the second argument of NVL whose first is not NULL … with some settings Oracle converts it although it is not needed. Put it into a variable of the block first`。受け付ける変換、結果の文字セット、エラーは [evidence.md](../../evidence/plsql.md#plsql-national-functions) にあります。
- NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT（BINARY と BINARY_CI）、NLS_CHARSET_NAME、NLS_CHARSET_ID、NLS_CHARSET_DECL_LEN、日時と間隔の EXTRACT（SQL Language Reference 23 第 7 章）。Oracle にない NLS_SORT は ORA-06502、NLSSORT の言語のソートは拒否します（[evidence.md](../../evidence/plsql.md#plsql-nls-functions)）。
- 関数の ASCII 以外の文字：UPPER、LOWER、INITCAP は Oracle の大小の表を使います（コードポイントごと、AL32UTF8 と AL16UTF16 別。データベースの文字セットは文字が長くなる変換を行いません）。ASCII はバイト数か UTF-16 単位の数、127 を超える CHR はその数のバイトを AL32UTF8 で並べたもの（文字の途中で終わるときは ORA-29275）、文字の途中で切れる SUBSTRB はそのバイトに空白を入れ（NCHAR や NVARCHAR2 では 2 バイトの単位を丸ごと取り）、NEXT_DAY は曜日を LOWER の大小で読み、ASCII 以外の文字を含む日付の ROUND・TRUNC の書式は ORA-01821 です（[evidence.md](../../evidence/plsql.md#plsql-other-characters)）。
- ASCII 以外の文字が数えられる LPAD と RPAD（テキストの中、または使われる埋め文字の中）は、どの文字セットでも、NCHAR と NVARCHAR2 でも拒否し、メッセージはテキストと埋め文字のどちらかを示します。n は結果を端末に表示したときの長さで、一部のマルチバイト文字セットでは文字数と異なり（SQL Language Reference 19c、23ai、26ai の第 7 章 LPAD、RPAD）、文字の表示長はどのマニュアルにもありません。
  - ASCII の文字は制御文字も 1 桁ずつで、Oracle Database Free 23.26.4 の AL32UTF8 と JA16SJIS での結果と同じです。
  - Oracle は 日 と ア をどちらの文字セットでも 2 桁、Α と Ж を文字セットにより 1 桁か 2 桁とし、切られた全角文字は空白になります（`RPAD('日本', 3, '*')` は `日 `）。表は [evidence.md](../../evidence/plsql.md#plsql-other-characters) にあります。
- データベース文字セット：PL/SQL は CHAR と VARCHAR2 の値をこの文字セットで持ちます（PL/SQL Language Reference 23、3-1）。そのためインタプリタはそのバイト数を `connect` のデータベースの文字セットで、`connect` がなければ AL32UTF8 で数えます。対応するのは AL32UTF8、UTF8、US7ASCII、JA16SJIS、JA16EUC とその TILDE 形式で、日本語の文字セットは Oracle Database Free の対応表を使います。ほかの文字セットのデータベースはブロックの実行前に拒否します。
  - その文字セットで数えるもの：`CHAR(n)` と `VARCHAR2(n)` の大きさと CHAR の空白埋め、どれも最大 32,767 バイトであること（`CHAR(n CHAR)` と `VARCHAR2(n CHAR)` も。大きさは文字数で、CHAR は n 文字まで空白で埋めます。4-22 から 4-24、JA16SJIS を挙げる "Declaring Variables for Multibyte Characters"）、LENGTHB、文字単位の SUBSTRB、ASCII、NLSSORT、UTL_RAW.CAST_TO_RAW、比較の順序、連想配列のキーの順序と大きさ、DBMS_OUTPUT のバッファ、NLS_CHARSET_ID('CHAR_CS')。
  - AL32UTF8 以外の文字セットでは拒否するもの（AL32UTF8 でしか実測していないため）：ASCII 以外の文字の INSTRB、COMPOSE、DECOMPOSE、INITCAP、NLS_INITCAP、大文字小文字のある文字の UPPER、LOWER、NLS_UPPER、NLS_LOWER と BINARY_CI の NLSSORT、127 を超える CHR、文字を切る SUBSTRB、ASCII 以外のバイトの UTL_RAW.CAST_TO_VARCHAR2、ASCII 以外の文字をテキストへ読む DBMS_LOB.READ。
  - その文字セットがそのままでは持たない文字（JA16SJIS の é と ¥。Oracle ではそこで別の文字になります）は拒否します。ブロックとブロックに渡す値では実行前に、バイト数を数えるところでも拒否します。
  - 空白で埋めると 32,767 バイトを超える `CHAR(n CHAR)` は拒否します。そのとき Oracle がどうするかを書いたマニュアルはありません。
  - テキストのバインド変数は、データベースの経路が PL/SQL に与えるバイト数を持ちます。OCI のガイドはこれを決めていないため（OCI Programmer's Guide 19c、GUID-2A4C92CD）、AL32UTF8 と JA16SJIS のデータベースで NLS_LANG を各文字セットにして Oracle Database Free で実測しました：クライアントはその文字セットの 8191 文字をバインドします（AL32UTF8 で 32764 バイト、JA16SJIS で 16382、US7ASCII で 8191）。NLS_LANG がデータベース文字セットと同じなら PL/SQL はそのバイト数、違えば AL32UTF8 ではその 3 倍、JA16SJIS では 2 倍で、最大 32767 です。それより長い値は ORA-06502 です。
    - 値または宣言の長さがそれより長ければ、データベースを使うとき（下記）と同じようにバインドも大きくなります。ブロック、CALL、ホスト表の要素に当てはまります。
    - PICX=VARCHAR2 の `PIC X(32767)` は 32767 バイトをすべて受け取ります。`plsql = "database"` でも、ホスト表の要素でも同じです。バインドの大きさはバイトで数えます（Developer's Guide 26、4.1.2.20）。ブロックが AL32UTF8 で 32765 バイト以上、JA16SJIS、UTF8、JA16EUC で 32767 バイトを与えるプログラムは、その値と SQLCODE 0 を受け取ります。以前は ORA-06502（SQLCODE -6502）でした。このエラーを調べるプログラムでなければ、変更は不要です。
    - `EXECUTE IMMEDIATE` が実行するブロックでは、`USING OUT` か `IN OUT` のテキストはその変数の長さ、パラメータはその実引数の長さを持ちます。OUT だけの CHAR と NCHAR は 2000 バイトと 1000 文字です。Oracle Database Free 23.26.4 での実測によります。
    - 32767 バイトを超えて送る値は Oracle では LONG で、インタプリタにはこの型がありません。そのようなホスト変数を使うブロックや CALL は、実行前に `not supported yet in PL/SQL: the value of the text bind variable 1 of a block of PL/SQL or CALL has 40000 bytes` で拒否します。対象は、32768 バイト以上のテキストと RAW です。そのようなプログラムのブロックはデータベースに実行させてください：

      ```toml
      [database]
      kind = "oracle:23"
      connect = "//localhost:1521/FREEPDB1"
      plsql = "database"
      ```

    - 次の三つも、ブロックが値を読むだけの場合を含めて、実行前に拒否します：
      - 最大のバインドより長いホスト表の要素（たとえば 40000 バイト）。`plsql = "database"` でも拒否します。表の要素を短くするか、表でないホスト変数でテキストを渡してください。
      - 32767 バイトを超える CHARF のホスト変数。`plsql = "database"` では実行できます。
      - NLS_LANG では 32767 バイト以下でも、データベース文字セットではそれを超えるテキスト。たとえば JA16SJIS の半角カタカナ 10923 文字は、AL32UTF8 で 32769 バイトです。`plsql = "database"` では ORA-01460 になります。

    - NLS_LANG がデータベース文字セットでないとき、Oracle はクライアントのバインドより長い値をエラーなしに切ります。インタプリタも同じように切り、点 `USQ056` が既定ではブロックの後で拒否します（[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。
    - ほかの文字セットのデータベースでは、テキストのバインド変数やホスト表の要素に値を与えうるブロックを実行前に拒否します。
    - データベースを使うとき（`plsql = "database"` と SQL 文）、テキストのバインドはその値に合わせた大きさにします。OCI のガイドはバインドの大きさをプログラムに任せているからです。そのため 8191 文字より長いホスト変数の値もデータベースに送り、残るのは Oracle 自身の制限だけです：
      - そのバイト数が NLS_LANG の 8191 文字に収まるなら 8191 文字：上のバインドで、その大きさと切り方は実測済みです。
      - そうでなければ、ブロックか CALL では 32767 バイトで、ブロックはこれを VARCHAR2 として受け取ります。SQL 文では 32767 バイトに収まる最大の文字数です（US7ASCII で 32767、JA16SJIS で 16383、UTF8 で 10922）。
      - それも超えればそのバイト数に必要な文字数で、データベースは LONG として受け取ります：ブロックは受け取り、SQL は LONG か CLOB の列に入れる場合を除き ORA-01461 で拒否します。
      - PIC N の値も同じで、UTF-8 で数えます：最大 4 バイトの 8191 文字、超えれば LONG です。
      - ブロック、SQL 文、OPEN、RETURNING、INSERT・UPDATE・DELETE のホスト表に当てはまり、ホスト表の行はいちばん長い値の大きさになります。ODPI-C の DPI-1019 には達しません。
      - ブロックの VARCHAR2 のホスト表（6-10 から 6-13）の要素は、いちばん長い要素と宣言の長さに合わせた大きさにします（`an_element_of_a_host_table_sized_to_it_t0569`）：
        - 収まるなら NLS_LANG の 8000 文字（EXEC SQL VAR CHARZ のように CHAR として送る表は 2000 文字）、そうでなければ 32767 バイトで、これは PL/SQL の VARCHAR2 の上限です（PL/SQL Language Reference 19、"VARCHAR2 Data Type"）。
        - 32767 バイトを超える要素は、CHARF も含めて、run でも Java でもブロックの前に拒否します。ODPI-C には表のための動的なバッファがないからです。
        - Java は、ちょうど 32767 バイトの要素も未対応として拒否します。JDBC ドライバが送受信できるのは 32766 バイトまでだからです。入る要素はブロックの前に、ブロックが与えた要素はブロックの後に拒否し、ブロックがその最後の COMMIT より後に行った変更は取り消します。NLS_LANG もデータベースも JA16SJIS のときは、要素を 16 進文字で送るので、この制限はありません。
      - Java も同じですが、JDBC が run と同じように送れない値は除きます：ブロックか CALL の 32767 バイトを超えるテキスト（Java はブロックのローカルの VARCHAR2 に入れます）と、UTF-8 で 32764 バイトを超える PIC N（JDBC は NCLOB として送ります）は、何も送る前に Java では未対応として拒否します。既定のレベルでも `unguaranteed` でも同じです。
      - run の結果は、前に別のバインドの長さで実行した同じ文のテキストのカーソルを Oracle が共有するかどうかに左右されません。Oracle Database Free 23.26.4 での実測：動的 SQL を一度 PREPARE し、長さを昇順、降順、毎回新しいテキストで実行しました。CHAR（PICX=CHARF）、VARCHAR2（PICX=VARCHAR2）、PIC N、静的 SQL の VARCHAR で、NLS_LANG は US7ASCII、AL32UTF8、JA16SJIS、長さは 2000、4000、8191、16383、32767 バイトの前後です。NLS_LANG が US7ASCII のとき、静的なブロック（8191 から 32767 バイト）と INSERT（9000 から 40000 バイト。CLOB への挿入、ホスト表、RETURNING 付きも含む）でも同じです。Java の結果は run と同じです。
      - 16383 文字を超える（AL16UTF16 で 32767 バイトを超える）PIC N は、その文を送る前に Java では未対応として拒否します。既定のレベルでも `unguaranteed` でも同じです。run はそれを NVARCHAR2 として送り、Oracle が拒否します（ORA-01460、ORA-01461）。JDBC ドライバは LONG として送ります：LONG 列への INSERT は、新しいカーソルでは 1 行になり、短い値と共有したカーソルでは ORA-01401 でした。
      - ブロックの標準のバインドより多いバイトの CHARF には、Java は PL/SQL がそれに持つバイト数（最大 32767）を与えます。run はそれをそのバイト数の CHAR としてバインドするためです。
      - Java は次の値も、文を送る前に Java では未対応として拒否します：
        - ブロックか CALL の 32767 バイトを超える CHARF。run は LONG として送ります：PL/SQL はその LENGTH を返し、LENGTHB は ORA-22998 です。
        - run が 32767 バイト以下でバインドし、データベースの文字集合では 32767 バイトを超えるテキスト。例：AL32UTF8 のデータベースでの JA16SJIS の半角カタカナ 10923 文字。Oracle は run ではこれを拒否しますが（ORA-01460、ORA-01461）、JDBC ドライバからは LONG 列や CLOB 列に受け付けます。
      - JA16SJIS のデータベースでは、ブロックの 16383 文字を超えるテキストに orai18n.jar が必要で、ないと JDBC ドライバが ORA-17056 で失敗します。あれば Java の結果は run と同じです。
      - ブロックか CALL では、PICX=VARCHAR2 の `PIC X` の宣言の長さが値より長いとき、宣言の長さでバインドします（最大 32767 バイト）。Oracle は出力ホスト変数に宣言の長さまでの値を与え（Programmer's Guide 10.2、VARCHAR2、4-7 と 4-8）、入力では末尾の空白を送らないためです（4-23）。
        - EXEC SQL VAR で長さフィールドのないテキスト（VARCHAR2、STRING）にした `PIC X` も、PICX にかかわらず同じです。
        - VARCHAR は長さフィールドにある長さでバインドします。プログラムはブロックの前にそれを宣言の長さにしなければなりません（6-1、6-2、6-8）。
        - CALL ... INTO がホスト変数に与えるのは最大 4000 バイトです（VARCHAR でも）。関数がそれより長い値を返すと、バインドの大きさにかかわらず ORA-06502 です（Oracle Database Free 23.26.4、MAX_STRING_SIZE=STANDARD で実測）。MAX_STRING_SIZE=EXTENDED では実測していません。
      - VARCHAR の長さフィールドが宣言の長さでないときの現在の動作：
        - それより短く、ブロックか CALL（INTO を含む）の与える値が長さフィールドより長い場合：点 USQ096 で、既定では拒否し、`unguaranteed` では値の全部を受け取ります（[規定されていない動作](../../unspecified-behaviour.md)）。
        - それより短く、値が上のバインド（少なくとも 8191 文字）よりも長い場合：NLS_LANG がデータベースと異なる文字セットならまず USQ056（`a_text_bind_cut_usq056_with_the_database_t0506`）、同じなら ORA-06502 です（`a_text_bind_of_32764_bytes_in_the_same_set_in_java_t0534`）。
        - 負か、宣言の長さより大きい場合：ブロックや CALL の前に拒否し、何も実行しません。ポリシーの点ではありません（`a_length_field_out_of_range_before_a_block_t0571`、tests/oracle.rs。`a_length_field_out_of_range_before_a_block_6_1`、cobaltite-interp と Java）。
      - ブロックか CALL では、さらに：
        - PIC N は今も値でバインドし、PL/SQL インタプリタは今も 8191 文字です。
        - テスト：`a_text_bind_of_a_block_has_the_declared_length_t0571`（tests/oracle.rs、run と Java）と `a_text_bind_of_a_block_has_the_declared_length_4_8`（cobaltite-description）。
      - SQL でバインドを含む式がどこまで長くなれるかは、値ではなくバインドの大きさで決まります（Oracle Database Free 23.26.4、MAX_STRING_SIZE=STANDARD で実測）。データベース文字セットで 4000 バイトを超えるバインドなら、`:1 || x` は最大 32767 バイトになります。それより小さいと、`||` は 4000 バイトを超えると ORA-01489 になり、RPAD は結果をエラーなしに 4000 バイトに切ります。
        - run はテキストと PIC N を（NULL も）4000 バイトを超えるバインドにし、CHARF をホスト変数の大きさの CHAR にします。n バイトは NLS_LANG のいちばん広い文字 n 個として数え、NLS_LANG がデータベース文字セットと違えば、AL32UTF8 のデータベースではさらに 3 倍、JA16SJIS では 2 倍です。
        - Java は問い合わせ、INSERT、ホスト表、RETURNING で、また ANSI 記述子や SQLDA の項目（NULL も）で、同じ大きさにバインドします。
        - PL/SQL ブロックの中の SQL 文では、Java はテキストをブロックの変数に入れ、PL/SQL はその変数を値の大きさでバインドします。文に `||` や、RPAD、REPLACE などの関数があるとき、Java は 32764 バイトのバインドの空のテキストとともに NVL に入れ、文が同じ上限を持つようにします。
        - ブロックの中の動的な文も、`EXECUTE IMMEDIATE` や `OPEN` の `USING` でバインドの大きさを受け取ります。Java はそこではホスト変数そのものをバインドします。
        - CHARF はどちらでも CHAR のままで、CHAR とは空白を補って比較されます（SQL Language Reference 23、"Blank-Padded and Nonpadded Comparison Semantics"）。NVL は VARCHAR2 を返すため、Java が NVL に入れるのは長いテキストの演算対象であるときだけで、それ自体が比較されるときは入れません。
        - NLS_LANG とデータベースがどちらも AL32UTF8 のとき、ブロックの外の SQL でも、正しい UTF-8 でない 1001 から 2000 バイトの CHARF（Java は CHAR への CAST に入れて送ります）を同じようにします。
        - Java ではまだで、何も実行する前に拒否する点：ブロックの外では、そのような CHARF が、長いテキストを作る式の中の別の関数や CASE の中にあるとき、または下の一覧にない形にあるとき。ブロックでは、`GROUP BY`（または `DISTINCT` のある `ORDER BY`）のテキストが、長いテキストを作る文のほかの場所にもあるとき。また、長いテキストを作りうる動的な文の `USING` のテキストに、ブロックが値を与えうるとき。
        - Java がブロックの前に拒否するもの：`PICX=CHARF` で、run が 4000 バイトを超えるバインドにするホスト変数が、`||` や RPAD、UPPER などの関数を持つブロックの中の SQL 文にあり、その形が下の一覧にないとき。そこで Java が run と同じ結果になるとは分かっていません。
          - 影響を受けるプログラム：4000 バイトを超える `PIC X`。NLS_LANG がデータベースと違う文字セットなら、run の数え方（上記）で 4000 バイトを超えるものも含みます。例えば US7ASCII と AL32UTF8 のデータベースでは 1334 バイトからです。それより短いものは影響を受けません。
          - メッセージ："not supported in Java yet: the CHARF of the bind variable 1, which run binds as one of more than 4000 bytes, in a statement of SQL of a block of PL/SQL which has || or a function such as RPAD or UPPER, here in …"。最後に形の名前と回避方法が付きます。
          - 受け付けるもの：変数そのもの（比較でも値でも）、値としての `||` と CONCAT（UNION、DISTINCT、GROUP BY、ORDER BY のある問い合わせの値でも可。比較は不可）、CASE、関数 `ASCIISTR`、`CONVERT`、`LPAD`、`LTRIM`、`NVL`、`REGEXP_REPLACE`、`REGEXP_SUBSTR`、`REPLACE`、`RPAD`、`RTRIM`、`SUBSTR`、`SUBSTRB`、`TRANSLATE`、`TRIM`、`INITCAP`、`LOWER`、`UPPER`、`COUNT`、`INSTR`、`LENGTH`、`LENGTHB`、および変数そのものの `DUMP`。
          - 拒否するものの例：`K = :A || 'X'`、値を外へ渡す副問い合わせ（`FROM (SELECT :A …)`、MERGE の `USING`、LATERAL、APPLY、WITH。正しい結果になるはずのものも含みます）、COALESCE や MAX などほかのすべての関数、COLLATE。
          - 4000 バイトを超えるホスト変数の回避方法：ブロックで宣言した、ホスト変数と同じ長さの変数に値を入れます（ここでは `PIC X(5000)`）。それより短いホスト変数には使えません。その変数から作るテキストの上限は 4000 バイトで、RPAD はメッセージなしに切るためです：

          ```sql
          DECLARE V CHAR(5000) := :A;
          BEGIN
            SELECT COUNT(*) INTO :N FROM T WHERE K || 'X' = V || 'X';
          END;
          ```

          - 短いホスト変数の回避方法：`cobaltite run`（長いものにも使えます）、または NLS_LANG をデータベースの文字セットにすること。
        - テスト：`the_declared_size_of_a_text_bind_t0623` と `a_text_bind_in_sql_of_a_block_t0626`（tests/oracle.rs）、`a_text_bind_in_sql_of_a_block_in_java_t0626`（cobaltite-java）。比較については `a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded` と `a_charf_in_sql_of_a_block_in_java_stays_a_char_where_it_is_compared`。
      - テスト：`a_shared_cursor_with_binds_of_other_lengths_t0605` と `a_text_in_the_set_of_the_database_t0605`（tests/oracle.rs。後者は AL32UTF8 と JA16SJIS のデータベースで 1、2、3 バイトの文字を使います）。
      - テスト：`a_text_bind_sized_to_its_value_guid_2a4c92cd`（tests/oracle.rs、Oracle Database Free 23.26.4 で NLS_LANG を US7ASCII にして実測）。`a_text_bind_is_sized_to_its_value_guid_2a4c92cd`（cobaltite-description）と Java のプローブが大きさを確かめます。
    - プロシージャが PL/SQL の持つバイト数より長い値を返す CALL は、値が戻る前に未対応として拒否します（DPI-1037 と ORA-01406）。run と Java で同じです。ポリシーの点ではありません（既定のレベルと `unguaranteed` でテスト、テスト `a_text_bind_cut_usq056_with_the_database_t0506`、tests/oracle.rs）。
    - テスト：`the_bytes_of_a_text_bind_guid_2a4c92cd`（cobaltite-description）、`the_size_of_a_text_bind_in_each_character_set_t0455`（Oracle とインタプリタ、sql/oracle.rs）。
  - テスト：`cobaltite-plsql/tests/cases-ja16sjis` のケースを、インタプリタ（`cases_in_ja16sjis`）と JA16SJIS の Oracle Database Free（`cases_of_plsql_in_ja16sjis_by_oracle`）で実行します。`the_database_character_sets_of_the_interpreter_t0455`（cobaltite-description）。
- 静的 SQL は INTERVAL YEAR TO MONTH と DAY TO SECOND、NCHAR と NVARCHAR2、UROWID、CLOB と NCLOB の列と変数、および文の中のレコードのフィールド `r.f` とコレクションの要素 `c(i)` を受け付けます（[evidence.md](../../evidence/plsql.md#plsql-static-sql)、`tests/cases/static_types.toml`）：
  - INTERVAL 列は SELECT INTO、BULK COLLECT、FETCH で INTERVAL 変数、%ROWTYPE フィールド、コレクションの要素に入り、WHERE の INTERVAL 変数はそのテキストとしてバインドされます。INTERVAL 列を VARCHAR2 に入れると既定の書式（`+01-02`、`+03 04:05:06.700000`）になります。%ROWTYPE フィールドは列の精度を持ち、超える値は ORA-01873 です。
  - NCHAR または NVARCHAR2 列の %ROWTYPE フィールドは NCHAR または NVARCHAR2 で、長さは文字数です。これらのフィールドは互いに互換で、CHAR や VARCHAR2 のフィールドとは互換ではありません（PLS-00382）。
  - SELECT INTO のテキスト変数は UROWID、CLOB、NCLOB の列から Oracle と同じく変換して受け取ります（UROWID は rowid の文字、CLOB と NCLOB はテキスト）。UROWID、CLOB、NCLOB の列に短すぎるテキストは詳細のない ORA-06502 で、テキストや ROWID の列とは違います。
  - SQL 文の中のレコード全体や連想配列はその名前の位置に PLS-00382、ブロックのネスト表や varray はその名前の位置に PLS-00642 で、どちらも SQL Statement ignored を付けません。コンパイルは続きます。
- ROWID は独自の型です：ROWID と VARCHAR2 は互いに代入できますが、ROWID と RAW はできません（代入では PLS-00382）。SELECT INTO でレコードや変数に合わない列（ROWID を RAW へ、RAW や NUMBER を ROWID へ、DATE を NUMBER へ）は、その列の位置に ORA-00932 です。DATE の列は TIMESTAMP のフィールドに午前 0 時として入ります（Oracle Free 23.26.4 で実測。[evidence.md](../../evidence/plsql.md#plsql-records)）。
- まだ拒否するもの：数値、テキスト、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN、INTERVAL YEAR TO MONTH、INTERVAL DAY TO SECOND、UROWID、CLOB、NCLOB 以外の型の列や変数、レコードで数値、テキスト、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN、NCHAR、NVARCHAR2、INTERVAL 以外の型の列、数値やテキストを BOOLEAN のフィールドに入れること、BLOB 列（実測：RAW に入れるとバイト、VARCHAR2 に入れるとバイトを文字にしたもの）、UROWID 変数（実測：有効な rowid だけを受け付け、そうでなければ ORA-01410）、ORA-00904・ORA-00932・PLS-00382・PLS-00642 とターゲット数以外のコンパイルのエラー。

カーソルと動的 SQL はインタープリターで扱われます（LR 23 の第 7 章 "PL/SQL Cursors"、第 8 章 "PL/SQL Dynamic SQL"、第 13 章 "BULK COLLECT Clause"、第 14 章の "Explicit Cursor Declaration and Definition"、"OPEN Statement"、"OPEN FOR Statement"、"FETCH Statement"、"CLOSE Statement"、"Named Cursor Attribute"、"EXECUTE IMMEDIATE Statement"、"Cursor FOR LOOP Statement"）：

- 明示カーソル：パラメータと既定値付きの DECLARE、OPEN（位置引数と名前付き引数）、FETCH（`FETCH c BULK COLLECT INTO collections [LIMIT n]` を含む）、CLOSE、`%ISOPEN`、`%FOUND`、`%NOTFOUND`、`%ROWCOUNT`、`FOR r IN c` ループ。`FOR r IN (SELECT ...)` やカーソルに対する FOR ループは暗黙レコードの列を記述します。
- カーソル変数：弱い `REF CURSOR` 型、`SYS_REFCURSOR`、強い `REF CURSOR RETURN rowtype`；静的問合せまたは動的文字列 `[USING ...]` の `OPEN cv FOR`、同じ属性、代入（カーソルは共有されます）、再オープン。強いカーソルでは、静的な `OPEN FOR` 問合せの列数と代入可能性が RETURN レコードのフィールドと一致する必要があり（PLS-00382）、動的な `OPEN FOR` は PLS-00455 です。RETURN 型がレコードでないか宣言されていないときは PLS-00362 か PLS-00201 です。弱いカーソル変数はどのカーソル型にも代入でき、強いカーソルは同じ型にだけ代入できます（代入 PLS-00382、引数 PLS-00306、RETURN で PLS-00382）。カーソル変数の FOR ループは強いカーソルの行型、または明示的な反復型（レコードかスカラー）を使います。型のない弱いカーソル変数は PLS-00859、ループの後もカーソル変数は開いたままで、ROWTYPE_MISMATCH（ORA-06504）は例外ハンドラーで捕捉されません（実測）。
- BULK COLLECT：`FETCH` でコレクションに各列の値を入れ、要素を置き換えます。`LIMIT n` は 0 より大きい数で、不正な LIMIT は PLS-00438、BULK なしは PLS-00439、実行時の 0 や負の数は ORA-06502、NULL の変数は ORA-06500 です。`%ROWCOUNT` は取得した行数、`%FOUND` は LIMIT 行取得で真、カーソルが先に終了したときや LIMIT なしでは偽です。スカラーのターゲットは PLS-00497、VARCHAR2 キーの連想配列は PLS-00657 です。`EXECUTE IMMEDIATE ... BULK COLLECT INTO` も使えます。BULK COLLECT や INTO 付きの静的な `OPEN FOR` 問合せは、Oracle が SQL 構文エラー（ORA-03049）で拒否するため拒否します。
- 動的 SQL：`INTO`、`USING [IN | OUT | IN OUT]`、`RETURNING INTO`、`BULK COLLECT INTO` 付きの `EXECUTE IMMEDIATE`、動的 PL/SQL ブロック、動的文字列の `OPEN cv FOR`。`INTO` のない `SELECT` は実行されません。同じプレースホルダ名は SQL 文では別々のバインド、PL/SQL ブロックでは一つのバインドです。引数の不足・過剰は ORA-01008・ORA-01006、OUT 位置の IN バインドと IN 位置の OUT バインドは ORA-06536・ORA-06537、`INTO` や `OPEN FOR` の文字列で OUT・IN OUT を使うと PLS-00254 です。複数行を返す動的 DML の `RETURNING INTO` は最初の行をターゲットに入れてから TOO_MANY_ROWS を起こし、捕捉したときの SQLERRM は DML Returning のメッセージです。SQL%ROWCOUNT は UPDATE と DELETE で 2、MERGE で 0 です。
- データベースがあるときは、カーソルは `Sql::open`・`fetch`・`close`・`describe`・`execute_returning` を通じてデータベースの実際のカーソルを使います。ないときは入力の記述の答えが問合せの行を返し、動的 SQL は文の文面とプレースホルダで一致します。
- レコードのコレクションへの BULK COLLECT：`SELECT ... BULK COLLECT INTO`、`FETCH ... BULK COLLECT INTO ... [LIMIT n]`、`EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` は各行をコレクションの一つのレコードにし、フィールドは位置の順に対応します。
  - コンパイルのエラー：列がフィールドより少ないか多いと、SELECT は ORA-00913 か ORA-00947、明示カーソルまたは強いカーソル変数の FETCH は PLS-00394。レコードのコレクションがほかのターゲットと一緒にあると、SELECT は PLS-00494、FETCH と EXECUTE IMMEDIATE は PLS-00597。明示カーソルの列の型が合わない FETCH は PLS-00386 です。
  - 実行時のエラー：動的文字列で開いた弱いカーソル変数と EXECUTE IMMEDIATE は、列が少ないと ORA-01007、多いと ORA-00932。varray の上限を超える行は ORA-22165。長すぎる値は ORA-06502「Bulk Bind: Truncated Bind」、精度を超える数は ORA-06502「Bulk bind: Error in define」です。
  - 拒否するもの：レコードまたはコレクションのフィールド、BOOLEAN との間の変換、変換できない値（[evidence.md](../../evidence/plsql.md#plsql-cursors)、`tests/cases/bulk_records.toml`）。
- まだ拒否するもの：USING・BULK COLLECT・INTO 付きの静的な OPEN FOR 問合せ（Oracle の SQL パーサーは ORA-03049 で拒否します）。
- テスト：`crates/cobaltite-plsql/tests/cases/cursors.toml`（Oracle Database Free 23.26.4 と照合）、`cursors_and_dynamic_sql_by_the_interpreter`（crates/cobaltite-interp/tests/sql）。

レコードと %ROWTYPE（LR 23 第 5 章 "Using %ROWTYPE"、第 6 章 "PL/SQL Collections and Records"、第 14 章 "%ROWTYPE Attribute"、"Record Variable Declaration"）：RECORD 型とコレクションは第 6 章のとおりです。表またはビューの `T%ROWTYPE`、明示カーソルの `c%ROWTYPE`、強い REF CURSOR の `v%ROWTYPE` はレコードで、フィールドの名前と型は列（NUMBER、VARCHAR2、CHAR、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN。NCHAR と NVARCHAR2 は長さを文字数で持ち、INTERVAL YEAR TO MONTH と INTERVAL DAY TO SECOND は年または日と小数秒の精度を持ちます）と同じです。弱い REF CURSOR と SYS_REFCURSOR は行型を持ちません（変数の位置に PLS-00320 で、コンパイルを終わらせます）。データベースがないときは `SELECT * FROM T` とカーソルの問合せの列を `columns` 付きの答えから取ります（上記）。なければ %ROWTYPE は理由付きで拒否します。二つの %ROWTYPE レコードとカーソル FOR ループのレコードは、フィールドの種類と順序が同じなら互換で、同じフィールドの種類の RECORD 型とも互換です。二つの TYPE RECORD 型は互換ではありません。SELECT INTO、RETURNING INTO、FETCH INTO、EXECUTE IMMEDIATE INTO は行を位置の順にレコードのフィールドに入れ、代入と同じく変換します：列がフィールドより少ないと ORA-00913（INTO リストの後のトークンの位置）、多いと ORA-00947。レコードがほかのターゲットと一緒にあると、SELECT INTO は PLS-00494 と ORA-03056、FETCH は PLS-00597。明示カーソルまたは強いカーソル変数の列が違うと PLS-00394 です。ない表は表名の位置に PLS-00201 です（[evidence.md](../../evidence/plsql.md#plsql-records)、`tests/cases/rowtype.toml`）。

テキストの中の日付、TO_DATE と TO_TIMESTAMP（SQL Language Reference 19 第 2 章「String-to-Date Conversion Rules」）：

- FX がなければ、書式の区切り記号の代わりに別の記号を使えます。テキストの空白と記号は、書式より多くても少なくてもかまいません。`TO_DATE('Jan  5 2024', 'Mon DD YYYY')` も `TO_DATE('Jan 5 2024', 'Mon  DD YYYY')` も 2024 年 1 月 5 日です。
- 書式の区切り記号と空白に当たる文字がテキストに一つもないときは、その後の数字の桁がすべて必要です。`'Jan05 2024'` は `Mon DD YYYY` に合いますが、`'Jan5 2024'` は ORA-01861 です。
- 次の場合、結果が現在の日付で決まるため、ブロックは `not supported yet in PL/SQL: …` で終わります。最後の列は使える書き方です。

| ブロックが終わる書き方 | メッセージ | 代わりの書き方 |
| --- | --- | --- |
| `TO_DATE('31-01-24', 'DD-MM-YY')` | `YY in TO_DATE, whose century is that of the current year` | `TO_DATE('31-01-24', 'DD-MM-RR')` |
| `TO_DATE('31-01', 'DD-MM')` | `a date without a year in TO_DATE, whose year is that of the current date` | `TO_DATE('31-01-2024', 'DD-MM-YYYY')` |
| `TO_DATE('2024', 'YYYY')` | `a date without a month in TO_DATE, whose month is that of the current date` | `TO_DATE('2024-01', 'YYYY-MM')` |

ブロックの RAW 値（SQL Language Reference 23 の HEXTORAW と RAWTOHEX、PTR 23 の UTL_RAW の章）：

- 式の中の HEXTORAW と RAWTOHEX、UTL_RAW（SYS.UTL_RAW とも）の関数と定数 BIG_ENDIAN、LITTLE_ENDIAN、MACHINE_ENDIAN：ビット、バイト、比較、連結、変換、複製、上書き、範囲の関数、テキスト・BINARY_INTEGER・NUMBER・BINARY_FLOAT・BINARY_DOUBLE との変換、AL32UTF8・UTF8・WE8ISO8859P1・US7ASCII の間の CONVERT。パッケージ内のエラーには Oracle が返す SYS.UTL_RAW の行が付きます（[evidence.md](../../evidence/plsql.md#plsql-utl-raw)）。
- 拒否するもの：UTF-8（CAST_TO_VARCHAR2）や AL16UTF16（CAST_TO_NVARCHAR2）として妥当でないバイト、NaN と無限大、その他の文字セット。
- テスト：crates/cobaltite-plsql/tests/cases/utl_raw.toml（Oracle Database Free 23.26.4 と照合）。

ブロックの BINARY_FLOAT と BINARY_DOUBLE（LR 23 第 3 章、SQL Language Reference 23 第 2 章と第 7 章）：

- 型、SIMPLE_FLOAT と SIMPLE_DOUBLE、リテラル `1.5f` と `2d`、BINARY_FLOAT_NAN や BINARY_DOUBLE_INFINITY などの定数。
- NaN と無限大を含む IEEE の算術と比較、IS [NOT] NAN と IS [NOT] INFINITE。
- NUMBER、PLS_INTEGER、テキストとの Oracle のテキスト形式（`1.5E+000`）での変換、TO_BINARY_FLOAT、TO_BINARY_DOUBLE、NANVL、TO_CHAR、TO_NUMBER、DATE に日数を足すこと。
- 一つの値の ABS、CEIL、FLOOR、ROUND、TRUNC、SQRT、SIGN、桁数を指定した ROUND と TRUNC（NUMBER）、EXP、LN、LOG、POWER、ATAN2、SIN、COS、TAN、ASIN、ACOS、ATAN、SINH、COSH、TANH、REMAINDER、GREATEST、LEAST、NULLIF。
- EXP、LN、LOG、POWER、ATAN2 と三角関数、双曲線関数の最後の桁は、システムの C ライブラリーによるものではありません。Linux（x86-64）での 42000 個の値の測定では、11 個の最後の桁が Oracle と異なりました：EXP が 8 個、SIN が 2 個、COSH が 1 個です（[証拠](../../../evidence/plsql.md#plsql-binary-float)）。
- Oracle が IEEE 754 と異なる点では、Oracle の値になります：1 または -1 の POWER と `**` は、指数が無限大のとき NaN です。`POWER(-Inf, Inf)` は -Inf です。`/`、MOD、単項のマイナスによるゼロには符号がないため、`1 / -0d` は Inf です（[証拠](../../../evidence/plsql.md#plsql-binary-float)）。
- 静的 SQL でのこの二つの型の変数と列。
- 拒否するもの：無限大か 1.0E+126 以上の値を NUMBER に入れること（Oracle は `~` と表示される NUMBER にする）、この二つの型のほかの SQL 関数、テキストや BOOLEAN への CAST、その列の BULK COLLECT（[evidence.md](../../evidence/plsql.md#plsql-binary-float)）。
- テスト：crates/cobaltite-plsql/tests/cases/binary_float.toml（Oracle Database Free 23.26.4 と照合）。

セッション関数 USER、UID、SYS_CONTEXT、SYS_GUID（SQL Language Reference 23 第 7 章）は、`connect` があればデータベースから、なければ `[database.session]` から値を取ります：

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"

[database.session]
user = "COBALTITE"        # USER と SYS_CONTEXT('USERENV', 'SESSION_USER')
uid = 136                 # UID と SYS_CONTEXT('USERENV', 'SESSION_USERID')

[database.session.userenv]
CURRENT_SCHEMA = "APP"    # SYS_CONTEXT('USERENV', 'CURRENT_SCHEMA')
PROXY_USER = false        # false は NULL
```

- `user` はテキスト、`uid` は 32 ビットの整数です。`userenv` には、プログラムが問い合わせる USERENV のパラメータごとにテキスト、または NULL を表す `false` を書きます。名前は大文字でも小文字でもよく、一度だけです。
- `userenv` の名前が USERENV のパラメータでない（SQL Language Reference 23、SYS_CONTEXT、Table 18。Oracle Database Free 23.26.4 が受け付けるもの）と、ファイルを読む時点でエラーです：その呼出しは ORA-02003 になるからです。
- ほかの値から導くのは二つだけで、マニュアルが同じだと述べるものです：SESSION_USER は `user`、SESSION_USERID は `uid` の数字です（Table 18 の “the session user (the user who logged on)”、つまり USER と UID が指すユーザー）。`userenv` に書けばそちらが優先します。
- データベースがないとき、理由付きで拒否するもの：SYS_GUID（データベースだけが生成します）、USERENV 以外の名前空間、ファイルにない値。
- `[database.session]` を `connect` と一緒に書くと、ファイルを読む時点でエラーです（そのときはデータベースが答えます）。`plsql = "interpreter"` がない場合も同じです。
- データベースの有無にかかわらずインタープリター自身が行うこと：パラメータでない名前の ORA-02003、長さの変換（ORA-01722 と Oracle の詳細行）、NULL の引数や 1 から 4096 の外の長さで NULL、長さが残すバイト数、コンパイルエラー（PLS-00306、PLS-00221、PLS-00321、PLS-00382）（[evidence.md](../../evidence/plsql.md#plsql-session-functions)）。
- Java のランタイムは同じキーで `[database.session]` を読み、同じものを同じメッセージで拒否します。PL/SQL インタープリターはまだありません。
- テスト：crates/cobaltite-plsql/tests/cases/session.toml（Oracle Database Free 23.26.4 と照合。`database = true` のケースはデータベースにつないだインタープリターでも実行）、`session_functions_by_the_interpreter`（crates/cobaltite-interp/tests/sql）、`session_values_of_the_description`（crates/cobaltite-description）、`database_and_its_session_read_the_same_in_rust_and_java`（crates/cobaltite-java/tests/descriptions.rs）。

ブロックに渡すホスト表（Pro\*COBOL Programmer's Guide 10.2、6-10 から 6-13）は `INDEX BY BINARY_INTEGER` の PL/SQL 表です：ホスト表の 1 から n 番目の要素がその PL/SQL 表の 1 から n 番目の要素で、ブロックは実行後の PL/SQL 表と同じ数の要素を返します。

- ブロックが要素に値を与えるだけの表は、データベースと同じく OUT です。ブロックの開始時に要素はなく、値を得た最後の要素より前の要素は NULL で戻り、それより後の要素はプログラムの中でそのままです。ブロックが読むだけの表は、空のテキストも含めてそのままです（Oracle Database Free 23.26.4 で実測。テストは cobaltite-plsql の `a_host_table_which_a_block_only_gives_values_6_10` と `a_host_table_which_a_block_only_gives_values_t0656`）。
- ブロックは `:T(i)` を要素として読み書きし、ブロック内の SQL 文でも（値として、または `SELECT ... INTO` の対象として）使えます。`:T` だけなら表全体です（Pro\*COBOL はサブプログラムの表にバインドします）。インタープリターはブロックの `:T(i)` を受け付け、文法（SQL.kg：`plsqlHostParameter`、`comparand` と SELECT の INTO の対象）も受け付けます。
- 要素の型はデータベースがバインドするものと同じです（Pro\*COBOL Programmer's Guide 10.2、6-11、Table 6-1）：数値のホスト表は NUMBER、PIC X のホスト表（CHARF）は要素のバイト数の CHAR（19c、4.1.2.2 GUID-C6E97CC3、6.6 GUID-F737A34F）、PICX=VARCHAR2、VARCHAR、および EXEC SQL VAR の VARCHAR2、STRING、VARCHAR、LONG VARCHAR は VARCHAR2(8000)、CHARZ と LONG は CHAR(2000) です。それより長い要素では、データベースの経路のより大きい大きさと同じです（[上記](#plsql-インタープリター)）。表の外の CHARF ホスト変数も、ブロックではそのバイト数の CHAR です。
  - CHARF の要素や変数の値は渡されたままで、データ項目の末尾の空白を持ちます。ブロックが与えた値はバイト数まで空白で埋め、比較は空白埋めの意味規則で行います（実測：PIC X(4) で "AB  " の `LENGTH(:T(1))` は 4、`:T(2) := 'ZZ'` と `:C := 'Q'` の後も 4）。
  - それより長い値は VALUE_ERROR で、ブロックの例外ハンドラが捕捉します。ブロックを終わらせたものは、データベースと同じく `USQ051` です（[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)）。
  - インタプリタは CHAR のバイト数をデータベース文字セットで数えます（下記）。そのため NLS_LANG がデータベースの文字セットと同じとき（どちらも JA16SJIS：PIC X(4) の U+30A2 は X'8341' と空白 2 つ）、そのような変数や要素に値を与えるブロックも実行します。異なるときは、値を与えうるブロックを実行前に拒否します。既定のレベルでは `USQ051` が、`measured` ではインタプリタが拒否します。そのとき Oracle が PL/SQL に与える大きい CHAR はどのマニュアルにもないからです。読むだけのブロックは実行します。テスト：`a_charf_given_a_value_with_the_interpreter_at_this_database_t0391`（tests/oracle_sjis.rs）、`a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455`（cobaltite-description）。
  - 影響を受けるプログラム：PICX=CHARF で、STRING、VARCHAR、LONG VARCHAR のホスト表をブロックで使うもの。以前は CHAR(2000) として送っていました。

    | プログラム | 以前 | 現在 | 必要な対応 |
    | --- | --- | --- | --- |
    | 要素に値を与える。`:S(2) := 'ZZ'` | 項目の終わりまで空白で埋めた | `ZZ` の後に STRING の LOW-VALUE。VARCHAR では長さ 2 | なし。またはブロックの中で RPAD で埋める |
    | 要素を末尾に空白のあるテキストと比べる。`:S(1) = 'A '` | `A` なら真 | 偽 | RTRIM を使うか、CHARF のホスト表にする |
    | 表を TABLE OF VARCHAR2 のパラメータに渡す | ORA-06550（SQLCODE -6550） | 実行する。NLS_LANG もデータベースも JA16SJIS のとき、Java は拒否する | なし |
    | 表を TABLE OF CHAR のパラメータに渡す | 実行した | ORA-06550（SQLCODE -6550、PLS-00418）。表の型が違うため | パラメータを TABLE OF VARCHAR2 にするか、ホスト表を CHARF にする：`EXEC SQL VAR S IS CHARF(n)`、または EXEC SQL VAR のない `PIC X`。Java で使えるのは前者だけ |
    | Java で使う | 拒否 | 要素ごとなら実行する。全体として使う場合は上のとおり | なし |

  - `plsql = "database"` で NLS_LANG がデータベースと異なる文字セットのとき、CHAR として送る要素が長いと、Oracle がブロックに小さすぎる LENGTH を渡すことがあります（NLS_LANG が US7ASCII のとき、3000 文字の英字で 2846）。そのためブロックの実行前に拒否します。CHARZ と LONG では、US7ASCII で 2000 バイト、JA16SJIS で 4000 バイト（ASCII 文字だけなら 8001）、UTF8 で 6000 バイト、AL32UTF8 で 8000 バイトを超えるもの、CHARF では JA16SJIS を除き 8001 バイトを超えるものです。NLS_LANG をデータベースの文字セットにするか、表を VARCHAR2 として送ってください。ブロックが値を与えるだけの表は実行します。インタプリタと Java は自分の変数を使うので、実行します（[evidence.md](../../../evidence/sql.md#plsql-char-tables-in-another-set)）。
  - CHAR(2000) の要素は OCI が渡した値の長さ、および同じ表の別の要素からコピーした長さを保ちます。それ以外の値を代入すると 2000 文字に空白で埋めます（実測：長さ 1 の "C" に `LENGTH(:T(3))` は 1、`:T(2) := 'ZZ'` は 2000 文字）。
  - テスト：`charf_host_variables_by_the_interpreter_guid_c6e97cc3`（cobaltite-interp）、`a_charf_bind_is_a_char_of_its_bytes_guid_c6e97cc3` と `a_charf_host_table_is_a_table_of_char_of_its_bytes_guid_f737a34f`（cobaltite-plsql）、`the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3`（tests/oracle.rs、データベースあり）。
  - 1 から n の範囲外の要素を読むと NO_DATA_FOUND です。書くと、ブロックがホスト表を返すときに ORA-06513 になり、そのときはどのバインド変数も返しません（実測）。
  - データベースの経路（OCI）では、先頭以外の要素が 2000 文字に埋められ先頭がそうでないとき ORA-01405 にもなります。マニュアルに書かれていない動きで、インタープリターは PL/SQL の意味のままにします（[evidence.md](../../evidence/plsql.md#plsql-host-tables)）。
- ブロックの外のホスト表の文（SELECT INTO、FETCH、INSERT、UPDATE、DELETE、MERGE）は前と同じです：`connect` があればデータベース、なければ入力の記述の答えです。`connect` があれば、インタープリターがブロックを、データベースがこれらの文を実行します。
- テスト：`host_tables_in_blocks_by_the_interpreter`（crates/cobaltite-interp/tests/sql）、`host_tables_in_blocks`（crates/cobaltite-parser/tests/plsql.rs、文法）、apps/cobaltite-cli/tests/oracle/hosttab（答え、データベース、データベースとインタープリターで実行）。

インタープリターのケース（Oracle Database も同じものを実行します）は `crates/cobaltite-plsql/tests/cases/*.toml` にあり、二つ目の実装も実行できます。各 `[[case]]` が持つのは：

| キー | 意味 |
|---|---|
| `name`、`manual` | 何を示すか、マニュアルのリリースとページ |
| `block` | ブロックの本文。バインド変数 `:1`、`:2` …… は最初に現れる順 |
| `binds` | バインド変数ごとに一つ、その順：`type = "number"`、`"text"`、`"date"`（`YYYY-MM-DD HH:MI:SS`）、`"boolean"`（`TRUE`、`FALSE`）、`"raw"`（十六進の文字）のいずれか、`value` はテキスト、NULL なら省く |
| `gives` | ブロックの後のバインド変数の値：`{ value = "..." }`、NULL は `{}` |
| `error`、`message` | ORA 番号とメッセージの各行。`...` で終わる行は行頭、最後の行 `...` はその後に任意の行があることを表す |
| `refused` | `not supported yet` メッセージの一部。Oracle Database は実行しない |
| `oracle = false` | マニュアルが決めていて Oracle Database Free 23.26.4 が違う動きをするケース。Oracle Database は実行しない |
| `database = true` | SQL にデータベースが要るケース。インタープリターは Oracle Database と一緒に実行し、ファイル先頭の `setup` と `cleanup` の文がその表を作り、削除する |

## T-SQL インタープリター

調査済みで、今は実装を予定していません。ユーザーが実装を見送り、下の設計は着手するときのために残しています。OpenESQL のプログラムが `CALL` か `EXECSP` で呼ぶ SQL Server のストアド プロシージャのための T-SQL インタープリターです（iaq1742951816041、gmc1742952483983）。PL/SQL インタープリターを手本に、独自の crate に置く想定です。調査、範囲、版、テスト、拒否するものは [evidence.md](../../evidence/sql.md#tsql) にあります。

- `[database] tsql = "database" | "interpreter" | "mock"`（名前は提案）。Pro\*COBOL の `plsql` と同じです。`"interpreter"` には `kind = "sqlserver:2017"`、`"sqlserver:2019"`、`"sqlserver:2022"`、`"sqlserver:2025"` のどれかが要ります。Microsoft Learn の Transact-SQL リファレンスの版であり、Visual COBOL 12.0 の OpenESQL がテストされた版です（txg1742951277566）。
- インタープリターはプロシージャの本体を実行します。変数、IF と WHILE、RETURN、他のプロシージャの EXECUTE、TRY...CATCH、RAISERROR、THROW、PRINT、その版の組み込み関数です。本体の SQL 文は、一時テーブルも含めて、`connect` があればデータベースに、なければ回答に渡します。自前の SQL エンジンはありません。
- プロシージャがプログラムに返すのは、戻り状態（`:R = CALL`）、出力パラメーター、結果セット（CALL のカーソル、`GET NEXT RESULT SET`）、メッセージです。SQL Server の規則に従います。PRINT は SQLSTATE 01000、重大度 11 以上の RAISERROR は 42000 です（OpenESQL の規則で SQLCODE 1 と -10000、fne1742952527671）。これらの SQLSTATE は 2017 と 2019 の SQL Server Native Client のページによるもので、2022 と 2025 については推論です。
- 最初から拒否するもの：NULL の RETURN（その警告の SQLSTATE を示すページがない）、カーソルの出力パラメーター、カーソルとして呼んだプロシージャの出力ホスト変数、THROW とインタープリター自身が起こすエラーの SQLSTATE、データベースなしでのテキストの比較（バイナリの照合順序を除く）。
