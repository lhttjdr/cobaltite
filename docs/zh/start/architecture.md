# 架构

本页说明 Cobaltite 的构成：整个系统的分层，以及源码经过的各个阶段。

相关：[README](../../../README.zh.md#架构) · [研发与交付系统](delivery.md) · [input](../using/input/README.md) · [graph-export](../ai/graph-export/README.md) · [java](../translation/java.md) · [native](../translation/native.md) · [文档目录](../README.md#文档目录)

## 分层

![全体架构图](../../start/architecture.svg)

整个系统分为六层，从前端一直到代替中间件和数据库的替身。README 的[架构](../../../README.zh.md#架构)一节有说明。

## 处理流水线

![Cobaltite 处理流水线](../../start/pipeline.svg)

源码自上而下经过一条阶段链；每个阶段从左侧取得输入，向右侧给出输出。

- **行与指令**（`cobaltite-cobol`）：源码格式、`$SET` 和 `>>` 等编译器指令、条件编译、程序区和注释。
- **COPY 与 REPLACE**（`cobaltite-parser` 的预处理）：从副本路径和内置副本取得 `COPY` 与 `EXEC SQL INCLUDE`，处理续行，然后是 `REPLACING` 和 `REPLACE`。顺序与 `crates/cobaltite-parser/src/tokens.rs` 中 `cobol_tokens` 的一致。
- **解析器**：使用 COBOL、SQL 和 CICS 的 `.kg` 文法的孤岛解析器。文法不认识的部分会被跳过并报告。
- **语义模型**（`cobaltite-semantics`），结合编译器规则：记录布局、名称、控制流、数据使用和调用。无法确定的内容会被省略或标为不确定，绝不猜测。
- **中间表示**（`cobaltite-ir`）：全有或全无。不支持的内容就是错误，程序不会被执行。
- **后端**：解释器、本机编译器（LLVM，[native.md](../translation/native.md)）以及 Java 翻译（[java.md](../translation/java.md)）；Java 翻译的结构取自语法树，含义取自中间表示。三者都使用[输入描述](../using/input/README.md)：解释器用 `--input`，编译后的程序和 Java 用环境变量 `COBALTITE_INPUT`。

沿途的输出：

- [格式化器](../using/formatter.md)，它不做预处理，只解析文件本身；
- `check` 和 [lint](../using/lint.md)，为工具和智能体提供 [JSON](../using/json.md)；
- `analyze` 的 [CFG 与 DFD 导出](../ai/graph-export/README.md)，按单元增量更新。

开发和交付 Cobaltite 所用的机器与服务见[研发与交付系统](delivery.md)一页。
