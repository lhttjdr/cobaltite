# 运行 Hitachi COBOL2002 的程序

`run`、`compile` 和 `java` 如何处理 `--dialect HITACHI` 和 `HITACHI64` 的程序。

相关：[文件中的规则](../execution/semantic-rules.md) · [自己的规则文件](rule-files.md) · [兼容性](../dialects/compatibility/README.md) · [全部文档](../README.md)

**这些程序目前还不能执行。** `run`、`compile` 和 `java` 在运行任何内容之前就拒绝它们，消息是 `it is not known how HITACHI executes programs`。`check`、`lint`、`format`、`layout` 和 `graph` 可以读取它们。
