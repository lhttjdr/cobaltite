# TYPEDEF 和 SAME AS

本文是英文版 [`docs/typedef.md`](../typedef.md) 的翻译，以英文版为准；译自提交 `50744e7`。

带 `TYPE name`、`USAGE name` 或 `SAME AS name` 的数据项得到另一个数据项中全部内容的副本。 [build.rs](../../crates/cobaltite-semantics/src/build.rs) 中的 `typed` 和 `copy` 生成这些副本，因此其后的一切（名字、布局、类型、数据的使用）看到的都是普通的数据项。

## 规则

用 cobc 3.2（`-std=default`）测得。其他编译器没有试过。

- 类型必须在使用之前描述。它在同一程序中查找，如果是 `GLOBAL`，也在外层程序中查找。
- 语句中可以指定类型本身，但不能指定其中的内容：类型 `S` 中的 `A` 代表副本。该类型只有一个数据项时， `A` 就够了；有两个时它有歧义，需要 `A OF X`。`A OF S` 永远没有定义。
- 类型中的条件名、索引和 `REDEFINES` 也被复制。66 级也是如此，尽管 cobc 在类型中拒绝它。
- 数据项从类型继承 `PICTURE`、`USAGE`、`SIGN`、`SYNCHRONIZED`、`JUSTIFIED`、`VALUE` 和 `EXTERNAL`。
- 数据项外层组项的 `USAGE` 不起作用。如果类型是基本项，`SIGN` 起作用，但对作为组项的类型中的数据项不起作用。
- 对类型中某个名字的 `DEPENDING ON`，在该类型只有一个数据项时有效。有多个时，cobc 说该名字有歧义， `cobaltite run` 拒绝（报错）该程序。类型外的名字总是可以的，表的键也是如此。
- 在单独的 `A` 有歧义的地方需要 `SAME AS A OF B`。
- 被拒绝（报错）并由 `cobaltite check` 报告的：与这些子句之一并列的 `PICTURE`、`USAGE`、`SIGN`、 `SYNCHRONIZED`、`JUSTIFIED` 和 `BLANK WHEN ZERO`，类型本身有 `VALUE` 时的 `VALUE`，以及这种数据项之下的条目。 `OCCURS`、`REDEFINES`、`GLOBAL` 和 `EXTERNAL` 是允许的，只有类型中的某个数据项有 `VALUE` 时，`VALUE` 也是允许的。在规则不是 GnuCOBOL 的规则时（规则文件中的 `types.add-to-types`），这些报告是不确定的。
- 不报告的：cobc 还会拒绝紧跟在这种数据项之后的 66 级或 88 级，给出关于缺少 `PICTURE` 的消息。

## 在模型中

- `DataItem::type_of`：类型，或与之相同的数据项。
- `DataItem::copy_of`：对这种数据项中的内容，给出其书写位置。副本与原件共享语法节点，所以节点无法说明指的是哪个数据项。
- `DataItem::value_clause`：请使用它，而不要在 `node` 下查找该子句，因为子句可能属于类型。
- `Program::is_in_type`：数据项是否只是类型描述的一部分。
- 对于类型中的 `OCCURS DEPENDING ON`，子句中的引用代表类型中的数据项，而不是副本中的数据项。

在桌面应用程序中，类型中的名字显示其所有副本的使用之处，每个副本显示其在自己记录中的位置（[types.rs](../../crates/cobaltite-api/src/types.rs) 中的 `copy_of` 和 `definition`）。

## 如何检查

- 测试：[typedef.rs](../../crates/cobaltite-semantics/tests/typedef.rs)。
- 打印每个数据项地址和长度的程序，针对 15 个类型、最多 3 处位置，用 cobc 编译：偏移和长度与 `cobaltite layout` 相同。
- GnuCOBOL 自己的测试套件中使用类型的程序：不再有任何类型名被报告为未定义。
