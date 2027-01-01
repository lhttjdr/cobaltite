# プログラムの動作を変えるオプション

[English](../../../dialects/compatibility/option-effects.md) · [简体中文](../../../zh/dialects/compatibility/option-effects.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility/option-effects.md`](../../../dialects/compatibility/option-effects.md) の翻訳です。正式なのは英語版です。

[バージョンとサポート範囲](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

| | プログラムの動作を変えるもの |
| --- | --- |
| IBM | `ADV`、`APOST`、`ARITH`、`CURRENCY`、`DEFINE`、`DISPSIGN`、`DYNAM`、`INITIAL`、`INTDATE`、`LP`、`NSYMBOL`、`PGMNAME`、`QUALIFY`、`QUOTE`、`SSRANGE`、`TRUNC`、`VLR`、`ZWB` |
| Micro Focus | 表の下に挙げる指令 ²⁷、およびそれらの `NO` 付きの形 |
| GnuCOBOL | `DYNAMIC` または `EXTERNAL` を伴う `ASSIGN`、`ODOSLIDE` |

²⁷ プログラムの動作を変える Micro Focus の指令：
`ACU-UNDERSCORE`、`ACUCOMMENT`、`ADV`、`ALPHA-LIT-CONT`、`ALPHASTART`、`ALTCOMMENT`、`APOST`、`AREACHECK`、
`ARITHMETIC`、`ASSIGN`、`BOUND`、`BOUNDOPT`、`BYTE-MODE-MOVE`、`CASE`、`CHARSET`、`CHECK`、`CHECKDIV`、`CHECKREFMOD`、`COBOL370`、
`COMMAND-LINE-LINKAGE`、`COMP`、`COMP-1`、`COMP-2`、`COMP-5`、`COPYEXT`、`CURRENCY-SIGN`、`DBCS`、`DBCSSOSI`、
`DECLARE`、`DEFAULTBYTE`、`DIALECT`、`DISPLAY`、`DISPLAY-AT`、`DISPLAY-PICU`、`DOSVS`、`DPC-IN-DATA`、
`DPC-IN-SUBSCRIPT`、`DYNAM`、`EBC-COL-SEQ`、`ENTCOBOL`、`EOF-1A`、`EXITPROGRAM`、`EXTINDEX`（レベル 12 まで）、
`FASTINIT`、`FCDCAT`、`FDCLEAR`、`FCDALIGN`、`FILESHARE`、`FOLD-CALL-NAME`、`FP-ROUNDING`、`GNTLITLINKSTD`、
`HOST-NUMCOMPARE`、`HOST-NUMMOVE`、`HOSTCONTZERO`、`IBMCOMP`、`IDENTIFIERLEN`、`IGNOREEXEC`、`INIT-BY-TYPE`、
`INITPTR`、`INTDATE`、`LANGLEVEL`、`LITVAL-SIZE`、`LOCALSOURCEFORMAT`、`MAINFRAME-FLOATING-POINT`、`MAPNAME`、`METHODDEFAULT`、
`MF`、`MFCOMMENT`、`MFSYNC`、`MS`、`MVS`、`NATIVE`、`NORM`、`NSYMBOL`、`NULL-ESCAPE`、`ODOSLIDE`、
`OLDBLANKLINE`、`OLDCOPY`、`OLDINDEX`、`OLDNEXTSENTENCE`、`OOCTRL`、`OPTIONAL-FILE`、`OS390`、`OSVS`、`P64`、
`PERFORM-TYPE`、`PROTOTYPE`、`QUOTE`、`RDW`、`RECMODE`、`REMAINDER`、`REPORT-LINE`、`RESTRICT-GOTO`、
`RETRYLOCK`、`RM`、`RM-FILE-ERRORS`、`RTNCODE-SIZE`、`RTNCODE-TYPE`、`RUNTIME-ENCODING`、`SAA`、`SEG`、
`SEQUENTIAL`、`SIGN`、`SIGNDISCARD`、`SORTTYPE`、`SOURCE-ENCODING`、`SOURCETABSTOP`、`SSRANGE`、`STICKY-LINKAGE`、
`STICKY-PERFORM`、`SYNC`、`SYSPUNCH`、`TRACE`、`TRUNC`、`TRUNCALLNAME`（レベル 12 まで）、`TRUNCCALLNAME`、
`TRUNCCOPY`、`VSC2`、`WRITELOCK`、`WRITETHROUGH`、`XOPEN`、`ZEROLENGTHFALSE`、`ZWB`、およびそれらの `NO` 付きの形。

- Micro Focus の `DIALECT"x"` は、その方言のページが挙げている指令を設定します（HRCDRHCDIR2P）。それぞれを単独で指定したかのように扱います。`DIALECT"MF"` と `DIALECT"ANS85"` は受け付けます。ほかの方言は拒否され、そのページの中でサポートされていない最初の指令を示します。`DIALECT"MF"` は指令を既定値に設定しますが、そのページには `NOTRUNCCALLNAME` も `NODPC-IN-SUBSCRIPT` もないため、この二つはそのままになります。`COPYSEARCH`、`TRUNCINC`、`INC-FORMAT`、`PANVALET-INCLUDES-IN-COMMENTS`、`PREPROCESS`、`MF-OO` もそのページにないので、先の設定がそのまま残ります（[根拠](../../evidence/micro-focus.md#mf-dialect-mf-leaves)）。`DIALECT"SAA1"` と `"SAA2"` は Visual COBOL と Enterprise Developer にページがありません。Server Express 1.0、2.0、2.2 SP1 の cyadir の一覧（3 つとも同じ）にある指令を設定し、その中に `ODOOSVS` があるので拒否します。
- Micro Focus の `SIGN`（HRCDRHCDIR61）：
  - `SIGN"EBCDIC"` または `SIGN"IBM"` では、分離していないゾーン項目の符号は、DISPLAY 形式の表（HRLHLHCLANU933）のとおり数字の中に入ります。正の数は `{` と `A` から `I`、負の数は `}` と `J` から `R` です（規則 `storage.embedded-sign`）。`NUMERIC` 検査はその位置ではこれらだけを受け付けます。有効な演算符号が必要だからです（HRLHLHPDF60H）。そのため、このとき符号のない数字は数字ではありません。`SIGN"ASCII"` の符号の付いた数字も読めます。ランタイムがそうするとページに書かれているためです。
  - `SIGN"LEADING"`、`"TRAILING"` または `"INCLUDED"`、`"LEADING-SEPARATE"`、`"TRAILING-SEPARATE"` または `"SEPARATE"` は、`SIGN` 句のない項目の符号の位置を決めます。ただし `NUMERIC SIGN` があればそちらに従います（規則 `storage.default-sign`）。
  - `CHARSET"ASCII"` は `SIGN"ASCII"` と `DEFAULTBYTE"32"` を設定します（HRCDRHCDIR1T）。
  - ページは `ncr` と `vax` を完全に説明しています：符号は `EBCDIC` と同じですが、正の `COMP-3` 項目は `x"B"`（`ncr`）、符号なしのものは `x"C"`（`vax`）です。
  - `acu`、`mbp`、`realia` については文字を示していませんが、その文言は ACUCOBOL-GT のオプション `-Dca`、`-Dcb`、`-Dcr` と同じで、ACUCOBOL-GT の Reference Manual（8.1.3、5-69 と 5-70）がそれを示しています：正の数は数字そのもの、負の数は `}` と `J` から `R`（`acu`）、数字に `x"40"` を加えた `@` と `A` から `I`（`mbp`）、または数字に `x"20"` を加えた空白と `!` から `)`（`realia`）です。`acu` では正の `COMP-3` 項目は `x"F"` です。ここではこれらを採用します。
  - ページはランタイムがほかの規則の符号も読むとしていますが、`mbp` は例外です：`ASCII` と `mbp` 以外では `ASCII` の符号も読み、`ncr` 以外では `x"B"` を負の `COMP-3` 符号とします。ページが `ASCII` について述べているとおりです。
  - Java は `ASCII` 以外の符号の規則をすべて拒否します。
- Micro Focus の `CHARSET"EBCDIC"`（HRCDRHCDIR1T。Server Express 2.0 の Programmer's Guide to Writing Programs の 8.11、prnals）：データとリテラルは EBCDIC で、「メインフレームのコンパイラで EBCDIC 環境でコンパイルしたときとまったく同じ」になり、プログラムから出るところでだけ ASCII に変換されます。
  - `DEFAULTBYTE"0"` をすぐに設定するので、`VALUE` のないデータは LOW-VALUE になります。`SIGN"EBCDIC"` と `NATIVE"EBCDIC"` は最後に設定するので、後の指令はそれらを変えません。
  - コードページはデフォルトの `MFCODESET"0437"` のもの、EBCDIC CCSID 37 と PC コードページ 437 です（Visual COBOL 8.0 の HHDATHCONF03）。変換表はそれらの IBM CDRA の表で、パッケージ `002501B5`、ファイル `01B50025.S-RC-D` と `002501B5.S-RC-D`、変種 `S-RC-D`（ラウンドトリップ、CDRA のデフォルト）です。IBM の `cdctables.zip` から取りました（SHA-256 は [reference](../../../../reference/README.md) と [charset.rs](../../../../crates/cobaltite-runtime/src/charset.rs) にあります）。
  - 二つの表は互いに逆なので、256 のバイトはすべて変換でき、元どおりに戻ります。0x7F を超える「ASCII」は、マニュアルが挙げるコードページ 437 です（8.11）。
  - ASCII 以外の文字を含むリテラルは拒否します。マニュアルはソースをそのコードページで書くものとしており、UTF-8 のソースのそれらの文字がそのどの文字に当たるかはここではわからないからです。
  - リテラル、表意定数、`VALUE`、そしてランタイムが作るもの（埋めるための空白や数の数字など）は EBCDIC です：`"A"` は `X"C1"`、`SPACE` は `X"40"`、`ZERO` は `X"F0"` です。16 進リテラルはそれが示すバイトそのものです。
  - ゾーン 10 進数の数字は `X"F0"` から `X"F9"` で、符号はメインフレームと同じく数字の中にあります：正の数は `X"C0"` から `X"C9"`、負の数は `X"D0"` から `X"D9"` です（HRLHLHCLANU933）。分離符号は `X"4E"` または `X"60"` です。このとき `SIGN"ASCII"` の符号の付いた数字は読みません。`SIGN` がそう書いているのは ASCII のデータについてだけだからです。
  - 文字はバイトで比較します。つまり EBCDIC の順序で、小文字、大文字、それから数字です（8.11.3）。`ALPHABET … IS NATIVE` はこの順序です。このとき `STANDARD-1`、`STANDARD-2`、`ASCII` は拒否します。
  - `DISPLAY` とリテラル付きの `STOP` は表示するものを ASCII に、`ACCEPT` は受け取ったものを EBCDIC に変換します。数でも同じです。項目の中のプログラム名は `CALL`、`CANCEL`、`SET … TO ENTRY` のときに変換します。リテラルは名前そのものです。
  - 入力の記述がプログラムに与えるものは、すべてのデータと同じく EBCDIC です。`run` でもコンパイルしたプログラムでも同じです。
    - `parm`、`parameters`、存在しないプログラムが `calls` で設定するもの：テキストは変換します。集団項目や編集項目に入れるときも同じで、`rest = "spaces"` は `X"40"` です。
    - 数は `MOVE` と同じように入れます。ゾーン数字は `X"F0"` から `X"F9"` で符号は IBM の形、パック数と 2 進数はそのままです。`{ hex = … }` はバイトそのものです。
    - ASCII 以外の文字を含むテキストは、リテラルと同じく、最初のプログラムが始まる前に拒否します。
  - 行順ファイル、`ADVANCING` で書くファイル、プリンターのレコードはディスク上では ASCII です：`READ` の後で変換し、`WRITE`、`REWRITE`、報告書の行は書く前に変換します（8.11.1）。そのため末尾の空白を省くこと、タブを空白にすること、制御文字の前に NUL を置くことは ASCII のレコードと同じです：`X"05"` は NUL とタブとして書かれます。`FILE STATUS` はすべてのデータと同じく EBCDIC で、ファイル名はリテラルでも項目の中でも ASCII に変換します。
  - 「Both the called and the calling programs must be compiled with the same setting for the CHARSET directive」（8.11.1）。そのため一つの実行の文字集合は一つで、`run` もコンパイルしたプログラムも、両方が混ざったプログラムは拒否します。
  - DISPLAY 形式の表（HRLHLHACHA01）は、`X"C0"` と `X"D0"` を Net Express 3.1、Visual COBOL 8.0 と 11.0、Enterprise Developer 11.0 のマニュアルでは `(` と `)`、Object COBOL 4.1 と Server Express 2.0 のマニュアル（lracha）では `{` と `}` としています。`{` と `}` を採ります：符号の表（HRLHLHCLANU933）がこれらのバイトに示すのはそれで、CDRA も同じです。一方 `(` と `)` は CCSID 37 では `X"4D"` と `X"5D"` です。
  - 索引ファイル：8.11.3 は EBCDIC の順序が影響するところに「writing data to indexed files」を挙げますが、`NATIVE` のページ（Visual COBOL 11.0 の HRCDRHCDIR4I）は「索引ファイルの場合は、キーが常に ASCII 照合順序で並べられています」と書いています。私たちは、`NATIVE` のページは ASCII のデータと `NATIVE"EBCDIC"` のこと、8.11.3 は EBCDIC のデータのことと読みます。どちらでもキーは格納されたバイトの順序で、`CHARSET"EBCDIC"` ではそのバイトが EBCDIC です。ほかのファイルのレコードはそのまま、つまり EBCDIC で保持します：「data accessible to the user (such as file records and Working-Storage) should always appear exactly as on the mainframe」（8.11.1）。
  - `SORT` と `MERGE` は文字をバイトの順序、つまり EBCDIC の順序で、数を値で並べます。レコードを埋めるのは EBCDIC の空白です。
  - 編集項目は ASCII と同じように作ってから変換します：符号、小数点、空白、通貨記号、アスタリスク、挿入文字は EBCDIC で、編集項目からの `MOVE` もそのように読みます。
  - 組み込み関数は同じ ASCII の文字で処理し、EBCDIC の文字を返します（`UPPER-CASE`、`NUMVAL`、`CURRENT-DATE` など）。`ORD`、`CHAR`、`MAX`、`MIN`、`ORD-MAX`、`ORD-MIN` はバイトそのものを EBCDIC の順序で扱います（`ORD("A")` は 194）。`HEX-OF` と `BIT-OF`、`HEX-TO-CHAR` と `BIT-TO-CHAR` の結果も同じです。`NUMVAL-C` の通貨記号はプログラムのもので、リテラルと同じく EBCDIC です。
  - 今のところ理由とともに拒否するもの：national 項目、DBCS 項目（`NATIONAL-OF` と `DISPLAY-OF` も）、プログラムがコマンド ラインを受け取る場合の `COMMAND-LINE-LINKAGE`（変換するかどうかを述べたマニュアルがありません。[証拠](../../evidence/micro-focus.md#micro-focus-command-line-linkage-with-charsetebcdic)を参照）、Micro Focus による `ACCEPT` と `DISPLAY` の拡張（8.11.2 は EBCDIC のデータではサポートされないとしています）、画面、通信モジュール、`EXEC SQL`、入力の記述を読むか出力に書く `EXEC CICS` のコマンド、`EXEC DLI`、XML と JSON、オブジェクト、デバッグ。`EXEC CICS` のほかのコマンドは EIB とともに EBCDIC で実行します（[CICS](../../execution/cics.md#charsetebcdic)）。Java は `CHARSET"EBCDIC"` を拒否します。
  - `CHARSET"EBCDIC"` のない `NATIVE"EBCDIC"` は、`run`、コンパイルしたプログラム、Java で、ASCII のデータを EBCDIC の順序で比較し、整列します（HRCDRHCDIR4I、HRLHLHACHA01）。データと索引ファイルのキーは ASCII のままです。後にある `CHARSET"ASCII"` はすぐに `NATIVE"ASCII"` を設定します。
    - この順序に位置のないバイトが結果を決めるときは、実行が止まります（`UDI084`）：[ガイド](../../using/directives.md#nativeebcdic-での文字の順序)。
    - まだ対応せず、実行の前に拒否するもの：`STANDARD-1`、`STANDARD-2`、`ASCII` 以外の `ALPHABET`、`THRU` か番号のある `CLASS`、`IN` のない `SYMBOLIC CHARACTERS`。Java は表を整列しません。
  - `CHARSET"EBCDIC"` を設定する方言（`DIALECT"OSVS"`、`"DOSVS"`、`"VSC21"` から `"VSC24"`、`"COBOL370"` から `"COBOL372"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"BS2000"`）は、ページにある指令を設定します。方言は、そのページの指令がすべてサポートされるときだけ受け付け（HRCDRHCDIR2P）、そうでなければサポートしない最初の指令を理由に拒否します：`DIALECT"OSVS"` では `NOANS85`、`DIALECT"MVS"` では `FLAGAS"S"` です。options.rs のテスト `micro_focus_dialects_and_what_keeps_them_refused` が一覧を固定しています。`ACU`、`ANS85`、`MF` は受け付け、[`"VSC23"`、`"VSC24"`、`"COBOL370"` から `"COBOL372"`、`"ENTCOBOL"`、`"OS390"`](#実行できるメインフレームの方言) は 2.1 から受け付けます。残りは次の指令で拒否されます（それぞれを拒否する理由と調べたことは下を参照）：

    - メインフレーム方言のページには `FCDCAT` があります（`"ENTCOBOL"` は 2.3 Update 1 から、ほかは 3.0 から）が、ここの一覧では省いています。Enterprise Server のカタログを通してだけ働くもので（GUID-9803B53C）、ここにそのカタログはないからです。単独で指定すると拒否します。
    - ページの誤記二つは、隣のバージョンで同じ位置にある指令と読みます。`"ENTCOBOL"`（2.2 Update 2 と 2.3）の `NONSYMBOL"NATIONAL"` は `NSYMBOL"NATIONAL"`、`"VSC23"` と `"VSC24"`（2.2 Update 2 から 2.3 Update 2）の `COPYCOMMENT"7"` は `COPYLISTCOMMENT"7"` です。
    - `"VSC21"` と `"VSC22"`：さらに `NOANS85`。
    - `"OSVS"` と `"DOSVS"`：さらに `NOANS85`、`ODOOSVS`。
    - `"MVS"`：さらに `PERFORM-TYPE"MVS"` と `FLAG"MVS"` での `FLAGAS"S"`。
    - `"ISO2002"`：`NOANS85` と `ISO2002`。
    - `"BS2000"` と `"BS2000-OFFLOAD"`：`NOANS85`、`BS2000`、`ISO2002`、`FLAG"BS2000"` での `FLAGAS"S"`、`SWITCH-TYPE"3"` または `"2"`。
    - `"SAA1"` と `"SAA2"`：`COMS85`、`FLAGCD"W"`、`NESTCALL`、`NOCOBOLDIR`、`ODOOSVS`（`"SAA1"` はさらに `NOANS85`）。
    - `NESTCALL`、`NOCOBOLDIR`、`SWITCH-TYPE"2"` は理由なしに拒否しており、調べていません。どれも、理由があって拒否する指令（`ODOOSVS`、`BS2000`）と一緒にしか出てこないからです。
- Micro Focus の `FDCLEAR`（HRCDRHCDIR35）：`FDCLEAR` または `FDCLEAR"1"` は、`WRITE` のたびにファイルのレコード領域を `DEFAULTBYTE` のバイトで埋めます。その後にある `SELECT` 句に効くので、ある `SELECT` の前に `$SET FDCLEAR`、後に `$SET NOFDCLEAR` を書くと、そのファイルだけに効きます。ページが除外している `SAME RECORD AREA` のファイルは除きます。キーが無効な `WRITE` と、順ファイルの境界を超える `WRITE`（状態 34）は、領域を変えません（HRLHLHPDFC0E）。ほかの失敗（48 や 9/007 など）で領域をクリアするのは私たちの解釈で、それらを挙げたページはありません。最初の `OPEN` の後にも領域をクリアする `FDCLEAR"2"` は拒否します。それがファイルの最初の `OPEN` なのか実行の最初の `OPEN` なのか、ページに書かれていないからです。`FDCLEAR"3"` も拒否します。どのファイルが印刷ファイルなのか書かれていないからです。ここにあるコピーで数字付きのこのページがあるのは Visual COBOL 11.0 だけです。Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1（cyadir）の `FDCLEAR` には数字がなく、印刷ファイルが何かを述べるページもほかにありません。`ASSIGN-PRINTER`（HRCDRHCDIR1E）や `FILETYPE"11"` のメインフレーム印刷ファイル（HRCDRHCDIR37、Object COBOL 4.1 の fhexfh）がそれだとは書かれていません。
- 厳格モードでは、Micro Focus の指令 `COBOL370`、`ENTCOBOL`、`MVS`、`OS390`、`SAA`、`ISO2002`、`BS2000`、`XOPEN` は、予約語一覧表（HRLHLHARES01U005）の列 `C370`、`ENT`、`MVS`、`OS390`、`SAA`、`I2`、`BS`、`XO` の語を予約します。`OSVS`、`DOSVS`、`VSC2` がそれぞれの語を予約するのと同じです。レベルのない `COBOL370` と `SAA` はレベル 2 です（HRCDRHCDIR8L、97）。
  - 対応する `DIALECT` が拒否されるかどうかにかかわらず、予約語はそのページのとおりに設定されます（HRCDRHCDIRB0 から BC）：`DIALECT"MF"` のページには `MVS`、`ISO2002`、`BS2000` がないので、これらはそのままです。
  - `XOPEN` のレベルは 3 と 4 で（HRCDRHCDIR7E）、列 `XO` のレベルは 1 と 2 ですが、この列のどの語も両方のレベルを持ち、Net Express 4.0 のこの列（lrares）にはレベルがないので、レベルは予約語を変えません。`XOPEN` は厳格モードかどうかにかかわらず、すぐに `RTNCODE-SIZE"4"` も設定します（HRCDRHCDIR7E）。3 と 4 以外のレベルは拒否します。
  - `MS` は列 `MS` の語を予約します。`MS` のレベルは 1 と 2 で、列も同じです（33 語はレベル 2 のみ）。レベルのない `MS` は `MS"2"`、`IBM-MS` と `PC1` は `MS"1"` です（Visual COBOL 8.0 の HRCDRHCDIR4H、ここでこのページがあるのはこの版だけ；11.0 の 3L と 52）。
  - `DG` にはレベルがありません（HRCDRHCDIR2O）。
  - これらの列は Visual COBOL と Enterprise Developer 6.0 から 11.0 まで同じです。3.0 から 5.0 には SQL の型名と画面の語がいくつか多くあり、Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 は `MS` の語をすべて `MS2` とし、`DG` の列はありません。`DIALECT` のページはどれも `NOMS`、`NOIBM-MS`、`NOPC1`、`NODG` を持ちます。
  - プログラムを実行するとき `DG` は拒否します。Data General Interactive COBOL 1.3 のために変えること（スイッチ A から Z やファイルのロックなど）をここでは行わないためです（HRLHLHDDGI01）。
  - 厳格モードかどうかにかかわらず、`DG` は語も予約しません。その章がここにあるすべての版でそう述べています（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHDDGI01、Server Express 4.0 SP2 の lhddgi01）。予約語一覧表には Visual COBOL 3.0 から `DG` 列がありますが、ほかの各コードの指令を示す凡例には、ここにあるどの版にも `DG` がありません（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHARES01U005）。Enterprise Developer 2.1 から 2.3、Net Express 3.0 から 5.0、Server Express 2.0 から 4.0 SP2、Object COBOL 4.1 の表にはこの列がありません。したがってこの列は Data General Interactive COBOL の語を示すもので、指令の働きではなく、2 つのページは矛盾しません。
- `MS`、`MS"2"`、`IBM-MS`、`PC1` は `DEFAULTBYTE"0"` と `ACCEPTREFRESH` を設定します（Visual COBOL 8.0 の HRCDRHCDIR4H、Object COBOL 4.1 の cyadir）。ほかの変更は言語リファレンスの Microsoft COBOL の章にあり（HRLHLHDMSO01。Visual COBOL と Enterprise Developer 5.0 から 11.0 で同じ。Net Express 5.0 では lhdmso01）、`run` と `java` は次のように扱います：
  - `COMP` は `DISPLAY` です。4 桁以下で小数のない `COMP-0` は `PIC S9(4) COMP`、それ以外は `DISPLAY` です。5 桁のものはレベル 19 以降とレベルのないとき（`--dialect MF:LEVEL-n`）は `DISPLAY` で、19 未満では拒否します。レベル 12 の本が食い違っているからです（下記）。
  - レジスタ `LIN` と `COL` は `PIC S9(4) COMP` です。位置 `(LIN + 2, COL - 1)` にはレジスタ、名前、整数を書け、それぞれに整数を足したり引いたりできます。
  - 画面の句を持つ `ACCEPT` と `DISPLAY` は集団項目を 1 つの基本項目として扱い、位置がなければカーソルから始めます。画面節の項目は引き続き 1 行 1 桁目から始まります。`ERASE` はカーソルから先を消します。
  - `UPDATE` のない `ACCEPT` は、項目の値ではなく空白でフィールドを始め、終わりにフィールドの内容を項目に入れます。数字や編集のフィールドではそのとき何が入るかを章が述べていないので、`run` は `UPDATE` のないそのような `ACCEPT` を拒否します。`LENGTH-CHECK` は `EMPTY-CHECK` を含みます。
  - `ACCEPTREFRESH` があると（HRCDRHCDIR10）、画面節の画面の `ACCEPT` の前に、`USING` の各項目がそのフィールドに転記され、`TO` だけのフィールドは空白かゼロになります。`FROM` と `TO` の両方を持つフィールドは、ページがどちらを優先するかを述べていないので `run` は拒否します。
  - `MS` の色 0 から 15（8 から 15 は前景で強調、背景で点滅）、`SPECIAL-NAMES` の `PRINTER IS` と `SWITCH-n` は以前から使えます。文字のない `PROMPT` はこれまでどおり空白を表示します。`MS` では、`NAMED` も `CHANGED` もない `EXHIBIT` は `EXHIBIT NAMED` です（HRLHLHDMSO01U911）。そこの位置指定、`ERASE`、`UPON` はまだ対応しておらず、拒否します。
  - `UNLOCK` は `LOCKING IS MANUAL` のロック（Server Express 4.0 SP2 の atamso）、つまり実行単位がそのファイルに保持しているすべてのロック（Visual COBOL 11.0 の HRLHLHPDFC0A）を解除します。ほかのファイルが同じパスを開いていなければ、状態を `00` にするだけです。ファイルは開いていなければならず、そうでなければ実行は終わります。ページにそれ以上の記述がないからです。`UNLOCK` のページは Micro Focus 自体のものなので、`MS` がなくても同じです。
  - `MS"2"`（Microsoft COBOL V2）は `SELECT` と `OPEN` に `LOCKING IS EXCLUSIVE`、`MANUAL`、`AUTOMATIC` を加えます（`NO LOCKING` は `EXCLUSIVE`）。順ファイルには `EXCLUSIVE` しか書けず、ほかの値は報告されます。`START` の `LOCK` と `WAIT`、`READ` の `WAIT` は実行時に何も変えません。ロックの種類と `READ` の `LOCK` が意味を持つのは、1 つまたは 2 つの実行の 2 つのファイルが同じパスを開くときだけです。[Micro Focus のレコードのロック](execution.md#micro-focus-のレコードのロック)を参照してください。`EXCLUSIVE` では、行順ファイルを除き、`INPUT` でも 2 つ目の `OPEN` は 9/065 になります（HRLHLHPDF61F、HRLHLHPDF61FU904）。
  - 位置も画面の句もない `DISPLAY` と `ACCEPT` はコンソールのままです。端末上では出力は同じです。
  - Server Express 4.0 SP2 の「Language Reference – Additional Topics」第 11 章（`atamso.htm`、日本語）には HRLHLHDMSO01 の規則がありますが、違いが 2 つあります：
    - `S9(5)` までの `COMP-0` を `PIC S9(4) COMP` にしており、そのメッセージ 1213（`emsynt.htm`）も同じですが、同じレベルの英語のページ（Net Express 5.0 と Server Express 4.0 SP2 の lhdmso01）と Visual COBOL 3.0 から 11.0 の HRLHLHDMSO01U906 は `S9(4)` です。そのため 5 桁のものはレベル 19（Visual COBOL 3.0）以降とレベルのないときは `DISPLAY` で、19 未満では拒否します：レベル 12 には両方があり、レベル 13 から 18 と 12 未満についてはそのようなページがここにありません。
    - `LOCKING IS MANUAL` では `UNLOCK` がすべてのロックを解除するとしており、これは実装しました（上記）。
    - `UPDATE` のない数字のフィールド、`FROM` と `TO` の両方、`BACK` と `FORE` については何も述べていません。これらはウェブでも検索し、Visual COBOL 2.3 から 6.0 の HRLHLHDMSO01U909、2.3 から 4.0 の HRCDRHCDIR10、3.0 から 9.0 の HRLHLHDMSO01U906 などが見つかりましたが、結論は変わりません（探した記録は [evidence.md](../../evidence/micro-focus.md#mf-ms-web-search)）。
- Micro Focus は `COLUMNS` を予約せず（HRLHLHARES01U005）、そのレポートライターには `COLUMN NUMBER` しかありません（HRLHLHRWRI0S）。レベル番号の後にあり、整数が続く語は名前とは見なさないので、レポート中の `05 COLUMNS 1 PIC X` は ISO 2002 の列句で、厳格モードが報告し、構文エラーにはなりません；`05 COLUMNS COLUMN 1 PIC X` と `05 COLS COLUMN 1 PIC X` は `COLUMNS` と `COLS` を宣言します。
- Visual COBOL 11.0 は `MFLEVEL` と `MF` を `LANGLEVEL` に、`MFCOMMENT` を `ALTCOMMENT` に、`MFSYNC` を `SYNC` に改名し、`ARITHMETIC`、`COPYSEARCH`、`DIALECT`、`FLAG`、`FP-ROUNDING`、`PERFORM-TYPE`、`SIGN` の値 `"MF"` を `"ROCKET"` に改名しました。古い名前も引き続き使え、同じ動作をします（12.0 の Cumulative Changes 28 ページ "What was new in 11.0"）。新しい名前は古い名前として扱います。`SIGN"MF"` は `SIGN"ASCII"` です（HRCDRHCDIR61）。`FP-ROUNDING` のページ（HRCDRHCDIR8R）には値 `"MF"` がなく、`COPYSEARCH` はサポートしないので、どちらの名前でも拒否されたままです。
- Micro Focus の `CHECKDIV"ACOS"`（HRCDRHCDIR1U。これを挙げているのは Visual COBOL 11.0 のページだけで、Server Express 2.0 と ReUZE 6.0 のページにはなく、ウェブでもそれ以上は見つかりませんでした）：`ON SIZE ERROR` のない `DIVIDE` で除数がゼロのとき、商と剰余は被除数の値になります。`GIVING` のない `DIVIDE ... INTO` は対象（被除数）をそのままにします（規則 `run.division-by-zero = "dividend"`）。`ON SIZE ERROR` があればいつもどおりサイズエラーです。ほかの文（`COMPUTE` や条件など）で `ON SIZE ERROR` がなく、除数がゼロでないリテラルでもない除算は、ページが商と剰余のことしか述べていないため拒否します。
- 12.0 で加わった `CHECKDIV"ILZERO"` は拒否されます：12.0 の `CHECKDIV` のページ（Z6vC1BSsRIsd7rmAXRBZ4A）もリリースノートも「JVM COBOL コードにコンパイルする場合」だけを述べています（`ON SIZE ERROR` がないときのゼロ除算の結果は 0）。8.0 と 11.0 の `CHECKDIV`（HRCDRHCDIR1U）と `TRUNC`（HRCDRHCDIR73）のページには、これも `TRUNC"ACU"` もありません。
- `TRUNC"ACU"` は `DIALECT"ACU"` と `ACU` が設定する指令（8.0 の GUID-338E190E、11.0 の GUID-04C1CFF2）と 12.0 のノートにしかありません。ノートによれば、12.0 からは `COMP-5` 項目への `MOVE` で数が 10 進で切り捨てられます（Cumulative Changes の 23 ページ）。
  - これは `run.comp-5-moves = "picture"` を設定します：`MOVE`（`MOVE CORRESPONDING`、関数の `MOVE`、`READ` と `RETURN` の `INTO`、`WRITE`、`REWRITE`、`RELEASE` の `FROM`、`CHAIN USING` も）は、Java でも、数を `COMP-5` 項目のピクチャの桁数に切り捨てます。算術演算は切り捨てません。集団項目はバイトのまま転記します。
  - `COMP`、`BINARY`、`COMP-4` に対して何をするかは、Micro Focus のどのページにもありません。切り捨てオプションのない ACUCOBOL-GT は「full ANSI COBOL rules」で、各項目はピクチャまでの数を持ちます（extend 9.2.5、10.0.1、10.5.1 の Truncation Options、BKUSUSCOMPUS2.2.10.1。Visual COBOL 3.0 と 6.0 の GUID-FEFEB219 はオプションを挙げますが、デフォルトは挙げていません）。そこで `run.binary = "picture"` を設定し、`TRUNC"ANSI"` と同じになります。
  - どちらの規則も open です：前者は 12.0 より前はそうではなく、12.0 は 11.0 と同じレベルです。後者は ACUCOBOL-GT から取っただけです。
  - そのような項目と、同じレコードの他の項目への `MOVE` は拒否されます。その項目は他の項目より後に数を受け取るからです。
- `DIALECT"ACU"` が設定する指令のうち（GUID-04C1CFF2）：`COMP1"BINARY"` は `COMP-1` 項目を、ピクチャにかかわらず `S9(4) COMP` にします。「ACUCOBOL-GT と RM/COBOL の動作」です（GUID-45C29E5B。規則 `storage.comp-1 = "s9(4)-comp"`）。`COMP-1` の集団項目の中の `PICTURE` を持つ項目も同じで、2 バイトの符号付きになり、レコードの配置が決まります（[確認すること](../../using/directives.md#dialectacu-での-comp-1-の集団項目)。テスト `comp_1_group_with_dialect_acu_guid_45c29e5b`）。`COMP6"1"`、`"2"`、`"3"` は `COMP-6` 項目だけを変え、その形式を決めます（HRCDRHCDIR21）。`DISPLAY"CRT"` のもとでは、`UPON` のない `DISPLAY` は `UPON CRT` と同じになります（GUID-4A9B6F3D）。`DISPLAY"CONSOLE"` までです。そのページは `$SET DISPLAY` をどこに置いてもよいとしています。プログラムの中では、後の文に効きます。`IDENTIFIERLEN"n"` のもとでは、名前は最初の 30 または 31 文字（UTF-8 のソースではバイト）、あるいは 62 または 128 バイトだけが意味を持ちます（GUID-E0DE015B。デフォルトは 128）。それより長い語は警告を出して切り詰めます。`PROGRAM-ID`、`EXTERNAL`、`ASSIGN` と、XML と JSON のタグでも同じです（[確認すること](../../using/directives.md#identifierlen-より長い名前)）。定数の内容は切り詰めません。切り詰めたプログラムの元の名前での `CALL` や `CANCEL` は拒否します（`UDI080`）。有効な最後のバイトが文字の途中にある語も拒否します。2.1 より前のバージョンにはこの指令がなく、128 バイトを超える名前は拒否します。
- 名前の最大長は規則 `names.length`（文字数）で、パーサーが任意の長さの語を受け付けるため、解析の後で検査します：IBM は 30（「The maximum size of a COBOL user-defined word is 30 bytes」、6.4）、Fujitsu（B1WD-3304-05ENZ0）と 1985 年の規格（IV-5）も 30、Hitachi は 31（拡張仕様編の 24 章、3021-3-605-60）、GnuCOBOL は 63 で、cobc 3.2 で測りました。`-std=ibm`、`mf`、`acu`、`rm`、`gcos`、`mvs`、`bs2000`、`realia` でも同じで、`-std=cobol85` では 30 です。それより長い名前はプログラムの誤りです。Micro Focus では代わりに `IDENTIFIERLEN` が効きます。
- Micro Focus の `ACU-UNDERSCORE`（`DIALECT"ACU"` と `ACU` が設定します）のもとでは、COBOL の語の下線はハイフンです（GUID-EBF6F038）。したがって `WS_A` は `WS-A` で、`WORKING_STORAGE` のような予約語でも同じです。ページは COBOL の語と言っているので、定数と、`EXEC` と `END-EXEC` の間はそのままです。`COPY` の名前も、先に処理されるのでそのままです。設定された所から `NOACU-UNDERSCORE` まで効きます。
- Micro Focus の `ACUCOMMENT`（`DIALECT"ACU"` と `ACU` も設定します）のもとでは、標識領域に `|` のある行は注記行で、自由形式では 1 桁目に `|` のある行です。`$SET` でどこででもオン・オフできます。そのページ（GUID-200F1867、Web 上に Visual COBOL 2.3 から 7.0 のもの。ここでは Enterprise Developer 5.0 から 11.0 と Visual COBOL 5.0 から 11.0 の目次にしかありません）は「lines of code starting with a pipe」とだけ言い、桁を書いていません。ACUCOBOL-GT で `|` があるのはターミナル形式だけで、定数の外のどこででも識別領域、つまり行末までの注記を始めます（8.1.3 の Reference Manual の 2.2.2）。Micro Focus のターミナル形式にはありません（GUID-E09B1605）。ここでは他の注記行と同じく標識領域を取ります。それ以外の場所の `|` は受け付けず、コンパイルに失敗します。
- `REMAINDER"1"`（デフォルト）は「ANSI 85 のアルゴリズム」で剰余を計算し、`REMAINDER"2"` は IBM のコンパイラと同じく、符号付きで十分な桁数を持つ補助商を使います（HRCDRHCDIR96）。`DIVIDE` の規則ではその商は identifier-3 です（HRLHLHPDF80E）。ANSI X3.23-1985 は、それが編集項目のときや `ROUNDED` のときは、identifier-3 と同じ桁数、小数点の位置、符号の有無を持つフィールドに、四捨五入せず切り捨てて入れたものとしています（VI-81）。
  - したがって `"1"` では、`Q PIC 9` の `DIVIDE -7 BY 2 GIVING Q REMAINDER R` は `Q` が 3、`R` が -13、`DIVIDE 100 BY 3` は 3 と 91 になり、`"2"` では -1 と 1 になります。
  - 商のピクチャに `P` があるとき、`"1"` は項目が持てる値を使います。`Q PIC 9(3)PP` の `DIVIDE 1234 BY 7` は、100 による 534 になります（HRLHLHPDF80E）。`ARITHMETIC` は式の途中の結果だけについてのものなので（HRLHLPDF603S005）、関係しません。`"2"` ではどのページも述べていないので、実行の前に拒否します（`UAR025`）。`unguaranteed` では警告を出して 534 になります（[利用ガイド](../../using/other-results.md#商に-p-があるときの剰余)）。
  - これが規則 `run.remainder`（`"stored-quotient"`、`"whole-quotient"`、`REMAINDER"2"` の `"signed-quotient"`：商の全体で、`P` があるときは `UAR025`、または IBM の `"intermediate-field"`：商の全体で、`P` があり `ROUNDED` か編集のときは `UAR026`）で、`ISO1985` は `"stored-quotient"` です。
  - `COMP-5`、`COMP-X`、`TRUNC` なしの `COMP` の商はピクチャより多くの桁を持てるので、`"1"` で `ROUNDED` がなければそのような `DIVIDE` は拒否します。
  - cobc 3.2 は `-std=default`、`ibm`、`mf`、`cobol85` のいずれでも商全体を使い（-7 / 2 を `PIC 9` に入れると `R` は -1）、これまでどおりです。IBM のマニュアルは「identifier-3, the quotient」と書いており（Enterprise COBOL 6.4 Language Reference の DIVIDE、338 ページ）、最後の桁の位置はこれで決まります。`Q PIC 9(3)PP` では 534 です。`Q` にない符号や上位の桁を数えるかどうかは、そこでは open です。HRCDRHCDIR96 が IBM のコンパイラについてそう述べているので、ここでは数えます。-7 / 2 を `PIC 9(3)` に入れると 3、剰余は -1 です。`P` があり、`ROUNDED` を指定するか `Q` が数字編集項目であるとき、商は中間の項目にあり、その小数点の位置をページは述べていません。実行の前に拒否し（`UAR026`）、`unguaranteed` では警告を出して 534 になります。
- デフォルトの `NOIBMCOMP` のもとでは、Micro Focus の `SYNCHRONIZED` は注釈にすぎません：「When NOIBMCOMP is specified, the SYNCHRONIZED clause is treated as documentary only」（HRLHLHPDF40N。Object COBOL 4.1、Net Express 3.0、Server Express 2.0 の lrpdf4 と、Server Express 4.0 SP2 と Net Express 5.0 の lhpdf40n も同じ）。バイト記憶モードでは効果がありません（Server Express 4.0 SP2 の lhclan）。したがって、どの項目にも遊びバイトは入りません。
  - Visual COBOL と Enterprise Developer 3.0 と 4.0 の日本語の HRLHLHPDF40N は逆のことを言い、日本語の HRLHLHCLANU936 はこの句が語記憶モードを「有効にする」と言いますが、英語では「if word-storage mode is enabled」のときに整列します：どちらも誤訳です。
  - `IBMCOMP` は語記憶モードをオンにします：`COMP` と `COMP-5` の項目は桁数によって 2、4、8、16 バイトになり（lhclan の表 5、HRLHLHCLANU935）、`COMP-X` の項目は変わらず（HRLHLHCLANU943）、`SYNC` のある項目はレコードの先頭から数えて大きさと同じ境界に置かれます（「S9(5) ... would be aligned to the next nearest 4-byte boundary」、HRLHLHCLANU936）。そのような項目を含む表は各出現が埋められます。HRLHLHCLANU938 の図のとおりで、16 バイトの出現が 2 と 18 から始まり、レコードは 50 バイトです。
  - `IBMCOMP` は `BINARY (n)`、`COMP (n)`、`COMP-4 (n)`、`COMP-5 (n)` のバイト数を次の語、つまり 2、4、8、16 に引き上げ（HRLHLHPDF40Q、sjz1742952238557）、`SYNC` は 2、4、8 バイトの語に合わせます。8 バイトを超える項目（19 桁以上の `COMP` と `COMP-5` も）の境界を書いたページはないので拒否します（[UDT051](../../unspecified-behaviour.md#登録済みの点)、テスト `ibmcomp_sync_of_16_bytes_is_the_point_udt051_hrlhlhclanu935`）。`NOIBMCOMP` では n バイトのままです（テスト `micro_focus_ibmcomp_raises_given_bytes_hrlhlhpdf40q` と `ibmcomp_raises_given_bytes_hrlhlhpdf40q`）。
  - `IBMCOMP` のもとで `SYNC` のある `POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER`、`INDEX`、`COMP-1`、`COMP-2`、`OBJECT REFERENCE` の項目は不確かで、オフセットを持ちません：ポインターの前には「padding bytes can be generated」（HRLHLHCLANU944、945、GUID-1DBCBAE5）とありますが、何バイトかを書いたページはなく、他のものについては何もありません。
  - `ALIGN"n"` はレベル 01 と 77 の項目をメモリの境界に置くだけなので（HRCDRHCDIR14）、レコードの中のオフセットは変えません。
  - `MFSYNC`（Visual COBOL 11.0 からは `SYNC`）は、`SYNC` のある 2、4、8 バイトの `COMP`、`COMP-X`、`COMP-5` 項目を、その値まで、大きさと同じ境界に置きます：2、4（値がなくても 4）、8 です（HRCDRHCDIR83。このページは Visual COBOL 11.0 にしかありません。デフォルトは `NOMFSYNC`）。他の大きさは書いていないので、`SYNC` のある別の大きさの項目、たとえば 3 バイトの `PIC 9(6) COMP` は拒否します。1 バイトの項目の位置は変わりません。`IBMCOMP` も `COMP` と `COMP-5` を大きさで整列し、それと一致するのは `MFSYNC"8"` だけです。`"2"` と `"4"` は `IBMCOMP` と一緒だと拒否します。
  - `DIALECT"ACU"` が設定する `ACUSYNC` は「SYNC 句の有効性を変更し、ACU プログラムで使われる SYNC 句と一致するように」します：集団項目は、その中で最も厳しい `SYNC` 付き項目の境界に合わせられ、その倍数まで埋められるので、`DOUBLE SYNC` の項目を含む集団は常に 8 バイト境界です（Visual COBOL 11.0 の GUID-363C40C7。これが唯一のページ）。境界は ACUCOBOL-GT のものです。1、2 バイトの 2 進項目は 2 の倍数、3、4 バイトは 4 の倍数、5 から 8 バイトは 8 の倍数に置かれ、ほかの項目は動きません（BKRFRFDATAS046）。指令 `ACU` は `ACUSYNC` を設定して `NOIBMCOMP` をそのままにするので（GUID-338E190E）、`NOIBMCOMP` でも効きます。8 バイトを超える項目、境界が `MFSYNC` の値を超える項目、`OCCURS DEPENDING ON` とそのような項目を持つ集団、境界の上にない項目を再定義するそのような項目は、点 `UDI081` として拒否します（[ガイド](../../using/directives.md#acusync-での-sync)）。
  - `crates/cobaltite-semantics/tests/model.rs` のテスト `micro_focus_sync_is_documentary_by_default`、`micro_focus_sync_with_ibmcomp`、`micro_focus_mfsync_hrcdrhcdir83`、`micro_focus_acusync_guid_363c40c7`、`micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83` が、`SYNC` のある各用途のオフセットと長さを示し、`crates/cobaltite-interp/tests/micro_focus.rs` の `synchronized_items` がそれを実行します。
- Micro Focus のアドレスは、`NOP64` ではその 32 ビット環境と同じく 4 バイト、`P64` では 8 バイトです。`platform = "unix"` なら `P64` がデフォルトです：`POINTER`、`PROCEDURE-POINTER`（「at least 4 bytes」、HRLHLHCLANU945）、手続きポインターである `PROGRAM-POINTER`（HRLHLHPDF40Q）。
  - `OBJECT REFERENCE` は常に 4 バイト（Visual COBOL と Enterprise Developer 4.0 から 11.0 の HRLHLHPDF40Q、Server Express 4.0 SP2 と Net Express 5.0 の lhpdf40q）、`INDEX` は 4 で、8 になるのは `AMODE"64"` のときだけですが（HRLHLHPDF40Q）、`AMODE"64"` は拒否します。
  - `P64` は COBOL システム用に予約され、64 ビット環境のために設定されるもので（HRCDRHCDIR92）、`POINTER` を 8 バイトにし、`PROCEDURE-POINTER` と `PROGRAM-POINTER` も同じです（「with a mainframe dialect or the P64 directive, 8 bytes」、Visual COBOL と Enterprise Developer 8.0 から 11.0 の HRLHLHCLANU945）。`NOP64` は 4 バイトと `RTNCODE-SIZE"4"` に戻します。
  - 64 ビットの UNIX でのデフォルトは `P64` で、ほかに設定がなければ Visual COBOL と Enterprise Developer は 64 ビット モードです。32 ビット モードでのデフォルトは `NOP64` です（[証拠](../../../evidence/micro-focus.md#mf-p64-default)）。
    - [規則ファイル](../../using/copybooks.md#プラットフォームを設定する)に `platform = "unix"` があれば、レベル 16 以降とレベルの指定がないときは、`P64` が指定されたすべての指令の前に置かれます。`NOP64`、`RTNCODE-SIZE`、`XOPEN` はそれに優先します。
    - `platform = "windows"` のときと、レベル 15 以下では、デフォルトは `NOP64` です。
    - `platform` がなければ、アドレスの大きさが現れるところでだけプログラムを拒否します（[ガイド](../../using/directives.md#ポインターと-return-code-の大きさ)）。
  - `P64` は `RTNCODE-SIZE"8"`、つまり 8 バイトの `RETURN-CODE` もすぐに設定します（HRCDRHCDIR92）。Windows でもそうなるかはバージョンによるので、`P64` のプログラムは次のように実行されます。
    - レベル 16 から 19（`MF:LEVEL-16` から `MF:LEVEL-19`）：どのプラットフォームでも。Enterprise Developer 2.1 から 4.0 と Visual COBOL 3.0、4.0 のページ（HRCDRHCDIR92、HRCDRHCDIR5S）はプラットフォームを挙げていません。
    - レベル 20（`MF:LEVEL-20`）以降と `MF` だけのとき：規則が `platform = "unix"` とするとき。Visual COBOL と Enterprise Developer 5.0 から 11.0 の HRCDRHCDIR5S が「UNIX 環境にのみ該当」とするためです。Windows ではこのページと HRCDRHCDIR92 が食い違い、`platform` がなければどちらが成り立つか分かりません。そのようなプログラムはレイアウトを得ますが実行はせず、メッセージは `P64`、二つのページ、`platform` の設定のしかたを示します。
    - レベル 15 以下：実行しません。下の `RTNCODE-SIZE"8"` を参照。
    - `P64` の後の `RTNCODE-SIZE` が大きさを決めれば実行されます。
    - `P64` が設定する他の指令のうち、`FCD3` はもともとデフォルトです。Server Express 2.0 から 5.1 と Enterprise Developer 2.1 から 4.0 で設定する `INTLEVEL"5"` は、レベル 11 から 17 で次のように働きます。
    - レベル 11 から 17 では、`INTLEVEL"4"` 以上で `COMP`、`COMP-5`、`COMP-X` が 38 桁または 16 文字までになります。デフォルトの `"2"` では 18 桁または 8 文字までです（HRCDRHCDIR3T、HRLHLHCLANU943。テスト `micro_focus_intlevel_hrcdrhcdir3t_hrlhlhclanu943`）。
      - `"5"` は `"4"` と同じです。Server Express 4.0 SP2 から 5.1 の cyadir は新しい構文に `INTLEVEL"4"`「以上」を求め、`ARITHMETIC"TRUNC20"` は `"2"` を必要とするので 18 桁を超える項目は使えないとしています。
      - ページは `$SET` での指定を認めず（「$SET: No」）、そのときコンパイラがどうするかも述べていません。4 以上の値は数値の最大桁数を変えるので拒否します。`--directives` で指定してください。それより小さい値と `NOINTLEVEL` は、警告 `PRT003` を出して受け付けます。`P64` や外部で指定した高い値の後では、38 桁までが 18 桁までに戻り、それより長い 2 進項目はその場所で拒否します（テスト `micro_focus_intlevel_not_in_set_hrcdrhcdir3t` と `intlevel_in_set_hrcdrhcdir3t`）。
      - レベル 18 からはどの値も無視され、常に 38 桁までです。2.3 Update 2 まではページが `$SET` での指定を認めないままなので、そこでのどの値も警告 `PRT003` を出して受け付けます（テスト `micro_focus_intlevel_not_in_set_hrcdrhcdir3t` と `intlevel_in_set_hrcdrhcdir3t`）。
    - テスト：`crates/cobaltite-rules/src/options.rs` の `micro_focus_run_time_directives` と、下の `RTNCODE-SIZE"8"` のテスト。
  - `COBOL370` は `PROCEDURE-POINTER` と `PROGRAM-POINTER` を 8 バイトにし（「controls whether 4 or 8 bytes are allocated」、HRLHLHPDF40Q。Server Express 4.0 SP2 と Net Express 5.0 の lhclan、Enterprise Developer 2.1 の HRLHLHCLANU945）、`NOCOBOL370` が元に戻します。
  - 8.0 から 11.0 の HRLHLHCLANU945 は「mainframe dialect」がどれかを書いていません。2.1 から 7.0 では「the COBOL370 directive」です。ここでは COBOL/370 以降の IBM の方言と解します。Micro Focus が COBOL/370 と VS COBOL II を区別するのは手続きポインターの長さだけで、前者は 8 バイトだからです（HRLHLHNOTN）。そのため、`NOCOBOL370` を設定する `DIALECT"ENTCOBOL"`、`"MVS"`、`"OS390"` は 8.0（レベル 22）から 8 バイト、それより前は 4 バイトです。`"COBOL370"` から `"COBOL372"` は、設定する `COBOL370` により 8 バイトです。`"OSVS"`、`"DOSVS"`、`"VSC21"` から `"VSC24"` は 4 バイトのままです。シーメンスのメインフレームの `"BS2000"` は決めていません。`"OSVS"`、`"DOSVS"`、`"VSC21"`、`"VSC22"`、`"MVS"`、`"BS2000"` は、設定する他の指令のために拒否します。
  - `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER` の大きさを書いたマニュアルはここにありません（`THREAD-POINTER` はアドレスと同じ長さです。注 ⁶）（調べたもの：Object COBOL 4.1、Server Express 2.0 と 4.0 SP2、Net Express 3.0 と 5.0、Visual COBOL と Enterprise Developer 3.0 から 11.0 の言語リファレンス。Web でこれらの名前と「Micro Focus」「bytes」、また「P64」と「pointer」で検索。Web 上の新しい HRLHLHCLANU945 は、ポインターと手続きポインターを 32 ビットで 4 バイト、64 ビットで 8 バイトとし、上のものについては何も書いていません）。したがって、それらの項目を持つプログラムは実行されず、`check` は `uncertain` と報告します。
  - `crates/cobaltite-semantics/tests/model.rs` のテスト `micro_focus_64_bits` と `micro_focus_cobol370_procedure_pointers`、`crates/cobaltite-rules/src/options.rs` の `micro_focus_run_time_directives` がこれらを固定しています。
- Micro Focus の `COMP2"DECIMAL"`（`DIALECT"ACU"` と `DIALECT"RM"` が設定します）のもとでは、`COMP-2` 項目は 1 バイトに 1 桁を持ち、符号付きならその後に符号のバイトがあります。ACUCOBOL-GT の動作です（GUID-01D331BD、Visual COBOL 8.0。規則 `storage.comp-2 = "decimal"`）。デフォルトの `COMP2"FLOAT"` のもとでは 8 バイトの浮動小数点項目です。
  - そのページは符号がどのバイトかを書いていません。ACUCOBOL-GT では負なら x'0D'、正ならデフォルトの `-Dca` で x'0B'、`-Dcb`、`-Dci`、`-Dcm`、`-Dcn`、`-Dcr` で x'0C' です（8.1.3 の Reference Manual の 5-70。デフォルトは Visual COBOL 8.0 の GUID-B64330E4）。
  - これらのオプションは Micro Focus の `SIGN` の値です：そのページ（HRCDRHCDIR61）は `acu`、`mbp`、`ncr`、`realia`、`vax` について GUID-B64330E4 がオプションについて書くのと同じことを書き、`mbp` では MBP COBOL に COMP-2 がないと言っているので、`SIGN` はこれらの項目に効きます。したがって `DIALECT"ACU"` が設定する `SIGN"ACU"` では x'0B'、それ以外では x'0C' です。`SIGN"VAX"` では、その表に `-Dcv` がないため、これらの項目は拒否します。読むときは x'0D' だけが負です。
  - ACUCOBOL-GT は `SYNC` で 2 進項目だけを整列するので（5.7.1.11）、これらは 1 バイト境界です。
- Micro Focus の `LOCALSOURCEFORMAT`（`ACU` と `DIALECT"ACU"` が設定します。GUID-338E190E）のもとでは、COPY 原文で設定した `SOURCEFORMAT` はその終わりで終わり、それを複写するソースの形式に戻ります（GUID-7E443122、Visual COBOL 8.0、日本語版。最初の本のダウンロードではこのページが漏れていました）。デフォルトは `NOLOCALSOURCEFORMAT` なので、それがなければ COPY 原文で設定した形式はその後も続きます。`$SET` でどこででもオン・オフできます。他の方言は、形式が COPY 原文とともに終わる規格の規則のままです。
- Micro Focus の `ACU` は `DIALECT"ACU"` と `ACUOPT` が設定し、`ACUSYNC`、`ACUCOMMENT`、`ACU-UNDERSCORE`、`LOCALSOURCEFORMAT`、`MFSYNC"8"`、`ALIGN"8 OPT"`、`COMP-5"1"`、`COMP-6"3"`、`DISPLAY"CRT"`、`IDENTIFIERLEN"62"`、`NOMFCOMMENT`、`NORESEQ`、`SIGN"ACU"`、`TRUNC"ACU"` を設定し（Visual COBOL 8.0 の GUID-338E190E）、その章にある ACUCOBOL-GT の拡張を許します（GUID-E09B1605）。そのうち：
  - 表の中の項目の `LENGTH OF` には添字が要らず、自身の添字のない表の `LENGTH OF` は表全体で、12 バイトの 20 回の出現なら 240 です。手続き部でもレベル 78 の定数でも同じです。
  - `H"..."` は `X"..."` と同じです。
  - `B#`、`O#`、`X#`、`H#` は 2 進、8 進、16 進で数を書き、最大 4294967295 です。「符号なしの Long 型整数」になり、それが「ほとんどの場合」32 ビットだからです（それより大きいものは拒否）。`DISPLAY` は 10 進の数字で表示します。
  - これがあると手続き部の浮動小数点リテラルは拒否されます。`USAGE DOUBLE` として保管され（ACUCOBOL-GT 8.1.3 のマニュアルの 2.1.2.1、2-5 ページも同じ）、その値は `0.3E0` のように 10 進の値と違いうるからです。
  - `ACCEPT FROM CENTURY-DATE`、`ACCEPT FROM ENVIRONMENT`、`SET ENVIRONMENT` などその章の他の拡張は拒否されます。
  - `ACU` の後の `NOACU` は拒否されます。ページがどの指令を戻すか書いていないからです。
- `FP-ROUNDING"COBOL370"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"OSVS"`、`"VSC2"` では、算術文の送り出し側項目のどれかが浮動小数点数なら受け取り側項目はすべて四捨五入され、`"OSVS"` 以外では受け取り側項目のどれかが浮動小数点数のときもそうなります（HRCDRHCDIR8R）。デフォルトの `NOFP-ROUNDING` と `FP-ROUNDING"ISO2002"` は `ROUNDED` があるときだけ四捨五入します。Micro Focus では `COMP-1` と `COMP-2` の項目での計算は既定では拒否します（点 `UAR001`）。ただし、式がそのような項目 1 つだけの `COMPUTE` と、[ページをどう読んでも同じ結果が入る](../../unspecified-behaviour.md)受け取り側項目は別です。そのような送り出し側項目でも受け取り側項目は四捨五入され、浮動小数点数の受け取り側項目はどの場合も四捨五入されます（HRLHLHDPF60R）。`"OSVS"` 以外では、そのような受け取り側項目は固定小数点の受け取り側項目も四捨五入させます。`F COMP-1` で `COMPUTE N F = 7.7 + 1` は、`"VSC2"` なら `N` が 9、`"OSVS"` か指定なしなら 8 になります（ページのもう一つの例）。浮動小数点リテラルでは、これらの値で `COMPUTE N = +7.6E0` で `N PIC 999` はページの例のとおり 8 に、なければ 7 になります。`ON SIZE ERROR` の文の中のリテラルは数えません。そのとき `DIVIDE` の剰余が四捨五入されるかどうかはページに書かれていないので、そのようなリテラルを持つ `REMAINDER` は拒否します。
  - `"COBOL370"` は 5.0 から、その前の名前 `"COB370"` はレベル 11 から 4.0 まで、`"ISO2002"` は 2.2 Update 2 から、`"ENTCOBOL"`、`"MVS"`、`"OS390"` はレベル 12 から受け付けます。それ以外では拒否します（[対処](../../using/directives.md#後のバージョンで加わった値)。テスト `fp_rounding_by_release_hrcdrhcdir8r`）。
- `DE-EDIT"1"` では、数字編集項目を数字項目や別の数字編集項目に転記するとき、その数字をそのまま符号なしの整数として扱います。`PIC 909V99` の `30456` は 30456 で、既定の `"2"` では 34.56 です（HRCDRHCDIR2K）。ページが述べているのは、内容がすべて数字の場合だけです。`SCREEN SECTION` の `FROM` と `USING` も同じです（HRLHLHPDF50C）。画面の編集項目を `ACCEPT` で数字項目に入れることは、何が入力されるか分からないため拒否します（HRLHLHPDF501、`UDI033`）。
  - 先頭の空白のようなほかの内容では、その `MOVE` でプログラムが止まります。`ZZ9.99` のように必ずほかの文字を含む PICTURE は、実行前に拒否します（点 `UDI033`。どのレベルでも受け入れられません）。38 文字を超える項目と、`GOBACK`、`EXIT PROGRAM`、`STOP RUN` の `GIVING` や `RETURNING` の後の編集項目も同じです。
  - 数字でない受け取り側項目には、内容にかかわらず文字がそのまま入ります。
  - テスト：`directive_cases`（`apps/cobaltite-cli/tests/directive_cases.rs`）、`de_edit_1_with_other_characters_udi033_hrcdrhcdir2k`（`crates/cobaltite-interp/tests/micro_focus_defaults.rs`）。
- `ODOOSVS` は拒否し、それを設定する方言（`OSVS`、`DOSVS`）も拒否します。これは、可変長の表を含む集団の長さと、そのような表に続く項目の位置を、参照したときではなく `OCCURS DEPENDING ON` の目的語が変更されたときに求めるようにします（Visual COBOL 11.0 の HRCDRHCDIR8Z、Object COBOL 4.1 と Server Express 2.0 の cyadir）。これらも、Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 の lrpdf4 も、OS/VS COBOL は目的語の現在の値を常に使ったとする Enterprise COBOL 6.4 の Migration Guide（76 ページ）も、どの変更が数えられるのか（集団への `MOVE`、`REDEFINES` を通したもの、`READ`、呼び出したプログラムによるもの）、最初の変更の前の長さが何かを書いていません。ここにある Enterprise Developer 3.0 から 11.0 と Visual COBOL 3.0 から 10.0 には、`OCCURS` のページ（HRLHLHPDF40F）の一行と `DIALECT` の一覧しかありません。
- IBM の方言が設定する `RTNCODE-SIZE"2"` は `RETURN-CODE` を `PIC S9(4) COMP` に、`"4"`（`NOP64` でのデフォルト）は `PIC S9(9) COMP` にします（HRCDRHCDIR5S）。`"8"` は 8 バイトの `PIC S9(18) COMP` にします（Enterprise Developer 2.1 から 11.0 と Visual COBOL 3.0 から 11.0 の同じページ）。インタープリター、コンパイルしたプログラム、Java のいずれでも実行し、Java では `long` です。`RTNCODE-SIZE"2"` と `TRUNC` では 4 桁を、`TRUNC` なしでは 2 バイトに入る値を保持します。`RETURNING` のないプログラムは、システム領域に残した値を呼び出したプログラムに渡すので、`RETURN-CODE` の大きさが異なる二つのプログラムの間の `CALL` は拒否します。そのときバイトの一部が未定義になるか失われるためです。
  - `P64` がなければシステム領域はアドレスと同じく 4 バイトです（HRLHLHPDF804）。8 バイトの `RETURN-CODE` は、そこを 4 バイトの `COMP-5` への `MOVE` として戻るので、上位のバイトは切り捨てられます。
  - レベル 15 以下では `RTNCODE-SIZE"8"` を拒否します。ここにある指令の本はそれを `PIC S9(16) COMP` とするか（Server Express 2.0、2.2 SP1、4.0 SP2 の cyadir）、持たず（Object COBOL 4.1、Server Express 1.0）、レベル 13 から 15 の本はここにありません。
  - Java はインタープリターと同じく、`RETURN-CODE` の大きさが異なるプログラムの間の `CALL` や `INVOKE` を、実行したときに拒否します。実行されない呼び出しは実行を止めません。
  - システムが 8 バイトから何を受け取るか：[semantic-rules.md](../../execution/semantic-rules.md) の実行ステータスを参照。
  - テスト：`crates/cobaltite-interp/tests/micro_focus.rs` と `crates/cobaltite-java/tests/micro_focus.rs` の `return_code_of_eight_bytes_hrcdrhcdir5s`、後者の `return_codes_of_other_sizes_hrcdrhcdir5s`、`apps/cobaltite-cli/tests/compile` の `return-code-8-mf` と `return-code-8-area-4-mf`。
- Micro Focus の `RTNCODE-TYPE"COMP5"`（Visual COBOL 11.0 の GUID-A34A0AD2）は、`RETURN-CODE` を `RTNCODE-SIZE` が示す大きさの `COMP-5` にします。そのため `RTNCODE-SIZE"2"` では、`TRUNC` があっても 2 バイトに入る値を保持します。`"COMP"` がデフォルトです。`RETURN-CODE` を `BY REFERENCE` で受け取るプログラムにはそのバイトが見えます。`"COMP"` では最上位バイトが先頭、`"COMP5"` では機械の順です（[対処](../../using/directive-results.md#引数としての-return-code)）。ページはネイティブ COBOL だけのものとしているので、Java は `"COMP5"` を拒否します。
- Micro Focus の `SORT-RETURN` は、`RETURN-CODE` の大きさにかかわらず `PIC S9(4) COMP` です。`TRUNC` では 4 桁を、`TRUNC` なしでは 2 バイトに入る値を保持します。インタプリタでもコンパイルしたプログラムでも同じで、Java は `SORT-RETURN` を拒否します。
  - 出典：Visual COBOL 3.0 から 11.0 と Enterprise Developer 2.1 から 11.0 の HRLHLHCLANU020、Net Express 3.0 から 4.0、Mainframe Express 2.5 SP1 と 3.0、Object COBOL 4.1 の lrclan。
  - このページの注 5（`XOPEN`、`RTNCODE-SIZE`、`RTNCODE-TYPE`）は `RETURN-CODE` だけのものです。
  - テスト：`crates/cobaltite-interp/tests/micro_focus.rs` の `sort_return_is_s9_4_comp_hrlhlhclanu020` と、`apps/cobaltite-cli/tests/compile` の `sort-return-mf`。
- `TRUNCCOPY` は `COPY` のコピーブック名をその長さ（8 から 255）に切り詰めます（Visual COBOL 11.0 の HRCDRHCDIR9A、Object COBOL 4.1 の cyadir）。IBM の方言は `TRUNCCOPY"8"` を、その他はデフォルトの `NOTRUNCCOPY` を設定します。フォルダーと拡張子を含みうるリテラルも切り詰めるかどうかはページに書かれていないので、それより長いリテラルを持つ `COPY` は拒否します。Object COBOL 4.1 は `++INCLUDE` の名前も切り詰めます。これは `TRUNCINC` が行います（`LIBRARIAN` と `PANVALET` を参照）。
- `OLDCOPY` は、`01 name COPY member` または `77 name COPY member` の記述項全体を、コピーブックの最初の記述項で置き換えます。名前は `COPY` の前のものです（HRCDRHCDIR90、Visual COBOL 12.0 の cmh1742952254017 とその例 zzo1742953059363。IBM GC26-3857-3 の 408 から 409 ページ、GC28-6394-6 の 314 から 315 ページ）。どの `$SET` にも書け、その後の `COPY` 文に効きます。既定値は `NOOLDCOPY` で、レベル 12 からはどの `DIALECT` でも同じです。
  - ほかの場所の `COPY` は、これがないときと同じです。終止符の後、`SELECT`、`FD`、`SD`、`RD` の中、段落の中です。
  - 結果をページが述べていないので拒否するもの（`UDI031`）：ほかのレベルの記述項、`REDEFINES` のあるもの、名前のないもの、名前のほかにも何かあるもの、画面節のもの、そしてこのような記述項で始まらないコピーブック。報告書集団はまだ行いません。
  - 各メッセージと書き方：[1968 年の規格の COPY](../../using/copybooks.md#1968-年の規格の-copyoldcopy)。
- `COPYEXT` は、拡張子のない名前に対して `COPY` が順に試す拡張子を指定し、試すのはそれだけです。`""` は拡張子なしを表します（Visual COBOL 11.0 の HRCDRHCDIR27）。拡張子のある名前はそのファイルの名前です。
  - 既定値は Windows では `"cbl,CPY"`、UNIX では `",cbl,cpy"` なので、規則の `platform` から取ります（semantic-rules.md を参照）。それがなければ、たとえば 1 つのフォルダーに `BARE` と `BARE.cpy` があるときのように、両者が別のファイルを取る場合はそのコピーブックを拒否します。
  - `DIALECT` の各方言がこれを設定します：`MF` は `"cbl,CPY,"`（HRCDRHCDIRB7）、IBM の方言は `"CPY,CBL"` です。
  - フォルダーはこれまでと同じで、メイン プログラムのフォルダー（コピーブックがコピーするコピーブックでも同じで、それをコピーするコピーブックのフォルダーではありません）、次にコピーブックのフォルダーです（HHBUCHCOMP0D；Server Express 4.0 SP2 のコンパイラの章 cycomp の 6.6.1「検索順序」）。次の拡張子と次のフォルダーのどちらが先かはどちらのページにも書かれていないので、2 つの順序が別のファイルを取る場合はそのコピーブックを拒否します。
  - OpenESQL の `EXEC SQL INCLUDE` は「COBOL の COPY と同じ」なので（HRDBRHESQL0J）、`COPY` と同じように探します。
  - ほかの方言はまったく同じ名前を先に、次に任意のコピーブックの拡張子を取ります。
- Micro Focus の `SAA`（HRCDRHCDIR97）は、予約語の表がそのレベルに割り当てている語（HRLHLHARES01U005）、たとえば `FORMAT` や `TRANSACTION` を予約します。レベルがなければ `SAA"2"` です。ほかに設定する `DBSPACE` と `DBCS"2"` は DBCS 項目にしか効かず、DBCS 項目は拒否されます。
- `NORM` は `COMP-6"2"`、`SEQUENTIAL"RECORD"`、`TRUNC"ANSI"`、`NOOLDINDEX`、`OPTIONAL-FILE`、`NORETRYLOCK`、`ALIGN"8 OPT"` を設定します（HRCDRHCDIR5R）。ただし方言のページの中では設定しません。そのページは最終的な設定を示しているからです：`ANS85` のページでは `NORM` の前に `NOOPTIONAL-FILE` があります。
- `NOANS85` と `ANS85"SYNTAX"` も拒否します。これらは ANSI'74 のファイル状態を返しますが（HRCDRHCDIR18、Server Express 2.0 の fhmisc）、ANSI'85 で別の状態を持つ条件について、マニュアルが示しているのはわずかだからです：ファイルがないときの 9/013（fhmisc）と、04、05、07 に対する 00（Server Express 2.0 の emfsta）だけで、14 と 35 から 49 は示されていません。`NOANS85` を設定する `DIALECT"ISO2002"` も同じ理由で拒否します。
  - `NOANS85` はほかに 3 つのことを変えますが、これもどのページにも説明がありません：`ALPHABETIC` のテストは小文字を英字としない、`PERFORM` は制御変数を ANSI'74 の順序で設定する、可変長の集団項目への転記はその最大の長さを使わない（HRCDRHCDIR18。Object COBOL 4.1 と Server Express 1.0 から 4.0 SP2 の cyadir も同じ）。
  - `DIALECT"BS2000"` が設定する指令 `ISO2002` も拒否します：そのページ（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR3V。Server Express 4.0 SP2 の cyadir には名前しかない）は、ISO2002 がファイル状態に加える値と、`PROCEDURE DIVISION` と `CALL` の `RETURNING` の動作を挙げるだけで説明せず、言語リファレンスも ISO2002 の構文に印を付けているだけです。
  - 調べ直しましたが、それ以上は見つかりませんでした：記録は [evidence.md](../../evidence/micro-focus.md#mf-noans85-iso2002) にあります。
- Micro Focus の `RM`（HRCDRHCDIR5R）は `COMP-6"1"`、`DISPLAY"CRT"`、`SEQUENTIAL"LINE"`、`NOTRUNC`、`OLDINDEX`、`NOOPTIONAL-FILE`、`RETRYLOCK`、`ALIGN"2 FIXED"` を設定し、符号付きの数値項目の符号は末尾で分離します。
  - `RM"ANSI"` は同じものを設定しますが、`SEQUENTIAL"RECORD"` で、`DISPLAY"CRT"` は設定せず、符号は末尾で分離しません。`NORM` はそれ以前の符号に戻します。
  - `SEQUENTIAL"LINE"` は、編成が順のファイル（明示の有無を問わない）を行順ファイルにします（HRCDRHCDIR5X）。`ORGANIZATION RECORD SEQUENTIAL` はレコード順のままです。指令が効くのは "without the qualifier LINE or RECORD" のときだけだからです（Net Express 3.0 の fhdfed）。`SEQUENTIAL"ADVANCING"` でも同じです。
  - `ORGANIZATION BINARY SEQUENTIAL` は、`RM"ANSI"` では行順（HRLHLHDRMF01U904）、`RM` と `SEQUENTIAL"LINE"` ではレコード順です（COBOL for UNIX 5.0 の compatibility-guide-102）。`SEQUENTIAL"ADVANCING"` では点 `UFI054` です。
  - `OLDINDEX` では指標と `USAGE INDEX` 項目は 2 バイトで、符号なしの 2 進の添え字で最大 65535 です。それより長い表の指標は拒否します（HRCDRHCDIR4P）。
  - `RETRYLOCK` では、`READ` がロックされたレコードを待ちます。[Micro Focus のレコードのロック](execution.md#micro-focus-のレコードのロック)を参照。
  - `RM` は、ロックの構文がない各ファイルに `LOCK MODE IS AUTOMATIC` を想定します。2 つのファイルが 1 つのパスを開くときに意味を持ちます。[Micro Focus の LOCK MODE と SHARING](execution.md#micro-focus-の-lock-mode-と-sharing)を参照。
  - RM/COBOL の章（Net Express 5.0 の lhdrmf01、Visual COBOL 11.0 の HRLHLHDRMF01）は `RM` についてさらに次を述べています：文字を `USAGE DISPLAY` の数値項目に `MOVE` すると、右詰めで入り、左は空白で埋まります（HRLHLHDRMF01U917、Visual COBOL 8.0 の BKCGCGRMCIS002F002）。ほかの数値項目へは拒否します。ページは `DISPLAY` しか示していないからです。
  - `RM`（`RM"ANSI"` ではなく）では、`EXIT PROGRAM` は呼んだプログラムに戻るとき、このプログラムが開いているファイルを閉じます（HRLHLHDRMF01U912）。`EXTERNAL` ファイルのあるプログラムでは拒否します。ページがそれを閉じるかどうかを述べていないからです。
  - 添え字は検査されませんが（HRLHLHDRMF01U913）、ここでは範囲外の添え字はいずれにせよプログラムを終わらせるので、何も変わりません。データ部の非数字定数は 2047 文字まで書けますが、`RM` がなくても受け付けます。
  - どちらでも `FILE STATUS` は 2.3 からは元の状態のままで、2.2 Update 2 までは拒否します：Net Express 5.0 と Enterprise Developer 2.1 から 2.2 Update 2 は `RM` で状態を RM/COBOL のものに対応させます（lhdrmf01、2.1 と 2.2 Update 2 の HRLHLHDRMF01U923）が、その表（Server Express 1.0 と 2.0 の fhscod）は `rmstat` を指定した `CONVERTSTATUS` のためのもので、それには `NOANS85` が必要です（fhcnfg）。2.3 から 11.0 の同じページは `FILETYPE"21"`（`DIALECT"RM"` が設定）でそれを示し、ほかの方言では `COBFSTATCONV` か `CONVERTSTATUS` を通してだけです（HRLHLHDRMF01U923、BKCGCGRMSCS003）。そのため `RM` だけでは状態は変わらず、ファイルがなければ 35 です。`FILETYPE"21"` ではどのファイルの状態も RM/COBOL の状態になります（[rm-files.md](../../using/rm-files.md)）。
  - `RM"BEEP"` は拒否します。ページが `RM"ANSI"` も設定するかどうかを述べていないからです。
  - `DIALECT"RM"` のあるプログラムは実行しません。Enterprise Developer と Visual COBOL の 2.3 Update 1 より前（したがって Server Express と Net Express でも）は、`DIALECT` の値ではありません。2.1 ～ 2.3 のリストに RM はなく（HRCDRHCDIR2P）、そのページは 2.3 Update 1 で現れました（GUID-FFB75D4D）。
    - 2.3 Update 1 では、そのリストの `COMP"UNPACKED"` を拒否します。`COMP` のページにパラメータがないからです（HRCDRHCDIR1Z）。
    - 2.3 Update 2 以降は、`FILETYPE"21"`（HRCDRHCDIR37）を含むそのリストを設定します。そのうえでプログラムは実行の前に拒否します。この方言が変えるほかの動作をここで全部は実装していないからです（sjz1742952238557）：約 45 の動作、たとえば数字だけの定数と符号なしの `USAGE DISPLAY` 数値項目の比較、RM/COBOL の `ACCEPT` と `DISPLAY` およびその画面文。
  - そのリストは、2.3 Update 1 と 2 では `ALIGN"4"` を含み `NOFASTINIT` を含まない 26 の指令（GUID-FFB75D4D）、3.0 ～ 12.0 では `ALIGN"4 FIXED"` と `NOFASTINIT` を含む 27 の指令です（GUID-FFB75D4D、byc1742952256386）。リストの `RM"ANSI"` はそれ自体だけを設定し、`RM"ANSI"` を直接設定したときの指令は伴いません（HRCDRHCDIR5R）。
  - ページがリストのほかに挙げる内容のうち、記憶形式は実装しています（次の項目）。`CALL` の `GIVING` と `RETURNING` の後の任意の型の項目は、リストの呼び出し規則 1024 によって実装しています（[execution.md](execution.md#the-call-convention-1024)）。すべてのファイルに設定する `LOCK MODE IS AUTOMATIC` も、`RM` と同じく実装し、2 つのファイルが 1 つのパスを開くときに意味を持ちます。
  - `DIALECT"RM"` のさらに多くの動作を実装しています（sjz1742952238557）。残りがまだなので、この方言では実行しません：
    - RM/COBOL の装置型 `SORT-WORK`、`CARD-PUNCH`、`CARD-READER`、`CASSETTE`、`DISC` と、文字が 1 つ多い `PRINTER` の装置型（`PRINTER1`、`PRINTERA`、`PRINTER?`）を `PRINTER` として扱います。ファイル名の前の語は `PRINTER` と同じく無視され、ファイル名がなければファイルは `SELECT` の名前になります（RM/COBOL Language Reference 12、79 ページ。`PRINTER?` はその User's Guide の既定の `DEFINE-DEVICE` 表、342 ページ）；
    - 索引ファイルの `RECORD KEY`、`ALTERNATE RECORD KEY`、`READ ... KEY`、`START ... KEY` のキー名は、ファイル名が最後の修飾子でなければ、ファイル名で暗黙に修飾されます。キーの添え字の名前と `START` の `RELATIVE KEY` は修飾しません（rdi1742952335634、sxw1742952255288、xha1742952401834。RM/COBOL Language Reference 12、86、380、416 ページ）。`DIALECT"ACU"` と RM/COBOL 自身も同じです；
    - `CRT STATUS`、`CURSOR`、`RELATIVE KEY`、`FILE STATUS`、`PADDING CHARACTER`、`LINAGE`、`RECORD ... DEPENDING ON`、`OCCURS ... DEPENDING ON`、`VALUE OF LABEL` のデータ名が修飾されておらずデータ部に定義されていなければ、RM/COBOL Language Reference（12、69、70、78、79、81、83、88、105、107、120 ページ）のとおり作業場所節に項目を仮定し、警告 `NAM002` を出します。`ASSIGN` は Micro Focus の項目（`PIC X(255)`）のままで、RM/COBOL の `ASSIGN` のデータ名は `PIC X(256)` も仮定します（79、88 ページ）；
    - 手続き名はデータ名と同じにできます（HRLHLHDRMF01U920）。従属項目のない集団項目は長さ 0 で、警告 `DAT011` を出し（COBCH0217、COBCH0256。sjz1742952238557）、この方言がなければ誤りで、RM/COBOL でも誤りです（RM/COBOL にそのページはなく、105 ページはレコードだけを述べます）；
    - 整数項目または整数リテラルを伴う `STOP RUN` はそれで `RETURN-CODE` を設定します（HRLHLHDRMF01U922。RM/COBOL Language Reference 12、424 ページ）。文字を `USAGE DISPLAY` の数値項目に `MOVE` すると右詰めで入り（HRLHLHDRMF01U917）、指標項目は 4 バイトです（HRLHLHDRMF01U914。`RM` では 2 バイト）。範囲外の添え字はいずれにせよプログラムを終わらせます（HRLHLHDRMF01U913）。
    - キーの暗黙の修飾、仮定するデータ名（`ASSIGN` は `PIC X(256)`）、装置型 `SORT-WORK`、`CARD-PUNCH`、`CARD-READER`、`CASSETTE`、`DISC`、`PRINTER`、`PRINTER-1`（文字が 1 つ多い `PRINTER` はなく、ファイル・アクセス名 `"PRINTER?"` は既定の `DEFINE-DEVICE` 表で対応づけられます。User's Guide 342 ページ）、`ASSIGN` の限定されたデータ名（80 ページ）、および `USAGE DISPLAY` の整数を伴う `STOP RUN`（424 ページ）は RM/COBOL 自身（`--dialect RM`）にもありますが、警告は出しません。
    - これらはそれぞれ規則で、規則ファイルで設定できます：`names.assign-devices`、`names.implicit-items`、`names.keys-qualified-by-file`、`storage.empty-groups`、`storage.binary.group-bytes`、`types.stop-run-number`。`DIALECT"RM"` は最初の五つを、`DIALECT"ACU"` は三つ目を設定し、その後の別の `DIALECT` は元に戻します。テスト：`what_rm_has_of_its_own_sjz1742952238557_rdi1742952335634` と `micro_focus_dialect_rm_by_version`（options.rs）、いずれも cobaltite-rules。
    - `USAGE INDEX`、`POINTER`、`COMP-1`（`COMP1"BINARY"` では 2 バイト）の集団項目の中で自分の句を持たない項目は、その集団項目の用途を持ち（RM/COBOL Language Reference 12、141、145 ページ）、空の集団項目ではありません。レベル 77 の項目も空の集団項目ではなく、`PICTURE` がなければ誤りのままです。テスト：`dialect_rm_items_with_the_usage_of_their_group_are_no_empty_groups_sjz1742952238557_lrm_p141_p145`、`dialect_rm_level_77_is_no_empty_group_sjz1742952238557`、`comp_1_of_a_group_is_that_of_its_items_lrm_p141_p142`（cobaltite-semantics）。
    - テスト：`dialect_rm_device_types_sjz1742952238557`、`dialect_rm_assign_device_words_are_no_data_names_sjz1742952238557`、`dialect_rm_keys_qualified_by_file_rdi1742952335634_sxw1742952255288_xha1742952401834`、`key_qualification_indexed_only_and_no_subscripts_rdi1742952335634_sxw1742952255288_xha1742952401834`、`dialect_rm_implicit_data_names_sjz1742952238557`、`rm_language_implicit_data_names_lrm_p120`、`dialect_rm_empty_group_sjz1742952238557`、`procedure_name_same_as_data_name_hrlhlhdrmf01u920`（cobaltite-semantics）、`stop_run_with_an_integer_hrlhlhdrmf01u922`（micro_focus と rm_cobol）、`assigned_devices_and_implicit_assign_name_lrm_p79_p80`、`subscripts_out_of_range_hrlhlhdrmf01u913`、`implicit_data_name_occurs_depending_on_lrm_p120`、`stop_run_integer_and_printer_device_hrlhlhdrmf01u922_lrm_p79`（cobaltite-java）。
  - その `IBMCOMP` は "only the subset of flags that cause word-storage mode for binary items in the same manner as RM/COBOL" だけを設定し（GUID-FFB75D4D、byc1742952256386）、RM/COBOL の記憶形式として実装しています。この方言のあるプログラムは実行しないので、テストはこの記憶形式を規則ファイルから取り、そのファイルをリストの設定内容と比べるテストがあります。
    - 2 進項目は 1 ～ 4 桁で 2 バイト、5 ～ 9 桁で 4 バイト、10 ～ 18 桁で 8 バイト、19 ～ 30 桁で 16 バイトです（Language Reference 12 の 143 ページ）。`BINARY (n)` は n バイト（1 ～ 16）のままで、単独の `IBMCOMP` はこれを引き上げます（sjz1742952238557）。
    - 集団項目の n は、その中で `USAGE` 句のない項目のためのもので（HRLHLHDRMF01U909）、この方言の後に `IBMCOMP` があっても同じです。この方言がなければ、2 進項目すべてに及びます（HRLHLHPDF40Q）。テスト `dialect_rm_and_the_number_of_a_group_hrlhlhdrmf01u909`。
    - `SYNCHRONIZED` 付きの項目は、どの用途でも偶数バイトから始まります。長さが奇数なら後ろに、`RIGHT` では前に、FILLER が 1 バイト入ります。`INDEX` は句がなくても同じです（sjz1742952238557、139–140、145 ページ）。`RIGHT` のある項目の再定義はそのバイトから始まります（139 ページ）。Java はそのような再定義を拒否します。
    - 拒否するもの：集団項目へのこの句（139 ページ）。FILLER バイトの位置を書いたページがない四つの配置（[UDT050](../../unspecified-behaviour.md#登録済みの点)）。`SYNCHRONIZED` と `OCCURS` の両方がある奇数長の項目と、`RIGHT` のある奇数長のレコードの再定義（ページは述べていますが、Cobaltite は実装していません。`check` はこの二つを問題ではなく不確かなものとして報告します）。
    - この方言の後に指定した `IBMCOMP` や `NOIBMCOMP` はそれぞれの記憶形式を設定します。後に `MFSYNC` を指定すると、両者がどう組み合わさるかを書いたページがないので、`SYNC` 付きの項目は不確かです。
    - テスト：`micro_focus_dialect_rm_binary_sizes_sjz1742952238557`、`micro_focus_dialect_rm_sync_on_even_bytes_sjz1742952238557`、`dialect_rm_storage_sjz1742952238557`（run と Java）、`dialect_rm_sync_filler_is_the_point_udt050_sjz1742952238557`、`dialect_rm_sync_refused_sjz1742952238557`、`layout_of_dialect_rm_sjz1742952238557`（グラフ）、および `tests/compile` の `dialect-rm-storage-mf`（ネイティブ）。
  - テスト：`micro_focus_dialect_rm_by_version`（options.rs）、`dialect_rm_by_version_guid_ffb75d4d_sjz1742952238557`（cobaltite-interp）、`dialect_rm_refused_guid_ffb75d4d_sjz1742952238557`（cobaltite-java。翻訳の前に拒否します）。
  - `FILETYPE"21"`（HRCDRHCDIR37）は 2.2 Update 2 から受け付けます（[execution.md](execution.md#micro-focus-のファイル-ハンドラー構成)）。テスト：`filetype_sets_idxformat_hrcdrhcdir37_nip1742952235334`（options.rs）、`filetype_21_leaves_other_than_indexed_files_guid_8f9acee9_guid_d5474b13`、`filetype_21_for_the_open_of_an_indexed_file_nip1742952235334_hrcdrhcdir37`、`file_status_with_filetype_21_bkcgcgrmscs003_uxs1742952241456`、`filetype_in_a_program_hrcdrhcdir37`（cobaltite-interp）、`filetype_21_guid_8f9acee9_nip1742952235334_bkcgcgrmscs003`（cobaltite-java）、`filetype_21_when_compiling_as_run_does_nip1742952235334_bkcgcgrmscs003`、`filetype-21-mf`、`filetype-0-extfh-mf`（cobaltite-cli のコンパイル テスト）。
- Visual COBOL 11.0 の指令のアルファベット順一覧（HRCDRHCDIR0W）の残り 111 の指令は、これまで理由なしに拒否していましたが、それぞれのページから扱いを決めました（options.rs のテスト `micro_focus_rest_of_the_list` がそれぞれを固定し、既定値は受け付けます）。
  - 実装したもの：`OLDNEXTSENTENCE`（HRCDRHCDIR4Q）で、それを設定した `$SET` より後の `NEXT SENTENCE` は `CONTINUE` と同じになり、`ALPHASTART"0"`（HRCDRHCDIR15）で `ALPHABET` 句の数は文字を 0 から数え、66 は `B` になります（255 までのどの数も受け付けます。[options.md](options.md) を参照）。`OLDBLANKLINE`（HRCDRHCDIR4O）で画面節の `BLANK LINE` は `ERASE EOL` のように項目の右だけを消します。
  - 効果なしで受け付けるもの：ページが .NET または JVM COBOL 専用とする指令（`ILGEN` ほかの `IL` 指令、`JVMGEN`、`JVMCLASSPATH`、`JVMDECIMAL`、`JVMTARGET`、`MANAGED-FNC-PARAM-BY`）の `NO` 形。`NO` なしは拒否します。ここのプログラムはそのようなコードにコンパイルされないためです。オブジェクトコード、中間コード、プログラムを Java から呼ぶクラスのための `FASTLINK`、`FIXOPT`、`INTLEVEL`（桁数は別で、上を参照）、`LOCALCOUNT`、`JAVA-CALLABLE`。複数のスレッドが `OUTDD` のファイルに書けるようにする `SHARE-OUTDD`（HRCDRHCDIR82）。ここではプログラムのスレッドは 1 つで、同時にそのファイルに書く別の実行は、この指令があってもなくても状態 9/065 になります。どのみち拒否するものにだけ効く `NLS-CURRENCY-LENGTH`（`NLS`）、`OLDSTRMIX`（各国語項目）、`DATA`（`AMODE`）。`PROGID-INT-NAME`（HRCDRHCDIR9H）はプログラムに自分のファイル名を与えないので、ソースファイルの名前による `CALL` や `CANCEL` は見つけません（[プログラム名](../../using/program-names.md#a-program-called-by-the-name-of-its-file) 参照）。
  - 理由を付けて拒否するもの：ページがソースに書くことを認めない `WB`、`WB2`、`WB3`、`LNKALIGN`。ファイルから指令を読む `USE`。`"EXTSM"` 以外の `CALLSORT`。`"0"` 以外の `DATACOMPRESS`、`KEYCOMPRESS`、値なしと `"2"` の `IDXFORMAT`（`"0"`、`"8"`、`"21"` 以外の値は索引ファイルを開くところで拒否します。[execution.md](execution.md#micro-focus-のファイル-ハンドラー構成) 参照）と、`IXNLSKEY`、`IXNUMKEY`、`LOCKTYPE"1"` と `"2"`、`FCDREG`。ここではファイルをその形やそのブロックとともに保たないためです。`ACTUAL-PARAMS`、`NCHAR"1"`、`JAPANESE"1"`。ここではソースをそのように読まないためです（`LIBRARIAN`、`PANVALET`、`DIRECTIVES-IN-COMMENTS` は受け付けます。上記参照）。数のない、または 255 を超える `SYMBSTART`（`"0"` は 2026-12-22 から、ほかの数は 受け付けます）。年が 4 桁の `CURRENT-DATE`。Server Express 2.0 から 5.1 にしかないためです。CICS のための `CALL-RECOVERY` と `DATA-CONTEXT`。そしてページの説明が足りないか、その動作をここで行わない `CMPR2`、`"0"` と `"1024"` 以外の `DEFAULTCALLS`、`FASTCALL`、`INITCALL`、`INITIAL"2"`、`"ALL"` 以外の `LINKALIAS`、`"4"` を超える、またはアドレスが 8 バイトのときの `LITVAL-SIZE`、`NLS`、`NUMPROC`、`OLDREADINTO`、`PROTECT-LINKAGE`、`SIGN-FIXUP`（`RWHARDPAGE` は 受け付けます）。
- `HOSTARITHMETIC` はどこでも、`NATIVE-FLOATING-POINT` は最初のプログラムの前で受け付けます。
  - `HOSTARITHMETIC`（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR8C。Server Express 4.0 SP2 の cyadir も同じ文）は規則 `run.size-error-decimal = "host-arithmetic"` を設定します。`ON SIZE ERROR` がないとき、`DISPLAY` や `COMP-3` のターゲットに大きすぎる結果は上位の桁を失い、あるときはターゲットは変わりません。
  - ページが除く場合（浮動小数点のソース、`**` や関数、31 桁を超えるもの）と数字編集のターゲットは、指令がないときと同じく未定義です：そのようなサイズエラーでプログラムは終わります（[semantic-rules.md](../../execution/semantic-rules.md#micro-focus)）。`COMP-6` 項目は、`ADDRSV"COMP-6"` があれば `COMP-3` と同じです。
  - ページはどこにある `$SET` でもプログラム全体に効くとします：ここではソース全体に効き、最後のものが有効です。
  - `NATIVE-FLOATING-POINT`（HRCDRHCDIRBD）は、`MAINFRAME_FLOATING_POINT` やチューナー `mainframe_floating_point` が何であれ `COMP-1` と `COMP-2` を IEEE にします（HCOMCMFLTPS002、HCOMCMFLTPS007）。ここでの形式は IEEE だけなので、変わるのは、実行のすべてのプログラムがこれを持つとき、それらが 16 進数形式を求めても実行が始まることだけです（下記の実行時の構成を参照）。
  - その「$SET: Initial」により、最初のプログラムより前に限られます。それより後の `$SET` は拒否します。
  - デフォルトは `NONATIVE-FLOATING-POINT` です。Server Express 4.0 SP2、5.0、5.1 の日本語 cyadir は `NATIVE-FLOATING-POINT` と書いていますが、5.1 WrapPack 2 の英語の原文とほかのすべてのページは `NONATIVE` です（[evidence.md](../../evidence/micro-focus.md#native-floating-point-default)）。
- レベル 12 までのマニュアルだけにある 72 の指令（Object COBOL 4.1 と Server Express 1.0 から 4.0 SP2 の cyadir。cobaltite-rules の `directives/MF.toml` を参照）は、それぞれそこにある項目から扱いを決めました（options.rs のテスト `micro_focus_directives_up_to_level_12` がそれぞれを固定します）。
  - レベル 13 からは、そのレベルの一覧にないものを拒否します：16 から 19 はその製品の指令の一覧によります。これらの一覧には `EDITOR`、`ENSUITE`、`HOSTSIGNS`、`KEEPINT`、`TRUNCALLNAME` が 18 まであり、`FAULTFIND`、`FLAGCD`、`GNTANLZ` が 16 にあります（そこではレベル 12 までと同じに扱います）。13 から 15 はレベル 16 にないもの、20 から 23 はその製品の目次により、最後のレベルは Visual COBOL 11.0 の 430 の指令のページ（HRCDRHCDIR01）のどれにもないためです。`COMS85` は 4.0 まで受け付けます（[communication.md](../../execution/communication.md) を参照）。
  - レベル 12 まで：実装したもの：`EXTINDEX`（Object COBOL 4.1 の 0107）で `EXTERNAL` レコードの表の指標名も `EXTERNAL` になり、それを持つすべてのプログラムで同じになります（Java は拒否します。そこでは指標はそのプログラムのフィールドだからです）。`TRUNCALLNAME`（Server Express 4.0 SP2 の 0172a）は、後の `TRUNCCALLNAME` と同じく `CALL` が呼ぶ名前を切り詰めます。`FLAGCD` は上で述べました。
  - 効果なしで受け付けるもの：リスト、ビルドとデバッグのためのファイル、16 ビット機のために生成するコードのための指令（`64KPARA`、`64KSECT`、`ASMLIST`、`ASSUME`、`BROWSE`、`CHECKSTACK`、`CHIP`、`DATALIT`、`DEFFILE`、`DEFFILETYPE`、`DLL`、`FAULTFIND`、`FIXING`、`FLAG-CHIP`、`GNTANLZ`、`GNTLEVEL`、`INCLUDE-FILLER`、`KEEP-INT`、`LINKLIB`、`MASM`、`MFSCCS`、`MODEL`、`OPTSIZE`、`OPTSPEED`、`PARAS`、`PROTMODE`、`PUBLICENTRY`、`REALOVL`、`REGPARM`、`SEGCROSS`、`SEGSIZE`、`SHOWSHUFFLE`、`SMALLDD`、`SOURCE-EXT`、`TABLESEGCROSS`、`TARGET`、`TRICKLECHECK`、そして中間コードはもともとこれがあるように比較するので `SIGNCOMPARE`）。ここではもともと認めるものを認める `NESTCALL`、`NESTLOCALSTORAGE`、`MF-OO`（その予約語はそのレベルの文法にあります）、`LINKCOUNT`（Object COBOL 4.1 の 0154、連絡節の項目と `EXTERNAL` 項目の最大数）。そして次に挙げるものの既定値。Personal COBOL for Windows 1.1 のクラスライブラリのソースにある 18 の `$SET` 行（`MFOO`、`LINKCOUNT(n)`、`NOSMALLDD`、`LOCALCOUNT(n)`）は、`--dialect MF:OC-4.1` または 12 以下のどのレベルでもこのように受け付け、最後のレベルでは `LOCALCOUNT` 以外を拒否します（テスト `personal_cobol_class_library_directives`）。
  - ソースの外からだけ受け付けるもの：ツール用で、項目が `$SET` に書くことを認めない `ANALYZE`、`EANIM`、`EDITOR`、`GANIM`、`LOGICOPT`、`RNIM`、`STRUCT`、`XNIM`（`$SET` では拒否）。
  - 理由を付けて拒否するもの：CICS の BLL セルの扱いを変える `CICS-CPY`、`CICSOPT`、`CICSOPTIMIZE`。有効でない符号が何になるかを述べない `BADSIGNS` と `HOSTSIGNS`。名前を挙げたプログラムをどう呼ぶかを述べない `CALLADIS`、`CALLMAP`、`CALLMCS`。`POINTER` を再定義する項目を機械のアドレスのバイトに結び付ける `CONVERTPTR` と `RDEFPTR`。内部用だけの `ENSUITE` と `OLDFILEIO`。`IS INITIAL` と `CANCEL` が初期値を設定し直さなくなる `EXPANDDATA` と、`CANCEL` がいつそうしないかを述べない `OBJLITE`。どの動作を変えるかを述べない `ISO2000`（Server Express 2.2 SP1）。各添え字を文のどの転記の後で評価するかを述べない `OLDSTRSUB`。ファイルの終わりで `ACCEPT` が何をするかと、どの `DISPLAY` も終えなかった行がどうなるかを述べない `SYSIN`（`UDI026`。[`INDD`](#indd-のファイルからの-accept) と [`OUTDD`](#outdd-のファイルへの-display) は、この 2 点を除いて実行します）。そして追加する構文を述べない `EARLY-RELEASE`。
- Micro Focus の `ZEROLENGTHFALSE`（HRCDRHCDIR7G）：長さ 0 の二つの集団の間の比較、および長さ 0 の項目と表意定数の間の比較は、関係の種類を問わずすべて偽になります。長さ 0 の集団の字類条件は、この指令があってもなくても拒否します（[UDT060](../../unspecified-behaviour.md#登録済みの点)）。
- Micro Focus の `ADV` は "has no effect unless FILETYPE"11" is set" です（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR7J；Object
  COBOL 4.1、Server Express 1.0 と 2.0 の cyadir）。`FILETYPE"11"` は拒否するので、効果のないものとして受け付けます。
- Micro Focus の `AREACHECK`（HRCDRHCDIR8F；Server Express 2.0 の cyadir）：手続き部で A 領域から行を始める語は、前に何があっても段落名または節名とみなされます。そこにあるほかの語は拒否します。ピリオドのない文の後のそのような名前も拒否します。ページはメッセージの重大度が低くなるとしか述べていないからです。指定しないときは、文も A 領域から始められます。
- Micro Focus の `HOST-NUMMOVE` と `HOST-NUMCOMPARE`（HRCDRHCDIR8U、8T）：`USAGE DISPLAY` の数字項目からの `MOVE`（`READ`、`RETURN` の `INTO` と `WRITE`、`REWRITE`、`RELEASE` の `FROM`、`CHAIN USING` を含む）、およびそのような項目との比較は、その文字が有効な数値でないときプログラムを停止させます。ページは、そのような転記と比較の「サブセット」についてメインフレームと同じで「100%」ではないとしか述べておらず、同じ文の中でランタイム エラー 163 を避けるとも、メインフレームで S0C7 になる場合にそれを返すとも書いています。有効な数値は指定しないときと同じく転記・比較されます。比較の算術式の中の項目も含み、関数の引数の中の項目は含みません。Java は `run` と同じく、有効な数値は指定しないときと同じく転記・比較し、それ以外の文字では同じメッセージでプログラムを停止させます。値は次のとおりです（Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir。Server Express 4.0 SP2 からのページには値がありません）：
  - `"2"` は値のない形として受け付けます。cyadir のその説明は、後のページのその形の説明と同じです。
  - `"1"` も同じように受け付けます。`"2"` と違うのは文字が有効な数値でないときだけで、そのときはどちらの値でもプログラムが停止します。
  - `HOST-NUMMOVE"1"`：そのような文字でエラー 163 は出ず、結果はメインフレームと同じではありません。どうなるかを述べるマニュアルはありません。Server Express 2.0、2.0.11 SP1、2.2 SP1 では、値のない `HOST-NUMMOVE` は `"1"` です。
  - `HOST-NUMCOMPARE"1"`：項目は英数字に再定義したものとして比較されます。どちらの値も、`USAGE DISPLAY` の整数項目と英数字定数または表意定数との比較が対象で（`ZWB` では符号なし項目だけ）、"only affects comparisons where the numeric data item contains nonnumeric data at the time of the comparison" です。
- Micro Focus の `PERFORM-TYPE`（HRCDRHCDIR53；Object COBOL 4.1、Server Express 1.0 と 2.0 の cyadir）：`"OSVS"`、`"VSC2"`、`"COBOL370"`、`"ENTCOBOL"`、`"OS390"`、および `"RM"` では、手続きの終わりは、そこで終わってまだ戻っていないどの `PERFORM` からも戻り、最後のものが先です：そのような終わりにはそれぞれバケットがあり、`PERFORM` が格納し、終わりが読み取ってクリアします（HRCDRHCDIR6T）。そのため、内側の `PERFORM` から外側の終わりへの `GO TO` は外側から戻りますが、デフォルトの `"MF"` では先へ進みます。マニュアルが何が起こるかを示していないところでは、プログラムを停止させます：同じ場所で終わる `PERFORM` が二つ（`"RM"` では一つ）より多いとき；`PERFORM` が戻る前に再び実行されたとき（範囲の外へ `GO TO` してまた戻った場合など）。Server Express 4.0 SP2 からは、節の終わりとその最後の段落の終わりは別の場所で、それぞれにバケットがあります。それより前（level 11 まで、Net Express 4.0、Server Express 4.0 SP1）では、`"RM"` を除いて同じ場所です：段落の終わりで、両方の `PERFORM` のうち最後のものが戻ります（[根拠](../../evidence/micro-focus.md#mf-perform-type-section-ends)）。`DIALECT"MVS"` のページだけが挙げる `PERFORM-TYPE"MVS"`（HRCDRHCDIRB8。Visual COBOL 11.0、Object COBOL 4.1、Server Express 1.0 から 2.2 SP1 の `PERFORM-TYPE` のページにはない）は拒否します。Java もこれらの値に対応しますが、`DECLARATIVES`、`ENTRY`、パラメーター付きの節があるプログラムでは拒否し、`PERFORM` が自分を実行した `PERFORM` より後に戻る所では止まります。
- Micro Focus の `ODOSLIDE`：ブール項目と可変長テーブルが同じレコードにある次の場合は、実行の前に拒否します：
  - そのようなテーブルの後のブール項目（2.1 から 11.0 の GUID-653C3E8B。5.0 からの HRCDRHCDIR4N）
  - ブール項目を含むそのようなテーブルの後のデータ項目（GUID-653C3E8B）
  - 5.0 からは、ブール項目の後のそのようなテーブル（HRCDRHCDIR4N。4.0 までのページにこの注はありません）
  - 2.1 より前のバージョンには、`ODOSLIDE` とブール項目について述べたページがありません。最初の二つの規則は、そこでも成り立つものとして扱います。
- Micro Focus の `STICKY-PERFORM`（HRCDRHCDIR6T）：`PERFORM-TYPE"OSVS"` またはそれに類するもの、あるいは `"RM"` では、`EXIT PROGRAM` と `GOBACK` がバケットをクリアしないので、プログラムが戻っていなかったものは次の呼び出しでも残ります。`CANCEL` はそれをクリアします。`PERFORM-TYPE"MF"` では効果がありません。
- Micro Focus の `STICKY-LINKAGE`（HRCDRHCDIR6S）：指定しないときは、呼び出しのたびに、連絡節のうちパラメーターでないレコードのリンクを解除するので、`SET ADDRESS` で与えたアドレスは次の呼び出しではなくなります。`STICKY-LINKAGE"1"` は呼び出された入口点のパラメーターのリンクだけを解除し、ほかはアドレスを保ちます。`USING` のない `ENTRY` の呼び出しでは、見出しのパラメーターのリンクが残ります。前の呼び出しがそれを `BY CONTENT` で渡していた場合、`run` は `CALL` で拒否し、コンパイルしたプログラムと Java は、写しがそのプログラムに届く可能性があれば実行の前に拒否します。`USING` 付きの `ENTRY` は、それが書いたパラメーターをリンクします（[ENTRY](../../execution/mfunit.md#entry)）。呼び出しが渡さないパラメーターのリンクも解除しない `STICKY-LINKAGE"2"` は、初期状態のとき以外はすべてのリンクを保ちます（「実行時の指令、第 2 弾」を参照）。
- Micro Focus の `BYTE-MODE-MOVE`（HRCDRHCDIR8G）：英数字項目または集団から、その中で、その先頭より後ろから始まる項目への `MOVE` は、1 バイトずつ転記するので、転記したものがまた転記されます：`MOVE X(1:5) TO X(2:5)` は `X` 全体をその最初の文字にします。指定しないとき（デフォルト）は、一度に複数のバイトを転記し、その数はシステムによるので、そのような `MOVE` はプログラムを止めます。右寄せの項目へのものと、そのような受け取り側の後にさらに受け取り側があるものも止めます。それらが送り出し側の元の内容を受け取るのか、そのときの内容を受け取るのか分からないからです。IBM は、受け取り側の前の文字がすべて同じときにこのように埋め、ほかの方言は、転記する前に送り出し側を取っておきます。Java も同じです。作用対象が記憶域を共有するほかの文は[記憶域を共有する作用対象](../../using/overlapping-operands.md)にあります。
- Micro Focus の `NODYNAM`（HRCDRHCDIR8O）：`CANCEL` は、リテラルで呼び出されたプログラムにも項目で呼び出されたプログラムにも、何もしません。
- Micro Focus の `MAPNAME`（HRCDRHCDIR8X）：一番外側のプログラムの名前と、リテラルによる `CALL` の名前を 8 文字に切り詰め、先頭の数字を英字にし（`0` は `J`、`1` から `9` は `A` から `I`）、各ハイフンを `0` にします。ほかのプログラムの中にあるプログラムの名前は変えないので、名前がこれで変わり、しかもそのようなプログラムの名前である `CALL` は拒否します。名前がこれで変わる `CANCEL` と `SET ... TO ENTRY`（そのページは何も述べていません）、およびこれで同じ名前になる一番外側のプログラム 2 つも拒否します。一番外側のプログラムにだけある `ENTRY` の名前も変えます。このページはネイティブ COBOL でのみサポートとしているので、`cobaltite java` は拒否します。
- Micro Focus の `HOSTCONTZERO`（HRCDRHCDIRCT）：`RECORD CONTAINS 0` では、レコードの長さは Enterprise Server のカタログから取られるので、これを指定するとそのようなファイルは拒否します。
- Micro Focus の `RDW`（HRCDRHCDIR95）：ファイルのレコード領域の前の 4 バイトに、`READ` で得たレコードの長さが入ります。数値として先頭の 2 バイトに入ります。レコードの先頭にある表の添え字 0 がそこに届きます。ページの例のとおりです。これがあるのは、レコード長が可変で `EXTERNAL` でない順ファイルです。ほかのファイルではそのような添え字を拒否します。これを指定するとポインターを上下に動かせません。ポインターはこれらのバイトに届かないからです。Java はまだです。
- Micro Focus の `COMP-6`（HRCDRHCDIR21）。`ADDRSV"COMP-6"` か方言が予約する語です：

  | 値 | `S` のない項目 | `S` のある項目 |
  | --- | --- | --- |
  | `"2"`、既定 | 1 バイトに 2 桁、符号なし：`PIC 99 VALUE 87` は `x"87"` | `COMP-3` と同じ：`PIC S99 VALUE 87` は `x"087C"` |
  | `"3"`、`DIALECT"ACU"` と `"RM"` も設定する | `"2"` と同じ | この形式には符号がないので拒否 |
  | `"1"`、2 進 | `COMP` と同じ（Enterprise Developer 2.1 の HRLHLHDRMF01U909） | `COMP` と同じ |

  `"1"` では、10 桁までの項目は RM/COBOL と同じく 2 桁に 1 バイトです：`PIC 9(7)` の 1 は `x"00000001"` です。11 桁からは `COMP` が 1 バイト少なく、項目の前に空のバイトが 1 つ付きます。それは集団項目には含まれ、その項目だけの再定義には含まれません（HP MPE/iX 5.0 の COBOL for UNIX、compatibility-guide-32）。そのため `C REDEFINES B PIC 9(11) COMP-6` は `B` のバイトを使い、`B` の集団項目を再定義する集団項目には空のバイトも付きます。このバイトは初めからゼロで、ファイルのレコードと `EXTERNAL` 項目でも同じです。1 つのファイルのレコードは互いに重なるため（HRLHLHPDF40K）、そのうちの 1 つにこのバイトがあれば、すべてのレコードにあります。ページにないものは拒否します：

  - そのような項目に `OCCURS` があるか、ファイルのレコードであるとき
  - そのような項目がほかの種類の項目を再定義するとき、およびそれで始まる集団項目がそのような項目だけを再定義するとき
  - 18 桁を超えるとき

- Micro Focus の `NOBOUND`（HRCDRHCDIR1H、`NOCHECK` とメインフレーム方言も設定します）と `BOUNDOPT`（HRCDRHCDIR1I）：[表の外の添え字はどうなるか](../../using/table-bounds.md)。`BOUND`、`CHECK`、`SSRANGE` は `BOUND` を設定します。
- ページがどこに置いてもよいとしている Micro Focus の指令は、その `$SET` から効きます。プログラムの中でも同じです：

  | 指令 | 効く対象 |
  | --- | --- |
  | `APOST`、`QUOTE`（HRCDRHCDIR19、HRCDRHCDIR5E） | 後の文とデータ記述の `QUOTE`。レベル 78 の定数は、定義した所の値を保つ |
  | `FP-ROUNDING`（HRCDRHCDIR8R）、`ZEROLENGTHFALSE`（HRCDRHCDIR7G） | 後の文 |
  | `IGNOREEXEC`（GUID-BD48A3B0） | 後の `EXEC` 文 |
  | `ASSIGN`（HRCDRHCDIR1D）、`FDCLEAR`（HRCDRHCDIR35） | 後の `SELECT` 句 |
  | `FILETYPE`（HRCDRHCDIR37）、`IDXFORMAT`（HRCDRHCDIR3N） | 後の `SELECT` 句。索引ファイルの `OPEN` が `SELECT` と違う形式になるときは拒否し、`SELECT` の後に `FILETYPE"21"` があるときの `FILE STATUS` も拒否する。どちらが効くかを述べるページがないため |
  | `RESTRICT-GOTO`（GUID-52D8FC04）、`EXITPROGRAM`（GUID-4C982429）、`OLDNEXTSENTENCE`（HRCDRHCDIR4Q）、`IOCONV`（HRCDRHCDIR3U）、`INTDATE`（HRCDRHCDIR3S）、`DECLARE`（GUID-7A717371）、`DISPLAY`（GUID-4A9B6F3D） | 後の文 |
  | `BWZSTAR`（HRCDRHCDIR1L） | 後の `PICTURE` |
  | `QUAL`（HRCDRHCDIR5B）、`QUALPROC`（HRCDRHCDIR5C） | 後の文とデータ記述の中の名前 |
  | `HOST-NUMMOVE`（HRCDRHCDIR8U）、`HOST-NUMCOMPARE`（HRCDRHCDIR8T） | 後の文で転記または比較される数字 |
  | `DBCSSOSI`（HRCDRHCDIR8M） | 後のリテラル |
  | `AREACHECK`（HRCDRHCDIR8F） | 後の段落名とセクション |
  | `OLDBLANKLINE`（HRCDRHCDIR4O） | 後の文と画面項目 |
  | `PRESERVECASE`（HRCDRHCDIRC9） | 後のデータ名。`XML GENERATE` と `PROPERTY` で使う |
  | `LITVAL-SIZE`（HRCDRHCDIR47）、`PROTOTYPE`（HRCDRHCDIR7K）、`DEFAULTCALLS`（HRCDRHCDIR2M） | 後の `CALL`。`DEFAULTCALLS` は `PROCEDURE DIVISION` の見出しにも効く |
  | `RDW`（HRCDRHCDIR95） | 後の `FD` 記述 |
  | `KEYCHECK`（HRCDRHCDIR3Z） | 後の `SELECT` 句。ファイルを開く文の設定がその `SELECT` と違うときは拒否する。どちらが効くかを述べるページがないため |
  | `RETRYLOCK`（HRCDRHCDIR5P） | 後の `READ` 文。外側のプログラムが記述したファイルや、別のプログラムも記述する `EXTERNAL` ファイルでも同じ |
  | `REMAINDER`（HRCDRHCDIR96） | 後の `DIVIDE` 文。Server Express では最初のコード行より前だけ（cyadir） |
  | `SWITCH-TYPE`（HRCDRHCDIR6V） | 後の文。別の値のものの前と後ろの両方でスイッチを使うプログラムは拒否する：まだ対応していない |

  `CASE`（HRCDRHCDIR1R）、`FLAG`（HRCDRHCDIR39）、`FLAGAS`（HRCDRHCDIR3A）、`SAA`（HRCDRHCDIR97）、`OOCTRL`（HRCDRHCDIR4U）、`P64`（HRCDRHCDIR92）もどこにでも書けますが、プログラムの中では拒否します。ここではどれもプログラム全体またはソース全体で一つの値なので、まだ対応していません。

- Micro Focus の `EXITPROGRAM"GOBACK"`（GUID-4C982429）：`EXIT PROGRAM` は `GOBACK` と同じになり、`GOBACK` は呼び出されたプログラムでは `EXIT PROGRAM` と同じなので（HRLHLHPDF908）、違うのはメインプログラムだけです。そこでは次の文に進まず、実行を終えます（`RETURNING` があっても同じ。`run`、コンパイルしたプログラム、Java のいずれでも同じ）。`RM` では、呼び出されたプログラムはこれまでどおりファイルを閉じます。
- Micro Focus の `RESTRICT-GOTO`（GUID-52D8FC04）：自分のいるセクションの外の段落やセクションへの `GO TO` はエラーです。
- Micro Focus の `INIT-BY-TYPE`（GUID-FC6FFD2F）：作業場所節の項目のうち、`VALUE` がなく、`EXTERNAL` でもなく、`REDEFINES` の下にもないものは、型に応じた値を持ちます。英字・英数字・編集項目は空白、数字編集項目は `OSVS`（`DIALECT"OSVS"` が設定する）ではゼロ、数字項目はゼロ、ポインターとオブジェクト参照は null、その表の指標名は 1 で、`DEFAULTBYTE` の値にはよりません。これがあるとき、`VALUE` のない `USAGE INDEX` 項目は拒否します。ページ（"index items are initialized to the value 1"、Visual COBOL 2.3 と 4.0 も同じ）は、それらを指すのかを述べていないからです。
- Micro Focus の `RM-FILE-ERRORS"1"`（GUID-E8684D0C）：ファイル状態の 1 桁目が 2 より大きいとき、ファイルに `FILE STATUS` があっても実行を終えます。ただし、そのために宣言手続きが実行される場合は除きます。`"2"` は無効キー（状態 `2x`）でもそうします。ただし、文に `INVALID KEY` 指定があれば除きます。どちらでもファイルの終わりはエラーではありません。`EXTERNAL` のファイルはこれが一致しなければなりません。既定の `NORM-FILE-ERRORS` で元に戻ります。数のない `RM-FILE-ERRORS` は、そのとき何をするかをページが述べていないため拒否します。
- Micro Focus の `SIGNDISCARD`（GUID-FC4EC52A、Visual COBOL 8.0 も同じ。ウェブにもそれ以上の記述なし）：`USAGE DISPLAY` の符号付き数字項目を集団項目に `MOVE` するとき、集団を英数字項目として扱います。そのため数字は符号なしで左詰めになり、空白で埋められます。小数部のある数は英数字項目と同じく拒否します。これがないときはバイトを符号ごとそのまま転記します。
- Micro Focus の `COMMAND-LINE-LINKAGE`（GUID-5C6BEF2F。実行時チューナー `command_line_linkage`、HRRTRHRTCF05 より指令が優先）：実行の最初のプログラムは、コマンド ラインを唯一のパラメーターとして受け取ります。そこの例と同じです。
  - まず `PIC 9(4) COMP` のような 2 バイトの長さ、次にテキストで、テキストはプログラム名の後の引数を空白 1 つずつで区切ったもの、つまり `ACCEPT ... FROM COMMAND-LINE` が受け取るものです。それ以上のバイトはありません。例の `PIC X(256)` が埋まるとはページに書かれていないため、テキストを越える項目は入力記述の `parm` と同じく拒否します。
  - パラメーターのない最初のプログラムは何も受け取りません。パラメーターが複数あるとき、それが `BY VALUE` のとき、記述に `parm` か `parameters` があるとき、CICS か IMS のときは、メッセージを出して実行を終えます。
  - ほかのプログラムから呼ばれるプログラムは、指令がないときと同じです。指令のページによると、実行単位の最上位プログラムにだけ有効だからです。
  - Java ではパラメーターのあるプログラムを最初に実行しないため、翻訳で拒否します。
  - ページはこのパラメーターを例でしか示していません。テキストにプログラム名が含まれるかどうか、引数をどう区切るかは書かれておらず、`ACCEPT ... FROM COMMAND-LINE` に合わせています。`command_line_linkage` のページ（HRRTRHRTCF05。`reference/micro-focus/` に Visual COBOL 3.0 から 11.0 と Enterprise Developer 5.0 から 11.0 の日本語版があります）も同じ構造を示し、テキストは渡される実際の引数だとしか言っておらず、どちらの問いにも答えていません。
- Micro Focus の .NET と JVM のコード用の指令（Visual COBOL 11.0 の HRCDRHCDIR01）は扱いません。Cobaltite はそのようなコードを生成しないためです。ほかの指令はすべて、ここに規則があるか、[directives/MF.toml](../../../../crates/cobaltite-rules/directives/MF.toml) の形によって受け付け、拒否、または効果なしになります。
- Micro Focus の `DECLARE"1"`（GUID-7A717371。`DECLARE` 文は GUID-E7356F19）：`DECLARE` の項目は局所記憶節に置かれ、節や段落に入るたびに前の内容を保ちます。そのため `PERFORM` の後に実行前の値へ戻すことはしません。既定の `DECLARE"2"` では入るたびに新たに割り当て、値のない項目の内容はそのとき未定義です。ページによると `DECLARE"1"` はパラメーター化セクションを含むプログラムではサポートされないため、そこでは拒否します。1 と 2 以外の値も拒否します。
- Micro Focus の `EOF-1A`（GUID-F58A04C3）：文字 x"1A" でソース ファイルが終わり、その後ろ（その行の行末を除く）は読みません。コピーファイルの中では `COPY` の後からソースを読み続けます。`NOEOF-1A` では普通の文字として扱います。どちらが既定かは、ページのとおりプラットフォームによります：Windows では `EOF-1A`、UNIX では `NOEOF-1A` です。プラットフォームは規則のもので（`platform = "windows"` または `"unix"`）、ソースを読むコンピューターではありません。わからないときは、ソースを終わらせる x"1A" のあるプログラムは実行しません。ソースがどこで終わるかがわからないためです。x"00" x"1A" は文字 x"1A" で（`NULL-ESCAPE`）、ファイルの末尾でも同じです（Object COBOL 4.1 の fhfile、30.2.1.1："except when preceded by a null character"）。そのため Micro Focus のソースは末尾の x"1A" を残して読みます。ほかの方言のソースは、x"1A" だけの行であってもそれを除いて読みます。
- Micro Focus の `NULL-ESCAPE`（GUID-4B78F3D5、既定）：文字 x"00" は後ろの制御文字を表し、その文字をそのまま使います。そのため `EOF-1A` があっても x"00" x"1A" は文字 x"1A" です。ページには印字できない文字をエスケープするとしか書かれていないため、x"00" の後ろが印字できる文字、タブ、行末のときはサポートしません。それを含むプログラムは実行しません。`NONULL-ESCAPE` では x"00" は普通の文字で、ほかの方言と同じです。どちらの指令も（`EOF-1A` も）どこにでも書け、ソースの外からも指定できます。
- Micro Focus の `SEQUENTIAL"ADVANCING"`（HRCDRHCDIR5X）は、編成が順編成のファイル（明記の有無を問わない）を `LINE ADVANCING FILE`（HRLHLHPDF209）と同じ行送りファイルにします。プリンター用のファイルです。形式は Net Express 3.1 の fhorgs にあるプリンター順ファイルのもので、`OPEN` は復帰文字を書き、`WRITE` は末尾の空白を除いたレコードとその後の復帰文字を書きます。改行（`PAGE` では改ページ）は `AFTER` ではレコードの前に、`BEFORE` では後に書きます。`ADVANCING` がなければ `AFTER ADVANCING 1 LINE` です（HRLHLHPDF209）。このようなファイルは "should not be opened for INPUT or I/O" とあるため `OPEN INPUT` と `I-O` は拒否し、一緒に使ったときの動作を書いたページがないため `GIVING`、`LINAGE`、`REPORT` も拒否します。`ADV` と `NOADV` は何もしません（HRCDRHCDIR7J）。`SEQUENTIAL"ANSI"` は拒否します。Object COBOL 4.1、Server Express 1.0 から 4.0 SP2、Visual COBOL 11.0 の指令の本は "ANSI-conforming RECORD SEQUENTIAL" と呼ぶだけで、ここにあるファイル処理の本にもウェブ（その語句と `SEQUENTIAL"ANSI"` で検索）にもそれ以上の記述はありません。
- Micro Focus の `PROGID-COMMENT`（HRCDRHCDIR94）は、`PROGRAM-ID` を書き方 2（`AS` と属性があるもの）ではなく書き方 1（プログラム名の後に注記項目があるもの）にします（Enterprise Developer 11.0 の HRLHLHPDFX02）。したがって厳格モードでは、これがないとき（デフォルト）は注記項目を、あるときは `AS` と属性を報告します。`FLAG` はどの場合も注記項目を報告します。そこにある見出し、たとえば `PROGRAM-ID. P. PROCEDURE DIVISION.` は、これがなければ見出しで、あれば注記です。`"0"` と `"21"` 以外の `FILETYPE`（HRCDRHCDIR37）は拒否します。ほかの形式のファイルは、ここでは扱わないためです。`"21"` は [execution.md](execution.md#micro-focus-のファイル-ハンドラー構成) を参照。
- Micro Focus の `ASSIGN-PRINTER` は、空の値のとき（HRCDRHCDIR1E、12.0 の sej1742953123279）、ファイル名のない `ASSIGN TO PRINTER` のファイルに `SELECT` の名前を付けます。実装しています。`SELECT PRTOUT ASSIGN TO PRINTER` は `PRTOUT` に書きます。
  - 書き方：`ASSIGN-PRINTER()` はすべての版、`ASSIGN-PRINTER""` は 2.3 Update 1 以降です。それより前では `""` を拒否します。
  - `PRINT-EXT"ext"`（HRCDRHCDIR58）はこの名前にだけ、書かれたとおりの `.ext` を加えます。`NOPRINT-EXT` が既定です。
  - 句の中の名前が優先します（HRLHLHPDF209）。定数、またはデータ項目です。プログラムが宣言していないデータ項目はコンパイラが作ります（[execution.md](execution.md)）。このとき 2 つの指令は何もしません。名前が複数あるときは最初のものが有効で、残りは注記です（HRLHLHPDF209 の一般規則）。`PRINTER` のない句でも、`EXTERNAL` や `DYNAMIC` の後でも同じです。残りの名前は宣言されていなくてもかまいません。
  - データ項目は `N OF G` のように修飾できます（"All data-names can be qualified"、HRLHLHPDF209）。`PRINTER` の後でも、ほかの装置の後でも、装置がなくても同じです。
  - 名前の前の `DISK`、`DISK FILE`、`KEYBOARD`、`DISPLAY` は無視します（HRLHLHPDF209、Object COBOL 4.1 の lrpdf2）。`EXTERNAL` や `DYNAMIC` の後でも同じで、そこでは `PRINTER` も同じです。ファイルの編成は、ほかの句と `SEQUENTIAL` で決まります。
    - Object COBOL 4.1 と Server Express 2.0 から 5.1（レベル 10 と 11 も含む）の `KEYBOARD` と `DISPLAY`：デバイスの章ではファイルが行順になり（prdevc）、言語リファレンスと食い違います。これは点 `UFI029` です。既定では拒否し、`unguaranteed` では行順にします。`ORGANIZATION LINE SEQUENTIAL` か `SEQUENTIAL"LINE"` があれば両者は一致するので、実行します。
    - どちらのページもない版は、ページのある最も近い版に従います。3.2 より前の版は 3.2（ページは 1994 年の COBOL for UNIX）、レベル 15 は 14 です。これらの版では語を無視します。レベル 13 と 14 には REUZE Developer 6.0d のページ（lhpdf209）があり、これも語を無視します。レベル 12 だけの指定は Net Express 5.1 を表します。
    - 拒否するもの：相対ファイルと索引ファイルの `KEYBOARD`、`DISPLAY`、`FILE` と、整列用ファイルのすべての装置（書き方にその語がないため。HRLHLHPDF209 の図。整列用ファイルの書き方 5 には装置がない）。`EXTERNAL` の後の修飾された名前（そこは COBOL の語です。BKFHFHNAMES006）。
    - `DISK FROM` データ項目：ファイルの名前は、`ASSIGN` 指令に関係なく、`OPEN` のたびにその項目にある値です。項目がすべて空白なら `SELECT` の後の名前になります（HRLHLHPDF209）。項目は宣言が必要です。実行の前に拒否するもの：`VALUE OF FILE-ID` との併用（HRLHLHPDF40S）と、整列用ファイル。
    - 名前のない `DISK` は [`VALUE OF FILE-ID`](../../using/file-id.md) の名前を使います（HRLHLHPDF209）。この句がなければ、ファイルの名前は `SELECT` の名前を大文字にしたものです（Object COBOL 4.1 の fhname）。名前のない `EXTERNAL DISK` と `DYNAMIC DISK` も同じです。
    - `LINE ADVANCING FILE` は、`SEQUENTIAL"ADVANCING"` と同じく、ファイルを行送りファイルにします（HRLHLHPDF209）。
    - まだ対応していないもの：名前のない `DISK FILE`、`FILE`、`KEYBOARD`、`DISPLAY` と、`MULTIPLE REEL`。
  - `ASSIGN-PRINTER"filename"` は、指定したファイルに書きます。名前にはパスと拡張子を付けられ、どの版でも、どのプラットフォームでも使えます。名前は `PRINTER` の後の定数と同じく書かれたとおりに使い、ファイル名のマッピングも適用されます。名前のない 2 つのファイルは、下の `LPT1` と同じく同じファイルになります。
  - ファイル名のマッピング（`dd_`、`COBDATA`）はこの名前にも、拡張子を含めて適用されます（BKCGCGRMCIS002F004）。`PRINT-EXT"PRN"` があるときの `PRTOUT` は、`dd_PRTOUT` ではなく `dd_PRTOUT.PRN` でマップされます（HRCDRHCDIR58、BKFHFHNAMEU002）。
  - どちらの指令も、その `$SET` から後に効きます。2 つの `SELECT` の間にも書けます。
  - `ASSIGN TO PRINTER` は、名前の有無にかかわらず、ファイルをプリンター順ファイルにします（BKFHFHORGSS006、HHFLCHFILE0F）。バイトは上の `SEQUENTIAL"ADVANCING"` と同じです。整列用、索引、相対、行順の各ファイル、および `LINAGE`、`REPORT` との組み合わせは拒否します。`ADV` と `NOADV` は何もしません（HRCDRHCDIR7J）。
  - 長い名前をオペレーティングシステムの上限で切り詰める処理は実装していません。名前は UTF-8 で最大 128 バイト（`IDENTIFIERLEN`、GUID-E0DE015B）で、Linux と Windows の 255 より短くなります。`IDENTIFIERLEN` のないバージョンの ISO-2022-JP のソースでだけ、エスケープシーケンスのためにこれを超えることがあり、そのときは拒否します。
  - 既定の `NOASSIGN-PRINTER` では、名前のない句は規則のプラットフォームによります：
    - UNIX：現在のディレクトリのファイル `LPT1` です（Server Express 2.0 の prdevc の 15.2.3）。`dd_LPT1` とファイル名のマッピングのほかの手順でマップされます（BKCGCGRMCIS002F004）。COBOL 3.2、Object COBOL 4.1、Server Express 2.0 と 4.0 SP2、Visual COBOL 8.0、Enterprise Developer 11.0 のページに書かれています。ほかの版（12.0 を含む）は、これらからの推定です。名前のない 2 つのファイルは同じ `LPT1` です。順に開くと、2 つ目の `OPEN OUTPUT` は 1 つ目が書いた内容を置き換え、`OPEN EXTEND` は追加します。`dd_LPT1=">lp"` はスプーラーへのパイプです（BKFHFHNAMES012）。[Micro Focus のパイプ](execution.md#micro-focus-のパイプ)を参照してください。`PRINT-EXT` と、`DISPLAY UPON PRINTER` 用の `COBPRINTER` は何もしません。
    - Windows：出力が装置 `LST:` に送られるため拒否します（HRCDRHCDIR1E）。
    - プラットフォームがわからないとき：指定の方法を示して拒否します。
  - `PRINTER-1` は 2 台目のプリンターです（HRLHLHPDF209。対応済み）。名前がないとき、UNIX ではファイル `LPT2` で、`dd_LPT2` でマップされます（prdevc の 15.2.3）。Windows とプラットフォームがわからないときは拒否します。名前があるときは `PRINTER` と同じです。`ASSIGN-PRINTER` がそのファイルにも名前を与えるかはどのページにも書かれておらず、点 `UFI023` です。`unguaranteed` は `PRINTER` と同じに扱います。`PRINTER-2` はなく、ほかと同じただのデータ項目です。
  - 拒否するもの：値のない、または引用符の間が空白だけの `ASSIGN-PRINTER`、`PRINT-EXT("")` のように値が空の `PRINT-EXT`、そして `ASSIGN"EXTERNAL"` のときに `PRINTER` の後の最初の名前に `OF` か `IN` が付くもの（そこで修飾語が何をするかを書いたページがないため。点 `UFI026` で、どのレベルも拒否します）。
  - どのページにも書かれていない 3 つのことは、点として登録しています。`SELECT` の名前に小文字があるときの大文字小文字（`UFI016`。`unguaranteed` は書かれたとおりに使います）、`ASSIGN"EXTERNAL"` のときのハイフン（`UFI017`）、`PRINT-EXT` にピリオド、区切り、コロン、空白があるときや 255 バイトを超えるとき（`UFI018`）です。後の 2 つはどのレベルも拒否します。
  - Java とコンパイルしたプログラムも同じ動作をします。テスト：`crates/cobaltite-interp/tests/mf_assign_printer.rs`、`crates/cobaltite-java/tests/micro_focus.rs` の `assign_printer_*`、`apps/cobaltite-cli` の `tests/compile/assign-printer-mf.cbl`、`assign-printer-case-mf.cbl`、`assign-printer-lpt1-mf.cbl`、`assign-printer-file-mf.cbl`、`assign-several-mf.cbl`、`assign-device-mf.cbl`、`assign-console-ufi029-mf.cbl`。
- Micro Focus の `DEFAULTBYTE"n"`（HRCDRHCDIR2L）：作業場所節の `VALUE` のない各バイト（任意の `USAGE` の数字、指標、`EXTERNAL` レコードも含む）、ファイルのレコード領域の開始時の各バイト（HRLHLHCPRO01U052）、`FDCLEAR` があるときの `WRITE` 後のレコード領域の各バイトは、バイト `n`（0 から 254）をそのまま使います。データの文字セットには関係しません。ページは EBCDIC の空白に `DEFAULTBYTE"64"` を挙げています。既定は `DEFAULTBYTE"32"` で、`"0"` ではデータは `LOW-VALUES` になります。規則 `run.data-without-value` はこのバイトを数値として受け付けます。
- Micro Focus の `DISPLAY-AT"fore back"`（GUID-3EEF8A6D）：`AT`（または位置を指定する他の指定）があり、`FOREGROUND-COLOR` も `BACKGROUND-COLOR` もない `DISPLAY` と `ACCEPT` は、この 2 つの色（0 から 15）を取ります。両方を指定したものはそのままです。位置のない文と画面節の項目は変わりません。片方だけを指定したものは、そのとき他方を指令から取るのかをページが述べていないため拒否します。既定の `NODISPLAY-AT` で元に戻ります。
- Micro Focus の `AUTOLOCK`、`WRITELOCK`、その 2 つを合わせた `FILESHARE`、`DETECTLOCK`、`RETRYLOCK`（HRCDRHCDIR1F、HRCDRHCDIR7C、HRCDRHCDIR36、HRCDRHCDIR2N、HRCDRHCDIR5P）は、実行単位の 2 つのファイルが 1 つのパスを開くときに意味を持ちます。[1 つのパスで開いた 2 つの Micro Focus ファイル](execution.md#1-つのパスで開いた-2-つの-micro-focus-ファイル)と [Micro Focus のレコードのロック](execution.md#micro-focus-のレコードのロック)を参照。1 度だけ開いているファイルでは何も変えません。
- Micro Focus の `WRITETHROUGH` または `WRITETHRU`（HRCDRHCDIR7D、12.0 の deo1742953124871）：各 `WRITE`、`REWRITE`、`DELETE` は、終わる前に変更をディスクに書き、書けなければその文自身が状態を返します。それより後の `SELECT` のファイルに効き、2 つの `SELECT` の間の `$SET` でも指定できます。[ディスクへの直接の書き込み](execution.md#writing-through)を参照してください。
- Micro Focus で効果なしとして受け付けるもの：
  - `GNTLITLINKSTD`（32 ビット x86 の `.gnt` ファイルでの呼び出し規約 8、GUID-941DC9BB、HRCDRHCDIR0H）。
  - `FCDALIGN`（`SYSIN`、`SYSOUT`、`SYSPUNCH` の FCD の境界合わせ、GUID-333747C2）。
  - デフォルトの `EBC-COL-SEQ"1"` と `SORTTYPE"DFSORT"`（GUID-AFB39961、GUID-F509BF2B）。
  - `DISPLAY-PICU`（GUID-D7ABC936、8.0 から）。Micro Focus に 6.0 からある `PIC U` 項目は拒否するため（[そこ](national-dbcs.md#utf-8-items-of-micro-focus)を参照）。
  - デフォルトの `METHODDEFAULT"reference"`、`NOCHECKREFMOD`、`NOMAINFRAME-FLOATING-POINT`、`NOFCDCAT`。

  - `P64` と `NOP64` は受け付けます（上の Micro Focus のアドレスを参照）。
- 拒否するもの：
  - `EBC-COL-SEQ"2"`（`MFCODESET` が設定するコードセット表の順序）。
  - `SORTTYPE"SYNCSORT"`（ページは名前しか述べていない）。
  - `METHODDEFAULT"value"`、`MAINFRAME-FLOATING-POINT`（ページによれば JVM COBOL 専用）。
  - `CHECKREFMOD`。理由はその製品のページによります（GUID-874F9C72。テストは options.rs の `micro_focus_checkrefmod_reason_by_product_guid_874f9c72`）。
    - 2.2 より前：ありません。Enterprise Developer 2.1 の指令の一覧（HRCDRHCDIR0W）にないためです。`NOCHECKREFMOD` も拒否します。
    - 2.2 から 2.3、`MF:LEVEL-16`、`MF:LEVEL-17`：2.3 のページには制約がありませんが、チェックに失敗したときどうなるかを書いていません。これは `UDI008` の点で（[unspecified-behaviour.md](../../unspecified-behaviour.md)）、ポリシーのどのレベルでも拒否します。
    - 2.3 Update 1 から 5.0、`MF:LEVEL-18` から `MF:LEVEL-20`：マネージ COBOL 専用（2.3 Update 1 と 2 の GUID-874F9C72、3.0、4.0、5.0 の HRCDRHCDIR0D）。
    - 6.0 以降と `MF`：JVM COBOL 専用（6.0 から 10.0 の HRCDRHCDIR0D、11.0 のページ）。
  - `FCDCAT`（GUID-9803B53C。Enterprise Server のカタログを使う）。
- `PROTOTYPE`（HRCDRHCDIR7K）は、`CALL` を[呼び出しプロトタイプ](execution.md#call-prototypes-of-micro-focus)とどう照合するかを決める。値には検査のレベルを 1 つ、`OPTIONAL` か `REQUIRED` を 1 つ、重大度を 1 つ書け、書かないものは既定になる。
- Micro Focus の `ZWB` は、`HOST-NUMCOMPARE` が適用される比較を符号なしの項目のものに狭めるだけで（Server Express 2.0 の cyadir。Visual COBOL 11.0 はユーザーが使用するものではないとだけ述べています、HRCDRHCDIR9B）、`HOST-NUMCOMPARE` は適用され得るどの比較でもプログラムを止めるので、`ZWB` は効果なしで受け付けます。`SYSPUNCH"n"`（HRCDRHCDIR7I）は `SYSPUNCH` のレコード長にすぎず、`DISPLAY UPON SYSPUNCH` は拒否するので、これも効果なしで受け付けます。
- <a id="cobfstatconv"></a>Micro Focus の `COBFSTATCONV`（HRCDRHCDIR1W。Server Express 2.0 と Object COBOL 4.1 の cyadir）は受け付けます。この指令がファイル状態を変えるのは、別に指定されたモジュールを通してだけで、ここではそのモジュールを呼び出しません。そのため、これを付けてコンパイルしたプログラムを含む実行は、元の状態のままになるか、拒否されます。run、コンパイルしたプログラム、Java のどれでもそうです（[対処方法](../../using/input/README.md#converted-file-statuses)）：

  | モジュールを指定するもの | 動作 |
  | --- | --- |
  | なし | 状態は指令がないときと同じ |
  | 実行を始めるときの環境変数 `COBFSTATCONV`。実行時構成ファイルの `setenv` によるものも含む | 最初の文の前に拒否。空の値は指定なしと同じ |
  | 入力の記述の `environment` にあるこの変数 | 最初の文の前に拒否。`false` と空の値は指定なしと同じ |
  | プログラムが設定したこの変数（Object COBOL 4.1 の fhstat 4.6.1） | その文で拒否 |
  | ファイル ハンドラー構成ファイルの `CONVERTSTATUS`（HRFLRHEXFH0V、BKFHFHFSTAS007） | 最初の文の前に拒否。指令がなくても同じ |

  - Java では `setenv` は働きません。`COBCONFIG` で指定する実行時構成ファイルはネイティブ COBOL 用です。JVM COBOL には代わりに `COBCONFIGJVM` があり（HRRTRHRTCF01）、それが設定されていると Java は実行を拒否します。
  - Java が知っているのは、一緒に変換したプログラムだけです。別に変換した、この指令のあるプログラムは、呼び出されたときに、そのプログラムの最初の文の前で拒否します。それより前のプログラムがしたことは残ります。
  - 既定の `NOCOBFSTATCONV` でコンパイルしたプログラムは、変数が何であっても実行します。ただし、同じ実行の別のプログラムにこの指令があるときを除きます。
  - テスト：options.rs の `file_status_conversion_hrcdrhcdir1w`、cobaltite-interp と cobaltite-java の `file_status_conversion_hrcdrhcdir1w_bkfhfhfstas007`、cobaltite-java の `file_status_conversion_without_main_hrcdrhcdir1w`、two_runs.rs の `converted_statuses_of_the_guide_hrcdrhcdir1w_hrflrhexfh0v`、コンパイル テストの `cobfstatconv-mf`、`cobfstatconv-variable-mf`、`cobfstatconv-described-mf`、`cobfstatconv-set-mf`、`extfh-convertstatus-mf`。
- <a id="hostfd"></a>Micro Focus の `HOSTFD`（HRCDRHCDIR8S）を受け付けます。ファイルのレコード領域はファイルを開いている間だけ存在し、EXTERNAL ファイル、SORT ファイル、SAME RECORD AREA のファイルには影響しません。どのページも述べていない、または未定義としているところはそれぞれ点で、既定では拒否します。`unguaranteed` では `HOSTFD` がないときと同じように領域を使います（[対処](../../using/input/README.md#record-areas-of-files-while-open-micro-focus)）。

  | 点 | どのページも述べていないこと | 行うこと |
  | --- | --- | --- |
  | `UFI039` | ファイルが開いていないときにレコード領域の項目を使うこと：`OPEN` の前または `CLOSE` の後のアクセスは COBRT203 または COBRT114 が「発生することがある」（HRERRHRERR2B、4D）。これらは存在しないレコード領域を考えられる原因の一つとして挙げるだけです | 文のところで拒否します。`unguaranteed` では領域を使います。閉じたファイルの `READ`、`WRITE` などは状態 47、48、49 のままです |
  | `UFI040` | 成功した `OPEN` 以来何も書き込んでいないレコード領域のバイトを使うこと：`OPEN` の後に領域に何があるかを述べたページはありません | 文のところで拒否します。`unguaranteed` ではそのままのバイトを使います。`INITIALIZE` は `FILLER` を埋めません |
  | `UFI041` | `READ` が読んだレコードがレコード領域より短いとき、その後ろのバイトを使うこと：`READ` の説明は未定義としています（Enterprise Developer 2.1 の HRLHLHPDFB02） | 文のところで拒否します。`unguaranteed` ではそこは空白です |

  - 記録をたどらない形でレコード領域に届く文は、3 つの点がすべて `unguaranteed` でない限り、何も実行する前に拒否します：その中の項目への `ADDRESS OF`、その中の項目への `UNSTRING`、その中の項目を BY REFERENCE で渡す `CALL`、その中の項目を使う画面、EXEC CICS、EXEC DLI、INVOKE、XML または JSON の文、その中の項目を使う入れ子のプログラムからの外側のプログラムの GLOBAL ファイル、その中にある SELECT と FD 句が名指す項目（FILE STATUS、RELATIVE KEY、RECORD DEPENDING ON、LINAGE、ASSIGN が名指す項目）、その中の DECLARE CURSOR のホスト変数。
  - Micro Focus には測定できる出所がないため、`measured` はこれらの点を拒否します。
  - テスト：options.rs の `record_areas_while_open_hrcdrhcdir8s`、cobaltite-interp と cobaltite-java の `area_outside_open_is_ufi039_hrcdrhcdir8s`、`area_after_open_is_ufi040_hrcdrhcdir8s`、`external_and_same_record_area_are_not_affected_hrcdrhcdir8s`、`statements_of_a_closed_file_keep_their_status_hrcdrhcdir8s`、`initialize_leaves_filler_undefined_hrcdrhcdir8s`、`rest_after_a_shorter_record_is_ufi041_hrlhlhpdfb02_hrlhlhpdfb03`、`hostfd_refuses_what_is_not_followed_hrcdrhcdir8s`、コンパイル テストの `hostfd-ufi039-mf`、`hostfd-ufi040-mf`、`hostfd-ufi041-mf`、`hostfd-ufi041-unguaranteed-mf`、`hostfd-unguaranteed-mf`、`hostfd-status-mf`。
- Micro Focus の `INDD` と `OUTDD`（HRCDRHCDIR3O、4Z。Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir）は、`ACCEPT` と `DISPLAY` にファイルを読み書きさせます。[`ACCEPT` はそのファイルを読みます](#indd-のファイルからの-accept)。[`DISPLAY` はそのファイルに](#outdd-のファイルへの-display)テキスト行を書きます。`R` のレコードは、その並びをどの版も述べていないので拒否します（`UDI030`）。
- Micro Focus の `ARITHMETIC"VSC2"`、`"ENTCOBOL"`、`"OS390"`（日本語版 Visual COBOL 8.0 の HRCDRHCDIR1A、英語版 Enterprise Developer 2.1 の HRLHLPDF603S005（以下で引用）と日本語版 Visual COBOL 8.0 の同じページ）：メインフレームの中間結果です。`"VSC2"` では Enterprise COBOL の `ARITH(COMPAT)`、つまり「the same results as COBOL/370 1.1, thru COBOL for OS/390 & VM 2.1」（その 6.4 の移行ガイドの表 24）、ほかの 2 つでは `ARITH(EXTEND)` と同じ 31 桁のものです。小数点の前か後が 18 桁を超える中間結果と浮動小数点の中間結果は、Micro Focus がメインフレームのように切り捨てなくなるので、これらの指令ではそのような式を拒否します。
- Micro Focus の `ARITHMETIC"OSVS"`：OS/VS COBOL の中間結果です（`run.arithmetic = "os-vs"`）。Enterprise Developer 2.1 の HRLHLPDF603S005 は、規則は「are documented in appendices of the IBM VS COBOL for OS/VS manual」と述べています。IBM VS COBOL for OS/VS Release 2.4、GC26-3857-3（1983）の付録 D「Intermediate Results」、419 から 421 ページです。付録が述べていないことは拒否します。cobaltite-interp の `micro_focus.rs` のテスト `os_vs_arithmetic` が以下の各点を固定しています。
  - 小数点の前の桁数：中間結果が取りうる最大値の桁数です。データ項目はその PICTURE の値（9V99 なら 9.99）、リテラルはそれ自身の値、除数は 0 でない最小の値で数えます（420 ページ）。そのため `L PIC 9(18)` で `L * 1` は 18 桁で、VS COBOL II では 19 桁になります。
  - 小数点の後の桁数：`+` と `-` では d1 と d2 の大きいほう、`*` では d1 + d2、`/` では dmax、整数リテラル n による `**` では d1 × n です（420 ページ）。VS COBOL II では商は d1 − d2 が dmax より大きければ d1 − d2 桁の小数を持ちます。
  - 図 105（421 ページ）は VS COBOL II と同じく 30 桁に切り捨てます。スキャンのテキスト層では図が崩れているので、ページの画像で読みました。
  - 最後の演算は受け取り側に直接格納します。420 ページの例の「ADD ir5 TO ir1 yielding Y」のとおりです。受け取り側が複数ある場合と、ない場合（条件）は、これも中間結果になります。受け取り側への格納は中間結果ではないので、図 105 もその 30 桁も適用されません。
  - オペランドが 1 組だけの文は “when the TRUNC option is specified for COMPUTATIONAL items” のとき中間結果を生じます（419 ページ）。テスト `os_vs_single_pair` がこれを固定します。
    - TRUNC は COMPUTATIONAL（2 進）の受け取りフィールドに格納する値を PICTURE に切ります（67 ページ）。Micro Focus の既定値 `TRUNC"ANSI"` も `COMP` 項目に対して同じです。そこで、そのような項目へのオペランド 1 組は上の規則で中間結果として計算します。
    - 別の受け取り側への `COMP` オペランドも当てはまるかは、419 ページは述べていません。両方の読み方で同じ値を格納する場合だけ実行し、そうでなければ拒否します。
    - そのような項目を商とする `REMAINDER` 付きの `DIVIDE` は、中間結果なら別の値を格納する場合に拒否します。商は剰余とともに受け取り側に対して計算するからです。剰余は受け取り側に切った商から計算します（HRLHLHPDF80E、170 ページ）。中間結果の桁がそれより多いときも同じです。
    - オペランドの組は文で数えます。`B ** 3` は積として計算しますが 1 組です。
  - `"VSC2"` と同じく、小数点の前か後が 18 桁を超えるものと浮動小数点は拒否します（HRLHLPDF603S005）。受け取り側への格納（中間結果ではない）についても、Micro Focus が 18 桁を超えてどう計算するかはこのページに書かれていません。
  - 付録がどうなるかを述べていないので拒否するもの：図 105 が小数点の前の桁を切ること。小数点の前の桁数が確定しないときに図 105 が小数を切ること、つまり減算や符号付きの数の加算の後（最大値の和か、結果が取りうる最大値か）や、`ROUNDED` が加える「may」の整数 1 桁があるとき（419 ページ）。`ROUNDED` の小数 1 桁を dmax に数えると中間結果が変わる場合の `ROUNDED`。1 から 30 の整数リテラル以外を指数とする `**`（420 ページはそのべき乗の小数を dmax 桁としますが、値の計算方法を述べていません）。組み込み関数と、演算を含むその引数（OS/VS COBOL には組み込み関数がありません）。`COMP-5` など、PICTURE より多くの桁を持てる項目。浮動小数点の受け取り側への式。
  - Enterprise COBOL 6.4 の Migration Guide は、`MULTIPLY` と `DIVIDE` の `ON SIZE ERROR` が中間結果にも効いたことを加えています。ここでは大きすぎる中間結果は生じません。図 105 が小数点の前の桁を切る場合は拒否するからです。
  - Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir は「Truncate according to the rules of OS/VS COBOL」とだけ述べています。
  - HRLHLPDF603S005 が挙げるもう 1 冊、COBOL for OS/390 & VM 2.2 Programming Guide（SC26-9049-05、付録 A、559 から 567 ページ）は COBOL/370 以降の規則、つまり `"VSC2"`、`"ENTCOBOL"`、`"OS390"` の規則を示しており、OS/VS COBOL については何も述べていません。
- Micro Focus の `NOSEG`（HRCDRHCDIR5V）：すべてのセグメント番号を 0 とみなすので、独立セグメントはなく、セグメント内の `ALTER` は変えたままになります（`run.independent-segments = "as-left"`）。
- Micro Focus の `TRACE`（HRCDRHCDIR71）：`NOTRACE`（デフォルト）では `READY TRACE` と `RESET TRACE` は何もしません。`TRACE` では拒否します。段落と節の名前をどう表示するかをページが述べていないからです。終止符とともに単独の行にあるときも文で、終止符は前の `IF` を終わらせます（HRLHLHDEBU08、HRLHLHDEBU09）。注記である `ENTER` の終止符も同じです（HRLHLHPDF901）。[ガイド](../../using/directives.md#単独の行にある-ready-tracereset-traceenter)を参照してください。
- Micro Focus の `REPORT-LINE"n"`（HRCDRHCDIR5M）：報告書の 1 行は `n` 文字まで、デフォルトは 256 です。それより長い行は拒否します。どうなるかを述べるマニュアルがないからです。`PAGE LIMIT` のない報告書で報告書見出しに `NEXT PAGE` があるものは、Micro Focus では拒否します。ページをその限度まで空行で埋めるからです。
- Micro Focus の `RECMODE"OSVS"`、`"VSC21"`、`"VSC22"`（Visual COBOL 8.0 の HRCDRHCDIR5H）：ファイルのレコードが固定長になるのは、すべてのレコードが同じ長さで記述されている場合だけです。`RECORD CONTAINS n` は、`RECMODE"COBOL370"` などのように固定長にはしません（`run.files.record-contains = "by-records"`）。`RECMODE"RMCOBOL"` も同じで、さらに `RECORD CONTAINS` の範囲は、すべてのレコードが同じ長さで記述されていてもレコードを可変にします（`"by-records-or-range"`）。`RECMODE"V"` では、`RECORDING MODE F` で固定にしない限り、すべての順編成ファイルのレコードは可変で、長さがファイルに入ります（`"variable"`）。
- 変えるものを文法が持っているので、効果なしとして受け付けるもの：`OSVS`、`DOSVS`、`MVS`、`OS390`、`ENTCOBOL`、`COBOL370"n"` はそれらのコンパイラの語を予約し、そのページはデフォルトの `DBSPACE` と `DBCS"3"` のほかに何も挙げていません（HRCDRHCDIR4Y、8N、8Y、91、9D、8L）。ただし `COBOL370` は、さらに `PROCEDURE-POINTER` の項目を 8 バイトにします（上の Micro Focus のアドレスを参照）。`VSC2"n"` は VS COBOL II の語を予約し、`"1"` と `"2"` ではそのリリース 1.0 と 2.0 にない構文を取り除きます（HRCDRHCDIR76）。`DBCS"n"` と `DBCSSOSI`（HRCDRHCDIR2I、8M）は DBCS リテラルとデータ項目の書き方を述べるだけで、それらは Micro Focus では拒否します。
- Micro Focus で拒否するもの：`BS2000`（HRCDRHCDIR1K。Server Express 2.0 と 2.2 SP1 の cyadir も同じ）。そのページはコンパイラの特定の機能を変えると述べるだけで、どれかを述べていないからです。「Siemens BS2000 COBOL Syntax Support」（Server Express 4.0 SP2 と Net Express 5.0 の lhdsni01）は、これで動作が変わる構文を挙げていますが、ここでは支援しておらず、残りは Siemens のマニュアルに譲っています。`SWITCH-TYPE"3"`（HRCDRHCDIR6V）。BS2000 COBOL のスイッチ `TSW-n` と `USW-n` のためのもので、BS2000 のランタイム アドオンが必要で、それを説明するマニュアルがないからです。
- ここのマニュアルでは説明が足りないために拒否している Micro Focus の指令（`COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD`、`BS2000`、`SWITCH-TYPE"3"`、`ARITHMETIC"OSVS"`、`PERFORM-TYPE"MVS"`、`RTNCODE-TYPE`、`DPC-IN-DATA`）をウェブで検索しました。どこをどの語で探したかの記録は [evidence.md](../../evidence/micro-focus.md#mf-refused-directives-web) にあります。見つかったもの：
  - `RTNCODE-TYPE` と `DPC-IN-DATA` のページ（Visual COBOL 11.0 の GUID-A34A0AD2、GUID-CBAA6E54）。これらは今はサポートします。
  - `COBFSTATCONV` については、状態を変換するのは環境変数 `COBFSTATCONV` が指すプログラム（16 ビット、Object COBOL 4.1 §4.6.1）か、ファイル ハンドラーのオプション `CONVERTSTATUS`（Enterprise Developer 11.0 の BKFHFHFSTAS007、HRFLRHEXFH0V。REUZE Developer 6.0d）だけで、後者は `hoststat` で IBM の状態を返しますが、その状態はどこにも一覧がないので、どちらかを使う実行は[拒否します](#cobfstatconv)。
  - `HOSTFD` については、COBRT114 と COBRT203（HRERRHRERR2B、4D）が存在しないレコード領域を考えられる原因の一つとして挙げるだけなので、`OPEN` の外でのアクセスは点 `UFI039` になります。
  - `INDD` についての旧ナレッジベースの記事二つ（KB 3780 を含む）は、そのページの内容しか述べていません。
  - ほかの指令については、それ以上のものは見つかりませんでした。
- Micro Focus の `TRUNCCALLNAME"n"`（HRCDRHCDIR99）：`CALL` が呼び出すプログラムの名前は、リテラルでも項目の中でも `n` 文字に切り詰められます。同じソースの中のプログラムの名前も切り詰めるかどうかは、マニュアルに書かれていません：そのようなプログラムが、ほかの名前を切り詰めたものと同じ名前を持つ場合、または名前が、切り詰めた名前を収められる項目の中にある場合、その呼び出しは拒否されます。`n` 文字を超える名前の `CANCEL` と `ENTRY` は拒否されます。そのページは `CALL` が呼び出す名前についてしか述べていないからです。
- Micro Focus の `DPC-IN-SUBSCRIPT`（HRCDRHCDIRCG）：`DECIMAL-POINT IS COMMA` のとき、`A(1,2)` のように添字の中の数字の間にあるコンマは小数点になります。その場合、添字は拒否されます。コンマの横に空白があれば、`A(1, 2)` のように区切り記号になります。
- Micro Focus の `DPC-IN-DATA`（Visual COBOL 11.0 の GUID-CBAA6E54）：`DECIMAL-POINT IS COMMA` のとき、デフォルトの `"XML"` では `XML GENERATE` が、`"JSON"` では `JSON GENERATE` が、`"ALL"` では両方が、数値の小数点をコンマで書きます。`NODPC-IN-DATA` ではどちらもそうしません。IBM では `JSON GENERATE` はこの句に「かかわらず」ピリオドを書き（Enterprise COBOL 6.4 の Language Reference）、`XML GENERATE` の小数のある数値は拒否したままです。
- Micro Focus の `NOMF`（HRCDRHCDIR4E）：30 文字を超える名前は拒否されます。そのページは `LANGLEVEL"10"` 以下でデータ名を 30 文字に切り詰めるとしていますが、`NOLANGLEVEL` がどのレベルかは述べていないからです。
- Micro Focus の `LANGLEVEL"n"`、`MFLEVEL"n"`、`MF"n"`（HRCDRHCDIR4E）：1 からそのリリースのレベルまで、すべてのレベルを受け付けます。
  - 予約語を選びます。`"7"` は `DBCS"2"` を、それより上のレベルは `DBCS"3"` と `DBSPACE` を設定します。`"7"` までは `NODBSPACE` が既定で（HRCDRHCDIR2J）、前後どちらにあっても `DBSPACE` を決める指令が優先します。レベル 8 と 9 の製品には[別の規則](#製品ごとの-dbspace)があります。
  - `"10"` までは、30 文字を超えるデータ名を拒否します。ページがそれを切り詰めるとしているからです。レベル 11 の製品は除きます。そのページにこの記述はなく（cyadir）、語は 31 文字まで許されます（lrclan）。
  - レベル 10 までの製品では、どの指令があっても、30 文字を超える名前を拒否します。ファイルや手続きの名前も同じです。語は "not more than 30 characters" です（Object COBOL 4.1 の lrclan）。
  - `INITIALIZE` がポインタとオブジェクト参照を `NULL` にするのは、`"15"` 以上のとき、または `INITPTR` があるときだけです（[execution](execution.md)）。
  - 字類条件 `ALPHABETIC` は変えません。既定の `ANS85` では小文字も英字です（HRCDRHCDIR18、cyadir）。小文字を受け付けないのは `--dialect MF:LEVEL-1` と `MF:LEVEL-2` だけです。`MF"3"` がそれを加えたからです（COBOL for UNIX for HP MPE/iX の compatibility-guide-90）。
  - レベルなし：レベル 10 と 11 の製品では、予約語と `DBSPACE` も含めて `MF"10"` です（cyadir）。ほかの製品では、変えうるレベル、`DBCS`、`DBSPACE` の後にあれば拒否します（[UDI070](../../unspecified-behaviour.md#登録済みの点)）。
  - 一覧に `MF` か `NOMF` がある `DIALECT` は、その前のレベルに取って代わります。
  - 拒否するもの：リリースのレベルでない数、レベル 10 と 11 での `"11"`（`EARLY-RELEASE` が必要なため。Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir）、指令の手引きが見つからなかった Net Express 3.0 と 3.1 での `"11"`、最初のコード行より後の指令。
  - テスト：`micro_focus_levels_hrcdrhcdir4e_hrcdrhcdir2j`、`micro_focus_without_a_level_cyadir_hrcdrhcdir4e`、`micro_focus_pointers_by_level_hrlhlhpdf90b_guid_71314ec2`（cobaltite-rules）、`levels_of_micro_focus_hrcdrhcdir4e`（cobaltite-interp、cobaltite-java）。設定のしかた：[input](../../using/input/README.md#レベルlanglevelmflevelmf)。
- Micro Focus の `FOLD-CALL-NAME"UPPER"`（HRCDRHCDIR3F）：`CALL` と `CANCEL` が使う名前は大文字になります。`CASE` がない場合にもそうなるからです。`FOLD-CALL-NAME"LOWER"` は `CALL`、`CANCEL`、`ENTRY`、`PROGRAM-ID` の名前を小文字にします（規則 `run.program-names = "lower-case"`）。そのため、これがあるプログラムとないプログラムは、ファイル名が大文字と小文字を区別するシステムと同じく、名前で互いを見つけられません。
- Micro Focus の `CASE`（HRCDRHCDIR1R）：ほかのプログラムの中にないプログラムの名前と `ENTRY` の名前は、大文字と小文字を区別します（`run.program-names = "same-case-outside"`）。内部プログラムの名前は区別しません（Enterprise Developer 2.1 の HRLHLHPDFX02）。
  - `platform = "unix"` では、レベル 16 以降と `MF` だけのときにこれが既定です。ほかの場合の既定は `NOCASE` です（[何が変わるか](../../using/program-names.md#the-default-on-unix)）。
  - `FOLD-CALL-NAME` と一緒に使うと、`CALL`、`CANCEL`、`ENTRY`、`PROGRAM-ID` の名前は `CASE` がないときと同じように変換されます。`SET … TO ENTRY` の名前は書いたとおりのままで（HRCDRHCDIR3F）、変換後の名前と比べます（`"upper-case-but-set"`、`"lower-case-but-set"`）。
  - 名前は文のあるファイルの指令に従います。`ENTRY` の名前も同じです。
- Micro Focus の `MFCOMMENT` と `NOMFCOMMENT`（HRCDRHCDIR4F）はどこにでも指定できます：そこ以降、1 桁目が `*` の行はコメント行になるか、ならないかが変わります。`SOURCEFORMAT"FREE"` は `NOMFCOMMENT` を設定します。1 桁目が空白より小さい制御文字の行もコメント行です（Visual COBOL 8.0 の HRLHLHINTR01U905 と HRLHLHCPRO01U979 の一連番号、および Net Express 3.0 から 4.0 と Server Express 2.0 の `lrintr` と `lrcpro`）。ほかの方言は変わりません（テスト `control_characters_by_sequence_numbers`）。
  - 1 桁目のタブは、既定の `SOURCETABSTOP`（HRCDRHCDIRCE）によって先にタブ位置まで展開されるため、その行はプログラムテキストで、そのタブ位置から始まります。`NO-SOURCETABSTOP` のときは、タブは空白より小さい 1 文字のままで、その行はコメント行です。
  - この順序をそのまま述べたページはありません。根拠は間接的です：Upgrading to Visual COBOL for Visual Studio 10.0 の「Building the project」（Upgrading_to_VC_for_VS_100.pdf の 15 ページ。Cumulative Changes from Net Express to Visual COBOL for Visual Studio 10.0 の 148～149 ページにも同じ文があり、HTML ページは GUID-66D06BD6）によると、COBOL のタブは 8 文字、IDE のタブは 4 文字なので、コード行が 8 桁目ではなく一連番号領域と標識領域（1～7 桁目）から始まることがあり、`SOURCETABSTOP(n)` でそれを直せます。n はコンパイル時にタブを展開する空白文字数です。つまり領域はタブを展開した後で決まります。
  - Visual COBOL 3.0 for Eclipse 日本語版の GUID-52F3D647 も同じ内容です。Net Express 5.1 WP1 の `rhcdirce`（「チェッカーで解析されるとき」）も同じだと報告されていますが、reference/ にはありません。
  - 調べたがこの順序について記述がなかったもの：HRLHLHINTR01U903、U904、U906、U907、U008、U999、HRLHLHCPRO01U065、U066、U070、U981、U989、`MFCOMMENT`、`SEQCHK`（HRCDRHCDIR5W）、`RESEQ`（HRCDRHCDIR5O）、`SOURCEFORMAT`（HRCDRHCDIR63）、Server Express 4.0 SP2 の互換性ガイド。
- Micro Focus の `ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE`、`REMOVE` は、`$SET` にあってもソースの外から来ても、その位置から予約語を変更します（Visual COBOL 11.0 の HRCDRHCDIR12、13、4C、50、5L、および Server Express 2.0 の `cyadir.htm`）。`ADDRSV "w" ...` は 1 つ以上の語を予約します；`REMOVE "w" ...` はそれらを一覧から外し、名前として使えるようにします。`ADDSYN "r" = "w"` は予約されていない語を予約語 `r` の代わりにします；`OVERRIDE` は 1 組以上についてそうし、その後 `r` は予約語ではなくなります；`MAKESYN "r1" = "r2"` は予約語 `r2` を `r1` の代わりにします。`=` の前後には空白が必要です。`cob` がオプションで受け付ける `==` は、`$SET` では拒否します。予約語でない語には別名を付けられず、予約語を `ADDSYN` や `OVERRIDE` の新しい語にすることもできません；そのような指令は誤りです。これらはコンパイラと比べてはいません。規則の `[names.words]` は Micro Focus にも使えます。

- **効果がない**のは、リスト、メッセージ、速度、プログラムのリンク方法に関するもので、たとえば `LIST`、`MAP`、`OPT` です。これらは [directives/MF.toml](../../../../crates/cobaltite-rules/directives/MF.toml) の `nothing = true` の形です。既定値だけがこちらの動作と一致するもの、たとえば Micro Focus の `EBC-COL-SEQ"1"` もそこにあります。Micro Focus では、これらは `DIALECT"MF"` の設定（HRCDRHCDIRB7）と、Visual COBOL 11.0 のマニュアルにおけるほかの各指令のページに書かれた既定値（`TERMPAGE` や `CANCEL` など）です。ただし、それが別の設定に依存しない場合に限ります。
- **その他のものはすべて** `run` と `java` で**拒否されます**。サポートしていないのか、わかっていないのかにかかわらず、その位置が示されます。`check` はそれらについて不確かであるというメッセージを出します。ただし、拒否が[マニュアルが定めていない動作](../../unspecified-behaviour.md)の登録された点のもの、たとえば 2.3 の CHECKREFMOD（`UDI008`、GUID-874F9C72）であれば、そのコードを持つ種類 `unspecified` のエラーとなり、`check` は 1 で終了します。
- IBM では、オプションはファイル内の次のプログラムに適用され、その次のプログラムは改めて開始します。Micro Focus と GnuCOBOL では、その後に続くすべてのプログラムに適用されたままになります。本来適用されるべきものに対してファイル内で遅すぎる位置にあるオプション、たとえば二つのプログラムの間の `$SET NOTRUNC` は拒否されます。
- 一回の実行の中のプログラムが異なるオプションを持つことができます。それぞれが自分のオプションに従います。
- 6.4 の Programming Guide（SC27-8714-03）のそれぞれのページで確かめた IBM のオプション（テスト `ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386`）：
  - `CBL` と `PROCESS` の `MDECK` は拒否します："You cannot specify the MDECK option in a PROCESS (or CBL) statement"（386 ページ）。既定の `NOMDECK` は、`NOADATA` や `NOEXIT` と同じく受け付けます。
  - 既定の `NOJAVAIOP`（`NOJIOP`）は効果なしで受け付けます（379 ページ）。`JAVAIOP`（`JIOP`）は引き続き拒否します。
  - 数字、`A B C D E G N P R S U V X Z` のいずれかまたはその小文字、空白、`* + - / , . ; ( ) " =` のいずれかを指定した `CURRENCY` は拒否します。定数はこれらであってはならないためです（358 ページ）。
  - `CURRENCY` の定数は大文字小文字をそのまま保ちます：`CURRENCY('f')` では記号は `F` ではなく `f` です（358 ページ；テスト `ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358`）。定数は引用符かアポストロフィで囲む必要があるので、`CURRENCY(F)` と表意定数は拒否します。ヌル終了定数、DBCS 定数、国別定数も拒否します。
  - ページが認めているので、16 進定数は受け付けます：`CURRENCY(X'24')` は `$` です。そのバイトは、`CURRENCY SIGN` 句と同じく、ソースのエンコーディングの文字として読みます。そこで 1 文字にならないバイトは拒否します。
- `TRUNC(OPT)` は `TRUNC(STD)` と同じですが、`open` という印が付きます：数値が PICTURE に収まる場合にだけ、結果は確実です。
- `ARITH(EXTEND)` は 31 桁で計算します。浮動小数点は、`ARITH(COMPAT)` と同じく計算される場合（下記）を除き、これがあると拒否されます。正確でないべき乗も同様です。`INTDATE(LILIAN)` と一緒の `COMBINED-DATETIME` も同様です。
- `cobaltite java` は `ARITH(EXTEND)` を拒否します。`DISPSIGN(SEP)` は変換します。
- `cobaltite java` は `SSRANGE(ZLEN)` での部分参照を、部分を読む場所と部分へ転記する場所では、インタープリターと同じく実行します（両者を比べる cobaltite-java のテスト `ibm_parts_of_length_0`）。`OCCURS DEPENDING ON` で大きさが変わる集団項目の中と、`CALL` の引数（BY REFERENCE でも BY CONTENT でも）では拒否します。Micro Focus の `SSRANGE"3"` も同じで、このテストはそれも確かめます。
- `SSRANGE(ZLEN)` では、プログラムの実行時に部分参照の長さが 0 になることがあります（6.4 の Programming Guide の "SSRANGE"）。開始位置は依然として項目の中でなければなりません。そのような部分は 0 文字の項目であり、文はそれを任意の大きさの項目についての規則で扱います：そこからの `MOVE` は転記先を空白で、転記先が数値であればゼロで埋め、そこへの `MOVE` は何も変えず、比較ではそれを空白とみなし、`DISPLAY`、`STRING`、`INSPECT` はその中に何も見つけません。長さとしての定数 0 は、Language Reference が正の長さを求めているので、いずれにせよ誤りです。それ以外の場合、長さは 1 以上でなければならず、そうでなければプログラムはエラーで終了します。`ABD` と `MSG` は検査が失敗したときに何が起こるかを示すだけで、ここではどちらの場合もエラーです。
- IBM の既定である `NODYNAM` では、定数による `CALL` はそのプログラムを呼び出し側のプログラムの一部にし、`CANCEL` はそれに何もしません。そのように呼び出され、さらに項目による `CALL` や `DYNAM` で動的にも呼び出されるプログラムは二つ存在することになり、そうなった時点で拒否されます。プログラムのアドレスへの `SET` も、同じ方法でプログラムを見つけます。
- IBM の既定である `PGMNAME(COMPAT)` では、他のプログラムに含まれないプログラムの名前はそのモジュールの名前です：大文字にし、8 文字で切り、ハイフンごとに `0` にし、先頭が英字でなければ英字にします。`PGMNAME(LONGUPPER)` は切らず、`PGMNAME(LONGMIXED)` は定数から書かれたとおりに取ります：そこでは語である `PROGRAM-ID` は拒否されます。動的な呼び出しと `CANCEL` は、オプションにかかわらず、そのようなプログラムをモジュールの名前で見つけます。他のプログラムに含まれるプログラムの名前は大文字だけです。
- IBM の既定である `QUALIFY(COMPAT)` では、名前は 1985 年の規格の規則で一意でなければならず、他のコンパイラについても同様です；cobc 3.2 は任意の `-std` でそうします。`QUALIFY(EXTEND)` では、名前とそれを含むすべての集団項目の名前の組が、意図された項目を指します。別の項目がそれらの名前をより多くの名前の中に持っていても同様です。レベル 01 の項目では名前だけです。
- `NOZWB` では、`USAGE DISPLAY` の符号付き整数は、`DISPLAY` が表示するのと同じく符号を数字の中に含めた形で文字と比較されるので、`SPACES` と比較できます。IBM の既定である `ZWB` では、符号なしで比較されます。PICTURE に `P` を持つ項目はどちらの場合も符号を失い、符号が独立した文字である項目は `NOZWB` では拒否されます。その場合に何が比較されるかをマニュアルが示していないためです。`cobaltite java` は `NOZWB` でのそのような比較を拒否します。
- `NOADV` では、`ADVANCING` 付きで書き出されるファイルの各レコードの最初のバイトはプリンタの制御文字のためのものであり、書き出されません。その場合 `LINAGE` または `REPORT` を持つファイルは拒否されます。そのレコードがそのバイトを持つかどうかをマニュアルが示していないためです。
- `VLR` は、長さの異なるレコードを持つ順ファイル、相対ファイル、索引ファイルのレコードのためのものです。既定の `VLR(STANDARD)` では、`READ` はプログラムのレコードより短いまたは長いレコードに対して `FILE STATUS` を 04 にします。`VLR(COMPAT)` では、レコードが `RECORD VARYING FROM … TO …` に、またはこの句が指定しない場合はプログラムのレコードに合わないときにそうします。これは 6.4 の Programming Guide の "VLR" の表です。6.4 の Language Reference が各 `READ` についてそう定めている（"READ statement notes"、および "File status key" の 04）ので、相対ファイルと索引ファイルにも適用されます。また 6.4 の Migration Guide の表 11 は VSAM ファイルについて 04 を挙げています。領域より長いレコードを持つ相対ファイルや索引ファイルはここでは開けない（39）ので、レコードが切られることはありません；マニュアルはそれ以上のことを示していません。各レコードの前に長さを持たない、長さが一つのレコードの順ファイルは、依然として不完全な最後のレコードについてだけ 04 を返します。
- 拒否されるもの：2 進項目に対する `ABD` 付きの `NUMCHECK`。つまり `BIN` 付き、データの型の指定なし、または複数の型を指定して `BIN` も `NOBIN` もない場合で、それらについては 6.4 の Programming Guide の "NUMCHECK" が示していません。`COMP-5` 以外の 2 進項目で、その数値が PICTURE より多くの桁を持つものは、送出し側項目として使われた場所でプログラムを終了させることになります。マニュアルは、それがどの使い方かを示していません：6.4 の Language Reference は、2002 年の規格がその用語を定義したと述べているだけです。2 進項目が添字として、部分参照の中で、`OCCURS DEPENDING ON` の目的語として、`CALL` の引数として（そこの "Restriction" は `BY REFERENCE` について `ZON` と `PAC` だけを挙げている）、あるいは `PERFORM … TIMES` と `VARYING`、`SET`、`SEARCH`、`GO TO … DEPENDING ON` の中で検査されるかどうかは示されていません。メインフレームが検査しないところで検査したり、その逆をしたりすれば、続行するはずのプログラムを終了させたり、その逆になったりします。
  - 同じデータの型の規則で、ゾーン 10 進またはパック 10 進の数値に対する `ABD` 付きの `NUMCHECK` も拒否します。そのような無効な数値はここでもプログラムを終了させます（上述の規則 `run.invalid-zoned`）が、終了するのはその値が読まれる場所で、`NUMCHECK` が検査する場所ではありません：各文の前に各送出し側項目を検査し、`ALPHNUM` では数値へ転記される英数字の送出し側項目も検査し、`LAX` では一部の値を有効とみなします（6.4 の Programming Guide の "NUMCHECK"、SC27-8714-03、388-390 ページ）。
  - `MSG` 付きの `NUMCHECK` は効果がありません。メッセージを加えるだけだからです。
- コンパイラーが `NUMCHECK` のどの検査を取り除くかも、マニュアルは示していません。そのため、そのようなデータを持つプログラムが実行時に終わるかどうかは、どのページにも書かれていない解析しだいです。2 進項目でも、ゾーン 10 進やパック 10 進の項目でも同じです。
  - 6.3 からは、コンパイル時に見つかった無効なデータはエラー・レベルのメッセージになり、"and the check is removed" です。`MSG` でも `ABD` でも同じです（6.4 の Migration Guide、GC27-8715-03、xl、172 ページ）。
  - "There may be fewer messages at higher OPT levels"（6.4 の Programming Guide、389 ページ）。
  - 調べた記録は [evidence.md](../../evidence/README.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove) にあります。
- `ARITH(EXTEND)` では、受け取り側とオペランドがすべて `COMP-1` か `COMP-2` の項目で、乗算とべき乗のない算術文を実行します。`ARITH(COMPAT)` と同じく単精度か倍精度で計算されるからです（6.4 の Programming Guide の "Floating-point data and intermediate results"、SC27-8714-03、800 ページ）。
  - その中に浮動小数点定数か外部浮動小数点項目があると拡張精度になり、拒否されます。
  - cobaltite-interp のテスト `ibm_extended_floats_sc27_8714_03_p800` は、そのような文を両方のオプションで比べます。コンパイルされたプログラムも同じ変換を使います。Java は `ARITH(EXTEND)` 全体を拒否します。
- 拒否されるもの：`ARITH(EXTEND)` でのそのほかの浮動小数点。浮動小数点定数との比較も含みます。これは 128 ビットの 16 進浮動小数点で計算されます（6.4 の Programming Guide の "Intermediate results and arithmetic precision" と "Floating-point data and intermediate results"）。それについてマニュアルが示していないこと：各演算の結果が何桁の 16 進数を持ち、それにどう丸められるか；固定小数点の項目がそのような数値から何桁を受け取るか（"Conversions and precision" には `COMP-1` について 9、`COMP-2` について 18 とあるが、拡張精度については何もない）；`SQRT` や `LOG` のような浮動小数点の関数の、拡張精度での結果。`ARITH(COMPAT)` では、演算の結果は上述のとおり表現できる最も近い数値とみなします；拡張精度の関数にはそれ以上のものが必要になります。

cobc 3.2 で調べてわかったこと：cobc は `$SET` と `>>SET` の後の任意の名前を受け付け、知らないもの、たとえば `TRUNC`、`APOST`、`IBMCOMP` は効果がありません。`CBL`、`PROCESS`、`>>PROPAGATE` は警告付きで無視します。こちらも同じようにします。したがって `CBL` 行や `PROCESS` 行の `DEFINE` は `>>DEFINE … AS PARAMETER` に値を与えません（`-std=default`、`ibm`、`mf` で実測；テスト `gnucobol_ignores_define_in_cbl_cobc_3_2_measured`）。読み取り側は、与えられた方言によってこの `DEFINE` と `NODEFINE` を読み飛ばします。ライブラリとして呼び出す側が方言なしで、または規則の対象とは別の方言で構文解析した場合、それらが別の扱いで読まれたまま実行するのではなく、プログラムを拒否します：GnuCOBOL の規則でそれらが効いていた場合と、IBM の規則でそれらが無視されていた場合です（6.4 の Programming Guide、SC27-8714-03、360-361 ページ；テスト `define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361`）。cobc はサポートしているがこちらがサポートしていないものは拒否されます：`ASSIGN` のその他の値と、`EXTFH` 以外のハンドラーを指定した `CALLFH`。このときファイルの各文がそのプログラムを FCD3 付きで呼び出します（GnuCOBOL 3.2 のマニュアルにあるのは "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module" だけです）。単独の `CALLFH` と `CALLFH"EXTFH"` は受け付けます。cobc 3.2 はそれがないときと同じコードを生成するからです（`-C` で実測）。`REMOVE` は拒否します。cobc 3.2 はどの `REMOVE` でも異常終了するからです（Windows では状態 127、Linux では浮動小数点例外）。[evidence.md](../../evidence/README.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove) を参照。`ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE` は、それが置かれた位置から予約語を変更します。登録集の中でも、その後に続くプログラムについても同様です。`COMP1"BINARY"` は `COMP-1` を `BINARY-SHORT SIGNED` のような項目にし、その PICTURE は考慮されません；このとき `COMP-1` の集団項目の中の `PICTURE` を持つ項目は、cobc 3.2 と同じく誤りです（実測；`GC+ACU` と `GC+RM` でも同じ；テスト `comp_1_of_a_group_is_that_of_its_items_lrm_p141_p142`）；ファイルの中の最後の `COMP1` が、どこにあってもファイル全体に適用されます（規則 `storage.comp-1`、`"float"` または `"binary-short"`）。`ASSIGN"EXTERNAL"` と `ASSIGN"DYNAMIC"` は、その後の `ASSIGN` 句の名前に適用されます。同じプログラムの中でも、`ASSIGN` と名前の間にあっても、その後に続くプログラムについても同様です。`ASSIGN"EXTERNAL"` の後では、そのような名前は、宣言されていない場所でデータ項目にはされません。

## 実行できるメインフレームの方言

`DIALECT"VSC23"`、`"VSC24"`、`"COBOL370"` から `"COBOL372"`、`"ENTCOBOL"`、`"OS390"` は 2.1 から実行でき、各バージョンのページの一覧を設定します（HRCDRHCDIRB3、B5、B9、BC）。利用者が変えるべきことは[ガイド](../../using/directives.md#メインフレーム方言)にあります。

| 設定するもの | 動作 |
| --- | --- |
| COBOL 3.2 とそれより前のレベルの `INDD`、`OUTDD`、`NOINDD`、`NOOUTDD` | 存在しない指令として拒否します。Object COBOL 4.1 で加わったものです（cyadir）。COBOL 3.2 の指令の一覧には `SYSIN` しかありません（COBOL for UNIX, MPE/iX 5.0 の system-reference-2-44）。 |
| 長さか種類のある `INDD`、レベル 14 から 2.2 Update 1 まで | 拒否します。そこでは値はファイルの名前だけです（HRCDRHCDIR3O）。`INDD"SYSIN"` は受け付けます。 |
| `INDD`（HRCDRHCDIR3O） | `FROM` のない、または `SYSIN` からの `ACCEPT` は[そのファイルを読みます](#indd-のファイルからの-accept)。`SYSIN` で、レコードは EBCDIC の 80 バイトです。2.1 から 2.2 Update 1 ではテキストの行です。 |
| `OUTDD`（HRCDRHCDIR4Z） | `UPON` のない、または `SYSOUT` への `DISPLAY` は、ファイル `SYSOUT` に[書きます](#outdd-のファイルへの-display)。2.1 から 2.2 Update 1 ではテキスト行です。それより後では 121 バイトのレコードで、この点を `unguaranteed` にしないかぎり、何も実行する前に拒否します（`UDI030`）。ほかの装置はこのファイルを使いません。`DIALECT` の後の `NOINDD` と `NOOUTDD` は取り消しになり、前にあれば効きません。 |
| 値のない `STICKY-LINKAGE`（HRCDRHCDIR6S）：2.1 から 2.2 Update 1。`"ENTCOBOL"` と `"OS390"` を除く | ページには `"1"` と `"2"` しかないので、パラメーターのあるプログラムは、どちらかが `DIALECT` の後に来るまで拒否します（`UDI075`）。 |
| `"ENTCOBOL"` での `PRESERVECASE`：2.3 までの省略値（HRCDRHCDIRC9） | `XML GENERATE` の名前は大文字と小文字を保ちます。`DIALECT` の前か後に `NOPRESERVECASE` があれば別です。 |
| `CHARSET"EBCDIC"`（HRCDRHCDIR1Q） | 単独で与えたときと同じです。 |
| `cobaltite java` の場合 | `CHARSET"EBCDIC"`、`MAPNAME`、`NOTRUNC` と、同じ名前の方言の `ARITHMETIC"ENTCOBOL"`、`"OS390"` を拒否します。`DIALECT` の後に `CHARSET"ASCII" NOMAPNAME TRUNC` を書き、この 2 つの方言では `ARITHMETIC"VSC2"` も書けば変換します。 |
| `FDCLEAR`（HRCDRHCDIR35）と `DEFAULTBYTE"0"` | `WRITE` のたびにレコード領域は `LOW-VALUES` になります。キーが無効なときは除きます。 |
| `HOSTFD`（HRCDRHCDIR8S）、ページにあるバージョンで | 単独で指定したときと同じです。レコード領域はファイルが開いている間だけあります。 |
| `FCDCAT` | 省いています。上を参照。 |

`DISPSIGN`（GUID-D16C5A95）は 4.0 からあり（Server Express から Visual COBOL 12.0 への Cumulative Changes、63 ページ）、IBM メインフレームの方言でだけ効きます。

| 値 | `DISPLAY` が表示するもの |
| --- | --- |
| `"COMPAT"`、省略値 | IBM の `DISPSIGN(COMPAT)` と同じく、メインフレームと同じ符号です。最後の数字に入り、`PIC S9(3)` の -12 は `01K` です。`cobaltite java` は `CHARSET"EBCDIC"` も `SIGN"EBCDIC"` も変換しないので、これを拒否します。`SEPARATE` の符号は表示します。 |
| `"SEP"` | 前に付く符号です：`-012`、`+012`。 |
| `"ROCKET"`、11.0 から（gwe1742953112886） | このような方言がないときと同じく、データ定義による符号です。`012-`、`SIGN LEADING`、`COMP-3`、2 進項目では `-012` です。 |

- `COMP` は PICTURE より 1 桁多く表示します。これらの方言が `NOTRUNC` を設定するためです。
- 方針のどのレベルでも拒否するもの：`SIGN"ASCII"` での符号付きの数の `"COMPAT"`（`UDI076`）。そのバイトはメインフレームの文字と違います。先に `USAGE DISPLAY` に変換される `COMP`、`COMP-3`、`COMP-5` も同じです（HRLHLHPDF80D）。独立した符号は除きます。`SIGN TRAILING SEPARATE` の `"SEP"`（`UDI077`）。ページは符号を常に前とし、Cumulative Changes（28 ページ）はデータ定義によるとしています。
- 3.0 より前と、このような方言がないときは、符号は独立した文字です（HRLHLHPDF80D）。3.0 では、このような方言のとき、`USAGE DISPLAY` の数字に含まれる符号を格納されているまま表示し（Visual COBOL 3.0 のリリースノート、2879364）、2 進項目の符号は独立しています。
- 符号付きの `COMP-3` は、4.0 より前のこのような方言と、`DIALECT` なしの `VSC2`、`OSVS`、`DOSVS`、`COBOL370`、`ENTCOBOL`、`MVS`、`OS390` では、実行の前に拒否します（[`UDT078`](../../unspecified-behaviour.md#登録済みの点)）。ベンダーの KB 2315 はそこで符号を表示しないとし、マニュアルは独立した符号としているためです。[対処](../../using/numbers.md#メインフレームの指令と-comp-3)。
- `DISPSIGN` のほかの値は拒否します。`"ROCKET"` も 11.0 より前では拒否します。

レベル 11 から 15 では、メインフレームの方言をすべて拒否します。ここで実現しているのは 2.1 以降の一覧だけだからです。

テスト：cobaltite-interp の `micro_focus_dialects.rs` の `mainframe_dialects_run_hrcdrhcdirb3_b5_b9_bc`、`display_with_outdd_hrcdrhcdir4z`、`accept_with_indd_hrcdrhcdir3o`、`sticky_linkage_without_a_value_hrcdrhcdir6s`、`signs_with_dispsign_guid_d16c5a95`、`dispsign_of_ascii_and_trailing_signs_guid_d16c5a95`、cobaltite-java の `mainframe_dialects_hrcdrhcdirb3_b5_b9_bc_guid_d16c5a95`、コンパイルしたプログラム `entcobol-mf`、`entcobol-sep-mf`、`compile.rs` の `mainframe_dialects_refused_when_compiling_as_run_does_hrcdrhcdir4z_hrcdrhcdir3o_hrcdrhcdir6s`、`directive_cases.txt` のプログラム `mdn-040` から `mdn-069`。

## INDD のファイルからの ACCEPT

Micro Focus の `INDD` では、`FROM` のない `ACCEPT` と、`SYSIN` またはその呼び名からの `ACCEPT` は、外部ファイルの `READ` です（HRCDRHCDIR3O）。`cobaltite run`、コンパイルしたプログラム、Java で同じ動作です。

| 項目 | 動作 |
| --- | --- |
| ファイル | `INDD` が示す名前、省略値は `SYSIN` です。ほかの外部ファイル名と同じように対応付けます（環境の `dd_SYSIN`、`DD_SYSIN`、`SYSIN`）。最初の `ACCEPT` が開き、実行単位のすべてのプログラムが同じファイルを続けて読みます |
| レコード | 省略値は 80 文字です。省略値の `L` はテキストの行で、[プラットフォームの設定](../../using/copybooks.md#プラットフォームを設定する)が必要です（BKFHFHORGSS005）。`R` はその長さのレコードで、間には何もありません。`CHARSET"EBCDIC"` では、`L` は ASCII から変換し、`R` は EBCDIC です |
| レコードより長い行 | Object COBOL 4.1 では、行の残りを捨てます："larger records are truncated to these maximums"（cyadir の `SYSIN`。`INDD` の省略値はその設定です）。Net Express 3.0 と Server Express 2.0 以降はそう述べるページがないため、`READ` と同じくそこで実行を止めます。規則は `run.files.longer-in-indd-outdd` です |
| 短い項目 | 先頭の文字を受け取り、レコードの残りは捨てます（HRLHLHPDF801） |
| 長い項目 | いっぱいになるまで次のレコードを続けて読みます（HRLHLHPDF801） |
| ファイルがない | その `ACCEPT` で、`OPEN` の状態 35 を示して実行を止めます。このファイルには `FILE STATUS` も宣言手続きも指定できません |
| ファイルの終わり | どのページも述べていません。実行を止めます（`UDI078`）。`unguaranteed` では、読めなかった部分は元の値のままです |
| `COMP`、浮動小数点、DBCS、各国文字の項目 | `INDD` がない場合と同じく、何も実行する前に拒否します |
| ポインター、オブジェクト参照、ビット項目 | 文字はアドレスでもオブジェクトでもビットでもないため、何も実行する前に拒否します |
| このようなプログラムでの、`RM` があるときの `EXIT PROGRAM` | 何も実行する前に拒否します。プログラムのファイルを閉じますが、外部ファイルも閉じるかを述べるページがありません |
| 同じ名前で長さか種類が異なるプログラム | 記述が 2 つあるほかの `EXTERNAL` ファイルと同じく、`CALL` の箇所で拒否します。`cobaltite java` は一緒に翻訳することを拒否します |
| レベル 12 までの、種類の後の `A` または `E`（cyadir） | 受け付けます。`CHARSET"EBCDIC"` では、ASCII の `R` と EBCDIC の `L` を拒否します |

ほかの装置、`NOINDD`、`DATE` などは指令がない場合と同じです。テスト：`apps/cobaltite-cli/tests/mf_indd.rs`、`accept_with_indd_hrcdrhcdir3o`、`accept_with_indd_hrcdrhcdir3o_udi078`。

## OUTDD のファイルへの DISPLAY

Micro Focus の `OUTDD` があると、`UPON` のない、または `SYSOUT` かその呼び名への `DISPLAY` は、外部ファイルへの `WRITE` になります（HRCDRHCDIR4Z）。`cobaltite run`、コンパイルしたプログラム、Java で同じように動きます。

| 点 | 動作 |
| --- | --- |
| ファイル | `OUTDD` が示す名前、既定は `SYSOUT` で、ほかの外部ファイル名と同じように割り当てます（環境の `dd_SYSOUT`、`DD_SYSOUT`、`SYSOUT`）。最初の `DISPLAY` がファイルを開き、なければ作ります。ある内容は残り、テキストはその後に続きます。実行単位のすべてのプログラムが同じファイルに書きます |
| 行 | 既定の `L`：テキスト行で、[プラットフォームの設定](../../using/copybooks.md#プラットフォームを設定する)が必要です（BKFHFHORGSS005）。既定では 132 文字までです。ほかの行順ファイルと同じく行末の空白はありません。`CHARSET"EBCDIC"` では ASCII に変換します |
| 長いテキスト | Net Express 3.0 と Server Express 2.0 以降は、次の行に続きます（HRLHLHPDF80D）。Object COBOL 4.1 では、行の残りを捨てます："larger records are truncated to these maximums"（cyadir の `SYSIN`。`OUTDD` の省略値はその設定です）。規則は `run.files.longer-in-indd-outdd` です |
| `WITH NO ADVANCING` | 次の `DISPLAY` のテキストが同じ行に続きます。呼び出したプログラムのものも同じです |
| その後で実行が終わる | どのページも述べていません。実行は、そのテキストを示すエラーで終わります（`UDI079`）。`unguaranteed` ではそのテキストが最後の行になります。実行時エラーの後も同じで、テキストはそのエラーの前に示します |
| `R` | 並びを述べるページがないので、何も実行する前に拒否します（`UDI030`）。`unguaranteed` では、長さ 121 のレコードにはテキストが 120 文字、ほかの長さのレコードには入るだけ入り、その後は空白です |
| ファイルを開けない、または書けない | その `DISPLAY` で状態値を示して実行を止めます。このファイルには `FILE STATUS` も宣言手続きも指定できません |
| 同じ名前に別の長さや種類を示すプログラム | 記述が 2 通りあるほかの `EXTERNAL` ファイルと同じく、`CALL` で拒否します。`cobaltite java` は一緒に翻訳することを拒否します |
| レベル 12 まで、種類の後の `A` か `E`（cyadir） | 受け付けます。`CHARSET"EBCDIC"` では、ASCII の `R` と EBCDIC の `L` を拒否します |
| このようなプログラムでの、`RM` があるときの `EXIT PROGRAM` | `INDD` と同じく、何も実行する前に拒否します |
| `EXHIBIT`（`NAMED` と `CHANGED` も） | `DISPLAY` と同じように、その行をファイルに書きます。レコードが 121 バイトのときは、何も実行しないうちに拒否します（`UDI030`） |
| `TRACE` のある `READY TRACE` | `OUTDD` の有無にかかわらず実行しません |

ほかの装置と `NOOUTDD` は、この指令がないときと同じです。テスト：`apps/cobaltite-cli/tests/mf_outdd.rs`、`display_with_outdd_hrcdrhcdir4z`、`display_with_outdd_hrcdrhcdir4z_hrlhlhpdf80d`、`display_with_outdd_hrcdrhcdir4z_udi079_udi030`。

## 製品ごとの DBSPACE

指令がないときの `DBSPACE` と、`MF"n"` がそれを変えるかどうかは、製品（`--dialect MF:LEVEL-8`）で決まります。調査の記録は [evidence](../../../evidence/micro-focus.md#dbspace-default-by-level) にあります。

| 製品 | 既定 | `MF"n"`、`MFLEVEL"n"` |
| --- | --- | --- |
| レベル 7 まで | `NODBSPACE` | 変えない |
| レベル 8（リリース 3.0） | `NODBSPACE` | 変えない |
| レベル 9（リリース 3.1） | `DBSPACE` | 変えない |
| レベル 10 以降 | `DBSPACE` | 7 より上は `DBSPACE` を設定する。7 までは `NODBSPACE` が既定 |

- どの製品でも、`DBCS"2"`、`SAA`、値のない `VSC2` と 1 より大きい `VSC2`、`COBOL370` は `DBSPACE` を設定します（HRCDRHCDIR76、HRCDRHCDIR8L）。レベル 12 で加わった `ENTCOBOL`、`OS390`、`MVS` も設定します（HRCDRHCDIR9D、HRCDRHCDIR91、HRCDRHCDIR8Y）。`VSC2"1"`、`DBCS"3"`、`XOPEN` は設定しません。その後の `NODBSPACE` で元に戻ります。その多くは `DBCS` も設定します（[どのレベルか](national-dbcs.md)）。
- `NODBSPACE` では、`NOCONVSPACE` がない限り、ソースの 2 バイト空白も 1 バイトの空白 2 個になります（[options.md](options.md)）。レベル 8 までは違います。`CONVSPACE` はレベル 9 からなので、ソースはそのままで、`$SET CONVSPACE` と `NOCONVSPACE` は拒否します。
- プログラムで何が変わるか：[使い方の説明](../../using/directive-results.md#レベル-8-と-9-の製品の-dbspace)。
