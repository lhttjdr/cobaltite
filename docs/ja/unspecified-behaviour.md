# マニュアルが定めていない動作

マニュアルをすべて探してもプログラムが何をするかが定まらないとき、Cobaltite がどうするかは一つのモジュールが決めます：拒否するか、警告付きで受け入れるかです。既定は拒否で、今と同じです。

- 状態：モジュールは実装済みです（台帳 T0359）：登録簿、リゾルバー、`[unspecified]` と `--unspecified`、診断、`Unspecified.java`。経路全体を確かめるために三つの点を登録しました。バックエンドのどの箇所もまだ問い合わせないので、動作は変わっていません。箇所を移すのは[領域ごとのタスク](#実装)です。
- すべての箇所は、提案するコードとともに [unspecified-inventory.tsv](../unspecified-inventory.tsv) にあります。
- 調査が先です。[evidence.md](evidence.md) の手順を終えて記録してから、はじめて項目が登録簿に入ります。

関連：[evidence](evidence.md) · [json](json.md) · [lint](lint.md) · [semantic rules](semantic-rules.md)

## 三つのレベル

各点は三つのレベルのいずれかを持ち、`cobaltite.toml` で設定します。既定は `refuse` です。

| レベル | 何が起きるか | 診断 |
|---|---|---|
| `refuse` | 何も実行しない。今と同じ | エラー。その点のコード付き |
| `measured` | 認められた測定元で測った値を使う | 警告。測定元とそのバージョンを示す |
| `unguaranteed` | 登録簿に記録した Cobaltite 自身の選択を使う | 警告。動作が保証されないことを示す |

- `measured` を選んでも、その方言に認められた測定元がないか、記録された値がなければ、拒否します。メッセージはそのどちらかを示します。
- `unguaranteed` を選んでも、その点に記録された選択がなければ、拒否します。
- プログラムの実行中には何も測りません。値は前もって測り、登録簿に記録し、テストで固定します。

## 認められた測定元

認められるのは次のものだけで、それぞれ自分の領域にだけ使えます。

| 測定元 | 対象 | 注記 |
|---|---|---|
| GnuCOBOL、`cobc` 3.2 | GC の方言 | GC では測った値がそのまま証拠です。GC の点は測った時点で未定ではなくなり、証拠が `measured` の規則になって登録簿から外れます。 |
| Oracle Database Free | Pro*COBOL と PL/SQL：データベースが返すもの | プリコンパイラーと SQLLIB は含みません：Oracle Free には Pro*COBOL がありません。 |
| IBM MQ の開発者向けキューマネージャーとその C クライアント | MQI の呼び出し | キューマネージャーとクライアントが行うことだけです。 |

- IBM、Micro Focus、富士通、日立のコンパイラーと実行時システムは、決して測定元になりません。
- したがって Micro Focus、IBM COBOL、CICS、DL/I、RM、富士通、日立の点では、`measured` は拒否します。

## 分類

各項目は ISO COBOL 規格の用語にならった分類を持ちます。

- `undefined`：マニュアルまたは規格が、結果は未定義である、またはプログラムがそうしてはならないと述べているもの。
  - Micro Focus の既定の指令のもとで、ON SIZE ERROR のないゼロ除算。
  - 短いレコードを読んだ後のレコード領域の残り（IBM）。
- `unspecified`：規格が選択を処理系に委ね（ISO の「unspecified」と「implementor-defined」）、ベンダーのマニュアルがその選択を述べていないもの。
  - `ISO1985` で証拠が `open` の規則と、IBM の `run.remainder`。
- `unknown`：マニュアルが禁じてもおらず、処理系に委ねてもいないもの。何も書いていないか、ページどうしが矛盾しています。
  - ほとんどの点：CICS の「API reference はその場合どうなるかを述べていない」、Micro Focus のクラスライブラリのメソッド。

分類はすべての診断に現れ、設定で指定することもできます。既定は変えません。

## 登録簿に入らないもの

次のものはそのままで、方針の対象外です：

- まだ実装していないもの。たとえば MQ のメッセージハンドル。直すには実装します。
- マニュアルがエラーとしているもの。エラーのままです。
- 利用者が与えられるもの：プラットフォーム、ソースのエンコーディング、入力の記述、`cics.tctua`。
- まだ調べていない方言の規則。たとえば富士通と日立の実行時規則。調査が先です。
- アイランドパーサーが認識しなかった文。

## モジュール

モジュールは `cobaltite_rules::unspecified` で、既存の crate の中のモジュールです。独立した crate にはしません。

- `cobaltite-rules` にはすでに 13 の crate が依存しており、すべてのバックエンドが含まれます：`cobaltite-ir`、`-interp`、`-runtime`、`-description`、`-java`、`-llvm`、`-native`、`-semantics`、`-project`、コマンドライン。`cobaltite-cobol` と `cobaltite-parser` は `cobaltite-grammars` を通じて依存しています。
- `cobaltite-plsql` はこの依存を加えます。`cobaltite-rules` は `cobaltite-core` にしか依存しないので、循環はできません。
- 測った値は、規則ファイルと同じく方言とそのバージョンによります。リゾルバーには `Rules` が必要で、それを持つのはこの crate だけです。独立した crate でも結局 `cobaltite-rules` が必要になるか、その複製になります。

### 登録簿

登録簿は TOML ファイルの集まり `crates/cobaltite-rules/unspecified/<area>.toml` で、規則ファイルと同じく `include_str!` で読み込みます。

```toml
[UCI031]
name = "unspecified.cics.read-update-twice"
class = "unknown"
scope = "CICS"              # a dialect (MF, IBM, GC, ...) or a subsystem (CICS, SQL, MQ, ...)
what = "READ UPDATE of a record which the task has read for update already"
searched = "evidence.md#cics-read-update-twice"
values = ["invreq", "same-record"]

[UCI031.unguaranteed]
value = "invreq"
why = "the condition the page gives for a second READ UPDATE of another record"
```

認められた測定元のある点は、測った結果も記録します。測定元とバージョンごとに表を一つ置きます（ここでは SQL の点。CICS には認められた測定元がありません）：

```toml
[[USQ001.measured]]
source = "oracle-free"      # or "cobc", "ibm-mq"
version = "23.5"
value = "..."
test = "crates/cobaltite-interp/tests/sql/cases.rs::..."
```

- `values`：問い合わせる箇所が受け取れる値。その箇所は、実行時規則が `choice` で読むのと同じく、自分の関数で値を読みます。
- `searched` は [evidence.md](evidence.md) の調査記録を指します。
- コードは再利用しません。不要になった点（たとえばマニュアルが見つかったもの）は、理由とともに `retired` の一覧に移します。

### リゾルバー

一つのリゾルバーが、方針と登録簿から決定を作ります：

```rust
pub enum Class { Undefined, Unspecified, Unknown }
pub enum Level { Refuse, Measured, Unguaranteed }

pub struct Point { pub code: String, pub name: String, pub class: Class, /* ... */ }
pub struct Layer { pub default: Option<Level>, pub classes: BTreeMap<Class, Level>, pub rules: BTreeMap<String, Level> }
pub struct Policy { pub project: Layer, pub command: Layer }   // the command line wins

pub enum Decision<'r> {
    Refuse(Refusal),                                   // text with code, and what the user can set
    Accept { value: &'r str, notice: Notice },         // the notice has the level and the source
}

pub fn registry() -> &'static Registry;
impl Registry {
    pub fn decide(&self, code: &str, policy: &Policy) -> Decision<'_>;
}
```

- 方針は `Rules::unspecified` に乗って運ばれるので、規則を持つ箇所はどこでも問い合わせられます：`registry().decide("UCI031", &rules.unspecified)`。そこには `cobaltite_project::rules_of` がファイルに対するプロジェクトの方針を入れ、コマンドラインが `--unspecified` を加えます。
- 測定値は、その測定元が点の範囲に認められているときだけ数えます。複数記録されているときは一致していなければならず、通知は最後のものを挙げます。そうでなければ `measured` は拒否します。
- どのバックエンドも `decide` に問い合わせるだけです。これらの点のために独自の切り替えを持つ crate はありません。
- `Refusal` は今の文言を保ち、コードと、その点にあれば利用者が設定できるレベルを加えます。
- `Notice` は実行単位ごとに一つの受け口に集まります。コマンドラインがそれを下の診断にします。

## 設定

方針は `cobaltite.toml` の `[unspecified]` 節に書き、順序は `[lint]` と同じです。

```toml
[unspecified]
default = "refuse"                     # refuse | measured | unguaranteed
classes = { undefined = "refuse" }
rules = { UCI = "unguaranteed", UCI031 = "refuse", "unspecified.sql.lob-write-without-last" = "measured" }

[[override]]
files = "legacy/**"
unspecified = { rules = { UOO = "unguaranteed" } }
```

- プロジェクト：`[unspecified]`、次にそのファイルに当たる各 `[[override]]`。後のものは、前のものが同じキーに設定したものを置き換えます。点は、そのコードか名前のレベル、なければコードの最も長い接頭辞のレベル、なければ分類のレベル、なければ既定を取ります。
- コマンドラインがプロジェクトに優先します。`--unspecified LEVEL` は、プロジェクトの設定にかかわらずすべての点をそのレベルにします。CI で `--unspecified refuse` による厳格な実行をするときなどです。`--unspecified KEY=LEVEL` はコード、接頭辞、名前、分類を設定し、コマンドラインのレベルに優先します。`check`、`run`、`test`、`ir`、`java`、`compile` で使えます。
- プロジェクトの方針は `ParserSettings::unspecified` に乗り、`cobaltite_project::rules_of` が規則に入れます。したがってコマンドライン、言語サーバー、デスクトップ・アプリケーションは同じように読みます。
- 誤りのある方針は `Config::parse` と `Project::new` が拒否します。`[[override]]` の誤りのメッセージは、その位置とファイルを挙げます。
- 存在しないコード、接頭辞、名前、分類、レベルは `cobaltite.toml` の誤りです：`[lint]` と同じく終了コード 2。
- 実行中に出会う点には、そこへ至った文のソースファイルの方針が使われます。
- `compile` と `java` は変換時に方針を解決し、結果に記録します。別の方針にするには変換し直します。

## コード

コードは lint のコードと同じく英字 3 文字と数字 3 桁で、すべて `U` で始まります。`U` で始まる lint のグループはないので、両者がぶつかることはありません。テストでそれを保ちます。

| 接頭辞 | 領域 |
|---|---|
| `URR` | 規則ファイルの実行時規則、実行時の未定義の結果 |
| `UAR` | 算術 |
| `UDT` | データ、文、組込み関数 |
| `UNC` | DBCS と国別文字 |
| `UFI` | ファイルと SORT |
| `UCA` | CALL、ENTRY、プログラム名 |
| `UCB` | COPY と登録集の探索 |
| `UDI` | 指令、オプション、実行時の構成 |
| `USC` | 画面、ACCEPT と DISPLAY |
| `UXJ` | XML と JSON |
| `UOO` | Micro Focus のクラスライブラリ |
| `USQ` | EXEC SQL |
| `UPL` | PL/SQL インタープリター |
| `UMQ` | IBM MQ |
| `UCI` | CICS |
| `UDL` | DL/I |

名前は `unspecified.<area>.<name>` で、lint の規則の `lint.<group>.<name>` に対応します。

## 登録済みの点

今登録簿にある点と、それを受け入れられるレベルです。行はテストが登録簿と一致させます。

| コード | 名前 | 分類 | 範囲 | レベル |
|---|---|---|---|---|
| `UDI006` | `unspecified.directives.dbspace-mixed-ebcdic` | undefined | MF | refuse |
| `UMQ001` | `unspecified.mq.mqlong-byte-order` | unknown | MQ | refuse |
| `URR035` | `unspecified.run.byte-order-mf` | unknown | MF | refuse, unguaranteed |
| `USQ001` | `unspecified.sql.lob-write-polling-not-ended` | unknown | SQL | refuse |
| `USQ002` | `unspecified.sql.lob-write-next-without-first` | unknown | SQL | refuse |
| `USQ003` | `unspecified.sql.lob-write-next-with-offset` | unknown | SQL | refuse |
| `USQ004` | `unspecified.sql.lob-allocated-changed` | unknown | SQL | refuse |
| `USQ005` | `unspecified.sql.lob-disable-buffering-unflushed` | unknown | SQL | refuse |
| `USQ006` | `unspecified.sql.bfile-opened-twice` | unknown | ORACLE | refuse |
| `USQ007` | `unspecified.sql.lob-opened-twice` | unknown | ORACLE | refuse |
| `USQ008` | `unspecified.sql.bfile-not-opened` | unknown | ORACLE | refuse |
| `USQ017` | `unspecified.sql.ora-01405-text` | unknown | SQL | refuse |
| `USQ027` | `unspecified.sql.returning-into-descriptor` | unknown | SQL | refuse |
| `USQ028` | `unspecified.sql.oraca-text-not-parsed` | unknown | SQL | refuse |
| `USQ029` | `unspecified.sql.db2-cursor-rows` | unknown | IBM | refuse |
| `USQ030` | `unspecified.sql.describe-name-too-long` | unknown | SQL | refuse |
| `USQ031` | `unspecified.sql.bind-variables-over-sqldnum` | unknown | SQL | refuse |
| `USQ032` | `unspecified.sql.sqlerrd-after-null-without-indicator` | undefined | SQL | refuse |
| `USQ033` | `unspecified.sql.openesql-picx-from-binary` | unknown | MF | refuse |
| `USQ034` | `unspecified.sql.block-after-ora-01405` | unknown | SQL | refuse |
| `USQ035` | `unspecified.sql.sqlerrd3-after-sql-02112` | undefined | SQL | refuse |
| `USQ037` | `unspecified.sql.set-descriptor-value-out-of-range` | unknown | SQL | refuse |
| `USQ038` | `unspecified.sql.returned-length-fixed-character` | undefined | SQL | refuse |
| `USQ039` | `unspecified.sql.ansi-type-cobol-datatype` | unknown | SQL | refuse |
| `USQ041` | `unspecified.sql.bind-variables-over-count` | unknown | SQL | refuse |
| `USQ043` | `unspecified.sql.describe-input-returning` | unknown | SQL | refuse |
| `USQ044` | `unspecified.sql.openesql-execute-immediate-for` | unknown | MF | refuse |
| `USQ046` | `unspecified.sql.openesql-fetch-previous` | unknown | MF | refuse |
| `USQ047` | `unspecified.sql.openesql-gen-hv-table-in-group` | unknown | MF | refuse |

- `UDI006`：Visual COBOL の HRCDRHCDIR2J がその動作を未定義としています。受け入れるレベルはありません。
- `UMQ001`：IBM MQ の開発者向けキュー・マネージャーは認められた測定元ですが、まだ何も測っていないので、`measured` でも拒否します。
- `URR035`：Micro Focus のバイト順、つまり機械のバイト順（HRLHLHCLANU944）。`unguaranteed` は `MF-run.toml` が仮定するリトル・エンディアンを取ります。

## EXEC SQL の点

EXEC SQL のうち、マニュアルが書いていない、または結果を未定義とするために拒否する 26 か所を `USQ001` から `USQ047` までの点として登録しました（台帳 T0362）。`USQ013` は廃止しました。既定では拒否します。どれもまだ `values` を持たないので、受け入れるレベルはありません。

- テキストはその場所のテキストのままで、登録簿のテキストを括弧に入れて足します。
- Rust と Java は同じように判定します。`cobaltite-ir` がソースファイルのポリシーが `USQ` の各点に与えるレベルを各文に入れ（`Sql::unspecified`）、`cobaltite-description`（インタープリターとコンパイルしたプログラム）と `CobolSql.java` がそれで登録簿に問い合わせます。
- 範囲：`SQL` が 18（プリコンパイラーまたは SQLLIB が決めるもので、測定元なし）、`ORACLE` が 3（データベースが答えるもので、Oracle Database Free で測定できる）、`MF` が 4（OpenESQL）、`IBM` が 1（Db2）。
- 検索の記録は [evidence.md](evidence.md) の「Pro\*COBOL：マニュアルが決めていない EXEC SQL の点」にあります。

Oracle Database Free でまだ測定すべきもの。どの点も先に `values` を、その場所はそれを受け取るコードを必要とします。

| 点 | 測定する内容 |
|---|---|
| `USQ006` | ロケーターが開いた BFILE をもう一度 OPEN する：エラーになるか、どのエラーか |
| `USQ007` | 開いている内部 LOB をもう一度 OPEN する：エラーになるか、どのエラーか |
| `USQ008` | 開いていない BFILE の READ、LOAD FROM FILE または DESCRIBE：どのエラーか、どの値か |

`USQ013`（行のない RETURNING ... INTO）は廃止しました。Cobaltite が受け付ける文はどれもそこに達しません（2026-12-24 に Oracle Database Free 23ai で実測、台帳 T0362）。

- 行のない UPDATE と DELETE は NOT FOUND で終わり、こちらが先に来る。
- エラーなしで行を返さないのは MERGE だけで（`SQL%ROWCOUNT` は 0、INTO の後の変数は変わらない）、文法はまだ MERGE の RETURNING を受け付けない。その箇所はいま Cobaltite の欠陥として報告し、MERGE ... RETURNING には新しいコードが要る。
- INSERT ... SELECT は RETURNING を取らない（ORA-03049）。INSERT ... VALUES は常にその行を返す。

一覧のうちコードのない行：

- 別の点と同じもの：`USQ009` から `USQ011`（データベース上の `USQ001` から `USQ003`）、`USQ040`（`USQ039`）、`USQ042`（`USQ038`）、`USQ018` から `USQ020`（`USQ017`：リリース 21、22 から 25、8.0.5 より前の ORA-01405 のテキストで、リリース 20 のものと同じ箇所で拒否される）。
- 点ではないもの。足りないもの（ソースのエンコーディングや入力の記述）を利用者が与えられるか、前の値が分からないため：`USQ016`、`USQ021` から `USQ023`、`USQ036`、`USQ045`。
- 点ではないもの。Cobaltite の制限のため：`USQ024`（Cobaltite は文字で送受信する）、`USQ026`（クライアントのコードページの設定がまだない）。`USQ025` は拒否ではなくラベル、`USQ049` は 2026-12-22 の利用者の決定です。
- まだ移していないもの：`USQ014` と `USQ015`（CALL "SQLROWIDGET" は CALL で、ポリシーを運ばない）、`USQ012`（文を知らないデコーダー）、`USQ048`（オプション COMP5。オプションを読むときに拒否する）、`USQ050`（COBSQL。`cobaltite-semantics` にある）。

## JSON

これらの点は、一つの経路で `check`、`run`、`test` の JSON に届きます。

- 実行前に見つかる点（低水準化、オプション、登録集）は、種類 `unspecified` の診断です：

  ```json
  {"severity": "warning", "kind": "unspecified", "id": "UCI031", "name": "unspecified.cics.read-update-twice",
   "class": "unknown", "level": "unguaranteed", "source": null, "text": "...", "position": {...}}
  ```

  - `refuse` のときは `error` で、今の `run.program.not-executable` と同じく終了コード 1 に数えます。
  - `measured` のとき `source` は `{"name": "oracle-free", "version": "23.5"}` です。
- 実行中に見つかる点は、`run` の文書に `"unspecified": [{"id", "name", "class", "level", "source", "count", "position"}]` として、最初の位置と到達した回数とともに並びます。
- 実行中の拒否は `end: "error"` で終わり、`failure` に `"id"` が加わります。
- テキスト出力では、各通知は最後に、プログラムが書いたものの後で、標準エラーに 1 行で出ます。
- `run.rules.assumed` は、実行時規則が登録簿に移るまで残ります。
- 診断と一覧は `cobaltite_cli::unspecified` が書き、[json.md](json.md) が説明します。診断の ID は lint と同じく点のコードなので、`cobaltite_semantics::ids` には載せません。
- 実行中に問い合わせる箇所はまだないので、`run` の文書にはまだ `unspecified` の一覧がありません。最初のそうした箇所とともに加わります。

## テスト

- 登録簿：コードは一意で形式が正しく、再利用されず、各項目に分類、調査記録、値があること。コードで問い合わせるコードはすべて登録簿にあり、登録簿の項目はすべてどこかで問い合わされること。モジュールとともに登録した三つの点は、まだ問い合わされないものとして挙げてあります（`crates/cobaltite-rules/tests/unspecified.rs` の `NOT_YET_ASKED`）。この一覧は減るだけです。
- 各点：`refuse` のテストと、その点が持つ各レベルのテストを一つずつ。コードとマニュアルのページを示します。
- 測った値：コード、測定元、そのバージョンを示すテスト。測定元があるとき（`COBALTITE_COBC`、`COBALTITE_ORACLE`、`tools/mq-qm.sh` の MQ キューマネージャー）は測定元と照らして記録した値を確かめ、ないときは記録した値が使われることを確かめます。
- 文書のコードの表は登録簿から生成し、テストで両者を等しく保ちます。

## 値のない実行時規則

リゾルバーは、`cobaltite-rules` の `run.rs` にある `SELDOM_NEEDED` の代用値に取って代わります。

現在：

- `Run::for_programs` は、方言に値のない 20 の規則を代用値で埋め、そのキーを覚えておきます。プログラムがそのどれかを必要とするとき、`cobaltite-ir` が拒否します（`needs`、「there is no rule for ...」）。
- この 20 に入らない規則（たとえば `run.arithmetic`）に値がなければ、その方言のすべてのプログラムを拒否します（「it is not known how ... executes programs」）。
- 本来の対象以外にも読まれる規則があります。`run.arithmetic` の `is_limited` と `is_exact` は、引数の符号、Micro Focus の国別項目、関数も決めています：`cobaltite-ir` の `environment.rs`、`lower.rs`、`operands.rs`、`national.rs`、`cobaltite-runtime` の `calls.rs`、`cobaltite-interp` の `lib.rs`。

リゾルバーを入れた後：

- 実行時規則は方言によらずそれぞれ一つのコード（`URR`）を持ちます。ある方言にその値がないことが、その方言の登録簿の点です。
- `RunRules` は値のない規則を代用値ではなく不明として持ちます。そのアクセサーはリゾルバーの決定を取ります：規則ファイルの値、測った値、記録した選択（今の代用値と、その理由）、またはコード付きの拒否です。
- `RunRules` のフィールドはこれらのアクセサーを通してしか読めないので、決定なしに代用値を読むことはできません。コンパイラーがそれを確かめます：フィールドは非公開です。
- 規則を本来の対象以外に使うのは欠陥です：その対象には自分の規則か自分の点を持たせます。そうすれば `run.arithmetic` に値がなくても、拒否するのは算術を必要とするものだけで、すべてのプログラムではなくなります。

## インタープリター、Java、コンパイルしたプログラム

三つはどのレベルでも同じことをしなければなりません。

- 実行前に見つかる点は、三つが共有する `cobaltite-ir` と意味解析で決めます。
- 実行中に見つかる点は、インタープリターとコンパイルしたプログラムが共有する `cobaltite-runtime` と `cobaltite-description` で決めます。
- Java は純粋な Java のままです。`Unspecified.java` は、各点・各レベルでの Rust の決定をその文言とともに持ちます。`crates/cobaltite-java/tests/unspecified.rs` がそれを生成し（`COBALTITE_WRITE_UNSPECIFIED=1`）、ファイルと比べ、`java` で実行して決定を一つずつ Rust と比べます。
- 変換したプログラムは解決済みの方針を表として持ち（`Policy::resolved`）、Rust のコードが `decide` に問い合わせるのと同じように `Unspecified.decide(code, level)` に問い合わせます。
- 警告と拒否の文言はどこでも同じです：モジュールの一つの関数が書き、`Unspecified.java` も同じ文言を持ちます。
- 相互検証のテストは、各ケースを三つのレベルでインタープリター、Java、コンパイルしたプログラムに通し、出力、終わり方、失敗、`unspecified` の一覧をバイト単位で比べます。
- 選んだ値を実現できないバックエンドは、コードとバックエンドの名前を示して拒否します。

## 一覧

[unspecified-inventory.tsv](../unspecified-inventory.tsv) は 490 行です：マニュアルが述べていない、または結果を未定義としているために拒否する箇所、値のない実行時規則、証拠 `open` または `assumed` で受け入れている実行時規則。

- 448 行は `crates/` で拒否の文言の言い回しから見つけ、手で絞り込みました。4 行は実行時の未定義の結果、21 行は値のない実行時規則（`SELDOM_NEEDED` の 20 の代用値と、実行全体を拒否する箇所）、14 行は受け入れている規則、3 行は MQ です。
- 分類は第一の見立てです：`undefined` 43、`unspecified` 7、`unknown` 440。
- コードは提案です。登録簿のタスクが、一つの点である箇所（インタープリターとコンパイルしたプログラムでの同じ検査など）をまとめます。

| 接頭辞 | 行数 | 分類 | 測定元 |
|---|---|---|---|
| `URR` | 39 | undefined 4、unspecified 6、unknown 29 | `ISO1985` だけ GC の値 |
| `UAR` | 11 | undefined 4、unknown 7 | なし |
| `UDT` | 41 | undefined 4、unknown 37 | GnuCOBOL 1 |
| `UNC` | 18 | undefined 1、unknown 17 | なし |
| `UFI` | 14 | undefined 6、unknown 8 | なし |
| `UCA` | 16 | undefined 1、unspecified 1、unknown 14 | なし |
| `UCB` | 5 | unknown 5 | なし |
| `UDI` | 58 | undefined 5、unknown 53 | なし |
| `USC` | 34 | unknown 34 | GnuCOBOL 14 |
| `UXJ` | 16 | unknown 16 | なし |
| `UOO` | 130 | undefined 14、unknown 116 | なし |
| `USQ` | 50 | undefined 4、unknown 46 | 47 はおそらく Oracle Free（データベースが返す部分） |
| `UMQ` | 3 | unknown 3 | IBM MQ の開発者向けキューマネージャー |
| `UCI` | 52 | unknown 52 | なし |
| `UDL` | 3 | unknown 3 | なし |

一覧からわかること：

- 測った値を持つ点はまだありません。
- GnuCOBOL の 15 の点はそのまま測れます。測れば規則になり、登録簿から外れます。
- SQL の 50 の点のうち、Micro Focus OpenESQL の点には測定元がありません。Pro*COBOL の点は、データベースと SQLLIB のどちらが決めるかをそれぞれ確かめる必要があり、測れるのは前者だけです。
- MQ：プログラムが 2 進項目を宣言していないときの MQLONG フィールドのバイト順と、C の宣言と異なる MQSD の COBOL 宣言。
- PL/SQL：言い回しからは点が見つかりませんでした。その 136 の拒否はまだ実装していないものです。そのタスクで確かめます。測定元は Oracle Free です。

## 未解決の問題

- 決定済み（2026-12-24）：今は証拠 `open` または `assumed` で実行している 14 の実行時規則は登録簿に入り、他の点と同じく既定で拒否します。それを必要とするテストや例はレベルを明示します。
- GnuCOBOL を測定元とする項目：測れば規則になり、これは既存の証拠の規則どおりです。登録簿はそれらを測るまでのあいだだけ持ちます。

## 実装

タスクは次の順です。最初のタスクが他のすべてに先立ち、その後の領域ごとのタスクは並行できます。

1. モジュール：登録簿の形式、読み込み、リゾルバー、`cobaltite.toml` と `--unspecified` からの `Policy`、通知の受け口、診断と JSON の項目、`Unspecified.java` とその生成、登録簿のテスト、文書（json.md、このページ）。この時点ではどの点も移しません。完了（T0359）。
2. 実行時規則：`SELDOM_NEEDED` をなくし、`RunRules` にリゾルバーに問い合わせるアクセサーを持たせ、本来の対象以外に読まれている規則を分けます。
3. 領域ごとに一つのタスクが、その箇所をリゾルバーに移します：登録簿の項目、調査記録、各レベルのテスト、Java の側。
   - Micro Focus と Pro*COBOL が先：`UAR`、`UDI`、`USQ`、次に `UOO`、`UXJ`、`USC`、`UNC`、`UDT`、`UFI`、`UCA`、`UCB`。
   - その後 `UCI`、`UDL`、`UMQ`。
   - GnuCOBOL の点は `cobc` で測り、代わりに規則にします。
