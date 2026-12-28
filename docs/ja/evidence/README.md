# 探した記録

[English](../../evidence/README.md) · [简体中文](../../zh/evidence/README.md) · 日本語

マニュアルやページをどこで探し、それぞれ何が分かったかの記録です。

関連：[compatibility](../dialects/compatibility/README.md) · [compatibility-notes](../dialects/compatibility-notes/README.md) · [文書の目次](../README.md#文書の目次)

文書がページやマニュアルを手に入らないとしているところについて、どこを探したかの記録をこのファイルに残します：試したフォルダー、ミラー、URL、その応答、日付です。結論は [compatibility.md](../dialects/compatibility/README.md) と [compatibility-notes.md](../dialects/compatibility-notes/README.md) にあり、ここの各節は、それが属する段落からリンクしています。

- [探した記録：Micro Focus](micro-focus.md)

<a id="hitachi-functions"></a>

## Hitachi：標準仕様編と関数の名前

「COBOL2002 言語 標準仕様編」は見つからず、挙げられた以外の関数を名前で示すマニュアルもない。結論：[compatibility.md](../dialects/compatibility/execution.md#プログラムの実行)、`HITACHI` の関数。

標準仕様編を探した（2026-12-17）：

- itpfdoc.hitachi.co.jp の 3021-3-604（-00 から -70）、3020-3-D44（A0 から Z0 と 10 から 60）および 4010-1J-804（-10 から -30）の PDF にはどれもなかった。
- ユーザーズガイド（3020-3-D62）と使用の手引（3000-3-D08、3021-3-602-30 と -40）の関数のページ。
- NDL Search には「COBOL2002解説」だけがあり、CiNii Books には何もない。

関数の名前をもう一度探した（2026-12-18）：

- 使用の手引 手引編 3021-3-602-50。
- itpfdoc.hitachi.co.jp の HTML マニュアル、使用の手引 操作編（3021-3-603-40）、操作ガイド（3021-3-601-60）、Cosminexus連携機能ガイド（3021-3-606-50）の全ページ。
- 3021-3-604（-00 から -80）と 3020-3-D44 の HTML 版、どちらにもない。
- Hitachi の ISO 規格のページ（`function_iso.html`）は 2014 年の `TRIM` だけを挙げる。
- これら以外の関数は挙げられていない。

もう一度探した（2026-12-18）：

- ここにある拡張仕様編の古い版（3020-3-D45-Q0、01-02 から 03-05 向け、および 3021-3-605-40 と -50）と使用の手引 3021-3-602-30 の全文：ほかの名前はない（25.5.5 の `NCHARPOS` はデータ項目）。

<a id="hitachi-opentp1"></a>

## 日立：OpenTP1 の CALL インタフェース

**2026-12-21 に見つかった。**OpenTP1 Version 7 の COBOL 言語編と TCP/IP のプロトコル編に、すべての呼び出しが説明されている。必要なものに欠けはなかった。結論：[input.md](../using/input/README.md#opentp1)。

- `reference/hitachi/` には OpenTP1 のマニュアルがなく、COBOL2002 の言語と使用の手引だけがあった。
- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編、3000-3-D55-A0（2024 年 4 月、TP1/Server Base 07-60）：HTML ページ PCBL0001 から PCBL0216 が https://itpfdoc.hitachi.co.jp/manuals/3000/30003D55A0/ にあり、同じ場所の PDF `A03D55A0.PDF` を `reference/hitachi/3000-3-d55-a0.pdf` としてローカルに保存した（SHA-256 89d458db0a52a0ea8df45f7d03876f7cf85890433d18dbd2b3209e0b562c58d5）。
- 同じサイトの古い版：3000-3-D55-90（2023 年 7 月、`30003D5590/A03D5590.PDF`）、3000-3-D55-50（`30003D5550/c3D5550.PDF`）、2010 年の英語版 3000-3-D55-30(E)（`30003D5530e/PCBL0001.HTM`）。引用するのは最新の日本語版。
- COBOL 言語編は `CBLDCMCF` の `SEND`、`REPLY`、`SENDRECV`、`SENDSYNC`、`RECVSYNC`、`RESEND` の形式をプロトコル編に委ねている（PCBL0088）。見つかったもの：OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編、3000-3-D70-50（2024 年 4 月）、HTML TCPI0001 から TCPI0217 が https://itpfdoc.hitachi.co.jp/manuals/3000/30003D7050/ にあり、PDF `A03D7050.PDF` を `reference/hitachi/3000-3-d70-50.pdf` としてローカルに保存した（SHA-256 e5f56a08144f69a45bd916540ef7e9ebae1494683a53612d17628472c954cbec）。AIX 版は `30003D7020/c3D7020.PDF`。
- 取得していないもの（そのプロトコルのプログラムだけが必要とする）：OSI TP などほかのプロトコル編、およびユーザサービス定義の文法がある OpenTP1 システム定義（各サービスのプログラムは記述で示す）。

<a id="hitachi-opentp1-points"></a>

## 日立 OpenTP1：ステータスコードのない規則（T0589、2026-12-26）

**定まらない。**ページはプログラムの規則を述べているが、それに反したときのステータスコードを示していない。そのとき OpenTP1 が何をするかを述べた資料は見つからなかった。これらは `UTP001` から `UTP005` の点である（[登録済みの点](../unspecified-behaviour.md#登録済みの点)）。

- COBOL 言語編 3000-3-D55-A0：
  - `UTP001`：`CBLDCRPC('OPEN    ')` はほかのすべてのプログラムに先立って、プロセスで 1 回呼び出す（PCBL0124）。`CALL`（00302、PCBL0114）と `CBLDCLOG`（01901、PCBL0073）には `OPEN` を呼び出していないときのコードがあるが、失敗したときのものではない。`CBLDCTRN`、`CBLDCLCK`、`CBLDCADM` のページにはない。`OPEN` が失敗した後も、プログラムは `CLOSE` を呼び出す（PCBL0115）。
  - `UTP002`：`CLOSE` の後はプログラムを使えず、`OPEN` も呼び出せない（PCBL0115）。
  - `UTP003`：トランザクションを開始する UAP にはトランザクション属性を指定しておく（PCBL0139）。00905 が挙げるのは正しくないコンテクストとジャーナルファイルレスモードで、属性がないことではない。システム定義は `atomic_update=N` ならトランザクションサービスの関数は使用できないと述べるが（3000-3-D52-D0 の DEFI0138）、何を返すかは述べていない。
  - `UTP004`：各ページは `USING` の形式を一つだけ示す。パラメタの数が違うときのことを述べたページはない。
  - `UTP005`：データ名のけた数は変更しない。変更すると「正常に動作しないことがあります」（PCBL0027）。
- 同じサイトの 3000-3-D55-B0 版（著作権表示 2026 年）：PCBL0027、0034、0069 から 0071、0073、0114、0115、0124、0139、0140、0142 の各ページの文章は同じ。
- プログラム作成リファレンス C言語編 3000-3-D54-A0：`dc_rpc_close`（PRGC0125）と `dc_rpc_open`（PRGC0135）は同じ規則を述べ、反したときのリターン値を示していない。英語版 3000-3-D54-30(E) の PRGC0135 と `dc_trn_begin`（PRGC0153）も同じ。
- プログラム作成の手引 3000-3-D51-A0、PROG0020 から PROG0120：トランザクション属性の指定（PROG0061）と開始処理完了の報告（PROG0069）を求めるが、そうしないときのことは述べていない。PROG0043 の 2.1.11 (1)(b) は連鎖 RPC の終わり方を述べており、PCBL0114 の 00367 に必要である。
- 解説 3000-3-D50-D0、DESC0040 から DESC0070：DESC0051 が属性を求めるだけで、それ以上はない。
- システム定義：`atomic_update` はサービスグループごとに指定し（3000-3-D52-D0 の DEFI0138）、どこにも指定がなければ `Y`（3000-3-D52-C0 の DEFI0133）。

ウェブの検索、2026-12-26：

- Yahoo! JAPAN、日本語、英語、中国語："OpenTP1 CBLDCRPC OPEN 呼び出す前 CBLDCTRN BEGIN エラー"、"OpenTP1 dc_trn_begin atomic_update N トランザクション属性でない UAP エラーリターン"、"OpenTP1 Programming Reference COBOL CBLDCRPC \"number of digits\" data name CBLDCTRN transaction attribute"、"OpenTP1 COBOL 日立 事务 CBLDCRPC 调用 错误"。見つかったのは上のページと、tmphero.org にある日立マニュアルの PDF の写し：COBOL 言語編 3000-3-D55-60 と C 言語編 3000-3-D54-60 は同じ規則を持つ古い版、使用の手引 Windows編 3000-3-D64-20 は文字の層が読めないので調べていない。
- Google：`/sorry/`、HTTP 429。DuckDuckGo：captcha。どちらも回避していない。
- Bing：検索語と関係のない結果。

<a id="hitachi-opentp1-spp-points"></a>

## 日立 OpenTP1：SPP のサービスプログラム（T0607、2026-12-26）

**定まらない。**サービスプログラムがページに反したとき、またはページが述べていないときの結果は、見つかったどのページにもない。これらは `UTP006` から `UTP011` の点である（[登録済みの点](../unspecified-behaviour.md#登録済みの点)）。

- COBOL 言語編 3000-3-D55-A0 と -B0（文章は同じ）：
  - `UTP006`：プログラムの処理を抜ける命令文は使わず、使った場合の UAP の動作は保証しない（PCBL0030）。PCBL0129 は、`MAINLOOP` がリターンしないままプロセスが終了する場合の一つにこの命令文を挙げるが、クライアントが何を受け取るかは述べていない。異常終了したサーバのコード（00307、00314、00378、PCBL0114 の (3) と (7)）では定まらない。この命令文でプロセスが異常終了すると述べたページはなく、動作を保証しないと述べるだけである。
  - `UTP007`：`OPEN`、`COMPLETE`、`MAINLOOP`、`CLOSE` はサービスプログラムから呼び出せない（PCBL0030）。それぞれのページ（PCBL0124、0034、0129、0115）にそのステータスコードはない。
  - `UTP008`：PCBL0030 は四つのデータ領域の形式だけを示し、ほかの形式を述べていない。
  - `UTP009`：長さを超えて入力を使った場合の動作は保証せず、プロセスが異常終了する場合がある。応答の長さはクライアントの値以下とする。非応答型 RPC では C と D は参照できない（PCBL0030）。そうしないときのことを述べたページはない。プロセスが異常終了してクライアントが PCBL0114 (3) のコードを受け取ることも、そこにあるもので続くこともありうる。長さだけがクライアントの値より大きく、そこに書き込んでいないときは、クライアントにステータスコード（00309、00326、PCBL0114）があるので実行する。
  - `UTP010`：サービスプログラムが受け取る応答の領域に何が入っているかを述べたページはない。
  - `UTP011`：自分のトランザクションを作るサービスプログラムは `BEGIN` と同期点を取得するプログラムを呼び出す（PCBL0030）。そこで終わらせなかったトランザクションがどうなるか、トランザクション中の `MAINLOOP` がどうなるかを述べたページはない（PCBL0129、PCBL0139 から PCBL0145）。
- 異常終了したサービスプログラムにはクライアントへのコードがあるので、点ではない。00307、`watch_time` が無限なら 00314（PCBL0114 の (3)）、`rpc_extend_function` が 00000001 なら 00378（PCBL0114 の (7)）、非応答型 RPC ではクライアントに見えるものはない。実行はそこで終わり、COBOL プログラムの失敗が実行を終わらせるときと同じように、失敗の位置を示す。
- C言語編 3000-3-D54-A0 と -B0：PRGC0029（サービス関数）は `dc_rpc_open`、`dc_rpc_close`、`dc_rpc_mainloop`、`exit()` を使った場合の動作は保証しないと述べ、ほかは PCBL0030 と同じ。PRGC0134 は PCBL0129 と同じ。PRGC0153 と PRGC0248 にはそれ以上のことはない。
- プログラム作成の手引 3000-3-D51-A0：PROG0014、0034、0036、0037、0043、0044、0051、0059 から 0063、0066、0069、0112。どのサービスが同じプロセスで動くかを述べるが（PROG0043、0044、0062、0063）、これらの点については何もない。
- システム定義 3000-3-D52-C0、-D0、-E0（2026 年 1 月）：指定がなければ `parallel_count` は 1（DEFI0133）、サービス名は一つのエントリポイントに対応する（DEFI0138）。三つの版で同じ。DEFI0080 と DEFI0121 には何もない。

ウェブの検索、2026-12-26：

- Yahoo! JAPAN、日本語、英語、中国語："OpenTP1 SPP サービスプログラム STOP RUN 動作 保証しません"、"OpenTP1 サービスプログラム 同期点 取得しないで リターン CBLDCTRN BEGIN"、"OpenTP1 サービス関数 out_len 応答格納領域 初期値 超えて書き込み"、"OpenTP1 CBLDCRSV MAINLOOP transaction service program EXIT PROGRAM"、"OpenTP1 dc_rpc_mainloop service function exit dc_trn_begin without commit return"、"OpenTP1 日立 服务程序 CBLDCRSV MAINLOOP 事务 未提交 返回"。見つかったのは上のページ、tmphero.org と manualzz.com にある古い版の PDF、日立の FAQ の索引で、索引に該当するものはない。
- Google：JavaScript を求めるページだけ。DuckDuckGo：captcha。回避していない。
- Bing：検索語と関係のない結果。

<a id="hitachi-opentp1-file-points"></a>

## 日立 OpenTP1：DAM ファイルと TAM テーブル（T0609、2026-12-26）

**決着していない。** `CBLDCDAM` と `CBLDCTAM` のページと手引は、排他、呼び出しの順序、ステータスコードを述べているが、次の場合は述べていない。`UTP012` から `UTP023` の間の点である（[登録済みの点](../unspecified-behaviour.md#登録済みの点)）。

- COBOL言語編 3000-3-D55-A0 と -B0（同じ文章）、PCBL0038 から PCBL0048 と PCBL0132 から PCBL0137：
  - `UTP012`、`UTP013`：設定する値は書かれているが、記述子と合わないファイル名にも、ほかの値にも、ステータスコードがない。
  - `UTP019`：各ページには 32767 バイト以下のレコード用とそれより長いレコード用の要求コードがあり、間違えたときのステータスコードはない。
- プログラム作成の手引 3000-3-D51-A0：
  - `UTP017`：排他なしの READ は、トランザクションの状態によって、更新中のブロックを読むことがある（PCBL0043、PROG0146）。
  - `UTP020`：テーブル排他のないテーブルでは、削除したレコードの場所はコミットまで空かない（PROG0156）。テーブル排他のあるテーブルについては何も述べていない（PROG0155）。
  - `UTP021`：グローバルトランザクションの RPC は、すべて同期応答型でなければならない（PROG0151）。
  - `UTP022`：ルート以外のブランチは `U-ROLL` のあともトランザクションの中にある（PCBL0145）。その排他と変更がどうなるかは述べていない。
- システム定義 3000-3-D52-E0、DEFI0104：`dam_update_block` は更新目的で入力したブロックと出力したブロックの合計で、例は異なるブロックのもの（表 3-9）。同じブロックを二度数えるかは述べていない（`UTP015`）。`dam_ex_refer_read=stay` では排他あり参照で入力したブロックも数える。実行は既定の `none` のときのもの。
- 解説 3000-3-D50-D0 の 4.4.2（DESC0135）と運用と操作 3000-3-D53-C0 の `tamcre`（OPER0586）：ハッシュ形式は OpenTP1 の関数で並び、関数は二つある。同じハッシュ値のレコードはリストになる。ツリー形式はキー値の「大小」による。関数（`UTP018`）も、バイトが符号付きかどうか（`UTP023`）も述べていない。
- C言語編 3000-3-D54-B0 の `dc_dam_` と `dc_tam_` の関数：それ以上のことはない。

**ページで決着したもの：**

- STAT の H、I、J、K のどれかが空白でないときは 01612（`UTP014`、廃止）。PCBL0046 のこのコードは「OpenTP1から値が返されるデータ名に設定した値が間違っているか，空白が設定されていません」で、間違った値も、空白を設定していないことも、同じコードである。F と G は数値なので調べない。
- 更新目的、次に参照目的で READ したあとの REWT は 01605 で、WRIT はできる（`UTP016`、廃止）。表 4-1 と 4-3（PROG0143、PROG0147）は「前回呼び出した関数」、つまりそのブロックへの前回の呼び出しで決まり、参照目的の READ の行が排他ありとなしの両方ある。
- ツリー形式のテーブルに対する FNXR、FNXU、VNXR、VNXU は 01729。PCBL0134 はここで矛盾している：
  - 表 2-3 ではツリー形式の NEXT 検索はエラーだが、要求コードの一覧ではこれらに「（ハッシュ，ツリー）」とある。
  - 手引が NEXT 検索を述べているのはハッシュ形式だけで（PROG0153）、C言語編 3000-3-D54-A0 の `dc_tam_read` も「DCTAM_NEXTSRC…（ハッシュ）」である。表に従う。

ウェブの検索、2026-12-26：

- Yahoo! JAPAN、日本語、英語、中国語："OpenTP1 TAM ハッシュ形式 先頭検索 NEXT検索 レコードの順序"、"OpenTP1 dam_update_block 01648 01613 ブロック数"、"OpenTP1 CBLDCDAM READ 更新目的 参照目的 REWT 01605"、"OpenTP1 CBLDCDAM STAT 01612 空白"、"OpenTP1 CBLDCTAM 01763 空きレコード 削除 コミット"、"OpenTP1 トランザクションブランチ U-ROLL DAM 排他 解放"、"OpenTP1 TAM 非応答型RPC 保証"、"OpenTP1 TAM ツリー形式 キー値 大小 比較 符号"、"OpenTP1 dc_tam_read hash next search order of records"、"OpenTP1 TAM 表 哈希 记录 顺序"。見つかったのは上のページ、その古い版（3000-3-D51-50、3000-3-D52-B0、3000-3-D55-50 と -80。開いて同じ内容を確かめた）と、tmphero.org にある古い版の PDF。
- Bing："OpenTP1 CBLDCTAM FNXR NEXT検索 ハッシュ形式 順序"。製品の概要だけで、これらの点はない。
- Google：captcha（ステータス 429）。DuckDuckGo：captcha。どちらも回避していない。

<a id="hitachi-opentp1-xatmi-points"></a>

## 日立 OpenTP1：XATMI と TX

**決着していない。** XATMI と TX のページは、いくつかの呼び出しをステータスを示さずに禁じ、いくつかの応答を定めていない。`UTP024` から `UTP029` の点である（[登録済みの点](../unspecified-behaviour.md#登録済みの点)）。

- COBOL言語編 3000-3-D55-A0 と -B0、PCBL0017、PCBL0163 から PCBL0188、PCBL0206、PCBL0207、PCBL0215：
  - `UTP024`：TX の七つのページは `CBLDCTRN` と併用できないと述べ、`TXCLOSE` と `TXINFORM` のページは述べていない。手引は TX の呼び出し全体について併用を禁じている（下記）。そのステータスはない。
  - `UTP025`：表 4-2 はトランザクション中の `TXOPEN` を許していない（PCBL0163）が、そのページは繰り返しの呼び出しを許している（PCBL0184）。
  - `UTP026`：X_OCTET の `LEN` に 0 は設定できない（PCBL0168、PCBL0174）が、`void` のサービスはそのように呼べる（PCBL0017）。
  - `UTP027`：付録 A.3 は `TPSVCSTART` と `TPRETURN` を `CBLDCRPC` のサービスプログラムでも使えるものに挙げている（PCBL0215）。表 4-2 では、`TPRETURN` は XATMI のサービスプログラムだけのものである。
  - `UTP028`：サービスプログラムが呼ぶプログラムで `TPRETURN` を呼んではならない（PCBL0174）。
  - `UTP029`：`TPEOTYPE` は別の型の応答のもの。データのない応答に型はなく、`TPFAIL` なら別のステータスになるはずである（PCBL0168）。
- プログラム作成の手引 3000-3-D51-A0：OpenTP1 のトランザクション制御の呼び出しと TX の呼び出しは併用せず、どちらか一方に統一する（5.2.3、PROG0197。`UTP024`）。表 5-6 は九つすべてを TX の呼び出しに挙げている。`tpreturn()` のあとの処理の動作は保証しない（5.1.7、PROG0192。`UTP028`）。`dc_rpc_call` が呼ぶ UAP は `tpcall()` を呼べる（PROG0190）。
- システム定義 3000-3-D52-E0 と -D0：`server_type` が "betran" のサーバのサービス関数は、XATMI の関数を使えない（DEFI0138）。
- C言語編 3000-3-D54-B0 の `tpcall`（PRGC0174）、`tpacall`（PRGC0171）、`tpreturn`（PRGC0182）、`tpsend`（PRGC0183）、`tx_open`：同じ規則で、反したときの結果はない。英語版の COBOL言語編 3000-3-D55-30(E)：`LEN` の規則は同じ。
- X/Open：The TX Specification（C504。表 7-1 はトランザクション中の `tx_open` を許す）と The XATMI Specification（C506）。どちらも pubs.opengroup.org（9694999599 と 9694999399）にある。ページの訳の元の文章で、これらの点への答えはない。`reference/` にはない。

**ページの間で食い違うが、決着したもの：**

- トランザクション属性。表 4-2 の注 4 は、`TXBEGIN`、`TXCOMMIT`、`TXROLLBACK` か設定の呼び出しを使う UAP に `atomic_update=Y` を求めている（PCBL0163）。手引は、`TXOPEN` を呼べば `atomic_update` の指定に関係なくトランザクションを開始できると述べている（5.2.2、PROG0196）。`TXOPEN` のある場合とない場合を分けて述べている手引に従う。
- `TPNOTRAN` で、サービスが受け取らない型のとき。`TPCALL` の注 4 は、例外なしにトランザクションをロールバックだけにする（PCBL0168）。`TPNOTRAN` の説明がトランザクションに影響しないとしているのは、起動したサービスの失敗で、ここでは何も起動しない。注 4 に従う。
- XATMI では `trn_expiration_time` を 0 以外にしなければならない（5.1.5、PROG0190）が、オペランドは 0 にもできる。`xatmi-services` のある記述に 0 は書けない。

ウェブの検索、2026-12-27：

- Yahoo! JAPAN："OpenTP1 tx_open トランザクション内 dc_trn_begin 併用 エラー"、"OpenTP1 CBLDCTRN TXBEGIN 併用できません 動作"、"OpenTP1 tpcall X_OCTET 長さ 0 TPEINVAL"、"OpenTP1 TPRETURN サブプログラム 呼び出し TPSVCSTART betran"、"OpenTP1 tpreturn 後の処理 保証しません サービス関数 xatmi_cbl"、"OpenTP1 tpcall TPNOCHANGE TPEOTYPE 応答 データ部なし"、"OpenTP1 XATMI COBOL TPCALL TPRETURN TPSVCSTART example"、"XATMI tpcall TPNOCHANGE NULL reply TPEOTYPE"、"OpenTP1 tx_open tx_begin dc_trn_begin 日立 事务 混用 错误"。
- Google、DuckDuckGo、Bing："OpenTP1 XATMI tpreturn TPSVCSTART betran server_type"。
- 見つかったのは上のページ、tmphero.org、manualzz.com、scribd.com にある古い版の PDF、ほかの製品（Tuxedo、Enduro/X、Fuxedo）のページ。どれも点を決着させない。

<a id="hitachi-opentp1-mcf-points"></a>

## 日立 OpenTP1：TP1/NET/TCP/IP の CBLDCMCF

**定まっていないこと。** TP1/NET/TCP/IP の `CBLDCMCF` のページの一部は、プログラムにデータ値を定めながら、それ以外の値のステータスコードを示しません。`OPEN`、`MAINLOOP`、`CLOSE` の呼び出し順にもステータスコードがありません。`PCBL0030` と `PCBL0031` はサービスプログラムでの一部の呼び出しを禁じながら、そのステータスコードを示しません。これらが点 `UTP006`、`UTP007`、`UTP008`、`UTP030`、`UTP031` です（[登録済みの点](../unspecified-behaviour.md#registered-points)）。

- COBOL 言語編 3000-3-D55-A0 と -B0、PCBL0031、PCBL0077、PCBL0078、PCBL0081、PCBL0082、PCBL0096、PCBL0097：
  - `UTP030`：`CBLDCMCF('CLOSE   ')` はメインプログラムが `OPEN` のあとに 1 回（PCBL0077）、`MAINLOOP` は 1 回（PCBL0081）、`OPEN` は 1 回（PCBL0082）呼び出します。ほかの順序や 2 回目にはステータスコードがありません。
  - `UTP031`：`CLOSE` のデータ名 C は 0（PCBL0077）、`COMMIT` のデータ名 C は LOW-VALUE（PCBL0078）、`TEMPGET` と `TEMPPUT` のデータ名 M7 は `'1'` か `'2'`（PCBL0096、PCBL0097）です。これらのページのステータス表は別のデータ名を挙げ、これらの値のコードを示しません。RECEIVE、SEND、REPLY、TEMPGET、TEMPPUT のページが空白か 0 を求めるほかのデータ名（TCPI0069、TCPI0071、TCPI0073）と、TEMPPUT の 0 でない G も `UTP031` です。
  - `PROG0112`（2）：MHP のサービス関数はトランザクション制御の関数（CBLDCTRN）を呼び出せません。破ったときのステータスコードはなく、`UTP007` に入ります。
- `PCBL0031`：MHP のサービスプログラムにはデータ領域がなく、`CBLDCRPC` の OPEN、CLOSE、`CBLDCADM` の COMPLETE、`CBLDCRSV` の MAINLOOP、`CBLDCMCF` の OPEN、CLOSE、MAINLOOP を呼び出せません（`UTP006`、`UTP007`、`UTP008`）。破ったときのステータスコードはなく、ページはパラメタがある形を述べていません。
- プロトコル TP1/NET/TCP/IP編 3000-3-D70-50、TCPI0068 から TCPI0086：呼び出しの形式とそのステータスコード。上の規則のコードはありません。
- ウェブ検索、2026-12-28：
  - Yahoo! JAPAN：「OpenTP1 CBLDCMCF MAINLOOP 2回以上 エラー」「OpenTP1 CBLDCMCF CLOSE データ名C」「OpenTP1 CBLDCMCF TEMPGET M7」。結果は itpfdoc.hitachi.co.jp の上のページで、別のコードを示しません。ほかの出典も答えていません。

<a id="invalid-zoned-search-terms"></a>

## IBM と Micro Focus：文字が数字でない数

IBM と Micro Focus がそのような数をどう扱うかを、2026-12-17 にウェブで調べた検索語。見つかったこと：[compatibility.md](../dialects/compatibility/execution.md#文字が数字でない数)。

- "Enterprise COBOL zoned decimal invalid zone ignored arithmetic PACK S0C7 only digit nibble"
- "Micro Focus COBOL NOCHECKNUM invalid numeric data zoned decimal behavior spaces treated as zero"
- "Enterprise COBOL ZONEDATA option zone bits ignored PACK instruction invalid zone migration V4 V5"
- "z/Architecture Principles of Operation PACK zone fields ignored not checked for valid codes"
- "Micro Focus COBOL incompatible data numeric display item non-numeric characters result undefined 163"
- "Visual COBOL CHECKNUM directive invalid numeric data default behavior without CHECKNUM spaces in PIC 9 field"
- "F run-time switch CHECKNUM intermediate code invalid numeric data 163 rocketsoftware"
- "Micro Focus COBOL native code numeric display invalid data zone ignored arithmetic gnt space x"20" treated as zero without SPZERO"
- "Enterprise COBOL zoned decimal X'40' space arithmetic S0C7 or not zone ignored ADD MOVE PIC 9 spaces data exception"

<a id="ibm-rest-of-area"></a>

## IBM：READ の後のレコード領域の残り

`READ` がレコード領域より短いレコードを返した後、領域の残りのバイトに何が入るかは、IBM のマニュアルにもサポートページにも書かれていない。触れているものはすべて未定義（undefined）としており、1983 年の OS/VS COBOL から Enterprise COBOL 6.4 まで変わらない。したがって `run.files.rest-of-area = "undefined"` はそのまま。2026-12-22 に調査（T0107）。

決定：これらのバイトを使うプログラムは引き続き拒否する。範囲を広げた調査と下の 14 本の NIST プログラムの確認の後、2026-12-22 にユーザーがそう決めた。どのプログラムも、これらのバイトで PASS か FAIL を決めてはいない。

- ANSI X3.23-1985、READ の一般規則 13（p. VII-47）。
- ISO/IEC FCD 1989:2001、B.2 の 39（p. 701）と、ISO/IEC CD 1.2 1989:20xx（2009）、A.2 の 42（p. 728）：明示的に未定義。

マニュアルの記述（各版の Language Reference の READ に同じ文がある）：

| マニュアル | ページ | 記述 |
| --- | --- | --- |
| IBM VS COBOL for OS/VS、GC26-3857-3（1983） | p. 148 | "only those data items within the range of the current record are replaced; data items stored beyond that range are undefined" |
| COBOL for VSE/ESA 1.1 Language Reference、SC26-8073-02 | p. 295 | 同上 |
| COBOL for OS/390 & VM 2.2 Language Reference、SC26-9046-04 | p. 344 | 同上 |
| Enterprise COBOL 3.2、SC27-1408-01；3.4、SC27-1408-03；4.1、SC23-8528-00；4.2、SC23-8528-01 | pp. 351、402、415、424 | 同上（"Multiple record processing"） |
| Enterprise COBOL 5.2、6.1、6.2、6.3 | pp. 404、359、379、401 | 同上、さらに "When a shorter record is read, the content of the remaining record area is undefined" |
| Enterprise COBOL 6.4、SC27-8713-03 | p. 426 | 同上、最後の 10 バイトが "?" の例つき："The "?" characters are undefined characters in input area" |
| Enterprise COBOL 6.4、SC27-8713-03 | p. 429、"READ statement notes" | "the portion of the record area that is to the right of the last valid character read is undefined"；READ が失敗した後は "the contents of the associated record area ... are undefined" |
| COBOL/400 V3R0M5 Reference；ILE COBOL 7.3 Language Reference、SC09-2539-09 | pp. 328、384 | OS/VS COBOL と同じ |

同じことを述べている他の IBM 資料：

- Enterprise COBOL 6.4 Programming Guide、SC27-8714-03、"VLR"（p. 423）：同じ文。VLR(STANDARD) ではプログラムは "can add code to test for FS=04 to avoid accessing undefined data in a record"。
- 同じガイドの "Optimizing buffer and device space"（p. 10）：ファイルが EXTERNAL でも SAME RECORD AREA の中でもなく、AWO でコンパイルされていなければ "the data in the record area is not guaranteed to be accessible by the program (storage undefined)"。
- Enterprise COBOL 6.4 Migration Guide、GC27-8715-03、"Variable length records - wrong length READ"（p. 204）：1985 年規格を引用し（"the portion of the record area which is to the right of the last valid character read is undefined"）、VS COBOL II、COBOL/370、COBOL for MVS & VM はこの論理（状態 04）を実装していた（特定の APAR 修正を適用したものを除く）と述べる。
- 技術情報 swg21242182 "ABEND0C4 When MOVING Fixed Area from FD After READ of Variable-Length Record"（Enterprise COBOL 3.4 から 4.2、COBOL for OS/390 & VM、COBOL for VSE/ESA）：公開されているのは要約だけで、残りは IBM のログインが必要。
- 技術情報 swg21515326 "Excess CPU Usage When Using READ ... INTO on Variable-Block (VB) QSAM Files"：`READ ... INTO` は読んだレコードを "from the file buffer to the work area. Then the remainder of the work area is padded with blanks"。これは INTO の項目の話でレコード領域ではなく、Cobaltite の動作と一致する。
- 唯一の例外は行順次ファイルで、空白になる（Programming Guide 6.4 第 11 章 "Reading records from line-sequential files"；規則に反映済み）。

調べたが見つからなかったもの：

- `reference/ibm`：すべての Language Reference と Programming Guide（4.2 から 6.4）、6.4 Migration Guide、COBOL/400、ILE COBOL：どれも "undefined" のみ。
- publibfp.dhe.ibm.com：`igy3lr10.pdf`（3.2）、`igy3lr30.pdf`（3.4）、`igy3lr40.pdf`（4.1）、`igylr205.pdf`、`igypg205.pdf`、`igymg202.pdf`（COBOL for OS/390 & VM 2.2）を取得（HTTP 200）；public.dhe.ibm.com `s390/zos/vse/pdf3/manuals/sc268073.pdf` と `sc268072.pdf`（COBOL for VSE/ESA）："undefined" のみで、ガイドはレコード領域の残りに触れていない。
- bitsavers（mirrorservice.org）`pdf/ibm/370/OS_VS/cobol/`：GC26-3857-3 を取得。このフォルダーに VS COBOL II と COBOL for MVS & VM のマニュアルはない。`pdf/ibm/370/DOS_VS/cobol/` は DOS/VS COBOL の本だけ。
- VS COBOL II Application Programming Language Reference（GC26-4047）と COBOL for MVS & VM Language Reference（SC26-4769）：IBM のサーバーにも bitsavers にもない。SC26-4769-04 は Scribd へのアップロードしかなく、プログラムでは取得できない。
- IBM Support：APAR PH17873（SAME RECORD AREA の中の可変長ソートレコードが 4 バイトずれる）は不具合の話で、領域の残りとは関係ない。"COBOL for OS/390 & VM documentation library" のページから上記の PDF のリンクを得た。
- Wayback Machine：`web.archive.org/web/2012/http://www-01.ibm.com/support/docview.wss?uid=swg21242182` と `www-1` のホストは 404、`www.ibm.com` のものは IBM のログインページへ転送、CDX 検索は "Temporarily Offline"。
- Web 検索："VS COBOL II" "Application Programming Language Reference" GC26-4047；"COBOL for MVS & VM" "Language Reference" SC26-4769；IBM Enterprise COBOL READ variable-length record shorter remaining bytes record area technote。

### 範囲を広げた調査（T0129）

COBOL のマニュアルの外にも、これらのバイトを定める資料はない。規格はこれを明示的に未定義（explicitly undefined）とし、処理系定義（implementor-defined）とはしていないので、IBM が文書化する必要はない。QSAM と VSAM はレコードを移すか、バッファー内のレコードを指すだけである。これらのバイトに触れる 14 本の CCVS85 プログラムも、どれもそれで PASS か FAIL を決めてはいない。`run.files.rest-of-area = "undefined"` はそのまま（上の決定）。2026-12-22 に英語、日本語、ドイツ語、フランス語、中国語で調査（T0129）。

規格：

- ANSI X3.23-1985（FIPS PUB 21-2）、Sequential I-O、READ、一般規則 13（p. VII-47）："the portion of the record area which is to the right of the last valid character read is undefined"（スキャンの読み取りでは "to be right"）。
- 同じ規格の "Undefined Language Element List" の (14)（p. XVII-97）："The contents of any data items which lie beyond the range of the current data record are undefined at the completion of the execution of the READ statement." これが指すのは READ の一般規則 6（p. VII-45：複数のレコード記述が一つの領域を共有する）で、規則 13 ではない。1985 年の一覧に規則 13 を引く項目はない。1.6 節（p. I-9）：そうした状況を許すプログラムも "may nevertheless be a conforming program, although the resultant execution is not defined by Standard COBOL"。
- ISO/IEC FCD 1989:2001、14.10.29 READ の一般規則 13（p. 504）と、B.2 "Undefined language element list" の 39（p. 701）。この項目は一般規則 13 を直接引いている。処理系が文書化すべき B.1（implementor-defined の一覧）にはない。
- ISO/IEC 1989:20xx CD 1.2（2009 年、2014 年版の草案）、14.9.29 READ の一般規則 13（p. 535）と A.2 の 42（p. 728）。この項目は一般規則 13 を直接引いている。A.1 にはない。3.4 節（p. 7）："the resultant execution is not defined by standard COBOL"。
- ISO/IEC 1989:2014 と 2023：ここにあるのは見本（目次）だけで、本文は ISO の販売品。

CCVS85 自身：IBM の規則でこれらのバイトを使う 14 本のプログラムは、どれもそれで PASS か FAIL を決めてはいない。使われるのは、情報テスト、比較されないコピー、より短い項目への MOVE、どちらの状態でも合格とするテストの `REWRITE` のいずれかである。2026-12-22 に `../koopa/testsuite/cobol85` で確認。数字は `.CBL` ファイルの行番号。

| プログラム | これらのバイトが PASS/FAIL を決めるか | 行 |
| --- | --- | --- |
| SQ107A | いいえ：情報テスト。`IF SQ-VS7-RECNO` は注記 "MAXIMUM RECORD SIZE WRITTEN" か "NO DEFINITE CONCLUSION POSSIBLE" を選ぶだけ | 節 637–703；IF 649、669、691 |
| SQ218A | いいえ：同じ情報節（`SQ-VS6-RECNO`）。0001 節は短いレコードの先頭 120 バイトしか見ない（489–496） | 628–694；IF 640、660、682 |
| SQ219A | いいえ：同上 | 631–697；IF 643、663、685 |
| SQ220A | いいえ：同上（`SQ-VS7-RECNO`） | 649–715；IF 661、681、703 |
| SQ221A | いいえ：同上 | 646–712；IF 658、678、700 |
| SQ222A | いいえ：同上 | 630–696；IF 642、662、684 |
| SQ223A | いいえ：同上 | 640–706；IF 652、672、694 |
| SQ224A | いいえ：コピーだけ。READ のたびに `MOVE SQ-VS7R1-FIRST TO VAR-RECORD-18-2048` が 2048 文字すべてを写す。テストが比べるのは `RECORD-LENGTH` と件数だけ（490）。コピーは `READ ... INTO`（504）で上書きされ、比較されない | 484–493、504 |
| IX105A | いいえ：情報テスト。短いレコード KEY00010、KEY00100、KEY00071 の後、`IF REC-NUMBER-1B/2B/3B` は COMPUTED-A と SHORT-SW を設定するだけで、注記は "INFO ONLY-SEE PROGRAM"。SHORT-SW は文言を選ぶだけ（579–581、717–721、860–864）。PASS のテストは長いレコードを読む（574、712、802、855） | 536–552、676–692、819–835 |
| RL106A | いいえ：情報テスト。短いレコード 10、5、6、2 の後、`IF REC-NUMBER-4B/5B/6B` は COMPUTED-A を "FIXED LENGTH RECORDS" にするだけ。PASS のテストは長いレコード 7 と 12 を読む（755、804） | 570–587、660–691、769–791 |
| IX217A | いいえ：コピーだけ。短いレコード 26–50（200 文字）の後の `MOVE IX-VS1R1-F-G-240 TO FILE-RECORD-INFO (1)` で、201–240 バイト目が ALTERNATE-KEY2 と FILLER に入る。テストが比べるのは `XRECORD-NUMBER` だけ（662、672） | 655–675 |
| IX121A | いいえ：書き出すだけ。240 文字のレコードを 5 回 READ した後、`REWRITE IX-VS2R1-F-G-280` が 280 文字を書き、そのうち 241–280 は一度も設定されていない。テストは状態 00 でも 44 でも合格（743–746）で、ファイルはその後読まれない | 734–756 |
| RL207A | いいえ：より短い項目への MOVE。レコード 1–10 は 120 文字（RL206A 407–418）で、`MOVE RL-FD1R1-F-G-140 TO FILE-RECORD-INFO-P1-120 (1)` はその分しか使わない。より長い MOVE（701、747、793、856、919）が読むレコードは少なくとも同じ長さ。948–1062 には到達しない（947 で CCVS-EXIT へ飛ぶ）。[compatibility.md](../dialects/compatibility/README.md) の MOVE の規則以降は実行される | 444、521、657 |
| RL209A | いいえ：より短い項目への MOVE。レコード 1–250 は 120 文字。テストは `XRECORD-NUMBER` を比べる（448）。MOVE の規則以降は実行される | 438 |

したがって 12 本は引き続き拒否され、RL207A と RL209A は実行される。

SQ224A がレコード領域の残りを使う理由：レコードを最大の長さの項目一つ `SQ-VS7R1-FIRST PIC X(2048)`（74 行目）で記述し、読むときはその項目全体を作業用のコピーへ MOVE する。437 行目の書き出しの逆である。`MOVE` は送り出し側の全文字を取るので、最初の 18 文字のレコードでは、READ が与えていない 2030 バイトを取る。

情報テストが問うもの：短いレコードを書いたとき、処理系がレコード領域全体を書くかどうか。SQ107A は節の中でそう述べている（"THIS SECTION CHECKS IF THE ENTIRE RECORD AREA IS WRITTEN ON THE MASS STORAGE DEVICE WHEN A SHORT RECORD IS WRITTEN"）。バイトがあれば RL106A は "FIXED LENGTH RECORDS"、IX105A は "LONG RECORD CREATED" を印字する。どちらの結果も受け入れられる。

- CCVS85 User Guide 2.0 版（1986 年、NTIS PB89151310、161 ページ）：National Technical Reports Library には要約しかなく、本文はない。

COBOL の下のデータ管理（z/OS DFSMS）：

- z/OS 2.1 DFSMS Using Data Sets、SC23-6855-02、第 21 章 "Queued Access Method"（p. 348）："Move Mode. The system moves the record from a system input buffer to your work area"；"Locate Mode. The system does not move the record. Instead, the access method macro places the address of the next input or output buffer in register 1." p. 352："the record address returned from the most recent GET macro remains valid until you issue the next GET"。短いレコードの後ろのバイトには触れていない。
- z/OS 2.1 DFSMS Macro Instructions for Data Sets、SC23-6852-01、GENCB--RPL の AREA（p. 46）："a work area to and from which VSAM moves a data record"（OPTCD=MVE）、OPTCD=LOC では "the address of a data record within the I/O buffer"。作業域の残りには触れていない。
- COBOL がどちらを使うか：COBOL for OS/390 & VM 2.2 Programming Guide（SC26-9049-05、p. 12）と Enterprise COBOL 4.2 Programming Guide（p. 13）："The APPLY-WRITE ONLY clause can cause input files to use a record area rather than process the data in the buffer." 6.4 のガイド（p. 10、上述）も同じで、SYSADATA の記号レコードには "Locate mode" フラグがある（Table 139、p. 935）。したがって入力ファイルは通常バッファー内で処理される。短いレコードの後ろのバイトがバッファーのその位置にあるものになるというのは、6.4 のガイドの "storage undefined" からの私たちの推論であり、そう述べたマニュアルはなく、これらのバイトを記述した文書もない。
- Enterprise COBOL 6.4 Performance Tuning Guide、SC27-9202-02（"AWO" p. 16、"Using QSAM files" p. 57、"QSAM buffers"）：速度とバッファーの位置の話だけ。
- Enterprise COBOL 6.4 Programming Guide の "File-definition (FD) storage"（p. 592）：プログラムを呼ぶたびに FD のストレージは "is allocated and available in its last-used state"。呼び出しの話で、READ の話ではない。

Language Environment：

- Enterprise COBOL 6.4 Programming Guide の "Location of data areas"（p. 41）：RENT プログラムの FD レコード領域をどこに割り当てるかは DATA オプションと HEAP 実行時オプションで決まる。位置の話だけ。
- LE の STORAGE 実行時オプション（z/OS LE Programming Reference、`ceea500/clstora.htm`、検索で発見。ibm.com/docs は curl に 403 を返す）は、ヒープの割り当て時や解放時の値を決める。Migration Guide 6.4 は、場合によって（スパンレコードのファイル）WORKING-STORAGE を初期化できないと述べる。どちらも READ には触れていない。

同じ IBM マニュアルの他の言語版（IBM Docs 6.4、`rlpsreada.html` と `rlpsreade.html` を WebFetch で読んだ。PDF の `ibm.com/docs/{ja,de,fr,zh}/SS6SG3_6.4.0/pdf/lrmvs.pdf` は 403）：

- 日本語："短いレコードが読み取られると、残りのレコード域の内容は未定義になります。" 日本語の PDF も同じ：Enterprise COBOL 6.1 言語解説書、SC43-3031-04（publibfp `c4330314.pdf`）、pp. 450、451、454；Enterprise COBOL 3.1 言語解説書、SC88-9117-00（`c8891170.pdf`）、p. 372："この範囲を超えて格納されているデータ項目は定義されていません。"
- ドイツ語："Datenelemente, die außerhalb dieses Bereichs gespeichert sind, sind nicht definiert."；"Das "?" Zeichen sind nicht definierte Zeichen im Eingabebereich."；READ の注意事項："der Teil des Satzbereichs, der sich rechts vom letzten gültigen gelesenen Zeichen befindet, nicht definiert"。
- フランス語："la partie de la zone d'enregistrement située à droite du dernier caractère valide lu n'est pas définie."；"Le "?" sont des caractères non définis dans la zone de saisie."
- 中国語："读取较短的记录时，未定义其余记录区域的内容。"；"如果读取的当前记录的长度小于 file-name-1的记录描述条目指定的最小大小，那么未定义上次读取的有效字符右边的记录区域部分。"

APAR とその他の IBM のページ（どれも不具合か別の話題）：

- APAR PI95094（Enterprise COBOL 6.2、2018 年）："Extraneous garbage characters are seen in the output after a READ INTO of a variable length file"。INTO の項目が最大レコードより長い場合の、INTO の埋め方に関するコンパイラーの不具合で、修正済み。レコード領域の話ではない。
- APAR PH08300 と PH19230（6.2、6.3）：SAME RECORD AREA の中の可変長ソートレコードが 4 バイトずれる。PH60896（6.4）：可変長ソートファイルの RETURN で予期しない文字が出る。いずれも不具合。
- APAR PI63286（V5）：PIC X(1) の連絡節項目を越えた参照。ファイルの話ではない。
- IBM Ideas COBOLVUE-I-60：V5.1 は長さの合わない読み取りに状態 04 を返す。互換スイッチは 5.1.1 の 2014 年 9 月の PTF で提供済み。内容には触れていない。
- COBOL Set for AIX Programming Guide（SC26-8423-03）と日本語の COBOL for AIX 3.1 プログラミング・ガイド（SC88-5744-00）：該当なし。

フォーラム（手がかりとしてのみ）：

- IBM-MAIN（listserv.ua.edu）：アーカイブの検索にはログインが必要。
- Broadcom のナレッジ記事 53830（Easytrieve で、IBM COBOL ではない）：バッファーはクリアされないので、短いレコードでは前のレコードのバイトが見える。他社製品なので IBM COBOL の証拠にはならない。
- 検索で見つかった tek-tips と community.ibm.com のスレッド：IBM の文書は引用されていない。

Web 検索：DFSMS Using Data Sets QSAM GET move mode locate mode "work area" variable-length record；Enterprise COBOL 言語解説書 READ ステートメント 短いレコード 残りのレコード域 未定義；"Mehrere Sätze verarbeiten" OR "Satzbereich" READ Enterprise COBOL "nicht definiert"；ibm.com/docs cobol-zos 6.4 "Multiple record processing" "undefined characters in input area"；IBM-MAIN COBOL READ variable length record short record "record area" garbage locate mode buffer；Language Environment STORAGE heap_alloc_value COBOL FD record area；"COBOL for AIX" OR "COBOL for Linux on x86" Language Reference READ "remaining record area"；"VS COBOL II" "Application Programming Guide" SC26-4045（見つからず）；CCVS85 "NO DEFINITE CONCLUSION POSSIBLE" user guide。

`reference/ibm/` に保存（README と SHA256SUMS への登録は別タスク）：`zos-2.1-dfsms-using-data-sets-sc23-6855-02.pdf`（publibfp `dgt3d402.pdf`）、`zos-2.1-dfsms-macro-instructions-for-data-sets-sc23-6852-01.pdf`（publibz `dgt3d501.pdf`）、`enterprise-cobol-6.1-language-reference-ja-sc43-3031-04.pdf`、`enterprise-cobol-3.1-language-reference-ja-sc88-9117-00.pdf`、`enterprise-cobol-6.4-performance-tuning-guide-sc27-9202-02.pdf`（`igy6tg40.pdf`）、および `support/apar-PI95094.html`、`apar-PH19230.html`、`apar-PH08300.html`、`apar-PH60896.html`。

<a id="xml-json-registry"></a>

## XML と JSON：登録簿の点

IBM の XML のページは、`DECIMAL-POINT IS COMMA` のとき `XML GENERATE` がどの小数点を書くかを示していないので、小数のある数値は拒否のままです（`UXJ010`）。結論：[unspecified-behaviour.md](../unspecified-behaviour.md#登録済みの点)。

調べたところ（2026-12-24）：

- Enterprise COBOL 6.4 の Language Reference（`reference/ibm/enterprise-cobol-6.4-language-reference.pdf`）：`XML GENERATE` とその「Operation of XML GENERATE」（479–488 ページ）はこの句に触れていません。`JSON GENERATE` は、小数点は「regardless of whether the DECIMAL-POINT IS COMMA clause is specified」ピリオドだとしています。
- Enterprise COBOL 6.4 の Programming Guide：第 38 章「Producing XML output」（663–676 ページ）は、この句にも小数のコンマにも触れていません。

この領域のほかの点は、記録済みの検索によります：[XML の四つの未解決点](micro-focus.md#mf-xml-four-points)、および [compatibility.md](../dialects/compatibility/execution.md#xml-と-json) の「XML と JSON」「Micro Focus の JSON」「Micro Focus の XML」の節。

- [探した記録：Pro\*COBOL、OpenESQL、COBSQL、T-SQL](sql.md)
- [探した記録：PL/SQL](plsql.md)
- [探した記録：CICS、IMS、IBM MQ](cics-mq.md)

<a id="nist-suite-and-copybooks-licence"></a>
## ライセンス：NIST COBOL 85 テストスイートと組み込みのコピーブック

2026-12-22 に調べました（台帳 T0111）。資料が何を述べているかの記録であり、法的助言ではありません。

**NIST COBOL 85 テストスイート（CCVS85、`newcob.val`）は米国政府の著作物ではなく、そのライセンスは見つかりませんでした。** NIST は作者を英国の National Computing Centre としており、プログラム自体が「COPY - NOT FOR DISTRIBUTION」と印字し、配布しているどこも条件を示していません。したがってリポジトリにはスイートのプログラムを一つも置きません。テストは GnuCOBOL や GCC と同じく、テスト時にスイートから `NC215A.CBL` と `SQ101M.CBL` を読みます（`crates/cobaltite-cobol/tests/golden.rs` の `nist_programs_match_java`）。`crates/cobaltite-cobol/tests/licence.rs` がテストデータに含まれていないことを確認します。

- NIST、「COBOL Test Suites」、`http://www.itl.nist.gov/div897/ctg/cobol_form.htm`（Wayback の保存、1997-06-16 から 2023-05-31）：「The COBOL85 test suite is a product of the National Computing Centre, UK.」ページにはライセンスも著作権表示もありません。1997 年はダウンロードの前に氏名、電子メールアドレス、所属を求めていました。1999 年から 2023 年までは `newcob.val.Z`（4417 KB、5/27/99）に直接リンクしていました。2026-12-22 にはこのページも `suites/newcob.val.Z` も `https://www.nist.gov/itl` にリダイレクトされます。
- 17 U.S.C. 101 と 105（law.cornell.edu）：「Copyright protection under this title is not available for any work of the United States Government」。その著作物とは「prepared by an officer or employee of the United States Government as part of that person's official duties」のものです。National Computing Centre はそのどちらでもありません。
- NIST、「Copyright, Fair Use, and Licensing Statements for SRD, Data, Software, and Technical Series Publications」（2026-11-05 更新）：「The software developed by NIST employees is not subject to copyright protection within the United States」、「Some works published by NIST may have been written by third parties and may be subject to copyright protection.」
- NTIS の記録 PB89151310、「COBOL 85 Compiler Validation System (CCVS 85) User Guide (Version 2.0)」、1986：団体著者はマンチェスターの National Computing Centre Ltd. と Falls Church の Office of Software Development and Information Technology（GSA）です。スイート自体はテープ PB89-151260 として販売されていました。記録に条件はありません。
- GnuCOBOL がミラーしているスイート（`https://gnucobol.sourceforge.io/files/newcob.val.tar.gz`、2016-04-22 の `newcob.val`、先頭行「CCVS85 VERSION 4.0 01 OCT 1992」）：
  - プログラムの見出し行は「CCVS85 4.2 COPY - NOT FOR DISTRIBUTION」（`CCVS-H-2A` の三つの FILLER）、「FOR OFFICIAL USE ONLY」、「COPYRIGHT 1985」（一部は「COPYRIGHT 1985,1986」）です。`NC215A.CBL`（146 行目から 171 行目）と `SQ101M.CBL`（357 行目から 380 行目）にも同じ行があります。
  - 通信とデバッグのモジュールのプログラムは「CCVS74 NCC COPY, NOT FOR DISTRIBUTION.」と書いています。
  - 著作権者を示す行も、ライセンスを与える行もありません。
- GnuCOBOL 3.2 はスイートを同梱していません。`tests/cobol85/README` と `Makefile.am` は `URL_NEWCOB_Z = https://www.itl.nist.gov/div897/ctg/suites/newcob.val.Z` または `URL_NEWCOB_TAR_GZ = https://gnucobol.sourceforge.io/files/newcob.val.tar.gz` からダウンロードします。Debian のソースパッケージ `gnucobol3` 3.2-4（sources.debian.org）の `tests/cobol85` にも `newcob.val` はありません。
- GCC のメーリングリスト：
  - Tim Josling、2003-05-06、gcc リスト：「While they have given permission to use the suite freely, it is not public domain, nor copyright FSF.」Geoff Keating の返答：「It would depend on the exact license.」
  - James K. Lowden、2025-02-04、gcc-patches、「Re: The COBOL front end, in 8 notes + toplevel patch」：「The code has neither license nor copyright notice.」また CCVS のユーザーガイドには「Copyright 1993 The National Computing Centre Limited All rights reserved」とあり、「CCVS funding came from the US government」とも述べています。
  - Richard Biener（2025-04-07 に Simon Sobisch が引用）：テストハーネス「plus a contrib/download_cobol_nist script that downloads the NIST file」。つまりツリーに写しを置くのではなく、テスト時にダウンロードします。
- Koopa（`../koopa`、2009 年の BSD ライセンス）。`README.md`：「a COBOL85 test suite by the National Computing Centre, UK ... The licensing is unclear, but the code is offered publicly at the above site.」`testsuite/cobol85/README.txt`：「I am unsure of the license, but it seems to be in the public domain.」Cobaltite の NIST テストはテスト時にこのフォルダからスイートを読みます。
- NIST VPL の 1997-10-17 の通知（`vpl/newvplnotice.htm`、Wayback）：「All ITL developed conformance testing material is available without charge. Anyone may freely use this material to conduct their own testing.」これは ITL 自身が開発した資料についてであり、NIST が NCC の製品としている CCVS85 には及びません。
- 現在の権利者は不明です。National Computing Centre の商業部門は 1999 年に NCC Group になりました。残りは管理手続に入り、新しい会社が The National Computing Centre Limited（Companies House 04225835）と改名してその資産を取得しました。CCVS85 の著作権が誰にあるかを述べる資料はありません。

見つからなかったもの：

- NIST、NTIS、National Computing Centre またはその後継者によるライセンス、許諾、パブリックドメインの表明。CCVS85 のユーザーガイド自体（NTIS PB89151310）はオンラインで入手できず、Web 検索でも見つかりませんでした。
- Wayback 上の `cobol_form.htm` の周辺ページ（`vpl/intro.htm`、`vpl/language.htm`、`vpl/vplnotic.htm`）は COBOL スイートの条件に触れていません。`language.htm` は写しが「can be downloaded」と言うだけです。

**組み込みのコピーブック 44 個のうち、7 個は Cobaltite 自身の文章、1 個は Apache License 2.0、36 個はベンダーが印刷した宣言を写したものです。この 36 個のライセンスは見つかりませんでした。** 各ファイルの先頭に出典が書いてあります（`crates/cobaltite-copybooks/builtin`）。

- 事実から書いた自身の文章。マニュアルにあるのは名前で、順序と値は他のページから導きました：
  - `cics/DFHAID.cpy` と `cics/DFHBMSCA.cpy`：名前は CICS TS、値は 3270 Data Stream Programmer's Reference から。
  - `le/CEEIGZCT.cpy` と `le/IGZIGZCT.cpy`：条件トークンを Language Environment Run-Time Messages（SA22-7566）の番号と Programming Guide（SA22-7561）の形式から計算。
  - `mfunit/mfunit.cpy` と `mfunit/mfunit_prototypes.cpy`：先頭に挙げた Visual COBOL 11.0 のページをもとに作成。
  - `xopen/TPRETURN.cpy`：`TPRETURN` のページが述べている `CALL` と `EXIT PROGRAM`（PCBL0174）。
  - この 7 個をプロジェクトのライセンス（BSD-3-Clause）で公開する妨げは見つかりませんでした。ただし名前は IBM の一覧（CICS、Language Environment）、Micro Focus のページ、XATMI の仕様から取っており、導いたのは値と順序だけです。したがってその位置付けは、下の写した宣言と同じ未解決の法律問題に含まれます。
- Apache License 2.0：`mq/CMQV.cpy`、`mq-mqi-nodejs` の値（`lib/mqidefs_*.js`、「Copyright (c) IBM Corporation 1993,2026」）。
  - 条件は満たしています：ライセンスの写し（`builtin/mq/LICENSE-APACHE`）、著作権行、「Changed: turned into COBOL, and without the constants for PCF」という変更の表示。
  - そのリポジトリに `NOTICE` ファイルはないので（GitHub API、2026-12-22）、第 4(d) 項は当てはまりません。
  - このファイルがあるため、crate の `license` フィールドは `BSD-3-Clause AND Apache-2.0` です（`crates/cobaltite-copybooks/tests/licence.rs` が確認します）。
- ベンダーが印刷した宣言の写し（「As in …」、「Written after figure …」）：
  - `oracle/`（5 個）：Pro\*COBOL Developer's Guide の図 8-2 と 8-3。その前付け（Programmer's Guide 23）：「Except as expressly permitted in your license agreement or allowed by law, you may not use, copy, reproduce, translate, broadcast, modify, license, transmit, distribute, exhibit, perform, publish, or display any part, in any form, or by any means.」
  - `db2/`（2 個）：Db2 for z/OS SQL Reference の「The included SQLCA」と「The included SQLDA」。
  - `hirdb/`（5 個）：HiRDB Version 10 UAP Development Guide の付録 A.2、B.2、E.2。
  - `openesql/SQLCA.cpy`：Visual COBOL 11.0 のページ HRDBRHESQL15。
  - `dialog-character/`（2 個）：Net Express 3.0 の Dialog System マニュアルの 10.1.1.4 節。
  - `dialog/DS-CNTRL.MF`：Micro Focus 自身の `ds-cntrl.mf`（Dialog System 2）のデータ項目。ある学生が COBOL のニュースグループに投稿した展開済みリスト（`reference/README.md`、`ds-cntrl-listing.html`）から取ったものです。名前、PICTURE、値、順序はそのリストと同じで、注記行は Cobaltite のものです。
  - `mq/`（14 個、`CMQV.cpy` 以外）：IBM MQ Application Programming Reference にある MQDLH、MQGMO、MQMD、MQOD、MQPMO、MQTM、MQTMC2 の COBOL 宣言。
  - `xopen/`（6 個、`TPRETURN.cpy` 以外）：X/Open XATMI と TX の仕様の TPINTRO と TXINTRO。
  - 条件を読んだマニュアルのどれも、その宣言を複製・再配布する権利を与えていません（下記）。相互運用のためにプログラムが合わせなければならないレコード配置が保護されうるかは法律問題で、マニュアルは答えておらず、この調査でも答えられません。

見つからなかったもの：

- Oracle、IBM、Hitachi、Micro Focus（Rocket Software）、The Open Group が印刷した宣言についてのライセンスや許諾。読んだ条件：
  - Oracle：Pro\*COBOL Programmer's Guide 23 の前付け（上に引用）と Pro\*COBOL Supplement 1.8（A42524-1）の前付け：「provided under a license agreement containing restrictions on use and disclosure and is also protected by copyright law」。
  - IBM：CICS TS 5.3 Application Programming Reference SC34-7402-00 には「© Copyright IBM Corporation 1989, 2015. US Government Users Restricted Rights - Use, duplication or disclosure restricted by GSA ADP Schedule Contract with IBM Corp.」とあり、複製の許諾はありません。
  - Micro Focus：`reference/micro-focus/net-express-3.0` の Net Express 3.0 のページ：「Copyright © 1998 Micro Focus Limited. All rights reserved.」
  - X/Open：pubs.opengroup.org にある The TX Specification（C504、1995 年 4 月）と The XATMI Specification（C506、1995 年 11 月）、それぞれの ii ページ："All rights reserved. No part of this publication may be reproduced, stored in a retrieval system, or transmitted, in any form or by any means, … without the prior permission of the copyright owners." どちらも `reference/` にありません。
  - 条件を読んでいないもの：HiRDB UAP Development Guide。`reference/` にありません。

<a id="characters-across-the-end-of-an-area"></a>

## 桁の中で領域の終わりをまたぐ文字、バイト数の分からない文字、UTF-16

2026-12-22 に確認（作業台帳 T0169）。固定形式や可変形式の領域の終わりをまたぐ文字をコンパイラーがどの領域に入れるかも、UTF-16 での桁が何かも、述べるマニュアルはありません。そのため、こうした行を持つプログラムは実行しません（[input.md](../using/input/README.md#ソースのエンコーディング)）。

- **Micro Focus：記述なし。** 6|7、7|8、72|73 をまたぐ文字、そこでのバイト数の分からない文字、UTF-16 のソースの桁については何も述べていません。ページが述べているのは次のことだけです：
  - DBCS 文字は 2 バイト、2 文字位置です：「250 single-byte or 125 double-byte characters」（Server Express 4.0 SP2 `lhintr.htm`、Visual COBOL 11.0 Variable Format `ErOIdWdzdhiEX9h8JCbgXw`）、「All Double Byte Character Set (DBCS) symbols are two bytes (two characters) long」（COBCH1008、`kqb1742953214043`）。
  - 「It is the programmer's responsibility to ensure that the two halves of a DBCS code do not get separated」。データとリテラルについてです（Server Express 4.0 SP2 `lhdbcs01.htm`、`lhedbc01.htm`、Enterprise Developer 2.1 `HRLHLHDBCS01S011`、`HRLHLHDBCS01S015`、Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語版 `HRLHLHDBCS01S015`）。
  - DBCS リテラルと N リテラルは「cannot be continued across lines」（Enterprise Developer 2.1 `HRLHLHDBCS01S013`、`HRLHLHDBCS01S012`、Server Express 4.0 SP2 `lhdbcs01.htm`）。
  - COBCH0570（`qfg1742953180060`）：「You do not have sufficient space in area B for SO/SI characters to be inserted for the DBCS items」。B 領域は 72 桁目までバイトで数えます。それをまたぐ文字については何もありません。
  - COBCH1001（`soh1742953213426`）：コンパイラーが解釈できない 7 桁目の文字は空白とみなします。これは 1 文字全体の話で、半分の文字の話ではないので、またぐ文字を受け付ける根拠にはしません。
  - エディターだけ：「You cannot split DBCS characters across margin boundaries」（Object COBOL 4.1 と Server Express 2.0 `prnals.htm`、Server Express 4.0 SP2 日本語版 `classic/prnals.htm`）。
  - `SOURCE-ENCODING` は `UTF16` を取りますが（`GUID-8D8BB85B`、Visual COBOL 3.0 から 11.0）、桁については何も述べていません。Unicode のソース行の唯一の尺度は自由形式の「256 bytes of source when represented in UTF8 encoding」です（Visual COBOL 11.0 と 12.0 Free Format、`XXEVosWDQ2d60fSqs5d3mw`、`qEqyn_rdUHZxTI1S~ofKyA`）。
- **IBM：DBCS の文字列は次の行へ続けられません。** 行のプログラムテキストが終わる 72 桁目もこれに含まれます。そこで分かれた文字をコンパイラーがどう扱うかを述べるページはありません（Enterprise COBOL 6.4 Language Reference、SC27-8713-03）：
  - 12 ページ：「Words formed with DBCS characters cannot be continued across lines.」
  - 48 ページ：「The embedding of DBCS characters in a comment line must be done on a line-by-line basis. Words containing those characters cannot be continued to a following line.」
  - 58 ページ：DBCS 利用者語、DBCS リテラル、DBCS 文字を含むリテラルは継続できません。
  - 117 ページ：「When a comment-entry that is contained on multiple lines uses DBCS characters, shift-out and shift-in characters must be paired on a line.」
  - Programming Guide 6.4 と 4.2：データの分割だけ（「Avoid operations that might split a multibyte character」）で、ソースの桁については何もありません。
- **GnuCOBOL の実測**（cobc 3.2、MSYS2 版、`-std=default`、`mf`、`ibm`、EUC-JP、テ = X'A5C6'）：
  - `DISPLAY 'C'` の後、X'A5' が 72 桁目、X'C6' が 73 桁目：「'?' is not defined」で、コンパイルしません。
  - 同じ位置でリテラルの中、引用符がその後にあるとき：「continuation character expected」。
  - 同じ位置で、継続行に続くリテラルの中：コンパイルでき、リテラルには X'A5' だけが残ります（`YZ` の前の出力は `a5 59 5a`）。Shift_JIS で あ = X'82A0' が 72 桁目と 73 桁目にあるときも同じで、X'82' が残ります（2026-12-22 に実測、台帳 T0177）。
  - X'A5' が 6 桁目、X'C6' が 7 桁目：「invalid indicator '?' at column 7」。
  - 同じ文字が注記行（7 桁目が `*`）の 72 桁目と 73 桁目にあるとき：コンパイルして実行します。
  - 可変形式（`-fformat=variable`）：EUC の半角カタカナ 3 文字（6 バイト）と `*` は注記行になり、Shift_JIS（3 バイト）ではその行はプログラムテキストです。
- **バイト数が分からないもの。** ソースから復号したが、バイトをもう一度知ることができない文字：文字でなかったバイトを表す U+FFFD、EUC-JP の JIS X 0212 の文字（3 バイト。encoding_rs は復号するが符号化しない）、長さの異なるバイト列が表す文字。桁をバイトで数えるとき、その後のテキストの領域が分かりません。
- **探したが見つからなかったもの**（2026-12-22。最初の調査と、作業台帳 T0169 での広げた調査）：
  - ローカルの `reference/micro-focus/` の全 43927 個の `.html` と 9193 個の `.htm`：DBCS、double-byte、multi-byte、UTF と column 72、73、7、8、margin R、area B の近接、split、straddle、cross と column、margin、日本語の 2 バイト、DBCS、全角、日本語 と 72 桁、7 桁目、カラム、列、領域 B の近接。上のエディターの注意と行の長さだけでした。
  - Server Express 4.0 SP2（`https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/` のローカルコピー）：英語の `lhintr.htm`、`lhdbcs01.htm`、`lhedbc01.htm`、`lhglos01.htm`、日本語の `classic/`（CP932 から変換した 895 ページ）：`atdbcs.htm`、`atedbc.htm`、`prnals.htm`、`emsynt.htm`（メッセージ 0004、0570、0717、0718、1001、1008、1048）、`cyadir.htm`（DBCS、DBCSSOSI、DBCHECK、NCHAR、SOURCEFORMAT）。分かれた文字についての記述はありません。
  - Visual COBOL 10.0 から 12.0 と Enterprise Developer 12.0 の英語版：ソース形式のページ（`VRvo1vP6nBgcvQF_SDO65A`、`hDrIghe8eoQbbYdkD352SA`、`Z51KXvriH2AzFlWb1sNDDg`、`D6XoYVyaifhU7kvFj5Ke4Q`、`Ktk3TfS4OK2hff5Kl6M0Iw`、`ErOIdWdzdhiEX9h8JCbgXw`、`XXEVosWDQ2d60fSqs5d3mw`）、行の継続（`T7mCy8tjreKqZeLecgKgUg`）、用語集、UTF-8 リテラル（`embiVkXp2eYHNBn35gOp7w`）。
  - Enterprise Developer 2.1 英語版の 16 ページの `HRLHLHDBCS01*`、Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語版：`HRLHLHDBCS01*`、`GUID-8D8BB85B`、`GUID-12D27CD2`、7 桁 または 72 列 を含む指令のページ（`HRCDRHCDIR0X`、`HRCDRHCDIR2S`、`HRCDRHCDIR9J`）、`HRLHLHINTR01U904`、Visual COBOL 11.0 日本語版で DBCS と 分割 の両方を含むページ。
  - Visual COBOL と Enterprise Developer 12.0 のメッセージ（`https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<id>.html`）：全 1939 個の COBCH の題名と、ほかの題名の split、column、half、encoding、UTF。COBCH0004、0010、0570、0706、0717、0797、1001、1008、1048 を取得。桁で分かれた文字についてのものはありません。COBCH0570、1001、1008 は `reference/micro-focus/t0169/` に保存。
  - Wayback Machine の Net Express 4.0 `atdbcs.htm`（`https://web.archive.org/web/20041119164413id_/http://supportline.microfocus.com:80/documentation/books/nx40/atdbcs.htm`）：`lhdbcs01.htm` と同じ文。microfocus.com の Net Express 3.1 の `atdbcs.htm` と `atedbc.htm`：404。
  - Visual COBOL 9.0「Specifying character encoding」（`GUID-B456C3FA`）：microfocus.com で 444、Wayback Machine と amc で 404。
  - Web 検索：「Visual COBOL SOURCE-ENCODING directive UTF16 source fixed format columns」、「Micro Focus COBOL DBCS character column 72 split fixed format source」、「docs.rocketsoftware.com Visual COBOL 12.0 SOURCE-ENCODING UTF16」：上のページとコミュニティのスレッドだけ。
  - IBM 6.4 Language Reference で DBCS と column 72、split、across、Area B：上の規則だけ。Programming Guide 6.4 と 4.2。
- **Cobaltite にとっての意味。** `ProgramArea::problems`（crates/cobaltite-cobol）がこうした行を記録し、`run`、`ir`、`compile`、`java` は実行せず、ほかのコマンドは警告を出します。
  - 各方言のメッセージはその方言の根拠だけを挙げます：MF は上のページが述べていないこと（HRLHLHDBCS01S015、`lhdbcs01.htm`、COBCH0570）、IBM は SC27-8713-03 の 12、48、58、117 ページ、cobc の実測は GC だけです（GnuCOBOL は GC だけの根拠です）。
  - Cobaltite が独自の約束で桁を数える場合（全角文字は 2 桁：ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）、上のページは DBCS コードのバイトの話なので当てはまりません。拒否はこの約束に基づきます。MF、IBM、GC は UTF-8 のバイトでも数えます（[utf8-source-columns](#utf8-source-columns)）。
  - 拒否しないもの：Micro Focus の 1 桁目が `*` の行全体の注記（GUID-66D06BD6）、注記行の 72 桁目、72 桁目をまたぐ U+3000（両側とも空白。そこでリテラルが開いていない、つまり行が閉じていないリテラルを残さず、継続行でもない場合）、後ろが空白だけで、何バイトであっても最後の領域の終わりより前で終わるバイト数不明の文字。
  - FIXED の EXEC SQL ブロックでは、Pro\*COBOL 自身の拒否（oracle.rs）だけをメッセージとして出します。
  - テスト：`characters_across_the_end_of_an_area`、`characters_across_in_copybooks_and_warnings`、`pro_cobol_refuses_a_character_across_an_area_once`、`characters_of_unknown_bytes_in_the_areas`、`fixed_format_in_utf_16`（apps/cobaltite-cli/tests/input.rs）。

<a id="utf8-source-columns"></a>

## MF、IBM、GC での UTF-8 のソースの桁

2026-12-22 に調査し（台帳 T0172）、T0175 で実装しました。ソースが UTF-8 のとき、MF、IBM、GC は固定形式と可変形式の桁を UTF-8 のバイトで数えます。文字数でも表示幅でもありません。そのためバイトが 6|7、7|8、72|73 をまたぐ UTF-8 の文字は、DBCS コードと同じく分かれることになり、拒否します（[input.md](../using/input/README.md#ソースのエンコーディング)）。

- **Micro Focus：間接的**（◐）。UTF-8 のソースで固定形式の桁の単位を述べるページはありません。ソース行の単位を述べるページはどれもバイトで、そのうち 1 つは UTF-8 についてはっきりそう述べています。用語集と合わせると、Shift_JIS と EUC でバイトを採ったときと同じ程度の根拠です（[euc-halfwidth-kana-columns](micro-focus.md#euc-halfwidth-kana-columns)）。
  - 英語版 Visual COBOL 11.0（`XXEVosWDQ2d60fSqs5d3mw`）と 12.0（`qEqyn_rdUHZxTI1S~ofKyA`）の Free Format：「There is no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 256 bytes of source when represented in UTF8 encoding.」日本語版 Visual COBOL と Enterprise Developer 3.0 から 11.0 の `HRLHLHINTR01U008` も、手元の 18 部すべてで同じです。
  - Server Express 4.0 SP2（`lhintr.htm`）と Enterprise Developer 2.1（`HRLHLHINTR01U008`）：「250 single-byte or 125 double-byte characters」で、UTF-8 の文はありません。3.0 より前は UTF-8 のソースが記載されていません（SE 4.0 SP2、SE 5.1、NX 5.1 WS1 では UTF-8 は XML の例と `lhares01.htm` にしか出てきません）。
  - Variable Format（Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`、12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）：「250 single-byte or 125 double-byte characters」。
  - Visual COBOL 12.0 の用語集（`UlZubuEfG3a7MzmmzMWEYg`）：「column: A character position within a print line or a screen line」、「character position: The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY」。
  - Fixed Format（`_TBm1Hdg69jDh9cV7lKJOA`）：「up to a maximum of 80 columns」で、単位はありません。
  - `SOURCE-ENCODING`（Visual COBOL 11.0 日本語版 `GUID-8D8BB85B`、12.0 英語版 `eY4vVVGe4sV0CftO_viVtA`。`reference/micro-focus/t0172/` に保存）：ANSI、OEM、UTF8、UTF16、UTF16P で、バイト順マークがあればそちらが優先します。桁については何も述べていません。COBOL for Visual Studio Code（`GUID-07A6E876`、保存済み）：「When utf8bom is set, the Compiler will recognise the file encoding as UTF8.」
  - 分かれた文字に最も近い規則は DBCS のもので、DBCS コードの 2 バイトを分けないのはプログラマーの責任です（`HRLHLHDBCS01S015`）。分かれた UTF-8 のバイト列については何もありません。
- **IBM：UTF-8 のコンパイラーについては直接的です。**
  - Enterprise COBOL for z/OS には UTF-8 のソースがありません：「ccsid must be an integer that represents a valid CCSID for an EBCDIC code page」（Programming Guide 6.4、SC27-8714-03、CODEPAGE、353 ページ）。
  - COBOL for Linux on x86 1.2 はロケールのコード ページでコンパイルします：「The code page that is used for compilation is based on the locale setting at compile time」（Programming Guide、SC28-3118-01、201 ページ）。表 20 にコード ページ utf-8 があります（205 ページ）。
  - その Language Reference（SC28-3117-01）は「column: A byte position within a print line or within a reference format line」と定義します（用語集、648 ページ）。Enterprise COBOL と同じです（SC27-8713-03、809 ページ）。マルチバイト文字でできた語は継続できません（12 ページ）。マルチバイト文字を含むリテラルは継続できません（35、48 ページ）。
  - 参考のみ、エディター：IBM LPEX の `useSourceColumns` は既定で Unicode の文字で数え、DBCS/MBCS のソース エンコーディングではバイトで数えます。「to better emulate the editing of host files」のためです（`reference/ibm/t0172/` に保存）。
- **GnuCOBOL、実測**（cobc 3.2.0、MSYS2 ucrt64。`-std=default`、`mf`、`ibm` で同じ結果。注記がなければ固定形式。ソースはバイト順マークのない UTF-8）：

| ケース | 文字で数えると | バイトで数えると | cobc 3.2 |
| --- | --- | --- | --- |
| `DISPLAY 'éééééé'` の後、`'B'` が 68 から 70 文字目 | `B` を表示 | `'B'` は 74 から 76 で無視 | `éééééé` だけ |
| 同じく `'eeeeee'` | `B` を表示 | `B` を表示 | `eeeeeeB` |
| `DISPLAY 'ああ'` と、68 から 70 文字目の `'B'` | 問題なし | `'B` が 72 から：リテラルが閉じない | 「continuation character expected」 |
| あ 8 つと、60 から 62 文字目の `'B'`（Koopa では 68 から 70 桁、バイトでは 76 から 78） | `B` を表示 | 無視 | `B` は表示されない |
| `12345あ`（6 から 8 バイト目） | 標識は空白 | 標識は X'81' | 「invalid indicator at column 7」 |
| `12345é`（6 と 7 バイト目） | 標識は空白 | 標識は X'A9' | 「invalid indicator at column 7」 |
| `123456é`（7 と 8 バイト目） | 標識は é | 標識は X'C3' | 「invalid indicator at column 7」 |
| 71 桁目までのリテラル、72 と 73 バイト目に é、`'YZ'` で継続 | é で終わる | X'C3' で終わる | コンパイルされ、出力は `c3 59 5a` で終わる（先頭バイトだけ） |
| 同じく あ が 72 から 74 バイト目 | あ で終わる | X'E3' で終わる | コンパイルされ、出力は `e3 59 5a` で終わる |
| `*` の注記行で é が 72 をまたぐ | 注記 | 注記 | コンパイルされる |
| `-fformat=variable`、é 6 つと、246 から 248 文字目の `'B'` | `B` を表示 | 250 を超えて無視 | `éééééé` だけ |

- **決定**（PM、2026-12-22）：MF、IBM、GC は UTF-8 のバイトで数えます。6|7、7|8、72|73 で分かれた文字は拒否します。cobc は 72|73 で残ったバイトをそのまま使いますが、GC でも拒否します。Cobaltite は壊れたバイトを実行しません。MF は ◐ のままです。Pro\*COBOL は 11.1 から、UTF-8 の ASCII でない文字を引き続きすべて拒否します。
- **調べたが見つからなかったもの**（2026-12-22）：
  - 手元の `reference/micro-focus/`：日本語版 Visual COBOL 11.0 で UTF-8 と 桁、カラム、列位置、文字位置、72、ソース行、ソース プログラム を含むすべてのページ：リテラル、指令、SQL、`HRCDRHCDIR0X`（72 桁目の $SET、単位なし）、`GUID-03D75585`（UTF-8 のリテラル）だけでした。英語版 Visual COBOL 11.0 と 12.0 の「right margin」、`SOURCE-ENCODING`、「UTF-8 source」：上のページだけです。Enterprise Developer 2.1 から 3.0、Visual COBOL 2.0、3.0、5.0 の手元の写し（部分的なミラー）には `SOURCE-ENCODING` がありません。
  - docs.rocketsoftware.com（マップ `kqSEc7PNreRDjTSXypD2pg`、Windows 用 Visual COBOL 12.0 for Eclipse）：`SOURCE-ENCODING`、`RUNTIME-ENCODING`（`u0hIaEMU1nBpGX6YmomW3A`）、Unicode Support（`dFfHA2nJK4vtE80sl2838g`）、cobutf8（`zUfW~ByOd16aGFjVldmQPg`）、COBOL and character encoding（`nM6RujG6IaVkbN5jmUBHKA`）、UNIX と Windows の character encoding（`Dj5kZykmzhZniJbLUh9saQ`、`K0LZTqpwRuHNAfI1Ls6iZw`）：どれも見つかりましたが、ソースの桁については何も述べていません。
  - docs-be.rocketsoftware.com のバンドル `visualcobol_dg4_80_html`：UTF-8 Data（`GUID-ED574236`、データ項目だけ）。「Specifying character encoding」（`GUID-B456C3FA`）：バンドル 80、90、100 と cabs.microfocus.com で 404。
  - microfocus.com/documentation/visual-cobol/ の VC22、VC23、VC24、VC30、VC40 の `GUID-8D8BB85B`：opentext.com の 404 にリダイレクトされ、Wayback Machine にスナップショットはありません。
  - Web 検索（Visual COBOL の UTF-8 ソース、固定形式、72 桁目、バイト。日本語で 固定形式 72 桁 バイト 全角。2 バイト文字のあるエディターの余白。COBOL for Linux on x86 の UTF-8 の桁）：上のページ以上のものはありません。
  - IBM Enterprise COBOL 6.4 Programming Guide（手元の PDF）：UTF-8 と source、column、compile、ASCII と source、compile、「source ... EBCDIC」：CODEPAGE の 353 ページだけです。ibm.com/docs の `SS7FZ2_1.2.0` の PDF は curl では 403 で、Web の取得で読み、`reference/ibm/` に保存しました。
- **テスト**：`utf8_columns_count_bytes`、`utf8_characters_across_an_area_are_refused`、`pro_cobol_utf8_non_ascii_still_refused_once`（apps/cobaltite-cli/tests/input.rs）、`columns_are_bytes_of_utf8_where_the_dialect_counts_bytes`（apps/cobaltite-cli/tests/format.rs）、`definitions_after_utf8_characters_are_at_the_name`（apps/cobaltite-lsp/tests/server.rs）、`github_30_full_width_characters`（crates/cobaltite-parser/tests/issues.rs）、`source_columns_count_bytes_of_utf_8`（crates/cobaltite-cobol）。

<a id="variable-format-column-250"></a>

## 可変形式の行の終わり、IBM のマルチバイト文字を含むリテラル

2026-12-22 に調査（台帳 T0177）。可変形式のプログラムテキストは 250 桁目で終わり、ほかの桁と同じくバイトで数えます（[utf8-source-columns](#utf8-source-columns)）。GnuCOBOL はその後のテキストを無視します。Micro Focus は上限しか示さないので、その後のテキストは拒否します。IBM には可変形式がありません。別に、IBM はマルチバイト文字を含むリテラルの継続を認めません。

- **Micro Focus：上限だけ。**
  - "The only difference from fixed format is that the B area has no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters"（Enterprise Developer 2.1、`HRLHLHINTR01U999`。Enterprise Developer 2.1 から 11.0 の日本語版も同じ。Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`、12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）。
  - 250 桁目より後のテキストをコンパイラーがどう扱うか（切る、エラー、読み続ける）を述べるページは見つかりませんでした。
- **IBM：可変形式なし。** 参照形式は固定形式（B 領域は 72 桁目まで）か拡張形式（B 領域は 252 桁目まで）で、`SRCFORMAT` で選びます（COBOL for Linux on x86 1.2、SC28-3117-01、45 ページ）。Cobaltite の VARIABLE は Micro Focus の形式で、拡張形式はサポートしないので、IBM 方言では 250 桁目より後のテキストを拒否します。
- **IBM：継続するリテラル。** "The following items cannot be continued: Multibyte user-defined words; DBCS literals; Alphanumeric literals containing multibyte characters; National literals containing multibyte characters"。16 進表記のリテラルは継続できます（SC28-3117-01、48 ページ。日本語リテラルは 35 ページも）。Enterprise COBOL 6.4 は DBCS 文字について同じことを述べます（SC27-8713-03、58 ページ）。
- **Micro Focus：継続する DBCS リテラル。** N リテラルは "can not be split over two lines"（`HRLHLHDBCS01S012`）、DBCS リテラルは "cannot be continued across lines"（`HRLHLHDBCS01S013`。Enterprise Developer 2.1。Visual COBOL 3.0 から 11.0 の日本語のページも同じ：「N 定数を複数行にわたって続けることはできない」、「複数行にわたって DBCS 定数を記述することはできない」）。混合リテラルは継続できます："A mixed literal cannot be continued across lines. This restriction has been removed"（`HRLHLHDBCS01S015`）。そのとおり拒否します。間の空白行はリテラルを終わらせません（IBM："A blank line can be anywhere in a program"、SC28-3117-01、51 ページ）。
- **GnuCOBOL、実測**（cobc 3.2.0、MSYS2 ucrt64、`-fformat=variable`、注記がなければソースは UTF-8）：

| 場合 | cobc 3.2 |
| --- | --- |
| `DISPLAY 'A'` と 248 から 250 桁目の `'B'`（250 バイトの行） | `AB` を表示 |
| 同じく `'B'` が 251 から 253 桁目 | `A` を表示：無視。`-std=mf`、`-std=ibm` も同じ |
| `'B'` が 249 から 251 桁目 | "continuation character expected"：リテラルが 250 桁目で閉じていない |
| 250 桁目の `X` | "'X' cannot be used here"：250 桁目はプログラムテキスト |
| 250 から 252 バイト目の あ | バイト X'E3' について "... is not defined"：最初のバイトが残る |
| 249 桁目までのリテラル、250 と 251 バイト目の é、`'YZ'` で継続 | コンパイルできる。出力の末尾は `c3 59 5a`（`-std=mf`、`ibm` も同じ） |
| 同じく Shift_JIS の あ（X'82A0'） | コンパイルできる。出力の末尾は `82 59 5a` |
| 250 桁目より後にテキストがある注記行（7 桁目が `*`） | コンパイルできる |

- **決定**：GC は cobc と同じく 250 桁目より後のテキストを無視します。MF、IBM とその他の方言は、注記行以外の行のそこにある空白でないテキストを拒否します。250 桁目をまたぐ文字はすべての方言で拒否し、GC でも cobc が壊れたバイトを残すので拒否します。Pro\*COBOL は自身のメッセージ（IRECLEN）のままです。IBM 方言では、符号化で 2 バイト以上の文字を含むリテラルを継続する継続行を拒否します。
- **探して見つからなかったもの**（2026-12-22）：
  - ローカルの `reference/micro-focus/`（Enterprise Developer 2.1 から 12.0、Visual COBOL 2.0 から 12.0、英語と日本語）："250 single-byte"、「最長 250」：`HRLHLHINTR01U999` と `HRLHLHINTR01U008` だけ。"too long"、"exceed"：COBSQL（CSQL-F-046、コマンド行）と OpenESQL（COBDB0101、COBDB0119）のメッセージ、サンプル プログラムだけで、ソース行のものはありません。
- **テスト**：`variable_format_ends_at_column_250`、`ibm_literals_with_multibyte_characters_are_not_continued`、`characters_of_unknown_bytes_in_variable_format`、`utf8_characters_across_an_area_are_refused`（apps/cobaltite-cli/tests/input.rs）。


<a id="not-on-size-error-alone"></a>
## ON SIZE ERROR なしの NOT ON SIZE ERROR（2026-12-22、T0220）

NOT ON SIZE ERROR だけのときターゲットを変えないかどうかは方言で異なります：ISO1985、IBM、GnuCOBOL は変えず、Micro Focus（`COMP-5` と `COMP-X` のターゲットを除く）と RM/COBOL は句がないときと同じです。規則は `run.not-on-size-error-alone` です。IBM は T0220 で当初切り捨てと読みましたが、[下記](#not-on-size-error-alone-ibm)を参照。

- ANSI X3.23-1985（FIPS PUB 21-2）6.4.2、VI-68：「If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the values of the affected resultant identifiers are undefined. ... the NOT ON SIZE ERROR phrase, if specified, is ignored.」VI-67：ON SIZE ERROR があれば「the values of the affected resultant identifiers remain unchanged」。IV-37 は「SIZE ERROR or NOT ON SIZE ERROR phrase」を条件句に挙げます。
- ISO/IEC FCD 1989:2001（COBOL 2002 草案）附属書 D.1 第 17 項、824 ページ：「If a SIZE ERROR phrase is not specified and a NOT SIZE ERROR phrase is specified, checking for the size error condition is done. Justification: In the previous COBOL standard, the rules ... were not clear. ... Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified and SIZE ERROR was not.」そのため 14.8.4 の規則 1-2（407 ページ）でターゲットは変わらず、規則 3b で NOT 句は飛ばされ、FLAG-85 g)（52 ページ）はそのような文を指摘します。
- ISO/IEC 1989:20xx CD 1.2（2009、COBOL 2014 草案）14.7.4、430-431 ページ：「specified」と「not specified」（EC-SIZE）だけで、規則 3b と FLAG-85 NOT SIZE はなくなっています。ここの方言には不要です。
- NIST NC170A の MPY-TEST-F2-23（ANSI 参照「V1-67 6.4.2」）：NOT ON SIZE ERROR だけの MULTIPLY 999999 BY 999999 GIVING で 2 桁のターゲットが 0（前の値。切り捨てなら 01）であること、句が実行されないことを期待します。NC106A、NC171A から NC173A、NC175A から NC177A、NC202A、NC253A も同じで、「no-phrase」ではこの 10 本が失敗します。
- Micro Focus Visual COBOL 11.0 言語リファレンス：「ON SIZE ERROR Phrase Not Specified」（yaGIFm~isanvDJYFRzN45g）は未定義で「the NOT ON SIZE phrase, if specified, is ignored」。「ON SIZE ERROR Phrase Specified」（X~izEPBZ_fizqEGvwTzZCw）は「If a size error condition occurs, any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified」。V6~82dbDQqwsEQvtWxh6_A と KzS1vKYA3GXq1GkgcvzoqQ に追加はありません。Object COBOL 4.1 lrpdf6.htm 10.1.5.2.1-2（s026、s027）、Net Express 3.0、Mainframe Express 3.0 も同じ文です。
- Micro Focus の例外、「COMPUTATIONAL-X and COMPUTATIONAL-5 Formats」（gor1gbCfj_mv7KpGDb7mTQ、Server Express 4.0 SP2 の lhclan.htm s043）：「When either clause is present, only arithmetic results falling within this range, that is, not causing a size error, are stored.」
- IBM Enterprise COBOL 6.4 言語リファレンス（SC27-8713-03）SIZE ERROR phrases、296-297 ページ：ON SIZE ERROR がなければ「truncation rules apply」で、NOT だけでサイズエラーのときの記述はありません。Programming Guide 6.4 の 34 ページも同じで、COBOL for OS/390 & VM 2.2、COBOL/VSE 1.1、COBOL for Linux x86 1.2 にも記述がありません。ILE COBOL（IBM i 7.3、SC09-2539-09）252 ページは ANSI と同じ書き方です。 この文は SIZE ERROR 句がまったくない文のためのもので、NOT ON SIZE ERROR だけのとき IBM はターゲットを変えません（NISTIR 5510 2.7.1、[下記](#not-on-size-error-alone-ibm)）。
- RM/COBOL 言語リファレンスマニュアル第 2 版（バージョン 12）202 ページ：未定義で「the NOT SIZE ERROR phrase, if specified, is ignored」。
- GnuCOBOL 3.2 の実測：NOT ON SIZE ERROR だけの MULTIPLY 999999 BY 999999 GIVING T PIC 99 と ADD 999999 TO U PIC 99 は 00 を保ち句を飛ばします。句がなければ 01 と 99 です。`-std=default`、`cobol85`、`cobol2002`、`cobol2014`、`ibm`、`mf`、`rm` とも同じです。
- **調べたが追加なし：** Visual COBOL 11.0 の ADD、COMPUTE、DIVIDE、MULTIPLY、SUBTRACT のページ（句のページへのリンクだけ）、手元の Visual COBOL 12.0 と Enterprise Developer 12.0 のマニュアル、Server Express 4.0 SP2 の cyadir（日本語）、Enterprise COBOL 6.4 Migration Guide、docs.rocketsoftware.com の map kqSEc7PNreRDjTSXypD2pg、nB056o8QN_tlVXpGJ0JQxA、zDdr5T1zcWtSWe2Dz9ygsA（404）。

<a id="convspace-utf8"></a>

## UTF-8 のソースの U+3000 と CONVSPACE、NODBSPACE

2026-12-22 に調査しました（台帳 T0218）。UTF-8 のソースの U+3000 を CONVSPACE がいくつの 1 バイト空白にするかを述べたページはありません。UTF-8 では 3 バイトあり、したがって 3 桁です（[utf8-source-columns](#utf8-source-columns)）。`NODBSPACE` と `CONVSPACE` が変換する場合、Cobaltite はそのまま残し、空白の個数が効く場所（一連番号領域か標識領域、リテラルの中、行のほかのテキストの前）で拒否します。DBCS のコードでは空白 2 つのままです。

- CONVSPACE は「converts double-byte space characters in COBOL source files to single-byte spaces on input」で、「only has an effect when the DBSPACE Compiler directive is off」です：個数もエンコーディングもありません。
  - Visual COBOL 8.0 と 11.0（日本語、`HRCDRHCDIR26`、ローカル）、Object COBOL 4.1、Server Express 2.0、4.0 SP2、5.1 の cyadir（ローカル）、Enterprise Developer 12.0 英語（`flt1742953116941_1`、docs-be.rocketsoftware.com、2026-12-22 取得）：同じ文です。
- DBSPACE：`NODBSPACE` では「the double-byte space character was two ASCII space characters (x"2020")」。DBCS のコードの 2 バイトに 2 バイトです。UTF-8 には触れていません。
  - Visual COBOL 11.0 日本語 `HRCDRHCDIR2J`（ローカル）、Enterprise Developer 12.0 英語 `scz1742953135728_1`（2026-12-22 取得）。
- `SOURCE-ENCODING`（Visual COBOL 12.0、`eY4vVVGe4sV0CftO_viVtA`、`reference/micro-focus/t0172/`）：エンコーディングだけで、2 バイト空白には触れていません。
- Enterprise Developer 12.0 の 2 ページは `reference/micro-focus/t0218/` に保存しました。
- 見つからなかったもの：上のページの「UTF」（HTML の文字セットと、Server Express 4.0 SP2 の cyadir の国別データの UTF-16 だけ）。
- 採らなかったもの：x"2020" のように 1 バイトに空白 1 つで 3 つにすること。桁は保たれますが、そう述べたページはありません。2 つでは行の残りが領域に対して 1 桁左にずれます。
- テスト：`double_byte_spaces_of_the_source`（crates/cobaltite-interp/tests/micro_focus.rs）。

<a id="not-on-size-error-alone-ibm"></a>

## IBM：サイズエラー時に NOT ON SIZE ERROR だけの場合、第三者の資料と正誤（2026-12-22、T0225）

証拠は IBM Enterprise COBOL について「変えない」（keep）を支持します：IBM 自身の COBOL/370 は CCVS85 4.2 で不適合なしと認証されており、その NC170A ほか 10 本はターゲットが変わらないことを求めます。IBM の文章がこれを明言する箇所はなく、Language Reference は「the ON SIZE ERROR phrase is not specified」のとき「truncation」と言うだけです。この節は [NOT ON SIZE ERROR だけの場合](#not-on-size-error-alone)（T0220）の記録を補います。

- **ANSI X3.23b-1993 = ISO 1989:1985/Amd 2:1994**、IBM がサポートを表明する訂正追補（FIPS PUB 21-4B、`reference/iso/fips-21-4b-ansi-x3.23b-1993.pdf`）。第 VI 部への変更は 6.4.2（VI-67、VI-68）に触れず、B-28 の項目 45 と B-35 の項目 8「Size error condition without ON SIZE ERROR phrase」を加えるだけです：「If a size error condition occurs and an ON SIZE ERROR phrase has not been specified, the program will continue and the value of any affected resultant identifier is undefined.」理由は制御の移行についてで、NOT ON SIZE ERROR には触れていません。したがって NOT だけの場合はこの追補でも決まらず、FCD 1989:2001 D.1 の項目 17 は規則を「not clear」としています。
- **NIST Validated Products List 1994 No. 4**（NISTIR 5510、1994 年 10 月）と **1995 No. 4**（NISTIR 5731）、`reference/iso/nistir-*.pdf`：
  - 2.5：現行の COBOL テストスイートは「COBOL 85 (CCVS85) 4.2 PB93-504918」。
  - 2.4：証明書を再テストなしで延長できるのは「no new version of the validation system has been officially released during the interim period」の場合だけ。
  - 2.7.1「Language processors with certificates – no nonconformities」、両冊とも 2-8 ページ：「IBM SAA AD/CYCLE COBOL/370 Version 1 Release 1」、High サブセット、NIST-94/1081 と NIST-94/1082（1994）、NIST-94/1923（有効期限 1996-06-01）。
  - CCVS85 4.2（「COBOL 85 VERSION 4.2, Apr 1993」）の NC170A MPY-TEST-F2-23：MULTIPLY 999999 BY 999999 GIVING で PIC 99 のターゲット、NOT ON SIZE ERROR だけのとき、ターゲットは 0 のままでなければなりません。切り捨てなら 01 になります。NC は核モジュールで、どのサブセットでもテストされます。
  - よって Enterprise COBOL の前身 COBOL/370 はターゲットを変えませんでした。VSR（テストの詳細）はネット上に見つからず、使われたスイートの版は日付と 2.4 の規則からの推定です。
- **NISTIR 5103**（VPL 1993 No. 1）：COBOL/370 V1R1 NIST-93/1021 と 93/1022、High、NONCONFORMITIES 欄に「Yes」なし。当時のスイートは CCVS85 3.1 なので、NOT だけのテストについては分かりません。
- **ここにある IBM Language Reference はどの版も同じ文です**：「If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply and the value of the affected resultant identifier is computed.」COBOL/VSE 1.1（SC26-8073-02）、COBOL for OS/390 & VM 2.2（SC26-9046-04）、Enterprise COBOL 3.2、3.4、4.1、4.2、5.2、6.1、6.2、6.3、6.4（296-297 ページ）、COBOL for Linux x86 1.2、オンラインの Enterprise COBOL 6.5（`SS6SG3_6.5/lr/ref/rlpdssiz.html`、2026-12-22 取得）。どれも「NOT だけでサイズエラー」の文はありません。
- **同じ本の中で「検査する」側を示す手がかり**：命令文の一覧は ADD、COMPUTE、DIVIDE、MULTIPLY、SUBTRACT を「Without the ON SIZE ERROR or the NOT ON SIZE ERROR phrase」のときだけ命令文とします（6.4 LR）。表 32 は「a SIZE ERROR clause」と書きます。付録 H は ISO 1989:1985 と AMD1、AMD2 のサポートを表明し、「All required modules are supported at the highest level」とします。
- **IBM i（z/OS ではない）**：COBOL/400 V3R0M5 Reference 189 ページ：ON SIZE ERROR がないとき「the value of the affected resultant identifier is unpredictable」。ILE COBOL 7.3 の 252 ページは ANSI の文言です。COBOL/400 V2R2（NIST-92/2071）と V3R1（NIST-94/2121）も Intermediate、不適合なしで載っています。
- **探したが見つからなかったもの**：
  - ローカルの `reference/ibm`：Enterprise COBOL 6.4 Programming Guide（34 ページ「If you do not specify the ON SIZE ERROR phrase, the assignment is carried out with truncation」、「Handling errors in arithmetic operations」は ON SIZE ERROR だけ）、6.2 と 4.2 の Programming Guide、6.4 Migration Guide と COBOL for OS/390 & VM 2.2 Migration Guide（DIVIDE と MULTIPLY の中間結果の変更だけ）、6.4 Performance Tuning Guide、FLAGSTD の分類（6.4 PG 表 125：NOT SIZE の分類なし）、OS/VS COBOL 2.4（NOT 句なし）、日本語版 3.1 と 6.1 の LR（pdftotext で日本語が失われる）；
  - COBOL/VSE Migration Guide GC26-8070-00（public.dhe.ibm.com）：DIVIDE と MULTIPLY の中間結果だけ；
  - IBM COBOL for MVS & VM Release 2 の発表文（public.dhe.ibm.com `cobolwpl.txt`）：「meets the specifications of ... FIPS Publication 21-3」、SIZE ERROR についてはなし；
  - `reference/ibm/support` の APAR とネット上の APAR（PH47833、PH48674、PH49828：19 桁の 2 進/パック 10 進の結果で ON SIZE ERROR が実行されない；NOT ON SIZE ERROR だけのものはなし）；
  - VS COBOL II Language Reference GC26-4047：bitsavers（`pdf/IndexByDate.txt`）になく、ウェブ検索でも見つからず。COBOL/370 Language Reference：見つからず；
  - NISTIR 5693（VPL 1995 No. 3）：nvlpubs で 404。VSR NIST-94/1081、1082、1923：見つからず（NTIS、DTIC、ウェブ）；
  - ウェブ検索（2026-12-22、7 回）：IBM の文書、IBM-MAIN、ibmmainframes、解説サイト（mainframestechhelp、ibmmainframer、datafield.dev、srinimf）：NOT だけでサイズエラーのとき IBM がどうするかを述べたものはなし；
  - ibm.com/docs の API（`/docs/api/v1/content/...`）：curl には 403、ページは取得ツールで読みました。

## IBM、GnuCOBOL、Micro Focus：監査で結果のなかった指令（T0200、2026-12-22）

T0200 で拒否している IBM、GnuCOBOL、OpenESQL の指令を監査したとき、次のものはページが見つかりませんでした。引き続き拒否します。

- Micro Focus の `CBL` 文と `PROCESS` 文：`reference/micro-focus/**/*.htm*` を「CBL 文」「PROCESS 文」「CBL/PROCESS」「PROCESS statement」で検索しても、Enterprise Developer 5.0 から 11.0 の目次（`mf-toc.html`）の項目しかなく、どれも Micro Focus の指令についてのものではありません。Web 検索でも IBM の PROCESS (CBL) のページと Micro Focus の `$SET` のページ（HHBUCHCOMP08）しか見つかりませんでした。
- Micro Focus の `>>TURN`、`>>PROPAGATE`、`>>CALL-CONVENTION`、`LEAP-SECOND`：Visual COBOL 8.0 と 11.0（日本語）のページにも `toc.tsv` にもありません。
- IBM の `SQL('...')` の Db2 SQL 処理オプション（`APOSTSQL`、`DATE`、`DEC`、`STDSQL`、`CONNECT` など）：`reference/` に Db2 for z/OS のマニュアルがなく、その読み取り専用のタスクでは取得していません。

## CALL の引数としての NULL と、既定のコンテキストでの SQLROWIDGET（T0023、2026-12-23）

`CALL` の引数として `NULL` を受け付けるのは GnuCOBOL（`-std=cobol85` と `xopen` を除く）で、null アドレスを渡します。RM/COBOL は認めていますが、何を渡すかは書いていません。Micro Focus、IBM、Fujitsu、日立、ANSI 1985、ISO のマニュアルは、Cobaltite が扱う形式のどこにもこれを認めていません。Pro\*COBOL が `SQLROWIDGET` の既定のコンテキストに使う `NULL` はこの null アドレスで、ガイドはそれを認めないコンパイラ向けに `BY VALUE` の 0 を示しています（[compatibility.md](../dialects/compatibility/README.md#call-の引数としての-null)、[input.md](../using/input/sql.md#sqlrowidget)）。

- Pro\*COBOL Programmer's Guide 10.2、4-26 と 4-27（26ai の 4.8.1 も同じ）："To use the default context, pass the figurative constant NULL as the first parameter in the call to SQLROWIDGET"、そして "If your compiler does not allow using the figurative constant NULL in a CALL statement, you can declare a variable with picture S9(9) COMP VALUE 0 and use that with the BY VALUE clause"：ルーチンが受け取るのは null アドレスです。
- Micro Focus、Visual COBOL と Enterprise Developer 4.0 から 11.0 の HRLHLHPDF804（CALL 文、日本語、`reference/micro-focus/*/HRLHLHPDF804.html`）："literal-3, literal-4 および literal-5 は、表意定数であってはならない"。構文図（11.0 の GUID-53ED6D97）の BY REFERENCE、BY CONTENT、BY VALUE の定数です。Enterprise Developer 2.1 と Server Express 6.0（英語）："Literal-1, literal-2, and literal-3 cannot be a figurative constant"。同じページ：OMITTED は "is equivalent to passing a null address"、"identical to BY VALUE 0"。
- Micro Focus、Visual COBOL 11.0 の HRLHLHCLANU014F004（表意定数）：NULL と NULLS は表意定数で、アドレスを持たないポインタを表します。
- IBM Enterprise COBOL for z/OS 6.4 Language Reference、CALL 文、318 から 322 ページ：BY REFERENCE は定数を取りません。BY CONTENT の literal-2 は "A figurative constant (except ALL literal or NULL/NULLS)"。BY VALUE の literal-3 は数字定数、ZERO、1 文字、または 1 バイトの表意定数（SPACE、QUOTE、HIGH-VALUE、LOW-VALUE）。COBOL for Linux on x86 1.2 Language Reference（SC28-3117-01）も同じです。
- Fujitsu NetCOBOL 12.2 Language Reference（B1WD-3477-04ENZ0）、6.4.6：BY REFERENCE と BY VALUE は一意名だけを取ります。BY CONTENT の literal-2 は "must be a nonnumeric literal, hexadecimal nonnumeric literal, or national nonnumeric literal"。
- ISO/IEC 1989 CD 1.2（2009）、8.4.2.10.2：NULL は "may be used only as a sending operand in an INITIALIZE or a SET statement; as an argument in a program-prototype format CALL statement, a function-prototype format function activation, or a method invocation; or in a pointer-or-object-reference relation condition"。そこでは "references a data item of category data-pointer that contains the null address"（8.4.2.10.3）。
- GnuCOBOL 3.2、2026-12-23 に cobc で測定：`CALL 'CALLEE' USING NULL R`、`BY REFERENCE NULL`、`BY CONTENT NULL`、`NULLS` を `-std=default`、`mf`、`ibm`、`cobol2014`、`rm` で試すと、呼ばれたプログラムはパラメータの `ADDRESS OF` が NULL になります。`BY VALUE NULL` は `*(NULL)` を含む C を生成し、gcc が拒否します（"invalid use of void expression"）。`-std=rm` は例外です。GnuCOBOL のマニュアルには `call "CBL_GC_HOSTED" using null "argc"` があります。
- 日立 COBOL2002 言語 拡張仕様編、04-70（3021-3-605-60）、16.3.2（BY VALUE 指定の CALL 文）、構文規則 3：`BY VALUE` の定数は英数字定数、数字定数、ZERO のいずれかで、NULL はありません。T0024（2026-12-23）による訂正：同じ本の 25.4.5 は `NULL` を `BY VALUE` の定数として認め、25.1.4 (e) も同じです。取らないのは `BY REFERENCE` と `BY CONTENT` だけです（[hitachi-call-constants](#hitachi-call-constants)）。
- RM/COBOL Language Reference Manual 第 2 版（バージョン 12）：NULL は "may only be used in VALUE clauses associated with a pointer data item, in relation conditions involving another pointer item, in the USING phrase of the CALL statement, ..."（p. 26）。指定のない定数は BY CONTENT で渡されます（p. 282）。CALL の形式には BY REFERENCE と BY CONTENT があり、BY VALUE はなく、OMITTED の作用対象は "have a null address"（p. 281）。"A pointer is a 24-byte structure that includes address, offset, and length fields"、実装依存（p. 145）。BY CONTENT で渡す NULL がこの 24 バイトに何を持つかは書かれていないので、未対応です。
- IBM Enterprise COBOL for z/OS 6.4 Programming Guide、"Testing for OMITTED arguments"、p. 567："you can test whether an argument was passed as OMITTED by comparing the address of the corresponding parameter to NULL"。Language Reference は "Indicates that no argument is passed" とだけ書いています。
- ANSI X3.23-1985、4.2.2.2.3（IV-10）：表意定数は ZERO、SPACE、HIGH-VALUE、LOW-VALUE、QUOTE、ALL literal（と記号文字）で、NULL はありません。
- GnuCOBOL 3.2、2026-12-23 に同じプログラムを cobc でさらに測定：`-std=mvs`、`gcos`、`cobol2002`、`bs2000`、`acu`、`realia`、`mf-strict`：null アドレス（`NONE ABCD`。`acu` と `realia` は `DISPLAY` が端末を開くので `DISPLAY ... UPON SYSOUT` で）。`-std=cobol85` と `xopen`："'NULL' is not defined, but is a reserved word in another dialect"。`-std=ibm-strict`：`USING NULL R` は null アドレスを渡し、`BY CONTENT NULL` は "syntax error, unexpected Identifier, expecting CONTENT or REFERENCE or VALUE" で、IBM のページのとおりです。Cobaltite には `ibm-strict` の規則はありません。
- `compile --dialect gc` は `01 MY-ROWID SQL-ROWID.` を拒否していました（"not supported: 01 MY-ROWID SQL-ROWID."）。GnuCOBOL では VALUE のない項目すべてに初期値があり、Pro\*COBOL のハンドルはポインタ項目なのに、ポインタのように null で始まらず、SPACE や ZERO でのクリアに回されていました。ポインタはこれらを受け取れません。Cobaltite の欠陥で、crates/cobaltite-ir/src/lower.rs で直しました（`is_sql_handle`）。ガイドはこれらの項目に VALUE を与えていません（G 10.2、4-12、E-7）。

<a id="characters-written-as-another"></a>

## コードが別の文字にデコードされる文字：¥、‾、− と ISO-2022-JP の半角カタカナ（T0313、2026-12-23）

エンコーダーのコードをデコードすると別の文字になる文字には、Cobaltite はコードを書きません。Shift_JIS と EUC-JP の ¥（U+00A5）、‾（U+203E）、−（U+2212）、ISO-2022-JP の − と半角カタカナです（[input.md](../using/input/README.md#characters-written-as-another)）。COBOL のマニュアルはこれらの文字に触れておらず、エンコーディングの標準が触れています。

- WHATWG Encoding Standard、2026-12-21 版（`reference/whatwg/encoding-standard.html`）、12.3.2 "Shift_JIS encoder"："If codePoint is U+00A5 (¥), then return byte 0x5C. If codePoint is U+203E (‾), then return byte 0x7E. … If codePoint is U+2212 (−), then set it to U+FF0D (－)." 12.1.2 "EUC-JP encoder" にも同じ三つの手順があります。デコーダー（12.1.1、12.3.1）は ASCII のバイトを同じ値のコードポイントとして返すので、X'5C' は U+005C、X'7E' は U+007E、X'817C' と X'A1DD' は U+FF0D です（index jis0208）。
- 同じ標準の 12.2.2 "ISO-2022-JP encoder"：¥ と ‾ は Roman 状態（JIS X 0201）の X'5C' と X'7E' で、デコーダーは ¥ と ‾ に読み戻します。− はそこでも U+FF0D に置き換えられ、半角カタカナ（U+FF61〜U+FF9F）は index ISO-2022-JP katakana のコードポイント、つまり JIS X 0208 の全角カタカナに置き換えられます（ｱ は ア、U+30A2）。JIS X 0201 カタカナの状態がないためです。
- Microsoft CP932 to Unicode table 2.01、1998-04-15（unicode.org `Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT`、`reference/unicode/vendors/CP932.TXT`）：0x5C は U+005C、0x7E は U+007E、0x817C は U+FF0D です。U+00A5、U+203E、U+2212 はどの行にもありません。
- Java ランタイムはもともとデコーダーのコードだけを持っており（`Cobol.codesOf`、`bytesIn` とクラスライブラリの名前で使用）、この三文字を拒否していましたが、cobaltite-core の `encode_with` は X'5C'、X'7E'、X'817C' を書いていました（T0311 で発見）。core を修正し、Rust と Java のバイトが一致しました。
- 採らなかったもの：unicode.org の廃止された JIS X 0208 Shift_JIS 表（`OBSOLETE/EASTASIA/JIS/SHIFTJIS.TXT`）は X'5C' を ¥（JIS X 0201 ローマ字）と読みます。Cobaltite は Shift_JIS を WHATWG 標準（CP932 のマッピング）でデコードし、使うデコーダーが同じ文字に戻すときだけコードを書きます。

<a id="ibm-6-5-manuals"></a>
## IBM Enterprise COBOL 6.5：マニュアルと 6.4 からの変更（T0013、2026-12-23）

Enterprise COBOL for z/OS 6.5（2025）の英語の移行ガイド（GC27-8715-04、2026 年 5 月 31 日更新版）と日本語の言語解説書（© 1991, 2025）が `reference/ibm/` にあります。どちらも Wayback Machine から取得したものです。英語の言語解説書（SC27-8713-04）もあり、これはウィンドウのあるブラウザーでだけ取得できます（[下](#missing-manuals-browser)）。予約語は 6.4 と同じで、文脈依存語が三つ増えています。

- **ファイルの出所。** `publibfp.dhe.ibm.com/epubs/pdf/igy6lr50.pdf`、`igy6mg50.pdf`、`igy6pg50.pdf` は 404（6.4 のファイル名は `igy6lr40` など）。`www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`、`mg.pdf`、`pgmvs.pdf`、`download/cobolv6r5_en.zip`、`Local_build_files/pdfversion.html` は curl に「IBM notice」ページ（HTTP 403）を返します。IBM Support のページ「Enterprise COBOL for z/OS documentation library」（`ibm.com/support/pages/node/611415`）がこれらのアドレスを載せ、言語解説書を SC27-8713-04 としています。
- **Wayback Machine、2026-12-23。** `docs/en/SS6SG3_6.5/pdf/mg.pdf`（2026-06-07）、`pgmvs.pdf`、`msg.pdf`、`Ent_COBOL_zos_6_5_LPS.pdf` と、`docs/ja/SS6SG3_6.5/pdf/` の `lrmvs.pdf`（2026-06-08）、`mg.pdf`、`pgmvs.pdf`、`cg.pdf`、`perfguide.pdf`、`msg.pdf` があります。英語の `lrmvs.pdf` は `SS6SG3_6.5` にも `SS6SG3_6.5.0` にもなく、文書一式の zip もありません。6.5 の下の日本語 `mg.pdf` は 6.4 の移行ガイド（GC27-8715-03、2022）なので保存していません。プログラミング・ガイドは取得していません。
- **変更の要約は 6.4 までです。** 6.5 の移行ガイドの「Summary of changes」（pp. xvi-xvii）とオンラインの 6.5 言語解説書の同じページ（`SS6SG3_6.5/lr/rlsummvs.html`、web fetch で読んだもの）は 6.4 とその PTF だけを挙げています。6.5 で加わったものはページ「What's new in Enterprise COBOL for z/OS 6.5 and COBOL 6.5 with PTFs installed」（`SS6SG3_6.5/new/sum.html`、web fetch で読んだもの）にあります。

6.5 で言語に加わったもの。ページは日本語の言語解説書（2025）のものです：

- `TYPEDEF` 句と `TYPE` 句、ユーザー定義型（p. 65、`TYPEDEF` p. 242、`TYPE` pp. 243-244）。`TYPEDEF ... STRONG` と型を限定したポインターは PTF PH73209（2026 年 9 月）で加わり、オンラインにしかありません。
- `::` による最上位からの修飾。例 `Move space to A::B::C`（pp. 49-50、69-76）。指標名にも使え、例 `Set mytab2::idx1 to 7`（p. 79）。
- `PROCEDURE DIVISION USING` の `BY REFERENCE` の後の `OPTIONAL`（pp. 267、269）と、省略引数条件 `data-name-1 IS [NOT] OMITTED`（p. 291）。
- `JSON GENERATE` の `COUNT BYTES identifier-11`（pp. 379、383）。
- `FUNCTION ULENGTH` の二つの省略可能な引数（pp. 669-670）。
- VSAMDB ファイル、VSAM の JSON 文書（pp. 142-146 とファイルの各ステートメント）。
- オンラインだけにある、日本語版より後の PTF：指令 `PUSH` と `POP`（PH73031）、UTF-8 と数字項目の `MOVE` と比較（PH69556）。
- 構文ではなくコンパイラー・オプション：`ARCH(15)`、`ARCH(10)` の廃止、既定は `ARCH(11)`。`TUNE` も同じ（移行ガイド p. 187）。`SMARTBIN(NAMES|NONAMES)`、`ADATA(EMBEDDED|SEPARATE)`（PH70635）、`TERM(SOURCELINE)`（PH72005）。`cjbuild` はデータ・セットに出力する DLL に「LIB」を付けなくなりました（移行ガイド p. 189）。

予約語、6.4 と 6.5 の比較：

- **予約語の表は変わっていません。** 6.4 の言語解説書（SC27-8713-03、Table 83、pp. 761-778）の潜在的予約語 61 語と規格のみの予約語 52 語は、オンラインの 6.5 のページ「Reserved words」（web fetch で読んだもの）と同じです。日本語の 6.5 言語解説書（pp. 773-787）で読めた行は列も同じです。pdftotext が CMap なしでは読めないフォントで印刷された 49 行は、日本語版に欠けている 6.4 の語の数と一致します。
- **`TYPEDEF` は 6.5 でも潜在的予約語のままです**。6.5 にはこの句があるのにです：日本語の言語解説書 p. 786、オンラインのページ、そして移行ガイドでは `TYPEDEF` と `::` が RFD、「reserved for future development」です（付録 B、pp. 295、298）。`TYPE`、`OPTIONAL`、`OMITTED` は 6.4 ですでに予約語です。`STRONG` は表にありません。
- **文脈依存語。** 6.4（Table 84、p. 779）は 18 語。日本語の 6.5 版（p. 788）は `IGNORING`（`JSON PARSE`）を加え、オンラインのページはさらに `CODEPAGE`（`ENCODING` 句）と `STRONG`（`TYPEDEF` 句）を加えています。`CODEPAGE` と `IGNORING` は 6.4 版の構文にすでにあり、表に載っていなかっただけです。

英語の 6.5 言語解説書は、curl では上のアドレスから取得できず、Wayback Machine のロケール en、de、zh、es、it、ko、pt-br、zh-tw の下にもありません（fr はアーカイブがオフラインでした）。

<a id="national-items-of-other-dialects"></a>

## 他の方言：国別項目、DBCS 項目、PIC U 項目（T0042、2026-12-23）

NetCOBOL、COBOL2002、ILE COBOL、ACUCOBOL-GT、RM/COBOL、ISO の草案、Enterprise COBOL 6.4 のマニュアルは、国別項目、DBCS 項目、`PIC U` 項目がどのエンコードをとるかに答えています。結論は [compatibility.md](../dialects/compatibility/execution.md#他の方言の国別項目と-dbcs-項目) にあります。二点が不明のままです。

- **`reference/` で読み、答えがあったもの。**
  - NetCOBOL：Language Reference 12.2（B1WD-3477-04ENZ0）、1.2.3.4、1.2.4、4.2.3.4、5.4.4、5.4.9、6.3.4；ユーザーズガイド V13.0 Windows（B1WD-3698-01Z0）、6.2.3、6.2.4、6.3、A.3.14、A.3.36、A.3.42、M.4.1。
  - COBOL2002：言語 拡張仕様編 04-70（3021-3-605-60）、1.2、1.2.1、表 1-1、1.6.4、1.6.5、24.3.5、25.5.1；使用の手引 手引編（3021-3-602-50）、27 章。
  - ILE COBOL Language Reference 7.3（SC09-2539-09）、pp. 7–11、34、180、186、240。
  - ACUCOBOL-GT 8.1.3 Reference Manual（p. 5-52）と Appendices（B-10、B-11、H-44、H-107）；extend 9.0 から 10.2 のリリースノート（10.1 の ECN-4363）。
  - RM/COBOL 12 Language Reference（pp. 124、140）と User's Guide（p. 374）。
  - ISO/IEC FCD 1989:2001 と 2009 年の CD 1.2、8.1.1。
  - Enterprise COBOL 6.4 Language Reference、pp. 7–8、Programming Guide、CODEPAGE、pp. 353–354。`PIC U` の拒否（T0333）には Language Reference の p. 176（1 文字 4 バイト）、p. 195（`DYNAMIC LENGTH`）、p. 207（`BYTE-LENGTH`）。
  - ANSI X3.23-1985（FIPS PUB 21-2）、5.9.4、p. VI-29：データの項類は五つで、国別はありません（T0333）。
- **ダウンロードしたもの。** NetCOBOL V12.2 ユーザーズガイド Linux(64)、J2UL-2305-03Z0 を resources.global.fujitsu から（200、PDF）、Linux での `ENCODE` の省略値のために取得し、`reference/fujitsu/j2ul-2305-03z0.pdf` に保存。同じファイルは software.fujitsu.com と www.fujitsu.com/jp では PDF ではなく Vercel のセキュリティチェックのページを返し、Wayback Machine には保存がありませんでした（`2024id_`）。
- **探したが見つからなかったもの。**
  - ACUCOBOL-GT：8.1.3 の Reference Manual と Appendices で「national」「PIC N」「DBCS」「double-byte」「UTF-16」：国別項目はありません。www.microfocus.com の extend-acucobol 9.2.5 のページ（BKRFRFDATAS043、BKUSUSCOMPUS2.2.10）はリダイレクトの後「Access Denied」を返し、Web 検索でも ACUCOBOL-GT の国別項目についての docs.rocketsoftware.com のページは見つかりませんでした。
  - RM/COBOL 12：Language Reference と User's Guide で「national」「PIC N」「unicode」「UTF-16」：TERM-ATTR の端末の DBCS だけです。
  - COBOL2002：`-UniObjGen` も `-JPN,V3JPNSpace` もないときの国別の空白は 24.3.5 の例だけが示し、そのオプションの説明は `-CompatiV3` にも触れています。1.2.1 と表 1-1 は `-UniObjGen` の場合だけを示します。AIX の EUC 環境での `PIC N` のエンコードは示されていません（25.5.1 は関数だけを挙げます）。標準仕様編は `reference/` にありません（上の [Hitachi：標準仕様編](#hitachi-functions) を参照）。
  - Hitachi と Fujitsu：`reference/` のどのマニュアルにも `PIC U` はありません。

<a id="hitachi-call-constants"></a>

## 日立 COBOL2002：CALL の引数としての定数（T0024、2026-12-23）

標準仕様編の CALL 文（10.8.4）は今も入手できませんが、拡張仕様編の 25.4.5 が CALL の取る定数を示しています：`BY CONTENT` と `BY VALUE` で取り、`BY REFERENCE` では取らず、`NULL` は `BY VALUE` だけです。以前の読み（定数は `BY VALUE` だけで `NULL` はない、16.3.2 による）は誤りでした。結論：[compatibility.md](../dialects/compatibility/README.md#constants-as-arguments-of-call-in-cobol2002)。

- **見つかったもの。**
  - 04-70 の言語 拡張仕様編（3021-3-605-60）、25.4.5「CALL 文の引数指定の拡張」、p. 502：形式で `定数3` が `BY CONTENT`、`定数4` が `BY VALUE` の下にあります。構文規則 1「定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる」。一般規則 3：`定数3` は `[BY REFERENCE]` で受け取られ、「(a) 英数字定数：指定した定数と同じ長さの項目 (b) 数字定数／表意定数 ZERO：4 バイトの 2 進項目 (c) 浮動小数点定数：USAGE COMP-2 の項目」。「標準仕様編 10.8.4 CALL 文」を参照しています。
  - 同じ文が 3021-3-605-40（p. 426）と -50（p. 503）の 25.4.5、3020-3-D45-Q0（2017。PDF と HTML ページ GD450550、図 ZU352700.GIF）の 26.4.5、3020-3-D45-J0（2013。HTML ページ GD450532、同じ図の描き直し）の 24.4.5 にあります。
  - 25.1.4 表意定数（POINTER 項目）、一般規則 1 (e)：NULL は「CALL 文，INVOKE 文の BY VALUE に指定する定数」に書けます（04-70 p. 484。-Q0 の 26.1.4、GD450535。-J0 の 24.1.4、GD450517）。
  - 使用の手引 手引編 3021-3-602-50、17.1.3 (2)「CALL 文での定数指定の引数」、pp. 345-346、-30 と -40 も同じ：「数字定数，および ZERO は 4 バイトの 2 進形式」「浮動小数点数字定数は，倍精度浮動小数点形式」「AIX(32)，Linux(x86)の場合，NULL はポインタ（4 バイト 2 進形式）」「AIX(64)，Linux(x64)の場合，NULL はポインタ（8 バイト 2 進形式）」。表 17-1 は定数ごとに受け取れる項目を示し、`NULL` は指標、アドレス、ポインタの項目です。このページは `BY VALUE` だけを扱い、Windows での `NULL` の大きさは書いていません。
  - 3020-3-D45-Q0 で 10.8.4 を挙げるほかのページが加えるのは：USING の浮動小数点項目（6.8.2 (3)）、19〜38 けたの項目（21.9.5、21.11.2）、動的長基本項目（22.6.2）、OLE オブジェクト（18.4 (2)）、プログラム名（26.1.6）、`NULL`（26.1.4）、`-UscoreStart` での下線付き定数（26.4.6）だけです。使用の手引が 10.8.4 (3) を挙げるのは CALL での例外についてだけです。
- **探したが見つからなかったもの**（10.8.4 そのもの）：
  - `reference/hitachi/`（COBOL2002 の PDF 七つ）の全文で「10.8.4」：上の参照だけ。
  - Web 検索、2026-12-23：「COBOL2002 言語 標準仕様編 CALL文 10.8.4」「site:itpfdoc.hitachi.co.jp COBOL2002 CALL文 BY CONTENT 定数」「"標準仕様編" COBOL2002 日立 CALL文 PDF」「日立 COBOL85 言語 マニュアル CALL文 itpfdoc」「itpfdoc.hitachi.co.jp manuals link cobol_CDRM」：拡張仕様編、使用の手引、ユーザーズガイドの各版だけ。
  - https://itpfdoc.hitachi.co.jp/manuals/link/cobol_CDRM3203A0/、CD-ROM のファイル：知られているのは `WUSERS2/c3D4290.PDF`（使用の手引 手引編 3000-3-D42-90、2011、UNIX。テキスト層に使える日本語がない）だけ。フォルダは 302 で一覧に飛び、一覧は 401 を返します。推測した名前（`WUSERS1`、`WUSERS3`、`WLANG`、`WSTD`、`WEXT`、`WGRAM`、`WREF` など、`c3D40`…`c3D45` + `90`）：404。Wayback CDX で `itpfdoc.hitachi.co.jp/manuals/link/`：`cobol_CDRM3203A0` の下はその PDF と `WUSERS2.epub` だけ。
  - https://itpfdoc.hitachi.co.jp/manuals/3000/ の 3000-3-D40、D41、D43、D44 の PDF（版 10〜90 と A0〜M0）：404。
  - 2026-12-17 と -18 の標準仕様編の検索（[hitachi-functions](#hitachi-functions)）は繰り返していません。
- **ダウンロードしたもの。** `reference/hitachi/3020-3-d45-j0/` と `3020-3-d45-q0/`：上の HTML ページとその図、目次ページ GD450001。
- **Cobaltite にとっての意味。** T0339 で対応済み：`calls.numeric-literals = "hitachi"` は `BY CONTENT` の定数を受け付け、`BY REFERENCE` の定数を拒否します。`calls.null-arguments = "pointer-by-value"` は `NULL` を `BY VALUE` でだけ受け付けます。理由には 25.4.5 を挙げます（[compatibility.md](../dialects/compatibility/README.md#constants-as-arguments-of-call-in-cobol2002)）。表 17-1 は、テキスト層に日本語がないため、3021-3-602-50 を描画した 345-346 ページから読みました。

<a id="ibm-numcheck-arith-extend-gnucobol-callfh-remove"></a>

## IBM の ABD 付き NUMCHECK と ARITH(EXTEND) の浮動小数点、GnuCOBOL の CALLFH と REMOVE（T0047、2026-12-23）

`ABD` 付きの `NUMCHECK` は、2 進項目でもゾーン 10 進やパック 10 進の項目でも拒否のままです。`ARITH(EXTEND)` の浮動小数点は、マニュアルが `ARITH(COMPAT)` と同じにする場合だけ実行します。GnuCOBOL では単独の `CALLFH` と `CALLFH"EXTFH"` を受け付け、ほかのハンドラーと `REMOVE` は拒否のままです（[compatibility.md](../dialects/compatibility/options.md#ソース中のオプション)）。

- **NUMCHECK、書かれていること。** 6.4 の Programming Guide（SC27-8714-03）の "NUMCHECK"、388-392 ページ：各文がデータを使う前の "sending data items" の検査；ZON、PAC、BIN（"similar to ON SIZE ERROR" のコード、COMP-5 は除く）、ALPHNUM、LAX、MSG、ABD；コンパイル時に無効とわかる検査は "a compile-time error-level message" になり、"the check is removed regardless of whether MSG or ABD is in effect"；"There may be fewer messages at higher OPT levels"（389 ページ）。"Checking for incompatible data"、53-54 ページ：クラス検査は符号も NUMPROC に照らして調べます。
- **NUMCHECK、6.4 の Migration Guide（GC27-8715-03）。** xl ページ（6.3 の変更）："invalid data found at compile time will produce a compile-time error message and the check will be removed"；172 ページも同じ；xli ページの PH08642（冗長な検査の削除、一部はコンパイル時）、PH11667（TRUNC(BIN) での BIN）。異常終了の IGZ メッセージは示されていません。
- **NUMCHECK、書かれていないこと。** 添字、部分参照の指定、DISPLAY や比較のオペランド、OCCURS DEPENDING ON の目的語、PERFORM TIMES や VARYING、SET、GO TO DEPENDING ON が "sending data item" かどうか；コンパイラーがコンパイル時に見つけて取り除く検査はどれか。調べたもの：6.4 と 6.2 の Programming Guide（SC27-8714-01）、6.4 の Language Reference（NUMCHECK なし）、6.4 と 6.5 の Migration Guide（GC27-8715-04）、6.4 の Performance Tuning Guide（SC27-9202-02、22 ページ："IS NUMERIC class tests ... whenever a numeric data item is used as a sender"）。
- **ARITH(EXTEND)、書かれていること。** 6.4 の Programming Guide、794-800 ページの "Intermediate results and arithmetic precision" と "Floating-point data and intermediate results"：拡張モードでは "if all receivers and operands are COMP-1 data items and the expression contains no multiplication or exponentiation operations" なら単精度、COMP-1 か COMP-2 だけで COMP-2 が少なくとも 1 つありそのような演算がなければ倍精度、"in all other cases, extended precision"；互換モードでは同じ条件で単精度、ほかは倍精度。したがってこの 2 つの場合はどちらのオプションでも同じに計算され、Cobaltite はそれを実行します。
- **ARITH(EXTEND)、書かれていないこと。** 拡張精度の各演算が 16 進数を何桁保ち、どう丸めるか；固定小数点の受け取り側が何桁を受け取るか（"Conversions and precision" には COMP-1 の 9 と COMP-2 の 18 だけ）；拡張精度での浮動小数点の関数の結果。調べたものは上と同じ；Principles of Operation（SA22-7832-13）は命令を説明しますが、コンパイラーがどれを使うかは示しません。
- **GnuCOBOL の CALLFH、cobc 3.2 で実測**（Windows の MSYS2 版）：`$SET CALLFH`、`CALLFH"EXTFH"`、`CALLFH(EXTFH)`、`CALL-FH "EXTFH"`、`>>SET CALLFH"EXTFH"` では `cobc -C` は `cob_extfh_*` の呼び出しを生成せず、ないときと同じです。`-fcallfh=EXTFH` も同じです。`CALLFH"MYFH"` と `CALLFH"extfh"` は OPEN、WRITE、READ、CLOSE のたびにそのプログラムを呼び出し（`cob_extfh_open (MYFH, …)`）、それがないとリンクに失敗します。`NOCALLFH` は前のハンドラーを取り消しません。GnuCOBOL 3.2 のマニュアルにあるのは "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module" だけです；テストスイート（`run_file.at`）は `-fcallfh=EXTFH` で "back to our own EXTFH entry point" とし、C のハンドラー `TSTFH` でもコンパイルします。
- **GnuCOBOL の REMOVE、cobc 3.2 で実測。** どの `$SET REMOVE` でも（"TITLE"、(TITLE)、予約語でない語；`-std=default`、`mf`、`ibm`）、Windows では cobc はメッセージなしに状態 127 で終わり、Linux（EC2 の版）では "unknown (signal)" と浮動小数点例外になります。マニュアルは REMOVE を説明していません（`-fno-reserved=word` だけ）；`syn_misc.at` はこの形式を有効としていますが、そのテストはほかの行のためにコンパイルに失敗します。

## 定数の分離符：`&` の前後の空白とほかのベンダー（T0321、2026-12-23）

- **Micro Focus の現在のページ。** Concatenation Expressions（HRLHLHCLANU014F006、Enterprise Developer 2.1 から 11.0）は空白について何も述べていない。Separators（HRLHLHCLANU904）は終了区切り記号の後に来てよいもの、開始区切り記号の前に来てよいものを挙げており、`&` はその中にない。
- **Micro Focus の古いページ。** MPE/iX 5.0 向けに再版された COBOL for UNIX の Language Reference（`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-6.htm`、1994 年 4 月版）の "Definition of the Concatenation Operator"：「&」は直前と直後に分離符の空白が必要。Net Express 3.0 の `lrclan` と Mainframe Express 3.0 の `lhclan` は現在のページと同じで、空白の規則はない。
- **ほかのベンダー。** ISO/IEC FCD 1989:2001 8.7.3（p. 120）、NetCOBOL V11.1 Language Reference 1.2.1（p. 3）、RM/COBOL 12 Language Reference Manual の Separators（p. 6、7）。`&` は分離符ではない。
- **ほかの方言の分離符と演算子。** ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4（p. 2-8、2-9）、p. 6-6、RM/COBOL 12 の p. 6、7、205、NetCOBOL V11.1 の p. 2、3、242、ILE COBOL 7.3（SC09-2539-09）の p. 40、228、NonStop COBOL 862332-003 の p. 58、274、IBM Enterprise COBOL 6.4 の p. 50、267。
- **Hitachi。** `reference/hitachi/` の COBOL2002 マニュアル（拡張仕様編 3021-3-605、使用の手引 3021-3-602、3000-3-D55、3000-3-D70、3020-3-D45）は、VOS3 互換のオプション（`-V3RecEased,QuoteCheck`）を除いて分離符について述べていない。拡張仕様編は標準の文法を「COBOL2002 言語 標準仕様編」に譲る。関連マニュアルは 3021-3-600 から 3021-3-609（PDF から書名は取り出せない）で、600 から 605 のうちオンラインにない唯一の 3021-3-604 をその巻とみなす。itpfdoc.hitachi.co.jp（2026-12-23）では 3021-3-600（`3021360010`）、3021-3-601（`3021360110`）、3021-3-603（`3021360310`）、3021-3-605（`3021360560`）の HTML は応答するが、NN が 00 から 99 の `manuals/3021/30213604NN/INDEX.HTM` と NN が 00 から 60 の `H03604NN.PDF` は 404 であり、Wayback Machine の CDX は応答しなかった。3021-3-605-60 のはじめに（`GD450002.HTM`）は、COBOL2002 が「COBOL2002 規格（ISO/IEC 1989:2002）の主な機能に対応」し、COBOL85 互換のオプションでは ISO 85 の上位水準に準拠すると述べる。したがって PM の決定（未知の規則は受け入れない）どおり、Hitachi は ISO 2002 の 8.3.2 と 8.7 により報告する。

<a id="rm-run-rules"></a>
## RM/COBOL：プログラムを実行する規則（T0040、2026-12-24）

すべてのプログラムが必要とする 6 つの規則を RM/COBOL 12 のマニュアルから決めました。残りの 23 はマニュアルになく、それに依存する部分だけを拒否します（[RM-run.toml](../../../crates/cobaltite-rules/rules/RM-run.toml)）。

- **決まったもの**（Language Reference Manual 第 2 版「LRM」、User's Guide 第 2 版「UG」）：
  - `run.division-by-zero = "undefined"`：ゼロ除算は「always causes a size error condition」で、SIZE ERROR がなければ受け取り側は「are undefined」です（LRM p. 202）。
  - `run.invalid-zoned = "error"`、したがって `run.zoned-moves = "by-value"`：「No checking is done ... results are undefined」（LRM p. 203、Incompatible Data）。
  - `run.return-code = "s9(4)-binary"`：RETURN-CODE は `PICTURE S9999 COMP-4` です（LRM p. 21）。RM/COBOL は「treats index data items as if they contained occurrence numbers」（LRM p. 407）ので、指標データ項目は出現番号を 4 バイトで持ちます（UG p. 168）。
  - `run.data-without-value = "spaces"`：埋め文字（既定は空白）は WORKING-STORAGE の VALUE のない項目に入ります（F オプション、UG p. 205、FILL-CHARACTER、UG p. 367）。EXTERNAL レコードもそのような項目ですが、規則では LOW-VALUES になるため拒否します。
  - `run.length-digits = "as-needed"`：LENGTH OF は「may be used wherever an integer literal may be used」（LRM p. 17、p. 149）。
- **マニュアルにないもの**（必要なところで拒否）：
  - `run.arithmetic`：COMPUTE 以外では作用対象の合成桁数が最大 30 桁（LRM pp. 201, 292）、「The maximum guaranteed precision for mathematical calculations is 36 decimal digits」で、べき乗は 18 桁です（UG p. 448）。商が小数を何桁持つか、それより長い中間結果をどう切るかは書かれていません。加算、減算、乗算だけで各結果が 30 桁以下の式は規則のどの値でも正確に計算されるため実行し、除算、べき乗、それより長い結果は拒否します。
  - `run.comp-5`：COMP-5 は機械のバイト順の BINARY で（LRM pp. 143-144）、合う値がありません。`run.program-names`：CALL は名前が「matches」するプログラムを探しますが（UG p. 240）、大文字小文字を区別するかは書かれておらず、語であるプログラム名の値は大文字です（LRM p. 21）。`run.accept`、`run.display-numbers`、`run.pointers`、すべてのファイルが依存する 5 つの `run.files.*`、RM/COBOL に該当機能がない規則（関数、Debug、Report Writer、表の SORT）：RM-run.toml を参照。
- **算術について探したが答えがなかったもの**：`reference/rm-cobol/` の 7.5、8.0、9 の言語リファレンスと 7.5、8.0、9 のユーザーズ ガイド（7.5 と 8.0 の UG も 36 桁、「Arithmetic Statements」に中間結果の説明なし）、11 と 12.07 から 12.14 の補足、10.01 の readme（算術については Table 20（p. 204）の訂正と、PICTURE より少ないバイトの 2 進項目の SIZE ERROR の修正 1066808 のみ）。DIVIDE の、商と被除数が 19 桁を超えると「the accuracy of the REMAINDER data item may be greater than that obtainable by the use of a COMPUTE statement」という記述（LRM p. 316、7.5 と 8.0 も同じ）は COMPUTE の制限をうかがわせますが、その内容は書かれていません。
- **テスト**：`run_rules_from_the_manuals` と `run_rules_not_told`（cobaltite-rules、`tests/rm_cobol.rs`）、`programs_run_with_the_rules_of_rm_ug448`、`arithmetic_not_told_lrm_p201`、`incompatible_data_lrm_p203`、`bytes_of_index_data_items_lrm_p145`、`return_code_lrm_p21`、`refused_where_a_rule_is_not_told`、`files_not_told`（cobaltite-interp、`tests/rm_cobol.rs`）。

<a id="condition-name-relation-object-t0423"></a>
## 比較条件の目的語としての条件名（T0423、2026-12-25）

条件名またはスイッチ状態名を比較条件の目的語として書いたもの（`IF A = F-ON`、`A = 3 OR = F-ON`、`EVALUATE A WHEN = F-ON`）は、何も実行する前に拒否する。T0423 より前は条件だけとして実行され、比較が落ちていた。GnuCOBOL では、cobc 3.2 が受け付ける書き方を点 `UDT044` とする（[unspecified-behaviour.md](../unspecified-behaviour.md)）。

- **規則**：比較条件の作用対象は識別子、定数、算術式（および指標名）であり、条件名はそのどれでもない。
  - Micro Focus：Relation Condition、HRLHLHPDF60A（ED 2.1 en）。
  - ANSI X3.23-1985 6.3.1.1、VI-54。ISO/IEC FCD 1989:2001 8.8.4.1.1.1。
  - IBM Enterprise COBOL 4.2 Language Reference、「General relation conditions」、p. 279。
  - ACUCOBOL-GT 8.1.3 Reference Manual、6.3.1、pp. 6-8 から 6-9（「an arithmetic expression, a data name, or a literal」）。
  - GnuCOBOL：GnuCOBOL Manual 3.2-dev に比較条件の節はない。
  - ほかの方言：調べたマニュアルを挙げるメッセージで拒否する。
- **GnuCOBOL 3.2**、-std=default、mf、ibm、cobol85 で実測。スイッチは `COB_SWITCH_1` のオフとオンで測った：
  - 演算子とその NOT を落とし、警告なしに条件だけを取る（`UDT044`）：省略形の後の条件名、`A = 3 OR = C`、`A = 3 OR NOT = C`、`A = 3 AND = C`、`A > 3 OR < C`、`A = 3 OR NOT < C`。スイッチ状態名は `A = S`、`NOT A = S`、`(A = S)`、`NOT (A = S)`、`A NOT = S`、`A > S`、`A = 3 OR (A = S)`、`A = 3 OR NOT A = S`、`A = 3 OR [NOT] = S`、`EVALUATE A WHEN = S`、`WHEN NOT = S`。
  - 「invalid expression: unfinished expression」：主語のある条件名、`A = C`、`A NOT = C`、`F-ON = A`、`A = 3 OR A = C`、`A = 3 OR NOT A = C`、`A = 3 OR (A = C)`。WHEN の演算子の後、`WHEN = C`、`WHEN NOT = C`。括弧内の最初で主語がないもの、`A = 3 OR (= C)`、`A = 3 OR ((= C))`、`A = 3 OR (= S)`。
  - 「unknown (signal)」、コンパイラが止まる：条件が NOT または括弧で始まるときの主語のある条件名、`NOT A = C`、`NOT (A = C)`、`(A = C)`、`((A = C))`。WHEN の括弧内の目的語はすべて、`WHEN (= C)`、`WHEN (= S)`、`WHEN (= 2)` でも同じ。
  - 「syntax error」：WHEN の中の省略形、`WHEN = 3 OR = C` と `WHEN = 3 OR = S`。
  - `EVALUATE A WHEN F-ON`：「invalid use of 88 level in WHEN expression」（Cobaltite は以前から拒否）。
  - `A = 2 OR F-ON`、`A = 3 OR NOT F-ON`、`NOT A = 2 AND F-ON`：OR や AND の後に演算子なしで書いた条件名は独立した条件である（HRLHLHPDF60Q）。Cobaltite も cobc と同じく実行する。
- **テスト**：`condition_name_as_relation_object_is_refused_hrlhlhpdf60a_vi_54`、`operator_before_a_condition_name_of_gnucobol_udt044`（cobaltite-interp、`tests/programs.rs`）。

<a id="abbreviation-past-condition-name-t0427"></a>
## 条件名の後の省略された比較条件（T0427、2026-12-25）

同じ並びの中で条件名またはスイッチ状態の後にある省略された比較条件（`A = 1 OR F-ON AND = 3` の `3`）には主語がなく、何も実行する前に拒否する。T0427 より前は条件名の前に書かれた主語と演算子を挿入し、A を 3 と比較していた。GnuCOBOL では cobc 3.2 がそれらを挿入するので、点 `UDT045` とする（[unspecified-behaviour.md](../unspecified-behaviour.md)）。

- **規則**：省略された主語と比較演算子の挿入は、完全な単純条件に出会ったところで終わる。
  - Micro Focus：Abbreviated Combined Relation Conditions、HRLHLHPDF60Q（ED 2.1 en）。
  - ANSI X3.23-1985 6.3.3、VI-61。ISO/IEC FCD 1989:2001 8.8.4.2.4.3、一般規則 1（p. 138）。
  - IBM Enterprise COBOL 4.2 Language Reference、"Abbreviated combined relation conditions"、規則 10b、p. 297：「a condition-name」に出会うと挿入は終わる。
  - ACUCOBOL-GT 8.1.3 Reference Manual、6.3.8、p. 6-16。
  - GnuCOBOL：GnuCOBOL Manual 3.2-dev には比較条件の節がなく、OpenCOBOL 1.1 Programmer's Guide（6.1.4.2.6、p. 6-8）は `A = 1 OR 2 OR 7` を示すだけである。
  - その他の方言：調べたマニュアルを挙げるメッセージで拒否する。
- **GnuCOBOL 3.2**、-std=default、mf、ibm、cobol85 で実測（A は 3、次に 4。F-ON は真。スイッチは `COB_SWITCH_1` をオフとオンで）。試したすべての書き方で、条件名の前に書かれた主語と演算子を警告なしに挿入する（`UDT045`）：
  - `A = 1 OR F-ON AND = 3`、`A > 5 OR F-ON AND 2`（`A > 2` として）、`A = 1 OR F-ON OR > 3`。
  - NOT の後：`A = 1 OR NOT F-ON AND = 3`、`A = 1 OR F-ON AND NOT = 3`、`A = 1 OR F-ON AND NOT 3`（`NOT A = 3` として）。
  - 括弧の中 `A = 1 OR (F-ON AND = 3)`、および WHEN の中 `EVALUATE A WHEN = 1 OR F-ON AND = 3`。
  - スイッチ状態の後：`A = 1 OR S-ON AND = 3`、`A = 1 OR S-ON OR 3`。
  - `UDT044` が単独で取る条件名の後：`A = 3 OR = F-ON AND = 4`、`A = 1 OR = F-ON AND = 4`、`A = 1 OR = F-ON AND 4`、`A = 1 OR = S-ON AND = 4`（-std=default、mf、cobol85）。`measured` は両方の点を受け付ける。
- **テスト**：`abbreviation_after_a_condition_name_is_refused_hrlhlhpdf60q_vi_61`、`abbreviation_after_a_condition_name_of_gnucobol_udt045`（cobaltite-interp、`tests/programs.rs`）。

## ソースの改行（T0411、2026-12-25）

CR LF と LF の両方、または単独の CR を含むソースがどの行を持つかを述べるコンパイラのページは、Micro Focus の `SOURCEFORMAT"TERMINAL"` のものだけです。CR または改行が行を終えます（GUID-69AC447D）。Micro Focus のほかの形式では点 `USR001` で、その `unguaranteed` はそのページと同じく読みます。GC 以外のほかの方言では `USR002` です（[docs/using/input/README.md](../using/input/README.md#line-endings)）。GnuCOBOL 3.2 は実測し、その読み方を GC の規則と `USR002` の `unguaranteed` の選択にしています。

- ISO/IEC FCD 1989:2001、6 Reference format、規則 1c：行の意味は処理系が定めます。2014 と 2023 のサンプルはそれ以上探していません。
- Micro Focus のコンパイラ：ソースの行がどう終わるかについて見つかった唯一のページは `SOURCEFORMAT"TERMINAL"` のページです："The line ends when a carriage-return or new-line is found"（GUID-69AC447D、"Source Formats"、Enterprise Developer 2.3 Update 1、2.3 Update 2、3.0、4.0、Visual COBOL 2.3 Update 2 から 4.0 と 11.0、日本語の Enterprise Developer 2.3 Update 1 の `BKUSUSCOMPS033`）。TERMINAL はここでは読まず、FIXED、VARIABLE、FREE のページはこれについて何も述べていません。
- Micro Focus のファイル ハンドラ（ソースの根拠にはならない）：既定ではすべての環境で LF が行順ファイルのレコード終端で、単独の CR が終端だったのは V3.1 より前の DOS と Windows だけです（Server Express 4.0 SP2 classic/fhcnfg.htm 6.3.1 L2、Object COBOL 4.1 fhmisc.htm 12.2.2、Server Express 1.0 と 2.0 の fhcnfg.htm）。行順ファイルはプログラムが "source or text files" を読むためのものです（classic/fhfile.htm 15.2.1、Server Express 2.0 fhfile.htm 14.2.1）。これはプログラムが読むものであり、コンパイラが受け取るものではありません。
- Net Express 3.0、UNIX Option、Import Wizard："Convert UNIX Text file to PC" はコピーのときにテキスト ファイルの行終端を変換します（uoimpt.htm、supportline.microfocus.com/documentation/books/nx30books/ の Wayback Machine 2012-03-26 のスナップショット）。変換が用意されていることは分かりますが、変換しないときにコンパイラが何をするかは分かりません。Net Express 5.1 のこのページは microfocus.com では今は別の場所にリダイレクトされ、Wayback Machine にも写しはありません。
- docs.rocketsoftware.com、2026-12-25 にその検索（`api/khub/clustered-search`）で "COBOL source file line feed"、"source file line endings"、"carriage return line feed source"、"source line carriage return character"、"illegal character in source carriage return"、"record terminator source program"、"x"0A" source file"、"end of record source file x"0D""、"line sequential files source text editor" を検索：上の TERMINAL のページ、行順ファイルのページ、メッセージ ガイドの LINE ADVANCING、ほかの製品（ChangeMan ZMF、Data Express）のナレッジ ベース記事だけでした。
- Web（DuckDuckGo）、2026-12-25："micro focus cobol compiler source file unix line endings CRLF"、"Net Express compile source UNIX line feed only"、"Visual COBOL compile source file LF only Windows"、"Server Express source file DOS carriage return compile error"、"micro focus cobol source file ^M carriage return compile"、community.rocketsoftware.com で "cobol source CRLF LF compile"：データ ファイルについてのスレッド（レコード末尾の `x'0D0A'`、RM/COBOL と ACUCOBOL の行順ファイル）と Enterprise Analyzer のソース形式についてのスレッドで、コンパイラがソースの行をどう終えるかについてのものはありませんでした。
- ローカルのマニュアル：日本語の Enterprise Developer 2.3 のページ（`x"0D0A"`、キャリッジ リターン、改行文字、改行）、英語の Visual COBOL 11.0 のページ（"record delimiter"、"new-line"、"line terminator"）、`reference/micro-focus/` 全体で "source" の近くの "line sequential"、"carriage return"、"line feed"。
- GnuCOBOL 3.2、`cobc -fsyntax-only`：LF の行を 1 つ含む CR LF ファイル、CR LF の行を 1 つ含む LF ファイル、注釈行に単独の CR がある CR LF ファイル、CR だけのファイル。LF と CR LF が行を終え、単独の CR は次の行を注釈につなげ、CR だけのファイルは 1 行になります（"line not terminated by a newline"）。

<a id="mf-syntax-rule-violations-t0412"></a>
## Micro Focus：括弧で囲んだ英数字項目と、数字項目への STRING INTO（T0406、T0410、T0412、2026-12-25）

`IF (A OF T1) NOT = (B OF T2)`（英数字項目）や `PIC 9(010)` 項目への `STRING ... INTO` をコンパイラがどう扱うかは、Micro Focus のどのマニュアルにも書かれていません。どちらも実際の 2.3 のプログラムではコンパイルされています。どちらも構文規則に反するので、点 `UDT042` と `UDT043` です（[unspecified-behaviour.md](../unspecified-behaviour.md)）。ISO、IBM、GnuCOBOL にはそれぞれの規則があります。

- **構文規則**（MF）：
  - 関係条件、ED 2.1 から 2.3 U2 と VC 2.3 U2 ja の HRLHLHPDF60A（日本語本文 HRLHLHDPF608）：作用対象は一意名、定数、または「the value resulting from an arithmetic expression」で、「[OSVS][VSC2] A nonnumeric literal can be enclosed in parentheses.」。VC 11.0 QIxrHjnntjA2fe1C1WBuqw、VC 12.0 vhwR3haDc2wyc8Tsy9uNTA、SE 5.1 と NE 5.0/5.1 の lhpdf60a.htm、NE 3.0 の lrpdf6.htm も同じです。
  - 算術式、ED 2.3 ja HRLHLPDF603 と VC 12.0 q0PTTUfJimHFzCIkocBJFw：その中の一意名は「must represent either numeric elementary items or numeric literals」。
  - STRING、ED 2.3 ja HRLHLHPDFC07 の規則 3、ED 2.1 en、NE 3.0 lrpdfc.htm、VC 12.0 hTLo1dF188xJCHq_aJW34Q、Level II COBOL Language Reference（1985 年 5 月、09-01991-08）p. 3-113：一意名-3 は「must represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause」。12.0 の DBCS と NCHAR のページ（~Vj0Ub_aNEfHnhVHJo6s_Q、RwWh9iJf73hMmMiR3_pErQ）と BS2000（ygEkgKgdeEnL_hcDhuftMw）も数字の受け取り側を加えていません。
- **コンパイラメッセージ**（MF）では動作が決まりません：
  - どの版もメッセージごとの重大度を示しません：SE 4.0 SP2 ja `classic/emsynt.htm` 第 2 節、ED 2.3 ja と 2.3 U2 の HRERRHSERR01、VC/ED 12.0 muu1742953140145。重大度は指令によって変わります。
  - レベル（HRERRHSERR02、12.0 ckk1742953108921）：S ではコードが生成されません。「E Error. The compiler will make an assumption about what you meant」ですが、どんな仮定かを述べるページはありません。HRCMRHCOML16（2.3 U2 ja）：S は 12、E は 8。BKCYCYFLAGS001F029：`cob` は既定で S 以上で止まります。したがって `cob` でビルドされた 2.3 U2 のプログラムはこれらの行で S レベルのメッセージを出していませんが、どんなコードが生成されたかはわかりません。
  - どちらの場合を名指すメッセージもなく、一般的な見出しだけです：COBCH0034「Operand operand should be numeric」（HRERRHSERR1D、12.0 jdf1742953142752）、COBCH0313「Invalid arithmetic expression」（12.0 bml1742953163069）、COBCH0036「Should be alphanumeric」（HRERRHSERR1F、12.0 dhp1742953142885）。どれも COBCH1108 や COBCH1025 のように仮定を述べていません。
  - CHANGE-MESSAGE（HRCDRHCDIR1S）、HIDE-MESSAGE（HRCDRHCDIR3J）、WARNING（HRCDRHCDIR77）と FLAG 系の指令（HRCDRHCDIR39、3A、3E、8Q）はメッセージの報告の仕方を変えるだけです。2.3 U2 の方言のページも他の指令のページ（HRCDR の全 344 ページ）も、作用対象を囲む括弧や STRING の受け取り側に触れていません。
- **他の方言**（規則であり、点ではありません）：
  - ANSI X3.23-1985：6.2.1（VI-51）と 6.3.1.1（VI-54）、算術式の一意名は数字。6.25.3（VI-131）規則 2 から 4、STRING の一意名-3 は USAGE DISPLAY、部分参照なし、編集なし、JUSTIFIED なしで、字類の規則はありません。
  - ISO/IEC FCD 1989:2001：8.8.1 と 8.8.4.1.1.1。14.10.39.2 規則 1、3、4（DISPLAY または NATIONAL）、一般規則 4a（英数字から英数字への転記、空白の補充なし）。CD 1.2 2009 14.9.39.2 も同じです。
  - IBM Enterprise COBOL 4.2 Language Reference：「Arithmetic expressions」p. 270、STRING 文 p. 462（DISPLAY、DISPLAY-1 または NATIONAL、編集なし、外部浮動小数点なし、JUSTIFIED なし）。
  - GnuCOBOL 3.2 を -std=default、mf、ibm、cobol85（STRING は cobol2002 も）で測定：`(A OF R) NOT = (B OF R)`、`(X) = (Y)`、`(X) = 'AB'`、`(Z) = N`、`(Z) = 12` は括弧がないものとして比較されます。STRING "12" "34" INTO PIC 9(010) VALUE 0 は 1234000000、"12" INTO PIC S9(4) VALUE -1 は -1201 です。編集項目、JUSTIFIED、2 進の受け取り側も受け付けてバイトを左詰めで入れますが、Cobaltite は ISO 2002 の規則 4 によりこれらを拒否したままです。
- **EVALUATE**（T0418）：括弧で囲んだ選択主体や選択対象も算術式なので、同じ規則がそこにも当てはまります。GnuCOBOL はここでも括弧がないものとして比較します。
  - MF：HRLHLHPDF903 の構文規則 6a（主体や対象は比較に使える正しいオペランドでなければならない）と一般規則 1c（算術式の値をとる）、および HRLHLPDF603。そこにある英数字項目は、主体、対象、NOT の後、入れ子、範囲のどこでも点 `UDT042` です。数字項目は算術式で、どの点にも当たりません。
  - ANSI X3.23-1985 6.13.3 構文規則 6a と 6.13.4 一般規則 1c（VI-85）、ISO/IEC FCD 1989:2001 14.10.12 構文規則 7a、Enterprise COBOL 4.2 Language Reference の EVALUATE 文 p. 356。比較条件のページを示して拒否します。
  - GnuCOBOL 3.2 を -std=default、mf、ibm、cobol85 で測定：`EVALUATE (X) WHEN 'AB'`、`EVALUATE X WHEN (Y)`、`EVALUATE (A OF R) WHEN NOT (B OF R)`、`EVALUATE (Z) WHEN 12`、`EVALUATE A WHEN (A OF R) THRU (B OF R)` は括弧がないものとして比較され、GC 方言も同じです。
  - 未解決：cobc は括弧で囲んだ数字と英数字項目の比較（`IF (N) = Z`、`EVALUATE (N) WHEN (Z)`）も等しいとしますが、Cobaltite は拒否します（T0422）。
- **検索したが結果なし**（2026-12-25）：
  - ローカル：SE 4.0 SP2 ja `classic/emsynt.htm`（全構文メッセージ）、ED 2.3 U2 ja の HRCDRHCDIR 全 344 ページ、ED/VC 2.3 と 2.3 U2 ja の重大度、`vcedmessages-12.0-en/toc.json` の COBCH 見出し 1939 件（parenth、STRING、receiv、treat、assumed、ignored）、Level II COBOL 1984 と 1985、reference/micro-focus の ED 2.1 en/ja、2.2、2.2 U1/U2、2.3、2.3 U1/U2 ja、VC 2.3 U2 ja、11.0、12.0、NE 3.0/4.0/5.0/5.1、SE 5.1。
  - Web：amc `ED23/html/HRERRHSERR00` は 404（208 個の ID が 404）、`01`、`02`、`1D`、`1F` は 200。`ED23U2/Eclipse/HRERRHSERR02`、`1D`、`1F`、`HRCMRHCOML16`、`BKCYCYFLAGS001F029` は 200。`ED23U2/html`、`VC23U2/html`、`VC23/html`、`CS23/html` は 404。上記の docs-be 12.0 API のページ。Web 検索「Micro Focus COBOL STRING INTO numeric receiving field」「COBCH0034 OR COBCH0036 severity」：関係する結果なし。
- **テスト**：`alphanumeric_items_in_parentheses_are_refused`、`alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903`、`string_into_a_number_is_refused`（cobaltite-interp、`tests/micro_focus.rs`）、`alphanumeric_item_in_parentheses_by_dialect_vi_51`、`alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85`、`string_into_a_number_by_dialect_vi_131_hrlhlhpdfc07`（`tests/programs.rs`）、`operand_errors_are_told_at_the_operand_hrlhlhpdf903`（cobaltite-cli、`tests/copy_positions.rs`）。

<a id="conditions-where-read-t0418"></a>
## ある方言だけの条件：読んだ場所で実行または拒否（T0418、2026-12-25）

文法がある方言だけに受け付ける 6 つの条件は、読んだ場所でそれぞれのページを示して決まり、それより前には何も実行されません。1 つは実行され、残りは拒否されます。`IS OMITTED` と `IS INSTANCE OF` は T0426 から実行されます。

- **実行**：ACU の `EVALUATE ... WHEN = cond`、「[=] cond-obj」（ACUCOBOL-GT 8.1.3 Reference Manual、EVALUATE、pp. 6-221～6-223、構文規則 2 と 9b、一般規則 1c と 2b）。条件の真理値を主体の真理値と比較します。主体は TRUE、FALSE または条件でなければならず、値の主体に対しては拒否します。
- **拒否**：
  - GC の `XOR`：GnuCOBOL Manual 3.2-dev、Appendix B、p. 64（「XOR ... No」）。cobc 3.2 は「'XOR' is a reserved word, but isn't supported」と報告します（-std=default、mf、ibm で測定）。
  - マネージ COBOL の `CONTAINS`：GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16。マネージ COBOL は実行しません。
  - Hitachi のデータベース条件（`CURRENT IS NULL`）：3021-3-605-60、19.1.2 (12)、pp. 372-373。そのようなデータベースはありません。
- **その後実行（T0426）**：`IS OMITTED` は MF と GC の規則で実行し、ほかの方言の規則では拒否します。MF の `IS INSTANCE OF`。[省略引数条件と INSTANCE OF 条件](#omitted-and-instance-of-t0426)を参照。
- **テスト**：`equals_before_a_condition_of_acu_p_6_221`、`conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l`（cobaltite-interp、`tests/programs.rs`）、`contains_is_refused_guid_cf8f85bd`（`tests/micro_focus.rs`）。

<a id="omitted-and-instance-of-t0426"></a>
## 省略引数条件と INSTANCE OF 条件（T0426、2026-12-25）

どちらもページのとおりに実行し、ページが述べないことは拒否します（[execution.md](../dialects/compatibility/execution.md#the-omitted-argument-condition)、[oo-micro-focus.md](../dialects/compatibility/oo-micro-focus.md#the-instance-of-condition)）。

- `IS OMITTED`、Micro Focus：HRLHLHPDF60L（英語の Enterprise Developer 2.1、日本語の Enterprise Developer と Visual COBOL 3.0～11.0。ここにある 2.1～2.3 の日本語のページにはない）。ISO/IEC FCD 1989:2001 8.8.4.1.7 と同じ文（構文規則 1、一般規則 1a～1c）。FCD の 14.10.4 `CALL` 文、一般規則 11 と 12（p. 432）も参照。
- `IS OMITTED`、GnuCOBOL：
  - GnuCOBOL Manual 3.2-dev（`reference/gnucobol/gnucobol-manual.pdf`）：「omitted」を検索。予約語の `OMITTED` と例外 EC-PROGRAM-ARG-OMITTED、EC-FUNCTION-ARG-OMITTED、EC-OO-ARG-OMITTED だけで、この条件はない。
  - OpenCOBOL 1.1 Programmers Guide（2009、`reference/gnucobol/opencobol-programmers-guide.pdf`）、6.1.4.2.2、注 6、p. 6-6：`OMITTED` の字類条件で、その識別子は「must be a LINKAGE SECTION item defined on the USING clause」。
  - cobc 3.2、`-std=default` と `mf`、2026-12-25 に測定：`OMITTED`、省略した末尾の引数、省略されたまま渡したパラメータ、`BY REFERENCE` の `NULL` は省略されたものになる。`WORKING-STORAGE` の項目、パラメータの下の項目、`USING` にない `LINKAGE` の項目に対する `IS OMITTED` はメッセージなしでコンパイルされる。`USING` のある主プログラムは拒否される（「executable program requested but PROCEDURE/ENTRY has USING clause」）。
- `IS INSTANCE OF`、Micro Focus：HRLHLHPDF60M（英語の Enterprise Developer 2.1、日本語の Enterprise Developer 2.1～11.0 と Visual COBOL 2.3 Update 2～11.0）。一般規則 2（`FACTORY` があり `ONLY` がない）は「the factory of the class named by class-name-1」についてだけ述べ、規則 4 は「and not one of its subclasses」を加える。そのためサブクラスのファクトリはここで拒否する。
- `IS OMITTED`、渡すこと（T0426 のレビュー）：HRLHLHPDF60L の一般規則 1c は渡し方を指定せず、FCD 14.10.4 の一般規則 12 は「as an argument」の使用だけを除外しています。そのため Micro Focus では、省略されたパラメータを全体のまま `BY CONTENT` や `BY VALUE` で渡しても省略です。
- `IS OMITTED`、GnuCOBOL、2026-12-25 に再測定（cobc 3.2、`-std=default` と `mf`）。点 `UCA001` と `UCA002` のため：
  - 省略されたパラメータを `BY REFERENCE` で渡す：省略。`BY CONTENT`：「attempt to reference invalid memory address (signal)」。`BY VALUE` には到達せず。
  - `NULL` を `BY REFERENCE`、`BY CONTENT`、どちらもなしで渡す、アドレスのない `BASED` 項目、`USING` にないアドレスのない `LINKAGE` 項目：省略。
  - パラメータの `SET ADDRESS`（T0426 の 2 回目のレビュー）：省略されたパラメータに `WORKING-STORAGE` 項目のアドレスを与えると省略ではなくなり、`BY REFERENCE` で渡すと呼ばれたプログラムはその項目を得る。あったパラメータを `NULL` にすると省略になり、渡すと省略として届く。
- Micro Focus の版。`reference/micro-focus/` で「omitted-argument」「instance-of」と文「The simple conditions are」（lrpdf6、lhpdf609）を検索：
  - 省略引数条件があるもの：Net Express 4.0 と Server Express 4.0（lrpdf6）、Server Express 4.0 SP1 から 5.1 WP2、Net Express 5.0 と 5.1 WP1、Mainframe Express 3.0（lhpdf609、lhpdf60l）。INSTANCE OF 条件：同じ本の lhpdf60m と、Net Express 4.0 と Server Express 4.0 の lrpdf6 の「Instance-of Condition」。
  - どちらもないもの：HP MPE/iX 5.0 の COBOL 3.2（language-reference-44）、Object COBOL 4.1 と UNIX 版 4.1.20、Object COBOL Developer Suite 4.1.40 と 4.2、Net Express 3.0 と 3.1、Server Express 1.0 から 2.2 SP1、Mainframe Express 2.5 SP1（lrpdf6：「relation, class, condition-name, switch-status, and sign conditions」）。
- NilObject：「A null object handle is always taken to refer to the NilObject」（"OO Programming with Object COBOL" 10.6.1）。そのクラス "nil" は Base を継承する（`class-id. nilobject ... inherits from base`、Personal COBOL for Windows 1.1 の nil.cbl、`reference/micro-focus/personal-cobol-1.1/`）。

<a id="mf-cobdir-place"></a>
## Micro Focus：COBDIR の中の cobol.dir と cobopt の場所と、directives.mf

バージョンごとのページが示す場所は異なり、ページが見つからないバージョンもあります。結論：[options.md](../dialects/compatibility/options.md)。

- `cobol.dir` が `$COBDIR` にある：COBOL for UNIX（HP MPE/iX 5.0、COBOL 3.2）の system-reference-1-39、Server Express 4.0 SP2（10.2.6.2.1）、5.0、5.1（9.2.6.2.1）の cycobc、amc.rocketsoftware.co.jp の Server Express についての FAQ SX02007、Enterprise Developer 2.1、2.2、2.2 Update 1、2.3 の HHBUCHCOMP09。
- `cobol.dir` が `$COBDIR/etc` にある：Enterprise Developer 2.2 Update 2 と 2.3 Update 1、Visual COBOL 2.3 Update 2、3.0 ～ 11.0 の HHBUCHCOMP09、12.0 の dee1742952353017。したがって 2.3 のページは、その前と後のページと一致しません。
- `cobopt`：system-reference-1-39 では `$COBDIR/cobopt`、Server Express 4.0 SP2、5.0、5.1 の cycobc では `$COBDIR/etc/cobopt`。
- ファイルのパスとしての `COBOPT`：Server Express 4.0 SP2 の cyaenv と cycobc、system-reference-2-78、Server Express 2.0.11 と 2.2 SP1 の dbedb2（`COBOPT=pathname/filename`）。
- `directives.mf`：9.0 ではテクノロジ プレビュー（GUID-F4E050FE、GUID-6CA90745、GUID-10EA0775）。10.0 の ocv1760453527613、11.0 の abv1742951388503、12.0 の yqb1776857029111、chw1776857187575、syf1742953090009。8.0 の日本語の目次にはありません。10.0 と 11.0 の日本語のページは amc.rocketsoftware.co.jp になく（404）、11.0 の日本語の GUID-BC811861 はこれに触れていません。11.0 の英語の iqb1742952353169 は触れています。
- `cobol.dir` の場所を探して見つからなかったところ：`reference/micro-focus/` の Object COBOL 4.1、Net Express 3.0 ～ 5.1、Server Express 1.0 ～ 4.0 SP1。amc.rocketsoftware.co.jp の VC21、VC22、VC22U1、VC22U2、VC23、VC23U1 の下の `cycobc.htm` と HHBUCHCOMP09（ありません）。
- `directives.mf` のページが述べていないこと：どのフォルダにも `@root` がないとき、ブロックの後の `@root`（`mfcrown lint` は警告します。12.0 の quc1743088039063）、最初のパターンより前の指令、1 行に複数の指令、フォルダの外のソース、複数のフォルダにある構成、設定されていない変数。探して見つからなかったところ：
  - 上に挙げた 9.0 ～ 12.0 のページと、順序（yrq1743705125260、kdj1743377586382、iqb1742952353169）、フォルダ（syf1742953090009、acq1743705956004、eab1743378350130）、書式（tqm1743705955857、cdq1761133693009、edi1742953089859、chw1776857187575）、例（oex1742953089935）、構成（11.0 と 12.0 の pby1745568686328。9.0 と 10.0 にはありません）のページ
  - Visual Studio Code 拡張（GUID-73AE92B6：「follow the editorconfig style」）と `.editorconfig` の仕様 0.17.2
  - Bing、Google、DuckDuckGo、Yahoo! JAPAN での `directives.mf` と `MFCROW_DISABLE`、`MFCROW_CONFIG`、`@root`。Rocket Software のフォーラム。GitHub。そこにある Rocket Software のサンプルは `@root` が先頭で、1 行に 1 つの指令です。
- COPYPATH のフォルダを区切るもの：
  - セミコロンだけ：2.1 ～ 11.0 の日本語の HRCDRHCDIRCQ、7.0、8.0、9.0（mqm1743705986778_1）の英語のページ、Server Express 5.1 WP2 の rhcdircq
  - Windows ではセミコロン、UNIX ではコロン：10.0 の avm1743378378012_1、11.0 と 12.0 の mtq1742953117195_1。10.0 より前の UNIX でコロンが何になるかを述べるページはありません。
- `cobopt` の `set`：Server Express 4.0 SP2 の cycobc 10.2.2.1.1 と 10.2.2.1.2、system-reference-1-39、system-reference-2-78。COBCPY を例にしています。`COBOPT` については、二重引用符の中ではシェルが `$COBDIR` と `$HOME` を置き換え、一重引用符の中では置き換えないと 10.2.2.1.2 が述べています。`cob` に届いた `$`、引用符、空白や、行の 2 つ目の変数を `cob` がどう扱うかを述べるものはありません。
- MFCROW_DISABLE：12.0 の omy1763463770907 では `Y` か `N` で、省略値は `N` です。12.0 の yqb1776857029111 では `true` です。ほかの値を述べるページはありません。

<a id="mf-cobdir-list"></a>
## Micro Focus：指令ファイルと複数のパスがある COBDIR

`cobol.dir`、`cobopt`、または `USE` や `DIRECTIVES` の指すファイルを `COBDIR` のそれぞれのパスで探すかどうかを述べるページはありません。結論：[options.md](../dialects/compatibility/options.md)。

- `cobol.dir`。どれも 1 つのフォルダだけを述べています："the COBOL system directory indicated by the COBDIR environment variable"（COBOL for UNIX、HP MPE/iX 5.0 の system-reference-1-39）、Server Express 4.0 SP2 の cycobc 10.2.6.2.1、Enterprise Developer 2.1 ～ 11.0 と Visual COBOL 2.3 ～ 11.0 の HHBUCHCOMP09。
- `cobopt`：Server Express 4.0 SP2 の cycobc 10.2.2.1.1 と system-reference-1-39 は、それぞれ 1 つのファイル `$COBDIR/etc/cobopt`、`$COBDIR/cobopt` を示します。
- 指令ファイル：現在のディレクトリと「COBOL システム ディレクトリ」（Visual COBOL 8.0 の HHBUCHCOMP0A、2.1 ～ 11.0 の HRCDRHCDIR2R）。
- `COBDIR` そのもの：Server Express 4.0 SP2 の cyaenv と system-reference-2-73 では 1 つのパスです。Object COBOL 4.1 の prwrit 1.12（`;`）、Server Express 2.0 の prcall 2.2.1.2（`:`）、amc.rocketsoftware.co.jp の FAQ NX03001（`C:\NetExpress\Base\Bin;C:\Myprgs`）では、呼び出すプログラムのためのリストです。
- それぞれのページがリストに沿って探すと述べるもの：`cobsql.dir`（Net Express 3.0 の dbcsql、vpw1742952351254）、`mfextmap.dat`（BKFHFHNAMES017）、`fhredir.cfg`（Object COBOL 4.1 の fhfsha 18.2.1.2）、`mftools.cfg`（Object COBOL 4.1 の pracon 13.4）。指令ファイルについては述べていません。
- `reference/micro-focus/` で調べたもの：`COBDIR` のある 721 ページと `cobol.dir` のある 410 ページで、その近くの several、multiple、複数、colon、コロン、along。
- Web で、英語、日本語、中国語により、`cobol.dir` または `cobopt` と複数のパスの `COBDIR` を検索：Bing と Yahoo! JAPAN は上のページと Rocket Software のフォーラムを示します。その "COBDIR Issue"（11802）は、`COBDIR` は製品をインストールした場所であるべきで、`cobol.dir` は現在のディレクトリと `%COBDIR%\etc` で認識されると述べ、リストには触れていません。Google は uvsoftware.ca の 2 ページを示し、これらも述べていません。Bing は `site:docs.rocketsoftware.com` では何も示しません。

## Micro Focus：ファイル ハンドラー構成ファイルと IDXFORMAT（T0416、2026-12-25）

2.3 のページはファイル名とオプションを示しますが、`extfh.cfg` がどこにあるかは述べていません。場所はそれを述べるページから取りました（[execution.md](../dialects/compatibility/execution.md#micro-focus-のファイル-ハンドラー構成)）。

- 取得したもの：Visual COBOL 2.3 Update 2 Eclipse 版のファイル処理ガイド（`https://www.amc.rocketsoftware.co.jp/manuals/VC23U2/Eclipse/<page>`）、96 ページ。BKFHFHCNFG*、GUID-E050FCC9、GUID-040699E3 とそのタグのページ、HRFLRHEXFH0P と 71 のオプションそれぞれのページ（HRFLRHEXFH0Q ～ HRFLRHEXFH32、GUID-*）。`reference/micro-focus/visual-cobol-2.3-u2-ja/` にあります。
- ファイルの場所：2.3 Update 2 の BKFHFHCNFGU002 は EXTFH とデフォルトの名前だけを示します。Server Express 4.0 SP2（UNIX）の fhcnfg 6.1：EXTFH、`COBDIR/etc/extfh.cfg`、カレント フォルダー。Visual COBOL 8.0 の BKFHFHCNFGU002：UNIX では同じ、Windows では EXTFH、カレント フォルダー、`%COBDIR%\etc\extfh.cfg`。Net Express 3.0 と 3.1（fhcnfg）は EXTFH だけを示します。
- 複数のパスがある COBDIR：それぞれのパスで `extfh.cfg`、`cobconfig`、`cobopt.cfg` を探すかどうかを述べるページはありません。
  - `extfh.cfg` について読んだページ：Visual COBOL 4.0 から 11.0（`https://www.amc.rocketsoftware.co.jp/manuals/VC<バージョン>/Eclipse/`）と Enterprise Developer 8.0 から 11.0 の BKFHFHCNFGU002 は、同じ 2 つの順序を示し、1 つのフォルダーについてだけ述べます。3.0 のこのページは COBDIR を挙げず、2.3 のものはミラーにありません（404）。Net Express 3.0 と 3.1、Server Express 1.0 と 2.0、REUZE 6.0d の fhcnfg は COBDIR を挙げません。Object COBOL 4.1 の fhexfh は、このファイルについては COBDIR を挙げず、ほかのファイルについてだけ挙げます（`$COBDIR/src/extsm`、`xfhfcd.cpy`）。
  - COBDIR そのもの：Server Express 4.0 SP2 と 5.0 の cyaenv では 1 つのパスです（`COBDIR= pathname`）。Object COBOL 4.1 の prwrit の 1.12 では `[;] path-name [; path-name ] ...` で、先頭の `;` はカレント フォルダーを最初にします。amc.rocketsoftware.co.jp の FAQ NX03001（Net Express）には `set COBDIR=C:\NetExpress\Base\Bin;C:\Myprgs` があります。Enterprise Developer 2.1 から 11.0 と Visual COBOL 2.3 Update 2 から 11.0 の HRENRHENVV01 は "The location of the COBOL system directory" とだけ述べ、並びには触れません。
  - ほかのファイルは並びに沿って探されます：呼び出されるプログラム（prwrit の 1.12、Server Express 4.0 SP2 の prcall の 2.7.1）、Dialog System のファイル（Net Express 3.0 の dcprog）、`mfextmap.dat`（BKFHFHNAMES017）、`xfh2btr.cfg`（Object COBOL 4.1 の fhbtrv）。
  - ウェブで、`extfh.cfg` と `COBDIR` の並びや順序を英語、日本語、中国語で検索：Google、Bing、Yahoo! JAPAN は上のページのほか、amc.rocketsoftware.co.jp の FAQ CB05002 と SX02007、white_paper_072.pdf、Rocket のフォーラムのスレッド（4334）、Tek-Tips のスレッド（845081）を示しますが、並びについて述べるものはありません。docs.rocketsoftware.com の 9.0 のページは開いても空で、portal.microfocus.com の KM000019651 はログインを求め、DuckDuckGo は captcha を求めました。
- コメント：形式を述べるページ（GUID-040699E3、タグのページ、Server Express 4.0 SP2 と Net Express 3.1 の fhcnfg）は、どれもコメント行を述べていません。大文字・小文字を区別しないと述べるのはストライピングのオプションだけです（「ストライピングオプションでは、大文字小文字を区別しません」、Server Express 4.0 SP2 の fhcnfg）。
- ストライプ化（T0416 のレビュー）：2.3 Update 2 の BKFHFHCNFGS008 は取得済みでしたが、最初はオプションのページとして読んでいませんでした。さらに 6 つのオプション、MAXSTRIPEDIGITS（2）、MAXSTRIPEFILES（16）、MAXSTRIPESIZE（1 GB、1,073,741,824 バイト）、STRIPE-x（デフォルトなし）、STRIPENAMETYPE（0）、STRIPING（OFF）があり、「ストライプ化オプションでは、大文字と小文字を区別しません」と述べています。BKFHFHCNFGS009 は `Striping=on`、`Stripe-1=dir2` と書きます。HRFLRHEXFH15 は、IDXFORMAT 17 ～ 21 は [XFH-DEFAULT] の下に置けないと述べています。
- IDXFORMAT：`"0"` は指令（HRCDRHCDIR3N、2.3 Update 2 ～ 11.0）でもオプション（HRFLRHEXFH15）でも「オペレーティング システムのデフォルトの形式 (8 と同等)」です。指令がこのファイルより優先します。HRCDRHCDIR3N は IDXFORMAT"2" を ANS85 と一緒に使えないことも述べています。
- 道具：amc のミラーに curl。VC23U2 の目次（`tocView.html`）は 404 なので、BKFHFHCNFGU002 からリンクをたどってページを取得しました。

## Micro Focus：EXTERNAL ファイルの IDXFORMAT（T0430、2026-12-25）

同じ EXTERNAL 索引ファイルを記述するプログラムの `IDXFORMAT` が異なるとき、どのプログラムの指令で開かれるかを述べるページはないため、そのような実行は拒否します（[execution.md](../dialects/compatibility/execution.md)）。

- EXTERNAL 句（HRLHLHPDF409、Visual COBOL 2.3 Update 2）は同じ外部名とレコード長を求め、EXTERNAL ファイルについてはファイル処理のマニュアルを参照させています。
- ファイル管理記述項（HRLHLHPDF209、2.3 Update 2）と COBOL for UNIX 5.0 の同じ項（`user-guide-63.htm`）は、外部ファイル結合子について PADDING CHARACTER やキーなど一部の句が同じであることだけを求め、指令には触れていません。
- IDXFORMAT（HRCDRHCDIR3N、2.3 Update 2）は `$SET` でどこでも設定でき、EXTERNAL ファイルには触れていません。2.3 Update 2、Enterprise Developer 11.0、Visual COBOL 8.0 の手元のファイル処理ページ（`BKFHFHNAME*`、`HHFLCHNAME*`）は外部ファイル名（ASSIGN TO EXTERNAL）だけを扱い、EXTERNAL 句は扱いません。
- Web：2026-12-25 に Playwright（ヘッドレス Chromium）で Bing、DuckDuckGo、Google を検索しました。"IDXFORMAT EXTERNAL file Micro Focus"、"IDXFORMAT 指令 EXTERNAL ファイル"、"IDXFORMAT 外部文件 Micro Focus"、"Micro Focus EXTERNAL file connector compiled with different directives"、"site:docs.rocketsoftware.com EXTERNAL files file handler FCD shared programs"、"外部ファイル結合子 指令 Micro Focus 索引ファイル 形式"。Google はヘッドレス ブラウザーに結果を返しませんでした。ヒットしたのは IDXFORMAT のページ（指令とオプション）、SimoTime のページ、FCD のページ、Rocket コミュニティの投稿 "Scope of inline usage of IDXFORMAT"（2015）で、この投稿は EXTERNAL ファイルのないプログラムで指令、`$SET`、`extfh.cfg` を組み合わせています。EXTERNAL ファイルを扱うものはありませんでした。

<a id="browser-search-t0435"></a>

## 欠けている Language Reference のブラウザーによる再調査（T0435、2026-12-25）

実際のブラウザー（Playwright MCP ツール、ヘッドレス Chromium）で探し直し、これまでの curl、Wayback CDX、WebSearch による調査で見落としていたマニュアルを 9 点見つけました。[reference/README.md](../../../reference/README.md) の T0435 の行にあります。Micro Focus のレベル 2～9 と 13～15、COBOL 3.2 と 3.2J、富士通 NetCOBOL 13、日立の 標準仕様編 は見つかりませんでした。ウィンドウのあるブラウザーではさらに見つかり（[下](#missing-manuals-browser)）、レベル 14 の言語を持つ言語リファレンスもあります。

見つかったもの：

- Micro Focus Net Express 3.0 J：Language Reference と Additional Topics の PDF。構文図を含みます（`amc …/manuals/NE/books/Language_Reference.pdf`、`Language_Reference_Additional_Topics.pdf`）。amc の `support/manuals.asp` が「3.0 J」の下に挙げています。以前の記録は、フォルダー `NE` が 403 を返すことだけを記していました。
- Micro Focus Net Express 4.0 J：Language Reference の PDF（`NE40/books/bklr.pdf`、741 ページ、2003 年 5 月）。Yahoo! JAPAN のヒット `NE40/books/bkmc.pdf` から見つけました。`bk??.pdf` のすべての名前を試すと 16 冊で、`manuals.asp` と同じです。
- ACUCOBOL-GT 9.2.5：docs.rocketsoftware.com にある Reference Manual 全体と付録 B、F（map `QjVsiGgw1dSZ_0w6TnJ99g`）。その検索 API（`/api/khub/clustered-search`）で見つけました。
- ACUCOBOL-GT 10.0、10.0.1、10.2：Wayback Machine にあるヘルプの CHM。5 MiB で切れていますが、`hh.exe -decompile` で各版の Reference Manual 239 ページを取り出せ、すべて完全です。
- IBM Enterprise COBOL 3.1（SC27-1408-00）、3.3（SC27-1408-02）、5.1.1（SC14-7381-02）：`publibfp.dhe.ibm.com/epubs/pdf/igy3lr00.pdf`、`igy3lr20.pdf`、`igy5lr11.pdf`。
- 富士通 NetCOBOL V13.0.0 リリース情報（B1WD-3695-01Z0）：リリース情報であり、文法書ではありません。

検索エンジン（2026-12-25）：

- Google：最初の検索で `/sorry/`、HTTP 429（キャプチャ）。回避していません。
- DuckDuckGo：`html.duckduckgo.com` も `duckduckgo.com` もキャプチャ（アヒルの写ったマスを選ぶ）。回避していません。
- Bing（`www.bing.com`、`ensearch=1` 付きの `cn.bing.com`、`setlang=en-US&cc=US`）：応答はありますが、COBOL のどの検索にも無関係な結果（Netflix、GEICO、Hikvision、DAC のレビュー）を返すので、使いませんでした。
- Yahoo! JAPAN（Google のインデックス）：使えます。結果ページから同一オリジンの fetch で、英語・日本語・中国語の検索を約 90 件実行しました。途中しばらく空のページが返ったので、その分はやり直しました。

Yahoo! JAPAN での検索と結果：

- `site:amc.rocketsoftware.co.jp`（と `/manuals/NE40`、`NE50`、`NE51`、`NE60`、`SE22`、`SE51`、`SE60`、`VCR1`）：`NE40/books/bkmc.pdf`、`NE50/books/capubb.pdf`、`NE51/Readme/00hwsw.htm`、`NE/books/*.pdf`、`SE/index.htm`。`NE60`、`SE60`、`VCR1`、`NX60` はヒットなし。
- "Net Express" / "Server Express" 5.1 WrapPack、6.0、"Visual COBOL R1"、"Studio Enterprise Edition" と "Language Reference"、および `lhpubb.pdf`、`lrpubb.pdf`、`nx60indx.htm`：既知のページ（docs.rocketsoftware.com の NE 5.1 WP1）か無関係なものだけ。
- "COBOL/2" "Language Reference" "Micro Focus"、"Micro Focus COBOL" 3.1/3.2 "Language Reference" / "System Reference"、"COBOL Workbench"、"Object COBOL" 4.0、Micro Focus COBOL 3.2J / 3.1J マニュアル / 言語リファレンス、マイクロフォーカス COBOL/2 マニュアル、Micro Focus COBOL 语言参考 手册：typewritten.org（3.2 のノート、既にあり）、3kranger（既にあり）、roug.org（CIS COBOL と LEVEL II のみ）、archive.org の貸出用 "Micro Focus COBOL for DOS, Windows and OS/2"（1993、本文なし）、RM/COBOL だけ。
- `site:archive.org`、`site:bitsavers.org` と Micro Focus COBOL：新しいものなし。bitsavers には Micro Focus のフォルダーがありません。
- NetCOBOL V13 COBOL文法書（`site:resources.global.fujitsu`、`site:docs.fujitsu` 付きも）、"NetCOBOL" V13 "Language Reference"、NetCOBOL V13 语法 手册：V10.2 の文法書（既にあり）、V13 のユーザーズガイド、入門ガイド B1WD-3697、マニュアル体系 B1WD-3696、リリース情報 B1WD-3695 だけ。
- "COBOL2002 言語 標準仕様編"、`site:itpfdoc.hitachi.co.jp` 標準仕様編、"3021-3-604"、"3020-3-D44"、日立 COBOL2002 標準仕様編 PDF：拡張仕様編 のページ、標準仕様編 の名前を挙げるマニュアル一覧、manualzz にある他の COBOL2002 マニュアルの写しだけ。
- "SC27-8713-04"、`site:ibm.com` "Enterprise COBOL" 6.5 "Language Reference"：`www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`。
- "ACUCOBOL-GT" "Reference Manual" 10.2 / "Version 10"、`site:docs.rocketsoftware.com` acucobol、`site:microfocus.com` extend-acucobol：docs.rocketsoftware.com の 9.2.5 と 10.5.1、microfocus.com の `acuarchive` と `acumanuals<v>` のページ。

直接開いた・試したところ：

- amc `support/manuals.asp`（ページ全体）：Net Express 5.0 J、4.0 J（PDF 16 点 `NE40/books/bk??.pdf`）、3.0 J（PDF 20 点 `NE/books/<name>.pdf`）、Server Express 5.0 J、4.0 J SP2、4.0 J、2.2 J、2.0 J（`SE/index.htm`）。
- amc `SE/books/`：`SE/index.htm`（Server Express 2.0）がリンクする Language Reference を `lrtocc.htm` からたどりました。118 ページと図 544 点で、ナビゲーション画像 3 点を除き `SE22/books/`（`server-express-2.2-ja` として既にあり）と同じバイトです。したがって Server Express 2.0 の新しい図はありません。
- amc `NE40/books/` に `NE50/books/` の 13 のファイル名（`lrpubb.pdf` など）：404。`NE30`、`NE31`、`NE50`、`NE51`、`NE60`、`SE20`～`SE60`、`OC41`、`NX40` の `bklr.pdf`：404。`NE51`、`NE51WS1`、`NE51WP1`、`NE60`、`NE30`、`NE31`、`SE40`、`SE51`、`SE60`、`OC41`、`NE41`、`NE45`、`NE40SP1`、`NE40SP2` の `lrpubb.pdf`、`bklr.pdf`、`lhpubb.pdf`：404。
- docs.rocketsoftware.com：`/api/khub/maps` は 1000 の map を返し、Net Express はなく、Server Express は 5.1 WrapPack 2 だけで、Visual COBOL R1 もありません。`/bundle?labelkey=prod_net_express` は 404 のページ。検索 API で見つかる ACUCOBOL-GT は 9.2.5、10.5.0、10.5.1 だけです。"ACUCOBOL-GT Version 9.0 / 9.1 / 10.0 / 10.1 / 10.2 Documentation Set" を検索しても、それらの版は見つかりません。
- microfocus.com（ブラウザー）：`ja-jp/documentation/extend-acucobal/acuarchive/` は 8.1.3 以前だけを挙げます。`acumanuals900`～`acumanuals925`、`acumanuals1001`、`1010`、`1020` はリリースノートと CHM またはオンラインヘルプへのリンク。`acumanuals1000`、`1030`、`1040` は 404。10.2 の Web ヘルプは opentext.com へ転送されます。
- Wayback CDX（ときどき "Temporarily Offline" になり、やり直しました）：
  - `supportline …/books/Acu/<v>/extend_<v>.chm`：`10`、`1001`、`1010`、`925` にキャプチャがあります。1010 は 1 MiB で切れています。
  - `www.microfocus.com/documentation/extend-acucobol/1020/`：`extend_1020.chm` と Web ヘルプの 1 ページ。
  - `documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.extendACUSuite`：381 のアドレス。どれも単独のページで、取得していません。
  - `microfglobal.http.internapcdn.net/…/acu/900/`：なし。`supportline …/ACU/901/`：ヘルプなし。
  - 9.0～9.2.4 の CHM：なし。
  - `www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`：なし。
- www.ibm.com（ブラウザー）：`docs/en/cobol-zos/6.5.0?topic=resources-download-pdfs` と `lrmvs.pdf` は、ヘッドレスのブラウザーには 403（"IBM notice: The page you requested cannot be displayed"）。ウィンドウのあるブラウザーでは取得できます（[下](#missing-manuals-browser)）。
- publibfp.dhe.ibm.com：`igy3lr00`、`igy3lr20`、`igy5lr11` は 200（取得済み）。`igy5lr00`、`igy5lr01`、`igy5lr10`、`igy5lr12`、`igy5lr13`、`igy5lr21`、`igy3lr01`、`igy3lr21`、`igy6lr41`、`igy6lr5`、`igy6lr50`～`igy6lr54`、`igy65lr`：404。
- resources.global.fujitsu：`b1wd-1361/{07..10}z000/`：404。`b1wd-36{90..95,99}`、`b1wd-37{00..15}` `/01z000/`：3695 はリリース情報 V13.0.0、3699 は NetCOBOL Studio ユーザーズガイド V13.0、3704 と 3708 は他の製品、残りは 404。リリース情報とマニュアル体系（B1WD-3696）によると、V13 のマニュアルは製品の中で読むオンラインマニュアルです（"NetCOBOLソフトウェア説明書" の "マニュアルの参照と検索方法"）。
- archive.org の詳細検索（タイトル "micro focus" AND cobol、"net express"、"server express"、"object cobol"、"cobol/2"、主題 "micro focus"）：
  - Object COBOL の本は貸出用のスキャンだけで、Personal COBOL 1.1 はディスクイメージです。
  - アイテム `net-express` は 1999 年のフランスの雑誌 CD で、Micro Focus ではありません。
  - `MicrofocusVisualObjectCobol1.0Beta2` は 1995 年のベータ版の 530 MB の ISO で、取得していません。
- www.informatik.uni-leipzig.de `…/Cobol/LangRefzOS.pdf`：Enterprise COBOL 4.1 Language Reference SC23-8528-00。既にあるものと同じ版で（バイトは異なる）、保存していません。

行わなかったこと：Google と DuckDuckGo のキャプチャ、www.ibm.com の 403 は回避していません。archive.today はキャプチャのため試していません。

<a id="netcobol-acu-hitachi-t0009"></a>

## NetCOBOL V13、ACUCOBOL-GT 付録 B、日立の標準仕様編の再調査（T0009、T0011、T0039、2026-12-25）

NetCOBOL V13 の COBOL文法書 と日立の COBOL2002 言語 標準仕様編 は Web にありません。どちらもベンダーが製品にだけ添付すると書いています。ACUCOBOL-GT の付録 B「Reserved Words」は 8.1.3、9.2.5、10.0、10.0.1、10.2 のものがすでに `reference/` にあり、探す必要はありませんでした。

見つかったもの：

- **日立が標準仕様編の提供形態を書いています。** itpfdoc.hitachi.co.jp の COBOL マニュアル一覧（`Pages/document_list/manuals/cobol.html`、`reference/hitachi/itpfdoc-cobol-manual-list.html` として保存）は「COBOL2002　言語　標準仕様編」を 3 行に載せ、どれにもリンクがありません：
  - Version 5 の 3021-3-604-40 と Version 3 以前の 3020-3-D44-Q0：「Windows版では製品同梱のHTMLヘルプ、UNIX版ではCD-ROMマニュアルで提供しています。」
  - Version 4 の 4010-1J-804-10：「CD-ROMマニュアルで提供しています。」
  - 次の行の拡張仕様編（3021-3-605-60）には HTML、PDF、EPUB のリンクがあります。
- **富士通が V13 の文法書の提供形態を書いています。** NetCOBOL Enterprise Edition 開発・運用パッケージ (64bit) V13.0.0 ソフトウェア説明書、Linux(64)、J2UL-S566-01Z0(00)、2023 年 7 月（`reference/fujitsu/j2ul-s566-01z0.pdf` として保存）の 3.1 オンラインマニュアル：マニュアルは「製品を格納しているCD-ROMにPDF形式で格納されています」とあり、その中に「NetCOBOL V13.0 COBOL 文法書 (cobrxl.pdf)」があります。Windows 版のマニュアル体系と読み方 B1WD-3696-01Z0（2026 年 2 月）もオンラインマニュアルについて同じことを書き、「NetCOBOLソフトウェア説明書」の方法で参照するとしています。
- **Web にある最新の文法書は V12.2 です。** NetCOBOL V12.2 COBOL文法書、B1WD-3442-06Z0(00)、2020 年 5 月（`reference/fujitsu/b1wd-3442-06z0.pdf` として保存）。-01Z0 から -05Z0（2017 年 7 月から 2019 年 8 月）も 200 を返しましたが保存していません。-07Z0 と -08Z0 は 404 です。
- **V13 のリリース情報の内容。** B1WD-3695-01Z0（既存）の表 1.2「NetCOBOL V13の追加機能概要」は 4 項目で、すべて NetCOBOL Studio と WINCBI コマンドに関するもので、COBOL文法書 の記載場所はありません。J2UL-S566 の注意事項 9.3.5 は手続き部の見出しの RAISING 指定に触れ「NetCOBOL文法書」を参照させていますが、これも予約語の一覧ではありません。

検索エンジン（2026-12-25）。Playwright MCP のブラウザーを使い、共用の MCP ブラウザーのタブが他のセッションに切り替えられるため、自前のヘッドレス Chromium（Playwright、channel `chromium`）も使いました：

- Google：どちらのブラウザーでも `/sorry/`、HTTP 429（キャプチャ）。回避していません。
- DuckDuckGo（`html.duckduckgo.com`、`lite.duckduckgo.com`）：アヒルのキャプチャ。回避していません。
- Bing：NetCOBOL と ACUCOBOL-GT のクエリには無関係な結果（旅行、フランス語のフォーラム、知乎）。「COBOL2002 言語 標準仕様編 予約語」には既知の hitachi.co.jp と itpfdoc のページ。
- Yahoo! JAPAN：約 45 クエリ。検索結果ページから同一オリジンの fetch で実行しました。

Yahoo! JAPAN のクエリと結果：

- NetCOBOL：「NetCOBOL V13 COBOL文法書」、「NetCOBOL V13.0 COBOL文法書」、`"NetCOBOL V13" 文法書 オンラインマニュアル`、「NetCOBOL V13 マニュアル 予約語一覧」、「NetCOBOL V13 Language Reference」、「NetCOBOL V13 cobwr32」、「cobwr32.pdf」、「cobrxl.pdf」、`"cobrxl" NetCOBOL`、「NetCOBOL V12 COBOL文法書 pdf」、`"B1WD-3442" COBOL文法書`、`site:resources.global.fujitsu NetCOBOL 文法書`、`site:resources.global.fujitsu "V13.0" NetCOBOL`、`site:docs.fujitsu NetCOBOL 文法書`、「NetCOBOL V13 Linux 文法書 J2UL」、「NetCOBOL V13.0.0 リリース情報 Linux(64)」、「NetCOBOL Enterprise Edition V13 リリース情報 J2UL」、`NetCOBOL V13 "reserved words"`、`"NetCOBOL V13" "Language Reference" pdf`、「NetCOBOL 13 语法 手册 保留字」、「富士通 NetCOBOL V13 文法书 下载」、「富士通 NetCOBOL 予約語 V13」：V10.2 と V12.x の文法書（B1WD-1361-03Z0、B1WD-3442-01Z0）、V13 のソフトウェア説明書（J2UL-S566、B1WD-S454、B1WD-S438、B1WD-S442）、入門ガイド B1WD-3697、マニュアル体系 B1WD-3696、メッセージ集 B1WD-3682-02Z0（V13.0）、Studio B1WD-3699、V12.2 Linux のリリース情報 J2UL-2302-03Z0、docs.fujitsu の製品資料、manualzz（V10.5 文法書）、Scribd（NetCOBOL for .NET 4.1）。
- 日立：「COBOL2002 言語 標準仕様編」、`"標準仕様編" COBOL2002 予約語`、「COBOL2002 予約語一覧 日立」、「COBOL2002 組み込み関数 一覧 日立」、`COBOL2002 "4.8 予約語"`、`"COBOL2002 言語 標準仕様編" HTML`、`"3021-3-604-40"`、`"標準仕様編" COBOL2002 HTMLヘルプ`、「COBOL2002 標準仕様編 manualzz」、`site:itpfdoc.hitachi.co.jp COBOL2002 予約語`、`site:itpfdoc.hitachi.co.jp COBOL2002 組み込み関数`、「Hitachi COBOL2002 Language Standard Specifications」、「Hitachi COBOL2002 reserved words list」、`Hitachi COBOL2002 "intrinsic functions" list manual`、「日立 COBOL2002 保留字 列表」、「日立 COBOL2002 标准规格篇 保留字」、「日立 COBOL2002 内部函数」、「COBOL85 言語 日立 予約語 itpfdoc」、「日立 COBOL 予約語 文脈依存語 一覧」：上記のマニュアル一覧、拡張仕様編、使用の手引、操作ガイド、ユーザーズガイド のページ、manualzz にある他の COBOL2002 マニュアルの写し、cobol.gr.jp、他社の予約語のページ。

直接開いた、または試した場所：

- itpfdoc.hitachi.co.jp：操作ガイド 3020-3-D61-40 の 4.10.7 予約語の設定（`OPR20155.HTM`）：エディターが「COBOL2002」「VOS3 COBOL85」「COBOL85」の予約語を色分けするという説明で、一覧はありません。`4010/40101J80100/OPR20162.HTM`（4.9 構文の入力を支援する機能）と `3021/3021360160/OPR20168.HTM`（4.10 オプション）：一覧なし。
- Wayback CDX：`itpfdoc.hitachi.co.jp/manuals/3020/30203D44*`、`…/30203d44*`、`…/4010/40101J804*`、`…/3021/30213604{10,20,30,40,50}/`（前方一致）：アーカイブなし。`…/3021/302136040*` と `…/3021360400/`：2 回とも「Temporarily Offline」。同じ CDX は `3021360560` には応答しました。
- resources.global.fujitsu：
  - `b1wd-{3439..3444}` の `/{01,02,03}z{000,200}/`：V12 のマニュアル、PDF と HTML（`b<n>-00-00-fmatter.html`）。3442 が文法書で、PDF のみ、01 から 06 版。
  - `b1wd-{3680..3730}/01z{000,200}/`：既知の 3695 から 3699 のほかは 3704 と 3708（Systemwalker と List Works、HTML）だけ。
  - `j2ul-{2295..2325}/{01..05}z{000,200}/`：V12 Linux のマニュアル（2302 リリース情報、2303 マニュアル体系、2304 入門ガイド、2305 ユーザーズガイド、2306 メッセージ集、2307 Hadoop、2315 LE、2316 CBL、2317 MeFt/Web）。文法書はなく、V13 もありません。

行わなかったこと：Google と DuckDuckGo のキャプチャは回避していません。製品媒体（HTML ヘルプ、CD-ROM）は探していません。

<a id="number-in-parentheses-vs-characters-t0422"></a>
## 括弧で囲んだ数字と文字の比較（T0422、2026-12-25）

N が数字項目、Z が英数字項目のとき、`IF (N) = Z` と `EVALUATE (N) WHEN Z` は Micro Focus、ISO の方言、IBM で拒否され、拒否のメッセージにページを示すようになりました。括弧で囲んだ数字は算術式であり、文字と比較する数字の作用対象は整数データ項目か整数定数でなければなりません。

- **Micro Focus**：
  - Comparison of Nonnumeric Operands、HRLHLHPDF60C（ED 2.1 en、ED 2.1 から 2.3 U2 ja、VC 2.3 U2 ja、VC 3.0 から 11.0 ja、VC 11.0 en Vxh3lsxQsU4dRYdy8bgVSA、VC 12.0 en ijW50SIhwvZIpfrdytckiQ）：「If one of the operands is specified as numeric, it must be an integer data item or an integer literal」「A non-integer numeric operand cannot be compared to a nonnumeric operand.」
  - 日本語本文、ED 2.3 ja と VC 2.3 U2 ja の HRLHLHDPF608：「一方の作用対象が数字である場合、整数データ項目または整数定数にする。」
  - `(N)` が算術式であること：HRLHLHPDF60A と HRLHLPDF603（上の T0406 の節を参照）。
- **他の方言**：
  - ANSI X3.23-1985 6.3.1.1.2、VI-55 ページ：同じ文。
  - ISO/IEC FCD 1989:2001 8.8.4.1.1.4：「The numeric integer operand shall be an integer literal or an integer numeric data item of usage display or national.」
  - IBM Enterprise COBOL 4.2 Language Reference の Table 24、p. 282：「Arithmetic expression」を含む「Native numeric items」の行は英数字の列に記入がありません（「Blank: Comparison is not allowed」）。
  - OpenCOBOL 1.1 Programmers Guide 6.1.4.2.5（p. 6-8）：記述なし。
- **GnuCOBOL 3.2** を -std=default、mf、ibm、cobol85、cobol2002 で測定（GC 方言だけの証拠）、N PIC 9(3) VALUE 12、診断なし：

  | 条件 | 結果 |
  | --- | --- |
  | `(N) = Z`、Z = "012" | 等しい |
  | `(N) = Z`、Z = "12 " | 等しくない |
  | `(N) = Z`、Z PIC X(2) "12" | 等しくない |
  | `(N + 1) = "013"` | 等しい |
  | `EVALUATE (N) WHEN (Z)`、Z = "012" | 等しい |

  つまり cobc は値をその桁数の数字列に転記したものとして比較します。GC 方言はまだ拒否します。cobc に合わせるのは別の実行時の変更です。
- **検索した範囲**：ローカルの reference/micro-focus（ED 2.1 en/ja、2.2 から 2.3 U2 ja、VC 2.3 U2 から 12.0）、reference/iso（X3.23-1985、FCD 1989:2001）、reference/ibm（Enterprise COBOL 4.2、6.4）、reference/gnucobol（GnuCOBOL Manual 3.2-dev、OpenCOBOL 1.1 Programmers Guide）、2026-12-25。ローカルの Micro Focus のマニュアルで決まるので、Web 検索は不要でした。
- **テスト**：`arithmetic_expression_compared_with_characters_refused_hrlhlhpdf60c`（cobaltite-interp、`tests/micro_focus.rs`）、`arithmetic_expression_compared_with_characters_by_dialect_vi_55`（IBM、ISO 1985、GC、`tests/gnucobol.rs`）。

<a id="length-nchar-t0443"></a>

## Micro Focus：NCHAR・DBCS の項目と定数に対する FUNCTION LENGTH（T0443、2026-12-25）

NCHAR や DBCS の項目・定数に対して LENGTH が何を返すかを明言する Micro Focus のページはありません。項目については証拠が文字数を指し、NCHAR・DBCS 定数を決めるページはなく、COBOL 3.2 は DBCS の引数を禁じています。

各ページの記述：

- LENGTH、Object COBOL 4.1 から Visual COBOL 11.0 まで（OC 4.1、NE 3.0～4.0、SE 1.0～2.2 SP1、amc の SE40 の lrpdf7；NE 5.0、5.1 WP1、SE 4.0 SP1～5.1 WP2、SE 5.1 ja の lhpdf70o；ED 2.1 en と 2.1～11.0 ja の HRLHLHPDF70O；VC 11.0 `ticpU4pG~nzD4cO9Pbadsg`）："If argument-1 is an alphanumeric literal or is an elementary data item of class other than national ... the length of argument-1 in alphanumeric character positions"（日本語版「字類が各国語型以外の基本データ項目 … 英数字文字位置にある引数-1の長さ」）。national の項目と定数は national character positions。Argument-1 は "can be a nonnumeric literal or a data item of any class or category"。OC 4.1、NE 3.0、3.1 は順序が違うだけで同じ規則です（"Otherwise, if argument-1 is an alphanumeric literal or an elementary data item"）。NE 5.1 WP1 と ED 2.1 の文言は同じなので、2.1 で決まってレベル 15 で決まらないことはありません。
- COBOL 3.2 の LENGTH（Language Reference、Issue 14 April 1994、HP の MPE/iX 5.0 向け再版、`language-reference-48.htm`）："the length of argument-1 in character positions"。Arguments に "For MF only: It must not be DBCS."
- NCHAR の章（Wayback の NE 3.1 の lhedbc01、NE 5.1 WP1、amc の SE 4.0 ja `atedbc.htm`、SE 5.1 ja；ED 2.1～11.0 の HRLHLHEDBC01；COBOL 3.2 `additional-topics-45.htm`）："each "N", "B", "/" or "0" represents one 2-byte character position. Except where otherwise stated, the length of the data item for all purposes is the number of "N"s, "B"s, "/"s and "0"s"（日本語版「NCHARデータ項目の長さは … の数で表わす。ただし、例外として別途規定している場合がある」）。部分参照は "DBCS characters, not bytes"。NCHAR 項目の INSPECT の計数は "DBCS characters, not bytes"（lhedbc0w）。VALUE 句の NCHAR 定数は "must not exceed the size given by the PICTURE character-string"（HRLHLHEDBC0P、lhedbc0p）。
- DBCS の章（lhdbcs01、HRLHLHDBCS01S010、COBOL 3.2 `additional-topics-31.htm`）："G" と "B" に同じ規則。
- NCHAR・DBCS 定数："a fourth type of literal in addition to the nonnumeric, numeric and national literals"。"All DBCS literals can be used wherever nonnumeric literals can be used"（lhedbc01 "Category of NCHAR Literals"、HRLHLHDBCS01S014）。混合定数は英数字で "not NCHAR"。DBCS 指令での N 定数は "equivalent to the DBCS literal"（lhdbcs01、HRLHLHDBCS01S012）。
- Character position："The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY"（用語集 lrglos、lhglos01、HRLHLHGLOS01）。概念の章は "Extra character positions (bytes)"、"Character-Position (Byte) Storage Assignment" と書いています（lhclan、NE 5.1 WP1）。
- AMC Software Japan のホワイトペーパー 074「UTF-8 標準の Linux 上での COBOL の活用手法」（MFWPV3-2402-00MFB、2024 年 2 月、Visual COBOL 2.2 Update 2 を対象）：PIC G・N USAGE DISPLAY-1 と PIC N USAGE JAPANESE/NCHAR を「２バイト文字項目」と呼び、`FUNCTION LENGTH("あいうえお")` は SJIS で 10、UTF-8 で 15。２バイト文字項目は USAGE NATIONAL にすれば「UTF-8 環境に移行後も同様に LENGTH 組み込み関数に文字数単位で計数させることが可能」。つまり SJIS ではこれらの項目について LENGTH が文字数で数えます。`reference/micro-focus/other-books/t0443/white_paper_074.pdf` に保存しました。

結論：

- NCHAR 項目（NCHAR"1"、NCHAR"2"）と DBCS 項目：文字数。章の規則 "for all purposes" とホワイトペーパー 074 が文字数を示します。バイト数は "alphanumeric character positions" を用語集でバイトと読むことにしか拠らず、これらの字類についてバイトと書くページはありません。
- NCHAR 定数（NCHAR 指令での引用符内の 2 バイト文字、NCHAR 指令での N"..."）と DBCS 定数（G"..."、DBCS 指令での N"..."）：どのレベルでも決まりません。LENGTH が挙げるのは英数字定数と national 定数だけで、定数の章は使える場所を述べるだけです。VALUE の規則は定数を文字数で数える PICTURE の大きさと比べ、ホワイトペーパー 074 が測ったのは英数字定数だけです。拒否する未規定点になります。
- NCHAR 指令なしで引用符に 2 バイト文字だけを書いたものは混合定数で英数字：バイト数（HRLHLHPDF70O；ホワイトペーパー 074、SJIS で 10）。
- COBOL 3.2（`MF:COBOL-3.2`）：DBCS の項目・定数の LENGTH は拒否（"It must not be DBCS"）。NCHAR 項目は "character positions" と章の "2-byte character position" から文字数と読めます。

結果のなかった検索（2026-12-25）：

- ローカルの `reference/micro-focus/`：上に挙げた LENGTH のページや NCHAR・DBCS の章を持つすべてのフォルダー、日本語版 SE 2.2、4.0 SP1、5.0、5.1、COBOL 3.2.20 と 4.0.5（DG/UX）と 3.2（Sun）のリリースノート、COBOL 3.2 の Getting Started と Compatibility Guide、`VC_compatibility_nxsx_vc8.0.pdf`、T0424 の AMC FAQ 196 ページ。NCHAR・DBCS の作用対象に LENGTH が何を返すかを書いたものはありません。BYTE-LENGTH（VC 11.0）はバイトで定義され、LENGTH には触れていません。
- curl で amc.rocketsoftware.co.jp：`manuals/SE40/atdbcs.htm`、`SE40/atedbc.htm`、`SE40/lrpdf7.htm`、`SE40/prnals.htm`、`SE50/prnals.htm`（各国語対応 の章：LENGTH の記述なし）、ホワイトペーパー 059（Unicode：ULENGTH のみ）と 074（上記）。
- microfocus.com `documentation/net-express/nx31books/atedbc.htm`、`atdbcs.htm`：curl では 404、WebFetch では 403。Wayback（`web.archive.org/web/2010id_/…`、2021-06-22 の取得）には両方あり、本文は NE 5.1 WP1 と同じ。
- WebSearch："Micro Focus COBOL FUNCTION LENGTH PIC N NCHAR returns bytes or characters"、"Micro Focus COBOL PIC N NCHAR LENGTH関数 バイト数 文字数"。ヒットは上記の LENGTH、LENGTH-AN、BYTE-LENGTH、NCHAR、DBCS のページと IBM のページ。
- ブラウザー（Playwright MCP、ヘッドレス Chromium）：
  - Yahoo! JAPAN：`"PIC N" "LENGTH" 関数 NCHAR Micro Focus COBOL`、`site:amc.rocketsoftware.co.jp LENGTH "PIC N"`、`COBOL 日本語項目 "FUNCTION LENGTH" バイト数 文字数 PIC N`、`site:amc.rocketsoftware.co.jp whitepaper ２バイト文字項目 LENGTH`。結果は SE 4.0 `atdbcs.htm`、SE 5.0 `prnals.htm`、ホワイトペーパー 059 と 074、ほかに日立・IBM・富士通のページ。最後の検索はヒットなし。
  - Bing：`"FUNCTION LENGTH" "PIC N" NCHAR "Micro Focus"`、`Micro Focus COBOL PIC N NCHAR LENGTH 函数 字节 字符`。検索と無関係な結果（知乎、Microsoft、Wikipedia）。
  - Google と DuckDuckGo はキャプチャが出るため（T0435）試していません。

## Micro Focus：呼び出しプロトタイプの INVOKED AS（T0450、2026-12-25）

呼び出しプロトタイプ（`PROGRAM-ID. ... IS EXTERNAL`）の `INVOKED` を定義する Micro Focus のマニュアルはありません。定義しているページはすべて、外部クラスの中のメソッド インターフェイス定義に置き、各シグネチャに `<SELF>` を求めます。`DSLANG.CPY`（Dialog System、1994 年）のプログラム形式は早期リリース（Early Release）の構文で、指令 `EARLY-RELEASE` で有効になり、説明するマニュアルはありません。

各ページの記述：

- メソッド インターフェイス定義（ED 2.1 en と ED 2.1～11.0 ja の HRLHLHOOXT08、構文図 HRLHLHOOXT08IMG と 09IMG、2.1～12.0；Object COBOL 4.1、NE 3.0～4.0、SE 1.0 と 2.0 の lrooxt；Mainframe Express 3.0 の lhooxt08）："A method interface definition must be nested within an external class." "The INVOKED phrase, shown in the format above, may optionally be included in the header just before the terminating period." "The words <OBJECT>, <SELF> and <THIS> are equivalent. One of them must be present once and only once in each verb-signature." 日本語版：「メソッド インターフェイス定義は、外部クラス内で入れ子にする必要がある。」
- Requirements-based Vocabulary（Object COBOL Programmer's Guide 第 13 章 oprbvo、SE 2.0 と SE 4.0 SP2；amc の日本語版 Net Express『オブジェクト指向プログラミング』第 20 章）："Each vocabulary is defined by an external class." "<SELF> must always appear once (and only once) in the interface definition." 例はすべてメソッドです。
- 手続き部の見出しの書き方 2、呼び出しプロトタイプの唯一の書き方（ED 2.1 の HRLHLHDPF602、構文図 HRLHLHPDF604IMG、2.1～12.0）："Format 2 can only be used in a program in which the EXTERNAL clause is specified in the Program-ID paragraph, that is a call prototype." 構文図は GIVING または RETURNING とピリオドで終わり、`INVOKED` はありません。
- Call Prototypes（ED 2.1 の HRLHLHCPRO01U905）："a Data Division with a Linkage Section, a PROCEDURE DIVISION header, and optional ENTRY statements"。シグネチャはありません。
- COBOL 3.2（Language Reference、Issue 14 April 1994、HP の再版、`language-reference-81.htm` と `-82.htm`）：`INVOKED` の記号は "MFER  Word reserved as part of Early Release syntax"。3.2 の注記（`changes.1`、Sun と DG/UX）は "The new MFOO directive causes ... to become reserved" の語の中に挙げています。
- `EARLY-RELEASE`（Object COBOL 4.1、SE 1.0～2.0.11 SP1 の cyadir）："Enables support for Early User Syntax"、既定値 `NOEARLY-RELEASE`。3.2 の注記："Enables use of the following Micro Focus Early User Syntax support: CALL prototypes, OMITTED parameter and TYPEDEF phrase." 早期リリース機能は "will not have undergone full testing or have full documentation"（3.2.20 の `earlfeat.1`）、"are documented in on-disk supplements"（3.2 の Getting Started、HP の再版、`getting-started-12.htm`）。3.2.20（Sun と DG/UX）のディスク上の補足は GNT Animator だけを扱っています。
- `DSLANG.CPY` そのもの（"(c) Micro Focus Limited 1994"、コーパス `shujuuu/kello` 内）："This is an Early Release feature ... do not rely on these features being supported in future products"、および "Compile your program including the directives 'MFOO EARLY-RELEASE'"。そのプロトタイプには `<SELF>` がありません。

結論：マニュアルが支える読み方は「拒否する未規定点」です。文書化された `INVOKED` はプログラム プロトタイプでは HRLHLHOOXT08 の二つの規則（外部クラス、`<SELF>`）に反し、登録集が必要とする構文は `EARLY-RELEASE` の先にあります。Cobaltite はこの指令を、どの構文を加えるかを書いたページがないため既に拒否しています（option-effects.md）。今受け付けているのはプログラムにあるからにすぎません。`unguaranteed`（警告）として構文解析で受け付け続けるか、既定のレベルで拒否するかは PM が決めます。

決定（T0476）：未規定点 `UCA017`。既定では拒否し、`unguaranteed` は HRLHLHOOXT08 を挙げる警告付きで受け入れ、`measured` は拒否します。[未規定の動作](../unspecified-behaviour.md#registered-points)を参照。

探して見つからなかったもの（2026-12-25）：

- ローカルの `reference/micro-focus/`：すべてのフォルダーを `INVOKED`、`verb-signature`、`vocabulary`、`dslang`、`EARLY-RELEASE` で grep（ED と VC 2.0～12.0 en と ja、NE 3.0～6.0、SE 1.0～6.0、OC 4.1 と 4.2、Mainframe Express 2.0～3.0、COBOL 3.2 と 4.0.5 の注記、HP の COBOL 3.2 再版、PCW 1.1 のクラス ライブラリのソースと登録集）。`INVOKED` があるのは上のページだけで、PCW 1.1 ではこの語は注釈と一つのデータ名にしか出てきません。`DSLANG` を挙げるページはありません。
- curl で amc.rocketsoftware.co.jp：`support/manuals.asp` とそのリンク先の PDF 50 冊すべて（NE 4.0 `bk*.pdf`、NE 5.0 `*pubb.pdf`、`manuals/NE/books/*.pdf`。Dialog System の本を含む）。`INVOKED` は Language Reference（メソッド インターフェイス定義、予約語）、Migration Cookbook（予約語）、OO Programming（ボキャブラリの章、メソッド）にだけあります。
- typewritten.org：Solaris 版 COBOL 3.2 のディレクトリには、既に `reference/` にある八つのディスク上の注記しかありません。
- microfocus.com `documentation/reuze/60d/dcprog.htm`（Dialog System、Programming）：ボキャブラリの記述なし。`nx30books/dcprog.htm`：404。
- Wayback CDX（`supportline.microfocus.com/*dslang*`、`microfocus.com/*dslang*`、`microfocus.com/documentation/*vocab*`、`typewritten.org/Manual/*MicroFocus*`）：アーカイブなし、または "Temporarily Offline"。
- WebSearch：`"dslang.cpy" Dialog System`、`Micro Focus "INVOKED AS" "program-id" "is external" call prototype vocabulary`、`"INVOKED AS" COBOL "Dialog System" OR "DS-CNTRL" vocabulary copybook`、`"invoked as" "early release" Micro Focus COBOL 1994`。呼び出しプロトタイプと Dialog System のページが出ましたが、`INVOKED` のあるものはありません。
- ブラウザー（Playwright MCP、ヘッドレス Chromium）と curl による Yahoo! JAPAN：
  - Yahoo! JAPAN：`"INVOKED AS" COBOL "program-id" external`、`dslang.cpy`、`"INVOKED AS" COBOL ボキャブラリ プロトタイプ`、`"invoked as" "requirements-based vocabulary" program`、`"INVOKED AS ==" COBOL`、`"INVOKED AS" COBOL 调用原型`、`"INVOKED AS" site:amc.rocketsoftware.co.jp`、`"INVOKED AS" site:docs.rocketsoftware.com`、`"INVOKED AS" site:web.archive.org`、`"INVOKED AS" "early release" COBOL`、`"INVOKED AS" "is external" COBOL`、`"invoked as" "program-id" vocabulary "Dialog System"`。ヒット：NE OO Programming の PDF（上記）、Scribd にある OO プログラミングの本の写し（メソッド）、GnuCOBOL、IBM、富士通、日立のページ、無関係なページ。
  - Bing（`"INVOKED AS" "is external" COBOL "program-id"`、中国と米国の市場）：無関係な結果。
  - Google と DuckDuckGo：キャプチャが出たため、回避していません。

## COBSQL：「Constants in a Value clause」（T0448、2026-12-25）

「Constants in a Value clause」が何を指すかを述べたマニュアルはありません。定数（literal）と表意定数は除外できます。Micro Focus 自身の用語で読むと、レベル 78 の定数か VALUE 句の中の定数名を指す可能性が高いのですが、それを裏付けるページはありません。Oracle 自身のマニュアルは 8.1.6 以降、レベル 78 の記述項を含み Pro\*COBOL でプリコンパイルされるプログラムを載せています。

見つかったもの：

- この項目はどの版にもあり、例はありません。一覧の文言は版で変わります：
  - Server Express 2.0 `dbcsql.htm`：「Pro\*COBOL 8.x rejects some MERANT Micro Focus COBOL language extensions, data definitions and section headings: ... Constants in a Value clause」。
  - Net Express 3.1 `dbcsql.htm`：「Some Micro Focus COBOL language extensions, data definitions and section headings are rejected by Pro\*COBOL 8.x: ... Constants in a Value clause」。
  - Enterprise Developer 2.3 ja `BKDBDBCSQL`：「Value 句の定数」。
  - Visual COBOL 12.0 usv1742952511467：「Pro\*COBOL 8.x (or later) rejects some Rocket COBOL language extensions, data definitions and section headings」。
- Micro Focus はレベル 78 の記述項を VALUE 句の定数と呼びます：
  - 「The VALUE clause defines the value of constants, the initial value of working storage and local storage items, and the values associated with a condition name」（Visual COBOL 12.0、The VALUE Clause、t62PrCl8FDmbM3_1MLt2iA）。
  - 「Format 3 can be used only in a constant-name entry」（Net Express 3.1 LRM `lrpdf4.htm`、Constant-Name Rules）。
- 定数名はどの VALUE 句でも定数（literal）の代わりに書けます：「A constant-name may be used wherever a literal appears in a format」（Net Express 3.1 `lrclan.htm`）、「can be used wherever a literal is allowed」（Visual COBOL 12.0、Constant-names、sCuf~87RxfV~V5EqX8y_MQ）。
- 日本語版では「literal」も「定数」と訳されるので、日本語版でも決まりません。たとえば COBCH1007「VALUE literal size size1 > data item size size2」の日本語の題は「VALUE 句の定数サイズ」です（Visual COBOL 5.0 ja、HRERRHSERRKK）。
- Pro\*COBOL は VALUE 句の定数（literal）と表意定数を受け付けます：
  - 「You can initialize host variables, except pseudo-type host variables, using the VALUE clause」、例は `VALUE "SCOTT"`（Pro\*COBOL Programmer's Guide 8.0.5、3-18）。
  - サンプルプログラム QUERY は DECLARE SECTION の中で `VALUE ZERO` を使います（同じマニュアル、2-17）。
- Pro\*COBOL 8.1.6 以降は、主ソースファイルにあるレベル 78 の定義、ポインター、EXTERNAL 項目、Thread-Local-Storage Section を受け付けます。サンプル `orathrd2.pco`（「Precompile with THREADS=YES」）には `78 MAX-LOOPS VALUE 10.`、`USAGE POINTER`、`USAGE THREAD-POINTER OCCURS MAX-LOOPS`、EXTERNAL 項目と `THREAD-LOCAL-STORAGE SECTION` があります。載っているのは Pro\*COBOL Programmer's Guide 8.1.6 の 12-15、19 と 26 の 12.5「Multithreaded Example」12-12 です。また 8.1.6 の「New Features」：「declarations for host variables are now allowed in the LOCAL-STORAGE and THREAD-LOCAL-STORAGE sections」（10.2 のマニュアル、What's New）。別の項目の VALUE 句で定数名を使う例を載せた Oracle のページはありません。
- ホスト変数に使えるレベル番号は 01 から 49 と 77 だけです（「Level Numbers」、8.0.5 3-6、19 2.2.18）。レベル 78 の記述項はホスト変数ではないので、この規則とは関係しません。

見つからなかった検索（2026-12-25）：

- ローカルの `reference/micro-focus/`：Visual COBOL 12.0 の他の COBSQL ページ（qzy1742952329320、mwm1742952510851、vpw1742952351254、zir1742952510930、czc1742952511148、cpe1742952510998、znh1742952511316、wsr1742952511382、pda1742952467598、fvj1742952479855、xcr1742952469651、udl1742952469882）は、定数にも VALUE にも触れていません。Visual COBOL 11.0 ja の COBSQL・CSQL の 73 ページ、Net Express 3.0・3.1・4.0 と Server Express 2.0・4.0 SP2 の COBSQL の章も調べましたが、この項目の説明はありません。
- ローカルの `reference/oracle/`：Pro\*COBOL Programmer's Guide 8.0.5、8.1.6、9.2、10.2、19、23、26、8.0.3 の HTML 版、Pro\*COBOL 1.8 と 8.0.5 の readme（w27、w28）。level 78、constant、VALUE clause、pointer、Local-Storage で検索しました。readme で関係するのは不具合 571777「An error was produced when FALSE was used in the VALUE clause of a variable declaration」だけです。
- WebSearch：`"Constants in a Value clause" Pro*COBOL`、`Pro*COBOL level 78 constant VALUE clause PCC error Micro Focus`。ヒットは Micro Focus と他社の VALUE 句のページで、レベル 78 についての Oracle の記述はありません。
- ブラウザー（Playwright MCP、ヘッドレス Chromium）：
  - Yahoo! JAPAN：`"Value 句の定数" Pro*COBOL` では amc の VALUE 句、COBCH1007、VC 4.0 の「Oracle 8 および Micro Focus COBOL」（`BKDBDBCSQLU002`、同じ一覧）が出ました。`"Pro*COBOL" "level 78" OR "78 level" precompiler` と `Pro*COBOL COBSQL 常量 VALUE子句 78` では、Oracle のマニュアル（8.1.5、9.2 ja、12.1 ja、26）、amc の「Oracle を使用する際の考察事項」と SE40 `dbcsql.htm`、入門記事が出ました。新しい内容はありません。
  - Bing：`"Pro*COBOL" "78" level constant COBSQL rejected`。検索と無関係な結果でした。
  - Google と DuckDuckGo はキャプチャが出るため（T0435）試していません。
- Wayback Machine：Net Express 3.1、Server Express 2.0・4.0 SP2 の COBSQL ページは `reference/` にあるため不要でした。

## Micro Focus：XML Extensions のコピーファイル、再調査（T0449、2026-12-25）

`lixmlrpl.cpy` の本文は見つからず、各 XML Extensions 文が何に置き換えられるかも分からないままである。これは製品にだけ付属する（`sample/xmlext`）。マニュアルには小さい二つのコピーファイルの全文、`lixmlall.cpy` の構成、`lixmldef.cpy` の一部があり、2026-12-23 の記録（[micro-focus.md](micro-focus.md#mf-xml-extensions)）はこれを見落としていた。

マニュアルにあるもの（Visual COBOL 11.0 日本語版、ブック GUID-94C902E2。Visual COBOL 2.2 XML Extensions User's Guide と RM/COBOL XML Extensions User's Guide 12.20 も同じ）：

- `lixmltrm.cpy` の全文：`Display "Status: " XML-Status.`、`Perform Display-Status.`、`XML TERMINATE.`、`Perform Display-Status.`（GUID-4119B965「アプリケーションの終了」、RM 12.20 の 102 ページ "Application Termination"）。
- `lixmldsp.cpy` の全文：段落 `Display-Status.` で、`If Not XML-IsSuccess`、`Perform With Test After Until XML-NoMore`、`XML GET STATUS-TEXT`、`Display XML-StatusText`、`End-Perform`、`End-If.`（GUID-AAA1CAEE「状態情報の表示」、RM 12.20 の 101 ページ "Displaying Status Information"）。
- `lixmlall.cpy`：オペランドが `COPY "lixmlrpl.cpy"` である `REPLACE` 文、続いて `COPY "lixmldef.cpy"`。`lixmlrpl.cpy` は "the operands of the REPLACE statement needed to define the XML statements, but not the REPLACE statement itself" を含む（GUID-5C5BE432「REPLACE 文の考慮事項」、GUID-A1EA9089「文の定義」、RM 12.20 の 99–100 ページ）。
- `lixmldef.cpy`：集団項目 `XML-data-group`（GUID-889B3758）。Micro Focus では `XML-Status PIC S9(4) COMP-5`、`XML-OK VALUE XML-WarningLimit THROUGH XML-StatusNonFatal`、`XML-Status-Edited PIC +9(4)`、`XML-MoreFlag PIC X COMP-X`、`XML-Flags PIC X(4) COMP-X`、"Used by XMLSetVersion" の `XML-COBOL-Version`。RM/COBOL は別の配置（`PIC S9(4) Sign Leading Separate`、`XML-OK VALUE XML-Success THROUGH …`、`XML-Status-Edited` なし）。定数名（`XML-TraceOffV` など、フラグと空白フラグの名前）は各文のページに名前だけがあり、トレースフラグ 0、1、3 以外は値がない（GUID-2F057417）。
- xmlif のエントリポイントはトレース出力にだけ現れる：`XMLImportFile`（GUID-2F057417 "XML TRACE"）、`XMLTrace`、`XMLSetVersion`、`XMLInitialize`、`XMLExportFile`、`XMLTerminate`（RM 12.20 の 87 ページ、XML TRACE）。トレースから、`XML INITIALIZE` が `XMLInitialize` の前に `XMLSetVersion` を呼ぶこと、呼び出しにソースの行番号とプログラム名が渡ることが分かる。各 `CALL` の引数は書かれていない。

したがって、マニュアルからこれらの文を正確に展開することはできない。コピーファイルでの拒否はそのまま（compatibility execution.md、XML Extensions）。

`lixmlrpl.cpy` の本文が見つからなかった調査先（2026-12-25）：

- ローカルの `reference/`：`micro-focus/visual-cobol-11.0-ja/` の GUID-94C902E2 の 218 ページ（全ページのタイトル、`CALL` を含む全ページ）、`rm-cobol/rm-cobol-12.20-xml-extensions.pdf`（`lixml`、`CALL "`、`xmlif`、`entry point`）。
- Visual COBOL 2.2 XML Extensions User's Guide（PDF、142 ページ）：Wayback Machine の `https://www.microfocus.com/documentation/visual-cobol/VC22/Visual_COBOL_XML_Extensions_Users_Guide.pdf` の 2024-07-18 のキャプチャ（2024-02-29 のキャプチャは 1 MiB で切れている。二つの範囲に分けて取得）。本文は 11.0 と同じ。`reference/micro-focus/visual-cobol-2.2-xml-extensions.pdf` として保存。
- microfocus.com：VC 2.2 と VC 4.0 の PDF、RM/COBOL 12.14 の PDF、extend ACUCOBOL-GT 9.2.5 の GUID-FD5AFA62 "COPY Files Simplify Coding" は、いずれも opentext.com の 404 ページへリダイレクトされる。Wayback Machine には GUID-FD5AFA62 のキャプチャがなく、liant.com と acucorp.com の `*xml*` もない（CDX、一時 "Temporarily Offline"）。
- amc.rocketsoftware.co.jp の `support/manuals.asp`：ACUCOBOL-GT と RM/COBOL のマニュアルはない。ED 2.3 英語版のページ GUID-5C81B0F3 は 11.0 と同じ本文。
- docplayer.net（古い RM/COBOL ガイド）：ホスト名が解決できない。
- grep.app（GitHub のコード検索）：Vercel のチェックポイントで「无法验证您的浏览器」（コード 29）。回避はしていない。
- WebSearch：`"lixmlrpl.cpy"`、`"XMLInitialize" OR "XML-Initialize" xmlif CALL cobol "lixmldef"`、`site:docs.rocketsoftware.com ACUCOBOL-GT XML Extensions "COPY Files Simplify Coding"`。結果はマニュアルのページだけ（amc、microfocus.com、docs.rocketsoftware.com、RM の PDF）。
- ブラウザー（Playwright MCP、ヘッドレス Chromium）：
  - Yahoo! JAPAN：`"lixmlrpl"`、`"lixmldef.cpy"`、`"lixmlall" github`、`"lixmlrpl" ACUCOBOL`、`"==XML INITIALIZE=="`、`"XML EXPORT FILE" CALL xmlif`、`"lixmlall.cpy" REPLACE`、`"lixmlrpl.cpy" 内容`、`"lixmltrm.cpy"`、`"lixmldsp.cpy"`、`"XML-data-group" "XML-Status" PIC`。amc と docs.rocketsoftware.com のマニュアルページだけで、コピーファイルの写しはない。
  - Bing：`"lixmlrpl.cpy"` と `"lixmlall.cpy" REPLACE`（en-US）：無関係な結果。
  - Google（"unusual traffic"）と DuckDuckGo（画像による確認）は CAPTCHA を出した。回避はしていない。

## Micro Focus：BASIS メカニズム（T0483、2026-12-25）

COBOL 3.2（HP による MPE/iX 5.0 向けの再版）から Visual COBOL 12.0 まで、Language Reference は BASIS メカニズムを同じように定義している。5.0 からは `PREPROCESS(BASIS)` が必要という一文が加わる。text-name がどのファイルを指すかは "a unique external file-name ... Lower case is translated into upper case" 以外に書いたページがなく、一連番号が存在しない場合や編集元プログラムの一連番号が昇順でない場合も書かれていない。結論（T0484 がこれに基づいて実装）と、定まらないまま残る点は [input](../using/input/README.md#the-basis-mechanism) を参照。

各ページの内容（挙げた版はどれも同じ文）：

- The BASIS Mechanism（ED 2.1 英語版、ED 2.1 から 11.0 日本語版、VC 2.3 U2 から 11.0 日本語版の HRLHLHCOMP0C、VC 12.0 の VXx5lDb2L5_aJr7hhpO9UQ、Object COBOL 4.1、NE 3.0 から 4.0、SE 1.0 から 4.0、Mainframe Express 2.5 の lrcomp 18.2、SE 4.0 SP1 から 5.1、NE 5.0、Mainframe Express 3.0、Reuze 6.0d の lhcomp0c、MPE/iX 5.0 の `language-reference-68.htm`）：編集制御ファイルと編集元プログラムは "two files"。"valid for fixed-format source only"。三つの文は "must be in upper case" で、それぞれ 1 行に収める。編集元プログラムには "numeric sequence numbers in ascending order" が必要。コードは "cannot be animated since there is no source file for reference"。
- 5.0 から（ED と VC 5.0 から 11.0 日本語版、VC 12.0 英語版）："To use the BASIS mechanism, you must specify the BASIS preprocessor directive: PREPROCESS(BASIS) or P(BASIS)." 2.1 から 4.0 と、それより古いすべてのマニュアルにはない。
- The BASIS Statement（HRLHLHCOMP0D、構文図 HRLHLHCOMP01IMG、12.0 の vTyNVv4vLDFqVfCDM8LkGA）：編集制御ファイルの最初の行。BASIS は 1 から 66 カラムのどこから始めてもよい。1 から 6 カラムに一連番号を置いてよく、その後に空白を一つ置く。text-name は "defines a unique external file-name which conforms to the rules for user-defined words. Lower case is translated into upper case"。定数は "conforms to the operating system rules for file-names"。
- The DELETE Statement（HRLHLHCOMP0E、HRLHLHCOMP03IMG、XgQvFVBOD_q4sctJW7NFmA）：6 桁の subject-sequence か範囲 `n-m`、コンマは "mandatory"。後に続く行は "are inserted in place of the last statement omitted"。
- The INSERT Statement（HRLHLHCOMP0F、HRLHLHCOMP12IMG、Eyib1hIrzBjB2zK04Q40MQ）：正の整数。後に続く行はその行の後に入る。"At least one COBOL statement must immediately follow"。
- 一般規則（HRLHLHCOMP0C）：DELETE が "wholly within area B ... not followed by a valid subject-sequence or subject-sequence-range, is treated as a COBOL DELETE statement"。各 DELETE の中でも編集制御ファイル全体でも昇順。
- Sequence Numbers（HRLHLHCPRO01U979、12.0 の pC9tH3utSDBy8Ten9JuDQw）："must be both numeric and in ascending order through the program"。順序は SEQCHK で検査できる。
- メッセージ：COBCH0019 "BASIS line number sequencing error"、"the statement DELETE 100-60 is incorrect"（12.0 Messages の puk1742953141611、VC 11.0 日本語版の HRERRHSERR0Y、SE 4.0 SP2 日本語版 `classic/emsynt.htm` の 0019）。COBCH0537 "BASIS mechanism (BASIS, DELETE or INSERT)" は本文のないフラグ付けメッセージ（ibt1742953177594、HRERRHSERRDO）。
- プリプロセッサ："REPLACE ... BASIS mechanism ... are not supported by the Compiler when a preprocessor is active and must be handled by the preprocessor"（Object COBOL 4.1 の prprep 17.3.3、SE 4.0 SP2 classic の 16.3.3、MPE/iX 5.0 の `system-reference-1-74.htm`）。CP プリプロセッサは "does not show the effect of BASIS"（VC 11.0 日本語版 HRPPRHPREP0F、prprep 17.4.1）。あるプリプロセッサの出力を別のプリプロセッサに読ませるには、前者を後者の指令の中に入れ子にする（HRPPRHPREP0F、`P(COBSQL) END-COBSQL P(CP) ... ENDP`）。
- 予約語（VC 3.0 と 11.0 日本語版の HRLHLHARES01U005）：BASIS と INSERT は OSVS、DOSVS、VSC2、COBOL370、MVS、OS390、ENTCOBOL でだけ予約語。ページには OSVS と VSC2 のアイコンがある。MPE/iX 5.0 は "For OSVS and VSC2 only"。

text-name のファイル、存在しない一連番号、昇順でない編集元プログラム、BASIS と最初の INSERT か DELETE の間の行、5.0 より前の指令について、調べたが見つからなかった（2026-12-25）：

- ローカルの `reference/micro-focus/`：上のページがあるフォルダすべて。加えて全フォルダで `edit control file`、`編集制御ファイル`、`BASIS` と `COBCPY`、`COPYEXT` または `copyfile`、`PREPROCESS` と `BASIS` を grep。上のページと CP プリプロセッサのページだけ。
- amc.rocketsoftware.co.jp（curl）：ED 2.1、ED 2.3、ED 2.3 U1、VC 2.3 U2、ED 3.0、VC 4.0、VC 5.0、VC 11.0 の PREPROCESS（HRCDRHCDIR56）、VC 11.0 の SEQCHK（HRCDRHCDIR5W）と統合プリプロセッサの 22 ページ HRPPRHPREP01 から 1B（`VC23U2/html/` は 404）：BASIS は HRPPRHPREP0F にだけある。`manuals/NE/books/Error_Messages.pdf`（日本語、ここではフォントを抽出できない）。`ED23U1/ed23indx.html` はフレームセットだけ。
- docs-be.rocketsoftware.com：12.0 Messages の COBCH0019 と COBCH0537（上記）。
- microfocus.com：Reuze 6.0d の `lhcomp0c` から `lhcomp0f`（同じ文）。2.3 から 5.0 の英語ページ（`VC23/EclWin`、`VC30/DevHub`、`VC40/EclWin`、`vc50/DevHub`、`ed30`、`ed40`）はリダイレクトだけ。
- Wayback Machine（`microfocus.com/documentation/reuze/60d/lhcomp0*` の CDX と `available`）："Temporarily Offline"。
- WebSearch：`"PREPROCESS(BASIS)" Micro Focus COBOL`、`Micro Focus COBOL "BASIS statement" "edit control file" text-name file COBCPY`、`"BASIS メカニズム" COBOL 編集制御ファイル`。Micro Focus と IBM のマニュアルページだけ。
- ブラウザ（Playwright MCP、headless Chromium）：
  - Yahoo! JAPAN：`"BASISメカニズム" OR "BASIS メカニズム" COBOL`（amc の HRLHLHCOMP0C、HRLHLHDSNI01U970、HRLHLHCPRO01U979、HRERRHSERRDO、NE のエラーメッセージ PDF、IBM COBOL for Linux の BASIS）。`"BASIS statement" "text-name" "Micro Focus" COBCPY`（COPY 文のページ、IBM、無関係なページ）。
  - Bing：`"BASIS mechanism" "edit control file" COBOL`（en-US：結果なし）。`"BASIS" "edit control file" COBOL COBCPY OR COPYEXT` と `COBOL BASIS 语句 INSERT DELETE 序列号 Micro Focus`（無関係な結果）。
  - Google（"unusual traffic"、429）と DuckDuckGo（画像による確認）：CAPTCHA、回避していない。
- Micro Focus の証拠ではないので使わない：検索結果にも出た IBM の BASIS 文（basis-name はライブラリから取る）。

## Micro Focus 2.1 から 2.3：レベル 16 から 18 のファイル名マッピング（T0495、2026-12-25）

レベル 16 から 18（Enterprise Developer、Visual COBOL、COBOL Server 2.1 から 2.3 Update 2）は、Server Express 4.0 SP2 や 3.0 から 11.0 と同じく、名前の要素ごとに `dd_` でマッピングします。パス リストは UNIX でも `;` 区切りで、`:` を使うのは COBOL 3.2 だけです。`DD_` は Windows の環境変数一覧にしか出てこないため、UNIX で `dd_` の次に `DD_` を探すことは、レベル 19 から 24 と同じく Server Express 4.0 SP2 の mgfile だけが根拠です。Windows では、2.1 から 5.0 は構成ファイルを `COBCONFIG` ではなく `COBCONFIG_` から読みます。

マニュアルの記述（すべて `reference/micro-focus/`。結論と必要な変更はタスク T0495）：

- Visual COBOL 2.3 Update 2 の ファイル名マッピング、BKFHFHNAMEU002：手順は 3.0 から 11.0 と同じで、Windows と UNIX の表が 1 つずつあります。`dd_` だけです。
- 2.1、2.2、2.2 Update 1 と 2、2.3、2.3 Update 1 の 1 ページの ファイル名（`BKFHFHNAME`）：同じ手順で、Windows だけです。
- 2.3 Update 2 の 複数パス、BKFHFHNAMES009：「UNIX： dd_dir=/a/b;/c/d;」と、OPEN INPUT、I-O、EXTEND、OUTPUT と SEARCHONCREATE（HRFLRHEXFH29、デフォルト OFF）の注。Server Express 1.0、2.0、2.2、4.0 SP1 と SP2、5.0、5.1 WrapPack 2 の fhname と 11.0 の BKFHFHNAMES009 でも UNIX は `;` です。
- 2.1 から 2.3 Update 2 の 環境変数 (Windows)、HRENRHENVV01：「DD_ ファイル名マッピングを定義する環境変数を識別するために使用されます」。COBDATA は 2.1 から 2.2 Update 2 では「システムで使用するために予約されています」、2.3 からは 11.0 と同じ文（Windows は `;`、UNIX は `:`）。`COBCONFIG_` は 3.0、4.0、5.0 と同じで、6.0 からは `COBCONFIG` です。
- 2.1 から 2.3 Update 2 の 環境変数 (UNIX)、BKCYCYAENV：COBCONFIG と COBDATA があり、`dd_` も `DD_` もありません。
- 2.3 Update 2 の 実行時構成、HRRTRHRTCF00 と HRRTRHRTCF01：「COBCONFIG_ (Windows) または COBCONFIG (UNIX)」。デフォルトのパスはありません。
- 2.3 Update 2 の 外部ファイル名割り当て、BKFHFHNAMES006：最後のハイフンまでの文字はすべて無視され、11.0 と同じです。
- 2.3 Update 2 の 強制ファイル名マッピングの例、HHFLCHNAME06：`$file1` は `dd_file1`、次に `file1` を探し、最後にファイル `$file1` を開こうとします。
- 2.3 Update 2 の 相違点のサマリー（GUID-B5925E0B）とその下のページ：Server Express や Net Express とのファイル名マッピングの違いはありません。
- 2.3 Update 2 の 環境変数：アルファベット順（GUID-F0C24B4E）：COBDATA は「各項目はセミコロンで区切られます」で、プラットフォームを分けていません。同じ版の HRENRHENVV01 はプラットフォームごとに書いており、Server Express 4.0 SP2 の cyaenv も同じです（`COBDATA=pathname[:pathname]...`）。

検索して見つからなかったもの（2026-12-25）：

- curl で amc.rocketsoftware.co.jp：`support/manuals.asp`。ED21、ED22、ED22U1、ED22U2、ED23、ED23U1、VC23U2 の目次 `tocViewVC.html` と ED23U2 の `tocView.html` をたどり、ファイル名、マッピング、環境変数、COBDATA、COBCONFIG、SEARCHONCREATE、`dd_`、移行、アップグレードを探しました。`DD_` を書いたページはほかにありません。VC23U2 には `mf-toc.html` がなく（404）、HRENRHENVV02、03 もありません。ED23 の `html2/BKCYCYAENV.html` は 404 です。
- microfocus.com/documentation：どの URL も OpenText へリダイレクト（301）されます。
- Wayback Machine（CDX）：`microfocus.com/documentation/visual-cobol/VC23*` には 184 件のキャプチャがありますが、英語のファイル名マッピングのページはありません。ヘルプ ファイル `VC_23u2HF9_for_Eclipse_for_UNIX.chm`、`VC_23u1HF3_…`、`VC_23_HF4_…` はどれも途中で切れており（22.6 MB のうち約 5 MB、Common Crawl）、開けません。`enterprise-developer/ed23*`：キャプチャなし。`supportline.microfocus.com/*` と `microfocus.com/documentation/*` のフィルター付き検索は「Temporarily Offline」でした。
- WebSearch：`"Visual COBOL 2.3" "Filename Mapping" dd_ environment variable "Multiple Paths"`。結果は VC 3.0 から 10.0 のページ（microfocus.com、現在はリダイレクト）で、同じ文です。
- ブラウザー（Playwright MCP、headless Chromium）：
  - Yahoo! JAPAN：`"dd_" ファイル名マッピング "複数パス" COBOL UNIX` は既読の amc のページ（SE40 fhname、ED22 BKFHFHNAME、ED90 と VC23U2 VS2015 の BKFHFHNAMEU002）だけでした。`"DD_" "dd_" "Server Express" OR "Visual COBOL" filename mapping environment variable` は SE50 の cyconf と cyaenv、docs.rocketsoftware.com の ED 9.0 Filename Mapping、VC 5.0 HRENRHENVV01、VC23U2 HODD00COMP（Net Express との共存：`COBCONFIG` または `COBCONFIG_`）、Rocket フォーラムのスレッド「dd_ variable」（2016、設定場所の話で、大文字小文字には触れていません）でした。
  - Bing（`"DD_" "dd_" filename mapping "Visual COBOL" UNIX "multiple paths"`）：無関係な結果（中国市場）。
  - DuckDuckGo：画像認証で、通していません。Google：試していません（キャプチャ、T0435）。

<a id="mf-3-2-file-mapping"></a>

## Micro Focus 3.2：外部ファイル名マッピング（T0243、2026-12-25）

COBOL 3.2 は自身のファイル名マッピングを文書化している：System Reference 第 1 巻の第 11 章。実質は Object COBOL 4.1 の fhname 2.3 のマッピングと同じで、いくつかの違いがあるだけなので、レベル 10 が 4.1 のページを借りる必要はない（実装した規則と拒否するものは [execution.md](../dialects/compatibility/execution.md)）。

- マニュアル：Micro Focus COBOL System Reference, Volume 1、HP 部品番号 B2433-90044、「Edition Issue 2 April 1994」（`system-reference-1-2.htm`）。COBOL 3.2.20 for Solaris の `main.1` が挙げる「COBOL System Reference (Issue 2, April 1994)」である。第 2 巻は B2433-90046、同じ版。
- ページ：第 1 巻 p. 51 第 11 章「Operation」（dd_、`DD_`、最初の要素、`.` を `_` と書く、`:` で区切る複数パス、検索順序、`%NLS%`、`&`、`$`、パイプ、COBDATA）；p. 59 データファイルの割り当て；第 2 巻 p. 19 実行時構成ファイルの `setenv`、「`$COBDIR/cobconfig` if COBCONFIG is undefined」；第 2 巻 p. 72 COBDATA（「the initial colon indicates that the current directory is to be searched first」）。
- 以前見つからなかったのは、T0238 が BB243390044 を誤った接尾辞で試したため。索引 `http://www.3kranger.com/HP3000/mpeix/doc3k/` に BB243390044.15145 と BB243390046.15153 がある。

調査記録（2026-12-25）：

- ローカル：`reference/micro-focus/cobol-3.2-sun/`（`main.1`、`changes.1`、`file.1`：dd_LPT1、cobcap がファイル名マッピングに置き換わったこと、長いパスのエラー 188 と 75、「External File-name Mapping」への参照）、`cobol-3.2.20-dgux/`、`cobol-4.0.5-dgux/`、HP 再版のほかの 5 冊（User Guide、Compatibility Guide）、`object-cobol-4.1/fhname.htm`。
- 3kranger.com：BB243390044.15145 の全 94 ページと BB243390046.15153 の全 105 ページ（取得済み、`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/` にある）。BB243390045.15145、BB243390045.15146、BB243390046.15147：404。
- amc.rocketsoftware.co.jp、VC23U2/Eclipse：BKFHFHNAMEU002（すべての要素、`dd_` のみ、`$`、`$$`）、BKFHFHNAMES009（複数パスは UNIX でも `;`、`dd_dir=/a/b;/c/d;`）、S010、S002、S004 から S006、U010、S011、S012（取得済み）。日本語版 COBOL 3.2 のマニュアルはこのサイトにもほかにもない。
- WebSearch：`"Micro Focus COBOL" 3.2 "file-name mapping" dd_ COBDATA "System Reference"`（REUZE、Net Express 3.0/3.1、Object COBOL 4.1、ED 2.3 の fhname ページ；3.2 のページはない）；`Micro Focus COBOL 3.2J ファイル名マッピング dd_ 環境変数 COBDATA`（Visual COBOL 5.0 から 10.0 のファイル処理の環境変数ページ；3.2J のものはない）。
- ブラウザー（Playwright MCP、ヘッドレス Chromium）：Yahoo! JAPAN `"Micro Focus COBOL" "System Reference" "File-name Mapping" 3.2`（1 件：BB243390044.15145/59.htm、同じ本）と `Micro Focus COBOL 3.2 ファイル名マッピング dd_`（SE 4.0 の cyaenv、VC 5.0 の HRENRHENVV01、無関係なページ）；Bing `"Micro Focus COBOL" "3.2" "External File-name Mapping"`（zh-CN の結果、無関係）；DuckDuckGo は画像チャレンジを出し、回避していない。

## Micro Focus：文のない ELSE と WHEN OTHER、THAN の代わりの THEN（T0463、2026-12-25）

コンパイラーのメッセージの本が両方を決めています。文がないときコンパイラーは `CONTINUE` とみなし、`THEN` は `THAN` を表します。[互換性](../dialects/compatibility/README.md)を参照。

- COBCH1113（Enterprise Developer 2.3 の HRERRHSERRN6、`ED23/html`、および 11.0、`ED110/Eclipse`）：「無条件文がない - CONTINUE とみなす」。プログラムに「条件文が含まれていますが、その後に無条件文が続いていません」。
- COBCH0676（同じく HRERRHSERRHC）：「THEN を THAN の代わりに使用している」。2.3 Update 2 と 11.0 の HRLHLHPDF60A：「THAN の代わりに THEN も使用できる」。
- Enterprise Developer 11.0 の目次（`toc.tsv`、メッセージ COBCH0001 から）で `ELSE`、`WHEN OTHER`、`THAN`、`無条件文` を探して見つけました。そこで COBCH0585「無条件文がない」（HRERRHSERREZ）も見ましたが、どんなときに COBCH1113 の代わりに出るかは述べていません。

## Micro Focus：COPY PREFIXING のアドレス名、バイト数の少ない BINARY (n)（T0463、2026-12-25）

HRLHLHCOMP02 が `PREFIXING` で変わるものに挙げるアドレス名は Hitachi のもので、Micro Focus にはそれを定義する構文がありません。PICTURE に必要なより少ないバイト数の `BINARY (n)` は引き続き拒否し、いまは点 UDT046 です。

- Visual COBOL 8.0、11.0 と Enterprise Developer 11.0 の HRLHLHCOMP02 の「アドレス名」が、ここにある日本語の本でのこの語の唯一の用例です（`visual-cobol-*-ja`、`enterprise-developer-*-ja` を grep）。
- Hitachi COBOL2002 言語 拡張仕様編（3021-3-605-60）15.2.1（308 ページ）：「アドレス名は，利用者定義語である … データ記述項の作業場所節または局所場所節で，ADDRESSED 句を指定することによって定義される」。`ADDRESSED` はここにある Micro Focus のどの本にもなく（`reference/micro-focus` を grep）、文法も Hitachi でだけ受け付けます。
- Visual COBOL 11.0 の HRLHLHPDF40Q：バイト数は PICTURE の 9 に必要なバイト数より小さくても、等しくても、大きくてもよい。収まらない数がどうなるかは述べていません。TRUNC（HRCDRHCDIR73）は PICTURE の桁数までしか切りません。

## Micro Focus：LINKAGE SECTION 以外のオフセットを持つレベル 78 の定数、表の LENGTH OF（T0463、2026-12-25）

LINKAGE SECTION と EXTERNAL レコード以外のレコードがどこに置かれるかも、`OCCURS` を持つ項目の `LENGTH OF` が 1 回の出現か表全体かも、述べたページはありません。どちらも今は点 UDT047 と UDT048 です。

- Visual COBOL と Enterprise Developer の HRLHLHPDF40R、Net Express 4.0、Server Express 2.0、Object COBOL 4.1 の lrpdf4：`NEXT` と `START OF` は LINKAGE SECTION と EXTERNAL レコードではレベル 01 の項目の先頭から、それ以外では DATA DIVISION または LOCAL-STORAGE SECTION の先頭から数えます。
- ALIGN（HRCDRHCDIR14）はレベル 01 と 77 の項目を境界に置くだけで、レコードの間に何があるかは述べていません。
- `LENGTH OF`：項目の「the size of the storage allocated for」（HRLHLHPDF40R、lrpdf4）、特殊レジスタ：「the current number of bytes of storage used by」（HRLHLHCLANU020、lrclan）。どちらも `OCCURS` を持つ項目には触れていません。

<a id="mf-3-2-tunables"></a>

## Micro Focus 3.2：ランタイム チューナブル（T0503、2026-12-25）

COBOL 3.2 には独自の 14 のランタイム チューナブルがあり、System Reference Vol 2 第 26 章 p. 19 にあります。その大半の働きは 3.2 のマニュアルで決まります。二つの値は点 `URR044` のまま残り、読み方をどのページも述べていない行は `URR043` です。

- 一覧：System Reference Vol 2 p. 19（B2433-90046、BB243390046.15153/19）。
- `isam_open_key_check=TRUE` は決まっています：OPEN 時にキーを検査し（p. 19）、固定ファイル属性の矛盾は OPEN を不成功にし（Language Reference p. 58 の OPEN 規則 6、BB243390047.15064）、キーは固定ファイル属性で（用語集 p. 85）、状態は 39 です（p. 80）。検査は 1.3 からで "is configurable" です（リリースノート `cobol-3.2-sun/changes.1.html` の "ISAM Key Check"）。ここの OPEN のとおり 39 で実行します。
- `isam_open_key_check=FALSE`（既定値）："Specifies whether or not the key descriptions specified in the program should be verified with those in an existing file during open processing"（p. 19）なので、OPEN 時にキーを照合しません。キーが合わないファイルに OPEN とその後の I/O が何をするかを探しました：p. 19、Vol 2 の索引（p. 105、p. 19 だけを指す）、Language Reference（pp. 58、80、85）、`changes.1.html` の "ISAM Key Check"（1.2.0 が固定長ファイルを検査しなかったとだけ述べる）。どれも述べていません：そのような OPEN は NOKEYCHECK（HRCDRHCDIR3Z）と同じく拒否します（T0527）。
- `same_proc_excl_detection=TRUE` は決まっています：同じ実行単位の OPEN が、他の実行単位の OPEN と同じ検査を受けます（`changes.1.html` と `cobol-3.2.20-dgux/man2-changes.html` の "Detection of multiple OPENs"、User Guide p. 35、BB243390049.15066/35、Vol 1 p. 30、BB243390044.15145/30）。それは "file locked"、9/065 です（User Guide p. 36）。ここでは実行単位の中でのこの検査を実装していないので拒否します。
- `long_filenames=FALSE` は未決：Vol 1 p. 59（BB243390044.15145/59）は長すぎる名前について、FILE STATUS があれば "a file status error"、なければ致命的エラー 188 とだけ述べ、状態コードはありません。
- `command_line_linkage=FALSE` は未決：p. 19 と、索引が指す User Guide p. 18（Passing the Command Line、BB243390049.15066/18）は、TRUE で Linkage Section が何を受け取るかだけを述べています。
- `isam_block_size`：p. 19 は 512、1024、2048、4096 を許し（2048 ではノードが 1536 バイト）、Vol 2 p. 54 と `file.1.html` は 512、1024、4096 だけを挙げます。ディスク上の内容しか変えないので、四つとも受け入れます。
- 行（`URR043`）：第 26 章（pp. 17-19）はエラーがランタイム システムを終わらせると言いますが、未知の名前がエラーかは言いません。80 文字はコメントについてだけ "including any new-line" と述べ、数値は "integer" とだけ言います。App L の COBCONFIG（p. 70）と索引（p. 105）はこれらのページだけを指し、リリースノートは cobconfig が cobcf に代わったとだけ述べます。
- ほかに検索したもの：Vol 2 の全 105 ページと Vol 1 の 94 ページで `cobconfig`、`tunable`、各チューナブル名。3.2 のリリースノート（`cobol-3.2-sun/*.html`、`cobol-3.2.20-dgux/*.html`）。cyconf の 14.3 と 14.4（8 進・16 進の数値、未知の名前を省く）は Server Express 4.0 SP2 のもので、3.2 の証拠ではありません。

## SQLERRD(1)：Pro\*COBOL と Db2 for z/OS（T0473、2026-12-25）

Pro\*COBOL は `SQLERRD(1)` の値を定めていません。Oracle Precompilers 1.8 から Pro\*COBOL 26 までのどのガイドも "This field is reserved for future use" と書き、`SQLERRD(2)`、`(4)`、`(6)` も同じです。`SQLERRD(5)` は解析エラーのオフセットです。Db2 for z/OS については、文書どうしの矛盾が Db2 12 にも Db2 13 にもあります。SQL Reference の表は `SQLERRD(1)` と `SQLERRD(2)` のそれぞれが静的スクロール可能カーソルの行数を持つと言い、Application Programming and SQL Guide は 2 つを合わせてダブルワードの値とし、`SQLERRD(1)` を上位ワードとしています。

見つかったもの：

- Pro\*COBOL の "SQLERRD" の節（8.3.4.5）："SQLERRD(1) This field is reserved for future use. SQLERRD(2) This field is reserved for future use."。Programmer's Guide 8.0.5、9.2、10.2、11.1、11.2、12.1、12.2、19（p. 8-9）、23（p. 8-9）、26、および Programmer's Guide to the Oracle Precompilers 1.8（`ch08.htm`、"SQLERRD"）。日本語版 19 と 26：「このフィールドは、将来の使用に備えて確保されています。」（`error-handling-and-diagnostics.html`、GUID-FC85E714-9147-4B58-A6FD-D54FA4710920）。図 8-2 は `05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMPUTATIONAL.` を VALUE なしで宣言しています。
- Pro\*COBOL 19、8.3.3.4 "Parse Error Offset"："an offset is stored in the SQLCA variable SQLERRD(5)"。1.8 `ch08.htm`："SQLERRD(5) This field holds an offset that specifies the character position at which a parse error begins"。
- Db2 12 SQL Reference SC27-8859-02、表 236 "Fields of SQLCA"（p. 2423）：SQLERRD(1) "For a sensitive static cursor, contains the number of rows in a result table when the cursor position is after the last row (that is, when SQLCODE is equal to +100)"。SQLERRD(2) も同じ文です。FETCH 文（pp. 2040–2041）："The number of rows of the result table are returned in the SQLERRD1 and SQLERRD2 fields of the SQLCA"（AFTER、LAST、ABSOLUTE、RELATIVE）。
- Db2 12 Application Programming and SQL Guide SC27-8845-02、"Determining the number of rows in the result table for a static scrollable cursor"（p. 763）："SQLERRD(1) and SQLERRD(2) together form a double-word value that contains the number of rows in the result table"。その C の例は `sqlerrd[0]` を "High-order word"、`sqlerrd[1]` を "Low-order word" として表示します。同じ章の OPEN 後の属性："These two fields together contain a double-word integer"。`GET DIAGNOSTICS ... DB2_NUMBER_ROWS` は DECIMAL(31,0) です。
- Db2 13 オンライン（ibm.com/docs、2026-12-25）："Description of SQLCA fields"（`db2-for-zos/13?topic=sqlca-description-fields`）と AP Guide のページ（`SSEPEK_13.0.0/apsg/src/tpc/db2z_determinenumberrowsstaticscrollablecursor.html`）に同じ 2 つの文があります。
- Micro Focus OpenESQL、"The SQLCA Data Structure"（Visual COBOL 12.0 iaf1742952518103、Enterprise Developer 10.0 dlo1743377749588）："SQLERRD(1) SQL server error number. SQLERRD(2) SQL server severity."（対応済み：拒否、`openesql.md`）。

検索したがそれ以上の答えがなかったもの（2026-12-25）：

- ローカルの `reference/`：`oracle/` の `SQLERRD` を含むすべてのファイル（Pro\*COBOL ガイド 8.0.3 から 26 の英語版と日本語版、Pro\*C 19、Precompilers 1.8、Pro\*COBOL 1.8 supplement）と `micro-focus/`（NE 3.0 から VC/ED 12.0 の OpenESQL、COBSQL、PROCOB のページ）；`ibm/db2-zos-12-*.pdf`（すべての `SQLERRD(1)`、`SQLERRD1`、`DB2_NUMBER_ROWS`）。Db2（DB2 ECM、HCO）の SQLCA の SQLERRD(3) 以外を説明する Micro Focus のページはありません。
- ibm.com/docs：Db2 10 の `SSEPEK_10.0.0/sqlref/src/tpc/db2z_sqlcafields.html` はタイトルだけを返しました。
- WebSearch：`"SQLERRD(1)" "SQLERRD(2)" "double-word" OR "doubleword" scrollable cursor number of rows result table`：Db2 10 と 12 の AP Guide のページ（en、es、zh、ja）、Db2 for i のフィールドの説明（OPEN 後の SQLERRD(2)、別製品）、CLI のページ。
- ブラウザー（Playwright MCP、ヘッドレス Chromium）：
  - Bing：`"SQLERRD(1)" "high-order" "SQLERRD(2)" "low-order" scrollable cursor`：無関係な結果。
  - DuckDuckGo：画像による確認、通過せず。
  - Yahoo! JAPAN：`SQLERRD(1) SQLERRD(2) ダブルワード スクロール・カーソル 行数`：Db2 12 の日本語の AP Guide のページ（同じ文）と Oracle のプリコンパイラ・ガイド。Db2 の 2 つの文を両立させるものはありません。

<a id="mf-cobconfig-defaults"></a>

## Micro Focus 11.0：既定値だけを受け入れるチューナー（T0528、2026-12-25）

後のレベルのランタイム構成ファイルの 6 つのチューナーは既定値だけを受け入れます。ページは他の値の目的を述べていますが、そのとき実行がどうなるかを述べていないためです。点 `URR045` から `URR050`（インベントリの `UDI053` から `UDI058`）です。

- `command_line_linkage`（`URR045`）：Enterprise Developer 11.0 と 10.0 の HRRTRHRTCF05 は既定値 FALSE（Windows）と TRUE（UNIX）、TRUE が連絡節に渡すもの、"このランタイム チューナーはリンクされた実行可能ファイルでのみ動作します" を挙げます。Server Express 4.0 SP2 の cyconf にもあり、既定値は TRUE です。リンクされた実行可能ファイルでない実行が他の値で何を得るかは、どちらも述べていません。指令 COMMAND-LINE-LINKAGE は実装済みです。
- `entry_point_mapper`（`URR046`）：HRRTRHRTCF1E と HRRTRHRTCF1F、HRRTRHRTCF1P は TRUE でマッパーが有効になるとだけ述べ、名前がどこから来るかを述べていません。Server Express 4.0 SP2 の cyconf にはありません。
- `error_on_duplicate_entry_point`（`URR047`）：HRRTRHRTCF1T は重複したエントリ ポイントを持つプログラムのロード時に RTS 119 "Symbol redefined" を挙げます。実行中のいつプログラムがロードされるかはどのページも述べていません。Server Express 4.0 SP2 の cyconf にはありません。
- `intra_process_record_locking`（`URR048`）：HRRTRHRTCF0S と Server Express 4.0 SP2 の cyconf は、FALSE ではプロセス内で 2 回開いたファイルの共有とロックをオペレーティング システムに任せ、その動作を述べていません。
- `strict_file_locking`（`URR049`）：GUID-0DC41FD2 は FALSE が下位互換性のためとだけ述べ、以前の動作を述べていません。Server Express 4.0 SP2 の cyconf にはありません。
- NUL の `filename_quote_char`（`URR050`）：HRRTRHRTCF11 と cyconf は文字を 1 つ取り、既定値は `"` です。`\0` は `filename_escape_char` の既定値としてだけ出てきます（HRRTRHRTCF12：NUL バイトをエスケープ文字とする。cyconf：エスケープ文字なし）。

2026-12-25 にさらに 5 つの拒否が点になりました（T0543）。根拠は `reference/micro-focus/` に保存したページです（日本語版 Enterprise Developer 11.0、Server Express 4.0 SP2 の cyconf）：

- `arguments_are_initial`（`URR051`）：HRRTRHRTCF0P は、TRUE のときトリガー（`run`、`cobrun`：引数 0 がトリガー、引数 1 がメイン プログラム）による実行の引数を、FALSE のとき（引数 0 は常にメイン プログラム）の引数を述べています。Server Express 4.0 SP2 の cyconf も同じで、実行可能ファイルではチューナーにかかわらず引数 0 がその名前だと述べています。どちらでもない実行はどちらも述べていません。
- `screen_cols`、`screen_lines`（`URR052`、`URR053`）：HRRTRHRTCF0F と HRRTRHRTCF0G は Application Output ウィンドウまたはコンソールの初期の幅と高さ（0 から 255）を与え、コンソールの既定値はオペレーティング システムのものです。0 が何か、コンソールがその大きさを取れないときどうなるかは、どちらも述べていません。Server Express 4.0 SP2 の cyconf にはありません。
- `acu_library` と `ansi_input_mode` は点ではありません：GUID-DD639017 は aculibs が何を与えるか（F-ERRNO などの外部項目。ACUCOBOL-GT が文書化しています）を、HRRTRHRTCF03 は TRUE が Windows の ANSI 文字セットでキー入力を読むことを述べています。どちらもここでは実装していません。
- COBOL 3.2 の `isam_open_key_check=FALSE`（`URR054`）と NOKEYCHECK（`URR055`）：T0527 と T0216 が調べました（[3.2 のチューナブル](#mf-3-2-tunables)、HRCDRHCDIR3Z、Server Express 4.0 SP2 の mgfile）。ページは検査したときの結果や、合わないキーを指定する入出力が何を得るかを述べていますが、キーが合わないファイルに OPEN や他の入出力が何をするかは述べていません。

<a id="mf-rewrite-collection-literal"></a>

## Micro Focus 2.1 から 2.2 Update 2：コレクションの REWRITE の FROM のリテラル（T0531、T0536、2026-12-25）

コレクションの `REWRITE` でリテラルを `FROM` に書くものは、その `KEY` のリテラルと同じくレベル 16（2.1）から受け付けます。2.1 から 2.2 Update 2 の図は一意名だけを描きますが、これらの版の 2 つのページがリテラルを書いており、PM は 2.1 もそれに従うと裁定しました（T0531）。

見つかったもの（すべて `reference/micro-focus/`。amc = `https://www.amc.rocketsoftware.co.jp/manuals/<site>/html/<page>`）：

- ED22、ED22U1、ED22U2、ED23 の COBCH1644「Cannot use KEY phrase with WRITE statement applied to lists」、GUID-CE0C473B：「you can use the KEY phrase with the REWRITE statement, which enables you to write to a specific location in your list」とあり、`rewrite stringlist from "New item" key 2 *> but this will update list at key 2` を挙げます。ED22 と ED22U1 は同じバイト列で、ED21 は 404 を返します。
- その親ページ GUID-2AE60433（COBCH1641 - COBCH1660）は ED22 から ED23 でこれを挙げます（ED21：404）。ED22 から ED22U2 の tocView.html はどちらのページにもリンクしません。各ページのフィードバックの件名が版を示します。
- 2.1 から 2.3 の REWRITE Collection、GUID-54161CCB：例 `rewrite stringList from "ITEM REWRITE" key 0`。本文は 2.1 から 2.2 Update 2 で同じバイト列、2.3 は空白だけが違います。
- 図 GUID-7FC564F6：2.1 から 2.2 Update 2 は `REWRITE identifier-1 FROM identifier-2 KEY identifier-3`、2.3 から（3.0 のバイト列）は `FROM {source-literal | source-identifier} KEY {key-literal | key-identifier}` と `INVALID KEY`、`END-REWRITE`。
- 2.1 から 2.2 Update 2 の同じ系統のページも同様です：READ Collection（GUID-07B98262、図 GUID-129A6E5F）と WRITE Collection（GUID-9F37A708、図 GUID-C13D0E12）の例は図にない書き方をします（`read stringList into val key 0`、図では必須の `KEY` のない `write stringList from "item 0"`）。文法は例だけを根拠に、この 4 つの文で `KEY` のリテラルをレベル 16 から受け付けます。
- 2.2（GUID-BB691CCC）、2.2 Update 1（GUID-D006DDF0）、2.2 Update 2（GUID-AD5D0C55）、2.3（GUID-333CECD0）の新機能（ED23 で読んだもの）：コレクションの文の変更はなく、リテラルが 2.3 で加わったとするページはありません。

探したが、それ以上の答えがなかったもの（2026-12-25）：

- `reference/`：2.1 から 11.0 の GUID-54161CCB と図 GUID-7FC564F6 を SHA256 で比較。同じ系統のページ GUID-07B98262、GUID-9F37A708、GUID-D45B9275、GUID-03EEDEF5 とその図。`enterprise-developer-2.1-en` には JVM のコレクションのページがありません。2.1 と 2.2 Update 2 の `HRLHLHCLAN01`、`HRLHLHCPRO01`、`HRLHLHGLOS01`：リストの REWRITE の記述はありません。
- curl で amc：ED21、ED22、ED22U1、ED22U2、ED23 の `tocView.html` を 集合、コレクション、リスト、辞書、collection、dictionary、新機能、COBCH16xx でたどりました。当たり：コレクションの文の 6 ページ、COBCH1606 と COBCH1607（2.1。リテラルの記述なし）、ED23 の新機能の部分木と JVM COBOL サポート GUID-DEAFFCA6、JVM コード GUID-9D20701D：コレクションの変更なし。
- microfocus.com/documentation：`visual-cobol/{VC21,VC22,VC221,VC222,VC23}/EclWin/GUID-54161CCB…` と `enterprise-developer/{ed22,ed221,ed222,ed23}/ED-Eclipse/…` はすべて OpenText の 404 にリダイレクトします。
- Wayback Machine：`documentation.microfocus.com` の infocenter のパスと `www.microfocus.com/documentation/` の下で GUID-54161CCB と GUID-7FC564F6 を availability API で調べました：保存なし（23 回）かエラー（7 回）。CDX は「Temporarily Offline」で、既知の保存にも空を返したため、この日は使えませんでした。
- WebSearch：`"rewrite stringList from" COBOL`、`"REWRITE Collection 文" COBOL リスト 辞書`、`COBOL REWRITE 集合 列表 字典 "rewrite" "key 0" Micro Focus JVM COBOL`、これに `"source-literal" "collection-identifier"` や `Visual COBOL 2.2 collection syntax` を加えたもの、`site:community.rocketsoftware.com OR site:portal.microfocus.com …`。当たりは VC 2.3 から 9.0 の GUID-54161CCB、9F37A708、07B98262 だけで、例は同じでした。Rocket KB やコミュニティの投稿はありません。
- ブラウザー（Playwright MCP、ヘッドレス Chromium）：
  - Google：429、CAPTCHA。DuckDuckGo（html 版と JS 版）：画像の確認。Bing：無関係な日本市場の結果。
  - Yahoo! JAPAN：`"REWRITE Collection" "stringList" COBOL` は academia.edu の 2017 年の本だけ（2.x のマニュアルではなく、開いていません）。`"REWRITE Collection 文"` で ED23U1 の GUID-CE0C473B が見つかり、結論につながりました。

<a id="mf-data-without-section-header"></a>

## Micro Focus：節の見出しなしでデータを持つ呼び出しプロトタイプとメソッド（T0505、2026-12-25）

どちらもページに根拠があり、どちらも以前から受け付けていました。呼び出しプロトタイプは、手続き部の見出しのない `ENTRY` も受け付けるようになりました。メソッドのこれらの記述項はその局所記憶域です。

見つかったもの（すべて `reference/micro-focus/`）：

- 呼び出しプロトタイプの例 `sample.cpy`：`program-id. "c_typedefs" is external.` の後に見出しのないレベル 77 とレベル 01 の `TYPEDEF` の記述項があり、その後に手続き部の見出しのない `entry "my_C_function" using …` があります。Enterprise Developer 2.1（英語）と Visual COBOL、Enterprise Developer 3.0 から 11.0（日本語）の HRLHLHEXAM02、Mainframe Express 3.0、Net Express 5.0 と 5.1 WrapPack 1、Server Express 4.0 SP1、4.0 SP2、5.0、5.1 WrapPack 2 の lhexam02、COBOL 3.2 の Language Reference - Additional Topics（1994 年。HP MPE/iX 5.0 の再版、`additional-topics-51.htm`）で同じです。2.1 から 2.3 Update 2（日本語）では HRLHLHEXAM01 です。
- メソッドのデータ、Server Express 4.0 SP2 の opmeth（「Method Data」）：「A method can also have data of its own; you can declare the following types of storage section in a method: Local storage .. Linkage」。
- Server Express 4.0 SP2 の opclap（パラメーター化クラス）：メソッド "add" は `method-id. "add".` の直後、`linkage section` の前に `01 newEntry usage object reference LinkEntry.` を書いています。ほかのメソッドは `local-storage section.` を書きます（Server Express 2.0 の opclap は別の例で、この書き方はありません）。
- Personal COBOL 1.1 のクラスライブラリの chararry.cbl（1996 年）：メソッド "setValue" は `method-id.` の直後、`linkage section` の前にレベル 01 の記述項を 3 つ書いています。
- マネージ COBOL：method-specification（GUID-2D5E9319、ページ GUID-09EFFEEC、2.1 から 12.0）はメソッドの見出しの後に `[ local-data-item ... ]` を描きます。2.1 の例は `method-id` の直後にデータ項目を書いています。

探したが、それ以上の答えがなかったもの：`reference/` にある opmeth は Server Express 4.0 SP2 のものだけです。Visual COBOL 11.0 の OO のページ（HRLHLHOOXT01 から 08、HRLHLHPDFX01 から 09）は、メソッドの中の節の見出しについて何も書いていません。

<a id="mf-typedef-level-77"></a>

## Micro Focus：レベル 77 の TYPEDEF（T0549、2026-12-25）

COBOL 3.2（1994）から 12.0 までのどの版でも、マニュアルは自己矛盾しています。構文規則は TYPEDEF をレベル 01 にだけ許しますが、呼び出しプロトタイプの例、その説明文、付属ツール h2cpy の文書化された出力は、C の基本型をレベル 77 の typedef として宣言しています。TYPEDEF とレベル番号を結び付けるコンパイラ メッセージはなく、より新しい、またはより具体的なページで決着することもありません。

見つかったもの：

- 規則、レベル 01 のみ：HRLHLHPDF40P と HRLHLHPDF402（Visual COBOL と Enterprise Developer 2.1 から 11.0、英語版と日本語版）、`qo51SC5ugeFXC~jy9tmaWQ` と `Tfjic764VsGVq1VCOQiEog`（Visual COBOL 12.0）、`4vTyLBh3YcG8IdJmgCZvbQ`（11.0 英語版）、`lhpdf40p.htm`（Net Express 5.0）、`lrpdf4.htm`（Net Express 3.0 から 4.0、Server Express 1.0 と 2.0、Object COBOL 4.1）、COBOL 3.2 Language Reference p. 33 と 37（HP MPE/iX 版、`language-reference-33.htm`、`-37.htm`）："The TYPEDEF clause can be specified only in data description entries whose level-number is 01."
- 呼び出しプロトタイプの例 sample.cpy のレベル 77 とその説明：HRLHLHEXAM02（英語版 2.1、日本語版 3.0 から 11.0）、HRLHLHEXAM01（日本語版 2.1 から 2.3 U2）、`E0xhRPhdpL~1Y3O2QRXHuw`（12.0 英語版）、`lhexam02.htm`（Net Express 5.0、Server Express 4.0 SP2、Mainframe Express 3.0）、COBOL 3.2 Additional Topics p. 51：`77  int  pic s9(9)  comp-5 is typedef.` と "Level 77's that map all the basic C data types to COBOL typedefs"（日本語版：「C の基本的なデータ型を COBOL の型定義にマッピングするレベル 77 のデータ項目」）。"Remove the level 77 data items that are not needed" に従って編集した版も、レベル 77 の typedef を四つ残しています。
- h2cpy の章のレベル 77：Object COBOL 4.1、Server Express 2.0 と 4.0 SP2（日本語版）の `prh2cp.htm`：出力には "general COBOL typedefs that correspond to equivalent C data types" が含まれ、`77 char pic s9(2) comp-5 is typedef.` などと並んでいます。COBOL 3.2 User Guide p. 60（Motif の MainW.cpy）：`77  data-pointer      pointer is typedef.`、`77  uns-int  pic 9(9) comp-5 is typedef.`
- レベルのメッセージはない：12.0 Messages の目次（`toc.json`、COBCH の題 1929 件）で TYPEDEF を含むのは COBCH0696、0756、1551、1874、1888、2405（最初の句であること、メインフレーム エミュレーションのみ）の六つで、どれもレベルについてではありません。レベルのメッセージ COBCH0206、0219、0225、0298、0344 は TYPEDEF に触れません。対照として、Fujitsu NetCOBOL には JMN1693I-S「TYPEDEF 句はレベル番号 01 の項目だけに指定できます」（メッセージ説明書、Yahoo! JAPAN の抜粋で確認）がありますが、Micro Focus には対応するものがありません。

検索したがそれ以上の答えがなかったもの（2026-12-25）：

- ローカルの `reference/micro-focus/`：`visual-cobol-*`、`enterprise-developer-*`、`net-express-*`、`server-express-*`、`object-cobol-*`、`mainframe-express-*`、`cobol-for-unix-hp-mpeix-5.0`、`personal-cobol-1.1`（その `c2.cpy` はレベル 01 のみ）で `typedef` を含むすべてのページ。
- amc（curl）：Visual COBOL 11.0 の h2cpy のサブツリー（HHUICHH2CP02、GUID-3A2313B8、GUID-AA2B78F2、HHUICHH2CP0A、HHUIRHH2CP08、HHUICHH2CP0B、HHUIRHH2CP09、HHUIRHH2CP0A、HHUIRHH2CP0E から 0G、HHUIRHH2CP02、BKPRPRH2CP）：レベル 01 の typedef だけで、汎用のレベル 77 typedef の一覧はもう載っていません。呼び出しプロトタイプ HHCLCHCALL12、14、15、17（cbltypes.cpy、cblproto.cpy）：レベル 01 のみ。
- docs-be.rocketsoftware.com：上の 11 のメッセージ（`reference/` に保存）、COBCH0240（`ioq1742953157594`、報告書の項について）。
- WebSearch：`Micro Focus COBOL "77" "is typedef" level 77 TYPEDEF`、`COBOL TYPEDEF 句 レベル 77 Micro Focus`、`"is typedef" "77" h2cpy sample.cpy c_typedefs`、`COBCH TYPEDEF level 01 error message Micro Focus "TYPEDEF" "level"`、`site:amc.rocketsoftware.co.jp TYPEDEF 77 レベル 型定義`：上記のページ、isCOBOL（01 または 77 を許す、他社）、Fujitsu BS2000（01 のみ、他社）。`10252761.microfocus.com` は名前解決できません。
- ブラウザー（Playwright MCP、ヘッドレス Chromium）：Google は 429（異常なトラフィック）、DuckDuckGo（html、lite、通常版）は画像による確認で通過せず、Bing（`"comp-5 is typedef" 77`、`site:docs.rocketsoftware.com TYPEDEF "level 77" COBOL`）は無関係な結果、Yahoo! JAPAN `COBOL "is typedef" 77 レベル TYPEDEF句`：amc の HRLHLHEXAM01 と上記の Fujitsu のメッセージ。

<a id="versions-and-iso-t0015"></a>

## ILE COBOL、ACUCOBOL-GT、NonStop の 2 つ目のリリース、日立の変更履歴、ISO の本文（T0015、T0010、T0039、2026-12-25）

実際のブラウザ（Playwright MCP、ヘッドレス Chromium）と curl で、T0015 の 4 つの資料のうち 3 つと、公開されている ISO の本文 2 つが見つかりました。別のリリースの NonStop のマニュアルは第三者のサイトにしかありません。ISO/IEC 1989:2023 の本文と、発行された 2014 年版の本文は、公開されたどこにも見つかりませんでした。ファイルは [reference/README.md](../../../reference/README.md)（T0015 と記した行）にあります。

見つかったもの：

- ILE COBOL Language Reference V6R1、SC09-2539-06（2008）：`public.dhe.ibm.com/systems/power/docs/systemi/v6r1/en_US/sc092539.pdf`。同じ場所に V5R4 と V5R3 もあり、V7R1 は 404。付録 E（p. 637）は `COMP-5` と `COMPUTATIONAL-5` を「(3)」、サポートなしとします。7.3 では「(1)」、IBM 拡張です。7.3 のマニュアル自体が、7.1、7.2、7.3 で加わったものを挙げています（「What's New」、pp. 5-7）。
- ACUCOBOL-GT extend 10.1.1 と 10.2.1 のリリースノート：Wayback Machine に `www.microfocus.com/documentation/extend-acucobol/1011/Extend_1011_Release_Notes.pdf`（2022-11-28）と `…/1021/Extend_1021_Release_Notes.pdf`（2024-10-12）があります。手がかりは保存された `acumanuals1021` のページ（2020-11-25）で、以前の検索はこれを調べていませんでした。
  - 10.1.1 の「What's New」：ECN-4483（OEM データ、`TRANSLATE-TO-ANSI` の復活）だけ。残りは修正です。
  - 10.2.1 の「What's New」：ECN-4540（RETURN-CODE と RETURN-UNSIGNED をスレッドごとに保持）、ECN-4560、ECN-4552、ECN-4577、ECN-SQL160、ECN-SQL161。ECN-4585 はツリービューのメッセージを変えます。どれも構文を変えません。
  - docs.rocketsoftware.com の ACUCOBOL-GT 10.5.1 と 11.0 の文書の付録 C にも同じことがあります：「Changes Affecting Version 10.1.1」と「Changes Affecting Version 10.2.1」（map `_5rpVTQ1O1eamOr8WSvEng`、topic `vIg3UG1rCpBbNw1VsMAI1Q` と `bxIdkvQx5Nf4ynR657oQrw`）。そこにある 10.5.0、10.5.1、11.0 のリリースノートは、それぞれの ECN しか挙げていません。
- 日立 COBOL2002 の日本語の変更履歴：itpfdoc.hitachi.co.jp には拡張仕様編の HTML 版もあり、「変更内容」と「付録 各バージョンの変更内容」があります：
  - 3021-3-605-60：`GD450003.HTM` と `GD450588.HTM`（付録D、3021-3-605 から -50 までの全版）；-50：`GD450003.HTM`；-40：`GD450002.HTM`。
  - 3020-3-D45-Q0：`GD450003.HTM` と `GD450576.HTM`（付録C、A0 から P0）；3020-3-D45-J0：`GD450003.HTM` と `GD450558.HTM`。
  - したがって poppler-data は要りません。
- HPE NonStop：HP や HPE 自身による 2 つ目のリリースはありません。「HP COBOL Manual for TNS/E Programs」520347-006（2010 年 8 月）は、第三者のサイト `nonstoptools.com/manuals/ECobol.pdf` の Wayback の写し（2015-02-20。サイトは 503）しかないので、使わず保存もしていません。HP 自身の `docs.hp.com/en/520347-00{3,4}/` にある 520347-003 と -004（Wayback、2008）は約 130 KB で切れていて開けません。-005 は 2024 年の 301 だけです。`support.hpe.com/hpesc/public/api/document/c02126620` は 862332-001（2016 年 5 月）で、手元のマニュアル（862332-003）の初版なので別のリリースではありません。保存していません。
- ISO 1985 の組み込み関数：FIPS PUB 21-3 は ANSI X3.23a-1989「Intrinsic Function Module for COBOL」の全文です（`nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-3.pdf`）。ISO 1989:1985/Amd 1:1992 がこれを採用しています。42 の関数は 2.5 節（ACOS）から 2.46 節（WHEN-COMPILED）で、表 1 は pp. A-30 から A-32 です。スキャンの文字層は OCR です。
- ISO 2014：ISO/IEC FCD 1989（FCD 1.0、2010-07-13）。SC22 が N4561 として公開しています（`www.open-std.org/jtc1/sc22/open/ISO-IECJTC1-SC22_N4561_ISO_IEC_FCD_1989__Information_technol.pdf`、901 ページ）。CD 1.2（2009）より新しい版です。8.9 の予約語と 87 の関数（15 章、15.7 ABS から 15.93 YEAR-TO-YYYY）は CD 1.2 と同じです。2001 年の FCD と比べて関数が 11 個増えています：COMBINED-DATETIME、FORMATTED-CURRENT-DATE、FORMATTED-DATE、FORMATTED-DATETIME、FORMATTED-TIME、INTEGER-OF-FORMATTED-DATE、LOCALE-TIME-FROM-SECONDS、SECONDS-FROM-FORMATTED-TIME、SECONDS-PAST-MIDNIGHT、TEST-FORMATTED-DATETIME、TRIM。
- ISO 2023：新機能の一覧だけ。COBOL コンソーシアム「2023年版COBOL国際規格の新機能の概要」（高木渉、SC22/WG4 コンビーナ。2024-10-08、2025-05-16 更新）。規格の前書きの一覧に沿っていますが、組み込み関数と翻訳指示は省いています。`B-XOR`、`B-SHIFT-L`、`B-SHIFT-R`、`B-SHIFT-LC`、`B-SHIFT-RC`、63 文字の語、秒数付きの `CONTINUE`、`DELETE FILE`、`EC-I-O-WARNING`、`PERFORM … UNTIL EXIT`、行順ファイル、`SUPPRESS WHEN`、`COMMIT` と `ROLLBACK`、`USAGE … NO SIGN` などを挙げています。
- JIS：ITSCJ の 2021 年度の報告によると、JIS X 3002:2024 となった JIS 原案は ISO/IEC 1989:2014 に、JIS X 3002:2011 は 2002 に対応します。2023 に対応する JIS はありません。ISO では次の版 ISO/IEC DIS 1989（iso.org standard 87736）が進んでいます。

検索エンジン（2026-12-25）：

- Google：最初の検索で `/sorry/`（HTTP 429）。回避していません。
- DuckDuckGo：`duckduckgo.com` は画像による確認、`html.duckduckgo.com` は空のページ。通過していません。
- Bing：COBOL の検索ではどれも検索と無関係な結果（Anna's Archive、クイズのページ）。使っていません。
- Yahoo! JAPAN：使えます。英語、日本語、中国語で約 55 件を、結果ページから同一オリジンの fetch で実行しました。

Yahoo! JAPAN での検索と結果：

- `"ILE COBOL" "Language Reference" sc09-2539`：`ibm.com/docs/…/ssw_ibm_i_71/rzasb/sc092539.pdf`、`ibm.com/docs/it/ssw_ibm_i_75/pdf/sc092539.pdf`（ここからはどちらも 403）、`public.dhe.ibm.com/…/v6r1/en_US/sc092540.pdf`（Programmer's Guide。ここから LR にたどり着きました）。
- `ACUCOBOL-GT 10.1.1 release notes`、`"extend" "10.1.1" acucobol`、`"10.2.1" acucobol release notes`、`"Version 10.1.1" ACUCOBOL-GT`、`"extend 10.2.1" Micro Focus`、`ACUCOBOL-GT 10.2.1 リリースノート`、`ACUCOBOL-GT 10.2.1 发行说明`、`acumanuals1011`、`acumanuals1021`、`extend_1021.chm OR extend_1011.chm`：`acumanuals1010` と `acuarchive` のページ、docs.rocketsoftware.com の 9.2.5 と 10.5.x の文書だけ。10.1.1 や 10.2.1 そのものはなし。
- `"COBOL85 for NonStop" manual`、`"NonStop COBOL" manual TNS/E 528615`、`"HP COBOL for NonStop Systems" Manual`、`HPE NonStop COBOL Manual TNS/E TNS/X pdf`、`"COBOL85 Manual" Tandem pdf`、`site:bitsavers.org tandem cobol`（結果なし）、`site:support.hpe.com "NonStop COBOL Manual"`、`"NonStop COBOL" マニュアル`、`"COBOL85" Tandem NonStop 手册`、`"862332-002" OR "862332-001" COBOL`、`"Native COBOL" NonStop "Manual"`、`"COBOL Manual for TNS and TNS/R Programs"`、`"520347" COBOL Manual TNS/E`、`"HP COBOL Manual for TNS/E Programs"`：`nonstoptools.com/manuals/ECobol.pdf`、HPE の docId `a00022741en_us`（手元のもの）と `c02126620`。TNS と TNS/R のマニュアルはなし。
- `"ISO/IEC 1989:2023" draft pdf`、`"1989:202x" COBOL working draft`、`"ISO/IEC CD 1989" COBOL 2023`、`"ISO/IEC DIS 1989" COBOL`、`PL22.4 COBOL working draft 2020`、`"COBOL 2023" reserved words list`、`"ISO/IEC 1989:2023" "reserved words"`、`"ISO/IEC 1989:2023" new intrinsic functions`、`"COBOL 2023" "intrinsic function"`、`"ISO 2023" COBOL new functions gnucobol`、`COBOL 2023 標準 組込み関数 追加`、`COBOL 2023 国际标准 内部函数`、`COBOL 2023 新功能 保留字`、`"WG4" COBOL 2023 "foreword" new features list`、`"1989:2023" "B-XOR"`、`"ISO/IEC 1989:2023" 予約語`：iteh のサンプル（手元にあり）、iso.org のページ、Wikipedia、COBOL コンソーシアムの記事、Qiita やブログのページ。2023 の草案はなし。
- `"1989:2014" FDIS COBOL pdf`、`"1989:2014" "reserved words" draft "FCD"`、`"ISO/IEC 1989:2014" "intrinsic functions" list FORMATTED-DATETIME`、`INCITS "COBOL" "working draft" 2014 "WD 1.11" OR "WD 1.12"`、`site:open-std.org 1989 COBOL`、`"cobolstandard.info" 2023 OR 2019 OR 2020 draft`、`"PL22.4" COBOL documents`、`"ISO/IEC TR 24716" COBOL`：open-std.org の SC22 のページ。ここから N4561 が見つかりました。それより後のものはなし。
- `JIS X 3002 COBOL 閲覧`、`JIS X 3002:2011 COBOL`、`JIS X 3002 COBOL 予約語 一覧`、`JIS X 3002:2024 予約語`：ITSCJ（原案の作成者）と COBOL コンソーシアムのページ。kikakurui.com と jis.eomec.com にある JIS の本文の写しは権利者のものではないので、開いていません。

直接開いたか調べた場所：

- www.ibm.com：curl で `docs/en/ssw_ibm_i_{61,71,72,73,74,75,76}/{pdf,rzasb}/sc092539.pdf`、ブラウザで `docs/en/i/7.5` と `…/ssw_ibm_i_75/pdf/sc092539.pdf`：すべて 403（「IBM notice: The page you requested cannot be displayed」）。2026-12-14 に取得した 7.3 も同じ。ウィンドウのあるブラウザーでは 7.5 の 2 冊を取得できます（[下](#missing-manuals-browser)）。
- public.dhe.ibm.com `systems/power/docs/systemi/`：フォルダ v5r2、v5r3、v5r4、v6r1。`sc092539.pdf` は v5r3、v5r4、v6r1 で 200、v7r1 で 404。
- docs.rocketsoftware.com：検索 API（`/api/khub/clustered-search`）と、map `_5rpVTQ1O1eamOr8WSvEng`（10.5.1）、`nB056o8QN_tlVXpGJ0JQxA`（11.0）、`XZsV4h7bA0F89o33e9VSfg`、`MA~LdmBdIIA1lRPg6XFJQQ`、`0jWKypVyvYO34jj8uIBTMw`（10.5.x のリリースノート）の目次。トピックの閲覧ページはヘッドレスでは「Skip to main content」しか出ないので、本文は `/api/khub/maps/<map>/topics/<topic>/content` から取りました。
- www.microfocus.com `documentation/extend-acucobol/acumanuals1010/`（ブラウザ）：opentext.com へリダイレクト。Wayback CDX：`acumanuals1021` は 2020、2022、2024 年。`acumanuals1011` はなし。`1011/` と `1021/` は 2023 から 2025 年の Web ヘルプのページ。
- itpfdoc.hitachi.co.jp：`manuals/3021/30213605{40,50,60}/` と `manuals/3020/30203D45{J0,Q0}/` の `GD450001.HTM` から `GD450003.HTM` と付録のページ。`3021360570` は 404。
- Wayback CDX の docs.hp.com：`en/520347-003/520347-003.pdf` と `en/520347-004/520347-004.pdf` は 2008 年に 200 だが、どちらも 130,769 バイトで壊れている。`en/520347-005/520347-005.pdf` は 301（2024）だけ。Yahoo! JAPAN `"520347-006"`：nonstoptools.com だけ。`"520347-012" COBOL`：なし。`site:support.hpe.com "COBOL Manual for TNS/E Programs" 520347`：c02126620 だけ。
- nonstoptools.com `manuals/ECobol.pdf`：503。Wayback CDX：2015、2016、2022 年は 200（8.7 MB）、2024 年（0.8 MB）。
- open-std.org：`jtc1/sc22/wg4/`（2000 年のページで、cobolstandard.info を指す）、`jtc1/sc22/open/`（2,344 ファイル、2010 年の N4600 前後まで。COBOL は N4561 だけで、N4171 は 2005 年の WG4 議事録）、`jtc1/sc22/docs/documents`。
- Wayback CDX の cobolstandard.info：`j4/files/` は 931 ファイルで、最後は 2014 年（`14-0002.doc`）、ほかに `std.zip`（CD 1.2、手元にあり）。`wg4/open/` は 2002 から 2004 年の文書と `wd1-5.zip` で、中身は「STD 2005-07-07.pdf」、2005 年の作業原案で CD 1.2 より古いので保存していません。`isocobol.org`：なし。
- isotc.iso.org `livelink/livelink/open/jtc1sc22`（Wayback 2015）：「WG 04 COBOL」のあるフォルダの一覧だけで、文書はなし。
- www.iso.org（`standard/74527.html`、`standard/87736.html`、OBP `obp/ui/en/#iso:std:iso-iec:1989:ed-3:v1:en`）と webstore.ansi.org（`standards/iso/isoiec19892023`、`preview-pages/…1989-2023.pdf` と `…1989-2014.pdf`）：Cloudflare の確認ページと 403。回避していません。
- jisc.go.jp `app/jis/general/GnrJISSearch.html`：「サービス停止のお知らせ」（502、JIS の検索と閲覧のサービスが停止中）。このため JIS X 3002 の無料閲覧は確かめられませんでした。
- nvlpubs.nist.gov `nistpubs/Legacy/FIPS/fipspub21-{1,3,4b}.pdf`：200（21-3 を保存）。`fipspub21-4a.pdf`、`fipspub21-2a.pdf`：404。
- www.hitachi.co.jp `Prod/comp/soft1/cobol/pdf/cobol_trends.pdf`：スライドで、日本語の文字層がないので使っていません。

除外：Google、DuckDuckGo、iso.org、webstore.ansi.org の確認と www.ibm.com の 403 は回避していません。権利者でないサイトにある ISO や JIS の本文、HP のマニュアルの写しは使っていません。

<a id="exec-sql-browser-search-t0547"></a>

## マニュアルが定めない EXEC SQL の点、ブラウザで検索（T0547、2026-12-25）

ブラウザ検索は 8 つの点のどれも定めなかった。したがってすべて拒否のままとする：`USQ071`（RAW の型の GET DESCRIPTOR で別の型へ入れること）、DESCRIBE BIND VARIABLES のパラメーターの SQLNAME（`USQ074`）、開いていないカーソルの FETCH のエラー（`USQ077`）、T0539 の OpenESQL のカーソルの 5 つの拒否（[sql.md](sql.md#openesql-cursor-options-t0539)）。下で見つかったページは、[sql.md](sql.md) の記録がすでに引いている内容の繰り返しか、別の文や製品の話である。

検索エンジン（2026-12-25、Playwright MCP、ヘッドレス Chromium）：

- Google：最初の検索で `/sorry/`（HTTP 429）。回避はしていない。
- DuckDuckGo：`duckduckgo.com` と `html.duckduckgo.com` のどちらも画像のチャレンジ。通していない。
- Bing：最初の語だけの結果（「Pro」「get」の辞書ページ）。使っていない。
- Yahoo! JAPAN（Google のインデックスを表示）：使える。英語、日本語、中国語で 50 の検索を、結果ページから同一オリジンの fetch で実行。
- docs.rocketsoftware.com：検索 API（`/api/khub/clustered-search`）で 17 の検索。トピックの本文は `/api/khub/maps/<map>/topics/<topic>/content` から。

**`USQ071`、RAW の項目を GET DESCRIPTOR で別の型のホスト変数へ入れること**：

- Pro\*C/C++ Programmer's Guide 19、14「ANSI Dynamic SQL」（`docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/ANSI-dynamic-SQL.html`）、GET DESCRIPTOR の Usage Notes：「For both input and output, you must set the type to be the external type of your host variable」。14.2：「The DESCRIBE execution produces internal types and lengths that differ from your host variable external types and length」。項目の TYPE と別の型のホスト変数の間の変換はない。
- Pro\*COBOL Precompiler Programmer's Guide 8.1.5、A68023-01、10「ANSI Dynamic SQL」（`docs.oracle.com/cd/F49540_01/DOC/server.815/a68023/sqlansi.htm`）、ANSI 動的 SQL のある最初のリリース：同じ Usage Notes で、それ以上はない。
- Oracle Database Error Messages 19、SQL-02150 から SQL-02159（`reference/oracle/database-error-messages-19.pdf`、154-7、154-8）：ANSI 動的 GET と SET の SQLLIB のエラー（SQL-02151 真数の項目のホスト変数、SQL-02153 DATA 以外の文字の項目、SQL-02154 MODE=ANSI で有効な TYPE のない DATA、SQL-02156 標識変数の型）。DATA の項目の TYPE がホスト変数と違う場合のエラーはない。
- 検索（Yahoo! JAPAN）：`"GET DESCRIPTOR" RAW "Pro*C" ANSI dynamic type conversion`、`"GET DESCRIPTOR" RAW host variable conversion Pro*COBOL`、`"ANSI dynamic SQL" "GET DESCRIPTOR" RAW VARCHAR2 conversion`、`site:docs.oracle.com "GET DESCRIPTOR" "external type of your host variable"`、`Pro*COBOL GET DESCRIPTOR RAW 型変換 ホスト変数`、`Pro*C GET DESCRIPTOR RAW 类型 转换 宿主变量`、`Pro*C "SET DESCRIPTOR" TYPE 23 RAW hex`、`site:docs.oracle.com Pro*C ANSI dynamic SQL RAW datatype conversion DATA item`、`SQLLIB ANSI dynamic descriptor RAW to CHAR hexadecimal GET DESCRIPTOR`、`Pro*COBOL GET DESCRIPTOR RAW 十六进制 转换`。
- 見つかったもの：Pro\*COBOL のガイド 10.1、12.1、12.2、19、21、26（保存済み）、Pro\*C 11.2、12.1、18、19 の ANSI 動的 SQL の章（英語と日本語）、Pro\*C 26 の方法 4（SQLDA、決着済み）、nus.edu.sg と unipi.it の 10.2 のガイドの写し（所有者のものではない）、SuperBOL SuperQL（第三者）、PostgreSQL ECPG、富士通、HiRDB（他の製品）。

**`USQ074`、DESCRIBE BIND VARIABLES FOR のパラメーターの SQLNAME**：

- DESCRIBE INPUT（Server Express 5.1 WrapPack 2、マスター索引、XDB の SQL リファレンス。docs.rocketsoftware.com の map `D~d8FlGOONuQUZ0v4cgZ6w`、topic `cmfwgow5Mf_cDNJ3W5~MMQ`）：「The XDB Server operating environment only provides syntax support for DESCRIBE INPUT at this time」、「The SQLNAME field is not used」。これは XDB の DB2 の文で、OpenESQL の DESCRIBE BIND VARIABLES ではない。
- SQL 記述子領域 (SQLDA)（BKDBDBDATAS012、Visual COBOL 7.0、amc `manuals/VC70/VS2019/`）：「SQLDA には、入力パラメーターや出力カラムの詳細情報が格納されます。詳細情報には、各入力パラメーターや出力パラメーターのカラム名、データ型、長さ…が含まれます」。COBSQL と OpenESQL に共通で、パラメーター・マーカーがどの名前を得るかは書いていない。
- DESCRIBE をもう一度：Enterprise Developer 2.3 Update 1 の HRDBRHESQL0C（amc `manuals/ED23U1/html/`）、日本語の Server Express の本 `dbembe.htm` の D.11 DESCRIBE（amc `manuals/SE/books/`）、docs.rocketsoftware.com の Server Express 5.1 WrapPack 2（`rhesql0c`）、Visual COBOL 7.0 から 12.0、Enterprise Developer 7.0 から 10.0 の DESCRIBE のページ（`"DESCRIBE BIND VARIABLES"` で 39 件）：「Few drivers fully implement the ODBC calls necessary for DESCRIBE BIND VARIABLES」。SQLNAME についてはない。
- ローカル：`reference/micro-focus/` の 44 の製品フォルダーすべて（Server Express 2.0 から Visual COBOL と Enterprise Developer 12.0）で、`BIND VARIABLES` は DESCRIBE のページ（`HRDBRHESQL0C`、`dbembe.htm`、`rhesql0c.htm`、`elf1742952514882`、`spg1743377746441`、`iux1743705297890`）にしかない。
- 検索（Yahoo! JAPAN）：`OpenESQL "DESCRIBE BIND VARIABLES" SQLNAME`、`"DESCRIBE BIND VARIABLES FOR" SQLDA SQLNAME COBOL ODBC`、`site:docs.rocketsoftware.com "BIND VARIABLES" DESCRIBE OpenESQL`、`site:amc.rocketsoftware.co.jp "BIND VARIABLES" DESCRIBE`、`OpenESQL DESCRIBE BIND VARIABLES SQLNAME 入力パラメータ 名前`、`OpenESQL DESCRIBE BIND VARIABLES 输入参数 SQLNAME 名称`、`Micro Focus OpenESQL SQLDescribeParam SQLDA parameter name`、`Micro Focus SQLDA SQLNAME input parameter DESCRIBE INPUT ODBC`、`OpenESQL SQLDA SQLNAME パラメーター マーカー DESCRIBE`、`site:amc.rocketsoftware.co.jp FAQ OpenESQL DESCRIBE SQLDA`。docs.rocketsoftware.com：`"DESCRIBE BIND VARIABLES" SQLNAME`、`SQLNAME input parameter DESCRIBE`、`parameter marker SQLDA name OpenESQL`、`SQLDescribeParam`（DETECTDATE=SERVER と U2、Cypress、ACUCOBOL のページだけ）。
- Wayback Machine：保存された記事「Problem running DB2 program using SQL DESCRIBE under Net Express」（community.microfocus.com、2011、スナップショット 2019-07-24）は DB2 の SQLDA の大きさの話で、OpenESQL ではない。

**`USQ077`、開いていないカーソルの FETCH**：

- Oracle のエラー・ヘルプ ORA-01001（`docs.oracle.com/en/error-help/db/ora-01001/`、26ai、21c、19c、2026-10-20 更新）：「cursor number is invalid or does not exist」、「When using precompilers, all cursors must be opened using the OOPEN call before being referenced in any of the following calls: SQL, DESCRIBE, NAME, DEFINE, BIND, EXEC, FETCH, or CLOSE」。OOPEN はバージョン 7 の OCI の呼び出しで、Pro\*COBOL の FETCH 文が何を返すかは言っていない。Oracle7 Server Messages 7.3（`docs.oracle.com/cd/A57673_01/DOC/server/doc/MSG73/ch2a.htm`）も同じ文で、AREASIZE が加わる。
- Oracle のエラー・ヘルプ ORA-01002（`…/error-help/db/ora-01002/`）：最後の行の後、FOR UPDATE のカーソルの COMMIT の後、再バインドの後、RESET_STATE でリクエスト境界をまたぐ場合。開いていないカーソルはない。
- Pro\*C/C++ 8.0.4、A58233、「Advanced Pro\*C/C++ Applications」（`docs.oracle.com/cd/A58617_01/server.804/a58233/adv.htm`）：「You cannot FETCH from a CLOSEd cursor variable. You cannot FETCH from a non-ALLOCATEd cursor variable」。エラーはなく、すでに引いている Pro\*C 19 と同じ。
- Pro\*C/C++ 12.1 日本語版のカーソル（GUID-E53CD1B7-9E49-44E0-89DA-9A567E7CD7A8）：CLOSE でアクティブ・セットは未定義になる。FETCH のエラーはない。
- 検索（Yahoo! JAPAN）：`Pro*COBOL FETCH cursor not open error SQLCODE`、`"fetch from a closed cursor" Pro*C error ORA-01001`、`Pro*C FETCH closed cursor ORA-01002 OR ORA-01001 MODE=ORACLE`、`Pro*COBOL "MODE=ANSI" FETCH "not open" cursor SQLSTATE 24000`、`site:docs.oracle.com Pro*C "FETCH" "cursor that is not open"`、`Pro*COBOL クローズしたカーソル FETCH エラー ORA-01001`、`Pro*C 未打开 游标 FETCH 错误 ORA-01001`、`Pro*C fetch before open cursor sqlca.sqlcode -1001`、`Oracle precompiler "invalid cursor" FETCH unopened cursor SQLLIB`、`Pro*COBOL FETCH 未OPEN カーソル SQLCODE -1001 OR -1002`、`site:asktom.oracle.com Pro*C fetch closed cursor error`。
- ほかに見つかったもの：Pro\*COBOL と Pro\*C のガイドと README（保存済みか同じ文）、21c の Precompilers のガイド、ORA-01001 と ORA-01002 についてのフォーラムの投稿（Stack Overflow、orafaq、dbasupport、Experts Exchange、Ask TOM。証拠にはしない）、日本語と中国語のブログ。

**T0539 の OpenESQL のカーソルの 5 つの拒否**：

- MARS（Visual COBOL Development Hub 9.0 `lqv1743705268322`、12.0。Enterprise Developer 12.0 `ffk1742952486837`）：「For SQL Server connections, a forward-only read-only non-hold cursor always uses a firehose cursor with no prefetching」。
- RO_CURSOR（Visual COBOL Development Hub 9.0 `twj1743705306845`、12.0 `oja1742952522447`）：「When using a SQL Server connection that supports MARS, MARS is automatically enabled and IC_FH is converted to FORWARD」。接続が MARS に対応するかは入力の記述にまだないため、`kind = "sqlserver"` の読み取り専用カーソルの点は変わらない。IC_FH_ISOLATION（`qhx1743705306622`、`nlm1742952522278`）はその接続の分離レベルだけを決める。
- SQL CLR ストアド プロシージャにおける読み取り専用のカーソルのパフォーマンスの最適化（GUID-5A821B08、Visual COBOL 8.0。Enterprise Developer 12.0 `oif1742952481849`）：SQL CLR のストアド プロシージャでは MARS が使えず、Enterprise Developer 2.1 Hot Fix 8 からそこでのスクロール不可の読み取り専用カーソルは FAST FORWARD。別の環境の話。
- OpenESQL での埋め込み SQL カーソルの動作とパフォーマンス（GUID-B7721F1B、Visual COBOL 4.0）と OpenESQL（GUID-D8BCDC19、Visual COBOL 7.0）：Visual COBOL 2.1 から、FOR READ ONLY も FOR UPDATE もないカーソルは読み取り専用でロックしない。BEHAVIOR=OPTIMIZED では SET SCROLLOPTION と SET CONCURRENCY はコンパイルに失敗する。「デフォルトでは、カーソルは順方向で読み取り専用です」。
- OpenESQL の本（BKDBDBESQL、Enterprise Developer 2.2 Update 2）と Server Express 4.0 SP2 の `dbesql.htm`：「Most data sources require specific combinations of SCROLLOPTION and CONCURRENCY」。ODBC カーソルライブラリには STATIC と OPTCCVAL が要る。CURSORCASE：「NOCURSORCASE means that cursor names are not case sensitive」。ODBC のカーソル名の大文字小文字も、ドライバーが組み合わせを変えたときに OpenESQL が何をするかもない。
- SQLSTATE Values（Enterprise Developer 8.0 の HRDBRHESQL16、11.0 から 13.0 の同じページ）：01S02「Option value changed」は OpenESQL の文が返しうる SQLSTATE の一つで、クラス 01 は SQLCODE 1 の警告。これは OPEN の警告にすでに使っている（[openesql.md](../using/input/openesql.md)）。SQLSetStmtAttr が属性を変えたときに OpenESQL がカーソルを開くかどうかは言っていない。
- Visual COBOL Development Hub 10.0 Patch Update 5 Readme（community.rocketsoftware.com の PDF の添付）：VARCHAR、GLOBAL、AT … FETCH の SQLCODE についての OpenESQL の修正。カーソル名、同時実行、DESCRIBE はない。
- AMC よくあるご質問【エンタープライズ製品】（`amc.rocketsoftware.co.jp/mfproducts/enterprise/faq/`）：OpenESQL の項目はない。
- 検索（Yahoo! JAPAN）：`OpenESQL LOCKCC cursor FORWARD concurrency ODBC driver changed`、`OpenESQL "UPD_CONCURRENCY" FORWARD cursor`、`OpenESQL NOCURSORCASE ODBC cursor name "WHERE CURRENT OF"`（結果なし）、`OpenESQL cursor name case SQLSetCursorName COBOL cursor name`、`OpenESQL SCROLL OPTIMISTIC "driver supports" cursor option which`、`OpenESQL MARS RO_CURSOR IC_FH FORWARD SQL Server`、`OpenESQL cursor attribute 01S02 "option value changed" OPEN`、`site:docs.rocketsoftware.com OpenESQL cursor concurrency LOCKCC OPTCC`、`OpenESQL カーソル 同時実行 LOCKCC ODBC ドライバ`、`OpenESQL 游标 并发 LOCKCC ODBC 驱动`、`site:amc.rocketsoftware.co.jp OpenESQL カーソル FORWARD MARS`、`site:community.rocketsoftware.com OpenESQL cursor concurrency`（結果なし）、`Micro Focus OpenESQL "IC_FH" cursor`、`OpenESQL SQLSTATE 01S02 cursor type changed Micro Focus`、`site:amc.rocketsoftware.co.jp FAQ OpenESQL カーソル`、`OpenESQL 位置指定 UPDATE カーソル名 大文字 小文字 CURSORCASE`、`Micro Focus OpenESQL 游标名 大小写 WHERE CURRENT OF`、`site:community.rocketsoftware.com OpenESQL DESCRIBE`、`site:community.rocketsoftware.com OpenESQL "WHERE CURRENT OF"`。docs.rocketsoftware.com：`cursor name ODBC CURSORCASE`、`SQLSetCursorName`、`WHERE CURRENT OF cursor name case`、`LOCKCC FORWARD`、`concurrency not supported driver cursor OpenESQL`、`"Option value changed" cursor`、`OPTIMISTIC cursor driver supports OpenESQL`、`IC_FH MARS`、`firehose cursor MARS read only`、`RO_CURSOR FORWARD MARS`、`RO_CURSOR`、`MARS directive default NOMARS`、`IC_FH independent firehose connection`。

その他の場所（2026-12-25）：

- amc.rocketsoftware.co.jp `support/manuals.asp`：37 のマニュアル（ED21 から ED110、VC23U2 から VC110、NE、NE40 から NE51、SE、SE22、SE40、SE40SP2、SE50、SE51）。すべて `reference/micro-focus/` にある。`manuals/SE40SP2/dbembe.htm` と `dbescl.htm` は 404。
- www.microfocus.com `documentation/reuze/60d/dbesql.htm`（REUZE Developer 6.0d、OpenESQL）：200。SCROLLOPTION と CONCURRENCY について Server Express の本と同じ文で、DESCRIBE BIND VARIABLES も ODBC のカーソル名もない。
- Wayback CDX：`community.microfocus.com/t5/Visual-COBOL-Knowledge-Base/*` は 85 の URL で、DESCRIBE のものは 1 つ（上記）。`community.microfocus.com/cobol/visualcobol/w/knowledge_base/*` は「Temporarily Offline」。`portal.microfocus.com/s/article/*` は 25,462 の URL で、名前が番号なので語では検索できない。

<a id="procobol-ansi14-close-on-commit-t0574"></a>

## Pro\*COBOL：CLOSE_ON_COMMIT を指定しない MODE=ANSI14 での COMMIT と ROLLBACK（T0574、2026-12-25）

MODE=ANSI14 で CLOSE_ON_COMMIT を指定しないとき、COMMIT や ROLLBACK が明示カーソルをすべて閉じるかを定めるページはない。結論と引用は [sql.md](sql.md#procobol-ansi14-close-on-commit-t0574) にある。新しく見つかったガイドは 1 つ、Developer's Guide to the Oracle Precompilers、Release 26 である。これは Pro\*COBOL ガイドの第 3 章の側に立ち、Table 14-1 には触れない。

ローカルの `reference/oracle/`（PDF は `pdftotext` でテキストにし、HTML は grep）：

- Pro\*COBOL ガイド 8.0.3（HTML）、8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26（`CLOSE_ON_COMMIT`、`ANSI14`、"all explicit cursors"、"remain open across"）：8.0 以降どの版にも両方の記述がある（第 3 章とマクロ・オプションの表）。
- 日本語版 26ai ガイド（`database-concepts.html`、`precompiler-options.html`、`embedded-SQL.html`）：英語版と同じ。
- リリース・ノート 12.1、12.2、18、19、21、23（英語）、12.1 から 20（日本語）、8.0.5、10.1、11.1 の README：CLOSE_ON_COMMIT にも ANSI14 にも触れない。
- Programmer's Guide to the Oracle Precompilers 1.8（1997）：ch04、ch06、ch07 で ANSI|ANSI14 はすべて閉じる。Table 6-4 には MODE=ANSI の列（"all explicit"）しかない。写しには脚注 1 が欠けている。
- Pro\*COBOL 1.8 supplement：ANSI14 での COMMIT には触れない。
- Pro\*C 9.2 のオプション（`pc_10opt.htm`）：Pro\*C には ANSI14 がない。

curl で取得（2026-12-25）し、`reference/oracle/precompilers-26-developers-guide/` に保存：

- `docs.oracle.com/en/database/oracle/oracle-database/{26,23,21,19}/zzpre/running-Oracle-precompilers.html`：200。26 と 23 は同一。26 には 6.7.6 CLOSE_ON_COMMIT、6.7.47 MODE、Table 6-4 があり、マクロ・オプションの表はない。
- `…/26/zzpre/defining-controlling-transactions.html`（7.4、7.5）と `…/26/zzpre/using-embedded-SQL.html`（4.4.4）：200。
- `…/26/zzpre/performance-tuning.html`、`embedded-SQL-commands-and-directives.html`、`changes-this-release.html`、`new-features.html`：200、ANSI14 にも CLOSE_ON_COMMIT にも触れない。
- `docs.oracle.com/database/122/LNPCB/precompiler-options.htm`：200。Table 14-1 は ANSI14 に CLOSE_ON_COMMIT=NO を与える。WebSearch の要約は YES としていたが、読み違いである。
- `www.amc.rocketsoftware.co.jp/manuals/VC60/VS2019/BKDBDBCURSS007.html`（COBSQL、カーソルのクローズ）：MODE については Oracle のガイドを参照させ、COMMIT が何を閉じるかは言わない。
- `forums.oracle.com/ords/apexds/post/pro-cobol-cursor-position-holding-2720`：WebFetch では ECONNRESET、ブラウザーでは 403。そもそもフォーラムは証拠にならない。

WebSearch：`"MODE=ANSI14" "CLOSE_ON_COMMIT"`（Micro Focus OpenESQL、SQL Server、Teradata で、Oracle のものはない）、`Pro*COBOL ANSI14 commit closes cursors CLOSE_ON_COMMIT default`（extended。手元にあるガイド）、`Pro*COBOL MODE=ANSI14 cursor remains open after COMMIT ORA-01002 fetch out of sequence`（手元にあるガイド、そのミラー、上のフォーラムのスレッド）。

ブラウザー（Playwright MCP、ヘッドレス Chromium、2026-12-25）：

- Google：最初の検索 `"ANSI14" "CLOSE_ON_COMMIT"` で `/sorry/`（HTTP 429）。回避していない。
- DuckDuckGo：`html.duckduckgo.com` でも `duckduckgo.com` でも画像認証。通過していない。
- Bing：`"ANSI14" "CLOSE_ON_COMMIT"`、`"Pro*COBOL" "ANSI14" commit cursors closed`、`MODE=ANSI14 CLOSE_ON_COMMIT site:docs.oracle.com` は無関係なページ（辞書、健康）を返した。zh-CN マーケットでは `Pro*COBOL ANSI14 COMMIT 游标 关闭 CLOSE_ON_COMMIT` の結果はなかった。
- Yahoo! JAPAN：使える。
  - `"ANSI14" "CLOSE_ON_COMMIT"`：手元にあるガイド（日本語版 26 のオプションと概念、comp.nus.edu.sg の 10.2、日本語版 9.2 の PDF J06298-01）と、日本語版プリコンパイラ・ガイド 12.1 と 18（`cd/E57425_01/121/ZZPRE`、`cd/E96517_01/zzpre`）。これが英語版 26 の手がかりになった。
  - `Pro*COBOL ANSI14 COMMIT カーソル クローズ`：手元にあるガイド、Pro\*C/C++ の「COMMIT文の使用」（MODE=ANSI だけ）、上の AMC の COBSQL のページ、ブログと Q&A サイト（証拠にならない）。
  - `ANSI14 游标 提交 Pro*COBOL`：手元にあるガイド（日本語版 9.0.1 の PDF）と無関係なページ。

除外：Google と DuckDuckGo の認証は回避していない。フォーラムやブログの投稿は所有者が公開したマニュアルではない。この動作は SQLLIB にあるので、Oracle Database Free での実測では答えられない。

<a id="iso-2022-jp-outside-cobsql-t0567"></a>

## ISO-2022-JP のファイル名と画面の ACCEPT（T0567、2026-12-25）

ISO-2022-JP のファイル名を UNIX にどう渡すか、画面の ACCEPT が ISO-2022-JP のエスケープシーケンスをどう扱うかを示す Micro Focus のページはありません。そこで両方を点として登録し、どのレベルでも拒否します：`UFI015`（バイト X'2F' を持つ漢字が残る名前。渥は ESC $ B 0/ ESC ( B）と `USC047`（ソースが ISO-2022-JP のときのフィールドの ACCEPT）。

- Micro Focus のページは状態を持つエンコーディングに触れません。Visual COBOL 11.0 の SOURCE-ENCODING（GUID-8D8BB85B）と RUNTIME-ENCODING（GUID-12D27CD2）が受け付けるのは ANSI、OEM、UTF8、UTF16 だけです。2 バイト文字の拡張（HRLHLHEDBC01、Enterprise Developer 2.3 Update 1 と 2）はシフト JIS と EUC だけを述べます。
- ファイル名のマッピング（Enterprise Developer 3.0、10.0、11.0 の BKFHFHNAMEU002）：要素、`dd_`、`$`、区切り文字について述べ、名前のエンコーディングや、区切り文字になる文字のバイトには触れません。
- Adis（Visual COBOL 11.0）：BKCICIADISS008 は、データ項目は画面上でバイト数と同じ数の文字を占めると述べ、「唯一の例外」は EUC などの DBCS エンコーディングで記憶域と表示のサイズが異なる文字ですが、どうなるかは示しません。BKCICIADISS043 は一部の機能が漢字フィールドで使えないことだけを述べます。エスケープシーケンスやその上のカーソルについては何もありません。
- `reference/micro-focus/` のローカルのマニュアル（131 セット）で `ISO-2022`、`ISO2022`、`JIS7`、シフトコード、エスケープシーケンスを検索：該当は UTF-8 定数の Unicode エスケープ、ODBC エスケープシーケンス、MFUnit の ANSI カラーのエスケープ、データ変換の付録、OpenESQL の本、EUC のシフトコード（HRLHLHEDBC01）だけです。
- ウェブ検索（2026-12-25、Playwright ブラウザー、ヘッドレス Chromium）：どちらの点を決めるページもありません。
  - 検索エンジン：Google は 429 と "sorry" のキャプチャページ、DuckDuckGo はアヒルの画像を選ぶ確認を返しました（どちらも回避していません）。Bing はどのクエリにも（`setlang=en-US&cc=US` でも）無関係なページ（Wikipedia の "Micro"、Microsoft、Facebook グループ）だけを返しました。Yahoo! JAPAN は普通に答え、検索はこれで行いました。
  - クエリ（Yahoo! JAPAN）：`"Micro Focus" COBOL "ISO-2022-JP"`, `Micro Focus COBOL JIS7 file name`, `Micro Focus COBOL "ISO-2022-JP" filename mapping`, `Micro Focus COBOL kanji file name 0x2F slash UNIX`（該当なし）, `Micro Focus Adis ISO-2022-JP escape sequence cursor`, `Micro Focus COBOL screen section ACCEPT JIS escape sequence`, `Micro Focus COBOL "JIS" "escape sequence" terminal`, `Micro Focus COBOL Japanese file name UNIX ASSIGN kanji`, `Micro Focus COBOL 漢字 ファイル名 JISコード`, `Micro Focus COBOL ISO-2022-JP エスケープシーケンス`, `Micro Focus COBOL JISコード 画面 ACCEPT カーソル`, `Server Express 漢字 ファイル名 UNIX "0x2F"`, `COBOL ファイル名 漢字 2バイト目 0x2F スラッシュ`（該当なし）, `Adis 漢字 カーソル 位置 Micro Focus`, `Adis ACCEPT 漢字 フィールド JIS`, `Micro Focus COBOL kterm "-km jis"`, `Micro Focus COBOL COBTERMOPTS jis`, `Micro Focus COBOL 漢字 ファイル名 UNIX ASSIGN`, `Micro Focus COBOL ASSIGN 日本語ファイル名`, `Server Express 日本語 ファイル名 open エラー 35`, `Micro Focus COBOL ISO-2022-JP 文件名`, `Micro Focus COBOL JIS 转义序列 屏幕 光标`（該当なし）, `COBOL 日文 文件名 JIS 0x2F 斜杠 UNIX`（該当なし）, `Micro Focus COBOL 日文 文件名 ASSIGN`, `Micro Focus COBOL 双字节 光标 ACCEPT 屏幕`, `Micro Focus Visual COBOL ISO-2022-JP サポート 文字コード`。`site:` 付き：`docs.rocketsoftware.com ISO-2022-JP`, `docs.rocketsoftware.com JIS7`, `docs.rocketsoftware.com "escape sequence" kanji Adis`, `amc.rocketsoftware.co.jp ISO-2022-JP`, `amc.rocketsoftware.co.jp JISコード`, `amc.rocketsoftware.co.jp 漢字 ファイル名`, `amc.rocketsoftware.co.jp エスケープシーケンス 画面`, `amc.rocketsoftware.co.jp FAQ 漢字 ファイル名`, `amc.rocketsoftware.co.jp FAQ ACCEPT 漢字 カーソル`, `community.rocketsoftware.com ISO-2022-JP`（該当なし）, `community.rocketsoftware.com Japanese file name COBOL`, `community.rocketsoftware.com kanji ACCEPT cursor`（該当なし）, `community.microfocus.com kanji file name`（該当なし）, `web.archive.org supportline.microfocus.com ISO-2022-JP`（該当なし）.。同じ英語、日本語、中国語のクエリは Bing では上の無関係なページだけでした。
  - docs.rocketsoftware.com の検索（ブラウザーからその `api/khub/clustered-search`）：`"ISO-2022-JP"` と `"iso-2022"` は 28 件で、すべて Rocket Data Virtualization、Uniface、Orbix、Artix、zEnterpriseWeb のもので、COBOL 製品はありません。`JIS7` は 1 件（Rocket Data Virtualization の JDBC プロパティ）、`"shift code" Adis cursor` は TMON のメッセージ 2 件、`"escape sequence" file name kanji` は UniData、AccuTerm、Exceed だけです。日本語（ja-JP）：`JIS7` は Shift-JIS 文字エンコード（GUID-5DA8A03E、Visual COBOL 8.0 for Eclipse、シフト JIS だけ）と SHIFT-JIS の有効化、`エスケープシーケンス 漢字 ACCEPT`、`ファイル名 漢字 区切り`、`JISコード`、`シフトコード カーソル`、`Adis 2バイト文字 カーソル` はコンパイラのメッセージ、.NET のコードページ（GUID-07B287F8）、シフト キー（BKCICIADISS027）、2 バイト文字集合のサポート（HRLHLHDBCS01）で、JIS のエスケープ、ファイル名の中の漢字のバイト、カーソルに触れるものはありません。
  - 開いたページ：Visual COBOL 7.0 for Linux and UNIX の Readme（amc `support/fixpacks/mfvisualcobol-dised-70-install-readme.html`、`-r7-` も）：kterm での日本語の DISPLAY/ACCEPT、「デフォルトでは SJIS モードが使用されます」、COBTERMOPTS の例は `-km euc` と `-km sjis` だけ。Net Express UNIX オプション ユーザー ガイド（amc `manuals/NE/books/UNIX_Option_User_Guide.pdf`）：シフト JIS と EUC だけ。パブリッシュの際、ファイル名とパス名はシフト JIS から EUC に変換されます。ホワイトペーパー 059、074、086（amc `pdf/products/COBOL/whitepaper/visualcobol/`）：Unicode、UTF-8、シフト JIS のロケールで、JIS はありません。Visual COBOL アプリケーション互換性ガイド（`VC_compatibility_nxsx_vc8.0.pdf`）、Enterprise Developer 2.2 の BKFHFHNAME、9.0 の GUID-B9DF8B87、Server Express 5.0 の `cyterm.htm`、IDXNAMETYPE（HRFLRHEXFH16）：ISO-2022-JP、JIS のエスケープ、名前の中の漢字のバイトはありません。
  - amc.rocketsoftware.co.jp の `support/manuals.asp` とその `mf-toc.html` のセット：37 セットすべてが `reference/micro-focus/` にあり、上のローカル検索で調べ済みです。
- Windows は関係ありません：そこではファイルシステムは名前の文字の UTF-8 を受け取り（cobaltite-runtime の `os_name`）、ASCII を超えるバイトは区切り文字でなく、ESC も含みません。

## Oracle のテスト用データベース：負荷の下で拒否される CONNECT とその後の ORA-01012（T0582、2026-12-25）

マージのテストで cli の Oracle スイートに時々出た SQLCODE -1012 は、リスナーが TNS-12516 で拒否した CONNECT によるものでした。インスタンスの PROCESSES がすべて使われていたためです。`tools/oracle-db.sh` は PROCESSES を 200 から 400 に上げ、`tools/oracle-test.sh` は最後にその実行の間のリスナーの拒否を示します。

EC2 ビルド マシンでの実測（`tools/oracle-db.sh` のコンテナ、Oracle AI Database 26ai Free 23.26.4、読み取りのみ）：

- `cobaltite-oracle-merge` の `listener.log`：TNS-12516 の拒否が 122 回、`DEDICATED handler blocked by listener: load = 199` とともに、UTC 12:25 から 12:32 と 13:43 から 13:50。バッチ 271b と 272 の失敗したマージの実行です。タスクのコンテナには UTC 10:35 に 13 回。
- `V$PARAMETER`：`processes` 200、`sessions` 322、`cpu_count` 2。起動直後の `V$RESOURCE_LIMIT`：テストのセッションなしで 91 プロセスが使用中。
- CONNECT を拒否されたプログラムは接続なしで続き、次の文は ORA-01012 で失敗します。Pro\*COBOL と同じです。マージのテストではマシンの負荷が高く、テストのプロセスが長く生き、同時に接続する数が増えます。

根拠：

- Oracle AI Database Reference 23、PROCESSES（GUID-B757AF80）：ユーザー プロセスの最大数。インスタンスの実行中は変更できず、バックグラウンド プロセスの分も見込む必要があります。
- Oracle Net Services 管理者ガイド 26（日本語）、16.3.10 ORA-12516（GUID-9CDAFB4E）と ORA-12516 のエラー ヘルプ：リスナーが接続を拒否した。サービス ハンドラがブロック状態で新しい接続を受け入れていない可能性があります。
- Security Guide 26、組込みのパスワード保護（GUID-F589A896）：失敗したログインは遅延され、管理ユーザー以外では遅延の間排他ロックがかかります。対策は FAILED_LOGIN_ATTEMPTS が UNLIMITED のプロファイルです。コンテナの DEFAULT プロファイルは FAILED_LOGIN_ATTEMPTS が UNLIMITED（実測）なので、`host_length_with_the_database` がわざと誤ったパスワードを使うことは原因から外れます。

検索（Playwright、ヘッドレス Chromium、2026-12-25）：

- Google：最初の検索で HTTP 429（`/sorry/`）。DuckDuckGo：画像の確認。Bing：無関係なページ（旅行）。
- Yahoo! JAPAN：`oracle "failed login" delay "SEC_MAX_FAILED_LOGIN_ATTEMPTS"` で上の Security Guide のページ、`TNS-12516 "handler blocked" PROCESSES 上限` と `ORA-12516 监听 processes 参数 连接被拒` で上の Net Services のページとブログや Q&A サイト（これらも PROCESSES を挙げますが、それ自体は根拠ではありません）。
- curl で取得：Security Guide 19 と 26 の `configuring-password-protection.html`、Net Services Reference 23 の `parameters-for-the-sqlnet.ora.html` と `oracle-net-listener-parameters-in-listener-ora.html`（ハンドラのブロックには触れない）、Database Reference 23 の `PROCESSES.html`、`docs.oracle.com/en/error-help/db/ora-12516/`。

<a id="mf-dialect-rm-bs2000-t0592"></a>

## Micro Focus：DIALECT"RM" と DIALECT"BS2000"（T0592、2026-12-26）

両方言の一覧と、変わる動作の大部分が見つかりました。ほとんどはローカルのマニュアルにありました。未解決なのは BS2000 アドオンだけです。RM の IBMCOMP サブセットは RM/COBOL の記憶形式として実装済みで、CALL のフラグは呼び出し規則 1024 で実装済みです。RM/COBOL ファイルの形式は[下の記録](#rm-cobol-file-formats)にあります。結論は [micro-focus.md](micro-focus.md#mf-dialect-rm-bs2000) にあります。

ローカル（`reference/`、2026-12-26）：

- HRCDRHCDIR2P、Enterprise Developer と Visual COBOL 2.1 から 11.0 の日本語版にある 37 部：RM と ACU へのリンクは 2.3 Update 1 から。2.1 から 2.3 は ANS85、BS2000、BS2000-OFFLOAD、COBOL370、DOSVS、ENTCOBOL、ISO2002、MF、MVS、OS390、OSVS、VSC21 から VSC24 を挙げる。
- 21 版の GUID-FFB75D4D（RM）と、全版の HRCDRHCDIRB1、B2（BS2000）を項目ごとに比較。
- HRLHLHDRMF01（RM の構文）と HRLHLHDSNI01（BS2000 の構文）とその下のページ。Server Express 4.0 SP1 と SP2、Net Express 5.0 と 5.1 WP1、Mainframe Express 3.0 の `lhdsni01`。
- Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2、5.0（日本語）の cyadir、REUZE Developer 6.0d の rhcdir2p、rhcdirb1、rhcdirb2。
- RM/COBOL 12 の Language Reference と User's Guide（`reference/rm-cobol/`）：BINARY-ALLOCATION（User's Guide 315 ページ）、COMP の形式（付録 C、462 ページ）、SYNCHRONIZED（Language Reference 139 ページ）。
- ローカルになかったもの：呼び出し規則のビットのページ。日本語のミラーでは HHMXCHMIXL19 にだけあり、ここになかったので取得した。

ミラーとサイト、curl で取得（2026-12-26）：

- `docs-be.rocketsoftware.com/api/bundle/enterprisedevelopereclwin_ug_120/page/<page>`：トピック ID はローカルの Enterprise Developer 12.0 の `toc.json` から。複数回現れる指令のページは接尾辞なしでは 404（`{"error_code":404}`）で、`_1` か `_2` が要る。27 ページを保存。
- `www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>.html`：7 ページを保存。`manuals/ED23U1/Eclipse/GUID-DE0AF376…` は 404。`VC23U2`、`VC30`、`VC40` は 200 で本文が空。
- `www.microfocus.com/documentation/visual-cobol/{VC23,VC30,VC40}/EclWin/GUID-DE0AF376…`：301（Rocket へ移転）。
- `bs2manuals.ts.fujitsu.com`：COBOL85 V2.3 のページに Reference Manual（1998-05）、User Guide（2014-07）、V2.3A Release Notes（2012-06）。前の二つを保存（`download/manual/1135`、`1136`）。

ブラウザー（Playwright MCP、ヘッドレス Chromium、2026-12-26）：

- Google：最初の検索 `"DIALECT" "BS2000" site:docs.rocketsoftware.com` で `/sorry/`（HTTP 429）。回避していない。
- DuckDuckGo：`html.duckduckgo.com` と `lite.duckduckgo.com` で画像の確認。通していない。`duckduckgo.com` は `"DIALECT" "BS2000" COBOL Micro Focus` に空の結果ページ。
- Bing：`"DIALECT" "BS2000" site:docs.rocketsoftware.com`（cn 市場）は結果なし。`"DIALECT" "BS2000" Micro Focus COBOL`（`setmkt=en-US`）と `DIALECT RM IBMCOMP "word-storage mode" RM/COBOL`（`cc=US`）は無関係なページ（旅行のページと無関係な会社）。
- Yahoo! JAPAN：使える。
  - `DIALECT BS2000 COBOL 方言`：HRCDRHCDIR05（VC40、ED21）、SE50 の cyadir、HRCDRHCDIR0W（VC60、ED22）、ED23U1 の索引。上記以外のページはない。
  - `"COBOL85" BS2000 "Reference Manual"`：Fujitsu の BS2000 文書の COBOL85 V2.3 のページ（保存）、個人サイトにある Fujitsu のマニュアルの写し（使わない）、COBOL2000 のデータシート。
  - `"word-storage mode" IBMCOMP RM/COBOL`：docs.rocketsoftware.com の Visual COBOL 9.0 の RM DIALECT setting と「Compiling RM/COBOL Programs Without DIALECT"RM"」（上と同じ文）、REUZE 6.0d の rhcdir0w、COBOL-IT の互換性のトピック。フラグを挙げるページはない。
  - `"BS2000-OFFLOAD"`：ED 2.2 Update 2 のデッド・コード分析の制限事項（GUID-6B17F40E、BS2000 と BS2000-OFFLOAD を Siemens BS2000 COBOL として挙げる）、REUZE 6.0d の rhcdircd、Visual COBOL 6.0 の Readme（修正 #26440、TRUNC、BS2000-OFFLOAD、INFORETURN の記載の訂正）。
  - `Micro Focus COBOL 编译指令 DIALECT RM 方言`（中国語）：SE50 の cyadir、VC50 の GUID-B364669E、REUZE 6.0d の mcdire（RM も BS2000 もない）、無関係なページ。
- WebSearch：`"DIALECT\"RM\"" IBMCOMP "subset of flags" word-storage mode RM/COBOL` は Visual COBOL 3.0 から 8.0 の同じページ（GUID-FFB75D4D、GUID-DE0AF376、BKCGCGRMSCS002、HRCDRHCDIR3M、HRCDRHCDIR5R）を見つけ、フラグを挙げるページはなかった。

除外したもの：Google と DuckDuckGo の確認は回避していない。個人サイトにあるマニュアルの写し、フォーラムやブログの投稿は所有者が公開したマニュアルではない。Micro Focus と Fujitsu のコンパイラーは使っていない。

<a id="mf-comp-unpacked-assign-printer-t0597"></a>

## Micro Focus：COMP"UNPACKED" のバイトと ASSIGN-PRINTER""（T0597、2026-12-26）

`COMP"UNPACKED"` のバイトと `ASSIGN-PRINTER` の空の値は Micro Focus のページから決まりました。結論は [micro-focus.md](micro-focus.md#mf-comp-unpacked-assign-printer) にあります。以下は検索の範囲です。

- ローカルのマニュアル（`reference/micro-focus/` の全セット）：`unpacked` と アンパック。`ASSIGN-PRINTER` とフォルダーごとの構文図の形。`COMPUTATIONAL-VERSION`（どの Micro Focus のセットにもない）。ファイル処理の本の `assign to printer`（Server Express 4.0 SP2 の `fhorgs.htm`：プリンター ファイルのみ）。
- 答えのあったページ：BKCGCGRMDF（Visual COBOL 11.0 日本語、T0592 で格納済み）、ldo1742952238637、zwz1742952253654、sjz1742952238557（Enterprise Developer 12.0、T0592 で格納済み）、2.3 から 11.0 の HRLHLHDRMF01、Server Express 4.0 SP2 の `cgrmdf.htm`、COBOL for UNIX（HP MPE/iX 5.0）の `compatibility-guide-32.htm` と `-102.htm`、各版の HRCDRHCDIR1E と cyadir、HRCDRHCDIR58。
- amc.rocketsoftware.co.jp、`manuals/<set>/BKCGCGRMDF.html`（curl、2026-12-26）：ED21/html は 404。ED22、ED22U2、ED23、ED23U1（`html/`）、ED23U2、VC23U2、ED30、VC30、VC40（`Eclipse/`）は 200 で、文は同じ。ED22、ED23、ED23U1、ED30 を格納。`manuals/{ED23,ED23U1}/html/HRCDRHCDIR1Z.html`：どちらもパラメーターのない COMP。
- RM/COBOL User's Guide 12（`reference/rm-cobol/`、pdftotext）：付録 C の 461 ページと 462 ページ、第 10 章 317 ページと 318 ページ（COMPUTATIONAL-TYPE。COMPUTATIONAL-VERSION は 318 ページ）。
- WebSearch（2026-12-26）：`"COMP\"UNPACKED\"" Micro Focus RM/COBOL directive` と `Visual COBOL RM/COBOL compatibility "unpacked" COMP data format sign byte DIALECT"RM"`：microfocus.com と docs.rocketsoftware.com の上記のページ、`sx20books/cgrmdf.htm`、HP MPE/iX の再版（`BB243390051.15068/37.htm`）、ACUCOBOL（別製品）の supportline の技術情報。新しいものはなし。
- ブラウザー（Playwright MCP、ヘッドレス Chromium、2026-12-26）：
  - Yahoo! JAPAN：`"COMP" "UNPACKED" "DIALECT" RM COBOL`（docs.rocketsoftware.com の Visual COBOL 9.0 の RM DIALECT setting と DIALECT"RM" なしのページ、RM/COBOL 8.0 Language Reference、GnuCOBOL のガイド）。`COMP"UNPACKED" RM/COBOL 符号 バイト Visual COBOL`（同じページと無関係な結果）。`RM/COBOL COMP 非压缩 十进制 符号字节 Micro Focus`（結果なし）。`"ASSIGN-PRINTER" 指令 COBOL`（VC 9.0 の HRCDRHCDIR1E、VC 6.0 と ED 2.2 の HRCDRHCDIR0W、SE 5.0 の cyadir、Reuze 6.0d の rhcdir0w、docs.rocketsoftware.com の ASSIGN-PRINTER のページ：すべて `reference/` にある）。
  - Bing（`setlang=en`）：`"COMP\"UNPACKED\"" OR "COMP UNPACKED" RM/COBOL site:docs.rocketsoftware.com` は結果なし。`Micro Focus RM/COBOL COMP unpacked decimal sign byte 0C 0D DIALECT RM` は無関係なページ（Wikipedia「Micro」、Microsoft）。
  - DuckDuckGo（`html.duckduckgo.com`、`"ASSIGN-PRINTER" "DIALECT" RM empty filename`）：画像の確認が出て、通過せず。
  - Google（`"COMP\"UNPACKED\"" RM/COBOL`）：`/sorry/`（HTTP 429）、回避せず。
- どこにもなかったこと：`COMP"UNPACKED"` の項目で 0Ch、0Dh 以外の符号バイトや 09h を超える数字のバイトを Micro Focus がどう扱うか。`ASSIGN-PRINTER()` が SELECT から取る名前の大文字小文字。（`dd_` マッピングが適用されることは、後で見つかりました：[T0604](#mf-assign-printer-empty-t0604)。）
- そのような項目の `DISPLAY` と `NUMERIC`（T0603、2026-12-26）：
  - ローカルのマニュアル：Visual COBOL と Enterprise Developer（HRLHLHPDF80D）、Net Express 3.0、3.1、5.0、Server Express 1.0、2.0、4.0 SP2、5.0、Object COBOL 4.1、4.1.20 の DISPLAY 文。どれも同じ規則で、"separate sign" とだけあり位置はない（一覧は `crates/cobaltite-rules/rules/MF-run.toml`）。字類条件（HRLHLHPDF60H）。RM/COBOL 12 Language Reference の 219、301、306 ページと User's Guide の 318、462 ページ。
  - Yahoo! JAPAN、`Micro Focus COBOL DISPLAY statement COMP signed "separate sign" leading trailing`：supportline の RM/COBOL 8.0 Language Reference（応答なし。代わりに手元の RM/COBOL のマニュアルを読んだ）、Reuze 6.0d の記憶域のページ `lhclan`（開いた。記憶域のことだけ）、Visual COBOL 11.0 のリリースノート（`reference/micro-focus/visual-cobol-11.0-en/` の 3 つの PDF を読んだ。`UNPACKED` も符号付き `COMP` 項目の `DISPLAY` も出てこない。最も近いのは `DISPSIGN` の新しいパラメーター "leading or trailing separate sign, depending on the data definition" で、Visual COBOL の 9 ページと Enterprise Developer の 10 ページにあるが、メインフレーム方言専用である（後者の 25 ページと HRCDRHCDIRA0））、IBM と第三者のページ。`Visual COBOL DISPLAY 文 COMP 符号付き 分離記号 表示 符号 位置`：Visual COBOL 9.0 の HRLHLHPDF80D（`reference/` にある）と他社のページ。他社と第三者の結果は Micro Focus の証拠にならないので開いていない。
  - Bing：英語（`Micro Focus COBOL DISPLAY signed COMP item separate sign leading or trailing`）は結果の項目に文字がなかった。中国語（`Micro Focus COBOL DISPLAY COMP 有符号 显示 符号 位置`）は無関係なページだけ（Wikipedia「Micro」、Microsoft）。
  - DuckDuckGo：画像の確認が出て、通過せず。Google：`/sorry/`（HTTP 429）、回避せず。
  - 見つからなかったこと：分離した符号の位置と、正の符号に何を表示するか（UDT049）。

<a id="mf-assign-printer-empty-t0604"></a>

## Micro Focus：ASSIGN-PRINTER() のときのファイル名（T0604、2026-12-26）

ファイル名マッピングは、`ASSIGN-PRINTER()` が SELECT から取る名前にも適用されます。文字の大文字小文字、`ASSIGN"EXTERNAL"` のときの名前の中のハイフンの働き、特殊な `PRINT-EXT` の結果は、どのページにも書かれていません。これらは点 `UFI016` から `UFI018` です。結論は [micro-focus.md](micro-focus.md#mf-comp-unpacked-assign-printer) にあります。

- ローカルのマニュアル（`reference/micro-focus/` の全セット）で `ASSIGN-PRINTER`、`PRINT-EXT`、`TO PRINTER` を検索：
  - Enterprise Developer 2.1 から 11.0 の HRCDRHCDIR1E と HRCDRHCDIR58、12.0 の sej1742953123279、Object COBOL 4.1 と Server Express 1.0 から 5.1 の cyadir、1994 年の COBOL System Reference（`cobol-for-unix-hp-mpeix-5.0/system-reference-2-32.htm` と `-40.htm`）：どれも同じ文です。大文字小文字の説明も、拡張子の例もありません。
  - Visual COBOL 8.0 と Enterprise Developer 11.0 の BKCGCGRMCIS002F004：このようなファイルの `dd_` 変数。
  - COBOL 3.2 の変更点（`cobol-3.2-sun/changes.1.html`）：`ASSIGN TO PRINTER` の `dd_` マッピング。
  - Object COBOL 4.1 と Server Express 2.0 の prdevc、Server Express 2.0 と Net Express 3.1 の fhorgs、Visual COBOL 8.0 の BKFHFHORGSS006 と HHFLCHFILE0F：ファイルの種類。
  - HRLHLHPDF209（ASSIGN 句）：最後のハイフンの後の部分。句の中の名前についてだけです。
  - UNIX での既定（T0638）。すべてのマニュアルで `LPT1` と `COBPRINTER` を検索：
    - ファイル `LPT1`：`cobol-3.2.20-dgux/cbl_main.html`、1994 年の System Reference（`system-reference-1-51.htm`、`-2-32.htm`）、Object COBOL 4.1 の cyadir、fhname、prdevc、Server Express 2.0 と 4.0 SP2 の prdevc、Server Express 4.0 SP2 の cgrmci、Visual COBOL 8.0 と Enterprise Developer 11.0 の BKCGCGRMCIS002F004。ほかの版（12.0 を含む）のマニュアルにはここにこのようなページがなく、これに反する記述もありません。それらの版の `LPT1` は推定です。
    - "First parallel printer" としての `LPT1`：Server Express 1.0 から 5.1 の fhname、Enterprise Developer 2.1 から 2.3 Update 1 の `BKFHFHNAME`、11.0 の BKFHFHNAMES011 の装置名。プラットフォームは書かれていません。prdevc と BKCGCGRMCIS002F004 は UNIX についてのもので、UNIX ではこちらを優先します。
    - `COBPRINTER`：`DISPLAY UPON PRINTER` のプロセスだけ（Object COBOL 4.1 と Server Express 2.0 の prdevc、Server Express 4.0 SP2 の cyaenv、Visual COBOL 2.3 Update 2 の GUID-F0C24B4E、`system-reference-2-80.htm`）。
- ブラウザー（Playwright MCP、2026-12-26）：
  - Yahoo! JAPAN：`"ASSIGN-PRINTER" COBOL 指令 プリンタ ファイル名 大文字`、`"PRINT-EXT" "ASSIGN-PRINTER" COBOL extension file name`、`"PRINT-EXT" COBOL 指令 拡張子 ピリオド プリンタ`：Visual COBOL 9.0 の HRCDRHCDIR1E、Server Express 5.0 の cyadir、Reuze 6.0d の rhcdir0w、2.3 Update 1 の索引ページ、docs.rocketsoftware.com の Enterprise Developer 9.0 の 2 ページ。`"ASSIGN-PRINTER" COBOL 指令 打印 文件名 大小写 扩展名`（中国語）：無関係な Redbook だけ。
  - docs.rocketsoftware.com で開いたページ：Enterprise Developer 9.0 の ASSIGN-PRINTER（vfh1743705993427）と Run-time Behavior - General（ydg1743705977215）。ローカルのページと同じ文だけです。
  - Bing：`"ASSIGN-PRINTER" "PRINT-EXT" COBOL directive` と `"ASSIGN-PRINTER" COBOL 编译指令 打印机 文件名 大小写`（前者は結果の項目に文字がない）、`Micro Focus COBOL PRINT-EXT directive extension ASSIGN-PRINTER file name`：無関係なページだけ。
  - Google：`/sorry/`（HTTP 429）、回避せず。DuckDuckGo：画像の確認が出て、通過せず。

<a id="mf-pipes-t0640"></a>

## Micro Focus：名前がプロセスを起動するファイルと PRINTER-1（T0640、2026-12-26）

パイプの名前の付け方と開き方、終了したプロセスへの書き込みの状態 9/042 はページに書かれています。ほかのモードでの `OPEN` の状態（`UFI019`）、失敗したコマンドの `CLOSE` の結果（`UFI020`）、マーカー `X"1A"` の UNIX での働き（`UFI021`）、双方向パイプでの `REWRITE`（`UFI022`）、`ASSIGN-PRINTER()` が `PRINTER-1` のファイルに名前を与えるか（`UFI023`）を書いたページはありません。

- ローカルのマニュアル（`reference/micro-focus/` の全セット）で `Setting Up Pipes`、`パイプ`、`broken pipe`、`popen`、`PRINTER-1` を検索：
  - Visual COBOL 2.3 Update 2 の BKFHFHNAMES012：名前は別のプロセスを起動でき、LINE SEQUENTIAL と RECORD SEQUENTIAL のファイルに使えます。
  - Net Express 3.0、3.1、4.0、5.0 と Server Express 1.0、2.0、2.2、4.0 SP2、5.0、5.1 の fhname、Enterprise Developer 2.1 から 2.3 Update 1 の BKFHFHNAME：3 種類のパイプ。双方向の例は、Server Express 1.0 と 2.0 ではマーカーのない `"| sort"`、2.2 では `"| cat"`、その後は `x"1a"` を使う sort です。
  - Net Express 3.0、Server Express 1.0 と 2.0 の fhname の 3.4.1.3 は sort の動作と矛盾します。1 回の `WRITE` の後、プログラムは "then reads one record from the standard output of the sort process" とあり、マーカーも `CLOSE` もありませんが、sort は入力が終わるまで何も書きません。`READ` が入力を終わらせると書いたページはありません。2.2 の `| cat` はどちらの読み方でも動きます。そのため `READ` は待ち、警告を出します。
  - Object COBOL 4.1 の fhname の 2.3.6 と 2.3.6.1、COBOL 3.2（System Reference 第 1 巻 p. 51、B2433-90044）：変数でだけ設定できます。複数パス、可変長のレコード、複数のレコード、RECORDING MODE とは使えません。要素が 1 つで `$` のない名前に使います。`OPEN EXTEND` は `OPEN OUTPUT` と同じです。popen() を使います。I-O で開いたファイルへの書き込みは、`|` でマップされていなければエラーですが、どのエラーかは書かれていません。
  - 実行時エラー 042、"Attempt to write on broken pipe"：Object COBOL 4.1、Server Express 1.0 と 2.0 の fhscod、Server Express 2.0 と 4.0 SP2 のエラーメッセージ。
  - Visual COBOL 8.0 と Enterprise Developer 11.0 の BKCGCGRMCIS002F004、Server Express 4.0 SP2 の cgrmci：`dd_LPT1=">lp"`。
  - `PRINTER-1`：Object COBOL 4.1（16.2.1）と Server Express 2.0、4.0 SP2（15.2.3）の prdevc ではファイル `LPT2`。HRLHLHPDF209 では 2 台目のプリンターで、それ以上はありません。HRCDRHCDIR1E、sej1742953123279、cyadir は `ASSIGN TO PRINTER` についてだけ述べています。
- amc.rocketsoftware.co.jp から取得して `reference/` に保存：Visual COBOL 2.3 Update 2 と Enterprise Developer 11.0 の BKFHFHNAMES013（`>`）、BKFHFHNAMES014（`<`）、BKFHFHNAMES015（`|`）、HRERRHRERR18（042：書き込みのエラー状態を捕らえ、ファイルを開き直す）。Visual COBOL 2.3 Update 2 の HHFLCHNAME07、HHFLCHNAME08、HHFLCHNAME09（例）。
- ブラウザー（Playwright MCP、2026-12-26）：
  - Yahoo! JAPAN：`Micro Focus COBOL パイプの設定 ファイル名 CLOSE ファイル状態 終了コード`、`"setting up pipes" filename mapping pipe CLOSE`、`"PRINTER-1" LPT2 dd_ UNIX pipe lp`、中国語の検索 1 つ：amc の索引ページ、COBOL Server 2.3 の readme、販売代理店の Q&A、IBM と opensource COBOL のページ、CSDN。パイプについて述べたものはありません。
  - Bing：英語 2 つと中国語 1 つの検索は、関係のないページだけ。
  - Google：`/sorry/`（HTTP 429）、回避せず。DuckDuckGo：画像の確認が出て、通過せず。
  - docs.rocketsoftware.com：Enterprise Developer 8.0 の BKFHFHNAMES015 は 404。

<a id="mf-assign-qualified-external"></a>

## Micro Focus：ASSIGN"EXTERNAL" のときの ASSIGN 句の修飾された名前

`ASSIGN"EXTERNAL"` のとき `ASSIGN TO PRINTER N OF G` がどのファイルを指すかは、どのページにも書かれていません。点 `UFI026` です。

- 手元のマニュアル（`reference/micro-focus/` のすべての版）で、`external-file-reference`、`外部ファイル参照`、および `OF` か `IN` の付いた `ASSIGN` を検索：
  - Enterprise Developer 10.0 と 11.0（日本語）の HRCDRHCDIR1D：`EXTERNAL` のとき、句には外部ファイル参照があります。
  - Enterprise Developer 11.0（日本語）の BKFHFHNAMES006：外部ファイル参照は COBOL の語で、最後のハイフンの後だけが有効です。
  - Enterprise Developer 2.1 から 11.0 の HRLHLHPDF209 と、COBOL for UNIX 5.0 の言語リファレンス（`language-reference-29.htm`）："All data-names can be qualified"。外部ファイル参照については何も書かれていません。
  - `OF` か `IN` の付いた `ASSIGN` 句の例はありません。
- ブラウザー（Playwright MCP、2026-12-26）：
  - Yahoo! JAPAN で英語、日本語、中国語、および `site:docs.rocketsoftware.com` を付けて検索：Reuze 6.0d の lhpdf209、Visual COBOL 4.0 の BKFHFHNAMES006、Server Express の fhname、cyadir、emsynt、9.0 の ASSIGN のページ。結果には既知の文しかありません。
  - Bing：無関係なページだけ。Google：`/sorry/`（HTTP 429）、回避していません。DuckDuckGo：画像の確認、通過していません。

<a id="mf-assign-console-with-name"></a>

## Micro Focus：ファイル名の前の KEYBOARD と DISPLAY

名前の付いた `ASSIGN TO KEYBOARD` または `DISPLAY` のファイルの編成について、Object COBOL 4.1 と Server Express 2.0 から 5.1 のページは食い違っています。点 `UFI029` です。ほかの版では語を無視します。

- 行順。`:CI:` か `:CO:` になるのは名前がないときだけ：prdevc。Object COBOL 4.1 の 16.2.1、Server Express 2.0、2.2、4.0 SP1、4.0 SP2、5.0、5.1 の 15.2.3。2.2 と 4.0 SP1 のページは同じバイトです。後ろの名前で編成が変わるかどうかは、どのページにもありません。
- 後ろに名前があれば "that keyword is ignored"。編成については何も書かれていません：
  - Object COBOL 4.1、Server Express 1.0 から 2.2 SP1、Net Express 3.0 から 4.0 の lrpdf2。Server Express 4.0 SP1 から 5.1、Net Express 5.0 と 5.1 の lhpdf209。
  - REUZE Developer 6.0d の lhpdf209（レベル 13 と 14 用）。
  - 1994 年の COBOL for UNIX の `language-reference-29.htm`（3.2 用）。Enterprise Developer 2.1 から 11.0 の HRLHLHPDF209 と、12.0 のページ。
- 検索して結果がなかったもの：COBOL 3.2、COBOL for UNIX、Net Express、Enterprise Developer、Visual COBOL のマニュアルで、prdevc か、この 2 語の編成を述べるほかのページ。すべてのマニュアルの fhorgs、BKFHFHORGS、HHFLCHFILE。
- ミラー `https://www.amc.rocketsoftware.co.jp/manuals/`：`SE51`、`SE50`、`SE40`、`SE40SP2`、`SE22/books` には `prdevc.htm` があります。`NE`、`NE31`、`NE40`、`NE50`、`NE51` は 404 です。
- ブラウザー（Playwright MCP、2026-12-26）：
  - Bing で prdevc の文を検索：このミラーの Server Express 4.0 SP2 のページだけ。
  - Yahoo! JAPAN で英語、日本語、中国語、および `site:docs.rocketsoftware.com` を付けて検索：GnuCOBOL のページと、Micro Focus のファイル名とファイル編成のページだけで、この点の記述はありません。

<a id="mf-dialect-rm-storage-t0596"></a>

## RM/COBOL と DIALECT"RM"：SYNCHRONIZED の FILLER バイト（T0596、2026-12-26）

次の四つの場合に FILLER バイトがどこに入るかを書いたページはありません：奇数バイトの後にある集団の最初の項目、偶数バイトで終わらない集団の後の項目、奇数長の各出現、奇数アドレスでの再定義。これらは未規定の点 UDT050 です。この句のほかの部分と 2 進項目の大きさは、下のページで決まります。

- 答えのあった手元のマニュアル：
  - RM/COBOL 12 の Language Reference：134 ページ（再定義は data-name-2 から始まる）、139–140 ページ（偶数バイト、FILLER バイト、各出現の整列、基本項目か `INDEX` だけ）、143 ページ（2、4、8、16 バイト）、145 ページ（`INDEX`）。User's Guide 12：315 ページ。
  - Micro Focus：GUID-FFB75D4D、byc1742952256386、sjz1742952238557、GUID-DE0AF376、HRLHLHDRMF01U909（`BINARY (n)` の n は 1 ～ 16）、HRLHLHPDF40Q と HRLHLHCLANU935（`IBMCOMP` での次の語）。
- 139 ページは `RIGHT` のある項目の再定義も決めています。使われない文字位置は "the character positions redefined when this data item is the object of a REDEFINES clause" に含まれるので、再定義は FILLER バイトから始まります。
- 四つの配置を述べていない手元のマニュアル：RM/COBOL 7.5、8.0、9 のマニュアルと、12 のマニュアルおよび 12.07 ～ 12.14 の補足（`SYNCHRONIZED`、implied FILLER、even byte で検索）。
- ブラウザー（Playwright、ヘッドレス Chromium、2026-12-26）：
  - Yahoo! JAPAN、`"RM/COBOL" SYNCHRONIZED句 偶数 バイト境界 FILLER 集団項目`：Enterprise Developer 2.2 Update 2 の BKRFRFDATAS046（開いた）。ACUCOBOL-GT のこの句のページで、その RM/COBOL 互換モードは 2 進項目だけに効きます。RM/COBOL はどの用途も埋めるので、RM/COBOL の証拠にはなりません。ほかの結果は環境部のページ、日本語の文字を取り出せなかったエラーメッセージの一覧、ヘルプの索引でした。
  - Yahoo! JAPAN の英語の検索：IBM、GnuCOBOL のガイド、無関係なページ。
  - Bing の英語と中国語（`"RM/COBOL" SYNCHRONIZED 子句 偶数字节 边界 FILLER 组项`）：無関係なページだけ。
  - DuckDuckGo：画像の確認が出て、通過せず。Google：`/sorry/`（HTTP 429）、回避せず。

単独の `IBMCOMP` のもとで、16 バイトの `SYNCHRONIZED` 項目（`BINARY (9)` ～ `BINARY (16)`）の境界を書いたページはありません（UDT051）。

- 手元のマニュアル：HRLHLHCLANU935（記憶域は 16 バイトまで、固有境界は 2、4、8）、HRLHLHCLANU936（項目の記憶域に対応する境界。例は 4）、HRLHLHCLANU937（レコードは 8）、HRLHLHPDF40N、HRCDRHCDIR3M、HRCDRHCDIR83（`MFSYNC`：2、4、8）、HRCDRHCDIR14（`ALIGN"16 OPT"`。レベル 01 と 77 だけ）。`reference/micro-focus/` のすべてで "16-byte boundary" とその日本語の書き方を検索し、ほかの結果はなし。
- Yahoo! JAPAN、`Micro Focus COBOL IBMCOMP SYNCHRONIZED BINARY 16 バイト 境界 語記憶モード`：SE 5.0 の cyadir、VC 5.0 の HRCDRHCDIR0W、SE 4.0 の lrclan、ED 2.3 Update 1 のヘルプの索引（どれも `reference/` にあるマニュアル）と、Oracle の COBOL コンバータ。英語（`"IBMCOMP" SYNCHRONIZED "16-byte" boundary Micro Focus COBOL word-storage`）：GnuCOBOL の文書だけ。
- Bing：英語の検索は結果なし。`Micro Focus COBOL IBMCOMP SYNCHRONIZED 16 字节 边界 字存储模式` は無関係なページだけ（Microsoft、Wikipedia）。DuckDuckGo：画像の確認が出て、通過せず。Google：`/sorry/`（HTTP 429）、回避せず。

<a id="mf-dialect-mf-leaves-t0629"></a>

## Micro Focus：DIALECT"MF" が変えない指令（T0629、T0636、2026-12-26）

結論は [micro-focus.md](micro-focus.md#mf-dialect-mf-leaves) にあります。以下は検索した場所です。

- ローカル：`enterprise-developer-*-ja` と `visual-cobol-*-ja` の HRCDRHCDIR2P、HRCDRHCDIRB7、HRCDRHCDIR0X。`other-books/t0420`（rhcdir2p、rhcdirb7）。`reuze-developer-6.0d/t0424`。Server Express 1.0 から 2.2 SP1 の cyadir。
- ローカル、PREPROCESS と MF-OO について：Enterprise Developer 2.1 から 11.0 と Visual COBOL 2.3 Update 2 から 11.0 の HRCDRHCDIR56（どれも DIALECT に触れていない）。Object COBOL 4.1、4.1.40、4.2 の cyadir（MF-OO）と Server Express 1.0 から 5.1 の cyadir（PREPROCESS はあり、MF-OO はなし）。MF-OO に触れるだけの HRLHLHOOXT01 と HRCDRHCDIR4E。
- "the MF dialect sets the directives to their default values"（HRCDRHCDIR2P）という文は 2.3 Update 1 からで、2.1 から 2.3 にも、Server Express 4.0 から 5.1 の rhcdir2p にもない。
- `https://www.amc.rocketsoftware.co.jp/manuals/<edition>/<page>.html`：
  - GUID-FBE3DF53（COPYSEARCH）：ED21、ED22、ED22U1、ED22U2、ED23、ED23U1（`html`）、ED23U2、VC23U2、ED30 から ED110（`Eclipse`）は 200。4.0 までは "MF" だけの記述で、"RM" と "RM-EXPANDED"、DIALECT"RM" への依存は 5.0 から。
  - GUID-5E14B067（PANVALET-INCLUDES-IN-COMMENTS）：2.1 から 6.0 は 404、7.0 から 11.0 は 200。
  - GUID-EDF17D22（INC-FORMAT）：2.1 から 8.0 は 404、9.0 から 11.0 は 200。
  - フォルダー `ED21/html`、`ED23/html`、`ED23U2/Eclipse`、`VC23U2/Eclipse` の `mf-toc.html`：404。
  - rhcdircc（TRUNCINC）：SE40SP2 は 404、SE50 と SE51 は 200。
- docs-be.rocketsoftware.com、`api/bundle/<bundle>/page/<page>`：`visualcobolvs_ug_120`、`enterprisedeveloper_dg4_70_html`、`visualcobol_dg2_70_html`。
- 検索していないもの：検索エンジンとナレッジベース。マニュアルが一致しているため。

<a id="mf-one-path-t0641"></a>

## Micro Focus：1 つの実行単位の 2 つのファイルが同じパスを開く場合（T0641、2026-12-26）

Net Express 3.0 と Server Express 1.0 からは、マニュアルで決まっています。両方が `INPUT` でなければ、2 つ目の `OPEN` は 9/065 で失敗します。COBOL 3.2、Object COBOL 4.1、レベル 10 以前については、`OPEN` を検査しないとだけ書かれており、レコードがどうなるかは書かれていません（`UFI024`）。

- 規則：
  - 共有モード。Visual COBOL 2.3 Update 2、Enterprise Developer 2.1、10.0、11.0 の HRLHLHCPRO01U019（Net Express 3.0 から 5.1、Server Express 1.0 から 5.1 の lrcpro）：`OPEN` の共有モードとオープン モードは、そのファイルのほかのすべてのファイル結合子に許されなければなりません。同じ実行単位の中でも同じで、相手の結合子がどこにあるかは関係ありません。
  - Visual COBOL 2.3 Update 2 の BKFHFHSHAFS002：`SHARING` も `LOCK MODE` もないとき、`OUTPUT`、`I-O`、`EXTEND` はだれとも共有しません。`OPENINPUTSHARED` が既定の OFF なら、`INPUT` は読むだけの相手と共有します。
  - HRLHLHPDFA07。ほかの結合子が開いているファイルに対する `OPEN` の表（Net Express 3.0 と Server Express 1.0 からの lrpdfa）。`OUTPUT` と、相対ファイルおよび索引ファイルの `EXTEND` は常に排他です。
- 状態 9/065：Visual COBOL 2.3 Update 2 の BKFHFHSHAFS012。ロックされたファイルの `OPEN` で返されます。
- ランタイム システムが実行単位の中を調べるかどうか：
  - `intra_process_record_locking`（Visual COBOL 2.3 Update 2 の HRRTRHRTCF0S、Server Express 4.0 SP2 の cyconf）、既定は TRUE：複数のプログラムが同じファイルを開く場合などに、プロセス内でファイルを共有しロックします。
  - `strict_file_locking`（GUID-0DC41FD2）、Visual COBOL 2.3 Update 2 以降、既定は TRUE：適用される共有オプションを守らせます。予期しない `OPEN` の失敗はこれが原因のことがあります。それより前の版の一覧にはありません。
  - Server Express 4.0 SP2 の mgrunt：`intra_process_record_locking` が TRUE の間、`same_proc_excl_detection` は無視されます。同じ実行単位での 2 度目の `OPEN` がエラーにならないという文は、この古いチューナーについてのものです。
  - Micro Focus の旧 KB 14631（<https://community.rocketsoftware.com/rocket-net-express-server-express-30/file-status-9-065-opening-output-file-23002>）：1 つのプログラムが 2 つの名前で同じファイルを `INPUT` と `OUTPUT` で開く例。Server Express 5.1 は 9/065 を返し、これが正しい動作です。Object COBOL Developer Suite は 2 つのオープンを考慮していませんでした。
- COBOL 3.2 と Object COBOL 4.1：
  - `same_proc_excl_detection` の既定は FALSE で、このような `OPEN` を検査しません（3.2 のリリースノートの "Detection of multiple OPENs"、System Reference Vol 2 の p. 19）。
  - Object COBOL 4.1 の fhexfh の "Opening a File More Than Once"：複数のファイルが 1 つの物理ファイルを同時に開けます。fhmusr の 6.7.3：一方の `CLOSE` で他方のロックが失われることがあります。
  - 一方が書いたものを他方が読めるか、最後にファイルに何が残るかを述べたページはありません。レベル 10 より前のマニュアルにもそれ以上の記述はありません。
- `AUTOLOCK`（HRCDRHCDIR1F）と `FILESHARE`（HRCDRHCDIR36）：`INPUT`、`I-O`、`EXTEND` の既定が排他ではなく自動ロックになるので、表が許す組み合わせが増えます。
- 指令 `MS` の `LOCKING`（HRLHLHDMSO01U913、HRLHLHDMSO01U914）：順ファイルは `EXCLUSIVE` です。相対ファイルと索引ファイルの既定は、現在のレコードをロックする `AUTOMATIC` で、複数のロックを持つ `MANUAL` も指定できます。`NO LOCKING` は `EXCLUSIVE` です。
- プログラムによって `AUTOLOCK`、`FILESHARE`、`MS`、`LOCKING` が違う `EXTERNAL` ファイル：上のページにも `EXTERNAL` 句（HRLHLHPDF409）にも、どのプログラムのものが有効かは書かれていません。結果がそれで決まる `OPEN` だけを拒否します。
- ウェブ、2026-12-26：`same_proc_excl_detection` と、同じ実行単位でファイルを 2 度開いたときの 9/065 を、英語、日本語、中国語で検索しました。
  - Yahoo! JAPAN：amc.rocketsoftware.co.jp の Server Express の索引（上の mgrunt）と KB 14631。
  - Bing：結果に COBOL に関するものはありませんでした。
  - Google は CAPTCHA（429）を返し、DuckDuckGo は結果のないページを返しました。どちらも回避していません。
- 何を同じパスとみなすかを述べたページはありません。ここではディスク上の同じファイルを指し、デバイスは含みません。

<a id="mf-two-runs"></a>

## Micro Focus：1 つの相対ファイルまたは索引ファイルを使う 2 つの実行（2026-12-26）

どの版についてもマニュアルで決まっています。`SHARING`、`LOCK MODE`、レコード ロックの指令がなければ、`OUTPUT`、`I-O`、`EXTEND` で開いたファイルは排他で、別の実行単位の `OPEN` の状態は 9/065 です。未解決の点はないので、登録していません。

- Net Express 3.0、Server Express 1.0 以降：[1 つのパスの 2 つのファイル](#mf-one-path-t0641) のページ。共有モード（HRLHLHCPRO01U019）は、同じ実行単位または別の実行単位のファイル結合子を挙げています。
- Object COBOL 4.1、`fhmusr.htm`：
  - 6.2.1、Default locking：`I-O`、`OUTPUT`、`EXTEND` で開いたファイルは排他ロックを取得します。`INPUT` で開いたファイルは、ほかの利用者も `INPUT` で開けます。
  - 6.2.2、Locking Files：ほかの利用者がアクセスしているファイルは排他モードで開けず、状態は 9/065 です。
- COBOL 3.2：
  - リリースノートの `main.1.html`：`LOCK MODE IS` がなければ、`INPUT` で開いたファイルは共有でき、`OUTPUT`、`I-O`、`EXTEND` で開いたファイルは排他です。
  - `changes.1.html`、"Detection of multiple OPENs"：`same_proc_excl_detection` より前は、別の実行単位からの要求だけを検査していました。つまり、それらは常に検査されていました。
  - 状態 "file locked"、9/065：User Guide p. 36。
- `UFI024` は 1 つの実行単位の 2 つのファイルについての点で、ここには当てはまりません。
- レベル 10 より前には専用のページがありませんが、`changes.1.html` の同じ箇所が 3.2 より前の製品の動作を述べています："Previously, requests from a different run unit only were verified."（以前は、別の実行単位からの要求だけを検査していました）。これが根拠です。
- `AUTOLOCK`、`FILESHARE`、`MS` で 2 つ目の実行がどうなるかも決まっていますが（レコード ロック、状態 9/068）、2 つの実行の間では実装していません。
- どのページにもない、Cobaltite 自身の事柄：ロック用のファイルの名前と、ロックを作れない場合の動作。

<a id="mf-record-locks"></a>

## Micro Focus：共有ファイルとレコードのロック（2026-12-26）

`LOCK MODE`、`SHARING`、`WITH LOCK`、指令によって誰と誰が同時にファイルを開けるか、`READ` がどのロックの句を持てるか、レコードがいつロックされ、いつ解除されるかは、マニュアルで決まっています。決まっていない点は下に挙げます。

- ファイルの共有のしかた：
  - Visual COBOL 2.3 Update 2 の BKFHFHSHAFS002（Server Express 4.0 SP2、5.0、5.1 の fhshaf）と HRLHLHCPRO01U019 に順序があります。`OPEN` の `SHARING`、`SELECT` の `SHARING`、`WITH LOCK`、`LOCK MODE`、モードの順です。
  - HRLHLHPDFA07 の `OPEN` の表 14-3 は、どの `OPEN` が成功するかを示します。`INPUT` 以外の `SHARING WITH ALL OTHER` に `LOCK MODE` が必要なことも書いています。
  - HRLHLHPDF209（`SELECT` の `LOCK MODE`）と HRCDRHCDIR5R（`RM`）。
- `READ` の句：
  - Visual COBOL 2.3 Update 2 の HRLHLHPDFB03、書き方 1 から 5 とその構文規則（以降の版では HRLHLHPDFB02）。
  - HRLHLHPDF611 の表 10-5 から 10-7。複数レコードの手動ロックでの `READ WITH LOCK` は、このページと Visual COBOL 12.0 にありますが、HRLHLHPDFB03 は `WITH KEPT LOCK` だけを挙げています。ここでは受け付けます。
  - メッセージ COBCH0350 から COBCH0352：HRERRHSERR9V、HRERRHSERR9W、HRERRHSERR9X。
- `COMMIT` と `ROLLBACK`：HRLHLHPDF808、HRLHLHPDFB06。
- 1 つのページの中で矛盾する 2 つの規則：HRLHLHPDFA07 では、`OUTPUT` で開いたファイルと、`EXTEND` で開いた相対ファイルか索引ファイルは常に排他ですが、その表は `SHARING WITH ALL OTHER` か `READ ONLY` があればほかが開くことを許します（`UFI025`）。
- 行順ファイルの `LOCK MODE`：HRLHLHPDF209 と HRLHLHPDF611 の表では「注記」ですが、HRLHLHPDF611 の本文と BKFHFHSHAFS002 はこのようなファイルの共有に触れています。句のページに従います。
- 順ファイル：Server Express 2.0 の lrpdf6 の 10.1.6.5.3 と 10.1.6.5.4、表 10-5 と 10-6（HRLHLHPDF611）。レコード順ファイルは `INPUT`、`I-O`、`EXTEND` のどれでも共有でき、レコードをロックするのは `I-O` だけです（`EXTEND` は「No lock」）。行順ファイルのレコードは「cannot be locked」です（BKFHFHSHAFS003）。HRLHLHPDFB03 では、複数の実行単位が 1 つのファイルに一緒に追加でき、レコードは「in unspecified order」です。
- ナレッジベース（community.rocketsoftware.com）：KB 4038（`REWRITE` は直前に読んだレコードのロックを解除する）、KB 4543 と KB 7229（1 つの実行単位の中の 9/068）、KB 7274（予期しない 9/068）。
- ほかに読んだもの：Enterprise Developer 6.0、8.0、11.0 と Visual COBOL 11.0、12.0 の同じ章、Net Express 3.1、Server Express 2.0 と 5.1 WP2、Object COBOL 4.1 の fhmusr、MPE COBOL 5.0 のシステム リファレンス。
- レコードのロックについて、どのページでも決まっていないこと：`READ IGNORE LOCK` が空いているレコードをロックするか（`UFI034`）、`UNLOCK` と実行単位の別の `SELECT` のロック（`UFI036`）、失敗した操作が単一のロックを解除するか（`UFI035`）、`SHARING` だけによってほかが開けるファイルで何がロックされるか（`UFI033`。HRLHLHCPRO01U019 は `READ ONLY` と `ALL OTHER` でレコードのロックが「有効」だとし、HRLHLHPDF209 は `SHARING` がロックの有効性を決めるとしますが、どちらもロックする `READ` を挙げていません）、9/068 の後の `RELATIVE KEY`（`UFI037`、下記）、ロックされたレコードに対する `SORT USING`（その `OPEN` を拒否します）。
- `RETRYLOCK`（HRCDRHCDIR5P）の記述は 2 通りあります：
  - Enterprise Developer 2.1 から 2.3 と、Object COBOL 4.1 および Server Express 1.0 から 5.0 の cyadir：ファイルに `FILE STATUS` 項目があり、そのファイルに対する宣言が特に指定されていない場合にのみ有効です（「no declarative specifically for that file」）。
  - 2.3 Update 1 以降、11.0 まで：次のすべてを満たす場合は無効です。ファイルに `FILE STATUS` がある、ファイルに宣言がある、`RM` が設定されている。
  - モードに対する `USE` は、そのファイルに特に指定したものではありません。後の記述はこれに触れていません。同じように読み、このような `READ` は待つものとします。
- `READ NEXT` が 9/068 になった後の `RELATIVE KEY`（`UFI037`）：
  - HRLHLHPDFB03（以降の版では HRLHLHPDFB02、Net Express と Server Express では lrpdfb）：`READ` は「the relative record number of the record made available」を収め、「if no exception condition exists, the record is made available in the record area」です。ロックされたレコードの後、位置はそのレコードに残り、次の `READ` がそれを利用可能にします。
  - BKFHFHSHAFS010：ロックされたレコードも、レコード領域に入ります。
  - Server Express 2.0 と 4.0 SP2 の fhexfh：`READ` が返すのは状態、長さ、相対バイトアドレスです。相対キーは入力にだけ挙がっています。MPE COBOL 5.0 のシステム リファレンス 1-30 は、失敗した操作の後の相対バイトアドレスを未定義としますが、キーには触れていません。
  - HRLHLHPDF40I は、失敗した `READ` の後、`DEPENDING ON` の項目が変わらないとします。`RELATIVE KEY` についてこのような文はありません。
  - `reference/micro-focus`、`rm-cobol`、`microsoft`、`iso`、`acucobol` のうち、相対キーとロックまたは失敗に触れた文のあるすべてのページ：これ以上のものはありません。
  - ウェブ、2026-12-27、ブラウザーのウィンドウで Google、Bing、Yahoo! JAPAN、英語、日本語、中国語：`"RELATIVE KEY" READ NEXT record locked 9/068`、`相対ファイル READ NEXT ロック 9/068 RELATIVE KEY 値`、`相对文件 READ NEXT 记录锁定 68 RELATIVE KEY 值`、docs.rocketsoftware.com と amc.rocketsoftware.co.jp の `site:`。見つかったのは上の `READ` のページと状態の一覧です。docs.rocketsoftware.com のページは本文を表示せず、microfocus.com の古いアドレスはトップ ページに移り、DuckDuckGo は CAPTCHA を求めます。
- 1 つの実行単位の 2 つのファイルが互いのロックを見るか：HRFLRHEXFH1W の `RUNITLOCKDETECT`。既定は Visual COBOL と Server Express 5.0 で ON、Server Express 4.0 SP2 までと Net Express 3 で OFF です。Net Express 4.0 から 5.1 のページは手元にありません。
- ウェブ、2026-12-26：
  - WebSearch、英語、日本語、中国語：`9/068 READ WITH LOCK LOCK MODE IS MANUAL REWRITE releases`、`RUNITLOCKDETECT same run unit`、`レコードロック 9/068 REWRITE ロック解除`、`文件共享 记录锁 9/068`、`COBCH KEPT LOCK`。`UNLOCK file opened twice same run unit`、`WITH LOCK versus WITH KEPT LOCK`、`IGNORE LOCK AUTOMATIC`、`line sequential LOCK MODE strict_file_locking` では何も見つかりませんでした。
  - Yahoo! JAPAN：ナレッジベースの記事 1 件と Server Express 5.0 の cyadir。Bing：役に立つ結果なし。
  - Google は CAPTCHA（429）、DuckDuckGo はボットの確認を返しました。どちらも回避していません。
  - amc.rocketsoftware.co.jp で 404：ファイル共有の操作手順の 7 ページ（VC23U2、VC110、ED60）と NX50/rhexfh1w.htm。microfocus.com の写しはアクセスを拒否します。
- 調べていないもの：Level II のマニュアル（PDF）、`reference/microsoft` の詳細。

<a id="mf-read-previous"></a>

## Micro Focus：READ PREVIOUS（2026-12-27）

`READ PREVIOUS` がどこから始まり、何を読み、その後に何を使えるかは、`READ` のページで決まっています。決まっていないことが 1 つあります。

- **`READ PREVIOUS` で最初のレコードより前にレコードが見つからなかった後、`READ NEXT` がどのレコードを読むか**（`UFI038`）。次の順次の `READ` は「must be a READ NEXT statement, if AT END occurred because no previous logical record existed」です。どのレコードかを述べた文はなく、ほかの規則は一致しません。成功しなかった `READ` の後は「no next record has been established」であり、`READ` の後の位置は次のレコードに進むので、レコード 1 の `READ` の後ならレコード 2 になります。

次の点は、ページの文言から読み取ったものです。

- **状態 02 は、`READ PREVIOUS` でも次のレコードについてのものです。** HRLHLPDF613U904：「For a READ statement, the key value for the current key of reference is equal to the value of the same key in the next record within the current key of reference.」ページに例外はありません。COBOL 2002 の草案（FCD 1989:2001、READ、規則 24）は `PREVIOUS` では前のレコードとしていますが、製品のマニュアルに従います。

読んだページ：Enterprise Developer 2.1 から 4.0 の日本語版の HRLHLHPDFB03（2.1 の英語版と 6.0 から 11.0 では HRLHLHPDFB02）、Object COBOL 4.1、Net Express 3.0、Server Express 1.0、2.0、4.0 SP2 の lrpdfb、MPE/iX 5.0 の Micro Focus COBOL の Language Reference。規則は同じです。ほかに HRLHLHPDF612（ファイル位置指示子）、HRLHLHPDFC05（`START`）、HRLHLPDF613U908（状態 46）と、Object COBOL 4.1 の fhexfh。後者の `READ PREVIOUS` の操作は相対ファイルと索引ファイルのためのものです。1984 年と 1985 年の Level II のマニュアルに `PREVIOUS` はありません。

ウェブ、2026-12-27、ブラウザーのウィンドウで、英語、日本語、中国語：`"READ PREVIOUS" "READ NEXT" COBOL "AT END" beginning of file first record "Micro Focus"`、`COBOL READ PREVIOUS 先頭 AT END条件 その後 READ NEXT 最初のレコード 索引ファイル`、`COBOL READ PREVIOUS 文件开头 AT END 之后 READ NEXT 第一条记录 索引文件`、および docs.rocketsoftware.com、community.rocketsoftware.com、amc.rocketsoftware.co.jp への `site:` 検索。

- Google、Yahoo! JAPAN、DuckDuckGo が示すのは上の `READ` のページと他社のページです。Yahoo! JAPAN にはナレッジベースの関連する記事が出ません。Google はこの 3 つのサイトのページを示しませんでした。
- Bing は `site:` 検索にパズルを返しました。回避はしていません。
- Revolve の付録 B（microfocus.com、`Revolve/tps62/mascod.htm`）は Micro Focus COBOL と他の製品の状態を比べていますが、ファイルの先頭での `READ PREVIOUS` はありません。

<a id="micro-focus-call-convention-1024-t0595-2026-12-26"></a>

## Micro Focus：呼び出し規則 1024（T0595、2026-12-26）

このビットが何をするかは決着しています：`RETURNING` の項目が、呼ばれるプログラムの最初のパラメータになります。次の場合を述べるページはありません：一方だけに `RETURNING` があるとき（`UCA018`）、`RETURNING ADDRESS OF`（`UCA020`）、実行時システムのルーチン（`UCA021`）。

- ビット：
  - Enterprise Developer 2.1、2.2、2.2 Update 2、2.3、2.3 Update 1、3.0 と Visual COBOL 2.3 Update 2、4.0、11.0 の日本語版の HHMXCHMIXL19、および Visual COBOL 12.0 の rmz1742952253454：ビット 10 は `RETURNING` の項目を最初のパラメータにします。ビット 4、5、7、11 から 15 は予約で、常に 0 です。2.1、2.2、2.2 Update 2、2.3 の本には「RM(GIVING) を使用するとき」という条件があり、2.3 Update 1 からはありません。どれも条件なしと読みます。
  - Object COBOL 4.1 と Server Express 2.0 の `prenvi`：ビット 1 と 4 から 15 は予約で、"Should be set to 0" です。Server Express 4.0 と 5.0、Net Express 5.0 のこのページはミラーにありません（404）。1024 が Net Express 4.0 から 5.1 と Server Express 4.0 から 5.1 でも予約だというのは推定です。
- 規則がどこから来るか：
  - HRCDRHCDIR2M（`DEFAULTCALLS`）。ネイティブ COBOL だけのもので、`DIALECT"RM"` には独自の値があります。
  - HRLHLHPDF205（`CALL-CONVENTION`）、HRLHLHPDF804（`CALL`）、HRLHLHDPF602（見出し）。規則が違うと COBOL システムは "may become corrupt" です（`UCA019`）。値を返さないプログラムに `GIVING` を使うのは誤りです（HRLHLHPDF804）。`CALL` に `RETURNING` があるとき必ず持たなければならないのは呼び出しプロトタイプだけです（HRLHLHDPF602）。
- 任意の型の項目、`DIALECT"RM"` のないプログラム：sjz1742952238557（日本語は GUID-DE0AF376）：
  - `CALL` の `GIVING` の後では、1024 のときだけです："CALL statements must have a numeric RETURNING/GIVING argument. The RM/COBOL feature of any type for RETURNING/GIVING arguments is not supported except when the 1024 call-convention is specified"。
  - 見出しでは："Procedure Division headers that specify a nonnumeric returning or giving data item are not permitted unless there is a prototype that specifies the RM call-convention (1024)"。日本語では「文字データ項目」なので、ポインタとオブジェクト参照のことではありません。ページはプロトタイプの種類を述べていないので、同じソースにあるそのプログラムの名前のものなら、`EXTERNAL` のものも `PROTOTYPE` のものも数えます。なければ見出しを拒否します。
- 標準の規則では、見出しの `RETURNING` の数字でない項目を引き続き受け付けます。上の文は RM/COBOL からの移行についてのもので、ほかのページはこれと一致しません：
  - HRLHLHDPF602（以前は `lrpdf6.htm`、`lhpdf602.htm`）、Net Express 3.1 から 5.1、Server Express 2.0 から 5.1、Mainframe Express 2.5 と 3.0、Studio Enterprise Edition 6.0、Enterprise Developer と Visual COBOL 2.1 から 11.0（英語と日本語）：`RETURNING` の項目は、`REDEFINES` のない連絡節のレベル 01 または 77 の項目で、`USING` の項目ではありません。字類と大きさ（8 バイト。後の本では 32 ビットで 4 バイト）が決められているのは `BY VALUE` の項目だけです。システム領域より大きいとシステムが壊れることがあります。
  - HRLHLHPDF620S007（Net Express 5.0 の `lhpdf620.htm`）：戻り項目の一方が集団項目なら、もう一方は同じ大きさの集団項目か英数字項目です。HRLHLHPDF620 によれば、これらの規則は `INVOKE`、関数、プログラム プロトタイプのある `CALL` で検査されます。呼び出し規則には触れていません。
  - Enterprise Developer と Visual COBOL 9.0（日本語）の GUID-96D1FF11、`JAVA-CALLABLE` 用のネイティブ プログラム：`PROCEDURE DIVISION USING LTABLE1 BY VALUE LINT1 RETURNING LTABLE2`。Java はこれを `int[]` として受け取ります。LTABLE2 の記述は省かれているので、表であることは名前と Java の型から読み取ったものです。
  - HRLHLHPDF804（`CALL`）：`GIVING` の項目は、返される値の大きさ、型、用途を持ちます。HRLHLHPDF907：`GOBACK GIVING` の項目は 8 バイト以下です。どちらも数字であることを求めていません。
  - 呼び出し規則のページ（HHMXCHMIXL19、`prenvi`）は字類について何も述べていません。`prcblr` のライブラリ ルーチンが返すのは数字だけです。
- 標準の規則で、`CALL` の `GIVING` または `RETURNING` の後の数字でない項目は実行できます（T0661）。`CALL` についての上の文には従いません。これは RM/COBOL からの移行についてのもので、言語を定める言語リファレンスには、読んだどの版（Object COBOL 4.1 から Visual COBOL 12.0）にもそのような規則がありません：
  - HRLHLHPDF804：項目は、値がシステム領域で必要とする数の文字位置と、"the type and usage that is implied for the returned value by the manner in which the value was returned from the called program" を持ちます。HRLHLHPDF907 は `GOBACK GIVING` の項目について同じことを述べています。
  - HRLHLHPDF620S007 と HRLHLHPDF620S008：集団項目は同じ大きさの英数字項目と、基本項目は同じ記述の基本項目と、オブジェクト参照はオブジェクト参照と対応します。
  - 大きさ："exceeding the maximum allowed size of the system area for a particular run time environment may result in the system becoming catastrophically corrupt"（HRLHLHDPF602）。領域は通常ポインタの大きさです（HRLHLHPDF804）。それより大きい数字でない項目は `UCA022` です。
  - 値の渡り方：システム領域を通り、`RETURN-CODE` が変わるのは `GIVING` がないときだけです（HRLHLHPDF804）。
  - 見出しの項目がだれの記憶域か：`CALL` または `INVOKE` の `RETURNING` の後の項目の記憶域です。数字でもほかの項目でも同じです。それを設定しないプログラムからは、その項目がもともと持つ値が見え、値はそのまま残ります。
    - HRLHLHDPF602："Note that, in COBOL, the storage for the returning item is allocated in the activating source unit. The activated element contains only a formal description in its linkage section." プログラム、関数、メソッドの一般規則で、条件はありません。この文がある版：Server Express 4.0 SP2、5.0、5.1、Net Express 5.0、5.1、Studio Enterprise Edition 6.0、Enterprise Developer と Visual COBOL の 2.1 から 11.0。
    - この文がない版：Object COBOL 4.1、Net Express 3.0 から 4.0、Mainframe Express 2.5 と 3.0、Server Express 1.0 から 4.0 SP1。Net Express 3.0 からは、Linkage Section のページ（HRLHLHPDF307、以前は `lrpdf3.htm`）が仮パラメータと戻り項目について同じことを述べています："No storage is allocated for data items defined in the Linkage Section"。参照は "by equating the reference in the activated runtime element to the location used in the activating runtime element" によって解決されます。これに反するページはないので、どの版も同じ動作です。
    - `OCCURS DEPENDING ON` のある項目の大きさ："For an operand that is described as a variable-occurrence data item, the maximum length is used"（HRLHLHPDF620S007）。
  - C の関数：戻り値は `RETURNING` の項目に入ります（Server Express 2.0 の `printf`）。EAX で、8 バイトの構造体なら EDX と EAX で、浮動小数点ならコプロセッサのスタックで戻ります（Object COBOL 4.1）。ここで代わりに実行するのは入力の記述が示すプログラムだけで、記述された値を項目に入れます。
  - ウェブの検索は下のもので、`RETURNING` と `GIVING` も検索語に含んでいます。
- 実行時システム：12.0 の iik1742952253329 では、XML Extensions が標準の規則、RM/COBOL 互換のライブラリ ルーチンが 1024 です。sjz1742952238557 では、`CALL "SYSTEM"` が RM/COBOL と互換になるのは 1024 のときだけです。ほかのルーチンを述べるページはありません。
- RM/COBOL：Language Reference 12、pp. 190-191 と 283：見出しに `GIVING` がなければ `CALL` の項目は値を保ち、`CALL` になければ見出しの項目は省略になります。
- ウェブ、2026-12-26、英語、日本語、中国語。規則 1024 を `RETURNING`、`GIVING`、RM/COBOL、`DEFAULTCALLS` とともに検索：
  - Yahoo! JAPAN：docs.rocketsoftware.com の「Compiling RM/COBOL Programs Without DIALECT"RM"」と amc.rocketsoftware.co.jp の目次 2 件。ライブラリ ルーチンについては iik1742952253329 のページだけ。日本語ではエラー メッセージのページだけ。中国語では何もありません。
  - Bing：結果がないか、COBOL と関係のない結果。
  - Google は CAPTCHA（429）、DuckDuckGo は画像の確認を返しました。どちらも回避していません。

<a id="returning-of-a-call-of-a-run-time-routine"></a>

## 実行時ルーチンの CALL の RETURNING

`RETURNING` または `GIVING` の後の項目に値を返すルーチンの群はないので、その項目を拒否します（`UCA040`）。項目が何を持つことになるかを述べるページはありません。

- `CALL`：
  - HRLHLHPDF804："It is an error to specify the GIVING phrase for a called program that does not return a value."
  - Enterprise COBOL 6.4 Language Reference、`CALL` の `RETURNING` 句：呼ばれるプログラムにも `RETURNING` が必要で、そのような `CALL` は `RETURN-CODE` を設定しません。
- それぞれの群：
  - 単体テスト ルーチン（GUID-4F11D926、GUID-E42A30E9、GUID-7412461D、GUID-655B7E7E）：構文は `USING` の付いた `CALL` で、出力パラメータは「なし」です。
  - DL/I、IMS 10 Application Programming Guide、SC18-9698-01：COBOL の形式（45-48 ページ）に戻り値はなく、C の形式には `rc` があります（43-44 ページ）。`AIBTDLI` では、戻りコードは AIB の `AIBRETRN` です。
  - SQLLIB：`RETURN-CODE` は "unpredictable after any SQL statement or SQLLIB function" です（Pro*COBOL Programmer's Guide 10.2、A-2。8.0.5 と 8.1.5、B-3。12.2、19c、26ai、A.1.6）。
  - OpenTP1、3000-3-D55-A0、39 ページ：`RETURN-CODE` は設定されず、値は不定です。ステータスコードは最初の引数にあります。
  - MQI、IBM MQ 9.4 Developing Applications Reference、201 ページ："No parameter is returned as the value of the function"。600 ページと 602 ページにも、呼び出しについて同じことが書かれています。
  - `X"AF"`、HRCLRHCALL6W：`USING` だけです。
- `CBLTDLI` と `AIBTDLI` があり、戻り値について何も述べていない手元のマニュアル：Enterprise Developer 11.0 の GUID-32A6B455 と GUID-A69C3D03、Visual COBOL 2.3 Update 2 の GUID-F0C24B4E、FAQ ED02012、CICS TS 5.3 のガイド。
- ウェブ、`CBLTDLI` が返す値について、英語、日本語、中国語で検索（ほかの群はそれぞれのマニュアルで決着しています）：
  - publibfp.dhe.ibm.com：IMS 10 の各マニュアル。上のものはここから取りました。
  - Yahoo! JAPAN：日本語の検索で 13 件：UIB の戻りコード、IMS アプリケーション プログラミングの PDF、異常終了コード。ibm.com/docs の結果は 403 を返します。英語の検索では 0 件。
  - Bing：結果がないか、DL/I と関係のない結果。
  - 回答なし：Google（CAPTCHA、429）、DuckDuckGo（確認の画面）、Wayback Machine（オフライン）。

<a id="mf-prototypes"></a>
## Micro Focus：呼び出しプロトタイプとプログラム プロトタイプ

Micro Focus には 2 種類あります。呼び出しプロトタイプ（`PROGRAM-ID. X IS EXTERNAL.`）は、その名前か `ENTRY` の名前の定数による各 `CALL` を検査し、補います。プログラム プロトタイプ（`IS PROTOTYPE`、レベル 12 から）は、`REPOSITORY` 段落と `CALL ... AS` でだけ使います。

- 構文と場所：HRLHLHPDFX02、HRLHLHPDF101（Server Express 4.0 SP1 の図 `lhpdf111`、`lhpdf112`、`lhpdf119`、`lhpdfx20`）、HRLHLHCPRO01U905。Net Express 3.0 と 3.1、Server Express 1.0、2.0、2.2 SP1 の本に `IS PROTOTYPE` はありません。
- プロトタイプは実行されません：HRLHLHPDF601。
- `CALL` の規則：HRLHLHDPF602（形式 2）、HRLHLHPDF804、HRLHLHPDF902。例は HRLHLHEXAM02、HHCLCHCALL12 から HHCLCHCALL15、HHCLCHCALL17。2.1（英語）、2.3 Update 2、11.0、12.0 で同じです。
- `PROTOTYPE`：HRCDRHCDIR7K。`REQUIRED`、`OPTIONAL`、重大度は 6.0 からのページにだけあります。`STRICT` はパラメータの属性をプロトタイプから写しません。`DELIMITED` の複写がその属性に入るかどうかは書かれていないので、拒否します。
- `CALL ... AS`：HRLHLHPDF804（形式 2）、HRLHLHPDF206（プログラム指定子）、HRLHLHPDF620S001 から HRLHLHPDF620S008（適合）、HRLHLHDPF602（パラメータが受け取るもの）。`BY VALUE` について、HRLHLHPDF620S005 は `COMPUTE` と `SET` の規則、HRLHLHDPF602 は変換しない複写としているので、記述の違う項目は拒否します。`NESTED` の変換は HRLHLHDPF602 にはなく、Server Express 4.0 SP2 の lhpdf602 にあります。オブジェクト参照のクラスは、`RETURNING` の後（HRLHLHDPF602、HRLHLHPDFC03）と `CALL ... AS` の引数（HRLHLHPDF620S004）では条件ですが、呼び出しプロトタイプの引数では条件ではありません。
- 合わないものはレベル E のエラーで（HHCLCHCALL12 の `*1059-E`）、その後もコードは作られます（Server Express 4.0 SP2 の `emsynt` 2.1、HRERRHSERR02）。そのコードが何をするかを述べるページはありません：`UCA030`。
- メッセージ：12.0 の本の COBCH1056 から COBCH1061 と COBCH1964 が、合わないものの種類を挙げています。COBCH1064 "Illegal use of literal" には題のほかに本文がありません。
- HRLHLHEXAM02 の例 9 は、`BY SIZE` のない `DELIMITED` で x"00" を `PIC X(20)` の項目の終わりに置いています。HRLHLHDPF602 の一般規則では、空白でない最後の文字の後です。一般規則に従います。
- HHCLCHCALL14 の例は `COMP` のない `caller-value pic x(4)` ですが、本文は `PIC X(n) COMP` の項目について述べています。本文のとおりに読みます。

次のものを決めているページはありません：

- `UCA031`：同じソースにある同名のプロトタイプと記述が違うプログラム。ISO/IEC FCD 1989:2001 の 10.5.2 は同じシグネチャを求めていますが、Micro Focus がそう述べるのは関数についてだけです。
- `UCA032`、`UCA033`：1 つの名前に記述の違う 2 つのプロトタイプ、プログラムの後のプロトタイプ。同じ名前の 2 つ目のプロトタイプを禁じるページもメッセージの題もないので、同じものは 1 つと数えます。
- `UCA034`、`UCA035`：規則が挙げていない字類のパラメータと、`BY REFERENCE` の数字パラメータに対する数字定数。
- `UCA036`：空白だけのものに対する `DELIMITED`。
- `UCA037`：プログラム プロトタイプの名前の定数。

検索して結果がなかったもの：

- ローカル：Server Express 1.0、2.0、2.2 SP1 と Net Express 3.1 の `lrpdfx`、`lrpdf2`、`lrpdf6`、`lrpdf8`。12.0 の "prototype" を含むすべてのページ。12.0 の COBCH1056 から COBCH1064、1698、1871、1956、1964、2398、2400、2401。その多くには題のほかに本文がありません。
- docs.rocketsoftware.com の検索 API："program prototype PROGRAM-ID IS PROTOTYPE"、"call prototype IS EXTERNAL"、"COBCH1059 parameter not consistent prototype"、"PROTOTYPE directive REQUIRED"：上のページだけ。未決の点についての別の 3 つの検索では、読める結果がありませんでした。
- amc.rocketsoftware.co.jp：Visual COBOL 2.3 Update 2 の HHCLCHCALL12 から 15 と 17 は取得できます。HHCLCHCALL16 はありません。microfocus.com：`sx51` の `prcall` は 404、`vc50` の GUID-B9DF8B87 は 444。
- Wayback Machine：supportline.microfocus.com に、Mainframe Express 3.0、Net Express 5.0、Object COBOL 4.1、Server Express 2.0 から 5.0 の `lhexam02`、`lhpdf101`、`lhpdf602`、`emsynt`、`prcall`。documentation.microfocus.com（2013）に、英語の Enterprise Developer の HHCLCHCALL12 から 15 と 17、HRLHLHDPF602、HRLHLHEXAM01、HRLHLHEXAM02。HHCLCHCALL16 はありません。Server Express 5.0 の `prcall` と HHCLCHCALL12 から 15 を開きました。上のページと同じ内容で、未決の点については何もありません。
- ウェブ、英語、日本語、中国語：
  - Google は CAPTCHA（429）、DuckDuckGo は画像の確認を返しました。どちらも回避していません。
  - Bing：検索と関係のない結果か、COBOL と関係のない結果。
  - Yahoo! JAPAN：既知のページだけ。中国語では amc.rocketsoftware.co.jp の HRLHLHEXAM01 だけ。
  - community.rocketsoftware.com：読める結果なし。

<a id="mf-assign-undeclared-word"></a>
## Micro Focus：プログラムが宣言していない ASSIGN の語

`EXTERNAL` も `ASSIGN"EXTERNAL"` もないとき、`ASSIGN TO` の後の宣言していない語は、コンパイラが作り、プログラムが値を入れるデータ項目です。既定の `ASSIGN"DYNAMIC"` が語を何とするかは、`ASSIGN` 指令のページが版によって食い違います。これが問題になるのは、プログラムのほかの場所にその語がなく、値を入れられないときだけです（`UFI027`）。

| 版 | HRCDRHCDIR1D：`DYNAMIC` のとき句に入るもの |
|---|---|
| Enterprise Developer 2.1、2.2、2.2 Update 1 | 記述なし（"EXTERNALまたはDYNAMIC"） |
| Enterprise Developer 2.2 Update 2、2.3 | データ名またはリテラル |
| Enterprise Developer 2.3 Update 1、2.3 Update 2、Visual COBOL 2.3 Update 2 | 外部ファイル参照 |
| Enterprise Developer と Visual COBOL 3.0、4.0、5.0 | データ名またはリテラル |
| Enterprise Developer と Visual COBOL 6.0 | 外部ファイル参照 |
| Enterprise Developer と Visual COBOL 7.0 から 9.0、10.0、11.0 | データ名またはリテラル |

- 表は日本語のページによります。7.0 の英語のページ（docs-be.rocketsoftware.com の `enterprisedeveloper_dg4_70_html` と `visualcobol_dg4_70_html`）は日本語の 7.0 と同じです："DYNAMIC The ASSIGN clause contains a data name or literal"、"EXTERNAL the ASSIGN clause contains an external-file-reference"。
- 古い製品は 2 つの語を挙げるだけです：Object COBOL 4.1 と Server Express 1.0 から 5.1 の cyadir、REUZE Developer 6.0d の rhcdir1d、COBOL 3.2 の System Reference Vol 2。既定はどれも `ASSIGN"DYNAMIC"` です。
- データ項目であること（すべての版）：HRLHLHPDF209（"your COBOL system declares it implicitly"）、古い製品の lhpdf209 と lrpdf2、BKFHFHNAMES005 と fhname（`OPEN` の前に "the program must give a value to the data item"）、B2433-90044 の Dynamic File Assignment。

項目の大きさ（長い名前はこれで切られます）を述べたページはレベル 10 からで、それより前は `UFI032` です。

| 版 | 大きさ | ページ |
|---|---|---|
| レベル 1、LEVEL II COBOL | 記述なし："file-identifier will be implicitly defined if it is not explicitly defined" | Language Reference 09-01991-08 の 5-11 と 7-13 ページ。1984 年 2 月の版にも同じ規則 |
| レベル 2 から 9 | マニュアルが見つからない | |
| レベル 10、COBOL 3.2 | "an implicit definition of pic x(65)" | B2433-90044 の Dynamic File Assignment |
| レベル 10、Object COBOL 4.1 | PIC X(65) | fhname の 2.2.2 |
| Net Express 3.0 と Server Express 1.0 から | PIC X(255) | fhname、BKFHFHNAMES005 |

次の検索では、レベル 10 より前の大きさは見つかりませんでした。COBOL 3.2 の Compatibility Guide、User Guide、Language Reference とリリースノート。ウェブでの COBOL/2、COBOL 3.0、3.1 と "implicit definition"、PIC X(65) の検索（英語、日本語、中国語。Yahoo! JAPAN、Google、Bing の結果は B2433-90044 のページ、Server Express 4.0 の fhname、Visual COBOL）。

次の検索では、値を入れていない項目で `OPEN` が何をするかも、2.3 Update 1、2.3 Update 2、6.0 の英語のページも見つかりませんでした。

- docs-be.rocketsoftware.com：2.3、6.0、12.0 について試した bundle では `HRCDRHCDIR1D` は 404。microfocus.com：404、またはブランドの紹介ページへの転送。Wayback Machine にこれらのアドレスの写しはなく、ページ名での検索はタイムアウト。
- ウェブ検索（英語、日本語、中国語）：
  - Yahoo! JAPAN：Server Express 4.0 の fhname、BKFHFHNAME、HRLHLHPDF209 とその REUZE のページで、どれも既知。中国語では結果なし。
  - Google：REUZE のページ。
  - Bing：GnuCOBOL についての報告で、Micro Focus の証拠にはならない。
  - DuckDuckGo は画像による確認を返し、回避していません。

<a id="missing-manuals-browser"></a>
## 欠けているマニュアル：ウィンドウのあるブラウザーでの調査

画面に見えるウィンドウのあるブラウザーなら、ヘッドレスのブラウザーや curl では得られないものを取得できます。www.ibm.com/docs は 200 を返し、Google はキャプチャなしで検索に答えます。これにより、Enterprise COBOL 6.5 の英語のマニュアル、ILE COBOL 7.5 の 2 冊、REUZE Developer 6.0d の言語リファレンス全体が `reference/` にあります（[reference/README.md](../../../reference/README.md) の各行）。

**REUZE Developer 6.0d の言語はレベル 14 の言語です。**

- MFLEVEL のページ（`rhcdir4e`）が挙げるのはレベル 1 から 12 で、既定は `MF"12"` です。予約語の表（`lhares01`）は MF13 と MF14 を定義していますが、そのレベルの付いた語はありません。
- 387 ページは Net Express 5.1 WrapPack 1 と同じで、28 ページが違います。新しいページ：`GROUP-USAGE`（`lhpdf40v`）、`BOOLEAN-OF-INTEGER`（`lhpdf910`）、`INTEGER-OF-BOOLEAN`（`lhpdf911`）。
- 新しい規則はブール データのものです：`USAGE BIT`（`lhpdf40q`）、64 桁までの `PICTURE` "1" と `B"…"` 定数（`lhpdf40g`）、`COMPUTE`（`lhpdf809`）、`EVALUATE`（`lhpdf903`）、`INITIALIZE`（`lhpdf90b`）、`INSPECT`（`lhpdf90c`）、`MOVE`（`lhpdfa02`）。
- 関数の表（`lhpdf795`）には、レベル 12 と 16 の 56 の関数があります。ブールの 2 つの関数にはページがありますが、表に行はありません。
- Enterprise Developer 2.1 とはページの分け方が違うため、大まかにしか比べていません。それより後の 2.x の言語リファレンスとは比べていません。

**Micro Focus の各点。**

- 引用符のない `COPY` の名前は大文字に変換されます。指令 FOLD-COPY-NAME、Visual COBOL 9.0（blf1743706002736）、10.0（zbf1743378393214）、11.0 と 12.0（kig1742953131879）："NOFOLDCOPYNAME indicates that standard COBOL rules apply: text-names and unquoted literal copy names are converted to upper case, and quoted literal copy names are left unchanged." 8.0（hrcdrhcdir3g）と Server Express 5.1 WrapPack 2 にはこの文がありません。REUZE（`lhcomp02`）："Text-names and unquoted external-file-name-literals are always converted to upper case."
- 宣言されていない語への `ASSIGN`："the Compiler creates one for you, with a picture of PIC X(255). Before the OPEN statement for the file is executed, the program must give a value to the data item"（Dynamic Filename Assignment、9.0 の eci1743705375553）。値のない項目がどうなるかは書かれていません。
- OpenESQL で数値を `PIC X` に入れること：決まりません。データ型の対応（11.0 と 12.0 の uie1742952528511、9.0 の awq1743705314014）は、数値には数字のホスト変数だけを挙げています。SMALLINT に対する `PIC X(n)` を不一致とする COBSQ0135（bqn1742951931192）は SQL Option for XDB のものです。`PIC X(nn)` を認める「Data Type Mapping」（btr1742952556449）は Db2 用の Database Connectors のものです。
- `lixmlrpl.cpy`：Google にあるのは名前の載ったファイル一覧だけで、本文はありません。
- Visual COBOL と Enterprise Developer 13.0 が docs.rocketsoftware.com にあります（2026-10-31 から 2026-11-10 に公開）が、匿名の自動読み取りには開かれていません。ここにあるのはそのうち 5 ページで、COBOL 言語や指令の変更を示すものはありません。
  - What's New in 13.0（`whats_new_in_13.0`）が挙げる分野は "Enterprise Server" だけです。12.0 の同じページ（xjg1762251187972）は "COBOL Language" や "Compiler Directives" なども挙げています。
  - Significant Changes（yxh1768308603529）の 13.0 の項目は 1 つです。付属ファイルを持つ索引ファイル（`IDXFORMAT` 4 と 12）について、`rebuild` が空き容量を調べます。12.0 のページにも同じ項目があり、Patch Update 1 で追加されたと記されています（chr1742951235560）。
  - "Compiler Directives"（zxd1742951247629）は `DISPLAY-PICU` を新規とし、`AMODE"64"` にも触れています。11.0、12.0、13.0 で本文が同じなので、そこの "in this release" は 13.0 のことではありません。
  - コピーブックの検索順序（ppe1742952220123）とファイル管理記述項（rdi1742952335634、メッセージの本）は 12.0 と同じです。前者は 12.0 でも 13.0 でも `COPYDIR` に触れていません。
  - 読めなかったため不明なもの：13.0 の予約語表、指令の一覧と各ページ、`LANGLEVEL`、言語リファレンス、Cumulative Changes。
  - 2026-12-29 の確認：`docs.rocketsoftware.com/r/<book>/en-us` は取得ツールに 401 を返します（`visualcoboldevhub_ug_130`、`visualcoboleclwin_ug_130`、`visualcobolvs_ug_130`、`enterprisedevelopereclwin_ug_130`、`vcedmessages_rg_130`、`cobolserverux_ug_130`）。`visualcoboleclwin_ug_120` は本文を返します。curl が得るのはビューアーの外枠だけです。サイトの robots.txt は、本文の取得元である `/api/khub/maps` を禁止しています。サイトマップに 13.0 の本はありません。
  - `docs-be.rocketsoftware.com/api/bundle/<book>/toc`：130 で終わる 9 つの名前はすべて 404。PDF の `visualcobol_rn12_130_pdf` と `enterprisedeveloper_rn8_130_pdf` も 404。
  - www.amc.rocketsoftware.co.jp（`VC130`、`ED130`）：接続できず、`VC110` も同じです。Wayback Machine：Development Hub、Visual Studio、メッセージの本は保存なし。ほかの本の確認時はオフラインでした。
  - 英語と日本語の WebSearch（"Visual COBOL 13.0"、"Cumulative Changes" 13.0、"13.0J 新機能"）：13.0 についての結果はありません。ブラウザーが使えなかったため、Google、Bing、Yahoo! JAPAN は調べていません。
- `COPYDIR`（nge1742953117033、11.0 と 12.0 で同じ本文。10.0 の目次にはありません）：1 つの指令に 1 つのディレクトリで、複数の指令は加算され、"with the list of COPYDIR directories being searched first"、つまり `COPYPATH` より先に検索されます。`$SET`：任意。既定は `NOCOPYDIR`、空の一覧です。

**Enterprise COBOL 6.5 の英語の言語解説書で加わったもの**（SC27-8713-04、2026 年 10 月 5 日。6.4 と文ごとに比較）：

- `TYPE SECTION` はデータ部の最初の節です（p. 167）。日本語版にはありません。`TYPEDEF` には `STRONG` があります（pp. 240-241）。
- `PUSH` と `POP` は `CALLINTERFACE` 専用です（pp. 745-747）。
- `DECIMAL-POINT IS COMMA` のある `JSON PARSE`（pp. 405-407）：JSON の文字列ではコンマとピリオドの役割が入れ替わり、JSON の数値では常にピリオドです。
- z/OS UNIX のディレクトリーからの `COPY` は、拡張子ごとに大文字と小文字のメンバー名を試します（p. 713）。
- `WRITE ADVANCING`：`AFTER` だけなら ASA 制御文字、`BEFORE` だけか両方なら機械制御文字になります（p. 489）。
- `COMBINED-DATETIME` は argument-1 + argument-2 / 100000 の長精度浮動小数点の近似値です（pp. 551-552）。
- 未定義のまま：レコード領域より短いレコードの `READ`（pp. 439, 442）。書かれていないまま：`DECIMAL-POINT IS COMMA` のときに `XML GENERATE` が小数をどう書くか。pp. 502-503 には「explicit decimal point」とあるだけです。

探したが見つからなかったもの：

- **Micro Focus のレベル 2 から 9 と 15。** Google：販売、雑誌、Scribd、archive.org の貸出図書館だけ。microfocus.com：net-express、server-express、studio-enterprise-edition、visual-cobol、reuze の索引ページは opentext.com に転送され、mainframe-express は 404。`lhtocc.htm` と `lhpdf209.htm` は、`reuze/` の `60`、`60sv`、`60a` から `60c`、`61`、`51`、`net-express/` の `nx51ws03`、`nx51wp2`、`nx51wp02`、`nx60`、`nx60ws01`、`server-express/` の `sx51wp2`、`sx60`、`sx60ws1`、および Studio Enterprise Edition 6.0、Mainframe Express 3.0 と 3.1、Visual COBOL 2010、R1、1.0 のフォルダーで 404。supportline.microfocus.com は応答しません。
- **日立 COBOL2002 言語 標準仕様編。** 日立の一覧では HTML ヘルプまたは CD-ROM マニュアルで、リンクはありません。Google で見つかる PDF は、これに触れている別のマニュアルです。
- **NetCOBOL V13 COBOL文法書。** 製品の媒体にだけあります（`cobrxl.pdf`、`cobwr32.pdf`）。
- **Enterprise COBOL 5.1.0。** IBM の文書ライブラリーのページに 5.2 より古い版はありません。`SS6SG3_5.1.1`、`SS6SG3_5.1.0`、`SS6SG3_5.1` の下の `lrmvs.pdf` は 404。

比べていないもの：ILE COBOL 7.5 と 7.3。

<a id="change-of-a-deleted-record"></a>

## 別のファイルが削除したレコードに対する順アクセスの REWRITE と DELETE（2026-12-26）

直前の `READ` が成功し、その後で別のファイル結合子がレコードを削除した場合の状態を述べたマニュアルはありません。そのため、GnuCOBOL 以外のすべての方言について点 `UFI028` とし、GnuCOBOL については `UFI030` としています。

- ISO/IEC FCD 1989（2010 年）：9.1.13 では、そのファイルに対する直前の文が成功した `READ` でないときが 43、ないレコードへの乱アクセスが 23 です。14.9.9.3（`DELETE`）の一般規則 2 と 14.9.33.3（`REWRITE`）の一般規則 4 は、`READ` の成功だけを求めています。
- IBM：Enterprise COBOL 6.4 Language Reference（SC27-8713-03）の表 34、300-302 ページと、`DELETE`、332 ページ。ILE COBOL 7.3（SC09-2539-09）の 586 ページ。どちらも同じ 2 つの場合です。
- Micro Focus：HRLHLHPDFB07（`REWRITE`）、HRLHLHPDF80B（`DELETE`）、HRLHLPDF613U906 と HRLHLPDF613U908（状態）。43 は上と同じで、23 は「キーで識別されるレコード」についてのものです。Object COBOL 4.1 の fhexfh は、削除済みのレコードをアドレスで変更すると「通常は失敗する」とだけ述べています。
- 近い資料が 2 つ、同じ場合について述べていますが、ファイル状態ではなく、互いに一致もしません。
  - Object COBOL 4.1 の fhutil（ファイルハンドラーのユーティリティ）：レコードを読んでいないか、「現在のレコードが削除された」ときは ENOCURR（現在のレコードがない）です。これは 43 に傾きます。
  - CICS TS 5.2（SC34-7267、152、445、550 ページ）：更新のために読んだレコードがその後削除されたとき、`REWRITE` と `DELETE` は NOTFND です。これは 23 に傾きます。
- GnuCOBOL：OpenCOBOL 1.1 Programmers Guide の `DELETE`（6.13、6-41 ページ）は、前の `READ` がレコードを決め、順アクセスではレコードがない場合は「ありえない」としています。`REWRITE`（6.36、6-77 ページ）は、その場合の状態を挙げていません。GnuCOBOL Manual 3.2-dev にはこれらの文の説明がありません。
- Linux の `cobc` 3.2 での実測。1 つの相対ファイルを 2 つの名前で `I-O` で開いた場合、`SHARING` の有無にかかわらず、`REWRITE` と `DELETE` は 00 を返し、何も書かず、レコードは削除されたままです。
- ウェブ、英語、日本語、中国語：
  - Yahoo! JAPAN：相対ファイルの入門、レコードの削除に関する IBM のページ、富士通のマニュアル。題名と抜粋には、別のファイルが削除したレコードについて述べたものはありません。
  - Bing、Google、DuckDuckGo：これらの文に関する IBM と日立のページ、状態の一覧、入門記事で、上の 2 つの場合だけです。その間に削除されたレコードについて述べたものはありません。
  - amc.rocketsoftware.co.jp（Google から）：Server Express 4.0 の fhscod（43、9/143、RT195 は `READ` がない場合）と、Enterprise Developer 2.3 Update 1 の "Cross Reference of File Status Setting"。後者にこのような試験はありません。

## Micro Focus：メソッドの見出しの括弧の中の渡し方

問い：`METHOD-ID m (REFERENCE A AS STRING B AS STRING)` で、B も BY REFERENCE か。

決まらない。グラフの ID は、それぞれの渡し方を自分のパラメーターだけのものとする（[プログラムの名前](../ai/graph-export/README.md#プログラムの名前)）。ほかにこれに依存するものはない。

- 自分のパラメーターだけに効く："Each parameter must specify a parameter passing mode before it, otherwise passing mode defaults to by VALUE"（Method Signature、Visual COBOL 12.0 の 7q~YZ3dnYR3rTZvKOxVlJA。Enterprise Developer 2.2 Update 1 からの GUID-6B8BB4BF）。
- 次まで続く："Parameters are passed by reference by default, except where the previous parameter in the method signature is not a reference parameter. In this case, the keyword REFERENCE is required"（同じページの REFERENCE パラメーターの説明。どの見出しかは書いていない）。
- 渡し方が続く例は手続き部の見出し（同じページ）。
- 調べた場所：`reference/micro-focus` のすべての HTML ページ。括弧の中で REFERENCE または OUTPUT のパラメーターがほかと並ぶ例、`(x as binary-long, output y as binary-long)` と `(x as binary-long, reference y as binary-long, output z as binary-long)`（GUID-B48C9F31）は、毎回渡し方を書いている。ウェブは検索していない。

<a id="rm-cobol-file-formats"></a>

## RM/COBOL：データ ファイルの形式

問い：RM/COBOL の順ファイル、行順ファイル、相対ファイル、索引ファイルのバイト配置を、RM/COBOL の各版のマニュアル、Micro Focus と Rocket のページ、ナレッジ ベース、他人の公開ツールや記述の中で探す。結果：Micro Focus のページでは、`DIALECT"RM"` のもので RM 形式なのは、`extfh.cfg` に `INTEROP=RM` を設定しない限り索引ファイルだけである。索引ファイルのバージョン 0 と 2 を説明するのは第三者のみで（マニュアルの計算と一致する）、バージョン 3 と 4 は見つからなかった。固定 2 進順ファイルと行順ファイルはマニュアルにあり、可変長順ファイルと相対ファイルは一部だけである。Micro Focus のページに RM を扱う変換ツールはない。現時点では wotsit.org と rm-decode を根拠にしない。

- `reference/rm-cobol/`：7.5 から 12 までの各ユーザー ガイド、12.20 ユーザー ガイドと CodeBridge ガイド、および補遺：大きさと用語（第 8 章。rmmapinx、recover1）、配置はない。12.20 ユーザー ガイド（docs-be.rocketsoftware.com、2025 年 10 月）：同じ内容と Visual COBOL との相互運用。12.20 CodeBridge ガイド：語で検索しただけで、ファイル形式はない。
- `reference/micro-focus/`、docs.rocketsoftware.com、amc.rocketsoftware.co.jp（ED 2.3 U1、VC 5.0、8.0、11.0）：上記のページと VC 5.0、8.0、11.0 の RM/COBOL のページ（`sources.tsv`）、配置はない。`VC230U2` のフォルダーは 10 ページとも 404 だった（名前は `VC23U2/Eclipse`。再試行していない）。
- ACUCOBOL-GT 8.1.3 と extend 9.2.5（web.archive.org。extend 9.2.5 の RM/COBOL ファイル変換のページは `reference/acucobol/acucobol-gt-9.2.5/rm-cobol/`）：変換、配置はない。`reference/` の Fujitsu のマニュアル：`RMKF` はない。GnuCOBOL マニュアル：`COB_VARSEQ_FORMAT` 0-3、RM という名前はない。
- wotsit.org（web.archive.org、1999）：`rm-cobol.zip`、索引ファイルの配置。ライセンスがなく、引用だけにして根拠にしない。
- liant.com（web.archive.org）：FAQ datafiles と fileversions、Conversion Guide、guide 7.0 for Windows、rmcobv7.pdf、1996 年と 1999 年のニュースレター（語で検索）：配置はない。無断転載を禁じる表示があり、引用だけにする。rminfo.pdf と q498_news.pdf は取得できなかった。
- Tek-Tips（web.archive.org。生きたサイトはブラウザー チェックがある）：791856 と 898701（Liant の Tom Morrison：可変長レコードの前後に 4 バイトの長さ）、1829121（ヘッダー、ダンプ）。利用条件が不明なので引用だけにする。30395 と 630417 はアーカイブにない。
- comp.lang.cobol：d71wioRLM_w、v9uGyYCMvvA、8qAhy2lHaUk、2jFZDjNuo_k：「proprietary」（Liant、1996）。`RMKF` は Fujitsu のものでもある。引用だけにする。
- janes.demon.co.uk、rm-decode（1998）：GPL-2。ソースは読まず、保存もしない。
- archive.org、題名だけ：RM/COBOL-85 5.24 のユーザー ガイドと本 3 冊。開いていない。bitsavers の索引：RM/COBOL はない。
- WebSearch、英語と日本語で約 19 回の検索：上記のヒット。Yahoo! JAPAN で 1 回：GUID-54FA2946。ブラウザーでの Bing、8 回（中国語 1 回、日本語 1 回）：役立つものはない。
- **応答がなく、検索しなかったもの：** Google（429）、DuckDuckGo（8 回、結果を表示せず。おそらくブロック）、SourceForge（403）、grep.app と Reddit（人間の確認）、narkive（503）、microfocus.com（444、Access Denied）、supportline（応答なし）、jrecord のページ（403）。
- GitHub、リポジトリ検索 10 回：RM ファイルを読むプログラムは見えなかった。すべてのヒットは見ていない。gchiesa/php-mfcobol は GPL-2 で、開いていない。
- 見ていないもの：Experts-Exchange。Relativity、Open File Manager、Parkway、Easysoft、Data Junction、FlexGen、Veryant のマニュアル（よくある語でウェブ検索 1 回、ヒットなし）。
