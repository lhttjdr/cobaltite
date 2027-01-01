# Micro Focus の国別項目と DBCS 項目

[English](../../../dialects/compatibility/national-dbcs.md) · [简体中文](../../../zh/dialects/compatibility/national-dbcs.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility/national-dbcs.md`](../../../dialects/compatibility/national-dbcs.md) の翻訳です。正式なのは英語版です。

[バージョンとサポート範囲](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

Micro Focus でも国別項目は次の理由で拒否されます。指令 `DBCS` のもとの DBCS 項目はサポートします（後述）。国別項目についてそのマニュアルが述べていること：

- `USAGE NATIONAL` は UTF-16 です（6.0 以降の HRLHLHPDF40Q；HHNLCHUNIC01）。バイト順はマシンのもので、Intel では下位バイトが先です。ただし指令 `UNICODE"PORTABLE"` を指定した場合は除きます（HHNLCHUNIC03；HRCDRHCDIR8B）。これらの項目は拒否するので、`UNICODE"PORTABLE"` はここでは何も変えません。`NX"…"` はコード単位を上位バイトから与えます（HHNLCHUNIC05）。
- `N"…"` は実行時にロケールのコードページから UTF-16 に変換されます（HHNLCHUNIC02）。既定の `NSYMBOL"DBCS"` ではこれは DBCS リテラルで、`USAGE` のない `PIC N` は DBCS です（HRCDRHCDIR8A）。
- 国別の `SPACE` は `NX"0020"`、`HIGH-VALUE` は `NX"FFFF"`、`QUOTE` は `NX"0022"` です（HRLHLHCLANU014F004、6.0 以降）。右寄せの項目は `NX"0020"` で埋められます（HRLHLHPDF40B）。`NATIONAL"2"` は `USAGE NATIONAL` の数字項目と編集項目を許し、既定は `NATIONAL"1"` です（GUID-485FD903）。

どの版も述べていないこと：

- 国別項目をどう表示し受け取るか（HRLHLHPDF80D、HRLHLHPDF801）。
- どう比較するか、どの照合順序で、英数字項目とどう比較するか（HRLHLHPDF60A、HRLHLHPDF60C）。
- `MOVE` で英数字項目と数字がどう国別になるか。4.0 まではその `MOVE` は許されず、変換もありません。5.0 以降は HRLHLHPDFA02 の表がそれを許しますが、どう変換するかを述べる規則はありません。
- 国別項目の `ZERO` と `LOW-VALUE` は示されていません。
- `PIC N` が何であるかについて二つのページが食い違います：USAGE（HRLHLHPDF40Q）は国別とし、HRLHLHCLANU950 は `DISPLAY-1` とします。これは `NSYMBOL` が決めます。

国別項目どうしの転記だけなら実行できますが、プログラムはそれを表示も比較もできません。

調べたのは Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語マニュアル（Programmer's Guide の Unicode のページ HHNLCHUNIC01 から 05、5.0、8.0、11.0 の指令 `NATIONAL`、`NSYMBOL`、`UNICODE`、`NCHAR`、`DBCS` を含む）、Net Express 3.0 から 4.0、Server Express 1.0 から 5.0、Object COBOL 4.1 です。国別リテラルと `USAGE NATIONAL` を持つのは Net Express 4.0 が最初で、それより前の版には `NATIONAL-OF`、`DISPLAY-OF`、`CHAR-NATIONAL` しかありません。

<a id="utf-8-items-of-micro-focus"></a>

Micro Focus の UTF-8 項目（`PIC U`、`U"…"`、`UX"…"`）は、どのレベルでも拒否します：レベル 21 未満ではその版にないため、レベル 21 からは実行時にその規則がまだないためです。IBM だけの項目ではありません（[evidence.md](../../evidence/micro-focus.md#mf-pic-u)）。

| レベル | マニュアルの記述 | Cobaltite の扱い |
| --- | --- | --- |
| 20 以下（5.0 以前。COBOL Server 2.3J は 18） | 3.0 から 5.0 の Language Reference に `PIC U`、`BYTE-LENGTH`、UTF-8 定数はない | その版にないものとして拒否：Micro Focus にあるのは 6.0（レベル `MF"21"`）から（HRLHLHPDF40G、HRCDRHCDIR4E） |
| 21（6.0、7.0）以上、および `MF` だけのとき | `PIC U`、`BYTE-LENGTH`、`U"…"`、`UX"…"`、`GROUP-USAGE UTF-8`（6.0 の新機能 GUID-60E2DD1E；PICTURE、HRLHLHPDF40G；レベル、HRCDRHCDIR4E） | 下の規則を挙げ、「not executed yet」として拒否 |
| 22（8.0）以上 | 指令 `DISPLAY-PICU`（GUID-44E3F22D、GUID-D7ABC936） | 効果なしとして受け付ける。[指令](option-effects.md#プログラムの動作を変えるオプション)を参照 |

- 実行時に必要な規則で、拒否のメッセージにそれぞれ挙げるもの：1 文字 4 バイトで x'20' で埋め、文字の境界で切る（UTF-8 データ、GUID-ED574236）；`BYTE-LENGTH n` はちょうど n バイト（HRLHLHPDF40G）；`VALUE` は英数字定数を変換する（HRLHLHPDF40R）；`U` と `UX` の定数は UTF-8 として検査する（GUID-03D75585）；`MOVE` は他の送り出し側を UTF-8 に変換する（HRLHLHPDFA02）；比較は UTF-8 の空白で埋め、照合順序を無視する（HRLHLHPDF60C）；`GROUP-USAGE UTF-8` は `BYTE-LENGTH` の項目だけを持つ（HRLHLHPDF40V）；`LENGTH` は文字数を数える（HRLHLHPDF70O）；`DISPLAY-PICU` は表示のために変換する（GUID-D7ABC936）。
- テスト：`micro_focus_utf8_items_from_level_21_are_refused_with_their_pages` と `micro_focus_utf8_items_below_level_21_are_refused_as_not_in_the_version`（`crates/cobaltite-interp/tests/national.rs`）。

指令 `DBCS` のもとでは Language Reference の章「DBCS サポート」が適用され（HRLHLHDBCS01）、その項目をサポートします：`USAGE` のない `PIC N`（既定の `NSYMBOL"DBCS"` では DBCS、HRCDRHCDIR8A）または `USAGE DISPLAY-1` の `PIC N`、`PIC G`、そして `N"…"` と `G"…"` の定数です（HRLHLHDBCS0T、HRLHLHDBCS0W）。

どの水準の `DBCS` が適用されるか：

- `DBCS"3"` はそのすべてを、`DBCS"2"` は `PIC G` と G 定数だけを許します（HRCDRHCDIR2I）。
- 水準はプログラムが与えるか、既定のもので、レベル 12 以降では Windows で `DBCS"3"`、UNIX で `NODBCS` です（HRCDRHCDIR2I）。そのため規則が `platform` を示す必要があり（semantic-rules.md を参照）、示さなければこれらの項目は拒否されます。
- UNIX では、プログラムが `DBCS` か `NODBCS` を与えない限り、既定では拒否されます。これは [unspecified-behaviour.md](../../unspecified-behaviour.md) の点 `UDI007` です。`unguaranteed` は警告付きで `DBCS"3"` を採ります。設定の方法は[指令](../../using/directives.md#dbcs-のない-pic-n-と-pic-g)を参照。
  - 既定の方言 `DIALECT"MF"` は `DBCS"3"` を設定し（HRCDRHCDIR2P、HRCDRHCDIRB7）、そのページと食い違います。
  - レベル 12 以降と、バージョンのない `MF` に当てはまります。
  - UNIX のレベル 11：既定値は `NODBCS` で、この点ではありません。そこでの既定の方言 `DIALECT"ANS85"` にも `NODBCS` があるためです（Server Express 1.0 から 2.2 SP1 の cyadir）。これらの項目は、プログラムに `NODBCS` があるときと同じく拒否されます。
- レベル 8 から 10：Windows も含め、すべてのプラットフォームで `UDI007` です。`DIALECT` はなく、`DBCS` のページは `NODBCS`（"Environment: All"）としていますが、`MF` の既定値 `MF"9"` または `MF"10"` が `DBCS"3"` を設定します（System Reference Volume 2、B2433-90046。Object COBOL 4.1 の cyadir）。レベル 8 の根拠はレベル 9 と 10 のページです。`MF"8"` も 7 より大きいためです。
- Windows のレベル 11（Net Express 3.0 と 3.1）：`UDI007` です。既定は `NODIALECT` で、既定値はすべて Object COBOL 4.0 と同じだからです（mcdire）。
- レベル 7 まで：すべてのプラットフォームで、方針のどのレベルでも拒否します。これらのページでは `MF"7"` が `DBCS"2"` を設定し、それより小さい値は `DBCS` を設定しないので、`DBCS"3"` は誤りになります。
- `platform` のないレベル 11：拒否し、`DBCS"3"` を書くよう案内します。どちらのプラットフォームでも既定ではないためです。
- 2.1 から 4.0（`MF:VC-2.1` から `MF:VC-4.0`、および `MF:LEVEL-16` から `MF:LEVEL-19`）では `DBCS` のページがすべてのプラットフォームで `NODBCS` としているので、`UDI007` は Windows でも当てはまります。
- プログラムに `NODBCS` があればこの点は生じず、これらの項目は拒否されます。そのときそれらが何であるかを述べるページがないためです。
- `SAA`、値のない `VSC2` と 1 より大きい `VSC2`、`MF"7"` は `DBCS"2"` を設定します。`COBOL370`、`MF"8"` 以上、`XOPEN` と、レベル 12 からの `ENTCOBOL`、`OS390`、`MVS` は `DBCS"3"` を設定します（HRCDRHCDIR2I、HRCDRHCDIR76、HRCDRHCDIR9D、HRCDRHCDIR91、HRCDRHCDIR8Y）。レベル 8 までは `VSC2"2"` が `DBCS"1"` を設定し（Microsoft COBOL 4.5 と 5.0 のヘルプ）、`PIC G` と `PIC N` は拒否されます。最後の指令が有効です。

文字と空白：

- 文字はソースのコードページのもので、`--encoding` が Shift_JIS か EUC-JP として与えます。与えなければこれらの項目は拒否されます。
- 固定形式と可変形式の桁はそのコードページのバイトで数えるので、EUC の半角カタカナは 2 桁です（FLAGEUC のメッセージ 1092、HRCDRHCDIRCH；HRLHLHINTR01U999）。IBM と GC も同じです（[input.md](../../using/input/README.md#ソースのエンコーディング)）。
- `DBSPACE`（`MF"7"` より上で既定。[レベル 8 と 9 の製品](option-effects.md#製品ごとの-dbspace)）では、DBCS の空白はシフト JIS で X'8140'、EUC で X'A1A1' です（HRLHLHEDBC0N）。`NODBSPACE` では x"2020" です（HRCDRHCDIR2J）。
- `DBSPACE"MIXED"` は 2.3 Update 1 から受け付けます。`MF:VC-2.3` 以前では拒否します。2.3 のページに MIXED がないためです（ED23 の HRCDRHCDIR2J）。`DBSPACE` の一形式なので、DBCS 空白と埋め方は `DBSPACE` と同じです。独自の規則は `SPACE` との比較だけです（HRCDRHCDIR2J）。
  - `IF`、`EVALUATE`、`PERFORM UNTIL` での、データ項目と `SPACE` の等しい・等しくないの比較はページのとおりです。PIC G または N の項目は、2 バイトの各組が 2 バイトの空白か 1 バイトの空白 2 つなら `SPACE` と等しくなります。英数字項目（集団項目と部分参照も）は、1 バイトの空白と 2 バイトの空白だけなら `SPACE` と等しくなります。2 バイトの空白はどのバイト位置でもよく、項目の長さの中に収まる必要があります。
  - 長さの違う 2 つのデータ項目は、短い方の長さの中で違いがなく、長い方の残りが上の規則で `SPACE` と等しければ等しくなります。
  - ページはほかの比較を挙げていません：大小（`<`、`>`、`THRU`）、定数、レベル 88、`SEARCH`、ほかの表意定数です。これらは一般の規則のまま実行します。ページの規則では等しく、一般の規則では等しくなく、そのため関係の結果が等しい場合と変わるところだけ、HRCDRHCDIR2J を示すメッセージでプログラムを止めます。
    - X = x"208140208140" のとき、`X >= SPACE`、`SPACE <= X`、`WHEN SPACE THRU "Z"` は実行し、`X > SPACE` と `X <= SPACE` は止めます。
    - `SEARCH ALL` と逐次の `SEARCH` も同じ規則です。`SEARCH ALL` が表を二分するときの大小もそうです。
  - ページの英数字に当たるのは字類が英数字のものだけです：PIC X の項目、集団項目、部分参照。PIC A と英数字編集項目は一般の規則のまま実行し、上と同じく結果が違うところでだけ止めます。
  - 拒否：`CHARSET"EBCDIC"` との組み合わせ（順序を問わず。ページが動作は不定としています）、これより後に依存関係で `DBSPACE` を設定する指令（`NCHAR"2"`、`SAA` など。規則が残るかをどのページも示さないため）、ソースのコードページが与えられていないときのこれらの比較（システムの 2 バイトの空白がそれで決まるため）。後の `DBSPACE` と `NODBSPACE` は規則を解除します。
  - インタプリタ、コンパイルしたプログラム（`cbl_compare_mixed`）、Java（独自の実装 `Cobol.compareMixed`）は同じ結果です。テスト：cobaltite-runtime の `mixed_spaces_hrcdrhcdir2j`、options.rs の `micro_focus_dbspace_mixed_hrcdrhcdir2j`、interp micro_focus_dbcs.rs の `dbspace_mixed_comparisons_hrcdrhcdir2j` と `dbspace_mixed_refusals_hrcdrhcdir2j`、cobaltite-java micro_focus.rs の `dbspace_mixed_hrcdrhcdir2j`、コンパイルするプログラム `dbspace-mixed-mf.cbl`。

文が DBCS 項目に対して行うこと：

- `MOVE`：DBCS 項目は英数字項目、英字項目と混ぜられ、バイトはそのまま、DBCS の受け側は DBCS の空白で埋められます（HRLHLHDBCS16）。拒否されるもの：奇数バイトの埋め、DBCS 以外の項目への DBCS 定数の転記。
- DBCS 項目をより長い英数字項目に `MOVE` するのは `NODBSPACE` のときだけ実行し、x"20" で埋めます（[根拠](../../evidence/micro-focus.md#mf-dbcs-strictness)）。
  - `NODBSPACE` では DBCS の空白は 1 バイトの空白 2 個、x"2020" です（HRCDRHCDIR2J）。そのため HRLHLHDBCS16 の DBCS の空白と Mixed Data Items の 1 バイトの空白は同じバイトです。
  - `DBSPACE`（`MF"7"` より上と、レベル 9 の製品の既定）では拒否します。ページ同士が矛盾し（HRLHLHDBCS16 は DBCS の空白、Mixed Data Items は 1 バイトの空白、一般の `MOVE` のページはこの `MOVE` を認めない）、メッセージはそれらを挙げます。
  - 奇数バイトの埋め、つまり DBCS の空白の半分は、示すページがないので拒否します。
  - 固定長でない送り側や受け側（部分参照、可変長）は拒否します。どれだけ埋めるかは実行時にしかわからないためです。
- DBCS 項目の `VALUE` は DBCS 定数か `SPACE` です（HRLHLHDBCS0X、HRLHLHDBCS01U777）。引用符で囲んだ定数は DBCS 文字を含んでいても英数字なので拒否します（HRLHLHDBCS01S015）。引用符の NCHAR 定数は指令 `NCHAR` のもので、`NCHAR` は `DBCS` と相互排他的です（HRCDRHCDIR4J）。
- 英数字項目を使える箇所には DBCS 項目を使えます（HRLHLHDBCS01S010）：`DISPLAY` はそのバイトを表示し、`INITIALIZE` は DBCS の空白で埋めます（HRLHLHDBCS14）。部分参照は DBCS 文字で数えます。
- 英数字定数を使える箇所には DBCS 定数を使えます（HRLHLHDBCS01S014）：`EVALUATE` では関係条件と同じく、`STOP` の後（HRLHLHDBCS18）、`CALL` の引数としてそのバイトを、表の `VALUE` で使え、`DISPLAY` はそのバイトを表示します。`ALL` を付けると表意定数になり（HRLHLHDBCS01S012）、`MOVE` と比較で使えます。`CURRENCY SIGN`、`ALPHABET`、`CLASS` には使えません（HRLHLHDBCS0P）。
- `STRING`、`UNSTRING`、`INSPECT`：一つでも字類 DBCS の項目か定数があれば、ポインタと計数以外はすべてそうでなければならず、ポインタと計数は DBCS 文字で数えます（HRLHLHDBCS19、HRLHLHDBCS1A、HRLHLHDBCS15）。このとき `SPACE` は DBCS 定数です。`UNSTRING` の各部分は `MOVE` のように転記されます（HRLHLHDBCS10）。もう一方の字類の受け側は拒否されます。その転記には HRLHLHDBCS16 が示さない埋めが要ることがあるためです。
- `INITIALIZE ... REPLACING DBCS`、`NATIONAL`、`NATIONAL-EDITED` は DBCS 項目に対するもので（HRLHLHDBCS14）、DBCS 項目は `MOVE` のように DBCS 定数、項目、`SPACE` を受け取ります。これらの範ちゅうを複数指定すると拒否されます。どれが優先するかをページが示さないためです。
- DBCS 項目のレベル 88 の項目の値は DBCS 定数か `SPACE` で、DBCS 定数を持てるのはそのような項目だけです（HRLHLHDBCS0X）。
- 比較は 2 進で、バイトによります。`PROGRAM COLLATING SEQUENCE` は関係なく、短い方の作用対象は DBCS の空白で補われます。各作用対象は DBCS 項目、集団項目、DBCS 定数、`SPACE` のいずれかです（HRLHLHDBCS0ZU902）。英数字項目や引用符の定数は拒否し、メッセージが理由を示します（HRLHLHDBCS01S015）。
- DBCS 文字を持つ `SORT` のキーも同じように比較されます（HRLHLHPDFC04）。

なお拒否されるもの：

- オペレーティングシステムを呼び出す字類条件 `DBCS`、`KANJI`、`JAPANESE`（HRLHLHDBCS0ZU903）。
- 埋め方をページが示さない DBCS 項目への `ACCEPT`（HRLHLHDBCS11）。
- `DBCSSOSI` のもとの DBCS 定数（HRCDRHCDIR8M）。
- `INIT-BY-TYPE` のもとで `VALUE` を持たない DBCS 項目（そのページに挙げられていない、GUID-FC6FFD2F）。
- どのページも説明しない `NODBCS` と `DBCS"1"`。
- コードページの DBCS 文字でない文字を含む DBCS 定数：既定の `DBCHECK` ではエラー 1048 です。`NODBCHECK` では検査されず、そのときのバイトを示すページがないので拒否します（HRCDRHCDIR2H）。

名前、編集、関数：

- DBCS 文字の `PROGRAM-ID` はほかの名前と同じように扱います（HRLHLHDBCS0L）。
- MF がもう禁止していないので、DBCS 定数は `CALL` と `CANCEL` のプログラム名（HRLHLHDBCS12、HRLHLHDBCS13）、`ASSIGN` のファイル名（HRLHLHDBCS0Q）になります：名前はその文字で、それらの文字の英数字定数と同じです。字類 DBCS の項目にある名前は拒否します。末尾の DBCS の空白が名前に含まれるかをページが示さないためです。
- `JUSTIFIED` の DBCS 項目は右から埋められ、左で切られます（HRLHLHDBCS0S）。
- `B` を含む `PIC G` は DBCS 編集項目で、各 `B` には DBCS の空白が挿入されます（HRLHLHDBCS0T）。この項目は `JUSTIFIED` にできず、`STRING` や `UNSTRING` の受け取り側にもなれません。`B` と `N` の組み合わせは、ページに `G` と `B` しかないので拒否します。
- DBCS 項目の `LENGTH` は文字数を数えます。"the length of the data item for all purposes is the number of" その `G` と `B` だからです（Net Express 5.1 WP1 の lhdbcs01.htm、HRLHLHDBCS01S010）。AMC ホワイトペーパー 074（MFWPV3-2402-00MFB）もそのような項目を文字数で数えます。`BYTE-LENGTH` は DBCS 項目と定数のバイト数を返します（HRLHLHDBCS01S014）。テスト `lengths`。調査の記録は[証拠](../../evidence/README.md#length-nchar-t0443)。
  - DBCS 定数の `LENGTH` は点 `UNC020` で、既定では拒否します。`LENGTH` の Returned Values が挙げるのは "alphanumeric literal" と "national literal" だけです（HRLHLHPDF70O）。`unguaranteed` は文字数を数えます（[unspecified-behaviour.md](../../unspecified-behaviour.md)）。テスト `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`。
  - COBOL 3.2（`MF:COBOL-3.2`）はここで DBCS 項目や定数を拒否します："For MF only: It must not be DBCS"（Language Reference、Issue 14、language-reference-48.htm）。テスト `length_dbcs_refused_mf32_language_reference_48`。
  - IBM の `LENGTH` は DBCS 項目を受け付けません（その 6.4 の Language Reference の 583 ページ）。
  - Java は DBCS 項目を拒否し、定数は `unguaranteed` のときに畳み込まれた数としてだけ受け取ります。テスト `dbcs_length_unc020_hrlhlhpdf70o`（cobaltite-java）。
- ほかの関数は DBCS 定数を受け付けません。文字を 1 バイトずつ取るか 2 バイトずつ取るかをそのページが示さず、`REVERSE` や `UPPER-CASE` にはそれが必要なためです（テストは `micro_focus_dbcs.rs`）。

指令 `NCHAR"2"`（値のない `NCHAR` と `JAPANESE` も）は受け付けます。英数字項目から NCHAR 項目への `MOVE` も実行し、空白以外の 1 バイト文字に出会ったときだけプログラムを止めます。どの版のマニュアルにも「対応する 2 バイト文字」の表がないからです（[evidence.md](../../evidence/README.md)）。

- `N` の PICTURE（`B`、`/`、`0` を含む NCHAR-EDITED も。`USAGE` なし）、およびそうした PICTURE を持つ `USAGE NCHAR` または `JAPANESE` は NCHAR 字類の項目で、1 文字 2 バイト、ソースのコードページ（シフト JIS か EUC）です。`SYNCHRONIZED` は無視し、`BLANK WHEN ZERO` は拒否します（HRCDRHCDIR4J、HRCDRHCDIR8V、HRLHLHEDBC0O）。指令がないときの `USAGE NCHAR` は、これらの拡張をその指令が有効にするので拒否します（HRLHLHEDBC01）。
- 「NCHAR と DBCS は互いに排他的な指令です」（HRCDRHCDIR4J）：`NCHAR` と一緒に指定した `DBCS` は順序にかかわらず拒否し（`NODBCS` は数えません）、`PIC G` と G 定数も拒否します。デフォルトの `LANGLEVEL"24"` が同時に設定する `DBCS"3"`（HRCDRHCDIR4E）はプログラムが指定した `DBCS` ではないので、`NCHAR"2"` だけなら Windows でも実行します。
- `NCHAR"2"` は `DBSPACE` を設定するので、DBCS の空白はシフト JIS で X"8140"、EUC で X"A1A1" です（HRCDRHCDIR2J、HRLHLHEDBC0N）。その後の `NODBSPACE` は指令の順序どおり x"2020" に戻します。
- コードセットはロケールのものです。UTF-8 のロケールでは DBCS の空白は 1 バイトの空白として出力され（Rocket ホワイトペーパー MFWPV3-2402-00MFB、4 ページ）、そのとき NCHAR 字類が何かを述べるページはありません：シフト JIS と EUC 以外のエンコーディングは拒否します。
- 実行するもの：`VALUE` のない項目は 1 バイトの空白（lhedbc01.htm「Spaces」）。`VALUE` の N 定数と `SPACE`（HRLHLHEDBC0P）。`SPACE` と `REPLACING` のない `INITIALIZE` は DBCS の空白（Net Express 5.1 WP1 の lhedbc01.htm）。
- `INITIALIZE ... REPLACING NCHAR` または `JAPANESE` は、NCHAR 範疇の項目だけを `MOVE` と同じように初期化します。N 定数と `SPACE` は DBCS の空白で埋め、英数字定数と項目は下の表のとおり変換します。両方を指定すること、`DBCS` や `NATIONAL` と一緒に指定することは、そのページの構文規則によりエラーです（HRLHLHEDBC0W、COBOL 3.2 の additional-topics-49.htm）。`NATIONAL-EDITED` は一緒に指定でき、NCHAR 項目を指しません。`BY` の後の `ZERO`、`QUOTE`、`HIGH-VALUE` と数値は `MOVE` と同じく拒否し、拡張を有効にする指令 `NCHAR` がなければ両方の範疇を拒否します（HRLHLHEDBC01）。テスト `nchar2_initialize_replacing_nchar_hrlhlhedbc0w`。
- 字類条件 `JAPANESE` と、`INITIALIZE` の範疇 `NCHAR` と `JAPANESE` は、水準 10（`MF:LEVEL-10`）からの構文です。COBOL 3.2 の Additional Topics の NCHAR の章にあり（HP が MPE/iX 5.0 向けに印刷した additional-topics-49.htm）、Net Express 5.0（lhedbc0u.htm、lhedbc0w.htm）と Enterprise Developer 2.1（HRLHLHEDBC0U、HRLHLHEDBC0W）にもあります。`DBCS` と `KANJI` は水準 19 からのままです。テスト `nchar_extension_of_cobol_3_2_additional_topics_49`。

`MOVE` は HRLHLHEDBC0Y の表どおりです：

| 送り出し側 | 受け取り側 | 結果 |
| --- | --- | --- |
| NCHAR 項目または N 定数 | NCHAR、NCHAR-EDITED、JUSTIFIED NCHAR | バイトはそのまま、DBCS の空白で埋める（G3、G4、G5） |
| NCHAR 項目または N 定数 | `JUSTIFIED` のない英数字 | バイトはそのまま、切り捨てるか 1 バイトの空白で埋める（G2） |
| 英数字、英字、集団項目 | NCHAR、NCHAR-EDITED | DBCS 文字はそのまま、x"20" は DBCS の空白 1 つになる（G1、G4；HRCDRHCDIR4J）。ほかのバイトはプログラムを止める |
| 英数字定数（16 進を含む）またはそれを持つ `ALL` | NCHAR、NCHAR-EDITED | プログラムを lower するときに同じく変換し、ほかの 1 バイト文字はそのとき拒否する |
| NCHAR 以外のもの | JUSTIFIED NCHAR | エラー（S2） |
| NCHAR-EDITED | どれでも | エラー（S1） |

- 転記される部分だけを変換し、切り捨てられる部分は調べません。DBCS 文字の先頭バイトの後にそれを終えられるバイトがないときもプログラムを止めます。EUC の半角カタカナ（x"8E" と 1 バイト）と 3 バイトの文字（x"8F" と 2 バイト）も、その長さを示してプログラムを止めます。`MOVE CORRESPONDING` も組ごとに同じく調べます。
- NCHAR-EDITED は `B` に X"8140"/X"A1A1"、`0` に X"824F"/X"A3B0"、EUC では `/` に X"A1BF" を入れます（HRLHLHEDBC0N）。拒否するもの：シフト JIS の `/` は、どの版でも x"851E" と印刷されていて、これはシフト JIS の文字ではありません。`NODBSPACE` のときの `B` は、X"8140" とも x"2020" とも読めます（HRCDRHCDIR2J）。
- ネイティブのプログラムも同じランタイムで転記します。Java には DBCS 項目がないので、NCHAR 字類の項目を拒否します。
- NCHAR 項目の `FUNCTION LENGTH` はどのレベルでも文字数を数え、`PIC N(3)` や `PIC NBN` は 3 です。各 `N`、`B`、`/`、`0` は "one 2-byte character position" で、"except where otherwise stated, the length of the data item for all purposes is the number of" それらだからです（Net Express 5.1 WP1 の lhedbc01.htm、HRLHLHEDBC01、COBOL 3.2 additional-topics-45）。AMC ホワイトペーパー 074 もそのような項目を文字数で数えます。`BYTE-LENGTH` はバイト数を返します。テスト `nchar_item_length_characters_lhedbc01_white_paper_074`。
- 比較はバイトごとで、2 つの NCHAR オペランドの短い方を DBCS の空白で埋めます。長さの違う集団項目は、ページが DBCS オペランドについてしか埋め方を述べないので拒否します（HRLHLHEDBC0T）。`STRING`、`UNSTRING`、`INSPECT` は混在したオペランドを拒否します（HRLHLHEDBC0X、HRLHLHEDBC10、HRLHLHEDBC11）。

`NCHAR` のもとで、DBCS 文字だけの引用符付き定数は、レベル 15（Visual COBOL より前の製品）までは NCHAR 定数で、Visual COBOL 2.1（レベル 16）からは英数字です。古い解釈は「Visual COBOL で修正された不具合」だとホワイトペーパーが述べており、Cobaltite は NCHAR 定数を書けるすべての箇所でレベルに従います。

- 出典：AMC ホワイトペーパー「Visual COBOL アプリケーション互換性ガイド」（2025-12）の 6.1 の No. 2。`reference/micro-focus/other-books/t0424/` にあります。例は `A-WK PIC X(08)` に `MOVE "あいう" TO A-WK` してから `IF A-WK = "あいう"` とするもので、Visual COBOL では真（定数は半角空白で埋まる）、旧製品では偽（全角空白で埋まる）です。
- レベル 15 まで：NCHAR 項目の `VALUE` になり、DBCS の空白で埋め、項目より長くはできません（MF COBOL 3.2、Server Express 4.0 SP2、Net Express 5.0 と 5.1 WP1 の「NCHAR Literals」）。NCHAR 項目と比較でき（HRLHLHEDBC0T）、`JUSTIFIED` の NCHAR 項目に転記できます（HRLHLHEDBC0Y S2）。これを伴う `ALL` は NCHAR 定数を伴う `ALL` です。
- レベル 15 までも拒否：英数字項目との比較。`N"..."` と同じです。ホワイトペーパーは DBCS の空白で埋める例を 1 つ示すだけで規則ではなく、HRLHLHEDBC0T は DBCS の作用対象しか埋めません。
- レベル 15 までの拒否でホワイトペーパーに触れるのは、関係条件の作用対象がこの定数であるときだけで、`N"..."` だけのときは触れません。`A-WK = N"あいう" OR "日本"` では最初の関係がこの注記なしで拒否されます。テスト `nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`。
- 2.1 からの `FUNCTION LENGTH` はそのバイト数を返します。Shift JIS の `"日本"` は 4 で、英数字定数と同じです（HRLHLHPDF70O）。`NCHAR` なしではどのレベルでも混合定数で "of category alphanumeric" なので（lhedbc01.htm）バイトで数え、AMC ホワイトペーパー 074 のとおり `"あいうえお"` は 10 です。テスト `nchar2_quoted_dbcs_literal_length_white_paper_6_1_2`。
  - レベル 15 までの `NCHAR` のもとでは NCHAR 定数で、その `LENGTH` を述べるページはありません。`N"..."` と同じく点 `UNC020` で、既定では拒否します。NCHAR の章は "All DBCS literals can be used wherever nonnumeric literals can be used, subject to rules and exceptions given in the appropriate places in this chapter" と述べます（Net Express 5.1 WP1 lhedbc01.htm、"Category of NCHAR Literals"）が、`LENGTH` の Returned Values が挙げるのは "alphanumeric literal" と "national literal" だけです（同じ本の lhpdf70o.htm。2.1 からの HRLHLHPDF70O も同じ文言）。テスト `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`。
  - `BYTE-LENGTH` はレベル 21 からの関数で（GUID-60E2DD1E）、そこではこの定数は英数字なので同じく 4 です。それより前のレベルでは、そのレベルにない関数として拒否されます。
- `"日" & "本"` のような連結式はどのレベルでも NCHAR 定数ではなく、その引用符付きの部分も同じです。英数字項目との比較はそのまま実行されます（lhedbc01.htm "NCHAR Literals"、HRLHLHCLANU014F006）。テスト `nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`。
- レベル 15 までは、英数字の作用対象と混ぜた `STRING`、`UNSTRING`、`INSPECT` も拒否します。1 つが NCHAR ならすべてが NCHAR だからです（HRLHLHEDBC0X、HRLHLHEDBC10、HRLHLHEDBC11）。2.1 からは実行します。
- 英数字項目に転記するとバイトはそのままで、半角空白で埋めます。すべてのレベルで同じです（HRLHLHEDBC0Y G2）。NCHAR 字類でない項目のレベル 88 の値としては、すべてのレベルで英数字です（Net Express 5.1 WP1 lhedbc0s.htm「Condition-name」、2.3 Update 2 の日本語版 HRLHLHEDBC01）。
- レベル 16 から：英数字なので、NCHAR 項目の `VALUE`、NCHAR 項目との比較、`JUSTIFIED` の NCHAR 項目への送り出し側としては拒否します。同じ節の No. 1 がこの場合を示しています：`PIC G(10) VALUE "あいう"` の定数は英数字になり、項目の字類と矛盾します。2.1 から 2.3 Update 2 の日本語版 HRLHLHEDBC01 はまだ NCHAR 定数としていますが（「NCHAR 定数」、s012、s013）、後のホワイトペーパーがこれを正しています。3.0 からは DBCS の章も同じことを述べます（HRLHLHEDBC01S010、HRLHLHDBCS01S015）。
- `NCHAR` がないとき、また `DBCS` のときは、すべてのレベルで英数字です（HRLHLHDBCS01S015、HRCDRHCDIR4J）。
- それ以外の箇所、たとえば英数字項目の `VALUE` では、どちらの解釈でもバイトは同じです。
- テスト：`crates/cobaltite-interp/tests/micro_focus_dbcs.rs` の `nchar2_quoted_dbcs_literal_white_paper_6_1_2` と `nchar2_value_by_version_hrlhlhedbc01_s012`。

レベル 18 まで（Enterprise Developer と Visual COBOL 2.3 Update 2、およびそれ以前の製品）は、NCHAR 項目の `VALUE` に `ZERO`、`HIGH-VALUE`、`LOW-VALUE`、`QUOTE` も書けます。3.0 から、およびバージョンなしの `MF` では拒否します（下記）。

- ページ：Enterprise Developer 2.1 から 2.3 Update 2 と Visual COBOL 2.3 Update 2 の日本語版 HRLHLHEDBC01、「表意定数」（s015）、「表意定数の値」（s016）、`VALUE` 句（s030）。MF COBOL 3.2、Server Express 4.0 SP2、Net Express 5.0 と 5.1 WP1 の「NCHAR Literals」。ホワイトペーパーはこれらに触れていません。
- 値：`ZERO` X"824F"（EUC では X"A3B0"）、`HIGH-VALUE` X"FFFF"、`LOW-VALUE` X"0000"、`QUOTE` X"818D"（EUC では X"A1ED"）。
- 2.1 でマニュアルが食い違います。英語版 Enterprise Developer 2.1 は HRLHLHEDBC01S010「Literals」をすでに DBCS の章（HRLHLHDBCS01）の下に移して相互参照するだけで、NCHAR 定数を定義していません。レベル 18 までは、それ以前の英語版マニュアルとも一致する日本語版 2.x の明文に従います。
- これらのレベルでも拒否するもの：`APOST` のときの `QUOTE`、`PROGRAM COLLATING SEQUENCE` があるときの `HIGH-VALUE`、`LOW-VALUE`（表に値がありません）、英数字定数つきの `ALL`、記号文字。
- すべてのレベルで、s012 が NCHAR 定数を形（引用符で囲んだ文字列）で定義するので、16 進定数、連結式（HRLHLHCLANU014F006）、定数名（GUID-286A88B5）はバイトにかかわらず拒否します。
- テスト：`crates/cobaltite-interp/tests/micro_focus_dbcs.rs` の `nchar2_value_by_version_hrlhlhedbc01_s012`。

拒否のままのものと、それを定めていないページ：

- Visual COBOL 2.1（レベル 16）からは、`VALUE` の DBCS 文字だけの引用符付き定数（上記）。3.0 から、およびバージョンなしの `MF` では、`VALUE` の `ZERO`、`HIGH-VALUE`、`LOW-VALUE`、`QUOTE`。すべてのバージョンで、`MOVE` のこれらの表意定数。3.0 以降の Visual COBOL と Enterprise Developer は NCHAR の章の定数を DBCS の章に任せ（HRLHLHEDBC01S010）、そこでは引用符付き定数は英数字で（HRLHLHDBCS01S015）、DBCS 定数になるのは `SPACE` だけです（HRLHLHDBCS01U777）。表意定数が NCHAR 定数になるのは NCHAR 定数しか書けない箇所だけで（s015）、NCHAR 項目への `MOVE` は英数字の送り出し側も受け付けます（HRLHLHEDBC0Y G1）。`VALUE` の英数字定数はエラーです（HRLHLHEDBC0P）。
- `IS JAPANESE`：どのバイトの組が正しい 2 バイト文字かを述べるページがなく、空白だけの項目を Net Express 5.1 WP1 は含め、Visual COBOL は含めません（lhedbc0u.htm、HRLHLHEDBC0U）。
- 形式 1 の `ACCEPT` は変換しませんが、短い行を何で埋めるかを述べるページがありません（HRLHLHEDBC0V）。画面の `ACCEPT` は、同じ欠けた表で 1 バイト文字を変換します（HRLHLHEDBC0V の形式 4 と 5）。NCHAR 項目を持つ集団項目を 1 つのフィールドとして入力する場合（ブロックモード、`MS`）も同じです。
- `INITIALIZE ... REPLACING DBCS`、`NATIONAL`、`NATIONAL-EDITED` は、NCHAR 項目が NCHAR 範疇なので拒否します（HRLHLHEDBC0W）。
- `NCHAR"1"` は、空白の拡張のほかにその規則を述べるページがありません（HRCDRHCDIR4J）。

`USAGE NCHAR` や `JAPANESE` の項目を持つレコードは指令がなくても配置でき、PICTURE の `N`、`B`、`/`、`0` はそれぞれ 2 バイトです（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHEDBC0N、HRLHLHEDBC0O）。まとめて転記し、書き出せます。

「対応する 2 バイト文字」の表を調べたもの：Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語マニュアル、Net Express 3.0 から 4.0、Server Express 1.0 から 5.0、Object COBOL 4.1。2026-12 に改めて調べました（[evidence.md](../../evidence/README.md)）。

`DISPLAY` は IBM の符号付き数値を、そのコンパイラの既定である `DISPSIGN(COMPAT)` と同じように表示します：小数点なしで、符号を最後の桁に含めるので、`-12.2` は `12K` になります。正の数がそのような文字を持つのはゾーン 10 進の場合だけです（`12B`）。ここではゾーン 10 進の数は常にそれを持ちますが、メインフレームでは、符号なしの数字がその集団項目に転記された後には持ちません。読みやすくするには、規則ファイルの `[run]` に `display-numbers = "readable"` を設定してください。これは GnuCOBOL の動作です。`-std=ibm`（`--rules GC,GC+IBM`）では `122-` と表示されます。

規則 `run.byte-order` は、IBM の `COMP-5`、ポインタ、指標がバイトをどの順序で持つかを示します：最上位バイトが先の `big-endian`、または最下位バイトが先の `little-endian` です。IBM は、その Language Reference がすべての 2 進データについて述べているとおり `big-endian` です。cobc 3.2 は Intel と同じく `little-endian` で、`-std=ibm` でも同様です。Micro Focus についてはマニュアルがシステムに任せており、Windows に合わせて `little-endian` とします。`BINARY` と `COMP` は常に `big-endian` です。

`BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` などは、2、4、9、18 桁の `COMP-5` 項目と同じです。cobc 3.2 でも同様です。`ADD` や `SUBTRACT` がこれら、または `COMP-5` の符号なしの項目に 0 未満の数を与える場合、cobc はビットをそのまま保つので、1 バイトでは -1 が 255 になります。`cobaltite run` は、cobc が `COMPUTE` と `MOVE` で行うのと同じく、符号を取り除きます。

GnuCOBOL の規則では、`VALUE` を持たないデータの後に `SYNCHRONIZED` が空ける遊びバイトは、そのデータと同じように、空白または `0` で埋められます。集団項目の表では、cobc 3.2 は最初の出現でそのうちいくつかを別の値で埋めますが、それには従いません。

`-std=ibm` と `-std=mf` では、cobc は `BINARY` と `COMP` の数値を `PICTURE` の桁数に切り詰めません：`COMP-5` と同じく、そのバイト数に収まる任意の数値を持つことができます。これは `[run]` の規則 `binary = "bytes"` です。`COMP-5` について `ADD` と `SUBTRACT` に関して上で述べたことは、これらにも当てはまります。

プログラムは `--rules GC,GC+MF` で、cobc 3.2 の `-std=mf` と同じように実行することもできます。その場合、`VALUE` を持たないすべてのデータは、任意の `USAGE` の数値や指標も含めて、空白で始まります。`SIGN SEPARATE` を持つ項目だけはゼロで、`EXTERNAL` とファイルのレコードは `LOW-VALUES` です。Micro Focus 自身はこれらのレコードも `DEFAULTBYTE` のバイトで埋め、`--dialect MF` も同じです。レベル 01 または 77 の項目で、別の項目を再定義し、`SIGN SEPARATE` を持つものは、cobc 3.2 では、もう一方が `VALUE` を持っていても最初からゼロです。これは誤りとみなし、従いません。

`SEARCH ALL` は、表の残りの部分を毎回半分にします。表は順に並んでいる必要があり、キーを持つ出現は高々一つでなければなりません。そうでない場合、どれが見つかるか、あるいは見つかるかどうかは定義されていません。何も見つからなかった場合に指標がどこを指すかは、IBM のマニュアルに書かれていません。どちらも cobc 3.2 と同じであり、cobc では指標は最後に調べたものを指します。`WHEN` は GnuCOBOL についても IBM のマニュアルが求める形でなければなりません：cobc は指標以外の添字も受け付け、他のキーより前にあるキーを必要としません。`VARYING` の後の項目は、GnuCOBOL では指標が進むたびにその値を受け取ります。IBM では 1 ずつ増えます。

`COMP-1` と `COMP-2` は、GnuCOBOL では 2 進、IBM では 16 進です：保持できる数値が異なり、バイトも同じではありません。GnuCOBOL の規則では、それらの二つは差が 1000 万分の 1 未満であれば等しく、小数部を持つ数値との比較も同様ですが、整数や式との比較はそうではありません。これは cobc 3.2 と同じです。そこで `ROUNDED` がそれらに対して行うことには従いません：1 / 1000 を 0.001 より少し大きくしてしまいます。

IBM のものはマニュアルのとおりで、メインフレームとは比較していません。結果は常に丸められるので、`ROUNDED` はこれらに何もしません。マニュアルはどのように丸めるかを示していません。ここでは表現できる最も近い数値にするので、最後の 16 進の桁が異なることがあります。固定小数点の数値は `COMP-1` から 9 桁、`COMP-2` から 18 桁を受け取ります。`VALUE` は `1.5E0` のような浮動小数点定数かゼロでなければなりません。

宣言部分が、それ自身でエラーを起こしたために、終わりに達する前に再び必要になった場合も、プログラムはエラーで終了します。COBOL はこれを定義していません。GnuCOBOL はそれを再び実行します。IBM では、そのマニュアルが重大と呼ぶエラーであっても、プログラムは宣言部分の後で続行します。その場合についてマニュアルは何も示していないためです。

IBM の規則では、`SQRT`、`MEAN`、`ANNUITY` のような関数を含む式は、全体が浮動小数点で計算され、Programming Guide のとおり、結果は 16 進 14 桁で丸められます。メインフレームの関数は末尾の桁が異なることがあります。GnuCOBOL の規則ではこれらの関数は 96 桁を持ちます。`DISPLAY` は cobc と同じくそのすべてを表示します。1000000000 から 2147483647 までの結果はすべての桁で表示されますが、cobc 3.2 では最初の桁が失われます。`SQRT(-1)` のような無効な引数は、どちらでもプログラムを終了させます。cobc はゼロを返します。`RANDOM` は独自の数列を持ち、`WHEN-COMPILED` はプログラムが開始された時刻です。

IBM では `NUMVAL` と `NUMVAL-C` もそのような関数です。ただし数値はテキストから正確に得られます：これらは "return long (64-bit) floating-point values" です（Enterprise COBOL 6.4 の Programming Guide、"Converting to numbers (NUMVAL, NUMVAL-C, NUMVAL-F)"、115 ページ。その Language Reference は結果を "a floating-point approximation" と呼んでいます、605 ページ）。したがって式全体が浮動小数点になり（Programming Guide、"Fixed-point contrasted with floating-point arithmetic"、62 ページ）、テキストの数値に最も近い数値を持ちます。

IBM のバージョンが持たない関数：

- Enterprise COBOL 6.4 には `FRACTION-PART`、`CONCATENATE`、`SUBSTITUTE`、`SUBSTITUTE-CASE` がありません。その Language Reference のとおり、これらの名前はその場合利用者の関数の名前になり、プログラムは拒否されます。
- 規則の `syntax` にある IBM のバージョンがまだ持たない関数も、そのバージョンの Language Reference により拒否されます。たとえば `IBM:6.1` での `TRIM` です。6.4 の Migration Guide が 5.1 で変わったことを示しているので、5.1 は 5.2 の関数を持ちます。
- これら以外のバージョンについては関数がわからず、すべて拒否されます。

Micro Focus でも同じく、`syntax` にある `MFLEVEL` のレベル（`syntax = "MF:LEVEL-21"`）により、その Language Reference の関数で判断します（`crates/cobaltite-rules/src/intrinsics.rs` の `OF_MF`）。レベルは IBM のバージョンと同じく、`--dialect` にあればそれ（例：`--dialect MF:LEVEL-12`。`--rules` があっても同じ）、なければ `syntax` のものです。ソースの中のオプションもこれを使います（`FLAGCD`）。レベルはその製品すべての関数を持ちます。どのレベルにもない名前、たとえば `CONCATENATE` は、IBM と同じく拒否されます。

各レベルが持つもの：

- Net Express 3.0、3.1、4.0、Server Express 2.0、Visual COBOL と Enterprise Developer の 3.0 と 4.0（レベル 11 から 19）は同じ 56 の関数を持ちます（`lrpdf7.htm`、`HRLHLHPDF795`）。
- 2.2 Update 2 と 2.3（レベル 18）は、UTF-8 テキストの英字または英数字の引数に対する `ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID`、`UWIDTH` を加えます（ED22U2 の ULENGTH、GUID-B1074B5A。ED21、ED22、ED22U1 では 404）。その表 HRLHLHPDF795 には載っていませんが、ページはあるので、3.0 から 5.0（19、20）にもあります。6.0 は国別と UTF-8 の引数を加えます（GUID-60E2DD1E）。まだ実行しないものとして、このページを挙げて拒否します（[evidence.md](../../evidence/micro-focus.md#mf-pic-u)）。レベル 18 未満では、そのレベルにない関数として拒否します。
- 6.0（21）は `BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`HEX-OF`、`HEX-TO-CHAR`、`NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM` を加えます。
- 同じレベルの 7.0 は `TEST-DATE-YYYYMMDD` と `TEST-DAY-YYYYDDD` を加えます。
- 8.0（22）は `COMBINED-DATETIME`、五つの `FORMATTED-` 関数、`INTEGER-OF-FORMATTED-DATE`、`SECONDS-FROM-FORMATTED-TIME`、`SECONDS-PAST-MIDNIGHT`、`TEST-FORMATTED-DATETIME`、`UUID4` を加えます。
- 9.0 は `CONTENT-OF` を加えますが、これは 10.0 と 11.0 のマニュアルにはなく、12.0 のものにはまたあります。
- Visual COBOL と Enterprise Developer の 2.1 から 2.3（レベル 16 から 18）も同じ 56 を持ちます（amc.rocketsoftware.co.jp の ED21、ED22、ED22U1、ED22U2、ED23 の HRLHLHPDF795）。Net Express 5.0、5.0 WS3、5.1 WS1 と Server Express 5.1（レベル 12。目次 `lhtocc.htm` と `lrtocc.htm` の「... Function」の項目）も同じです。
- Visual COBOL 12.0 はレベル 24 で（その Directives の `LANGLEVEL` の「11.0 or later」）、その 87 の関数（「Definitions of Functions」の下の「The ... Function」のトピック）は 8.0 のものと同じで、`CONTENT-OF` も含みます。
- Net Express 6.0（14）以降はすべて `BOOLEAN-OF-INTEGER` と `INTEGER-OF-BOOLEAN` を持ちます（REUZE Developer 6.0d の `lhpdf910` と `lhpdf911`、HRLHLHPDF910、HRLHLHPDF911）。ページはありますが、表に行はありません。どちらも実行します。ブール値を使える箇所は、[ビット項目](README.md)の注にあります。
- レベル 13 から 15（Net Express 5.1 WS2 から 6.0 SP1、Visual COBOL R1、HRCDRHCDIR4E）は、レベル 12 と 16 の 56 の関数を持ち、レベル 18 以降の関数は持ちません。`TRIM` は、これらのレベルでは、そのレベルにない関数として拒否されます。
  - レベル 13 が二つのブール関数を持つかどうかを述べる本はないため、そのレベルではその理由で拒否します。
  - 根拠：[evidence.md](../../evidence/micro-focus.md#mf-functions-13-15)。
- Object COBOL 4.1（レベル 10、そのデフォルト）は 56 のうち `YEAR-TO-YYYY`、`DATE-TO-YYYYMMDD`、`DAY-TO-YYYYDDD` を除く 53 を持ちます（`lrpdf7.htm` の 11.9 節）。レベル 10 は、レベルがその製品すべての関数を持つので、Object COBOL 4.1 の 53 を持ちます。
- レベル 9（COBOL 3.1、COBOL Workbench 3.1）も 1989 年の Addendum の 42 を持ち、残りの 11 はレベル 9 では拒否されます（後述）。
- レベル 7 と 8 は 1989 年の Addendum の 42 の関数を持ち、残りの 11 は拒否されます：Microsoft COBOL 4.5（レベル 7、「MF(7)」）はそれらを完全にサポートし（最初のディスクの README.DOC、「Intrinsic Functions」）、デフォルトが `MF "8"` である Microsoft COBOL 5.0 のヘルプ（cobol2.hlp のトピック MF）はこの 42 を挙げます（cobol1.hlp のトピック「Intrinsic Functions」）。
- レベル 7 より前には関数はありません：`FUNCTION` は「when using MF(7)」のときの新しい予約語です（4.5 の CBL-CMPT.DOC、`lrares.htm`）。

レベル 9 もこの 42 を持つ理由（それ自身のマニュアルは見つかりません）：

- HP が MPE/iX 5.0 向けに再版した Micro Focus COBOL の Language Reference（「Copyright (c) 1978-1994 Micro Focus」、3kranger.com の BB243390047.15064、`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-*.htm`）はレベル 10 の本です：MF(10)、「additional features in Micro Focus COBOL Version 3.2」を挙げ（81 ページ）、V3.2 で MF(10) とともに加わった `TYPEDEF`（33 ページ。COBOL 4.0.5 の変更点）と、V3.1 で加わった DBCS と NCHAR の項目を持ちます。
- その組み込み関数はこの 42 だけで（47 から 49 ページ）、レベルは同じ系列の後の製品が持たない関数を持ちません。

この本が見つかる前に調べた記録：[evidence.md](../../evidence/micro-focus.md#mf-functions-level-9)。

ほかの方言も同じく、そのマニュアルにある関数だけを認めます（`crates/cobaltite-rules/src/intrinsics.rs` の `functions_of`）。`syntax` の方言名により、ISO ではそのバージョンにもよります。ほかの名前は拒否されます：方言に利用者関数があるもの（2002 以降の ISO、GnuCOBOL）では利用者関数として、そうでなければその方言にない関数として拒否します。

COBOL 85 の 1989 年の追補（ISO 1989:1985/Amd 1）の 42 の関数は、COBOL 2002 の最終委員会原案の 76（`iso/iso-iec-fcd-1989-2001.pdf` の 15.6 から 15.81）から、その附属書 D の項目 77 が新しいとする 34 を除いたものです。COBOL 85 そのものには関数はありません（FIPS PUB 21-2）。方言ごとには次のとおりです：

| 方言 | 関数 | 出典 |
| --- | --- | --- |
| `ISO:1985` | この 42 | 追補。文法はこれを COBOL 85 の一部とする：ANSI X3.23a-1989 を収めた FIPS PUB 21-3（`iso/fips-21-3-ansi-x3.23a-1989.pdf`）の 2.5 から 2.46 節（表 1、A-30 から A-32 ページ）。2001 年の Final Committee Draft の Annex D から得られる 42 と同じ。拒否のメッセージは FIPS PUB 21-3 を挙げる。テスト：`iso_1985_functions_are_the_42_of_x3_23a_1989_sections_2_5_to_2_46_fips_21_3` |
| `ISO:2002` | 76：この 42 と附属書 D 項目 77 の 34 | 2001 年の最終委員会原案、15 章 |
| `ISO:2014` | 87：それらと、`TRIM` を含む 11 | 2009 年の委員会原案 1.2、15 章と附属書 D.2 項目 4（855 ページ）。2010 年の最終委員会原案 1.0（SC22 N4561）の 15 章も同じ 87（15.7 から 15.93）で、拒否のメッセージはこれを挙げる。テスト：`iso_2014_functions_are_the_87_of_n4561_clause_15` |
| `ISO:2023`、`ISO` | 2014 年の 87。ほかの名前はわからない | ISO/IEC 1989:2023 は目次しか手元になく、それは 15 章より前で終わる |
| `GC` | GnuCOBOL 3.2 の 115。実装されていない 12 も含む | GnuCOBOL Manual 3.2-dev の付録 C（66 から 68 ページ）。3.2 の `cobc/reserved.c` の `function_list` と同じで、違うのは `acu.words` だけが有効にする `ABSOLUTE-VALUE` |
| `ACU` | この 42、`ABS`（`ABSOLUTE-VALUE` とも）、`COUNT-LEADING`、`COUNT-TRAILING`、`INTERVAL-TIMER`、`TRIM` | extend 11.0 の付録 F（docs.rocketsoftware.com）。後の四つは 10.2 で加わった（そのリリースノート 31、32 ページの ECN-4487、ECN-4490）。その `TRIM` は第二引数に取り除く文字を取る。使うのはその最初の文字だけで、先頭と末尾から取り除き、何も残らなければ結果は 0 文字になる。それにない `LEADING` と `TRAILING` は拒否される |
| `RM` | なし | RM/COBOL 12 の Language Reference には組み込み関数がない。`FUNCTION` は予約語にすぎない（付録 A、445 ページ） |
| `ILE` | 60：この 42 とほかの 18。`TRIM`、`TRIML`、`TRIMR` と日付・時刻の関数を含む | ILE COBOL Language Reference 7.3（SC09-2539-09）の表 39 と 483 から 519 ページ |
| `TANDEM` | この 42、`TEST-NUMVAL`、`TEST-NUMVAL-C` | NonStop COBOL Manual（862332-003）の表 97 から 100 と 699 から 742 ページ |
| `FUJITSU` | 56：この 42 とほかの 14。`ADDR`、`STORED-CHAR-LENGTH`、.NET の五つなど | NetCOBOL Language Reference V10.2 から V12.2 の 2.7、6.6、12.9。五冊とも同じ |
| `HITACHI` | 拡張仕様編と使用の手引が挙げるもの。1989 年の 42 のうち 40 を含む（`ORD-MAX`、`ORD-MIN` はない）。ほかの名前はわからない | 拡張仕様編（3021-3-605-60）と「COBOL2002 使用の手引 手引編」（3021-3-602-40）。標準の関数は「COBOL2002 言語 標準仕様編」にあるが、手に入らない ²⁶ |

²⁶ `HITACHI` の関数：

- 標準の関数は「COBOL2002 言語 標準仕様編」の 11 章にあるが、これは CD-ROM でしか提供されない（itpfdoc.hitachi.co.jp のマニュアル一覧）。
- 拡張仕様編（3021-3-605-60）は `ADDR`（15.4.3）、OLE2（18.5）と Unicode（25.5）の関数、21.10.2 がけたを拡張するもの（`ANNUITY`、`INTEGER`、`MAX`、`MOD` など）、`TRIM`、`LENGTH`、`CURRENT-DATE`、`WHEN-COMPILED` を挙げる。
- 「COBOL2002 使用の手引 手引編」（3021-3-602-40）は例外を検出する関数（21.8.1 (1)、426、427 ページ）、四つの `EXCEPTION-` 関数（21.7.1、420 ページ）、`STANDARD-DEVIATION` と `VARIANCE`（-PortabilityCheck、723 ページ）を挙げる。
- それらが参照する標準仕様編の節（11.18 `CURRENT-DATE`、11.22 から 11.25 の `EXCEPTION-` 関数、11.32 `LENGTH`、11.72 `WHEN-COMPILED`）は ISO の順ではないので、その一覧は ISO からは導けない。
- 標準仕様編の 11 章には少なくとも 71 の節があり（`WHEN-COMPILED` は拡張仕様編の版により 11.71 か 11.72）、ここで分かっている関数より多いので、ほかの関数もあるが、どれかは分からない。
- 調べたほかのマニュアルは、これら以外の関数を挙げていない。25.5.5 の `NCHARPOS` はデータ項目。

標準仕様編と関数の名前を探した記録：[evidence.md](../../evidence/README.md#hitachi-functions)。

したがって `ISO:1985`、`ISO:2002`、`ISO:2014` の関数は草案によるもので、刊行された規格はここにありません（2014 と 2023 の見本は目次の 15.3 で終わります）。拒否のメッセージもそう述べます：`FUNCTION TRIM, which ISO COBOL 2002 does not have, as a function of the user; by its Final Committee Draft (2001), a draft, as the published standard is not here`。

編集用 PICTURE は、`ZZZPP` のようにすべての桁の後に `P` を持つことができ、桁が `9` だけであれば前に持つこともできます。その他のもの、たとえば `VPPZZ` は拒否されます。cobc 3.2 はそれから奇妙なものを作ります。そのような項目には大きすぎる数値についてはサイズエラーになります。cobc がそれを見つけるのは、`P` の数と同じだけ桁が多い場合だけです。

`NUMVAL-C` は第 2 引数の通貨記号、それがなければプログラムの通貨記号を使います。その文字は大文字・小文字が同じでなければなりません。cobc 3.2 は正しい形でないほとんどのテキストからも数値を得ますが、`cobaltite run` はその場合エラーで終了します。また cobc の `TEST-NUMVAL-C` は記号の最初の文字しか認識しません。どちらにも従いません。

`CURRENCY SIGN` の定数は任意の英数字定数でよく、したがって 16 進定数でもかまいません：`X"40"` は `@` で、cobc 3.2 と同じです。`PICTURE SYMBOL` がなければ 1 文字でなければならず、あれば PICTURE 句の記号は `PICTURE SYMBOL` の定数です。16 進定数は 16 進数字の組だけからなる必要があります：`X"+4"` は拒否します。

各コンパイラーが除く文字は拒否します：

- IBM は Enterprise COBOL 6.4 の Language Reference の 129–130 ページにあるこの句の規則。
- Micro Focus は HRLHLHPDF205 の方言 MF の規則（`C` と `R` は使え、`E`、`N`、`G` は使えず、小文字の記号は大文字のものと同じ）。
- GnuCOBOL は cobc 3.2 が拒否するもの（IBM と同じですが `G` と `U` は使えます）。
- `PICTURE SYMBOL` の通貨文字列には数字と `+ - . ,`（Micro Focus と GnuCOBOL では `*` も）を使えず、Micro Focus では 32 バイト以下です。バイトはソースのエンコーディングで数えます：Shift_JIS が X'81E0' と X'8790' の両方に持つ ≒ はどちらでも 2 バイトです。バイトが分からない U+FFFD は拒否します（テスト `currency_string_bytes_in_the_encoding_of_the_source`）。

通貨文字列の編集：

- その文字列が記号そのものでないとき、たとえば `"EUR" WITH PICTURE SYMBOL "@"` では、PICTURE 中のその記号の最初の出現で項目のサイズに文字列の文字数が加わり、後続の出現ではそれぞれ 1 が加わります。編集では、固定挿入でも浮動挿入でも、記号が入る位置にその文字列が入ります。その項目から転記するときはそれを取り除きます（Enterprise COBOL 6.4 の Language Reference の 210 ページと 221–223 ページ、HRLHLHPDF40G）。
- ゼロで項目がすべて空白またはすべて星印になるとき（`BLANK WHEN ZERO`、またはすべての桁が `Z` か `*`、224 ページ）は、文字列が加える位置もそうなります。
- `PICTURE SYMBOL` のない小文字の記号、たとえば `"f"` は、IBM と Micro Focus では書かれたとおりに入れます。IBM では `"F"` と `"f"` は別の記号なので（129–130 ページ）、大文字・小文字だけが違う 2 つの記号は拒否します。ここでは PICTURE を大文字で読むためです（テスト `symbols_in_lower_case`）。
- IBM では、PICTURE の中で通貨記号と大文字・小文字が違う英字はその記号ではありません：記号が `"f"` のとき `PIC FF9.99` は拒否します（"Unlike all other PICTURE clause symbols, currency symbols are case sensitive"、129 ページ）。Micro Focus は同じ記号として扱い（HRLHLHPDF205）、ここでは他の方言も同じです。オプション `CURRENCY('f')` の記号も同様です。
- cobc 3.2 は記号だけを入れ、GnuCOBOL ではそれに従います。
- 第 2 引数がないとき、`NUMVAL-C` は Micro Focus では通貨文字列を（HRLHLHPDF711）、IBM では「the currency symbol specified for the program」を使います（607 ページ）。GnuCOBOL は示さないので拒否します。

ASCII にない文字を含む通貨文字列、たとえば `"€" WITH PICTURE SYMBOL "Q"` は、Micro Focus ではソースのエンコーディングでのバイトで編集します。`run`、コンパイルしたプログラム、Java で同じです（HRLHLHPDF205、`JSON GENERATE` のチュートリアル abk1742952287635）。この項目の `JSON GENERATE` と `XML GENERATE` は、ASCII にない文字すべてと同じく実行を終了させます（[UXJ025](../../unspecified-behaviour.md#登録済みの点)）。IBM では拒否します。

- **複数バイトの文字**（UTF-8 のユーロ記号など）：項目の大きさに加わる "the number of characters"（HRLHLHPDF40G）がバイト数かどうかを、ページは示していません。値は `MOVE`、`DISPLAY`、比較、算術で使えます。長さが要る場所は、バイトで数える `unguaranteed` を [UDT066](../../unspecified-behaviour.md#登録済みの点) に指定しないかぎり、実行の前に拒否します：`LENGTH OF`、集団の中でその後にある項目、`REDEFINES`、表、ファイルのレコード、その集団の `MOVE`。`cobaltite layout` とグラフはバイトで数え、その長さを仮定として示します。
- **`PICTURE SYMBOL` がないとき**、複数バイトの記号は拒否します（[UDT067](../../unspecified-behaviour.md#登録済みの点)）。windows-1252 のユーロ記号のように 1 バイトなら、PICTURE の記号にもなります。このような複数バイトの記号を持つ項目の長さは不明とし、`cobaltite check` が理由を示します。
- ほかに拒否するもの：このような文字列を `CHARSET"EBCDIC"` や `RUNTIME-ENCODING` と使うこと、`USAGE NATIONAL` の項目で使うこと。

`NUMVAL-F` と `TEST-NUMVAL-F` の引数の符号をどこに置けるかは、規則 `run.numval-f-sign` が決めます。IBM は `"before"`、Micro Focus は `"before-and-in-exponent"` です。それらのページは符号を数値の前にだけ描いています（SC27-8713-03 の 609 ページ、GUID-5166B535 と GUID-65449310）。そのため `1.5-` や `12CR` はそこでは数値ではなく、`TEST-NUMVAL-F` は符号の位置を返します。Micro Focus の構文図には指数の符号を通らない道がなく、`1.5E+3` は数値ですが `1.5E3` は数値ではなく、指数の前が 16 桁を超えるものも数値ではありません（[何を直すか](../../using/strings-functions.md)）。GnuCOBOL は `"before-or-after"` で、cobc 3.2 で実測しました（`PROBE63`、`-std=default`、`ibm`、`mf`）。指数がなければ、`NUMVAL` と同じく符号を数値の後に置くことができ、`CR` や `DB` でもかまいません。COBOL 85 規格には `NUMVAL-F` がなく、`ISO1985` は IBM と同じく `"before"` です。

GnuCOBOL では、整数の指数によるべき乗はすべての桁を持ち、その他は 96 桁を持ちます。また `2 ** 3 ** 2` は 2 ** 9 です。IBM では 8 ** 2 であり、小数部を持つ指数は式全体を浮動小数点のものにし、結果は正確な値に最も近いものになります。それ以外の場合は、Programming Guide のとおり、一部の桁が切り捨てられる前の結果はすべての桁を持ちます。除算や `**` を含む指数はそこでは拒否されます。`0 ** 0` や `(-3) ** 0.5` のように結果がない場合はサイズエラーになります。`ON SIZE ERROR` がない場合は、IBM のマニュアルのとおりに続行しますが、そのメッセージは出しません。これは cobc 3.2 と同じです。サイズエラーを含む条件は、GnuCOBOL ではプログラムを終了させます。cobc 3.2 は両方が定数の場合 `3 ** -1` を 9 と計算しますが、これには従いません。

数値に転記される編集済みの数値は、編集される前の数値になります。それは PICTURE の形をしていなければならず、そうでなければプログラムはエラーで終了します。cobc 3.2 は見つかった数字を取ります。cobc は `DB` の符号も失いますが、これには従いません。

符号付きの数値に対する `INSPECT` は、その数字だけを見て、符号はそのまま残ります。数字は他の数字にしか置き換えられません。`INSPECT` の句の中の符号付きの数値は GnuCOBOL では拒否されます。GnuCOBOL は格納されたままのバイトを探すためです。

定数付きの `STOP` はそれを表示し、標準入力から 1 行を待ちます。標準入力が終わりに達していれば、cobc 3.2 と同じくプログラムはすぐに続行します。`accept = "standard-input"` を持たない[入力の記述](../../using/input/README.md)の場合も同様です。

`EXTERNAL` ファイルは、それを持つすべてのプログラムで同じものです。それぞれが自分の `FILE STATUS` を設定し、自分の宣言部分を実行します。cobc 3.2 では `CANCEL` がそのようなファイルを閉じ、`INITIAL` プログラムの終了も同様です。IBM のマニュアルによれば、閉じるのはそれ以外のファイルだけです。IBM のマニュアルは記述が一致することも求めており、`RELATIVE KEY` は `EXTERNAL` でなければなりません。cobc はこれを検査せず、最初のプログラムの記述を、その `DEPENDING ON` の項目とともに使いますが、その `RELATIVE KEY` は使いません；これは拒否されます。プログラムがそのようなファイルに `ADVANCING` 付きで書き出す場合、すべてのプログラムに対して行があります。IBM では、その場合 `ADVANCING` のないプログラムはそのファイルに書き出せません。何が起こるかわからないためです。

索引ファイルと相対ファイルについては、cobc 3.2 のいくつかの動作を誤りとみなし、従いません：相対ファイルの順次の `DELETE` や `REWRITE` が、読み込んだレコードではなく `RELATIVE KEY` に従うこと、`REWRITE` が存在しない相対レコードを作ること、ファイルが副キーを持つ場合に順次の `REWRITE` が 22 で失敗すること、`ACCESS DYNAMIC` の相対ファイルに対して `GIVING` がすべてのレコードを同じ番号に書き出すこと。また、索引ファイルの順次の `REWRITE` が主キーを変更できること（ここでは `FILE STATUS` は 21 になります）、および `ACCESS DYNAMIC` の相対ファイルで、別のレコードに対する `WRITE`、`REWRITE`、`DELETE` が `READ NEXT` の読む位置を動かすことにも従いません。

`READ PREVIOUS` は GnuCOBOL の索引ファイルについて、各キーで、重複キーがあっても使え、`START` の後、ファイルの両端、`READ NEXT` と混ぜた場合に、cobc 3.2 と同じように進みます。相対ファイルについては拒否されます。cobc 3.2 はそこで誤ったレコードを読むためです。Micro Focus については [Micro Focus の READ PREVIOUS](execution.md#micro-focus-の-read-previous) を参照してください。

ロックの効果は、同じファイルを開いている別のプログラムにしか見えません。`cobaltite run` は他のプログラムを締め出さず、それらのロックにも気づきません：`LOCK MODE`、`SHARING`、`RETRY`、ロックの句、`UNLOCK` は GnuCOBOL では受け付けられ、何もしません。一つのプログラムの中では cobc 3.2 でも効果は見えません。`ALLOWING`、`MASS-UPDATE`、`FOR LOCK` は拒否されます。他の方言のロックも同様です。Micro Focus については [Micro Focus の LOCK MODE と SHARING](execution.md#micro-focus-の-lock-mode-と-sharing)を参照。

`EXCEPTION-STATUS` と `EXCEPTION-FILE` は、cobc 3.2 が `-debug` なしで行うのと同じように、最後の例外を示します。それがどれかわからない場合、たとえば `ON SIZE ERROR` なしで結果が切り捨てられた後や `SORT` の後では、それを問い合わせるとプログラムはエラーで終了します。`MODULE-DATE`、`MODULE-TIME`、`MODULE-FORMATTED-DATE` は、`WHEN-COMPILED` と同じくプログラムが開始された時刻です。次のものはプログラム以外のものに依存するため拒否されます：`EXCEPTION-STATEMENT` と `EXCEPTION-LOCATION` は cobc のオプションに、`MODULE-PATH` と `MODULE-SOURCE` はコンピュータに、`LOCALE-…` はそのロケールに依存します。

報告書については二つは大きく異なります。Enterprise COBOL 自体は報告書を持たず、オプションのプリコンパイラがあるだけで、それは手元にありませんでした。したがって IBM では COBOL 85 の規則に従い、ページの間には改ページを入れます。GnuCOBOL では印刷されるファイルは cobc 3.2 のものです：ページは空行で終わり、ほとんどの場合 `PAGE LIMIT` の指定より 1 行短く、ページがいっぱいかどうかは `GENERATE` の開始時にだけ調べられます。cobc が意味をなさないものを印刷する場合、プログラムは拒否されます：`PAGE LIMIT` のない報告書、行番号付きの `NEXT GROUP`、`LINE PLUS` 付きの `PAGE FOOTING`、`NEXT PAGE` の `CONTROL HEADING`、複数行の、または `NEXT PAGE` の `REPORT FOOTING`、制御用以外の集団に対する `USE BEFORE REPORTING`、`PAGE-COUNTER` の変更、および `PROCEDURE DIVISION` の中の `SUM` を持つ項目です。

cobc 3.2 のいくつかの動作は誤りとみなし、従いません。cobc は `UPON` と `RESET` に従わず、一つの集団に複数の合計がある場合、他の合計を誤って加算します。複数の制御が見出しを持つ場合は見出しを繰り返し、`CONTROL HEADING FINAL` は決して印刷しません。ページを越える `NEXT GROUP`、または `PAGE FOOTING` を越える `LINE PLUS` の後では、次のページの行が誤った位置に置かれます。また、その前に `TERMINATE` のない `INITIATE`、および `INITIATE` のない `GENERATE` や `TERMINATE` の後も続行しますが、ここではプログラムはエラーで終了します。

`LINAGE` を持つファイルについては、`ADVANCING` のない `WRITE` の動作が二つで異なります。IBM では `AFTER ADVANCING 1` と同じです。cobc 3.2 では各レコードがそれぞれ 1 行になり、末尾の空白は除かれます。行数が有効でない場合、GnuCOBOL では `FILE STATUS` が 57 になり、IBM ではプログラムがエラーで終了します。

数値が一つの `RECORD CONTAINS` は、IBM では、プログラムがより短いレコードを記述していても、すべてのレコードの長さを示します：残りはレコード領域にあるものです。GnuCOBOL では各レコードが自分の長さを保ち、数値は最大の長さにすぎません。数値がレコードと一致しない場合、IBM ではプログラムが拒否され、GnuCOBOL では cobc 3.2 と同じくレコードの長さが優先されます。cobc 3.2 は、長さの異なるレコードで記述された空のファイルを開くと `FILE STATUS` 39 も返しますが、これには従いません。

レコード領域より短いレコードを `READ` が返した後、領域の残りは IBM では未定義で、GnuCOBOL では元のまま残ります（`kept`）。

- IBM の根拠：6.4 の Language Reference の "READ statement notes" と "Processing files with variable-length records or multiple record descriptions"、および 6.4 の Programming Guide の "VLR" によります。これは順ファイル、相対ファイル、索引ファイルについて言えます。
- 例外は行順ファイルで、そこでは残りは空白です（6.4 の Programming Guide の "Reading records from line-sequential files"）。これはここでのすべてのコンパイラについて同じです。
- これらのバイトの内容を述べる IBM のマニュアルはありません：1983 年の OS/VS COBOL から Enterprise COBOL 6.4 まで、触れているものはすべて未定義としています。調査の記録は [evidence.md](../../evidence/README.md#ibm-rest-of-area) にあり、エラーメッセージもこの調査を示します。
- これらのバイトを使うプログラムは引き続き拒否します：ユーザーがそう決めました（ANSI X3.23-1985 READ の一般規則 13；ISO/IEC FCD 1989:2001 B.2 の 39；CD 2009 A.2 の 42）。対象の 14 本の NIST プログラムは、どれもこれらのバイトで PASS か FAIL を決めていません。12 本は引き続き拒否され、RL207A と RL209A は下の `MOVE` の規則によって実行されます（表は [evidence.md](../../evidence/README.md#ibm-rest-of-area)）。

これは規則 `rest-of-area = "undefined"` です（`crates/cobaltite-ir/src/undefined.rs` にこれらの規則があります）：

- インタプリタ、Java、コンパイルされたプログラムは、何かが入れられる前にそのようなバイトを文が使うと、同じエラーでプログラムを終了させます：`MOVE`、`DISPLAY`、比較、計算、添字と部分参照、および `WRITE` と `REWRITE` が書き出すレコードの部分です。
- 文字から文字への `MOVE` は、転記するバイトを使いません：それらをそのまま各受け取り側の項目に入れ、未定義のバイトはそこでも未定義のままです。後でそれを使ったときだけがエラーです。
  - 根拠：6.4 の Language Reference の "Alignment rules"（p. 174：左から、右側で切り捨てまたは空白で埋める）、"Elementary moves"（p. 403）、"JUSTIFIED clause"（p. 198：右から）、"Group moves"（p. 405：集団転記は英数字から英数字への転記として扱われ、数字項目や編集項目への転記でも同じ）。
  - したがって、NIST IX217A と SQ224A のようにレコード全体を別の項目に `MOVE` してもエラーではありません。切り捨てられた部分は受け取り側の項目に届きません。
  - 基本項目を数字項目や編集項目に転記すると変換が行われ、そのすべてを使います。
  - `WRITE ... FROM`、`REWRITE ... FROM`、`INITIALIZE` も同じように移します（"FROM phrase"、pp. 304、432、473。"INITIALIZE statement"、p. 352）。Java でも同じで、レコードが印を受け取ってから、書かれる部分が検査されます。
  - `RELEASE ... FROM` は `MOVE` に続く `RELEASE` です（"RELEASE statement"、p. 430）。そのため、レコードが印を受け取ってから全体として使われます。短い `SORT` のレコードは自分のバイトだけを受け取ります。`RELEASE` は記憶域のほかの部分を変更しないので、その後も印は残ります。
  - Java がこうするのはこれらの文だけです。ほかの文の送り出し項目は、使われたものとして検査されます。
- 印が消えるのは、値が入れられる場所で、入れられた時だけです。そのため、`CANCEL`、`SORT`、`FREE` のようにプログラムに何も入れない文は印を消さず、`INITIALIZE` は `FILLER` と飛ばした項目の印を残し、それらを使うと警告を出して続きます（[それで変わる結果](../../using/other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)）。
  - `STRING` は埋める部分だけを変更し（"STRING statement"、p. 461）、`INSPECT` は一部の文字だけを変更し、`UNSTRING` がどの文字を変更するかも追跡されません。そのため、これらが使うものはすべて（受け取り側の項目も）検査されます。
  - そうした文を持つプログラムでは `MOVE` は印を運びません：そこでは未定義のバイトの `MOVE` がエラーになり、未定義のバイトの使用は引き続き拒否されます。`JSON` と `XML` の文、報告書、画面の `ACCEPT`、`ACCEPT ... FROM ENVIRONMENT`、パラメーターのある節でも同じです。
  - 他のプログラムが使う記憶域にも印は運ばれません：`LINKAGE`、`EXTERNAL`、`GLOBAL` の項目です。それらへの未定義のバイトの `MOVE` はエラーです。
  - 呼び出し元に戻れるプログラム（`USING` があるか、`GOBACK`、`EXIT PROGRAM` または手続き部の終わりに到達できるもの）も、実行単位の最初のプログラムでない限り印を運びません。そのプログラム自身の `WORKING-STORAGE` の内容は次の呼び出しまで保たれ、そこへ運んだ印は呼び出しをまたいで保つ必要があります。それは行っていないので、そこでは未定義のバイトの `MOVE` がエラーです。
    - Java では実行単位の最初のプログラムは、クラスが `main` を持つプログラム、つまりほかのどのプログラムからも呼ばれないものです。最初のソースとは限りません（`ksub.cbl kmain.cbl` は `KMAIN` から始まります）。ほかのプログラムから呼ばれるプログラムは決して最初ではありません。
- なくなった記憶域に印はありません：解放されたメモリ、プログラムが戻った後の `LOCAL-STORAGE`、取り消されたプログラムです。呼ばれたプログラムの `CANCEL` は、呼び出し元のレコードの未定義のバイトを未定義のまま残します。
- `CALL` は引数を使うので、未定義のバイトを渡すことがエラーで、`CALL` で報告されます。
  - 根拠：`BY REFERENCE` ではその項目は "occupies the same storage area as the data item in the called program" で、`BY CONTENT` では呼ばれたプログラムがその値を受け取ります（"CALL statement"、pp. 320、321）。呼ばれたプログラムは `LINKAGE` 項目の内容を検査しないので、印を運べません。
  - `BY REFERENCE` の引数の後ろにあるレコードの残りは、呼ばれたプログラムの仮引数のほうが長いときだけ使われます：両者は "must describe the same number of character positions" です（p. 320）。
    - 仮引数がそこの未定義のバイトを含むなら、プログラムに入る前に `CALL` で実行が止まります。最も長い記述で決まります：仮引数を再定義するレコードと、`OCCURS DEPENDING ON` の最大の反復回数です。`OCCURS UNBOUNDED` はレコードの終わりまで届きます。
    - さらに渡される仮引数は、それを渡す `CALL` で検査します。
    - 記述の `[[calls]]` が `CALL` に応えるときは、どれだけ使うかがわからないため、レコードの残りを使うものとします。[MQ](../../execution/communication.md#呼び出しが使うバイト) と DL/I を実行するときは、それぞれのマニュアルのページがプログラムに埋めるよう定めるバイトだけに値を求めます（[一部だけ値を入れた I/O 域](../../using/input/README.md#一部だけ値を入れた-io-域)）。
    - 存在しないプログラムは何も使いません：`ON EXCEPTION` を実行するか、そのプログラムがないとして実行を終えます。
    - Java も、仮引数が届くところまでだけ、引数の後ろを調べます。ただし、呼ばれたプログラムが使う仮引数が引数より長い場合はまだ対応していません：リテラルで書くと変換時にそのプログラムを拒否し、項目やポインタの名前で書くと実行が `CALL` で止まります（[手引き](../../using/other-results.md#短いレコードの一部を渡す-call)）。
  - 何を呼ぶ場合でも、`CALL` は `GLOBAL` ファイルのレコードも使います。含まれるプログラムがそれを自分のものとして使うためです。そのため、`GLOBAL` のレコードに未定義のバイトがあるときの呼び出しもエラーです。
  - 実行単位のプログラムが `LINKAGE` 項目のアドレスを取るか設定し、かつ `CALL` がそのようなレコードの項目を `BY REFERENCE` で渡す場合は、実行前に拒否します：呼ばれたプログラムがそのアドレスを保持し、後の呼び出しでレコードを読むことができ、それは追跡できないためです。
  - 追跡するのはプログラム自身のファイルのレコード領域だけです。内部プログラムが外側のプログラムの `GLOBAL` ファイルを、または `EXTERNAL` ファイルを `READ` して短いレコードを得た場合は、未サポートとして実行を終えます；レコード領域と同じ長さのレコードは通常どおり読みます。
  - `INVOKE` と、`COMMAREA` 付きの `EXEC CICS LINK`・`XCTL` も呼び出しです。`INVOKE` は引数を `BY VALUE` で渡す（p. 363）ので、引数は使用され、その印は一つも忘れません；`COMMAREA` は `BY REFERENCE` として渡される（LINK、CICS TS 5.3 Application Programming Reference の 391 ページ）ので、それを含むレコード全体とともに使用され、`LINK` の後にその印を忘れ、上記の保持されたアドレスの拒否にも数えます。自分の `DFHCOMMAREA` をさらに渡すプログラムは、`LENGTH` が示すだけのバイトを使います。
  - その他の `EXEC CICS` コマンド、`EXEC DLI`、`EXEC SQL` もデータを渡すので、送る内容を引数と同様に検査します。どれも前もって印を忘れません：CICS、DL/I、SQL が記憶域に入れた内容は、入れた場所でだけ印を失います。
    - `EXEC CICS`：項目にある名前や数値はコマンドの前に、コマンドがデータ域から送るバイトは取り出す場所で、送るバイトちょうどを検査します：`INTO` 以外のすべてのデータ域（`WRITEQ TS` の `FROM`、「the data to be written to temporary storage」、CICS TS 5.3 Application Programming Reference の 864 ページ；ほかに `WRITEQ TD`、`START`、`SEND`、`WEB SEND`、`PUT CONTAINER`、`WRITE`、`REWRITE`、`RETURN COMMAREA`、`RIDFLD`、`DOCUMENT` のデータ、`SYMBOLLIST` と `VALUE`、`URL`、`HTTPHEADER`）。`LENGTH`、`FLENGTH`、`FROMLENGTH` があると、送るバイトは項目より少ないことも、項目を越えてレコードの終わりまで続くこともあり、添字や部分参照で位置が動きます。`INTO` はデータの長さだけのバイトを受け取り、`QIDERR`、`ITEMERR`、`NOTFND` の後は何も受け取りません；残りは印を保ちます。`SET` とコマンドが設定する `LENGTH` は、受け取ったバイトの印を失います。`cics.mapsets` がないとき、`SEND MAP FROM` はシンボリック・マップのうち名前があり LOW-VALUES でないフィールドだけを送るので（dfhp4_sendmap）、検査するのはそれらのバイトだけで、`FILLER` は検査しません。
    - `EXEC DLI`：名前や数値はコマンドの前に、送るバイトは取り出す場所でちょうどを検査します：`ISRT`、`REPL`、`DLET`、`LOAD` の入出力域にあるセグメント（`SEGLENGTH` がなければ項目を越えることがあります）、`KEYS`、`LOG`、`CHKP`、`SYMCHKP` の域。`INTO` と `KEYFEEDBACK` は受け取りで、`GE` の後は何も入りません。
    - `EXEC SQL`、文が読む場所で：入力ホスト変数とその標識変数（「to pass data to the database」、Pro*COBOL Programmer's Guide 10.2、2-5）、`OPEN` が開くカーソルのホスト変数、`PREPARE` と `EXECUTE IMMEDIATE` のテキスト、`FOR`、`ABSOLUTE`、LOB バッファ、記述子、SQLDA；ホスト表は送る行ごとに `FOR` の行数まで。`VARCHAR` の入力値は長さが覆う文字だけを検査し、動的な文のテキストを持つホスト変数は `VARCHAR` でも全体を検査します。出力ホスト変数は検査せず、何も受け取らないホスト変数（`NULL`、`NOT FOUND`、`COMMIT`）は印を保ちます。
  - `CALL` では `BY REFERENCE` の引数の印だけを忘れます：一部だけ渡されたレコードの残りは未定義のままです。`RETURNING` の項目は、値を受け取ったときに定義されます。`ON EXCEPTION` や `ON OVERFLOW` では "is not changed"（p. 323）なので、未定義のままです。
  - `GLOBAL` や `EXTERNAL` のレコード、`GLOBAL` のファイルのレコード、文がアドレスを取るレコードの印も、ほかのプログラムが変更できるとしても残ります：後でその未定義のバイトを使うと、通さずに拒否します。
  - `CALL` を持つプログラムは、引き続き `MOVE` で印を運びません。
  - 呼ばれたプログラムが引数の終わりより後ろ、レコードの残りに入れたものは印を保ちます：後でそのバイトを使うと拒否されます。
- Micro Focus の `ACCEPT ... FROM ENVIRONMENT` が未定義のまま残したものも運ばれません：HRLHLHPDF801 はその項目が未定義だとしか言っていないので、それを `MOVE` することがエラーです。
- 検査するのはレコード領域にあるプログラム自身の項目と、`MOVE` がそのバイトを運んだ先の項目だけで、そこを指す項目は検査しません。また、記述上レコードが領域より短くなりうるファイルだけが対象です。
- バイト自体は空白です。これは、何も指定されていない場合にプログラムが見るものです。`READ ... INTO` は、文字と集団項目では読み込んだレコードだけを転記するので、それを受け取る項目の残りは、`MOVE` が埋めるのと同じく空白になります。
- Java は文の開始時にその位置を検査するので、`FROM` または `BY` がそのような項目を使う `PERFORM VARYING` は変換されません。

GnuCOBOL の規則では、制御文字は `LINE SEQUENTIAL` ファイルに書き出されず、`FILE STATUS` は 71 になります。また、制御文字を含む行を読むと 09 になります。タブとその他いくつかは、読むときにはエラーになりません。IBM では他の文字と同じように書き出され、読み込まれます。

`RECORD DELIMITER`、`PADDING CHARACTER`、`VALUE OF` は何もしません。ブロックもテープもないためです。[`VALUE OF FILE-ID`](../../using/file-id.md) だけはファイルの名前を決めることがあります。GnuCOBOL では、`RECORD DELIMITER IS LINE-SEQUENTIAL` はファイルを `LINE SEQUENTIAL` にします。Micro Focus の 4.0 以降では、`LINE-SEQUENTIAL` と `BINARY-SEQUENTIAL` がファイルの種類と違うと拒否します。ページが食い違うためです：[`UFI053`](../../using/record-delimiter.md)。

浮動挿入記号を持つ PICTURE には長すぎる数値についても同じことが言えます。cobc 3.2 は -10156.00 を `PIC +(4)9.99` に `-0156.00` として転記します：失われた桁が、それでもゼロ抑制を終わらせるためです。`cobaltite run` はそれを ` -156.00` にします。
