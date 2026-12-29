# 对含 `OCCURS DEPENDING ON` 的组项执行 `INITIALIZE` 时结果不同

程序在 `INITIALIZE` 之后得到的结果与旧版 Cobaltite 不同，或者现在被拒绝时，应了解的内容。

相关：[方言的版本](versions.md) · [手册未确定的行为](../unspecified-behaviour.md) · [规则文件](rule-files.md) · [全部文档](../README.md)

**对含 `OCCURS DEPENDING ON` 的组项执行 `INITIALIZE` 时，设置多少次出现、是否允许，取决于方言及其版本。** 旧版 Cobaltite 总是设置到当前次数为止，并且在每种方言下都会执行。

## 哪些程序受影响

`INITIALIZE` 后面的项或其下属项带有 `OCCURS DEPENDING ON`：

| 方言 | 没有 `ODOSLIDE` | 有 `ODOSLIDE` | 依据 |
| --- | --- | --- | --- |
| 不带版本的 `MF`，以及 7.0 及以后 | 设置所有可能的出现次数 | 拒绝 | HRLHLHPDF90B |
| Micro Focus，从 Net Express 4.0 和 Server Express 4.0 SP1 到 6.0 | 与对该组项执行 `MOVE` 时相同，设置到当前次数为止 | 拒绝，除非接受 `URR059` | HRLHLHPDF90B、lrpdf9 |
| Micro Focus，到 Net Express 3.1 和 Server Express 2.2 为止 | 拒绝 | 拒绝 | lrpdf9 |
| `IBM` | 对组项拒绝；允许单个出现，例如 `amount(2)` | – | Enterprise COBOL 6.4 Language Reference，第 351 页 |
| `ISO:1985` | 拒绝 | – | X3.23-1985，VI-91 |

- 所有其他方言的行为不变。
- 如果 `DEPENDING ON` 后面的项在组项之内，则在允许执行的方言下都设置所有出现次数，与以前相同。
- 出现次数必须是 `OCCURS` 允许的值，设置所有出现时也是如此：[允许哪些值](occurs-count.md)。
- 从 Net Express 4.0 到 6.0，页面上有一条规则禁止这样的项，另一条规则说明设置多少次出现。Cobaltite 按第二条执行；编译器可能拒绝该程序。

## 示例

这个程序执行 `INITIALIZE` 时只使用五个出现中的两个，然后显示全部五个：

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 amounts.
          03 amount     pic 9 occurs 1 to 5 depending on used.
       procedure division.
           move "12345" to amounts.
           move 2 to used.
           initialize amounts.
           move 5 to used.
           display amounts.
           goback.
```

| 方言 | 显示 |
| --- | --- |
| `MF`、`MF:VC-11.0` | `00000` |
| `MF:VC-2.3-U2`，以及旧版 Cobaltite 的 `MF` | `00345` |

`345` 是 Cobaltite 留下的内容，手册并不保证：次数减小后，超出次数的那些出现的内容无法预测（HRLHLHPDF40F）。

下列情况在运行前被拒绝：

| 方言 | 消息 |
| --- | --- |
| 程序前有 `$SET ODOSLIDE` 的 `MF` | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON, with ODOSLIDE (HRLHLHPDF90B)` |
| `MF:NE-3.1` 和 `--rules MF` | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON (ANSI X3.23-1985, VI-91, syntax rule 4, and lrpdf9 of Micro Focus)` |
| `IBM` | `INITIALIZE cannot be used for AMOUNTS, a group with an OCCURS DEPENDING ON (Enterprise COBOL, INITIALIZE statement: a variable-length item)` |
| `ISO:1985` | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON (ANSI X3.23-1985, VI-91, syntax rule 4, and lrpdf9 of Micro Focus)` |

## 怎么办

- 逐个设置：`perform varying i from 1 by 1 until i > used`，在其中写 `move 0 to amount(i)`。没有方言拒绝这种写法。在 Cobaltite 中，超出次数的内容保持不变；请不要依赖编译器也这样。
- 如果要清除所有出现，请在循环之前把次数设为最大值。
- 如果您的编译器早于 7.0，请写明版本，例如 `--dialect MF:VC-2.3-U2`，或在 `cobaltite.toml` 中用 `dialect` 指定。
- 使用 `ODOSLIDE` 且版本为 Net Express 4.0 到 6.0 时，`--unspecified URR059=unguaranteed` 会接受它并给出警告：设置到当前次数为止。
- 如果不改程序而要得到旧的结果，请用 `--rules`，或在 `cobaltite.toml` 中用 `rules` 指定一个规则文件。对 `IBM` 和 `ISO:1985`，请在 `extends` 后写 `IBM` 或 `ISO1985`。有 `ODOSLIDE` 时还需要 `--unspecified URR059=unguaranteed`。

`initialize.toml`：

```toml
format = 1
name = "INITIALIZE as before"
extends = ["MF"]

[run]
initialize-depending = "as-receiver"
```
