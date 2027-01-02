# Search records

English · [简体中文](../zh/evidence/README.md) · [日本語](../ja/evidence/README.md)

Where manuals and pages were searched for, and what each place answered.

Related: [compatibility](../dialects/compatibility/README.md) · [compatibility-notes](../dialects/compatibility-notes/README.md) · [all docs](../README.md)

Where the docs say that a page or a manual is not to be had, this file keeps the record of where it was looked for: the folders, mirrors and URLs tried, what they answered, and when. The conclusions are in [compatibility.md](../dialects/compatibility/README.md) and [compatibility-notes.md](../dialects/compatibility-notes/README.md); each section here is linked from the paragraph it belongs to.

- [Search records: Micro Focus](micro-focus.md)

<a id="hitachi-functions"></a>

## Hitachi: 標準仕様編 and the names of functions

"COBOL2002 言語 標準仕様編" was not found, and no manual names a function besides those listed. Conclusion: [compatibility.md](../dialects/compatibility/execution.md#executing-programs), the functions of `HITACHI`.

Searched for 標準仕様編 (2026-12-17):

- PDFs of 3021-3-604 (editions -00 to -70), 3020-3-D44 (editions A0 to Z0 and 10 to 60) and 4010-1J-804 (-10 to -30) on itpfdoc.hitachi.co.jp, none there.
- The pages of the ユーザーズガイド (3020-3-D62) and 使用の手引 (3000-3-D08, 3021-3-602-30 and -40) on functions.
- NDL Search, which has only "COBOL2002解説", and CiNii Books, which has nothing.

Searched again for the names of functions (2026-12-18):

- 使用の手引 手引編 3021-3-602-50.
- The HTML manuals on itpfdoc.hitachi.co.jp, 使用の手引 操作編 (3021-3-603-40), 操作ガイド (3021-3-601-60) and Cosminexus連携機能ガイド (3021-3-606-50), all their pages.
- HTML editions of 3021-3-604 (-00 to -80) and 3020-3-D44, none there.
- The page of Hitachi on the ISO standards (`function_iso.html`), which names only `TRIM` of 2014.
- They name no function besides these.

Searched once more (2026-12-18):

- The earlier editions of 拡張仕様編 here (3020-3-D45-Q0, for 01-02 to 03-05, and 3021-3-605-40 and -50) and 使用の手引 3021-3-602-30, all their text: no other name (`NCHARPOS` in 25.5.5 is a data item).

<a id="hitachi-data-in-files"></a>

## Hitachi COBOL2002: signed numbers, DISPLAY and variable records

The byte of a negative number is settled, the output of `DISPLAY` is not, and the record of a variable sequential file is settled except for the points listed.

Negative USAGE DISPLAY without SEPARATE: the zone of the digit with the sign is 7, so -0 to -9 are X'70' to X'79' (`p` to `y`); positive numbers have zone 3. No page of a COBOL2002 manual says it; two other manuals of Hitachi do, for data of COBOL:

- ソートマージ 3020-3-N73-B0, 3.2 (page 101, NTSO0086): 外部10進数, sign in the last byte, and 左符号付き外部10進数, sign in the first: "符号は，0x3（正）または0x7（負）のどちらかの数値を指定します". Table 14-5 (14.1.1 (31), NTSO0442) lists p (0x70) to y (0x79) under `ASCII-1`, the default. 3.1 (page 94, NTSO0085): the files are those "COBOL85またはCOBOL2002で作成した". `ASCII-2` (`}`, `J` to `R`) and `EBCDIK` have to be asked for.
- Cosminexus V9 サービスプラットフォーム 開発ガイド 基本開発編, 4.4.1 (EY430072): "文字コードがJIS8の場合，正符号は0x3，負符号は0x7で表します", with the example 0x31323374 = -1234. 4.5.2, table 4-7 (EY430082) gives this type to the 外部10進形式 of COBOL85.
- 使用の手引 手引編 3021-3-602-50, table 36-4 (page 994): +123 is 313233, which agrees; it has no negative example.
- Hint only, no manual: the open tool lets2009/coboloupe, made for files of COBOL2002, reads zones 3 and 7 and writes 0x70 for a negative digit.

Variable sequential file ("COBOL2002 が独自に定める形式"):

- 使用の手引 手引編 3021-3-602-50, 8.4.6 (page 204), on output for XMAP3, which has neither: "ファイルの先頭のヘッダレコード（128 バイト）と各レコード先頭のレコード長領域（4 バイト）が付加されません". So other variable files have a header record of 128 bytes and 4 bytes with the length before each record. The same words are in 3021-3-600-50 and 4010-1J-800.
- ソートマージ 3020-3-N73-B0, 5.5.4 (page 182, NTSO0133): "各レコードの先頭にレコード長を2進数で格納したレコードヘッダを持ちます", in the byte order of the platform: little-endian on Linux and Windows, big-endian on AIX and HP-UX (5.5.5, NTSO0134). 5.8.14 (page 267, NTSO0171): "レコードの前の4バイト領域(RDW)"; minimum and maximum record length do not count it.
- 使用の手引 手引編, `-BigEndian` (page 825): variable files of another byte order are excluded.
- 操作ガイド 3021-3-601, 17.3.4 (OPR20418, OPR20543): the file holds its organization, COBOL system name, version, date and time of creation, greatest and least record length. The example, a variable relative file with 0 as its greatest slot, has 128 bytes. ソートマージ 3.3.3 (NTSO0090): a variable file without records is not empty.
- Not told: the places of these values within the 128 bytes; whether the number in the 4 bytes counts the 4 bytes; whether records are padded.
- Hint only: a question of 2002 (okwave.jp/qa/q235972.html, UNIX, vendor not named) shows a variable file which begins with `COBOL85020315020304`, a name with what looks like date and time.

`DISPLAY` of a signed USAGE DISPLAY, COMP or COMP-3 item: no result. The rule is in 10.8.12 of the 標準仕様編, which is not to be had ([above](#hitachi-functions)). What touches it:

- 拡張仕様編 3021-3-605-60: COMP-X (page 541) and addresses (15.4.1 (3), page 313) are converted to external decimal with LEADING SEPARATE; floating-point has its own form (page 117). Of the other numbers nothing is said, also not in 21.9.7 (page 407).
- 使用の手引 手引編, 32.5.14 (6), `-MinusZero`: a negative zero can give another result "DISPLAY文で表示したり", so the sign is visible in some form; the form is not shown.
- Page 674 there prints "B = +200000000000000" for an item without a sign, and 操作ガイド, `-DigitsTrunc` (OPR20090), gives "+23" and "+123" as results for COMP; neither shows the statement that printed it.

Searched on 2026-12-30:

- By words in the whole text: 拡張仕様編 3021-3-605-60, 使用の手引 手引編 3021-3-602-50, ソートマージ 3020-3-N73-B0 (NTSO0001 to NTSO0640, 574 pages) and 操作ガイド 3021-3-601-60 (OPR20001 to OPR20640, 606 pages), with their examples; single pages of ソートマージ 3020-3-N73-70, Cosminexus連携機能ガイド 3020-3-D90-M0, HiRDB コマンドリファレンス, PRINT DATA EXCHANGE 3020-3-P02-O0 (its variable format is that of print data) and 付録B.1 of 3020-3-D45-Q0 (VOS3 COBOL85 against COBOL2002: only national items).
- Earlier, by words: 3021-3-600-50, 4010-1J-800, 4010-1J-802, 4010-1J-805, messages 3021-3-609-A0; Yahoo! JAPAN and Bing.
- Of Hitachi's site: the FAQ on migration, the PDF on Shift_JIS for Linux and the PDF for new employees; no output of a signed number.
- COBOLコンソーシアム, "COBOLの10進数データについて" and "誤りがあるプログラムの動作": not about Hitachi.
- WebSearch in Japanese, English and Chinese: external decimal with zone 7, HiRDB `pdload`, SORT EE, variable records and their header, converters (HULFT, DataSpider, Waha, F*TRAN, JP1), `DISPLAY` with output, differences between Fujitsu and Hitachi, VOS3 COBOL85 language manuals, samples of HiRDB and the Java call guide. GitHub: "COBOL2002" and "日立 COBOL".
- Not asked: Google and the other engines with a browser, which was not available.

<a id="hitachi-opentp1"></a>

## Hitachi: the CALL interface of OpenTP1

**Found on 2026-12-21.** The COBOL reference of OpenTP1 Version 7 and its protocol manual for TCP/IP describe every call; nothing needed was missing. Conclusion: [input.md](../using/input/README.md#opentp1).

- `reference/hitachi/` had no OpenTP1 manual, only the COBOL2002 language and user's guides.
- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編, 3000-3-D55-A0 (April 2024, TP1/Server Base 07-60): HTML pages PCBL0001 to PCBL0216 under https://itpfdoc.hitachi.co.jp/manuals/3000/30003D55A0/, PDF `A03D55A0.PDF` there, saved locally as `reference/hitachi/3000-3-d55-a0.pdf` (SHA-256 89d458db0a52a0ea8df45f7d03876f7cf85890433d18dbd2b3209e0b562c58d5).
- Earlier editions on the same site: 3000-3-D55-90 (July 2023, `30003D5590/A03D5590.PDF`), 3000-3-D55-50 (`30003D5550/c3D5550.PDF`), and the English 3000-3-D55-30(E) of 2010 (`30003D5530e/PCBL0001.HTM`). The latest Japanese edition is cited.
- The COBOL reference sends the formats of `CBLDCMCF` `SEND`, `REPLY`, `SENDRECV`, `SENDSYNC`, `RECVSYNC` and `RESEND` to the protocol manuals (PCBL0088). Found: OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編, 3000-3-D70-50 (April 2024), HTML TCPI0001 to TCPI0217 under https://itpfdoc.hitachi.co.jp/manuals/3000/30003D7050/, PDF `A03D7050.PDF`, saved locally as `reference/hitachi/3000-3-d70-50.pdf` (SHA-256 e5f56a08144f69a45bd916540ef7e9ebae1494683a53612d17628472c954cbec). An AIX edition is `30003D7020/c3D7020.PDF`.
- Not fetched, as only programs of those protocols need them: the protocol manuals for OSI TP and the other protocols, and OpenTP1 システム定義, which has the syntax of the user service definition (the description will name the program of each service instead).

<a id="hitachi-opentp1-chain"></a>

## Hitachi OpenTP1: CHAIN of Micro Focus in its process

**Not settled.** No page tells what `CHAIN` does with an open RPC, a transaction or the files of the process, so a run with `[opentp1]` refuses it before it starts.

- The OpenTP1 manuals in `reference/hitachi` (3000-3-D50 to 3000-3-D55 and 3000-3-D70): the statement `CHAIN` is not in them.
- HRLHLHPDF806 (`CHAIN`) tells of the chained program and of `USING`; no page in `reference/micro-focus` names OpenTP1.

<a id="hitachi-opentp1-points"></a>

## Hitachi OpenTP1: rules without a status code (T0589, 2026-12-26)

**Not settled.** The pages state rules for the program and give no status code for breaking them. Nothing found says what OpenTP1 then does. They are the points `UTP001` to `UTP005` ([Registered points](../unspecified-behaviour.md#registered-points)).

- The COBOL reference 3000-3-D55-A0:
  - `UTP001`: `CBLDCRPC('OPEN    ')` comes before every other program, once a process (PCBL0124). `CALL` (00302, PCBL0114) and `CBLDCLOG` (01901, PCBL0073) have a code for an `OPEN` which was not called, not for one which failed; the pages of `CBLDCTRN`, `CBLDCLCK` and `CBLDCADM` do not. After a failed `OPEN` the program still calls `CLOSE` (PCBL0115).
  - `UTP002`: after `CLOSE` the programs cannot be used and `OPEN` cannot be called (PCBL0115).
  - `UTP003`: a UAP which starts a transaction has the transaction attribute (PCBL0139). 00905 names a wrong context and the journal-less mode, not the missing attribute. システム定義 says of `atomic_update=N` that the functions of the transaction service cannot be used (DEFI0138 of 3000-3-D52-D0), not what they return.
  - `UTP004`: each page gives one form of `USING`; no page tells of another number of parameters.
  - `UTP005`: the digits of the data names are not to be changed, or the program may not work, "正常に動作しないことがあります" (PCBL0027).
- The edition 3000-3-D55-B0 (copyright 2026) on the same site: the pages PCBL0027, 0034, 0069 to 0071, 0073, 0114, 0115, 0124, 0139, 0140 and 0142 have the same text.
- プログラム作成リファレンス C言語編 3000-3-D54-A0: `dc_rpc_close` (PRGC0125) and `dc_rpc_open` (PRGC0135) state the same rules, with no return value for breaking them. The English edition 3000-3-D54-30(E): PRGC0135 and `dc_trn_begin` (PRGC0153), the same.
- プログラム作成の手引 3000-3-D51-A0, pages PROG0020 to PROG0120: the transaction attribute (PROG0061) and the report of the start (PROG0069) are asked for, without what happens otherwise. PROG0043, 2.1.11 (1)(b), tells how chained RPC ends, which 00367 of PCBL0114 needs.
- 解説 3000-3-D50-D0, pages DESC0040 to DESC0070: DESC0051 asks for the attribute; nothing more.
- システム定義: `atomic_update` is set for a service group (DEFI0138 of 3000-3-D52-D0), and `Y` where nothing sets it (DEFI0133 of 3000-3-D52-C0).

Web searches, 2026-12-26:

- Yahoo! JAPAN, in Japanese, English and Chinese: "OpenTP1 CBLDCRPC OPEN 呼び出す前 CBLDCTRN BEGIN エラー", "OpenTP1 dc_trn_begin atomic_update N トランザクション属性でない UAP エラーリターン", "OpenTP1 Programming Reference COBOL CBLDCRPC \"number of digits\" data name CBLDCTRN transaction attribute", "OpenTP1 COBOL 日立 事务 CBLDCRPC 调用 错误". The hits are the pages above and copies of Hitachi manuals as PDFs on tmphero.org: the COBOL reference 3000-3-D55-60 and the C reference 3000-3-D54-60, older editions with the same rules, and 使用の手引 Windows編 3000-3-D64-20, whose text layer cannot be read, so it was not searched.
- Google: `/sorry/` with HTTP 429. DuckDuckGo: a captcha. Neither was bypassed.
- Bing: results which have nothing to do with the query.

<a id="hitachi-opentp1-spp-points"></a>

## Hitachi OpenTP1: service programs of an SPP (T0607, 2026-12-26)

**Not settled.** What a service program does against its page, or what the page does not tell of it, has no result in any page found. These are the points `UTP006` to `UTP011` ([Registered points](../unspecified-behaviour.md#registered-points)).

- The COBOL reference 3000-3-D55-A0 and -B0 (the same text):
  - `UTP006`: statements which leave the processing of the program are not to be used, and what the UAP then does is not guaranteed (PCBL0030). Among the causes for which `MAINLOOP` does not come back and the process ends, PCBL0129 names such a statement; what the client gets it does not say. The codes for a server which ended abnormally (00307, 00314, 00378; PCBL0114, (3) and (7)) do not settle it: no page says that the process ends abnormally at such a statement, only that its operation is not guaranteed.
  - `UTP007`: `OPEN`, `COMPLETE`, `MAINLOOP` and `CLOSE` cannot be called from a service program (PCBL0030). Their pages (PCBL0124, 0034, 0129, 0115) have no status code for it.
  - `UTP008`: PCBL0030 gives one form, with four data areas, and tells of no other.
  - `UTP009`: using the input beyond its length is not guaranteed, and the process may end; the length of the answer is to be at most that of the client; C and D cannot be used for RPC without an answer (PCBL0030). No page says what happens otherwise: the process may end abnormally, which gives the client the codes of PCBL0114, (3), or go on with what is there. A length above that of the client, with nothing written there, has a status code for the client (00309, 00326; PCBL0114) and is executed.
  - `UTP010`: no page says what the area for the answer has when the service program gets it.
  - `UTP011`: a service program which makes a transaction of its own calls `BEGIN` and a program that ends it (PCBL0030). No page says what a transaction becomes which is left open there, or of `MAINLOOP` in a transaction (PCBL0129, PCBL0139 to PCBL0145).
- A service program which ends abnormally has its codes for the client, so it is no point: 00307, 00314 with an unlimited `watch_time` (PCBL0114, (3)), 00378 with `rpc_extend_function` 00000001 (PCBL0114, (7)), and for RPC without an answer nothing which the client sees. The run ends there instead and names the position of the failure, as a failure of a COBOL program ends a run.
- C言語編 3000-3-D54-A0 and -B0: PRGC0029 (service functions) says of `dc_rpc_open`, `dc_rpc_close`, `dc_rpc_mainloop` and `exit()` that the operation is not guaranteed, and the rest as PCBL0030; PRGC0134 as PCBL0129. PRGC0153 and PRGC0248: nothing more.
- プログラム作成の手引 3000-3-D51-A0: PROG0014, 0034, 0036, 0037, 0043, 0044, 0051, 0059 to 0063, 0066, 0069 and 0112. They tell which services share a process (PROG0043, 0044, 0062, 0063), nothing on the points.
- システム定義 3000-3-D52-C0, -D0 and -E0 (January 2026): `parallel_count` is 1 where nothing sets it (DEFI0133), and a service name is one entry point (DEFI0138); the same in the three. DEFI0080 and DEFI0121: nothing.

Web searches, 2026-12-26:

- Yahoo! JAPAN, in Japanese, English and Chinese: "OpenTP1 SPP サービスプログラム STOP RUN 動作 保証しません", "OpenTP1 サービスプログラム 同期点 取得しないで リターン CBLDCTRN BEGIN", "OpenTP1 サービス関数 out_len 応答格納領域 初期値 超えて書き込み", "OpenTP1 CBLDCRSV MAINLOOP transaction service program EXIT PROGRAM", "OpenTP1 dc_rpc_mainloop service function exit dc_trn_begin without commit return", "OpenTP1 日立 服务程序 CBLDCRSV MAINLOOP 事务 未提交 返回". The hits are the pages above, older editions as PDFs on tmphero.org and manualzz.com, and the index of the FAQ of Hitachi, which has nothing on it.
- Google: only a page which asks for JavaScript. DuckDuckGo: a captcha, not bypassed.
- Bing: results which have nothing to do with the query.

<a id="hitachi-opentp1-file-points"></a>

## Hitachi OpenTP1: DAM files and TAM tables (T0609, 2026-12-26)

**Not settled.** The pages of `CBLDCDAM` and `CBLDCTAM` and the guide tell the locks, the order of the calls and the status codes, but not the cases below. These are the points between `UTP012` and `UTP023` ([Registered points](../unspecified-behaviour.md#registered-points)).

- The COBOL reference 3000-3-D55-A0 and -B0 (the same text), PCBL0038 to PCBL0048 and PCBL0132 to PCBL0137:
  - `UTP012`, `UTP013`: the pages say which values are to be set; no status code is for a file name which does not go with the descriptor, nor for the other values.
  - `UTP019`: each page has two sets of request codes, for records up to 32767 bytes and above, and no status code for the wrong one.
- プログラム作成の手引 3000-3-D51-A0:
  - `UTP017`: a READ without a lock can read a block which is being updated, "depending on the state of the transaction" (PCBL0043, PROG0146).
  - `UTP020`: the place of a deleted record is not free before the commit in a table without table locks (PROG0156); of tables with them nothing is said (PROG0155).
  - `UTP021`: every RPC of the global transaction has to be synchronous (PROG0151).
  - `UTP022`: `U-ROLL` of a branch other than the root leaves it in the transaction (PCBL0145); of its locks and of what it changed nothing is said.
- システム定義 3000-3-D52-E0, DEFI0104: `dam_update_block` is the sum of the blocks read for update and written, with an example of different blocks (table 3-9). It does not say whether the same block counts twice (`UTP015`). With `dam_ex_refer_read=stay` the blocks read for reference with a lock count too; the run is as with the default `none`.
- 解説 3000-3-D50-D0, 4.4.2 (DESC0135), and 運用と操作 3000-3-D53-C0, `tamcre` (OPER0586): a hash table is ordered by a function of OpenTP1, of which there are two, and records of the same hash are in a list; a tree is by "greater and smaller" keys. The functions (`UTP018`) and whether bytes are signed (`UTP023`) are not told.
- C言語編 3000-3-D54-B0, the `dc_dam_` and `dc_tam_` functions: nothing more.

**Settled by the pages:**

- STAT with H, I, J or K which is not spaces gives 01612 (`UTP014`, retired). PCBL0046 has the code for "OpenTP1から値が返されるデータ名に設定した値が間違っているか，空白が設定されていません": a wrong value and the lack of spaces have the same code. F and G are numbers and are not looked at.
- REWT after READ for update and then for reference gives 01605, and WRIT is possible (`UTP016`, retired). Tables 4-1 and 4-3 (PROG0143, PROG0147) go by "前回呼び出した関数", the last call for the block, and have rows for READ for reference with a lock and without.
- FNXR, FNXU, VNXR and VNXU for a tree table give 01729. PCBL0134 contradicts itself here:
  - its table 2-3 has an error for the NEXT search of a tree, but its list of request codes has "（ハッシュ，ツリー）" for them;
  - the guide has the NEXT search for hash tables only (PROG0153), and so has the C reference 3000-3-D54-A0, "DCTAM_NEXTSRC…（ハッシュ）" of `dc_tam_read`. The table is followed.

Web searches, 2026-12-26:

- Yahoo! JAPAN, in Japanese, English and Chinese: "OpenTP1 TAM ハッシュ形式 先頭検索 NEXT検索 レコードの順序", "OpenTP1 dam_update_block 01648 01613 ブロック数", "OpenTP1 CBLDCDAM READ 更新目的 参照目的 REWT 01605", "OpenTP1 CBLDCDAM STAT 01612 空白", "OpenTP1 CBLDCTAM 01763 空きレコード 削除 コミット", "OpenTP1 トランザクションブランチ U-ROLL DAM 排他 解放", "OpenTP1 TAM 非応答型RPC 保証", "OpenTP1 TAM ツリー形式 キー値 大小 比較 符号", "OpenTP1 dc_tam_read hash next search order of records", "OpenTP1 TAM 表 哈希 记录 顺序". The hits are the pages above, their older editions (3000-3-D51-50, 3000-3-D52-B0, 3000-3-D55-50 and -80), which were opened and say the same, and PDFs of old editions on tmphero.org.
- Bing: "OpenTP1 CBLDCTAM FNXR NEXT検索 ハッシュ形式 順序". Overviews of the product, nothing on the points.
- Google: a captcha (status 429). DuckDuckGo: a captcha. Neither was bypassed.

<a id="hitachi-opentp1-xatmi-points"></a>

## Hitachi OpenTP1: XATMI and TX

**Not settled.** The pages of XATMI and TX forbid some calls without a status for them, and leave some answers open. These are the points `UTP024` to `UTP029` and `UTP032` to `UTP034` ([Registered points](../unspecified-behaviour.md#registered-points)).

- The COBOL reference 3000-3-D55-A0 and -B0, PCBL0017, PCBL0163 to PCBL0188, PCBL0206, PCBL0207 and PCBL0215:
  - `UTP024`: seven pages of TX say that they cannot be used together with `CBLDCTRN`; those of `TXCLOSE` and `TXINFORM` do not. The guide forbids it for the calls of TX as a whole (below). No status is for it.
  - `UTP025`: table 4-2 does not allow `TXOPEN` in a transaction (PCBL0163), but its page lets it be repeated (PCBL0184). Nor does the table allow it in an MHP, and the page has no status for a wrong context.
  - `UTP032`: table 4-2 allows `TXBEGIN` in an MHP outside a transaction (PCBL0163), and the page of `TXBEGIN` says that an MHP cannot call it (PCBL0180).
  - `UTP033`: TRANSACTION-STATE is the state of the current transaction (PCBL0183). `TXROLLBACK` in a branch marks that branch, and does not ask the root branch for the rollback by RPC (PCBL0185); U-ROLL marks the process which calls it (PCBL0145). What another branch gets from `TXINFORM` then is not said, and the example of `TXINFORM` only displays the state.
  - `UTP034`: the pages of the calls and the tables have no SPP below an MHP. `BEGIN` is for an SPP outside a transaction, and `U-ROLL` "can be called from any transaction branch of the global transaction" (PCBL0139, PCBL0145). Table 4-2 allows `TXBEGIN` in an SPP outside a transaction (PCBL0163). It has no place for `TXROLLBACK` in a branch other than the root, which the page of `TXROLLBACK` allows (PCBL0185).
  - `UTP026`: `LEN` 0 is not to be set for X_OCTET (PCBL0168, PCBL0174), and a service with `void` can be called so (PCBL0017).
  - `UTP027`: appendix A.3 lists `TPSVCSTART` and `TPRETURN` for service programs of `CBLDCRPC` too (PCBL0215); by table 4-2 `TPRETURN` is for service programs of XATMI only.
  - `UTP028`: `TPRETURN` is not to be called in a program which the service program calls (PCBL0174).
  - `UTP029`: `TPEOTYPE` is for an answer of another type; an answer without data has none, and with `TPFAIL` another status is due (PCBL0168).
- プログラム作成の手引 3000-3-D51-A0: the calls of transaction control of OpenTP1 and those of TX are not to be used together, only one of the two (5.2.3, PROG0197; `UTP024`), where table 5-6 has all nine as calls of TX. The operation of any processing after `tpreturn()` is not guaranteed (5.1.7, PROG0192; `UTP028`). UAPs which `dc_rpc_call` calls can call `tpcall()` (PROG0190).
  - `UTP032`: the list of the calls allows `tx_begin` in an MHP outside a transaction (PROG0024); table 5-7 allows no call of TX in an MHP (PROG0195), and an MHP cannot control a transaction with calls (PROG0059, PROG0112).
  - `UTP033`: the root branch is told that a branch can only roll back (PROG0060). Nothing is said of the other branches.
  - `UTP034`: a contradiction. An SPP whose service an MHP requests with `dc_rpc_call` cannot call the functions which control a transaction (2.3.1, PROG0059; 3.7.1, PROG0112), and one is to make sure that it does not. What a call gives then is not said, nor whether the rule holds for an SPP which that SPP calls. In 3.7.1 it follows the rule for the service functions of an MHP; the main function of an MHP can begin a transaction and take synchronisation points between `dc_rpc_open` and `dc_mcf_mainloop` and between that and `dc_rpc_close` (3.7.1 (5), PROG0112, p. 213 of the PDF), so an SPP which the main function calls is not meant. PROG0059 explains the calls as those which begin a transaction or take a synchronisation point.
- システム定義 3000-3-D52-E0 and -D0: service functions of a server with `server_type` "betran" cannot use the functions of XATMI (DEFI0138).
- C言語編 3000-3-D54-B0, `tpcall` (PRGC0174), `tpacall` (PRGC0171), `tpreturn` (PRGC0182), `tpsend` (PRGC0183) and `tx_open`: the same rules, and no result for breaking them. The English COBOL reference 3000-3-D55-30(E): the same rule for `LEN`.
- X/Open: The TX Specification (C504), whose table 7-1 allows `tx_open` in a transaction, and The XATMI Specification (C506), on pubs.opengroup.org (9694999599 and 9694999399): the wording which the pages translate, and no answer to these points. They are not in `reference/`.

**Settled, where the pages disagree:**

- The calls of TX and `TPCALL` in an MHP. Table 4-2 has no place for them, but for `TXBEGIN` (PCBL0163), and gives no status. The page of each has TX-PROTOCOL-ERROR for a call in a wrong context (PCBL0180 to PCBL0188, not `TXOPEN`), and `TPCALL` has TPEPROTO (PCBL0168). Chapter 7 of the TX Specification has TX_PROTOCOL_ERROR for every call which the state does not allow.
- The transaction attribute. Note 4 of table 4-2 asks for `atomic_update=Y` in a UAP which calls `TXBEGIN`, `TXCOMMIT`, `TXROLLBACK` or a call which sets something (PCBL0163). The guide says that a transaction can be started whatever `atomic_update` is, if `TXOPEN` was called (5.2.2, PROG0196). The guide is followed, as it tells the case with `TXOPEN` and without it apart.
- A type which the service does not take, with `TPNOTRAN`. Note 4 of `TPCALL` makes the transaction only roll back, without an exception (PCBL0168). The text of `TPNOTRAN` leaves the transaction alone when a service which was started fails; here none is started. So the note is followed.
- `trn_expiration_time` has to be another value than 0 for XATMI (5.1.5, PROG0190), though the operand can be 0. The description cannot have 0 with `xatmi-services`.

Web searches, 2026-12-27:

- Yahoo! JAPAN: "OpenTP1 tx_open トランザクション内 dc_trn_begin 併用 エラー", "OpenTP1 CBLDCTRN TXBEGIN 併用できません 動作", "OpenTP1 tpcall X_OCTET 長さ 0 TPEINVAL", "OpenTP1 TPRETURN サブプログラム 呼び出し TPSVCSTART betran", "OpenTP1 tpreturn 後の処理 保証しません サービス関数 xatmi_cbl", "OpenTP1 tpcall TPNOCHANGE TPEOTYPE 応答 データ部なし", "OpenTP1 XATMI COBOL TPCALL TPRETURN TPSVCSTART example", "XATMI tpcall TPNOCHANGE NULL reply TPEOTYPE", "OpenTP1 tx_open tx_begin dc_trn_begin 日立 事务 混用 错误".
- Google, DuckDuckGo and Bing: "OpenTP1 XATMI tpreturn TPSVCSTART betran server_type".
- The hits are the pages above, their older editions as PDFs on tmphero.org, manualzz.com and scribd.com, and pages of other products (Tuxedo, Enduro/X, Fuxedo). None settles a point.

Web searches, 2026-12-29, for TX in an MHP and the state in another branch:

- Yahoo! JAPAN: "OpenTP1 TXINFORM TRANSACTION-STATE TX-ROLLBACK-ONLY トランザクションブランチ", "OpenTP1 tx_info transaction_state rollback_only 非ルートブランチ", "OpenTP1 MHP TXBEGIN TX-PROTOCOL-ERROR", "OpenTP1 MHP tx_rollback 呼び出せません TX_PROTOCOL_ERROR", "tx_info transaction_state TX_ROLLBACK_ONLY subordinate branch new branch global transaction", "OpenTP1 tx_info 事务分支 回滚 状态 TX_ROLLBACK_ONLY". Bing gave nothing usable, DuckDuckGo a captcha, which was not bypassed. Google was not asked.
- Opened: the pages above and their older editions, `tx_info` of the C reference (PRGC0193), and the commands which show transactions (OPER0356). None settles a point.

Web searches, 2026-12-29, for transaction control in an SPP below an MHP:

- Yahoo! JAPAN: "OpenTP1 MHP SPP サービス要求 トランザクション制御 関数 呼び出せません", "OpenTP1 MHP から呼び出された SPP CBLDCTRN U-ROLL ロールバック", "OpenTP1 MHP dc_rpc_call SPP dc_trn_begin エラー リターン".
- Opened: PROG0059 and PROG0112, 3000-3-D51-50 (PROG0101), which has the same sentence, and PROG0114, 3000-3-D51-80 (PROG0026), 3000-3-D54-50 (PRGC0028) and 3000-3-D54-B0 (PRGC0029, PRGC0122), which say nothing of it. No page gives a result for the call.

<a id="hitachi-opentp1-mcf-points"></a>

## Hitachi OpenTP1: CBLDCMCF on TP1/NET/TCP/IP

**Not settled.** Some pages of `CBLDCMCF` on TCP/IP ask the program for data values and give no status code for others, and the order of `OPEN`, `MAINLOOP` and `CLOSE` has no code; `PCBL0030` and `PCBL0031` forbid some calls in service programs with no code for it. These are the points `UTP006`, `UTP007`, `UTP008`, `UTP030` and `UTP031` ([Registered points](../unspecified-behaviour.md#registered-points)).

- The COBOL reference 3000-3-D55-A0 and -B0, PCBL0031, PCBL0077, PCBL0078, PCBL0081, PCBL0082, PCBL0096 and PCBL0097:
  - `UTP030`: `CBLDCMCF('CLOSE   ')` is called once by the main program after `OPEN` (PCBL0077), `MAINLOOP` once (PCBL0081), and `OPEN` once (PCBL0082). No status code is given for another order or a second call.
  - `UTP031`: data name C of `CLOSE` is 0 (PCBL0077) and of `COMMIT` LOW-VALUE (PCBL0078), and data name M7 of `TEMPGET` and `TEMPPUT` is `'1'` or `'2'` (PCBL0096, PCBL0097); the status tables of these pages name other data names and give no code for these. The other data names which RECEIVE, SEND, REPLY, TEMPGET and TEMPPUT ask to be spaces or 0 (TCPI0069, TCPI0071, TCPI0073), and G of TEMPPUT, are `UTP031` too.
  - `PROG0112` (2): the service function of an MHP cannot call the functions of transaction control (CBLDCTRN); no status code is for breaking it, and it is `UTP007`.
- `PCBL0031`: an MHP service program has no data areas and cannot call `CBLDCRPC` OPEN or CLOSE, `CBLDCADM` COMPLETE, `CBLDCRSV` MAINLOOP or `CBLDCMCF` OPEN, CLOSE or MAINLOOP (`UTP006`, `UTP007`, `UTP008`); no status code is for breaking it, and the page tells of no parameters.
- TP1/NET/TCP/IP 3000-3-D70-50, TCPI0068 to TCPI0086: the forms of the calls, with their status codes; none is for the rules above.
- Web searches, 2026-12-28:
  - Yahoo! JAPAN: "OpenTP1 CBLDCMCF MAINLOOP 2回以上 エラー", "OpenTP1 CBLDCMCF CLOSE データ名C", "OpenTP1 CBLDCMCF TEMPGET M7". The results are the pages above on itpfdoc.hitachi.co.jp, which do not state another code; no other source answers.

<a id="invalid-zoned-search-terms"></a>

## IBM and Micro Focus: numbers whose characters are not digits

The search terms with which the web was searched on 2026-12-17 for what IBM and Micro Focus do with such numbers. What was found: [compatibility.md](../dialects/compatibility/execution.md#numbers-whose-characters-are-not-digits).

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

## IBM: the rest of the record area after READ

No IBM manual or support page says what the bytes of the record area hold after `READ` gives a record shorter than the area. Every one that speaks calls them undefined, from OS/VS COBOL of 1983 to Enterprise COBOL 6.4, so `run.files.rest-of-area = "undefined"` stays. Searched on 2026-12-22 (T0107).

Decision: programs which use these bytes stay refused. The user decided so on 2026-12-22, after the wider search and the check of the 14 NIST programs below, none of which lets the bytes decide a PASS or FAIL.

- ANSI X3.23-1985, READ general rule 13 (p. VII-47).
- ISO/IEC FCD 1989:2001, B.2 item 39 (p. 701), and ISO/IEC CD 1.2 1989:20xx (2009), A.2 item 42 (p. 728): explicitly undefined.

What the manuals say (the same sentence in each Language Reference, under READ):

| Manual | Page | Text |
| --- | --- | --- |
| IBM VS COBOL for OS/VS, GC26-3857-3 (1983) | p. 148 | "only those data items within the range of the current record are replaced; data items stored beyond that range are undefined" |
| COBOL for VSE/ESA 1.1 Language Reference, SC26-8073-02 | p. 295 | the same |
| COBOL for OS/390 & VM 2.2 Language Reference, SC26-9046-04 | p. 344 | the same |
| Enterprise COBOL 3.2, SC27-1408-01; 3.4, SC27-1408-03; 4.1, SC23-8528-00; 4.2, SC23-8528-01 | pp. 351, 402, 415, 424 | the same ("Multiple record processing") |
| Enterprise COBOL 5.2, 6.1, 6.2, 6.3 | pp. 404, 359, 379, 401 | the same, and "When a shorter record is read, the content of the remaining record area is undefined" |
| Enterprise COBOL 6.4, SC27-8713-03 | p. 426 | the same, with the example whose last 10 bytes are "?": "The "?" characters are undefined characters in input area" |
| Enterprise COBOL 6.4, SC27-8713-03 | p. 429, "READ statement notes" | "the portion of the record area that is to the right of the last valid character read is undefined"; after an unsuccessful READ "the contents of the associated record area ... are undefined" |
| COBOL/400 V3R0M5 Reference; ILE COBOL 7.3 Language Reference, SC09-2539-09 | pp. 328, 384 | the same as OS/VS COBOL |

Other IBM texts that agree:

- Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, "VLR" (p. 423): the same sentence; with VLR(STANDARD) a program "can add code to test for FS=04 to avoid accessing undefined data in a record".
- The same guide, "Optimizing buffer and device space" (p. 10): unless the file is EXTERNAL, in SAME RECORD AREA or compiled with AWO, "the data in the record area is not guaranteed to be accessible by the program (storage undefined)".
- Enterprise COBOL 6.4 Migration Guide, GC27-8715-03, "Variable length records - wrong length READ" (p. 204): quotes the 1985 standard ("the portion of the record area which is to the right of the last valid character read is undefined") and says VS COBOL II, COBOL/370 and COBOL for MVS & VM implemented this logic (status 04) unless certain APAR fixes were installed.
- Technote swg21242182, "ABEND0C4 When MOVING Fixed Area from FD After READ of Variable-Length Record" (Enterprise COBOL 3.4 to 4.2, COBOL for OS/390 & VM, COBOL for VSE/ESA): only the abstract is public; the rest needs an IBM login.
- Technote swg21515326, "Excess CPU Usage When Using READ ... INTO on Variable-Block (VB) QSAM Files": `READ ... INTO` moves the record read "from the file buffer to the work area. Then the remainder of the work area is padded with blanks". This is the INTO item, not the record area, and agrees with what Cobaltite does.
- Line-sequential files are the one exception, with spaces ("Reading records from line-sequential files", Programming Guide 6.4, chapter 11; already in the rules).

Searched without result:

- `reference/ibm`: all Language References and Programming Guides (4.2 to 6.4), the 6.4 Migration Guide, COBOL/400 and ILE COBOL: only "undefined".
- publibfp.dhe.ibm.com: `igy3lr10.pdf` (3.2), `igy3lr30.pdf` (3.4), `igy3lr40.pdf` (4.1), `igylr205.pdf`, `igypg205.pdf`, `igymg202.pdf` (COBOL for OS/390 & VM 2.2), all fetched (HTTP 200); public.dhe.ibm.com `s390/zos/vse/pdf3/manuals/sc268073.pdf` and `sc268072.pdf` (COBOL for VSE/ESA): only "undefined"; the guides say nothing of the rest of the area.
- bitsavers (mirrorservice.org) `pdf/ibm/370/OS_VS/cobol/`: GC26-3857-3 fetched; the folder has no VS COBOL II or COBOL for MVS & VM manual. `pdf/ibm/370/DOS_VS/cobol/` lists only DOS/VS COBOL books.
- VS COBOL II Application Programming Language Reference (GC26-4047) and COBOL for MVS & VM Language Reference (SC26-4769): not found on IBM servers or bitsavers; SC26-4769-04 exists only as a Scribd upload, which a program cannot fetch.
- IBM Support: APAR PH17873 (variable-length sort records in SAME RECORD AREA, shifted by 4 bytes) is about a defect, not the rest of the area. The "COBOL for OS/390 & VM documentation library" page gave the PDF links above.
- Wayback Machine: `web.archive.org/web/2012/http://www-01.ibm.com/support/docview.wss?uid=swg21242182` and the `www-1` host answered 404; the `www.ibm.com` one redirects to the IBM login page; the CDX search answered "Temporarily Offline".
- Web searches: "VS COBOL II" "Application Programming Language Reference" GC26-4047; "COBOL for MVS & VM" "Language Reference" SC26-4769; IBM Enterprise COBOL READ variable-length record shorter remaining bytes record area technote.

### Wider search (T0129)

Nothing outside the COBOL manuals defines these bytes either. The standard lists them as explicitly undefined, not implementor-defined, so IBM need not document them; QSAM and VSAM only move the record or point at it in the buffer; and none of the 14 CCVS85 programs which touch these bytes lets them decide a PASS or FAIL. `run.files.rest-of-area = "undefined"` stays (decision above). Searched on 2026-12-22 (T0129), in English, Japanese, German, French and Chinese.

The standard:

- ANSI X3.23-1985 (FIPS PUB 21-2), Sequential I-O, READ, general rule 13 (p. VII-47): "the portion of the record area which is to the right of the last valid character read is undefined" (the scan reads "to be right").
- The same standard, "Undefined Language Element List", item (14) (p. XVII-97): "The contents of any data items which lie beyond the range of the current data record are undefined at the completion of the execution of the READ statement." It points to READ general rule 6 (p. VII-45: several record descriptions share one area), not to rule 13; no item of the 1985 list cites rule 13. Section 1.6 (p. I-9): a program which allows such a situation "may nevertheless be a conforming program, although the resultant execution is not defined by Standard COBOL".
- ISO/IEC FCD 1989:2001, 14.10.29 READ, general rule 13 (p. 504), and B.2 "Undefined language element list", item 39 (p. 701), which cites general rule 13 directly. It is not in B.1, the implementor-defined list, which an implementor must document.
- ISO/IEC 1989:20xx CD 1.2 (2009, the draft of 2014), 14.9.29 READ, general rule 13 (p. 535), and A.2, item 42 (p. 728), which cites general rule 13 directly; not in A.1. Clause 3.4 (p. 7): "the resultant execution is not defined by standard COBOL".
- ISO/IEC 1989:2014 and 2023: only the samples (contents) are here; the published texts are sold by ISO.

CCVS85 itself: none of the 14 programs which use these bytes under the IBM rules lets them decide a PASS or FAIL. Each use is in an information test, a copy which is never compared, a move to a shorter item, or a `REWRITE` whose test takes either status. Checked on 2026-12-22 in `../koopa/testsuite/cobol85`; the numbers are lines of the `.CBL` files.

| Program | Do the bytes decide PASS/FAIL? | Lines |
| --- | --- | --- |
| SQ107A | No: information test. `IF SQ-VS7-RECNO` only chooses the remark "MAXIMUM RECORD SIZE WRITTEN" or "NO DEFINITE CONCLUSION POSSIBLE" | section 637–703; IF 649, 669, 691 |
| SQ218A | No: the same information section (`SQ-VS6-RECNO`). Section 0001 looks only at the first 120 bytes of short records (489–496) | 628–694; IF 640, 660, 682 |
| SQ219A | No: the same | 631–697; IF 643, 663, 685 |
| SQ220A | No: the same (`SQ-VS7-RECNO`) | 649–715; IF 661, 681, 703 |
| SQ221A | No: the same | 646–712; IF 658, 678, 700 |
| SQ222A | No: the same | 630–696; IF 642, 662, 684 |
| SQ223A | No: the same | 640–706; IF 652, 672, 694 |
| SQ224A | No: copied only. After each READ, `MOVE SQ-VS7R1-FIRST TO VAR-RECORD-18-2048` copies all 2048 characters. The test compares only `RECORD-LENGTH` with the count (490); the copy is overwritten by `READ ... INTO` (504) and never compared | 484–493, 504 |
| IX105A | No: information tests. After the short records KEY00010, KEY00100 and KEY00071, `IF REC-NUMBER-1B/2B/3B` only sets COMPUTED-A and SHORT-SW, remark "INFO ONLY-SEE PROGRAM"; SHORT-SW only chooses texts (579–581, 717–721, 860–864). The PASS tests read long records (574, 712, 802, 855) | 536–552, 676–692, 819–835 |
| RL106A | No: information tests. After the short records 10, 5, 6 and 2, `IF REC-NUMBER-4B/5B/6B` only sets COMPUTED-A to "FIXED LENGTH RECORDS". The PASS tests read the long records 7 and 12 (755, 804) | 570–587, 660–691, 769–791 |
| IX217A | No: copied only. `MOVE IX-VS1R1-F-G-240 TO FILE-RECORD-INFO (1)` after the short records 26–50 (200 characters) puts bytes 201–240 into ALTERNATE-KEY2 and fillers; the test compares only `XRECORD-NUMBER` (662, 672) | 655–675 |
| IX121A | No: written only. After five READs of records of 240 characters, `REWRITE IX-VS2R1-F-G-280` writes 280, of which 241–280 were never set. The test passes on status 00 or 44 (743–746), and nothing reads the file again | 734–756 |
| RL207A | No: moves to a shorter item. Records 1–10 have 120 characters (RL206A 407–418), and `MOVE RL-FD1R1-F-G-140 TO FILE-RECORD-INFO-P1-120 (1)` uses only those. The longer moves (701, 747, 793, 856, 919) read records at least as long; 948–1062 are not reached (947 jumps to CCVS-EXIT). Runs since the MOVE rule of [compatibility.md](../dialects/compatibility/README.md) | 444, 521, 657 |
| RL209A | No: a move to a shorter item. Records 1–250 have 120 characters; the test compares `XRECORD-NUMBER` (448). Runs since the MOVE rule | 438 |

So 12 programs stay refused, and RL207A and RL209A run.

Why SQ224A uses the rest of the area: it describes its record by one item of the largest size, `SQ-VS7R1-FIRST PIC X(2048)` (line 74), and reads by moving that whole item to its working copy, the mirror of the write at line 437. A `MOVE` takes all characters of its sending item, so for the first record, of 18 characters, it takes 2030 bytes which READ did not give.

What the information tests ask: whether the implementation writes the whole record area when a short record is written. SQ107A says so in its section ("THIS SECTION CHECKS IF THE ENTIRE RECORD AREA IS WRITTEN ON THE MASS STORAGE DEVICE WHEN A SHORT RECORD IS WRITTEN"); RL106A prints "FIXED LENGTH RECORDS" and IX105A "LONG RECORD CREATED" when the bytes are there. Either outcome is accepted.

- The CCVS85 User Guide, Version 2.0 (1986, NTIS PB89151310, 161 pages): the National Technical Reports Library gives only the abstract, no full text.

The data management under COBOL (z/OS DFSMS):

- z/OS 2.1 DFSMS Using Data Sets, SC23-6855-02, chapter 21, "Queued Access Method" (p. 348): "Move Mode. The system moves the record from a system input buffer to your work area"; "Locate Mode. The system does not move the record. Instead, the access method macro places the address of the next input or output buffer in register 1." On p. 352: "the record address returned from the most recent GET macro remains valid until you issue the next GET". Nothing on the bytes after a short record.
- z/OS 2.1 DFSMS Macro Instructions for Data Sets, SC23-6852-01, GENCB--RPL, AREA (p. 46): "a work area to and from which VSAM moves a data record" (OPTCD=MVE), or, with OPTCD=LOC, "the address of a data record within the I/O buffer". Nothing on the rest of the work area.
- Which mode COBOL uses: COBOL for OS/390 & VM 2.2 Programming Guide, SC26-9049-05 (p. 12), and Enterprise COBOL 4.2 Programming Guide (p. 13): "The APPLY-WRITE ONLY clause can cause input files to use a record area rather than process the data in the buffer." The 6.4 guide (p. 10, quoted above) says the same, and its SYSADATA symbol record has a "Locate mode" flag (Table 139, p. 935). So an input file is normally processed in the buffer. That the bytes after a short record are whatever the buffer holds there is our inference from the 6.4 guide's "storage undefined"; no manual says it, and no document describes the bytes.
- Enterprise COBOL 6.4 Performance Tuning Guide, SC27-9202-02 ("AWO", p. 16; "Using QSAM files", p. 57; "QSAM buffers"): speed and buffer location only.
- Enterprise COBOL 6.4 Programming Guide, "File-definition (FD) storage" (p. 592): FD storage "is allocated and available in its last-used state" on every program invocation. This is about invocations, not READ.

Language Environment:

- Enterprise COBOL 6.4 Programming Guide, "Location of data areas" (p. 41): for RENT programs the DATA option and the HEAP runtime option decide where FD record areas are allocated; location only.
- The LE STORAGE runtime option (z/OS LE Programming Reference, `ceea500/clstora.htm`, found by search; ibm.com/docs answers 403 to curl) sets heap storage when it is allocated or freed. Migration Guide 6.4 says it cannot initialise WORKING-STORAGE in some cases (spanned files). Neither text speaks of READ.

The same IBM manuals in other languages (IBM Docs 6.4, `rlpsreada.html` and `rlpsreade.html`, read with WebFetch; the PDFs `ibm.com/docs/{ja,de,fr,zh}/SS6SG3_6.4.0/pdf/lrmvs.pdf` answer 403):

- Japanese: "短いレコードが読み取られると、残りのレコード域の内容は未定義になります。" The Japanese PDFs say the same: Enterprise COBOL 6.1 言語解説書, SC43-3031-04 (publibfp `c4330314.pdf`), pp. 450, 451 and 454; Enterprise COBOL 3.1 言語解説書, SC88-9117-00 (`c8891170.pdf`), p. 372: "この範囲を超えて格納されているデータ項目は定義されていません。"
- German: "Datenelemente, die außerhalb dieses Bereichs gespeichert sind, sind nicht definiert."; "Das "?" Zeichen sind nicht definierte Zeichen im Eingabebereich."; READ notes: "der Teil des Satzbereichs, der sich rechts vom letzten gültigen gelesenen Zeichen befindet, nicht definiert".
- French: "la partie de la zone d'enregistrement située à droite du dernier caractère valide lu n'est pas définie."; "Le "?" sont des caractères non définis dans la zone de saisie."
- Chinese: "读取较短的记录时，未定义其余记录区域的内容。"; "如果读取的当前记录的长度小于 file-name-1的记录描述条目指定的最小大小，那么未定义上次读取的有效字符右边的记录区域部分。"

APARs and other IBM pages (all about defects or other subjects):

- APAR PI95094 (Enterprise COBOL 6.2, 2018): "Extraneous garbage characters are seen in the output after a READ INTO of a variable length file" when the INTO item is longer than the largest record: a compiler defect in the INTO padding, fixed; not the record area.
- APARs PH08300 and PH19230 (6.2, 6.3): a variable-length sort record in SAME RECORD AREA shifted by 4 bytes; PH60896 (6.4): RETURN of a varying sort file gives unexpected characters. Defects.
- APAR PI63286 (V5): references beyond a PIC X(1) linkage item; not files.
- IBM Ideas COBOLVUE-I-60: V5.1 gives status 04 for wrong-length reads; a compatibility switch was delivered in the September 2014 PTF of 5.1.1. Nothing on the content.
- COBOL Set for AIX Programming Guide, SC26-8423-03, and the Japanese COBOL for AIX 3.1 Programming Guide, SC88-5744-00: nothing.

Forums, only as leads:

- IBM-MAIN (listserv.ua.edu): the archive search needs a login.
- Broadcom knowledge article 53830 (Easytrieve, not IBM COBOL): buffers are not cleared, so a short record shows bytes of an earlier one. Another vendor's product: no evidence for IBM COBOL.
- tek-tips and community.ibm.com threads found by the searches: no IBM document cited.

Web searches: DFSMS Using Data Sets QSAM GET move mode locate mode "work area" variable-length record; Enterprise COBOL 言語解説書 READ ステートメント 短いレコード 残りのレコード域 未定義; "Mehrere Sätze verarbeiten" OR "Satzbereich" READ Enterprise COBOL "nicht definiert"; ibm.com/docs cobol-zos 6.4 "Multiple record processing" "undefined characters in input area"; IBM-MAIN COBOL READ variable length record short record "record area" garbage locate mode buffer; Language Environment STORAGE heap_alloc_value COBOL FD record area; "COBOL for AIX" OR "COBOL for Linux on x86" Language Reference READ "remaining record area"; "VS COBOL II" "Application Programming Guide" SC26-4045 (not found); CCVS85 "NO DEFINITE CONCLUSION POSSIBLE" user guide.

Downloaded to `reference/ibm/` (to be registered in the README and SHA256SUMS): `zos-2.1-dfsms-using-data-sets-sc23-6855-02.pdf` (publibfp `dgt3d402.pdf`), `zos-2.1-dfsms-macro-instructions-for-data-sets-sc23-6852-01.pdf` (publibz `dgt3d501.pdf`), `enterprise-cobol-6.1-language-reference-ja-sc43-3031-04.pdf`, `enterprise-cobol-3.1-language-reference-ja-sc88-9117-00.pdf`, `enterprise-cobol-6.4-performance-tuning-guide-sc27-9202-02.pdf` (`igy6tg40.pdf`), and `support/apar-PI95094.html`, `apar-PH19230.html`, `apar-PH08300.html`, `apar-PH60896.html`.

<a id="xml-json-registry"></a>

## XML and JSON: points of the registry

The XML pages of IBM do not tell which decimal point `XML GENERATE` writes with `DECIMAL-POINT IS COMMA`, so numbers with decimals stay refused (`UXJ010`). Conclusion: [unspecified-behaviour.md](../unspecified-behaviour.md#registered-points).

Searched (2026-12-24):

- Language Reference of Enterprise COBOL 6.4 (`reference/ibm/enterprise-cobol-6.4-language-reference.pdf`): `XML GENERATE`, with "Operation of XML GENERATE" (pp. 479-488), does not name the clause. `JSON GENERATE` says that the decimal point is a period "regardless of whether the DECIMAL-POINT IS COMMA clause is specified".
- Programming Guide of Enterprise COBOL 6.4: chapter 38, "Producing XML output" (pp. 663-676), names neither the clause nor a decimal comma.

The other points of the area rest on the searches already recorded: [the four open points of XML](micro-focus.md#mf-xml-four-points) and the sections "XML and JSON", "JSON of Micro Focus" and "XML of Micro Focus" of [compatibility.md](../dialects/compatibility/execution.md#xml-and-json).

- [Search records: Pro*COBOL, OpenESQL, COBSQL and T-SQL](sql.md)
- [Search records: PL/SQL](plsql.md)
- [Search records: CICS, IMS and IBM MQ](cics-mq.md)

<a id="nist-suite-and-copybooks-licence"></a>
## Licences: the NIST COBOL 85 test suite and the built-in copybooks

Searched on 2026-12-22 (ledger T0111). This is a record of what the sources say, not legal advice.

**The NIST COBOL 85 test suite (CCVS85, `newcob.val`) is not a work of the US Government, and no licence for it was found.** NIST names the National Computing Centre (UK) as its author, the programs themselves print "COPY - NOT FOR DISTRIBUTION", and nobody who distributes it states terms. So no program of the suite is in the repository. The tests read `NC215A.CBL` and `SQ101M.CBL` from the suite at test time, as GnuCOBOL and GCC do (`nist_programs_match_java` in `crates/cobaltite-cobol/tests/golden.rs`); `crates/cobaltite-cobol/tests/licence.rs` checks that none is in the test data.

- NIST, "COBOL Test Suites", `http://www.itl.nist.gov/div897/ctg/cobol_form.htm` (Wayback captures from 1997-06-16 to 2023-05-31): "The COBOL85 test suite is a product of the National Computing Centre, UK." The page gives no licence and no copyright statement. In 1997 it asked for a name, e-mail address and organisation before the download. From 1999 to 2023 it linked `newcob.val.Z` (4417 KB, 5/27/99) directly. On 2026-12-22 the page and `suites/newcob.val.Z` redirect to `https://www.nist.gov/itl`.
- 17 U.S.C. 101 and 105 (law.cornell.edu): "Copyright protection under this title is not available for any work of the United States Government". Such a work is one "prepared by an officer or employee of the United States Government as part of that person's official duties". The National Computing Centre was neither.
- NIST, "Copyright, Fair Use, and Licensing Statements for SRD, Data, Software, and Technical Series Publications" (updated 2026-11-05): "The software developed by NIST employees is not subject to copyright protection within the United States"; "Some works published by NIST may have been written by third parties and may be subject to copyright protection."
- NTIS record PB89151310, "COBOL 85 Compiler Validation System (CCVS 85) User Guide (Version 2.0)", 1986: the corporate authors are the National Computing Centre Ltd., Manchester, and the Office of Software Development and Information Technology, Falls Church (GSA). The suite itself was sold on tape as PB89-151260. The record gives no terms.
- The suite as GnuCOBOL mirrors it (`https://gnucobol.sourceforge.io/files/newcob.val.tar.gz`, `newcob.val` of 2016-04-22, header "CCVS85 VERSION 4.0 01 OCT 1992"):
  - The heading lines of the programs say "CCVS85 4.2 COPY - NOT FOR DISTRIBUTION" (three FILLERs of `CCVS-H-2A`), "FOR OFFICIAL USE ONLY" and "COPYRIGHT 1985" (some say "COPYRIGHT 1985,1986"). `NC215A.CBL` (lines 146 to 171) and `SQ101M.CBL` (lines 357 to 380) have the same lines.
  - The communication and debug programs say "CCVS74 NCC COPY, NOT FOR DISTRIBUTION.".
  - No line names a holder of the copyright, and none gives a licence.
- GnuCOBOL 3.2 does not ship the suite. `tests/cobol85/README` and `Makefile.am` download it from `URL_NEWCOB_Z = https://www.itl.nist.gov/div897/ctg/suites/newcob.val.Z` or `URL_NEWCOB_TAR_GZ = https://gnucobol.sourceforge.io/files/newcob.val.tar.gz`. The source package `gnucobol3` 3.2-4 of Debian (sources.debian.org) also has no `newcob.val` in `tests/cobol85`.
- GCC mailing lists:
  - Tim Josling, 2003-05-06, gcc list: "While they have given permission to use the suite freely, it is not public domain, nor copyright FSF." Geoff Keating's answer: "It would depend on the exact license."
  - James K. Lowden, 2025-02-04, gcc-patches, "Re: The COBOL front end, in 8 notes + toplevel patch": "The code has neither license nor copyright notice." He also says that the CCVS user guide bears "Copyright 1993 The National Computing Centre Limited All rights reserved" and that "CCVS funding came from the US government".
  - Richard Biener, quoted by Simon Sobisch, 2025-04-07: a harness "plus a contrib/download_cobol_nist script that downloads the NIST file". In other words, download at test time, not a copy in the tree.
- Koopa (`../koopa`, the BSD licence of 2009). `README.md` says: "a COBOL85 test suite by the National Computing Centre, UK ... The licensing is unclear, but the code is offered publicly at the above site." `testsuite/cobol85/README.txt` says: "I am unsure of the license, but it seems to be in the public domain." Cobaltite's NIST tests read the suite from this folder at test time.
- NIST VPL notice of 1997-10-17 (`vpl/newvplnotice.htm`, Wayback): "All ITL developed conformance testing material is available without charge. Anyone may freely use this material to conduct their own testing." This covers material that ITL itself developed, so it does not cover CCVS85, which NIST names as a product of the NCC.
- Who holds the rights now is not known. The commercial part of the National Computing Centre became NCC Group in 1999. The rest went into administration, and a new company took the name The National Computing Centre Limited (Companies House 04225835) and bought its assets. No source says who holds the copyright of CCVS85.

Not found:

- A licence, a permission or a public-domain statement from NIST, NTIS, the National Computing Centre or its successors. The CCVS85 User Guide itself (NTIS PB89151310) was not available online; a web search for it found nothing.
- The pages around `cobol_form.htm` on the Wayback Machine (`vpl/intro.htm`, `vpl/language.htm`, `vpl/vplnotic.htm`) say nothing about the terms of the COBOL suite. `language.htm` only says that a copy "can be downloaded".

**Of the 44 built-in copybooks, 7 are Cobaltite's own text, 1 is under the Apache License 2.0, and 36 reproduce declarations which the vendors print. For those 36 no licence was found.** The header of each file says where it comes from (`crates/cobaltite-copybooks/builtin`).

- Own text, written from facts. The manual has the names; the order and values were worked out from other pages:
  - `cics/DFHAID.cpy` and `cics/DFHBMSCA.cpy`: names from CICS TS; values from the 3270 Data Stream Programmer's Reference.
  - `le/CEEIGZCT.cpy` and `le/IGZIGZCT.cpy`: condition tokens computed from the numbers in Language Environment Run-Time Messages (SA22-7566) and the format in the Programming Guide (SA22-7561).
  - `mfunit/mfunit.cpy` and `mfunit/mfunit_prototypes.cpy`: written after the Visual COBOL 11.0 pages named in their headers.
  - `xopen/TPRETURN.cpy`: the `CALL` and the `EXIT PROGRAM` which the page of `TPRETURN` describes (PCBL0174).
  - Nothing found stands in the way of publishing these seven under the licence of the project (BSD-3-Clause). But their names come from the lists of IBM (CICS, Language Environment), the Micro Focus pages and the XATMI specification; only the values and the order were worked out. So where they stand is part of the same open legal question as the copied declarations below.
- Apache License 2.0: `mq/CMQV.cpy`, the values of `mq-mqi-nodejs` (`lib/mqidefs_*.js`, "Copyright (c) IBM Corporation 1993,2026").
  - The terms are met: a copy of the licence (`builtin/mq/LICENSE-APACHE`), the copyright line, and the statement "Changed: turned into COBOL, and without the constants for PCF".
  - The repository has no `NOTICE` file (GitHub API, 2026-12-22), so section 4(d) does not apply.
  - The crate's `license` field says `BSD-3-Clause AND Apache-2.0` because of this file (`crates/cobaltite-copybooks/tests/licence.rs` checks it).
- Reproduced from a vendor's printed declaration ("As in …", "Written after figure …"):
  - `oracle/` (5): figures 8-2 and 8-3 of the Pro\*COBOL Developer's Guide. Its front matter (Programmer's Guide 23) says: "Except as expressly permitted in your license agreement or allowed by law, you may not use, copy, reproduce, translate, broadcast, modify, license, transmit, distribute, exhibit, perform, publish, or display any part, in any form, or by any means."
  - `db2/` (2): "The included SQLCA" and "The included SQLDA" of the Db2 for z/OS SQL Reference.
  - `hirdb/` (5): appendices A.2, B.2 and E.2 of the HiRDB Version 10 UAP Development Guide.
  - `openesql/SQLCA.cpy`: page HRDBRHESQL15 of Visual COBOL 11.0.
  - `dialog-character/` (2): section 10.1.1.4 of the Dialog System manual of Net Express 3.0.
  - `dialog/DS-CNTRL.MF`: the data items of Micro Focus's own `ds-cntrl.mf` (Dialog System 2), as expanded in a student's listing posted to a COBOL newsgroup (`reference/README.md`, `ds-cntrl-listing.html`). The file has the same names, pictures, values and order as that listing; the comment lines are Cobaltite's.
  - `mq/` (14, all but `CMQV.cpy`): the COBOL declarations of MQDLH, MQGMO, MQMD, MQOD, MQPMO, MQTM and MQTMC2 in the IBM MQ Application Programming Reference.
  - `xopen/` (6, all but `TPRETURN.cpy`): TPINTRO and TXINTRO of the X/Open XATMI and TX specifications.
  - None of the manuals whose terms were read grants a right to copy or redistribute its declarations (see below). Whether record layouts that a program must match for interoperability can be protected at all is a legal question; the manuals do not answer it, and this search cannot.

Not found:

- A licence or permission for the declarations printed by Oracle, IBM, Hitachi, Micro Focus (Rocket Software) or The Open Group. The terms that were read:
  - Oracle: the front matter of the Pro\*COBOL Programmer's Guide 23 (quoted above) and of the Pro\*COBOL Supplement 1.8 (A42524-1): "provided under a license agreement containing restrictions on use and disclosure and is also protected by copyright law".
  - IBM: CICS TS 5.3 Application Programming Reference SC34-7402-00 has "© Copyright IBM Corporation 1989, 2015. US Government Users Restricted Rights - Use, duplication or disclosure restricted by GSA ADP Schedule Contract with IBM Corp.", and no permission to reproduce.
  - Micro Focus: the Net Express 3.0 pages in `reference/micro-focus/net-express-3.0` say: "Copyright © 1998 Micro Focus Limited. All rights reserved."
  - X/Open: The TX Specification (C504, April 1995) and The XATMI Specification (C506, November 1995), on pubs.opengroup.org, page ii of each: "All rights reserved. No part of this publication may be reproduced, stored in a retrieval system, or transmitted, in any form or by any means, … without the prior permission of the copyright owners." They are not in `reference/`.
  - Not read for its terms: the HiRDB UAP Development Guide, which is not in `reference/`.

<a id="characters-across-the-end-of-an-area"></a>

## Characters across the end of an area, characters of unknown bytes, and UTF-16 in the columns

Checked on 2026-12-22 (ledger T0169). No manual tells in which area the compiler takes a character which stands across the end of an area of fixed or variable format, or what a column is in UTF-16. So a program with such a line is not executed ([input.md](../using/input/README.md#the-encoding-of-the-source)).

- **Micro Focus: silent** on a character across 6|7, 7|8 or 72|73, on characters of unknown length there, and on the columns of a UTF-16 source. What the pages do say:
  - A DBCS character is two bytes, two character positions: "250 single-byte or 125 double-byte characters" (Server Express 4.0 SP2 `lhintr.htm`; Visual COBOL 11.0 Variable Format `ErOIdWdzdhiEX9h8JCbgXw`); "All Double Byte Character Set (DBCS) symbols are two bytes (two characters) long" (COBCH1008, `kqb1742953214043`).
  - "It is the programmer's responsibility to ensure that the two halves of a DBCS code do not get separated", for data and literals (Server Express 4.0 SP2 `lhdbcs01.htm`, `lhedbc01.htm`; Enterprise Developer 2.1 `HRLHLHDBCS01S011`, `HRLHLHDBCS01S015`; Visual COBOL and Enterprise Developer 3.0 to 11.0 in Japanese, `HRLHLHDBCS01S015`).
  - DBCS and N literals "cannot be continued across lines" (Enterprise Developer 2.1 `HRLHLHDBCS01S013`, `HRLHLHDBCS01S012`; Server Express 4.0 SP2 `lhdbcs01.htm`).
  - COBCH0570 (`qfg1742953180060`): "You do not have sufficient space in area B for SO/SI characters to be inserted for the DBCS items": area B is counted in bytes up to column 72; nothing on a character crossing it.
  - COBCH1001 (`soh1742953213426`): a character in column 7 which the compiler cannot interpret is treated as a space. That is about a whole character, not half of one, and is not taken to accept a crossing.
  - Editor only: "You cannot split DBCS characters across margin boundaries" (Object COBOL 4.1 and Server Express 2.0 `prnals.htm`; Server Express 4.0 SP2 Japanese `classic/prnals.htm`).
  - `SOURCE-ENCODING` takes `UTF16` (`GUID-8D8BB85B`, Visual COBOL 3.0 to 11.0) and says nothing of columns. The only measure of a Unicode source line is "256 bytes of source when represented in UTF8 encoding", for free format (Visual COBOL 11.0 and 12.0 Free Format, `XXEVosWDQ2d60fSqs5d3mw`, `qEqyn_rdUHZxTI1S~ofKyA`).
- **IBM: a DBCS string may not run onto the next line**, which covers column 72, where the program text of a line ends; no page tells what the compiler does with a character split there (Enterprise COBOL 6.4 Language Reference, SC27-8713-03):
  - p. 12: "Words formed with DBCS characters cannot be continued across lines."
  - p. 48: "The embedding of DBCS characters in a comment line must be done on a line-by-line basis. Words containing those characters cannot be continued to a following line."
  - p. 58: DBCS user-defined words, DBCS literals and literals containing DBCS characters cannot be continued.
  - p. 117: "When a comment-entry that is contained on multiple lines uses DBCS characters, shift-out and shift-in characters must be paired on a line."
  - Programming Guide 6.4 and 4.2: only splitting of data ("Avoid operations that might split a multibyte character"), nothing on source columns.
- **GnuCOBOL, measured** (cobc 3.2, MSYS2 build, `-std=default`, `mf` and `ibm`, EUC-JP, テ = X'A5C6'):
  - X'A5' in column 72 and X'C6' in 73, after `DISPLAY 'C'`: "'?' is not defined", nothing compiled.
  - The same inside a literal whose quote follows: "continuation character expected".
  - The same inside a literal which goes on in a continuation line: compiled, the literal keeps X'A5' alone (output `a5 59 5a` before `YZ`); in Shift_JIS, あ = X'82A0' in columns 72 and 73, the same with X'82' (measured 2026-12-22, ledger T0177).
  - X'A5' in column 6 and X'C6' in 7: "invalid indicator '?' at column 7".
  - The same character at 72 and 73 of a comment line (`*` in column 7): compiled and run.
  - Variable format (`-fformat=variable`): three EUC katakana of half width (six bytes) and `*` make a comment line; in Shift_JIS (three bytes) the line is program text.
- **Unknown bytes.** A character decoded from the source whose bytes cannot be told again: U+FFFD for bytes which were no character, a character of JIS X 0212 in EUC-JP (three bytes; encoding_rs decodes them and never encodes them), or one which sequences of different lengths stand for. Where the columns are bytes, the area of the text after it is not known.
- **Searched without a result** (2026-12-22; the first round, then a wider round of ledger T0169):
  - Local `reference/micro-focus/`, all 43927 `.html` and 9193 `.htm` pages: DBCS, double-byte, multi-byte or UTF near column 72, 73, 7 or 8, margin R or area B; split, straddle or cross with column or margin; in Japanese 2 バイト, DBCS, 全角 or 日本語 near 72 桁, 7 桁目, カラム, 列 or 領域 B. Only the editor note and the line lengths above.
  - Server Express 4.0 SP2 (local copy of `https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/`): English `lhintr.htm`, `lhdbcs01.htm`, `lhedbc01.htm`, `lhglos01.htm`; Japanese `classic/` (895 pages from CP932): `atdbcs.htm`, `atedbc.htm`, `prnals.htm`, `emsynt.htm` (messages 0004, 0570, 0717, 0718, 1001, 1008, 1048), `cyadir.htm` (DBCS, DBCSSOSI, DBCHECK, NCHAR, SOURCEFORMAT). Nothing on a split character.
  - Visual COBOL 10.0 to 12.0 and Enterprise Developer 12.0 in English: the source format pages (`VRvo1vP6nBgcvQF_SDO65A`, `hDrIghe8eoQbbYdkD352SA`, `Z51KXvriH2AzFlWb1sNDDg`, `D6XoYVyaifhU7kvFj5Ke4Q`, `Ktk3TfS4OK2hff5Kl6M0Iw`, `ErOIdWdzdhiEX9h8JCbgXw`, `XXEVosWDQ2d60fSqs5d3mw`), continuation of lines (`T7mCy8tjreKqZeLecgKgUg`), the glossary, UTF-8 literals (`embiVkXp2eYHNBn35gOp7w`).
  - Enterprise Developer 2.1 in English, the 16 pages `HRLHLHDBCS01*`; Visual COBOL and Enterprise Developer 3.0 to 11.0 in Japanese: `HRLHLHDBCS01*`, `GUID-8D8BB85B`, `GUID-12D27CD2`, the directive pages with 7 桁 or 72 列 (`HRCDRHCDIR0X`, `HRCDRHCDIR2S`, `HRCDRHCDIR9J`), `HRLHLHINTR01U904`; Visual COBOL 11.0 Japanese pages with both DBCS and 分割.
  - Visual COBOL and Enterprise Developer 12.0 messages (`https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<id>.html`): all 1939 COBCH titles and the other titles for split, column, half, encoding and UTF; fetched COBCH0004, 0010, 0570, 0706, 0717, 0797, 1001, 1008 and 1048. None is about a character split by a column. COBCH0570, 1001 and 1008 are saved to `reference/micro-focus/t0169/`.
  - Net Express 4.0 `atdbcs.htm` from the Wayback Machine (`https://web.archive.org/web/20041119164413id_/http://supportline.microfocus.com:80/documentation/books/nx40/atdbcs.htm`): the same text as `lhdbcs01.htm`. Net Express 3.1 `atdbcs.htm` and `atedbc.htm` on microfocus.com: 404.
  - Visual COBOL 9.0 "Specifying character encoding" (`GUID-B456C3FA`): 444 on microfocus.com, 404 on the Wayback Machine and amc.
  - Web: "Visual COBOL SOURCE-ENCODING directive UTF16 source fixed format columns", "Micro Focus COBOL DBCS character column 72 split fixed format source", "docs.rocketsoftware.com Visual COBOL 12.0 SOURCE-ENCODING UTF16": only the pages above and a community thread.
  - IBM 6.4 Language Reference for DBCS with column 72, split, across and Area B: only the rules above; Programming Guides 6.4 and 4.2.
- **What this means for Cobaltite.** `ProgramArea::problems` (crates/cobaltite-cobol) notes such lines; `run`, `ir`, `compile` and `java` do not execute them, other commands warn.
  - Each dialect's message names its own evidence: for MF the silence of the pages above (HRLHLHDBCS01S015, `lhdbcs01.htm`, COBCH0570), for IBM SC27-8713-03 pp. 12, 48, 58 and 117, the measurement of cobc for GC alone (GnuCOBOL is evidence for GC only).
  - Where Cobaltite counts columns by its own convention (two for a character of full width: ILE, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO), the pages above are about bytes of DBCS codes and do not apply; the refusal rests on that convention. MF, IBM and GC count bytes of UTF-8 too ([utf8-source-columns](#utf8-source-columns)).
  - Not refused: a whole line of comment by `*` in column 1 of Micro Focus (GUID-66D06BD6); column 72 of a comment line; U+3000 across column 72 (blank on both sides) where no literal is open there (none left open by the line, not a continuation line); a character of unknown bytes followed only by blanks which ends before the last area ends however many bytes it has.
  - In a block of EXEC SQL in FIXED, Pro\*COBOL's own refusal (oracle.rs) is the only message.
  - Tests: `characters_across_the_end_of_an_area`, `characters_across_in_copybooks_and_warnings`, `pro_cobol_refuses_a_character_across_an_area_once`, `characters_of_unknown_bytes_in_the_areas`, `fixed_format_in_utf_16` (apps/cobaltite-cli/tests/input.rs).

<a id="utf8-source-columns"></a>

## The columns of a source in UTF-8 for MF, IBM and GC

Researched on 2026-12-22 (ledger T0172), built in T0175. With a source in UTF-8, MF, IBM and GC count the columns of fixed and variable format in bytes of UTF-8, not in characters and not in display widths. A character of UTF-8 whose bytes cross 6|7, 7|8 or 72|73 is then split, as a DBCS code can be, and is refused ([input.md](../using/input/README.md#the-encoding-of-the-source)).

- **Micro Focus: indirect** (◐). No page gives the unit of a fixed-format column of a UTF-8 source. Every page which gives a unit for a source line gives bytes, one of them for UTF-8 explicitly. With the glossary this is the grade of evidence on which bytes were taken for Shift_JIS and EUC ([euc-halfwidth-kana-columns](micro-focus.md#euc-halfwidth-kana-columns)).
  - Visual COBOL 11.0 (`XXEVosWDQ2d60fSqs5d3mw`) and 12.0 (`qEqyn_rdUHZxTI1S~ofKyA`) in English, Free Format: "There is no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 256 bytes of source when represented in UTF8 encoding." The same in Japanese in all 18 local copies of `HRLHLHINTR01U008`, Visual COBOL and Enterprise Developer 3.0 to 11.0.
  - Server Express 4.0 SP2 (`lhintr.htm`) and Enterprise Developer 2.1 (`HRLHLHINTR01U008`): "250 single-byte or 125 double-byte characters", with no sentence on UTF-8. UTF-8 sources are not documented before 3.0 (SE 4.0 SP2, SE 5.1, NX 5.1 WS1 have UTF-8 only in XML samples and `lhares01.htm`).
  - Variable Format (Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`, 12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`): "250 single-byte or 125 double-byte characters".
  - Glossary of Visual COBOL 12.0 (`UlZubuEfG3a7MzmmzMWEYg`): "column: A character position within a print line or a screen line"; "character position: The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY".
  - Fixed Format (`_TBm1Hdg69jDh9cV7lKJOA`): "up to a maximum of 80 columns", no unit.
  - `SOURCE-ENCODING` (Visual COBOL 11.0 Japanese `GUID-8D8BB85B`; 12.0 English `eY4vVVGe4sV0CftO_viVtA`, saved to `reference/micro-focus/t0172/`): ANSI, OEM, UTF8, UTF16, UTF16P, and a byte order mark overrides it; nothing on columns. COBOL for Visual Studio Code (`GUID-07A6E876`, saved): "When utf8bom is set, the Compiler will recognise the file encoding as UTF8."
  - The nearest rule for a split character is for DBCS: the programmer keeps the two bytes of a DBCS code together (`HRLHLHDBCS01S015`); nothing on a split sequence of UTF-8.
- **IBM: direct** for its UTF-8 compiler.
  - Enterprise COBOL for z/OS has no UTF-8 source: "ccsid must be an integer that represents a valid CCSID for an EBCDIC code page" (Programming Guide 6.4, SC27-8714-03, CODEPAGE, p. 353).
  - COBOL for Linux on x86 1.2 compiles in the code page of the locale: "The code page that is used for compilation is based on the locale setting at compile time" (Programming Guide, SC28-3118-01, p. 201), and Table 20 lists the code page utf-8 (p. 205).
  - Its Language Reference (SC28-3117-01) defines "column: A byte position within a print line or within a reference format line" (glossary, p. 648), as Enterprise COBOL does (SC27-8713-03, p. 809). Words formed with multibyte characters cannot be continued (p. 12); a literal with multibyte characters cannot be continued (pp. 35 and 48).
  - Context only, an editor: IBM LPEX `useSourceColumns` counts Unicode characters by default and bytes for DBCS/MBCS source encodings "to better emulate the editing of host files" (saved to `reference/ibm/t0172/`).
- **GnuCOBOL, measured** (cobc 3.2.0, MSYS2 ucrt64; `-std=default`, `mf` and `ibm` alike; fixed unless noted; sources in UTF-8 without a byte order mark):

| Case | By characters | By bytes | cobc 3.2 |
| --- | --- | --- | --- |
| `DISPLAY 'éééééé'`, then `'B'` in characters 68 to 70 | shows `B` | `'B'` in 74 to 76, ignored | `éééééé` only |
| the same with `'eeeeee'` | shows `B` | shows `B` | `eeeeeeB` |
| `DISPLAY 'ああ'` and `'B'` in characters 68 to 70 | fine | `'B` from 72 on: open literal | "continuation character expected" |
| eight あ, `'B'` in characters 60 to 62 (columns 68 to 70 for Koopa, bytes 76 to 78) | shows `B` | ignored | `B` not shown |
| `12345あ` (bytes 6 to 8) | indicator a space | indicator X'81' | "invalid indicator at column 7" |
| `12345é` (bytes 6 and 7) | indicator a space | indicator X'A9' | "invalid indicator at column 7" |
| `123456é` (bytes 7 and 8) | indicator é | indicator X'C3' | "invalid indicator at column 7" |
| a literal to column 71, é in bytes 72 and 73, continued with `'YZ'` | ends in é | ends in X'C3' | compiles; output ends `c3 59 5a`, a lone lead byte |
| the same with あ in bytes 72 to 74 | ends in あ | ends in X'E3' | compiles; output ends `e3 59 5a` |
| `*` comment line with é across 72 | comment | comment | compiles |
| `-fformat=variable`, six é and `'B'` in characters 246 to 248 | shows `B` | past 250, ignored | `éééééé` only |

- **Decision** (PM, 2026-12-22): bytes of UTF-8 for MF, IBM and GC; a character split at 6|7, 7|8 or 72|73 is refused, for GC too, although cobc keeps the lone byte at 72|73: Cobaltite executes no broken bytes. MF stays ◐. Pro\*COBOL keeps its refusal of any character of UTF-8 which is not ASCII from 11.1 on.
- **Searched without a result** (2026-12-22):
  - Local `reference/micro-focus/`: Visual COBOL 11.0 Japanese, all pages with UTF-8 and 桁, カラム, 列位置, 文字位置, 72, ソース行 or ソース プログラム: only literals, directives, SQL, `HRCDRHCDIR0X` ($SET by column 72, no unit) and `GUID-03D75585` (UTF-8 literals). Visual COBOL 11.0 and 12.0 in English: "right margin", `SOURCE-ENCODING`, "UTF-8 source": only the pages above. `SOURCE-ENCODING` is not in the local copies of Enterprise Developer 2.1 to 3.0 or Visual COBOL 2.0, 3.0 and 5.0 (partial mirrors).
  - docs.rocketsoftware.com (map `kqSEc7PNreRDjTSXypD2pg`, Visual COBOL 12.0 for Eclipse on Windows): `SOURCE-ENCODING`, `RUNTIME-ENCODING` (`u0hIaEMU1nBpGX6YmomW3A`), Unicode Support (`dFfHA2nJK4vtE80sl2838g`), cobutf8 (`zUfW~ByOd16aGFjVldmQPg`), COBOL and character encoding (`nM6RujG6IaVkbN5jmUBHKA`), UNIX and Windows character encoding (`Dj5kZykmzhZniJbLUh9saQ`, `K0LZTqpwRuHNAfI1Ls6iZw`): all found, all silent on source columns.
  - docs-be.rocketsoftware.com bundle `visualcobol_dg4_80_html`: UTF-8 Data (`GUID-ED574236`, data items only); "Specifying character encoding" (`GUID-B456C3FA`): 404 in bundles 80, 90 and 100, and on cabs.microfocus.com.
  - microfocus.com/documentation/visual-cobol/ VC22, VC23, VC24, VC30 and VC40 `GUID-8D8BB85B`: redirected to an opentext.com 404; no Wayback Machine snapshot.
  - Web searches for UTF-8 source, fixed format, column 72 and bytes in Visual COBOL, in Japanese for 固定形式 72 桁 バイト 全角, for editor margins with double-byte characters, and for COBOL for Linux on x86 UTF-8 columns: nothing beyond the pages above.
  - IBM Enterprise COBOL 6.4 Programming Guide (local PDF): UTF-8 with source, column or compile, ASCII with source or compile, "source ... EBCDIC": only CODEPAGE, p. 353. ibm.com/docs `SS7FZ2_1.2.0` PDFs: curl got 403, read by a web fetch and saved to `reference/ibm/`.
- **Tests**: `utf8_columns_count_bytes`, `utf8_characters_across_an_area_are_refused`, `pro_cobol_utf8_non_ascii_still_refused_once` (apps/cobaltite-cli/tests/input.rs), `columns_are_bytes_of_utf8_where_the_dialect_counts_bytes` (apps/cobaltite-cli/tests/format.rs), `definitions_after_utf8_characters_are_at_the_name` (apps/cobaltite-lsp/tests/server.rs), `github_30_full_width_characters` (crates/cobaltite-parser/tests/issues.rs), `source_columns_count_bytes_of_utf_8` (crates/cobaltite-cobol).

<a id="variable-format-column-250"></a>

## The end of a line of variable format; IBM literals with multibyte characters

Researched on 2026-12-22 (ledger T0177). The program text of variable format ends at column 250, counted in bytes as the other columns ([utf8-source-columns](#utf8-source-columns)). GnuCOBOL ignores the text after it; Micro Focus gives only the limit, so text after it is refused there; IBM has no variable format. Separately, IBM lets no literal with multibyte characters be continued.

- **Micro Focus: the limit, nothing more.**
  - "The only difference from fixed format is that the B area has no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters" (Enterprise Developer 2.1, `HRLHLHINTR01U999`; the same in the Japanese copies of Enterprise Developer 2.1 to 11.0; Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`, 12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`).
  - No page found tells what the compiler does with text after column 250: cut, error or read on.
- **IBM: no variable format.** Its reference format is fixed (area B to column 72) or extended (area B to column 252), chosen by `SRCFORMAT` (COBOL for Linux on x86 1.2, SC28-3117-01, p. 45). Cobaltite's VARIABLE is the format of Micro Focus; the extended format is not supported, so text after column 250 is refused in the dialect IBM.
- **IBM: continued literals.** "The following items cannot be continued: Multibyte user-defined words; DBCS literals; Alphanumeric literals containing multibyte characters; National literals containing multibyte characters", while literals in hexadecimal notation may be (SC28-3117-01, p. 48; national literals also p. 35). Enterprise COBOL 6.4 says the same of DBCS characters (SC27-8713-03, p. 58).
- **Micro Focus: continued DBCS literals.** An N literal "can not be split over two lines" (`HRLHLHDBCS01S012`), a DBCS literal "cannot be continued across lines" (`HRLHLHDBCS01S013`; Enterprise Developer 2.1; Japanese pages of Visual COBOL 3.0 to 11.0 the same: 「N 定数を複数行にわたって続けることはできない」, 「複数行にわたって DBCS 定数を記述することはできない」). A mixed literal may be continued: "A mixed literal cannot be continued across lines. This restriction has been removed" (`HRLHLHDBCS01S015`). Refused accordingly; a blank line between does not end a literal (IBM: "A blank line can be anywhere in a program", SC28-3117-01, p. 51).
- **GnuCOBOL, measured** (cobc 3.2.0, MSYS2 ucrt64; `-fformat=variable`; sources in UTF-8 unless noted):

| Case | cobc 3.2 |
| --- | --- |
| `DISPLAY 'A'` and `'B'` in columns 248 to 250 (a line of 250 bytes) | shows `AB` |
| the same with `'B'` in columns 251 to 253 | shows `A`: ignored; the same with `-std=mf` and `-std=ibm` |
| `'B'` in columns 249 to 251 | "continuation character expected": the literal ends open at 250 |
| `X` in column 250 | "'X' cannot be used here": column 250 is program text |
| あ in bytes 250 to 252 | "... is not defined" for the byte X'E3': the first byte stays |
| a literal to column 249, é in bytes 250 and 251, continued with `'YZ'` | compiles; output ends `c3 59 5a` (also `-std=mf`, `ibm`) |
| the same in Shift_JIS with あ (X'82A0') | compiles; output ends `82 59 5a` |
| a comment line (`*` in column 7) with text after column 250 | compiles |

- **Decision**: GC ignores the text after column 250, as cobc does; MF, IBM and the other dialects refuse non-blank text there in lines which are not comment lines; a character across column 250 is refused for all, for GC because cobc keeps broken bytes. Pro\*COBOL keeps its own message (IRECLEN). In the dialect IBM a continuation line which goes on with a literal holding a character of more than one byte in the encoding is refused.
- **Searched without a result** (2026-12-22):
  - Local `reference/micro-focus/` (Enterprise Developer 2.1 to 12.0, Visual COBOL 2.0 to 12.0, English and Japanese): "250 single-byte", 「最長 250」: only `HRLHLHINTR01U999` and `HRLHLHINTR01U008`; "too long", "exceed": only messages of COBSQL (CSQL-F-046, command line), OpenESQL (COBDB0101, COBDB0119) and a sample program, none on source lines.
- **Tests**: `variable_format_ends_at_column_250`, `ibm_literals_with_multibyte_characters_are_not_continued`, `characters_of_unknown_bytes_in_variable_format`, `utf8_characters_across_an_area_are_refused` (apps/cobaltite-cli/tests/input.rs).


<a id="not-on-size-error-alone"></a>
## NOT ON SIZE ERROR without ON SIZE ERROR (2026-12-22, T0220)

Whether NOT ON SIZE ERROR alone leaves the targets unchanged differs by dialect: ISO1985, IBM and GnuCOBOL keep them; Micro Focus (except COMP-5 and COMP-X targets) and RM/COBOL treat it as no phrase. The rule is `run.not-on-size-error-alone`. For IBM, which T0220 first read as truncation, see [below](#not-on-size-error-alone-ibm).

- ANSI X3.23-1985 (FIPS PUB 21-2) 6.4.2, VI-68: "If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the values of the affected resultant identifiers are undefined. ... the NOT ON SIZE ERROR phrase, if specified, is ignored." VI-67: with ON SIZE ERROR "the values of the affected resultant identifiers remain unchanged". IV-37 lists "SIZE ERROR or NOT ON SIZE ERROR phrase" as conditional phrases.
- ISO/IEC FCD 1989:2001 (COBOL 2002 draft), Annex D.1 item 17, p. 824: "If a SIZE ERROR phrase is not specified and a NOT SIZE ERROR phrase is specified, checking for the size error condition is done. Justification: In the previous COBOL standard, the rules ... were not clear. ... Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified and SIZE ERROR was not." 14.8.4 rules 1-2 (p. 407) then keep the targets; rule 3b skips the NOT phrase; FLAG-85 g) (p. 52) flags such statements.
- ISO/IEC 1989:20xx CD 1.2 (2009, COBOL 2014 draft) 14.7.4, pp. 430-431: only "specified" and "not specified" (EC-SIZE); rule 3b and FLAG-85 NOT SIZE are gone. Not needed for the dialects here.
- NIST NC170A MPY-TEST-F2-23 (ANSI reference "V1-67 6.4.2"): MULTIPLY 999999 BY 999999 GIVING 2-digit targets with NOT ON SIZE ERROR alone expects the targets 0 (their value before; truncation gives 01) and the phrase not taken. The same in NC106A, NC171A to NC173A, NC175A to NC177A, NC202A, NC253A: these ten fail with "no-phrase".
- Micro Focus Visual COBOL 11.0 Language Reference: "ON SIZE ERROR Phrase Not Specified" (yaGIFm~isanvDJYFRzN45g): undefined, "the NOT ON SIZE phrase, if specified, is ignored"; "ON SIZE ERROR Phrase Specified" (X~izEPBZ_fizqEGvwTzZCw): "If a size error condition occurs, any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified"; V6~82dbDQqwsEQvtWxh6_A and KzS1vKYA3GXq1GkgcvzoqQ add nothing. The same text in Object COBOL 4.1 lrpdf6.htm 10.1.5.2.1-2 (s026, s027), Net Express 3.0 and Mainframe Express 3.0.
- Micro Focus exception, "COMPUTATIONAL-X and COMPUTATIONAL-5 Formats" (gor1gbCfj_mv7KpGDb7mTQ; lhclan.htm s043 of Server Express 4.0 SP2): "When either clause is present, only arithmetic results falling within this range, that is, not causing a size error, are stored."
- IBM Enterprise COBOL 6.4 Language Reference (SC27-8713-03), SIZE ERROR phrases, pp. 296-297: without ON SIZE ERROR "truncation rules apply"; nothing for NOT alone with a size error. Programming Guide 6.4 p. 34 the same; COBOL for OS/390 & VM 2.2, COBOL/VSE 1.1 and COBOL for Linux x86 1.2 are silent. ILE COBOL (IBM i 7.3, SC09-2539-09) p. 252 has the ANSI wording. This sentence covers statements with no SIZE ERROR phrase: with NOT ON SIZE ERROR alone IBM keeps the targets (NISTIR 5510 2.7.1, [below](#not-on-size-error-alone-ibm)).
- RM/COBOL Language Reference Manual, second edition (version 12), p. 202: undefined, "the NOT SIZE ERROR phrase, if specified, is ignored".
- GnuCOBOL 3.2, measured: MULTIPLY 999999 BY 999999 GIVING T PIC 99 and ADD 999999 TO U PIC 99, each with NOT ON SIZE ERROR alone, keep 00 and skip the phrase; without the phrase 01 and 99. The same with `-std=default`, `cobol85`, `cobol2002`, `cobol2014`, `ibm`, `mf` and `rm`.
- **Searched without more:** the Visual COBOL 11.0 pages of ADD, COMPUTE, DIVIDE, MULTIPLY and SUBTRACT (they link to the phrase pages); the local Visual COBOL 12.0 and Enterprise Developer 12.0 books; cyadir of Server Express 4.0 SP2 (Japanese); the Enterprise COBOL 6.4 Migration Guide; docs.rocketsoftware.com maps kqSEc7PNreRDjTSXypD2pg, nB056o8QN_tlVXpGJ0JQxA and zDdr5T1zcWtSWe2Dz9ygsA (404).

<a id="convspace-utf8"></a>

## CONVSPACE and NODBSPACE with U+3000 in a source in UTF-8

Researched on 2026-12-22 (ledger T0218). No page tells how many single-byte spaces CONVSPACE makes of U+3000 in a source in UTF-8, where it has three bytes and so three columns ([utf8-source-columns](#utf8-source-columns)). Cobaltite keeps it there, where `NODBSPACE` and `CONVSPACE` would convert it, and refuses it where the number of spaces matters (sequence number or indicator area, a literal, before other text of the line); in a DBCS code it stays two spaces.

- CONVSPACE "converts double-byte space characters in COBOL source files to single-byte spaces on input" and "only has an effect when the DBSPACE Compiler directive is off": no number, no encoding.
  - Visual COBOL 8.0 and 11.0 (Japanese, `HRCDRHCDIR26`, local); cyadir of Object COBOL 4.1, Server Express 2.0, 4.0 SP2 and 5.1 (local); Enterprise Developer 12.0 English (`flt1742953116941_1`, docs-be.rocketsoftware.com, fetched 2026-12-22): the same text.
- DBSPACE: with `NODBSPACE` "the double-byte space character was two ASCII space characters (x"2020")". That is two bytes for the two of a DBCS code; nothing on UTF-8.
  - Visual COBOL 11.0 Japanese `HRCDRHCDIR2J` (local); Enterprise Developer 12.0 English `scz1742953135728_1` (fetched 2026-12-22).
- `SOURCE-ENCODING` (Visual COBOL 12.0, `eY4vVVGe4sV0CftO_viVtA`, `reference/micro-focus/t0172/`): encodings only, nothing on double-byte spaces.
- The two pages of Enterprise Developer 12.0 are saved to `reference/micro-focus/t0218/`.
- Searched without a result: "UTF" in the pages above (only the character set of the HTML, and UTF-16 for national data in cyadir of Server Express 4.0 SP2).
- Not taken: three spaces, one for each byte as x"2020" has. That would keep the columns, but no page says it; with two the rest of the line would move one column to the left of the areas.
- Tests: `double_byte_spaces_of_the_source` (crates/cobaltite-interp/tests/micro_focus.rs).

<a id="not-on-size-error-alone-ibm"></a>

## IBM: NOT ON SIZE ERROR alone at a size error, third-party sources and errata (2026-12-22, T0225)

The evidence supports "keep" for IBM Enterprise COBOL: IBM's own COBOL/370 was certified against CCVS85 4.2, whose NC170A and nine other programs expect the targets unchanged, with no nonconformities. No IBM text says this in words; the Language Reference only says "truncation" when "the ON SIZE ERROR phrase is not specified". This adds to the record of [NOT ON SIZE ERROR without ON SIZE ERROR](#not-on-size-error-alone) (T0220).

- **ANSI X3.23b-1993 = ISO 1989:1985/Amd 2:1994**, the correction amendment which IBM claims (FIPS PUB 21-4B, `reference/iso/fips-21-4b-ansi-x3.23b-1993.pdf`). Its changes to section VI do not touch 6.4.2 (VI-67, VI-68). It adds only B-28 item 45 and B-35 item 8, "Size error condition without ON SIZE ERROR phrase": "If a size error condition occurs and an ON SIZE ERROR phrase has not been specified, the program will continue and the value of any affected resultant identifier is undefined." The justification is about transfer of control and does not name NOT ON SIZE ERROR. So the amendment does not settle NOT alone; FCD 1989:2001 D.1 item 17 still calls the rules "not clear".
- **NIST Validated Products List 1994 No. 4** (NISTIR 5510, October 1994) and **1995 No. 4** (NISTIR 5731), `reference/iso/nistir-*.pdf`:
  - 2.5: the current COBOL suite is "COBOL 85 (CCVS85) 4.2 PB93-504918".
  - 2.4: a certificate can be extended without retesting only if "no new version of the validation system has been officially released during the interim period".
  - 2.7.1, "Language processors with certificates – no nonconformities", page 2-8 of both: "IBM SAA AD/CYCLE COBOL/370 Version 1 Release 1", High subset, NIST-94/1081 and NIST-94/1082 (1994), NIST-94/1923 (expiry 6/1/96).
  - NC170A of CCVS85 4.2 ("COBOL 85 VERSION 4.2, Apr 1993"), MPY-TEST-F2-23: MULTIPLY 999999 BY 999999 GIVING a PIC 99 target with NOT ON SIZE ERROR alone must leave it 0; truncation gives 01. NC is the nucleus, which every subset tests.
  - So COBOL/370, the ancestor of Enterprise COBOL, kept the targets. The VSRs (with the test details) were not found online, so the version used is inferred from the dates and rule 2.4.
- **NISTIR 5103** (VPL 1993 No. 1): COBOL/370 V1R1 NIST-93/1021 and 93/1022, High, no "Yes" under NONCONFORMITIES; the suite then listed is CCVS85 3.1, so it does not show the NOT-alone tests.
- **IBM Language References, every edition here, have the same sentence**: "If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply and the value of the affected resultant identifier is computed." COBOL/VSE 1.1 (SC26-8073-02), COBOL for OS/390 & VM 2.2 (SC26-9046-04), Enterprise COBOL 3.2, 3.4, 4.1, 4.2, 5.2, 6.1, 6.2, 6.3 and 6.4 (pp. 296-297), COBOL for Linux x86 1.2, and Enterprise COBOL 6.5 online (`SS6SG3_6.5/lr/ref/rlpdssiz.html`, fetched 2026-12-22). None has a sentence for NOT alone with a size error.
- **Hints in the same books which point to checking:** the imperative-statement list counts ADD, COMPUTE, DIVIDE, MULTIPLY and SUBTRACT as imperative only "Without the ON SIZE ERROR or the NOT ON SIZE ERROR phrase" (6.4 LR); Table 32 speaks of "a SIZE ERROR clause"; Appendix H claims ISO 1989:1985 with AMD1 and AMD2, "All required modules are supported at the highest level".
- **IBM i (not z/OS):** COBOL/400 V3R0M5 Reference p. 189: without ON SIZE ERROR "the value of the affected resultant identifier is unpredictable"; ILE COBOL 7.3 p. 252 has the ANSI wording. COBOL/400 V2R2 (NIST-92/2071) and V3R1 (NIST-94/2121) are also listed, Intermediate, without nonconformities.
- **Searched without result:**
  - local `reference/ibm`: Enterprise COBOL 6.4 Programming Guide (p. 34 "If you do not specify the ON SIZE ERROR phrase, the assignment is carried out with truncation"; "Handling errors in arithmetic operations" names ON SIZE ERROR only), 6.2 and 4.2 Programming Guides, 6.4 Migration Guide and COBOL for OS/390 & VM 2.2 Migration Guide (only the DIVIDE and MULTIPLY intermediate-result change), 6.4 Performance Tuning Guide, FLAGSTD categories (6.4 PG Table 125: no category for NOT SIZE), OS/VS COBOL 2.4 (no NOT phrases), the Japanese 3.1 and 6.1 LRs (pdftotext loses the Japanese text);
  - COBOL/VSE Migration Guide GC26-8070-00 (public.dhe.ibm.com): DIVIDE and MULTIPLY intermediate results only;
  - IBM COBOL for MVS & VM Release 2 announcement (public.dhe.ibm.com `cobolwpl.txt`): "meets the specifications of ... FIPS Publication 21-3", nothing on SIZE ERROR;
  - `reference/ibm/support` APARs and the web for APARs (PH47833, PH48674, PH49828: ON SIZE ERROR not executed for 19-digit binary/packed results; none on NOT ON SIZE ERROR alone);
  - VS COBOL II Language Reference GC26-4047: not on bitsavers (`pdf/IndexByDate.txt`), not found by web search; COBOL/370 Language Reference: not found;
  - NISTIR 5693 (VPL 1995 No. 3): 404 at nvlpubs; the VSRs NIST-94/1081, 1082, 1923: not found (NTIS, DTIC, web);
  - web searches (2026-12-22, 7): IBM docs, IBM-MAIN, ibmmainframes, tutorials (mainframestechhelp, ibmmainframer, datafield.dev, srinimf): none states what IBM does with NOT alone at a size error;
  - ibm.com/docs API (`/docs/api/v1/content/...`): 403 to curl; the page was read with a fetch tool instead.

## IBM, GnuCOBOL and Micro Focus: directives audited without result (T0200, 2026-12-22)

The audit T0200 of the refused IBM, GnuCOBOL and OpenESQL directives found no page for these; they stay refused.

- `CBL` and `PROCESS` statements of Micro Focus: a grep of `reference/micro-focus/**/*.htm*` for "CBL 文", "PROCESS 文", "CBL/PROCESS" and "PROCESS statement" found only entries of the contents (`mf-toc.html`) of Enterprise Developer 5.0 to 11.0, none about directives of Micro Focus. A web search found only the IBM PROCESS (CBL) pages and the Micro Focus `$SET` page (HHBUCHCOMP08).
- `>>TURN`, `>>PROPAGATE`, `>>CALL-CONVENTION`, `LEAP-SECOND` for Micro Focus: no hit in the pages of Visual COBOL 8.0 and 11.0 (Japanese) or in `toc.tsv`.
- The Db2 SQL processing options of IBM `SQL('...')` (`APOSTSQL`, `DATE`, `DEC`, `STDSQL`, `CONNECT`, ...): no Db2 for z/OS manual is in `reference/`; none was fetched in that read-only task.

## NULL as an argument of CALL, and SQLROWIDGET in the default context (T0023, 2026-12-23)

GnuCOBOL takes `NULL` as an argument of `CALL`, except with `-std=cobol85` and `xopen`, and passes a null address for it; RM/COBOL allows it without telling what it passes; the manuals of Micro Focus, IBM, Fujitsu, Hitachi, ANSI 1985 and ISO allow it nowhere in the format which Cobaltite has. Pro\*COBOL's `NULL` for the default context of `SQLROWIDGET` is that null address, and its guide gives 0 `BY VALUE` for compilers without it ([compatibility.md](../dialects/compatibility/README.md#null-as-an-argument-of-call), [input.md](../using/input/sql.md#sqlrowidget)).

- Pro\*COBOL Programmer's Guide 10.2, 4-26 and 4-27 (the same in 26ai, 4.8.1): "To use the default context, pass the figurative constant NULL as the first parameter in the call to SQLROWIDGET", and "If your compiler does not allow using the figurative constant NULL in a CALL statement, you can declare a variable with picture S9(9) COMP VALUE 0 and use that with the BY VALUE clause": what the routine gets is a null address.
- Micro Focus, HRLHLHPDF804 (the CALL statement) of Visual COBOL and Enterprise Developer 4.0 to 11.0 (Japanese, `reference/micro-focus/*/HRLHLHPDF804.html`): "literal-3, literal-4 および literal-5 は、表意定数であってはならない", the literals of BY REFERENCE, BY CONTENT and BY VALUE in the syntax diagram (GUID-53ED6D97 of 11.0). Enterprise Developer 2.1 and Server Express 6.0 (English): "Literal-1, literal-2, and literal-3 cannot be a figurative constant". The same page: OMITTED "is equivalent to passing a null address", "identical to BY VALUE 0".
- Micro Focus, HRLHLHCLANU014F004 (figurative constants) of Visual COBOL 11.0: NULL and NULLS are figurative constants, for pointers which hold no address.
- IBM Enterprise COBOL for z/OS 6.4 Language Reference, CALL statement, pp. 318 to 322: BY REFERENCE takes no literal; literal-2 of BY CONTENT "A figurative constant (except ALL literal or NULL/NULLS)"; literal-3 of BY VALUE a numeric literal, ZERO, one character or a single-byte figurative constant (SPACE, QUOTE, HIGH-VALUE, LOW-VALUE). COBOL for Linux on x86 1.2 Language Reference (SC28-3117-01): the same.
- Fujitsu NetCOBOL 12.2 Language Reference (B1WD-3477-04ENZ0), 6.4.6: BY REFERENCE and BY VALUE take identifiers; literal-2 of BY CONTENT "must be a nonnumeric literal, hexadecimal nonnumeric literal, or national nonnumeric literal".
- ISO/IEC 1989 CD 1.2 (2009), 8.4.2.10.2: NULL "may be used only as a sending operand in an INITIALIZE or a SET statement; as an argument in a program-prototype format CALL statement, a function-prototype format function activation, or a method invocation; or in a pointer-or-object-reference relation condition". There it "references a data item of category data-pointer that contains the null address" (8.4.2.10.3).
- GnuCOBOL 3.2, measured with cobc on 2026-12-23: `CALL 'CALLEE' USING NULL R`, `BY REFERENCE NULL`, `BY CONTENT NULL` and `NULLS`, with `-std=default`, `mf`, `ibm`, `cobol2014` and `rm`: the called program finds `ADDRESS OF` its parameter NULL. `BY VALUE NULL` makes C with `*(NULL)` which gcc refuses ("invalid use of void expression"), except with `-std=rm`. The GnuCOBOL manual shows `call "CBL_GC_HOSTED" using null "argc"`.
- Hitachi COBOL2002 言語 拡張仕様編 of 04-70 (3021-3-605-60), 16.3.2 (CALL with BY VALUE), syntax rule 3: a constant BY VALUE is an alphanumeric or numeric constant or ZERO; no NULL. Corrected by T0024 (2026-12-23): 25.4.5 of the same book allows NULL as the constant BY VALUE, and 25.1.4 (e) as well; only BY REFERENCE and BY CONTENT take none ([hitachi-call-constants](#hitachi-call-constants)).
- RM/COBOL Language Reference Manual, second edition (version 12): NULL "may only be used in VALUE clauses associated with a pointer data item, in relation conditions involving another pointer item, in the USING phrase of the CALL statement, ..." (p. 26); a literal without a phrase is passed BY CONTENT (p. 282); the format of CALL has BY REFERENCE and BY CONTENT, no BY VALUE, and OMITTED operands "have a null address" (p. 281); "A pointer is a 24-byte structure that includes address, offset, and length fields", implementation-dependent (p. 145). What a NULL passed BY CONTENT holds in those 24 bytes is not told, so it is not supported.
- IBM Enterprise COBOL for z/OS 6.4 Programming Guide, "Testing for OMITTED arguments", p. 567: "you can test whether an argument was passed as OMITTED by comparing the address of the corresponding parameter to NULL"; the Language Reference only says "Indicates that no argument is passed".
- ANSI X3.23-1985, 4.2.2.2.3 (IV-10): the figurative constants are ZERO, SPACE, HIGH-VALUE, LOW-VALUE, QUOTE and ALL literal (and symbolic characters); there is no NULL.
- GnuCOBOL 3.2, more runs of the same program with cobc on 2026-12-23: `-std=mvs`, `gcos`, `cobol2002`, `bs2000`, `acu`, `realia` and `mf-strict`: the null address (`NONE ABCD`, for `acu` and `realia` with `DISPLAY ... UPON SYSOUT`, as their `DISPLAY` opens the terminal). `-std=cobol85` and `xopen`: "'NULL' is not defined, but is a reserved word in another dialect". `-std=ibm-strict`: `USING NULL R` passes the null address, `BY CONTENT NULL` is "syntax error, unexpected Identifier, expecting CONTENT or REFERENCE or VALUE", as IBM's page has it; Cobaltite has no rules for `ibm-strict`.
- `compile --dialect gc` refused `01 MY-ROWID SQL-ROWID.` ("not supported: 01 MY-ROWID SQL-ROWID."): with GnuCOBOL each item without a VALUE gets a first value, and the handles of Pro\*COBOL, which are pointer items, went to the clearing with SPACE or ZERO, which a pointer cannot take, instead of starting null as pointers do. A defect of Cobaltite, fixed in crates/cobaltite-ir/src/lower.rs (`is_sql_handle`); the guide gives these items no VALUE (G 10.2, 4-12, E-7).

<a id="characters-written-as-another"></a>

## Characters whose code decodes to another one: ¥, ‾, − and the ISO-2022-JP half-width katakana (T0313, 2026-12-23)

Cobaltite writes no code for a character whose code from the encoder decodes to another character: ¥ (U+00A5), ‾ (U+203E) and − (U+2212) in Shift_JIS and EUC-JP, − and the katakana of half width in ISO-2022-JP ([input.md](../using/input/README.md#characters-written-as-another)). No COBOL manual speaks of these characters; the encoding standards do.

- WHATWG Encoding Standard, version of 2026-12-21 (`reference/whatwg/encoding-standard.html`), 12.3.2 "Shift_JIS encoder": "If codePoint is U+00A5 (¥), then return byte 0x5C. If codePoint is U+203E (‾), then return byte 0x7E. … If codePoint is U+2212 (−), then set it to U+FF0D (－)." 12.1.2 "EUC-JP encoder" has the same three steps. The decoders (12.1.1, 12.3.1) return an ASCII byte as its code point, so X'5C' is U+005C and X'7E' U+007E; X'817C' and X'A1DD' are U+FF0D (index jis0208).
- The same standard, 12.2.2 "ISO-2022-JP encoder": ¥ and ‾ are X'5C' and X'7E' of the Roman state (JIS X 0201), which its decoder reads back as ¥ and ‾; − is set to U+FF0D there too, and a katakana of half width (U+FF61 to U+FF9F) to the code point of index ISO-2022-JP katakana, a katakana of full width of JIS X 0208 (ｱ to ア, U+30A2), as the state has no JIS X 0201 katakana.
- Microsoft CP932 to Unicode table 2.01 of 1998-04-15 (unicode.org `Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT`, `reference/unicode/vendors/CP932.TXT`): 0x5C is U+005C, 0x7E U+007E, 0x817C U+FF0D; U+00A5, U+203E and U+2212 are in no row.
- The Java runtime already had the codes of its decoder only (`Cobol.codesOf`, used by `bytesIn` and the names of the class library), so it refused the three while `encode_with` of cobaltite-core wrote X'5C', X'7E' and X'817C' (found by T0311). Core was changed; the bytes of Rust and Java now agree.
- Not used: the obsolete JIS X 0208 Shift_JIS table of unicode.org (`OBSOLETE/EASTASIA/JIS/SHIFTJIS.TXT`), which reads X'5C' as ¥ (JIS X 0201 Roman), as Cobaltite decodes Shift_JIS by the WHATWG standard, the mapping of CP932; a code is written only where the decoder Cobaltite uses gives the character back.

<a id="ibm-6-5-manuals"></a>
## IBM Enterprise COBOL 6.5: the manuals and what changed from 6.4 (T0013, 2026-12-23)

Of Enterprise COBOL for z/OS 6.5 (2025), `reference/ibm/` has the Migration Guide in English (GC27-8715-04, 31 May 2026 update) and the Language Reference in Japanese (© 1991, 2025), both from the Wayback Machine, and the English Language Reference (SC27-8713-04), which only a browser window gets ([below](#missing-manuals-browser)). The reserved words are the same as in 6.4; three context-sensitive words were added.

- **Where the files came from.** `publibfp.dhe.ibm.com/epubs/pdf/igy6lr50.pdf`, `igy6mg50.pdf` and `igy6pg50.pdf` answer 404 (the names of 6.4 were `igy6lr40` and so on). `www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`, `mg.pdf`, `pgmvs.pdf`, `download/cobolv6r5_en.zip` and `Local_build_files/pdfversion.html` answer curl with an "IBM notice" page (HTTP 403). The IBM Support page "Enterprise COBOL for z/OS documentation library" (`ibm.com/support/pages/node/611415`) lists these addresses and SC27-8713-04 for the Language Reference.
- **Wayback Machine, 2026-12-23.** It has `docs/en/SS6SG3_6.5/pdf/mg.pdf` (2026-06-07), `pgmvs.pdf`, `msg.pdf` and `Ent_COBOL_zos_6_5_LPS.pdf`, and of `docs/ja/SS6SG3_6.5/pdf/` the files `lrmvs.pdf` (2026-06-08), `mg.pdf`, `pgmvs.pdf`, `cg.pdf`, `perfguide.pdf` and `msg.pdf`. It has no English `lrmvs.pdf`, under `SS6SG3_6.5` or `SS6SG3_6.5.0`, nor the zip of the documentation. The Japanese `mg.pdf` under 6.5 is the Migration Guide of 6.4 (GC27-8715-03, 2022) and was not kept. The Programming Guide was not fetched.
- **The summaries of changes stop at 6.4.** The "Summary of changes" of the 6.5 Migration Guide (pp. xvi-xvii) and of the 6.5 Language Reference online (`SS6SG3_6.5/lr/rlsummvs.html`, read with a web fetch) list 6.4 and its PTFs only. What 6.5 added is on the page "What's new in Enterprise COBOL for z/OS 6.5 and COBOL 6.5 with PTFs installed" (`SS6SG3_6.5/new/sum.html`, read with a web fetch).

What 6.5 added to the language, with the pages of the Japanese Language Reference (2025):

- `TYPEDEF` and `TYPE` clauses, user-defined types (p. 65; `TYPEDEF` p. 242, `TYPE` pp. 243-244). `TYPEDEF ... STRONG` and pointers restricted to a type came with PTF PH73209 (September 2026) and are only online.
- Qualification from the highest level down with `::`, as in `Move space to A::B::C` (pp. 49-50, 69-76), also of index names, as in `Set mytab2::idx1 to 7` (p. 79).
- `OPTIONAL` after `BY REFERENCE` in `PROCEDURE DIVISION USING` (pp. 267, 269) and the omitted-argument condition `data-name-1 IS [NOT] OMITTED` (p. 291).
- `COUNT BYTES identifier-11` in `JSON GENERATE` (pp. 379, 383).
- Two optional arguments of `FUNCTION ULENGTH` (pp. 669-670).
- VSAMDB files, JSON documents in VSAM (pp. 142-146 and the statements of files).
- Only online, PTFs after the Japanese edition: the directives `PUSH` and `POP` (PH73031), `MOVE` and comparisons of UTF-8 with numeric items (PH69556).
- Compiler options, not syntax: `ARCH(15)`, `ARCH(10)` removed, `ARCH(11)` the default; the same for `TUNE` (Migration Guide p. 187); `SMARTBIN(NAMES|NONAMES)`; `ADATA(EMBEDDED|SEPARATE)` (PH70635); `TERM(SOURCELINE)` (PH72005). `cjbuild` no longer prefixes "LIB" to a DLL written to a data set (Migration Guide p. 189).

Reserved words, 6.4 against 6.5:

- **The table of reserved words did not change.** The 61 potential reserved words and the 52 standard-only words of the 6.4 Language Reference (SC27-8713-03, Table 83, pp. 761-778) are the same as on the 6.5 page "Reserved words" (read with a web fetch). In the Japanese 6.5 Language Reference (pp. 773-787) the rows read have the same columns; the 49 rows whose word was printed in a font that pdftotext does not read without the CMap are as many as the words of 6.4 it lacks.
- **`TYPEDEF` stays a potential reserved word** in 6.5, though 6.5 has the clause: Japanese Language Reference p. 786, the page online, and the Migration Guide, where `TYPEDEF` and `::` are RFD, "reserved for future development" (Appendix B, pp. 295 and 298). `TYPE`, `OPTIONAL` and `OMITTED` were reserved in 6.4 already. `STRONG` is not in the table.
- **Context-sensitive words.** 6.4 (Table 84, p. 779) has 18. The Japanese 6.5 edition (p. 788) adds `IGNORING` (`JSON PARSE`); the page online adds `CODEPAGE` (`ENCODING` phrase) and `STRONG` (`TYPEDEF` clause) too. `CODEPAGE` and `IGNORING` are in the syntax of the 6.4 edition already, without being listed.

The English 6.5 Language Reference is not to be had with curl at the addresses above, nor in the Wayback Machine under the locales en, de, zh, es, it, ko, pt-br and zh-tw (for fr the archive was offline).

<a id="national-items-of-other-dialects"></a>

## Other dialects: national, DBCS and PIC U items (T0042, 2026-12-23)

The manuals of NetCOBOL, COBOL2002, ILE COBOL, ACUCOBOL-GT, RM/COBOL, the ISO drafts and Enterprise COBOL 6.4 answer which encoding national, DBCS and `PIC U` items take; the conclusions are in [compatibility.md](../dialects/compatibility/execution.md#national-and-dbcs-items-of-other-dialects). Two points stay unclear.

- **Read in `reference/`, with an answer.**
  - NetCOBOL: Language Reference 12.2 (B1WD-3477-04ENZ0), 1.2.3.4, 1.2.4, 4.2.3.4, 5.4.4, 5.4.9 and 6.3.4; User's Guide V13.0 Windows (B1WD-3698-01Z0), 6.2.3, 6.2.4, 6.3, A.3.14, A.3.36, A.3.42 and M.4.1.
  - COBOL2002: 言語 拡張仕様編 04-70 (3021-3-605-60), 1.2, 1.2.1, table 1-1, 1.6.4, 1.6.5, 24.3.5 and 25.5.1; 使用の手引 手引編 (3021-3-602-50), chapter 27.
  - ILE COBOL Language Reference 7.3 (SC09-2539-09), pp. 7–11, 34, 180, 186 and 240.
  - ACUCOBOL-GT 8.1.3 Reference Manual (p. 5-52) and Appendices (B-10, B-11, H-44, H-107); release notes of extend 9.0 to 10.2 (ECN-4363 of 10.1).
  - RM/COBOL 12 Language Reference (pp. 124, 140) and User's Guide (p. 374).
  - ISO/IEC FCD 1989:2001 and CD 1.2 of 2009, 8.1.1.
  - Enterprise COBOL 6.4 Language Reference, pp. 7–8, and Programming Guide, CODEPAGE, pp. 353–354; for the refusal of `PIC U` (T0333) the Language Reference, pp. 176 (4 bytes a character), 195 (`DYNAMIC LENGTH`) and 207 (`BYTE-LENGTH`).
  - ANSI X3.23-1985 (FIPS PUB 21-2), 5.9.4, p. VI-29: five categories of data, none national (T0333).
- **Downloaded.** NetCOBOL V12.2 User's Guide Linux(64), J2UL-2305-03Z0, from resources.global.fujitsu (200, a PDF), for the default of `ENCODE` on Linux; saved as `reference/fujitsu/j2ul-2305-03z0.pdf`. The same file at software.fujitsu.com and www.fujitsu.com/jp answered with a Vercel security checkpoint page instead of the PDF, and the Wayback Machine had no capture (`2024id_`).
- **Searched without a result.**
  - ACUCOBOL-GT: the 8.1.3 Reference Manual and Appendices for "national", "PIC N", "DBCS", "double-byte", "UTF-16": no national item. extend-acucobol 9.2.5 pages at www.microfocus.com (BKRFRFDATAS043, BKUSUSCOMPUS2.2.10) redirected and then answered "Access Denied"; a web search found no page of docs.rocketsoftware.com on national items of ACUCOBOL-GT.
  - RM/COBOL 12: Language Reference and User's Guide for "national", "PIC N", "unicode", "UTF-16": only the terminal DBCS of TERM-ATTR.
  - COBOL2002: the national space without `-UniObjGen` and without `-JPN,V3JPNSpace` is given only by the example in 24.3.5, under an option that also names `-CompatiV3`; 1.2.1 and table 1-1 give it only for `-UniObjGen`. The encoding of `PIC N` in the EUC environment of AIX is not given (25.5.1 lists only functions). The 標準仕様編 is not in `reference/` (see [Hitachi: 標準仕様編](#hitachi-functions) above).
  - Hitachi and Fujitsu: no `PIC U` in any of their manuals in `reference/`.

<a id="hitachi-call-constants"></a>

## Hitachi COBOL2002: constants as arguments of CALL (T0024, 2026-12-23)

The CALL statement of the 標準仕様編 (10.8.4) is still not to be had, but 25.4.5 of the 拡張仕様編 says which constants CALL takes: `BY CONTENT` and `BY VALUE`, not `BY REFERENCE`, and `NULL` only `BY VALUE`. The earlier reading, constants only `BY VALUE` and no `NULL` (16.3.2), was wrong. Conclusion: [compatibility.md](../dialects/compatibility/README.md#constants-as-arguments-of-call-in-cobol2002).

- **Found.**
  - 言語 拡張仕様編 of 04-70 (3021-3-605-60), 25.4.5 "CALL 文の引数指定の拡張", p. 502: `定数3` under `BY CONTENT`, `定数4` under `BY VALUE` in the format; syntax rule 1 "定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる"; general rule 3: `定数3` is received `[BY REFERENCE]`, "(a) 英数字定数：指定した定数と同じ長さの項目 (b) 数字定数／表意定数 ZERO：4 バイトの 2 進項目 (c) 浮動小数点定数：USAGE COMP-2 の項目". It refers to "標準仕様編 10.8.4 CALL 文".
  - The same text in 25.4.5 of 3021-3-605-40 (p. 426) and -50 (p. 503), 26.4.5 of 3020-3-D45-Q0 (2017; PDF and HTML page GD450550 with figure ZU352700.GIF) and 24.4.5 of 3020-3-D45-J0 (2013; HTML page GD450532, the same figure redrawn).
  - 25.1.4 表意定数（POINTER 項目）, general rule 1 (e): NULL can be written as "CALL 文，INVOKE 文の BY VALUE に指定する定数" (04-70 p. 484; 26.1.4 of -Q0, GD450535; 24.1.4 of -J0, GD450517).
  - 使用の手引 手引編 3021-3-602-50, 17.1.3 (2) "CALL 文での定数指定の引数", pp. 345-346, the same in -30 and -40: "数字定数，および ZERO は 4 バイトの 2 進形式", "浮動小数点数字定数は，倍精度浮動小数点形式", "AIX(32)，Linux(x86)の場合，NULL はポインタ（4 バイト 2 進形式）", "AIX(64)，Linux(x64)の場合，NULL はポインタ（8 バイト 2 進形式）"; table 17-1 says which receiving items each constant may have, `NULL` index, address and pointer items. It speaks of `BY VALUE` only and names no Windows size for `NULL`.
  - The other pages of 3020-3-D45-Q0 which name 10.8.4 add only: floating-point items in USING (6.8.2 (3)), items of 19 to 38 digits (21.9.5, 21.11.2), dynamic-length items (22.6.2), OLE objects (18.4 (2)), program names (26.1.6), `NULL` (26.1.4) and constants with leading underscores under `-UscoreStart` (26.4.6). 使用の手引 cites 10.8.4 (3) only for exceptions in CALL.
- **Searched without a result**, for 10.8.4 itself:
  - `reference/hitachi/` (the seven COBOL2002 PDFs), all text, for "10.8.4": only the references above.
  - Web searches, 2026-12-23: "COBOL2002 言語 標準仕様編 CALL文 10.8.4", "site:itpfdoc.hitachi.co.jp COBOL2002 CALL文 BY CONTENT 定数", "\"標準仕様編\" COBOL2002 日立 CALL文 PDF", "日立 COBOL85 言語 マニュアル CALL文 itpfdoc", "itpfdoc.hitachi.co.jp manuals link cobol_CDRM": only editions of the 拡張仕様編, 使用の手引 and ユーザーズガイド.
  - https://itpfdoc.hitachi.co.jp/manuals/link/cobol_CDRM3203A0/, the files of a CD-ROM: only `WUSERS2/c3D4290.PDF` (使用の手引 手引編 3000-3-D42-90, 2011, UNIX; its text layer has no usable Japanese) is known; the folder answers 302 to a listing which answers 401. Guessed names (`WUSERS1`, `WUSERS3`, `WLANG`, `WSTD`, `WEXT`, `WGRAM`, `WREF` and others, with `c3D40`…`c3D45` + `90`): 404. Wayback CDX for `itpfdoc.hitachi.co.jp/manuals/link/`: only that PDF and `WUSERS2.epub` under `cobol_CDRM3203A0`.
  - PDFs of 3000-3-D40, D41, D43 and D44 (editions 10 to 90 and A0 to M0) under https://itpfdoc.hitachi.co.jp/manuals/3000/: 404.
  - The searches of 2026-12-17 and -18 for 標準仕様編 ([hitachi-functions](#hitachi-functions)) were not repeated.
- **Downloaded.** `reference/hitachi/3020-3-d45-j0/` and `3020-3-d45-q0/`: the HTML pages above with their figures and the contents page GD450001.
- **What this means for Cobaltite.** Done in T0339: `calls.numeric-literals = "hitachi"` takes constants `BY CONTENT` and refuses them `BY REFERENCE`, and `calls.null-arguments = "pointer-by-value"` takes `NULL` only `BY VALUE`, with 25.4.5 as the reason ([compatibility.md](../dialects/compatibility/README.md#constants-as-arguments-of-call-in-cobol2002)). Table 17-1 was then read from the rendered pages 345-346 of 3021-3-602-50, as its text layer has no Japanese.

<a id="ibm-numcheck-arith-extend-gnucobol-callfh-remove"></a>

## IBM NUMCHECK with ABD and ARITH(EXTEND) floating point, GnuCOBOL CALLFH and REMOVE (T0047, 2026-12-23)

`NUMCHECK` with `ABD` stays refused, for binary and for zoned or packed items; floating point with `ARITH(EXTEND)` is executed only where the manual makes it that of `ARITH(COMPAT)`. For GnuCOBOL, `CALLFH` alone and `CALLFH"EXTFH"` are accepted, other handlers and `REMOVE` stay refused ([compatibility.md](../dialects/compatibility/options.md#options-in-the-source)).

- **NUMCHECK, what is told.** Programming Guide of 6.4 (SC27-8714-03), "NUMCHECK", pp. 388-392: checks of "sending data items", before the data is used in each statement; ZON, PAC, BIN (code "similar to ON SIZE ERROR", not COMP-5), ALPHNUM, LAX, MSG and ABD; checks found invalid at compile time give "a compile-time error-level message" and "the check is removed regardless of whether MSG or ABD is in effect"; "There may be fewer messages at higher OPT levels" (p. 389). "Checking for incompatible data", pp. 53-54: the class test also checks signs against NUMPROC.
- **NUMCHECK, Migration Guide of 6.4 (GC27-8715-03).** p. xl (changes of 6.3): "invalid data found at compile time will produce a compile-time error message and the check will be removed"; p. 172, the same; PH08642 on p. xli (redundant checks removed, some done at compile time), PH11667 (BIN with TRUNC(BIN)). The IGZ message of the abend is not named.
- **NUMCHECK, not told.** Whether a subscript, a reference modifier, an operand of DISPLAY or of a comparison, the object of OCCURS DEPENDING ON, PERFORM TIMES or VARYING, SET or GO TO DEPENDING ON is a "sending data item"; which checks the compiler finds at compile time and removes. Searched: the Programming Guides of 6.4 and 6.2 (SC27-8714-01), the Language Reference of 6.4 (no NUMCHECK), the Migration Guides of 6.4 and 6.5 (GC27-8715-04), the Performance Tuning Guide of 6.4 (SC27-9202-02, p. 22: "IS NUMERIC class tests ... whenever a numeric data item is used as a sender").
- **ARITH(EXTEND), what is told.** Programming Guide of 6.4, pp. 794-800, "Intermediate results and arithmetic precision" and "Floating-point data and intermediate results": in extended mode single precision "if all receivers and operands are COMP-1 data items and the expression contains no multiplication or exponentiation operations", long precision if they are COMP-1 or COMP-2 with at least one COMP-2 and no such operations, "in all other cases, extended precision"; in compatibility mode single precision on the same condition and long precision otherwise. So those two cases are computed alike with either option, which Cobaltite executes.
- **ARITH(EXTEND), not told.** How many hexadecimal digits each extended-precision operation keeps and how it rounds to them; how many digits a fixed-point receiver gets ("Conversions and precision" has 9 for COMP-1 and 18 for COMP-2 only); the results of the floating-point functions in extended precision. Searched as above; the Principles of Operation (SA22-7832-13) describes the instructions, not which ones the compiler uses.
- **GnuCOBOL CALLFH, measured with cobc 3.2** (Windows MSYS2 build): `cobc -C` with `$SET CALLFH`, `CALLFH"EXTFH"`, `CALLFH(EXTFH)`, `CALL-FH "EXTFH"` and `>>SET CALLFH"EXTFH"` generates no `cob_extfh_*` call, as without it, and so does `-fcallfh=EXTFH`; `CALLFH"MYFH"` and `CALLFH"extfh"` call that program for each OPEN, WRITE, READ and CLOSE (`cob_extfh_open (MYFH, …)`), and linking fails without it. `NOCALLFH` does not undo an earlier handler. The GnuCOBOL 3.2 manual has only "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module"; the test suite (`run_file.at`) compiles with `-fcallfh=EXTFH` "back to our own EXTFH entry point" and with a C handler `TSTFH`.
- **GnuCOBOL: MOVE of characters to a number, measured with cobc 3.2** (`-std=default`, `ibm` and `mf` alike; 60 texts, 25 receivers; also `READ INTO`, `RETURN INTO`, `UNSTRING INTO`, `INITIALIZE REPLACING`, a part of an item and the result of a function).
  - A number is made of digits with one sign before them and one decimal point. Spaces, X"09" to X"0D" and commas are dropped wherever they are; `DECIMAL-POINT IS COMMA` changes the two marks, for the statements of the program which has the clause: in a run of programs with and without it each has its own, also after a `CALL` and in a contained program.
  - Any other character, a second sign or point, or a sign after a digit or the point gives 0 in `COMP-3`, `COMP-6`, `COMP`, `COMP-5`, `COMP-X`, `BINARY-LONG`, items with decimals and numeric-edited items.
  - In an integer of `USAGE DISPLAY` such text gives its first digits (`12-`: 12), 0 (`1-2`: 0) or the last ones in a shorter item (`r012` to `99`: 12). No rule was found which explains all of them, so it is refused.
  - `COMP-1` and `COMP-2` take the last four bits of each character as a digit (`1.5 `: 2450).
  - A nonnumeric literal which is not all digits is put as it is into an integer of `USAGE DISPLAY` (`-5` to `9(4)`: `00-5`), and gives other digits in `COMP-3` and `COMP-6`.
  - More than 38 digits: the last 38 before the point count.
  - `RETURN-CODE` and `SORT-RETURN` take an alphanumeric item of up to 9 characters digit by digit, the last four bits of each character (`X(5)` with `12`: 12000; `-3`: 133000; `1.5`: 24500), also one with `JUSTIFIED` or in a table. From 10 characters on, and for the result of a function, the rule above counts. A part of an item of up to 9 characters gives as many characters as the whole item has, from the start of the part, also those behind the item (`X(5)` with `12`, `(1:2)`: 12000, `(2:3)`: 20000). A literal gives the sum of its character codes less 48, each by its place (`-3`: -27, `1.5`: 85). A group gives its bytes.
  - The result of a character function with a numeric item as its first argument keeps the description of that item, not that of its characters: `PIC S9(3)` with -45 gives 45 with `UPPER-CASE`, -45 with `TRIM` and 540 with `REVERSE` in `COMP-5`, and 40 with `UPPER-CASE` in an integer of `USAGE DISPLAY`. No rule was found for the signs. Without a sign the number is that of the characters. A numeric-edited item gives the number which it shows: `ZZ9-` with -45 gives -45 with `UPPER-CASE` and `TRIM`, `-ZZ9` -54 with `REVERSE`, and `$ZZ9`, `***9` and `ZZ9/9` give 45 with `TRIM`; but `ZZ9CR` gives 45 with `LOWER-CASE`, and `ZZ9DB` 45 with each. Where the item has only digits, spaces, commas and the point of its number, that is the number of the characters.
- **GnuCOBOL REMOVE, measured with cobc 3.2.** Any `$SET REMOVE` ("TITLE", (TITLE), a word which is not reserved; `-std=default`, `mf`, `ibm`) ends cobc with status 127 and no message on Windows, and with "unknown (signal)" and a floating point exception on Linux (EC2 build). The manual does not describe REMOVE (only `-fno-reserved=word`); `syn_misc.at` calls the form valid, in a test whose compile fails for other lines.

## Separators of literals: spaces around `&`, the other vendors (T0321, 2026-12-23)

- **Micro Focus, current pages.** Concatenation Expressions (HRLHLHCLANU014F006, Enterprise Developer 2.1 to 11.0) has no word on spaces. Separators (HRLHLHCLANU904) lists what may follow a closing delimiter and come before an opening one; `&` is not among them.
- **Micro Focus, older pages.** The Language Reference of COBOL for UNIX, reprinted for MPE/iX 5.0 (`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-6.htm`, issue of April 1994), "Definition of the Concatenation Operator": "&", which must be immediately preceded and followed by the separator space. `lrclan` of Net Express 3.0 and `lhclan` of Mainframe Express 3.0 copy the current page, without a rule on spaces.
- **Other vendors.** ISO/IEC FCD 1989:2001 8.7.3 (p. 120); NetCOBOL V11.1 Language Reference 1.2.1 (p. 3); RM/COBOL 12 Language Reference Manual, Separators (p. 6, 7), where `&` is no separator.
- **Separators and operators of the other dialects.** ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4 (p. 2-8, 2-9), p. 6-6; RM/COBOL 12, p. 6, 7, 205; NetCOBOL V11.1, p. 2, 3, 242; ILE COBOL 7.3 (SC09-2539-09), p. 40, 228; NonStop COBOL 862332-003, p. 58, 274; IBM Enterprise COBOL 6.4, p. 50, 267.
- **Hitachi.** The COBOL2002 manuals in `reference/hitachi/` (3021-3-605 extensions, 3021-3-602 user's guide, 3000-3-D55, 3000-3-D70, 3020-3-D45) say nothing of separators but for options of VOS3 compatibility (`-V3RecEased,QuoteCheck`). The extensions volume refers the standard syntax to "COBOL2002 言語 標準仕様編"; its related manuals are 3021-3-600 to 3021-3-609 (the titles do not come out of the PDF), and 3021-3-604, the one of 600 to 605 not online, is taken to be that volume. On itpfdoc.hitachi.co.jp (2026-12-23) the HTML of 3021-3-600 (`3021360010`), 3021-3-601 (`3021360110`), 3021-3-603 (`3021360310`) and 3021-3-605 (`3021360560`) answer, but `manuals/3021/30213604NN/INDEX.HTM` for NN = 00 to 99 and `H03604NN.PDF` for NN = 00 to 60 give 404; the Wayback Machine CDX did not answer. The preface of 3021-3-605-60 (はじめに, `GD450002.HTM`) says that COBOL2002 "supports the main functions of the COBOL2002 standard (ISO/IEC 1989:2002)", and the higher level of ISO 85 with the COBOL85 options. So Hitachi is reported by ISO 2002 8.3.2 and 8.7, as the PM decided: an unknown rule is not accepted.

<a id="rm-run-rules"></a>
## RM/COBOL: the rules for executing programs (T0040, 2026-12-24)

Six rules which every program needs are settled from the manuals of RM/COBOL 12; the other 23 are not told, and only what depends on one of them is refused ([RM-run.toml](../../crates/cobaltite-rules/rules/RM-run.toml)).

- **Settled** (Language Reference Manual, second edition, "LRM"; User's Guide, second edition, "UG"):
  - `run.division-by-zero = "undefined"`: a division by zero "always causes a size error condition", and without SIZE ERROR the targets "are undefined" (LRM p. 202).
  - `run.invalid-zoned = "error"`, and so `run.zoned-moves = "by-value"`: "No checking is done ... results are undefined" (LRM p. 203, Incompatible Data).
  - `run.return-code = "s9(4)-binary"`: RETURN-CODE is `PICTURE S9999 COMP-4` (LRM p. 21); index data items hold occurrence numbers, as RM/COBOL "treats index data items as if they contained occurrence numbers" (LRM p. 407), in four bytes (UG p. 168).
  - `run.data-without-value = "spaces"`: the fill character, a space by default, is in the items of WORKING-STORAGE without a VALUE (the F Option, UG p. 205; FILL-CHARACTER, UG p. 367). EXTERNAL records are such items, so they are refused, as the rule has them as LOW-VALUES.
  - `run.length-digits = "as-needed"`: LENGTH OF "may be used wherever an integer literal may be used" (LRM p. 17; p. 149).
- **Not told**, so refused where needed:
  - `run.arithmetic`: 30 digits for the composite of operands but in COMPUTE (LRM pp. 201, 292), and "The maximum guaranteed precision for mathematical calculations is 36 decimal digits", 18 for exponentiation (UG p. 448). How many decimals a quotient keeps, and how a longer intermediate result is cut, is not told. An expression which only adds, subtracts and multiplies, with at most 30 digits in each result, is computed exactly by every value of the rule and runs; division, exponentiation and longer results are refused.
  - `run.comp-5`: COMP-5 is BINARY with the bytes of the machine (LRM pp. 143-144); none of the values fits. `run.program-names`: CALL finds a program whose name "matches" (UG p. 240), and the case is not told, while a program-name which is a word has its value in upper case (LRM p. 21). `run.accept`, `run.display-numbers`, `run.pointers`, the five `run.files.*` rules every file depends on, and the rules RM/COBOL has nothing for (functions, Debug, Report Writer, table SORT): see RM-run.toml.
- **Searched without an answer** for arithmetic: the Language Reference Manuals of 7.5, 8.0 and 9 and the User's Guides of 7.5, 8.0 and 9 in `reference/rm-cobol/` (the same 36 digits, UG of 7.5 and 8.0; "Arithmetic Statements" without intermediate results), the supplements of 11 and 12.07 to 12.14 and the readme of 10.01 (on arithmetic only a correction of Table 20, p. 204, and the fix 1066808 of SIZE ERROR for binary items with fewer bytes than their picture). The remark of DIVIDE that with more than 19 digits in the quotient and the dividend "the accuracy of the REMAINDER data item may be greater than that obtainable by the use of a COMPUTE statement" (LRM p. 316; 7.5 and 8.0 too) suggests a limit of COMPUTE but does not tell it.
- **Tests**: `run_rules_from_the_manuals` and `run_rules_not_told` (cobaltite-rules, `tests/rm_cobol.rs`); `programs_run_with_the_rules_of_rm_ug448`, `arithmetic_not_told_lrm_p201`, `incompatible_data_lrm_p203`, `bytes_of_index_data_items_lrm_p145`, `return_code_lrm_p21`, `refused_where_a_rule_is_not_told`, `files_not_told` (cobaltite-interp, `tests/rm_cobol.rs`).

<a id="condition-name-relation-object-t0423"></a>
## A condition-name as the object of a relation condition (T0423, 2026-12-25)

A condition-name, or the name of a switch status, written as the object of a relation condition, as in `IF A = F-ON`, `A = 3 OR = F-ON` or `EVALUATE A WHEN = F-ON`, is refused before anything runs. Before T0423 it ran as the condition alone, and the comparison was dropped. For GnuCOBOL the forms which cobc 3.2 takes are the point `UDT044` ([unspecified-behaviour.md](../unspecified-behaviour.md)).

- **The rules**: the operands of a relation condition are identifiers, literals, arithmetic expressions (and index-names); a condition-name is none of them.
  - Micro Focus: Relation Condition, HRLHLHPDF60A (ED 2.1 en).
  - ANSI X3.23-1985 6.3.1.1, VI-54; ISO/IEC FCD 1989:2001 8.8.4.1.1.1.
  - IBM Enterprise COBOL 4.2 Language Reference, "General relation conditions", p. 279.
  - ACUCOBOL-GT 8.1.3 Reference Manual, 6.3.1, pp. 6-8 to 6-9 ("an arithmetic expression, a data name, or a literal").
  - GnuCOBOL: the GnuCOBOL Manual 3.2-dev has no section on relation conditions.
  - Other dialects: refused with a message that names the manuals looked up.
- **GnuCOBOL 3.2**, measured with -std=default, mf, ibm, cobol85; the switch with `COB_SWITCH_1` off and on:
  - Takes the condition alone, dropping the operator and its NOT, without a warning (`UDT044`): a condition-name after an abbreviation, `A = 3 OR = C`, `A = 3 OR NOT = C`, `A = 3 AND = C`, `A > 3 OR < C`, `A = 3 OR NOT < C`; a switch status in `A = S`, `NOT A = S`, `(A = S)`, `NOT (A = S)`, `A NOT = S`, `A > S`, `A = 3 OR (A = S)`, `A = 3 OR NOT A = S`, `A = 3 OR [NOT] = S`, `EVALUATE A WHEN = S`, `WHEN NOT = S`.
  - "invalid expression: unfinished expression": a condition-name with its subject, `A = C`, `A NOT = C`, `F-ON = A`, `A = 3 OR A = C`, `A = 3 OR NOT A = C`, `A = 3 OR (A = C)`; after the operator of a WHEN, `WHEN = C`, `WHEN NOT = C`; the first in parentheses without its subject, `A = 3 OR (= C)`, `A = 3 OR ((= C))`, `A = 3 OR (= S)`.
  - "unknown (signal)", the compiler stops: a condition-name with its subject where the condition begins with NOT or a parenthesis, `NOT A = C`, `NOT (A = C)`, `(A = C)`, `((A = C))`; any object of a WHEN in parentheses, `WHEN (= C)`, `WHEN (= S)`, even `WHEN (= 2)`.
  - "syntax error": an abbreviation in a WHEN, `WHEN = 3 OR = C` and `WHEN = 3 OR = S`.
  - `EVALUATE A WHEN F-ON`: "invalid use of 88 level in WHEN expression" (Cobaltite already refused it).
  - `A = 2 OR F-ON`, `A = 3 OR NOT F-ON`, `NOT A = 2 AND F-ON`: a condition-name after OR or AND without an operator is a condition of its own (HRLHLHPDF60Q); Cobaltite runs these as cobc does.
- **Tests**: `condition_name_as_relation_object_is_refused_hrlhlhpdf60a_vi_54`, `operator_before_a_condition_name_of_gnucobol_udt044` (cobaltite-interp, `tests/programs.rs`).

<a id="abbreviation-past-condition-name-t0427"></a>
## An abbreviated relation after a condition-name (T0427, 2026-12-25)

An abbreviated relation after a condition-name or switch status in the same sequence, as `3` in `A = 1 OR F-ON AND = 3`, has no subject and is refused before anything runs. Before T0427 the subject and operator stated before the condition-name were inserted, so A was compared with 3. For GnuCOBOL, where cobc 3.2 inserts them, it is the point `UDT045` ([unspecified-behaviour.md](../unspecified-behaviour.md)).

- **The rules**: the insertion of an omitted subject and relational operator ends once a complete simple condition is encountered.
  - Micro Focus: Abbreviated Combined Relation Conditions, HRLHLHPDF60Q (ED 2.1 en).
  - ANSI X3.23-1985 6.3.3, VI-61; ISO/IEC FCD 1989:2001 8.8.4.2.4.3, general rule 1 (p. 138).
  - IBM Enterprise COBOL 4.2 Language Reference, "Abbreviated combined relation conditions", rule 10b, p. 297: insertion ends when "a condition-name is encountered".
  - ACUCOBOL-GT 8.1.3 Reference Manual, 6.3.8, p. 6-16.
  - GnuCOBOL: the GnuCOBOL Manual 3.2-dev has no section on relation conditions; the OpenCOBOL 1.1 Programmer's Guide (6.1.4.2.6, p. 6-8) shows only `A = 1 OR 2 OR 7`.
  - Other dialects: refused with a message that names the manuals looked up.
- **GnuCOBOL 3.2**, measured with -std=default, mf, ibm, cobol85 (A = 3, then 4; F-ON true; the switch with `COB_SWITCH_1` off and on). It inserts the subject and operator stated before the condition-name, without a warning, in every form tried (`UDT045`):
  - `A = 1 OR F-ON AND = 3`, `A > 5 OR F-ON AND 2` (as `A > 2`), `A = 1 OR F-ON OR > 3`;
  - after NOT: `A = 1 OR NOT F-ON AND = 3`, `A = 1 OR F-ON AND NOT = 3`, `A = 1 OR F-ON AND NOT 3` (as `NOT A = 3`);
  - in parentheses, `A = 1 OR (F-ON AND = 3)`, and in a WHEN, `EVALUATE A WHEN = 1 OR F-ON AND = 3`;
  - after a switch status, `A = 1 OR S-ON AND = 3`, `A = 1 OR S-ON OR 3`.
  - after a condition-name taken alone by `UDT044`: `A = 3 OR = F-ON AND = 4`, `A = 1 OR = F-ON AND = 4`, `A = 1 OR = F-ON AND 4`, `A = 1 OR = S-ON AND = 4` (-std=default, mf, cobol85); `measured` takes both points.
- **Tests**: `abbreviation_after_a_condition_name_is_refused_hrlhlhpdf60q_vi_61`, `abbreviation_after_a_condition_name_of_gnucobol_udt045` (cobaltite-interp, `tests/programs.rs`).

## The line endings of a source (T0411, 2026-12-25)

Only for `SOURCEFORMAT"TERMINAL"` of Micro Focus does a compiler page tell which lines a source with both CR LF and LF, or with a lone CR, has: a CR or a new-line ends a line (GUID-69AC447D). For the other formats of Micro Focus that is the point `USR001`, whose `unguaranteed` reads as that page does; for the other dialects but GC it is `USR002` ([docs/using/input/README.md](../using/input/README.md#line-endings)). GnuCOBOL 3.2 was measured, and its reading is the rule for GC and the choice of `unguaranteed` for `USR002`.

- ISO/IEC FCD 1989:2001, 6 Reference format, rule 1c: the implementor specifies the meaning of lines. The 2014 and 2023 samples were not searched further.
- Micro Focus, compiler: the only page found on how a line of source ends is that of `SOURCEFORMAT"TERMINAL"`: "The line ends when a carriage-return or new-line is found" (GUID-69AC447D, "Source Formats", Enterprise Developer 2.3 Update 1, 2.3 Update 2, 3.0 and 4.0, Visual COBOL 2.3 Update 2 to 4.0 and 11.0; `BKUSUSCOMPS033` of Enterprise Developer 2.3 Update 1 in Japanese). TERMINAL is not read here, and the pages of FIXED, VARIABLE and FREE say nothing of it.
- Micro Focus, file handler (no basis for source): LF is the record terminator of line sequential files on all environments by default, CR alone only on DOS and Windows before V3.1 (Server Express 4.0 SP2 classic/fhcnfg.htm 6.3.1 L2; Object COBOL 4.1 fhmisc.htm 12.2.2; Server Express 1.0 and 2.0 fhcnfg.htm). Line sequential files let a program read "source or text files" (classic/fhfile.htm 15.2.1; Server Express 2.0 fhfile.htm 14.2.1). That is what a program reads, not what the compiler takes.
- Net Express 3.0, UNIX Option, Import Wizard: "Convert UNIX Text file to PC" converts the line terminators of text files when they are copied (uoimpt.htm, Wayback snapshot of 2012-03-26 of supportline.microfocus.com/documentation/books/nx30books/). It tells that a conversion is offered, not what the compiler does without it. The page of Net Express 5.1 on microfocus.com now redirects elsewhere, and the Wayback Machine has no copy of it.
- docs.rocketsoftware.com, searched 2026-12-25 through its search (`api/khub/clustered-search`) for "COBOL source file line feed", "source file line endings", "carriage return line feed source", "source line carriage return character", "illegal character in source carriage return", "record terminator source program", "x"0A" source file", "end of record source file x"0D"" and "line sequential files source text editor": only the TERMINAL page above, the pages of line sequential files, LINE ADVANCING of the messages guide, and knowledge base articles of other products (ChangeMan ZMF, Data Express).
- Web (DuckDuckGo), 2026-12-25: "micro focus cobol compiler source file unix line endings CRLF", "Net Express compile source UNIX line feed only", "Visual COBOL compile source file LF only Windows", "Server Express source file DOS carriage return compile error", "micro focus cobol source file ^M carriage return compile", and community.rocketsoftware.com for "cobol source CRLF LF compile": threads about data files (`x'0D0A'` at ends of records, RM/COBOL and ACUCOBOL line sequential files) and a thread about the source format of Enterprise Analyzer; none about how the compiler ends a line of source.
- Local manuals: the Japanese Enterprise Developer 2.3 pages (`x"0D0A"`, キャリッジ リターン, 改行文字, 改行), the English Visual COBOL 11.0 pages ("record delimiter", "new-line", "line terminator"), and all of `reference/micro-focus/` for "source" near "line sequential", "carriage return" or "line feed".
- GnuCOBOL 3.2, `cobc -fsyntax-only`: a CR LF file with one LF line, an LF file with one CR LF line, a CR LF file with a lone CR in a comment line, and a file of CRs only. LF and CR LF end lines; the lone CR joins the next line to the comment; the CR-only file is one line ("line not terminated by a newline").

<a id="mf-syntax-rule-violations-t0412"></a>
## Micro Focus: an alphanumeric item in parentheses, and STRING INTO a number (T0406, T0410, T0412, 2026-12-25)

No manual of Micro Focus tells what its compiler does with `IF (A OF T1) NOT = (B OF T2)` (alphanumeric items) or with `STRING ... INTO` a `PIC 9(010)` item, though both compile in real 2.3 programs. Both break a syntax rule, so they are the points `UDT042` and `UDT043` ([unspecified-behaviour.md](../unspecified-behaviour.md)); ISO, IBM and GnuCOBOL have their own rules.

- **The syntax rules** (MF):
  - Relation condition, ED 2.1 to 2.3 U2 and VC 2.3 U2 ja, HRLHLHPDF60A (ja body HRLHLHDPF608): an operand is an identifier, a literal or "the value resulting from an arithmetic expression"; "[OSVS][VSC2] A nonnumeric literal can be enclosed in parentheses." The same in VC 11.0 QIxrHjnntjA2fe1C1WBuqw, VC 12.0 vhwR3haDc2wyc8Tsy9uNTA, SE 5.1 and NE 5.0/5.1 lhpdf60a.htm, NE 3.0 lrpdf6.htm.
  - Arithmetic expressions, ED 2.3 ja HRLHLPDF603 and VC 12.0 q0PTTUfJimHFzCIkocBJFw: identifiers in them "must represent either numeric elementary items or numeric literals".
  - STRING, ED 2.3 ja HRLHLHPDFC07 rule 3, ED 2.1 en, NE 3.0 lrpdfc.htm, VC 12.0 hTLo1dF188xJCHq_aJW34Q, and Level II COBOL Language Reference (May 1985, 09-01991-08) p. 3-113: identifier-3 "must represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause". The DBCS and NCHAR pages of 12.0 (~Vj0Ub_aNEfHnhVHJo6s_Q, RwWh9iJf73hMmMiR3_pErQ) and BS2000 (ygEkgKgdeEnL_hcDhuftMw) add no numeric receiver.
- **The compiler messages** (MF) do not settle what is done:
  - No severity per message, in any edition: SE 4.0 SP2 ja `classic/emsynt.htm` section 2, ED 2.3 ja and 2.3 U2 HRERRHSERR01, VC/ED 12.0 muu1742953140145: the severity depends on directives.
  - Levels (HRERRHSERR02; 12.0 ckk1742953108921): S stops code generation; "E Error. The compiler will make an assumption about what you meant", and no page says which. HRCMRHCOML16 (2.3 U2 ja): S is 12, E is 8. BKCYCYFLAGS001F029: `cob` stops at S and above by default. So a 2.3 U2 program that `cob` built had no S-level message for these lines, which does not tell what code was made.
  - No message names either case: only generic titles, COBCH0034 "Operand operand should be numeric" (HRERRHSERR1D; 12.0 jdf1742953142752), COBCH0313 "Invalid arithmetic expression" (12.0 bml1742953163069), COBCH0036 "Should be alphanumeric" (HRERRHSERR1F; 12.0 dhp1742953142885). None states an assumption, unlike COBCH1108 or COBCH1025.
  - CHANGE-MESSAGE (HRCDRHCDIR1S), HIDE-MESSAGE (HRCDRHCDIR3J), WARNING (HRCDRHCDIR77) and the FLAG directives (HRCDRHCDIR39, 3A, 3E, 8Q) change only how messages are reported; no dialect or other directive page of 2.3 U2 (all 344 HRCDR pages) mentions parentheses around operands or STRING receivers.
- **Other dialects** (rules, not points):
  - ANSI X3.23-1985: 6.2.1 (VI-51) and 6.3.1.1 (VI-54), identifiers of an arithmetic expression numeric; 6.25.3 (VI-131) rules 2 to 4, identifier-3 of STRING USAGE DISPLAY, not reference-modified, not edited, not JUSTIFIED, no class rule.
  - ISO/IEC FCD 1989:2001: 8.8.1 and 8.8.4.1.1.1; 14.10.39.2 rules 1, 3 and 4 (DISPLAY or NATIONAL), general rule 4a (moved as alphanumeric to alphanumeric, no space filling). CD 1.2 2009 14.9.39.2 the same.
  - IBM Enterprise COBOL 4.2 Language Reference: "Arithmetic expressions", p. 270; STRING statement, p. 462 (DISPLAY, DISPLAY-1 or NATIONAL; not edited, not external floating point, not JUSTIFIED).
  - GnuCOBOL 3.2, measured with -std=default, mf, ibm, cobol85 (and cobol2002 for STRING): `(A OF R) NOT = (B OF R)`, `(X) = (Y)`, `(X) = 'AB'`, `(Z) = N`, `(Z) = 12` compare as without the parentheses; STRING "12" "34" INTO PIC 9(010) VALUE 0 gives 1234000000, "12" INTO PIC S9(4) VALUE -1 gives -1201. It also takes edited, JUSTIFIED and binary receivers and puts the bytes there left-justified; Cobaltite still refuses those by ISO 2002 rule 4.
- **EVALUATE** (T0418): a selection subject or object in parentheses is an arithmetic expression too, so the same rules hold there; GnuCOBOL again compares as without the parentheses.
  - MF: HRLHLHPDF903 syntax rule 6a (a subject or object must be a valid operand for comparison) and general rule 1c (it gets the value of an arithmetic expression), with HRLHLPDF603. An alphanumeric item there is the point `UDT042`, as a subject, as an object, after NOT, nested and in a range; a numeric item is an arithmetic expression and reaches no point.
  - ANSI X3.23-1985 6.13.3 syntax rule 6a and 6.13.4 general rule 1c (VI-85); ISO/IEC FCD 1989:2001 14.10.12 syntax rule 7a; Enterprise COBOL 4.2 Language Reference, EVALUATE statement, p. 356. Refused with the pages of the relation condition.
  - GnuCOBOL 3.2, measured with -std=default, mf, ibm and cobol85: `EVALUATE (X) WHEN 'AB'`, `EVALUATE X WHEN (Y)`, `EVALUATE (A OF R) WHEN NOT (B OF R)`, `EVALUATE (Z) WHEN 12` and `EVALUATE A WHEN (A OF R) THRU (B OF R)` compare as without the parentheses, and the GC dialect does the same.
  - Still open: cobc also takes a number in parentheses against an alphanumeric item (`IF (N) = Z`, `EVALUATE (N) WHEN (Z)`) as equal, which Cobaltite refuses (T0422).
- **Searched without result** (2026-12-25):
  - Local: SE 4.0 SP2 ja `classic/emsynt.htm` (all syntax messages); ED 2.3 U2 ja all 344 HRCDRHCDIR pages; ED/VC 2.3 and 2.3 U2 ja for severity; `vcedmessages-12.0-en/toc.json`, 1939 COBCH titles (parenth, STRING, receiv, treat, assumed, ignored); Level II COBOL 1984 and 1985; reference/micro-focus ED 2.1 en/ja, 2.2, 2.2 U1/U2, 2.3, 2.3 U1/U2 ja, VC 2.3 U2 ja, 11.0, 12.0, NE 3.0/4.0/5.0/5.1, SE 5.1.
  - Web: amc `ED23/html/HRERRHSERR00` 404 (208 of the IDs answer 404), `01`, `02`, `1D`, `1F` 200; `ED23U2/Eclipse/HRERRHSERR02`, `1D`, `1F`, `HRCMRHCOML16`, `BKCYCYFLAGS001F029` 200; `ED23U2/html`, `VC23U2/html`, `VC23/html`, `CS23/html` 404; docs-be 12.0 API pages above. Web searches "Micro Focus COBOL STRING INTO numeric receiving field" and "COBCH0034 OR COBCH0036 severity": nothing relevant.
- **Tests**: `alphanumeric_items_in_parentheses_are_refused`, `alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903`, `string_into_a_number_is_refused` (cobaltite-interp, `tests/micro_focus.rs`); `alphanumeric_item_in_parentheses_by_dialect_vi_51`, `alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85`, `string_into_a_number_by_dialect_vi_131_hrlhlhpdfc07` (`tests/programs.rs`); `operand_errors_are_told_at_the_operand_hrlhlhpdf903` (cobaltite-cli, `tests/copy_positions.rs`).

<a id="conditions-where-read-t0418"></a>
## Conditions of one dialect: executed or refused where they are read (T0418, 2026-12-25)

Six conditions that the grammar takes for one dialect are decided where they are read, each with its page, before anything runs. One is executed, the others are refused; `IS OMITTED` and `IS INSTANCE OF` are executed since T0426.

- **Executed**: ACU `EVALUATE ... WHEN = cond`, "[=] cond-obj" (ACUCOBOL-GT 8.1.3 Reference Manual, EVALUATE, pp. 6-221 to 6-223, syntax rules 2 and 9b, general rules 1c and 2b): the truth value of the condition is compared with that of the subject, which must be TRUE, FALSE or a condition; against a value subject it is refused.
- **Refused**:
  - GC `XOR`: GnuCOBOL Manual 3.2-dev, Appendix B, p. 64 ("XOR ... No"); cobc 3.2 says "'XOR' is a reserved word, but isn't supported" (measured with -std=default, mf, ibm).
  - `CONTAINS` of managed COBOL: GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16; managed COBOL is not executed.
  - Hitachi database conditions (`CURRENT IS NULL`): 3021-3-605-60, 19.1.2 (12), pp. 372-373; there is no such database.
- **Since executed (T0426)**: `IS OMITTED` by the rules of MF and GC, refused by those of other dialects; MF `IS INSTANCE OF`. See [the omitted-argument condition](#omitted-and-instance-of-t0426).
- **Tests**: `equals_before_a_condition_of_acu_p_6_221`, `conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l` (cobaltite-interp, `tests/programs.rs`); `contains_is_refused_guid_cf8f85bd` (`tests/micro_focus.rs`).

<a id="omitted-and-instance-of-t0426"></a>
## The omitted-argument and instance-of conditions (T0426, 2026-12-25)

Both are executed as their pages tell them; what the pages leave open is refused ([execution.md](../dialects/compatibility/execution.md#the-omitted-argument-condition), [oo-micro-focus.md](../dialects/compatibility/oo-micro-focus.md#the-instance-of-condition)).

- `IS OMITTED`, Micro Focus: HRLHLHPDF60L (Enterprise Developer 2.1 in English; Enterprise Developer and Visual COBOL 3.0 to 11.0 in Japanese; not among the Japanese pages of 2.1 to 2.3 here), the same text as ISO/IEC FCD 1989:2001 8.8.4.1.7 (syntax rule 1, general rules 1a to 1c), with 14.10.4 of the FCD, `CALL` statement, general rules 11 and 12 (p. 432).
- `IS OMITTED`, GnuCOBOL:
  - GnuCOBOL Manual 3.2-dev (`reference/gnucobol/gnucobol-manual.pdf`): searched for "omitted"; only `OMITTED` in the reserved words and the exceptions EC-PROGRAM-ARG-OMITTED, EC-FUNCTION-ARG-OMITTED, EC-OO-ARG-OMITTED; no condition.
  - OpenCOBOL 1.1 Programmers Guide (2009, `reference/gnucobol/opencobol-programmers-guide.pdf`), 6.1.4.2.2, note 6, p. 6-6: an `OMITTED` class condition, whose identifier "must be a LINKAGE SECTION item defined on the USING clause".
  - cobc 3.2, `-std=default` and `mf`, measured 2026-12-25: `OMITTED`, a trailing argument left out, a parameter passed on while omitted, and `NULL` `BY REFERENCE` are omitted; `IS OMITTED` of a `WORKING-STORAGE` item, of an item under a parameter and of a `LINKAGE` item not in `USING` compiles without a message; a main program with `USING` is refused ("executable program requested but PROCEDURE/ENTRY has USING clause").
- `IS INSTANCE OF`, Micro Focus: HRLHLHPDF60M (Enterprise Developer 2.1 in English; Enterprise Developer 2.1 to 11.0 and Visual COBOL 2.3 Update 2 to 11.0 in Japanese). General rule 2 (`FACTORY` without `ONLY`) tells only of "the factory of the class named by class-name-1", while rule 4 adds "and not one of its subclasses": the factory of a subclass is refused there.
- `IS OMITTED`, passing on (review of T0426): general rule 1c of HRLHLHPDF60L names no way of passing, and FCD 14.10.4 general rule 12 excepts only use "as an argument"; so with Micro Focus a whole parameter passed on `BY CONTENT` or `BY VALUE` is omitted too.
- `IS OMITTED`, GnuCOBOL, measured again 2026-12-25 (cobc 3.2, `-std=default` and `mf`), for the points `UCA001` and `UCA002`:
  - an omitted parameter passed on `BY REFERENCE`: omitted; `BY CONTENT`: "attempt to reference invalid memory address (signal)"; `BY VALUE` was not reached;
  - `NULL` `BY REFERENCE`, `BY CONTENT` and without either, a `BASED` item without an address, a `LINKAGE` item not in `USING` without an address: omitted.
  - `SET ADDRESS` of a parameter (second review of T0426): an omitted one given the address of a `WORKING-STORAGE` item is no longer omitted, and passed on `BY REFERENCE` the program called gets that item; one that was there, set to `NULL`, is omitted, and passed on it arrives omitted.
- Micro Focus versions, searched in `reference/micro-focus/` for "omitted-argument" and "instance-of" and for the sentence "The simple conditions are" (lrpdf6, lhpdf609):
  - with the omitted-argument condition: Net Express 4.0 and Server Express 4.0 (lrpdf6), Server Express 4.0 SP1 to 5.1 WP2, Net Express 5.0 and 5.1 WP1, Mainframe Express 3.0 (lhpdf609, lhpdf60l); the instance-of condition: lhpdf60m of the same books, and "Instance-of Condition" in lrpdf6 of Net Express 4.0 and Server Express 4.0;
  - without either: COBOL 3.2 for HP MPE/iX 5.0 (language-reference-44), Object COBOL 4.1 and 4.1.20 for UNIX, Object COBOL Developer Suite 4.1.40 and 4.2, Net Express 3.0 and 3.1, Server Express 1.0 to 2.2 SP1, Mainframe Express 2.5 SP1 (lrpdf6: "relation, class, condition-name, switch-status, and sign conditions").
- The NilObject: "A null object handle is always taken to refer to the NilObject" (10.6.1 of "OO Programming with Object COBOL"); its class "nil" inherits from Base (`class-id. nilobject ... inherits from base`, nil.cbl of Personal COBOL for Windows 1.1, `reference/micro-focus/personal-cobol-1.1/`).

<a id="mf-cobdir-place"></a>
## Micro Focus: where cobol.dir and cobopt are in COBDIR, and directives.mf

The pages of the versions name different places. For some versions no page was found. Conclusion: [options.md](../dialects/compatibility/options.md).

- `cobol.dir` in `$COBDIR`: system-reference-1-39 of COBOL for UNIX (HP MPE/iX 5.0, COBOL 3.2); cycobc of Server Express 4.0 SP2 (10.2.6.2.1), 5.0 and 5.1 (9.2.6.2.1); FAQ SX02007 of amc.rocketsoftware.co.jp for Server Express; HHBUCHCOMP09 of Enterprise Developer 2.1, 2.2, 2.2 Update 1 and 2.3.
- `cobol.dir` in `$COBDIR/etc`: HHBUCHCOMP09 of Enterprise Developer 2.2 Update 2 and 2.3 Update 1, of Visual COBOL 2.3 Update 2 and of 3.0 to 11.0; dee1742952353017 of 12.0. So the page of 2.3 disagrees with those before and after it.
- `cobopt`: `$COBDIR/cobopt` in system-reference-1-39; `$COBDIR/etc/cobopt` in cycobc of Server Express 4.0 SP2, 5.0 and 5.1.
- `COBOPT` as the path of a file: cyaenv and cycobc of Server Express 4.0 SP2, system-reference-2-78; dbedb2 of Server Express 2.0.11 and 2.2 SP1 (`COBOPT=pathname/filename`).
- `directives.mf`: a technology preview in 9.0 (GUID-F4E050FE, GUID-6CA90745, GUID-10EA0775); ocv1760453527613 of 10.0, abv1742951388503 of 11.0, yqb1776857029111, chw1776857187575 and syf1742953090009 of 12.0. Not in the Japanese contents of 8.0. The Japanese pages of 10.0 and 11.0 are not on amc.rocketsoftware.co.jp (404), and GUID-BC811861 of 11.0 in Japanese does not name it; iqb1742952353169 of 11.0 in English does.
- Searched for a place of `cobol.dir` without result: `reference/micro-focus/` of Object COBOL 4.1, Net Express 3.0 to 5.1, Server Express 1.0 to 4.0 SP1; `cycobc.htm` and HHBUCHCOMP09 under VC21, VC22, VC22U1, VC22U2, VC23 and VC23U1 of amc.rocketsoftware.co.jp (not there).
- What the pages of `directives.mf` leave open: no `@root` in any folder, `@root` after a block (`mfcrown lint` warns of it, quc1743088039063 of 12.0), a directive before the first pattern, several on a line, a source outside the folder, configurations in several folders, a variable which is not set. Searched without result:
  - the pages of 9.0 to 12.0 named above, with their order (yrq1743705125260, kdj1743377586382, iqb1742952353169), folders (syf1742953090009, acq1743705956004, eab1743378350130), format (tqm1743705955857, cdq1761133693009, edi1742953089859, chw1776857187575), examples (oex1742953089935) and configurations (pby1745568686328 of 11.0 and 12.0; none in 9.0 and 10.0);
  - the extension for Visual Studio Code (GUID-73AE92B6: "follow the editorconfig style") and the specification of `.editorconfig` 0.17.2;
  - Bing, Google, DuckDuckGo and Yahoo! JAPAN for `directives.mf` with `MFCROW_DISABLE`, `MFCROW_CONFIG` or `@root`; the forum of Rocket Software; GitHub, where the samples of Rocket Software have `@root` first and one directive a line.
- What parts the folders of COPYPATH:
  - semicolons alone: HRCDRHCDIRCQ in Japanese of 2.1 to 11.0, the English pages of 7.0, 8.0 and 9.0 (mqm1743705986778_1), and rhcdircq of Server Express 5.1 WP2;
  - semicolons on Windows, colons on UNIX: avm1743378378012_1 of 10.0, mtq1742953117195_1 of 11.0 and 12.0. No page tells what a colon is on UNIX before 10.0.
- `set` in `cobopt`: 10.2.2.1.1 and 10.2.2.1.2 of cycobc (Server Express 4.0 SP2), system-reference-1-39 and system-reference-2-78, with COBCPY as the example. For `COBOPT`, 10.2.2.1.2 tells that the shell puts in `$COBDIR` and `$HOME` in double quotes, and not in single ones. None tells what `cob` does with a `$`, quotes or a space which reach it, or with a second variable on a line.
- MFCROW_DISABLE: `Y` or `N`, by default `N`, in omy1763463770907 of 12.0; `true` in yqb1776857029111 of 12.0. No page tells of other values.

<a id="mf-cobdir-list"></a>
## Micro Focus: files of directives and a COBDIR with several paths

No page tells whether `cobol.dir`, `cobopt` or a file which `USE` or `DIRECTIVES` names is looked for in each path of `COBDIR`. Conclusion: [options.md](../dialects/compatibility/options.md).

- `cobol.dir`, all of one folder: "the COBOL system directory indicated by the COBDIR environment variable" (system-reference-1-39 of COBOL for UNIX, HP MPE/iX 5.0); 10.2.6.2.1 of cycobc, Server Express 4.0 SP2; HHBUCHCOMP09 of Enterprise Developer 2.1 to 11.0 and Visual COBOL 2.3 to 11.0.
- `cobopt`: 10.2.2.1.1 of cycobc, Server Express 4.0 SP2, and system-reference-1-39 name one file, `$COBDIR/etc/cobopt` or `$COBDIR/cobopt`.
- Files of directives: the current directory and "the COBOL system directory" (HHBUCHCOMP0A of Visual COBOL 8.0; HRCDRHCDIR2R of 2.1 to 11.0).
- `COBDIR` itself: one path in cyaenv of Server Express 4.0 SP2 and in system-reference-2-73; a list in 1.12 of prwrit, Object COBOL 4.1 (`;`), in 2.2.1.2 of prcall, Server Express 2.0 (`:`), and in the FAQ NX03001 of amc.rocketsoftware.co.jp (`C:\NetExpress\Base\Bin;C:\Myprgs`), for called programs.
- Looked for along the list by their own pages: `cobsql.dir` (dbcsql of Net Express 3.0; vpw1742952351254), `mfextmap.dat` (BKFHFHNAMES017), `fhredir.cfg` (18.2.1.2 of fhfsha, Object COBOL 4.1) and `mftools.cfg` (13.4 of pracon, Object COBOL 4.1). They do not tell of the files of directives.
- Searched in `reference/micro-focus/`: the 721 pages with `COBDIR` and the 410 with `cobol.dir`, for several, multiple, 複数, colon, コロン and along near them.
- Web, in English, Japanese and Chinese, for `cobol.dir` or `cobopt` with `COBDIR` and several paths: Bing and Yahoo! JAPAN give the pages above and the forum of Rocket Software, whose thread "COBDIR Issue" (11802) says that `COBDIR` is to be the place where the product is installed and that `cobol.dir` is recognized in the current directory and in `%COBDIR%\etc`; it tells of no list. Google gives two pages of uvsoftware.ca, which do not tell either. Bing gave nothing with `site:docs.rocketsoftware.com`.

## Micro Focus: the file handler configuration file and IDXFORMAT (T0416, 2026-12-25)

The 2.3 pages give the name of the file and its options, but not where `extfh.cfg` is; that is taken from the pages which tell it ([execution.md](../dialects/compatibility/execution.md#the-file-handler-configuration-of-micro-focus)).

- Fetched: the File Handling Guide of Visual COBOL 2.3 Update 2 for Eclipse (`https://www.amc.rocketsoftware.co.jp/manuals/VC23U2/Eclipse/<page>`), 96 pages: BKFHFHCNFG*, GUID-E050FCC9, GUID-040699E3 and its tags, HRFLRHEXFH0P with a page for each of the 71 options (HRFLRHEXFH0Q to HRFLRHEXFH32, GUID-*); in `reference/micro-focus/visual-cobol-2.3-u2-ja/`.
- Where the file is: BKFHFHCNFGU002 of 2.3 Update 2 names only EXTFH and the default name. 6.1 of fhcnfg of Server Express 4.0 SP2 (UNIX): EXTFH, `COBDIR/etc/extfh.cfg`, the current folder. BKFHFHCNFGU002 of Visual COBOL 8.0: the same on UNIX; on Windows EXTFH, the current folder, `%COBDIR%\etc\extfh.cfg`. Net Express 3.0 and 3.1 (fhcnfg) name only EXTFH.
- A COBDIR with several paths: no page tells whether `extfh.cfg`, `cobconfig` or `cobopt.cfg` is looked for in each of them.
  - Read for `extfh.cfg`: BKFHFHCNFGU002 of Visual COBOL 4.0 to 11.0 (`https://www.amc.rocketsoftware.co.jp/manuals/VC<version>/Eclipse/`) and Enterprise Developer 8.0 to 11.0, which have the same two orders and speak of one folder; that of 3.0 names no COBDIR, that of 2.3 is not on the mirror (404). fhcnfg of Net Express 3.0 and 3.1, Server Express 1.0 and 2.0 and of REUZE 6.0d name no COBDIR; fhexfh of Object COBOL 4.1 does not name COBDIR for this file, only for others (`$COBDIR/src/extsm`, `xfhfcd.cpy`).
  - COBDIR itself: one path in cyaenv of Server Express 4.0 SP2 and 5.0 (`COBDIR= pathname`); `[;] path-name [; path-name ] ...` in 1.12 of prwrit, Object COBOL 4.1, where a leading `;` puts the current folder first; `set COBDIR=C:\NetExpress\Base\Bin;C:\Myprgs` in FAQ NX03001 of amc.rocketsoftware.co.jp (Net Express). HRENRHENVV01 of Enterprise Developer 2.1 to 11.0 and Visual COBOL 2.3 Update 2 to 11.0 gives only "The location of the COBOL system directory" and tells of no list.
  - Other files are looked for along the list: called programs (1.12 of prwrit; 2.7.1 of prcall, Server Express 4.0 SP2), the files of Dialog System (dcprog, Net Express 3.0), `mfextmap.dat` (BKFHFHNAMES017) and `xfh2btr.cfg` (fhbtrv, Object COBOL 4.1).
  - Web, in English, Japanese and Chinese, for `extfh.cfg` with `COBDIR` and a list or an order: Google, Bing and Yahoo! JAPAN give the pages above, the FAQ CB05002 and SX02007 and white_paper_072.pdf of amc.rocketsoftware.co.jp, a thread of the Rocket forum (4334) and one of Tek-Tips (845081), none of which tells of a list. The pages of 9.0 on docs.rocketsoftware.com opened empty, KM000019651 of portal.microfocus.com asks for a login, and DuckDuckGo asked for a captcha.
- Comments: no page of the format (GUID-040699E3, the tag pages, fhcnfg of Server Express 4.0 SP2 and Net Express 3.1) tells of comment lines; only the striping options are said not to depend on case ("ストライピングオプションでは、大文字小文字を区別しません", fhcnfg of Server Express 4.0 SP2).
- Striping (review of T0416): BKFHFHCNFGS008 of 2.3 Update 2, which was fetched but not first read as an option page, has six more options, MAXSTRIPEDIGITS (2), MAXSTRIPEFILES (16), MAXSTRIPESIZE (1 GB, 1,073,741,824 bytes), STRIPE-x (no default), STRIPENAMETYPE (0) and STRIPING (OFF), and says "ストライプ化オプションでは、大文字と小文字を区別しません"; BKFHFHCNFGS009 writes them as `Striping=on` and `Stripe-1=dir2`. HRFLRHEXFH15 says IDXFORMAT 17 to 21 cannot be under [XFH-DEFAULT].
- IDXFORMAT: "0" is "オペレーティング システムのデフォルトの形式 (8 と同等)" in the directive (HRCDRHCDIR3N, 2.3 Update 2 to 11.0) and in the option (HRFLRHEXFH15); the directive wins over the file. HRCDRHCDIR3N also says that IDXFORMAT"2" cannot be used with ANS85.
- The tools: curl against the amc mirror; the table of contents (`tocView.html`) of VC23U2 gives 404, so the pages were followed from BKFHFHCNFGU002 by their links.

## Micro Focus: IDXFORMAT of EXTERNAL files

No page tells which program's `IDXFORMAT` an EXTERNAL indexed file is opened with when the programs which describe it differ, so such runs are refused ([execution.md](../dialects/compatibility/execution.md#the-file-handler-configuration-of-micro-focus)).

- The EXTERNAL clause (HRLHLHPDF409, Visual COBOL 2.3 Update 2) requires the same external name and record lengths, and refers to the manuals of file handling for EXTERNAL files.
- The File Control Entry (HRLHLHPDF209, 2.3 Update 2) and the same entry of COBOL for UNIX 5.0 (`user-guide-63.htm`) require only some clauses, such as PADDING CHARACTER and the keys, to be the same for an external file connector; no directive is named.
- IDXFORMAT (HRCDRHCDIR3N, 2.3 Update 2) can be set anywhere with `$SET` and says nothing of EXTERNAL files. The local File Handling pages of 2.3 Update 2, Enterprise Developer 11.0 and Visual COBOL 8.0 (`BKFHFHNAME*`, `HHFLCHNAME*`) treat only external file names (ASSIGN TO EXTERNAL), not the EXTERNAL clause.
- Web, through Playwright (headless Chromium) on Bing, DuckDuckGo and Google, 2026-12-25: "IDXFORMAT EXTERNAL file Micro Focus", "IDXFORMAT 指令 EXTERNAL ファイル", "IDXFORMAT 外部文件 Micro Focus", "Micro Focus EXTERNAL file connector compiled with different directives", "site:docs.rocketsoftware.com EXTERNAL files file handler FCD shared programs", "外部ファイル結合子 指令 Micro Focus 索引ファイル 形式". Google returned no results to the headless browser. The hits were the IDXFORMAT pages (directive and option), SimoTime pages, FCD pages and the Rocket community post "Scope of inline usage of IDXFORMAT" (2015), which combines the directive, `$SET` and `extfh.cfg` in programs without EXTERNAL files; none treats an EXTERNAL file.

<a id="browser-search-t0435"></a>

## The missing Language References, searched with a browser (T0435, 2026-12-25)

A search with a real browser (the Playwright MCP tools, headless Chromium) found nine manuals that the earlier searches with curl, the Wayback CDX and WebSearch had missed. They are listed in [reference/README.md](../../reference/README.md) (rows marked T0435). Nothing was found for Micro Focus levels 2 to 9 and 13 to 15, COBOL 3.2 and 3.2J, Fujitsu NetCOBOL 13 and the Hitachi 標準仕様編. A browser with a window found more ([below](#missing-manuals-browser)), a Language Reference with the language of level 14 among it.

Found:

- Micro Focus Net Express 3.0 J: the Language Reference and Additional Topics as PDFs, with their diagrams (`amc …/manuals/NE/books/Language_Reference.pdf`, `Language_Reference_Additional_Topics.pdf`). amc's `support/manuals.asp` lists both under "3.0 J". The earlier records only show that the folder `NE` answers 403.
- Micro Focus Net Express 4.0 J: the Language Reference as a PDF (`NE40/books/bklr.pdf`, 741 pages, May 2003). Found from a Yahoo! JAPAN hit on `NE40/books/bkmc.pdf`. A probe of all `bk??.pdf` names gives 16 books, the same as `manuals.asp`.
- ACUCOBOL-GT 9.2.5: the whole Reference Manual and Appendices B and F on docs.rocketsoftware.com (map `QjVsiGgw1dSZ_0w6TnJ99g`), found by its search API (`/api/khub/clustered-search`).
- ACUCOBOL-GT 10.0, 10.0.1 and 10.2: the help CHMs in the Wayback Machine, cut at 5 MiB. `hh.exe -decompile` still gives the 239 Reference Manual pages of each, all of them whole.
- IBM Enterprise COBOL 3.1 (SC27-1408-00), 3.3 (SC27-1408-02) and 5.1.1 (SC14-7381-02): `publibfp.dhe.ibm.com/epubs/pdf/igy3lr00.pdf`, `igy3lr20.pdf` and `igy5lr11.pdf`.
- Fujitsu NetCOBOL V13.0.0 リリース情報 (B1WD-3695-01Z0): the release information, not the language reference.

Engines (2026-12-25):

- Google: `/sorry/` with HTTP 429 (a captcha) at the first query; not bypassed.
- DuckDuckGo: a captcha ("Select all squares containing a duck"), both `html.duckduckgo.com` and `duckduckgo.com`; not bypassed.
- Bing (`www.bing.com`, `cn.bing.com` with `ensearch=1`, `setlang=en-US&cc=US`): it answers, but with results that have nothing to do with the query (Netflix, GEICO, Hikvision, a DAC review) for every COBOL query, so it was not used.
- Yahoo! JAPAN (Google's index): it works. About 90 queries in English, Japanese and Chinese were run as same-origin fetches from its results page. Once it gave empty pages for a while, and the queries were run again.

Queries on Yahoo! JAPAN, and what they gave:

- With `site:amc.rocketsoftware.co.jp` (and `/manuals/NE40`, `NE50`, `NE51`, `NE60`, `SE22`, `SE51`, `SE60`, `VCR1`): `NE40/books/bkmc.pdf`, `NE50/books/capubb.pdf`, `NE51/Readme/00hwsw.htm`, `NE/books/*.pdf`, `SE/index.htm`. No hits for `NE60`, `SE60`, `VCR1` or `NX60`.
- "Net Express" / "Server Express" 5.1 WrapPack, 6.0, "Visual COBOL R1", "Studio Enterprise Edition" with "Language Reference", and `lhpubb.pdf`, `lrpubb.pdf`, `nx60indx.htm`: only pages already known (the NE 5.1 WP1 bundle on docs.rocketsoftware.com) or nothing on the subject.
- "COBOL/2" "Language Reference" "Micro Focus", "Micro Focus COBOL" 3.1/3.2 "Language Reference" / "System Reference", "COBOL Workbench", "Object COBOL" 4.0, Micro Focus COBOL 3.2J / 3.1J マニュアル / 言語リファレンス, マイクロフォーカス COBOL/2 マニュアル, Micro Focus COBOL 语言参考 手册: only typewritten.org (the notes of 3.2, already here), 3kranger (already here), roug.org (CIS COBOL and LEVEL II only), the archive.org lending copy of "Micro Focus COBOL for DOS, Windows and OS/2" (1993, no text), and RM/COBOL.
- `site:archive.org`, `site:bitsavers.org` with Micro Focus COBOL: nothing new. bitsavers has no Micro Focus folder.
- NetCOBOL V13 COBOL文法書 (also with `site:resources.global.fujitsu` and `site:docs.fujitsu`), "NetCOBOL" V13 "Language Reference", NetCOBOL V13 语法 手册: only the V10.2 文法書 (here), the V13 user's guide, 入門ガイド B1WD-3697, マニュアル体系 B1WD-3696 and リリース情報 B1WD-3695.
- "COBOL2002 言語 標準仕様編", `site:itpfdoc.hitachi.co.jp` 標準仕様編, "3021-3-604", "3020-3-D44", 日立 COBOL2002 標準仕様編 PDF: only the pages of 拡張仕様編, the manual lists that name 標準仕様編, and manualzz copies of other COBOL2002 books.
- "SC27-8713-04", `site:ibm.com` "Enterprise COBOL" 6.5 "Language Reference": `www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`.
- "ACUCOBOL-GT" "Reference Manual" 10.2 / "Version 10", `site:docs.rocketsoftware.com` acucobol, `site:microfocus.com` extend-acucobol: the 9.2.5 and 10.5.1 bundles on docs.rocketsoftware.com, and the pages `acuarchive` and `acumanuals<v>` on microfocus.com.

Places opened or probed directly:

- amc `support/manuals.asp` (whole page): Net Express 5.0 J, 4.0 J (16 PDFs `NE40/books/bk??.pdf`), 3.0 J (20 PDFs `NE/books/<name>.pdf`), Server Express 5.0 J, 4.0 J SP2, 4.0 J, 2.2 J and 2.0 J (`SE/index.htm`).
- amc `SE/books/`: the Language Reference that `SE/index.htm` (Server Express 2.0) links, crawled from `lrtocc.htm`: 118 pages and 544 pictures, the same bytes as `SE22/books/` (already here as `server-express-2.2-ja`) except 3 navigation pictures. So no new pictures for Server Express 2.0.
- amc `NE40/books/` with the 13 file names of `NE50/books/` (`lrpubb.pdf` and others): 404. `bklr.pdf` under `NE30`, `NE31`, `NE50`, `NE51`, `NE60`, `SE20` to `SE60`, `OC41`, `NX40`: 404. `lrpubb.pdf`, `bklr.pdf`, `lhpubb.pdf` under `NE51`, `NE51WS1`, `NE51WP1`, `NE60`, `NE30`, `NE31`, `SE40`, `SE51`, `SE60`, `OC41`, `NE41`, `NE45`, `NE40SP1`, `NE40SP2`: 404.
- docs.rocketsoftware.com: `/api/khub/maps` returns 1,000 maps, with no Net Express, no Server Express other than 5.1 WrapPack 2, and no Visual COBOL R1. `/bundle?labelkey=prod_net_express` gives its 404 page. The search API finds ACUCOBOL-GT only for 9.2.5, 10.5.0 and 10.5.1. A search for "ACUCOBOL-GT Version 9.0 / 9.1 / 10.0 / 10.1 / 10.2 Documentation Set" finds none of those versions.
- microfocus.com (with a browser): `ja-jp/documentation/extend-acucobal/acuarchive/` lists 8.1.3 and older only. `acumanuals900` to `acumanuals925`, `acumanuals1001`, `1010` and `1020` give release notes and links to CHMs or online help. `acumanuals1000`, `1030` and `1040` are 404. The 10.2 web help (`/documentation/extend-acucobol/1020/extend Interoperability Suite 10.2.0=1=Web Help 2016 (MF)=en/index.html`) redirects to opentext.com.
- Wayback CDX (it was "Temporarily Offline" at times and was asked again):
  - `supportline …/books/Acu/<v>/extend_<v>.chm`: captures for `10`, `1001`, `1010` and `925`; that of 1010 is cut at 1 MiB.
  - `www.microfocus.com/documentation/extend-acucobol/1020/`: `extend_1020.chm` and one page of the web help.
  - `documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.extendACUSuite`: 381 addresses, single pages, not fetched.
  - `microfglobal.http.internapcdn.net/…/acu/900/`: none. `supportline …/ACU/901/`: no help.
  - The CHMs of 9.0 to 9.2.4: none.
  - `www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`: none.
- www.ibm.com, with a browser: the page `docs/en/cobol-zos/6.5.0?topic=resources-download-pdfs` and `lrmvs.pdf` answer a headless browser with 403 ("IBM notice: The page you requested cannot be displayed"). One with a window gets them ([below](#missing-manuals-browser)).
- publibfp.dhe.ibm.com: `igy3lr00`, `igy3lr20` and `igy5lr11` answer 200 (fetched). `igy5lr00`, `igy5lr01`, `igy5lr10`, `igy5lr12`, `igy5lr13`, `igy5lr21`, `igy3lr01`, `igy3lr21`, `igy6lr41`, `igy6lr5`, `igy6lr50` to `igy6lr54`, `igy65lr`: 404.
- resources.global.fujitsu: `b1wd-1361/{07..10}z000/`: 404. `b1wd-36{90..95,99}`, `b1wd-37{00..15}` `/01z000/`: 3695 is リリース情報 V13.0.0, 3699 is the NetCOBOL Studio ユーザーズガイド V13.0, 3704 and 3708 are other products, and the rest are 404. Per リリース情報 and マニュアル体系 (B1WD-3696), the V13 manuals are online manuals read in the product ("NetCOBOLソフトウェア説明書" の "マニュアルの参照と検索方法").
- archive.org advanced search (title "micro focus" AND cobol, "net express", "server express", "object cobol", "cobol/2", subject "micro focus"):
  - The Object COBOL books are lending-library scans, and Personal COBOL 1.1 is on disk images.
  - The item `net-express` is a French magazine CD of 1999, not Micro Focus.
  - `MicrofocusVisualObjectCobol1.0Beta2` is a 530 MB ISO of a 1995 beta, not taken.
- www.informatik.uni-leipzig.de `…/Cobol/LangRefzOS.pdf`: the Enterprise COBOL 4.1 Language Reference, SC23-8528-00, the edition that is already here (other bytes). Not kept.

Ruled out: Google and DuckDuckGo captchas and the 403 of www.ibm.com were not bypassed. archive.today was not tried (a captcha).

<a id="netcobol-acu-hitachi-t0009"></a>

## NetCOBOL V13, ACUCOBOL-GT Appendix B and the Hitachi 標準仕様編, searched again (T0009, T0011, T0039, 2026-12-25)

The NetCOBOL V13 COBOL文法書 and the Hitachi COBOL2002 言語 標準仕様編 are not on the web: both vendors say they come only with the product. ACUCOBOL-GT Appendix B "Reserved Words" was already in `reference/`, for 8.1.3, 9.2.5, 10.0, 10.0.1 and 10.2, so it needed no search.

Found:

- **Hitachi says where the 標準仕様編 is.** The COBOL manual list of itpfdoc.hitachi.co.jp (`Pages/document_list/manuals/cobol.html`, saved as `reference/hitachi/itpfdoc-cobol-manual-list.html`) gives "COBOL2002　言語　標準仕様編" in three rows, each without a link:
  - Version 5, 3021-3-604-40, and Version 3 and earlier, 3020-3-D44-Q0: "Windows版では製品同梱のHTMLヘルプ、UNIX版ではCD-ROMマニュアルで提供しています。"
  - Version 4, 4010-1J-804-10: "CD-ROMマニュアルで提供しています。"
  - The 拡張仕様編 in the next row (3021-3-605-60) has HTML, PDF and EPUB links.
- **Fujitsu says where the V13 文法書 is.** NetCOBOL Enterprise Edition 開発・運用パッケージ (64bit) V13.0.0 ソフトウェア説明書, Linux(64), J2UL-S566-01Z0(00), July 2023 (saved as `reference/fujitsu/j2ul-s566-01z0.pdf`), 3.1 オンラインマニュアル: the manuals "製品を格納しているCD-ROMにPDF形式で格納されています", among them "NetCOBOL V13.0 COBOL 文法書 (cobrxl.pdf)". The Windows マニュアル体系と読み方 B1WD-3696-01Z0 (February 2026) says the same of its online manuals, read as "NetCOBOLソフトウェア説明書" describes.
- **The newest 文法書 on the web is V12.2.** NetCOBOL V12.2 COBOL文法書, B1WD-3442-06Z0(00), May 2020 (saved as `reference/fujitsu/b1wd-3442-06z0.pdf`). Editions -01Z0 to -05Z0 (July 2017 to August 2019) answer 200 too and were not kept; -07Z0 and -08Z0 are 404.
- **What the V13 release information says.** Table 1.2 of B1WD-3695-01Z0 (already here), "NetCOBOL V13の追加機能概要", lists four items, all about NetCOBOL Studio and the WINCBI command, with no place in the COBOL文法書. The J2UL-S566 notes 9.3.5 mention a RAISING phrase in the procedure division header, with a reference to "NetCOBOL文法書", which is no list of words either.

Engines (2026-12-25), with the Playwright MCP browser and, as other sessions moved the shared MCP browser's tab, a headless Chromium of our own (Playwright, channel `chromium`):

- Google: `/sorry/` with HTTP 429 (a captcha), in both browsers; not bypassed.
- DuckDuckGo (`html.duckduckgo.com`, `lite.duckduckgo.com`): the duck captcha; not bypassed.
- Bing: results that have nothing to do with the query (travel, French forums, zhihu) for the NetCOBOL and ACUCOBOL-GT queries; for "COBOL2002 言語 標準仕様編 予約語" pages of hitachi.co.jp and itpfdoc already known.
- Yahoo! JAPAN: about 45 queries, run as same-origin fetches from its results page.

Queries on Yahoo! JAPAN, and what they gave:

- NetCOBOL: "NetCOBOL V13 COBOL文法書", "NetCOBOL V13.0 COBOL文法書", `"NetCOBOL V13" 文法書 オンラインマニュアル`, "NetCOBOL V13 マニュアル 予約語一覧", "NetCOBOL V13 Language Reference", "NetCOBOL V13 cobwr32", "cobwr32.pdf", "cobrxl.pdf", `"cobrxl" NetCOBOL`, "NetCOBOL V12 COBOL文法書 pdf", `"B1WD-3442" COBOL文法書`, `site:resources.global.fujitsu NetCOBOL 文法書`, `site:resources.global.fujitsu "V13.0" NetCOBOL`, `site:docs.fujitsu NetCOBOL 文法書`, "NetCOBOL V13 Linux 文法書 J2UL", "NetCOBOL V13.0.0 リリース情報 Linux(64)", "NetCOBOL Enterprise Edition V13 リリース情報 J2UL", `NetCOBOL V13 "reserved words"`, `"NetCOBOL V13" "Language Reference" pdf`, "NetCOBOL 13 语法 手册 保留字", "富士通 NetCOBOL V13 文法书 下载", "富士通 NetCOBOL 予約語 V13": the V10.2 and V12.x 文法書 (B1WD-1361-03Z0, B1WD-3442-01Z0), the V13 software descriptions (J2UL-S566, B1WD-S454, B1WD-S438, B1WD-S442), 入門ガイド B1WD-3697, マニュアル体系 B1WD-3696, メッセージ集 B1WD-3682-02Z0 (V13.0), Studio B1WD-3699, the V12.2 Linux release information J2UL-2302-03Z0, docs.fujitsu product sheets, manualzz (V10.5 文法書) and Scribd (NetCOBOL for .NET 4.1).
- Hitachi: "COBOL2002 言語 標準仕様編", `"標準仕様編" COBOL2002 予約語`, "COBOL2002 予約語一覧 日立", "COBOL2002 組み込み関数 一覧 日立", `COBOL2002 "4.8 予約語"`, `"COBOL2002 言語 標準仕様編" HTML`, `"3021-3-604-40"`, `"標準仕様編" COBOL2002 HTMLヘルプ`, "COBOL2002 標準仕様編 manualzz", `site:itpfdoc.hitachi.co.jp COBOL2002 予約語`, `site:itpfdoc.hitachi.co.jp COBOL2002 組み込み関数`, "Hitachi COBOL2002 Language Standard Specifications", "Hitachi COBOL2002 reserved words list", `Hitachi COBOL2002 "intrinsic functions" list manual`, "日立 COBOL2002 保留字 列表", "日立 COBOL2002 标准规格篇 保留字", "日立 COBOL2002 内部函数", "COBOL85 言語 日立 予約語 itpfdoc", "日立 COBOL 予約語 文脈依存語 一覧": the manual list above, pages of 拡張仕様編, 使用の手引, 操作ガイド and ユーザーズガイド, manualzz copies of other COBOL2002 books, cobol.gr.jp, and reserved-word pages of other vendors.

Places opened or probed directly:

- itpfdoc.hitachi.co.jp: 操作ガイド 3020-3-D61-40, 4.10.7 予約語の設定 (`OPR20155.HTM`): the editor colours "COBOL2002", "VOS3 COBOL85" or "COBOL85" reserved words, with no list. `4010/40101J80100/OPR20162.HTM` (4.9 構文の入力を支援する機能) and `3021/3021360160/OPR20168.HTM` (4.10 オプション): no list.
- Wayback CDX: `itpfdoc.hitachi.co.jp/manuals/3020/30203D44*`, `…/30203d44*`, `…/4010/40101J804*` and `…/3021/30213604{10,20,30,40,50}/` (prefix): no captures. `…/3021/302136040*` and `…/3021360400/`: "Temporarily Offline" twice, while the same CDX answered for `3021360560`.
- resources.global.fujitsu:
  - `b1wd-{3439..3444}` with `/{01,02,03}z{000,200}/`: the V12 manuals, PDFs and HTML (`b<n>-00-00-fmatter.html`); 3442 is the 文法書, PDF only, editions 01 to 06.
  - `b1wd-{3680..3730}/01z{000,200}/`: only 3704 and 3708 (Systemwalker and List Works, HTML) besides the 3695 to 3699 already known.
  - `j2ul-{2295..2325}/{01..05}z{000,200}/`: the V12 Linux manuals (2302 release information, 2303 マニュアル体系, 2304 入門ガイド, 2305 ユーザーズガイド, 2306 メッセージ集, 2307 Hadoop, 2315 LE, 2316 CBL, 2317 MeFt/Web); none is a 文法書, and none is V13.

Ruled out: the captchas of Google and DuckDuckGo were not bypassed. The product media (HTML help, CD-ROM) were not sought.

<a id="number-in-parentheses-vs-characters-t0422"></a>
## A number in parentheses compared with characters (T0422, 2026-12-25)

`IF (N) = Z` and `EVALUATE (N) WHEN Z`, with N numeric and Z alphanumeric, are refused in Micro Focus, the ISO dialects and IBM, and the refusal now names its pages. A number in parentheses is an arithmetic expression, and a numeric operand compared with characters must be an integer data item or an integer literal.

- **Micro Focus**:
  - Comparison of Nonnumeric Operands, HRLHLHPDF60C (ED 2.1 en; ED 2.1 to 2.3 U2 ja; VC 2.3 U2 ja; VC 3.0 to 11.0 ja; VC 11.0 en Vxh3lsxQsU4dRYdy8bgVSA; VC 12.0 en ijW50SIhwvZIpfrdytckiQ): "If one of the operands is specified as numeric, it must be an integer data item or an integer literal"; "A non-integer numeric operand cannot be compared to a nonnumeric operand."
  - Japanese body, ED 2.3 ja and VC 2.3 U2 ja HRLHLHDPF608: 「一方の作用対象が数字である場合、整数データ項目または整数定数にする。」
  - That `(N)` is an arithmetic expression: HRLHLHPDF60A and HRLHLPDF603 (see the T0406 section above).
- **Other dialects**:
  - ANSI X3.23-1985 6.3.1.1.2, page VI-55: the same sentence.
  - ISO/IEC FCD 1989:2001 8.8.4.1.1.4: "The numeric integer operand shall be an integer literal or an integer numeric data item of usage display or national."
  - IBM Enterprise COBOL 4.2 Language Reference, Table 24, p. 282: the row "Native numeric items", which includes "Arithmetic expression", has no entry in the alphanumeric columns ("Blank: Comparison is not allowed").
  - OpenCOBOL 1.1 Programmers Guide 6.1.4.2.5 (p. 6-8): silent.
- **GnuCOBOL 3.2**, measured with -std=default, mf, ibm, cobol85 and cobol2002 (evidence for GC dialects only), N PIC 9(3) VALUE 12, no diagnostic:

  | Condition | Result |
  | --- | --- |
  | `(N) = Z`, Z = "012" | equal |
  | `(N) = Z`, Z = "12 " | not equal |
  | `(N) = Z`, Z PIC X(2) "12" | not equal |
  | `(N + 1) = "013"` | equal |
  | `EVALUATE (N) WHEN (Z)`, Z = "012" | equal |

  So cobc compares the value as if moved to digits of its own size. The GC dialect still refuses it; following cobc there is a separate runtime change.
- **Searched**: local reference/micro-focus (ED 2.1 en/ja, 2.2 to 2.3 U2 ja, VC 2.3 U2 to 12.0), reference/iso (X3.23-1985, FCD 1989:2001), reference/ibm (Enterprise COBOL 4.2, 6.4), reference/gnucobol (GnuCOBOL Manual 3.2-dev, OpenCOBOL 1.1 Programmers Guide), 2026-12-25. The local Micro Focus manuals settle the question, so no web search was needed.
- **Tests**: `arithmetic_expression_compared_with_characters_refused_hrlhlhpdf60c` (cobaltite-interp, `tests/micro_focus.rs`); `arithmetic_expression_compared_with_characters_by_dialect_vi_55` (IBM, ISO 1985 and GC, `tests/gnucobol.rs`).

<a id="length-nchar-t0443"></a>

## Micro Focus: FUNCTION LENGTH of NCHAR and DBCS items and literals (T0443, 2026-12-25)

No Micro Focus page says in so many words what LENGTH returns for an NCHAR or DBCS item or literal. For items the evidence points to characters, for NCHAR and DBCS literals nothing settles it, and COBOL 3.2 forbids DBCS arguments.

What the pages say:

- LENGTH, from Object COBOL 4.1 to Visual COBOL 11.0 (lrpdf7 of OC 4.1, NE 3.0 to 4.0, SE 1.0 to 2.2 SP1 and SE40 on amc; lhpdf70o of NE 5.0, 5.1 WP1, SE 4.0 SP1 to 5.1 WP2, SE 5.1 ja; HRLHLHPDF70O of ED 2.1 en and 2.1 to 11.0 ja; VC 11.0 `ticpU4pG~nzD4cO9Pbadsg`): "If argument-1 is an alphanumeric literal or is an elementary data item of class other than national ... the length of argument-1 in alphanumeric character positions"; national items and literals in national character positions. Argument-1 "can be a nonnumeric literal or a data item of any class or category". OC 4.1, NE 3.0 and 3.1 have the same rule in another order ("Otherwise, if argument-1 is an alphanumeric literal or an elementary data item"). The wording of NE 5.1 WP1 and ED 2.1 is the same, so 2.1 settles nothing that level 15 does not.
- LENGTH in COBOL 3.2 (Language Reference, Issue 14 April 1994, HP's reprint for MPE/iX 5.0, `language-reference-48.htm`): "the length of argument-1 in character positions", and under Arguments "For MF only: It must not be DBCS."
- The NCHAR chapter (lhedbc01 of NE 3.1 on the Wayback Machine, NE 5.1 WP1, SE 4.0 ja `atedbc.htm` on amc, SE 5.1 ja; HRLHLHEDBC01 of ED 2.1 to 11.0; COBOL 3.2 `additional-topics-45.htm`): "each "N", "B", "/" or "0" represents one 2-byte character position. Except where otherwise stated, the length of the data item for all purposes is the number of "N"s, "B"s, "/"s and "0"s"; reference modification counts "DBCS characters, not bytes"; INSPECT tallying of an NCHAR item counts "DBCS characters, not bytes" (lhedbc0w); an NCHAR literal in a VALUE clause "must not exceed the size given by the PICTURE character-string" (HRLHLHEDBC0P, lhedbc0p).
- The DBCS chapter (lhdbcs01, HRLHLHDBCS01S010, COBOL 3.2 `additional-topics-31.htm`): the same rule for "G" and "B".
- NCHAR and DBCS literals: "a fourth type of literal in addition to the nonnumeric, numeric and national literals"; "All DBCS literals can be used wherever nonnumeric literals can be used" (lhedbc01 "Category of NCHAR Literals", HRLHLHDBCS01S014). A mixed literal is alphanumeric, "not NCHAR". The N-literal under DBCS is "equivalent to the DBCS literal" (lhdbcs01, HRLHLHDBCS01S012).
- Character position: "The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY" (glossary lrglos, lhglos01, HRLHLHGLOS01). The concepts chapter writes "Extra character positions (bytes)" and "Character-Position (Byte) Storage Assignment" (lhclan, NE 5.1 WP1).
- White paper 074 of AMC Software Japan, "UTF-8 標準の Linux 上での COBOL の活用手法" (MFWPV3-2402-00MFB, February 2024, written for Visual COBOL 2.2 Update 2): it names PIC G and N USAGE DISPLAY-1 and PIC N USAGE JAPANESE/NCHAR as "２バイト文字項目"; `FUNCTION LENGTH("あいうえお")` gives 10 under SJIS and 15 under UTF-8; for the double-byte items, USAGE NATIONAL lets LENGTH "UTF-8 環境に移行後も同様に ... 文字数単位で計数させることが可能". So for those items LENGTH counts characters under SJIS. Kept as `reference/micro-focus/other-books/t0443/white_paper_074.pdf`.

Conclusions:

- NCHAR item (NCHAR"1", NCHAR"2") and DBCS item: characters. The chapter rule "for all purposes" and white paper 074 say characters. Bytes rests only on reading "alphanumeric character positions" through the glossary, and no page says bytes for these classes.
- NCHAR literal (quoted DBCS characters under NCHAR, N"..." under NCHAR) and DBCS literal (G"...", N"..." under DBCS): not settled, at every level. LENGTH names only alphanumeric and national literals. The literal chapters only say where the literals may be used. The VALUE rule measures the literal against the PICTURE size, which counts characters. White paper 074 measures only an alphanumeric literal. This makes a refused unspecified point.
- A quoted literal of DBCS characters without NCHAR is a mixed literal, which is alphanumeric: bytes (HRLHLHPDF70O; white paper 074, 10 under SJIS).
- COBOL 3.2 (`MF:COBOL-3.2`): LENGTH of a DBCS item or literal is refused ("It must not be DBCS"). For NCHAR items, "character positions" together with the chapter's "2-byte character position" reads as characters.

Searched without result (2026-12-25):

- Local `reference/micro-focus/`: every folder with a LENGTH page or an NCHAR or DBCS chapter (above), the Japanese SE 2.2, 4.0 SP1, 5.0 and 5.1 folders, the release notes of COBOL 3.2.20 and 4.0.5 (DG/UX) and 3.2 (Sun), the COBOL 3.2 Getting Started and Compatibility Guide, `VC_compatibility_nxsx_vc8.0.pdf` and the 196 AMC FAQ pages of T0424. None says what LENGTH returns for an NCHAR or DBCS operand. BYTE-LENGTH (VC 11.0) is defined in bytes and says nothing of LENGTH.
- amc.rocketsoftware.co.jp with curl: `manuals/SE40/atdbcs.htm`, `SE40/atedbc.htm`, `SE40/lrpdf7.htm`, `SE40/prnals.htm`, `SE50/prnals.htm` (各国語対応 chapter: nothing on LENGTH), white papers 059 (Unicode: only ULENGTH) and 074 (above).
- microfocus.com `documentation/net-express/nx31books/atedbc.htm`, `atdbcs.htm`: 404 to curl and 403 to WebFetch. Wayback (`web.archive.org/web/2010id_/…`, captures of 2021-06-22) gives both, with the same text as NE 5.1 WP1.
- WebSearch: "Micro Focus COBOL FUNCTION LENGTH PIC N NCHAR returns bytes or characters" and "Micro Focus COBOL PIC N NCHAR LENGTH関数 バイト数 文字数". The hits were the LENGTH, LENGTH-AN, BYTE-LENGTH, NCHAR and DBCS pages listed above, and IBM pages.
- Browser (Playwright MCP, headless Chromium):
  - Yahoo! JAPAN: `"PIC N" "LENGTH" 関数 NCHAR Micro Focus COBOL`, `site:amc.rocketsoftware.co.jp LENGTH "PIC N"`, `COBOL 日本語項目 "FUNCTION LENGTH" バイト数 文字数 PIC N`, `site:amc.rocketsoftware.co.jp whitepaper ２バイト文字項目 LENGTH`. They gave the SE 4.0 `atdbcs.htm`, SE 5.0 `prnals.htm` and white papers 059 and 074, plus Hitachi, IBM and Fujitsu pages. The last query gave no hits.
  - Bing: `"FUNCTION LENGTH" "PIC N" NCHAR "Micro Focus"` and `Micro Focus COBOL PIC N NCHAR LENGTH 函数 字节 字符`. The results had nothing to do with the query (Zhihu, Microsoft, Wikipedia).
  - Google and DuckDuckGo were not tried because they show captchas (T0435).

## Micro Focus: INVOKED AS in a call prototype (T0450, 2026-12-25)

No Micro Focus manual defines `INVOKED` in a call prototype (`PROGRAM-ID. ... IS EXTERNAL`). Every page that defines it puts it in a method interface definition inside an external class, with `<SELF>` in each signature. The program form of `DSLANG.CPY` (Dialog System, 1994) was early-release syntax, enabled by the directive `EARLY-RELEASE`, and no manual describes it.

What the pages say:

- Method Interface Definition (HRLHLHOOXT08 of ED 2.1 en and ED 2.1 to 11.0 ja, diagrams HRLHLHOOXT08IMG and 09IMG, 2.1 to 12.0; lrooxt of Object COBOL 4.1, NE 3.0 to 4.0, SE 1.0 and 2.0; lhooxt08 of Mainframe Express 3.0): "A method interface definition must be nested within an external class." "The INVOKED phrase, shown in the format above, may optionally be included in the header just before the terminating period." "The words <OBJECT>, <SELF> and <THIS> are equivalent. One of them must be present once and only once in each verb-signature."
- Requirements-based Vocabulary (oprbvo, chapter 13 of the Object COBOL Programmer's Guide, SE 2.0 and SE 4.0 SP2; the Japanese Net Express OO Programming book on amc, chapter 20): "Each vocabulary is defined by an external class." "<SELF> must always appear once (and only once) in the interface definition." The examples are all methods.
- PROCEDURE DIVISION header, format 2, the only format of a call prototype (HRLHLHDPF602 of ED 2.1, diagram HRLHLHPDF604IMG, 2.1 to 12.0): "Format 2 can only be used in a program in which the EXTERNAL clause is specified in the Program-ID paragraph, that is a call prototype." The diagram ends with GIVING or RETURNING and the period: no `INVOKED`.
- Call Prototypes (HRLHLHCPRO01U905 of ED 2.1): "a Data Division with a Linkage Section, a PROCEDURE DIVISION header, and optional ENTRY statements". No signature.
- COBOL 3.2 (Language Reference, Issue 14 April 1994, HP's reprint, `language-reference-81.htm` and `-82.htm`): `INVOKED` has the key "MFER  Word reserved as part of Early Release syntax". The notes of 3.2 (`changes.1`, Sun and DG/UX) list it among the words that "The new MFOO directive causes ... to become reserved".
- `EARLY-RELEASE` (cyadir of Object COBOL 4.1 and SE 1.0 to 2.0.11 SP1): "Enables support for Early User Syntax", default `NOEARLY-RELEASE`. The 3.2 notes: "Enables use of the following Micro Focus Early User Syntax support: CALL prototypes, OMITTED parameter and TYPEDEF phrase." Early-release features "will not have undergone full testing or have full documentation" (`earlfeat.1` of 3.2.20) and "are documented in on-disk supplements" (Getting Started of 3.2, HP's reprint, `getting-started-12.htm`). The supplements of 3.2.20 (Sun and DG/UX) describe only GNT Animator.
- `DSLANG.CPY` itself ("(c) Micro Focus Limited 1994", in the corpus `shujuuu/kello`): "This is an Early Release feature ... do not rely on these features being supported in future products", and "Compile your program including the directives 'MFOO EARLY-RELEASE'". Its prototypes have no `<SELF>`.

Conclusion: a refused unspecified point is the reading the manuals support. The documented `INVOKED` breaks two rules of HRLHLHOOXT08 in a program prototype (external class, `<SELF>`), and the syntax the copybook needs is behind `EARLY-RELEASE`, which Cobaltite already refuses because no page says which syntax it adds (option-effects.md). Today it is accepted only because programs have it. The PM decides whether it stays accepted for parsing (as `unguaranteed`, warning) or is refused at the default level.

Decided (T0476): the point `UCA017`, refused by default; `unguaranteed` accepts it with a warning naming HRLHLHOOXT08; `measured` refuses. See [unspecified behaviour](../unspecified-behaviour.md#registered-points).

Searched without result (2026-12-25):

- Local `reference/micro-focus/`: grep for `INVOKED`, `verb-signature`, `vocabulary`, `dslang` and `EARLY-RELEASE` over all folders (ED and VC 2.0 to 12.0 en and ja, NE 3.0 to 6.0, SE 1.0 to 6.0, OC 4.1 and 4.2, Mainframe Express 2.0 to 3.0, the COBOL 3.2 and 4.0.5 notes, HP's COBOL 3.2 reprint, the PCW 1.1 class library sources and copybooks). Only the pages above have `INVOKED`; PCW 1.1 has the word only in comments and in a data name; no page names `DSLANG`.
- amc.rocketsoftware.co.jp with curl: `support/manuals.asp` and all 50 PDFs it links (NE 4.0 `bk*.pdf`, NE 5.0 `*pubb.pdf`, `manuals/NE/books/*.pdf`, the Dialog System books among them). `INVOKED` only in the Language References (method interface definition, reserved words), the Migration Cookbook (reserved words) and OO Programming (vocabulary chapter, methods).
- typewritten.org: the directory of COBOL 3.2 for Solaris has only the eight on-disk notes already in `reference/`.
- microfocus.com `documentation/reuze/60d/dcprog.htm` (Dialog System, Programming): nothing on vocabularies. `nx30books/dcprog.htm`: 404.
- Wayback CDX (`supportline.microfocus.com/*dslang*`, `microfocus.com/*dslang*`, `microfocus.com/documentation/*vocab*`, `typewritten.org/Manual/*MicroFocus*`): no captures, or "Temporarily Offline".
- WebSearch: `"dslang.cpy" Dialog System`, `Micro Focus "INVOKED AS" "program-id" "is external" call prototype vocabulary`, `"INVOKED AS" COBOL "Dialog System" OR "DS-CNTRL" vocabulary copybook`, `"invoked as" "early release" Micro Focus COBOL 1994`. Call prototype and Dialog System pages, none with `INVOKED`.
- Browser (Playwright MCP, headless Chromium) and Yahoo! JAPAN with curl:
  - Yahoo! JAPAN: `"INVOKED AS" COBOL "program-id" external`, `dslang.cpy`, `"INVOKED AS" COBOL ボキャブラリ プロトタイプ`, `"invoked as" "requirements-based vocabulary" program`, `"INVOKED AS ==" COBOL`, `"INVOKED AS" COBOL 调用原型`, `"INVOKED AS" site:amc.rocketsoftware.co.jp`, `"INVOKED AS" site:docs.rocketsoftware.com`, `"INVOKED AS" site:web.archive.org`, `"INVOKED AS" "early release" COBOL`, `"INVOKED AS" "is external" COBOL`, `"invoked as" "program-id" vocabulary "Dialog System"`. Hits: the NE OO Programming PDF (above), a Scribd copy of the OO programming book (methods), GnuCOBOL, IBM, Fujitsu and Hitachi pages, and unrelated pages.
  - Bing (`"INVOKED AS" "is external" COBOL "program-id"`, Chinese and US markets): unrelated results.
  - Google and DuckDuckGo: captchas, not bypassed.

## COBSQL: "Constants in a Value clause" (T0448, 2026-12-25)

No manual says what "Constants in a Value clause" means. Literals and figurative constants are ruled out. Read with Micro Focus's own terms, it most likely means level-78 constants or their names in a VALUE clause, but no page confirms this. Oracle's own guide, from 8.1.6 on, shows a level-78 entry in a program that Pro\*COBOL precompiles.

Found:

- The item is in every version, always without an example. The wording of the list changes:
  - Server Express 2.0 `dbcsql.htm`: "Pro\*COBOL 8.x rejects some MERANT Micro Focus COBOL language extensions, data definitions and section headings: ... Constants in a Value clause".
  - Net Express 3.1 `dbcsql.htm`: "Some Micro Focus COBOL language extensions, data definitions and section headings are rejected by Pro\*COBOL 8.x: ... Constants in a Value clause".
  - Enterprise Developer 2.3 ja `BKDBDBCSQL`: 「Value 句の定数」.
  - Visual COBOL 12.0 usv1742952511467: "Pro\*COBOL 8.x (or later) rejects some Rocket COBOL language extensions, data definitions and section headings".
- Micro Focus calls level-78 entries the constants of the VALUE clause:
  - "The VALUE clause defines the value of constants, the initial value of working storage and local storage items, and the values associated with a condition name" (Visual COBOL 12.0, The VALUE Clause, t62PrCl8FDmbM3_1MLt2iA).
  - "Format 3 can be used only in a constant-name entry" (Net Express 3.1 LRM `lrpdf4.htm`, Constant-Name Rules).
- A constant-name may replace a literal in any VALUE clause: "A constant-name may be used wherever a literal appears in a format" (Net Express 3.1 `lrclan.htm`), and "can be used wherever a literal is allowed" (Visual COBOL 12.0, Constant-names, sCuf~87RxfV~V5EqX8y_MQ).
- In the Japanese pages 定数 is also how "literal" is translated, so they do not settle the question either. For example, COBCH1007 "VALUE literal size size1 > data item size size2" is titled "VALUE 句の定数サイズ" (Visual COBOL 5.0 ja, HRERRHSERRKK).
- Pro\*COBOL accepts literals and figurative constants in a VALUE clause:
  - "You can initialize host variables, except pseudo-type host variables, using the VALUE clause", with `VALUE "SCOTT"` (Pro\*COBOL Programmer's Guide 8.0.5, 3-18).
  - `VALUE ZERO` is used inside the DECLARE SECTION of the sample program QUERY (same guide, 2-17).
- Pro\*COBOL 8.1.6 and later accept a level-78 definition, pointers, EXTERNAL items and the Thread-Local-Storage Section in the main source file. The sample `orathrd2.pco` ("Precompile with THREADS=YES") has `78 MAX-LOOPS VALUE 10.`, `USAGE POINTER`, `USAGE THREAD-POINTER OCCURS MAX-LOOPS`, EXTERNAL items and a `THREAD-LOCAL-STORAGE SECTION`. It is in the Pro\*COBOL Programmer's Guide 8.1.6, 12-15; 19 and 26, 12.5 "Multithreaded Example", 12-12. Also, 8.1.6 "New Features": "declarations for host variables are now allowed in the LOCAL-STORAGE and THREAD-LOCAL-STORAGE sections" (10.2 guide, What's New). No Oracle page shows a constant-name inside the VALUE clause of another item.
- Host variables may have only levels 01 to 49 and 77 ("Level Numbers", 8.0.5 3-6; 19, 2.2.18). A level-78 entry is not a host variable, so this rule does not touch it.

Searched without result (2026-12-25):

- Local `reference/micro-focus/`: the other COBSQL pages of Visual COBOL 12.0 (qzy1742952329320, mwm1742952510851, vpw1742952351254, zir1742952510930, czc1742952511148, cpe1742952510998, znh1742952511316, wsr1742952511382, pda1742952467598, fvj1742952479855, xcr1742952469651, udl1742952469882): nothing on constants or VALUE. Also the 73 COBSQL and CSQL pages of Visual COBOL 11.0 ja, and the COBSQL chapters of Net Express 3.0, 3.1 and 4.0, Server Express 2.0 and 4.0 SP2: none of them explains the item.
- Local `reference/oracle/`: the Pro\*COBOL Programmer's Guides 8.0.5, 8.1.6, 9.2, 10.2, 19, 23 and 26, the 8.0.3 HTML guide, and the readme files of Pro\*COBOL 1.8 and 8.0.5 (w27, w28). Searched for level 78, constant, VALUE clause, pointer and Local-Storage. The only related readme entry is bug 571777, "An error was produced when FALSE was used in the VALUE clause of a variable declaration".
- WebSearch: `"Constants in a Value clause" Pro*COBOL` and `Pro*COBOL level 78 constant VALUE clause PCC error Micro Focus`. The hits were Micro Focus and other vendors' VALUE clause pages; nothing from Oracle about level 78.
- Browser (Playwright MCP, headless Chromium):
  - Yahoo! JAPAN: `"Value 句の定数" Pro*COBOL` gave amc VALUE 句, COBCH1007 and the VC 4.0 page "Oracle 8 および Micro Focus COBOL" (`BKDBDBCSQLU002`, the same list). `"Pro*COBOL" "level 78" OR "78 level" precompiler` and `Pro*COBOL COBSQL 常量 VALUE子句 78` gave Oracle's guides (8.1.5, 9.2 ja, 12.1 ja, 26), the amc pages "Oracle を使用する際の考察事項" and SE40 `dbcsql.htm`, and introductions: nothing new.
  - Bing: `"Pro*COBOL" "78" level constant COBSQL rejected`. The results had nothing to do with the query.
  - Google and DuckDuckGo were not tried because they show captchas (T0435).
- Wayback Machine: not needed, as the Net Express 3.1 and Server Express 2.0 and 4.0 SP2 COBSQL pages are already in `reference/`.

## Micro Focus: the copybooks of the XML Extensions, searched again

The text of `lixmlrpl.cpy`, and with it what each XML Extensions statement turns into, is still not found: it ships only with the product (`sample/xmlext`). The books do give the text of the two smaller copybooks, the layout of `lixmlall.cpy` and part of `lixmldef.cpy`, which the record of 2026-12-23 ([micro-focus.md](micro-focus.md#mf-xml-extensions)) had missed.

What the books give (Visual COBOL 11.0 ja, book GUID-94C902E2; the same in the Visual COBOL 2.2 XML Extensions User's Guide and the RM/COBOL XML Extensions User's Guide 12.20):

- `lixmltrm.cpy`, its whole text: `Display "Status: " XML-Status.`, `Perform Display-Status.`, `XML TERMINATE.`, `Perform Display-Status.` (GUID-4119B965 "アプリケーションの終了"; RM 12.20 p. 102 "Application Termination").
- `lixmldsp.cpy`, its whole text: the paragraph `Display-Status.` with `If Not XML-IsSuccess`, `Perform With Test After Until XML-NoMore`, `XML GET STATUS-TEXT`, `Display XML-StatusText`, `End-Perform`, `End-If.` (GUID-AAA1CAEE "状態情報の表示"; RM 12.20 p. 101 "Displaying Status Information").
- `lixmlall.cpy`: a `REPLACE` statement whose operands are `COPY "lixmlrpl.cpy"`, then `COPY "lixmldef.cpy"`; `lixmlrpl.cpy` holds "the operands of the REPLACE statement needed to define the XML statements, but not the REPLACE statement itself" (GUID-5C5BE432 "REPLACE 文の考慮事項", GUID-A1EA9089 "文の定義"; RM 12.20 pp. 99–100).
- `lixmldef.cpy`: the group `XML-data-group` (GUID-889B3758); in Micro Focus `XML-Status PIC S9(4) COMP-5`, `XML-OK VALUE XML-WarningLimit THROUGH XML-StatusNonFatal`, `XML-Status-Edited PIC +9(4)`, `XML-MoreFlag PIC X COMP-X`, `XML-Flags PIC X(4) COMP-X`, and `XML-COBOL-Version` "Used by XMLSetVersion"; RM/COBOL has another layout (`PIC S9(4) Sign Leading Separate`, `XML-OK VALUE XML-Success THROUGH …`, no `XML-Status-Edited`). The constant-names (`XML-TraceOffV` and the like, the flag and whitespace-flag names) are named on the statement pages, without their values except the trace flags 0, 1, 3 (GUID-2F057417).
- Entry points of xmlif, only from trace output: `XMLImportFile` (GUID-2F057417 "XML TRACE"); `XMLTrace`, `XMLSetVersion`, `XMLInitialize`, `XMLExportFile`, `XMLTerminate` (RM 12.20 p. 87, XML TRACE). The trace shows that `XML INITIALIZE` calls `XMLSetVersion` before `XMLInitialize` and that the call carries the source line and program. The arguments of the `CALL`s are not given.

So the statements cannot be expanded exactly from the books: the refusal at the copybook stays (compatibility execution.md, XML Extensions).

Searched without the text of `lixmlrpl.cpy` (2026-12-25):

- Local `reference/`: the 218 pages of GUID-94C902E2 in `micro-focus/visual-cobol-11.0-ja/` (titles of every page, every page with `CALL`), `rm-cobol/rm-cobol-12.20-xml-extensions.pdf` (`lixml`, `CALL "`, `xmlif`, `entry point`).
- Visual COBOL 2.2 XML Extensions User's Guide (PDF, 142 pages): from the Wayback Machine, capture 2024-07-18 of `https://www.microfocus.com/documentation/visual-cobol/VC22/Visual_COBOL_XML_Extensions_Users_Guide.pdf` (the capture of 2024-02-29 is cut at 1 MiB; fetched in two ranges). Same text as the 11.0 book. Kept as `reference/micro-focus/visual-cobol-2.2-xml-extensions.pdf`.
- microfocus.com: the VC 2.2 and VC 4.0 PDFs, the RM/COBOL 12.14 PDF and extend ACUCOBOL-GT 9.2.5 GUID-FD5AFA62 "COPY Files Simplify Coding" all redirect to an opentext.com 404 page; the Wayback Machine has no capture of GUID-FD5AFA62 and none of liant.com or acucorp.com under `*xml*` (CDX, once "Temporarily Offline").
- amc.rocketsoftware.co.jp `support/manuals.asp`: no ACUCOBOL-GT or RM/COBOL books; the ED 2.3 English page GUID-5C81B0F3 has the same text as 11.0.
- docplayer.net (an older RM/COBOL guide): the host does not resolve.
- grep.app (code search of GitHub): Vercel checkpoint, "无法验证您的浏览器" (code 29); not passed.
- WebSearch: `"lixmlrpl.cpy"`; `"XMLInitialize" OR "XML-Initialize" xmlif CALL cobol "lixmldef"`; `site:docs.rocketsoftware.com ACUCOBOL-GT XML Extensions "COPY Files Simplify Coding"`. Only manual pages (amc, microfocus.com, docs.rocketsoftware.com, the RM PDFs).
- Browser (Playwright MCP, headless Chromium):
  - Yahoo! JAPAN: `"lixmlrpl"`, `"lixmldef.cpy"`, `"lixmlall" github`, `"lixmlrpl" ACUCOBOL`, `"==XML INITIALIZE=="`, `"XML EXPORT FILE" CALL xmlif`, `"lixmlall.cpy" REPLACE`, `"lixmlrpl.cpy" 内容`, `"lixmltrm.cpy"`, `"lixmldsp.cpy"`, `"XML-data-group" "XML-Status" PIC`. Only manual pages of amc and docs.rocketsoftware.com; no copy of the copybooks.
  - Bing: `"lixmlrpl.cpy"` and `"lixmlall.cpy" REPLACE` (en-US): unrelated results.
  - Google ("unusual traffic") and DuckDuckGo (image challenge) showed captchas; not passed.

## Micro Focus: the BASIS mechanism (T0483, 2026-12-25)

The Language References define the BASIS mechanism the same way from COBOL 3.2 (HP's reprint for MPE/iX 5.0) to Visual COBOL 12.0. From 5.0 on they add that it needs `PREPROCESS(BASIS)`. No page says how a text-name finds its file beyond "a unique external file-name ... Lower case is translated into upper case", nor what happens when a number is missing or the subject program is out of order. The conclusion, as T0484 built it, with the points which stay open: [input](../using/input/README.md#the-basis-mechanism).

What the pages say (the same text in all the versions listed):

- The BASIS Mechanism (HRLHLHCOMP0C of ED 2.1 en, ED 2.1 to 11.0 ja, VC 2.3 U2 to 11.0 ja; VXx5lDb2L5_aJr7hhpO9UQ of VC 12.0; lrcomp 18.2 of Object COBOL 4.1, NE 3.0 to 4.0, SE 1.0 to 4.0, Mainframe Express 2.5; lhcomp0c of SE 4.0 SP1 to 5.1, NE 5.0, Mainframe Express 3.0, Reuze 6.0d; `language-reference-68.htm` of COBOL for MPE/iX 5.0): the edit control file and the subject program are "two files"; "valid for fixed-format source only"; the three statements "must be in upper case" and each on a single line; the subject program needs "numeric sequence numbers in ascending order"; the code "cannot be animated since there is no source file for reference".
- From 5.0 (ED and VC 5.0 to 11.0 ja, VC 12.0 en): "To use the BASIS mechanism, you must specify the BASIS preprocessor directive: PREPROCESS(BASIS) or P(BASIS)." Absent from 2.1 to 4.0 and from every older book.
- The BASIS Statement (HRLHLHCOMP0D, diagram HRLHLHCOMP01IMG; vTyNVv4vLDFqVfCDM8LkGA of 12.0): first line of the edit control file; BASIS anywhere in columns 1 to 66; an optional sequence number in columns 1 to 6, followed by a space; text-name "defines a unique external file-name which conforms to the rules for user-defined words. Lower case is translated into upper case"; the literal "conforms to the operating system rules for file-names".
- The DELETE Statement (HRLHLHCOMP0E, HRLHLHCOMP03IMG; XgQvFVBOD_q4sctJW7NFmA): 6-digit subject-sequences or ranges `n-m`, the comma "mandatory"; the lines after it "are inserted in place of the last statement omitted".
- The INSERT Statement (HRLHLHCOMP0F, HRLHLHCOMP12IMG; Eyib1hIrzBjB2zK04Q40MQ): a positive integer; the lines go after that line; "At least one COBOL statement must immediately follow".
- General rules (HRLHLHCOMP0C): a DELETE "wholly within area B ... not followed by a valid subject-sequence or subject-sequence-range, is treated as a COBOL DELETE statement"; ascending order within each DELETE and over the whole edit control file.
- Sequence Numbers (HRLHLHCPRO01U979; pC9tH3utSDBy8Ten9JuDQw of 12.0): "must be both numeric and in ascending order through the program"; SEQCHK checks the order.
- Messages: COBCH0019 "BASIS line number sequencing error", "the statement DELETE 100-60 is incorrect" (puk1742953141611 of the 12.0 Messages; HRERRHSERR0Y of VC 11.0 ja; 0019 of `classic/emsynt.htm`, SE 4.0 SP2 ja); COBCH0537 "BASIS mechanism (BASIS, DELETE or INSERT)", a flagging message without text (ibt1742953177594; HRERRHSERRDO).
- Preprocessors: "REPLACE ... BASIS mechanism ... are not supported by the Compiler when a preprocessor is active and must be handled by the preprocessor" (prprep 17.3.3 of Object COBOL 4.1, 16.3.3 of SE 4.0 SP2 classic, `system-reference-1-74.htm` of MPE/iX 5.0); the CP preprocessor "does not show the effect of BASIS" (HRPPRHPREP0F of VC 11.0 ja, prprep 17.4.1); a preprocessor whose output another one reads is nested in that one's directives (HRPPRHPREP0F, `P(COBSQL) END-COBSQL P(CP) ... ENDP`).
- Reserved words (HRLHLHARES01U005 of VC 3.0 and 11.0 ja): BASIS and INSERT are reserved only with OSVS, DOSVS, VSC2, COBOL370, MVS, OS390 and ENTCOBOL; the pages carry the OSVS and VSC2 icons; MPE/iX 5.0 says "For OSVS and VSC2 only".

Searched without result for the file of a text-name, a missing sequence number, an unordered subject program, lines between BASIS and the first INSERT or DELETE, and the directive before 5.0 (2026-12-25):

- Local `reference/micro-focus/`: every folder with the pages above, plus grep over all folders for `edit control file`, `編集制御ファイル`, `BASIS` with `COBCPY`, `COPYEXT` or `copyfile`, `PREPROCESS` with `BASIS`. Only the pages above, and the CP preprocessor pages.
- amc.rocketsoftware.co.jp with curl: PREPROCESS (HRCDRHCDIR56) of ED 2.1, ED 2.3, ED 2.3 U1, VC 2.3 U2, ED 3.0, VC 4.0, VC 5.0 and VC 11.0, SEQCHK (HRCDRHCDIR5W) and the 22 integrated-preprocessor pages HRPPRHPREP01 to 1B of VC 11.0 (`VC23U2/html/` answers 404): BASIS only in HRPPRHPREP0F. `manuals/NE/books/Error_Messages.pdf` (Japanese, its fonts not extractable here). `ED23U1/ed23indx.html` is only a frameset.
- docs-be.rocketsoftware.com: the 12.0 Messages, COBCH0019 and COBCH0537 (above).
- microfocus.com: Reuze 6.0d `lhcomp0c` to `lhcomp0f` (same text). The English 2.3 to 5.0 pages (`VC23/EclWin`, `VC30/DevHub`, `VC40/EclWin`, `vc50/DevHub`, `ed30`, `ed40`) only redirect.
- Wayback Machine (CDX and `available` for `microfocus.com/documentation/reuze/60d/lhcomp0*`): "Temporarily Offline".
- WebSearch: `"PREPROCESS(BASIS)" Micro Focus COBOL`; `Micro Focus COBOL "BASIS statement" "edit control file" text-name file COBCPY`; `"BASIS メカニズム" COBOL 編集制御ファイル`. Manual pages of Micro Focus and IBM only.
- Browser (Playwright MCP, headless Chromium):
  - Yahoo! JAPAN: `"BASISメカニズム" OR "BASIS メカニズム" COBOL` (amc HRLHLHCOMP0C, HRLHLHDSNI01U970, HRLHLHCPRO01U979, HRERRHSERRDO, the NE error message PDF, IBM COBOL for Linux BASIS); `"BASIS statement" "text-name" "Micro Focus" COBCPY` (COPY statement pages, IBM, unrelated).
  - Bing: `"BASIS mechanism" "edit control file" COBOL` (en-US: no results); `"BASIS" "edit control file" COBOL COBCPY OR COPYEXT` and `COBOL BASIS 语句 INSERT DELETE 序列号 Micro Focus` (unrelated results).
  - Google ("unusual traffic", 429) and DuckDuckGo (image challenge): captchas, not passed.
- Not evidence for Micro Focus and not used: IBM's BASIS statement (basis-name from a library), which the hits also showed.

## Micro Focus 2.1 to 2.3: filename mapping of levels 16 to 18 (T0495, 2026-12-25)

Levels 16 to 18 (Enterprise Developer, Visual COBOL and COBOL Server 2.1 to 2.3 Update 2) map every element of the name, by `dd_`, as Server Express 4.0 SP2 and 3.0 to 11.0 do. Their path lists are apart by `;` on UNIX too; only COBOL 3.2 uses `:`. The pages name `DD_` only in the list of Windows environment variables, so `DD_` after `dd_` on UNIX still rests on mgfile of Server Express 4.0 SP2, as for levels 19 to 24. On Windows, 2.1 to 5.0 read the configuration file from `COBCONFIG_`, not `COBCONFIG`.

What the pages say (all in `reference/micro-focus/`; the conclusions and the changes are in the task T0495):

- ファイル名マッピング, BKFHFHNAMEU002 of Visual COBOL 2.3 Update 2: the steps of 3.0 to 11.0, with a table for Windows and one for UNIX; only `dd_`.
- The one page ファイル名, `BKFHFHNAME`, of 2.1, 2.2, 2.2 Update 1 and 2, 2.3 and 2.3 Update 1: the same steps, for Windows only.
- 複数パス, BKFHFHNAMES009 of 2.3 Update 2: "UNIX： dd_dir=/a/b;/c/d;", with the notes on OPEN INPUT, I-O, EXTEND and OUTPUT and on SEARCHONCREATE (HRFLRHEXFH29, default OFF). The same `;` on UNIX in fhname of Server Express 1.0, 2.0, 2.2, 4.0 SP1 and SP2, 5.0 and 5.1 WrapPack 2, and in BKFHFHNAMES009 of 11.0.
- 環境変数 (Windows), HRENRHENVV01 of 2.1 to 2.3 Update 2: "DD_ ファイル名マッピングを定義する環境変数を識別するために使用されます". COBDATA "システムで使用するために予約されています" in 2.1 to 2.2 Update 2; from 2.3 on, the text of 11.0 (`;` on Windows, `:` on UNIX). `COBCONFIG_`, as in 3.0, 4.0 and 5.0; `COBCONFIG` from 6.0.
- 環境変数 (UNIX), BKCYCYAENV of 2.1 to 2.3 Update 2: COBCONFIG and COBDATA, no `dd_` or `DD_`.
- 実行時構成, HRRTRHRTCF00 and HRRTRHRTCF01 of 2.3 Update 2: "COBCONFIG_ (Windows) または COBCONFIG (UNIX)". No default path.
- 外部ファイル名割り当て, BKFHFHNAMES006 of 2.3 Update 2: everything up to the last hyphen is ignored, as in 11.0.
- 強制ファイル名マッピングの例, HHFLCHNAME06 of 2.3 Update 2: `$file1`, then `dd_file1`, then `file1`, then the file `$file1`.
- 相違点のサマリー, GUID-B5925E0B of 2.3 Update 2, and the pages under it: no change of filename mapping from Server Express or Net Express.
- 環境変数：アルファベット順, GUID-F0C24B4E of 2.3 Update 2: COBDATA "各項目はセミコロンで区切られます", naming no platform. HRENRHENVV01 of the same version names one per platform, and so does cyaenv of Server Express 4.0 SP2 (`COBDATA=pathname[:pathname]...`).

Searched without result (2026-12-25):

- amc.rocketsoftware.co.jp with curl: `support/manuals.asp`; the TOCs `tocViewVC.html` of ED21, ED22, ED22U1, ED22U2, ED23, ED23U1 and VC23U2 and `tocView.html` of ED23U2, walked for ファイル名, マッピング, 環境変数, COBDATA, COBCONFIG, SEARCHONCREATE, `dd_`, 移行 and アップグレード. No other page names `DD_`. VC23U2 has no `mf-toc.html` (404), nor HRENRHENVV02 or 03; ED23 `html2/BKCYCYAENV.html` is 404.
- microfocus.com/documentation: every URL redirects (301), to OpenText.
- Wayback Machine (CDX): `microfocus.com/documentation/visual-cobol/VC23*` has 184 captures, none of a filename mapping page in English. The help files `VC_23u2HF9_for_Eclipse_for_UNIX.chm`, `VC_23u1HF3_…` and `VC_23_HF4_…` are each cut off (about 5 MB of 22.6 MB; Common Crawl) and cannot be opened. `enterprise-developer/ed23*`: no capture. Queries over `supportline.microfocus.com/*` and `microfocus.com/documentation/*` with a filter answered "Temporarily Offline".
- WebSearch: `"Visual COBOL 2.3" "Filename Mapping" dd_ environment variable "Multiple Paths"`. Hits were pages of VC 3.0 to 10.0 (microfocus.com, now redirected), with the same text.
- Browser (Playwright MCP, headless Chromium):
  - Yahoo! JAPAN: `"dd_" ファイル名マッピング "複数パス" COBOL UNIX` gave amc pages already read (SE40 fhname, ED22 BKFHFHNAME, ED90 and VC23U2 VS2015 BKFHFHNAMEU002). `"DD_" "dd_" "Server Express" OR "Visual COBOL" filename mapping environment variable` gave SE50 cyconf and cyaenv, docs.rocketsoftware.com Filename Mapping of ED 9.0, VC 5.0 HRENRHENVV01, VC23U2 HODD00COMP (Net Express coexistence: `COBCONFIG` or `COBCONFIG_`), and the Rocket forum thread "dd_ variable" (2016, on where to set it, nothing on case).
  - Bing (`"DD_" "dd_" filename mapping "Visual COBOL" UNIX "multiple paths"`): unrelated results (Chinese market).
  - DuckDuckGo: image challenge, not passed. Google: not tried (captcha, T0435).

<a id="mf-3-2-file-mapping"></a>

## Micro Focus 3.2: external file-name mapping (T0243, 2026-12-25)

COBOL 3.2 documents its file-name mapping: chapter 11 of its System Reference, Volume 1. It is the mapping of 2.3 of fhname of Object COBOL 4.1 in substance, with a few differences, so level 10 need not borrow 4.1's page (the rule as done, and what is refused: [execution.md](../dialects/compatibility/execution.md#environment-variables-of-files-for-micro-focus)).

- The book: Micro Focus COBOL System Reference, Volume 1, HP part B2433-90044, "Edition Issue 2 April 1994" (`system-reference-1-2.htm`), the "COBOL System Reference (Issue 2, April 1994)" listed by `main.1` of COBOL 3.2.20 for Solaris. Volume 2 is B2433-90046, the same issue.
- Pages: Vol 1 p. 51 "Operation" of chapter 11 (dd_, `DD_`, the first element, `.` written `_`, multiple paths with `:`, the search orders, `%NLS%`, `&`, `$`, pipes, COBDATA); p. 59 data file assignment; Vol 2 p. 19 `setenv` in the run-time configuration file, "`$COBDIR/cobconfig` if COBCONFIG is undefined"; Vol 2 p. 72 COBDATA ("the initial colon indicates that the current directory is to be searched first").
- Earlier the book was not found because T0238 probed BB243390044 with a wrong suffix; the index `http://www.3kranger.com/HP3000/mpeix/doc3k/` lists BB243390044.15145 and BB243390046.15153.

Searched (2026-12-25):

- Local: `reference/micro-focus/cobol-3.2-sun/` (`main.1`, `changes.1`, `file.1`: dd_LPT1, cobcap replaced by file-name mapping, error 188 and 75 for long paths, a reference to "External File-name Mapping"), `cobol-3.2.20-dgux/`, `cobol-4.0.5-dgux/`, the five other books of the HP reprint (User Guide, Compatibility Guide), `object-cobol-4.1/fhname.htm`.
- 3kranger.com: all 94 pages of BB243390044.15145 and 105 of BB243390046.15153 (fetched, now in `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/`). BB243390045.15145, BB243390045.15146 and BB243390046.15147: 404.
- amc.rocketsoftware.co.jp, VC23U2/Eclipse: BKFHFHNAMEU002 (every element, `dd_` only, `$`, `$$`), BKFHFHNAMES009 (multiple paths written with `;` on UNIX too, `dd_dir=/a/b;/c/d;`), S010, S002, S004 to S006, U010, S011, S012 (fetched). No Japanese COBOL 3.2 manual on the site or elsewhere.
- WebSearch: `"Micro Focus COBOL" 3.2 "file-name mapping" dd_ COBDATA "System Reference"` (fhname pages of REUZE, Net Express 3.0/3.1, Object COBOL 4.1, ED 2.3; no 3.2 page); `Micro Focus COBOL 3.2J ファイル名マッピング dd_ 環境変数 COBDATA` (the File Handling environment variable pages of Visual COBOL 5.0 to 10.0; nothing of 3.2J).
- Browser (Playwright MCP, headless Chromium): Yahoo! JAPAN `"Micro Focus COBOL" "System Reference" "File-name Mapping" 3.2` (one hit: BB243390044.15145/59.htm, the same book) and `Micro Focus COBOL 3.2 ファイル名マッピング dd_` (cyaenv of SE 4.0, HRENRHENVV01 of VC 5.0, unrelated pages); Bing `"Micro Focus COBOL" "3.2" "External File-name Mapping"` (zh-CN results, unrelated); DuckDuckGo showed an image challenge, not passed.

## Micro Focus: ELSE and WHEN OTHER without statements, THEN for THAN (T0463, 2026-12-25)

The books of compiler messages settle both: without statements the compiler assumes `CONTINUE`, and `THEN` stands for `THAN`. See [compatibility](../dialects/compatibility/README.md#else-and-when-other-without-statements-and-then-for-than-of-micro-focus).

- COBCH1113 (HRERRHSERRN6 of Enterprise Developer 2.3, `ED23/html`, and 11.0, `ED110/Eclipse`): "Imperative statement missing - CONTINUE assumed"; the program "contains a conditional statement not followed by an imperative statement".
- COBCH0676 (HRERRHSERRHC of the same): "THEN used instead of THAN". HRLHLHPDF60A of 2.3 Update 2 and 11.0: "THEN may be used instead of THAN".
- Found through the table of contents of Enterprise Developer 11.0 (`toc.tsv`, the messages COBCH0001 on), searched for `ELSE`, `WHEN OTHER`, `THAN` and `無条件文`; also seen there: COBCH0585 "Imperative statement missing" (HRERRHSERREZ), which does not tell when it is given instead of COBCH1113.

## Micro Focus: address names of COPY PREFIXING, BINARY (n) with fewer bytes (T0463, 2026-12-25)

The address names which HRLHLHCOMP02 lists among what `PREFIXING` changes are Hitachi's, and Micro Focus has no syntax that defines one; `BINARY (n)` with fewer bytes than the picture needs stays refused, now as the point UDT046.

- アドレス名 on HRLHLHCOMP02 of Visual COBOL 8.0 and 11.0 and Enterprise Developer 11.0 is the only use of the word in the Japanese books here (grep of `visual-cobol-*-ja`, `enterprise-developer-*-ja`).
- Hitachi COBOL2002 言語 拡張仕様編 (3021-3-605-60), 15.2.1 (p. 308): "アドレス名は，利用者定義語である … データ記述項の作業場所節または局所場所節で，ADDRESSED 句を指定することによって定義される". `ADDRESSED` is in no Micro Focus book here (grep of `reference/micro-focus`), and the grammar takes it only for Hitachi.
- HRLHLHPDF40Q of Visual COBOL 11.0: the number of bytes may be smaller than, equal to or larger than what the 9s of the picture need; nothing on a number that does not fit. TRUNC (HRCDRHCDIR73) cuts only to the digits of the picture.

## Micro Focus: level 78 constants with offsets outside the LINKAGE SECTION, LENGTH OF a table (T0463, 2026-12-25)

No page tells where the records outside the LINKAGE SECTION and EXTERNAL records are placed, nor whether `LENGTH OF` an item with `OCCURS` is one occurrence or the table; both are now the points UDT047 and UDT048.

- HRLHLHPDF40R of Visual COBOL and Enterprise Developer, and lrpdf4 of Net Express 4.0, Server Express 2.0 and Object COBOL 4.1: `NEXT` and `START OF` count from the start of the level 01 item in the LINKAGE SECTION and EXTERNAL records, elsewhere from the start of the DATA DIVISION or of the LOCAL-STORAGE SECTION.
- ALIGN (HRCDRHCDIR14) only puts items of levels 01 and 77 on boundaries; nothing tells what is between records.
- `LENGTH OF`: "the size of the storage allocated for" the item (HRLHLHPDF40R, lrpdf4); the special register: "the current number of bytes of storage used by" it (HRLHLHCLANU020, lrclan). Neither names an item with `OCCURS`.

<a id="mf-3-2-tunables"></a>

## Micro Focus 3.2: run-time tunables (T0503, 2026-12-25)

COBOL 3.2 has 14 run-time tunables of its own, on p. 19 of ch 26 of its System Reference Vol 2; the manuals of 3.2 settle what most of them do. Two values stay the point `URR044`, and the lines which no page tells how to read are `URR043`.

- The list: p. 19 of the System Reference Vol 2 (B2433-90046, BB243390046.15153/19).
- `isam_open_key_check=TRUE`, settled: the keys are checked at OPEN (p. 19); a conflict of fixed file attributes makes the OPEN unsuccessful (rule 6 of OPEN, p. 58 of the Language Reference, BB243390047.15064); keys are fixed file attributes (glossary, p. 85); the status is 39 (p. 80); the check came with 1.3 and "is configurable" ("ISAM Key Check", release notes `cobol-3.2-sun/changes.1.html`). Run as an OPEN here does, with 39.
- `isam_open_key_check=FALSE`, the default: "Specifies whether or not the key descriptions specified in the program should be verified with those in an existing file during open processing" (p. 19), so the keys are not verified at OPEN. Searched for what OPEN and later I/O then do with a file whose keys do not match: p. 19, the index of Vol 2 (p. 105, which points only to p. 19), the Language Reference (pp. 58, 80, 85) and "ISAM Key Check" in `changes.1.html` (which says only that 1.2.0 did not check fixed-length files). None tells it: such an OPEN is refused (T0527), as with NOKEYCHECK (HRCDRHCDIR3Z).
- `same_proc_excl_detection=TRUE`, settled: OPENs of the same run unit get the checks which OPENs of other run units get ("Detection of multiple OPENs", `changes.1.html` and `cobol-3.2.20-dgux/man2-changes.html`; User Guide p. 35, BB243390049.15066/35; Vol 1 p. 30, BB243390044.15145/30), which is "file locked", 9/065 (User Guide p. 36). Refused as not done here: the checks inside the run unit.
- `long_filenames=FALSE`, open: p. 59 of Vol 1 (BB243390044.15145/59) tells for a name too long only "a file status error" with FILE STATUS and the fatal error 188 without; no status code.
- `command_line_linkage=FALSE`, open: p. 19 and Passing the Command Line, User Guide p. 18 (BB243390049.15066/18), the page the index points to, tell only what TRUE gives the Linkage Section.
- `isam_block_size`: p. 19 allows 512, 1024, 2048 and 4096 (2048 giving nodes of 1536 bytes); p. 54 of Vol 2 and `file.1.html` name only 512, 1024 and 4096. It changes only what is on the disk, so all four are taken.
- Lines (`URR043`): ch 26 (pp. 17-19) says errors end the run-time system, not whether an unknown name is one; it gives 80 characters only for comments, "including any new-line"; it says "integer" only. COBCONFIG in App L (p. 70) and the index (p. 105) point only to these pages; the release notes say only that cobconfig replaced cobcf.
- Searched also: all 105 pages of Vol 2 and 94 of Vol 1 for `cobconfig`, `tunable` and the names of the tunables; the release notes of 3.2 (`cobol-3.2-sun/*.html`, `cobol-3.2.20-dgux/*.html`). 14.3 and 14.4 of cyconf (octal and hexadecimal numbers, unknown names left out) are of Server Express 4.0 SP2, not evidence for 3.2.

## SQLERRD(1): Pro\*COBOL and Db2 for z/OS (T0473, 2026-12-25)

Pro\*COBOL documents no value for `SQLERRD(1)`: every guide from the Oracle Precompilers 1.8 to Pro\*COBOL 26 says "This field is reserved for future use", and the same of `SQLERRD(2)`, `(4)` and `(6)`; `SQLERRD(5)` holds the parse error offset. For Db2 for z/OS the documents conflict, in Db2 12 and Db2 13 alike: the SQL Reference table says each of `SQLERRD(1)` and `SQLERRD(2)` contains the rows of a static scrollable cursor, the Application Programming and SQL Guide says that together they form a double-word value, `SQLERRD(1)` the high-order word.

Found:

- Pro\*COBOL, section "SQLERRD" (8.3.4.5): "SQLERRD(1) This field is reserved for future use. SQLERRD(2) This field is reserved for future use." in the Programmer's Guides 8.0.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2, 19 (p. 8-9), 23 (p. 8-9) and 26, and in the Programmer's Guide to the Oracle Precompilers 1.8 (`ch08.htm`, "SQLERRD"). Japanese 19 and 26: 「このフィールドは、将来の使用に備えて確保されています。」 (`error-handling-and-diagnostics.html`, GUID-FC85E714-9147-4B58-A6FD-D54FA4710920). Figure 8-2 declares `05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMPUTATIONAL.` without VALUE.
- Pro\*COBOL 19, 8.3.3.4 "Parse Error Offset": "an offset is stored in the SQLCA variable SQLERRD(5)"; 1.8 `ch08.htm`: "SQLERRD(5) This field holds an offset that specifies the character position at which a parse error begins".
- Db2 12 SQL Reference SC27-8859-02, Table 236 "Fields of SQLCA" (p. 2423): SQLERRD(1) "For a sensitive static cursor, contains the number of rows in a result table when the cursor position is after the last row (that is, when SQLCODE is equal to +100)"; SQLERRD(2) the same sentence. The FETCH statement (pp. 2040–2041): "The number of rows of the result table are returned in the SQLERRD1 and SQLERRD2 fields of the SQLCA" (AFTER, LAST, ABSOLUTE, RELATIVE).
- Db2 12 Application Programming and SQL Guide SC27-8845-02, "Determining the number of rows in the result table for a static scrollable cursor" (p. 763): "SQLERRD(1) and SQLERRD(2) together form a double-word value that contains the number of rows in the result table"; its C example prints `sqlerrd[0]` as "High-order word" and `sqlerrd[1]` as "Low-order word". Same chapter, attributes after OPEN: "These two fields together contain a double-word integer". `GET DIAGNOSTICS ... DB2_NUMBER_ROWS` is DECIMAL(31,0).
- Db2 13 online (ibm.com/docs, 2026-12-25): "Description of SQLCA fields" (`db2-for-zos/13?topic=sqlca-description-fields`) and the AP Guide page (`SSEPEK_13.0.0/apsg/src/tpc/db2z_determinenumberrowsstaticscrollablecursor.html`) have the same two texts.
- Micro Focus OpenESQL, "The SQLCA Data Structure" (Visual COBOL 12.0 iaf1742952518103, Enterprise Developer 10.0 dlo1743377749588): "SQLERRD(1) SQL server error number. SQLERRD(2) SQL server severity." (already handled: refused, `openesql.md`).

Searched without a further answer (2026-12-25):

- Local `reference/`: every file with `SQLERRD` under `oracle/` (Pro\*COBOL guides 8.0.3 to 26 en and ja, Pro\*C 19, Precompilers 1.8, Pro\*COBOL 1.8 supplement) and `micro-focus/` (OpenESQL, COBSQL, PROCOB pages of NE 3.0 to VC/ED 12.0); `ibm/db2-zos-12-*.pdf` (all `SQLERRD(1)`, `SQLERRD1`, `DB2_NUMBER_ROWS`). No Micro Focus page describes the Db2 (DB2 ECM, HCO) SQLCA beyond SQLERRD(3).
- ibm.com/docs: Db2 10 `SSEPEK_10.0.0/sqlref/src/tpc/db2z_sqlcafields.html` returned only its title.
- WebSearch: `"SQLERRD(1)" "SQLERRD(2)" "double-word" OR "doubleword" scrollable cursor number of rows result table`: the AP Guide page of Db2 10 and 12 (en, es, zh, ja), Db2 for i field descriptions (SQLERRD(2) after OPEN, other product), CLI pages.
- Browser (Playwright MCP, headless Chromium):
  - Bing: `"SQLERRD(1)" "high-order" "SQLERRD(2)" "low-order" scrollable cursor`: unrelated results.
  - DuckDuckGo: image challenge; not passed.
  - Yahoo! JAPAN: `SQLERRD(1) SQLERRD(2) ダブルワード スクロール・カーソル 行数`: the Japanese AP Guide page of Db2 12 (same text) and Oracle's プリコンパイラ guide; nothing that reconciles the two Db2 texts.

<a id="mf-cobconfig-defaults"></a>

## Micro Focus 11.0: tuners taken only with their defaults (T0528, 2026-12-25)

Six tuners of the run-time configuration file of later levels are taken only with their defaults, as their pages tell what another value is for, not what the run then gives. They are the points `URR045` to `URR050` (inventory `UDI053` to `UDI058`).

- `command_line_linkage` (`URR045`): HRRTRHRTCF05 of Enterprise Developer 11.0 and 10.0 gives the defaults FALSE (Windows) and TRUE (UNIX), the Linkage Section TRUE passes, and "このランタイム チューナーはリンクされた実行可能ファイルでのみ動作します"; cyconf of Server Express 4.0 SP2 has it with the default TRUE. Neither tells what a run which is no linked executable gets with the other value. The directive COMMAND-LINE-LINKAGE is done.
- `entry_point_mapper` (`URR046`): HRRTRHRTCF1E, with HRRTRHRTCF1F and HRRTRHRTCF1P, tells only that TRUE turns the mapper on; not where the names come from. Not in cyconf of Server Express 4.0 SP2.
- `error_on_duplicate_entry_point` (`URR047`): HRRTRHRTCF1T gives RTS 119 "Symbol redefined" when a program with a duplicate entry point is loaded; no page tells when a program is loaded in a run. Not in cyconf of Server Express 4.0 SP2.
- `intra_process_record_locking` (`URR048`): HRRTRHRTCF0S and cyconf of Server Express 4.0 SP2 leave sharing and locks of a file open twice in the process to the operating system with FALSE, without telling what it does.
- `strict_file_locking` (`URR049`): GUID-0DC41FD2 says FALSE is for backward compatibility, without the earlier behaviour. Not in cyconf of Server Express 4.0 SP2.
- `filename_quote_char` NUL (`URR050`): HRRTRHRTCF11 and cyconf give a character, default `"`; `\0` appears only as the default of `filename_escape_char` (HRRTRHRTCF12: the NUL byte as the escape; cyconf: no escape character).

Five more refusals became points on 2026-12-25 (T0543), from the pages stored in `reference/micro-focus/` (Enterprise Developer 11.0 in Japanese; cyconf of Server Express 4.0 SP2):

- `arguments_are_initial` (`URR051`): HRRTRHRTCF0P tells the arguments with TRUE for a run by a trigger (`run`, `cobrun`: argument 0 the trigger, argument 1 the main program) and with FALSE (argument 0 always the main program). cyconf of Server Express 4.0 SP2 says the same, and that with an executable argument 0 is its name whatever the tuner. Neither tells of a run which is by neither.
- `screen_cols`, `screen_lines` (`URR052`, `URR053`): HRRTRHRTCF0F and HRRTRHRTCF0G give the initial width and height of the Application Output window or the console, 0 to 255, with the defaults of the operating system for a console. Neither tells what 0 is or what happens when the console cannot have that size. Not in cyconf of Server Express 4.0 SP2.
- `acu_library` and `ansi_input_mode` are no points: GUID-DD639017 tells what aculibs gives (the external items F-ERRNO and the others, documented by ACUCOBOL-GT), and HRRTRHRTCF03 that TRUE reads keystrokes in the ANSI character set of Windows. Both are not done here.
- `isam_open_key_check=FALSE` of COBOL 3.2 (`URR054`) and NOKEYCHECK (`URR055`): searched by T0527 and T0216 (see [the tunables of 3.2](#mf-3-2-tunables); HRCDRHCDIR3Z and mgfile of Server Express 4.0 SP2). The pages tell what checked keys give, or what I/O which names a key that does not match gets, not what OPEN and other I/O do with a file whose keys do not match.

<a id="mf-rewrite-collection-literal"></a>

## Micro Focus 2.1 to 2.2 Update 2: REWRITE of a collection FROM a literal (T0531, T0536, 2026-12-25)

`REWRITE` of a collection `FROM` a literal is taken from level 16 (2.1) on, as its `KEY` literal. The picture of 2.1 to 2.2 Update 2 draws an identifier alone, but two pages of those builds show the literal, and the PM ruled to follow them at 2.1 too (T0531).

Found (all in `reference/micro-focus/`; amc = `https://www.amc.rocketsoftware.co.jp/manuals/<site>/html/<page>`):

- COBCH1644 "Cannot use KEY phrase with WRITE statement applied to lists", GUID-CE0C473B of ED22, ED22U1, ED22U2 and ED23: "you can use the KEY phrase with the REWRITE statement, which enables you to write to a specific location in your list", with `rewrite stringlist from "New item" key 2 *> but this will update list at key 2`. ED22 and ED22U1 serve the same bytes; ED21 answers 404.
- Its parent GUID-2AE60433 (COBCH1641 - COBCH1660) lists it in ED22 to ED23 (ED21: 404). The tocView.html of ED22 to ED22U2 links neither page; the feedback subject of each page dates it to its build.
- REWRITE Collection, GUID-54161CCB of 2.1 to 2.3: the example `rewrite stringList from "ITEM REWRITE" key 0`. The text is byte-identical in 2.1 to 2.2 Update 2; 2.3 differs only in whitespace.
- The picture GUID-7FC564F6: in 2.1 to 2.2 Update 2 `REWRITE identifier-1 FROM identifier-2 KEY identifier-3`; from 2.3 on (bytes of 3.0) `FROM {source-literal | source-identifier} KEY {key-literal | key-identifier}`, `INVALID KEY` and `END-REWRITE`.
- The same pattern in the sibling pages of 2.1 to 2.2 Update 2: READ Collection (GUID-07B98262, picture GUID-129A6E5F) and WRITE Collection (GUID-9F37A708, picture GUID-C13D0E12) have examples which their pictures do not draw (`read stringList into val key 0`; `write stringList from "item 0"` without the `KEY` drawn as required). The grammar takes `KEY` literal from level 16 for all four statements on the examples alone.
- What's new of 2.2 (GUID-BB691CCC), 2.2 Update 1 (GUID-D006DDF0), 2.2 Update 2 (GUID-AD5D0C55) and 2.3 (GUID-333CECD0), read from ED23: no change of the collection statements, so nothing says the literal came with 2.3.

Searched without a further answer (2026-12-25):

- `reference/`: GUID-54161CCB and the picture GUID-7FC564F6 of 2.1 to 11.0, compared by SHA256; the sibling pages GUID-07B98262, GUID-9F37A708, GUID-D45B9275 and GUID-03EEDEF5 with their pictures. `enterprise-developer-2.1-en` has no JVM collection pages. `HRLHLHCLAN01`, `HRLHLHCPRO01` and `HRLHLHGLOS01` of 2.1 and 2.2 Update 2: nothing on REWRITE of a list.
- amc with curl: `tocView.html` of ED21, ED22, ED22U1, ED22U2 and ED23, walked for 集合, コレクション, リスト, 辞書, collection, dictionary, 新機能 and COBCH16xx. Hits: the six collection-statement pages, COBCH1606 and COBCH1607 (2.1; nothing on literals), and in ED23 the what's-new subtree, with JVM COBOL support GUID-DEAFFCA6 and JVM code GUID-9D20701D: no collection change.
- microfocus.com/documentation: `visual-cobol/{VC21,VC22,VC221,VC222,VC23}/EclWin/GUID-54161CCB…` and `enterprise-developer/{ed22,ed221,ed222,ed23}/ED-Eclipse/…` all redirect to an OpenText 404.
- Wayback Machine: the availability API for GUID-54161CCB and GUID-7FC564F6 under the infocenter paths of `documentation.microfocus.com` and under `www.microfocus.com/documentation/`: no capture (23 checks) or an error (7). CDX answered "Temporarily Offline", and empty even for a known capture, so it was not usable that day.
- WebSearch: `"rewrite stringList from" COBOL`, `"REWRITE Collection 文" COBOL リスト 辞書`, `COBOL REWRITE 集合 列表 字典 "rewrite" "key 0" Micro Focus JVM COBOL`, the same with `"source-literal" "collection-identifier"` and with `Visual COBOL 2.2 collection syntax`, and `site:community.rocketsoftware.com OR site:portal.microfocus.com …`. Hits: only VC 2.3 to 9.0 copies of GUID-54161CCB, 9F37A708 and 07B98262, with the same example; no Rocket KB or community post.
- Browser (Playwright MCP, headless Chromium):
  - Google: 429, captcha. DuckDuckGo (html and JS): image challenge. Bing: unrelated Japanese-market results.
  - Yahoo! JAPAN: `"REWRITE Collection" "stringList" COBOL` gave only a 2017 book on academia.edu (not a manual of 2.x, not opened); `"REWRITE Collection 文"` gave ED23U1 GUID-CE0C473B, which led to the finding.

<a id="mf-data-without-section-header"></a>

## Micro Focus: a call prototype or method with data but without the header of its section (T0505, 2026-12-25)

Both are settled by pages, and both were already accepted; the call prototype now also takes its `ENTRY` without the header of the procedure division. The entries of a method are its local storage.

Found (all in `reference/micro-focus/`):

- Call prototypes, the example `sample.cpy`: `program-id. "c_typedefs" is external.`, then level-77 and level-01 `TYPEDEF` entries with no header, then `entry "my_C_function" using …` with no header of the procedure division. The same in HRLHLHEXAM02 of Enterprise Developer 2.1 (English) and of Visual COBOL and Enterprise Developer 3.0 to 11.0 (Japanese), lhexam02 of Mainframe Express 3.0, Net Express 5.0 and 5.1 WrapPack 1 and Server Express 4.0 SP1, 4.0 SP2, 5.0 and 5.1 WrapPack 2, and the Language Reference - Additional Topics of COBOL 3.2 (1994; the HP MPE/iX 5.0 reprint, `additional-topics-51.htm`). In 2.1 to 2.3 Update 2 (Japanese) it is HRLHLHEXAM01.
- Method data, opmeth of Server Express 4.0 SP2 ("Method Data"): "A method can also have data of its own; you can declare the following types of storage section in a method: Local storage .. Linkage".
- opclap of Server Express 4.0 SP2 (parameterized classes): the method "add" has `01 newEntry usage object reference LinkEntry.` right after `method-id. "add".`, before its `linkage section`; its other methods write `local-storage section.` (opclap of Server Express 2.0 has another example, without it).
- chararry.cbl of the class library of Personal COBOL 1.1 (1996): the method "setValue" has three level-01 entries right after `method-id.`, before its `linkage section`.
- Managed COBOL: method-specification (GUID-2D5E9319, page GUID-09EFFEEC, 2.1 to 12.0) draws `[ local-data-item ... ]` after the method header; the example of 2.1 has a data item right after `method-id`.

Searched without a further answer: opmeth of other versions is not in `reference/` (Server Express 4.0 SP2 only); the OO pages of Visual COBOL 11.0 (HRLHLHOOXT01 to 08, HRLHLHPDFX01 to 09) say nothing of the header of a section in a method.

<a id="mf-typedef-level-77"></a>

## Micro Focus: TYPEDEF at level 77 (T0549, 2026-12-25)

The manuals contradict themselves in every version from COBOL 3.2 (1994) to 12.0: the syntax rule allows TYPEDEF only at level 01, while the call-prototype example, its prose and the documented output of the supplied tool h2cpy declare the C base types as level-77 typedefs. No compiler message ties TYPEDEF to a level, so no later or more specific page settles it.

Found:

- The rule, level 01 only: HRLHLHPDF40P and HRLHLHPDF402 (Visual COBOL and Enterprise Developer 2.1 to 11.0, en and ja), `qo51SC5ugeFXC~jy9tmaWQ` and `Tfjic764VsGVq1VCOQiEog` (Visual COBOL 12.0), `4vTyLBh3YcG8IdJmgCZvbQ` (11.0 en), `lhpdf40p.htm` (Net Express 5.0), `lrpdf4.htm` (Net Express 3.0 to 4.0, Server Express 1.0 and 2.0, Object COBOL 4.1), COBOL 3.2 Language Reference p. 33 and 37 (HP MPE/iX reprint, `language-reference-33.htm`, `-37.htm`): "The TYPEDEF clause can be specified only in data description entries whose level-number is 01."
- Level 77 in the call-prototype example sample.cpy, with prose: HRLHLHEXAM02 (en 2.1, ja 3.0 to 11.0), HRLHLHEXAM01 (ja 2.1 to 2.3 U2), `E0xhRPhdpL~1Y3O2QRXHuw` (12.0 en), `lhexam02.htm` (Net Express 5.0, Server Express 4.0 SP2, Mainframe Express 3.0), Additional Topics p. 51 of COBOL 3.2: `77  int  pic s9(9)  comp-5 is typedef.` and "Level 77's that map all the basic C data types to COBOL typedefs" (ja: 「C の基本的なデータ型を COBOL の型定義にマッピングするレベル 77 のデータ項目」); the edited copy still keeps four level-77 typedefs after "Remove the level 77 data items that are not needed".
- Level 77 in the h2cpy chapter: `prh2cp.htm` of Object COBOL 4.1, Server Express 2.0 and 4.0 SP2 (ja): the output has "general COBOL typedefs that correspond to equivalent C data types", listed as `77 char pic s9(2) comp-5 is typedef.` and so on. COBOL 3.2 User Guide p. 60 (MainW.cpy of Motif): `77  data-pointer      pointer is typedef.`, `77  uns-int  pic 9(9) comp-5 is typedef.`
- No level message: the 12.0 Messages contents (`toc.json`, 1929 COBCH titles) have six that name TYPEDEF, COBCH0696, 0756, 1551, 1874, 1888 and 2405 (first clause, mainframe emulation only); none is about the level. The level messages COBCH0206, 0219, 0225, 0298 and 0344 do not name TYPEDEF. For contrast, Fujitsu NetCOBOL has JMN1693I-S 「TYPEDEF 句はレベル番号 01 の項目だけに指定できます」 (message guide, seen in a Yahoo! JAPAN snippet), Micro Focus has no counterpart.

Searched without a further answer (2026-12-25):

- Local `reference/micro-focus/`: every page with `typedef` in `visual-cobol-*`, `enterprise-developer-*`, `net-express-*`, `server-express-*`, `object-cobol-*`, `mainframe-express-*`, `cobol-for-unix-hp-mpeix-5.0`, `personal-cobol-1.1` (its `c2.cpy` uses level 01 only).
- amc with curl: the h2cpy subtree of Visual COBOL 11.0 (HHUICHH2CP02, GUID-3A2313B8, GUID-AA2B78F2, HHUICHH2CP0A, HHUIRHH2CP08, HHUICHH2CP0B, HHUIRHH2CP09, HHUIRHH2CP0A, HHUIRHH2CP0E to 0G, HHUIRHH2CP02, BKPRPRH2CP): only level-01 typedefs, the list of generic level-77 typedefs is no longer printed. Call prototypes HHCLCHCALL12, 14, 15, 17 (cbltypes.cpy, cblproto.cpy): level 01 only.
- docs-be.rocketsoftware.com: the eleven messages above (now in `reference/`), COBCH0240 (`ioq1742953157594`, about report entries).
- WebSearch: `Micro Focus COBOL "77" "is typedef" level 77 TYPEDEF`, `COBOL TYPEDEF 句 レベル 77 Micro Focus`, `"is typedef" "77" h2cpy sample.cpy c_typedefs`, `COBCH TYPEDEF level 01 error message Micro Focus "TYPEDEF" "level"`, `site:amc.rocketsoftware.co.jp TYPEDEF 77 レベル 型定義`: the pages above, isCOBOL (allows 01 or 77, other vendor), Fujitsu BS2000 (01 only, other vendor). `10252761.microfocus.com` does not resolve.
- Browser (Playwright MCP, headless Chromium): Google answered 429 (unusual traffic); DuckDuckGo (html, lite and full) an image challenge, not passed; Bing (`"comp-5 is typedef" 77`, `site:docs.rocketsoftware.com TYPEDEF "level 77" COBOL`) unrelated results; Yahoo! JAPAN `COBOL "is typedef" 77 レベル TYPEDEF句`: HRLHLHEXAM01 on amc and the Fujitsu message above.

<a id="versions-and-iso-t0015"></a>

## Second releases of ILE COBOL, ACUCOBOL-GT and NonStop, Hitachi change histories, ISO texts (T0015, T0010, T0039, 2026-12-25)

A search with a real browser (Playwright MCP, headless Chromium) and curl found three of the four T0015 sources and two openly published ISO texts; a NonStop manual of another release exists only on a third-party site. The text of ISO/IEC 1989:2023, and of 2014 as published, was not found anywhere open. The files are in [reference/README.md](../../reference/README.md) (rows marked T0015).

Found:

- ILE COBOL Language Reference V6R1, SC09-2539-06 (2008): `public.dhe.ibm.com/systems/power/docs/systemi/v6r1/en_US/sc092539.pdf`. V5R4 and V5R3 are in the same place, V7R1 is 404. Its Appendix E (p. 637) marks `COMP-5` and `COMPUTATIONAL-5` "(3)", not supported; 7.3 marks them "(1)", an IBM extension. The 7.3 manual itself lists what 7.1, 7.2 and 7.3 added ("What's New", pp. 5-7).
- ACUCOBOL-GT extend 10.1.1 and 10.2.1 release notes: the Wayback Machine has `www.microfocus.com/documentation/extend-acucobol/1011/Extend_1011_Release_Notes.pdf` (2022-11-28) and `…/1021/Extend_1021_Release_Notes.pdf` (2024-10-12). The way there was the archived page `acumanuals1021` (2020-11-25), which the earlier searches had not asked for.
  - 10.1.1, "What's New": only ECN-4483 (OEM data, `TRANSLATE-TO-ANSI` again). The rest are fixes.
  - 10.2.1, "What's New": ECN-4540 (RETURN-CODE and RETURN-UNSIGNED kept per thread), ECN-4560, ECN-4552, ECN-4577, ECN-SQL160 and ECN-SQL161. ECN-4585 changes a tree-view message. None changes the syntax.
  - The same is in Appendix C of the ACUCOBOL-GT 10.5.1 and 11.0 documentation on docs.rocketsoftware.com, "Changes Affecting Version 10.1.1" and "Changes Affecting Version 10.2.1" (map `_5rpVTQ1O1eamOr8WSvEng`, topics `vIg3UG1rCpBbNw1VsMAI1Q` and `bxIdkvQx5Nf4ynR657oQrw`). The release notes of 10.5.0, 10.5.1 and 11.0 there list only their own ECNs.
- Hitachi COBOL2002 change histories in Japanese: itpfdoc.hitachi.co.jp has the 拡張仕様編 as HTML too, with "変更内容" and "付録 各バージョンの変更内容":
  - 3021-3-605-60: `GD450003.HTM` and `GD450588.HTM` (付録D, all editions from 3021-3-605 to -50); -50: `GD450003.HTM`; -40: `GD450002.HTM`.
  - 3020-3-D45-Q0: `GD450003.HTM` and `GD450576.HTM` (付録C, A0 to P0); 3020-3-D45-J0: `GD450003.HTM` and `GD450558.HTM`.
  - So poppler-data is not needed.
- HPE NonStop: no second release from HP or HPE themselves. "HP COBOL Manual for TNS/E Programs", 520347-006 (August 2010), exists only as a Wayback copy of `nonstoptools.com/manuals/ECobol.pdf` (2015-02-20; the site answers 503), a third-party site; not used and not kept. HP's own copies of 520347-003 and -004 on `docs.hp.com/en/520347-00{3,4}/` (Wayback, 2008) are cut at about 130 KB and do not open; -005 has only a 301 of 2024. `support.hpe.com/hpesc/public/api/document/c02126620` is 862332-001 (May 2016), the first edition of the manual we have (862332-003), so no other release; not kept.
- ISO 1985, intrinsic functions: FIPS PUB 21-3 is the whole text of ANSI X3.23a-1989, "Intrinsic Function Module for COBOL" (`nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-3.pdf`). ISO 1989:1985/Amd 1:1992 adopts it. Its 42 functions are sections 2.5 (ACOS) to 2.46 (WHEN-COMPILED), with Table 1 on pp. A-30 to A-32. The scan's text layer is OCR.
- ISO 2014: ISO/IEC FCD 1989 (FCD 1.0, 2010-07-13), which SC22 posted openly as N4561 (`www.open-std.org/jtc1/sc22/open/ISO-IECJTC1-SC22_N4561_ISO_IEC_FCD_1989__Information_technol.pdf`, 901 pages). It is newer than CD 1.2 (2009). Its 8.9 reserved words and its 87 functions (clause 15, 15.7 ABS to 15.93 YEAR-TO-YYYY) are the same as those of CD 1.2. Compared with the FCD of 2001 it adds 11 functions: COMBINED-DATETIME, FORMATTED-CURRENT-DATE, FORMATTED-DATE, FORMATTED-DATETIME, FORMATTED-TIME, INTEGER-OF-FORMATTED-DATE, LOCALE-TIME-FROM-SECONDS, SECONDS-FROM-FORMATTED-TIME, SECONDS-PAST-MIDNIGHT, TEST-FORMATTED-DATETIME and TRIM.
- ISO 2023: only a list of new features. COBOL Consortium, "2023年版COBOL国際規格の新機能の概要" (W. Takagi, convener of SC22/WG4; 2024-10-08, updated 2025-05-16). It follows the list in the Foreword of the standard but leaves out the intrinsic functions and the directives. It names, among others, `B-XOR`, `B-SHIFT-L`, `B-SHIFT-R`, `B-SHIFT-LC`, `B-SHIFT-RC`, words of 63 characters, `CONTINUE` with seconds, `DELETE FILE`, `EC-I-O-WARNING`, `PERFORM … UNTIL EXIT`, line sequential files, `SUPPRESS WHEN`, `COMMIT` and `ROLLBACK`, and `USAGE … NO SIGN`.
- JIS: ITSCJ's report of 2021 says that the JIS draft which became JIS X 3002:2024 follows ISO/IEC 1989:2014, and JIS X 3002:2011 follows 2002. No JIS follows 2023. ISO has a further edition under way, ISO/IEC DIS 1989 (iso.org standard 87736).

Engines (2026-12-25):

- Google: `/sorry/` (HTTP 429) at the first query; not bypassed.
- DuckDuckGo: an image challenge on `duckduckgo.com`, and an empty page on `html.duckduckgo.com`; not passed.
- Bing: results unrelated to the query (Anna's Archive, quiz pages) for each COBOL query; not used.
- Yahoo! JAPAN: works. About 55 queries in English, Japanese and Chinese, run as same-origin fetches from its results page.

Queries on Yahoo! JAPAN, and what they gave:

- `"ILE COBOL" "Language Reference" sc09-2539`: `ibm.com/docs/…/ssw_ibm_i_71/rzasb/sc092539.pdf`, `ibm.com/docs/it/ssw_ibm_i_75/pdf/sc092539.pdf` (both 403 from here) and `public.dhe.ibm.com/…/v6r1/en_US/sc092540.pdf` (the Programmer's Guide, which led to the LR).
- `ACUCOBOL-GT 10.1.1 release notes`, `"extend" "10.1.1" acucobol`, `"10.2.1" acucobol release notes`, `"Version 10.1.1" ACUCOBOL-GT`, `"extend 10.2.1" Micro Focus`, `ACUCOBOL-GT 10.2.1 リリースノート`, `ACUCOBOL-GT 10.2.1 发行说明`, `acumanuals1011`, `acumanuals1021`, `extend_1021.chm OR extend_1011.chm`: only the `acumanuals1010` and `acuarchive` pages and the 9.2.5 and 10.5.x bundles on docs.rocketsoftware.com; nothing for 10.1.1 or 10.2.1 itself.
- `"COBOL85 for NonStop" manual`, `"NonStop COBOL" manual TNS/E 528615`, `"HP COBOL for NonStop Systems" Manual`, `HPE NonStop COBOL Manual TNS/E TNS/X pdf`, `"COBOL85 Manual" Tandem pdf`, `site:bitsavers.org tandem cobol` (no hits), `site:support.hpe.com "NonStop COBOL Manual"`, `"NonStop COBOL" マニュアル`, `"COBOL85" Tandem NonStop 手册`, `"862332-002" OR "862332-001" COBOL`, `"Native COBOL" NonStop "Manual"`, `"COBOL Manual for TNS and TNS/R Programs"`, `"520347" COBOL Manual TNS/E`, `"HP COBOL Manual for TNS/E Programs"`: `nonstoptools.com/manuals/ECobol.pdf`, HPE docIds `a00022741en_us` (ours) and `c02126620`. No manual for TNS and TNS/R.
- `"ISO/IEC 1989:2023" draft pdf`, `"1989:202x" COBOL working draft`, `"ISO/IEC CD 1989" COBOL 2023`, `"ISO/IEC DIS 1989" COBOL`, `PL22.4 COBOL working draft 2020`, `"COBOL 2023" reserved words list`, `"ISO/IEC 1989:2023" "reserved words"`, `"ISO/IEC 1989:2023" new intrinsic functions`, `"COBOL 2023" "intrinsic function"`, `"ISO 2023" COBOL new functions gnucobol`, `COBOL 2023 標準 組込み関数 追加`, `COBOL 2023 国际标准 内部函数`, `COBOL 2023 新功能 保留字`, `"WG4" COBOL 2023 "foreword" new features list`, `"1989:2023" "B-XOR"`, `"ISO/IEC 1989:2023" 予約語`: the iteh sample (here), iso.org pages, Wikipedia, the COBOL Consortium article, Qiita and blog pages. No draft of 2023.
- `"1989:2014" FDIS COBOL pdf`, `"1989:2014" "reserved words" draft "FCD"`, `"ISO/IEC 1989:2014" "intrinsic functions" list FORMATTED-DATETIME`, `INCITS "COBOL" "working draft" 2014 "WD 1.11" OR "WD 1.12"`, `site:open-std.org 1989 COBOL`, `"cobolstandard.info" 2023 OR 2019 OR 2020 draft`, `"PL22.4" COBOL documents`, `"ISO/IEC TR 24716" COBOL`: open-std.org SC22 pages, which led to N4561; nothing later.
- `JIS X 3002 COBOL 閲覧`, `JIS X 3002:2011 COBOL`, `JIS X 3002 COBOL 予約語 一覧`, `JIS X 3002:2024 予約語`: ITSCJ (owner of the drafts) and COBOL Consortium pages; kikakurui.com and jis.eomec.com copies of JIS texts, which are not the owner's and were not opened.

Places opened or probed directly:

- www.ibm.com: `docs/en/ssw_ibm_i_{61,71,72,73,74,75,76}/{pdf,rzasb}/sc092539.pdf` with curl, and `docs/en/i/7.5` and `…/ssw_ibm_i_75/pdf/sc092539.pdf` with the browser: all 403 ("IBM notice: The page you requested cannot be displayed"), also for 7.3, which was fetched on 2026-12-14. A browser with a window gets the two books of 7.5 ([below](#missing-manuals-browser)).
- public.dhe.ibm.com `systems/power/docs/systemi/`: folders v5r2, v5r3, v5r4, v6r1; `sc092539.pdf` 200 under v5r3, v5r4, v6r1, 404 under v7r1.
- docs.rocketsoftware.com: the search API (`/api/khub/clustered-search`) and the tables of contents of the maps `_5rpVTQ1O1eamOr8WSvEng` (10.5.1), `nB056o8QN_tlVXpGJ0JQxA` (11.0), `XZsV4h7bA0F89o33e9VSfg`, `MA~LdmBdIIA1lRPg6XFJQQ`, `0jWKypVyvYO34jj8uIBTMw` (release notes 10.5.x). The reader page of a topic shows only "Skip to main content" headless; its text was taken from `/api/khub/maps/<map>/topics/<topic>/content`.
- www.microfocus.com `documentation/extend-acucobol/acumanuals1010/` with the browser: redirects to opentext.com. Wayback CDX: `acumanuals1021` 2020, 2022, 2024; `acumanuals1011` none; `1011/` and `1021/` pages of the web help, 2023-2025.
- itpfdoc.hitachi.co.jp: `manuals/3021/30213605{40,50,60}/` and `manuals/3020/30203D45{J0,Q0}/` `GD450001.HTM` to `GD450003.HTM` and the appendix pages; `3021360570` is 404.
- docs.hp.com in the Wayback CDX: `en/520347-003/520347-003.pdf` and `en/520347-004/520347-004.pdf` 200 in 2008, both 130,769 bytes and broken; `en/520347-005/520347-005.pdf` only 301 (2024). Yahoo! JAPAN `"520347-006"`: only nonstoptools.com; `"520347-012" COBOL`: nothing; `site:support.hpe.com "COBOL Manual for TNS/E Programs" 520347`: only c02126620.
- nonstoptools.com `manuals/ECobol.pdf`: 503. Wayback CDX: 200 in 2015, 2016, 2022 (8.7 MB) and 2024 (0.8 MB).
- open-std.org: `jtc1/sc22/wg4/` (a page of 2000, which points to cobolstandard.info); `jtc1/sc22/open/` (2,344 files up to about N4600, 2010; only N4561 is COBOL, N4171 is WG4 minutes of 2005); `jtc1/sc22/docs/documents`.
- cobolstandard.info in the Wayback CDX: `j4/files/` has 931 files, the last of 2014 (`14-0002.doc`), with `std.zip` (CD 1.2, here); `wg4/open/` has documents of 2002 to 2004 and `wd1-5.zip`, which holds "STD 2005-07-07.pdf", a working draft of 2005, older than CD 1.2; not kept. `isocobol.org`: none.
- isotc.iso.org `livelink/livelink/open/jtc1sc22` (Wayback 2015): a folder list with "WG 04 COBOL", no documents.
- www.iso.org (`standard/74527.html`, `standard/87736.html`, the OBP `obp/ui/en/#iso:std:iso-iec:1989:ed-3:v1:en`) and webstore.ansi.org (`standards/iso/isoiec19892023`, `preview-pages/…1989-2023.pdf` and `…1989-2014.pdf`): Cloudflare check pages and 403; not bypassed.
- jisc.go.jp `app/jis/general/GnrJISSearch.html`: "サービス停止のお知らせ" (502, the JIS search and browse service is stopped); so the free browse view of JIS X 3002 could not be checked.
- nvlpubs.nist.gov `nistpubs/Legacy/FIPS/fipspub21-{1,3,4b}.pdf`: 200 (21-3 kept); `fipspub21-4a.pdf`, `fipspub21-2a.pdf`: 404.
- www.hitachi.co.jp `Prod/comp/soft1/cobol/pdf/cobol_trends.pdf`: slides with no text layer for Japanese; not used.

Ruled out: the captchas of Google, DuckDuckGo, iso.org and webstore.ansi.org and the 403 of www.ibm.com were not bypassed. Copies of ISO or JIS texts, and of HP manuals, on sites that do not own them were not used.

<a id="exec-sql-browser-search-t0547"></a>

## EXEC SQL points no manual settles, searched with a browser (T0547, 2026-12-25)

The browser search settled none of the eight points, so all stay refused: `USQ071` (GET DESCRIPTOR of a RAW type into another type), the SQLNAME of a parameter of DESCRIBE BIND VARIABLES (`USQ074`), the error of FETCH on a cursor which is not open (`USQ077`), and the five OpenESQL cursor refusals of T0539 ([sql.md](sql.md#openesql-cursor-options-t0539)). The pages it found, below, repeat what the records in [sql.md](sql.md) already cite, or speak of another statement or product.

Engines (2026-12-25, Playwright MCP, headless Chromium):

- Google: `/sorry/` (HTTP 429) at the first query; not bypassed.
- DuckDuckGo: an image challenge on `duckduckgo.com` and on `html.duckduckgo.com`; not passed.
- Bing: results for the first word only (dictionary pages for "Pro" and "get"); not used.
- Yahoo! JAPAN, which shows Google's index: works. 50 queries in English, Japanese and Chinese, run as same-origin fetches from its results page.
- docs.rocketsoftware.com: its search API (`/api/khub/clustered-search`), 17 queries; the text of a topic from `/api/khub/maps/<map>/topics/<topic>/content`.

**`USQ071`, GET DESCRIPTOR of a RAW item into a host variable of another type**:

- Pro\*C/C++ Programmer's Guide 19, 14 "ANSI Dynamic SQL" (`docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/ANSI-dynamic-SQL.html`), GET DESCRIPTOR, Usage Notes: "For both input and output, you must set the type to be the external type of your host variable"; 14.2: "The DESCRIBE execution produces internal types and lengths that differ from your host variable external types and length". No conversion between the TYPE of an item and a host variable of another type.
- Pro\*COBOL Precompiler Programmer's Guide 8.1.5, A68023-01, 10 "ANSI Dynamic SQL" (`docs.oracle.com/cd/F49540_01/DOC/server.815/a68023/sqlansi.htm`), the first release with ANSI dynamic SQL: the same Usage Notes, nothing more.
- Oracle Database Error Messages 19, SQL-02150 to SQL-02159 (`reference/oracle/database-error-messages-19.pdf`, 154-7 and 154-8): the SQLLIB errors of ANSI dynamic GET and SET (SQL-02151 the host variable of an exact numeric item, SQL-02153 a character item other than DATA, SQL-02154 DATA without a valid TYPE at MODE=ANSI, SQL-02156 the type of an indicator). None for a DATA item whose TYPE differs from the host variable.
- Queries (Yahoo! JAPAN): `"GET DESCRIPTOR" RAW "Pro*C" ANSI dynamic type conversion`, `"GET DESCRIPTOR" RAW host variable conversion Pro*COBOL`, `"ANSI dynamic SQL" "GET DESCRIPTOR" RAW VARCHAR2 conversion`, `site:docs.oracle.com "GET DESCRIPTOR" "external type of your host variable"`, `Pro*COBOL GET DESCRIPTOR RAW 型変換 ホスト変数`, `Pro*C GET DESCRIPTOR RAW 类型 转换 宿主变量`, `Pro*C "SET DESCRIPTOR" TYPE 23 RAW hex`, `site:docs.oracle.com Pro*C ANSI dynamic SQL RAW datatype conversion DATA item`, `SQLLIB ANSI dynamic descriptor RAW to CHAR hexadecimal GET DESCRIPTOR`, `Pro*COBOL GET DESCRIPTOR RAW 十六进制 转换`.
- What they found: the Pro\*COBOL guides 10.1, 12.1, 12.2, 19, 21 and 26 (held), the ANSI dynamic SQL chapters of Pro\*C 11.2, 12.1, 18 and 19 (English and Japanese), Pro\*C 26 Method 4 (the SQLDA, settled), copies of the 10.2 guide at nus.edu.sg and unipi.it (not the owner's), SuperBOL SuperQL (third party), PostgreSQL ECPG, Fujitsu and HiRDB (other products).

**`USQ074`, the SQLNAME of a parameter of DESCRIBE BIND VARIABLES FOR**:

- DESCRIBE INPUT (Server Express 5.1 WrapPack 2, master index, the XDB SQL reference; docs.rocketsoftware.com map `D~d8FlGOONuQUZ0v4cgZ6w`, topic `cmfwgow5Mf_cDNJ3W5~MMQ`): "The XDB Server operating environment only provides syntax support for DESCRIBE INPUT at this time", and "The SQLNAME field is not used". This is the DB2 statement of XDB, not DESCRIBE BIND VARIABLES of OpenESQL.
- SQL 記述子領域 (SQLDA) (BKDBDBDATAS012, Visual COBOL 7.0, amc `manuals/VC70/VS2019/`): "SQLDA には、入力パラメーターや出力カラムの詳細情報が格納されます。詳細情報には、各入力パラメーターや出力パラメーターのカラム名、データ型、長さ…が含まれます", for COBSQL and OpenESQL alike; not what name a parameter marker gets.
- DESCRIBE again: HRDBRHESQL0C of Enterprise Developer 2.3 Update 1 (amc `manuals/ED23U1/html/`), D.11 DESCRIBE of the Japanese Server Express book `dbembe.htm` (amc `manuals/SE/books/`), and on docs.rocketsoftware.com the DESCRIBE pages of Server Express 5.1 WrapPack 2 (`rhesql0c`), Visual COBOL 7.0 to 12.0 and Enterprise Developer 7.0 to 10.0 (39 hits for `"DESCRIBE BIND VARIABLES"`): "Few drivers fully implement the ODBC calls necessary for DESCRIBE BIND VARIABLES"; nothing on SQLNAME.
- Local: `BIND VARIABLES` in all 44 product folders of `reference/micro-focus/` (Server Express 2.0 to Visual COBOL and Enterprise Developer 12.0) is only in DESCRIBE pages (`HRDBRHESQL0C`, `dbembe.htm`, `rhesql0c.htm`, `elf1742952514882`, `spg1743377746441`, `iux1743705297890`).
- Queries (Yahoo! JAPAN): `OpenESQL "DESCRIBE BIND VARIABLES" SQLNAME`, `"DESCRIBE BIND VARIABLES FOR" SQLDA SQLNAME COBOL ODBC`, `site:docs.rocketsoftware.com "BIND VARIABLES" DESCRIBE OpenESQL`, `site:amc.rocketsoftware.co.jp "BIND VARIABLES" DESCRIBE`, `OpenESQL DESCRIBE BIND VARIABLES SQLNAME 入力パラメータ 名前`, `OpenESQL DESCRIBE BIND VARIABLES 输入参数 SQLNAME 名称`, `Micro Focus OpenESQL SQLDescribeParam SQLDA parameter name`, `Micro Focus SQLDA SQLNAME input parameter DESCRIBE INPUT ODBC`, `OpenESQL SQLDA SQLNAME パラメーター マーカー DESCRIBE`, `site:amc.rocketsoftware.co.jp FAQ OpenESQL DESCRIBE SQLDA`. docs.rocketsoftware.com: `"DESCRIBE BIND VARIABLES" SQLNAME`, `SQLNAME input parameter DESCRIBE`, `parameter marker SQLDA name OpenESQL`, `SQLDescribeParam` (DETECTDATE=SERVER and U2, Cypress and ACUCOBOL pages only).
- Wayback Machine: the archived article "Problem running DB2 program using SQL DESCRIBE under Net Express" (community.microfocus.com, 2011, snapshot 2019-07-24) is about the size of the SQLDA for DB2, not OpenESQL.

**`USQ077`, FETCH on a cursor which is not open**:

- Oracle error help, ORA-01001 (`docs.oracle.com/en/error-help/db/ora-01001/`, 26ai, 21c and 19c, updated 2026-10-20): "cursor number is invalid or does not exist"; "When using precompilers, all cursors must be opened using the OOPEN call before being referenced in any of the following calls: SQL, DESCRIBE, NAME, DEFINE, BIND, EXEC, FETCH, or CLOSE". OOPEN is a call of the version 7 OCI; this does not say what a FETCH statement of Pro\*COBOL gives. Oracle7 Server Messages 7.3 (`docs.oracle.com/cd/A57673_01/DOC/server/doc/MSG73/ch2a.htm`) has the same text with AREASIZE.
- Oracle error help, ORA-01002 (`…/error-help/db/ora-01002/`): fetching after the last row, after COMMIT of a cursor FOR UPDATE, after rebinding, across a request boundary with RESET_STATE; not a cursor which is not open.
- Pro\*C/C++ 8.0.4, A58233, "Advanced Pro\*C/C++ Applications" (`docs.oracle.com/cd/A58617_01/server.804/a58233/adv.htm`): "You cannot FETCH from a CLOSEd cursor variable. You cannot FETCH from a non-ALLOCATEd cursor variable", without an error, as in the Pro\*C 19 text already cited.
- Pro\*C/C++ 12.1 Japanese, カーソル (GUID-E53CD1B7-9E49-44E0-89DA-9A567E7CD7A8): CLOSE makes the active set undefined; no error for a FETCH.
- Queries (Yahoo! JAPAN): `Pro*COBOL FETCH cursor not open error SQLCODE`, `"fetch from a closed cursor" Pro*C error ORA-01001`, `Pro*C FETCH closed cursor ORA-01002 OR ORA-01001 MODE=ORACLE`, `Pro*COBOL "MODE=ANSI" FETCH "not open" cursor SQLSTATE 24000`, `site:docs.oracle.com Pro*C "FETCH" "cursor that is not open"`, `Pro*COBOL クローズしたカーソル FETCH エラー ORA-01001`, `Pro*C 未打开 游标 FETCH 错误 ORA-01001`, `Pro*C fetch before open cursor sqlca.sqlcode -1001`, `Oracle precompiler "invalid cursor" FETCH unopened cursor SQLLIB`, `Pro*COBOL FETCH 未OPEN カーソル SQLCODE -1001 OR -1002`, `site:asktom.oracle.com Pro*C fetch closed cursor error`.
- What they found besides: the Pro\*COBOL and Pro\*C guides and READMEs (held or the same text), the Precompilers guide of 21c, forum threads on ORA-01001 and ORA-01002 (Stack Overflow, orafaq, dbasupport, Experts Exchange, Ask TOM; not evidence), and Japanese and Chinese blog pages.

**The five OpenESQL cursor refusals of T0539**:

- MARS (Visual COBOL Development Hub 9.0 `lqv1743705268322`, 12.0; Enterprise Developer 12.0 `ffk1742952486837`): "For SQL Server connections, a forward-only read-only non-hold cursor always uses a firehose cursor with no prefetching".
- RO_CURSOR (Visual COBOL Development Hub 9.0 `twj1743705306845`, 12.0 `oja1742952522447`): "When using a SQL Server connection that supports MARS, MARS is automatically enabled and IC_FH is converted to FORWARD". Whether the connection supports MARS is still not in the description of the input, so the point of a read only cursor with `kind = "sqlserver"` stands. IC_FH_ISOLATION (`qhx1743705306622`, `nlm1742952522278`) sets only the isolation of those connections.
- SQL CLR ストアド プロシージャにおける読み取り専用のカーソルのパフォーマンスの最適化 (GUID-5A821B08, Visual COBOL 8.0; Enterprise Developer 12.0 `oif1742952481849`): in SQL CLR stored procedures MARS cannot be used, and from Enterprise Developer 2.1 Hot Fix 8 a non-scrollable read only cursor there is FAST FORWARD. Another setting.
- OpenESQL での埋め込み SQL カーソルの動作とパフォーマンス (GUID-B7721F1B, Visual COBOL 4.0) and OpenESQL (GUID-D8BCDC19, Visual COBOL 7.0): from Visual COBOL 2.1 a cursor declared without FOR READ ONLY or FOR UPDATE is read only without locks; SET SCROLLOPTION and SET CONCURRENCY fail to compile with BEHAVIOR=OPTIMIZED; "デフォルトでは、カーソルは順方向で読み取り専用です".
- The OpenESQL book (BKDBDBESQL, Enterprise Developer 2.2 Update 2) and Server Express 4.0 SP2 `dbesql.htm`: "Most data sources require specific combinations of SCROLLOPTION and CONCURRENCY"; the ODBC cursor library needs STATIC and OPTCCVAL; CURSORCASE: "NOCURSORCASE means that cursor names are not case sensitive". Nothing on the case of the ODBC cursor name, nor on what OpenESQL does when the driver changes a combination.
- SQLSTATE Values (HRDBRHESQL16 of Enterprise Developer 8.0, and the same page of 11.0 to 13.0): 01S02 "Option value changed" is among the SQLSTATE values an OpenESQL statement can return, and class 01 is a warning with SQLCODE 1. This is already used for the warning of OPEN ([openesql.md](../using/input/openesql.md)); it does not say whether OpenESQL opens the cursor when SQLSetStmtAttr changes an attribute.
- Visual COBOL Development Hub 10.0 Patch Update 5 Readme (PDF attachment on community.rocketsoftware.com): OpenESQL fixes on VARCHAR, GLOBAL and the SQLCODE of AT … FETCH; nothing on cursor names, concurrency or DESCRIBE.
- AMC よくあるご質問【エンタープライズ製品】 (`amc.rocketsoftware.co.jp/mfproducts/enterprise/faq/`): no OpenESQL item.
- Queries (Yahoo! JAPAN): `OpenESQL LOCKCC cursor FORWARD concurrency ODBC driver changed`, `OpenESQL "UPD_CONCURRENCY" FORWARD cursor`, `OpenESQL NOCURSORCASE ODBC cursor name "WHERE CURRENT OF"` (no hits), `OpenESQL cursor name case SQLSetCursorName COBOL cursor name`, `OpenESQL SCROLL OPTIMISTIC "driver supports" cursor option which`, `OpenESQL MARS RO_CURSOR IC_FH FORWARD SQL Server`, `OpenESQL cursor attribute 01S02 "option value changed" OPEN`, `site:docs.rocketsoftware.com OpenESQL cursor concurrency LOCKCC OPTCC`, `OpenESQL カーソル 同時実行 LOCKCC ODBC ドライバ`, `OpenESQL 游标 并发 LOCKCC ODBC 驱动`, `site:amc.rocketsoftware.co.jp OpenESQL カーソル FORWARD MARS`, `site:community.rocketsoftware.com OpenESQL cursor concurrency` (no hits), `Micro Focus OpenESQL "IC_FH" cursor`, `OpenESQL SQLSTATE 01S02 cursor type changed Micro Focus`, `site:amc.rocketsoftware.co.jp FAQ OpenESQL カーソル`, `OpenESQL 位置指定 UPDATE カーソル名 大文字 小文字 CURSORCASE`, `Micro Focus OpenESQL 游标名 大小写 WHERE CURRENT OF`, `site:community.rocketsoftware.com OpenESQL DESCRIBE`, `site:community.rocketsoftware.com OpenESQL "WHERE CURRENT OF"`. docs.rocketsoftware.com: `cursor name ODBC CURSORCASE`, `SQLSetCursorName`, `WHERE CURRENT OF cursor name case`, `LOCKCC FORWARD`, `concurrency not supported driver cursor OpenESQL`, `"Option value changed" cursor`, `OPTIMISTIC cursor driver supports OpenESQL`, `IC_FH MARS`, `firehose cursor MARS read only`, `RO_CURSOR FORWARD MARS`, `RO_CURSOR`, `MARS directive default NOMARS`, `IC_FH independent firehose connection`.

Other places (2026-12-25):

- amc.rocketsoftware.co.jp `support/manuals.asp`: 37 manual sets (ED21 to ED110, VC23U2 to VC110, NE, NE40 to NE51, SE, SE22, SE40, SE40SP2, SE50, SE51), all in `reference/micro-focus/`; `manuals/SE40SP2/dbembe.htm` and `dbescl.htm` are 404.
- www.microfocus.com `documentation/reuze/60d/dbesql.htm` (REUZE Developer 6.0d, OpenESQL): 200; the same text as the Server Express book on SCROLLOPTION and CONCURRENCY, nothing on DESCRIBE BIND VARIABLES or the ODBC cursor name.
- Wayback CDX: `community.microfocus.com/t5/Visual-COBOL-Knowledge-Base/*` 85 URLs, one on DESCRIBE (above); `community.microfocus.com/cobol/visualcobol/w/knowledge_base/*` "Temporarily Offline"; `portal.microfocus.com/s/article/*` 25,462 URLs whose names are numbers, not searchable by word.

<a id="procobol-ansi14-close-on-commit-t0574"></a>

## Pro\*COBOL: COMMIT and ROLLBACK under MODE=ANSI14 without CLOSE_ON_COMMIT (T0574, 2026-12-25)

No page settles whether a COMMIT or ROLLBACK closes all explicit cursors under MODE=ANSI14 without CLOSE_ON_COMMIT. The conclusion and the quotations are in [sql.md](sql.md#procobol-ansi14-close-on-commit-t0574). One guide was new: the Developer's Guide to the Oracle Precompilers, Release 26. It sides with chapter 3 of the Pro\*COBOL guide and does not mention Table 14-1.

Local `reference/oracle/` (text from `pdftotext`, HTML grepped):

- Pro\*COBOL guides 8.0.3 (HTML), 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23 and 26 (`CLOSE_ON_COMMIT`, `ANSI14`, "all explicit cursors", "remain open across"): each from 8.0 on has both sides (chapter 3 against the macro table).
- The Japanese 26ai guide (`database-concepts.html`, `precompiler-options.html`, `embedded-SQL.html`): the same as the English.
- Release notes 12.1, 12.2, 18, 19, 21 and 23 (en), 12.1 to 20 (ja), and the READMEs of 8.0.5, 10.1 and 11.1: nothing on CLOSE_ON_COMMIT or ANSI14.
- Programmer's Guide to the Oracle Precompilers 1.8 (1997): ANSI|ANSI14 close all, in ch04, ch06 and ch07. Table 6-4 has only a MODE=ANSI column ("all explicit"). Its footnote 1 is missing from the copy.
- Pro\*COBOL 1.8 supplement: nothing on COMMIT under ANSI14.
- Pro\*C 9.2 options (`pc_10opt.htm`): Pro\*C has no ANSI14.

Fetched (curl, 2026-12-25), kept in `reference/oracle/precompilers-26-developers-guide/`:

- `docs.oracle.com/en/database/oracle/oracle-database/{26,23,21,19}/zzpre/running-Oracle-precompilers.html`: 200. 26 and 23 are identical. 26 has 6.7.6 CLOSE_ON_COMMIT, 6.7.47 MODE and Table 6-4, and no macro table.
- `…/26/zzpre/defining-controlling-transactions.html` (7.4, 7.5) and `…/26/zzpre/using-embedded-SQL.html` (4.4.4): 200.
- `…/26/zzpre/performance-tuning.html`, `embedded-SQL-commands-and-directives.html`, `changes-this-release.html`, `new-features.html`: 200, nothing on ANSI14 or CLOSE_ON_COMMIT.
- `docs.oracle.com/database/122/LNPCB/precompiler-options.htm`: 200. Table 14-1 gives CLOSE_ON_COMMIT=NO for ANSI14. A WebSearch summary had claimed YES, which was a misreading.
- `www.amc.rocketsoftware.co.jp/manuals/VC60/VS2019/BKDBDBCURSS007.html` (COBSQL, closing a cursor): it refers to the Oracle guide for MODE and does not say what COMMIT closes.
- `forums.oracle.com/ords/apexds/post/pro-cobol-cursor-position-holding-2720`: ECONNRESET with WebFetch and 403 in the browser. A forum is no evidence anyway.

WebSearch: `"MODE=ANSI14" "CLOSE_ON_COMMIT"` (Micro Focus OpenESQL, SQL Server, Teradata, nothing of Oracle), `Pro*COBOL ANSI14 commit closes cursors CLOSE_ON_COMMIT default` (extended; the guides already held), `Pro*COBOL MODE=ANSI14 cursor remains open after COMMIT ORA-01002 fetch out of sequence` (guides held, mirrors of them, the forum thread above).

Browser (Playwright MCP, headless Chromium, 2026-12-25):

- Google: `/sorry/` (HTTP 429) at the first query, `"ANSI14" "CLOSE_ON_COMMIT"`. Not bypassed.
- DuckDuckGo: image challenge on both `html.duckduckgo.com` and `duckduckgo.com`. Not passed.
- Bing: `"ANSI14" "CLOSE_ON_COMMIT"`, `"Pro*COBOL" "ANSI14" commit cursors closed` and `MODE=ANSI14 CLOSE_ON_COMMIT site:docs.oracle.com` gave unrelated pages (dictionaries, health). The zh-CN market gave no results for `Pro*COBOL ANSI14 COMMIT 游标 关闭 CLOSE_ON_COMMIT`.
- Yahoo! JAPAN: works.
  - `"ANSI14" "CLOSE_ON_COMMIT"`: the guides held (26 options and concepts in Japanese, 10.2 at comp.nus.edu.sg, 9.2 Japanese PDF J06298-01), and the Japanese Precompilers guide 12.1 and 18 (`cd/E57425_01/121/ZZPRE`, `cd/E96517_01/zzpre`), which led to the English 26.
  - `Pro*COBOL ANSI14 COMMIT カーソル クローズ`: the guides held, Pro\*C/C++ 「COMMIT文の使用」 (MODE=ANSI only), the AMC COBSQL page above, and blogs and Q&A sites, which are no evidence.
  - `ANSI14 游标 提交 Pro*COBOL`: the guides held (9.0.1 Japanese PDF), and unrelated pages.

Ruled out: the challenges of Google and DuckDuckGo were not bypassed. Forum and blog posts are not owner-published manuals. Measuring on Oracle Database Free cannot answer, as the behaviour is in SQLLIB.

<a id="iso-2022-jp-outside-cobsql-t0567"></a>

## ISO-2022-JP file names and screen ACCEPT (T0567, 2026-12-25)

No Micro Focus page tells how a file name of ISO-2022-JP is given to UNIX, nor how ACCEPT on the screen handles the escape sequences of ISO-2022-JP. So both are registered points, refused at every level: `UFI015` (a name which keeps a kanji with the byte X'2F', such as 渥, ESC $ B 0/ ESC ( B) and `USC047` (ACCEPT of fields for a source in ISO-2022-JP).

- The Micro Focus pages name no stateful encoding. SOURCE-ENCODING (GUID-8D8BB85B) and RUNTIME-ENCODING (GUID-12D27CD2) of Visual COBOL 11.0 take only ANSI, OEM, UTF8 and UTF16. The double-byte extensions (HRLHLHEDBC01, Enterprise Developer 2.3 Update 1 and 2) speak of Shift JIS and EUC only.
- Filename mapping (BKFHFHNAMEU002 of Enterprise Developer 3.0, 10.0 and 11.0): elements, `dd_`, `$` and the separators, with nothing on the encoding of a name or on bytes of a character which are a separator.
- Adis (Visual COBOL 11.0): BKCICIADISS008 says an item takes as many places on the screen as it has bytes, "the only exception" being DBCS encodings such as EUC whose characters have another storage and display size, without telling how; BKCICIADISS043 says only that some functions are not for kanji fields. Nothing on escape sequences or the cursor over them.
- The local manuals of `reference/micro-focus/` (131 sets) searched for `ISO-2022`, `ISO2022`, `JIS7`, シフトコード and エスケープシーケンス: the only hits are the Unicode escapes of UTF-8 literals, ODBC escape sequences, ANSI colour escapes of MFUnit, the data conversion appendix, the OpenESQL book and the shift codes of EUC (HRLHLHEDBC01).
- Web search (2026-12-25, Playwright browser, headless Chromium): no page settles either point.
  - Engines: Google answered 429 with its "sorry" captcha page and DuckDuckGo with its duck-picture challenge (neither bypassed); Bing answered every query, `setlang=en-US&cc=US` too, with unrelated pages (Wikipedia "Micro", Microsoft, Facebook groups); Yahoo! JAPAN answered normally and carried the search.
  - Queries (Yahoo! JAPAN): `"Micro Focus" COBOL "ISO-2022-JP"`, `Micro Focus COBOL JIS7 file name`, `Micro Focus COBOL "ISO-2022-JP" filename mapping`, `Micro Focus COBOL kanji file name 0x2F slash UNIX` (no hits), `Micro Focus Adis ISO-2022-JP escape sequence cursor`, `Micro Focus COBOL screen section ACCEPT JIS escape sequence`, `Micro Focus COBOL "JIS" "escape sequence" terminal`, `Micro Focus COBOL Japanese file name UNIX ASSIGN kanji`, `Micro Focus COBOL 漢字 ファイル名 JISコード`, `Micro Focus COBOL ISO-2022-JP エスケープシーケンス`, `Micro Focus COBOL JISコード 画面 ACCEPT カーソル`, `Server Express 漢字 ファイル名 UNIX "0x2F"`, `COBOL ファイル名 漢字 2バイト目 0x2F スラッシュ` (no hits), `Adis 漢字 カーソル 位置 Micro Focus`, `Adis ACCEPT 漢字 フィールド JIS`, `Micro Focus COBOL kterm "-km jis"`, `Micro Focus COBOL COBTERMOPTS jis`, `Micro Focus COBOL 漢字 ファイル名 UNIX ASSIGN`, `Micro Focus COBOL ASSIGN 日本語ファイル名`, `Server Express 日本語 ファイル名 open エラー 35`, `Micro Focus COBOL ISO-2022-JP 文件名`, `Micro Focus COBOL JIS 转义序列 屏幕 光标` (no hits), `COBOL 日文 文件名 JIS 0x2F 斜杠 UNIX` (no hits), `Micro Focus COBOL 日文 文件名 ASSIGN`, `Micro Focus COBOL 双字节 光标 ACCEPT 屏幕`, `Micro Focus Visual COBOL ISO-2022-JP サポート 文字コード`, and with `site:`: `docs.rocketsoftware.com ISO-2022-JP`, `docs.rocketsoftware.com JIS7`, `docs.rocketsoftware.com "escape sequence" kanji Adis`, `amc.rocketsoftware.co.jp ISO-2022-JP`, `amc.rocketsoftware.co.jp JISコード`, `amc.rocketsoftware.co.jp 漢字 ファイル名`, `amc.rocketsoftware.co.jp エスケープシーケンス 画面`, `amc.rocketsoftware.co.jp FAQ 漢字 ファイル名`, `amc.rocketsoftware.co.jp FAQ ACCEPT 漢字 カーソル`, `community.rocketsoftware.com ISO-2022-JP` (no hits), `community.rocketsoftware.com Japanese file name COBOL`, `community.rocketsoftware.com kanji ACCEPT cursor` (no hits), `community.microfocus.com kanji file name` (no hits), `web.archive.org supportline.microfocus.com ISO-2022-JP` (no hits). The same English, Japanese and Chinese queries on Bing gave only the unrelated pages above.
  - docs.rocketsoftware.com search (its `api/khub/clustered-search`, from the browser): `"ISO-2022-JP"` and `"iso-2022"` 28 results, all in Rocket Data Virtualization, Uniface, Orbix, Artix and zEnterpriseWeb, none in a COBOL product; `JIS7` one result (Rocket Data Virtualization JDBC properties); `"shift code" Adis cursor` two TMON messages; `"escape sequence" file name kanji` UniData, AccuTerm and Exceed only. Japanese (ja-JP): `JIS7` gives Shift-JIS 文字エンコード (GUID-5DA8A03E, Visual COBOL 8.0 for Eclipse, Shift JIS only) and SHIFT-JIS の有効化; `エスケープシーケンス 漢字 ACCEPT`, `ファイル名 漢字 区切り`, `JISコード`, `シフトコード カーソル` and `Adis 2バイト文字 カーソル` give compiler messages, .NET code pages (GUID-07B287F8), シフト キー (BKCICIADISS027) and 2 バイト文字集合のサポート (HRLHLHDBCS01): none on JIS escapes, kanji bytes in file names or the cursor.
  - Hits opened: Visual COBOL 7.0 for Linux and UNIX Readme (amc `support/fixpacks/mfvisualcobol-dised-70-install-readme.html`, also `-r7-`): DISPLAY/ACCEPT in Japanese through kterm, "デフォルトでは SJIS モードが使用されます", COBTERMOPTS examples for `-km euc` and `-km sjis` only. Net Express UNIX Option User Guide (amc `manuals/NE/books/UNIX_Option_User_Guide.pdf`): Shift JIS and EUC only; on publishing, file and path names are converted from Shift JIS to EUC. White papers 059, 074 and 086 (amc `pdf/products/COBOL/whitepaper/visualcobol/`): Unicode, UTF-8 and Shift JIS locales, no JIS. Visual COBOL application compatibility guide (`VC_compatibility_nxsx_vc8.0.pdf`), Enterprise Developer 2.2 BKFHFHNAME, 9.0 GUID-B9DF8B87, Server Express 5.0 `cyterm.htm`, IDXNAMETYPE (HRFLRHEXFH16): no ISO-2022-JP, JIS escapes or kanji bytes in names.
  - amc.rocketsoftware.co.jp `support/manuals.asp` and its `mf-toc.html` sets: all 37 are already in `reference/micro-focus/` and covered by the local search above.
- Windows is not affected: there the file system gets the UTF-8 of the characters of a name (`os_name` of cobaltite-runtime), whose bytes beyond ASCII are no separator and contain no ESC.

## Pro\*COBOL: JUSTIFIED at the text of a VARCHAR of level 49

No page shows the clause in the format of the implicit VARCHAR. The conclusion is in [sql.md](sql.md#procobol-groups-and-for).

- `reference/oracle/`: Programmer's Guides 8.0.5 to 26 (chapter 4, "Declaring VARCHAR Variables", and the option VARCHAR in chapter 14), release notes 12.1 to 23, Database Error Messages 8.0.5 to 21, searched for `JUST`, `JUSTIFIED` and `JUSTFIED`; the messages of UTL_PG (ORA-08444) are about something else.
- Examples: the 15 programs of `procobol-samples` have no JUSTIFIED.

## Pro\*COBOL: another number of host variables

Question: what `EXECUTE ... USING` gives when it has fewer or more host variables than the statement has place-holders. No page searched settles it, so both are refused where the statement runs (`USQ123`).

Local `reference/oracle/` (text from `pdftotext`, HTML grepped):

- Pro\*COBOL guides 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23 and 26: "Every place-holder in the dynamic SQL statement after PREPARE must correspond to a host variable in the USING clause" (10.2, 9-11), not what happens otherwise. None names ORA-01006 or ORA-01008.
- The same guides on one host variable for several place-holders of a block: "each appearance must correspond to a host variable in the USING clause" and "output (column) values are assigned to output host variables" (10.2, 9-22); an example gives one host table for two parameters IN, `USING :INTTAB, :II, :INTTAB` (6-14; the same in 11.1 to 26). So a place-holder which the block only reads gives no value, and one which it writes gives its own (PST-239, PST-269 to PST-271, PST-274, PST-276, PST-279). Nothing on which value the host variable keeps where the block writes two: refused (`USQ125`, PST-262, PST-265, PST-272, PST-273, PST-275, PST-277, PST-278).
- Table 8-4 of the same guides: SQLSTATE 07001 "using clause does not match parameter specs", without an error number (10.2, 8-23).
- Database Error Messages 19: ORA-01008 "not all variables bound" (72-15), ORA-01006 "bind variable does not exist" (72-14), which "may also be caused by a mismatch between a Precompiler program and the related library, SQLLIB". No SQL-02xxx is of the number of host variables.
- Precompiler guide 1.8: the same rule and the same 07001 without a number.
- Pro\*C/C++ guides 19 and 26, precompiler guide 26, OCI guides 19 and 26: no ORA-01006, ORA-01008 or 07001.

At the database, `EXECUTE IMMEDIATE` of PL/SQL gives ORA-01008 for a missing bind and ORA-01006 for an extra one, measured ([PL/SQL](plsql.md)). That does not tell what SQLLIB does before it calls the database.

The web, on 2026-12-29, without a browser, as none starts on the machine of the search:

- Yahoo! JAPAN, four queries in English and Japanese (Pro\*COBOL, `EXECUTE USING`, number of host variables, SQLSTATE 07001, ORA-01006, ORA-01008): only lists of SQLSTATE and the chapters of the guides, nothing on what SQLLIB does.
- Bing: only general pages on ORA-01008. The tag `oracle-pro-c` of Stack Overflow: nothing on it.
- DuckDuckGo, Mojeek, Ask TOM and the Oracle forums gave no result to read.
- One host variable for a place-holder which occurs twice in a block, in English, Japanese and Chinese at Yahoo! JAPAN: only the chapters of the guides and pages on the dynamic SQL of PL/SQL itself.

## Pro\*COBOL: descriptors after an error

Questions: what a descriptor has after a DESCRIBE OUTPUT which ended with SQL-02149; what RETURNING gives into an item which has no `REF DATA`; what `EXECUTE ... USING` does with the host variables of RETURNING. No page searched settles them, so each is refused where the statement runs.

Local `reference/oracle/`:

- Pro\*COBOL Programmer's Guide 10.2, 19 and 26, the chapter of ANSI dynamic SQL: "DML returning clauses require the REF form of SET DESCRIPTOR" (10-14), "The INTO clause implements the RETURNING clause" (10-17), nothing on an item without it, on `USING`, or on the items after an error.
- Database Error Messages 19, 154-7: SQL-02149, "Increase the MAX number of occurrences when allocating the descriptor" as its action; not what is in it.

GET VALUE above WITH MAX has two pages, and none says which counts, so it is refused where the statement runs (`USQ124`):

- "If item_number is greater than COUNT, the "no data found" condition is returned. item_number must be greater than 0" (Pro\*COBOL Programmer's Guide 10.2, 10-11; the same in 8.1.5, 19 and 26), without a word on WITH MAX.
- SQL-02147: "The value clause in a dynamic GET or SET statement is less than one or greater than MAX given for descriptor allocation" (Database Error Messages 19, 154-7; the same in 9.2, 12.2 and 21).
- Pro\*C/C++ Programmer's Guide 19: nothing on it.
- The web, on 2026-12-29, without a browser, as none starts on the machine of the search: Yahoo! JAPAN, in English and Japanese (SQL-02147, GET DESCRIPTOR, WITH MAX): only the Error Messages and guides of Oracle and pages on other products.

## Pro\*COBOL: what PREPARE does at the database

Question: which errors PREPARE gives, whether it executes a data definition statement, and what EXECUTE after it does. The manuals settle that PREPARE parses and that a data definition statement is executed by it; what the parse finds was measured.

Manuals (`reference/oracle/`):

- Pro\*COBOL Programmer's Guide 10.2: "PREPARE parses the SQL statement" (9-14; also 9-4, C-5, E-55); of data definition statements "executed once the PREPARE is completed" (9-4), the same in 9.0 to 26.
- Programmer's Guide to the Oracle Precompilers 1.8, chapter 10, and Pro\*COBOL Precompiler Programmer's Guide 8.0.3, chapter 11: "SQL data definition statements such as CREATE are executed when they are PREPAREd".
- Database Error Messages 19: ORA-01003 (72-14), SQL-02122 (154-3); 10.2, 58-3 for the second.
- PL/SQL Packages and Types Reference 19, DBMS_SQL: "DDL statements are run on the parse"; its Example 2 has PARSE and then EXECUTE of a `create table`, so the first EXECUTE after the parse does not run it again. A second one: [USQ122](sql.md).
- A cursor whose statement is prepared again: "re-prepare the SQL statement and re-open the cursor if the SQL statement changes" (10.2, C-6; the same in 19 and 26). What a FETCH or CURRENT OF before that OPEN gives is on no page: searched in chapters 5, 8, 9, 10, 11 and appendix C of 10.2, 19 and 26, and in Database Error Messages 19, where ORA-01002 has "rebinding any placeholders in the SQL statement, then issuing a fetch before reexecuting the statement", but no new PREPARE.

Measured on Oracle Database Free 23.26, by OCI_PARSE_ONLY (ODPI-C) and by DBMS_SQL.PARSE, which tell the same:

| Text | At the parse |
| --- | --- |
| Queries and DML with an error | ORA-00900, -904, -911, -913, -942, with the offset |
| Queries and DML with place-holders or RETURNING | No error; nothing is executed |
| A block or CALL without place-holders | PLS-00103, PLS-00201, PLS-00306, ORA-00942, for CALL ORA-06576 |
| A block or CALL with place-holders | Only PLS-00103; unknown names come at EXECUTE |
| ALTER SESSION, SET ROLE, SET TRANSACTION, LOCK TABLE, EXPLAIN PLAN, SAVEPOINT, COMMIT, ROLLBACK | Nothing is executed |
| CREATE, COMMENT, GRANT, TRUNCATE, DROP | Executed, or its error (ORA-00955, -942, -1917); EXECUTE after it gives 0 and does nothing, also a second time |
| CREATE PROCEDURE which does not compile | ORA-24344 by DBMS_SQL, success with a warning by OCI |

## Pro\*COBOL: a cursor or statement at another connection, SQL-02117 and SQL-02122

Question: what OPEN of a cursor which is open at another connection gives with MODE=ANSI, what PREPARE or OPEN gives where the cursor may be closed, and what EXECUTE gives at another connection than its PREPARE. No page settles any of them; SQL-02122 with MODE=ORACLE is settled.

- Database Error Messages 19, 154-3 (the same in 10.2 and 21, and at docs.oracle.com/en/error-help/db/sql-02122/): SQL-02117 is for "an attempt to OPEN a cursor that was already OPENed with MODE={ANSI|ANSI14|ANSI13}", SQL-02122 for "an OPEN or a PREPARE statement using a cursor that is currently open for another database connection". The first names no connection, the second no mode, so both fit an OPEN with MODE=ANSI.
- Pro\*COBOL Programmer's Guide 10.2, 3-6 (the same in 19 and 26): such an OPEN "is illegal because emp_cursor is still open", with no error and no mode; 14-22, MODE; Table 8-4 (8-24 and 8-27) has a SQLSTATE for each of the two errors. For Methods 2 to 4 AT is only in DECLARE STATEMENT (3-6, 9-21); nothing on an EXECUTE after the host variable of AT has changed. Searched as well: Pro\*C/C++ 19 and 26, Precompilers 1.8, chapter 8, Pro\*COBOL 8.0.3, chapter 9.
- Whether a cursor is closed by REQUEST BEGIN or REQUEST END: Pro\*COBOL 26, 5.10, tells of the connection and of an uncommitted transaction, which REQUEST END rolls back, not of cursors; the other guides do not have the statements. COMMIT with MODE=ANSI14 is the point USQ080.
- The web, without a browser, as none starts on the machine of the search: Yahoo! JAPAN in English, Japanese and Chinese gave the message pages of Oracle, guides of other vendors, and one report on Pro\*C (mozi.tistory.com/156): a statement executed without AT, where the program had connected only with AT, ended with SQL-02122, and AT at the EXECUTE corrected it. It is a report on one program, no page of the vendor, so it settles nothing; it does show that an EXECUTE elsewhere is not simply done there.
- Two reports of programs, neither a page of the vendor: the one above, and stackoverflow.com/questions/37280992, where the FETCH of a Pro\*C cursor declared AT a host variable gave -2122 though every cursor was closed; it has no answer.
- The sample programs of `reference/oracle/procobol-samples` (7 to 10 and 12 use PREPARE) have one connection each, and so have the examples of dynamic SQL in the guides. The examples with AT (10.2, 3-6, 9-21, E-21; Precompilers 1.8, chapters 3 and 10) prepare and execute at one database.

## Pro\*COBOL: EXECUTE after COMMIT without a new PREPARE, with MODE=ANSI

Question: whether a prepared statement has to be prepared again after COMMIT or ROLLBACK with MODE=ANSI, and what EXECUTE gives where it is not. The guides imply the first for Method 2 from 8.1.6 on; no page tells the second.

- "If you have not specified MODE=ANSI, you need not re-prepare the SQL statement after a COMMIT or ROLLBACK (unless you log off and reconnect)": Pro\*COBOL 8.1.6, 9.0, 9.2, 10.1, 10.2 (9-10), 11.1, 11.2, 12.1, 12.2, 18 to 21, 23 and 26, under "Using Method 2". It does not say that EXECUTE fails without it, nor with which error.
- The same sentence without the condition: Pro\*COBOL 8.0.3, 8.0.5 (11-13, 11-14) and 8.1.5; Programmer's Guide to the Oracle Precompilers 1.8, chapter 10, and 19 and 26 (docs.oracle.com, zzpre, "Using Dynamic SQL"); Pro\*C/C++ 9.2, 19 and 26 (lnpcc, "Oracle Dynamic SQL"). These products have MODE=ANSI too.
- The Japanese guides 10.1, 10.2, 11.2 to 20 and 26 have "MODE=ANSI と指定しなかった場合も", "also where MODE=ANSI is not specified", which makes no condition of it.
- For every method: "A SQL statement is prepared only once, but can be executed any number of times" (10.2, E-55, PREPARE). It speaks for running, of an EXECUTE as of an OPEN, but names neither COMMIT nor MODE=ANSI.
- Methods 3 and 4, queries: no sentence on COMMIT in any guide. "Re-open the cursor every time the value of a host variable changes, re-prepare the SQL statement ... if the SQL statement changes" (C-6). The same page has "the parsed statement is available until a CLOSE statement is executed", but with MODE=ANSI a cursor is always closed before it is opened again (C-6, 14-22), and the page has it opened again without a PREPARE. So an OPEN of a query after COMMIT runs. COMMIT with MODE=ANSI closes the cursors (3-11, 14-11), not the statements.
- MODE=ANSI14 and ANSI13 are not in the condition: only MODE=ISO "is" MODE=ANSI (14-22), so they run.
- Options: "because a prepared cursor must remain active, its link is maintained even when HOLD_CURSOR=NO" (C-8), which speaks for running and names no COMMIT. HOLD_CURSOR (14-16), CLOSE_ON_COMMIT (14-11) and MODE (14-22) say nothing on prepared statements. With RELEASE_CURSOR=YES the statement "has to be prepared again before each execution" (9-4), again without an error; Appendix C (C-8) has Oracle parse the statement again before it executes it.
- Examples: no sample program and no example of the guides executes a prepared statement after a COMMIT. Sample program 7 says "A REPREPARE IS NOT NECESSARY" between two EXECUTE of one transaction; 10 and 12 prepare each text. None is precompiled with MODE=ANSI.
- Database Error Messages 10.2 and 19: no message names a statement which a COMMIT ended. ORA-01003 is of a cursor without a parsed statement. ORA-02091 (10.2, 4-42; 19, 73-63) is "transaction rolled back", so a COMMIT which ends with it ended the transaction too.
- Whether the MODE of the program with the COMMIT or that of the program with the EXECUTE counts: no page. A data definition statement "issues an implicit COMMIT statement before and after" itself (E-57).
- That a database keeps a parsed statement after a COMMIT shows nothing of SQLLIB with MODE=ANSI, so it is no measurement of the point.
- The web, without a browser, as none starts on the machine of the search: Yahoo! JAPAN in English, Japanese and Chinese gave the chapters above and pages on ORA-01003 of other products, none with EXECUTE after a COMMIT under MODE=ANSI. DuckDuckGo showed a challenge; Bing gave no result on it.

## Pro\*COBOL: EXECUTE without a new PREPARE, with RELEASE_CURSOR=YES

Question: what `EXECUTE` or `OPEN` of a statement gives which was executed with RELEASE_CURSOR=YES and not prepared again, and what HOLD_CURSOR changes. No page tells the first; HOLD_CURSOR changes nothing.

- The need of another PREPARE: "This is not true when RELEASE_CURSOR=YES is also specified, because the statement has to be prepared again before each execution", Pro\*COBOL 8.1.6 (9-6) to 26 (10.2, 9-4), the Japanese editions 10.1 and 10.2 too. No page names an error for an EXECUTE without it.
- Before: "parsed just once (unless you specify RELEASE_CURSOR=YES), but it can be executed many times", 8.0.3, 8.0.5 (11-6), 8.1.5 (9-6) and the Programmer's Guide to the Oracle Precompilers 1.8. The statement is parsed again there, and nothing is asked of the program.
- Appendix C (10.2): with RELEASE_CURSOR=YES "the parsed statement" is lost after the execution (C-8); YES overrides HOLD_CURSOR=YES (Table C-1, C-9); "the parsed statement is available until a CLOSE statement is executed" (C-6).
- The option inline: positional (14-6, 14-7), set before the statement is executed or before the cursor is opened (14-26). Pro\*C/C++ 9.2 says before CLOSE.
- For running: "A SQL statement is prepared only once, but can be executed any number of times" (E-55), which does not name the option.
- Samples and readme files: sample program 6 has RELEASE_CURSOR=YES, with EXECUTE IMMEDIATE only. No other has the option.
- Database Error Messages 10.2 and 19: no message names the option. ORA-01003 is of a cursor without a parsed statement, ORA-01001 of an invalid cursor; no page ties one of them to this.
- That a database executes a parsed statement again shows nothing of what SQLLIB does with the option, so it is no measurement of the point.
- The web, in English, Japanese and Chinese, 2026-12-29, without a browser: `EXECUTE` again and `OPEN` after `CLOSE` with RELEASE_CURSOR=YES, with ORA-01001, ORA-01003, SQL-02114 and "no statement parsed". It gave the chapters of the guides on dynamic SQL and on the options, 8.0.4 to 26, with the two sentences above. No page of Oracle names an error for it.
  - Read: a thread of comp.databases.oracle of 1996 on ORA-01003 in Pro\*C (orafaq.com), whose cause is an `OPEN` which failed and not the option.
  - Not read: two threads of forums.oracle.com on ORA-01001 in Pro\*C (3269, 4583) did not answer, and the pages at chinaunix and csdn were empty or not available. By the text of the search, 3269 has "HOLD_CURSOR and RELEASE_CURSOR to YES and NO, no change", so its error does not come from the option.
  - DuckDuckGo asked for a captcha.

## Pro\*COBOL: EXECUTE and EXECUTE IMMEDIATE of a query

Question: what the program gets when the statement of `EXECUTE` or `EXECUTE IMMEDIATE` is a query. No page tells.

- The rule: "The SQL statement must not be a query (SELECT statement)" (10.2, 9-3, for Method 1, and the like for Method 2), "which cannot be a query" (9-6, 9-10), "EXECUTE can be used for non-queries with Method 4" (9-21), and a DELETE, INSERT, UPDATE or a block in the reference (E-29, E-31, E-32). The same in Pro\*COBOL 8.0.3 to 26, the Japanese editions 10.1 and 10.2, the Programmer's Guide to the Oracle Precompilers 1.8, 19 and 26 and Pro\*C/C++ 9.2, 19 and 26. None names an error or a result.
- Readme files and release notes of Pro\*COBOL (1.8 to 23): on `EXECUTE IMMEDIATE` only bug 414298, the rows processed of CREATE TABLE ... AS SELECT.
- Samples: 6 (`EXECUTE IMMEDIATE`) and 7 (`EXECUTE`) execute CREATE, INSERT, DROP and DELETE; 8, 10 and 12 use a cursor for a query.
- Database Error Messages 8.0.5, 10.2 and 19: no SQL-02nnn is of it. ORA-24374, "define not done before fetch or execute and fetch", is of a program of OCI which executes a query with a row count and has defined no output variables; whether SQLLIB does so is not told.
- A database which executes a query without a fetch shows nothing of what SQLLIB does, so it is no measurement of the point.
- The web, without a browser, 2026-12-29, in English, Japanese and Chinese:
  - Yahoo! JAPAN: the chapters of the guides, pages on PL/SQL, a Japanese page on Pro\*C (uralowl.my.coocan.jp, which has the rule only), the readme of Pro\*C 11.1 and GaussDB; none tells the result. A thread of Stack Overflow (30213146) did not open (403).
  - Bing gave pages which have nothing to do with the question; Google gave no result to read; DuckDuckGo asked for a captcha.
  - A web search tool, two queries in English and one in Japanese (`EXECUTE IMMEDIATE` and a prepared `EXECUTE` of a SELECT, SQLCODE, methods 1 and 2): the guides of Oracle only (Pro\*C 8.1.5 to 26, Pro\*COBOL 8.0 to 26, Oracle Precompilers 21, Japanese 12.1). All say that the statement must not be a query, none what happens; no thread of a forum.

## Pro\*COBOL: EXECUTE with tables and single items in USING

Question: what `EXECUTE ... USING` does when only some of its host variables are tables, without `ARRAYLEN ... EXECUTE`. The guides say that it must not be, and none says what happens then.

- The rule in the entry of EXECUTE: "The host and indicator variables must be either all scalars or all arrays", in every guide of Pro\*COBOL from 8.0.3 to 26 (10.2, E-30) and in the Japanese editions.
- Chapter 9: "If one of the host variables in the USING clause is an array, all must be arrays. Otherwise, only one record is then processed", 8.1.6 to 26 (10.2, 9-11). The guides 8.0.3, 8.0.5 and 8.1.5, the Oracle Precompilers 1.8, 19 and 26 and Pro\*C/C++ 9.2, 19 and 26 have the first sentence only. The second sentence has two readings, and neither settles the point:
  - with tables beside single items one record is processed; then no page tells of which element of the tables;
  - with single items only, so with no table, one record is processed; then 9-11 says nothing of a mix.
- For running: in VALUES of INSERT and the like the mix "causes only the first element of any host table to be processed" (10.2, 7-10), of static statements.
- Samples: `EXECUTE ... USING` is in sample program 7 only, with single items.
- The web, 2026-12-29, in English, Japanese and Chinese, by the result pages of the search engines and not in a real browser, as none was connected on the machine of the search:
  - Yahoo! JAPAN gave the chapters of the guides and pages on Pro\*C. Read: the chapters of Pro\*C and Pro\*COBOL 19 in Japanese and of 11.1, uralowl.my.coocan.jp, ranger.uta.edu, PolarDB (help.aliyun.com) and cnblogs.com; none has more than the guides. A thread of Stack Overflow (1749691) did not open (403), and a page of juejin.cn came without its text.
  - Bing and Google gave no result to read; DuckDuckGo asked for a captcha.
  - Another search without a browser: [chapter 8 of the Pro\*C/C++ guide 9.2](https://docs.oracle.com/cd/B10500_01/appdev.920/a97269/pc_08arr.htm), "If any of the host variables is an array, all must be arrays", of the clauses VALUES, SET, INTO and WHERE; nothing on USING, nor on what a mix does. No post of Oracle staff.

## Pro\*COBOL: OPEN and FETCH of a cursor whose statement is no query

Question: what OPEN of a cursor for a prepared INSERT, UPDATE, DELETE, DDL or block does, what SQLERRD(3) has then, and what a FETCH gives.

- OPEN executes the statement: Programmer's Guide 10.2, 11-22 ("With non-queries, OPENing the cursor executes the dynamic SQL statement"), 11-25; the same in 26, 11.6.7. Pro\*C/C++ 19, Oracle dynamic SQL method 4: "If the statement is not a query (SELECT), the statement processing is completed after the OPEN".
- SQLERRD(3) is the rows processed: "the number of rows processed by the most recently executed SQL statement" (8-9), and Sample Programs 10 (11-34) and 12 (10-22) show it after such an OPEN as "NUMBER OF ROWS PROCESSED". "Zeroed after an OPEN statement and incremented after a FETCH statement" (8-9) is of a query, which only a FETCH follows.
- FETCH: no page found. It "returns a row from the active set" (11-27), which only a query has. Searched: Programmer's Guide 10.2 and 26, chapters 5, 8, 10 and 11; Pro\*C/C++ 19, chapters 14 and 15; Database Error Messages 19: ORA-01002 "fetch out of sequence" is of a cursor which is no longer valid, ORA-24338 of a statement not executed, ORA-24374 of output variables not defined; none names a statement which is no query.

## Oracle test databases: CONNECT refused under load, ORA-01012 after it (T0582, 2026-12-25)

The intermittent SQLCODE -1012 of the cli Oracle suite in the merge test came from CONNECTs which the listener refused with TNS-12516 because all PROCESSES of the instance were taken. `tools/oracle-db.sh` now raises PROCESSES from 200 to 400, and `tools/oracle-test.sh` ends with the listener refusals of its run.

Measured on the EC2 build machine (containers of `tools/oracle-db.sh`, Oracle AI Database 26ai Free 23.26.4, read-only):

- `listener.log` of `cobaltite-oracle-merge`: 122 TNS-12516 refusals with `DEDICATED handler blocked by listener: load = 199`, at 12:25 to 12:32 and 13:43 to 13:50 UTC. Those are the red merge runs of batches 271b and 272. The task container had 13, at 10:35 UTC.
- `V$PARAMETER`: `processes` 200, `sessions` 322, `cpu_count` 2. `V$RESOURCE_LIMIT` right after a start: 91 processes in use with no session of a test.
- A program whose CONNECT is refused goes on without a connection, and its next statement fails with ORA-01012, as Pro\*COBOL does. In the merge test the machine is loaded, so the processes of the tests live longer and more are connected at once.

Sources:

- Oracle AI Database Reference 23, PROCESSES (GUID-B757AF80): the maximum number of user processes; not modifiable while the instance runs; it must allow for the background processes.
- Oracle Net Services Administrator's Guide 26 (Japanese), 16.3.10 ORA-12516 (GUID-9CDAFB4E), and the error help page of ORA-12516: the listener refused the connection; the service handler may be blocked and not take new connections.
- Security Guide 26, What Are the Built-in Password Protections (GUID-F589A896): a failed login is delayed, and for non-administrative users an exclusive lock covers the delay; a profile with FAILED_LOGIN_ATTEMPTS UNLIMITED is the remedy. The DEFAULT profile of the containers has FAILED_LOGIN_ATTEMPTS UNLIMITED (measured), so the deliberate wrong password of `host_length_with_the_database` is ruled out as the cause.

Search (Playwright, headless Chromium, 2026-12-25):

- Google: HTTP 429 (`/sorry/`) at the first query. DuckDuckGo: image challenge. Bing: unrelated pages (travel).
- Yahoo! JAPAN: `oracle "failed login" delay "SEC_MAX_FAILED_LOGIN_ATTEMPTS"` led to the Security Guide pages above; `TNS-12516 "handler blocked" PROCESSES 上限` and `ORA-12516 监听 processes 参数 连接被拒` led to the Net Services page above and to blogs and Q&A sites (they too name PROCESSES; no evidence by themselves).
- Fetched with curl: Security Guide 19 and 26 `configuring-password-protection.html`, Net Services Reference 23 `parameters-for-the-sqlnet.ora.html` and `oracle-net-listener-parameters-in-listener-ora.html` (nothing on handler blocking), Database Reference 23 `PROCESSES.html`, `docs.oracle.com/en/error-help/db/ora-12516/`.

<a id="mf-dialect-rm-bs2000-t0592"></a>

## Micro Focus: DIALECT"RM" and DIALECT"BS2000" (T0592, 2026-12-26)

The lists of both dialects and most of what they change were found, mostly in the local manuals. What is open: the BS2000 add-on. The IBMCOMP subset is done as the storage of RM/COBOL, the CALL flag by the call convention 1024, and the RM/COBOL file formats are in [the record below](#rm-cobol-file-formats). The findings are in [micro-focus.md](micro-focus.md#mf-dialect-rm-bs2000).

Local (`reference/`, 2026-12-26):

- HRCDRHCDIR2P, 37 copies in the Japanese editions of Enterprise Developer and Visual COBOL 2.1 to 11.0: RM and ACU are linked from 2.3 Update 1 on; 2.1 to 2.3 list ANS85, BS2000, BS2000-OFFLOAD, COBOL370, DOSVS, ENTCOBOL, ISO2002, MF, MVS, OS390, OSVS, VSC21 to VSC24.
- GUID-FFB75D4D (RM) in 21 editions, and HRCDRHCDIRB1 and B2 (BS2000) in all, compared item by item.
- HRLHLHDRMF01 (RM syntax) and HRLHLHDSNI01 (BS2000 syntax) with their subpages; `lhdsni01` of Server Express 4.0 SP1 and SP2, Net Express 5.0 and 5.1 WP1, Mainframe Express 3.0.
- cyadir of Server Express 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 SP2 and 5.0 (Japanese), and rhcdir2p, rhcdirb1, rhcdirb2 of REUZE Developer 6.0d.
- The RM/COBOL 12 Language Reference and User's Guide (`reference/rm-cobol/`): BINARY-ALLOCATION (User's Guide p. 315), COMP format (Appendix C, p. 462), SYNCHRONIZED (Language Reference p. 139).
- Not found locally: the page of the call convention bits. The Japanese mirrors have it only as HHMXCHMIXL19, which was missing here and was fetched.

Mirrors and sites, fetched with curl (2026-12-26):

- `docs-be.rocketsoftware.com/api/bundle/enterprisedevelopereclwin_ug_120/page/<page>`: the topic IDs came from the local `toc.json` of Enterprise Developer 12.0. Directive pages that appear more than once answer 404 (`{"error_code":404}`) without a suffix and need `_1` or `_2`. 27 pages were stored.
- `www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>.html`: 7 pages stored. `manuals/ED23U1/Eclipse/GUID-DE0AF376…` answered 404. `VC23U2`, `VC30` and `VC40` answered 200 with an empty body.
- `www.microfocus.com/documentation/visual-cobol/{VC23,VC30,VC40}/EclWin/GUID-DE0AF376…`: 301 (moved to Rocket).
- `bs2manuals.ts.fujitsu.com`: the COBOL85 V2.3 page lists the Reference Manual (1998-05), the User Guide (2014-07) and the V2.3A Release Notes (2012-06). The first two were stored (`download/manual/1135`, `1136`).

Browser (Playwright MCP, headless Chromium, 2026-12-26):

- Google: `/sorry/` (HTTP 429) at the first query, `"DIALECT" "BS2000" site:docs.rocketsoftware.com`. Not bypassed.
- DuckDuckGo: the image challenge on `html.duckduckgo.com` and `lite.duckduckgo.com`. Not passed. `duckduckgo.com` gave an empty result page for `"DIALECT" "BS2000" COBOL Micro Focus`.
- Bing: no results for `"DIALECT" "BS2000" site:docs.rocketsoftware.com` (cn market). Unrelated pages for `"DIALECT" "BS2000" Micro Focus COBOL` (`setmkt=en-US`) and for `DIALECT RM IBMCOMP "word-storage mode" RM/COBOL` (`cc=US`): travel pages and an unrelated company.
- Yahoo! JAPAN: works.
  - `DIALECT BS2000 COBOL 方言`: HRCDRHCDIR05 (VC40, ED21), cyadir of SE50, HRCDRHCDIR0W (VC60, ED22), the indexes of ED23U1; nothing beyond the pages above.
  - `"COBOL85" BS2000 "Reference Manual"`: the Fujitsu BS2000 documentation page of COBOL85 V2.3 (stored), copies of Fujitsu manuals on a private site (not used), COBOL2000 datasheets.
  - `"word-storage mode" IBMCOMP RM/COBOL`: RM DIALECT setting and "Compiling RM/COBOL Programs Without DIALECT"RM"" of Visual COBOL 9.0 on docs.rocketsoftware.com (the same text as above), rhcdir0w of REUZE 6.0d, the COBOL-IT compatibility topics; nothing that names the flags.
  - `"BS2000-OFFLOAD"`: the dead-code analysis restrictions of ED 2.2 Update 2 (GUID-6B17F40E: lists BS2000 and BS2000-OFFLOAD as Siemens BS2000 COBOL), rhcdircd of REUZE 6.0d, the readme of Visual COBOL 6.0 (fix #26440, the entries of TRUNC, BS2000-OFFLOAD and INFORETURN corrected).
  - `Micro Focus COBOL 编译指令 DIALECT RM 方言` (Chinese): cyadir of SE50, GUID-B364669E of VC50, mcdire of REUZE 6.0d (no RM or BS2000 in it), unrelated pages.
- WebSearch: `"DIALECT\"RM\"" IBMCOMP "subset of flags" word-storage mode RM/COBOL` found the same pages of Visual COBOL 3.0 to 8.0 (GUID-FFB75D4D, GUID-DE0AF376, BKCGCGRMSCS002, HRCDRHCDIR3M, HRCDRHCDIR5R) and nothing that names the flags.

Ruled out: the challenges of Google and DuckDuckGo were not bypassed. Copies of manuals on private sites, forum and blog posts are not owner-published manuals. The compilers of Micro Focus and Fujitsu were not used.

<a id="mf-comp-unpacked-assign-printer-t0597"></a>

## Micro Focus: COMP"UNPACKED" bytes and ASSIGN-PRINTER"" (T0597, 2026-12-26)

The bytes of `COMP"UNPACKED"` and the empty value of `ASSIGN-PRINTER` are settled from Micro Focus pages; the conclusions are in [micro-focus.md](micro-focus.md#mf-comp-unpacked-assign-printer). This is what was searched.

- Local manuals (`reference/micro-focus/`, all sets): `unpacked` and アンパック; `ASSIGN-PRINTER` with the form of its syntax diagram per folder; `COMPUTATIONAL-VERSION` (no hit in any Micro Focus set); `assign to printer` in the file handling books (`fhorgs.htm` of Server Express 4.0 SP2: printer files only).
- Hits that answered: BKCGCGRMDF (Visual COBOL 11.0 Japanese, stored by T0592), ldo1742952238637, zwz1742952253654 and sjz1742952238557 (Enterprise Developer 12.0, stored by T0592), HRLHLHDRMF01 of 2.3 to 11.0, `cgrmdf.htm` of Server Express 4.0 SP2, `compatibility-guide-32.htm` and `-102.htm` of COBOL for UNIX (HP MPE/iX 5.0), HRCDRHCDIR1E and cyadir of every version, HRCDRHCDIR58.
- amc.rocketsoftware.co.jp, `manuals/<set>/BKCGCGRMDF.html` (curl, 2026-12-26): ED21/html 404; ED22, ED22U2, ED23, ED23U1 (`html/`), ED23U2, VC23U2, ED30, VC30, VC40 (`Eclipse/`) 200, all with the same sentence; ED22, ED23, ED23U1 and ED30 stored. `manuals/{ED23,ED23U1}/html/HRCDRHCDIR1Z.html`: COMP without a parameter in both.
- RM/COBOL User's Guide 12 (`reference/rm-cobol/`, pdftotext): Appendix C pp. 461 and 462, Chapter 10 pp. 317 and 318 (COMPUTATIONAL-TYPE, COMPUTATIONAL-VERSION on p. 318).
- WebSearch (2026-12-26): `"COMP\"UNPACKED\"" Micro Focus RM/COBOL directive` and `Visual COBOL RM/COBOL compatibility "unpacked" COMP data format sign byte DIALECT"RM"`: the pages above on microfocus.com and docs.rocketsoftware.com, `sx20books/cgrmdf.htm`, the HP MPE/iX reprint (`BB243390051.15068/37.htm`), a supportline tip of ACUCOBOL (another product); nothing new.
- Browser (Playwright MCP, headless Chromium, 2026-12-26):
  - Yahoo! JAPAN: `"COMP" "UNPACKED" "DIALECT" RM COBOL` (RM DIALECT setting and the page without DIALECT"RM" of Visual COBOL 9.0 on docs.rocketsoftware.com, the RM/COBOL 8.0 Language Reference, GnuCOBOL guides); `COMP"UNPACKED" RM/COBOL 符号 バイト Visual COBOL` (the same page, unrelated hits); `RM/COBOL COMP 非压缩 十进制 符号字节 Micro Focus` (no results); `"ASSIGN-PRINTER" 指令 COBOL` (HRCDRHCDIR1E of VC 9.0, HRCDRHCDIR0W of VC 6.0 and ED 2.2, cyadir of SE 5.0, rhcdir0w of Reuze 6.0d, the ASSIGN-PRINTER page on docs.rocketsoftware.com: all already in `reference/`).
  - Bing (`setlang=en`): `"COMP\"UNPACKED\"" OR "COMP UNPACKED" RM/COBOL site:docs.rocketsoftware.com` no results; `Micro Focus RM/COBOL COMP unpacked decimal sign byte 0C 0D DIALECT RM` unrelated pages (Wikipedia "Micro", Microsoft).
  - DuckDuckGo (`html.duckduckgo.com`, `"ASSIGN-PRINTER" "DIALECT" RM empty filename`): image challenge, not passed.
  - Google (`"COMP\"UNPACKED\"" RM/COBOL`): `/sorry/` (HTTP 429), not bypassed.
- Not found anywhere: what Micro Focus does with a sign byte other than 0Ch or 0Dh, or a digit byte above 09h, in a `COMP"UNPACKED"` item; the letter case of the name that `ASSIGN-PRINTER()` takes from the SELECT. (That `dd_` mapping applies to it was found later: [T0604](#mf-assign-printer-empty-t0604).)
- `DISPLAY` and `NUMERIC` of such items (T0603, 2026-12-26):
  - Local manuals: the DISPLAY statement of Visual COBOL and Enterprise Developer (HRLHLHPDF80D), Net Express 3.0, 3.1 and 5.0, Server Express 1.0, 2.0, 4.0 SP2 and 5.0, Object COBOL 4.1 and 4.1.20: the same rule in all, "separate sign" without its place (list in `crates/cobaltite-rules/rules/MF-run.toml`); class conditions (HRLHLHPDF60H); RM/COBOL 12 Language Reference, pp. 219, 301 and 306, and User's Guide, pp. 318 and 462.
  - Yahoo! JAPAN, `Micro Focus COBOL DISPLAY statement COMP signed "separate sign" leading trailing`: the RM/COBOL 8.0 Language Reference on supportline (does not answer; the RM/COBOL manuals here were read instead), the storage page `lhclan` of Reuze 6.0d (opened: storage only), the release notes of Visual COBOL 11.0 (read as the three PDFs in `reference/micro-focus/visual-cobol-11.0-en/`: they do not name `UNPACKED` or `DISPLAY` of a signed `COMP` item; the nearest is the new parameter of `DISPSIGN`, a "leading or trailing separate sign, depending on the data definition", p. 9 of Visual COBOL and p. 10 of Enterprise Developer, which is for the mainframe dialects only, p. 25 there and HRCDRHCDIRA0), IBM and third-party pages. `Visual COBOL DISPLAY 文 COMP 符号付き 分離記号 表示 符号 位置`: HRLHLHPDF80D of Visual COBOL 9.0 (already in `reference/`), pages of other vendors. The hits of other vendors and third parties were not opened, as they are no evidence for Micro Focus.
  - Bing: in English (`Micro Focus COBOL DISPLAY signed COMP item separate sign leading or trailing`) the result entries came without text; in Chinese (`Micro Focus COBOL DISPLAY COMP 有符号 显示 符号 位置`) only unrelated pages (Wikipedia "Micro", Microsoft).
  - DuckDuckGo: image challenge, not passed. Google: `/sorry/` (HTTP 429), not bypassed.
  - Not found: where the separate sign goes, and what stands for plus (UDT049).

<a id="mf-assign-printer-empty-t0604"></a>

## Micro Focus: the name of the file with ASSIGN-PRINTER() (T0604, 2026-12-26)

The filename mapping applies to the name which `ASSIGN-PRINTER()` takes from the SELECT. No page tells the case of its letters, what a hyphen in it does with `ASSIGN"EXTERNAL"`, or what an unusual `PRINT-EXT` gives; these are the points `UFI016` to `UFI018`. The conclusions are in [micro-focus.md](micro-focus.md#mf-comp-unpacked-assign-printer).

- Local manuals (`reference/micro-focus/`, all sets), for `ASSIGN-PRINTER`, `PRINT-EXT` and `TO PRINTER`:
  - HRCDRHCDIR1E and HRCDRHCDIR58 of Enterprise Developer 2.1 to 11.0, sej1742953123279 of 12.0, cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1, and the COBOL System Reference of 1994 (`cobol-for-unix-hp-mpeix-5.0/system-reference-2-32.htm` and `-40.htm`): the same sentences in all; none has the case of the letters or an example of an extension.
  - BKCGCGRMCIS002F004 of Visual COBOL 8.0 and Enterprise Developer 11.0: the `dd_` variable for such a file.
  - The changes of COBOL 3.2 (`cobol-3.2-sun/changes.1.html`): `dd_` mapping of `ASSIGN TO PRINTER`.
  - prdevc of Object COBOL 4.1 and Server Express 2.0, fhorgs of Server Express 2.0 and Net Express 3.1, BKFHFHORGSS006 and HHFLCHFILE0F of Visual COBOL 8.0: the kind of file.
  - HRLHLHPDF209 (the ASSIGN clause): the part after the last hyphen, for a name in the clause only.
  - For the default on UNIX (T0638), `LPT1` and `COBPRINTER` in all sets:
    - The file `LPT1`: `cobol-3.2.20-dgux/cbl_main.html`, the System Reference of 1994 (`system-reference-1-51.htm`, `-2-32.htm`), cyadir, fhname and prdevc of Object COBOL 4.1, prdevc of Server Express 2.0 and 4.0 SP2, cgrmci of Server Express 4.0 SP2, BKCGCGRMCIS002F004 of Visual COBOL 8.0 and Enterprise Developer 11.0. The sets of the other versions, 12.0 included, have no such page here and none says otherwise: for them `LPT1` is inferred.
    - `LPT1` as "First parallel printer": the device names in fhname of Server Express 1.0 to 5.1, `BKFHFHNAME` of Enterprise Developer 2.1 to 2.3 Update 1 and BKFHFHNAMES011 of 11.0. They name no platform; prdevc and BKCGCGRMCIS002F004 are for UNIX and win there.
    - `COBPRINTER`: only the process for `DISPLAY UPON PRINTER` (prdevc of Object COBOL 4.1 and Server Express 2.0, cyaenv of Server Express 4.0 SP2, GUID-F0C24B4E of Visual COBOL 2.3 Update 2, `system-reference-2-80.htm`).
- Browser (Playwright MCP, 2026-12-26):
  - Yahoo! JAPAN: `"ASSIGN-PRINTER" COBOL 指令 プリンタ ファイル名 大文字`, `"PRINT-EXT" "ASSIGN-PRINTER" COBOL extension file name` and `"PRINT-EXT" COBOL 指令 拡張子 ピリオド プリンタ`: HRCDRHCDIR1E of Visual COBOL 9.0, cyadir of Server Express 5.0, rhcdir0w of Reuze 6.0d, the index pages of 2.3 Update 1, and two pages of Enterprise Developer 9.0 on docs.rocketsoftware.com. `"ASSIGN-PRINTER" COBOL 指令 打印 文件名 大小写 扩展名` (Chinese): only an unrelated Redbook.
  - Opened on docs.rocketsoftware.com: ASSIGN-PRINTER (vfh1743705993427) and Run-time Behavior - General (ydg1743705977215) of Enterprise Developer 9.0: the sentences of the local pages, nothing more.
  - Bing: `"ASSIGN-PRINTER" "PRINT-EXT" COBOL directive` and `"ASSIGN-PRINTER" COBOL 编译指令 打印机 文件名 大小写` (the result entries of the first came without text), `Micro Focus COBOL PRINT-EXT directive extension ASSIGN-PRINTER file name`: only unrelated pages.
  - Google: `/sorry/` (HTTP 429), not bypassed. DuckDuckGo: image challenge, not passed.

<a id="mf-pipes-t0640"></a>

## Micro Focus: files whose name starts a process, and PRINTER-1 (T0640, 2026-12-26)

The pages tell how a pipe is named and opened, and the status 9/042 of a write to a process which has ended. None tells the status of `OPEN` in another mode (`UFI019`), what `CLOSE` gives for a command which failed (`UFI020`), what the marker `X"1A"` does on UNIX (`UFI021`), `REWRITE` on a two-way pipe (`UFI022`), or whether `ASSIGN-PRINTER()` names the file of `PRINTER-1` (`UFI023`).

- A pipe left open at the end of the run or at `CANCEL`: HRLHLHPDFC06 (`STOP RUN`) and HRLHLHPDF805 (`CANCEL`) of Enterprise Developer 2.1 execute "an implicit CLOSE statement without any optional phrases" for each open file, and no `USE` procedure. So `UFI020` is reached there as at `CLOSE`; no page tells of the exit code there either.
- Local manuals (`reference/micro-focus/`, all sets), for `Setting Up Pipes`, `パイプ`, `broken pipe`, `popen` and `PRINTER-1`:
  - BKFHFHNAMES012 of Visual COBOL 2.3 Update 2: a name can start another process, for LINE SEQUENTIAL and RECORD SEQUENTIAL files.
  - fhname of Net Express 3.0, 3.1, 4.0 and 5.0 and Server Express 1.0, 2.0, 2.2, 4.0 SP2, 5.0 and 5.1, and BKFHFHNAME of Enterprise Developer 2.1 to 2.3 Update 1: the three pipes. The two-way example of Server Express 1.0 and 2.0 is `"| sort"` without a marker, that of 2.2 `"| cat"`, the later ones sort with `x"1a"`.
  - 3.4.1.3 of fhname of Net Express 3.0 and Server Express 1.0 and 2.0 contradicts what sort does: after one `WRITE` the program "then reads one record from the standard output of the sort process", without a marker or `CLOSE`, while sort writes nothing before the end of its input. No page tells that the `READ` ends the input; `| cat` of 2.2 works with either reading. So a `READ` waits, with a warning.
  - 2.3.6 and 2.3.6.1 of fhname of Object COBOL 4.1, and COBOL 3.2 (System Reference, p. 51 of Volume 1, B2433-90044): only by a variable; not with several paths, records of varying length, several records or RECORDING MODE; for a name of one element without `$`; `OPEN EXTEND` is `OPEN OUTPUT`; popen(). A write to a file opened I-O gives an error unless `|` maps it, which error is not told.
  - Run-time error 042, "Attempt to write on broken pipe": fhscod of Object COBOL 4.1 and Server Express 1.0 and 2.0, the error messages of Server Express 2.0 and 4.0 SP2.
  - BKCGCGRMCIS002F004 of Visual COBOL 8.0 and Enterprise Developer 11.0, cgrmci of Server Express 4.0 SP2: `dd_LPT1=">lp"`.
  - `PRINTER-1`: prdevc of Object COBOL 4.1 (16.2.1) and of Server Express 2.0 and 4.0 SP2 (15.2.3), the file `LPT2`; HRLHLHPDF209, the second printer, with no further one. HRCDRHCDIR1E, sej1742953123279 and cyadir tell of `ASSIGN TO PRINTER` only.
- Fetched from amc.rocketsoftware.co.jp and kept in `reference/`: BKFHFHNAMES013 (`>`), BKFHFHNAMES014 (`<`), BKFHFHNAMES015 (`|`) and HRERRHRERR18 (042: "trap the error status of the write", then open the file again) of Visual COBOL 2.3 Update 2 and Enterprise Developer 11.0; HHFLCHNAME07, HHFLCHNAME08 and HHFLCHNAME09 (examples) of Visual COBOL 2.3 Update 2.
- Browser (Playwright MCP, 2026-12-26):
  - Yahoo! JAPAN: `Micro Focus COBOL パイプの設定 ファイル名 CLOSE ファイル状態 終了コード`, `"setting up pipes" filename mapping pipe CLOSE`, `"PRINTER-1" LPT2 dd_ UNIX pipe lp` and one in Chinese: index pages on amc, a readme of COBOL Server 2.3, the FAQ of a dealer, IBM and opensource COBOL pages, CSDN; none tells of a pipe.
  - Bing: two queries in English and one in Chinese: only unrelated pages.
  - Google: `/sorry/` (HTTP 429), not bypassed. DuckDuckGo: image challenge, not passed.
  - docs.rocketsoftware.com: BKFHFHNAMES015 of Enterprise Developer 8.0: 404.

## Micro Focus: `VALUE OF FILE-ID` beside `ASSIGN TO PRINTER` without a name

No page tells which of the two names the file. The clause is refused there; beside a name in `ASSIGN`, and beside `DISK` alone, the pages name the file of `FILE-ID`.

- HRLHLHPDF40S (Enterprise Developer 2.1 to 11.0; gJroH63ppU7bbgresYsPxw of Visual COBOL 12.0): the clause overrides an external file reference, a data-name or a literal. `PRINTER` is none of them.
- HRLHLHPDF209: only `DISK` alone takes its name from `VALUE OF FILE-ID`; `PRINTER` alone is the printer.
- COBCH1658 (GUID-2AE60433 of 2.2): "overriding the external-file-reference already specified in an ASSIGN clause".
- fhname of Object COBOL 4.1, the assignment by a literal: `VALUE OF FILE-ID` only with `DISK`.
- The restrictions for programs of RM/COBOL (GUID-DE0AF376 of Visual COBOL 8.0 and 11.0) tell only of the undeclared data-name in `FILE-ID`, which is defined implicitly. So it is with `DIALECT"RM"`, and for RM/COBOL itself (Language Reference 12, p. 107: `PIC X(256)`). Without `DIALECT"RM"` HRLHLHPDF40S counts, where it "must be defined": such a name is refused.

<a id="mf-assign-qualified-external"></a>

## Micro Focus: a qualified name in ASSIGN with ASSIGN"EXTERNAL"

No page tells which file `ASSIGN TO PRINTER N OF G` names with `ASSIGN"EXTERNAL"`: the point `UFI026`.

- Local manuals (`reference/micro-focus/`, all sets), for `external-file-reference`, `外部ファイル参照` and an `ASSIGN` with `OF` or `IN`:
  - HRCDRHCDIR1D of Enterprise Developer 10.0 and 11.0 (Japanese): with `EXTERNAL` the clause has an external-file-reference.
  - BKFHFHNAMES006 of Enterprise Developer 11.0 (Japanese): the external-file-reference is a COBOL word, of which only what is after the last hyphen counts.
  - HRLHLHPDF209 of Enterprise Developer 2.1 to 11.0 and the language reference of COBOL for UNIX 5.0 (`language-reference-29.htm`): "All data-names can be qualified", without a word on the external-file-reference.
  - No example of an `ASSIGN` clause with `OF` or `IN`.
- Browser (Playwright MCP, 2026-12-26):
  - Yahoo! JAPAN, in English, Japanese and Chinese, and with `site:docs.rocketsoftware.com`: lhpdf209 of Reuze 6.0d, BKFHFHNAMES006 of Visual COBOL 4.0, fhname, cyadir and emsynt of Server Express, the ASSIGN page of 9.0; only the known sentences in the results.
  - Bing: only unrelated pages. Google: `/sorry/` (HTTP 429), not bypassed. DuckDuckGo: image challenge, not passed.

<a id="mf-assign-console-with-name"></a>

## Micro Focus: KEYBOARD or DISPLAY before the name of a file

The pages of Object COBOL 4.1 and of Server Express 2.0 to 5.1 disagree on the organization of a file with `ASSIGN TO KEYBOARD` or `DISPLAY` and a name: the point `UFI029`. In the other versions the word is ignored.

- Line sequential, with `:CI:` or `:CO:` only where no name is given: prdevc, 16.2.1 of Object COBOL 4.1 and 15.2.3 of Server Express 2.0, 2.2, 4.0 SP1, 4.0 SP2, 5.0 and 5.1. The page of 2.2 and that of 4.0 SP1 are the same bytes. None says whether a name after the word changes the organization.
- "That keyword is ignored" with a name after it, without a word on the organization:
  - lrpdf2 of Object COBOL 4.1, Server Express 1.0 to 2.2 SP1 and Net Express 3.0 to 4.0; lhpdf209 of Server Express 4.0 SP1 to 5.1 and Net Express 5.0 and 5.1.
  - lhpdf209 of REUZE Developer 6.0d, for levels 13 and 14.
  - `language-reference-29.htm` of COBOL for UNIX of 1994, for 3.2; HRLHLHPDF209 of Enterprise Developer 2.1 to 11.0, and the page of 12.0.
- Searched without result: prdevc or another page which gives the two words an organization in the sets of COBOL 3.2, COBOL for UNIX, Net Express, Enterprise Developer and Visual COBOL; fhorgs, BKFHFHORGS and HHFLCHFILE of all sets.
- The mirror `https://www.amc.rocketsoftware.co.jp/manuals/`: `SE51`, `SE50`, `SE40`, `SE40SP2` and `SE22/books` have `prdevc.htm`; `NE`, `NE31`, `NE40`, `NE50` and `NE51` answer 404.
- Browser (Playwright MCP, 2026-12-26):
  - Bing, with the sentence of prdevc: only the page of Server Express 4.0 SP2 on that mirror.
  - Yahoo! JAPAN, in English, Japanese and Chinese, and with `site:docs.rocketsoftware.com`: only GnuCOBOL pages and the file name and file organization pages of Micro Focus, which say nothing of it.

<a id="mf-dialect-rm-storage-t0596"></a>

## RM/COBOL and DIALECT"RM": the FILLER byte of SYNCHRONIZED (T0596, 2026-12-26)

No page tells where the FILLER byte goes for the first item of a group after an odd number of bytes, for an item after a group which does not end on an even byte, for occurrences of an odd length, and for a redefinition at an odd address. These are the point UDT050. The rest of the clause and the sizes of binary items are settled by the pages below.

- Local manuals that answered:
  - Language Reference of RM/COBOL 12: p. 134 (a redefinition starts at data-name-2), pp. 139-140 (even bytes, the FILLER byte, each occurrence synchronized, only elementary items or `INDEX`), p. 143 (2, 4, 8 and 16 bytes), p. 145 (`INDEX`). User's Guide 12: p. 315.
  - Micro Focus: GUID-FFB75D4D, byc1742952256386, sjz1742952238557, GUID-DE0AF376, HRLHLHDRMF01U909 (n of `BINARY (n)` from 1 to 16), HRLHLHPDF40Q and HRLHLHCLANU935 (the next word with `IBMCOMP`).
- p. 139 also settles a redefinition of an item with `RIGHT`: the unused character positions are included in "the character positions redefined when this data item is the object of a REDEFINES clause", so it begins at the FILLER byte.
- Local manuals that do not tell the four layouts: the manuals of RM/COBOL 7.5, 8.0 and 9, and those of 12 with the supplements 12.07 to 12.14 (`SYNCHRONIZED`, implied FILLER, even byte).
- Browser (Playwright, headless Chromium, 2026-12-26):
  - Yahoo! JAPAN, `"RM/COBOL" SYNCHRONIZED句 偶数 バイト境界 FILLER 集団項目`: BKRFRFDATAS046 of Enterprise Developer 2.2 Update 2 (opened). It is the clause of ACUCOBOL-GT, whose RM/COBOL compatibility mode affects binary items only, while RM/COBOL pads any usage; so it is no evidence for RM/COBOL. The other hits were pages on the environment division, an error message list whose Japanese text could not be extracted, and help indexes.
  - Yahoo! JAPAN in English: IBM, a GnuCOBOL guide and unrelated pages.
  - Bing in English and Chinese (`"RM/COBOL" SYNCHRONIZED 子句 偶数字节 边界 FILLER 组项`): unrelated pages only.
  - DuckDuckGo: image challenge, not passed. Google: `/sorry/` (HTTP 429), not bypassed.

Under plain `IBMCOMP` no page tells the boundary of a `SYNCHRONIZED` item of 16 bytes, `BINARY (9)` to `BINARY (16)` (UDT051):

- Local manuals: HRLHLHCLANU935 (storage of up to 16 bytes, natural boundaries of 2, 4 and 8), HRLHLHCLANU936 (the boundary for the storage of the item, with an example of 4), HRLHLHCLANU937 (records on 8), HRLHLHPDF40N, HRCDRHCDIR3M, HRCDRHCDIR83 (`MFSYNC`: 2, 4 and 8), HRCDRHCDIR14 (`ALIGN"16 OPT"`, for level 01 and 77 only); "16-byte boundary" and its Japanese forms in all sets under `reference/micro-focus/`: no other hit.
- Yahoo! JAPAN, `Micro Focus COBOL IBMCOMP SYNCHRONIZED BINARY 16 バイト 境界 語記憶モード`: cyadir of SE 5.0, HRCDRHCDIR0W of VC 5.0, lrclan of SE 4.0 and help indexes of ED 2.3 Update 1, sets which are in `reference/`, and the COBOL converter of Oracle. In English (`"IBMCOMP" SYNCHRONIZED "16-byte" boundary Micro Focus COBOL word-storage`): a GnuCOBOL document only.
- Bing: no results for the English query; unrelated pages (Microsoft, Wikipedia) for `Micro Focus COBOL IBMCOMP SYNCHRONIZED 16 字节 边界 字存储模式`. DuckDuckGo: image challenge, not passed. Google: `/sorry/` (HTTP 429), not bypassed.

<a id="mf-dialect-mf-leaves-t0629"></a>

## Micro Focus: what DIALECT"MF" leaves alone (T0629, T0636, 2026-12-26)

The conclusion is in [micro-focus.md](micro-focus.md#mf-dialect-mf-leaves). This is what was searched.

- Local: HRCDRHCDIR2P, HRCDRHCDIRB7 and HRCDRHCDIR0X of `enterprise-developer-*-ja` and `visual-cobol-*-ja`; `other-books/t0420` (rhcdir2p, rhcdirb7); `reuze-developer-6.0d/t0424`; cyadir of Server Express 1.0 to 2.2 SP1.
- Local, for PREPROCESS and MF-OO: HRCDRHCDIR56 of Enterprise Developer 2.1 to 11.0 and Visual COBOL 2.3 Update 2 to 11.0 (none names DIALECT); cyadir of Object COBOL 4.1, 4.1.40 and 4.2 (MF-OO) and of Server Express 1.0 to 5.1 (PREPROCESS, no MF-OO); HRLHLHOOXT01 and HRCDRHCDIR4E, which only mention MF-OO.
- The sentence "the MF dialect sets the directives to their default values" (HRCDRHCDIR2P) is there from 2.3 Update 1 on, not in 2.1 to 2.3, nor in rhcdir2p of Server Express 4.0 to 5.1.
- `https://www.amc.rocketsoftware.co.jp/manuals/<edition>/<page>.html`:
  - GUID-FBE3DF53 (COPYSEARCH): 200 for ED21, ED22, ED22U1, ED22U2, ED23, ED23U1 (`html`), ED23U2, VC23U2, ED30 to ED110 (`Eclipse`). Only "MF" is described up to 4.0; "RM" and "RM-EXPANDED", with the dependency on DIALECT"RM", in 5.0 and later.
  - GUID-5E14B067 (PANVALET-INCLUDES-IN-COMMENTS): 404 for 2.1 to 6.0, 200 for 7.0 to 11.0.
  - GUID-EDF17D22 (INC-FORMAT): 404 for 2.1 to 8.0, 200 for 9.0 to 11.0.
  - `mf-toc.html` in the folders `ED21/html`, `ED23/html`, `ED23U2/Eclipse` and `VC23U2/Eclipse`: 404.
  - rhcdircc (TRUNCINC): 404 for SE40SP2, 200 for SE50 and SE51.
- docs-be.rocketsoftware.com, `api/bundle/<bundle>/page/<page>`: `visualcobolvs_ug_120`, `enterprisedeveloper_dg4_70_html` and `visualcobol_dg2_70_html`.
- Not searched: search engines and knowledge bases, as the manuals agree.

<a id="mf-one-path-t0641"></a>

## Micro Focus: two files of a run unit open on one path (T0641, 2026-12-26)

The manuals settle it from Net Express 3.0 and Server Express 1.0 on: unless both files are open `INPUT`, the second `OPEN` is unsuccessful with 9/065. For COBOL 3.2, Object COBOL 4.1 and the levels up to 10 they say that the `OPEN` is not checked, but not what happens to the records (`UFI024`).

- The rule:
  - Sharing Mode, HRLHLHCPRO01U019 of Visual COBOL 2.3 Update 2, Enterprise Developer 2.1, 10.0 and 11.0 (lrcpro of Net Express 3.0 to 5.1 and Server Express 1.0 to 5.1): the sharing mode and the open mode of an `OPEN` must be allowed by all other file connectors of the file, also within the same run unit; the conflict does not depend on where the other connector is.
  - BKFHFHSHAFS002 of Visual COBOL 2.3 Update 2: without `SHARING` and `LOCK MODE`, `OUTPUT`, `I-O` and `EXTEND` share with no other, `INPUT` with readers only while `OPENINPUTSHARED` is OFF, the default.
  - HRLHLHPDFA07, table of `OPEN` for a file which another connector has open (lrpdfa of Net Express 3.0 and Server Express 1.0 on). `OUTPUT`, and `EXTEND` of a relative or indexed file, are always exclusive.
- The status 9/065: BKFHFHSHAFS012 of Visual COBOL 2.3 Update 2, for `OPEN` of a locked file.
- Whether the run-time system looks inside the run unit:
  - `intra_process_record_locking` (HRRTRHRTCF0S of Visual COBOL 2.3 Update 2, cyconf of Server Express 4.0 SP2), TRUE by default: files are shared and locked inside the process, as when several programs open one.
  - `strict_file_locking` (GUID-0DC41FD2), in Visual COBOL 2.3 Update 2 and later, TRUE by default: the sharing options which apply are enforced; an unexpected failure of `OPEN` can come from it. It is not in the lists of the versions before.
  - mgrunt of Server Express 4.0 SP2: `same_proc_excl_detection` is ignored while `intra_process_record_locking` is TRUE. Its sentence that a second `OPEN` in a run unit gives no error is about the older tunable.
  - Old KB 14631 of Micro Focus (<https://community.rocketsoftware.com/rocket-net-express-server-express-30/file-status-9-065-opening-output-file-23002>): one program opens a file `INPUT` and `OUTPUT` by two names; Server Express 5.1 gives 9/065, which is correct, and Object COBOL Developer Suite did not take the two opens into account.
- COBOL 3.2 and Object COBOL 4.1:
  - `same_proc_excl_detection`, FALSE by default, leaves such an `OPEN` unchecked (release notes of 3.2, "Detection of multiple OPENs"; p. 19 of the System Reference Vol 2).
  - fhexfh of Object COBOL 4.1, "Opening a File More Than Once": several files can be open on one physical file; fhmusr 6.7.3: a `CLOSE` can lose the locks of the other.
  - No page tells whether one sees what the other wrote, or what the file holds in the end. No manual of a level before 10 has more.
- `AUTOLOCK` (HRCDRHCDIR1F) and `FILESHARE` (HRCDRHCDIR36): the default is automatic locking instead of exclusive for `INPUT`, `I-O` and `EXTEND`, so the table allows more.
- `LOCKING` of the directive `MS` (HRLHLHDMSO01U913, HRLHLHDMSO01U914): sequential files are `EXCLUSIVE`; relative and indexed ones are `AUTOMATIC` by default, which locks the current record, or `MANUAL`, with several locks. `NO LOCKING` is `EXCLUSIVE`. What `EXCLUSIVE` does to a second `INPUT`: [its own search](micro-focus.md#ms-locking-exclusive-input).
- An `EXTERNAL` file whose programs differ in `AUTOLOCK`, `FILESHARE`, `MS` or `LOCKING`: none of the pages above, nor the `EXTERNAL` clause (HRLHLHPDF409), tells which program counts. Refused only at an `OPEN` whose result depends on it, but at the `CALL` where only one of them has the file for itself (`EXCLUSIVE`).
- The web, 2026-12-26: for `same_proc_excl_detection`, and for a file opened twice in one run unit with 9/065, in English, Japanese and Chinese.
  - Yahoo! JAPAN: the index of Server Express at amc.rocketsoftware.co.jp (mgrunt, above) and KB 14631.
  - Bing: nothing about COBOL in the hits.
  - Google answered with a CAPTCHA (429), and DuckDuckGo gave a page without results. Neither was gone round.
- Not told by any page: what counts as the same path. Here it is the same file on the disk; a device is not one.

<a id="mf-two-runs"></a>

## Micro Focus: two runs with one relative or indexed file (2026-12-26)

The manuals settle it for every version: without `SHARING`, `LOCK MODE` and the directives for record locks, a file open `OUTPUT`, `I-O` or `EXTEND` is exclusive, and the `OPEN` of another run unit has the status 9/065. No point is left open, so none was registered.

- Net Express 3.0 and Server Express 1.0 and later: the pages of [two files on one path](#mf-one-path-t0641). Sharing Mode (HRLHLHCPRO01U019) names file connectors of the same or another run unit.
- Object COBOL 4.1, `fhmusr.htm`:
  - 6.2.1, Default locking: files opened `I-O`, `OUTPUT` or `EXTEND` acquire an exclusive lock; one opened `INPUT` can be opened `INPUT` by others.
  - 6.2.2, Locking Files: a file cannot be opened in exclusive mode while another user accesses it, and the status is 9/065.
- COBOL 3.2:
  - `main.1.html` of the release notes: without `LOCK MODE IS`, files opened `INPUT` are shareable, and those opened `OUTPUT`, `I-O` or `EXTEND` are exclusive.
  - `changes.1.html`, "Detection of multiple OPENs": before `same_proc_excl_detection` only requests of a different run unit were verified. So they always were.
  - The status, "file locked", 9/065: User Guide p. 36.
- `UFI024` is about two files of one run unit and does not count here.
- Levels before 10 have no page of their own, but the same sentence of `changes.1.html` states what the products before 3.2 did: "Previously, requests from a different run unit only were verified." It is the evidence for them.
- What a second run gets with `AUTOLOCK`, `FILESHARE` or `MS` is settled too (record locks, status 9/068), but not done between two runs.
- Not told by any page, as it is of Cobaltite: the names of the files with the locks, and what happens where no lock can be made.

<a id="other-dialects-two-runs"></a>

## Other dialects: a relative or indexed file which another run, or another SELECT, has open (2026-12-30)

**GnuCOBOL**, measured with cobc 3.2.0 on Linux, indexed file handler BDB. No other handler was measured.

- Two runs, relative file, the 16 pairs of INPUT, I-O, OUTPUT and EXTEND: 00 for INPUT beside INPUT, 61 for the other 15. `LOCK MODE IS MANUAL`, `AUTOMATIC`, `EXCLUSIVE`, `WITH LOCK ON MULTIPLE RECORDS` and `SHARING WITH ALL OTHER`, in the `SELECT` and the `OPEN`, change nothing; `OPEN INPUT WITH LOCK` beside INPUT is 00. By a hard link the file is found too. Sequential and line sequential files: the same 16.
- Two runs, indexed file: 00 for all 16. Of two runs which each replace another record one change is lost.
- After the 61: without `FILE STATUS` the run ends with `file sharing conflict (status = 61)` and exit code 1; `EXCEPTION-STATUS` is `EC-I-O-FILE-SHARING`, `EXCEPTION-FILE` `61F`. `SORT` with `USING` or `GIVING` of such a file sets `SORT-RETURN` to 16, writes nothing into the file of `GIVING`, and leaves the file status as it was.
- A file which may only be read and which another run has open: 61 for INPUT, 37 for I-O.
- One run with two `SELECT`s of one file: both 00. A relative file has the changes of both. Of an indexed one the change of the file closed first is lost, and the other `SELECT` reads the old record until that `CLOSE`. The first `CLOSE` gives back the lock of the run.
- One run which reads a file by one `SELECT` and writes it anew by the other, `OPEN OUTPUT`: an indexed file has all records afterwards, a relative one is empty for the reader.
- Two `SELECT`s of an indexed file with the same alternate keys in another order: `READ` by an alternate key of the second gives 23.
- One run with two `SELECT`s whose records have other lengths, 8 and 12 characters: both have 00, in every order.
  - Relative: each reads and writes at the places of its own length. In a file with 3 records of 8, the longer one gets record 1, parts of records 2 and 3 for record 2, and 30 for record 3; its `REWRITE` of record 2 writes over the end of record 2 and the length of record 3 of the other one. `OPEN OUTPUT` of the longer one beside `INPUT` of the shorter one: 00, and all of its records are in the file.
  - Indexed: each reads whole records, whether they have one length or several. The `CLOSE` which comes last wins. A file which got a longer record gives the shorter `SELECT` 39 at `OPEN`, or 43 at `READ`.

**IBM.**

- z/OS 2.1 DFSMS Using Data Sets, SC23-6855-02: pp. 199-200, cross-region SHAREOPTIONS 1 to 4 and DISP; p. 194, one control block structure for several ACBs on one DD statement ("the default") or with `MACRF=DSN`; else a task is treated like another address space. The same page: "During load mode processing, you cannot share data sets"; for create and reset the program has the data set alone.
- Enterprise COBOL Programming Guide 6.5, p. 207: mismatches of the organization, the prime record key, the alternate record keys, the maximum record size and the record type give 39; Language Reference 6.5, pp. 154 and 310. DUPLICATES and the order of the keys are not named.
- Enterprise COBOL Language Reference 4.2, 5.2 and 6.1 to 6.5, table of the file status: 93, "For all files, except QSAM: Resource unavailable" (6.5: p. 312).
- Enterprise COBOL Programming Guide 4.2, 6.2, 6.4 and 6.5 (p. 9), and COBOL for OS/390 & VM 2.2: two files should not use the same ddname; "otherwise, results could be unpredictable".
- Not found in these books: which `MACRF` the COBOL run time uses, and what two ddnames for one data set give in one run.

**X3.23-1985.** 9x is for a condition of the implementor (VII-5, VIII-5, IX-6). There is no word on another run unit or on two file connectors for one file (searched: file connector, shared, run unit, same file). `REWRITE` replaces a record in the mass storage file (IX-33). The fixed file attributes, set when the file is created, are listed on XVII-75 and XVII-76: for an indexed file also the prime record key, the alternate record keys and the collating sequence; IX-11 has the number of the alternate keys. Status 39 is on VIII-4 and IX-5. The fixed file attributes include the minimum and maximum record size and the record type, for every organization (XVII-75).

Examples: the JCL of the two methods on p. 194 of SC23-6855-02. The Programming Guides have none with two files for one data set.

<a id="mf-record-locks"></a>

## Micro Focus: shared files and record locks (2026-12-26)

The manuals settle who can open a file together with whom, by `LOCK MODE`, `SHARING`, `WITH LOCK` and the directives, which phrases for locks a `READ` can have, and when a record is locked and freed. The points which they leave open are listed below.

- What tells how a file is shared:
  - BKFHFHSHAFS002 of Visual COBOL 2.3 Update 2 (fhshaf of Server Express 4.0 SP2, 5.0 and 5.1) and HRLHLHCPRO01U019 have the order: `SHARING` of `OPEN`, `SHARING` of the `SELECT`, `WITH LOCK`, `LOCK MODE`, and the mode.
  - HRLHLHPDFA07, table 14-3 of `OPEN`, tells which `OPEN` succeeds, and that `SHARING WITH ALL OTHER` without `INPUT` needs `LOCK MODE`.
  - HRLHLHPDF209 (`LOCK MODE` in the `SELECT`) and HRCDRHCDIR5R (`RM`).
- The phrases of `READ`:
  - HRLHLHPDFB03 of Visual COBOL 2.3 Update 2, formats 1 to 5 and their syntax rules (HRLHLHPDFB02 of later versions).
  - HRLHLHPDF611, tables 10-5 to 10-7. `READ WITH LOCK` with multiple manual locks is in it, and in Visual COBOL 12.0, while HRLHLHPDFB03 names `WITH KEPT LOCK` only. It is accepted.
  - The messages COBCH0350 to COBCH0352: HRERRHSERR9V, HRERRHSERR9W, HRERRHSERR9X.
- `COMMIT` and `ROLLBACK`: HRLHLHPDF808, HRLHLHPDFB06.
- Two rules of one page which contradict each other: HRLHLHPDFA07 has a file open `OUTPUT`, and a relative or indexed one open `EXTEND`, always exclusive, and its table lets others have it with `SHARING WITH ALL OTHER` or `READ ONLY` (`UFI025`).
- `LOCK MODE` of a line sequential file: "documentary" in HRLHLHPDF209 and in the table of HRLHLHPDF611, while the text of HRLHLHPDF611 and BKFHFHSHAFS002 speak of such files being shared. The page of the clause is followed.
- Sequential files: lrpdf6 of Server Express 2.0, 10.1.6.5.3 and 10.1.6.5.4 with tables 10-5 and 10-6 (HRLHLHPDF611): a record sequential file can be shared open `INPUT`, `I-O` and `EXTEND`, and only `I-O` locks records ("No lock" for `EXTEND`); in a line sequential one records "cannot be locked" (BKFHFHSHAFS003). HRLHLHPDFB03 has run units extend one file together, with the records "in unspecified order".
- Knowledge base (community.rocketsoftware.com): KB 4038 (`REWRITE` frees the lock of the record just read), KB 4543 and KB 7229 (9/068 inside one run unit), KB 7274 (unexpected 9/068).
- Also read: these chapters of Enterprise Developer 6.0, 8.0 and 11.0, Visual COBOL 11.0 and 12.0; Net Express 3.1, Server Express 2.0 and 5.1 WP2; fhmusr of Object COBOL 4.1; the MPE COBOL 5.0 system reference.
- Not settled by any of them, of the locks for records: whether `READ IGNORE LOCK` locks a free record (`UFI034`); `UNLOCK` and the locks of another `SELECT` of the run unit (`UFI036`); whether a failed operation frees the single lock (`UFI035`); what is locked in a file which only `SHARING` lets others have (`UFI033`; HRLHLHCPRO01U019 has record locks "in effect" with `READ ONLY` and `ALL OTHER`, and HRLHLHPDF209 has `SHARING` tell whether they have an effect, but neither names a `READ` which locks); the `RELATIVE KEY` after 9/068 (`UFI037`, below); `SORT USING` over a locked record, whose `OPEN` is refused.
- `RETRYLOCK`, HRCDRHCDIR5P, has two texts:
  - Enterprise Developer 2.1 to 2.3, and cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.0: it "affects a file only if the file has a FILE STATUS item but there is no declarative specifically for that file".
  - 2.3 Update 1 and later, to 11.0: it has no effect if all of these hold: the file has `FILE STATUS`, the file has declaratives, `RM` is set.
  - A `USE` for a mode is not "specifically for that file". The later text does not speak of it; it is read in the same way, so that such a `READ` waits.
  - Whose `FILE STATUS`, `USE` and directive count for a `GLOBAL` file which a contained program reads, or an `EXTERNAL` one whose programs differ: no page tells it. Looked up:
    - All pages of `reference/micro-focus` with the word `RETRYLOCK`: HRCDRHCDIR5P and bqn1742953124521, cyadir, rhcdir5p; the lists of directives; `READ` (HRLHLHPDFB02, HRLHLHPDFB03, lrpdfb, lhpdfb02, and sxw1742952255288, where it "may impact" this statement); `RM` (HRCDRHCDIR5R, GUID-FFB75D4D); the file handler and its configuration (BKFHFHSHAFS010, fhcnfg, fhfser, fhisam). None names `EXTERNAL` or `GLOBAL`.
    - fhexfh of Object COBOL 4.1.20: the description which a program hands to the file handler with an operation has the "User Status" and "RETRYLOCK directive enabled", so both come from the program with the operation. It does not say whether an `EXTERNAL` file has one such description for all.
    - The web, 2026-12-31, with a browser, in English, Japanese and Chinese (Yahoo! JAPAN): `RETRYLOCK` with `EXTERNAL`, `GLOBAL`, `FILE STATUS`, declarative, 宣言部分 and 编译指令, and `site:docs.rocketsoftware.com RETRYLOCK`: the pages above. Bing gave other subjects; Google and DuckDuckGo asked for a captcha.
- The `RELATIVE KEY` after `READ NEXT` with 9/068 (`UFI037`):
  - HRLHLHPDFB03 (HRLHLHPDFB02 of later versions; lrpdfb of Net Express and Server Express): a `READ` stores "the relative record number of the record made available", and "if no exception condition exists, the record is made available in the record area". The record to which the position stays after a locked one "is made available" by the next `READ`.
  - BKFHFHSHAFS010: a locked record is in the record area all the same.
  - fhexfh of Server Express 2.0 and 4.0 SP2: what a `READ` gives back is the status, the length and the relative byte address. The relative key is only among what it takes. MPE COBOL 5.0, system reference 1-30, has the relative byte address undefined after a failed operation, and does not speak of the key.
  - HRLHLHPDF40I has the item of `DEPENDING ON` unchanged after a `READ` which failed. There is no such sentence for the `RELATIVE KEY`.
  - All pages in `reference/micro-focus`, `rm-cobol`, `microsoft`, `iso` and `acucobol` with a sentence on the relative key and a lock or a failure: nothing more.
  - The web, 2026-12-27, Google, Bing and Yahoo! JAPAN in a browser window, in English, Japanese and Chinese: `"RELATIVE KEY" READ NEXT record locked 9/068`, `相対ファイル READ NEXT ロック 9/068 RELATIVE KEY 値`, `相对文件 READ NEXT 记录锁定 68 RELATIVE KEY 值`, and `site:` of docs.rocketsoftware.com and amc.rocketsoftware.co.jp. They give the `READ` pages above and status lists. The pages of docs.rocketsoftware.com did not show their text, the old addresses of microfocus.com lead to a front page, and DuckDuckGo asks for a captcha.
- Whether two files of one run unit see the locks of each other: HRFLRHEXFH1W, `RUNITLOCKDETECT`, ON by default in Visual COBOL and Server Express 5.0, and OFF up to Server Express 4.0 SP2 and in Net Express 3. For Net Express 4.0 to 5.1 no page is at hand.
- The web, 2026-12-26:
  - WebSearch, in English, Japanese and Chinese: `9/068 READ WITH LOCK LOCK MODE IS MANUAL REWRITE releases`, `RUNITLOCKDETECT same run unit`, `レコードロック 9/068 REWRITE ロック解除`, `文件共享 记录锁 9/068`, `COBCH KEPT LOCK`. Nothing for `UNLOCK file opened twice same run unit`, `WITH LOCK versus WITH KEPT LOCK`, `IGNORE LOCK AUTOMATIC`, `line sequential LOCK MODE strict_file_locking`.
  - Yahoo! JAPAN: one KB article and cyadir of Server Express 5.0. Bing: no useful hits.
  - Google answered with a CAPTCHA (429) and DuckDuckGo with a bot challenge. Neither was gone round.
  - 404 at amc.rocketsoftware.co.jp: the seven how-to pages on file sharing (VC23U2, VC110, ED60) and NX50/rhexfh1w.htm. The copies on microfocus.com deny access.
- Not searched: the Level II manuals (PDF); `reference/microsoft` in depth.

<a id="mf-line-sequential-advancing"></a>

## Micro Focus: WRITE ADVANCING of a line sequential file

Which bytes `WRITE ... ADVANCING` writes to a file which is `LINE SEQUENTIAL`, from Object COBOL 4.1 on.

- **Settled: `BEFORE ADVANCING 1 LINE`, and on UNIX `BEFORE ADVANCING n LINES` with 2 or more.** HRLHLHPDFC0E has format 1 of `WRITE` for line sequential files too, and without the phrase it is as `BEFORE ADVANCING 1 LINE`. On UNIX the end of a line and the line feed are the same character, x"0A", so n lines are n of them.
- **Open: `BEFORE ADVANCING n LINES` with 2 or more on Windows** (`UFI042`): whether the empty lines have x"0D0A" or x"0A".
  - COBOL for UNIX 5.0 (system-reference-2-54) counts these phrases among those which add control characters, and has x"0D0A" as the delimiter on DOS, Windows and OS/2.
  - `fhorgs` of Net Express 3.0 has x"0A" for each line of a printer sequential file, which is another kind of file.
  - It can be seen in the bytes of the file, and by a program which reads it.
- **Settled: every record gets its delimiter, whatever the phrase.** COBOL for UNIX 5.0 (system-reference-2-54, "Line Sequential Organization"): "A record delimiter is written after every record", and "Inclusion of ADVANCING phrases other than BEFORE 1 causes control characters in addition to the delimiter to be output".
- **Open: which control characters `AFTER ADVANCING`, `PAGE` and 0 lines add, how many and where** (`UFI042`).
  - By the page `AFTER ADVANCING 1 LINE` adds at least one, so it is not the same as `BEFORE ADVANCING 1 LINE`; the number is not told.
  - Not told either: whether x"0C" of `BEFORE ADVANCING PAGE` comes before or after the delimiter, and what 0 lines add.
- **COBOL 3.2 does not have the phrase for such a file.** `file.1` (COBOL 3.2, Sun) and `file` (3.2.20, DG/UX): "A line sequential file must not be described as a printer destined file and must not use the BEFORE or AFTER clause in the WRITE statement." It is refused there, and in the versions before, which have no page.

Searched:

- All pages of `reference/micro-focus`, as text, for `ADVANCING` close to `line sequential`, line feed, carriage return and form feed, in English and Japanese. The pages on file formats (file.1 of COBOL 3.2, fhorgs, BKFHFHORGS) tell x"0A", x"0C", x"0B" and x"0D" for printer sequential files only. HRLHLHPDF205: `FORMFEED` inserts x"0C" and `TAB` x"0B" "in the output record as appropriate".
- The run-time switch L2 (Server Express 5.1 WrapPack 2, Visual COBOL Development Hub 7.0, Visual COBOL 7.0 for Visual Studio 2019, docs.rocketsoftware.com): it is for "correctly reading files written using a WRITE ... AFTER ADVANCING statement", with x"0A" as the end on UNIX and x"0D0A" on Windows. What is written is not told.
- Programs as examples: the pages of `reference/micro-focus`, the class library of Personal COBOL 1.1 and the samples of Pro*COBOL have none with `WRITE ... AFTER` or `BEFORE`. The public samples of the vendor on GitHub (BankDemo, Airport, COBOL, Dialog System, Rocket Unit Testing Framework, Visual COBOL, Book) have one, `mfjdem12.cbl`, whose file is not line sequential.
- X-COBOL (Zenodo 7968845, 930 programs): six programs of others write a line sequential file so. That shows the form is in use, not its bytes.
- docs.rocketsoftware.com and Yahoo! JAPAN, in English and Japanese: nothing on the bytes. Bing and DuckDuckGo gave no readable result.

<a id="mf-sort-use-procedures"></a>

## Micro Focus: USE procedures of SORT and MERGE

Whether `SORT` and `MERGE` execute the `USE` procedures for the files of `USING` and `GIVING`, and what follows them.

- **Settled: they are executed.** HRLHLHPDFC04 (`SORT`) and HRLHLHPDFA01 (`MERGE`), in the editions from COBOL for UNIX 5.0 on, and X3.23-1985 (XI-11, XI-19): the implicit statements are done so that "any associated USE AFTER EXCEPTION procedures are executed".
- **Settled: a `WRITE` beyond the boundaries of a file of `GIVING`.** After the procedure nothing more is written to it, and it is closed as by `CLOSE` (the same pages).
- **Settled: a `SORT` goes on after the procedure**, also if that sets `SORT-RETURN` to 16, up to the next record: "You can set the SORT-RETURN special register to 16 in an error declarative or input/output procedure to terminate a sort operation before all records are processed. The operation is terminated on the next RETURN or RELEASE statement" (HRLHLHPDFC04). An error declarative of a file of `USING` or `GIVING` has no such statement of its own, so those which the `SORT` does itself count: the records of `USING` are "released to the sort operation", those of `GIVING` "returned and written to the file". With a file whose `OPEN` or `CLOSE` failed nothing is left to do.
- **Open** (`UFI043`): what becomes of a file whose `READ` or `WRITE` failed, and how a `MERGE` goes on, whose page has `SORT-RETURN` for the output procedure only (HRLHLHPDFA01).
  - The draft of ISO/IEC 1989 of 2001 says of the standard of 1985 that it "did not define the behavior in many error cases".
  - The drafts of 2001 to 2010 have two rules for `GIVING`: `MERGE` leaves the file out, `SORT` ends. They are no evidence for Micro Focus.

<a id="mf-sort-return-at-the-end"></a>

## Micro Focus: 16 in SORT-RETURN when no RELEASE or RETURN is left

What `SORT` and `MERGE` do when the program sets 16 in a `USE` procedure for the last file of `GIVING`, or in an `OUTPUT PROCEDURE` after its last `RETURN`.

- **Settled: where 16 ends the operation.** "On the next RETURN or RELEASE statement" (HRLHLHPDFC04; `RETURN` only for `MERGE`, HRLHLHPDFA01), "after the next RELEASE or RETURN" (HRLHLHCLANU020).
- **Open: what follows if there is none** (`UFI060`). `SORT-RETURN` "contains a return code of 0 (successful) or 16 (unsuccessful) at the completion of a sort operation"; whether a 16 of the program stays there is not told.

Searched:

- All pages of `reference/micro-focus` which name `SORT-RETURN`, in English and Japanese, from COBOL for UNIX 5.0 to Visual COBOL 12.0: the pages of `SORT`, `MERGE` and the special registers have the same sentences in each, the others only list the word. The chapters on the sort handler (`fhsort`, BKFHFHSORT) do not name it.
- Programs as examples: none in `reference/micro-focus`, the class library of Personal COBOL 1.1 or the samples of Pro*COBOL uses `SORT-RETURN`.
- Web, in English, Japanese and Chinese, for `SORT-RETURN` with 16, `GIVING` and Micro Focus, also only on docs.rocketsoftware.com, community.rocketsoftware.com, amc.rocketsoftware.co.jp and GitHub: Yahoo! JAPAN gave the same pages and those of IBM and GnuCOBOL. DuckDuckGo asked for a check and Bing gave no readable list. No browser was there.

<a id="mf-use-second-open"></a>

## Micro Focus: USE for the OPEN of a file which is open

Which `USE` procedure for a mode an `OPEN` needs whose file is open already in another mode.

- **Settled: one for either mode is for the file.** X3.23-1985, VII-51, general rule 5: it is for the files open in the mode "or in the process of being opened in" it. The one for the new mode is executed if it is the only one.
- **Open: which one runs if a program has both** (`UFI044`). HRLHLHPDFC0C (`USE`) and HRLHLHPDFA07 (`OPEN`) do not tell the files. IBM Enterprise COBOL for z/OS 3.2 (Language Reference, page 497) and the drafts of ISO/IEC 1989 of 2001, 2009 and 2010 have the same rule and no order.

Searched for both questions:

- All pages of `reference/micro-focus` and `reference/ibm` as text, and the folders of Acucobol, Fujitsu, Hitachi and Oracle: only the pages of the statements, and one example of `USE` in the ACUCOBOL manual without `SORT` and without a second `OPEN`.
- Programs as examples: the public samples of the vendor on GitHub (Airport, BankDemo, Book, COBOL, Dialog System, Visual COBOL, Rocket Unit Testing Framework) and X-COBOL (Zenodo 7968845): none has a `USE` procedure with `SORT USING` or `GIVING`, or with a second `OPEN`.
- The web in English, Japanese and Chinese: Yahoo! JAPAN gave the text of IBM and older manuals, community.rocketsoftware.com nothing. Bing and DuckDuckGo gave no usable result, and Google asked for a captcha.

<a id="mf-read-previous"></a>

## Micro Focus: READ PREVIOUS (2026-12-27)

The page of `READ` settles where `READ PREVIOUS` starts, what it reads and what may follow it. One thing is open:

- **Which record `READ NEXT` reads after `READ PREVIOUS` found no record before the first one** (`UFI038`). The next `READ` in sequence "must be a READ NEXT statement, if AT END occurred because no previous logical record existed". No sentence names the record, and the other rules do not agree: after a `READ` which was not successful "no next record has been established", and after a `READ` the position goes to the next record, which after a `READ` of record 1 would be record 2.

One thing is read from the words of the page:

- **Status 02 is about the next record, also for `READ PREVIOUS`.** HRLHLPDF613U904: "For a READ statement, the key value for the current key of reference is equal to the value of the same key in the next record within the current key of reference." The page makes no exception. The draft of COBOL 2002 (FCD 1989:2001, READ, rule 24) has the preceding record for `PREVIOUS`; the manual of the product is followed.

Pages read: HRLHLHPDFB03 of Enterprise Developer 2.1 to 4.0 in Japanese, which is HRLHLHPDFB02 in 2.1 in English and in 6.0 to 11.0; lrpdfb of Object COBOL 4.1, Net Express 3.0, Server Express 1.0, 2.0 and 4.0 SP2; the Language Reference of Micro Focus COBOL for MPE/iX 5.0. They have the same rules. Also HRLHLHPDF612 (file position indicator), HRLHLHPDFC05 (`START`), HRLHLPDF613U908 (status 46), and fhexfh of Object COBOL 4.1, whose operations for `READ PREVIOUS` are for relative and indexed files. The Level II manuals of 1984 and 1985 have no `PREVIOUS`.

The web, 2026-12-27, in a browser window, in English, Japanese and Chinese: `"READ PREVIOUS" "READ NEXT" COBOL "AT END" beginning of file first record "Micro Focus"`, `COBOL READ PREVIOUS 先頭 AT END条件 その後 READ NEXT 最初のレコード 索引ファイル`, `COBOL READ PREVIOUS 文件开头 AT END 之后 READ NEXT 第一条记录 索引文件`, and `site:` of docs.rocketsoftware.com, community.rocketsoftware.com and amc.rocketsoftware.co.jp.

- Google, Yahoo! JAPAN and DuckDuckGo give the `READ` pages above and pages of other vendors. Yahoo! JAPAN has nothing on it from the knowledge base. Google showed no page of the three sites.
- Bing answered the `site:` queries with a puzzle, which was not gone round.
- Appendix B of Revolve (microfocus.com, `Revolve/tps62/mascod.htm`) compares the statuses of Micro Focus COBOL with others, `READ PREVIOUS` at the start of a file not among them.

<a id="micro-focus-call-convention-1024-t0595-2026-12-26"></a>

## Micro Focus: call convention 1024 (T0595, 2026-12-26)

What the bit does is settled: the item of `RETURNING` is the first parameter of the program which is called. No page tells what happens when only one of the two programs has `RETURNING` (`UCA018`), with `RETURNING ADDRESS OF` (`UCA020`) or with the routines of the run-time system (`UCA021`).

- The bits:
  - HHMXCHMIXL19 in Enterprise Developer 2.1, 2.2, 2.2 Update 2, 2.3, 2.3 Update 1 and 3.0 and Visual COBOL 2.3 Update 2, 4.0 and 11.0, in Japanese, and rmz1742952253454 of Visual COBOL 12.0: bit 10 is the item of `RETURNING` as the first parameter; bits 4, 5, 7 and 11 to 15 are reserved, always 0. The books of 2.1, 2.2, 2.2 Update 2 and 2.3 have it "RM(GIVING) を使用するとき" (when RM(GIVING) is used), from 2.3 Update 1 on without a condition; it is read without one for all.
  - `prenvi` of Object COBOL 4.1 and Server Express 2.0: bits 1 and 4 to 15 are reserved and "Should be set to 0". The page is not on the mirror for Server Express 4.0 and 5.0 and Net Express 5.0 (404): that 1024 is reserved in Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1 too is inferred.
- Where a convention comes from:
  - HRCDRHCDIR2M (`DEFAULTCALLS`), native COBOL only; a value of its own for `DIALECT"RM"`;
  - HRLHLHPDF205 (`CALL-CONVENTION`), HRLHLHPDF804 (`CALL`) and HRLHLHDPF602 (header). With different conventions the COBOL system "may become corrupt" (`UCA019`). `GIVING` for a program which returns no value is an error (HRLHLHPDF804); only a call prototype has to have `RETURNING` where the `CALL` has it (HRLHLHDPF602).
- Items of any type, programs without `DIALECT"RM"`: sjz1742952238557 (GUID-DE0AF376 in Japanese):
  - after `GIVING` of a `CALL`, only with 1024: "CALL statements must have a numeric RETURNING/GIVING argument. The RM/COBOL feature of any type for RETURNING/GIVING arguments is not supported except when the 1024 call-convention is specified";
  - in a header: "Procedure Division headers that specify a nonnumeric returning or giving data item are not permitted unless there is a prototype that specifies the RM call-convention (1024)". In Japanese it is 文字データ項目, items of characters, so pointers and object references are not meant. The page does not name the kind of prototype, so one with `EXTERNAL` and one with `PROTOTYPE` both count, by the name of the program in the same source; without one the header is refused.
- A nonnumeric item of `RETURNING` in a header with the standard convention stays accepted. The sentence above is on moving from RM/COBOL, and the other pages do not agree with it:
  - HRLHLHDPF602 (`lrpdf6.htm`, `lhpdf602.htm` before), Net Express 3.1 to 5.1, Server Express 2.0 to 5.1, Mainframe Express 2.5 and 3.0, Studio Enterprise Edition 6.0, Enterprise Developer and Visual COBOL 2.1 to 11.0 (English and Japanese): the item of `RETURNING` is a level 01 or 77 of the Linkage Section without `REDEFINES`, and not one of `USING`. A class and a size (8 bytes; 4 with 32 bits in later books) are given only for the items of `BY VALUE`. More than the system area holds may corrupt the system;
  - HRLHLHPDF620S007 (`lhpdf620.htm` of Net Express 5.0): if one of the returning items is a group, the other is a group or an alphanumeric item of the same size. HRLHLHPDF620 has these rules checked for `INVOKE`, functions and a `CALL` with a program prototype; no call convention is named;
  - GUID-96D1FF11 of Enterprise Developer and Visual COBOL 9.0 (Japanese), a native program for `JAVA-CALLABLE`: `PROCEDURE DIVISION USING LTABLE1 BY VALUE LINT1 RETURNING LTABLE2`, which Java gets as `int[]`. The description of LTABLE2 is left out, so that it is a table is read from the name and the Java type;
  - HRLHLHPDF804 (`CALL`): the item of `GIVING` has the size, type and usage of what is given back; HRLHLHPDF907: that of `GOBACK GIVING` has at most 8 bytes. Neither asks for a number;
  - the pages on call conventions (HHMXCHMIXL19, `prenvi`) say nothing of the class; the library routines of `prcblr` give back numbers only.
- A nonnumeric item after `GIVING` or `RETURNING` of a `CALL` with the standard convention is executed (T0661). The sentence above on the `CALL` is not followed: it is on moving from RM/COBOL, and the Language Reference, which specifies the language, has no such rule in any version read (Object COBOL 4.1 to Visual COBOL 12.0):
  - HRLHLHPDF804: the item has the number of character positions which the value needs in the system area, and "the type and usage that is implied for the returned value by the manner in which the value was returned from the called program". HRLHLHPDF907 has the same for the item of `GOBACK GIVING`.
  - HRLHLHPDF620S007 and HRLHLHPDF620S008: groups go with alphanumeric items of the same size, elementary items with those of the same description, object references with object references.
  - The size: "exceeding the maximum allowed size of the system area for a particular run time environment may result in the system becoming catastrophically corrupt" (HRLHLHDPF602). The area typically has the size of a pointer (HRLHLHPDF804). A larger nonnumeric item is `UCA022`.
  - How the value travels: through the system area, and `RETURN-CODE` changes only without `GIVING` (HRLHLHPDF804).
  - Whose storage the item of the header is: that of the item after `RETURNING` of the `CALL` or `INVOKE`, for numbers and other items alike. A program which does not set it finds the value which the item had, and leaves it as it is.
    - HRLHLHDPF602: "Note that, in COBOL, the storage for the returning item is allocated in the activating source unit. The activated element contains only a formal description in its linkage section." It is a general rule for programs, functions and methods, without a condition. Books with it: Server Express 4.0 SP2, 5.0 and 5.1; Net Express 5.0 and 5.1; Studio Enterprise Edition 6.0; Enterprise Developer and Visual COBOL 2.1 to 11.0.
    - Books without it: Object COBOL 4.1; Net Express 3.0 to 4.0; Mainframe Express 2.5 and 3.0; Server Express 1.0 to 4.0 SP1. From Net Express 3.0 on they say the same for the Linkage Section (HRLHLHPDF307, `lrpdf3.htm` before): "No storage is allocated for data items defined in the Linkage Section", and references to them are resolved "by equating the reference in the activated runtime element to the location used in the activating runtime element", for formal parameters and returning items. No page speaks against it, so all versions have one behaviour.
    - The size of an item with `OCCURS DEPENDING ON`: "For an operand that is described as a variable-occurrence data item, the maximum length is used" (HRLHLHPDF620S007).
  - A C function: its return code comes in the item of `RETURNING` (`printf` of Server Express 2.0), in EAX, or EDX and EAX for a structure of 8 bytes, or in floating point on the stack of the coprocessor (Object COBOL 4.1). Only a program which the description of the input tells about is executed in its place, and gives the item the described value.
  - The web search is the one below, whose queries have `RETURNING` and `GIVING` too.
- The run-time system: iik1742952253329 of 12.0 has the XML Extensions with the standard convention and the library routines compatible with RM/COBOL with 1024. sjz1742952238557: `CALL "SYSTEM"` is compatible with RM/COBOL only with 1024. No page tells of the other routines.
- RM/COBOL: Language Reference 12, pp. 190-191 and 283: the item of the `CALL` keeps its value if the header has no `GIVING`, and the item of the header is omitted if the `CALL` has none.
- The web, 2026-12-26, in English, Japanese and Chinese, for the convention 1024 with `RETURNING`, `GIVING`, RM/COBOL and `DEFAULTCALLS`:
  - Yahoo! JAPAN: "Compiling RM/COBOL Programs Without DIALECT"RM"" at docs.rocketsoftware.com and two tables of contents at amc.rocketsoftware.co.jp; for library routines only the page iik1742952253329; in Japanese only pages of error messages; in Chinese nothing.
  - Bing: no hits, or none about COBOL.
  - Google answered with a CAPTCHA (429), and DuckDuckGo with an image challenge. Neither was gone round.

<a id="status-of-the-run-from-an-item-which-is-not-comp-5"></a>

## Status of the run from an item which is not COMP-5

No page tells what the operating system gets of an item after `GIVING` of `STOP RUN`, or of `GOBACK` in the program which runs first, which is not `COMP-5` (`UCA041`).

- HRLHLHPDFC06 (`lhpdfc06.htm`, `lrpdfc.htm`), in the books from Object COBOL 4.1 and Server Express 2.0.11 to Visual COBOL and Enterprise Developer 12.0:
  - The item "must describe the same number of character positions as is required to hold the return value in the system area and must be of the type and usage that is expected by the operating system. Typically identifier-1 needs to be declared explicitly or implicitly as PIC S9 (9) USAGE COMP-5."
  - "The run unit operates as if a MOVE statement had been executed with identifier-1 as the sending item and the system area as the receiving item." It does not say whether this holds for an item of another usage, nor how the area is described.
  - Visual COBOL 3.0 to 12.0 and most books of Enterprise Developer from 3.0 for Visual Studio 2017 on add that the declaration depends on `RTNCODE-SIZE`.
- HRLHLHPDF908: `GOBACK` without a caller is `STOP RUN` with the same clauses. HRCDRHCDIR5S and HRCDRHCDIR92: the sizes of `RETURN-CODE`, nothing on the item.
- The other pages in `reference/micro-focus/` with `STOP RUN` or `GOBACK` and `GIVING` or `RETURNING`: the examples for unit tests (GUID-5C286FF5, GUID-03EA7C79, GUID-82574520, GUID-0BEAA445) give integers, constants and items without telling their usage; zT1DeO05piHeLOQeb9MuKA and the compatibility guide of COBOL for UNIX 5.0 tell nothing of the usage.
- The web, in English, Japanese and Chinese, six queries on `STOP RUN GIVING`, `GOBACK GIVING`, `RTNCODE-SIZE` and `COMP-5`, fetched without a browser:
  - Yahoo! JAPAN: HRLHLHPDFC06 of amc.rocketsoftware.co.jp, and pages on OpenCOBOL and GnuCOBOL, which are no evidence for Micro Focus.
  - Bing and DuckDuckGo: no usable hit in what they answered. Google was not asked.

<a id="returning-of-a-call-of-a-run-time-routine"></a>

## RETURNING of a CALL of a run-time routine

No family of routines gives a value back for the item after `RETURNING` or `GIVING`, so the item is refused (`UCA040`). No page tells what it would hold.

- The `CALL`:
  - HRLHLHPDF804: "It is an error to specify the GIVING phrase for a called program that does not return a value."
  - Enterprise COBOL 6.4 Language Reference, `CALL`, `RETURNING` phrase: the called program has to have `RETURNING` too, and such a `CALL` does not set `RETURN-CODE`.
- Each family:
  - The routines for unit tests (GUID-4F11D926, GUID-E42A30E9, GUID-7412461D, GUID-655B7E7E): the syntax is a `CALL` with `USING`, and there are no output parameters (なし).
  - DL/I, IMS 10 Application Programming Guide, SC18-9698-01: the format for COBOL (pp. 45-48) has no returned value, while that for C has `rc` (pp. 43-44). With `AIBTDLI` the return code is `AIBRETRN` of the AIB.
  - SQLLIB: `RETURN-CODE` is "unpredictable after any SQL statement or SQLLIB function" (Pro*COBOL Programmer's Guide 10.2, A-2; 8.0.5 and 8.1.5, B-3; 12.2, 19c and 26ai, A.1.6).
  - OpenTP1, 3000-3-D55-A0, p. 39: `RETURN-CODE` is not set and its value is 不定 (undefined); the status code is in the first argument.
  - The MQI, IBM MQ 9.4 Developing Applications Reference, p. 201: "No parameter is returned as the value of the function". Pages 600 and 602 have the same for calls.
  - `X"AF"`, HRCLRHCALL6W: `USING` only.
- Local manuals for `CBLTDLI` and `AIBTDLI` without a word on a returned value: GUID-32A6B455 and GUID-A69C3D03 of Enterprise Developer 11.0, GUID-F0C24B4E of Visual COBOL 2.3 Update 2, the FAQ ED02012 and the CICS TS 5.3 guide.
- The web, for a value returned by `CBLTDLI`, in English, Japanese and Chinese (the other families are settled by their own manuals):
  - publibfp.dhe.ibm.com: the books of IMS 10, from which the one above was taken.
  - Yahoo! JAPAN: 13 hits for the Japanese query: return codes of the UIB, a PDF on IMS application programming, abend codes. The hits at ibm.com/docs answer 403. No hit for the English query.
  - Bing: no hits, or none about DL/I.
  - No answer: Google (CAPTCHA, 429), DuckDuckGo (challenge), the Wayback Machine (offline).

<a id="subscript-of-returning"></a>

## When a subscript of the item after RETURNING of a CALL is evaluated

`CALL "S" USING I GIVING T(I)`, where S changes I: before S runs for Micro Focus, when S has come back for IBM and GnuCOBOL.

- ANSI X3.23-1985, 4.3.8, Uniqueness of Reference, page IV-18: "Unless otherwise specified by the rules for a statement, any subscripting and reference modification are evaluated only once as the first operation of the execution of that statement."
- ISO drafts, "Item identification" (FCD 2001, 14.7.3; CD 2009 and FCD 2010, 14.6.4): "the identifiers within a statement are evaluated in left to right order as the first operation of the execution of that statement", unless otherwise specified.
- IBM specifies otherwise for this item:
  - The general rule is "as the first step in executing that statement", "unless otherwise specified by the rules for a statement": COBOL for OS/390 & VM 2.2 Language Reference, p. 39; Enterprise COBOL 4.2, p. 67, and 6.4, p. 67; COBOL for Linux on x86 1.2, p. 57.
  - `CALL`, RETURNING phrase: the return value is assigned "using the rules for the SET statement" for an index, pointer or object reference, else "the rules for the MOVE statement are used" (Enterprise COBOL 6.4, p. 323; 4.2, p. 332; COBOL for Linux 1.2, p. 290; also OS/390 & VM 2.2 and 6.5).
  - `MOVE`: "Any length evaluation, subscripting, or reference-modification associated with a receiving field (identifier-2) is evaluated immediately before the data is moved into that receiving field" (Enterprise COBOL 6.4, p. 401, with the example `MOVE A(B) TO B, C(B)`; VSE/ESA 1.1, p. 273; also OS/390 & VM 2.2, 4.2, 6.5 and Linux 1.2). `SET`: "immediately before that receiving field is acted upon" (6.4, p. 442).
  - So a number of occurrences which the program changes counts as it is after the `CALL` too. This agrees with the Programming Guide, "Effects of change in ODO object value" (6.4, pp. 78-83): a changed value has an effect on every later reference.
  - The Programming Guides on `CALL ... RETURNING` (6.4, pp. 571-572; 6.5; 6.2; 4.2, p. 475; OS/390 & VM 2.2; Linux 1.2, p. 479) have only `RETURNING dataname2`, "stored into dataname2": no example has a subscript there.
- Micro Focus does not repeat the general rule and has no other for `CALL`: "identifier-8 contains the return value" (HRLHLHPDF804). Its page of `MOVE` has the sentence of IBM: "Any subscripting or indexing associated with identifier-2, is evaluated immediately before the data is moved to the respective data item" (HRLHLHPDFA02). It does not decide here, as HRLHLHPDF804 applies the rules of `MOVE` only to `RETURN-CODE` without `GIVING`, and those of `SET` only to `GIVING ADDRESS OF`. It has rules of its own for `READ INTO` (HRLHLHPDFB02), `RETURN INTO` (HRLHLHPDFB05), `INSPECT` (HRLHLHPDF90C), `PERFORM` (HRLHLHPDFB01), `SET` (HRLHLHPDFC03) and `UNSTRING` (HRLHLHPDFC0B). Searched: all pages in `reference/micro-focus/`, English and Japanese, for subscripts and identifiers which are evaluated.
- GnuCOBOL, cobc 3.2.0, measured with T = 1 2 3, I = 2, S sets I to 3 and RETURN-CODE to 7, `RETURNING T(I)`: 1 2 7.
- RM/COBOL passes the item as an argument, so it is found before the program runs.
- The page of ANSI names subscripting and reference modification only. For the address of an item of the `LINKAGE SECTION` which the program changes, none has a rule for Micro Focus where the value comes from the system area. With `RETURNING` in the header of the program the storage of the item is that of the `CALL`: it "is allocated in the activating source unit" (HRLHLHDPF602).

<a id="subscripts-of-set"></a>

## When SET takes its sender and finds its receivers

Each format has its own rule, or none. Read: every sentence with "evaluated", "only once" or "immediately before" beside a subscript in the English manuals of Micro Focus in `reference/micro-focus` from COBOL for UNIX 5.0 (HP) to Enterprise Developer 12.0, in Enterprise COBOL 6.4 and in the RM/COBOL 12 Language Reference, and the general rules of SET in ISO/IEC FCD 1989:2001 and 2010.

- Index formats: the sender "as it was at the beginning of the execution of the statement", a receiver "immediately before" it is changed: HRLHLHPDFC03 (Enterprise Developer 2.1); Enterprise COBOL 6.4, PDF p. 470; ANSI X3.23-1985, VI-128, rules 3d and 4, for ISO 1985; FCD 2001, PDF p. 549. RM/COBOL 12, PDF p. 423, has the beginning for UP and DOWN BY and the turn for the receivers of TO; for the sender of TO it has only its general rule, that subscripts are evaluated once, first (PDF pp. 195 and 216).
- Pointers:
  - Micro Focus has no sentence on it in any of them.
  - FCD 2001, PDF pp. 550 and 551, formats 7 to 9, and FCD 2010, PDF p. 588: "Item identification of the data item referenced by identifier-5 is done immediately before the value of that data item is changed", for data-pointers, program-pointers and UP or DOWN BY. Item identification has the subscripts and the reference modification as steps (FCD 2001, 14.7.3, PDF pp. 416 and 417).
  - Enterprise COBOL 6.4: the formats 5 and 6 (PDF pp. 471 to 474) have no rule, so that of p. 95 holds: "Unless otherwise specified by the rules for a statement, any subscripts and reference modification are evaluated only once as the first step in executing that statement". It does not name the address of a record of the `LINKAGE SECTION`, and no other page of IBM read here tells when that counts for a receiver behind `ADDRESS OF` the record. The drafts of ISO are no evidence for IBM.
- Object references: no sentence in HRLHLHPDFC03 (format 9), Enterprise COBOL 6.4 (format 7, PDF p. 474) or FCD 2001 (format 5, PDF p. 550). The general rule holds: IBM as above; ANSI X3.23-1985, IV-18; FCD 2001, PDF p. 417.
- What is sent: HRLHLHPDFC03 names as the sending area NULL and the pointers. "ENTRY identifier-8" is the "sending value", identifier-3 after UP BY the "increment value". Enterprise COBOL 6.4 labels the pointers as sending fields and not identifier-8 after ENTRY (PDF p. 473), and labels identifier-3 of UP BY so for indexes (PDF p. 470). ADDRESS OF PROGRAM "creates a unique data item" (HRLHLHCLANU045F012). No page tells whether the storage of the item after ENTRY or after UP BY of a pointer counts for the rule on overlapping operands.
- Hitachi COBOL2002: 3021-3-602-50, p. 117, refers SET to its book on the standard, which describes the standards of 1985 and 2002 (3021-3-605-60, p. 455; the reference for SET is on p. 413). Both have the beginning for the sender (ANSI X3.23-1985, VI-128; FCD 2001, PDF p. 549, rules 2 and 3).
- GnuCOBOL, cobc 3.2.0, measured: sender and receivers are found again each time ([cobc-3.2.txt](../../design/probes/shared-storage/cobc-3.2.txt)).
- Examples: that of Enterprise COBOL 6.4 on PDF p. 474 has one receiver; HRLHLHPDFC03 has none with several receivers and a subscript.

<a id="subscripts-by-the-general-rule"></a>

## When the subscripts of MOVE, ADD and SUBTRACT CORRESPONDING and of SEARCH VARYING are evaluated

`MOVE CORRESPONDING A TO H(I)` or `ADD CORRESPONDING A TO H(I)`, where the first pair changes I, and `SEARCH T VARYING N(N(1))`: once, by the general rule of ANSI X3.23-1985, IV-18.

- The general rule, and that Micro Focus does not repeat it: [the item after RETURNING](#subscript-of-returning).
- For CORRESPONDING it is said outright: "the evaluation of subscripts for the implied statements is done only once, at the start of the execution of the actual ADD, MOVE, or SUBTRACT statement. The previous COBOL standard implied this, but was not specific."
  - Enterprise COBOL 6.4 Language Reference, p. 787; 5.2, p. 619.
  - FCD 2001, D.1 (16), p. 824, says the same of the standard of 1985; its rule is on pp. 408 and 486.
- "The results are the same as if" each pair had a statement of its own (Enterprise COBOL 6.4 Language Reference, p. 401; ANSI X3.23-1985, VI-103) is so no time of its own for the subscripts.
- MOVE CORRESPONDING, Micro Focus: HRLHLHPDFA02 has the subscript of what is sent evaluated "only once" for all formats, and nothing of its own for CORRESPONDING; HRLHLHPDF60U (ED 2.1 en) neither.
- MOVE CORRESPONDING to several groups: RM/COBOL 12 Language Reference, p. 354, has one MOVE CORRESPONDING for each of them.
- ADD and SUBTRACT CORRESPONDING have no exception from it:
  - Micro Focus: HRLHLHPDF802, HRLHLHPDFC08 and HRLHLHPDF60U (ED 2.1 en). "Separately for each corresponding pair of data items" is said only of the composite of operands.
  - Enterprise COBOL 6.4 Language Reference, p. 295, and the pages of ADD and SUBTRACT.
- SEARCH VARYING has none: HRLHLHPDFC01 (ED 2.1 en); Enterprise COBOL 6.4 Language Reference, p. 437; ANSI X3.23-1985, VI-124 and VI-125. They say when the item is incremented, and nothing of its subscript.
- GnuCOBOL, cobc 3.2.0, measured: MOVE, ADD and SUBTRACT CORRESPONDING and SEARCH VARYING find the subscript again each time.

<a id="subscripts-of-initialize"></a>

## When the subscripts of INITIALIZE are evaluated

`INITIALIZE K C(K)`, `INITIALIZE GE(I) REPLACING NUMERIC BY N(I)` with I in GE(I): once, before the first item is set, by the [general rule](#subscripts-by-the-general-rule) of ANSI X3.23-1985, IV-18.

- The rule counts "unless otherwise specified by the rules for a statement". No page of INITIALIZE specifies it: ANSI X3.23-1985, VI-92 and VI-93; Enterprise COBOL 6.4 Language Reference, pp. 350 to 352; HRLHLHPDF90B; RM/COBOL 12 Language Reference, PDF p. 350.
- "As if a series of MOVE statements" is no time of its own for the subscripts: the same words are read so for CORRESPONDING (Enterprise COBOL 6.4 Language Reference, p. 787; FCD 2001, D.1 (16)). For INITIALIZE this is a conclusion.
- What is set is "contained within the group" which identifier-1 references (HRLHLHPDF90B): one occurrence.
- Several items: the pages give the order in which they are set, from left to right (ANSI X3.23-1985, VI-93, rule 6; HRLHLHPDF90B), and nothing of when they are found.
- Micro Focus, the subscript of the item after BY: HRLHLHPDF90B says nothing, so ANSI counts, as for [the item after RETURNING](#subscript-of-returning).
- The draft of 2010 (14.9.19, rule 3) has "a separate INITIALIZE statement" for each identifier-1. ISO 2002 and later do not run.
- Searched without a further rule or an example with a subscript: the pages of IBM, Micro Focus, RM/COBOL and ISO in `reference/`, the samples of Pro*COBOL and Personal COBOL 1.1, the web in English, Japanese and Chinese.
- GnuCOBOL, cobc 3.2.0, measured: found again for each item. Only DISPLAY numbers next to each other which are set to zero without REPLACING are one.

<a id="part-after-returning"></a>

## A part of an item after RETURNING or GIVING of a CALL or INVOKE

`CALL "S" RETURNING T(2:3)`: allowed for Micro Focus and RM/COBOL, not for IBM and GnuCOBOL.

- Micro Focus: reference modification is "allowed anywhere an identifier referencing a data item of the class alphanumeric or national is permitted", unless otherwise specified (HRLHLHCLANU045F005). The rules of `CALL` for identifier-8 exclude a function-identifier and `ANY LENGTH` only, and want the size, type and usage of the value given back (HRLHLHPDF804).
  - Searched: every page in `reference/micro-focus/`, English and Japanese, for `CALL` with a part after `RETURNING` or `GIVING`, and for a rule on it. There is no example and no prohibition.
  - Examples for `INVOKE`, in the class library of Personal COBOL 1.1: `base.cbl` line 299, `associtn.cbl` 405 and 412, `behavior.cbl` 657 (`returning lsClassDescription(11:)`), `chararry.cbl` 573 and 1075, `collectn.cbl` 1280 and 1284.
  - `INVOKE`: identifier-9 is a data item of any section, "no more than 8 bytes in size", and a receiving operand; no rule names reference modification (HRLHLHPDF90D, Enterprise Developer 2.1, English). The size is not checked, as methods of the class library give more: "Check that the buffer lnkString is long enough" (clchar0p).
- IBM, `INVOKE`: identifier-4 "Must not be reference-modified", Enterprise COBOL 6.4 Language Reference, p. 364; the same in 4.2, 6.5 and COBOL for OS/390 & VM 2.2 (identifier-6).
- IBM, `CALL`: "identifier-5 must not be reference-modified", Enterprise COBOL 6.4 Language Reference, p. 323; the same in 4.2, p. 333, 6.5, COBOL for OS/390 & VM 2.2 and COBOL for Linux on x86 1.2, p. 291.
- RM/COBOL 12 Language Reference, p. 283: the item is "functionally the same as any of the USING arguments", which can be elementary items (p. 282).
- GnuCOBOL, cobc 3.2.0, measured with `-std=default`, `mf`, `ibm` and `rm`: "invalid RETURNING field".
- ISO drafts (FCD 2001, CD 2009, FCD 2010): the rules for reference modification name no exception for `RETURNING` of `CALL`.

<a id="mf-prototypes"></a>
## Micro Focus: call prototypes and program prototypes

Micro Focus has two kinds. A call prototype (`PROGRAM-ID. X IS EXTERNAL.`) checks and completes each `CALL` with a literal of its name or of its `ENTRY` names. A program prototype (`IS PROTOTYPE`, from level 12) checks each `CALL` with a literal of its name, and is used by `CALL ... AS` with the `REPOSITORY` paragraph.

- Syntax and place: HRLHLHPDFX02, HRLHLHPDF101 (diagrams `lhpdf111`, `lhpdf112`, `lhpdf119`, `lhpdfx20` of Server Express 4.0 SP1), HRLHLHCPRO01U905. The books of Net Express 3.0 and 3.1 and of Server Express 1.0, 2.0 and 2.2 SP1 have no `IS PROTOTYPE`.
- A prototype is never executed: HRLHLHPDF601.
- Rules of a `CALL`: HRLHLHDPF602 (format 2), HRLHLHPDF804, HRLHLHPDF902; examples HRLHLHEXAM02 and HHCLCHCALL12 to HHCLCHCALL15 and HHCLCHCALL17; the same in 2.1 (English), 2.3 Update 2, 11.0 and 12.0.
- A `CALL` with a literal beside a program prototype: article 27962 of community.rocketsoftware.com, "Help using program prototypes" (2026-03-27; Visual COBOL, version not told; sources with `ISO2002` and messages shown). With `p1 as 'p1' is prototype`, `call "p1" using x10 returning results` "works fine"; `call "p1" using x10 results returning results` gives "Number of input parameters is greater than in prototype" and "Parameter results is not consistent with that defined in prototype: category/usage mismatch". No page makes `ISO2002` a condition of a prototype. The article has no `CALL` which leaves something to the prototype.
- `PROTOTYPE`: HRCDRHCDIR7K. `REQUIRED`, `OPTIONAL` and the severity are only on the pages from 6.0 on. `STRICT` does not copy the attributes of the parameters from the prototype; whether the copy of `DELIMITED` is one of them is not told, so it is refused.
- `CALL ... AS`: HRLHLHPDF804 (format 2), HRLHLHPDF206 (program-specifier), HRLHLHPDF620S001 to HRLHLHPDF620S008 (conformance), HRLHLHDPF602 (what a parameter gets). `BY VALUE` HRLHLHPDF620S005 has the rules of `COMPUTE` and `SET`, HRLHLHDPF602 a copy without conversion: an item of another description is refused. For `NESTED` HRLHLHDPF602 does not name the conversion, lhpdf602 of Server Express 4.0 SP2 does. The class of an object reference is a condition after `RETURNING` (HRLHLHDPF602, HRLHLHPDFC03) and for the arguments of `CALL ... AS` (HRLHLHPDF620S004), not for the arguments of a call prototype.
- A mismatch is an error of level E (`*1059-E` in HHCLCHCALL12), after which code is still made (`emsynt` 2.1 of Server Express 4.0 SP2, HRERRHSERR02). No page says what that code does: `UCA030`.
- The messages: COBCH1056 to COBCH1061 and COBCH1964 of the 12.0 book name each kind of mismatch; COBCH1064, "Illegal use of literal", has no text beyond its title.
- Example 9 of HRLHLHEXAM02 has x"00" at the end of a `PIC X(20)` item for `DELIMITED` without `BY SIZE`; the general rule of HRLHLHDPF602 has it after the last character which is not a space. The general rule is followed.
- The example of HHCLCHCALL14 has `caller-value pic x(4)` without `COMP`, while its text tells of `PIC X(n) COMP` items; it is read as the text says.

No page settles these:

- `UCA031`: a program which is not described as the prototype of its name in the same source. ISO/IEC FCD 1989:2001, 10.5.2, demands the same signature; Micro Focus says so only for functions.
- `UCA032`, `UCA033`: two prototypes of one name which describe it differently; a prototype after a program. No page and no title of a message forbids a second prototype of a name, so equal ones count as one.
- `UCA034`, `UCA035`: parameters of a class the rules do not name, and a numeric literal for a numeric parameter `BY REFERENCE`.
- `UCA036`: `DELIMITED` for spaces only.
- `UCA037`: whether a `CALL` with a literal takes from a program prototype what it does not say, as from a call prototype (HRLHLHDPF602, HRLHLHPDFX02, HRLHLHPDF804 and article 27962 do not tell); and what `DELIMITED`, `ANY` and `REPEATED` do in its header, which are of format 2, for a call prototype alone (HRLHLHDPF602).

Searched without result:

- Local: `lrpdfx`, `lrpdf2`, `lrpdf6` and `lrpdf8` of Server Express 1.0, 2.0 and 2.2 SP1 and of Net Express 3.1; all pages of 12.0 with "prototype"; COBCH1056 to COBCH1064, 1698, 1871, 1956, 1964, 2398, 2400 and 2401 of 12.0, most of which have no text beyond the title.
- docs.rocketsoftware.com, search API: "program prototype PROGRAM-ID IS PROTOTYPE", "call prototype IS EXTERNAL", "COBCH1059 parameter not consistent prototype", "PROTOTYPE directive REQUIRED": only the pages above. Three more queries on the open points gave nothing readable.
- amc.rocketsoftware.co.jp: HHCLCHCALL12 to 15 and 17 of Visual COBOL 2.3 Update 2 answer; HHCLCHCALL16 is not there. microfocus.com: `prcall` of `sx51` 404, GUID-B9DF8B87 of `vc50` 444.
- Wayback Machine: `lhexam02`, `lhpdf101`, `lhpdf602`, `emsynt` and `prcall` of Mainframe Express 3.0, Net Express 5.0, Object COBOL 4.1 and Server Express 2.0 to 5.0 at supportline.microfocus.com, and HHCLCHCALL12 to 15 and 17, HRLHLHDPF602, HRLHLHEXAM01 and HRLHLHEXAM02 of Enterprise Developer in English at documentation.microfocus.com (2013); HHCLCHCALL16 is not there. `prcall` of Server Express 5.0 and HHCLCHCALL12 to 15 were opened: they have what the pages above have, and nothing on the open points.
- The web, in English, Japanese and Chinese:
  - Google answered with a CAPTCHA (429), and DuckDuckGo with an image challenge. Neither was gone round.
  - Bing: results which have nothing to do with the query, or none about COBOL.
  - Yahoo! JAPAN: only the known pages; in Chinese only HRLHLHEXAM01 of amc.rocketsoftware.co.jp.
  - community.rocketsoftware.com: no readable result.

<a id="mf-assign-undeclared-word"></a>
## Micro Focus: a word in ASSIGN which the program does not declare

An undeclared word after `ASSIGN TO`, without `EXTERNAL` and `ASSIGN"EXTERNAL"`, is a data item which the compiler makes and the program sets. The pages of the `ASSIGN` directive disagree by version on what `ASSIGN"DYNAMIC"`, the default, makes of the word. That matters only where the program has the word nowhere else and so can never set it (`UFI027`).

| Version | HRCDRHCDIR1D: with `DYNAMIC` the clause has |
|---|---|
| Enterprise Developer 2.1, 2.2, 2.2 Update 1 | not told ("EXTERNALまたはDYNAMIC") |
| Enterprise Developer 2.2 Update 2, 2.3 | a data name or literal |
| Enterprise Developer 2.3 Update 1, 2.3 Update 2; Visual COBOL 2.3 Update 2 | an external file reference |
| Enterprise Developer and Visual COBOL 3.0, 4.0, 5.0 | a data name or literal |
| Enterprise Developer and Visual COBOL 6.0 | an external file reference |
| Enterprise Developer and Visual COBOL 7.0 to 9.0, 10.0, 11.0 | a data name or literal |

- The pages are the Japanese ones. The English ones of 7.0 (`enterprisedeveloper_dg4_70_html` and `visualcobol_dg4_70_html` at docs-be.rocketsoftware.com) say the same as the Japanese 7.0: "DYNAMIC The ASSIGN clause contains a data name or literal", "EXTERNAL the ASSIGN clause contains an external-file-reference".
- Older products only name the two words: cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1, rhcdir1d of REUZE Developer 6.0d, the System Reference Vol 2 of COBOL 3.2. `ASSIGN"DYNAMIC"` is the default in all.
- The item, in every version: HRLHLHPDF209 ("your COBOL system declares it implicitly"), lhpdf209 and lrpdf2 of the older products, BKFHFHNAMES005 and fhname ("the program must give a value to the data item" before `OPEN`), Dynamic File Assignment of B2433-90044.

The size of the item, to which a longer name is cut, is told from level 10 on (`UFI032` before it):

| Version | Size | Page |
|---|---|---|
| Level 1, LEVEL II COBOL | not told: "file-identifier will be implicitly defined if it is not explicitly defined" | Language Reference 09-01991-08, pp. 5-11 and 7-13; the same rule in the edition of February 1984 |
| Levels 2 to 9 | no manual found | |
| Level 10, COBOL 3.2 | "an implicit definition of pic x(65)" | Dynamic File Assignment, B2433-90044 |
| Level 10, Object COBOL 4.1 | PIC X(65) | 2.2.2 of fhname |
| Net Express 3.0 and Server Express 1.0 on | PIC X(255) | fhname, BKFHFHNAMES005 |

Searched without result, for the size in the levels before 10: the Compatibility Guide, User Guide and Language References of COBOL 3.2 and its release notes; the web in English, Japanese and Chinese for COBOL/2, COBOL 3.0 and 3.1 with "implicit definition" and PIC X(65) (Yahoo! JAPAN, Google and Bing give the page of B2433-90044, fhname of Server Express 4.0 and Visual COBOL).

Searched without result, for what `OPEN` does with an item never set, and for the English pages of 2.3 Update 1, 2.3 Update 2 and 6.0:

- docs-be.rocketsoftware.com: `HRCDRHCDIR1D` answers 404 in the bundles tried for 2.3, 6.0 and 12.0. microfocus.com: 404, or moved to a page about the brand. The Wayback Machine has no copy of these addresses; its search by the name of the page timed out.
- The web, in English, Japanese and Chinese:
  - Yahoo! JAPAN: fhname of Server Express 4.0, BKFHFHNAME, HRLHLHPDF209 and its page of REUZE, which are known; in Chinese nothing.
  - Google: the page of REUZE.
  - Bing: a report about GnuCOBOL, which is no evidence for Micro Focus.
  - DuckDuckGo answered with an image challenge, which was not gone round.

<a id="missing-manuals-browser"></a>
## Missing manuals, looked for with a browser window

A browser with a visible window gets what a headless one and curl do not: www.ibm.com/docs answers it with 200, and Google answers its queries without a captcha. With it the English manuals of Enterprise COBOL 6.5, both books of ILE COBOL 7.5 and the whole Language Reference of REUZE Developer 6.0d are in `reference/` (rows in [reference/README.md](../../reference/README.md)).

**REUZE Developer 6.0d has the language of level 14.**

- Its page of MFLEVEL (`rhcdir4e`) names levels 1 to 12, default `MF"12"`. Its reserved words (`lhares01`) define MF13 and MF14 but mark no word with them.
- 387 pages say the same as those of Net Express 5.1 WrapPack 1, 28 differ. New pages: `GROUP-USAGE` (`lhpdf40v`), `BOOLEAN-OF-INTEGER` (`lhpdf910`), `INTEGER-OF-BOOLEAN` (`lhpdf911`).
- The new rules are those of boolean data: `USAGE BIT` (`lhpdf40q`), `PICTURE` "1" up to 64 positions and `B"…"` literals (`lhpdf40g`), `COMPUTE` (`lhpdf809`), `EVALUATE` (`lhpdf903`), `INITIALIZE` (`lhpdf90b`), `INSPECT` (`lhpdf90c`), `MOVE` (`lhpdfa02`).
- Its function table (`lhpdf795`) has the 56 functions of levels 12 and 16. The two boolean functions have pages but no line in it.
- Compared with Enterprise Developer 2.1 only coarsely, since 2.1 splits the pages otherwise. No Language Reference of a later 2.x was compared.

**Points of Micro Focus.**

- A `COPY` name without quotation marks is converted to upper case. Directive FOLD-COPY-NAME, Visual COBOL 9.0 (blf1743706002736), 10.0 (zbf1743378393214), 11.0 and 12.0 (kig1742953131879): "NOFOLDCOPYNAME indicates that standard COBOL rules apply: text-names and unquoted literal copy names are converted to upper case, and quoted literal copy names are left unchanged." 8.0 (hrcdrhcdir3g) and Server Express 5.1 WrapPack 2 do not have the sentence. REUZE (`lhcomp02`): "Text-names and unquoted external-file-name-literals are always converted to upper case."
- `ASSIGN` to a word which is not declared: "the Compiler creates one for you, with a picture of PIC X(255). Before the OPEN statement for the file is executed, the program must give a value to the data item" (Dynamic Filename Assignment, eci1743705375553 of 9.0). What an item without a value does is not told.
- OpenESQL, a number into `PIC X`: not settled. The data type mappings (uie1742952528511 of 11.0 and 12.0, awq1743705314014 of 9.0) give only numeric host variables for numbers. COBSQ0135 (bqn1742951931192), which calls `PIC X(n)` against SMALLINT a mismatch, is of the SQL Option for XDB; "Data Type Mapping" (btr1742952556449), which allows `PIC X(nn)`, is of the Database Connectors for Db2.
- `lixmlrpl.cpy`: Google has only lists of files which name it, no text.
- Visual COBOL and Enterprise Developer 13.0 are on docs.rocketsoftware.com (published 2026-10-31 to 2026-11-10), closed to anonymous automated reading. Five pages of it are here, and none of them shows a change of the COBOL language or of a directive:
  - What's New in 13.0 (`whats_new_in_13.0`) names one area only, "Enterprise Server". That of 12.0 (xjg1762251187972) names "COBOL Language" and "Compiler Directives" among others.
  - Significant Changes (yxh1768308603529) has one point for 13.0: `rebuild` checks the free space for an indexed file with a side file (`IDXFORMAT` 4 and 12). The page of 12.0 has it too, marked as added by Patch Update 1 (chr1742951235560).
  - "Compiler Directives" (zxd1742951247629), with `DISPLAY-PICU` as new and `AMODE"64"`, has the same text in 11.0, 12.0 and 13.0, so "in this release" there is not 13.0.
  - Copybook search order (ppe1742952220123) and the file control entry (rdi1742952335634, book of messages) say the same as in 12.0. The first does not name `COPYDIR`, in 12.0 or in 13.0.
  - Not read, so not known: the reserved words table, the list and the pages of directives, `LANGLEVEL`, the Language Reference and the Cumulative Changes of 13.0.
  - Asked on 2026-12-29: `docs.rocketsoftware.com/r/<book>/en-us` answers a fetch tool with 401 for `visualcoboldevhub_ug_130`, `visualcoboleclwin_ug_130`, `visualcobolvs_ug_130`, `enterprisedevelopereclwin_ug_130`, `vcedmessages_rg_130` and `cobolserverux_ug_130`, and gives the text of `visualcoboleclwin_ug_120`; curl gets the shell of the viewer. The robots.txt of the site disallows `/api/khub/maps`, where the text comes from. Its sitemaps list no book of 13.0.
  - `docs-be.rocketsoftware.com/api/bundle/<book>/toc`: 404 for nine names ending in 130; the PDFs `visualcobol_rn12_130_pdf` and `enterprisedeveloper_rn8_130_pdf`: 404.
  - www.amc.rocketsoftware.co.jp (`VC130`, `ED130`): no connection, for `VC110` neither. The Wayback Machine: no capture of the Development Hub, Visual Studio and messages books; for the others it was offline.
  - WebSearch in English and Japanese ("Visual COBOL 13.0", "Cumulative Changes" 13.0, "13.0J 新機能"): nothing about 13.0. No browser was at hand, so Google, Bing and Yahoo! JAPAN were not asked.
- `COPYDIR` (nge1742953117033, 11.0 and 12.0, the same text; not in the contents of 10.0): one directory each, more than one adds up, "with the list of COPYDIR directories being searched first", before `COPYPATH`; `$SET`: any; default `NOCOPYDIR`, an empty list.

**What the English Language Reference of Enterprise COBOL 6.5 adds** (SC27-8713-04, 5 October 2026; compared sentence by sentence with 6.4):

- `TYPE SECTION`, the first section of the data division (p. 167), is not in the Japanese edition. `TYPEDEF` has `STRONG` (pp. 240-241).
- `PUSH` and `POP` are for `CALLINTERFACE` only (pp. 745-747).
- `JSON PARSE` with `DECIMAL-POINT IS COMMA` (pp. 405-407): comma and period change roles in JSON strings; JSON numbers always have a period.
- `COPY` from a z/OS UNIX directory tries each extension with the member name in upper and in lower case (p. 713).
- `WRITE ADVANCING`: `AFTER` alone gives ASA control characters, `BEFORE` alone or both give machine control characters (p. 489).
- `COMBINED-DATETIME` is a long-precision floating-point approximation of argument-1 + argument-2 / 100000 (pp. 551-552).
- Still undefined: a `READ` of a record shorter than the record area (pp. 439, 442). Still not told: how `XML GENERATE` writes decimals with `DECIMAL-POINT IS COMMA`; pp. 502-503 say only "explicit decimal point".

Looked for and not found:

- **Micro Focus levels 2 to 9 and 15.** Google: only sales, magazines, Scribd and the lending library of archive.org. microfocus.com: the index pages of net-express, server-express, studio-enterprise-edition, visual-cobol and reuze go to opentext.com, mainframe-express answers 404; `lhtocc.htm` and `lhpdf209.htm` answer 404 under `reuze/` `60`, `60sv`, `60a` to `60c`, `61`, `51`, `net-express/` `nx51ws03`, `nx51wp2`, `nx51wp02`, `nx60`, `nx60ws01`, `server-express/` `sx51wp2`, `sx60`, `sx60ws1`, and the folders of Studio Enterprise Edition 6.0, Mainframe Express 3.0 and 3.1 and Visual COBOL 2010, R1 and 1.0. supportline.microfocus.com does not answer.
- **Hitachi COBOL2002 言語 標準仕様編.** Hitachi's list gives it as HTML help or a CD-ROM manual, without a link. The PDFs which Google finds are other books that name it.
- **NetCOBOL V13 COBOL文法書.** Only on the product media (`cobrxl.pdf`, `cobwr32.pdf`).
- **Enterprise COBOL 5.1.0.** IBM's documentation library page lists nothing older than 5.2; `lrmvs.pdf` under `SS6SG3_5.1.1`, `SS6SG3_5.1.0` and `SS6SG3_5.1` answers 404.

Not compared: ILE COBOL 7.5 with 7.3.

<a id="change-of-a-deleted-record"></a>

## REWRITE and DELETE with sequential access of a record which another file deleted (2026-12-26)

No manual tells the status when the last `READ` succeeded and another file connector deleted the record after it. So it is the point `UFI028`, for every dialect but GnuCOBOL, and `UFI030` for GnuCOBOL.

- ISO/IEC FCD 1989 of 2010: 9.1.13 has 43 when the last statement for the file was not a successful `READ`, and 23 for a random access to a record which is not there; 14.9.9.3 (`DELETE`), general rule 2, and 14.9.33.3 (`REWRITE`), general rule 4, ask only for the successful `READ`.
- IBM: Enterprise COBOL 6.4 Language Reference (SC27-8713-03), table 34, pp. 300-302, and `DELETE`, p. 332; ILE COBOL 7.3 (SC09-2539-09), p. 586. They have the same two cases.
- Micro Focus: HRLHLHPDFB07 (`REWRITE`), HRLHLHPDF80B (`DELETE`), HRLHLPDF613U906 and HRLHLPDF613U908 (the statuses). 43 is as above, and 23 is for "a record, identified by a key". fhexfh of Object COBOL 4.1 says of a change by the address of a deleted record only that it "usually fails".
- Two neighbours tell of the same case, but not of a file status, and they do not agree:
  - fhutil of Object COBOL 4.1, the file handler utilities: ENOCURR, "no current record", when no record was read or "the current record has been deleted". That leans to 43.
  - CICS TS 5.2 (SC34-7267, pp. 152, 445 and 550): NOTFND for `REWRITE` and `DELETE` when the record was deleted after it was read for update. That leans to 23.
- GnuCOBOL: the OpenCOBOL 1.1 Programmers Guide has for `DELETE` (6.13, p. 6-41) that the `READ` before identifies the record, and that a missing record "cannot exist" with sequential access; `REWRITE` (6.36, p. 6-77) names no status for it. The GnuCOBOL Manual 3.2-dev does not describe the statements.
- Measured with `cobc` 3.2 on Linux, a relative file open `I-O` by two names, with and without `SHARING`: `REWRITE` and `DELETE` give 00, nothing is written, and the record stays deleted.
- The web, in English, Japanese and Chinese:
  - Yahoo! JAPAN: introductions to relative files, the IBM page on deleting records, and the manual of Fujitsu; none in the titles and extracts about a record which another file deleted.
  - Bing, Google and DuckDuckGo: pages of IBM and Hitachi on the statements, lists of statuses and introductions, with the two cases above. None tells of a record deleted in between.
  - amc.rocketsoftware.co.jp, from Google: fhscod of Server Express 4.0 (43, 9/143 and RT195 are for a missing `READ`), and "Cross Reference of File Status Setting" of Enterprise Developer 2.3 Update 1, which has no such test.

## Micro Focus: a passing phrase in the parentheses of a method header

Question: in `METHOD-ID m (REFERENCE A AS STRING B AS STRING)`, is B passed BY REFERENCE too?

Not settled. The ids of the graph take each phrase for its own parameter alone ([names of programs](../ai/graph-export/README.md#names-of-programs)); nothing else depends on it.

- For its own parameter alone: "Each parameter must specify a parameter passing mode before it, otherwise passing mode defaults to by VALUE" (Method Signature, 7q~YZ3dnYR3rTZvKOxVlJA of Visual COBOL 12.0; GUID-6B8BB4BF of Enterprise Developer 2.2 Update 1 on).
- Holds on: "Parameters are passed by reference by default, except where the previous parameter in the method signature is not a reference parameter. In this case, the keyword REFERENCE is required" (the same page, on REFERENCE parameters, without telling which header).
- The example of phrases which hold on is a procedure division header (the same page).
- Searched: all HTML pages of `reference/micro-focus`. The examples with a REFERENCE or OUTPUT parameter in such parentheses beside others, `(x as binary-long, output y as binary-long)` and `(x as binary-long, reference y as binary-long, output z as binary-long)` (GUID-B48C9F31), write the phrase each time. The web was not searched.

## Micro Focus: when INSPECT with TALLYING and REPLACING evaluates its subscripts

Question: in `INSPECT T(I) TALLYING I FOR ALL "A" REPLACING ALL "A" BY "x"`, which element is replaced, that of the old or of the new I?

Not settled. Two sentences of the general rules, both for this form, do not agree when a counter is a subscript of the second part:

- "Subscripts … are evaluated once, at the start of the statement": the old one.
- The statement is executed "as two successive INSPECT statements", the first with TALLYING and the second with REPLACING: the new one.
- Searched, and both sentences are in each of them: the page of INSPECT (HRLHLHPDF90C, before that `lrpdf9.htm` and `lhpdf90c.htm`) of Net Express 3.0, 3.1, 4.0, 5.0 and 5.1 WP1, Server Express 1.0 to 5.1, Enterprise Developer 2.1 in English, Visual COBOL 5.0 to 11.0 in Japanese, and 11.0 and 12.0 in English. No example has a counter as a subscript. The web was not searched.

The section "Syntax rules for format 4" of the same page (`CONVERTING`: equal lengths, the size of a figurative constant, no character twice) is in the editions up to 6.0 and in none from 7.0 on.

## UNSTRING without DELIMITED BY into a number which is not DISPLAY

Question: how many characters does `UNSTRING S INTO N` take for `N PIC 9(5) COMP-3`: 3, its bytes, or 5, its digits?

Not settled for Micro Focus.

- "If the DELIMITED BY phrase is not specified, the number of characters examined is equal to the size of the current receiving area", one less with a separate sign (HRLHLHPDFC0B).
- The same page has two rules for the receiver: "must be described as USAGE IS DISPLAY", and in the box MF "can have any USAGE that defines a numeric data item as long as the data results in a valid MOVE operation". Neither tells the size of such an item.
- Editions read, with the same sentences: Object COBOL 4.1 and 4.2, COBOL for UNIX 5.0, Mainframe Express 2.5 and 3.0, Net Express 3.0 to 5.1, Server Express 1.0 to 5.1, Reuze 6.0D, Enterprise Developer 2.1 (English), 2.1 to 11.0 (Japanese), Visual COBOL 11.0 and 12.0 (English).
- Examples: every `UNSTRING` in the manuals and samples of `reference/`. Without `DELIMITED BY` there is one, of ACUCOBOL-GT 9.2.5, into alphanumeric items.
- Web, through a browser, 6 queries in English, Japanese and Chinese: Yahoo! JAPAN gave the pages of UNSTRING of Micro Focus, IBM, Hitachi and tutorials, none with such an item in its result. Google, Bing and DuckDuckGo showed no results. Stack Overflow, one query: nothing on it.

<a id="rm-cobol-file-formats"></a>

## RM/COBOL: the format of its data files

Question: the byte layout of RM/COBOL sequential, line sequential, relative and indexed files in the RM/COBOL manuals of all versions, the Micro Focus and Rocket pages, knowledge bases, and open tools or descriptions by others. Result: the Micro Focus pages say that under `DIALECT"RM"` only indexed files are RM format unless `INTEROP=RM` is set in `extfh.cfg`; indexed versions 0 and 2 are described only by third parties (agreeing with the manual's arithmetic), versions 3 and 4 were not found; fixed binary and line sequential files are in the manual, variable sequential and relative only in part; no conversion tool of Micro Focus lists RM. wotsit.org and rm-decode are no basis for now.

- `reference/rm-cobol/`: all user's guides 7.5 to 12, the 12.20 user's guide and CodeBridge guide, and the supplements: sizes and terms (Chapter 8; rmmapinx, recover1), no layout. User's Guide 12.20 (docs-be.rocketsoftware.com, October 2025): the same, and the interoperation with Visual COBOL; CodeBridge guide 12.20: searched by words only, no file format.
- `reference/micro-focus/`, docs.rocketsoftware.com and amc.rocketsoftware.co.jp (ED 2.3 U1; VC 5.0, 8.0, 11.0): the pages above and the RM/COBOL pages of VC 5.0, 8.0 and 11.0 (`sources.tsv`), no layout. The folder `VC230U2` gave 404 for ten pages (its name is `VC23U2/Eclipse`; not tried again).
- ACUCOBOL-GT 8.1.3 and extend 9.2.5 (web.archive.org; the pages of extend 9.2.5 on converting RM/COBOL files are in `reference/acucobol/acucobol-gt-9.2.5/rm-cobol/`): conversion, no layout. Fujitsu manuals in `reference/`: no `RMKF`. GnuCOBOL manual: `COB_VARSEQ_FORMAT` 0-3, none named RM.
- wotsit.org (web.archive.org, 1999): `rm-cobol.zip`, the layout of indexed files; no licence, cited only and no basis.
- liant.com (web.archive.org): FAQ datafiles and fileversions, Conversion Guide, guide 7.0 for Windows, rmcobv7.pdf, newsletters of 1996 and 1999 (searched by words): no layout; all rights reserved, cited only. rminfo.pdf and q498_news.pdf could not be fetched.
- Tek-Tips (web.archive.org, as the live site has a browser check): 791856 and 898701 (Tom Morrison of Liant: 4-byte length before and after a variable record), 1829121 (header, dump); terms not known, cited only. 30395 and 630417 are not archived.
- comp.lang.cobol: d71wioRLM_w, v9uGyYCMvvA, 8qAhy2lHaUk, 2jFZDjNuo_k: "proprietary" (Liant, 1996); `RMKF` is also of Fujitsu. Cited only.
- **The mark `RMKF` at offset 6** of an indexed file: the layout of wotsit.org (S. Williamson, May 1996) and the hexadecimal dump in Tek-Tips 1829121 agree. It is used here only to refuse such a file with `IDXFORMAT"21"`. Whether indexed versions 3 and 4 have it is not known, and files of Fujitsu are said to have the same mark.
- janes.demon.co.uk, rm-decode (1998): GPL-2, source not read and not stored.
- archive.org, titles only: a user's guide of RM/COBOL-85 5.24 and three books; not opened. bitsavers index: nothing of RM/COBOL.
- WebSearch, about 19 queries in English and Japanese: the hits above. Yahoo! JAPAN, one query: GUID-54FA2946. Bing through a browser, 8 queries (one Chinese, one Japanese): nothing of use.
- **No answer, so not searched:** Google (429), DuckDuckGo (8 queries, no results shown; probably blocked), SourceForge (403), grep.app and Reddit (human check), narkive (503), microfocus.com (444, Access Denied), supportline (no answer), jrecord pages (403).
- GitHub, 10 repository searches: no reader of RM files seen; not all hits were looked at. gchiesa/php-mfcobol is GPL-2, not opened.
- Not looked at: Experts-Exchange; manuals of Relativity, Open File Manager, Parkway, Easysoft, Data Junction, FlexGen, Veryant (one common web query, no hit).

<a id="ibm-initialize-depending"></a>

## IBM: INITIALIZE of a group with OCCURS DEPENDING ON

**Question:** may `INITIALIZE` name a group which contains a table with DEPENDING, and how many occurrences does it set where the count is outside the group?

**Answer:** it may not. The statement is refused for such a group, and executed for an occurrence of the table.

| Manual | What it says |
| --- | --- |
| Enterprise COBOL 4.1 to 6.5, INITIALIZE statement (6.4 p. 351, 6.5 p. 360) | Identifier-1 or an item in it may have the DEPENDING phrase, but the statement cannot be used for "a variably-located item or a variable-length item" |
| The same, Glossary (6.4 p. 843, 6.5 p. 864) | A variable-length item is "a group item that contains a table described with the DEPENDING phrase of the OCCURS clause" |
| Enterprise COBOL 6.4 Programming Guide, p. 74 | INITIALIZE cannot assign values to a variable-length table |
| Enterprise COBOL 6.4 and 6.5 Language Reference, OCCURS clause (p. 205, p. 210) | With the count outside the group, only the part of the table which the count gives is used. The rule is for the statements which may name the group |
| Enterprise COBOL 3.1 and 3.4, COBOL for OS/390 & VM 2.2, COBOL for VSE/ESA 1.1 | Only items behind such a table are excluded. No rule file is for these releases |

<a id="occurs-count"></a>

## The number of occurrences outside the two numbers of OCCURS

**Question:** what happens where a table has `OCCURS 2 TO 5 DEPENDING ON N` and N is 0, 1 or 6, by dialect and release, and does a directive change it?

**Answer:** the manuals allow only the numbers from integer-1 to integer-2, and only RM/COBOL and Hitachi name an error. IBM calls the behavior undefined. The run is ended with any other; a number from 0 to below integer-1 is the point `URR060` for Micro Focus, IBM and COBOL 85. Micro Focus also takes 0 where integer-1 is 1, as its own example does.

| Dialect | Place | What it says |
| --- | --- | --- |
| Micro Focus | HRLHLHPDF40F, general rule 4b, up to Visual COBOL 11.0; `bydc4iedN5~W13byVI1Hnw` of 12.0; `lhpdf40f` of Server Express; `lrpdf4` of Object COBOL 4.1, Net Express 3.0 and 3.1; `language-reference-35.htm` of COBOL for UNIX 5.0 | The value must fall within the range of integer-1 through integer-2; no consequence is named |
| Micro Focus | `abk1742952287635`, `cpb1742952288102` (tutorial on JSON, Enterprise Developer 12.0) | The example sets 0 for a table which `occurs 1 to 5` |
| Micro Focus | HRCDRHCDIR1H (BOUND), HRCDRHCDIR1I (BOUNDOPT), HRCDRHCDIR6Q (SSRANGE), HRCDRHCDIR4N (ODOSLIDE) | Subscripts, indexes, reference modification, and what is behind the table; nothing on the number of occurrences |
| IBM | Enterprise COBOL 6.4 Language Reference, p. 205; 6.5, p. 210; also 3.1 to 6.1, COBOL for OS/390, VSE and Linux on x86 | The value must be within the range; "The behavior is undefined if the value of the object is outside of the range" |
| IBM | Enterprise COBOL 6.4 Programming Guide, SSRANGE (p. 411) | A group of variable length is checked against its maximum length only |
| IBM | Enterprise COBOL 6.4 Language Reference, p. 206; 6.5, p. 210 | CALL and INVOKE BY REFERENCE, READ and RETURN INTO, WRITE, REWRITE and RELEASE FROM, STRING and UNSTRING INTO use the maximum length; for CALL BY REFERENCE of a group with nothing behind it the object "does not need to be set". An item in the table needs it within the range too |
| Micro Focus | HRLHLHPDF804 (CALL); HRLHLHPDFC0E, HRLHLHPDFB05, HRLHLHPDFB03 (WRITE, REWRITE, RELEASE) | BY REFERENCE gives the called program the same storage area; FROM is a MOVE to the record, and for WRITE and REWRITE what the record area had before has "no effect" |
| RM/COBOL 12 | Language Reference pp. 121, 390 (RELEASE), 395 (REWRITE) and 438 (WRITE) | A group which receives has its maximum length, also with the number in it; FROM is a MOVE to the record |
| GnuCOBOL 3.2 | measured: `WRITE`, `REWRITE` and `RELEASE R FROM "5ABCDE"`, where the number is in the record and was 2 | `default`, `mf`, `rm`, `acu`, `cobol85` and `cobol2014` move all of it; `ibm`, `mvs` and `-fodoslide` move `5AB`, and the rest of the record area stays |
| COBOL 85 | X3.23-1985, VI-27 | The value must fall within the range |
| RM/COBOL 12 | Language Reference p. 121; User's Guide, error 102 | The value must fall within the range; a reference to the group with another value is an error |
| NetCOBOL | B1WD-3304-05EN and B1WD-3477-04EN, pp. 164 and 165 | The value must be within the range; integer-1 is 0 if it is left out |
| Hitachi COBOL2002 | 3021-3-602-50, 21.8 | EC-BOUND-ODO, a fatal exception, for a value outside the range |
| GnuCOBOL 3.2 | measured with `PROBE68` and eight values of `-std` | Not checked: 1 of `2 TO 5` moves one character, 0 none, and 6 reads behind the table. With `-debug` the run ends |

<a id="mf-unbounded-receiver"></a>
## OCCURS UNBOUNDED: the length of a receiver with the number of occurrences in it

Result: IBM tells it, the actual length. Micro Focus does not tell it: its general rule gives the maximum length, and such a table has none. It is the point `URR069` for Micro Focus.

| Source | Place | What it says |
| --- | --- | --- |
| Micro Focus | HRLHLHPDF40F (Visual COBOL 3.0 to 11.0) | A receiver with the object inside has its maximum length; nothing on UNBOUNDED there |
| Micro Focus | GUID-4336DCA4 (OCCURS, format 2), GUID-EE81BF4C (ALLOCATE), GUID-B0078DBA (JSON PARSE) | UNBOUNDED in the syntax, and what is not allowed with such a group; nothing on its length as a receiver |
| IBM | Enterprise COBOL 6.5 Language Reference, pp. 208–210; Programming Guide, pp. 94–96 | For an unbounded group the actual length is used |
| GnuCOBOL 3.2 | measured with `default`, `ibm` and `mf` | Writes as far as the sender goes, also over what is behind the storage |

- `umc1742952254256` of Visual COBOL 12.0 has the same general rules as HRLHLHPDF40F: the group can be named wherever a group can, but for the places above, and the length of a receiver is not told.
- Web, in English, Japanese and Chinese (WebSearch and WebFetch, no browser): the OCCURS pages of other Micro Focus versions, pages of IBM and Software AG (`ALLOCATE` for EntireX), a patch of GnuCOBOL. No Micro Focus example with UNBOUNDED; the sample programs in `reference/` have none either.

## ACUCOBOL-GT: H"nn" after GIVING

`H"nn"` is a nonnumeric literal in ACUCOBOL-GT, so it is not allowed after `GIVING` or `RETURNING`, and strict mode is right to report it. The numeric hexadecimal literal is `H#nn` or `X#nn`, which is allowed there.

- **Nonnumeric:** `X"…"` and `H"…"` are both forms of the nonnumeric literal: BKRFRFSTRCRF2.1.2.2 of extend 10.0 to 10.2, `rEwoTIBBRj5qkF57m8lTeA` of 9.2.5, Reference Manual 8.1.3, 2.1.2.2 (p. 2-6). `H"6E"` is equivalent to `"n"`. The pages of 9.2.5 and 10.2 add: "In ACUCOBOL-GT h"123" is a nonnumeric literal and not numeric literal for all other dialects".
- **Numeric:** `B#`, `O#`, `X#` and `H#` before the digits (`E5IY7Obfay1N~6yxpxvl8A` of 9.2.5; Reference Manual 8.1.3, 2.1.2.1); `H#FF` is 255.
- **After GIVING:** "return-value must be a numeric literal or data item" for `EXIT PROGRAM` (BKRFRFPROC00000001S146), `GOBACK` (S147) and `STOP RUN` (S216) of extend 10.2. A literal with a sign or decimals is numeric too.
- **The example with `VALUE H"0A"`:** `78 NEWLINE VALUE H"0A"` in `DISPLAY MESSAGE BOX` (BKRFRFPROC00000001S138; `FLMgboAJJcvDqXjJ4SxvaQ` of 9.2.5) is a line feed in a text. It fits the nonnumeric form and says nothing on `GIVING`.
- **Micro Focus differs:** there `H"nn"` is numeric (HRLHLHCLANU014F002).
- **Searched:** the reference manuals 8.1.3, 9.2.5 and 10.0 to 10.2, the appendices of 8.1.3 and the release notes of 9.0 to 10.2 for hexadecimal literals and for examples of `GIVING` with a literal. No example has a hexadecimal literal there.

## Micro Focus: which forms may follow the name of a class or SELF and `::`

Question: beside `type-specifier::member-name` (GUID-CF8F85BD), which page has a subscript, a reference modifier, a literal or a condition-name (level 88) there?

Searched: every page and sample with `::` in all folders of `reference/micro-focus`, in English and Japanese. The web was not searched.

- Subscript in parentheses, `C::T(2)`: yes. GUID-CF8F85BD (subscript-expression): counted from 1, only for items defined with OCCURS in the COBOL program, not for the elements of an array which a member access gives. A table of level 02 to 49 in a STATIC group is defined with OCCURS and gives no array object. Samples of the form with a group: `n1::array1(1)` (SxqxYvQ3NfNo9YB4zwNvCw of Visual COBOL 10.0), `grp1::x1(1,1)` (MINrWe_o30Xc_kMAiR6GUg).
- Reference modifier in parentheses, `C::S(2:3)`: no. After `::` it is shown for a group and a pointer (`n1::array1(2)(2:5)`, `p1::buff1(3:2)`, SxqxYvQ3NfNo9YB4zwNvCw); after a member GUID-CF8F85BD has only `[offset:length]`, counted from 0. Refused.
- Literal: `self::"gpa"` (GUID-C5989ABA). After the name of a class a literal is only shown for a method (HRLHLHCLANU045F009), and after an object reference for a property (8m4wJvsnzx4lF9Lvirx8zg of Visual COBOL 11.0). `C::"N"` for an item is refused, `SELF::"N"` runs.
- Condition-name: only with the name of its item, `ACCOUNT-STATUS::ACCOUNT-ACTIVE` (rlRppUBKNCDXgMM6GkykxA of Visual COBOL 11.0, OwYk6qVkCsqGtjdp2nZbLA of 12.0). After a class or SELF refused.

<a id="gnucobol-library-routines"></a>

## GnuCOBOL: which program a CALL of a library routine finds

cobc takes its own routine whenever the name is on `cobc --list-system`, in capitals. Measured with cobc 3.2.0, `-x`, with `-std=mf` where no other is named; the program shows `start`, calls with an item `abc`, shows `E` in ON EXCEPTION, then the item and `end`.

| CALL | Shown |
| --- | --- |
| `"CBL_TOUPPER"`, literal or in an item, with or without ON EXCEPTION | start, ABC end |
| the same, with a program CBL_TOUPPER which moves `usr`: in the same executable, contained, or as a module in COB_LIBRARY_PATH | start, ABC end |
| `"CBL_TOUPPER"`, literal and in an item, with a program of that name in the same source, with `-std=default`, `mf`, `ibm` and `cobol2014` | ABC: its own routine each time |
| the same with an ENTRY of that name in a program called before, with `-std=default`, `mf` and `ibm` (`cobol2014` has no ENTRY) | ABC: its own routine each time |
| `"cbl_toupper"`, literal or in an item | start, E, abc end |
| `"CBL_ALLOC_MEM"` and `X"A7"`, not on the list | start, E, abc end |
| `"C$TOUPPER"`, with `-std=default` | start, ABC end |
| CALL of a pointer after SET pointer TO ENTRY `"CBL_TOUPPER"` | start, ABC end |
| CANCEL `"CBL_TOUPPER"` | start, abc end |

<a id="mf-library-name-clash"></a>

## Micro Focus: a program of the user with the name of a library routine

No page found tells which of the two a CALL takes. That names have to be in capitals is in chapters prcblr and fhdire of Server Express 2.0 and prcblr of Object COBOL 4.1.

Searched, local only:

- the pages of CALL and CANCEL and of FOLD-CALL-NAME (HRLHLHPDF804, HRLHLHPDF805, HRCDRHCDIR3F of Visual COBOL 11.0);
- chapters prcall, prwrit and prprep of Server Express 4.0 SP2, and the chapters on library routines of Server Express 2.0 and Object COBOL 4.1, for the order of the search, precedence and equal names.

<a id="state-before-length"></a>

## A record of a wrong length for a file which is not open for the statement

Question: which status has a `WRITE` or `REWRITE` for which the file is not open, or which has no `READ` before it, if the length of the record is wrong too: 48, 49 or 43, or 44?

Result: no manual of IBM or Micro Focus tells it, so it is the point `UFI056` for every dialect but GnuCOBOL. For GnuCOBOL it is 48, 49 or 43.

- ANSI X3.23-1985 (FIPS PUB 21-2), I-O status of sequential, relative and indexed files (pp. VII-3, VIII-3 and IX-3; also XVII-90, the elements which the implementor defines): "If more than one value applies, the implementor determines which of the applicable values to place in the I-O status."
- ISO/IEC FCD 1989 of 2010, 9.1.12: the same sentence. Its general rules have the state of the file first (`WRITE`, 14.9.47, 48 in rule 1 and 44 in rule 15; `REWRITE`, 14.9.33, 49 in rule 2, 43 in rule 4 and 44 in rules 16 and 19), which is why `unguaranteed` does so.
- IBM: Enterprise COBOL 6.4 Language Reference, "the associated sequential file must be open in OUTPUT or EXTEND mode" when `WRITE` is executed (p. 471), I-O mode for `REWRITE` (p. 432); table 34 (p. 302) has a condition for each status, and no order.
- Micro Focus, Enterprise Developer 2.1: the file "must be open" in the mode "at the time of the execution of this statement" (HRLHLHPDFC0E for `WRITE`, HRLHLHPDFB05 for `REWRITE`, which asks for the successful `READ` next); HRLHLPDF613U908 has a condition for each status, and no order. So has `fhscod` of Server Express 4.0 (Japanese).
- Measured with cobc 3.2, for sequential and relative files: 48, 49 and 43.
- Examples: those of the pages named here check no status of such a record.
- The web, in English, Japanese and Chinese, with the statuses, the statements and "record length", "not open", "order" and "precedence", also with `site:` for ibm.com, docs.rocketsoftware.com and amc.rocketsoftware.co.jp: Google and Yahoo! JAPAN answered, Bing gave pages about COBOL in general, DuckDuckGo gave nothing. Read: APAR PQ29656 of IBM (48 for 44 at a `WRITE` to a VSAM file which was open; a defect, and one state only), simotime.com/vsmfsk01.htm, ibmmainframes.com and konkomaji.com (one condition for each status).

<a id="string-rules-of-other-dialects"></a>

## Fractional positions, UNSTRING, NUMVAL with a comma and the operands of STRING: IBM, ISO, RM/COBOL and GnuCOBOL

### Positions of reference modification with decimals

IBM cuts in fixed point and rounds in floating point. ISO and RM/COBOL demand an integer and give no value. GnuCOBOL cuts each operand.

- **IBM:** "If the leftmost character position or the length value is a fixed-point noninteger, truncation occurs to create an integer. If either is a floating-point noninteger, rounding occurs to create an integer." Programming Guides of COBOL for OS/390 & VM 2.2 (p. 87), Enterprise COBOL 4.2 (p. 109), 6.2 (p. 110), 6.4 (p. 110) and 6.5 (p. 116), COBOL for Linux on x86 1.2 (p. 100). COBOL/VSE 1.1 (p. 60) and the ILE COBOL Language References 7.3 (p. 53) and 7.5 (p. 56) say it of an arithmetic expression.
- The Language References of Enterprise COBOL (4.2 to 6.5) only demand "a positive nonzero integer".
- **No page tells** to which side IBM rounds a value which ends in exactly .5.
- **ISO:** "must result in a positive nonzero integer" (ANSI X3.23-1985, IV-23). The drafts of 2001, 2009 and 2010 (p. 97) add: with "a noninteger value ... the EC-BOUND-REF-MOD exception condition is set to exist".
- **RM/COBOL:** "The evaluation must result in a positive integer" (Language Reference 12, PDF p. 199; 7.5, PDF p. 210). Message 107 of the User's Guide 12.20 (PDF p. 484) is for values up to zero and beyond the item only.

### UNSTRING

- **IBM:** identifier-4 is "alphabetic, alphanumeric, numeric, DBCS ..., and its usage must be DISPLAY or NATIONAL" (Language Reference 6.4, p. 466; the same in 4.2, p. 471, to 6.5, p. 480). ILE COBOL 7.5 (p. 452) has the same with USAGE DISPLAY.
- **ISO:** ANSI X3.23-1985, VI-136, syntax rule 3; draft of 2010, p. 589, syntax rule 4. **RM/COBOL:** Language Reference 12, PDF p. 448.
- **A function as the sender:** allowed by the general rule for alphanumeric functions, as the pages of UNSTRING do not forbid it: IBM Language Reference 6.4, p. 498; ANSI X3.23a-1989, A-11. RM/COBOL has no functions.

### NUMVAL with DECIMAL-POINT IS COMMA

- **IBM** Language Reference 6.4: NUMVAL (p. 605) and NUMVAL-F (p. 609) "a comma must be used in argument-1 rather than a decimal point"; NUMVAL-C (p. 608) and TEST-NUMVAL-C (p. 654) "the functions of the comma and decimal point in argument-1 are reversed". TEST-NUMVAL (p. 651) and TEST-NUMVAL-F (p. 655) go by the rules of their functions.
- **ISO:** ANSI X3.23a-1989, A-58 and A-59; draft of 2010, p. 682, 684, 685.

### Operands of STRING, UNSTRING and four functions

| Rule | IBM Language Reference 6.4 | ISO 85 | RM/COBOL 12, PDF pages |
| --- | --- | --- | --- |
| The receiver of STRING is elementary | not said: USAGE DISPLAY, p. 459 | not said: VI-131. Draft of 2010, p. 580: only a strongly-typed group is forbidden | not said: 441 |
| POINTER of STRING holds the size plus 1 | p. 458 | VI-131, rule 5 | 441 |
| POINTER of UNSTRING holds the size plus 1 | p. 466 | VI-136, rule 5 | not said: 448 |
| DELIMITER IN and COUNT IN only with DELIMITED BY | p. 467 | VI-136, rule 6 | 448 |
| REVERSE, UPPER-CASE, LOWER-CASE: no number | p. 627, 663, 589 | X3.23a-1989, A-67, A-51; UPPER-CASE by the table of the draft of 2010 and its 15.90.2 | no functions |
| TRIM: no number | p. 657 | not in ISO 85; draft of 2010, p. 710 | no functions |
| No reference modification of the receiver of STRING and the sender of UNSTRING | not said | VI-131, rule 3; VI-136, rule 7. In the draft of 2010 for STRING only | 441, 448 |

### GnuCOBOL, measured with cobc 3.2.0

With `-std=default`, `ibm`, `mf`, `rm`, `cobol2002` and `cobol2014`, the same where nothing else is said. A is `abcdefghijklmnopqrstuvwxyz` or its first 6 characters, N is PIC 9V9.

| Statement | Result |
| --- | --- |
| `A(N:1)`, `A(1:N)`, N 2.6 in DISPLAY, COMP-1, COMP-2 | position and length 2 |
| `A(N + N:1)`, `A(N * 2:1)`, N 1.5; `A(4 - N:1)` with the 4 in an item; `A(FUNCTION SQRT(8) * 2:1)` | 2, 2, 3, 4 |
| `A(1.5:1)`, `A(N + 0.5:1)`, `A(N + 1.5:1)`, N 1.5 | 15, 6, 16 |
| `A(N:1)`, N 1.5 in COMP, COMP-3, COMP-5 | 15 |
| `UNSTRING "ab,12,-3.4" ... INTO A N B`, N in COMP, COMP-3, COMP-5, COMP-1, COMP-2, BINARY-LONG, PIC ZZ9, PIC X/XX | 12, and `1/2` |
| the same from `FUNCTION UPPER-CASE(S)`, `FUNCTION TRIM(S)` and a literal | taken apart |
| `UNSTRING "123456789" INTO N`, N PIC 9(5) in COMP-3; in COMP | 123; 1234, and 123 with `-std=mf` |
| DECIMAL-POINT IS COMMA: `NUMVAL("1,5")`, `NUMVAL-C("1.234,5")`, `NUMVAL-F("1,5E+1")` | 1,5; 1234,5; 15 |
| `NUMVAL("1.5")`, `NUMVAL("1,234,5")`, `NUMVAL-C("1,234.5")`, `NUMVAL-F("1.5E+1")` | 15; 1,2345; 1,2345; 150 |
| `TEST-NUMVAL("1,5")`, `TEST-NUMVAL("1.5")`, `TEST-NUMVAL-C("1,234.5")` | 0; 2; 6 |
| `STRING ... INTO` a group; an item PIC X/XX, ZZ9, X(8) JUSTIFIED; a POINTER PIC 9 beyond 9 | runs; `abcd`, `abc`, `abcdef`; its last digit |
| `UNSTRING ... DELIMITER IN Q COUNT IN N` without DELIMITED BY | spaces, and the count |
| REVERSE, UPPER-CASE, LOWER-CASE, TRIM of a number | its characters |
| a STRING sender in COMP-3, a POINTER with decimals, a subscript with decimals | refused by cobc |

### Searched without result

- **IBM, the side of .5:** all guides above; for positions which are no integer also WebSearch/WebFetch, no browser, in English, Japanese and Chinese: only the sentence above (`ibm.com/docs/en/SS6SG3_6.4.0/pg/tasks/tpstr08.html`).
- **RM/COBOL, a position with decimals:** Language References 7.5, 8, 9 and 12, User's Guides 7.5 to 12.20, supplements 12.07 to 12.14, searched for noninteger, fraction and truncation; WebSearch, no browser. The Language Reference 12.20 (`www.microfocus.com/documentation/rm-cobol/1220/RMC-LRM.pdf`) answers 404.

<a id="level-88-two-literals"></a>
## Two literals or an expression in VALUE of a level 88

`VALUE 1 -1` has two literals. A binary operator has a space before and after it: Micro Focus HRLHLPDF603S001; ISO/IEC FCD 1989:2001, 8.7.1; Enterprise COBOL Language Reference 6.4, p. 267. An expression in VALUE is only in the format of a data item (HRLHLHPDF40R of Visual COBOL 11.0 in English), not in that of a condition-name (HRLHLHPDF415IMG).

Measured with cobc 3.2.0, `-std=default`, for N PIC S9V9:

| VALUE of the level 88 | True for |
| --- | --- |
| `1 -1`, `1, -1` | 1 and -1 |
| `1 +1` | 1 |
| `1 -.5` | 1 and -0.5 |
| `1 -1 THRU 0` | 1, and -1 to 0 |
| `1 - 1`, `1 + -1`, `1-1` | refused by cobc |

A level 78 has a constant expression (HRLHLHPDF40R), whose operators have the same spaces, so Micro Focus has no meaning for `10 -1` there. cobc 3.2, `-std=default` and `mf`, takes the sign for the operator: `10 -1` is 9, `10 +1` is 11 and `10 * 2 -1` is 19; it refuses `10-1`.

VALUE of a data item has one literal: Micro Focus HRLHLHPDF40R; Enterprise COBOL Language Reference 6.4, p. 245; ANSI X3.23-1985, VI-48; RM/COBOL Language Reference 12, PDF p. 162. Several literals, a subscript before them and REPEATED are only in format 4 of Siemens BS2000 COBOL (HRLHLHDSNI01U936). Measured with cobc 3.2, `-std=default`:

| VALUE of a data item | cobc |
| --- | --- |
| `VALUE 1 1`, `VALUE 1, 2`, `VALUE 1 -1`, `VALUE "a" "b"` | refused |
| `OCCURS 3 VALUE 1 2 3` | refused |
| `OCCURS 3 VALUES ARE 1 2 3` | sets each element |


<a id="mf-class-initialization-names"></a>

## Micro Focus: one name in a class and in its class object, used in the PROCEDURE DIVISION of the class

The name is that of the class. No page has the case itself; two rules together decide it:

- "When identically named items exist, a source elements's reference to such a name ... is to the item which that source element describes rather than to the item possessing the same name, described in another source element", for source elements contained in others: "Scope of Names", 2.2.3 of lrclan in Server Express 2.0; HRLHLHCLANU007 of Visual COBOL 11.0; jeg1742953018445 of Visual COBOL 12.0. Object COBOL 4.1 (2.2.3 of lrclan) has it for programs.
- "The Class-Object program is nested inside an Object COBOL class": 11.4 of opclap in Server Express 2.0. The PROCEDURE DIVISION is that of the class, so its own names go first.

Read, without a rule on equal names:

- 17.4 and 17.5 of lrooxt in Object COBOL 4.1, Server Express 1.0 and 2.0, Mainframe Express 2.5 SP1 and 3.0, and HRLHLHOOXT04 of Visual COBOL 11.0: which sections can be used from where;
- 11.4.1 and 11.4.2 of opclap, Server Express 2.0.

Examples: the 76 class sources of Personal COBOL for Windows 1.1 (1996) and every page in `reference/micro-focus` with `CLASS-ID` and `OBJECT-STORAGE`, 319 classes, 19 of them with statements in the PROCEDURE DIVISION of the class. None has one name in both. The web was not searched.


<a id="ibm-generate-report"></a>

## IBM: when a report adds the items after SUM

The COBOL Report Writer Precompiler Programmer's Manual, SC26-4301-03 (`reference/ibm/cobol-report-writer-precompiler-programmers-manual-sc26-4301-03.pdf`), decides. Enterprise COBOL supports the Report Writer with this product (6.4 Language Reference, appendix on the standards; 6.4 Migration Guide, pp. 53 and 289).

| Page | What it says |
| --- | --- |
| 3, 53, 182 | the product as supplied has the option OSVS, and with it SOURCE SUM correlation, as OS/VS COBOL |
| 183 | with it, an item without `UPON` which is a `SOURCE` in DETAILs is added only for these, once for each; any other by each `GENERATE`. `IN` and `OF` are the same, other subscripts or qualifiers are not |
| 184 | `UPON` counts before the correlation |
| 214 | `GENERATE` of a report: as if each DETAIL were generated in turn; an item which is no `SOURCE` once |
| 183 | a report needs no DETAIL for its sums |
| 216, 231 | `USE BEFORE REPORTING` for a DETAIL is performed after the sums while the group is processed |

- OSVS is the underlined default in Installation and Operation for z/OS, SC26-4302-11, p. 34 (`reference/ibm/cobol-report-writer-precompiler-installation-zos-sc26-4302-11.pdf`), and it sets the correlation. Pages 18 and 53 of the Programmer's Manual also name `ALLOW NO SOURCE SUM CORR` as the default; page 53 gives OSVS as its reason, so this is taken as a misprint.
- VS COBOL for OS/VS, GC26-3857-3, pp. 274 and 277, has the same for DETAILs with the item. It never adds an item which is no `SOURCE`, and nothing without a DETAIL. The later manual counts.
- ANSI X3.23-1985 has at most one DETAIL with `GENERATE` of a report (XIII-56, XIII-66).
- Not found: whether the `USE BEFORE REPORTING` of a DETAIL is performed by `GENERATE` of a report with several DETAILs. Searched: pp. 213 to 216, 227, 230 and 231 of SC26-4301-03, the chapter Report Writer of GC26-3857-3 and module XIII of X3.23-1985. Refused.

<a id="unused-half-byte-of-packed-items"></a>

## IBM, RM/COBOL and ISO 1985: the unused half byte of a packed item

No page tells the value of `PIC 9(4) COMP-3` with `X"12345F"`, whose first half byte belongs to no digit. It is a point of unspecified behaviour. For RM/COBOL the class condition `NUMERIC` is told: such an item is numeric.

| Source | What it says |
| --- | --- |
| Enterprise COBOL 6.5 Programming Guide, PDF p. 451, `NUMCHECK(PAC)` | for an even number of digits "the unused bits are checked for ones", as part of "an implicit numeric class test" |
| The same, PDF p. 464, `RULES(NOEVENPACK)` | items "whose unused bits are not zero can lead to an unexpected program behavior" |
| Enterprise COBOL 6.4 Migration Guide, PI96135, PI98996, PI97835 | `NUMCHECK(PAC)` checks these bits for zeros |
| ILE COBOL 6.1 Language Reference, PDF p. 254; COBOL/400 Reference V3R0M5, PDF p. 173 | the unused digit position can lead to unexpected results |
| COBOL for OS/390 & VM 2.2 Programming Guide, "Avoiding problems with packed-decimal fields" | the representation "always allows for an odd number of digits"; nothing on what an even number does with it |
| RM/COBOL 12 Language Reference, COMPUTATIONAL-3 Usage, COMPUTATIONAL-6 Usage | the extra position "is not available for storage of a digit when the data item is used as a receiving field"; nothing on reading it |
| The same, Class Condition | COMP-3 is numeric "only if each character position, except the rightmost, contains two packed decimal digits", the rightmost a digit and a valid sign; COMP-6 "only if each character position contains two packed decimal digits" |
| Converting to RM/COBOL-85 (`cnvguide.pdf` of Liant, in the Wayback Machine), COMP-3 Data Items | only the sign |
| ANSI X3.23-1985, VI-47, USAGE, general rule 9; VI-70, 6.4.7 | each implementor specifies the representation of PACKED-DECIMAL; a reference to incompatible data is undefined, but for the class condition |

- **GnuCOBOL, measured with cobc 3.2:** the half byte is left out when the item is read, but for a key of SORT or MERGE, where it counts as one more digit, and for a comparison of two packed items, where it depends on their descriptions: left out for integers of up to 18 digits (all pairs of COMP-3, with and without a sign, and COMP-6 compared), counted with decimals in one of them, over 18 digits, between COMP-6 of the same odd number of digits and with ABS, MAX, MIN, MEAN or MEDIAN of a packed item. MOVE to another packed item with more integer digits, and ADD and SUBTRACT of an integer which let the amount grow, keep it or count with it, and so a valid `ADD` past the picture sets it.
- **Examples:** none in these books shows such an item with its result.
- **Searched on the web** in English, Japanese and Chinese for the half byte, its effect (another result, a comparison which fails) and the option names:
  - Yahoo! JAPAN answered. Brave answered until it limited the requests. Bing gave pages without any relation. Google and DuckDuckGo asked for a captcha, also from a headless browser, and Mojeek answered 403.
  - www.ibm.com/docs answered 403 (NUMCHECK, IGZ0279W, computational items); NUMCHECK was read in the PDF named above. IGZ0279W was not read.
  - Read without a value for it: Stack Overflow 43078191 (the compiler "has to generate code so that it can only contain a zero", an answer by a user, no source), 22812755, 52160061 and 73894328; simotime.com `datapk01.htm`; cobol.gr.jp `base029`; codehero.co on COMP-3; mainframemaster.com on COMP-6; stackmf.com on S0C7.
- Fujitsu, Hitachi, ACUCOBOL-GT and HPE NonStop have no rules to execute here. NonStop sets the unused half byte to zero; the books of the others name it nowhere.

<a id="blank-when-zero-with-sign"></a>

## BLANK WHEN ZERO with S in the standard of 1985

Can an item with `S` in its picture have the clause in COBOL 85? Not settled: the point `UDT072`.

In `reference/iso`:

- X3.23-1985, VI-22, asks for a numeric or numeric-edited picture and `USAGE DISPLAY`, and does not name `S`. VI-30 has no `S` among the symbols of a numeric-edited item.
- X3.23a-1989 and X3.23b-1993 have nothing on it.
- ISO/IEC FCD 1989:2001, p. 829, item 34: the standard "did not specify whether" it was valid, which "may have led to different behavior across implementations". It is forbidden from then on (13.16.8.2), by "an interpretation of the previous COBOL standard".

On the web, in English and Japanese:

- FIPS 21-1 (X3.23-1974, page 11-14) has the rule of 1985, without `S`.
- cobol.co.jp (`z052-blankwhenzerobun`) says that a signed item cannot have the clause, without a dialect or a source.
- ACUCOBOL-GT 9.2.5 (BKRFRFDATAS048) and isCOBOL 2020 R1 exclude `S` in rules of their own. COBOL85 V2.3 of BS2000 does not mention it.
- Of X/Open COBOL (`009680799`) only the contents are there. The VSI COBOL Reference was not reachable.
- The text of the interpretation was not found. DuckDuckGo, Startpage and Mojeek gave no results, Bing nothing on it. No browser was used.


<a id="picture-space-before-period"></a>

## A space between the last symbol of a PICTURE and the period of the entry

In `PIC 99, .`, does the comma belong to the picture? With IBM yes. With ISO from 2002 on and Hitachi it is not settled: the point `UDT076`. With the other dialects the comma is a separator.

- Enterprise COBOL 6.4 Language Reference, p. 794 (6.5, p. 814): "When the last symbol of a PICTURE character-string is a period or a comma, one or more spaces can precede the following separator period".
- ISO/IEC FCD 1989:2001 speaks against itself: 13.16.38, rule 8 (p. 321), wants the picture "followed immediately by the separator period"; its list of changes, item 101 (p. 837), says that "one or more spaces may precede the following separator period".
- The draft of 2009 has the rule. The FCD of 2010 adds "without an intervening separator space" (p. 341; 8.3.2, rule 8 d, p. 85).
- COBOL2002 拡張仕様編 (3021-3-605-60) has the functions of ISO/IEC 1989:2002 and does not tell it.
- The web: IBM lists the space as implemented (rlstdim); an unofficial copy of a later standard has "immediately (without an intervening separator space)". Neither settles it.


<a id="class-control-before-the-program"></a>

## Micro Focus: CLASS-CONTROL before the Identification Division

Can the paragraph, or another part of the Environment or Data Division, stand before the header of the program? No: it is refused.

- HRLHLHPDF101 (Enterprise Developer 2.1): the statements, entries, paragraphs and sections of a source unit "are grouped into four divisions that are sequenced in the following order", the Identification Division first.
- HRLHLHOOXT04 and HRLHLHCLANU911 (2.1): the names of CLASS-CONTROL hold "throughout the scope of the containing Environment Division", in the paragraph "of a source element".
- HRLHLHPDF102: a source unit which precedes or contains another one has an end marker, so the text before a program is no unit of its own either.
- All 159 places with the header `CLASS-CONTROL.` in the manuals of `reference/micro-focus` (Object COBOL 4.1 to Enterprise Developer 12.0, HTML and text) and in the class library source of Personal COBOL 1.1 (1996) were read by a script for the header before it: each one with a whole example has PROGRAM-ID or CLASS-ID before it, as `opexcl` (Server Express 2.0) and `dijadt` (Server Express 4.0 SP2) with PROGRAM-ID directly before it, without a header of the Environment Division. The rest are parts of examples without any header.
- Of the PDFs there, seven name the paragraph; none was found to show it before a program.

Where does the text go, if the header `ENVIRONMENT DIVISION` is left out? Behind PROGRAM-ID, as the vendor does it, though one page says otherwise.

- HRLHLHPDF201 (2.1): "the Environment Division header is optional only if it is the first division in the program", which it is not behind PROGRAM-ID.
- The examples of the vendor leave it out there, in 57 places which a script found: `SPECIAL-NAMES` directly behind PROGRAM-ID in 49 (`abk1742952287635`, `omh1742952288002` and `qxb1742952242451` of Enterprise Developer 12.0), `CLASS-CONTROL` in 4 (`opexcl` of Server Express 2.0, `dijadt`, `dijafc` and `opmfdi` of Server Express 4.0 SP2), `REPOSITORY` in 3 (`opinte`, `opmeth` there), `INPUT-OUTPUT SECTION` in one of the community pages.
- So the remedies of the messages leave it out as the text has it, and add no header.

<a id="tabs-in-a-source"></a>

## A tab in a source: which dialects make spaces of it

- **Spaces up to the next stop.**
  - ACUCOBOL-GT 8.1.3 Reference Manual, 2.2.1 and 2.2.2 (pp. 2-10, 2-11): "Tab characters are converted into spaces such that the "tab stops" are eight characters apart", for the ANSI and the terminal format.
  - RM/COBOL User's Guide 12, Source Files (p. 150; the same sentence in 7.5, 8.0, 9 and 12.20): "Embedded tab characters are expanded to one or more spaces, according to the default tab column position, which is every fourth column, starting with column 8 and ending with column 72, or according to the value of the TAB-STOPS keyword".
  - Hitachi COBOL2002 使用の手引 手引編 3021-3-602-50, 32.2.2 (p. 741; -30 and -40 alike): a tab is taken as spaces up to the next tab position; CBLTAB (p. 863) sets it, 1 to 72, 8 without it.
  - Micro Focus: SOURCETABSTOP (HRCDRHCDIRCE). GnuCOBOL: cobc 3.2, measured (`apps/cobaltite-cli/tests/gc_tabs.rs`).
- **The tab as a value.** NetCOBOL J2UL-2305-03Z0, A.2.58 TAB (p. 583): TAB(8) or TAB(4) tells the columns, "a tab as a value is the tab value itself".
- **Nothing found**, by the words tab, tabs, tab character, tab stop, horizontal tab and タブ:
  - IBM: Language Reference 6.4 and 6.5 and Programming Guide 6.5 of Enterprise COBOL (only the code of the character in tables), COBOL for Linux on x86 1.2, COBOL/400 V3R0M5, ILE COBOL 6.1, 7.3 and 7.5.
  - The standards: X3.23-1985 (FIPS 21-2), X3.23a-1989, X3.23b-1993, the drafts of 2001, 2009 and 2010 and the samples of 2014 and 2023.
  - HPE COBOL for TNS/E and TNS/X.

## Hitachi: the sign of a result cut to zero

The section on `-MinusZero` of COBOL2002 使用の手引 手引編 (3021-3-602-50, pp. 837 and 838) gives -0 for `COMPUTE A = B - 0.1` with B = 0 and adds that the result is not always -0 (演算結果が必ず-0になるとは限りません). No page tells on what that depends, so it is the point `URR071`.

- **The same example and note** in four other editions: 3021-3-602-20, 3021-3-600-40, 3021-3-601-50 and 3020-3-D61-40. COBOL85 has the option as `-Dz` (3021-3-600-30).
- **Certain in these pages:** a `MOVE` keeps the sign (example 2); with `-MinusZero` each result is +0; as a number -0 is 0, and only the bytes and `DISPLAY` show it.
- **Searched without a result:** the whole text of 3021-3-602-50, 3021-3-605-60 and 3020-3-D45-Q0 for 負の符号を持つゼロ, ゼロの符号 and -0; the pages on the differences from VOS3 COBOL85 (3021-3-605-40, 3020-3-D45-Q0).
- **On the web**, in Japanese, English and Chinese (負のゼロ, マイナスゼロ, `-MinusZero`, `-Dz`, COMPUTE; Qiita, teratail, OKWAVE, 知恵袋, Hatena, Zenn, GitHub): only the manuals of Hitachi, and results about other compilers. comp.lang.cobol to 2013 has nothing on it.

<a id="ibm-iso-return-rest-of-area"></a>

## IBM and ISO:1985: the record area after RETURN of an SD with several record lengths

Question: what do the bytes of an `SD` record area hold beyond the record which `RETURN` gives, and what does `RETURN INTO` send when the record is shorter than the area? Also, does `HOSTFD` of Micro Focus change a `SORT` file?

Result: IBM (Enterprise COBOL 6.5 Language Reference, SC27-8713-04, p. 444; 6.4 Language Reference p. 444 has the same words) and the COBOL 85 standard (ANSI X3.23-1985, RETURN general rule 1, XI-14) call the bytes beyond the current record undefined at the completion of `RETURN`. No page tells what they hold; they are refused where used for IBM and ISO:1985. Micro Focus HRLHLHPDFB04 general rule 1 has the same sentence, but `run.files.rest-of-area = "spaces"` keeps spaces per D1(a), and HRCDRHCDIR8S (Enterprise Developer 10.0 ja) says "HOSTFD を指定しても、EXTERNAL または SORT ファイルへの影響はありません". GnuCOBOL cobc 3.2 sends the whole area (`    12  ` for the W4 program of FILES-1332), measured.

- **IBM `INTO` (p. 444):** with one record description, or when all records and the `INTO` item are alphanumeric, it is as without `INTO` and then a `MOVE`; size by the RECORD clause; a group move with `RECORD IS VARYING`. With several descriptions not all alphanumeric: **rule 1**, variable-length records use a group move of the current record's characters; **rule 2**, fixed-length records use a `MOVE` with the record description of the largest number of positions as sending field, the first under `file-name-1` on a tie. Fixed-length records are those whose 01 lengths are all the same (RECORD clause, p. 191); with the RECORD clause omitted, `RECORDING MODE V` holds when the 01 lengths are not all equal or one has `OCCURS DEPENDING ON` (p. 195). The diagnostic `W2` (`SD` with `R PIC 9(9) COMP` and `K` with `K1 PIC XX`, no RECORD clause) is therefore variable-length: rule 1 sends the two bytes `56` (`FILES-1571`, `FILES-1572`); two 01s of the same size are fixed: rule 2 sends the first on a tie (`FILES-1573`).
- **X3.23-1985 (COBOL 85):** RETURN general rule 1, XI-14: "The contents of any data items which lie beyond the range of the current data record are undefined at the completion of the execution of the RETURN statement." General rule 6b, XI-15: `INTO` is `MOVE`, size of the current record by the RECORD clause, group move for `RECORD IS VARYING`; general rule 5, XI-15: `INTO` only with one record description or if all record-names and the item describe a group or elementary alphanumeric item (W2's numeric `R` and numeric receiver fail this). RECORD clause 3.8.4 rules 11 and 12 (VII-30, VII-31): after a successful RETURN the data-name indicates the number of positions of the record just returned, and the characters which participate in the implicit MOVE are that size. 2.1.4 (II-3): format 1 selects fixed length regardless of the descriptions; without a RECORD clause or with a range, fixed or variable is implementor-defined. There is no rule like IBM p. 444 rule 2 (no largest/first-description rule): the analogue is rule 6b for `RECORD VARYING` plus rule 12. The Undefined Language Element List item 22 (XVII-98) cites only at-end rule 2, no item cites rule 1. READ rules 7 and 8 (VII-45, VII-46) use the same words as RETURN rules 5 and 6b. SORT/MERGE space-fill a shorter record only into a fixed-length GIVING file (XI-20 rule 13; XI-11 rule 12), not RETURN INTO.
- **Micro Focus:** HRLHLHPDFB04 general rule 1 has the same RETURN sentence (2.3 Update 2 ja: "RETURN文の実行が終了した時点でその内容は、どうなっているかわからない"); syntax rule 3: "The INTO phrase must not be used when the input file contains logical records of various sizes as indicated by their record descriptions" (2.3 Update 2 ja the same); the INTO rule gives the size by the RECORD clause and a group move with `RECORD VARYING`. HRLHLHPDFC04 (`SORT`) and HRLHLHPDFA01 (`MERGE`) space-fill records of one length. HRCDRHCDIR8S (ED 10.0 ja): "HOSTFD を指定しても、EXTERNAL または SORT ファイルへの影響はありません" (no effect on EXTERNAL or SORT files); `ir/src/hostfd.rs:35`, `design/unknown-contents.md` ("HOSTFD"). So MF, with or without HOSTFD, stays spaces (D1(a)); UFI041 is a point for READ only (HRLHLHPDFB02, HRLHLHPDFB03).
- **Measured with cobc 3.2:** `SD` `RECORD VARYING FROM 2 TO 4` with `R` (group `XX XX`) and `K PIC XX`, `RELEASE K` (`12`), `RETURN S INTO T` with `T PIC X(8) JUSTIFIED RIGHT`: `    12  ` (whole area), not `      12`; with the cobaltite binary of the study the same `    12  `. So `files.return-rest-of-area = "none"` for GC, and slice 1 of the RETURN length excludes GnuCOBOL.
- **No page contradicts** these sentences. The RETURN marks for IBM and ISO:1985 rest on the undefined sentence; what the bytes hold is not told by any page, so the use is refused (policy 2026-12-22; [ibm-rest-of-area](#ibm-rest-of-area)).

## IBM: SORT and MERGE of a file whose records are shorter than the one record of the SD

Question: what do the bytes hold behind a shorter record of `USING` which `SORT` or `MERGE` releases to an `SD` with records of one length, and what `RETURN` then gives.

Result: no page of Enterprise COBOL tells it. The standard which it supports does: the record "is space filled on the right ... when that record is released". One other compiler of IBM has the same. No page contradicts.

- X3.23-1985: XI-17, `SORT`, general rule 1; XI-20, rule 13 (`GIVING`); `MERGE`, general rule 2 and rule 12.
- Micro Focus, the same sentences: HRLHLHPDFC04, HRLHLHPDFA01 (ED 2.1 en).
- ILE COBOL for IBM i, Programmer's Guide 7.5 and the page "Sorting variable length records" of IBM i 7.6: "Sort records will be padded with blanks when: The minimum record length of the input file record is less than the minimum record length of the sort file record".
- Enterprise COBOL 6.5 Language Reference: pp. 411 and 466, the input records "must not be greater than the largest record"; p. 444, undefined contents beyond the current record, of an `SD` with several record descriptions; p. 805, ISO 1989:1985.
- Read without a result, for the words pad, fill, shorter, fewer and blank near `SORT`, `MERGE` and `RELEASE`: Enterprise COBOL 6.5 Language Reference, Programming, Migration and Customization Guide; 4.2 Language Reference and Programming Guide; COBOL for OS/390 & VM 2.2 Language Reference and Programming Guide; COBOL for VSE/ESA 1.1, OS/VS COBOL 2.4, DOS Full ANS COBOL; COBOL for Linux 1.2 Language Reference and Programming Guide.
- On the web, read without a result: `SORT` of Enterprise COBOL 6.3, `SORT` and `MERGE` of COBOL for AIX 5.1, the pages on sorting of COBOL for Linux 1.1 and 1.2 and of Enterprise COBOL 6.3 and 6.4 (ibm.com/docs, English, Japanese and Chinese).
- Searched in English, Japanese and Chinese: Yahoo! JAPAN answered; Google, Bing and DuckDuckGo gave no list of results. Two pages of ibmmainframes.com (about52711, about38465) did not open.
- Examples: none shows a short record in a sort file of one length.

<a id="mf-exec-text-name"></a>

## Micro Focus: EXEC(UTE) of a text-name and the text-data-buffer (2026-12-31)

Question: what text and bytes does `CALL "text-name" USING text-data-buffer` pass for Format 2 of the Micro Focus `EXEC(UTE)` statement: does "space compressed" change spaces inside literals, where does the buffer end and how long is it, are comment lines, in-line comments and continuation lines in it, and is its case the case written in the source?

Result: the manuals state only the general rule and give no answer to these four points. No page defines "space compressed", states the buffer's length, end, terminator or padding, says which source-format constructs enter the buffer, or says whether the buffer is upper-cased as an ordinary COBOL word. The related rules below bound the candidates but do not settle them.

- The statement: HRLHLHPDF905 (Enterprise Developer 2.1 en; 7.0 en; 11.0 ja; Visual COBOL 12.0 en `yaj1742953052595` and `LFFtkrwV9gXxE1aWBaA70w`; the same page in Object COBOL 4.1 `lrpdf9`, Server Express 1.0 to 5.1 `lrpdf9`/`lhpdf905`, Net Express 3.0 to 5.1, Mainframe Express 2.5 SP1 and 3.0, Reuze 6.0d, HP MPE/iX 5.0 `language-reference-54`). Syntax rule: "Text-data can be any textual data not containing the string END-EXEC". General rule for Format 2: "The statement is compiled as a CALL "text-name" USING text-data-buffer statement ... where text-data-buffer contains all the text-data from the EXEC statement (space compressed) for further parsing by the called program text-name." "the called subprogram (text-name) is passed a text string which includes the entire COBOL statement beginning with the EXEC(UTE) verb and ending with the END-EXEC phrase". "If an identifier-name is included in text-data, then it is the name of the identifier, not the value of the data in the identifier, that is passed to the subprogram." Format 2 diagram `HRLHLHPDF906IMG` (alt text in Visual COBOL 12.0): `{EXEC or EXECUTE} text-name text-data END-EXEC`. The Japanese editions add nothing ("空白は圧縮される"). Older editions and Enterprise Developer 2.1 add the `NOSQL` sentence for `EXEC SQL`, which Visual COBOL 12.0 drops; it does not touch Format 2.
- Separators (HRLHLHCLANU904; Visual COBOL 12.0 `vtv1742953018188`, `7Mj2Z9pmWLil38sFUrdWFA`): "The punctuation character space is a separator. Wherever a space is used as a separator or as part of a separator, more than one space can be used." "The separator space can optionally immediately follow any separator except the opening quotation mark. In this case, a following space is considered as part of the nonnumeric literal and not as a separator." "The rules established for the formation of separators do not apply to the characters which comprise the contents of nonnumeric literals, comment-entries, or comment lines."
- Nonnumeric literals (HRLHLHCLANU014F001; Visual COBOL 12.0 `9eJP57rIgxR2Uz62rlNXLA`): "The value of a nonnumeric literal in the run-time element is the string of characters itself, except: The delimiting quotation marks are excluded, and Each embedded pair of contiguous delimiter characters represents a single character." "All other punctuation characters are part of the value of the nonnumeric literal rather than separators".
- Case of words and directives: Character Set (HRLHLHCLANU002; Visual COBOL 12.0 `bfCEIbMeBlRdn~cHqYEaoQ`): "except when used in nonnumeric literals and except for some picture symbols, each lower-case letter is equivalent to the corresponding upper-case letter". COBOL Words (HRLHLHCLANU005; Visual COBOL 12.0 `axk1742953018357`): "Each lower-case letter is considered to be equivalent to its corresponding upper-case letter." `CASE` directive (Visual COBOL 12.0 `psk1742953135620_2`; Enterprise Developer `HRCDRHCDIR0W`/`HRCDRHCDIR1R`): "Prevents external symbols (such as Program-ID and names of called programs) being converted to upper case", "NOCASE folds external symbols to upper case"; it names no source text or text-data. `PRESERVECASE` (Visual COBOL 12.0 `wto1742952208487_2`): "Ensures that COBOL items declared in the current program retain their case and are not converted to uppercase as is usual in COBOL."
- Comment lines (HRLHLHCPRO01U989; Visual COBOL 12.0 `myr1742953033678`): "The asterisk and the characters in area A and area B will be produced on the listing but serve as documentation only." In-line comments (HRLHLHCPRO01U990; Visual COBOL 12.0 `rsq1742953033743`): "For the purpose of evaluating library text, pseudo-text and source text, an in-line comment has the value of a single space character." "An in-line comment cannot be continued onto another line."
- Continuation of lines (HRLHLHCPRO01U070; Visual COBOL 12.0 `kdj1742953017787`): a hyphen in the indicator area makes the first nonblank character of area B "the successor of the last nonblank character of the preceding line excluding intervening comment or blank lines without any intervening space"; in a nonnumeric literal "the continuation starts with the character immediately after that quotation mark. All spaces at the end of the continued line are considered part of the literal"; without a hyphen "it is assumed that the last character in the preceding line is followed by a space". Free format (HRLHLHINTR01U008): "There are no continuation lines", no fixed right margin, line limit 250 single-byte or 125 double-byte characters.
- Reference format (HRLHLHCPRO01U066; Visual COBOL 12.0 `deEjnllqSlkLhyqbDEEtGg`): positions 73 to 80 "are ignored by your COBOL system"; sequence number area 1-6; indicator area 7; "The program text area consists of both area A and area B"; "The rules for spacing given in the discussion of the reference format take precedence over all other rules for spacing" (HRLHLHCPRO01U065; Visual COBOL 12.0 `sfz1742953024019`). Blank lines (HRLHLHCPRO01U981): "A blank line can appear anywhere in the source text."
- The called side (CALL statement, HRLHLHPDF804; Visual COBOL 12.0 `klp1765795382041`, same rule numbered literal-3 and literal-4): "If the BY REFERENCE literal-2 phrase is specified or implied then the object program processes literal-2 as described for literal-3" (BY CONTENT), and "If literal-3 is specified, then the implied data description of the additional item is equivalent to an alphanumeric data item with the same size as literal-3 and with its contents set to the value of literal-3". This gives the size and copy rule for a literal argument, but no page says that `text-data-buffer` is a literal of that kind.
- Nearby "compressed" statements are about other preprocessors and do not define the term: COBES0101 (Visual COBOL 9.0 `ybo1743705315406`, Enterprise Developer 10.0 `tyg1743377760957`, Visual COBOL 12.0 `ohg1742952529724`) says the SQL preprocessor "gets passed a compressed version of the SQL statement rather than the original source, which might have comments included as well as leading and trailing blanks"; COBDB0101 (Visual COBOL 12.0 `nev1742952506591`) says the same and advises removing comments and leading/trailing blanks; COBEC0015 (Enterprise Developer 11.0 ja, English page not in `reference/micro-focus`) says a CICS options argument exceeds 1024 characters "all blanks compressed to minimum required".
- Examples read, none shows Format 2: all 76 COBOL sample files of Personal COBOL 1.1; the preprocessor user-exit example `exec abc / do something useful / end-exec` (Object COBOL 4.1 `prprep.htm` 17.3.2.1; Server Express 2.0 and 4.0 SP2 `prprep`, MPE/iX `system-reference-1-74.htm`) is a user preprocessor, not Format 2; no guide, release note or error message shows a caller and a callee of Format 2.

Searched without result (2026-12-31):

- All manuals of `reference/micro-focus` (137 directories; HTML, HTM, TXT, 76 COBOL samples, 50 PDFs extracted with `pdftotext`): the exact phrases `space compressed`, `text-data-buffer`, `space-compressed`, `space compression`, `blank compression`, `compressed version`, Japanese `空白は圧縮`, `空白圧縮`, `空白は圧縮される`, `圧縮`, Chinese words; `EXEC(UTE)` and `END-EXEC` across all pages (3514 pages have `END-EXEC`, almost all SQL, CICS, DLI, HTML or error messages); `text-name` near `EXEC`; non-SQL `EXEC <word>` forms. `space compressed` appears only in the `EXEC(UTE)` pages listed above; no other page defines it or adds to it. Older manuals COBOL 3.2 (DG/UX and Sun), COBOL 4.0.5, Level II COBOL (1984, 1985), Personal COBOL 1.1, Server Express RDO 1.0 and Object COBOL 4.1.10 have no Format 2 page. No example program in `community/` or `web/` shows the statement.
- Web, English, Japanese and Chinese: WebSearch queries `"space compressed" COBOL EXEC`, `Micro Focus COBOL "EXEC(UTE)" "text-data-buffer" "space compressed"`, `"text-data-buffer" COBOL`, `"EXEC(UTE)" "text-name" COBOL`, `"EXEC(UTE)" "space compressed"`, `"Format 2" "EXEC(UTE)" COBOL`, `"空白は圧縮される" EXEC COBOL`, `"EXEC(UTE)" 文 "text-data-buffer"`, `"EXEC(UTE)" COBOL "text-data-buffer" 空白 压缩`, and queries for examples, forums (`comp.lang.cobol`, `narkive`, Stack Overflow, Rocket community, GitHub); every result was the same Micro Focus/Rocket `EXEC(UTE)` page or unrelated; no question, article, run log or sample program giving the buffer's contents or behaviour. A `3kranger.com` HP 3000 mirror of the same page could not be opened (certificate mismatch); its text is the same `language-reference-54` already in `reference/micro-focus`.
- Engines and browser: Playwright MCP server failed to connect (`ENOENT`, no cached browser); a headless Chromium was installed in the scratch area and queried DuckDuckGo, Google, Bing and Yahoo! JAPAN: Google returned a bot check, DuckDuckGo a challenge, Bing no result links and Yahoo! JAPAN only unrelated hits for these phrases. `curl` to Google, DuckDuckGo, Bing RSS, Mojeek, Marginalia and Brave gave no usable result list; WebFetch of Yahoo! JAPAN answered but found only vendor pages or unrelated ones. No captcha was bypassed.
- The related rules quoted above (separators, literals, comments, continuation, reference format, case directives, CALL) are the only local evidence bearing on the four points; none of them names the `text-data-buffer`.

<a id="mf-sync-pointer-size"></a>

## Micro Focus: the size of USAGE EVENT-POINTER, MONITOR-POINTER, MUTEX-POINTER and SEMAPHORE-POINTER items

No page gives the number of bytes of an item with `USAGE EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER` or `SEMAPHORE-POINTER`. The pages on their library routines describe the parameters of those routines as `cblt-pointer` of `usage pointer`; they do not state the storage size of the COBOL data items themselves. THREAD-POINTER is as long as an address: the examples pass a THREAD-POINTER item BY VALUE where the library page has a `cblt-pointer` (`HRCLRHCALL4N`, ED 7.0 en, `thread-id`; `mtwrit` of Server Express 4.0 SP2).

Searched:

- `reference/micro-focus/enterprise-developer-7.0-en`, the library pages `HRCLRHCALL1W`, `1X`, `1Y`, `1Z`, `20` (events), `36`, `37`, `38`, `39` (mutexes), `46`, `47`, `48`, `49` (semaphores), `2U` to `35` (monitors), `4I` to `51` (threads): every handle is `cblt-pointer` / `usage pointer`; no page gives the size of an item of one of the four usages.
- The Language Reference pages of Enterprise Developer 2.1 en and of the later editions here which hold the same page IDs: `HRLHLHPDF40Q` (USAGE), `HRLHLHPDF402` (data description), `HRLHLHPDF303` and `HRLHLHPDF307` (sections), `HRLHLHPDF304` (thread-local section), `HRLHLHPDFC03` (SET formats 10 to 17), `HRLHLHPDFC05` (START format 3), `HRLHLHPDFC0D` (WAIT formats 1 and 2), `HRLHLHPDFA07` (OPEN format 3). They name the usages and the statements, and give no size.
- All HTML books in `reference/micro-focus` for the four usage names together with a byte size or `サイズ`: only the USAGE clause, the data description rules and the SET, START, WAIT and OPEN page names; no size. The same pages on amc.rocketsoftware.co.jp (`SE51/lhpdf40r.htm`, `VC80/VS2017/HRLHLHPDF40Q.html`) and the Server Express 2.0, 2.2 and 4.0 SP2 books have no size either.
- Examples read: `mtsync.htm` of Server Express 4.0 SP2 (`01 table-mutex usage mutex-pointer.` with `open`, `set ... to on`, `close`; no size); `mtwrit.htm` of Server Express 4.0 SP2 (`01 sub-handle usage thread-pointer.` passed `by value` to `CBL_THREAD_IDDATA_GET`; no size for the sync pointers); the whitepaper "COBOL によるマルチスレッドアプリケーション" of Visual COBOL (thread-pointer items with `START`/`WAIT`; no size).
- Web, in English and Japanese, on Yahoo! JAPAN (Bing gave unrelated pages, DuckDuckGo asked for a captcha): queries with `EVENT-POINTER`, `MUTEX-POINTER`, `MONITOR-POINTER`, `SEMAPHORE-POINTER` and `USAGE`, `size`, `bytes`, `サイズ`, `バイト`, and `site:community.rocketsoftware.com`, `site:docs.rocketsoftware.com`: only the manual pages named above, and a Rocket community thread, "A simple example of multi-threading in COBOL" (2189), whose program declares `01 ws-scr-mutex mutex-pointer external.` and passes no size. Nothing gives a size.

<a id="approximate-functions-digits"></a>

## Micro Focus: the digits of an approximate numeric function (UAR012)

Question: how many of the 39 digits of SQRT, LOG, VARIANCE, ANNUITY and the other approximate functions are right, and which numbers does RANDOM give? No page tells either; the representation and the register are told.

- **The representation pages**: `pzm1742953020927` (Visual COBOL 12.0, English) and `HRLHLHCLANU038` (Enterprise Developer 2.1, English): "Otherwise, as `PIC SV9(39)ES9(4)`" for every integer or numeric function which is not trigonometric and has no COMP-2 argument.
- **The register**: `zqh1742953045959` and `HRLHLPDF603S005`: each intermediate result is truncated to 40 digits.
- **The function pages**: `qah1742952186436` (SQRT), `ylg1742952184056` (LOG), `rdz1742952184136` (LOG10), `usa1742952182536` (EXP), `ldy1742952188172` (EXP10), `qyt1742952186537` (VARIANCE), `mks1742952180891` (STANDARD-DEVIATION), `jse1742952185620` (ANNUITY) and `hkx1742952185720` (RANDOM) tell no digits; `smh1742952184402`, `fzh1742952184503` and `alv1742952184588` (MEAN, MEDIAN, MIDRANGE) define those three; only E and PI have their 18 decimals (`xjn1742952182451`, `jaz1742952185536`).
- **Tried without a result**: a grep of `SV9(39)` in the books of `reference/micro-focus` (only the representation pages and numeric literals), and the examples of the function pages, none of which prints the digits of SQRT or MEAN.
- **On the web**, in English, Japanese and Chinese: Yahoo! JAPAN in the three languages; DuckDuckGo gave 403; Bing had no readable hits; WebSearch with community.rocketsoftware.com alone; Wayback gave 429; microfocus.com gave 403; Google was not tried.

## OpenESQL: SELECT INTO host tables, more rows than the elements (`USQ085`) and fewer (`USQ086`) (2026-12-31)

`USQ085` is settled by the pages; `USQ086` stays a point whose `unguaranteed` value is 0 and 00000. The reading of `USQ085` joins the pages; it is a reading, stated here, and not a sentence of one page.

- **Pages read** (`reference/micro-focus`): SELECT INTO `ahi1742952516498` (Visual COBOL 11.0 en and 12.0 en, without a DIALECT=MAINFRAME row; Enterprise Developer 11.0 en and 12.0 en, with that row); `HRDBRHESQL0T` (Visual COBOL 11.0 ja, without that row; Enterprise Developer 11.0 ja, with it); Host Arrays `lld1742952467952` (Visual COBOL 12.0 en); The SQLCA Data Structure `iaf1742952518103` (Visual COBOL 12.0 en); CHECKSINGLETON `HRDBRHSQLO0B` and ANSI92ENTRY `HRDBRHSQLO05` (Enterprise Developer 11.0 ja); FETCH `HRDBRHESQL0I` (Visual COBOL 11.0 ja); SQLCODE Values `hqm1742952528237` and SQLSTATE `fne1742952527671` (VCM 12.0 en); `dbhost.htm` of Server Express 4.0 SP2 and 5.1 WrapPack 2.
- **What the pages say**: "The array will be populated up to either the maximum size of the array, the value of host_integer or the number of rows returned, whichever is the smallest." "If SELECT INTO returns more rows from the database than the statement in the application is able to accept, OpenESQL returns the following for each of the specified directives": CHECKSINGLETON -811, 21000, SQLWARN4 W; NOCHECKSINGLETON 0, 00000, space; DIALECT=MAINFRAME -811, 21000, W; ANSI92ENTRY -1, 21000, W; with none: +1, 21000, W (`ahi1742952516498`, the table with the DIALECT=MAINFRAME row in Enterprise Developer 11.0/12.0 en, without it in Visual COBOL 11.0/12.0 en). Host Arrays: "If the number of rows available is more than the number of rows defined in an array, a SELECT statement returns the number of rows defined in the array, and an SQLCODE message is issued to indicate that the additional rows could not be returned" (`lld1742952467952`). `dbhost.htm`: the array example with `display sqlerrd(3)`, "If the SELECT statement could return more than 25 rows, then 25 rows will be returned and SQLCODE will be set to indicate that more rows are available but could not be returned." `iaf1742952518103`: "SQLERRD(3) The number of rows affected." `HRDBRHSQLO05`: ANSI92ENTRY gives -1, 21000 and SQLWARN4 W only when neither CHECKSINGLETON nor NOCHECKSINGLETON is specified.
- **Reading of `USQ085`**: the directive table does not name arrays, but its sentence says "the statement in the application is able to accept", and the sentences before and after it, with `lld1742952467952` and `dbhost.htm`, say that an array gets its own number of rows (the smaller of its size and `FOR`) and an SQLCODE message when there are more. So n = the smaller of the table size and `FOR`; rows = n give 0, 00000, no warning; rows > n give the first n rows in the tables, the row of the directive table, and SQLERRD(3) = n ("the number of rows affected"). Examples read: the singleton SELECT of `ahi1742952516498`; the host-array example and the directive table of `HRDBRHESQL0T` and `HRDBRHSQLO0B`/`HRDBRHSQLO05`; the 25-row example of `dbhost.htm`. The `DIALECT=MAINFRAME` row (Enterprise Developer 11.0/12.0 en `ahi1742952516498`, Enterprise Developer 11.0 ja `HRDBRHESQL0T`) is not reached: `SQL(DIALECT=...)` is refused when the program is lowered, as an option which OpenESQL does not have (`HRDBRHSQLO03`). `WITH ... SELECT ... INTO` host tables is taken by the lowering (`withSelectStatement`) and has the same rule.
- **`USQ086`, searched without result**: no page gives the SQLCODE of a SELECT INTO host tables which finds some rows fewer than the elements: all pages above; `HRDBRHESQL0I` (100 when "there are no more rows to fetch"); the SQLCODE list `hqm1742952528237` (+100 for no row only); `dbhost.htm` of Server Express 4.0 SP2 and 5.1 WrapPack 2; every page of Visual COBOL 11.0 (ja) with ホスト配列 and of 12.0 (en) with "host array" already searched in 2026-12-25.
- **The web**: 2026-12-30: threads of community.rocketsoftware.com chosen by title from its sitemap (478 threads fetched; the site refused with 403 after bursts of 5 requests and after about 10 slow ones); for the host-table points USQ086, USQ087 and USQ089, thread 13632 has the code of the OpenESQL Assistant, which takes rows only while SQLSTATE is below 02000; no run and no vendor text gives the SQLCODE of a shorter batch. 2026-12-25: Yahoo! JAPAN in English and Japanese for OpenESQL host arrays and SELECT INTO; copies of the pages and no result for a shorter count.
- **The web, 2026-12-31, with a real browser**: the Playwright tools did not connect (server failed: `ENOENT cmd`); headless Firefox 162.0.2 (`/opt/firefox/firefox --headless --no-remote --screenshot`, its own profile) searched with queries in English, Japanese and Chinese, and the result pages were read as screenshots:
  - Bing, English, `OpenESQL SELECT INTO host array fewer rows SQLCODE`: 392,000 results; the pages found were Oracle SQL-02112 "SELECT INTO returns too many rows" (select_error=no), Oracle "Using Host Arrays", a Stack Overflow question on a select into an array, the microfocus.com Host Arrays page (the same sentence as `dbhost.htm`) and IBM; none gives the SQLCODE of a shorter batch.
  - Yahoo! JAPAN, Japanese, `OpenESQL SELECT INTO ホスト表 SQLCODE`: about 330 results; Oracle Help Center 7. ホスト表, AMC Micro Focus `dbhost` ホスト変数, r-jc.jp SQLCODE 一覧, IBM SELECT INTO of Db2, PostgreSQL ホスト変数の使用, and the AMC OpenESQL SELECT INTO page with the directive table; none gives the SQLCODE of a shorter batch.
  - Yahoo! JAPAN, Chinese, `OpenESQL SELECT INTO 宿主表 SQLCODE`: one result, IBM Db2 for z/OS SQLCODE +100; nothing of OpenESQL.
  - Bing, Chinese, `OpenESQL SELECT INTO 宿主表 SQLCODE`: 34,300 results; chapters 7 and 8 of the Micro Focus OpenESQL manuals and the AMC OpenESQL/manual pages; none gives the SQLCODE of a shorter batch.
  - Google, English, `OpenESQL SELECT INTO host array SQLCODE`: no page within 60 seconds (timed out); DuckDuckGo, the same query: a challenge/blank page, no result.

<a id="mf-external-floating-point"></a>

## Micro Focus external floating-point items: what no page tells

Searched 2026-12-31 for: the digits and exponent of zero (and negative zero); whether the last digit is cut or rounded and whether the "equivalent internal floating-point value" of a MOVE is COMP-1 or COMP-2; exponent beyond ±99, overflow and underflow; invalid bytes read into the item; arithmetic, comparison, 88 test, SEARCH and ACCEPT precision; MOVE between external float and alphanumeric or edited items (the MOVE table has one column "Numeric-Edited External/Internal Floating Point" with Alphanumeric -> Yes/4b); INITIALIZE of external float; an actual comma as decimal point; the literal form of VALUE. No Micro Focus page found tells any of them.

- **Micro Focus manuals, local, text search**: all English HTML of `reference/micro-focus` for "external floating", with its sentences read for round, truncate, zero, overflow, underflow, exponent, digit, convert, internal floating, invalid, INITIALIZE, VALUE, comma; the Net Express 3.0, 4.0 and 5.0 Japanese Language Reference PDFs and the Japanese Enterprise Developer 10.0 and 11.0 `GUID-D30D5ACA` page (Appendix C, format conversion); the Visual COBOL 10.0 to 12.0 English/Japanese pages; Server Express 4.0 SP2 to 5.1 WrapPack 2; Object COBOL 4.1, including `prwrit.htm` 1.3.3; HP COBOL for MPE/iX 5.0 `language-reference-55.htm` (INITIALIZE). The rules are the same as HRLHLHPDF40G, 40R, 40A02, CLANU036, 90C, C04, A01, 60H, 60I, C01, 801, 80D, 45F005, 40M, 40Q and C0G (Enterprise Developer 2.1 en).
- **Clause and operand pages found through "external or internal floating"**: HRLHLHPDF40B "The JUSTIFIED clause cannot be specified for external or internal floating-point data items"; HRLHLHPDF40F "The OCCURS clause can be specified for external or internal floating-point data items"; HRLHLHPDF40K "An external or internal floating-point data item can be the subject or object of a REDEFINES clause". HRLHLHPDF802 (ADD), HRLHLHPDFC08 (SUBTRACT), HRLHLHPDFA03 (MULTIPLY), HRLHLHPDF80E (DIVIDE), HRLHLHPDFB01 (PERFORM) and HRLHLHPDF903 (EVALUATE) (`[OSVS][VSC2][MF]`): "Floating-point data items and literals can be used anywhere a numeric data item or literal can be specified", not where an integer is required. These allow floating-point items as numeric operands; no page tells how an external float takes part in arithmetic or a comparison (precision, conversion to internal floating), so that remains among the cases no page tells.
- **Other statements on external floating in Micro Focus pages**: Object COBOL 4.1 `prwrit.htm` 1.3.3: "The exponent for an external floating-point data item cannot be more than two digits long"; ACCEPT/DISPLAY transfer through an implicit external float. Appendix C (`GUID-D30D5ACA`, Visual COBOL 10.0/11.0, Enterprise Developer 10.0/11.0 ja; HRLHLHPDFC0G of Enterprise Developer 2.1 en) for JSON GENERATE: external float is not converted except for Unicode; converted as if moved to another external float with the same precision and scale, `-` sign for the mantissa, actual `.`, `+` sign for the exponent (example `-9(4)V9(2)E-99` as `-9(4).9(2)E+99`).
- **Messages manuals**: Visual COBOL and Enterprise Developer Messages 11.0 and 12.0 (local `vcedmessages-12.0-en/toc.json`; docs-be bundle `vcedmessages_rg_110`, `vcedmessages_rg_120` page API) list error messages whose bodies are empty except the title: COBCH0635 "VALUE specified for external floating point data item", COBCH0636 "Level 88 defined on external floating point data item...", COBCH0638 "Floating point data illegal in DIVIDE with REMAINDER clause...", COBCH0640 "Floating point data item used in SEARCH ALL statement...", COBCH0645 "Floating-point value out of range", COBCH0690 "Illegal use of floating-point literal", COBCH1958 "An external floating point item is not allowed in the SCREEN SECTION with USING or TO" (only COBCH1958 has a body). COBCH0635 and COBCH0636 conflict with HRLHLHPDF40R's `[MF]` lines that VALUE and level 88 may be used; the titles do not name the dialect.
- **Examples**: no vendor example program with an external floating-point item was found in `reference/micro-focus` (source files and manuals read for the picture forms); the manuals show only the PICTURE strings and two MOVE results (HRLHLHPDFA02 and 40G figures).
- **Web, Yahoo! JAPAN** (English, Japanese and Chinese): "external floating-point" Micro Focus COBOL rounding; "external floating-point" COBOL overflow exponent; "external floating-point" COBOL initial value zero; "external floating-point" COBOL compare arithmetic; "external floating-point" COBOL MOVE alphanumeric; Micro Focus COBOL "external floating-point" VALUE; site:docs.rocketsoftware.com "external floating-point"; site:community.rocketsoftware.com "external floating-point"; Micro Focus COBOL 外部浮動小数点 丸め; Micro Focus COBOL 外部浮動小数点 オーバーフロー 指数; COBOL 外部浮動小数点 初期値 ゼロ; COBOL 外部浮動小数点 VALUE 指定; Micro Focus COBOL 外部浮点数 舍入 溢出; COBOL 外部浮点数 初始值 零. Hits were the known Micro Focus page `lhclan.htm` of REUZE 6.0d, the pages of IBM, Fujitsu, Hitachi and TIBCO, the COBOL Consortium pages, and the two messages COBCH0635 and COBCH1958; none tells a case above.
- **Engines and sites without result**: Google answered an HTTP 429/JavaScript page; DuckDuckGo a captcha or empty page (not bypassed); Bing returned unrelated dictionary pages; docs.rocketsoftware.com reader pages returned only the viewer shell (JavaScript); its search API answered one GET for "external floating-point" (NATIVE-FLOATING-POINT page) and empty afterwards; POST with `q` returned unrelated documents; community.rocketsoftware.com no hit.
- **Result**: the list above (zero; last digit/internal type; exponent beyond ±99, overflow, underflow; invalid bytes; how arithmetic, comparison, 88 test, SEARCH and ACCEPT take an external float; elementary MOVE to/from alphanumeric or edited; INITIALIZE; comma point; VALUE literal form) is settled by no page. Arithmetic pages allow floating-point items as numeric operands, but tell no precision or conversion. Under the policy these cases are refused (default `refuse`). No Micro Focus compiler was run or compared.

<a id="mf-copy-of-object-with-open-file"></a>

## Micro Focus: the copy of an object whose file is open

Question: `copy` or `basicCopy` of an object with an open file in its OBJECT paragraph: does the copy share the file connector, or has it a closed file of its own?

Result: not settled. That each object has a file connector of its own speaks against a shared one; no page tells whether the file of the copy is open or closed.

- **The methods**: `clbase03` (basicCopy) and `clbase0d` (copy) of Server Express 2.0 and 4.0 SP2: "Return a shallow copy of the receiver". What a shallow copy takes of a file is not said, and "shallow" is explained nowhere in the books read.
- **For a connector of its own**: "Files in OO Programs", `opclap` (Server Express 4.0 SP2): each instance object "has its own file connector unless the EXTERNAL clause is specified". The page does not speak of copies.
- **For a closed file, but only for new objects**: HRLHLHCPRO01U962 (ED 2.1 en): the initial state is "the state of the object immediately after it is created. Internal data, internal file connectors, [...] are initialized". A copy keeps the data of the first object, so the sentence does not hold for it as it stands; an object is created by NEW (HRLHLHCPRO01U939).
- **For independence of the two**: "Object Destruction Methods", `opusob` (Server Express 4.0 SP2): "you can destroy the original object without affecting the copy". No file is named.
- **The source of 1996**: `base.cbl` of Personal COBOL 1.1: both methods are `call "oopsshallowcopy" using self returning result`, a routine of the run-time system whose source is not there.
- **The standard**: ISO/IEC FCD 1989:2010 has no method or statement which copies an object.
- **Examples read**: the classes of Personal COBOL 1.1 which copy (`array`, `associtn`, `bag`, `chararry`, `collectn`, `dictinry`). None has a file.

<a id="mf-call-name-two-files"></a>

## Micro Focus: a CALL whose name is the PROGRAM-ID in one file and the file name of another

Question: `FOO.cbl` has another PROGRAM-ID, `z.cbl` has `PROGRAM-ID. FOO`: which one does `CALL "FOO"` reach?

Result: the pages settle it for programs loaded at run time. What is in memory comes first, then the disk: the file `FOO`, unless `z` is loaded already; then `z`. For programs linked together the PROGRAM-ID can be used, but no page tells what the file name of the other one does there. No page tells which of the two a run of several source files is.

- **Memory, then disk**: "Dynamic Loading", `cypack` 3.3.3 (Server Express 2.0, English, web.archive.org/web/2010/http://supportline.microfocus.com/documentation/books/sx20books/cypack.htm; Server Express 4.0 SP2, Japanese): the dynamic loader searches first "the list of linked programs, subprograms and routines in memory", then the file system. 3.3.3.1: "If the program is already loaded, by virtue of being linked or previously dynamically loaded without any intervening CANCEL, then the dynamic loader simply passes control to it."
- **The same rule elsewhere**: `rgr1742952400145` (VC 12.0 en): "a program or entry point called abc in all of the programs that have already been loaded", then a file `abc.ext`; `prcall` 2.3 (Server Express 2.0); `cycsoi` (Server Express 4.0 SP2) for callable shared objects.
- **On disk only the file name counts**: `cypack` 3.3.3.3: the basename of the files "is taken to be the program name [...] the dynamic loader also uses it to locate a program". `mqw1742952399667` (VC 12.0 en): a loadable program "can be located only by its filename [...] because the program name is not yet known".
- **In memory the PROGRAM-ID counts**: `cypack` 3.3.3.3: "If specified, the program-name represents the name of the main entry point"; "once a program is loaded, by linking or dynamic loading, the names of the entry points become available for use by the CALL statement".
- **cobrun, `.int`, `.gnt`, shared objects**: cobrun is the trigger for programs which are loaded (`cypack` 3.3.3). For one basename a shared object comes before `.gnt`, and `.gnt` before `.int` (3.3.3.2). COBPATH and `program_search_order` order the folders on disk only; each order begins with the check for a linked program (`config` of COBOL Application Server 4.1, typewritten.org).
- **Linked**: all programs of the executable or of a loaded shared object are in the list before their first call (`cypack` 3.3.3, state Initialized). `prcall` 2.1.1.1 (Server Express 2.0): "If the program is statically linked then the Program-Id paragraph can be used."
- **Two entry points of one name**: `ixs1742951687531` (VC 12.0 en), `error_on_duplicate_entry_point`: by default "Silently ignore duplicate entry-points"; its example ignores the one in the program loaded second. So the first loaded stays; that is our reading of the example.
- **The advice of all pages**: give the program the name of its file.

### Searched for these two points (2026-12-31)

- WebSearch in English, Japanese and Chinese for both points, `site:community.rocketsoftware.com` for the second. No thread shows two files which share a name in this way with a result.
- Chrome, headless: Google answered with its check for robots, DuckDuckGo and Bing gave no readable results; Yahoo! JAPAN had only manuals and pages without an answer. Its hits were read as a list, not each opened.
- microfocus.com: the pages BKCYCYPACKS015 ("Program Names and Entry Points", VC 4.0 and 6.0), HHCLCHCALL0Z, HHCLCHCALL0T, GUID-3A635908 and BKCYCYCSOIS003 refuse curl or WebFetch where tried, and Chrome gets a page without the text. `prcall`, `cypack` and `cycsoi` of Server Express 1.1, and `prcall` of 2.0 and 4.0: 404.
- Web Archive: `cypack` of Server Express 2.0 answered; `cycsoi`, `opglos`, `opusob`, `opclap` and `clbase0d` of it 429, not read.
- Not reached: amc.rocketsoftware.co.jp (certificate not verified), supportline.microfocus.com and 10252761.microfocus.com. docs.rocketsoftware.com, search: only the shell of the page.

<a id="place-of-debugging-lines"></a>

## Where a debugging line can stand, for each dialect

Only RM/COBOL tells what a line with `D` before the clause `WITH DEBUGGING MODE` is: a comment. The others allow such lines only behind it, or tell no place.

| Dialect | Read | What it says |
| --- | --- | --- |
| RM/COBOL | Language Reference 12, pp. 31, 32, 61; User's Guide 12 and 12.20, D Compile Command Option | "allows debugging lines anywhere; debugging lines before the OBJECT-COMPUTER paragraph will be compiled only if the D Compile Command Option or its configuration equivalent is specified" |
| RM/COBOL, earlier | Language Reference 7.5 (PDF page 42), 8.0 (PDF page 43), 9 (PDF page 36) | only after OBJECT-COMPUTER, or after where it would be; the sentence of 12 is not there |
| Micro Focus | every page of `reference/micro-focus` with "debugging line" or its Japanese words, 1996 to 12.0; HRLHLHDEBU01S004 (ED 2.1 en) | only after OBJECT-COMPUTER; no other sentence on the place |
| IBM | Language References of Enterprise COBOL 3.1 to 6.5, OS/390 & VM 2.2, VSE/ESA 1.1, OS/VS 2.4, Linux on x86 1.2, COBOL/400 V3R0M5, ILE COBOL 6.1, 7.3 and 7.5 | after OBJECT-COMPUTER |
| ISO | X3.23-1985, VI-141; FCD 1989:2001, 6.2.7 and 6.3.4 | after OBJECT-COMPUTER; after SOURCE-COMPUTER |
| Fujitsu | B1WD-3442-06 (PDF pages 60 to 62), B1WD-1361-06 (PDF pages 61, 62) | from OBJECT-COMPUTER on |
| ACUCOBOL-GT | Reference Manual 8.1.3 (PDF pages 24, 26, 34, 41, 57), 9.2.5, extend 10.0 to 10.2 | nothing on the place |
| HP NonStop | HPE COBOL for TNS/E and TNS/X, PDF pages 39, 40, 102 | nothing on the place |
| GnuCOBOL | GnuCOBOL manual, PDF pages 14, 43, 47; OpenCOBOL Programmer's Guide, PDF pages 31, 164 | nothing on the place; measured with cobc 3.2: a comment before the clause, text from it on, before OBJECT-COMPUTER too |
| Hitachi | 3021-3-602-50, PDF pages 751, 768, 784, 885; 3020-3-d45-q0, PDF page 428 | nothing on the place; the option decides |

The web was not searched, as the page of RM/COBOL answers the question and the other dialects either have a rule or are not executed.

<a id="copy-in-a-comment-entry"></a>

## COPY in a comment-entry, for each dialect

Question: is the word `COPY` behind `AUTHOR.` and its like a statement or text?

Result: text for Micro Focus without OSVS and DOSVS, IBM, ILE COBOL, ISO 1985, Fujitsu, RM/COBOL, NonStop and GnuCOBOL. The pages are in the table of [design/copy-replace.md](../../design/copy-replace.md#decisions).

- **ACUCOBOL-GT**: Reference Manual 8.1.3, each page with "comment entry" (PDF pages 23, 52, 627): COPY is not named. The rule on the place of a COPY (PDF page 30) counts.
- **Hitachi**: 3021-3-602-30, -40 and -50 name COPY, REPLACE and INCLUDE in the comment-entries for the option `-Compati85,IDParag` alone. 3021-3-605-60 and 3020-3-D45-Q0 have one page with 注記項 each, without COPY.
- **ISO from 2002 on**: FCD 1989:2001, CD 1.2 of 2009 and FCD 1989:2010 do not have the word "comment-entry".
- **No dialect of Cobaltite**: BS2000 COBOL85 2.3 and OS/VS COBOL 2.4 have no sentence on it.
- **EXEC SQL INCLUDE in a comment-entry**: the Pro\*COBOL guides 8.0.5, 10.2, 19 and 26 and the SQL Reference of Db2 12 do not have the word "comment-entry".
- The web was not searched.

<a id="end-of-a-comment-entry"></a>

## The end of a comment-entry, and a header behind the program name

Question: does a line in area A end the comment-entry of `AUTHOR.` and its like, and what is a header behind the program name?

Result: the line ends it, but not with OSVS or DOSVS of Micro Focus; for Hitachi and Fujitsu it is not told. A header behind the program name is a header, as it may begin in area B. The pages are in the table of [design/program-structure.md](../../design/program-structure.md#where-a-comment-entry-ends).

- **Not told by a page**: where the comment behind the program name ends with PROGID-COMMENT. HRCDRHCDIR94 and HRLHLHPDFX02 do not say it; the rule here, the next word in area A, is that of `lrpdfx` (Net Express 3.1). None of the 2,594 pages of Micro Focus with a PROGRAM-ID in an example has a comment or a header of fixed format behind the name.
- **Hitachi**: 3021-3-602-50, PDF pages 806 to 808, has these paragraphs with `-Compati85,IDParag`, and no word on areas. **BS2000** (HRLHLHDSNI01U915, U916), and MS, DG and RM as directives of Micro Focus: no page has the areas of a comment-entry.
- **HRLHLHCLANU919** has the icon OSVS on "or encountering any character in area A", HRLHLHPDFX01 and the glossary (HRLHLHGLOS01 of VC 11.0, `lrglos` of Net Express 3.0) have MF there. The page of the paragraphs counts.
- **GnuCOBOL**, measured with cobc 3.2:

| Program | cobc 3.2 |
| --- | --- |
| `PROGRAM-ID. A. PROCEDURE DIVISION.`, and other headers there or in area B of the next line | runs; `-std=cobol85` refuses it |
| `PROGRAM-ID. A. THIS IS A COMMENT.`; `DATA DIVISION. SEE THE BOOK.`, `WORKING-STORAGE SECTION. SEE THE BOOK.` or `SPECIAL-NAMES. NONE.` there | refused |
| `PROGRAM-ID. A. DATA DIVISION. LINKAGE SECTION.` with an item which is no parameter | compiles, and ends without a word: a program to be called |
| `AUTHOR. ME.`, and text in area A of the next line, also in column 11 | refused, with each of the 12 dialects of `-std` |
| `-free`: `AUTHOR. ME.`, and text on the next line; `AUTHOR.` alone, and text on the next line | refused |
| `AUTHOR. ME.`, `>>SOURCE FORMAT IS FREE`, and `PROCEDURE DIVISION.` in column 16; text there | runs; refused |

- The web was not searched, as the browser did not start.

<a id="the-options-paragraph"></a>

## The OPTIONS paragraph: where it is, its periods, and behind AUTHOR

Question: which dialects have the OPTIONS paragraph of the Identification Division; where a comment-entry ends at its line, is `OPTIONS.` with its clauses read as the paragraph; and how many periods does a bare `OPTIONS.` have?

Result: GnuCOBOL and the standards from 2002 on have the paragraph; Micro Focus, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop and ILE do not, by the pages below. With no clause one separator period may be left out. The rows of this are STR-419 to STR-425 of [design/program-structure.md](../../design/program-structure.md#what-is-a-header-there).

- **GnuCOBOL**: GnuCOBOL grammar manual (`reference/gnucobol/grammar-opencobol.pdf`), "5.3 OPTIONS paragraph", p. 55: `OPTIONS.` with ARITHMETIC, DEFAULT ROUNDED MODE, ENTRY-CONVENTION and INTERMEDIATE ROUNDING. Measured with cobc 3.2, fixed format:
  - `AUTHOR. ME.` then in area A of the next line `OPTIONS. ARITHMETIC IS NATIVE.`, `OPTIONS.` alone, `OPTIONS. .`, and the clauses ARITHMETIC IS STANDARD, DEFAULT ROUNDED MODE IS NEAREST-EVEN, ENTRY-CONVENTION IS COBOL: each compiles and runs (RAN). INTERMEDIATE ROUNDING IS TRUNCATION, NEAREST-AWAY-FROM-ZERO, NEAREST-EVEN and PROHIBITED are each refused by cobc 3.2: `syntax error, unexpected Identifier, expecting NEAREST-AWAY-FROM-ZERO or NEAREST-EVEN or PROHIBITED or TRUNCATION`; the GnuCOBOL grammar manual p. 55 lists the clause, so the manual is followed and it is not measured.
  - `OPTIONS. ARITHMETIC IS NONSENSE.` is refused (`syntax error, unexpected Identifier, expecting NATIVE or STANDARD or STANDARD-BINARY or STANDARD-DECIMAL`); `OPTIONS. NONE.` is refused.
  - In column 12 the line is in the comment-entry and the program runs, also with ARITHMETIC IS NONSENSE; a line in area A which is text (`THIS IS A COMMENT.`) is refused (ENVIRONMENT DIVISION header missing).
  - `OPTIONS.` on a line of its own in area A after `PROGRAM-ID. A.` compiles; `OPTIONS ARITHMETIC IS NATIVE.` without the period after OPTIONS is refused (`expecting .`); `OPTIONS. ARITHMETIC IS NATIVE` without the closing period compiles with the warning `optional period used`; the manual p. 55 and ISO 11.8.2 keep the closing period with a clause, so Cobaltite refuses it (STR-419, 421).
  - Behind `PROGRAM-ID. A.` on the same line or in area B of the next line: `OPTIONS. ARITHMETIC IS NATIVE.` compiles and runs; ARITHMETIC IS NONSENSE there is refused at that line. `PROGRAM-ID. A. AUTHOR. ME.` on one line is refused by cobc (AUTHOR is no comment there).
  - Free format (`-free`): `AUTHOR. ME.` then `OPTIONS. ARITHMETIC IS NATIVE.` on the next line compiles and runs; ARITHMETIC IS NONSENSE there is refused; `AUTHOR. ME. OPTIONS. NONSENSE.` on one line compiles (the comment-entry goes to the end of the line). `PROGRAM-ID. A. OPTIONS. ARITHMETIC IS NATIVE.` on one line compiles and runs; `OPTIONS. ARITHMETIC IS NONSENSE.` there is refused.
- **ISO 2002 and later**: ISO/IEC FCD 1989:2001, 11.8 (OPTIONS paragraph, p. 186), ARITHMETIC and ENTRY-CONVENTION, and 11.8.2: "One of the separator periods in the general format may be omitted if none of the clauses in the OPTIONS paragraph is specified"; 11.1, general format of the Identification Division: program-id-paragraph then options-paragraph, with no AUTHOR; ISO/IEC 1989:2014, 11.9 (p. 218), with ARITHMETIC, DEFAULT ROUNDED, ENTRY-CONVENTION, FLOAT-BINARY, FLOAT-DECIMAL and INTERMEDIATE ROUNDING; ISO/IEC 1989:2023, 11.9 (p. 272). X3.23-1985 has no OPTIONS paragraph.
- **Micro Focus**: HRLHLHPDFX01 (Enterprise Developer 3.0 ja) lists the paragraphs of the Identification Division: AUTHOR, INSTALLATION, DATE-WRITTEN, DATE-COMPILED, SECURITY (REMARKS in the meta keywords), with no OPTIONS; the context-sensitive words table (HRLHLHARES04) gives ARITHMETIC in the OPTIONS paragraph the dialect code I2 alone, and the reserved words table (HRLHLHARES01U005) gives I2 as "ISO 2002 standard". No HTML page of `reference/micro-focus` has ARITHMETIC IS, DEFAULT ROUNDED, ENTRY-CONVENTION, STANDARD-DECIMAL, NEAREST-AWAY-FROM-ZERO or TOWARD-GREATER.
- **IBM**: Enterprise COBOL 6.4 Language Reference, pp. 101 and 102 (PDF pages 101 to 103), the format of the program Identification Division: PROGRAM-ID, AUTHOR, INSTALLATION, DATE-WRITTEN, DATE-COMPILED, SECURITY; the same in 6.5, p. 103. OPTIONS is a potential reserved word only (6.4, p. 798); the manual has none of ARITHMETIC IS, DEFAULT ROUNDED, ENTRY-CONVENTION and INTERMEDIATE ROUNDING. ILE COBOL 7.5 Language Reference, pp. 72 to 74: AUTHOR to SECURITY, no OPTIONS paragraph; OPTIONS only in its list of reserved words.
- **RM/COBOL 12 Language Reference, ACUCOBOL-GT 8.1.3 Reference Manual, COBOL Manual for TNS/E and TNS/X**: no OPTIONS paragraph (searched for OPTIONS paragraph, OPTIONS., ARITHMETIC IS, ENTRY-CONVENTION, DEFAULT ROUNDED, INTERMEDIATE ROUNDING).
- **Fujitsu NetCOBOL (b1wd-1361-06z0, b1wd-3477-04enz0) and Hitachi COBOL2002 (3021-3-602-50)**: no page found with an OPTIONS paragraph; ARITHMETIC is a reserved word in NetCOBOL (b1wd-1361-06z0, p. 539). Not settled.
- **The web** was not searched.

<a id="hitachi-end-of-replace"></a>
## Hitachi: where a REPLACE ends

Question: does a `REPLACE` of COBOL2002 or COBOL85 of Hitachi hold up to the end of its program or of the source?

Result: not told here. The page is 3.2.3 of the book "COBOL2002 言語 標準仕様編", which is not in `reference/hitachi` and was not found online.

- Read, each text with `REPLACE`: 3020-3-D45-Q0 and 3021-3-605-40, -50 and -60 (言語 拡張仕様編), which refer to that book; 3021-3-602-30, -40 and -50 (使用の手引). The last three say that a REPLACE in a comment-entry is a comment (3021-3-602-50, PDF page 807), and nothing of its end. No example has a REPLACE and two programs.
- The web, with a browser: Yahoo! JAPAN, `COBOL2002 言語 標準仕様編 "REPLACE文" 翻訳群` and `site:itpfdoc.hitachi.co.jp COBOL "REPLACE文"`: pages of the same guides and of the extensions, not that book.

<a id="mf-argument-depending-length"></a>

## Micro Focus: the length of an argument BY REFERENCE with OCCURS DEPENDING ON

Question: a group with `OCCURS DEPENDING ON` is an argument `BY REFERENCE`; is its current or its greatest length compared with the length of the parameter?

Result: the greatest. No Micro Focus page says it of this very comparison; it is a reading of the pages below, and the standard, whose text the Micro Focus pages follow, says it in words.

- **The comparison**: Group Items, HRLHLHPDF620S002 (ED 2.1 en, 7.0 en), `lhpdf620` (Server Express 4.0 SP2, Net Express 5.0): the parameter has "the same number or a smaller number of character positions as the corresponding argument". Nothing on a variable length.
- **The length of such a group**: The OCCURS Clause, HRLHLHPDF40F (ED 2.1 en): "If the NOODOSLIDE Compiler directive is set, all group items containing the table are considered as always having the maximum number of occurrences, irrespective of the value of data-name-1". NOODOSLIDE is the default (`urw1742952254369_2`, VC 12.0 en).
- **The neighbours of the rule use the greatest length**: an argument by content of a program without a program-specifier, "the maximum length is used if the argument is described as a variable-occurrence data item" (`rxe1765796229471`, VC 12.0 en; `lhpdf602`, Server Express 4.0 SP2); the returning item (HRLHLHPDF620S007, ED 7.0 en).
- **The standard**: ISO/IEC FCD 1989:2001, 14.9.1.1 (PDF page 433): "For an argument or formal parameter that is described as a variable-occurrence data item passed by reference, the maximum length is used." The same in CD 1.2 of 2009 (PDF page 458) and FCD 1989:2010, 14.8.1.1 (PDF page 462). HRLHLHPDF620S002 lacks the sentence.
- **Against it**: another rule of HRLHLHPDF40F takes, when the group is referenced, only the current part of the table if the item with the number is outside the group. It is about "the operation" at run time; the conformance of a user function is checked at compile time (HRLHLHPDF620), when no current length is known.
- **Not told**: the comparison with ODOSLIDE. Only the standard speaks for the greatest length there.

<a id="mf-perform-varying-from-store"></a>

## Micro Focus: whether FROM of PERFORM VARYING follows the rules of MOVE

Question: "is set to" in `PERFORM VARYING identifier-2 FROM identifier-3`: is it a MOVE, so that TRUNC"ACU" and HOST-NUMMOVE reach it?

Result: no page or standard calls it a MOVE. By their words TRUNC"ACU" and HOST-NUMMOVE do not reach it; TRUNC"ANSI", TRUNC and NOTRUNC do.

- **The statement**: HRLHLHPDFB01 (ED 2.1 en), `lhpdfb01` (Server Express 4.0 SP2): "the content of the data item referenced by identifier-2 is set to literal-1 or the current value of the data item referenced by identifier-3". The rules of format 4 add only that BY is not zero and that FROM for an index is positive.
- **TRUNC"ACU"**: `qeb1742953133537_3` (VC 12.0 en): "Truncate in decimal when the target of a MOVE operation is a COMP-5 field."
- **HOST-NUMMOVE**: `yqp1742953134061_2` (VC 12.0 en): "when certain MOVE statements are executed"; "a subset of MOVE statements".
- **TRUNC"ANSI", the default**: the same page as TRUNC"ACU": "Truncate in decimal to the number of digits given by the PICTURE clause, on nonarithmetic stores into COMP, BINARY and COMP-4 items"; NOTRUNC cuts "in binary" on nonarithmetic stores. The arithmetic statements are ADD, COMPUTE, DIVIDE, MULTIPLY and SUBTRACT (`bqg1742953047636`, VC 12.0 en); PERFORM is not one. `daf1742953021487` (VC 12.0 en) says it for "a non-arithmetic statement": "the decimal value is truncated on the left, to the number of digits specified in the PICTURE clause". So FROM into a COMP, BINARY or COMP-4 item is cut to its digits.
- **The standards**: ANSI X3.23-1985 (PDF page 344), "is set to literal-1 or the current value"; ISO/IEC FCD 1989:2001 (PDF page 519) and 2010 (PDF page 554), "All induction variables are set to their associated initialization values". No MOVE.
- **Not told**: a FROM value with more digits than a DISPLAY, COMP-3 or COMP-5 item has; bad digits in the FROM item.
- **Examples read**: `PERFORM VARYING ... FROM` with an item in the class library of Personal COBOL 1.1 (`chararry`, `collectn`, `desktop`, `dynarray`, `frame`, `ordrdcll`, `picx`, `sequence`) and `ujx1742953322030_1` (VC 12.0 en). None tells of a value too large for its target.

<a id="mf-finalize-open-file"></a>

## Micro Focus: a file of an object which is open at "finalize"

Question: is a file described in the OBJECT paragraph closed when its object gets `finalize`, and by whom?

Result: no Micro Focus page tells. The standard says that the run-time system closes it, and the class library source of 1996 points the same way.

- **The object ends**: Life Cycle of Objects, HRLHLHCPRO01U939 (ED 2.1 en), `mih1742953028579` (VC 12.0 en): "An object is also destroyed as the result of the FINALIZE method being invoked on an object". `clbase0u` (Server Express 4.0 SP2): "Destroys the object to which this message is sent." Neither names files.
- **The connector belongs to the object**: "Files in OO Programs", `opclap` (Server Express 4.0 SP2; the same in Reuze 6.0d): each object "has its own file connector unless the EXTERNAL clause is specified".
- **The standard**: ISO/IEC FCD 1989:2001, 9.1.4 (PDF page 171): "the COBOL runtime system executes an implicit CLOSE statement without any optional phrases for a file connector that is in the open mode: [...] For file connectors in an object when the object is deleted." The same in CD 1.2 of 2009 and FCD 1989:2010 (PDF page 189).
- **The source of 1996**: `base.cbl` of Personal COBOL 1.1, method "finalize", ends the object with `call "oopscancel" using self` and says "must not access after cancel". That a cancel of an object closes files as CANCEL of a program does ("an implicit CLOSE statement without any optional phrases is executed for each file in the open mode that is associated with an internal file connector", HRLHLHPDF805, ED 2.1 en) is an inference from the name.
- **A hint the other way**: `opcclw` and `opparw` (Server Express 4.0 SP2) tell the programmer to write "finalize" methods, which "destroy objects and release the resources they were using". They name no files and do not say what happens without one.
- **Another vendor**: isCOBOL 2021 R1, "Normal run unit termination" (support.veryant.com): open files in an object are closed before the object is deleted. No evidence for Micro Focus.
- **Examples read**: the "finalize" methods of Personal COBOL 1.1. The only class with a file, `persist.cbl`, has it in the class object and no "finalize". No vendor example with a file in the OBJECT paragraph was found.
- **Not told**: whether a USE procedure runs, and what a file with EXTERNAL does.

### Searched for these three points (2026-12-31)

- WebSearch, English, Japanese and Chinese: conformance and "variable-occurrence data item"; PERFORM VARYING FROM with truncation, TRUNC and HOST-NUMMOVE; "finalize" with open files, `site:community.rocketsoftware.com` too. Chinese for the first point only. Only the pages above, or pages without an answer.
- Yahoo! JAPAN by curl, the three points in English, FROM and "finalize" in Japanese, all three in Chinese: no page which answers. Its hits were read as a list, not each opened.
- community.rocketsoftware.com, thread 24728 (old KB 14053): objects not finalized leak memory; nothing on files.
- Not reached: amc.rocketsoftware.co.jp (`opclap` of Server Express 4.0 SP2 and 5.1, `opclap_6` of Net Express 5.1, `OO_Programming.pdf` of Net Express), whose certificate could not be verified; supportline.microfocus.com and 10252761.microfocus.com, no answer; `opclap` of Object COBOL 4.1 on microfocus.com and of Net Express 5.1 in the Wayback Machine, 404.
- Engines: DuckDuckGo answered with a challenge, Google with a page without readable results, Bing with unrelated pages. No browser was used: the Playwright server does not start. Google and DuckDuckGo would need one.

<a id="mf-nobound-before-ssrange"></a>

## Micro Focus: NOBOUND before SSRANGE

Question: with `NOBOUND` and `SSRANGE` after it, is a subscript outside its table checked, and is 6.0 different from 7.0?

Result: it is checked in every version, as the page of `SSRANGE` says. A published result for 6.0 says otherwise; it is weaker than the page.

- **HRCDRHCDIR6Q (`SSRANGE`)**: "Sets BOUND immediately" (Enterprise Developer 7.0, English); 直ちに BOUND が設定されます (Visual COBOL and Enterprise Developer 6.0 to 11.0, Japanese). The Japanese pages of 2.1 to 5.0 say the same in other words: BOUNDに設定される, or すぐに BOUND が設定されます.
- **HRCDRHCDIR0X (how to read the directives)** of 6.0 and 11.0 (Japanese), under 直ちに: a value set immediately by the first directive can be reset by the second. So Cobaltite takes `NOBOUND` after `SSRANGE` at every version.
- **HRCDRHCDIR1H (`BOUND`)** of 6.0, 7.0 and 10.0 (Japanese): names `CHECK`, and neither `SSRANGE` nor an order.
- **Release notes of Enterprise Developer 7.0 for Eclipse**, 00491644 (69551): "The NOBOUND directive specified after the SSRANGE option is now correctly respected. Also, when both NOBOUND and SSRANGE are specified, the behaviors of the intermediate and generated code are now consistent." That is the other order; it implies that the product before 7.0 did not always respect `NOBOUND` there. It does not say in which cases or versions.
- **Rocket community, thread 21240** (https://community.rocketsoftware.com/rocket-visual-cobol-28/nobound-and-ssrange-setting-in-cobol-version-7-0-21240), 2022-11-22: with both directives a program goes on in Visual COBOL Development Hub 6.0 and ends with "153 Subscript out of range" in 7.0. The answer: in 6.0 `NOBOUND` stayed in effect "even if SSRANGE was specified after NOBOUND", which "was changed in 7.0"; change the order or remove `SSRANGE`. The program is not shown.
- **Not found**: a page or a published result on this order for 2.1 to 5.0.

## Spaces and x"00" at the end of the name of a file

Question: does the literal of `ASSIGN` or `VALUE OF FILE-ID` name the file `o.dat` or `o.dat ` when spaces or x"00" stand at its end?

Result: Micro Focus ends the name of a file with a space, on the pages about its file handler and about moving programs; no page says so of the literal in `ASSIGN` itself. For IBM and ISO 1985 no page settles it. GnuCOBOL cuts them. Decision: they are cut in every dialect ([design](../../design/files.md)).

- Micro Focus:
  - "The name must be terminated by a space": the filename area of the file handler, hul1742952286914 (VC 12.0 en), BKFHFHEXFHS007 (ED 11.0 ja), `fhexfh.htm` (NE 3.0).
  - "All file-names under this COBOL system must be terminated by a space, whereas under Microsoft COBOL Version 2.2, a file-name must be terminated by a null byte": compatibility-guide-12 (COBOL for UNIX 5.0).
  - "Filenames can be either space-terminated or null-terminated": HRCLRHCALL0A (ED 7.0 en), znh1742953308443 (VC 12.0 en), of the names which library routines get.
  - `ASSIGN`, HRLHLHPDF209 (ED 2.1 en): the literal "specifies the external name of the file", nothing of its end. BKFHFHNAMES005 (ED 11.0 ja) and `fhname.htm` (NE 3.1): a name with spaces in it stands in quotation marks.
- IBM: Enterprise COBOL 6.5 Language Reference, p. 145: a literal has one to eight characters A-Z, a-z, 0-9, @, # and $, so one with a space is not valid. COBOL for Linux on x86 1.2 Language Reference (SC28-3117-01, page 135 of the PDF), another product: "All characters specified within the literal delimiters are used without any mapping".
- ISO: X3.23-1985 says only that the clause associates the file with a storage medium.
- Hitachi: the name ends at the first space or X'00' (3021-3-602-50, pp. 124 and 129).
- GnuCOBOL, measured with cobc 3.2: `"o.dat  "`, `z"o.dat"` and `"o.dat" & x"00"` open `o.dat`, `"myf "` finds the variable `DD_myf`, and a literal of spaces gives status 31.
- Searched: all HTML and text of `reference/` for trailing, terminating and following spaces, blanks and nulls near the name of a file, a path or an external name, in English and Japanese, and the text of five PDF manuals. The examples of `ASSIGN` on these pages have no literal with a space at its end.
- No web search: no search tool or browser was there.

<a id="micro-focus-the-default-of-case-by-level-and-platform"></a>

## Micro Focus: the default of CASE by level and platform

Question: which default `CASE` has by level and platform, and what it does in the phase Generate and in `.int` code.

Result: the pages give `NOCASE` up to level 14 (cyadir of Object COBOL 4.1 and Server Express 2.0 to 5.1; `rhcdir1r` in `reference/micro-focus/reuze-developer-6.0d/t0424/rhcdir1r.htm` for level 14), `CASE` naming no platform at levels 16 and 17 (HRCDRHCDIR1R of Enterprise Developer 2.1 to 2.2 Update 1, Japanese), and `NOCASE` on Windows and `CASE` on UNIX from level 18 (HRCDRHCDIR1R of 2.2 Update 2 to 11.0 and Visual COBOL 2.3 Update 2 to 11.0). No page of `CASE` was read for levels 13 and 15, and none says what `CASE` does in the phase Generate or for `.int`.

- **Levels 13 and 15:** no page of `CASE` in `reference/micro-focus`; the release notes of Studio Enterprise Edition 6.0 and Visual COBOL 2010 R4 Update 1 and the other PDFs of `reference/micro-focus` were searched for the default of `CASE` (record in `docs/evidence/micro-focus.md`, "Release notes and lists of changes searched for all nine rules"), none changes it.
- **Level 14:** REUZE Developer 6.0d `rhcdir1r.htm` in `reference/micro-focus/reuze-developer-6.0d/t0424/`, Default `NOCASE`, Phase Generate.
- **Phase Generate and `.int`:** a community answer, Old KB# 3791, Rocket Forum, Rocket Net Express/Server Express, by Dominique Sacre, posted 2013-02-15 10:40 PM UTC, address `https://community.rocketsoftware.com/forums/thread/why-does-int-give-a-163-errror-and-gnt-does-not-3272` (saved as `reference/micro-focus/community/why-does-int-give-a-163-errror-and-gnt-does-not-3272.html`). It tells that `.int` code is not created for speed, that .gnt code does fewer checks by default, and that "there are quite a few directives that affect the behavior, size and speed of the .gnt code, these directives only affect to the generation phase, so they have no effect in .int code"; its example is `CHECKNUM` (Phase Generate). It is a community answer, not a manual, and it names neither `CASE` nor program names. The guide says that `run` takes the names of the generated code, citing this answer only and claiming no page.
- **Not found:** an example with a result or a note of the change of the default at a version whose default is `CASE`; what `CASE` does in phase Generate.

<a id="cobol-index-name-before-set"></a>

## COBOL: what a use of an index-name gives before SET

Question: an index-name of a table in `LOCAL-STORAGE` or `LINKAGE` of a recursive program (Micro Focus with a `LOCAL-STORAGE SECTION`, IBM with `RECURSIVE`) has no value before `SET`, `PERFORM VARYING` FROM or `SEARCH ALL`. What does a use of it give, and which bytes does it hold?

Result: the manuals of Micro Focus and IBM call the initial value undefined and say that the index must be initialized before it is used as a subscript; no page read gives a number or says what a use yields. The bytes (0 for IBM, the byte of `DEFAULTBYTE` for Micro Focus) are ours, as at the first CALL today; a use goes on and is told, and a subscript outside the table and serial `SEARCH` stop the run ([design](../../design/control-flow.md)).

- Micro Focus: "items of LOCAL-STORAGE without VALUE are undefined" (HRLHLHCPRO01U052, ED 7.0 en); "The DEFAULTBYTE compiler directive does not apply to items declared within the Local-Storage Section" (HRLHLHPDF306, ED 7.0 en); the index of a `LINKAGE` table is in local storage of a recursive program (HRLHLHPDF40F, ED 7.0 en). No page read tells what a use of an undefined item or index gives.
- IBM: "The initial value of an index at run time is undefined, and the index must be initialized before it is used as a subscript" (Enterprise COBOL 6.4 Language Reference, pp. 74, 203). IBM COBOL for VSE/ESA Programming Guide (1994): the value is undefined and "your results will be unpredictable"; the index-name must be initialized through `SET`, `PERFORM VARYING` or `SEARCH ALL`.
- Searched in `reference/`: pages and examples of Micro Focus (ED 2.1 to 12.0, VC 9.0 to 12.0, Server Express 4.0 SP2, Object COBOL 4.1, Personal COBOL 1.1) and IBM (Enterprise COBOL 6.4 and 6.5 Language Reference and Programming Guide, OS/390 2.2, VS COBOL) for initial value, undefined, index-name, LOCAL-STORAGE and SEARCH. The examples found initialize the index before use.
- Web, 2027-01-01, with Playwright: Google gave 429 and DuckDuckGo a captcha; Bing answered with unrelated Japanese pages; Yahoo! JAPAN answered in English, Japanese and Chinese. Queries: `"index-name" "initial value" "undefined" COBOL LOCAL-STORAGE`; `"The initial value of an index at run time is undefined"`; `IBM COBOL "index-name" "not initialized" results "undefined" subscript SEARCH manuals`; `COBOL 索引 用于 表 局部存储 初始值 未定义 SET`; `Micro Focus COBOL ローカル格納域 指標 未定義 SET SEARCH`; `"Local-Storage Section" "without a VALUE" undefined Micro Focus COBOL`. Hits read through snippets: IBM Subscripting page `https://www.ibm.com/docs/en/cobol-zos/6.3.0?topic=reference-subscripting` (403 when opened; the snippet has the sentence above), IBM Enterprise COBOL for z/OS 6.2, 4.1 and 4.2 Language Reference PDFs (same sentence), IBM Enterprise COBOL for z/OS 6.3 Programming Guide PDF ("initial value of the item is undefined ... index-name"), IBM COBOL for VSE/ESA Programming Guide PDF (1994, "undefined and your results will be unpredictable"), VSI COBOL Reference Manual PDF ("You must give index-name an initial value before using it"), IBM Chinese page 使用索引名称（建立索引）的下标 (same sentence, "未定义对象时索引的初始值，必须先初始化该索引，然后才能将其用作下标"), Micro Focus Visual COBOL Help index (no page with the result of a use), Micro Focus Concepts of the COBOL Language (an index-name can be given an initial value by SET; nothing of an unset use). No published run with a program and its output was found.
- Not found: any page that gives a number for an index-name before SET, or says what a subscript, `SEARCH`, SET, comparison or arithmetic gives with it.
<a id="mf-reserved-names-9-0"></a>
## Micro Focus 9.0: reserved words used as names, ASSIGN and `::` on pointers

- Reserved words of 9.0: HRLHLHARES01U005 of 9.0, 8.0, 6.0 and 2.3 Update 2 (HRLHLHARES04 context-sensitive; HRLHLHCLANU005 COBOL words) in `reference/micro-focus/visual-cobol-9.0-ja`, and the 9.0 table in English (`zfl1743704960909`, `fkq1743704967100`, `wfj1743705870699`). Levels: HRCDRHCDIR4E (9.0 ja; `jzn1743705018774_1` en); REMOVE: HRCDRHCDIR5L (9.0 ja; `mgu1743705018670_1` en). Against 2.3 Update 2 (level 18, table of 3.0): ALLOCATE, FREE, JSON, END-JSON, JSON-CODE, JSON-STATUS, DECLARE, POINTER-32 are reserved in 9.0 and not there.
- Conflict of a reserved word with a data name: "Resolving conflicts between reserved keywords and data item names" (`ppu1743704978514` of 9.0 en): COBCH0666, remedies REMOVE, MFLEVEL or changing the source, with examples `cobol myprogram.cbl remove(title)`, `cobol myprogram.cbl mflevel"15"`, `$set remove "ReservedWord"`, `$set mflevel"nn"`.
- ASSIGN of 9.0: HRCDRHCDIR1D (9.0 ja; `pdh1743705022000` en): default `ASSIGN"DYNAMIC"` has a data name or literal; HRLHLHPDF209 (9.0 ja; `gyz1743705106074` en): `data-name-1` not declared is implicitly declared alphanumeric; "Dynamic Filename Assignment" (`eci1743705375553` of 9.0 en): "the Compiler creates one for you, with a picture of PIC X(255). Before the OPEN statement for the file is executed, the program must give a value to the data item." What an item which is never set holds, and what OPEN does then, no page tells. The ASSIGN clause (`idj1743705940773`), ASSIGN (`pdh1743705022000`), Static (`mtj1743705375470`), External (`xup1743705375653`) and Assigning Filenames (`xoa1743705375389`) pages of 9.0 en name no refusal.
- What 9.0 does with ASSIGN to an undeclared word: searched the release notes of 9.0 (What's New of 9.0, Cumulative Changes 12.0 pp. 35-37, 114-115) and the web in English, Japanese and Chinese: Yahoo! JAPAN found the conflict page of 2.3 Update 2 and messages; Google answered 429; Bing gave unrelated results; DuckDuckGo answered with a captcha (not gone round). Published results from SourceForge: bugs/669 (2020-08-19, Simon Sobisch): Visual COBOL 5.0 compiled `SELECT CBLFILE ASSIGN TO SYSUT1` with `Total Messages: 0` and `OPEN ERROR DD SYSUT1 NOT FOUND RC=:35`; discussion thread 0f5164db51 (2022-04-06): the implicit item holds spaces, status 35. No result for 9.0 was found.
- `::` on pointers: What's New of 9.0 in Japanese (`GUID-66AAEFB6-1C19-49B3-BD66-3DF0730F0431` of `visual-cobol-9.0-ja`): "二重コロン (::) 修飾を、データ名の修飾子として、またポインターを逆参照する際に使用できるようになりました"; Cumulative Changes 12.0 p. 36 says the same in English, p. 32 names the improvements of 10.0. No page of 9.0 gives the form of `::` on a pointer or a typed pointer; the form is drawn in Pointer Dereferencing of 10.0 (`la9sNSuv1cVrJ577_SFSKA`).
- Typed pointer and `::` in 9.0: searched the 9.0 Japanese Language Reference, the What's New of 9.0 and Cumulative Changes 12.0; none gives the form. The browser searched Yahoo! JAPAN, Google (429), Bing and DuckDuckGo (captcha): nothing on point.
## Pro*COBOL: the name cut of Method 4 and DESCRIBE above WITH MAX (`USQ030`, `USQ160`, `USQ161`) (2027-01-01)

Questions: whether the truncation of a name longer than `MAX-VNAMEL` of the Pro*C/C++ guide holds for Pro*COBOL; what `CUR-VNAMEL` counts for a name that fits (characters, 15.3.9 and 11-10); whether `CUR-VNAMEL` of a cut name is the cut or the whole length; what `COUNT` `DESCRIBE INPUT` or `DESCRIBE OUTPUT` leaves when the statement has more items than `WITH MAX`, what SQLCODE and SQLSTATE come with it, and what a `FETCH ... INTO DESCRIPTOR` does with a negative `COUNT`.

Local `reference/oracle/`:

- Pro*C/C++ Programmer's Guide 19 (`pro-c-19-programmers-guide/Oracle-dynamic-SQL-method-4.html`) and 26: 15.3.8 and 15.3.11 "truncated to the length in M[i] (Y[i]) if necessary"; 15.3.9 and 15.3.12 the arrays of current lengths, "the number of characters in each select-list or placeholder (indicator-variable) name".
- Pro*COBOL Programmer's Guide 10.2, 19 and 26 (11-9, 11-10, 11-11; PDFs and the 19 Japanese HTML): the maximum and the actual lengths of the name buffers, "the number of characters in each select-list or place-holder name"; no truncation sentence in any of them.
- Pro*COBOL Programmer's Guide 10.2 and 19, 10-22 to 10-23: Sample Program 12, `GET COUNT` and `IF BNDCNT < 0` and `IF SELCNT < 0`, with `WHENEVER SQLERROR GOTO` in force.
- Database Error Messages 19 (`database-error-messages-19.pdf`), 154-7: SQL-02149 for more output items (or columns) than were allocated; nothing of place-holders (input).
- Pro*COBOL Programmer's Guide 10.2 and 19, 11-6: `SQLDFND` is `-11` when SQLDNUM is 10 and DESCRIBE finds 11; 10-10: `WITH MAX` 0 to 64K, default 100; 10-11: `GET DESCRIPTOR ... = COUNT` and `VALUE item_number` above COUNT is "no data found"; 10-19: `FETCH [FOR array_size] cursor INTO [SQL] DESCRIPTOR`, `FOR` at most the array size of `ALLOCATE`, no sentence on a negative `COUNT`; 10-22 to 10-25: Sample Program 12 gives the descriptor up at `COUNT < 0`.
- Programs: `pro-cobol-10.2` `procobol-samples/sample12.cbl` (read: `IF SELCNT < 0` and `GO TO END-SQL`, no FETCH with negative COUNT); `procobol-samples/sample10.cbl` (README addendum: declares CUR-VNAMEL, does not read it; MAX-VNAMEL 80); Pro*COBOL 1.8 Supplement chapter 4 (`ch4.htm`: the Method 4 example with MAX-VNAMEL 5 and names of at most 5 characters, so it shows neither the cut nor its result).

The web, with the Playwright browser, 2027-01-01:

- Google: HTTP 429; DuckDuckGo: the challenge page; Bing (English, cc=us): unrelated results; Yahoo! JAPAN (English, Japanese, Chinese): the Oracle guides above and no result on the length of a cut name or on COUNT below 0. Opened `https://docs.oracle.com/cd/A97630_01/appdev.920/a96109/pco11ody.htm` (Pro*COBOL 9.2.0.1, Method 4): the same CUR-VNAMEL wording, no truncation sentence.

What is left: the cut rests on the Pro*C page for the same SQLDA (a reading); the length table counts characters (15.3.9, 11-10); the length of a cut name is USQ160; `COUNT = -n`, the ending of a DESCRIBE above WITH MAX and a FETCH into a descriptor with a negative COUNT are USQ161, with SQL-02149 against Sample Program 12. A multibyte name occurs only for the select list (the column name of the answer): no page has a place-holder of a dynamic statement with characters other than ASCII, and Cobaltite's place-holder scan (`oracle_binds`) takes ASCII names only (measured: a `:あ` place-holder with NLS_LANG JA16SJIS gives SQLDFND 0 and CUR-VNAMEL 0). See [sql.md](sql.md).

<a id="mf-screen-open-points"></a>

## Micro Focus: screen points the pages leave open (searched 2027-01-02)

Questions: eight points of the Screen Section and Adis screen handling left open by the pages quoted for the screen findings: (1) an ACCEPT when no item falls within the screen (does it end at once, and is a key read?); (2) what the bytes of an alphanumeric item hold beyond the truncated part; (3) HRLHLHPDF501's "at the first field that is off-screen" for numeric and numeric-edited fields against uiadis's "treated as if ... FILLER ... ignored", for a partly off-screen field and for the fields after it; (4) at Enterprise Developer / Visual COBOL 4.0 and later (9.0 included), whether a Format 3 DISPLAY SPACES at 1,1 or WITH BLANK SCREEN with FOREGROUND-COLOR and BACKGROUND-COLOR sets the defaults; (5) how many lines scroll for a multi-character operand running off the screen, and whether uiadis's last-position (line 25 column 80) note applies to Format 3; (6) whether a character rejected in an alphabetic field rings the bell; (7) what "next" means for CURSOR between fields when the Data Division description order and the screen position differ; (8) after a default colour was set earlier, whether BLANK SCREEN without a colour returns to white/black or to the default in force.

Result: no page settles points 1, 2, 3 (the fields after it), 5 (a count, and the note's scope at 9.0), 6 (the bell for an alphabetic field) or 8 (after an earlier default), and no page gives screen-position order for point 7. Point 4 has two cases: WITH BLANK SCREEN plus a colour option sets the default in every edition read by HRLHLHPDF50B/503 (a Format 3 DISPLAY statement with both options); SPACES at 1,1 without BLANK SCREEN sets it only in the old rule of 2.1 to 3.0 and the Server Express / Net Express line, and no page says so from Enterprise Developer / Visual COBOL 4.0 on, where HRLHLHPDF80D gives per-position inheritance instead. Point 7: HRLHLHPDF205 says in every edition that the ordering of the fields is the order in which their descriptions appear in the Data Division, so the Language Reference's "next" is Data Division order, not screen position; the Adis book says the first field.

1. **ACCEPT when no item falls within the screen.**
   - HRLHLHPDF205 (Special-Names Paragraph), Table 2 "Valid Combinations of CRT Status Keys 1 and 2", in Enterprise Developer 2.1 en, 2.3 ja, 9.0 ja, 11.0 ja and Visual COBOL 12.0 en (`plo1742952417452`): CRT Status Key 1 `"9"` "indicates an error"; Key 2 "Format: PIC 99 COMP", "Value: 0", "No items fall within the screen". The same row is in Server Express 4.0 SP2 `lhpdf205.htm`, Server Express 2.0 `lrpdf2.htm`, Mainframe Express 2.5 SP1 `lrpdf2.htm`, Net Express 5.1 WP1 `lhpdf205.htm` and COBOL for UNIX HP MPE/iX 5.0 `language-reference-29.htm`.
   - The same HRLHLHPDF205 says: "A termination that returns a value of "0" is called a normal termination"; "If the ACCEPT statement contains an ON EXCEPTION phrase, any value in CRT Status Key 1, except " 0", causes the execution of the imperative statement in that phrase"; and of Key 3: "If CRT Status Key 1 and CRT Status Key 2 are zero, then CRT Status Key 3 contains the raw keyboard code for the key that terminated the ACCEPT operation. Otherwise, the contents of CRT Status Key 3 are undefined." Nothing says whether the ACCEPT ends at once without reading a key, or what the receiving items hold.
   - HRLHLHPDF801, "General Rules for Formats 4 and 5" (2.1 en; 9.0 ja; 12.0 en `byr1742952255172`): "The order of execution of an ACCEPT statement is always: The AT phrase; The BLANK phrase; [ACCEPTREFRESH/XOPEN]; The BELL phrase; The ACCEPT operation." No rule for no items. uiadis (SE 4.0 SP2) and Object COBOL 4.1 `uiadis.htm` list key-type `"9"` as "Error" and no more; Visual COBOL 12.0 en `lfg1742953100079` prints "termination by a lock key" for 9 as for 6 (a misprint). X"AF" function 26 in 12.0 en (`nag1742953319642_1`) has key-type 9 Error, but that is a keyboard read, not a screen ACCEPT.
   - Example read: HRLHLHEXAM08 (ED 10.0 ja, 特殊名段落の CRT STATUS 句) defines `88 status-1-error value 9` and its EVALUATE has branches for Key 1 values 0, 1 and 2 only. No page or example shows how a no-items ACCEPT terminates.

2. **Bytes of an alphanumeric item beyond the truncated part.**
   - HRLHLHPDF501 (2.1 en, 2.3 ja, 9.0 ja, 11.0 ja; 12.0 en `vsa1742953039080`): "If a screen item is too large to fit within the physical screen, truncation occurs at the first character that is off-screen for output fields and alphanumeric input and update fields, and at the first field that is off-screen for numeric and numeric edited input and update fields."
   - uiadis (SE 4.0 SP2; same in Object COBOL 4.1 and Net Express 5.1 WP1): "Alphanumeric fields are truncated to a size that fits on the screen." Neither page says what the receiving item holds in the positions beyond that part (its earlier value or spaces). HRLHLHPDF801's "those character-positions into which the operator does not enter data produce spaces in the data item" is about character positions of the screen field, not positions off the screen.
   - Nearest sentence, for the SIZE clause only: HRLHLHPDF50S (2.1 en, 9.0 ja; 12.0 en `UhppGUDO63mwkodyrSilrQ`): "If the size specified in the SIZE clause is less than that implied by the associated PICTURE or VALUE clause, only the left-hand portion of the screen item appears on the screen. If the JUSTIFIED clause is present in an ACCEPT statement, only the right-hand portion of the screen item appears. The remainder of the screen item can be considered to contain spaces or zeros, as appropriate."

3. **HRLHLHPDF501 "at the first field that is off-screen" against uiadis FILLER / ignored.**
   - The 501 sentence is in point 2 above. uiadis, General Data Entry: "If a field extends beyond the end of the screen, the action taken depends on the type of field: Alphanumeric fields are truncated to a size that fits on the screen. Numeric and numeric-edited fields are treated as if they were defined as FILLER; that is, not a field, and are ignored." The same section says, before these bullets: "If a field is too long to fit on one line of the screen, it is split into separate subfields at run time. Each subfield fits entirely onto one line. The cursor auto-skips to the next subfield at the end of one subfield, regardless of the setting of any auto-skip controls." (example PIC X(190) at line 1 column 1 on 80 columns = 80+80+30; the fetched Net Express 5.1 WP1 copy has the same text), and after them: "As most terminals scroll upward as a result of a character appearing in the final character position of the screen (bottom right) it is not possible to use this character position as part of an ACCEPT statement." 2.3 ja HRLHLHPDF501 says 画面項目が長すぎて物理画面に収まりきらない場合... 数字および数字編集の入力項目と更新項目の場合は、画面からはみ出す最初の項目以降が切り落とされる。No page explains 501's phrase or reconciles it with FILLER / ignored.
   - FILLER on the Adis side: BKCICIADISS013 (11.0 ja) and 12.0 en `fyc1742953099081`: "If an elementary item is defined as FILLER, it is simply used as a positioning item of the appropriate size; that is, you cannot accept into or display FILLER items."; 12.0 en `fnw1742953099221`: "FILLER items do not cause any data to be displayed on the screen. Consequently, data already on the screen in the positions defined by each FILLER is not altered in any way by this DISPLAY statement." No sentence says what becomes of the fields after the first off-screen field; by the FILLER definition a numeric field treated as FILLER is only a positioning item and the later fields stay fields at their positions (a reading, not a quoted rule).
   - Later editions: the General Data Entry section is in the Adis chapter of the Server Express / Object COBOL / Net Express copies (`uiadis.htm`), and absent from the Adis chapter of Visual COBOL 12.0 en (its contents have no General Data Entry; the Adis pages `fyc1742953099081`, `nkz1742953099145`, `fnw1742953099221`, `dfm1742953099295`, `iro1742952190863` have only the FILLER definition, MODE IS BLOCK and Large Screens). HRLHLHPDF501 has the same sentence in all editions 2.1 to 12.0.
   - Related page, right-hand edge only: Enterprise Developer 10.0 ja `BKCGCGRMCIS002F013` (and the same topic in 11.0 ja and 12.0 en, fetched from docs-be as `oro1742952240874`): for a numeric data item whose ACCEPT field goes beyond the right-hand edge of the screen, "both COBOL systems will truncate the input value" but Visual COBOL / Enterprise Developer aligns it as a numeric field while RM/COBOL aligns it as alphanumeric; example `ACCEPT data-item AT COLUMN NUMBER 75` with `PIC 9(10)`, entered `123456`, holds `"0000123456"` in Visual COBOL against `"1234560000"` in RM/COBOL. This page does not mention FILLER or the screen's last line, and its example holds all ten digits.

4. **Format 3 with the colour options at Enterprise Developer / Visual COBOL 4.0 and later.**
   - HRLHLHPDF50B (FOREGROUND-COLOR) and HRLHLHPDF503 (BACKGROUND-COLOR), in 2.1 en, 2.3 ja, 9.0 ja, 10.0 ja, 11.0 ja and 12.0 en (`ysm1742953039951`, `hxd1742953039253`): "If a screen description contains a BLANK SCREEN clause, and either contains a FOREGROUND-COLOR clause or is subordinate to one that does, then when the screen item is displayed by a DISPLAY statement the specified color becomes the default foreground color. It remains the default foreground color until either another screen item with this combination of options is displayed (whether in the same DISPLAY statement or another), or a Format 3 DISPLAY statement with both options is executed." (503 with BACKGROUND-COLOR). The sentence's two options are the BLANK SCREEN clause and the colour clause; the pages do not gloss "both options" further. Table 1 of HRLHLHPDF501 marks BLANK, FOREGROUND-COLOR and BACKGROUND-COLOR in the WITH phrase columns of ACCEPT and DISPLAY. So a Format 3 DISPLAY with WITH BLANK SCREEN and WITH FOREGROUND-COLOR/BACKGROUND-COLOR sets the default in 9.0 as in every edition read.
   - HRLHLHPDF80D Format 3, old rule in 2.1 en, 2.3 ja, 3.0 ja and the Server Express 1.0 to 5.1 WP2 line (SE 4.0 SP2 `lhpdf80d.htm`, SE 5.0 `lhpdf80d.htm`, SE 5.1 WP2 `lhpdf80d.htm`, SE 5.0 ja `lhpdf80d.htm`), Net Express 3.0, 3.1, 4.0, 5.0, 5.1 WP1, Mainframe Express 2.5 SP1/3.0, Object COBOL 4.1 and Reuze Developer 6.0d: "If the FOREGROUND-COLOR option is specified, then the specified color becomes the default foreground color if and only if the entire screen is cleared by this display. The entire screen is cleared either when the BLANK SCREEN option is specified or when literal-1 is SPACES and the DISPLAY starts at line 1 column 1." and the same for BACKGROUND-COLOR ("if and only if the entire screen is cleared by this display").
   - From Enterprise Developer / Visual COBOL 4.0 ja on (4.0 ja, 5.0 to 11.0 ja; 12.0 en `qmo1742952236007`) the paragraph is: "When displaying to the screen, any previous foreground or background colors used at a particular screen position are inherited, unless you specify the FOREGROUND-COLOR and BACKGROUND-COLOR clauses again or use the BLANK SCREEN clause. The BLANK SCREEN clause clears the display, and any previous color settings are no longer inherited." (9.0 ja: 画面表示では、特定の画面位置で使用した先行の前景色または背景色が継承される。ただし、FOREGROUND-COLOR 句および BACKGROUND-COLOR 句を再度指定する場合、または BLANK SCREEN 句を使用する場合は例外とする。BLANK SCREEN 句を使用すると、表示が消去され、先行する色設定は継承されない。). No sentence in 4.0 or later says SPACES at 1,1 sets a default.
   - DISPLAY-AT directive (11.0 ja `GUID-3EEF8A6D-B18A-4F9B-B326-26EFBF7B8C9A`; 12.0 en `dgw1742952191146_2`): "The default Enterprise Developer behavior for DISPLAY AT when no color has been specified is to use the colors already existing on the screen"; the directive is for emulation of other COBOL systems "where the color attributes get reset when not specified in syntax".
   - Result for point 4: at 4.0 and later WITH BLANK SCREEN plus colour sets the default (50B/503); Format 3 SPACES at 1,1 without BLANK SCREEN sets no default by any page; the cells it writes get the specified colours, and later writes without colour clauses inherit the colours at that position (80D).

5. **Scroll count and the last-position (25,80) note.**
   - The note: uiadis, "Single Field ACCEPT and DISPLAY Statements" (SE 4.0 SP2; Object COBOL 4.1 `uiadis.htm`; COBOL for UNIX HP MPE/iX 5.0 `system-reference-1-11.htm`; the same paragraph read on the web in Server Express 2.2 `uiadis.htm` on amc and Net Express 5.1 WP1 `uiadis.htm` on docs-be): "Adis does not display a character at the last position on the screen (for example, line 25 column 80 on a 25 line screen). This is because some terminals scroll automatically when a character appears in this position, giving different results on different hardware. If a character is displayed at a position off the screen, Adis scrolls the display such that it is visible. We also recommend you avoid displaying at the last position of the screen on some non-UNIX environments, since scrolling can also occur." In the same book, General Data Entry: "As most terminals scroll upward as a result of a character appearing in the final character position of the screen (bottom right) it is not possible to use this character position as part of an ACCEPT statement."
   - Scope: the section describes `display data-item at xxyy ...` / `accept data-item at xxyy ...`, the single-field enhanced syntax which HRLHLHPDF80D's Format 3 syntax rule places in Format 3 (an operand that is not a screen-name with an AT phrase). The note says "a character at the last position on the screen" without further restriction.
   - Later books: the Single Field DISPLAY page `BKCICIADISS010` of Enterprise Developer 3.0 ja, Visual COBOL 3.0 ja, 8.0 ja and 11.0 ja has no note (the copies of ED 9.0 ja, ED 11.0 ja, Visual COBOL 11.0 ja and 8.0 ja fetched from amc have the same bytes), and a grep for the note in the local Visual COBOL 8.0 ja and 11.0 ja folders (the whole Adis chapter `BKCICIADISS001` to `067`) finds none; Visual COBOL 12.0 en's Adis chapter has no General Data Entry section, and its Displaying Single Fields page (`wwb1742953098858`) has no note. HRLHLHPDF80D and HRLHLHPDF801 of 9.0 ja and 12.0 en (`qmo1742952236007`, `byr1742952255172`) do not repeat it.
   - Count: no page gives a number of lines scrolled for a multi-character operand running off the screen (per line, per character or one). Pages present: the uiadis note "Adis scrolls the display such that it is visible"; uiadis "Large Screens" (11.0 ja `BKCICIADISS021`; 12.0 en `iro1742952190863`): "the extra lines of a multiple-field ACCEPT or DISPLAY are lost. In addition, if the position specified by the AT clause of an ACCEPT or DISPLAY statement is off the screen, the screen is scrolled up by one line."; HRLHLHPDF80D and HRLHLHPDF801 "General Rules for Formats 2 and 3" and "4 and 5" in all editions: "Until the column comes within range, out of range column values are reduced by the line length and the line value is incremented. Out of range line values cause the screen to scroll up one line. The effect is the same as if the line number of the bottom line had been specified."; HRLHLHPDF501: wraparound to the next line, and truncation for a screen item too large for the physical screen.

6. **Bell on a rejected character in an alphabetic field.**
   - BKCICIADISS003 (11.0 ja), 12.0 en `pyr1742953098352` and uiadis: "If the field is defined as alphabetic, only the characters "A" to "Z", "a" to "z" and space are allowed into the field." No page says what happens to another character there.
   - Pages that do name a bell: uiadis X"AF" call, bit-pair 44: "Error messages are never displayed, but the bell is rung. Invalid data entered into a numeric or numeric-edited field in free-format mode is reported as an error by ringing the bell." (names only numeric and numeric-edited fields); fixed-format numeric entry: "During data entry, characters other than numeric digits, the plus sign (+), minus sign (-) and the decimal point (.) are rejected." (uiadis; 11.0 ja `BKCICIADISS005`) — no bell sentence; a disabled key: "If the key is disabled, the key is rejected and the bell rung." (uiadis; 11.0 ja `BKCICIADISS035`: キーは拒否されてエラーになります); the BELL clause HRLHLHPDF504 rings "whenever the item containing this clause is accepted or displayed" (an explicit clause). No page, example or web hit says whether a rejected character in an alphabetic field rings the bell.

7. **CURSOR "next".**
   - HRLHLHPDF205 (Special-Names Paragraph), CURSOR IS clause, in 2.1 en, 2.3 ja, 9.0 ja, 11.0 ja and 12.0 en `plo1742952417452`: "If data-name-1 contains a valid position that does not correspond to an input field being accepted by the current ACCEPT statement, the cursor is positioned to the next such field or, if there is none, to the first such field. The ordering of the fields is the order in which their descriptions appear in the Data Division." (2.3 ja: 入力項目の順番はデータ部にデータ記述を書いた順番である。9.0 ja and 11.0 ja: 入力項目の順番は、データ部にデータ記述を書いた順番である。). HRLHLHPDF801 Format 5 has the same order for a group: "positioned on the screen in the order their descriptions appear in the Data Division". No page gives screen-position order.
   - Adis: BKCICIADISS018 (11.0 ja) and uiadis: "If the value in cursor-position is valid, Adis searches through all of the fields to see if the requested cursor position lies within one of them. If it does, the cursor is positioned at the required point. If it does not, then the cursor is positioned at the start of the first field." Also: "Where the defined position is on a suppressed character or insertion symbol in a numeric-edited field, the cursor moves to the first available character to the right. If there is no further data item, the cursor returns to the first data item on the screen."
   - For a place between two fields with a later field in Data Division order the two books differ: the Language Reference puts the cursor in that next field (in Data Division description order, or the first such field if none), Adis in the first field (HRLHLHPDF205; BKCICIADISS018; uiadis). They agree when the next field is the first one (no field follows the place in description order, or the place is before the first). No page reconciles them.

8. **BLANK SCREEN without a colour after an earlier default was set.**
   - HRLHLHPDF505 (BLANK clause) in 2.1 en, 2.3 ja, 9.0 ja, 11.0 ja and 12.0 en `kkn1742953039428`: "The BLANK SCREEN clause causes the screen to return to its default foreground and background colors. For additional effects, if the screen item is subject to a FOREGROUND-COLOR or BACKGROUND-COLOR clause, see the topics on those clauses." (2.3 ja: 画面の前景色と背景色は省略時解釈の状態に戻される; 9.0 ja: 画面の前景色および背景色はデフォルトの状態に戻る).
   - HRLHLHPDF50B/503 (all editions read): "If this clause is not specified, the foreground color defaults to white." / "If this clause is not specified, the background color defaults to black." The clause sets a default: "the specified color becomes the default foreground color. It remains the default foreground color until either another screen item with this combination of options is displayed (whether in the same DISPLAY statement or another), or a Format 3 DISPLAY statement with both options is executed." Nothing resets the default to white/black, and a BLANK SCREEN item without the colour clause is not "another screen item with this combination of options". So the pages read: the screen returns to the default in force (the colour set earlier), and white/black apply only until a colour clause sets a default. No page or example shows the case after a default was set, and none says the opposite.

Searched:

- `reference/micro-focus`: all folders, with grep in English and Japanese for the sentences above. Editions read in detail: enterprise-developer 2.1 en, 2.1 ja, 2.2 to 2.3 Update 2 ja, 3.0 ja, 4.0 ja, 5.0 to 8.0 ja, 7.0 en, 9.0 ja, 10.0 ja, 11.0 ja; visual-cobol 2.3 Update 2 ja, 3.0 to 11.0 ja, 8.0 ja, 11.0 en, 12.0 en; server-express 1.0, 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 SP1, 4.0 SP2, 5.0, 5.1 WP2; object-cobol 4.1, 4.1.20 UNIX, Developer Suite 4.1.40; net-express 3.0, 3.1, 4.0, 5.0, 5.1 WP1; mainframe-express 2.5 SP1, 3.0; reuze-developer 6.0d; cobol-for-unix-hp-mpeix-5.0.
- Pages: HRLHLHPDF205, 501, 504, 505, 508, 50B, 503, 50N, 50S, 80D, 801 in those editions; uiadis.htm, uiadcf.htm, uikeyc.htm and the other `ui*.htm` pages of Server Express 4.0 SP2 and Object COBOL 4.1; Adis chapter BKCICIADISS001 to 067 in Visual COBOL 8.0 ja and 11.0 ja; 12.0 en Adis pages (`pyr1742953098352`, `dqs1742953098210`, `azn1742953098289`, `vmf1742953098718`, `wwb1742953098858`, `rri1769526839860`, `fyc1742953099081`, `nkz1742953099145`, `fnw1742953099221`, `dfm1742953099295`, `iro1742952190863`, `lfg1742953100079`, `nag1742953319642_1`), 12.0 en `plo1742952417452`, `byr1742952255172`, `qmo1742952236007`, `vsa1742953039080`, `ysm1742953039951`, `hxd1742953039253`, `kkn1742953039428`, `UhppGUDO63mwkodyrSilrQ`, `dgw1742952191146_2`, and 10.0 ja `BKCGCGRMCIS002F013`, `HRLHLHEXAM01` to `0G`; HRLHLHPDF308 screen section overview; 501 Table 1.
- Examples read: HRLHLHEXAM08 (CRT STATUS); no example in the manuals or in the 76 `.cbl`/`.cob` files of `reference/micro-focus` shows a no-items ACCEPT, bytes beyond a truncated part, a partly off-screen numeric field, a Format 3 SPACES at 1,1 with colours, the last screen position, a rejected alphabetic character, CURSOR in no field, or BLANK SCREEN after a default was set (the `.cbl`/`.cob` files have no BLANK SCREEN, FOREGROUND-COLOR or BACKGROUND-COLOR).
- Web, 2027-01-02, with the Playwright browser (own tab): Yahoo! JAPAN answered queries in English, Japanese and Chinese; Google gave HTTP 429; Bing gave unrelated Japanese pages; DuckDuckGo gave a captcha (not gone round). Opened or fetched: docs-be API `netexpress_ug_51wrappack1_html/page/uiadis.htm` and `visualcobolvs_ug_120/page/oro1742952240874.html`; amc `SE22/books/uiadis.htm` and `ED90/ED110/VC110/VC80/ED30/VC30/Eclipse/BKCICIADISS010.html`, `BKCICIADISS002.html` (ED90/ED110/VC110/VC80 BKCICIADISS010 are the bytes of the local Visual COBOL 8.0/11.0 ja copy; ED30/VC30 lack the note too).
- Queries (Yahoo! JAPAN and WebSearch): `"No items fall within the screen" ACCEPT COBOL`; `"CRT status" "No items fall within the screen" key pressed`; `Micro Focus COBOL "no items fall within the screen" what happens`; `"truncation occurs at the first character that is off-screen"`; `"first field that is off-screen" numeric edited COBOL`; `"treated as if they were defined as FILLER" numeric screen COBOL`; `"numeric and numeric-edited fields are treated as if they were defined as FILLER"`; `"truncation occurs at the first field" COBOL screen`; `"field extends beyond the end of the screen" COBOL numeric FILLER`; `"Format 3 DISPLAY statement with both options"`; `"entire screen is cleared by this display" COBOL foreground`; `"does not display a character at the last position on the screen"`; `"scrolls the display such that it is visible" Adis`; `"ordering of the fields is the order in which their descriptions appear in the Data Division"`; `"return to its default foreground and background colors" "BLANK SCREEN"`; `"It remains the default foreground color until"`; `"X/Open CAE Specification" "COBOL Language" 1991 pdf download`; `"No items fall within the screen" "The third character of data-name-2"`; Japanese: `"画面内に何も項目がない" COBOL`, `"画面からはみ出す最初の文字" COBOL`, `"画面からはみ出す最初のフィールド" COBOL`, `"物理画面に収まらない" 画面項目 切り捨て`, `"画面全体がこの表示によってクリアされた"`, `"形式 3" DISPLAY "デフォルトの前景色"`, `"先行の前景色" 継承 画面表示`, `"画面の最後の位置" 表示 スクロール COBOL`, `Adis 画面 "最後の位置" 25 80`, `英字フィールド ベル 入力 拒否 COBOL`, `Adis 入力 エラー ベル 英字`, `"次の入力項目" "データ部" カーソル COBOL`, `"最初のフィールドの先頭" CURSOR IS`, `"デフォルトの状態に戻る" BLANK SCREEN COBOL`, `"デフォルトの前景色" "別の指定" COBOL`; Chinese: `Micro Focus COBOL 屏幕 没有项目 ACCEPT CRT STATUS 9`, `Micro Focus COBOL 画面节 截断 屏幕外 数字字段 FILLER`, `Micro Focus COBOL DISPLAY 颜色 继承 BLANK SCREEN 默认颜色`, `Micro Focus COBOL CURSOR IS 下一个字段 数据部 顺序`, `Adis COBOL 字母字段 拒绝 响铃`, `Micro Focus COBOL 屏幕 最后位置 25 行 80 列`.
- Hits: IBM i ILE COBOL Language Reference (7.5 PDF) and IBM i 7.6 "CRT Status Key 2" give key 1 9 / key 2 0 "Error condition (no items fall within the screen)" (IBM i's Key 2 is two bytes and Key 3 is not defined; another product's manual, no evidence for Micro Focus); X/Open CAE Specification COBOL Language (1991) (pubs.opengroup.org/onlinepubs/009680799/toc.pdf, only the contents file is served; the search snippets give the same "No items fall within the screen" row and "The third character of data-name-2 is not currently defined"); docs.rocketsoftware.com pages of the colour clauses, BLANK clause, DISPLAY, Alphanumeric Fields, Displaying Single Fields, Large Screens (same text as the local copies); the VSI COBOL Reference Manual copies the foreground-colour sentence; the HP 3000 mirror 3kranger.com copies the System Reference (same last-position note). No page, forum thread or published run answers the open points.

<a id="mf-9-0-functions-routines-column"></a>

## Micro Focus 9.0: ARITH, UUID4, CONTENT-OF, DECLARE with OCCURS, comma between arguments, CBL_STRING_CONVERT, CBL_GET_ERROR_INFO (2027-01-02)

Questions: which releases have the directive `ARITH` and what `COMPAT`/`EXTEND` change; how `ARITH"EXTEND"` relates to `DIALECT`; whether `UUID4` and `CONTENT-OF` are for IBM too; whether the CONTENT-OF examples without the word `FUNCTION` are valid; the exact lines of the comma example; what a comma without a space does outside subscripts; what `CBL_STRING_CONVERT` and `CBL_GET_ERROR_INFO` promise, and which of their points no page settles.

Local books (`reference/`):

- `micro-focus/visual-cobol-9.0-ja/`: `GUID-6BDF1E81` (ARITH: COMPAT 18 digits; EXTEND dialect dependent, examples ENTCOBOL 31 and MF 38; default EXTEND; phase syntax check; `$SET` any); `GUID-75552065` (UUID4, 8.0 and 9.0); `GUID-75E60AA5` (CONTENT-OF general format image `GUID-1DA1E20E-low.png`: `FUNCTION CONTENT-OF ( argument-1 )`; arguments alphabetic, alphanumeric, integer, numeric, national, UTF-8; result type by the argument, size the same; example `compute result = mffcn(content-of(arg-1) arg-2)` without `FUNCTION`); `GUID-1E7E2425` (example `compute result = docalc(content-of(arg-1) arg-2 arg-3)`, again without `FUNCTION`); `GUID-E7356F19` and syntax image `GUID-F772A985` (DECLARE with `OCCURS`); `GUID-A509BE56` (example `declare name-list as names occurs 3`); `GUID-B798A606` (example 4: lines `display a(b(3), b(5))`, `a(b(3), c(5))`, `a(b(3), 7)`, `a(8, c(5))`, `a(8, 9 + c(5))` and only `b(a(8,9 + c(5)))` without a space after the comma; output `+0000000024`, `+0000000029`, `+0000000016`, `+0000000028`, `+0000000037`, `+0000000111`); `GUID-A5EBE446` (JAVA-CALLABLE), `GUID-BF6C95FF` (JAVA-SHAREABLE ON/OFF), `GUID-2503ADE2` (Java interoperation source directives names JAVA-CALLABLE and JAVA-SHAREABLE); `GUID-33E808B1` and `GUID-9068EB4A` fetched (below).
- `micro-focus/visual-cobol-9.0-en/toc.json`, `10.0-en/toc.json`, `11.0-en/toc-language-reference.tsv:380`, `12.0-en/toc.tsv`: "The CONTENT-OF Function" (English book of 9.0 `kew1743704933291`, 10.0 `wpy1743377411352`, 11.0 `o_GZPB6PEF9gVt0muRAFfg`, 12.0 `y~fFqtRQA14gm2szGiazCQ`), all with the same text, the format image GUID-1DA1E20E and the example `compute result = mffcn(content-of(arg-1) arg-2)` without `FUNCTION`. The Japanese tocs of 10.0 and 11.0 lack the page, and so do the 5.0 to 8.0-ja tocs; `7.0-en` and `8.0-en` `toc.json` lack it; 9.0-ja has it (GUID-75E60AA5). The 9.0-en and 10.0-en pages were fetched on 2027-01-02; the 11.0-en and 12.0-en pages were already in `reference/` with the same text and example.
- `micro-focus/visual-cobol-8.0-ja/toc.tsv`, `9.0-ja/toc.tsv`, `10.0-ja/toc.tsv`: no Java directive in 8.0-ja; all five (JAVA-CALLABLE, JAVA-GEN-PROGS, JAVA-GEN-STRG, JAVA-OUTPUT-PATH, JAVA-PACKAGE-NAME) in 9.0-ja and 10.0-ja. `GUID-6BDF1E81` (ARITH) is in the tocs of 5.0 to 11.0 ja. Cumulative Changes 12.0 p. 37: JAVA-CALLABLE and JAVA-SHAREABLE came with 9.0.
- `micro-focus/visual-cobol-9.0-ja/GUID-7334059D` and `GUID-32E1D4D0` (fetched from `https://www.amc.rocketsoftware.co.jp/manuals/VC90/Eclipse/<page>`): CBL_STRING_CONVERT (9 parameters; encodings 0 UTF-8, 1 UTF-16 native, 2 UTF-16 portable, 3 ANSI/locale, 4 EBCDIC, 5 OEM/locale, 6 Base64 ASCII, 7 Base64 EBCDIC, 8 Base64 BINARY; 6 and 7 only out of 8, 8 only to/from 6 or 7; `out-length` 0 returns the needed size without converting; flags and reserved 0; characters without an equivalent are changed to a system-dependent replacement character, only for UTF to ASCII/EBCDIC; statuses 0 success, 1 target buffer too small, 2 out of memory, 3 unsupported conversion, 4 not used, 5 invalid source data); CBL_GET_ERROR_INFO (Linux only, not INT or GNT; flags 0; symbol, module and file infos with offsets, names and sizes; statuses 0, 1006 not supported on platform or environment, 1011 no fault or error active, 1017 buffer too small; not from an exit procedure; not asynchronous signals; file name and line only if compiled for debug). Base64 is the 9.0 change (What's New 9.0: "CBL_STRING_CONVERT ライブラリ ルーチンの強化").
- `micro-focus/visual-cobol-12.0-en/`: `jymSh3SWJ1pjJ9jlxWIRjA` (ARITH 12.0, fetched from `https://docs.rocketsoftware.com/api/khub/maps/kqSEc7PNreRDjTSXypD2pg/topics/<id>/content`: same words as 9.0-ja, Rocket Software named for 38 digits); `QKanIQ3yMtjMP8lL7HTKHg` (CBL_GET_ERROR_INFO 12.0: adds the restriction "not supported when CHARSET\"EBCDIC\" is in effect", status 89 TCASH thread model and 181 invalid parameter); `cnr1742953315585_1` (CBL_STRING_CONVERT 12.0) and `enterprise-developer-7.0-en/GUID-7334059D` (7.0: encodings 0 to 5 only, statuses 0 to 5). The 9.0-ja pages `GUID-9068EB4A` (JAVA-PACKAGE-NAME: `>>JAVA-PACKAGE-NAME"package-name"`, default `com.microfocus.COBOL`, phase syntax check, `$SET` first line) and `GUID-33E808B1` (JAVA-CALLABLE: `>>[NO-]JAVA-CALLABLE`, default `NOJAVA-CALLABLE`, phase syntax check, `$SET` first line) fetched from amc.
- `ibm/enterprise-cobol-6.1-language-reference.pdf`: p. 464 UUID4 ("introduced in Enterprise COBOL Version 6 Release 1 with PTF for APAR PH20081", 36-character alphanumeric, version 4, format `FUNCTION UUID4`, example `DISPLAY "UUID4: " FUNCTION UUID4`); Table 51 p. 497. `ibm/enterprise-cobol-6.4-language-reference.pdf`: chapter 41 p. 537 (CONTENT-OF: format `FUNCTION CONTENT-OF ( argument-1 )`, Table 60 types, size same, use for BY REFERENCE parameters of user-defined functions, "for an example see the Enterprise COBOL Programming Guide"); chapter 107 p. 669 (UUID4 same); pp. 721-723 (directives JAVA-CALLABLE and JAVA-SHAREABLE). No IBM page writes the bare form without `FUNCTION`.
- Examples read: the 9.0-ja pages above (CONTENT-OF two examples, parameterized sections example 4, Java directives examples); the 9.0-en and 10.0-en CONTENT-OF pages (fetched 2027-01-02) and the 11.0-en and 12.0-en pages (same example); IBM examples of UUID4 only (none of CONTENT-OF in the 6.4 Language Reference; the Programming Guide was not read).
- Pages fetched into `reference/`: `micro-focus/visual-cobol-9.0-ja/GUID-7334059D-682F-4BC9-87F6-AD81F05A2B88.html`, `GUID-32E1D4D0-8375-435A-9527-3B9FB5AFD93B.html`, `GUID-9068EB4A-AD96-4779-8E43-E41BF79B601B.html`, `GUID-33E808B1-95BE-4C62-AB38-352B782538D9.html`; `micro-focus/visual-cobol-9.0-en/kew1743704933291.html`; `micro-focus/visual-cobol-10.0-en/wpy1743377411352.html`; `micro-focus/visual-cobol-12.0-en/jymSh3SWJ1pjJ9jlxWIRjA.html`, `QKanIQ3yMtjMP8lL7HTKHg.html`.

The web, 2027-01-02, with the Playwright browser (own tab):

- Engines: Google answered HTTP 429 (`/sorry/index`); DuckDuckGo answered with the "Select all squares containing a duck" challenge (not gone round); Bing gave unrelated results for the first query; Yahoo! JAPAN answered.
- Queries on Yahoo! JAPAN and the answer:
  - `"CBL_STRING_CONVERT" 置換文字`: 6 hits, all Micro Focus manuals (HRCLRHCALL05, HRCLRHCALL17, the 9.0 What's New on Base64); nothing names the replacement character.
  - `"CBL_GET_ERROR_INFO" "last fault"`: only the vendor page text "Provides information about the location of the last fault or error"; nothing says what counts as a fault or error, or what a symbol or module is.
  - `Micro Focus COBOL ARITH directive DIALECT ENTCOBOL EXTEND 31 digits`: IBM ARITH option pages, the vendor ARITH page, blogs on IBM ARITH(EXTEND); nothing on the order of ARITH against DIALECT or on dialects other than ENTCOBOL and MF.
  - `Micro Focus Visual COBOL pointer "coercion" SET AS TYPEDEF "10.0"`: unrelated (C++ pages); Japanese query `ポインター SET "AS 型" Micro Focus COBOL TYPEDEF Visual COBOL`: manual pages of USAGE and data description only.
  - `"content-of" "user-defined function" COBOL Micro Focus FUNCTION`: the vendor and IBM manual pages of CONTENT-OF, GnuCOBOL documents, no published run or result for the bare form or against it.
  - `Micro Focus ARITH 指令 ENTCOBOL 31 位 方言` (Chinese): image results only.
  - `"CBL_STRING_CONVERT" Base64 OR "unsupported conversion" Micro Focus`: vendor manual pages and the 9.0 What's New only; no list of supported conversions between ANSI/OEM/locale encodings and no replacement character.
  - `"b(a(8,9" OR "a(8,9 + c(5))" COBOL`: no results.
  - `IBM Enterprise COBOL 6.1 UUID4 PH20081 intrinsic function`: IBM COBOL pages of UUID4 (6.3 and "Intrinsic functions"), the change "PH20081: The UUID4 intrinsic function is introduced".

Result: what stays open: the system-dependent replacement character and which conversions other than Base64 are supported (only status 3 "unsupported conversion" names refusal); what counts as "fault or error" for CBL_GET_ERROR_INFO and the meaning of its symbol/module information at 9.0 (its statuses are 0, 1006, 1011, 1017; 12.0 adds 89 and 181); the order of ARITH against DIALECT and ARITH"EXTEND" for dialects other than MF and ENTCOBOL (the page gives only those two as examples); whether 9.0 accepts `SET ... AS` on pointers (no 9.0 page shows it; the 10.0 USAGE page and carry their reason; no published result found); whether the bare `content-of(...)` of both 9.0 examples (no `FUNCTION`) is valid outside or inside a user-function argument (the format image and the IBM 6.4 format say `FUNCTION CONTENT-OF`, the two 9.0 examples omit the word; no published result); OCCURS several times, ANY, DEPENDING ON or with an initial value in DECLARE (only `OCCURS integer` appears in the example and the diagram has no mark); comma between arguments without a space (the example 4 of 9.0 contradicts HRLHLHCLANU904's sentence "a comma is a separator only with a space after it"; it is a rule for the PM/user to choose).
