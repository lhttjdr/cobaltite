# Linter

`cobaltite lint` 报告合法但可疑、有风险或违反风格的 COBOL 代码，每条结果都带稳定的规则 ID。它先运行 `cobaltite check` 的分析，所以 `check` 的错误也一并报告；`check` 本身的结果不变。本页是设计：什么算 lint、什么不算，规则及其设置，源码中的抑制，以及输出。

状态：[步骤](#步骤)的第 1 到 5 步已完成，第一批 7 条规则全部完成，后续规则已完成 12 条。规则分批加入，每条都由自己的测试固定；[规则](#规则)中的表说明哪些已经有了。

## 错误与 lint

`check` 报告的内容保持原来的类别和严重度。只有合法但可疑的才是 lint：

| `check` 现在报告的 | 类别 | 是否 lint |
|---|---|---|
| 不能解析的源码 | syntax error | 否：总是错误 |
| 所选方言之外的语法（`--strict`） | dialect | 否：由方言检查决定 |
| 失败的 COPY、REPLACE 和指令 | preprocessing | 否 |
| 错误的程序（`Certainty::Sure`）：未定义的名字、错误的类型和长度、参数不匹配 | problem | 否：总是错误，不能抑制 |
| Cobaltite 无法判断的（`Certainty::Unsure`）：缺少的 copybook、尚未支持的语法 | uncertain | 否：这是关于 Cobaltite 的，不是关于程序的 |
| 能编译但什么也不做的（`Certainty::Remark`） | remark | 是：每种都有下面的规则 ID |

因此：

- 错误和 uncertain 不能关闭也不能抑制。lint 设置不会掩盖缺陷。
- `check` 的 remark 成为 lint 规则，ID 见[表](#规则)。`check` 仍像现在一样输出它们，并带上 ID；`lint` 可以像其他规则一样配置它们。

## 规则

每条规则有：

- **ID：** `lint.<group>.<name>`，小写，与 `check --json` 的 JSON 格式约定一致。ID 一经给出不改、不复用。退役的规则在表中保留 ID 并标明退役。
- **默认严重度：** `error`、`warning`、`info` 或 `off`。
- **依据：** 手册页、标准，或"风格"。风格规则注明是风格。说某事未定义或已废弃的规则写明出处页，其测试也写明该页。
- **测试：** 至少一个被报告的程序和一个相似但不被报告的程序，在 `crates/cobaltite-lint/tests`。

`cobaltite lint --list-rules` 列出规则及其默认值；有测试比较它和这里的表，使两者不会走样。

### `check` 的 remark 对应的规则

这些已经存在，现在给它们 ID 和设置。`check` 输出每条 remark 时带上 ID：`remark: text [ID]`。

| ID | 默认 | 内容 | 依据 |
|---|---|---|---|
| `lint.flow.never-executed` | warning | 没有路径能到达的段落、节或语句（只有 `EXIT` 的段落除外） | `check` 的控制流分析 |
| `lint.data.never-used` | warning | 赋给数据项后从未使用的值 | `check` 的数据流 |
| `lint.data.used-before-set` | warning | 在任何语句赋值之前使用、且没有 `VALUE` 的数据项 | `check` 的数据流 |
| `lint.data.never-set` | warning | 被使用但从未被赋值的数据项 | `check` 的数据流 |
| `lint.data.impossible-value` | warning | 条件名的值是其数据项不可能取到的 | `check` |
| `lint.data.never-equal` | warning | 与数据项永远不可能相等的字面量做相等比较 | `check` |
| `lint.data.truncated` | warning | 值在去处丢失符号、小数、高位数字或字符 | `check` |
| `lint.data.not-a-number` | warning | 给数值项的值不是数字 | `check` |
| `lint.data.subscripts` | warning | 表中数据项的下标少于所需，有的编译器当作第一个元素 | `check` |
| `lint.data.undefined-after-constant` | warning | 常量条件之后未定义的名字，cobc 对此只给警告 | `check` |
| `lint.call.unknown-program` | info | 所调用的程序不全已知的 `CALL` | `check` |
| `lint.call.arguments` | warning | 就已知的部分看，可能与被调程序参数不符的实参 | `check` |
| `lint.portability.not-all-compilers` | warning | 不是所有编译器都能做的：某些数据的移动、比较、计算或传递 | `check`，按各编译器的规则 |
| `lint.cics.commarea` | warning | 可能放不下的 COMMAREA、容器或 `START` 的数据 | `check` |
| `lint.sql.oracle-ifdef` | info | `EXEC ORACLE IFDEF` 和 `IFNDEF` 中没有任何地方定义的符号 | `check` |
| `lint.sql.values-first-element` | warning | `VALUES` 中宿主表与标量混用，只用到第一个元素 | Pro\*COBOL Programmer's Guide 10.2，7-10 |

抑制注释本身也是规则的结果：

| ID | 默认 | 内容 | 依据 |
|---|---|---|---|
| `lint.meta.unused-allow` | warning | 什么也没关闭的抑制注释 | 本页 |
| `lint.meta.bad-allow` | error | 没有写规则、或不是规定写法的抑制注释 | 本页 |

### 第一批规则

按此顺序实现，测试加入后即算完成：7 条都已完成。

| ID | 默认 | 内容 | 依据 |
|---|---|---|---|
| `lint.flow.alter` | warning | `ALTER` | ANSI X3.23-1985 中的废弃元素（附录 C），ISO/IEC 1989:2002 中已没有；GnuCOBOL 3.2 的 `config/cobol85.conf`（`alter-statement: obsolete`）和 `cobol2002.conf`（`unconformable`） |
| `lint.flow.go-to` | off | `GO TO` | 风格 |
| `lint.flow.fall-through` | info | 被 `PERFORM` 执行、又会穿透到下一段落的段落 | 风格；由 `check` 的控制流分析找出 |
| `lint.data.unreferenced` | info | 没有任何语句和其他数据项引用的数据项 | 风格 |
| `lint.scope.implicit-end` | info | `IF`、`EVALUATE`、`READ` 等有范围结束符的语句，用句号而不是其 `END-` 结束 | 风格；显式范围结束符始于 ISO 1989:1985 |
| `lint.sql.no-where` | warning | 嵌入 SQL 中没有自身 `WHERE` 的 `UPDATE` 或 `DELETE`（`WHERE CURRENT OF` 算有） | 风格：会改动所有行 |
| `lint.sql.select-star` | warning | `SELECT *` 或 `SELECT t.*`，列经 `INTO` 或游标读入宿主变量；子查询和 `INSERT ... SELECT` 中的不算 | 风格：列变化后宿主变量就不再对应 |

### 以后的规则

以下后续规则已完成：

| ID | 默认 | 内容 | 依据 |
|---|---|---|---|
| `lint.style.magic-number` | off | 过程部中 0 和 1 以外的数值字面量，以及 `allowed` 所列之外的值 | 风格 |
| `lint.size.nesting` | warning | 嵌套深度超过 `max-depth` 的语句（`IF`、`EVALUATE`、内联 `PERFORM`、`SEARCH`） | 风格 |
| `lint.size.paragraph` | warning | 行数超过 `max-lines` 的段落 | 风格 |
| `lint.sql.unchecked` | warning | 嵌入 SQL 没有生效的 `WHENEVER SQLERROR`（转到段落、执行段落或停止），之后的控制流在下一个 SQL 语句之前也没有检查 `SQLCODE` 或 `SQLSTATE` | 风格：错误没有被处理；WHENEVER 见 Pro*COBOL Programmer's Guide 10.2, 8-15 |
| `lint.flow.go-to-out-of-range` | warning | 从活动的 `PERFORM` 范围内 `GO TO` 到范围外 | 风格：此时由哪个 `PERFORM` 返回因编译器和设置而异（HRCDRHCDIR6T，PERFORM-TYPE；docs/compatibility.md） |
| `lint.copy.replacing-clash` | warning | `COPY ... REPLACING` 后与程序中其他名字相同的名字 | 风格：两个名字相同 |
| `lint.sql.host-length` | warning | 字符型宿主变量的字符数少于它从 `SELECT ... INTO` 或 `FETCH INTO` 得到的 VARCHAR2 或 CHAR 列的 `CHAR_LENGTH` | Pro*COBOL Programmer's Guide 10.2, 4-19（文本按宿主变量截断）；需要数据库 |
| `lint.cics.resp-unchecked` | warning | 可能返回异常条件的 `EXEC CICS` 命令，没有 `RESP`、`RESP2` 或 `NOHANDLE`，且程序中也没有 `HANDLE CONDITION` 或 `IGNORE CONDITION` | CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1，1991），1.5 节，42–44 页：没有 `RESP`、`NOHANDLE` 或 `HANDLE CONDITION` 时，多数条件的标准动作是异常结束任务；风格：条件没有被处理 |
| `lint.cics.resp2-without-resp` | warning | 有 `RESP2` 而没有 `RESP` 的 `EXEC CICS` 命令 | CICS TS for z/OS，RESP and RESP2 options：`RESP2` 只能在给出 `RESP` 时给出；风格：命令有误 |
| `lint.file.status-unchecked` | warning | 带 `FILE STATUS` 的文件，其输入输出语句之后、同一文件的下一个输入输出语句之前，没有可达语句检查状态 | ISO/IEC FCD 1989:2001（COBOL 2002），9.1.13 与 12.3.4.7：`CLOSE`、`DELETE`、`OPEN`、`READ`、`REWRITE`、`START`、`UNLOCK`、`WRITE` 的 I-O 状态在 `FILE STATUS` 项中；风格：没有检查状态 |
| `lint.scope.missing-end-program` | warning | 包含其他源单元、被包含在其他源单元中或位于其他源单元之前，却没有 `END PROGRAM` 的程序 | Micro Focus Language Reference（Enterprise Developer 10.0 的 HRLHLHPDF102），End markers，语法规则：包含其他源单元、被包含在其他源单元中或位于其他源单元之前的源单元必须有结束标记；风格：编译器需要它 |
| `lint.names.duplicate-procedure` | warning | 与同一节（不在节中时为同一程序）的另一段落同名，或与程序另一节同名的段落或节 | ISO/IEC FCD 1989:2001（COBOL 2002），8.4.1.1.2 第 5 条：被显式引用时，段落名在同一节内不得重复；风格：两个过程同名 |

目前没有候选。

**`lint.sql.host-length` 的数据库：** 对 `SELECT ... INTO` 以及游标的 `FETCH INTO`，当选择列表全都是普通列引用时，按顺序把每个字符型宿主变量（`PIC X`、`A` 或字母数字编辑型：其 `PICTURE` 的字符位数）和选择列表的列比较。只检查 `VARCHAR2` 或 `CHAR` 列，且其 `CHAR_LENGTH` 大于宿主变量的字符数；`NUMBER` 列和数值型宿主变量暂不检查。长度来自 `ALL_TAB_COLUMNS`（`CHAR_LENGTH` 和 `DATA_LENGTH`，连接用户的模式中的表），所以这条规则需要数据库：

- `cobaltite lint --sql oracle --input <desc.toml>`：描述文件中的 `[database]` 有 `connect`。没有 `--input`、没有 `connect`，或规则为 `off` 时，它什么也不做，也不连接数据库。`--project` 中设置为 `sql = "oracle"` 的文件暂不检查。
- 凭据不写在文件里，而是环境变量 `COBALTITE_DATABASE_USER` 和 `COBALTITE_DATABASE_PASSWORD`。缺少其中任一个时，lint 给出明确消息并以退出码 2 停止；数据库连不上或拒绝凭据时以退出码 3 停止。
- 需要 cargo feature `oracle`。和其余 Oracle 测试一样，没有 `COBALTITE_ORACLE` 时 Oracle 测试为 `ignored` 并说明（`tools/oracle-test.sh`）。

## 设置

设置写在 `cobaltite.toml` 的 `[lint]` 节，和其他命令一样通过 `--project` 读取：

```toml
[lint]
# 每条规则的严重度："error"、"warning"、"info" 或 "off"。未写的规则用默认值。
rules = { "lint.flow.go-to" = "warning", "lint.sql.select-star" = "off" }

# 只对部分文件：在 [lint] 之后，所以对这些文件优先。
[[override]]
files = "old/**"
lint = { rules = { "lint.flow.go-to" = "off" } }
```

- 每个文件的顺序：默认值，然后 `[lint]`，然后 `files` 匹配它的每个 `[[override]]` 的 `lint`，最后是命令行的 `--rule ID=severity`（可以给多次）。
- 不是规则的 ID，或不是这四种之一的严重度，是 `cobaltite.toml` 的错误。不论读哪些文件，`check` 和 `lint` 都以退出码 2 停止。
- 对 `check` 的错误或 uncertain 的设置也是这种错误：它们在这里没有 ID。
- 有 `--project` 时，`check` 和 `lint` 按项目对每个文件的设置（格式、方言、copybook、SQL 等）读取，和 `run` 一样。命令行上表示同样内容的选项会被拒绝，和其他命令一样。
- `[lint]` 不改变 `check` 的输出。
- 有选项的规则在 `[lint.options."ID"]` 中设置选项：`lint.size.paragraph` 的 `max-lines`（默认 100）、`lint.size.nesting` 的 `max-depth`（默认 5）、`lint.style.magic-number` 的 `allowed`（数字列表，默认为空；0 和 1 总是允许）。对没有选项的规则写选项、写了不存在的选项名、值的类型不对、或数字小于最小值（1），都是文件错误，和不是规则的 ID 一样。`[[override]]` 也可以为其中的文件设置选项。
- 尚未支持：非通常的换行符（`[parser]` 的 `line-endings`、`sticky-line-endings`）。有 `--project` 时 `check` 和 `lint` 拒绝它们，因为它们的解析器不能对单个文件采用这些设置。

## 源码中的抑制

用注释关闭某一部分源码的规则。它是普通注释，所以任何编译器都会忽略：

- 固定格式下用注释行：指示区为 `*`，所有方言都接受（Micro Focus 用 `MFCOMMENT` 时也一样，HRCDRHCDIR4F）。
- 行内 `*>` 只用于有它的方言；解析器也只在这些方言中接受它。

注释标记之后的文本：

| 文本 | 关闭范围 |
|---|---|
| 行尾 `*>` 之后的 `cobaltite-lint: allow ID[, ID...]` | 该行 |
| 单独一行的 `cobaltite-lint: allow-next ID[, ID...]` | 下一个非注释行 |
| 段落或节中的 `cobaltite-lint: allow-paragraph ID[, ID...]` | 该段落或节 |
| 任意位置的 `cobaltite-lint: allow-file ID[, ID...]` | 该文件，或它所在的 copybook |

```cobol
      * cobaltite-lint: allow-next lint.flow.go-to
           GO TO 9000-ABEND.
```

- ID 要逐个写出，没有"all"。不是规则的 ID 报告为错误。
- 什么也没关闭的抑制本身被报告为 `lint.meta.unused-allow`（warning），以便找出过时的抑制。
- `check` 的错误和 uncertain 不能抑制。

## 输出

- **文本：** 与 `check` 相同：`file:line:column: severity: text [ID]`。
- **JSON：** `cobaltite lint --json`，即 `check --json` 的文档，`"command":"lint"`。每条结果有 `id`、`severity` 和 `position`，写法与 `check --json` 相同，位置与控制流、数据流导出一致：行从 1 开始，列按字符计，`copy` 为 `COPY` 语句链。规则可以附加 `related`（例如穿透的 `PERFORM`），改法确定时附加 `fixes`。
- **退出码：**
  - 0 没有发现；
  - 1 有错误，或有严重度为 error 或 warning 的 lint 结果；
  - 2 设置或命令行有误；
  - 3 文件无法读取。

  严重度为 info 的结果不影响退出码。

## 实现位置

- **crate：** `crates/cobaltite-lint`。每组规则在 `src/rules/` 下有自己的文件（见[编写规则](#编写规则)），带 ID、默认值、依据和查找函数。它们遍历 `cobaltite-semantics` 的模型：`Program`、其控制流和数据流，以及语法树。
- **设置：** `cobaltite-project` 的 `Config` 中的 `[lint]` 字段。
- **命令：** `apps/cobaltite-cli` 中与 `check` 并列的 `lint`。
- **以后：** 语言服务器显示结果，规则 ID 作为诊断的 code。

## 编写规则

每条规则放在 `crates/cobaltite-lint/src/rules/` 下所属组的文件里，一人一个文件：

- `flow.rs`、`scope.rs`、`sql.rs`、`data.rs`、`size.rs`、`style.rs`、`copy.rs`、`cics.rs`、`file.rs`、`names.rs` 是各组的规则；`meta.rs` 放关于 linter 自身的规则的 ID；`mod.rs` 按顺序调用各组函数。新组是新文件，并在 `rules/mod.rs` 中加 `pub mod <组>;`。
- `crates/cobaltite-lint/src/lib.rs` 中的 `RULES` 表和 `RuleOption` 是注册表。只有 linter 负责人改它和 `rules/mod.rs`：新规则在这里登记 ID、默认严重度、`what`、`basis` 和选项。
- 规则返回 `(ID, node, text)`：node 是结果所在，其第一个 token 的行和列就是输出的位置。严重度、`off`、抑制注释和 `--rule` 由 `lib.rs` 的 `finding()` 统一处理，规则本身不看它们。基于模型的规则和 `check` 的 remark 一样，跳过有缺口的程序（`flow.complete`、`gaps`）。

同一次提交里还要写：

- **ID：** 在组文件中声明 `pub const X: &str = "lint.<组>.<名>";`（小写，名字中用 `-`，组就是文件名），并在 `rules/mod.rs` 中导出。ID 一经给出不改、不复用。
- **依据：** 手册页（写明页 ID，如 `HRLHLHPDF…`、`HRCDRHCDIR…` 或 `GUID-…`）及其内容；标准（如 ANSI X3.23-1985 附录 C）；"实测"并写明方法；或"风格"并用几句话说明理由。不与厂商编译器比较（GnuCOBOL 任意 `-std` 都可以）。文档或规则中引用的手册页由 `cargo test -p cobaltite-rules --test manual_pages` 检查，需要测试中写出该页 ID。
- **选项：** 有选项的规则在 `RULES` 中以 `RuleOption`（名字、说明、默认值、最小值）列出，用 `settings.int`/`settings.ints` 读取，测试覆盖默认值和被拒绝的情况。
- **文档，同一次提交：** 在 `docs/lint.md`、`docs/zh/lint.md`、`docs/ja/lint.md` 的[规则](#规则)表中加一行：`| `ID` | 默认 | 内容 | 依据 |`。`the_docs_have_the_rules` 比对默认值与 `RULES`；`every_remark_has_a_rule` 检查 ID 的格式和唯一性。在[设置](#设置)中提到选项。
- **测试：** `crates/cobaltite-lint/tests/<组>.rs`，用 `mod common; use common::*;`（`lint`、`lint_with`、`lint_options`、`lint_in` 返回行号、ID 和严重度）。测试要找到的、不应找到的，以及注释关闭规则；测试注释中写出依据。CLI 的端到端测试（`--project`、`--rule`、`--json`）放在新文件 `apps/cobaltite-cli/tests/lint_<组>.rs`：`--json` 的结果 `id` 是规则，`kind` 为 `"lint"`，位置与 `check --json` 相同。
- **提交前：** 先合 `main`，少量多次；`cargo check --tests` 无警告；跑 `cobaltite-lint` 和 `cobaltite-cli` 的测试；报告 sha。

## 步骤

1. 本设计（en/zh/ja）。
2. 已完成：crate、文本输出的 `cobaltite lint`、`--rule` 和 `--list-rules`、抑制注释，以及 `check` 的 remark 的 ID。
3. 已完成：`cobaltite.toml` 的 `[lint]`（`[[override]]` 中也可以），以及 `check` 和 `lint` 的 `--project`，按项目对每个文件的设置读取。
4. 已完成：第一批规则，各带测试。
5. 已完成：`lint` 的 JSON 输出，用 `check --json` 的文档，`"command": "lint"`（docs/json.md）。
6. 以后的规则。已完成：`lint.style.magic-number`、`lint.size.nesting`、`lint.size.paragraph`、`lint.sql.unchecked`、`lint.flow.go-to-out-of-range`、`lint.copy.replacing-clash`、`lint.sql.host-length`、`lint.cics.resp-unchecked`、`lint.cics.resp2-without-resp`、`lint.file.status-unchecked`、`lint.scope.missing-end-program`、`lint.names.duplicate-procedure`。
