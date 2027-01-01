# 机器可读输出（`--json`）

`check`、`lint`、`run`、`test` 和 `rules` 的 JSON 输出，供工具和 AI 代理使用。

相关：[graph-export](../ai/graph-export/README.md) · [lint](lint.md) · [ai-loop](../ai/ai-loop.md) · [文档目录](../README.md#文档目录)

`cobaltite check --json`、`cobaltite lint --json`、`cobaltite run --json`、`cobaltite test --json` 和 `cobaltite rules --json` 把结果写成一个 JSON 文档，输出到标准输出，供工具和开发 COBOL 的 AI 代理使用。位置和名字的写法与 CFG/DFD 导出相同（graph-export.md 的 "Ids" 和 "Positions" 两节），两者可以对接。

测试在 `apps/cobaltite-cli/tests/json.rs`；rules 的测试在同一文件夹的 `input.rs`。

## check 的文档

```json
{
  "version": 1,
  "command": "check",
  "files": ["src/MAIN.cbl"],
  "diagnostics": [
    {
      "severity": "error",
      "kind": "problem",
      "id": "check.names.undefined",
      "text": "UNDEFINED-ONE is not defined",
      "position": {
        "file": "src/INNER.cpy", "line": 1, "column": 22, "end_line": 1, "end_column": 34,
        "copy": [
          { "file": "src/MAIN.cbl", "line": 7, "column": 12 },
          { "file": "src/OUTER.cpy", "line": 2, "column": 14 }
        ]
      }
    }
  ],
  "summary": { "errors": 1, "warnings": 0, "infos": 0 },
  "exit": 1
}
```

- `version`：格式的版本，现在是 1。
  - 只有字段改变含义或被去掉时才变。
  - 新字段可以不升版本就加入，所以读取方应忽略不认识的字段。
- `command`：`check`（lint 为 `lint`，见[lint 的文档](#lint-的文档)）。
- `files`：检查过的文件，写法同位置的 `file`。
- `diagnostics`：先是关于设置的，它们不属于任何文件；然后按文件顺序排列。
  - 每个文件里先是解析器的，再是检查的。
  - 然后是 `--for` 的拒绝，最后是文件之间调用的。
- `for`：只在有 `--for` 时出现，见 [run、compile 和 java 拒绝的内容](#runcompile-和-java-拒绝的内容)。
- `summary`：各严重程度的诊断各有几条。
- `exit`：退出码，也就是进程的退出码。
- 文档写在一行里，标准输出上没有别的内容。标准错误上只有关于设置的警告（`check.dialect.patch-unlisted`、`check.dialect.cobcpy-replaced`、`check.encoding.environment-disagrees`，文档里也有；最后一种在标准错误上只报第一个文件，文档里每个文件都有），以及还没有文档就结束时的原因（退出码 2 和 3）。

## 诊断

| 字段 | 含义 |
|---|---|
| `severity` | `error`、`warning` 或 `info` |
| `kind` | 文本输出里的那个词：`syntax`、`dialect`、`preprocessing`、`problem`、`uncertain`、`remark`、`lint`、`unspecified` |
| `id` | 诊断的内容，各版本之间不变（见“IDs”）：那里的表中的 `check.*` 或 `run.*`，提示（remark）和 `lint` 的结果为其规则的代码，如 `FLW001`（`lint --json`，见 [lint.md](lint.md)） |
| `name` | 只用于提示和 `lint` 的结果：规则的名称，如 `lint.flow.never-executed` |
| `group` | 只用于提示和 `lint` 的结果：规则的组，如 `flow` |
| `source` | 只用于提示和 `lint` 的结果：规则的来源：`ISO`、`MF`、`IBM`、`CICS`、`Oracle`、`check`、`style` 或 `lint` |
| `text` | 消息，与文本输出相同 |
| `position` | 位置（见下）；在文件里没有具体位置时只有 `file` 和 `copy`；关于设置的消息不属于任何文件，这里是 `null` |
| `refused_by` | 只在有 `--for` 时：拒绝它的命令，如 `["run", "compile"]`（见 [run、compile 和 java 拒绝的内容](#runcompile-和-java-拒绝的内容)） |

种类与严重程度的对应：

| 种类 | 严重程度 | 是否计入退出码 1 | 含义 |
|---|---|---|---|
| `syntax` | `error` | 文件无法解析时计入 | 解析器的错误，以及 "Could not parse FILE" |
| `syntax` | `warning` | 否 | 解析器的警告 |
| `syntax` | `info` | 否 | 无法单独读取的 copybook，因为它只是描述项或语句的一部分（[source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)）；只在 `--json` 中。它以一条诊断代替那些错误 |
| `dialect` | `error` | 是 | `--strict` 发现的、check 算作问题的内容 |
| `preprocessing` | `warning` | 否 | 预处理的问题，例如找不到 copybook；没有 `--preprocess` 时，每个含有未读取语句的文件报告一条（[副本](copybooks.md#没有完成的-copy-会让程序停下)） |
| `problem` | `error` | 是 | 确定的问题 |
| `not-executable` | `error` | 是 | 不能执行、编译或翻译的内容：由 `run` 给出，`check` 在有 `--for` 时也给出 |
| `not-executable` | `warning` | 否 | 只有运行到该处才会使运行结束的内容：由带 `--for run` 或 `compile` 的 `check` 给出（`run.program.shared-name`、`run.program.letters`、`run.program.routine-address`）；最后一个也由 `run` 和 `test` 给出 |
| `uncertain` | `warning` | 否 | 可能是缺少 copybook 或语法不受支持造成的问题，或本意可能不同的情况：源程序中没有程序，或程序什么都不做 |
| `remark` | `info` | 否 | 备注 |
| `lint` | 规则的严重度 | `error` 和 `warning` 为是 | linter 规则的结果（`lint --json`，见 [lint.md](lint.md)） |
| `unspecified` | 拒绝时为 `error`，接受时为 `warning` | `error` 为是 | 运行前判定的、手册没有确定的行为（见下）；降级（lowering）时的拒绝是这一类别，而不是 `not-executable` |

相关位置和修正已为 linter 预留：

- `related`（有时才有）：`[{"position": P, "text": "..."}]`。
- `fixes`（有时才有）：`[{"text": "...", "edits": [{"position": P, "replacement": "..."}]}]`。
  - 一个 edit 替换从 `line`/`column` 到 `end_line`/`end_column` 的字符，两端都包含。
  - replacement 为空表示删除。
  - 插入时，在同一行上令 `end_column` = `column` - 1。

## ID

每条诊断都有 ID，在各版本之间保持不变。工具用 ID 而不是文本来匹配诊断。

- ID 的形式是 `<tool>.<group>.<name>`，小写。`check.*` 是读取和检查源程序时的诊断，run 和 test 也会给出；`run.*` 只有 run 和 test 才有。linter 以 `SQL003` 这样的代码为 ID，名称为 `lint.*`。
- ID 一经给出就保持不变；去掉的 ID 不再使用。
- 检查中的多个地方发现同一类问题时，给出同一个 ID。
- 表在 `cobaltite_semantics::ids` 里，测试保证它、代码和本表一致。
- `check` 的提示（remark）是 linter 规则的结果：它们的 ID 是 [lint.md](lint.md) 中规则的代码，不在本表里。

| ID | 含义 |
|---|---|
| `check.syntax.error` | 解析器的错误 |
| `check.syntax.warning` | 解析器的警告，例如把 Micro Focus 9.0 的保留字当作名字使用 |
| `check.syntax.unparsable` | 文件无法解析 |
| `check.syntax.copybook-part` | 无法单独读取的 copybook：它是描述项或语句的一部分，或者有错误 |
| `check.syntax.skipped` | 语法不认识、被跳过的子句 |
| `check.syntax.not-understood` | 描述项中语法不认识、被跳过的文本 |
| `check.syntax.text-behind-comment` | AUTHOR 等段的注释项之后的文本，它既不是注释（因为它从 A 区开始，或在自由格式中独占一行），也不是头（[办法](source-units.md#three-kinds-of-programs-which-are-refused)） |
| `check.preprocessing.problem` | 预处理的问题，例如找不到 copybook，或者没有读取 `COPY`、`REPLACE` 和 `EXEC SQL INCLUDE` 语句 |
| `check.encoding.bytes` | 源程序、copybook 或成员中不是其编码字符的字节 |
| `check.source.lone-cr` | 不结束行的 CR，其后同一行还有文字 |
| `check.dialect.strict` | 方言没有的语法（--strict） |
| `check.dialect.storage-unchecked` | 该方言版本下其存储规则未经核实是否成立；check 仍按这些规则继续 |
| `check.dialect.patch-unlisted` | 未列出的方言补丁，按它之前的发行版处理（[规则文件](rule-files.md#未列出的补丁)）；不属于任何文件 |
| `check.dialect.cobcpy-replaced` | 源程序之外的指令中的 COBCPY，它代替了给出的文件夹；不属于任何文件 |
| `check.encoding.environment-disagrees` | `COBALTITE_ENCODING` 与 `cobaltite.toml` 给文件指定的编码不同；文件按 `cobaltite.toml` 的编码读取。每个这样的文件一条，文件名在文本里 |
| `check.program.none` | 没有找到程序、类或其他源单元的源程序（[什么都不执行的源程序](source-units.md)） |
| `check.program.lost-text` | Micro Focus 中写在所属程序或类的头之前的部，它们自成一个什么都不做的程序，或吞没其 PROGRAM-ID；以及吞没下一个程序的 PROGRAM-ID 的程序。`run`、`compile` 和 `java` 在启动运行的源程序中拒绝它们。在其他源程序中，PROGRAM-ID 被吞没的情况同样被拒绝，其余的只以此 ID 警告，类别为 `uncertain` |
| `check.program.not-executed` | 没有 PROGRAM-ID、因此不是程序的文本，或只有语句的程序，它们不会执行 |
| `check.program.lost-header` | 标识部的注释中的头，而程序别处没有它；或程序没有过程部时，程序名之后的注释（[办法](source-units.md#a-header-behind-the-program-name-or-in-a-comment)） |
| `check.program.does-nothing` | Micro Focus 中没有过程部的程序，它没有名字，或包含另一个程序，或在另一个程序之前 |
| `check.names.undefined` | 没有定义的名字 |
| `check.names.no-procedure` | 不存在的节或段落 |
| `check.names.ambiguous` | 有多个定义的名字 |
| `check.names.all-of-item` | ALL 后是数据项而不是符号字符 |
| `check.names.type-as-item` | 需要数据项的地方用了类型 |
| `check.names.prexml` | 以 PREXML-- 开头的名字，Micro Focus 的 XML 预处理器留给自己用 |
| `check.names.number-sign` | Micro Focus 中，# 不在开头的名字 |
| `check.qualification.method` | NetCOBOL 的 `::`，那是行内方法调用 |
| `check.qualification.level` | Micro Focus 该级别还没有的 `::` 限定 |
| `check.qualification.flag` | FLAG 和 FLAGAS 拒绝的 `::` 限定 |
| `check.qualification.subscripts` | 限定里的下标比表多 |
| `check.literals.hexadecimal` | 十六进制字面量没有数字，或有十六进制数字以外的字符，或在方言不接受时数字个数为奇数 |
| `check.literals.octal` | HP COBOL 或 Micro Focus 的八进制字面量 |
| `check.dereference.level` | 使用 Micro Focus 等级没有的指针解引用 |
| `check.dereference.flag` | FLAG 和 FLAGAS 拒绝的指针解引用 |
| `check.dereference.not-pointer` | 读取其地址的项不是指针 |
| `check.dereference.no-typedef` | AS 指定的 TYPEDEF 不在本程序中 |
| `check.dereference.pointer-typedef` | 指针的 TO 指向不存在的 TYPEDEF |
| `check.dereference.outer-typedef` | 指针的 TYPEDEF 属于包含本程序的程序，不支持 |
| `check.dereference.untyped` | 必须是有类型的指针 |
| `check.dereference.not-in-record` | 名称不在地址处的 TYPEDEF 中 |
| `check.dereference.untyped-data` | 在无类型指针的地址处用 DATA，不支持 |
| `check.dereference.types` | 指向一种类型的指针赋给指向另一种类型的指针 |
| `check.dereference.subscripts` | `::` 之前的指针带下标 |
| `check.data.no-level-01` | 低于 01 级、却没有 01 级项的数据项 |
| `check.data.no-cd` | 通信节里没有 CD 的记录 |
| `check.data.cd-names` | CD 里的名字比字段多 |
| `check.data.no-condition-item` | 没有所属数据项的 88 级 |
| `check.data.redefines` | REDEFINES 的对象不是同级的前一个项，或其后有其他存储 |
| `check.data.level-78` | 级别 78 在其描述项之前被使用，或测量了后面才描述的或尚不完整的项 |
| `check.data.constant-item` | 不能有 CONSTANT 的项带有 CONSTANT，或带有它的项可能被改变 |
| `check.data.value-place` | 重定义另一个项的项或其中的项带有 VALUE，或带 VALUE 的组项或 EXTERNAL 记录中的项带有 VALUE |
| `check.data.external-place` | 不在 Working-Storage Section 级别 01、没有名字，或带有 REDEFINES 或 THREAD-LOCAL 的项的 EXTERNAL |
| `check.data.renames-record` | RENAMES 整个记录 |
| `check.data.renames` | RENAMES 的对象不在该记录里 |
| `check.data.varying` | Pro*COBOL 的 VARYING 用了非字母数字的图形 |
| `check.data.xd` | XD 的数据项不能有的子句 |
| `check.data.xd-constant` | XD 的 78 级项在该 XD 之外使用，或在未描述它的 XD 中使用 |
| `check.data.picture` | 错误或无法理解的图形字符串，或者组项的 PICTURE 子句 |
| `check.data.currency-sign` | 不能作为货币符号的 CURRENCY SIGN |
| `check.data.currency-symbol` | 不能作为货币符号的符号 |
| `check.data.currency-case` | 只有大小写不同的两个货币符号 |
| `check.data.bwz-star` | NOBWZSTAR 下图像中有 * 的项的 BLANK WHEN ZERO |
| `check.data.blank-when-zero` | 组项（Micro Focus 屏幕的组项除外）的 BLANK WHEN ZERO，或既不是 USAGE DISPLAY 的无符号数字项、也不是数字编辑项的 BLANK WHEN ZERO |
| `check.data.justified` | 外部浮点数据项的 JUSTIFIED |
| `check.data.external-name` | 一个程序中两个 EXTERNAL 描述的外部名相同 |
| `check.types.typedef-level` | 既不是 01 级也不是 77 级的项上的 TYPEDEF |
| `check.types.typedef-filler` | 没有名字的 TYPEDEF |
| `check.types.beside-typedef` | 不能与 TYPEDEF 同时出现的子句 |
| `check.types.value-in-type` | 类型里的项的 VALUE |
| `check.types.usage-above` | 上级项有 USAGE 子句时的类型 |
| `check.types.several` | 同名的多个类型 |
| `check.types.type-clause` | Micro Focus 的 TYPE，那是给 .NET 或 JVM 的 |
| `check.types.refused` | 从类型得到全部内容的项不能有的东西 |
| `check.types.group-local` | 组 TYPEDEF 作为局部项的类型 |
| `check.layout.occurrences` | 出现次数不知道 |
| `check.layout.length` | 数据项的长度不知道 |
| `check.layout.return-code` | 显示 RETURN-CODE 或把它传送到字符项，而不知道它是 4 还是 8 字节（[指令](directives.md#指针和-return-code-的大小)） |
| `check.layout.alignment` | SYNCHRONIZED，对齐方式取决于编译器设置 |
| `check.layout.bits` | 不从字节边界开始的出现 |
| `check.layout.boolean` | 使用 ODOSLIDE 时同一记录中的布尔数据项和可变长表 |
| `check.layout.count-item` | OCCURS DEPENDING ON 的数据项位于可变长表之后，或者位于自己的表开始之后的同一记录中 |
| `check.value.not-a-number` | 数值项的 VALUE 不是数 |
| `check.value.unsigned` | 无符号项的负 VALUE |
| `check.value.edited` | 数值编辑项的 VALUE 是数 |
| `check.value.no-literal` | 条件名的 VALUE 既不是字面量也不是常量 |
| `check.value.alphabetic` | 字母项的 VALUE 是 ZERO |
| `check.moves.kinds` | 不能互相传送的两种数据项之间的传送 |
| `check.moves.literal` | 不能传送给该项的字面量 |
| `check.moves.not-integer` | 不表示整数的文字常量传送到数字项，得到零 |
| `check.moves.decimals` | 带小数的数传送到不接受小数的地方 |
| `check.storage.shared` | 一条语句读取一个数据项，又改变另一个与它共用存储的数据项；仅 IBM：`INSPECT TALLYING` 中被检查的数据项与 `BEFORE` 或 `AFTER` 后的文本（identifier-4）共用存储，即使两者都没有改变（Enterprise COBOL 6.4 Language Reference 第 387 页）；用于 Micro Focus 和 IBM（[共用存储的操作数](overlapping-operands.md)） |
| `check.arithmetic.not-numeric` | 算术运算里不是数的东西 |
| `check.arithmetic.not-integer` | 需要整数的地方不是整数 |
| `check.compare.kinds` | 不能互相比较的两种数据项的比较 |
| `check.string.operand` | 不能用在 STRING 里的数据项 |
| `check.string.receiver` | 集团项作为 STRING 的接收项（Micro Focus：HRLHLHPDFC07） |
| `check.string.pointer` | STRING 或 UNSTRING 的 POINTER 容不下比文本长度多 1 的值（HRLHLHPDFC07、HRLHLHPDFC0B；IBM、ISO 1985，以及 RM/COBOL 的 STRING） |
| `check.string.delimited` | 没有 DELIMITED BY 的 UNSTRING 中的 DELIMITER IN 或 COUNT IN（HRLHLHPDFC0B；IBM、ISO 1985、RM/COBOL） |
| `check.string.part` | STRING 的接收项或 UNSTRING 所拆分的数据项带引用修改（ISO 1985、RM/COBOL） |
| `check.string.argument` | REVERSE、UPPER-CASE、LOWER-CASE 或 TRIM 的实参是数（HRLHLHPDF71A、HRLHLHPDF71H、HRLHLHPDF70S、GUID-9DE0BF67；IBM，以及 ISO 1985（TRIM 除外）） |
| `check.inspect.lengths` | INSPECT 中必须等长的操作数 |
| `check.subscripts.not-table` | 不在表里的项带下标 |
| `check.subscripts.count` | 下标个数与表的层数不符 |
| `check.subscripts.range` | 超出出现次数的下标 |
| `check.reference.zero` | 长度为 0 的引用修改 |
| `check.reference.range` | 超出数据项的引用修改 |
| `check.sections.default-by-value` | 有默认值但不是 BY VALUE 的参数 |
| `check.sections.default-order` | 有默认值的参数之后、没有默认值的参数 |
| `check.sections.perform-paragraph` | PERFORM 带参数的节里的段落 |
| `check.sections.typedef` | 按 BY REFERENCE 传递时实参与形参的 TYPEDEF 不同 |
| `check.sections.definition` | 按 BY REFERENCE 传递时实参与形参的定义不同 |
| `check.sections.arguments` | 实参比形参多 |
| `check.sections.missing` | 没有默认值、也没有实参的形参 |
| `check.sections.by-content` | 形参不是 BY REFERENCE 却用 BY CONTENT 传递 |
| `check.calls.missing` | 被使用、但没有给出或为 OMITTED 的形参 |
| `check.calls.passing` | 需要 BY REFERENCE 却是 BY VALUE，或反过来 |
| `check.calls.size` | 比形参短的实参 |
| `check.calls.parameter` | 形参是另一个程序的数据项，因此不知道对实参做了什么 |
| `check.calls.numbers` | 形式、小数位或字节序与形参不同的数值实参 |
| `check.calls.routine` | 对编译器库例程的调用，其页面不允许 |
| `check.calls.literal` | 编译器不接受或不这样传递的常量实参 |
| `check.calls.chain` | 目标程序或参数不能用于该语句的 CHAIN，运行到该处就会结束 |
| `check.functions.name` | 源文件中的函数没有写在 REPOSITORY 中，或定义在引用之后（[用户函数](functions.md)） |
| `check.functions.header` | 函数的首部没有 RETURNING，或返回项不符合其页面的规定 |
| `check.functions.argument` | 函数的实参不能用于其形参 |
| `check.functions.place` | 函数作为接收项，或 EXIT FUNCTION 写在函数之外 |
| `check.files.xml-phrase` | 对 Micro Focus 的 XML 文件的 READ 或 WRITE 带 AT END 或 INVALID KEY |
| `check.files.file-id` | ASSIGN 中的名称被 Micro Focus 的 VALUE OF FILE-ID 覆盖的文件（[哪些程序受影响](file-id.md)） |
| `check.sort.place` | 在声明部分或 SORT、MERGE 的过程中对文件的 SORT 或 MERGE |
| `check.sort.repeated` | MERGE 两次指定的文件 |
| `check.objects.invoked` | INVOKED 的 verb-signature 没有 `<OBJECT>`、`<SELF>`、`<THIS>` 之一，或有不止一个（HRLHLHOOXT08） |
| `check.objects.invoked-place` | INVOKED 出现在既不是外部类的方法、也不是调用原型的单元的 PROCEDURE DIVISION 首部（HRLHLHOOXT08） |
| `check.objects.inherited-data` | 类以 WITH DATA 得到的数据：因另一个类的源程序找不到、有好几个、无法读取、就是同一个源程序或又反过来取得数据而未知，或不能继承（15.2.1、HRLHLHOOXT02）；还有源程序只读取了一种平台分支的类（[条件](directives.md#if-和-if-的条件)） |
| `check.cics.commarea-size` | COMMAREA 与 DFHCOMMAREA 长度不同 |
| `check.sql.sqlca-not-filled` | 整体移动或传递的 SQLCA，其中有的字段不填写或值可能未知（[SQL](input/sql.md#整个-sqlca)） |
| `check.unsupported.feature` | Cobaltite 不支持的，或规则没有说明的 |
| `run.program.letters` | 同时使用 `NOCASE` 和 `FOLD-CALL-NAME"LOWER"` 时，`SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM` 中带大写字母的名字，可能使运行以 `UCA082` 结束 |
| `run.program.shared-name` | 使用了多个程序或入口点共有的名字的 CALL、CHAIN、CANCEL、SET ... TO ENTRY 或 ADDRESS OF PROGRAM；对 Micro Focus，如果[其中一个文件叫这个名字](program-names.md#a-copy-of-a-program)，CALL、CHAIN 和 CANCEL 不算 |
| `run.program.not-executable` | 源程序里无法执行的内容 |
| `run.program.inherited-data` | 无法继承的类的数据 |
| `run.rules.assumed` | 程序的行为所依赖的、只是假定的规则 |
| `run.call.library-routine` | 对 Cobaltite 没有的编译器库例程的 `CALL`、`SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM`（[编译器库的例程](library-routines.md)） |
| `run.program.not-given` | `ADDRESS OF PROGRAM` 所指的程序没有给出，因此其值为 `NULL`（[program-names.md](program-names.md#address-of-program)）；由 `run`、`test` 以及带 `--for run` 或 `compile` 的 `check` 给出；`compile` 和 `java` 给出相同的文字 |
| `run.program.routine-address` | 对运行时系统的例程（例如 `MQCONN`）执行 `SET ... TO ENTRY`：指针不能调用该例程，因此 `CALL` 该地址会使运行结束（[program-names.md](program-names.md#set-to-entry-of-a-routine)）；由 `run`、`test` 以及带 `--for run` 或 `compile` 的 `check` 给出；`compile` 和 `java` 给出相同的文字 |
| `run.input.unused` | 输入描述里有、但程序没用到的内容 |
| `run.data.undefined-bytes` | 使用了由较短记录的 `READ` 或 `ACCEPT ... FROM ENVIRONMENT` 留下的、`INITIALIZE` 又没有改变的未定义字节（[other-results.md](other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)），或使用了本次调用中未 SET 的索引（[calls.md](calls.md#local-storage-或-linkage-中表的索引)），或使用了本次调用中没有值的 `LOCAL-STORAGE`（[other-results.md](other-results.md#local-storage-without-a-value)）；由 `run` 和 `test` 给出；编译后的程序和 Java 给出相同的文字（Java 对 `LOCAL-STORAGE` 还不给出） |
| `run.sql.sqlda-order` | OpenESQL 或 Db2 的 SQLDA 所指的数据项或指示变量，因 SQLTYPE 对应另一种 `USAGE` 而按另一种字节顺序读取（[openesql.md](input/openesql.md#sqlda-order-of-bytes)）；由 `run` 和 `test` 给出 |
| `run.sql.not-done` | SQL 语句在结果之外要求、但没有执行的内容，如跟踪 |

## 手册没有确定的行为

手册没有确定程序会做什么的点是类别为 `unspecified` 的诊断（[unspecified-behaviour.md](../unspecified-behaviour.md)）。它的 `id` 是该点的代码，如 `UCI031`，不是上表中的 ID。

```json
{"severity": "warning", "kind": "unspecified", "id": "URR035", "name": "unspecified.run.byte-order-mf",
 "class": "unknown", "level": "unguaranteed", "source": null, "text": "...", "position": {...}}
```

- `name`：该点的名称，`unspecified.<area>.<name>`。
- `class`：`undefined`、`unspecified` 或 `unknown`。
- `level`：对该点生效的级别：`refuse`、`measured` 或 `unguaranteed`。它是策略给出的级别；策略没有设置时是该点自己的默认级别，例如 `USC053` 为 `unguaranteed`。在 `measured` 或 `unguaranteed` 下因该级别没有值而被拒绝的点，带有该级别，严重度为 `error`。
- `source`：实测值的来源 `{"name", "version"}`，如 `{"name": "ibm-mq", "version": "9.4"}`；否则为 `null`。
- `position`：判定该点的位置。读取或降级源程序时接受的点只有文件，没有行号。

代码随错误的文本传递，该文本由判定器写出。目前由解释器和 `check` 给出（`check` 针对分析时拒绝的点，例如 UCA017 和 UDI008）；Java 和编译后的程序从同样的文本读取它，但那里还没有任何位置拒绝某个点。

- 拒绝某个点的降级错误（`cobaltite_ir::Error::refused`）是这种诊断，为 `error`，而不是 `not-executable`；`text` 是该位置的文本加上拒绝说明。
- 因拒绝某个点而结束的运行，把该点的代码放在 `failure.id`（见 run 的文档）；`test` 把它放在 `error.id`。使用 `--java` 和 `--compiled` 时，`error.id` 同样从失败文本读取；那里还没有拒绝任何点，所以目前为 `null`。
- 运行中接受的点是 run 文档的 `unspecified` 列表：`[{"id", "name", "class", "level", "source", "count", "position"}]`，每个点一次，带第一次到达时所在语句的位置和到达的次数。不带 `--json` 时，每个点是标准错误上的一行 `warning: ... (reached N times)`，在程序输出之后。

## run、compile 和 java 拒绝的内容

`check --json --for run,compile,java` 还会报告这三个命令在执行之前拒绝的全部内容。三个命令可以只写其中几个。什么都不会执行，也不需要 clang 和 javac。

- 不加 `--for` 时，check 只做分析：不能执行的内容不影响它的结果和退出码，除非 check 自己就能发现，例如[它不认识的描述项文本](source-units.md#a-copybook-which-is-a-part-of-an-entry)。
- 加了 `--for` 时，每个拒绝都是 `error`，退出码为 1。代理可以在运行程序之前把它们全部改好，或者设置策略（[unspecified-behaviour.md](../unspecified-behaviour.md)）。
- `--for` 必须和 `--json` 一起用。

下面的程序 `P.cbl` 有两条语句，Micro Focus 的手册都没有确定其行为：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) VALUE 'AB'.
       01 Y PIC X(4) VALUE 'AB'.
       01 N PIC 9(4).
       PROCEDURE DIVISION.
           IF (X) = (Y) DISPLAY 'EQ' END-IF.
           STRING X DELIMITED BY SPACE INTO N.
           STOP RUN.
```

```sh
cobaltite check --json --dialect mf --for run,compile,java P.cbl
```

文档中与此有关的部分（`text` 有删节）：

```json
{
  "command": "check",
  "diagnostics": [
    {
      "severity": "error", "kind": "unspecified", "id": "UDT042", "level": "refuse",
      "text": "(X) is an arithmetic expression ...",
      "position": { "file": "P.cbl", "line": 9, "column": 15, "copy": [] },
      "refused_by": ["run", "compile", "java"]
    },
    {
      "severity": "error", "kind": "unspecified", "id": "UDT043", "level": "refuse",
      "text": "N cannot be the target of STRING ...",
      "position": { "file": "P.cbl", "line": 10, "column": 45, "copy": [] },
      "refused_by": ["run", "compile", "java"]
    }
  ],
  "for": {
    "run": { "refused": 2, "withheld": 0, "complete": false },
    "compile": { "refused": 2, "withheld": 0, "complete": false },
    "java": { "refused": 2, "withheld": 0, "complete": false }
  },
  "exit": 1
}
```

- 拒绝的种类、ID、文本和位置与 `run --json` 给出的相同：属于手册没有确定的行为时是 `unspecified` 和该点的代码，否则是 `not-executable`。这些内容由各命令自己的函数给出。`compile` 或 `java` 对同一位置用不同的说法报告同一件事时，只有一条诊断，文本是 `run` 的。
- `refused_by` 是拒绝它的命令。只有一个命令做不到的内容，就只有那个命令的名字，如 `["java"]`。
- check 自己发现的错误（例如没有定义的名字）不会重复报告，只是加上 `refused_by`。
- 策略接受的点是警告，与 `run` 给出的相同，不算拒绝。
- 对 Cobaltite 没有的[编译器库例程](library-routines.md)的 `CALL` 不算拒绝，因为运行只在到达它时结束。使用 `--for` 时，提示 `CAL003` 的严重程度是 `[lint]` 中该规则的严重程度，默认为 `warning`；警告或错误时退出码为 1。
- Micro Focus 中用字面量指定程序的 `CHAIN`，如果运行到该处必定结束，就是种类为 `problem` 的错误（`check.calls.chain`），只在 `--for run` 或 `compile` 时给出，退出码为 1。它没有 `refused_by`，也不计入 `refused`：这些命令会启动程序，没有运行到该 `CHAIN` 的运行照常结束。“必定”是对给出的文件而言：操作数个数、头部的 `RETURNING`、`BY VALUE` 或没有固定长度的参数、以入口点作为名字，以及 `MOVE` 不能移到参数的操作数（[calls.md](calls.md#chain-using-停止或得到另一个值的程序)）。取决于值的情况、数据项中的名字和没有给出的程序都不报告。
- `CALL`、`CHAIN`、`CANCEL`、`SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM` 使用多个程序或入口点共有的名字时，也是警告（`run.program.shared-name`），没有 `refused_by`：只有运行到该处才会结束（[program-names.md](program-names.md#as-with-the-name-of-another-program)）。
- 同时使用 `NOCASE` 和 `FOLD-CALL-NAME"LOWER"` 时，名字中有大写字母的 `SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM` 是警告（`run.program.letters`），没有 `refused_by`：运行到该处可能以 `UCA082` 结束（[program-names.md](program-names.md#small-letters-with-case)）。策略接受该点时没有警告，名字在数据项中时也没有。使用 `CASE` 的 `CALL`、`CANCEL` 或 `SET` 不会有这样的警告：使用 `CASE` 时名字按原样。输入描述的 `[[calls]]` 中的名字按程序的规则区分大小写：在 UNIX 上从级别 16 起和只写 `MF` 时 `CASE` 为默认值，大小写不同的名字不再有答复；使用 `NOCASE` 或写出相同的大小写即可恢复（[程序名](program-names.md#the-default-on-unix)）。

对象 `for` 为每个写出的命令各有一项：

| 字段 | 含义 |
|---|---|
| `refused` | `refused_by` 里有这个命令的诊断有几条 |
| `withheld` | 这个命令还给出几条可能只是由其他问题引起的拒绝；它们不在诊断里 |
| `complete` | 命令什么都不拒绝时为 `true`；列表之外可能还有拒绝时为 `false` |

一旦有拒绝，列表就可能不完整。改好之后再执行同一个命令，直到 `complete` 为 `true`：

- 一条语句只报告第一个拒绝。`IF` 的条件被拒绝时，仍然会检查各分支里的语句。
- 只有 `compile` 或只有 `java` 拒绝的内容，要等所有文件都没有其他拒绝时才报告。
- 长度未知（因而也没有存储空间）的数据项，报告该项本身（或无法理解的那个数据描述项）之后，每次使用它的地方只计入 `withheld`。文件里有 check 的错误时，自身没有说明什么做不到的拒绝也只计入 `withheld`。

各文件作为一个整体处理，与这些命令相同。除源文件之外还取决于其他条件的内容，只有命令自己会报告：

- 从哪个程序开始运行：必须由其他程序调用的程序（[带 `RETURNING`](calls.md#a-program-with-returning-which-was-given-first)）可以单独检查，最先运行的程序中 [`GOBACK GIVING` 给出的状态](status.md)也不会报告；
- 输入的描述（`--input`），没有它就不执行 EXEC SQL、EXEC CICS 和 EXEC DLI；
- 消息控制系统（`--mcs`），没有它就不执行带 COMMUNICATION SECTION 的程序；
- 运行时配置。

同一次运行中的程序字符集不同（`CHARSET"EBCDIC"` 和 `CHARSET"ASCII"`）时，只有 `run` 拒绝。`compile` 接受它们，编译出的程序在启动时就以同样的文本结束，不执行任何语句。

对写出的所有命令，源文件只读取一次，线程数由 `--jobs` 决定；分析和降级（lowering）为 `run` 和 `compile` 做一次，为 `java` 做一次。使用 `--jobs 1` 时，或者有类用 `WITH DATA` 继承或扩展时，会逐个文件处理，结果相同，只是较慢。对于类，以及源文件写有 `__jvm` 或 `__native` 时，会为 Java 单独读取一次。

## 位置

| 字段 | 含义 |
|---|---|
| `file` | 文本所在的文件：相对项目（`--project`），否则相对当前目录，用 `/` 分隔。文本在 copybook 里时就是那个 copybook。不在该目录下的文件保留完整路径 |
| `line`、`column` | 文本开始处，都从 1 起算。column 是该字符在物理行里的位置，按字符计（不按 UTF-8 字节）：固定格式下 A 区从第 8 列开始 |
| `end_line`、`end_column` | 最后一个字符，包含在内。不知道时，或文本结束在另一个 copybook 里时省略 |
| `copy` | 把文本复制进来的语句，程序里的那条在前：`COPY`、`EXEC SQL INCLUDE`、`-INC` 和 `++INCLUDE`。每项是该语句的 `{"file", "line", "column"}`。文本不来自 copybook 时为 `[]` |

COPY 链需要 `--preprocess`。没有它就不读 copybook，其中的文本也不检查。

## 退出码

| 代码 | `check` |
|---|---|
| 0 | 没有计入的内容：没有确定的问题，所有文件都能解析 |
| 1 | 有确定的问题、`dialect` 诊断、无法解析的文件（[无法单独读取的 copybook](source-units.md#a-copybook-which-is-a-part-of-an-entry) 除外），或在有 `--for` 时有拒绝 |
| 2 | 命令行或描述有误；什么也没检查，没有文档 |
| 3 | 文件无法读取，或输出无法写出；没有文档 |

有无 `--json` 退出码都相同。`--json` 用于 `check`、`lint`、`run`、`test` 和 `rules` 以外的命令时被拒绝，退出码 2。

## lint 的文档

`cobaltite lint --json` 给出与 check 相同的文档，`"command": "lint"`（[lint.md](lint.md) 的“输出”一节）：

- `diagnostics` 是 check 的诊断（`problem`、`uncertain`、`syntax`、`dialect`、`preprocessing`，写法和 ID 与 check 相同），加上规则的结果：`kind` 为 `lint`，`id` 是规则的代码（另有 `name`、`group` 和 `source`），`severity` 是它在设置下的严重度（`error`、`warning` 或 `info`；设为 `off` 的规则不出现）。check 的 remark 是规则的结果，不是 `remark` 种类的诊断。
- `files` 和 `summary` 与 check 相同。`exit`：找到错误，或有 error、warning 严重度的结果时为 1；info 不计入。
- 顺序：每个文件内先是解析器的诊断，然后是错误和 uncertain 的结果，然后是规则的结果。所有文件之后是文件之间（调用）的结果，最后是每个文件中没有关闭任何东西的抑制注释（`MET001`、`MET002`）。

## run 的文档

```json
{
  "version": 1,
  "command": "run",
  "files": ["FAIL.cbl"],
  "diagnostics": [],
  "end": "error",
  "return_code": null,
  "failure": {
    "text": "there is no program \"NOT-THERE\"",
    "id": null,
    "position": { "file": "FAILING.cpy", "line": 1, "column": 12, "copy": [{ "file": "FAIL.cbl", "line": 5, "column": 12 }] }
  },
  "unspecified": [],
  "sql": null,
  "output": "BEFORE\n",
  "errors": "",
  "exit": 3
}
```

- `version`、`command`（`run`）、`files` 和 `exit` 与 check 的文档相同。
- `diagnostics`：
  - 读取源程序时的诊断，与 check 相同；
  - `not-executable`：源程序里无法执行的内容；
  - `library`：对 Cobaltite 没有的编译器库例程的每个 `CALL` 处的 `warning`（[编译器库的例程](library-routines.md)）；
  - 之后是没有位置的 `info`：`assumed` 指程序的行为依赖于只是假定的规则，`unused` 指输入描述里有、但程序没用到的内容；
  - 没有位置的 `warning`：`not-done` 指 SQL 语句在结果之外要求、但没有执行的内容，如 OpenESQL 的 `SET TRACELEVEL` 的跟踪。
- `end`：运行如何结束。

| `end` | 发生了什么 | `exit` |
|---|---|---|
| `returned` | 运行单元结束：STOP RUN，或第一个程序的 GOBACK | 返回码：低 8 位，在 Windows 上是[整个数](status.md#the-exit-status-on-windows) |
| `error` | 程序做了错误的事，或做了不支持的事；`failure` 说明是什么、在哪里 | [Micro Focus 的运行时错误](status.md#a-run-time-error-ends-with-255)为 255，在 Windows 上为 32；其他为 3 |
| `input` | 输入描述与程序不符；什么也没执行 | 3 |
| `output` | 程序显示的内容无法写出 | 与 `error` 相同 |
| `not-run` | 源程序有错误，或有无法执行的内容；什么也没执行 | 1 |

- `return_code`：运行单元结束时的返回码（RETURN-CODE），否则为 `null`。
- `failure`：`error`、`input`、`output` 时为 `{"text", "id", "position"}`，否则为 `null`。
  - `id`：运行所拒绝的、手册没有确定的行为的点的代码，如 `UMQ001`；否则为 `null`。
  - 运行时错误的位置是该语句的位置：`copy` 与 check 相同，没有 `end_line` 和 `end_column`。运行结束或 `CANCEL` 关闭的管道，若其命令失败（`error`，`UFI020`），位置为 `null`。
  - 其余两种的 position 为 `null`。
- `unspecified`：运行中到达并接受的、手册没有确定的行为的点，见[手册没有确定的行为](#手册没有确定的行为)；没有时为 `[]`。
- `sql`：执行过的 EXEC SQL 语句的结果，见下文；没有执行任何 EXEC SQL 语句时为 `null`。
- `output`：程序显示到标准输出的内容。`errors`：UPON SYSERR（标准错误）显示的内容，以及 `CLOSE` 无法保存文件时的警告。
  - 字节不是 UTF-8 时该字段为 `null`，字节以十六进制写在 `output_hex` 或 `errors_hex` 里。
- 有 `--json` 时 ACCEPT 仍读标准输入；即使标准输入输出是终端，也不使用控制台。

### EXEC SQL 语句的结果

用于排查数据库问题：每条语句的结果，按程序在 SQLCA 里看到的值；有 OpenESQL 的错误映射（ERRORMAP）时取映射之后的值。

```json
"sql": {
  "executed": 4,
  "codes": [
    { "sqlcode": -404, "sqlstate": "22001", "count": 1 },
    { "sqlcode": 0, "sqlstate": null, "count": 2 },
    { "sqlcode": 100, "sqlstate": "02000", "count": 1 }
  ],
  "last_error": {
    "sqlcode": -404, "sqlstate": "22001", "message": "KFPA", "statement": "DELETE FROM T",
    "position": { "file": "m.cob", "line": 6, "column": 5, "copy": [] }
  }
}
```

- `executed`：执行过的 EXEC SQL 语句条数，以错误结束的也算。
- `codes`：每种 SQLCODE 与 SQLSTATE 组合的条数，按 SQLCODE、再按 SQLSTATE 排序。
  - 输入描述和数据库都没给出 SQLSTATE 时，`sqlstate` 为 `null`。
  - 没有得到结果的语句两者都为 `null`：输入描述缺少所需内容，或只知道语句文本的一部分。此时运行以 `error` 结束，`failure` 说明原因。
- `last_error`：最后一条 SQLCODE 小于 0 的语句，没有则为 `null`。其中的密码显示为 `***`：`CONNECT` 的密码，以及 Oracle、SQL Server 和 Db2 语句的密码（[密码](input/sql.md#语句中的密码)）。
  - `message`：SQLERRMC，没有给出时为 `null`。
  - `statement`：语句在程序中的文本，只有上述密码除外。
  - `position`：语句所在位置，与运行时错误相同，带 `copy`。

run 的退出码就是返回码，所以 1、2、3、32、255 也可能是返回码，要看 `end` 才能区分。没有 `--json` 时退出码相同：命令行或描述有误为 2，源程序无法读取为 3，这两种情况都没有文档。

## test 的文档

`cobaltite test --json` 运行 Micro Focus Unit Testing Framework 的测试用例，运行方式与没有 `--json` 时相同（mfunit.md）。每个测试用例的结果写进文档，不再逐行打印到标准输出。报告仍按运行器的选项写出。

```json
{
  "version": 1,
  "command": "test",
  "files": ["suite.cbl"],
  "diagnostics": [],
  "cases": [
    { "name": "MFUT_Passes", "outcome": "passed", "return_code": 0, "messages": [], "error": null,
      "millis": 3, "output": "fine\n", "errors": "", "unspecified": [] },
    { "name": "MFUT_Asserts", "outcome": "failed", "return_code": 0, "messages": ["Condition 6 has failed."],
      "error": null, "millis": 1, "output": "", "errors": "", "unspecified": [] },
    { "name": "MFUT_Errs", "outcome": "errored", "return_code": null, "messages": [],
      "error": { "text": "there is no program \"NoSuchProgram\"", "position": { "file": "suite.cbl", "line": 19, "column": 8, "copy": [] } },
      "millis": 1, "output": "", "errors": "before\n", "unspecified": [] }
  ],
  "summary": { "run": 3, "passed": 1, "failed": 1, "errored": 1 },
  "exit": 1
}
```

- `version`、`command`（`test`）、`files` 和 `exit` 与 check 的文档相同。
- `diagnostics`：与 run 的文档相同。
- `cases`：按运行顺序排列的测试用例。

| 字段 | 含义 |
|---|---|
| `name` | 入口点的名字，与报告里相同 |
| `outcome` | `passed`、`failed` 或 `errored` |
| `return_code` | 测试用例的 RETURN-CODE；errored 时为 `null` |
| `messages` | 单元测试例程（如 MFU-ASSERT-FAIL-Z）给出的消息，按顺序 |
| `error` | errored 时为 `{"text", "id", "position"}`，`id` 与 run 的 `failure.id` 相同；否则为 `null` |
| `millis` | 运行时间，毫秒 |
| `output`、`errors` | 显示的内容和 UPON SYSERR 显示的内容，与 run 的文档相同 |
| `unspecified` | 它到达并被某个级别接受的、手册没有确定的行为的点，列表与 run 的文档相同；使用 `--compiled` 和 `--java` 时为 `null`，其警告是 `errors` 中的行 |

- 返回码不是 0（除非有 `-ignore-return-code`），或单元测试例程给出了消息时，测试用例为 failed（GUID-338FFB06）。
- `--java` 以 `-XX:-UsePerfData` 启动 `javac` 和 `java`，使 JVM 不会把关于性能数据文件的警告写进输出；`jps` 和 `jstat` 看不到这些进程。
- 有 `--compiled` 或 `--java` 时，每个测试用例作为单独的进程运行，其输出也收进文档。
  - 这时错误的 position 为 `null`，text 以位置开头，与没有 `--json` 时相同。
- `summary`：运行、通过、失败、出错的测试用例各有几个。

退出码是运行器的退出码（GUID-C5A44CCA，mfunit.md），有无 `--json` 都相同：

| 代码 | `test` | 文档 |
|---|---|---|
| 0 | 全部通过 | 有 |
| 1 | 有失败或出错的 | 有 |
| 36 | 源程序有错误 | 有，含诊断，没有测试用例；读取后无法编译（`--compiled`）或翻译（`--java`）时没有 |
| 32、34、35、38、42 | 参数无效、没有测试套件、没有该测试用例、报告无法写出、被拒绝的内容 | 没有；原因写在标准错误 |

## rules 的文档

方言的规则；使用 Pro\*COBOL 时还有生效的选项（[哪些选项生效](input/procobol-options.md#procobol-in-force)）。节选：

```json
{
  "version": 1,
  "command": "rules",
  "rules": [{ "key": "storage.address", "value": "4", "evidence": "manual", "file": "IBM" }],
  "missing": [],
  "pro_cobol": "26",
  "options": [
    { "name": "END_OF_FETCH", "value": "100", "source": "file", "file": "home/precomp/admin/pcbcfg.cfg", "line": 2, "by_mode": "ANSI" },
    { "name": "NESTED", "value": "NO", "source": "command-line" }
  ],
  "files": [
    {
      "file": "p.cob",
      "pro_cobol": "26",
      "options": [{ "name": "NESTED", "value": "NO", "source": "command-line" }],
      "inline": [{ "name": "MAXOPENCURSORS", "value": "20", "position": { "file": "p.cob", "line": 4, "column": 12, "copy": [] } }]
    }
  ],
  "exit": 0
}
```

- `rules`：`key`、`value`（TOML 写法）、`evidence`（文件没有说明时为 `null`）和 `file`。`missing`：没有值的规则。两者只在不使用 `--project` 时才有。
- `pro_cobol`：Pro\*COBOL 的版本；使用其他预编译器或不使用预编译器时为 `null`，此时 `options` 为空。顶层的这两项只在不使用 `--project` 时才有；`files` 中的则针对每个源程序。
- `options`：没有给出值也没有默认值的选项，`value` 为 `null`。`source`：`default`、`file`（附 `file` 和 `line`）、`project`、`command-line` 或 `cobsql`。`by_mode`：值由 MODE 给出时 MODE 的值；此时 `source` 是 MODE 的来源。`unspecified`：手册的页面对该值说法不一时，运行时遇到的点，如 `USQ080`；此时 `value` 为 `null`。
- `files`：给出的源程序；不使用 `--project` 时，只在使用 Pro\*COBOL 时才有内容。`inline`：其中的 `EXEC ORACLE OPTION`，`position` 的写法与其他文档相同。
- `exit`：有源程序无法解析时为 1，此时 `inline` 可能不全；否则为 0。

### rules --why 的文档

`cobaltite rules --why run.quote --json`（[自己的规则文件](rule-files.md#值来自哪里)）：

```json
{
  "version": 1,
  "command": "rules",
  "release": "MF:VC-2.3-U2-OURS",
  "storage_checked": null,
  "why": [
    {
      "key": "run.quote",
      "value": "\"apostrophe\"",
      "evidence": null,
      "from": [
        { "value": "\"apostrophe\"", "file": "/work/our.toml", "line": 12, "since": "VC-2.3-U2-OURS", "comment": "Our handbook, page 7." },
        { "value": "\"quotation-mark\"", "file": "MF-run", "line": 247, "since": null, "comment": "" }
      ]
    }
  ],
  "exit": 0
}
```

- `release`：这些值所属的发行版；由规则文件添加时，是那里的名字。
- `storage_checked`：是否读过该发行版关于存储的页面；键不在 `storage` 中，或没有版本时，为 `null`。
- `why`：一条规则一项；给出节时，其中每条规则一项。没有值的规则，`value` 为 `null`。`from`：每个文件所说的内容，有效的排在最前；`since` 是从哪个发行版起，`comment` 是文件中值旁边的注释。
- 指令用 `directive` 代替 `key`，`from` 中有 `file`、`line`、`page`、`has`（文件没有说明时为 `null`）、`missing`（该发行版为何没有它）和 `values`。没有任何页面说明该发行版是否有它时，`has` 为 `null`，`untold` 是没有说明的内容，`point` 是作决定的代码（[手册未规定的行为](../unspecified-behaviour.md)）；否则两者都为 `null`。`values` 的每项有 `value` 以及同样的 `has`、`missing`、`untold` 和 `point`。
