# 查找记录

[English](../../evidence/README.md) · 简体中文 · [日本語](../../ja/evidence/README.md)

在哪里查找过手册和页面，以及每处的结果。

相关：[compatibility](../dialects/compatibility/README.md) · [compatibility-notes](../dialects/compatibility-notes/README.md) · [文档目录](../README.md#文档目录)

文档中说某个页面或手册找不到时，这个文件保存查找的记录：查过的文件夹、镜像和 URL，它们的回应，以及查找的时间。结论在 [compatibility.md](../dialects/compatibility/README.md) 和 [compatibility-notes.md](../dialects/compatibility-notes/README.md) 中；这里的每一节都由它所属的段落链接过来。

- [查找记录：Micro Focus](micro-focus.md)

<a id="hitachi-functions"></a>

## Hitachi：標準仕様編和函数名

没有找到《COBOL2002 言語 標準仕様編》，也没有手册提到列出的以外的函数。结论：[compatibility.md](../dialects/compatibility/execution.md#执行程序)，`HITACHI` 的函数。

为找標準仕様編查过的地方（2026-12-17）：

- itpfdoc.hitachi.co.jp 上 3021-3-604（版次 -00 到 -70）、3020-3-D44（版次 A0 到 Z0 和 10 到 60）和 4010-1J-804（-10 到 -30）的 PDF，都没有。
- ユーザーズガイド（3020-3-D62）和使用の手引（3000-3-D08、3021-3-602-30 和 -40）中关于函数的页面。
- NDL Search，只有《COBOL2002解説》；CiNii Books，没有。

为找函数名再查过的地方（2026-12-18）：

- 使用の手引 手引編 3021-3-602-50。
- itpfdoc.hitachi.co.jp 上的 HTML 手册，使用の手引 操作編（3021-3-603-40）、操作ガイド（3021-3-601-60）和 Cosminexus連携機能ガイド（3021-3-606-50）的全部页面。
- 3021-3-604（-00 到 -80）和 3020-3-D44 的 HTML 版，都没有。
- 日立关于 ISO 标准的页面（`function_iso.html`），只提到 2014 的 `TRIM`。
- 它们没有提到上面以外的函数。

又查了一次（2026-12-18）：

- 这里的拡張仕様編旧版（3020-3-D45-Q0，对应 01-02 至 03-05，以及 3021-3-605-40 和 -50）和使用の手引 3021-3-602-30 的全部文字：没有别的名称（25.5.5 中的 `NCHARPOS` 是数据项）。

<a id="hitachi-opentp1"></a>

## 日立：OpenTP1 的 CALL 接口

**找到于 2026-12-21。**OpenTP1 Version 7 的 COBOL 参考手册及其 TCP/IP 协议手册描述了每个调用，所需内容没有缺失。结论：[input.md](../using/input/README.md#opentp1)。

- `reference/hitachi/` 中没有 OpenTP1 手册，只有 COBOL2002 的语言手册和使用指南。
- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編，3000-3-D55-A0（2024 年 4 月，TP1/Server Base 07-60）：HTML 页面 PCBL0001 至 PCBL0216，位于 <https://itpfdoc.hitachi.co.jp/manuals/3000/30003D55A0/>，同处有 PDF `A03D55A0.PDF`，本地保存为 `reference/hitachi/3000-3-d55-a0.pdf`（SHA-256 89d458db0a52a0ea8df45f7d03876f7cf85890433d18dbd2b3209e0b562c58d5）。
- 同一网站上的旧版：3000-3-D55-90（2023 年 7 月，`30003D5590/A03D5590.PDF`）、3000-3-D55-50（`30003D5550/c3D5550.PDF`），以及 2010 年的英文版 3000-3-D55-30(E)（`30003D5530e/PCBL0001.HTM`）。引用的是最新的日文版。
- COBOL 参考手册把 `CBLDCMCF` 的 `SEND`、`REPLY`、`SENDRECV`、`SENDSYNC`、`RECVSYNC` 和 `RESEND` 的格式指向协议手册（PCBL0088）。找到了：OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編，3000-3-D70-50（2024 年 4 月），HTML TCPI0001 至 TCPI0217，位于 <https://itpfdoc.hitachi.co.jp/manuals/3000/30003D7050/>，PDF `A03D7050.PDF`，本地保存为 `reference/hitachi/3000-3-d70-50.pdf`（SHA-256 e5f56a08144f69a45bd916540ef7e9ebae1494683a53612d17628472c954cbec）。AIX 版是 `30003D7020/c3D7020.PDF`。
- 没有下载的，因为只有使用这些协议的程序才需要：OSI TP 等其他协议的手册，以及含用户服务定义语法的 OpenTP1 システム定義（改由描述指出每个服务的程序）。

<a id="hitachi-opentp1-points"></a>

## 日立 OpenTP1：没有状态码的规则（T0589，2026-12-26）

**没有定论。**页面为程序规定了规则，却没有给出违反时的状态码。查到的资料都没有说明 OpenTP1 这时会怎么做。它们是 `UTP001` 到 `UTP005` 这几个点（[已登记的点](../unspecified-behaviour.md#已登记的点)）。

- COBOL 参考手册 3000-3-D55-A0：
  - `UTP001`：`CBLDCRPC('OPEN    ')` 先于其他所有程序，每个进程一次（PCBL0124）。`CALL`（00302，PCBL0114）和 `CBLDCLOG`（01901，PCBL0073）有针对未调用 `OPEN` 的状态码，却没有针对 `OPEN` 失败的；`CBLDCTRN`、`CBLDCLCK` 和 `CBLDCADM` 的页面没有。`OPEN` 失败之后，程序仍要调用 `CLOSE`（PCBL0115）。
  - `UTP002`：`CLOSE` 之后不能再使用这些程序，也不能再调用 `OPEN`（PCBL0115）。
  - `UTP003`：开始事务的 UAP 要有事务属性（PCBL0139）。00905 说的是错误的上下文和无日志文件模式，没有提到缺少该属性。システム定義说 `atomic_update=N` 时不能使用事务服务的函数（3000-3-D52-D0 的 DEFI0138），没有说它们返回什么。
  - `UTP004`：每个页面只给出一种 `USING` 形式，没有页面说明参数个数不同时怎样。
  - `UTP005`：不要改变数据名的位数，否则程序可能不能正常工作，“正常に動作しないことがあります”（PCBL0027）。
- 同一网站上的 3000-3-D55-B0 版（版权 2026 年）：PCBL0027、0034、0069 至 0071、0073、0114、0115、0124、0139、0140 和 0142 各页文字相同。
- プログラム作成リファレンス C言語編 3000-3-D54-A0：`dc_rpc_close`（PRGC0125）和 `dc_rpc_open`（PRGC0135）规定了同样的规则，没有给出违反时的返回值。英文版 3000-3-D54-30(E) 的 PRGC0135 和 `dc_trn_begin`（PRGC0153）也一样。
- プログラム作成の手引 3000-3-D51-A0，PROG0020 至 PROG0120 页：要求指定事务属性（PROG0061）和报告启动完成（PROG0069），没有说明否则会怎样。PROG0043 的 2.1.11 (1)(b) 说明链式 RPC 怎样结束，PCBL0114 的 00367 需要它。
- 解説 3000-3-D50-D0，DESC0040 至 DESC0070 页：DESC0051 要求该属性，再没有别的。
- システム定義：`atomic_update` 按服务组设定（3000-3-D52-D0 的 DEFI0138），没有设定时是 `Y`（3000-3-D52-C0 的 DEFI0133）。

网上查找，2026-12-26：

- Yahoo! JAPAN，用日文、英文和中文："OpenTP1 CBLDCRPC OPEN 呼び出す前 CBLDCTRN BEGIN エラー"、"OpenTP1 dc_trn_begin atomic_update N トランザクション属性でない UAP エラーリターン"、"OpenTP1 Programming Reference COBOL CBLDCRPC \"number of digits\" data name CBLDCTRN transaction attribute"、"OpenTP1 COBOL 日立 事务 CBLDCRPC 调用 错误"。命中的是上面这些页面，以及 tmphero.org 上日立手册的 PDF 副本：COBOL 参考手册 3000-3-D55-60 和 C 参考手册 3000-3-D54-60，是规则相同的旧版；使用の手引 Windows編 3000-3-D64-20 的文字层无法读取，所以没有在其中查找。
- Google：`/sorry/`，HTTP 429。DuckDuckGo：验证码。都没有绕过。
- Bing：结果与检索词无关。

<a id="hitachi-opentp1-spp-points"></a>

## 日立 OpenTP1：SPP 的服务程序（T0607，2026-12-26）

**没有定论。**服务程序违反其页面时，或页面没有说明时会怎样，查到的页面都没有给出结果。它们是 `UTP006` 到 `UTP011` 这几个点（[已登记的点](../unspecified-behaviour.md#已登记的点)）。

- COBOL 参考手册 3000-3-D55-A0 和 -B0（文字相同）：
  - `UTP006`：不要使用离开程序处理的语句，使用后 UAP 的动作不予保证（PCBL0030）。PCBL0129 把这样的语句列为 `MAINLOOP` 不返回而进程结束的原因之一，没有说客户端得到什么。服务方异常终止时的状态码（00307、00314、00378；PCBL0114，(3) 和 (7)）不能使它有定论：没有页面说进程在这样的语句处异常终止，只说动作不予保证。
  - `UTP007`：服务程序不能调用 `OPEN`、`COMPLETE`、`MAINLOOP` 和 `CLOSE`（PCBL0030）。它们的页面（PCBL0124、0034、0129、0115）没有相应的状态码。
  - `UTP008`：PCBL0030 只给出一种形式，即四个数据区，没有说到别的。
  - `UTP009`：超出长度使用输入时动作不予保证，进程可能结束；应答长度应不大于客户端的长度；无应答的 RPC 中不能使用 C 和 D（PCBL0030）。没有页面说明否则会怎样：进程可能异常终止，客户端得到 PCBL0114 (3) 的状态码，也可能用那里的内容继续。只是长度大于客户端的长度而没有写到那里时，客户端有状态码（00309、00326；PCBL0114），照此执行。
  - `UTP010`：没有页面说明服务程序得到应答区时其中有什么。
  - `UTP011`：自己建立事务的服务程序要调用 `BEGIN` 和结束事务的程序（PCBL0030）。没有页面说明在那里没有结束的事务会怎样，也没有说明事务中的 `MAINLOOP`（PCBL0129、PCBL0139 至 PCBL0145）。
- 异常终止的服务程序对客户端有状态码，所以不是一个点：00307，`watch_time` 为无限时 00314（PCBL0114，(3)），`rpc_extend_function` 为 00000001 时 00378（PCBL0114，(7)），无应答的 RPC 则没有客户端能看到的东西。运行在那里结束，并指出失败的位置，与 COBOL 程序的失败使运行结束一样。
- C言語編 3000-3-D54-A0 和 -B0：PRGC0029（服务函数）说使用 `dc_rpc_open`、`dc_rpc_close`、`dc_rpc_mainloop` 和 `exit()` 时动作不予保证，其余与 PCBL0030 相同；PRGC0134 与 PCBL0129 相同。PRGC0153 和 PRGC0248：再没有别的。
- プログラム作成の手引 3000-3-D51-A0：PROG0014、0034、0036、0037、0043、0044、0051、0059 至 0063、0066、0069 和 0112。它们说明哪些服务共用一个进程（PROG0043、0044、0062、0063），没有说到这些点。
- システム定義 3000-3-D52-C0、-D0 和 -E0（2026 年 1 月）：没有设定时 `parallel_count` 是 1（DEFI0133），一个服务名对应一个入口点（DEFI0138）；三个版本相同。DEFI0080 和 DEFI0121：没有。

网上查找，2026-12-26：

- Yahoo! JAPAN，用日文、英文和中文："OpenTP1 SPP サービスプログラム STOP RUN 動作 保証しません"、"OpenTP1 サービスプログラム 同期点 取得しないで リターン CBLDCTRN BEGIN"、"OpenTP1 サービス関数 out_len 応答格納領域 初期値 超えて書き込み"、"OpenTP1 CBLDCRSV MAINLOOP transaction service program EXIT PROGRAM"、"OpenTP1 dc_rpc_mainloop service function exit dc_trn_begin without commit return"、"OpenTP1 日立 服务程序 CBLDCRSV MAINLOOP 事务 未提交 返回"。命中的是上面这些页面、tmphero.org 和 manualzz.com 上旧版的 PDF，以及日立 FAQ 的目录，其中没有相关内容。
- Google：只有要求启用 JavaScript 的页面。DuckDuckGo：验证码，没有绕过。
- Bing：结果与检索词无关。

<a id="hitachi-opentp1-file-points"></a>

## 日立 OpenTP1：DAM 文件和 TAM 表（T0609，2026-12-26）

**没有定论。** `CBLDCDAM` 和 `CBLDCTAM` 的页面以及手引说明了锁、调用顺序和状态码，但没有说明下面这些情况。它们是 `UTP012` 与 `UTP023` 之间的点（[已登记的点](../unspecified-behaviour.md#已登记的点)）。

- COBOL 参考 3000-3-D55-A0 和 -B0（文字相同），PCBL0038 至 PCBL0048 和 PCBL0132 至 PCBL0137：
  - `UTP012`、`UTP013`：页面说明了应设定的值；文件名与描述符不符，以及其他那些值，都没有状态码。
  - `UTP019`：每页有两组请求码，分别用于 32767 字节以下和以上的记录，用错时没有状态码。
- プログラム作成の手引 3000-3-D51-A0：
  - `UTP017`：不加锁的 READ 可能读到正在更新的块，取决于事务的状态（PCBL0043、PROG0146）。
  - `UTP020`：没有表锁的表中，被删除记录的位置在提交之前不空出（PROG0156）；有表锁的表没有说明（PROG0155）。
  - `UTP021`：全局事务的所有 RPC 都必须是同步的（PROG0151）。
  - `UTP022`：根以外的分支 `U-ROLL` 之后仍在事务中（PCBL0145）；它的锁和改动如何，没有说明。
- システム定義 3000-3-D52-E0，DEFI0104：`dam_update_block` 是为更新读入和写出的块数之和，例子中都是不同的块（表 3-9）。同一块是否计两次没有说（`UTP015`）。`dam_ex_refer_read=stay` 时，加锁参照读入的块也计入；运行按默认的 `none`。
- 解説 3000-3-D50-D0 的 4.4.2（DESC0135）和 運用と操作 3000-3-D53-C0 的 `tamcre`（OPER0586）：哈希表按 OpenTP1 的函数排列，函数有两个，哈希相同的记录放在链表中；树按键的“大小”。没有给出函数（`UTP018`），也没有说字节有无符号（`UTP023`）。
- C言語編 3000-3-D54-B0 的 `dc_dam_` 和 `dc_tam_` 函数：再没有别的。

**页面已有定论的：**

- STAT 的 H、I、J 或 K 不是空格时得 01612（`UTP014`，已撤销）。PCBL0046 中该代码的说明是“OpenTP1から値が返されるデータ名に設定した値が間違っているか，空白が設定されていません”：值有误和没有设定空格是同一个代码。F 和 G 是数字，不检查。
- 先为更新、再为参照 READ 之后，REWT 得 01605，WRIT 可以执行（`UTP016`，已撤销）。表 4-1 和 4-3（PROG0143、PROG0147）以“前回呼び出した関数”即对该块的上一次调用为准，并有加锁和不加锁的参照 READ 的行。
- 对树形表使用 FNXR、FNXU、VNXR 和 VNXU 得 01729。PCBL0134 在这里自相矛盾：
  - 它的表 2-3 中，树形表的 NEXT 检索是错误，而请求码列表中这些码写的是“（ハッシュ，ツリー）”；
  - 手引只对哈希表说到 NEXT 检索（PROG0153），C 参考 3000-3-D54-A0 的 `dc_tam_read` 也是“DCTAM_NEXTSRC…（ハッシュ）”。这里按表执行。

网上查找，2026-12-26：

- Yahoo! JAPAN，用日文、英文和中文："OpenTP1 TAM ハッシュ形式 先頭検索 NEXT検索 レコードの順序"、"OpenTP1 dam_update_block 01648 01613 ブロック数"、"OpenTP1 CBLDCDAM READ 更新目的 参照目的 REWT 01605"、"OpenTP1 CBLDCDAM STAT 01612 空白"、"OpenTP1 CBLDCTAM 01763 空きレコード 削除 コミット"、"OpenTP1 トランザクションブランチ U-ROLL DAM 排他 解放"、"OpenTP1 TAM 非応答型RPC 保証"、"OpenTP1 TAM ツリー形式 キー値 大小 比較 符号"、"OpenTP1 dc_tam_read hash next search order of records"、"OpenTP1 TAM 表 哈希 记录 顺序"。命中的是上面这些页面、它们的旧版（3000-3-D51-50、3000-3-D52-B0、3000-3-D55-50 和 -80；已打开，内容相同），以及 tmphero.org 上旧版的 PDF。
- Bing："OpenTP1 CBLDCTAM FNXR NEXT検索 ハッシュ形式 順序"。只有产品概述，没有这些点。
- Google：验证码（状态 429）。DuckDuckGo：验证码。都没有绕过。

<a id="hitachi-opentp1-xatmi-points"></a>

## 日立 OpenTP1：XATMI 和 TX

**没有定论。** XATMI 和 TX 的页面禁止某些调用却没有给出状态，对某些应答也没有说明。它们是 `UTP024` 至 `UTP029` 各点（[已登记的点](../unspecified-behaviour.md#已登记的点)）。

- COBOL 参考 3000-3-D55-A0 和 -B0，PCBL0017、PCBL0163 至 PCBL0188、PCBL0206、PCBL0207 和 PCBL0215：
  - `UTP024`：TX 有七个页面说不能与 `CBLDCTRN` 并用，`TXCLOSE` 和 `TXINFORM` 的页面没有说。手引对 TX 的调用整体禁止并用（见下）。没有对应的状态。
  - `UTP025`：表 4-2 不允许事务中的 `TXOPEN`（PCBL0163），而它的页面允许重复调用（PCBL0184）。
  - `UTP026`：X_OCTET 的 `LEN` 不可设为 0（PCBL0168、PCBL0174），而 `void` 的服务可以这样调用（PCBL0017）。
  - `UTP027`：附录 A.3 把 `TPSVCSTART` 和 `TPRETURN` 也列为 `CBLDCRPC` 的服务程序可用（PCBL0215）；按表 4-2，`TPRETURN` 只用于 XATMI 的服务程序。
  - `UTP028`：不可在服务程序所调用的程序中调用 `TPRETURN`（PCBL0174）。
  - `UTP029`：`TPEOTYPE` 用于别的类型的应答；没有数据的应答没有类型，带 `TPFAIL` 时又该是另一个状态（PCBL0168）。
- プログラム作成の手引 3000-3-D51-A0：OpenTP1 的事务控制调用与 TX 的调用不可并用，只能用其中一种（5.2.3，PROG0197；`UTP024`），而表 5-6 把九个调用都列为 TX 的调用。`tpreturn()` 之后的任何处理，其动作不予保证（5.1.7，PROG0192；`UTP028`）。`dc_rpc_call` 所调用的 UAP 可以调用 `tpcall()`（PROG0190）。
- システム定義 3000-3-D52-E0 和 -D0：`server_type` 为 "betran" 的服务器，其服务函数不能使用 XATMI 的函数（DEFI0138）。
- C言語編 3000-3-D54-B0 的 `tpcall`（PRGC0174）、`tpacall`（PRGC0171）、`tpreturn`（PRGC0182）、`tpsend`（PRGC0183）和 `tx_open`：规则相同，没有给出违反时的结果。英文版 COBOL 参考 3000-3-D55-30(E)：关于 `LEN` 的规则相同。
- X/Open：The TX Specification（C504），其表 7-1 允许事务中的 `tx_open`；以及 The XATMI Specification（C506）；都在 pubs.opengroup.org（9694999599 和 9694999399）。它们是上述页面所翻译的原文，对这些点没有回答。两者不在 `reference/` 中。

**页面说法不一，但已有定论的：**

- 事务属性。表 4-2 的注 4 要求调用 `TXBEGIN`、`TXCOMMIT`、`TXROLLBACK` 或各设定调用的 UAP 指定 `atomic_update=Y`（PCBL0163）。手引说，调用了 `TXOPEN` 就可以开始事务，与 `atomic_update` 的指定无关（5.2.2，PROG0196）。这里按手引，因为它把有 `TXOPEN` 和没有 `TXOPEN` 的情况分开说明。
- 指定 `TPNOTRAN`，而类型是服务不接受的。`TPCALL` 的注 4 使事务只能回滚，没有例外（PCBL0168）。`TPNOTRAN` 的说明是，已启动的服务失败时不影响事务；这里没有启动任何服务。所以按注 4。
- 使用 XATMI 时，`trn_expiration_time` 必须是 0 以外的值（5.1.5，PROG0190），虽然该操作数可以是 0。有 `xatmi-services` 的描述中不能写 0。

网上查找，2026-12-27：

- Yahoo! JAPAN："OpenTP1 tx_open トランザクション内 dc_trn_begin 併用 エラー"、"OpenTP1 CBLDCTRN TXBEGIN 併用できません 動作"、"OpenTP1 tpcall X_OCTET 長さ 0 TPEINVAL"、"OpenTP1 TPRETURN サブプログラム 呼び出し TPSVCSTART betran"、"OpenTP1 tpreturn 後の処理 保証しません サービス関数 xatmi_cbl"、"OpenTP1 tpcall TPNOCHANGE TPEOTYPE 応答 データ部なし"、"OpenTP1 XATMI COBOL TPCALL TPRETURN TPSVCSTART example"、"XATMI tpcall TPNOCHANGE NULL reply TPEOTYPE"、"OpenTP1 tx_open tx_begin dc_trn_begin 日立 事务 混用 错误"。
- Google、DuckDuckGo 和 Bing："OpenTP1 XATMI tpreturn TPSVCSTART betran server_type"。
- 命中的是上面这些页面、tmphero.org、manualzz.com 和 scribd.com 上旧版的 PDF，以及其他产品（Tuxedo、Enduro/X、Fuxedo）的页面。没有一个解决这些点。

<a id="hitachi-opentp1-mcf-points"></a>

## 日立 OpenTP1：TP1/NET/TCP/IP 上的 CBLDCMCF

**未定论。** TP1/NET/TCP/IP 上的 `CBLDCMCF` 有些页面要求程序设置数据值，却没有为其他值给出状态码；`OPEN`、`MAINLOOP` 和 `CLOSE` 的调用顺序也没有状态码；`PCBL0030` 和 `PCBL0031` 禁止服务程序中的一些调用，也没有状态码。这些是点 `UTP006`、`UTP007`、`UTP008`、`UTP030` 和 `UTP031`（[已登记的点](../unspecified-behaviour.md#registered-points)）。

- COBOL 语言编 3000-3-D55-A0 和 -B0，PCBL0031、PCBL0077、PCBL0078、PCBL0081、PCBL0082、PCBL0096 和 PCBL0097：
  - `UTP030`：`CBLDCMCF('CLOSE   ')` 由主程序在 `OPEN` 之后调用一次（PCBL0077），`MAINLOOP` 调用一次（PCBL0081），`OPEN` 调用一次（PCBL0082）。其他顺序或第二次调用没有状态码。
  - `UTP031`：`CLOSE` 的数据名 C 为 0（PCBL0077），`COMMIT` 的数据名 C 为 LOW-VALUE（PCBL0078），`TEMPGET` 和 `TEMPPUT` 的数据名 M7 为 `'1'` 或 `'2'`（PCBL0096、PCBL0097）；这些页面的状态表只列出其他数据名，没有给出这些值对应的状态码。RECEIVE、SEND、REPLY、TEMPGET 和 TEMPPUT 页面要求为空格或 0 的其他数据名（TCPI0069、TCPI0071、TCPI0073），以及 TEMPPUT 不为 0 的 G，也属于 `UTP031`。
  - `PROG0112`（2）：MHP 的服务函数不能调用事务控制函数（CBLDCTRN）；违反时没有状态码，归入 `UTP007`。
- `PCBL0031`：MHP 的服务程序没有数据区，不能调用 `CBLDCRPC` 的 OPEN、CLOSE，`CBLDCADM` 的 COMPLETE，`CBLDCRSV` 的 MAINLOOP，或 `CBLDCMCF` 的 OPEN、CLOSE、MAINLOOP（`UTP006`、`UTP007`、`UTP008`）；违反时没有状态码，页面也没有规定任何参数。
- プロトコル TP1/NET/TCP/IP編 3000-3-D70-50，TCPI0068 至 TCPI0086：调用的形式及其状态码；上述规则没有对应的状态码。
- 网络搜索，2026-12-28：
  - Yahoo! JAPAN："OpenTP1 CBLDCMCF MAINLOOP 2回以上 エラー"、"OpenTP1 CBLDCMCF CLOSE データ名C"、"OpenTP1 CBLDCMCF TEMPGET M7"。结果是 itpfdoc.hitachi.co.jp 上的上述页面，它们没有给出别的状态码；没有其他来源给出答案。

<a id="invalid-zoned-search-terms"></a>

## IBM 和 Micro Focus：字符不是数字的数

2026-12-17 在网上查找 IBM 和 Micro Focus 如何处理这类数时用的检索词。找到的内容：[compatibility.md](../dialects/compatibility/execution.md#字符不是数字的数)。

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

## IBM：READ 之后记录区的其余部分

`READ` 读到比记录区短的记录后，记录区其余字节的内容，IBM 的手册和支持页面都没有给出。凡提到的都说是未定义（undefined），从 1983 年的 OS/VS COBOL 到 Enterprise COBOL 6.4 都一样，所以 `run.files.rest-of-area = "undefined"` 保持不变。检索于 2026-12-22（T0107）。

决定：使用这些字节的程序继续拒绝。用户在扩大检索和检查下面 14 个 NIST 程序之后，于 2026-12-22 作出这一决定；这些程序中没有一个让这些字节决定 PASS 或 FAIL。

- ANSI X3.23-1985，READ 通用规则 13（p. VII-47）。
- ISO/IEC FCD 1989:2001，B.2 第 39 项（p. 701），以及 ISO/IEC CD 1.2 1989:20xx（2009），A.2 第 42 项（p. 728）：明确未定义。

手册原文（各版 Language Reference 的 READ 中都是同一句）：

| 手册 | 页 | 原文 |
| --- | --- | --- |
| IBM VS COBOL for OS/VS，GC26-3857-3（1983） | p. 148 | "only those data items within the range of the current record are replaced; data items stored beyond that range are undefined" |
| COBOL for VSE/ESA 1.1 Language Reference，SC26-8073-02 | p. 295 | 同上 |
| COBOL for OS/390 & VM 2.2 Language Reference，SC26-9046-04 | p. 344 | 同上 |
| Enterprise COBOL 3.2，SC27-1408-01；3.4，SC27-1408-03；4.1，SC23-8528-00；4.2，SC23-8528-01 | pp. 351、402、415、424 | 同上（"Multiple record processing"） |
| Enterprise COBOL 5.2、6.1、6.2、6.3 | pp. 404、359、379、401 | 同上，另有 "When a shorter record is read, the content of the remaining record area is undefined" |
| Enterprise COBOL 6.4，SC27-8713-03 | p. 426 | 同上，并有最后 10 个字节为 "?" 的例子："The "?" characters are undefined characters in input area" |
| Enterprise COBOL 6.4，SC27-8713-03 | p. 429，"READ statement notes" | "the portion of the record area that is to the right of the last valid character read is undefined"；READ 失败后 "the contents of the associated record area ... are undefined" |
| COBOL/400 V3R0M5 Reference；ILE COBOL 7.3 Language Reference，SC09-2539-09 | pp. 328、384 | 与 OS/VS COBOL 相同 |

说法一致的其他 IBM 资料：

- Enterprise COBOL 6.4 Programming Guide，SC27-8714-03，"VLR"（p. 423）：同一句；在 VLR(STANDARD) 下程序 "can add code to test for FS=04 to avoid accessing undefined data in a record"。
- 同一手册 "Optimizing buffer and device space"（p. 10）：文件不是 EXTERNAL、不在 SAME RECORD AREA 中、也没有用 AWO 编译时，"the data in the record area is not guaranteed to be accessible by the program (storage undefined)"。
- Enterprise COBOL 6.4 Migration Guide，GC27-8715-03，"Variable length records - wrong length READ"（p. 204）：引用 1985 年标准（"the portion of the record area which is to the right of the last valid character read is undefined"），并说 VS COBOL II、COBOL/370 和 COBOL for MVS & VM 实现了这一逻辑（状态 04），装了某些 APAR 修正的除外。
- 技术说明 swg21242182 "ABEND0C4 When MOVING Fixed Area from FD After READ of Variable-Length Record"（Enterprise COBOL 3.4 到 4.2、COBOL for OS/390 & VM、COBOL for VSE/ESA）：公开的只有摘要，其余要 IBM 登录。
- 技术说明 swg21515326 "Excess CPU Usage When Using READ ... INTO on Variable-Block (VB) QSAM Files"：`READ ... INTO` 把读到的记录 "from the file buffer to the work area. Then the remainder of the work area is padded with blanks"。这说的是 INTO 的数据项而不是记录区，与 Cobaltite 的做法一致。
- 唯一的例外是行顺序文件，填空格（Programming Guide 6.4 第 11 章 "Reading records from line-sequential files"；规则中已有）。

检索无结果：

- `reference/ibm`：全部 Language Reference 与 Programming Guide（4.2 到 6.4）、6.4 Migration Guide、COBOL/400 和 ILE COBOL：只有 "undefined"。
- publibfp.dhe.ibm.com：`igy3lr10.pdf`（3.2）、`igy3lr30.pdf`（3.4）、`igy3lr40.pdf`（4.1）、`igylr205.pdf`、`igypg205.pdf`、`igymg202.pdf`（COBOL for OS/390 & VM 2.2），均已取得（HTTP 200）；public.dhe.ibm.com `s390/zos/vse/pdf3/manuals/sc268073.pdf` 和 `sc268072.pdf`（COBOL for VSE/ESA）：只有 "undefined"；各 Programming Guide 对记录区其余部分只字未提。
- bitsavers（mirrorservice.org）`pdf/ibm/370/OS_VS/cobol/`：取得 GC26-3857-3；该目录没有 VS COBOL II 和 COBOL for MVS & VM 的手册。`pdf/ibm/370/DOS_VS/cobol/` 只有 DOS/VS COBOL 的书。
- VS COBOL II Application Programming Language Reference（GC26-4047）和 COBOL for MVS & VM Language Reference（SC26-4769）：IBM 服务器和 bitsavers 上都没有；SC26-4769-04 只有 Scribd 上的上传，程序无法取得。
- IBM Support：APAR PH17873（SAME RECORD AREA 中的变长排序记录错位 4 字节）讲的是缺陷，与记录区其余部分无关。"COBOL for OS/390 & VM documentation library" 页面给出了上面的 PDF 链接。
- Wayback Machine：`web.archive.org/web/2012/http://www-01.ibm.com/support/docview.wss?uid=swg21242182` 和 `www-1` 主机返回 404；`www.ibm.com` 的那个重定向到 IBM 登录页；CDX 检索返回 "Temporarily Offline"。
- 网页检索："VS COBOL II" "Application Programming Language Reference" GC26-4047；"COBOL for MVS & VM" "Language Reference" SC26-4769；IBM Enterprise COBOL READ variable-length record shorter remaining bytes record area technote。

### 扩大检索（T0129）

COBOL 手册之外也没有任何资料规定这些字节。标准把它们列为明确未定义（explicitly undefined），而不是由实现者定义（implementor-defined），所以 IBM 无须写明；QSAM 和 VSAM 只是搬动记录或指向缓冲区中的记录；涉及这些字节的 14 个 CCVS85 程序中，也没有一个让它们决定 PASS 或 FAIL。`run.files.rest-of-area = "undefined"` 保持不变（见上面的决定）。检索于 2026-12-22（T0129），语种为英、日、德、法、中。

标准：

- ANSI X3.23-1985（FIPS PUB 21-2），Sequential I-O，READ，通用规则 13（p. VII-47）："the portion of the record area which is to the right of the last valid character read is undefined"（扫描件识别为 "to be right"）。
- 同一标准 "Undefined Language Element List" 第 (14) 项（p. XVII-97）："The contents of any data items which lie beyond the range of the current data record are undefined at the completion of the execution of the READ statement." 它指向 READ 通用规则 6（p. VII-45：多个记录描述共用一个记录区），而不是规则 13；1985 年的列表中没有一项引用规则 13。1.6 节（p. I-9）：允许出现这种情况的程序 "may nevertheless be a conforming program, although the resultant execution is not defined by Standard COBOL"。
- ISO/IEC FCD 1989:2001，14.10.29 READ 通用规则 13（p. 504），以及 B.2 "Undefined language element list" 第 39 项（p. 701），该项直接引用通用规则 13。不在 B.1（实现者必须写明的 implementor-defined 列表）中。
- ISO/IEC 1989:20xx CD 1.2（2009 年，2014 版的草案），14.9.29 READ 通用规则 13（p. 535），以及 A.2 第 42 项（p. 728），该项直接引用通用规则 13；不在 A.1 中。3.4 节（p. 7）："the resultant execution is not defined by standard COBOL"。
- ISO/IEC 1989:2014 和 2023：这里只有样章（目录），正式文本由 ISO 出售。

CCVS85 本身：按 IBM 规则使用这些字节的 14 个程序中，没有一个让它们决定 PASS 或 FAIL。每一处使用都属于以下之一：信息测试、从不比较的复制、向更短数据项的 MOVE，或测试接受两种状态的 `REWRITE`。2026-12-22 在 `../koopa/testsuite/cobol85` 中检查；数字为 `.CBL` 文件的行号。

| 程序 | 这些字节决定 PASS/FAIL 吗？ | 行 |
| --- | --- | --- |
| SQ107A | 否：信息测试。`IF SQ-VS7-RECNO` 只选择备注 "MAXIMUM RECORD SIZE WRITTEN" 或 "NO DEFINITE CONCLUSION POSSIBLE" | 节 637–703；IF 649、669、691 |
| SQ218A | 否：同样的信息节（`SQ-VS6-RECNO`）。0001 节对短记录只看前 120 个字节（489–496） | 628–694；IF 640、660、682 |
| SQ219A | 否：同上 | 631–697；IF 643、663、685 |
| SQ220A | 否：同上（`SQ-VS7-RECNO`） | 649–715；IF 661、681、703 |
| SQ221A | 否：同上 | 646–712；IF 658、678、700 |
| SQ222A | 否：同上 | 630–696；IF 642、662、684 |
| SQ223A | 否：同上 | 640–706；IF 652、672、694 |
| SQ224A | 否：只是复制。每次 READ 之后，`MOVE SQ-VS7R1-FIRST TO VAR-RECORD-18-2048` 复制全部 2048 个字符。测试只比较 `RECORD-LENGTH` 与计数（490）；副本被 `READ ... INTO`（504）覆盖，从不比较 | 484–493、504 |
| IX105A | 否：信息测试。读到短记录 KEY00010、KEY00100 和 KEY00071 之后，`IF REC-NUMBER-1B/2B/3B` 只设置 COMPUTED-A 和 SHORT-SW，备注为 "INFO ONLY-SEE PROGRAM"；SHORT-SW 只选择文字（579–581、717–721、860–864）。PASS 测试读的是长记录（574、712、802、855） | 536–552、676–692、819–835 |
| RL106A | 否：信息测试。读到短记录 10、5、6 和 2 之后，`IF REC-NUMBER-4B/5B/6B` 只把 COMPUTED-A 设为 "FIXED LENGTH RECORDS"。PASS 测试读的是长记录 7 和 12（755、804） | 570–587、660–691、769–791 |
| IX217A | 否：只是复制。读到短记录 26–50（200 个字符）之后，`MOVE IX-VS1R1-F-G-240 TO FILE-RECORD-INFO (1)` 把第 201–240 字节放进 ALTERNATE-KEY2 和填充项；测试只比较 `XRECORD-NUMBER`（662、672） | 655–675 |
| IX121A | 否：只是写出。五次 READ 240 个字符的记录之后，`REWRITE IX-VS2R1-F-G-280` 写出 280 个字符，其中 241–280 从未赋值。测试在状态 00 或 44 时都通过（743–746），之后也没有程序再读这个文件 | 734–756 |
| RL207A | 否：向更短数据项的 MOVE。记录 1–10 有 120 个字符（RL206A 407–418），`MOVE RL-FD1R1-F-G-140 TO FILE-RECORD-INFO-P1-120 (1)` 只用到这些字符。较长的 MOVE（701、747、793、856、919）读的记录至少一样长；948–1062 不会执行到（947 跳到 CCVS-EXIT）。自 [compatibility.md](../dialects/compatibility/README.md) 的 MOVE 规则起可以运行 | 444、521、657 |
| RL209A | 否：向更短数据项的 MOVE。记录 1–250 有 120 个字符；测试比较 `XRECORD-NUMBER`（448）。自 MOVE 规则起可以运行 | 438 |

因此 12 个程序继续被拒绝，RL207A 和 RL209A 可以运行。

SQ224A 为什么用到记录区的其余部分：它用一个最大长度的数据项 `SQ-VS7R1-FIRST PIC X(2048)`（第 74 行）描述记录，读取时把这个数据项整体 MOVE 到工作副本，正好是第 437 行写出的反向操作。`MOVE` 取发送项的全部字符，所以对第一条 18 个字符的记录，它取了 READ 没有给出的 2030 个字节。

信息测试问的是：写短记录时，实现是否写出整个记录区。SQ107A 在其节中明说了这一点（"THIS SECTION CHECKS IF THE ENTIRE RECORD AREA IS WRITTEN ON THE MASS STORAGE DEVICE WHEN A SHORT RECORD IS WRITTEN"）；这些字节存在时，RL106A 打印 "FIXED LENGTH RECORDS"，IX105A 打印 "LONG RECORD CREATED"。两种结果都被接受。

- CCVS85 User Guide 2.0 版（1986，NTIS PB89151310，161 页）：National Technical Reports Library 只给出摘要，没有全文。

COBOL 之下的数据管理（z/OS DFSMS）：

- z/OS 2.1 DFSMS Using Data Sets，SC23-6855-02，第 21 章 "Queued Access Method"（p. 348）："Move Mode. The system moves the record from a system input buffer to your work area"；"Locate Mode. The system does not move the record. Instead, the access method macro places the address of the next input or output buffer in register 1." p. 352："the record address returned from the most recent GET macro remains valid until you issue the next GET"。对短记录之后的字节只字未提。
- z/OS 2.1 DFSMS Macro Instructions for Data Sets，SC23-6852-01，GENCB--RPL，AREA（p. 46）："a work area to and from which VSAM moves a data record"（OPTCD=MVE），或在 OPTCD=LOC 时 "the address of a data record within the I/O buffer"。对工作区其余部分只字未提。
- COBOL 用哪种方式：COBOL for OS/390 & VM 2.2 Programming Guide（SC26-9049-05，p. 12）和 Enterprise COBOL 4.2 Programming Guide（p. 13）："The APPLY-WRITE ONLY clause can cause input files to use a record area rather than process the data in the buffer." 6.4 的指南（p. 10，见上）说法相同，其 SYSADATA 符号记录有 "Locate mode" 标志（Table 139，p. 935）。因此输入文件通常在缓冲区中处理。至于短记录之后的字节就是缓冲区中那里的内容，这是我们从 6.4 指南的 "storage undefined" 推断出来的，没有任何手册这样说，也没有任何文档描述这些字节。
- Enterprise COBOL 6.4 Performance Tuning Guide，SC27-9202-02（"AWO" p. 16；"Using QSAM files" p. 57；"QSAM buffers"）：只讲速度和缓冲区位置。
- Enterprise COBOL 6.4 Programming Guide "File-definition (FD) storage"（p. 592）：每次调用程序时 FD 存储 "is allocated and available in its last-used state"。说的是调用，不是 READ。

Language Environment：

- Enterprise COBOL 6.4 Programming Guide "Location of data areas"（p. 41）：RENT 程序的 FD 记录区分配在哪里由 DATA 选项和 HEAP 运行时选项决定；只涉及位置。
- LE 的 STORAGE 运行时选项（z/OS LE Programming Reference，`ceea500/clstora.htm`，经检索找到；ibm.com/docs 对 curl 返回 403）在分配或释放时设置堆存储。Migration Guide 6.4 说某些情况下（跨块文件）它不能初始化 WORKING-STORAGE。两者都没有涉及 READ。

同一批 IBM 手册的其他语言版本（IBM Docs 6.4，`rlpsreada.html` 和 `rlpsreade.html`，用 WebFetch 读取；PDF `ibm.com/docs/{ja,de,fr,zh}/SS6SG3_6.4.0/pdf/lrmvs.pdf` 返回 403）：

- 日语："短いレコードが読み取られると、残りのレコード域の内容は未定義になります。" 日语 PDF 也一样：Enterprise COBOL 6.1 言語解説書，SC43-3031-04（publibfp `c4330314.pdf`），pp. 450、451、454；Enterprise COBOL 3.1 言語解説書，SC88-9117-00（`c8891170.pdf`），p. 372："この範囲を超えて格納されているデータ項目は定義されていません。"
- 德语："Datenelemente, die außerhalb dieses Bereichs gespeichert sind, sind nicht definiert."；"Das "?" Zeichen sind nicht definierte Zeichen im Eingabebereich."；READ 注意事项："der Teil des Satzbereichs, der sich rechts vom letzten gültigen gelesenen Zeichen befindet, nicht definiert"。
- 法语："la partie de la zone d'enregistrement située à droite du dernier caractère valide lu n'est pas définie."；"Le "?" sont des caractères non définis dans la zone de saisie."
- 中文："读取较短的记录时，未定义其余记录区域的内容。"；"如果读取的当前记录的长度小于 file-name-1的记录描述条目指定的最小大小，那么未定义上次读取的有效字符右边的记录区域部分。"

APAR 和其他 IBM 页面（都是缺陷或其他主题）：

- APAR PI95094（Enterprise COBOL 6.2，2018）："Extraneous garbage characters are seen in the output after a READ INTO of a variable length file"，条件是 INTO 数据项比最大记录长：INTO 填充的编译器缺陷，已修正；与记录区无关。
- APAR PH08300 和 PH19230（6.2、6.3）：SAME RECORD AREA 中的变长排序记录错位 4 字节；PH60896（6.4）：对变长排序文件 RETURN 得到意外字符。都是缺陷。
- APAR PI63286（V5）：越过 PIC X(1) 连接节数据项的引用；与文件无关。
- IBM Ideas COBOLVUE-I-60：V5.1 对长度不符的读取给出状态 04；兼容开关已在 5.1.1 的 2014 年 9 月 PTF 中提供。对内容只字未提。
- COBOL Set for AIX Programming Guide（SC26-8423-03）和日语 COBOL for AIX 3.1 プログラミング・ガイド（SC88-5744-00）：没有相关内容。

论坛，仅作线索：

- IBM-MAIN（listserv.ua.edu）：档案检索需要登录。
- Broadcom 知识文章 53830（Easytrieve，不是 IBM COBOL）：缓冲区不清空，短记录会显示之前记录的字节。属于其他厂商的产品，不是 IBM COBOL 的证据。
- 检索找到的 tek-tips 和 community.ibm.com 帖子：未引用任何 IBM 文档。

网页检索：DFSMS Using Data Sets QSAM GET move mode locate mode "work area" variable-length record；Enterprise COBOL 言語解説書 READ ステートメント 短いレコード 残りのレコード域 未定義；"Mehrere Sätze verarbeiten" OR "Satzbereich" READ Enterprise COBOL "nicht definiert"；ibm.com/docs cobol-zos 6.4 "Multiple record processing" "undefined characters in input area"；IBM-MAIN COBOL READ variable length record short record "record area" garbage locate mode buffer；Language Environment STORAGE heap_alloc_value COBOL FD record area；"COBOL for AIX" OR "COBOL for Linux on x86" Language Reference READ "remaining record area"；"VS COBOL II" "Application Programming Guide" SC26-4045（未找到）；CCVS85 "NO DEFINITE CONCLUSION POSSIBLE" user guide。

已下载到 `reference/ibm/`（待在 README 和 SHA256SUMS 中登记）：`zos-2.1-dfsms-using-data-sets-sc23-6855-02.pdf`（publibfp `dgt3d402.pdf`）、`zos-2.1-dfsms-macro-instructions-for-data-sets-sc23-6852-01.pdf`（publibz `dgt3d501.pdf`）、`enterprise-cobol-6.1-language-reference-ja-sc43-3031-04.pdf`、`enterprise-cobol-3.1-language-reference-ja-sc88-9117-00.pdf`、`enterprise-cobol-6.4-performance-tuning-guide-sc27-9202-02.pdf`（`igy6tg40.pdf`），以及 `support/apar-PI95094.html`、`apar-PH19230.html`、`apar-PH08300.html`、`apar-PH60896.html`。

<a id="xml-json-registry"></a>

## XML 和 JSON：登记表中的点

IBM 关于 XML 的页面没有说明在 `DECIMAL-POINT IS COMMA` 时 `XML GENERATE` 写出哪种小数点，所以带小数的数字仍被拒绝（`UXJ010`）。结论：[unspecified-behaviour.md](../unspecified-behaviour.md#已登记的点)。

查过的地方（2026-12-24）：

- Enterprise COBOL 6.4 的 Language Reference（`reference/ibm/enterprise-cobol-6.4-language-reference.pdf`）：`XML GENERATE` 及其“Operation of XML GENERATE”（第 479–488 页）没有提到该子句。`JSON GENERATE` 则说小数点“regardless of whether the DECIMAL-POINT IS COMMA clause is specified”都是句点。
- Enterprise COBOL 6.4 的 Programming Guide：第 38 章“Producing XML output”（第 663–676 页）既没有提到该子句，也没有提到小数逗号。

该领域的其他点依据已有的检索记录：[XML 的四个未决点](micro-focus.md#mf-xml-four-points)，以及 [compatibility.md](../dialects/compatibility/execution.md#xml-和-json) 中“XML 和 JSON”“Micro Focus 的 JSON”“Micro Focus 的 XML”各节。

- [查找记录：Pro\*COBOL、OpenESQL、COBSQL 和 T-SQL](sql.md)
- [查找记录：PL/SQL](plsql.md)
- [查找记录：CICS、IMS 和 IBM MQ](cics-mq.md)

<a id="nist-suite-and-copybooks-licence"></a>
## 许可：NIST COBOL 85 测试套件与内置副本文件

于 2026-12-22 检索（台账 T0111）。这里记录的是各来源怎么说，不是法律意见。

**NIST COBOL 85 测试套件（CCVS85，`newcob.val`）不是美国政府作品，也没有找到它的许可。** NIST 写明作者是英国 National Computing Centre，程序本身打印“COPY - NOT FOR DISTRIBUTION”，分发它的各方都没有写明条款。因此仓库中不含该套件的任何程序。测试像 GnuCOBOL 和 GCC 那样在测试时从套件读取 `NC215A.CBL` 和 `SQ101M.CBL`（`crates/cobaltite-cobol/tests/golden.rs` 的 `nist_programs_match_java`）；`crates/cobaltite-cobol/tests/licence.rs` 检查测试数据中没有这些程序。

- NIST，“COBOL Test Suites”，`http://www.itl.nist.gov/div897/ctg/cobol_form.htm`（Wayback 存档，1997-06-16 至 2023-05-31）：“The COBOL85 test suite is a product of the National Computing Centre, UK.”页面没有许可，也没有版权声明。1997 年下载前要求填写姓名、电子邮件和单位；1999 至 2023 年直接链接 `newcob.val.Z`（4417 KB，5/27/99）。2026-12-22 该页和 `suites/newcob.val.Z` 都重定向到 `https://www.nist.gov/itl`。
- 17 U.S.C. 101 与 105（law.cornell.edu）：“Copyright protection under this title is not available for any work of the United States Government”。这种作品是“prepared by an officer or employee of the United States Government as part of that person's official duties”。National Computing Centre 两者都不是。
- NIST，“Copyright, Fair Use, and Licensing Statements for SRD, Data, Software, and Technical Series Publications”（2026-11-05 更新）：“The software developed by NIST employees is not subject to copyright protection within the United States”；“Some works published by NIST may have been written by third parties and may be subject to copyright protection.”
- NTIS 记录 PB89151310，“COBOL 85 Compiler Validation System (CCVS 85) User Guide (Version 2.0)”，1986：团体作者为曼彻斯特的 National Computing Centre Ltd. 和 Falls Church 的 Office of Software Development and Information Technology（GSA）。套件本身以磁带 PB89-151260 出售。记录没有条款。
- GnuCOBOL 镜像的套件（`https://gnucobol.sourceforge.io/files/newcob.val.tar.gz`，2016-04-22 的 `newcob.val`，首行“CCVS85 VERSION 4.0 01 OCT 1992”）：
  - 程序的标题行写着“CCVS85 4.2 COPY - NOT FOR DISTRIBUTION”（`CCVS-H-2A` 的三个 FILLER）、“FOR OFFICIAL USE ONLY”和“COPYRIGHT 1985”（有的是“COPYRIGHT 1985,1986”）。`NC215A.CBL`（第 146 至 171 行）和 `SQ101M.CBL`（第 357 至 380 行）有相同的行。
  - 通信和调试模块的程序写着“CCVS74 NCC COPY, NOT FOR DISTRIBUTION.”。
  - 没有一行写出版权持有人，也没有一行给出许可。
- GnuCOBOL 3.2 不附带该套件。`tests/cobol85/README` 和 `Makefile.am` 从 `URL_NEWCOB_Z = https://www.itl.nist.gov/div897/ctg/suites/newcob.val.Z` 或 `URL_NEWCOB_TAR_GZ = https://gnucobol.sourceforge.io/files/newcob.val.tar.gz` 下载。Debian 的源码包 `gnucobol3` 3.2-4（sources.debian.org）的 `tests/cobol85` 中也没有 `newcob.val`。
- GCC 邮件列表：
  - Tim Josling，2003-05-06，gcc 列表：“While they have given permission to use the suite freely, it is not public domain, nor copyright FSF.”Geoff Keating 的回答：“It would depend on the exact license.”
  - James K. Lowden，2025-02-04，gcc-patches，“Re: The COBOL front end, in 8 notes + toplevel patch”：“The code has neither license nor copyright notice.”他还说 CCVS 用户指南印有“Copyright 1993 The National Computing Centre Limited All rights reserved”，并说“CCVS funding came from the US government”。
  - Richard Biener，Simon Sobisch 于 2025-04-07 引用：一个测试框架“plus a contrib/download_cobol_nist script that downloads the NIST file”。即在测试时下载，而不是把副本放进源码树。
- Koopa（`../koopa`，2009 年的 BSD 许可）。`README.md`：“a COBOL85 test suite by the National Computing Centre, UK ... The licensing is unclear, but the code is offered publicly at the above site.”`testsuite/cobol85/README.txt`：“I am unsure of the license, but it seems to be in the public domain.”Cobaltite 的 NIST 测试在测试时从这个文件夹读取套件。
- NIST VPL 1997-10-17 的通知（`vpl/newvplnotice.htm`，Wayback）：“All ITL developed conformance testing material is available without charge. Anyone may freely use this material to conduct their own testing.”这只涉及 ITL 自己开发的材料，不涉及 NIST 称为 NCC 产品的 CCVS85。
- 现在谁持有权利不明。National Computing Centre 的商业部分于 1999 年成为 NCC Group；其余部分进入破产管理，一家新公司改名为 The National Computing Centre Limited（Companies House 04225835）并收购了其资产。没有来源说明 CCVS85 的版权归谁。

没有找到：

- NIST、NTIS、National Computing Centre 或其继承者的许可、授权或公有领域声明。CCVS85 用户指南本身（NTIS PB89151310）在网上找不到，网络检索也一无所获。
- Wayback 上 `cobol_form.htm` 周围的页面（`vpl/intro.htm`、`vpl/language.htm`、`vpl/vplnotic.htm`）没有提到 COBOL 套件的条款。`language.htm` 只说副本“can be downloaded”。

**44 个内置副本文件中，7 个是 Cobaltite 自己的文本，1 个采用 Apache License 2.0，36 个照录厂商印出的声明。这 36 个没有找到许可。** 每个文件的头部写明了来源（`crates/cobaltite-copybooks/builtin`）。

- 自己的文本，依据事实编写。手册给出名称，顺序和值由其他页面推出：
  - `cics/DFHAID.cpy` 与 `cics/DFHBMSCA.cpy`：名称来自 CICS TS，值来自 3270 Data Stream Programmer's Reference。
  - `le/CEEIGZCT.cpy` 与 `le/IGZIGZCT.cpy`：条件标记由 Language Environment Run-Time Messages（SA22-7566）的编号和 Programming Guide（SA22-7561）的格式算出。
  - `mfunit/mfunit.cpy` 与 `mfunit/mfunit_prototypes.cpy`：依据头部所列的 Visual COBOL 11.0 页面编写。
  - `xopen/TPRETURN.cpy`：`TPRETURN` 的页面所描述的 `CALL` 和 `EXIT PROGRAM`（PCBL0174）。
  - 没有发现妨碍以项目许可（BSD-3-Clause）发布这 7 个文件的东西。但它们的名称取自 IBM 的列表（CICS、Language Environment）、Micro Focus 的页面和 XATMI 规范，只有值和顺序是推出的。因此它们的地位也属于下面照录声明的同一个未决法律问题。
- Apache License 2.0：`mq/CMQV.cpy`，取自 `mq-mqi-nodejs` 的值（`lib/mqidefs_*.js`，“Copyright (c) IBM Corporation 1993,2026”）。
  - 条款已满足：许可副本（`builtin/mq/LICENSE-APACHE`）、版权行，以及说明“Changed: turned into COBOL, and without the constants for PCF”。
  - 该仓库没有 `NOTICE` 文件（GitHub API，2026-12-22），所以第 4(d) 条不适用。
  - 因为这个文件，crate 的 `license` 字段写为 `BSD-3-Clause AND Apache-2.0`（由 `crates/cobaltite-copybooks/tests/licence.rs` 检查）。
- 照录厂商印出的声明（“As in …”、“Written after figure …”）：
  - `oracle/`（5 个）：Pro\*COBOL Developer's Guide 的图 8-2 和 8-3。其前言（Programmer's Guide 23）写道：“Except as expressly permitted in your license agreement or allowed by law, you may not use, copy, reproduce, translate, broadcast, modify, license, transmit, distribute, exhibit, perform, publish, or display any part, in any form, or by any means.”
  - `db2/`（2 个）：Db2 for z/OS SQL Reference 的“The included SQLCA”和“The included SQLDA”。
  - `hirdb/`（5 个）：HiRDB Version 10 UAP Development Guide 的附录 A.2、B.2 和 E.2。
  - `openesql/SQLCA.cpy`：Visual COBOL 11.0 的页面 HRDBRHESQL15。
  - `dialog-character/`（2 个）：Net Express 3.0 Dialog System 手册的 10.1.1.4 节。
  - `dialog/DS-CNTRL.MF`：Micro Focus 自己的 `ds-cntrl.mf`（Dialog System 2）的数据项，取自一名学生贴到 COBOL 新闻组的展开列表（`reference/README.md`，`ds-cntrl-listing.html`）。文件的名称、图样、值和顺序与该列表相同；注释行是 Cobaltite 的。
  - `mq/`（14 个，`CMQV.cpy` 以外）：IBM MQ Application Programming Reference 中 MQDLH、MQGMO、MQMD、MQOD、MQPMO、MQTM 和 MQTMC2 的 COBOL 声明。
  - `xopen/`（6 个，`TPRETURN.cpy` 以外）：X/Open XATMI 与 TX 规范的 TPINTRO 和 TXINTRO。
  - 读过条款的手册中，没有一本授予复制或再分发其声明的权利（见下）。程序为互操作必须遵循的记录布局能否受保护，是法律问题；手册没有回答，这次检索也无法回答。

没有找到：

- Oracle、IBM、Hitachi、Micro Focus（Rocket Software）或 The Open Group 对其印出的声明给出的许可或授权。读过的条款：
  - Oracle：Pro\*COBOL Programmer's Guide 23 的前言（上面已引）和 Pro\*COBOL Supplement 1.8（A42524-1）的前言：“provided under a license agreement containing restrictions on use and disclosure and is also protected by copyright law”。
  - IBM：CICS TS 5.3 Application Programming Reference SC34-7402-00 写有“© Copyright IBM Corporation 1989, 2015. US Government Users Restricted Rights - Use, duplication or disclosure restricted by GSA ADP Schedule Contract with IBM Corp.”，没有复制许可。
  - Micro Focus：`reference/micro-focus/net-express-3.0` 中 Net Express 3.0 的页面写着：“Copyright © 1998 Micro Focus Limited. All rights reserved.”
  - X/Open：pubs.opengroup.org 上的 The TX Specification（C504，1995 年 4 月）和 The XATMI Specification（C506，1995 年 11 月），各自的第 ii 页："All rights reserved. No part of this publication may be reproduced, stored in a retrieval system, or transmitted, in any form or by any means, … without the prior permission of the copyright owners." 两者不在 `reference/` 中。
  - 没有读其条款的：HiRDB UAP Development Guide，它不在 `reference/` 中。

<a id="characters-across-the-end-of-an-area"></a>

## 列中跨过区末尾的字符、字节数未知的字符和 UTF-16

2026-12-22 查证（工作台账 T0169）。没有手册说明跨过固定格式或可变格式某个区末尾的字符由编译器归入哪个区，也没有手册说明 UTF-16 中的列是什么。所以有这种行的程序不执行（[input.md](../using/input/README.md#源程序的编码)）。

- **Micro Focus：没有说明** 跨过 6|7、7|8 或 72|73 的字符、那里字节数未知的字符，以及 UTF-16 源程序的列。手册说明的只有：
  - DBCS 字符是两个字节、两个字符位置：“250 single-byte or 125 double-byte characters”（Server Express 4.0 SP2 `lhintr.htm`；Visual COBOL 11.0 Variable Format `ErOIdWdzdhiEX9h8JCbgXw`）；“All Double Byte Character Set (DBCS) symbols are two bytes (two characters) long”（COBCH1008，`kqb1742953214043`）。
  - “It is the programmer's responsibility to ensure that the two halves of a DBCS code do not get separated”，针对数据和字面量（Server Express 4.0 SP2 `lhdbcs01.htm`、`lhedbc01.htm`；Enterprise Developer 2.1 `HRLHLHDBCS01S011`、`HRLHLHDBCS01S015`；Visual COBOL 和 Enterprise Developer 3.0 到 11.0 日文版 `HRLHLHDBCS01S015`）。
  - DBCS 字面量和 N 字面量“cannot be continued across lines”（Enterprise Developer 2.1 `HRLHLHDBCS01S013`、`HRLHLHDBCS01S012`；Server Express 4.0 SP2 `lhdbcs01.htm`）。
  - COBCH0570（`qfg1742953180060`）：“You do not have sufficient space in area B for SO/SI characters to be inserted for the DBCS items”：B 区按字节计到第 72 列；对跨过它的字符没有说明。
  - COBCH1001（`soh1742953213426`）：编译器无法解释的第 7 列字符当作空格。这讲的是整个字符，不是半个，不据此接受跨区的字符。
  - 只涉及编辑器：“You cannot split DBCS characters across margin boundaries”（Object COBOL 4.1 和 Server Express 2.0 `prnals.htm`；Server Express 4.0 SP2 日文版 `classic/prnals.htm`）。
  - `SOURCE-ENCODING` 可取 `UTF16`（`GUID-8D8BB85B`，Visual COBOL 3.0 到 11.0），对列没有说明。对 Unicode 源程序行唯一的度量是自由格式的“256 bytes of source when represented in UTF8 encoding”（Visual COBOL 11.0 和 12.0 Free Format，`XXEVosWDQ2d60fSqs5d3mw`、`qEqyn_rdUHZxTI1S~ofKyA`）。
- **IBM：DBCS 字符串不得延续到下一行**，这包括一行程序文本结束的第 72 列；没有页面说明编译器如何处理在那里被分开的字符（Enterprise COBOL 6.4 Language Reference，SC27-8713-03）：
  - 第 12 页：“Words formed with DBCS characters cannot be continued across lines.”
  - 第 48 页：“The embedding of DBCS characters in a comment line must be done on a line-by-line basis. Words containing those characters cannot be continued to a following line.”
  - 第 58 页：DBCS 用户定义字、DBCS 字面量和含 DBCS 字符的字面量不能续行。
  - 第 117 页：“When a comment-entry that is contained on multiple lines uses DBCS characters, shift-out and shift-in characters must be paired on a line.”
  - Programming Guide 6.4 和 4.2：只讲数据的分割（“Avoid operations that might split a multibyte character”），对源程序的列没有说明。
- **GnuCOBOL 实测**（cobc 3.2，MSYS2 版，`-std=default`、`mf` 和 `ibm`，EUC-JP，テ = X'A5C6'）：
  - `DISPLAY 'C'` 之后 X'A5' 在第 72 列、X'C6' 在第 73 列：“'?' is not defined”，不编译。
  - 同样位置在字面量中、引号在其后：“continuation character expected”。
  - 同样位置在下一行续写的字面量中：编译通过，字面量只保留 X'A5'（输出在 `YZ` 之前为 `a5 59 5a`）；Shift_JIS 中 あ = X'82A0' 在第 72 和 73 列时同样，保留 X'82'（2026-12-22 实测，台账 T0177）。
  - X'A5' 在第 6 列、X'C6' 在第 7 列：“invalid indicator '?' at column 7”。
  - 同一字符在注释行（第 7 列为 `*`）的第 72 和 73 列：编译并执行。
  - 可变格式（`-fformat=variable`）：三个 EUC 半角片假名（六个字节）加 `*` 构成注释行；Shift_JIS 中（三个字节）该行是程序文本。
- **字节数未知。** 从源程序解码出、却无法再得知其字节的字符：表示不是字符的字节的 U+FFFD，EUC-JP 中 JIS X 0212 的字符（三个字节；encoding_rs 能解码，从不编码），或由长度不同的字节序列表示的字符。列按字节计数时，其后文本所在的区就无法得知。
- **查过但没有结果**（2026-12-22；第一轮，以及工作台账 T0169 中更广的一轮）：
  - 本地 `reference/micro-focus/` 全部 43927 个 `.html` 和 9193 个 `.htm` 页面：DBCS、double-byte、multi-byte 或 UTF 靠近 column 72、73、7、8、margin R 或 area B；split、straddle、cross 与 column 或 margin；日文 2 バイト、DBCS、全角、日本語 靠近 72 桁、7 桁目、カラム、列、領域 B。只有上面的编辑器说明和行长度。
  - Server Express 4.0 SP2（`https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/` 的本地副本）：英文 `lhintr.htm`、`lhdbcs01.htm`、`lhedbc01.htm`、`lhglos01.htm`；日文 `classic/`（895 页，由 CP932 转换）：`atdbcs.htm`、`atedbc.htm`、`prnals.htm`、`emsynt.htm`（消息 0004、0570、0717、0718、1001、1008、1048）、`cyadir.htm`（DBCS、DBCSSOSI、DBCHECK、NCHAR、SOURCEFORMAT）。没有关于被分开的字符的内容。
  - Visual COBOL 10.0 到 12.0 和 Enterprise Developer 12.0 英文版：源程序格式页面（`VRvo1vP6nBgcvQF_SDO65A`、`hDrIghe8eoQbbYdkD352SA`、`Z51KXvriH2AzFlWb1sNDDg`、`D6XoYVyaifhU7kvFj5Ke4Q`、`Ktk3TfS4OK2hff5Kl6M0Iw`、`ErOIdWdzdhiEX9h8JCbgXw`、`XXEVosWDQ2d60fSqs5d3mw`）、续行（`T7mCy8tjreKqZeLecgKgUg`）、术语表、UTF-8 字面量（`embiVkXp2eYHNBn35gOp7w`）。
  - Enterprise Developer 2.1 英文版的 16 个 `HRLHLHDBCS01*` 页面；Visual COBOL 和 Enterprise Developer 3.0 到 11.0 日文版：`HRLHLHDBCS01*`、`GUID-8D8BB85B`、`GUID-12D27CD2`、含 7 桁 或 72 列 的指令页面（`HRCDRHCDIR0X`、`HRCDRHCDIR2S`、`HRCDRHCDIR9J`）、`HRLHLHINTR01U904`；Visual COBOL 11.0 日文版中同时含 DBCS 和 分割 的页面。
  - Visual COBOL 和 Enterprise Developer 12.0 的消息（`https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<id>.html`）：全部 1939 个 COBCH 标题和其他标题中的 split、column、half、encoding、UTF；取得了 COBCH0004、0010、0570、0706、0717、0797、1001、1008 和 1048。没有一条讲被列分开的字符。COBCH0570、1001 和 1008 保存在 `reference/micro-focus/t0169/`。
  - Wayback Machine 上的 Net Express 4.0 `atdbcs.htm`（`https://web.archive.org/web/20041119164413id_/http://supportline.microfocus.com:80/documentation/books/nx40/atdbcs.htm`）：与 `lhdbcs01.htm` 相同。microfocus.com 上 Net Express 3.1 的 `atdbcs.htm` 和 `atedbc.htm`：404。
  - Visual COBOL 9.0 “Specifying character encoding”（`GUID-B456C3FA`）：microfocus.com 为 444，Wayback Machine 和 amc 为 404。
  - 网络搜索：“Visual COBOL SOURCE-ENCODING directive UTF16 source fixed format columns”、“Micro Focus COBOL DBCS character column 72 split fixed format source”、“docs.rocketsoftware.com Visual COBOL 12.0 SOURCE-ENCODING UTF16”：只有上面的页面和一个社区帖子。
  - IBM 6.4 Language Reference 中 DBCS 与 column 72、split、across、Area B：只有上面的规则；Programming Guide 6.4 和 4.2。
- **对 Cobaltite 的意义。** `ProgramArea::problems`（crates/cobaltite-cobol）记下这样的行；`run`、`ir`、`compile` 和 `java` 不执行它们，其他命令给出警告。
  - 每个方言的消息只引用该方言的依据：MF 是上面这些页面的沉默（HRLHLHDBCS01S015、`lhdbcs01.htm`、COBCH0570），IBM 是 SC27-8713-03 第 12、48、58 和 117 页，只有 GC 引用 cobc 的实测（GnuCOBOL 只是 GC 的依据）。
  - Cobaltite 按自己的约定计列时（全角字符两列：ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO），上面的页面讲的是 DBCS 代码的字节，并不适用；拒绝依据的是这个约定。MF、IBM 和 GC 也按 UTF-8 的字节计数（[utf8-source-columns](#utf8-source-columns)）。
  - 不拒绝：Micro Focus 第 1 列为 `*` 的整行注释（GUID-66D06BD6）；注释行的第 72 列；跨过第 72 列的 U+3000（两边都是空白），前提是那里没有未结束的字面量（该行没有留下未闭合的字面量，也不是续行）；其后只有空白、且无论有几个字节都在最后一个区结束前结束的字节数未知的字符。
  - 在 FIXED 的 EXEC SQL 块中，只给出 Pro\*COBOL 自己的拒绝消息（oracle.rs）。
  - 测试：`characters_across_the_end_of_an_area`、`characters_across_in_copybooks_and_warnings`、`pro_cobol_refuses_a_character_across_an_area_once`、`characters_of_unknown_bytes_in_the_areas`、`fixed_format_in_utf_16`（apps/cobaltite-cli/tests/input.rs）。

<a id="utf8-source-columns"></a>

## MF、IBM 和 GC 中 UTF-8 源程序的列

2026-12-22 调查（台账 T0172），在 T0175 中实现。源程序为 UTF-8 时，MF、IBM 和 GC 按 UTF-8 的字节计算固定格式和可变格式的列，既不按字符，也不按显示宽度。字节跨过 6|7、7|8 或 72|73 的 UTF-8 字符因此被分开，就像 DBCS 代码可能被分开一样，会被拒绝（[input.md](../using/input/README.md#源程序的编码)）。

- **Micro Focus：间接**（◐）。没有页面给出 UTF-8 源程序中固定格式列的单位。凡是给出源程序行单位的页面都给的是字节，其中一处明确针对 UTF-8。加上术语表，这与 Shift_JIS 和 EUC 采用字节时的证据等级相同（[euc-halfwidth-kana-columns](micro-focus.md#euc-halfwidth-kana-columns)）。
  - 英文 Visual COBOL 11.0（`XXEVosWDQ2d60fSqs5d3mw`）和 12.0（`qEqyn_rdUHZxTI1S~ofKyA`）的 Free Format：“There is no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 256 bytes of source when represented in UTF8 encoding.” 日文的 Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的 `HRLHLHINTR01U008`，本地 18 份副本都相同。
  - Server Express 4.0 SP2（`lhintr.htm`）和 Enterprise Developer 2.1（`HRLHLHINTR01U008`）：“250 single-byte or 125 double-byte characters”，没有关于 UTF-8 的句子。3.0 之前没有记载 UTF-8 源程序（SE 4.0 SP2、SE 5.1、NX 5.1 WS1 中 UTF-8 只出现在 XML 示例和 `lhares01.htm` 中）。
  - Variable Format（Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`，12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）：“250 single-byte or 125 double-byte characters”。
  - Visual COBOL 12.0 术语表（`UlZubuEfG3a7MzmmzMWEYg`）：“column: A character position within a print line or a screen line”；“character position: The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY”。
  - Fixed Format（`_TBm1Hdg69jDh9cV7lKJOA`）：“up to a maximum of 80 columns”，没有单位。
  - `SOURCE-ENCODING`（Visual COBOL 11.0 日文 `GUID-8D8BB85B`；12.0 英文 `eY4vVVGe4sV0CftO_viVtA`，保存在 `reference/micro-focus/t0172/`）：ANSI、OEM、UTF8、UTF16、UTF16P，字节顺序标记优先；对列没有说明。COBOL for Visual Studio Code（`GUID-07A6E876`，已保存）：“When utf8bom is set, the Compiler will recognise the file encoding as UTF8.”
  - 关于被分开字符最接近的规定是 DBCS 的：程序员要保证 DBCS 代码的两个字节不被分开（`HRLHLHDBCS01S015`）；对被分开的 UTF-8 字节序列没有说明。
- **IBM：对它的 UTF-8 编译器是直接的。**
  - Enterprise COBOL for z/OS 没有 UTF-8 源程序：“ccsid must be an integer that represents a valid CCSID for an EBCDIC code page”（Programming Guide 6.4，SC27-8714-03，CODEPAGE，第 353 页）。
  - COBOL for Linux on x86 1.2 按区域设置的代码页编译：“The code page that is used for compilation is based on the locale setting at compile time”（Programming Guide，SC28-3118-01，第 201 页），表 20 列出代码页 utf-8（第 205 页）。
  - 它的 Language Reference（SC28-3117-01）定义“column: A byte position within a print line or within a reference format line”（术语表，第 648 页），与 Enterprise COBOL 相同（SC27-8713-03，第 809 页）。由多字节字符组成的字不能延续（第 12 页）；含多字节字符的字面量不能延续（第 35 和 48 页）。
  - 仅作背景，是编辑器：IBM LPEX 的 `useSourceColumns` 默认按 Unicode 字符计数，对 DBCS/MBCS 源程序编码按字节计数，“to better emulate the editing of host files”（保存在 `reference/ibm/t0172/`）。
- **GnuCOBOL，实测**（cobc 3.2.0，MSYS2 ucrt64；`-std=default`、`mf` 和 `ibm` 结果相同；除注明外为固定格式；源程序为不带字节顺序标记的 UTF-8）：

| 情况 | 按字符 | 按字节 | cobc 3.2 |
| --- | --- | --- | --- |
| `DISPLAY 'éééééé'`，然后 `'B'` 在第 68 到 70 个字符 | 显示 `B` | `'B'` 在 74 到 76，被忽略 | 只显示 `éééééé` |
| 同上，改为 `'eeeeee'` | 显示 `B` | 显示 `B` | `eeeeeeB` |
| `DISPLAY 'ああ'`，`'B'` 在第 68 到 70 个字符 | 正常 | `'B` 从 72 开始：字面量未闭合 | “continuation character expected” |
| 八个 あ，`'B'` 在第 60 到 62 个字符（Koopa 的第 68 到 70 列，字节 76 到 78） | 显示 `B` | 被忽略 | 不显示 `B` |
| `12345あ`（字节 6 到 8） | 指示符为空格 | 指示符为 X'81' | “invalid indicator at column 7” |
| `12345é`（字节 6 和 7） | 指示符为空格 | 指示符为 X'A9' | “invalid indicator at column 7” |
| `123456é`（字节 7 和 8） | 指示符为 é | 指示符为 X'C3' | “invalid indicator at column 7” |
| 字面量到第 71 列，é 在字节 72 和 73，用 `'YZ'` 延续 | 以 é 结尾 | 以 X'C3' 结尾 | 能编译；输出以 `c3 59 5a` 结尾，单独的首字节 |
| 同上，あ 在字节 72 到 74 | 以 あ 结尾 | 以 X'E3' 结尾 | 能编译；输出以 `e3 59 5a` 结尾 |
| `*` 注释行，é 跨过 72 | 注释 | 注释 | 能编译 |
| `-fformat=variable`，六个 é，`'B'` 在第 246 到 248 个字符 | 显示 `B` | 超过 250，被忽略 | 只显示 `éééééé` |

- **决定**（PM，2026-12-22）：MF、IBM 和 GC 按 UTF-8 的字节计数；在 6|7、7|8 或 72|73 被分开的字符被拒绝，GC 也一样，尽管 cobc 在 72|73 保留单独的字节：Cobaltite 不执行残缺的字节。MF 保持 ◐。Pro\*COBOL 从 11.1 起继续拒绝 UTF-8 中任何非 ASCII 字符。
- **查过但没有结果**（2026-12-22）：
  - 本地 `reference/micro-focus/`：日文 Visual COBOL 11.0 中所有含 UTF-8 和 桁、カラム、列位置、文字位置、72、ソース行 或 ソース プログラム 的页面：只有字面量、指令、SQL、`HRCDRHCDIR0X`（第 72 列的 $SET，没有单位）和 `GUID-03D75585`（UTF-8 字面量）。英文 Visual COBOL 11.0 和 12.0 中的“right margin”、`SOURCE-ENCODING`、“UTF-8 source”：只有上面的页面。Enterprise Developer 2.1 到 3.0、Visual COBOL 2.0、3.0 和 5.0 的本地副本（部分镜像）中没有 `SOURCE-ENCODING`。
  - docs.rocketsoftware.com（地图 `kqSEc7PNreRDjTSXypD2pg`，Windows 上的 Visual COBOL 12.0 for Eclipse）：`SOURCE-ENCODING`、`RUNTIME-ENCODING`（`u0hIaEMU1nBpGX6YmomW3A`）、Unicode Support（`dFfHA2nJK4vtE80sl2838g`）、cobutf8（`zUfW~ByOd16aGFjVldmQPg`）、COBOL and character encoding（`nM6RujG6IaVkbN5jmUBHKA`）、UNIX 和 Windows 的 character encoding（`Dj5kZykmzhZniJbLUh9saQ`、`K0LZTqpwRuHNAfI1Ls6iZw`）：都能找到，都没有说到源程序的列。
  - docs-be.rocketsoftware.com 的 `visualcobol_dg4_80_html` 包：UTF-8 Data（`GUID-ED574236`，只讲数据项）；“Specifying character encoding”（`GUID-B456C3FA`）：在 80、90、100 包和 cabs.microfocus.com 上都是 404。
  - microfocus.com/documentation/visual-cobol/ 的 VC22、VC23、VC24、VC30、VC40 `GUID-8D8BB85B`：重定向到 opentext.com 的 404；Wayback Machine 没有快照。
  - 网页搜索 Visual COBOL 的 UTF-8 源程序、固定格式、第 72 列和字节，日文的 固定形式 72 桁 バイト 全角，含双字节字符的编辑器边界，以及 COBOL for Linux on x86 的 UTF-8 列：没有超出上述页面的内容。
  - IBM Enterprise COBOL 6.4 Programming Guide（本地 PDF）：UTF-8 与 source、column、compile，ASCII 与 source、compile，“source ... EBCDIC”：只有 CODEPAGE，第 353 页。ibm.com/docs 的 `SS7FZ2_1.2.0` PDF：curl 得到 403，通过网页抓取读取并保存在 `reference/ibm/`。
- **测试**：`utf8_columns_count_bytes`、`utf8_characters_across_an_area_are_refused`、`pro_cobol_utf8_non_ascii_still_refused_once`（apps/cobaltite-cli/tests/input.rs），`columns_are_bytes_of_utf8_where_the_dialect_counts_bytes`（apps/cobaltite-cli/tests/format.rs），`definitions_after_utf8_characters_are_at_the_name`（apps/cobaltite-lsp/tests/server.rs），`github_30_full_width_characters`（crates/cobaltite-parser/tests/issues.rs），`source_columns_count_bytes_of_utf_8`（crates/cobaltite-cobol）。

<a id="variable-format-column-250"></a>

## 可变格式行的结尾；IBM 含多字节字符的字面量

2026-12-22 调查（台账 T0177）。可变格式的程序文本在第 250 列结束，与其他列一样按字节计数（[utf8-source-columns](#utf8-source-columns)）。GnuCOBOL 忽略其后的文本；Micro Focus 只给出上限，所以其后的文本在该方言中被拒绝；IBM 没有可变格式。另外，IBM 不允许续写含多字节字符的字面量。

- **Micro Focus：只有上限。**
  - "The only difference from fixed format is that the B area has no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters"（Enterprise Developer 2.1，`HRLHLHINTR01U999`；Enterprise Developer 2.1 到 11.0 的日文版相同；Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`，12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）。
  - 没有找到说明编译器如何处理第 250 列之后文本的页面：截断、报错还是继续读取。
- **IBM：没有可变格式。** 其参考格式为固定格式（B 区到第 72 列）或扩展格式（B 区到第 252 列），由 `SRCFORMAT` 选择（COBOL for Linux on x86 1.2，SC28-3117-01，第 45 页）。Cobaltite 的 VARIABLE 是 Micro Focus 的格式；扩展格式不支持，所以在 IBM 方言中第 250 列之后的文本被拒绝。
- **IBM：续写的字面量。** "The following items cannot be continued: Multibyte user-defined words; DBCS literals; Alphanumeric literals containing multibyte characters; National literals containing multibyte characters"，而十六进制表示的字面量可以续写（SC28-3117-01，第 48 页；国家字面量另见第 35 页）。Enterprise COBOL 6.4 对 DBCS 字符说法相同（SC27-8713-03，第 58 页）。
- **Micro Focus：续写的 DBCS 字面量。** N 字面量 "can not be split over two lines"（`HRLHLHDBCS01S012`），DBCS 字面量 "cannot be continued across lines"（`HRLHLHDBCS01S013`；Enterprise Developer 2.1；Visual COBOL 3.0 到 11.0 的日文页面相同：「N 定数を複数行にわたって続けることはできない」、「複数行にわたって DBCS 定数を記述することはできない」）。混合字面量可以续写："A mixed literal cannot be continued across lines. This restriction has been removed"（`HRLHLHDBCS01S015`）。据此拒绝；中间的空白行不结束字面量（IBM："A blank line can be anywhere in a program"，SC28-3117-01，第 51 页）。
- **GnuCOBOL，实测**（cobc 3.2.0，MSYS2 ucrt64；`-fformat=variable`；除注明外源程序为 UTF-8）：

| 情形 | cobc 3.2 |
| --- | --- |
| `DISPLAY 'A'`，`'B'` 在第 248 到 250 列（250 字节的行） | 显示 `AB` |
| 同上，`'B'` 在第 251 到 253 列 | 显示 `A`：被忽略；`-std=mf` 和 `-std=ibm` 相同 |
| `'B'` 在第 249 到 251 列 | "continuation character expected"：字面量在第 250 列未闭合 |
| 第 250 列的 `X` | "'X' cannot be used here"：第 250 列是程序文本 |
| あ 在第 250 到 252 字节 | 对字节 X'E3' 报 "... is not defined"：第一个字节被保留 |
| 字面量到第 249 列，é 在第 250 和 251 字节，以 `'YZ'` 续写 | 编译通过；输出以 `c3 59 5a` 结尾（`-std=mf`、`ibm` 相同） |
| 同上，Shift_JIS 的 あ（X'82A0'） | 编译通过；输出以 `82 59 5a` 结尾 |
| 注释行（第 7 列为 `*`），第 250 列之后有文本 | 编译通过 |

- **决定**：GC 与 cobc 一样忽略第 250 列之后的文本；MF、IBM 和其他方言拒绝非注释行中该处的非空白文本；跨第 250 列的字符对所有方言都拒绝，GC 也拒绝，因为 cobc 会留下残缺的字节。Pro\*COBOL 保留自己的消息（IRECLEN）。在 IBM 方言中，续写含编码中多字节字符的字面量的续行被拒绝。
- **查找无结果**（2026-12-22）：
  - 本地 `reference/micro-focus/`（Enterprise Developer 2.1 到 12.0，Visual COBOL 2.0 到 12.0，英文和日文）："250 single-byte"、「最長 250」：只有 `HRLHLHINTR01U999` 和 `HRLHLHINTR01U008`；"too long"、"exceed"：只有 COBSQL（CSQL-F-046，命令行）、OpenESQL（COBDB0101、COBDB0119）的消息和一个示例程序，都与源程序行无关。
- **测试**：`variable_format_ends_at_column_250`、`ibm_literals_with_multibyte_characters_are_not_continued`、`characters_of_unknown_bytes_in_variable_format`、`utf8_characters_across_an_area_are_refused`（apps/cobaltite-cli/tests/input.rs）。


<a id="not-on-size-error-alone"></a>
## 没有 ON SIZE ERROR 的 NOT ON SIZE ERROR（2026-12-22，T0220）

只有 NOT ON SIZE ERROR 时目标是否保持不变因方言而异：ISO1985、IBM 和 GnuCOBOL 保持不变；Micro Focus（`COMP-5` 和 `COMP-X` 目标除外）和 RM/COBOL 与没有短语相同。规则为 `run.not-on-size-error-alone`。IBM 起初被 T0220 理解为截断，见[下文](#not-on-size-error-alone-ibm)。

- ANSI X3.23-1985（FIPS PUB 21-2）6.4.2，VI-68：“If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the values of the affected resultant identifiers are undefined. ... the NOT ON SIZE ERROR phrase, if specified, is ignored.” VI-67：有 ON SIZE ERROR 时 “the values of the affected resultant identifiers remain unchanged”。IV-37 把 “SIZE ERROR or NOT ON SIZE ERROR phrase” 列为条件短语。
- ISO/IEC FCD 1989:2001（COBOL 2002 草案）附录 D.1 第 17 项，第 824 页：“If a SIZE ERROR phrase is not specified and a NOT SIZE ERROR phrase is specified, checking for the size error condition is done. Justification: In the previous COBOL standard, the rules ... were not clear. ... Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified and SIZE ERROR was not.” 于是 14.8.4 规则 1-2（第 407 页）保持目标不变；规则 3b 跳过 NOT 短语；FLAG-85 g)（第 52 页）标记这样的语句。
- ISO/IEC 1989:20xx CD 1.2（2009，COBOL 2014 草案）14.7.4，第 430-431 页：只有 “specified” 和 “not specified”（EC-SIZE）；规则 3b 和 FLAG-85 NOT SIZE 已删除。这里的方言不需要它。
- NIST NC170A 的 MPY-TEST-F2-23（ANSI 参照 “V1-67 6.4.2”）：只有 NOT ON SIZE ERROR 的 MULTIPLY 999999 BY 999999 GIVING 两位目标，期望目标为 0（之前的值；截断得 01），且不执行该短语。NC106A、NC171A 至 NC173A、NC175A 至 NC177A、NC202A、NC253A 相同：用 “no-phrase” 时这十个失败。
- Micro Focus Visual COBOL 11.0 语言参考：“ON SIZE ERROR Phrase Not Specified”（yaGIFm~isanvDJYFRzN45g）：未定义，“the NOT ON SIZE phrase, if specified, is ignored”；“ON SIZE ERROR Phrase Specified”（X~izEPBZ_fizqEGvwTzZCw）：“If a size error condition occurs, any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified”；V6~82dbDQqwsEQvtWxh6_A 和 KzS1vKYA3GXq1GkgcvzoqQ 没有更多内容。Object COBOL 4.1 lrpdf6.htm 10.1.5.2.1-2（s026、s027）、Net Express 3.0 和 Mainframe Express 3.0 文字相同。
- Micro Focus 的例外，“COMPUTATIONAL-X and COMPUTATIONAL-5 Formats”（gor1gbCfj_mv7KpGDb7mTQ；Server Express 4.0 SP2 lhclan.htm s043）：“When either clause is present, only arithmetic results falling within this range, that is, not causing a size error, are stored.”
- IBM Enterprise COBOL 6.4 语言参考（SC27-8713-03）SIZE ERROR phrases，第 296-297 页：没有 ON SIZE ERROR 时 “truncation rules apply”；没有关于只有 NOT 且发生长度错误的说明。Programming Guide 6.4 第 34 页相同；COBOL for OS/390 & VM 2.2、COBOL/VSE 1.1 和 COBOL for Linux x86 1.2 没有说明。ILE COBOL（IBM i 7.3，SC09-2539-09）第 252 页是 ANSI 的写法。 这句话只适用于没有任何 SIZE ERROR 短语的语句：只有 NOT ON SIZE ERROR 时 IBM 保持目标不变（NISTIR 5510 2.7.1，[下文](#not-on-size-error-alone-ibm)）。
- RM/COBOL 语言参考手册第二版（版本 12）第 202 页：未定义，“the NOT SIZE ERROR phrase, if specified, is ignored”。
- GnuCOBOL 3.2 实测：只有 NOT ON SIZE ERROR 的 MULTIPLY 999999 BY 999999 GIVING T PIC 99 和 ADD 999999 TO U PIC 99 保持 00 并跳过该短语；没有短语时为 01 和 99。`-std=default`、`cobol85`、`cobol2002`、`cobol2014`、`ibm`、`mf` 和 `rm` 都一样。
- **查过但没有更多结果：** Visual COBOL 11.0 的 ADD、COMPUTE、DIVIDE、MULTIPLY、SUBTRACT 页面（只链接到短语页面）；本地的 Visual COBOL 12.0 和 Enterprise Developer 12.0 手册；Server Express 4.0 SP2 的 cyadir（日文）；Enterprise COBOL 6.4 Migration Guide；docs.rocketsoftware.com 的 map kqSEc7PNreRDjTSXypD2pg、nB056o8QN_tlVXpGJ0JQxA 和 zDdr5T1zcWtSWe2Dz9ygsA（404）。

<a id="convspace-utf8"></a>

## UTF-8 源程序中 U+3000 的 CONVSPACE 和 NODBSPACE

2026-12-22 调查（台账 T0218）。没有页面说明 UTF-8 源程序中的 U+3000 被 CONVSPACE 变成几个单字节空格；它在 UTF-8 中有三个字节，因此占三列（[utf8-source-columns](#utf8-source-columns)）。在 `NODBSPACE` 和 `CONVSPACE` 会转换它的地方，Cobaltite 保留原样，并在空格个数有影响的地方拒绝（序号区或标志区、字面量中、该行其他文本之前）；DBCS 编码中仍是两个空格。

- CONVSPACE“converts double-byte space characters in COBOL source files to single-byte spaces on input”，并且“only has an effect when the DBSPACE Compiler directive is off”：没有个数，也没有编码。
  - Visual COBOL 8.0 和 11.0（日文，`HRCDRHCDIR26`，本地）；Object COBOL 4.1、Server Express 2.0、4.0 SP2 和 5.1 的 cyadir（本地）；Enterprise Developer 12.0 英文（`flt1742953116941_1`，docs-be.rocketsoftware.com，2026-12-22 获取）：文字相同。
- DBSPACE：`NODBSPACE` 时“the double-byte space character was two ASCII space characters (x"2020")”。这是 DBCS 编码的两个字节对应两个字节；没有讲 UTF-8。
  - Visual COBOL 11.0 日文 `HRCDRHCDIR2J`（本地）；Enterprise Developer 12.0 英文 `scz1742953135728_1`（2026-12-22 获取）。
- `SOURCE-ENCODING`（Visual COBOL 12.0，`eY4vVVGe4sV0CftO_viVtA`，`reference/micro-focus/t0172/`）：只有编码，没有讲双字节空格。
- Enterprise Developer 12.0 的两个页面保存在 `reference/micro-focus/t0218/`。
- 未找到结果：上述页面中的“UTF”（只有 HTML 的字符集，以及 Server Express 4.0 SP2 cyadir 中国家数据的 UTF-16）。
- 未采用：像 x"2020" 那样每个字节一个空格，变成三个。这样列不变，但没有页面这样说；变成两个则行的其余部分相对各区域左移一列。
- 测试：`double_byte_spaces_of_the_source`（crates/cobaltite-interp/tests/micro_focus.rs）。

<a id="not-on-size-error-alone-ibm"></a>

## IBM：发生大小错误时只有 NOT ON SIZE ERROR，第三方资料与勘误（2026-12-22，T0225）

证据支持 IBM Enterprise COBOL 为“保持不变”（keep）：IBM 自己的 COBOL/370 按 CCVS85 4.2 认证且没有不符合项，而该版 NC170A 等十个程序要求目标保持不变。没有 IBM 文字明说这一点；Language Reference 只说“ON SIZE ERROR phrase is not specified”时“truncation”。本节补充 [只有 NOT ON SIZE ERROR](#not-on-size-error-alone)（T0220）的记录。

- **ANSI X3.23b-1993 = ISO 1989:1985/Amd 2:1994**，IBM 声称支持的勘误修正案（FIPS PUB 21-4B，`reference/iso/fips-21-4b-ansi-x3.23b-1993.pdf`）。它对第 VI 部分的修改不涉及 6.4.2（VI-67、VI-68），只增加了 B-28 第 45 项和 B-35 第 8 项“Size error condition without ON SIZE ERROR phrase”：“If a size error condition occurs and an ON SIZE ERROR phrase has not been specified, the program will continue and the value of any affected resultant identifier is undefined.” 理由讲的是控制转移，没有提到 NOT ON SIZE ERROR。所以该修正案没有解决只有 NOT 的情况；FCD 1989:2001 D.1 第 17 项仍称规则“not clear”。
- **NIST Validated Products List 1994 No. 4**（NISTIR 5510，1994 年 10 月）和 **1995 No. 4**（NISTIR 5731），`reference/iso/nistir-*.pdf`：
  - 2.5：当前 COBOL 测试套件为“COBOL 85 (CCVS85) 4.2 PB93-504918”。
  - 2.4：只有在“no new version of the validation system has been officially released during the interim period”时证书才可不重测而延长。
  - 2.7.1“Language processors with certificates – no nonconformities”，两册均在第 2-8 页：“IBM SAA AD/CYCLE COBOL/370 Version 1 Release 1”，High 子集，NIST-94/1081 和 NIST-94/1082（1994），NIST-94/1923（有效期至 1996-06-01）。
  - CCVS85 4.2（“COBOL 85 VERSION 4.2, Apr 1993”）的 NC170A MPY-TEST-F2-23：MULTIPLY 999999 BY 999999 GIVING PIC 99 的目标、只写 NOT ON SIZE ERROR，要求目标仍为 0；截断会得到 01。NC 属于核心模块，每个子集都测试。
  - 因此 Enterprise COBOL 的前身 COBOL/370 保持了目标不变。网上没有找到 VSR（含测试细节），所用套件版本是按日期和 2.4 的规则推断的。
- **NISTIR 5103**（VPL 1993 No. 1）：COBOL/370 V1R1 NIST-93/1021 和 93/1022，High，NONCONFORMITIES 栏没有“Yes”；当时列出的套件为 CCVS85 3.1，因此不能说明只有 NOT 的测试。
- **这里所有版本的 IBM Language Reference 都有同一句**：“If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply and the value of the affected resultant identifier is computed.” COBOL/VSE 1.1（SC26-8073-02）、COBOL for OS/390 & VM 2.2（SC26-9046-04）、Enterprise COBOL 3.2、3.4、4.1、4.2、5.2、6.1、6.2、6.3、6.4（第 296-297 页）、COBOL for Linux x86 1.2，以及在线的 Enterprise COBOL 6.5（`SS6SG3_6.5/lr/ref/rlpdssiz.html`，2026-12-22 获取）。都没有针对“只有 NOT 且发生大小错误”的句子。
- **同书中指向“进行检查”的线索**：命令语句列表只在“Without the ON SIZE ERROR or the NOT ON SIZE ERROR phrase”时把 ADD、COMPUTE、DIVIDE、MULTIPLY、SUBTRACT 算作命令语句（6.4 LR）；表 32 用“a SIZE ERROR clause”；附录 H 声称支持 ISO 1989:1985 及 AMD1、AMD2，“All required modules are supported at the highest level”。
- **IBM i（不是 z/OS）**：COBOL/400 V3R0M5 Reference 第 189 页：没有 ON SIZE ERROR 时“the value of the affected resultant identifier is unpredictable”；ILE COBOL 7.3 第 252 页为 ANSI 的措辞。COBOL/400 V2R2（NIST-92/2071）和 V3R1（NIST-94/2121）也列为 Intermediate、没有不符合项。
- **搜索而没有结果**：
  - 本地 `reference/ibm`：Enterprise COBOL 6.4 Programming Guide（第 34 页“If you do not specify the ON SIZE ERROR phrase, the assignment is carried out with truncation”；“Handling errors in arithmetic operations”只提 ON SIZE ERROR）、6.2 和 4.2 的 Programming Guide、6.4 Migration Guide 和 COBOL for OS/390 & VM 2.2 Migration Guide（只有 DIVIDE 和 MULTIPLY 中间结果的变化）、6.4 Performance Tuning Guide、FLAGSTD 分类（6.4 PG 表 125：没有 NOT SIZE 的分类）、OS/VS COBOL 2.4（没有 NOT 短语）、日文 3.1 和 6.1 LR（pdftotext 丢失日文文字）；
  - COBOL/VSE Migration Guide GC26-8070-00（public.dhe.ibm.com）：只有 DIVIDE 和 MULTIPLY 的中间结果；
  - IBM COBOL for MVS & VM Release 2 的发布公告（public.dhe.ibm.com `cobolwpl.txt`）：“meets the specifications of ... FIPS Publication 21-3”，没有关于 SIZE ERROR 的内容；
  - `reference/ibm/support` 的 APAR 以及网上的 APAR（PH47833、PH48674、PH49828：19 位二进制/压缩十进制结果时 ON SIZE ERROR 未执行；没有关于只有 NOT ON SIZE ERROR 的）；
  - VS COBOL II Language Reference GC26-4047：bitsavers（`pdf/IndexByDate.txt`）没有，网上搜索也没有找到；COBOL/370 Language Reference：没有找到；
  - NISTIR 5693（VPL 1995 No. 3）：nvlpubs 返回 404；VSR NIST-94/1081、1082、1923：没有找到（NTIS、DTIC、网上）；
  - 网上搜索（2026-12-22，7 次）：IBM 文档、IBM-MAIN、ibmmainframes、教程网站（mainframestechhelp、ibmmainframer、datafield.dev、srinimf）：没有一处说明 IBM 在只有 NOT 且发生大小错误时怎么做；
  - ibm.com/docs 的 API（`/docs/api/v1/content/...`）：对 curl 返回 403，改用抓取工具读取该页面。

## IBM、GnuCOBOL 和 Micro Focus：审查中没有结果的指令（T0200，2026-12-22）

T0200 审查被拒绝的 IBM、GnuCOBOL 和 OpenESQL 指令时，下列各项没有找到页面，仍被拒绝（报错）。

- Micro Focus 的 `CBL` 和 `PROCESS` 语句：在 `reference/micro-focus/**/*.htm*` 中搜索 "CBL 文"、"PROCESS 文"、"CBL/PROCESS" 和 "PROCESS statement"，只找到 Enterprise Developer 5.0 到 11.0 目录（`mf-toc.html`）的条目，都与 Micro Focus 的指令无关。网络搜索只找到 IBM 的 PROCESS (CBL) 页面和 Micro Focus 的 `$SET` 页面（HHBUCHCOMP08）。
- Micro Focus 的 `>>TURN`、`>>PROPAGATE`、`>>CALL-CONVENTION`、`LEAP-SECOND`：在 Visual COBOL 8.0 和 11.0（日文）的页面和 `toc.tsv` 中都没有。
- IBM `SQL('...')` 的 Db2 SQL 处理选项（`APOSTSQL`、`DATE`、`DEC`、`STDSQL`、`CONNECT` 等）：`reference/` 中没有 Db2 for z/OS 手册；那个只读任务没有下载。

## 作为 CALL 实参的 NULL，以及默认上下文中的 SQLROWIDGET（T0023，2026-12-23）

GnuCOBOL 接受 `NULL` 作为 `CALL` 的实参（`-std=cobol85` 和 `xopen` 除外），并为它传递空地址；RM/COBOL 允许它，但没有说明传递什么；Micro Focus、IBM、Fujitsu、Hitachi、ANSI 1985 和 ISO 的手册在 Cobaltite 所支持的格式中都不允许它。Pro\*COBOL 用于 `SQLROWIDGET` 默认上下文的 `NULL` 就是这个空地址，其手册为不接受它的编译器给出了 `BY VALUE` 的 0（[compatibility.md](../dialects/compatibility/README.md#作为-call-实参的-null)、[input.md](../using/input/sql.md#sqlrowidget)）。

- Pro\*COBOL Programmer's Guide 10.2，4-26 和 4-27（26ai 的 4.8.1 相同）："To use the default context, pass the figurative constant NULL as the first parameter in the call to SQLROWIDGET"，以及 "If your compiler does not allow using the figurative constant NULL in a CALL statement, you can declare a variable with picture S9(9) COMP VALUE 0 and use that with the BY VALUE clause"：例程得到的是空地址。
- Micro Focus，Visual COBOL 和 Enterprise Developer 4.0 至 11.0 的 HRLHLHPDF804（CALL 语句，日文，`reference/micro-focus/*/HRLHLHPDF804.html`）："literal-3, literal-4 および literal-5 は、表意定数であってはならない"，即语法图（11.0 的 GUID-53ED6D97）中 BY REFERENCE、BY CONTENT 和 BY VALUE 的字面量。Enterprise Developer 2.1 和 Server Express 6.0（英文）："Literal-1, literal-2, and literal-3 cannot be a figurative constant"。同一页：OMITTED "is equivalent to passing a null address"，"identical to BY VALUE 0"。
- Micro Focus，Visual COBOL 11.0 的 HRLHLHCLANU014F004（表意常量）：NULL 和 NULLS 是表意常量，表示不含地址的指针。
- IBM Enterprise COBOL for z/OS 6.4 Language Reference，CALL 语句，318 至 322 页：BY REFERENCE 不接受字面量；BY CONTENT 的 literal-2 为 "A figurative constant (except ALL literal or NULL/NULLS)"；BY VALUE 的 literal-3 为数值字面量、ZERO、一个字符或单字节表意常量（SPACE、QUOTE、HIGH-VALUE、LOW-VALUE）。COBOL for Linux on x86 1.2 Language Reference（SC28-3117-01）相同。
- Fujitsu NetCOBOL 12.2 Language Reference（B1WD-3477-04ENZ0），6.4.6：BY REFERENCE 和 BY VALUE 只接受标识符；BY CONTENT 的 literal-2 "must be a nonnumeric literal, hexadecimal nonnumeric literal, or national nonnumeric literal"。
- ISO/IEC 1989 CD 1.2（2009），8.4.2.10.2：NULL "may be used only as a sending operand in an INITIALIZE or a SET statement; as an argument in a program-prototype format CALL statement, a function-prototype format function activation, or a method invocation; or in a pointer-or-object-reference relation condition"。在那里它 "references a data item of category data-pointer that contains the null address"（8.4.2.10.3）。
- GnuCOBOL 3.2，2026-12-23 用 cobc 实测：`CALL 'CALLEE' USING NULL R`、`BY REFERENCE NULL`、`BY CONTENT NULL` 和 `NULLS`，在 `-std=default`、`mf`、`ibm`、`cobol2014` 和 `rm` 下，被调程序看到其形参的 `ADDRESS OF` 为 NULL。`BY VALUE NULL` 生成带 `*(NULL)` 的 C 代码，gcc 拒绝（"invalid use of void expression"），`-std=rm` 除外。GnuCOBOL 手册中有 `call "CBL_GC_HOSTED" using null "argc"`。
- Hitachi COBOL2002 言語 拡張仕様編，04-70（3021-3-605-60），16.3.2（带 BY VALUE 的 CALL），语法规则 3：`BY VALUE` 的常量是字母数字常量、数值常量或 ZERO，没有 NULL。T0024（2026-12-23）更正：同一本书的 25.4.5 允许 `NULL` 作为 `BY VALUE` 的常量，25.1.4 (e) 也是如此；只有 `BY REFERENCE` 和 `BY CONTENT` 不接受它（[hitachi-call-constants](#hitachi-call-constants)）。
- RM/COBOL Language Reference Manual 第二版（版本 12）：NULL "may only be used in VALUE clauses associated with a pointer data item, in relation conditions involving another pointer item, in the USING phrase of the CALL statement, ..."（p. 26）；不带短语的字面量以 BY CONTENT 传递（p. 282）；CALL 的格式有 BY REFERENCE 和 BY CONTENT，没有 BY VALUE，OMITTED 的操作数 "have a null address"（p. 281）；"A pointer is a 24-byte structure that includes address, offset, and length fields"，取决于实现（p. 145）。以 BY CONTENT 传递的 NULL 在这 24 个字节中是什么没有说明，所以不支持。
- IBM Enterprise COBOL for z/OS 6.4 Programming Guide，"Testing for OMITTED arguments"，p. 567："you can test whether an argument was passed as OMITTED by comparing the address of the corresponding parameter to NULL"；Language Reference 只说 "Indicates that no argument is passed"。
- ANSI X3.23-1985，4.2.2.2.3（IV-10）：表意常量是 ZERO、SPACE、HIGH-VALUE、LOW-VALUE、QUOTE 和 ALL literal（以及符号字符），没有 NULL。
- GnuCOBOL 3.2，2026-12-23 用 cobc 对同一程序的更多实测：`-std=mvs`、`gcos`、`cobol2002`、`bs2000`、`acu`、`realia` 和 `mf-strict`：空地址（`NONE ABCD`；`acu` 和 `realia` 用 `DISPLAY ... UPON SYSOUT`，因为它们的 `DISPLAY` 会打开终端）。`-std=cobol85` 和 `xopen`："'NULL' is not defined, but is a reserved word in another dialect"。`-std=ibm-strict`：`USING NULL R` 传递空地址，`BY CONTENT NULL` 报 "syntax error, unexpected Identifier, expecting CONTENT or REFERENCE or VALUE"，与 IBM 的页面一致；Cobaltite 没有 `ibm-strict` 的规则。
- `compile --dialect gc` 曾拒绝 `01 MY-ROWID SQL-ROWID.`（"not supported: 01 MY-ROWID SQL-ROWID."）：在 GnuCOBOL 中每个没有 VALUE 的数据项都有初始值，而 Pro\*COBOL 的句柄是指针数据项，却被送去用 SPACE 或 ZERO 清空，指针不能接受这些值，而不是像指针那样初始为空。这是 Cobaltite 的缺陷，已在 crates/cobaltite-ir/src/lower.rs 中修复（`is_sql_handle`）；手册没有给这些数据项 VALUE（G 10.2，4-12，E-7）。

<a id="characters-written-as-another"></a>

## 代码解码成另一个字符的字符：¥、‾、− 和 ISO-2022-JP 的半角片假名（T0313，2026-12-23）

编码器给出的代码解码后变成另一个字符的，Cobaltite 不为它写出代码：Shift_JIS 和 EUC-JP 中的 ¥（U+00A5）、‾（U+203E）和 −（U+2212），ISO-2022-JP 中的 − 和半角片假名（[input.md](../using/input/README.md#characters-written-as-another)）。COBOL 手册都未提及这些字符，编码标准提到了。

- WHATWG Encoding Standard，2026-12-21 版（`reference/whatwg/encoding-standard.html`），12.3.2 "Shift_JIS encoder"："If codePoint is U+00A5 (¥), then return byte 0x5C. If codePoint is U+203E (‾), then return byte 0x7E. … If codePoint is U+2212 (−), then set it to U+FF0D (－)." 12.1.2 "EUC-JP encoder" 有同样的三步。解码器（12.1.1、12.3.1）把 ASCII 字节返回为同值的码点，因此 X'5C' 是 U+005C，X'7E' 是 U+007E；X'817C' 和 X'A1DD' 是 U+FF0D（index jis0208）。
- 同一标准的 12.2.2 "ISO-2022-JP encoder"：¥ 和 ‾ 是 Roman 状态（JIS X 0201）的 X'5C' 和 X'7E'，其解码器读回 ¥ 和 ‾；− 在那里也被换成 U+FF0D，半角片假名（U+FF61 至 U+FF9F）被换成 index ISO-2022-JP katakana 的码点，即 JIS X 0208 的全角片假名（ｱ 换成 ア，U+30A2），因为它没有 JIS X 0201 片假名的状态。
- Microsoft CP932 to Unicode table 2.01，1998-04-15（unicode.org `Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT`，`reference/unicode/vendors/CP932.TXT`）：0x5C 是 U+005C，0x7E 是 U+007E，0x817C 是 U+FF0D；U+00A5、U+203E 和 U+2212 不在任何一行。
- Java 运行时原本就只有其解码器的代码（`Cobol.codesOf`，供 `bytesIn` 和类库的名字使用），所以拒绝这三个字符，而 cobaltite-core 的 `encode_with` 写出 X'5C'、X'7E' 和 X'817C'（T0311 发现）。修改的是 core；现在 Rust 和 Java 的字节一致。
- 未采用：unicode.org 已废弃的 JIS X 0208 Shift_JIS 表（`OBSOLETE/EASTASIA/JIS/SHIFTJIS.TXT`），它把 X'5C' 读成 ¥（JIS X 0201 罗马字）。Cobaltite 按 WHATWG 标准（即 CP932 的映射）解码 Shift_JIS，只在它所用的解码器能回到该字符时才写出代码。

<a id="ibm-6-5-manuals"></a>
## IBM Enterprise COBOL 6.5：手册，以及相对 6.4 的变化（T0013，2026-12-23）

Enterprise COBOL for z/OS 6.5（2025）的英文迁移指南（GC27-8715-04，2026 年 5 月 31 日更新版）和日文语言参考（© 1991, 2025）都在 `reference/ibm/` 中，均取自 Wayback Machine；英文语言参考（SC27-8713-04）也在那里，只有带窗口的浏览器才能取得（见[下文](#missing-manuals-browser)）。保留字与 6.4 相同；上下文相关字增加了三个。

- **文件的来源。** `publibfp.dhe.ibm.com/epubs/pdf/igy6lr50.pdf`、`igy6mg50.pdf` 和 `igy6pg50.pdf` 返回 404（6.4 的文件名是 `igy6lr40` 等）。`www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`、`mg.pdf`、`pgmvs.pdf`、`download/cobolv6r5_en.zip` 和 `Local_build_files/pdfversion.html` 对 curl 返回 “IBM notice” 页面（HTTP 403）。IBM Support 页面 “Enterprise COBOL for z/OS documentation library”（`ibm.com/support/pages/node/611415`）列出了这些地址，并写明语言参考为 SC27-8713-04。
- **Wayback Machine，2026-12-23。** 有 `docs/en/SS6SG3_6.5/pdf/mg.pdf`（2026-06-07）、`pgmvs.pdf`、`msg.pdf` 和 `Ent_COBOL_zos_6_5_LPS.pdf`，以及 `docs/ja/SS6SG3_6.5/pdf/` 下的 `lrmvs.pdf`（2026-06-08）、`mg.pdf`、`pgmvs.pdf`、`cg.pdf`、`perfguide.pdf` 和 `msg.pdf`。没有英文的 `lrmvs.pdf`（`SS6SG3_6.5` 和 `SS6SG3_6.5.0` 下都没有），也没有文档的 zip。6.5 下的日文 `mg.pdf` 是 6.4 的迁移指南（GC27-8715-03，2022），没有保留。编程指南没有下载。
- **变更摘要只写到 6.4。** 6.5 迁移指南的 “Summary of changes”（pp. xvi-xvii）和在线 6.5 语言参考的同名页面（`SS6SG3_6.5/lr/rlsummvs.html`，用 web fetch 读取）只列出 6.4 及其 PTF。6.5 新增的内容在页面 “What's new in Enterprise COBOL for z/OS 6.5 and COBOL 6.5 with PTFs installed”（`SS6SG3_6.5/new/sum.html`，用 web fetch 读取）。

6.5 在语言上新增的内容，页码为日文语言参考（2025）的页码：

- `TYPEDEF` 和 `TYPE` 子句，即用户定义类型（p. 65；`TYPEDEF` p. 242，`TYPE` pp. 243-244）。`TYPEDEF ... STRONG` 和限定类型的指针随 PTF PH73209（2026 年 9 月）加入，只在在线文档中。
- 用 `::` 从最高层向下限定，如 `Move space to A::B::C`（pp. 49-50、69-76），索引名也可以，如 `Set mytab2::idx1 to 7`（p. 79）。
- `PROCEDURE DIVISION USING` 中 `BY REFERENCE` 之后的 `OPTIONAL`（pp. 267、269），以及省略实参条件 `data-name-1 IS [NOT] OMITTED`（p. 291）。
- `JSON GENERATE` 的 `COUNT BYTES identifier-11`（pp. 379、383）。
- `FUNCTION ULENGTH` 的两个可选实参（pp. 669-670）。
- VSAMDB 文件，即 VSAM 中的 JSON 文档（pp. 142-146 以及各文件语句）。
- 只在在线文档中、晚于日文版的 PTF：指令 `PUSH` 和 `POP`（PH73031），UTF-8 与数值项的 `MOVE` 和比较（PH69556）。
- 编译选项，不是语法：`ARCH(15)`，去掉 `ARCH(10)`，默认 `ARCH(11)`；`TUNE` 相同（迁移指南 p. 187）；`SMARTBIN(NAMES|NONAMES)`；`ADATA(EMBEDDED|SEPARATE)`（PH70635）；`TERM(SOURCELINE)`（PH72005）。`cjbuild` 向数据集输出 DLL 时不再加 “LIB” 前缀（迁移指南 p. 189）。

保留字，6.4 与 6.5 的比较：

- **保留字表没有变化。** 6.4 语言参考（SC27-8713-03，Table 83，pp. 761-778）的 61 个潜在保留字和 52 个仅标准保留字，与在线 6.5 页面 “Reserved words”（用 web fetch 读取）相同。日文 6.5 语言参考（pp. 773-787）中能读出的行列相同；有 49 行的单词用了 pdftotext 没有 CMap 就读不出的字体，其数目与日文版缺少的 6.4 单词数相同。
- **`TYPEDEF` 在 6.5 中仍是潜在保留字**，尽管 6.5 已有该子句：日文语言参考 p. 786、在线页面，以及迁移指南，其中 `TYPEDEF` 和 `::` 为 RFD，即 “reserved for future development”（附录 B，pp. 295 和 298）。`TYPE`、`OPTIONAL` 和 `OMITTED` 在 6.4 中已是保留字。`STRONG` 不在表中。
- **上下文相关字。** 6.4（Table 84，p. 779）有 18 个。日文 6.5 版（p. 788）增加了 `IGNORING`（`JSON PARSE`）；在线页面还增加了 `CODEPAGE`（`ENCODING` 短语）和 `STRONG`（`TYPEDEF` 子句）。`CODEPAGE` 和 `IGNORING` 在 6.4 版的语法中已有，只是没有列入表中。

用 curl 访问上述地址，以及在 Wayback Machine 的 en、de、zh、es、it、ko、pt-br 和 zh-tw 各语言版本下，都取不到英文 6.5 语言参考（fr 时存档服务离线）。

<a id="national-items-of-other-dialects"></a>

## 其他方言：国家字符、DBCS 和 PIC U 数据项（T0042，2026-12-23）

NetCOBOL、COBOL2002、ILE COBOL、ACUCOBOL-GT、RM/COBOL、ISO 草案和 Enterprise COBOL 6.4 的手册回答了国家字符、DBCS 和 `PIC U` 数据项采用哪种编码；结论见 [compatibility.md](../dialects/compatibility/execution.md#其他方言的国家字符和-dbcs-数据项)。有两点仍不明确。

- **在 `reference/` 中阅读并得到答案的。**
  - NetCOBOL：Language Reference 12.2（B1WD-3477-04ENZ0），1.2.3.4、1.2.4、4.2.3.4、5.4.4、5.4.9 和 6.3.4；User's Guide V13.0 Windows（B1WD-3698-01Z0），6.2.3、6.2.4、6.3、A.3.14、A.3.36、A.3.42 和 M.4.1。
  - COBOL2002：言語 拡張仕様編 04-70（3021-3-605-60），1.2、1.2.1、表 1-1、1.6.4、1.6.5、24.3.5 和 25.5.1；使用の手引 手引編（3021-3-602-50），第 27 章。
  - ILE COBOL Language Reference 7.3（SC09-2539-09），pp. 7–11、34、180、186 和 240。
  - ACUCOBOL-GT 8.1.3 Reference Manual（p. 5-52）和 Appendices（B-10、B-11、H-44、H-107）；extend 9.0 至 10.2 的发行说明（10.1 的 ECN-4363）。
  - RM/COBOL 12 Language Reference（pp. 124、140）和 User's Guide（p. 374）。
  - ISO/IEC FCD 1989:2001 和 2009 年的 CD 1.2，8.1.1。
  - Enterprise COBOL 6.4 Language Reference，pp. 7–8，以及 Programming Guide，CODEPAGE，pp. 353–354；拒绝 `PIC U` 时（T0333）引用 Language Reference 的 p. 176（每字符 4 字节）、p. 195（`DYNAMIC LENGTH`）和 p. 207（`BYTE-LENGTH`）。
  - ANSI X3.23-1985（FIPS PUB 21-2），5.9.4，p. VI-29：数据有五种类别，其中没有国家字符（T0333）。
- **下载的。** NetCOBOL V12.2 User's Guide Linux(64)，J2UL-2305-03Z0，来自 resources.global.fujitsu（200，PDF），用于 Linux 上 `ENCODE` 的默认值；保存为 `reference/fujitsu/j2ul-2305-03z0.pdf`。同一文件在 software.fujitsu.com 和 www.fujitsu.com/jp 返回的是 Vercel 安全检查页面而不是 PDF，Wayback Machine 没有快照（`2024id_`）。
- **查过但没有结果。**
  - ACUCOBOL-GT：在 8.1.3 的 Reference Manual 和 Appendices 中查「national」「PIC N」「DBCS」「double-byte」「UTF-16」：没有国家字符数据项。www.microfocus.com 上 extend-acucobol 9.2.5 的页面（BKRFRFDATAS043、BKUSUSCOMPUS2.2.10）重定向后返回「Access Denied」；网络搜索没有找到 docs.rocketsoftware.com 上关于 ACUCOBOL-GT 国家字符数据项的页面。
  - RM/COBOL 12：在 Language Reference 和 User's Guide 中查「national」「PIC N」「unicode」「UTF-16」：只有 TERM-ATTR 的终端 DBCS。
  - COBOL2002：不指定 `-UniObjGen` 和 `-JPN,V3JPNSpace` 时的国家字符空格只由 24.3.5 的示例给出，而该选项的说明还提到 `-CompatiV3`；1.2.1 和表 1-1 只对 `-UniObjGen` 给出它。AIX 的 EUC 环境下 `PIC N` 的编码没有给出（25.5.1 只列出函数）。标准仕様編不在 `reference/` 中（见上文 [Hitachi：標準仕様編](#hitachi-functions)）。
  - Hitachi 和 Fujitsu：`reference/` 中它们的手册都没有 `PIC U`。

<a id="hitachi-call-constants"></a>

## 日立 COBOL2002：作为 CALL 实参的常量（T0024，2026-12-23）

標準仕様編 的 CALL 语句（10.8.4）仍然无法获得，但 拡張仕様編 的 25.4.5 说明了 CALL 接受哪些常量：`BY CONTENT` 和 `BY VALUE` 接受，`BY REFERENCE` 不接受，`NULL` 只用于 `BY VALUE`。以前的理解（常量只在 `BY VALUE` 中、没有 `NULL`，依据 16.3.2）是错的。结论：[compatibility.md](../dialects/compatibility/README.md#constants-as-arguments-of-call-in-cobol2002)。

- **找到的。**
  - 04-70 的言語 拡張仕様編（3021-3-605-60），25.4.5「CALL 文の引数指定の拡張」，p. 502：格式中 `定数3` 在 `BY CONTENT` 下，`定数4` 在 `BY VALUE` 下；语法规则 1「定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる」；一般规则 3：`定数3` 以 `[BY REFERENCE]` 接收，「(a) 英数字定数：指定した定数と同じ長さの項目 (b) 数字定数／表意定数 ZERO：4 バイトの 2 進項目 (c) 浮動小数点定数：USAGE COMP-2 の項目」。它引用「標準仕様編 10.8.4 CALL 文」。
  - 3021-3-605-40（p. 426）和 -50（p. 503）的 25.4.5，3020-3-D45-Q0（2017；PDF 和 HTML 页 GD450550，图 ZU352700.GIF）的 26.4.5，3020-3-D45-J0（2013；HTML 页 GD450532，同一个图重新绘制）的 24.4.5，文字相同。
  - 25.1.4 表意定数（POINTER 項目），一般规则 1 (e)：NULL 可以写在「CALL 文，INVOKE 文の BY VALUE に指定する定数」中（04-70 p. 484；-Q0 的 26.1.4，GD450535；-J0 的 24.1.4，GD450517）。
  - 使用の手引 手引編 3021-3-602-50，17.1.3 (2)「CALL 文での定数指定の引数」，pp. 345-346，-30 和 -40 相同：「数字定数，および ZERO は 4 バイトの 2 進形式」「浮動小数点数字定数は，倍精度浮動小数点形式」「AIX(32)，Linux(x86)の場合，NULL はポインタ（4 バイト 2 進形式）」「AIX(64)，Linux(x64)の場合，NULL はポインタ（8 バイト 2 進形式）」；表 17-1 说明每种常量可以对应哪些接收数据项，`NULL` 为索引、地址和指针数据项。该页只讲 `BY VALUE`，也没有给出 Windows 上 `NULL` 的大小。
  - 3020-3-D45-Q0 中引用 10.8.4 的其他页只补充了：USING 中的浮点数据项（6.8.2 (3)）、19 至 38 位的数据项（21.9.5、21.11.2）、动态长度数据项（22.6.2）、OLE 对象（18.4 (2)）、程序名（26.1.6）、`NULL`（26.1.4），以及 `-UscoreStart` 下以下划线开头的常量（26.4.6）。使用の手引 引用 10.8.4 (3) 只是为了 CALL 中的异常。
- **查过但没有结果**（找 10.8.4 本身）：
  - `reference/hitachi/`（七个 COBOL2002 PDF）的全部文字，找「10.8.4」：只有上面的引用。
  - 网络搜索，2026-12-23：「COBOL2002 言語 標準仕様編 CALL文 10.8.4」「site:itpfdoc.hitachi.co.jp COBOL2002 CALL文 BY CONTENT 定数」「"標準仕様編" COBOL2002 日立 CALL文 PDF」「日立 COBOL85 言語 マニュアル CALL文 itpfdoc」「itpfdoc.hitachi.co.jp manuals link cobol_CDRM」：只有 拡張仕様編、使用の手引 和 ユーザーズガイド 的各版本。
  - https://itpfdoc.hitachi.co.jp/manuals/link/cobol_CDRM3203A0/，一张 CD-ROM 的文件：只知道 `WUSERS2/c3D4290.PDF`（使用の手引 手引編 3000-3-D42-90，2011，UNIX；其文字层没有可用的日文）；该文件夹回答 302，转到一个回答 401 的列表。猜测的名字（`WUSERS1`、`WUSERS3`、`WLANG`、`WSTD`、`WEXT`、`WGRAM`、`WREF` 等，配 `c3D40`…`c3D45` + `90`）：404。Wayback CDX 中 `itpfdoc.hitachi.co.jp/manuals/link/`：`cobol_CDRM3203A0` 下只有那个 PDF 和 `WUSERS2.epub`。
  - https://itpfdoc.hitachi.co.jp/manuals/3000/ 下 3000-3-D40、D41、D43 和 D44 的 PDF（版本 10 至 90 和 A0 至 M0）：404。
  - 2026-12-17 和 -18 对 標準仕様編 的搜索（[hitachi-functions](#hitachi-functions)）没有重复。
- **下载的。** `reference/hitachi/3020-3-d45-j0/` 和 `3020-3-d45-q0/`：上面的 HTML 页及其图，以及目录页 GD450001。
- **对 Cobaltite 的意义。** 已在 T0339 中完成：`calls.numeric-literals = "hitachi"` 接受 `BY CONTENT` 的常量，拒绝 `BY REFERENCE` 的常量；`calls.null-arguments = "pointer-by-value"` 只在 `BY VALUE` 中接受 `NULL`，理由引用 25.4.5（[compatibility.md](../dialects/compatibility/README.md#constants-as-arguments-of-call-in-cobol2002)）。表 17-1 随后从 3021-3-602-50 渲染后的第 345-346 页读取，因为其文本层没有日文。

<a id="ibm-numcheck-arith-extend-gnucobol-callfh-remove"></a>

## IBM 带 ABD 的 NUMCHECK 与 ARITH(EXTEND) 下的浮点，GnuCOBOL 的 CALLFH 与 REMOVE（T0047，2026-12-23）

带 `ABD` 的 `NUMCHECK` 仍被拒绝，二进制数据项和区位、压缩十进制数据项都是如此；`ARITH(EXTEND)` 下的浮点只在手册使其与 `ARITH(COMPAT)` 相同之处执行。GnuCOBOL 中单独的 `CALLFH` 和 `CALLFH"EXTFH"` 被接受，其他处理程序和 `REMOVE` 仍被拒绝（[compatibility.md](../dialects/compatibility/options.md#源程序中的选项)）。

- **NUMCHECK，手册所说。** 6.4 版 Programming Guide（SC27-8714-03）的 "NUMCHECK"，第 388-392 页：检查 "sending data items"，在每条语句使用数据之前；ZON、PAC、BIN（"similar to ON SIZE ERROR" 的代码，不含 COMP-5）、ALPHNUM、LAX、MSG 和 ABD；编译时发现无效的检查给出 "a compile-time error-level message"，且 "the check is removed regardless of whether MSG or ABD is in effect"；"There may be fewer messages at higher OPT levels"（第 389 页）。"Checking for incompatible data"，第 53-54 页：类别测试也按 NUMPROC 检查符号。
- **NUMCHECK，6.4 版 Migration Guide（GC27-8715-03）。** 第 xl 页（6.3 的变更）："invalid data found at compile time will produce a compile-time error message and the check will be removed"；第 172 页相同；第 xli 页的 PH08642（去掉多余检查，部分在编译时进行）、PH11667（TRUNC(BIN) 下的 BIN）。没有给出异常终止的 IGZ 消息。
- **NUMCHECK，没有说明的。** 下标、引用修饰符、DISPLAY 或比较的操作数、OCCURS DEPENDING ON 的对象、PERFORM TIMES 或 VARYING、SET 或 GO TO DEPENDING ON 是否是 "sending data item"；编译器在编译时发现并去掉哪些检查。检索过：6.4 版和 6.2 版 Programming Guide（SC27-8714-01）、6.4 版 Language Reference（没有 NUMCHECK）、6.4 版和 6.5 版 Migration Guide（GC27-8715-04）、6.4 版 Performance Tuning Guide（SC27-9202-02，第 22 页："IS NUMERIC class tests ... whenever a numeric data item is used as a sender"）。
- **ARITH(EXTEND)，手册所说。** 6.4 版 Programming Guide 第 794-800 页的 "Intermediate results and arithmetic precision" 和 "Floating-point data and intermediate results"：扩展模式下，"if all receivers and operands are COMP-1 data items and the expression contains no multiplication or exponentiation operations" 时用单精度，都是 COMP-1 或 COMP-2、至少一个 COMP-2 且没有这些运算时用长精度，"in all other cases, extended precision"；兼容模式下同一条件用单精度，否则用长精度。因此这两种情况在两个选项下计算相同，Cobaltite 执行它们。
- **ARITH(EXTEND)，没有说明的。** 扩展精度的每次运算保留多少位十六进制数字、如何舍入；定点接收项得到多少位数字（"Conversions and precision" 只给出 COMP-1 的 9 位和 COMP-2 的 18 位）；扩展精度下浮点函数的结果。检索范围同上；Principles of Operation（SA22-7832-13）描述指令，不说明编译器使用哪些指令。
- **GnuCOBOL 的 CALLFH，用 cobc 3.2 实测**（Windows MSYS2 版）：对 `$SET CALLFH`、`CALLFH"EXTFH"`、`CALLFH(EXTFH)`、`CALL-FH "EXTFH"` 和 `>>SET CALLFH"EXTFH"`，`cobc -C` 不生成任何 `cob_extfh_*` 调用，与没有时相同，`-fcallfh=EXTFH` 也一样；`CALLFH"MYFH"` 和 `CALLFH"extfh"` 会在每个 OPEN、WRITE、READ 和 CLOSE 时调用该程序（`cob_extfh_open (MYFH, …)`），没有它时链接失败。`NOCALLFH` 不会撤销之前的处理程序。GnuCOBOL 3.2 手册只有 "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module"；测试套件（`run_file.at`）用 `-fcallfh=EXTFH` 编译，"back to our own EXTFH entry point"，也用 C 处理程序 `TSTFH`。
- **GnuCOBOL 的 REMOVE，用 cobc 3.2 实测。** 任何 `$SET REMOVE`（"TITLE"、(TITLE)、非保留字；`-std=default`、`mf`、`ibm`）在 Windows 上使 cobc 以状态 127 结束且没有消息，在 Linux（EC2 版）上给出 "unknown (signal)" 和浮点异常。手册没有描述 REMOVE（只有 `-fno-reserved=word`）；`syn_misc.at` 称该形式有效，但所在测试因其他行而编译失败。

## 常量的分隔符：`&` 前后的空格和其他厂商（T0321，2026-12-23）

- **Micro Focus 当前页面。** Concatenation Expressions（HRLHLHCLANU014F006，Enterprise Developer 2.1 到 11.0）没有提到空格。Separators（HRLHLHCLANU904）列出了可以跟在闭定界符之后、位于开定界符之前的分隔符，其中没有 `&`。
- **Micro Focus 旧页面。** 为 MPE/iX 5.0 再版的 COBOL for UNIX Language Reference（`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-6.htm`，1994 年 4 月版）的 "Definition of the Concatenation Operator"：“&”，前后必须紧接分隔符空格。Net Express 3.0 的 `lrclan` 和 Mainframe Express 3.0 的 `lhclan` 与当前页面相同，没有空格的规则。
- **其他厂商。** ISO/IEC FCD 1989:2001 8.7.3（p. 120）；NetCOBOL V11.1 Language Reference 1.2.1（p. 3）；RM/COBOL 12 Language Reference Manual 的 Separators（p. 6、7），`&` 不是分隔符。
- **其他方言的分隔符和运算符。** ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4（p. 2-8、2-9）、p. 6-6；RM/COBOL 12 的 p. 6、7、205；NetCOBOL V11.1 的 p. 2、3、242；ILE COBOL 7.3（SC09-2539-09）的 p. 40、228；NonStop COBOL 862332-003 的 p. 58、274；IBM Enterprise COBOL 6.4 的 p. 50、267。
- **Hitachi。** `reference/hitachi/` 中的 COBOL2002 手册（扩展规格编 3021-3-605、使用手引 3021-3-602、3000-3-D55、3000-3-D70、3020-3-D45）除 VOS3 兼容选项（`-V3RecEased,QuoteCheck`）外没有提到分隔符。扩展规格编把标准语法交给《COBOL2002 言語 標準仕様編》；其相关手册为 3021-3-600 到 3021-3-609（PDF 中取不出书名），600 到 605 中唯一不在网上的 3021-3-604 被认为就是这一卷。itpfdoc.hitachi.co.jp（2026-12-23）上 3021-3-600（`3021360010`）、3021-3-601（`3021360110`）、3021-3-603（`3021360310`）和 3021-3-605（`3021360560`）的 HTML 可以访问，但 NN 为 00 到 99 的 `manuals/3021/30213604NN/INDEX.HTM` 和 NN 为 00 到 60 的 `H03604NN.PDF` 都返回 404；Wayback Machine 的 CDX 没有响应。3021-3-605-60 的前言（はじめに，`GD450002.HTM`）说 COBOL2002“支持 COBOL2002 规格（ISO/IEC 1989:2002）的主要功能”，指定 COBOL85 兼容选项时符合 ISO 85 的高级水准。因此按 PM 的决定（不接受未知的规则），Hitachi 按 ISO 2002 8.3.2 和 8.7 报告。

<a id="rm-run-rules"></a>
## RM/COBOL：执行程序的规则（T0040，2026-12-24）

所有程序都需要的 6 条规则已按 RM/COBOL 12 的手册确定；其余 23 条手册未说明，只拒绝依赖它们的部分（[RM-run.toml](../../../crates/cobaltite-rules/rules/RM-run.toml)）。

- **已确定**（Language Reference Manual 第二版，“LRM”；User's Guide 第二版，“UG”）：
  - `run.division-by-zero = "undefined"`：除以零“always causes a size error condition”，没有 SIZE ERROR 时目标“are undefined”（LRM p. 202）。
  - `run.invalid-zoned = "error"`，因此 `run.zoned-moves = "by-value"`：“No checking is done ... results are undefined”（LRM p. 203，Incompatible Data）。
  - `run.return-code = "s9(4)-binary"`：RETURN-CODE 是 `PICTURE S9999 COMP-4`（LRM p. 21）；索引数据项存放出现序号，因为 RM/COBOL“treats index data items as if they contained occurrence numbers”（LRM p. 407），占 4 个字节（UG p. 168）。
  - `run.data-without-value = "spaces"`：填充字符（默认为空格）在 WORKING-STORAGE 中没有 VALUE 的数据项里（F 选项，UG p. 205；FILL-CHARACTER，UG p. 367）。EXTERNAL 记录也是这样的数据项，而该规则把它们当作 LOW-VALUES，所以拒绝它们。
  - `run.length-digits = "as-needed"`：LENGTH OF“may be used wherever an integer literal may be used”（LRM p. 17；p. 149）。
- **未说明**，因此在需要处拒绝：
  - `run.arithmetic`：除 COMPUTE 外操作数合成长度最多 30 位（LRM pp. 201, 292），且“The maximum guaranteed precision for mathematical calculations is 36 decimal digits”，乘方为 18 位（UG p. 448）。商保留多少位小数、更长的中间结果如何截断，均未说明。只做加、减、乘且每个结果不超过 30 位的表达式，在该规则的任何取值下都精确计算，因此可以执行；除法、乘方和更长的结果被拒绝。
  - `run.comp-5`：COMP-5 是按机器字节顺序的 BINARY（LRM pp. 143-144），没有合适的取值。`run.program-names`：CALL 找名字“matches”的程序（UG p. 240），大小写是否有区别未说明，而作为单词的程序名其值为大写（LRM p. 21）。`run.accept`、`run.display-numbers`、`run.pointers`、每个文件都依赖的 5 条 `run.files.*` 规则，以及 RM/COBOL 没有对应功能的规则（函数、Debug、Report Writer、表的 SORT）：见 RM-run.toml。
- **关于算术，查找过但没有答案**：`reference/rm-cobol/` 中 7.5、8.0、9 的语言参考手册和 7.5、8.0、9 的用户指南（7.5 和 8.0 的 UG 同样是 36 位；“Arithmetic Statements”没有中间结果的说明），11 和 12.07 至 12.14 的补充文档以及 10.01 的 readme（关于算术只有 Table 20（p. 204）的更正，以及字节少于图片所需的二进制数据项的 SIZE ERROR 修复 1066808）。DIVIDE 处的说明，即商和被除数超过 19 位时“the accuracy of the REMAINDER data item may be greater than that obtainable by the use of a COMPUTE statement”（LRM p. 316；7.5 和 8.0 也有），暗示 COMPUTE 有限制，但没有说明。
- **测试**：`run_rules_from_the_manuals` 和 `run_rules_not_told`（cobaltite-rules，`tests/rm_cobol.rs`）；`programs_run_with_the_rules_of_rm_ug448`、`arithmetic_not_told_lrm_p201`、`incompatible_data_lrm_p203`、`bytes_of_index_data_items_lrm_p145`、`return_code_lrm_p21`、`refused_where_a_rule_is_not_told`、`files_not_told`（cobaltite-interp，`tests/rm_cobol.rs`）。

<a id="condition-name-relation-object-t0423"></a>
## 条件名作为关系条件的对象（T0423，2026-12-25）

条件名或开关状态名写在关系条件的对象位置，如 `IF A = F-ON`、`A = 3 OR = F-ON` 或 `EVALUATE A WHEN = F-ON`，会在执行任何内容之前被拒绝。T0423 之前它被当作单独的条件执行，比较被丢掉。对 GnuCOBOL，cobc 3.2 接受的写法是点 `UDT044`（[unspecified-behaviour.md](../unspecified-behaviour.md)）。

- **规则**：关系条件的操作数是标识符、常量、算术表达式（以及索引名）；条件名都不是。
  - Micro Focus：Relation Condition，HRLHLHPDF60A（ED 2.1 en）。
  - ANSI X3.23-1985 6.3.1.1，VI-54；ISO/IEC FCD 1989:2001 8.8.4.1.1.1。
  - IBM Enterprise COBOL 4.2 Language Reference，“General relation conditions”，p. 279。
  - ACUCOBOL-GT 8.1.3 Reference Manual，6.3.1，pp. 6-8 至 6-9（“an arithmetic expression, a data name, or a literal”）。
  - GnuCOBOL：GnuCOBOL Manual 3.2-dev 没有关系条件一节。
  - 其他方言：拒绝，消息中列出查过的手册。
- **GnuCOBOL 3.2**，以 -std=default、mf、ibm、cobol85 实测；开关以 `COB_SWITCH_1` 关和开各测一次：
  - 只取该条件，丢掉运算符及其 NOT，没有警告（`UDT044`）：缩写之后的条件名，`A = 3 OR = C`、`A = 3 OR NOT = C`、`A = 3 AND = C`、`A > 3 OR < C`、`A = 3 OR NOT < C`；开关状态名在 `A = S`、`NOT A = S`、`(A = S)`、`NOT (A = S)`、`A NOT = S`、`A > S`、`A = 3 OR (A = S)`、`A = 3 OR NOT A = S`、`A = 3 OR [NOT] = S`、`EVALUATE A WHEN = S`、`WHEN NOT = S` 中。
  - “invalid expression: unfinished expression”：带主语的条件名，`A = C`、`A NOT = C`、`F-ON = A`、`A = 3 OR A = C`、`A = 3 OR NOT A = C`、`A = 3 OR (A = C)`；WHEN 的运算符之后，`WHEN = C`、`WHEN NOT = C`；括号中第一个且没有主语，`A = 3 OR (= C)`、`A = 3 OR ((= C))`、`A = 3 OR (= S)`。
  - “unknown (signal)”，编译器中止：条件以 NOT 或括号开头时带主语的条件名，`NOT A = C`、`NOT (A = C)`、`(A = C)`、`((A = C))`；WHEN 中括号里的任何对象，`WHEN (= C)`、`WHEN (= S)`，甚至 `WHEN (= 2)`。
  - “syntax error”：WHEN 中的缩写，`WHEN = 3 OR = C` 和 `WHEN = 3 OR = S`。
  - `EVALUATE A WHEN F-ON`：“invalid use of 88 level in WHEN expression”（Cobaltite 原本就拒绝）。
  - `A = 2 OR F-ON`、`A = 3 OR NOT F-ON`、`NOT A = 2 AND F-ON`：OR 或 AND 之后不带运算符的条件名是一个独立的条件（HRLHLHPDF60Q）；Cobaltite 与 cobc 一样执行。
- **测试**：`condition_name_as_relation_object_is_refused_hrlhlhpdf60a_vi_54`、`operator_before_a_condition_name_of_gnucobol_udt044`（cobaltite-interp，`tests/programs.rs`）。

<a id="abbreviation-past-condition-name-t0427"></a>
## 条件名之后的缩写关系条件（T0427，2026-12-25）

同一序列中条件名或开关状态之后的缩写关系条件，如 `A = 1 OR F-ON AND = 3` 中的 `3`，没有主语，会在执行任何内容之前被拒绝。T0427 之前会插入条件名之前写出的主语和运算符，于是 A 与 3 比较。对 GnuCOBOL，cobc 3.2 会插入它们，这是点 `UDT045`（[unspecified-behaviour.md](../unspecified-behaviour.md)）。

- **规则**：省略的主语和关系运算符的插入，在遇到一个完整的简单条件时结束。
  - Micro Focus：Abbreviated Combined Relation Conditions，HRLHLHPDF60Q（ED 2.1 en）。
  - ANSI X3.23-1985 6.3.3，VI-61；ISO/IEC FCD 1989:2001 8.8.4.2.4.3，通用规则 1（p. 138）。
  - IBM Enterprise COBOL 4.2 Language Reference，"Abbreviated combined relation conditions"，规则 10b，p. 297：遇到"a condition-name"时插入结束。
  - ACUCOBOL-GT 8.1.3 Reference Manual，6.3.8，p. 6-16。
  - GnuCOBOL：GnuCOBOL Manual 3.2-dev 没有关系条件一节；OpenCOBOL 1.1 Programmer's Guide（6.1.4.2.6，p. 6-8）只给出 `A = 1 OR 2 OR 7`。
  - 其他方言：拒绝，消息中列出查过的手册。
- **GnuCOBOL 3.2**，以 -std=default、mf、ibm、cobol85 实测（A 先为 3 后为 4；F-ON 为真；开关以 `COB_SWITCH_1` 关和开）。在试过的每种写法中都插入条件名之前写出的主语和运算符，没有警告（`UDT045`）：
  - `A = 1 OR F-ON AND = 3`、`A > 5 OR F-ON AND 2`（即 `A > 2`）、`A = 1 OR F-ON OR > 3`；
  - NOT 之后：`A = 1 OR NOT F-ON AND = 3`、`A = 1 OR F-ON AND NOT = 3`、`A = 1 OR F-ON AND NOT 3`（即 `NOT A = 3`）；
  - 括号中 `A = 1 OR (F-ON AND = 3)`，以及 WHEN 中 `EVALUATE A WHEN = 1 OR F-ON AND = 3`；
  - 开关状态之后：`A = 1 OR S-ON AND = 3`、`A = 1 OR S-ON OR 3`。
  - `UDT044` 单独取的条件名之后：`A = 3 OR = F-ON AND = 4`、`A = 1 OR = F-ON AND = 4`、`A = 1 OR = F-ON AND 4`、`A = 1 OR = S-ON AND = 4`（-std=default、mf、cobol85）；`measured` 同时接受两个点。
- **测试**：`abbreviation_after_a_condition_name_is_refused_hrlhlhpdf60q_vi_61`、`abbreviation_after_a_condition_name_of_gnucobol_udt045`（cobaltite-interp，`tests/programs.rs`）。

## 源文件的换行符（T0411，2026-12-25）

只有 Micro Focus 的 `SOURCEFORMAT"TERMINAL"` 有编译器页面说明同时含有 CR LF 和 LF、或含有单独 CR 的源文件有哪些行：CR 或换行结束一行（GUID-69AC447D）。对 Micro Focus 的其他格式，这是点 `USR001`，其 `unguaranteed` 按该页面的方式读取；对 GC 以外的其他方言，这是 `USR002`（[docs/using/input/README.md](../using/input/README.md#line-endings)）。GnuCOBOL 3.2 经过实测，其读法是 GC 的规则，也是 `USR002` 的 `unguaranteed` 的选择。

- ISO/IEC FCD 1989:2001，6 Reference format，规则 1c：行的含义由实现者规定。2014 和 2023 的样本未再查找。
- Micro Focus 编译器：唯一找到的关于源文件的行如何结束的页面是 `SOURCEFORMAT"TERMINAL"` 的页面："The line ends when a carriage-return or new-line is found"（GUID-69AC447D，"Source Formats"，Enterprise Developer 2.3 Update 1、2.3 Update 2、3.0 和 4.0，Visual COBOL 2.3 Update 2 至 4.0 和 11.0；日文 Enterprise Developer 2.3 Update 1 的 `BKUSUSCOMPS033`）。这里不读取 TERMINAL，FIXED、VARIABLE 和 FREE 的页面对此没有说明。
- Micro Focus 文件处理器（不能作为源文件的依据）：默认在所有环境中 LF 是行顺序文件的记录终止符，单独的 CR 只在 V3.1 以前的 DOS 和 Windows 上是终止符（Server Express 4.0 SP2 classic/fhcnfg.htm 6.3.1 L2；Object COBOL 4.1 fhmisc.htm 12.2.2；Server Express 1.0 和 2.0 fhcnfg.htm）。行顺序文件让程序读取 "source or text files"（classic/fhfile.htm 15.2.1；Server Express 2.0 fhfile.htm 14.2.1）。这是程序读取的内容，不是编译器接受的内容。
- Net Express 3.0，UNIX Option，Import Wizard："Convert UNIX Text file to PC" 在复制时转换文本文件的行终止符（uoimpt.htm，supportline.microfocus.com/documentation/books/nx30books/ 在 Wayback Machine 2012-03-26 的快照）。它说明提供了转换，没有说明不转换时编译器怎么做。Net Express 5.1 的该页面在 microfocus.com 上现在重定向到别处，Wayback Machine 没有其副本。
- docs.rocketsoftware.com，2026-12-25 通过其搜索（`api/khub/clustered-search`）查找 "COBOL source file line feed"、"source file line endings"、"carriage return line feed source"、"source line carriage return character"、"illegal character in source carriage return"、"record terminator source program"、"x"0A" source file"、"end of record source file x"0D"" 和 "line sequential files source text editor"：只有上面的 TERMINAL 页面、行顺序文件的页面、消息指南中的 LINE ADVANCING，以及其他产品（ChangeMan ZMF、Data Express）的知识库文章。
- 网络（DuckDuckGo），2026-12-25："micro focus cobol compiler source file unix line endings CRLF"、"Net Express compile source UNIX line feed only"、"Visual COBOL compile source file LF only Windows"、"Server Express source file DOS carriage return compile error"、"micro focus cobol source file ^M carriage return compile"，以及 community.rocketsoftware.com 上的 "cobol source CRLF LF compile"：有关于数据文件的帖子（记录末尾的 `x'0D0A'`、RM/COBOL 和 ACUCOBOL 的行顺序文件）和一个关于 Enterprise Analyzer 源格式的帖子；没有关于编译器如何结束源文件的一行的。
- 本地手册：日文 Enterprise Developer 2.3 的页面（`x"0D0A"`、キャリッジ リターン、改行文字、改行），英文 Visual COBOL 11.0 的页面（"record delimiter"、"new-line"、"line terminator"），以及整个 `reference/micro-focus/` 中 "source" 附近的 "line sequential"、"carriage return" 或 "line feed"。
- GnuCOBOL 3.2，`cobc -fsyntax-only`：含一行 LF 的 CR LF 文件、含一行 CR LF 的 LF 文件、注释行中有单独 CR 的 CR LF 文件，以及只有 CR 的文件。LF 和 CR LF 结束行；单独的 CR 把下一行接到注释上；只有 CR 的文件是一行（"line not terminated by a newline"）。

<a id="mf-syntax-rule-violations-t0412"></a>
## Micro Focus：括号中的字母数字项目，以及 STRING INTO 数字项目（T0406、T0410、T0412，2026-12-25）

Micro Focus 的手册都没有说明其编译器如何处理 `IF (A OF T1) NOT = (B OF T2)`（字母数字项目）或 `STRING ... INTO` 一个 `PIC 9(010)` 项目，尽管两者在实际的 2.3 程序中都能编译。两者都违反语法规则，因此是点 `UDT042` 和 `UDT043`（[unspecified-behaviour.md](../unspecified-behaviour.md)）；ISO、IBM 和 GnuCOBOL 各有自己的规则。

- **语法规则**（MF）：
  - 关系条件，ED 2.1 至 2.3 U2 和 VC 2.3 U2 ja，HRLHLHPDF60A（日文正文 HRLHLHDPF608）：操作数是标识符、文字或“the value resulting from an arithmetic expression”；“[OSVS][VSC2] A nonnumeric literal can be enclosed in parentheses.” VC 11.0 QIxrHjnntjA2fe1C1WBuqw、VC 12.0 vhwR3haDc2wyc8Tsy9uNTA、SE 5.1 与 NE 5.0/5.1 lhpdf60a.htm、NE 3.0 lrpdf6.htm 相同。
  - 算术表达式，ED 2.3 ja HRLHLPDF603 和 VC 12.0 q0PTTUfJimHFzCIkocBJFw：其中的标识符“must represent either numeric elementary items or numeric literals”。
  - STRING，ED 2.3 ja HRLHLHPDFC07 规则 3、ED 2.1 en、NE 3.0 lrpdfc.htm、VC 12.0 hTLo1dF188xJCHq_aJW34Q，以及 Level II COBOL Language Reference（1985 年 5 月，09-01991-08）p. 3-113：identifier-3“must represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause”。12.0 的 DBCS 与 NCHAR 页面（~Vj0Ub_aNEfHnhVHJo6s_Q、RwWh9iJf73hMmMiR3_pErQ）和 BS2000（ygEkgKgdeEnL_hcDhuftMw）都没有增加数字接收项目。
- **编译器消息**（MF）不能确定其行为：
  - 任何版本都不按消息给出严重度：SE 4.0 SP2 ja `classic/emsynt.htm` 第 2 节、ED 2.3 ja 与 2.3 U2 HRERRHSERR01、VC/ED 12.0 muu1742953140145：严重度取决于指令。
  - 级别（HRERRHSERR02；12.0 ckk1742953108921）：S 时不生成代码；“E Error. The compiler will make an assumption about what you meant”，但没有页面说明是什么假设。HRCMRHCOML16（2.3 U2 ja）：S 为 12，E 为 8。BKCYCYFLAGS001F029：`cob` 默认在 S 及以上停止。所以被 `cob` 构建出来的 2.3 U2 程序对这些行没有 S 级消息，但这并不说明生成了什么代码。
  - 没有消息指名这两种情况，只有通用标题：COBCH0034“Operand operand should be numeric”（HRERRHSERR1D；12.0 jdf1742953142752）、COBCH0313“Invalid arithmetic expression”（12.0 bml1742953163069）、COBCH0036“Should be alphanumeric”（HRERRHSERR1F；12.0 dhp1742953142885）。它们都不像 COBCH1108 或 COBCH1025 那样说明假设。
  - CHANGE-MESSAGE（HRCDRHCDIR1S）、HIDE-MESSAGE（HRCDRHCDIR3J）、WARNING（HRCDRHCDIR77）和 FLAG 系列指令（HRCDRHCDIR39、3A、3E、8Q）只改变消息的报告方式；2.3 U2 的方言页面和其他指令页面（全部 344 个 HRCDR 页面）都没有提到操作数外的括号或 STRING 接收项目。
- **其他方言**（规则，不是点）：
  - ANSI X3.23-1985：6.2.1（VI-51）和 6.3.1.1（VI-54），算术表达式的标识符必须是数字的；6.25.3（VI-131）规则 2 至 4，STRING 的 identifier-3 为 USAGE DISPLAY、不做引用修改、非编辑、非 JUSTIFIED，没有类的规则。
  - ISO/IEC FCD 1989:2001：8.8.1 和 8.8.4.1.1.1；14.10.39.2 规则 1、3、4（DISPLAY 或 NATIONAL），通用规则 4a（按字母数字到字母数字传送，不填空格）。CD 1.2 2009 14.9.39.2 相同。
  - IBM Enterprise COBOL 4.2 Language Reference：“Arithmetic expressions”，p. 270；STRING 语句，p. 462（DISPLAY、DISPLAY-1 或 NATIONAL；非编辑、非外部浮点、非 JUSTIFIED）。
  - GnuCOBOL 3.2，用 -std=default、mf、ibm、cobol85（STRING 还有 cobol2002）实测：`(A OF R) NOT = (B OF R)`、`(X) = (Y)`、`(X) = 'AB'`、`(Z) = N`、`(Z) = 12` 都按去掉括号的方式比较；STRING "12" "34" INTO PIC 9(010) VALUE 0 得到 1234000000，"12" INTO PIC S9(4) VALUE -1 得到 -1201。它也接受编辑、JUSTIFIED 和二进制接收项目，把字节左对齐放入；Cobaltite 按 ISO 2002 规则 4 仍拒绝这些。
- **EVALUATE**（T0418）：括号中的选择主体或选择对象也是算术表达式，因此同样的规则在那里成立；GnuCOBOL 同样按去掉括号的方式比较。
  - MF：HRLHLHPDF903 语法规则 6a（主体或对象必须是可用于比较的有效操作数）和一般规则 1c（取算术表达式的值），以及 HRLHLPDF603。那里的字母数字项目是点 `UDT042`，无论作为主体、对象、在 NOT 之后、嵌套还是在范围中；数字项目是算术表达式，不涉及任何点。
  - ANSI X3.23-1985 6.13.3 语法规则 6a 和 6.13.4 一般规则 1c（VI-85）；ISO/IEC FCD 1989:2001 14.10.12 语法规则 7a；Enterprise COBOL 4.2 Language Reference，EVALUATE 语句，p. 356。以关系条件的页面拒绝。
  - GnuCOBOL 3.2，用 -std=default、mf、ibm 和 cobol85 实测：`EVALUATE (X) WHEN 'AB'`、`EVALUATE X WHEN (Y)`、`EVALUATE (A OF R) WHEN NOT (B OF R)`、`EVALUATE (Z) WHEN 12` 和 `EVALUATE A WHEN (A OF R) THRU (B OF R)` 都按去掉括号的方式比较，GC 方言也这样做。
  - 尚未解决：cobc 也把括号中的数字与字母数字项目的比较（`IF (N) = Z`、`EVALUATE (N) WHEN (Z)`）判为相等，Cobaltite 则拒绝（T0422）。
- **查找过但没有结果**（2026-12-25）：
  - 本地：SE 4.0 SP2 ja `classic/emsynt.htm`（全部语法消息）；ED 2.3 U2 ja 全部 344 个 HRCDRHCDIR 页面；ED/VC 2.3 与 2.3 U2 ja 的严重度；`vcedmessages-12.0-en/toc.json` 的 1939 个 COBCH 标题（parenth、STRING、receiv、treat、assumed、ignored）；Level II COBOL 1984 与 1985；reference/micro-focus 中 ED 2.1 en/ja、2.2、2.2 U1/U2、2.3、2.3 U1/U2 ja、VC 2.3 U2 ja、11.0、12.0、NE 3.0/4.0/5.0/5.1、SE 5.1。
  - 网络：amc `ED23/html/HRERRHSERR00` 404（208 个 ID 返回 404），`01`、`02`、`1D`、`1F` 200；`ED23U2/Eclipse/HRERRHSERR02`、`1D`、`1F`、`HRCMRHCOML16`、`BKCYCYFLAGS001F029` 200；`ED23U2/html`、`VC23U2/html`、`VC23/html`、`CS23/html` 404；上述 docs-be 12.0 API 页面。网络搜索“Micro Focus COBOL STRING INTO numeric receiving field”和“COBCH0034 OR COBCH0036 severity”：没有相关结果。
- **测试**：`alphanumeric_items_in_parentheses_are_refused`、`alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903`、`string_into_a_number_is_refused`（cobaltite-interp，`tests/micro_focus.rs`）；`alphanumeric_item_in_parentheses_by_dialect_vi_51`、`alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85`、`string_into_a_number_by_dialect_vi_131_hrlhlhpdfc07`（`tests/programs.rs`）；`operand_errors_are_told_at_the_operand_hrlhlhpdf903`（cobaltite-cli，`tests/copy_positions.rs`）。

<a id="conditions-where-read-t0418"></a>
## 某一方言的条件：在读到的地方执行或拒绝（T0418，2026-12-25）

语法只为某一方言接受的六种条件，现在在读到的地方决定，各附其页面，此前不执行任何内容。一种被执行，其余被拒绝；`IS OMITTED` 和 `IS INSTANCE OF` 自 T0426 起执行。

- **执行**：ACU `EVALUATE ... WHEN = cond`，“[=] cond-obj”（ACUCOBOL-GT 8.1.3 Reference Manual，EVALUATE，pp. 6-221 至 6-223，语法规则 2 和 9b，一般规则 1c 和 2b）：条件的真值与主体的真值比较，主体必须是 TRUE、FALSE 或条件；主体是值时拒绝。
- **拒绝**：
  - GC `XOR`：GnuCOBOL Manual 3.2-dev，Appendix B，p. 64（“XOR ... No”）；cobc 3.2 报告“'XOR' is a reserved word, but isn't supported”（用 -std=default、mf、ibm 实测）。
  - 托管 COBOL 的 `CONTAINS`：GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16；不执行托管 COBOL。
  - Hitachi 的数据库条件（`CURRENT IS NULL`）：3021-3-605-60，19.1.2 (12)，pp. 372-373；没有这样的数据库。
- **此后执行（T0426）**：`IS OMITTED` 按 MF 和 GC 的规则执行，按其他方言的规则拒绝；MF 的 `IS INSTANCE OF`。见[省略实参条件和 INSTANCE OF 条件](#omitted-and-instance-of-t0426)。
- **测试**：`equals_before_a_condition_of_acu_p_6_221`、`conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l`（cobaltite-interp，`tests/programs.rs`）；`contains_is_refused_guid_cf8f85bd`（`tests/micro_focus.rs`）。

<a id="omitted-and-instance-of-t0426"></a>
## 省略实参条件和 INSTANCE OF 条件（T0426，2026-12-25）

两者都按其页面所述执行；页面未说明的情况被拒绝（[execution.md](../dialects/compatibility/execution.md#the-omitted-argument-condition)、[oo-micro-focus.md](../dialects/compatibility/oo-micro-focus.md#the-instance-of-condition)）。

- `IS OMITTED`，Micro Focus：HRLHLHPDF60L（英文 Enterprise Developer 2.1；日文 Enterprise Developer 和 Visual COBOL 3.0 至 11.0；这里的 2.1 至 2.3 日文页面中没有），文字与 ISO/IEC FCD 1989:2001 8.8.4.1.7 相同（语法规则 1，一般规则 1a 至 1c），另见 FCD 14.10.4 `CALL` 语句，一般规则 11 和 12（p. 432）。
- `IS OMITTED`，GnuCOBOL：
  - GnuCOBOL Manual 3.2-dev（`reference/gnucobol/gnucobol-manual.pdf`）：搜索“omitted”；只有保留字中的 `OMITTED` 和异常 EC-PROGRAM-ARG-OMITTED、EC-FUNCTION-ARG-OMITTED、EC-OO-ARG-OMITTED，没有这个条件。
  - OpenCOBOL 1.1 Programmers Guide（2009，`reference/gnucobol/opencobol-programmers-guide.pdf`），6.1.4.2.2，注 6，p. 6-6：`OMITTED` 类条件，其标识符“must be a LINKAGE SECTION item defined on the USING clause”。
  - cobc 3.2，`-std=default` 和 `mf`，2026-12-25 实测：`OMITTED`、省略的末尾实参、在被省略时传下去的形参，以及 `BY REFERENCE` 的 `NULL` 都算被省略；对 `WORKING-STORAGE` 数据项、形参下的数据项和不在 `USING` 中的 `LINKAGE` 数据项写 `IS OMITTED`，编译时没有消息；带 `USING` 的主程序被拒绝（“executable program requested but PROCEDURE/ENTRY has USING clause”）。
- `IS INSTANCE OF`，Micro Focus：HRLHLHPDF60M（英文 Enterprise Developer 2.1；日文 Enterprise Developer 2.1 至 11.0 和 Visual COBOL 2.3 Update 2 至 11.0）。一般规则 2（有 `FACTORY` 无 `ONLY`）只说“the factory of the class named by class-name-1”，而规则 4 加上“and not one of its subclasses”：在这里子类的工厂被拒绝。
- `IS OMITTED`，传下去（T0426 的复查）：HRLHLHPDF60L 的一般规则 1c 没有指定传递方式，FCD 14.10.4 的一般规则 12 只排除“as an argument”的使用；所以按 Micro Focus，被省略的形参整个以 `BY CONTENT` 或 `BY VALUE` 传下去时也是省略的。
- `IS OMITTED`，GnuCOBOL，2026-12-25 再次实测（cobc 3.2，`-std=default` 和 `mf`），用于 `UCA001` 和 `UCA002` 两个点：
  - 被省略的形参以 `BY REFERENCE` 传下去：省略；`BY CONTENT`：“attempt to reference invalid memory address (signal)”；`BY VALUE` 没有执行到；
  - `NULL` 以 `BY REFERENCE`、`BY CONTENT` 和不带二者传递，没有地址的 `BASED` 项，不在 `USING` 中且没有地址的 `LINKAGE` 项：省略。
  - 形参的 `SET ADDRESS`（T0426 第二次审查）：被省略的形参得到 `WORKING-STORAGE` 数据项的地址后不再是省略的，以 `BY REFERENCE` 传下去时被调用的程序得到该数据项；存在的形参被设为 `NULL` 后是省略的，传下去时到达处也是省略的。
- Micro Focus 的版本，在 `reference/micro-focus/` 中检索 “omitted-argument”、“instance-of” 以及句子 “The simple conditions are”（lrpdf6、lhpdf609）：
  - 有省略实参条件的：Net Express 4.0 和 Server Express 4.0（lrpdf6），Server Express 4.0 SP1 至 5.1 WP2，Net Express 5.0 和 5.1 WP1，Mainframe Express 3.0（lhpdf609、lhpdf60l）；INSTANCE OF 条件：同样这些书的 lhpdf60m，以及 Net Express 4.0 和 Server Express 4.0 的 lrpdf6 中的 “Instance-of Condition”；
  - 两者都没有的：HP MPE/iX 5.0 的 COBOL 3.2（language-reference-44），Object COBOL 4.1 和 UNIX 版 4.1.20，Object COBOL Developer Suite 4.1.40 和 4.2，Net Express 3.0 和 3.1，Server Express 1.0 至 2.2 SP1，Mainframe Express 2.5 SP1（lrpdf6：“relation, class, condition-name, switch-status, and sign conditions”）。
- NilObject：“A null object handle is always taken to refer to the NilObject”（"OO Programming with Object COBOL" 10.6.1）；它的类 "nil" 继承 Base（`class-id. nilobject ... inherits from base`，Personal COBOL for Windows 1.1 的 nil.cbl，`reference/micro-focus/personal-cobol-1.1/`）。

<a id="mf-cobdir-place"></a>
## Micro Focus：cobol.dir 和 cobopt 在 COBDIR 中的位置，以及 directives.mf

各版本的页面给出不同的位置，有些版本没有找到页面。结论：[options.md](../dialects/compatibility/options.md)。

- `cobol.dir` 在 `$COBDIR` 中：COBOL for UNIX（HP MPE/iX 5.0，COBOL 3.2）的 system-reference-1-39；Server Express 4.0 SP2（10.2.6.2.1）、5.0 和 5.1（9.2.6.2.1）的 cycobc；amc.rocketsoftware.co.jp 关于 Server Express 的 FAQ SX02007；Enterprise Developer 2.1、2.2、2.2 Update 1 和 2.3 的 HHBUCHCOMP09。
- `cobol.dir` 在 `$COBDIR/etc` 中：Enterprise Developer 2.2 Update 2 和 2.3 Update 1、Visual COBOL 2.3 Update 2 以及 3.0 至 11.0 的 HHBUCHCOMP09；12.0 的 dee1742952353017。所以 2.3 的页面与其前后的页面不一致。
- `cobopt`：system-reference-1-39 中是 `$COBDIR/cobopt`；Server Express 4.0 SP2、5.0 和 5.1 的 cycobc 中是 `$COBDIR/etc/cobopt`。
- `COBOPT` 作为文件的路径：Server Express 4.0 SP2 的 cyaenv 和 cycobc、system-reference-2-78；Server Express 2.0.11 和 2.2 SP1 的 dbedb2（`COBOPT=pathname/filename`）。
- `directives.mf`：在 9.0 中是技术预览（GUID-F4E050FE、GUID-6CA90745、GUID-10EA0775）；10.0 的 ocv1760453527613、11.0 的 abv1742951388503、12.0 的 yqb1776857029111、chw1776857187575 和 syf1742953090009。8.0 的日文目录中没有。10.0 和 11.0 的日文页面不在 amc.rocketsoftware.co.jp 上（404），11.0 日文版的 GUID-BC811861 没有提到它；11.0 英文版的 iqb1742952353169 提到了。
- 查找 `cobol.dir` 的位置而没有结果之处：`reference/micro-focus/` 中的 Object COBOL 4.1、Net Express 3.0 至 5.1、Server Express 1.0 至 4.0 SP1；amc.rocketsoftware.co.jp 的 VC21、VC22、VC22U1、VC22U2、VC23 和 VC23U1 下的 `cycobc.htm` 和 HHBUCHCOMP09（不存在）。
- `directives.mf` 的页面没有说明的：任何文件夹中都没有 `@root`，`@root` 在块之后（`mfcrown lint` 对此发出警告，12.0 的 quc1743088039063），第一个模式之前的指令，一行多个指令，源程序在文件夹之外，配置分布在多个文件夹中，没有设置的变量。查找而没有结果之处：
  - 上面列出的 9.0 至 12.0 的页面，以及其中关于顺序（yrq1743705125260、kdj1743377586382、iqb1742952353169）、文件夹（syf1742953090009、acq1743705956004、eab1743378350130）、格式（tqm1743705955857、cdq1761133693009、edi1742953089859、chw1776857187575）、示例（oex1742953089935）和配置（11.0 和 12.0 的 pby1745568686328；9.0 和 10.0 没有）的页面；
  - Visual Studio Code 扩展（GUID-73AE92B6：“follow the editorconfig style”）和 `.editorconfig` 规范 0.17.2；
  - 用 Bing、Google、DuckDuckGo 和 Yahoo! JAPAN 查找 `directives.mf` 与 `MFCROW_DISABLE`、`MFCROW_CONFIG` 或 `@root`；Rocket Software 的论坛；GitHub，其中 Rocket Software 的示例把 `@root` 放在最前，每行一个指令。
- COPYPATH 的文件夹用什么分隔：
  - 只有分号：2.1 至 11.0 的日文 HRCDRHCDIRCQ，7.0、8.0 和 9.0（mqm1743705986778_1）的英文页面，以及 Server Express 5.1 WP2 的 rhcdircq；
  - Windows 上是分号，UNIX 上是冒号：10.0 的 avm1743378378012_1，11.0 和 12.0 的 mtq1742953117195_1。没有页面说明 10.0 之前冒号在 UNIX 上是什么。
- `cobopt` 中的 `set`：Server Express 4.0 SP2 的 cycobc 10.2.2.1.1 和 10.2.2.1.2、system-reference-1-39 和 system-reference-2-78，以 COBCPY 为例。对 `COBOPT`，10.2.2.1.2 说明 shell 在双引号中代入 `$COBDIR` 和 `$HOME`，在单引号中则不代入。都没有说明 `cob` 如何处理传到它的 `$`、引号或空格，以及一行中的第二个变量。
- MFCROW_DISABLE：12.0 的 omy1763463770907 中为 `Y` 或 `N`，默认为 `N`；12.0 的 yqb1776857029111 中为 `true`。没有页面说明其他值。

<a id="mf-cobdir-list"></a>
## Micro Focus：指令文件与含有多个路径的 COBDIR

没有页面说明是否在 `COBDIR` 的每个路径里查找 `cobol.dir`、`cobopt` 或 `USE`、`DIRECTIVES` 指定的文件。结论：[options.md](../dialects/compatibility/options.md)。

- `cobol.dir`，都只讲一个文件夹："the COBOL system directory indicated by the COBDIR environment variable"（COBOL for UNIX，HP MPE/iX 5.0 的 system-reference-1-39）；Server Express 4.0 SP2 的 cycobc 10.2.6.2.1；Enterprise Developer 2.1 至 11.0 和 Visual COBOL 2.3 至 11.0 的 HHBUCHCOMP09。
- `cobopt`：Server Express 4.0 SP2 的 cycobc 10.2.2.1.1 和 system-reference-1-39 各给出一个文件，`$COBDIR/etc/cobopt` 或 `$COBDIR/cobopt`。
- 指令文件：当前目录和“COBOL 系统目录”（Visual COBOL 8.0 的 HHBUCHCOMP0A；2.1 至 11.0 的 HRCDRHCDIR2R）。
- `COBDIR` 本身：Server Express 4.0 SP2 的 cyaenv 和 system-reference-2-73 中是一个路径；Object COBOL 4.1 的 prwrit 1.12（`;`）、Server Express 2.0 的 prcall 2.2.1.2（`:`）以及 amc.rocketsoftware.co.jp 的 FAQ NX03001（`C:\NetExpress\Base\Bin;C:\Myprgs`）中是列表，用于被调用的程序。
- 按各自的页面沿列表查找的：`cobsql.dir`（Net Express 3.0 的 dbcsql；vpw1742952351254）、`mfextmap.dat`（BKFHFHNAMES017）、`fhredir.cfg`（Object COBOL 4.1 的 fhfsha 18.2.1.2）和 `mftools.cfg`（Object COBOL 4.1 的 pracon 13.4）。它们没有谈到指令文件。
- 在 `reference/micro-focus/` 中查过：含有 `COBDIR` 的 721 页和含有 `cobol.dir` 的 410 页，查找其附近的 several、multiple、複数、colon、コロン 和 along。
- 网络，用英文、日文和中文查找 `cobol.dir` 或 `cobopt` 与多个路径的 `COBDIR`：Bing 和 Yahoo! JAPAN 给出上述页面和 Rocket Software 的论坛。其中 "COBDIR Issue"（11802）说 `COBDIR` 应为产品的安装位置，`cobol.dir` 在当前目录和 `%COBDIR%\etc` 中被识别，没有提到列表。Google 给出 uvsoftware.ca 的两页，也没有说明。Bing 对 `site:docs.rocketsoftware.com` 没有结果。

## Micro Focus：文件处理器配置文件与 IDXFORMAT（T0416，2026-12-25）

2.3 的页面给出了文件名和选项，但没有说明 `extfh.cfg` 在哪里；位置取自说明了它的页面（[execution.md](../dialects/compatibility/execution.md#micro-focus-的文件处理器配置)）。

- 已下载：Visual COBOL 2.3 Update 2 Eclipse 版的文件处理指南（`https://www.amc.rocketsoftware.co.jp/manuals/VC23U2/Eclipse/<page>`），共 96 页：BKFHFHCNFG*、GUID-E050FCC9、GUID-040699E3 及其标记页面、HRFLRHEXFH0P 以及 71 个选项各自的页面（HRFLRHEXFH0Q 到 HRFLRHEXFH32、GUID-*）；放在 `reference/micro-focus/visual-cobol-2.3-u2-ja/`。
- 文件的位置：2.3 Update 2 的 BKFHFHCNFGU002 只给出 EXTFH 和默认文件名。Server Express 4.0 SP2（UNIX）的 fhcnfg 6.1：EXTFH、`COBDIR/etc/extfh.cfg`、当前文件夹。Visual COBOL 8.0 的 BKFHFHCNFGU002：UNIX 上相同；Windows 上为 EXTFH、当前文件夹、`%COBDIR%\etc\extfh.cfg`。Net Express 3.0 和 3.1（fhcnfg）只给出 EXTFH。
- COBDIR 含有多个路径：没有页面说明是否在每个路径里查找 `extfh.cfg`、`cobconfig` 或 `cobopt.cfg`。
  - 针对 `extfh.cfg` 查阅的页面：Visual COBOL 4.0 到 11.0（`https://www.amc.rocketsoftware.co.jp/manuals/VC<版本>/Eclipse/`）和 Enterprise Developer 8.0 到 11.0 的 BKFHFHCNFGU002，给出同样的两种顺序，只说一个文件夹；3.0 的该页没有提到 COBDIR，2.3 的该页不在镜像上（404）。Net Express 3.0 和 3.1、Server Express 1.0 和 2.0、REUZE 6.0d 的 fhcnfg 都没有提到 COBDIR；Object COBOL 4.1 的 fhexfh 没有就该文件提到 COBDIR，只在说其他文件时提到（`$COBDIR/src/extsm`、`xfhfcd.cpy`）。
  - COBDIR 本身：Server Express 4.0 SP2 和 5.0 的 cyaenv 是一个路径（`COBDIR= pathname`）；Object COBOL 4.1 的 prwrit 1.12 是 `[;] path-name [; path-name ] ...`，开头的 `;` 表示先查当前文件夹；amc.rocketsoftware.co.jp 的 FAQ NX03001（Net Express）中有 `set COBDIR=C:\NetExpress\Base\Bin;C:\Myprgs`。Enterprise Developer 2.1 到 11.0 和 Visual COBOL 2.3 Update 2 到 11.0 的 HRENRHENVV01 只说 "The location of the COBOL system directory"，没有提到列表。
  - 其他文件沿列表查找：被调用的程序（prwrit 1.12；Server Express 4.0 SP2 的 prcall 2.7.1）、Dialog System 的文件（Net Express 3.0 的 dcprog）、`mfextmap.dat`（BKFHFHNAMES017）和 `xfh2btr.cfg`（Object COBOL 4.1 的 fhbtrv）。
  - 网络，用英文、日文和中文查询 `extfh.cfg` 与 `COBDIR` 的列表或顺序：Google、Bing 和 Yahoo! JAPAN 给出上述页面、amc.rocketsoftware.co.jp 的 FAQ CB05002 和 SX02007 以及 white_paper_072.pdf、Rocket 论坛的一个帖子（4334）和 Tek-Tips 的一个帖子（845081），都没有说到列表。docs.rocketsoftware.com 上 9.0 的页面打开后是空的，portal.microfocus.com 的 KM000019651 要求登录，DuckDuckGo 要求验证码。
- 注释：说明格式的页面（GUID-040699E3、各标记页面、Server Express 4.0 SP2 和 Net Express 3.1 的 fhcnfg）都没有提到注释行；只说条带化选项不区分大小写（"ストライピングオプションでは、大文字小文字を区別しません"，Server Express 4.0 SP2 的 fhcnfg）。
- 条带化（T0416 的审查）：2.3 Update 2 的 BKFHFHCNFGS008 已下载，但起初没有当作选项页面阅读；它另有六个选项：MAXSTRIPEDIGITS（2）、MAXSTRIPEFILES（16）、MAXSTRIPESIZE（1 GB，即 1,073,741,824 字节）、STRIPE-x（无默认值）、STRIPENAMETYPE（0）和 STRIPING（OFF），并说 "ストライプ化オプションでは、大文字と小文字を区別しません"；BKFHFHCNFGS009 写作 `Striping=on` 和 `Stripe-1=dir2`。HRFLRHEXFH15 说 IDXFORMAT 17 到 21 不能在 [XFH-DEFAULT] 之下。
- IDXFORMAT：`"0"` 在指令（HRCDRHCDIR3N，2.3 Update 2 到 11.0）和选项（HRFLRHEXFH15）中都是"オペレーティング システムのデフォルトの形式 (8 と同等)"；指令优先于此文件。HRCDRHCDIR3N 还说明 IDXFORMAT"2" 不能与 ANS85 同用。
- 工具：用 curl 访问 amc 镜像；VC23U2 的目录（`tocView.html`）返回 404，因此从 BKFHFHCNFGU002 沿链接获取各页面。

## Micro Focus：EXTERNAL 文件的 IDXFORMAT（T0430，2026-12-25）

描述同一 EXTERNAL 索引文件的程序 `IDXFORMAT` 不同时，没有页面说明打开它时采用哪个程序的指令，因此这样的运行被拒绝（[execution.md](../dialects/compatibility/execution.md)）。

- EXTERNAL 子句（HRLHLHPDF409，Visual COBOL 2.3 Update 2）要求相同的外部名和记录长度，关于 EXTERNAL 文件则指向文件处理的手册。
- File Control Entry（HRLHLHPDF209，2.3 Update 2）以及 COBOL for UNIX 5.0 的同一条目（`user-guide-63.htm`）只要求外部文件连接器的某些子句相同，例如 PADDING CHARACTER 和键；没有提到任何指令。
- IDXFORMAT（HRCDRHCDIR3N，2.3 Update 2）可以在任何位置用 `$SET` 设置，没有提到 EXTERNAL 文件。2.3 Update 2、Enterprise Developer 11.0 和 Visual COBOL 8.0 在本地的文件处理页面（`BKFHFHNAME*`、`HHFLCHNAME*`）只讲外部文件名（ASSIGN TO EXTERNAL），不讲 EXTERNAL 子句。
- 网络：2026-12-25 通过 Playwright（无头 Chromium）在 Bing、DuckDuckGo 和 Google 上搜索 "IDXFORMAT EXTERNAL file Micro Focus"、"IDXFORMAT 指令 EXTERNAL ファイル"、"IDXFORMAT 外部文件 Micro Focus"、"Micro Focus EXTERNAL file connector compiled with different directives"、"site:docs.rocketsoftware.com EXTERNAL files file handler FCD shared programs"、"外部ファイル結合子 指令 Micro Focus 索引ファイル 形式"。Google 对无头浏览器没有返回结果。命中的是 IDXFORMAT 页面（指令和选项）、SimoTime 页面、FCD 页面，以及 Rocket 社区帖子 "Scope of inline usage of IDXFORMAT"（2015），它在没有 EXTERNAL 文件的程序中组合使用指令、`$SET` 和 `extfh.cfg`；没有一个讲 EXTERNAL 文件。

<a id="browser-search-t0435"></a>

## 用浏览器重新查找缺少的 Language Reference（T0435，2026-12-25）

用真实浏览器（Playwright MCP 工具，无头 Chromium）重新查找，找到了 9 份此前用 curl、Wayback CDX 和 WebSearch 没有找到的手册，见 [reference/README.md](../../../reference/README.md) 中标 T0435 的行。Micro Focus 的级别 2～9 和 13～15、COBOL 3.2 和 3.2J、富士通 NetCOBOL 13、日立 標準仕様編仍未找到。带窗口的浏览器又找到了一些（见[下文](#missing-manuals-browser)），其中有一本语言为级别 14 的语言参考。

找到的：

- Micro Focus Net Express 3.0 J：Language Reference 和 Additional Topics 的 PDF，含语法图（`amc …/manuals/NE/books/Language_Reference.pdf`、`Language_Reference_Additional_Topics.pdf`）。amc 的 `support/manuals.asp` 把两者列在「3.0 J」下。以前的记录只写了文件夹 `NE` 返回 403。
- Micro Focus Net Express 4.0 J：Language Reference 的 PDF（`NE40/books/bklr.pdf`，741 页，2003 年 5 月）。从 Yahoo! JAPAN 命中的 `NE40/books/bkmc.pdf` 找到。逐一探测所有 `bk??.pdf` 名，共 16 本，与 `manuals.asp` 一致。
- ACUCOBOL-GT 9.2.5：docs.rocketsoftware.com 上完整的 Reference Manual 及附录 B、F（map `QjVsiGgw1dSZ_0w6TnJ99g`），用其搜索 API（`/api/khub/clustered-search`）找到。
- ACUCOBOL-GT 10.0、10.0.1、10.2：Wayback Machine 中的帮助 CHM，在 5 MiB 处被截断。`hh.exe -decompile` 仍能取出每个版本 239 页 Reference Manual，全部完整。
- IBM Enterprise COBOL 3.1（SC27-1408-00）、3.3（SC27-1408-02）、5.1.1（SC14-7381-02）：`publibfp.dhe.ibm.com/epubs/pdf/igy3lr00.pdf`、`igy3lr20.pdf`、`igy5lr11.pdf`。
- 富士通 NetCOBOL V13.0.0 リリース情報（B1WD-3695-01Z0）：发布信息，不是语言参考。

搜索引擎（2026-12-25）：

- Google：第一次查询即返回 `/sorry/`，HTTP 429（验证码）；未绕过。
- DuckDuckGo：`html.duckduckgo.com` 和 `duckduckgo.com` 都要求验证码（选出有鸭子的格子）；未绕过。
- Bing（`www.bing.com`、带 `ensearch=1` 的 `cn.bing.com`、`setlang=en-US&cc=US`）：有回应，但对所有 COBOL 查询都返回无关结果（Netflix、GEICO、海康威视、DAC 评测），因此未使用。
- Yahoo! JAPAN（Google 索引）：可用。在其结果页上以同源 fetch 运行了约 90 个英、日、中查询。中途有一段时间返回空页，之后重新运行。

Yahoo! JAPAN 上的查询及结果：

- 带 `site:amc.rocketsoftware.co.jp`（及 `/manuals/NE40`、`NE50`、`NE51`、`NE60`、`SE22`、`SE51`、`SE60`、`VCR1`）：`NE40/books/bkmc.pdf`、`NE50/books/capubb.pdf`、`NE51/Readme/00hwsw.htm`、`NE/books/*.pdf`、`SE/index.htm`。`NE60`、`SE60`、`VCR1`、`NX60` 无结果。
- "Net Express" / "Server Express" 5.1 WrapPack、6.0、"Visual COBOL R1"、"Studio Enterprise Edition" 加 "Language Reference"，以及 `lhpubb.pdf`、`lrpubb.pdf`、`nx60indx.htm`：只有已知页面（docs.rocketsoftware.com 上的 NE 5.1 WP1）或无关内容。
- "COBOL/2" "Language Reference" "Micro Focus"、"Micro Focus COBOL" 3.1/3.2 "Language Reference" / "System Reference"、"COBOL Workbench"、"Object COBOL" 4.0、Micro Focus COBOL 3.2J / 3.1J マニュアル / 言語リファレンス、マイクロフォーカス COBOL/2 マニュアル、Micro Focus COBOL 语言参考 手册：只有 typewritten.org（3.2 的说明，已在）、3kranger（已在）、roug.org（只有 CIS COBOL 和 LEVEL II）、archive.org 借阅库中的 "Micro Focus COBOL for DOS, Windows and OS/2"（1993，无文本）以及 RM/COBOL。
- `site:archive.org`、`site:bitsavers.org` 加 Micro Focus COBOL：没有新内容。bitsavers 没有 Micro Focus 文件夹。
- NetCOBOL V13 COBOL文法書（也加 `site:resources.global.fujitsu`、`site:docs.fujitsu`）、"NetCOBOL" V13 "Language Reference"、NetCOBOL V13 语法 手册：只有 V10.2 文法書（已在）、V13 用户指南、入門ガイド B1WD-3697、マニュアル体系 B1WD-3696、リリース情報 B1WD-3695。
- "COBOL2002 言語 標準仕様編"、`site:itpfdoc.hitachi.co.jp` 標準仕様編、"3021-3-604"、"3020-3-D44"、日立 COBOL2002 標準仕様編 PDF：只有 拡張仕様編 的页面、提到 標準仕様編 的手册列表，以及 manualzz 上其他 COBOL2002 手册的副本。
- "SC27-8713-04"、`site:ibm.com` "Enterprise COBOL" 6.5 "Language Reference"：`www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`。
- "ACUCOBOL-GT" "Reference Manual" 10.2 / "Version 10"、`site:docs.rocketsoftware.com` acucobol、`site:microfocus.com` extend-acucobol：docs.rocketsoftware.com 上 9.2.5 和 10.5.1 的手册，以及 microfocus.com 上的 `acuarchive` 和 `acumanuals<v>` 页面。

直接打开或探测的地方：

- amc `support/manuals.asp`（整页）：Net Express 5.0 J、4.0 J（16 个 PDF `NE40/books/bk??.pdf`）、3.0 J（20 个 PDF `NE/books/<name>.pdf`），Server Express 5.0 J、4.0 J SP2、4.0 J、2.2 J、2.0 J（`SE/index.htm`）。
- amc `SE/books/`：`SE/index.htm`（Server Express 2.0）所链接的 Language Reference，从 `lrtocc.htm` 爬取，118 页、544 张图。除 3 张导航图外，与 `SE22/books/`（已作为 `server-express-2.2-ja` 保存）字节相同，所以 Server Express 2.0 没有新的图。
- amc `NE40/books/` 用 `NE50/books/` 的 13 个文件名（`lrpubb.pdf` 等）：404。`NE30`、`NE31`、`NE50`、`NE51`、`NE60`、`SE20`～`SE60`、`OC41`、`NX40` 下的 `bklr.pdf`：404。`NE51`、`NE51WS1`、`NE51WP1`、`NE60`、`NE30`、`NE31`、`SE40`、`SE51`、`SE60`、`OC41`、`NE41`、`NE45`、`NE40SP1`、`NE40SP2` 下的 `lrpubb.pdf`、`bklr.pdf`、`lhpubb.pdf`：404。
- docs.rocketsoftware.com：`/api/khub/maps` 返回 1000 个 map，其中没有 Net Express，Server Express 只有 5.1 WrapPack 2，也没有 Visual COBOL R1。`/bundle?labelkey=prod_net_express` 返回 404 页。搜索 API 只找到 ACUCOBOL-GT 的 9.2.5、10.5.0、10.5.1。搜索 "ACUCOBOL-GT Version 9.0 / 9.1 / 10.0 / 10.1 / 10.2 Documentation Set" 找不到这些版本。
- microfocus.com（浏览器）：`ja-jp/documentation/extend-acucobal/acuarchive/` 只列出 8.1.3 及更早版本。`acumanuals900`～`acumanuals925`、`acumanuals1001`、`1010`、`1020` 给出发布说明及 CHM 或在线帮助的链接。`acumanuals1000`、`1030`、`1040` 为 404。10.2 的网页帮助重定向到 opentext.com。
- Wayback CDX（有时显示 "Temporarily Offline"，重试后得到结果）：
  - `supportline …/books/Acu/<v>/extend_<v>.chm`：`10`、`1001`、`1010`、`925` 有快照；1010 在 1 MiB 处被截断。
  - `www.microfocus.com/documentation/extend-acucobol/1020/`：`extend_1020.chm` 和网页帮助的一页。
  - `documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.extendACUSuite`：381 个地址，都是单页，未取。
  - `microfglobal.http.internapcdn.net/…/acu/900/`：无。`supportline …/ACU/901/`：没有帮助。
  - 9.0～9.2.4 的 CHM：无。
  - `www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`：无。
- www.ibm.com（浏览器）：`docs/en/cobol-zos/6.5.0?topic=resources-download-pdfs` 和 `lrmvs.pdf` 对无头浏览器返回 403（"IBM notice: The page you requested cannot be displayed"）。带窗口的浏览器可以取得（见[下文](#missing-manuals-browser)）。
- publibfp.dhe.ibm.com：`igy3lr00`、`igy3lr20`、`igy5lr11` 返回 200（已取）。`igy5lr00`、`igy5lr01`、`igy5lr10`、`igy5lr12`、`igy5lr13`、`igy5lr21`、`igy3lr01`、`igy3lr21`、`igy6lr41`、`igy6lr5`、`igy6lr50`～`igy6lr54`、`igy65lr`：404。
- resources.global.fujitsu：`b1wd-1361/{07..10}z000/`：404。`b1wd-36{90..95,99}`、`b1wd-37{00..15}` `/01z000/`：3695 是 リリース情報 V13.0.0，3699 是 NetCOBOL Studio ユーザーズガイド V13.0，3704 和 3708 是其他产品，其余为 404。据 リリース情報 和 マニュアル体系（B1WD-3696），V13 的手册是在产品中阅读的在线手册（"NetCOBOLソフトウェア説明書" 的 "マニュアルの参照と検索方法"）。
- archive.org 高级搜索（标题 "micro focus" AND cobol、"net express"、"server express"、"object cobol"、"cobol/2"，主题 "micro focus"）：
  - Object COBOL 的书只在借阅库中，Personal COBOL 1.1 只有磁盘映像。
  - 条目 `net-express` 是 1999 年的法国杂志光盘，与 Micro Focus 无关。
  - `MicrofocusVisualObjectCobol1.0Beta2` 是 1995 年测试版的 530 MB ISO，未取。
- www.informatik.uni-leipzig.de `…/Cobol/LangRefzOS.pdf`：Enterprise COBOL 4.1 Language Reference SC23-8528-00，与已有的是同一版次（字节不同），未保存。

排除的做法：Google、DuckDuckGo 的验证码和 www.ibm.com 的 403 都没有绕过。archive.today 要求验证码，未尝试。

<a id="netcobol-acu-hitachi-t0009"></a>

## 再次查找 NetCOBOL V13、ACUCOBOL-GT 附录 B 和日立标准仕様編（T0009、T0011、T0039，2026-12-25）

NetCOBOL V13 的 COBOL文法書 和日立 COBOL2002 言語 標準仕様編 不在网上：两家厂商都说它们只随产品提供。ACUCOBOL-GT 附录 B “Reserved Words” 早已在 `reference/` 中（8.1.3、9.2.5、10.0、10.0.1 和 10.2），无需再找。

找到的：

- **日立说明了標準仕様編在哪里。** itpfdoc.hitachi.co.jp 的 COBOL 手册列表（`Pages/document_list/manuals/cobol.html`，保存为 `reference/hitachi/itpfdoc-cobol-manual-list.html`）三处列出 “COBOL2002　言語　標準仕様編”，都没有链接：
  - Version 5 的 3021-3-604-40 和 Version 3 及以前的 3020-3-D44-Q0：“Windows版では製品同梱のHTMLヘルプ、UNIX版ではCD-ROMマニュアルで提供しています。”
  - Version 4 的 4010-1J-804-10：“CD-ROMマニュアルで提供しています。”
  - 下一行的拡張仕様編（3021-3-605-60）有 HTML、PDF 和 EPUB 链接。
- **富士通说明了 V13 文法書在哪里。** NetCOBOL Enterprise Edition 開発・運用パッケージ (64bit) V13.0.0 ソフトウェア説明書，Linux(64)，J2UL-S566-01Z0(00)，2023 年 7 月（保存为 `reference/fujitsu/j2ul-s566-01z0.pdf`），3.1 オンラインマニュアル：这些手册 “製品を格納しているCD-ROMにPDF形式で格納されています”，其中有 “NetCOBOL V13.0 COBOL 文法書 (cobrxl.pdf)”。Windows 版的マニュアル体系と読み方 B1WD-3696-01Z0（2026 年 2 月）对其在线手册也是这样说的，按 “NetCOBOLソフトウェア説明書” 所述的方法阅读。
- **网上最新的文法書是 V12.2。** NetCOBOL V12.2 COBOL文法書，B1WD-3442-06Z0(00)，2020 年 5 月（保存为 `reference/fujitsu/b1wd-3442-06z0.pdf`）。-01Z0 到 -05Z0（2017 年 7 月到 2019 年 8 月）也返回 200，未保存；-07Z0 和 -08Z0 返回 404。
- **V13 的リリース情報怎么说。** B1WD-3695-01Z0（已有）的表 1.2 “NetCOBOL V13の追加機能概要” 列出四项，都关于 NetCOBOL Studio 和 WINCBI 命令，没有指向 COBOL文法書 的位置。J2UL-S566 的注意事项 9.3.5 提到过程部头部的 RAISING 指定，并指向 “NetCOBOL文法書”，也不是保留字列表。

搜索引擎（2026-12-25），用 Playwright MCP 浏览器；由于其他会话会切换共用 MCP 浏览器的标签页，也用了自己启动的无头 Chromium（Playwright，channel `chromium`）：

- Google：两种浏览器都是 `/sorry/`，HTTP 429（验证码），未绕过。
- DuckDuckGo（`html.duckduckgo.com`、`lite.duckduckgo.com`）：鸭子验证码，未绕过。
- Bing：NetCOBOL 和 ACUCOBOL-GT 的查询返回无关结果（旅游、法语论坛、知乎）；“COBOL2002 言語 標準仕様編 予約語” 返回已知的 hitachi.co.jp 和 itpfdoc 页面。
- Yahoo! JAPAN：约 45 个查询，在其结果页内以同源 fetch 执行。

Yahoo! JAPAN 的查询及结果：

- NetCOBOL：“NetCOBOL V13 COBOL文法書”、“NetCOBOL V13.0 COBOL文法書”、`"NetCOBOL V13" 文法書 オンラインマニュアル`、“NetCOBOL V13 マニュアル 予約語一覧”、“NetCOBOL V13 Language Reference”、“NetCOBOL V13 cobwr32”、“cobwr32.pdf”、“cobrxl.pdf”、`"cobrxl" NetCOBOL`、“NetCOBOL V12 COBOL文法書 pdf”、`"B1WD-3442" COBOL文法書`、`site:resources.global.fujitsu NetCOBOL 文法書`、`site:resources.global.fujitsu "V13.0" NetCOBOL`、`site:docs.fujitsu NetCOBOL 文法書`、“NetCOBOL V13 Linux 文法書 J2UL”、“NetCOBOL V13.0.0 リリース情報 Linux(64)”、“NetCOBOL Enterprise Edition V13 リリース情報 J2UL”、`NetCOBOL V13 "reserved words"`、`"NetCOBOL V13" "Language Reference" pdf`、“NetCOBOL 13 语法 手册 保留字”、“富士通 NetCOBOL V13 文法书 下载”、“富士通 NetCOBOL 予約語 V13”：V10.2 和 V12.x 的文法書（B1WD-1361-03Z0、B1WD-3442-01Z0）、V13 的ソフトウェア説明書（J2UL-S566、B1WD-S454、B1WD-S438、B1WD-S442）、入門ガイド B1WD-3697、マニュアル体系 B1WD-3696、メッセージ集 B1WD-3682-02Z0（V13.0）、Studio B1WD-3699、V12.2 Linux 的リリース情報 J2UL-2302-03Z0、docs.fujitsu 的产品资料、manualzz（V10.5 文法書）和 Scribd（NetCOBOL for .NET 4.1）。
- 日立：“COBOL2002 言語 標準仕様編”、`"標準仕様編" COBOL2002 予約語`、“COBOL2002 予約語一覧 日立”、“COBOL2002 組み込み関数 一覧 日立”、`COBOL2002 "4.8 予約語"`、`"COBOL2002 言語 標準仕様編" HTML`、`"3021-3-604-40"`、`"標準仕様編" COBOL2002 HTMLヘルプ`、“COBOL2002 標準仕様編 manualzz”、`site:itpfdoc.hitachi.co.jp COBOL2002 予約語`、`site:itpfdoc.hitachi.co.jp COBOL2002 組み込み関数`、“Hitachi COBOL2002 Language Standard Specifications”、“Hitachi COBOL2002 reserved words list”、`Hitachi COBOL2002 "intrinsic functions" list manual`、“日立 COBOL2002 保留字 列表”、“日立 COBOL2002 标准规格篇 保留字”、“日立 COBOL2002 内部函数”、“COBOL85 言語 日立 予約語 itpfdoc”、“日立 COBOL 予約語 文脈依存語 一覧”：上述手册列表、拡張仕様編、使用の手引、操作ガイド 和ユーザーズガイド 的页面、manualzz 上其他 COBOL2002 手册的副本、cobol.gr.jp，以及其他厂商的保留字页面。

直接打开或探测的地方：

- itpfdoc.hitachi.co.jp：操作ガイド 3020-3-D61-40 的 4.10.7 予約語の設定（`OPR20155.HTM`）：编辑器按 “COBOL2002”、“VOS3 COBOL85” 或 “COBOL85” 的保留字着色，没有列表。`4010/40101J80100/OPR20162.HTM`（4.9 構文の入力を支援する機能）和 `3021/3021360160/OPR20168.HTM`（4.10 オプション）：没有列表。
- Wayback CDX：`itpfdoc.hitachi.co.jp/manuals/3020/30203D44*`、`…/30203d44*`、`…/4010/40101J804*` 和 `…/3021/30213604{10,20,30,40,50}/`（前缀）：没有存档。`…/3021/302136040*` 和 `…/3021360400/`：两次 “Temporarily Offline”，而同一 CDX 对 `3021360560` 有回答。
- resources.global.fujitsu：
  - `b1wd-{3439..3444}` 的 `/{01,02,03}z{000,200}/`：V12 的手册，PDF 和 HTML（`b<n>-00-00-fmatter.html`）；3442 是文法書，只有 PDF，版次 01 到 06。
  - `b1wd-{3680..3730}/01z{000,200}/`：除已知的 3695 到 3699 外只有 3704 和 3708（Systemwalker 和 List Works，HTML）。
  - `j2ul-{2295..2325}/{01..05}z{000,200}/`：V12 Linux 的手册（2302 リリース情報、2303 マニュアル体系、2304 入門ガイド、2305 ユーザーズガイド、2306 メッセージ集、2307 Hadoop、2315 LE、2316 CBL、2317 MeFt/Web）；没有文法書，也没有 V13。

排除的做法：Google 和 DuckDuckGo 的验证码没有绕过。产品介质（HTML 帮助、CD-ROM）没有去找。

<a id="number-in-parentheses-vs-characters-t0422"></a>
## 括号中的数字与字符比较（T0422，2026-12-25）

N 为数字项、Z 为字母数字项时，`IF (N) = Z` 和 `EVALUATE (N) WHEN Z` 在 Micro Focus、ISO 方言和 IBM 中被拒绝，拒绝信息现在注明了页面。括号中的数字是算术表达式，而与字符比较的数字操作数必须是整数数据项或整数字面量。

- **Micro Focus**：
  - Comparison of Nonnumeric Operands，HRLHLHPDF60C（ED 2.1 en；ED 2.1 至 2.3 U2 ja；VC 2.3 U2 ja；VC 3.0 至 11.0 ja；VC 11.0 en Vxh3lsxQsU4dRYdy8bgVSA；VC 12.0 en ijW50SIhwvZIpfrdytckiQ）："If one of the operands is specified as numeric, it must be an integer data item or an integer literal"；"A non-integer numeric operand cannot be compared to a nonnumeric operand."
  - 日文正文，ED 2.3 ja 与 VC 2.3 U2 ja 的 HRLHLHDPF608：「一方の作用対象が数字である場合、整数データ項目または整数定数にする。」
  - `(N)` 是算术表达式：HRLHLHPDF60A 和 HRLHLPDF603（见上面 T0406 一节）。
- **其他方言**：
  - ANSI X3.23-1985 6.3.1.1.2，第 VI-55 页：同一句。
  - ISO/IEC FCD 1989:2001 8.8.4.1.1.4："The numeric integer operand shall be an integer literal or an integer numeric data item of usage display or national."
  - IBM Enterprise COBOL 4.2 Language Reference，Table 24，p. 282：包含 "Arithmetic expression" 的 "Native numeric items" 行在字母数字各列没有条目（"Blank: Comparison is not allowed"）。
  - OpenCOBOL 1.1 Programmers Guide 6.1.4.2.5（p. 6-8）：未提及。
- **GnuCOBOL 3.2**，以 -std=default、mf、ibm、cobol85、cobol2002 实测（只作 GC 方言的证据），N PIC 9(3) VALUE 12，无诊断：

  | 条件 | 结果 |
  | --- | --- |
  | `(N) = Z`，Z = "012" | 相等 |
  | `(N) = Z`，Z = "12 " | 不等 |
  | `(N) = Z`，Z PIC X(2) "12" | 不等 |
  | `(N + 1) = "013"` | 相等 |
  | `EVALUATE (N) WHEN (Z)`，Z = "012" | 相等 |

  即 cobc 把值当作移入与其位数相同的数字串后比较。GC 方言目前仍拒绝；按 cobc 执行是另一项运行时改动。
- **检索范围**：本地 reference/micro-focus（ED 2.1 en/ja、2.2 至 2.3 U2 ja、VC 2.3 U2 至 12.0）、reference/iso（X3.23-1985、FCD 1989:2001）、reference/ibm（Enterprise COBOL 4.2、6.4）、reference/gnucobol（GnuCOBOL Manual 3.2-dev、OpenCOBOL 1.1 Programmers Guide），2026-12-25。本地 Micro Focus 手册已能定论，因此不需要网络检索。
- **测试**：`arithmetic_expression_compared_with_characters_refused_hrlhlhpdf60c`（cobaltite-interp，`tests/micro_focus.rs`）；`arithmetic_expression_compared_with_characters_by_dialect_vi_55`（IBM、ISO 1985 与 GC，`tests/gnucobol.rs`）。

<a id="length-nchar-t0443"></a>

## Micro Focus：NCHAR 与 DBCS 项目和字面量的 FUNCTION LENGTH（T0443，2026-12-25）

没有任何 Micro Focus 页面明说 LENGTH 对 NCHAR 或 DBCS 的项目、字面量返回什么。项目的证据指向字符数；NCHAR 与 DBCS 字面量没有任何页面能定下来；COBOL 3.2 禁止 DBCS 参数。

各页面的说法：

- LENGTH，从 Object COBOL 4.1 到 Visual COBOL 11.0（OC 4.1、NE 3.0～4.0、SE 1.0～2.2 SP1 以及 amc 上 SE40 的 lrpdf7；NE 5.0、5.1 WP1、SE 4.0 SP1～5.1 WP2、SE 5.1 ja 的 lhpdf70o；ED 2.1 en 与 2.1～11.0 ja 的 HRLHLHPDF70O；VC 11.0 `ticpU4pG~nzD4cO9Pbadsg`）："If argument-1 is an alphanumeric literal or is an elementary data item of class other than national ... the length of argument-1 in alphanumeric character positions"；national 项目和字面量按 national character positions 计。Argument-1 "can be a nonnumeric literal or a data item of any class or category"。OC 4.1、NE 3.0、3.1 规则相同，只是顺序不同（"Otherwise, if argument-1 is an alphanumeric literal or an elementary data item"）。NE 5.1 WP1 与 ED 2.1 措辞相同，所以 2.1 并没有定下 15 级定不下的东西。
- COBOL 3.2 的 LENGTH（Language Reference，Issue 14 April 1994，HP 为 MPE/iX 5.0 的翻印本，`language-reference-48.htm`）："the length of argument-1 in character positions"，Arguments 下写着 "For MF only: It must not be DBCS."
- NCHAR 一章（Wayback 上 NE 3.1 的 lhedbc01、NE 5.1 WP1、amc 上 SE 4.0 ja 的 `atedbc.htm`、SE 5.1 ja；ED 2.1～11.0 的 HRLHLHEDBC01；COBOL 3.2 `additional-topics-45.htm`）："each "N", "B", "/" or "0" represents one 2-byte character position. Except where otherwise stated, the length of the data item for all purposes is the number of "N"s, "B"s, "/"s and "0"s"；引用修饰按 "DBCS characters, not bytes" 计；对 NCHAR 项目的 INSPECT 计数是 "DBCS characters, not bytes"（lhedbc0w）；VALUE 子句中的 NCHAR 字面量 "must not exceed the size given by the PICTURE character-string"（HRLHLHEDBC0P、lhedbc0p）。
- DBCS 一章（lhdbcs01、HRLHLHDBCS01S010、COBOL 3.2 `additional-topics-31.htm`）："G" 与 "B" 同样规则。
- NCHAR 与 DBCS 字面量："a fourth type of literal in addition to the nonnumeric, numeric and national literals"；"All DBCS literals can be used wherever nonnumeric literals can be used"（lhedbc01 "Category of NCHAR Literals"、HRLHLHDBCS01S014）。混合字面量是 alphanumeric，"not NCHAR"。DBCS 下的 N 字面量 "equivalent to the DBCS literal"（lhdbcs01、HRLHLHDBCS01S012）。
- Character position："The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY"（术语表 lrglos、lhglos01、HRLHLHGLOS01）。概念一章写作 "Extra character positions (bytes)" 和 "Character-Position (Byte) Storage Assignment"（lhclan，NE 5.1 WP1）。
- AMC Software Japan 白皮书 074《UTF-8 標準の Linux 上での COBOL の活用手法》（MFWPV3-2402-00MFB，2024 年 2 月，面向 Visual COBOL 2.2 Update 2）：把 PIC G、N USAGE DISPLAY-1 与 PIC N USAGE JAPANESE/NCHAR 称为 "２バイト文字項目"；`FUNCTION LENGTH("あいうえお")` 在 SJIS 下为 10、UTF-8 下为 15；对双字节项目，改为 USAGE NATIONAL 后 LENGTH "UTF-8 環境に移行後も同様に ... 文字数単位で計数させることが可能"。可见在 SJIS 下 LENGTH 对这些项目按字符计数。已存为 `reference/micro-focus/other-books/t0443/white_paper_074.pdf`。

结论：

- NCHAR 项目（NCHAR"1"、NCHAR"2"）与 DBCS 项目：字符数。章节规则 "for all purposes" 和白皮书 074 都指向字符数。字节数只靠借术语表把 "alphanumeric character positions" 读成字节，没有任何页面对这些字类说是字节。
- NCHAR 字面量（NCHAR 下引号括起的 DBCS 字符、NCHAR 下的 N"..."）与 DBCS 字面量（G"..."、DBCS 下的 N"..."）：在所有级别都没有定论。LENGTH 只提到 alphanumeric 与 national 字面量；字面量各章只说可以用在哪里；VALUE 规则拿字面量与按字符计的 PICTURE 大小比较；白皮书 074 只量过 alphanumeric 字面量。应作为拒绝的未规定点。
- 不在 NCHAR 下、引号括起的 DBCS 字符是混合字面量，属于 alphanumeric：字节数（HRLHLHPDF70O；白皮书 074，SJIS 下为 10）。
- COBOL 3.2（`MF:COBOL-3.2`）：DBCS 项目或字面量的 LENGTH 拒绝（"It must not be DBCS"）。NCHAR 项目："character positions" 加上该章的 "2-byte character position"，读作字符数。

未找到结果的搜索（2026-12-25）：

- 本地 `reference/micro-focus/`：上面列出的所有含 LENGTH 页或 NCHAR、DBCS 章的文件夹，日文版 SE 2.2、4.0 SP1、5.0、5.1，COBOL 3.2.20 与 4.0.5（DG/UX）及 3.2（Sun）的发行说明，COBOL 3.2 的 Getting Started 与 Compatibility Guide，`VC_compatibility_nxsx_vc8.0.pdf`，T0424 的 196 页 AMC FAQ。都没说 LENGTH 对 NCHAR 或 DBCS 操作数返回什么。BYTE-LENGTH（VC 11.0）按字节定义，没提 LENGTH。
- 用 curl 访问 amc.rocketsoftware.co.jp：`manuals/SE40/atdbcs.htm`、`SE40/atedbc.htm`、`SE40/lrpdf7.htm`、`SE40/prnals.htm`、`SE50/prnals.htm`（各国語対応 一章：没有 LENGTH），白皮书 059（Unicode：只有 ULENGTH）与 074（见上）。
- microfocus.com `documentation/net-express/nx31books/atedbc.htm`、`atdbcs.htm`：curl 得 404，WebFetch 得 403。Wayback（`web.archive.org/web/2010id_/…`，2021-06-22 的快照）两页都有，文字与 NE 5.1 WP1 相同。
- WebSearch："Micro Focus COBOL FUNCTION LENGTH PIC N NCHAR returns bytes or characters"、"Micro Focus COBOL PIC N NCHAR LENGTH関数 バイト数 文字数"。命中的是上面列出的 LENGTH、LENGTH-AN、BYTE-LENGTH、NCHAR、DBCS 页面和 IBM 页面。
- 浏览器（Playwright MCP，无头 Chromium）：
  - Yahoo! JAPAN：`"PIC N" "LENGTH" 関数 NCHAR Micro Focus COBOL`、`site:amc.rocketsoftware.co.jp LENGTH "PIC N"`、`COBOL 日本語項目 "FUNCTION LENGTH" バイト数 文字数 PIC N`、`site:amc.rocketsoftware.co.jp whitepaper ２バイト文字項目 LENGTH`。结果是 SE 4.0 `atdbcs.htm`、SE 5.0 `prnals.htm`、白皮书 059 与 074，另有日立、IBM、富士通页面；最后一个查询没有结果。
  - Bing：`"FUNCTION LENGTH" "PIC N" NCHAR "Micro Focus"`、`Micro Focus COBOL PIC N NCHAR LENGTH 函数 字节 字符`。结果与查询无关（知乎、Microsoft、Wikipedia）。
  - Google 与 DuckDuckGo 会出验证码（T0435），没有尝试。

## Micro Focus：调用原型中的 INVOKED AS（T0450，2026-12-25）

没有任何 Micro Focus 手册定义调用原型（`PROGRAM-ID. ... IS EXTERNAL`）中的 `INVOKED`。凡定义它的页面，都把它放在外部类里的方法接口定义中，并要求每个签名有 `<SELF>`。`DSLANG.CPY`（Dialog System，1994 年）的程序形式是早期发布（Early Release）语法，由指令 `EARLY-RELEASE` 启用，没有手册描述它。

各页面的说法：

- 方法接口定义（ED 2.1 en 与 ED 2.1～11.0 ja 的 HRLHLHOOXT08，语法图 HRLHLHOOXT08IMG 和 09IMG，2.1～12.0；Object COBOL 4.1、NE 3.0～4.0、SE 1.0 与 2.0 的 lrooxt；Mainframe Express 3.0 的 lhooxt08）："A method interface definition must be nested within an external class." "The INVOKED phrase, shown in the format above, may optionally be included in the header just before the terminating period." "The words <OBJECT>, <SELF> and <THIS> are equivalent. One of them must be present once and only once in each verb-signature."
- Requirements-based Vocabulary（Object COBOL Programmer's Guide 第 13 章 oprbvo，SE 2.0 与 SE 4.0 SP2；amc 上日文 Net Express《オブジェクト指向プログラミング》第 20 章）："Each vocabulary is defined by an external class." "<SELF> must always appear once (and only once) in the interface definition." 例子全是方法。
- 过程部首部格式 2，调用原型唯一的格式（ED 2.1 的 HRLHLHDPF602，语法图 HRLHLHPDF604IMG，2.1～12.0）："Format 2 can only be used in a program in which the EXTERNAL clause is specified in the Program-ID paragraph, that is a call prototype." 语法图以 GIVING 或 RETURNING 和句点结束，没有 `INVOKED`。
- Call Prototypes（ED 2.1 的 HRLHLHCPRO01U905）："a Data Division with a Linkage Section, a PROCEDURE DIVISION header, and optional ENTRY statements"。没有签名。
- COBOL 3.2（Language Reference，Issue 14 April 1994，HP 翻印本，`language-reference-81.htm` 与 `-82.htm`）：`INVOKED` 的标记是 "MFER  Word reserved as part of Early Release syntax"。3.2 的说明（`changes.1`，Sun 与 DG/UX）把它列在 "The new MFOO directive causes ... to become reserved" 的词中。
- `EARLY-RELEASE`（Object COBOL 4.1、SE 1.0～2.0.11 SP1 的 cyadir）："Enables support for Early User Syntax"，默认 `NOEARLY-RELEASE`。3.2 的说明："Enables use of the following Micro Focus Early User Syntax support: CALL prototypes, OMITTED parameter and TYPEDEF phrase." 早期发布功能 "will not have undergone full testing or have full documentation"（3.2.20 的 `earlfeat.1`），"are documented in on-disk supplements"（3.2 的 Getting Started，HP 翻印本，`getting-started-12.htm`）。3.2.20（Sun 与 DG/UX）的磁盘补充只讲 GNT Animator。
- `DSLANG.CPY` 本身（"(c) Micro Focus Limited 1994"，语料 `shujuuu/kello` 中）："This is an Early Release feature ... do not rely on these features being supported in future products"，以及 "Compile your program including the directives 'MFOO EARLY-RELEASE'"。它的原型没有 `<SELF>`。

结论：手册支持的读法是"拒绝的未规定点"。有文档的 `INVOKED` 用在程序原型里，违反 HRLHLHOOXT08 的两条规则（外部类、`<SELF>`）；而副本需要的语法在 `EARLY-RELEASE` 之后，Cobaltite 已经拒绝该指令，因为没有页面说明它增加哪些语法（option-effects.md）。现在接受它只是因为程序里有。是作为 `unguaranteed`（警告）继续在解析时接受，还是在默认级别拒绝，由 PM 决定。

已决定（T0476）：未规定点 `UCA017`，默认拒绝；`unguaranteed` 接受并给出指名 HRLHLHOOXT08 的警告；`measured` 拒绝。见[未规定行为](../unspecified-behaviour.md#registered-points)。

搜索无果（2026-12-25）：

- 本地 `reference/micro-focus/`：对所有文件夹 grep `INVOKED`、`verb-signature`、`vocabulary`、`dslang` 和 `EARLY-RELEASE`（ED 与 VC 2.0～12.0 en 与 ja，NE 3.0～6.0，SE 1.0～6.0，OC 4.1 与 4.2，Mainframe Express 2.0～3.0，COBOL 3.2 与 4.0.5 的说明，HP 的 COBOL 3.2 翻印本，PCW 1.1 类库源码与副本）。只有上面的页面有 `INVOKED`；PCW 1.1 中这个词只出现在注释和一个数据名里；没有页面提到 `DSLANG`。
- 用 curl 访问 amc.rocketsoftware.co.jp：`support/manuals.asp` 及其链接的全部 50 个 PDF（NE 4.0 `bk*.pdf`、NE 5.0 `*pubb.pdf`、`manuals/NE/books/*.pdf`，其中有 Dialog System 的书）。`INVOKED` 只出现在 Language Reference（方法接口定义、保留字）、Migration Cookbook（保留字）和 OO Programming（词汇一章，方法）中。
- typewritten.org：Solaris 版 COBOL 3.2 的目录只有已在 `reference/` 中的八个磁盘说明。
- microfocus.com `documentation/reuze/60d/dcprog.htm`（Dialog System，Programming）：没有词汇的内容。`nx30books/dcprog.htm`：404。
- Wayback CDX（`supportline.microfocus.com/*dslang*`、`microfocus.com/*dslang*`、`microfocus.com/documentation/*vocab*`、`typewritten.org/Manual/*MicroFocus*`）：没有存档，或 "Temporarily Offline"。
- WebSearch：`"dslang.cpy" Dialog System`、`Micro Focus "INVOKED AS" "program-id" "is external" call prototype vocabulary`、`"INVOKED AS" COBOL "Dialog System" OR "DS-CNTRL" vocabulary copybook`、`"invoked as" "early release" Micro Focus COBOL 1994`。结果是调用原型和 Dialog System 的页面，都没有 `INVOKED`。
- 浏览器（Playwright MCP，无头 Chromium）以及用 curl 访问 Yahoo! JAPAN：
  - Yahoo! JAPAN：`"INVOKED AS" COBOL "program-id" external`、`dslang.cpy`、`"INVOKED AS" COBOL ボキャブラリ プロトタイプ`、`"invoked as" "requirements-based vocabulary" program`、`"INVOKED AS ==" COBOL`、`"INVOKED AS" COBOL 调用原型`、`"INVOKED AS" site:amc.rocketsoftware.co.jp`、`"INVOKED AS" site:docs.rocketsoftware.com`、`"INVOKED AS" site:web.archive.org`、`"INVOKED AS" "early release" COBOL`、`"INVOKED AS" "is external" COBOL`、`"invoked as" "program-id" vocabulary "Dialog System"`。命中：NE OO Programming PDF（上述）、Scribd 上的 OO 编程书副本（方法）、GnuCOBOL、IBM、富士通与日立的页面，以及无关页面。
  - Bing（`"INVOKED AS" "is external" COBOL "program-id"`，中国与美国市场）：无关结果。
  - Google 与 DuckDuckGo：出现验证码，未绕过。

## COBSQL：“Constants in a Value clause”（T0448，2026-12-25）

没有手册说明 “Constants in a Value clause” 指什么。字面量和表意常量可以排除。按 Micro Focus 自己的用语来读，它最可能指 78 级常量或 VALUE 子句中的常量名，但没有页面证实这一点。Oracle 自己的手册从 8.1.6 起给出了一个含 78 级条目、由 Pro\*COBOL 预编译的程序。

找到的：

- 每个版本都有这一条，都没有例子。列表的措辞有变化：
  - Server Express 2.0 `dbcsql.htm`：“Pro\*COBOL 8.x rejects some MERANT Micro Focus COBOL language extensions, data definitions and section headings: ... Constants in a Value clause”。
  - Net Express 3.1 `dbcsql.htm`：“Some Micro Focus COBOL language extensions, data definitions and section headings are rejected by Pro\*COBOL 8.x: ... Constants in a Value clause”。
  - Enterprise Developer 2.3 ja `BKDBDBCSQL`：「Value 句の定数」。
  - Visual COBOL 12.0 usv1742952511467：“Pro\*COBOL 8.x (or later) rejects some Rocket COBOL language extensions, data definitions and section headings”。
- Micro Focus 把 78 级条目称为 VALUE 子句的常量：
  - “The VALUE clause defines the value of constants, the initial value of working storage and local storage items, and the values associated with a condition name”（Visual COBOL 12.0，The VALUE Clause，t62PrCl8FDmbM3_1MLt2iA）。
  - “Format 3 can be used only in a constant-name entry”（Net Express 3.1 LRM `lrpdf4.htm`，Constant-Name Rules）。
- 常量名可以在任何 VALUE 子句中代替字面量：“A constant-name may be used wherever a literal appears in a format”（Net Express 3.1 `lrclan.htm`），“can be used wherever a literal is allowed”（Visual COBOL 12.0，Constant-names，sCuf~87RxfV~V5EqX8y_MQ）。
- 日文页面里 “literal” 也译作「定数」，所以日文版同样不能说明问题。例如 COBCH1007 “VALUE literal size size1 > data item size size2” 的日文标题是 “VALUE 句の定数サイズ”（Visual COBOL 5.0 ja，HRERRHSERRKK）。
- Pro\*COBOL 接受 VALUE 子句中的字面量和表意常量：
  - “You can initialize host variables, except pseudo-type host variables, using the VALUE clause”，例子是 `VALUE "SCOTT"`（Pro\*COBOL Programmer's Guide 8.0.5，3-18）。
  - 示例程序 QUERY 在 DECLARE SECTION 中用 `VALUE ZERO`（同一手册，2-17）。
- Pro\*COBOL 8.1.6 及以后接受主源文件中的 78 级定义、指针、EXTERNAL 项目和 Thread-Local-Storage Section。示例 `orathrd2.pco`（“Precompile with THREADS=YES”）有 `78 MAX-LOOPS VALUE 10.`、`USAGE POINTER`、`USAGE THREAD-POINTER OCCURS MAX-LOOPS`、EXTERNAL 项目和 `THREAD-LOCAL-STORAGE SECTION`。它在 Pro\*COBOL Programmer's Guide 8.1.6，12-15；19 和 26，12.5 “Multithreaded Example”，12-12。另有 8.1.6 “New Features”：“declarations for host variables are now allowed in the LOCAL-STORAGE and THREAD-LOCAL-STORAGE sections”（10.2 手册，What's New）。没有 Oracle 页面给出在另一项目的 VALUE 子句中使用常量名的例子。
- 宿主变量只能用 01 到 49 级和 77 级（“Level Numbers”，8.0.5 3-6；19，2.2.18）。78 级条目不是宿主变量，这条规则与它无关。

查找无果（2026-12-25）：

- 本地 `reference/micro-focus/`：Visual COBOL 12.0 的其他 COBSQL 页面（qzy1742952329320、mwm1742952510851、vpw1742952351254、zir1742952510930、czc1742952511148、cpe1742952510998、znh1742952511316、wsr1742952511382、pda1742952467598、fvj1742952479855、xcr1742952469651、udl1742952469882），都没有提到常量或 VALUE。另查了 Visual COBOL 11.0 ja 的 73 个 COBSQL 与 CSQL 页面，以及 Net Express 3.0、3.1、4.0 和 Server Express 2.0、4.0 SP2 的 COBSQL 章节，都没有解释这一条。
- 本地 `reference/oracle/`：Pro\*COBOL Programmer's Guide 8.0.5、8.1.6、9.2、10.2、19、23、26，8.0.3 HTML 版，Pro\*COBOL 1.8 与 8.0.5 的 readme（w27、w28）。查的是 level 78、constant、VALUE clause、pointer、Local-Storage。readme 中唯一相关的是缺陷 571777：“An error was produced when FALSE was used in the VALUE clause of a variable declaration”。
- WebSearch：`"Constants in a Value clause" Pro*COBOL`、`Pro*COBOL level 78 constant VALUE clause PCC error Micro Focus`。命中的是 Micro Focus 和其他厂商的 VALUE 子句页面，没有 Oracle 关于 78 级的内容。
- 浏览器（Playwright MCP，无头 Chromium）：
  - Yahoo! JAPAN：`"Value 句の定数" Pro*COBOL` 得到 amc 的 VALUE 句、COBCH1007 和 VC 4.0 的 “Oracle 8 および Micro Focus COBOL”（`BKDBDBCSQLU002`，同一列表）。`"Pro*COBOL" "level 78" OR "78 level" precompiler` 与 `Pro*COBOL COBSQL 常量 VALUE子句 78` 得到 Oracle 手册（8.1.5、9.2 ja、12.1 ja、26）、amc 的 “Oracle を使用する際の考察事項” 和 SE40 `dbcsql.htm`，以及入门文章，没有新内容。
  - Bing：`"Pro*COBOL" "78" level constant COBSQL rejected`。结果与查询无关。
  - Google 与 DuckDuckGo 会出验证码（T0435），没有尝试。
- Wayback Machine：Net Express 3.1、Server Express 2.0 与 4.0 SP2 的 COBSQL 页面已在 `reference/` 中，所以不需要。

## Micro Focus：XML Extensions 的复制文件，再次检索（T0449，2026-12-25）

`lixmlrpl.cpy` 的正文仍未找到，因此每条 XML Extensions 语句会被替换成什么也仍不清楚：它只随产品提供（`sample/xmlext`）。手册给出了两个较小复制文件的全文、`lixmlall.cpy` 的结构和 `lixmldef.cpy` 的一部分，这是 2026-12-23 的记录（[micro-focus.md](micro-focus.md#mf-xml-extensions)）漏掉的。

手册给出的内容（Visual COBOL 11.0 日文版，书 GUID-94C902E2；Visual COBOL 2.2 XML Extensions User's Guide 与 RM/COBOL XML Extensions User's Guide 12.20 相同）：

- `lixmltrm.cpy` 全文：`Display "Status: " XML-Status.`、`Perform Display-Status.`、`XML TERMINATE.`、`Perform Display-Status.`（GUID-4119B965「アプリケーションの終了」；RM 12.20 第 102 页 "Application Termination"）。
- `lixmldsp.cpy` 全文：段 `Display-Status.`，内容为 `If Not XML-IsSuccess`、`Perform With Test After Until XML-NoMore`、`XML GET STATUS-TEXT`、`Display XML-StatusText`、`End-Perform`、`End-If.`（GUID-AAA1CAEE「状態情報の表示」；RM 12.20 第 101 页 "Displaying Status Information"）。
- `lixmlall.cpy`：一条 `REPLACE` 语句，其操作数为 `COPY "lixmlrpl.cpy"`，然后是 `COPY "lixmldef.cpy"`；`lixmlrpl.cpy` 含有 "the operands of the REPLACE statement needed to define the XML statements, but not the REPLACE statement itself"（GUID-5C5BE432「REPLACE 文の考慮事項」、GUID-A1EA9089「文の定義」；RM 12.20 第 99–100 页）。
- `lixmldef.cpy`：组项 `XML-data-group`（GUID-889B3758）；Micro Focus 中为 `XML-Status PIC S9(4) COMP-5`、`XML-OK VALUE XML-WarningLimit THROUGH XML-StatusNonFatal`、`XML-Status-Edited PIC +9(4)`、`XML-MoreFlag PIC X COMP-X`、`XML-Flags PIC X(4) COMP-X`，以及 "Used by XMLSetVersion" 的 `XML-COBOL-Version`；RM/COBOL 的布局不同（`PIC S9(4) Sign Leading Separate`、`XML-OK VALUE XML-Success THROUGH …`、没有 `XML-Status-Edited`）。常量名（`XML-TraceOffV` 等、标志与空白标志的名字）在各语句页上只给出名字，除跟踪标志 0、1、3 外没有值（GUID-2F057417）。
- xmlif 的入口点，只见于跟踪输出：`XMLImportFile`（GUID-2F057417 "XML TRACE"）；`XMLTrace`、`XMLSetVersion`、`XMLInitialize`、`XMLExportFile`、`XMLTerminate`（RM 12.20 第 87 页，XML TRACE）。跟踪显示 `XML INITIALIZE` 先调用 `XMLSetVersion` 再调用 `XMLInitialize`，且调用带有源代码行号和程序名。各 `CALL` 的参数没有给出。

因此无法依据手册精确展开这些语句：在复制文件处的拒绝保持不变（compatibility execution.md，XML Extensions）。

检索过但没有找到 `lixmlrpl.cpy` 正文的地方（2026-12-25）：

- 本地 `reference/`：`micro-focus/visual-cobol-11.0-ja/` 中 GUID-94C902E2 的 218 页（每页标题、每个含 `CALL` 的页）、`rm-cobol/rm-cobol-12.20-xml-extensions.pdf`（`lixml`、`CALL "`、`xmlif`、`entry point`）。
- Visual COBOL 2.2 XML Extensions User's Guide（PDF，142 页）：取自 Wayback Machine，`https://www.microfocus.com/documentation/visual-cobol/VC22/Visual_COBOL_XML_Extensions_Users_Guide.pdf` 的 2024-07-18 快照（2024-02-29 的快照在 1 MiB 处截断；分两段下载）。正文与 11.0 版相同。保存为 `reference/micro-focus/visual-cobol-2.2-xml-extensions.pdf`。
- microfocus.com：VC 2.2 与 VC 4.0 的 PDF、RM/COBOL 12.14 的 PDF 和 extend ACUCOBOL-GT 9.2.5 的 GUID-FD5AFA62 "COPY Files Simplify Coding" 都重定向到 opentext.com 的 404 页；Wayback Machine 没有 GUID-FD5AFA62 的快照，liant.com 与 acucorp.com 下也没有 `*xml*` 的快照（CDX，一度 "Temporarily Offline"）。
- amc.rocketsoftware.co.jp `support/manuals.asp`：没有 ACUCOBOL-GT 或 RM/COBOL 的手册；ED 2.3 英文页 GUID-5C81B0F3 与 11.0 正文相同。
- docplayer.net（较早的 RM/COBOL 指南）：域名无法解析。
- grep.app（GitHub 代码搜索）：Vercel 检查点，「无法验证您的浏览器」（代码 29）；未绕过。
- WebSearch：`"lixmlrpl.cpy"`；`"XMLInitialize" OR "XML-Initialize" xmlif CALL cobol "lixmldef"`；`site:docs.rocketsoftware.com ACUCOBOL-GT XML Extensions "COPY Files Simplify Coding"`。结果都是手册页（amc、microfocus.com、docs.rocketsoftware.com、RM 的 PDF）。
- 浏览器（Playwright MCP，无头 Chromium）：
  - Yahoo! JAPAN：`"lixmlrpl"`、`"lixmldef.cpy"`、`"lixmlall" github`、`"lixmlrpl" ACUCOBOL`、`"==XML INITIALIZE=="`、`"XML EXPORT FILE" CALL xmlif`、`"lixmlall.cpy" REPLACE`、`"lixmlrpl.cpy" 内容`、`"lixmltrm.cpy"`、`"lixmldsp.cpy"`、`"XML-data-group" "XML-Status" PIC`。只有 amc 与 docs.rocketsoftware.com 的手册页，没有复制文件的副本。
  - Bing：`"lixmlrpl.cpy"` 与 `"lixmlall.cpy" REPLACE`（en-US）：结果与查询无关。
  - Google（"unusual traffic"）与 DuckDuckGo（图片验证）出验证码；未绕过。

## Micro Focus：BASIS 机制（T0483，2026-12-25）

从 COBOL 3.2（HP 为 MPE/iX 5.0 重印的版本）到 Visual COBOL 12.0，各版 Language Reference 对 BASIS 机制的定义都相同；从 5.0 起加了一条：必须指定 `PREPROCESS(BASIS)`。text-name 怎样找到文件，除了 "a unique external file-name ... Lower case is translated into upper case" 之外没有任何页面说明；序列号不存在、被编辑的源程序序列号不升序时怎样，也没有页面说明。结论（T0484 据此实现）以及仍未规定的点见 [input](../using/input/README.md#the-basis-mechanism)。

各页面的内容（所列各版本文字相同）：

- The BASIS Mechanism（ED 2.1 英文版、ED 2.1 至 11.0 日文版、VC 2.3 U2 至 11.0 日文版的 HRLHLHCOMP0C；VC 12.0 的 VXx5lDb2L5_aJr7hhpO9UQ；Object COBOL 4.1、NE 3.0 至 4.0、SE 1.0 至 4.0、Mainframe Express 2.5 的 lrcomp 18.2；SE 4.0 SP1 至 5.1、NE 5.0、Mainframe Express 3.0、Reuze 6.0d 的 lhcomp0c；MPE/iX 5.0 的 `language-reference-68.htm`）：编辑控制文件和被编辑的源程序是 "two files"；"valid for fixed-format source only"；三个语句 "must be in upper case"，各占一行；被编辑的源程序需要 "numeric sequence numbers in ascending order"；目标代码 "cannot be animated since there is no source file for reference"。
- 从 5.0 起（ED 和 VC 5.0 至 11.0 日文版、VC 12.0 英文版）："To use the BASIS mechanism, you must specify the BASIS preprocessor directive: PREPROCESS(BASIS) or P(BASIS)." 2.1 至 4.0 以及所有更早的手册都没有这一句。
- The BASIS Statement（HRLHLHCOMP0D，语法图 HRLHLHCOMP01IMG；12.0 的 vTyNVv4vLDFqVfCDM8LkGA）：编辑控制文件的第一行；BASIS 可从第 1 至 66 列的任意位置开始；第 1 至 6 列可有序列号，其后跟一个空格；text-name "defines a unique external file-name which conforms to the rules for user-defined words. Lower case is translated into upper case"；字面量 "conforms to the operating system rules for file-names"。
- The DELETE Statement（HRLHLHCOMP0E、HRLHLHCOMP03IMG；XgQvFVBOD_q4sctJW7NFmA）：6 位的 subject-sequence 或范围 `n-m`，逗号 "mandatory"；其后的行 "are inserted in place of the last statement omitted"。
- The INSERT Statement（HRLHLHCOMP0F、HRLHLHCOMP12IMG；Eyib1hIrzBjB2zK04Q40MQ）：正整数；其后的行插在该行之后；"At least one COBOL statement must immediately follow"。
- 通用规则（HRLHLHCOMP0C）：DELETE "wholly within area B ... not followed by a valid subject-sequence or subject-sequence-range, is treated as a COBOL DELETE statement"；每个 DELETE 内部以及整个编辑控制文件中都须升序。
- Sequence Numbers（HRLHLHCPRO01U979；12.0 的 pC9tH3utSDBy8Ten9JuDQw）："must be both numeric and in ascending order through the program"；SEQCHK 检查其顺序。
- 消息：COBCH0019 "BASIS line number sequencing error"，"the statement DELETE 100-60 is incorrect"（12.0 Messages 的 puk1742953141611；VC 11.0 日文版的 HRERRHSERR0Y；SE 4.0 SP2 日文版 `classic/emsynt.htm` 的 0019）；COBCH0537 "BASIS mechanism (BASIS, DELETE or INSERT)"，是没有正文的标记消息（ibt1742953177594；HRERRHSERRDO）。
- 预处理器："REPLACE ... BASIS mechanism ... are not supported by the Compiler when a preprocessor is active and must be handled by the preprocessor"（Object COBOL 4.1 prprep 17.3.3、SE 4.0 SP2 classic 16.3.3、MPE/iX 5.0 `system-reference-1-74.htm`）；CP 预处理器 "does not show the effect of BASIS"（VC 11.0 日文版 HRPPRHPREP0F、prprep 17.4.1）；要让一个预处理器读另一个的输出，把后者嵌在前者的指令中（HRPPRHPREP0F，`P(COBSQL) END-COBSQL P(CP) ... ENDP`）。
- 保留字（VC 3.0 和 11.0 日文版 HRLHLHARES01U005）：BASIS 和 INSERT 只在 OSVS、DOSVS、VSC2、COBOL370、MVS、OS390、ENTCOBOL 下保留；页面带 OSVS 和 VSC2 图标；MPE/iX 5.0 写作 "For OSVS and VSC2 only"。

检索 text-name 对应的文件、不存在的序列号、序列号不升序的源程序、BASIS 与第一个 INSERT 或 DELETE 之间的行、5.0 以前的指令，均无结果（2026-12-25）：

- 本地 `reference/micro-focus/`：上述页面所在的各文件夹；并在所有文件夹中 grep `edit control file`、`編集制御ファイル`、`BASIS` 与 `COBCPY`、`COPYEXT` 或 `copyfile`、`PREPROCESS` 与 `BASIS`。只有上述页面和 CP 预处理器的页面。
- amc.rocketsoftware.co.jp（curl）：ED 2.1、ED 2.3、ED 2.3 U1、VC 2.3 U2、ED 3.0、VC 4.0、VC 5.0、VC 11.0 的 PREPROCESS（HRCDRHCDIR56），VC 11.0 的 SEQCHK（HRCDRHCDIR5W）和 22 个集成预处理器页面 HRPPRHPREP01 至 1B（`VC23U2/html/` 返回 404）：BASIS 只出现在 HRPPRHPREP0F。`manuals/NE/books/Error_Messages.pdf`（日文，此处无法提取其字体）。`ED23U1/ed23indx.html` 只是 frameset。
- docs-be.rocketsoftware.com：12.0 Messages 的 COBCH0019 和 COBCH0537（见上）。
- microfocus.com：Reuze 6.0d 的 `lhcomp0c` 至 `lhcomp0f`（文字相同）。2.3 至 5.0 的英文页面（`VC23/EclWin`、`VC30/DevHub`、`VC40/EclWin`、`vc50/DevHub`、`ed30`、`ed40`）只返回重定向。
- Wayback Machine（`microfocus.com/documentation/reuze/60d/lhcomp0*` 的 CDX 和 `available`）："Temporarily Offline"。
- WebSearch：`"PREPROCESS(BASIS)" Micro Focus COBOL`；`Micro Focus COBOL "BASIS statement" "edit control file" text-name file COBCPY`；`"BASIS メカニズム" COBOL 編集制御ファイル`。只有 Micro Focus 和 IBM 的手册页面。
- 浏览器（Playwright MCP，headless Chromium）：
  - Yahoo! JAPAN：`"BASISメカニズム" OR "BASIS メカニズム" COBOL`（amc 的 HRLHLHCOMP0C、HRLHLHDSNI01U970、HRLHLHCPRO01U979、HRERRHSERRDO，NE 错误消息 PDF，IBM COBOL for Linux 的 BASIS）；`"BASIS statement" "text-name" "Micro Focus" COBCPY`（COPY 语句页面、IBM、无关页面）。
  - Bing：`"BASIS mechanism" "edit control file" COBOL`（en-US：无结果）；`"BASIS" "edit control file" COBOL COBCPY OR COPYEXT` 和 `COBOL BASIS 语句 INSERT DELETE 序列号 Micro Focus`（无关结果）。
  - Google（"unusual traffic"，429）和 DuckDuckGo（图片验证）：验证码，未绕过。
- 不是 Micro Focus 的证据，未采用：检索结果中也出现的 IBM BASIS 语句（basis-name 取自库）。

## Micro Focus 2.1 至 2.3：级别 16 至 18 的文件名映射（T0495，2026-12-25）

级别 16 至 18（Enterprise Developer、Visual COBOL 和 COBOL Server 2.1 至 2.3 Update 2）与 Server Express 4.0 SP2 及 3.0 至 11.0 一样，按 `dd_` 映射名称的每个元素。路径列表在 UNIX 上也以 `;` 分隔，只有 COBOL 3.2 用 `:`。手册只在 Windows 环境变量列表中提到 `DD_`，所以 UNIX 上在 `dd_` 之后查 `DD_` 仍只依据 Server Express 4.0 SP2 的 mgfile，与级别 19 至 24 相同。在 Windows 上，2.1 至 5.0 从 `COBCONFIG_` 而不是 `COBCONFIG` 读取配置文件。

手册所写（都在 `reference/micro-focus/`；结论和需要的修改在任务 T0495 中）：

- Visual COBOL 2.3 Update 2 的 ファイル名マッピング，BKFHFHNAMEU002：步骤与 3.0 至 11.0 相同，Windows 和 UNIX 各有一张表；只有 `dd_`。
- 2.1、2.2、2.2 Update 1 和 2、2.3、2.3 Update 1 的单页 ファイル名（`BKFHFHNAME`）：步骤相同，只写 Windows。
- 2.3 Update 2 的 複数パス，BKFHFHNAMES009：“UNIX： dd_dir=/a/b;/c/d;”，并有关于 OPEN INPUT、I-O、EXTEND、OUTPUT 和 SEARCHONCREATE（HRFLRHEXFH29，默认 OFF）的注释。Server Express 1.0、2.0、2.2、4.0 SP1 和 SP2、5.0、5.1 WrapPack 2 的 fhname 以及 11.0 的 BKFHFHNAMES009 在 UNIX 上也是 `;`。
- 2.1 至 2.3 Update 2 的 環境変数 (Windows)，HRENRHENVV01：“DD_ ファイル名マッピングを定義する環境変数を識別するために使用されます”。COBDATA 在 2.1 至 2.2 Update 2 中是“システムで使用するために予約されています”，从 2.3 起是 11.0 的文字（Windows 用 `;`，UNIX 用 `:`）。`COBCONFIG_` 与 3.0、4.0、5.0 相同；从 6.0 起为 `COBCONFIG`。
- 2.1 至 2.3 Update 2 的 環境変数 (UNIX)，BKCYCYAENV：有 COBCONFIG 和 COBDATA，没有 `dd_` 或 `DD_`。
- 2.3 Update 2 的 実行時構成，HRRTRHRTCF00 和 HRRTRHRTCF01：“COBCONFIG_ (Windows) または COBCONFIG (UNIX)”。没有默认路径。
- 2.3 Update 2 的 外部ファイル名割り当て，BKFHFHNAMES006：最后一个连字符及其之前的字符都被忽略，与 11.0 相同。
- 2.3 Update 2 的 強制ファイル名マッピングの例，HHFLCHNAME06：`$file1` 先查 `dd_file1`，再查 `file1`，最后打开文件 `$file1`。
- 2.3 Update 2 的 相違点のサマリー（GUID-B5925E0B）及其下各页：没有与 Server Express 或 Net Express 不同的文件名映射。
- 2.3 Update 2 的 環境変数：アルファベット順（GUID-F0C24B4E）：COBDATA“各項目はセミコロンで区切られます”，不分平台。同一版本的 HRENRHENVV01 按平台分别写，Server Express 4.0 SP2 的 cyaenv 也是（`COBDATA=pathname[:pathname]...`）。

检索无果（2026-12-25）：

- 用 curl 访问 amc.rocketsoftware.co.jp：`support/manuals.asp`；逐项查看 ED21、ED22、ED22U1、ED22U2、ED23、ED23U1、VC23U2 的目录 `tocViewVC.html` 和 ED23U2 的 `tocView.html`，查找 ファイル名、マッピング、環境変数、COBDATA、COBCONFIG、SEARCHONCREATE、`dd_`、移行、アップグレード。没有其他页面提到 `DD_`。VC23U2 没有 `mf-toc.html`（404），也没有 HRENRHENVV02、03；ED23 的 `html2/BKCYCYAENV.html` 是 404。
- microfocus.com/documentation：所有 URL 都重定向（301）到 OpenText。
- Wayback Machine（CDX）：`microfocus.com/documentation/visual-cobol/VC23*` 有 184 个快照，没有英文的文件名映射页。帮助文件 `VC_23u2HF9_for_Eclipse_for_UNIX.chm`、`VC_23u1HF3_…`、`VC_23_HF4_…` 都被截断（22.6 MB 中约 5 MB，来自 Common Crawl），无法打开。`enterprise-developer/ed23*`：没有快照。对 `supportline.microfocus.com/*` 和 `microfocus.com/documentation/*` 的带过滤查询返回“Temporarily Offline”。
- WebSearch：`"Visual COBOL 2.3" "Filename Mapping" dd_ environment variable "Multiple Paths"`。结果是 VC 3.0 至 10.0 的页面（microfocus.com，现已重定向），文字相同。
- 浏览器（Playwright MCP，headless Chromium）：
  - Yahoo! JAPAN：`"dd_" ファイル名マッピング "複数パス" COBOL UNIX` 只得到已读过的 amc 页面（SE40 fhname、ED22 BKFHFHNAME、ED90 和 VC23U2 VS2015 的 BKFHFHNAMEU002）。`"DD_" "dd_" "Server Express" OR "Visual COBOL" filename mapping environment variable` 得到 SE50 cyconf 和 cyaenv、docs.rocketsoftware.com 上 ED 9.0 的 Filename Mapping、VC 5.0 HRENRHENVV01、VC23U2 HODD00COMP（与 Net Express 共存：`COBCONFIG` 或 `COBCONFIG_`），以及 Rocket 论坛帖子“dd_ variable”（2016，讲在哪里设置，没有谈大小写）。
  - Bing（`"DD_" "dd_" filename mapping "Visual COBOL" UNIX "multiple paths"`）：结果无关（中国市场）。
  - DuckDuckGo：图片验证，未通过。Google：未尝试（验证码，T0435）。

<a id="mf-3-2-file-mapping"></a>

## Micro Focus 3.2：外部文件名映射（T0243，2026-12-25）

COBOL 3.2 写明了自己的文件名映射：其 System Reference 第 1 卷第 11 章。实质上与 Object COBOL 4.1 fhname 2.3 的映射相同，只有几处差别，因此级别 10 不必借用 4.1 的页面（实现的规则和拒绝的情况见 [execution.md](../dialects/compatibility/execution.md)）。

- 手册：Micro Focus COBOL System Reference, Volume 1，HP 编号 B2433-90044，“Edition Issue 2 April 1994”（`system-reference-1-2.htm`），即 COBOL 3.2.20 for Solaris 的 `main.1` 所列的 “COBOL System Reference (Issue 2, April 1994)”。第 2 卷为 B2433-90046，同一版次。
- 页面：第 1 卷 p. 51 第 11 章 “Operation”（dd_、`DD_`、第一个元素、`.` 写作 `_`、用 `:` 分隔的多路径、检索顺序、`%NLS%`、`&`、`$`、管道、COBDATA）；p. 59 数据文件分配；第 2 卷 p. 19 运行时配置文件中的 `setenv`，“`$COBDIR/cobconfig` if COBCONFIG is undefined”；第 2 卷 p. 72 COBDATA（“the initial colon indicates that the current directory is to be searched first”）。
- 此前没找到这本书，是因为 T0238 用错了 BB243390044 的后缀；索引 `http://www.3kranger.com/HP3000/mpeix/doc3k/` 列有 BB243390044.15145 与 BB243390046.15153。

检索记录（2026-12-25）：

- 本地：`reference/micro-focus/cobol-3.2-sun/`（`main.1`、`changes.1`、`file.1`：dd_LPT1、cobcap 由文件名映射取代、长路径的错误 188 与 75、对 “External File-name Mapping” 的引用）、`cobol-3.2.20-dgux/`、`cobol-4.0.5-dgux/`、HP 重印本的其他五本书（User Guide、Compatibility Guide）、`object-cobol-4.1/fhname.htm`。
- 3kranger.com：BB243390044.15145 全部 94 页与 BB243390046.15153 全部 105 页（已下载，现存于 `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/`）。BB243390045.15145、BB243390045.15146、BB243390046.15147：404。
- amc.rocketsoftware.co.jp，VC23U2/Eclipse：BKFHFHNAMEU002（每个元素、只有 `dd_`、`$`、`$$`）、BKFHFHNAMES009（多路径在 UNIX 上也用 `;`，`dd_dir=/a/b;/c/d;`）、S010、S002、S004 至 S006、U010、S011、S012（已下载）。该网站及其他地方都没有日文版 COBOL 3.2 手册。
- WebSearch：`"Micro Focus COBOL" 3.2 "file-name mapping" dd_ COBDATA "System Reference"`（REUZE、Net Express 3.0/3.1、Object COBOL 4.1、ED 2.3 的 fhname 页；没有 3.2 的页面）；`Micro Focus COBOL 3.2J ファイル名マッピング dd_ 環境変数 COBDATA`（Visual COBOL 5.0 至 10.0 的文件处理环境变量页；没有 3.2J 的内容）。
- 浏览器（Playwright MCP，无头 Chromium）：Yahoo! JAPAN `"Micro Focus COBOL" "System Reference" "File-name Mapping" 3.2`（一条结果：BB243390044.15145/59.htm，即同一本书）与 `Micro Focus COBOL 3.2 ファイル名マッピング dd_`（SE 4.0 的 cyaenv、VC 5.0 的 HRENRHENVV01、无关页面）；Bing `"Micro Focus COBOL" "3.2" "External File-name Mapping"`（zh-CN 结果，无关）；DuckDuckGo 出图片验证，未绕过。

## Micro Focus：没有语句的 ELSE 和 WHEN OTHER，代替 THAN 的 THEN（T0463，2026-12-25）

编译器消息手册对两者都有说明：没有语句时编译器假定为 `CONTINUE`，`THEN` 代表 `THAN`。见[兼容性](../dialects/compatibility/README.md)。

- COBCH1113（Enterprise Developer 2.3 的 HRERRHSERRN6，`ED23/html`，以及 11.0，`ED110/Eclipse`）：“Imperative statement missing - CONTINUE assumed”；程序“含有后面没有无条件语句的条件语句”。
- COBCH0676（同上的 HRERRHSERRHC）：“THEN used instead of THAN”。2.3 Update 2 和 11.0 的 HRLHLHPDF60A：“THEN may be used instead of THAN”。
- 通过 Enterprise Developer 11.0 的目录（`toc.tsv`，从消息 COBCH0001 起）查找 `ELSE`、`WHEN OTHER`、`THAN` 和 `無条件文` 找到；在那里还看到 COBCH0585“Imperative statement missing”（HRERRHSERREZ），它没有说明何时代替 COBCH1113 给出。

## Micro Focus：COPY PREFIXING 的地址名，字节数较少的 BINARY (n)（T0463，2026-12-25）

HRLHLHCOMP02 列为 `PREFIXING` 改名对象的地址名是 Hitachi 的，Micro Focus 没有定义它的语法；字节数少于图像所需的 `BINARY (n)` 仍然拒绝，现在作为点 UDT046。

- Visual COBOL 8.0、11.0 和 Enterprise Developer 11.0 的 HRLHLHCOMP02 中的「アドレス名」是这里日文手册中该词唯一的用处（grep `visual-cobol-*-ja`、`enterprise-developer-*-ja`）。
- Hitachi COBOL2002 言語 拡張仕様編（3021-3-605-60）15.2.1（第 308 页）：地址名是用户定义字，在工作存储节或局部存储节的数据描述项中由 ADDRESSED 子句定义。`ADDRESSED` 不在这里的任何 Micro Focus 手册中（grep `reference/micro-focus`），语法也只对 Hitachi 接受它。
- Visual COBOL 11.0 的 HRLHLHPDF40Q：字节数可以小于、等于或大于图像的 9 所需的字节数；放不下的数怎样没有说明。TRUNC（HRCDRHCDIR73）只截到图像的位数。

## Micro Focus：LINKAGE SECTION 以外的偏移的 78 级常量，表的 LENGTH OF（T0463，2026-12-25）

没有页面说明 LINKAGE SECTION 和 EXTERNAL 记录以外的记录放在哪里，也没有说明有 `OCCURS` 的项的 `LENGTH OF` 是一次出现还是整个表；两者现在是点 UDT047 和 UDT048。

- Visual COBOL 和 Enterprise Developer 的 HRLHLHPDF40R，以及 Net Express 4.0、Server Express 2.0 和 Object COBOL 4.1 的 lrpdf4：`NEXT` 和 `START OF` 在 LINKAGE SECTION 和 EXTERNAL 记录中从 01 级项的开头算起，在其他地方从 DATA DIVISION 或 LOCAL-STORAGE SECTION 的开头算起。
- ALIGN（HRCDRHCDIR14）只把 01 级和 77 级项放在边界上；没有页面说明记录之间是什么。
- `LENGTH OF`：项的“the size of the storage allocated for”（HRLHLHPDF40R、lrpdf4）；特殊寄存器：“the current number of bytes of storage used by”（HRLHLHCLANU020、lrclan）。两者都没有提到有 `OCCURS` 的项。

<a id="mf-3-2-tunables"></a>

## Micro Focus 3.2：运行时可调参数（T0503，2026-12-25）

COBOL 3.2 有自己的 14 个运行时可调参数，见其 System Reference Vol 2 第 26 章 p. 19；3.2 的手册确定了其中大多数的作用。两个值仍是点 `URR044`，没有页面说明如何读取的行是 `URR043`。

- 列表：System Reference Vol 2 p. 19（B2433-90046，BB243390046.15153/19）。
- `isam_open_key_check=TRUE` 已确定：OPEN 时检查键（p. 19）；固定文件属性冲突使 OPEN 失败（Language Reference p. 58 的 OPEN 规则 6，BB243390047.15064）；键是固定文件属性（术语表 p. 85）；状态为 39（p. 80）；该检查始于 1.3 且 "is configurable"（发行说明 `cobol-3.2-sun/changes.1.html` 的 "ISAM Key Check"）。按这里的 OPEN 执行，给出 39。
- `isam_open_key_check=FALSE`（默认值）：“Specifies whether or not the key descriptions specified in the program should be verified with those in an existing file during open processing”（p. 19），所以 OPEN 时不核对键。查找了此时 OPEN 和之后的 I/O 如何对待键不符的文件：p. 19、Vol 2 的索引（p. 105，只指向 p. 19）、Language Reference（pp. 58、80、85）和 `changes.1.html` 的 "ISAM Key Check"（只说 1.2.0 不检查定长文件）。都没有说明：这样的 OPEN 被拒绝（T0527），与 NOKEYCHECK（HRCDRHCDIR3Z）相同。
- `same_proc_excl_detection=TRUE` 已确定：同一运行单元的 OPEN 受到与其他运行单元的 OPEN 相同的检查（`changes.1.html` 和 `cobol-3.2.20-dgux/man2-changes.html` 的 "Detection of multiple OPENs"；User Guide p. 35，BB243390049.15066/35；Vol 1 p. 30，BB243390044.15145/30），即 "file locked"，9/065（User Guide p. 36）。作为这里未实现而拒绝：没有运行单元之内的这些检查。
- `long_filenames=FALSE` 未确定：Vol 1 p. 59（BB243390044.15145/59）对过长的名字只说有 FILE STATUS 时 "a file status error"，没有时致命错误 188；没有状态码。
- `command_line_linkage=FALSE` 未确定：p. 19 和索引指向的 User Guide p. 18（Passing the Command Line，BB243390049.15066/18）只说明 TRUE 时 Linkage Section 得到什么。
- `isam_block_size`：p. 19 允许 512、1024、2048 和 4096（2048 时节点为 1536 字节）；Vol 2 p. 54 和 `file.1.html` 只列出 512、1024 和 4096。它只改变磁盘上的内容，所以四个值都接受。
- 行（`URR043`）：第 26 章（pp. 17-19）说错误会结束运行时系统，但没说未知名字是否算错误；80 个字符只对注释说明，"including any new-line"；数字只说 "integer"。App L 的 COBCONFIG（p. 70）和索引（p. 105）只指向这些页；发行说明只说 cobconfig 取代了 cobcf。
- 还搜索了：Vol 2 全部 105 页和 Vol 1 的 94 页中的 `cobconfig`、`tunable` 和各可调参数名；3.2 的发行说明（`cobol-3.2-sun/*.html`、`cobol-3.2.20-dgux/*.html`）。cyconf 的 14.3 和 14.4（八进制和十六进制数字、略去未知名字）属于 Server Express 4.0 SP2，不是 3.2 的证据。

## SQLERRD(1)：Pro\*COBOL 与 Db2 for z/OS（T0473，2026-12-25）

Pro\*COBOL 没有为 `SQLERRD(1)` 规定任何值：从 Oracle Precompilers 1.8 到 Pro\*COBOL 26 的每本手册都说 "This field is reserved for future use"，`SQLERRD(2)`、`(4)`、`(6)` 也一样；`SQLERRD(5)` 存放解析错误偏移。对 Db2 for z/OS，文档之间的矛盾在 Db2 12 和 Db2 13 中都存在：SQL Reference 的表说 `SQLERRD(1)` 和 `SQLERRD(2)` 各自包含静态可滚动游标的行数，Application Programming and SQL Guide 说两者合起来是一个双字值，`SQLERRD(1)` 是高位字。

找到的内容：

- Pro\*COBOL "SQLERRD" 一节（8.3.4.5）："SQLERRD(1) This field is reserved for future use. SQLERRD(2) This field is reserved for future use."，见 Programmer's Guide 8.0.5、9.2、10.2、11.1、11.2、12.1、12.2、19（p. 8-9）、23（p. 8-9）和 26，以及 Programmer's Guide to the Oracle Precompilers 1.8（`ch08.htm`，"SQLERRD"）。日文版 19 与 26：「このフィールドは、将来の使用に備えて確保されています。」（`error-handling-and-diagnostics.html`，GUID-FC85E714-9147-4B58-A6FD-D54FA4710920）。图 8-2 声明 `05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMPUTATIONAL.`，没有 VALUE。
- Pro\*COBOL 19，8.3.3.4 "Parse Error Offset"："an offset is stored in the SQLCA variable SQLERRD(5)"；1.8 `ch08.htm`："SQLERRD(5) This field holds an offset that specifies the character position at which a parse error begins"。
- Db2 12 SQL Reference SC27-8859-02，表 236 "Fields of SQLCA"（p. 2423）：SQLERRD(1) "For a sensitive static cursor, contains the number of rows in a result table when the cursor position is after the last row (that is, when SQLCODE is equal to +100)"；SQLERRD(2) 是同一句话。FETCH 语句（pp. 2040–2041）："The number of rows of the result table are returned in the SQLERRD1 and SQLERRD2 fields of the SQLCA"（AFTER、LAST、ABSOLUTE、RELATIVE）。
- Db2 12 Application Programming and SQL Guide SC27-8845-02，"Determining the number of rows in the result table for a static scrollable cursor"（p. 763）："SQLERRD(1) and SQLERRD(2) together form a double-word value that contains the number of rows in the result table"；其 C 示例把 `sqlerrd[0]` 打印为 "High-order word"，`sqlerrd[1]` 为 "Low-order word"。同一章 OPEN 之后的属性："These two fields together contain a double-word integer"。`GET DIAGNOSTICS ... DB2_NUMBER_ROWS` 是 DECIMAL(31,0)。
- Db2 13 在线文档（ibm.com/docs，2026-12-25）："Description of SQLCA fields"（`db2-for-zos/13?topic=sqlca-description-fields`）和 AP Guide 页面（`SSEPEK_13.0.0/apsg/src/tpc/db2z_determinenumberrowsstaticscrollablecursor.html`）有同样的两段文字。
- Micro Focus OpenESQL，"The SQLCA Data Structure"（Visual COBOL 12.0 iaf1742952518103，Enterprise Developer 10.0 dlo1743377749588）："SQLERRD(1) SQL server error number. SQLERRD(2) SQL server severity."（已处理：拒绝，`openesql.md`）。

检索过但没有进一步答案（2026-12-25）：

- 本地 `reference/`：`oracle/` 下所有含 `SQLERRD` 的文件（Pro\*COBOL 手册 8.0.3 至 26 的英文与日文、Pro\*C 19、Precompilers 1.8、Pro\*COBOL 1.8 supplement）和 `micro-focus/`（NE 3.0 至 VC/ED 12.0 的 OpenESQL、COBSQL、PROCOB 页面）；`ibm/db2-zos-12-*.pdf`（所有 `SQLERRD(1)`、`SQLERRD1`、`DB2_NUMBER_ROWS`）。没有任何 Micro Focus 页面描述 Db2（DB2 ECM、HCO）的 SQLCA 中 SQLERRD(3) 以外的字段。
- ibm.com/docs：Db2 10 `SSEPEK_10.0.0/sqlref/src/tpc/db2z_sqlcafields.html` 只返回标题。
- WebSearch：`"SQLERRD(1)" "SQLERRD(2)" "double-word" OR "doubleword" scrollable cursor number of rows result table`：Db2 10 和 12 的 AP Guide 页面（en、es、zh、ja），Db2 for i 的字段说明（OPEN 之后的 SQLERRD(2)，另一产品），CLI 页面。
- 浏览器（Playwright MCP，无头 Chromium）：
  - Bing：`"SQLERRD(1)" "high-order" "SQLERRD(2)" "low-order" scrollable cursor`：无关结果。
  - DuckDuckGo：图片验证，未通过。
  - Yahoo! JAPAN：`SQLERRD(1) SQLERRD(2) ダブルワード スクロール・カーソル 行数`：Db2 12 的日文 AP Guide 页面（同样文字）和 Oracle 的プリコンパイラ手册；没有能调和 Db2 两段文字的内容。

<a id="mf-cobconfig-defaults"></a>

## Micro Focus 11.0：只接受默认值的调优参数（T0528，2026-12-25）

更晚级别运行时配置文件的六个调优参数只接受默认值，因为各页只说明其他值的用途，没有说明运行结果。它们是点 `URR045` 到 `URR050`（清单 `UDI053` 到 `UDI058`）。

- `command_line_linkage`（`URR045`）：Enterprise Developer 11.0 和 10.0 的 HRRTRHRTCF05 给出默认值 FALSE（Windows）和 TRUE（UNIX）、TRUE 传给连接节的内容，以及 "このランタイム チューナーはリンクされた実行可能ファイルでのみ動作します"；Server Express 4.0 SP2 的 cyconf 也有它，默认值 TRUE。都没有说明不是链接后可执行文件的运行在另一个值下得到什么。指令 COMMAND-LINE-LINKAGE 已实现。
- `entry_point_mapper`（`URR046`）：HRRTRHRTCF1E 以及 HRRTRHRTCF1F、HRRTRHRTCF1P 只说 TRUE 打开映射器，没有说名称从哪里来。Server Express 4.0 SP2 的 cyconf 中没有。
- `error_on_duplicate_entry_point`（`URR047`）：HRRTRHRTCF1T 在装入含重复入口点的程序时给出 RTS 119 "Symbol redefined"；没有页面说明运行中何时装入程序。Server Express 4.0 SP2 的 cyconf 中没有。
- `intra_process_record_locking`（`URR048`）：HRRTRHRTCF0S 和 Server Express 4.0 SP2 的 cyconf 在 FALSE 时把进程内打开两次的文件的共享和锁交给操作系统，没有说明它怎么做。
- `strict_file_locking`（`URR049`）：GUID-0DC41FD2 说 FALSE 是为了向后兼容，没有说明以前的行为。Server Express 4.0 SP2 的 cyconf 中没有。
- `filename_quote_char` 为 NUL（`URR050`）：HRRTRHRTCF11 和 cyconf 给出一个字符，默认 `"`；`\0` 只作为 `filename_escape_char` 的默认值出现（HRRTRHRTCF12：NUL 字节作为转义字符；cyconf：没有转义字符）。

另有五处拒绝在 2026-12-25 成为点（T0543），依据是 `reference/micro-focus/` 中保存的页面（日文版 Enterprise Developer 11.0；Server Express 4.0 SP2 的 cyconf）：

- `arguments_are_initial`（`URR051`）：HRRTRHRTCF0P 说明了 TRUE 时经触发程序（`run`、`cobrun`：参数 0 是触发程序，参数 1 是主程序）运行的参数，以及 FALSE 时的参数（参数 0 总是主程序）。Server Express 4.0 SP2 的 cyconf 说法相同，并说经可执行文件运行时，无论该参数如何，参数 0 都是可执行文件名。两者都没有说明两者都不是的运行。
- `screen_cols`、`screen_lines`（`URR052`、`URR053`）：HRRTRHRTCF0F 和 HRRTRHRTCF0G 给出 Application Output 窗口或控制台的初始宽度和高度，0 到 255，控制台的默认值来自操作系统。两者都没有说明 0 是什么，也没有说明控制台无法取得该尺寸时怎样。Server Express 4.0 SP2 的 cyconf 中没有。
- `acu_library` 和 `ansi_input_mode` 不是点：GUID-DD639017 说明了 aculibs 给出什么（F-ERRNO 等外部数据项，ACUCOBOL-GT 有文档），HRRTRHRTCF03 说明 TRUE 以 Windows 的 ANSI 字符集读取按键。两者这里都没有实现。
- COBOL 3.2 的 `isam_open_key_check=FALSE`（`URR054`）和 NOKEYCHECK（`URR055`）：由 T0527 和 T0216 搜索（见 [3.2 的可调参数](#mf-3-2-tunables)；HRCDRHCDIR3Z 和 Server Express 4.0 SP2 的 mgfile）。各页说明检查键时的结果，或指名不一致的键的 I/O 得到什么，没有说明 OPEN 和其他 I/O 对键不一致的文件怎样。

<a id="mf-rewrite-collection-literal"></a>

## Micro Focus 2.1 至 2.2 Update 2：集合的 REWRITE FROM 字面量（T0531、T0536，2026-12-25）

集合的 `REWRITE … FROM` 字面量自级别 16（2.1）起接受，与其 `KEY` 字面量相同。2.1 至 2.2 Update 2 的图只画了标识符，但这些版本有两个页面写了字面量，PM 裁定 2.1 也照此处理（T0531）。

找到的内容（都在 `reference/micro-focus/`；amc = `https://www.amc.rocketsoftware.co.jp/manuals/<site>/html/<page>`）：

- ED22、ED22U1、ED22U2 和 ED23 的 COBCH1644 “Cannot use KEY phrase with WRITE statement applied to lists”，GUID-CE0C473B：“you can use the KEY phrase with the REWRITE statement, which enables you to write to a specific location in your list”，并有 `rewrite stringlist from "New item" key 2 *> but this will update list at key 2`。ED22 和 ED22U1 字节相同；ED21 返回 404。
- 其上级页面 GUID-2AE60433（COBCH1641 - COBCH1660）在 ED22 至 ED23 中列出它（ED21：404）。ED22 至 ED22U2 的 tocView.html 都不链接这两个页面；各页面的反馈主题标明了所属版本。
- 2.1 至 2.3 的 REWRITE Collection，GUID-54161CCB：示例 `rewrite stringList from "ITEM REWRITE" key 0`。2.1 至 2.2 Update 2 的正文字节相同；2.3 只有空白不同。
- 图 GUID-7FC564F6：2.1 至 2.2 Update 2 为 `REWRITE identifier-1 FROM identifier-2 KEY identifier-3`；2.3 起（3.0 的字节）为 `FROM {source-literal | source-identifier} KEY {key-literal | key-identifier}`，并有 `INVALID KEY` 和 `END-REWRITE`。
- 2.1 至 2.2 Update 2 的同族页面情况相同：READ Collection（GUID-07B98262，图 GUID-129A6E5F）和 WRITE Collection（GUID-9F37A708，图 GUID-C13D0E12）的示例都有图里没画的写法（`read stringList into val key 0`；`write stringList from "item 0"` 没有图中必需的 `KEY`）。语法仅凭示例就自级别 16 起对这四个语句接受 `KEY` 字面量。
- 2.2（GUID-BB691CCC）、2.2 Update 1（GUID-D006DDF0）、2.2 Update 2（GUID-AD5D0C55）和 2.3（GUID-333CECD0）的新功能页面（从 ED23 读取）：集合语句没有变化，因此没有任何页面说字面量是 2.3 才加入的。

查找过但没有更多答案（2026-12-25）：

- `reference/`：2.1 至 11.0 的 GUID-54161CCB 和图 GUID-7FC564F6，按 SHA256 比较；同族页面 GUID-07B98262、GUID-9F37A708、GUID-D45B9275 和 GUID-03EEDEF5 及其图。`enterprise-developer-2.1-en` 没有 JVM 集合页面。2.1 和 2.2 Update 2 的 `HRLHLHCLAN01`、`HRLHLHCPRO01` 和 `HRLHLHGLOS01`：没有列表 REWRITE 的内容。
- 用 curl 查 amc：遍历 ED21、ED22、ED22U1、ED22U2 和 ED23 的 `tocView.html`，查找 集合、コレクション、リスト、辞書、collection、dictionary、新機能 和 COBCH16xx。命中：六个集合语句页面、COBCH1606 和 COBCH1607（2.1；与字面量无关），以及 ED23 的新功能子树，连同 JVM COBOL 支持 GUID-DEAFFCA6 和 JVM 代码 GUID-9D20701D：集合没有变化。
- microfocus.com/documentation：`visual-cobol/{VC21,VC22,VC221,VC222,VC23}/EclWin/GUID-54161CCB…` 和 `enterprise-developer/{ed22,ed221,ed222,ed23}/ED-Eclipse/…` 全部重定向到 OpenText 的 404。
- Wayback Machine：在 `documentation.microfocus.com` 的 infocenter 路径和 `www.microfocus.com/documentation/` 下用 availability API 查 GUID-54161CCB 和 GUID-7FC564F6：没有存档（23 次）或出错（7 次）。CDX 回答 “Temporarily Offline”，连已知的存档也返回空，当天无法使用。
- WebSearch：`"rewrite stringList from" COBOL`、`"REWRITE Collection 文" COBOL リスト 辞書`、`COBOL REWRITE 集合 列表 字典 "rewrite" "key 0" Micro Focus JVM COBOL`，以及加上 `"source-literal" "collection-identifier"`、`Visual COBOL 2.2 collection syntax` 的同类查询，和 `site:community.rocketsoftware.com OR site:portal.microfocus.com …`。命中只有 VC 2.3 至 9.0 的 GUID-54161CCB、9F37A708 和 07B98262，示例相同；没有 Rocket KB 或社区帖子。
- 浏览器（Playwright MCP，无头 Chromium）：
  - Google：429，验证码。DuckDuckGo（html 和 JS 版）：图片验证。Bing：无关的日本市场结果。
  - Yahoo! JAPAN：`"REWRITE Collection" "stringList" COBOL` 只得到 academia.edu 上 2017 年的一本书（不是 2.x 的手册，未打开）；`"REWRITE Collection 文"` 得到 ED23U1 的 GUID-CE0C473B，由此找到了结论。

<a id="mf-data-without-section-header"></a>

## Micro Focus：调用原型或方法中有数据却没有节头（T0505，2026-12-25）

两者都有页面依据，而且原本都已接受；现在调用原型的 `ENTRY` 也可以不写过程部的头部。方法中的这些数据项是它的局部存储。

找到的内容（都在 `reference/micro-focus/`）：

- 调用原型的示例 `sample.cpy`：`program-id. "c_typedefs" is external.`，接着是没有任何头部的 77 级和 01 级 `TYPEDEF` 数据项，然后是没有过程部头部的 `entry "my_C_function" using …`。Enterprise Developer 2.1（英文）和 Visual COBOL、Enterprise Developer 3.0 至 11.0（日文）的 HRLHLHEXAM02，Mainframe Express 3.0、Net Express 5.0 和 5.1 WrapPack 1、Server Express 4.0 SP1、4.0 SP2、5.0 和 5.1 WrapPack 2 的 lhexam02，以及 COBOL 3.2 的 Language Reference - Additional Topics（1994 年；HP MPE/iX 5.0 重印本，`additional-topics-51.htm`）都相同。2.1 至 2.3 Update 2（日文）中是 HRLHLHEXAM01。
- 方法的数据，Server Express 4.0 SP2 的 opmeth（“Method Data”）：“A method can also have data of its own; you can declare the following types of storage section in a method: Local storage .. Linkage”。
- Server Express 4.0 SP2 的 opclap（参数化类）：方法 "add" 在 `method-id. "add".` 之后、`linkage section` 之前直接写了 `01 newEntry usage object reference LinkEntry.`；它的其他方法写了 `local-storage section.`（Server Express 2.0 的 opclap 是另一个示例，没有这种写法）。
- Personal COBOL 1.1 类库的 chararry.cbl（1996 年）：方法 "setValue" 在 `method-id.` 之后、`linkage section` 之前直接写了三个 01 级数据项。
- 托管 COBOL：method-specification（GUID-2D5E9319，页面 GUID-09EFFEEC，2.1 至 12.0）在方法头之后画了 `[ local-data-item ... ]`；2.1 的示例在 `method-id` 之后直接写了数据项。

查找过但没有更多答案：`reference/` 中只有 Server Express 4.0 SP2 的 opmeth；Visual COBOL 11.0 的 OO 页面（HRLHLHOOXT01 至 08、HRLHLHPDFX01 至 09）没有提到方法中节的头部。

<a id="mf-typedef-level-77"></a>

## Micro Focus：77 级的 TYPEDEF（T0549，2026-12-25）

从 COBOL 3.2（1994）到 12.0 的每个版本，手册都自相矛盾：语法规则只允许在 01 级写 TYPEDEF，而调用原型的示例、它的说明文字和随附工具 h2cpy 的文档化输出都把 C 的基本类型声明为 77 级的 typedef。没有哪条编译器消息把 TYPEDEF 和级号联系起来，所以也没有更新或更具体的页面能定论。

找到的：

- 规则，只限 01 级：HRLHLHPDF40P 和 HRLHLHPDF402（Visual COBOL 与 Enterprise Developer 2.1 到 11.0，英文和日文），`qo51SC5ugeFXC~jy9tmaWQ` 和 `Tfjic764VsGVq1VCOQiEog`（Visual COBOL 12.0），`4vTyLBh3YcG8IdJmgCZvbQ`（11.0 英文），`lhpdf40p.htm`（Net Express 5.0），`lrpdf4.htm`（Net Express 3.0 到 4.0、Server Express 1.0 和 2.0、Object COBOL 4.1），COBOL 3.2 Language Reference 第 33、37 页（HP MPE/iX 转印本，`language-reference-33.htm`、`-37.htm`）："The TYPEDEF clause can be specified only in data description entries whose level-number is 01."
- 调用原型示例 sample.cpy 中的 77 级及其说明：HRLHLHEXAM02（英文 2.1，日文 3.0 到 11.0），HRLHLHEXAM01（日文 2.1 到 2.3 U2），`E0xhRPhdpL~1Y3O2QRXHuw`（12.0 英文），`lhexam02.htm`（Net Express 5.0、Server Express 4.0 SP2、Mainframe Express 3.0），COBOL 3.2 Additional Topics 第 51 页：`77  int  pic s9(9)  comp-5 is typedef.` 和 "Level 77's that map all the basic C data types to COBOL typedefs"（日文：「C の基本的なデータ型を COBOL の型定義にマッピングするレベル 77 のデータ項目」）；按 "Remove the level 77 data items that are not needed" 编辑后的副本仍保留四个 77 级 typedef。
- h2cpy 一章中的 77 级：Object COBOL 4.1、Server Express 2.0 和 4.0 SP2（日文）的 `prh2cp.htm`：输出中有 "general COBOL typedefs that correspond to equivalent C data types"，列为 `77 char pic s9(2) comp-5 is typedef.` 等。COBOL 3.2 User Guide 第 60 页（Motif 的 MainW.cpy）：`77  data-pointer      pointer is typedef.`、`77  uns-int  pic 9(9) comp-5 is typedef.`
- 没有级号消息：12.0 Messages 的目录（`toc.json`，1929 个 COBCH 标题）中提到 TYPEDEF 的有六条，COBCH0696、0756、1551、1874、1888 和 2405（须为第一个子句，仅限大型机仿真），没有一条关于级号。级号消息 COBCH0206、0219、0225、0298 和 0344 不提 TYPEDEF。作为对照，Fujitsu NetCOBOL 有 JMN1693I-S「TYPEDEF 句はレベル番号 01 の項目だけに指定できます」（消息手册，见于 Yahoo! JAPAN 摘要），Micro Focus 没有对应的消息。

检索过但没有更多答案的（2026-12-25）：

- 本地 `reference/micro-focus/`：`visual-cobol-*`、`enterprise-developer-*`、`net-express-*`、`server-express-*`、`object-cobol-*`、`mainframe-express-*`、`cobol-for-unix-hp-mpeix-5.0`、`personal-cobol-1.1`（其 `c2.cpy` 只用 01 级）中所有含 `typedef` 的页面。
- amc（curl）：Visual COBOL 11.0 的 h2cpy 子树（HHUICHH2CP02、GUID-3A2313B8、GUID-AA2B78F2、HHUICHH2CP0A、HHUIRHH2CP08、HHUICHH2CP0B、HHUIRHH2CP09、HHUIRHH2CP0A、HHUIRHH2CP0E 到 0G、HHUIRHH2CP02、BKPRPRH2CP）：只有 01 级 typedef，不再印出通用的 77 级 typedef 列表。调用原型 HHCLCHCALL12、14、15、17（cbltypes.cpy、cblproto.cpy）：只有 01 级。
- docs-be.rocketsoftware.com：上面的十一条消息（已存入 `reference/`），COBCH0240（`ioq1742953157594`，关于报表项）。
- WebSearch：`Micro Focus COBOL "77" "is typedef" level 77 TYPEDEF`、`COBOL TYPEDEF 句 レベル 77 Micro Focus`、`"is typedef" "77" h2cpy sample.cpy c_typedefs`、`COBCH TYPEDEF level 01 error message Micro Focus "TYPEDEF" "level"`、`site:amc.rocketsoftware.co.jp TYPEDEF 77 レベル 型定義`：上述页面，isCOBOL（允许 01 或 77，其他厂商），Fujitsu BS2000（只限 01，其他厂商）。`10252761.microfocus.com` 无法解析。
- 浏览器（Playwright MCP，无头 Chromium）：Google 返回 429（异常流量）；DuckDuckGo（html、lite 和完整版）出图片验证，未通过；Bing（`"comp-5 is typedef" 77`、`site:docs.rocketsoftware.com TYPEDEF "level 77" COBOL`）结果无关；Yahoo! JAPAN `COBOL "is typedef" 77 レベル TYPEDEF句`：amc 上的 HRLHLHEXAM01 和上述 Fujitsu 消息。

<a id="versions-and-iso-t0015"></a>

## ILE COBOL、ACUCOBOL-GT 和 NonStop 的第二个版本，日立的变更履历，ISO 文本（T0015、T0010、T0039，2026-12-25）

用真实浏览器（Playwright MCP，无头 Chromium）和 curl 找到了 T0015 要的四种资料中的三种和两份公开发布的 ISO 文本；另一个版本的 NonStop 手册只在第三方网站上。ISO/IEC 1989:2023 的正文，以及 2014 年正式发布的正文，在任何公开的地方都没有找到。文件列在 [reference/README.md](../../../reference/README.md)（标有 T0015 的行）。

找到的：

- ILE COBOL Language Reference V6R1，SC09-2539-06（2008）：`public.dhe.ibm.com/systems/power/docs/systemi/v6r1/en_US/sc092539.pdf`。同一处还有 V5R4 和 V5R3，V7R1 为 404。其附录 E（p. 637）把 `COMP-5` 和 `COMPUTATIONAL-5` 标为 “(3)”，即不支持；7.3 标为 “(1)”，即 IBM 扩展。7.3 的手册本身列出了 7.1、7.2 和 7.3 新增的内容（“What's New”，pp. 5-7）。
- ACUCOBOL-GT extend 10.1.1 和 10.2.1 的发行说明：Wayback Machine 存有 `www.microfocus.com/documentation/extend-acucobol/1011/Extend_1011_Release_Notes.pdf`（2022-11-28）和 `…/1021/Extend_1021_Release_Notes.pdf`（2024-10-12）。线索是存档的 `acumanuals1021` 页面（2020-11-25），以前的搜索没有查过它。
  - 10.1.1 的 “What's New”：只有 ECN-4483（OEM 数据，`TRANSLATE-TO-ANSI` 恢复）。其余是修正。
  - 10.2.1 的 “What's New”：ECN-4540（RETURN-CODE 和 RETURN-UNSIGNED 按线程保存）、ECN-4560、ECN-4552、ECN-4577、ECN-SQL160 和 ECN-SQL161。ECN-4585 改变了树视图的一个消息。都不改变语法。
  - docs.rocketsoftware.com 上 ACUCOBOL-GT 10.5.1 和 11.0 文档的附录 C 也有同样内容：“Changes Affecting Version 10.1.1” 和 “Changes Affecting Version 10.2.1”（map `_5rpVTQ1O1eamOr8WSvEng`，topic `vIg3UG1rCpBbNw1VsMAI1Q` 和 `bxIdkvQx5Nf4ynR657oQrw`）。那里 10.5.0、10.5.1 和 11.0 的发行说明只列各自的 ECN。
- 日立 COBOL2002 的日文变更履历：itpfdoc.hitachi.co.jp 上的拡張仕様編也有 HTML 版，带 “変更内容” 和 “付録 各バージョンの変更内容”：
  - 3021-3-605-60：`GD450003.HTM` 和 `GD450588.HTM`（付録D，3021-3-605 至 -50 的所有版次）；-50：`GD450003.HTM`；-40：`GD450002.HTM`。
  - 3020-3-D45-Q0：`GD450003.HTM` 和 `GD450576.HTM`（付録C，A0 至 P0）；3020-3-D45-J0：`GD450003.HTM` 和 `GD450558.HTM`。
  - 因此不需要 poppler-data。
- HPE NonStop：没有 HP 或 HPE 自己发布的第二个版本。“HP COBOL Manual for TNS/E Programs”，520347-006（2010 年 8 月），只有 `nonstoptools.com/manuals/ECobol.pdf` 的 Wayback 副本（2015-02-20；该网站返回 503），是第三方网站；未使用，未保存。HP 自己在 `docs.hp.com/en/520347-00{3,4}/` 上的 520347-003 和 -004（Wayback，2008）被截断在约 130 KB，无法打开；-005 只有 2024 年的 301。`support.hpe.com/hpesc/public/api/document/c02126620` 是 862332-001（2016 年 5 月），即我们已有手册（862332-003）的第一版，不是另一个版本；未保存。
- ISO 1985 的内置函数：FIPS PUB 21-3 是 ANSI X3.23a-1989 “Intrinsic Function Module for COBOL” 的全文（`nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-3.pdf`）。ISO 1989:1985/Amd 1:1992 采用了它。42 个函数是第 2.5 节（ACOS）至第 2.46 节（WHEN-COMPILED），表 1 在 pp. A-30 至 A-32。扫描件的文字层是 OCR。
- ISO 2014：ISO/IEC FCD 1989（FCD 1.0，2010-07-13），SC22 以 N4561 公开发布（`www.open-std.org/jtc1/sc22/open/ISO-IECJTC1-SC22_N4561_ISO_IEC_FCD_1989__Information_technol.pdf`，901 页）。它比 CD 1.2（2009）新。其 8.9 的保留字和 87 个函数（第 15 章，15.7 ABS 到 15.93 YEAR-TO-YYYY）与 CD 1.2 相同。与 2001 年的 FCD 相比多了 11 个函数：COMBINED-DATETIME、FORMATTED-CURRENT-DATE、FORMATTED-DATE、FORMATTED-DATETIME、FORMATTED-TIME、INTEGER-OF-FORMATTED-DATE、LOCALE-TIME-FROM-SECONDS、SECONDS-FROM-FORMATTED-TIME、SECONDS-PAST-MIDNIGHT、TEST-FORMATTED-DATETIME 和 TRIM。
- ISO 2023：只有新功能列表。COBOL コンソーシアム「2023年版COBOL国際規格の新機能の概要」（高木渉，SC22/WG4 召集人；2024-10-08，2025-05-16 更新）。它依照标准前言中的列表，但略去了内置函数和指令。其中提到 `B-XOR`、`B-SHIFT-L`、`B-SHIFT-R`、`B-SHIFT-LC`、`B-SHIFT-RC`、63 个字符的字、带秒数的 `CONTINUE`、`DELETE FILE`、`EC-I-O-WARNING`、`PERFORM … UNTIL EXIT`、行顺序文件、`SUPPRESS WHEN`、`COMMIT` 和 `ROLLBACK`、`USAGE … NO SIGN` 等。
- JIS：ITSCJ 2021 年度的报告说，成为 JIS X 3002:2024 的 JIS 原案对应 ISO/IEC 1989:2014，JIS X 3002:2011 对应 2002。没有对应 2023 的 JIS。ISO 正在制定下一版 ISO/IEC DIS 1989（iso.org standard 87736）。

搜索引擎（2026-12-25）：

- Google：第一个查询就是 `/sorry/`（HTTP 429）；未绕过。
- DuckDuckGo：`duckduckgo.com` 是图片验证，`html.duckduckgo.com` 是空页面；未通过。
- Bing：每个 COBOL 查询的结果都与查询无关（Anna's Archive、问答页）；未使用。
- Yahoo! JAPAN：可用。约 55 个英文、日文和中文查询，从其结果页以同源 fetch 执行。

Yahoo! JAPAN 上的查询及结果：

- `"ILE COBOL" "Language Reference" sc09-2539`：`ibm.com/docs/…/ssw_ibm_i_71/rzasb/sc092539.pdf`、`ibm.com/docs/it/ssw_ibm_i_75/pdf/sc092539.pdf`（从这里都是 403）和 `public.dhe.ibm.com/…/v6r1/en_US/sc092540.pdf`（Programmer's Guide，由此找到 LR）。
- `ACUCOBOL-GT 10.1.1 release notes`、`"extend" "10.1.1" acucobol`、`"10.2.1" acucobol release notes`、`"Version 10.1.1" ACUCOBOL-GT`、`"extend 10.2.1" Micro Focus`、`ACUCOBOL-GT 10.2.1 リリースノート`、`ACUCOBOL-GT 10.2.1 发行说明`、`acumanuals1011`、`acumanuals1021`、`extend_1021.chm OR extend_1011.chm`：只有 `acumanuals1010` 和 `acuarchive` 页面以及 docs.rocketsoftware.com 上 9.2.5 和 10.5.x 的文档包；没有 10.1.1 或 10.2.1 本身。
- `"COBOL85 for NonStop" manual`、`"NonStop COBOL" manual TNS/E 528615`、`"HP COBOL for NonStop Systems" Manual`、`HPE NonStop COBOL Manual TNS/E TNS/X pdf`、`"COBOL85 Manual" Tandem pdf`、`site:bitsavers.org tandem cobol`（无结果）、`site:support.hpe.com "NonStop COBOL Manual"`、`"NonStop COBOL" マニュアル`、`"COBOL85" Tandem NonStop 手册`、`"862332-002" OR "862332-001" COBOL`、`"Native COBOL" NonStop "Manual"`、`"COBOL Manual for TNS and TNS/R Programs"`、`"520347" COBOL Manual TNS/E`、`"HP COBOL Manual for TNS/E Programs"`：`nonstoptools.com/manuals/ECobol.pdf`、HPE docId `a00022741en_us`（我们已有）和 `c02126620`。没有 TNS 和 TNS/R 的手册。
- `"ISO/IEC 1989:2023" draft pdf`、`"1989:202x" COBOL working draft`、`"ISO/IEC CD 1989" COBOL 2023`、`"ISO/IEC DIS 1989" COBOL`、`PL22.4 COBOL working draft 2020`、`"COBOL 2023" reserved words list`、`"ISO/IEC 1989:2023" "reserved words"`、`"ISO/IEC 1989:2023" new intrinsic functions`、`"COBOL 2023" "intrinsic function"`、`"ISO 2023" COBOL new functions gnucobol`、`COBOL 2023 標準 組込み関数 追加`、`COBOL 2023 国际标准 内部函数`、`COBOL 2023 新功能 保留字`、`"WG4" COBOL 2023 "foreword" new features list`、`"1989:2023" "B-XOR"`、`"ISO/IEC 1989:2023" 予約語`：iteh 样本（已有）、iso.org 页面、Wikipedia、COBOL コンソーシアム的文章、Qiita 和博客页面。没有 2023 的草案。
- `"1989:2014" FDIS COBOL pdf`、`"1989:2014" "reserved words" draft "FCD"`、`"ISO/IEC 1989:2014" "intrinsic functions" list FORMATTED-DATETIME`、`INCITS "COBOL" "working draft" 2014 "WD 1.11" OR "WD 1.12"`、`site:open-std.org 1989 COBOL`、`"cobolstandard.info" 2023 OR 2019 OR 2020 draft`、`"PL22.4" COBOL documents`、`"ISO/IEC TR 24716" COBOL`：open-std.org 的 SC22 页面，由此找到 N4561；没有更晚的。
- `JIS X 3002 COBOL 閲覧`、`JIS X 3002:2011 COBOL`、`JIS X 3002 COBOL 予約語 一覧`、`JIS X 3002:2024 予約語`：ITSCJ（原案的所有者）和 COBOL コンソーシアム的页面；kikakurui.com 和 jis.eomec.com 上的 JIS 文本副本不是所有者发布的，未打开。

直接打开或探测的地方：

- www.ibm.com：用 curl 访问 `docs/en/ssw_ibm_i_{61,71,72,73,74,75,76}/{pdf,rzasb}/sc092539.pdf`，用浏览器访问 `docs/en/i/7.5` 和 `…/ssw_ibm_i_75/pdf/sc092539.pdf`：全部 403（“IBM notice: The page you requested cannot be displayed”），连 2026-12-14 下载过的 7.3 也是。带窗口的浏览器可以取得 7.5 的两本手册（见[下文](#missing-manuals-browser)）。
- public.dhe.ibm.com `systems/power/docs/systemi/`：文件夹 v5r2、v5r3、v5r4、v6r1；`sc092539.pdf` 在 v5r3、v5r4、v6r1 下为 200，在 v7r1 下为 404。
- docs.rocketsoftware.com：搜索 API（`/api/khub/clustered-search`）以及 map `_5rpVTQ1O1eamOr8WSvEng`（10.5.1）、`nB056o8QN_tlVXpGJ0JQxA`（11.0）、`XZsV4h7bA0F89o33e9VSfg`、`MA~LdmBdIIA1lRPg6XFJQQ`、`0jWKypVyvYO34jj8uIBTMw`（10.5.x 发行说明）的目录。主题的阅读页在无头模式下只显示 “Skip to main content”；正文取自 `/api/khub/maps/<map>/topics/<topic>/content`。
- www.microfocus.com `documentation/extend-acucobol/acumanuals1010/`（浏览器）：重定向到 opentext.com。Wayback CDX：`acumanuals1021` 有 2020、2022、2024 年的；`acumanuals1011` 无；`1011/` 和 `1021/` 有 2023 至 2025 年的网页帮助页面。
- itpfdoc.hitachi.co.jp：`manuals/3021/30213605{40,50,60}/` 和 `manuals/3020/30203D45{J0,Q0}/` 的 `GD450001.HTM` 至 `GD450003.HTM` 及附录页；`3021360570` 为 404。
- Wayback CDX 中的 docs.hp.com：`en/520347-003/520347-003.pdf` 和 `en/520347-004/520347-004.pdf` 在 2008 年为 200，都只有 130,769 字节且已损坏；`en/520347-005/520347-005.pdf` 只有 301（2024）。Yahoo! JAPAN `"520347-006"`：只有 nonstoptools.com；`"520347-012" COBOL`：无；`site:support.hpe.com "COBOL Manual for TNS/E Programs" 520347`：只有 c02126620。
- nonstoptools.com `manuals/ECobol.pdf`：503。Wayback CDX：2015、2016、2022 年为 200（8.7 MB），2024 年（0.8 MB）。
- open-std.org：`jtc1/sc22/wg4/`（2000 年的页面，指向 cobolstandard.info）；`jtc1/sc22/open/`（2,344 个文件，到约 N4600，2010 年；只有 N4561 是 COBOL，N4171 是 2005 年的 WG4 会议纪要）；`jtc1/sc22/docs/documents`。
- Wayback CDX 中的 cobolstandard.info：`j4/files/` 有 931 个文件，最晚的是 2014 年的（`14-0002.doc`），还有 `std.zip`（CD 1.2，已有）；`wg4/open/` 有 2002 至 2004 年的文档和 `wd1-5.zip`，里面是 “STD 2005-07-07.pdf”，2005 年的工作草案，比 CD 1.2 旧；未保存。`isocobol.org`：无。
- isotc.iso.org `livelink/livelink/open/jtc1sc22`（Wayback 2015）：只有文件夹列表，有 “WG 04 COBOL”，没有文档。
- www.iso.org（`standard/74527.html`、`standard/87736.html`、OBP `obp/ui/en/#iso:std:iso-iec:1989:ed-3:v1:en`）和 webstore.ansi.org（`standards/iso/isoiec19892023`、`preview-pages/…1989-2023.pdf` 和 `…1989-2014.pdf`）：Cloudflare 验证页和 403；未绕过。
- jisc.go.jp `app/jis/general/GnrJISSearch.html`：“サービス停止のお知らせ”（502，JIS 检索和阅览服务已停止）；因此无法确认 JIS X 3002 的免费阅览。
- nvlpubs.nist.gov `nistpubs/Legacy/FIPS/fipspub21-{1,3,4b}.pdf`：200（保存了 21-3）；`fipspub21-4a.pdf`、`fipspub21-2a.pdf`：404。
- www.hitachi.co.jp `Prod/comp/soft1/cobol/pdf/cobol_trends.pdf`：幻灯片，日文没有文字层；未使用。

排除：Google、DuckDuckGo、iso.org 和 webstore.ansi.org 的验证以及 www.ibm.com 的 403 都没有绕过。不是所有者的网站上的 ISO、JIS 文本和 HP 手册的副本没有使用。

<a id="exec-sql-browser-search-t0547"></a>

## 没有手册定下的 EXEC SQL 点，用浏览器检索（T0547，2026-12-25）

浏览器检索没有定下八个点中的任何一个，因此全部仍然拒绝：`USQ071`（RAW 类型的 GET DESCRIPTOR 放入其他类型）、DESCRIBE BIND VARIABLES 的参数的 SQLNAME（`USQ074`）、对未打开的游标 FETCH 时的错误（`USQ077`），以及 T0539 的五个 OpenESQL 游标拒绝（[sql.md](sql.md#openesql-cursor-options-t0539)）。下面找到的页面要么重复 [sql.md](sql.md) 中已引用的内容，要么说的是别的语句或产品。

检索引擎（2026-12-25，Playwright MCP，无头 Chromium）：

- Google：第一个查询就是 `/sorry/`（HTTP 429）；未绕过。
- DuckDuckGo：`duckduckgo.com` 和 `html.duckduckgo.com` 都出图片验证；未通过。
- Bing：只按第一个词给结果（“Pro”“get”的词典页面）；未使用。
- Yahoo! JAPAN（显示 Google 的索引）：可用。50 个英文、日文、中文查询，从其结果页以同源 fetch 运行。
- docs.rocketsoftware.com：其检索 API（`/api/khub/clustered-search`），17 个查询；主题正文取自 `/api/khub/maps/<map>/topics/<topic>/content`。

**`USQ071`，RAW 项由 GET DESCRIPTOR 放入其他类型的宿主变量**：

- Pro\*C/C++ Programmer's Guide 19，14 “ANSI Dynamic SQL”（`docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/ANSI-dynamic-SQL.html`），GET DESCRIPTOR 的 Usage Notes：“For both input and output, you must set the type to be the external type of your host variable”；14.2：“The DESCRIBE execution produces internal types and lengths that differ from your host variable external types and length”。没有说项的 TYPE 与其他类型的宿主变量之间如何转换。
- Pro\*COBOL Precompiler Programmer's Guide 8.1.5，A68023-01，10 “ANSI Dynamic SQL”（`docs.oracle.com/cd/F49540_01/DOC/server.815/a68023/sqlansi.htm`），最早有 ANSI 动态 SQL 的版本：Usage Notes 相同，没有更多。
- Oracle Database Error Messages 19，SQL-02150 到 SQL-02159（`reference/oracle/database-error-messages-19.pdf`，154-7、154-8）：ANSI 动态 GET 和 SET 的 SQLLIB 错误（SQL-02151 精确数值项的宿主变量，SQL-02153 DATA 以外的字符项，SQL-02154 MODE=ANSI 时 DATA 没有有效的 TYPE，SQL-02156 指示变量的类型）。没有 DATA 项的 TYPE 与宿主变量不同时的错误。
- 查询（Yahoo! JAPAN）：`"GET DESCRIPTOR" RAW "Pro*C" ANSI dynamic type conversion`、`"GET DESCRIPTOR" RAW host variable conversion Pro*COBOL`、`"ANSI dynamic SQL" "GET DESCRIPTOR" RAW VARCHAR2 conversion`、`site:docs.oracle.com "GET DESCRIPTOR" "external type of your host variable"`、`Pro*COBOL GET DESCRIPTOR RAW 型変換 ホスト変数`、`Pro*C GET DESCRIPTOR RAW 类型 转换 宿主变量`、`Pro*C "SET DESCRIPTOR" TYPE 23 RAW hex`、`site:docs.oracle.com Pro*C ANSI dynamic SQL RAW datatype conversion DATA item`、`SQLLIB ANSI dynamic descriptor RAW to CHAR hexadecimal GET DESCRIPTOR`、`Pro*COBOL GET DESCRIPTOR RAW 十六进制 转换`。
- 找到的：Pro\*COBOL 指南 10.1、12.1、12.2、19、21、26（已有），Pro\*C 11.2、12.1、18、19 的 ANSI 动态 SQL 章（英文和日文），Pro\*C 26 Method 4（SQLDA，已有定论），nus.edu.sg 和 unipi.it 上的 10.2 指南副本（非所有者），SuperBOL SuperQL（第三方），PostgreSQL ECPG、富士通和 HiRDB（其他产品）。

**`USQ074`，DESCRIBE BIND VARIABLES FOR 的参数的 SQLNAME**：

- DESCRIBE INPUT（Server Express 5.1 WrapPack 2，主索引，XDB 的 SQL 参考；docs.rocketsoftware.com map `D~d8FlGOONuQUZ0v4cgZ6w`，topic `cmfwgow5Mf_cDNJ3W5~MMQ`）：“The XDB Server operating environment only provides syntax support for DESCRIBE INPUT at this time”，以及 “The SQLNAME field is not used”。这是 XDB 的 DB2 语句，不是 OpenESQL 的 DESCRIBE BIND VARIABLES。
- SQL 記述子領域 (SQLDA)（BKDBDBDATAS012，Visual COBOL 7.0，amc `manuals/VC70/VS2019/`）：“SQLDA には、入力パラメーターや出力カラムの詳細情報が格納されます。詳細情報には、各入力パラメーターや出力パラメーターのカラム名、データ型、長さ…が含まれます”，COBSQL 与 OpenESQL 通用；没有说参数标记得到什么名称。
- 再看 DESCRIBE：Enterprise Developer 2.3 Update 1 的 HRDBRHESQL0C（amc `manuals/ED23U1/html/`）、日文 Server Express 手册 `dbembe.htm` 的 D.11 DESCRIBE（amc `manuals/SE/books/`），以及 docs.rocketsoftware.com 上 Server Express 5.1 WrapPack 2（`rhesql0c`）、Visual COBOL 7.0 到 12.0、Enterprise Developer 7.0 到 10.0 的 DESCRIBE 页面（`"DESCRIBE BIND VARIABLES"` 共 39 个结果）：“Few drivers fully implement the ODBC calls necessary for DESCRIBE BIND VARIABLES”；没有说 SQLNAME。
- 本地：在 `reference/micro-focus/` 的全部 44 个产品文件夹（Server Express 2.0 到 Visual COBOL 和 Enterprise Developer 12.0）中，`BIND VARIABLES` 只出现在 DESCRIBE 页面（`HRDBRHESQL0C`、`dbembe.htm`、`rhesql0c.htm`、`elf1742952514882`、`spg1743377746441`、`iux1743705297890`）。
- 查询（Yahoo! JAPAN）：`OpenESQL "DESCRIBE BIND VARIABLES" SQLNAME`、`"DESCRIBE BIND VARIABLES FOR" SQLDA SQLNAME COBOL ODBC`、`site:docs.rocketsoftware.com "BIND VARIABLES" DESCRIBE OpenESQL`、`site:amc.rocketsoftware.co.jp "BIND VARIABLES" DESCRIBE`、`OpenESQL DESCRIBE BIND VARIABLES SQLNAME 入力パラメータ 名前`、`OpenESQL DESCRIBE BIND VARIABLES 输入参数 SQLNAME 名称`、`Micro Focus OpenESQL SQLDescribeParam SQLDA parameter name`、`Micro Focus SQLDA SQLNAME input parameter DESCRIBE INPUT ODBC`、`OpenESQL SQLDA SQLNAME パラメーター マーカー DESCRIBE`、`site:amc.rocketsoftware.co.jp FAQ OpenESQL DESCRIBE SQLDA`。docs.rocketsoftware.com：`"DESCRIBE BIND VARIABLES" SQLNAME`、`SQLNAME input parameter DESCRIBE`、`parameter marker SQLDA name OpenESQL`、`SQLDescribeParam`（只有 DETECTDATE=SERVER 以及 U2、Cypress、ACUCOBOL 的页面）。
- Wayback Machine：存档的文章 “Problem running DB2 program using SQL DESCRIBE under Net Express”（community.microfocus.com，2011，快照 2019-07-24）讲的是 DB2 的 SQLDA 大小，不是 OpenESQL。

**`USQ077`，对未打开的游标 FETCH**：

- Oracle 错误帮助 ORA-01001（`docs.oracle.com/en/error-help/db/ora-01001/`，26ai、21c、19c，2026-10-20 更新）：“cursor number is invalid or does not exist”；“When using precompilers, all cursors must be opened using the OOPEN call before being referenced in any of the following calls: SQL, DESCRIBE, NAME, DEFINE, BIND, EXEC, FETCH, or CLOSE”。OOPEN 是版本 7 OCI 的调用；这没有说 Pro\*COBOL 的 FETCH 语句得到什么。Oracle7 Server Messages 7.3（`docs.oracle.com/cd/A57673_01/DOC/server/doc/MSG73/ch2a.htm`）文字相同，另提到 AREASIZE。
- Oracle 错误帮助 ORA-01002（`…/error-help/db/ora-01002/`）：取完最后一行之后、FOR UPDATE 游标 COMMIT 之后、重新绑定之后、RESET_STATE 下跨请求边界；不包括未打开的游标。
- Pro\*C/C++ 8.0.4，A58233，“Advanced Pro\*C/C++ Applications”（`docs.oracle.com/cd/A58617_01/server.804/a58233/adv.htm`）：“You cannot FETCH from a CLOSEd cursor variable. You cannot FETCH from a non-ALLOCATEd cursor variable”，没有错误，与已引用的 Pro\*C 19 相同。
- Pro\*C/C++ 12.1 日文 カーソル（GUID-E53CD1B7-9E49-44E0-89DA-9A567E7CD7A8）：CLOSE 使活动集未定义；没有 FETCH 的错误。
- 查询（Yahoo! JAPAN）：`Pro*COBOL FETCH cursor not open error SQLCODE`、`"fetch from a closed cursor" Pro*C error ORA-01001`、`Pro*C FETCH closed cursor ORA-01002 OR ORA-01001 MODE=ORACLE`、`Pro*COBOL "MODE=ANSI" FETCH "not open" cursor SQLSTATE 24000`、`site:docs.oracle.com Pro*C "FETCH" "cursor that is not open"`、`Pro*COBOL クローズしたカーソル FETCH エラー ORA-01001`、`Pro*C 未打开 游标 FETCH 错误 ORA-01001`、`Pro*C fetch before open cursor sqlca.sqlcode -1001`、`Oracle precompiler "invalid cursor" FETCH unopened cursor SQLLIB`、`Pro*COBOL FETCH 未OPEN カーソル SQLCODE -1001 OR -1002`、`site:asktom.oracle.com Pro*C fetch closed cursor error`。
- 另外找到的：Pro\*COBOL 和 Pro\*C 的指南与 README（已有或文字相同）、21c 的 Precompilers 指南、关于 ORA-01001 和 ORA-01002 的论坛帖子（Stack Overflow、orafaq、dbasupport、Experts Exchange、Ask TOM；不作证据），以及日文和中文博客。

**T0539 的五个 OpenESQL 游标拒绝**：

- MARS（Visual COBOL Development Hub 9.0 `lqv1743705268322`、12.0；Enterprise Developer 12.0 `ffk1742952486837`）：“For SQL Server connections, a forward-only read-only non-hold cursor always uses a firehose cursor with no prefetching”。
- RO_CURSOR（Visual COBOL Development Hub 9.0 `twj1743705306845`、12.0 `oja1742952522447`）：“When using a SQL Server connection that supports MARS, MARS is automatically enabled and IC_FH is converted to FORWARD”。连接是否支持 MARS 仍不在输入的描述中，因此 `kind = "sqlserver"` 下只读游标的点不变。IC_FH_ISOLATION（`qhx1743705306622`、`nlm1742952522278`）只设定这些连接的隔离级别。
- SQL CLR ストアド プロシージャにおける読み取り専用のカーソルのパフォーマンスの最適化（GUID-5A821B08，Visual COBOL 8.0；Enterprise Developer 12.0 `oif1742952481849`）：SQL CLR 存储过程中不能使用 MARS，从 Enterprise Developer 2.1 Hot Fix 8 起其中不可滚动的只读游标为 FAST FORWARD。另一种环境。
- OpenESQL での埋め込み SQL カーソルの動作とパフォーマンス（GUID-B7721F1B，Visual COBOL 4.0）和 OpenESQL（GUID-D8BCDC19，Visual COBOL 7.0）：从 Visual COBOL 2.1 起，没有 FOR READ ONLY 或 FOR UPDATE 的游标为只读、不加锁；BEHAVIOR=OPTIMIZED 时 SET SCROLLOPTION 和 SET CONCURRENCY 编译失败；“デフォルトでは、カーソルは順方向で読み取り専用です”。
- OpenESQL 手册（BKDBDBESQL，Enterprise Developer 2.2 Update 2）和 Server Express 4.0 SP2 `dbesql.htm`：“Most data sources require specific combinations of SCROLLOPTION and CONCURRENCY”；ODBC 游标库需要 STATIC 和 OPTCCVAL；CURSORCASE：“NOCURSORCASE means that cursor names are not case sensitive”。没有说 ODBC 游标名的大小写，也没有说驱动程序改变组合时 OpenESQL 怎么做。
- SQLSTATE Values（Enterprise Developer 8.0 的 HRDBRHESQL16，以及 11.0 到 13.0 的同一页面）：01S02 “Option value changed” 属于 OpenESQL 语句可能返回的 SQLSTATE，类 01 是警告，SQLCODE 为 1。这已用于 OPEN 的警告（[openesql.md](../using/input/openesql.md)）；它没有说 SQLSetStmtAttr 改变属性时 OpenESQL 是否打开游标。
- Visual COBOL Development Hub 10.0 Patch Update 5 Readme（community.rocketsoftware.com 上的 PDF 附件）：OpenESQL 关于 VARCHAR、GLOBAL 和 AT … FETCH 的 SQLCODE 的修正；没有游标名、并发或 DESCRIBE。
- AMC よくあるご質問【エンタープライズ製品】（`amc.rocketsoftware.co.jp/mfproducts/enterprise/faq/`）：没有 OpenESQL 条目。
- 查询（Yahoo! JAPAN）：`OpenESQL LOCKCC cursor FORWARD concurrency ODBC driver changed`、`OpenESQL "UPD_CONCURRENCY" FORWARD cursor`、`OpenESQL NOCURSORCASE ODBC cursor name "WHERE CURRENT OF"`（无结果）、`OpenESQL cursor name case SQLSetCursorName COBOL cursor name`、`OpenESQL SCROLL OPTIMISTIC "driver supports" cursor option which`、`OpenESQL MARS RO_CURSOR IC_FH FORWARD SQL Server`、`OpenESQL cursor attribute 01S02 "option value changed" OPEN`、`site:docs.rocketsoftware.com OpenESQL cursor concurrency LOCKCC OPTCC`、`OpenESQL カーソル 同時実行 LOCKCC ODBC ドライバ`、`OpenESQL 游标 并发 LOCKCC ODBC 驱动`、`site:amc.rocketsoftware.co.jp OpenESQL カーソル FORWARD MARS`、`site:community.rocketsoftware.com OpenESQL cursor concurrency`（无结果）、`Micro Focus OpenESQL "IC_FH" cursor`、`OpenESQL SQLSTATE 01S02 cursor type changed Micro Focus`、`site:amc.rocketsoftware.co.jp FAQ OpenESQL カーソル`、`OpenESQL 位置指定 UPDATE カーソル名 大文字 小文字 CURSORCASE`、`Micro Focus OpenESQL 游标名 大小写 WHERE CURRENT OF`、`site:community.rocketsoftware.com OpenESQL DESCRIBE`、`site:community.rocketsoftware.com OpenESQL "WHERE CURRENT OF"`。docs.rocketsoftware.com：`cursor name ODBC CURSORCASE`、`SQLSetCursorName`、`WHERE CURRENT OF cursor name case`、`LOCKCC FORWARD`、`concurrency not supported driver cursor OpenESQL`、`"Option value changed" cursor`、`OPTIMISTIC cursor driver supports OpenESQL`、`IC_FH MARS`、`firehose cursor MARS read only`、`RO_CURSOR FORWARD MARS`、`RO_CURSOR`、`MARS directive default NOMARS`、`IC_FH independent firehose connection`。

其他地方（2026-12-25）：

- amc.rocketsoftware.co.jp `support/manuals.asp`：37 套手册（ED21 到 ED110、VC23U2 到 VC110、NE、NE40 到 NE51、SE、SE22、SE40、SE40SP2、SE50、SE51），都已在 `reference/micro-focus/`；`manuals/SE40SP2/dbembe.htm` 和 `dbescl.htm` 为 404。
- www.microfocus.com `documentation/reuze/60d/dbesql.htm`（REUZE Developer 6.0d，OpenESQL）：200；关于 SCROLLOPTION 和 CONCURRENCY 的文字与 Server Express 手册相同，没有 DESCRIBE BIND VARIABLES 或 ODBC 游标名。
- Wayback CDX：`community.microfocus.com/t5/Visual-COBOL-Knowledge-Base/*` 85 个 URL，其中一个关于 DESCRIBE（见上）；`community.microfocus.com/cobol/visualcobol/w/knowledge_base/*` 为 “Temporarily Offline”；`portal.microfocus.com/s/article/*` 25,462 个 URL，名称是编号，无法按词检索。

<a id="procobol-ansi14-close-on-commit-t0574"></a>

## Pro\*COBOL：未指定 CLOSE_ON_COMMIT 时 MODE=ANSI14 下的 COMMIT 和 ROLLBACK（T0574，2026-12-25）

没有页面说明 MODE=ANSI14 且未指定 CLOSE_ON_COMMIT 时 COMMIT 或 ROLLBACK 是否关闭所有显式游标。结论和引文在 [sql.md](sql.md#procobol-ansi14-close-on-commit-t0574)。新找到一份指南：Developer's Guide to the Oracle Precompilers，Release 26。它站在 Pro\*COBOL 指南第 3 章一边，没有提到 Table 14-1。

本地 `reference/oracle/`（PDF 用 `pdftotext` 转为文本，HTML 用 grep）：

- Pro\*COBOL 指南 8.0.3（HTML）、8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23 和 26（`CLOSE_ON_COMMIT`、`ANSI14`、"all explicit cursors"、"remain open across"）：8.0 起每一版都有两种说法（第 3 章与宏选项表相对）。
- 日文 26ai 指南（`database-concepts.html`、`precompiler-options.html`、`embedded-SQL.html`）：与英文相同。
- 发行说明 12.1、12.2、18、19、21 和 23（英文），12.1 到 20（日文），以及 8.0.5、10.1 和 11.1 的 README：没有关于 CLOSE_ON_COMMIT 或 ANSI14 的内容。
- Programmer's Guide to the Oracle Precompilers 1.8（1997）：ANSI|ANSI14 全部关闭，见 ch04、ch06 和 ch07。Table 6-4 只有 MODE=ANSI 一栏（"all explicit"）。副本中缺少其脚注 1。
- Pro\*COBOL 1.8 supplement：没有 ANSI14 下 COMMIT 的内容。
- Pro\*C 9.2 的选项（`pc_10opt.htm`）：Pro\*C 没有 ANSI14。

用 curl 获取（2026-12-25），保存在 `reference/oracle/precompilers-26-developers-guide/`：

- `docs.oracle.com/en/database/oracle/oracle-database/{26,23,21,19}/zzpre/running-Oracle-precompilers.html`：200。26 与 23 相同。26 有 6.7.6 CLOSE_ON_COMMIT、6.7.47 MODE 和 Table 6-4，没有宏选项表。
- `…/26/zzpre/defining-controlling-transactions.html`（7.4、7.5）和 `…/26/zzpre/using-embedded-SQL.html`（4.4.4）：200。
- `…/26/zzpre/performance-tuning.html`、`embedded-SQL-commands-and-directives.html`、`changes-this-release.html`、`new-features.html`：200，没有关于 ANSI14 或 CLOSE_ON_COMMIT 的内容。
- `docs.oracle.com/database/122/LNPCB/precompiler-options.htm`：200。Table 14-1 对 ANSI14 给出 CLOSE_ON_COMMIT=NO。WebSearch 的摘要曾说是 YES，那是误读。
- `www.amc.rocketsoftware.co.jp/manuals/VC60/VS2019/BKDBDBCURSS007.html`（COBSQL，关闭游标）：关于 MODE 指向 Oracle 的指南，没有说明 COMMIT 关闭什么。
- `forums.oracle.com/ords/apexds/post/pro-cobol-cursor-position-holding-2720`：WebFetch 得到 ECONNRESET，浏览器得到 403。论坛本来也不是证据。

WebSearch：`"MODE=ANSI14" "CLOSE_ON_COMMIT"`（Micro Focus OpenESQL、SQL Server、Teradata，没有 Oracle 的内容），`Pro*COBOL ANSI14 commit closes cursors CLOSE_ON_COMMIT default`（extended；已有的指南），`Pro*COBOL MODE=ANSI14 cursor remains open after COMMIT ORA-01002 fetch out of sequence`（已有的指南、它们的镜像、上面的论坛帖子）。

浏览器（Playwright MCP，无头 Chromium，2026-12-25）：

- Google：第一个查询 `"ANSI14" "CLOSE_ON_COMMIT"` 就出现 `/sorry/`（HTTP 429）。没有绕过。
- DuckDuckGo：`html.duckduckgo.com` 和 `duckduckgo.com` 都出现图片验证。没有通过。
- Bing：`"ANSI14" "CLOSE_ON_COMMIT"`、`"Pro*COBOL" "ANSI14" commit cursors closed` 和 `MODE=ANSI14 CLOSE_ON_COMMIT site:docs.oracle.com` 给出无关页面（词典、健康）。zh-CN 市场对 `Pro*COBOL ANSI14 COMMIT 游标 关闭 CLOSE_ON_COMMIT` 没有结果。
- Yahoo! JAPAN：可用。
  - `"ANSI14" "CLOSE_ON_COMMIT"`：已有的指南（日文 26 的选项和概念、comp.nus.edu.sg 上的 10.2、日文 9.2 PDF J06298-01），以及日文预编译器指南 12.1 和 18（`cd/E57425_01/121/ZZPRE`、`cd/E96517_01/zzpre`），由此找到英文 26。
  - `Pro*COBOL ANSI14 COMMIT カーソル クローズ`：已有的指南、Pro\*C/C++ 的「COMMIT文の使用」（只有 MODE=ANSI）、上面的 AMC COBSQL 页面，以及博客和问答网站，不是证据。
  - `ANSI14 游标 提交 Pro*COBOL`：已有的指南（日文 9.0.1 PDF）和无关页面。

排除：Google 和 DuckDuckGo 的验证没有绕过。论坛和博客帖子不是所有者发布的手册。Oracle Database Free 上的实测无法回答，因为这一行为在 SQLLIB 中。

<a id="iso-2022-jp-outside-cobsql-t0567"></a>

## ISO-2022-JP 的文件名和屏幕 ACCEPT（T0567，2026-12-25）

没有 Micro Focus 页面说明 ISO-2022-JP 的文件名如何交给 UNIX，也没有说明屏幕上的 ACCEPT 如何处理 ISO-2022-JP 的转义序列。因此两者都登记为点，在每一级都被拒绝：`UFI015`（名字中保留含字节 X'2F' 的汉字，例如 渥，ESC $ B 0/ ESC ( B）和 `USC047`（源码为 ISO-2022-JP 时 ACCEPT 字段）。

- Micro Focus 页面没有提到有状态的编码。Visual COBOL 11.0 的 SOURCE-ENCODING（GUID-8D8BB85B）和 RUNTIME-ENCODING（GUID-12D27CD2）只接受 ANSI、OEM、UTF8 和 UTF16。双字节扩展（HRLHLHEDBC01，Enterprise Developer 2.3 Update 1 和 2）只说 Shift JIS 和 EUC。
- 文件名映射（Enterprise Developer 3.0、10.0 和 11.0 的 BKFHFHNAMEU002）：元素、`dd_`、`$` 和分隔符，没有提到名字的编码，也没有提到字符中作为分隔符的字节。
- Adis（Visual COBOL 11.0）：BKCICIADISS008 说数据项在屏幕上占的位置数与其字节数相同，"唯一的例外"是 EUC 等 DBCS 编码中存储大小和显示大小不同的字符，但没有说明如何处理；BKCICIADISS043 只说有些功能不能用于汉字字段。没有关于转义序列或光标经过它们的内容。
- 在 `reference/micro-focus/` 的本地手册（131 套）中搜索 `ISO-2022`、`ISO2022`、`JIS7`、シフトコード 和 エスケープシーケンス：命中的只有 UTF-8 字面量的 Unicode 转义、ODBC 转义序列、MFUnit 的 ANSI 颜色转义、数据转换附录、OpenESQL 手册以及 EUC 的移位代码（HRLHLHEDBC01）。
- 网络搜索（2026-12-25，Playwright 浏览器，无头 Chromium）：没有页面能确定这两个点。
  - 搜索引擎：Google 返回 429 和 "sorry" 验证码页面，DuckDuckGo 返回选鸭子图片的验证（均未绕过）；Bing 对每个查询（包括 `setlang=en-US&cc=US`）都只返回无关页面（Wikipedia "Micro"、Microsoft、Facebook 群组）；Yahoo! JAPAN 正常返回，搜索由它完成。
  - 查询（Yahoo! JAPAN）：`"Micro Focus" COBOL "ISO-2022-JP"`, `Micro Focus COBOL JIS7 file name`, `Micro Focus COBOL "ISO-2022-JP" filename mapping`, `Micro Focus COBOL kanji file name 0x2F slash UNIX`（无结果）, `Micro Focus Adis ISO-2022-JP escape sequence cursor`, `Micro Focus COBOL screen section ACCEPT JIS escape sequence`, `Micro Focus COBOL "JIS" "escape sequence" terminal`, `Micro Focus COBOL Japanese file name UNIX ASSIGN kanji`, `Micro Focus COBOL 漢字 ファイル名 JISコード`, `Micro Focus COBOL ISO-2022-JP エスケープシーケンス`, `Micro Focus COBOL JISコード 画面 ACCEPT カーソル`, `Server Express 漢字 ファイル名 UNIX "0x2F"`, `COBOL ファイル名 漢字 2バイト目 0x2F スラッシュ`（无结果）, `Adis 漢字 カーソル 位置 Micro Focus`, `Adis ACCEPT 漢字 フィールド JIS`, `Micro Focus COBOL kterm "-km jis"`, `Micro Focus COBOL COBTERMOPTS jis`, `Micro Focus COBOL 漢字 ファイル名 UNIX ASSIGN`, `Micro Focus COBOL ASSIGN 日本語ファイル名`, `Server Express 日本語 ファイル名 open エラー 35`, `Micro Focus COBOL ISO-2022-JP 文件名`, `Micro Focus COBOL JIS 转义序列 屏幕 光标`（无结果）, `COBOL 日文 文件名 JIS 0x2F 斜杠 UNIX`（无结果）, `Micro Focus COBOL 日文 文件名 ASSIGN`, `Micro Focus COBOL 双字节 光标 ACCEPT 屏幕`, `Micro Focus Visual COBOL ISO-2022-JP サポート 文字コード`；加 `site:`：`docs.rocketsoftware.com ISO-2022-JP`, `docs.rocketsoftware.com JIS7`, `docs.rocketsoftware.com "escape sequence" kanji Adis`, `amc.rocketsoftware.co.jp ISO-2022-JP`, `amc.rocketsoftware.co.jp JISコード`, `amc.rocketsoftware.co.jp 漢字 ファイル名`, `amc.rocketsoftware.co.jp エスケープシーケンス 画面`, `amc.rocketsoftware.co.jp FAQ 漢字 ファイル名`, `amc.rocketsoftware.co.jp FAQ ACCEPT 漢字 カーソル`, `community.rocketsoftware.com ISO-2022-JP`（无结果）, `community.rocketsoftware.com Japanese file name COBOL`, `community.rocketsoftware.com kanji ACCEPT cursor`（无结果）, `community.microfocus.com kanji file name`（无结果）, `web.archive.org supportline.microfocus.com ISO-2022-JP`（无结果）.。同样的英文、日文、中文查询在 Bing 上只得到上述无关页面。
  - docs.rocketsoftware.com 搜索（在浏览器中调用其 `api/khub/clustered-search`）：`"ISO-2022-JP"` 和 `"iso-2022"` 28 条结果，全部属于 Rocket Data Virtualization、Uniface、Orbix、Artix 和 zEnterpriseWeb，没有 COBOL 产品；`JIS7` 1 条（Rocket Data Virtualization 的 JDBC 属性）；`"shift code" Adis cursor` 两条 TMON 消息；`"escape sequence" file name kanji` 只有 UniData、AccuTerm 和 Exceed。日文（ja-JP）：`JIS7` 得到 Shift-JIS 文字エンコード（GUID-5DA8A03E，Visual COBOL 8.0 for Eclipse，只讲 Shift JIS）和 SHIFT-JIS の有効化；`エスケープシーケンス 漢字 ACCEPT`、`ファイル名 漢字 区切り`、`JISコード`、`シフトコード カーソル` 和 `Adis 2バイト文字 カーソル` 得到编译器消息、.NET 代码页（GUID-07B287F8）、シフト キー（BKCICIADISS027）和 2 バイト文字集合のサポート（HRLHLHDBCS01）：都没有涉及 JIS 转义、文件名中的汉字字节或光标。
  - 打开的命中页面：Visual COBOL 7.0 for Linux and UNIX Readme（amc `support/fixpacks/mfvisualcobol-dised-70-install-readme.html`，以及 `-r7-`）：通过 kterm 用日文做 DISPLAY/ACCEPT，"デフォルトでは SJIS モードが使用されます"，COBTERMOPTS 示例只有 `-km euc` 和 `-km sjis`。Net Express UNIX Option User Guide（amc `manuals/NE/books/UNIX_Option_User_Guide.pdf`）：只讲 Shift JIS 和 EUC；发布时文件名和路径名从 Shift JIS 转换为 EUC。白皮书 059、074 和 086（amc `pdf/products/COBOL/whitepaper/visualcobol/`）：Unicode、UTF-8 和 Shift JIS 区域设置，没有 JIS。Visual COBOL 应用兼容性指南（`VC_compatibility_nxsx_vc8.0.pdf`）、Enterprise Developer 2.2 BKFHFHNAME、9.0 GUID-B9DF8B87、Server Express 5.0 `cyterm.htm`、IDXNAMETYPE（HRFLRHEXFH16）：没有 ISO-2022-JP、JIS 转义或名字中的汉字字节。
  - amc.rocketsoftware.co.jp `support/manuals.asp` 及其 `mf-toc.html` 手册集：37 套都已在 `reference/micro-focus/` 中，已被上面的本地搜索覆盖。
- Windows 不受影响：在那里文件系统得到的是名字中字符的 UTF-8（cobaltite-runtime 的 `os_name`），其超出 ASCII 的字节不是分隔符，也不含 ESC。

## Oracle 测试数据库：负载下 CONNECT 被拒，随后 ORA-01012（T0582，2026-12-25）

合并测试中 cli Oracle 套件间歇出现的 SQLCODE -1012，来自监听程序以 TNS-12516 拒绝的 CONNECT：实例的 PROCESSES 已全部用尽。`tools/oracle-db.sh` 现在把 PROCESSES 从 200 提到 400，`tools/oracle-test.sh` 在结束时列出本次运行中监听程序的拒绝。

在 EC2 构建机上实测（`tools/oracle-db.sh` 的容器，Oracle AI Database 26ai Free 23.26.4，只读）：

- `cobaltite-oracle-merge` 的 `listener.log`：122 次 TNS-12516 拒绝，伴有 `DEDICATED handler blocked by listener: load = 199`，时间为 UTC 12:25 至 12:32 和 13:43 至 13:50，正是批次 271b 和 272 失败的合并运行。任务槽位的容器有 13 次，在 UTC 10:35。
- `V$PARAMETER`：`processes` 200，`sessions` 322，`cpu_count` 2。刚启动后的 `V$RESOURCE_LIMIT`：没有测试会话时已用 91 个进程。
- CONNECT 被拒的程序在没有连接的情况下继续执行，下一条语句以 ORA-01012 失败，与 Pro\*COBOL 相同。合并测试时机器负载高，测试的进程存活更久，同时连接的更多。

依据：

- Oracle AI Database Reference 23，PROCESSES（GUID-B757AF80）：用户进程的最大数；实例运行中不可修改；须为后台进程留出余量。
- Oracle Net Services 管理员指南 26（日文），16.3.10 ORA-12516（GUID-9CDAFB4E），以及 ORA-12516 的错误帮助页：监听程序拒绝了连接；服务处理程序可能处于阻塞状态，不接受新连接。
- Security Guide 26，内置密码保护（GUID-F589A896）：失败的登录会被延迟，非管理用户在延迟期间持有排他锁；对策是 FAILED_LOGIN_ATTEMPTS 为 UNLIMITED 的概要文件。容器的 DEFAULT 概要文件 FAILED_LOGIN_ATTEMPTS 为 UNLIMITED（实测），因此 `host_length_with_the_database` 故意使用错误密码一事被排除。

检索（Playwright，无头 Chromium，2026-12-25）：

- Google：第一次查询即 HTTP 429（`/sorry/`）。DuckDuckGo：图片验证。Bing：无关页面（旅游）。
- Yahoo! JAPAN：`oracle "failed login" delay "SEC_MAX_FAILED_LOGIN_ATTEMPTS"` 找到上面的 Security Guide 页面；`TNS-12516 "handler blocked" PROCESSES 上限` 和 `ORA-12516 监听 processes 参数 连接被拒` 找到上面的 Net Services 页面以及博客和问答网站（它们也指向 PROCESSES，但本身不是证据）。
- 用 curl 获取：Security Guide 19 和 26 的 `configuring-password-protection.html`，Net Services Reference 23 的 `parameters-for-the-sqlnet.ora.html` 和 `oracle-net-listener-parameters-in-listener-ora.html`（未涉及处理程序阻塞），Database Reference 23 的 `PROCESSES.html`，`docs.oracle.com/en/error-help/db/ora-12516/`。

<a id="mf-dialect-rm-bs2000-t0592"></a>

## Micro Focus：DIALECT"RM" 与 DIALECT"BS2000"（T0592，2026-12-26）

两个方言的列表和它们改变的大部分行为都找到了，主要在本地手册中。尚未解决的只有 BS2000 附加组件。RM 的 IBMCOMP 子集按 RM/COBOL 的存储方式实现，CALL 标志通过调用约定 1024 实现，RM/COBOL 文件的格式见[下面的记录](#rm-cobol-file-formats)。结论见 [micro-focus.md](micro-focus.md#mf-dialect-rm-bs2000)。

本地（`reference/`，2026-12-26）：

- HRCDRHCDIR2P，Enterprise Developer 和 Visual COBOL 2.1 至 11.0 日文版中的 37 份：RM 和 ACU 从 2.3 Update 1 起才有链接；2.1 至 2.3 列出 ANS85、BS2000、BS2000-OFFLOAD、COBOL370、DOSVS、ENTCOBOL、ISO2002、MF、MVS、OS390、OSVS、VSC21 至 VSC24。
- 21 个版本中的 GUID-FFB75D4D（RM），以及全部版本中的 HRCDRHCDIRB1 和 B2（BS2000），逐项比较。
- HRLHLHDRMF01（RM 语法）和 HRLHLHDSNI01（BS2000 语法）及其子页；Server Express 4.0 SP1 和 SP2、Net Express 5.0 和 5.1 WP1、Mainframe Express 3.0 的 `lhdsni01`。
- Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2 和 5.0（日文）的 cyadir，REUZE Developer 6.0d 的 rhcdir2p、rhcdirb1、rhcdirb2。
- RM/COBOL 12 的 Language Reference 和 User's Guide（`reference/rm-cobol/`）：BINARY-ALLOCATION（User's Guide 第 315 页）、COMP 格式（附录 C，第 462 页）、SYNCHRONIZED（Language Reference 第 139 页）。
- 本地没有：调用约定各位的页面。日文镜像中只有 HHMXCHMIXL19，本地缺少，已取回。

镜像与网站，用 curl 取得（2026-12-26）：

- `docs-be.rocketsoftware.com/api/bundle/enterprisedevelopereclwin_ug_120/page/<page>`：主题 ID 来自本地 Enterprise Developer 12.0 的 `toc.json`。出现多次的指令页面不带后缀时回答 404（`{"error_code":404}`），需要 `_1` 或 `_2`。存档 27 页。
- `www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>.html`：存档 7 页。`manuals/ED23U1/Eclipse/GUID-DE0AF376…` 回答 404；`VC23U2`、`VC30` 和 `VC40` 回答 200 但内容为空。
- `www.microfocus.com/documentation/visual-cobol/{VC23,VC30,VC40}/EclWin/GUID-DE0AF376…`：301（已迁往 Rocket）。
- `bs2manuals.ts.fujitsu.com`：COBOL85 V2.3 页面列出 Reference Manual（1998-05）、User Guide（2014-07）和 V2.3A Release Notes（2012-06）；存档前两份（`download/manual/1135`、`1136`）。

浏览器（Playwright MCP，无头 Chromium，2026-12-26）：

- Google：第一个查询 `"DIALECT" "BS2000" site:docs.rocketsoftware.com` 就出现 `/sorry/`（HTTP 429）。未绕过。
- DuckDuckGo：`html.duckduckgo.com` 和 `lite.duckduckgo.com` 出现图片验证，未通过；`duckduckgo.com` 对 `"DIALECT" "BS2000" COBOL Micro Focus` 给出空结果页。
- Bing：`"DIALECT" "BS2000" site:docs.rocketsoftware.com`（cn 市场）无结果；`"DIALECT" "BS2000" Micro Focus COBOL`（`setmkt=en-US`）和 `DIALECT RM IBMCOMP "word-storage mode" RM/COBOL`（`cc=US`）给出无关页面（旅游页面和一家无关公司）。
- Yahoo! JAPAN：可用。
  - `DIALECT BS2000 COBOL 方言`：HRCDRHCDIR05（VC40、ED21）、SE50 的 cyadir、HRCDRHCDIR0W（VC60、ED22）、ED23U1 的索引；没有上述以外的页面。
  - `"COBOL85" BS2000 "Reference Manual"`：Fujitsu BS2000 文档中 COBOL85 V2.3 的页面（已存档），私人网站上的 Fujitsu 手册副本（未使用），COBOL2000 的数据表。
  - `"word-storage mode" IBMCOMP RM/COBOL`：docs.rocketsoftware.com 上 Visual COBOL 9.0 的 RM DIALECT setting 和“Compiling RM/COBOL Programs Without DIALECT"RM"”（与上文相同），REUZE 6.0d 的 rhcdir0w，COBOL-IT 的兼容性主题；没有列出这些标志的页面。
  - `"BS2000-OFFLOAD"`：ED 2.2 Update 2 的死代码分析限制（GUID-6B17F40E，把 BS2000 和 BS2000-OFFLOAD 列为 Siemens BS2000 COBOL），REUZE 6.0d 的 rhcdircd，Visual COBOL 6.0 的 readme（修正 #26440，TRUNC、BS2000-OFFLOAD 和 INFORETURN 的条目已更正）。
  - `Micro Focus COBOL 编译指令 DIALECT RM 方言`（中文）：SE50 的 cyadir、VC50 的 GUID-B364669E、REUZE 6.0d 的 mcdire（其中没有 RM 或 BS2000）、无关页面。
- WebSearch：`"DIALECT\"RM\"" IBMCOMP "subset of flags" word-storage mode RM/COBOL` 找到 Visual COBOL 3.0 至 8.0 的同样页面（GUID-FFB75D4D、GUID-DE0AF376、BKCGCGRMSCS002、HRCDRHCDIR3M、HRCDRHCDIR5R），没有列出这些标志的页面。

排除：Google 和 DuckDuckGo 的验证没有绕过。私人网站上的手册副本、论坛和博客文章不是所有者发布的手册。没有使用 Micro Focus 或 Fujitsu 的编译器。

<a id="mf-comp-unpacked-assign-printer-t0597"></a>

## Micro Focus：COMP"UNPACKED" 的字节与 ASSIGN-PRINTER""（T0597，2026-12-26）

`COMP"UNPACKED"` 的字节和 `ASSIGN-PRINTER` 的空值已由 Micro Focus 的页面确定，结论见 [micro-focus.md](micro-focus.md#mf-comp-unpacked-assign-printer)。以下是检索的范围。

- 本地手册（`reference/micro-focus/` 全部各套）：`unpacked` 和 アンパック；`ASSIGN-PRINTER` 及各目录中其语法图的写法；`COMPUTATIONAL-VERSION`（任何 Micro Focus 手册都没有）；文件处理手册中的 `assign to printer`（Server Express 4.0 SP2 的 `fhorgs.htm`：只讲打印机文件）。
- 有答案的页面：BKCGCGRMDF（Visual COBOL 11.0 日文，T0592 已存）、ldo1742952238637、zwz1742952253654 和 sjz1742952238557（Enterprise Developer 12.0，T0592 已存）、2.3 到 11.0 的 HRLHLHDRMF01、Server Express 4.0 SP2 的 `cgrmdf.htm`、COBOL for UNIX（HP MPE/iX 5.0）的 `compatibility-guide-32.htm` 和 `-102.htm`、各版本的 HRCDRHCDIR1E 和 cyadir、HRCDRHCDIR58。
- amc.rocketsoftware.co.jp，`manuals/<set>/BKCGCGRMDF.html`（curl，2026-12-26）：ED21/html 为 404；ED22、ED22U2、ED23、ED23U1（`html/`）、ED23U2、VC23U2、ED30、VC30、VC40（`Eclipse/`）为 200，句子相同；已存 ED22、ED23、ED23U1 和 ED30。`manuals/{ED23,ED23U1}/html/HRCDRHCDIR1Z.html`：两者的 COMP 都没有参数。
- RM/COBOL User's Guide 12（`reference/rm-cobol/`，pdftotext）：附录 C 第 461、462 页，第 10 章第 317、318 页（COMPUTATIONAL-TYPE；COMPUTATIONAL-VERSION 在第 318 页）。
- WebSearch（2026-12-26）：`"COMP\"UNPACKED\"" Micro Focus RM/COBOL directive` 和 `Visual COBOL RM/COBOL compatibility "unpacked" COMP data format sign byte DIALECT"RM"`：microfocus.com 和 docs.rocketsoftware.com 上的上述页面、`sx20books/cgrmdf.htm`、HP MPE/iX 重印本（`BB243390051.15068/37.htm`）、ACUCOBOL（另一产品）的 supportline 技巧；没有新内容。
- 浏览器（Playwright MCP，无头 Chromium，2026-12-26）：
  - Yahoo! JAPAN：`"COMP" "UNPACKED" "DIALECT" RM COBOL`（docs.rocketsoftware.com 上 Visual COBOL 9.0 的 RM DIALECT setting 和不带 DIALECT"RM" 的页面、RM/COBOL 8.0 Language Reference、GnuCOBOL 指南）；`COMP"UNPACKED" RM/COBOL 符号 バイト Visual COBOL`（同一页面和无关结果）；`RM/COBOL COMP 非压缩 十进制 符号字节 Micro Focus`（无结果）；`"ASSIGN-PRINTER" 指令 COBOL`（VC 9.0 的 HRCDRHCDIR1E、VC 6.0 和 ED 2.2 的 HRCDRHCDIR0W、SE 5.0 的 cyadir、Reuze 6.0d 的 rhcdir0w、docs.rocketsoftware.com 的 ASSIGN-PRINTER 页面：都已在 `reference/` 中）。
  - Bing（`setlang=en`）：`"COMP\"UNPACKED\"" OR "COMP UNPACKED" RM/COBOL site:docs.rocketsoftware.com` 无结果；`Micro Focus RM/COBOL COMP unpacked decimal sign byte 0C 0D DIALECT RM` 为无关页面（Wikipedia "Micro"、Microsoft）。
  - DuckDuckGo（`html.duckduckgo.com`，`"ASSIGN-PRINTER" "DIALECT" RM empty filename`）：图片验证，未通过。
  - Google（`"COMP\"UNPACKED\"" RM/COBOL`）：`/sorry/`（HTTP 429），未绕过。
- 各处都没有找到：Micro Focus 对 `COMP"UNPACKED"` 数据项中 0Ch、0Dh 以外的符号字节或大于 09h 的数字字节怎样处理；`ASSIGN-PRINTER()` 从 SELECT 取得的名称的大小写。（`dd_` 映射适用于它，是后来查到的：[T0604](#mf-assign-printer-empty-t0604)。）
- 此类数据项的 `DISPLAY` 和 `NUMERIC`（T0603，2026-12-26）：
  - 本地手册：Visual COBOL 和 Enterprise Developer（HRLHLHPDF80D）、Net Express 3.0、3.1 和 5.0、Server Express 1.0、2.0、4.0 SP2 和 5.0、Object COBOL 4.1 和 4.1.20 的 DISPLAY 语句：规则都相同，只写 "separate sign"，不写位置（列表见 `crates/cobaltite-rules/rules/MF-run.toml`）；类条件（HRLHLHPDF60H）；RM/COBOL 12 Language Reference 第 219、301、306 页和 User's Guide 第 318、462 页。
  - Yahoo! JAPAN，`Micro Focus COBOL DISPLAY statement COMP signed "separate sign" leading trailing`：supportline 上的 RM/COBOL 8.0 Language Reference（无响应，改为阅读本地的 RM/COBOL 手册）、Reuze 6.0d 的存储页面 `lhclan`（已打开：只讲存储）、Visual COBOL 11.0 的发行说明（阅读的是 `reference/micro-focus/visual-cobol-11.0-en/` 中的三个 PDF：没有提到 `UNPACKED`，也没有提到有符号 `COMP` 数据项的 `DISPLAY`；最接近的是 `DISPSIGN` 的新参数，"leading or trailing separate sign, depending on the data definition"，见 Visual COBOL 第 9 页和 Enterprise Developer 第 10 页，但它只用于大型机方言，见后者第 25 页和 HRCDRHCDIRA0）、IBM 和第三方页面。`Visual COBOL DISPLAY 文 COMP 符号付き 分離記号 表示 符号 位置`：Visual COBOL 9.0 的 HRLHLHPDF80D（已在 `reference/` 中）和其他厂商的页面。其他厂商和第三方的结果没有打开，因为它们不是 Micro Focus 的证据。
  - Bing：英文（`Micro Focus COBOL DISPLAY signed COMP item separate sign leading or trailing`）的结果条目没有文字；中文（`Micro Focus COBOL DISPLAY COMP 有符号 显示 符号 位置`）只有无关页面（Wikipedia "Micro"、Microsoft）。
  - DuckDuckGo：图片验证，未通过。Google：`/sorry/`（HTTP 429），未绕过。
  - 没有找到：分离的符号放在哪里，正号显示成什么（UDT049）。

<a id="mf-assign-printer-empty-t0604"></a>

## Micro Focus：带 ASSIGN-PRINTER() 时的文件名（T0604，2026-12-26）

文件名映射适用于 `ASSIGN-PRINTER()` 从 SELECT 取得的名称。没有页面说明其字母的大小写、带 `ASSIGN"EXTERNAL"` 时名称中连字符的作用，以及不寻常的 `PRINT-EXT` 得到什么；它们是点 `UFI016` 到 `UFI018`。结论见 [micro-focus.md](micro-focus.md#mf-comp-unpacked-assign-printer)。

- 本地手册（`reference/micro-focus/` 全部各套），查找 `ASSIGN-PRINTER`、`PRINT-EXT` 和 `TO PRINTER`：
  - Enterprise Developer 2.1 到 11.0 的 HRCDRHCDIR1E 和 HRCDRHCDIR58、12.0 的 sej1742953123279、Object COBOL 4.1 和 Server Express 1.0 到 5.1 的 cyadir，以及 1994 年的 COBOL System Reference（`cobol-for-unix-hp-mpeix-5.0/system-reference-2-32.htm` 和 `-40.htm`）：各处句子相同；都没有说明大小写，也没有扩展名的例子。
  - Visual COBOL 8.0 和 Enterprise Developer 11.0 的 BKCGCGRMCIS002F004：用于这种文件的 `dd_` 变量。
  - COBOL 3.2 的变更说明（`cobol-3.2-sun/changes.1.html`）：`ASSIGN TO PRINTER` 的 `dd_` 映射。
  - Object COBOL 4.1 和 Server Express 2.0 的 prdevc、Server Express 2.0 和 Net Express 3.1 的 fhorgs、Visual COBOL 8.0 的 BKFHFHORGSS006 和 HHFLCHFILE0F：文件的种类。
  - HRLHLHPDF209（ASSIGN 子句）：最后一个连字符之后的部分，只针对子句中的名称。
  - UNIX 上的默认（T0638），在所有手册集中查找 `LPT1` 和 `COBPRINTER`：
    - 文件 `LPT1`：`cobol-3.2.20-dgux/cbl_main.html`，1994 年的 System Reference（`system-reference-1-51.htm`、`-2-32.htm`），Object COBOL 4.1 的 cyadir、fhname 和 prdevc，Server Express 2.0 和 4.0 SP2 的 prdevc，Server Express 4.0 SP2 的 cgrmci，Visual COBOL 8.0 和 Enterprise Developer 11.0 的 BKCGCGRMCIS002F004。其他版本（包括 12.0）的手册集在这里没有这样的页面，也没有相反的说法：对它们，`LPT1` 是推断的。
    - `LPT1` 作为 "First parallel printer"：Server Express 1.0 到 5.1 的 fhname、Enterprise Developer 2.1 到 2.3 Update 1 的 `BKFHFHNAME` 和 11.0 的 BKFHFHNAMES011 中的设备名。它们没有写明平台；prdevc 和 BKCGCGRMCIS002F004 针对 UNIX，在 UNIX 上以它们为准。
    - `COBPRINTER`：只是 `DISPLAY UPON PRINTER` 的进程（Object COBOL 4.1 和 Server Express 2.0 的 prdevc，Server Express 4.0 SP2 的 cyaenv，Visual COBOL 2.3 Update 2 的 GUID-F0C24B4E，`system-reference-2-80.htm`）。
- 浏览器（Playwright MCP，2026-12-26）：
  - Yahoo! JAPAN：`"ASSIGN-PRINTER" COBOL 指令 プリンタ ファイル名 大文字`、`"PRINT-EXT" "ASSIGN-PRINTER" COBOL extension file name` 和 `"PRINT-EXT" COBOL 指令 拡張子 ピリオド プリンタ`：Visual COBOL 9.0 的 HRCDRHCDIR1E、Server Express 5.0 的 cyadir、Reuze 6.0d 的 rhcdir0w、2.3 Update 1 的索引页，以及 docs.rocketsoftware.com 上 Enterprise Developer 9.0 的两个页面。`"ASSIGN-PRINTER" COBOL 指令 打印 文件名 大小写 扩展名`（中文）：只有一本无关的 Redbook。
  - 在 docs.rocketsoftware.com 打开：Enterprise Developer 9.0 的 ASSIGN-PRINTER（vfh1743705993427）和 Run-time Behavior - General（ydg1743705977215）：与本地页面的句子相同，没有更多内容。
  - Bing：`"ASSIGN-PRINTER" "PRINT-EXT" COBOL directive` 和 `"ASSIGN-PRINTER" COBOL 编译指令 打印机 文件名 大小写`（前者的结果条目没有文字）、`Micro Focus COBOL PRINT-EXT directive extension ASSIGN-PRINTER file name`：只有无关页面。
  - Google：`/sorry/`（HTTP 429），未绕过。DuckDuckGo：图片验证，未通过。

<a id="mf-pipes-t0640"></a>

## Micro Focus：名称启动进程的文件，以及 PRINTER-1（T0640，2026-12-26）

页面说明了管道如何命名和打开，以及向已结束的进程写入时的状态 9/042。没有页面说明以其他方式 `OPEN` 的状态（`UFI019`）、命令失败时 `CLOSE` 的结果（`UFI020`）、标记 `X"1A"` 在 UNIX 上的作用（`UFI021`）、双向管道上的 `REWRITE`（`UFI022`），以及 `ASSIGN-PRINTER()` 是否给 `PRINTER-1` 的文件命名（`UFI023`）。

- 本地手册（`reference/micro-focus/` 全部各套），查找 `Setting Up Pipes`、`パイプ`、`broken pipe`、`popen` 和 `PRINTER-1`：
  - Visual COBOL 2.3 Update 2 的 BKFHFHNAMES012：名称可以启动另一个进程，用于 LINE SEQUENTIAL 和 RECORD SEQUENTIAL 文件。
  - Net Express 3.0、3.1、4.0、5.0 和 Server Express 1.0、2.0、2.2、4.0 SP2、5.0、5.1 的 fhname，以及 Enterprise Developer 2.1 到 2.3 Update 1 的 BKFHFHNAME：三种管道。双向的例子在 Server Express 1.0 和 2.0 中是不带标记的 `"| sort"`，在 2.2 中是 `"| cat"`，之后的是带 `x"1a"` 的 sort。
  - Net Express 3.0、Server Express 1.0 和 2.0 的 fhname 3.4.1.3 与 sort 的行为矛盾：一次 `WRITE` 之后，程序 "then reads one record from the standard output of the sort process"，既没有标记也没有 `CLOSE`，而 sort 在输入结束之前什么都不写。没有页面说明 `READ` 会结束输入；2.2 的 `| cat` 按哪种读法都能工作。所以 `READ` 会等待，并给出警告。
  - Object COBOL 4.1 的 fhname 2.3.6 和 2.3.6.1，以及 COBOL 3.2（System Reference 第 1 卷 p. 51，B2433-90044）：只能由变量设置；不能用于多个路径、变长记录、多个记录或 RECORDING MODE；用于只有一个元素且不带 `$` 的名称；`OPEN EXTEND` 就是 `OPEN OUTPUT`；popen()。对以 I-O 打开的文件写入会出错，除非由 `|` 映射，但没有说明是哪个错误。
  - 运行时错误 042，"Attempt to write on broken pipe"：Object COBOL 4.1、Server Express 1.0 和 2.0 的 fhscod，Server Express 2.0 和 4.0 SP2 的错误消息。
  - Visual COBOL 8.0 和 Enterprise Developer 11.0 的 BKCGCGRMCIS002F004、Server Express 4.0 SP2 的 cgrmci：`dd_LPT1=">lp"`。
  - `PRINTER-1`：Object COBOL 4.1（16.2.1）以及 Server Express 2.0 和 4.0 SP2（15.2.3）的 prdevc，即文件 `LPT2`；HRLHLHPDF209，第二台打印机，此外没有更多。HRCDRHCDIR1E、sej1742953123279 和 cyadir 只说到 `ASSIGN TO PRINTER`。
- 从 amc.rocketsoftware.co.jp 取得并保存在 `reference/` 中：Visual COBOL 2.3 Update 2 和 Enterprise Developer 11.0 的 BKFHFHNAMES013（`>`）、BKFHFHNAMES014（`<`）、BKFHFHNAMES015（`|`）和 HRERRHRERR18（042：捕获写入的错误状态，然后重新打开文件）；Visual COBOL 2.3 Update 2 的 HHFLCHNAME07、HHFLCHNAME08 和 HHFLCHNAME09（例子）。
- 浏览器（Playwright MCP，2026-12-26）：
  - Yahoo! JAPAN：`Micro Focus COBOL パイプの設定 ファイル名 CLOSE ファイル状態 終了コード`、`"setting up pipes" filename mapping pipe CLOSE`、`"PRINTER-1" LPT2 dd_ UNIX pipe lp` 和一个中文查询：amc 的索引页、COBOL Server 2.3 的 readme、一家经销商的问答、IBM 和 opensource COBOL 的页面、CSDN；都没有提到管道。
  - Bing：两个英文查询和一个中文查询，只有无关页面。
  - Google：`/sorry/`（HTTP 429），未绕过。DuckDuckGo：图片验证，未通过。
  - docs.rocketsoftware.com：Enterprise Developer 8.0 的 BKFHFHNAMES015 为 404。

<a id="mf-assign-qualified-external"></a>

## Micro Focus：带 ASSIGN"EXTERNAL" 时 ASSIGN 中的限定名称

没有页面说明带 `ASSIGN"EXTERNAL"` 时 `ASSIGN TO PRINTER N OF G` 指哪个文件：这是点 `UFI026`。

- 本地手册（`reference/micro-focus/`，所有版本），查找 `external-file-reference`、`外部ファイル参照` 以及带 `OF` 或 `IN` 的 `ASSIGN`：
  - Enterprise Developer 10.0 和 11.0（日文）的 HRCDRHCDIR1D：带 `EXTERNAL` 时，子句中是外部文件引用。
  - Enterprise Developer 11.0（日文）的 BKFHFHNAMES006：外部文件引用是一个 COBOL 单词，只有最后一个连字符之后的部分有效。
  - Enterprise Developer 2.1 到 11.0 的 HRLHLHPDF209，以及 COBOL for UNIX 5.0 的语言参考（`language-reference-29.htm`）："All data-names can be qualified"，没有提到外部文件引用。
  - 没有带 `OF` 或 `IN` 的 `ASSIGN` 子句的例子。
- 浏览器（Playwright MCP，2026-12-26）：
  - Yahoo! JAPAN，用英文、日文和中文，并加 `site:docs.rocketsoftware.com`：Reuze 6.0d 的 lhpdf209，Visual COBOL 4.0 的 BKFHFHNAMES006，Server Express 的 fhname、cyadir 和 emsynt，9.0 的 ASSIGN 页面；结果中只有已知的句子。
  - Bing：只有无关页面。Google：`/sorry/`（HTTP 429），没有绕过。DuckDuckGo：图片验证，没有通过。

<a id="mf-assign-console-with-name"></a>

## Micro Focus：文件名之前的 KEYBOARD 或 DISPLAY

对于带名称的 `ASSIGN TO KEYBOARD` 或 `DISPLAY`，Object COBOL 4.1 和 Server Express 2.0 到 5.1 的页面对文件的组织说法不一致：这是点 `UFI029`。在其他版本中该词被忽略。

- 行顺序文件，只有没有给出名称时才是 `:CI:` 或 `:CO:`：prdevc，Object COBOL 4.1 的 16.2.1，Server Express 2.0、2.2、4.0 SP1、4.0 SP2、5.0 和 5.1 的 15.2.3。2.2 和 4.0 SP1 的页面字节相同。没有一页说明后面的名称是否改变组织。
- 后面有名称时 "that keyword is ignored"，没有提到组织：
  - Object COBOL 4.1、Server Express 1.0 到 2.2 SP1、Net Express 3.0 到 4.0 的 lrpdf2；Server Express 4.0 SP1 到 5.1、Net Express 5.0 和 5.1 的 lhpdf209。
  - REUZE Developer 6.0d 的 lhpdf209，用于级别 13 和 14。
  - 1994 年 COBOL for UNIX 的 `language-reference-29.htm`，用于 3.2；Enterprise Developer 2.1 到 11.0 的 HRLHLHPDF209，以及 12.0 的页面。
- 搜索而没有结果：在 COBOL 3.2、COBOL for UNIX、Net Express、Enterprise Developer 和 Visual COBOL 的手册集中，查找 prdevc 或其他说明这两个词的组织的页面；所有手册集的 fhorgs、BKFHFHORGS 和 HHFLCHFILE。
- 镜像 `https://www.amc.rocketsoftware.co.jp/manuals/`：`SE51`、`SE50`、`SE40`、`SE40SP2` 和 `SE22/books` 有 `prdevc.htm`；`NE`、`NE31`、`NE40`、`NE50` 和 `NE51` 返回 404。
- 浏览器（Playwright MCP，2026-12-26）：
  - Bing，用 prdevc 的句子：只有该镜像上 Server Express 4.0 SP2 的页面。
  - Yahoo! JAPAN，用英文、日文和中文，并加 `site:docs.rocketsoftware.com`：只有 GnuCOBOL 的页面，以及 Micro Focus 关于文件名和文件组织的页面，其中没有说明这一点。

<a id="mf-dialect-rm-storage-t0596"></a>

## RM/COBOL 和 DIALECT"RM"：SYNCHRONIZED 的 FILLER 字节（T0596，2026-12-26）

没有页面说明以下四种情况下 FILLER 字节放在哪里：奇数个字节之后的组的第一个数据项、不在偶数字节结束的组之后的数据项、长度为奇数的各次出现、位于奇数地址的重定义。它们是未规定点 UDT050。该子句的其余部分和二进制数据项的大小由下列页面确定。

- 给出答案的本地手册：
  - RM/COBOL 12 的 Language Reference：第 134 页（重定义从 data-name-2 开始），第 139–140 页（偶数字节、FILLER 字节、每次出现都对齐、只用于基本项或 `INDEX`），第 143 页（2、4、8、16 字节），第 145 页（`INDEX`）。User's Guide 12：第 315 页。
  - Micro Focus：GUID-FFB75D4D、byc1742952256386、sjz1742952238557、GUID-DE0AF376、HRLHLHDRMF01U909（`BINARY (n)` 的 n 为 1 到 16）、HRLHLHPDF40Q 和 HRLHLHCLANU935（`IBMCOMP` 下的下一个字）。
- 第 139 页也确定了对带 `RIGHT` 的数据项的重定义：未使用的字符位置包含在 "the character positions redefined when this data item is the object of a REDEFINES clause" 中，所以重定义从 FILLER 字节开始。
- 没有说明这四种布局的本地手册：RM/COBOL 7.5、8.0、9 的手册，以及 12 的手册和 12.07 到 12.14 的补充（查找 `SYNCHRONIZED`、implied FILLER、even byte）。
- 浏览器（Playwright，无头 Chromium，2026-12-26）：
  - Yahoo! JAPAN，`"RM/COBOL" SYNCHRONIZED句 偶数 バイト境界 FILLER 集団項目`：Enterprise Developer 2.2 Update 2 的 BKRFRFDATAS046（已打开）。它是 ACUCOBOL-GT 的该子句，其 RM/COBOL 兼容模式只影响二进制数据项，而 RM/COBOL 对任何用法都填充，所以不能作为 RM/COBOL 的证据。其他结果是环境部的页面、无法提取日文文字的错误消息列表和帮助索引。
  - Yahoo! JAPAN 英文查询：IBM、GnuCOBOL 指南和无关页面。
  - Bing 英文和中文（`"RM/COBOL" SYNCHRONIZED 子句 偶数字节 边界 FILLER 组项`）：只有无关页面。
  - DuckDuckGo：图片验证，未通过。Google：`/sorry/`（HTTP 429），未绕过。

单独使用 `IBMCOMP` 时，没有页面说明 16 字节的 `SYNCHRONIZED` 数据项（`BINARY (9)` 到 `BINARY (16)`）的边界（UDT051）：

- 本地手册：HRLHLHCLANU935（存储最多 16 字节，固有边界为 2、4、8），HRLHLHCLANU936（与数据项存储对应的边界，例子为 4），HRLHLHCLANU937（记录在 8 字节边界上），HRLHLHPDF40N、HRCDRHCDIR3M、HRCDRHCDIR83（`MFSYNC`：2、4、8），HRCDRHCDIR14（`ALIGN"16 OPT"`，只用于 01 级和 77 级）；在 `reference/micro-focus/` 的所有手册中查找 "16-byte boundary" 及其日文写法：没有其他结果。
- Yahoo! JAPAN，`Micro Focus COBOL IBMCOMP SYNCHRONIZED BINARY 16 バイト 境界 語記憶モード`：SE 5.0 的 cyadir、VC 5.0 的 HRCDRHCDIR0W、SE 4.0 的 lrclan 和 ED 2.3 Update 1 的帮助索引（这些手册都在 `reference/` 中），以及 Oracle 的 COBOL 转换器。英文查询（`"IBMCOMP" SYNCHRONIZED "16-byte" boundary Micro Focus COBOL word-storage`）：只有一份 GnuCOBOL 文档。
- Bing：英文查询无结果；`Micro Focus COBOL IBMCOMP SYNCHRONIZED 16 字节 边界 字存储模式` 只有无关页面（Microsoft、Wikipedia）。DuckDuckGo：图片验证，未通过。Google：`/sorry/`（HTTP 429），未绕过。

<a id="mf-dialect-mf-leaves-t0629"></a>

## Micro Focus：DIALECT"MF" 不改动的指令（T0629、T0636，2026-12-26）

结论见 [micro-focus.md](micro-focus.md#mf-dialect-mf-leaves)。以下是检索过的地方。

- 本地：`enterprise-developer-*-ja` 和 `visual-cobol-*-ja` 的 HRCDRHCDIR2P、HRCDRHCDIRB7 和 HRCDRHCDIR0X；`other-books/t0420`（rhcdir2p、rhcdirb7）；`reuze-developer-6.0d/t0424`；Server Express 1.0 到 2.2 SP1 的 cyadir。
- 本地，针对 PREPROCESS 和 MF-OO：Enterprise Developer 2.1 到 11.0 和 Visual COBOL 2.3 Update 2 到 11.0 的 HRCDRHCDIR56（都没有提到 DIALECT）；Object COBOL 4.1、4.1.40 和 4.2 的 cyadir（MF-OO），Server Express 1.0 到 5.1 的 cyadir（有 PREPROCESS，没有 MF-OO）；只提及 MF-OO 的 HRLHLHOOXT01 和 HRCDRHCDIR4E。
- "the MF dialect sets the directives to their default values"（HRCDRHCDIR2P）这句话从 2.3 Update 1 起才有，2.1 到 2.3 没有，Server Express 4.0 到 5.1 的 rhcdir2p 也没有。
- `https://www.amc.rocketsoftware.co.jp/manuals/<edition>/<page>.html`：
  - GUID-FBE3DF53（COPYSEARCH）：ED21、ED22、ED22U1、ED22U2、ED23、ED23U1（`html`），ED23U2、VC23U2、ED30 到 ED110（`Eclipse`）为 200。到 4.0 为止只描述 "MF"；"RM" 和 "RM-EXPANDED" 以及对 DIALECT"RM" 的依赖从 5.0 起才有。
  - GUID-5E14B067（PANVALET-INCLUDES-IN-COMMENTS）：2.1 到 6.0 为 404，7.0 到 11.0 为 200。
  - GUID-EDF17D22（INC-FORMAT）：2.1 到 8.0 为 404，9.0 到 11.0 为 200。
  - 文件夹 `ED21/html`、`ED23/html`、`ED23U2/Eclipse` 和 `VC23U2/Eclipse` 中的 `mf-toc.html`：404。
  - rhcdircc（TRUNCINC）：SE40SP2 为 404，SE50 和 SE51 为 200。
- docs-be.rocketsoftware.com，`api/bundle/<bundle>/page/<page>`：`visualcobolvs_ug_120`、`enterprisedeveloper_dg4_70_html` 和 `visualcobol_dg2_70_html`。
- 没有检索：搜索引擎和知识库，因为各手册一致。

<a id="mf-one-path-t0641"></a>

## Micro Focus：一个运行单元的两个文件打开同一路径（T0641，2026-12-26）

从 Net Express 3.0 和 Server Express 1.0 起，手册已经说清楚：除非两个文件都以 `INPUT` 打开，否则第二个 `OPEN` 失败，状态为 9/065。对 COBOL 3.2、Object COBOL 4.1 和级别 10 及以前，手册只说不检查这样的 `OPEN`，没有说记录会怎样（`UFI024`）。

- 规则：
  - 共享模式，Visual COBOL 2.3 Update 2、Enterprise Developer 2.1、10.0 和 11.0 的 HRLHLHCPRO01U019（Net Express 3.0 到 5.1、Server Express 1.0 到 5.1 的 lrcpro）：`OPEN` 的共享模式和打开模式必须被该文件的所有其他文件连接符允许，同一运行单元内也一样；冲突与另一个连接符在哪里无关。
  - Visual COBOL 2.3 Update 2 的 BKFHFHSHAFS002：没有 `SHARING` 和 `LOCK MODE` 时，`OUTPUT`、`I-O` 和 `EXTEND` 不与任何其他连接符共享；`OPENINPUTSHARED` 为 OFF（默认）时，`INPUT` 只与读取者共享。
  - HRLHLHPDFA07，`OPEN` 一个已被其他连接符打开的文件时的表（Net Express 3.0 和 Server Express 1.0 起的 lrpdfa）。`OUTPUT` 以及相对文件和索引文件的 `EXTEND` 总是独占。
- 状态 9/065：Visual COBOL 2.3 Update 2 的 BKFHFHSHAFS012，用于 `OPEN` 被锁定的文件。
- 运行时系统是否检查运行单元内部：
  - `intra_process_record_locking`（Visual COBOL 2.3 Update 2 的 HRRTRHRTCF0S，Server Express 4.0 SP2 的 cyconf），默认 TRUE：在进程内共享和锁定文件，例如多个程序打开同一文件时。
  - `strict_file_locking`（GUID-0DC41FD2），见于 Visual COBOL 2.3 Update 2 及以后，默认 TRUE：强制执行适用的共享选项；意外的 `OPEN` 失败可能由它引起。以前版本的列表中没有它。
  - Server Express 4.0 SP2 的 mgrunt：`intra_process_record_locking` 为 TRUE 时忽略 `same_proc_excl_detection`。其中说同一运行单元第二次 `OPEN` 不报错的句子，讲的是这个旧参数。
  - Micro Focus 旧知识库 KB 14631（<https://community.rocketsoftware.com/rocket-net-express-server-express-30/file-status-9-065-opening-output-file-23002>）：一个程序用两个名称以 `INPUT` 和 `OUTPUT` 打开同一文件；Server Express 5.1 给出 9/065，这是正确的，而 Object COBOL Developer Suite 没有考虑这两次打开。
- COBOL 3.2 和 Object COBOL 4.1：
  - `same_proc_excl_detection` 默认 FALSE，不检查这样的 `OPEN`（3.2 的发行说明 "Detection of multiple OPENs"；System Reference Vol 2 p. 19）。
  - Object COBOL 4.1 的 fhexfh "Opening a File More Than Once"：多个文件可以同时打开同一物理文件；fhmusr 6.7.3：一个 `CLOSE` 可能丢失另一个的锁。
  - 没有页面说明一个文件能否看到另一个写入的内容，或文件最后保存什么。级别 10 之前的手册也没有更多说明。
- `AUTOLOCK`（HRCDRHCDIR1F）和 `FILESHARE`（HRCDRHCDIR36）：`INPUT`、`I-O` 和 `EXTEND` 的默认锁定由独占变为自动，所以表中允许的更多。
- 指令 `MS` 的 `LOCKING`（HRLHLHDMSO01U913、HRLHLHDMSO01U914）：顺序文件为 `EXCLUSIVE`；相对文件和索引文件默认为 `AUTOMATIC`，即锁定当前记录，或为 `MANUAL`，可有多个锁。`NO LOCKING` 等于 `EXCLUSIVE`。
- 各程序的 `AUTOLOCK`、`FILESHARE`、`MS` 或 `LOCKING` 不同的 `EXTERNAL` 文件：上述页面和 `EXTERNAL` 子句（HRLHLHPDF409）都没有说明以哪个程序为准。只在结果取决于此的 `OPEN` 处拒绝。
- 网络，2026-12-26：用英文、日文和中文搜索 `same_proc_excl_detection`，以及同一运行单元两次打开文件与 9/065。
  - Yahoo! JAPAN：amc.rocketsoftware.co.jp 上 Server Express 的索引（即上述 mgrunt）和 KB 14631。
  - Bing：结果中没有与 COBOL 有关的内容。
  - Google 返回 CAPTCHA（429），DuckDuckGo 返回没有结果的页面。两者都没有绕过。
- 没有页面说明什么算同一路径。这里指磁盘上的同一文件；设备不算。

<a id="mf-two-runs"></a>

## Micro Focus：两个运行使用同一个相对文件或索引文件（2026-12-26）

手册对每个版本都已说清楚：没有 `SHARING`、`LOCK MODE` 和记录锁指令时，以 `OUTPUT`、`I-O` 或 `EXTEND` 打开的文件是独占的，另一个运行单元的 `OPEN` 状态为 9/065。没有遗留的点，因此没有登记。

- Net Express 3.0、Server Express 1.0 及以后：[同一路径上的两个文件](#mf-one-path-t0641) 的页面。共享模式（HRLHLHCPRO01U019）提到同一运行单元或另一运行单元的文件连接符。
- Object COBOL 4.1，`fhmusr.htm`：
  - 6.2.1，Default locking：以 `I-O`、`OUTPUT` 或 `EXTEND` 打开的文件取得独占锁；以 `INPUT` 打开的文件，其他用户可以用 `INPUT` 打开。
  - 6.2.2，Locking Files：另一用户正在访问文件时，不能以独占方式打开它，状态为 9/065。
- COBOL 3.2：
  - 发行说明的 `main.1.html`：没有 `LOCK MODE IS` 时，以 `INPUT` 打开的文件可共享，以 `OUTPUT`、`I-O` 或 `EXTEND` 打开的文件是独占的。
  - `changes.1.html`，"Detection of multiple OPENs"：在 `same_proc_excl_detection` 之前，只检查来自不同运行单元的请求。可见这些请求一直受检查。
  - 状态 "file locked"，9/065：User Guide p. 36。
- `UFI024` 是关于一个运行单元的两个文件，在这里不适用。
- 级别 10 以前没有自己的页面，但 `changes.1.html` 的同一处说明了 3.2 之前的产品的行为："Previously, requests from a different run unit only were verified."（以前只检查来自不同运行单元的请求）。这就是它们的依据。
- 使用 `AUTOLOCK`、`FILESHARE` 或 `MS` 时第二个运行得到什么也已确定（记录锁，状态 9/068），但两个运行之间没有实现。
- 没有页面说明、属于 Cobaltite 自身的内容：锁文件的名称，以及无法加锁时的行为。

<a id="mf-record-locks"></a>

## Micro Focus：共享文件和记录锁（2026-12-26）

手册已经说清楚：按 `LOCK MODE`、`SHARING`、`WITH LOCK` 和指令，谁能与谁同时打开一个文件；`READ` 可以有哪些锁短语；记录何时加锁、何时释放。没有说清的各点列在下面。

- 文件如何共享：
  - Visual COBOL 2.3 Update 2 的 BKFHFHSHAFS002（Server Express 4.0 SP2、5.0 和 5.1 的 fhshaf）和 HRLHLHCPRO01U019 给出次序：`OPEN` 的 `SHARING`、`SELECT` 的 `SHARING`、`WITH LOCK`、`LOCK MODE`、打开方式。
  - HRLHLHPDFA07 的 `OPEN` 表 14-3 说明哪个 `OPEN` 成功，并说明不带 `INPUT` 的 `SHARING WITH ALL OTHER` 需要 `LOCK MODE`。
  - HRLHLHPDF209（`SELECT` 中的 `LOCK MODE`）和 HRCDRHCDIR5R（`RM`）。
- `READ` 的短语：
  - Visual COBOL 2.3 Update 2 的 HRLHLHPDFB03，格式 1 到 5 及其语法规则（以后版本为 HRLHLHPDFB02）。
  - HRLHLHPDF611 的表 10-5 到 10-7。它以及 Visual COBOL 12.0 说多记录手动锁也可以用 `READ WITH LOCK`，而 HRLHLHPDFB03 只提到 `WITH KEPT LOCK`。这里接受。
  - 消息 COBCH0350 到 COBCH0352：HRERRHSERR9V、HRERRHSERR9W、HRERRHSERR9X。
- `COMMIT` 和 `ROLLBACK`：HRLHLHPDF808、HRLHLHPDFB06。
- 同一页中互相矛盾的两条规则：HRLHLHPDFA07 说以 `OUTPUT` 打开的文件，以及以 `EXTEND` 打开的相对文件或索引文件始终独占，而它的表在有 `SHARING WITH ALL OTHER` 或 `READ ONLY` 时允许别人打开（`UFI025`）。
- 行顺序文件的 `LOCK MODE`：HRLHLHPDF209 和 HRLHLHPDF611 的表称其为“注释”，而 HRLHLHPDF611 的正文和 BKFHFHSHAFS002 说这类文件可以共享。这里以该子句的页面为准。
- 顺序文件：Server Express 2.0 的 lrpdf6，10.1.6.5.3 和 10.1.6.5.4，表 10-5 和 10-6（HRLHLHPDF611）：记录顺序文件以 `INPUT`、`I-O` 和 `EXTEND` 打开时都可以共享，只有 `I-O` 锁定记录（`EXTEND` 为“No lock”）；行顺序文件的记录“cannot be locked”（BKFHFHSHAFS003）。HRLHLHPDFB03 说几个运行单元可以一起扩展一个文件，记录“in unspecified order”。
- 知识库（community.rocketsoftware.com）：KB 4038（`REWRITE` 释放刚读取的记录的锁）、KB 4543 和 KB 7229（同一运行单元内的 9/068）、KB 7274（意外的 9/068）。
- 还阅读了：Enterprise Developer 6.0、8.0 和 11.0，Visual COBOL 11.0 和 12.0 的相同章节；Net Express 3.1、Server Express 2.0 和 5.1 WP2；Object COBOL 4.1 的 fhmusr；MPE COBOL 5.0 的系统参考。
- 关于记录锁，各页面都没有说明的：`READ IGNORE LOCK` 是否锁定空闲的记录（`UFI034`）；`UNLOCK` 与运行单元中另一个 `SELECT` 的锁（`UFI036`）；失败的操作是否释放单个锁（`UFI035`）；只因 `SHARING` 而允许别人打开的文件锁定什么（`UFI033`；HRLHLHCPRO01U019 说在 `READ ONLY` 和 `ALL OTHER` 时记录锁“有效”，HRLHLHPDF209 说 `SHARING` 决定记录锁是否有效，但两者都没有说哪个 `READ` 会锁定）；9/068 之后的 `RELATIVE KEY`（`UFI037`，见下）；`SORT USING` 遇到已锁定的记录，其 `OPEN` 被拒绝。
- `RETRYLOCK`（HRCDRHCDIR5P）有两种文字：
  - Enterprise Developer 2.1 至 2.3，以及 Object COBOL 4.1 和 Server Express 1.0 至 5.0 的 cyadir：只有当文件有 `FILE STATUS` 项，并且没有专门针对该文件的声明部分时，它才对该文件有效（“no declarative specifically for that file”）。
  - 2.3 Update 1 及以后，到 11.0：下列条件全部满足时无效：文件有 `FILE STATUS`，文件有声明部分，设定了 `RM`。
  - 针对打开方式的 `USE` 不是专门针对该文件的。后一种文字没有提到它；这里按同样方式理解，因此这样的 `READ` 会等待。
- `READ NEXT` 得到 9/068 之后的 `RELATIVE KEY`（`UFI037`）：
  - HRLHLHPDFB03（以后版本为 HRLHLHPDFB02；Net Express 和 Server Express 的 lrpdfb）：`READ` 存入“the relative record number of the record made available”，而“if no exception condition exists, the record is made available in the record area”。遇到已锁定的记录后位置停在该记录上，由下一个 `READ` 使其可用。
  - BKFHFHSHAFS010：已锁定的记录仍会放入记录区。
  - Server Express 2.0 和 4.0 SP2 的 fhexfh：`READ` 返回状态、长度和相对字节地址。相对键只列在输入中。MPE COBOL 5.0 系统参考 1-30 说操作失败后相对字节地址未定义，没有提到键。
  - HRLHLHPDF40I 说 `READ` 失败后 `DEPENDING ON` 的数据项不变。对 `RELATIVE KEY` 没有这样的句子。
  - `reference/micro-focus`、`rm-cobol`、`microsoft`、`iso` 和 `acucobol` 中，凡有句子同时提到相对键和锁或失败的页面：没有更多内容。
  - 网络，2026-12-27，在浏览器窗口中使用 Google、Bing 和 Yahoo! JAPAN，英语、日语和中文：`"RELATIVE KEY" READ NEXT record locked 9/068`、`相対ファイル READ NEXT ロック 9/068 RELATIVE KEY 値`、`相对文件 READ NEXT 记录锁定 68 RELATIVE KEY 值`，以及 docs.rocketsoftware.com 和 amc.rocketsoftware.co.jp 的 `site:`。结果是上述 `READ` 页面和状态列表。docs.rocketsoftware.com 的页面没有显示正文，microfocus.com 的旧地址转到首页，DuckDuckGo 要求验证码。
- 一个运行单元的两个文件能否看到彼此的锁：HRFLRHEXFH1W 的 `RUNITLOCKDETECT`，在 Visual COBOL 和 Server Express 5.0 中默认为 ON，在 Server Express 4.0 SP2 及以前和 Net Express 3 中为 OFF。Net Express 4.0 至 5.1 手头没有页面。
- 网络，2026-12-26：
  - WebSearch，英文、日文和中文：`9/068 READ WITH LOCK LOCK MODE IS MANUAL REWRITE releases`、`RUNITLOCKDETECT same run unit`、`レコードロック 9/068 REWRITE ロック解除`、`文件共享 记录锁 9/068`、`COBCH KEPT LOCK`。`UNLOCK file opened twice same run unit`、`WITH LOCK versus WITH KEPT LOCK`、`IGNORE LOCK AUTOMATIC`、`line sequential LOCK MODE strict_file_locking` 没有结果。
  - Yahoo! JAPAN：一篇知识库文章和 Server Express 5.0 的 cyadir。Bing：没有有用的结果。
  - Google 返回 CAPTCHA（429），DuckDuckGo 返回机器人验证。两者都没有绕过。
  - amc.rocketsoftware.co.jp 上 404：关于文件共享的七个操作指南页面（VC23U2、VC110、ED60）和 NX50/rhexfh1w.htm。microfocus.com 上的副本拒绝访问。
- 没有搜索：Level II 手册（PDF）；没有深入搜索 `reference/microsoft`。

<a id="mf-read-previous"></a>

## Micro Focus：READ PREVIOUS（2026-12-27）

`READ` 的页面说清了 `READ PREVIOUS` 从哪里开始、读什么、之后可以用什么。有一点没有说清：

- **`READ PREVIOUS` 在第一条记录之前没有找到记录之后，`READ NEXT` 读哪条记录**（`UFI038`）。下一个顺序 `READ`“must be a READ NEXT statement, if AT END occurred because no previous logical record existed”。没有句子说明是哪条记录，而其他规则并不一致：不成功的 `READ` 之后“no next record has been established”；`READ` 之后位置移到下一条记录，读过记录 1 之后就会是记录 2。

有一点是从页面的文字得出的：

- **状态 02 说的是下一条记录，对 `READ PREVIOUS` 也一样。** HRLHLPDF613U904：“For a READ statement, the key value for the current key of reference is equal to the value of the same key in the next record within the current key of reference.” 页面没有例外。COBOL 2002 的草案（FCD 1989:2001，READ，规则 24）对 `PREVIOUS` 用的是前一条记录；这里遵循产品的手册。

读过的页面：Enterprise Developer 2.1 至 4.0 日文版的 HRLHLHPDFB03，在 2.1 英文版和 6.0 至 11.0 中是 HRLHLHPDFB02；Object COBOL 4.1、Net Express 3.0、Server Express 1.0、2.0 和 4.0 SP2 的 lrpdfb；MPE/iX 5.0 的 Micro Focus COBOL 的 Language Reference。它们的规则相同。还有 HRLHLHPDF612（文件位置指示符）、HRLHLHPDFC05（`START`）、HRLHLPDF613U908（状态 46），以及 Object COBOL 4.1 的 fhexfh，其中 `READ PREVIOUS` 的操作用于相对文件和索引文件。1984 年和 1985 年的 Level II 手册没有 `PREVIOUS`。

网络，2026-12-27，在浏览器窗口中，用英文、日文和中文：`"READ PREVIOUS" "READ NEXT" COBOL "AT END" beginning of file first record "Micro Focus"`、`COBOL READ PREVIOUS 先頭 AT END条件 その後 READ NEXT 最初のレコード 索引ファイル`、`COBOL READ PREVIOUS 文件开头 AT END 之后 READ NEXT 第一条记录 索引文件`，以及对 docs.rocketsoftware.com、community.rocketsoftware.com 和 amc.rocketsoftware.co.jp 的 `site:` 查询。

- Google、Yahoo! JAPAN 和 DuckDuckGo 给出上述 `READ` 页面和其他厂商的页面。Yahoo! JAPAN 没有给出知识库中与此有关的内容。Google 没有显示这三个网站的页面。
- Bing 对 `site:` 查询显示验证题，没有绕过它。
- Revolve 的附录 B（microfocus.com，`Revolve/tps62/mascod.htm`）比较了 Micro Focus COBOL 与其他产品的状态，其中没有文件开头的 `READ PREVIOUS`。

<a id="micro-focus-call-convention-1024-t0595-2026-12-26"></a>

## Micro Focus：调用约定 1024（T0595，2026-12-26）

这个位的作用已经确定：`RETURNING` 的数据项是被调用程序的第一个参数。以下情况没有页面说明：只有一方有 `RETURNING`（`UCA018`）、`RETURNING ADDRESS OF`（`UCA020`）、运行时系统的例程（`UCA021`）。

- 各个位：
  - Enterprise Developer 2.1、2.2、2.2 Update 2、2.3、2.3 Update 1、3.0 和 Visual COBOL 2.3 Update 2、4.0、11.0 日文版的 HHMXCHMIXL19，以及 Visual COBOL 12.0 的 rmz1742952253454：位 10 表示 `RETURNING` 的数据项是第一个参数；位 4、5、7 和 11 至 15 是保留的，始终为 0。2.1、2.2、2.2 Update 2 和 2.3 的手册写的是“RM(GIVING) を使用するとき”（使用 RM(GIVING) 时），从 2.3 Update 1 起没有条件；这里都按没有条件理解。
  - Object COBOL 4.1 和 Server Express 2.0 的 `prenvi`：位 1 和 4 至 15 是保留的，“Should be set to 0”。镜像上没有 Server Express 4.0、5.0 和 Net Express 5.0 的这一页（404）：1024 在 Net Express 4.0 至 5.1 和 Server Express 4.0 至 5.1 中也是保留的，这是推断。
- 约定从何而来：
  - HRCDRHCDIR2M（`DEFAULTCALLS`），只用于本机 COBOL；`DIALECT"RM"` 有自己的值；
  - HRLHLHPDF205（`CALL-CONVENTION`）、HRLHLHPDF804（`CALL`）和 HRLHLHDPF602（首部）。双方约定不同时，COBOL 系统“may become corrupt”（`UCA019`）。对不返回值的程序使用 `GIVING` 是错误（HRLHLHPDF804）；只有调用原型在 `CALL` 有 `RETURNING` 时必须也有（HRLHLHDPF602）。
- 任意类型的数据项，不带 `DIALECT"RM"` 的程序：sjz1742952238557（日文为 GUID-DE0AF376）：
  - `CALL` 的 `GIVING` 之后，只在 1024 下：“CALL statements must have a numeric RETURNING/GIVING argument. The RM/COBOL feature of any type for RETURNING/GIVING arguments is not supported except when the 1024 call-convention is specified”；
  - 首部中：“Procedure Division headers that specify a nonnumeric returning or giving data item are not permitted unless there is a prototype that specifies the RM call-convention (1024)”。日文是“文字データ項目”，即字符数据项，因此不涉及指针和对象引用。页面没有指明是哪种原型，所以同一源程序中以该程序名称的 `EXTERNAL` 原型和 `PROTOTYPE` 原型都算；没有原型时首部被拒绝。
- 标准约定下，首部中 `RETURNING` 的非数字数据项仍然接受。上面这句话讲的是从 RM/COBOL 迁移，其他页面与它不一致：
  - HRLHLHDPF602（更早为 `lrpdf6.htm`、`lhpdf602.htm`），Net Express 3.1 至 5.1、Server Express 2.0 至 5.1、Mainframe Express 2.5 和 3.0、Studio Enterprise Edition 6.0、Enterprise Developer 和 Visual COBOL 2.1 至 11.0（英文和日文）：`RETURNING` 的数据项是连接节中级别 01 或 77 的项，没有 `REDEFINES`，也不是 `USING` 的项。只对 `BY VALUE` 的数据项规定了类和大小（8 字节；较新的手册中 32 位时为 4 字节）。超出系统区的大小可能损坏系统；
  - HRLHLHPDF620S007（Net Express 5.0 的 `lhpdf620.htm`）：返回项之一是组项时，另一个是相同大小的组项或字母数字项。HRLHLHPDF620 说这些规则在 `INVOKE`、函数和带程序原型的 `CALL` 处检查；没有提到调用约定；
  - Enterprise Developer 和 Visual COBOL 9.0（日文）的 GUID-96D1FF11，用于 `JAVA-CALLABLE` 的本机程序：`PROCEDURE DIVISION USING LTABLE1 BY VALUE LINT1 RETURNING LTABLE2`，Java 得到的是 `int[]`。LTABLE2 的描述被省略，它是表这一点是从名称和 Java 类型读出的；
  - HRLHLHPDF804（`CALL`）：`GIVING` 的数据项具有返回值的大小、类型和用法；HRLHLHPDF907：`GOBACK GIVING` 的数据项最多 8 字节。两者都不要求数字；
  - 关于调用约定的页面（HHMXCHMIXL19、`prenvi`）没有提到类；`prcblr` 的库例程只返回数字。
- 标准约定下，`CALL` 的 `GIVING` 或 `RETURNING` 之后的非数字数据项可以执行（T0661）。上面关于 `CALL` 的那句话不被遵循：它讲的是从 RM/COBOL 迁移，而规定语言的语言参考在读过的所有版本（Object COBOL 4.1 至 Visual COBOL 12.0）中都没有这样的规则：
  - HRLHLHPDF804：数据项的字符位置数等于返回值在系统区中所需的数目，并具有“the type and usage that is implied for the returned value by the manner in which the value was returned from the called program”。HRLHLHPDF907 对 `GOBACK GIVING` 的数据项有同样的规定。
  - HRLHLHPDF620S007 和 HRLHLHPDF620S008：组项对应相同大小的字母数字项，基本项对应相同描述的基本项，对象引用对应对象引用。
  - 大小：“exceeding the maximum allowed size of the system area for a particular run time environment may result in the system becoming catastrophically corrupt”（HRLHLHDPF602）。系统区通常是指针的大小（HRLHLHPDF804）。更大的非数字数据项是 `UCA022`。
  - 值如何传递：通过系统区，只有没有 `GIVING` 时才改变 `RETURN-CODE`（HRLHLHPDF804）。
  - 首部的数据项用的是谁的存储：`CALL` 或 `INVOKE` 的 `RETURNING` 之后的数据项的存储，数字和其他数据项都一样。不设置它的程序看到该数据项原有的值，并保持不变。
    - HRLHLHDPF602：“Note that, in COBOL, the storage for the returning item is allocated in the activating source unit. The activated element contains only a formal description in its linkage section.”这是对程序、函数和方法的通用规则，没有条件。有这句话的手册：Server Express 4.0 SP2、5.0 和 5.1；Net Express 5.0 和 5.1；Studio Enterprise Edition 6.0；Enterprise Developer 和 Visual COBOL 2.1 至 11.0。
    - 没有这句话的手册：Object COBOL 4.1；Net Express 3.0 至 4.0；Mainframe Express 2.5 和 3.0；Server Express 1.0 至 4.0 SP1。从 Net Express 3.0 起，它们在 Linkage Section 一页（HRLHLHPDF307，以前是 `lrpdf3.htm`）对形参和返回项说了同样的内容：“No storage is allocated for data items defined in the Linkage Section”，对它们的引用“by equating the reference in the activated runtime element to the location used in the activating runtime element”来解析。没有页面与此相反，所以所有版本只有一种行为。
    - 带 `OCCURS DEPENDING ON` 的数据项的大小：“For an operand that is described as a variable-occurrence data item, the maximum length is used”（HRLHLHPDF620S007）。
  - C 函数：其返回码进入 `RETURNING` 的数据项（Server Express 2.0 的 `printf`），通过 EAX；8 字节的结构通过 EDX 和 EAX；浮点数通过协处理器的栈（Object COBOL 4.1）。这里只执行输入描述中说明的程序来代替它，并把描述的值给数据项。
  - 网络检索就是下面那一次，其查询也包含 `RETURNING` 和 `GIVING`。
- 运行时系统：12.0 的 iik1742952253329 说 XML Extensions 用标准约定，与 RM/COBOL 兼容的库例程用 1024。sjz1742952238557：`CALL "SYSTEM"` 只有在 1024 下才与 RM/COBOL 兼容。没有页面说明其他例程。
- RM/COBOL：Language Reference 12，pp. 190-191 和 283：首部没有 `GIVING` 时，`CALL` 的数据项保持原值；`CALL` 没有时，首部的数据项视为省略。
- 网络检索，2026-12-26，英文、日文和中文，查找约定 1024 与 `RETURNING`、`GIVING`、RM/COBOL、`DEFAULTCALLS`：
  - Yahoo! JAPAN：docs.rocketsoftware.com 的“Compiling RM/COBOL Programs Without DIALECT"RM"”和 amc.rocketsoftware.co.jp 的两个目录页；关于库例程只有页面 iik1742952253329；日文只有错误消息的页面；中文没有结果。
  - Bing：没有结果，或结果与 COBOL 无关。
  - Google 返回 CAPTCHA（429），DuckDuckGo 返回图片验证。两者都没有绕过。

<a id="returning-of-a-call-of-a-run-time-routine"></a>

## CALL 运行时例程的 RETURNING

没有一族例程为 `RETURNING` 或 `GIVING` 之后的数据项返回值，所以拒绝该数据项（`UCA040`）。没有页面说明它会有什么内容。

- `CALL`：
  - HRLHLHPDF804：“It is an error to specify the GIVING phrase for a called program that does not return a value.”
  - Enterprise COBOL 6.4 Language Reference，`CALL` 的 `RETURNING` 短语：被调用的程序也必须有 `RETURNING`，这样的 `CALL` 不设置 `RETURN-CODE`。
- 各族例程：
  - 单元测试例程（GUID-4F11D926、GUID-E42A30E9、GUID-7412461D、GUID-655B7E7E）：语法是带 `USING` 的 `CALL`，没有输出参数（なし）。
  - DL/I，IMS 10 Application Programming Guide，SC18-9698-01：COBOL 的格式（第 45-48 页）没有返回值，而 C 的格式有 `rc`（第 43-44 页）。使用 `AIBTDLI` 时，返回码是 AIB 的 `AIBRETRN`。
  - SQLLIB：`RETURN-CODE` 是“unpredictable after any SQL statement or SQLLIB function”（Pro*COBOL Programmer's Guide 10.2，A-2；8.0.5 和 8.1.5，B-3；12.2、19c 和 26ai，A.1.6）。
  - OpenTP1，3000-3-D55-A0，第 39 页：不设置 `RETURN-CODE`，其值为“不定”；状态码在第一个实参中。
  - MQI，IBM MQ 9.4 Developing Applications Reference，第 201 页：“No parameter is returned as the value of the function”。第 600 和 602 页对调用有相同的说明。
  - `X"AF"`，HRCLRHCALL6W：只有 `USING`。
- 本地手册中有 `CBLTDLI` 和 `AIBTDLI`、但没有提到返回值的页面：Enterprise Developer 11.0 的 GUID-32A6B455 和 GUID-A69C3D03，Visual COBOL 2.3 Update 2 的 GUID-F0C24B4E，FAQ ED02012，以及 CICS TS 5.3 的指南。
- 网络，用英文、日文和中文检索 `CBLTDLI` 返回的值（其他各族由其手册确定）：
  - publibfp.dhe.ibm.com：IMS 10 的各手册，上面的一本取自这里。
  - Yahoo! JAPAN：日文检索有 13 个结果：UIB 的返回码、关于 IMS 应用编程的 PDF、异常终止码。ibm.com/docs 的结果返回 403。英文检索没有结果。
  - Bing：没有结果，或结果与 DL/I 无关。
  - 没有回答：Google（CAPTCHA，429）、DuckDuckGo（验证）、Wayback Machine（离线）。

<a id="mf-prototypes"></a>
## Micro Focus：调用原型和程序原型

Micro Focus 有两种原型。调用原型（`PROGRAM-ID. X IS EXTERNAL.`）检查并补全以其名称或其 `ENTRY` 名称的字面量进行的每个 `CALL`。程序原型（`IS PROTOTYPE`，从级别 12 起）只由 `CALL ... AS` 和 `REPOSITORY` 段使用。

- 语法和位置：HRLHLHPDFX02、HRLHLHPDF101（Server Express 4.0 SP1 的图 `lhpdf111`、`lhpdf112`、`lhpdf119`、`lhpdfx20`）、HRLHLHCPRO01U905。Net Express 3.0 和 3.1 以及 Server Express 1.0、2.0 和 2.2 SP1 的手册没有 `IS PROTOTYPE`。
- 原型从不执行：HRLHLHPDF601。
- `CALL` 的规则：HRLHLHDPF602（格式 2）、HRLHLHPDF804、HRLHLHPDF902；例子见 HRLHLHEXAM02、HHCLCHCALL12 至 HHCLCHCALL15 和 HHCLCHCALL17；2.1（英文）、2.3 Update 2、11.0 和 12.0 相同。
- `PROTOTYPE`：HRCDRHCDIR7K。`REQUIRED`、`OPTIONAL` 和严重级别只在 6.0 起的页面上。`STRICT` 不从原型复制形参的属性；`DELIMITED` 的副本是否属于这些属性没有说明，所以拒绝。
- `CALL ... AS`：HRLHLHPDF804（格式 2）、HRLHLHPDF206（程序说明符）、HRLHLHPDF620S001 至 HRLHLHPDF620S008（一致性）、HRLHLHDPF602（形参得到什么）。对 `BY VALUE`，HRLHLHPDF620S005 用 `COMPUTE` 和 `SET` 的规则，HRLHLHDPF602 则是不转换的副本：描述不同的数据项被拒绝。关于 `NESTED`，HRLHLHDPF602 没有提到转换，Server Express 4.0 SP2 的 lhpdf602 有。对象引用的类在 `RETURNING` 之后（HRLHLHDPF602、HRLHLHPDFC03）和对 `CALL ... AS` 的实参（HRLHLHPDF620S004）是条件，对调用原型的实参不是。
- 不符合原型是级别 E 的错误（HHCLCHCALL12 中的 `*1059-E`），之后仍然生成代码（Server Express 4.0 SP2 的 `emsynt` 2.1、HRERRHSERR02）。没有页面说明这些代码做什么：`UCA030`。
- 消息：12.0 手册的 COBCH1056 至 COBCH1061 和 COBCH1964 列出每种不符；COBCH1064“Illegal use of literal”除标题外没有正文。
- HRLHLHEXAM02 的例 9 对不带 `BY SIZE` 的 `DELIMITED` 把 x"00" 放在 `PIC X(20)` 数据项的末尾；HRLHLHDPF602 的一般规则把它放在最后一个非空格字符之后。这里遵循一般规则。
- HHCLCHCALL14 的例子写的是不带 `COMP` 的 `caller-value pic x(4)`，而正文说的是 `PIC X(n) COMP` 数据项；这里按正文理解。

没有页面说明以下各点：

- `UCA031`：程序的描述与同一源程序中同名原型不同。ISO/IEC FCD 1989:2001 的 10.5.2 要求签名相同；Micro Focus 只对函数这样说。
- `UCA032`、`UCA033`：一个名称有两个描述不同的原型；原型在程序之后。没有页面或消息标题禁止同一名称的第二个原型，所以相同的原型算作一个。
- `UCA034`、`UCA035`：规则没有提到的类的形参，以及数字字面量对应 `BY REFERENCE` 的数字形参。
- `UCA036`：`DELIMITED` 对应全是空格的内容。
- `UCA037`：字面量是程序原型的名称。

检索而没有结果：

- 本地：Server Express 1.0、2.0 和 2.2 SP1 以及 Net Express 3.1 的 `lrpdfx`、`lrpdf2`、`lrpdf6` 和 `lrpdf8`；12.0 中所有含“prototype”的页面；12.0 的 COBCH1056 至 COBCH1064、1698、1871、1956、1964、2398、2400 和 2401，其中大多数除标题外没有正文。
- docs.rocketsoftware.com 的搜索 API：“program prototype PROGRAM-ID IS PROTOTYPE”、“call prototype IS EXTERNAL”、“COBCH1059 parameter not consistent prototype”、“PROTOTYPE directive REQUIRED”：只有上述页面。另外三个关于未决点的查询没有可读的结果。
- amc.rocketsoftware.co.jp：Visual COBOL 2.3 Update 2 的 HHCLCHCALL12 至 15 和 17 可以取得；没有 HHCLCHCALL16。microfocus.com：`sx51` 的 `prcall` 返回 404，`vc50` 的 GUID-B9DF8B87 返回 444。
- Wayback Machine：supportline.microfocus.com 有 Mainframe Express 3.0、Net Express 5.0、Object COBOL 4.1 和 Server Express 2.0 至 5.0 的 `lhexam02`、`lhpdf101`、`lhpdf602`、`emsynt` 和 `prcall`；documentation.microfocus.com（2013）有 Enterprise Developer 英文版的 HHCLCHCALL12 至 15 和 17、HRLHLHDPF602、HRLHLHEXAM01 和 HRLHLHEXAM02，没有 HHCLCHCALL16。打开了 Server Express 5.0 的 `prcall` 和 HHCLCHCALL12 至 15：内容与上述页面相同，没有提到未决点。
- 网络，英文、日文和中文：
  - Google 返回 CAPTCHA（429），DuckDuckGo 返回图片验证。两者都没有绕过。
  - Bing：结果与查询无关，或与 COBOL 无关。
  - Yahoo! JAPAN：只有已知的页面；中文只有 amc.rocketsoftware.co.jp 的 HRLHLHEXAM01。
  - community.rocketsoftware.com：没有可读的结果。

<a id="mf-assign-undeclared-word"></a>
## Micro Focus：ASSIGN 中程序没有声明的单词

不带 `EXTERNAL` 和 `ASSIGN"EXTERNAL"` 时，`ASSIGN TO` 之后没有声明的单词是由编译器生成、由程序赋值的数据项。对于默认的 `ASSIGN"DYNAMIC"` 把该单词当作什么，各版本的 `ASSIGN` 指令页面说法不一。只有当程序其他地方都没有该单词、因而永远无法赋值时，这才有影响（`UFI027`）。

| 版本 | HRCDRHCDIR1D：`DYNAMIC` 时子句中是 |
|---|---|
| Enterprise Developer 2.1、2.2、2.2 Update 1 | 未说明（"EXTERNALまたはDYNAMIC"） |
| Enterprise Developer 2.2 Update 2、2.3 | 数据名或文字 |
| Enterprise Developer 2.3 Update 1、2.3 Update 2；Visual COBOL 2.3 Update 2 | 外部文件引用 |
| Enterprise Developer 和 Visual COBOL 3.0、4.0、5.0 | 数据名或文字 |
| Enterprise Developer 和 Visual COBOL 6.0 | 外部文件引用 |
| Enterprise Developer 和 Visual COBOL 7.0 到 9.0、10.0、11.0 | 数据名或文字 |

- 以上是日文页面。7.0 的英文页面（docs-be.rocketsoftware.com 的 `enterprisedeveloper_dg4_70_html` 和 `visualcobol_dg4_70_html`）与日文 7.0 相同："DYNAMIC The ASSIGN clause contains a data name or literal"，"EXTERNAL the ASSIGN clause contains an external-file-reference"。
- 更早的产品只列出这两个词：Object COBOL 4.1 和 Server Express 1.0 到 5.1 的 cyadir、REUZE Developer 6.0d 的 rhcdir1d、COBOL 3.2 的 System Reference Vol 2。所有版本的默认都是 `ASSIGN"DYNAMIC"`。
- 所有版本中的数据项：HRLHLHPDF209（"your COBOL system declares it implicitly"）、更早产品的 lhpdf209 和 lrpdf2、BKFHFHNAMES005 和 fhname（`OPEN` 之前 "the program must give a value to the data item"）、B2433-90044 的 Dynamic File Assignment。

该数据项的大小（更长的名称按它截断）从级别 10 起才有说明，之前是 `UFI032`：

| 版本 | 大小 | 页面 |
|---|---|---|
| 级别 1，LEVEL II COBOL | 未说明："file-identifier will be implicitly defined if it is not explicitly defined" | Language Reference 09-01991-08，第 5-11 和 7-13 页；1984 年 2 月的版本有同一规则 |
| 级别 2 到 9 | 没有找到手册 | |
| 级别 10，COBOL 3.2 | "an implicit definition of pic x(65)" | B2433-90044 的 Dynamic File Assignment |
| 级别 10，Object COBOL 4.1 | PIC X(65) | fhname 的 2.2.2 |
| Net Express 3.0 和 Server Express 1.0 起 | PIC X(255) | fhname、BKFHFHNAMES005 |

以下检索没有找到级别 10 以前的大小：COBOL 3.2 的 Compatibility Guide、User Guide、Language Reference 及其发行说明；用英文、日文和中文在网上检索 COBOL/2、COBOL 3.0 和 3.1 与 "implicit definition"、PIC X(65)（Yahoo! JAPAN、Google 和 Bing 给出 B2433-90044 的页面、Server Express 4.0 的 fhname 和 Visual COBOL）。

以下检索没有结果，检索内容是 `OPEN` 遇到从未赋值的数据项时会怎样，以及 2.3 Update 1、2.3 Update 2 和 6.0 的英文页面：

- docs-be.rocketsoftware.com：在为 2.3、6.0 和 12.0 尝试的各个 bundle 中，`HRCDRHCDIR1D` 返回 404。microfocus.com：404，或转到介绍品牌的页面。Wayback Machine 没有这些地址的副本；按页面名称的检索超时。
- 网络检索，用英文、日文和中文：
  - Yahoo! JAPAN：Server Express 4.0 的 fhname、BKFHFHNAME、HRLHLHPDF209 及其 REUZE 的页面，都是已知的；中文没有结果。
  - Google：REUZE 的页面。
  - Bing：一份关于 GnuCOBOL 的报告，不能作为 Micro Focus 的证据。
  - DuckDuckGo 返回图片验证，没有绕过。

<a id="missing-manuals-browser"></a>
## 缺失的手册：用有窗口的浏览器查找

有可见窗口的浏览器能取得无头浏览器和 curl 取不到的内容：www.ibm.com/docs 对它返回 200，Google 不要求验证码就回答查询。由此，Enterprise COBOL 6.5 的英文手册、ILE COBOL 7.5 的两本手册和 REUZE Developer 6.0d 的完整语言参考都已在 `reference/` 中（见 [reference/README.md](../../../reference/README.md) 的各行）。

**REUZE Developer 6.0d 的语言是级别 14 的语言。**

- 其 MFLEVEL 页面（`rhcdir4e`）只列出级别 1 至 12，默认 `MF"12"`。其保留字表（`lhares01`）定义了 MF13 和 MF14，但没有给任何字标上这两个级别。
- 387 个页面与 Net Express 5.1 WrapPack 1 相同，28 个不同。新页面：`GROUP-USAGE`（`lhpdf40v`）、`BOOLEAN-OF-INTEGER`（`lhpdf910`）、`INTEGER-OF-BOOLEAN`（`lhpdf911`）。
- 新规则都与布尔数据有关：`USAGE BIT`（`lhpdf40q`）、最多 64 位的 `PICTURE` “1” 和 `B"…"` 字面量（`lhpdf40g`）、`COMPUTE`（`lhpdf809`）、`EVALUATE`（`lhpdf903`）、`INITIALIZE`（`lhpdf90b`）、`INSPECT`（`lhpdf90c`）、`MOVE`（`lhpdfa02`）。
- 其函数表（`lhpdf795`）有级别 12 和 16 的那 56 个函数。两个布尔函数有页面，但不在表中。
- 与 Enterprise Developer 2.1 只做了粗略比较，因为 2.1 的分页方式不同。没有与更晚的 2.x 语言参考比较。

**Micro Focus 的各点。**

- 不带引号的 `COPY` 名称转换为大写。指令 FOLD-COPY-NAME，Visual COBOL 9.0（blf1743706002736）、10.0（zbf1743378393214）、11.0 和 12.0（kig1742953131879）："NOFOLDCOPYNAME indicates that standard COBOL rules apply: text-names and unquoted literal copy names are converted to upper case, and quoted literal copy names are left unchanged." 8.0（hrcdrhcdir3g）和 Server Express 5.1 WrapPack 2 没有这句话。REUZE（`lhcomp02`）："Text-names and unquoted external-file-name-literals are always converted to upper case."
- `ASSIGN` 到没有声明的字："the Compiler creates one for you, with a picture of PIC X(255). Before the OPEN statement for the file is executed, the program must give a value to the data item"（Dynamic Filename Assignment，9.0 的 eci1743705375553）。没有说明该数据项没有值时会怎样。
- OpenESQL 把数字取到 `PIC X`：没有定论。数据类型映射（11.0 和 12.0 的 uie1742952528511，9.0 的 awq1743705314014）对数字只给出数字宿主变量。COBSQ0135（bqn1742951931192）把 `PIC X(n)` 对 SMALLINT 称为不匹配，但它属于 SQL Option for XDB；允许 `PIC X(nn)` 的 “Data Type Mapping”（btr1742952556449）属于 Db2 的 Database Connectors。
- `lixmlrpl.cpy`：Google 只有提到它的文件列表，没有正文。
- Visual COBOL 和 Enterprise Developer 13.0 已在 docs.rocketsoftware.com 上（2026-10-31 至 2026-11-10 发布），但不向匿名的自动读取开放。这里有其中五个页面，都没有显示 COBOL 语言或指令的变化：
  - What's New in 13.0（`whats_new_in_13.0`）只列出一个领域 "Enterprise Server"。12.0 的同一页（xjg1762251187972）还列出 "COBOL Language" 和 "Compiler Directives" 等。
  - Significant Changes（yxh1768308603529）中 13.0 只有一条：对带有附属文件的索引文件（`IDXFORMAT` 4 和 12），`rebuild` 会检查可用空间。12.0 的页面也有这一条，标为由 Patch Update 1 添加（chr1742951235560）。
  - "Compiler Directives"（zxd1742951247629）把 `DISPLAY-PICU` 列为新增，并提到 `AMODE"64"`。它在 11.0、12.0 和 13.0 中文字相同，所以其中的 "in this release" 不是指 13.0。
  - 副本的查找顺序（ppe1742952220123）和文件控制项（rdi1742952335634，消息手册）与 12.0 相同。前者在 12.0 和 13.0 中都没有提到 `COPYDIR`。
  - 没有读到、因此不清楚的：13.0 的保留字表、指令列表和各指令页、`LANGLEVEL`、语言参考以及 Cumulative Changes。
  - 2026-12-29 查询：`docs.rocketsoftware.com/r/<book>/en-us` 对抓取工具返回 401（`visualcoboldevhub_ug_130`、`visualcoboleclwin_ug_130`、`visualcobolvs_ug_130`、`enterprisedevelopereclwin_ug_130`、`vcedmessages_rg_130`、`cobolserverux_ug_130`），而 `visualcoboleclwin_ug_120` 给出正文；curl 只得到阅读器的外壳。该网站的 robots.txt 禁止访问正文所在的 `/api/khub/maps`。它的站点地图没有列出 13.0 的手册。
  - `docs-be.rocketsoftware.com/api/bundle/<book>/toc`：九个以 130 结尾的名称均为 404；PDF `visualcobol_rn12_130_pdf` 和 `enterprisedeveloper_rn8_130_pdf`：404。
  - www.amc.rocketsoftware.co.jp（`VC130`、`ED130`）：无法连接，`VC110` 也一样。Wayback Machine：Development Hub、Visual Studio 和消息手册没有存档；查询其他手册时它处于离线状态。
  - 用英语和日语进行 WebSearch（"Visual COBOL 13.0"、"Cumulative Changes" 13.0、"13.0J 新機能"）：没有关于 13.0 的内容。当时没有可用的浏览器，所以没有查询 Google、Bing 和 Yahoo! JAPAN。
- `COPYDIR`（nge1742953117033，11.0 和 12.0 文字相同；10.0 的目录中没有）：每条指令给出一个目录，多条会累加，"with the list of COPYDIR directories being searched first"，即先于 `COPYPATH`；`$SET`：任意位置；默认为 `NOCOPYDIR`，即空列表。

**Enterprise COBOL 6.5 英文语言参考新增的内容**（SC27-8713-04，2026 年 10 月 5 日；与 6.4 逐句比较）：

- `TYPE SECTION` 是数据部的第一个节（p. 167），日文版中没有。`TYPEDEF` 有 `STRONG`（pp. 240-241）。
- `PUSH` 和 `POP` 只用于 `CALLINTERFACE`（pp. 745-747）。
- 带 `DECIMAL-POINT IS COMMA` 的 `JSON PARSE`（pp. 405-407）：在 JSON 字符串中逗号和句点互换作用；JSON 数字始终用句点。
- 从 z/OS UNIX 目录 `COPY` 时，每个扩展名都用大写和小写的成员名各试一次（p. 713）。
- `WRITE ADVANCING`：只有 `AFTER` 时产生 ASA 控制字符，只有 `BEFORE` 或两者都有时产生机器控制字符（p. 489）。
- `COMBINED-DATETIME` 是 argument-1 + argument-2 / 100000 的长精度浮点近似值（pp. 551-552）。
- 仍未定义：`READ` 比记录区短的记录（pp. 439, 442）。仍未说明：`XML GENERATE` 在 `DECIMAL-POINT IS COMMA` 下怎样写小数；pp. 502-503 只说 “explicit decimal point”。

查过但没有找到：

- **Micro Focus 级别 2 至 9 和 15。** Google：只有出售信息、杂志、Scribd 和 archive.org 的借阅图书馆。microfocus.com：net-express、server-express、studio-enterprise-edition、visual-cobol 和 reuze 的索引页转到 opentext.com，mainframe-express 返回 404；`lhtocc.htm` 和 `lhpdf209.htm` 在 `reuze/` 的 `60`、`60sv`、`60a` 至 `60c`、`61`、`51`，`net-express/` 的 `nx51ws03`、`nx51wp2`、`nx51wp02`、`nx60`、`nx60ws01`，`server-express/` 的 `sx51wp2`、`sx60`、`sx60ws1`，以及 Studio Enterprise Edition 6.0、Mainframe Express 3.0 和 3.1、Visual COBOL 2010、R1 和 1.0 的文件夹下都返回 404。supportline.microfocus.com 没有响应。
- **日立 COBOL2002 言語 標準仕様編。** 日立的列表把它列为 HTML 帮助或 CD-ROM 手册，没有链接。Google 找到的 PDF 是提到它的其他手册。
- **NetCOBOL V13 COBOL文法書。** 只在产品介质上（`cobrxl.pdf`、`cobwr32.pdf`）。
- **Enterprise COBOL 5.1.0。** IBM 的文档库页面没有早于 5.2 的版本；`SS6SG3_5.1.1`、`SS6SG3_5.1.0` 和 `SS6SG3_5.1` 下的 `lrmvs.pdf` 返回 404。

没有比较：ILE COBOL 7.5 与 7.3。

<a id="change-of-a-deleted-record"></a>

## 对另一个文件已删除的记录执行顺序存取的 REWRITE 和 DELETE（2026-12-26）

上一次 `READ` 成功，之后另一个文件连接符删除了该记录时，没有手册说明状态是什么。因此这是点 `UFI028`，适用于 GnuCOBOL 以外的所有方言；GnuCOBOL 的是 `UFI030`。

- ISO/IEC FCD 1989（2010 年）：9.1.13 规定，对该文件的上一条语句不是成功的 `READ` 时为 43，随机存取不存在的记录时为 23；14.9.9.3（`DELETE`）一般规则 2 和 14.9.33.3（`REWRITE`）一般规则 4 只要求 `READ` 成功。
- IBM：Enterprise COBOL 6.4 Language Reference（SC27-8713-03）表 34，第 300-302 页，以及 `DELETE`，第 332 页；ILE COBOL 7.3（SC09-2539-09）第 586 页。都是同样的两种情形。
- Micro Focus：HRLHLHPDFB07（`REWRITE`）、HRLHLHPDF80B（`DELETE`）、HRLHLPDF613U906 和 HRLHLPDF613U908（状态）。43 同上，23 用于"由键标识的记录"。Object COBOL 4.1 的 fhexfh 对按地址改动已删除的记录只说"通常会失败"。
- 两处相邻的资料讲到同一情形，但不是文件状态，而且彼此不一致：
  - Object COBOL 4.1 的 fhutil（文件处理程序的实用程序）：没有读过记录，或"当前记录已被删除"时，是 ENOCURR（没有当前记录）。这偏向 43。
  - CICS TS 5.2（SC34-7267，第 152、445 和 550 页）：为更新而读取的记录随后被删除时，`REWRITE` 和 `DELETE` 是 NOTFND。这偏向 23。
- GnuCOBOL：OpenCOBOL 1.1 Programmers Guide 的 `DELETE`（6.13，第 6-41 页）说，由之前的 `READ` 确定记录，顺序存取时"不可能"出现记录不存在的情形；`REWRITE`（6.36，第 6-77 页）没有给出此时的状态。GnuCOBOL Manual 3.2-dev 没有讲述这些语句。
- 用 Linux 上的 `cobc` 3.2 实测，用两个名称以 `I-O` 打开一个相对文件，带和不带 `SHARING`：`REWRITE` 和 `DELETE` 给出 00，不写入任何内容，记录仍是已删除。
- 网络，英文、日文和中文：
  - Yahoo! JAPAN：相对文件的入门介绍、IBM 关于删除记录的页面和富士通的手册；标题和摘要中没有一个讲到被另一个文件删除的记录。
  - Bing、Google 和 DuckDuckGo：IBM 和日立关于这些语句的页面、状态列表和入门介绍，都是上述两种情形。没有一个讲到其间被删除的记录。
  - amc.rocketsoftware.co.jp，经 Google 找到：Server Express 4.0 的 fhscod（43、9/143 和 RT195 用于缺少 `READ`），以及 Enterprise Developer 2.3 Update 1 的 "Cross Reference of File Status Setting"，其中没有这样的测试。

## Micro Focus：方法头括号中的传递方式

问题：`METHOD-ID m (REFERENCE A AS STRING B AS STRING)` 中，B 是否也是 BY REFERENCE？

没有定论。图的 ID 把每个传递方式只算给自己的参数（[程序的名字](../ai/graph-export/README.md#程序的名字)）；其他地方都不依赖它。

- 只对自己的参数有效："Each parameter must specify a parameter passing mode before it, otherwise passing mode defaults to by VALUE"（Method Signature，Visual COBOL 12.0 的 7q~YZ3dnYR3rTZvKOxVlJA；Enterprise Developer 2.2 Update 1 起的 GUID-6B8BB4BF）。
- 一直有效："Parameters are passed by reference by default, except where the previous parameter in the method signature is not a reference parameter. In this case, the keyword REFERENCE is required"（同一页，讲 REFERENCE 参数，没有说是哪种头）。
- 传递方式一直有效的例子是过程部头（同一页）。
- 查过的地方：`reference/micro-focus` 的全部 HTML 页面。括号中 REFERENCE 或 OUTPUT 参数与其他参数并列的例子，`(x as binary-long, output y as binary-long)` 和 `(x as binary-long, reference y as binary-long, output z as binary-long)`（GUID-B48C9F31），每次都写出传递方式。没有搜索网络。

<a id="rm-cobol-file-formats"></a>

## RM/COBOL：数据文件的格式

问题：RM/COBOL 顺序文件、行顺序文件、相对文件和索引文件的字节布局，在 RM/COBOL 各版手册、Micro Focus 与 Rocket 页面、知识库以及他人的开放工具或描述中的情况。结果：Micro Focus 页面说，在 `DIALECT"RM"` 下只有索引文件采用 RM 格式，除非在 `extfh.cfg` 中设定 `INTEROP=RM`；索引文件版本 0 和 2 只有第三方描述（与手册的算式一致），版本 3 和 4 没有找到；固定二进制顺序文件和行顺序文件在手册中有描述，变长顺序文件和相对文件只有部分信息；Micro Focus 的页面中没有列出 RM 的转换工具。目前不以 wotsit.org 和 rm-decode 为依据。

- `reference/rm-cobol/`：7.5 到 12 的各个用户指南、12.20 用户指南及其 CodeBridge 指南和补遗：大小和术语（第 8 章；rmmapinx、recover1），没有布局。12.20 用户指南（docs-be.rocketsoftware.com，2025 年 10 月）：相同内容，以及与 Visual COBOL 的互操作；12.20 CodeBridge 指南：只按词搜索过，没有文件格式。
- `reference/micro-focus/`、docs.rocketsoftware.com 和 amc.rocketsoftware.co.jp（ED 2.3 U1；VC 5.0、8.0、11.0）：上述页面以及 VC 5.0、8.0、11.0 的 RM/COBOL 页面（`sources.tsv`），没有布局。`VC230U2` 文件夹的十个页面都是 404（其名称是 `VC23U2/Eclipse`，没有再试）。
- ACUCOBOL-GT 8.1.3 和 extend 9.2.5（web.archive.org；extend 9.2.5 关于转换 RM/COBOL 文件的页面在 `reference/acucobol/acucobol-gt-9.2.5/rm-cobol/`）：转换，没有布局。`reference/` 中的 Fujitsu 手册：没有 `RMKF`。GnuCOBOL 手册：`COB_VARSEQ_FORMAT` 0-3，没有名为 RM 的。
- wotsit.org（web.archive.org，1999）：`rm-cobol.zip`，索引文件的布局；没有许可，仅引用，不作为依据。
- liant.com（web.archive.org）：FAQ datafiles 和 fileversions、Conversion Guide、guide 7.0 for Windows、rmcobv7.pdf、1996 年和 1999 年的通讯（按词搜索）：没有布局；保留所有权利，仅引用。rminfo.pdf 和 q498_news.pdf 取不到。
- Tek-Tips（web.archive.org，因为在线的网站有人机检查）：791856 和 898701（Liant 的 Tom Morrison：变长记录前后各 4 字节长度）、1829121（文件头、转储）；条款未知，仅引用。30395 和 630417 没有存档。
- comp.lang.cobol：d71wioRLM_w、v9uGyYCMvvA、8qAhy2lHaUk、2jFZDjNuo_k：称为“proprietary”（Liant，1996）；`RMKF` 也是 Fujitsu 的。仅引用。
- janes.demon.co.uk，rm-decode（1998）：GPL-2，没有读源码，也没有保存。
- archive.org，只有标题：RM/COBOL-85 5.24 的用户指南和三本书；没有打开。bitsavers 索引：没有 RM/COBOL。
- WebSearch，约 19 次英文和日文查询：上述命中。Yahoo! JAPAN 一次查询：GUID-54FA2946。浏览器中的 Bing，8 次查询（一次中文、一次日文）：没有有用的内容。
- **没有结果，因此没有搜索：** Google（429）、DuckDuckGo（8 次查询，没有显示结果，可能被拦截）、SourceForge（403）、grep.app 和 Reddit（人机验证）、narkive（503）、microfocus.com（444，Access Denied）、supportline（没有响应）、jrecord 页面（403）。
- GitHub，10 次仓库搜索：没有看到 RM 文件的读取程序；没有查看全部命中。gchiesa/php-mfcobol 是 GPL-2，没有打开。
- 没有查看：Experts-Exchange；Relativity、Open File Manager、Parkway、Easysoft、Data Junction、FlexGen、Veryant 的手册（只用一组常见词搜索了一次，没有命中）。
