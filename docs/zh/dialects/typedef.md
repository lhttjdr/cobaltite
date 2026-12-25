# TYPEDEF 和 SAME AS

本文是英文版 [`docs/dialects/typedef.md`](../../dialects/typedef.md) 的翻译，以英文版为准；译自提交 `8a53b731`。

`TYPEDEF`、`TYPE` 和 `SAME AS` 如何让一个数据项得到另一个数据项的副本。

相关：[gnucobol-layout](gnucobol-layout.md) · [semantic-rules](../execution/semantic-rules.md) · [文档目录](../README.md#文档目录)

带 `TYPE name`、`USAGE name` 或 `SAME AS name` 的数据项得到另一个数据项中全部内容的副本。[build.rs](../../../crates/cobaltite-semantics/src/build.rs) 中的 `typed` 和 `copy` 生成这些副本，因此其后的一切（名字、布局、类型、数据的使用）看到的都是普通的数据项。

## 规则

用 cobc 3.2（`-std=default`）测得。其他编译器没有试过。

- 类型必须在使用之前描述。它在同一程序中查找，如果是 `GLOBAL`，也在外层程序中查找。
- 语句中可以指定类型本身，但不能指定其中的内容：类型 `S` 中的 `A` 代表副本。该类型只有一个数据项时，`A` 就够了；有两个时它有歧义，需要 `A OF X`。`A OF S` 永远没有定义。
- 类型中的条件名、索引和 `REDEFINES` 也被复制。66 级也是如此，尽管 cobc 在类型中拒绝它。
- 数据项从类型继承 `PICTURE`、`USAGE`、`SIGN`、`SYNCHRONIZED`、`JUSTIFIED`、`VALUE` 和 `EXTERNAL`。
- 数据项外层组项的 `USAGE` 不起作用。如果类型是基本项，`SIGN` 起作用，但对作为组项的类型中的数据项不起作用。
- 对类型中某个名字的 `DEPENDING ON`，在该类型只有一个数据项时有效。有多个时，cobc 说该名字有歧义，`cobaltite run` 拒绝（报错）该程序。类型外的名字总是可以的，表的键也是如此。
- 在单独的 `A` 有歧义的地方需要 `SAME AS A OF B`。
- 被拒绝（报错）并由 `cobaltite check` 报告的：与这些子句之一并列的 `PICTURE`、`USAGE`、`SIGN`、`SYNCHRONIZED`、`JUSTIFIED` 和 `BLANK WHEN ZERO`，类型本身有 `VALUE` 时的 `VALUE`，以及这种数据项之下的条目。`OCCURS`、`REDEFINES`、`GLOBAL` 和 `EXTERNAL` 是允许的，只有类型中的某个数据项有 `VALUE` 时，`VALUE` 也是允许的。在规则不是 GnuCOBOL 的规则时（规则文件中的 `types.add-to-types`），这些报告是不确定的。
- 不报告的：cobc 还会拒绝紧跟在这种数据项之后的 66 级或 88 级，给出关于缺少 `PICTURE` 的消息。

## Micro Focus

带类型名的 `TYPEDEF` 和 `USAGE` 与 Visual COBOL 11.0 手册所写的一致（HRLHLHPDF40P、HRLHLHPDF40Q）。Object COBOL 4.1、Net Express 3.0 至 4.0 和 Server Express 2.0 的语言参考手册 8.1.1.22 与 8.1.1.23 有相同的规则（英文）。不支持 `SAME AS`（GUID-68FB85DA），文法中也没有给 Micro Focus 提供它。这些规则是 `MF.toml` 中的 `types.micro-focus`，以及 `cobaltite-semantics` 的 `build.rs`、`layout.rs` 和 `resolve.rs`。

- `TYPEDEF` 只用于有名字的 01 级或 77 级数据项，不能与 `DYNAMIC LENGTH`、`EXTERNAL`、`GLOBAL`、`OCCURS` 或 `REDEFINES` 同时给出。较旧的手册还排除了 `SYNCHRONIZED` 和 `VALUE`；Visual COBOL 11.0 则允许带 `TYPEDEF` 的数据项有 `VALUE`。
- 虽然语法规则只允许 01 级（HRLHLHPDF40P），77 级也被接受：调用原型的示例把 C 的基本类型声明为“将所有 C 基本数据类型映射到 COBOL typedef 的 77 级项”（HRLHLHEXAM02 和 HRLHLHEXAM01 的 `sample.cpy`），h2cpy 也生成 77 级的 typedef，且没有任何 COBCH 消息把 `TYPEDEF` 与级别联系起来（PM 裁定，T0550；检索记录见[证据](../evidence/README.md#mf-typedef-level-77)；测试 `micro_focus_typedef_at_level_77_hrlhlhexam02` 和 `typedef_at_level_77_hrlhlhexam02`）。02 至 49 级被拒绝。该类型保持为基本项：其后的 02 至 49 级项与任何 77 级项之后一样被拒绝（`check.data.no-level-01`）。
- `VALUE` 不用于类型中的数据项，条件名（88）除外。说明如何不用 `SAME AS` 的那一页（GUID-68FB85DA）有一个在类型的数据项中用 `VALUE` 的例子，而每个版本的语法规则都排除这种写法；这里按语法规则处理。
- 带 `USAGE` 和类型名的数据项不能有 `BLANK WHEN ZERO`、`JUSTIFIED`、`PICTURE`、`SIGN`、`SYNCHRONIZED` 或 `VALUE`，同一层次结构中更高层也不能有显式的 `USAGE` 子句，也不能有从属数据项：层号比它高的一个都不行，78 除外，所以 66 和 88 也算在内。
- 类型必须在使用之前定义，在同一个源文件中：在同一个程序中，或在它之前的任何程序中。调用原型（`PROGRAM-ID` 段中有 `EXTERNAL` 的程序）中的 `TYPEDEF` 可以在编译组中其后的任何源程序行里使用（HRLHLHPDF40P），编译组就是交给编译器的源文件（HRLHLHPDF101）。如果有多个同名的类型，该数据项会被拒绝。
- 调用原型中的数据项可以不写数据部和节的头部，其 `ENTRY` 语句也可以不写过程部的头部，调用原型的示例就是这样写的（英文 2.1 和 3.0 至 11.0 的 HRLHLHEXAM02、日文 2.1 至 2.3 Update 2 的 HRLHLHEXAM01、Server Express 4.0 SP2 和 5.1 WrapPack 2 的 lhexam02、COBOL 3.2 的 Language Reference - Additional Topics（1994 年）中的 `sample.cpy`；`micro_focus_call_prototype_without_headers_hrlhlhexam02`；T0505）。其 `ENTRY` 语句和过程部头部的 `USING`、`RETURNING` 中的名字在这里是类型，与该示例相同（`types_as_parameters_of_a_call_prototype_hrlhlhexam02`）。
- 类型本身不是数据项：它没有存储，语句也不能指名它。类型中的内容只在类型被使用的地方才有名字，并且在那里被限定。
- 该类型的数据项具有类型所具有的内容：“完全相同的结构”，就好象从属于类型的一切都写在了该数据项之下（HRLHLHEXAM0G）。
- 带类型名的 `TYPE` 会被拒绝：Micro Focus 在托管 COBOL 中用 `TYPE` 表示 .NET 或 JVM 的类型，用 `USAGE` 表示 `TYPEDEF` 的类型。`USAGE` 这个词可以省略：`05 B STRUCT-1.`
- 类型中的 `OCCURS DEPENDING ON` 指名该类型中的某个数据项时：类型中的内容如同写在该类型的每个数据项之下，而类型本身不是数据项，所以只有一个数据项属于该类型时，该名字代表副本中的数据项；有多个时该名字有歧义，是错误（HRLHLHPDF40Q 中的 USAGE typedef-name-1；Net Express 5.0、Server Express 2.2 和 4.0 中 `TYPEDEF` 和 `USAGE` 的页面没有更多说明）。cobc 也是这样做的。

## 在模型中

- `DataItem::type_of`：类型，或与之相同的数据项。
- `DataItem::copy_of`：对这种数据项中的内容，给出其书写位置。副本与原件共享语法节点，所以节点无法说明指的是哪个数据项。
- `DataItem::value_clause`：请使用它，而不要在 `node` 下查找该子句，因为子句可能属于类型。
- `Program::is_in_type`：数据项是否只是类型描述的一部分。
- 对于类型中的 `OCCURS DEPENDING ON`，子句中的引用代表类型中的数据项，而不是副本中的数据项。

在桌面应用程序中，类型中的名字显示其所有副本的使用之处，每个副本显示其在自己记录中的位置（[types.rs](../../../crates/cobaltite-api/src/types.rs) 中的 `copy_of` 和 `definition`）。

## 如何检查

- 测试：[typedef.rs](../../../crates/cobaltite-semantics/tests/typedef.rs)。
- 打印每个数据项地址和长度的程序，针对 15 个类型、最多 3 处位置，用 cobc 编译：偏移和长度与 `cobaltite layout` 相同。
- GnuCOBOL 自己的测试套件中使用类型的程序：不再有任何类型名被报告为未定义。
