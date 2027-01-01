# マニュアルが定めていない動作

マニュアルをすべて探してもプログラムが何をするかが定まらないとき、Cobaltite がどうするかは一つのモジュールが決めます：拒否するか、警告付きで受け入れるかです。既定は拒否です。別の既定を持つ少数の点だけが例外です。

- 状態：モジュールは実装済みです：登録簿、リゾルバー、`[unspecified]` と `--unspecified`、診断、`Unspecified.java`。各点を登録しています（[登録済みの点](#登録済みの点)を参照）。それらに出会う箇所はリゾルバーに問い合わせます。残りの箇所を移すのは[領域ごとのタスク](#実装)です。
- すべての箇所は、提案するコードとともに [unspecified-inventory.tsv](../unspecified-inventory.tsv) にあります。
- 調査が先です。[evidence.md](evidence/README.md) の手順を終えて記録してから、はじめて項目が登録簿に入ります。

関連：[evidence](evidence/README.md) · [json](using/json.md) · [lint](using/lint.md) · [semantic rules](execution/semantic-rules.md)

## 三つのレベル

各点は三つのレベルのいずれかを持ち、`cobaltite.toml` で設定します。既定は `refuse` ですが、[登録済みの点](#登録済みの点)で別のレベルに `(default)` と付いた点は除きます。

| レベル | 何が起きるか | 診断 |
|---|---|---|
| `refuse` | 何も実行しない。今と同じ | エラー。その点のコード付き |
| `measured` | 認められた測定元で測った値を使う | 警告。測定元とそのバージョンを示す |
| `unguaranteed` | 登録簿に記録した Cobaltite 自身の選択を使う | 警告。動作が保証されないことを示す |

- `measured` を選んでも、その方言に認められた測定元がないか、記録された値がなければ、拒否します。メッセージはそのどちらかを示します。
- `unguaranteed` を選んでも、その点に記録された選択がなければ、拒否します。
- 既定が `unguaranteed` の点は、記録された選択で続行し、実行の後に警告を一つ出します。そこで止めると、誰もが期待する結果になる普通のプログラムが止まるからです。`refuse` を選べば、ほかの点と同じく止まります：`--unspecified refuse`、`--unspecified CODE=refuse`、または `cobaltite.toml` の同じ設定です。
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
- まだ調べていない方言の規則。たとえば富士通の実行時規則。調査が先です。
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
scope = "CICS"              # a dialect (MF, IBM, GC, ...) or a subsystem (CICS, SQL, MQ, ...); several with ", " between them
what = "READ UPDATE of a record which the task has read for update already"
searched = "docs/evidence/cics-mq.md#cics-and-dli-points-no-manual-settles: READ (dfhp4_read)"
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
- `searched` は [evidence.md](evidence/README.md) の調査記録を指します。
- `default = "unguaranteed"`：コマンドラインにもプロジェクトにも設定がないときのレベル。`[….unguaranteed]` に選択が必要です。このキーがなければ `refuse` で、それは書きません。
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

- プロジェクト：`[unspecified]`、次にそのファイルに当たる各 `[[override]]`。後のものは、前のものが同じキーに設定したものを置き換えます。点は、そのコードか名前のレベル、なければコードの最も長い接頭辞のレベル、なければ分類のレベル、なければプロジェクトの既定、なければその点自身の既定（ほとんどは `refuse`）を取ります。したがってプロジェクトの `default = "refuse"` は、自分で続行する点も止めます。
- コマンドラインがプロジェクトに優先します。`--unspecified LEVEL` は、プロジェクトの設定にかかわらずすべての点をそのレベルにします。CI で `--unspecified refuse` による厳格な実行をするときなどです。`--unspecified KEY=LEVEL` はコード、接頭辞、名前、分類を設定し、コマンドラインのレベルに優先します。`check`、`run`、`test`、`ir`、`java`、`compile` で使えます。
- プロジェクトの方針は `ParserSettings::unspecified` に乗り、`cobaltite_project::rules_of` が規則に入れます。したがってコマンドライン、言語サーバー、デスクトップ・アプリケーションは同じように読みます。
- 誤りのある方針は `Config::parse` と `Project::new` が拒否します。`[[override]]` の誤りのメッセージは、その位置とファイルを挙げます。
- 存在しないコード、接頭辞、名前、分類、レベルは `cobaltite.toml` の誤りです：`[lint]` と同じく終了コード 2。
- 実行中に出会う点には、そこへ至った文のソースファイルの方針が使われます。呼び出されたプログラム、入れ子のプログラム、メソッド、宣言部分の文でも、複数のプログラムが使う `EXTERNAL` ファイルでも同じです。
- copybook から来た文には、それをコピーするプログラムの方針が使われます。copybook に対する `[[override]]` で有効なのは `encoding` だけです。
- 文に属さないもの、つまり実行時構成ファイルと実行のコマンドラインには、最初のプログラムの方針が使われます。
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
| `USR` | ソースのテキスト：その行 |
| `USC` | 画面、ACCEPT と DISPLAY |
| `UXJ` | XML と JSON |
| `UOO` | Micro Focus のクラスライブラリ |
| `USQ` | EXEC SQL |
| `UPL` | PL/SQL インタープリター |
| `UMQ` | IBM MQ |
| `UCI` | CICS |
| `UDL` | DL/I |
| `UTP` | 日立 OpenTP1 |

名前は `unspecified.<area>.<name>` で、lint の規則の `lint.<group>.<name>` に対応します。

## 登録済みの点

今登録簿にある点と、それを受け入れられるレベルです。行はテストが登録簿と一致させます。

| コード | 名前 | 分類 | 範囲 | レベル |
|---|---|---|---|---|
| `UAR001` | `unspecified.arithmetic.floating-items-mf` | unknown | MF | refuse, unguaranteed |
| `UAR002` | `unspecified.arithmetic.display-signed-or-decimal-literal-mf` | unknown | MF | refuse |
| `UAR003` | `unspecified.arithmetic.comp-2-decimal-sign-vax` | unknown | MF | refuse |
| `UAR004` | `unspecified.arithmetic.non-integer-exponent-mf` | unknown | MF | refuse |
| `UAR006` | `unspecified.arithmetic.remainder-fp-rounding` | unknown | MF | refuse |
| `UAR007` | `unspecified.arithmetic.not-on-size-error-checkdiv-acos` | unknown | MF | refuse |
| `UAR012` | `unspecified.arithmetic.approximate-functions-mf` | unknown | MF | refuse, unguaranteed |
| `UAR013` | `unspecified.arithmetic.digits-beyond-picture-mf` | unknown | MF | refuse, unguaranteed |
| `UAR014` | `unspecified.arithmetic.signed-or-spaced-literal-mf` | unknown | MF | refuse |
| `UAR015` | `unspecified.arithmetic.all-to-number-not-display-mf` | unknown | MF | refuse |
| `UAR016` | `unspecified.arithmetic.bitwise-signed-operand-mf` | unknown | MF | refuse |
| `UAR017` | `unspecified.arithmetic.bitwise-not-without-item-mf` | unknown | MF | refuse |
| `UAR018` | `unspecified.arithmetic.bitwise-decimals-mf` | unknown | MF | refuse |
| `UAR019` | `unspecified.arithmetic.unstring-size-of-number-mf` | unknown | MF | refuse |
| `UAR020` | `unspecified.arithmetic.unused-half-byte-mf` | undefined | MF | refuse, unguaranteed |
| `UAR021` | `unspecified.arithmetic.digits-of-eight-bytes-mf` | unknown | MF | refuse, unguaranteed |
| `UAR022` | `unspecified.arithmetic.negative-zero-edited-mf` | unknown | MF | refuse, unguaranteed |
| `UAR023` | `unspecified.arithmetic.position-ending-in-half-ibm` | unknown | IBM | refuse |
| `UAR024` | `unspecified.arithmetic.position-with-decimals-rm` | unknown | RM | refuse |
| `UAR025` | `unspecified.arithmetic.remainder-quotient-with-p-mf` | unknown | MF | refuse, unguaranteed |
| `UAR026` | `unspecified.arithmetic.remainder-quotient-with-p-ibm` | unknown | IBM | refuse, unguaranteed |
| `UAR027` | `unspecified.arithmetic.unused-half-byte` | undefined | IBM, RM, ISO | refuse, unguaranteed |
| `UCA001` | `unspecified.calls.omitted-parameter-passed-on-gc` | unknown | GC | refuse, measured |
| `UCA002` | `unspecified.calls.null-address-omitted-gc` | unknown | GC | refuse, measured |
| `UCA017` | `unspecified.calls.invoked-in-call-prototype-mf` | unknown | MF | refuse, unguaranteed |
| `UCA018` | `unspecified.calls.returning-in-one-program-1024-mf` | unknown | MF | refuse, unguaranteed |
| `UCA019` | `unspecified.calls.other-convention-in-called-program-mf` | undefined | MF | refuse |
| `UCA020` | `unspecified.calls.returning-address-1024-mf` | unknown | MF | refuse |
| `UCA021` | `unspecified.calls.run-time-system-1024-mf` | unknown | MF | refuse |
| `UCA022` | `unspecified.calls.returning-beyond-system-area-mf` | undefined | MF | refuse |
| `UCA030` | `unspecified.calls.prototype-mismatch-mf` | unknown | MF | refuse, unguaranteed |
| `UCA031` | `unspecified.calls.prototype-and-definition-differ-mf` | unknown | MF | refuse, unguaranteed |
| `UCA032` | `unspecified.calls.several-prototypes-of-a-name-mf` | unknown | MF | refuse, unguaranteed |
| `UCA033` | `unspecified.calls.prototype-after-a-program-mf` | unknown | MF | refuse, unguaranteed |
| `UCA034` | `unspecified.calls.prototype-parameter-class-mf` | unknown | MF | refuse, unguaranteed |
| `UCA035` | `unspecified.calls.prototype-numeric-literal-mf` | unknown | MF | refuse, unguaranteed |
| `UCA036` | `unspecified.calls.delimited-only-spaces-mf` | unknown | MF | refuse, unguaranteed |
| `UCA037` | `unspecified.calls.literal-of-a-program-prototype-mf` | unknown | MF | refuse, unguaranteed |
| `UCA040` | `unspecified.calls.returning-from-run-time-routine-mf` | undefined | MF | refuse, unguaranteed |
| `UCA041` | `unspecified.calls.status-of-run-not-comp-5-mf` | undefined | MF | refuse, unguaranteed |
| `UCA042` | `unspecified.calls.case-inside-double-byte-character-mf` | unknown | MF | refuse, unguaranteed |
| `UCA044` | `unspecified.calls.overlapping-arguments-of-routine-mf` | unknown | MF | refuse, unguaranteed |
| `UCA050` | `unspecified.calls.return-code-after-short-item-mf` | unknown | MF | refuse |
| `UCA051` | `unspecified.calls.status-of-read-over-the-end-mf` | unknown | MF | refuse, unguaranteed |
| `UCA053` | `unspecified.calls.number-of-failure-of-byte-stream-routine-mf` | unknown | MF | refuse, unguaranteed |
| `UCA054` | `unspecified.calls.write-behind-the-end-mf` | unknown | MF | refuse, unguaranteed |
| `UCA055` | `unspecified.calls.value-of-byte-stream-routine-mf` | undefined | MF | refuse |
| `UCA056` | `unspecified.calls.byte-stream-and-cobol-open-mf` | undefined | MF | refuse |
| `UCA057` | `unspecified.calls.number-of-failure-of-file-routine-mf` | unknown | MF | refuse, unguaranteed |
| `UCA058` | `unspecified.calls.number-of-other-failure-of-file-routine-mf` | unknown | MF | refuse |
| `UCA059` | `unspecified.calls.details-of-missing-file-mf` | unknown | MF | refuse, unguaranteed |
| `UCA060` | `unspecified.calls.file-for-which-routine-tells-nothing-mf` | undefined | MF | refuse |
| `UCA061` | `unspecified.calls.value-of-filename-routine-mf` | undefined | MF | refuse |
| `UCA062` | `unspecified.calls.split-of-file-in-root-mf` | unknown | MF | refuse, unguaranteed |
| `UCA063` | `unspecified.calls.split-with-separators-of-windows-mf` | unknown | MF | refuse, unguaranteed |
| `UCA064` | `unspecified.calls.join-with-path-of-one-letter-mf` | unknown | MF | refuse, unguaranteed |
| `UCA065` | `unspecified.calls.split-join-group-of-23-bytes-mf` | unknown | MF | refuse, unguaranteed |
| `UCA066` | `unspecified.calls.parameter-named-twice-mf` | unknown | MF | refuse, unguaranteed |
| `UCA067` | `unspecified.calls.parameter-beside-redefined-mf` | unknown | MF | refuse, unguaranteed |
| `UCA069` | `unspecified.calls.alloc-mem-of-no-bytes-mf` | unknown | MF | refuse, unguaranteed |
| `UCA070` | `unspecified.calls.alloc-mem-reserved-flag-mf` | undefined | MF | refuse, unguaranteed |
| `UCA071` | `unspecified.calls.alloc-mem-of-much-shared-memory-mf` | unknown | MF | refuse, unguaranteed |
| `UCA072` | `unspecified.calls.contents-of-allocated-memory-mf` | undefined | MF | refuse, unguaranteed |
| `UCA073` | `unspecified.calls.pointer-of-failed-alloc-mem-mf` | unknown | MF | refuse, unguaranteed |
| `UCA074` | `unspecified.calls.alloc-mem-pointer-below-level-01-mf` | undefined | MF | refuse, unguaranteed |
| `UCA075` | `unspecified.calls.free-mem-of-null-mf` | unknown | MF | refuse, unguaranteed |
| `UCA076` | `unspecified.calls.free-mem-of-other-address-mf` | undefined | MF | refuse |
| `UCA077` | `unspecified.calls.memory-of-ended-initial-program-mf` | unknown | MF | refuse, unguaranteed |
| `UCA078` | `unspecified.calls.address-beside-redefined-parameters` | unknown | MF, IBM | refuse, unguaranteed |
| `UCA079` | `unspecified.calls.call-of-a-user-function-mf` | unknown | MF | refuse |
| `UCA080` | `unspecified.calls.program-and-user-function-of-one-name-mf` | unknown | MF | refuse |
| `UCA081` | `unspecified.calls.user-function-without-a-result-mf` | unknown | MF | refuse, unguaranteed |
| `UCA082` | `unspecified.calls.unquoted-program-id-with-case-mf` | unknown | MF | refuse, unguaranteed |
| `UCA083` | `unspecified.calls.two-names-of-one-file-mf` | unknown | MF | refuse |
| `UCI001` | `unspecified.cics.bms-character-in-column-72` | unknown | CICS | refuse |
| `UCI002` | `unspecified.cics.bms-initial-cut-in-a-character` | unknown | CICS | refuse |
| `UCI003` | `unspecified.cics.utf16-odd-length` | unknown | CICS | refuse |
| `UCI004` | `unspecified.cics.utf16-byte-order-mark` | unknown | CICS | refuse |
| `UCI005` | `unspecified.cics.put-container-datatype-and-fromccsid-without-channel` | unknown | CICS | refuse |
| `UCI006` | `unspecified.cics.noconvert-with-ccsid-to-convert-into` | unknown | CICS | refuse |
| `UCI007` | `unspecified.cics.get-container-two-conditions` | unknown | CICS | refuse |
| `UCI009` | `unspecified.cics.byteoffset-and-lengerr` | unknown | CICS | refuse |
| `UCI010` | `unspecified.cics.condition-default-action` | unknown | CICS | refuse |
| `UCI013` | `unspecified.cics.document-symbol-without-value` | unknown | CICS | refuse |
| `UCI014` | `unspecified.cics.document-bookmark-top` | unknown | CICS | refuse |
| `UCI015` | `unspecified.cics.document-bookmark-twice` | unknown | CICS | refuse |
| `UCI016` | `unspecified.cics.document-overlay-of-bookmarks` | unknown | CICS | refuse |
| `UCI017` | `unspecified.cics.templaterr-offset` | unknown | CICS | refuse |
| `UCI018` | `unspecified.cics.symbol-list-without-equals-sign` | unknown | CICS | refuse |
| `UCI019` | `unspecified.cics.symbolerr-offset` | unknown | CICS | refuse |
| `UCI020` | `unspecified.cics.eib-field-in-started-task` | unknown | CICS | refuse |
| `UCI021` | `unspecified.cics.eib-field-not-known` | unknown | CICS | refuse |
| `UCI022` | `unspecified.cics.spool-class` | unknown | CICS | refuse |
| `UCI023` | `unspecified.cics.spool-second-report` | unknown | CICS | refuse |
| `UCI029` | `unspecified.cics.token-of-another-file` | unknown | CICS | refuse |
| `UCI030` | `unspecified.cics.browse-token-not-named` | unknown | CICS | refuse |
| `UCI031` | `unspecified.cics.read-update-twice` | unknown | CICS | refuse |
| `UCI032` | `unspecified.cics.write-relative-record-there` | unknown | CICS | refuse |
| `UCI033` | `unspecified.cics.rewrite-esds-length` | unknown | CICS | refuse |
| `UCI034` | `unspecified.cics.browse-update-twice` | unknown | CICS | refuse |
| `UCI035` | `unspecified.cics.retrieve-in-task-started-with-channel` | unknown | CICS | refuse |
| `UCI036` | `unspecified.cics.startcode-in-task-started-with-channel` | unknown | CICS | refuse |
| `UCI037` | `unspecified.cics.multipart-form` | unknown | CICS | refuse |
| `UCI039` | `unspecified.cics.http-header-twice` | unknown | CICS | refuse |
| `UCI040` | `unspecified.cics.user-protocol-extract` | unknown | CICS | refuse |
| `UCI041` | `unspecified.cics.url-not-ascii` | unknown | CICS | refuse |
| `UCI042` | `unspecified.cics.url-fragment` | unknown | CICS | refuse |
| `UCI043` | `unspecified.cics.url-without-path` | unknown | CICS | refuse |
| `UCI044` | `unspecified.cics.mediatype-without-content-type` | unknown | CICS | refuse |
| `UCI045` | `unspecified.cics.user-protocol-send` | unknown | CICS | refuse |
| `UCI046` | `unspecified.cics.send-without-chunking-during-chunks` | unknown | CICS | refuse |
| `UCI047` | `unspecified.cics.chunkend-without-chunk` | unknown | CICS | refuse |
| `UCI048` | `unspecified.cics.mediatype-not-ascii` | unknown | CICS | refuse |
| `UCI049` | `unspecified.cics.trailing-header` | unknown | CICS | refuse |
| `UCI050` | `unspecified.cics.header-after-eventual` | unknown | CICS | refuse |
| `UCI051` | `unspecified.cics.commarea-and-channel` | unknown | CICS | refuse |
| `UCI052` | `unspecified.cics.item-in-record-of-eib-address` | unknown | CICS | refuse |
| `UCI053` | `unspecified.cics.key-length-after-zero` | unknown | CICS | refuse |
| `UCI054` | `unspecified.cics.key-length-zero-with-equal` | undefined | CICS | refuse |
| `UCI056` | `unspecified.cics.browse-position-after-notfnd` | unknown | CICS | refuse |
| `UDI001` | `unspecified.directives.command-line-ebcdic` | unknown | MF | refuse |
| `UDI003` | `unspecified.directives.flag-lacks` | unknown | MF | refuse |
| `UDI004` | `unspecified.directives.noacu-after-acu` | unknown | MF | refuse |
| `UDI006` | `unspecified.directives.dbspace-mixed-ebcdic` | undefined | MF | refuse |
| `UDI007` | `unspecified.directives.dbcs-default-2x` | unknown | MF | refuse, unguaranteed |
| `UDI008` | `unspecified.directives.checkrefmod-failure-2x` | unknown | MF | refuse |
| `UDI009` | `unspecified.directives.numcheck-binary` | unknown | IBM | refuse |
| `UDI010` | `unspecified.directives.esqlversion-taken-back` | unknown | MF | refuse |
| `UDI011` | `unspecified.directives.concat-not-character` | unknown | MF | refuse |
| `UDI013` | `unspecified.directives.nosave-return-code` | unknown | MF | refuse |
| `UDI014` | `unspecified.directives.odoosvs` | unknown | MF | refuse |
| `UDI015` | `unspecified.directives.currency-sign-lower-case` | unknown | MF | refuse |
| `UDI016` | `unspecified.directives.comp-unpacked` | unknown | MF | refuse |
| `UDI017` | `unspecified.directives.fdclear-2` | unknown | MF | refuse |
| `UDI018` | `unspecified.directives.fdclear-3` | unknown | MF | refuse |
| `UDI019` | `unspecified.directives.rm-beep` | unknown | MF | refuse |
| `UDI020` | `unspecified.directives.cics-bll-cells` | unknown | MF | refuse |
| `UDI021` | `unspecified.directives.badsigns` | unknown | MF | refuse |
| `UDI022` | `unspecified.directives.call-adis-map-mcs` | unknown | MF | refuse |
| `UDI023` | `unspecified.directives.objlite` | unknown | MF | refuse |
| `UDI024` | `unspecified.directives.iso2000` | unknown | MF | refuse |
| `UDI025` | `unspecified.directives.oldstrsub` | unknown | MF | refuse |
| `UDI026` | `unspecified.directives.sysin` | unknown | MF | refuse |
| `UDI027` | `unspecified.directives.earlyrelease` | unknown | MF | refuse |
| `UDI028` | `unspecified.directives.rm-file-errors-plain` | unknown | MF | refuse |
| `UDI029` | `unspecified.directives.sorttype-syncsort` | unknown | MF | refuse |
| `UDI030` | `unspecified.directives.outdd` | unknown | MF | refuse, unguaranteed |
| `UDI031` | `unspecified.directives.oldcopy` | unknown | MF | refuse |
| `UDI032` | `unspecified.directives.cmpr2` | unknown | MF | refuse |
| `UDI033` | `unspecified.directives.de-edit` | unknown | MF | refuse |
| `UDI034` | `unspecified.directives.fastcall` | unknown | MF | refuse |
| `UDI035` | `unspecified.directives.initcall` | unknown | MF | refuse |
| `UDI036` | `unspecified.directives.initial-2` | undefined | MF | refuse |
| `UDI037` | `unspecified.directives.linkalias` | unknown | MF | refuse |
| `UDI038` | `unspecified.directives.litval-size-p64` | unknown | MF | refuse |
| `UDI039` | `unspecified.directives.oldreadinto` | unknown | MF | refuse |
| `UDI040` | `unspecified.directives.protect-linkage` | undefined | MF | refuse |
| `UDI059` | `unspecified.directives.cbl-process-mf` | unknown | MF | refuse |
| `UDI061` | `unspecified.directives.performtype-mvs` | unknown | MF | refuse |
| `UDI062` | `unspecified.directives.dbcs-without-level` | unknown | MF | refuse |
| `UDI063` | `unspecified.directives.ooctrl-minus-f` | unknown | MF | refuse |
| `UDI064` | `unspecified.directives.ooctrl-plus-g` | unknown | MF | refuse |
| `UDI065` | `unspecified.directives.dbspace-after-mixed` | unknown | MF | refuse |
| `UDI066` | `unspecified.directives.prexml-options` | unknown | MF | refuse |
| `UDI067` | `unspecified.directives.numproc` | unknown | MF | refuse |
| `UDI068` | `unspecified.directives.signfixup` | unknown | MF | refuse |
| `UDI069` | `unspecified.directives.basis-before-5` | unknown | MF | refuse, unguaranteed |
| `UDI070` | `unspecified.directives.mf-without-level` | unknown | MF | refuse, unguaranteed |
| `UDI071` | `unspecified.directives.initialize-pointers-level-14` | unknown | MF | refuse, unguaranteed |
| `UDI072` | `unspecified.directives.initialize-objects-up-to-level-11` | unknown | MF | refuse, unguaranteed |
| `UDI073` | `unspecified.directives.ssrange-2-before-3` | unknown | MF | refuse, unguaranteed |
| `UDI074` | `unspecified.directives.comp-6-3-before-2-2-update-2` | unknown | MF | refuse, unguaranteed |
| `UDI075` | `unspecified.directives.sticky-linkage-without-value` | unknown | MF | refuse |
| `UDI076` | `unspecified.directives.dispsign-compat-ascii-signs` | unknown | MF | refuse |
| `UDI077` | `unspecified.directives.dispsign-sep-trailing-separate` | unknown | MF | refuse |
| `UDI078` | `unspecified.directives.indd-end-of-file` | unknown | MF | refuse, unguaranteed |
| `UDI079` | `unspecified.directives.outdd-unended-line` | unknown | MF | refuse, unguaranteed |
| `UDI080` | `unspecified.directives.identifierlen-whole-program-name` | unknown | MF | refuse |
| `UDI081` | `unspecified.directives.acusync-boundary` | unknown | MF | refuse |
| `UDI082` | `unspecified.directives.current-date-long-year` | unknown | MF | refuse |
| `UDI083` | `unspecified.directives.binlit-numeric-size` | unknown | MF | refuse |
| `UDI084` | `unspecified.directives.native-ebcdic-place` | unknown | MF | refuse, unguaranteed |
| `UDL004` | `unspecified.dli.short-concatenated-key` | unknown | DLI | refuse |
| `UDL005` | `unspecified.dli.first-and-last-of-insert` | unknown | DLI | refuse |
| `UDT042` | `unspecified.data.parenthesized-nonnumeric-operand-mf` | undefined | MF | refuse, unguaranteed |
| `UDT043` | `unspecified.data.string-into-number-mf` | undefined | MF | refuse, unguaranteed |
| `UDT044` | `unspecified.data.operator-before-condition-name-gc` | unknown | GC | refuse, measured |
| `UDT045` | `unspecified.data.abbreviation-past-condition-name-gc` | unknown | GC | refuse, measured |
| `UDT046` | `unspecified.data.binary-bytes-fewer-than-picture-mf` | unknown | MF | refuse |
| `UDT047` | `unspecified.data.constant-offset-outside-linkage-mf` | unknown | MF | refuse |
| `UDT048` | `unspecified.data.constant-length-of-table-mf` | unknown | MF | refuse |
| `UDT049` | `unspecified.data.display-signed-comp-unpacked-mf` | unknown | MF | refuse |
| `UDT050` | `unspecified.data.sync-filler-in-group-rm` | unknown | RM | refuse |
| `UDT051` | `unspecified.data.sync-boundary-of-16-bytes-mf` | unknown | MF | refuse |
| `UDT052` | `unspecified.data.bit-table-occurrences-mf` | unknown | MF | refuse, unguaranteed |
| `UDT053` | `unspecified.data.sql-areas-comp5-procobol` | unknown | SQL | refuse, unguaranteed |
| `UDT054` | `unspecified.data.aligned-mf` | unknown | MF | refuse, unguaranteed |
| `UDT055` | `unspecified.data.bit-comparison-lengths-mf` | unknown | MF | refuse, unguaranteed |
| `UDT056` | `unspecified.data.bits-with-group-mf` | unknown | MF | refuse |
| `UDT057` | `unspecified.data.bits-by-type-mf` | unknown | MF | refuse |
| `UDT058` | `unspecified.data.private-same-name-mf` | unknown | MF | refuse, unguaranteed |
| `UDT059` | `unspecified.data.constant-logical-order-mf` | unknown | MF | refuse |
| `UDT060` | `unspecified.data.class-of-empty-group-mf` | unknown | MF | refuse |
| `UDT061` | `unspecified.data.set-zero-with-blanks-mf` | unknown | MF | refuse, unguaranteed |
| `UDT062` | `unspecified.data.control-literal-ebcdic-mf` | unknown | MF | refuse |
| `UDT064` | `unspecified.data.octal-literal-mf` | unknown | MF | refuse |
| `UDT065` | `unspecified.data.static-in-copies-mf` | unknown | MF | refuse, unguaranteed |
| `UDT066` | `unspecified.data.length-of-wide-currency-string-mf` | unknown | MF | refuse, unguaranteed |
| `UDT067` | `unspecified.data.wide-currency-sign-mf` | unknown | MF | refuse |
| `UDT068` | `unspecified.data.numeric-class-of-binary-mf` | unknown | MF | refuse, unguaranteed |
| `UDT070` | `unspecified.data.boolean-operand-lengths-mf` | unknown | MF | refuse, unguaranteed |
| `UDT071` | `unspecified.data.boolean-of-zero-mf` | unknown | MF | refuse, unguaranteed |
| `UDT072` | `unspecified.data.blank-when-zero-with-sign` | unknown | ISO | refuse |
| `UDT073` | `unspecified.data.address-of-constant-mf` | unknown | MF | refuse, unguaranteed |
| `UDT074` | `unspecified.data.redefines-past-linkage-record-mf` | unknown | MF | refuse, unguaranteed |
| `UDT075` | `unspecified.data.constant-of-group-type-mf` | unknown | MF | refuse, unguaranteed |
| `UDT076` | `unspecified.data.space-before-period-of-picture` | unknown | ISO, HI | refuse, unguaranteed |
| `UDT077` | `unspecified.data.constant-of-program-around-mf` | unknown | MF | refuse, unguaranteed |
| `UDT078` | `unspecified.data.display-comp-3-sign-mainframe-mf` | unknown | MF | refuse, unguaranteed |
| `UFI009` | `unspecified.files.rest-of-shorter-line` | unknown | MF | refuse, unguaranteed |
| `UFI015` | `unspecified.files.name-byte-separator-in-character` | unknown | MF | refuse |
| `UFI016` | `unspecified.files.assign-printer-letter-case` | unknown | MF | refuse, unguaranteed |
| `UFI017` | `unspecified.files.assign-printer-external-hyphen` | unknown | MF | refuse |
| `UFI018` | `unspecified.files.assign-printer-print-ext` | unknown | MF | refuse |
| `UFI019` | `unspecified.files.pipe-open-mode` | unknown | MF | refuse |
| `UFI020` | `unspecified.files.pipe-exit-status` | unknown | MF | refuse, unguaranteed |
| `UFI021` | `unspecified.files.two-way-pipe-end-marker` | unknown | MF | refuse, unguaranteed |
| `UFI022` | `unspecified.files.two-way-pipe-rewrite` | unknown | MF | refuse |
| `UFI023` | `unspecified.files.assign-printer-second` | unknown | MF | refuse, unguaranteed |
| `UFI024` | `unspecified.files.one-path-in-run-unit` | unknown | MF | refuse, unguaranteed |
| `UFI025` | `unspecified.files.output-with-sharing` | unknown | MF | refuse, unguaranteed |
| `UFI026` | `unspecified.files.assign-qualified-external` | unknown | MF | refuse |
| `UFI027` | `unspecified.files.assigned-word-only` | unknown | MF | refuse, unguaranteed |
| `UFI028` | `unspecified.files.sequential-change-of-deleted-record` | unknown | ISO | refuse, unguaranteed |
| `UFI029` | `unspecified.files.assign-console-with-name` | unknown | MF | refuse, unguaranteed |
| `UFI030` | `unspecified.files.sequential-change-of-deleted-record-gc` | unknown | GC | refuse, measured |
| `UFI032` | `unspecified.files.assigned-item-size` | unknown | MF | refuse, unguaranteed |
| `UFI033` | `unspecified.files.shared-without-lock-mode` | unknown | MF | refuse, unguaranteed |
| `UFI034` | `unspecified.files.ignore-lock-locks` | unknown | MF | refuse, unguaranteed |
| `UFI035` | `unspecified.files.lock-after-failed-operation` | unknown | MF | refuse, unguaranteed |
| `UFI036` | `unspecified.files.unlock-of-another-select` | unknown | MF | refuse, unguaranteed |
| `UFI037` | `unspecified.files.relative-key-of-locked-record` | unknown | MF | refuse, unguaranteed |
| `UFI038` | `unspecified.files.read-next-before-first-record` | unknown | MF | refuse, unguaranteed |
| `UFI039` | `unspecified.files.hostfd-file-not-open` | unknown | MF | refuse, unguaranteed |
| `UFI040` | `unspecified.files.hostfd-after-open` | unknown | MF | refuse, unguaranteed |
| `UFI041` | `unspecified.files.rest-of-area` | undefined | MF | refuse, unguaranteed |
| `UFI042` | `unspecified.files.line-sequential-advancing` | unknown | MF | refuse, unguaranteed |
| `UFI043` | `unspecified.files.sort-after-use` | unknown | MF | refuse, unguaranteed |
| `UFI044` | `unspecified.files.use-for-second-open` | unknown | MF | refuse, unguaranteed |
| `UFI045` | `unspecified.files.indexed-record-sizes` | unknown | MF | refuse, unguaranteed |
| `UFI046` | `unspecified.files.line-sequential-open-of-indexed` | unknown | MF | refuse, unguaranteed |
| `UFI047` | `unspecified.files.mf-indexed-file-gc` | unknown | GC | refuse |
| `UFI049` | `unspecified.files.sequential-open-of-mf-indexed-gc` | unknown | GC | refuse, measured |
| `UFI050` | `unspecified.files.idxformat-of-directive-and-handler` | unknown | MF | refuse, unguaranteed |
| `UFI051` | `unspecified.files.nokeycheck-and-handler` | unknown | MF | refuse, unguaranteed |
| `UFI052` | `unspecified.files.external-advancing-in-one-program` | unknown | MF | refuse, unguaranteed |
| `UFI053` | `unspecified.files.record-delimiter-organization` | unknown | MF | refuse, unguaranteed |
| `UFI054` | `unspecified.files.binary-sequential-with-advancing-directive` | unknown | MF | refuse, unguaranteed |
| `UFI055` | `unspecified.files.open-in-missing-folder` | unknown | MF | refuse, unguaranteed |
| `UFI056` | `unspecified.files.state-or-length` | unknown | ISO | refuse, unguaranteed |
| `UFI057` | `unspecified.files.sparse-key-value` | unknown | MF | refuse |
| `UFI058` | `unspecified.files.sparse-key-without-duplicates` | unknown | MF | refuse |
| `UFI060` | `unspecified.files.sort-stopped-at-its-end` | unknown | MF | refuse, unguaranteed |
| `UFI061` | `unspecified.files.status-without-rm-counterpart` | unknown | MF | refuse, unguaranteed |
| `UFI062` | `unspecified.files.line-sequential-with-interop-rm` | unknown | MF | refuse |
| `UFI064` | `unspecified.files.lock-and-another-select` | unknown | MF | refuse, unguaranteed |
| `UFI065` | `unspecified.files.start-size-out-of-range` | unknown | MF | refuse |
| `UFI066` | `unspecified.files.reversed-part-record` | unknown | MF | refuse |
| `UFI067` | `unspecified.files.rewrite-other-length` | unknown | MF | refuse, unguaranteed |
| `UFI069` | `unspecified.files.delete-file-open-elsewhere` | unknown | MF | refuse |
| `UMQ001` | `unspecified.mq.mqlong-byte-order` | unknown | MQ | refuse |
| `UNC019` | `unspecified.national.dbspace-later-set-level-88` | unknown | MF | refuse, unguaranteed |
| `UNC020` | `unspecified.national.length-of-dbcs-literal-mf` | unknown | MF | refuse, unguaranteed |
| `UOO001` | `unspecified.objects.sorted-before-resort` | undefined | MF | refuse |
| `UOO002` | `unspecified.objects.does-not-understand-parameters` | unknown | MF | refuse |
| `UOO003` | `unspecified.objects.does-not-understand-returning` | unknown | MF | refuse |
| `UOO004` | `unspecified.objects.method-twice-with-extensions` | unknown | MF | refuse |
| `UOO005` | `unspecified.objects.set-delegate-null` | unknown | MF | refuse |
| `UOO006` | `unspecified.objects.class-name-or-file-name` | unknown | MF | refuse |
| `UOO007` | `unspecified.objects.message-longer-than-30` | unknown | MF | refuse |
| `UOO008` | `unspecified.objects.get-parameter-beyond` | unknown | MF | refuse |
| `UOO009` | `unspecified.objects.entry-point-case` | unknown | MF | refuse |
| `UOO010` | `unspecified.objects.entry-callback-equal-callback` | unknown | MF | refuse |
| `UOO011` | `unspecified.objects.exception-handler-again` | unknown | MF | refuse |
| `UOO012` | `unspecified.objects.class-extension-procedure` | unknown | MF | refuse |
| `UOO026` | `unspecified.objects.array-element-not-stored` | unknown | MF | refuse |
| `UOO028` | `unspecified.objects.with-all-of-another-object` | unknown | MF | refuse |
| `UOO029` | `unspecified.objects.identity-of-intrinsic-data` | unknown | MF | refuse |
| `UOO030` | `unspecified.objects.association-key-moved` | unknown | MF | refuse |
| `UOO031` | `unspecified.objects.association-key-hash` | unknown | MF | refuse |
| `UOO033` | `unspecified.objects.with-do-of-values` | unknown | MF | refuse |
| `UOO036` | `unspecified.objects.undefined-contents` | undefined | MF | refuse |
| `UOO037` | `unspecified.objects.fold-not-ascii` | unknown | MF | refuse |
| `UOO038` | `unspecified.objects.internal-filename-quote` | unknown | MF | refuse |
| `UOO039` | `unspecified.objects.as-comp5-not-digits` | unknown | MF | refuse |
| `UOO040` | `unspecified.objects.spies` | unknown | MF | refuse |
| `UOO041` | `unspecified.objects.signal-handlers` | unknown | MF | refuse |
| `UOO042` | `unspecified.objects.disconnect-signal` | unknown | MF | refuse |
| `UOO043` | `unspecified.objects.signal-dependency-list` | unknown | MF | refuse |
| `UOO044` | `unspecified.objects.duplicates-not-ok` | unknown | MF | refuse |
| `UOO045` | `unspecified.objects.copy-contents` | unknown | MF | refuse |
| `UOO046` | `unspecified.objects.trace-level` | unknown | MF | refuse |
| `UOO047` | `unspecified.objects.order-of-classes` | unknown | MF | refuse |
| `UOO048` | `unspecified.objects.file-name-object` | unknown | MF | refuse |
| `UOO049` | `unspecified.objects.number-of-objects` | unknown | MF | refuse |
| `UOO050` | `unspecified.objects.handle-from-file-name` | unknown | MF | refuse |
| `UOO051` | `unspecified.objects.indexed-instance` | unknown | MF | refuse |
| `UOO052` | `unspecified.objects.what-didnt-i-understand` | undefined | MF | refuse |
| `UOO053` | `unspecified.objects.becomes-null` | unknown | MF | refuse |
| `UOO054` | `unspecified.objects.becomes-class` | unknown | MF | refuse |
| `UOO055` | `unspecified.objects.becomes-delegate` | unknown | MF | refuse |
| `UOO056` | `unspecified.objects.becomes-dependents` | unknown | MF | refuse |
| `UOO057` | `unspecified.objects.becomes-exception-handler` | unknown | MF | refuse |
| `UOO058` | `unspecified.objects.becomes-while-executing` | unknown | MF | refuse |
| `UOO059` | `unspecified.objects.nil-storing-objects` | unknown | MF | refuse |
| `UOO060` | `unspecified.objects.nil-base-methods` | unknown | MF | refuse |
| `UOO064` | `unspecified.objects.hash-beyond-nine-digits` | unknown | MF | refuse |
| `UOO065` | `unspecified.objects.byte-array-description` | unknown | MF | refuse |
| `UOO066` | `unspecified.objects.as-hex-not-hex` | unknown | MF | refuse |
| `UOO067` | `unspecified.objects.compatible-strings` | unknown | MF | refuse |
| `UOO068` | `unspecified.objects.position-from-0-or-1` | unknown | MF | refuse |
| `UOO069` | `unspecified.objects.value-with-size-beyond` | unknown | MF | refuse |
| `UOO070` | `unspecified.objects.at-into-larger` | unknown | MF | refuse |
| `UOO071` | `unspecified.objects.index-of-from` | unknown | MF | refuse |
| `UOO072` | `unspecified.objects.copy-from-to-range` | unknown | MF | refuse |
| `UOO073` | `unspecified.objects.filename-trailing-spaces` | unknown | MF | refuse |
| `UOO075` | `unspecified.objects.equal-other-class` | unknown | MF | refuse |
| `UOO077` | `unspecified.objects.association-template` | unknown | MF | refuse |
| `UOO078` | `unspecified.objects.system-dictionary-empty-key` | undefined | MF | refuse |
| `UOO079` | `unspecified.objects.symbol-trailing-space` | unknown | MF | refuse |
| `UOO080` | `unspecified.objects.bag-remove-missing` | unknown | MF | refuse |
| `UOO083` | `unspecified.objects.intrinsic-of-another-class` | unknown | MF | refuse |
| `UOO084` | `unspecified.objects.range-out-of-bounds` | unknown | MF | refuse |
| `UOO086` | `unspecified.objects.index-out-of-bounds` | unknown | MF | refuse |
| `UOO087` | `unspecified.objects.not-a-sequence` | unknown | MF | refuse |
| `UOO088` | `unspecified.objects.empty-sub-collection` | unknown | MF | refuse |
| `UOO093` | `unspecified.objects.overlapping-occurrences` | unknown | MF | refuse |
| `UOO099` | `unspecified.objects.compatible-template` | unknown | MF | refuse |
| `UOO101` | `unspecified.objects.empty-collection` | unknown | MF | refuse |
| `UOO105` | `unspecified.objects.grow-to-returning` | unknown | MF | refuse |
| `UOO108` | `unspecified.objects.growth` | unknown | MF | refuse |
| `UOO110` | `unspecified.objects.sorted-replace-all` | unknown | MF | refuse |
| `UOO114` | `unspecified.objects.minus-comparison` | unknown | MF | refuse |
| `UOO115` | `unspecified.objects.new-class-size` | unknown | MF | refuse |
| `UOO116` | `unspecified.objects.association-object-part` | unknown | MF | refuse |
| `UOO118` | `unspecified.objects.invoke-as-size` | unknown | MF | refuse |
| `UOO120` | `unspecified.objects.get-address` | unknown | MF | refuse |
| `UOO124` | `unspecified.objects.filename-wildcards` | unknown | MF | refuse |
| `UOO125` | `unspecified.objects.filename-unknown-file` | unknown | MF | refuse |
| `UOO126` | `unspecified.objects.filename-part` | unknown | MF | refuse |
| `UOO127` | `unspecified.objects.size-of-file` | unknown | MF | refuse |
| `UOO128` | `unspecified.objects.filename-class` | unknown | MF | refuse |
| `UOO129` | `unspecified.objects.filename-attributes` | unknown | MF | refuse |
| `UOO130` | `unspecified.objects.error-message-user` | unknown | MF | refuse |
| `UOO131` | `unspecified.objects.class-name-of-class-object` | unknown | MF | refuse |
| `UOO132` | `unspecified.objects.deep-copy-of-cobol-object` | unknown | MF | refuse |
| `UOO133` | `unspecified.objects.what-didnt-i-understand-case` | unknown | MF | refuse |
| `UOO134` | `unspecified.objects.copy-with-open-file` | unknown | MF | refuse, unguaranteed |
| `UPL001` | `unspecified.plsql.out-char-length` | unknown | ORACLE | refuse, measured |
| `UPL002` | `unspecified.plsql.into-after-exception` | undefined | ORACLE | refuse, measured |
| `UPL003` | `unspecified.plsql.call-not-found` | unknown | ORACLE | refuse, measured |
| `UPL004` | `unspecified.plsql.territory-formats` | unknown | ORACLE | refuse, measured |
| `UPL005` | `unspecified.plsql.using-in-out-host-variable` | unknown | ORACLE | refuse, measured, unguaranteed |
| `URR020` | `unspecified.run.sort-return-mf` | unknown | MF | refuse, unguaranteed |
| `URR035` | `unspecified.run.byte-order-mf` | unknown | MF | refuse, unguaranteed |
| `URR040` | `unspecified.run.accept-gc` | unknown | GC | refuse, unguaranteed |
| `URR041` | `unspecified.run.arithmetic-rm` | unknown | RM | refuse |
| `URR042` | `unspecified.run.program-names-rm` | unknown | RM | refuse |
| `URR043` | `unspecified.run.cobconfig-line-mf32` | unknown | MF | refuse |
| `URR044` | `unspecified.run.cobconfig-value-mf32` | unknown | MF | refuse |
| `URR045` | `unspecified.run.cobconfig-command-line-linkage-mf` | unknown | MF | refuse |
| `URR046` | `unspecified.run.cobconfig-entry-point-mapper-mf` | unknown | MF | refuse |
| `URR047` | `unspecified.run.cobconfig-duplicate-entry-point-mf` | unknown | MF | refuse |
| `URR048` | `unspecified.run.cobconfig-intra-process-locking-mf` | unknown | MF | refuse |
| `URR049` | `unspecified.run.cobconfig-strict-file-locking-mf` | unknown | MF | refuse |
| `URR050` | `unspecified.run.cobconfig-nul-quote-mf` | unknown | MF | refuse |
| `URR051` | `unspecified.run.cobconfig-arguments-are-initial-mf` | unknown | MF | refuse |
| `URR052` | `unspecified.run.cobconfig-screen-cols-mf` | unknown | MF | refuse |
| `URR053` | `unspecified.run.cobconfig-screen-lines-mf` | unknown | MF | refuse |
| `URR054` | `unspecified.run.isam-open-key-check-false-mf` | unknown | MF | refuse |
| `URR055` | `unspecified.run.nokeycheck-open-mf` | unknown | MF | refuse |
| `URR059` | `unspecified.run.initialize-depending-odoslide-mf` | unknown | MF | refuse, unguaranteed |
| `URR060` | `unspecified.run.occurs-count-below-first` | undefined | ISO | refuse, unguaranteed |
| `URR061` | `unspecified.run.overlapping-operands` | undefined | MF, IBM | refuse, unguaranteed |
| `URR065` | `unspecified.run.exhibit-unqualified-name-mf` | unknown | MF | refuse, unguaranteed |
| `URR066` | `unspecified.run.exhibit-subscripted-name-mf` | unknown | MF | refuse |
| `URR067` | `unspecified.run.exhibit-changed-after-cancel-mf` | unknown | MF | refuse, unguaranteed |
| `URR068` | `unspecified.run.string-delimiter-in-itself` | unknown | MF | refuse, unguaranteed |
| `URR069` | `unspecified.run.unbounded-receiver-mf` | unknown | MF | refuse, unguaranteed |
| `URR070` | `unspecified.run.display-numbers-hi` | unknown | HI | refuse, unguaranteed |
| `URR071` | `unspecified.run.sign-of-zero-hi` | unknown | HI | refuse, unguaranteed |
| `USC003` | `unspecified.screens.cursor-in-window` | unknown | MF | refuse |
| `USC004` | `unspecified.screens.before-time-other-key` | unknown | MF | refuse |
| `USC005` | `unspecified.screens.below-window` | unknown | MF | refuse |
| `USC015` | `unspecified.screens.space-with-size` | unknown | MF | refuse |
| `USC016` | `unspecified.screens.position-without-line` | unknown | MF | refuse |
| `USC017` | `unspecified.screens.position-without-column` | unknown | MF | refuse |
| `USC018` | `unspecified.screens.display-at-one-colour` | unknown | MF | refuse |
| `USC019` | `unspecified.screens.before-time-exception` | unknown | MF | refuse |
| `USC020` | `unspecified.screens.before-time-status` | unknown | MF | refuse |
| `USC021` | `unspecified.screens.ms-number-without-update` | unknown | MF | refuse |
| `USC022` | `unspecified.screens.nchar-conversion` | unknown | MF | refuse |
| `USC023` | `unspecified.screens.display-line-box` | unknown | MF | refuse |
| `USC024` | `unspecified.screens.boxed-shadow` | unknown | MF | refuse |
| `USC030` | `unspecified.screens.window-colour-reverse` | unknown | MF | refuse |
| `USC031` | `unspecified.screens.adis-buffer-other-field` | unknown | MF | refuse |
| `USC032` | `unspecified.screens.adis-buffer-earlier-accept` | unknown | MF | refuse |
| `USC033` | `unspecified.screens.adis-cleared-number` | unknown | MF | refuse |
| `USC034` | `unspecified.screens.adis-lengthened-number` | unknown | MF | refuse |
| `USC035` | `unspecified.screens.adis-left-of-point` | unknown | MF | refuse |
| `USC036` | `unspecified.screens.window-colour-underline-blink` | unknown | MF | refuse |
| `USC037` | `unspecified.screens.window-colour-white-background` | unknown | MF | refuse |
| `USC038` | `unspecified.screens.clear-after-window` | unknown | MF | refuse |
| `USC039` | `unspecified.screens.control-character` | unknown | MF | refuse |
| `USC040` | `unspecified.screens.cursor-in-no-field` | unknown | MF | refuse |
| `USC041` | `unspecified.screens.status-after-last-field` | unknown | MF | refuse |
| `USC042` | `unspecified.screens.window-without-position` | unknown | MF | refuse |
| `USC043` | `unspecified.screens.reversed-intensity` | unknown | MF | refuse |
| `USC044` | `unspecified.screens.window-past-edge` | unknown | MF | refuse |
| `USC045` | `unspecified.screens.close-earlier-window` | unknown | MF | refuse |
| `USC046` | `unspecified.screens.reversed-reverse-video` | unknown | MF | refuse |
| `USC047` | `unspecified.screens.accept-escape-sequences` | unknown | MF | refuse |
| `USC048` | `unspecified.screens.two-times` | unknown | MF | refuse |
| `USC049` | `unspecified.screens.time-out-status` | unknown | MF | refuse |
| `USC050` | `unspecified.screens.time-out-other-key` | unknown | MF | refuse |
| `USC051` | `unspecified.screens.group-bell-erase-blank-line` | unknown | MF | refuse, unguaranteed |
| `USC052` | `unspecified.screens.group-sign` | unknown | MF | refuse, unguaranteed |
| `USC053` | `unspecified.screens.end-with-prompt` | unknown | MF | refuse, unguaranteed (default) |
| `USC054` | `unspecified.screens.cursor-after-undo` | unknown | MF | refuse, unguaranteed (default) |
| `USQ001` | `unspecified.sql.lob-write-polling-not-ended` | unknown | SQL | refuse |
| `USQ002` | `unspecified.sql.lob-write-next-without-first` | unknown | SQL | refuse |
| `USQ003` | `unspecified.sql.lob-write-next-with-offset` | unknown | SQL | refuse |
| `USQ004` | `unspecified.sql.lob-allocated-changed` | unknown | SQL | refuse |
| `USQ005` | `unspecified.sql.lob-disable-buffering-unflushed` | unknown | SQL | refuse |
| `USQ006` | `unspecified.sql.bfile-opened-twice` | unknown | ORACLE | refuse, measured |
| `USQ007` | `unspecified.sql.lob-opened-twice` | unknown | ORACLE | refuse, measured |
| `USQ008` | `unspecified.sql.bfile-not-opened` | unknown | ORACLE | refuse, measured |
| `USQ017` | `unspecified.sql.ora-01405-text` | unknown | SQL | refuse |
| `USQ028` | `unspecified.sql.oraca-text-not-parsed` | unknown | SQL | refuse |
| `USQ029` | `unspecified.sql.db2-cursor-rows` | unknown | IBM | refuse |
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
| `USQ051` | `unspecified.sql.block-charf-longer` | unknown | ORACLE | refuse, measured |
| `USQ052` | `unspecified.sql.tab-in-sql-line` | unknown | SQL | refuse, unguaranteed |
| `USQ053` | `unspecified.sql.var-length-field-big-endian` | unknown | SQL | refuse |
| `USQ054` | `unspecified.sql.var-varying-group-shape` | unknown | SQL | refuse, unguaranteed |
| `USQ055` | `unspecified.sql.openesql-run-ends-in-transaction` | unknown | MF | refuse, unguaranteed |
| `USQ056` | `unspecified.sql.block-text-bind-cut` | unknown | ORACLE | refuse, measured |
| `USQ057` | `unspecified.sql.sqlerrd-reserved` | unknown | SQL | refuse, unguaranteed |
| `USQ058` | `unspecified.sql.openesql-connect-reset-in-transaction` | unknown | MF | refuse, unguaranteed |
| `USQ059` | `unspecified.sql.openesql-connection-error-text` | unknown | MF | refuse, unguaranteed |
| `USQ060` | `unspecified.sql.lob-read-only-written` | unknown | ORACLE | refuse, measured |
| `USQ061` | `unspecified.sql.lob-row-not-locked` | unknown | ORACLE | refuse, measured |
| `USQ062` | `unspecified.sql.lob-temporary-read-only-written` | unknown | ORACLE | refuse, measured |
| `USQ063` | `unspecified.sql.openesql-execute-of-a-query` | unknown | MF | refuse, unguaranteed |
| `USQ064` | `unspecified.sql.openesql-dynamic-text-not-allowed` | unknown | MF | refuse, unguaranteed |
| `USQ065` | `unspecified.sql.openesql-prepared-at-another-connection` | unknown | MF | refuse |
| `USQ067` | `unspecified.sql.statement-after-release` | unknown | SQL | refuse, unguaranteed |
| `USQ068` | `unspecified.sql.block-national-bind-cut` | unknown | ORACLE | refuse, measured |
| `USQ070` | `unspecified.sql.raw-shorter-than-fixed-raw` | unknown | SQL | refuse |
| `USQ071` | `unspecified.sql.ansi-get-raw-type-differs` | unknown | SQL | refuse |
| `USQ072` | `unspecified.sql.openesql-set-connection-unknown` | unknown | MF | refuse, unguaranteed |
| `USQ074` | `unspecified.sql.openesql-describe-type-open` | unknown | MF | refuse, unguaranteed |
| `USQ075` | `unspecified.sql.openesql-describe-datetime-default` | unknown | MF | refuse, unguaranteed |
| `USQ076` | `unspecified.sql.parse-error-offset` | unknown | SQL | refuse, unguaranteed |
| `USQ077` | `unspecified.sql.closed-cursor-statement` | unknown | SQL | refuse, unguaranteed |
| `USQ078` | `unspecified.sql.varraw-rest` | unknown | SQL | refuse |
| `USQ079` | `unspecified.sql.openesql-driver-option-choice` | unknown | MF | refuse, unguaranteed |
| `USQ080` | `unspecified.sql.ansi14-close-on-commit` | unknown | SQL | refuse, unguaranteed |
| `USQ081` | `unspecified.sql.openesql-cut-indicator` | unknown | MF | refuse |
| `USQ082` | `unspecified.sql.openesql-cut-characters` | unknown | MF | refuse |
| `USQ083` | `unspecified.sql.openesql-cut-message` | unknown | MF | refuse |
| `USQ084` | `unspecified.sql.openesql-cut-and-other-warning` | unknown | MF | refuse |
| `USQ086` | `unspecified.sql.openesql-select-into-tables-fewer-rows` | unknown | MF | refuse, unguaranteed |
| `USQ087` | `unspecified.sql.openesql-host-table-set-error` | unknown | MF | refuse |
| `USQ088` | `unspecified.sql.openesql-comp-1-out-of-range` | unknown | MF | refuse |
| `USQ089` | `unspecified.sql.openesql-fetch-tables-fewer-rows` | unknown | MF | refuse |
| `USQ090` | `unspecified.sql.openesql-open-host-tables` | unknown | MF | refuse |
| `USQ091` | `unspecified.sql.openesql-set-host-option` | unknown | MF | refuse |
| `USQ092` | `unspecified.sql.openesql-get-diagnostics` | unknown | MF | refuse |
| `USQ093` | `unspecified.sql.ansi-returned-octet-length-national` | unknown | SQL | refuse |
| `USQ094` | `unspecified.sql.openesql-diagnostics-message` | unknown | MF | refuse, unguaranteed |
| `USQ095` | `unspecified.sql.method4-indicator-not-2-bytes` | unknown | SQL | refuse, unguaranteed |
| `USQ096` | `unspecified.sql.block-varchar-short-length` | unknown | SQL | refuse, unguaranteed |
| `USQ097` | `unspecified.sql.integer-beyond-picture` | unknown | SQL | refuse, unguaranteed |
| `USQ098` | `unspecified.sql.openesql-set-option-scope` | unknown | MF | refuse, unguaranteed |
| `USQ099` | `unspecified.sql.openesql-set-option-default` | unknown | MF | refuse, unguaranteed |
| `USQ100` | `unspecified.sql.openesql-set-option-time-external` | unknown | MF | refuse |
| `USQ101` | `unspecified.sql.openesql-diagnostics-no-row` | unknown | MF | refuse, unguaranteed |
| `USQ102` | `unspecified.sql.openesql-client-given-twice` | unknown | MF | refuse |
| `USQ103` | `unspecified.sql.openesql-for-none` | unknown | MF | refuse, unguaranteed |
| `USQ110` | `unspecified.sql.openesql-level-49-bytes` | unknown | MF | refuse |
| `USQ111` | `unspecified.sql.openesql-init-later-start` | unknown | MF | refuse |
| `USQ112` | `unspecified.sql.openesql-call-result-set-without-cursor` | unknown | MF | refuse |
| `USQ113` | `unspecified.sql.openesql-level-49-unknown-parameter` | unknown | MF | refuse, unguaranteed |
| `USQ114` | `unspecified.sql.openesql-close-of-call-not-one-row` | unknown | MF | refuse |
| `USQ115` | `unspecified.sql.sqlwarn-in-doubt` | unknown | SQL | refuse, unguaranteed |
| `USQ116` | `unspecified.sql.fewer-columns-than-host-variables` | unknown | SQL | refuse |
| `USQ117` | `unspecified.sql.fetch-after-number-too-large` | unknown | SQL | refuse |
| `USQ118` | `unspecified.sql.sqlerrd3-after-failure` | undefined | SQL | refuse, unguaranteed |
| `USQ119` | `unspecified.sql.sqlerrd3-rows-not-told` | unknown | SQL | refuse, unguaranteed |
| `USQ120` | `unspecified.sql.compile-warning-of-other-statement` | unknown | ORACLE | refuse, measured |
| `USQ121` | `unspecified.sql.row-error-of-rows-fetched-ahead` | unknown | SQL | refuse, unguaranteed |
| `USQ122` | `unspecified.sql.data-definition-executed-again` | unknown | ORACLE | refuse, measured |
| `USQ123` | `unspecified.sql.using-of-another-number` | unknown | SQL | refuse |
| `USQ124` | `unspecified.sql.get-descriptor-above-max` | unknown | SQL | refuse, unguaranteed |
| `USQ125` | `unspecified.sql.host-variable-for-two-place-holders` | unknown | SQL | refuse, unguaranteed |
| `USQ126` | `unspecified.sql.prepared-at-another-connection` | unknown | ORACLE | refuse, unguaranteed |
| `USQ127` | `unspecified.sql.prepared-before-commit-mode-ansi` | unknown | ORACLE | refuse, unguaranteed |
| `USQ128` | `unspecified.sql.decimal-of-sqlda-with-more-decimals` | unknown | SQL | refuse, unguaranteed |
| `USQ129` | `unspecified.sql.prepared-executed-release-cursor` | unknown | ORACLE | refuse, unguaranteed |
| `USQ130` | `unspecified.sql.openesql-no-current-connection` | unknown | MF | refuse |
| `USQ131` | `unspecified.sql.openesql-prepared-before-disconnect` | unknown | MF | refuse |
| `USQ133` | `unspecified.sql.execute-of-a-query` | unknown | ORACLE | refuse, unguaranteed |
| `USQ134` | `unspecified.sql.execute-using-tables-and-items` | unknown | ORACLE | refuse, unguaranteed |
| `USQ135` | `unspecified.sql.openesql-record-fraction` | unknown | MF | refuse, unguaranteed |
| `USQ136` | `unspecified.sql.openesql-record-offset-minutes` | unknown | MF | refuse, unguaranteed |
| `USQ137` | `unspecified.sql.group-outside-select-and-insert` | unknown | ORACLE | refuse, unguaranteed |
| `USQ138` | `unspecified.sql.for-of-zero` | unknown | ORACLE | refuse, unguaranteed |
| `USQ139` | `unspecified.sql.one-indicator-table-for-a-table-of-groups` | unknown | ORACLE | refuse, unguaranteed |
| `USQ140` | `unspecified.sql.host-variable-goes-on-in-copy` | unknown | ORACLE | refuse, unguaranteed |
| `USQ141` | `unspecified.sql.comp5-of-entry-partly-in-copy` | unknown | ORACLE | refuse, unguaranteed |
| `USQ142` | `unspecified.sql.sqlda-order-of-bytes` | unknown | SQL | refuse, unguaranteed |
| `USQ143` | `unspecified.sql.openesql-sqlda-length` | unknown | MF | refuse, unguaranteed |
| `USQ144` | `unspecified.sql.cobsql-item-with-number-of-bytes` | unknown | SQL | refuse, unguaranteed |
| `USQ145` | `unspecified.sql.sqladr-length-with-number-of-bytes` | unknown | SQL | refuse, unguaranteed |
| `USQ160` | `unspecified.sql.describe-cut-name-length` | unknown | SQL | refuse, unguaranteed |
| `USQ161` | `unspecified.sql.describe-above-max-count` | unknown | SQL | refuse, unguaranteed |
| `USR001` | `unspecified.source.mixed-line-endings` | unknown | SOURCE | refuse, unguaranteed |
| `USR002` | `unspecified.source.mixed-line-endings-other` | unknown | SOURCE | refuse, unguaranteed |
| `USR003` | `unspecified.source.basis-relative-literal` | unknown | MF | refuse, unguaranteed |
| `USR004` | `unspecified.source.basis-text-name` | unknown | MF | refuse, unguaranteed |
| `USR005` | `unspecified.source.basis-number-not-in-subject` | unknown | MF | refuse, unguaranteed |
| `USR006` | `unspecified.source.basis-subject-out-of-order` | undefined | MF | refuse |
| `USR007` | `unspecified.source.basis-lines-before-edit` | unknown | MF | refuse, unguaranteed |
| `USR008` | `unspecified.source.basis-with-other-preprocessor` | unknown | MF | refuse, unguaranteed |
| `USR009` | `unspecified.source.basis-sequence-error` | unknown | MF | refuse |
| `USR010` | `unspecified.source.basis-without-statement` | unknown | MF | refuse, unguaranteed |
| `USR011` | `unspecified.source.second-else-of-if` | unknown | MF | refuse |
| `USR013` | `unspecified.source.replace-in-exec-sql` | unknown | SQL | refuse, unguaranteed |
| `USR014` | `unspecified.source.quotient-of-directive` | unknown | MF | refuse |
| `UTP001` | `unspecified.opentp1.call-before-open` | undefined | OPENTP1 | refuse |
| `UTP002` | `unspecified.opentp1.call-after-close` | undefined | OPENTP1 | refuse |
| `UTP003` | `unspecified.opentp1.transaction-without-attribute` | undefined | OPENTP1 | refuse |
| `UTP004` | `unspecified.opentp1.parameter-count` | unknown | OPENTP1 | refuse |
| `UTP005` | `unspecified.opentp1.parameter-too-short` | undefined | OPENTP1 | refuse |
| `UTP006` | `unspecified.opentp1.service-ends-run-unit` | undefined | OPENTP1 | refuse |
| `UTP007` | `unspecified.opentp1.service-calls-for-main-program` | undefined | OPENTP1 | refuse |
| `UTP008` | `unspecified.opentp1.service-program-form` | unknown | OPENTP1 | refuse |
| `UTP009` | `unspecified.opentp1.service-beyond-data-area` | undefined | OPENTP1 | refuse |
| `UTP010` | `unspecified.opentp1.service-answer-not-set` | unknown | OPENTP1 | refuse |
| `UTP011` | `unspecified.opentp1.transaction-left-open` | unknown | OPENTP1 | refuse |
| `UTP012` | `unspecified.opentp1.file-name-and-descriptor` | unknown | OPENTP1 | refuse |
| `UTP013` | `unspecified.opentp1.file-item-value` | unknown | OPENTP1 | refuse |
| `UTP015` | `unspecified.opentp1.dam-update-block-count` | unknown | OPENTP1 | refuse |
| `UTP017` | `unspecified.opentp1.read-of-uncommitted` | undefined | OPENTP1 | refuse |
| `UTP018` | `unspecified.opentp1.tam-hash-order` | unknown | OPENTP1 | refuse, unguaranteed |
| `UTP019` | `unspecified.opentp1.tam-request-code-for-table` | unknown | OPENTP1 | refuse |
| `UTP020` | `unspecified.opentp1.tam-full-after-delete` | unknown | OPENTP1 | refuse |
| `UTP021` | `unspecified.opentp1.tam-rpc-not-synchronous` | undefined | OPENTP1 | refuse |
| `UTP022` | `unspecified.opentp1.files-after-branch-rollback` | unknown | OPENTP1 | refuse |
| `UTP023` | `unspecified.opentp1.tam-tree-key-order` | unknown | OPENTP1 | refuse |
| `UTP024` | `unspecified.opentp1.tx-with-cbldctrn` | undefined | OPENTP1 | refuse |
| `UTP025` | `unspecified.opentp1.txopen-in-transaction` | unknown | OPENTP1 | refuse |
| `UTP026` | `unspecified.opentp1.octet-without-length` | undefined | OPENTP1 | refuse |
| `UTP027` | `unspecified.opentp1.xatmi-service-call-in-rpc-service` | unknown | OPENTP1 | refuse |
| `UTP028` | `unspecified.opentp1.tpreturn-not-last` | undefined | OPENTP1 | refuse |
| `UTP029` | `unspecified.opentp1.tpnochange-other-reply` | unknown | OPENTP1 | refuse |
| `UTP030` | `unspecified.opentp1.mcf-order` | unknown | OPENTP1 | refuse |
| `UTP031` | `unspecified.opentp1.mcf-item-value` | unknown | OPENTP1 | refuse |
| `UTP032` | `unspecified.opentp1.txbegin-in-mhp` | unknown | OPENTP1 | refuse, unguaranteed |
| `UTP033` | `unspecified.opentp1.txinform-other-branch-rolls-back` | unknown | OPENTP1 | refuse |
| `UTP034` | `unspecified.opentp1.transaction-control-below-mhp` | unknown | OPENTP1 | refuse, unguaranteed |
| `UXJ001` | `unspecified.markup.xml-references-mf` | unknown | MF | refuse |
| `UXJ002` | `unspecified.markup.table-without-occurrences-mf` | unknown | MF | refuse |
| `UXJ003` | `unspecified.markup.xml-illegal-characters-mf` | unknown | MF | refuse |
| `UXJ004` | `unspecified.markup.xml-empty-element-mf` | unknown | MF | refuse |
| `UXJ005` | `unspecified.markup.xml-not-well-formed-ibm` | unknown | IBM | refuse |
| `UXJ006` | `unspecified.markup.json-parse-ibm` | unknown | IBM | refuse |
| `UXJ008` | `unspecified.markup.xml-declaration-mf` | unknown | MF | refuse |
| `UXJ009` | `unspecified.markup.namespace-and-attributes-ibm` | unknown | IBM | refuse |
| `UXJ010` | `unspecified.markup.xml-decimal-comma-ibm` | unknown | IBM | refuse |
| `UXJ011` | `unspecified.markup.suppress-and-json-status-ibm` | unknown | IBM | refuse |
| `UXJ012` | `unspecified.markup.group-without-name-ibm` | unknown | IBM | refuse |
| `UXJ013` | `unspecified.markup.names-starting-with-xml-mf` | unknown | MF | refuse |
| `UXJ014` | `unspecified.markup.suppress-numeric-index-ibm` | unknown | IBM | refuse |
| `UXJ015` | `unspecified.markup.json-suppress-twice-ibm` | unknown | IBM | refuse |
| `UXJ016` | `unspecified.markup.floating-point-mf` | unknown | MF | refuse |
| `UXJ017` | `unspecified.markup.namespace-and-attributes-mf` | unknown | MF | refuse |
| `UXJ018` | `unspecified.markup.group-without-name-mf` | unknown | MF | refuse |
| `UXJ019` | `unspecified.markup.suppress-numeric-index-mf` | unknown | MF | refuse |
| `UXJ020` | `unspecified.markup.json-suppress-twice-mf` | unknown | MF | refuse |
| `UXJ021` | `unspecified.markup.json-nopreservecase-mf` | unknown | MF | refuse |
| `UXJ022` | `unspecified.markup.names-other-than-ascii-mf` | unknown | MF | refuse |
| `UXJ023` | `unspecified.markup.xml-not-well-formed-mf` | unknown | MF | refuse |
| `UXJ024` | `unspecified.markup.json-parse-mf` | unknown | MF | refuse |
| `UXJ025` | `unspecified.markup.characters-other-than-ascii-mf` | unknown | MF | refuse |
| `UXJ027` | `unspecified.markup.json-text-after-value-mf` | unknown | MF | refuse |
| `UXJ028` | `unspecified.markup.xml-undeclared-prefix-mf` | unknown | MF | refuse |
| `UXJ029` | `unspecified.markup.json-parse-characters-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ030` | `unspecified.markup.json-parse-detail-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ032` | `unspecified.markup.json-status-after-null-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ033` | `unspecified.markup.json-status-after-null-ibm` | unknown | IBM | refuse, unguaranteed |
| `UXJ034` | `unspecified.markup.json-short-array-and-indicating-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ035` | `unspecified.markup.json-short-array-and-indicating-ibm` | unknown | IBM | refuse, unguaranteed |
| `UXJ036` | `unspecified.markup.json-parse-null-phrases-against-each-other-mf` | unknown | MF | refuse |
| `UXJ037` | `unspecified.markup.json-parse-null-phrases-against-each-other-ibm` | unknown | IBM | refuse |
| `UXJ038` | `unspecified.markup.subscript-all-with-name-mf` | unknown | MF | refuse |
| `UXJ039` | `unspecified.markup.json-name-of-indicator-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ040` | `unspecified.markup.json-name-of-indicator-ibm` | unknown | IBM | refuse, unguaranteed |
| `UXJ041` | `unspecified.markup.json-indicator-in-text-mf` | unknown | MF | refuse, unguaranteed |
| `UXJ042` | `unspecified.markup.json-indicator-in-text-ibm` | unknown | IBM | refuse, unguaranteed |

- `UCA001`、`UCA002`（GC）：OpenCOBOL 1.1 Programmers Guide（6.1.4.2.2、注 6、p. 6-6）が挙げていない形で記憶域を受け取らなかった仮引数の省略引数条件（`IS OMITTED`）。GnuCOBOL Manual 3.2 にはこの条件がありません。
  - `UCA001`：それ自身が省略された仮引数を `CALL` で全体として `BY REFERENCE` で渡すこと。既定ではそれを渡す `CALL` で拒否します。`measured` は cobc 3.2 と同じく省略として渡し、警告を出します。Micro Focus はマニュアルのページに従い省略として渡します（HRLHLHPDF60L、一般規則 1c）。
  - `UCA002`：引数としての空アドレス：`NULL`、またはアドレスのない `BASED` 項目や `LINKAGE` 項目、および `SET ADDRESS` でアドレスが変わったパラメータ。既定では `IS OMITTED` を評価する箇所で拒否します。`measured` は cobc 3.2 と同じく条件をパラメータの今のアドレスに従わせ、警告を出します。
  - `unguaranteed` はどちらも拒否します。記録された選択がないためです。実測は [evidence](evidence/README.md#omitted-and-instance-of-t0426) にあります。
- `UCA017`（MF）：呼び出しプロトタイプ（`PROGRAM-ID. ... IS EXTERNAL`）の `PROCEDURE DIVISION` 見出しにある `INVOKED`。Dialog System の登録集 `DSLANG.CPY`（1994 年）が語彙をこれで定義しています。定義しているページはありません：`INVOKED` は外部クラスに入れ子にしたメソッド インターフェイス定義にだけあり（HRLHLHOOXT08）、呼び出しプロトタイプの見出しにはありません（HRLHLHDPF602、HRLHLHPDF604IMG）。検索の記録は[証拠](../evidence/README.md#micro-focus-invoked-as-in-a-call-prototype-t0450-2026-12-25)にあります。
  - プログラムを解析するところで判定するので、`check` は種類 `unspecified` のエラーとして拒否し（終了コード 1）、`run` と `java` は何かを実行する前にそのソースを拒否します。文法はどのレベルでも構文解析するので、それが定義する文を使うプログラムは読めます。
  - 既定ではその句で拒否します。`unguaranteed` は句を書かれたとおりに受け入れ、メソッド インターフェイス定義の規則は当てはめず（プログラムにはオブジェクトがないので `<SELF>` を求めません）、HRLHLHOOXT08 を挙げる警告を出します。`measured` は拒否します。MF には実測してよい情報源がないためです（GnuCOBOL には `INVOKED` がありません）。プロトタイプは実行せず、それが定義する文も実行しません。
  - テスト：`invoked_in_a_call_prototype_is_uca017_hrlhlhooxt08_hrlhlhpdf604img`（`crates/cobaltite-semantics/tests/invoked.rs`）、`invoked_in_a_call_prototype_is_refused_before_running_uca017_hrlhlhooxt08_hrlhlhpdf604img`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`invoked_in_a_call_prototype_is_refused_as_by_run_uca017_hrlhlhooxt08`（`crates/cobaltite-java/tests/micro_focus.rs`）、`check_refuses_invoked_in_a_call_prototype_uca017_hrlhlhooxt08_hrlhlhpdf604img`（`apps/cobaltite-cli/tests/unspecified.rs`）。
- `UCA018` から `UCA021`（MF）：呼び出し規則 1024。`CALL` の `RETURNING` の項目が、呼ばれるプログラムの最初のパラメータになります（HHMXCHMIXL19。12.0 では rmz1742952253454）。動くものは [execution.md](dialects/compatibility/execution.md#the-call-convention-1024) に、検索の記録は[証拠](evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)にあります。
  - `UCA018`：`CALL` と、それが呼ぶプログラムの見出しの一方だけに `RETURNING` があること。もう一方が何を得るかを述べるページはありません。`unguaranteed` は RM/COBOL と同じにし（Language Reference 12、pp. 190-191、283）、警告を出します：`CALL` の項目は値を保ち、見出しの項目は省略になります。HRLHLHPDF804 は、値を返さないプログラムに `GIVING` を使うことを誤りとしています。RM/COBOL では誤りではありません。コンパイルしたプログラムは警告を出せません。そのためこの選択では、定数による `CALL` はコンパイルできず、項目中の名前やポインタの `CALL` は、実行された時点でコンパイルしたプログラムを終わらせます。
  - `UCA019`：呼ばれるプログラムと違う規則の `CALL`（0 と 1024）。COBOL システムは "may become corrupt" なので（HRLHLHPDF804、HRLHLHDPF602）、受け入れるレベルはありません。
  - `UCA020`：1024 での `RETURNING ADDRESS OF`：アドレスはシステム領域で戻りますが（HRLHLHPDF804）、1024 はそれを使いません。受け入れるレベルはありません。
  - `UCA021`：プログラムと実行時システムの間の 1024：単体テスト、DL/I、Pro*COBOL、OpenTP1、MQI のルーチンや `X"AF"` の `CALL`、`RETURNING` のある `INVOKE`、および見出しに `RETURNING` があるメソッド、CICS のプログラム、entryCallback が呼ぶプログラム。ルーチンのうち 12.0 のページが挙げるのは XML Extensions と RM/COBOL 互換のものだけです（iik1742952253329）。sjz1742952238557 は、`CALL "SYSTEM"` が RM/COBOL と互換になるのは 1024 のときだけだとも述べています。受け入れるレベルはありません。`CBL_OR` などライブラリのルーチンでは、メッセージが方法を示します：`CALL-CONVENTION 0 IS STD` と `CALL STD`。
  - 定数による `CALL` は実行の前に、項目中の名前やポインタによるものは実行する箇所で拒否します。Java は規則 1024 のプログラムをすべて拒否します。
- `UCA022`（MF）：標準の呼び出し規則で、`CALL` の `RETURNING` または `GIVING` の後の項目が数字でなく、システム領域（4 バイト、アドレスが 8 バイトなら 8 バイト）より大きいこと。システムは "catastrophically corrupt" になることがあるので（HRLHLHDPF602）、受け入れるレベルはありません。`CALL` が何を呼ぶかにかかわらず、実行の前に拒否します。`T(J:N)` のように長さが `CALL` のときに初めてわかる部分は、プログラムに入る前に `CALL` で拒否します。そのプログラムがなければ `ON EXCEPTION` を実行し、拒否しません。動くものは [execution.md](dialects/compatibility/execution.md#by-value-と-returning) に、検索の記録は[証拠](evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)にあります。
- `UCA030` から `UCA037`（MF）：呼び出しプロトタイプとプログラム プロトタイプ。動くものは [execution.md](dialects/compatibility/execution.md#call-prototypes-of-micro-focus)、検索の記録は[証拠](evidence/README.md#mf-prototypes)にあります。どれも実行の前に決まります。ただし引数が項目の `UCA036` は、値が `CALL` の実行時にわかるので、そこで決まります。MF には測定できるものがないので、`measured` は拒否します。`unguaranteed` は警告を出し、次のようにします：
  - `UCA030`、プロトタイプに合わない `CALL`（HRLHLHDPF602、HRLHLHCPRO01U905）と、`PROTOTYPE"REQUIRED"` でプロトタイプのない `CALL`（HRCDRHCDIR7K）：書かれたとおりに実行し、プロトタイプからは何も取りません。`PROTOTYPE"SEVERE"` ではどのレベルでも拒否します。
  - `UCA031`、ソースの中のプログラムや `ENTRY` の記述が、その呼び出しプロトタイプかプログラム プロトタイプと違うもの：比べません。`CALL` はプロトタイプに従います。
  - `UCA032`、`CALL` の名前の呼び出しプロトタイプが複数あるか、プログラム プロトタイプだけが複数あり、記述が違うもの：最初のものが働きます。複数のプログラム プロトタイプのどれにも合う `CALL` は、この点に関係なく動きます。記述が同じもの（同じコピーブックを 2 回複写した場合など）は 1 つと数えます。
  - `UCA033`、別のプログラムの後にあるプロトタイプ。プロトタイプは "must precede all other types of source units" です（HRLHLHPDF101）：最初にあるときと同じに働きます。
  - `UCA034`、規則が挙げていない字類（英字や国別など、HRLHLHCLANU034）のパラメータに対する、記述の違う引数：検査しません。
  - `UCA035`、同じ大きさの `BY VALUE` の 2 進整数でない数字パラメータに対する数字定数（HRLHLHEXAM02）：プロトタイプがないときと同じに渡します。
  - `UCA036`、`BY SIZE` のない `DELIMITED` のパラメータに対する、空白だけの引数：x"00" がその最初の文字になります。
  - `UCA037`、定数の `CALL` に書かれていないこと（呼び出し規則、`BY VALUE` か `BY REFERENCE`、数字の大きさ）をプログラム プロトタイプ（`IS PROTOTYPE`）が述べているか、そのプロトタイプに `DELIMITED`、`ANY`、`REPEATED` があるもの。どちらも、ページは呼び出しプロトタイプについてだけ述べています（HRLHLHDPF602）：`CALL` は呼び出しプロトタイプからと同じように取ります。
  - テスト：`crates/cobaltite-interp/tests/micro_focus_prototypes.rs`、コードごとに 1 つ。プログラム プロトタイプは `apps/cobaltite-cli/tests/prototype_cases.txt`。
- `UCA040`（MF）：値を返さない実行時システムのルーチンの `CALL` で、`RETURNING` または `GIVING` の後にある項目。"It is an error to specify the GIVING phrase for a called program that does not return a value"（HRLHLHPDF804）とあり、そのとき項目が何を持つかを述べるページはありません。検索の記録は[証拠](evidence/README.md#returning-of-a-call-of-a-run-time-routine)にあります。
  - 対象のルーチン：単体テスト、DL/I、Pro*COBOL の SQLLIB、OpenTP1、MQI のルーチンと `X"AF"`。どの方言のプログラムが呼んでも同じです。
  - 既定では、`CALL` を実行するところで、ルーチンが何かをする前に拒否します。`CALL X"AF"` は実行の前に拒否します。
  - `unguaranteed` は、`CALL` に `RETURNING` がないかのように項目をそのままにし、警告を出します。コンパイルしたプログラムと Java も同じで、この警告は実行の終わりに出します。
- `UCA041`（MF）：`STOP RUN` の、または最初に実行されるプログラムの `GOBACK` の、`GIVING` か `RETURNING` の後にある `COMP-5` でない項目による実行の状態。何かが動く前に拒否し、呼び出されるだけのプログラムはこの点に達しません。項目は "must be of the type and usage that is expected by the operating system"（HRLHLHPDFC06）とあり、ほかの項目からシステムが何を受け取るかを述べるページはありません。検索の記録は[証拠](../evidence/README.md#status-of-the-run-from-an-item-which-is-not-comp-5)にあります。
  - 状態と同じ大きさの項目が対象です：`COMP`、`COMP-3`、`DISPLAY`、`COMP-X`、浮動小数点、文字、集団項目、項目の一部、そして `PICTURE` に小数部や `P` のある `COMP-5`。`MOVE` で数字に送れないポインターとアドレスは、どのレベルでも拒否します。
  - 既定では拒否します。呼び出されるだけのプログラムは項目を返し、この点は問われません。対処は[使い方のページ](using/status.md)にあります。
  - `unguaranteed` では、項目を `COMP-5` の項目に `MOVE` した結果をシステムに渡し、警告を出します。コンパイルしたプログラムと Java も同じです。
- `UCA042`（MF）：`CBL_TOUPPER` または `CBL_TOLOWER` の範囲に、2 バイト目がルーチンの変える ASCII の英字である 2 バイト文字がある場合。Shift_JIS の "ア" X"8341" など。これらのルーチンを呼ぶ `C$TOUPPER` のページは、128 までの文字だけを変換すると述べています（BKPPPPLIBRS092）。2 バイト文字について述べるページはありません（HRCLRHCALL53、HRCLRHCALL52）。検索の記録は[証拠](../evidence/micro-focus.md#mf-library-text-logic)にあります。
  - 既定では `CALL` で拒否し、何も変えません。127 より大きいほかのバイトはこの点に当たりません。そのまま残り、前後の英字は変わります。エンコーディングの指定がないか UTF-8 のときは、文字の始まりがわかりません。UTF-8 でないバイト列では、127 より大きいバイトの直後にある、変わるはずの英字がこの点に当たります。
  - `unguaranteed` は 2 バイト文字をそのまま残し、警告を出します。コンパイルしたプログラムと Java も同じです。
- `UCA044`（MF）：論理ルーチン、`X"F4"`、`X"F5"` の 2 つの引数が、同じ記憶域ではないのに重なる場合。ルーチンが先に変えたバイトを後で読むとき何になるかを述べるページはありません。`unguaranteed` は左から 1 バイトずつ処理します。
- `UCA050`（MF）：`RETURNING` のない `CALL` で呼び出したプログラムが、システム領域より短い英数字項目を返した後の `RETURN-CODE`。項目は `MOVE` のように領域に入り（HRLHLHPDF907）、`RETURN-CODE` は領域を `COMP-5` の数として受け取ります（HRLHLHPDF804）。それが項目の中の数なのか、後ろに空白が付いた文字なのかを述べるページはありません。プログラムが戻った時点で実行は終わります（[根拠](../evidence/micro-focus.md#mf-returning-short-item)）。
- `UCA051` と、`UCA053` から `UCA056`（MF）：バイトストリームファイルのルーチン、`CBL_CREATE_FILE` から `CBL_FLUSH_FILE`。対処は[ライブラリのルーチン](using/library-routines.md#バイトストリームファイル)にあります。検索の記録は[証拠](../evidence/micro-focus.md#mf-library-byte-streams)にあります。
  - `UCA051`：ファイルの中から始まり、終わりを越える `CBL_READ_FILE` の状態。そこまでのバイトは渡されます（HRCLRHCALL7C）。状態を述べるページはありません。`unguaranteed`：0。
  - `UCA053`：どのページにも番号がない失敗の番号。開いていないか、その用途に開いていないハンドル、権限がない、フォルダである、フォルダがない、名前がない（HRCLRHCALL7J）。0 ではないので、0 との比較は未規定の点ではありません。`unguaranteed`：文面の合う実行時エラーの 9/nnn。
  - `UCA054`：ファイルの終わりより後ろにバイトを書く `CBL_WRITE_FILE`（HRCLRHCALL57）。`unguaranteed`：元の終わりとの間は x"00"。
  - `UCA055`：ページにない値。access-mode 2 での deny-mode 1 や、バッファより大きい byte-count など（HRCLRHCALL3G、HRCLRHCALL3K）。受け付けるレベルはありません。
  - `UCA056`：同じ実行で、このようなルーチンと COBOL の `OPEN` が同じファイルを同時に開くこと（Server Express 2.0 の fhbyte）。受け付けるレベルはありません。
  - `UCA051` と `UCA053` は、プログラムが状態を見るところで問われます。実行の終わりにも、実行の状態のために問われます。見る前に新しい値が入れば問われません。ほかは、ファイルに触れる前に `CALL` で問われます。コンパイルしたプログラムと Java でも同じです。
- `UCA057` から `UCA065`（MF）：ファイル、フォルダー、ファイル名のルーチン、`CBL_CHECK_FILE_EXIST` から `CBL_LOCATE_FILE`。対処は[ライブラリのルーチン](using/library-routines.md#ファイルフォルダー名前)にあります。検索の記録は[証拠](../evidence/micro-focus.md#mf-library-files)にあります。
  - `UCA057`：どのページも番号を示さない失敗の番号：フォルダーがない、権限がない、ファイルのはずがフォルダーである、ディスクがいっぱい、名前がない（HRCLRHCALL7J）。0 ではないので、0 との比較は点ではありません。`unguaranteed`：文の合う実行時エラーの 9/nnn。
  - `UCA058`：どの実行時エラーも合わない失敗の番号：作るフォルダーが既にある、削除するフォルダーが空でないかフォルダーでない、現在のフォルダーが長すぎて `CBL_READ_DIR` の項目に入らない。0 との比較は点ではありません。番号を示すレベルはありません。
  - `UCA059`：ないファイルへの `CBL_CHECK_FILE_EXIST` の後の詳細（HRCLRHCALL1I）。`unguaranteed`：呼び出しの前のまま。
  - `UCA060`：何が起きるかをどのページも述べないファイルやフォルダー：ワイルドカード、フォルダーへの `CBL_CHECK_FILE_EXIST`、自分自身へのコピー、既にある名前や別のフォルダーへの名前の変更（HRCLRHCALL3R）、その実行や別の実行が開いているファイル、現在のフォルダーへの `CBL_DELETE_DIR`。受け付けるレベルはありません。
  - `UCA061`：ページにない値：24 でない集団の長さ、項目の外に出る長さやオフセット、予約された user-mode、前の呼び出しのない user-mode 2、不正な名前（HRCLRHCALL4D、HRCLRHCALL2S、HRCLRHCALL2T、fhdire）。受け付けるレベルはありません。
  - `UCA062`：`/file.ext` のようなルートのファイルについて `CBL_SPLIT_FILENAME` が示すパス（HRCLRHCALL4D）。`unguaranteed`：区切り文字の 1 バイト。
  - `UCA063`：Linux と UNIX での、`CBL_SPLIT_FILENAME` の名前の中の逆斜線やコロン。そこでは名前の文字です（HRCLRHCALL4D）。`unguaranteed`：ページのとおり区切り文字です。
  - `UCA064`：ドライブのない Linux と UNIX での、1 文字のパスの `CBL_JOIN_FILENAME`（HRCLRHCALL2S）。`unguaranteed`：フォルダーとし、コロンは付けません。
  - `UCA065`：古い例にある、分割と組み立ての 23 バイトの集団（Server Express 2.0 の fhdire）。`unguaranteed`：最後の項目は、ある 1 バイトだけを受け取ります。
- `UCA069` から `UCA077`（MF）：メモリ、`CBL_ALLOC_MEM` と `CBL_FREE_MEM`。対処は[ライブラリのルーチン](using/library-routines.md#メモリ)にあります。検索の記録は[証拠](../evidence/micro-focus.md#mf-alloc-mem)にあります。
  - `UCA069`：大きさ 0 の `CBL_ALLOC_MEM`（HRCLRHCALL1B）。`unguaranteed`：1 バイトで、状態は 0 です。
  - `UCA070`：flags の予約ビット（ビット 1、または 4 から 31）を立てた `CBL_ALLOC_MEM`。マニュアルは 0 を求めます（HRCLRHCALL1B）。`unguaranteed`：そのビットは何もしません。
  - `UCA071`：共有メモリ（flags のビット 0）を、すべて合わせて 64000 バイトを超えて求める `CBL_ALLOC_MEM`（HRCLRHCALL1B、HRCLRHCALL1C）。`unguaranteed`：メモリを渡します。
  - `UCA072`：プログラムが書き込む前の、`CBL_ALLOC_MEM` のメモリの内容。マニュアルはどの値にも初期化しないとしています（HRCLRHCALL1B）。実行は `CALL` ではなく、内容を使う所で終わります。`unguaranteed`：`x"00"`。
  - `UCA073`：`CBL_ALLOC_MEM` の状態が 0 でないときの、前に `NULL` でなかったポインターの値（HRCLRHCALL1B）。実行はポインターを使う所で終わります。`unguaranteed`：前の値のままです。
  - `UCA074`：レベル 01 より下のポインターを渡す `CBL_ALLOC_MEM`。マニュアルはレベル 01 を求めます（HRCLRHCALL1B）。レベル 01 のポインターに割り当ててから、`SET` でもう一方に移してください。`unguaranteed`：レベル 01 と同じです。
  - `UCA075`：`NULL` のポインターを渡す `CBL_FREE_MEM`（HRCLRHCALL27）。`unguaranteed`：何もせず、状態は 0 です。
  - `UCA076`：`CBL_ALLOC_MEM` のメモリの番地でないもの、または解放済みのメモリの番地を渡す `CBL_FREE_MEM`（HRCLRHCALL27）。どのレベルでも受け入れません。
  - `UCA077`：`INITIAL` のプログラムが終わった後での、その `CBL_ALLOC_MEM` のメモリの使用や解放（HRCLRHCALL1B、HRLHLHPDF907、HRLHLHPDF805）。`unguaranteed`：メモリは残っていて、解放できます。
  - `UCA057` から `UCA059` は、プログラムが状態や詳細を見るところで問われます。実行の終わりに実行の状態として見るときも同じです。ほかは `CALL` で、ファイルが変わる前に問われます。コンパイルしたプログラムと Java も同じです。
- `UCA066` と `UCA067`（MF）：1 つのパラメーターに 2 つの記憶域を渡す `CALL` または関数の参照。対処は[呼び出し](using/calls.md#1-つのパラメーターに-2-つの引数)と[関数](using/functions.md#二つの記憶域の参照)にあります。検索の記録は証拠にあります：[2 回書かれた名前](../evidence/micro-focus.md#mf-parameter-named-twice)、[同じ記憶域](../evidence/micro-focus.md#mf-parameter-which-redefines)。
  - `UCA066`：見出しの `USING` の後に同じ名前が 2 回以上ある（HRLHLHDPF602）。`unguaranteed`：最後の引数を使います。
  - `UCA067`：`USING` の後に、記憶域が同じ二つの項目（二つのパラメーター、またはパラメーターと返却項目）がある。ある項目とそれを再定義する項目、または同じレコード領域のレコードです（HRLHLHDPF602）。`unguaranteed`：それぞれの名前が自分の引数を使います。同じレコード領域のレコードには最後の引数が入ります。
  - リテラルの `CALL` で、引数が異なると分かっていれば実行の前に拒否し、ほかは `CALL` で拒否します。2 つの引数が同じバイトから始まる場合は問われません。コンパイルしたプログラムと Java は `unguaranteed` にまだ対応していません。
- `UCA078`（MF、IBM）：複数のレコードが `REDEFINES` で一つの記憶域を共有し、その一つのアドレスを設定するか読み、そのときその中のパラメーターがどこにあるかで結果が変わる場合。パラメーターが二つ以上あるときか、`STICKY-LINKAGE` を使うときです。対処は[呼び出し](using/calls.md#address-beside-redefined-parameters)にあります。検索の記録は[証拠](../evidence/micro-focus.md#mf-parameter-which-redefines)にあります。
  - 実行の前に、そのような記憶域ごとに 1 回拒否します。IBM の古いマニュアルではすべてのレコードに一つのレジスターがあり（Enterprise COBOL 3.2 Language Reference、p. 11）、新しいマニュアルでは名前ごとに引数があります（Enterprise COBOL 6.4 Language Reference、p. 261）。Micro Focus では、HRLHLHPDFC03 は書かれた項目のアドレスだけを述べています。
  - `unguaranteed`：文がアドレスを与えるまで、各パラメーターは自分の引数を使います。その後は、その記憶域のすべてのレコードがそのアドレスにあります。そのようなパラメーターが複数ある見出しを、Java はどのレベルでも拒否します。
  - Micro Focus の `STICKY-LINKAGE` では、パラメーターは一つで足ります。`USING` の後にないレコードはリンクを保ち（HRCDRHCDIR6S）、パラメーターと一つの記憶域です（HRLHLHPDF40K）。両方を使うとき、またはアドレスを読むだけで、与える文がないときに問われます。`unguaranteed`：両方がパラメーターのリンクを使います。
  - パラメーターが複数あるとき、このようなレコードの `BY REFERENCE ADDRESS OF` と、そのアドレスを設定する `EXEC CICS` のオプションは、どのレベルでも拒否します。
- `UCA079` から `UCA081`（MF）：ユーザー関数、すなわち `FUNCTION-ID`。対処は[ユーザー関数](using/functions.md#どのページも決めていない点)にあります。検索の記録は[証拠](../evidence/micro-focus.md#mf-user-functions)にあります。
  - `UCA079`：関数の名前に対する `CALL` または `CANCEL`（HRLHLHPDF804、HRLHLHPDFX08）。リテラルなら実行の前に、項目ならその文で拒否します。受け入れるレベルはありません。
  - `UCA080`：1 つのソースにある、同じ名前のプログラムと関数（HRLHLHPDFX08、HRLHLHPDF206）。実行の前に拒否します。受け入れるレベルはありません。
  - `UCA081`：この呼び出しで何も値を与えていない関数の返却項目を見ること（HRLHLHDPF602、HRLHLHCPRO01U052）。`unguaranteed`：数字項目はゼロ、ほかは空白です。コンパイルしたプログラムも同じです。Java はユーザー関数に対応していません。
- `UCA082`（MF）：`NOCASE` と `FOLD-CALL-NAME"LOWER"` を使うときの、大文字を含む `SET ... TO ENTRY` または `ADDRESS OF PROGRAM` の名前。対処は[小文字を含む名前](using/program-names.md#small-letters-with-case)にあります。検索の記録は[証拠](../evidence/micro-focus.md#mf-case-default)にあります。
  - `NOCASE` と `FOLD-CALL-NAME"LOWER"` で、名前に大文字がある `SET ... TO ENTRY` と `ADDRESS OF PROGRAM` で判定します。この指令はその名前に影響せず（HRCDRHCDIR3F）、そのとき `NOCASE` がどう働くかを述べたページはありません（HRCDRHCDIR1R）。名前が小文字だけなら明らかです。
  - `unguaranteed`：名前は書いたとおりです。そのような文がある場合、Java はこの点で止まり、この水準を拒否します。
- `UCA083`（MF）：一つのプログラムを自分の名前とファイルの名前の両方で呼び出す場合。対処は[ファイルの名前で呼び出すプログラム](using/program-names.md#a-program-called-by-the-name-of-its-file)にあります。検索の記録は[証拠](../evidence/micro-focus.md#mf-file-names-of-programs)にあります。
- `UCI001` から `UCI054` と `UCI056`（CICS）：受け入れるレベルはありません。CICS には許可された実測元がなく、記録された選択もないためです。`UCI053` と `UCI054` の調査記録は [evidence.md](../evidence/cics-mq.md#cics-key-length-after-zero) に、`UCI056` のものは[別の節](../evidence/cics-mq.md#cics-browse-after-notfnd)に、ほかの各点のものは[共通の節](evidence/cics-mq.md#cics-and-dli-points-no-manual-settles)にあります。
  - `UCI053`、`UCI054`、`UCI056` はブラウズについてのものです：[影響を受けるプログラムと代わりの書き方](execution/cics.md#browses-which-changed)。
  - 実行中に見つかる点はプログラムのポリシーを使わずに判定し、どのレベルでも同じ拒否になります。lowering 時に見つかる点（`UCI051`、`UCI052`）はプログラムのポリシーを使います。
  - `--unspecified unguaranteed`（または `measured`）を指定しても CICS の点は拒否されます。実行中に見つかる点は `refuse` レベルのテキストを、lowering 時に見つかる点はそのレベルが求められたが記録された選択がない（または実測してよい情報源がない）ことを示し、どちらも「no level accepts it」で終わります（`cics_points_are_refused_at_every_level`）。
  - 一覧のうち点ではないコードは、理由とともに `cics.toml` と `dli.toml` で退役扱いにしています。
- `UDL004`（DL/I）：`EXEC DLI` の `KEYS` のバイト数がセグメントの連結キーより少ない場合。長さが `KEYLENGTH`、集団項目の反復の回数、書いた部分のどれによるかは問いません。マニュアルは `KEYLENGTH` が何かだけを述べ、短い場合の動作は述べていません（EXEC DLI Commands for CICS and IMS、SC18-7811-02、40 ページ）。受け入れるレベルはありません。DL/I には許可された実測元がなく、記録された選択もないためです。調査記録は [evidence.md](../evidence/cics-mq.md#cics-and-dli-short-concatenated-key) にあります。
- `UDL005`（DL/I）：一つの検索引数にコマンドコード `F` と `L` がある `ISRT` で、セグメントが `insert = "here"` であり、キーのない、または同じキーの同じ型のセグメントがすでにある場合。ページはそれぞれのコードの働きを述べていますが（SC19-3647-01、28、218-220 ページ。SH20-9026-4、3.5 ページ）、両方を一緒に使った場合は述べていません。同じ理由で、受け入れるレベルはありません。代わりの書き方は [DL/I](execution/dli.md#calls-which-changed) にあります。調査記録は [evidence.md](../evidence/cics-mq.md#cics-and-dli-first-and-last) にあります。
- `UDI006`：Visual COBOL の HRCDRHCDIR2J がその動作を未定義としています。受け入れるレベルはありません。
- `UDI007`：`DBCS` のページは既定値を `NODBCS` としていますが（2.1 から 4.0 ではすべてのプラットフォームで、レベル 12 以降のほかのバージョンでは UNIX で）、既定の方言 `DIALECT"MF"` は `DBCS"3"` を設定します（HRCDRHCDIR2I、HRCDRHCDIR2P、HRCDRHCDIRB7、rhcdir2i、rhcdirb7）。すべてのプラットフォームのレベル 8 から 10 と、Windows のレベル 11 では `MF` の既定値がそう設定します（Object COBOL 4.1 の cyadir、System Reference Volume 2、B2433-90046、Net Express 3.0 と 3.1 の mcdire）。`DBCS` も `NODBCS` も与えずに DBCS 項目を使うプログラムは、既定では拒否されます。`unguaranteed` は警告付きで `DBCS"3"` を採り、`measured` は拒否します。MF には測定してよいソースがないためです。
- `UDI008`：2.2 ～ 2.3 では `CHECKREFMOD` のページ（Enterprise Developer 2.3 の GUID-874F9C72）が部分参照の境界チェックをオンにし、制約はありませんが、チェックに失敗したときどうなるかを書いていません。同じマニュアルの HRCDRHCDIR0D はマネージ COBOL と書いています。これらのレベルの `$SET CHECKREFMOD` は、採る値がないため、ポリシーのどのレベルでも拒否します。2.3 Update 1 からはページがマネージ COBOL または JVM COBOL に限っており、ここではどちらも作りません。
- `UDI001`、`UDI003` ～ `UDI040` と `UDI059`：Micro Focus の指令、その SQL 指令の OpenESQL のオプション（`UDI010`、`UDI011`、`UDI013`）、IBM の NUMCHECK(BIN)（`UDI009`）、Micro Focus のプログラムの CBL または PROCESS カード（`UDI059`）で、その動作をページが述べていないものです。`UDI036`（INITIAL"2"）と `UDI040`（PROTECT-LINKAGE）はページが未定義としています。調べたページは登録簿（`directives.toml`）と [option-effects.md](dialects/compatibility/option-effects.md) にあります。
  - どれも採る値がないため、ポリシーのどのレベルでも拒否します。拒否は元の箇所の文に、コードを加えたものです。`measured` は拒否します。MF と IBM には測定してよいソースがないためです。
  - 指令を読む箇所で、何も実行する前に拒否します。`check` は拒否を種類 `unspecified` のエラーとして終了コード 1 で返します。点になる前は不確かな警告でした。
  - `UDI038`（アドレスが 8 バイトのときの LITVAL-SIZE）は、P64 が LITVAL-SIZE の後にあり、数字定数を SIZE なしで BY VALUE で渡す箇所でも出会います。
  - `UDI033`（`DE-EDIT"1"`）は、指令の箇所ではなく、数字編集項目を数字項目や別の数字編集項目へ転記する `MOVE` で出会います。PICTURE が必ず数字以外の文字を含むなら実行前に拒否し、そうでなければ `MOVE` がそのような文字を見つけたときに止まります。内容がすべて数字なら、ページのとおり転記します（HRCDRHCDIR2K）。`SCREEN SECTION` の `FROM` と `USING` もこのような `MOVE` で、画面の編集項目を `ACCEPT` で数字項目に入れることは実行前に拒否します。テスト：`de_edit_1_with_other_characters_udi033_hrcdrhcdir2k`（`crates/cobaltite-interp/tests/micro_focus_defaults.rs`）、`de_edit_1_on_the_screen_udi033_hrlhlhpdf50c_hrlhlhpdf501`（`crates/cobaltite-interp/tests/screens.rs`）。
  - `UDI001`：CHARSET"EBCDIC" のもとで COMMAND-LINE-LINKAGE が最初のプログラムに渡すコマンド行です。プログラムの開始時にプログラムのポリシーで決め、インタープリターとコンパイルしたプログラムはこの箇所を共有します（`cobaltite-description`）。
  - 廃止：`UDI012`（OpenESQL の `INIT` の接続の失敗）はページが定めています。SQLCODE は -1、「Autoconnect failure」です（Visual COBOL 12.0 の hqm1742952528237）。`UDI041` ～ `UDI052` は同じ箇所のテストでした。`UDI060`（PREPROCESS"window1" の AUTOCLOSE、一覧の `UDI007`）はページに書かれていて、ここでは実装していないもので、Cobaltite の制限です。
  - まだ移していないもの：製品のレベルを超える MF"n"（一覧の `UDI002`。文法が厳格モードで拒否し、ポリシーが届きません）と、`UDI053` ～ `UDI058` の実行時チューナー（構成ファイルはポリシーなしで読みます）。
  - テスト：`directives_no_page_tells_are_refused_at_every_level_udi_hrcdrhcdir8k_hrcdrhcdir35_guid_757fb533`（`crates/cobaltite-interp/tests/micro_focus_defaults.rs`）、`options_no_manual_settles_udi009_udi059_sc27_8714_03_p388`（`crates/cobaltite-interp/tests/options.rs`）、`command_line_linkage_refused_hrcdrhcdir1t`（`crates/cobaltite-interp/tests/ebcdic.rs`）、`literal_value_size_then_p64_hrcdrhcdir47`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`crates/cobaltite-interp/tests/micro_focus_dbcs.rs` の `UDI006`、`check_refuses_directives_no_page_tells_udi032_hrcdrhcdir8k_udi009_sc27_8714_03`（`apps/cobaltite-cli/tests/unspecified.rs`）。
- `UDI061` ～ `UDI068`（MF）：ページの説明が足りないとして拒否していたが、点のなかった指令です。`UDI003` ～ `UDI040` と同じく採る値がないため、どのレベルでも指令を読む箇所で、何も実行する前に拒否し、`check` は種類 `unspecified` のエラーを返します。
  - `UDI061`：PERFORM-TYPE"MVS"。DIALECT"MVS" のページだけが名前を挙げます（HRCDRHCDIRB8。HRCDRHCDIR53 に MVS はありません）。したがって DIALECT"MVS" は拒否のままで、最初の理由は `FLAG"MVS"` での `FLAGAS"S"`（`UDI003`）です。
  - `UDI062`：数のない DBCS（HRCDRHCDIR2I は 1、2、3 のいずれか）。
  - `UDI063` と `UDI064`：OOCTRL(-F) と OOCTRL(+G)（HRCDRHCDIR4U）。[oo-micro-focus.md](dialects/compatibility/oo-micro-focus.md#ooctrl) 参照。
  - `UDI065`：DBSPACE"MIXED" の後で DBSPACE を設定する指令。NCHAR"2" や SAA など（HRCDRHCDIR2J）。
  - `UDI066`：PREPROCESS(PREXML) と ENDP の間の XML プリプロセッサのオプションそれぞれ。例にある WARN や O(file) など（BKDIDIXMLEIDBC、BKDIDIXMLES007）。
  - `UDI067` と `UDI068`：NUMPROC（GUID-BF6AE898）と SIGN-FIXUP（HRCDRHCDIR98）。ページは部分的な互換性、限定的なエミュレーションとしています。
  - 点でないもの：ほかの数の SYMBSTART は、ページのパラメーターの定義「使用する番号」（HRCDRHCDIR6W）のとおりに受け付け、255 を超える数だけを Cobaltite の制限として拒否します。AUTOCLOSE は Cobaltite の制限のままです（上の `UDI060`）。一覧の行 `UNC014` は `UDI062` です。
  - テスト：`more_directives_no_page_tells_are_refused_at_every_level_udi_hrcdrhcdir53_hrcdrhcdir2i_hrcdrhcdir4u_guid_bf6ae898`（`crates/cobaltite-interp/tests/micro_focus_defaults.rs`）、`perform_types` と `symbolic_characters_from_zero_hrcdrhcdir6w`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`micro_focus_directives_which_stay_refused` と `micro_focus_dbspace_mixed_hrcdrhcdir2j`（`crates/cobaltite-rules/src/options.rs`）。
- `UDI070`（MF）：レベルのない `MF`、`MFLEVEL`、`LANGLEVEL` が、別のレベル、`DBCS`、`DBSPACE` の後で何を設定するか。ページはこの形を示しますが、説明していません（HRCDRHCDIR4E、[証拠](evidence/micro-focus.md#mf-without-level)）。
  - 既定では拒否します。`measured` も、MF に実測できる情報源がないので拒否します。`MF` だけの場合、`NOMF` の後、リリース自身のレベルの後では何も変わらないので受け付けます。
  - `unguaranteed` は、リリースのレベルとその `DBCS"3"` および `DBSPACE` を設定し、警告を出します。
  - レベル 10 と 11 の製品は対象外です。そこでは `MF"10"` を設定します（cyadir）。
  - レベル 8 と 9 の製品では、`MF` が `DBSPACE` を変えないので、`DBSPACE` については問われません（[製品ごとの DBSPACE](dialects/compatibility/option-effects.md#製品ごとの-dbspace)）。
- `UDI071`（MF）：レベル 13 と 14 の製品で、`INITIALIZE` がポインタとオブジェクト参照を設定するかどうか。レベル 14 の手引きは一致しません。REUZE Developer 6.0d は設定し（lhpdf90b）、Studio Enterprise Edition 6.0 for UNIX は MF15 より下ではそのまま残します（HRLHLHPDF90B、[証拠](evidence/micro-focus.md#mf-level-effects)）。
  - 既定では拒否します。`measured` も、MF に実測できる情報源がないので拒否します。項目そのものも、それを含む集団も、何かを実行する前に拒否します。ほかの項類の `REPLACING` では拒否しません。
  - `unguaranteed` は、レベル 12 と同じく `NULL` にし、警告を出します。
- `UDI072`（MF）：レベル 11 までの製品で、`INITIALIZE` がオブジェクト参照を設定するかどうか。そのページは指標とポインタの項目が影響を受けないとし、オブジェクト参照を挙げていません（lrpdf9）。
  - 同じ箇所で、既定でも `measured` でも拒否します。`unguaranteed` は、ポインタと同じくそのまま残し、警告を出します。
- `UDI073` と `UDI074`（MF）：あるバージョンのページにないものの、後で加わったと述べる資料もない指令の値です。既定では指令を読む箇所で、何も実行する前に拒否します。`unguaranteed` は警告付きで値を受け付け、`measured` は拒否します。MF には測定してよいソースがないためです。調べた記録は[根拠](evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6)、対処は[ガイド](using/directives.md#後のバージョンで加わった値)にあります。
  - `UDI073`：3.0 より前の `SSRANGE"2"`（HRCDRHCDIR6Q）。3.0 以降と同じに実行します。
  - `UDI074`：2.2 Update 2 より前の `COMP-6"3"`（HRCDRHCDIR21、GUID-338E190E）。ここでは効果がありません。
  - テスト：`values_by_product_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hrcdrhcdir2l_hrcdrhcdir5a`（`crates/cobaltite-rules/src/options.rs`）、`values_which_came_with_a_version_hrcdrhcdir6q_guid_338e190e_hrcdrhcdir21` と `values_from_outside_the_source_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hhbuchcomp09`（`apps/cobaltite-cli/tests/guide_directives.rs`）。
- `UDI030`（MF）：`R` の `OUTDD` のレコードの並び（HRCDRHCDIR4Z）で、メインフレームの方言が設定します。既定と `measured` では、これを書く `DISPLAY` を何も実行する前に拒否します。`unguaranteed` では、長さ 121 のレコードにはテキストが 120 文字、ほかの長さのレコードには入るだけ入り、その後は空白で、警告を出します。設計は `design/mf-outdd.md` にあります。
  - テスト：`records_of_r_hrcdrhcdir4z_udi030`（`apps/cobaltite-cli/tests/mf_outdd.rs`）、`display_with_outdd_hrcdrhcdir4z`（`crates/cobaltite-interp/tests/micro_focus_dialects.rs`）、`display_with_outdd_hrcdrhcdir4z_udi079_udi030`（`crates/cobaltite-java/tests/micro_focus.rs`）。
- `UDI079`（MF）：`OUTDD` のファイルへの `DISPLAY WITH NO ADVANCING` の後で実行が終わる場合です。既定と `measured` では、そこで、そのテキストを示すエラーになって実行が終わり、それより前の行はファイルにあります。実行時エラーのときは、そのメッセージの前に示します。`unguaranteed` では、そのテキストが最後の行になり、警告を出します。
  - テスト：`an_unended_line_at_the_end_of_the_run_hrcdrhcdir4z_udi079`（`apps/cobaltite-cli/tests/mf_outdd.rs`）、`display_with_outdd_hrcdrhcdir4z_udi079_udi030`（`crates/cobaltite-java/tests/micro_focus.rs`）。
- `UDI075` から `UDI077`（MF）：メインフレームの方言が行き着く点です。どれにも採れる値がないので、すべてのレベルで何も実行する前に拒否します。対処は[ガイド](using/directives.md#メインフレーム方言)、調べた記録は[根拠](evidence/micro-focus.md#mf-entcobol-directives)にあります。
  - `UDI075`：値のない `STICKY-LINKAGE`（HRCDRHCDIR6S）でパラメーターのあるプログラム。`VSC23`、`VSC24`、`COBOL370` から `COBOL372` が 2.1 から 2.2 Update 1 で設定します。
  - `UDI076` と `UDI077`：`SIGN"ASCII"` での符号付きの数（独立した符号を除く）の `DISPSIGN"COMPAT"` での `DISPLAY` と、`SIGN TRAILING SEPARATE` の `DISPSIGN"SEP"` での `DISPLAY`（GUID-D16C5A95）。
- `UDI078`（MF）：`INDD` のファイルの終わりでの `ACCEPT`（HRCDRHCDIR3O）です。ファイルが空の場合、すべて読み終えた場合、長い項目の途中で終わる場合があります。既定と `measured` では、その `ACCEPT` で実行を止めます。`unguaranteed` では、レコードから得られなかった文字は元の値のままで、警告を出します。ファイルの終わりまで読むプログラムがこの点に達します。調べた記録は[根拠](evidence/micro-focus.md#mf-entcobol-directives)、設計は `design/mf-indd.md` にあります。
  - テスト：`the_end_of_the_file_hrcdrhcdir3o_udi078`（`apps/cobaltite-cli/tests/mf_indd.rs`）、`accept_with_indd_hrcdrhcdir3o_udi078`（`crates/cobaltite-java/tests/micro_focus.rs`）。
- `UDI081` から `UDI083`（MF）：`BINLIT`、`ACUSYNC`、`CURRENT-DATE` のページが述べていないものです。どれにも採れる値がないので、すべてのレベルで何も実行する前に拒否します。対処はガイド（[`UDI081`](using/directives.md#acusync-での-sync)、[`UDI082`](using/directives.md#特殊レジスタ-current-date)、[`UDI083`](using/directives.md#2-進リテラルと-binlit)）、調べた記録は[根拠](../evidence/micro-focus.md#mf-binlit-acusync-current-date)にあります。
  - `UDI081`：`ACUSYNC`（GUID-363C40C7）で、8 バイトを超えるか、境界が `MFSYNC` の値（HRCDRHCDIR83）を超える `SYNC` 付きの項目、そのような項目と `OCCURS DEPENDING ON` を持つ集団、および境界の上にない項目を再定義する `SYNC` 付きの項目（HRLHLHPDF40K）。
  - `UDI082`：年が 4 桁のときの特殊レジスタ `CURRENT-DATE` の `MOVE`。Server Express 2.0 と 2.2 の既定です（HRCDRHCDIR2C は後のバージョンのページです）。
  - `UDI083`：数である `b""` リテラル（GUID-9B910ADC）を桁数が結果に関わる場所に書いたものと、64 桁を超えるもの。
  - テスト：`directive_cases`（`apps/cobaltite-cli/tests/directive_cases.rs`、MDR-537、MDR-538、MDR-548）、`a_number_whose_size_counts_guid_9b910adc` と `current_date_with_long_years_hrcdrhcdir2c`（`crates/cobaltite-interp/tests/micro_focus_binlit.rs`）、`micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83`（`crates/cobaltite-semantics/tests/model.rs`）。
- `UDI084`（MF）：`CHARSET"EBCDIC"` のない `NATIVE"EBCDIC"` の順序での、`[`、`]`、`^`、`|` と `X"7F"` より上のバイトの位置です（HRLHLHACHA01）。既定と `measured` では、そのようなバイトが決める比較、整列、関数で実行が止まります。`unguaranteed`（`code-page-37`）では、これらのバイトはコード ページ 37 での位置を取り（`X"B0"`、`X"B1"`、`X"C9"` を除く）、警告が出ます。対処は[ガイド](using/directives.md#nativeebcdic-での文字の順序)、調べた記録は[根拠](../evidence/micro-focus.md#mf-native-ebcdic-web)、設計は `design/mf-native-ebcdic.md` にあります。
  - テスト：`directive_cases`（`apps/cobaltite-cli/tests/directive_cases.rs`、MDV-032、MDV-125、MDV-168、MDV-226、MDV-250）、`places_of_native_ebcdic_udi084_hrlhlhacha01`（`apps/cobaltite-cli/tests/policy_of_file.rs`）。
- `UDI080`（MF）：`PROGRAM-ID` の語が `IDENTIFIERLEN` より長いプログラムの元の名前で `CALL` や `CANCEL` をすると、どのプログラムが見つかるか（GUID-E0DE015B）。語は切り詰められ、定数は切り詰められない（HRCDRHCDIR99）ので、システムはその名前のファイルを探します（HRLHLHPDF902）。採れる値がないので、すべてのレベルで何も実行する前に拒否します。二つのプログラムが一つのソースにあっても、同じ実行の別々のソースにあっても同じです。その名前が入る長さの項目も拒否します。対処は[ガイド](using/directives.md#identifierlen-より長い名前)、調べた記録は[根拠](../evidence/micro-focus.md#mf-identifierlen-short)にあります。
- `UAR013`（MF）：PICTURE が数字の 2 進項目の値が PICTURE より多い桁を持つとき、文字への `MOVE` や文字との比較でどの桁を使うか。`COMP-5`、`COMP-X`、`NOTRUNC` の `COMP` で起こり、既定の `TRUNC` の `COMP` でも、集団項目を通してバイトを入れると起こります。38 桁を超える `PIC X(16)` の `COMP-X` と `COMP-5` も同じです。対処：[使い方](using/numbers.md)。項目が何を保持するかを述べるページはあります（HRLHLHCLANU940、HRLHLHCLANU943）が、文字への `MOVE` での扱いを述べるページはありません（HRLHLHPDFA02、[証拠](../evidence/micro-focus.md#mf-binary-beyond-picture)）。
  - 値の桁が多いときだけ、その文で拒否します。`unguaranteed` は PICTURE の桁数だけ末尾の桁を使い、警告を出します。`measured` は拒否します。
  - この点に当たらないもの：`COMP-5` と `COMP-X` の `PIC X(n)`。桁数を述べるページがあります（HRLHLHPDF40Q）。
  - テスト：`arithmetic_cases` (`apps/cobaltite-cli/tests/arithmetic_cases.rs`, NUM-267, NUM-268, NUM-270, NUM-271, NUM-292, NUM-293)。
- `UAR014` と `UAR015`（MF）：英数字定数の数への転記で、どの段階でも、何も実行する前に拒否します（[証拠](../evidence/micro-focus.md#mf-literal-as-integer)）。
  - `UAR014`：符号や空白の付いた数字（`"-5"`、`" 12"`）が整数を表すかどうか。HRLHLHPDFA02 は、整数を表さない定数ではゼロを、表す定数では符号なし整数を転記します。数字定数で書いてください。
  - `UAR015`：USAGE が DISPLAY でも NATIONAL でもない数（`COMP-3` など）に対して `ALL` を何回繰り返すか。HRLHLHCLANU014F004 は "character positions" で数えます。結果がその数によって変わる場合だけ拒否し、`ALL "0"` は常にゼロです。数をそのまま書いてください。
  - テスト：`arithmetic_cases`（`apps/cobaltite-cli/tests/arithmetic_cases.rs`、NUM-280、NUM-281、NUM-284、NUM-302、NUM-303、NUM-310、NUM-320、NUM-326）。
- `UAR001`（MF）：`COMP-1` や `COMP-2` の項目が計算や比較にどの桁を与えるか、また結果を入れるときに最も近い数になるか、ゼロ方向の隣の数になるか（[証拠](../evidence/micro-focus.md#mf-floating-items)）。既定では何も実行する前に拒否します。`unguaranteed` は 40 桁のレジスタと最も近い数を使い、警告を出します。
  - `COMPUTE` の受け取り側項目と `GIVING` の後の項目は、二つの数が同じか、プログラムから違いが見えないなら拒否しません。固定小数点定数だけの値で、どちらでも同じになるもの（HRCDRHCDIR8R の `7.7 + 1` を `COMP-1` に入れる場合など）。`+`、`-`、`*` による整数で、7 桁（`COMP-1`）または 15 桁（`COMP-2`）以内のもの。小数のある同様の値で 6 桁または 15 桁以内のもの。ただし最後の場合は作業場所節の項目で、プログラムがほかにはその項目に値を入れるか、小数のない固定小数点項目へ転記するだけのときに限ります。
  - テスト：`floating_receivers_which_store_alike_hrcdrhcdir8r_hrlhlhclanu941`、`floating_receivers_which_can_differ_uar001_hrlhlpdf603s005`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`directive_cases`（`apps/cobaltite-cli/tests/directive_cases.rs`）。
- `UAR016` から `UAR018`（MF）：`B-AND`、`B-OR`、`B-XOR`、`B-NOT` の作用対象で、どのビットになるかを述べるページがないものです（[証拠](../evidence/micro-focus.md#mf-bitwise-operands)）。どれにも採れる値がないので、すべてのレベルで拒否します。対処は[使い方](using/bitwise.md)にあります。
  - `UAR016`：符号付きの項目、または負の数（HRLHLPDF603S002）。実行の前に拒否します。計算した作用対象は、値が 0 より小さいときにその文で拒否します。
  - `UAR017`：定数または算術の結果に対する `B-NOT` と、項目より大きい定数との `B-OR`、`B-XOR`。計算した作用対象は、使われた最大の項目より大きいときにその文で拒否します（`B-AND` では結果が大きいとき）。`UAR018`：小数を持ち得る、または PICTURE に `P` のある作用対象。ほかは実行の前に拒否します。
  - テスト：`arithmetic_cases`（`apps/cobaltite-cli/tests/arithmetic_cases.rs`、NUM-348、NUM-351、NUM-352、NUM-353、NUM-356、NUM-357、NUM-361、NUM-364、NUM-365、NUM-366、NUM-367）と `bitwise_operands_no_page_tells_uar016_uar017_uar018_hrlhlpdf603s002`（`crates/cobaltite-interp/tests/micro_focus.rs`）。
- `UAR012`（MF）：ARITHMETIC"MF" のもとで、近似数値関数（`SQRT`、`LOG`、`LOG10`、`EXP`、`EXP10`、`VARIANCE`、`STANDARD-DEVIATION`、`ANNUITY`、`PRESENT-VALUE`）の 39 桁のうち何桁が正しいか、また `RANDOM` がどの数を返すか。数値関数の結果は 39 桁（`PIC SV9(39)ES9(4)`、HRLHLHCLANU038、pzm1742953020927）で、40 桁のレジスタで計算し、丸めずに 39 桁目で切り捨てます（HRLHLPDF603S005、zqh1742953045959）。既定と `measured` では、何も実行する前に拒否します。`unguaranteed` では 39 桁とし、40 桁のレジスタで計算し、警告を出します。桁の精度と `RANDOM` の数は独自のものです。`MEAN`、`MEDIAN`、`MIDRANGE` はそれぞれのページで定まっています（smh1742952184402、fzh1742952184503、alv1742952184588）。`SIN`、`COS`、`TAN`、`ASIN`、`ACOS`、`ATAN` はどのレベルでも拒否します。結果が COMP-2 であり、まだ実装していないからです。`E` と `PI` は含みません。それぞれのページが値を示しています（xjn1742952182451、jaz1742952185536）。対処：[使い方](using/strings-functions.md#approximate-functions)。
  - テスト：`approximate_functions_uar012_hrlhlpdf603s005_hrlhlhpdf70f_hrlhlhpdf715` と `mean_median_midrange_39_digits_pzm1742953020927_hrlhlhclanu038`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`strings_cases`（`apps/cobaltite-cli/tests/strings_cases.rs`）、`all_refusals_of_a_program_udt042_hrlhlhpdf60a_udt043_hrlhlhpdfc07`（`apps/cobaltite-cli/tests/check_for.rs`）。
- `UAR019`（MF）：`DELIMITED BY` のない `UNSTRING` が、`USAGE` が `DISPLAY` でない数（`COMP-3` など）に何文字を取るか。ページは「現在の受け取り側領域のサイズ」と同じ文字数を取るとし、そのような受け取り側も認めています（HRLHLHPDFC0B）が、サイズがバイト数か PICTURE の桁数かを述べていません。どのレベルでも拒否し、何も実行しません。`DELIMITED BY` を書くか、USAGE DISPLAY の項目に取ってから転記してください。調べた記録は[根拠](../evidence/README.md#unstring-without-delimited-by-into-a-number-which-is-not-display)にあります。
  - テスト：`unstring_without_delimited_by_into_comp_3_uar019_hrlhlhpdfc0b`（`crates/cobaltite-interp/tests/micro_focus.rs`）。
- `UAR023`（IBM）、`UAR024`（RM）：部分参照の開始位置または長さが整数でないもの（[証拠](../evidence/README.md#string-rules-of-other-dialects)）。どちらにも採れる値がないので、すべてのレベルでその文で拒否します。それまでに行ったことは残ります。対処は[使い方](using/strings-functions.md#小数のある位置)にあります。
  - `UAR023`：浮動小数点で、ちょうど .5 で終わるもの。ページには "rounding occurs to create an integer" とありますが（SC27-8714-03、110 ページ）、どちら側に丸めるかを述べるページはありません。
  - `UAR024`：小数のあるもの。ページには "The evaluation must result in a positive integer" とありますが（Language Reference 12、PDF 199 ページ）、ほかの数がどうなるかを述べるページはありません。
  - テスト：`positions_ending_in_half_uar023_sc27_8714_p110` と `positions_with_decimals_uar024_rm_p199`（`apps/cobaltite-cli/tests/strings_dialects.rs`）
- `UAR020` ～ `UAR022`（MF）：桁数や符号をどのページも述べていない数。MF では実測してよい情報源がないため、`measured` は拒否します。対処：[使い方](using/numbers.md#負の符号を持つゼロ)。調査の記録は[証拠](../evidence/micro-focus.md#mf-numbers-left-over)にあります。
  - `UAR020`：桁数が偶数の `COMP-3` か桁数が奇数の `COMP-6` で、最初の半バイトがゼロでないもの。たとえば `PIC 9(4) COMP-3` の `X"12345F"`（[対処](using/numbers.md#ゼロでない使わない半バイト)）。使わない半バイトはゼロなので（HRLHLHCLANU942）、内容は無効で、結果は未定義です（HRLHLHDPF60RU033）。その数を読む文、または `NUMERIC` を検査する文で拒否します。`unguaranteed` はその半バイトを除き、警告を出します。
  - `UAR021`：4.0 以降で、`PIC X(8)` の `COMP-X` や `COMP-5` を文字へ `MOVE` や `CHAIN USING` で移すとき、または文字と比較するときに 18 桁か 19 桁か。HRLHLHPDF40Q は 8 バイトに両方を挙げています。実行の前に拒否しますが、`CHAIN USING` は文のところで拒否します。`unguaranteed` は 18 桁とし、警告を出します。3.0 までのページは 18 桁と述べているので、この点には当たりません。
  - `UAR022`：負の符号を持つゼロを、符号を表示する数字編集項目へ `MOVE` するとき、またはそのような項目から `MOVE` するときに、負として扱うか（HRLHLHPDF40G、HRLHLHDPF60RS005）。その文で拒否します。`unguaranteed` は符号のないゼロとし、警告を出します。
  - テスト：`arithmetic_cases`（`apps/cobaltite-cli/tests/arithmetic_cases.rs`、NUM-372、NUM-373、NUM-375、NUM-379 ～ NUM-381）と `eight_bytes_by_version_hrlhlhpdf40q`。
- `UAR027`（IBM、RM/COBOL、ISO 1985）：どの桁も使わない最初の半バイトがゼロ以外の数字であるパック項目。たとえば `PIC 9(4) COMP-3` の `X"12345F"` や `PIC 9(3) COMP-6` の `X"1234"`。その値はどのページも述べていません。調査の記録は[証拠](../evidence/README.md#unused-half-byte-of-packed-items)にあります。その数を読む文で拒否します。`unguaranteed` はその半バイトを除き、警告を出します。[対処](using/numbers.md#ゼロでない使わない半バイト)。
  - `NUMERIC`：IBM と ISO 1985 では同じ点です。RM/COBOL では字類条件の説明があり、そのような項目は `NUMERIC` です。
  - そこにある `A` ～ `F` は数字ではありません。項目は `NUMERIC` ではなく、その数を読むところでプログラムが止まります。どの水準でも同じです。
  - GnuCOBOL にこの点はありません。その半バイトは cobc 3.2 と同じです（実測）。そこに数字があるときの[二つのパック項目の比較](dialects/compatibility/execution.md#パック数字の使わない半バイト)は、一部の記述で未対応です。
  - テスト：`arithmetic_cases` の NUM-607 ～ NUM-611、NUM-613、NUM-636 ～ NUM-639、NUM-664 ～ NUM-667。
- `UAR002` ～ `UAR007`（MF）：結果を Visual COBOL のどのページも述べていない算術と DISPLAY の箇所です。どれも採る値がないため、どのレベルでもプログラムを下げるときに拒否し、何も実行しません。`measured` は拒否します。MF には測定してよいソースがないためです。
  - `UAR002`：符号または小数部のある数字定数の DISPLAY（HRLHLHPDF402、HRLHLHCLANU014F002）。
  - `UAR003`：COMP2"DECIMAL" と SIGN"VAX" のもとの COMP-2（GUID-01D331BD、ACUCOBOL-GT 8.1.3 リファレンスマニュアル 5-70）。
  - `UAR004`：整数でないかもしれない指数。ARITHMETIC"MF" のもと（HRLHLPDF603S005）。`COMP-1` と `COMP-2` の項目は、内容にかかわらずこれに当たります。`UAR001=unguaranteed` でも同じです。
  - `UAR006`：FP-ROUNDING と浮動小数点定数のもとの REMAINDER（HRCDRHCDIR8R）。
  - `UAR007`：CHECKDIV"ACOS" のもとで ON SIZE ERROR のない NOT ON SIZE ERROR（HRCDRHCDIR1U）。
  - 廃止：一覧の `UAR005` は `UAR001` です。`UAR008` は Java 変換の制限です（テストは `crates/cobaltite-java/tests/hexadecimal.rs` の `size_error_without_phrase_with_hexadecimal_floating_point_is_not_yet_in_java`）。
  - まだ移していないもの：実行中に見つかる、ON SIZE ERROR のないサイズエラーやゼロ除算の未定義の結果（一覧の `UAR009` ～ `UAR011`）。その文は Java 変換とコンパイルしたプログラムが共有しています。
  - テスト：`arithmetic_no_page_tells_is_refused_at_every_level_uar_hrlhlpdf603s005_hrcdrhcdir8r_hrcdrhcdir1u`（`crates/cobaltite-interp/tests/micro_focus.rs`）。
- `UAR025`（MF）：`REMAINDER"2"` で商の数字の後に `P` があるとき、`DIVIDE` の剰余をどの商で計算するか（HRCDRHCDIR96）。プログラムを変換するときに拒否し、何も実行しません。`unguaranteed` は小数点の位置が項目と同じ商を使い、警告を出します。`measured` は拒否します。対処は[利用ガイド](using/other-results.md#商に-p-があるときの剰余)、調査の記録は[証拠](../evidence/micro-focus.md#mf-remainder-quotient-p)にあります。テスト：`arithmetic_cases`（NUM-531、NUM-532）と `the_guide_on_other_results`（`apps/cobaltite-cli/tests/arithmetic_cases.rs`）。
- `UAR026`（IBM）：商の数字の後に `P` があり、`ROUNDED` を指定するか商が数字編集項目であるときの同じ問題です。このとき商は中間の項目にあり、その小数点の位置を Enterprise COBOL 6.4 Language Reference の 338 ページは述べていません。プログラムを変換するときに拒否し、何も実行しません。`unguaranteed` は小数点の位置が項目と同じ商を使い、警告を出します。`measured` は拒否します。対処は[利用ガイド](using/other-results.md#商に-p-があるときの剰余)にあります。テスト：`arithmetic_cases`（NUM-538、NUM-539）、`edited_quotients_with_p_accepted_uar025_uar026`、`the_guide_on_other_results`。
- `UDT042`、`UDT043`：Micro Focus の構文規則に反するが、実際の 2.3 のプログラムではそのコンパイラでビルドされている 2 つの書き方です。そのときコンパイラが何をするかを述べるページはありません。コンパイラメッセージの本は重大度を示さず（指令によって変わるため、HRERRHSERR01）、どちらの場合を名指すメッセージもありません。どちらも既定では拒否され、何も実行されません。`measured` は拒否します。MF には測定してよいソースがないためです。検索記録は[証拠](evidence/README.md#mf-syntax-rule-violations-t0412)にあります。
  - `UDT042`：関係条件の作用対象として、数字でない一意名を括弧で囲んだもの（`(A OF T1)` など）。このような作用対象は算術式で、その一意名は数字でなければならず（HRLHLPDF603）、括弧で囲めるのは非数字定数だけです（HRLHLHPDF60A）。`unguaranteed` は cobc 3.2 と同じく、括弧がないものとして比較します。
  - `UDT043`：USAGE DISPLAY の数字項目への `STRING ... INTO`。一意名-3 は英数字基本項目でなければなりません（HRLHLHPDFC07）。`unguaranteed` は ISO 1985、ISO 2002、IBM と同じく文字を転記します（英数字から英数字へ、空白の補充なし）。編集項目と `JUSTIFIED` の受け取り側は、どのレベルでも拒否されたままです。
- `UDT044`（GC）：省略形の比較条件で条件名の前に書いた比較演算子（`A = 3 OR = C`、`A = 3 OR NOT = C`、`A > 3 OR < C`）、またはスイッチ状態名の前に書いた比較演算子（`A = S`、`NOT A = S`、`A NOT = S`、`EVALUATE A WHEN = S`）。GnuCOBOL のマニュアルには記述がなく、ほかの方言は条件名を比較条件の作用対象として認めません（MF HRLHLHPDF60A）。
  - 既定では拒否します。`measured` は cobc 3.2 と同じく、演算子とその NOT を落として条件だけを取り、警告を出します。`unguaranteed` は選択が記録されていないので拒否します。
  - cobc 3.2 が拒否する、または止まる書き方（`A = C`、`NOT A = C`、`(A = C)`、`EVALUATE A WHEN = C`、`A = 3 OR (= C)`）は、どのレベルでも cobc の動作を示して拒否します。ほかの方言はどの書き方もそれぞれのページで拒否します。検索と実測は[証拠](evidence/README.md#condition-name-relation-object-t0423)にあります。
- `UDT045`（GC）：同じ並びの中で条件名またはスイッチ状態の後にある省略された比較条件（`A = 1 OR C AND = 3` や `A = 1 OR C OR 3` の `3`）。ほかの方言は省略された主語と演算子の挿入を完全な単純条件で終わらせ（MF HRLHLHPDF60Q）、GnuCOBOL のマニュアルには記述がありません。
  - 既定では拒否します。`measured` は cobc 3.2 と同じく、条件名の前に書かれた主語と演算子を挿入し、警告を出します。`unguaranteed` は選択が記録されていないので拒否します。
  - ほかの方言はそれぞれのページで拒否します。検索と実測は[証拠](evidence/README.md#abbreviation-past-condition-name-t0427)にあります。
- `UDT046`（MF）：PICTURE に必要なバイト数より少ない `BINARY (n)`、`COMP (n)`、`COMP-5 (n)` など。HRLHLHPDF40Q はこれを許しますが、収まらない数がどうなるかを述べていません。値が記録されていないので、どのレベルでも拒否します。インベントリはこれを `UDT011` として提案しましたが、そのコードは廃止しました。`COPY PREFIXING` のアドレス名の `UCB005` も、日立のものであり拒否を外したので廃止しました。
- `UDT047`（MF）：LINKAGE SECTION と EXTERNAL レコード以外の項目の `NEXT` または `START OF` を持つレベル 78 の定数。これらは DATA DIVISION または LOCAL-STORAGE SECTION の先頭から数えますが（HRLHLHPDF40R）、そこでレコードがどう配置されるかを述べたページはありません。値が記録されていないので、定数を使う箇所（手続き部、および PICTURE、OCCURS、VALUE 句）でどのレベルでも拒否します。
- `UDT048`（MF）：`OCCURS` を持つ項目の `LENGTH OF` を持つレベル 78 の定数。「the size of the storage allocated for」（HRLHLHPDF40R）も「the current number of bytes of storage used by」（HRLHLHCLANU020）も、それが 1 回の出現か全体かを述べていません。値が記録されていないので、定数を使う箇所（手続き部、および PICTURE、OCCURS、VALUE 句）でどのレベルでも拒否します。
- `UDT049`（MF）：`COMP"UNPACKED"` を指定した符号付き `COMP` 項目のコンソールへの `DISPLAY`。ページは "to USAGE DISPLAY with separate sign" と変換するとします（HRLHLHPDF80D、一般規則 1）が、符号の位置も、正の符号に何を表示するかも書いていません。値が記録されていないので、どのレベルでも何も実行せずに拒否します。符号なしの項目は表示します。
- `UDT050`（RM/COBOL と MF の `DIALECT"RM"`）：`SYNCHRONIZED` の FILLER バイトの位置。RM/COBOL 12 の Language Reference（134、139–140 ページ）は四つの配置について述べておらず、Micro Focus はこの場合に句が RM/COBOL に従うとだけ書いています（sjz1742952238557）。値が記録されていないので、どのレベルでも何も実行せずに拒否します。
  - 奇数バイトの後にある集団の最初の項目：そのバイトは集団の中とも前とも考えられます。
  - 偶数バイトで終わらない集団の後の項目：そのバイトは集団の中とも後とも考えられます。
  - 各出現の長さが奇数で、その中に `SYNCHRONIZED` 付きの項目がある表。
  - 奇数アドレスにある項目の再定義で、先頭に `SYNCHRONIZED` があるもの。
- `UDT051`（MF）：`IBMCOMP` のもとで、語が 16 バイト（n が 9 ～ 16）の `BINARY (n)` などの項目、19 桁以上の `COMP` と `COMP-5`、`X(9)` から `X(16)` の `COMP-5` を `SYNCHRONIZED` がどの境界に置くか。ページが挙げる境界は 2、4、8 バイトです（HRLHLHCLANU935、HRLHLHCLANU937、HRCDRHCDIR83）。値が記録されていないので、どのレベルでも何も実行せずに拒否します。
- `UDT052`（MF）：ビット項目またはビット グループの表で、1 回の出現がバイト単位でないか、最初の出現がバイトから始まらないとき、各出現がどこから始まるか。「ビット データ項目の整列」（HHPFCHPERF1K）は `OCCURS` に触れていません（[証拠](evidence/micro-focus.md#mf-bit-items)）。
  - 既定では拒否します。`check` はエラーを報告し、その表、レコード内でその後にある項目、それを含む集団は位置を持ちません。`measured` は MF に実測できる情報源がないので拒否します。
  - `unguaranteed` は、各出現を直前の出現の次のビットから始め、警告を出します。これで表の後の項目は位置を持ちます。各出現がバイトから始まらない表そのものには、示せる位置がありません。
  - バイトから始まる `PIC 1(8) BIT OCCURS 3` は対象外です。`run` は、レコードが位置を持たないプログラムを拒否し、`unguaranteed` では、各出現がバイトから始まらない表の使用を拒否します。
- `UDT053`（Pro\*COBOL）：COMP5=YES が、SQLCA、ORACA、SQLDA、状態変数 SQLCODE の COMP の項目を COMP-5 にするかどうか。「all COMP, BINARY or COMP-4 data items」（Visual COBOL 12.0、wsr1742952511382）はこれらを含みますが、comp5=yes では「you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5」とあります（cpe1742952510998）。検索の記録は[証拠](evidence/sql.md#procobol-comp5-format)にあります。
  - 既定では、`MOVE SQLCA` や `CALL ... USING SQLCA` のように、そのバイトが意味を持つところで拒否します。値だけを使うプログラムは動きます（[影響を受けるプログラムと設定](using/input/procobol-options.md#procobol-comp5-sqlca)）。`unguaranteed` は警告を出して COMP-5 とします。プリコンパイラーの動作には測定してよい情報源がないため、`measured` は拒否します。
  - COBSQL では点ではありません。COMP のままであることが、このページで決まります。
  - テスト：`comp5_areas_of_sqllib_udt053_cpe1742952510998` と `comp5_outside_the_declare_section_guid_5ebbe48c`（crates/cobaltite-interp/tests/sql）、`cobsql_comp5_leaves_the_sqlca_cpe1742952510998`（crates/cobaltite-interp/tests/cobsql.rs）、`pro_cobol_comp5_and_the_sqlca_cpe1742952510998`（apps/cobaltite-cli/tests/input.rs）。
- `UDT054`（MF）：`ALIGNED` のあるビット項目またはビット グループが、句がなければバイトから始まるバイト単位にならないとき、どこから始まるか。「ビット データ項目の整列」（HHPFCHPERF1K）はこの句を挙げますが、説明するページはありません（[証拠](evidence/micro-focus.md#mf-bit-items)）。
  - 既定では拒否します。`check` はエラーを報告し、その項目、レコード内でその後にある項目、それを含む集団は位置を持ちません。`measured` は MF に実測できる情報源がないので拒否します。
  - `unguaranteed` は、次の空いているバイトの最初のビットから始め、警告を出します。表の各出現も、最初の項目にこの句があるビット グループも同じです。
  - どのレベルでも位置を持たないもの：バイトから始まらない項目を再定義するそのような項目と、各出現がバイトから始まらない表の中の `ALIGNED`。
- `UDT055`（MF）：ビット項目が、長さの異なるビット項目またはブール定数と等しいかどうか。非数字の作用対象の規則は短いほうを空白で延ばします（HRLHLHPDF60C）が、空白はブール文字ではなく、ブール項目のページは長さに触れていません（HHPTCHPTIP05）（[証拠](evidence/micro-focus.md#mf-bit-items)）。
  - 既定では、プログラムの実行前に拒否します。レベル 88 の値の長さがその項目と異なるときも同じです。`measured` は MF に実測できる情報源がないので拒否します。
  - `unguaranteed` は、短いほうの右に 0 を補い、警告を出します。
- `UDT056`（MF）：ビット項目またはブール定数と英数字の集団との組み合わせ。集団は変換せずに転記し（HRLHLHPDFA02）、非数字の作用対象の規則で比較します（HRLHLHPDF60A、HRLHLHPDF60C）が、そのときビットがどのバイトになるかを述べたページはありません（[証拠](evidence/micro-focus.md#mf-bit-items)）。
  - 値が記録されていないので、どのレベルでもプログラムの実行前に拒否します：集団と、バイトから始まるバイト単位ではない項目との間の `MOVE`、ブール定数を集団へ移す `MOVE`、両者のすべての比較。
  - 集団と、バイトから始まるバイト単位の項目（レベル 01 の `PIC 1(8) BIT` など）との間の `MOVE` は対象外です。そのバイトを転記します。
- `UDT057`（MF）：`INIT-BY-TYPE` のもとで、`VALUE` のないビット項目が最初に持つ内容。この指令のページはそのような項目を挙げていません（GUID-FC6FFD2F）（[証拠](evidence/micro-focus.md#mf-bit-items)）。値が記録されていないので、どのレベルでもプログラムの実行前に拒否します。
- `UDT058`（MF）：クラスに `PRIVATE` メソッドがあり、サブクラスに同じ名前のメソッドがあるとき、`INVOKE SELF` がどちらを実行するか。`PRIVATE` メソッドは "may be invoked only from within the containing class"（HRLHLHPDFX06）で、継承されるかどうかを述べるページはありません（[証拠](evidence/micro-focus.md#mf-oo-private-same-name)）。
  - 既定では、何も実行する前にサブクラスの `METHOD-ID` の位置で拒否します。`OVERRIDE` があっても同じです。`measured` は MF に実測できる情報源がないので拒否します。
  - `unguaranteed` は、ほかのメソッドと同じくオブジェクトのクラスのメソッドを実行し、警告を出します。
  - 代わりに何を書くか：[使い方](using/methods.md#private)。
- `UDT059`（MF）：`LEVEL78-PREC` のもとで、レベル 78 の `VALUE` の中で `AND`、`OR`、`EXCLUSIVE OR`、`NOT` が別の演算子と並ぶとき、どちらが先か。「normal arithmetic rules (BODMAS)」（chq1747658133654）にも算術式の順序（3vJulV6IiNNG6rwOOvyK~w）にもこの四つはありません（[証拠](../evidence/micro-focus.md#mf-level78-prec)）。値が記録されていないので、定数を使う箇所（手続き部、および PICTURE、OCCURS、VALUE 句）でどのレベルでも拒否します。`NOT` の作用対象の後にさらに演算子があるとき、たとえば `6 AND NOT 3 AND 5` も同じで、`NOT` は `3` にも `3 AND 5` にも掛かりえます。式全体で演算子が一種類で `NOT` が最後の作用対象の前にだけあるとき、または先に計算する部分を括弧で囲んだときは対象外です。
- `UDT060`（MF）：長さ 0 の集団または `ANY LENGTH` の仮引数の字類条件が真かどうか。字類条件のページでは `NOT` なしなら偽で、`ZEROLENGTHFALSE` がこれを逆にします（HRLHLHPDF60H）。この指令のページでは反対です（HRCDRHCDIR7G）（[証拠](../evidence/micro-focus.md#mf-class-of-empty-group)）。
  - 二つのページが矛盾し、値が記録されていないので、どのレベルでも拒否します。拒否するのは、集団の長さが 0 のときにプログラムがこの条件に来た箇所です。ほかの長さでは条件を調べます。
- `UDT061`（MF）：`BLANK WHEN ZERO` のある数字編集項目で、条件名の値が数字定数 0 のとき、`SET` 条件名 `TO TRUE` が何を入れるか。数字定数は転記したのと同じなので空白になりますが、`VALUE` には `BLANK WHEN ZERO` が効きません（HRLHLHPDF40R）（[証拠](../evidence/micro-focus.md#mf-set-zero-with-blanks)）。
  - 既定ではプログラムの実行前に拒否します。`measured` は MF に実測できる情報源がないので拒否します。
  - `unguaranteed` は定数を転記して空白にし、警告を出します。
- `UDT062`（MF）：`CHARSET"EBCDIC"` での制御定数のエスケープシーケンスがどの文字になるか。ページは ASCII でのコードを示し、ほかの文字集合には触れていません（8kfo6_Dgq24rHRNIhKKfRg）（[根拠](../evidence/micro-focus.md#mf-control-literals)）。
- `UDT064`（MF）：ネイティブ COBOL に 8 進定数 `o"52"` があるか。マネージ COBOL のページにだけあり（Nskd_n6eAYpo1iRdMHiGag、GUID-B2EFD991）、数字定数のページにはありません（HRLHLHCLANU014F002）（[根拠](../evidence/micro-focus.md#mf-octal-literals)）。
  - どちらも、値が記録されていないため、どのレベルでもプログラムの実行前に拒否します。`o"52"` の数は `h"2a"` です。
- `UDT065`（MF）：オブジェクトごと、または呼び出しごとに別のコピーがある場所で、項目の `STATIC` が全体で 1 つの項目にするかどうか（[証拠](../evidence/micro-focus.md#mf-static-in-copies)）。マニュアルで `STATIC` があるのは、`CLASS-ID` のすぐ下のデータだけです。
  - 場所：`OBJECT` の `OBJECT-STORAGE SECTION` と、`OOCTRL(+W)` のときのその `WORKING-STORAGE`（HRLHLHPDF305）。プログラムやメソッドの `LOCAL-STORAGE SECTION` と、`OOCTRL(+W)` のときのメソッドの `WORKING-STORAGE`（HRLHLHPDF306）。`INITIAL` のあるプログラムと、それに含まれるプログラムの `WORKING-STORAGE`（HRLHLHPDFX02）。
  - 既定では、何も実行する前にその項目の位置で拒否します。`measured` は MF に実測できる情報源がないので拒否します。
  - `unguaranteed` では、この語がないときと同じく、オブジェクトごと、呼び出しごとのコピーのままになり、警告を出します。
  - 代わりに何を書くか：[使い方](using/methods.md#項目の-static)。
- `UDT066`（MF）：通貨文字列に複数バイトの文字（UTF-8 の `€` など）がある項目の長さ。文字列は “the number of characters” を加えますが（HRLHLHPDF40G）、それがバイト数かを述べるページはありません。`unguaranteed` はバイトで数えます。長さを必要とする箇所は実行前に拒否します：集団の中でその後にある項目、表、`REDEFINES`、`RENAMES`、ファイルのレコード、`LENGTH OF`、そして `JSON GENERATE`、`XML GENERATE`、`INITIALIZE` 以外でのその集団の使用です（[根拠](../evidence/micro-focus.md#mf-currency-string)）。
- `UDT067`（MF）：`PICTURE SYMBOL` がなく、ソースのエンコーディングで複数バイトになる通貨記号。ページは “a single character” を求めていますが（HRLHLHPDF205）、それが 1 バイトかは述べていません。実行前に拒否します（[根拠](../evidence/micro-focus.md#mf-currency-string)）。
- `UDT068`（MF）：`COMP`、`COMP-5`、`COMP-X` の項目の値が、バイトでは表せて `PICTURE` では表せないとき、たとえば `PIC S9(4) COMP-5` の 20000 が、`NUMERIC` かどうか。ページはこれらの項目にこの検査を認めていますが、そのときの結果は述べていません（HRLHLHPDF60H）。既定では、プログラムがそこに来たときに拒否します。`unguaranteed` は数字として扱います（[証拠](../evidence/micro-focus.md#mf-numeric-class-of-binary)）。
- `UDT070`（MF）：`B-AND`、`B-OR`、`B-XOR`、`B-EXOR` のブール作用対象の長さが異なるときの結果。`COMPUTE` のページが述べるのは結果の長さだけです（HRLHLHPDF809）（[証拠](../evidence/micro-focus.md#mf-boolean-expressions)）。
  - 長さが実行時にしか分からない作用対象は、長さの異なるものとして扱います。argument-2 が項目の `BOOLEAN-OF-INTEGER` がその例です。
  - 既定ではプログラムの実行前に拒否します。MF には測定してよい対象がないので、`measured` も拒否します。
  - `unguaranteed` は、ISO/IEC 1989 と同じく（2001 年の FCD の 127 ページ、2010 年の FCD の 141 ページ）短い作用対象の右を 0 で埋め、警告を出します。
- `UDT071`（MF）：`BOOLEAN-OF-INTEGER` の argument-1 が 0 でもよいか。ページは argument-1 を "a positive integer"、argument-2 を "a positive nonzero integer" としています（HRLHLHPDF910）（[証拠](../evidence/micro-focus.md#mf-boolean-expressions)）。
  - 既定では拒否します。定数はプログラムの実行前に、項目は値が 0 のときに拒否します。MF には測定してよい対象がないので、`measured` も拒否します。
  - `unguaranteed` はすべての桁を 0 とし、警告を出します。
- `UDT072`（ISO:1985）：PICTURE に `S` のある項目が `BLANK WHEN ZERO` を持てるか。X3.23-1985 の VI-22 は `S` に触れていません。ISO/IEC FCD 1989:2001 の 829 ページは、この規格がそれを定めていなかったと述べ、以後は禁じています（[証拠](../evidence/README.md#blank-when-zero-with-sign)）。
  - 記録された値がないので、どの段階でもプログラムの実行前に拒否します。[代わりの書き方](using/numbers.md#符号や-usage-のある-blank-when-zero)。
- `UDT073`（MF）：`CONSTANT` のある項目の `ADDRESS OF` を設定できるか。`SET ADDRESS OF` でも、`GETMAIN SET(ADDRESS OF L)` のような `EXEC CICS` のコマンドでも、`CBL_ALLOC_MEM` でも同じです。ページは "an operand that the statement could modify" を禁じていますが（bfc1742953038379）、これがそれに当たるかは述べていません（[証拠](../evidence/micro-focus.md#mf-constant-address-redefines-01)）。
  - 既定ではプログラムの実行前に拒否します。`unguaranteed` ではアドレスを設定し、警告を出します。[書き換え方](using/data-descriptions.md)。
- `UDT074`（MF）：`LINKAGE SECTION` のレベル 01 または 77 の `REDEFINES` とその対象の間に、別のレコードを置けるか。間に "define new character positions" の記述項を置くことは禁じられていますが（HRLHLHPDF40K）、この節のレコードには記憶域が割り当てられません（[証拠](../evidence/micro-focus.md#mf-constant-address-redefines-01)）。
  - 既定ではプログラムの実行前に拒否します。`unguaranteed` では再定義を対象の上に置き、警告を出します。[書き換え方](using/data-descriptions.md)。
- `UDT075`（MF）：`USAGE` が `CONSTANT` のある集団の `TYPEDEF` である項目は定数か。ページは型の構造を与えると述べ、型自身の句には触れていません（HRLHLHPDF40Q）（[証拠](../evidence/micro-focus.md#mf-constant-address-redefines-01)）。
  - 文がその項目を変えるとき、既定ではプログラムの実行前に拒否します。`unguaranteed` では変更し、警告を出します。[書き換え方](using/data-descriptions.md)。
- `UDT076`（ISO 2002 以降、Hitachi）：`PIC 99, .` のように、`PICTURE` の最後のコンマや終止符と記述項の終止符の間に空白があるとき、その記号が文字列に含まれるか。ISO/IEC FCD 1989:2001 には両方があります。終止符は "immediately" 続く（13.16.38 の規則 8、321 ページ）、"one or more spaces may precede"（変更一覧の 101、837 ページ）（[証拠](../evidence/README.md#picture-space-before-period)）。
  - 既定ではプログラムの実行前に拒否します。`unguaranteed` は記号を文字列に含め、警告を出します。測定してよい対象がないので、`measured` も拒否します。
  - `PIC X(3), .` のように、記号を含めると文字列が正しくないときは読み方が 1 つなので、動きます。[代わりの書き方](using/other-results.md#picture-の後のコンマ)。
- `UDT077`（MF）：入れ子のプログラムがレベル 78 の定数を使用より後で記述し、外側のプログラムに同じ名前の `GLOBAL` の定数があるとき、その名前はどちらを指すか。定数名は "can only be used after it has been described"（HRLHLHCLANU014F005）で、これは外側のものを支持します。名前の有効範囲では自分のものが先ですが、そのページは定数名を挙げていません（HRLHLHCLANU909）（[証拠](../evidence/micro-focus.md#mf-constant-address-redefines-01)）。
  - 既定ではプログラムの実行前に拒否します。`PICTURE`、`VALUE`、`OCCURS`、条件名、別のレベル 78 のどこでも同じです。`unguaranteed` では外側のものを取り、警告を出します。[書き換え方](using/data-descriptions.md)。
- `UDT078`（MF）：IBM メインフレームの指令か方言（`VSC2`、`OSVS`、`DOSVS`、`COBOL370`、`ENTCOBOL`、`MVS`、`OS390`）が有効で、`DISPSIGN` が符号を定めないとき、`DISPLAY` が符号付きの `COMP-3` をどう表示するか。ベンダーの KB 2315 は、メインフレームの方言の指令では符号が "is no longer displayed" と言い、負の数の表示は述べていません。マニュアルでは独立した符号です（HRLHLHPDF80D）（[証拠](../evidence/micro-focus.md#mf-display-signs)）。
  - 既定ではプログラムの実行の前に拒否します。`unguaranteed` は `DISPSIGN"COMPAT"` の形で表示し（-12 は `01K`）、警告を出します。`SIGN"ASCII"` ではその形は `UDI076` なので拒否します。[対処](using/numbers.md#メインフレームの指令と-comp-3)。
- `UNC020`（MF）：DBCS 定数（`DBCS` のもとの `G"..."`、`N"..."`）または NCHAR 定数（`NCHAR` のもとの `N"..."`、およびレベル 15 までの DBCS 文字だけの引用符付き定数）に対して `FUNCTION LENGTH` が返す値。どのレベルでも `LENGTH` の Returned Values が挙げるのは "alphanumeric literal" と "national literal" だけなので（HRLHLHPDF70O、lhpdf70o.htm）、これを決めるページはありません（[証拠](evidence/README.md#length-nchar-t0443)）。
  - 既定では拒否します。`unguaranteed` は同じ字類の項目と同じく文字数を数え、警告を出します。`measured` は MF に実測できる情報源がないので拒否します。テスト `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`。
- `UMQ001`：IBM MQ の開発者向けキュー・マネージャーは認められた測定元ですが、まだ何も測っていないので、`measured` でも拒否します。
- `UTP001` から `UTP005`（日立 OpenTP1）：3000-3-D55-A0 のページがプログラムに求め、反したときのステータスコードを示していない規則。受け入れるレベルはありません。OpenTP1 には許可された測定元がなく、記録された選択もないためです。呼び出しは、その何かを実行する前に拒否します。
  - `UTP001`：呼び出しの前に成功した `CBLDCRPC('OPEN    ')` がない（PCBL0124）。失敗した `OPEN` は呼び出したものと数えるので、呼び出していないときの `CALL`、`CBLDCLOG`、`CBLDCJNL` のコードは当てはまりません。`UTP002`：`CBLDCRPC('CLOSE   ')` の後の呼び出し（PCBL0115）。`UTP003`：トランザクション属性のない `CBLDCTRN`（PCBL0139）。`UTP004`：パラメタの数の違い。これを述べたページはありません。`UTP005`：ページのデータ名より短いパラメタ（PCBL0027）。
  - 調査記録は [evidence](evidence/README.md#hitachi-opentp1-points) にあります。テスト：`points_no_page_settles_are_refused_at_every_level_utp001_to_utp005_pcbl0124_pcbl0115_pcbl0139_pcbl0140_pcbl0142_pcbl0027_pcbl0114`（`apps/cobaltite-cli/tests/opentp1.rs`）。
- `UTP006` から `UTP011`（日立 OpenTP1。`UTP007` は MHP のサービス関数での CBLDCTRN にも当たります。PROG0112）：3000-3-D55-A0 のページが SPP（PCBL0030）か MHP（PCBL0031）のサービスプログラムに禁じているか、述べていないこと。同じ理由で、受け入れるレベルはありません。データ領域のない MHP のサービスプログラムにも、同じ点が当たります（PCBL0031）。
  - `UTP006`：実行単位を終わらせる文。その後の動作は保証されません。`UTP007`：メインプログラムだけが呼び出せる OpenTP1 のプログラム。`UTP008`：四つのデータ領域と異なるパラメタ。XATMI のサービスプログラムでは、あらゆるパラメタ（PCBL0176）。実行の開始前に拒否します。`UTP009`：長さを超えたデータ領域の使用と、応答がないときの応答の領域の使用。`UTP010`：プログラムが設定する前の応答の領域。いずれも PCBL0030。
  - `UTP011`：サービスプログラムから戻るとき（PCBL0030）、または `CBLDCRSV('MAINLOOP')` を呼び出すとき（PCBL0129）に、まだ終わっていないトランザクション。
  - 調査記録は [evidence](evidence/README.md#hitachi-opentp1-spp-points) にあります。テスト：`points_of_service_programs_are_refused_at_every_level_utp006_to_utp011_pcbl0030_pcbl0129`（`apps/cobaltite-cli/tests/opentp1.rs`）と `points_of_mcf_are_refused_at_every_level_utp001_utp004_utp005_utp006_utp007_utp008_utp030_utp031_pcbl0031_pcbl0077_pcbl0078_pcbl0081_pcbl0082_pcbl0096_pcbl0097`（`apps/cobaltite-cli/tests/mcf/mod.rs`）。
- `UTP012` から `UTP023`（日立 OpenTP1。`UTP014` と `UTP016` はページで決着したので廃止）：`CBLDCDAM` と `CBLDCTAM` のページ（3000-3-D55-A0）と手引（3000-3-D51-A0）が、DAM ファイルと TAM テーブルについて述べていないこと。受け入れられるのは `unguaranteed` での `UTP018` だけです。ほかはどのレベルでも、呼び出しの何かを実行する前に拒否します。
  - `UTP018`：ハッシュ形式のテーブルの先頭と次のレコードの順序。ハッシュの順序です。`unguaranteed` はキーの順序（`key-order`）を使い、警告を出します。テーブル全体をたどるプログラムは、OpenTP1 と同じく各レコードを一度ずつ得ますが、順序は異なります。
  - DAM：`UTP012` は、ファイル名が記述子のファイルの名前でないとき。`UTP015` は、`dam_update_block` に数えるブロック。DEFI0104 の読み方によって結果が変わるときだけです。`UTP017` は、別のブランチが変更してコミットしていないブロックの、排他なしの READ。
  - TAM：`UTP017` は、別のトランザクションが追加または削除したレコードのあるテーブルの検索にも当たります。`UTP019` は、別の種類のテーブルの要求コード。`UTP020` は、同じトランザクションで削除したあとの、満杯のテーブルへの追加。`UTP021` は、トランザクション中の非応答型 RPC。`UTP023` は、X"80" 以上のバイトのあるキー。符号付きと符号なしのバイトで見つかるレコードが違うときだけです。
  - 両方：`UTP013` は、ページが許さず、ステータスコードもない値。`UTP022` は、ルート以外のブランチの `U-ROLL` のあとのアクセス。
  - 調査記録は [evidence](evidence/README.md#hitachi-opentp1-file-points) にあります。テスト：`points_of_dam_and_tam_are_refused_at_every_level_utp012_to_utp023_pcbl0043_pcbl0044_pcbl0046_pcbl0134_pcbl0137_prog0151_prog0156` と `order_of_a_hash_table_utp018_pcbl0134_prog0153`（`apps/cobaltite-cli/tests/opentp1.rs`）。
- `UTP024` から `UTP029` と、`UTP032`、`UTP033`（日立 OpenTP1）：XATMI と TX のページ（3000-3-D55-A0）と手引（3000-3-D51-A0）が、ステータスを示さずに禁じているか、定めていないこと。受け入れられるのは `unguaranteed` での `UTP032` だけです。実行は、呼び出しの何かを実行する前に止まります。`UTP029` だけは、サービスプログラムがあれば、そのあとです。型は応答が来るまでわからないためです。
  - TX：`UTP024` は、一つのプロセスでの `CBLDCTRN` と TX。`UTP025` は、トランザクション中か MHP の中での `TXOPEN`。`UTP032` は、MHP の中の、トランザクションの外での `TXBEGIN` で、表 4-2 は許し、`TXBEGIN` のページは禁じています。`unguaranteed` は、これとそのトランザクションの中の TX の呼び出しを、SPP と同じように警告付きで実行します（`as-in-spp`）。`UTP033` は、ほかのブランチのためにロールバックしかできなくなったトランザクションの、ブランチでの `TXINFORM`。
  - XATMI：`UTP026` は、`LEN` が 0 の X_OCTET のレコード。`void` のサービスへのものを除きます。`UTP027` は、`CBLDCRPC` が呼んだサービスプログラムでの `TPSVCSTART` と `TPRETURN`。`UTP028` は、サービスプログラムが呼んだプログラムでの `TPRETURN` と、そのあとの、サービスプログラムの終わり以外のすべての処理。`UTP029` は、`TPNOCHANGE` で、応答が別の型で、データがないか `TPFAIL` のとき。
  - 検索の記録は[証拠](evidence/README.md#hitachi-opentp1-xatmi-points)にあります。テスト：`points_of_xatmi_and_tx_are_refused_at_every_level_utp024_to_utp029_utp033_pcbl0163_pcbl0168_pcbl0174_pcbl0176_pcbl0215_prog0192_prog0197` (`apps/cobaltite-cli/tests/xopen/mod.rs`)。
- `UTP034`（日立 OpenTP1）：MHP のサービスプログラムが呼んだ SPP、またはその SPP が呼んだ SPP のサービスプログラムで、トランザクションを開始するかロールバックさせる呼び出し：`CBLDCTRN` の `BEGIN` と `U-ROLL`、`TXBEGIN`、`TXROLLBACK`。手引は、MHP が呼ぶ SPP ではトランザクション制御の呼び出しを使えないとし（PROG0059、PROG0112）、各呼び出しのページはどの SPP でも許しています（PCBL0139、PCBL0145、PCBL0163、PCBL0180、PCBL0185）。その SPP がさらに呼ぶ SPP にも手引の規則が当てはまるかは、どのページにもありません。MHP のメインプログラムが呼ぶ SPP は対象外です。メインプログラムは自分でトランザクションを開始でき（PROG0112）、そこではこれらの呼び出しを実行します。既定では呼び出しの何も実行しません。`unguaranteed` は、どの SPP とも同じように警告付きで実行します（`as-in-spp`）。
  - どの SPP でもステータスのある呼び出しは、それを返します。ブランチでの `U-COMMIT`（00905）などです。`INFO` と `TXINFORM` は何も制御せず、実行します。
  - 検索の記録は[証拠](evidence/README.md#hitachi-opentp1-xatmi-points)にあります。テスト：`transaction_control_in_an_spp_below_an_mhp_utp034_pcbl0139_pcbl0145_pcbl0163_pcbl0180_pcbl0185_prog0059_prog0112`（`apps/cobaltite-cli/tests/mcf/mod.rs`）。
- `UTP030` と `UTP031`（日立 OpenTP1）：TP1/NET/TCP/IP の `CBLDCMCF` のページ（3000-3-D55-A0 の PCBL0077、PCBL0078、PCBL0081、PCBL0082、PCBL0096、PCBL0097。3000-3-D70-50）がプログラムに定め、破ったときのステータスコードを示さないこと：`OPEN`、`MAINLOOP`、`CLOSE` の呼び出し順（`UTP030`）、`CLOSE` と `COMMIT` のデータ名 C、`TEMPGET` と `TEMPPUT` のデータ名 M7、RECEIVE、SEND、REPLY、TEMPGET、TEMPPUT のページが空白か 0 を求めるほかのデータ名（`UTP031`）。受け入れるレベルはありません。呼び出しの何かも実行しません。
  - 検索の記録は[証拠](evidence/README.md#hitachi-opentp1-mcf-points)にあります。テスト：`points_of_mcf_are_refused_at_every_level_utp001_utp004_utp005_utp006_utp007_utp008_utp030_utp031_pcbl0031_pcbl0077_pcbl0078_pcbl0081_pcbl0082_pcbl0096_pcbl0097`（`apps/cobaltite-cli/tests/mcf/mod.rs`）。
- `UNC019`（MF 2.1 から 2.3 と 17 以下のレベル）：DBCS 項目のレベル 88 を、後の `$SET DBSPACE` か `NODBSPACE` によってその記述項と設定が違う文で使う場合。後の `$SET` の指令はその後にコンパイルされるものに効きます（HHBUCHCOMP08）が、レベル 88 の値の DBCS 空白が記述項のものか文のものかを述べたページはありません。
  - 既定では、条件でも `SET ... TO TRUE` でも、何も実行せずに拒否します。`unguaranteed` は文の DBCS 空白を使い、警告を出します。`measured` は MF に測定元がないので拒否します。
  - 条件変数への `USE FOR DEBUGGING`（そのような条件名が参照します）は項目を表示するだけで、この点には当たりません。
  - 探した記録は[証拠](evidence/micro-focus.md#dbspace-level-88)にあります。
- `UOO001` から `UOO133`（`UOO061`、`UOO121`、`UOO122` は廃止し、理由は `objects.toml` にあります）：Micro Focus のネイティブ OO クラス・ライブラリで、リファレンス（Server Express 2.0 と 4.0 SP2）と Personal COBOL for Windows 1.1 のクラス・ライブラリ・ソースが書いていない、または結果を未定義とする箇所。どの点にも値は記録されていないので、どのレベルでも拒否します。元の拒否文が先に、登録簿が加える文は括弧内に続きます。インタープリターとコンパイル済みプログラムは、実行単位の文字セットと同じく、実行単位の最初のプログラムのポリシーで判定します。`UOO012` は例外です。クラス拡張を中間表現に変換する時点、つまり実行単位ができる前に拒否するので、そのクラス自身のソースのポリシーを使います。1 回の実行やコンパイルのソースはすべて同じ規則を使うので、ポリシーは同じです。
- `UOO134`（MF）：ファイルが開いているオブジェクトの `"copy"`、`"basicCopy"`、コレクションの `"deepCopy"`。実行がそこに来たとき、コピーを作る前に拒否します。`unguaranteed` では、コピーのファイルは閉じています。対処は[オブジェクトのファイル](using/other-results.md#files-of-objects)、検索の記録は[証拠](../evidence/README.md#mf-copy-of-object-with-open-file)にあります。ケースは FILES-1548 と FILES-1549 です。
- `URR035`：Micro Focus のバイト順、つまり機械のバイト順（HRLHLHCLANU944）。`unguaranteed` はリトル・エンディアン、つまり x86 と x86-64 の順（Object COBOL 4.1 の `prenvi`、wsr1742952511382）を取ります。`MF-run.toml` はそのような機械を仮定します。
- `URR020`：`MF-run.toml` に値のない実行時規則で、調べたどのマニュアルも述べていません（HRLHLHCLANU020）。`unguaranteed` は登録簿に書いた `GC-run.toml` の値を取ります。`URR014` と `URR015` は廃止しました。オープンモードに対する宣言がどのファイルのためのものか（VII-51）と、入れ子のプログラムの宣言を探す順序（X-34）は X3.23-1985 が定めています。
- `URR040`：cobc 3.2 の `-std=acu` と `-std=rm` での `run.accept` で、プローブでは測れませんでした。`unguaranteed` は `-std=default` の動作を取ります。`cobc` で測れば規則になります。
- `URR041`、`URR042`：RM/COBOL の `run.arithmetic` と `run.program-names` で、マニュアルが定めていません（LRM p. 201、UG p. 448；UG p. 240）。選択を記録していないので、どのレベルも受け入れません。
- `URR043`、`URR044`：COBOL 3.2（`MF:COBOL-3.2`）のランタイム構成ファイルで、その 14 個のチューナブルは System Reference Vol 2（B2433-90046）第 26 章 p. 19 にあります。どちらも選択を記録していないので、どのレベルも受け入れません。実行は開始時に拒否され、何も実行されません。
  - `URR043`：そのページが読み方を述べていない行：3.2 のチューナブルでない名前（後のレベルのチューナーを含む）、コメント以外の 80 文字を超える行、行末を含めて 80 文字を超えるコメント、0 で始まる数値。
  - `URR044`：`command_line_linkage=FALSE`（p. 19、User Guide p. 18 の Passing the Command Line）と `long_filenames=FALSE`（p. 19、Vol 1 p. 59 は状態コードを挙げません）で、ページがその効果を述べていません。`isam_open_key_check=TRUE` と `same_proc_excl_detection=TRUE` は 3.2 のマニュアルで決まるので点ではありません（[execution](dialects/compatibility/execution.md#tunables-of-cobol-3-2) を参照）。
  - 検索の記録は [evidence](evidence/README.md#mf-3-2-tunables) にあります。
- `URR045` から `URR050`：後のレベル（Enterprise Developer 11.0）のランタイム構成ファイルのチューナーで、既定値だけを受け入れます。ページは他の値の目的を述べていますが、そのとき実行がどうなるかを述べていないためです。どれも選択を記録していないので、どのレベルも受け入れません。実行は始まるときに拒否され、何も実行しません。
  - `URR045`：プラットフォームの既定値以外の `command_line_linkage`。リンクされた実行可能ファイルでだけ働きます（HRRTRHRTCF05）。
  - `URR046`：`entry_point_mapper=TRUE`。マップする名前がどこから来るかをページが述べていません（HRRTRHRTCF1E）。
  - `URR047`：`error_on_duplicate_entry_point=TRUE`。RTS 119 はプログラムのロード時に起きますが、実行中のいつロードされるかをどのページも述べていません（HRRTRHRTCF1T）。
  - `URR048`：`intra_process_record_locking=FALSE`。プロセス内で 2 回開いたファイルの共有とロックをオペレーティング システムに任せます（HRRTRHRTCF0S）。
  - `URR049`：`strict_file_locking=FALSE`。戻される以前のロックと共有が述べられていません（GUID-0DC41FD2）。
  - `URR050`：NUL の `filename_quote_char`。`\0` は `filename_escape_char` の既定値としてだけ出てきます（HRRTRHRTCF11、HRRTRHRTCF12）。
  - 検索の記録は [evidence](evidence/README.md#mf-cobconfig-defaults) にあります。
  - テスト：`cobaltite-runtime` の `tunables_of_cobol_3_2_bb243390046_15153_19` と `cobaltite-interp` の `tunables_of_cobol_3_2_when_run_bb243390046_15153_19`。
- `URR051` から `URR053`：既定値だけを受け入れる、後のレベルのチューナーをさらに 3 つ。ページは他の値の目的を述べていますが、ここでの実行（ページが述べるどの実行でもない）が何を得るかは述べていません。どれも選択を記録していないので、どのレベルも受け入れません。実行は開始時に拒否され、何も実行しません。
  - `URR051`：`arguments_are_initial=TRUE`。ページはトリガー（`run`、`cobrun`）による実行と実行可能ファイルによる実行の引数を述べていますが、ここでの実行はどちらでもありません（HRRTRHRTCF0P、Server Express 4.0 SP2 の cyconf）。
  - `URR052`、`URR053`：`screen_cols` と `screen_lines`、どの値でも。ここでの画面は端末のもの、または入力の記述のもので、ページは 0 が何か、コンソールがその大きさを取れないときどうなるかを述べていません（HRRTRHRTCF0F、HRRTRHRTCF0G）。
  - `acu_library=TRUE` と `ansi_input_mode=TRUE` は点ではありません。ページが TRUE の働き（ACUCOBOL-GT のライブラリ aculibs、Windows の ANSI 文字セットでのキー入力）を述べており、それがここでは未実装なので、未実装として拒否します（GUID-DD639017、HRRTRHRTCF03）。
  - テスト：`cobaltite-runtime` の `points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11` と `cobaltite-interp` の `tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11`、既定のレベルと `unguaranteed` で。
- `URR054`、`URR055`：キーがプログラムのキーと合わない索引ファイルで、`OPEN` がキーを検査しない場合。ページは検査したときの結果（39）と、そのようなキーを指定する入出力が何を得るかを述べ、それ以外は述べていません。どちらも選択を記録していないので、どのレベルも受け入れません。キーの記録がなく、レコードがプログラムと矛盾しないファイルは 00 になります。キーが違うことをファイルから知ることができないためです。
  - `URR054`：COBOL 3.2 のプログラムで、`isam_open_key_check=FALSE`（既定値）（System Reference Vol 2 第 26 章 p. 19、B2433-90046、Language Reference pp. 58、80、85）。レベル 10 だけの場合と、後のレベルが読んだ構成の場合は普通の拒否のままで、製品の指定を求めるか、チューナーが読まれなかったことを述べます。
  - `URR055`：指令 `NOKEYCHECK`（HRCDRHCDIR3Z）。`run`、コンパイルしたプログラム、Java で同じです。キーの記録があるファイルでは、プログラムのレコードキーがファイルのレコードキーでないとき、それを指定せずに使う最初の文で拒否します。SORT と MERGE の `USING` も同じです。記録がないファイルでは、レコードがキーと矛盾するとき `OPEN` で拒否します。
  - テスト：`cobaltite-interp` の `isam_open_key_check_of_cobol_3_2_language_reference_58_80_85`（micro_focus_3_2_files）、`key_check_hrcdrhcdir3z` と `key_check_sort_using_hrcdrhcdir3z`（mf_run_time_directives）、`cobaltite-cli` の `sort_using_a_file_with_unchecked_keys_is_not_supported`（compile）、既定のレベルと `unguaranteed` で。
- `URR059`（MF）：Net Express 4.0 と Server Express 4.0 SP1 から 6.0 まで、`ODOSLIDE` のもとで、`OCCURS DEPENDING ON` を持つか下位に含む項目の `INITIALIZE`。HRLHLHPDF90B の構文規則はこのような項目を禁止し、一般規則はいくつの反復を設定するかを述べています。7.0 の変更点は、以前はコンパイルできて予期しない結果になったと述べるだけで、その結果は述べていません。既定では、何も実行する前に拒否します。`unguaranteed` は、その項目への `MOVE` と同じ数の反復を設定します。調査は [evidence](../evidence/micro-focus.md#mf-noodoslide-initialize)、影響を受けるプログラムは[手引き](using/initialize-depending.md)にあります。テスト：`cobaltite-cli` の `initialize_of_a_variable_group_as_the_guide_tells_hrlhlhpdf90b_lrpdf9` と `table_cases`。既定のレベルと `unguaranteed` で、`run`、コンパイルしたプログラム、Java を調べます。
- `URR060`（Micro Focus、IBM、COBOL 85）：反復の回数が `OCCURS` の最初の数より小さい間に、`OCCURS DEPENDING ON` のある集団項目または表全体を使うこと。IBM は動作を未定義とし、Micro Focus と X3.23-1985 は値が範囲内でなければならないと述べるだけです。既定では、それを使う文で拒否します。`unguaranteed` は回数をそのまま使い、警告を出します。次のものはこの点ではありません：Micro Focus の `1 TO` で 0（使える）、エラーを定めている RM/COBOL、0 より小さいか `OCCURS` の 2 番目の数より大きい回数（どのレベルでも実行が終わる）、反復がないときの添字 `ALL`（同じく終わる）。調査は [evidence](../evidence/README.md#occurs-count)、影響を受けるプログラムは[手引き](using/occurs-count.md)にあります。テスト：`cobaltite-cli` の `numbers_of_occurrences_as_the_guide_tells_hrlhlhpdf40f` と `table_cases`。既定のレベルと `unguaranteed` で、`run`、コンパイルしたプログラム、Java を調べます。
- `URR061`：1 つの作用対象を読み、それと記憶域を共有する別の作用対象を変える文。IBM のみ、どちらも変えない `INSPECT TALLYING` の被検査項目が `BEFORE` または `AFTER` の後ろのテキスト（identifier-4）と記憶域を共有する場合も対象です（Enterprise COBOL 6.4 Language Reference の 387 ページ）。Micro Focus（HRLHLHDPF60RU031）と IBM（Enterprise COBOL 6.4 Language Reference の 326、327 ページ）は、結果は定義されないとしています。デフォルトでは、文が何かを変える前に、実際にバイトを共有するときだけ拒否します。プログラムがパラメータまたはアドレスで受け取り直した自分の項目も同じです。前の受取り側が番号を決める受取り側（`MOVE X TO I T(I)`）と、種類の違う複数の項目への `MOVE` で `CALL` やアドレスによって送出し側と重なる受取り側（`MOVE P TO M G`）は、その番になったときに調べます。`unguaranteed` は文の手順を順に行います。種類の違う複数の項目への `MOVE` で、その 1 つが送出し側を変えるときは、文の実行前の内容をすべてに送ります。続く文と、代わりに何を書くか：[記憶域を共有する作用対象](using/overlapping-operands.md)。検索の記録は[証拠](../evidence/micro-focus.md#overlapping-operands)にあります。IBM のページ（327 ページ）は `ACCEPT`、`JSON`、`XML` の文も挙げていますが、これらはまだ検査しません。
  - テスト：`cobaltite-cli` の `arithmetic_cases`、`file_cases`、`call_cases`、`shared_storage_cases` のうち `URR061` を名指す行。それぞれデフォルトと `unguaranteed` で、`run`、コンパイルしたプログラム、Java で実行します。
- `URR068`：項目の一部をその項目自身へ `STRING` し、移る文字が区切り文字を覆うか、区切り文字を作る場合。移す前に区切り文字を探すのかを示すページはありません（HRLHLHPDFC07）。その項目の番が来たときに拒否します。`unguaranteed` は移す前に探します。検索の記録は[証拠](../evidence/micro-focus.md#string-delimiter-in-itself)にあります。テスト：`arithmetic_cases` の NUM-496 と NUM-497。
- `URR065`（MF）：文が修飾していない、集団の中の項目について `EXHIBIT NAMED` が示す名前。ページには “including any qualifiers” とだけあり（HRLHLHPDF906）、図は修飾語が 1 つの名前についてすべての集団を示しています（urd1742952287901）。`unguaranteed` はすべての集団を示します（[根拠](../evidence/micro-focus.md#mf-exhibit)）。
- `URR066`（MF）：添字のある項目について `EXHIBIT NAMED` が示す名前が、書かれたとおりか添字の値か。また項目の一部の名前。ページには “including any qualifiers and subscripts” とだけあります（HRLHLHPDF906）。どのレベルも受け入れません（[根拠](../evidence/micro-focus.md#mf-exhibit)）。
- `URR067`（MF）：プログラムの `CANCEL` の前、または `INITIAL` プログラムの前回の呼び出しで実行された `EXHIBIT CHANGED` が、その後に何と比較するか。実行はその文で終わります。`unguaranteed` は最後に示した値を保ちます（[根拠](../evidence/micro-focus.md#mf-exhibit)）。
- `URR069`（MF）：`DEPENDING ON` の後の項目が中にある、`OCCURS UNBOUNDED` のある集団項目の全体を文が変えること。HRLHLHPDF40F はこのような受取り側を最大の長さとしますが、上限のない集団項目にはそれがありません。既定では、何も実行する前に拒否します。`unguaranteed` は文の前の回数で長さを決め、警告を出します。IBM と同じです（Enterprise COBOL 6.5 Language Reference、p. 210）。次のものはこの点ではありません：長さを述べている IBM、記憶域の後ろまで書くためどのレベルでも拒否する GnuCOBOL。調査は [evidence](../evidence/README.md#mf-unbounded-receiver)、影響を受けるプログラムは[手引き](using/occurs-unbounded.md)にあります。テスト：`cobaltite-cli` の `unbounded_tables_as_the_guide_tells_hrlhlhpdf40f` と `table_cases`。既定のレベルと `unguaranteed` で、`run`、コンパイルしたプログラム、Java を調べます。
- `URR070`（HI）：Hitachi COBOL2002 の `DISPLAY` が数をどう表示するか。符号のない数も含みます。規格は変換を実装者に任せ（ISO/IEC FCD 1989:2001、442 ページ）、例のあるページは符号のない項目の前にも符号を示しています（3021-3-602-50、674 ページ、3021-3-605-60、107 ページ）。既定では、項目、`RETURN-CODE`、関数、`LENGTH OF`、数字定数を、何も実行する前に拒否します。文字、集団項目、編集項目は拒否しません。`unguaranteed` は数字を表示し、符号付きの項目では前に、`SIGN TRAILING SEPARATE` では後ろに符号を付け、警告を出します。Java の表示も同じです。符号や小数のある定数はどのレベルでも拒否します。調査記録は [evidence](../evidence/README.md#hitachi-data-in-files)。
- `URR071`（HI）：Hitachi COBOL2002 の算術文で、負の結果が切り捨てられてゼロになるとき、負号が残るかどうか。たとえば B = 0 のときの `COMPUTE A = B - 0.1` です。マニュアルはこれを -0 とし、演算結果が必ず -0 になるとは限らないと付け加えています（3021-3-602-50、838 ページ）。`MOVE` では確定しています。数としてはゼロは同じなので、問い合わせるのは、集団項目、`REDEFINES`、ファイルなどでバイトを見るところだけで、実行はそこで止まります。`unguaranteed` は符号を残し、警告を出します。`-MinusZero` でコンパイルするプログラムには符号がありません。規則ファイルに `run.sign-of-zero = "dropped"` と書いてください。調査記録は [evidence](../evidence/README.md#hitachi-the-sign-of-a-result-cut-to-zero)。
- `USC003` から `USC046` と、`USC048` から `USC054`：Micro Focus の画面（`USC025` は廃止：`DISPLAY WINDOW` のどの句もその場所に届かないため）。`USC051` から `USC054`（下）を除き、どれにも測定元も記録された選択もないので、どのレベルでも拒否します。拒否は元の文にコードを加えます。一覧の GnuCOBOL の行は代わりに測りました（次の項目）。`USC026`（`BACK` と `FORE`）は点ではありません。どのマニュアルにもない語だからです。
- `USC051`（MF）：画面節の集団項目の `BELL`、`ERASE`、`BLANK LINE`。それぞれのページは基本項目にだけ許し（HRLHLHPDF504、HRLHLHPDF50A、HRLHLHPDF505）、HRLHLHPDF501 は集団項目のどの句も中の項目に渡します（[根拠](../evidence/micro-focus.md#mf-screen-group-clauses)）。既定ではプログラムの実行前に拒否します。`unguaranteed` は集団項目そのものを表示するときに句を一度実行します。書き換え方：[利用ガイド](using/other-results.md#画面の集団項目の句)。
- `USC052`（MF）：画面節の集団項目の `SIGN`。同じく二つのページが合いません（HRLHLHPDF50R、HRLHLHPDF501）。既定ではプログラムの実行前に拒否します。`unguaranteed` は無視し、`S` のある項目には自分の `SIGN` が必要です。
- `USC053`（MF）：`PROMPT` があり途中まで入ったフィールドで、キーがカーソルを動かせる最後の場所。HRLHLHPDF50N では、カーソルはフィールドの終わりを越えられず、その終わりは "is marked by prompt characters" です。一方 BKCICIADISS043 の機能 10 は最後の文字と言います（[根拠](../evidence/micro-focus.md#mf-end-with-prompt-and-undo)）。既定では文字列の後ろ、最初のプロンプト文字のところで、実行は一度警告します（[利用ガイド](using/screens.md#キーでカーソルがどこへ行くか)）。`refuse` では、その場所を使う次のキーで実行が終わります。
- `USC054`（MF）：Undo の後のカーソルの場所。ページにあるのは、そのときのフィールドの内容だけです。既定ではフィールドまたは行に入ってきた場所で、警告を一度出します。`refuse` では、その場所を使う次のキーで実行が終わります。
- GnuCOBOL の 14 行（`USC001`、`USC002`、`USC006` から `USC014`、`USC027` から `USC029`）は cobc 3.2 で測りました（`tools/screens`、ケース `u01a` から `u28e`）。GnuCOBOL では測定がそのまま根拠なので、これらはレジストリの点ではなくルールです。
  - 測定どおりに実行：`BEFORE TIME` は `TIMEOUT` と同じく秒（`USC007`）、`UPDATE` と `SIZE`（`USC009`）、符号なし整数の `SECURE`・`NO ECHO`・`UPPER`・`LOWER`（`USC010`）、`BELL` のある項目ごとに 1 回、フィールドが 1 つの画面を ACCEPT するときそのフィールドは 2 回鳴る（`USC011`、`USC012`）、`ACCEPT` では `BLANK SCREEN` は消去し `BLANK LINE` と `ERASE` は何もしない（`USC014`）、数字の Backspace と Delete は末尾に 0 を入れる（`USC027`）、両端の Left と Right は反対の端へ回る（`USC028`、`USC029`）。
  - 測ったがまだ実行しないので拒否のまま：`ACCEPT OMITTED`（`USC006`）、`UPDATE` 付きの `BLANK WHEN ZERO`（`USC008`）、数字編集項目への入力（`USC013`）、空白を含む数字での Backspace と Delete（`USC027`）。`USC001` と `USC002` は、項目に前から数字がなかった場合だけ拒否のままです。その場合は測っていません。
  - テスト：`crates/cobaltite-interp/tests/screens_gnucobol.rs` の `measured_points_of_gnucobol_usc`。
- `UFI015` と `USC047`（MF）：ISO-2022-JP。その漢字は ESC $ B の後の ASCII のバイトです。`UFI015` は、ファイル名のマッピングの後もバイト X'2F' を持つ漢字（渥）が残る UNIX のファイル名で、UNIX はそのバイトを区切りとします。`USC047` は、ソースが ISO-2022-JP のときの画面のフィールドの ACCEPT です。どちらにも測定元も記録された選択もないので、どのレベルも拒否します。調査の記録は [evidence](evidence/README.md#iso-2022-jp-outside-cobsql-t0567) にあります。テスト：`cobaltite-runtime` の `mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1`（既定で）、`cobaltite-interp` の `run_time_names_assign_kanji_with_separator_byte_refused_bkfhfhnameu002` と `screen_keys_in_iso_2022_jp_refused_bkciciadiss008_guid_12d27cd2`（それぞれ既定と `unguaranteed` で）、`cobaltite-rules` の `file_points_are_refused_at_every_level_bkfhfhnameu002`。
- `UFI016` から `UFI018`（MF）：ファイル名のない `ASSIGN TO PRINTER` に `ASSIGN-PRINTER()` が与えるファイル名（HRCDRHCDIR1E）。`SELECT` の名前がそのまま使われますが、3 つの点はどのページにも書かれていません。既定ではどれも拒否し、何も実行しません。調査の記録は [evidence](evidence/README.md#mf-assign-printer-empty-t0604) にあります。
  - `UFI016`：`SELECT` の名前に小文字があるときの、ファイル名の大文字小文字。`unguaranteed` は `ASSIGN TO PRINTER` の後の語と同じに扱います。書かれたとおりで、`ASSIGN"EXTERNAL"` のときは大文字です。
  - `UFI017`：`ASSIGN"EXTERNAL"` のとき、ハイフンのある名前の全体が使われるか（HRCDRHCDIR1E）、最後のハイフンの後だけが使われるか（HRLHLHPDF209）。2 つのページはここで矛盾するため、どちらの読み方も登録せず、どの版でもどのレベルも拒否します。
  - `UFI018`：`PRINT-EXT`（HRCDRHCDIR58）の値にピリオド、フォルダーの区切り、コロン、空白があるとき、または名前が 255 バイトを超えるときのファイル名。登録できる読み方を示すページがないため、どのレベルも拒否します。
- `UFI019` から `UFI023`（MF）：UNIX で名前がプロセスを起動するファイル（BKFHFHNAMES012）と `ASSIGN TO PRINTER-1`。既定ではどれも拒否します。動作は [Micro Focus のパイプ](dialects/compatibility/execution.md#micro-focus-のパイプ)、調査の記録は [evidence](evidence/README.md#mf-pipes-t0640) にあります。
  - `UFI019`：ほかのモードでの `OPEN`。`>` は `OUTPUT` と `EXTEND`、`<` は `INPUT`、`|` は `I-O` だけです（BKFHFHNAMES013 から BKFHFHNAMES015）。登録できる状態を示すページがないため、どのレベルも拒否し、コマンドは起動しません。
  - `UFI020`：コマンドが 0 以外の終了コードで終わったときの `CLOSE`。コマンドはすでにすべてのレコードで実行されているので、プログラムをもう一度実行すると、もう一度渡ります。`unguaranteed` はコードを無視し、状態は 00 です。
  - `UFI021`：双方向パイプに書く `X"1A"` だけの行（BKFHFHNAMES015、HHFLCHNAME09）。`unguaranteed` はこれでコマンドの入力を終わらせます。
  - `UFI022`：双方向パイプでの `REWRITE`。どのレベルも拒否します。
  - `UFI023`：`ASSIGN-PRINTER()` または `ASSIGN-PRINTER"filename"` と、ファイル名のない `ASSIGN TO PRINTER-1`（HRCDRHCDIR1E は `PRINTER` についてだけ述べています）。何も実行しないうちに拒否します。`unguaranteed` は `PRINTER` のときと同じ名前を付けます。
- `UFI024`（MF）：COBOL 3.2、Object COBOL 4.1、レベル 10 以前で、1 つの実行単位の 2 つのファイルが同じパスを同時に開き、少なくとも一方が `INPUT` でない場合。これらの版の `OPEN` は同じ実行単位のファイルを検査しません（`same_proc_excl_detection`）。既定では 2 つ目の `OPEN` で拒否します。`unguaranteed` では両方を開き、それぞれが独立して読み書きします。後の版では 9/065 です。[1 つのパスで開いた 2 つの Micro Focus ファイル](dialects/compatibility/execution.md#1-つのパスで開いた-2-つの-micro-focus-ファイル)と [evidence](evidence/README.md#mf-one-path-t0641) を参照。
- `UFI025`（MF）：`OUTPUT` で開いているファイル、または `EXTEND` で開いている相対ファイルか索引ファイルに `SHARING WITH ALL OTHER` か `READ ONLY` があるとき、別のファイルがそれを開けるかどうか。`OPEN` の一般規則ではこのようなファイルは常に排他ですが、同じページの表はほかが開くことを許します（HRLHLHPDFA07）。既定では 2 つ目の `OPEN` で拒否します。`unguaranteed` では一般規則により 9/065 になります。[Micro Focus の LOCK MODE と SHARING](dialects/compatibility/execution.md#micro-focus-の-lock-mode-と-sharing) と [evidence](evidence/README.md#mf-record-locks) を参照。
- `UFI028`（GnuCOBOL 以外のすべての方言）：順アクセスの `REWRITE` または `DELETE` で、`READ` の後に、実行単位または別の実行の中で同じパスを開いている別のファイルがそのレコードを削除していた場合の状態。マニュアルでは、直前の `READ` が失敗したときが 43、キーで指定したレコードがないときが 23 で、これはどちらでもありません。既定ではその文で拒否し、何も変更しません。どちらの可能性もあります。`unguaranteed` では 23 になり、何も変更しません。[evidence](evidence/README.md#change-of-a-deleted-record) を参照。
- `UFI030`（GC）：GnuCOBOL の相対ファイルでの同じ場合。既定では拒否します。`measured` では `cobc` 3.2 と同じく 00 になり、何も変更しません。
- `UFI033` から `UFI036`（MF）：1 つの実行単位の 2 つの相対ファイル、索引ファイル、またはレコード順ファイルを 1 つのパスで同時に開いているとき、また 2 つの実行が 1 つのレコード順ファイル、相対ファイル、または索引ファイルを開いているとき、レコードがロックされているかどうか。既定では拒否します。`unguaranteed` では、ロックされていないものとします。[Micro Focus のレコードのロック](dialects/compatibility/execution.md#micro-focus-のレコードのロック) と [evidence](evidence/README.md#mf-record-locks) を参照。
  - `UFI033`：`I-O` で開き、`SHARING` だけによってほかが開けるファイルで、`LOCK MODE IS MANUAL` も `AUTOMATIC` も指令もないとき、`READ` が何をロックするか。2 つ目の `OPEN` で決めます。
  - `UFI034`：`LOCK MODE IS AUTOMATIC` のファイルで、`READ WITH IGNORE LOCK` がレコードをロックするか。これと次の 2 つは、別のファイルまたは実行がそのレコードに来たときに決めます。
  - `UFI035`：1 つのレコードをロックするファイルが、そのファイルに対する別の文の失敗の後もロックを持っているか。
  - `UFI036`：`UNLOCK` が、実行単位の別の `SELECT` が同じパスでロックしたレコードも解除するか。
- `UFI037`（MF）：`READ NEXT` または `PREVIOUS` が 9/068 になった後、`RELATIVE KEY` がそのレコードの番号になるか。既定では、項目に何かが入る前に最初にそれを使う文で拒否します。項目がすでにその番号の場合は拒否しません。項目の使用を追跡できない場合は `READ` で拒否します。`unguaranteed` では項目は元のままです。上の 2 か所を参照。
- `UFI038`（MF）：`READ PREVIOUS` で最初のレコードより前にレコードが見つからなかった後、`READ NEXT` がどのレコードを読むか。ファイルにレコードがあれば、既定ではその `READ NEXT` で拒否します。`unguaranteed` では最初のレコードを読みます。[Micro Focus の READ PREVIOUS](dialects/compatibility/execution.md#micro-focus-の-read-previous) と[証拠](evidence/README.md#mf-read-previous)を参照。テスト：`cobaltite-interp` と `cobaltite-java` の `read_next_after_read_previous_at_the_start_ufi038_hrlhlhpdfb03`、`cobaltite-cli` の `locks_for_records_in_compiled_programs_hrlhlhpdfb03_bkfhfhshafs012_hrlhlhpdf409`。
- `UFI039`（MF）：`HOSTFD` でコンパイルしたファイルのレコード領域の項目を、ファイルが開いていないときに使うこと。ページは、`OPEN` の前または `CLOSE` の後にアクセスすると COBRT203 または COBRT114 が「発生することがある」と述べ（HRCDRHCDIR8S、HRERRHRERR4D、2B）、それらは存在しないレコード領域を考えられる原因の一つとして挙げるだけです。エラーが必ず起きることを述べたページはありません。既定では文の実行前に拒否し、`unguaranteed` では `HOSTFD` が無いときと同じように領域を使います。開いていないファイルに対する `READ`、`WRITE` などの文は状態 47、48、49 のままです。[証拠](evidence/micro-focus.md#mf-entcobol-directives)と[利用ガイド](using/input/README.md#record-areas-of-files-while-open-micro-focus)を参照。
- `UFI040`（MF）：`HOSTFD` でコンパイルしたファイルのレコード領域で、成功した `OPEN` 以来何も書き込んでいないバイトを使うこと。`OPEN` の後に領域に何があるかを述べたページはありません（HRCDRHCDIR8S）。既定では文の実行前に拒否し、`unguaranteed` では `HOSTFD` が無いときと同じく、そのままのバイトを使います。`INITIALIZE` は `FILLER` のバイトを埋めません。上の 2 か所を参照。テスト：`cobaltite-interp` と `cobaltite-java` の `area_outside_open_is_ufi039_hrcdrhcdir8s`、`area_after_open_is_ufi040_hrcdrhcdir8s`、`what_other_statements_read_is_ufi040_hrcdrhcdir8s`、`what_allocate_and_free_read_is_ufi040_hrcdrhcdir8s`、`what_set_reads_is_ufi040_hrcdrhcdir8s`、`external_and_same_record_area_are_not_affected_hrcdrhcdir8s`、`statements_of_a_closed_file_keep_their_status_hrcdrhcdir8s`、`initialize_leaves_filler_undefined_hrcdrhcdir8s`、`hostfd_refuses_what_is_not_followed_hrcdrhcdir8s`。
- `UFI041`（MF）：`HOSTFD` でコンパイルしたファイルで、`READ` が読んだレコードがレコード領域より短いとき、その後ろにあるバイト。`READ` の説明は未定義としています（Enterprise Developer 2.1 の HRLHLHPDFB02、Visual COBOL 2.3 Update 2 の HRLHLHPDFB03）。既定ではそれを使うところで拒否し、`unguaranteed` では `HOSTFD` が無いときと同じく空白になります。`READ INTO` は文字と集団項目では読んだレコードだけを移し、数字項目では項目全体を使います。プログラムが書き込んだ内容は普通に使え、行ファイルの行の後ろは常に空白です。テスト：`rest_after_a_shorter_record_is_ufi041_hrlhlhpdfb02_hrlhlhpdfb03`（cobaltite-interp と cobaltite-java）、`record_areas_while_open_in_compiled_programs_hrcdrhcdir8s`（コンパイルしたプログラム）、`rest_of_area_point_hrlhlhpdfb02_hrlhlhpdfb03`（登録表）。調査の記録は[証拠](../evidence/micro-focus.md#mf-rest-of-area)にあります。
- `UFI042`（MF）：行順ファイルへの `ADVANCING` 付きの `WRITE`。HRLHLHPDFC0E はここでも形式 1 を許し、`BEFORE ADVANCING 1 LINE` 以外の句は行末のほかに制御文字を書きます（COBOL for UNIX 5.0 の system-reference-2-54）。`AFTER ADVANCING`、`BEFORE ADVANCING PAGE`、`BEFORE ADVANCING 0 LINES` がどの制御文字を書くかを述べたページはありません。Windows では、`BEFORE ADVANCING 2 LINES` 以上の空行が x"0D0A" か x"0A" かも述べられていません。既定では実行前に拒否します。`BEFORE ADVANCING` の行数がデータ項目のときは、その文で拒否します。`unguaranteed` では、どのレコードの後にも行末を書き、`AFTER` は行ごとの x"0A" をレコードの前に、改ページは x"0C" を書きます。0 行では何も加えず、Windows では空行ごとに x"0D0A" を書きます。1 行の `BEFORE ADVANCING` と、UNIX でのそれより多い行の `BEFORE ADVANCING` は定まっているので、この点には含まれません。このファイルにこの句を使えない COBOL 3.2 以前も同様です。調べた記録は[根拠](../evidence/README.md#mf-line-sequential-advancing)にあります。テスト：`file_cases`（`apps/cobaltite-cli`）、`advancing_of_line_sequential_files_hrlhlhpdfc0e`（`cobaltite-interp`）、`line_sequential_advancing_hrlhlhpdfc0e`（`cobaltite-rules`）。
- `UFI043`（MF）：`SORT` や `MERGE` が `USING` や `GIVING` のファイルに行う `READ` や `WRITE` が失敗し、必要になった `USE` の手続きが戻った後のこと。`MERGE` ではどのエラーの後も含みます。この点に含まれないのは、ファイルの境界を越える `WRITE`（24、34、9/007。HRLHLHPDFC04、HRLHLHPDFA01）と、`SORT` の `OPEN` や `CLOSE` の失敗です。後者では先へ進み、手続きが `SORT-RETURN` を 16 にしたときは次のレコードまでで終わります（HRLHLHPDFC04）。既定では手続きが戻ったところで拒否します。手続きの中で実行を終えるプログラムには影響しません。`unguaranteed` では、エラーになったファイルの処理を終え（`READ` や `WRITE` の失敗なら閉じ）、それまでのレコードで先へ進みます。調べた記録は[根拠](../evidence/README.md#mf-sort-use-procedures)にあります。テスト：`file_cases`（`apps/cobaltite-cli`）、`after_use_procedures_of_sort_hrlhlhpdfc04`（`cobaltite-runtime`）、`use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04`（`cobaltite-rules`）。
- `UFI044`（MF）：開いているファイルを別のモードで `OPEN` し、1 つのプログラムに 2 つのモードそれぞれの `USE` の手続きがあるとき、どちらを実行するか。X3.23-1985（VII-51）ではどちらも当てはまり、順序を述べたページはありません。既定ではその `OPEN` で拒否します。`unguaranteed` では、ファイルが開いているモードのものを実行します。片方だけがあるときは、それを実行します。調べた記録は[根拠](../evidence/README.md#mf-use-second-open)にあります。テスト：`file_cases`（`apps/cobaltite-cli`）、`declaratives_of_a_second_open_x3_23_1985_vii_51`（`cobaltite-runtime`）、`use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04`（`cobaltite-rules`）。
- `UFI045`（MF）：長さがまちまちなレコードの索引ファイルの `OPEN` で、ファイルの最短または最長のレコードがプログラムのものと違う場合。どちらも固定ファイル属性ですが（HRLHLHGLOS01）、`OPEN` がどれを調べるかはシステムに任されています（HRLHLHPDFA07）。既定では `OPEN` で拒否します。`unguaranteed` ではファイルを開き、プログラムに合わないレコードは 39、ファイルに合わないレコードの `WRITE` は 44 になります。
- `UFI046`（MF）：索引ファイルとして作られたファイルを `LINE SEQUENTIAL` として `OPEN` すること。HRLHLPDF613U907 は他の編成にだけ 39 を挙げています。既定では `OPEN` で拒否し、`unguaranteed` では 39 を返します。
- `UFI047`（GC）：Micro Focus のプログラムが作った索引ファイルを GnuCOBOL のプログラムが `OPEN` すること。ファイルのキーまたはレコード長が違う場合、ファイルが壊れている場合、プログラムがそれを `RELATIVE` としている場合です。どのレベルでも `OPEN` で拒否し、ファイルはそのまま残します。
- `UFI049`（GC）：Micro Focus のプログラムが作った索引ファイルを GnuCOBOL のプログラムが `SEQUENTIAL` または `LINE SEQUENTIAL` として `OPEN` すること。既定では `OPEN` で拒否します。`measured` ではファイルを開き、`cobc` 3.2 と同じくヘッダーを含むバイトを読みます。
- `UFI050`（MF）：COBOL 3.2 以前とレベル 13 から 15 で、`IDXFORMAT` 指令とファイル ハンドラー構成ファイルの別の `IDXFORMAT` のどちらに従うか。既定では実行の開始時に拒否します。`unguaranteed` では、Enterprise Developer 2.1 以降と同じく指令に従います。
- `UFI051`（MF）：Server Express と Net Express 以外のすべてのリリースで、`NOKEYCHECK` 指令とファイル ハンドラー構成ファイルに書いた `KEYCHECK=ON` のどちらに従うか。既定では実行の開始時に拒否します。`unguaranteed` では指令に従い、`OPEN` はキーを検査しません。
  - 4 つとも[索引ファイルとそのキー](using/indexed-files.md)と[根拠](../evidence/micro-focus.md#mf-keys-of-an-indexed-file)を参照。テスト：`cobaltite-cli` の `file_cases`（プログラムは `indexed_cases.txt`）。
- `UFI009`（MF）：行順ファイルで、`REWRITE` が行をより短い行で置き換えたとき、古い行の残りがどうなるか。この `REWRITE` は成功し（HRLHLHPDFB05）、長い行だけが誤りです（HRLHLPDF613U908）。既定では `REWRITE` で拒否し、ファイルは元のままです。`unguaranteed` は残りを空白で埋めます。この点と次の点で何をするか：[使い方](using/file-statuses.md)。調査の記録は[証拠](../evidence/micro-focus.md#mf-status-readonly-folder)にあります。
- `UFI055`（MF）：存在しないフォルダーで、ファイルを作らない `OPEN` がどの状態になるか。35 は存在しないファイル（HRLHLPDF613U907）、9/009 はフォルダー（HRERRHRERR0B）のためのものです。既定では `OPEN` で拒否し、`unguaranteed` は 35 にします。`OPTIONAL` のファイルは 05、ファイルを作る `OPEN` は 9/009 です。2 点のテスト：`cobaltite-rules` の `status_points_hrlhlhpdfb05_hrlhlpdf613u907` と、`cobaltite-cli` の `file_cases` の FILES-281、287、493、494、503、504。
  - テスト：`cobaltite-interp` の `letter_case_of_the_name_ufi016_hrcdrhcdir1e`、`hyphens_with_external_ufi017_hrlhlhpdf209`、`extensions_which_no_page_tells_ufi018_hrcdrhcdir58`（それぞれ既定と `unguaranteed` で）、`cobaltite-rules` の `assign_printer_points_hrcdrhcdir1e_hrcdrhcdir58`、`cobaltite-java` の `assign_printer_unspecified_ufi016_hrcdrhcdir1e`。
- `UFI052`（MF）：実行単位の別のプログラムが `ADVANCING` 付きで書く `EXTERNAL` のレコード順ファイルに、`ADVANCING` のない `WRITE` で書くこと。ただし、そのプログラムの一つがファイルを可変形式で記述しているか、ファイルが装置、プロセス、または閉じている場合です。禁じるページはなく、何が書かれるかを述べたページもありません。一致が必要なのは名前とレコードの長さだけで（HRLHLHPDF409）、句のない `WRITE` の動作は行順ファイル、リスト装置、固定長のレコードについてだけ述べられています（HRLHLHPDFC0E）。すべてのプログラムが固定形式で記述したディスク上のファイルはこれに当たりません。レコード領域だけを書きます（[ファイル](using/files.md#advancing-のある-write-とない-write-が混在する帳票)）。既定では `WRITE` で拒否します。Java は、句のないプログラムが可変形式で記述していれば実行前に拒否します。句のないプログラムが固定形式で、別のプログラムが可変形式なら、既定では実行前に拒否し、`unguaranteed` では変換して `run` と同じように書きます。すべて固定形式でファイルが装置、プロセス、または閉じているときは、`WRITE` で拒否します。`unguaranteed` では `AFTER ADVANCING 1 LINE` としてレコードを書きます。`ASSIGN TO PRINTER` のファイルはこれに当たりません。テスト：`apps/cobaltite-cli/tests/compile` の `external-advancing-mf`、`external-advancing-level-mf`、`external-advancing-printer-mf`、`cobaltite-java` の `external_file_with_one_advancing_program_ufi052_hrlhlhpdfc0e`。
- `UFI053`（MF）：Visual COBOL 4.0（レベル 19）以降で、別の種類の順ファイルに `RECORD DELIMITER IS LINE-SEQUENTIAL` または `BINARY-SEQUENTIAL` がある場合。HRLHLHPDF209 はこの句が編成を指定するとし、GUID-C343BC7C は `DIALECT"RM"` のときだけ指定するとしています（8.0 と 11.0 の GUID-DE0AF376 も同じ）。既定では拒否します。`unguaranteed` では、3.0 までと同じく句に効果がありません。`ORGANIZATION` に `LINE`、`RECORD`、`BINARY` のどれかがあるときと、どちらの読み方でも同じファイルになるときは、この点は関係しません。[evidence](../evidence/micro-focus.md#mf-record-delimiter) と[対処](using/record-delimiter.md)を参照。
- `UFI054`（MF）：`ORGANIZATION BINARY SEQUENTIAL` と指令 `SEQUENTIAL"ADVANCING"` の組み合わせ。どちらに従うかを述べるページはありません。既定では拒否し、`unguaranteed` ではレコード順にします。[evidence](../evidence/micro-focus.md#mf-binary-sequential) を参照。
- `UFI056`（GnuCOBOL 以外のすべての方言）：レコードの長さが有効でなく、しかもファイルがその文のために開かれていないか、`REWRITE` の前にレコードが読まれていないときの、`WRITE` や `REWRITE` の状態。2 つの状況にはそれぞれ状態があり、48、49、43 と 44 です。ISO は実装者に任せており、IBM と Micro Focus のページには書かれていません。既定ではその文で拒否し、何も書きません。`unguaranteed` は cobc 3.2 と同じくファイルの状態 48、49、43 を返します。[証拠](../evidence/README.md#state-before-length)と[影響を受けるプログラム](using/other-results.md#短すぎるか長すぎるレコード)を参照。テスト：`file_cases` の FILES-793 と FILES-798 から FILES-808。
- `UFI057` と `UFI058`（MF）：`ALTERNATE RECORD KEY` の `SUPPRESS`。キーが抑制する文字だけからなるレコードは、そのキーの索引に入りません（fhmisc）。[副キーの抑制される値](using/sparse-keys.md)と [evidence](../evidence/micro-focus.md#mf-sparse-keys) を参照。
  - `UFI057`：値が英数字 1 文字（その繰り返しを含む）でない場合と、キーに DBCS 文字がある場合。ファイル ハンドラーはこの値に 1 文字しか持たないので（fhexfh）、どのレベルでも拒否します。
  - `UFI058`：`DUPLICATES` のないキー。fhmisc は `DUPLICATES` のあるキーだけとし、HRLHLHPDF209 の構文図はそれを求めていません。どのレベルでも拒否します。このようなキーの値はファイルの 2 つのレコードにあってはならず、`SUPPRESS` のための例外もないからです（HRLHLHPDF209）。
- `UFI060`（MF）：`RELEASE` も `RETURN` も残っていないときに、プログラムが `SORT-RETURN` を 16 にした場合のこと。`GIVING` の最後のファイルの `USE` の手続きの中や、`OUTPUT PROCEDURE` の最後の `RETURN` の後がそれに当たります。`SORT` と `MERGE` は次のこれらの文で終わりますが（HRLHLHPDFC04、HRLHLHPDFA01）、それがないときのことを述べたページはありません。既定では文の終わりで拒否します。`unguaranteed` では、すべてのレコードを処理したまま文が終わり、`SORT-RETURN` は 16 のままです。調べた記録は[根拠](../evidence/README.md#mf-sort-return-at-the-end)にあります。テスト：`file_cases`（`apps/cobaltite-cli`）、`sort_return_when_none_is_left_hrlhlhpdfc04`（`cobaltite-runtime`）、`use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04`（`cobaltite-rules`）。
- `UFI061`（MF）：`FILETYPE"21"` と `FILE STATUS` のあるプログラムで、ディスクが一杯（9/007）、フォルダーがない（9/009）、ファイルの末尾のレコードが不完全（9/018）、フォルダーをファイルとして開いた（9/021）、開いているファイルの `DELETE FILE`（9/029）、索引ファイルの破損（9/041）、パイプの切断（9/042）、相対レコード 0 の `WRITE`（9/129）が起きた場合。RM/COBOL の状態の一覧にはこれらがありません（BKCGCGRMSCS003）。既定では起きた場所で拒否し、実行はそこで終わります。`unguaranteed` では、RM/COBOL 自身の状態（User's Guide 12、付録 A）を項目に入れます。ディスクが一杯のとき順ファイルは 34、相対ファイルと索引ファイルは 24、索引ファイルの破損と不完全なレコードは 98、フォルダーがないときは 35、`DELETE FILE` は 41、レコード 0 は 24 です。パイプの切断とフォルダーをファイルとして開いたときの 30 は当方の推測です。[evidence](../evidence/micro-focus.md#mf-rm-statuses) と[ガイド](using/rm-files.md)を参照。
- `UFI062`（MF）：`extfh.cfg` に `INTEROP=RM` があるときに、プログラムが行順ファイルかプリンター用のファイルを開く場合。RM/COBOL では行末の空白の扱いが `ASSIGN` の装置で決まりますが、Micro Focus のプログラムがどの装置を渡すかを述べるページはありません（GUID-D5474B13）。実行の開始時に拒否し、受け付けるレベルはありません。[evidence](../evidence/micro-focus.md#mf-interop-rm) と[ガイド](using/rm-files.md)を参照。
- `UFI064` から `UFI067` と `UFI069`（MF）：ファイルの文のうち、ページに結果がないか、2 つの結果がある書き方。調べた記録は [evidence](../evidence/micro-focus.md#mf-refused-file-forms)、書き換え方は[ファイル](using/files.md#実行が終わるファイルの文)にあります。テスト：`file_cases`（`apps/cobaltite-cli`）、`points_of_the_file_statements_ufi064_to_ufi069_hrlhlhpdfa07_hrlhlhpdf80c_hrlhlhpdfc05`（`cobaltite-rules`）。
  - `UFI064`：同じ実行単位のほかの `SELECT` が `WITH LOCK` で閉じたファイルの `OPEN` か `DELETE FILE`。既定では拒否し、`unguaranteed` では文を実行します。
  - `UFI065`：`START WITH SIZE` の長さが 1 より小さいか、キーより長い場合。どのレベルでも拒否します。
  - `UFI066`：末尾に不完全なレコードがあるファイルの `OPEN INPUT REVERSED`。どのレベルでも `READ` で拒否します。
  - `UFI067`：順ファイルで、読んだレコードと長さの違うレコードの `REWRITE`。既定では拒否し、`unguaranteed` では 44 です。
  - `UFI069`：ほかの `SELECT` かほかの実行が開いているファイルの `DELETE FILE`。どのレベルでも拒否し、ファイルは残ります。
- `UFI026`（MF）：`ASSIGN"EXTERNAL"`（HRCDRHCDIR1D）のとき、`ASSIGN TO PRINTER N OF G` のように `ASSIGN` 句の名前が修飾されている場合のファイル名。このとき名前は外部ファイル参照、つまり 1 つの COBOL の語です（BKFHFHNAMES006）。修飾語が何をするかはどのページにもありません。どのレベルも拒否します。[evidence](evidence/README.md#mf-assign-qualified-external) を参照。テスト：`cobaltite-interp` の `a_qualified_name_after_printer_is_an_item_hrlhlhpdf209`。
- `UFI027`（MF）：`EXTERNAL` も `ASSIGN"EXTERNAL"` もない `ASSIGN TO` の語で、プログラムが宣言せず、ほかのどこにも書いていないもの。2.3 Update 1、2.3 Update 2、6.0 以外の版が対象です。語はプログラムが値を入れないデータ項目で（HRLHLHPDF209、BKFHFHNAMES005）、そのとき `OPEN` が何をするかを述べたページはありません。既定では何も実行しないうちに拒否します。`unguaranteed` は、書かれたとおりの語の名前のファイルを開きます。書き換え方は [ASSIGN](using/input/README.md#assign) にあります。[execution.md](dialects/compatibility/execution.md) と [evidence](evidence/README.md#mf-assign-undeclared-word) も参照。テスト：`cobaltite-interp` の `a_word_which_only_assign_has_is_ufi027_hrcdrhcdir1d_hrlhlhpdf209`。
- `UFI029`（MF）：Object COBOL 4.1 と Server Express 2.0 から 5.1（レベル 10 と 11 も含む）で、ファイル名の付いた `ASSIGN TO KEYBOARD` または `DISPLAY`。デバイスの章ではファイルが行順になり（prdevc）、言語リファレンスでは語を無視します（lrpdf2、lhpdf209）。既定では拒否し、`unguaranteed` では行順にします。もともと行順のファイルと、語を無視するほかの版では、この点は関係しません。[evidence](evidence/README.md#mf-assign-console-with-name) を参照。テスト：`cobaltite-interp` の `keyboard_and_display_with_a_name_ufi029_prdevc_hrlhlhpdf209`。
- `UFI032`（MF）：レベル 10 より前で、`ASSIGN TO` の後の、プログラムが宣言していない語のためにコンパイラが作る項目の大きさ。`DYNAMIC` があるときも同じです。レベル 10 では PIC X(65)（B2433-90044、fhname の 2.2.2）、その後は PIC X(255)（BKFHFHNAMES005）で、レベル 1 のマニュアルは項目があることだけを述べ、大きさを書いていません（09-01991-08）。長い名前はこの大きさで切られます。既定では何も実行しないうちに拒否します。`unguaranteed` は PIC X(65) とします。[execution.md](dialects/compatibility/execution.md) と [evidence](evidence/README.md#mf-assign-undeclared-word) を参照。テスト：`cobaltite-interp` の `the_size_of_the_item_before_level_10_is_ufi032_b2433_90044_fhname`、`cobaltite-java` の `the_size_of_the_item_of_assign_before_level_10_ufi032_b2433_90044_fhname`。
- `USR001` と `USR002`：行が CR LF と LF の両方で終わる、または行を終えない CR を含むソース、コピーブック、メンバー。Micro Focus の方言では `USR001`、GC 以外のほかの方言では `USR002` です。すべての行が同じように終わるファイルは点ではありません。検索の記録は[証拠](evidence/README.md#ソースの改行t04112026-12-25)にあります。
  - 拒否すると、`run`、`compile`、`java`、`test` はそのファイルを何も実行せず、`check`、`lint`、`flow`、`uses`、`layout` は拒否だけを報告します。`analyze` はそのグラフを作らず、拒否だけを示します。
  - `USR001`：Micro Focus が定めるのは `SOURCEFORMAT"TERMINAL"` だけで、その行は CR または改行で終わります（GUID-69AC447D）。そこでは点ではありません（形式自体は読まないため拒否、HRCDRHCDIR63）。ほかの形式では `unguaranteed` はそのページと同じく、CR、LF、CR LF のそれぞれが行を終えるものとして読み、そのページを示す警告を出します。
  - `USR002`：`unguaranteed` は GnuCOBOL 3.2（実測）と同じく、各 LF が前の CR の有無にかかわらず行を終え、単独の CR は終えないものとして読みます。GC ではこの読み方が規則です。
  - テスト：`mixed_endings_are_refused_by_default_usr001_usr002`、`mixed_endings_unguaranteed_usr002`、`every_command_decides_the_line_endings_usr001_usr002`、`a_project_decides_each_file_with_its_dialect_usr001_usr002`、`micro_focus_unguaranteed_ends_lines_at_a_cr_usr001_guid_69ac447d`、`terminal_format_ends_lines_at_a_cr_guid_69ac447d`、`gnucobol_reads_mixed_endings_as_measured`（apps/cobaltite-cli/tests/line_endings.rs）。
- `UDI069` と `USR003` から `USR010`（MF）：BASIS 機構で、ページが述べていないところ。`USR006` と `USR009` を除き、`unguaranteed` で採る選択があります。それぞれの内容と選択は[ガイド](using/input/README.md#the-basis-mechanism)の表にあります。テスト：`crates/cobaltite-parser/tests/basis.rs`。
- `USR011`（MF）：一つの `$IF` の二つ目の `$ELSE`。`$ELSE` は「最後に使用した $IF 条件」の逆を適用します（HRLHLHCOMP0L）。二つ目がどうなるかを述べたページはありません。どのレベルでも受け入れません。[ガイド](using/directives.md#if-と-if-の条件)と[証拠](../evidence/micro-focus.md#mf-else-and-end-without-if)を参照してください。
  - テスト：`a_second_else_usr011_hrlhlhcomp0l`（apps/cobaltite-cli/tests/conditions.rs）。
- `USR013`（Pro\*COBOL）：`EXEC SQL … END-EXEC`（または ORACLE、TOOLS、IAF）の中、ホスト変数を記述する記述項の中、COMP5=YES では 2 進項目の記述項の中で、プログラム自身の文字列を変える、作る、または取り除く `REPLACE`。`COPY` の登録集に対するものと、登録集の `REPLACE` 文によるものはこの点ではなく、どのレベルでも拒否します。Pro\*COBOL のガイドは `COPY` だけを述べ（GUID-0499C071）、README は `REPLACE` の構文の読み取りの誤りだけを述べ（706521、903909、7288085）、CP プリプロセッサのページは `REPLACE` の影響に関する情報だけを述べています（HRPPRHPREP0F）。省略時は拒否し、`unguaranteed` は置き換えた後の文字列を Pro\*COBOL に渡します。[ガイド](using/replace.md#exec-sql-の中の-replace)と[証拠](../evidence/micro-focus.md#mf-replace-in-exec-sql)を参照してください。
  - テスト：`replace_in_exec_sql_usr013_guid_0499c071_hrpprhprep0f`（apps/cobaltite-cli/tests/guide_replace.rs）。
- `USR014`（MF）：`>>DEFINE`、`>>IF`、`>>EVALUATE` の計算の中の、整数にならない商（`5 / 2` など）。作用対象は整数で、通常の算術の規則に従います（GUID-1B6133F8）。小数部がどうなるかを述べたページは、これらのリリースにはありません。どのレベルでも受け入れません。レベル 11 と 12 では整数に切り捨てます。[ガイド](using/directives.md#if-と-if-の条件)と[証拠](../evidence/micro-focus.md#mf-quotient-of-directives)を参照してください。
  - テスト：`a_quotient_which_is_no_integer_usr014_guid_1b6133f8`（apps/cobaltite-cli/tests/conditions.rs）。
- `UXJ001` から `UXJ042`：XML と JSON で、IBM と Micro Focus のページが何も書いていないところ（検索の記録は [compatibility.md](dialects/compatibility/execution.md#xml-と-json) と [evidence.md](evidence/micro-focus.md#mf-xml-four-points)）。文に取れる値がないので、どのレベルも受け入れません。例外は `UXJ029`、`UXJ030` と `INDICATING` の点です。`UXJ029`：Micro Focus の `JSON PARSE` が英数字項目に入れる ASCII 以外の文字で、そのコードページを述べるページがありません。`unguaranteed` は警告を出し、ソースのエンコーディングで入れます。Java はまだ UTF-8 だけです。`UXJ030`：Micro Focus の `JSON PARSE WITH DETAIL` のメッセージで、どこに書かれるかを述べるページがありません。`unguaranteed` は警告を出し、コードの表の文をエラー出力に書きます。テキストは実行時にしか分からないので、`UXJ029` の警告はプログラムの `JSON PARSE` ごとに出ます。テキストが ASCII だけのときも同じです。
  - 同じ箇所が IBM でも Micro Focus でも通るときは、調べたページが違うので方言ごとに点があります。
  - 実行中に出会う点は lowering のときに決まり、文と一緒に保持されるので、コンパイルしたプログラムはインタープリターと同じ文で拒否します。Java も `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` では同じです。`XML PARSE` は変換の時点で拒否します。
  - `UXJ032` から `UXJ042`：Micro Focus と IBM の `JSON GENERATE` と `JSON PARSE` の null のための句です（[ガイド](using/json-null.md)、[検索の記録](../evidence/micro-focus.md#mf-json-null)）。`unguaranteed` では警告を出し、次のようにします：
    - `UXJ032`、`UXJ033`：`INDICATING` のある項目が null だった後の `JSON-STATUS` は 32、表の中では 64 です。省略時は、プログラムがこのレジスタを読むところで終わります。ソースの別のプログラムが読むときと `WITH DETAIL` があるときは、その文で終わります。
    - `UXJ034`、`UXJ035`：配列が表より短いとき、残りの出現の標識は「null ではない」になります。
    - `UXJ039`、`UXJ040`：標識への `NAME` と `SUPPRESS` は効果がありません。
    - `UXJ041`、`UXJ042`：テキストにある標識の名前は、項目のない名前として扱い、`JSON-STATUS` は 2 です。
    - `UXJ036` と `UXJ037`（互いに矛盾する `JSON PARSE` の句）と `UXJ038`（名前のある表への添字 `ALL`）は、どのレベルも受け入れません。
  - `UXJ007`、`UXJ026`、`UXJ031` は廃止です：ほかの方言はまだ調べていません。Micro Focus の `JSON GENERATE` で `SUPPRESS` が何も残さないときに書かれるものは版によって違い（GUID-EA039140）、規則 `run.json-all-suppressed` が定めます。`NOODOSLIDE` で表の後に何かが続くとき、表が今持たない出現の領域は集団項目の一部です（HRLHLHPDF40F）。そこにある項目は集団項目と重なります。

## EXEC SQL の点

EXEC SQL のうち、マニュアルが書いていない、または結果を未定義とするために拒否する 24 か所を `USQ001` から `USQ047` までの点として登録しました。`USQ013`、`USQ027`、`USQ030` は廃止しました。`USQ123`（`USING` のホスト変数の数の違い）も値を持ちません。`USQ124`（WITH MAX を超える GET DESCRIPTOR）と `USQ125`（ブロックの 2 つのプレースホルダーに 1 つのホスト変数）は `unguaranteed` の値だけを持ちます。既定では拒否します。このうち `values` を持つのは `USQ006` から `USQ008` だけで、Oracle Database Free で測定したものです（下記）。後から加わった `USQ051` と `USQ052` も `values` を持ちます（下記）。さらに後の `USQ053` は持たず、`USQ054` は `unguaranteed` の値だけを持ちます。`USQ055`（ODBC 経由の OpenESQL）も `unguaranteed` の値だけを持ち、`USQ058` と `USQ059`（ODBC 経由の OpenESQL）、`USQ063` と `USQ064`（ODBC 経由の OpenESQL の動的 SQL。`USQ065` は値を持ちません）と `USQ072`（どの接続でもない名前への SET CONNECTION）と `USQ074`、`USQ075`（ODBC 経由の OpenESQL の DESCRIBE）と `USQ076`（Pro\*COBOL の SQLERRD(5)、解析エラーのオフセット）と `USQ079`（OpenESQL の SCROLL や OPTIMISTIC が選ぶドライバーのオプション）も同じです。`USQ056`（PL/SQL インタプリタでのテキストバインドの切り詰め）は測定値を持ちます。`USQ060` から `USQ062` は Oracle Database Free で測定した値を持ちます（下記）。`USQ068`（データベースが切る各国語のバインド）も同じです。`USQ070`（固定長の RAW ホスト変数より短い RAW）と `USQ078`（少ないバイトを受け取った VARRAW のデータの残り）は値を持たず、`USQ081`〜`USQ084` と `USQ087`、`USQ088`（ODBC 経由の OpenESQL。`USQ085` は廃止し、`USQ086` は `unguaranteed` の値だけを持ちます）、`USQ089`（OpenESQL のホスト テーブルへの FETCH）、`USQ090`（OpenESQL の OPEN の USING にあるホスト テーブル）、`USQ091` と `USQ092`（OpenESQL の OPTION へのホスト変数の SET と GET DIAGNOSTICS）も同じです。`USQ094`（正常に終わった文のあとの GET DIAGNOSTICS のメッセージ）は `unguaranteed` で空白になります。`USQ095`（2 バイトの 2 進数でない Method 4 の標識変数）、`USQ096`（長さフィールドが短い、ブロックの VARCHAR）、`USQ097`（COMP のホスト変数の PICTURE を超える数値）は `unguaranteed` の値だけを持ちます。`USQ098`、`USQ099`、`USQ101`（日付と時刻の SET OPTION と GET DIAGNOSTICS の ROW_NUMBER）と `USQ103`（0 以下の FOR）と `USQ113`（型の分からないパラメーターへのレベル 49 の集団項目）は `unguaranteed` の値だけを持ち、`USQ100` と `USQ102` は値を持ちません。`USQ110`（バイトがテキストでないレベル 49 の集団項目）と、`USQ111`、`USQ112`（あとから始まるプログラムの `INIT` と、カーソルのない結果セット）、`USQ114`（ちょうど 1 行を返さない呼び出しの `CLOSE`）も持ちません。`USQ118` と `USQ119`（Pro\*COBOL の SQLERRD(3)）は `unguaranteed` の値だけを持ちます。`USQ135` と `USQ136`（OpenESQL のレコードの小数秒と、そのオフセットの分）は `unguaranteed` の値だけを持ちます。`USQ137` から `USQ139`（Pro\*COBOL の集団項目と `FOR`）は `unguaranteed` の値だけを持ちます。`USQ142` と `USQ143`（プリコンパイラの指定なしまたは HiRDB の SQLDA、および OpenESQL のリリース別の 448 と 456 の長さ）は `unguaranteed` の値だけを持ちます。`USQ160`（Method 4 の切り詰められた名前の長さの表）と `USQ161`（WITH MAX を超える DESCRIBE が何を残すか）は `unguaranteed` の値だけを持ちます。

- テキストはその場所のテキストのままで、登録簿のテキストを括弧に入れて足します。
- Rust と Java は同じように判定します。`cobaltite-ir` がソースファイルのポリシーが `USQ` の各点に与えるレベルを各文に入れ（`Sql::unspecified`）、`cobaltite-description`（インタープリターとコンパイルしたプログラム）と `CobolSql.java` がそれで登録簿に問い合わせます。
- 範囲：`SQL` が 18（プリコンパイラーまたは SQLLIB が決めるもので、測定元なし）、`ORACLE` が 4（データベースが答えるもので、Oracle Database Free で測定できる）、`MF` が 4（OpenESQL）、`IBM` が 1（Db2）。
- 検索の記録は [evidence.md](evidence/README.md) の「Pro\*COBOL：マニュアルが決めていない EXEC SQL の点」にあります。

`USQ006` から `USQ008`：結果をデータベースが返し、ガイドには書かれていない三つの LOB 文（Pro\*COBOL Programmer's Guide 10.2、13-14、13-16；26、13.4.14）。既定では拒否します。`measured` では Oracle Database Free 23.26.4 と同じに動き、警告を出します。`unguaranteed` は選択が記録されていないので拒否します。

| 点 | 文 | Oracle Database Free 23.26.4 |
|---|---|---|
| `USQ006` | ロケーターが開いた BFILE をもう一度 OPEN する | エラーなし。BFILE は開いたままで、SESSION_MAX_OPEN_FILES では一つのファイルと数え、一度の CLOSE で閉じる |
| `USQ007` | 開いている内部 LOB をもう一度 OPEN する（どちらのモードでも） | ORA-22293 "LOB already opened in the same transaction"。LOB は元のまま開いている |
| `USQ008` | ロケーターが開いていない BFILE の READ または LOAD FROM FILE | ORA-22289 "cannot perform FILEREAD operation on an unopened file or LOB"、LOAD では LOADFROMFILE。量とバッファーは元のまま |

- `run` がデータベースに送る DBMS_LOB.OPEN、READ、LOADFROMFILE で、SQL\*Plus とプログラムの両方で測定しました。
- BFILE の終わりより後でも ORA-22289 です。測定結果です：開いていない BFILE の終わりより後からの DBMS_LOB.READ と、そこからの 0 でない量の LOADFROMFILE はこのエラーを返し、開いている BFILE なら NOT FOUND になるか、何も読み込みません。データベースにつないでいるとき、Cobaltite はこの場合もデータベースに問い合わせ（ISOPEN のあと 1 バイトを読むか、求められた量で読み込む）、エラーはデータベースが返します。
- 量 0 の LOAD FROM FILE は `USQ008` の場所ではありません。BFILE が開いているかどうかにかかわらず ORA-21560 を返します。DBMS_LOB が LOADFROMFILE について記載しているとおりです（[LOB](using/input/sql.md#procobol-の-lob)）。
- DESCRIBE は `USQ008` の場所ではありません。BFILE の属性に OPEN は要りません（開いていない BFILE でも DBMS_LOB.GETLENGTH は長さを返しました）。
- ORA-22293 と ORA-22289 のテキストは NLS_LANG が AMERICAN のときに測定しました。NLS_LANG がほかの言語ならテキストは分からないので、`measured` でも `USQ007` と `USQ008` を拒否します。`USQ006` にはテキストがありません。
- `[database]` と `connect` があれば、これらの文はデータベースに送られ、点は判定しません。これらの点は記述ファイルの応答のものです。
- Java も同じに動き、実行の終わりに `run` と同じ警告を出します（"warning: ... (reached n times)"）。
- コンパイルしたプログラムも同じに動き、終わるときに `run` と同じ警告を出します（apps/cobaltite-cli/tests/compile：`sql-oracle-lob-measured`、`sql-oracle-lob-refused`）。
- テスト：`lob_points_no_manual_settles`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：既定、`unguaranteed`、`measured`、NLS_LANG が JAPANESE）、`accepted_lob_points_warn_as_run_does_13_14_13_16`（crates/cobaltite-java/tests/sql.rs）、`lob_points_measured_on_oracle_free_13_14_13_16`（crates/cobaltite-rules/tests/unspecified_sql.rs）、`lob_points_measured_usq006_usq007_usq008`（apps/cobaltite-cli/tests/oracle.rs：データベース、両レベルでの応答、両方での Java）。

`USQ051`：PL/SQL ブロックが CHARF のホスト変数、または CHARF のホスト表の要素に、そのバイト数より長い値を与えるもの。既定では拒否し、`measured` では Oracle Database Free 23.26.4 と同じに動き、警告を出します。

- バインド：マニュアルのとおり、データ項目のバイト数の CHAR で、表は OCCURS の数の要素を持ちます（Pro\*COBOL Programmer's Guide 19c、4.1.2.2 GUID-C6E97CC3、6.6 GUID-F737A34F、6.6.1 GUID-FD098D13）。短い値は空白を補って返ります。
- マニュアルは、長い値は切り詰められ、標識変数が元の長さを受け取るとしています（6.1.3.2 GUID-EDB24807、6.5.2 GUID-DB2A26EF）。OCI のマニュアルは PL/SQL がバインドをどれだけの大きさにするかを決めていません（19c、GUID-2A4C92CD）。
- 測定：NLS_LANG がデータベースの文字セットのとき、ブロックは ORA-06502 で終わります。別の文字セットのとき、PL/SQL にはバイト数に文字の幅を掛けた大きさが見え、値は切り詰められて標識変数 0 で返ります。
- Oracle はブロックのカーソルを共有します。より大きなバインドで解析された子カーソル（別の文字セット、または 古い版の Cobaltite の CHAR(2000)）はその大きさを保ち、表は短い値でも ORA-06502「host bind array too small」になります。これも同じ点です。
- 拒否する場所：静的なブロックまたは CALL、ホスト表のある、またはない動的 SQL のブロック、要素ごとに一度ずつ実行されるブロック。文の後：テキストがバッファまたはホスト・バインド配列が小さすぎるというもの（英語または日本語）の ORA-06502。Cobaltite はブロック自身の変数が小さすぎる場合と区別できない。ほかの ORA-06502（TO_NUMBER のものなど）は SQLCODE に入る。ほかの言語のものは、どちらか分からないので拒否する。文の前：文字セットが異なり、文がそのような変数に値を与えうるとき（切り詰めは跡を残さない）。
- ブロックがバインド変数に値を与えうるのは、`:=`、`INTO`、`OUT`、そして PL/SQL の中の呼び出しの引数です（引数の向きはテキストから分かりません）。ブロックの中の SQL 文での呼び出し、たとえば問合せの中の `ANY_VALUE(:A)` や `F(:A)` は値を与えません："PL/SQL functions referenced by SQL statements must not contain the OUT parameter"（ORA-06572、Database Error Messages 19）。ただし `ARR(F(:A))` のように別の名前の括弧の中にある呼び出しは、その名前が PL/SQL のコレクションかもしれず、その添字の中の呼び出しは値を与えることがあるので（Oracle Database Free 23.26.4 で実測、テスト `an_index_in_a_statement_of_sql_of_a_block_is_of_plsql`）、値を与えうるものとして扱います。`EXECUTE IMMEDIATE` と `OPEN` の `USING (:A)` は呼び出しではありません。テスト：`binds_a_block_may_give_values_guid_edb24807`、Java は `binds_a_block_may_give_values_in_java_guid_edb24807`。
- テスト：`a_longer_value_for_a_charf_table_in_a_block_usq051`、`a_longer_value_by_call_usq051`、`a_longer_value_by_dynamic_sql_usq051`（TO_NUMBER とフランス語を含む）、`a_longer_value_by_dynamic_sql_with_arraylen_usq051`、`a_longer_value_by_dynamic_sql_once_for_each_element_usq051`（tests/oracle.rs、両方のレベルと両方の文字セット）、`a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f`（description）、`a_longer_value_for_a_charf_table_in_a_block_guid_edb24807`（登録表）。
- PL/SQL インタプリタはそのような変数や要素を同じようにバインドし、同じく ORA-06502 でブロックを終えるので、`plsql = "interpreter"` でもこの点は同じです。要素ではそのテキストが「character string buffer too small」で、データベースは「host bind array too small」です。
  - インタプリタは CHAR のバイト数をデータベース文字セットで数えます（PL/SQL Language Reference 23、3-1、4-23）。`connect` がないときは AL32UTF8 のデータベースの代わりです（[interpreters.md](using/input/interpreters.md#plsql-インタープリター)）。
  - NLS_LANG とデータベースが同じ文字セット（どちらも AL32UTF8、またはどちらも JA16SJIS）のときは、Oracle と同じくこの点ではありません。ブロックはそのまま実行され、ブロックがそのような変数に与える値はその文字セットで項目のバイト数まで埋められます（JA16SJIS では PIC X(4) の U+30A2 は X'8341' と空白 2 つ）。
  - NLS_LANG がデータベースと異なる文字セットのとき、既定のレベルではこの点が文の前に拒否し、`measured` ではインタプリタが拒否します。そのとき Oracle が PL/SQL に与える大きいサイズを知らないからです。
  - テスト：`charf_host_variables_by_the_interpreter_guid_c6e97cc3`（cobaltite-interp、両方のレベルと両方の文字セット）、`the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3`（tests/oracle.rs）、`a_charf_given_a_value_with_the_interpreter_at_this_database_t0391`（tests/oracle_sjis.rs、NLS_LANG とデータベースがどちらも JA16SJIS）、`a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455`（cobaltite-description）。
- Java はブロックの中で自分の CHAR と CHAR の表に入れ、同じくこの点になります。まだのもの：NLS_LANG がデータベースと違う文字セットのときは、そこでのバインドの大きさが分からないので `measured` でも拒否し、CALL がそのようなスカラーに値を与えうるときも拒否します（[java.md](translation/java.md)）。
- 検索の記録は [evidence.md](evidence/sql.md) の「Pro\*COBOL：PL/SQL ブロックの CHARF、USQ051」にあります。

`USQ052`：Pro\*COBOL の EXEC SQL のブロックで、定数の中のタブと、Micro Focus が 8 桁ごとではない位置に進めるタブ。一般には、タブは次の 8 桁ごとの位置まで進みます。Oracle のサンプル LOBDEMO1.PCO と同じです（GUID-F7E1C804）。Micro Focus（SOURCETABSTOP、HRCDRHCDIRCE）と `cobc` 3.2（実測）は、定数の中でもタブを空白に置き換えますが、先に行を読む Pro\*COBOL も同じことをするかどうかを書いたガイドはありません。そのため定数の中のタブは、どの方言でも既定で拒否します。方言 MF では、SOURCETABSTOP または NOSOURCETABSTOP で別の位置に進むタブも拒否します。拒否するのは行を読むときで、何も実行する前です。

- `measured`：プリコンパイラには測ってよい情報源がない（scope `SQL`）ため、拒否します。
- `unguaranteed`：値は `compiler-tab-stops`。コンパイラがほかの行を読むのと同じように行を読み、プログラムはこの点の警告付きで動きます。
  - MF：SOURCETABSTOP で読み、NOSOURCETABSTOP ではタブを 1 桁とします。
  - GC：`cobc` 3.2 が自分のタブ位置でするのと同じく、次の 8 桁ごと（または `--tab-length`、`--tab-stops`）の位置まで空白で埋めます。
  - IBM と既定の方言：定数の中のタブは x"09" のままです。
- プロジェクトは `[unspecified]` でレベルを指定します。
- Java：`cobaltite java` も同じように行を読み、同じ拒否と同じ警告を出します。
- テスト：`tab_in_a_line_of_a_block_is_point_usq052_hrcdrhcdirce`（crates/cobaltite-rules）、`pro_cobol_tab_in_a_literal_usq052_hrcdrhcdirce` と `pro_cobol_tabs_go_to_stops_of_8_columns_lobdemo1_guid_f7e1c804_guid_0499c071`（apps/cobaltite-cli/tests/input.rs）。
- 対処：[EXEC SQL の行のタブ](using/input/procobol-options.md#procobol-tab)。検索の記録は [evidence.md](evidence/sql.md#procobol-tab-in-sql-text) にあります。

`USQ053`：リトルエンディアンの規則で、EXEC SQL VAR ... IS VARCHAR、VARRAW、LONG VARCHAR、LONG VARRAW の長さフィールドが COMP、BINARY、COMP-4 の項目（そこではビッグエンディアン）であるか、その中にあるものと、Method 4 の `CALL "SQLADR"` のバッファがそうした 2 または 4 バイトの項目で始まる集団項目であるもの。Method 4 の標識変数（この CALL がアドレスを SELDI か BNDDI に入れるもの）がそうした項目か、それで始まる集団項目である場合も同じです（10.2、11-3）。SQLLIB はそれらをマシンのバイト順で読みます（Programmer's Guide 19c、F.1.2、GUID-5EBBE48C）。オプション COMP5 を指定しないときにプリコンパイラがその項目を COMP-5 にするかどうかを説明したマニュアルはありません。[COMP5=YES](using/input/procobol-options.md#procobol-comp5) を指定すると、その対象の項目は COMP-5 になり、動きます（Getting Started for Windows 10.2、2-2）。どのレベルでも、プログラムの実行前に拒否します。

- `measured`：プリコンパイラには測ってよい情報源がありません（scope `SQL`）。`unguaranteed`：値は記録されていません。
- COMP-5、または付録 F がプログラムをビルドするのと同じ `MAKESYN "COMP-5" = "COMP"`（GUID-68A666E6）で、その項目はリトルエンディアンになり、プログラムは動きます（[sql.md](using/input/sql.md)）。
- テスト：`var_length_field_big_endian_usq053_guid_5ebbe48c`（crates/cobaltite-interp/tests/sql/cases.rs：既定レベル、`unguaranteed`、`measured`。BINARY、COMP-4、長さフィールドの一部だけの項目、`$SET MAKESYN "COMP-5" = "COMP"` のもとの COMP の長さ項目。最後のものは動きます）。`CALL "SQLADR"` のバッファは `oracle_method_4_length_fields`、標識変数（項目と集団項目、動く COMP-5 と MAKESYN）は `oracle_method_4_indicators_big_endian_usq053_11_3`（同じ三つのレベル）。
- 検索の記録は [evidence.md](evidence/sql.md#procobol-var-length-field-byte-order) にあります。

`USQ054`：EXEC SQL VAR が VARCHAR、VARRAW、LONG VARCHAR、LONG VARRAW を与えるグループで、「マシンのバイト順の 2 または 4 バイトの 2 進の長さ項目とその後のテキスト」でないもの：項目が一つ、三つ以上、最初の項目が 2 進項目でない、バイト数が違う、またはマシンのバイト順でない。ガイドが述べるのは長さフィールドとテキストフィールドからなるグループだけです（Programmer's Guide 10.2、4-35。19c、4.1.2.11、GUID-98DB158D と 4.1.2.19、GUID-967EC0BE）。既定では、IBM と Micro Focus のどちらの規則でも、プログラムの実行前に拒否します。

- `measured`：プリコンパイラには測ってよい情報源がありません（scope `SQL`）。`unguaranteed`：`raw-bytes`。VAR はホスト変数をアドレスで指すので（19c、VAR、4-38、4-39）、グループのバイトをそのまま使います。長さフィールドもテキストも同じです。
- テスト：`var_group_of_another_shape_usq054`（crates/cobaltite-interp/tests/sql/cases.rs。Java のランタイムも実行します：項目一つのグループ、テキスト二つ、項目三つ、VARCHAR での 4 バイトの項目、LONG VARCHAR での 2 バイトの項目を、IBM と Micro Focus の規則で、既定レベル、`measured`、`unguaranteed` で）と `var_group_of_another_shape_guid_98db158d`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 検索の記録は [evidence.md](evidence/sql.md#procobol-var-length-field-byte-order) にあります。

`USQ057`：Pro*COBOL のプログラムが SQLCA の SQLERRD(1)、(2)、(4) または (6) を、あるいは数字でない添字で SQLERRD を参照する場合です。その記憶域の別の名前で参照する場合も含みますが、SQLCA 全体を転記するか渡すだけの場合は含みません。どの版のガイドもこの 4 つについて "This field is reserved for future use" と書き（Programmer's Guide 19 と 23、8.3.4.5、p. 8-9；日本語版 GUID-FC85E714；8.0.5 から 26 と Precompilers 1.8 も同じ）、SQLLIB がそこに何を残すかはどこにも書かれていません。デフォルトではプログラムの実行前に拒否します。自分の文を持たないプログラムでも同じです。

- `measured`：プリコンパイラには測定してよい情報源がありません（scope `SQL`；Pro*C も情報源ではありません）。そのため拒否します。
- `unguaranteed`：値 `zero`；各文はこの 4 つのフィールドに 0 を残し、この点の警告を出します。
- この点に当たらないもの：そのどれかに値を入れるだけのプログラム（`MOVE 0 TO SQLERRD(1)`）と、SQLCA 全体を転記するプログラム。その転記は 4 つのフィールドの内容をそのまま運びます。SQLERRD(3) と SQLERRD(5) は別のフィールドです。
- Pro*COBOL の SCROLL カーソルは、Db2 だけに当てはまる SQLERRD(1)、SQLERRD(2)（カーソルの行数）の拒否にもう当たりません。
- テスト：`sqlerrd_reserved_for_future_use_usq057`（crates/cobaltite-interp/tests/sql/cases.rs、Java ランタイムも実行：SQLERRD(1)、(2)、(4)、(6) と変数の添字を、デフォルトのレベル、`measured`、`unguaranteed` で、MODE=ORACLE と ANSI、SCROLL カーソル、書き込みだけ、SQLERRD(3)）と `sqlerrd_reserved_for_future_use_guid_fc85e714`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 検索記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ055`：AUTOCOMMIT なし（TRANSACTION=AUTO も ESQLVERSION=2.0 もなし）で ODBC を通して動く OpenESQL の実行が、COMMIT も ROLLBACK も終えていない変更を残して正常に終わること。INIT=PROT がロールバックするのは異常終了のときだけで（ibk1742952485065）、正常終了で何が起きるかはどのページにもありません。`USQ058` と同じく、ページはロールバックを示唆しています。Cobaltite はどのレベルでも変更をロールバックし、デフォルトではそのあと、接続名を挙げたこの点のエラーで実行を終えます。

- `measured`：Micro Focus（スコープ `MF`）には測ってよい情報源がないので、拒否します。
- `unguaranteed`：値 `rollback`。実行はこの点の警告付きで正常に終わります。
- テスト：`a_run_of_openesql_which_ends_in_a_transaction_ibk1742952485065`（crates/cobaltite-rules）、`a_run_which_ends_in_a_transaction_through_odbc_usq055`（crates/cobaltite-interp/tests/sql、`tools/odbc-test.sh` で PostgreSQL を使う。両レベルと、行がコミットされていないこと）、`what_a_run_changed_through_odbc_usq055`（PostgreSQL では行のない UPDATE と DELETE、問い合わせは変更ではなく、書く関数を呼ぶ問い合わせは変更。両レベル）、`what_a_run_may_have_changed_through_odbc_usq055`（問い合わせられない種類、両レベル）。
- 何を変更とみなすか：PostgreSQL の答え（`txid_current_if_assigned`）によります。ほかの種類では最後の COMMIT か ROLLBACK のあとのどの文も行を変えたかもしれず、メッセージがそう言います。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ058`：AUTOCOMMIT なしで ODBC を通して動く OpenESQL で、COMMIT も ROLLBACK も終えていない変更のある接続を DISCONNECT または CONNECT RESET すること。DISCONNECT（iij1742952484981）も CONNECT（bcj1764777205979）も、変更がコミットされるかロールバックされるかを書いていません。COMMIT のない変更が保存されないことは書かれていますが、どの文がそれを終えるかは示されていません（sbt1742952477048）。変更が残る場合にだけ意味を持つ例が 1 つあります（bmh1742952517431）（[根拠](../evidence/sql.md#openesql-open-transaction-at-disconnect)）。デフォルトではどの接続を終える前にも拒否し、`unguaranteed` では変更をロールバックします。その文の前に COMMIT か ROLLBACK を実行するか、`SQL(AUTOCOMMIT)` を使えば、そのような変更は残りません。

- `measured`：Micro Focus（スコープ `MF`）には測ってよい情報源がないので、拒否します。
- `unguaranteed`：値 `rollback`。先に変更をロールバックしてから接続を切り、この点の警告を出します。
- テスト：`connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237`（crates/cobaltite-rules）、`connect_reset_with_changes_through_odbc_usq058`（crates/cobaltite-interp/tests/sql、PostgreSQL を使う。両レベル、行がコミットされていないこと、行のない UPDATE のあとの RESET はこの点でないこと）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ059`：OpenESQL の SQLCODE -19701 または -19702 のあとの SQLERRMC のテキスト。ページはそれぞれに 2 つのテキスト、"NULL connection name" または "Connection name not found"、"Connection name not found" または "Attempt to close non-existent connection" を示し（hqm1742952528237）、どちらがいつ来るかは書いていません。プログラムは、その後で SQLERRM、SQLERRML、SQLERRMC を参照するところでこの点に来て終わります。SQLCA のコピーの中で参照しても同じです。それまでは続行します（[SQLCA 全体](using/input/sql.md#sqlca-全体)）。

- `measured`：Micro Focus（スコープ `MF`）には測ってよい情報源がないので、拒否します。
- `unguaranteed`：値 `by-statement`。接続のない文は "NULL connection name"、接続のない CONNECT RESET と DISCONNECT は "Attempt to close non-existent connection" です。
- テスト：`connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237`（crates/cobaltite-rules）、`texts_of_minus_19701_and_19702_through_odbc_usq059`（crates/cobaltite-interp/tests/sql：データベースなしの -19701、PostgreSQL での -19702、両レベル）、`statements_without_a_connection_through_odbc_hqm1742952528237`（同じ場所：DISCONNECT の -19702、両レベル）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ063`：ODBC 経由の OpenESQL で、結果セットを返す準備済みの文を EXECUTE すること。ページはそのような文を EXECUTE では実行できないと言うだけで（xhp1742952515067、jmt1742952515913）、そのとき何が起こるかは書いていません。既定ではドライバーが実行する前に拒否します。

- `measured`：Micro Focus には実測してよい情報源がないため（スコープ `MF`）、拒否します。
- `unguaranteed`：値 `discarded`。結果セットを破棄し、行があれば SQLCODE を +1 にします。EXECUTE IMMEDIATE と同じです（ezh1742952515167）。点の警告を出します。
- テスト：`dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913`（crates/cobaltite-rules）、`execute_of_a_query_through_odbc_usq063`（crates/cobaltite-interp/tests/sql、PostgreSQL で両方のレベル）。
- 調査記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ064`：ODBC 経由、または答え `other-sql` による OpenESQL の動的 SQL が、ページが持てないとするものを持つこと。そのとき何が起こるかはどのページにもありません。既定ではドライバーに問い合わせるか `other-sql` を使う前に拒否します。

- 場合：SELECT INTO、ホスト変数または注釈を含む PREPARE のテキスト（jmt1742952515913）、SELECT INTO、ホスト変数またはパラメーター マーカーを含む EXECUTE IMMEDIATE のテキスト（ezh1742952515167）、USING のホスト変数の数がパラメーター マーカーの数と違う EXECUTE と準備済みの文のカーソルの OPEN（xhp1742952515067、xth1742952515813）。
- SQLCODE の一覧には -19199 "ESQL Keyword(s) detected in PREPARE/EXECUTE IMMEDIATE statement" と -19313 "Too few host variables" があります（hqm1742952528237）が、キーワードを挙げず、いつ返るかも書いていません。
- `measured`：Micro Focus には実測してよい情報源がないため（スコープ `MF`）、拒否します。
- `unguaranteed`：値 `as-written`。テキストとホスト変数をそのままドライバーに渡し、点の警告を出します。プログラムはドライバーの答え、または `other-sql` の値を受け取ります。
- テスト：`dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913`（crates/cobaltite-rules）、`dynamic_sql_through_odbc_usq064`（crates/cobaltite-interp/tests/sql、PostgreSQL で各場合を両方のレベル）、`dynamic_sql_with_other_sql_usq064`（同じ場所、答えを使う）。
- 調査記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ065`：ODBC 経由の OpenESQL で、PREPARE が文を準備した接続とは別の接続が現在の接続であるときの EXECUTE、または準備済みの文のカーソルの OPEN。どちらの接続で動くかはどのページにもありません。`AT` で宣言したカーソルだけがその接続に切り替わります（DECLARE CURSOR、HRDBRHESQL08）。値が記録されていないので、どのレベルでもドライバーに尋ねる前に拒否します。

- テスト：`sql_points_are_refused_at_every_level`（crates/cobaltite-rules）、`prepared_at_another_connection_through_odbc_usq065`（crates/cobaltite-interp/tests/sql、PostgreSQL で OPEN と EXECUTE を既定と `unguaranteed` で。PREPARE の接続では両方とも動きます）。

`USQ074`：ODBC 経由の OpenESQL の DESCRIBE、DESCRIBE CURSOR または PREPARE INTO で、SQLTYPE か SQLLEN をマニュアルが決めていない列と、DESCRIBE BIND VARIABLES FOR で SQLNAME をどのページも書いていないパラメーター。SQLDA のページは SQLTYPE の値を挙げ（HRDBRHESQL18）、DESCRIBE 文のページは整数と DECIMAL の SQLLEN だけを書いています（BKDBDBDATAS022）。

- 未決：BIGINT の SQLLEN（ページは "1, 2, 4, or 18"）、日付・時刻・タイムスタンプの SQLLEN、浮動小数点の列と長い列、ドライバーが Unicode で返す列（`SQL_WCHAR` など）、ドライバーが NULL を許すか知らない列、DESCRIBE BIND VARIABLES FOR の入力パラメーターの SQLNAME（HRDBRHESQL0C、HRDBRHESQL18）。DESCRIBE CURSOR では、精度を宣言していない、または宣言したかどうかをドライバーが示さない PostgreSQL の NUMERIC の精度と位取りも含みます。SQLLEN は結果の精度と位取りですが（BKDBDBDATAS022）、ドライバーが返すのは既定値の 28 と 6 か、それまでに読んだ行の値です。問い合わせで精度のある NUMERIC に `CAST` すれば解決します。
- 既定：SQLDA に書く前に拒否します。
- `unguaranteed`：値 `by-name`、点の警告付き。ODBC の型と同じ名前の SQLTYPE（ESQL-BIGINT 492、ESQL-REAL 482、ESQL-DOUBLE 480、ESQL-LONGVARCHAR 408、ESQL-WCHAR 1080、ESQL-WVARCHAR 1090、ESQL-WLONGVARCHAR 1100）。SQLLEN は BIGINT で 8、REAL で 4、DOUBLE で 8、文字と文字形式の日付時刻では列の長さ、レコード形式では 6、6、16。NULL を許すか分からないときは奇数の SQLTYPE。パラメーターの SQLNAME はその位置（派生列と同じ、HRDBRHESQL18）。このような NUMERIC では、その時点でドライバーが返す値。
- テスト：`dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913`（crates/cobaltite-rules）、`sqlvars_of_odbc_types_hrdbrhesql18`（crates/cobaltite-description）、`describe_through_odbc_usq074_usq075`（crates/cobaltite-interp/tests/sql、PostgreSQL で BIGINT と DATE を既定と `unguaranteed` で）、`describe_bind_variables_through_odbc_hrdbrhesql0c`（同じく、パラメーターの SQLNAME）、`describe_cursor_of_a_numeric_through_odbc_usq074_bkdbdbdatas022`（同じく、NUMERIC）、`precision_of_a_numeric_through_odbc_bkdbdbdatas022`（crates/cobaltite-description）。

`USQ075`：`BEHAVIOR` も `DESCRIBEDTCHAR` も `DESCRIBEDTREC` も指定しないときの、OpenESQL の DESCRIBE または PREPARE INTO の日付・時刻・タイムスタンプ列。既定についてページの記述が食い違っています。

- DESCRIBE（HRDBRHESQL0C）と DESCRIBEDTREC（GUID-D9FDAD96）は、既定をレコード形式としています。
- BEHAVIOR（HRDBRHSQLO08）は既定を `BEHAVIOR=OPTIMIZED` とし、DESCRIBEDTCHAR（GUID-158F8CE2）は `BEHAVIOR=OPTIMIZED` が `DESCRIBEDTCHAR` を設定するとしています。
- 既定：SQLDA に書く前に拒否します。`unguaranteed`：値 `records`（ESQL-DATE-REC 386、ESQL-TIME-REC 390、ESQL-TIMESTAMP-REC 394）、点の警告付き。
- テスト：`USQ074` と同じ。`DESCRIBEDTREC` か `DESCRIBEDTCHAR` があれば点には当たりません。
- 調査記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ072`：OpenESQL の SET CONNECTION、または文の `AT` が、どの接続でもない名前を指すとき。ページはプログラムが "refers to a connection which does not exist" ときに -19701 と -19702 の両方を挙げ、どちらの 2 つのテキストにも "Connection name not found" があり、どちらが来るかを述べません（hqm1742952528237）。既定では何かを実行する前に拒否します。

- Visual COBOL 3.0 から 12.0（yfj1742952516683、HRDBRHESQL0W）と Enterprise Developer 2.1 から 11.0 の SET CONNECTION のページは、エラーを挙げていません。
- `measured`：Micro Focus には実測してよい情報源がない（スコープ `MF`）ので拒否します。
- `unguaranteed`：値は `minus-19701` です。SQLCODE -19701、"Connection name not found" に、この点の警告を付けます。-19702 のもう一つのテキストは接続を閉じることについてのものだからです。現在の接続はそのままです。
- テスト：`set_connection_to_no_connection_of_openesql_yfj1742952516683`（crates/cobaltite-rules）、`set_connection_through_odbc_yfj1742952516683`（crates/cobaltite-interp/tests/sql、PostgreSQL で、CONNECT の前とあと、両方のレベルで）。
- 調査記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ079`：ODBC 経由の OpenESQL の `SCROLL` や `OPTIMISTIC` が、ドライバーのどのオプションを選ぶか。`SCROLL` は「selects a scroll option, other than FORWARD, that is supported by the driver」、`OPTIMISTIC` は「selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by the driver」です（DECLARE CURSOR、Visual COBOL 12.0 の vrs1742952484075）。ドライバーが複数を持つとき、どれかを述べるページはありません。

- `OPEN` で出会います：DECLARE CURSOR の `SCROLL` や `OPTIMISTIC`、`RO_CURSOR=SCROLL`、`UPD_CURSOR=SCROLL`、`UPD_CONCURRENCY=OPTIMISTIC`。psqlODBC には `KEYSET` と `STATIC` があるので `SCROLL` は出会い、`OPTCC` しかないので `OPTIMISTIC` は出会いません。
- 既定：問い合わせの実行前に拒否します。`measured`：Micro Focus には実測してよい情報源がない（スコープ `MF`）ので拒否します。
- `unguaranteed`：値は `first-supported` で、この点の警告を付けます。`KEYSET`、`STATIC`、`DYNAMIC` のうちドライバーが持つ最初のもの、`OPTCC` は `OPTCCVAL` より先です。
- この点ではないもの：ドライバーが一つだけ持つときはそれを取り、一つも持たないときはどのレベルでも拒否します。
- テスト：`scrollable_cursors_through_odbc_wyi1742952484157`（crates/cobaltite-interp/tests/sql、PostgreSQL で、`SCROLL` を既定、`measured`、`unguaranteed` で）、`scroll_and_optimistic_options_through_odbc_vrs1742952484075`（crates/cobaltite-description、両方の選択）、`option_of_the_driver_of_openesql_vrs1742952484075`（crates/cobaltite-rules）。
- 検索の記録は [evidence.md](evidence/sql.md#openesql-cursor-options-t0539) にあります。

`USQ076`：Pro*COBOL のプログラムが SQLERRD(5)（解析エラーのオフセット）を参照し、その値をガイドが決めていない場合です。ガイドはオフセットを "the SQL statement" の中で数え、解析エラーのない文の後は 0 とします（Programmer's Guide 19、8.3.3.4 "Parse Error Offset"、p. 8-7 と 8-8）。これで決まるところでは Cobaltite が SQLERRD(5) を設定し、次の 3 つの場合にこの点を判断します。拒否のときは、その文の後の SQLERRD(5) は不明です。プログラムは続行し、それを参照するところで終わります。SQLCA 全体のコピーの中で参照する場合も同じです。`run`、コンパイルしたプログラム、Java で同じです（[SQLCA 全体](using/input/sql.md#sqlca-全体)）。3 つの場合：

- Oracle が解析するとガイドが書いていない文："Statements parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT"（10.2、8-20）と、`USQ028` のその他の文（CLOSE、DESCRIBE、LOB の文など）。そのとき Oracle または SQLLIB が SQLERRD(5) を設定するかは分かりません。
- データベースが、プログラムにある文そのものではない別のテキストでオフセットを返す解析エラー。たとえばホスト変数がバインド変数として送られた場合です。プリコンパイラが Oracle に送るテキストはどのガイドにもなく、ODPI-C のオフセットはクライアントが送ったテキストのバイトで数えます。
- データベースがオフセットを返さなかったエラー：SQLLIB のエラー、ホスト表のエラー（そのオフセットは行のオフセット）、PL/SQL インタープリターのエラー。
- `measured`：プリコンパイラには測定してよい情報源がありません（scope `SQL`）。そのため拒否します。
- `unguaranteed`：値 `database-or-zero`；データベースが返したオフセット、返さなかったときは 0 を取り、この点の警告を出します。
- この点に当たらないもの：SQLERRD(5) を参照しないプログラム。値が分かるところでは設定し、それ以外はそのままにします。応答では、`parse-offset` のないエラーは SQLERRD(5) を参照するプログラムを拒否します（[SQL](using/input/sql.md)）。
- テスト：`sqlerrd5_parse_error_offset_8_3_3_4_usq076`（crates/cobaltite-interp/tests/sql/cases.rs、Java ランタイムも実行：`parse-offset` のある応答とない応答、FETCH、CLOSE、COMMIT をデフォルトのレベル、`measured`、`unguaranteed` で、OPEN、書き込みだけ、MODE=ORACLE と ANSI、参照するところでの終了）、`sqlerrd5_through_the_sqlca_8_3_3_4_usq076`（同じファイル：MOVE SQLCA の後にコピーを参照。Java は未対応で、MOVE で終わります）、`parse_error_offset_8_3_3_4_usq076`（crates/cobaltite-rules/tests/unspecified_sql.rs）、`parse_error_offset_in_sqlerrd5_8_3_3_4`（apps/cobaltite-cli/tests/oracle.rs、データベースで `run` と Java：静的な DELETE と EXECUTE IMMEDIATE の ORA-00942、バインド変数のある DELETE（その後に SQLERRD(5) を参照すると拒否）、CONNECT と COMMIT）、`parse_error_offset_without_offset_8_3_3_4_usq076`（同じファイル：ホスト表の INSERT と PL/SQL インタープリターが実行するブロック、つまりオフセットのないエラーを、デフォルトのレベル、`measured`、`unguaranteed` で）。
- 拒否された文の後、ファイルの文はそのファイルの記憶域だけを使います。OPEN、WRITE、CLOSE は続行し、プログラムは SQLERRD(5) を読む所で終わります。WRITE ... ADVANCING SQLERRD(5) LINES でも同じです。`USQ035` の後も同じです（`file_statements_after_sqlerrd5_not_known_8_3_3_4_usq076`、crates/cobaltite-interp/tests/sql/cases.rs。Java ランタイムも実行します）。そのバイトを RELATIVE KEY、RECORD VARYING DEPENDING ON の項目、ASSIGN TO DYNAMIC の項目として使うと、それを読むファイルの文でプログラムが終わります（`file_statements_reading_sqlerrd5_not_known_end_there_8_3_3_4_usq076`、同じファイル）。ほかのファイルの文、READ、REWRITE、DELETE、START、SORT、RELEASE、RETURN と報告書の行も続行します（`file_statements_go_on_while_a_parameter_is_not_known`、同じファイル）。
- EXEC SQL INCLUDE SQLCA だけでは SQLERRD(5) の参照になりません。それだけのプログラムは続行し、SQLERRD(5) を参照するものはデフォルトのレベルと `measured` でそこで終わります。コンパイルしたものも同じです（`parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076`、apps/cobaltite-cli/tests/compile.rs）。
- Java では、Java ランタイムが別のテキストで送った文（ラップするブロック、バイトで送るバインド変数、LONG 列のある問合せ）のエラーの後、プログラムが SQLERRD(5) を参照すると "not supported in Java yet" で拒否します。
- 調査記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ118`：Pro*COBOL のプログラムが、失敗した文の後で SQLERRD(3)（処理した行数）を参照する場合です。ガイドはこれを "undefined, with one exception" とし、例外は表の操作でのエラーです（Programmer's Guide 10.2、8-9；23、8-9）。ガイドには DELETE のエラーの後でこれを調べる段落がありますが（10.2、8-13；23、8-15）、値は述べていません。`USQ119`：正常に終わった CALL、CREATE MATERIALIZED VIEW ... AS SELECT、EXPLAIN PLAN の後で参照する場合で、どの行を数えるかを述べたガイドはありません。

- 拒否のときは、その文の後の SQLERRD(3) は不明です。プログラムは参照するところで終わり、コンパイルしたプログラムも同じです（[エラーの後の SQLERRD(3)](using/input/sql.md#エラーの後の-sqlerrd3)）。
- `measured`：プリコンパイラには測ってよい情報源がないため（範囲 `SQL`）、拒否します。
- `unguaranteed`：`zero` です。プログラムのどこかでこのフィールドを参照していれば、そのような文ごとに警告を出します。失敗した文は何も変えておらず、ほかの文の行についてガイドは述べていないからです。
- この点ではないもの：ORA-01405（`USQ032`）とホスト表の SQL-02112（`USQ035`）。ホスト表のエラーで、それより前の行数が分かるか、応答に `row-count` か `rows` が要るもの。CREATE TABLE ... AS SELECT。処理した行数を数えるので（Pro*COBOL 10.1 と 11.1 の README、bug 414298）、応答に `row-count` が要ります。行を処理しない文（0）。SQLERRD(3) に値を入れるだけのプログラム。
- 記述子や LOB の文、ALLOCATE など、SQLLIB だけが実行する文は、前の値をそのまま残します。どちらの点に当たるかはまだ決まっていません。
- テスト：`rows_processed_after_a_failure_are_undefined_8_9_usq118`、`rows_processed_by_call_and_create_as_select_8_9_usq119`、`rows_processed_after_a_definition_statement_a_reading_the_manuals_do_not_tell`（crates/cobaltite-interp/tests/sql/cases.rs、Java ランタイムも実行します：すべてのレベル）、`rows_processed_not_known_stop_a_compiled_program_8_9_usq118_usq119`（apps/cobaltite-cli/tests/compile.rs）、`sqlerrd3_not_known_usq118_usq119`（登録簿）。
- 検索の記録は [evidence.md](../evidence/sql.md#procobol-exec-sql-points) にあります。

`USQ056`：PL/SQL インタプリタまたはデータベースが実行する PL/SQL ブロックが、テキストのバインド変数にクライアントのバインドより長い値を与え、NLS_LANG がデータベースと異なる文字セットのとき。どちらもこの変数を、入る値に合わせた大きさの VARCHAR2 としてバインドします。`PIC X` の宣言の長さのほうが長ければ、その長さに合わせます（最大 32767 バイト）：そのバイト数が NLS_LANG の文字セットの 8191 文字に収まれば 8191 文字、そうでなければ 32767 バイト、それも超えれば ODPI-C の動的なバッファーで、データベースは LONG として受け取り、インタプリタは拒否します。しかし PL/SQL がそれをどの大きさにするか、長い値がどうなるかを書いたマニュアルはありません（OCI Programmer's Guide 19c、GUID-2A4C92CD）。既定ではブロックの後、どのホスト変数にも値が入る前に拒否します。`measured` では Oracle Database Free 23.26.4 と同じように切り、この点を名指す警告を出します。

- AL32UTF8 と JA16SJIS のデータベースで NLS_LANG を各文字セットにして Oracle Database Free 23.26.4 で実測：値はクライアントのバインドのバイト数に収まる文字単位で切られ（JA16SJIS で 16382 バイト、US7ASCII で 8191）、エラーにはなりません（[interpreters.md](using/input/interpreters.md#plsql-インタープリター)）。
- データベースそのものを通すとき（`plsql = "database"`）、Cobaltite に見えるのは Oracle が返した値だけです。その変数のクライアントのバインドから NLS_LANG の 1 文字分を引いたバイト数より長い値（US7ASCII では、入った値と `PIC X` の宣言の長さがどちらも 8191 バイト以内なら 8190 バイトより長い値、どちらかがそれより長ければ 32766 バイトより長い値）は切られた値かもしれないので、ブロックの後でこの点になります。それより短い値は切られておらず、そのまま実行します。入った値が 32767 バイトを超える変数は動的なバッファーを持ち、ブロックが与えた値をそのまま受け取るので、この点にはなりません（tests/oracle.rs の `a_text_bind_sized_to_its_value_guid_2a4c92cd` の 40000 バイトの `give`。Java はそのようなブロックを実行前に拒否します）。`measured` では Oracle が返した値を使います。
- Java も同じです。JDBC ドライバーは値全体を返すので、Java は OCI と同じように切ってから（NLS_LANG にない文字は置換文字の 1 バイトとして数えます）この点で判断します。ブロック内のテキストのローカル変数は OCI を通したときに PL/SQL が持つバイト数を持つので、それより長い値は Java でも ORA-06502 になります。プロシージャがそのバイト数より長い値を返す CALL は、run（ODPI-C が DPI-1037 と ORA-01406 を返します）も Java も同じメッセージで拒否します。
- ブロック内の VARCHAR2 のホスト表の要素もこの点です。データベースの経路はそれを VARCHAR2(8000) の PL/SQL 表として、要素か宣言の長さがもっと必要なら 32767 バイトの表としてバインドし、NLS_LANG がほかの文字セットのとき、Oracle はそれより長い要素を NLS_LANG の最も幅の広い文字の 8000 倍のバイト数に収まる文字までエラーなしに切ります（US7ASCII で 8000 バイト、JA16SJIS で 16000、UTF8 で 24000、AL32UTF8 で 32000）。同じ文字セットでは切りません。バインドと同じだけ長い要素はブロックの後でこの点になり、run と Java で同じです（`a_text_bind_cut_in_a_host_table_usq056_t0535`、tests/oracle.rs、両方のレベル）。インタプリタも要素に同じ大きさを与え、同じように切ります（`a_text_bind_cut_in_a_host_table_usq056`、cobaltite-interp、両方のレベル）。
- `unguaranteed`：選択肢はありません。
- この拒否で終わった実行はそれ以上何もコミットしません。ブロックが実行した SQL は、ブロック自身がコミットしていない限り、ほかの拒否と同じくロールバックされます。
- テスト：`a_text_bind_cut_usq056` と `a_text_bind_cut_once_for_each_element_usq056`（cobaltite-interp、両方のレベル。後者はホスト表の要素ごとに 1 回ずつ実行される動的 SQL）、`a_text_bind_cut_by_the_interpreter_usq056`（tests/oracle.rs、両方のレベル、拒否の後にブロックが挿入した行が残らないこと）、`a_text_bind_cut_usq056_with_the_database_t0506`（tests/oracle.rs：データベースの経路で 8192 バイトと 8191 バイトを両方のレベルで、ホスト表のあるブロックと CALL でも、8190 バイトは拒否しないこと、PL/SQL のバインドを超える CALL。run と Java）、`a_text_bind_of_a_block_has_the_declared_length_t0571`（tests/oracle.rs：`PIC X(32767)` に 32767 バイト、両方のレベル、run と Java）、`a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd`（cobaltite-java：大きさと Java の検査）、`a_text_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd`（登録表）。
- 検索の記録は [evidence.md](evidence/sql.md#procobol-a-text-bind-cut-usq056-t0455-2026-12-25) にあります。

`USQ068`：データベースを通して（`plsql = "database"`）実行する PL/SQL のブロックが、各国語のバインド変数（PIC N）にクライアントのバインドより長い値を与えます。データベースの経路はそれを、入る値が収まれば接続の UTF-8 で 8191 文字の NVARCHAR2、つまり 32764 バイトとして、収まらなければ ODPI-C の動的なバッファーでバインドし、その大きさも、それより長い値がどうなるかも、どのマニュアルにもありません（OCI Programmer's Guide 19c、GUID-2A4C92CD）。既定ではブロックの後、どのホスト変数も値を受け取る前に拒否し、`measured` では Oracle Database Free 23.26.4 が返した値で続け、この点を示す警告を出します。

- AL32UTF8 と JA16SJIS のデータベースで、NLS_LANG なし、US7ASCII、UTF8、JA16SJIS にして Oracle Database Free 23.26.4 で実測しました。テキストと違い、どの文字セットでも切られます。U+30A2 の 10922 文字（UTF-8 で 32766 バイト）はエラーなしに 10921 文字で戻り、10923 文字と 16383 文字も同じです。NLS_NCHAR なしで接続する US7ASCII の実測テストだけが 16383 文字で 10922 文字を得ました。PIC N に必要な NLS_NCHAR AL16UTF16 を付けた run は、4 つの文字セットのどれでも 10921 文字を得ます。ASCII の 16383 文字はそのまま戻り、16384 文字は ORA-06502 です（PL/SQL の NVARCHAR2 の 32767 バイト）。
- Cobaltite に見えるのは Oracle が返した値だけです。UTF-8 で 32760 バイト（バインドから最も幅の広い文字を引いた数）より長い値は切られたものかもしれないのでこの点になり、それより短い値は切られていないので実行します。入った値が 32764 バイトを超える変数は動的なバッファーを持ち、この点にはなりません。Java はそのような値を何も送る前に拒否します。
- Java は既定で同じメッセージで拒否します。メッセージが示すのは戻った長さではなく 32760 バイトです。JDBC ドライバーは Java に値全体を返すので、`measured` では Java が UTF-8 の 32764 バイトに収まる文字まで切ります。これは NLS_LANG が AL32UTF8、US7ASCII、UTF8、JA16SJIS のときの run の結果と同じです。NLS_LANG が実測していないほかの文字セットのとき、Java はブロックの後、ホスト変数が値を得る前にその値を拒否します（"not supported in Java yet"）。ブロック内の各国語テキストのローカル変数は、OCI を通したときの PL/SQL と同じく 16383 文字の NVARCHAR2 です。
- `unguaranteed`：選択肢はありません。
- テスト：`a_national_bind_cut_usq068_with_the_database_t0535`（tests/oracle.rs：NLS_LANG の 5 つの文字セットで両方のレベル、拒否の後にブロックの行が残らないこと、ASCII の 11000 文字は拒否しないこと、run と Java）、`host_tables_and_national_binds_in_each_character_set_t0535`（実測と、Oracle が切った値をすべて捉えること）、`a_national_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd`（レジストリ）。
- 検索の記録は [evidence.md](evidence/sql.md#procobol-host-tables-and-national-binds-cut-usq056-usq068-t0535-2026-12-25) にあります。

`USQ060` から `USQ062`：量が 0 より大きい LOB COPY と LOAD FROM FILE で、書き込み先が READ ONLY で開いた表の LOB であるもの、取得した文がその行をロックしなかった（FOR UPDATE）LOB であるもの、または READ ONLY で開いた一時 LOB であるもの。ガイドはどれもエラーとするだけで、どのエラーかは書いていません（Pro\*COBOL Programmer's Guide 10.2、13-5、13-15）。対応する DBMS_LOB も同じです（13-4；PL/SQL Packages and Types Reference 19、DBMS_LOB、OPEN GUID-28A86576、Operational Notes GUID-04F68159）。既定では拒否します。`measured` は Oracle Database Free 23.26.4 と同じに動き、警告を出します。`unguaranteed` は選択が記録されていないので拒否します。

| 点 | 文 | Oracle Database Free 23.26.4 |
|---|---|---|
| `USQ060` | 量が 0 より大きい COPY または LOAD FROM FILE、READ ONLY で開いた表の LOB へ | ORA-22294 "cannot update a LOB opened in read-only mode"。LOB は開いたまま、内容も変わりません |
| `USQ061` | 量が 0 より大きい COPY または LOAD FROM FILE、行をロックしていない LOB へ | ORA-22920 "row containing the LOB value is not locked prior to update"。LOB の内容は変わりません |
| `USQ062` | 量が 0 より大きい COPY または LOAD FROM FILE、READ ONLY で開いた一時 LOB へ | ORA-24823 "The write operation is not allowed for read-only LOB"。開いていない BFILE の ORA-22289 より先です。LOB は開いたまま、内容も変わりません |

- データベースを使う `run` が送る DBMS_LOB.COPY と LOADFROMFILE で、SQL\*Plus とプログラムから、CLOB と BLOB について測定しました。
- 測定した順序：量 0（ORA-21560）、次に開いていない BFILE（ORA-22289、`USQ008`）または存在しないファイル、次に READ ONLY、最後にロックです。READ ONLY で開いていて行もロックしていない LOB は `USQ060` です。
- 元に残りがないとき（オフセットが末尾より後、または元が空）の COPY も同じ点で、同じ値を取ります。ガイドは元の末尾に達してもエラーにならないとしか書いておらず（13-10、13-14）、READ ONLY で開いた LOB やロックしていない行はやはりエラーです（13-15、13-5）。DBMS_LOB.COPY は、末尾より後のオフセットの ORA-22994 より先に上のエラーを返しました。ファイルの末尾より後のオフセットからの LOAD FROM FILE は、どのレベルでも先に ORA-22994 を返します：Database Error Messages がこれを挙げており（19、84-38）、LOADFROMFILE は ORA-22294 と ORA-22920 より先にこれを返しました。
- 同じくどのレベルでも拒否するもの：LOB を取得した文がその行をロックしておらず、トランザクションの別の文がロックしたかもしれないとき（FOR UPDATE のない問い合わせ、FETCH、CLOSE、LOB の文、ALLOCATE、FREE、CONNECT、COMMIT、ROLLBACK、SAVEPOINT、DESCRIBE、PREPARE 以外のすべての文）。データベースは LOB を書くときに、どの文がロックしたかにかかわらず行のロックを見ます。FOR UPDATE なしで取得したロケーターは、その行への SELECT ... FOR UPDATE や UPDATE の後なら（取得の前でも後でも）書き込めて、別の行への SELECT ... FOR UPDATE の後では ORA-22920 になりました。COMMIT と ROLLBACK でこの状態は終わり、ROLLBACK TO SAVEPOINT では終わりません。テキストの一部しか分からない動的な文は、ロックしたかもしれない文として扱います。実行時コンテキストはそれぞれ自分の接続を持つので（12-6）、コンテキストとデータベースごとに記録します。
- このような LOB への ERASE、TRIM、WRITE、APPEND は測定していないので、どのレベルでも拒否のままです。
- テキストは NLS_LANG が AMERICAN のときに測定しました。NLS_LANG が別の言語なら `measured` でも拒否します。
- `[database]` と `connect` があるとき、これらの文はデータベースへ送られ、点は判定しません。
- Java も同じで、実行の終わりに警告を出します。
- テスト：`lob_read_only_and_unlocked`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：既定、`unguaranteed`、`measured`、順序、元に残りがないとき、どのレベルでも拒否するもの、ROLLBACK、セーブポイント、2 つのコンテキスト、NLS_LANG が JAPANESE）、`lob_lock_after_a_text_known_in_part_13_5`（同じファイル）、`lob_points_measured_on_oracle_free_13_14_13_16`（crates/cobaltite-rules/tests/unspecified_sql.rs）、`lob_points_measured_usq060_usq061`（apps/cobaltite-cli/tests/oracle.rs：データベース、両レベルの応答、両方の Java）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ067`：COMMIT または ROLLBACK ... RELEASE のあと、CONNECT の前の文。RELEASE は "logs off the database"（Pro\*COBOL Programmer's Guide 10.2、3-11、3-12）、プログラムはデータを問い合わせたり変更したりする前にログオンしなければなりません（3-1）が、そのとき文が何を返すかはどのページにもありません。既定では、応答やデータベースに何かを送る前に拒否します。`unguaranteed` では文を ORA-01012 で終え、何も実行しません。

- 対象の文：実行時に届くすべての文。ただし CONNECT と、メモリの割り当て・解放や記述子とホスト変数の間の値の移動だけをする文は除きます：ALLOCATE、FREE、CONTEXT ALLOCATE、CONTEXT FREE、ENABLE THREADS、ANSI 動的 SQL の記述子の文（Table E-2、E-3）。ENABLE THREADS は最初の実行文でなければならず（12-6）、12-8 の例は CONTEXT ALLOCATE を CONNECT の前に実行しています。宣言、WHENEVER、CONTEXT USE は実行時に届きません。LOB の文は含み、FILE CLOSE ALL も同じです。
- セッションは AT のデータベースと実行時コンテキストごとです：1 つの RELEASE はほかのセッションをログオンしたままにし、それへの CONNECT で再びログオンします。LOB の文も AT を取ります（E-42〜E-50）。FETCH、CLOSE、GET NEXT RESULT SET には AT がなく、OPEN と同じくカーソルの DECLARE のデータベースに属します（3-5）。
- `measured`：SQLLIB は Oracle Database Free で測定できないので拒否します。
- `unguaranteed`：値 `ora-01012`：SQLCODE -1012、SQLSTATE 72000（Table 8-4、8-23〜8-26）、SQLERRMC "ORA-01012: not logged on" と、点の警告。Oracle Database Error Messages（8.0.5 15-73、19 と 21 72-15）はその原因を "A host language program issued an Oracle call ... without being logged on to Oracle" としています。テキストは NLS_LANG が AMERICAN のときのもので、別の言語ではどのレベルでも拒否します。
- データベースがあるときも応答のときと同じで、何も送りません。
- Java も同じで、実行の終わりに警告を出します。
- テスト：`statements_after_release_3_11_3_12`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：既定、`measured`、`unguaranteed`、NLS_LANG が JAPANESE、まだ実行する文、AT、LOB の文の AT、別のデータベースのカーソルの FETCH と CLOSE、実行時コンテキスト）、`statement_after_release_3_1_3_11_3_12`（crates/cobaltite-rules/tests/unspecified_sql.rs）、`a_statement_after_release_usq067`（apps/cobaltite-cli/tests/oracle.rs：データベース、両レベル、JDBC の Java）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ077`：Pro\*COBOL の開いていないカーソルの FETCH と、一度も開いていないカーソルの CLOSE。"You cannot fetch from a closed cursor"（Pro\*COBOL Programmer's Guide 10.2、5-11；E-10）ですが、そのような FETCH が何を返すかはどのページにもありません。カーソルが何で閉じたかにかかわらず、既定では応答やデータベースに渡す前に拒否します。OPEN が[先読みした行](using/input/databases.md#先読みする行)のエラーを受けたときは、メッセージに `PREFETCH` が入ります。

- 対象の文：一度も開いていない、最後の OPEN が失敗した（前に開いていた場合も同じ）、CLOSE で閉じた、またはプリコンパイラ・オプションのとおり COMMIT か ROLLBACK で終了したカーソルの FETCH（3-11、3-12、14-11；CWH_SQL99、11.2 What's New xxvii）；一度も開いていない、または OPEN が失敗したカーソルの CLOSE。
- 決まっているので点ではないもの：CLOSE、COMMIT または ROLLBACK で閉じたカーソルの CLOSE は、MODE=ORACLE または ANSI13 では 0、MODE=ANSI または ANSI14 では SQL-02114、SQLSTATE 24000 で終わります。SQL-02114 は "a cursor that was already CLOSEd with MODE={ANSI|ANSI14}" のエラーで、"A CLOSEd cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}" です（Oracle Database Error Messages 19 154-2、21 158-2；G 14-22；Table 8-4、8-24；Precompilers 1.8、Table 6-4：MODE=ORACLE では "no error"）。
- ほかに点ではないもの：RELEASE で解放したカーソル（どのレベルでも拒否）；COMMIT か ROLLBACK で終了した FOR UPDATE または CURRENT OF のカーソルの FETCH。その "Fetch out of Sequence error" はデータベースが返します（3-16）；REQUEST BEGIN または END で終了したかもしれないカーソル。これらは応答を取るか、データベースに渡します。
- MODE=ANSI または ANSI14 では、一度も開いていないカーソルの CLOSE をどのレベルでも拒否します：そのカーソルを閉じていると呼ぶページがなく、SQL-02114 も 0 も推測になるからです。
- `measured`：これらの文に答える SQLLIB は Oracle Database Free で測定できないので拒否します。
- `unguaranteed`：値 `ora-01001` と、点の警告。Cobaltite が以前していたことをします：
  - データベースでは FETCH は SQLCODE -1001、SQLSTATE 24000（Table 8-4、8-24）、"ORA-01001: invalid cursor"（Oracle Database Error Messages 19 72-13、21 72-14）で終わります。データベースには問い合わせず、Cobaltite が返します。テキストは NLS_LANG が AMERICAN のときのもので、ほかの言語ではその FETCH をどのレベルでも拒否します。
  - データベースでは CLOSE は 0 で終わります。
  - 応答では記述の応答を使います。応答がなければ文はまだそれを必要とします。
- Java も同じで、実行の終わりに警告を出します。
- テスト：`statements_on_a_closed_cursor_usq077_5_11_e_10`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：各原因を既定と `measured` で、失敗した OPEN、CLOSE_ON_COMMIT=YES の COMMIT と ROLLBACK、FOR UPDATE、MODE=ORACLE、ANSI13、ANSI、ANSI14 での CLOSE のやり直し、RELEASE、`unguaranteed`）、`closed_cursor_statement_5_11_e_10`（crates/cobaltite-rules/tests/unspecified_sql.rs）、`statements_on_a_closed_cursor_usq077`（apps/cobaltite-cli/tests/oracle.rs、データベースでの `run` と Java：既定、`unguaranteed`、NLS_LANG が JAPANESE）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ080`：CLOSE_ON_COMMIT を指定しない MODE=ANSI14 または ISO14 で、COMMIT や ROLLBACK が Pro\*COBOL のカーソルを閉じたかどうか。8.0 以降のどのガイドでもページどうしが食い違います。そのカーソルの次の OPEN、FETCH または CLOSE は、応答やデータベースに渡す前に、既定で拒否します。

- 閉じる："If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed"（Pro\*COBOL Developer's Guide 26、3.6、LNPCB-GUID-F6D78EC6）。ROLLBACK も同じです（3.7、LNPCB-GUID-C323E4D2）。
- 開いたまま：MODE=ANSI14 は CLOSE_ON_COMMIT=NO を設定し（Table 14-1、LNPCB-GUID-B8F5D2F9）、それは FOR UPDATE と CURRENT OF のカーソルだけを閉じます（14.8.6、LNPCB-GUID-839B1E64）。
- 違いが出る理由：開いているカーソルの OPEN は SQL-02117、行を FETCH できるのは開いているカーソルだけ、閉じたカーソルの CLOSE は SQL-02114 です。
- データ定義文はコミットするので、その後も同じです。
- 決まっているので点ではないもの：
  - プログラムに効く CLOSE_ON_COMMIT=YES または NO。つまり MODE と同じ層か、より上の層で指定したもの。
  - MODE=ANSI（閉じる）、MODE=ANSI13 と MODE=ORACLE（開いたまま）。
  - FOR UPDATE または CURRENT OF のカーソルと、WITH HOLD のカーソル：どちらの読み方でも同じです（CWH_SQL99=NO での ROLLBACK は別で、この点です）。
  - COMMIT の前に閉じたカーソル、または RELEASE が解放したカーソル。
- `measured`：カーソルを閉じるのはデータベースではなく SQLLIB なので、Oracle Database Free では分からず、拒否します。
- `unguaranteed`：値 `closed` と、点の警告。Cobaltite は MODE=ANSI と同じく第 3 章に従います：OPEN はカーソルを開き、CLOSE は SQL-02114、FETCH は `USQ077` です。
- Java も同じで、実行の終わりに警告を出します。
- テスト：`cursor_after_commit_with_mode_ansi14_usq080`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：COMMIT、ROLLBACK、CREATE の後の OPEN、FETCH、CLOSE を既定、`measured`、`unguaranteed` で、および決まっている場合）、apps/cobaltite-cli/tests/oracle.rs の同名のテスト（データベースでの `run` と Java）、`ansi14_close_on_commit_lnpcb_guid_f6d78ec6`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 検索の記録は [evidence.md](evidence/sql.md#procobol-ansi14-close-on-commit-t0574) にあります。

`USQ081`〜`USQ088`：ODBC 経由の OpenESQL で、ホスト変数に合わせて値を切り詰めるとき、ホスト テーブル、`COMP-1` への倍精度数。ページは通常の場合を述べ、これらを決めていません。どれも出会った所で、ホスト変数が変わる前に拒否しますが、`USQ086` は `unguaranteed` で 0 と 00000 を取り、`USQ085` は廃止しました。

- `USQ081`：切り詰めたテキストやバイナリ値の標識変数（The SQLCA Data Structure、Visual COBOL 12.0 の iaf1742952518103、11.0 の GUID-54084BF1）。
- `USQ082`：ASCII でなく切り詰めるテキスト。文字がまるごと収まらないことがあります。
- `USQ083`：そのような切り詰めの後の `SQLERRMC`。メッセージはドライバーのものですが（fne1742952527671）、値を切り詰めたのはドライバーではなく Cobaltite です。プログラムはそのテキストを参照するところで終わります。
- `USQ084`：ほかの SQLCODE や警告と重なる切り詰め。2 行の `SELECT INTO` の +1、`21000`、`SQLWARN4` や、`FETCH` の同じ行にある標識変数のない NULL などです。
- `USQ086`：ホスト テーブルへの `SELECT INTO` が、処理する要素より少ないが 0 でない行を見つけるもの（SELECT INTO、HRDBRHESQL0T）。SQLCODE を示すページはありません。`unguaranteed` では 0 と 00000 を取り、警告はありません。`sqlcode` を示す記述の答えはその終わり方を保ちます。`USQ085`（より多くの行）はページで決まり、廃止しました（下記）。
- `USQ087`：ホスト テーブルの要素のあるセットでのドライバーのエラー。それより前のセットは実行済みです（`PARAMARRAY`、HRDBRHSQLO0V）。エラーはドライバーがそのセットを実行して初めて出るためです。
- `USQ088`：`COMP-1` のホスト変数に入る浮動小数点の列が `COMP-1` の最大値を超えるもの（HRDBRHESQL0T：ホスト変数は「代入される値と互換性がなければならない」）。
- 値なし：`measured` は情報源がなく（範囲 `MF`）、`unguaranteed` は選択がないので、`USQ081`〜`USQ084`、`USQ087`、`USQ088` はどのレベルでも拒否します。`USQ086` は `unguaranteed` で 0 と 00000 を取り、警告はありません。
- テスト：`host_tables_through_odbc_hrdbrhesql0k` (`USQ084`, `USQ086`, `USQ087`), `texts_cut_through_odbc_iaf1742952518103` (`USQ081` to `USQ084`), `binary_columns_through_odbc_guid_54084bf1` (`USQ081`), `floating_point_through_odbc_uie1742952528511` (`USQ088`)（crates/cobaltite-interp/tests/sql/cases.rs、ODBC 経由で PostgreSQL、既定と `unguaranteed`）、`select_into_host_tables_fewer_rows_usq086`（答え、インタープリターと Java、既定、`measured`、`unguaranteed`）、`openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 検索記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ089`：OpenESQL のホスト テーブルへの `FETCH` が行を取得したが、処理する要素（テーブルの大きさと `FOR` の小さい方）より少ないもの。FETCH（Visual COBOL 11.0 の HRDBRHESQL0I）は「取得できる行がこれ以上ない場合」を 100、`SQLERRD(3)` を「実際に取得した行の数」としていますが、この場合の SQLCODE も、何行か取得した後にエラーで止まったときにテーブルが何を受け取るかも、示すページはありません。

- 出会った所で、テーブルが何かを受け取る前に拒否します。入力の記述の `OPEN` の行からのとき、ODBC 経由で行の終わりやドライバーのエラーによるときです。記述の答えはその `sqlcode` で示し、そのときは必須です。
- 値なし：`measured` は情報源がなく（範囲 `MF`）、`unguaranteed` は選択がないので、どのレベルでも拒否します。
- テスト：`cursors_of_open_esql`（インタープリターと Java）、`fetch_into_host_tables_through_odbc_hrdbrhesql0i`（ODBC 経由で PostgreSQL）（crates/cobaltite-interp/tests/sql/cases.rs、既定と `unguaranteed`）、`openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 検索記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ091`：OpenESQL の `SET :h = OPTION ...`。ページは `OPTION` をオプションと値を付けて描き、`set :myhostvar option date EUR` を例としますが、何を返すかを述べるのは `CURRENT CONNECTION` と `CURRENT DATABASE` だけです（SET host_variable、Visual COBOL 12.0 の dvh1742952516867）。ホスト変数が何を受け取るか、オプションが設定されるかは書いていません。

- ODBC 経由のデータベースで、接続があってもなくても出会い、ホスト変数が何かを受け取る前に拒否します。記述の答えを使うときは、その答えが示します。
- 値なし：`measured` には情報源がありません（範囲 `MF`）。`unguaranteed` にはあえて選択を置きません。ホスト変数の値は作りごとになり、オプションが設定されるかどうかはあとの文の日付と時刻の読み方を決めますが、近いことを述べるページもないためです。
- テスト：`set_host_variable_to_option_through_odbc_dvh1742952516867`（crates/cobaltite-interp/tests/sql）、`set_option_and_get_diagnostics_of_openesql_dvh1742952516867_ykl1742952515265`（crates/cobaltite-rules）。
- 検索記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ092`：OpenESQL の `GET DIAGNOSTICS` が、ページの書いていないところで何を返すか（Visual COBOL 12.0 の ykl1742952515265）。ページが定めるものは実行します（[openesql.md](using/input/openesql.md#odbc-を通して動くもの)）。この点はその残りです：

- その前に文がないとき。
- エラーで終わった文、`INSERT`、`UPDATE`、`DELETE`、`FETCH` 以外の文、結果セットが破棄された文のあとの `ROW_COUNT`。
- SQLCODE が 0 でもドライバーのレコードのものでもない文（OpenESQL 自身のエラー、切り詰めた値、行なし）のレコード。`ERRORMAP` があっても同じです。`ERRORMAP` が変えるのはドライバーのレコードです（"also applies to GET DIAGNOSTICS statements"、SQL Error Mapping、rzl1742952189757）。
- 存在しないレコード。
- 前の文が `NOT FOUND`、エラー、警告で終わったときの、`GET DIAGNOSTICS` のあとの `WHENEVER`：`GET DIAGNOSTICS` はその SQLCODE を残し、`WHENEVER` が再びそれに従うかをどのページも述べていません（11.0 の HRDBRHESQL12）。どちらにしても成り立たないほかの条件の `WHENEVER` と、`CONTINUE` はこの点に出会いません。

`WHENEVER` はそのあとですが、ほかはすべてホスト変数が何かを受け取る前に拒否します。

- 値なし：`measured` には情報源がありません（範囲 `MF`）。`unguaranteed` にはあえて選択を置きません。`ROW_COUNT`、`NUMBER`、SQLCODE、SQLSTATE はプログラムが判断に使うもので、作りごとの値は気づかれないまま誤った道に進ませます。`WHENEVER` が再び働くかどうかは、どの段落が動くかを決めます。
- テスト：`whenever_after_get_diagnostics_hrdbrhesql12`（crates/cobaltite-description）、`get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`、`get_diagnostics_through_odbc_ykl1742952515265`（crates/cobaltite-interp/tests/sql、2 つ目は PostgreSQL を使用）、`set_option_and_get_diagnostics_of_openesql_dvh1742952516867_ykl1742952515265`（crates/cobaltite-rules）。
- 検索記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ094`：正常に終わった文のあとの、OpenESQL の `GET DIAGNOSTICS` の `MESSAGE_TEXT`。"In most cases when a statement executes successfully, only one record is generated" とあり、ページの例は各レコードのメッセージを表示しますが、その 1 つのメッセージが何かを述べるページはありません（Visual COBOL 12.0 の ykl1742952515265）。

- 既定：ホスト変数が何かを受け取る前に拒否します。`measured` には情報源がありません（範囲 `MF`）。
- `unguaranteed`：警告を出して `spaces`（空白）。正常に終わった文のあと、ドライバーはレコードを返さず、メッセージもありません。メッセージを消すエラー マップも空白にします（rzl1742952189757）。ページの例のループが動きます。
- テスト：`get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`（crates/cobaltite-interp/tests/sql）、`message_of_get_diagnostics_after_success_ykl1742952515265`（crates/cobaltite-rules）。
- 検索記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ098`、`USQ099`、`USQ100`：OpenESQL の日付と時刻の `SET OPTION`。ページは `DATE`、`TIME`、`DATEDELIM`、`TIMEDELIM`、`TSTAMPSEP`、`DETECTDATE` を値とともに描き、残りは指令の各ページに任せています（Visual COBOL 12.0 の zao1742952516965）。動くものは [openesql.md](using/input/openesql.md#日付と時刻の-set-option) にあります。

- `USQ098`：それらの指令のように自分のソース ファイルに効くのか（"Behavior at run time: Source file"）、実行単位全体に効くのか。文が受け取るか送る日付、時刻、タイムスタンプがそれによって変わるとき、何かを渡す前に拒否します。どちらでも同じなら拒否しません。`unguaranteed`：`source-file`。
- `USQ099`：指令が `ODBC` 以外の形式を示しているときの `DATE DEFAULT` と `TIME DEFAULT`。文を実行する前に拒否します。`unguaranteed`：`directive`。`SET TRACELEVEL DEFAULT` が "Resets the trace setting to the value set by the SQL TRACELEVEL directive" とされているためです（dkf1742952517148）。
- `USQ100`：`TIME EXTERNAL`。`TIME` のページにはありません（lnr1742952483182）。あえて値を置きません。形式が作りごとになるためです。
- `measured` には情報源がありません（範囲 `MF`）。
- テスト：`set_option_in_another_source_file_zao1742952516965_usq098`、`set_option_of_dates_refused_zao1742952516965_usq099_usq100`（crates/cobaltite-interp/tests/sql、インタープリターと Java）、`options_diagnostics_and_for_of_openesql_zao1742952516965_bkdbdbhostu002`（crates/cobaltite-rules、次の 3 点も含みます）。
- 検索記録は [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24) にあります。

`USQ101`：行や列のないレコードについて、OpenESQL の `GET DIAGNOSTICS` の `ROW_NUMBER`、`DB2_ROW_NUMBER`、`COLUMN_NUMBER` が返すもの（Visual COBOL 12.0 の ykl1742952515265）。

- 既定：ホスト変数が何かを受け取る前に拒否します。`measured` には情報源がありません（範囲 `MF`）。
- `unguaranteed`：警告を出して `odbc`、つまり `SQLGetDiagField` の数（なければ -1、ドライバーがわからなければ -2）。
- テスト：`get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`、`dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265`（crates/cobaltite-interp/tests/sql）。

`USQ102`：`SET OPTION APPLICATION` か `HOST` のあとの、接続文字列自身もアプリケーションかワークステーションの名前を持つ、ODBC 経由の `CONNECT`（Visual COBOL 12.0 の zao1742952516965、bcj1764777205979）。どちらが渡されるかを述べるページはありません。

- どのレベルでも、ドライバーに尋ねる前に拒否します。あえて値を置きません。データベースがその名前で権限を与えたり記録を付けたりすることがあるためです。
- テスト：`application_of_connect_through_odbc_zao1742952516965`（crates/cobaltite-interp/tests/sql、PostgreSQL）、`application_and_host_of_set_option_zao1742952516965`（crates/cobaltite-description）。

`USQ103`：`FOR` が 0 以下の OpenESQL の文の SQLCODE。FOR 句の変数の値が 0 以下なら行は処理されませんが（ホスト配列、Visual COBOL 11.0 の BKDBDBHOSTU002）、そのときの SQLCODE を示すページはありません。

- 既定：何かを実行する前に拒否します。`measured` には情報源がありません（範囲 `MF`）。
- `unguaranteed`：警告を出して `100`、SQLSTATE は `02000`、`SQLERRD(3)` は 0 で、行の見つからない文と同じです。答えも使わず、データベースにも尋ねません。
- ODBC 経由で接続がなければ、ほかの文と同じく -19701 です。
- テスト：`for_of_zero_or_less_bkdbdbhostu002_usq103`、`for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002`（crates/cobaltite-interp/tests/sql）。

`USQ110`：レベル 49 の 2 項目からなる集団項目を、バイトがテキストでないとき、またはバイナリ列に、静的な文が ODBC 経由で送るとき。ページはこの集団項目を `VARCHAR` の形（Visual COBOL 12.0 の xmk1742952487196）としても `VARBINARY` の形（`varbin-field3`、tvg1742952540748）としても挙げています。後者のページは、バイナリ列にデータを入れる方法として、動的 SQL 文、`ALLOWNULLCHAR`、SQL TYPE のホスト変数を挙げます。それらを使わない静的な文が何を送るかを述べるページはありません。

- バイナリ列に送るテキスト（`SQLDescribeParam` から分かります）は、文を実行する前に拒否します。PostgreSQL では、逆斜線のない ASCII は列が同じバイトを受け取るので送ります。
- 文字の列に送るテキストは `VARCHAR` として送ります。x"00" を含むバイトや UTF-8 でないバイトは、どのレベルでも、ドライバーに尋ねる前に拒否します。
- `EXECUTE` と `OPEN` の `USING`、`ALLOWNULLCHAR` があるとき、`SQL TYPE IS VARBINARY(n)` では、そのまま送ります。
- テスト：`level_49_group_through_odbc_tvg1742952540748`、`level_49_text_into_binary_columns_through_odbc_tvg1742952540748`（crates/cobaltite-interp/tests/sql、PostgreSQL、既定のレベルと `unguaranteed`）。

`USQ111`：EXEC SQL の文が実行されたあとに始まるプログラム、または `ENTRY` のあるプログラムの、OpenESQL の `INIT`。`INIT` は「the first SQL program executed in a run unit」のためのもので（Visual COBOL 12.0 の ibk1742952485065）、それ以外のときに接続がどうなるかを述べるページはありません。

- あとから始まるプログラムは、その開始の箇所で、文を実行する前に拒否します。`ENTRY` のあるプログラムは何も動く前に拒否します。どちらもすべてのレベルで拒否します。
- テスト：`init_in_a_later_program_usq111_ibk1742952485065`（crates/cobaltite-interp/tests/sql、既定のレベルと `unguaranteed`）。

`USQ112`：カーソルのない `CALL` や `EXECSP` に結果セットを返すストアド プロシージャ。「You must first declare it using the DECLARE CURSOR statement」とあり（Visual COBOL 12.0 の yiw1742952217328）、カーソルのないプログラムが何を得るかを述べるページはありません。

- プロシージャが動いたあとで初めて分かります。どのレベルでも実行はそこで終わります。プロシージャの変更は `AUTOCOMMIT` があれば残り、なければロールバックし、メッセージがそれを述べます。
- PostgreSQL は `OUT` と `INOUT` のパラメーターの値を 1 行で返します。その行はここでは結果セットに数えません。2 行以上のとき、または行がないときは結果セットで、集合を返す関数の `:N = CALL` でも同じです。
- テスト：`result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l`（crates/cobaltite-interp/tests/sql、PostgreSQL、既定のレベルと `unguaranteed`）、`changes_of_procedures_through_odbc_hrdbrhsqlo06`。

`USQ113`：同じ集団項目のテキストに逆斜線か ASCII でない文字があり、動的 SQL または `ALLOWNULLCHAR` のある文で送るときに、パラメーターがバイナリかどうかをドライバーが教えない場合。この 2 つはバイナリ列にデータを入れる方法で（Visual COBOL 12.0 の tvg1742952540748）、集団項目は `VARCHAR` の形でもあります（xmk1742952487196）。そのとき何を送るかを述べるページはありません。

- 型が分からないのは、ドライバーを確かめていない `kind = "mysql"` のときと、`SQLDescribeParam` が ODBC にない型を返すとき、または文そのもののエラー以外の理由で失敗するときです。文そのもののエラーは、その SQLCODE になります。
- 既定：文を実行する前に拒否します。`measured` には情報源がありません（範囲 `MF`）。
- `unguaranteed`：`varchar`。警告を出して、テキストを `VARCHAR` として送ります。バイナリ列には別のバイトが入ることがあります。
- `ALLOWNULLCHAR` のない静的な文は、どのレベルでもテキストを `VARCHAR` として送り、この点には含まれません。
- テスト：`level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196`（crates/cobaltite-interp/tests/sql、`kind = "mysql"` で PostgreSQL に接続、既定のレベル、`measured`、`unguaranteed`）。

`USQ114`：呼び出しのカーソルの `CLOSE` で、呼び出しが戻り値と出力パラメーターのために返した行がないか、2 行以上ある場合。`CLOSE` はそのホスト変数を更新しますが（OPEN、Visual COBOL 11.0 の HRDBRHESQL0L）、そのとき何が入るかを述べるページはありません。

`USQ135`：OpenESQL の `SQL TYPE IS TIMESTAMP-RECORD` か `TIMESTAMP-OFFSET-RECORD` のホスト変数が 0 でない小数秒を受け取る場合。項目 `-FRAC` は "right justified when returned from a SELECT or FETCH statement"（Visual COBOL 12.0 の rkz1742952528124）ですが、何桁かを述べるページはありません。`unguaranteed` の値は `digits-of-the-value`、つまり値が持つ桁で、.678 は 678、.678000 は 678000 になり、点の警告が出ます。

`USQ136`：`SQL TYPE IS TIMESTAMP-OFFSET-RECORD` のホスト変数が、`-02:30` のように UTC より前で分のあるオフセットを受け取る場合。時も分も `PIC S9(4) COMP-5` ですが（Visual COBOL 12.0 の iht1742952544101）、`-TZ-MIN` にも符号が付くかを述べるページはありません。`unguaranteed` の値は `sign-of-the-hour` で、`-02:30` は -2 と -30、`-00:30` は 0 と -30 になり、点の警告が出ます。SQL Server の ODBC ドライバーは `SQL_SS_TIMESTAMPOFFSET_STRUCT` でこのようにしますが、このレコードがその構造体であると述べるページはありません。

- PostgreSQL では、集合を返す関数の呼び出しがそうなります。値は呼び出しが返す行にあります。
- どのレベルでも `CLOSE` で拒否し、ホスト変数は `CLOSE` から何も受け取りません。その前に `FETCH` で行を読めます。`AUTOCOMMIT` がなければ、関数の変更はロールバックします。あれば、そのようなカーソルの `CLOSE` はもともと拒否します。
- 値はありません。最初の行、最後の行、NULL、変更なし、エラーのどれも推測になるためです。
- テスト：`close_of_a_call_with_other_than_one_row_through_odbc_usq114_hrdbrhesql0l`（crates/cobaltite-interp/tests/sql、PostgreSQL、既定のレベルと `unguaranteed`）。

`USQ115`：ページどうしが食い違うか、Oracle のクライアントが知らせないときの、Pro\*COBOL の SQLWARN の個々のフラグ。これらを見ないプログラムは動きます。`run`、コンパイルしたプログラム、Java は、プログラムがそのフラグを見るところで止まり、ほかのフラグが設定されていなければ `WHENEVER SQLWARNING` でも止まります。続けるための文の書き方は[ガイド](using/input/sqlca.md#わからないフラグ)にあります。

- WHERE のない UPDATE と DELETE。静的な文、EXECUTE IMMEDIATE の文、または PREPARE で：SQLWARN4 と SQLWARN5。「SQLWARN(5)」の警告とありますが（Programmer's Guide 10.2、5-8、E-66。9-10 も参照）、名前では SQLWARN5、0 から数えれば SQLWARN4 です。一方 SQLWARN4 は「もう使われていない」とされ、SQLWARN5 は CREATE のためのものです（8-9）。リリース 8.0 では SQLWARN4 で（8.0.5、9-25）、これを設定します。
- INSERT、UPDATE、DELETE、MERGE、CREATE TABLE ... AS SELECT、CREATE MATERIALIZED VIEW（問合せを実行しない BUILD DEFERRED と ON PREBUILT TABLE は除く）の中のグループ関数。準備した文の EXECUTE も同じ：SQLWARN2。無視した NULL を示しますが（8-9）、Oracle Database Free 23.26.4 がクライアントに警告するのは問合せだけです。`COUNT(*)` は除かれ（8-9）、OVER の付いた関数はここではグループ関数ではありません。
- リリース 8.0 でのデータベースの警告：SQLWARN2 と SQLWARN5 は使われていないとしながら（9-20）、何が設定するかも述べています（9-25）。
- エラーのあるオブジェクトをコンパイルしたブロック：SQLWARN5 と SQLSTATE。ブロックの後で頼れるのは SQLCODE と SQLERRM だけです（8-9）。
- Java で、グループ関数のある問合せの行が DBMS_SQL を通るとき（別の文字セットのデータベースの LONG 列など）：SQLWARN2。このとき JDBC は知らせません。
- ほかのフラグが設定されていなければ、SQLWARN0 もともに決まりません。
- `unguaranteed`：`blank`。フラグなし、ブロックの後の SQLSTATE は `00000` で、警告を出します。
- テスト：`flags_of_sqlwarn_in_doubt_usq115_8_9_5_8`（crates/cobaltite-interp/tests/sql、既定のレベル、`measured`、`unguaranteed`）、`flags_of_sqlwarn_which_are_not_known_8_9_5_8_usq115`（apps/cobaltite-cli：run、コンパイル、Java、データベースを使う）。

`USQ116`：Pro\*COBOL の SELECT INTO か FETCH で、ホスト変数が問合せの列より多い場合。「返される項目の数は少ないほう」で SQLWARN3 を設定するとありますが（8-9）、サンプル・プログラム 8 は Oracle のエラーとしています（9-17）。どのレベルでも、ホスト変数に何も入れずに拒否します。テスト：`other_numbers_of_columns_than_host_variables_8_9_9_17`。

`USQ117`：ホスト変数に入らない数値の行（項目により ORA-01455、ORA-01457、ORA-24353、ORA-24355、ORA-01426）、またはテキストが数値でない行（ORA-03400）で終わった FETCH の、次の FETCH。「処理はエラーの原因となった行で止まる」とあり（7-6）、次にどの行が来るかを述べるページはありません。どのレベルでも拒否します。CLOSE して OPEN すれば最初から読めます。

- Oracle Database Free 23.26.4 がどの行から続けるかは、先読みの行数と表の要素数によって変わるため、値はありません。
- テスト：`errors_in_a_row_of_host_tables_7_6_8_6`。

`USQ120`：データベースが文を警告 ORA-24344 "success with compilation error" で終え、その文が手続き、関数、パッケージ、パッケージ本体の静的な `EXEC SQL CREATE` ではない場合。ガイドが SQLWARN5 を述べているのはこれらの文だけです（Pro\*COBOL Programmer's Guide 10.2、8-9。26 まで同じ）。

- そのような文：`CREATE TYPE`、`TYPE BODY`、`TRIGGER`、`CREATE FORCE VIEW`、`ALTER ... COMPILE`、そして `EXECUTE IMMEDIATE` と `PREPARE` のすべてのテキスト。手続きを作るものも含みます。
- 既定では、プログラムはその文のあとで止まります。単位がコンパイルできないことはデータベースの警告でしか分からないため、データベースはその文を実行し、コミットしています。コンパイルできる単位はこの点に達しません。
- `measured`：SQLCODE は 0、SQLSTATE は 01000、SQLWARN0 と SQLWARN5 は "W" で、ガイドにある文と同じです。この点の警告を付けます。Oracle Database Free 23.26.4 で測ったのは、データベースが同じ ORA-24344 を返すことです。Pro\*COBOL がフラグを立てることは、そこからの推論です。
- テスト：`the_warning_of_the_compilation_at_other_statements_8_9`（crates/cobaltite-rules）、`the_units_of_plsql_which_a_program_makes_6_15_8_9`（apps/cobaltite-cli：run、コンパイルしたプログラム、Java、両レベル）。
- 調べた場所は [evidence/sql.md](../evidence/sql.md) にあります。

`USQ121`：行を先読みし、何行かをどのページも述べていないとき、Pro\*COBOL のどの文が行のエラーを受けるか。スクロール可能カーソル、0 以外の MEMFORPREFETCH、1 行の FETCH とホスト表への FETCH の両方があるカーソル、プログラムに FETCH がないカーソルが当たります。エラーがなければ行は同じで、プログラムは動きます。

- 既定では、その行を取り出す FETCH で止まります。`PREFETCH=0` にすれば疑問はなくなります（[先読みする行](using/input/databases.md#先読みする行)）。
- `unguaranteed`：`at-the-fetch`。エラーはこの FETCH のものになり、警告を出します。
- Oracle Database Free 23.26.4 は、まとまりを取り出す呼出しにエラーを返します。スクロール可能カーソルでは、後の行のエラーが行の終わりに隠れます。そのため、行数がわからないときに測った値はありません。
- テスト：`rows_which_an_open_fetches_ahead_14_26_5_13_usq121`（apps/cobaltite-cli：run、コンパイル、Java、両方のレベル）。

`USQ122`：プログラムが 1 回の `PREPARE` のあとで同じデータ定義文を 2 回目に実行する場合。`EXECUTE` でも、その文のカーソルの `OPEN` でも同じです。`PREPARE` はこの種の文を実行するので（Pro\*COBOL Programmer's Guide 10.2、9-4）、その後の最初の `EXECUTE` は 0 で、何もしません。もう一度実行したときに文がまた実行されるかを述べるページはありません。MODE=ANSI では、トランザクションが終わった後（`USQ127` と同じ）の最初の `EXECUTE` も同じです。その後は文を準備し直す必要があり（9-10）、準備し直さない `EXECUTE` が何をするかを述べるページはありません。

- 既定では、その `EXECUTE` または `OPEN` でプログラムが止まり、データベースには何も送りません。
- `measured`：0 で、何も実行せず、この点の警告を出します。Oracle Database Free 23.26.4 で測ったのは、解析済みのこの種の文を実行しても、2 回目も含めて何も起きないことです。Pro\*COBOL が文をもう一度解析しないことは 9-4 から導いた結論です。
- 対処：実行するたびに `PREPARE` し直すか、`EXECUTE IMMEDIATE` を使います。
- テスト：`a_data_definition_statement_executed_again_9_4`（crates/cobaltite-rules）、`statements_of_pro_cobol` の PST-187、PST-201、PST-210、PST-220（apps/cobaltite-cli：run、コンパイル、Java、両方のレベル）。
- 調べた記録は [evidence/sql.md](../evidence/sql.md) にあります。

`USQ123`：動的 SQL の文で、`USING` のホスト変数の数がプレースホルダーの数より少ないか多い場合、またはプレースホルダーがあるのに `USING` がない場合。どのプレースホルダーにもホスト変数が 1 つ対応しなければならず（Pro\*COBOL Programmer's Guide 10.2、9-11）、欠けていれば実行時エラーですが（10-18）、プログラムがどのエラーを受け取るかを述べるページはありません。

- その `EXECUTE` または `OPEN` でプログラムが止まり、回答にもデータベースにも何も送りません。
- 値なし：SQLLIB はデータベースより先にホスト変数を見るので、測定してよい情報源がなく（範囲 `SQL`）、`unguaranteed` にも選択がありません。
- 対処：どのプレースホルダーにもホスト変数を与えます。PL/SQL ブロックに 2 回現れる名前には、現れるたびにホスト変数が 1 つ必要で（9-22）、ブロックが値を与える箇所にはそれぞれ別の変数が必要です。
- テスト：`place_holders_without_using_usq123`、`another_number_of_host_variables_9_11_9_22_usq123`（インタプリタと Java、各レベル）、`statements_of_pro_cobol` の PST-084、PST-096、PST-240、PST-267（apps/cobaltite-cli：run、コンパイル、Java）、`sql_points_are_refused_at_every_level`（登録簿）。
- 調べた記録は [evidence](../evidence/README.md#procobol-another-number-of-host-variables) にあります。

`USQ124`：Pro\*COBOL の `GET DESCRIPTOR ... VALUE n` で、n が記述子の `WITH MAX` より大きい場合。SQL-02147 は GET や SET の MAX を超える VALUE のもの（Database Error Messages 19、154-7）で、COUNT より大きい番号は「データが見つからない」です（Pro\*COBOL Programmer's Guide 10.2、10-11）。この番号はどちらにも当たり、どちらになるかを述べるページはありません。

- プログラムはその `GET` で止まります。
- `unguaranteed`：値 `no-data-found`、つまり 1403 か 100 と、点の警告。
- テスト：`errors_of_descriptors_sql_02145_to_02150`（インタプリタと Java）、`descriptor_above_max_10_11_and_host_variable_for_two_place_holders_9_22`、`statements_of_pro_cobol` の PST-254 と PST-263。
- 調べた記録は [evidence](../evidence/README.md#procobol-descriptors-after-an-error) にあります。

`USQ125`：Pro\*COBOL の `USING` が動的ブロックの複数のプレースホルダーに同じホスト変数を与え、ブロックがそのうち 2 つに違う値を与える場合。現れるたびにホスト変数が 1 つ対応しなければなりません（Pro\*COBOL Programmer's Guide 10.2、9-22）が、2 つの値のどちらが 1 つのホスト変数に残るかを述べるページはありません。ブロックが読むだけのプレースホルダーは値を与えないので、それとブロックが書くプレースホルダーに同じホスト変数を与えても、これには当たりません（9-22、6-14）。

- ブロックのテキストがそのうち 2 つに値を与えるとき（`:P := 1; :P := 2`、`INTO :A, :B`）、プログラムはブロックの前で止まり、データベースは何もしません。
- 呼び出しの引数では戻った値で決まるので、プログラムはブロックの後で止まり、メッセージはブロックが実行されたことを示します。ブロックがコミットしたものは残り、ほかの変更は、プログラムが COMMIT なしに終わるのでロールバックされます（3-14）。2 つの OUT パラメータの値が違う場合と、ブロックがそのうち 2 つに書いたかもしれないホスト表の場合です。IN パラメータは値を与えません。これはブロックの前にデータベースに問い合わせます。
- `unguaranteed`：値 `last-written`、つまりブロックが値を与える、テキストの中で最後のプレースホルダーの値と、点の警告。
- テスト：`one_host_variable_for_two_place_holders_usq125_9_22`（crates/cobaltite-description）、`statements_of_pro_cobol` の PST-239、PST-262、PST-264 から PST-266、PST-269 から PST-279（run、コンパイルしたプログラム、Java）。
- 調べた記録は [evidence](../evidence/README.md#procobol-another-number-of-host-variables) にあります。

`USQ126`：Pro\*COBOL の準備済みの文を、`PREPARE` とは別の接続で `EXECUTE` または `DESCRIBE` する場合。その文のカーソルの `OPEN` も同じです。`AT` は文をどこで実行するかを示し（Pro\*COBOL Programmer's Guide 10.2、3-6、9-21）、そのホスト変数はそれまでに別の値になっていることがありますが、文がそこで何を返すかを述べるページはありません。

- 既定ではそこでプログラムが止まり、データベースには何も送りません。`PREPARE` のエラー（-1003）、接続がないこと（-1012）、`RELEASE`（`USQ067`）が先です。
- `unguaranteed`：`AT` が今示す接続で文を解析して実行し、この点の警告を出します。データ定義文は、`PREPARE` が最初の接続で実行しているため、拒否のままです。
- 対処：その接続で `PREPARE` します。
- テスト：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules）、`a_prepared_statement_at_another_connection_usq126_3_6`（sql/cases.rs）、`statements_of_pro_cobol` の PST-280 から PST-295。
- 調べた記録は [evidence/sql.md](../evidence/sql.md) にあります。

`USQ127`：MODE=ANSI で、Pro\*COBOL の準備済みの文の接続でトランザクションが終わった後、`PREPARE` し直さずに、問合せでない文を `EXECUTE` または `DESCRIBE` する場合。その文のカーソルの `OPEN` も同じです。"If you have not specified MODE=ANSI, you need not re-prepare the SQL statement after a COMMIT or ROLLBACK"（Pro\*COBOL Programmer's Guide 10.2、9-10）とありますが、準備し直さない文がこのモードで何を返すかを述べるページはありません。

- 既定ではそこでプログラムが止まり、データベースには何も送りません。コミットしたものは残ります。
- `unguaranteed`：ほかのモードと同じように文を実行し、この点の警告を出します。
- 対処：`COMMIT` や `ROLLBACK` のたびに `PREPARE` し直すか、このレベルを受け入れます。
- MODE=ISO は ANSI と同じで、ANSI14 と ANSI13 は違います（14-22）。何がトランザクションを終えるかは [PREPARE](using/input/databases.md#prepare) にあります。
- テスト：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules）、`a_prepared_statement_after_commit_with_mode_ansi_usq127_9_10` と `commit_in_a_program_of_another_mode_usq127_9_10`（sql/cases.rs）、`statements_of_pro_cobol` の PST-296 から PST-316。
- 調べた記録は [evidence/sql.md](../evidence/sql.md) にあります。

`USQ129`：Pro\*COBOL の準備済みの文を RELEASE_CURSOR=YES で実行した後、またはこのオプションで開いたカーソルを `CLOSE` した後、`PREPARE` し直さずに、その文を `EXECUTE` または `DESCRIBE` する場合。その文のカーソルの `OPEN` も同じです。8.1.6 以降、このオプションでは "the statement has to be prepared again before each execution"（Pro\*COBOL Programmer's Guide 10.2、9-4）とありますが、準備し直さない文が何を返すかを述べるページはありません。

- 既定では、データベースに何も送らずに、プログラムはその場所で止まります。`PREPARE` のエラー（-1003）、`USQ126`、`USQ127` を先に判定します。
- `unguaranteed`：RELEASE_CURSOR=NO のときと同じように文を実行し、この点の警告を出します。
- 対処：`EXECUTE` や `OPEN` のたびに `PREPARE` し直すか、既定値の RELEASE_CURSOR=NO を使います。
- HOLD_CURSOR=YES を一緒に指定しても変わりません。RELEASE_CURSOR=YES が優先します（C-8、Table C-1）。対象になる文は [PREPARE](using/input/databases.md#prepare) にあります。
- テスト：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules）、`a_prepared_statement_executed_with_release_cursor_usq129_9_4`（sql/cases.rs）、`statements_of_pro_cobol` の PST-332 から PST-342、PST-346、PST-347、PST-360、PST-361。
- 調べた記録は [evidence/sql.md](../evidence/sql.md) にあります。

`USQ128`：Pro\*COBOL Method 4 の SQLDA の DECIMAL（7）の書式の小数桁数が数値より少ないとき、何が入るか。「Scale specifies where rounding will occur」（Programmer's Guide 10.2、11-14。書式について 11-7 が指すページ）とありますが、DECIMAL は「is truncated to the declared length」（4-5）です。小数が書式に収まる数値はそのまま入り、プログラムは動きます。

- 既定では、どのバッファーにも値が入る前に FETCH を拒否します。問い合わせに `ROUND(X, n)` と書けば疑問はなくなります。
- `unguaranteed`：`rounded`。警告を出します。
- 測った値はありません。SQLLIB は書式からクライアントを呼び出し、その呼び出し方はクライアントだけではわかりません。
- テスト：`a_decimal_of_an_sqlda_with_fewer_decimals_than_the_number_usq128_11_14_4_5`（crates/cobaltite-interp、両方のレベル）。

`USQ133`：Pro\*COBOL の `EXECUTE` または `EXECUTE IMMEDIATE` の文が問合せである場合。ガイドによれば文は "must not be a query" ですが（Pro\*COBOL Programmer's Guide 10.2、9-3。9-6 と 9-10 も同じ）、問合せを実行したときにプログラムが何を受け取るかを述べるページはありません。

- 既定では、何も実行せずにそこでプログラムが止まります。`PREPARE` のエラー（-1003）、接続がない場合の -1012、`USQ126`、`USQ129`、`USQ067` が先です。問合せは `USQ127` の対象ではありません。
- `unguaranteed`：問合せを実行し、行は 1 つも取り出さず、SQLCODE は 0 で、この点の警告を出します。データベースのエラーはほかの文と同じように返ります。`FOR` またはホスト表を使う場合は拒否のままです。
- 対処：準備済みの文にカーソルを宣言し、`OPEN` と `FETCH` を使います（9-14）。
- OpenESQL の `EXECUTE` は `USQ063` です。
- テスト：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules）、`execute_of_a_query_usq133_9_3_9_6`（sql/cases.rs）、`statements_of_pro_cobol` の PST-348 から PST-355。
- 検索の記録は [evidence/sql.md](../evidence/sql.md) にあります。


`USQ137`：Pro\*COBOL の集団項目をホスト変数として `RETURNING` の `INTO`、`MERGE` の `VALUES`、PL/SQL ブロックの文に書く場合。マニュアルが集団項目を挙げるのは `SELECT` と `FETCH` の `INTO` と `INSERT` の `VALUES` だけで（Pro\*COBOL Programmer's Guide 10.2、4-17）、ここに書けると述べるページはありません。

- 既定では、実行前にプログラムを拒否します。
- `unguaranteed`：集団項目はその各項目を表し、この点の警告を出します。ブロックでは、2 つの `FILLER` のように同じ名前の項目を持つ集団項目は拒否のままです。
- 対処：項目を書きます。`RETURNING K, V INTO :G.K, :G.V`。
- テスト：`groups_and_for_of_pro_cobol_4_17_7_13_7_16`（crates/cobaltite-rules）、`groups_outside_select_and_insert_usq137`（sql/cases.rs）。
- 検索の記録は [evidence/sql.md](../evidence/sql.md#procobol-groups-and-for) にあります。

`USQ138`：`FOR` が 0（リリース 8.0 では 0 未満も）の Pro\*COBOL の文のあとの SQLCA。"no rows are processed" ですが（Pro\*COBOL Programmer's Guide 8.0.5、10-12）、そのときの SQLCODE、SQLSTATE、SQLERRD(3) を述べるページはありません。

- 既定では何も送らず、プログラムは続きます。SQLCA を見るところで終わり、`WHENEVER` の動作が `CONTINUE` 以外ならその文で終わります。
- `unguaranteed`：SQLCODE は 0、SQLSTATE は 00000、SQLERRD(3) は 0 で、この点の警告を出します。
- `FOR` が 0 の `OPEN` は、カーソルが開くかを述べるページがないため、どのレベルでも拒否します。リリース 8.1 からは 0 未満の数もどのレベルでも拒否します。"will result in unpredictable behavior" です（10.2、7-13）。
- 対処：数が 0 より大きいときだけ文を実行します。
- テスト：`groups_and_for_of_pro_cobol_4_17_7_13_7_16`（crates/cobaltite-rules）、`for_of_zero_in_pro_cobol_usq138`（sql/cases.rs）。
- 検索の記録は [evidence/sql.md](../evidence/sql.md#procobol-groups-and-for) にあります。

`USQ139`：Pro\*COBOL の集団項目の表に標識変数の表を 1 つだけ付ける `:TG:TI`。この書き方は許されますが（Pro\*COBOL Programmer's Guide 10.2、7-16）、要素が行のどの列のものかを述べるページはありません。

- 既定では、送るときの標識が 0 未満の行、または列ごとに標識が異なる行で文を拒否します。そのような標識のない行は動きます。
- `unguaranteed`：要素は行のすべての列のもので、この点の警告を出します。-1 ならすべて NULL として送り、取り出したあとは最後の列の標識になります。
- 対処：項目ごとに標識を持つ集団項目の表を使います（7-15）。
- テスト：`groups_and_for_of_pro_cobol_4_17_7_13_7_16`（crates/cobaltite-rules）、`one_indicator_table_for_a_table_of_groups_usq139`（sql/cases.rs）。
- 検索の記録は [evidence/sql.md](../evidence/sql.md#procobol-groups-and-for) にあります。

`USQ140`：レベル番号、名前、記述がプログラムにあり、記述項の中に `COPY` がある Pro\*COBOL のホスト変数で、記述項のうち `VALUE` 句か終止符だけがその `COPY` にあるか、何もないもの。たとえば `01 P PIC X(5) COPY VAL.`。Pro\*COBOL は `COPY` を解析せず、`COPY` のファイルは「should not contain definitions of Host variables」とされています（26、2.2.8、GUID-0499C071）。定義が登録集にない記述項を受け付けるかどうかを述べたページはありません。

- 既定では、SQL 文がその項目を使うところでプログラムを拒否し、その前には何も実行しません。
- `unguaranteed`：項目は記述項全体が表すホスト変数で、この点の警告が出ます。
- すること：記述項の全体をプログラムか `EXEC SQL INCLUDE` のメンバーに書いてください（[ガイド](using/input/procobol-options.md#procobol-host-partly-in-copy)）。
- この点ではないもの：`PICTURE` など、記述の語が登録集にある場合。それは登録集にある定義で、どの水準でも拒否します。
- 調べた記録は [evidence/sql.md](../evidence/sql.md#procobol-entry-partly-in-copy) にあります。

`USQ141`：Pro\*COBOL の COMP5=YES で、変更する、または必要とする部分をプリコンパイラがすべては読まない `COMP`、`COMP-4`、`BINARY` の項目。`USAGE` のある記述項か項目自身の記述項の一部が `COPY` にあるもの（`01 N COMP COPY P9.`、`01 N PIC S9(4) COMP COPY VAL.`、`01 G COMP.` の下の `05 N COPY P9.` など）と、`PICTURE` が登録集のレベル 78 を必要とするもの（`PIC S9(ML)` など）です。SQL 文が使わない場合も含みます。長さをプリコンパイラが作る `VARYING` の項目も同じです。ページの説明は一致しません。変換するのは「All COMP data items (if they are potential host variables)」（Getting Started for Windows 10.2、A96113-04、2-2）とも、「all COMP, BINARY or COMP-4 data items」（Visual COBOL 12.0、wsr1742952511382）とも書かれています。すべては読まない記述項をプリコンパイラが変更するかどうかを述べたページはありません。全体を読む記述項は、登録集の集団項目の下にあっても変更します。登録集の項目は、そのような記述項から `USAGE` を受け継ぎます。

`USQ144`：PREPROCESS(cobsql) を使うときの、`COMP (4)`、`COMP-4 (4)`、`BINARY (4)` のようにバイト数のある 2 進項目。COBSQL は `COMP` の項目を `COMP-5` に変換しますが、このような項目もそれに入るかどうかを述べたページはありません（fcx1742952535182、wsr1742952511382）。既定では何も実行せずに拒否します。`COMP-5 (4)` と書いてください。`unguaranteed` では項目をそのままにし、警告を出します。`DISPLAY` の桁は `COMP-5` より 1 桁少なく、上位のバイトが先です。SQLCA と ORACA のフィールドは、どのレベルでも値で読みます。

`USQ145`：そのような 2 または 4 バイトの項目で始まる `CALL "SQLADR"` のバッファ。SQLLIB は長さをマシンのバイト順で読みます（Programmer's Guide 19c、F.1.2、GUID-5EBBE48C）。既定では拒否します。`COMP-5 (2)` と書いてください。`unguaranteed` ではバイトをそのまま SQLLIB に渡し、警告を出します。長さ 1 は SQLLIB には 256 になります。バイト数のない項目は `USQ053` です。

- 既定では、何も実行する前にプログラムを拒否します。
- `unguaranteed`：項目は COMP-5 で、この点の警告が出ます。
- すること：記述項の全体をプログラムか `EXEC SQL INCLUDE` のメンバーに書くか、項目を COMP-5 と宣言してください（[ガイド](using/input/procobol-options.md#procobol-comp5)）。
- 調べた記録は [evidence/sql.md](../evidence/sql.md#procobol-entry-partly-in-copy) にあります。

`USQ142`：リトルエンディアンの規則で、プリコンパイラが HiRDB か指定なしのとき、`FETCH`、`OPEN`、`EXECUTE` の SQLDA が指す整数（SQLTYPE 500、496、492）、レベル 49 の長さの項目（448 と 456。標識変数付きなら 449 と 457）、送る標識変数のバイト順。OpenESQL と Db2 はそこを COMP-5 とします（Visual COBOL 12.0 の cck1742952470485、Db2 7 Application Development Guide の `db2a0180.htm`）。HiRDB には独自のデータコードがあり（UAP 開発ガイド、8.2.11 と付録 B.1）、その SQLDA はまだ実行しません。

- 既定では、`FETCH` は行を取る前に、`OPEN` と `EXECUTE` は何かを送る前に拒否します。どちらの順でもバイトが同じ数値（0 や -1 など）と、符号が同じ標識変数では拒否しません。
- `unguaranteed`：COMP-5 で、この点の警告が出ます。
- すること：プリコンパイラを指定する（`sql = "db2"`、または Server Express 2.0 以降で 8192 なしなら `sql = "openesql"`。Server Express 2.0 より前と 8192 付きでは OpenESQL は `USQ143` になります）、または SQLTYPE 484 で COMP-3 の項目を指すか、SQLTYPE 452（標識変数付きなら 453。そこでは Db2 7 Application Development Guide の表 33 による私たちの判断）で `PIC X` の項目を指すか、Server Express 2.2 と Net Express 4.0、5.0、Server Express 4.0 SP1、SP2、5.0 では 454（455）を指してください（[ガイド](using/input/openesql.md#sqlda-order-of-bytes)）。HiRDB では、代わりに `USING` や `INTO` にホスト変数を書いてください。

`USQ143`：リトルエンディアンの規則と OpenESQL で、SQLTYPE 448 か 456（標識変数付きなら 449 か 457）の SQLVAR が指すレベル 49 の長さの項目が、Server Express 2.0 より前のリリース（`LEVEL-1`〜`LEVEL-9`、`COBOL-3.2`、`OC-4.1`、`NE-3.0`、`NE-3.1`。`LEVEL-10` は `OC-4.1`）か、Micro Focus のリリースを持たない規則（`GC`）、またはどのリリースでも 8192 を付けたときに。そこでは COMP か COMP-5 かで（Visual COBOL 12.0 の xmk1742952487196）、SQLTYPE がどちらを意味するか、8192 がこれにも使えるかを述べるページはありません。Server Express 2.0 からは SQLTYPE の表と `dbdtyp.htm` が長さを COMP-5 と定めます（Server Express 2.0〜2.2 SP1 の `dbdata.htm`、Server Express 4.0 SP2 の classic/dbdata.htm、Server Express 5.1 の `rhesql18.htm`、Enterprise Developer 2.1〜2.3 の `HRDBRHESQL18`。3.0 からは古い本によります。[証拠](../evidence/sql.md#sqlda-order-of-bytes)）。

- `USQ142` と同じく既定で拒否します。`DESCRIBE` が書いた SQLTYPE でも同じです。準備した呼び出しで値が戻るパラメーターは、中身にかかわらず拒否します。
- `unguaranteed`：COMP-5、8192 を足すと COMP で、この点の警告が出ます。
- すること：SQLTYPE を 452（標識変数付きなら 453）にして `PIC X` の項目を指す（Server Express 2.0 より前では Db2 7 Application Development Guide の表 33 による私たちの判断）。8192 を付けたときはそれを外して長さの項目を COMP-5 と宣言するか、SQLTYPE を 452（453）にする（ほかの長さを定めるリリース）、Server Express 2.2 と Net Express 4.0、5.0、Server Express 4.0 SP1、SP2、5.0 では 454（455）にします。
- 両方のテスト：`order_of_bytes_behind_an_sqlda_cck1742952470485_xmk1742952487196`（crates/cobaltite-rules）、`order_of_bytes_behind_an_sqlda`（`apps/cobaltite-cli/tests/openesql_sqlda.rs`）。
- 両方について調べた記録は [evidence/sql.md](../evidence/sql.md#sqlda-order-of-bytes) にあります。

`USQ134`：Pro\*COBOL の `EXECUTE` の `USING` に、`ARRAYLEN ... EXECUTE` なしでホスト表と単独の項目が並ぶ場合。両者は "must be either all scalars or all arrays" です（Pro\*COBOL Programmer's Guide 10.2、E-30）。両方が並ぶときに `EXECUTE` が何をするかを述べるページはありません。

- 既定では、実行前にプログラムを拒否します。
- `unguaranteed`：単独の項目と各表の最初の要素で 1 レコードを処理し、この点の警告を出します。`FOR n` が 1 より大きくても同じです（9-11）。
- 対処：ホスト変数をすべて表にするか、すべて単独の項目にします。
- テスト：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules）、`execute_using_tables_and_items_usq134_9_11_e_30`（sql/cases.rs）、`statements_of_pro_cobol` の PST-369、`programs_which_are_refused` の PST-368。
- 検索の記録は [evidence/sql.md](../evidence/sql.md) にあります。

`USQ130`：`DISCONNECT`、`CONNECT RESET`、`RELEASE` が現在の接続を終え、ほかの接続が開いている、またはその可能性があるときの、`AT` のない OpenESQL の文。"The current connection is either the most recent connection established by a CONNECT statement or a subsequent connection set by a SET CONNECTION statement"（iij1742952484981）とありますが、ほかの接続が代わるかどうかは書いていません。

- すべてのレベルで拒否します。ODBC 経由でも記述の答えでも同じです。その文の `sqlcode` を示す答えがあれば、それに従います。
- `SET CONNECTION`、`CONNECT`、`AT` で接続を指定してください。
- `FETCH`、`CLOSE`、`GET NEXT RESULT SET`、`DESCRIBE CURSOR` はカーソルの接続へ行くので、このような文ではありません。
- テスト：`statements_without_a_current_connection_iij1742952484981_usq130`（crates/cobaltite-interp/tests/sql、答えで）、`connect_through_odbc_bcj1764777205979`（PostgreSQL で）。

`USQ131`：`PREPARE` の後で接続が終わった OpenESQL の文を、新しい `CONNECT` の後で `EXECUTE` または `DESCRIBE` する場合。その文のカーソルの `OPEN` も同じです。`PREPARE`（jmt1742952515913）と `DISCONNECT`（iij1742952484981）のページは、文がまだ準備済みかどうかを書いていません。

- すべてのレベルで拒否します。ODBC 経由でも記述の答えでも同じです。その文の `sqlcode` を示す答えがあれば、それに従います。`CONNECT` の後でもう一度 `PREPARE` すれば準備できます。
- テスト：`prepared_before_its_connection_ended_jmt1742952515913_iij1742952484981_usq131`（crates/cobaltite-interp/tests/sql、答えで）。
- 両方の調査記録は [evidence/sql.md](../evidence/sql.md) にあります。

`USQ090`：OpenESQL の `OPEN` の `USING` にあるホスト テーブル。ホスト配列は `INSERT`、`UPDATE`、`DELETE` の入力、`SELECT` と `FETCH` の `INTO`、そして「CALL、EXECUTE、INSERT、または UPDATE の複数操作」のためのものです（ホスト配列、Visual COBOL 11.0 の BKDBDBHOSTU002）。`OPEN` には `FOR` がなく、そのページは `USING` のテーブルが何をするかを書いていません（12.0 の xth1742952515813、11.0 の HRDBRHESQL0L）。

- プログラムを中間表現にするとき、何かが実行される前に拒否します。ODBC 経由のデータベースがあってもなくても同じです。
- 値なし：`measured` は情報源がなく（範囲 `MF`）、`unguaranteed` は選択がないので、どのレベルでも拒否します。
- テスト：`host_tables_in_open_of_open_esql_usq090`（crates/cobaltite-interp/tests/sql/cases.rs、既定と `unguaranteed`）、`openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t`（crates/cobaltite-rules/tests/unspecified_sql.rs）。

`USQ093`：NATIONAL_CHARACTER が 2 で DATA のない ANSI の項目の `GET DESCRIPTOR ... RETURNED_OCTET_LENGTH`。ガイドはバイト単位と述べていますが（10.2、10-12）、どの文字セットのバイトかは述べていません。ホスト変数の文字セットは PIC X か PIC N か、CHARSET_PICX、CHARSET_PICN、NLS_NCHAR で決まり（26、4.10.7）、この項目にはホスト変数がありません。GET は何かを渡す前に拒否します。

- `measured`：数えるのはデータベースではなく SQLLIB なので、実測できる元はありません（スコープ `SQL`）。`unguaranteed`：選択はありません。
- FETCH が長さを与えなかった項目（固定長の型、切り詰めた値）は、RETURNED_LENGTH と同じく `USQ038` です。
- テスト：`ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java、既定のレベル、`unguaranteed`、`measured`）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ095`：Oracle 動的 SQL Method 4 の標識変数で、`CALL "SQLADR"` がアドレスを SELDI または BNDDI に入れるもののうち、数値項目だが符号付きの 2 バイトの 2 進数でないもの（大きさや形式が違うもの、または符号がなく NULL の -1 が 65535 になるもの）。「Declare the SQLDAs」の例は、1.8 から 26 までのどのガイドでも `SEL-DI PIC S9(9) COMP` と宣言しています（Pro\*COBOL Programmer's Guide 10.2、11-18。26、GUID-6F093975）。Figure 11-1（11-4）、11-29、Sample Program 10（11-32、11-33）の宣言は `PIC S9(4) COMP` で、"an indicator variable must be declared as a 2-byte integer" とあります（5-3）。このような表が何を受け取るかを述べるページはありません。

- 既定：プログラムの実行前に `CALL "SQLADR"` で拒否します。`measured` には情報源がありません。標識変数を読み書きするのはデータベースではなく SQLLIB です（スコープ `SQL`）。
- `unguaranteed`：警告を出して `two-bytes`。ほかの標識変数と同じくアドレスの 2 バイトを読み書きするので、NULL でも項目は -1 になりません。`FOR :n` では次の行の標識変数が 2 バイト先、つまり同じ項目の中になり、行の標識変数は正しくなりません。

  | `MOVE 0` のあとの項目 | NULL | n バイトから切り詰めたテキスト | `OPEN` での -1 または 0 |
  |---|---|---|---|
  | `PIC S9(9) COMP`、ビッグエンディアン | -65536 | n * 65536 | 正しく読まれる |
  | `PIC S9(9) COMP-5`、リトルエンディアン | 65535 | n | 正しく読まれる |

- CALL から宣言が分からないときは、この点に当たりません：`PIC X` の領域や、名前をリテラルで書いた `CALL "SQLADR"` 以外で設定したアドレス。そこでは 2 バイトを使います。
- テスト：`oracle_method_4_indicators_of_other_sizes_usq095_11_18`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：既定のレベル、`measured`、`unguaranteed`）、`method_4_indicators_which_are_not_2_bytes_11_18`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ096`：PL/SQL のブロックか CALL（INTO を含む）が VARCHAR のホスト変数に与える値が、文の前の長さフィールドより長く、宣言の長さは超えない場合です。プログラムはブロックの前に長さフィールドを最大値にしなければなりません（Pro\*COBOL Programmer's Guide 19c、6.1.2、GUID-9F511045。6.4.3、GUID-823348E3。10.2、6-1、6-8）。そうしなかったときにどうなるかは、どのページも述べていません。

- 既定：値はブロックの実行後に初めてわかるため、その後で、ただしブロックのホスト変数が値を受け取る前に、文を拒否します。メッセージは長さフィールドを示し、宣言の長さを入れるように伝えます。
- `measured` には情報源がありません。どうバインドするかを決めるのはデータベースではなく SQLLIB です（スコープ `SQL`）。
- `unguaranteed`：`whole` で、警告が出ます。ホスト変数は値の全部を、長さフィールドは新しい長さを受け取り、標識変数は 0 です。これは選択であって、より確からしい動作ではありません。Oracle は値を長さフィールドで切り詰めるか、ブロックをエラーで終えるかもしれません。
- この点に入るもの：
  - VARCHAR と、`EXEC SQL VAR` が VARCHAR、LONG VARCHAR、VARRAW、LONG VARRAW にした項目。長さフィールドが 0 の場合も入ります。
  - 静的・動的なブロックと CALL："The concepts presented earlier for the embedded PL/SQL block holds true for the CALL statement"（10.2、6-16）。したがって INTO のホスト変数（"which receives the result"）もほかの出力変数と同じです。
- この点に入らないもの：
  - 長さフィールドより長くない値。ブロックが変えない入力など；
  - 負か、宣言の長さより大きい長さフィールド。ブロックの前に拒否します（[入力](using/input/interpreters.md)）；
  - 宣言の長さより長い値。別の規則があります（19c、6.1.3.2、GUID-EDB24807）；
  - ブロックの外の SELECT と FETCH。そこでは Pro\*COBOL が長さフィールドを設定します（4-21）。
- テスト：`a_varchar_of_a_block_with_a_short_length_field_usq096_6_1`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：既定のレベル、`measured`、`unguaranteed`）、`varchar_of_a_block_with_a_short_length_field_guid_9f511045`（crates/cobaltite-rules/tests/unspecified_sql.rs）、データベースを使う `a_varchar_with_a_short_length_field_usq096_t0634`（tests/oracle.rs、run と Java）。
- 検索の記録は [evidence.md](evidence/sql.md) にあります。

`USQ097`：Oracle が Pro\*COBOL の COMP、BINARY、COMP-4 の項目に与える数値が、バイトには収まるが PICTURE には収まらない場合です。たとえば `PIC S9(4) COMP` の 10000 から 32767 で、COBOL はそのような項目を PICTURE で切ります（IBM の TRUNC(STD)。Micro Focus の TRUNC"ANSI"、既定）。Oracle は整数を項目のアドレスに書くので（Pro\*COBOL Programmer's Guide 10.2、4-5、4-31、9-2）、バイトには数値の全部があります。その後プログラムが項目に何を見るかは、どのページも述べていません。

- 既定：項目が数値を受け取る前に文を拒否します。メッセージは COMP-5 なら受け取れることを伝えます。
- `measured` には情報源がありません。決めるのはデータベースではなくコンパイラーです（スコープ `SQL`）。
- `unguaranteed`：`whole` で、警告が出ます。項目のバイトには数値の全部があり、プログラムはそれをそのまま見ます。コンパイラーは、プログラムが使うところで PICTURE で切るかもしれません。
- この点に入るもの：列、集団項目、表、ブロック、CALL、記述子のホスト変数、標識変数、長さフィールド。
- この点に入らないもの：
  - COMP-5 と、NOTRUNC または `MAKESYN "COMP-5" = "COMP"` のもとの COMP。バイトで決まります（[入力](using/input/sql.md#procobol-の-2-進ホスト変数の数値)）；
  - バイトに収まらない数値。Oracle のエラーです（4-31）。また、符号のない項目での 0 より小さい数値（[入力](using/input/sql.md#procobol-の-2-進ホスト変数の数値)）。どのレベルでも拒否します。
- テスト：`numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：既定のレベル、`measured`、`unguaranteed`）、`integer_beyond_the_picture_of_comp_4_5_4_31_9_2_hrcdrhcdir73`（crates/cobaltite-rules/tests/unspecified_sql.rs）、コンパイルした `sql-oracle-comp-whole-mf` と `sql-oracle-comp-refused-mf`（apps/cobaltite-cli/tests/compile）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ071`：DATA のない ANSI の項目で TYPE が VARRAW、RAW、LONG RAW、LONG VARRAW（15、23、24、95。TYPE_CODE=ANSI ではその負の値）のものを GET DESCRIPTOR ... DATA で別の種類のホスト変数に入れること、または別の TYPE の項目を `EXEC SQL VAR ... IS RAW`、`VARRAW`、`LONG RAW`、`LONG VARRAW` のホスト変数に入れることです。FETCH はそのような項目の値を TYPE どおりに保ち、TYPE は「ホスト変数の外部型」にすることになっています（Pro\*COBOL Programmer's Guide 10.2、10-12）。両者が違うとき GET が何を渡すかはどのページにもありません（4-31 ページの表 4-9 が変換するのは列で、項目ではありません）。何かを受け取る前に拒否します。

- `measured`：変換するのはデータベースではなく SQLLIB なので、実測できる元はありません（スコープ `SQL`）。`unguaranteed`：選択はありません。
- テスト：`ansi_raw_items_without_data_10_12_4_31`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：両方向、TYPE_CODE=ORACLE と ANSI、既定のレベルと `unguaranteed`）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ070`：`EXEC SQL VAR ... IS RAW` または `LONG RAW` の固定長のホスト変数より少ないバイトの RAW またはテキスト（VARCHAR2 の列が返すものなど）。RAW は「fixed-length binary data」で、変換なしで受け取ります（Pro\*COBOL Programmer's Guide 10.2、4-6、4-31 の Table 4-9）。しかしそのときホスト変数の残りが何になるかはどのページにも書かれていません。4-18 と 4-19 は長い値のことしか述べていません。どのレベルでも、そのホスト変数に何かが入る前に拒否します。

- ホスト変数を埋めるのはデータベースではなく SQLLIB なので、測定してよい情報源はなく（scope `SQL`）、`unguaranteed` の選択も記録されていません。
- `[database]` と `connect` があるときもこの点を判定します。バイトはデータベースが返し、ホスト変数に何が入るかは Cobaltite の受け持ちです。
- 長い RAW は点ではありません。テキストと同じく切り詰め、SQLWARN を立て、標識変数にその長さが入ります（[入力](using/input/sql.md#procobol-の-exec-sql-var-と-arraylen)）。
- テスト：`raw_shorter_than_a_fixed_raw_usq070`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリターと Java：RAW とテキストを RAW と LONG RAW へ、既定、`USQ070=unguaranteed`、`USQ=measured`）、`apps/cobaltite-cli/tests/oracle-refused` の `raw-shorter` と `raw-shorter-text`（データベース：run、コンパイル、Java）、`sql_points_are_refused_at_every_level`（登録簿）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ078`：`EXEC SQL VAR ... IS VARRAW` または `LONG VARRAW` のホスト変数（`PIC X(n)`、または長さの項目とデータからなるグループ）が、入る量より少ないバイトを受け取ったときの、データの残り。バイトを受け取り、長さフィールドにその数が入ります。「to get the length of a VARRAW variable, simply refer to its length field」（Pro\*COBOL Programmer's Guide 10.2、4-8）。しかしデータの残りが何になるかはどのページにも書かれていません。そのバイトは不明で、それを使うプログラムはそこで終わります。どのレベルでも同じです。

- ホスト変数を埋めるのはデータベースではなく SQLLIB なので、測定してよい情報源はなく（scope `SQL`）、`unguaranteed` の選択も記録されていません。
- 受け取ったバイト、入力ホスト変数としての使用（そのバイトだけを送る、4-8）、プログラムが残りに入れたバイトは既知です。
- コンパイルしたプログラムと Java はフィールドの一部の不明な印を持たない（Java はフィールド全体で調べる）ので、その文で、ホスト変数に何かが入る前に拒否します。
- テスト：`varraw_rest_is_not_known_usq078_4_8`（crates/cobaltite-interp/tests/sql/cases.rs、インタープリター：RAW とテキストを VARRAW と LONG VARRAW の `PIC X(n)` とグループへ、既定、`USQ078=unguaranteed`、`USQ=measured`）、`apps/cobaltite-cli/tests/oracle-refused` の `varraw-rest`（データベース：run、コンパイル、Java）、`sql_points_are_refused_at_every_level`（登録簿）。
- 検索の記録は [evidence.md](evidence/sql.md#procobolマニュアルが決めていない-exec-sql-の点t03622026-12-24) にあります。

`USQ027`（INTO DESCRIPTOR を付けた RETURNING ... INTO）は廃止しました。ガイドに説明があり（Pro\*COBOL Programmer's Guide 10.2、10-18）、Cobaltite は実行します。

`USQ013`（行のない RETURNING ... INTO）は廃止しました。Cobaltite が受け付ける文はどれもそこに達しません（Oracle Database Free 23ai で実測）。

- 行のない UPDATE と DELETE は NOT FOUND で終わり、こちらが先に来る。
- エラーなしで行を返さないのは MERGE だけで（`SQL%ROWCOUNT` は 0、INTO の後の変数は変わらない）、文法はまだ MERGE の RETURNING を受け付けない。その箇所はいま Cobaltite の欠陥として報告し、MERGE ... RETURNING には新しいコードが要る。
- INSERT ... SELECT は RETURNING を取らない（ORA-03049）。INSERT ... VALUES は常にその行を返す。

`USQ085`（OpenESQL の `SELECT INTO` ホスト テーブルが処理する要素より多くの行を見つける場合）は廃止しました。ページが決めています（SELECT INTO、Visual COBOL 11.0 と 12.0 の ahi1742952516498、HRDBRHESQL0T、Host Arrays、lld1742952467952、dbhost.htm、The SQLCA Data Structure、iaf1742952518103）。


`USQ030`（バッファより長い名前で、DESCRIBE が Oracle の動的 SQL Method 4 の SQLDA に入れるもの）は廃止しました。切り詰めはページが決めています（Pro*C/C++ Programmer's Guide 19 と 26、15.3.8、15.3.11。Pro*COBOL Programmer's Guide 10.2、11-9、11-10 と同じ SQLDA です）。長さの表には保存された内容の完全な文字数が入ります（15.3.9、15.3.12；11-10、11-11）。`USQ030` または古い名前 `unspecified.sql.describe-name-too-long` を設定すると実行の前に止まります。切り詰められた名前の長さは `USQ160` です。

`USQ160`：切り詰められた名前の CUR-VNAMEL（または BNDDI-CUR-VNAMEL）が、保存された切り詰められた名前の完全な文字数か、全体の名前の文字数か（Pro*C/C++ Programmer's Guide 19 と 26、15.3.8、15.3.9、15.3.11、15.3.12；Pro*COBOL Programmer's Guide 10.2、19、26、11-9、11-10、11-11；9.2.0.1 オンライン版；Pro*COBOL 1.8 Supplement 第 4 章；サンプルプログラム；ウェブ；[sql.md](evidence/sql.md)）。その後でその表を読むプログラムは DESCRIBE で拒否されます（文、ブロックの終わり、EXEC SQL 文の読み取りホスト変数、PL/SQL ブロック、CLOSE や FETCH のカーソル変数、PREPARE や EXECUTE IMMEDIATE のテキストのホスト変数、コンテキスト、AT のホスト変数、記述子名のホスト変数、OPEN のとき FOR を除いた USING が空ならカーソルが宣言したホスト変数。LINKAGE、EXTERNAL、GLOBAL、RETURNING の項目として他のプログラムの記憶域にあるものは常に読みとして数えます）。`unguaranteed` は `cut`、つまり保存された切り詰められた名前の完全な文字数を警告付きで取ります。

`USQ161`：文の項目が WITH MAX より多いときに DESCRIBE INPUT または DESCRIBE OUTPUT が ANSI 記述子に残すもの（Pro*COBOL Programmer's Guide 10.2、19、26、10-22 から 10-23、Sample Program 12；Database Error Messages 19、154-7、SQL-02149；10-10、10-11、10-19；11-6）。DESCRIBE で拒否します。`unguaranteed` は `minus-n` を取り、COUNT = -n（SQLDFND -11 の類推、11-6）、SQLCODE 0、SQLSTATE 00000、項目なしで、警告を出します。その後 COUNT が 0 より小さい FETCH ... INTO DESCRIPTOR は何も書き込まず、FETCH そのものとして終わります。Cobaltite はもう SQL-02149 を返しません。例は [sql.md](using/input/sql.md#procobol-descriptor-points)、ケース PDC-001 から PDC-070 は `design/cases/procobol-descriptor-points.tsv`、PST-401 から PST-416 は `design/cases/procobol-statements.tsv` にあります。

一覧のうちコードのない行：

- 別の点と同じもの：`USQ009` から `USQ011`（データベース上の `USQ001` から `USQ003`）、`USQ040`（`USQ039`）、`USQ042`（`USQ038`）、`USQ018` から `USQ020`（`USQ017`：リリース 21、22 から 25、8.0.5 より前の ORA-01405 のテキストで、リリース 20 のものと同じ箇所で拒否される）。
- 点ではないもの。足りないもの（ソースのエンコーディングや入力の記述）を利用者が与えられるか、前の値が分からないため：`USQ016`、`USQ021` から `USQ023`、`USQ036`、`USQ045`。
- 点ではないもの。Cobaltite の制限のため：`USQ024`（Cobaltite は文字で送受信する）、`USQ026`（クライアントのコードページの設定がまだない）。`USQ025` は拒否ではなくラベル、`USQ049` は 利用者の決定です。
- まだ移していないもの：`USQ014` と `USQ015`（CALL "SQLROWIDGET" は CALL で、ポリシーを運ばない）、`USQ012`（文を知らないデコーダー）、`USQ048`（COMP5=NO。オプションを読むときに拒否する）、`USQ050`（COBSQL。`cobaltite-semantics` にある）。

## PL/SQL インタープリターの点

`UPL001`：サブプログラムに CHAR か NCHAR の OUT または IN OUT のパラメーターがあり、引数が VARCHAR2 など別の型のテキストであるもの。パラメーターの長さを述べたマニュアルはありません。既定ではブロックの実行前に拒否します。`measured` は Oracle Database Free 23.26.4 と同じく引数の長さを取り、警告を出します。`unguaranteed` は、登録した選択がないため拒否します。

- 長さは引数の宣言のもので、バイトか文字で数えます。`OUT CHAR` は VARCHAR2(10) に対して 10 バイト、VARCHAR2(10 CHAR) や NVARCHAR2(10) に対して 10 文字です。値はその長さまで空白で埋めて返り、それより長い値はサブプログラムの中の代入で ORA-06502 になります。引数自身が長さのないパラメーターのときは、その引数の長さです。ホスト変数ではバインドの大きさ、つまり 8191 文字以上です。値はそれより短いホスト変数より長くなり、`plsql = "database"` と同じく[切り詰めます](using/input/sql.md#ブロックが返すテキスト)。そのホスト変数に標識変数があるときは、そのバインドの長さが標識変数に入ることになるため、ブロックの実行後に拒否します。
- 引数がテキストでないとき（NUMBER や CLOB など）は、どのレベルでも拒否します。
- `plsql = "interpreter"` だけの点です。`plsql = "database"` では Oracle が決めます。`plsql = "interpreter"` のプログラムは Java に翻訳しません。
- テスト：`a_char_out_parameter_of_another_type_in_the_guide`（cobaltite-interp、両方のレベル）、`the_length_of_a_char_parameter_out_upl001`（cobaltite-description、二つの文字セットの Oracle）、`a_char_parameter_out_for_a_host_variable_upl001`（cobaltite-cli、Oracle を使用）、`the_length_of_a_char_parameter_out`（登録簿）。
- 検索の記録は [evidence.md](../evidence/plsql.md#plsql-char-parameters) にあります。

`UPL002`：例外を発生させた SELECT や FETCH の後、または RETURNING INTO のある INSERT、UPDATE、DELETE、MERGE が一行も処理しなかった後に、ブロックが INTO の変数を読むもの。値は未定義です（PL/SQL Language Reference 23、7-2）。行のない SELECT INTO はこの点ではなく、変数は前の値のままです（Example 12-3、12-8）。既定ではブロックが読むところで拒否します。`measured` は Oracle Database Free 23.26.4 が残す値を取り、警告を出します。`unguaranteed` は、登録した選択がないため拒否します。

- 行がなければ変数は文の前の値、二行以上なら最初の行です。ホスト変数はどちらの場合も文の前の値です。後ろのターゲットが値を受け取れないとき、その前のターゲットには新しい値が入っています。二行以上のときのホスト表の要素は測定していないので、`measured` でも拒否します。
- 先に値が入る変数や、読まれない変数には影響しません。OUT と IN OUT のパラメーターは未定義の値をそのまま渡します。
- ブロックがそのまま残したホスト変数は、ブロックの後で不明です。`run` とコンパイルしたプログラムは、参照するところで終わります。
- BULK COLLECT では、例外を発生させた SELECT か FETCH だけがこの点です。7-2 は一括の DML 文を除いています。
- `plsql = "interpreter"` だけの点です。`plsql = "database"` では Oracle が決めます。`plsql = "interpreter"` のプログラムは Java に変換しません。
- テスト：`variables_of_into_undefined_7_2`（cobaltite-plsql、両方のレベル）、`variables_of_into_undefined_7_2_upl002`（cobaltite-interp、すべてのレベル）、`host_variables_of_a_block_not_known_in_a_compiled_program_7_2_upl002`（apps/cobaltite-cli/tests/compile.rs）、`cases_of_plsql_by_oracle`（cobaltite-description、Oracle を使用）、`variables_of_into_undefined_7_2_upl002`（登録簿）。
- 測定の記録は [evidence.md](../evidence/plsql.md#plsql-static-sql) にあります。

`UPL003`：`plsql = "interpreter"` で、CALL のサブプログラムが、どのハンドラーも受け取らない NO_DATA_FOUND（コード 100 の例外を含む）で終わるもの。文が ORA-01403 で終わるかどうかを述べたマニュアルはありません。既定では拒否し、サブプログラムがデータベースに加えた変更は取り消します。`measured` は Oracle Database Free 23.26.4 と同じく、SQLCODE は 0 で、変更は残り、OUT と INTO のホスト変数は値を受け取りません。警告を出します。`unguaranteed` は、登録した選択がないため拒否します。

- この点に含まれないもの：そのサブプログラムを呼び出すブロックは ORA-01403 で終わります。ほかの例外では CALL がそのエラーで終わります。
- テスト：`a_call_which_no_data_found_ends_upl003`（crates/cobaltite-rules、crates/cobaltite-interp）、`a_block_which_fails_leaves_nothing_as_in_the_database`（crates/cobaltite-description、Oracle が必要）。
- 調べた記録は [evidence.md](../evidence/plsql.md#plsql-transactions) にあります。

`UPL004`：`plsql = "interpreter"` で `connect` がないとき、NLS_LANG の地域の既定の日付とタイムスタンプの書式、小数点文字、桁区切り、通貨記号、週の最初の曜日のうち、マニュアルに書かれていないもの。これらによる変換は既定では拒否します。`measured` は AMERICA、JAPAN、CHINA、UNITED KINGDOM、GERMANY、FRANCE について Oracle Database Free 23.26.4 の設定を使い、警告を出します。`unguaranteed` は、記録された選択がないため拒否します。

- この点に含まれないもの：AMERICA の書式や JAPAN、GERMANY、FRANCE の小数点文字のようにマニュアルに書かれた設定は、どのレベルでも使います。`connect` のセッションでは、データベースが設定を示します。それ以外の地域は、どのレベルでも拒否します。
- テスト：`the_formats_of_a_territory_upl004`（crates/cobaltite-rules）、`the_formats_of_nls_lang_by_the_interpreter`（crates/cobaltite-interp）、`the_example_of_units_and_formats_by_the_interpreter`（apps/cobaltite-cli）、`the_territories_of_nls_lang_upl004`（crates/cobaltite-description、Oracle が必要）。
- 調べた記録は [evidence.md](../evidence/plsql.md#plsql-territories) にあります。

`UPL005`：`plsql = "interpreter"` で、ブロックが EXECUTE IMMEDIATE の USING IN OUT に書いたホスト変数と、それ自体が EXECUTE IMMEDIATE のテキストであるブロックがそこに書いたバインド変数。マニュアルでは変数は新しい値を受け取りますが、Oracle Database Free 23.26.4 ではプログラムの変数も、外側のブロックの変数も古い値のままです。既定では、それを含むブロックの実行前に拒否します。`measured` は、ブロックの文がほかの場所でその変数に値を与えるまで、古い値を残します。`unguaranteed` は新しい値を与えます。どちらも警告を出します。

- ブロックの中では、どちらのレベルでも変数は新しい値です。
- この点に含まれないもの：ブロックの変数、`USING OUT :H`、ホスト表の要素、別の EXECUTE IMMEDIATE のテキストの中にある EXECUTE IMMEDIATE（そのバインド変数はホスト変数ではありません）。
- `plsql = "database"` では Oracle が決めます。
- テスト：`a_host_variable_in_using_in_out_upl005`（crates/cobaltite-rules、crates/cobaltite-interp、Oracle が必要な crates/cobaltite-description）、`a_host_variable_in_using_in_out`（crates/cobaltite-plsql）。
- 調べた記録は [evidence.md](../evidence/plsql.md#plsql-host-variable-in-out) にあります。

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
- 診断と一覧は `cobaltite_cli::unspecified` が書き、[json.md](using/json.md) が説明します。診断の ID は lint と同じく点のコードなので、`cobaltite_semantics::ids` には載せません。
- `run` の文書には常に `unspecified` の一覧があり、どの点にも到達しなければ `[]` です。今のところ埋めるのはインタプリタだけです。`test --java` と `test --compiled` では拒否が失敗のテキストから `error.id` を得ますが、受け入れた点はまだ並びません。

## テスト

- 登録簿：コードは一意で形式が正しく、再利用されず、各項目に分類、調査記録、値があること。コードで問い合わせるコードはすべて登録簿にあり、登録簿の項目はすべて製品コードのどこかで問い合わされること：リテラルの `decide("CODE"` または `decide_at("CODE"` です。テスト（`tests` と `test` のフォルダー）と `#[cfg(test)]` の付いた項目は数えないので、場所が削除または改名された項目は失敗します。モジュールとともに登録し、まだ問い合わせていない点（`UMQ001`、`URR035`）は、まだ問い合わされないものとして挙げてあります（`crates/cobaltite-rules/tests/unspecified.rs` の `NOT_YET_ASKED`）。この一覧は減るだけです。
- 各点：`refuse` のテストと、その点が持つ各レベルのテストを一つずつ。コードとマニュアルのページを示します。
- 測った値：コード、測定元、そのバージョンを示すテスト。測定元があるとき（`COBALTITE_COBC`、`COBALTITE_ORACLE`、`tools/mq-qm.sh` の MQ キューマネージャー）は測定元と照らして記録した値を確かめ、ないときは記録した値が使われることを確かめます。
- 文書のコードの表は登録簿から生成し、テストで両者を等しく保ちます。

## 値のない実行時規則

マニュアルが定めていないために方言が値を持たない実行時規則は登録簿の点で、プログラムを下ろす（lowering）ときにリゾルバーが決めます。

- `cobaltite-rules` の `run.rs` の `POINTS` が、そうした規則ごとに範囲別の点を挙げます：上の `URR020`、`URR040`、`URR041`、`URR042` の四つです。
- `Rules::for_programs` は規則が持つポリシーでそれぞれをリゾルバーに問い合わせます。拒否された点は不明のままで、`cobaltite-ir` の `needs` がそれに依存するものを拒否します。その文の末尾には点の拒否が付き、受け入れ方を示します。
- 受け入れられた点は、記録した値または測った値をその規則に与えます。プログラムが通知を持ち、`run`、`ir`、`compile`、`java` はそれを種類 `unspecified` の警告として、ソースファイルごとに一度示します。
- インタープリター、Java、コンパイルしたプログラムは同じプログラムを下ろすので、同じ決定になります。
- 点が拒否されている間、その規則は点の values の最初の値を持ちます。それを読むのは、どの値でも同じ結果になる箇所だけです。たとえば RM/COBOL の `run.arithmetic` は、30 桁までの `+`、`-`、`*` でだけ読まれます。

まだ残っていること（この部分の規模は小さく見積もられていました。台帳のタスクを参照）：

- `SELDOM_NEEDED` は残ります。方言に当てはまらない規則や、マニュアルが述べる動作がその規則のどの値にもない規則のためです。RM/COBOL に値のない規則の多くはこれで、たとえば `run.integer-dates` は RM/COBOL に組み込み関数がないためです。マニュアルが定めていない動作ではないので、点ではありません（「登録簿に入らないもの」を参照）。
- `RunRules` のフィールドは公開です。どの箇所も決定なしに値を読めないよう、リゾルバーに問い合わせるアクセサーにするには、読むすべての箇所が拒否を扱う必要があります：約 1,100 箇所です。
- `run.arithmetic` の `is_limited` と `is_exact` は、まだ本来の対象以外にも読まれます：`cobaltite-ir` の `environment.rs`、`lower.rs`、`operands.rs`、`national.rs`、`cobaltite-runtime` の `calls.rs`、`cobaltite-interp` の `lib.rs`。
- 下ろすときに見つかった拒否は種類 `not-executable` の診断で、文にコードが入ります。コードを `id` とする種類 `unspecified` にはまだなっていません。`cobaltite_ir::Error` にコードを入れるフィールドがないためです。
- 証拠 `open` または `assumed` で実行している規則（一覧の `URR026` から `URR039`、`URR056`、`URR057` のうち、この証拠を持つもの）は、まだ問い合わせていません。既定で拒否すると、ファイル、`CALL`、`COMP-5` の項目を持つ Micro Focus のプログラムがすべて拒否されるので、先に各 crate のテストと例でレベルを明示する必要があります。
- `SELDOM_NEEDED` には `run.arithmetic`、`run.program-names`、`run.files.declaratives-after-close`、`run.files.first-declarative` の代わりの値がまだあります。構文に対応する点があれば解決器が規則を設定し、対応する点のないユーザーの規則ファイルでは、以前と同じくプログラムが必要とする箇所でだけ拒否します。代わりの値はまだ残っています。

## インタープリター、Java、コンパイルしたプログラム

三つはどのレベルでも同じことをしなければなりません。

- 実行前に見つかる点は、三つが共有する `cobaltite-ir` と意味解析で決めます。
- 実行中に見つかる点は、インタープリターとコンパイルしたプログラムが共有する `cobaltite-runtime` と `cobaltite-description` で決めます。
- Java は純粋な Java のままです。`Unspecified.java` は、各点・各レベルでの Rust の決定をその文言とともに持ちます。`crates/cobaltite-java/tests/unspecified.rs` がそれを生成し（`COBALTITE_WRITE_UNSPECIFIED=1`）、ファイルと比べ、`java` で実行して決定を一つずつ Rust と比べます。
- 変換したプログラムは解決済みの方針を表として持ち（`Policy::resolved`）、Rust のコードが `decide` に問い合わせるのと同じように `Unspecified.decide(code, level)` に問い合わせます。
- 警告と拒否の文言はどこでも同じです：モジュールの一つの関数が書き、`Unspecified.java` も同じ文言を持ちます。
- `cobaltite java` は、解析と下位変換が受け入れた点について `run` と同じ警告行を、ファイルごとに一度出します（`apps/cobaltite-cli/tests/unspecified.rs` の `java_warns_as_run_does_uca017_hrlhlhooxt08_udt042_hrlhlhpdf60a`）。
- 相互検証のテストは、各ケースを三つのレベルでインタープリター、Java、コンパイルしたプログラムに通し、出力、終わり方、失敗、`unspecified` の一覧をバイト単位で比べます。
- 選んだ値を実現できないバックエンドは、コードとバックエンドの名前を示して拒否します。

## 一覧

[unspecified-inventory.tsv](../unspecified-inventory.tsv) は、マニュアルが述べていない、または結果を未定義としているために拒否する箇所、値のない実行時規則、証拠 `open` または `assumed` で受け入れている実行時規則の一覧です。

- 行の出どころ：`crates/` で拒否の文言の言い回しから見つけ、手で絞り込んだ箇所、実行時の未定義の結果、値のない実行時規則（`SELDOM_NEEDED` の代用値と、実行全体を拒否する箇所）、受け入れている規則、MQ、その後に登録した各点。
- 分類は第一の見立てです：`undefined`、`unspecified`、多くの行は `unknown`。
- 登録済みの点にはどれも行があります。その点のコードの行か、提案したコードの行で状態の欄がその点を示すものです（テスト `every_point_has_a_row_in_the_inventory`、crates/cobaltite-rules）。
- コードは提案です。登録簿のタスクが、一つの点である箇所（インタープリターとコンパイルしたプログラムでの同じ検査など）をまとめます。

一覧からわかること：

- 登録簿で測った値を持つ点：`UCA001`、`UCA002`、`UDT044`、`UDT045`、`UFI030`、`UFI049` は GnuCOBOL で、`USQ006`、`USQ007`、`USQ008`、`USQ051`、`USQ056`、`USQ060`、`USQ061`、`USQ062`、`USQ068`、`USQ120`、`USQ122`、`UPL001`、`UPL002`、`UPL003`、`UPL004`、`UPL005` は Oracle Database Free で測りました。
- 測定元が GnuCOBOL の画面の箇所（`USC`）は測定済みです。GnuCOBOL の方言の規則になるか、測定結果を添えて拒否のままです。
- 実行時規則（`URR`）のうち、GnuCOBOL の値を使うのは `ISO1985` のものだけです。
- SQL の点（`USQ`）のうち、Micro Focus OpenESQL の点には測定元がありません。Pro*COBOL の点は、データベースと SQLLIB のどちらが決めるかをそれぞれ確かめる必要があり、測れるのは前者だけです。
- MQ：プログラムが 2 進項目を宣言していないときの MQLONG フィールドのバイト順と、C の宣言と異なる MQSD の COBOL 宣言。
- PL/SQL：言い回しからは点が見つかりません。インタープリターの拒否の多くはまだ実装していないものです。その点（`UPL`）の測定元は Oracle Free です。

## 未解決の問題

- 決定済み：今は証拠 `open` または `assumed` で実行している実行時規則は登録簿に入り、他の点と同じく既定で拒否します。それを必要とするテストや例はレベルを明示します。
- GnuCOBOL を測定元とする項目：測れば規則になり、これは既存の証拠の規則どおりです。登録簿はそれらを測るまでのあいだだけ持ちます。

## 実装

タスクは次の順です。最初のタスクが他のすべてに先立ち、その後の領域ごとのタスクは並行できます。

1. モジュール：登録簿の形式、読み込み、リゾルバー、`cobaltite.toml` と `--unspecified` からの `Policy`、通知の受け口、診断と JSON の項目、`Unspecified.java` とその生成、登録簿のテスト、文書（json.md、このページ）。この時点ではどの点も移しません。完了。
2. 実行時規則：`SELDOM_NEEDED` をなくし、`RunRules` にリゾルバーに問い合わせるアクセサーを持たせ、本来の対象以外に読まれている規則を分けます。
3. 領域ごとに一つのタスクが、その箇所をリゾルバーに移します：登録簿の項目、調査記録、各レベルのテスト、Java の側。
   - Micro Focus と Pro*COBOL が先：`UAR`、`UDI`、`USQ`、次に `UOO`、`UXJ`、`USC`、`UNC`、`UDT`、`UFI`、`UCA`、`UCB`。
   - その後 `UCI`、`UDL`、`UMQ`。
   - GnuCOBOL の点は `cobc` で測り、代わりに規則にします。
