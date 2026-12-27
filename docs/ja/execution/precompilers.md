# プリコンパイラ、コンパイラ、方言、データベースとサブシステム

プリコンパイラ、コンパイラ、方言、データベース、サブシステムの関係と、それぞれを選ぶ設定を説明します。

関連：[input](../using/input/README.md) · [cics](cics.md) · [compatibility](../dialects/compatibility/README.md) · [文書の目次](../README.md#文書の目次)

方言は COBOL コンパイラに属し、データベースはプリコンパイラに属します。各プリコンパイラは 1 つのデータベースのためのもので、Micro Focus の OpenESQL だけが例外です。コンパイラとプリコンパイラは自由に組み合わせられます。Cobaltite はこの三つを別々に設定します：`--dialect`、`--sql`、`[database]`。サブシステムは方言ではなく製品に依存します。

![プリコンパイラ、コンパイラ、方言、データベースとサブシステム](../../execution/precompilers.svg)

## EXEC SQL を含むプログラムのビルド

`EXEC SQL` を含むプログラムは、データに届くまでに 3 つの段階を通ります：

1. プリコンパイラが各 `EXEC SQL` を、そのデータベースのライブラリの呼び出しに置き換えます。
2. COBOL コンパイラが、プリコンパイラの書いたものをコンパイルします。方言はこのコンパイラのものです。
3. 実行時に、クライアントライブラリとリンクされたプログラムがデータベースに接続します。

## プリコンパイラとデータベース：OpenESQL を除き一対一

プリコンパイラは 1 つのデータベースが提供するか、そのために作られたものなので、プリコンパイラを選べばデータベースが決まります。

| プリコンパイラ | データベース |
| --- | --- |
| Pro\*COBOL | Oracle Database |
| Db2 のプリコンパイラ | Db2 |
| HiRDB のプリコンパイラ | HiRDB（日立） |
| ESQL/COBOL | Informix |
| OCESQL（GnuCOBOL と共に使用） | PostgreSQL |
| Micro Focus の OpenESQL | 任意。ODBC、JDBC または ADO.NET 経由で、接続が決めます |

- [input.md](../using/input/databases.md#cobol-でよく使うデータベース) の表にも同じ対応と、各データベースの手続き型言語があります。
- OpenESQL にはデータベースを選ぶ指令がありません。`TARGETDB` はあるデータベース向けに調整するだけで、決めるのは接続です（[OpenESQL](../using/input/openesql.md#odbc-を通したデータベース)）。

## コンパイラとプリコンパイラ：多対多

プリコンパイラが書くのはたいていのコンパイラが受け付ける COBOL なので、Micro Focus のプログラムが Pro\*COBOL を、IBM のプログラムが Db2 を使うこともあります。したがって方言はデータベースを決めません。

- プリコンパイラのオプションは、書き出す COBOL をコンパイラに合わせます。Pro\*COBOL のもの（Programmer's Guide 26、「プリコンパイラのオプション」）：
  - `COMP5`：バイナリ項目を COMP-5 にするか COMP にするか。マニュアルは各プラットフォームのマニュアルに委ねています。
  - `FORMAT=ANSI | TERMINAL | VARIABLE`：ソース行の書式。
  - `NESTED`：コンパイラが入れ子プログラムを受け付けるかどうか。
- コンパイラ自身がプリコンパイラを動かすこともあります。Micro Focus にはそのための指令が 3 つあります：
  - `SQL`：OpenESQL。Cobaltite は `sql = "openesql"` として扱います（[compatibility.md](../dialects/compatibility/README.md#プリコンパイラ)）。
  - `DB2`：`EXEC SQL` を Db2 の呼び出しにします（HRCDRHCDIR7Z）。Cobaltite は拒否します。
  - `COBSQL`：コンパイル中に Pro\*COBOL などの外部プリコンパイラを動かします。まだ調査が必要です。
- つまり、方言によってデータベースに縛られているように見えるプログラムは、実際にはコンパイラの指令かオプションによって縛られており、それがプリコンパイラを指定しています。

## Cobaltite では

Cobaltite は段階 1 の COBOL を書き出しません。インタープリターが `EXEC SQL` を直接実行します。各段階にはそれぞれの設定があります：

| 段階 | 設定 | 決めること |
| --- | --- | --- |
| コンパイラ | `--dialect` | COBOL そのものの構文と規則 |
| プリコンパイラ | `--sql oracle \| openesql`、または Micro Focus の指令 `SQL` | 許される `EXEC SQL` の形、SQLCA、プリコンパイラのオプション（[input.md](../using/input/databases.md#procobol-のデータベース)） |
| データベース | `[database] kind`、`connect` | 本物のデータベースを使うときだけ。現在は Oracle のみ（[input.md](../using/input/databases.md#procobol-のデータベース)） |

- Pro\*COBOL、Db2、HiRDB では、プリコンパイラがすでにデータベースを決めています。`kind` はバージョンを与えるだけです。
- OpenESQL では、プリコンパイラがデータベースを決めないので、別に指定する必要があります。
- 書き出す COBOL をコンパイラに合わせるだけのオプションは、ここではたいてい意味を持ちません。Pro\*COBOL の `COMP5=YES` は COMP の項目を COMP-5 にします。`COMP5=NO` と `FORMAT=TERMINAL` は拒否します（[COMP5 と FORMAT](../using/input/procobol-options.md#comp5-と-format)）。
- `--sql` がなければ、文はその形で判別されます（[input.md](../using/input/README.md)）。たとえば Db2 の rowset です。

## サブシステム：方言ではなく製品が決める

サブシステムは、`EXEC SQL` がデータベースに縛られるようには縛られません。CICS、IMS、IBM MQ、OpenTP1 はそれぞれ提供元が定めた 1 つのインターフェースを持ち、COBOL の方言は呼び出しの意味を変えません。コンパイラが関わるのは 2 か所だけです：プログラムの文字セット（`CHARSET`）と、バイナリ項目の配置です。

| プログラムからの呼び出し方 | 実装 | 合わせる必要があるもの |
| --- | --- | --- |
| `EXEC CICS`、トランスレーター経由 | CICS TS、Enterprise Developer（同じ API のサブセット） | `CHARSET`、トランスレーターのオプション |
| トランスレーター経由の `EXEC DLI`、または `CALL 'CBLTDLI'` | IMS、Enterprise Developer | CICS と同じ |
| `CALL 'MQxxx'`、プリコンパイラなし | IBM MQ（z/OS と分散システム） | コンパイラのバイナリ配置 |
| `CALL 'CBLDCxxx'` と OpenTP1 の `CD` | 日立の OpenTP1 のみ（COBOL85、COBOL2002） | サービスは COMP、XATMI と TX は COMP-5 |
| ISO の `CD`、`SEND`、`RECEIVE` | COBOL システムそのもの | 方言：そもそも持つかどうか |

- **CICS と IMS：**
  - Enterprise Developer は IBM の CICS API の広範なサブセットで、一部の値は固定だと述べています（ED 11.0、BKMDMDINTRS007）。したがって CICS TS のマニュアルが仕様のままで、Cobaltite に実装の設定は要りません。ED が固定する値は[記述](cics.md#micro-focus-の-enterprise-developer)から来ます。
  - 本当の違いは文字セットです。CICS TS は EBCDIC です。ED ではプログラムの `CHARSET` が決め、`DIALECT"ENTCOBOL"` などのメインフレーム方言は `CHARSET"EBCDIC"` を設定します（HRCDRHCDIRB5）。Cobaltite は今のところ `CHARSET"EBCDIC"` のもとで `EXEC CICS` と `EXEC DLI` を拒否します。
  - トランスレーターのオプションは、プリコンパイラのオプションと同じく、プログラムが見るものを変えます：CICS TS の `LINKAGE`、`SYSEIB`、`LENGTH`、`SP`、`DLI`、ED の `CICSECM` の `LINKAGE`、`FUNCTION`、`OPTION`、`EXECDLI`（HRCORHCPRE01～HRCORHCPRE07）。Cobaltite は `LINKAGE` と `NOLINKAGE` を実行し、プログラムの動作を変えるそれ以外のオプションは拒否します（[トランスレータ オプション](cics.md#トランスレータ-オプション)）。
  - EIB と PCB のバイナリ項目は COMP で、どちらでもビッグエンディアンです（ED 2.1、HRLHLHCLANU943）。
  - ED、TXSeries、IMS のマニュアルに書かれていないこと：[検索の記録](../evidence/cics-mq.md#cics-ims-implementations)。
- **IBM MQ：** ただの `CALL` です。構造体はコンパイラのバイナリ配置に従うので、ネイティブのエンコードはコンパイラとプラットフォームで異なります：Windows の Micro Focus COBOL では 546 ではなく 17 です（IBM MQ q091390_、q103960_）。マニュアルに値がない場合は拒否します。Linux と AIX の Micro Focus COBOL の MQENC_NATIVE など、マニュアルに書かれていないこと：[検索の記録](../evidence/cics-mq.md#mq-opentp1-implementations)。
- **OpenTP1：** 日立のみです。サービスは `PIC S9(9) COMP`、XATMI と TX は COMP-5 を使います（3000-3-D55-A0）。日立の `CD`、`SEND`、`RECEIVE` は ISO の通信モジュールではなく OpenTP1 に属するので、`CD` については方言が実行するものを決めます。
- **ISO の通信モジュール：** ISO 2002 以降は廃要素です。富士通 NetCOBOL V11.1 にはありません。

## 未解決

残りの作業は作業台帳にあります：

- 本物の Db2（T0062）、ODBC 経由の OpenESQL の残り（T0512、T0513、T0514、T0545、T0580）、SQL PL のインタープリター（T0067）。T-SQL のインタープリターは設計済み（T0068）で、当面は保留です。
- IBM MQ：記述による応答（T0355）、その後 Cobaltite 自身の MQI を本物の IBM MQ と照合（T0117）。MQCNO、MQOD、MQPMO の後の版（T0472）。
- CICS のトランスレーターのオプション、`CHARSET"EBCDIC"` のもとでの CICS と DL/I（T0470）。
- 日立の OpenTP1 の通信機能（T0470）。
