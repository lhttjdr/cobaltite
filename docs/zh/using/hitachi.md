# 运行 Hitachi COBOL2002 的程序

`run`、`compile` 和 `java` 如何处理 `--dialect HITACHI` 和 `HITACHI64` 的程序。

相关：[文件中的规则](../execution/semantic-rules.md) · [自己的规则文件](rule-files.md) · [兼容性](../dialects/compatibility/README.md) · [全部文档](../README.md)

**这些程序目前还不能执行。** `run`、`compile` 和 `java` 在运行任何内容之前就拒绝它们，消息是 `it is not known how HITACHI executes programs` 或 `it is not known how HITACHI64 executes programs`。任何指令或接受任何一点都不能改变这一点，只有给出全部缺少的规则的[自己的规则文件](rule-files.md)可以。`check`、`lint`、`format`、`layout` 和 `analyze` 可以读取它们。
