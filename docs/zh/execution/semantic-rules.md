# 文件中的语义规则

本文是英文版 [`docs/execution/semantic-rules.md`](../../execution/semantic-rules.md) 的翻译，以英文版为准；译自提交 `5bec3e5e`。

描述各编译器差异的规则文件。

相关：[compatibility](../dialects/compatibility/README.md) · [gnucobol-layout](../dialects/gnucobol-layout.md) · [dialect-versions](../dialects/dialect-versions.md) · [文档目录](../README.md#文档目录)

**状态**：已有规则文件的方面有：存储，移动和比较，运行时发生的事，以及其他一些内容；参见[工作顺序](#工作顺序)。其余部分是提案。尚待决定的事项见[决定](#决定)。

## 为什么

编译器之间的不同不仅在于语法，也在于程序的含义。我们只能运行 GnuCOBOL。我们对商业编译器的了解来自其手册，而且其中有些缺失。拥有这类编译器的人可以去探明，但如今他们必须修改 Rust 代码。

语法没有这个问题：文法是 `.kg` 文件，任何人都可以修改，无需编译。含义的规则也应当同样开放。

## 开放什么，不开放什么

对于文法，改变的是规则，而不是解析器。这里也一样：**规则在文件中，算法在 Rust 中。**

| 内容 | 位置 | 现状 |
| --- | --- | --- |
| 语句读取和写入哪些操作数 | `.kg` 中的标记 | [uses.rs](../../../crates/cobaltite-semantics/src/uses.rs) 中的 `access` |
| 大小和对齐 | [规则文件](../../../crates/cobaltite-rules/rules) | 相同 |
| 什么可以移动到什么、与什么比较 | 规则文件 | 相同 |
| 运行时发生什么 | 规则文件 | 相同 |
| 解析名称、放置数据项、控制流和数据流 | Rust | Rust |

读取和写入属于文法，因为它取决于操作数在语句中的位置。其余部分不依赖于任何一条文法规则，并且因编译器而异，因此更适合用表格表示。

其局限在于：文件可以在我们已有的行为之间进行选择，并填入数字。没有人想到过的行为仍然需要 Rust。

### 为什么不用属性文法

属性文法几乎可以描述所有这些内容。但名称需要引用树中很远的部分，`GO TO` 和 `PERFORM` 会形成环，因此需要一门我们自己的编程语言，连同它的错误和调试。用户想说的是“`S9(4) COMP` 占 2 个字节”。下面的标记是属性文法中值得采用的那一小部分：一组固定的属性，且没有计算。

## 规则文件

### 示例

一位 Micro Focus 用户的程序用指令 `IBMCOMP` 编译，他编写 `our-mf.toml`：

```toml
format = 1
name = "our-mf"
syntax = "MF:LEVEL-12"                 # for strict mode
extends = ["MF", "ibmcomp.toml"] # later ones win

[storage]
address = 8
```

旁边的 `ibmcomp.toml` 只包含该选项所改变的内容：

```toml
format = 1
name = "ibmcomp"

[storage.binary]
signed = { 4 = 2, 9 = 4, 18 = 8 }     # up to 4 digits: 2 bytes
unsigned = { 4 = 2, 9 = 4, 18 = 8 }
```

这个示例中的数字没有用 Micro Focus 核对过，因此没有这样的内置文件。

`[storage.binary]` 中的 `group-bytes` 说明组的 `USAGE` 中的字节数（如 `01 G BINARY (4)`）用于组内哪些项：

- `"binary-items"`：用于每个自己没有字节数的二进制项。`MF` 采用它（HRLHLHPDF40Q）。
- `"items-without-usage"`：只用于没有 `USAGE` 子句、也不在更近的带 `USAGE` 的组中的项。`RM` 采用它（RM/COBOL Language Reference 12，第 141 页），`DIALECT"RM"` 也设定它（HRLHLHDRMF01U909）。
- 没有这条规则时，这种组中有 `USAGE` 而没有字节数的项，以及它下面没有 `USAGE` 子句的项，长度都未知。

它改变什么：[用户指南](../using/other-results.md#rmcobol-中组的字节数)。

使用方法：`cobaltite layout --rules our-mf.toml PROG.CBL`，或者在 `cobaltite.toml` 的 `[source]` 或某个 `[[override]]` 下写 `rules = ["our-mf.toml"]`。两者也都接受内置文件的名称，例如 `GC, GC+MF`。`cobaltite rules --rules our-mf.toml` 显示此时生效的所有规则：每条规则的值、它是如何得知的、它来自哪个文件，以及哪些规则没有值。

每个文件都需要 `format = 1`。如果文件的含义会与以前不同，这个数字就会增加，这样旧文件永远不会被错误地读取。数字更高的文件会被拒绝，并提示需要更新版本的 Cobaltite。

### 原则

1. **内置方言也是这样的文件**。如果这种格式连我们自己需要的内容都无法表达，那它就不够好。
2. **未知的仍是未知**。文件及其所扩展的文件都没有说明的内容，会报告为未知，绝不猜测。`"unknown"` 撤销继承来的值。`run` 下有三条规则，在不继承其他文件、或只继承没有这些规则的 `FUJITSU` 或 `common` 的文件中[不写也有值](../using/rule-files.md#哪个值有效)。
3. **错误就是错误**。未知的键或值会连同其行号一起报告，与 `cobaltite.toml` 中相同。
4. **值整体替换**。像上面的 `signed` 这样的表格是一个值。如果将它们合并，父文件的大小就会残留在新的大小之间。[`move` 和 `compare`](#移动和比较) 中的行不是值：每一对都是一条规则。

### 什么是方言？

内置方言是一个固定的列表，带有 `FUJITSU64` 这样的变体。但程序做什么取决于编译器、其版本*以及*其选项。因此一个规则文件描述一个环境：“我们的带 `IBMCOMP` 的 Micro Focus 12”。选项是用来扩展的片段。

语法仍是单独的选择。规则文件中的 `syntax` 指定严格模式所用的方言，而 `cobaltite.toml` 中的 `syntax` 仍会覆盖它。其中的版本必须是[发行版](#编译器的发行版)之一，不区分大小写。其他版本（如 `MF:2.4`），或没有这种文件的方言的版本（如 `GC:3.2`），是带行号的错误，给出 `--dialect` 时也一样，绝不会当作最新版本。

`platform = "windows"` 或 `"unix"` 说明编译和运行程序的操作系统，用于编译器对不同系统有不同默认值的地方。内置规则都不设置它；没有它时，依赖它的内容会被拒绝。Cobaltite 不会改用它所运行的机器，那台机器不一定是程序所针对的平台。解释器、编译后的程序和 Java 都同样按它执行。对 Micro Focus，它决定：

- `DBCS`（HRCDRHCDIR2I）和 `EOF-1A`（GUID-F58A04C3）的默认值；
- 文件名的分隔符 `\` 或 `/`（BKFHFHNAMEU002），以及副本的扩展名 `COPYEXT`（HRCDRHCDIR27）；
- `LINE SEQUENTIAL` 文件的行尾：Windows 上是 x"0D0A"，UNIX 上是 x"0A"（BKFHFHORGSS005）。在 Windows 上，只以 x"0A" 结尾的行也能读取；在 UNIX 上读到以 x"0D0A" 结尾的行时，其中有一个前面没有 NUL 的控制字符，程序作为未知而结束。没有 `platform` 时，这类文件既不读也不写：程序在第一次 `READ` 或 `WRITE` 一行时结束，消息会说明如何设置它；
- `$COBDIR/etc/cobopt` 和 `COBOPT` 中的 `-C` 选项是否有效：只在 UNIX 上（GUID-BC811861）；
- 从级别 20 起 `P64` 下 `RETURN-CODE` 的大小：UNIX 上为 8 字节（HRCDRHCDIR5S）。在 Windows 上以及没有 `platform` 时，这样的程序有布局但不运行，因为页面在那里说法不一（见 [compatibility.md](../dialects/compatibility/README.md) 中的 `P64`）。
- 没有给出 `P64` 或 `NOP64` 时指针和 `RETURN-CODE` 的大小：UNIX 上为 8 字节，Windows 上为 4 字节。没有 `platform` 时，在大小会显现的地方拒绝程序（[受影响的程序](../using/directives.md#指针和-return-code-的大小)）。

没有设置 `platform` 时：

- 读写 `LINE SEQUENTIAL` 文件的 Micro Focus 程序会在那里结束。
- 存在 `$COBDIR/etc/cobopt` 或设置了 `COBOPT`（即使为空）时，每个 Micro Focus 源代码在读取之前就被拒绝，消息会指出找到的文件或变量以及 `platform` 设置。

8 字节的 `RETURN-CODE`（Micro Focus 的 `RTNCODE-SIZE"8"`）以其低 32 位交给系统。没有页面说明系统从 8 字节中得到什么，所以这是 Cobaltite 的做法，而不是手册的规定。

- 解释器、编译后的程序和 Java 都保留低 32 位。
- 运行的退出状态因此是最低的字节，与 4 字节时相同。
- `run --json` 把这 32 位作为 "returned" 报告，所以超出它们的值会显示为另一个数。

### 规则从何而来

错误的规则比缺失的规则危害更大，因此文件可以说明其规则是如何得知的：

```toml
[evidence]
"storage.binary" = "measured"    # with the compiler
"storage.sync" = "manual"
"move" = "assumed"
```

- 键是一条规则，或者是一个节，表示其中的所有规则。范围较小的优先。
- **它也适用于继承来的内容**，因此文件可以说明父文件的某条规则已针对这个环境测得。如果文件修改了某条规则，其父文件对该规则所说的证据就不再有效。
- 为没有值的内容提供证据是错误。
- 没有提到的内容由 `cobaltite rules` 显示为 `-`，并被当作已知来使用。内置文件中有些规则我们没有记下来源，它们也是如此。
- `"standard"` 用于取自标准的值：厂商的手册说明编译器遵循该标准，而手册本身没有写到这一点。它在各处都与 `manual` 相同，只有 `cobaltite rules` 显示出区别。
- `"open"` 用于标准把某事留给编译器决定的情况，或者手册说明结果无法预知的情况：其值是一种可能的值。对 `layout` 和 `check` 而言，它与 `assumed` 相同。`run` 不会列出这些规则。GnuCOBOL 的某个值，如果实测 cobc 在某些情况下有所不同，也用它，并在文件中写明这些情况（`run.sign-of-zero`）。

由 `assumed` 规则得出的结论并不确定：

| 命令 | 有假定的规则时 |
| --- | --- |
| `layout` | 位置或长度依赖于这些规则，或依赖于含有多字节字符的货币字符串的长度（[UDT066](../unspecified-behaviour.md#已登记的点)）的数据项，在其偏移量之后加 `!` |
| `check` | 依赖于这些规则的问题是不确定的，并会注明 |
| `run`、`compile`、`java` | [列出](../using/rule-files.md#仅为假定的规则) `storage` 和 `run` 中的这些规则，因为每一条都可能改变程序的行为；`run.moved-floats` 只在程序用 `MOVE`、`VALUE` 等把数值放入 `COMP-1` 或 `COMP-2` 项时才列出，另有[四条规则](#micro-focus-的假定规则)只在程序用到手册没有说明的部分时才列出 |

为了找出哪些内容依赖于它们，会把程序当作这些规则未知再分析一次。此时有所不同的内容就依赖于它们。因此没有哪条规则为此需要专门的代码。

### Micro Focus 的假定规则

使用 Micro Focus 时，只有程序用到某条规则中手册没有说明的部分，`run`、`compile` 和 `java` 才会把该规则列为“只是假定”。针对 11.0 及以后版本的程序（`--dialect MF` 是 12.0），如果只显示字符、`USAGE DISPLAY` 的数值和文件状态，就不会有这条消息。

| 规则 | 何时列出 | 手册已说明，不列出 |
| --- | --- | --- |
| `run.byte-order` | 程序有 `COMP-5`、`BINARY-LONG` 之类、指针或 `USAGE INDEX`；用到作为 `COMP-5` 的 `RETURN-CODE`（`RTNCODE-TYPE"COMP5"`）；以 `ADDRESS OF` 作为 `CALL` 的实参；有 `BY VALUE` 实参或形参；有 `CALL`、过程部头部、`GOBACK`、`EXIT PROGRAM` 或 `STOP RUN` 的 `GIVING` 或 `RETURNING`；有类和对象（哈希值，以及传给类库方法的数）；或者有自带长度字段或二进制字段的 SQL：`VARCHAR` 类型的 `EXEC SQL VAR`、SQLDA、`ALLOCATE DESCRIPTOR`、`SQL TYPE`、`GEN-SQLCA`。机器被当作 x86 或 x86-64 | 在这些机器上的值，Windows 和 Linux 都一样：Object COBOL 4.1 的 `prenvi`、wsr1742952511382。其他机器可能不同（bhx1742953021833） |
| `run.program-names` | 程序有 `CALL`、`CHAIN`、`CANCEL`、`SET ... TO ENTRY`、`ADDRESS OF PROGRAM`、`LINK`、`XCTL`、`WHENEVER ... DO CALL` 或类 `entryCallback`：不区分大小写，即 `NOCASE` | 设置了 `platform = "windows"`、在 UNIX 上从级别 16 起和只写 `MF` 时（默认值 `CASE` 与页面一致）、写了指令 `CASE` 或 `NOCASE`，以及级别 15 及以前（cyadir；页面在所有平台上都给 `NOCASE`）。Windows 的级别 16 和 17（其页面没有指明平台）以及没有平台时的级别 16 以上和只写 `MF` 不在此列（HRCDRHCDIR1R，[证据](../../evidence/micro-focus.md#mf-case-default)） |
| `run.display-comp-5` | `DISPLAY` 或 `EXHIBIT` 无符号、带小数，或位数不是 4 也不是 9 的 `COMP-5`、`BINARY-LONG` 之类；以及多于一个字节或带小数的 `COMP-X` | `S9(4)` 和 `S9(9)`：Object COBOL 4.1 的 `prh2cp`、kft1742952402734、vlkfnvUf_D5mIsajCK~khA。`PIC X COMP-X`：mzy1742953323607 |
| `run.display-numbers` | `DISPLAY` 或 `EXHIBIT` 其他用法的数：`COMP`、`BINARY`、`COMP-3`、`COMP-6`、`COMP-1`、`COMP-2`，或 `RETURN-CODE` 等特殊寄存器；11.0 之前还包括带符号但不是 `SEPARATE` 的 `USAGE DISPLAY`，但 3.0 使用大型机方言时除外 | 其余的 `USAGE DISPLAY`：11.0 的发行说明（第 9 页）、gwe1742953112886_2、HRLHLHPDF80D；`LENGTH OF`，它是 `9(9)`（HRLHLHCLANU020） |

如果程序在 Windows 上运行，用下面的规则文件说明，前两条就不再列出：

```toml
format = 1
name = "our-machine"
extends = ["MF"]
platform = "windows"

[run]
byte-order = "little-endian"
```

其他机器见 [Solaris 上的 Micro Focus COBOL 3.2J](#solaris-上的-micro-focus-cobol-32j)。设置 `platform = "unix"` 时，名称从级别 16 起和只写 `MF` 时按 `CASE` 处理，与页面一致；级别 15 及以前、Windows 上和没有平台时按 `NOCASE` 处理（[UNIX 上的默认值](../../using/program-names.md#the-default-on-unix)）。

### 缺少规则时

| 功能 | 没有该规则时 |
| --- | --- |
| 布局 | 该数据项没有布局，消息会指出缺少什么 |
| 类型检查 | 给出提示而非问题，与现在相同 |
| `cobaltite run` | 拒绝执行，除非 `run` 中的所有规则都已知 |
| `cobaltite java` | 拒绝执行，除非 `storage` 和 `run` 中的规则就是 IBM 的规则 |

### 编译器的发行版

区分编译器的哪些发行版也是数据：[releases](../../../crates/cobaltite-rules/releases) 中每个厂商一个文件。`--dialect MF:VC-2.3-U2` 的名字取自那里，文法中的标记也是如此。如果级别已经存在，新增一个发行版只需在那里加几行。有两件事还需要修改 Rust：

- 新的保留字表还要手工加入 `apps/cobaltite-lsp/src/words.rs` 的列表；
- Micro Focus 的新级别还要加入 `src/options/dump.rs` 的列表；指令的作用在该级别有不同时，还要写入 `directives/MF.toml`（需要计算的部分写入 `src/options/mf.rs`）。

```toml
[release."VC-2.3-U2"]
parent = "VC-2.3-U1"
level = 18
words = "3.0"
title = "Visual COBOL and Enterprise Developer 2.3 Update 2"
```

| 键 | 含义 |
| --- | --- |
| `parent` | 同一产品线上的前一个发行版；只有第一个没有 |
| `level` | 它的 `MFLEVEL` 级别（HRCDRHCDIR4E） |
| `words` | 它的保留字表，即 `words/mf` 中的一个文件；有 `level` 的发行版必须给出 |
| `title` | 消息中使用的产品名 |
| `stands-for` | 只是该发行版（该级别的最后一个）的另一个名字：`MF:LEVEL-18` 就是 `MF:VC-2.3-U2`，自 2.3 起成立的规则对它也成立 |
| `was` | 该发行版以前的名字。不接受它：用到它时，消息给出新名字 |
| `checked = { storage = "pages" }` | 按这些页面，已知该方言的内置存储规则在该发行版成立。没有它时，`layout`、`run` 和 `rules` 拒绝该发行版，除非用 `--rules` 给出规则 |

- 先后由 `parent` 决定，而不是由数字决定：Net Express 和 Server Express 都来自 Object COBOL 4.1。
- 文件开头的 `latest` 是单独的 `MF` 所表示的发行版。
- 文件开头的 `patches = ["WP", "HF", "PU"]`：`NE-5.1-WP7` 这样的名字，即已列出的发行版后面加上其中之一和数字，按该发行版处理，并给出警告。改变了什么的补丁应有自己的发行版。
- 以下都是错误，并给出行号（`tests/releases.rs`）：未知的键，不在前面的 `parent`，重复的名字，与文件名不符的 `vendor`，有 `level` 而没有 `words`，`was` 是另一个发行版的名字，以及 `stands-for` 不是该级别的最后一个发行版。

#### 各发行版的规则

规则文件用 `since` 说明并非在所有发行版都相同的规则。文件中的 `vendor` 说明它指的是哪个厂商的发行版。上面的值是第一个发行版的值：

```toml
vendor = "MF"

[storage]
bit = "unknown"

[since."level 14".storage]
bit = "packed"

[since."NE-3.0".run]
size-error-bytes = "notrunc-cut"
```

- `since` 的键与[指令](#各发行版的指令)中的含义相同：从该发行版起，对所有来自它的发行版成立，直到下一个含有该规则的 `since`；`level 14` 是该级别及以上的所有发行版。
- 单独的 `MF`，以及扩展 `MF` 的文件，取最后一个发行版的值。
- `--dialect` 或 `syntax`（包括规则文件中的 `syntax`）中的版本使这些规则取该版本的值。规则文件不用 `since` 给出的值，以及选项给出的值，保持不变。
- 以下是错误，并给出行号（测试在 `src/file.rs`）：有 `since` 而无 `vendor`，或有 `vendor` 而无 `since`；未知的发行版、规则或值；`since` 不按发行版的顺序；规则没有第一个发行版的值；其中含有 `name`、`syntax` 或 `platform`。
- 用户的文件也可以使用 `since`、`[release]` 和 `[directive]`，它们优先于内置文件（[指南](../using/rule-files.md)；`tests/user_rule_files.rs`）。那里的规则不必有第一个发行版的值：没有时，在第一个 `since` 之前，前面的文件所说的成立。对代码和内置文件来说，用户的发行版就是它所来自的内置发行版。

#### 源程序方言的规则

由源程序属于哪种方言决定、而与执行方式无关的内容，放在 [dialects](../../../crates/cobaltite-rules/dialects) 中：例如 `::` 或下标中的逗号是什么，可以使用哪些货币符号，是否有 `ENTRY`。

- `common.toml` 列出每条规则的含义，以及没有另行说明的方言所用的值；各方言的文件只写不同之处及其页面。`none.toml` 用于没有 `syntax` 的规则。
- 与规则文件一样，规则可以用 `vendor` 和 `since` 从某个发行版起取另一个值。
- 它们随 `syntax` 而定，与规则文件无关：借用其他编译器执行方式的文件，仍然使用其语法所属方言的规则。因此规则文件不能写这些规则。
- `tests/dialect_rules.rs` 在每个发行版上，把每条规则与它所代表的方言和级别进行比较。

#### 各发行版的指令

哪个发行版有哪些指令、有指令的哪些值，指令可以写在源程序的什么位置，以及随发行版而不同的默认值，都写在 [directives](../../../crates/cobaltite-rules/directives) 中，每个厂商一个文件；目前只有 Micro Focus。指令的每个形式做什么也写在这个文件里；需要计算的部分用 `code` 指向 `src/options/mf.rs` 中的函数。

```toml
[[SSRANGE.form]]
value = "2"
point = "UDI073"
why = "ssrange-2-untold"
since."VC-3.0" = { has = true }
setting = { part_checks = "inside" }

[[CHECKDIV.form]]
value = "ACOS"
has = false
why = "checkdiv-came-with-4.0"
since."VC-4.0" = { has = true }
rules = { "run.division-by-zero" = "dividend" }

[[ANALYZE.form]]
any = true
outside-only = "in the source, as its page does not let it be in $SET (cyadir of Object COBOL 4.1)"
```

```toml
[COMP5-BYTE-ORDER]
has = false
since."VC-2.1" = { has = true }
since."VC-2.3" = { has = false, why = "comp5-byte-order-gone-with-2.3" }

[[RECMODE.form]]
value = ["ENTCOBOL", "MVS", "OS390", "VSC21", "VSC22", "VSC24"]
has = false
why = "recmode-came-with-level-12"
since."level 12" = { has = true }

[PRESERVECASE]
page = "HRCDRHCDIRC9"
has = false
set = "any"
since."VC-2.1" = { has = true, default = "NOPRESERVECASE" }
since."VC-2.3-U1" = { default = "PRESERVECASE" }

[[SSRANGE.form]]
value = "2"
point = "UDI073"
why = "ssrange-2-untold"
since."VC-3.0" = { has = true }
```

| 键 | 含义 |
| --- | --- |
| `has` | 第一个发行版是否有它；不写即为 true |
| `since."<发行版>"` | 从该发行版起，对所有来自它的发行版成立，直到下一个 `since` |
| `since."level 12"` | 对每条产品线上该级别及以上的所有发行版成立 |
| `why` | 没有它时为何拒绝，指向 `[why]` 中的文本；不写则用 `[missing]` 中该发行版的文本 |
| `[[<名字>.form]]` | 指令的形式：`value`（一个值或列表）、`other-than`（这些以外的任何值）、`plain = true`（没有参数）、`empty-parens = true`（括号内没有参数，区别于 plain 形式）、`no-value = true`（没有参数，或多于一个）、`any = true`（任何参数）；加 `no = true` 为带 NO 的形式（单独的 `no = true` 是无值的 NO 形式） |
| `nothing = true` | 该形式不起作用 |
| `refused = "text"` | 该形式被拒绝，理由为这段文字 |
| `outside-only = "text"` | 该形式只能从源程序外给出；文字说明为何不能写在 `$SET` 中 |
| `unsettled` 和 `unsettled-why` | 该形式存在，其作用由 `unspecified/*.toml` 中的这个点决定；`unsettled-why` 说明没有页面述说的内容 |
| `rules = { "key" = value }` | 规则文件中的规则；`open = true` 时证据为 `open`，否则为 `manual` |
| `setting = { key = value }` | `src/options/settings.rs` 的 `Settings` 的一个字段，或 `src/options/mf.rs` 中命名的设置之一 |
| `code = "name"` | `src/options/mf.rs` 中的函数，用于需要计算的形式 |
| `point` | 用在形式中，代替 `has`：没有页面说明该发行版是否有它，由 `unspecified/*.toml` 中的这个点决定；`why` 说明不知道的是什么 |
| `page` | 指令的页面 |
| `set` | `$SET` 可以在哪里写它：`any`，任何位置；`initial` 或 `first-line`，只能在第一行代码之前，按其页面的用词；`before-program`，有改变时只能在第一个程序之前，不写即为此；`never`，不能写 |
| `set-why` | 位置不对时的理由，指向 `[why]` 中的文本；代替通常写出 `page` 的文本 |
| `default` | 没有给出时成立的形式，如 `"NOFASTINIT"`；文件不说明时为 false |

- 以上各项都不需要说明的指令不需要条目。
- `set`、`set-why` 和 `default` 也可以写在 `since` 中。`since` 没有写的内容保持不变。形式本身也可以有自己的 `set` 和 `set-why`，但不写在 `since` 中。
- 一个形式最多只有一种作用，作用也可以写在 `since` 中，从而随发行版而异。多个形式与指令匹配时，以第一个说明其作用的形式为准。
- 只检查直接给出的内容，不检查由另一个指令设置的内容。
- 以下都是错误，并给出行号（`tests/directive_files.rs`）：未知的键、发行版或文本，没有用到的文本，不按发行版顺序的 `since`，把级别当作发行版的 `since`（`LEVEL-12` 只是 Net Express 5.1），重复的指令或形式（包括带 NO 的，如 `[NOA]` 和 `[A]`），缺少 `why` 的缺失形式，不是大写的值，缺少所需页面或文本的 `set`，不是该指令形式的 `default`，一个形式有多种作用，没有 `unsettled-why` 或不是点的 `unsettled`，类型不对的作用值，没有对应键的 `open` 或 `unsettled-why`，以及不是 true 的 `plain`、`empty-parens`、`no-value` 或 `any`。

`tests/directive_files.rs` 读取形式的作用和选择方式，`src/options/dump.rs` 检查该文件命名的每个设置和代码都是已知的。有两个测试监督随发行版而不同的内容：

- `src/options/dump.rs` 把每个选项在每个发行版下的作用的哈希值与原来的值进行比较。它的开头说明了省略了哪些选项、平台和策略的组合。
- `tests/dialect_questions.rs` 列出代码中仍在询问方言的地方。这个列表只能缩短。只为引用页面的文本而询问方言的地方也计算在内。

#### 设置其他指令的指令

`DIALECT` 的每个方言在各发行版设置什么，以及 `ACU`、`RM`、`NORM` 和 `MS` 设置什么，都写在 [directive-sets](../../../crates/cobaltite-rules/directive-sets) 中，每个厂商一个文件；目前只有 Micro Focus。文件开头说明了每个键。

```toml
books = ["NE-3.0", "SX-2.0", "...", "VC-5.0", "VC-6.0"]
each-dialect-from = "VC-2.1"

[dialect.ACU]
page = "GUID-04C1CFF2-F851-4315-8425-CD03165272E6"
rules = { "names.keys-qualified-by-file" = true }
sets = '''ACU ACUCOMMENT ACUSYNC ... TRUNC"ACU"'''

[[differs]]
dialects = ["ANS85"]
at = ["VC-5.0"]
remove = '''...'''
add = '''...'''
```

| 键 | 含义 |
| --- | --- |
| `books` | 从这些发行版起，方言的页面有所不同；一个发行版的“书”是它所来自的最后一个 |
| `each-dialect-from` | 第一个包含每个方言列表的书 |
| `other-directives` | 列表中有、而 `directives` 的文件没有的指令 |
| `[directive.<名字>]` | 一个指令设置什么，及其页面 |
| `[dialect.<名字>]` | 按最后一本书，一个方言设置什么；顺序与页面相同，因为后面的项覆盖前面的项 |
| `also`、`called` | 方言的其他名字：始终有效，或只在某些书中有效 |
| `rules` | 方言在列表之外设置的规则；其他任何方言都把它们恢复为 `[without-dialect]` 的值 |
| `instead` | 列表中的某个指令在该方言中设置的规则，代替它单独使用时的作用 |
| `[[differs]]` | 某些书的列表与最后一本的差别：`remove` 和 `add` |
| `[[list]]` | 完整的列表，用于 `each-dialect-from` 之前的书；带 `only-grammars = true` 时只用于文法读取的内容 |
| `[[untold]]` | 在某些书中因没有页面给出列表而被拒绝的方言，以及理由 `why` |
| `[grammars]` | 设置拒绝该方言时，文法读取哪本书的列表 |

- 列表不同的新发行版只需在 `books` 末尾加一项，并为它前面的那本书写 `[[differs]]`，不用改 Rust。
- 以下都是错误，能指明位置时给出行号（`tests/directive_sets.rs`）：未知的键、发行版、规则或值；`books` 不按发行版的顺序；重复的方言；`[[differs]]`、`[[untold]]` 或 `[[list]]` 中有文件没有的方言，或不能写在那里的书；同一方言在同一本书中有两个列表或两个理由；有供设置使用的 `[[list]]` 的方言，在 `each-dialect-from` 之前的另一本书中既没有列表也没有 `[[untold]]`；`directives` 的文件和 `other-directives` 都没有的指令，以及 `other-directives` 中没有列表用到的指令；`[without-dialect]` 没有恢复的规则；`instead` 中有列表所没有的指令。

## 移动和比较

每一对种类是一条规则，其值为 `true`、`false` 或未知：

```toml
[move]                            # from, then to
decimal = { alphanumeric = true, national = false }

[compare]                         # the order does not matter
pointer = { integer = true }
```

种类有 `group`、`alphabetic`、`alphanumeric`、`alphanumeric-edited`、`integer`、`decimal`、`computational-integer`、`computational-decimal`、`floating-point`、`numeric-edited`、`national`、`pointer` 和 `index`。计算型的是二进制或压缩十进制：IBM 允许将字符形式的数字与文本比较，但不允许这些。`decimal` 是带小数的数字。

`false` 是一个问题。如果未知，会给出提示，说明并非所有编译器都能这样做。`types` 中有四条规则与字面量和 `STRING` 有关，参见 [IBM.toml](../../../crates/cobaltite-rules/rules/IBM.toml)。

IBM 的规则来自其 Language Reference 6.4 中的表格。GnuCOBOL 的规则是测得的，每一对都用 `-std=default`、`ibm` 和 `mf` 测过。其他方言只有这两者一致的部分。以前有两处错误：指针与数字的比较在所有方言中都被接受，而这两者都不允许；IBM 的压缩十进制数与文本的比较没有被报告。

Micro Focus 允许任何 USAGE 的整数与字符比较："The numeric operand is treated as if it were moved to a USAGE DISPLAY item of the same size"（HRLHLHPDF60C）。

- `COMP`、`COMP-3`、`COMP-5` 和 `COMP-X` 项按其数字比较，不带符号，与 `MOVE` 到字符项的结果相同（HRLHLHPDFA02）。
- 带小数的数字被拒绝，因为该操作数 "must be an integer data item or an integer literal"。
- `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG` 和 `BINARY-DOUBLE` 的项被拒绝，因为它们只能传送到数字项或数字编辑项（HRLHLHPDFA02）。
- 其他方言在此处拒绝二进制项和压缩十进制项。

Micro Focus 中与数字项和数字编辑项有关的 `MOVE`（[用户需要修改什么](../using/numbers.md)）：

- 索引名和索引数据项不能是 `MOVE` 的操作数（HRLHLHPDFA02）：在运行之前拒绝。
- 由数字组成的字母数字常量是无符号整数，最多 38 位。不表示整数的常量得到零，并有警告；`check` 报告错误 `check.moves.not-integer`（HRLHLHPDFA02）。带符号或空格的数字被拒绝（[UAR014](../unspecified-behaviour.md#已登记的点)）。使用 `RM` 时字符按原样传送。
- 由数字组成的 `ALL` 重复到该项的字符位置数，按无符号整数传送（HRLHLHCLANU014F004）：`ALL "12"` 到 `PIC 9(3)` 得到 121。对于 USAGE 不是 `DISPLAY` 或 `NATIONAL` 的数字项，结果取决于位置数时则拒绝（[UAR015](../unspecified-behaviour.md#已登记的点)）。
- 字符与 PICTURE 不符的编辑项，作为数字是零（HRLHLHPDFA02）。
- 编辑项的 `VALUE` 是数字常量时，与传送该常量相同，但不受 `BLANK WHEN ZERO` 影响：`PIC ZZ9.99 BLANK WHEN ZERO` 的 `VALUE 0` 是 `  0.00`。该项的 88 层的数字值以同样方式编辑，`SET` 和条件都如此；文字值按原样使用（HRLHLHPDFC03）。只有对带 `BLANK WHEN ZERO` 的项用常量 0 的 `SET` 默认被拒绝（[UDT061](../unspecified-behaviour.md#已登记的点)）。带符号的常量被拒绝，因为只有带符号的数字项才能有这种值（HRLHLHPDF40R）。

## 文法中的标记

`%only(MF GC)` 标出文法的一部分，而不改变解析的内容。下面这些标记的作用方式相同，作用到它们所开始的序列的末尾：

| 标记 | `Access` | 语句 |
| --- | --- | --- |
| `%read` | `Read` | 使用其值 |
| `%write` | `Write` | 给出一个不依赖于旧值的值 |
| `%update` | `Update` | 给出一个依赖于旧值的值 |
| `%readwrite` | `ReadWrite` | 使用其值，然后给出另一个值 |
| `%length` | `Length` | 只使用其长度 |
| `%any` | `Any` | 可能做任何事 |

- **最内层的标记优先**。但在 `MOVE A TO B(I)` 中，无论 `B` 的标记是什么，`I` 总是被读取。条件、计算和函数实参中的数据项也是如此，而在 `LENGTH OF` 之下只有长度起作用。
- 标记不会延伸到其他语句中，例如 `ON ERROR` 之后的语句。
- 在用户添加的语句中，**没有标记就表示 `Any`**。
- **`Cobol.kg` 中的语句还没有标记**。这些语句做什么由 [uses.rs](../../../crates/cobaltite-semantics/src/uses.rs) 中的一张表格说明。如果有标记，则以标记为准。因此替换某条内置规则的规则，只需在行为不同之处加标记。
- 语法树在其节点中保留标记（`Tree::access`），因此 `cobaltite_semantics::analyze` 不需要别的东西。标记不在 XML 中，查询也看不到它们。

以下内容留在 Rust 中，因为它们与操作数的位置无关：

- `CORRESPONDING`，它取决于两个组项中的数据项。
- 语句中没有名称的效果：`FILE STATUS`、`SQLCODE`、表的长度。`FILE STATUS` 已经会由任何指名该文件的语句设置，用户添加的语句也不例外。

## 只修改文法的一部分

`--grammars` 的文件夹不需要内置文件的副本，那样的副本会错过以后所有的修正。一个有自己名称的文件扩展其中一个内置文件，并且只包含不同之处。文件夹中有 `Our.kg` 时，预处理器的一条语句就能被认识：

```
grammar Our extends Cobol.

extend def statement = fetchRateStatement end
extend def verb = FETCH-RATE end

def fetchRateStatement =
    FETCH-RATE ( %read identifier | literal ) INTO ( %write identifier )
end
```

- `extend def` 向一条规则添加内容；添加的内容在该规则自身的内容之前尝试。带有内置规则名称的 `def` 替换该规则。
- `Our` 可以扩展 `Cobol`、`SQL`、`CICS`、`Directives` 或 `CobolPreprocessing`。
- **新关键字不加引号**。加引号的词不是保留字，因此在没有句点的 `MOVE X TO Y FETCH-RATE A INTO B` 中，`FETCH-RATE` 会成为 `MOVE` 所设置的又一个数据项。
- **新语句也必须加入 `verb`**，否则在另一条没有句点的语句之后就找不到它。
- 其中的名称与其他地方一样查找。[标记](#文法中的标记)说明它设置还是使用这些名称。

## 试用

### 1. 所有方言的存储规则

现在所有七种方言都是规则文件。大小和对齐与之前的代码做过比较，涵盖方言、用法、PICTURE 和符号的 144,648 种组合：没有差异。

真正的检验是 GnuCOBOL 的 `-std=ibm` 和 `-std=mf`，这是我们以前没有的。它们是一个我们能运行的编译器的选项，因此可以代表那些我们无法运行的编译器的选项。它们就是 `GC+IBM` 和 `GC+MF`，[compare_layouts.rs](../../../crates/cobaltite-semantics/examples/compare_layouts.rs) 将它们与 cobc 做比较。其他 `-std` 只有用于其布局的文件，参见 [gnucobol-layout.md](../dialects/gnucobol-layout.md#其他配置)。

发现：

- **测量是必要的**。两个文件的第一版都是错的，尽管它们遵循了 cobc 的配置文件。使用 `-std=ibm` 时只有 `COMP` 的大小不同，`COMP-5` 不变，而这种格式当时甚至无法表达这一点。使用 `-std=mf` 时 `SYNCHRONIZED` 不起作用。
- 位数不多，因此表格可以表达代码以前计算的内容（“能容纳最大值的最少字节数”）。
- 并非一切都是数字。`PIC X(n) COMP-X`、`USAGE BIT`、`SYNCHRONIZED` 以及数据项的放置方式需要具名的选项。
- **`placing` 是实际上的极限**。GnuCOBOL 用另一种算法放置松弛字节，而不是用另一些数字（参见 [gnucobol-layout.md](../dialects/gnucobol-layout.md)）。采用第三种方式的编译器需要 Rust。
- 对 `MF` 和 `HITACHI` 省略 `sync` 的规则，得到的结果与以前相同：对齐的数据项在哪里是未知的。

### 2. 难处理语句的标记

这只在纸面上试过。内置文法还没有这些标记。

`ADD`：`TO` 做什么取决于 `GIVING`。文法已经为每种情况各有一个分支，因此标记只需跟随它们：

```
where private def format2 =
    %not (CORRESPONDING | CORR)
    (%read identifier | literal)+
    [ to     : %read TO (identifier | literal) ]
    ( giving : GIVING (%write identifier [rounded])+ )
end

where private def format3 =
    %not (CORRESPONDING | CORR)
    (%read identifier | literal)+
    ( to : TO (%update identifier [rounded])+ )
end
```

`STRING` 和 `UNSTRING`：如今要在操作数之前的关键字中查找 `INTO`、`POINTER` 和 `TALLYING`。有了标记就不需要这样做：

```
def stringStatement =
    STRING
    ( ( %read identifier | literal )
      [DELIMITED [BY] (SIZE | %read identifier | literal)] )+
    INTO (%write identifier) [[WITH] POINTER (%readwrite identifier)]
    ...

def unstringStatement =
    UNSTRING (%read identifier | %except(IBM ILE TANDEM ISO) literal)
    [ DELIMITED [BY] [ALL] (%read identifier | literal)
      ( OR [ALL] (%read identifier | literal) )* ]
    INTO (
      (%write identifier)
      [DELIMITER [IN] (%write identifier)]
      [COUNT [IN] (%write identifier)]
    )+
    [[WITH] POINTER (%readwrite identifier)]
    [TALLYING [IN] (%update identifier)]
    ...
```

`CALL`：`arg` 对三者是同一条规则，因此其标记必须来自外部：

```
where def byReference =  %any  [[BY] REFERENCE] (modifier | arg)+  end
where def byContent   =  %read [BY] CONTENT     (modifier | arg)+  end
where def byValue     =  %except(ISO<2002) %read [BY] VALUE (modifier | arg)+  end
```

`READ`：`INTO (%write identifier_format2)` 和 `KEY [IS] (%read qualifiedDataName)`。

`SET`：名称出现在说明它们会怎样的那个词*之前*。这条规则必须拆分为多个分支：

```
( (%update setTarget)+ ( up:   UP   BY (%read identifier | integer)
                       | down: DOWN BY (%read identifier | integer) )
| (%write setTarget)+ ( to: ... )
)
```

发现：

- 这六种都可以写出来。`WRITE ... FROM` 和 `INSPECT` 必须像 `SET` 那样拆分。
- 拆分会使解析器把名称读两遍。对于常见的 `WRITE` 和 `INSPECT`，这需要测量。
- 拆分不得改变语法树，因为用户的 XPath 查询依赖于它。文法测试可以检验这一点。
- 标记只说明读取和写入了什么。例如操作数必须是整数，这仍然留在 `types.rs` 中。这类标记可以以后再加。

### 3. 有自己的选项和语句的用户

使用 `IBMCOMP` 的 Micro Focus，以及一个带有语句 `FETCH-RATE currency INTO rate` 的预处理器。用户需要编写：

1. `our-mf.toml`，如[示例](#示例)所示：寥寥几行。这现在就能用。
2. `Our.kg`，如[上文](#只修改文法的一部分)所示，现在就能用，带上标记：

   ```
   def fetchRateStatement =
       FETCH-RATE (%read identifier | literal) INTO (%write identifier)
   end
   ```
3. 在 `cobaltite.toml` 中写明规则文件和 `Our.kg` 所在的文件夹。

发现：

- 第一版中关键字加了引号，而没有任何提示说明为什么找不到这条语句。在这里，用一个小程序试一试与对规则一样必要。
- 在未知语句之后，控制被认为会继续向下。结束程序或转到某个段落的语句无法描述。这可能也需要标记。

## 运行时规则

程序在执行时做什么，写在 `run`、`run.files` 和 `run.sort` 这几个节中，例如 `inspect = "by-phrase"` 或 `"by-position"`。有两个文件包含全部规则，即 [IBM-run](../../../crates/cobaltite-rules/rules/IBM-run.toml) 和 [GC-run](../../../crates/cobaltite-rules/rules/GC-run.toml)，方言 `IBM` 和 `GC` 分别扩展它们。每条规则的含义在 [run.rs](../../../crates/cobaltite-rules/src/run.rs) 中说明。

### 源程序中的选项

源程序中的选项，例如 `CBL TRUNC(BIN)`，会改变它们所针对的程序的规则，参见 [options.rs](../../../crates/cobaltite-rules/src/options.rs)。它们优先于所有规则文件，此时规则的证据就是该选项的证据。[这是它们的作用](../dialects/compatibility/options.md#源程序中的选项)。以下这些值用于 IBM 的选项，也可以写在文件中：

- `arithmetic = "limited-31"`：与 `limited` 相同，但为 31 位，用于 `ARITH(EXTEND)`。与之配合时 `max-digits` 应为 31。两者都会在中间结果位数超出时丢掉最前面的位并给出警告，这不是长度错误（[影响](../using/other-results.md#中间结果超过-30-位)）。
- `arithmetic = "os-vs"`：OS/VS COBOL 的中间结果（GC26-3857-3 的附录 D），用于 Micro Focus 的 `ARITHMETIC"OSVS"`；参见 [compatibility.md](../dialects/compatibility/options.md#源程序中的选项)。与之配合时 `max-digits` 应为 18。
- `display-numbers = "sign-in-front"`：`DISPLAY` 将符号显示为单独的字符，用于 `DISPSIGN(SEP)`。
- `display-numbers = "micro-focus-compat"` 和 `"micro-focus-sep"`：同 `"micro-focus"`，但符号在最后一位数字里或在前面，用于 Micro Focus 在 IBM 大型机方言下的 `DISPSIGN"COMPAT"` 和 `"SEP"`（GUID-D16C5A95）。
- `display-numbers = "micro-focus-comp-3-compat"` 和 `"micro-focus-as-stored"`：同 `"micro-focus"`，用于没有 `DISPSIGN` 的 IBM 大型机指令和方言。两者下带符号的 `COMP-3` 都是登记的点 [`UDT078`](../unspecified-behaviour.md#已登记的点)；第二个用于 3.0 版，`USAGE DISPLAY` 中包含在数字里的符号按存储的字符显示（Visual COBOL 3.0 的发行说明，2879364）。
- `integer-dates = "lilian"`：函数的第 1 天是 1582 年 10 月 15 日，而不是 1601 年 1 月 1 日，用于 `INTDATE(LILIAN)`。
- `quote = "apostrophe"`：表意常量 `QUOTE` 是什么，用于 `APOST`。

Micro Focus 源程序外的指令先于源程序中的指令：`cobol.dir`、`cob` 的选项、`cobaltite.toml` 和命令行中的指令。所选级别的手册中没有的 `cobol.dir` 指令，在 2.3 Update 1 之前的 Enterprise Developer 2.1 到 2.3 和 Server Express 4.0 SP2 被跳过并给出提示 `PRT002`，因为这些编译器会跳过它继续编译（HHBUCHCOMP09）；在其他级别被拒绝。用单引号括起的参数（如 `OOCTRL'-W'`）在任何地方都被拒绝。[详情](../evidence/micro-focus.md#mf-directive-quotes)。

### COBOL 85 标准

[ISO1985](../../../crates/cobaltite-rules/rules/ISO1985.toml) 用于 `--dialect ISO:1985`，即 COBOL 85 标准。

- 它包含标准所规定的内容，每条规则都附有在[其文本](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf)中的页码；凡标准留给编译器决定之处，它扩展 `GC`，并以 `open` 作为证据。
- 关于函数的修正案不在该文本中。
- 这与 `cobc -std=cobol85` 不同。根据 `probe` 的程序，后者在 `run` 的规则中只有三条与 cobc 的默认设置不同：`independent-segments`（此时与标准相同）、`data-without-value` 和 `files.assigned-name`。
- COBOL 85 测试套件中有四个测试[用它仍然失败](../dialects/compatibility/README.md#cobol-85-测试套件)。

### Micro Focus

`MF` 所扩展的 [MF-run](../../../crates/cobaltite-rules/rules/MF-run.toml) 包含其中的绝大多数规则，大多来自 Visual COBOL 8.0 的手册，并采用其默认指令。

- 每条都注明了所在的页。
- 其余规则未知，文件中说明了原因；只部分已知的 `display-numbers` 也一样，文件中说明了原因。依赖于这些规则的程序很少。这些程序会被拒绝（报错），并指出规则的名称，其他程序则全部执行。
- 每条规则，无论已知与否，都由测试固定：`crates/cobaltite-rules/probe` 中的程序按这些规则执行，必须给出其值，未知的则必须被拒绝；`crates/cobaltite-interp/tests/micro_focus_probes.rs` 中的 `every_rule_of_micro_focus_is_tested` 在某条规则既没有探测程序也没有测试时失败，每条都注明了页或查过的内容。

Fujitsu 没有这样的规则。Hitachi COBOL2002 有[下文](#hitachi-cobol2002)的规则。

查遍这里的所有手册之后，Micro Focus 仍然未知的是：

- 嵌套在另一程序中的程序是否有自己的 `SORT-RETURN`（`sort.sort-return`）。只有 `JSON-CODE` 和 `JSON-STATUS` 被说明为最外层程序中的 `GLOBAL`（HRLHLHCLANU020）。
- `DISPLAY` 对带符号的 `COMP"UNPACKED"` 的 `COMP` 和 `COMP2"DECIMAL"` 的 `COMP-2` 显示什么：只说明它们得到一个分离的符号（HRLHLHPDF80D）。
- `COMP-1` 和 `COMP-2` 如何参与 40 位的运算，包括非整数的指数。它们是 6 至 7 位和 15 至 16 位的 IEEE 数（Object COBOL 4.1 的 Programmer's Guide 1.4，以及 HP MPE/iX 的 User Guide），指数只有 2 位（Server Express 2.0 的 Programmer's Guide 1.3），浮点运算的结果总是舍入（Net Express 4.0 的 lrpdf6），但没有说明运算以什么精度进行。这是登记的点 `UAR001`，对接收项只在[有差别时](../unspecified-behaviour.md)才涉及：`--unspecified UAR001=unguaranteed` 采用 40 位寄存器，项目以其精确值进入，浮点接收项舍入到最近的数（[证据](../evidence/micro-focus.md#mf-floating-items)）。
- 数值函数的精度由它们的表示决定，对 Micro Focus 是 `PIC SV9(39)ES9(4)`（HRLHLHCLANU038、pzm1742953020927）；十个近似函数是点 `UAR012`（[指南](../using/strings-functions.md)）。

依赖这些的程序会被拒绝。USAGE `DISPLAY` 的正数末尾有 `+`，这是从分离符号推断的，并按此执行。

`COMP-1` 和 `COMP-2` 的 `MOVE`，以及表达式只有一个这种项的 `COMPUTE`，已有定论，并且可以执行（[证据](../../evidence/micro-focus.md#mf-move-floating)、[指南](../using/floating-moves.md)）：

- 到定点数据项时，截断精确的二进制值，不舍入：8.7 在 `PIC 9V9` 中得到 8.6。带 `ROUNDED` 的 `COMPUTE` 得到 8.7。
- 到 `COMP-1` 或 `COMP-2` 项时，存入最近的二进制数，因此 1.1 取回仍是 1.1。

查过的手册：

- Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的日文 Language Reference；
- Net Express 3.0、3.1 和 4.0，以及 5.0 及其语句；
- Server Express 1.0、2.0 及其 Programmer's Guide、File Handling 和 Error Messages、2.2 SP1、4.0 SP2 的全部（Language Reference、Programmer's Guide、File Handling、Error Messages 和指令），以及 5.0；
- Object COBOL 4.1 及其 Programmer's Guide，以及 UNIX 版 4.1.20；
- HP MPE/iX 上的 COBOL for UNIX 5.0；
- 这里已有的 Net Express 5.1 和 6.0、Server Express 5.1 和 6.0、Enterprise Developer 2.1、REUZE Developer 6.0 以及 UNIX 版 Studio Enterprise Edition 6.0 的页面；
- Mainframe Express 2.5 SP1 和 3.0、Server Express 2.0.11 SP1、4.0 和英文的 4.0 SP1、Object COBOL Developer Suite 4.1.40 和 4.2、Net Express 5.0 WrapPack 3 和 5.1 WrapPack 1，以及英文的 Enterprise Developer 2.1：都没有更多说明（[evidence.md](../evidence/micro-focus.md#mf-old-manuals-download)）。

下列规则具有仅用于 Micro Focus 的值：

- `arithmetic = "40-digits"`：它用 40 位的十进制浮点数进行计算。
  - 有一本较旧的书写的数字不同：Server Express 2.0.11 SP1（`lrpdf6.htm`）写 `ARITHMETIC"MF"` "evaluates each intermediate result using an internal floating-point register of 38 decimal digits"。这里这句话的其他 24 个副本（Net Express 4.0 至 5.1 WrapPack 1，Server Express 2.2 SP1 至 5.1 WrapPack 2，Mainframe Express 3.0，Enterprise Developer 2.1 HRLHLPDF603S005，Visual COBOL 11.0 和 12.0）都写 40。这只是事实记录：规则针对 3.0 及以后，仍为 40。
- `files.length-of-record = "micro-focus"`：记录长度不一的文件有其自己的文件头。
- `files.record-contains = "fixed"`：只有 `RECORD VARYING` 和 `RECORDING MODE V` 才产生这样的文件。
  - `"by-records"`：同 `"all-records"`，但只有一个数的 `RECORD CONTAINS` 不会使以不同长度描述的记录具有同一长度（`RECMODE"OSVS"`，HRCDRHCDIR5H）。
- `occurs-count`：在使用组项的长度或整个表的地方，`DEPENDING ON` 后面的项可以有哪些值。值不在其中时运行结束（[哪些程序受影响](../using/occurs-count.md)）。对前两个值来说，从 0 到第一个数以下的次数是 `URR060` 这一点，所以 `--unspecified URR060=unguaranteed` 允许使用它。
  - `"in-range"`：从 `OCCURS` 的第一个数到第二个数（Enterprise COBOL 6.4 Language Reference，第 205 页；X3.23-1985，VI-27）。
  - `"zero-for-one"`：同上，第一个数为 1 时也可以是 0（Micro Focus，HRLHLHPDF40F 以及 abk1742952287635 的示例）。
  - `"in-range-or-ends"`：同 `"in-range"`，但手册对其他次数规定了错误，所以不是这一点（RM/COBOL，LRM 第 121 页以及 User's Guide 的错误 102）。
  - `"up-to-maximum"`：从 0 到第二个数（不带 `-debug` 的 GnuCOBOL，实测）。
- `initialize-depending`：如果存放次数的项在组项之外，`INITIALIZE` 带 `OCCURS DEPENDING ON` 的组项时设置多少次出现。
  - `"as-receiver"`：与对该组项执行 `MOVE` 时相同，到当前次数为止（GnuCOBOL，实测；RM/COBOL，LRM 第 335 页；Micro Focus 从 Net Express 4.0 和 Server Express 4.0 SP1 到 6.0，HRLHLHPDF90B）。使用 Micro Focus 的 `ODOSLIDE` 时作为 `URR059` 拒绝。
  - `"forbidden"`：拒绝，对表的单个出现也是如此（更早的 Micro Focus，lrpdf9；X3.23-1985，VI-91）。
  - `"forbidden-for-groups"`：对含有这种表的组项拒绝，对单个出现则允许（Enterprise COBOL 6.4 Language Reference，第 351 页）。
  - `"all"`：所有可能的出现；使用 `ODOSLIDE` 时拒绝（Micro Focus 7.0 及以后，HRLHLHPDF90B；[哪些程序受影响](../using/initialize-depending.md)）。
- `types.computed-subscripts`：作为下标的算术表达式里可以有什么。结果被截断。
  - `"truncated"`：任何数（Micro Focus，HRLHLHCLANU045F002；`ISO:1985`）。
  - `"of-integers"`：只能是整数，所以带小数的项被拒绝（GnuCOBOL，实测）。
  - `"none"`：拒绝这样的下标（IBM、RM/COBOL、Fujitsu、Hitachi）。
- `types.sort-table-by-indexes = true`：对另一个表里的表执行不带下标的 `SORT` 时，由外面每个表的第一个索引决定排序哪一次出现（Micro Focus，HRLHLHPDFC04）。否则必须写出下标。
- `types.sort-places = "restricted"`：在声明部分以及 `SORT` 或 `MERGE` 的过程中拒绝文件的 `SORT` 和 `MERGE`，也拒绝在一个 `MERGE` 中把同一文件写两次（Micro Focus，HRLHLHPDFC04 和 HRLHLHPDFA01；Enterprise COBOL 6.4 Language Reference，第 396 和 453 页；RM/COBOL，LRM 第 410 页；X3.23-1985，XI-16）。`"any"`：不拒绝（其他方言）。
- `types.sort-registers`：`SORT-CONTROL`、`SORT-CORE-SIZE`、`SORT-FILE-SIZE`、`SORT-MESSAGE` 和 `SORT-MODE-SIZE` 在图的数据流中是什么。
  - `"read-by-sort"`：文件的 `SORT` 和 `MERGE` 读取程序移入其中的值（Enterprise COBOL 6.4 Language Reference，第 21 至 30 页）。
  - `"constant"`：它们只含空格或零，没有语句自行读取它们（Micro Focus，HRLHLHCLANU020）。
  - 没有值时（其他方言），图把它们列为 `unknown`。
- `performs-left`：被 `GO TO` 离开的 `PERFORM`，或在自身之内再次执行的 `PERFORM` 会怎样（[指南](../using/control-flow.md)）。
  - `"stay-active"`：保持活动，`PERFORM … TIMES` 的每次执行各有自己的计数（Micro Focus，HRLHLHPDFB01）。
  - `"stay-active-with-one-count"`：同上，但所有执行共用一个计数（GnuCOBOL，实测）。
  - `"any-end-comes-back"`：同上一项，并且任何活动的 `PERFORM` 的范围末尾都会返回（GnuCOBOL 的 `-std=ibm` 和 `-std=mvs`，实测）。
  - `"end-when-repeated"`：再次执行同一个 `PERFORM` 会结束它及其后的所有 `PERFORM`（IBM 和 RM/COBOL，其手册没有说明）。
- `moved-floats`：`MOVE` 或 `VALUE` 的数无法由 `COMP-1` 或 `COMP-2` 项精确保存时，该项得到什么：`"nearest"`，最近的数（Micro Focus，[指南](../using/floating-moves.md)；对 IBM 为假定）；或 `"toward-zero"`，向零方向的数（GnuCOBOL）。
- `types.any-length`：程序的形参在哪里可以带 `ANY LENGTH`，从而其长度取每次 `CALL` 实参的长度（5.0 起的 HRLHLHPDF403；Net Express 4.0 的 lrpdf4；[指南](../using/any-length.md)）。
  - `"contained"`：只在包含于另一个程序的程序里（Visual COBOL 和 Enterprise Developer 2.1 到 4.0）。
  - `"programs"`：最外层程序也可以（Visual COBOL 和 Enterprise Developer 5.0 起；不带版本的 Micro Focus）。
  - `"not-taken"`：完全不可以（其他方言）。
- `types.chain`：`CHAIN` 语句和 `PROCEDURE DIVISION CHAINING` 首部按谁的规则：`"micro-focus"`（HRLHLHPDF806，[指南](../using/calls.md#chain)）或 `"refused"`（其他方言）。
- `types.unbounded-receiver`：带 `OCCURS UNBOUNDED` 的组项作为接收项、且其出现次数在组项之内时有多长。
  - `"actual-length"`：按该次数（Enterprise COBOL 6.5 Language Reference，第 210 页）。
  - `"not-told"`：此时接收项取最大长度，而这样的组项没有最大长度（Micro Focus，HRLHLHPDF40F；其他方言）。除非接受 `URR069` 这一点，否则以它拒绝。
  - `"beyond-storage"`：拒绝，因为 cobc 3.2 会写到存储区之后（GnuCOBOL，实测）。
- `types.occurs-unbounded`：是否有 `OCCURS UNBOUNDED`（Micro Focus 3.0 及以后，HRLHLHPDF40F；Enterprise COBOL 6.5 Language Reference，第 209 页；cobc 3.2 实测）。`types.unbounded-byte-length`：`FUNCTION BYTE-LENGTH` 是否像 `LENGTH` 一样接受带它的组项（第 547 页）。
- `types.length-of-element-alone`：对表元素使用 `LENGTH OF` 是否不需要下标，且结果是一次出现的长度（Enterprise COBOL 6.5 Language Reference，第 23 页）。
- `types.composite-subscripts = true`：一个数据项的各下标合在一起检查，即所指位置必须在表内（Micro Focus，HRCDRHCDIR1H）。`false`：每个下标都必须在 1 到其出现次数之间（其他方言）。
- `types.inspect-trailing`：`INSPECT` 是否有 `TRAILING`。
  - `"format"`：单独的一种格式，只有一个短语，没有 `BEFORE` 和 `AFTER`，只针对单个字符（Micro Focus level 16 及以后，HRLHLHPDF90C）。
  - `"phrase"`：与 `ALL` 和 `LEADING` 一样的短语（GnuCOBOL，实测）。
  - `"none"`：拒绝（其他方言，以及 level 16 之前的 Micro Focus）。
- `types.constant-signs`：在 level 78 的 `VALUE` 中，跟在操作数后面、与数字紧挨着的符号是什么，例如 `10 -1`。
  - `"numbers"`：是第二个数，所以拒绝该常量（Micro Focus，HRLHLPDF603S001）。
  - `"operators"`：是运算符（GnuCOBOL，实测；其他方言）。
- `types.initialize-phrases = true`：`INITIALIZE` 接受 `WITH FILLER`、`TO VALUE` 和 `TO DEFAULT`（Micro Focus，HRLHLHPDF90B）。`false`：带有它们时拒绝（其他方言）。
- `types.sort-by-ebcdic-alphabet = true`：`SORT` 和 `MERGE` 的 `COLLATING SEQUENCE` 接受 `IS EBCDIC` 的字母表（Micro Focus，HRLHLHPDF205）。`false`：拒绝（其他方言）。
- `types.functions-by-repository = true`：`REPOSITORY` 段中列出的内部函数可以不写 `FUNCTION`，程序自己的名字不能与这些函数同名（Micro Focus，从 Net Express 3.1 和 Server Express 2.0 起，HRLHLHPDF206）。`false`：该段对 `run` 没有影响（其他方言和更早的版本）。
- `types.optional-procedure-division = true`：没有过程部的程序可以运行，什么也不做（Micro Focus，HRLHLHPDF601）。`false`：拒绝（其他方言）。写在另一个源单元的头之前的部，在启动运行的源程序中被拒绝，在其他源程序中对 `CALL` 来说不是程序（HRLHLHPDF101）。如果它们吞没了该单元的 `PROGRAM-ID`，则在任何源程序中都被拒绝。
- `types.programs-named-by-file = true`：文件中的第一个程序没有 `PROGRAM-ID` 时，以文件名为名（Micro Focus，HRLHLHPDFX01）。`false`：它没有名字，被拒绝（其他方言）。
- `types.table-values = true`：带 `FROM` 和 `TO` 的 `VALUE` 给表的各元素初值（Micro Focus 级别 12 起，HRLHLHPDF40R）。`false`：拒绝（其他方言）。
- `types.comp-5-characters`：对 GnuCOBOL 和 Micro Focus，带 `COMP-5` 的 `PIC X(n)` 是否是数字。
  - `"text"`：它是字符（其他方言，以及 COMP-5 为紧缩十进制的 GC+GCOS；实测）。
  - `"number"`：它是数字，取其字节能容纳的全部，带 88 级时也如此（Micro Focus，HRLHLHPDF40Q）。
  - `"number-without-level-88"`：它是数字，但直接位于其下的 88 级使其保持为字符（GnuCOBOL，cobc 3.2 实测）。
- `types.texts-in-binary-groups = true`：`COMP` 或 `COMP-3` 组中图形不是数字的项是 `DISPLAY`，`COMP-5` 组中的编辑项也是（Micro Focus，HRLHLHPDF40Q）。`false`：它采用组的用法，而其图形与该用法不符（其他方言）。
- `types.renames-of-renames = true`：级别 66 可以重命名它之前的另一个级别 66（Micro Focus：Server Express 2.2 起，以及级别 12 起的所有版本，HRLHLHPDF40L）。`false`：被拒绝（其他方言和更早的版本）。
- `files.into-with-varying`：`FD` 或 `SD` 有 `RECORD VARYING` 时，`READ` 和 `RETURN` 的 `INTO` 如何传送记录。
  - `"group"`：按组项传送，不作转换（标准，X3.23-1985 VII-45；IBM，Enterprise COBOL 4.2 和 6.5）。
  - `"group-except-lines"`：同上，但行顺序文件按 `MOVE` 的规则传送，因为该子句对它不起作用（Micro Focus，HRLHLHPDFB04、HRLHLHPDF40I）。
  - `"move"`：与没有该子句的文件相同（GnuCOBOL，用 cobc 3.2 实测）。
  - 无论有没有该子句，也无论记录如何描述，GnuCOBOL 都传送记录的字符：值为 12.3 的 `PIC 9(3)V9` 传送到数字后是 123（实测）。
- `files.longer-in-indd-outdd`：比 `INDD` 和 `OUTDD` 的文件的一条记录多出的字符会怎样。
  - `"cut"`：丢弃（Object COBOL 4.1，cyadir 的 `SYSIN`）。
  - `"as-statement"`：`ACCEPT` 与 `READ` 一样停止，`DISPLAY` 在下一条记录继续（从 Net Express 3.0 和 Server Express 2.0 起，HRCDRHCDIR3O、HRCDRHCDIR4Z、HRLHLHPDF80D）。见[从 INDD 的文件 ACCEPT](../dialects/compatibility/option-effects.md#从-indd-的文件-accept)。
- `files.advancing-names = "as-after-1"`：带 `C01` 至 `C12`、`S01` 至 `S05` 或 `CSP` 的 `ADVANCING` 相当于 `AFTER ADVANCING 1 LINE`，即使语句写的是 `BEFORE` 也是如此，这是 Object COBOL 4.1 在 DOS、Windows 和 OS/2 上的做法（其程序员指南 `prdevc.htm`）。
- `files.same-area = "storage"`：`SAME AREA` 中的文件共享其全部存储，因而也共享其记录，无论其组织方式如何。
- `reports = "micro-focus"`：与 COBOL 85 相同，但一页以直到 `PAGE LIMIT` 的空行结束，而不是换页符，并且第一页之前什么也没有。
- `reports = "ibm"`：打印与 COBOL 85 相同。不带 `UPON` 的 `SUM` 之后的数据项，如果是某些 DETAIL 的 `SOURCE`，就只为这些 DETAIL 累加；用报表名执行的 `GENERATE` 相当于对每个 DETAIL 各执行一次（COBOL Report Writer Precompiler，SC26-4301-03，第 183 和 214 页）。带 `SUM` 的数据项只能用报表名限定，不能用它所在的组（第 312 页）。参见[合计](../using/report-totals.md)。
- `reports = "gnucobol"`：打印与 cobc 3.2 相同。报表名不能限定任何名字，带 `SUM` 的数据项可以用它所在的组限定（实测）。
- `json-all-suppressed`：`SUPPRESS` 使 `FROM` 的组项什么都不剩时，`JSON GENERATE` 为它写什么（[指南](../using/json-null.md#suppress-使组项什么都不剩micro-focus)）。
  - `"null"`：写 `null`（Micro Focus 3.0，GUID-EA039140）。
  - `"empty-object"`：写 `{}`（Micro Focus 4.0 起，GUID-EA039140 和 bo4qNheOXKz7ZQdSPlaI1g；IBM 和 GnuCOBOL）。
  - 规则文件中没有它时，只拒绝带 `SUPPRESS` 的 `JSON GENERATE`。
- `external-record-names`：`EXTERNAL` 记录的 `AS` 或 `BY` 之后的文字是否区分大小写（[指南](../using/calls.md#external-as-中的大小写)）。
  - `"same-case"`：`"rec"` 和 `"REC"` 是两个记录（Micro Focus，HRLHLHCLANU005）。
  - `"any-case"`：它们是同一个记录（其他方言）。
  - 规则文件中没有它时，只拒绝带这种文字的 `EXTERNAL` 记录。文件使用 `files.external-names`。
- `literals-of-add`：GnuCOBOL 中，一个算术操作数里的多个字面量怎样计算。`"together"`：取它们的和，作为一个整数；数据项后面跟字面量 0 时就是该数据项；`"apart"`（GnuCOBOL 的 `-std=acu`）：作为两个操作数，结果是绝对值（实测；[指南](../using/other-results.md#gnucobol-向二进制数据项加一个整数)）。
- `renames-moves`：对 `MOVE` 来说，重命名多个项或一个组的级别 66 是什么；只重命名一个组的，在所有区分组的地方也由它决定，例如与国家字符项比较或在 `GIVING` 之后（[指南](../using/move.md#多个项或一个组的级别-66)）。
  - `"group"`：组，移动它的字节（除 GnuCOBOL 外的所有方言；HRLHLHPDF40L）。
  - `"alphanumeric"`：字母数字项（GnuCOBOL；用 cobc 3.2 实测）。
  - 规则文件中没有它时，只拒绝在这样的级别 66 与字符和位数据项以外的项之间移动，或把它传给 `CHAIN USING` 的程序，以及把只重命名一个组的级别 66 与位数据项之间移动、与国家字符、DBCS 或位数据项比较、按 `DBSPACE"MIXED"` 与字符比较、写在 `REPLACING BOOLEAN BY` 之后，或写在 `STOP RUN`、`EXIT PROGRAM` 或 `GOBACK` 的 `GIVING` 之后的程序。
- `string-operands = "checked"`：以下是错误：以组项作为 `STRING` 的目标，`POINTER` 容纳不下文本的长度，没有 `DELIMITED BY` 的 `DELIMITER IN` 和 `COUNT IN`，以数字作为 `REVERSE`、`UPPER-CASE`、`LOWER-CASE` 或 `TRIM` 的参数（HRLHLHPDFC07、HRLHLHPDFC0B、HRLHLHPDF71A）。见[要修改什么](../using/strings-functions.md)。
- `fractional-position = "cut-or-rounded"`：引用修改的起始位置或长度不是整数时，定点数截断，浮点数四舍五入（HRLHLHCLANU045F005）。为 `"not-supported"` 时运行在此停止。
- `unstring = "any-usage"`：`UNSTRING` 的各段可以放入除浮点以外任何 `USAGE` 的数字项和编辑项，与 `MOVE` 相同（HRLHLHPDFC0B）。为 `"display-only"` 时，这些项必须是 `USAGE DISPLAY`。
- `numval-comma = "exchanged"`：有 `DECIMAL-POINT IS COMMA` 时，`NUMVAL`、`NUMVAL-C`、`NUMVAL-F` 及其检查函数的参数中，逗号与句点互换（HRLHLHPDF710、HRLHLHPDF711、GUID-5166B535）。为 `"not-supported"` 时，此时拒绝这些函数。
- `numval-f-sign = "before-and-in-exponent"`：`NUMVAL-F` 的指数必须带符号，见 [NUMVAL-F](../dialects/compatibility/national-dbcs.md)。
- `comp-5 = "wraps"`，用于 `COMP-5` 和 `COMP-X`：它们以二进制补码形式得到负数，即使 PICTURE 没有符号也是如此；是否发生长度溢出（size error）按 PICTURE 的位数判断。
  - 它们的 `VALUE` 受字节数限制，而不是 PICTURE：`PIC 9(4) COMP-5 VALUE H"8AE9"` 是 35561，按 COMP-5 的字节序存为 E9 8A（COMP-X 为大端序，存为 8A E9）。
  - 仍然拒绝：超出字节数的值（`PIC S9(4) COMP-5 VALUE H"8AE9"`、`PIC 99 COMP-X VALUE 256`）、没有 S 时的负值，以及会丢掉非零小数位的值。
  - `COMP`、`BINARY`、`COMP-3` 和 `DISPLAY` 保持 PICTURE 的限制（TRUNC"ANSI"，HRCDRHCDIR73）。
  - `"wraps"` 只是字节以内存放的情况：算术语句的结果超出字节时值未定义，见下面的 `size-error-bytes`。
  - 依据：HRLHLHCLANU943（限制 COMP-5 和 COMP-X 的是存储而不是 9 的个数，TRUNC 不适用）；HRLHLHPDF40R（VALUE 在“the range of values indicated by the PICTURE clause or the USAGE clause”之内）；Server Express 4.0 SP2 的示例 `pic 99 comp-x value 255` 和 `pic 9(2) comp-x value 126`（`uisckb.htm`、`uiadis.htm`）。检索记录见 [evidence.md](../evidence/micro-focus.md#mf-comp5-value-storage)。
  - 测试 `mf_comp5_value_above_picture_fits_storage_hrlhlhclanu943`、`mf_comp5_value_decimal_above_picture_hrlhlhclanu943`、`mf_comp5_signed_value_beyond_storage_refused_hrlhlhclanu943`、`mf_compx_value_above_picture_uisckb`、`mf_comp_value_above_picture_still_refused_hrlhlhpdf40r`（解释器，`micro_focus.rs`）。
- 16 字节、无符号且最高位为 1 的二进制项，其值不小于 2 ** 127。这个数可以存入，但读取时会被拒绝（有 `ON SIZE ERROR` 时也是如此），因为容纳不下它的 39 位数字。它绝不会是负数。
  - Micro Focus 可通过 `BINARY (16)` 和 `COMP-5 (16)` 得到这样的项：字节数为 1 到 16，最多 38 位数字（HRLHLHPDF40Q）；37 或 38 位数字或 `X(16)` 的 `COMP-5` 和 `COMP-X` 也会得到（HRLHLHCLANU935）。这样的项能容纳 "the largest binary number for which the allocated storage has space"（HRLHLHCLANU943）。
  - RM/COBOL 对 19 到 30 位数字使用 16 字节；"the value is always interpreted as a positive number"（User's Guide 12，第 466-467 页）。
  - GnuCOBOL 只有 37 或 38 位数字的 `COMP-X` 是 16 字节，这里不执行；cobc 3.2 在那里因缓冲区溢出而终止。IBM 最多 18 位数字，占 8 字节。
  - 测试 `sixteen_bytes_without_a_sign_hrlhlhpdf40q`（运行时和解释器）、`sixteen_bytes_without_a_sign`（RM/COBOL）、`more_than_eight_bytes_hrlhlhpdf40q`（Java）、`binary-sixteen-bytes-mf`（编译）。
- `comp-5-moves = "as-others"`：`MOVE` 到 `COMP-5` 项时，与其他语句一样存放数。
  - `TRUNC"ACU"` 使它成为 `"picture"`：数按十进制截断到图形的位数，见[兼容性](../dialects/compatibility/options.md#源程序中的选项)。
  - 其他方言也是 `"as-others"`。
- `size-error-decimal`、`size-error-binary` 和 `size-error-bytes = "undefined"`：没有 `ON SIZE ERROR` 而发生长度错误时，若 Micro Focus 让目标的值未定义，程序在存放任何东西之前以错误结束。三种有文档的情况照常执行。
  - 一般规则：“When a size error condition occurs, the value of those resultant-identifier(s) affected is undefined”（Visual COBOL 11.0 的 yaGIFm~isanvDJYFRzN45g，HRLHLHPDF60TU902；直到 Net Express 3.0 都相同）。有 `ON SIZE ERROR` 时目标不变（X~izEPBZ_fizqEGvwTzZCw）。
  - `HOSTARITHMETIC` 设定 `size-error-decimal = "host-arithmetic"`：源中没有浮点项、没有 `**` 和内部函数、操作数和中间结果都不超过 31 位时，`DISPLAY` 或 `COMP-3` 目标截去高位数字（HRCDRHCDIR8C）。除此之外，以及该页没有提到的数字编辑项和 national 目标，值仍未定义。
  - 不带参数的 `TRUNC` 设定 `size-error-binary = "cut"`：`COMP`、`BINARY` 和 `COMP-4` 按十进制截断到图形，`PIC 99 COMP` 的 13 + 150 得 63（HRCDRHCDIR73；e_tGrNvvqQi1SuyfwFUsHw）。默认的 `TRUNC"ANSI"` 下结果不可预测（HRCDRHCDIR73）。
  - 有 `ON SIZE ERROR` 时，由 `NOTRUNC` 二进制项的 PICTURE 决定，而不是由其字节决定："Regardless of the setting of any directive, an arithmetic statement gives the size error condition if the result has more decimal digits than specified in the PICTURE"（HRLHLHCLANU939）。`PIC 99 COMP` 的 13 + 150 是溢出，保留 13。只有 `NOT ON SIZE ERROR` 时该项得到 163，并跳过该短语。
  - `NOTRUNC` 的二进制项、`COMP-5` 和 `COMP-X` 在结果装得下其字节时保留整个结果（e_tGrNvvqQi1SuyfwFUsHw 表中的 163；gor1gbCfj_mv7KpGDb7mTQ，HRLHLHCLANU943）。超出字节时未定义（同一表中的 “ADD 250”，Net Express 5.0 起）。Net Express 3.0 至 4.0 给出 7，即装得下的字节，因此 `--dialect MF:NE-3.0`、`MF:NE-3.1` 和 `MF:NE-4.0` 保留 `NOTRUNC` 二进制项的字节（`size-error-bytes = "notrunc-cut"`）。该页只提到 `NOTRUNC` 的 `COMP`，这些版本没有任何页面说明 `COMP-5` 或 `COMP-X` 超出字节时的结果，所以它们在那里仍被拒绝。
  - 没有页面给出装不下其数的浮点目标的值：没有 `ON SIZE ERROR` 时，程序在那里停止。`COMP` 指令的溢出是 “defined (but nonstandard)”，但没有描述，因此带该指令时，放不下二进制项目的数在存入时拒绝，先于这些规则（HRCDRHCDIR1Z）。
  - `HOSTARITHMETIC` 无论其 `$SET` 在哪里都对整个程序有效：这里对整个源文件有效，以最后一个为准。
  - `not-on-size-error-alone = "no-phrase"`：该页是 “ON SIZE ERROR Phrase Not Specified”（yaGIFm~isanvDJYFRzN45g），并且 “any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified”（X~izEPBZ_fizqEGvwTzZCw）。所以只有 `NOT ON SIZE ERROR` 时目标与没有短语时相同，长度错误跳过该短语。Java 也这样做，只有 DIVIDE、ALL 下标、`**` 和十六进制浮点除外，这些被拒绝。
  - 例外是 `COMP-5` 或 `COMP-X` 目标：“When either clause is present [ON SIZE ERROR or NOT ON SIZE ERROR], only arithmetic results falling within this range [of the 9s] ... are stored”（gor1gbCfj_mv7KpGDb7mTQ；Server Express 4.0 SP2 的 lhclan s043）。只有 `NOT ON SIZE ERROR` 时，它在长度错误时保持原值，是否长度错误由 9 的个数决定；解释器、本机代码和 Java 都一样。查找记录见 [evidence.md](../evidence/README.md#not-on-size-error-alone)。
  - 翻译为 Java 时也一样：生成的代码在那里抛出相同的消息（`Cobol.undefined`，[java.md](../translation/java.md#数字和算术)）；`NOTRUNC` 的二进制数据项不翻译。
  - 其他方言，各自在 cobaltite-rules 和 cobaltite-interp 的 `size_errors.rs` 中测试：
    - IBM 为 `"cut"`（Enterprise COBOL 6.4 语言参考 SIZE ERROR phrases 第 296 页 “truncation rules apply”），适用于没有任何 SIZE ERROR 短语的语句。只有 `NOT ON SIZE ERROR` 时目标保持原值（`"keep"`）：IBM COBOL/370 V1R1 对 CCVS85 4.2 的认证没有不符合项，而其 NC170A 的 MPY-TEST-F2-23 期望这样（NISTIR 5510 2.7.1，NIST-94/1081；[证据](../evidence/README.md#not-on-size-error-alone-ibm)）。
    - GnuCOBOL 为 `"cut"`，`-std=mf` 和 `-std=ibm`（GC+MF、GC+IBM）也一样；只有 `NOT ON SIZE ERROR` 时目标保持原值（`"keep"`）；用 cobc 3.2 实测，`-std=default`、`cobol85`、`cobol2002`、`cobol2014`、`ibm`、`mf` 和 `rm` 都一样。
    - RM/COBOL 为 `"undefined"`（LRM 第 202 页），但 `size-error-binary = "bytes"`：没有短语的 `COMPUTE` 把 32767 放入 `PIC S9(4) BINARY(2)`，而 `MOVE` 得 2767（LRM 第 19–20 页），所以二进制项保留其字节所能容纳的值，超出字节时未定义。Java 拒绝这样的存放。
    - ISO1985 为 `"undefined"`（ANSI X3.23-1985，VI-68）。只有 `NOT ON SIZE ERROR` 时目标保持原值（`"keep"`），尽管 1985 年的文本把这种情况归入 “not specified”：
      - 下一版标准说这些规则 “were not clear”，并说 “Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified”（ISO/IEC FCD 1989:2001，附录 D.1 第 17 项，第 824 页）；
      - COBOL 85 测试套件期望这样（NIST NC170A 的 MPY-TEST-F2-23，以及 NC106A、NC171A 至 NC173A、NC175A 至 NC177A、NC202A、NC253A）。
  - 测试 `host_arithmetic_hrcdrhcdir8c`、`host_arithmetic_uncovered_hrcdrhcdir8c`、`size_error_undefined_yagifm`、`trunc_decimal_cut_and_ansi_undefined_e_tgrnvvqqi1suyfwfushw_hrcdrhcdir73`、`notrunc_binary_e_tgrnvvqqi1suyfwfushw`、`comp_x_comp_5_capacity_gor1gbcfj`、`float_arithmetic_refused_before_size_errors` 和 `comp_directive_overflow_hrcdrhcdir1z`（解释器，`micro_focus.rs`）。检索记录见 [evidence.md](../evidence/micro-focus.md#mf-size-error-without-phrase)。
- `screens = "micro-focus"`：用于屏幕上位置的 `ACCEPT` 和 `DISPLAY`，以及 `SCREEN SECTION`。参见[对它们所知的内容](../dialects/compatibility/screens.md#micro-focus-的屏幕)。
- `environment = "micro-focus"`：[命令行和环境](../dialects/compatibility/execution.md#命令行和环境)。
- `files.line-sequential = "micro-focus"`：`LINE SEQUENTIAL` 文件按其默认运行时开关处理，即在每个控制字符之前加一个 NUL；读入的制表符变成空格；这样的文件可以以 `I-O` 方式打开，参见[版本与支持情况](../dialects/compatibility/execution.md#micro-focus-的-line-sequential-文件)。
  - 其他方言为 `as-bytes`：控制字符是数据，与 IBM 的手册所述相同。
- `files.missing-for-update = "created"`：`OPEN I-O` 和 `EXTEND` 把既非 `OPTIONAL` 也非 `NOT OPTIONAL` 的文件当作 `OPTIONAL`，文件不存在时就创建它，状态为 05，这是默认指令 `OPTIONAL-FILE` 的做法。带 `NOT OPTIONAL` 的文件 `EXTEND` 也会创建，因为该短语只对 `I-O` 起作用（HRLHLHPDF209）。
  - 其他方言为 `"error"`，两者都给出 35；`NOOPTIONAL-FILE` 也是（BKCGCGRMCIS002F015，Enterprise Developer 2.3 Update 1）。
- `display-numbers = "micro-focus"`：`DISPLAY` 对数字显示什么。
  - 没有小数点。
  - 二进制数和 `COMP-3` 如果可以带符号，前面就有符号，`+` 也是如此；而 USAGE `DISPLAY` 的数字符号在末尾：`12345-`，带 `SIGN LEADING` 时在前面（gwe1742953112886）。[谁受影响、应该怎么做](../using/numbers.md#display-signs)。
  - `COMP` 有其 PICTURE 的位数，`COMP-5` 多一位：`PIC S9(9)` 中的 512 为 `+000000512` 或 `+0000000512`。`COMP-X` 的显示与不带符号的 `COMP-5` 相同（HRLHLHCLANU943）。
  - `COMP-1` 和 `COMP-2` 带有指数：` .15000000E 01`。
  - `PIC X(n) COMP-5` 的位数是 USAGE 子句使其等同的整数项的位数，1 到 8 字节分别为 "2, 4, 7, 9, 12, 14, 16 or 18 decimal digit positions"（Net Express 3.0 到 4.0 的 lrpdf4、HRLHLHPDF40Q），所以 `PIC X(4) COMP-5` 与 `PIC 9(9) COMP-5` 一样显示 10 位。该项转记到字符项或与字符比较时，也按同样的位数，更高的位会丢失：`X(5) COMP-X` 的 1099511627775 转记到 `PIC X(13)` 得到 `099511627775 `（[证据](../../evidence/micro-focus.md#mf-binary-beyond-picture)）。PICTURE 为数字时没有页面说明：`PIC 9(n) COMP-5`、`COMP-X`、`NOTRUNC` 下的 `COMP`，或通过组项填入字节的 `COMP`，其值的位数多于 PICTURE 时，在该语句处拒绝（[UAR013](../unspecified-behaviour.md#已登记的点)，[应该怎么做](../using/numbers.md)）。该数据项能容纳其字节所能容纳的全部值，因为 PIC X COMP-X 的数据项会得到状态 254 和 255（Server Express 2.0 的 pracon）。9 到 16 字节的位数为 21、24、26、28、31、33、36 和 38（4.0 起的 HRLHLHPDF40Q）。8 字节在 3.0 及以前为 18 位；从 4.0 起 HRLHLHPDF40Q 同时列出 18 和 19，因此把 `PIC X(8)` 的 `COMP-X` 或 `COMP-5` `MOVE` 到字符项或与字符比较，会在运行之前拒绝（[UAR021](../unspecified-behaviour.md#已登记的点)）。
- [MF] `MOVE` 或算术语句把负数截成零时，符号仍然保留（HRLHLHDPF60RS005）：`-0.04` 在 `PIC S9` 中为 `0-`，在 `PIC ---9` 中为 `  -0`。带符号的 `DISPLAY`、`NATIONAL` 和 `COMP-3` 项以及显示符号的编辑项保留它，二进制项不保留。受影响的程序见[使用说明](../using/numbers.md#带负号的零)。

手册说明了最后一项，符号是单独的，USAGE `DISPLAY` 的数的符号位置由数据定义决定（gwe1742953112886_2，从 11.0 起），以及 `S9(4)` 和 `S9(9) COMP-5` 的位数（Object COBOL 4.1 的 `prh2cp`、kft1742952402734）。其余是在厂商的论坛中看到的，[MF-run](../../../crates/cobaltite-rules/rules/MF-run.toml) 注明了出处。`COMP-3` 的符号在前面，依据的是打印出的运行结果（[证据](../../evidence/micro-focus.md#mf-display-signs)），所以对它会把该规则作为假定的规则列出。对 `-1.5` 这样的字面量执行 `DISPLAY` 的程序会被拒绝（报错）。要也执行它们，请说明要显示什么：

```toml
format = 1
name = "our-run"
extends = ["MF"]

[run]
display-numbers = "digits-and-sign"
display-comp-5 = "as-described"
```

到 12 级为止（`syntax = "MF:LEVEL-12"`）不加它也有通信模块；对需要通信模块的更高级别的程序，添加 `communication = "standard"`。

### Hitachi COBOL2002

`HITACHI` 和 `HITACHI64` 按 `HITACHI-run.toml` 和 `HITACHI.toml` 中的值执行程序。这些值来自使用の手引 手引編（3021-3-602-50）、言語 拡張仕様編（3021-3-605-60）以及手册所引用的标准（ISO/IEC FCD 1989:2001）。`[evidence]` 给出每个值的种类：

- `manual`：`storage.embedded-sign = "ascii"`、`storage.after-variable-table = "moves"`、`run.division-by-zero = "error"`、`run.remainder = "stored-quotient"`、`run.max-digits = 18`、`run.return-code = "s9(9)-comp-5"`、`run.binary = "bytes"`、`run.comp-5-moves = "as-others"`、`run.size-error-decimal = "cut"`、`run.size-error-binary = "cut"`、`run.size-error-bytes = "cut"`、`run.not-on-size-error-alone = "keep"`、`run.independent-segments = "as-left"`、`run.inspect = "by-position"`、`run.occurs-count = "in-range"`、`run.external-records = "same-length"`、`run.byte-order = "little-endian"`、`run.quote = "apostrophe"`、`run.screens = "not-supported"`、`run.sign-of-zero = "kept-by-move"`、`run.abbreviated-not = "before-any-but-unequal"`、`run.files.variable-contents = "not-used"`、`run.files.missing-for-update = "error"`、`run.files.too-large-length = "error"`、`run.sort.missing-files = "error"`、`run.sort.file-status = "set"`、`run.sort.return-after-end = "error"`、`run.communication = "none"`。
- `standard`：`run.invalid-zoned = "error"`、`run.whole-groups = "if-changed"`、`run.search-varying = "by-one"`、`run.set-condition = "as-value"`、`run.collating-sequence = "inherited"`、`run.fractional-position = "not-supported"`、`run.unstring = "display-and-functions"`、`run.numval-comma = "exchanged"`、`run.string-operands = "no-parts-of-target"`、`run.string-subscripts = "once"`、`run.ord-and-char = "by-sequence"`、`run.initialize-depending = "as-receiver"`、`run.renames-moves = "group"`、`run.integer-dates = "ansi"`、`run.files.external-after-cancel = "open"`、`run.sort.records = "as-released"`、`run.sort.tables = "by-sequence"`。
- `open`：`run.separate-signs-without-value = "as-others"`、`run.zoned-moves = "by-value"`、`run.length-digits = "as-needed"`、`run.performs-left = "end-when-repeated"`、`run.configuration = "none"`。
- `assumed`：`run.data-without-value = "low-values"`。没有 VALUE 的项每个字节都是 X'00'，`run` 在输出之前把这条规则说明一次。字节全为 X'00' 的数字会加上 ` (X'00' is what an item without a VALUE has here: 3021-3-602-50, p. 358, does not tell its content)`。

与其他方言不同的规则：

- `binary-byte-order = "big-endian"` 属于 IBM、Micro Focus、RM/COBOL 和 GnuCOBOL 的规则文件：`BINARY`、`COMP` 和 `COMP-4` 的最高字节在前。Hitachi COBOL2002 在 Linux 和 Windows 上最低字节在前（3021-3-602-50，第 824 页），没有哪个值表示它；对用 `-BigEndian,Bin` 编译的程序，规则文件中写 `"big-endian"`。`byte-order` 是 `COMP-5` 的字节顺序。
- `stop-with-text = "shown"` 属于其他方言：带字面量的 `STOP` 把它显示在标准输出上，并等待标准输入的一行。Hitachi COBOL2002 把字面量连同一条消息写到标准错误输出（3021-3-602-50，第 225 页），没有哪个值表示它。
- Hitachi 的 `sign-of-zero = "kept-by-move"`：`MOVE` 保留负数数字被截成零后的负号，编辑项把零当作正数，算术语句是 [URR071](../unspecified-behaviour.md#已登记的点) 这一点（3021-3-602-50，第 837 和 838 页）。`"kept"` 是 Micro Focus（HRLHLHDPF60RS005）；`"dropped"` 是 IBM、RM/COBOL 和 GnuCOBOL（GnuCOBOL 在 `USAGE DISPLAY` 项之间的 `MOVE` 由 `zoned-moves = "by-characters"` 决定；cobc 3.2 在更多情况下保留符号，实测）。同一次运行中有两种方言的程序时，以语句所在程序的规则为准。Hitachi 的 `-MinusZero` 相当于 `"dropped"`。
- `string-operands = "no-parts-of-target"`：与 `"no-parts"` 相同，但 `UNSTRING` 可以拆分数据项的一部分，如 `UNSTRING S(4:)`；`STRING` 的目标仍不能有引用修改（ISO/IEC FCD 1989:2001，第 542 和 551 页）。
- `abbreviated-not` 有三个值。`"before-any-operator"` 把 NOT 给每个运算符（RM/COBOL、GnuCOBOL）；`"before-simple-operators"` 只给 `GREATER`、`>`、`LESS`、`<`、`EQUAL` 和 `=`（IBM、Micro Focus）；`"before-any-but-unequal"` 给除 `<>` 和 `UNEQUAL TO` 外的所有运算符（Hitachi COBOL2002；3021-3-605-60，第 455、456、564 页第 4 项）。对 Hitachi，`A NOT >= C AND D` 和 `A NOT >= (B OR C)` 中 NOT 属于运算符，`A > B AND NOT <> C OR D` 中 `<>` 前的 NOT 是逻辑运算。
- `display-numbers` 没有值：`DISPLAY` 如何显示数字是 [URR070](../unspecified-behaviour.md#已登记的点) 这一点。
- `files.variable-contents = "not-used"`：文件名按原样取，在第一个空格或 X'00' 处截断（3021-3-602-50，第 124 和 129 页），不读取环境变量。
- 文件尚未支持：`run.files.assigned-name`、`run.files.length-of-record`、`run.files.rest-of-area`、`run.files.status` 和 `run.files.record-contains` 没有值，所以带文件的程序在运行前被拒绝。

仍没有值的键在程序依赖它们时按名称拒绝，并附上页面的说明：`run.arithmetic`、`run.binary-byte-order`、`run.comp-5`、`run.program-names`、`run.finding-programs`、`run.by-value`、`run.accept`、`run.floating-point`、`run.recursion`、`run.stop-with-text`、`run.pointers`、`run.objects`、`run.debug-item`、`run.debug-subjects`、`run.sort.sort-return`、`run.reports`、`run.files.external-names`、`run.external-record-names`、`run.files.line-sequential`、`run.files.length-of-record`、`run.files.write-without-advancing`、`run.files.lines-of-page`。`run.display-numbers` 是 URR070 这一点，`run.sign-of-zero` 对算术语句是 URR071 这一点。`files.write-without-advancing` 和 `files.lines-of-page` 只被 `ADVANCING`、`LINAGE` 和 `END-OF-PAGE` 需要。

### Micro Focus 的双字节环境

`dbcs-environment` 说明运行是否处于双字节环境，这由系统决定，而不是由编译器决定：Base 的 `isDBCSEnvironment` "Answer true if we are in a DBCS environment otherwise return false"（clbase14），Personal COBOL for Windows 1.1 的 base.cbl 通过 `CBL_GET_OS_INFO` 询问它，在 UNIX 上则是 `LANG` 的区域设置及其代码页（Server Express 4.0 SP2 的 cyaenv）。

- 所有方言都取 `"system"`：这时 `isDBCSEnvironment` 和 `DBCSCharacterArray` 被拒绝，消息中给出这条规则的名字。
- `dbcs-environment = false` 时，`isDBCSEnvironment` 返回 false，`DBCSCharacterArray` 仍被拒绝："It is illegal to create instances of DBCSCharacterArray in a single-byte environment"（cldbar00），而没有页面说明之后怎样。
- `true` 时它返回 true；`DBCSCharacterArray` 同样被拒绝，因为一个字符占 1 或 2 字节（cldbar0l、cldbar0i），取决于区域设置的字符集，例如日语的 Shift-JIS 或 EUC（cyswit、lhedbc01），类库的页面没有指明是哪一个，Personal COBOL 1.1 也没有 `DBCSCharacterArray` 的源代码。

Personal COBOL 1.1 的类库在双字节环境中另有做法之处，例如 cobolpicx 的 picx.cbl 和 `CharacterArray` 的 chararry.cbl 按 `dbcsEnvironmentStatus` 所做的：

- 取 `false` 时执行单字节的做法；
- 取 `true` 时拒绝；
- 取 `"system"` 时只有在读取的字节都小于 x"80" 时才执行，这样的字节在任何字符集中都是单字节，见 [cobolpicx](../dialects/compatibility/oo-micro-focus.md#micro-focus-的面向对象-cobol)。

### Solaris 上的 Micro Focus COBOL 3.2J

来自 Solaris/SPARC 的 Micro Focus COBOL 3.2（日本版为 3.2J）程序需要一个自己的规则文件：SPARC 是大端序，而内置的 `MF` 规则假定 Intel 上的 Windows。不需要新的设置，`platform` 和 `run.byte-order` 已经够用。

```toml
format = 1
name = "mf-solaris"
extends = ["MF"]
platform = "unix"

[storage]
address = 4

[run]
byte-order = "big-endian"
```

用 `--rules mf-solaris.toml` 给出，或在 `cobaltite.toml` 的 `[source]` 中写 `rules = ["mf-solaris.toml"]`，并设 `dialect = "mf"`。

- `COMP-5` 和 `POINTER` 是 "native format" 和 "32-bit quantities in native byte format"（COBOL for UNIX User Guide，3.2 的 HP MPE/iX 5.0 重印版，`user-guide-23.htm`；HRLHLHCLANU943、HRLHLHCLANU944）。有了这个文件，它们在存储中和文件记录中都是高位字节在前。`address = 4` 使地址保持 4 字节，只有 `platform = "unix"` 时是 64 位 UNIX 的 8 字节。
- `COMP`、`BINARY` 和 `COMP-X` 在任何规则下都是高位字节在前（"In COBOL, the highest order byte is always first"，Sun 版 COBOL 3.2 的 `changes.1`）。
- `platform = "unix"` 给出 UNIX 的副本扩展名和名字，区分大小写；`LINE SEQUENTIAL` 文件的行以 x"0A" 结束（BKFHFHORGSS005）；并读取 `$COBDIR/etc/cobopt` 和 `COBOPT` 的 `-C` 选项（GUID-BC811861）。无论 Cobaltite 在哪台机器上运行都是如此。
- 有了这个文件，`run.byte-order` 不再被报告为仅是假定。
- `DISPLAY` 显示 `COMP-5` 与默认规则下相同，尽管这时它的字节与 `COMP-X` 相同；不带符号的 `COMP-X` 的显示也相同。
- 测试：`crates/cobaltite-interp/tests/micro_focus_solaris.rs`；编译后的程序用 `apps/cobaltite-cli/tests/inline` 中的 `mf-solaris` 与 `cobaltite run` 对照。
- 按 `platform` 决定的行尾和 `COBOPT` 的测试：`crates/cobaltite-interp/tests/micro_focus.rs` 和 `crates/cobaltite-java/tests/micro_focus.rs` 中的 `line_ends_by_the_platform_bkfhfhorgss005` 与 `lines_without_platform_refused_bkfhfhorgss005`；`apps/cobaltite-cli/tests/compile/line-ends-{windows,unix,unset}-mf.cbl`；`crates/cobaltite-rules/src/directives.rs` 中的 `cobopt_and_cobopt_of_the_system`；以及 `crates/cobaltite-project/tests/platform_cache.rs`。

这个文件不涵盖的：

- 3.2 的级别（`syntax`）及其 NCHAR 扩展是另外的工作，见 [dialect-versions.md](../dialects/dialect-versions.md#cobol-32-和-32j)。
- 源代码的字符集 EUC-JP 或 Shift_JIS 用 `--encoding`（或 `cobaltite.toml` 的 `[source]` 中的 `encoding`）给出；3.2J 用的是哪一个，看机器上 `/cobver` 的 PTI 行。

### GnuCOBOL 的屏幕

`screens = "gnucobol"` 在 GC-run 中：屏幕按 cobc 3.2 所显示的那样，用 [tools/screens](../../../tools/screens/README.md) 在终端中测得，参见[对它所知的内容](../dialects/compatibility/screens.md#gnucobol-的屏幕)。

`GC+IBM` 和 `GC+MF` 为 `screens = "not-supported"`，因为 cobc 在 `-std=ibm` 和 `-std=mf` 下显示的内容不同，而这些没有研究过。

### 规则的局限

- 只有当程序所依赖的所有规则都已知时，程序才会被执行，消息会指出缺少哪些规则。对其中 12 条规则，会查明程序是否依赖于它，参见 `Run::for_programs`。所有程序都依赖于其他规则。
- 我们只把 `GC-run` 作为整体与编译器做过比较。规则的其他组合也是可能的，但有些可能从未被试过。
- 这些规则是我们所知的 IBM 和 GnuCOBOL 之间的差异。另一个编译器可能在某处有所不同，而那里还没有规则。`files.status` 仍是几条合而为一，因为带键文件的状态码只针对这两者查明过。

## 探明规则

大多数用户也说不出他们的编译器如何存储 `S9(4) COMP`。因此我们应当给他们一些程序去编译和执行，以及一个根据输出生成规则文件的命令。有三类：

| 要探明的 | 方法 |
| --- | --- |
| 大小、偏移量 | 一个程序，把它们打印出来 |
| 运行时的行为 | 若干小程序，因为有些可能以错误结束 |
| 什么被接受 | 每个问题一个程序，因为每个都可能编译失败 |

它们必须使用普通的 COBOL 85 和固定格式，其输出必须能经受 EBCDIC。GnuCOBOL 是检验标准：用它生成的文件必须与内置文件相同。

**请先查看你的编译器的许可证**：它是否允许这样做，以及结果是否可以公开。我们只用 GnuCOBOL 执行这些程序，也用其 `-std=ibm` 和 `-std=mf`。对于 IBM、Micro Focus、Fujitsu 和 Hitachi 的编译器，我们[不这样做](../dialects/compatibility/README.md#不做比较的编译器)，这些编译器的内置规则只来自文档。

第一类**已完成**，涵盖大多数编译器都有的用法的大小和对齐。第二类也已完成，涵盖 `run`、`run.files` 和 `run.sort` 中的大部分规则（不包括手工测量的 `remainder`、`by-value`、`communication`、`pointers`、`environment`、`integer-dates`、`quote`、`objects`、`recursion`、`finding-programs`、`performs-left`、`dbcs-environment`、`files.line-sequential`、同样手工测量的 `files.variable-contents`、用 cobc 3.2 手工测量的四条长度错误规则 `size-error-decimal`、`size-error-binary`、`size-error-bytes` 和 `not-on-size-error-alone`，以及 `zoned-moves` 和 `renames-moves`（见 GC-run.toml），以及 Micro Focus 的四条 `comp-5`、`comp-5-moves`、`screens` 和 `configuration`，用 cobc 3.2 手工测量的 `binary-byte-order` 和 `stop-with-text`，`sign-of-zero`，还有其语句另行测量的 `json-and-xml`；`pointers` 来自 IBM 的手册和运行 cobc 3.2 的结果）；第三类也已完成，涵盖移动和比较：

```
cobaltite probe -o programs                 writes PROBE01.cbl and so on
cobaltite probe out.txt --dialect GC -o our.toml
```

在这两步之间，用你的编译器编译并执行每个程序，把它们显示的所有内容放入 `out.txt`。生成的文件对所有测得的内容都以 `measured` 作为证据，即使与其所扩展的文件相同也是如此。无法编译的程序使用了该编译器没有的东西，或者并非在所有大小下都有；规则文件会说明哪些没有测得。这些规则于是与其所扩展的文件中的相同，因此请检查它们。组项上的 `SYNCHRONIZED`、`placing`、`bit`、带 `SYNCHRONIZED` 的 `COMP-X` 以及 `usage` 的规则不会被测量。

名称不是 `PROBE` 的程序用于什么被接受。它们涵盖适用于所有编译器的规则所未确定的那些对。这样的程序会显示它已被接受。**如果它无法编译，请将 `RULE MV0603 refused` 放入 `out.txt`**，带上其名称，因为对于一个没有试运行的程序，只有你能判断这一点。

从 `PROBE13` 起的程序用于 `run`，每个对应一条规则：

- **有些可能以错误结束**，例如除以零的那个。那也是一个结果，因此请保留它在此之前显示的内容。
- 如果编译器的做法不是我们所知的任何一种，该规则在文件中为 `"unknown"`，`cobaltite run` 会拒绝执行依赖于它的程序。
- 用于 `debug-item` 的 `PROBE56` 在执行时需要打开调试开关：GnuCOBOL 为 `COB_SET_DEBUG=1`，IBM 为运行时选项 `DEBUG`。否则它显示 `NOT MEASURED`。
- `PROBE59` 用于 `storage` 中的 `after-variable-table`，在带 `OCCURS DEPENDING ON` 的表之后不能有任何东西的编译器上无法编译。此时该规则不会被测得。
- 用于 `debug-subjects` 的 `PROBE58`，在 `USE FOR DEBUGGING` 只适用于过程的编译器上无法编译。此时请将 `RULE run.debug-subjects procedures` 放入 `out.txt`。
- 对于 `max-digits`，只尝试 18、31 和 38。
- 用于 `accept` 的 `PROBE32` 读取一行输入，该输入必须是 `5`。
- `PROBE33` 至 `PROBE44` 用于 `run.files` 以及带文件的 `SORT`。它们会生成所需的文件 `PROBEF1`、`PROBEF2` 和 `PROBEX1`，因此请在空文件夹中执行它们。`PROBENO` 必须不存在。在必须在程序之外为文件指定名称的地方（例如 z/OS），除 `PROBENO` 外都需要这样做。`PROBEX1` 是索引文件，带有一个备用键。`PROBE50` 也会生成 `PROBEX1`，并指定 `PROBEX2`，但不打开它。
- `PROBE61` 用于 `files.missing-for-update`，以 `I-O` 打开 `PROBEN2`，以 `EXTEND` 打开 `PROBEN3`，这两个文件必须不存在，因此在 z/OS 上不需要为它们分配名称。在文件被当作 `OPTIONAL` 的地方，它会创建这两个文件。
- `PROBE64` 用于 `files.into-with-varying`，会创建 `PROBEN4`。
- 无法打开其文件的程序会显示 `NOT MEASURED` 和 `FILE STATUS`，该规则于是属于没有测得的规则。在 z/OS 上，`files.length-of-record` 和 `files.write-without-advancing` 预计会这样：它们的程序把文件再按一个字节的记录读一遍，这只在文件就是字节的地方才行得通。
- `files.status` 由三种情况得出，尽管它决定的情况更多：写入和读取时的备用键重复，以及对不存在的记录执行 `REWRITE`。记录过大或文件缺失的状态码没有尝试。`files.external-after-cancel` 尝试的是 `CANCEL`，而不是 `INITIAL` 程序的结束。

这些都没有用 GnuCOBOL 以外的编译器试过，因此 IBM 的内置文件中关于 `run` 的内容仍然来自其手册。

使用 cobc 3.2 时，根据 `-std=default`、`ibm` 和 `mf` 的输出生成的文件与内置规则一致，无论它们扩展的是哪些规则。这还发现了两条缺失的规则：使用 `-std=ibm` 时没有 `VALUE` 的数据为 `LOW-VALUES`，而使用 `-std=mf` 时全为空格，`COMP` 和索引也是如此。后来又发现了第三条：使用 `-std=ibm` 时，`ASSIGN` 中的名称从不是数据项的名称，并且只有最后一个连字符之后的部分起作用。`cobaltite run` 也能用 `IBM` 和 `GC` 的规则探明它自己的规则。带 `COMP-5` 或 `COMP-X` 的 `PIC X` 只尝试了最多 8 个字符。

## 决定

前两项决定了其余一切。

1. **什么是方言**？提议：每个文件一个环境，选项作为用来扩展的片段。
2. **在已有的算法之间进行选择就够了吗**？提议：是的，我们接受新算法需要 Rust。
3. **用 `.kg` 中的标记表示读取和写入**，而不是用规则文件中的路径？提议：是的。已为用户添加的内容实现。
4. **文法如何扩展**？用单独的文件，其中 `def` 替换规则，`extend def` 向规则添加内容。已实现；写法仍可能改变。
5. **证据**：是否值得有，`assumed` 规则是否使结果不确定？已决定：两者皆是。已实现。
6. 缺少规则时**哪些功能拒绝工作**？提议：[上面](#缺少规则时)的表格。
7. **兼容性**：文件的格式是否有版本号？已决定：是的。已实现：`format = 1`，且是必需的。

## 工作顺序

每一步即使没有下一步也有用：

1. 存储规则。**已完成**，包括 `names.assign-to-items`、`types.compute-addresses`、`calls.numeric-literals`，以及探明它们的程序。
2. 运行时规则，以及也用于探明这些规则的程序。**已完成**。
3. 什么可以移动和比较。**已完成**。
4. 扩展文法和标记（**已完成**），然后是内置语句的标记，只有当 Rust 中的表格碍事时才值得做。
