# 手册没有确定的行为

彻底查找手册之后仍不能确定程序会做什么时，由一个模块决定 Cobaltite 怎么做：拒绝，或者带警告接受。默认是拒绝，只有少数另有规定的点除外。

- 状态：模块已经实现：登记表、解析器、`[unspecified]` 和 `--unspecified`、诊断、`Unspecified.java`。各点均已登记（见[已登记的点](#已登记的点)）；遇到它们的位置会询问解析器。其余位置由[各领域的任务](#实现)迁移。
- 所有位置都列在 [unspecified-inventory.tsv](../unspecified-inventory.tsv) 中，并附有建议的代码。
- 先查找。只有按 [evidence.md](evidence/README.md) 的步骤查完并记录之后，一个条目才能进入登记表。

相关：[evidence](evidence/README.md) · [json](using/json.md) · [lint](using/lint.md) · [semantic rules](execution/semantic-rules.md)

## 三个级别

每个点有三个级别之一，在 `cobaltite.toml` 中设置；默认是 `refuse`，但在[已登记的点](#已登记的点)中其他级别标有 `(default)` 的点除外。

| 级别 | 做什么 | 诊断 |
|---|---|---|
| `refuse` | 什么都不执行，与现在相同 | 错误，带该点的代码 |
| `measured` | 使用在允许的来源上实测的值 | 警告，写明来源及其版本 |
| `unguaranteed` | 使用登记表中记录的 Cobaltite 自己的选择 | 警告，说明该行为不受保证 |

- 选择 `measured`，但该方言没有允许的来源，或者没有记录的值时，仍然拒绝。消息说明是这两种情况中的哪一种。
- 选择 `unguaranteed`，但该点没有记录的选择时，仍然拒绝。
- 默认为 `unguaranteed` 的点按记录的选择继续执行，并在运行之后给出一条警告，因为在那里停止会停掉结果符合一般预期的普通程序。设为 `refuse` 时它与其他点一样停止：`--unspecified refuse`、`--unspecified CODE=refuse`，或在 `cobaltite.toml` 中作同样的设置。
- 程序运行时不做任何实测。值事先测好，记录在登记表中，并由测试固定。

## 允许的实测来源

只有以下来源算数；每个只适用于自己的领域。

| 来源 | 用于 | 说明 |
|---|---|---|
| GnuCOBOL，`cobc` 3.2 | GC 方言 | 对 GC 来说，实测值本身就是证据。GC 的点一经实测就不再是未确定的：它成为证据为 `measured` 的规则，并离开登记表。 |
| Oracle Database Free | Pro*COBOL 和 PL/SQL：数据库回答的内容 | 不包括预编译器和 SQLLIB：Oracle Free 没有 Pro*COBOL。 |
| IBM MQ 开发版队列管理器及其 C 客户端 | MQI 调用 | 只限队列管理器和客户端所做的事。 |

- IBM、Micro Focus、富士通和日立的编译器及运行时系统永远不是来源。
- 因此对 Micro Focus、IBM COBOL、CICS、DL/I、RM、富士通和日立的点，`measured` 会拒绝。

## 分类

每个条目带有一个分类，沿用 ISO COBOL 标准的术语。

- `undefined`：手册或标准说结果未定义，或者程序不得这样做。
  - 在 Micro Focus 默认指令下，没有 ON SIZE ERROR 的除以零。
  - 读到较短记录之后记录区的其余部分（IBM）。
- `unspecified`：标准把选择留给实现者（ISO 的“unspecified”和“implementor-defined”），而厂商手册没有写明它的选择。
  - `ISO1985` 中证据为 `open` 的规则，以及 IBM 的 `run.remainder`。
- `unknown`：手册既没有禁止，也没有留给实现者；它只是没有写，或者各页之间互相矛盾。
  - 大多数点：CICS 的“API reference 没有说接下来怎样”，Micro Focus 类库的方法。

分类出现在每条诊断中，也可以在配置中指定。它不改变默认值。

## 不在登记表中的内容

以下内容保持原样，策略不涉及它们：

- 尚未实现的功能，例如 MQ 的消息句柄。修复办法是实现它。
- 手册称为错误的内容。它仍然是错误。
- 用户可以提供的内容：平台、源代码的编码、输入描述、`cics.tctua`。
- 尚未调研的方言规则，例如富士通的运行时规则。先查找。
- 岛式解析器没有识别的语句。

## 模块

模块是 `cobaltite_rules::unspecified`，即现有 crate 中的一个模块，而不是单独的 crate。

- 已有 13 个 crate 依赖 `cobaltite-rules`，其中包括所有后端：`cobaltite-ir`、`-interp`、`-runtime`、`-description`、`-java`、`-llvm`、`-native`、`-semantics`、`-project` 和命令行。`cobaltite-cobol` 和 `cobaltite-parser` 经由 `cobaltite-grammars` 依赖它。
- `cobaltite-plsql` 新增这个依赖。`cobaltite-rules` 只依赖 `cobaltite-core`，所以不会形成循环。
- 实测值取决于方言及其版本，规则文件也是如此。解析器（resolver）需要 `Rules`，而只有这个 crate 有它。单独的 crate 无论如何都需要 `cobaltite-rules`，否则就要复制它。

### 登记表

登记表是一组 TOML 文件 `crates/cobaltite-rules/unspecified/<area>.toml`，与规则文件一样用 `include_str!` 读入。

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

有允许来源的点还记录实测结果，每个来源和版本一张表（这里是一个 SQL 的点；CICS 没有允许的来源）：

```toml
[[USQ001.measured]]
source = "oracle-free"      # or "cobc", "ibm-mq"
version = "23.5"
value = "..."
test = "crates/cobaltite-interp/tests/sql/cases.rs::..."
```

- `values`：提出询问的位置可以接受的值。该位置用自己的解析函数读取值，与运行时规则使用 `choice` 相同。
- `searched` 指向 [evidence.md](evidence/README.md) 中的查找记录。
- `default = "unguaranteed"`：命令行和项目都没有设置时的级别。它需要 `[….unguaranteed]` 中有选择。没有这个键时为 `refuse`，不必写出。
- 代码永不复用。不再需要的点（例如找到了手册）移到 `retired` 列表并写明原因。

### 解析器

一个解析器把策略和登记表变成一个决定：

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

- 策略随 `Rules::unspecified` 传递，所以每个拿到规则的位置都能询问：`registry().decide("UCI031", &rules.unspecified)`。`cobaltite_project::rules_of` 把项目对该文件的策略放在那里，命令行再加上 `--unspecified`。
- 实测值只有在其来源允许用于该点的范围时才算数。记录了多个时它们必须一致，通知写出最后一个；否则 `measured` 拒绝。
- 每个后端只询问 `decide`。没有任何 crate 为这些点保留自己的开关。
- `Refusal` 保留现在的文字，并加上代码，以及用户可以设置的级别（如果该点有的话）。
- `Notice` 进入每个运行单元唯一的收集处。命令行把它变成下文的诊断。

## 配置

策略写在 `cobaltite.toml` 的 `[unspecified]` 节中，顺序与 `[lint]` 相同。

```toml
[unspecified]
default = "refuse"                     # refuse | measured | unguaranteed
classes = { undefined = "refuse" }
rules = { UCI = "unguaranteed", UCI031 = "refuse", "unspecified.sql.lob-write-without-last" = "measured" }

[[override]]
files = "legacy/**"
unspecified = { rules = { UOO = "unguaranteed" } }
```

- 项目：`[unspecified]`，然后适用于该文件的每个 `[[override]]`；后面的替换前面对同一个键的设置。一个点取其代码或名称的级别，否则取其代码最长前缀的级别，否则取其分类的级别，否则取项目的默认值，否则取该点自己的默认值（几乎都是 `refuse`）。因此项目的 `default = "refuse"` 也会停止那些自己会继续执行的点。
- 命令行优先于项目。`--unspecified LEVEL` 让每个点都取这个级别，不管项目怎么设置，例如 CI 中用 `--unspecified refuse` 做严格的运行。`--unspecified KEY=LEVEL` 设置代码、前缀、名称或分类，并优先于命令行的级别。它用于 `check`、`run`、`test`、`ir`、`java` 和 `compile`。
- 项目的策略随 `ParserSettings::unspecified` 传递，由 `cobaltite_project::rules_of` 放进规则，所以命令行、语言服务器和桌面应用读到的都一样。
- `Config::parse` 和 `Project::new` 拒绝有错误的策略；`[[override]]` 的错误信息写出它的位置和文件。
- 不存在的代码、前缀、名称、分类或级别是 `cobaltite.toml` 的错误：退出码 2，与 `[lint]` 相同。
- 运行中遇到的点采用到达它的语句所在源文件的策略；被调用的程序、嵌套程序、方法和声明部分中的语句，以及几个程序共用的 `EXTERNAL` 文件，也是如此。
- 来自 copybook 的语句采用复制它的程序的策略：针对 copybook 的 `[[override]]` 中只有 `encoding` 有效。
- 不属于任何语句的内容，即运行时配置文件和运行的命令行，采用第一个程序的策略。
- `compile` 和 `java` 在翻译时解析策略，并把它记录在结果中。换一种策略需要重新编译。

## 代码

代码由 3 个字母和 3 个数字组成，与 lint 代码相同，并且都以 `U` 开头。没有任何 lint 组以 `U` 开头，所以两者不会冲突；由测试保证。

| 前缀 | 领域 |
|---|---|
| `URR` | 规则文件中的运行时规则，运行时未定义的结果 |
| `UAR` | 算术 |
| `UDT` | 数据、语句、内部函数 |
| `UNC` | DBCS 和国家字符 |
| `UFI` | 文件和 SORT |
| `UCA` | CALL、ENTRY、程序名 |
| `UCB` | COPY 和拷贝簿查找 |
| `UDI` | 指令、选项、运行时配置 |
| `USR` | 源文件的文本：其行 |
| `USC` | 屏幕、ACCEPT 和 DISPLAY |
| `UXJ` | XML 和 JSON |
| `UOO` | Micro Focus 类库 |
| `USQ` | EXEC SQL |
| `UPL` | PL/SQL 解释器 |
| `UMQ` | IBM MQ |
| `UCI` | CICS |
| `UDL` | DL/I |
| `UTP` | 日立 OpenTP1 |

名称是 `unspecified.<area>.<name>`，与 lint 规则的 `lint.<group>.<name>` 对应。

## 已登记的点

现在登记表中的点，以及能接受它们的级别。由测试保持各行与登记表一致。

| 代码 | 名称 | 分类 | 范围 | 级别 |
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

- `UCA001`、`UCA002`（GC）：形式参数以 OpenCOBOL 1.1 Programmers Guide（6.1.4.2.2，注 6，p. 6-6）未提到的方式没有得到存储时的省略实参条件（`IS OMITTED`）；GnuCOBOL Manual 3.2 没有这一条件。
  - `UCA001`：本身被省略的形式参数在 `CALL` 中整体以 `BY REFERENCE` 传下去。默认在传递它的 `CALL` 处拒绝；`measured` 像 cobc 3.2 那样把它作为省略传下去，并给出警告。Micro Focus 按其手册页把它作为省略传下去（HRLHLHPDF60L，一般规则 1c）。
  - `UCA002`：空地址作为实参：`NULL`，或没有地址的 `BASED` 或 `LINKAGE` 项；以及地址被 `SET ADDRESS` 改变的形参。默认在求值 `IS OMITTED` 处拒绝；`measured` 像 cobc 3.2 那样使条件跟随形参现在的地址，并给出警告。
  - `unguaranteed` 两者都拒绝，因为没有记录的选择。实测记录在 [evidence](evidence/README.md#omitted-and-instance-of-t0426)。
- `UCA017`（MF）：调用原型（`PROGRAM-ID. ... IS EXTERNAL`）的 `PROCEDURE DIVISION` 首部中的 `INVOKED`，Dialog System 的拷贝簿 `DSLANG.CPY`（1994 年）用它定义词汇。没有页面定义它：`INVOKED` 只在嵌套于外部类中的方法接口定义里（HRLHLHOOXT08），调用原型的首部没有它（HRLHLHDPF602、HRLHLHPDF604IMG）。检索记录见[证据](../evidence/README.md#micro-focus-invoked-as-in-a-call-prototype-t0450-2026-12-25)。
  - 在分析程序时判定，所以 `check` 把它作为 `unspecified` 类的错误拒绝（退出码 1），`run` 和 `java` 在执行任何东西之前拒绝该源程序；语法在所有级别都解析它，使用它所定义的语句的程序因而可以读入。
  - 默认在该短语处拒绝；`unguaranteed` 按原样接受该短语，不套用方法接口定义的规则（程序没有对象，所以不要求 `<SELF>`），并给出指名 HRLHLHOOXT08 的警告；`measured` 拒绝，因为 MF 没有可以实测的来源（GnuCOBOL 没有 `INVOKED`）。原型从不运行，它所定义的语句也不执行。
  - 测试：`invoked_in_a_call_prototype_is_uca017_hrlhlhooxt08_hrlhlhpdf604img`（`crates/cobaltite-semantics/tests/invoked.rs`）、`invoked_in_a_call_prototype_is_refused_before_running_uca017_hrlhlhooxt08_hrlhlhpdf604img`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`invoked_in_a_call_prototype_is_refused_as_by_run_uca017_hrlhlhooxt08`（`crates/cobaltite-java/tests/micro_focus.rs`）、`check_refuses_invoked_in_a_call_prototype_uca017_hrlhlhooxt08_hrlhlhpdf604img`（`apps/cobaltite-cli/tests/unspecified.rs`）。
- `UCA018` 到 `UCA021`（MF）：调用约定 1024，此时 `CALL` 的 `RETURNING` 数据项是被调用程序的第一个参数（HHMXCHMIXL19；12.0 的 rmz1742952253454）。可以运行的部分见 [execution.md](dialects/compatibility/execution.md#the-call-convention-1024)；检索记录见[证据](evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)。
  - `UCA018`：`CALL` 和它所调用程序的首部中只有一方有 `RETURNING`。没有页面说明另一方得到什么。`unguaranteed` 按 RM/COBOL 执行（Language Reference 12，pp. 190-191、283），并给出警告：`CALL` 的数据项保持原值，首部的数据项视为省略。HRLHLHPDF804 把对不返回值的程序使用 `GIVING` 称为错误；在 RM/COBOL 中不是错误。编译后的程序给不出警告：选择此项时，用字面量的 `CALL` 不能编译，对数据项中的名称或指针的 `CALL` 在执行到时结束编译后的程序。
  - `UCA019`：`CALL` 的约定与被调用程序的约定不同（0 和 1024）。此时 COBOL 系统“may become corrupt”（HRLHLHPDF804、HRLHLHDPF602），所以没有级别接受它。
  - `UCA020`：1024 下的 `RETURNING ADDRESS OF`：地址通过系统区返回（HRLHLHPDF804），而 1024 不使用系统区。没有级别接受它。
  - `UCA021`：程序与运行时系统之间的 1024：对单元测试、DL/I、Pro*COBOL、OpenTP1、MQI 的例程或 `X"AF"` 的 `CALL`，带 `RETURNING` 的 `INVOKE`，以及首部有 `RETURNING` 的方法、CICS 程序或由 entryCallback 调用的程序。所有例程中，12.0 的页面只提到 XML Extensions 和与 RM/COBOL 兼容的例程（iik1742952253329）；sjz1742952238557 还说 `CALL "SYSTEM"` 只有在 1024 下才与 RM/COBOL 兼容。没有级别接受它。对库中的例程（如 `CBL_OR`），消息给出办法：`CALL-CONVENTION 0 IS STD` 和 `CALL STD`。
  - 用字面量的 `CALL` 在运行之前被拒绝；用数据项中的名称或指针的 `CALL` 在执行处被拒绝。Java 拒绝所有使用约定 1024 的程序。
- `UCA022`（MF）：标准调用约定下，`CALL` 的 `RETURNING` 或 `GIVING` 之后的数据项不是数字，并且大于系统区（4 字节，地址为 8 字节时是 8 字节）。此时系统“may”变得“catastrophically corrupt”（HRLHLHDPF602），所以没有级别接受它。无论 `CALL` 调用什么，都在运行之前拒绝。长度到 `CALL` 时才知道的部分，如 `T(J:N)`，在 `CALL` 处拒绝，不进入程序；没有该程序时执行 `ON EXCEPTION`，不拒绝。可以运行的部分见 [execution.md](dialects/compatibility/execution.md#by-value-和-returning)；检索记录见[证据](evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)。
- `UCA030` 至 `UCA037`（MF）：调用原型和程序原型。可以运行的部分见 [execution.md](dialects/compatibility/execution.md#call-prototypes-of-micro-focus)；检索记录见[证据](evidence/README.md#mf-prototypes)。它们在运行之前决定；只有 `UCA036` 的实参是数据项时例外，因为其值在执行 `CALL` 时才知道。`measured` 拒绝，因为 MF 没有可以测量的来源。`unguaranteed` 给出警告，并且：
  - `UCA030`，不符合原型的 `CALL`（HRLHLHDPF602、HRLHLHCPRO01U905），或在 `PROTOTYPE"REQUIRED"` 下没有原型的 `CALL`（HRCDRHCDIR7K）：按所写执行，不从原型取得任何内容。在 `PROTOTYPE"SEVERE"` 下每个级别都拒绝。
  - `UCA031`，源程序中的程序或 `ENTRY` 的描述与其调用原型或程序原型不同：不作比较，`CALL` 按原型执行。
  - `UCA032`，`CALL` 的名称有多个描述不同的调用原型，或只有多个描述不同的程序原型：第一个起作用。`CALL` 与多个程序原型中的每一个都相符时，不涉及此点，直接运行。描述相同的原型（例如同一个 COPY 库被复制两次）算作一个。
  - `UCA033`，原型在其他程序之后，而原型“must precede all other types of source units”（HRLHLHPDF101）：如同放在最前面一样起作用。
  - `UCA034`，规则没有提到的类（例如字母类或国家字符类，HRLHLHCLANU034）的形参，其实参的描述与它不同：不检查。
  - `UCA035`，数字字面量对应的数字形参不是与它大小相同的 `BY VALUE` 二进制整数（HRLHLHEXAM02）：按没有原型时那样传递。
  - `UCA036`，不带 `BY SIZE` 的 `DELIMITED` 形参的实参全是空格：x"00" 是它的第一个字符。
  - `UCA037`，字面量 `CALL` 的程序原型（`IS PROTOTYPE`）写明了 `CALL` 没有写明的内容（调用约定、`BY VALUE` 或 `BY REFERENCE`、数字的大小），或者含有 `DELIMITED`、`ANY` 或 `REPEATED`；页面只对调用原型说明这两种情况（HRLHLHDPF602）：`CALL` 像从调用原型那样取得这些内容。
  - 测试：`crates/cobaltite-interp/tests/micro_focus_prototypes.rs`，每个代码一个测试；程序原型见 `apps/cobaltite-cli/tests/prototype_cases.txt`。
- `UCA040`（MF）：`CALL` 一个不返回值的运行时系统例程时，`RETURNING` 或 `GIVING` 之后的数据项。“It is an error to specify the GIVING phrase for a called program that does not return a value”（HRLHLHPDF804），没有页面说明这时数据项的内容。检索记录见[证据](evidence/README.md#returning-of-a-call-of-a-run-time-routine)。
  - 涉及的例程：单元测试、DL/I、Pro*COBOL 的 SQLLIB、OpenTP1、MQI 的例程，以及 `X"AF"`。任何方言的程序调用它们时都适用。
  - 默认在执行 `CALL` 时、例程做任何事之前拒绝；`CALL X"AF"` 在运行之前拒绝。
  - `unguaranteed` 让数据项保持不变，如同 `CALL` 没有 `RETURNING`，并给出警告。编译后的程序和 Java 也是这样，并在运行结束时给出这个警告。
- `UCA041`（MF）：`STOP RUN` 的，或最先运行的程序中 `GOBACK` 的 `GIVING` 或 `RETURNING` 之后，由不是 `COMP-5` 的数据项给出的运行状态。它在运行任何内容之前被拒绝，只被调用的程序不会遇到这个点。数据项“must be of the type and usage that is expected by the operating system”（HRLHLHPDFC06），没有页面说明其他数据项会让系统得到什么。检索记录见[证据](../evidence/README.md#status-of-the-run-from-an-item-which-is-not-comp-5)。
  - 适用于大小与状态相同的数据项：`COMP`、`COMP-3`、`DISPLAY`、`COMP-X`、浮点数、文本、组或数据项的一部分，以及 `PICTURE` 中有小数位或 `P` 的 `COMP-5`。指针和地址不能用 `MOVE` 送入数字，在每个级别都被拒绝。
  - 默认拒绝。只被调用的程序会返回该数据项，不询问这个点。解决办法见[用户指南](using/status.md)。
  - `unguaranteed` 让系统得到把数据项 `MOVE` 到 `COMP-5` 数据项的结果，并给出警告。编译后的程序和 Java 也是这样。
- `UCA042`（MF）：`CBL_TOUPPER` 或 `CBL_TOLOWER` 遇到第二个字节是会被例程改变的 ASCII 字母的双字节字符，例如 Shift_JIS 的“ア”X"8341"。调用这两个例程的 `C$TOUPPER` 的页面说明只转换值不超过 128 的字符（BKPPPPLIBRS092）；没有页面说明双字节字符（HRCLRHCALL53、HRCLRHCALL52）。检索记录见[证据](../evidence/micro-focus.md#mf-library-text-logic)。
  - 默认在 `CALL` 处拒绝，不改变任何内容。其他大于 127 的字节不属于这个点：它们保持不变，周围的字母改变。没有给出编码或为 UTF-8 时，无从得知字符从哪里开始：在不是 UTF-8 的字节中，大于 127 的字节之后每个会改变的字母都属于这个点。
  - `unguaranteed` 保留该双字节字符不变，并给出警告。编译后的程序和 Java 相同。
- `UCA044`（MF）：逻辑例程、`X"F4"` 或 `X"F5"` 的两个参数重叠，但不是同一存储。没有页面说明例程读取它先前已改变的字节时得到什么。`unguaranteed` 从左起逐字节处理。
- `UCA050`（MF）：不带 `RETURNING` 的 `CALL` 所调用的程序返回比系统区短的字母数字数据项之后的 `RETURN-CODE`。数据项如同用 `MOVE` 送入系统区（HRLHLHPDF907），而 `RETURN-CODE` 把系统区当作 `COMP-5` 数（HRLHLHPDF804）：得到的是数据项中的数，还是其字符加上后面的空格，没有页面说明。运行在该程序返回时结束（[依据](../evidence/micro-focus.md#mf-returning-short-item)）。
- `UCA051` 和 `UCA053` 到 `UCA056`（MF）：字节流文件的例程，`CBL_CREATE_FILE` 到 `CBL_FLUSH_FILE`。处理办法见[库例程](using/library-routines.md#字节流文件)。检索记录见[证据](../evidence/micro-focus.md#mf-library-byte-streams)。
  - `UCA051`：从文件之内开始并越过文件末尾的 `CBL_READ_FILE` 的状态。末尾之前的字节会给出（HRCLRHCALL7C）；没有页面说明状态。`unguaranteed`：0。
  - `UCA053`：没有页面给出编号的失败的编号：句柄没有打开或不是为此打开；没有权限；是文件夹；文件夹不存在；没有名字（HRCLRHCALL7J）。它不是 0，所以与 0 比较不是未定点。`unguaranteed`：文字相符的运行时错误的 9/nnn。
  - `UCA054`：`CBL_WRITE_FILE` 在文件末尾之后写入字节（HRCLRHCALL57）。`unguaranteed`：原末尾与这些字节之间是 x"00"。
  - `UCA055`：页面没有的值，例如 access-mode 2 时的 deny-mode 1，或大于缓冲区的 byte-count（HRCLRHCALL3G、HRCLRHCALL3K）。没有级别接受它。
  - `UCA056`：同一次运行中，这样的例程和 COBOL 的 `OPEN` 同时打开同一个文件（Server Express 2.0 的 fhbyte）。没有级别接受它。
  - `UCA051` 和 `UCA053` 在程序查看状态时询问，在运行结束时也会为运行的状态询问。查看之前有了新值就不再询问。其余的在 `CALL` 处询问，此时文件还没有被触及。编译的程序和 Java 也是如此。
- `UCA057` 到 `UCA065`（MF）：文件、文件夹和文件名的例程，`CBL_CHECK_FILE_EXIST` 到 `CBL_LOCATE_FILE`。处理办法见[库例程](using/library-routines.md#文件文件夹和名字)。检索记录见[证据](../evidence/micro-focus.md#mf-library-files)。
  - `UCA057`：没有页面给出编号的失败的编号：缺少文件夹、没有权限、该是文件的地方是文件夹、磁盘已满、没有名字（HRCLRHCALL7J）。它不是 0，所以与 0 比较不是未定点。`unguaranteed`：文字相符的运行时错误的 9/nnn。
  - `UCA058`：没有运行时错误与之相符的失败的编号：要创建的文件夹已存在，要删除的文件夹不为空或不是文件夹，或当前文件夹太长，放不进 `CBL_READ_DIR` 的数据项。与 0 比较不是未定点。没有级别给出编号。
  - `UCA059`：对不存在的文件使用 `CBL_CHECK_FILE_EXIST` 之后的详细信息（HRCLRHCALL1I）。`unguaranteed`：与调用之前相同。
  - `UCA060`：没有页面说明结果的文件或文件夹：通配符、对文件夹使用 `CBL_CHECK_FILE_EXIST`、把文件复制到它自己、重命名为已有的名字或移到其他文件夹（HRCLRHCALL3R）、本次运行或另一个运行已打开的文件、用 `CBL_DELETE_DIR` 删除当前文件夹。没有级别接受它。
  - `UCA061`：页面中没有的值：组的长度不是 24、超出数据项的长度或偏移量、保留的 user-mode、之前没有调用就使用 user-mode 2、非法的名字（HRCLRHCALL4D、HRCLRHCALL2S、HRCLRHCALL2T、fhdire）。没有级别接受它。
  - `UCA062`：`CBL_SPLIT_FILENAME` 对根目录中的文件（如 `/file.ext`）给出的路径（HRCLRHCALL4D）。`unguaranteed`：分隔符，一个字节。
  - `UCA063`：在 Linux 和 UNIX 上，`CBL_SPLIT_FILENAME` 的名字中的反斜杠或冒号；它们在那里是名字的字符（HRCLRHCALL4D）。`unguaranteed`：按页面的说法，它们是分隔符。
  - `UCA064`：在没有驱动器的 Linux 和 UNIX 上，`CBL_JOIN_FILENAME` 的路径只有一个字母（HRCLRHCALL2S）。`unguaranteed`：它是文件夹，不加冒号。
  - `UCA065`：拆分和组合使用 23 字节的组，如较早的示例所写（Server Express 2.0 的 fhdire）。`unguaranteed`：最后一项得到它仅有的一个字节。
- `UCA069` 到 `UCA077`（MF）：内存，`CBL_ALLOC_MEM` 和 `CBL_FREE_MEM`。处理办法见[库例程](using/library-routines.md#内存)。检索记录见[证据](../evidence/micro-focus.md#mf-alloc-mem)。
  - `UCA069`：`CBL_ALLOC_MEM` 的大小为 0（HRCLRHCALL1B）。`unguaranteed`：一个字节，状态为 0。
  - `UCA070`：`CBL_ALLOC_MEM` 的 flags 中有保留位，即位 1 或位 4 到 31，手册要求它们为零（HRCLRHCALL1B）。`unguaranteed`：该位不起作用。
  - `UCA071`：`CBL_ALLOC_MEM` 申请共享内存（flags 的位 0），全部合计超过 64000 字节（HRCLRHCALL1B、HRCLRHCALL1C）。`unguaranteed`：照样分配。
  - `UCA072`：程序写入之前，`CBL_ALLOC_MEM` 所给内存的内容：手册说没有初始化为任何值（HRCLRHCALL1B）。运行在使用这些内容时结束，而不是在 `CALL` 处。`unguaranteed`：`x"00"`。
  - `UCA073`：`CBL_ALLOC_MEM` 的状态不为 0 时，原先不是 `NULL` 的指针的值（HRCLRHCALL1B）。运行在使用该指针时结束。`unguaranteed`：指针保持原值。
  - `UCA074`：`CBL_ALLOC_MEM` 的指针低于 01 层：手册要求它在 01 层（HRCLRHCALL1B）。可先分配到 01 层的指针，再用 `SET` 把它赋给另一个指针。`unguaranteed`：与 01 层相同。
  - `UCA075`：`CBL_FREE_MEM` 的指针为 `NULL`（HRCLRHCALL27）。`unguaranteed`：什么也不做，状态为 0。
  - `UCA076`：`CBL_FREE_MEM` 的地址不是 `CBL_ALLOC_MEM` 所给内存的地址，或者该内存已经释放（HRCLRHCALL27）。任何级别都不接受。
  - `UCA077`：`INITIAL` 程序结束之后，使用或释放它用 `CBL_ALLOC_MEM` 得到的内存（HRCLRHCALL1B、HRLHLHPDF907、HRLHLHPDF805）。`unguaranteed`：内存还在，可以释放。
  - `UCA057` 到 `UCA059` 在程序查看状态或详细信息时询问，运行结束时对运行的状态也是如此。其他的在 `CALL` 处询问，在文件改变之前。编译的程序和 Java 也是如此。
- `UCA066` 和 `UCA067`（MF）：一次 `CALL` 或对函数的引用给同一个参数两处存储。处理办法见[调用](using/calls.md#一个参数得到两个实参)、[函数](using/functions.md#两个存储的引用)。检索记录见证据：[名称写了两次](../evidence/micro-focus.md#mf-parameter-named-twice)、[同一存储](../evidence/micro-focus.md#mf-parameter-which-redefines)。
  - `UCA066`：首部的 `USING` 之后同一个名字出现多次（HRLHLHDPF602）。`unguaranteed`：以最后一个实参为准。
  - `UCA067`：`USING` 之后有存储相同的两个数据项（两个形参，或形参与返回项）：某个数据项和重定义它的数据项，或同一记录区的记录（HRLHLHDPF602）。`unguaranteed`：每个名字使用自己的实参；同一记录区的记录得到最后一个实参。
  - 用字面量的 `CALL`，如果已知实参不同，在运行之前拒绝；其他的在 `CALL` 处拒绝。两个实参从同一个字节开始时不询问。编译的程序和 Java 还不支持 `unguaranteed`。
- `UCA078`（MF、IBM）：几个记录通过 `REDEFINES` 共用一个存储，程序设置或读取其中一个的地址，而结果取决于其中的形参这时在哪里：有两个或更多形参，或使用 `STICKY-LINKAGE`。处理办法见[调用](using/calls.md#address-beside-redefined-parameters)。检索记录见[证据](../evidence/micro-focus.md#mf-parameter-which-redefines)。
  - 在运行之前拒绝，每个这样的存储一次。IBM 较早的手册中所有记录共用一个寄存器（Enterprise COBOL 3.2 Language Reference，p. 11），较新的手册中每个名称有自己的实参（Enterprise COBOL 6.4 Language Reference，p. 261）。对 Micro Focus，HRLHLHPDFC03 只说明所写数据项的地址。
  - `unguaranteed`：每个形参使用自己的实参，直到某个语句给出地址；此后该存储的所有记录都在这个地址。首部有多个这样的形参时，Java 在每个级别都拒绝。
  - 使用 Micro Focus 的 `STICKY-LINKAGE` 时，一个形参就够了：不在 `USING` 之后的记录保留其链接（HRCDRHCDIR6S），又与形参是同一个存储（HRLHLHPDF40K）。两者都使用，或只读取地址而没有语句给出地址时，会询问该点。`unguaranteed`：两者都使用形参的链接。
  - 有多个形参时，对这样的记录使用 `BY REFERENCE ADDRESS OF`，或用 `EXEC CICS` 的选项设置其地址，在每个级别都拒绝。
- `UCA079` 至 `UCA081`（MF）：用户函数，即 `FUNCTION-ID`。处理办法见[用户函数](using/functions.md#没有页面说明的点)。检索记录见[证据](../evidence/micro-focus.md#mf-user-functions)。
  - `UCA079`：对函数的名字使用 `CALL` 或 `CANCEL`（HRLHLHPDF804、HRLHLHPDFX08）。用字面量时在运行之前拒绝，用数据项时在该语句处拒绝。没有级别接受它。
  - `UCA080`：同一源文件中的程序和函数同名（HRLHLHPDFX08、HRLHLHPDF206）。在运行之前拒绝。没有级别接受它。
  - `UCA081`：查看函数的返回项，而本次激活中还没有任何语句给它赋值（HRLHLHDPF602、HRLHLHCPRO01U052）。`unguaranteed`：数值项为零，其他项为空格。编译的程序也是如此；Java 不支持用户函数。
- `UCA082`（MF）：同时使用 `NOCASE` 和 `FOLD-CALL-NAME"LOWER"` 时，名字中有大写字母的 `SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM` 中的名字。处理办法见[含小写字母的名字](using/program-names.md#small-letters-with-case)。检索记录见[证据](../evidence/micro-focus.md#mf-case-default)。
  - 同时使用 `NOCASE` 和 `FOLD-CALL-NAME"LOWER"` 时，名字中有大写字母的 `SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM` 要判定：该指令不影响这个名字（HRCDRHCDIR3F），而且没有页面说明此时 `NOCASE` 做什么（HRCDRHCDIR1R）。名字全是小写时没有歧义。
  - `unguaranteed`：名字按原样使用。存在这样的语句时，Java 在该处停止，并拒绝这个级别。
- `UCA083`（MF）：同一个程序既用自己的名字又用文件名调用。处理办法见[按文件名调用的程序](using/program-names.md#a-program-called-by-the-name-of-its-file)。检索记录见[证据](../evidence/micro-focus.md#mf-file-names-of-programs)。
- `UCI001` 至 `UCI054` 和 `UCI056`（CICS）：没有级别能接受它们，因为 CICS 没有允许的实测来源，也没有记录的选择。`UCI053` 和 `UCI054` 的调查记录在 [evidence.md](../evidence/cics-mq.md#cics-key-length-after-zero)，`UCI056` 的在[单独的一节](../evidence/cics-mq.md#cics-browse-after-notfnd)，其他各点的在[共同的一节](evidence/cics-mq.md#cics-and-dli-points-no-manual-settles)。
  - `UCI053`、`UCI054` 和 `UCI056` 是关于浏览的：[受影响的程序和应改成的写法](execution/cics.md#browses-which-changed)。
  - 运行时发现的点不使用程序的策略来判定，所有级别下结果都是同样的拒绝；降低（lowering）时发现的点（`UCI051`、`UCI052`）使用程序的策略。
  - 使用 `--unspecified unguaranteed`（或 `measured`）时 CICS 的点仍然拒绝：运行时发现的点给出 `refuse` 级别的文本，降低时发现的点说明请求了该级别但没有记录的选择（或没有可实测的来源），两者都以 “no level accepts it” 结尾（`cics_points_are_refused_at_every_level`）。
  - 清单中不属于点的代码在 `cics.toml` 和 `dli.toml` 中作为已退役记录，并写明理由。
- `UDL004`（DL/I）：`EXEC DLI` 的 `KEYS` 的字节数少于段的连接键，无论长度来自 `KEYLENGTH`、组项的出现次数还是所写的部分。手册只说明 `KEYLENGTH` 是什么，没有说明过短时如何处理（EXEC DLI Commands for CICS and IMS，SC18-7811-02，第 40 页）。没有级别能接受它，因为 DL/I 没有允许的实测来源，也没有记录的选择。调查记录在 [evidence.md](../evidence/cics-mq.md#cics-and-dli-short-concatenated-key)。
- `UDL005`（DL/I）：在一个查找参数中同时有命令代码 `F` 和 `L` 的 `ISRT`，该段为 `insert = "here"`，并且已有同类型、没有键或键相同的段。页面说明了每个代码的作用（SC19-3647-01，第 28、218-220 页；SH20-9026-4，第 3.5 页），没有说明两者并用。同样的原因，没有级别能接受它。应改成的写法见 [DL/I](execution/dli.md#calls-which-changed)。调查记录在 [evidence.md](../evidence/cics-mq.md#cics-and-dli-first-and-last)。
- `UDI006`：Visual COBOL 的 HRCDRHCDIR2J 说其行为未定义。没有级别能接受它。
- `UDI007`：`DBCS` 的页面给出的默认值是 `NODBCS`（2.1 至 4.0 在所有平台上，从级别 12 起的其他版本在 UNIX 上），而默认方言 `DIALECT"MF"` 设置 `DBCS"3"`（HRCDRHCDIR2I、HRCDRHCDIR2P、HRCDRHCDIRB7；rhcdir2i、rhcdirb7）。级别 8 至 10 在所有平台上、级别 11 在 Windows 上由 `MF` 的默认值这样设置（Object COBOL 4.1 的 cyadir；System Reference Volume 2，B2433-90046；Net Express 3.0 和 3.1 的 mcdire）。程序既不给出 `DBCS` 也不给出 `NODBCS` 又用到 DBCS 项目时，默认被拒绝。`unguaranteed` 采用 `DBCS"3"` 并给出警告；`measured` 拒绝，因为 MF 没有可测量的来源。
- `UDI008`：在 2.2 到 2.3 中，`CHECKREFMOD` 的页面（Enterprise Developer 2.3 的 GUID-874F9C72）打开部分引用的边界检查，没有限制，但没有说检查失败时怎样，而同一本手册的 HRCDRHCDIR0D 写的是托管 COBOL。这些级别下的 `$SET CHECKREFMOD` 在策略的所有级别都被拒绝，因为没有可采用的值；从 2.3 Update 1 起页面把它限于托管或 JVM COBOL，这里不生成这两种。
- `UDI001`、`UDI003` 到 `UDI040` 和 `UDI059`：Micro Focus 的指令、其 SQL 指令中 OpenESQL 的选项（`UDI010`、`UDI011` 和 `UDI013`）、IBM 的 NUMCHECK(BIN)（`UDI009`），以及 Micro Focus 程序中的 CBL 或 PROCESS 卡（`UDI059`），它们的页面没有说明其行为。`UDI036`（INITIAL"2"）和 `UDI040`（PROTECT-LINKAGE）被其页面称为未定义。检索过的页面记在登记表（`directives.toml`）和 [option-effects.md](dialects/compatibility/option-effects.md) 中。
  - 它们都没有可采用的值，所以策略的所有级别都拒绝；拒绝保留原位置的文字并加上代码。`measured` 拒绝，因为 MF 和 IBM 没有可测量的来源。
  - 在读取指令的地方拒绝，什么都不执行。`check` 把拒绝作为 `unspecified` 类的错误给出，退出码为 1；成为点之前它是不确定的警告。
  - `UDI038`（地址为 8 字节时的 LITVAL-SIZE）也在 P64 出现在 LITVAL-SIZE 之后、数字文字不带 SIZE 以 BY VALUE 传递的地方遇到。
  - `UDI033`（`DE-EDIT"1"`）不在指令处，而在数字编辑项传送到数字项或另一个数字编辑项的 `MOVE` 处遇到：其 PICTURE 总含有非数字字符时在运行前拒绝，否则在 `MOVE` 遇到这样的字符时停止。内容全是数字时按页面所述传送（HRCDRHCDIR2K）。`SCREEN SECTION` 的 `FROM` 和 `USING` 就是这样的 `MOVE`；把屏幕上的编辑项用 `ACCEPT` 送入数字项在运行前拒绝。测试：`de_edit_1_with_other_characters_udi033_hrcdrhcdir2k`（`crates/cobaltite-interp/tests/micro_focus_defaults.rs`）、`de_edit_1_on_the_screen_udi033_hrlhlhpdf50c_hrlhlhpdf501`（`crates/cobaltite-interp/tests/screens.rs`）。
  - `UDI001`：在 CHARSET"EBCDIC" 下 COMMAND-LINE-LINKAGE 交给第一个程序的命令行，在程序开始时按程序的策略决定；解释器和编译后的程序共用这个位置（`cobaltite-description`）。
  - 已退役：`UDI012`（OpenESQL 的 `INIT` 连接失败）由页面规定：SQLCODE 为 -1，“Autoconnect failure”（Visual COBOL 12.0 的 hqm1742952528237）。`UDI041` 到 `UDI052` 是同一位置的测试；`UDI060`（PREPROCESS"window1" 的 AUTOCLOSE，清单中的 `UDI007`）其页面有说明而这里没有实现，是 Cobaltite 的限制。
  - 尚未迁移：高于产品级别的 MF"n"（清单 `UDI002`，由语法在严格模式下拒绝，策略到不了那里），以及 `UDI053` 到 `UDI058` 的运行时调优参数（配置文件在没有策略的情况下读取）。
  - 测试：`directives_no_page_tells_are_refused_at_every_level_udi_hrcdrhcdir8k_hrcdrhcdir35_guid_757fb533`（`crates/cobaltite-interp/tests/micro_focus_defaults.rs`）、`options_no_manual_settles_udi009_udi059_sc27_8714_03_p388`（`crates/cobaltite-interp/tests/options.rs`）、`command_line_linkage_refused_hrcdrhcdir1t`（`crates/cobaltite-interp/tests/ebcdic.rs`）、`literal_value_size_then_p64_hrcdrhcdir47`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`crates/cobaltite-interp/tests/micro_focus_dbcs.rs` 中的 `UDI006`、`check_refuses_directives_no_page_tells_udi032_hrcdrhcdir8k_udi009_sc27_8714_03`（`apps/cobaltite-cli/tests/unspecified.rs`）。
- `UDI061` 到 `UDI068`（MF）：因页面说明不足而拒绝、但此前没有点的指令。与 `UDI003` 到 `UDI040` 相同：没有可采用的值，所以所有级别都在读取指令的地方拒绝，什么都不执行，`check` 给出 `unspecified` 类的错误。
  - `UDI061`：PERFORM-TYPE"MVS"，只有 DIALECT"MVS" 的页面提到它（HRCDRHCDIRB8；HRCDRHCDIR53 没有 MVS）。所以 DIALECT"MVS" 仍被拒绝，最先因为 `FLAG"MVS"` 下的 `FLAGAS"S"`（`UDI003`）。
  - `UDI062`：不带数的 DBCS（HRCDRHCDIR2I 给出 1、2 或 3）。
  - `UDI063` 和 `UDI064`：OOCTRL(-F) 和 OOCTRL(+G)（HRCDRHCDIR4U），见 [oo-micro-focus.md](dialects/compatibility/oo-micro-focus.md#ooctrl)。
  - `UDI065`：在 DBSPACE"MIXED" 之后设置 DBSPACE 的指令，例如 NCHAR"2" 或 SAA（HRCDRHCDIR2J）。
  - `UDI066`：PREPROCESS(PREXML) 与 ENDP 之间 XML 预处理器的每个选项，例如其示例中的 WARN 和 O(file)（BKDIDIXMLEIDBC、BKDIDIXMLES007）。
  - `UDI067` 和 `UDI068`：NUMPROC（GUID-BF6AE898）和 SIGN-FIXUP（HRCDRHCDIR98），其页面称之为部分兼容和有限的模拟。
  - 不是点的：其他数的 SYMBSTART 按页面对参数的定义 "the number to use"（HRCDRHCDIR6W）接受，只有大于 255 的数被拒绝，这是 Cobaltite 的限制；AUTOCLOSE 仍是 Cobaltite 的限制（上面的 `UDI060`）。清单行 `UNC014` 即 `UDI062`。
  - 测试：`more_directives_no_page_tells_are_refused_at_every_level_udi_hrcdrhcdir53_hrcdrhcdir2i_hrcdrhcdir4u_guid_bf6ae898`（`crates/cobaltite-interp/tests/micro_focus_defaults.rs`）、`perform_types` 和 `symbolic_characters_from_zero_hrcdrhcdir6w`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`micro_focus_directives_which_stay_refused` 和 `micro_focus_dbspace_mixed_hrcdrhcdir2j`（`crates/cobaltite-rules/src/options.rs`）。
- `UDI070`（MF）：不带级别的 `MF`、`MFLEVEL` 或 `LANGLEVEL` 位于另一个级别、`DBCS` 或 `DBSPACE` 之后时设置什么。页面列出这种形式，但没有说明（HRCDRHCDIR4E，[证据](evidence/micro-focus.md#mf-without-level)）。
  - 默认拒绝；`measured` 也拒绝，因为 MF 没有可实测的来源。单独的 `MF`、在 `NOMF` 之后或在该版本自身级别之后的 `MF` 不改变任何内容，予以接受。
  - `unguaranteed` 设置该版本的级别及其 `DBCS"3"` 和 `DBSPACE`，并给出警告。
  - 级别 10 和 11 的产品不在此列，在那里它设置 `MF"10"`（cyadir）。
  - 在级别 8 和 9 的产品中不会因 `DBSPACE` 而询问它，因为 `MF` 在那里不改变 `DBSPACE`（[各产品的 DBSPACE](dialects/compatibility/option-effects.md#各产品的-dbspace)）。
- `UDI071`（MF）：使用级别 13 和 14 的产品时，`INITIALIZE` 是否设置指针和对象引用。级别 14 的手册不一致：REUZE Developer 6.0d 设置它们（lhpdf90b），Studio Enterprise Edition 6.0 for UNIX 在 MF15 以下保持不变（HRLHLHPDF90B，[证据](evidence/micro-focus.md#mf-level-effects)）。
  - 默认拒绝；`measured` 也拒绝，因为 MF 没有可实测的来源。数据项本身或含有它的组都在执行任何内容之前被拒绝。`REPLACING` 只针对其他类别时不拒绝。
  - `unguaranteed` 把它们设为 `NULL` 并给出警告，与级别 12 相同。
- `UDI072`（MF）：使用级别 11 及以下的产品时，`INITIALIZE` 是否设置对象引用。其页面说索引和指针数据项不受影响，没有提到对象引用（lrpdf9）。
  - 在同样的位置，默认和 `measured` 都拒绝。`unguaranteed` 像指针一样保持它们不变，并给出警告。
- `UDI073` 和 `UDI074`（MF）：某版本的页面没有列出、但也没有资料说明是后来才有的指令取值。默认在读取指令的地方拒绝，什么都不执行；`unguaranteed` 接受该值并给出警告，`measured` 拒绝，因为 MF 没有可测量的来源。查找记录见[证据](evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6)，处理办法见[指南](using/directives.md#较晚版本才有的值)。
  - `UDI073`：3.0 之前的 `SSRANGE"2"`（HRCDRHCDIR6Q）。按从 3.0 起的含义执行。
  - `UDI074`：2.2 Update 2 之前的 `COMP-6"3"`（HRCDRHCDIR21、GUID-338E190E）。在这里没有效果。
  - 测试：`values_by_product_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hrcdrhcdir2l_hrcdrhcdir5a`（`crates/cobaltite-rules/src/options.rs`）、`values_which_came_with_a_version_hrcdrhcdir6q_guid_338e190e_hrcdrhcdir21` 和 `values_from_outside_the_source_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hhbuchcomp09`（`apps/cobaltite-cli/tests/guide_directives.rs`）。
- `UDI030`（MF）：带 `R` 的 `OUTDD` 的记录如何排列（HRCDRHCDIR4Z），大型机方言会设置它。默认以及使用 `measured` 时，写这种记录的 `DISPLAY` 在任何东西执行之前拒绝。使用 `unguaranteed` 时，121 长的记录有 120 个字符的文本，其他长度的记录能放多少就放多少，后面是空格，并给出警告。设计见 `design/mf-outdd.md`。
  - 测试：`records_of_r_hrcdrhcdir4z_udi030`（`apps/cobaltite-cli/tests/mf_outdd.rs`）、`display_with_outdd_hrcdrhcdir4z`（`crates/cobaltite-interp/tests/micro_focus_dialects.rs`）、`display_with_outdd_hrcdrhcdir4z_udi079_udi030`（`crates/cobaltite-java/tests/micro_focus.rs`）。
- `UDI079`（MF）：对 `OUTDD` 的文件执行 `DISPLAY WITH NO ADVANCING` 之后运行就结束。默认以及使用 `measured` 时，运行在那里以给出该文本的错误结束，发生运行时错误时则在其消息之前给出；之前的行已在文件中。使用 `unguaranteed` 时，该文本成为最后一行，并给出警告。
  - 测试：`an_unended_line_at_the_end_of_the_run_hrcdrhcdir4z_udi079`（`apps/cobaltite-cli/tests/mf_outdd.rs`）、`display_with_outdd_hrcdrhcdir4z_udi079_udi030`（`crates/cobaltite-java/tests/micro_focus.rs`）。
- `UDI075` 至 `UDI077`（MF）：大型机方言会到达的点。都没有可取的值，所以每个级别都在任何东西执行之前拒绝。处理办法见[指南](using/directives.md#大型机方言)，查找记录见[证据](evidence/micro-focus.md#mf-entcobol-directives)。
  - `UDI075`：带参数的程序，`STICKY-LINKAGE` 没有值（HRCDRHCDIR6S）；`VSC23`、`VSC24` 和 `COBOL370` 至 `COBOL372` 在 2.1 至 2.2 Update 1 中这样设定。
  - `UDI076` 和 `UDI077`：使用 `SIGN"ASCII"` 时带符号（不是单独的符号）的数在 `DISPSIGN"COMPAT"` 下的 `DISPLAY`，以及 `SIGN TRAILING SEPARATE` 在 `DISPSIGN"SEP"` 下的 `DISPLAY`（GUID-D16C5A95）。
- `UDI078`（MF）：在 `INDD` 的文件末尾执行 `ACCEPT`（HRCDRHCDIR3O）：文件为空、已全部读完，或在一个长项的中途结束。默认以及使用 `measured` 时，运行在该 `ACCEPT` 处停止。使用 `unguaranteed` 时，没有从记录得到的字符保持原值，并给出警告。读到文件末尾的程序会遇到这一点。查找记录见[证据](evidence/micro-focus.md#mf-entcobol-directives)，设计见 `design/mf-indd.md`。
  - 测试：`the_end_of_the_file_hrcdrhcdir3o_udi078`（`apps/cobaltite-cli/tests/mf_indd.rs`）、`accept_with_indd_hrcdrhcdir3o_udi078`（`crates/cobaltite-java/tests/micro_focus.rs`）。
- `UDI081` 至 `UDI083`（MF）：`BINLIT`、`ACUSYNC` 和 `CURRENT-DATE` 的页面没有说明的内容。都没有可取的值，所以每个级别都在任何东西执行之前拒绝。处理办法见指南（[`UDI081`](using/directives.md#使用-acusync-时的-sync)、[`UDI082`](using/directives.md#特殊寄存器-current-date)、[`UDI083`](using/directives.md#二进制字面量与-binlit)），查找记录见[证据](../evidence/micro-focus.md#mf-binlit-acusync-current-date)。
  - `UDI081`：使用 `ACUSYNC`（GUID-363C40C7）时，超过 8 字节、或边界大于 `MFSYNC` 的值（HRCDRHCDIR83）的带 `SYNC` 的项，同时含有这种项和 `OCCURS DEPENDING ON` 的组，以及带 `SYNC` 而所重定义的项不在其边界上的项（HRLHLHPDF40K）。
  - `UDI082`：年份为四位时特殊寄存器 `CURRENT-DATE` 的 `MOVE`，这是 Server Express 2.0 和 2.2 的默认（HRCDRHCDIR2C 属于较晚的版本）。
  - `UDI083`：作为数的 `b""` 字面量（GUID-9B910ADC）用在位数有影响的地方，以及超过 64 位的这种字面量。
  - 测试：`directive_cases`（`apps/cobaltite-cli/tests/directive_cases.rs`、MDR-537、MDR-538、MDR-548）、`a_number_whose_size_counts_guid_9b910adc` 和 `current_date_with_long_years_hrcdrhcdir2c`（`crates/cobaltite-interp/tests/micro_focus_binlit.rs`）、`micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83`（`crates/cobaltite-semantics/tests/model.rs`）。
- `UDI084`（MF）：在没有 `CHARSET"EBCDIC"` 的 `NATIVE"EBCDIC"` 的顺序中，`[`、`]`、`^`、`|` 以及 `X"7F"` 以上的字节的位置（HRLHLHACHA01）。默认时和使用 `measured` 时，运行在由这样的字节决定的比较、排序或函数处停止。使用 `unguaranteed`（`code-page-37`）时，这些字节取代码页 37 中的位置，`X"B0"`、`X"B1"` 和 `X"C9"` 除外，并给出警告。处理办法见[指南](using/directives.md#使用-nativeebcdic-时字符的顺序)，查找记录见[证据](../evidence/micro-focus.md#mf-native-ebcdic-web)，设计见 `design/mf-native-ebcdic.md`。
  - 测试：`directive_cases`（`apps/cobaltite-cli/tests/directive_cases.rs`、MDV-032、MDV-125、MDV-168、MDV-226、MDV-250）、`places_of_native_ebcdic_udi084_hrlhlhacha01`（`apps/cobaltite-cli/tests/policy_of_file.rs`）。
- `UDI080`（MF）：`PROGRAM-ID` 的字比 `IDENTIFIERLEN` 长时，用其完整名称的 `CALL` 或 `CANCEL` 找到哪个程序（GUID-E0DE015B）。字被截断，而字面量不截断（HRCDRHCDIR99），因此系统会寻找该名称的文件（HRLHLHPDF902）。没有可取的值，所以每个级别都在任何东西执行之前拒绝，不论两个程序在同一个源文件中，还是在同一次运行的不同源文件中；长到能容纳该名称的数据项也被拒绝。处理办法见[指南](using/directives.md#比-identifierlen-长的名称)，查找记录见[证据](../evidence/micro-focus.md#mf-identifierlen-short)。
- `UAR013`（MF）：PICTURE 为数字的二进制项，其值的位数多于 PICTURE 时，在 `MOVE` 到字符项或与字符比较时取哪些位。`COMP-5`、`COMP-X` 以及 `NOTRUNC` 下的 `COMP` 会出现这种值；默认的 `TRUNC` 下，通过组项填入字节的 `COMP` 也会出现。超过 38 位的 `PIC X(16) COMP-X` 和 `COMP-5` 也是如此。应该怎么做：[使用说明](using/numbers.md)。页面说明了该项能容纳什么（HRLHLHCLANU940、HRLHLHCLANU943），没有说明 `MOVE` 到字符项时如何处理（HRLHLHPDFA02，[证据](../evidence/micro-focus.md#mf-binary-beyond-picture)）。
  - 只有值的位数更多时，才在该语句处拒绝。`unguaranteed` 取与 PICTURE 位数相同的末尾各位，并给出警告。`measured` 拒绝。
  - 不属于该点：`COMP-5` 和 `COMP-X` 的 `PIC X(n)`，其位数有页面说明（HRLHLHPDF40Q）。
  - 测试：`arithmetic_cases` (`apps/cobaltite-cli/tests/arithmetic_cases.rs`, NUM-267, NUM-268, NUM-270, NUM-271, NUM-292, NUM-293)。
- `UAR014` 和 `UAR015`（MF）：把字母数字常量传送到数字项，在所有级别都拒绝，不执行任何东西（[证据](../evidence/micro-focus.md#mf-literal-as-integer)）。
  - `UAR014`：带符号或空格的数字（`"-5"`、`" 12"`）是否表示整数。HRLHLHPDFA02 对不表示整数的常量传送零，对表示整数的常量按无符号整数传送。请改写成数字常量。
  - `UAR015`：对于 USAGE 不是 DISPLAY 或 NATIONAL 的数字项（如 `COMP-3`），`ALL` 重复多少次：HRLHLHCLANU014F004 按 "character positions" 计算。结果取决于这个数目时才拒绝：`ALL "0"` 总是零。请直接写出数字。
  - 测试：`arithmetic_cases`（`apps/cobaltite-cli/tests/arithmetic_cases.rs`，NUM-280、NUM-281、NUM-284、NUM-302、NUM-303、NUM-310、NUM-320、NUM-326）。
- `UAR001`（MF）：`COMP-1` 或 `COMP-2` 数据项给计算或比较提供哪些位数字，以及结果存入其中时取最近的数还是向零方向的下一个数（[证据](../evidence/micro-focus.md#mf-floating-items)）。默认在任何内容运行之前拒绝；`unguaranteed` 采用 40 位寄存器和最近的数，并给出警告。
  - `COMPUTE` 的接收项或 `GIVING` 之后的接收项，在两个数相同或程序无法显出差别时不拒绝：两种方式存入结果相同的定点常量，如 HRCDRHCDIR8R 的 `7.7 + 1` 存入 `COMP-1`；由 `+`、`-` 和 `*` 得到的、不超过 7 位（`COMP-1`）或 15 位（`COMP-2`）的整数；带小数且不超过 6 位或 15 位的这类值，存入工作存储节的数据项，而程序此外只给该项赋值，或把它传送到不带小数的定点数据项。
  - 测试：`floating_receivers_which_store_alike_hrcdrhcdir8r_hrlhlhclanu941`、`floating_receivers_which_can_differ_uar001_hrlhlpdf603s005`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`directive_cases`（`apps/cobaltite-cli/tests/directive_cases.rs`）。
- `UAR016` 至 `UAR018`（MF）：`B-AND`、`B-OR`、`B-XOR` 和 `B-NOT` 的操作数，其各位没有页面说明（[证据](../evidence/micro-focus.md#mf-bitwise-operands)）。都没有可取的值，所以每个级别都拒绝。处理办法见[使用说明](using/bitwise.md)。
  - `UAR016`：带符号的数据项或负数（HRLHLPDF603S002）。在运行之前拒绝；计算得到的操作数小于零时，在该语句处拒绝。
  - `UAR017`：对字面量或算术结果使用 `B-NOT`，以及 `B-OR` 或 `B-XOR` 与大于各数据项的字面量；计算得到的操作数大于所用的最大数据项时，在该语句处拒绝（`B-AND` 则在结果大于它时）；`UAR018`：可能有小数，或 PICTURE 中有 `P` 的操作数。其余在运行之前拒绝。
  - 测试：`arithmetic_cases`（`apps/cobaltite-cli/tests/arithmetic_cases.rs`，NUM-348、NUM-351、NUM-352、NUM-353、NUM-356、NUM-357、NUM-361、NUM-364、NUM-365、NUM-366、NUM-367）和 `bitwise_operands_no_page_tells_uar016_uar017_uar018_hrlhlpdf603s002`（`crates/cobaltite-interp/tests/micro_focus.rs`）。
- `UAR012`（MF）：在 ARITHMETIC"MF" 下，近似数值函数（`SQRT`、`LOG`、`LOG10`、`EXP`、`EXP10`、`VARIANCE`、`STANDARD-DEVIATION`、`ANNUITY`、`PRESENT-VALUE`）的 39 位中有多少位正确，以及 `RANDOM` 给出哪些数。数值函数的结果有 39 位（`PIC SV9(39)ES9(4)`，HRLHLHCLANU038、pzm1742953020927），在 40 位寄存器中计算，在第 39 位截断而不是舍入（HRLHLPDF603S005、zqh1742953045959）。默认和 `measured` 在任何内容运行之前拒绝；`unguaranteed` 取 39 位，在 40 位寄存器中计算，并给出警告，各位的精度和 `RANDOM` 的数是我们的。`MEAN`、`MEDIAN` 和 `MIDRANGE` 由其页面确定（smh1742952184402、fzh1742952184503、alv1742952184588）；`SIN`、`COS`、`TAN`、`ASIN`、`ACOS` 和 `ATAN` 在所有级别都拒绝，因为它们的结果是 COMP-2，尚未实现；`E` 和 `PI` 不在其中：它们的页面给出了数值（xjn1742952182451、jaz1742952185536）。处理办法见[使用说明](using/strings-functions.md#approximate-functions)。
  - 测试：`approximate_functions_uar012_hrlhlpdf603s005_hrlhlhpdf70f_hrlhlhpdf715` 和 `mean_median_midrange_39_digits_pzm1742953020927_hrlhlhclanu038`（`crates/cobaltite-interp/tests/micro_focus.rs`）、`strings_cases`（`apps/cobaltite-cli/tests/strings_cases.rs`）、`all_refusals_of_a_program_udt042_hrlhlhpdf60a_udt043_hrlhlhpdfc07`（`apps/cobaltite-cli/tests/check_for.rs`）。
- `UAR019`（MF）：没有 `DELIMITED BY` 的 `UNSTRING` 对 `USAGE` 不是 `DISPLAY` 的数（如 `COMP-3`）取多少个字符。页面规定取“当前接收区的长度”那么多，也允许这样的接收项（HRLHLHPDFC0B），但没有说明长度是字节数还是 PICTURE 的位数。所有级别都拒绝，什么都不执行。请写上 `DELIMITED BY`，或先取到 USAGE DISPLAY 的项再传送。查找记录见[证据](../evidence/README.md#unstring-without-delimited-by-into-a-number-which-is-not-display)。
  - 测试：`unstring_without_delimited_by_into_comp_3_uar019_hrlhlhpdfc0b`（`crates/cobaltite-interp/tests/micro_focus.rs`）。
- `UAR023`（IBM）、`UAR024`（RM）：引用修改的起点或长度不是整数（[证据](../evidence/README.md#string-rules-of-other-dialects)）。两者都没有可取的值，所以每个级别都在该语句处拒绝，程序此前所做的保留。处理办法见[使用说明](using/strings-functions.md#带小数的位置)。
  - `UAR023`：浮点数恰好以 .5 结尾。页面写的是 "rounding occurs to create an integer"（SC27-8714-03，第 110 页），没有页面说明舍入到哪一边。
  - `UAR024`：带小数的数。页面写的是 "The evaluation must result in a positive integer"（Language Reference 12，PDF 第 199 页），没有页面说明其他数会怎样。
  - 测试：`positions_ending_in_half_uar023_sc27_8714_p110` 和 `positions_with_decimals_uar024_rm_p199`（`apps/cobaltite-cli/tests/strings_dialects.rs`）
- `UAR020` 到 `UAR022`（MF）：没有页面说明位数或符号的数字。`measured` 拒绝，因为 MF 没有允许实测的来源。应该怎么做：[使用说明](using/numbers.md#带负号的零)。查找记录见[证据](../evidence/micro-focus.md#mf-numbers-left-over)。
  - `UAR020`：位数为偶数的 `COMP-3` 或位数为奇数的 `COMP-6`，第一个半字节不为零，例如 `PIC 9(4) COMP-3` 中的 `X"12345F"`（[应该怎么做](using/numbers.md#不为零的未使用半字节)）。未使用的半字节应为零（HRLHLHCLANU942），所以内容无效，结果未定义（HRLHLHDPF60RU033）。在读取该数字或对其做 `NUMERIC` 测试的语句处拒绝；`unguaranteed` 忽略该半字节，并给出警告。
  - `UAR021`：从 4.0 起，`PIC X(8)` 的 `COMP-X` 或 `COMP-5` 在 `MOVE` 或 `CHAIN USING` 到字符项，或与字符比较时有 18 位还是 19 位。HRLHLHPDF40Q 对 8 字节同时列出两者。在运行之前拒绝，`CHAIN USING` 则在语句处拒绝；`unguaranteed` 取 18 位，并给出警告。3.0 及以前的页面写明 18 位，不是未定点。
  - `UAR022`：带负号的零 `MOVE` 到显示符号的数字编辑项，或从这种项 `MOVE` 出来时，是否算作负数（HRLHLHPDF40G、HRLHLHDPF60RS005）。在该语句处拒绝；`unguaranteed` 取不带符号的零，并给出警告。
  - 测试：`arithmetic_cases`（`apps/cobaltite-cli/tests/arithmetic_cases.rs`，NUM-372、NUM-373、NUM-375、NUM-379 到 NUM-381）和 `eight_bytes_by_version_hrlhlhpdf40q`。
- `UAR027`（IBM、RM/COBOL、ISO 1985）：压缩项的第一个半字节不属于任何一位数字，却是零以外的数字，例如 `PIC 9(4) COMP-3` 中的 `X"12345F"`，或 `PIC 9(3) COMP-6` 中的 `X"1234"`。没有页面说明它的值；查找记录见[证据](../evidence/README.md#unused-half-byte-of-packed-items)。在读取该数字的语句处拒绝；`unguaranteed` 忽略该半字节，并给出警告。[应该怎么做](using/numbers.md#不为零的未使用半字节)。
  - `NUMERIC`：IBM 和 ISO 1985 中是同一个点。RM/COBOL 的类条件有说明，这样的项是 `NUMERIC`。
  - 该处的 `A` 到 `F` 不是数字：该项不是 `NUMERIC`，程序在读取该数字处停止，各级别都如此。
  - GnuCOBOL 没有这个点：该半字节与 cobc 3.2 相同（实测）；该处有数字时，[两个压缩项的比较](dialects/compatibility/execution.md#压缩数字中未使用的半字节)对某些描述尚不支持。
  - 测试：`arithmetic_cases`，NUM-607 到 NUM-611、NUM-613、NUM-636 到 NUM-639 以及 NUM-664 到 NUM-667。
- `UAR002` 到 `UAR007`（MF）：Visual COBOL 没有页面说明其结果的算术和 DISPLAY 位置。它们都没有可采用的值，所以所有级别都在降低程序时拒绝，什么都不执行；`measured` 拒绝，因为 MF 没有可测量的来源。
  - `UAR002`：DISPLAY 带符号或小数位的数字文字（HRLHLHPDF402、HRLHLHCLANU014F002）。
  - `UAR003`：COMP2"DECIMAL" 和 SIGN"VAX" 下的 COMP-2（GUID-01D331BD；ACUCOBOL-GT 8.1.3 参考手册 5-70）。
  - `UAR004`：可能不是整数的指数，在 ARITHMETIC"MF" 下（HRLHLPDF603S005）。`COMP-1` 或 `COMP-2` 项无论内容如何都算这种指数，使用 `UAR001=unguaranteed` 时也一样。
  - `UAR006`：FP-ROUNDING 和浮点文字下的 REMAINDER（HRCDRHCDIR8R）。
  - `UAR007`：CHECKDIV"ACOS" 下没有 ON SIZE ERROR 的 NOT ON SIZE ERROR（HRCDRHCDIR1U）。
  - 已退役：清单中的 `UAR005` 就是 `UAR001`；`UAR008` 是 Java 翻译的限制（测试见 `crates/cobaltite-java/tests/hexadecimal.rs` 中的 `size_error_without_phrase_with_hexadecimal_floating_point_is_not_yet_in_java`）。
  - 尚未迁移：运行中发现的、没有 ON SIZE ERROR 时尺寸错误或除以零的未定义结果（清单 `UAR009` 到 `UAR011`），其文字由 Java 翻译和编译后的程序共用。
  - 测试：`arithmetic_no_page_tells_is_refused_at_every_level_uar_hrlhlpdf603s005_hrcdrhcdir8r_hrcdrhcdir1u`（`crates/cobaltite-interp/tests/micro_focus.rs`）。
- `UAR025`（MF）：用 `REMAINDER"2"` 时，如果商的数字之后有 `P`，`DIVIDE` 的余数用哪个商计算（HRCDRHCDIR96）。在程序转换时拒绝，什么都不运行。`unguaranteed` 取小数点位置与该项相同的商，并给出警告；`measured` 拒绝。处理方法见[用户指南](using/other-results.md#商中有-p-时的余数)，查找记录见[证据](../evidence/micro-focus.md#mf-remainder-quotient-p)。测试：`arithmetic_cases`（NUM-531、NUM-532）和 `the_guide_on_other_results`（`apps/cobaltite-cli/tests/arithmetic_cases.rs`）。
- `UAR026`（IBM）：商的数字之后有 `P`，并且带 `ROUNDED` 或为数字编辑项时的同一问题：这时商在中间字段中，Enterprise COBOL 6.4 Language Reference 第 338 页没有说明其小数点位置。在程序转换时拒绝，什么都不运行。`unguaranteed` 取小数点位置与该项相同的商，并给出警告；`measured` 拒绝。处理方法见[用户指南](using/other-results.md#商中有-p-时的余数)。测试：`arithmetic_cases`（NUM-538、NUM-539）、`edited_quotients_with_p_accepted_uar025_uar026` 和 `the_guide_on_other_results`。
- `UDT042`、`UDT043`：两种违反 Micro Focus 语法规则、但在实际的 2.3 程序中能被其编译器构建的写法。没有页面说明编译器此时怎么做：编译器消息手册不给严重度，因为它取决于指令（HRERRHSERR01），也没有消息指名这两种情况。两者默认都被拒绝，什么都不执行；`measured` 拒绝，因为 MF 没有可测量的来源。检索记录见[证据](evidence/README.md#mf-syntax-rule-violations-t0412)。
  - `UDT042`：关系条件的操作数是括在括号里的非数字标识符，如 `(A OF T1)`。这样的操作数是算术表达式，其标识符必须是数字的（HRLHLPDF603），只有非数字文字可以括在括号里（HRLHLHPDF60A）。`unguaranteed` 按去掉括号的方式比较该项目，与 cobc 3.2 相同。
  - `UDT043`：`STRING ... INTO` 一个 USAGE DISPLAY 的数字项目，而 identifier-3 必须是基本字母数字项目（HRLHLHPDFC07）。`unguaranteed` 按 ISO 1985、ISO 2002 和 IBM 的方式传送字符（字母数字到字母数字，不填空格）。编辑项目和 `JUSTIFIED` 接收项目在所有级别下仍被拒绝。
- `UDT044`（GC）：缩写关系中条件名之前的关系运算符（`A = 3 OR = C`、`A = 3 OR NOT = C`、`A > 3 OR < C`），或开关状态名之前的关系运算符（`A = S`、`NOT A = S`、`A NOT = S`、`EVALUATE A WHEN = S`）。GnuCOBOL 的手册没有说明，其他方言不允许条件名作为关系条件的操作数（MF HRLHLHPDF60A）。
  - 默认拒绝。`measured` 按 cobc 3.2 的做法执行并发出警告：只取该条件，丢掉运算符及其 NOT。`unguaranteed` 拒绝，因为没有记录选择。
  - cobc 3.2 拒绝或中止的写法（`A = C`、`NOT A = C`、`(A = C)`、`EVALUATE A WHEN = C`、`A = 3 OR (= C)`）在所有级别都被拒绝，并说明 cobc 的行为。其他方言以各自的页面拒绝所有写法。检索和实测见[证据](evidence/README.md#condition-name-relation-object-t0423)。
- `UDT045`（GC）：同一序列中条件名或开关状态之后的缩写关系条件，如 `A = 1 OR C AND = 3` 或 `A = 1 OR C OR 3` 中的 `3`。其他方言在遇到完整的简单条件时结束省略的主语和运算符的插入（MF HRLHLHPDF60Q），GnuCOBOL 的手册没有说明。
  - 默认拒绝。`measured` 按 cobc 3.2 的做法执行并发出警告：插入条件名之前写出的主语和运算符。`unguaranteed` 拒绝，因为没有记录选择。
  - 其他方言以各自的页面拒绝。检索和实测见[证据](evidence/README.md#abbreviation-past-condition-name-t0427)。
- `UDT046`（MF）：字节数少于图像所需的 `BINARY (n)`、`COMP (n)`、`COMP-5 (n)` 等，HRLHLHPDF40Q 允许这样写，却没有说明放不下的数会变成什么。没有记录值，所以每个级别都拒绝。清单曾把它提为 `UDT011`，该代码已退役；`COPY PREFIXING` 的地址名 `UCB005` 也已退役，因为那是日立的地址名，拒绝已去掉。
- `UDT047`（MF）：带有 LINKAGE SECTION 和 EXTERNAL 记录以外的项的 `NEXT` 或 `START OF` 的 78 级常量。它们从 DATA DIVISION 或 LOCAL-STORAGE SECTION 的开头算起（HRLHLHPDF40R），而没有页面说明记录在那里怎样排列。没有记录值，所以在使用常量的地方（过程部，以及 PICTURE、OCCURS 或 VALUE 子句）每个级别都拒绝。
- `UDT048`（MF）：带有 `OCCURS` 的项的 `LENGTH OF` 的 78 级常量。“the size of the storage allocated for”（HRLHLHPDF40R）和“the current number of bytes of storage used by”（HRLHLHCLANU020）都没有说明这是一次出现还是全部。没有记录值，所以在使用常量的地方（过程部，以及 PICTURE、OCCURS 或 VALUE 子句）每个级别都拒绝。
- `UDT049`（MF）：在控制台上 `DISPLAY` 带 `COMP"UNPACKED"` 的有符号 `COMP` 数据项。页面说它被转换 "to USAGE DISPLAY with separate sign"（HRLHLHPDF80D，一般规则 1），但没有说明符号放在哪里，也没有说明正号显示成什么。没有记录值，所以每个级别都在执行任何内容之前拒绝；无符号的数据项照常显示。
- `UDT050`（RM/COBOL 和 MF 的 `DIALECT"RM"`）：`SYNCHRONIZED` 的 FILLER 字节放在哪里。RM/COBOL 12 的 Language Reference（第 134、139–140 页）对四种布局没有说明，Micro Focus 只说这时该子句遵循 RM/COBOL（sjz1742952238557）。没有记录值，所以每个级别都在执行任何内容之前拒绝：
  - 奇数个字节之后的组的第一个数据项：该字节可能在组内，也可能在组之前。
  - 不在偶数字节结束的组之后的数据项：该字节可能在这个组内，也可能在组之后。
  - 每次出现的长度为奇数、且其中有带 `SYNCHRONIZED` 的数据项的表。
  - 重定义位于奇数地址的数据项，且开头带 `SYNCHRONIZED`。
- `UDT051`（MF）：使用 `IBMCOMP` 时，`SYNCHRONIZED` 把字为 16 字节（n 为 9 到 16）的 `BINARY (n)` 等数据项、19 位及以上的 `COMP` 和 `COMP-5`，以及 `X(9)` 到 `X(16)` 的 `COMP-5` 放在什么边界上。页面给出的边界是 2、4 和 8 字节（HRLHLHCLANU935、HRLHLHCLANU937、HRCDRHCDIR83）。没有记录值，所以每个级别都在执行任何内容之前拒绝。
- `UDT052`（MF）：由位数据项或位组构成的表，若一次出现不是整字节，或第一次出现不从字节开始，各次出现从哪里开始。“Aligning Bit Data Items”（HHPFCHPERF1K）没有提到 `OCCURS`（[证据](evidence/micro-focus.md#mf-bit-items)）。
  - 默认拒绝：`check` 报告错误，该表、其记录中在它之后的数据项以及包含它的组都没有位置。`measured` 拒绝，因为 MF 没有可实测的来源。
  - `unguaranteed` 让每次出现从前一次之后的下一个位开始，并给出警告。这样表之后的数据项就有了位置；若各次出现不从字节开始，表本身没有可显示的位置。
  - 从字节开始的 `PIC 1(8) BIT OCCURS 3` 不受影响。`run` 拒绝记录没有位置的程序；在 `unguaranteed` 下，拒绝使用各次出现不从字节开始的表。
- `UDT053`（Pro\*COBOL）：COMP5=YES 是否把 SQLCA、ORACA、SQLDA 和状态变量 SQLCODE 中的 COMP 项变成 COMP-5。“all COMP, BINARY or COMP-4 data items”（Visual COBOL 12.0，wsr1742952511382）包括它们，但 comp5=yes 时“you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5”（cpe1742952510998）。检索记录见[证据](evidence/sql.md#procobol-comp5-format)。
  - 默认在用到其字节的地方拒绝，如 `MOVE SQLCA` 和 `CALL ... USING SQLCA`；只使用其值的程序照常运行（[谁受影响、该设置什么](using/input/procobol-options.md#procobol-comp5-sqlca)）。`unguaranteed` 按 COMP-5 处理并给出警告；`measured` 拒绝，因为预编译器的行为没有可以实测的来源。
  - 使用 COBSQL 时不是未定的点：该页面确定它们保持 COMP。
  - 测试：`comp5_areas_of_sqllib_udt053_cpe1742952510998` 和 `comp5_outside_the_declare_section_guid_5ebbe48c`（crates/cobaltite-interp/tests/sql）、`cobsql_comp5_leaves_the_sqlca_cpe1742952510998`（crates/cobaltite-interp/tests/cobsql.rs）、`pro_cobol_comp5_and_the_sqlca_cpe1742952510998`（apps/cobaltite-cli/tests/input.rs）。
- `UDT054`（MF）：带 `ALIGNED` 的位数据项或位组，若没有该子句就不是从字节开始的整字节，它从哪里开始。“Aligning Bit Data Items”（HHPFCHPERF1K）提到该子句，但没有页面描述它（[证据](evidence/micro-focus.md#mf-bit-items)）。
  - 默认拒绝：`check` 报告错误，该数据项、其记录中在它之后的数据项以及包含它的组都没有位置。`measured` 拒绝，因为 MF 没有可实测的来源。
  - `unguaranteed` 让它从下一个空闲字节的第一个位开始，并给出警告：表的每次出现如此，第一个数据项带该子句的位组也如此。
  - 在任何级别都没有位置的：重定义了不从字节开始的数据项的此类数据项，以及各次出现不从字节开始的表中的 `ALIGNED`。
- `UDT055`（MF）：位数据项与另一长度的位数据项或布尔字面量是否相等。非数字操作数的规则用空格延长较短的一方（HRLHLHPDF60C），而空格不是布尔字符；关于布尔数据项的页面没有提到长度（HHPTCHPTIP05）（[证据](evidence/micro-focus.md#mf-bit-items)）。
  - 默认在程序执行之前拒绝，层级 88 的值与其数据项长度不同时也一样。`measured` 拒绝，因为 MF 没有可实测的来源。
  - `unguaranteed` 在较短的一方右边补零，并给出警告。
- `UDT056`（MF）：位数据项或布尔字面量与字母数字组一起使用。组的移动不做转换（HRLHLHPDFA02），比较按非数字操作数的规则进行（HRLHLHPDF60A、HRLHLHPDF60C），但没有页面说明这时各个位是哪些字节（[证据](evidence/micro-focus.md#mf-bit-items)）。
  - 没有记录值，所以每个级别都在程序执行之前拒绝：组与不是从字节开始的整字节数据项之间的 `MOVE`、把布尔字面量移到组的 `MOVE`，以及两者的任何比较。
  - 组与从字节开始的整字节数据项（如层级 01 的 `PIC 1(8) BIT`）之间的 `MOVE` 不受影响：移动的是其字节。
- `UDT057`（MF）：使用 `INIT-BY-TYPE` 时，没有 `VALUE` 的位数据项最初有什么内容。该指令的页面没有提到这类数据项（GUID-FC6FFD2F）（[证据](evidence/micro-focus.md#mf-bit-items)）。没有记录值，所以每个级别都在程序执行之前拒绝。
- `UDT058`（MF）：类有 `PRIVATE` 方法、子类有同名方法时，`INVOKE SELF` 执行哪一个。`PRIVATE` 方法 "may be invoked only from within the containing class"（HRLHLHPDFX06），没有页面说明它是否被继承（[证据](evidence/micro-focus.md#mf-oo-private-same-name)）。
  - 默认在执行任何内容之前拒绝，位置是子类的 `METHOD-ID`，带 `OVERRIDE` 时也一样。`measured` 拒绝，因为 MF 没有可实测的来源。
  - `unguaranteed` 与其他方法一样，执行对象所属类的方法，并给出警告。
  - 应该改写成什么：[使用说明](using/methods.md#private)。
- `UDT059`（MF）：使用 `LEVEL78-PREC` 时，若 78 级的 `VALUE` 中 `AND`、`OR`、`EXCLUSIVE OR` 或 `NOT` 与另一种运算符并列，哪一个先算。“normal arithmetic rules (BODMAS)”（chq1747658133654）和算术表达式的次序（3vJulV6IiNNG6rwOOvyK~w）都没有这四个（[证据](../evidence/micro-focus.md#mf-level78-prec)）。没有记录值，所以在使用常量的地方（过程部，以及 PICTURE、OCCURS 或 VALUE 子句）每个级别都拒绝。`NOT` 的操作数后面还有运算符时也一样，如 `6 AND NOT 3 AND 5`，其中 `NOT` 可以只作用于 `3`，也可以作用于 `3 AND 5`。整个表达式只有一种运算符且 `NOT` 至多出现在最后一个操作数之前，或用括号括住先算的部分时，不受影响。
- `UDT060`（MF）：长度为 0 的组或带 `ANY LENGTH` 的形参的类条件是否为真。类条件的页面说不带 `NOT` 时为假，并由 `ZEROLENGTHFALSE` 反转（HRLHLHPDF60H）；该指令的页面说法相反（HRCDRHCDIR7G）（[证据](../evidence/micro-focus.md#mf-class-of-empty-group)）。
  - 两个页面互相矛盾，没有记录值，所以每个级别都拒绝：在程序执行到该条件而组的长度为 0 的地方。长度不为 0 时照常测试。
- `UDT061`（MF）：对带 `BLANK WHEN ZERO` 的数字编辑项，条件名的值是数字字面量 0 时，`SET` 条件名 `TO TRUE` 给出什么。数字字面量如同传送，结果是空格；而 `BLANK WHEN ZERO` 对 `VALUE` 不起作用（HRLHLHPDF40R）（[证据](../evidence/micro-focus.md#mf-set-zero-with-blanks)）。
  - 默认在程序执行之前拒绝。`measured` 拒绝，因为 MF 没有可实测的来源。
  - `unguaranteed` 传送该字面量，得到空格，并给出警告。
- `UDT062`（MF）：`CHARSET"EBCDIC"` 下控制字面量的转义序列是哪些字符。该页给出的是各自的 ASCII 代码，没有提到其他字符集（8kfo6_Dgq24rHRNIhKKfRg）（[依据](../evidence/micro-focus.md#mf-control-literals)）。
- `UDT064`（MF）：原生 COBOL 是否有八进制字面量 `o"52"`。只有关于托管 COBOL 的页面有它（Nskd_n6eAYpo1iRdMHiGag、GUID-B2EFD991），数值字面量的页面没有（HRLHLHCLANU014F002）（[依据](../evidence/micro-focus.md#mf-octal-literals)）。
  - 两者在每个级别都在程序运行之前被拒绝，因为没有记录值。`h"2a"` 就是 `o"52"` 的数。
- `UDT065`（MF）：在每个对象或每次调用各有一份的地方，数据项上的 `STATIC` 是否让大家共用一份（[证据](../evidence/micro-focus.md#mf-static-in-copies)）。手册中只有直接写在 `CLASS-ID` 之下的数据带 `STATIC`。
  - 位置：`OBJECT` 的 `OBJECT-STORAGE SECTION`，以及 `OOCTRL(+W)` 时它的 `WORKING-STORAGE`（HRLHLHPDF305）；程序或方法的 `LOCAL-STORAGE SECTION`，以及 `OOCTRL(+W)` 时方法的 `WORKING-STORAGE`（HRLHLHPDF306）；带 `INITIAL` 的程序及其所含程序的 `WORKING-STORAGE`（HRLHLHPDFX02）。
  - 默认在执行任何内容之前拒绝，位置是该数据项。`measured` 拒绝，因为 MF 没有可实测的来源。
  - `unguaranteed` 让每个对象或每次调用保留自己的一份，与不写该词时相同，并给出警告。
  - 应该改写成什么：[使用说明](using/methods.md#数据项上的-static)。
- `UDT066`（MF）：货币字符串含有多字节字符（例如 UTF-8 中的 `€`）的数据项的长度。该字符串增加 “the number of characters”（HRLHLHPDF40G），没有页面说明这是不是字节数；`unguaranteed` 按字节计算。需要该长度的地方在运行前被拒绝：组中排在它后面的数据项、表、`REDEFINES`、`RENAMES`、文件记录、`LENGTH OF`，以及除 `JSON GENERATE`、`XML GENERATE` 和 `INITIALIZE` 之外对它所在组的任何使用（[依据](../evidence/micro-focus.md#mf-currency-string)）。
- `UDT067`（MF）：没有 `PICTURE SYMBOL`、在源程序编码中有多个字节的货币符号。该页要求 “a single character”（HRLHLHPDF205），没有说明那是不是一个字节。在运行前被拒绝（[依据](../evidence/micro-focus.md#mf-currency-string)）。
- `UDT068`（MF）：`COMP`、`COMP-5` 或 `COMP-X` 项的值是其字节能表示而 `PICTURE` 不能表示的值时，例如 `PIC S9(4) COMP-5` 中的 20000，是否为 `NUMERIC`。页面允许对这些项作此测试，但没有说明这时的结果（HRLHLHPDF60H）。默认在程序到达该处时拒绝；`unguaranteed` 把它当作数字（[证据](../evidence/micro-focus.md#mf-numeric-class-of-binary)）。
- `UDT070`（MF）：`B-AND`、`B-OR`、`B-XOR` 和 `B-EXOR` 的布尔操作数长度不同时，结果是什么。`COMPUTE` 的页面只说明结果有多长（HRLHLHPDF809）（[证据](../evidence/micro-focus.md#mf-boolean-expressions)）。
  - 运行时才知道长度的操作数，按长度不同处理，例如 argument-2 为数据项的 `BOOLEAN-OF-INTEGER`。
  - 默认在程序执行之前拒绝。`measured` 也拒绝，因为 MF 没有可以测量的来源。
  - `unguaranteed` 在较短的操作数右边补零，与 ISO/IEC 1989 相同（2001 年 FCD 第 127 页，2010 年 FCD 第 141 页），并给出警告。
- `UDT071`（MF）：`BOOLEAN-OF-INTEGER` 的 argument-1 能否为 0。页面对它写的是 "a positive integer"，对 argument-2 写的是 "a positive nonzero integer"（HRLHLHPDF910）（[证据](../evidence/micro-focus.md#mf-boolean-expressions)）。
  - 默认拒绝：字面量在程序执行之前拒绝，数据项在其值为 0 时拒绝。`measured` 也拒绝，因为 MF 没有可以测量的来源。
  - `unguaranteed` 使每一位都为零，并给出警告。
- `UDT072`（ISO:1985）：图像中有 `S` 的项能否有 `BLANK WHEN ZERO`。X3.23-1985 的 VI-22 没有提到 `S`；ISO/IEC FCD 1989:2001 第 829 页说该标准没有规定这一点，并从此禁止它（[证据](../evidence/README.md#blank-when-zero-with-sign)）。
  - 没有记录的值，所以在任何级别下都在程序执行之前拒绝。[应该怎么写](using/numbers.md#带符号或带-usage-的-blank-when-zero)。
- `UDT073`（MF）：带 `CONSTANT` 的项的 `ADDRESS OF` 能否被设置，无论是由 `SET ADDRESS OF`，由 `GETMAIN SET(ADDRESS OF L)` 这样的 `EXEC CICS` 命令，还是由 `CBL_ALLOC_MEM`。页面禁止 "an operand that the statement could modify"（bfc1742953038379），没有说明这是否属于其中（[证据](../evidence/micro-focus.md#mf-constant-address-redefines-01)）。
  - 默认在程序运行之前拒绝。`unguaranteed` 设置该地址，并给出警告。[应该怎么写](using/data-descriptions.md)。
- `UDT074`（MF）：`LINKAGE SECTION` 中级别 01 或 77 的 `REDEFINES` 与其对象之间能否有另一条记录。页面禁止中间有 "define new character positions" 的描述项（HRLHLHPDF40K），而该节的记录不分配存储（[证据](../evidence/micro-focus.md#mf-constant-address-redefines-01)）。
  - 默认在程序运行之前拒绝。`unguaranteed` 让重定义位于其对象之上，并给出警告。[应该怎么写](using/data-descriptions.md)。
- `UDT075`（MF）：`USAGE` 为带 `CONSTANT` 的组 `TYPEDEF` 的项是否是常量。页面让它具有该类型的结构，没有提到类型自身的子句（HRLHLHPDF40Q）（[证据](../evidence/micro-focus.md#mf-constant-address-redefines-01)）。
  - 有语句改变该项时，默认在程序运行之前拒绝。`unguaranteed` 改变它，并给出警告。[应该怎么写](using/data-descriptions.md)。
- `UDT076`（ISO 2002 及以后、Hitachi）：`PICTURE` 末尾的逗号或句点与描述项的句点之间有空格时，如 `PIC 99, .`，该符号是否属于图形。ISO/IEC FCD 1989:2001 两种说法都有：句点 "immediately" 跟随（13.16.38，规则 8，第 321 页），以及 "one or more spaces may precede"（变更列表第 101 项，第 837 页）（[证据](../evidence/README.md#picture-space-before-period)）。
  - 默认在程序执行之前拒绝。`unguaranteed` 把该符号算进图形，并给出警告。`measured` 也拒绝，因为它们没有可以测量的来源。
  - 图形带上该符号就无效时，如 `PIC X(3), .`，只有一种读法，程序能运行。[应该怎么写](using/other-results.md#picture-后面的逗号)。
- `UDT077`（MF）：嵌套程序在使用之后才描述某个级别 78 的常量，而外层程序有同名的 `GLOBAL` 常量时，该名字指哪一个。常量名 "can only be used after it has been described"（HRLHLHCLANU014F005），这支持外层的常量；按名字的作用域，自己的优先，但该页面没有列出常量名（HRLHLHCLANU909）（[证据](../evidence/micro-focus.md#mf-constant-address-redefines-01)）。
  - 默认在程序运行之前拒绝，在 `PICTURE`、`VALUE`、`OCCURS`、条件名和另一个级别 78 中都一样。`unguaranteed` 取外层的常量，并给出警告。[应该怎么写](using/data-descriptions.md)。
- `UDT078`（MF）：IBM 大型机的指令或方言（`VSC2`、`OSVS`、`DOSVS`、`COBOL370`、`ENTCOBOL`、`MVS`、`OS390`）有效，而 `DISPSIGN` 没有说明符号时，`DISPLAY` 对带符号的 `COMP-3` 显示什么。厂商的 KB 2315 说使用大型机方言指令时符号 "is no longer displayed"，但没有说明负数显示什么；手册说有单独的符号（HRLHLHPDF80D）（[证据](../evidence/micro-focus.md#mf-display-signs)）。
  - 默认在程序运行之前拒绝。`unguaranteed` 按 `DISPSIGN"COMPAT"` 的形式显示，-12 为 `01K`，并给出警告；使用 `SIGN"ASCII"` 时该形式属于 `UDI076`，被拒绝。[应该怎么做](using/numbers.md#使用大型机指令时的-comp-3)。
- `UNC020`（MF）：`FUNCTION LENGTH` 对 DBCS 字面量（`DBCS` 下的 `G"..."`、`N"..."`）或 NCHAR 字面量（`NCHAR` 下的 `N"..."`，以及到级别 15 为止只含 DBCS 字符的带引号字面量）给出什么。各级别 `LENGTH` 的 Returned Values 只提到 "alphanumeric literal" 和 "national literal"（HRLHLHPDF70O、lhpdf70o.htm），所以没有页面说明（[证据](evidence/README.md#length-nchar-t0443)）。
  - 默认拒绝。`unguaranteed` 按字符计数，与同一类别的数据项相同，并给出警告；`measured` 拒绝，因为 MF 没有可实测的来源。测试 `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`。
- `UMQ001`：IBM MQ 开发版队列管理器是允许的来源，但还没有实测，所以 `measured` 仍然拒绝。
- `UTP001` 至 `UTP005`（日立 OpenTP1）：3000-3-D55-A0 的页面为程序规定、却没有给出违反时状态码的规则。没有级别能接受它们，因为 OpenTP1 没有允许的实测来源，也没有记录的选择；调用在执行其任何部分之前被拒绝。
  - `UTP001`：调用之前没有成功的 `CBLDCRPC('OPEN    ')`（PCBL0124）；失败的 `OPEN` 算作已调用，所以 `CALL`、`CBLDCLOG` 和 `CBLDCJNL` 针对未调用的状态码不适用。`UTP002`：`CBLDCRPC('CLOSE   ')` 之后的调用（PCBL0115）。`UTP003`：没有事务属性的 `CBLDCTRN`（PCBL0139）。`UTP004`：参数个数不同，没有页面说到这种情况。`UTP005`：比页面的数据名短的参数（PCBL0027）。
  - 查找记录在 [evidence](evidence/README.md#hitachi-opentp1-points)。测试：`points_no_page_settles_are_refused_at_every_level_utp001_to_utp005_pcbl0124_pcbl0115_pcbl0139_pcbl0140_pcbl0142_pcbl0027_pcbl0114`（`apps/cobaltite-cli/tests/opentp1.rs`）。
- `UTP006` 至 `UTP011`（日立 OpenTP1；`UTP007` 也用于 MHP 服务函数中的 CBLDCTRN，PROG0112）：3000-3-D55-A0 的页面禁止 SPP（PCBL0030）或 MHP（PCBL0031）的服务程序做的，或没有说明的情况。没有级别能接受它们，原因相同。这些点也覆盖没有数据区的 MHP 服务程序（PCBL0031）。
  - `UTP006`：结束运行单元的语句，之后的动作不予保证。`UTP007`：只有主程序才能调用的 OpenTP1 程序。`UTP008`：参数不是那四个数据区，或 XATMI 的服务程序有参数（PCBL0176），在运行开始之前拒绝。`UTP009`：超出长度使用数据区，或在没有应答时使用应答的数据区。`UTP010`：程序设置之前的应答区。都见 PCBL0030。
  - `UTP011`：服务程序返回时（PCBL0030）或调用 `CBLDCRSV('MAINLOOP')` 时（PCBL0129）仍未结束的事务。
  - 查找记录在 [evidence](evidence/README.md#hitachi-opentp1-spp-points)。测试：`points_of_service_programs_are_refused_at_every_level_utp006_to_utp011_pcbl0030_pcbl0129`（`apps/cobaltite-cli/tests/opentp1.rs`）和 `points_of_mcf_are_refused_at_every_level_utp001_utp004_utp005_utp006_utp007_utp008_utp030_utp031_pcbl0031_pcbl0077_pcbl0078_pcbl0081_pcbl0082_pcbl0096_pcbl0097`（`apps/cobaltite-cli/tests/mcf/mod.rs`）。
- `UTP012` 至 `UTP023`（日立 OpenTP1；`UTP014` 和 `UTP016` 已撤销，因为页面有定论）：`CBLDCDAM` 和 `CBLDCTAM` 的页面（3000-3-D55-A0）以及手引（3000-3-D51-A0）没有说明的 DAM 文件和 TAM 表的情况。只有 `UTP018` 可以在 `unguaranteed` 下接受；其余在每个级别都拒绝，在执行调用的任何部分之前。
  - `UTP018`：哈希表的第一条和下一条记录的顺序，即哈希的顺序。`unguaranteed` 取键的顺序（`key-order`），并给出警告。遍历整个表的程序与在 OpenTP1 中一样得到每条记录一次，但顺序不同。
  - DAM：`UTP012`，文件名不是描述符所指文件的名称。`UTP015`，哪些块计入 `dam_update_block`，仅在 DEFI0104 的几种读法结果不同时。`UTP017`，不加锁 READ 另一分支改动而未提交的块。
  - TAM：`UTP017` 也用于检索范围内有其他事务添加或删除的记录时。`UTP019`，用于另一类表的请求码。`UTP020`，在同一事务中删除之后向已满的表添加。`UTP021`，事务中有无应答的 RPC。`UTP023`，键中有 X"80" 以上的字节，仅在有符号和无符号的字节得到不同记录时。
  - 两者：`UTP013`，页面不允许、又没有给出状态码的值。`UTP022`，根以外的分支 `U-ROLL` 之后的访问。
  - 查找记录在 [evidence](evidence/README.md#hitachi-opentp1-file-points)。测试：`points_of_dam_and_tam_are_refused_at_every_level_utp012_to_utp023_pcbl0043_pcbl0044_pcbl0046_pcbl0134_pcbl0137_prog0151_prog0156` 和 `order_of_a_hash_table_utp018_pcbl0134_prog0153`（`apps/cobaltite-cli/tests/opentp1.rs`）。
- `UTP024` 至 `UTP029`、`UTP032` 和 `UTP033`（日立 OpenTP1）：XATMI 和 TX 的页面（3000-3-D55-A0）以及手引（3000-3-D51-A0）禁止却没有给出状态，或没有定论的情况。只有 `UTP032` 可以在 `unguaranteed` 下接受。运行在执行调用的任何部分之前停止；只有 `UTP029`，服务由服务程序执行时，是在它之后，因为有了应答才知道类型。
  - TX：`UTP024`，在一个进程中既用 `CBLDCTRN` 又用 TX。`UTP025`，事务中或 MHP 中的 `TXOPEN`。`UTP032`，MHP 中事务外的 `TXBEGIN`，表 4-2 允许而 `TXBEGIN` 的页面禁止；`unguaranteed` 像在 SPP 中一样执行它以及其事务中的 TX 调用（`as-in-spp`），并给出警告。`UTP033`，别的分支使事务只能回滚后，在分支中的 `TXINFORM`。
  - XATMI：`UTP026`，`LEN` 为 0 的 X_OCTET 记录，送往 `void` 的服务时除外。`UTP027`，在 `CBLDCRPC` 调用的服务程序中的 `TPSVCSTART` 和 `TPRETURN`。`UTP028`，在服务程序所调用的程序中的 `TPRETURN`，以及在它之后除结束服务程序以外的任何处理。`UTP029`，指定 `TPNOCHANGE`，而应答是别的类型，并且没有数据或带 `TPFAIL`。
  - 查找记录见[证据](evidence/README.md#hitachi-opentp1-xatmi-points)。测试：`points_of_xatmi_and_tx_are_refused_at_every_level_utp024_to_utp029_utp033_pcbl0163_pcbl0168_pcbl0174_pcbl0176_pcbl0215_prog0192_prog0197` (`apps/cobaltite-cli/tests/xopen/mod.rs`)。
- `UTP034`（日立 OpenTP1）：在由 MHP 的服务程序调用的 SPP，或由这样的 SPP 调用的 SPP 的服务程序中，开始事务或使事务回滚的调用：`CBLDCTRN` 的 `BEGIN` 和 `U-ROLL`、`TXBEGIN`、`TXROLLBACK`。手引说 MHP 调用的 SPP 不能使用事务控制的调用（PROG0059、PROG0112），而各调用的页面允许在所有 SPP 中使用（PCBL0139、PCBL0145、PCBL0163、PCBL0180、PCBL0185）。手引的规则是否也适用于该 SPP 再调用的 SPP，没有页面说明。MHP 的主程序调用的 SPP 不在此列：主程序自己可以开始事务（PROG0112），这些调用在那里照常执行。默认不执行调用的任何部分；`unguaranteed` 像在所有 SPP 中一样执行它（`as-in-spp`），并给出警告。
  - 与在所有 SPP 中一样有状态的调用给出该状态，如分支中的 `U-COMMIT`（00905）。`INFO` 和 `TXINFORM` 不控制任何东西，照常执行。
  - 查找记录见[证据](evidence/README.md#hitachi-opentp1-xatmi-points)。测试：`transaction_control_in_an_spp_below_an_mhp_utp034_pcbl0139_pcbl0145_pcbl0163_pcbl0180_pcbl0185_prog0059_prog0112`（`apps/cobaltite-cli/tests/mcf/mod.rs`）。
- `UTP030` 和 `UTP031`（日立 OpenTP1）：TP1/NET/TCP/IP 上的 `CBLDCMCF` 页面（3000-3-D55-A0 的 PCBL0077、PCBL0078、PCBL0081、PCBL0082、PCBL0096、PCBL0097；3000-3-D70-50）为程序规定、却没有给出违规状态码的规则：`OPEN`、`MAINLOOP` 和 `CLOSE` 的调用顺序（`UTP030`），以及 `CLOSE` 和 `COMMIT` 的数据名 C、`TEMPGET` 和 `TEMPPUT` 的数据名 M7、RECEIVE、SEND、REPLY、TEMPGET 和 TEMPPUT 页面要求为空格或 0 的其他数据名（`UTP031`）。没有级别能接受它们，调用的任何部分都不执行。
  - 查找记录在 [evidence](evidence/README.md#hitachi-opentp1-mcf-points)。测试：`points_of_mcf_are_refused_at_every_level_utp001_utp004_utp005_utp006_utp007_utp008_utp030_utp031_pcbl0031_pcbl0077_pcbl0078_pcbl0081_pcbl0082_pcbl0096_pcbl0097`（`apps/cobaltite-cli/tests/mcf/mod.rs`）。
- `UNC019`（MF 2.1 到 2.3 及 17 以下的级别）：DBCS 数据项的 88 级条件名，在因后面的 `$SET DBSPACE` 或 `NODBSPACE` 而与其条目处设置不同的语句中使用。后面的 `$SET` 中的指令对其后编译的部分有效（HHBUCHCOMP08），而没有页面说明 88 级的值的 DBCS 空格取条目处的还是语句处的。
  - 默认在条件和 `SET ... TO TRUE` 中拒绝，什么都不执行。`unguaranteed` 取语句处的 DBCS 空格，并给出警告；`measured` 拒绝，因为 MF 没有可测量的来源。
  - 对条件变量写的 `USE FOR DEBUGGING`（这样的条件名会提到它）只显示数据项，不触及该点。
  - 查找记录见[证据](evidence/micro-focus.md#dbspace-level-88)。
- `UOO001` 至 `UOO133`（`UOO061`、`UOO121` 和 `UOO122` 已退役，原因写在 `objects.toml`）：Micro Focus 原生 OO 类库中，类库参考（Server Express 2.0 和 4.0 SP2）和 Personal COBOL for Windows 1.1 类库源码没有写明、或称结果未定义的地方。没有一个点记录了值，所以每个级别都拒绝；原有的拒绝文本在前，登记表补充的文本放在括号里。解释器和编译后的程序都按运行单元第一个程序的策略判定，与运行单元字符集的选法相同。`UOO012` 例外：它在类扩展转换为中间表示时就被拒绝，那时还没有运行单元，所以用类自身源码的策略；同一次运行或编译的所有源码使用同一套规则，所以策略相同。
- `UOO134`（MF）：对文件仍打开的对象执行 `"copy"`、`"basicCopy"` 或集合的 `"deepCopy"`。运行到该处、复制之前拒绝；`unguaranteed` 使副本的文件处于关闭状态。处理办法见[对象的文件](using/other-results.md#files-of-objects)，查找记录见[证据](../evidence/README.md#mf-copy-of-object-with-open-file)。用例 FILES-1548 和 FILES-1549。
- `URR035`：Micro Focus 的字节序，即机器的字节序（HRLHLHCLANU944）。`unguaranteed` 取小端，即 x86 和 x86-64 的字节序（Object COBOL 4.1 的 `prenvi`、wsr1742952511382）；`MF-run.toml` 假定的是这样的机器。
- `URR020`：`MF-run.toml` 中没有值的运行时规则，查过的手册都没有说明（HRLHLHCLANU020）。`unguaranteed` 取登记表中写明的 `GC-run.toml` 的值。`URR014` 和 `URR015` 已停用：X3.23-1985 规定了针对打开方式的声明适用于哪些文件（VII-51），以及嵌套程序的声明按什么顺序查找（X-34）。
- `URR040`：cobc 3.2 在 `-std=acu` 和 `-std=rm` 下的 `run.accept`，探测程序没能实测。`unguaranteed` 取 `-std=default` 的行为；用 `cobc` 实测之后它就成为规则。
- `URR041`、`URR042`：RM/COBOL 的 `run.arithmetic` 和 `run.program-names`，其手册没有确定（LRM p. 201、UG p. 448；UG p. 240）。没有记录选择，所以没有级别能接受它们。
- `URR043`、`URR044`：COBOL 3.2（`MF:COBOL-3.2`）的运行时配置文件，其 14 个可调参数见 System Reference Vol 2（B2433-90046）第 26 章 p. 19。两者都没有记录选择，所以没有级别接受；运行在开始时即被拒绝，什么都不执行。
  - `URR043`：该页没有说明如何读取的行：不是 3.2 可调参数的名称（包括后来级别的调优参数）、注释以外超过 80 个字符的行、连行尾超过 80 个字符的注释、以 0 开头的数字。
  - `URR044`：`command_line_linkage=FALSE`（p. 19；User Guide p. 18 的 Passing the Command Line）和 `long_filenames=FALSE`（p. 19；Vol 1 p. 59 没有给出状态码），各页没有说明其效果。`isam_open_key_check=TRUE` 和 `same_proc_excl_detection=TRUE` 由 3.2 的手册确定，不是点（见 [execution](dialects/compatibility/execution.md#tunables-of-cobol-3-2)）。
  - 搜索记录见 [evidence](evidence/README.md#mf-3-2-tunables)。
- `URR045` 到 `URR050`：更晚级别（Enterprise Developer 11.0）运行时配置文件的调优参数，只接受默认值，因为各页只说明其他值的用途，没有说明运行结果。都没有记录选择，所以没有级别接受；运行在开始时被拒绝，什么都不执行。
  - `URR045`：`command_line_linkage` 不是该平台的默认值；它只在链接后的可执行文件中起作用（HRRTRHRTCF05）。
  - `URR046`：`entry_point_mapper=TRUE`；页面没有说明它映射的名称从哪里来（HRRTRHRTCF1E）。
  - `URR047`：`error_on_duplicate_entry_point=TRUE`；RTS 119 在装入程序时出现，而没有页面说明运行中何时装入（HRRTRHRTCF1T）。
  - `URR048`：`intra_process_record_locking=FALSE`；进程内打开两次的文件的共享和锁交给操作系统（HRRTRHRTCF0S）。
  - `URR049`：`strict_file_locking=FALSE`；它恢复的旧的锁和共享方式没有说明（GUID-0DC41FD2）。
  - `URR050`：`filename_quote_char` 为 NUL；`\0` 只作为 `filename_escape_char` 的默认值出现（HRRTRHRTCF11、HRRTRHRTCF12）。
  - 搜索记录见 [evidence](evidence/README.md#mf-cobconfig-defaults)。
  - 测试：`cobaltite-runtime` 的 `tunables_of_cobol_3_2_bb243390046_15153_19` 和 `cobaltite-interp` 的 `tunables_of_cobol_3_2_when_run_bb243390046_15153_19`。
- `URR051` 到 `URR053`：更晚级别的另外三个只接受默认值的调优参数。各页只说明其他值的用途，没有说明这里的运行（不属于页面所说的任何一种运行）会得到什么。都没有记录选择，所以没有哪一级接受；运行在开始时就被拒绝，什么都不执行。
  - `URR051`：`arguments_are_initial=TRUE`；页面说明了经触发程序（`run`、`cobrun`）运行和经可执行文件运行时的参数，而这里的运行两者都不是（HRRTRHRTCF0P；Server Express 4.0 SP2 的 cyconf）。
  - `URR052`、`URR053`：`screen_cols` 和 `screen_lines`，任何值；这里的屏幕是终端的，或输入描述的，而页面没有说明 0 是什么，也没有说明控制台无法取得该尺寸时怎样（HRRTRHRTCF0F、HRRTRHRTCF0G）。
  - `acu_library=TRUE` 和 `ansi_input_mode=TRUE` 不是点：各页说明了 TRUE 的作用（ACUCOBOL-GT 库 aculibs；以 Windows 的 ANSI 字符集读取按键），这里没有实现，因此作为未实现而拒绝（GUID-DD639017、HRRTRHRTCF03）。
  - 测试：`cobaltite-runtime` 的 `points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11` 和 `cobaltite-interp` 的 `tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11`，在默认级别和 `unguaranteed` 下。
- `URR054`、`URR055`：索引文件的键与程序的键不一致，而 `OPEN` 不检查键。各页说明了检查键时的结果（39）和指名这种键的 I/O 得到什么，没有说明其余情况。都没有记录选择，所以没有哪一级接受。没有键的记载、且记录与程序不矛盾的文件给出 00：它无法说明自己的键不同。
  - `URR054`：COBOL 3.2 的程序，`isam_open_key_check=FALSE`（默认值）（System Reference Vol 2 第 26 章第 19 页，B2433-90046；Language Reference 第 58、80、85 页）。只有级别 10，以及由更晚级别读取的配置，仍是普通拒绝，要求指明产品，或说明没有读取该参数。
  - `URR055`：指令 `NOKEYCHECK`（HRCDRHCDIR3Z），在 `run`、编译后的程序和 Java 中都一样。文件有键的记载时：如果程序的记录键不是文件的记录键，在第一个使用它而不指名的语句处拒绝，SORT 和 MERGE 的 `USING` 也是如此。文件没有记载时：如果记录与键矛盾，在 `OPEN` 处拒绝。
  - 测试：`cobaltite-interp` 的 `isam_open_key_check_of_cobol_3_2_language_reference_58_80_85`（micro_focus_3_2_files）、`key_check_hrcdrhcdir3z` 和 `key_check_sort_using_hrcdrhcdir3z`（mf_run_time_directives），`cobaltite-cli` 的 `sort_using_a_file_with_unchecked_keys_is_not_supported`（compile），在默认级别和 `unguaranteed` 下。
- `URR059`（MF）：从 Net Express 4.0 和 Server Express 4.0 SP1 到 6.0，在 `ODOSLIDE` 下对带有或含有 `OCCURS DEPENDING ON` 的项执行 `INITIALIZE`。HRLHLHPDF90B 的一条语法规则禁止这样的项，一条一般规则说明设置多少次出现，而 7.0 的变更说明称以前可以编译并得到意外的结果，但没有说明是什么结果。默认在运行之前拒绝。`unguaranteed` 设置的出现次数与对该项执行 `MOVE` 时相同。检索记录见 [evidence](../evidence/micro-focus.md#mf-noodoslide-initialize)，受影响的程序见[指南](using/initialize-depending.md)。测试：`cobaltite-cli` 的 `initialize_of_a_variable_group_as_the_guide_tells_hrlhlhpdf90b_lrpdf9` 和 `table_cases`，在默认级别和 `unguaranteed` 下，用于 `run`、编译后的程序和 Java。
- `URR060`（Micro Focus、IBM、COBOL 85）：出现次数小于 `OCCURS` 的第一个数时，使用带 `OCCURS DEPENDING ON` 的组项或整个表。IBM 称这种行为未定义；Micro Focus 和 X3.23-1985 只说值必须在范围内。默认在使用它的语句处拒绝。`unguaranteed` 按原值使用该次数，并给出警告。以下不是这一点：Micro Focus 的 `1 TO` 为 0，这是允许的；RM/COBOL，它规定了错误；小于 0 或大于 `OCCURS` 第二个数的次数，在每一级都使运行结束；没有出现时的下标 `ALL` 也是如此。检索记录见 [evidence](../evidence/README.md#occurs-count)，受影响的程序见[指南](using/occurs-count.md)。测试：`cobaltite-cli` 的 `numbers_of_occurrences_as_the_guide_tells_hrlhlhpdf40f` 和 `table_cases`，在默认级别和 `unguaranteed` 下，用于 `run`、编译后的程序和 Java。
- `URR061`：语句读取一个操作数，并改变与它共用存储的另一个操作数；仅 IBM：`INSPECT TALLYING` 中被检查的数据项与 `BEFORE` 或 `AFTER` 后的文本（identifier-4）共用存储，即使两者都没有改变（Enterprise COBOL 6.4 Language Reference 第 387 页）。Micro Focus（HRLHLHDPF60RU031）和 IBM（Enterprise COBOL 6.4 Language Reference 第 326、327 页）称其结果未定义。默认在语句改变任何内容之前拒绝，并且只在确实共用字节时拒绝，程序作为形参或通过地址重新得到的自己的数据项也算；由前一个接收项编号的接收项（`MOVE X TO I T(I)`），以及向多个种类的数据项 `MOVE` 时因 `CALL` 或地址而与发送项重叠的接收项（`MOVE P TO M G`），在轮到它时检查；`unguaranteed` 按顺序执行语句的各个步骤；向多个种类的数据项 `MOVE`，并且其中一个改变了发送项时，向所有接收项发送语句执行前的内容。哪些语句继续运行、应该改写成什么：[共用存储的操作数](using/overlapping-operands.md)。搜索记录在[证据](../evidence/micro-focus.md#overlapping-operands)中。IBM 的页面（第 327 页）还列出 `ACCEPT`、`JSON` 和 `XML` 语句，这些尚未检查。
  - 测试：`cobaltite-cli` 的 `arithmetic_cases`、`file_cases`、`call_cases` 和 `shared_storage_cases` 中写有 `URR061` 的各行，每行在默认级别和 `unguaranteed` 下，用 `run`、编译后的程序和 Java 运行。
- `URR068`：把一项的一部分 `STRING` 到该项自身，而移动的字符盖住分隔符或形成分隔符。没有页面说明是否在移动之前查找分隔符（HRLHLHPDFC07）。轮到该项时拒绝；`unguaranteed` 在移动之前查找。搜索记录在[证据](../evidence/micro-focus.md#string-delimiter-in-itself)中。测试：`arithmetic_cases` 的 NUM-496 和 NUM-497。
- `URR065`（MF）：`EXHIBIT NAMED` 对组中而语句没有限定的数据项显示什么名称。该页只有 “including any qualifiers”（HRLHLHPDF906），一张图显示了带一个限定词的名称的所有组（urd1742952287901）。`unguaranteed` 显示所有的组（[依据](../evidence/micro-focus.md#mf-exhibit)）。
- `URR066`（MF）：`EXHIBIT NAMED` 对带下标的数据项显示的名称，是按所写的还是用下标的值，以及对数据项一部分显示的名称。该页只有 “including any qualifiers and subscripts”（HRLHLHPDF906）。没有哪一级接受（[依据](../evidence/micro-focus.md#mf-exhibit)）。
- `URR067`（MF）：`EXHIBIT CHANGED` 在其程序被 `CANCEL` 之前，或在其 `INITIAL` 程序上次被调用时执行过，之后与什么比较。运行在该语句处结束；`unguaranteed` 保留上次显示的值（[依据](../evidence/micro-focus.md#mf-exhibit)）。
- `URR069`（MF）：语句改变带 `OCCURS UNBOUNDED` 的整个组项，而 `DEPENDING ON` 后面的项就在其中。HRLHLHPDF40F 规定这样的接收项取最大长度，而无上限的组项没有最大长度。默认在运行之前拒绝。`unguaranteed` 按语句开始前的次数决定长度，并给出警告，与 IBM 相同（Enterprise COBOL 6.5 Language Reference，第 210 页）。以下不是这一点：IBM，它说明了长度；GnuCOBOL，它会写到存储区之后，在每一级都拒绝。检索记录见 [evidence](../evidence/README.md#mf-unbounded-receiver)，受影响的程序见[指南](using/occurs-unbounded.md)。测试：`cobaltite-cli` 的 `unbounded_tables_as_the_guide_tells_hrlhlhpdf40f` 和 `table_cases`，在默认级别和 `unguaranteed` 下，用于 `run`、编译后的程序和 Java。
- `URR070`（HI）：Hitachi COBOL2002 的 `DISPLAY` 如何显示数字，无符号的数字也包括在内。标准把转换方式留给实现者（ISO/IEC FCD 1989:2001，第 442 页），而有示例的页面在无符号的项前面也显示符号（3021-3-602-50，第 674 页；3021-3-605-60，第 107 页）。默认在运行之前拒绝数据项、`RETURN-CODE`、函数、`LENGTH OF` 和数字字面量，但不拒绝文本、组项和编辑项。`unguaranteed` 显示各位数字，有符号的项在前面加符号，`SIGN TRAILING SEPARATE` 时在后面，并给出警告；Java 的显示相同。带符号或小数的字面量在每一级都拒绝。检索记录见 [evidence](../evidence/README.md#hitachi-data-in-files)。
- `URR071`（HI）：Hitachi COBOL2002 的算术语句，负的结果被截成零时是否留下负号，例如 B = 0 时的 `COMPUTE A = B - 0.1`。手册对此给出 -0，又说结果不一定总是 -0（3021-3-602-50，第 838 页）；`MOVE` 则是确定的。作为数字零都一样，所以只在程序会看到字节的地方询问，例如通过组项、`REDEFINES` 或文件，运行在该处停止。`unguaranteed` 保留符号，并给出警告。用 `-MinusZero` 编译的程序没有符号：在规则文件中写 `run.sign-of-zero = "dropped"`。检索记录见 [evidence](../evidence/README.md#hitachi-the-sign-of-a-result-cut-to-zero)。
- `USC003` 到 `USC046`，以及 `USC048` 到 `USC054`：Micro Focus 的屏幕（`USC025` 已退役，因为 `DISPLAY WINDOW` 没有任何短语到达它的位置）。除 `USC051` 到 `USC054`（见下）外，都没有来源，也没有记录的选择，所以每一级都拒绝；拒绝保留原来的文字，加上代码。GnuCOBOL 的行改为实测（见下一条）；`USC026`（`BACK` 和 `FORE`）不是点，因为没有手册有这两个词。
- `USC051`（MF）：屏幕节组项上的 `BELL`、`ERASE` 或 `BLANK LINE`。它们的页面只允许用于基本项（HRLHLHPDF504、HRLHLHPDF50A、HRLHLHPDF505），而 HRLHLHPDF501 把组项的每个子句都传给其中的项（[证据](../evidence/micro-focus.md#mf-screen-group-clauses)）。默认在程序运行之前拒绝；`unguaranteed` 在显示组项本身时执行一次该子句。改写方法：[用户指南](using/other-results.md#屏幕上组项的子句)。
- `USC052`（MF）：屏幕节组项上的 `SIGN`，同样是两个页面不一致（HRLHLHPDF50R、HRLHLHPDF501）。默认在程序运行之前拒绝；`unguaranteed` 忽略它，带 `S` 的项仍需自己的 `SIGN`。
- `USC053`（MF）：在带 `PROMPT` 且部分填写的字段中，按键能把光标移到的最后位置。HRLHLHPDF50N 规定光标不能越过字段的末尾，该末尾 "is marked by prompt characters"，而 BKCICIADISS043 的功能 10 说的是最后一个字符（[证据](../evidence/micro-focus.md#mf-end-with-prompt-and-undo)）。默认位置在文本之后，即第一个提示字符处，运行给出一次警告（[用户指南](using/screens.md#按键把光标移到哪里)）；`refuse` 使运行在下一个使用该位置的键处结束。
- `USC054`（MF）：Undo 之后光标在哪里。页面只说明字段中此时的内容。默认是光标进入字段或行的位置，并给出一次警告；`refuse` 使运行在下一个使用该位置的键处结束。
- GnuCOBOL 的 14 行（`USC001`、`USC002`、`USC006` 到 `USC014`、`USC027` 到 `USC029`）用 cobc 3.2 实测（`tools/screens`，用例 `u01a` 到 `u28e`）。对 GnuCOBOL 来说实测就是证据，所以它们是规则，不是注册表的点。
  - 按实测执行：`BEFORE TIME` 以秒为单位，与 `TIMEOUT` 相同（`USC007`）；`UPDATE` 加 `SIZE`（`USC009`）；无符号整数的 `SECURE`、`NO ECHO`、`UPPER`、`LOWER`（`USC010`）；每个带 `BELL` 的条目响一次，只有一个字段的被 ACCEPT 屏幕中该字段响两次（`USC011`、`USC012`）；`ACCEPT` 中 `BLANK SCREEN` 清屏，`BLANK LINE` 和 `ERASE` 不起作用（`USC014`）；数字中的 Backspace 和 Delete 在末尾补 0（`USC027`）；Left 和 Right 在两端循环（`USC028`、`USC029`）。
  - 已实测但尚未执行，所以仍拒绝：`ACCEPT OMITTED`（`USC006`）、`BLANK WHEN ZERO` 加 `UPDATE`（`USC008`）、输入数字编辑项（`USC013`）、含空格的数字中的 Backspace 和 Delete（`USC027`）。`USC001` 和 `USC002` 只在项原先不是数字时仍拒绝，这种情况没有实测。
  - 测试：`crates/cobaltite-interp/tests/screens_gnucobol.rs` 中的 `measured_points_of_gnucobol_usc`。
- `UFI015` 和 `USC047`（MF）：ISO-2022-JP，其汉字是 ESC $ B 之后的 ASCII 字节。`UFI015` 是 UNIX 上经文件名映射后仍保留含字节 X'2F' 的汉字（渥）的文件名，UNIX 把这个字节当作分隔符；`USC047` 是源码为 ISO-2022-JP 时在屏幕上 ACCEPT 字段。两者都没有来源，也没有记录的选择，所以每一级都拒绝。搜索记录见 [evidence](evidence/README.md#iso-2022-jp-outside-cobsql-t0567)。测试：`cobaltite-runtime` 的 `mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1`（默认级别），`cobaltite-interp` 的 `run_time_names_assign_kanji_with_separator_byte_refused_bkfhfhnameu002` 和 `screen_keys_in_iso_2022_jp_refused_bkciciadiss008_guid_12d27cd2`（各在默认级别和 `unguaranteed` 下），`cobaltite-rules` 的 `file_points_are_refused_at_every_level_bkfhfhnameu002`。
- `UFI016` 到 `UFI018`（MF）：`ASSIGN-PRINTER()` 给没有文件名的 `ASSIGN TO PRINTER` 的文件名（HRCDRHCDIR1E）。它就是 `SELECT` 中的名称，但有三点没有页面说明。默认都被拒绝，什么都不执行。搜索记录见 [evidence](evidence/README.md#mf-assign-printer-empty-t0604)。
  - `UFI016`：`SELECT` 中的名称含小写字母时，文件名的大小写。`unguaranteed` 按 `ASSIGN TO PRINTER` 之后的单词处理：照原样，带 `ASSIGN"EXTERNAL"` 时为大写。
  - `UFI017`：带 `ASSIGN"EXTERNAL"` 时，含连字符的名称是整个有效（HRCDRHCDIR1E），还是只有最后一个连字符之后的部分有效（HRLHLHPDF209）。两个页面在这里互相矛盾，所以两种读法都没有登记，在任何版本中每一级都拒绝。
  - `UFI018`：`PRINT-EXT`（HRCDRHCDIR58）的值含句点、目录分隔符、冒号或空格，或使名称超过 255 字节时的文件名。没有页面给出任何可以登记的读法，所以每一级都拒绝。
- `UFI019` 到 `UFI023`（MF）：在 UNIX 上名称启动进程的文件（BKFHFHNAMES012），以及 `ASSIGN TO PRINTER-1`。默认都被拒绝。行为见 [Micro Focus 的管道](dialects/compatibility/execution.md#micro-focus-的管道)，搜索记录见 [evidence](evidence/README.md#mf-pipes-t0640)。
  - `UFI019`：以其他方式 `OPEN`，即 `>` 不是 `OUTPUT` 或 `EXTEND`，`<` 不是 `INPUT`，`|` 不是 `I-O`（BKFHFHNAMES013 到 BKFHFHNAMES015）。没有页面给出可以登记的状态，所以每一级都拒绝，也不启动命令。
  - `UFI020`：命令以 0 以外的退出码结束时的 `CLOSE`。此时命令已经带着全部记录运行过，再次运行程序会再给它一次。`unguaranteed` 忽略退出码，状态为 00。
  - `UFI021`：向双向管道写只有 `X"1A"` 的一行（BKFHFHNAMES015、HHFLCHNAME09）。`unguaranteed` 用它结束命令的输入。
  - `UFI022`：双向管道上的 `REWRITE`。每一级都拒绝。
  - `UFI023`：`ASSIGN-PRINTER()` 或 `ASSIGN-PRINTER"filename"` 与没有文件名的 `ASSIGN TO PRINTER-1`（HRCDRHCDIR1E 只说到 `PRINTER`），在执行任何内容之前拒绝。`unguaranteed` 给文件的名称与用 `PRINTER` 时相同。
- `UFI024`（MF）：在 COBOL 3.2、Object COBOL 4.1 和级别 10 及以前，一个运行单元中的两个文件同时打开同一路径，其中一个不是 `INPUT`；这些版本的 `OPEN` 不检查同一运行单元的文件（`same_proc_excl_detection`）。默认在第二个 `OPEN` 处拒绝。`unguaranteed` 让两个都打开，各自独立。以后的版本给出 9/065：见 [同一路径上打开的两个 Micro Focus 文件](dialects/compatibility/execution.md#同一路径上打开的两个-micro-focus-文件) 和 [evidence](evidence/README.md#mf-one-path-t0641)。
- `UFI025`（MF）：以 `OUTPUT` 打开的文件，或以 `EXTEND` 打开的相对文件或索引文件，带 `SHARING WITH ALL OTHER` 或 `READ ONLY` 时，另一个文件能否打开它。`OPEN` 的一条一般规则说这样的文件始终独占，而同一页的表允许别人打开它（HRLHLHPDFA07）。默认在第二个 `OPEN` 处拒绝。`unguaranteed` 按一般规则给出 9/065。见 [Micro Focus 的 LOCK MODE 和 SHARING](dialects/compatibility/execution.md#micro-focus-的-lock-mode-和-sharing) 和 [evidence](evidence/README.md#mf-record-locks)。
- `UFI028`（GnuCOBOL 以外的所有方言）：顺序存取的 `REWRITE` 或 `DELETE`，在 `READ` 之后该记录已被本运行单元或另一个运行中打开同一路径的另一个文件删除时的状态。手册规定，上一次 `READ` 失败时为 43，用键指定的记录不存在时为 23；这里两者都不是。默认在该语句处拒绝，不作任何改动。两者都有可能。`unguaranteed` 给出 23，不作任何改动。见 [evidence](evidence/README.md#change-of-a-deleted-record)。
- `UFI030`（GC）：GnuCOBOL 中相对文件的同一情形。默认拒绝。`measured` 给出 00，不作任何改动，与 `cobc` 3.2 相同。
- `UFI033` 至 `UFI036`（MF）：一个运行单元的两个相对文件、索引文件或记录顺序文件在同一路径上同时打开时，以及两个运行打开同一个记录顺序文件、相对文件或索引文件时，记录是否被锁定。默认拒绝。`unguaranteed` 按记录未锁定处理。见 [Micro Focus 的记录锁](dialects/compatibility/execution.md#micro-focus-的记录锁) 和 [evidence](evidence/README.md#mf-record-locks)。
  - `UFI033`：以 `I-O` 打开的文件只因 `SHARING` 而允许别人打开，没有 `LOCK MODE IS MANUAL` 或 `AUTOMATIC`，也没有指令时，`READ` 锁定什么。在第二个 `OPEN` 处决定。
  - `UFI034`：在 `LOCK MODE IS AUTOMATIC` 的文件中，`READ WITH IGNORE LOCK` 是否锁定记录。这一点和下面两点在另一个文件或运行到达该记录时决定。
  - `UFI035`：只锁定一条记录的文件，在该文件的另一条语句失败之后是否仍持有锁。
  - `UFI036`：`UNLOCK` 是否也释放运行单元的另一个 `SELECT` 在同一路径上锁定的记录。
- `UFI037`（MF）：`READ NEXT` 或 `PREVIOUS` 得到 9/068 之后，`RELATIVE KEY` 是否为该记录的编号。默认在向该数据项存入内容之前第一条使用它的语句处拒绝，数据项已经是这个编号时除外。无法跟踪该数据项的使用时，在 `READ` 处拒绝。`unguaranteed` 使数据项保持原值。见上面的两处。
- `UFI038`（MF）：`READ PREVIOUS` 在第一条记录之前没有找到记录之后，`READ NEXT` 读哪条记录。文件中有记录时，默认在该 `READ NEXT` 处拒绝。`unguaranteed` 读第一条记录。见 [Micro Focus 的 READ PREVIOUS](dialects/compatibility/execution.md#micro-focus-的-read-previous) 和[证据](evidence/README.md#mf-read-previous)。测试：`cobaltite-interp` 和 `cobaltite-java` 的 `read_next_after_read_previous_at_the_start_ufi038_hrlhlhpdfb03`，`cobaltite-cli` 的 `locks_for_records_in_compiled_programs_hrlhlhpdfb03_bkfhfhshafs012_hrlhlhpdf409`。
- `UFI039`（MF）：在文件未打开时使用以 `HOSTFD` 编译的文件的记录区中的数据项。页面说明在 `OPEN` 之前或 `CLOSE` 之后访问“可能”产生 COBRT203 或 COBRT114（HRCDRHCDIR8S、HRERRHRERR4D、2B），它们只把不存在的记录区列为可能的原因之一，没有页面说明这个错误一定会出现。默认在语句执行之前拒绝；`unguaranteed` 按没有 `HOSTFD` 一样使用记录区。对未打开文件的 `READ`、`WRITE` 等语句保持状态 47、48 或 49。见[证据](evidence/micro-focus.md#mf-entcobol-directives)和[用户指南](using/input/README.md#record-areas-of-files-while-open-micro-focus)。
- `UFI040`（MF）：使用以 `HOSTFD` 编译的文件的记录区中自成功 `OPEN` 以来没有任何内容填入的字节。没有页面说明 `OPEN` 之后记录区里有什么（HRCDRHCDIR8S）。默认在语句执行之前拒绝；`unguaranteed` 按字节的实际内容使用，如同没有 `HOSTFD`。`INITIALIZE` 不会填入 `FILLER` 字节。见同样的两处。测试：`cobaltite-interp` 和 `cobaltite-java` 的 `area_outside_open_is_ufi039_hrcdrhcdir8s`、`area_after_open_is_ufi040_hrcdrhcdir8s`、`what_other_statements_read_is_ufi040_hrcdrhcdir8s`、`what_allocate_and_free_read_is_ufi040_hrcdrhcdir8s`、`what_set_reads_is_ufi040_hrcdrhcdir8s`、`external_and_same_record_area_are_not_affected_hrcdrhcdir8s`、`statements_of_a_closed_file_keep_their_status_hrcdrhcdir8s`、`initialize_leaves_filler_undefined_hrcdrhcdir8s` 和 `hostfd_refuses_what_is_not_followed_hrcdrhcdir8s`。
- `UFI041`（MF）：以 `HOSTFD` 编译的文件，`READ` 得到的记录比记录区短时，记录之后的那些字节。`READ` 的说明称其未定义（Enterprise Developer 2.1 的 HRLHLHPDFB02，Visual COBOL 2.3 Update 2 的 HRLHLHPDFB03）。默认在使用它们的地方拒绝；`unguaranteed` 时那里是空格，如同没有 `HOSTFD`。`READ INTO` 对字符和组项只移动读到的记录，对数字项则使用整个数据项；程序自己填入的内容照常使用，行文件的行之后总是空格。测试：`rest_after_a_shorter_record_is_ufi041_hrlhlhpdfb02_hrlhlhpdfb03`（cobaltite-interp 和 cobaltite-java）、`record_areas_while_open_in_compiled_programs_hrcdrhcdir8s`（编译后的程序）、`rest_of_area_point_hrlhlhpdfb02_hrlhlhpdfb03`（登记表）。查找记录见[证据](../evidence/micro-focus.md#mf-rest-of-area)。
- `UFI042`（MF）：对行顺序文件使用带 `ADVANCING` 的 `WRITE`。HRLHLHPDFC0E 允许在此使用格式 1，而除 `BEFORE ADVANCING 1 LINE` 以外的短语都会在行结束符之外写出控制字符（COBOL for UNIX 5.0 的 system-reference-2-54）。没有页面说明 `AFTER ADVANCING`、`BEFORE ADVANCING PAGE` 和 `BEFORE ADVANCING 0 LINES` 写出哪些控制字符。在 Windows 上，也没有说明 `BEFORE ADVANCING 2 LINES` 及更多行的空行是 x"0D0A" 还是 x"0A"。默认在运行之前拒绝；`BEFORE ADVANCING` 的行数是数据项时，在该语句处拒绝。`unguaranteed` 在每条记录之后写行结束符，在记录之前为 `AFTER` 的每行写一个 x"0A"，换页写 x"0C"，0 行不再写别的，在 Windows 上为每个空行写 x"0D0A"。1 行的 `BEFORE ADVANCING`，以及 UNIX 上更多行的 `BEFORE ADVANCING` 有明确规定，不属于此点；COBOL 3.2 及更早版本也不属于此点，那里这类文件不得使用该短语。检索记录见[证据](../evidence/README.md#mf-line-sequential-advancing)。测试：`file_cases`（`apps/cobaltite-cli`）、`advancing_of_line_sequential_files_hrlhlhpdfc0e`（`cobaltite-interp`）、`line_sequential_advancing_hrlhlhpdfc0e`（`cobaltite-rules`）。
- `UFI043`（MF）：`SORT` 或 `MERGE` 对 `USING` 或 `GIVING` 的文件执行 `READ` 或 `WRITE` 失败，所需的 `USE` 过程返回之后如何继续；以及 `MERGE` 的任何错误之后如何继续。不属于此点的有：`WRITE` 超出文件边界（24、34、9/007；HRLHLHPDFC04、HRLHLHPDFA01）；`SORT` 的 `OPEN` 或 `CLOSE` 失败，此时它继续执行；如果过程把 `SORT-RETURN` 设为 16，则只到下一条记录为止（HRLHLHPDFC04）。默认在过程返回时拒绝；在过程中结束运行的程序不受影响。`unguaranteed` 不再处理出错的文件（`READ` 或 `WRITE` 失败时关闭它），并用已有的记录继续执行。检索记录见[证据](../evidence/README.md#mf-sort-use-procedures)。测试：`file_cases`（`apps/cobaltite-cli`）、`after_use_procedures_of_sort_hrlhlhpdfc04`（`cobaltite-runtime`）、`use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04`（`cobaltite-rules`）。
- `UFI044`（MF）：以另一种方式 `OPEN` 已打开的文件，而同一程序对两种方式各有一个 `USE` 过程时，执行哪一个。按 X3.23-1985（VII-51），两个都适用，没有页面给出顺序。默认在该 `OPEN` 处拒绝。`unguaranteed` 执行文件当前打开方式的那个。只有其中一个时，就执行它。检索记录见[证据](../evidence/README.md#mf-use-second-open)。测试：`file_cases`（`apps/cobaltite-cli`）、`declaratives_of_a_second_open_x3_23_1985_vii_51`（`cobaltite-runtime`）、`use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04`（`cobaltite-rules`）。
- `UFI045`（MF）：打开记录长度不一的索引文件，而文件的最短或最长记录与程序的不同。它们是固定文件属性（HRLHLHGLOS01），但 `OPEN` 检查哪些由系统决定（HRLHLHPDFA07）。默认在 `OPEN` 处拒绝；`unguaranteed` 打开文件，不适合程序的记录给出 39，`WRITE` 不适合文件的记录给出 44。
- `UFI046`（MF）：以 `LINE SEQUENTIAL` 打开作为索引文件创建的文件。HRLHLPDF613U907 只对其他组织方式给出 39。默认在 `OPEN` 处拒绝；`unguaranteed` 给出 39。
- `UFI047`（GC）：GnuCOBOL 的程序打开由 Micro Focus 的程序创建的索引文件，而文件的键或记录长度不同，或文件已损坏，或程序把它写成 `RELATIVE`。每一级都在 `OPEN` 处拒绝，文件保持原样。
- `UFI049`（GC）：GnuCOBOL 的程序以 `SEQUENTIAL` 或 `LINE SEQUENTIAL` 打开由 Micro Focus 的程序创建的索引文件。默认在 `OPEN` 处拒绝；`measured` 打开文件并读取包括文件头在内的字节，与 `cobc` 3.2 相同。
- `UFI050`（MF）：在 COBOL 3.2 及更早和级别 13 到 15 中，`IDXFORMAT` 指令与文件处理器配置文件中的另一个 `IDXFORMAT` 以哪一个为准。默认在运行开始时拒绝；`unguaranteed` 以指令为准，与 Enterprise Developer 2.1 起相同。
- `UFI051`（MF）：在 Server Express 和 Net Express 以外的所有版本中，`NOKEYCHECK` 指令与文件处理器配置文件中写出的 `KEYCHECK=ON` 以哪一个为准。默认在运行开始时拒绝；`unguaranteed` 以指令为准，`OPEN` 不检查键。
  - 四个点均见[索引文件及其键](using/indexed-files.md)和[证据](../evidence/micro-focus.md#mf-keys-of-an-indexed-file)。测试：`cobaltite-cli` 的 `file_cases`，程序在 `indexed_cases.txt` 中。
- `UFI009`（MF）：行顺序文件中，`REWRITE` 用更短的行替换一行之后，旧行剩下什么。该 `REWRITE` 是成功的（HRLHLHPDFB05），只有更长的行才是错误（HRLHLPDF613U908）。默认在 `REWRITE` 处拒绝，文件保持原样；`unguaranteed` 用空格填满其余部分。这一点和下一点应该怎么做：[使用说明](using/file-statuses.md)。查找记录见[证据](../evidence/micro-focus.md#mf-status-readonly-folder)。
- `UFI055`（MF）：在不存在的文件夹中，不会创建文件的 `OPEN` 得到什么状态：35 用于不存在的文件（HRLHLPDF613U907），9/009 用于文件夹（HRERRHRERR0B）。默认在 `OPEN` 处拒绝；`unguaranteed` 给出 35。`OPTIONAL` 文件得到 05，会创建文件的 `OPEN` 得到 9/009。这两点的测试：`cobaltite-rules` 的 `status_points_hrlhlhpdfb05_hrlhlpdf613u907`，以及 `cobaltite-cli` 的 `file_cases` 中的 FILES-281、287、493、494、503 和 504。
  - 测试：`cobaltite-interp` 的 `letter_case_of_the_name_ufi016_hrcdrhcdir1e`、`hyphens_with_external_ufi017_hrlhlhpdf209` 和 `extensions_which_no_page_tells_ufi018_hrcdrhcdir58`（各在默认级别和 `unguaranteed` 下），`cobaltite-rules` 的 `assign_printer_points_hrcdrhcdir1e_hrcdrhcdir58`，`cobaltite-java` 的 `assign_printer_unspecified_ufi016_hrcdrhcdir1e`。
- `UFI052`（MF）：对运行单元中另一个程序用 `ADVANCING` 写的 `EXTERNAL` 记录顺序文件执行没有 `ADVANCING` 的 `WRITE`，而且其中一个程序把该文件描述为可变格式，或它是设备、进程，或已关闭。没有页面禁止它，也没有页面说明会写入什么：只有名称和记录长度必须一致（HRLHLHPDF409），而没有该短语的 `WRITE` 的作用只对行顺序文件、列表设备和固定长度的记录有说明（HRLHLHPDFC0E）。所有程序都描述为固定格式的磁盘文件不是这种情况：只写入记录区（[文件](using/files.md#同时有带和不带-advancing-的-write-的报表)）。默认在 `WRITE` 处拒绝。如果不使用该短语的程序描述为可变格式，Java 在运行之前拒绝。如果这些程序描述为固定格式而另一个程序为可变格式，Java 默认在运行之前拒绝，使用 `unguaranteed` 时则翻译并按 `run` 的方式写入。如果都是固定格式，而文件是设备、进程或已关闭，Java 在 `WRITE` 处拒绝。`unguaranteed` 按 `AFTER ADVANCING 1 LINE` 写入记录。使用 `ASSIGN TO PRINTER` 的文件不是这种情况。测试：`apps/cobaltite-cli/tests/compile` 的 `external-advancing-mf`、`external-advancing-level-mf` 和 `external-advancing-printer-mf`，`cobaltite-java` 的 `external_file_with_one_advancing_program_ufi052_hrlhlhpdfc0e`。
- `UFI053`（MF）：从 Visual COBOL 4.0（级别 19）起，另一种类的顺序文件带有 `RECORD DELIMITER IS LINE-SEQUENTIAL` 或 `BINARY-SEQUENTIAL`。HRLHLHPDF209 说该子句指定文件组织，GUID-C343BC7C 说只有使用 `DIALECT"RM"` 时才指定（8.0 和 11.0 的 GUID-DE0AF376 也这样说）。默认拒绝；`unguaranteed` 时该子句不起作用，与 3.0 及更早的版本相同。`ORGANIZATION` 写明 `LINE`、`RECORD` 或 `BINARY` 时，以及两种理解得到同样的文件时，不涉及此点。见 [evidence](../evidence/micro-focus.md#mf-record-delimiter) 和[怎么办](using/record-delimiter.md)。
- `UFI054`（MF）：`ORGANIZATION BINARY SEQUENTIAL` 与指令 `SEQUENTIAL"ADVANCING"` 同时使用。没有页面说明以哪一个为准。默认拒绝；`unguaranteed` 时为记录顺序文件。见 [evidence](../evidence/micro-focus.md#mf-binary-sequential)。
- `UFI056`（GnuCOBOL 以外的所有方言）：记录长度无效，同时文件没有为该语句打开，或 `REWRITE` 之前没有读过记录时，`WRITE` 或 `REWRITE` 的状态。两种情况各有状态：48、49 或 43，以及 44。ISO 由实现者决定，IBM 和 Micro Focus 没有页面说明。默认在该语句处拒绝，不写入任何内容。`unguaranteed` 给出文件的状态 48、49 或 43，与 cobc 3.2 相同。见[证据](../evidence/README.md#state-before-length)和[受影响的程序](using/other-results.md#过短或过长的记录)。测试：`file_cases` 的 FILES-793 以及 FILES-798 到 FILES-808。
- `UFI057` 和 `UFI058`（MF）：`ALTERNATE RECORD KEY` 的 `SUPPRESS`。键全部由被抑制的字符组成的记录不进入该键的索引（fhmisc）。见[副键中被抑制的值](using/sparse-keys.md)和 [evidence](../evidence/micro-focus.md#mf-sparse-keys)。
  - `UFI057`：值不是一个字母数字字符（重复书写也算一个），或者键含有 DBCS 字符。每个级别都拒绝，因为文件处理器只为它保存一个字符（fhexfh）。
  - `UFI058`：没有 `DUPLICATES` 的键。fhmisc 说只有带 `DUPLICATES` 的键可以这样，HRLHLHPDF209 的语法图没有这个要求。每个级别都拒绝，因为这种键的值不得出现在文件的两个记录中，而且没有为 `SUPPRESS` 规定例外（HRLHLHPDF209）。
- `UFI060`（MF）：程序在已没有 `RELEASE` 或 `RETURN` 时把 `SORT-RETURN` 设为 16，即在 `GIVING` 最后一个文件的 `USE` 过程中，或在 `OUTPUT PROCEDURE` 的最后一次 `RETURN` 之后。手册说 `SORT` 和 `MERGE` 在下一条这样的语句处结束（HRLHLHPDFC04、HRLHLHPDFA01），没有说明不再有这种语句时如何。默认在该语句结束时拒绝。`unguaranteed` 时语句照常结束，所有记录都已处理，`SORT-RETURN` 保持 16。检索记录见[证据](../evidence/README.md#mf-sort-return-at-the-end)。测试：`file_cases`（`apps/cobaltite-cli`）、`sort_return_when_none_is_left_hrlhlhpdfc04`（`cobaltite-runtime`）、`use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04`（`cobaltite-rules`）。
- `UFI061`（MF）：带有 `FILETYPE"21"` 和 `FILE STATUS` 的程序遇到磁盘已满（9/007）、文件夹不存在（9/009）、文件末尾的记录不完整（9/018）、把文件夹当作文件打开（9/021）、对打开的文件执行 `DELETE FILE`（9/029）、索引文件损坏（9/041）、管道断开（9/042）或对相对记录 0 执行 `WRITE`（9/129）。RM/COBOL 状态的列表中没有这些（BKCGCGRMSCS003）。默认在发生处拒绝，运行在那里结束；`unguaranteed` 时该项得到 RM/COBOL 自身的状态（User's Guide 12，附录 A）：磁盘已满时顺序文件为 34，相对文件或索引文件为 24，索引文件损坏和记录不完整为 98，文件夹不存在为 35，`DELETE FILE` 为 41，记录 0 为 24。管道断开和把文件夹当作文件打开的 30 是我们的推断。见 [evidence](../evidence/micro-focus.md#mf-rm-statuses) 和[指南](using/rm-files.md)。
- `UFI062`（MF）：`extfh.cfg` 中有 `INTEROP=RM` 时，程序打开行顺序文件或打印机文件。在 RM/COBOL 中，`ASSIGN` 的设备决定如何处理行尾空格，而没有页面说明 Micro Focus 的程序传递哪个设备（GUID-D5474B13）。运行开始时拒绝，没有任何级别接受。见 [evidence](../evidence/micro-focus.md#mf-interop-rm) 和[指南](using/rm-files.md)。
- `UFI064` 到 `UFI067` 和 `UFI069`（MF）：文件语句中页面没有给出结果或给出两种结果的写法。检索记录见 [evidence](../evidence/micro-focus.md#mf-refused-file-forms)，改写方法见[文件](using/files.md#使运行结束的文件语句)。测试：`file_cases`（`apps/cobaltite-cli`）、`points_of_the_file_statements_ufi064_to_ufi069_hrlhlhpdfa07_hrlhlhpdf80c_hrlhlhpdfc05`（`cobaltite-rules`）。
  - `UFI064`：对同一运行单元中另一个 `SELECT` 以 `WITH LOCK` 关闭的文件执行 `OPEN` 或 `DELETE FILE`。默认拒绝；`unguaranteed` 时执行该语句。
  - `UFI065`：`START WITH SIZE` 的长度小于 1 或大于键的长度。每个级别都拒绝。
  - `UFI066`：以 `OPEN INPUT REVERSED` 打开末尾有不完整记录的文件。每个级别都在 `READ` 处拒绝。
  - `UFI067`：对顺序文件 `REWRITE` 与所读记录长度不同的记录。默认拒绝；`unguaranteed` 时为 44。
  - `UFI069`：`DELETE FILE` 的文件正由另一个 `SELECT` 或另一次运行打开。每个级别都拒绝，文件保留。
- `UFI026`（MF）：带 `ASSIGN"EXTERNAL"`（HRCDRHCDIR1D）时，`ASSIGN` 子句中的名称带限定词，例如 `ASSIGN TO PRINTER N OF G`，此时的文件名。这时名称是外部文件引用，即一个 COBOL 单词（BKFHFHNAMES006），没有页面说明限定词对它的作用。每一级都拒绝。见 [evidence](evidence/README.md#mf-assign-qualified-external)。测试：`cobaltite-interp` 的 `a_qualified_name_after_printer_is_an_item_hrlhlhpdf209`。
- `UFI027`（MF）：不带 `EXTERNAL` 和 `ASSIGN"EXTERNAL"` 的 `ASSIGN TO` 单词，程序既没有声明它，其他地方也没有它；适用于 2.3 Update 1、2.3 Update 2 和 6.0 以外的版本。该单词是程序从不赋值的数据项（HRLHLHPDF209、BKFHFHNAMES005），没有页面说明此时 `OPEN` 会怎样。默认在执行任何内容之前拒绝。`unguaranteed` 打开以所写单词为名的文件。改写方法见 [ASSIGN](using/input/README.md#assign)。另见 [execution.md](dialects/compatibility/execution.md) 和 [evidence](evidence/README.md#mf-assign-undeclared-word)。测试：`cobaltite-interp` 的 `a_word_which_only_assign_has_is_ufi027_hrcdrhcdir1d_hrlhlhpdf209`。
- `UFI029`（MF）：Object COBOL 4.1 和 Server Express 2.0 到 5.1（也包括级别 10 和 11）中带文件名的 `ASSIGN TO KEYBOARD` 或 `DISPLAY`。设备一章说文件是行顺序文件（prdevc），语言参考说该词被忽略（lrpdf2、lhpdf209）。默认拒绝；`unguaranteed` 时为行顺序文件。文件本来就是行顺序文件时不涉及此点；在其他版本中该词被忽略，也不涉及。见 [evidence](evidence/README.md#mf-assign-console-with-name)。测试：`cobaltite-interp` 的 `keyboard_and_display_with_a_name_ufi029_prdevc_hrlhlhpdf209`。
- `UFI032`（MF）：级别 10 以前，编译器为 `ASSIGN TO` 之后程序没有声明的单词生成的数据项的大小，带 `DYNAMIC` 时也一样。级别 10 是 PIC X(65)（B2433-90044，fhname 的 2.2.2），以后是 PIC X(255)（BKFHFHNAMES005）；级别 1 的手册有该数据项但不写大小（09-01991-08）。更长的名称会按它截断。默认在执行任何内容之前拒绝。`unguaranteed` 按 PIC X(65) 处理。见 [execution.md](dialects/compatibility/execution.md) 和 [evidence](evidence/README.md#mf-assign-undeclared-word)。测试：`cobaltite-interp` 的 `the_size_of_the_item_before_level_10_is_ufi032_b2433_90044_fhname`，`cobaltite-java` 的 `the_size_of_the_item_of_assign_before_level_10_ufi032_b2433_90044_fhname`。
- `USR001` 和 `USR002`：行以 CR LF 和 LF 两种方式结束、或含有不结束行的 CR 的源程序、副本或成员；Micro Focus 方言中是 `USR001`，GC 以外的其他方言中是 `USR002`。所有行以同样方式结束的文件不是点。查找记录见[证据](evidence/README.md#源文件的换行符t04112026-12-25)。
  - 被拒绝时，`run`、`compile`、`java` 和 `test` 不执行该文件的任何部分，`check`、`lint`、`flow`、`uses` 和 `layout` 只报告拒绝；`analyze` 不为其生成图，只报告拒绝。
  - `USR001`：Micro Focus 只规定了 `SOURCEFORMAT"TERMINAL"`，其行在 CR 或换行处结束（GUID-69AC447D）；在该格式下不是点（该格式本身因不读取而被拒绝，HRCDRHCDIR63）。对其他格式，`unguaranteed` 按该页面的方式读取：CR、LF 和 CR LF 各自结束一行，警告中写明该页面。
  - `USR002`：`unguaranteed` 按 GnuCOBOL 3.2（实测）的方式读取：每个 LF 结束一行，前面有没有 CR 都一样，单独的 CR 不结束行。对 GC 这种读法是规则。
  - 测试：`mixed_endings_are_refused_by_default_usr001_usr002`、`mixed_endings_unguaranteed_usr002`、`every_command_decides_the_line_endings_usr001_usr002`、`a_project_decides_each_file_with_its_dialect_usr001_usr002`、`micro_focus_unguaranteed_ends_lines_at_a_cr_usr001_guid_69ac447d`、`terminal_format_ends_lines_at_a_cr_guid_69ac447d` 和 `gnucobol_reads_mixed_endings_as_measured`（apps/cobaltite-cli/tests/line_endings.rs）。
- `UDI069` 和 `USR003` 至 `USR010`（MF）：BASIS 机制中页面没有说明的地方。除 `USR006` 和 `USR009` 外，都有供 `unguaranteed` 采用的选择。各点的内容和选择见[指南](using/input/README.md#the-basis-mechanism)中的表。测试：`crates/cobaltite-parser/tests/basis.rs`。
- `USR011`（MF）：同一个 `$IF` 的第二个 `$ELSE`。`$ELSE` 取“最近的 $IF 条件”的反面（HRLHLHCOMP0L）；没有页面说明第二个会怎样。任何级别都不接受。见[指南](using/directives.md#if-和-if-的条件)和[证据](../evidence/micro-focus.md#mf-else-and-end-without-if)。
  - 测试：`a_second_else_usr011_hrlhlhcomp0l`（apps/cobaltite-cli/tests/conditions.rs）。
- `USR013`（Pro\*COBOL）：`REPLACE` 改动、生成或去掉程序自身的文本，且该文本位于 `EXEC SQL … END-EXEC`（或 ORACLE、TOOLS、IAF）中、位于描述宿主变量的条目中，或在 COMP5=YES 时位于二进制项的条目中。针对 `COPY` 副本文件的情况，以及由副本文件中的 `REPLACE` 语句造成的情况，不是这个点：它在每个级别都被拒绝。Pro\*COBOL 指南只说到 `COPY`（GUID-0499C071），其 README 只说到读取 `REPLACE` 语法的错误（706521、903909、7288085），CP 预处理器的页面只说到 `REPLACE` 影响的信息（HRPPRHPREP0F）。默认拒绝；`unguaranteed` 把替换后的文本交给 Pro\*COBOL。见[指南](using/replace.md#exec-sql-中的-replace)和[证据](../evidence/micro-focus.md#mf-replace-in-exec-sql)。
  - 测试：`replace_in_exec_sql_usr013_guid_0499c071_hrpprhprep0f`（apps/cobaltite-cli/tests/guide_replace.rs）。
- `USR014`（MF）：`>>DEFINE`、`>>IF` 或 `>>EVALUATE` 的计算中不是整数的商，如 `5 / 2`。操作数是整数，适用通常的算术规则（GUID-1B6133F8）；这些版本没有页面说明小数部分会怎样。任何级别都不接受。级别 11 和 12 把它截为整数。见[指南](using/directives.md#if-和-if-的条件)和[证据](../evidence/micro-focus.md#mf-quotient-of-directives)。
  - 测试：`a_quotient_which_is_no_integer_usr014_guid_1b6133f8`（apps/cobaltite-cli/tests/conditions.rs）。
- `UXJ001` 至 `UXJ042`：XML 和 JSON 中 IBM 和 Micro Focus 的手册页没有写到的地方（检索记录见 [compatibility.md](dialects/compatibility/execution.md#xml-和-json) 和 [evidence.md](evidence/micro-focus.md#mf-xml-four-points)）。没有哪个级别接受它们，因为这些语句没有可取的值，例外是 `UXJ029`、`UXJ030` 和 `INDICATING` 的各点。`UXJ029`：Micro Focus 的 `JSON PARSE` 放入字母数字数据项的 ASCII 以外的字符，没有页面说明其代码页。`unguaranteed` 按源程序的编码放入，并给出警告；Java 目前只支持 UTF-8。`UXJ030`：Micro Focus 的 `JSON PARSE WITH DETAIL` 的消息，没有页面说明它们写到哪里；`unguaranteed` 把代码表中的句子写到错误输出，并给出警告。`UXJ029` 的警告对程序的每个 `JSON PARSE` 都会出现，即使文本只有 ASCII，因为文本要到运行时才知道。
  - 同一处在 IBM 和 Micro Focus 下都会遇到时，每个方言各有一个点，因为查过的手册页不同。
  - 程序运行时才遇到的点在降级（lowering）时就已决定，并随语句一起保存，因此编译后的程序以解释器的文本拒绝。Java 对 `JSON GENERATE`、`JSON PARSE` 和 `XML GENERATE` 也是如此；`XML PARSE` 在翻译时就被拒绝。
  - `UXJ032` 至 `UXJ042`：Micro Focus 和 IBM 的 `JSON GENERATE` 和 `JSON PARSE` 中处理 null 的短语（[指南](using/json-null.md)、[检索记录](../evidence/micro-focus.md#mf-json-null)）。使用 `unguaranteed` 时，给出警告并：
    - `UXJ032`、`UXJ033`：带 `INDICATING` 的数据项遇到 null 后，`JSON-STATUS` 为 32，在表中为 64。默认情况下，程序在读取该寄存器处结束；如果源程序中的另一个程序读取它，或使用了 `WITH DETAIL`，则在该语句处结束。
    - `UXJ034`、`UXJ035`：数组比表短时，其余元素的指示项为“不是 null”。
    - `UXJ039`、`UXJ040`：对指示项的 `NAME` 和 `SUPPRESS` 没有作用。
    - `UXJ041`、`UXJ042`：文本中指示项的名字视为没有对应数据项的名字，`JSON-STATUS` 为 2。
    - 任何级别都不接受 `UXJ036` 和 `UXJ037`（`JSON PARSE` 中相互矛盾的短语）以及 `UXJ038`（对有名字的表使用下标 `ALL`）。
  - `UXJ007`、`UXJ026` 和 `UXJ031` 已退役：其他方言尚未调查；Micro Focus 的 `JSON GENERATE` 中 `SUPPRESS` 什么也不剩时，写出的内容因版本而异（GUID-EA039140），由规则 `run.json-all-suppressed` 给出。使用 `NOODOSLIDE` 且表之后还有内容时，表当前没有的出现的空间属于组项（HRLHLHPDF40F），所以位于其中的数据项与组项重叠。

## EXEC SQL 的点

EXEC SQL 中因手册未写明或称结果未定义而拒绝的 24 处，登记为 `USQ001` 到 `USQ047` 之间的点；`USQ013`、`USQ027` 和 `USQ030` 已退役。`USQ123`（`USING` 中宿主变量的个数不同）也没有值；`USQ124`（大于 WITH MAX 的 GET DESCRIPTOR）和 `USQ125`（一个宿主变量对应块的两个占位符）只有 `unguaranteed` 的值。默认拒绝。其中只有 `USQ006` 到 `USQ008` 有 `values`，是在 Oracle Database Free 上实测的（见下）。后来加入的 `USQ051` 和 `USQ052` 也有 `values`（见下）；更晚加入的 `USQ053` 没有，`USQ054` 只有 `unguaranteed` 的值；`USQ055`（经 ODBC 的 OpenESQL）也只有 `unguaranteed` 的值，`USQ058` 和 `USQ059`（经 ODBC 的 OpenESQL）以及 `USQ063` 和 `USQ064`（经 ODBC 的 OpenESQL 动态 SQL；`USQ065` 没有值）以及 `USQ072`（SET CONNECTION 指定不是任何连接的名称）以及 `USQ074` 和 `USQ075`（经 ODBC 的 OpenESQL 的 DESCRIBE）以及 `USQ076`（Pro\*COBOL 的 SQLERRD(5)，解析错误的偏移）以及 `USQ079`（OpenESQL 的 SCROLL 或 OPTIMISTIC 选择的驱动程序选项）同样如此；`USQ056`（PL/SQL 解释器的文本绑定截断）有实测值。`USQ060` 到 `USQ062` 有在 Oracle Database Free 上实测的值（见下），`USQ068`（数据库截断的国家字符绑定）也是。`USQ070`（比定长 RAW 宿主变量短的 RAW）和 `USQ078`（VARRAW 得到较少字节后其数据的其余部分）没有值，`USQ081` 到 `USQ084` 以及 `USQ087` 和 `USQ088`（经 ODBC 的 OpenESQL；`USQ085` 已退役，`USQ086` 只有 `unguaranteed` 的值）、`USQ089`（OpenESQL 放进宿主表的 FETCH）、`USQ090`（OpenESQL 的 OPEN 的 USING 中的宿主表）以及 `USQ091` 和 `USQ092`（OpenESQL 的宿主变量 SET OPTION 和 GET DIAGNOSTICS）也没有。`USQ094`（正常结束的语句之后 GET DIAGNOSTICS 的消息）在 `unguaranteed` 时取空格。`USQ095`（不是 2 字节二进制的 Method 4 指示变量）、`USQ096`（块中长度字段过短的 VARCHAR）和 `USQ097`（超出 COMP 宿主变量 PICTURE 的数字）只有 `unguaranteed` 的值。`USQ098`、`USQ099` 和 `USQ101`（日期和时间的 SET OPTION，以及 GET DIAGNOSTICS 的 ROW_NUMBER）以及 `USQ103`（0 或更小的 FOR）、`USQ113`（参数类型未知的 49 级集团项）只有 `unguaranteed` 的值；`USQ100` 和 `USQ102` 没有值，`USQ110`（字节不是文本的 49 级集团项）以及 `USQ111` 和 `USQ112`（后启动的程序的 `INIT`，以及没有游标的结果集）和 `USQ114`（给出的不是恰好一行的调用的 `CLOSE`）也没有。`USQ118` 和 `USQ119`（Pro\*COBOL 的 SQLERRD(3)）只有 `unguaranteed` 的值。`USQ135` 和 `USQ136`（OpenESQL 记录的小数秒，以及其偏移的分钟）只有 `unguaranteed` 的值。`USQ137` 到 `USQ139`（Pro\*COBOL 的集团项和 `FOR`）只有 `unguaranteed` 的值。`USQ142` 和 `USQ143`（没有预编译器或 HiRDB 的 SQLDA，以及 OpenESQL 按版本的 448 和 456 的长度）只有 `unguaranteed` 的值。`USQ160`（Method 4 被截断名字的长度表）和 `USQ161`（超过 WITH MAX 的 DESCRIBE 留下什么）只有 `unguaranteed` 的值。

- 文本保持原处的文本，登记表的文本加在括号里。
- Rust 与 Java 的判定相同。`cobaltite-ir` 把源文件的策略给 `USQ` 各点的级别放进每条语句（`Sql::unspecified`），`cobaltite-description`（解释器和编译后的程序）与 `CobolSql.java` 用它询问登记表。
- 范围：18 个 `SQL`（由预编译器或 SQLLIB 决定，没有实测来源），4 个 `ORACLE`（由数据库回答，可在 Oracle Database Free 上实测），4 个 `MF`（OpenESQL），1 个 `IBM`（Db2）。
- 检索记录见 [evidence.md](evidence/README.md) 的“Pro\*COBOL：手册未规定的 EXEC SQL 各点”一节。

`USQ006` 到 `USQ008`：三种 LOB 语句，其结果由数据库给出，指南没有写（Pro\*COBOL Programmer's Guide 10.2，13-14、13-16；26，13.4.14）。默认拒绝；`measured` 按 Oracle Database Free 23.26.4 的做法执行，并给出警告；`unguaranteed` 拒绝，因为没有登记选择。

| 点 | 语句 | Oracle Database Free 23.26.4 |
|---|---|---|
| `USQ006` | 对其定位器已打开的 BFILE 再次 OPEN | 不报错；BFILE 保持打开，在 SESSION_MAX_OPEN_FILES 中算作一个文件，一次 CLOSE 即关闭 |
| `USQ007` | 对已打开的内部 LOB 再次 OPEN，两种模式皆同 | ORA-22293 "LOB already opened in the same transaction"；LOB 保持原来的打开状态 |
| `USQ008` | 对其定位器未打开的 BFILE 执行 READ 或 LOAD FROM FILE | ORA-22289 "cannot perform FILEREAD operation on an unopened file or LOB"，LOAD 时为 LOADFROMFILE；数量和缓冲区保持不变 |

- 用 DBMS_LOB.OPEN、READ 和 LOADFROMFILE 实测，即 `run` 连接数据库时发送的调用，在 SQL\*Plus 和程序中都测了。
- 读到 BFILE 末尾之后仍是 ORA-22289，这是实测结果：对未打开的 BFILE 从末尾之后执行 DBMS_LOB.READ，以及从那里以非零数量执行 LOADFROMFILE，都给出该错误；而已打开的 BFILE 给出 NOT FOUND 或什么也不装入。连接数据库时，Cobaltite 此时仍会询问数据库（先 ISOPEN，再读一个字节或按所要求的数量装入），由数据库给出该错误。
- 以数量 0 执行 LOAD FROM FILE 不是 `USQ008` 的位置：无论 BFILE 是否打开，都给出 ORA-21560，这是 DBMS_LOB 为 LOADFROMFILE 记载的行为（[LOB](using/input/sql.md#procobol-的-lob)）。
- DESCRIBE 不是 `USQ008` 的位置：BFILE 的属性不需要 OPEN（对未打开的 BFILE，DBMS_LOB.GETLENGTH 给出了长度）。
- ORA-22293 和 ORA-22289 的文本是在 NLS_LANG 为 AMERICAN 时实测的。NLS_LANG 为其他语言时文本未知，`measured` 对 `USQ007` 和 `USQ008` 也拒绝；`USQ006` 没有文本。
- 有 `[database]` 和 `connect` 时，这些语句发给数据库，不判定任何点：这些点属于描述文件的应答。
- Java 的做法相同，并在运行结束时像 `run` 一样给出警告（"warning: ... (reached n times)"）。
- 编译后的程序做法相同，并在结束时像 `run` 一样给出警告（apps/cobaltite-cli/tests/compile：`sql-oracle-lob-measured`、`sql-oracle-lob-refused`）。
- 测试：`lob_points_no_manual_settles`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：默认、`unguaranteed`、`measured`、NLS_LANG 为 JAPANESE）、`accepted_lob_points_warn_as_run_does_13_14_13_16`（crates/cobaltite-java/tests/sql.rs）、`lob_points_measured_on_oracle_free_13_14_13_16`（crates/cobaltite-rules/tests/unspecified_sql.rs）、`lob_points_measured_usq006_usq007_usq008`（apps/cobaltite-cli/tests/oracle.rs：数据库、两种级别下的应答、两者的 Java）。

`USQ051`：PL/SQL 块赋给 CHARF 宿主变量或 CHARF 宿主表的元素一个比其字节更长的值。默认拒绝；`measured` 按 Oracle Database Free 23.26.4 的做法执行，并给出警告。

- 绑定：按手册，作为数据项字节数的 CHAR，表的元素个数为其 OCCURS（Pro\*COBOL Programmer's Guide 19c，4.1.2.2 GUID-C6E97CC3，6.6 GUID-F737A34F，6.6.1 GUID-FD098D13）。较短的值补空格后返回。
- 手册说较长的值被截断，指示变量得到原长度（6.1.3.2 GUID-EDB24807，6.5.2 GUID-DB2A26EF）。OCI 手册没有说 PL/SQL 把绑定变量定为多大（19c，GUID-2A4C92CD）。
- 实测：NLS_LANG 与数据库字符集相同时，块以 ORA-06502 结束。字符集不同时，PL/SQL 看到的是字节数乘以字符宽度，值被截断后返回，指示变量为 0。
- Oracle 共享块的游标：以更大的绑定解析的子游标（另一字符集，或 旧版 Cobaltite 的 CHAR(2000)）保留其大小，之后表即使得到较短的值也会报 ORA-06502“host bind array too small”。这也属于这一点。
- 拒绝处：静态的块或 CALL、带或不带宿主表的动态 SQL 块，以及按每个元素执行一次的块。语句执行后：文本为缓冲区或宿主绑定数组太小（英文或日文）的 ORA-06502，Cobaltite 无法把它与块自身变量太小区分；其他 ORA-06502（如 TO_NUMBER 的）进入 SQLCODE；其他语言的 ORA-06502 被拒绝，因为无法判断是哪一种。语句执行前：字符集不同且语句可能给这种变量赋值时，因为截断不留痕迹。
- 块可能给绑定变量赋值的地方：`:=`、`INTO`、`OUT`，以及 PL/SQL 中调用的参数，因为文本看不出其形参的方向。块内 SQL 语句中的调用不会赋值，如查询里的 `ANY_VALUE(:A)` 或 `F(:A)`："PL/SQL functions referenced by SQL statements must not contain the OUT parameter"（ORA-06572，Database Error Messages 19）。但其中写在另一个名字的括号里的调用，如 `ARR(F(:A))`，仍算作可能赋值，因为这个名字可能是 PL/SQL 的集合，而集合下标里的调用可以赋值（在 Oracle Database Free 23.26.4 上实测，测试 `an_index_in_a_statement_of_sql_of_a_block_is_of_plsql`）。`EXECUTE IMMEDIATE` 和 `OPEN` 的 `USING (:A)` 不是调用。测试：`binds_a_block_may_give_values_guid_edb24807`，Java 为 `binds_a_block_may_give_values_in_java_guid_edb24807`。
- 测试：`a_longer_value_for_a_charf_table_in_a_block_usq051`、`a_longer_value_by_call_usq051`、`a_longer_value_by_dynamic_sql_usq051`（含 TO_NUMBER 和法语）、`a_longer_value_by_dynamic_sql_with_arraylen_usq051`、`a_longer_value_by_dynamic_sql_once_for_each_element_usq051`（tests/oracle.rs，两个级别、两种字符集），`a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f`（description），`a_longer_value_for_a_charf_table_in_a_block_guid_edb24807`（登记表）。
- PL/SQL 解释器以同样方式绑定这种变量或元素，同样以 ORA-06502 结束块，所以 `plsql = "interpreter"` 时这一点也相同。对元素，其文本为“character string buffer too small”，而数据库为“host bind array too small”。
  - 解释器按数据库字符集计算 CHAR 的字节数（PL/SQL Language Reference 23，3-1、4-23）；没有 `connect` 时它代表 AL32UTF8 的数据库（[interpreters.md](using/input/interpreters.md#plsql-解释器)）。
  - NLS_LANG 与数据库为同一字符集（都是 AL32UTF8，或都是 JA16SJIS）时，与 Oracle 一样不属于这一点：块照常执行，块给这种变量的值按该字符集补齐到项目的字节数（JA16SJIS 下 PIC X(4) 中的 U+30A2 为 X'8341' 加两个空格）。
  - NLS_LANG 与数据库字符集不同时，默认级别下这一点在语句执行前拒绝，`measured` 时由解释器拒绝，因为它不知道 Oracle 此时给 PL/SQL 的较大尺寸。
  - 测试：`charf_host_variables_by_the_interpreter_guid_c6e97cc3`（cobaltite-interp，两个级别、两种字符集），`the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3`（tests/oracle.rs），`a_charf_given_a_value_with_the_interpreter_at_this_database_t0391`（tests/oracle_sjis.rs，NLS_LANG 与数据库都是 JA16SJIS），`a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455`（cobaltite-description）。
- Java 在块中以自己的 CHAR 和 CHAR 的表处理，同样属于这一点。尚未：NLS_LANG 与数据库的字符集不同时它拒绝，`measured` 时也一样，因为那里绑定的大小不可知；CALL 可能给这种标量赋值时也拒绝（[java.md](translation/java.md)）。
- 检索记录见 [evidence.md](evidence/sql.md) 的“Pro\*COBOL：PL/SQL 块中的 CHARF，USQ051”一节。

`USQ052`：Pro\*COBOL 的 EXEC SQL 块中，字面量中的制表符，或 Micro Focus 移到 8 列以外制表位的制表符。一般情况下，制表符移到下一个 8 列的制表位，与 Oracle 的示例 LOBDEMO1.PCO 相同（GUID-F7E1C804）。Micro Focus（SOURCETABSTOP，HRCDRHCDIRCE）和 `cobc` 3.2（实测）用空格填充制表符，字面量中也一样，而没有手册说明先读取该行的 Pro\*COBOL 是否也这样做。因此在所有方言中，字面量中的制表符默认被拒绝；使用方言 MF 时，SOURCETABSTOP 或 NOSOURCETABSTOP 给出其他制表位的制表符也被拒绝。拒绝发生在读行时，在任何执行之前。

- `measured`：预编译器没有可实测的来源（scope `SQL`），所以拒绝。
- `unguaranteed`：值为 `compiler-tab-stops`。该行按编译器读取任何行的方式读取，程序运行并给出该点的警告：
  - MF：按 SOURCETABSTOP 读取，NOSOURCETABSTOP 时制表符占一列；
  - GC：用空格填充到下一个 8 列（或 `--tab-length`、`--tab-stops`）的制表位，与 `cobc` 3.2 对其制表位的做法相同；
  - IBM 和默认方言：字面量中的制表符保持为 x"09"。
- 项目用 `[unspecified]` 给出级别。
- Java：`cobaltite java` 以同样方式读行，拒绝和警告都相同。
- 测试：`tab_in_a_line_of_a_block_is_point_usq052_hrcdrhcdirce`（crates/cobaltite-rules），`pro_cobol_tab_in_a_literal_usq052_hrcdrhcdirce` 和 `pro_cobol_tabs_go_to_stops_of_8_columns_lobdemo1_guid_f7e1c804_guid_0499c071`（apps/cobaltite-cli/tests/input.rs）。
- 怎么办：[EXEC SQL 行中的制表符](using/input/procobol-options.md#procobol-tab)。检索记录见 [evidence.md](evidence/sql.md#procobol-tab-in-sql-text)。

`USQ053`：在小端规则下，EXEC SQL VAR ... IS VARCHAR、VARRAW、LONG VARCHAR 或 LONG VARRAW 的长度字段是 COMP、BINARY 或 COMP-4 项（在那里是大端）或位于其中；以及 Method 4 中 `CALL "SQLADR"` 的缓冲区是以这样一个 2 或 4 字节的项开头的组。Method 4 的指示变量（该 CALL 把其地址放入 SELDI 或 BNDDI）是这样的项或以这样的项开头的组时也一样（10.2，11-3）。SQLLIB 按机器的字节序读它们（Programmer's Guide 19c，F.1.2，GUID-5EBBE48C）；没有手册说明不给出选项 COMP5 时预编译器是否把这样的项变成 COMP-5。给出 [COMP5=YES](using/input/procobol-options.md#procobol-comp5) 时，该选项涉及的项就是 COMP-5，可以运行（Getting Started for Windows 10.2，2-2）。在所有级别下都在程序运行之前被拒绝。

- `measured`：预编译器没有可实测的来源（scope `SQL`）。`unguaranteed`：没有登记值。
- 用 COMP-5，或像附录 F 构建程序那样用 `MAKESYN "COMP-5" = "COMP"`（GUID-68A666E6），该项就是小端，程序可以运行（[sql.md](using/input/sql.md)）。
- 测试：`var_length_field_big_endian_usq053_guid_5ebbe48c`（crates/cobaltite-interp/tests/sql/cases.rs：默认级别、`unguaranteed` 和 `measured`；BINARY、COMP-4、只占长度字段一部分的项，以及 `$SET MAKESYN "COMP-5" = "COMP"` 下的 COMP 长度项，后者可以运行）；`CALL "SQLADR"` 的缓冲区见 `oracle_method_4_length_fields`，指示变量（项和组，以及可以运行的 COMP-5 和 MAKESYN）见 `oracle_method_4_indicators_big_endian_usq053_11_3`（同样三个级别）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol-var-length-field-byte-order)。

`USQ054`：EXEC SQL VAR 给出 VARCHAR、VARRAW、LONG VARCHAR 或 LONG VARRAW 的组，不是“按机器字节序的 2 或 4 字节二进制长度项后跟文本”：只有一个项、有三个或更多项、第一个项不是二进制项、字节数不同或不按机器字节序。指南只描述由长度字段和文本字段组成的组（Programmer's Guide 10.2，4-35；19c，4.1.2.11，GUID-98DB158D，以及 4.1.2.19，GUID-967EC0BE）。默认在程序运行之前拒绝，IBM 和 Micro Focus 规则下相同。

- `measured`：预编译器没有可实测的来源（scope `SQL`）。`unguaranteed`：`raw-bytes`，按组的字节原样处理，长度字段和文本都是如此，因为 VAR 按地址指定宿主变量（19c，VAR，4-38、4-39）。
- 测试：`var_group_of_another_shape_usq054`（crates/cobaltite-interp/tests/sql/cases.rs，Java 运行时也运行：一个项的组、两个文本项、三个项、VARCHAR 下的 4 字节项和 LONG VARCHAR 下的 2 字节项，IBM 和 Micro Focus 规则，默认级别、`measured` 和 `unguaranteed`）和 `var_group_of_another_shape_guid_98db158d`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol-var-length-field-byte-order)。

`USQ057`：Pro*COBOL 程序查看 SQLCA 的 SQLERRD(1)、(2)、(4) 或 (6)，或以非数字下标查看 SQLERRD；通过该存储区的其他名称查看也算，但只整体移动或传递 SQLCA 不算。各版手册对这四个字段都说 "This field is reserved for future use"（Programmer's Guide 19 与 23，8.3.4.5，p. 8-9；日文版 GUID-FC85E714；8.0.5 至 26 及 Precompilers 1.8 相同），没有一处说明 SQLLIB 在其中留下什么。默认在程序运行前拒绝，没有自己语句的程序也一样。

- `measured`：预编译器没有可测量的来源（scope `SQL`；Pro*C 也不是来源），因此拒绝。
- `unguaranteed`：取值 `zero`；每条语句在这四个字段中留下 0，并给出该点的警告。
- 不属于该点：只给其中一个字段赋值的程序（`MOVE 0 TO SQLERRD(1)`），以及移动整个 SQLCA 的程序；这样的移动按原样带走四个字段中的内容。SQLERRD(3) 和 SQLERRD(5) 是别的字段。
- Pro*COBOL 的 SCROLL 游标不再碰到 Db2 关于 SQLERRD(1)、SQLERRD(2)（游标行数）的拒绝，那只适用于 Db2。
- 测试：`sqlerrd_reserved_for_future_use_usq057`（crates/cobaltite-interp/tests/sql/cases.rs，Java 运行时也运行：SQLERRD(1)、(2)、(4)、(6) 和变量下标，在默认级别、`measured`、`unguaranteed` 下，MODE=ORACLE 与 ANSI，SCROLL 游标，只写和 SQLERRD(3)）和 `sqlerrd_reserved_for_future_use_guid_fc85e714`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 检索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ055`：不带 AUTOCOMMIT（也不带 TRANSACTION=AUTO 或 ESQLVERSION=2.0）经 ODBC 运行的 OpenESQL 正常结束，而还有没被 COMMIT 或 ROLLBACK 结束的修改。INIT=PROT 只在异常结束时回滚（ibk1742952485065），没有页面说正常结束时怎样；与 `USQ058` 一样，各页面指向回滚。Cobaltite 在每个级别都回滚这些修改；默认级别下运行随后以该点的错误结束，错误中列出连接名。

- `measured`：Micro Focus（范围 `MF`）没有可实测的来源，因此拒绝。
- `unguaranteed`：取值 `rollback`；运行正常结束，并给出该点的警告。
- 测试：`a_run_of_openesql_which_ends_in_a_transaction_ibk1742952485065`（crates/cobaltite-rules）、`a_run_which_ends_in_a_transaction_through_odbc_usq055`（crates/cobaltite-interp/tests/sql，经 `tools/odbc-test.sh` 用 PostgreSQL：两个级别，并确认这些行没有提交）；`what_a_run_changed_through_odbc_usq055`（对 PostgreSQL 来说，没有匹配行的 UPDATE 和 DELETE 以及查询不算修改，调用写入函数的查询算修改，两个级别）；`what_a_run_may_have_changed_through_odbc_usq055`（无法询问的种类，两个级别）。
- 什么算修改：以 PostgreSQL 的回答为准（`txid_current_if_assigned`）；其他种类中，最后一次 COMMIT 或 ROLLBACK 之后的每条语句都可能修改了行，消息会这样说明。
- 检索记录在 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ058`：不带 AUTOCOMMIT 经 ODBC 运行的 OpenESQL 对一个还有未被 COMMIT 或 ROLLBACK 结束的修改的连接执行 DISCONNECT 或 CONNECT RESET。DISCONNECT（iij1742952484981）和 CONNECT（bcj1764777205979）都没有说这些修改被提交还是回滚。有页面说没有 COMMIT 的修改不会保存，但没有指明由哪条语句结束它们（sbt1742952477048）；有一个示例只有在修改保留时才有意义（bmh1742952517431）（[证据](../evidence/sql.md#openesql-open-transaction-at-disconnect)）。默认在结束任何连接之前拒绝；`unguaranteed` 级别下回滚这些修改。在该语句之前执行 COMMIT 或 ROLLBACK，或使用 `SQL(AUTOCOMMIT)`，就没有这样的修改。

- `measured`：Micro Focus（范围 `MF`）没有可实测的来源，因此拒绝。
- `unguaranteed`：取值 `rollback`；先回滚这些修改，再断开连接，并给出该点的警告。
- 测试：`connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237`（crates/cobaltite-rules）、`connect_reset_with_changes_through_odbc_usq058`（crates/cobaltite-interp/tests/sql，用 PostgreSQL：两个级别，确认行没有提交，没有匹配行的 UPDATE 之后的 RESET 不是该点）。
- 检索记录在 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ059`：OpenESQL 的 SQLCODE -19701 或 -19702 之后 SQLERRMC 中的文本。页面为每个代码各给出两个文本，"NULL connection name" 或 "Connection name not found"，以及 "Connection name not found" 或 "Attempt to close non-existent connection"（hqm1742952528237），没有说什么时候出现哪一个。程序在此后查看 SQLERRM、SQLERRML 或 SQLERRMC 的地方到达该点并结束，在 SQLCA 的副本中查看也一样；在那之前继续执行（[整个 SQLCA](using/input/sql.md#整个-sqlca)）。

- `measured`：Micro Focus（范围 `MF`）没有可实测的来源，因此拒绝。
- `unguaranteed`：取值 `by-statement`：没有连接时的语句是 "NULL connection name"，没有连接时的 CONNECT RESET 或 DISCONNECT 是 "Attempt to close non-existent connection"。
- 测试：`connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237`（crates/cobaltite-rules）、`texts_of_minus_19701_and_19702_through_odbc_usq059`（crates/cobaltite-interp/tests/sql：不用数据库的 -19701，用 PostgreSQL 的 -19702，两个级别）、`statements_without_a_connection_through_odbc_hqm1742952528237`（同上：DISCONNECT 的 -19702，两个级别）。
- 检索记录在 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ063`：经 ODBC 的 OpenESQL 用 EXECUTE 执行一个返回结果集的已准备语句。页面只说这样的语句不能用 EXECUTE 执行（xhp1742952515067、jmt1742952515913），没有说执行时会怎样。默认在驱动执行之前拒绝。

- `measured`：Micro Focus 没有可以实测的来源（作用域 `MF`），因此拒绝。
- `unguaranteed`：值为 `discarded`；结果集被丢弃，若它给出了行则 SQLCODE 为 +1，与 EXECUTE IMMEDIATE 相同（ezh1742952515167），并给出该点的警告。
- 测试：`dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913`（crates/cobaltite-rules）、`execute_of_a_query_through_odbc_usq063`（crates/cobaltite-interp/tests/sql，使用 PostgreSQL：两个级别）。
- 搜索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ064`：经 ODBC 或使用答案 `other-sql` 的 OpenESQL 动态 SQL 含有页面说它不能含有的内容，而页面没有说此时会怎样。默认在询问驱动或采用 `other-sql` 之前拒绝。

- 情形：PREPARE 的文本含有 SELECT INTO、宿主变量或注释（jmt1742952515913）；EXECUTE IMMEDIATE 的文本含有 SELECT INTO、宿主变量或参数标记（ezh1742952515167）；EXECUTE 或已准备语句的游标的 OPEN 中 USING 的宿主变量个数与参数标记个数不同（xhp1742952515067、xth1742952515813）。
- SQLCODE 列表有 -19199 "ESQL Keyword(s) detected in PREPARE/EXECUTE IMMEDIATE statement" 和 -19313 "Too few host variables"（hqm1742952528237），但没有列出关键字，也没有说何时给出。
- `measured`：Micro Focus 没有可以实测的来源（作用域 `MF`），因此拒绝。
- `unguaranteed`：值为 `as-written`；文本和宿主变量原样交给驱动，并给出该点的警告，程序得到驱动的回答，或 `other-sql` 所说的值。
- 测试：`dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913`（crates/cobaltite-rules）、`dynamic_sql_through_odbc_usq064`（crates/cobaltite-interp/tests/sql，使用 PostgreSQL：每种情形两个级别）、`dynamic_sql_with_other_sql_usq064`（同处，使用答案）。
- 搜索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ065`：经 ODBC 的 OpenESQL 在当前连接不是 PREPARE 准备语句时的连接时，执行 EXECUTE 或打开已准备语句的游标。没有页面说明它在两者中的哪一个上运行：只有用 `AT` 声明的游标会切换到其连接（DECLARE CURSOR，HRDBRHESQL08）。由于没有记录值，在所有级别都在询问驱动之前拒绝。

- 测试：`sql_points_are_refused_at_every_level`（crates/cobaltite-rules）、`prepared_at_another_connection_through_odbc_usq065`（crates/cobaltite-interp/tests/sql，使用 PostgreSQL：OPEN 和 EXECUTE，默认和 `unguaranteed`；在 PREPARE 的连接上两者都运行）。

`USQ074`：经 ODBC 的 OpenESQL 的 DESCRIBE、DESCRIBE CURSOR 或 PREPARE INTO 遇到手册没有给出 SQLTYPE 或 SQLLEN 的列，以及 DESCRIBE BIND VARIABLES FOR 遇到没有页面给出 SQLNAME 的参数。SQLDA 页面列出了 SQLTYPE 的值（HRDBRHESQL18），DESCRIBE 语句页面只给出整数和 DECIMAL 的 SQLLEN（BKDBDBDATAS022）。

- 未决：BIGINT 的 SQLLEN（页面写的是 "1, 2, 4, or 18"）；日期、时间、时间戳的 SQLLEN；浮点列和长列；驱动以 Unicode 给出的列（`SQL_WCHAR` 等）；驱动不知道能否为 NULL 的列；DESCRIBE BIND VARIABLES FOR 的输入参数的 SQLNAME（HRDBRHESQL0C、HRDBRHESQL18）；对 DESCRIBE CURSOR，PostgreSQL 中没有声明精度的 NUMERIC，或驱动不说明是否声明了精度的 NUMERIC 的精度和小数位。SQLLEN 应为结果的精度和小数位（BKDBDBDATAS022），而驱动给出其默认值 28 和 6，或者到目前为止读取的行的值。在查询中用 `CAST` 转换为有精度的 NUMERIC 即可解决。
- 默认：在写入 SQLDA 之前拒绝。
- `unguaranteed`：值为 `by-name`，并给出该点的警告。取与 ODBC 类型同名的 SQLTYPE（ESQL-BIGINT 492、ESQL-REAL 482、ESQL-DOUBLE 480、ESQL-LONGVARCHAR 408、ESQL-WCHAR 1080、ESQL-WVARCHAR 1090、ESQL-WLONGVARCHAR 1100）；SQLLEN 对 BIGINT 为 8，REAL 为 4，DOUBLE 为 8，字符和字符形式的日期时间为列长，记录形式为 6、6、16；不知道能否为 NULL 时取奇数 SQLTYPE；参数的 SQLNAME 取其位置，与派生列相同（HRDBRHESQL18）；对这样的 NUMERIC，取驱动此刻给出的值。
- 测试：`dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913`（crates/cobaltite-rules）、`sqlvars_of_odbc_types_hrdbrhesql18`（crates/cobaltite-description）、`describe_through_odbc_usq074_usq075`（crates/cobaltite-interp/tests/sql，使用 PostgreSQL：BIGINT 和 DATE，默认和 `unguaranteed`）、`describe_bind_variables_through_odbc_hrdbrhesql0c`（同上，参数的 SQLNAME）、`describe_cursor_of_a_numeric_through_odbc_usq074_bkdbdbdatas022`（同上，NUMERIC）、`precision_of_a_numeric_through_odbc_bkdbdbdatas022`（crates/cobaltite-description）。

`USQ075`：既没有 `BEHAVIOR`，也没有 `DESCRIBEDTCHAR` 或 `DESCRIBEDTREC` 时，OpenESQL 的 DESCRIBE 或 PREPARE INTO 遇到日期、时间或时间戳列。各页面对默认值说法不一。

- DESCRIBE（HRDBRHESQL0C）和 DESCRIBEDTREC（GUID-D9FDAD96）说默认是记录形式。
- BEHAVIOR（HRDBRHSQLO08）说其默认是 `BEHAVIOR=OPTIMIZED`，而 DESCRIBEDTCHAR（GUID-158F8CE2）说 `BEHAVIOR=OPTIMIZED` 会设置 `DESCRIBEDTCHAR`。
- 默认：在写入 SQLDA 之前拒绝。`unguaranteed`：值为 `records`（ESQL-DATE-REC 386、ESQL-TIME-REC 390、ESQL-TIMESTAMP-REC 394），并给出该点的警告。
- 测试：同 `USQ074`；有 `DESCRIBEDTREC` 或 `DESCRIBEDTCHAR` 时不会遇到该点。
- 搜索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ072`：OpenESQL 用 SET CONNECTION 指定一个不是任何连接的名称，或者语句的 `AT` 是这样的名称。页面对程序 "refers to a connection which does not exist" 的情况同时给出 -19701 和 -19702，两者的两种文本中都有 "Connection name not found"，没有说出现哪一个（hqm1742952528237）。默认在任何东西执行之前拒绝。

- Visual COBOL 3.0 到 12.0（yfj1742952516683、HRDBRHESQL0W）和 Enterprise Developer 2.1 到 11.0 的 SET CONNECTION 页面没有提到任何错误。
- `measured`：Micro Focus 没有可以实测的来源（作用域 `MF`），因此拒绝。
- `unguaranteed`：值为 `minus-19701`；SQLCODE 为 -19701 "Connection name not found"，并给出该点的警告，因为 -19702 的另一种文本是关于关闭连接的。当前连接保持不变。
- 测试：`set_connection_to_no_connection_of_openesql_yfj1742952516683`（crates/cobaltite-rules）、`set_connection_through_odbc_yfj1742952516683`（crates/cobaltite-interp/tests/sql，使用 PostgreSQL：在任何 CONNECT 之前和之后，两个级别）。
- 搜索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ079`：经 ODBC 的 OpenESQL 的 `SCROLL` 或 `OPTIMISTIC` 选择驱动程序的哪一个选项。`SCROLL` “selects a scroll option, other than FORWARD, that is supported by the driver”，`OPTIMISTIC` “selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by the driver”（DECLARE CURSOR，Visual COBOL 12.0 的 vrs1742952484075）。驱动程序支持多个时，没有页面说明选哪一个。

- 在 `OPEN` 时遇到：DECLARE CURSOR 的 `SCROLL` 或 `OPTIMISTIC`、`RO_CURSOR=SCROLL`、`UPD_CURSOR=SCROLL` 或 `UPD_CONCURRENCY=OPTIMISTIC`。psqlODBC 有 `KEYSET` 和 `STATIC`，所以 `SCROLL` 会遇到；它只有 `OPTCC`，所以 `OPTIMISTIC` 不会。
- 默认：在查询执行之前拒绝。`measured`：Micro Focus 没有可以实测的来源（作用域 `MF`），因此拒绝。
- `unguaranteed`：值为 `first-supported`，并给出该点的警告：取驱动程序支持的 `KEYSET`、`STATIC`、`DYNAMIC` 中的第一个，`OPTCC` 先于 `OPTCCVAL`。
- 不属于该点：驱动程序只支持其中一个时采用它；一个也不支持时，每个级别都拒绝。
- 测试：`scrollable_cursors_through_odbc_wyi1742952484157`（crates/cobaltite-interp/tests/sql，使用 PostgreSQL：`SCROLL`，默认、`measured` 和 `unguaranteed`）、`scroll_and_optimistic_options_through_odbc_vrs1742952484075`（crates/cobaltite-description：两者的选择）、`option_of_the_driver_of_openesql_vrs1742952484075`（crates/cobaltite-rules）。
- 检索记录见 [evidence.md](evidence/sql.md#openesql-cursor-options-t0539)。

`USQ076`：Pro*COBOL 程序查看 SQLERRD(5)（解析错误的偏移），而手册没有确定其中的值。手册在 "the SQL statement" 中计算偏移，并规定没有解析错误的语句之后为 0（Programmer's Guide 19，8.3.3.4 "Parse Error Offset"，p. 8-7 与 8-8）。凡是这能确定的地方，Cobaltite 都设置 SQLERRD(5)；以下三种情况判定该点。拒绝时，该语句之后 SQLERRD(5) 的值未知：程序继续执行，在查看它的地方结束，也包括在整个 SQLCA 的副本中查看；`run`、编译后的程序和 Java 相同（[整个 SQLCA](using/input/sql.md#整个-sqlca)）。三种情况：

- 手册没有说 Oracle 会解析的语句："Statements parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT"（10.2，8-20），以及 `USQ028` 的其他语句（CLOSE、DESCRIBE、LOB 语句等）。这时 Oracle 或 SQLLIB 是否设置 SQLERRD(5) 不得而知。
- 数据库给出的解析错误偏移是在另一个文本中计算的，而不是程序中的语句本身，例如宿主变量作为绑定变量发送：没有手册给出预编译器发给 Oracle 的文本，而 ODPI-C 的偏移按客户端发送的文本的字节计算。
- 数据库没有给出偏移的错误：SQLLIB 的错误、宿主表的错误（其偏移是行的偏移）或 PL/SQL 解释器的错误。
- `measured`：预编译器没有可测量的来源（scope `SQL`），因此拒绝。
- `unguaranteed`：取值 `database-or-zero`；取数据库给出的偏移，没有给出时取 0，并给出该点的警告。
- 不属于该点：不查看 SQLERRD(5) 的程序；在值已知的地方它会被设置，否则保持原样。使用应答时，没有 `parse-offset` 的错误会拒绝查看 SQLERRD(5) 的程序（[SQL](using/input/sql.md)）。
- 测试：`sqlerrd5_parse_error_offset_8_3_3_4_usq076`（crates/cobaltite-interp/tests/sql/cases.rs，Java 运行时也运行：有无 `parse-offset` 的应答，FETCH、CLOSE 和 COMMIT 在默认级别、`measured`、`unguaranteed` 下，OPEN，只写，MODE=ORACLE 与 ANSI，在查看处结束）、`sqlerrd5_through_the_sqlca_8_3_3_4_usq076`（同一文件：MOVE SQLCA 后查看副本；Java 尚未支持，它在 MOVE 处结束）、`parse_error_offset_8_3_3_4_usq076`（crates/cobaltite-rules/tests/unspecified_sql.rs）和 `parse_error_offset_in_sqlerrd5_8_3_3_4`（apps/cobaltite-cli/tests/oracle.rs，连接数据库，`run` 与 Java：静态 DELETE 和 EXECUTE IMMEDIATE 的 ORA-00942，带绑定变量的 DELETE（之后查看 SQLERRD(5) 时被拒绝），CONNECT 和 COMMIT）以及 `parse_error_offset_without_offset_8_3_3_4_usq076`（同一文件：宿主表的 INSERT 和由 PL/SQL 解释器执行的块，即没有偏移的错误，在默认级别、`measured` 和 `unguaranteed` 下）。
- 被拒绝的语句之后，文件语句只使用其文件的存储。OPEN、WRITE 和 CLOSE 继续执行，程序在读取 SQLERRD(5) 处结束，WRITE ... ADVANCING SQLERRD(5) LINES 也是如此；`USQ035` 之后相同（`file_statements_after_sqlerrd5_not_known_8_3_3_4_usq076`，crates/cobaltite-interp/tests/sql/cases.rs，Java 运行时也运行它）。其字节用作 RELATIVE KEY、RECORD VARYING DEPENDING ON 的数据项或 ASSIGN TO DYNAMIC 的数据项时，程序在读取它们的文件语句处结束（`file_statements_reading_sqlerrd5_not_known_end_there_8_3_3_4_usq076`，同一文件）。其他文件语句 READ、REWRITE、DELETE、START、SORT、RELEASE、RETURN 和报表行也继续执行（`file_statements_go_on_while_a_parameter_is_not_known`，同一文件）。
- 仅有 EXEC SQL INCLUDE SQLCA 不算查看 SQLERRD(5)：只带它的程序继续执行，而查看 SQLERRD(5) 的程序在默认级别和 `measured` 下于查看处结束，编译后也一样（`parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076`，apps/cobaltite-cli/tests/compile.rs）。
- 在 Java 中，Java 运行时以另一种文本发送的语句（它会包装的块、作为字节发送的绑定变量、带 LONG 列的查询）出错后，若程序查看 SQLERRD(5)，则以 "not supported in Java yet" 拒绝。
- 检索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ118`：Pro*COBOL 程序在语句失败之后查看 SQLERRD(3)（处理的行数）。手册称它为 "undefined, with one exception"，例外是表操作中的错误（Programmer's Guide 10.2，8-9；23，8-9）。手册中有一个段落在 DELETE 出错之后检查它（10.2，8-13；23，8-15），但没有说明它的值。`USQ119`：在正常结束的 CALL、CREATE MATERIALIZED VIEW ... AS SELECT 或 EXPLAIN PLAN 之后查看它，而各版手册都没有说明哪些行计入。

- 拒绝时，该语句之后 SQLERRD(3) 的值未知：程序在查看它的地方结束，编译后的程序也一样（[出错之后的 SQLERRD(3)](using/input/sql.md#出错之后的-sqlerrd3)）。
- `measured`：预编译器没有允许测量的来源（范围 `SQL`），因此拒绝。
- `unguaranteed`：`zero`；只要程序在任何地方查看该字段，每条这样的语句都会给出警告：失败的语句没有改变任何内容，而手册没有提到其他语句的行。
- 不属于这两个点：ORA-01405（`USQ032`）和宿主表的 SQL-02112（`USQ035`）；宿主表的错误，其之前的行数已知，或需要应答中的 `row-count` 或 `rows`；CREATE TABLE ... AS SELECT，它计入处理的行数（Pro*COBOL 10.1 和 11.1 的 README，bug 414298），需要应答中的 `row-count`；不处理行的语句，值为 0；只给 SQLERRD(3) 赋值的程序。
- 只由 SQLLIB 执行的语句，如描述符和 LOB 的语句以及 ALLOCATE，保持原有的值：它们属于哪一个点尚未确定。
- 测试：`rows_processed_after_a_failure_are_undefined_8_9_usq118`、`rows_processed_by_call_and_create_as_select_8_9_usq119` 和 `rows_processed_after_a_definition_statement_a_reading_the_manuals_do_not_tell`（crates/cobaltite-interp/tests/sql/cases.rs，Java 运行时也执行：所有级别）、`rows_processed_not_known_stop_a_compiled_program_8_9_usq118_usq119`（apps/cobaltite-cli/tests/compile.rs）、`sqlerrd3_not_known_usq118_usq119`（登记表）。
- 查找记录在 [evidence.md](../evidence/sql.md#procobol-exec-sql-points)。

`USQ056`：由 PL/SQL 解释器或数据库执行的 PL/SQL 块给文本绑定变量一个比客户端绑定更长的值，且 NLS_LANG 与数据库字符集不同。两者都把这种变量绑定为按传入值确定大小的 VARCHAR2，`PIC X` 的声明长度更长时则按声明长度（最多 32767 字节）：其字节能放进 NLS_LANG 字符集的 8191 个字符时为 8191 个字符，否则为 32767 字节，再否则为 ODPI-C 的动态缓冲区，数据库把它当作 LONG，解释器则拒绝；没有手册写明 PL/SQL 给它多大，也没有写明更长的值会怎样（OCI Programmer's Guide 19c，GUID-2A4C92CD）。默认拒绝，在块之后、任何宿主变量得到值之前；`measured` 时按 Oracle Database Free 23.26.4 的做法截断，并给出指明这一点的警告。

- 在 AL32UTF8 和 JA16SJIS 的数据库上、NLS_LANG 取各字符集时于 Oracle Database Free 23.26.4 实测：值截断为客户端绑定字节数以内的整字符（JA16SJIS 为 16382 字节，US7ASCII 为 8191），不报错（[interpreters.md](using/input/interpreters.md#plsql-解释器)）。
- 经由数据库本身时（`plsql = "database"`），Cobaltite 只看到 Oracle 返回的值。字节数多于该变量的客户端绑定减去一个 NLS_LANG 字符的值（US7ASCII 下，传入值和 `PIC X` 的声明长度都在 8191 字节以内时多于 8190 字节，其中之一更长时多于 32766 字节）可能是截断后的值，因此是这一点，在块之后判断；更短的值没有被截断，照常执行。传入值超过 32767 字节的变量使用动态缓冲区，块给的值完整返回，永远不是这一点（tests/oracle.rs 的 `a_text_bind_sized_to_its_value_guid_2a4c92cd` 中 40000 字节的 `give`；Java 在这样的块执行前拒绝）。`measured` 时取 Oracle 返回的值。
- Java 做法相同：JDBC 驱动返回完整的值，Java 先按 OCI 的做法截断（NLS_LANG 没有的字符按其替换字符的 1 个字节计），再由这一点判断。块中文本的局部变量具有经由 OCI 时 PL/SQL 的字节数，所以更长的值在 Java 中同样以 ORA-06502 结束；过程给出的值超过这些字节的 CALL，run（ODPI-C 给出 DPI-1037 和 ORA-01406）和 Java 都以相同的消息拒绝。
- 块中 VARCHAR2 宿主表的元素同样是这一点。数据库路径把它们绑定为 VARCHAR2(8000) 的 PL/SQL 表，元素或其声明长度需要更多时为 32767 字节；NLS_LANG 为其他字符集时，Oracle 把更长的元素无错截断为 NLS_LANG 最宽字符的 8000 倍字节内的完整字符（US7ASCII 为 8000 字节，JA16SJIS 为 16000，UTF8 为 24000，AL32UTF8 为 32000）；字符集相同时不截断。与其绑定一样长的元素在块之后成为这一点，run 和 Java 相同（`a_text_bind_cut_in_a_host_table_usq056_t0535`，tests/oracle.rs，两个级别）。解释器给元素同样的大小，并同样截断（`a_text_bind_cut_in_a_host_table_usq056`，cobaltite-interp，两个级别）。
- `unguaranteed`：没有选择。
- 因这一拒绝而结束的运行不再提交任何东西：块执行过的 SQL 与其他拒绝一样回滚，除非块自己已经提交。
- 测试：`a_text_bind_cut_usq056` 和 `a_text_bind_cut_once_for_each_element_usq056`（cobaltite-interp，两个级别；后者是对主机表每个元素各执行一次的动态 SQL），`a_text_bind_cut_by_the_interpreter_usq056`（tests/oracle.rs，两个级别，并确认拒绝后块插入的行没有保留），`a_text_bind_cut_usq056_with_the_database_t0506`（tests/oracle.rs：数据库路径下 8192 和 8191 字节的两个级别，也包括带主机表的块和 CALL，8190 字节不拒绝，超出 PL/SQL 绑定的 CALL；run 和 Java），`a_text_bind_of_a_block_has_the_declared_length_t0571`（tests/oracle.rs：给 `PIC X(32767)` 32767 字节，两个级别，run 和 Java），`a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd`（cobaltite-java：大小与 Java 的检查），`a_text_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd`（登记表）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol-a-text-bind-cut-usq056-t0455-2026-12-25)。
`USQ068`：经由数据库（`plsql = "database"`）执行的 PL/SQL 块给国家字符绑定变量（PIC N）一个比客户端绑定更长的值。传入值能放进时，数据库路径把它绑定为连接的 UTF-8 中 8191 个字符的 NVARCHAR2，即 32764 字节，否则放在 ODPI-C 的动态缓冲区中；没有手册说明它有多大、更长的值会怎样（OCI Programmer's Guide 19c，GUID-2A4C92CD）。默认在块之后、任何宿主变量得到值之前拒绝；`measured` 按 Oracle Database Free 23.26.4 返回的值执行，并给出指明这一点的警告。

- 在 AL32UTF8 和 JA16SJIS 的数据库上，NLS_LANG 不设、取 US7ASCII、UTF8 和 JA16SJIS 时于 Oracle Database Free 23.26.4 实测：与文本不同，截断在所有字符集下都会发生。10922 个 U+30A2（UTF-8 为 32766 字节）无错返回为 10921 个，10923 个和 16383 个也是。只有不带 NLS_NCHAR 连接的 US7ASCII 实测测试对 16383 个得到 10922 个；run 按 PIC N 的要求带 NLS_NCHAR AL16UTF16，在这四个字符集下都得到 10921 个。16383 个 ASCII 字符完整返回，16384 个为 ORA-06502（PL/SQL 的 NVARCHAR2 的 32767 字节）。
- Cobaltite 只看到 Oracle 返回的值。UTF-8 超过 32760 字节（绑定减去最宽字符）的值可能是被截断的，因此是这一点；更短的值没有被截断，照常执行。传入值超过 32764 字节的变量使用动态缓冲区，永远不是这一点；Java 在发送任何内容之前拒绝这样的值。
- Java 默认以相同的消息拒绝，消息写的是 32760 字节，而不是返回的长度。JDBC 驱动给 Java 完整的值，因此 `measured` 时 Java 将其截断为 UTF-8 32764 字节内的完整字符。这在 NLS_LANG 为 AL32UTF8、US7ASCII、UTF8 或 JA16SJIS 时与 run 的结果相同；NLS_LANG 为其他未实测的字符集时，Java 在块之后、任何宿主变量得到值之前拒绝该值（"not supported in Java yet"）。块中国家字符文本的局部变量是 16383 个字符的 NVARCHAR2，与经由 OCI 时 PL/SQL 的一样。
- `unguaranteed`：没有选择。
- 测试：`a_national_bind_cut_usq068_with_the_database_t0535`（tests/oracle.rs：五个 NLS_LANG 字符集下的两个级别，拒绝后块的行不保留，11000 个 ASCII 字符不拒绝；run 和 Java），`host_tables_and_national_binds_in_each_character_set_t0535`（实测，以及 Oracle 截断的每个值都被发现），`a_national_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd`（登记表）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol-host-tables-and-national-binds-cut-usq056-usq068-t0535-2026-12-25)。

`USQ060` 到 `USQ062`：数量大于 0 的 LOB COPY 和 LOAD FROM FILE，目标是以 READ ONLY 打开的表的 LOB、取得它的语句没有给其行加锁（FOR UPDATE）的 LOB，或以 READ ONLY 打开的临时 LOB。手册说这些都是错误，但没说是哪个（Pro\*COBOL Programmer's Guide 10.2，13-5、13-15），对应的 DBMS_LOB 也一样（13-4；PL/SQL Packages and Types Reference 19，DBMS_LOB，OPEN GUID-28A86576，Operational Notes GUID-04F68159）。默认拒绝；`measured` 照 Oracle Database Free 23.26.4 的做法执行并给出警告；`unguaranteed` 拒绝，因为没有登记选择。

| 点 | 语句 | Oracle Database Free 23.26.4 |
|---|---|---|
| `USQ060` | 数量大于 0 的 COPY 或 LOAD FROM FILE，目标是以 READ ONLY 打开的表的 LOB | ORA-22294 "cannot update a LOB opened in read-only mode"；LOB 保持打开、内容不变 |
| `USQ061` | 数量大于 0 的 COPY 或 LOAD FROM FILE，目标 LOB 的行未加锁 | ORA-22920 "row containing the LOB value is not locked prior to update"；LOB 内容不变 |
| `USQ062` | 数量大于 0 的 COPY 或 LOAD FROM FILE，目标是以 READ ONLY 打开的临时 LOB | ORA-24823 "The write operation is not allowed for read-only LOB"，而且先于未打开 BFILE 的 ORA-22289；LOB 保持打开、内容不变 |

- 用 DBMS_LOB.COPY 和 LOADFROMFILE（带数据库的 `run` 发送的就是它们）在 SQL\*Plus 和程序中实测，CLOB 和 BLOB 都测了。
- 实测的先后：数量 0（ORA-21560）；然后是未打开的 BFILE（ORA-22289，`USQ008`）或不存在的文件；然后是 READ ONLY；最后是加锁。以 READ ONLY 打开且行未加锁的 LOB 属于 `USQ060`。
- 源已无剩余（偏移量在其末尾之后，或源为空）时的 COPY 属于同样的点，取同样的值：手册只说到达源的末尾不是错误（13-10、13-14），而以 READ ONLY 打开的 LOB 或未加锁的行仍是错误（13-15、13-5），DBMS_LOB.COPY 在偏移量越过末尾的 ORA-22994 之前给出上述错误。从文件末尾之后的偏移量执行 LOAD FROM FILE 则先给出 ORA-22994，在所有级别都一样：Database Error Messages 给出了它（19，84-38），LOADFROMFILE 在 ORA-22294 和 ORA-22920 之前给出它。
- 同样在所有级别拒绝：取得 LOB 的语句没有给其行加锁，而事务中的另一个语句可能已给它加锁（除不带 FOR UPDATE 的查询、FETCH、CLOSE、LOB 语句、ALLOCATE、FREE、CONNECT、COMMIT、ROLLBACK、SAVEPOINT、DESCRIBE 和 PREPARE 以外的任何语句）。数据库在写 LOB 时查看行的锁，不管是哪个语句加的：不带 FOR UPDATE 取得的定位符，在对其行执行 SELECT ... FOR UPDATE 或 UPDATE 之后（无论在取得之前还是之后）可以写入，而在对另一行 SELECT ... FOR UPDATE 之后得到 ORA-22920。COMMIT 和 ROLLBACK 结束这种情况，ROLLBACK TO SAVEPOINT 不结束。只知道部分文本的动态语句算作可能加锁的语句。每个运行时上下文有自己的连接（12-6），所以按上下文和数据库分别记录。
- 对这种 LOB 的 ERASE、TRIM、WRITE 和 APPEND 没有实测，在所有级别仍然拒绝。
- 错误文本是在 NLS_LANG 为 AMERICAN 时实测的。NLS_LANG 为其他语言时 `measured` 也拒绝。
- 有 `[database]` 和 `connect` 时这些语句发往数据库，不判定任何点。
- Java 做法相同，并在运行结束时给出警告。
- 测试：`lob_read_only_and_unlocked`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：默认、`unguaranteed`、`measured`、先后顺序、源已无剩余、所有级别的拒绝、ROLLBACK、保存点、两个上下文、NLS_LANG 为 JAPANESE），`lob_lock_after_a_text_known_in_part_13_5`（同一文件），`lob_points_measured_on_oracle_free_13_14_13_16`（crates/cobaltite-rules/tests/unspecified_sql.rs），`lob_points_measured_usq060_usq061`（apps/cobaltite-cli/tests/oracle.rs：数据库、两种级别的应答、两者的 Java）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ067`：COMMIT 或 ROLLBACK ... RELEASE 之后、CONNECT 之前的语句。RELEASE "logs off the database"（Pro\*COBOL Programmer's Guide 10.2，3-11、3-12），程序在查询或修改数据之前必须登录（3-1），但没有页面说明此时语句得到什么。默认拒绝，在向应答或数据库发送任何内容之前；`unguaranteed` 让语句以 ORA-01012 结束，什么也不执行。

- 涉及的语句：到达运行时的所有语句，但 CONNECT 以及只分配、释放内存或在描述符和宿主变量之间移动值的语句除外：ALLOCATE、FREE、CONTEXT ALLOCATE、CONTEXT FREE、ENABLE THREADS 和 ANSI 动态 SQL 描述符的语句（Table E-2，E-3）。ENABLE THREADS 必须是第一个可执行语句（12-6），12-8 的示例在 CONNECT 之前执行 CONTEXT ALLOCATE。声明、WHENEVER 和 CONTEXT USE 到不了运行时。LOB 语句包括在内，FILE CLOSE ALL 也是。
- 会话按 AT 的数据库和运行时上下文区分：一个的 RELEASE 不影响其他仍已登录的会话，对它 CONNECT 即重新登录。LOB 语句也带 AT（E-42 到 E-50）；FETCH、CLOSE 和 GET NEXT RESULT SET 没有 AT，和 OPEN 一样属于其游标 DECLARE 的数据库（3-5）。
- `measured`：SQLLIB 无法在 Oracle Database Free 上实测，所以拒绝。
- `unguaranteed`：值 `ora-01012`：SQLCODE -1012，SQLSTATE 72000（Table 8-4，8-23 到 8-26），SQLERRMC "ORA-01012: not logged on"，并给出该点的警告。Oracle Database Error Messages（8.0.5 15-73，19 和 21 72-15）给它的原因是 "A host language program issued an Oracle call ... without being logged on to Oracle"。文本是 NLS_LANG 为 AMERICAN 时的；其他语言时在所有级别拒绝。
- 有数据库时和用应答时相同：什么也不发送。
- Java 做法相同，并在运行结束时给出警告。
- 测试：`statements_after_release_3_11_3_12`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：默认、`measured`、`unguaranteed`、NLS_LANG 为 JAPANESE、仍然执行的语句、AT、LOB 语句的 AT、其他数据库上游标的 FETCH 和 CLOSE、运行时上下文），`statement_after_release_3_1_3_11_3_12`（crates/cobaltite-rules/tests/unspecified_sql.rs），`a_statement_after_release_usq067`（apps/cobaltite-cli/tests/oracle.rs：数据库、两种级别、JDBC 的 Java）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ077`：Pro\*COBOL 中未打开的游标的 FETCH，以及从未打开的游标的 CLOSE。"You cannot fetch from a closed cursor"（Pro\*COBOL Programmer's Guide 10.2，5-11；E-10），但没有页面说明这样的 FETCH 得到什么。无论游标因何关闭，默认都拒绝，在交给应答或数据库之前。如果 OPEN 得到的是[预取的行](using/input/databases.md#预取的行)的错误，消息中会写明 `PREFETCH`。

- 涉及的语句：从未打开、最近一次 OPEN 失败（以前打开过也一样）、被 CLOSE 关闭，或按预编译器选项被 COMMIT 或 ROLLBACK 结束的游标的 FETCH（3-11、3-12、14-11；CWH_SQL99，11.2 What's New xxvii）；从未打开或 OPEN 失败的游标的 CLOSE。
- 有定论、不属于该点：被 CLOSE、COMMIT 或 ROLLBACK 关闭的游标的 CLOSE，MODE=ORACLE 或 ANSI13 时以 0 结束，MODE=ANSI 或 ANSI14 时以 SQL-02114、SQLSTATE 24000 结束。SQL-02114 针对 "a cursor that was already CLOSEd with MODE={ANSI|ANSI14}"，且 "A CLOSEd cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}"（Oracle Database Error Messages 19 154-2，21 158-2；G 14-22；Table 8-4，8-24；Precompilers 1.8，Table 6-4：MODE=ORACLE 时 "no error"）。
- 同样不属于该点：被 RELEASE 释放的游标（所有级别都拒绝）；被 COMMIT 或 ROLLBACK 结束的 FOR UPDATE 或用于 CURRENT OF 的游标的 FETCH，其 "Fetch out of Sequence error" 由数据库给出（3-16）；可能被 REQUEST BEGIN 或 END 结束的游标。它们取应答，或交给数据库。
- MODE=ANSI 或 ANSI14 下，从未打开的游标的 CLOSE 在所有级别都拒绝：没有页面称这样的游标为已关闭，所以 SQL-02114 和 0 都是猜测。
- `measured`：回答这些语句的 SQLLIB 无法在 Oracle Database Free 上实测，所以拒绝。
- `unguaranteed`：值 `ora-01001`，并给出该点的警告。它做 Cobaltite 以前做的事：
  - 有数据库时 FETCH 以 SQLCODE -1001、SQLSTATE 24000（Table 8-4，8-24）和 "ORA-01001: invalid cursor"（Oracle Database Error Messages 19 72-13，21 72-14）结束，由 Cobaltite 给出，不询问数据库。文本是 NLS_LANG 为 AMERICAN 时的；其他语言时该 FETCH 在所有级别都拒绝。
  - 有数据库时 CLOSE 以 0 结束。
  - 用应答时采用描述中的应答；没有应答时语句仍然需要它。
- Java 做法相同，并在运行结束时给出警告。
- 测试：`statements_on_a_closed_cursor_usq077_5_11_e_10`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：每种原因在默认和 `measured` 下、OPEN 失败、CLOSE_ON_COMMIT=YES 时的 COMMIT 和 ROLLBACK、FOR UPDATE、MODE=ORACLE、ANSI13、ANSI 和 ANSI14 下再次 CLOSE、RELEASE、`unguaranteed`），`closed_cursor_statement_5_11_e_10`（crates/cobaltite-rules/tests/unspecified_sql.rs），`statements_on_a_closed_cursor_usq077`（apps/cobaltite-cli/tests/oracle.rs，`run` 和 Java 使用数据库：默认、`unguaranteed`、NLS_LANG 为 JAPANESE）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ080`：Pro\*COBOL 在 MODE=ANSI14 或 ISO14 且未指定 CLOSE_ON_COMMIT 时，COMMIT 或 ROLLBACK 是否关闭了游标。8.0 以来每一版指南的页面都互相矛盾。该游标的下一条 OPEN、FETCH 或 CLOSE 默认被拒绝，在交给应答或数据库之前。

- 已关闭："If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed"（Pro\*COBOL Developer's Guide 26，3.6，LNPCB-GUID-F6D78EC6），ROLLBACK 也一样（3.7，LNPCB-GUID-C323E4D2）。
- 仍打开：MODE=ANSI14 设定 CLOSE_ON_COMMIT=NO（Table 14-1，LNPCB-GUID-B8F5D2F9），它只关闭 FOR UPDATE 和 CURRENT OF 的游标（14.8.6，LNPCB-GUID-839B1E64）。
- 为什么重要：对已打开的游标 OPEN 是 SQL-02117，只有打开的游标才能 FETCH 到行，对已关闭的游标 CLOSE 是 SQL-02114。
- 数据定义语句会提交，其后也一样。
- 有定论、不属于该点：
  - 对程序生效的 CLOSE_ON_COMMIT=YES 或 NO，即与 MODE 同层或更高层给出的。
  - MODE=ANSI（关闭），MODE=ANSI13 和 MODE=ORACLE（保持打开）。
  - FOR UPDATE 或 CURRENT OF 的游标，以及 WITH HOLD 的游标：两种读法一致（CWH_SQL99=NO 时的 ROLLBACK 除外，那时属于该点）。
  - COMMIT 之前已关闭的游标，或被 RELEASE 释放的游标。
- `measured`：关闭游标的是 SQLLIB 而不是数据库，Oracle Database Free 无法说明，所以拒绝。
- `unguaranteed`：值 `closed`，并给出该点的警告。Cobaltite 按第 3 章处理，与 MODE=ANSI 相同：OPEN 打开游标，CLOSE 为 SQL-02114，FETCH 属于 `USQ077`。
- Java 做法相同，并在运行结束时给出警告。
- 测试：`cursor_after_commit_with_mode_ansi14_usq080`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：COMMIT、ROLLBACK 和 CREATE 之后的 OPEN、FETCH 和 CLOSE，在默认、`measured` 和 `unguaranteed` 下，以及有定论的情况），apps/cobaltite-cli/tests/oracle.rs 中的同名测试（`run` 和 Java 使用数据库），`ansi14_close_on_commit_lnpcb_guid_f6d78ec6`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol-ansi14-close-on-commit-t0574)。

`USQ081` 到 `USQ088`：经 ODBC 的 OpenESQL 中，为放进宿主变量而截断值、宿主表以及给 `COMP-1` 的双精度数。页面说明了通常的情形，而没有规定这些。每个点在遇到的地方被拒绝，宿主变量不变；但 `USQ086` 在 `unguaranteed` 时取 0 和 00000，`USQ085` 已退役。

- `USQ081`：被截断的文本或二进制值的指示变量（The SQLCA Data Structure，Visual COBOL 12.0 的 iaf1742952518103；11.0 的 GUID-54084BF1）。
- `USQ082`：不是 ASCII 而被截断的文本，字符可能放不完整。
- `USQ083`：这种截断之后的 `SQLERRMC`，其消息本应来自驱动程序（fne1742952527671），但截断值的是 Cobaltite，不是驱动程序。程序在查看该文本的地方结束。
- `USQ084`：截断同时还有其他 SQLCODE 或警告，例如两行的 `SELECT INTO` 的 +1、`21000` 和 `SQLWARN4`，或 `FETCH` 的同一行中没有指示变量的 NULL。
- `USQ086`：放进宿主表的 `SELECT INTO` 找到的行少于它处理的元素但不为零（SELECT INTO，HRDBRHESQL0T）：没有页面给出其 SQLCODE。在 `unguaranteed` 下取 0 和 00000，没有警告；说到了 `sqlcode` 的描述中的回答保留它的结束值。`USQ085`（行更多）由页面确定，已退役（见下）。
- `USQ087`：宿主表的某一组元素发生驱动程序错误，此时之前的各组已经执行（`PARAMARRAY`，HRDBRHSQLO0V）。这些组确实已执行，因为错误只在驱动程序执行该组时才出现。
- `USQ088`：给 `COMP-1` 宿主变量的浮点列超过 `COMP-1` 的最大值（HRDBRHESQL0T：宿主变量“必须与赋给它的值兼容”）。
- 没有值：`measured` 没有来源（范围 `MF`），`unguaranteed` 没有选择，所以 `USQ081` 到 `USQ084`、`USQ087` 和 `USQ088` 在每个级别都拒绝。`USQ086` 在 `unguaranteed` 下有 0 和 00000，没有警告。
- 测试：`host_tables_through_odbc_hrdbrhesql0k` (`USQ084`, `USQ086`, `USQ087`), `texts_cut_through_odbc_iaf1742952518103` (`USQ081` to `USQ084`), `binary_columns_through_odbc_guid_54084bf1` (`USQ081`), `floating_point_through_odbc_uie1742952528511` (`USQ088`)（crates/cobaltite-interp/tests/sql/cases.rs，经 ODBC 连接 PostgreSQL，默认级别和 `unguaranteed`）；`select_into_host_tables_fewer_rows_usq086`（回答，解释器和 Java，默认、`measured` 和 `unguaranteed`）；`openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 检索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ089`：OpenESQL 放进宿主表的 `FETCH` 取到了行，但少于它处理的元素个数（表的大小和 `FOR` 中较小的一个）。FETCH（Visual COBOL 11.0 的 HRDBRHESQL0I）给出“没有更多可取的行”时为 100，`SQLERRD(3)` 是“实际取得的行数”；没有页面给出这种情况的 SQLCODE，也没有说明取到一些行之后因错误停止时表得到什么。

- 在遇到的地方、在表得到任何值之前拒绝：来自输入描述中 `OPEN` 的行时，以及经 ODBC 时行已取完或驱动程序出错时。描述中的回答用它的 `sqlcode` 给出，这时也必须给出。
- 没有值：`measured` 没有来源（范围 `MF`），`unguaranteed` 没有选择，所以每个级别都拒绝。
- 测试：`cursors_of_open_esql`（解释器和 Java），`fetch_into_host_tables_through_odbc_hrdbrhesql0i`（经 ODBC 连接 PostgreSQL）（crates/cobaltite-interp/tests/sql/cases.rs，默认级别和 `unguaranteed`）；`openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 检索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ091`：OpenESQL 的 `SET :h = OPTION ...`。页面画出了带选项和值的 `OPTION`，例如 `set :myhostvar option date EUR`，但只说明了 `CURRENT CONNECTION` 和 `CURRENT DATABASE` 给出什么（SET host_variable，Visual COBOL 12.0 的 dvh1742952516867）。宿主变量得到什么、选项是否被设置，都没有说明。

- 经 ODBC 连接数据库时遇到，不论有没有连接；在宿主变量得到任何内容之前拒绝。用描述中的回答时，由该回答给出。
- 没有值：`measured` 没有来源（范围 `MF`）。`unguaranteed` 有意不设选择：宿主变量的值只能是编造的，而选项是否被设置决定之后各语句的日期和时间如何读取，没有页面写有相近的内容。
- 测试：`set_host_variable_to_option_through_odbc_dvh1742952516867`（crates/cobaltite-interp/tests/sql），`set_option_and_get_diagnostics_of_openesql_dvh1742952516867_ykl1742952515265`（crates/cobaltite-rules）。
- 检索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ092`：OpenESQL 的 `GET DIAGNOSTICS` 在其页面没有说明之处给出什么（Visual COBOL 12.0 的 ykl1742952515265）。页面规定的部分可以运行（[openesql.md](using/input/openesql.md#通过-odbc-运行的内容)），该点是其余部分：

- 之前没有语句；
- 以错误结束的语句、`INSERT`、`UPDATE`、`DELETE`、`FETCH` 以外的语句，或结果集被丢弃的语句之后的 `ROW_COUNT`；
- SQLCODE 既不是 0 也不是驱动程序某条记录的 SQLCODE 的语句（OpenESQL 自身的错误、被截断的值、没有行）的记录，带 `ERRORMAP` 时也一样：它映射的是驱动程序的记录（"also applies to GET DIAGNOSTICS statements"，SQL Error Mapping，rzl1742952189757）；
- 不存在的记录；
- 之前的语句以 `NOT FOUND`、错误或警告结束时，`GET DIAGNOSTICS` 之后的 `WHENEVER`：`GET DIAGNOSTICS` 保留那个 SQLCODE，没有页面说明 `WHENEVER` 是否再次据此动作（11.0 的 HRDBRHESQL12）。针对其他条件的 `WHENEVER`（无论如何都不成立）和 `CONTINUE` 不会遇到该点。

`WHENEVER` 在其后，其他各项都在宿主变量得到任何内容之前拒绝。

- 没有值：`measured` 没有来源（范围 `MF`）。`unguaranteed` 有意不设选择：`ROW_COUNT`、`NUMBER`、SQLCODE 和 SQLSTATE 是程序作判断的依据，编造的值会让程序不知不觉走错路；`WHENEVER` 是否再次动作决定执行哪些段落。
- 测试：`whenever_after_get_diagnostics_hrdbrhesql12`（crates/cobaltite-description），`get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`、`get_diagnostics_through_odbc_ykl1742952515265`（crates/cobaltite-interp/tests/sql，后者使用 PostgreSQL），`set_option_and_get_diagnostics_of_openesql_dvh1742952516867_ykl1742952515265`（crates/cobaltite-rules）。
- 检索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ094`：正常结束的语句之后，OpenESQL 的 `GET DIAGNOSTICS` 的 `MESSAGE_TEXT`。页面写着 "In most cases when a statement executes successfully, only one record is generated"，其示例显示每条记录的消息，但没有页面说明这一条记录的消息是什么（Visual COBOL 12.0 的 ykl1742952515265）。

- 默认：在宿主变量得到任何内容之前拒绝；`measured` 没有来源（范围 `MF`）。
- `unguaranteed`：`spaces`（空格），并给出警告。这样的语句之后驱动程序不给出记录，也就没有消息；抑制消息的错误映射同样给出空格（rzl1742952189757）。页面示例的循环于是可以运行。
- 测试：`get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`（crates/cobaltite-interp/tests/sql），`message_of_get_diagnostics_after_success_ykl1742952515265`（crates/cobaltite-rules）。
- 检索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ098`、`USQ099` 和 `USQ100`：OpenESQL 中日期和时间的 `SET OPTION`。页面画出了 `DATE`、`TIME`、`DATEDELIM`、`TIMEDELIM`、`TSTAMPSEP` 和 `DETECTDATE` 及其值，其余留给各指令的页面（Visual COBOL 12.0 的 zao1742952516965）。可以运行的部分见 [openesql.md](using/input/openesql.md#日期和时间的-set-option)。

- `USQ098`：它是像这些指令那样对自己的源文件有效（"Behavior at run time: Source file"），还是对整个运行单元有效。语句得到或发送的日期、时间或时间戳会因此不同时，在给出任何内容之前拒绝；两者相同时不拒绝。`unguaranteed`：`source-file`。
- `USQ099`：指令给出了 `ODBC` 以外的格式时的 `DATE DEFAULT` 或 `TIME DEFAULT`。在语句运行之前拒绝。`unguaranteed`：`directive`，因为 `SET TRACELEVEL DEFAULT` "Resets the trace setting to the value set by the SQL TRACELEVEL directive"（dkf1742952517148）。
- `USQ100`：`TIME EXTERNAL`，`TIME` 的页面没有它（lnr1742952483182）。有意不设值：格式只能是编造的。
- `measured` 没有来源（范围 `MF`）。
- 测试：`set_option_in_another_source_file_zao1742952516965_usq098`、`set_option_of_dates_refused_zao1742952516965_usq099_usq100`（crates/cobaltite-interp/tests/sql，解释器和 Java），`options_diagnostics_and_for_of_openesql_zao1742952516965_bkdbdbhostu002`（crates/cobaltite-rules），后者也包括下面三个点。
- 检索记录见 [evidence.md](../evidence/sql.md#procobol-points-of-exec-sql-no-manual-settles-t0362-2026-12-24)。

`USQ101`：对没有行或列的记录，OpenESQL 的 `GET DIAGNOSTICS` 的 `ROW_NUMBER`、`DB2_ROW_NUMBER` 和 `COLUMN_NUMBER`（Visual COBOL 12.0 的 ykl1742952515265）。

- 默认：在宿主变量得到任何内容之前拒绝；`measured` 没有来源（范围 `MF`）。
- `unguaranteed`：`odbc`，即 `SQLGetDiagField` 的数值：没有为 -1，驱动程序不知道为 -2，并给出警告。
- 测试：`get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`、`dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265`（crates/cobaltite-interp/tests/sql）。

`USQ102`：`SET OPTION APPLICATION` 或 `HOST` 之后，经 ODBC 的 `CONNECT` 的连接字符串自己也写了应用程序或工作站的名称（Visual COBOL 12.0 的 zao1742952516965、bcj1764777205979）。没有页面说明传递哪一个。

- 每个级别都拒绝，在询问驱动程序之前。有意不设值：数据库可能按这个名称授予权限或记账。
- 测试：`application_of_connect_through_odbc_zao1742952516965`（crates/cobaltite-interp/tests/sql，PostgreSQL），`application_and_host_of_set_option_zao1742952516965`（crates/cobaltite-description）。

`USQ103`：OpenESQL 中 `FOR` 为 0 或更小的语句的 SQLCODE。FOR 子句的变量小于或等于 0 时不处理任何行（ホスト配列，Visual COBOL 11.0 的 BKDBDBHOSTU002），但没有页面给出这时的 SQLCODE。

- 默认：在执行任何内容之前拒绝；`measured` 没有来源（范围 `MF`）。
- `unguaranteed`：`100`，SQLSTATE 为 `02000`，`SQLERRD(3)` 为 0，与没有找到行的语句相同，并给出警告。既不使用回答，也不询问数据库。
- 经 ODBC 而没有连接时是 -19701，与其他语句相同。
- 测试：`for_of_zero_or_less_bkdbdbhostu002_usq103`、`for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002`（crates/cobaltite-interp/tests/sql）。

`USQ110`：静态语句经 ODBC 发送的、由两个 49 级项目组成的集团项，其字节不是文本，或者发送到二进制列。页面把这种集团项既列为 `VARCHAR` 的形式（Visual COBOL 12.0 的 xmk1742952487196），也列为 `VARBINARY` 的形式（`varbin-field3`，tvg1742952540748）。后一页指明可以把数据放入二进制列的方式：动态 SQL 语句、`ALLOWNULLCHAR` 和 SQL TYPE 宿主变量。没有页面说明不用这些方式的静态语句发送什么。

- 发送到二进制列的文本（由 `SQLDescribeParam` 得知）在执行语句之前拒绝。对于 PostgreSQL，没有反斜杠的 ASCII 照常发送，因为列得到相同的字节。
- 发送到字符列的文本作为 `VARCHAR` 发送。含有 x"00" 或不是 UTF-8 的字节在询问驱动程序之前拒绝，每个级别都是如此。
- 在 `EXECUTE` 和 `OPEN` 的 `USING` 中、有 `ALLOWNULLCHAR` 时，以及用 `SQL TYPE IS VARBINARY(n)` 时，原样发送这些字节。
- 测试：`level_49_group_through_odbc_tvg1742952540748`、`level_49_text_into_binary_columns_through_odbc_tvg1742952540748`（crates/cobaltite-interp/tests/sql，PostgreSQL，默认级别和 `unguaranteed`）。

`USQ111`：程序在某条 EXEC SQL 语句执行之后才启动，或者含有 `ENTRY`，而它带有 OpenESQL 的 `INIT`。`INIT` 用于“the first SQL program executed in a run unit”（Visual COBOL 12.0 的 ibk1742952485065），没有页面说明其他情况下连接是什么。

- 后启动的程序在启动处被拒绝，此时它还没有执行任何语句。含有 `ENTRY` 的程序在运行之前被拒绝。两者在每个级别都被拒绝。
- 测试：`init_in_a_later_program_usq111_ibk1742952485065`（crates/cobaltite-interp/tests/sql，默认级别和 `unguaranteed`）。

`USQ112`：存储过程向没有游标的 `CALL` 或 `EXECSP` 给出结果集。“You must first declare it using the DECLARE CURSOR statement”（Visual COBOL 12.0 的 yiw1742952217328），没有页面说明没有游标的程序得到什么。

- 只有在存储过程运行之后才能知道。运行在每个级别都在此处结束。存储过程所做的修改在有 `AUTOCOMMIT` 时保留，没有时回滚，消息会说明这一点。
- PostgreSQL 以一行给出 `OUT` 和 `INOUT` 参数的值；这一行在这里不算结果集。多于一行或没有行则算，对返回集合的函数使用 `:N = CALL` 时也是如此。
- 测试：`result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l`（crates/cobaltite-interp/tests/sql，PostgreSQL，默认级别和 `unguaranteed`）、`changes_of_procedures_through_odbc_hrdbrhsqlo06`。

`USQ113`：同样的集团项，其文本含有反斜杠或非 ASCII 字符，用于动态 SQL 或带有 `ALLOWNULLCHAR` 的语句，而驱动程序没有给出参数是否为二进制。这两种方式可以把数据放入二进制列（Visual COBOL 12.0 的 tvg1742952540748），而这种集团项也是 `VARCHAR` 的形式（xmk1742952487196）；没有页面说明这时发送什么。

- 类型无法得知的情况：`kind = "mysql"`（没有核对过它的驱动程序），以及 `SQLDescribeParam` 给出不属于 ODBC 的类型，或者失败而原因不是语句本身的错误（语句本身的错误成为它的 SQLCODE）。
- 默认：在执行语句之前拒绝；`measured` 没有来源（范围 `MF`）。
- `unguaranteed`：`varchar`，文本作为 `VARCHAR` 发送，并给出警告。这时二进制列可能存入其他字节。
- 没有 `ALLOWNULLCHAR` 的静态语句在每个级别都把文本作为 `VARCHAR` 发送，不属于这个点。
- 测试：`level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196`（crates/cobaltite-interp/tests/sql，`kind = "mysql"` 连接 PostgreSQL，默认级别、`measured` 和 `unguaranteed`）。

`USQ114`：调用的游标 `CLOSE` 时，调用为返回值和输出参数给出的行为零行或多于一行。`CLOSE` 更新它们的宿主变量（OPEN，Visual COBOL 11.0 的 HRDBRHESQL0L），没有页面说明这时它们得到什么。

`USQ135`：OpenESQL 的 `SQL TYPE IS TIMESTAMP-RECORD` 或 `TIMESTAMP-OFFSET-RECORD` 宿主变量得到不为 0 的小数秒。`-FRAC` 项 "right justified when returned from a SELECT or FETCH statement"（Visual COBOL 12.0 的 rkz1742952528124），没有页面说明是多少位。`unguaranteed` 的值是 `digits-of-the-value`，即该值所有的各位数字，所以 .678 是 678，.678000 是 678000，并给出该点的警告。

`USQ136`：`SQL TYPE IS TIMESTAMP-OFFSET-RECORD` 宿主变量得到早于 UTC 且带分钟的偏移，如 `-02:30`。小时和分钟都是 `PIC S9(4) COMP-5`（Visual COBOL 12.0 的 iht1742952544101），没有页面说明 `-TZ-MIN` 是否也带符号。`unguaranteed` 的值是 `sign-of-the-hour`：`-02:30` 是 -2 和 -30，`-00:30` 是 0 和 -30，并给出该点的警告。SQL Server 的 ODBC 驱动程序在 `SQL_SS_TIMESTAMPOFFSET_STRUCT` 中就是这样；但没有页面说明该记录就是这个结构。

- 对 PostgreSQL，这是对返回集合的函数的调用：值在调用给出的行中。
- 在 `CLOSE` 时拒绝，每个级别都是如此，宿主变量不会从 `CLOSE` 得到任何内容。此前可以用 `FETCH` 读取这些行。没有 `AUTOCOMMIT` 时，函数所做的修改回滚；有 `AUTOCOMMIT` 时，这种游标的 `CLOSE` 本来就被拒绝。
- 没有值：取第一行、取最后一行、NULL、保持不变或报错，都只是猜测。
- 测试：`close_of_a_call_with_other_than_one_row_through_odbc_usq114_hrdbrhesql0l`（crates/cobaltite-interp/tests/sql，PostgreSQL，默认级别和 `unguaranteed`）。

`USQ115`：Pro\*COBOL 的 SQLWARN 中的个别标志，在页面互相矛盾或 Oracle 客户端不告知时。不看这些标志的程序照常运行。`run`、编译后的程序和 Java 在程序查看这样的标志时停止，没有设置其他标志时也在 `WHENEVER SQLWARNING` 处停止。怎样改写语句使程序继续运行，见[指南](using/input/sqlca.md#无法得知的标志)。

- 没有 WHERE 的 UPDATE 和 DELETE，静态的、EXECUTE IMMEDIATE 的，或在 PREPARE 时：SQLWARN4 和 SQLWARN5。指南说在“SQLWARN(5)”中给出警告（Programmer's Guide 10.2，5-8、E-66；另见 9-10），按名称是 SQLWARN5，从 0 数起则是 SQLWARN4；但 SQLWARN4“已不再使用”，SQLWARN5 用于 CREATE（8-9）。版本 8.0 时是 SQLWARN4（8.0.5，9-25），会设置它。
- INSERT、UPDATE、DELETE、MERGE、CREATE TABLE ... AS SELECT 或 CREATE MATERIALIZED VIEW（不执行查询的 BUILD DEFERRED 和 ON PREBUILT TABLE 除外）中的组函数，也包括预备语句的 EXECUTE：SQLWARN2，表示它忽略了 NULL（8-9）。Oracle Database Free 23.26.4 只对查询向客户端发出警告。`COUNT(*)` 除外（8-9），带 OVER 的函数在那里不是组函数。
- 版本 8.0 时数据库的警告：该手册说 SQLWARN2 和 SQLWARN5 未使用（9-20），又说明什么会设置它们（9-25）。
- 块编译的对象有错误：SQLWARN5 和 SQLSTATE。块之后只能依赖 SQLCODE 和 SQLERRM（8-9）。
- 在 Java 中，有组函数的查询的行经 DBMS_SQL 取得时（例如数据库为另一字符集时的 LONG 列）：SQLWARN2，此时 JDBC 不告知它。
- 没有设置其他标志时，SQLWARN0 与它们一同不能确定。
- `unguaranteed`：`blank`，不设标志，块之后的 SQLSTATE 为 `00000`，并给出警告。
- 测试：`flags_of_sqlwarn_in_doubt_usq115_8_9_5_8`（crates/cobaltite-interp/tests/sql，默认级别、`measured` 和 `unguaranteed`），`flags_of_sqlwarn_which_are_not_known_8_9_5_8_usq115`（apps/cobaltite-cli：run、编译后和 Java，使用数据库）。

`USQ116`：Pro\*COBOL 的 SELECT INTO 或 FETCH 的宿主变量多于查询的列。“返回的项数是两者中较小的”，并设置 SQLWARN3（8-9），但示例程序 8 称之为 Oracle 错误（9-17）。在任何级别都拒绝，且不改变任何宿主变量。测试：`other_numbers_of_columns_than_host_variables_8_9_9_17`。

`USQ117`：游标的上一次 FETCH 停在宿主变量容纳不下其数字的行（按数据项为 ORA-01455、ORA-01457、ORA-24353、ORA-24355 或 ORA-01426），或其文本不是数字的行（ORA-03400）之后的下一次 FETCH。“处理在引起错误的行停止”（7-6），没有页面说明接下来是哪一行。在任何级别都拒绝；CLOSE 再 OPEN 可重新开始。

- Oracle Database Free 23.26.4 从哪一行继续取决于预取的行数和表的元素数，因此没有值。
- 测试：`errors_in_a_row_of_host_tables_7_6_8_6`。

`USQ120`：数据库以警告 ORA-24344 "success with compilation error" 结束一条语句，而该语句不是静态的 `EXEC SQL CREATE` 过程、函数、包或包体。指南只对这几种语句说明了 SQLWARN5（Pro\*COBOL Programmer's Guide 10.2，8-9；直到 26 都相同）。

- 这样的语句有：`CREATE TYPE`、`TYPE BODY` 和 `TRIGGER`，`CREATE FORCE VIEW`，`ALTER ... COMPILE`，以及 `EXECUTE IMMEDIATE` 或 `PREPARE` 的任何文本，创建过程的也算。
- 默认情况下，程序在该语句之后停止。数据库已经执行并提交了它，因为只有它的警告才说明该单元未能编译。能够编译的单元不会到达该点。
- `measured`：SQLCODE 为 0，SQLSTATE 为 01000，SQLWARN0 和 SQLWARN5 为 "W"，与指南所列的语句相同，并给出该点的警告。在 Oracle Database Free 23.26.4 上测得的是数据库给出同样的 ORA-24344；Pro\*COBOL 设置该标志是由此推断的。
- 测试：`the_warning_of_the_compilation_at_other_statements_8_9`（crates/cobaltite-rules）、`the_units_of_plsql_which_a_program_makes_6_15_8_9`（apps/cobaltite-cli：run、编译后的程序和 Java，两个级别）。
- 检索记录见 [evidence/sql.md](../evidence/sql.md)。

`USQ121`：预取行而没有页面说明预取多少行时，Pro\*COBOL 的哪条语句得到某行的错误：可滚动游标、MEMFORPREFETCH 不为 0，以及同一游标既有取一行的 FETCH 又有取到宿主表的 FETCH，或程序中没有它的 FETCH。没有错误时行都相同，程序照常运行。

- 默认时程序在取得该行的 FETCH 处停止。`PREFETCH=0` 可以消除疑问（[预取的行](using/input/databases.md#预取的行)）。
- `unguaranteed`：`at-the-fetch`，错误属于这次 FETCH，并给出警告。
- Oracle Database Free 23.26.4 把错误交给取得该批的调用；对可滚动游标，后面某行的错误被隐藏在行的结尾之后。因此行数未知时没有实测值。
- 测试：`rows_which_an_open_fetches_ahead_14_26_5_13_usq121`（apps/cobaltite-cli：run、编译后和 Java，两个级别）。

`USQ122`：程序在一次 `PREPARE` 之后第二次执行同一条数据定义语句，用 `EXECUTE`，或者用该语句的游标的 `OPEN`。`PREPARE` 会执行这种语句（Pro\*COBOL Programmer's Guide 10.2，9-4），所以其后的第一个 `EXECUTE` 返回 0，什么也不做；再执行一次时语句是否又被执行，没有页面说明。MODE=ANSI 时，事务结束（与 `USQ127` 相同）之后的第一个 `EXECUTE` 也是这样：那时语句必须重新准备（9-10），没有页面说明不重新准备就 `EXECUTE` 会怎样。

- 默认情况下，程序在该 `EXECUTE` 或 `OPEN` 处停止，不向数据库发送任何内容。
- `measured`：返回 0，什么也不执行，并给出该点的警告。在 Oracle Database Free 23.26.4 上测得的是：执行一条已解析的这种语句什么也不做，第二次也一样；Pro\*COBOL 不会再次解析它，是由 9-4 推出的。
- 处理办法：每次要执行时都重新 `PREPARE`，或者使用 `EXECUTE IMMEDIATE`。
- 测试：`a_data_definition_statement_executed_again_9_4`（crates/cobaltite-rules），`statements_of_pro_cobol` 的 PST-187、PST-201、PST-210 和 PST-220（apps/cobaltite-cli：run、编译和 Java，两个级别）。
- 搜索记录见 [evidence/sql.md](../evidence/sql.md)。

`USQ123`：动态 SQL 语句的 `USING` 中宿主变量的个数少于或多于语句的占位符，或者有占位符却没有 `USING`。每个占位符都必须对应一个宿主变量（Pro\*COBOL Programmer's Guide 10.2，9-11），缺少时是运行时错误（10-18），但没有页面说明程序得到哪个错误。

- 程序在该 `EXECUTE` 或 `OPEN` 处停止，不向答案或数据库发送任何内容。
- 没有值：SQLLIB 先于数据库看到宿主变量，所以没有允许的来源可以实测（范围 `SQL`），`unguaranteed` 也没有选择。
- 处理办法：为每个占位符给出宿主变量；PL/SQL 块中出现两次的名称，每次都需要一个宿主变量（9-22），块给它赋值的每一处要用不同的宿主变量。
- 测试：`place_holders_without_using_usq123`、`another_number_of_host_variables_9_11_9_22_usq123`（解释器和 Java，每个级别）、`statements_of_pro_cobol` 的 PST-084、PST-096、PST-240 和 PST-267（apps/cobaltite-cli：run、编译和 Java），`sql_points_are_refused_at_every_level`（登记表）。
- 搜索记录见 [evidence](../evidence/README.md#procobol-another-number-of-host-variables)。

`USQ124`：Pro\*COBOL 的 `GET DESCRIPTOR ... VALUE n`，n 大于描述符的 `WITH MAX`。SQL-02147 适用于 GET 或 SET 中大于 MAX 的 VALUE（Database Error Messages 19，154-7），而大于 COUNT 的数是“未找到数据”（Pro\*COBOL Programmer's Guide 10.2，10-11）。这样的数两者都符合，没有页面说明以哪个为准。

- 程序在该 `GET` 处停止。
- `unguaranteed`：值 `no-data-found`，即 1403 或 100，并给出该点的警告。
- 测试：`errors_of_descriptors_sql_02145_to_02150`（解释器和 Java）、`descriptor_above_max_10_11_and_host_variable_for_two_place_holders_9_22`、`statements_of_pro_cobol` 的 PST-254 和 PST-263。
- 搜索记录见 [evidence](../evidence/README.md#procobol-descriptors-after-an-error)。

`USQ125`：Pro\*COBOL 的 `USING` 把一个宿主变量给出多次，对应动态块的几个占位符，而块给其中两个赋了不同的值。每次出现都必须对应一个宿主变量（Pro\*COBOL Programmer's Guide 10.2，9-22），但没有页面说明一个宿主变量保留两个值中的哪一个。块只读取的占位符不给出值，所以一个宿主变量同时用于只读的占位符和块写入的占位符时不属于这种情况（9-22、6-14）。

- 块的文本给其中两个赋值时（`:P := 1; :P := 2`、`INTO :A, :B`），程序在块执行之前停止，数据库什么也不做。
- 对于调用的参数，要看返回的值，所以程序在块执行之后停止，消息会说明块已经执行：块已提交的内容保留，其他更改因程序没有 COMMIT 就结束而回滚（3-14）。两个 OUT 参数的值不同时如此；块可能写入了其中两处的宿主表也是如此。IN 参数不给出值：在块执行之前向数据库询问这一点。
- `unguaranteed`：值 `last-written`，即文本中块赋值的最后一个占位符的值，并给出该点的警告。
- 测试：`one_host_variable_for_two_place_holders_usq125_9_22`（crates/cobaltite-description）、`statements_of_pro_cobol` 的 PST-239、PST-262、PST-264 至 PST-266 和 PST-269 至 PST-279（run、编译后的程序和 Java）。
- 搜索记录见 [evidence](../evidence/README.md#procobol-another-number-of-host-variables)。

`USQ126`：在与 `PREPARE` 不同的连接上，对 Pro\*COBOL 的预备语句执行 `EXECUTE` 或 `DESCRIBE`，或者 `OPEN` 它的游标。`AT` 指明语句在哪里执行（Pro\*COBOL Programmer's Guide 10.2，3-6、9-21），它的宿主变量此时可能已有另一个值，但没有页面说明语句在那里得到什么。

- 默认情况下，程序在该处停止，不向数据库发送任何内容。`PREPARE` 的错误（-1003）、连接不存在（-1012）和 `RELEASE`（`USQ067`）先于这个点。
- `unguaranteed`：语句在 `AT` 现在指定的连接上解析并执行，并给出该点的警告。数据定义语句仍然拒绝，因为 `PREPARE` 已在第一个连接上执行了它。
- 处理办法：在那个连接上 `PREPARE`。
- 测试：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules），`a_prepared_statement_at_another_connection_usq126_3_6`（sql/cases.rs），`statements_of_pro_cobol` 的 PST-280 至 PST-295。
- 搜索记录见 [evidence/sql.md](../evidence/sql.md)。

`USQ127`：MODE=ANSI 时，在 Pro\*COBOL 的预备语句的连接上有事务结束之后，不重新 `PREPARE` 就对不是查询的语句执行 `EXECUTE` 或 `DESCRIBE`，或者 `OPEN` 它的游标。"If you have not specified MODE=ANSI, you need not re-prepare the SQL statement after a COMMIT or ROLLBACK"（Pro\*COBOL Programmer's Guide 10.2，9-10）；没有页面说明此时不重新准备的语句得到什么。

- 默认情况下，程序在该处停止，不向数据库发送任何内容。已提交的内容保留。
- `unguaranteed`：语句像其他模式一样执行，并给出该点的警告。
- 处理办法：每次 `COMMIT` 或 `ROLLBACK` 之后重新 `PREPARE`，或者接受该级别。
- MODE=ISO 与 ANSI 相同，ANSI14 和 ANSI13 不同（14-22）。哪些操作结束事务，见 [PREPARE](using/input/databases.md#prepare)。
- 测试：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules），`a_prepared_statement_after_commit_with_mode_ansi_usq127_9_10` 和 `commit_in_a_program_of_another_mode_usq127_9_10`（sql/cases.rs），`statements_of_pro_cobol` 的 PST-296 至 PST-316。
- 搜索记录见 [evidence/sql.md](../evidence/sql.md)。

`USQ129`：Pro\*COBOL 的预备语句在 RELEASE_CURSOR=YES 下执行之后，或者在该选项下打开的游标 `CLOSE` 之后，不重新 `PREPARE` 就对该语句执行 `EXECUTE` 或 `DESCRIBE`，或者 `OPEN` 它的游标。从 8.1.6 起，使用该选项时 "the statement has to be prepared again before each execution"（Pro\*COBOL Programmer's Guide 10.2，9-4）；没有页面说明不重新准备的语句得到什么。

- 默认情况下，程序在该处停止，不向数据库发送任何内容。`PREPARE` 的错误（-1003）、`USQ126` 和 `USQ127` 先于它判断。
- `unguaranteed`：语句像 RELEASE_CURSOR=NO 时一样执行，并给出该点的警告。
- 处理办法：在每次 `EXECUTE` 或 `OPEN` 之前重新 `PREPARE`，或者使用默认值 RELEASE_CURSOR=NO。
- 同时给出 HOLD_CURSOR=YES 也没有区别：RELEASE_CURSOR=YES 优先于它（C-8，Table C-1）。涉及哪些语句见 [PREPARE](using/input/databases.md#prepare)。
- 测试：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules），`a_prepared_statement_executed_with_release_cursor_usq129_9_4`（sql/cases.rs），`statements_of_pro_cobol` 的 PST-332 至 PST-342、PST-346、PST-347、PST-360 和 PST-361。
- 搜索记录见 [evidence/sql.md](../evidence/sql.md)。

`USQ128`：Pro\*COBOL Method 4 的 SQLDA 中的 DECIMAL（7），其格式的小数位数少于数字时得到什么。“Scale specifies where rounding will occur”（Programmer's Guide 10.2，11-14，11-7 关于格式指向该页），但 DECIMAL“is truncated to the declared length”（4-5）。格式容得下小数的数字照常放入，程序照常运行。

- 默认时在任何缓冲区得到值之前拒绝该 FETCH。在查询中写 `ROUND(X, n)` 可以消除疑问。
- `unguaranteed`：`rounded`，并给出警告。
- 没有实测值：SQLLIB 根据格式调用客户端，仅凭客户端看不出它怎样调用。
- 测试：`a_decimal_of_an_sqlda_with_fewer_decimals_than_the_number_usq128_11_14_4_5`（crates/cobaltite-interp，两个级别）。

`USQ133`：Pro\*COBOL 的 `EXECUTE` 或 `EXECUTE IMMEDIATE` 的语句是查询。指南说语句 "must not be a query"（Pro\*COBOL Programmer's Guide 10.2，9-3，另见 9-6 和 9-10）；没有页面说明语句是查询时程序得到什么。

- 默认时程序在该处停止，不执行任何内容。`PREPARE` 的错误（-1003）、不存在的连接（-1012）以及 `USQ126`、`USQ129` 和 `USQ067` 先处理；对查询不涉及 `USQ127`。
- `unguaranteed`：执行查询，不取任何行，SQLCODE 为 0，并给出此点的警告。数据库的错误与其他语句一样返回。带有 `FOR` 或宿主表时仍然拒绝。
- 处理办法：为预备语句声明游标，然后 `OPEN` 和 `FETCH`（9-14）。
- OpenESQL 的 `EXECUTE` 是 `USQ063`。
- 测试：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules），`execute_of_a_query_usq133_9_3_9_6`（sql/cases.rs），`statements_of_pro_cobol` 的 PST-348 至 PST-355。
- 检索记录见 [evidence/sql.md](../evidence/sql.md)。


`USQ137`：Pro\*COBOL 的集团项作为宿主变量出现在 `RETURNING` 的 `INTO`、`MERGE` 的 `VALUES` 或 PL/SQL 块的语句中。手册只在 `SELECT` 和 `FETCH` 的 `INTO` 以及 `INSERT` 的 `VALUES` 中列出集团项（Pro\*COBOL Programmer's Guide 10.2，4-17），没有页面说明可以用在这些位置。

- 默认时在运行之前拒绝程序。
- `unguaranteed`：集团项代表其各个数据项，并给出此点的警告。在块中，含有两个同名数据项（如两个 `FILLER`）的集团项仍被拒绝。
- 处理办法：写出各个数据项，`RETURNING K, V INTO :G.K, :G.V`。
- 测试：`groups_and_for_of_pro_cobol_4_17_7_13_7_16`（crates/cobaltite-rules），`groups_outside_select_and_insert_usq137`（sql/cases.rs）。
- 检索记录见 [evidence/sql.md](../evidence/sql.md#procobol-groups-and-for)。

`USQ138`：Pro\*COBOL 的语句的 `FOR` 为 0（在 8.0 版中也包括小于 0）之后的 SQLCA。此时 "no rows are processed"（Pro\*COBOL Programmer's Guide 8.0.5，10-12），没有页面说明 SQLCODE、SQLSTATE 和 SQLERRD(3) 的值。

- 默认时不发送任何内容，程序继续运行，在查看 SQLCA 的地方结束；如果 `WHENEVER` 的动作不是 `CONTINUE`，则在该语句处结束。
- `unguaranteed`：SQLCODE 为 0，SQLSTATE 为 00000，SQLERRD(3) 为 0，并给出此点的警告。
- `FOR` 为 0 的 `OPEN` 在每个级别都被拒绝，因为没有页面说明游标是否打开。从 8.1 版起，小于 0 的数在每个级别都被拒绝："will result in unpredictable behavior"（10.2，7-13）。
- 处理办法：只在该数大于 0 时执行语句。
- 测试：`groups_and_for_of_pro_cobol_4_17_7_13_7_16`（crates/cobaltite-rules），`for_of_zero_in_pro_cobol_usq138`（sql/cases.rs）。
- 检索记录见 [evidence/sql.md](../evidence/sql.md#procobol-groups-and-for)。

`USQ139`：Pro\*COBOL 的集团项表只带一个指示变量表，即 `:TG:TI`。这种写法是允许的（Pro\*COBOL Programmer's Guide 10.2，7-16），但没有页面说明其元素对应该行的哪一列。

- 默认时，如果某行发送时的指示变量小于 0，或某行的各列给出不同的指示值，则在该行拒绝语句。没有这种指示值的行照常运行。
- `unguaranteed`：元素对应该行的每一列，并给出此点的警告。值为 -1 时所有列都作为 NULL 发送；读取之后它是最后一列的指示值。
- 处理办法：使用集团项表，为每个数据项各设一个指示变量（7-15）。
- 测试：`groups_and_for_of_pro_cobol_4_17_7_13_7_16`（crates/cobaltite-rules），`one_indicator_table_for_a_table_of_groups_usq139`（sql/cases.rs）。
- 检索记录见 [evidence/sql.md](../evidence/sql.md#procobol-groups-and-for)。

`USQ140`：Pro\*COBOL 的宿主变量，其级号、名字和描述都在程序中，条目中有一个 `COPY`，而条目只有 `VALUE` 子句、句点或没有任何内容来自该 `COPY`，例如 `01 P PIC X(5) COPY VAL.`。Pro\*COBOL 不解析 `COPY`，`COPY` 的文件“should not contain definitions of Host variables”（26，2.2.8，GUID-0499C071）。没有页面说明定义不在副本文件中时它是否接受该条目。

- 默认情况下，在 SQL 语句使用该项的地方拒绝程序，此前不运行任何内容。
- `unguaranteed`：该项就是整个条目所描述的宿主变量，并给出该点的警告。
- 怎么做：把整个条目写在程序中，或写在 `EXEC SQL INCLUDE` 的成员中（[指南](using/input/procobol-options.md#procobol-host-partly-in-copy)）。
- 不属于该点：副本文件中有描述的词，如 `PICTURE`。那就是写在那里的定义，在任何级别都被拒绝。
- 查找记录见 [evidence/sql.md](../evidence/sql.md#procobol-entry-partly-in-copy)。

`USQ141`：在 Pro\*COBOL 的 COMP5=YES 下，预编译器没有完整读取其要修改或需要的内容的 `COMP`、`COMP-4` 或 `BINARY` 项：写有 `USAGE` 的条目或该项自己的条目有一部分在 `COPY` 中，例如 `01 N COMP COPY P9.`、`01 N PIC S9(4) COMP COPY VAL.`，或 `01 G COMP.` 下的 `05 N COPY P9.`；或其 `PICTURE` 需要副本文件中的 78 级，例如 `PIC S9(ML)`。即使没有 SQL 语句使用它也一样；还有带 `VARYING` 的项，其长度由预编译器生成。各页面说法不一：转换的是“All COMP data items (if they are potential host variables)”（Getting Started for Windows 10.2，A96113-04，2-2），还是“all COMP, BINARY or COMP-4 data items”（Visual COBOL 12.0，wsr1742952511382）。没有页面说明预编译器是否会修改它没有完整读取的条目。它完整读取的条目会被修改，即使该条目位于副本文件的组之下；副本文件中的项从这样的条目取得 `USAGE`。

`USQ144`：使用 PREPROCESS(cobsql) 时带字节数的二进制项，如 `COMP (4)`、`COMP-4 (4)` 或 `BINARY (4)`。COBSQL 把 `COMP` 项转换为 `COMP-5`，没有页面说明这种项是否也在其中（fcx1742952535182、wsr1742952511382）。默认在执行任何内容之前拒绝；请写 `COMP-5 (4)`。`unguaranteed` 保持该项不变并给出警告：`DISPLAY` 比 `COMP-5` 少显示一位数字，最高字节在前。SQLCA 或 ORACA 的字段在每个级别都按值读取。

`USQ145`：`CALL "SQLADR"` 的缓冲区以这样一个 2 或 4 字节的项开头。SQLLIB 按机器的字节序读取长度（Programmer's Guide 19c，F.1.2，GUID-5EBBE48C）。默认拒绝；请写 `COMP-5 (2)`。`unguaranteed` 把字节原样交给 SQLLIB 并给出警告：长度 1 对它来说是 256。没有字节数的项属于 `USQ053`。

- 默认情况下，在运行任何内容之前拒绝程序。
- `unguaranteed`：该项为 COMP-5，并给出该点的警告。
- 怎么做：把整个条目写在程序中，或写在 `EXEC SQL INCLUDE` 的成员中，或把该项声明为 COMP-5（[指南](using/input/procobol-options.md#procobol-comp5)）。
- 查找记录见 [evidence/sql.md](../evidence/sql.md#procobol-entry-partly-in-copy)。

`USQ142`：在小端规则下，`FETCH`、`OPEN` 和 `EXECUTE` 的 SQLDA 所指的整数（SQLTYPE 500、496、492）、49 级的长度项（448 和 456；带指示变量时为 449 和 457）和要发送的指示变量的字节顺序，预编译器为 HiRDB 或没有指定时。OpenESQL 和 Db2 在那里使用 COMP-5（Visual COBOL 12.0 的 cck1742952470485；Db2 7 Application Development Guide 的 `db2a0180.htm`）。HiRDB 有自己的数据代码（UAP 开发指南，8.2.11 和附录 B.1），其 SQLDA 尚未执行。

- 默认情况下，`FETCH` 在取行之前被拒绝，`OPEN` 和 `EXECUTE` 在发送任何内容之前被拒绝；但两种顺序下字节相同的数字（例如 0 和 -1）以及符号相同的指示变量不会被拒绝。
- `unguaranteed`：COMP-5，并给出该点的警告。
- 怎么做：指定预编译器（`sql = "db2"`，或在 Server Express 2.0 及以后不加 8192 时用 `sql = "openesql"`；在 Server Express 2.0 之前以及带 8192 时 OpenESQL 会导致 `USQ143`），或用 SQLTYPE 484 描述 COMP-3 项，或用 SQLTYPE 452（带指示变量时为 453，在那里是我们按 Db2 7 Application Development Guide 表 33 的规定）描述 `PIC X` 项，或在 Server Express 2.2 以及 Net Express 4.0 和 5.0、Server Express 4.0 SP1、SP2 和 5.0 中用 454（455）（[指南](using/input/openesql.md#sqlda-order-of-bytes)）。使用 HiRDB 时，改为在 `USING` 或 `INTO` 中写宿主变量。

`USQ143`：在小端规则下使用 OpenESQL 时，SQLTYPE 448 或 456（带指示变量时为 449 或 457）的 SQLVAR 所指的 49 级长度项，在 Server Express 2.0 之前的版本（`LEVEL-1` 到 `LEVEL-9`、`COBOL-3.2`、`OC-4.1`、`NE-3.0` 和 `NE-3.1`；`LEVEL-10` 代表 `OC-4.1`）、没有 Micro Focus 版本时（`GC`），以及任何版本中带 8192 时。在那里它可以是 COMP 或 COMP-5（Visual COBOL 12.0 的 xmk1742952487196），没有页面说明该 SQLTYPE 指哪一个，也没有说明 8192 是否适用于它。从 Server Express 2.0 起，SQLTYPE 表和 `dbdtyp.htm` 把长度定为 COMP-5（Server Express 2.0 到 2.2 SP1 的 `dbdata.htm`、Server Express 4.0 SP2 的 classic/dbdata.htm、Server Express 5.1 的 `rhesql18.htm`、Enterprise Developer 2.1 到 2.3 的 `HRDBRHESQL18`；从 3.0 起按较旧的书，[证据](../evidence/sql.md#sqlda-order-of-bytes)）。

- 与 `USQ142` 一样默认拒绝，`DESCRIBE` 写入的 SQLTYPE 也一样。预编译的调用中会返回值的参数，无论内容如何都被拒绝。
- `unguaranteed`：COMP-5；加 8192 时为 COMP，并给出该点的警告。
- 怎么做：把 SQLTYPE 设为 452（带指示变量时为 453）并描述 `PIC X` 项，在 Server Express 2.0 之前是我们按 Db2 7 Application Development Guide 表 33 的规定；带 8192 时去掉它并把长度项声明为 COMP-5，或把 SQLTYPE 设为 452（453），在其他确定长度的版本中如此，在 Server Express 2.2 以及 Net Express 4.0 和 5.0、Server Express 4.0 SP1、SP2 和 5.0 中设为 454（455）。
- 两者的测试：`order_of_bytes_behind_an_sqlda_cck1742952470485_xmk1742952487196`（crates/cobaltite-rules）、`order_of_bytes_behind_an_sqlda`（`apps/cobaltite-cli/tests/openesql_sqlda.rs`）。
- 两者的查找记录见 [evidence/sql.md](../evidence/sql.md#sqlda-order-of-bytes)。

`USQ134`：Pro\*COBOL 的 `EXECUTE` 的 `USING` 中宿主表与单个数据项并列，且没有 `ARRAYLEN ... EXECUTE`。它们 "must be either all scalars or all arrays"（Pro\*COBOL Programmer's Guide 10.2，E-30），没有页面说明两者并列时 `EXECUTE` 做什么。

- 默认时在运行之前拒绝程序。
- `unguaranteed`：处理一条记录，由单个数据项和每个表的第一个元素组成，并给出此点的警告。`FOR n` 大于 1 时也是如此（9-11）。
- 处理办法：每个宿主变量都使用表，或者都使用单个数据项。
- 测试：`a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`（crates/cobaltite-rules），`execute_using_tables_and_items_usq134_9_11_e_30`（sql/cases.rs），`statements_of_pro_cobol` 的 PST-369，`programs_which_are_refused` 的 PST-368。
- 检索记录见 [evidence/sql.md](../evidence/sql.md)。

`USQ130`：`DISCONNECT`、`CONNECT RESET` 或 `RELEASE` 结束了当前连接，而其他连接仍然打开或可能打开时，执行没有 `AT` 的 OpenESQL 语句。"The current connection is either the most recent connection established by a CONNECT statement or a subsequent connection set by a SET CONNECTION statement"（iij1742952484981），没有说明是否由另一个连接接替。

- 在所有级别都拒绝，经 ODBC 时和使用描述的答案时相同。给出该语句 `sqlcode` 的答案优先。
- 用 `SET CONNECTION`、`CONNECT` 或 `AT` 指明连接。
- `FETCH`、`CLOSE`、`GET NEXT RESULT SET` 和 `DESCRIBE CURSOR` 发往其游标所在的连接，因此不属于这种语句。
- 测试：`statements_without_a_current_connection_iij1742952484981_usq130`（crates/cobaltite-interp/tests/sql，使用答案）、`connect_through_odbc_bcj1764777205979`（使用 PostgreSQL）。

`USQ131`：OpenESQL 的语句在 `PREPARE` 之后其连接结束，重新 `CONNECT` 后对它执行 `EXECUTE` 或 `DESCRIBE`，或者 `OPEN` 它的游标。`PREPARE`（jmt1742952515913）和 `DISCONNECT`（iij1742952484981）的页面没有说明它是否仍然是准备好的。

- 在所有级别都拒绝，经 ODBC 时和使用描述的答案时相同。给出该语句 `sqlcode` 的答案优先。在 `CONNECT` 之后再次 `PREPARE` 即可。
- 测试：`prepared_before_its_connection_ended_jmt1742952515913_iij1742952484981_usq131`（crates/cobaltite-interp/tests/sql，使用答案）。
- 两者的搜索记录见 [evidence/sql.md](../evidence/sql.md)。

`USQ090`：OpenESQL 的 `OPEN` 的 `USING` 中的宿主表。宿主数组用于 `INSERT`、`UPDATE`、`DELETE` 的输入，`SELECT` 和 `FETCH` 的 `INTO`，以及“多次 CALL、EXECUTE、INSERT 或 UPDATE 操作”（ホスト配列，Visual COBOL 11.0 的 BKDBDBHOSTU002）；`OPEN` 没有 `FOR`，它的页面也没有说明 `USING` 中的表起什么作用（12.0 的 xth1742952515813，11.0 的 HRDBRHESQL0L）。

- 在程序转换为中间表示时、任何东西运行之前拒绝，经 ODBC 连接数据库时和不连接时都一样。
- 没有值：`measured` 没有来源（范围 `MF`），`unguaranteed` 没有选择，所以每个级别都拒绝。
- 测试：`host_tables_in_open_of_open_esql_usq090`（crates/cobaltite-interp/tests/sql/cases.rs，默认级别和 `unguaranteed`）；`openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t`（crates/cobaltite-rules/tests/unspecified_sql.rs）。

`USQ093`：对 NATIONAL_CHARACTER 为 2 且没有 DATA 的 ANSI 项执行 `GET DESCRIPTOR ... RETURNED_OCTET_LENGTH`。指南说它以字节为单位（10.2，10-12），但没有说是哪种字符集的字节。宿主变量的字符集取决于 PIC X 还是 PIC N、CHARSET_PICX、CHARSET_PICN 和 NLS_NCHAR（26，4.10.7），而这种项没有宿主变量。GET 在给出任何内容之前被拒绝。

- `measured`：计数的是 SQLLIB 而不是数据库，没有可以实测的来源（范围 `SQL`）。`unguaranteed`：没有选择。
- FETCH 没有给出长度的项（定长类型、被截断的值）是 `USQ038`，与 RETURNED_LENGTH 相同。
- 测试：`ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java，默认级别、`unguaranteed` 和 `measured`）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ095`：Oracle 动态 SQL Method 4 的指示变量，由 `CALL "SQLADR"` 把其地址放入 SELDI 或 BNDDI，是数字项但不是有符号的 2 字节二进制：大小或格式不同，或没有符号（NULL 的 -1 在其中是 65535）。从 1.8 到 26 的每一版指南，“Declare the SQLDAs” 的例子都声明 `SEL-DI PIC S9(9) COMP`（Pro\*COBOL Programmer's Guide 10.2，11-18；26，GUID-6F093975）；Figure 11-1（11-4）、11-29 和 Sample Program 10（11-32、11-33）声明 `PIC S9(4) COMP`，而 "an indicator variable must be declared as a 2-byte integer"（5-3）。没有页面说明这样的表得到什么。

- 默认：程序运行之前在 `CALL "SQLADR"` 处拒绝。`measured` 没有来源：读写指示变量的是 SQLLIB 而不是数据库（范围 `SQL`）。
- `unguaranteed`：`two-bytes`，并给出警告。与其他指示变量一样，在该地址读写 2 字节，因此 NULL 时该项不是 -1。带 `FOR :n` 时下一行的指示变量在 2 字节之后，仍在同一项之内，所以各行得到错误的指示变量。

  | `MOVE 0` 之后的项 | NULL | 从 n 字节截断的文本 | `OPEN` 时的 -1 或 0 |
  |---|---|---|---|
  | `PIC S9(9) COMP`，大端 | -65536 | n * 65536 | 读取正确 |
  | `PIC S9(9) COMP-5`，小端 | 65535 | n | 读取正确 |

- CALL 看不出声明时不会遇到该点：`PIC X` 区域，或者不是由写明名称的 `CALL "SQLADR"` 设置的地址。那里使用 2 字节。
- 测试：`oracle_method_4_indicators_of_other_sizes_usq095_11_18`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：默认级别、`measured` 和 `unguaranteed`），`method_4_indicators_which_are_not_2_bytes_11_18`（crates/cobaltite-rules/tests/unspecified_sql.rs）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ096`：PL/SQL 块或 CALL（包括 INTO）给 VARCHAR 宿主变量的值，比语句之前的长度字段长，但不超过声明长度。程序必须在块之前把长度字段设为最大值（Pro\*COBOL Programmer's Guide 19c，6.1.2，GUID-9F511045；6.4.3，GUID-823348E3；10.2，6-1、6-8）。没有设置时会怎样，没有页面说明。

- 默认：块运行之后拒绝该语句，因为那时才知道值，但在块的宿主变量得到值之前。消息指出长度字段，并提示把声明长度放入其中。
- `measured` 没有来源：如何绑定由 SQLLIB 决定，而不是数据库（范围 `SQL`）。
- `unguaranteed`：`whole`，并给出警告。宿主变量得到完整的值，长度字段得到新的长度，指示变量为 0。这是一种选择，不是更可能的行为：Oracle 可能在长度字段处截断该值，或以错误结束该块。
- 属于该点的：
  - VARCHAR，以及由 `EXEC SQL VAR` 设为 VARCHAR、LONG VARCHAR、VARRAW 或 LONG VARRAW 的项；长度字段为 0 时也是。
  - 静态和动态的块，以及 CALL："The concepts presented earlier for the embedded PL/SQL block holds true for the CALL statement"（10.2，6-16）。所以 INTO 的宿主变量（"which receives the result"）与其他输出变量相同。
- 不属于该点的：
  - 不比长度字段长的值，例如块没有改动的输入；
  - 小于 0 或大于声明长度的长度字段，在块之前被拒绝（[输入](using/input/interpreters.md)）；
  - 比声明长度长的值，另有规则（19c，6.1.3.2，GUID-EDB24807）；
  - 块以外的 SELECT 和 FETCH，那里由 Pro\*COBOL 设置长度字段（4-21）。
- 测试：`a_varchar_of_a_block_with_a_short_length_field_usq096_6_1`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：默认级别、`measured` 和 `unguaranteed`）、`varchar_of_a_block_with_a_short_length_field_guid_9f511045`（crates/cobaltite-rules/tests/unspecified_sql.rs），以及连接数据库的 `a_varchar_with_a_short_length_field_usq096_t0634`（tests/oracle.rs，run 和 Java）。
- 检索记录见 [evidence.md](evidence/sql.md)。

`USQ097`：Oracle 给 Pro\*COBOL 的 COMP、BINARY 或 COMP-4 数据项的数字，其字节放得下，但 PICTURE 放不下，例如 `PIC S9(4) COMP` 中的 10000 到 32767，而 COBOL 把这样的数据项按 PICTURE 截断（IBM 的 TRUNC(STD)；Micro Focus 的 TRUNC"ANSI"，即默认值）。Oracle 把整数写到该数据项的地址（Pro\*COBOL Programmer's Guide 10.2，4-5、4-31、9-2），所以字节中有完整的数字；程序之后在该数据项中看到什么，没有页面说明。

- 默认：在数据项得到该数字之前拒绝语句。消息提示 COMP-5 可以接受它。
- `measured` 没有来源：由编译器决定，而不是数据库（范围 `SQL`）。
- `unguaranteed`：`whole`，并给出警告。数据项的字节中有完整的数字，程序看到的就是它。编译器可能在程序使用它时按 PICTURE 截断。
- 属于该点的：列、组、表、块、CALL 和描述符的宿主变量，以及指示变量和长度字段。
- 不属于该点的：
  - COMP-5，以及 NOTRUNC 或 `MAKESYN "COMP-5" = "COMP"` 下的 COMP，它们按字节处理（[输入](using/input/sql.md#procobol-的二进制宿主变量中的数字)）；
  - 超出字节的数字，那是 Oracle 的错误（4-31）；以及没有符号的数据项中小于 0 的数字（[输入](using/input/sql.md#procobol-的二进制宿主变量中的数字)）：在每个级别都拒绝。
- 测试：`numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：默认级别、`measured` 和 `unguaranteed`）、`integer_beyond_the_picture_of_comp_4_5_4_31_9_2_hrcdrhcdir73`（crates/cobaltite-rules/tests/unspecified_sql.rs），以及编译后的 `sql-oracle-comp-whole-mf` 和 `sql-oracle-comp-refused-mf`（apps/cobaltite-cli/tests/compile）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ071`：没有 DATA 的 ANSI 项，其 TYPE 为 VARRAW、RAW、LONG RAW 或 LONG VARRAW（15、23、24、95，TYPE_CODE=ANSI 时为其负值），由 GET DESCRIPTOR ... DATA 放入其他种类的宿主变量；或其他 TYPE 的项放入 `EXEC SQL VAR ... IS RAW`、`VARRAW`、`LONG RAW` 或 `LONG VARRAW` 的宿主变量。FETCH 按 TYPE 保留这种项的值，而 TYPE 应当是“宿主变量的外部类型”（Pro\*COBOL Programmer's Guide 10.2，10-12）；没有哪一页说明两者不同时 GET 给出什么（第 4-31 页表 4-9 转换的是列，不是项）。在取得任何值之前拒绝。

- `measured`：转换由 SQLLIB 而不是数据库完成，没有可以实测的来源（范围 `SQL`）。`unguaranteed`：没有选择。
- 测试：`ansi_raw_items_without_data_10_12_4_31`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：两个方向、TYPE_CODE=ORACLE 和 ANSI、默认级别和 `unguaranteed`）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ070`：RAW 或文本（例如 VARCHAR2 列给出的）的字节数少于 `EXEC SQL VAR ... IS RAW` 或 `LONG RAW` 的定长宿主变量。RAW 是“fixed-length binary data”，不经转换地取得（Pro\*COBOL Programmer's Guide 10.2，4-6，4-31 的 Table 4-9），但没有哪一页说明这时宿主变量其余部分得到什么；4-18 和 4-19 只讲更长的值。在所有级别都拒绝，在该宿主变量得到任何内容之前。

- 填写宿主变量的是 SQLLIB 而不是数据库，所以没有可以实测的允许来源（scope `SQL`），`unguaranteed` 也没有记录的选择。
- 有 `[database]` 和 `connect` 时同样判定这个点：数据库给出字节，宿主变量得到什么由 Cobaltite 负责。
- 更长的 RAW 不是点：它像文本一样被截断，设置 SQLWARN，指示变量得到其长度（[输入](using/input/sql.md#procobol-的-exec-sql-var-与-arraylen)）。
- 测试：`raw_shorter_than_a_fixed_raw_usq070`（crates/cobaltite-interp/tests/sql/cases.rs，解释器和 Java：RAW 和文本放入 RAW 和 LONG RAW，默认、`USQ070=unguaranteed` 和 `USQ=measured`），`apps/cobaltite-cli/tests/oracle-refused` 的 `raw-shorter` 和 `raw-shorter-text`（数据库：run、编译和 Java），`sql_points_are_refused_at_every_level`（登记表）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ078`：`EXEC SQL VAR ... IS VARRAW` 或 `LONG VARRAW` 的宿主变量（`PIC X(n)`，或由长度项和数据组成的组）得到的字节少于它能容纳的字节时，其数据的其余部分。它得到这些字节，长度字段得到其个数，“to get the length of a VARRAW variable, simply refer to its length field”（Pro\*COBOL Programmer's Guide 10.2，4-8），但没有哪一页说明数据的其余部分得到什么。这些字节是未知的：使用它们的程序在那里结束，在所有级别都如此。

- 填写宿主变量的是 SQLLIB 而不是数据库，所以没有可以实测的允许来源（scope `SQL`），`unguaranteed` 也没有记录的选择。
- 得到的字节、作为输入宿主变量使用（只发送这些字节，4-8）以及程序放入其余部分的字节都是已知的。
- 编译后的程序和 Java 不记录字段中部分字节的未知标记（Java 按整个字段检查），所以在该语句处拒绝，在宿主变量得到任何内容之前。
- 测试：`varraw_rest_is_not_known_usq078_4_8`（crates/cobaltite-interp/tests/sql/cases.rs，解释器：RAW 和文本放入 VARRAW 和 LONG VARRAW 的 `PIC X(n)` 与组，默认、`USQ078=unguaranteed` 和 `USQ=measured`），`apps/cobaltite-cli/tests/oracle-refused` 的 `varraw-rest`（数据库：run、编译和 Java），`sql_points_are_refused_at_every_level`（登记表）。
- 检索记录见 [evidence.md](evidence/sql.md#procobol手册未规定的-exec-sql-各点t03622026-12-24)。

`USQ027`（带 INTO DESCRIPTOR 的 RETURNING ... INTO）已退役：指南有说明（Pro\*COBOL Programmer's Guide 10.2，10-18），Cobaltite 执行它。

`USQ013`（零行的 RETURNING ... INTO）已退役：Cobaltite 接受的语句都到不了它（在 Oracle Database Free 23ai 上实测）。

- 零行的 UPDATE 和 DELETE 以 NOT FOUND 结束，先于这一点。
- 只有 MERGE 返回零行而不报错（`SQL%ROWCOUNT` 为 0，INTO 后的变量不变），而语法还不接受 MERGE 的 RETURNING。该处现在报告 Cobaltite 的缺陷；MERGE ... RETURNING 将需要新的代码。
- INSERT ... SELECT 不接受 RETURNING（ORA-03049）；INSERT ... VALUES 总是返回它的那一行。

`USQ085`（OpenESQL 的 `SELECT INTO` 宿主表找到多于它处理的元素的行）已退役：页面确定了它（SELECT INTO，Visual COBOL 11.0 和 12.0 的 ahi1742952516498、HRDBRHESQL0T；Host Arrays，lld1742952467952；dbhost.htm；The SQLCA Data Structure，iaf1742952518103）。


`USQ030`（比缓冲区长的名字，DESCRIBE 把它放进 Oracle 动态 SQL Method 4 的 SQLDA）已退役：页面确定了截断（Pro*C/C++ Programmer's Guide 19 和 26，15.3.8、15.3.11；与 Pro*COBOL Programmer's Guide 10.2，11-9、11-10 是同一个 SQLDA），长度表取所存内容的完整字符数（15.3.9、15.3.12；11-10、11-11）。设置 `USQ030` 或其旧名 `unspecified.sql.describe-name-too-long` 会在运行前停止。被截断名字的长度是 `USQ160`。

`USQ160`：被截断名字的 CUR-VNAMEL（或 BNDDI-CUR-VNAMEL）：取所存截断名字的完整字符数还是整个名字的（Pro*C/C++ Programmer's Guide 19 和 26，15.3.8、15.3.9、15.3.11、15.3.12；Pro*COBOL Programmer's Guide 10.2、19、26，11-9、11-10、11-11；9.2.0.1 在线版；Pro*COBOL 1.8 Supplement 第 4 章；示例程序；网络；[sql.md](evidence/sql.md)）。程序在此后的 DESCRIBE 之后读取该表时在 DESCRIBE 处拒绝（语句、块结束、EXEC SQL 语句的读取宿主变量、PL/SQL 块、CLOSE 或 FETCH 的游标变量、PREPARE 或 EXECUTE IMMEDIATE 的文本宿主变量、上下文、AT 宿主变量、描述符名宿主变量，以及 OPEN 时除 FOR 外 USING 为空时该游标声明的宿主变量；经 LINKAGE、EXTERNAL、GLOBAL 或 RETURNING 项属于其他程序的存储总是算作读取）；`unguaranteed` 取 `cut`，即所存截断名字的完整字符数，并给出警告。

`USQ161`：语句的项数多于 WITH MAX 时，DESCRIBE INPUT 或 DESCRIBE OUTPUT 在 ANSI 描述符中留下什么（Pro*COBOL Programmer's Guide 10.2、19、26，10-22 至 10-23，Sample Program 12；Database Error Messages 19，154-7，SQL-02149；10-10、10-11、10-19；11-6）。在 DESCRIBE 处拒绝；`unguaranteed` 取 `minus-n`：COUNT = -n（仿照 SQLDFND -11，11-6）、SQLCODE 0、SQLSTATE 00000 且没有项，并给出警告；此后 COUNT 小于 0 的 FETCH ... INTO DESCRIPTOR 什么也不存入，并按 FETCH 本身结束。Cobaltite 不再给出 SQL-02149。示例见 [sql.md](using/input/sql.md#procobol-descriptor-points)，用例 PDC-001 至 PDC-070 见 `design/cases/procobol-descriptor-points.tsv`，PST-401 至 PST-416 见 `design/cases/procobol-statements.tsv`。

清单中没有代码的行：

- 与另一点相同：`USQ009` 到 `USQ011`（数据库上的 `USQ001` 到 `USQ003`）、`USQ040`（`USQ039`）、`USQ042`（`USQ038`）、`USQ018` 到 `USQ020`（`USQ017`：版本 21、22 到 25 和 8.0.5 之前的 ORA-01405 文本，与版本 20 的在同一处拒绝）。
- 不是点，因为用户可以提供所缺的信息（源编码或输入的描述），或是之前已有值不明：`USQ016`、`USQ021` 到 `USQ023`、`USQ036`、`USQ045`。
- 不是点，因为是 Cobaltite 的限制：`USQ024`（Cobaltite 收发的是字符）、`USQ026`（还没有客户端代码页的设置）；`USQ025` 是标签而不是拒绝；`USQ049` 是用户的决定。
- 尚未迁移：`USQ014` 和 `USQ015`（CALL "SQLROWIDGET" 是 CALL，不携带策略）、`USQ012`（不知道语句的解码器）、`USQ048`（COMP5=NO，在读取选项时拒绝）、`USQ050`（COBSQL，在 `cobaltite-semantics` 中）。

## PL/SQL 解释器的点

`UPL001`：子程序有 CHAR 或 NCHAR 的 OUT 或 IN OUT 参数，而实参是另一种文本类型，例如 VARCHAR2。没有手册说明该参数的长度。默认在块执行之前拒绝；`measured` 取实参的长度，与 Oracle Database Free 23.26.4 相同，并给出警告；`unguaranteed` 拒绝，因为没有登记任何选择。

- 长度取自实参的声明，按字节或字符：对 VARCHAR2(10)，`OUT CHAR` 长 10 字节；对 VARCHAR2(10 CHAR) 或 NVARCHAR2(10)，长 10 个字符。返回的值用空格补到这个长度，更长的值在子程序内赋值时报 ORA-06502。实参本身是没有长度的参数时，取它自己的实参的长度。宿主变量的长度是绑定的大小，至少 8191 个字符：值比较短的宿主变量长，因此被[截断](using/input/sql.md#块给出的文本)，与 `plsql = "database"` 相同；该宿主变量有指示变量时在块执行之后拒绝，因为指示变量会得到该绑定的长度。
- 实参不是文本（例如 NUMBER 或 CLOB）时，每个级别都拒绝。
- 只有 `plsql = "interpreter"` 有这个点。`plsql = "database"` 时由 Oracle 决定。`plsql = "interpreter"` 的程序不翻译成 Java。
- 测试：`a_char_out_parameter_of_another_type_in_the_guide`（cobaltite-interp，两个级别）、`the_length_of_a_char_parameter_out_upl001`（cobaltite-description，用两种字符集的 Oracle）、`a_char_parameter_out_for_a_host_variable_upl001`（cobaltite-cli，用 Oracle）、`the_length_of_a_char_parameter_out`（登记表）。
- 查找记录在 [evidence.md](../evidence/plsql.md#plsql-char-parameters)。

`UPL002`：块在引发异常的 SELECT 或 FETCH 之后，或在带 RETURNING INTO 的 INSERT、UPDATE、DELETE 或 MERGE 没有处理任何行之后，读取 INTO 的变量。它的值未定义（PL/SQL Language Reference 23，7-2）。没有行的 SELECT INTO 不属于这个点：变量保持原来的值（Example 12-3，12-8）。默认在块读取它的地方拒绝；`measured` 取 Oracle Database Free 23.26.4 留下的值，并给出警告；`unguaranteed` 拒绝，因为没有登记任何选择。

- 没有行时，变量是语句之前的值；多于一行时是第一行；宿主变量在这两种情况下都是语句之前的值。后面的目标无法接受其值时，它之前的目标已有新值。多于一行时宿主表的元素没有测量过，在 `measured` 时也拒绝。
- 先得到新值或从未被读取的变量没有影响。OUT 或 IN OUT 参数会把未定义的值传出。
- 块留下的这种宿主变量在块之后未知：`run` 和编译后的程序都在查看它的地方结束。
- 使用 BULK COLLECT 时，只有引发异常的 SELECT 或 FETCH 属于这个点：7-2 排除了批量 DML 语句。
- 只有 `plsql = "interpreter"` 才有这个点。使用 `plsql = "database"` 时由 Oracle 决定。使用 `plsql = "interpreter"` 的程序不翻译成 Java。
- 测试：`variables_of_into_undefined_7_2`（cobaltite-plsql，两个级别）、`variables_of_into_undefined_7_2_upl002`（cobaltite-interp，所有级别）、`host_variables_of_a_block_not_known_in_a_compiled_program_7_2_upl002`（apps/cobaltite-cli/tests/compile.rs）、`cases_of_plsql_by_oracle`（cobaltite-description，使用 Oracle）、`variables_of_into_undefined_7_2_upl002`（登记表）。
- 测量记录在 [evidence.md](../evidence/plsql.md#plsql-static-sql)。

`UPL003`：在 `plsql = "interpreter"` 时，CALL 的子程序以没有处理程序接收的 NO_DATA_FOUND 结束，包括代码为 100 的异常。没有手册说明该语句是否以 ORA-01403 结束。默认拒绝，子程序在数据库中的更改被撤销；`measured` 与 Oracle Database Free 23.26.4 相同，并给出警告：SQLCODE 为 0，更改保留，OUT 和 INTO 的宿主变量得不到值；`unguaranteed` 拒绝，因为没有登记任何选择。

- 不属于这个点的有：调用该子程序的块以 ORA-01403 结束；其他异常使 CALL 以该错误结束。
- 测试：`a_call_which_no_data_found_ends_upl003`（crates/cobaltite-rules、crates/cobaltite-interp）、`a_block_which_fails_leaves_nothing_as_in_the_database`（crates/cobaltite-description，需要 Oracle）。
- 查找记录见 [evidence.md](../evidence/plsql.md#plsql-transactions)。

`UPL004`：在 `plsql = "interpreter"` 且没有 `connect` 时，NLS_LANG 的地区的默认日期和时间戳格式、小数点字符、组分隔符、货币符号和一周的第一天，而没有手册写明它们。依赖其中之一的转换默认拒绝；`measured` 对 AMERICA、JAPAN、CHINA、UNITED KINGDOM、GERMANY 和 FRANCE 使用 Oracle Database Free 23.26.4 的设置，并给出警告；`unguaranteed` 拒绝，因为没有记录选择。

- 不属于这个点的有：手册写明的设置，例如 AMERICA 的格式以及 JAPAN、GERMANY 和 FRANCE 的小数点字符，每一级都使用；`connect` 的会话，由数据库给出设置；其他任何地区，每一级都拒绝。
- 测试：`the_formats_of_a_territory_upl004`（crates/cobaltite-rules）、`the_formats_of_nls_lang_by_the_interpreter`（crates/cobaltite-interp）、`the_example_of_units_and_formats_by_the_interpreter`（apps/cobaltite-cli）、`the_territories_of_nls_lang_upl004`（crates/cobaltite-description，需要 Oracle）。
- 查找记录见 [evidence.md](../evidence/plsql.md#plsql-territories)。

`UPL005`：在 `plsql = "interpreter"` 时，块在 EXECUTE IMMEDIATE 的 USING IN OUT 中使用的宿主变量，以及本身就是 EXECUTE IMMEDIATE 文本的块在那里使用的绑定变量。手册规定变量得到新值，而 Oracle Database Free 23.26.4 在程序中（或在外层块的变量中）保留旧值。默认在含有它的块运行之前拒绝；`measured` 保留旧值，直到块中有语句在别处给该变量赋值；`unguaranteed` 给出新值。两者都给出警告。

- 在块内，两个级别下变量都是新值。
- 不属于这个点的有：块的变量、`USING OUT :H`、宿主表的元素，以及写在另一个 EXECUTE IMMEDIATE 文本中的 EXECUTE IMMEDIATE，它的绑定变量不是宿主变量。
- 在 `plsql = "database"` 时由 Oracle 决定。
- 测试：`a_host_variable_in_using_in_out_upl005`（crates/cobaltite-rules、crates/cobaltite-interp，以及需要 Oracle 的 crates/cobaltite-description）、`a_host_variable_in_using_in_out`（crates/cobaltite-plsql）。
- 查找记录见 [evidence.md](../evidence/plsql.md#plsql-host-variable-in-out)。

## JSON

这些点经由同一条路径进入 `check`、`run` 和 `test` 的 JSON。

- 运行前发现的点（降级、选项、拷贝簿）是一条类别为 `unspecified` 的诊断：

  ```json
  {"severity": "warning", "kind": "unspecified", "id": "UCI031", "name": "unspecified.cics.read-update-twice",
   "class": "unknown", "level": "unguaranteed", "source": null, "text": "...", "position": {...}}
  ```

  - 级别为 `refuse` 时它是 `error`，计入退出码 1，与现在的 `run.program.not-executable` 相同。
  - 级别为 `measured` 时 `source` 是 `{"name": "oracle-free", "version": "23.5"}`。
- 运行中发现的点列在 `run` 文档的 `"unspecified": [{"id", "name", "class", "level", "source", "count", "position"}]` 中，带第一次的位置和到达的次数。
- 运行中的拒绝以 `end: "error"` 结束，`failure` 中加上 `"id"`。
- 文本输出中，每个通知在最后、程序输出之后，作为标准错误上的一行。
- `run.rules.assumed` 保留到运行时规则迁移到登记表为止。
- `cobaltite_cli::unspecified` 写出诊断和列表，[json.md](using/json.md) 说明它们。诊断的 ID 是点的代码，与 lint 相同，所以 `cobaltite_semantics::ids` 不列出它们。
- `run` 文档总是带 `unspecified` 列表，没有到达任何点时为 `[]`。目前只有解释器填写它：在 `test --java` 和 `test --compiled` 下，拒绝从失败文本得到 `error.id`，但还不列出接受的点。

## 测试

- 登记表：代码唯一且格式正确，不复用，每个条目都有分类、查找记录和取值；代码中询问的每个代码都在登记表中，登记表中的每个条目都在产品代码的某处被询问：即字面的 `decide("CODE"` 或 `decide_at("CODE"`；测试（`tests` 和 `test` 文件夹）与标记 `#[cfg(test)]` 的项不算，因此位置被删除或改名的条目会失败。随模块登记而尚未询问的点（`UMQ001`、`URR035`）列为尚未询问（`crates/cobaltite-rules/tests/unspecified.rs` 中的 `NOT_YET_ASKED`）；该列表只减不增。
- 每个点：一个 `refuse` 的测试，以及它提供的每个级别各一个测试，写明代码和手册页。
- 实测值：一个写明代码、来源及其版本的测试。来源可用时（`COBALTITE_COBC`、`COBALTITE_ORACLE`、`tools/mq-qm.sh` 的 MQ 队列管理器），它对照来源检查记录的值；来源不可用时，它检查使用的是记录的值。
- 文档中的代码表由登记表生成，由测试保持两者一致。

## 没有值的运行时规则

方言因为手册没有确定而没有值的运行时规则是登记表中的点，由解析器在降低（lowering）程序时决定。

- `cobaltite-rules` 的 `run.rs` 中的 `POINTS` 按范围列出每条这样的规则的点：即上面的 `URR020`、`URR040`、`URR041`、`URR042` 四个点。
- `Rules::for_programs` 用规则携带的策略逐条询问解析器。被拒绝的点仍是未知，`cobaltite-ir` 的 `needs` 拒绝依赖它的部分。其文本以该点的拒绝结尾，说明怎样接受它。
- 被接受的点把记录的值或实测值给予其规则。程序带着通知，`run`、`ir`、`compile` 和 `java` 把它显示为 `unspecified` 类的警告，每个源文件一次。
- 解释器、Java 和编译后的程序降低同样的程序，所以作出同样的决定。
- 点被拒绝期间，其规则取该点 values 中的第一个值。只有所有值都得到相同结果的位置才读它，例如 RM/COBOL 的 `run.arithmetic` 只在最多 30 位的 `+`、`-`、`*` 中被读取。

仍未完成（这部分的规模估计偏小，见台账任务）：

- `SELDOM_NEEDED` 保留，用于不适用于某个方言的规则，或者手册说明的行为不是该规则任何值的规则。RM/COBOL 没有值的规则大多属于此类，例如 `run.integer-dates`，因为 RM/COBOL 没有内部函数。它们不是手册没有确定的行为，所以不是点（见“不在登记表中的内容”）。
- `RunRules` 的字段是公开的。要让访问函数询问解析器、使任何位置都不能不经决定就读到值，每个读取的位置都必须处理拒绝：约 1,100 处。
- `run.arithmetic` 的 `is_limited` 和 `is_exact` 仍被用于其本身以外的事：`cobaltite-ir` 的 `environment.rs`、`lower.rs`、`operands.rs`、`national.rs`，`cobaltite-runtime` 的 `calls.rs`，`cobaltite-interp` 的 `lib.rs`。
- 降低时发现的拒绝是 `not-executable` 类的诊断，文本中带有代码。它还不是以代码为 `id` 的 `unspecified` 类，因为 `cobaltite_ir::Error` 没有存放代码的字段。
- 以证据 `open` 或 `assumed` 执行的规则（清单中 `URR026` 到 `URR039`、`URR056` 和 `URR057` 里带有这种证据的）还没有被询问。默认拒绝它们会拒绝每个带文件、`CALL` 或 `COMP-5` 项的 Micro Focus 程序，所以各 crate 的测试和示例要先显式设置级别。
- `SELDOM_NEEDED` 仍为 `run.arithmetic`、`run.program-names`、`run.files.declaratives-after-close` 和 `run.files.first-declarative` 保留替代值。语法有对应的点时，由解析器设定规则；用户的规则文件没有对应的点时，与以前一样，只在程序需要处才被拒绝。这些替代值尚未去掉。

## 解释器、Java 和编译后的程序

三者在每个级别上必须做同样的事。

- 运行前发现的点在 `cobaltite-ir` 和语义分析中决定，三者共用。
- 运行中发现的点在 `cobaltite-runtime` 和 `cobaltite-description` 中决定，解释器和编译后的程序共用。
- Java 保持纯 Java。`Unspecified.java` 持有 Rust 在每个点、每个级别上的决定及其文字；`crates/cobaltite-java/tests/unspecified.rs` 生成它（`COBALTITE_WRITE_UNSPECIFIED=1`），与文件比较，并用 `java` 运行它，逐个决定与 Rust 比较。
- 翻译后的程序以表的形式带有解析好的策略（`Policy::resolved`），像 Rust 代码询问 `decide` 那样询问 `Unspecified.decide(code, level)`。
- 警告和拒绝在各处文字相同：由模块中的一个函数写出，`Unspecified.java` 中也有同样的文字。
- `cobaltite java` 对分析和降级所接受的点给出与 `run` 相同的警告行，每个文件一次（`apps/cobaltite-cli/tests/unspecified.rs` 中的 `java_warns_as_run_does_uca017_hrlhlhooxt08_udt042_hrlhlhpdf60a`）。
- 交叉检查测试让每个用例在三个级别下分别经过解释器、Java 和编译后的程序，逐字节比较输出、结束方式、失败和 `unspecified` 列表。
- 无法实现所选值的后端会拒绝，并带上代码和后端的名称。

## 清单

[unspecified-inventory.tsv](../unspecified-inventory.tsv) 列出因手册未写或称结果未定义而拒绝的位置、没有值的运行时规则，以及以证据 `open` 或 `assumed` 接受的运行时规则。

- 各行的来源：在 `crates/` 中按拒绝文字的措辞查出并人工筛选的位置；运行时未定义的结果；没有值的运行时规则（`SELDOM_NEEDED` 的替代值，以及拒绝整个运行的那一处）；被接受的规则；MQ；以及之后登记的每一点。
- 分类是初步判断：`undefined`、`unspecified`，多数行是 `unknown`。
- 每个已登记的点都有一行，写在它的代码下，或写在当初建议的代码下并由状态列给出它的代码（测试 `every_point_has_a_row_in_the_inventory`，crates/cobaltite-rules）。
- 代码是建议。登记表任务会合并属于同一个点的位置，例如解释器和编译后程序中的同一项检查。

清单显示：

- 登记表中有实测值的点：`UCA001`、`UCA002`、`UDT044`、`UDT045`、`UFI030` 和 `UFI049` 在 GnuCOBOL 上测得；`USQ006`、`USQ007`、`USQ008`、`USQ051`、`USQ056`、`USQ060`、`USQ061`、`USQ062`、`USQ068`、`USQ120`、`USQ122`、`UPL001`、`UPL002`、`UPL003`、`UPL004` 和 `UPL005` 在 Oracle Database Free 上测得。
- 以 GnuCOBOL 为来源的屏幕位置（`USC`）已实测：成为 GnuCOBOL 方言的规则，或仍然拒绝并附有实测结果。
- 运行时规则（`URR`）中，只有 `ISO1985` 的规则采用 GnuCOBOL 的值。
- SQL 的点（`USQ`）中，Micro Focus OpenESQL 的点没有来源。每个 Pro*COBOL 的点都要先确认是由数据库还是由 SQLLIB 决定；只有前者可以实测。
- MQ：程序没有声明二进制项时 MQLONG 字段的字节序，以及与 C 声明不同的 MQSD 的 COBOL 声明。
- PL/SQL：按这些措辞没有找到任何点。解释器的多数拒绝是尚未实现的内容；它的点（`UPL`）的来源是 Oracle Free。

## 未决问题

- 已决定：现在以证据 `open` 或 `assumed` 执行的运行时规则加入登记表，与所有点一样默认拒绝。需要它们的测试和示例明确设置级别。
- 有 GnuCOBOL 来源的条目：实测会使它们成为规则，这是现有的证据规则。登记表只在实测之前保留它们。

## 实现

任务按以下顺序。第一个任务先于其他所有任务；之后各领域的任务可以并行。

1. 模块：登记表格式、加载、解析器、来自 `cobaltite.toml` 和 `--unspecified` 的 `Policy`、通知收集处、诊断和 JSON 字段、`Unspecified.java` 及其生成器、登记表的测试、文档（json.md、本页）。此时还不迁移任何点。已完成。
2. 运行时规则：去掉 `SELDOM_NEEDED`，`RunRules` 改用询问解析器的访问函数，并拆分被用于其他事情的规则。
3. 每个领域一个任务，把它的位置迁移到解析器上：登记表条目、查找记录、各级别的测试，以及 Java 一侧。
   - 先做 Micro Focus 和 Pro*COBOL：`UAR`、`UDI`、`USQ`，然后 `UOO`、`UXJ`、`USC`、`UNC`、`UDT`、`UFI`、`UCA`、`UCB`。
   - 然后 `UCI`、`UDL`、`UMQ`。
   - GnuCOBOL 的点用 `cobc` 实测，改为规则。
