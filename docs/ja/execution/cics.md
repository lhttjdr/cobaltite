# EXEC CICS を持つプログラムの実行

この文書は英語版 [`docs/execution/cics.md`](../../execution/cics.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `78f4056` です。

`cobaltite run` が `EXEC CICS` を持つプログラムを CICS なしでどう実行するかを説明します。

関連：[input](../using/input/README.md) · [dli](dli.md) · [precompilers](precompilers.md) · [compatibility](../dialects/compatibility/README.md) · [文書の目次](../README.md#文書の目次)

`EXEC CICS` を持つプログラムは、CICS なしで、一つのタスクとして実行されます。それが `START` で開始するタスクも、一つずつ順に実行されます。CICS がプログラムに与えるものは [入力の記述](../using/input/README.md)のテーブル `cics` に書き、タスクから出ていくものは標準出力に書き出します。記述にないものは、それを名指しするエラーになり、推測で補うことは決してありません。

![CICS なしで実行する EXEC CICS のタスク](../../execution/cics-tasks.svg)

タスクのモデル：テーブル `cics` が CICS の与えるものを与え、タスクは一度に一つだけ実行され、書き出し、送信、開始、戻りの内容は標準出力に書かれます。`START` で開始されたタスクはその後に実行され、順序は[時刻とタスク](#時刻とタスク)のとおりです。

```
cobaltite run --input inquiry.toml INQUIRY.cbl PRICES.cbl
```

```toml
format = 1
now = 2024-12-31T08:30:05+01:00       # for ASKTIME, EIBDATE and EIBTIME

[cics]
transaction = "CU01"                  # EIBTRNID
terminal = "T001"                     # EIBTRMID
task = 42                             # EIBTASKN
commarea = { value = "0042" }         # without it EIBCALEN is 0

[[cics.files]]
name = "CUST"
key = { start = 1, length = 4 }
record-length = 20
records = ["0042SMITH           "]

[[cics.input]]
aid = "PF3"
```

これらはいずれも、プログラムがそれを使う場合にだけ必要です。使われなかったものは、記述のほかの部分と同じく、最後に報告されます。根拠は CICS Transaction Server for z/OS の API リファレンスとプログラミングガイドです。CICS と比較したものは何もありません。

## 記述

文字は、テキスト、`{ hex = "00FF" }`、またはそれらを順に並べたリストです。

| `cics` の中 | |
| --- | --- |
| `transaction`、`terminal`、`task` | EIB 用 |
| `ccsid` | リージョンの CCSID（LOCALCCSID）。コンテナの `FROMCCSID`、`INTOCCSID`、`FROMCODEPAGE`、`INTOCODEPAGE`、`CCSID` に使います。それが要るのに設定されていないコマンドは拒否されます（[コンテナの変換](#conversion-of-containers)） |
| `aid`、`cursor` | タスクを開始させたキー（`"ENTER"`、`"CLEAR"`、`"PA1"`、`"PF3"` など）と、カーソルの位置。なければ最初の `input` のもの |
| `commarea` | その文字を書いた `value`。または [パラメータ](../using/input/README.md#パラメータ)と同じく `values`、`rest`、そして `DFHCOMMAREA` より短い場合は `length` |
| `date-format` | `YYMMDD`、`DDMMYY`、`MMDDYY`：`FORMATTIME DATE` が返すもの |
| `files` | `name`、`start`（1 が最初のバイト）と `length` を持つ `key`、`record-length`、`records`。複数の長さのレコードには `variable = true` で、そのとき `record-length` は最長のものです。相対レコードには `relative = true` で `key` はなく、`records` は 1 から番号が付くか、`{ rrn = 5, record = "..." }` です。入力順ファイルには `entry-sequenced = true` で `key` はなく、拡張アドレッシングのものにはさらに `extended = true` で、`records` はどれも `{ rba = 0, record = "..." }` です。`new-rbas` は `WRITE` が新しいレコードに順に与えるアドレスです。RLS モードでアクセスされるファイルには `rls = true` で、そのブラウズは更新のために読めます（[下](#five-options-of-enterprise-developer)） |
| `ts` | 一時記憶域キュー：`name` と `items`。存在するのはこれですべてです。一つもなければ `ts = []` |
| `td` | 一時データキュー：`name` と `records` |
| `input` | 各 `RECEIVE` が受け取るもの。ファイル中の順です：`aid`、`cursor`、そして `text` か、マップのフィールドに対する `values`（`values = { NAMEI = "BOB" }` など）のどちらか。特定のマップだけのものなら `map` も |
| `retrieve` | 最初のタスクの各 `RETRIEVE` が受け取るもの：`data`、`rtransid`、`rtermid`、`queue`。何もなければ `[]` |
| `transactions` | `START` か CSPG のチェーン要求が開始する各トランザクションのプログラム。たとえば `CU09 = "INQ2"`。`cobaltite.toml` の `[cics.transactions]` と `--transaction` のものも加わりますが、記述にあるトランザクションはそちらが優先されます |
| `assign` | `ASSIGN` が返すもの。そのオプションごとに書きます：`APPLID = "PROD"`。`CWALENG` と `TWALENG` は `ADDRESS CWA` と `TWA` が返す領域の長さでもあります |
| `tctua` | `ADDRESS TCTUA` のための TCTUA の文字。TCTUA がなければこれを書かず、`assign` に `TCTUALENG = 0` を書きます |
| `load` | `LOAD` が返すもの。プログラムの名前ごとに書きます：`TABLE1 = "..."` |
| `templates` | `DOCUMENT CREATE` と `INSERT` の `TEMPLATE` が使う文書テンプレート。名前ごとに書きます：`GREET = "Hello, &WHO;!"` |
| `web` | HTTP サーバーとしての CICS が受けたリクエスト。最初のタスクが受け取ります：`method`、`path`、`version`（`"HTTP/1.1"` など）、`scheme`（`"http"` か `"https"`）、`host`、必要なら `port`、`query`（エスケープされた形）、`headers`（`[{ name = "Accept", value = "text/html" }]` など）、`body`。USER プロトコルのメッセージは `user = true` と `body` です |
| `mapsets` | BMS のマップセット。名前ごとに、マクロのファイルのパス（記述のあるフォルダーから）を `S = "s.bms"` のように、またはマクロを `{ path = "..." }` か `{ source = "..." }` で与えます。マクロが UTF-8 でなければ、どちらにも `encoding` を付けます（[マップセットのエンコーディング](#マップセットのエンコーディング) を参照）。それらの `SEND MAP` は画面を組み立てます。[BMS マップセット](#bms-マップセット) を参照してください |
| `screen` | 端末の行数と桁数、つまりその `DEFINE TYPETERM` の DEFSCREEN。なければそのページのとおり `[24, 80]` です（HRMTRHCSDS08） |
| `page` | `ACCUM` のページサイズ、つまり同じ定義の PAGESIZE。なければこれも `[24, 80]` です |
| `paging` | `PAGING` のため：`retrieve` と `purge` は CSPG の要求のコード、つまり SIT の PGRET と PGPURGE で、デフォルトはありません（dfha2_sitparm_descriptions）。たとえば `"P/"` と `"T/"` です。`chain` と `copy` は、リージョンに PGCHAIN と PGCOPY があればそのコードで、規則は PGRET と同じです（dfha2_pgchain、dfha2_pgcopy）。`ati` は端末に ATI があるかどうかで、あれば CSPG はタスクの終わりにひとりでに始まります（dfhp320）。要求は `input` の `text` 付きの入力です |
| `systems` | `SYSID` が指せるリモートシステムで、`name` を持つ `[[cics.systems]]` です。コマンドがシップされるそのシステム自身の `files`、`ts`、`td` と、リンクが使用不可のシステムには `out-of-service = true` を持ちます。[機能シップ](#function-shipping)を参照してください。これらとローカルシステム（`assign` の `SYSID`）以外の名前へのコマンドは `SYSIDERR` で終わります。[下](#five-options-of-enterprise-developer)を参照してください |
| `conditions` | 条件で終わるコマンド。後述を参照してください |

ファイルとキューは、プログラムがそれを変更した後で `SYNCPOINT ROLLBACK` を使う場合、`recoverable = true` か `false` も必要です。

```toml
[[cics.conditions]]
command = "READ FILE('CUST') ..."     # `...` stands for anything, as for SQL
condition = "NOTOPEN"
resp2 = 60                            # only needed if the program looks at it
repeat = true                         # each time, not only once
```

そのようなコマンドはほかに何もしません。`LINK`、`XCTL`、`CALL` が開始させるプログラムは、与えられたソースの中にあれば実行されます。そうでなければ `[[calls]]` がそれが何をするかを[記述します](../using/input/README.md#呼び出し)。`missing = true` の場合は `PGMIDERR` です。

## 書き出されるもの

何かを書き出す、送信する、開始させる、返すコマンドは、オプションの値とともに 1 行で書き出されます。マップの場合、`LOW-VALUES` でないフィールドがその下に続きます：

```
EXEC CICS SEND MAP('M1') MAPSET('S') CURSOR ERASE
    NAMEL = -0001
    NAMEO = 'SMITH'
EXEC CICS RETURN TRANSID('CU01') COMMAREA('0042')
```

マップセットのマクロがあれば、`SEND MAP` は代わりに、オペレーターに見えるとおりの画面を示します。何かがある行を 1 からの番号付きで、属性バイト、ヌル、`DRK` のフィールドを空白として示し、最後にカーソルの位置を示します：

```
EXEC CICS SEND MAP('M1') MAPSET('S') ERASE
    01| Name: Bob
    02|       here
    cursor 01,08
```

## コマンド

| | 状態 |
| --- | --- |
| EIB、`DFHCOMMAREA`、`DFHRESP`、`DFHVALUE` | ✔ `EIBSIG` など APPC 用のフィールドを除きます |
| `RESP`、`RESP2`、`NOHANDLE`、`HANDLE CONDITION`、`IGNORE CONDITION`、`HANDLE AID`、`PUSH HANDLE`、`POP HANDLE` | ✔ |
| `ABEND`、`HANDLE ABEND` | ✔ |
| `LINK`、`XCTL`、`RETURN` | ✔ `COMMAREA` または `CHANNEL` 付き（両方は不可）。ほかのシステムへのものは除きます |
| `READ`、`WRITE`、`REWRITE`、`DELETE`、`UNLOCK`、`STARTBR`、`READNEXT`、`READPREV`、`RESETBR`、`ENDBR` | ✔ キー順ファイル、`RRN` で相対レコードのファイル、`RBA` または `XRBA` で入力順ファイルに対して。入力順ファイルへの `WRITE` は `new-rbas` の次のアドレスを取ります。`TOKEN` は `READ`、`REWRITE`、`DELETE`、`UNLOCK` で使え、`rls = true` のファイルの `READNEXT` と `READPREV` でも使えます（それがなければ `INVREQ` 54）。`DATASET` は `FILE` です：「supported by the translator as a synonym for FILE」（システムプログラミングリファレンスの SET FILE） |
| `TS` と `TD` に対する `READQ`、`WRITEQ`、`DELETEQ` | ✔ `READQ` の `SET` も |
| `SEND` と `RECEIVE`。`TEXT`、`MAP`、`CONTROL` も | ✔ 記述にマップセットのマクロがあれば、`SEND MAP` はそれから画面を組み立てます（[BMS マップセット](#bms-マップセット)）。なければマップが画面上でどう見えるかは分かりません。マップの `ACCUM` と `PAGING` はマクロがあるときだけです。`PURGE MESSAGE` も |
| `START`、`RETRIEVE` | ✔ `START CHANNEL` も。`RETRIEVE SET` は除きます。`transactions` にそのプログラムがあり、それがソースの中にあれば、タスクはこのタスクの後に実行されます |
| `ASKTIME`、`FORMATTIME`、`DELAY` | ✔ `DATESTRING` と `DAYCOUNT` は除きます |
| `CANCEL` | ✔ `START` の `REQID` |
| `LOAD`、`RELEASE` | ✔ 記述の `load` のもの；`ENTRY` は除きます |
| `SPOOLOPEN OUTPUT`、`SPOOLWRITE`、`SPOOLCLOSE` | ✔ `OUTDESCR` は除きます。`SPOOLOPEN INPUT` と `SPOOLREAD` も除きます。Enterprise Developer もそれらをサポートしていません（HRRHCAPIAS1Y、AS28） |
| `DOCUMENT CREATE`、`INSERT`、`SET`、`RETRIEVE`、`DELETE` | ✔ テンプレートとシンボルを含みます。`DOCSIZE`、コードページ、`DATAONLY` なしの `RETRIEVE` は除きます（HRRHCAPIAD1C から AD1G） |
| `WEB EXTRACT`、`READ`、`STARTBROWSE`、`READNEXT`、`ENDBROWSE`、`RECEIVE`、`SEND`、`WRITE HTTPHEADER`、`RETRIEVE`、`PARSE URL` | ✔ HTTP サーバーとしての CICS のものです。HTTP クライアントとしての CICS のコマンドとオプション、コードページの変換、`DOCSTATUS`、multipart/form-data のフォームは除きます（HRRHCAPIAW0A から AW0W、HRRHCAPISE0I） |
| `SYNCPOINT`、`ENQ`、`DEQ`、`ASSIGN` | ✔ |
| `GETMAIN`、`FREEMAIN` | ✔ |
| `ADDRESS` | ✔ `ACEE` は除きます |
| チャネルの `PUT`、`GET`、`MOVE`、`DELETE CONTAINER` | ✔ 変換なし（UTF-16 の CCSID 1200、1201、1202 の間を除く）：`FROMCCSID`、`INTOCCSID`、`FROMCODEPAGE`、`INTOCODEPAGE`、`CONVERTST(NOCONVERT)`、`CCSID` は使えます。`PREPEND` は除きます（[コンテナの変換](#conversion-of-containers)） |
| `DELETE CHANNEL`、コンテナのブラウズ、BTS のコンテナ、その他すべて | ✘ |

サポートしないコマンドとオプションは、何かを実行する前に、その名前を挙げて拒否します（エラーにします）。Java への変換は `EXEC CICS` を拒否します。

## トランスレータ オプション

CICS トランスレータのオプションのうち、プログラムの動作を変えるものはそのとおりに実行します。ここで該当するのは `LINKAGE` と `NOLINKAGE`、`NOLENGTH`、`CICSECM` の `FUNCTION` です。動作を変えるそれ以外のオプションは、それぞれのページを挙げて拒否します。リスト、メッセージ、EDF にしか関わらないオプションは効果を持ちません。

オプションの書き方：

- IBM：独立のトランスレータは `CBL XOPTS(...)`、統合トランスレータは `CBL CICS('...')`。統合トランスレータは `XOPTS` を受け付けません（CICS TS 5.3 Application Programming Guide SC34-7401-00、79-80、95 ページ）。どちらの書き方も同じオプションを取ります。同じオプションが複数回指定された場合は、最後のものが有効です（96 ページ）。
- Micro Focus：Enterprise Developer の指令 `CICSECM(...)`。ソースの外（`cobol.dir`、`--directives`、プロジェクトの `directives`）からだけ指定できます。`$SET` で指定すると拒否します。そのページに「$SET: なし」とあるためです（Enterprise Developer 11.0 の HRCDRHCDIR9K）。`NOCICSECM` が既定値です。後からソースの外で指定すると、それより前の `CICSECM(LINKAGE=NO)`（`cobol.dir` からのものなど）を取り消します。
- どれを指定しても `EXEC CICS` は実行します。指定しなくても、コンパイラ オプション `CICS` がない場合と同じく実行します。
- IBM の `CICS('NOLINKAGE')` の後に `NOCICS` がある場合、`NOLINKAGE` はそのまま残ります。`NOCICS` ではコンパイラが CICS ステートメントを診断して捨て、統合トランスレータを実行しません（Enterprise COBOL 6.4 Programming Guide SC27-8714-03、352、499 ページ）。そのためサブオプションの行き先はありません。Cobaltite はそれでも `EXEC CICS` を実行し、指定されたオプションで独立のトランスレータを通したものとして扱います。`NOCICS` がそれより前のサブオプションを捨てるとはガイドに書かれていません。

| オプション | ここでは |
| --- | --- |
| `LINKAGE`、`LIN`（89 ページ）；`LINKAGE=YES`、`LINK=Y`（HRCORHCPRE04） | ✔ 既定値：EIB の名前が使え、`DFHCOMMAREA` が最初のパラメータになる |
| `NOLINKAGE`（91 ページ）；`LINKAGE=NO`、`LINK=N`（HRCORHCPRE04） | ✔ トランスレータは EIB も `DFHCOMMAREA` も宣言しない。プログラムが自分でレコードを宣言し、`ADDRESS EIB` と `ADDRESS COMMAREA` で参照する |
| `LENGTH`（89 ページ） | ✔ 既定値：`LENGTH` を省いたコマンドはデータ域の長さを得る |
| `NOLENGTH`（91 ページ） | ✔ `LENGTH` を省き、データ域を持つコマンドは拒否する。[下記](#nolength)を参照 |
| `FUNCTION=NOOP`（HRCORHCPRE02） | ✔ Enterprise Developer がサポートしないコマンドはコメントになり、何もしない。[下記](#cicsecm-の-function-と-option)を参照 |
| `FUNCTION=ABEND`（HRCORHCPRE02）；異常終了コード `FUNC`（HCOMCMDEVES009） | ✔ Enterprise Developer がサポートしないコマンドは、実行されると `FUNC` で異常終了する |
| `OPTION=NOOP`、`IGNORE`、`ABEND`（HRCORHCPRE05） | ✔ 受け付けるが効果なし：サポートされるコマンドのオプションで対象となるものを挙げたページはなく、ページにないオプションは Micro Focus では拒否する。[下記](#cicsecm-の-function-と-option)を参照 |
| `DLI`（87 ページ）；`EXECDLI`（GUID-32A6B455） | ✔ あってもなくても `EXEC DLI` を実行する |
| `SP`、`FEPI`（88、94 ページ） | ✔ 効果なし：トランスレータがシステム コマンドと FEPI のコマンドを受け付けるようになるだけで、それらはここではいずれにしても拒否する |
| `HIDE=nnnn`、`SEVERITY=nnnnX`（HRCORHCPRE03、HRCORHCPRE06） | ✔ 効果なし：メッセージが変わるだけで、プリプロセッサが拒否するものはここではいずれにしても拒否する |
| `APOST`、`QUOTE`、`CBLCARD`、`COBOL2`、`COBOL3`、`DEBUG`、`EDF`、`FLAG`、`LINECOUNT`、`NATLANG`、`NUM`、`OPTIONS`、`SEQ`、`SOURCE`、`SPACE`、`SPIE`、`VBREF`、`XREF`、それらの省略形と、ガイドにある `NO` 形（86-94 ページ）；`EXCI=NO` | ✔ 効果なし |
| `OPT`、`NOOPT`：5.3 のガイドにはなく、CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1、1991、15 ページ）にある | ✔ 効果なし：`OPT` は、最適化するコンパイラのために、トランスレータが EIB と `DFHCOMMAREA` の `SERVICE RELOAD` ステートメントを生成するようにするだけ |
| `SYSEIB`（94 ページ） | ✘ コマンドがプログラムの EIB を更新せず、`NOHANDLE` を指定したように動作する |
| `EXCI`（88 ページ）；`EXCI=YES`（HRCORHCPRE07） | ✘ External CICS Interface のコマンド（バッチ プログラム用） |
| `CPSM`（87 ページ） | ✘ `EXEC CPSM` |
| ほかの言語用のオプション（`GRAPHIC`、`MARGINS`、`LEASM`、`PROLOG`、`GDS`）、`DBCS`、ページにない名前 | ✘ |

`NOLINKAGE` と `LINKAGE=NO` で必要になること：

- プログラムが宣言していない EIB の名前（`EIBCALEN` など）は拒否します。このときトランスレータはそれを宣言しないためです。
- パラメータを持つプログラムは、CICS が入るとき（トランザクションのプログラムとして、`LINK` で、または `XCTL` で）に拒否します。このとき CICS は EIB と COMMAREA を最初の 2 つのパラメータとして渡しますが（89、91 ページ）、Cobaltite はそうしません。プログラムは `ADDRESS EIB` と `ADDRESS COMMAREA` でそれらを参照できます。
- `CALL` で呼ばれたプログラムは、呼び出し元の引数をそのまま受け取ります。トランスレータがその `USING` 句に何も加えていないためです。
- データフロー（呼び出しグラフとその指摘）では、ヘッダーの `USING DFHEIBLK DFHCOMMAREA` により、`LINK` の COMMAREA が 2 番目のパラメータ `DFHCOMMAREA` に入ります。ヘッダーにそれがないプログラムは何も受け取りません。

プログラムが自分のレコードを通して EIB のどこを読むかは、名前ではなく EIB の中の位置で判定します。`LINKAGE` でも `NOLINKAGE` でも同じです。入力の記述には、EIB の名前の場合と同じく、それらのフィールドが必要です。

- LINKAGE SECTION のレコードは、`ADDRESS EIB(ADDRESS OF record)`、または `ADDRESS EIB(pointer)` の後の `SET ADDRESS OF record TO pointer` で EIB のアドレスを得ます（CICS TS 5.3 Application Programming Reference SC34-7402-00、38-39 ページ）。
- そのようなレコードの各名前は、そのバイトが覆う EIB のフィールドを使います。表の中では表全体が覆うフィールドです。
- 次の場合は、どのフィールドを読むか分からないため拒否します：ポインタをほかの用途に使う場合（転記、受け渡し、比較、LINKAGE SECTION にある、GLOBAL または EXTERNAL。それを再定義する項目を通しても同じ）、そのようなレコードの `ADDRESS OF` をほかの用途に使う場合、そのようなレコードが GLOBAL または EXTERNAL の場合、トランスレータの `DFHEIBLK` 全体を、`CALL` が BY REFERENCE で渡す引数以外で使う場合。
- `CALL` が BY REFERENCE で渡す引数として EIB またはそのフィールドを受け取るプログラムは、呼び出しのときに確認します。そのパラメータを通して読む部分は EIB の中の位置で判定し、入力の記述に必要です。`NOLINKAGE` で自分の `DFHEIBLK` を持つ CICS 用のプログラムでも、CICS 用ではないプログラムでも同じです。
  - EIB 全体：`USING DFHEIBLK`、または先頭バイトから EIB に重ねたレコード。
  - 1 つのフィールド、またはフィールドの先頭から始まる一部：`USING EIBTRNID`、`DFHEIBLK(9:4)`。バイトはそのフィールドから数えるので、フィールドより長いパラメータは後に続くフィールドも必要です（`EIBTRNID` から 8 バイトなら `EIBTASKN` も必要）。
  - 呼び出しのときに拒否：フィールドの先頭から始まらない一部（`DFHEIBLK(10:3)`、`EIBTRNID(2:3)` など）。ただし、プログラムがそのパラメータを通して読むバイトが分かる場合に限ります。分からない場合（次の項目）は拒否せず、すべてのフィールドが必要です。
  - 何を読むか分からない場合は、引数がどこから始まっても EIB のすべてのフィールドが必要です：GLOBAL のパラメータ（含まれるプログラムも読むため）と、プログラムがアドレスを取るパラメータ（そこから前のフィールドにも届くため。`EIBTRNID` から `SET ... DOWN BY 8` は `EIBTIME`）。添字と部分参照は常に検査されるので、その項目の外には届きません。
- 実行時に拒否：EIB、そのフィールドまたはその任意の一部を、この実行のプログラムではないルーチン、またはメソッドに BY REFERENCE で渡す場合。そこで何を読むか分からないのですべてのフィールドが必要になりますが、決して分からないフィールドがあります（`EIBATT` など APPC 用のもの）。
  - DL/I（`CBLTDLI`、`AIBTDLI`）、Pro*COBOL の SQLLIB、単体テストのルーチンの `CALL`。名前がリテラルでも項目でも同じです。EIB を受け取ったパラメータをさらに渡す場合も同じです。
  - そのような引数を持つ `INVOKE`。メソッドを探す前に拒否します。`INVOKE` での `DFHEIBLK` 全体は実行前に拒否します（上記を参照）。
  - 拒否しないもの：BY CONTENT と BY VALUE（ルーチンはコピーを受け取り、呼び出し側のフィールドの使用はそれ自身の使用として確認します）、何でもない名前（`missing = true`）の `CALL`（何も読まず `ON EXCEPTION` に行きます）、CICS なしの実行。
  - これも拒否しないもの：入力の記述が記すルーチンを `CALL`、`LINK`、`XCTL` で呼ぶ場合。項目を設定するだけで引数を読まないので、EIB のフィールドは必要ありません。`CALL 'SUB' USING DFHEIBLK DFHCOMMAREA` の代役は実行されます。
  - 実行前に拒否：値として渡す EIB のアドレス。どこであれ EIB のフィールドの `ADDRESS OF`（`BY VALUE ADDRESS OF EIBTRNID`）、`ADDRESS EIB` から得たポインタを BY REFERENCE または BY VALUE で渡す場合、EIB のアドレスを得たレコードの `ADDRESS OF`（上記のレコードの項目と同じ）。

テスト：`crates/cobaltite-rules/tests/cics_translator.rs`（各オプション）、`crates/cobaltite-interp/tests/cics_options.rs`（`LINKAGE`、`NOLINKAGE`、`DLI`、`EXECDLI` がプログラムに与える効果、`NOLINKAGE` での `CALL`、`LINK`、`XCTL`、EIB に重ねたプログラム自身のレコード、実行の外に渡す EIB）、`crates/cobaltite-semantics/tests/calls.rs`（`commareas_with_nolinkage_apg_page_91_hrcorhcpre04`）、コンパイルして run と比べる `apps/cobaltite-cli/tests/compile/cics-nolinkage-mf.cbl`、`cics-eib-argument-mf.cbl`、`cics-eib-field-mf.cbl`、`cics-eib-inside-mf.cbl`、`cics-eib-down-mf.cbl`、`cics-eib-before-mf.cbl`、`cics-eib-outside-mf.cbl`、`cics-eib-on-mf.cbl`、`cics-eib-unit-mf.cbl`、`cics-eib-sqllib-mf.cbl`、`cics-eib-invoke-mf.cbl`、`cics-eib-xctl-mf.cbl`。

### NOLENGTH

`NOLENGTH` のとき、`LENGTH` を省き、データ域を持つコマンドは拒否します。CICS は長さを受け取れないためです。`LENGTH` のあるコマンドと、データ域のないコマンドは、既定値の `LENGTH` と同じく実行します。

- `NOLENGTH` は「instructs the translator not to generate a default length if the LENGTH option is omitted」（CICS TS 5.3 Application Programming Guide SC34-7401-00、91 ページ）。
- トランスレータは「defaults certain lengths, if the NOLENGTH translator option is not specified. This means they are optional in programs that specify data areas. In C, all LENGTH options must be specified」（Application Programming Reference SC34-7402-00、10 ページ）。
- データ域は `FROM`、`INTO`、`COMMAREA`、`BINARY`、`VALUE`、`SYMBOLLIST`、`STATUSTEXT`、`HTTPHEADER`、`FORMFIELD`、`QUERYPARM` で、それぞれのページにある長さのオプションを持ちます：一般には `LENGTH` か `FLENGTH`。`WEB` のコマンドでは `FROM` の `FROMLENGTH`、`STATUSTEXT` の `STATUSLEN`（または `LENGTH`）、`VALUE` の `VALUELENGTH`、`HTTPHEADER`、`FORMFIELD`、`QUERYPARM` の `NAMELENGTH`。`DOCUMENT CREATE` の `SYMBOLLIST` は `LISTLENGTH`。`SEND TEXT` の `TEXT` はコマンドの語で、データ域ではありません。
- `LENGTH` のない `ENQ` と `DEQ` の `RESOURCE` は域のアドレスです（APR 200 ページ）。そのためこれらのコマンドは拒否しません。
- `LENGTH` を持たないコンテナのコマンドの `FLENGTH` も、省くと拒否します。ページは「certain lengths」としか述べず、`NOLENGTH` のときトランスレータが `FLENGTH` を生成するかどうかを示していないためです。
- `FROM`、`MAPONLY`、`LENGTH` のない `SEND MAP` も拒否します。このときデータ域は「defaults to the name of the map suffixed with an O」（APR、`SEND MAP`）ですが、`NOLENGTH` のときトランスレータがその長さを生成するかどうかを示すページはありません。
- テスト：`nolength_apg_page_91_apr_page_10`、`length_and_nolength_cics_ts_apg_pages_89_91_96`。

### CICSECM の FUNCTION と OPTION

`CICSECM` の `FUNCTION` と `OPTION` は、Enterprise Developer のプリプロセッサがサポートしないコマンドとオプションをどう扱うかを決めます。`FUNCTION=NOOP` と `FUNCTION=ABEND` はそのとおりに実行します。`OPTION` は受け付けますが、ここでは何も変えません。`OPTION` が対象としうるオプションは、いずれにしても拒否するためです。

- `FUNCTION=NOOP` は、サポートされない関数を「コメントとして扱う」（HRCORHCPRE02）。ここでは何もしません。
  - サポートされないコマンドは、[cics-support.tsv](../../../reference/README.md) で「command not supported」とされた 237 個です。`ROUTE`（HRRHCAPIAR0Q）、`DELETE COUNTER`（HRRHCAPIAD0C）、GUID-8E9BC9BF の SPI コマンドなどがあります。
  - Enterprise Developer がサポートしても Cobaltite が実行しないコマンド（`INQUIRE FILE`、HRRHCAPISI0R など）は、引き続き拒否します。
- `FUNCTION=ABEND` は、サポートされない関数を「実行時に異常終了する」ようにします（HRCORHCPRE02）。異常終了コードは `FUNC` です：「サポートされていない CICS API 関数を要求すると、FUNC 異常終了コードが発行されます」（Enterprise Developer 11.0 の HCOMCMDEVES009）。ここではそのコマンドを実行したときに `ABEND ABCODE('FUNC')` と同じく異常終了します。`RESP` や `NOHANDLE` は異常終了を止めません。
- `OPTION=NOOP`、`IGNORE`、`ABEND` は、プリプロセッサがサポートしないオプションに働きます。`OPTION` がなければ、そのようなオプションはコンパイラ エラーです（HRCORHCPRE05）。メッセージは 3 種類のオプションを区別しています：
  - 「option is ignored」（COBEC0019I、COBEC1214I）：`OPTION` の有無にかかわらずコメントとして扱われます。cics-support.tsv で 構文チェック とされたオプションで、ここでも何もしません。
  - 「option not supported」（COBEC0020W、COBEC1213E）：`OPTION` に従い、コメント、異常終了、または no-op になります。cics-support.tsv にはこうしたオプションの行がありません。構文許容 はサポートされないコマンドのオプションにしかありません。
  - 「is not a valid option」（COBEC0021E、COBEC1210E）：エラーです。
- つまり、サポートされるコマンドのオプションで `OPTION` が対象とするものを挙げたページはありません。Cobaltite が実行するのにそのコマンドのページにないオプション（[下記](#micro-focus-の-enterprise-developer)を参照）は、有効でないかサポートされないかのどちらかですが、どちらかを示すページはありません。そのため Micro Focus では `OPTION` の有無にかかわらず拒否します：`DEQ` の `UOW`（HRRHCAPIAD0K）、`GET CONTAINER` の `BYTEOFFSET`（HRRHCAPIAG0F）、`GETMAIN` の `EXECUTABLE`（HRRHCAPIAG0I）、`READNEXT`、`READPREV`、`REWRITE` の `NOSUSPEND`（HRRHCAPIAR02、HRRHCAPIAR03、HRRHCAPIAR0P）。IBM では CICS の API リファレンスのとおりに扱います。
- 後の `CICSECM` は、指定しないものをそのまま残します。`NOCICSECM` は既定値に戻します。
- テスト：`cicsecm_function_hrcorhcpre02_hcomcmdeves009`、`unlisted_options_cobec1210_cobec1213_hrcorhcpre05`、`cicsecm_function_and_option_hrcorhcpre02_05`。

## 仕組み

#### プログラムと条件

- タスクに EIB は一つです。`LINK` の後、プログラムは再び自分の `EIBCALEN` を持ちます。
- `LENGTH(18446744073709551616)` のように 8 バイトに収まらないコマンドの数値は、リテラルと定数を `+`、`-`、`*` で組み合わせたものであれば実行前に拒否します。それ以外では、プログラムはそのコマンドで終了します。コマンドの数値での `/` はサポートせず、実行前に拒否します。
- `LINK` と `XCTL` はそれぞれ、新しい記憶域を持つプログラムを得ます。`CALL` が開始させるプログラムは、CICS なしの場合と同じく記憶域を保持します。そのプログラムも `EXEC CICS` を持つ場合、トランスレータがそれを必要とするので、最初に `DFHEIBLK` と `DFHCOMMAREA` を伴って呼び出さなければなりません。
- プログラムが処理する条件は、`CBLPSHPOP(ON)` の場合と同じく、それが呼び出すプログラムには及びません。含まれるプログラムが、それを囲むプログラムだけが処理する条件を持つ場合は拒否します。
- 処理されない条件は、そのアベンドでタスクを終了させます。たとえば `NOTFND` では `AEIM` です。これと `ABEND` は、そのプログラムの、またはそれを `LINK` で開始させたプログラムの `HANDLE ABEND LABEL` に行きます。COBOL 自体のエラー（数値でない数値など）は、CICS なしの場合と同じくプログラムを終了させ、そこには行きません。
- 既定の動作が続行である条件：`EOC`、`RDATT`、`WRBRK`、`RETPAGE`、`EXPIRED`、および `OVERFLOW`、`SIGNAL`、`SESSBUSY`、`SYSBUSY`、`RTEFAIL`、`RTESOME`（CICS TS 5.3 API リファレンス）。`ENDINPT` は `AEIH` で、`NOTALLOC` は `AEYY` でタスクを終えます（CICS/MVS 2.1.2 Messages and Codes、SC33-0514-2、1991、232 ページ）。既定の動作をどのページも示さない条件は、点 `UCI010` として拒否します（[根拠](../evidence/cics-mq.md#cics-and-dli-points-no-manual-settles)）。
- `HANDLE ABEND PROGRAM` は、そのプログラム（ソースの中にある必要があります）を、それを発行したプログラムのレベルで、そのレベルの COMMAREA とチャネルで実行します。CICS の「How it works: Abend exit code」（dfht2c00140）と「Creating a program-level abend program or routine」（dfhp3mh）のとおりです。
  - 出口はプログラムが動く前に非活動化されるので、その中のアベンドは上のレベルの出口に行きます。
  - その `RETURN` は上のレベルの `LINK` の後に戻り、最上位のレベルではタスクを正常に終了させます。
- `HANDLE ABEND CANCEL`（および `HANDLE ABEND` だけ）はそのプログラムの出口を無効にし、`HANDLE ABEND RESET` は再び有効にします。アベンドがその出口に行ったあとも、`HANDLE ABEND PROGRAM` で指定したプログラムの中でも同じです（SC34-7402-00 の 315 ページ、SC34-7401-00 の 372 ページ。例は[ガイド](../using/input/README.md#cics)）。どちらも、それを発行したプログラムの出口に対するもので、ほかのレベルの出口には影響しません。

#### 時刻とタスク

- `DELAY` は待ちません：記述された時刻が進みます。`TIME` または `UNTIL` があれば、プログラミングガイドの「Expiration times」（dfhp3mq）のとおり、その時刻まで進みます。
  - その時刻は現在時刻の前の午前 0 時より後のものです。
  - ただし現在時刻の前 6 時間以内（その午前 0 時より前でも）であれば期限切れで、`DELAY` は `EXPIRED` を起こし、プログラムが処理しなければ無視されます。
  - それより前の時刻は翌日のものです。
  - ちょうど 6 時間前の時刻は、ページが「within the previous six hours」としか述べていないため拒否されます。
- `START` が開始するタスクは、`transactions` がそのトランザクションのプログラムを示し、そのプログラムがソースの中にあれば、現在のタスクが終わった後に実行されます。そうでなければ、`RETURN TRANSID` と同じく書き出されるだけです。CSPG のチェーン要求もトランザクションを開始し（下の BMS を参照）、それはこれらのタスクより先です。
- 一度に実行されるタスクは一つです。次のタスクは、`INTERVAL`、`AFTER`、`TIME`、`AT` で最も早く期限が来るもので、同時に期限が来るものの中では最初に開始されたものです。
  - そのようなタスクをいつどの順で実行するかは API リファレンスが CICS に任せており、この順序は Cobaltite 独自の選択です。
  - 記述された時刻は、そのタスクの期限まで進みます。
  - `TIME` と `AT` は `DELAY` と同じく扱われ、期限切れの時刻ではタスクはすぐに開始されます。
- 各タスクは自分の EIB を持ち、`EIBTRNID` と `EIBTRMID` は `START` のものです。`EIBTASKN`、`EIBAID`、`EIBCPOSN` はわかりません。
  - その `RETRIEVE` は `START` が渡したものを一度受け取り、その後は `ENDDATA` です。`ASSIGN STARTCODE` は `S`、`FROM` があれば `SD` です。
  - タスクは `START` 時点のチャネルのコピーを受け取り、その場合 `RETRIEVE` と `ASSIGN STARTCODE` は拒否されます。
  - `TERMID` があればその `RECEIVE` は次の `input` を受け取り、なければ `SEND` と `RECEIVE` は拒否されます。
  - `SYNCPOINT ROLLBACK` は、それより前に `START PROTECT` が開始したものを取り消します。
  - タスクの終了は同期点です。処理されないアベンドは実行全体を終わらせ、まだ残っていたタスクも実行されません。
- `CANCEL REQID` は、`START` が開始したタスクを、その `START` がなかったかのように取り除きます。書き出されただけの `START` は、`CANCEL` も書き出すことで取り消されます。その `REQID` を持つ `START` がもうなければ `NOTFND` です。次の場合は拒否されます：
  - `REQID` がない場合（それは `POST` のためのものです）
  - まだコミットされていない `START PROTECT` の場合（API リファレンスはコミット後に `CANCEL` が取り消すとしか述べていません）
  - 同じ `REQID` を持つ `START` が複数ある場合（API リファレンスは一意であるべきとしています）

#### 記憶域とチャネル

- `LOAD` は、記述の `load` がそのプログラムについて持つもののコピーを返し、タスクの中での次の `LOAD` は同じコピーを返します。
  - `HOLD` がなければタスクの終了時に解放され、`HOLD` があれば次のタスクはそのときの状態のものを受け取ります。
  - ロードされていないものの `RELEASE` は `INVREQ` で `RESP2` は 6、プログラム自身では 5 です。
  - ソースの中のプログラムの `LOAD` は、そのロードモジュールの内容がわからないため拒否され、`ENTRY` も、その最初のビットがロードされるものの `AMODE` によるため拒否されます。
- `READQ TS` と `READQ TD` の `SET` は、データを入れた CICS の記憶域を返します。それがなくなったあとでそれを使うプログラムは失敗します。
  - `READQ TS` のものは次の `READQ TS` でなくなります（「valid until the next READQ TS command」）。
  - `READQ TD` のものは一時データキューに対する次のコマンドでなくなります（「retained until another transient data command is executed」）。
  - `LENGTH` は長さを受け取ります。`READQ TS` では必要で、`READQ TD` では拒否されます。API リファレンスが `INTO` の場合の `LENGTH` しか示していないためです。
- `RETRIEVE SET` は、それが指す記憶域がいつまで有効かを述べるものがないため拒否されます。
  - CICS TS 3.1、3.2、4.1、4.2、5.2、5.5、5.6、6.x の API リファレンスの「RETRIEVE」のページは `START` のデータがいつ解放されるかしか述べていません。
  - 3.2、4.1、4.2、5.2 のプログラミングガイド（publibfp.dhe.ibm.com の PDF SC34-6434、6818、6819、7022、7023、7158、7159、7266、7267）にもありません。
  - Web 検索で見つかった TXSeries 9.1 の INTO and SET のページ（[調査記録](#search-retrieve-set)）は「the minimum life of a SET buffer varies from command to command and is documented with each command」としていますが、`RETRIEVE` には書かれていません。
- `READ` の `SET` は、そのファイルの次の `READ` でなくなり、その `REWRITE`、`DELETE`、`UNLOCK` の後、`UPDATE` があれば `SYNCPOINT` の後にもなくなります（「valid until the next READ command for the same file or until completion of a corresponding REWRITE, DELETE, or UNLOCK command or a SYNCPOINT in the case of READ UPDATE SET」）。
- `READNEXT` と `READPREV` の `SET` は、そのブラウズで `SET` を持つ次のこれらのコマンドでなくなり、`ENDBR` や `SYNCPOINT` の後にもなくなります。`LENGTH` は長さを受け取り、必要ではありません。
- プログラムが使えるのは、開始時に渡された現在のチャネル、自分のリンクレベルが作ったチャネル、`DFHTRANSACTION` です。リンクレベルが作ったチャネルはその終了とともになくなります。
  - `LINK` はチャネルそのものを渡すので、呼び出したプログラムはその変更を見ます。`RETURN TRANSID` と `START` はコマンドの下にそのコンテナを書きます。
  - 文字のコンテナの CCSID は、最初の `PUT` の `FROMCCSID` か「the CCSID of the region」で、`GET` は `INTOCCSID` かリージョンの CCSID でデータを返します（PUT CONTAINER dfhp4_putcontainerchannel、GET CONTAINER dfhp4_getcontainerchannel）。
  - コードページは IANA の名前か CCSID です。CCSID が変わるデータは拒否されます（1200、1201、1202 の間を除く）。CICS は自身の表と「the z/OS conversion services」（dfhp3_dcprep）で変換し、それらを示すページがないからです。[コンテナの変換](#conversion-of-containers)を参照してください。
  - 入る以上のデータを残す `BYTEOFFSET` 付きの `GET CONTAINER` は、API リファレンスが `LENGERR` かどうかを示していないため拒否されます。
  - `check` は、コンテナを、それを受け取るプログラム、およびそのプログラムがさらに渡す先のプログラムと比較します。チャネルは、定数、値のわかる項目、またはそのコマンドの前に `ASSIGN CHANNEL` だけが値を設定した項目で示されている必要があります。最後のものが現行チャネル、つまりプログラムが起動されたときのチャネルです。
    - 「A program's current channel is the channel - if there is one - with which it was invoked」であり、その呼び出しの間は「does not change」です（「The current channel」、dfhp3_ch_curif）。
    - `ASSIGN CHANNEL` は「Returns the 16-character name of the current channel of the program, if one exists; otherwise blanks」です（ASSIGN、dfhp4_assign。「Discovering which containers were passed to a program」、dfhp3_ch_whichcon）。16 文字より短い項目は対象にしません。
    - 比較しないもの：そのコマンドの時点でほかの値を持ちうる項目と、プログラムが自分の現行チャネルに入れるコンテナ（その名前は呼び出し側しか知りません）。
    - テスト：`cobaltite-semantics` の `containers_passed_on_in_the_current_channel`。
- `GETMAIN` が与えた記憶域は、`FREEMAIN` またはタスクの終了まで、取得したプログラムの後も残ります。
  - 長さは CICS と同じく 16 の倍数に切り上げられます。`INITIMG` がなければゼロが入ります（CICS は内容を定めていません）。
  - 記憶域の上限は分からないため、領域が足りないかもしれない `GETMAIN` は拒否され、すでに返された記憶域の `FREEMAIN` も拒否されます。
- 作業域：
  - `ADDRESS CWA` は `assign` の `CWALENG` バイトを返します。最初はゼロで（システム初期設定パラメータ `WRKAREA`：「initially set to binary zeros」）、CWA は CICS がある限り存在するので、タスクから次のタスクへ保たれます。
  - `ADDRESS TWA` は `TWALENG` バイトを返し、タスクごとに最初はゼロです（「Transaction work area (TWA)」：「initialized to binary zeroes」）。
  - `ADDRESS TCTUA` は記述の `tctua` を返します。TCTUA に最初に何が入っているかを述べる CICS のページがないためです。`TERMID` なしに `START` が開始したタスクには TCTUA がなく、`TERMID` があれば拒否されます。記述には最初のタスクの TCTUA しかないためです。
  - 長さが 0 なら API リファレンスの「the null value, X'FF000000'」を返します。

#### ブラウズ

ページは API リファレンス 5.3（SC34-7402-00）のものです。「ガイド」は Application Programming Guide 5.3（SC34-7401-00）です。

- `READNEXT` は最後のレコードの次から続きます。`RIDFLD` を変えると、ブラウズはそこから始め直します。総称キーのブラウズでは、現在のキー長に入るバイトの変更だけが数えられます（460 ページ）。
- 総称キーのブラウズでの `READNEXT` の `KEYLENGTH`：別の長さはそれ以降の現在の長さになり、ブラウズを始め直します。0 は毎回最初のレコードから始めます。全長は何も変えません（459-460 ページ）。全長より大きければ `INVREQ` 25、0 より小さければ `INVREQ` 42 です（464 ページ）。総称キーのブラウズの `READPREV` は `INVREQ` 24 です（474 ページ）。
- `STARTBR` か `RESETBR` の X'FF' の後では、`READPREV` が最後のレコードを与え、`READNEXT` は `NOTFND` 80 です（457、466 ページ）。後から `RIDFLD` に入れた X'FF' も `READNEXT` では `NOTFND` 80 ですが、これを述べるページはありません。ブラウズの終わりでは `READNEXT` は `ENDFILE` 90 です。
- ブラウズ中の `NOTFND` の後は、`RIDFLD` に別のキーを入れるとそこから続きます（457、468 ページ）。`NOTFND` の後に CICS が何を保持しているかはどのページも述べていないので、結果がそれによって変わるところで実行は止まります。
- `READNEXT` か `READPREV` の `ILLOGIC` はブラウズを終わらせます（463、474 ページ）。次は `INVREQ` 34 か 41、`ENDBR` は `INVREQ` 35 です。`RESETBR` の `ILLOGIC` の後にブラウズが続くかどうかはどのページも述べていないので、それに対する以後のコマンドはどれも実行を止めます。通常書く `ENDBR` も同じです。`SYNCPOINT` とタスクの終わりはそのブラウズを終わらせます。

<a id="browses-which-changed"></a>

#### 止まる、または以前の Cobaltite と結果が違うブラウズと READ

| 影響を受けるプログラム | 以前の Cobaltite | 現在 | 対処 |
| --- | --- | --- | --- |
| 総称キーのブラウズ：二つの `READNEXT` の間に、`RIDFLD` の総称部分より後ろを変える。キーの残りへの `MOVE SPACES` など | 変えたキーから続いた：レコードが抜けたり、もう一度出たりした | 最後のレコードの次から続く | 別のところから始めるには、総称部分を変えるか `RESETBR` を使う |
| ループの毎回で `KEYLENGTH(0)` 付きの `READNEXT` | 続いた。ブラウズの長さが違えば止まった | 毎回最初のレコードから始まる：そのループは終わらない | 最初の `READNEXT` の後は書かない |
| `KEYLENGTH(0)` の後：`RIDFLD` の先頭バイトを変える、または `KEYLENGTH(1)` | そのキーの次から続いた。`KEYLENGTH(1)` は止まった | ページによってレコードが違うところで止まる（`UCI053`） | そのキーで `RESETBR` |
| `KEYLENGTH(0)` と `EQUAL` | 最初のレコード | 止まる（`UCI054`） | `GTEQ` |
| 別の `KEYLENGTH` 付きの `READNEXT` | 止まった | 動く、または `INVREQ` 25、42 | - |
| 入力順ファイル：`STARTBR`、`RESETBR`、または変えた `RIDFLD` のアドレスで始まるレコードがない。`GTEQ` の有無によらない | 次のレコード。最後のレコードより後ろでは `NOTFND` 80 | `ILLOGIC`、`RESP2` 110、異常終了 `AEIU`。`READNEXT` と `READPREV` の後ではブラウズは終わっている。`RESETBR` の後では、それに対する以後のコマンドがどれも止まる（`UCI056`）。`ENDBR` も同じ | レコードのアドレスを与える。ファイルにレコードがあれば 0 でもよい。`ILLOGIC` を調べるか処理する |
| 入力順ファイル：そのようなアドレスの `READ` | `NOTFND` 80、異常終了 `AEIM`。`GTEQ` 付きは止まった | `ILLOGIC`、`RESP2` 110。`GTEQ` の有無によらず同じ | `ILLOGIC` を調べるか処理する |
| レコードのない入力順ファイル：0 での `STARTBR` か `RESETBR` | `NOTFND` 80、異常終了 `AEIM` | `ILLOGIC`、`RESP2` 110、異常終了 `AEIU` | `ILLOGIC` を調べるか処理する。そこには正しいアドレスがなく、0 も正しくない |
| ブラウズ中の `NOTFND` の後、同じ `RIDFLD` か前の `RIDFLD` で続ける。X'FF' と `READNEXT` の後の `READPREV` も。キーの一覧の次のキーを与えるプログラムは影響を受けない | `NOTFND` の前のように続いた | ページからレコードが決まらないところで止まる（`UCI056`） | そのキーで `RESETBR`。X'FF' の後は `READPREV` から始める |
| X'FF' の後の `READNEXT`：`ENDFILE` を調べるか処理する | `ENDFILE` 90 | `NOTFND` 80 | `NOTFND` も処理するか、`READPREV` から始める |
| レコードのない番号の、`RRN` と `GTEQ` 付きの `READ` | 次のレコード | `NOTFND` 80 | `STARTBR` と `READNEXT` |
| ブラウズなしの `READPREV`：`RESP2` を調べる | 34 | 41 | 41 を調べる |
| 総称キーのブラウズで `KEYLENGTH` 付きの `READPREV` | 止まった、または `INVREQ` 24 | `INVREQ` 24 | - |
| 9 から 16 文字の一時記憶キューの名前 | 止まった | 動く。`EIBRSRCE` は最初の 8 文字 | - |
| `QUEUE` 付きの `START` の後の `EIBRSRCE` | キュー | トランザクション | トランザクションを調べる |
| `EIBRCODE`：`RECEIVE` の `EOC` の後、`RECEIVE` の ENDINPT、SYSBUSY、SESSBUSY、NOTALLOC、WRBRK、RDATT、NOPASSBKRD、NOPASSBKWR、IGREQCD、CBIDERR、PARTNERIDERR、NETNAMEIDERR、INBFMH、NOSTART、NONVAL の後、BMS の PARTNFAIL、INVPARTN、INVPARTNSET、UNEXPIN、IGREQCD の後 | `EOC` はバイト 0 の X'C2'、ほかはバイト 3 の `EIBRESP` | `EIBRCODE` の表のとおり（895-897 ページ） | 新しい値か `EIBRESP` を調べる |
| `EIBRCODE` を使うプログラムで、ファイルのコマンドの `ILLOGIC` か `cics.conditions` の `SESSIONERR` の後 | X'02' とゼロ。バイト 3 の `EIBRESP` | そのコマンドで止まる | `RESP` か `EIBRESP` を調べる |

止まる場合ごとの例と、代わりの書き方です。終わりのコメントは、それが与えるレコードです。入力の記述は次のとおりです：

```toml
format = 1

[cics]
transaction = "BR01"
terminal = "T001"

[[cics.files]]
name = "CUST"
key = { start = 1, length = 2 }
record-length = 5
records = ["A1aaa", "A2bbb", "C1eee"]

[[cics.files]]
name = "LOG"
entry-sequenced = true
record-length = 5
records = [{ rba = 0, record = "one  " }, { rba = 100, record = "two  " }]

[[cics.conditions]]
command = "RECEIVE ..."
condition = "SESSIONERR"
resp2 = 0
```

プログラムは次のように始まり、`GOBACK` で終わります：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BROWSES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC PIC X(5).
       01 K PIC X(2) VALUE 'A1'.
       01 PLACE PIC S9(8) COMP VALUE 0.
       01 R PIC S9(8) COMP.
       PROCEDURE DIVISION.
```

**`UCI053`**：`KEYLENGTH(0)` の後の別の先頭バイト。現在のキー長は 459 ページではゼロ、ガイド（595-597 ページ）では 1 なので、次のレコードは `A2bbb` か `C1eee` になります：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'C1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: READNEXT after KEYLENGTH(0), with another first byte in RIDFLD or with KEYLENGTH(1), as the pages of CICS give the current key length then as 0 and as 1, and the next record differs
```

代わりに：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'C1' TO K
           EXEC CICS RESETBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(1) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> C1eee
```

**`UCI054`**：`KEYLENGTH(0)` と `EQUAL`。結果は「unpredictable」です（459、694 ページ）：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) EQUAL END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: KEYLENGTH(0) with EQUAL in a browse, whose results are unpredictable
```

代わりに：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> A1aaa
```

**`UCI056`**：`NOTFND` の後に前のキーへ戻す。次のレコードは `A1aaa` か `A2bbb` になります：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'D1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                RESP(R) END-EXEC
           MOVE 'A1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: READNEXT after NOTFND in the same browse, where the next record depends on what CICS holds then, which no page says
```

代わりに：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'D1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                RESP(R) END-EXEC
           MOVE 'A1' TO K
           EXEC CICS RESETBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> A1aaa
```

**`UCI056`**：`RESETBR` の `ILLOGIC` の後の、そのブラウズへのどのコマンドも：

```cobol
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           MOVE 50 TO PLACE
           EXEC CICS RESETBR FILE('LOG') RIDFLD(PLACE) RBA RESP(R)
                END-EXEC
           EXEC CICS ENDBR FILE('LOG') END-EXEC
```

```
not supported: ENDBR after ILLOGIC of RESETBR in the same browse, as no page says whether that ends the browse
```

代わりに、別の `REQID` を使い、最初のブラウズには `ENDBR` を書きません：

```cobol
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           MOVE 50 TO PLACE
           EXEC CICS RESETBR FILE('LOG') RIDFLD(PLACE) RBA RESP(R)
                END-EXEC
           MOVE 100 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA REQID(1)
                END-EXEC
           EXEC CICS READNEXT FILE('LOG') INTO(REC)
                RIDFLD(PLACE) RBA REQID(1) END-EXEC
           EXEC CICS ENDBR FILE('LOG') REQID(1) END-EXEC
      *> two
```

**`AEIU`**：レコードのないアドレス（CICS/MVS 2.1.2 Application Programmer's Reference、SC33-0512-1、80 ページ）：

```cobol
           MOVE 50 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
```

```
the task ends with the abend AEIU: ILLOGIC after STARTBR FILE('LOG') RIDFLD(PLACE) RBA
```

代わりに、ファイルの先頭から：

```cobol
           MOVE 0 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           EXEC CICS READNEXT FILE('LOG') INTO(REC)
                RIDFLD(PLACE) RBA END-EXEC
      *> one
```

**`ILLOGIC` の後の `EIBRCODE`**：

```cobol
           MOVE 50 TO PLACE
           EXEC CICS READ FILE('LOG') INTO(REC) RIDFLD(PLACE) RBA
                RESP(R) END-EXEC
           IF EIBRCODE(1:1) = X'02' MOVE 'NONE' TO REC END-IF
```

```
not supported: ILLOGIC in a program which uses EIBRCODE, as its bytes 1 to 4 have the codes of VSAM (figure 10 of EIBRCODE in the API reference), which are not known here
```

代わりに：

```cobol
           MOVE 50 TO PLACE
           EXEC CICS READ FILE('LOG') INTO(REC) RIDFLD(PLACE) RBA
                RESP(R) END-EXEC
           IF R = DFHRESP(ILLOGIC) MOVE 'NONE' TO REC END-IF
      *> NONE
```

**`SESSIONERR` の後の `EIBRCODE`**：

```cobol
           EXEC CICS RECEIVE INTO(REC) RESP(R) END-EXEC
           IF EIBRCODE(1:1) = X'D2' MOVE 'NONE' TO REC END-IF
```

```
not supported: SESSIONERR of the description of the input in a program which uses EIBRCODE, as its bytes 1 and 2 tell the cause (figure 6 of EIBRCODE in the API reference), which the description does not give
```

代わりに：

```cobol
           EXEC CICS RECEIVE INTO(REC) RESP(R) END-EXEC
           IF R = DFHRESP(SESSIONERR) MOVE 'NONE' TO REC END-IF
      *> NONE
```

#### 値と文字

- `RESP2` は、その条件について API リファレンスにあるものです。
- バイトは、プログラムのほかの部分と同じく ASCII または UTF-8 であり、EBCDIC ではありません。そのためファイルはこの順序で、`DFHAID` のキーは 3270 と同じ文字ですが、バイトは異なります。`PF22` と `CLRPARTN` には ASCII のものがありません。
- 組み込みの登録集は `DFHBMSCA` の値を持ちません。それを使うプログラムには IBM の登録集が必要です。
- コマンドが実行時に与える名前（`PROGRAM`、`FILE`、`QUEUE`、`MAP`、`MAPSET`、`TRANSID`、`CHANNEL`、`CONTAINER` など）は、その文字のソースのエンコーディング（`--encoding`）でのバイトで、CALL が与える名前と同じです（HRLHLHPDF902）。
  - そのため Shift_JIS や EUC-JP で読んだプログラムの `LINK PROGRAM('日本語')` は、その PROGRAM-ID のプログラムを見つけます。記述にある日本語名のキューやファイルも、その文字で見つかります。
  - エンコーディングの文字でないバイトは、コマンドが何かをする前に、オプションとバイトを示して拒否されます（`not supported: PROGRAM of EXEC CICS LINK: bytes X'81FD' at offset 0 are no character of Shift_JIS`）。U+FFFD としては読まず、別の名前の `PGMIDERR` や `NOTFND` にはなりません。
  - テスト `cics_names_*`（crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs）。
- CICS がプログラムのデータに入れるものも、リテラルと同じくソースのエンコーディングです：記述のテキストと、CICS が与える名前です。
  - `cics` のテキスト（`commarea`、`input`、`retrieve`、`files`・`ts`・`td` のレコード、`tctua`、`load`、`templates`）は、その文字のそのエンコーディングでのバイトです。そのため `records = ['日本ABCD']` は Shift_JIS と EUC-JP で 8 バイトで、レコードの長さとキーの位置はそのバイトで数えます。`{ hex = "..." }` はそのままです。
  - ASCII でないテキストは、プログラムが分かったとき、タスクの開始前に読み直します。ASCII だけの記述はどのエンコーディングでも同じです。合わないレコードはそのとき報告されます（UTF-8 でも）。
  - `cics.assign` の値と入力の `values` も、同じバイトで項目に入ります。
  - `ASSIGN PROGRAM`、`INVOKINGPROG`、`RETURNPROG`、`CHANNEL` はそのバイトで名前を与えます（dfhp4_assign、CALL と同じく HRLHLHPDF902）。`RETRIEVE` は `RTRANSID`、`RTERMID`、`QUEUE` の名前（dfhp4_retrieve）、`EIBTRNID`、`EIBTRMID` はトランザクションと端末です。`EIBRSRCE`、`EIBDS`、`EIBREQID` には、コマンドが与えた名前のバイトが入ります。一時記憶キューの名前は、`EIBRSRCE` には最初の 8 バイトだけが入り（API リファレンス 5.3、904 ページ）、最後が文字の半分になることがあります。
  - エンコーディングにコードがない文字（Shift_JIS の 한）や、コードが複数ある文字（∪ は Shift_JIS の X'81BE' と X'879B'）は、タスクの開始前、またはコマンドが何かをする前に、その文字を示して拒否されます：`not supported: text has '한', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`。
  - そのバイトで CICS が与える長さ（`ASSIGN PROGRAM` は 8）より長い名前は拒否されます：`日本語` は Shift_JIS で 6 バイト、UTF-8 では 9 バイトです。
  - 記述の名前もこのバイトで数えます：`transaction`、`terminal`、`rtransid`、`rtermid` は最大 4 バイトで、`'端末'` は Shift_JIS と EUC-JP では入りますが、UTF-8 では入りません（`terminal has 4 bytes at most in the encoding of the source`）。`transactions`（4）、`load`（8）、`templates`（48）の名前も同じです。EIB のフィールドに入らないテキストは切り詰めず拒否します。
  - オペレーターがマップに入力するもの（入力の `values`、dfhp4_receivemap）もこのバイトです：`LENGTH=4` のフィールドの `'日本'` は Shift_JIS で X'93FA967B' で、NAMEL は 4 です。CSPG のチェーン要求（`C/取引`）のトランザクションもこのバイトで、最大 4 バイトです。エンコーディングの文字でない入力バイトは、要求を送る ENTER では拒否し、ほかのキーでは 16 進で示します（`PF3 X'81FD'`）。
  - ソースが異なるエンコーディングで読まれたプログラムどうしは、`cics` のテキストを一度だけ読むため、タスクの開始前に拒否されます：`not supported: EXEC CICS with programs whose sources are read in different encodings`。
  - `cics.web` の要求もこのバイトです。CICS は「in the EBCDIC code page specified by the LOCALCCSID」で与えるからです：`WEB EXTRACT` は `HOST`、`HTTPMETHOD`、`HTTPVERSION`、`PATH`、`QUERYSTRING`（dfhp4_webextract、HRRHCAPISE0I）、`WEB READ` と `WEB READNEXT` はヘッダーと照会ストリングを与え、長さはそのバイトで数えます：`path = '/日本'` は Shift_JIS で 5 です。コードが 1 つでない文字は、その文字を示して拒否します。名前の大文字と小文字を区別しないのは 1 バイトの文字だけです：`QUERYPARM('ヂ')`（X'8361'）は `ア`（X'8341'）を見つけません。
  - `web.body` は UTF-8 のままです：クライアントが送るものだからです。
  - ないプログラムが `LINK` で設定するもの（記述の `calls`、dfhp4_link）は、CALL と同じくこのバイトで COMMAREA に入ります（[input.md](../using/input/README.md#texts-of-the-description)）。
  - NAMEL は DBCS 文字のフィールドでもバイトを数えます。これは LENGTH と GINIT からの推論です：そこでの NAMEL の単位を述べるページはなく、フィールドとその初期値はバイトで数えます（`LENGTH`「1-256 bytes」、SC34-7402-00 p. 940；`GINIT`「the number of bytes in the string (that is, not the number of DBCS characters)」、p. 939；Enterprise Developer の CASXB0012E「When PS=8, LENGTH= must be even」）。検索の記録：[evidence.md](../evidence/cics-mq.md#bms-namel-dbcs)。
  - テスト `cics_texts_*`（crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs）、コンパイルのケース `cics-texts-shift-jis-mf`（apps/cobaltite-cli/tests/compile）。
- `--dialect ibm` も ASCII で実行します。データを EBCDIC にするのは Micro Focus の `CHARSET"EBCDIC"` だけです（下記）。

#### `CHARSET"EBCDIC"`

`CHARSET"EBCDIC"`（`DIALECT"ENTCOBOL"` などメインフレームの方言が設定します）では、EXEC CICS の一部が CICS TS と同じく EBCDIC で実行されます。文字が名前と CICS の設定するテキストだけであるコマンドです。残りは、入力の記述から読むものや出力に書くものが変換されないので、プログラムの実行前に拒否します。

- 根拠：
  - CICS TS は EBCDIC で動きます。EIBDATE と EIBTIME は `PIC S9(7) COMP-3`、EIBCALEN は `PIC S9(4) COMP` です（EIB fields、CICS TS 5.3 Application Programming Reference SC34-7402-00、付録 A）。
  - Enterprise Server のリージョンは `MF_CHARSET=E` で EBCDIC になり、そのプログラムは同じ `CHARSET` でコンパイルする必要があります（Enterprise Developer 11.0 の HCOMCMJCLOS027）。`CHARSET"EBCDIC"` はデータとリテラルを EBCDIC にします（HRCDRHCDIR1T）。
- 実行するコマンド：`ABEND`、`ADDRESS`（`TCTUA` なし）、`ASKTIME`、`ASSIGN`、`DELAY`、`DEQ`、`ENQ`、`FORMATTIME`、`FREEMAIN`、`GETMAIN`、`HANDLE ABEND`、`HANDLE AID`、`HANDLE CONDITION`、`IGNORE CONDITION`、`LINK`、`POP HANDLE`、`PUSH HANDLE`、`RETURN`、`SYNCPOINT`、`XCTL`。
  - EIBTRNID、EIBTRMID、EIBRSRCE、EIBDS、EIBREQID は EBCDIC なので、`EIBTRNID = 'CU01'` が成り立ち、その先頭バイトは `X'C3'` です。
  - EIBAID はメインフレームの `DFHAID` のバイトです。ENTER は `X'7D'`、PF3 は `X'F3'`。
  - `ASSIGN` と `FORMATTIME` が設定するものは EBCDIC で、`cics.assign` のテキストも同じです（ASCII のみ、英数字項目へ）。`cics.assign` の数は `MOVE` と同じように入れるので、ゾーン数字は `X'F0'` から `X'F9'` です。
  - 名前（`PROGRAM`、`ABCODE` など）は ASCII に変換して探します。
  - パック形式と 2 進のフィールドは ASCII と同じで、`COMMAREA` はそのまま渡します。
  - 記述だけが伝えるプログラムへの `LINK` と `XCTL`：設定するものはすべてのデータと同じく EBCDIC です（テキストは変換し、ゾーン数字は `X'F0'` から `X'F9'`）。存在しないプログラムは `PGMIDERR` です。
- 拒否するもの（それぞれ理由付き）：
  - ほかのすべてのコマンド（ファイル、TS と TD のキュー、端末と BMS、`START` と `RETRIEVE`、`LOAD`、コンテナー、スプール、ドキュメント、Web）と `ADDRESS TCTUA`。プログラムのコンパイル時に拒否します。
  - `cics.commarea`、および ASCII 以外を含む `cics.transaction` または `cics.terminal`。プログラムの開始前に拒否します。
  - キー `PF22` と `CLRPARTN`（`DFHAID` での文字 `X'4A'` と `X'6A'` が ASCII にない）。
  - `EXEC DLI` と記述の `ims`（`CALL 'CBLTDLI'` も）。[DL/I](dli.md) を参照。
- `run` とコンパイルしたプログラムは同じことをします（`apps/cobaltite-cli/tests/compile` の `cics-ebcdic-mf` と `cics-link-described-ebcdic-mf`）。

## BMS マップセット

`mapsets` のマップセットのマクロ DFHMSD、DFHMDI、DFHMDF は、BMS と同じように読まれます。Enterprise Developer 11.0 にはそのオペランドのページがなく、ローダー（CASXB）とコンパイラー（BMSCH、BMSCM）のメッセージしかないので、オペランドの意味は IBM の CICS TS のページによります：DFHMSD（dfhp47j）、DFHMDI（dfhp47g）、DFHMDF（dfhp473）、「Writing BMS macros」（dfhp3cf）、「Building the output screen」（dfhp3c3）。

#### マップセットのソース

ソースはアセンブラーの規則どおりです。

- ラベルは 1 桁目、その後にマクロとオペランドが 71 桁目まで続き、オペランドは引用符の外の最初の空白で終わります。
- 72 桁目のマークは次の行の 16 桁目に続くことを示し、引用符の中のテキストは常にそこから続きます（dfhp3cf）。
- 二重の引用符と `&` は 1 つを表します。
- 注釈は 1 桁目に `*` があります。

Micro Focus と同じく：

- 引用符の外の小文字は大文字とします（CASXB0032）。
- 継続行は 2 桁目から 16 桁目のどこで始まってもかまいません（CASXB0027）。
- 空行は無視し（CASXB0033）、`TITLE`、`EJECT`、`SPACE`、`PRINT` も無視します（CASXB0003）。
- 1 つのファイルにはマップセットが 1 つだけで、`DFHMSD TYPE=FINAL` で終わり（CASXB0002）、これは DFHMDI に書いてもよく（CASXB0058）、そのラベルは別のものでもかまいません（BMSCH1040W、警告のみ）。
- `LENGTH` より長い `INITIAL` は切り詰めます（BMSCH1083W）。
- DFHMSD と DFHMDI の両方に `CTRL` があれば DFHMDI のものは無視します（CASXB0049）。

#### マップセットのエンコーディング

マクロのファイルはマップセットの `encoding` が示すエンコーディングで読み、それがなければ UTF-8 です。引用符の中のテキストは、ファイルにあるバイトのまま画面に書かれます。

- 71 桁目と 72 桁目はファイルのバイトで、アセンブラーと同じです（dfhp3cf）。
- 次のものは、行とバイトを示して拒否されます：
  - エンコーディングの文字でないバイト；
  - バイトが 71 桁目と 72 桁目の両方にある文字。72 桁目が行を継続するかどうかがわからないためです；
  - `INITIAL` の文字を二つに切る `LENGTH`（BMSCH1083W は `INITIAL` を `LENGTH` に切り詰めますが、半分の文字をどうするかを示すページはありません）；
  - 引用符の外、`PICIN`、`PICOUT`、`XINIT` にある ASCII でないバイト。
- `XINIT` はエンコーディングによらずバイトです。
- ソースをマップセットと別のエンコーディングで読むプログラムは、`INITIAL` が ASCII でないマップを送れません。そのバイトはプログラムがその文字に持つバイトではないので、`SEND MAP` は両方のエンコーディングを示して拒否されます。`encoding` が `--encoding` と同じなら、画面にはその文字が出ます。
- `{ source = "..." }` は、その文字の `encoding` でのバイトです。エンコーディングにない文字や、複数のバイト列が表す文字は拒否されます。
- 画面は複数バイトの文字をその文字として 2 桁幅で示し、文字でないバイトは空白にします。行の終わりから次の行に続く文字も空白です。
- 各フィールドは、その属性バイトから次の属性バイトまでを単独で読みます。プログラムが持つそのデータのテキストと同じです。
- テスト `macros_in_shift_jis_and_euc_jp_dfhp3cf` と `what_the_bytes_of_macros_cannot_be_dfhp3cf_bmsch1083w`（crates/cobaltite-description）、`cics_names_mapset_*`（crates/cobaltite-interp）。

ISO-2022-JP のマップセットは、バイトだけでなく文字で読みます。そのバイトはどれも ASCII のバイトだからです：日は ESC $ B、F|、ESC ( B です（WHATWG Encoding Standard 12.2.1 "ISO-2022-JP decoder"）。

- 漢字やエスケープシーケンスのバイトは、引用符、コンマ、英字ではありません：`INITIAL='挨穐'`（ESC $ B 0' 0, ESC ( B）は一つのテキストです。
- 引用符の外や `XINIT` にある漢字は ASCII でないものとして、その文字とバイトを示して拒否されます。
- 71 桁目と 72 桁目にある文字と同じく拒否されます（`UCI001`）：72 桁目のエスケープシーケンスと、1 桁目から 71 桁目が ESC ( B でなく ESC $ B の後で終わる行。
- 文字を切るものと同じく拒否されます（`UCI002`）：エスケープシーケンスを切る `LENGTH`（メッセージはエスケープシーケンスと示します）と、`'日本'` に対する `LENGTH=5`。これは ESC $ B と日を残し、それを終える ESC ( B を残しません。
- ほかのエンコーディングと同じく、ソースを別のエンコーディングで読むプログラムは漢字のある `INITIAL` を送れません。
- ISO-2022-JP のプログラムの画面は、漢字をそのバイトの英字ではなく漢字として示し（日本は `$BF|K\` ではありません）、エスケープシーケンスはそれが占める 3 つの位置の空白にします。各フィールドは ASCII から読むので、行の終わりの ESC $ B は次の行の漢字とともに読み、ESC $ B の後で切れたフィールドが次のフィールドを漢字にすることもありません。
- このようなプログラムの `WEB READ` と `WEB STARTBROWSE` の名前は文字で比べます：`HTTPHEADER('メ')`（ESC $ B %a ESC ( B）は `チ`（ESC $ B %A ESC ( B）を見つけません。照会ストリングの対を区切り、エスケープを示すのは ASCII の文字だけです：`界`（ESC $ B 3& ESC ( B）と `ア`（ESC $ B %" ESC ( B）は `チ=1&界=4&ア=5` の名前です。
- テスト `initial_in_iso_2022_jp_cut_by_length_bmsch1083w_whatwg_12_2_1`、`column_72_in_iso_2022_jp_dfhp3cf_whatwg_12_2_1`、`kanji_bytes_of_ascii_in_iso_2022_jp_dfhp473_whatwg_12_2_1`、`initial_in_iso_2022_jp_for_a_program_in_shift_jis_dfhp3cf`（crates/cobaltite-description）、`screen_shown_in_iso_2022_jp_whatwg_12_2_1` と `screen_shown_character_across_lines_dfhp3cf`（crates/cobaltite-description）、`points_no_manual_settles_dfhp473`、`cics_names_mapset_in_iso_2022_jp_for_shift_jis_is_refused_dfhp3cf`、`cics_names_mapset_in_iso_2022_jp_shown_as_kanji_dfhp3cf_whatwg_12_2_1` と `description_texts_web_names_in_iso_2022_jp_fold_only_single_bytes_dfhp4_webread_whatwg_12_2_1`（crates/cobaltite-interp）、コンパイルしたプログラム `cics-iso-2022-jp-mf` と `cics-web-names-iso-2022-jp-mf`（apps/cobaltite-cli/tests/compile）。

ほかのマクロ（`COPY` など）はエラーで、メッセージにあるエラーもエラーです：

- DFHMSD や DFHMDI にラベルがない
- 同じ名前のマップやフィールドが 2 つある
- マクロの順序が違う
- `POS` がマップの外にある

#### シンボリックマップとマップの位置

- シンボリックマップは `FROM` のレコードです。12 バイトの TIOA 接頭部（Micro Focus は常に持ちます、CASXB0035）、その後ラベルのある各フィールドとその各 `OCCURS` について、長さ（2 バイト）、属性バイトまたはフラグバイト、`DSATTS` の拡張属性（Micro Focus の順序 C、P、H、V、U、M、T、GUID-F62B3657）、`LENGTH` または `PICIN` と `PICOUT` の長さのデータです。長さの違うレコードはエラーです。
- マップは `LINE` と `COLUMN` に置かれ、`JUSTIFY=RIGHT` では右端から数え、`JUSTIFY=BOTTOM` では最下部に置かれます（dfhp47g）。
  - それらがなければ 1 行目の 1 桁目です。IBM のページにはそう書かれていませんが、IBM Rational Developer の BMS マップエディターは `COLUMN=1` をデフォルトとして書き、z390 の zCICS も `LINE=1` と `COLUMN=1` とします。
  - `JUSTIFY=LEFT` がデフォルトです（dfhp332）。
  - `POS` はマップ内の属性バイトの位置で、データはその後です。行の終わりを越えるフィールドは次の行に続きます。

#### 画面に書かれるもの

画面に書かれるものは dfhp3c3 のとおりです。

- `ERASE` がなければ画面はそれまでの内容を保ちます。タスクの開始時には消去されています。
- `ERASEAUP` は保護されていないフィールドをヌルにし、`FRSET`（またはコマンドに書き込み制御文字のオプションがないときの `CTRL=FRSET`）は変更データタグをオフにします。
- 各フィールドの属性バイトは、X'00'、X'80'、X'02'、X'82' でなければプログラムのものです。そうでなければ（`DATAONLY` でないかぎり）`ATTRB` のもので、なければ `ASKIP,NORM` です。
- データは、最初のバイトがヌルでなければプログラムのものです。そうでなければ（`DATAONLY` でないかぎり）`INITIAL` か `XINIT` を `LENGTH` までヌルで埋めたものです。
- ラベルのないフィールドは `DATAONLY` がないときだけ送られます。`MAPONLY` はマップだけを送ります。
- プログラムの属性バイトは、`DFHAID` の文字と同じく、`ASKIP` の `0` のような文字です。3270 の 64 の属性バイトのどれでもないものはエラーです。
- カーソル：`CURSOR(n)` は 0 から数えます。値のない `CURSOR` は長さが -1 の最初のフィールドです（dfhp326）。そうでなければマップ内で `IC` を持つ最後のフィールド、それもなければ 0 です。
- フィールドのないマップに `FROM` があり `DATAONLY` がなければ `INVREQ`、画面より幅の広いマップは `INVMPSZ` です（dfhp4_sendmap）。

#### 論理メッセージ

`SEND MAP ACCUM` は論理メッセージを組み立て、そのページは端末に送られます（処理方法 `TERMINAL`）。最初のコマンドがそれを始め、そのすべてのコマンドに `ACCUM` が必要で、なければ `INVREQ` です（APG 5.3「BMS logical messages」）。ページサイズは記述の `page`、つまり PAGESIZE で、なければ 24×80 です（HRMTRHCSDS08）。マップには `SIZE` が必要です（dfhp47g）。

マップは dfhp332 のとおりに置かれます。

- `JUSTIFY=FIRST` は、ページにオーバーフロー処理のヘッダーしかないのでなければ新しいページに移ります。
- `JUSTIFY=LAST` と `BOTTOM` は収まるかぎり低く置きます。
- それ以外は `LINE` によります。数値は直前のマップの開始行かそれより下でなければならず（そうでなければ新しいページ）、`NEXT` はすべてのマップより下の最初の行、`SAME` は直前のマップの開始行です。
- 次に `COLUMN` を左から、`JUSTIFY=RIGHT` では右から数えます。数値、`NEXT` はその行で最初の空いた桁、`SAME` は `JUSTIFY` が同じでヘッダーでもトレーラーでもない直前のマップの桁です。
- そこに収まらないマップは 1 行ずつ下に移ります。
- 置かれたマップは、その上の行と、寄せた側の端からマップの反対側の端までの桁を、使われた最後の行まで占めます。

収まらないマップは、`HANDLE CONDITION OVERFLOW` にラベルがあるとき、または `NOFLUSH` と `RESP` か `NOHANDLE` があるときに `OVERFLOW` を起こし、送られません。そのときマップ自身がトレーラーでなければマップセットで最大のトレーラー（`TRAILER=YES`）の分の場所が取っておかれ、オーバーフロー処理はヘッダーでもトレーラーでもないマップまで続きます（dfhp331）。そうでなければそのページが端末に送られ、マップは新しいページに置かれます。

ページ：

- ページは、メッセージのどれかのコマンドに `ERASE` があれば消去したうえで、マップが書いた場所が画面に書かれます。カーソルは最後のコマンドの `CURSOR`、なければ `IC` のある最後のフィールドで、`FRSET` と `CTRL` も最後のコマンドのものです（APG 5.3「BMS logical messages」）。
- 送ったコマンドの下に `page` と番号で示されます。
- `SEND PAGE` は最後のページを送ってメッセージを終えます（dfhp37j）。`SYNCPOINT` はメッセージを終え、その最後のページは失われます（dfhp37j）。
- ページより幅の広いマップ、またはオーバーフローを受け取るときにページより長いマップは `INVMPSZ` です（dfhp4_sendmap）。

#### ページングと CSPG

コマンドに `PAGING` があると、メッセージのページは代わりに一時記憶域に入り（dfhp4_sendmap）、`SEND PAGE` がメッセージを CSPG のために完成させます（dfhp37j）。記述には `paging` が要ります。

- `RETAIN` も `RELEASE` もなければ制御が戻り、CSPG に渡すページ数が出力されます。タスクが終わると、端末に ATI があれば CSPG が最初のページを表示し、なければ要求を待ちます（dfhp320、dfha724）。
- `RELEASE` は最初のページをすぐ送り、リンクレベル 0 の `RETURN` のようにタスクを終えます。`TRANSID` は次の入力のためです。そのあと CSPG が続けます（dfhp320）。
- `RETAIN` は最初のページをすぐ送り、CSPG のすることをタスクの中で行います（dfhp320）。

CSPG は `input` の続く入力を ENTER で取ります。

- `retrieve` のコードと `n`、`+n`、`-n`、`N`、`P`、`C`（画面を消してそのページをもう一度）、`L` はページを取り出します（dfha72e）。
- `purge` のコードと `A`、`B`、`C` はメッセージを消去し、`A` では DFHTP4122 です（dfha72c）。そのあとの取り出しの要求は DFHTP4104、ページなしになり（dfha7p5）、消去やコピーの要求は DFHTP4103、"no pages are currently connected to this terminal" になります。

誤った要求は CICS TS 6.x の DFHTP41xx のメッセージになります。

- ないページは DFHTP4108 で、"The last valid page displayed is still the current page" です。
- A、C、L、N、P、Q、`X`、数のどれでもない取り出しの機能は DFHTP4110、数のように始まるのに数でないものは DFHTP4127（"must be a number"）です。
- A、B、C、H、R のどれでもない消去の機能は DFHTP4111 です。
- `copy` があるとき、記述の `terminal` 以外の端末へのコピーは DFHTP4112、"The terminal identifier termid is unknown or is not supported" です。記述には端末が一つしかないからです。

ほかの入力はどれもメッセージを削除します（dfhp322）。タスクのあとでは CSPG はそこで終わり、`RETAIN` ではプログラムが次の `RECEIVE` でそれを受け取ります。`OPERPURGE` があれば消去の要求だけが削除します（dfhp4_sendpage）。

- CSPG のしたことは `CSPG` または `SEND PAGE RETAIN` の下に、各入力をそのキーとテキストとして表示します。
- `AUTOPAGE` と `NOAUTOPAGE` は 3270 ディスプレイのためではないので何もしません（dfhp4_sendpage）。
- メッセージの中で処理方法が変わったとき、また `TRAILER` があるとき（`SEND MAP` だけのメッセージには持てません）、`SEND PAGE` は `INVREQ` を起こします（dfhp4_sendpage）。
- `PURGE MESSAGE` は組み立て中のメッセージを、一時記憶域のページとともに削除します（dfhp4_purgemessage）。`SYNCPOINT` は上のとおりメッセージを終えます。
- `REQID` はメッセージのすべてのコマンドで同じ、つまり最初のコマンドのもので、なければ `**` です。違えば `IGREQID` です（dfhp4_sendmap）。

#### チェーン

チェーンについて CICS TS のページが述べていないところは、1991 年の CICS/MVS 2.1.2 のマニュアル、CICS-Supplied Transactions（SC33-0511-1、123–131 ページ）と Messages and Codes（SC33-0514-2、128–131 ページ）に従います。

- ENTER で `chain` のコードとトランザクション（例：`C/PREC 1043`）を入力すると、`transactions` にそのプログラムがありソースの中にあれば、タスクの終了後にそのトランザクションが `terminal` で開始されます（127 ページ）。
- `TERMINAL` の出力はすぐに表示され、トランザクションが終わると CSPG は見ていたレベルで続きます（127 ページ）。
- `RELEASE` か `RETAIN` のある `PAGING` のメッセージはチェーンの新しいレベルになり、どちらもないものはキューに入り、すべてのレベルが終了すると ATI か要求で現れます（127–128 ページ）。
- 低いレベルでのチェーン要求はその上のレベルを消去します（127、129 ページ）。
- `P/(a)b` はレベル `a` の `b` を取り出し、`a` は `n`、`+n`、`-n`、`P`、`C`、`N`、`L` です（124 ページ）。ないレベルは DFHTP4107、数字で始まるが数字でないものは DFHTP4127 です。
- レベルの終了（129–130 ページ）：
  - `T/C` は現在のレベルとその上を終了し、残った最後のレベルを表示します。
  - `T/H` はベースの上のレベルを終了し、ベースの最後に表示したページを表示します。
  - `T/B` はすべてのレベルを、`T/A` はキューのものも終了します。
- `T/R` は経路指定のメッセージを終了しますが、`ROUTE` を拒否し CMSG もないためそれはなく、ページをもう一度表示します（130 ページ）。
- ページの表示中の `P/Q` と番号によるメッセージの指定は DFHTP4116 です。`OPERPURGE` のメッセージがあるときのほかの入力は、タスクの後では DFHTP4114、`SEND PAGE RETAIN` の中では DFHTP4115 です（CICS TS 6.x のメッセージ、SC33-0514-2 129–130 ページ）。
- チェーンしたトランザクションの `RETAIN` の中では下のレベルを取り出せ、そのレベルが終了するとタスクは続きます。

#### BMS で拒否されるもの

- `SET`。BMS がマップのページにどの指令を書くかをどのページも述べていません。
  - ページリストとページバッファは記述があり（5.3 の dfhp32q、HCOMCMDEVEUSET、HCOMCMDEVES019 から ES024）、データの後のページ制御域も（5.4 のデータ域の DFHPGAKS、dfhs3c0078、dfhp32h）、3270 データストリームの指令とバッファアドレスもあります（5.5 の dfhp3az から dfhp3b4、GA23-0059-07）。
  - しかし BMS がどこでバッファアドレスを設定し、いつ SF や SFE を使い、ヌルをどう扱い、カーソルをどこに置くかはありません。
  - ほかに dfhp3ao、dfhp3bz、dfhp3cb、dfhs3c0084、dfhs3c0088、6.x の dfhp4_sendtextmapped、TXSeries 8.2 と CICS TX 10.1 の SEND MAP（`SET` がありません）、CICS/DOS/VS の 3270 Data Stream Device Guide（SC33-0096-2、`ERASEAUP` が EUA になるとだけ述べます）を確認しました。
- `ASSIGN MAPLINE`、`MAPCOLUMN`、`MAPHEIGHT`、`MAPWIDTH`。行と列が 0 から数えるか 1 から数えるかをどのページも述べていません。
  - "the origin of the map (the position of the upper left corner)"（5.3 と 6.x の dfhp333）、"the line on the display that contains the origin of the most recently positioned map"（6.x の ASSIGN、3.2 の SC34-6819-03、5.3 の dfhp4_assign）。
  - ほかに 5.4 の dfhp332、CICS TX 11.1 の ASSIGN、「完全サポート」とだけある HRRHCAPIAA08 を確認しました。
- マップセットのマクロのない `ACCUM` と `PAGING`。
- `ACCUM` なしの `PAGING`（読んだページは `ACCUM` のときのページしか述べていません）。
- `TERMINAL` のメッセージの `RETAIN`、`RELEASE`、`OPERPURGE`、`AUTOPAGE`、`NOAUTOPAGE`（dfhp320 は `PAGING` について述べています）。
- CSPG がどうするかをどのページも述べていないもの：
  - ページを表示する前の `N`、`P`、`C`、`+n`、`-n`
  - メッセージ識別子（CICS が作り、`P/Q` の表示だけが示します）とその表示（どのページも示さないページです。SC33-0511-1 126 ページ、DFHTP4117）、そのためページを表示する前やすべて消去した後の `P/Q` と `T/R`
  - `retrieve` の `A` と `X`（`X` は要求でない入力として扱います）
  - 上記以外のレベル
  - ページを表示する前、`OPERPURGE` のレベルの下（"you will be asked to purge them"）、`RETAIN` の中（"further chaining requests are rejected"）でのチェーン要求（そのメッセージを示すページはありません。127 ページ）
  - チェーンにレベルがあるときのほかの入力（128 ページは "all pages on levels higher than the current level are deleted" としか述べていません）とキューにメッセージがあるときのほかの入力
  - チェーンしたトランザクションの中の `RECEIVE`、`RETRIEVE`、`ASSIGN STARTCODE`、TCTUA（127 ページは "parameters required by transaction yyyy" を受け取るとしか述べていません。Application Programmer's Reference SC33-0512-1 と、読めなかった CICS TS の dfha72b も確認しました）
  - 経路指定のメッセージ（`ROUTE` か CMSG が要ります）
  - 端末自身へのコピー（どのページも述べていません）
- `ROUTE`。Enterprise Developer はサポートしていません。"ROUTE コマンドはサポートされていません"（HRRHCAPIAR0Q）。CICS TS はそのメッセージをほかの端末に届け、その端末だけへのものは `RTEFAIL` を起こし（dfhp4_route）、そのあとメッセージがどうなるかはどのページも述べていません。
- CSPG が最初の `PAGING` のメッセージを表示する前の 2 つ目。
- メッセージのない `PURGE MESSAGE`（何をするかどのページも述べていません）。
- マップのメッセージの中の `SEND TEXT ACCUM`、`PRINT`、`ALTERNATE`（記述には DEFSCREEN しかありません）。
- `ACCUM` なしの `SAME`（ページでその前にマップがないため、dfhp330）。
- 画面の下にはみ出すマップ（`ACCUM` なしで BMS がどうするかを示すページはありません）と、オーバーフローを受け取らないときにページより長いマップ。
- `GRPNAME`（そのシンボリックマップを示すページは見つかりませんでした。dfhp473、dfhp4b00178「Field groups」、dfhp3bn を確認）。
- `GINIT`。`DATA=BLOCK`、`FIELDS=NO`、`TERM`、`SUFFIX`。プリンター用の `CTRL`。
- フィールドに `POS` があるのに `SIZE` のないマップ（`POS` には `SIZE` が必要で（dfhp47g）、Micro Focus はその構成のサイズを与えます（CASXB0046））。

#### `RECEIVE MAP`

そのようなマップセットの `RECEIVE MAP` は、入力の `values` をフィールドのデータの名前（`NAMEI` など、`OCCURS` の一つなら `CODEI(2)` など）で受け取ります。保護されたフィールド（`ATTRB` または画面上の属性による）と、`LENGTH` より多い文字は記述のエラーです。

- 入力されたものは変更データタグをオンにして画面に書かれ、タグがオンのフィールドも、3270 が送るのと同じく画面の内容からヌルを除いたもので送られます（dfhp31g）：`FSET` のあるフィールドと、前に入力されたフィールドです。
- レコードはまずヌルになり、その後送られた各フィールドについて、送られたものの長さ、フラグバイト、データが入ります。データは `JUSTIFY` のとおり左詰めで空白埋め、または右詰めでゼロ埋めで、`JUSTIFY` がなければ `NUM` のフィールドは右詰めでゼロ埋め、それ以外は左詰めで空白埋めです（dfhp473）。
- 空の値は消去されたフィールドで、そのフラグバイトは DFHBMEOF、X'80' です（dfhp31j）。
- `CURSLOC=YES` では、入力の `cursor` のあるフィールドが、何も入っていなくても DFHBMCUR、X'02' 付きで送られます（dfhp47g）。
- `CLEAR` と PA キー、および送られたフィールドがないときは `MAPFAIL` で、そのときレコードは変わりません（dfhp31o）。
- 小文字は大文字に変換されません。それを決める端末とトランザクションは記述にないからです。

## Micro Focus の Enterprise Developer

Enterprise Developer 11.0 の「CICS サポート」のページ（日本語、[reference](../../../reference/README.md) の `COBEC*.html`）は、コマンドごとにサポートされているかどうかを、そのオプションごとに四つのラベルのいずれかを示しています。ラベルの意味を説明するページはないため、次の表はページ自体から読み取れるものです。

| ラベル | ここでの解釈 |
| --- | --- |
| 完全サポート | オプションは CICS と同じ働きをする |
| 部分的サポート | ラベルに続く文が働きを示す。たとえば `ASSIGN ABDUMP` は `x"00"` を返す |
| 構文チェック | 検査されたうえで無視される。サポートされるコマンドのオプションにだけ現れ（371 回）、メッセージ COBEC0019I、COBEC1214I、COBEC6007I はそのようなオプションが “is ignored”、“treated as comments” であるとしている |
| 構文許容 | 受け付けられるが、コマンドは何もしない。サポートされないコマンドのオプションにだけ現れ（620 回）、メッセージ COBEC0016W、COBEC1201E、COBEC1202E、COBEC6003W はそのようなコマンドが “Unsupported Function” の異常終了呼び出しになるか何もしないとしている |

ラベルを説明するページを探した先（ページ ID HRRHCAPIAR01 も試しました）は[調査記録](#search-ed-labels)にあります。Enterprise Developer との比較は一切していません。

Cobaltite のコマンドにとっての意味：

- [上](#コマンド)の表のコマンドはすべて Enterprise Developer がサポートしています。
- Enterprise Developer が検査するだけのオプション、つまり `GETMAIN` の `BELOW`、`USERDATAKEY`、`CICSDATAKEY`、`READ`、`READNEXT`、`READPREV` の `UNCOMMITTED`、`CONSISTENT`、`REPEATABLE`、`WRITE` と `WRITEQ TS` の `NOSUSPEND` は、ここでも何もしません。タスクは一度に一つで、記憶域はキーや 16 MB 境界で分けられていないためです。
- Enterprise Developer では `ASSIGN ABDUMP` と `ABPROGRAM` は `x"00"` を、`USERNAME` は空白を返します。ここでは `ASSIGN` のほかのオプションと同じく記述の `assign` から取られます。そのようなプログラムの記述にはこれらの値を書いてください。
- ファイル、キュー、`LINK`、`START`、`CANCEL` のコマンドの `SYSID` は、ローカルシステムを指す必要があります。ローカルシステムは、`ASSIGN SYSID` と同じく `cics.assign` の `SYSID` が与えます。
  - そのときコマンドはこのシステムに対するものです：「in which case the resource to be accessed is assumed to be on the local system」（ASSIGN、dfhp4_assign）、「unless the SYSID option names the local system」（function shipping、dfht124）、`LINK` では「CICS ignores the name」（dfhp4_link）。
  - ほかのシステムは `SYSIDERR` です。ただし `cics.systems` が記述するシステムには、ファイルとキューのコマンドがシップされます。[機能シップ](#function-shipping)を参照してください。`cics.conditions` はそのようなコマンドにほかの条件を持たせることができます。
- ページには `DEQ` の `UOW`、`GET CONTAINER` の `BYTEOFFSET`、`READNEXT`、`READPREV`、`REWRITE` の `NOSUSPEND`、`GETMAIN` の `EXECUTABLE` がありません。IBM では Cobaltite はこれらを CICS の API リファレンスのとおりに扱い、Micro Focus では拒否します（[CICSECM の FUNCTION と OPTION](#cicsecm-の-function-と-option) を参照）。
- Enterprise Developer は、ここで拒否される多くのオプションとコマンドをサポートしています。ページがサポートされているとするコマンドは約 220 あり、ここで実行されるのはそのうち 79 の形です。
  - オプション：たとえば記述されたリモートシステムへの `LINK` と `CANCEL` の `SYSID`、`SEND MAP` の `SET`、コンテナのデータの変換、`ADDRESS ACEE`、画面についての `ASSIGN` のオプションです。最初の三つで CICS が何をするかは[下](#five-options-of-enterprise-developer)にあります。
  - コマンド：リソースの `INQUIRE` と `SET` などです。
- 文法は `FEPI`、`GDS`、`TRACE` をコマンドとして受け付けます。Enterprise Developer のページにあるためで、実行時には拒否されます。

<a id="five-options-of-enterprise-developer"></a>
#### Enterprise Developer の五つのオプション

Enterprise Developer 11.0 は、Cobaltite が拒否していた五つのオプションを完全サポートしています。そのページにはラベルしかなく、オプションが何をするかは CICS TS によります。以下はマニュアルの記述と、記述ファイルに必要なものです。

- 実行されるもの：ローカルでも記述されてもいないシステムの `SYSIDERR`、ファイル、キュー、`START` の記述されたシステムへの `SYSID`（[機能シップ](#function-shipping)）、`RBA` または `XRBA` 付きの `WRITE`、`READNEXT` と `READPREV` の `TOKEN`、コンテナのコードページと `CONVERTST(NOCONVERT)`。
- 拒否のままのもの：`LINK` と `CANCEL` の記述されたシステムへの `SYSID`、`SEND MAP` の `SET`、コンテナの別の CCSID への変換。
- 調査記録は [evidence.md](../evidence/cics-mq.md#cics-five-options-of-enterprise-developer) にあります。

| オプション | Enterprise Developer 11.0 のページ |
| --- | --- |
| `SYSID` | READ、READNEXT、READPREV、WRITE（HRRHCAPIAR01、AR02、AR03、AW0X）、READQ TS、WRITEQ TS（AR06、AW13）、LINK（AL01）、START、START CHANNEL（AS2C、AS2F） |
| `WRITE` の `RBA`、`XRBA` | HRRHCAPIAW0X |
| `READNEXT`、`READPREV` の `TOKEN` | HRRHCAPIAR02、HRRHCAPIAR03 |
| `SEND MAP` の `SET` | HRRHCAPIAS03。`MAPPINGDEV` 付きでは構文許容のみ（HRRHCAPIAS04） |
| コンテナの変換 | PUT CONTAINER（HRRHCAPIAP0H：`DATATYPE`、`CHAR`、`BIT`、`FROMCCSID`、`FROMCODEPAGE`）、GET CONTAINER（HRRHCAPIAG0F：`INTOCCSID`、`INTOCODEPAGE`、`CONVERTST`、`NOCONVERT`、`CCSID`） |

API リファレンスは CICS TS 5.3 の PDF（SC34-7402-00）で読み、引用に 6.x とあるものは 6.x のページです。ページ ID は IBM Documentation のものです。

ほかのシステムの `SYSID`。ローカルシステムでも記述ファイルにあるリモートシステムでもない名前は `SYSIDERR` です。記述されたシステムには、ファイルとキューのコマンドがシップされます。[機能シップ](#function-shipping)を参照してください。どちらも実行されます。

- 「The SYSID option specifies a name that is neither the local system nor a remote system that is defined by a CONNECTION or IPCONN definition」は `SYSIDERR` です（READ、dfhp4_read。WRITE、dfhp4_write。6.x も同じ）。
- この `SYSIDERR` の `RESP2`：
  - ファイルのコマンドでは 130。
  - `READQ TS` と `WRITEQ TS` では 4。
  - `LINK` では 18、「The SYSID specified cannot be found in the intersystem table」（dfhp4_link）。
  - `DELETEQ TS`、一時データのコマンド、`CANCEL` ではなし。
  - `START` でもなし：その `RESP2` 1「The dynamic routing program rejected the START request」と 2（`CHANNEL` がそれをサポートしないシステムに送られたとき）は名前についてのものではありません（dfhp4_start）。
- `EIBRCODE`：ファイル、キュー、`START`、`CANCEL` のコマンドではバイト 0 が X'D0' で、「When SYSIDERR occurs, further information is provided in bytes 1 and 2 of EIBRCODE」です（API リファレンス 5.3 の EIB フィールド、EIBRCODE、注 1 と図 5、899 ページ）。
  - どのシステムの名前でもない名前では X'0C00'、「name not that of TCTSE」です。X'0C04' は「name not that of remote TCTSE」です。
  - その表には `LINK` の `SYSIDERR` の行がないので、行のないほかの条件と同じく、バイト 3 が `EIBRESP`、つまり X'35' です：「byte 3 of EIBRCODE has the same value as EIBRESP」（EIBRCODE の注）。
  - リンクが使用不可の記述されたシステムでは X'0800' です。[下](#function-shipping)を参照してください。
  - `cics.conditions` がほかの原因（リンクが混んでいるなど）で与える `SYSIDERR` は、別のバイト 1、2 を持ちますが、記述はそれを与えません。そのとき `EIBRCODE` を使うプログラムは拒否されます。`cics.conditions` の `SESSIONERR` の後も同じで、バイト 1、2 が原因を表します（注 2 と図 6）。ファイルのコマンドの `ILLOGIC` の後も同じで、バイト 1 から 4 は VSAM のコードです（注 6 と図 10、901 ページ）。
- `SYSID` 付きでは「If you specify SYSID and omit RBA, XRBA, and RRN, you must also specify LENGTH and KEYLENGTH; they cannot be found in the resource definition」（dfhp4_write）。それらがないと「an INVREQ with RESP2=23 might occur」ですが、「might」は規則ではないので、そのようなコマンドは拒否されます。
  - `READ`、`READNEXT`、`READPREV`、`WRITE`、`REWRITE` は常に `LENGTH` が必要です（「This option must be specified if SYSID is specified」、dfhp4_read、dfhp4_readnext、dfhp4_readprev、dfhp4_write、dfhp4_rewrite）。最初の四つは、`RBA` と `RRN`（`WRITE` では `XRBA` も）がなければ `KEYLENGTH` も必要です。
  - `DELETE`、`STARTBR`、`RESETBR` は、`RBA` と `RRN` がなければ `KEYLENGTH` が必要です（dfhp4_delete、dfhp4_startbr、dfhp4_resetbr）。
  - `WRITE` の `LENGTH` は「must either be specified explicitly or must be capable of being defaulted from the FROM option」ですが、これはアセンブラー言語と PL/I についてです。COBOL は挙げられていないので、書く必要があります。
- `SYSID` 付きの `LINK` は、プログラムをほかのリージョンで分散プログラムリンク（DPL）のサーバーとして実行します：「A remote system name specified on the SYSID option takes priority over any remote system name specified on the PROGRAM resource definition」（dfhp4_link）。そこでは端末のコマンドなどが `INVREQ` 200、「A distributed program link server application ...」で、「RESP2 values are not returned for conditions occurring on DPL requests」です。これはまだ実行されません。
- 記述ファイルは `[[cics.systems]]` で各リモートシステムの `name`（1 から 4 文字、ローカルシステムではないもの）と、[機能シップ](#function-shipping)に要るものを与えます。

`RBA` または `XRBA` 付きの `WRITE`。CICS はレコードを末尾に追加し、そのアドレスを RIDFLD に返します。このアドレスは VSAM が計算し、CICS のページにはその方法がないので、記述ファイルが与え、これは実行されます。

- 「For a VSAM ESDS or VSAM extended format, extended addressing ESDS, the record is always added at the end of the data set. CICS does not use the identification field specified in RIDFLD when calculating the relative byte address」と「the new RBA or XRBA is returned to the application in the record identification field specified in the RIDFLD option」（dfhp4_write、5.3 と 6.x）。
- RIDFLD は「is an output field that contains the relative byte address (greater than or equal to zero) of the record if the command is successful. This RBA value is calculated for you by CICS.」
- 条件：`INVREQ` 59、「XRBA was specified, but the data set is not an extended addressing ESDS」。`INVREQ` 51、RLS モードのキー順ファイルへの `RBA`。`LENGERR` 10、12、14 はほかのファイルと同じ。`NOSPACE`。
- `RBA` は「VSAM ESDS base data sets only」です。RLS モードでないキー順ファイルへの `RBA` 付き `WRITE` が何をするかは書かれていないので、拒否のままです。
- Micro Focus の File Handler は、レコードのアドレスをどこに置くかは述べていますが（Server Express 4.0 SP2、`fhexfh.htm`、「Relative Byte Addressing」）、どう数えるかは述べていません。
- 記述ファイルは `new-rbas` で、ファイルの新しいレコードそれぞれのアドレスを `WRITE` の順に与えます。どれも既存のレコードとその前のアドレスより後です。一覧を超える `WRITE` は拒否されます。
- 回復可能なファイルへのそのような `WRITE` のあとの `SYNCPOINT ROLLBACK` は拒否されます：「CICS cannot remove new records added by the unit of work」。サイトのグローバルユーザー出口 XFCLDEL がレコードに削除の印を付けることがあり、それがなければ「CICS handles the unit of work as backout-failed」です（Recovery and Restart Guide 5.3、SC34-7424-00、「BDAM files and VSAM ESDS files」）。ここではどちらも分かりません。

`READNEXT` と `READPREV` の `TOKEN`。RLS モードで開かれないファイル（これが省略時）では、`UPDATE` や `TOKEN` は `INVREQ` 54 です。記述ファイルで `rls = true` のファイルは更新のために読み、トークンを得ます。トークンはブラウズの次のコマンドまで、またはそれを指定した `REWRITE`、`DELETE`、`UNLOCK` まで有効です。

- 「If you specify UPDATE for a file accessed in non-RLS mode, CICS returns INVREQ」、「TOKEN without the UPDATE keyword implies UPDATE」、`INVREQ` 54 は「UPDATE is not allowed because the file is not a VSAM file that is accessed in RLS mode」です（dfhp4_readnext、dfhp4_readprev。6.x も同じ）。
- 省略時：「If you specify RLSACCESS(NO) or allow it to default, CICS opens the file in LSR or NSR access mode」（FILE attributes、dfha4_attributes、5.5）。
- RLS モードでは「CICS supports only one active TOKEN at a time for a given REQID. Thus, a TOKEN value remains valid only until the following READNEXT, READPREV, RESETBR, or ENDBR command for this browse, or until a REWRITE, DELETE, or UNLOCK command (whichever is first)」です（dfhp4_readnext。5.3 の READPREV には RESETBR がありません）。`STARTBR` と `RESETBR` には `UPDATE` は使えません。
  - `RESETBR` も `READPREV` のトークンを終わらせます。これは推論です：5.3 の READPREV のページには `RESETBR` がありませんが、「CICS supports only one active TOKEN at a time for a given REQID」であり、「CICS supports only one TOKEN in a browse sequence」です（READNEXT、457 ページ）。
  - もう有効でないトークンは、`REWRITE`、`DELETE`、`UNLOCK` では `INVREQ` 47 です。これも推論です：47 の文は更新のための読み取りについてのもので、`UNLOCK` は「invalidates the TOKEN value so that it cannot be used to complete an update」です（dfhp4_unlock、721 と 722 ページ）。トークンは `READ` のトークンに続けて数えます。
  - 「If you specify UPDATE, you must also specify TOKEN」は RLS モードかどうかによりません：`TOKEN` なしの `UPDATE` は、何かが実行される前に拒否されます。
  - 一度に 1 つのタスクしか動かないので、レコードのロックはここでは関係しません：「The UNLOCK command does not free an exclusive lock held by VSAM against a record acquired by READNEXT UPDATE」。
- 拒否されるもの（ページがそのときどうなるかを述べていないため）：
  - それが指定しないブラウズのトークンが有効な間の、そのファイルへの `REWRITE`、`DELETE`、`UNLOCK`。メッセージはそのようなトークンをすべて挙げます。「An UNLOCK in a browse invalidates the TOKEN returned by the last request」（dfhp4_readnext）であり、`UNLOCK` と `DELETE` は指定したトークンについてしか述べていません（dfhp4_unlock。`DELETE` のトークンは「returned on a previous READ UPDATE or BROWSE for UPDATE request」、dfhp4_delete、150 ページ）。
  - タスクがすでに更新のために読んだレコードへの `TOKEN` 付きの `READNEXT` や `READPREV`。
- `TOKEN` の調査記録は [evidence.md](../evidence/cics-mq.md#cics-five-options-of-enterprise-developer) にあります。
- 同じページでは、RLS モードでないファイルへの `CONSISTENT`、`REPEATABLE`、`NOSUSPEND` は `INVREQ` 52、53、55 です。Cobaltite はこれらを無視します。Enterprise Developer が構文をチェックするだけだからです（[上](#micro-focus-の-enterprise-developer)）。そのページは、そのファイルが RLS モードかどうかを述べていません。

`SEND MAP` の `SET`。`SET` は、BMS が装置向けに組み立てたデータストリームを持つページの一覧を返します。このストリームをバイト単位で示すマニュアルはなく、IBM は変わりうると述べているので、`SET` は拒否のままです。

- 「BMS returns formatted output by setting the pointer variable named in the SET option to the address of a page list. This list consists of one or more 4-byte entries」：バイト 0 が端末タイプ、バイト 1 から 3 が TIOA のアドレス。「An entry containing -1 (X'FF') in the terminal type signals the end of the page list」（Application Programming Guide 5.3、SC34-7401-00、「Using SET」、表 51 と 52）。
- TIOA は `TIOASAA`（8 バイト）、`TIOATDL`（2）、予約の 2 バイト、`TIOADBA`（「Formatted output page」）からなります。「When you use BMS, CICS builds the entire data stream for you」（「The output datastream」）。どのオーダーをどの順で使うかは書かれていません。
- 「Modify the device dependent data stream returned by BMS. This is not recommended because the format of the data stream is not guaranteed to remain unchanged」（CICS/MVS 2.1.2 Application Programmer's Reference、SC33-0512-1、1991、「Full function BMS」、189 ページ）。
- `TIOAPFX=YES` では「the pointer returned contains the address of the TIOA prefix. The user data starts at offset X'0C'」（SEND MAP、dfhp4_sendmap）。
- ここではプログラムの文字は EBCDIC ではなく ASCII なので、それから組み立てた 3270 ストリームも 3270 が受け取るものにはなりません。
- できること：`SET` のあと、そのページを `SEND TEXT MAPPED`（Enterprise Developer はサポート、HRRHCAPIAS09）で送る往復。ただしインタープリターが、ページのバイトを読むプログラムを拒否できる場合です。

<a id="conversion-of-containers"></a>
コンテナの変換。コードページ、`CONVERTST(NOCONVERT)`、CCSID が変わらないデータは実行されます。CCSID が変わるデータは拒否されます。それにはどのページも示さない変換表が要るからです。ただし UTF-16 の CCSID 1200、1201、1202 の間は変換します。リージョンの CCSID は記述の `cics` の `ccsid` です。それが要るのに設定されていないコマンドは、その設定を挙げるメッセージで拒否されます。

- コードページ：`FROMCODEPAGE` と `INTOCODEPAGE` は「an IANA-registered alphanumeric charset name or a Coded Character Set Identifier (CCSID)」を取り、「CICS converts the IANA name into a CCSID」です（PUT CONTAINER dfhp4_putcontainerchannel、GET CONTAINER dfhp4_getcontainerchannel）。
  - 名前は「CICS-supported conversions」（dfht8kn、Intercommunication Guide 5.3、SC34-7415-00、第 35 章、表 33 から 69）の「IANA character set name」の列のものです。たとえば 37 は `ibm037`、819 は `iso-8859-1` と `iso_8859-1`、1200 は `utf-16`、1208 は `utf-8` で、1047 にはありません。
  - 大文字と小文字は同じです。「no distinction is made between use of upper and lower case letters」だからです（IANA のレジストリ「Character Sets」）。
  - 数字は CCSID です：「Also use this option if you prefer to specify the CCSID in alphanumeric characters」。
  - 一覧にない名前は `CODEPAGEERR` 1 です。`DATATYPE(BIT)` と一緒なら `INVREQ` 34、「A data-type of BIT is invalid with a CCSID」です。
- `CONVERTST(NOCONVERT)`：「The container data is retrieved without being converted」で、`CCSID` は「the CCSID of the data returned by the CONVERTST(NOCONVERT) option」を返します。リージョンの CCSID は要りません。ほかの値は `INVREQ` 5 です。`INTOCCSID` か `INTOCODEPAGE` と一緒なら拒否されます。API リファレンスがそのときどうなるかを述べていないからです。
- `BIT` のコンテナに `INTOCCSID` なら `CCSIDERR` 3、`INTOCODEPAGE` なら `CODEPAGEERR` 3 で、「The data was returned without any code page conversion」です。領域も短すぎるときは、どちらの条件が先かをページが述べていないので、コマンドは拒否されます。
- プログラムに現在のチャネルがないとき、チャネルなしの `PUT` の `DATATYPE` は `INVREQ` 1、`PUT` の `FROMCCSID` と `GET` の `INTOCCSID` は `INVREQ` 2、それ以外（`FROMCODEPAGE`、`INTOCODEPAGE`、`CONVERTST` を含む）は `INVREQ` 4、「outside the scope of a currently-active BTS activity」です。`DATATYPE` と `FROMCCSID` が両方あるときは、ページがそれが 1 か 2 かを述べていないので拒否されます。
- 1 から 65535 の外の CCSID は `CCSIDERR` 1、「outside the range of valid CCSID values」で、そのような数字のコードページは `CODEPAGEERR` 1 です。コンテナのページは範囲を示しません。CICS は「accepts any decimal number of up to 8 digits ... in the range 1 to 65535 as a code page name」です（DOCUMENT CREATE の HOSTCODEPAGE、API リファレンス 5.3、174 ページ。WEB OPEN、780 ページ）。
- UTF-16：CICS は 1200、1201、1202 の間を自身で変換します。「without calling the z/OS conversion services」（Application Programming Guide 5.3、「Handling CCSID 1200」、dfhp3_dcprep、296 ページ）。
  - 1201 は「Unicode UTF-16 big-endian」、1202 は「Unicode UTF-16 little-endian」です（Internet Guide 5.3、SC34-7416-00、付録 A、表 27、396 ページ。5.6 dfhtldy）。IBM の CCSID 文書も同じことを述べ、1200 もビッグエンディアンで、1201 とは私用領域の既定値だけが違うとしています（[調査記録](../evidence/cics-mq.md#cics-container-conversion)）。
  - したがってバイト順マークのない 1200 のデータと 1201 の間はバイトがそのままで、1202 との間は 16 ビット単位ごとにバイトを入れ替えます。
  - 「CICS respects the byte order marker for inbound conversions, but is not able to retain that information when handling a related outbound conversion. All outbound data for CCSID 1200 is UTF16-BE」（dfhp3_dcprep）は、マークで始まる 1200 のデータのバイト順を示しますが、マークが引き継がれるかどうかは示しません。Unicode Standard と IBM の CCSID 1200 文書はこの点で一致しません（[調査記録](../evidence/cics-mq.md#cics-container-conversion)）。そのため FE FF か FF FE で始まる 1200 のデータは拒否されます。
  - ほかに拒否されるもの：1201 や 1202 のデータの先頭のバイト順マーク（それが何をするか示すページがないため）と、奇数バイトのデータ。
- 拒否のままの変換：
  - CICS 自身の表によるもの：「Earlier releases of CICS used a set of tables to carry out conversions, and conversions that use those tables continue to be supported. If CICS needs to carry out a conversion between a pair of CCSIDs that are not supported by these tables, the z/OS conversion services are used」（dfhp3_dcprep）。それらの表のバイトを示すページは見つかっていません。
  - z/OS の変換サービスによるもの：「Those CCSIDs used as part of CICS applications must be made known to the system programmers responsible for maintaining the z/OS Conversion Image」（Application Programming Guide 5.3、「Preparing for code page conversion with channels」、dfhp3_dcprep）。したがって `CCSIDERR` 2、「an unsupported combination」はサイトによります。IBM の CDRA の表（[reference](../../../reference/README.md)、今のところ 1 組）は各技法のバイトを示しますが、CICS はそのイメージがどの技法を使うかを述べていません。

<a id="function-shipping"></a>
#### 機能シップ

`cics.systems` が記述するシステムの `SYSID` を持つファイルまたはキューのコマンドは、そのシステムにシップされます。そのシステムのファイルとキューに対して、ローカルと同じ条件で実行されます。そのようなシステムへの `START` は書き出されるだけです。リンクが使用不可のシステムは `SYSIDERR` になります。

```toml
[cics.assign]
SYSID = "CICA"                        # ローカルシステム

[[cics.systems]]
name = "CICB"
[[cics.systems.files]]
name = "CUST"
key = { start = 1, length = 2 }
record-length = 5
records = ["01REM"]
recoverable = true
[[cics.systems.ts]]
name = "Q"
items = ["one"]

[[cics.systems]]
name = "CICC"
out-of-service = true
```

- システムは `cics` と同じ書き方で `files`、`ts`、`td` を持ちます。`ts` がなければ、その一時記憶域キューへのコマンドはローカルと同じく拒否されます。
- 「The mirror transaction executes the request on your behalf」、また「the resource definitions on the local system are not referenced, unless the SYSID option names the local system」（Intercommunication Guide 5.3、SC34-7415-00、「Introduction to programming for function shipping」、251 ページ）。
  - リモートのファイルのブラウズ、`READ UPDATE`、`READ` の `SET` は、同じ名前のローカルのファイルのものではありません。
  - `TOKEN` はすべてのシステムを通じて一意です。
- 「Requests that are shipped to a remote system can raise any of the exception conditions for the command that can occur if the resource is local」（「Function shipping exception conditions」、253 ページ）：`NOTFND`、`KEYLENGTH` の `INVREQ` 26、`LENGERR` など、それぞれの `RESP2` とともに。
- 同期点はリモートシステムの同期点でもあるので、`SYNCPOINT ROLLBACK` は `recoverable = true` のそのファイルとキューの変更も元に戻します。
  - 「the intercommunication component exchanges sync point messages with any mirror transactions that have not yet ended」（「CICS function shipping」、45 ページ）。
  - 同期レベル 2 は「is the equivalent of full CICS syncpointing, including rollback」（「Synchronization levels」、28 ページ）。
- `SYSID` 付きの `START` は「is thus essentially a special case of CICS function shipping」（「Starting a transaction on a remote system」、259 ページ）。タスクはほかのシステムで動くので、コマンドは書き出され、ここではタスクを開始しません。
- リモートのキューが固定長レコードなら、`WRITEQ TD` にはレコード長が必要です（252 ページ）。COBOL では翻訳プログラムが `FROM` から `LENGTH` を与えます（「LENGTH options in CICS commands」、API リファレンス 5.3、11 ページ）。
- 拒否のままのもの：
  - そのようなシステムへの `LINK`。そこでプログラムを分散プログラムリンクのサーバーとして実行することになります。
  - `CANCEL`。そのシステムにどの `START` 要求があるかを記述が与えないためです。
  - リンクが使用不可のシステムへの `START NOCHECK`。下を参照してください。
- 実際のリンクにしかない条件は作り出しません：`QUEUELIMIT` に達した混んでいるリンク、`ISCINVREQ`、ミラーの異常終了 `AIPM`、`ATNI`、`AZI6`（253 ページ）。最初の二つは `cics.conditions` で与えられます。

`out-of-service = true`。「The link to the remote system is out of service」は `SYSIDERR` です（253 ページ）。各コマンドの `RESP2` は次のとおりです。

| コマンド | `RESP2` | 出典 |
| --- | --- | --- |
| ファイル | 130 | 「SYSIDERR also occurs when the link to the remote system is closed」（dfhp4_read、dfhp4_delete） |
| `READQ TS`、`WRITEQ TS` | 4 | 「The link to the remote system is closed」がその場合の一つ（dfhp4_readqts、dfhp4_writeqts） |
| `DELETEQ TS`、一時データ、`START`、`CANCEL` | なし | dfhp4_deleteqts、dfhp4_writeqtd、dfhp4_start、dfhp4_cancel |
| `LINK` | 28 | 「The remote system specified by SYSID is not in service」（dfhp4_link） |

- `EIBRCODE` のバイト 1、2 は X'0800'、「no session available, all sessions are out of service, or released, or being quiesced」で、X'08..'「sysid is not available」の下にあります（EIBRCODE の図 5、API リファレンス 5.3、899 ページ）。`LINK` のバイト 3 は上と同じく `EIBRESP` です。
- `START NOCHECK` は拒否されます：`NOCHECK` があれば、サイトはそれを「queued locally, and forwarded when the required link is in service」にでき、それは `LOCALQ(YES)` または出口 `XISLCLQ` と `XISQLCL` によります（「Local queuing of START commands」、59 ページ）が、記述はそれを与えません。

#### `TOKEN` 付きの `READ`

`TOKEN` 付きの `READ` は更新のための読み取りです。「If you specify TOKEN it implies update」（READ、dfhp4_read）のとおりで、タスクはこうして 1 つのファイルの複数のレコードを保持できます。

- その `TOKEN` 付きの `REWRITE`、`DELETE`、`UNLOCK` はそのレコードに対するものです。使われていない `TOKEN` は `INVREQ` 47 で、`TOKEN` なしでは `TOKEN` なしの `READ UPDATE` に対するものです（REWRITE dfhp4_rewrite、DELETE dfhp4_delete、UNLOCK dfhp4_unlock）。
- ページは値が一意であるとしか言わないので、ここでは 1 から数えます。

拒否されるもの：

- どれもページが何も言わないもの：
  - タスクがすでに更新のために読んだレコードの `READ UPDATE`
  - 別のファイルのレコードの `TOKEN`
  - `TOKEN` と `RIDFLD` の両方を持つ `DELETE`（Enterprise Developer はその構文しか検査しません、HRRHCAPIAD0F）

#### 入力順ファイル

入力順ファイルのレコードはそのアドレスによります。CICS のどのページもアドレスの数え方を言わないので、アドレスは記述が与えます：「each record is identified by its relative byte address (RBA)」、「After a record has been stored in an ESDS, its RBA remains constant」（dfhp3mk）。

- そのため、`WRITE` は記述の `new-rbas` の次のアドレスを取ります（[上](#five-options-of-enterprise-developer)）。Enterprise Developer はこれを完全にサポートしています（HRRHCAPIAW0X）。
- RIDFLD には `RBA` が、拡張アドレッシングのものには `XRBA` が必要です（dfhp3a8）。ほかのファイルへの `XRBA` は `INVREQ` 59、`DELETE` は `INVREQ` 21 です（READ dfhp4_read、DELETE dfhp4_delete）。
- レコードが始まらないアドレスは、`READ` でもブラウズでも、`GTEQ` 付きでも `ILLOGIC`、`RESP2` 110 です：「If no record is found matching the RBA specified in the STARTBR command, the ILLOGIC condition is raised」（CICS/MVS 2.1.2 Application Programmer's Reference、SC33-0512-1、80 ページ）。ブラウズでは、最初のレコードのアドレスが何であっても 0 はファイルの先頭ですが、レコードのないファイルでは `ILLOGIC` です。X'FF' は終わりです（Application Programming Guide 5.3、SC34-7401-00、595-596 ページ）。

拒否されるもの：

- アドレスが「can change during the transaction」（dfhp3a8）で記述にもないキー順ファイルの `RBA`
- 「CICS treats ... as being the top half of 8-byte XRBAs」（dfhp3_esds_upgrade）とされる拡張アドレッシングのファイルの `RBA`
- 長さを変える `REWRITE`。「You cannot ... alter their lengths」（dfhp3mk）は条件を言いません。

#### スプールのレポート

`SPOOLCLOSE` が保持するものは、そのコマンドの後に標準出力に出ます：「In all other cases, the default disposition is KEEP」（SPOOLCLOSE、dfhp4_spoolclose）。ページはトークンが「CICS-allocated」で 8 文字だと言いますが、その中身は言わないので、ここでは数えます。EIBFN の値は CICS TS for OS/390 のアプリケーションプログラミングリファレンス（SC33-1688-02）の付録 A のものです。

拒否されるもの：

- `SYNCPOINT`、`RETURN`、タスクの終わりに開いたままのレポート（SPOOLOPEN OUTPUT（dfhp4_spoolopenoutput）は CICS がそれを削除すると言い、SPOOLCLOSE は保持すると言います）
- 2 つ目の開いたレポート（ページはそれが `SPOLBUSY` かどうかを言いません）
- 英字か数字以外の `CLASS`（ページはどれが有効かを言いません）

#### 文書

文書はタスクの間存在します。ページは `DOCTOKEN` が 16 バイトだとしか言わないので、ここでは数えます。EIBFN は CICS TS 5.3 の API リファレンスのものです。

- テンプレートは `#set`、`#echo`、`#include`（最大 32 段、それを超えると `TEMPLATERR`）と `&NAME;` を受け付けますが、HTML コメントの中は置き換えません。`#set` はプログラムがそのシンボルを設定していないときだけ値を与え、テンプレートの最後の `#set` が有効です（CICS TS 5.3 のアプリケーションプログラミングガイド SC34-7403 の「Embedded template commands」「Using symbols in document templates」「Symbols in HTML comments」）。
- `SET` の値はアンエスケープされ、`+` は空白、`%XX` はそのバイトになります。`DELIMITER` には null、shift-out、shift-in、空白、`+`、`:`、`=`、`%`、`\` は使えません（「Rules for specifying symbols and symbol lists」）。

拒否されるもの：

- `#exec` などほかのテンプレートコマンド
- `DATAONLY` なしで `RETRIEVE` が返すもの（その形式は 5.3（SC34-7402-00）と TS for OS/390（SC33-1688-02）の API リファレンス、アプリケーションプログラミングガイド、Enterprise Developer のページ、Web 検索（"DOCUMENT RETRIEVE" DATAONLY format bookmarks）のどれにもありません）
- 変換が要る `DOCSIZE`、`HOSTCODEPAGE`、`CLNTCODEPAGE`、`CHARACTERSET`
- 名前が無効なシンボルリストや値のないシンボル（ページは `SYMBOLERR` と `TEMPLATERR` の RESP2 のオフセットがどこから数えるかを言いません）
- ブックマーク `TOP`
- `FROMDOC` が重複させるブックマーク
- ブックマークを含むデータの上への `INSERT`

#### CICS Web サポート

CICS Web サポートは HTTP サーバーとしての CICS のもので、リクエストは `cics.web` にあり、最初のタスクが受け取ります。`START` が開始したタスクにはないので、そのコマンドは `INVREQ` 1 です。EIBFN は CICS TS 5.3 の API リファレンス（SC34-7402-00）のものです。

リクエスト：

- ASCII でない URL の `WEB PARSE URL` と、ASCII でない `MEDIATYPE` の `WEB SEND` は、バイトを示して拒否されます。URL（RFC 3986, 2）とメディアタイプ（RFC 6838, 4.2）は ASCII で、API リファレンスはほかのバイトを CICS がどう扱うかを示していません（テスト `cics_names_url_and_media_type_which_are_not_ascii_dfhp4_webparseurl`）。

- リクエストのテキストはプログラムの文字で、CICS が LOCALCCSID のコードページで渡すのと同じです。変換のオプションがなければ、本文は「no code page conversion takes place」です（WEB RECEIVE）。
- フォームフィールドとクエリーパラメーターの名前はページのとおり大文字小文字を区別せずに比べ、ヘッダーの名前も RFC 7230 のとおり区別しません。
- フォームフィールドは GET ではクエリー文字列に、POST では `application/x-www-form-urlencoded` の本文にあります。ほかの型の本文は「The form type is unknown」で、ページのとおり READ では `LENGERR` 153、STARTBROWSE では `INVREQ` 153 です。
- `WEB RECEIVE TOCONTAINER` のコンテナは、「a type that begins with text/ or a type that contains +xml」（CICS TS 5.4 の「IANA media types and character sets」）か型のないリクエストでは CCSID 819（ISO-8859-1）の CHAR、それ以外では BIT です。
- 構文で省略できる長さ（WRITE HTTPHEADER の `NAMELENGTH` など）はその領域の長さです。「the translator defaults certain lengths」だからです（「LENGTH options in CICS commands」）。

送られるものは標準出力に出ます。既定の `ACTION(EVENTUAL)` ではタスクの終わりに、最後のそうした応答だけが出ます。

- `WEB response`、ステータスと理由句
- プログラムが書いたヘッダー
- `MEDIATYPE` の `Content-Type` と `CLOSE` の `Connection: close`（プログラムが書いていなければ）
- 本文

CICS は Date や Content-Length などほかのヘッダーも加えますが、それは示しません。`STATUSTEXT` がないとき CICS がどの理由句を返すかをページは言わないので、示しません。`CHUNKEND` のないチャンク応答では、タスクはアベンド AWBP で終わります。

拒否されるもの：

- HTTP クライアントとしての CICS のものである WEB OPEN、CONVERSE、CLOSE と `SESSTOKEN`、`URIMAP`、`REALM`（サーバーがないため）
- コードページの変換（`SRVCONVERT`、`CHARACTERSET`、`CLNTCODEPAGE`、`HOSTCODEPAGE`、CHAR コンテナの ISO-8859-1 以外の文字セット）
- `DOCSTATUS`（DOCDELETE と NODOCDELETE が CVDA の一覧にないため。`DOCDELETE` と `NODOCDELETE` は書けます）
- multipart/form-data のフォームと GET、POST 以外のメソッドのフォームフィールド
- `MAXLENGTH` のない `INTO`（WEB RECEIVE はそれが `INVREQ` 16 だと言いますが、その条件の一覧にはありません）
- `IMMEDIATE` の後の 2 つ目の応答（ページは「an error is returned」としか言いません）
- トレーラーヘッダー（ページはどれが「not allowed as a trailing header」かを言いません）と `ACTION(EVENTUAL)` の応答の後の WEB WRITE HTTPHEADER
- リクエストに 2 回以上あるヘッダーの WEB READ HTTPHEADER
- Content-Type のないリクエストでの WEB RECEIVE の `MEDIATYPE`
- ページが条件を示さない 0 以下の長さ（READ HTTPHEADER の `NAMELENGTH`、`METHODLENGTH`、`QUERYSTRLEN`、PARSE URL の長さ）
- PARSE URL のフラグメント、パスのない URL、ポートのない HTTP と HTTPS 以外のスキーム

調べたもの：

- 5.3 と TS for OS/390 の API リファレンス
- 5.3 のアプリケーションプログラミングガイド
- Enterprise Developer のページ（サポート表のみ）
- IBM のページ「CVDAs and numeric values in numeric sequence」（dfha813、5.5）、「IANA media types and character sets」（dfhtl_iana、5.4）、「Code page conversion for CICS as an HTTP server」（dfhtl_cpcserver、5.5）
- Web 検索（"DOCDELETE" CVDA numeric value、"text media type" WEB RECEIVE TOCONTAINER）

## 調査記録

<a id="search-retrieve-set"></a>
#### `RETRIEVE SET` がいつまで有効か

[`RETRIEVE SET`](#記憶域とチャネル) について、Web 検索には `"RETRIEVE" "SET" CICS pointer "valid until"`、`"The minimum life of a SET buffer" CICS Transaction Server`、`"EXEC CICS RETRIEVE" SET pointer storage freed released "end of task" OR "syncpoint"` などを使いました。見つかったのは TXSeries 9.1 の INTO and SET のページで、`RETRIEVE` についてのものではありません。

<a id="search-ed-labels"></a>
#### Enterprise Developer のラベル

ラベルを説明するページを探した先：

- docs.rocketsoftware.com と microfocus.com の Enterprise Developer のヘルプ（microfocus.com の英語のページは今では見つからないページに行き着きます）
- amc.rocketsoftware.co.jp の Enterprise Developer 3.0、5.0、8.0、10.0、11.0 のページ（3.0 にはラベルがなく、8.0 の英語版は “Full” と “Recognized” を使っています）
- Web 検索 `Enterprise Developer "CICS Support" operand "Syntax checked" "Syntax accepted"`、`Micro Focus Enterprise Server CICS commands "syntax checked" meaning ignored`、`"The READ function is supported" CICS Micro Focus`、`docs.rocketsoftware.com enterprise developer HRRHCAPIAR01 READ CICS`。このうち二つ目で COBEC のメッセージが見つかりました。
