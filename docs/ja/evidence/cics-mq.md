# 探した記録：CICS、IMS、IBM MQ

[English](../../evidence/cics-mq.md) · [简体中文](../../zh/evidence/cics-mq.md) · 日本語

この文書は英語版 [`docs/evidence/cics-mq.md`](../../evidence/cics-mq.md) の翻訳です。正式なのは英語版です。

[探した記録](README.md) の一部です。関連：[文書の目次](../README.md#文書の目次)

<a id="cics-five-options-of-enterprise-developer"></a>

## CICS：Enterprise Developer がサポートする五つのオプション

2026-12-21 に、ほかのシステムの `SYSID`、`RBA` と `XRBA` 付きの `WRITE`、`READNEXT` と `READPREV` の `TOKEN`、`SEND MAP` の `SET`、コンテナの変換で CICS が何をするかを調べました。結論は [cics.md](../execution/cics.md#five-options-of-enterprise-developer) にあります。

見つかったもの：

- `reference/micro-focus/other-books/cics-support.tsv` とページ `HRRHCAPI*.html` の Enterprise Developer 11.0 のラベル：ラベルだけで、動作はありません。
- `https://publibfp.dhe.ibm.com/epubs/pdf/` の CICS TS 5.3 Application Programming Reference SC34-7402-00（`dfhp4h00.pdf`）、Application Programming Guide SC34-7401-00（`dfhp3h00.pdf`）、Intercommunication Guide SC34-7415-00（`dfht1h00.pdf`）。5.2 のもの（`dfhp4g00`、`dfhp3g00`、`dfht1g00`）も。`reference/` には保存していません（それぞれ 3.5 から 5.9 MB）。
- Web 取得で読んだ CICS TS 6.x と 5.6 の READNEXT、WRITE、「CICS-supported conversions」（dfht8kn）、「Latin-1 and Latin-9」（dfht8c0067）、5.5 の FILE attributes（dfha4_attributes）。
- `reference/ibm/` にある CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1（1991）、「Full function BMS」、189 ページ：`SET` のページ一覧と、データストリームの形式が保証されないこと。
- `SYSIDERR` のときの EIBRCODE のバイト 1、2：CICS TS 5.3 API リファレンス SC34-7402-00、EIB フィールド、EIBRCODE の注 1 と図 5（印刷 899 ページ、PDF 913 ページ）。2026-12-21 に `pdftotext -raw` でページの文字を確認：X'0C00' は「name not that of TCTSE」、X'0C04' は「name not that of remote TCTSE」。EIBFN X'0E'（`LINK`）には `SYSIDERR` の行がありません。
- ESDS への `WRITE` のバックアウト：CICS TS 5.3 Recovery and Restart Guide SC34-7424-00（同じ場所の `dfht2h00.pdf`。2026-12-21 に `dfha*`、`dfhe*`、`dfhs1`、`dfht2` から `dfht5` の名前を順に試して発見）、「Transaction backout」、「BDAM files and VSAM ESDS files」（18、19 ページ）：「CICS cannot remove new records added by the unit of work」。グローバルユーザー出口 XFCLDEL がレコードに削除の印を付けることがあり、それがなければ「CICS handles the unit of work as backout-failed」。「Logical delete not performed」（24 ページ）も参照。どちらも記述にはないので、そのときの `SYNCPOINT ROLLBACK` は拒否のままです。
- `READNEXT` と `READPREV` の `TOKEN`（2026-12-22、`pdftotext -layout` で取り出した SC34-7402-00 のテキスト）：READNEXT の 457 ページ（「CICS supports only one TOKEN in a browse sequence」、「An UNLOCK in a browse invalidates the TOKEN returned by the last request」）と 462 ページ（TOKEN、UPDATE：「If you specify UPDATE, you must also specify TOKEN」）、READPREV の 472 ページ（その TOKEN の文には `RESETBR` がありません）、DELETE の 150 ページの TOKEN（「returned on a previous READ UPDATE or BROWSE for UPDATE request」）と 151 ページの RESP2 47、UNLOCK の 721 と 722 ページ（「It only invalidates the TOKEN value so that it cannot be used to complete an update」。READNEXT や READPREV の UPDATE の TOKEN では「the UNLOCK command invalidates the TOKEN value」）。

見つからなかったもの：

- CICS のページで、VSAM が入力順ファイルの新しいレコードのアドレスをどう計算するか：WRITE は CICS が計算するとしか述べていません。Micro Focus の File Handler（Server Express 4.0 SP2、amc.rocketsoftware.co.jp の `fhexfh.htm`、「Relative Byte Addressing」）はアドレスをどこに置くかを述べ、どう数えるかは述べていません。Enterprise Developer 11.0 のページ EXTENDEDESDS（GUID-1833BA68）、EXTENDEDESDSXRBA（GUID-391E537A）、SXRBAFORMAT（GUID-6996F4F6）は拡張ファイルを有効にするだけです。Web 検索（`Enterprise Server ESDS "relative byte address" Micro Focus file handler record sequential RBA offset`、`z/OS DFSMS Using Data Sets "relative byte address" "control interval" ...`）は File Handler と DFSMS の制御インターバルのページを見つけましたが、CICS の規則はありませんでした。
- BMS が `SET` で返すデータストリームのバイト：5.3 の API リファレンスにも Application Programming Guide にも、SC33-0512-1 にもありません。
- Enterprise Developer のファイルが RLS モードかどうか：READNEXT と READPREV のページ（HRRHCAPIAR02、AR03）にはラベルしかありません。
- `READNEXT` と `READPREV` の `TOKEN` について、5.3 の READNEXT、READPREV、REWRITE、DELETE、UNLOCK のページは次のことを述べていません：ファイルへの `REWRITE`、`DELETE`、`UNLOCK` が、それが指定しないブラウズのトークンを終わらせるかどうか（拒否）、有効でなくなったトークンがどの条件になるか（`INVREQ` 47 の文は更新のための読み取りについてのもので、47 は UNLOCK から推論）、`RESETBR` が `READPREV` のトークンを終わらせるかどうか（「only one active TOKEN at a time for a given REQID」から推論）。
- CICS の変換イメージがどの技法（ラウンドトリップ、強制サブセットなど）を使うか：dfhp3_dcprep にはなく、Web 検索（`CICS "Enabling Unicode data conversion by z/OS" CONVERSION technique search order ...`）では `ER` を使うという Db2 の助言しか見つかりませんでした。
- CICS 自身の変換表のバイト：「Earlier releases of CICS used a set of tables to carry out conversions, and conversions that use those tables continue to be supported」（Application Programming Guide 5.3、dfhp3_dcprep）ですが、それを示すページは見つかりませんでした。
- `https://www.ibm.com/docs/...` と `https://www.ibm.com/docs/en/SSGMCP_5.6.0/pdf/api-reference_pdf.pdf` は curl に 403 を返します。Web 取得なら HTML のページを読めます。`dfhp4h01.pdf` は 404、6.1 の `dfha4_attributes` は 404 です。

<a id="cics-container-conversion"></a>
## CICS：コンテナの変換

2026-12-22 に、`FROMCODEPAGE` と `INTOCODEPAGE` のコードページ、`CONVERTST(NOCONVERT)` の値、CCSID 1201 と 1202 のバイト順を調べました（台帳 T0061）。結論は [cics.md](../execution/cics.md#conversion-of-containers) にあります。

見つかったもの：

- コードページの IANA の名前：CICS TS 5.3 Intercommunication Guide SC34-7415-00（`dfht1h00.pdf`、`reference/ibm/`）、第 35 章「CICS-supported conversions」（dfht8kn）、表 33 から 69、361 から 373 ページ。`pdftotext -raw` で読みました。
- これらの名前で大文字と小文字は区別されません：IANA のレジストリ「Character Sets」（`https://www.iana.org/assignments/character-sets/character-sets.xhtml`）の「no distinction is made between use of upper and lower case letters」。
- `NOCONVERT` は「CVDAs and numeric values」（dfha813）で 734 で、すでに `crates/cobaltite-ir/src/cvda.txt` にあります。
- オプションと条件：CICS TS 5.3 API リファレンス SC34-7402-00、PUT CONTAINER（428 から 431 ページ）と GET CONTAINER（284 から 288 ページ）。
- 「Handling CCSID 1200」：Application Programming Guide 5.3 SC34-7401-00（dfhp3_dcprep、296 ページ）：バイト順マークが別に示さない限り 1200 はビッグエンディアンで、CICS は 1200、1201、1202 の間を自分で変換します。

見つからなかったもの：

- CCSID 1201 と 1202 のバイト順（後に T0141 で見つかりました。下を参照）。調べたもの：上の CICS TS 5.3 の 3 冊、z/OS 2.4 XML System Services SA38-0681-40（`reference/ibm/`、「UTF-16 (big endian) 1200」だけ）、Enterprise COBOL 6.4 Language Reference（big-endian、little-endian、byte order mark という語だけ）、CDRA パッケージの索引 `tabindex.txt`（`reference/ibm-cdra/intro.zip`、1200 だけ）。`https://www.ibm.com/docs/api/v1/content/...` は curl に 403 を返し、Wayback Machine はそのとき停止中で、`publibfp.dhe.ibm.com/epubs/pdf/` の PDF 名 `cunu100_v2r3` から `cunu100_v2r5` と `cunu1a00` から `cunu1a30`（z/OS Unicode Services）は 404 でした。

### CCSID 1201 と 1202 のバイト順

1201 は UTF-16 ビッグエンディアン、1202 は UTF-16 リトルエンディアンで、1200 も UTF-16 ビッグエンディアンです（2026-12-22 に調査、台帳 T0141）。IBM の CCSID レジストリと CICS 自身のコードページ表の両方がそう書いています。

見つかったもの：

- CICS TS 5.3 Internet Guide SC34-7416-00（`reference/ibm/cics-ts-5.3-internet-guide-sc34-7416-00.pdf`）、付録 A「HTML coded character sets」、表 27、396 ページ：「Unicode UTF-16 big-endian utf-16be 1201」と「Unicode UTF-16 little-endian utf-16le 1202」、「UTF-16 utf-16 1200」。付録は「All of these values are valid for code page conversion options」と書き、WEB RECEIVE と WEB SEND（クライアントとサーバー）、WEB CONVERSE、DOCUMENT RETRIEVE、WEB READ FORMFIELD、WEB STARTBROWSE FORMFIELD が対象です。
- CICS TS 5.2 Internet Guide SC34-7281-00（`reference/ibm/cics-ts-5.2-internet-guide-sc34-7281-00.pdf`）と CICS TS 5.6 のページ「HTML coded character sets」（dfhtldy、`https://www.ibm.com/docs/en/SSGMCP_5.6.0/reference-connectivity/web/dfhtldy.html`、web fetch で読みました）にも同じ行があります。
- IBM Globalization の CCSID 情報文書（CDRA レジストリ、Wayback のキャプチャを `reference/ibm/globalization-ccsid/` に保存）：CCSID 1201（04B1、2014-11-30 のキャプチャ）「Data is big endian order」、エンコード方式 7200。CCSID 1202（04B2、2016-06-16）「Data is in little endian order」、エンコード方式 720B。CCSID 1200（04B0、2016-03-27）「Data is big endian order」、エンコード方式 7200。
- エンコード方式のページ（`es.html`、2018-04-05 のキャプチャ）：7200 は「Unicode, UCS-2, including UTF-16 to allow for support of surrogates, Big Endian order」、720B は同じで「Little Endian order」。
- 2 つのページの違いは私用領域だけです：1200 は「PUA of the BMP is IBM default in the last 256 code positions」、1201 は「PUA of the BMP is generic UDCs in all code positions」（同じページ）。IBM が書いていない推論：1200 と 1201 の間の変換で私用領域は変わらず、バイトもそのままですが、それはバイト順マークのない 1200 のデータだけです。dfhp3_dcprep（5.3、296 ページ）は「CICS respects the byte order marker for inbound conversions」と書いているので、BOM のある 1200 のデータはバイトが保たれません。

未解決のもの（バイト順とは別）：

- 1201 や 1202 のデータの先頭にあるバイト順マークを CICS が尊重するのか取り除くのか。dfhp3_dcprep（5.3、296 ページ）は「CICS respects the byte order marker for inbound conversions」と「All outbound data for CCSID 1200 is UTF16-BE」だけを書き、1201 や 1202 のデータの BOM について書いたページは見つかりませんでした。
- 1200 のデータの先頭のバイト順マークを CICS が引き継ぐかどうか（2026-12-22 調査、台帳 T0147）。dfhp3_dcprep は、マークが残りのバイト順を決めるとは書きますが、マーク自身が残るかどうかは書いていません。ほかの出典が一致しないため、Cobaltite はそのようなデータを拒否します：
  - Unicode Standard 15.0、第 3 章、3.10 節（`reference/unicode/unicode-15.0-ch03.pdf`、131 ページ）、D98：「In the UTF-16 encoding scheme, an initial byte sequence corresponding to U+FEFF is interpreted as a byte order mark ... The BOM is not considered part of the content of the text.」D96：「In UTF-16BE, an initial byte sequence <FE FF> is interpreted as U+FEFF zero width no-break space.」
  - IBM の CCSID 1200 文書はエンコード方式 7200「Big Endian order」を挙げ、「endianness is determined by byte order mark (BOM)」の 720F ではありません（`es.html`）。Unicode Standard によれば、そのようなデータの先頭の FE FF はマークではなく内容です（D96）。
  - それでも CICS は 1200 について「respects the byte order marker」と書いており、マークがあるのは UTF-16 エンコード方式（D98、方式 720F）だけです。Internet Guide 5.3 の表 27 は 1200 を `utf-16`、1201 を `utf-16be` と呼びますが、変換の後に何を書くかを示すページはありません。

調べたが新しい答えがなかったもの：CICS TS 5.6「Unicode data」（gmgm001、1200、13488、17584 だけで、BOM がなければどれもビッグエンディアン）、IBM i 7.4「CCSID values defined on IBM i」（1200 と 13488 だけ）、Db2 for LUW 11.5「Supported territory codes and code pages」（読んだ部分は 1200 だけ）。比較のため CICS TS 4.x Internet Guide SC34-5445-00（`dfhtl00.pdf`）も取りましたが、UTF-16 のバイト順の表はありません。これらの資料で足りたので、z/OS Unicode Services User's Guide と CDRA SC09-2190 は必要ありませんでした。

<a id="cics-ims-implementations"></a>
## CICS と IMS：実装とトランスレーターのオプション

**2026-12-22 に調べましたが、見つかりませんでした**（台帳 T0071）。ED の EXECDLI オプション、ED の DFHEIBLK のレイアウト、BMS の文字セット指令、`SYSEIB` と `NOLENGTH` に当たる ED のオプション、TXSeries での EIB のエンコーディングを示すマニュアルはありません。結論は [precompilers.md](../execution/precompilers.md#サブシステム方言ではなく製品が決める) にあります。

- Enterprise Developer 11.0 日本語版：
  - `CICSECM` のオプション `EXECDLI` には専用のページがなく、HRCORHCPRE01 に名前があるだけです；
  - ED の DFHEIBLK コピーブックのレイアウトを示すページはありません；
  - 文字セットを決める BMS の指令はありません（HRCORHBMSD01 の一覧にありません）；
  - `SYSEIB` や `NOLENGTH` に当たる `CICSECM` のオプションはありません（HRCORHCPRE01 にありません）。
- TXSeries for Multiplatforms 8.2（c_data_cnvrsn）と 10.1（データ変換の概要；EBCDIC と ASCII の間の変換）：IBM Docs は目次しか返さず、EIB のエンコーディングやバイト順については何もありません。
- Web 検索：
  - `Enterprise Server MF_CHARSET EBCDIC CICS region CHARSET directive programs must match`：ED 2.3、3.0、7.0 に同じ文があるだけで、CICS に特有のことはありません；
  - `Enterprise Developer CICS EBCDIC program DFHAID BMS mapset compile EBCDIC`：GUID-426871B3 と CICS のデータ変換についての IBM のページが見つかりましたが、ED での DFHAID の値はありません。
- IBM IMS のマニュアル：`reference/` にはありません。PCB のバイト順はその COMP の宣言によるもので、別には引用していません。

<a id="mq-opentp1-implementations"></a>
## IBM MQ と OpenTP1：実装とデータ

**2026-12-21 と 2026-12-22 に調べましたが、見つかりませんでした**（台帳 T0072）。COBOL プログラムから MQ を呼ぶ方法や MQ の指令を述べる Micro Focus のページはなく、エンコーディングについての IBM MQ のページ q091390_ にも、Linux と AIX の Micro Focus COBOL の MQENC_NATIVE はありません。結論は [precompilers.md](../execution/precompilers.md#サブシステム方言ではなく製品が決める) にあります。

- `reference/`（全ベンダー）を OpenTP1、MQSeries、WebSphere MQ、MQGET、MQCONN で grep。見つかったのは次だけです：
  - Server Express 4.0 SP2 の `thesmc13.htm`（ESMAC のトレースについての注）；
  - Object COBOL 4.1 の `prwrit.htm`（「MQSeries Three Tier」のための SERIAL と thread_safe）；
  - ED と Visual COBOL 日本語版の目次（ES の MQ リスナー、MQ-IMS ブリッジ）。
- curl での ibm.com/docs：「IBM notice: The page you requested cannot be displayed」のページ（ボットの遮断）。ページは Web フェッチで読んだため、`reference/` には保存していません。
- microfocus.com/documentation（ED 5.0 の ES for .NET の MQI ページ GUID-18144D1A-374C-4262-B077-9A03BDEC62D0 と ACUCOBOL のページ）：403。dl.microfocus.com は 403 にリダイレクトされます。ACUCOBOL のページは Wayback Machine（id_、2024）で読みました。
- IBM MQ 9.4 の「Preparing COBOL programs in Linux」はトピックの URL では目次しか返さないため、9.2 のページ q028500_ を使いました。
- Linux と AIX の Micro Focus COBOL の MQENC_NATIVE：q091390_ にはありません。未解決です。
- CSQUCVX と crtmqcvx が COBOL を受け付けるか：文書にあるのは C だけです（検索結果から。ページは開いていません）。
- ISO/IEC 1989:2014 のサンプル：通信機能についての記述はありません（サンプルにすぎません）。
- ダウンロード：なし。`reference/hitachi/3000-3-d55-a0.pdf` は T0066 が保存し、T0106 が登録します。

<a id="ibm-mq-calls"></a>

## IBM MQ：MQI 呼び出しのページ

グラフ出力が認識する 14 の MQI 呼び出しと MQBACK、MQCMIT、MQINQ、MQSET のパラメーター、および MQOD のレイアウトを IBM MQ 9.4.x から読んだ（台帳 T0137、2026-12-22）。T0114 のための最初の調査では MQCLOSE と MQBUFMH しか見つからなかった。MQCTL、MQDLTMH、MQDLTMP、MQINQMP、MQSETMP、MQSTAT、MQSUBRQ の 7 つの呼び出しはその後に読んだ（台帳 T0149、2026-12-22）。台帳 T0588（2026-12-26）からは、グラフ出力が下の表の 25 の呼び出しすべてを認識する。

- **ibm.com/docs、2026-12-22：** ページのダウンロードには HTTP 403（"IBM notice" のページ）が返る。T0072 と同じである。そのページ自体はそこに保存していない。
- **Wayback Machine、2026-12-22：** `www.ibm.com/docs/en/ibm-mq/9.x` の索引には MQI 呼び出しのページが少ない。
  - 読んだもの："MQCLOSE - Close object"（9.1、q101740_）と "MQBUFMH - Convert buffer into message handle"（9.3、q101710_）。それぞれ COBOL での呼び出し形式と、各パラメーターの型と方向がある。アーカイブが返したままの形で `reference/ibm-mq/`（`mq-9.1-q101740_-mqclose.html`、`mq-9.3-q101710_-mqbufmh.html`）に保存した。
  - 試したトピック名ではアーカイブにない：MQBACK、MQBEGIN、MQCB、MQCMIT、MQCONN、MQCONNX、MQCRTMH、MQCTL、MQDISC、MQDLTMH、MQDLTMP。MQGET、MQINQ、MQOPEN、MQPUT、MQPUT1、MQSET、MQSTAT、MQSUB、MQSUBRQ は調べられなかった。
  - 旧 Knowledge Center の URL（`support/knowledgecenter/SSFKSJ_9.1.0/com.ibm.mq.ref.dev.doc/`）はアーカイブに 4 ページあるが、どれも呼び出しではない。
- **呼び出しの名前：** q101740_ は MQOPEN、MQSUB、MQCONN、MQCONNX、MQDISC、MQGET、MQCB の呼び出しに触れる。q101710_ は MQCRTMH、MQMHBUF、MQBEGIN に触れる。q097780_（MQMDE、9.3、T0072 で読んだ）は MQPUT、MQPUT1、MQGET に触れる。
- **WebFetch による IBM MQ 9.4.x、2026-12-22（台帳 T0137）：** 2026-12-22 のユーザーの承認により WebFetch でページを読んだ。curl には今も 403 が返り、Wayback Machine には 9.4.x の写しがない（CDX は 9.4 に "Temporarily Offline" と答え、呼び出しのページは 1 つも返さなかった）。ページ ID は "Function calls"（q101640_）と "Data types used in the MQI"（q093560_）の子リンクから取った。各ページの抜粋（呼び出し、各パラメーターの型の行、COBOL 宣言）を、ページそのものではなく、`reference/ibm-mq/mq-9.4-<page>-<name>.md` に置いた。MQGET と MQINQ の CALL 文は WebFetch が要約しか返さなかったが、パラメーターの順序と方向は明記されていた。
- **各呼び出しのパラメーター、IBM MQ 9.4.x**（各呼び出しのページの "Type: ... - input"、"output"、"input/output"。CompCode と Reason は常に最後）：

| 呼び出し | ページ | パラメーターの順序と方向 |
| --- | --- | --- |
| MQBACK | q101690_ | Hconn in; CompCode out; Reason out |
| MQBEGIN | q101700_ | Hconn in; BeginOptions (MQBO) in/out; CompCode out; Reason out |
| MQBUFMH | q101710_ | Hconn in; Hmsg in; BufMsgHOpts (MQBMHO) in; MsgDesc (MQMD) in/out; BufferLength in; Buffer in/out; DataLength out; CompCode out; Reason out |
| MQCB | q101720_ | Hconn in; Operation in; CallbackDesc (MQCBD) in; Hobj in; MsgDesc (MQMD) in; GetMsgOpts (MQGMO) in; CompCode out; Reason out |
| MQCLOSE | q101740_ | Hconn in; Hobj in/out; Options in; CompCode out; Reason out |
| MQCMIT | q101750_ | Hconn in; CompCode out; Reason out |
| MQCONN | q101760_ | QMgrName (PIC X(48)) in; Hconn out; CompCode out; Reason out |
| MQCONNX | q101770_ | QMgrName (PIC X(48)) in; ConnectOpts (MQCNO) in/out; Hconn out; CompCode out; Reason out |
| MQCRTMH | q101780_ | Hconn in; CrtMsgHOpts (MQCMHO) in; Hmsg out; CompCode out; Reason out |
| MQCTL | q101790_ | Hconn in; Operation in; ControlOpts (MQCTLO) in; CompCode out; Reason out |
| MQDISC | q101800_ | Hconn in/out; CompCode out; Reason out |
| MQDLTMH | q101810_ | Hconn in; Hmsg in/out; DltMsgHOpts (MQDMHO) in; CompCode out; Reason out |
| MQDLTMP | q101820_ | Hconn in; Hmsg in; DltPropOpts (MQDMPO) in; Name (MQCHARV) in; CompCode out; Reason out |
| MQGET | q101830_ | Hconn in; Hobj in; MsgDesc (MQMD) in/out; GetMsgOpts (MQGMO) in/out; BufferLength in; Buffer out; DataLength out; CompCode out; Reason out |
| MQINQ | q101840_ | Hconn in; Hobj in; SelectorCount in; Selectors in; IntAttrCount in; IntAttrs out; CharAttrLength in; CharAttrs out; CompCode out; Reason out |
| MQINQMP | q101850_ | Hconn in; Hmsg in; InqPropOpts (MQIMPO) in/out; Name (MQCHARV) in/out; PropDesc (MQPD) out; Type in/out; ValueLength in; Value out; DataLength out; CompCode out; Reason out |
| MQMHBUF | q101860_ | Hconn in; Hmsg in; MsgHBufOpts (MQMHBO) in; Name (MQCHARV) in; MsgDesc (MQMD) in/out; BufferLength in; Buffer out; DataLength out; CompCode out; Reason out |
| MQOPEN | q101870_ | Hconn in; ObjDesc (MQOD) in/out; Options in; Hobj out; CompCode out; Reason out |
| MQPUT | q101880_ | Hconn in; Hobj in; MsgDesc (MQMD) in/out; PutMsgOpts (MQPMO) in/out; BufferLength in; Buffer in; CompCode out; Reason out |
| MQPUT1 | q101890_ | Hconn in; ObjDesc (MQOD) in/out; MsgDesc (MQMD) in/out; PutMsgOpts (MQPMO) in/out; BufferLength in; Buffer in; CompCode out; Reason out |
| MQSET | q101900_ | Hconn in; Hobj in; SelectorCount in; Selectors in; IntAttrCount in; IntAttrs in; CharAttrLength in; CharAttrs in; CompCode out; Reason out |
| MQSETMP | q101910_ | Hconn in; Hmsg in; SetPropOpts (MQSMPO) in; Name (MQCHARV) in; PropDesc (MQPD) in/out; Type in; ValueLength in; Value in; CompCode out; Reason out |
| MQSTAT | q101920_ | Hconn in; Type in; Stat (MQSTS) in/out; CompCode out; Reason out |
| MQSUB | q101930_ | Hconn in; SubDesc (MQSD) in/out; Hobj in/out; Hsub out; CompCode out; Reason out |
| MQSUBRQ | q101940_ | Hconn in; Hsub in; Action in; SubRqOpts (MQSRO) in/out; CompCode out; Reason out |

- **MQOD、IBM MQ 9.4.x q098100_（COBOL 宣言）と q098105_（フィールドの詳細）：** StrucId PIC X(4)、Version と ObjectType PIC S9(9) BINARY、続いて MQOD-OBJECTNAME PIC X(48)、ObjectQMgrName X(48)、DynamicQName X(48)、AlternateUserId X(12)。その後に RecsPresent、KnownDestCount、UnknownDestCount、InvalidDestCount、ObjectRecOffset、ResponseRecOffset PIC S9(9) BINARY、ObjectRecPtr と ResponseRecPtr POINTER、AlternateSecurityId X(40)、ResolvedQName X(48)、ResolvedQMgrName X(48)、3 つの MQCHARV のグループ（ObjectString、SelectionString、ResObjectString）と ResolvedType PIC S9(9) BINARY が続く。これらのフィールドの構造のバージョンは下に記す。
  - ObjectName："This is the local name of the object as defined on the queue manager identified by ObjectQMgrName"。"an input/output field for the MQOPEN call when ObjectName is the name of a model queue"、"an input-only field in all other cases"。長さは MQ_Q_NAME_LENGTH。
  - ページにはバイトオフセットの記載がない。宣言から求めると、ObjectName は 12-59 バイト目（オフセット 12、長さ 48）、バージョン 1 のフィールドは 168 で終わり、ObjectRecPtr 以降のオフセットは POINTER の大きさによる（下を参照）。
- **残り 7 つの呼び出し、IBM MQ 9.4.x（台帳 T0149、2026-12-22）：** 呼び出しのページにある COBOL 宣言。
  - ハンドルと件数は PIC S9(9) BINARY、Hmsg は PIC S9(18) BINARY（MQDLTMP、MQINQMP、MQSETMP。MQDLTMH のページには HMSG の宣言がない）、Value は PIC X(n)。
  - オプション構造体は COPY で取り込む：CMQCTLOV（MQCTL）、CMQDMHOL（MQDLTMH、初期値のない L ファイル）、CMQDMPOV、CMQCHRVV（Name）、CMQIMPOV、CMQPDV、CMQSMPOV、CMQSTSV、CMQSROV。
  - MQSUBRQ：有効な Action は MQSR_ACTION_PUBLICATION だけ。MQSTAT：再接続の状態タイプはクライアント接続でのみ有効。MQSETMP：IBM COBOL for z/OS では MQTYPE_FLOAT32 と MQTYPE_FLOAT64 をサポートしない。MQCTL：z/OS の CICS と非スレッドのライブラリーでは MQOP_START をサポートしない。
- **MQCB_FUNCTION（q101730_）、台帳 T0588、2026-12-26：** 本全体の `reference/ibm-mq/mq94.refdev.pdf`（IBM MQ 9.4 Developing Applications Reference の 622-623 ページ）で読んだ：「No entry point called MQCB_FUNCTION is provided by the queue manager」。この定義は MQCBD が指定するコールバックに渡すパラメーターを述べるだけである：Hconn（MQHCONN）input、MsgDesc（MQMD）input、GetMsgOpts（MQGMO）input、Buffer input、Context（MQCBC）input/output。ページに COBOL での呼び出し形式はない。したがってグラフのエクスポートでは MQI の呼び出しではなく、モード "ibm-mq" は引き続き MQCB を拒否する。
- **MQOD とオプション構造体の POINTER の大きさ、台帳 T0602、2026-12-26：** `reference/ibm-mq/mq94.refdev.pdf` で読んだ。一つの大きさを示すページはなく、プラットフォームによる。
  - MQOD_CURRENT_LENGTH：「(value differs by platform or version)」（p. 100）。
  - MQPTR：「A pointer must be aligned on its natural boundary; this is a 16-byte boundary on IBM i, and an 8-byte boundary on other platforms」（p. 182）。
  - 「Coding standards on 64-bit platforms」：ポインタは 32 ビットの AIX と Linux のアプリケーションで 4 バイト、64 ビットで 8 バイト（p. 972）。
  - 「Rules for mapping the MQI structures consistently」（p. 199）と MQCHARV の宣言の注（p. 238）：COBOL にポインタがない環境ではポインタのフィールドを「of the appropriate length」のバイト列として宣言するが、その長さはページにない。
  - 結論：コピー集がフィールドを POINTER と宣言するので、グラフ出力ではプログラムの記憶域規則の POINTER と同じ長さとする（IBM は 4、Micro Focus は 4、P64 で 8）。規則が大きさを示さないときは、POINTER を含む集団項目に長さがないので、そのフィールドは区別せず、実引数全体だけとする。POINTER の代わりに長さの違うバイト列があるときは、最初のポインタ以降のフィールドを区別しない。
- **MQOD のバージョン（q098100_ p. 438、q098105_ pp. 442-452）：** フィールドの表は AlternateUserId の後に「The remaining fields are ignored if Version is less than MQOD_VERSION_2」、ResponseRecPtr の後に「... MQOD_VERSION_3」、ResolvedQMgrName の後に「... MQOD_VERSION_4」と書く。KnownDestCount、UnknownDestCount、InvalidDestCount のフィールドの説明は代わりに「ignored if Version is less than MQOD_VERSION_1」と書く。ここでは表に従う。バージョン 1 の MQOD は 168 バイトで、これらのフィールドはその後にあるため。
  - フィールドの説明による方向：ObjectRecPtr、ResponseRecPtr、AlternateSecurityId は input、ResolvedQName、ResolvedQMgrName は output、ObjectString は input。
  - 文面から推定した方向（ページは input とも output とも呼ばない）：SelectionString は input（「If SelectionString is provided in these cases, the call fails」、p. 451）。ResObjectString は output（「If this field is omitted (that is ResObjectString.VSBufSize is zero) then the ResObjectString will not be returned, but the length will be returned in ResObjectString.VSLength」、pp. 451-452）。ResolvedType は output（「The type of the resolved (base) object being opened」、p. 452）。
- **7 つの呼び出しのオプション構造体（台帳 T0602、2026-12-26）：** `mq94.refdev.pdf` で読んだ。ページ ID は q093560_ の子ページの一覧による。フィールドの説明の子ページは開けず ID を得られなかった：`www.ibm.com/docs` はブラウザに HTTP 403 を返し、Wayback Machine は一時停止中だった。各構造体の COBOL の宣言とフィールドの説明は本にある。
  - MQCTLO（q095800_、pp. 291-294）：StrucId X(4)、Version、Options、Reserved S9(9) BINARY、ConnectionArea POINTER。StrucId、Version、Options は input。Reserved は「a reserved field. The value must be zero」（方向がなく、辺もない）。ConnectionArea は「an input and output field to the callback function」。概要は MQCTLO を「an input and output parameter on the MQCTL call」とするが、MQCTL のページ（q101790_）は input とする。
  - MQDMHO（q096320_、pp. 310-312）と MQDMPO（q096430_、pp. 312-315）：StrucId X(4)、Version、Options S9(9) BINARY、すべて「always an input field」。
  - MQIMPO（q097210_、pp. 367-376）：StrucId X(4)、続いて Version、Options、RequestedEncoding、RequestedCCSID、ReturnedEncoding、ReturnedCCSID S9(9) BINARY。StrucId、Version、Options は input、ReturnedEncoding と ReturnedCCSID は「On output」、RequestedEncoding と RequestedCCSID（p. 375）は方向を書かないが、Options の説明に「set to the input value of RequestedCCSID and RequestedEncoding」（p. 371）とあるので input。COBOL の宣言（p. 368）は MQIMPO-RESERVED1 に PICTURE がなく、MQIMPO-RETURNEDNAME は VSPTR、VSOFFSET、VSCCSID だけで、MQIMPO-TYPESTRING を PIC S9(9) BINARY とする（TypeString は MQCHAR8）。Reserved1 以降の位置はこれからは求められない。
  - MQSMPO（q100270_、pp. 555-559）：StrucId X(4)、Version、Options、ValueEncoding、ValueCCSID S9(9) BINARY、すべて「always an input field」。
  - MQSRO（q100400_、pp. 559-561）：StrucId X(4)、Version、Options、NumPubs S9(9) BINARY。StrucId、Version は input、NumPubs は「an output field」、Options は方向を書かないが、「One of the following options must be specified」（p. 561）から input と推定した。
  - MQSTS（q100520_、pp. 562-571）：StrucId X(4)、Version、CompCode、Reason、PutSuccessCount、PutWarningCount、PutFailureCount、ObjectType S9(9) BINARY、ObjectName、ObjectQMgrName、ResolvedObjectName、ResolvedQMgrName X(48)、続いて ObjectString と SubName（MQCHARV）、OpenOptions、SubOptions S9(9) BINARY で「ignored if Version is less than MQSTS_VERSION_2」。StrucId と Version は input、ほかはすべて output。
  - MQCHARV（q094690_、pp. 237-241）：VSPTR POINTER、VSOFFSET、VSBUFSIZE、VSLENGTH、VSCCSID S9(9) BINARY（p. 238）。output のフィールドとしては（p. 240）：VSBufSize は「must be initialised with the length of the buffer provided」、VSPtr か VSOffset は「specify the variable length string」なので、この 3 つは読まれる。VSLength は返される（p. 451）。VSCCSID は「the character set identifier of the variable length string」で、ResObjectString と MQSTS で呼び出しがこれを読むのか返すのかはページにないので、グラフ出力では両方とする。
- **読んでいないもの：** グラフ出力の構造体としての MQPD（q098510_）と MQCHARV の Name パラメータ。構造体 MQMD、MQPMO、MQGMO、MQCNO、MQCSP、MQSD は [IBM MQ：構造体と Encoding フィールド](#ibm-mq-structures) を参照。

<a id="ibm-mq-structures"></a>

## IBM MQ：構造体と Encoding フィールド

IBM MQ 9.4.x のページで MQMD、MQPMO、MQGMO の COBOL レイアウトは完全である。MQCNO はバージョン 5 まで、MQCSP は Reserved2 までしか完全でなく、MQSD には使える COBOL 宣言がない。MQENC_NATIVE は Windows の Micro Focus COBOL に専用の値 17（2 進整数は NORMAL、最上位バイトが先）を持ち、Windows そのものは 546（REVERSED）である。Linux の Micro Focus COBOL の値を示すページはない。

- **読み方（台帳 T0149、2026-12-22）：** `https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/<page>.html` を WebFetch で読んだ。ページ ID は "Data types used in the MQI"（q093560_）の子リンクから。curl は依然 403。抜粋は `reference/ibm-mq/mq-9.4-<page>-<name>.md`。
- **オフセットは導出したもので、記載ではない：** バイトオフセットや構造体の長さを示すページはない。下のオフセットは宣言順に COBOL 項目の大きさを足したもの：X(n) は n バイト、S9(9) BINARY は 4、S9(18) BINARY は 8、POINTER は p（4 または 8）。宣言に SYNCHRONIZED がないので遊びバイトは入れない。q023750_ は "Align your IBM MQ structures on word boundaries before passing them to the MQI calls." と求めるだけである。
- **初期値：** 各構造体ページの表から。"¬" は空白 1 文字、"Null string or blanks" は C 以外では空白。接尾辞 V の COPY ファイルは初期値を持ち、L は持たない（q023730_）。MQMD（q097390_）、MQPMO（q098650_）、MQCNO（q095410_）、MQCSP（q095610_）のページは、COPY ファイルは現行バージョンを含むが Version はバージョン 1 に設定されていると述べる。MQGMO と MQSD のページにはこの記述がない。

| 構造体 | ページ | 現行バージョン | COPY ファイルの Version | 各バージョンで追加されるフィールド | 各バージョンの終わり（導出） |
| --- | --- | --- | --- | --- | --- |
| MQMD | q097390_ | 2 | 1 | 1: StrucId～ApplOriginData（24 フィールド）; 2: GroupId, MsgSeqNumber, Offset, MsgFlags, OriginalLength | 1: 324; 2: 364 |
| MQPMO | q098650_ | 3 | 1 | 1: StrucId～ResolvedQMgrName; 2: RecsPresent～ResponseRecPtr; 3: OriginalMsgHandle, NewMsgHandle, Action, PubLevel | 1: 128; 2: 144+2p; 3: 168+2p |
| MQGMO | q096710_, q096715_ | 4 | 1 | 1: StrucId～ResolvedQName; 2: MatchOptions, GroupStatus, SegmentStatus, Segmentation, Reserved1; 3: MsgToken, ReturnedLength; 4: Reserved2, MsgHandle | 1: 72; 2: 80; 3: 100; 4: 112 |
| MQCNO | q095410_ | 8 | 1 | 1: StrucId, Version, Options; 2: ClientConnOffset, ClientConnPtr; 3: ConnTag; 4: SSLConfigPtr, SSLConfigOffset; 5: ConnectionId, SecurityParmsOffset, SecurityParmsPtr; 6: Reserved, CCDTUrlLength, CCDTUrlPtr, CCDTUrlOffset; 7: ApplName, Reserved2; 8: BalanceParmsOffset, BalanceParmsPtr | 1: 12; 2: 16+p; 3: 144+p; 4: 148+2p; 5: 176+3p; 6～8：なし |
| MQCSP | q095610_, q095615_ | 3 | 1（q095615_ では 3） | 1: StrucId～CSPPasswordLength; 2: Reserved3, InitialKeyPtr, InitialKeyOffset, InitialKeyLength; 3: Reserved4, TokenPtr, TokenOffset, TokenLength | なし。Reserved2 は 24+p から |
| MQSD | q100010_ | 1 | 1 | バージョン 1 のみ | なし |

| MQMD フィールド | PIC | オフセット | 初期値 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQMD_STRUC_ID |
| Version | S9(9) BINARY | 4 | MQMD_VERSION_1 (1) |
| Report | S9(9) BINARY | 8 | MQRO_NONE (0) |
| MsgType | S9(9) BINARY | 12 | MQMT_DATAGRAM (8) |
| Expiry | S9(9) BINARY | 16 | MQEI_UNLIMITED (-1) |
| Feedback | S9(9) BINARY | 20 | MQFB_NONE (0) |
| Encoding | S9(9) BINARY | 24 | MQENC_NATIVE（"Depends on environment"） |
| CodedCharSetId | S9(9) BINARY | 28 | MQCCSI_Q_MGR (0) |
| Format | X(8) | 32 | MQFMT_NONE（空白） |
| Priority | S9(9) BINARY | 40 | MQPRI_PRIORITY_AS_Q_DEF (-1) |
| Persistence | S9(9) BINARY | 44 | MQPER_PERSISTENCE_AS_Q_DEF (2) |
| MsgId | X(24) | 48 | MQMI_NONE（ヌル） |
| CorrelId | X(24) | 72 | MQCI_NONE（ヌル） |
| BackoutCount | S9(9) BINARY | 96 | 0 |
| ReplyToQ | X(48) | 100 | 空白 |
| ReplyToQMgr | X(48) | 148 | 空白 |
| UserIdentifier | X(12) | 196 | 空白 |
| AccountingToken | X(32) | 208 | MQACT_NONE（ヌル） |
| ApplIdentityData | X(32) | 240 | 空白 |
| PutApplType | S9(9) BINARY | 272 | MQAT_NO_CONTEXT (0) |
| PutApplName | X(28) | 276 | 空白 |
| PutDate | X(8) | 304 | 空白 |
| PutTime | X(8) | 312 | 空白 |
| ApplOriginData | X(4) | 320 | 空白 |
| GroupId | X(24) | 324 | MQGI_NONE（ヌル） |
| MsgSeqNumber | S9(9) BINARY | 348 | 1 |
| Offset | S9(9) BINARY | 352 | 0 |
| MsgFlags | S9(9) BINARY | 356 | MQMF_NONE (0) |
| OriginalLength | S9(9) BINARY | 360 | MQOL_UNDEFINED (-1) |

| MQPMO フィールド | PIC | オフセット | 初期値 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQPMO_STRUC_ID ('PMO¬') |
| Version | S9(9) BINARY | 4 | MQPMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQPMO_NONE (0) |
| Timeout | S9(9) BINARY | 12 | -1 |
| Context | S9(9) BINARY | 16 | 0 |
| KnownDestCount | S9(9) BINARY | 20 | 0 |
| UnknownDestCount | S9(9) BINARY | 24 | 0 |
| InvalidDestCount | S9(9) BINARY | 28 | 0 |
| ResolvedQName | X(48) | 32 | 空白 |
| ResolvedQMgrName | X(48) | 80 | 空白 |
| RecsPresent | S9(9) BINARY | 128 | 0 |
| PutMsgRecFields | S9(9) BINARY | 132 | MQPMRF_NONE (0) |
| PutMsgRecOffset | S9(9) BINARY | 136 | 0 |
| ResponseRecOffset | S9(9) BINARY | 140 | 0 |
| PutMsgRecPtr | POINTER | 144 | ヌルポインター |
| ResponseRecPtr | POINTER | 144+p | ヌルポインター |
| OriginalMsgHandle | S9(18) BINARY | 144+2p | MQHM_NONE (0) |
| NewMsgHandle | S9(18) BINARY | 152+2p | MQHM_NONE (0) |
| Action | S9(9) BINARY | 160+2p | MQACTP_NEW (0) |
| PubLevel | S9(9) BINARY | 164+2p | 9 |

| MQGMO フィールド | PIC | オフセット | 初期値 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQGMO_STRUC_ID ('GMO¬') |
| Version | S9(9) BINARY | 4 | MQGMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQGMO_NO_WAIT (0) |
| WaitInterval | S9(9) BINARY | 12 | 0 |
| Signal1 | S9(9) BINARY; z/OS では POINTER | 16 | 0; z/OS ではヌルポインター |
| Signal2 | S9(9) BINARY | 20 | 0 |
| ResolvedQName | X(48) | 24 | 空白 |
| MatchOptions | S9(9) BINARY | 72 | MQMO_MATCH_MSG_ID + MQMO_MATCH_CORREL_ID (3) |
| GroupStatus | X | 76 | MQGS_NOT_IN_GROUP ('¬') |
| SegmentStatus | X | 77 | MQSS_NOT_A_SEGMENT ('¬') |
| Segmentation | X | 78 | MQSEG_INHIBITED ('¬') |
| Reserved1 | X | 79 | '¬' |
| MsgToken | X(16) | 80 | MQMTOK_NONE（ヌル） |
| ReturnedLength | S9(9) BINARY | 96 | MQRL_UNDEFINED (-1) |
| Reserved2 | S9(9) BINARY | 100 | '¬'（ページのとおり） |
| MsgHandle | S9(18) BINARY | 104 | MQHM_NONE (0) |

- **ページ上の欠陥と矛盾**（影響する箇所ではレイアウトを導出しない）：
  - MQCNO q095410_：バージョン 6 から 8 のフィールドの COBOL 行（MQCNO-CCDTURLLENGTH から MQCNO-BALANCEPARMSPTR）は名前だけで PIC がない。C と PL/I の宣言は MQLONG/fixed bin(31)、pointer、MQBYTE4、MQCHAR28 を示すが、順序は CCDTUrlLength、CCDTUrlOffset、CCDTUrlPtr で、COBOL は CCDTURLLENGTH、CCDTURLPTR、CCDTURLOFFSET の順に並べる。
  - MQCSP q095610_：2 つの COBOL ブロックとも "15 MQCSP-RESERVED2         PIC X(4)." だが、C 宣言とフィールドの詳細 q095615_ は Reserved2 を MQBYTE8 とする（"A reserved field, required for pointer alignment on IBM i."）。表では Version の初期値は MQCSP_VERSION_1 だが、q095615_ は "The initial value of this field is MQCSP_VERSION_3." と書く。表では Reserved1 の初期値は "Null string or blanks" だが、q095615_ は "The initial value of this field is all null." と書く。
  - MQSD q100010_：COBOL 宣言は "20  MQSD-OBJECTSTRING-VSPTR" から始まり（レベル 10 の MQSD も StrucId から SubExpiry もない）、"20  MQSD-SELECTIONSTRING-SUBLEVEL" と "20  MQSD-SELECTIONSTRING-RESOBJSTRING"（どちらも PIC S9(9) BINARY）で終わる。C は SubLevel を MQLONG、ResObjectString を MQCHARV と宣言する。9.3 のページも同じ文面。C の順序は StrucId、Version、Options、ObjectName（48）、AlternateUserId（12）、AlternateSecurityId（40）、SubExpiry、ObjectString、SubName、SubUserData（MQCHARV）、SubCorrelId（24）、PubPriority、PubAccountingToken（32）、PubApplIdentityData（32）、SelectionString、SubLevel、ResObjectString。
  - MQGMO q096710_：Reserved2 は PIC S9(9) BINARY なのに初期値は '¬' とされる。Signal1 は z/OS では POINTER なので、z/OS ではその後のオフセットが p による。
  - MQGMO のバージョン：フィールドの詳細 q096715_ は、MatchOptions から Reserved1 は "ignored if Version is less than MQGMO_VERSION_2"、ReturnedLength は 3 未満、Reserved2 と MsgHandle は 4 未満で無視されるとし、MsgToken には "an MQGMO of version 3 or later must be supplied to the call." とある。
- **Encoding（MQMD q097395_）：** "This specifies the numeric encoding of numeric data in the message"。MQMD 自体の表現ではない。
  - MQENC_NATIVE："The encoding is the default for the programming language and machine on which the application is running." "Applications that put messages usually specify MQENC_NATIVE." "Applications that retrieve messages must compare this field against the value MQENC_NATIVE"。
  - MQPUT と MQPUT1 では入力、MQGET では出力、MQGMO_CONVERT 付きの MQGET では入出力。q097390_："Data in MQMD must be in the character set and encoding of the local queue manager"。
  - このフィールドは 32 ビット整数で、サブフィールドに分かれる：整数はビット 28-31（MQENC_INTEGER_MASK 15）、10 進は 24-27（240）、浮動小数点は 20-23（3840）、予約は 0-19（q103950_、q091390_）。値は種類ごとに 1 つずつ定数を足して作る（q103990_）。
  - MQENC_INTEGER_NORMAL（1）："The least significant byte in the number has the highest address of any of the bytes in the number; the most significant byte has the lowest address"。MQENC_INTEGER_REVERSED（2）：同じで "with the bytes arranged in reverse order"（q103960_）。整数の大きさには触れていない。
  - 10 進 NORMAL 16、REVERSED 32。浮動小数点 IEEE_NORMAL 256、IEEE_REVERSED 512、S390 768、TNS 1024（q091390_）。マシン・アーキテクチャー（q104010_）：IBM i、PowerPC、System/390 は normal、Intel x86 は reversed。
- **プラットフォームごとの MQENC_NATIVE（q091390_、"Table 1. Values of constants by platform"。各部分への分解は q103990_ による）：**

| MQENC_NATIVE、プラットフォーム名は q091390_ のとおり | 10 進 | 16 進 | 整数部 | 10 進部 | 浮動小数点部 |
| --- | --- | --- | --- | --- | --- |
| IBM i | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Linux on SPARC | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux on x86 | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| AIX and Linux | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Windows | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Micro Focus COBOL on Windows | 17 | X'00000011' | NORMAL | NORMAL | UNDEFINED |
| z/OS | 785 | X'00000311' | NORMAL | NORMAL | S390 |

- **Micro Focus COBOL と 2 進項目：**
  - 17 = MQENC_INTEGER_NORMAL + MQENC_DECIMAL_NORMAL：Windows の Micro Focus COBOL では、メッセージデータ中の 2 進整数は最上位バイトが先で、Windows の 546 とは異なる。
  - Linux には Micro Focus の行がない。"Preparing COBOL programs in Linux"（q028500_、develop）は Micro Focus を `cob64 -xvP amqsput.cbl -L... -lmqmcb` でコンパイルし、バイト順のオプションはない。IBM COBOL は `-q"BINARY(BE)" -q"FLOAT(BE)" -q"UTF16(BE)"` を使うが、説明の文はない。Windows のページ（q028680_）は `cobol amq0put0 LITLINK`、CICS では `/LITLINK /NOTRUNC` を使う。
  - COBOL プログラムから渡す MQMD、MQPMO、MQGMO などの構造体の 2 進フィールドを MQI がどのバイト順で期待するかを述べるページはない。
- **探したが見つからなかったもの：** Linux または AIX の Micro Focus COBOL の MQENC_NATIVE の値（q091390_、q028500_、q023730_、q023750_、q097395_）。COBOL の BINARY、COMP-5、バイト順についての文（q023750_、q023730_、q028680_、q028500_）。完全な MQSD の COBOL 宣言（9.4.x と 9.3 の q100010_）。読んでいないもの：MQSD（q100015_）と MQPMO（q098655_）のフィールドの詳細。
- **構造体の整数フィールドのバイト順（台帳 T0150、2026-12-23）：** MQI が COBOL プログラムからどのバイト順で受け取るかを述べるページはない。モード "ibm-mq" は各フィールドを、プログラムがそこで宣言した項目のとおりに読み（BINARY は上位バイトが先、COMP-5 はマシンの順序、方言の規則による）、各ページの C 宣言にあるマシンの MQLONG として C クライアントに渡す。こうして MQI はプログラムが持つ値を受け取る。そこに同じ大きさの二進項目が宣言されていないフィールドは拒否する（[communication.md](../execution/communication.md#ibm-mq-the-mode-ibm-mq)）。

<a id="ibm-mq-client-ccsid"></a>
## IBM MQ：C クライアントの CCSID

C クライアントが MQCCSI_Q_MGR（0）に対してどの CCSID を付けるかを述べるページは見つからなかった。そのためモード "ibm-mq" は、この値の MQPUT と MQPUT1、および MQGMO_CONVERT 付きの MQGET を拒否する（[communication.md](../execution/communication.md#ibm-mq-the-mode-ibm-mq)）。

- `reference/ibm-mq`：MQMD の抜粋（q097390_）は初期値 MQCCSI_Q_MGR（0）だけを示す。CodedCharSetId のフィールドの詳細（q097395_）は抜粋していない。
- `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=variables-mqccsid`、2026-12-23：curl には HTTP 403。www.ibm.com/docs のすべてのページと同じ。
- Wayback Machine の availability API（この URL）、2026-12-23：スナップショットなし。

<a id="ibm-mq-mock-pages"></a>
## IBM MQ: モード "mock" の根拠となるページ

IBM MQ 9.4 の 3 冊のマニュアルを PDF 全体として `reference/ibm-mq` に置いた（台帳 T0345、2026-12-24）。「未確定」に挙げた点を除き、mock がまねるべき 12 の呼び出しでキュー・マネージャーが何をするかは、これで決まる。

- **読み方：** `public.dhe.ibm.com/software/integration/wmq/docs/V9.4/PDFs/` は curl に HTTP 200 を返し、マニュアルの一覧を出す。`mq94.refdev.pdf`、`mq94.develop.pdf`、`mq94.reference.pdf` をダウンロードした（Last-Modified 2026-11-11）。`www.ibm.com/docs` は curl に今も 403 を返す。トピック・ページ（q097395_、q096715_、q098655_、q101830_、q101870_、q101880_、q101890_、q101840_、q101900_、q101740_、q101760_、q101800_、q101750_、q101690_、q101700_、q102970_、q103130_ から q103300_、q026790_、q026800_、q026860_、q026865_、q026870_、q103830_）は WebFetch で読み、トピック ID を調べ、PDF と同じ文であることを確かめた。
- **条件：** マニュアルには IBM の著作権表示があり、本文の再配布は許されていない（許されるのはサンプル・プログラムだけ、refdev p. 2158）。ここの他のマニュアルと同じく、ファイルは Git に入れず、リポジトリには README の行と SHA256SUMS の行だけを置く。
- **トピック ID とページ、`mq94.refdev.pdf`：** 定数 MQGMO_* p. 65、MQOO_* p. 101、MQPMO_* p. 106、MQCC_* p. 31、MQCO_* p. 50、MQMO_* p. 98、MQRC_* p. 120、MQIA_* p. 68、MQCA_* p. 19。MQGMO（q096710_/q096715_）pp. 320-356、MQMD（q097390_/q097395_）pp. 376-421、MQPMO（q098650_/q098655_）pp. 459-469、MQBACK（q101690_）p. 603、MQBEGIN（q101700_）p. 606、MQCLOSE（q101740_）p. 624、MQCMIT（q101750_）p. 631、MQCONN（q101760_）p. 635、MQDISC（q101800_）p. 658、MQGET（q101830_）p. 666、MQINQ（q101840_）p. 678、MQOPEN（q101870_）p. 704、MQPUT（q101880_）p. 721、MQPUT1（q101890_）p. 734、MQSET（q101900_）p. 744。キュー・マネージャーの属性（q101960_）p. 768、MaxPriority と MaxUncommittedMsgs p. 794-795。キューの属性（q102970_）p. 808、CurrentQDepth（q103130_）p. 817、MaxQDepth（q103290_）と MsgDeliverySequence（q103300_）p. 827。戻りコード p. 846、MQI オプションの検査規則（q103830_）pp. 847-849。
- **`mq94.develop.pdf`：** "Committing and backing out units of work"（q026790_）p. 919：作業単位の中で取り出したメッセージは "remains on the queue until the program commits"。したがってバックアウト後も元の位置にある。
- **`mq94.reference.pdf`：** API 理由コードは p. 1135 から。2008（p. 1140）と 2022（p. 1147）は、MQINQ が入るだけの属性を埋めると言う。2093-2096（p. 1178）は、各コンテキスト・オプションに必要なオープン・オプションを示す。

**どのページでも決まらない点（2026-12-24 に 3 冊の PDF とトピック・ページで検索）：**

- 進行中の作業単位がないときの MQCMIT と MQBACK：q101750_ も q101690_ も何を返すかを言わない。理由コード 2012（reference p. 1142）も言わない。
- 生成される MsgId と CorrelId の、"AMQ" とキュー・マネージャー名より後のバイト："a product-specific implementation of a unique string" で "a value derived from the system clock" を含む（refdev pp. 409-411）。決まっているのは一意であることだけ。
- 複数のエラーが同時に当てはまるときの検査の順序："the particular error reported depends on the implementation"（refdev p. 846）。
- MQBEGIN は環境による：MQI クライアントでは 2012、外部リソース・マネージャーがなければ 2121（警告）（q101700_、reference p. 1142）。
- キュー・マネージャーが環境から取るコンテキスト・フィールド（UserIdentifier、AccountingToken、PutApplType、PutApplName、refdev pp. 413-419）：ページはプラットフォームごとの出所を示すが、mock が知りうる値ではない。

<a id="ibm-mq-developers-licence"></a>
## IBM MQ：IBM MQ Advanced for Developers のライセンス

2026-12-22 に [communication.md](../execution/communication.md#ibm-mq-against-a-real-queue-manager) のために確認（台帳 T0116、T0130 で検索を拡大）：無償の開発者版を、自動テストのために EC2 のビルドマシン上のコンテナで動かしてよいか。そのクライアントをそこで使ってよいか。

はっきりしません。計画で使うものはすべて一つのライセンス L-HYGL-6STWD6 で賄えますが、それがビルドマシンでの自動テストを認めるかは決まっていません。ライセンスは、複数の開発者が使うサーバーでの社内の開発と単体テストを認めており、IBM のクラウドのポリシーは EC2 を挙げています。再配布、第三者向けのホスティング、リバースエンジニアリングは禁止です。固定した 9.4.5.1 は使用状況データを集めず、ライセンス管理ツールも要りません。はっきりしないのは、自動テストが「unit testing」に当たるかです。見つかった唯一の IBM 社員の回答は、手がかりであって証拠ではありませんが、単体テストを超えるテストのパイプラインにはライセンスが要るとしています。

計画で使うものとそのライセンス：

| 対象 | バージョン | ライセンス |
| --- | --- | --- |
| イメージ `icr.io/ibm-messaging/mq` | 9.4.5.1-r1 | L-HYGL-6STWD6、IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 |
| C の再配布可能クライアント | 9.4.5.1 | L-HYGL-6STWD6（その `Developer` の組） |
| イメージからコピーした `com.ibm.mq.allclient.jar` | 9.4.5.1 | L-HYGL-6STWD6（イメージには `Developer` の組しかない） |
| （使わない）Maven Central の `com.ibm.mq.allclient` | 9.4.5.1 | L-ASCR-N5A7RX：IBM MQ 9.4 - 02/2025。本番の使用には IPLA、評価やテストには評価ライセンス i125-5543-06（90 日）と IPLA |
| （使わない）C クライアント、allclient | 10.0.1.0 | L-GWLM-M6WVZU（開発者版、10.0）、L-MKDD-7KHY2Q（有償、10.0） |

### 開発者ライセンス

L-HYGL-6STWD6 は共用サーバーでの社内の開発と単体テストを認めます。使用状況データの条項はなく、それは 10.0 のライセンスにだけあります。

- License Information は International License Agreement for Non-Warranted Programs Z125-3301-14（i125-5589-06）の下にあり、`https://www14.software.ibm.com/cgi-bin/weblap/lap.pl?la_formnum=Z125-3301-14&li_formnum=<ライセンス>` で読みました。写しは `reference/ibm/mq-licences/` にあります。
  - L-HYGL-6STWD6、「IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 (5724-H72)」、固定したイメージのライセンス（ibm-messaging/mq-container の README、ブランチ 9.4.5）。2026-12-22 に取得したページの SHA-256 は b6f637a144a75a60bcef38c7bd80bd5f451afcae53cccd1c72395b3768763014。
  - L-GWLM-M6WVZU、「IBM MQ Advanced for Developers (Non-Warranted) 10.0 (5724-H72)」（mq-container の README、ブランチ master。SHA-256 36f1c8a161aad8c231744f41181999eba2e855ee7aec9653ae1210f8144a8a1c）。
- 両者の「Developer Limitation」は同じです：「Licensee can only use the Program as part of Licensee's internal development and unit testing on a developer machine. A developer machine is a physical or virtual desktop environment, running a primary operating system and the Program, both of which are accessible and used by no more than one specified developer.」
- 両者とも追加します：「DEVELOPER LIMITATION Notwithstanding any contrary terms in the Agreement, the Program may be installed for use on servers that allow the participation of multiple developers.」L-HYGL-6STWD6 にはさらに「the Program may be installed on multiple machines to run Native High Availability queue managers as part of Licensee's internal development and unit testing.」
- 両者とも「IBM MQ Client 9.4」（10.0 では「IBM MQ Client 10.0」）を「Components Not Used for Establishing Required Entitlements」に挙げます。
- どちらにも計量単位（PVU、VPC、Virtual Server の節）がありません。何も数えません。
- 「Deployment and Usage Data」は L-GWLM-M6WVZU（10.0）にだけあります：プログラムは指標を IBM に送ることがあり、その中に「cloud provider, location, enterprise IP address」があります。「The Deployment and Usage Data feature is enabled by default」、止め方は http://ibm.biz/mq-usage-metrics にあります。L-HYGL-6STWD6 にこの節はありません（weblap のページと 9.4.5.1 の C クライアントの `lap/licenses/Developer/LI_en`、`grep -c "Usage Data"` = 0）。T0116 はこの条項を両者にあると誤って書いていました。
- L-HYGL-6STWD6 の日本語、中国語、ドイツ語、フランス語の本文（9.4.5.1 の C クライアントの `LI_ja`、`LI_zh`、`LI_de`、`LI_fr`）は「unit testing」をユニット・テスト、单元测试、Komponententests、test d'unité と訳し、「servers that allow the participation of multiple developers」も字句どおりに訳しています。どれも「unit testing」を定義していません。
- mq-container の README は、ブランチ 9.4.0 と 9.4.1 では L-CLXQ-ADXTK3（「IBM MQ Advanced for Developers (Non-Warranted) 9.4」）、ブランチ 9.4.2 から 9.4.5 では L-HYGL-6STWD6 を挙げています（2026-12-22 に読んだ）。したがって 9.4 のイメージがいつも L-HYGL-6STWD6 の下にあるわけではありません。9.4 のドキュメントのページが挙げる `9.4.0.30-r1` は 9.4.0 の系列です。
- 複数の開発者のサーバーの条項は 9.4 より古くからあります。L-APIG-BYHCL7（「... 9.2 - 07/2021」）、L-APIG-CAUEQC（「... 9.3」）、L-CLXQ-ADXTK3 のどれにも「participation of multiple developers」があります（weblap、2026-12-22）。
- Z125-3301-14 の Part 1：
  - 1.a：「IBM software policies (such as backup, temporary use and IBM approved cloud environment) available at http://www.ibm.com/softwarepolicies apply to Licensee's use of Programs.」
  - 「Licensee may not rent or lease a Program or provide commercial IT, hosting or timesharing services to any third party」。ライセンスは「not reverse assembling, reverse compiling, translating, or reverse engineering the Program」を条件とします。
- ibm-messaging/mq-container の README（master）：「The IBM MQ Advanced for Developers license does not permit further distribution and the terms restrict usage to a developer machine」。Dockerfile とスクリプトは Apache License 2.0 です。IBM MQ 9.4.x のページ「IBM MQ Advanced for Developers container image」（SSFKSJ_9.4.0/container/developers-container-image.html）も同じことを述べ、`icr.io/ibm-messaging/mq:9.4.0.30-r1` と `9.4.5.1-r1` を挙げ、イメージはサポート対象外だとしています。
  - 「restrict usage to a developer machine」は要約です。License Information は複数の開発者のサーバーを加えており、ライセンシーが同意するのは License Information です。
- IBM MQ 9.4.x「IBM MQ license information」（SSFKSJ_9.4.0/overview/q126140_.html）：「IBM MQ Advanced for Developers is available as a free download for development purposes」、「Attention: The IBM MQ license defines what is considered as development purposes.」、「Support for development, test and staging environments may be obtained through purchasing IBM MQ for Non-Production Environment or IBM MQ Advanced for Non-Production Environment entitlement.」

### 使用状況データ

固定した 9.4.5.1 には Deployment and Usage Data の収集がありません。それは IBM MQ 10.0.1 からで、そこでも IBM MQ 自身は何も送りません。

- IBM MQ 10.0.x「IBM MQ Deployment and Usage Data collection」（ibm.biz/mq-usage-metrics の行き先、SSYHRD_10.0.0/overview/deployment_usage_data.html）：Multiplatforms、z/OS、Appliance の各ページに「MQ 10.0.1 Oct 2026」の印があります。
- 「Deployment and usage data collection on Multiplatforms」（SSYHRD_10.0.0/overview/DistributedMetrics.html、印「MQ 10.0.1 Oct 2026」）：
  - 「By default, IBM MQ on Multiplatforms collects product deployment and usage data.」
  - 「Data is collected by the IBM License Metric Tool (ILMT).」。データは「stored within the IBM MQ data path」、場所は `usage/installations/<installation_name>`。「IBM MQ itself never transmits this data to any remote systems」。ILMT がなければファイルは「would not normally leave the local environment」。
  - `setmqinst -u DISABLED -n <installation_name>` または `-p <installation_path>` で止めます。`dspmqinst` が設定を示します。
- IBM MQ 10.0.x の setmqinst（SSYHRD_10.0.0/refadmin/q083570_.html）：「-u DISABLED | ENABLED」、「Enable or disable the collection of usage metrics for this installation.」、印「MQ 10.0.1 Oct 2026」。
- IBM MQ 9.4.x の setmqinst（SSFKSJ_9.4.0/refadmin/q083570_.html）：パラメーターは -d、-i、-x、-n、-p、-l、-e。-u も使用状況データもありません。
- IBM MQ 9.4.x にはこのページがありません：SSFKSJ_9.4.0/overview/DistributedMetrics.html は 404、`ibm-mq/9.4.x?topic=mq-deployment-usage-data-collection` は索引だけを返します。
- イメージ 9.4.5.1-r1（amd64 のマニフェスト sha256:a0f12c395731015e73a773e724001c43e987f07b1b58e20ffccc5be02bdafd52、レイヤー sha256:4aadc448e5ec695e79e89a7ec7df1086b47bb89c56e8ef8c44705df337da3380 はファイル一覧だけで、実行していない）には `Developer` の組以外のライセンスがありません。
- mq-container（ブランチ 9.4.5 と master：README、`docs/usage.md`、`docs/developer-config.md`、10.0.1.0 までの CHANGELOG）は使用状況データにも `setmqinst -u` にも触れていません。

### Java クライアント

jar `com.ibm.mq.allclient.jar` 9.4.5.1 とそれが必要とする jar は開発者イメージ自体に入っているので、L-HYGL-6STWD6 の下でそこから取れます。Maven Central の写しは別のライセンスなので使いません。

- イメージ 9.4.5.1-r1（上のレイヤー）：`opt/mqm/java/lib/com.ibm.mq.allclient.jar`（8 490 137 バイト、2026-05-09）、ほかに `com.ibm.mq.jakarta.client.jar`。`opt/mqm/lap/licenses/` には `Developer/`（L-HYGL-6STWD6）しかありません。mq-container の Dockerfile（ブランチ 9.4.5、`Dockerfile-server`）は `genmqpkg_incjava=1` と `genmqpkg_incjre=1` で作ります。
- IBM MQ 9.4.x「IBM MQ classes for JMS/Jakarta Messaging relocatable JAR files」（SSFKSJ_9.4.0/develop/q134770_.html）：「Within an enterprise, the following files can be moved to systems that need to run IBM MQ classes for JMS or IBM MQ classes for Jakarta Messaging:」、その中に `com.ibm.mq.allclient.jar`。
  - このページは 13 のファイルを挙げます。allclient の jar と一緒に必須なのは「The Bouncy Castle security provider and CMS support JAR files are required.」（9.4.0 からは `bcpkix-jdk18on.jar`、`bcprov-jdk18on.jar`、`bcutil-jdk18on.jar`）と「The org.json.jar file is required.」（JSON 形式の CCDT 用）です。`jms.jar` は「contains the JMS 1.1 and JMS 2.0 interfaces」で、JMS を使わないときに要るかはこのページに書かれていません。`fscontext.jar` と `providerutil.jar` は「are required if your application performs JNDI lookups using a file system context」で、テストはそれをしません。2026-12-22 に Web フェッチで読みました。
  - どれもイメージの `opt/mqm/java/lib/` にあるので（上のレイヤーの一覧）、Java のテストは `com.ibm.mq.allclient.jar`、Bouncy Castle の三つの jar、`org.json.jar`、`jms.jar` を一緒にコピーします。
  - それらのライセンスも L-HYGL-6STWD6 です。イメージの `opt/mqm/lap/licenses/Developer/notices`（「NOTICES AND INFORMATION」、「IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024」。ファイルの SHA-256 は ff0b76057cbc6fe08aa10558e07e13c7217d59c5876effa20ead28c50b275e4f）は Bouncy Castle（`bcprov-jdk18on`、`bcpkix-jdk18on`、`bcutil-jdk18on`）、`javax.jms-api`、`jakarta.jms-api` を挙げ、「the third party code identified below is subject to the terms and conditions of the IBM license agreement for the Program and not the license terms that may be contained in the notices below」としています。`org.json` はそこに名前がありません。
  - イメージの `opt/mqm/lap/licenses/Developer/non_ibm_license`（SHA-256 862f84946d8fa6f910dc46dc7b6ff5110f1618822f96ef1463d66070ef492794）、つまり IBM の契約の下にない「Separately Licensed Code」は、GPL と OFL の部分（crmsh、DRBD、Pacemaker、Semeru Open Edition、IBM Plex のフォント、コンテナと Liberty の部分）だけを挙げ、上の jar はどれも含みません。
- IBM MQ 9.4.x の q126140_：クライアントのコンポーネントは「unlimited installs」で、「will not be counted against your purchased IBM MQ entitlement」、「The IBM MQ Clients ... are licensed under the IBM MQ Client license terms in the IBM MQ product license」（.NET クライアントの SSFKSJ_9.4.0/overview/q133770_.html も同じ）。
- Maven Central の `com.ibm.mq.allclient`（「IBM MQ classes for JMS and Java」。10.0.1.0 の jar は `Implementation-Version: 10.0.1.0 - p1001-L260922` で、ライセンスファイルを含まない）。POM は「IBM International Program License Agreement」を挙げます：9.4.5.1 は L-ASCR-N5A7RX、10.0.1.0 は L-MKDD-7KHY2Q（POM の csol/terms の URL はスクリプトのページなので weblap で読んだ）。L-ASCR-N5A7RX では、どの契約が適用されるかを目的が決めます：
  - 冒頭：「If Licensee is obtaining the Program for purposes of productive use (other than evaluation, testing, trial "try or buy," or demonstration)」なら被許諾者は IPLA を受け入れ、「If Licensee is obtaining the Program for the purpose of evaluation, testing, trial "try or buy," or demonstration (collectively, an "Evaluation")」なら Evaluation License と IPLA の両方を受け入れます。「The Evaluation License will apply during the term of Licensee's Evaluation.」。その後に IPLA が適用されるのは「a procurement agreement (e.g., the IBM International Passport Advantage ...)」を結んだときだけです。
  - 「IBM MQ 9.4 - 02/2025 (Evaluation)」と「IBM MQ for Non-Production Environment 9.4 - 02/2025 (Evaluation)」：「If Client does not have previously agreed to license terms in effect for the Program, the International License Agreement for Evaluation of Programs (i125-5543-06) applies.」。この文は評価用プログラムの基になる契約を指定するだけです。「The evaluation period begins on the date that Licensee agrees to the terms of this Agreement and ends after 90 days.」、i125-5543-06：「Licensee will destroy the Program and all copies made of it within ten days of the end of the Evaluation Period.」
  - 「IBM MQ 9.4 - 02/2025 (5724-H72)」：同じ文が、合意済みの条件がないときの基になる契約として IPLA（i125-3301-15）を指定します。「IBM MQ Client 9.4」は「Components Not Used for Establishing Required Entitlements」の一つ。「Redistributables may be distributed, in object-code form, only as part of Licensee's value-added application that was developed using the Program」。
  - したがって我々の使い方、つまり有償の権利なしのテストは Evaluation に当たり、Maven の jar には 90 日の評価ライセンスが適用されることになります。9.4.5.1 の C クライアントの `Production` の組も同じ本文です（`lap/licenses/Production/LI_en`）。
  - IBM MQ 9.4.x「Obtaining the IBM MQ classes for JMS ... separately」（SSFKSJ_9.4.0/develop/q128170_.html）：Fix Central の自己解凍 jar も同じ二つの契約を示します。「Java application development using a Maven repository」（SSFKSJ_latest/develop/q133650_.html）はライセンスに触れていません。
- ページ「IBM MQ Redistributable Components」（IBM MQ 10.0.x、Web の取得で読んだ。親トピックは「IBM MQ license information」、q126140_）は「IBM MQ Clients from IBM Fix Central」と「IBM MQ Java Client components from Maven」（com.ibm.mq.allclient）を、IBM MQ、IBM MQ Advanced、Appliance、z/OS の各エディションの下で再配布可能とし、条件を「The queue manager to which the application connects must be entitled with one of the above Programs」としています。IBM MQ Advanced for Developers はこの一覧になく、開発者版のキュー・マネージャーとともには何も再配布できません。自分たちのテストでクライアントを使うことは再配布ではありません。
- C の再配布可能クライアント、https://public.dhe.ibm.com/ibmdl/export/pub/software/websphere/messaging/mqdev/redist/（2026-12-22 に読んだ）。各アーカイブにはライセンスが二組あります：`lap/licenses/Developer/LI_*` と `lap/licenses/Production/LI_*`。
  - `9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz`（2026-05-07、SHA-256 d01fa65721639040755ab155291d1f6327bd429e4f503748abe0f3b3a04fa853）：Developer はイメージと同じ L-HYGL-6STWD6、Production は L-ASCR-N5A7RX。`java/lib` には `com.ibm.mq.tools.ras.jar` しかなく、allclient はありません。
  - `10.0.1.0-IBM-MQC-Redist-LinuxX64.tar.gz`（2026-10-13、SHA-256 f8f467d5e42001cc5cbe780b07d971fd2b0850de321753c4814ceced5248915e）：Developer は L-GWLM-M6WVZU、Production は L-MKDD-7KHY2Q と 10.0 の他のエディション。コピーブック `inc/CMQ*` も含みます。
- IBM Developer のチュートリアル二つは手がかりとして読んだだけで、どちらもライセンスを述べていません：developer.ibm.com/tutorials/mq-develop-mq-jms/（2026-09-24）は Maven Central から `com.ibm.mq.jakarta.client` を取り、developer.ibm.com/tutorials/mq-connect-app-queue-manager-containers/（2026-06-14）は `LICENSE=accept` でイメージを動かします。

### EC2 でのライセンス管理ツール

ライセンス管理ツール（IBM License Metric Tool、IBM License Service）は要りません。開発者ライセンスは何も数えません。

- IBM のソフトウェア・ポリシー「Eligible Public Cloud BYOSL Policy」（https://www.ibm.com/software/passportadvantage/eligible-public-cloud-byosl-policy、2026-12-22 に読んだ。最後の変更履歴は 2024 年 3 月）：
  - 「allows you to deploy and execute on an Eligible Public Cloud (EPC) any IBM software licensed to you directly or through an authorized IBM reseller under IBM license terms, subject to the use authorizations and restrictions stated in the applicable governing license agreements」。表は Amazon の下に「EC2 Instances & Dedicated Instances (Inc., AWS Outpost instances)」を挙げ、ライセンス管理ツールは「Traditional Deployments: IBM License Metric Tool」。
  - 「The "Required IBM Licensing Tools" are mandatory only when deploying capacity-based products (i.e., those licensed using Processor Value Unit (PVU) or Virtual Processor Core (VPC) metrics).」
  - Note 1：「In all instances: 1 vCPU = 1 Core = 1 VPC = 70 PVUs」。
  - （http://www.ibm.com/softwarepolicies は IBM Terms のスクリプトのページに転送され、curl では読めない。）
- L-HYGL-6STWD6 には PVU も VPC の計量もありません（上を参照）。
- IBM MQ 9.4.x「License annotations when building your own IBM MQ container image」（SSFKSJ_9.4.0/container/ctr_license_annot.html）：「IBM MQ Advanced for Developers (Non-Warranted)」の productID は「2f886a3eefbe4ccb89b2adb97c78b9cb」、productMetric は「FREE」。この注釈を読むのは「Kubernetes and Red Hat OpenShift Container Platform environments」の IBM License Service で、計画は素の Docker で動かします。

### パスワードの secret

イメージは `app` のパスワードをファイル `/run/secrets/mqAppPassword` から読みます（`admin` は `/run/secrets/mqAdminPassword`）。

- mq-container、ブランチ 9.4.5（コミット e5623790f0e6658267ef8a715ad844f35544a4aa）、Apache License 2.0：
  - `docs/pluggable-connauth.md`：「`mqAppPassword` and `mqAdminPassword` secrets passed to the container are mounted under /run/secrets directory.」
  - `internal/simpleauth/simpleauth.go` の 39 行目：`const MQ_APP_USER_SECRET_PATH = "/run/secrets/mqAppPassword"`（ファイルの SHA-256 は 47dc75af5acba1b5714a04aad48707a2a8ce88d5689c4cb4d7272b0ac8c80dd3）。`authservice/mqsimpleauth/src/simpleauth.h` の 23 行目：`#define MQ_APP_SECRET_FILE_DEFAULT "/run/secrets/mqAppPassword"`。
  - master（10.0.1.0）も同じパスで、このファイルがあれば `MQ_APP_PASSWORD` は無視されるとログに出します。
- したがって素の Docker でも Swarm は要りません。ファイルをそのパスに読み取り専用でマウントすれば足ります（`-v <ファイル>:/run/secrets/mqAppPassword:ro`）。

### イメージとその設定

- icr.io、2026-12-22 に匿名のトークンでタグの一覧を読んだ：最新の開発者イメージは `9.4.5.1-r1`、インデックスのダイジェストは `sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986`。10.0 のクライアントはある（mq-container の master には 10.0.1.0 の変更履歴がある）のに、10.0 のイメージはまだありません。
- イメージの開発者向け設定（mq-container、ブランチ 9.4.5、`docs/developer-config.md` と `docs/usage.md`）：
  - `LICENSE=accept` または `view`。なければコンテナは使い方を表示して止まります。`MQ_QMGR_NAME` がキュー・マネージャーの名前です。
  - ポート：1414 がリスナー、9443 が Web コンソール（`MQ_ENABLE_EMBEDDED_WEB_SERVER=false` で止まる）、9157 が `MQ_ENABLE_METRICS=true` のときの指標。これはキュー・マネージャーの Prometheus の指標で、使用状況データではありません。
  - `MQ_DEV=false` でなければ次を作ります：キュー DEV.QUEUE.1 から 3、DEV.DEAD.LETTER.QUEUE、トピック DEV.BASE.TOPIC、チャネル DEV.ADMIN.SVRCONN と DEV.APP.SVRCONN。
  - 9.4.0 から、`admin` と `app` のパスワードは secret `mqAdminPassword` と `mqAppPassword` からだけ取ります。`MQ_ADMIN_PASSWORD` と `MQ_APP_PASSWORD` は非推奨です。例は Podman の secret と Docker Swarm を使います。
  - `/etc/mqm` の MQSC ファイルはキュー・マネージャーを作るときに実行されます。MQ のコマンドは `docker exec` で、たとえば `dspmq` を実行します。

### はっきりしないこと

- 自動テストが「unit testing」に当たるか。ライセンス（五つの言語）、IBM MQ license information、README、ドキュメントのページのどれもこの語を定義していません。
  - Issue ibm-messaging/mq-container#484（2021-12-02、未解決）は Jenkins のワーカーについてまさにこれを尋ねています。唯一の回答（2022-04-12）は IBM 社員の callumpjackson によるものです。GitHub では mq-container での役割は表示されませんが、ibm-messaging/mq-helm への彼のコミットはアドレス callumj@uk.ibm.com を持っています。彼は、その場合の「test pipeline」は「is not limited to "unit testing", and therefore should be licensed」とし、IBM License Service のためにライセンスのアノテーションを設定するよう述べました。質問者は続けて「How do you define unit testing?」と尋ねましたが、答えはありません。複数の開発者のサーバーの条項は当時すでに開発者ライセンスにありました（L-APIG-BYHCL7、07/2021）。手がかりであって証拠ではなく、自動テストに不利な方向を指しています。
  - 我々の読み方：テストは Cobaltite の開発の中でその自身のコードを確かめるもので、その開発者が共用のサーバーで動かし、本番にも第三者にも使いません。これは「internal development」です。「unit testing」でもあるかは IBM にしか言えません。IBM は「development, test and staging environments」のために「IBM MQ Advanced for Non-Production Environment」を販売しています。
  - Web 検索：`IBM MQ Advanced for Developers license terms "development" container icr.io/ibm-messaging/mq unit test`、`"MQ Advanced for Developers" license "unit testing" CI pipeline automated test allowed`、`"MQ Advanced for Developers" ライセンス ユニット・テスト 開発者のマシン CI`、`"IBM MQ Advanced for Developers" "unit testing" "multiple developers" servers license clarification shared test server`。見つかったのは issue #484、9.0 から 9.4 の IBM MQ license information、販売店のページ、第三者のライセンスのブログ（証拠ではない）、チラシ「WebSphere MQ Advanced for Developers」（public.dhe.ibm.com、MQ_Advanced_Developer_flyer_V3.pdf：「free to download for development & testing purposes on your desktop」。古く、ライセンスを変えないと自ら述べている）です。

### 見つからなかったこと

- weblap はどの言語を求めても（フォームの `language=`、`lang=`）英語の本文を返します。訳文は C クライアントから取りました。
- `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=containers-mq-advanced-developers-container-image` ではコンテナ・イメージのページでなくドキュメントの索引が返り、SSFKSJ_9.4.0 の URL でページが得られました。www.ibm.com/docs のページは curl にエラーページを返すので、Web の取得で読みました。
- IBM Community のスレッド「mq license agreement」（2024-04）は `mqlicense -accept` の話で、これらの点には関係しません。
- イメージの `notices` にも `non_ibm_license` にも `org.json.jar` の項目はありません（`org.json`、`json-java`、`JSON in Java` で検索。そこにある JSON の項目は RapidJSON などほかの部分のもの）。別のライセンスを指定するものはないので、プログラムの一部として L-HYGL-6STWD6 の下で提供されています。（2026-12-22。ファイルはイメージのレイヤー sha256:4aadc448… からストリームで取り出し、実行はしていません。）
- q134770_ は curl に 403 を返し、Wayback Machine にもありません。2026-12-22 に Web フェッチで読みました。
- `reference/` には IBM MQ のマニュアルもライセンスもありませんでした。ライセンスの本文は今は `reference/ibm/mq-licences/` にあります（README と SHA256SUMS への登録は未了）。

## CICS：NOLENGTH と、CICSECM の FUNCTION と OPTION（T0229、2026-12-22）

`NOLENGTH` と `CICSECM(FUNCTION=..., OPTION=...)` の動作は [cics.md](../execution/cics.md#nolength) にあります。調べたものは次のとおりです。

- CICS TS 5.3 Application Programming Guide SC34-7401-00：89 ページ（`LENGTH`）、91 ページ（`NOLENGTH`）、参照修飾についての COBOL の注（38 ページ）、C の注「In effect, NOLENGTH is implicit for C programs」（48 ページ）。
- CICS TS 5.3 Application Programming Reference SC34-7402-00、10 ページ「LENGTH options in CICS commands」：トランスレータは「defaults certain lengths」。200 ページ：`LENGTH` のない `ENQ` の `RESOURCE` はアドレスです。
- 見つからなかったもの：`NOLENGTH` のときトランスレータが `FLENGTH` も生成しないかどうか（両方の本を「NOLENGTH」「default length」「FLENGTH」で検索）。`NOLENGTH` のとき、`FLENGTH` を省いたコマンドは拒否します。
- Enterprise Developer 11.0（日本語）：HRCORHCPRE02（`FUNCTION`）、HRCORHCPRE05（`OPTION`）、COBEC0016 と COBEC0017（「an Unsupported Function abend call or a 'no-op' call」）、HCOMCMDEVES009（`FUNCTION=ABEND` の異常終了コード `FUNC`）。サポートされないコマンドは、`reference/micro-focus/other-books/cics-support.tsv` で「command not supported」とされたものです。
- `CICSECM(OPTION=...)` が対象とするオプション（T0229 の事前レビュー）：HRCORHCPRE05 は「サポートされていないオプション」と述べています。メッセージは、無視されるオプション（COBEC0019I、COBEC1214I：「treated as comments」）、サポートされないオプション（COBEC0020W、COBEC1213E：「depending on the options specified by the user」によりコメント、異常終了、no-op）、有効でないオプション（COBEC0021E、COBEC1210E：エラー）を区別しています。cics-support.tsv では、サポートされるコマンドのオプションは 完全サポート、部分的サポート、構文チェック のいずれかで、構文許容（620 行）はサポートされないコマンドのオプションにしかありません。見つからなかったもの：サポートされるコマンドのオプションをサポートされないと示すページ、またはコマンドのページにないオプションが有効でないのかサポートされないのかを示すページ。Cobaltite が IBM で実行するそのような 6 つのオプションは、Micro Focus では拒否します。

<a id="bms-namel-dbcs"></a>
## CICS BMS：DBCS 文字のフィールドの NAMEL（T0295、2026-12-23）

入力フィールドの長さサブフィールドである NAMEL は、ここでは DBCS 文字のフィールドでもバイトを数えます。これは LENGTH と GINIT からの推論です：DBCS のフィールドでの長さサブフィールドの単位を述べるページはなく（Guide は区別せず「characters」と言います）、フィールドの単位を述べるページはどれもバイトで数えます。

- CICS TS 5.3 Application Programming Reference（SC34-7402-00）、DFHMDF の `LENGTH`：「specifies the length (1-256 bytes) of the field」（p. 940）。`GINIT`：「the length must be even and is the number of bytes in the string (that is, not the number of DBCS characters)」（p. 939）。`SOSI`：SO と SI は「both occupy a single screen position」（p. 944）。
- CICS TS 5.3 Application Programming Guide（SC34-7401-00）、「Formatted screen input」：「The length subfield tells how many characters were sent. A 3270 terminal sends only non-null characters」（p. 817）。DBCS のフィールドには触れていません。入力サブフィールドは `LENGTH` バイトのフィールドです。
- Enterprise Developer 11.0（日本語）、BMS ペインターのメッセージ CASXB0012E：「When PS=8, LENGTH= must be even」（`reference/micro-focus/enterprise-developer-11.0-ja/CASXB0000-CASXB0019-JUMP-OFF.html`）：純粋な DBCS 文字のフィールドの長さはバイトです。

検索して見つからなかったもの：

- SC34-7402-00 と SC34-7401-00 で DBCS、double-byte、SOSI、PS、「length subfield」：DBCS のフィールドでの L サブフィールドの単位についての記述はない。
- CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1、1991）で DBCS、SOSI、「length field」：SOSI オペランドだけ。
- `reference/micro-focus/**` で DBCS、SOSI、PS=8 を含む DFHMDF のページ（DFHMDF を含む 31 ページ）：ペインターの DBCS プロパティのページ（GUID-74BC8833、GUID-76F77551）、端末タイプの SOSI（HRMTRHCSDS08）、CASXB メッセージだけ。

<a id="cics-and-dli-points-no-manual-settles"></a>
## CICS と DL/I：マニュアルが定めない点（T0368、2026-12-24）

[unspecified-inventory.tsv](../../unspecified-inventory.tsv) の CICS と DL/I の 55 か所を CICS/MVS 2.1.2（1991）と照合しました。CICS TS が述べていないところではこれが根拠になります。一部は定まり、43 か所は登録簿の点として残り（[unspecified-behaviour.md](../unspecified-behaviour.md)）、残りは点ではありません。

- **定まったもの、現在は実行します。**
  - OVERFLOW、SIGNAL、SESSBUSY、SYSBUSY の既定の動作は "ignore the condition"、RTEFAIL と RTESOME は "return control to the application program" です（CICS TS 5.3 API リファレンス SC34-7402-00、CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1 の 218、262 ページ）。
  - ENDINPT は abend AEIH で、NOTALLOC は AEYY でタスクを終えます（CICS/MVS 2.1.2 Messages and Codes SC33-0514-2 の 232 ページ）。`reference/` の CICS TS のページにはこれらのコードがありません。
  - CICS での EXEC DLI の状態のあとの abend は DH と状態コードです："xx is the HLPI status code"（SC33-0514-2 の 263 ページ）。拒否のメッセージはそのコードを示すようになりました。HANDLE ABEND がそれを受け取ることは未実装です（T0470）。
- **調べたが定まらないもの**（点は残ります）：
  - 二度目の READ UPDATE：SC33-0512-1 の 84、99 ページは READ UPDATE が未完了なら INVREQ とし、コードにはすでにあります（INVREQ 28）。TOKEN はないので `UCI031` と `UCI034` は残ります。
  - レコードのある相対レコード番号への WRITE（`UCI032`）：どちらのマニュアルも DUPREC ではキーのことしか述べません（SC34-7402-00 DUPREC 150、SC33-0512-1 の 99 ページ）。
  - ESDS のレコードを別の長さで REWRITE（`UCI033`）："The length of records in an ESDS or an RRDS can never be altered"（SC33-0512-1 の 81–82 ページ）とあるだけで、条件はありません。
  - EIB のフィールド（`UCI020`、`UCI021`）：SC33-0512-1 の付録 A は説明していますが、それを設定するコマンド以外での値は述べていません。
  - チャネルとコンテナ、ドキュメント、WEB、SPOOL、START CHANNEL（`UCI003` から `UCI019`、`UCI022`、`UCI023`、`UCI035` から `UCI051`）：CICS/MVS 2.1.2 にはありません。
  - 既定の動作もコードもないほかの条件（`UCI010`）、たとえば NOSTG、NOJBUFSP、NOSPOOL、ALLOCERR、SPOLBUSY、TEMPLATERR：どちらのマニュアルにもありません。
  - 複数バイトの文字を含む BMS マクロ（`UCI001`、`UCI002`）：SC33-0512-1 にはなく、Enterprise Developer の BMSCH1083W は INITIAL を LENGTH に切ることしか述べません。どちらも状態を持つエンコーディングには触れません：ISO-2022-JP のエスケープシーケンス（T0567）は同じ二つの点で拒否されます。そのとき 72 桁目や ESC $ B の後での切り詰めが何を意味するかを示す資料がないためです。
- **点ではないもの**（コードは `cics.toml` と `dli.toml` で退役）：
  - Cobaltite に余地のない記憶域（`UCI008`、`UCI024` から `UCI026`、`UCI028`、`UCI038`）：Cobaltite の制限です。マニュアルは NOSTG と LENGERR を示します。
  - 記述ファイルが示さないこと：リモートシステムの START 要求（`UCI011`）、START NOCHECK のローカルキューイング（`UCI012`）、データベースのルートの順序（`UDL002`、`UDL003`）。
  - 実行中のプログラムのロードモジュールのバイト（`UCI027`）。
- **テスト**：`points_of_cics_and_dli_are_these`、`cics_points_are_refused_at_every_level`（cobaltite-rules、`tests/unspecified_cics.rs`）、`default_actions_of_conditions_sc33_0514_2`、`points_no_manual_settles_dfhp473` と `point` で固定した拒否（cobaltite-interp、`tests/cics.rs`）。
