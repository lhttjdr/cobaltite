# AOV 和 AOE（2026-12-29 04:54）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** MF 文件声明部分与写入（5.7 h） → MF 被拒绝的文件写法（7 h），共 **12.7 h**。
- 未完成 103 个，剩余估计 184.2 h；有先后关系的 68 个，独立的 35 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0894](tasks/T0894-audit-files.md) | 补查：文件 | 待合并 | 0 h | 0 h | 0 h | 0 h | 0 h | **0** |  |
| [T0920](tasks/T0920-java-files-wrong-results.md) | Java 文件读写错误结果 | 待合并 | 0 h | 0 h | 0 h | 0 h | 0 h | **0** | T0894 |
| [T0921](tasks/T0921-mf-files-use-advancing-open.md) | MF 文件声明部分与写入 | 进行中 | 5.7 h | 0 h | 5.7 h | 0 h | 5.7 h | **0** | T0894, T0920 |
| [T0922](tasks/T0922-mf-files-refused-forms.md) | MF 被拒绝的文件写法 | 未开始 | 7 h | 5.7 h | 12.7 h | 5.7 h | 12.7 h | **0** | T0894, T0919, T0921 |
| [T0859](tasks/T0859-mf-shared-input-misses-other-run.md) | 索引文件第二个 SELECT | 待合并 | 0 h | 0 h | 0 h | 0.7 h | 0.7 h | 0.7 h |  |
| [T0875](tasks/T0875-flaky-two-files-one-path.md) | 偶尔失败的 Java 测试 | 待合并 | 0 h | 0 h | 0 h | 0.7 h | 0.7 h | 0.7 h | T0859 |
| [T0919](tasks/T0919-mf-keys-of-indexed-file.md) | MF 索引文件键不一致时应报 39 | 未开始 | 5 h | 0 h | 5 h | 0.7 h | 5.7 h | 0.7 h | T0894, T0859, T0875 |
| [T0913](tasks/T0913-procobol-bind-forms.md) | Pro*COBOL 变量写法 | 未开始 | 5 h | 6.4 h | 11.4 h | 7.7 h | 12.7 h | 1.3 h | T0870, T0912 |
| [T0912](tasks/T0912-procobol-host-values.md) | Pro*COBOL 变量取值与转换 | 未开始 | 6 h | 0.4 h | 6.4 h | 1.7 h | 7.7 h | 1.3 h | T0870, T0911 |
| [T0870](tasks/T0870-audit-procobol-host-variables.md) | 补查：宿主变量 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 1.3 h | 1.4 h | 1.3 h |  |
| [T0911](tasks/T0911-procobol-sqlca-row-errors.md) | Pro*COBOL 状态区与行内错误 | 进行中 | 0.3 h | 0.1 h | 0.4 h | 1.4 h | 1.7 h | 1.3 h | T0870 |
| [T0871](tasks/T0871-audit-dataflow.md) | 补查：数据流 | 审查或修改 | 0 h | 0 h | 0 h | 1.7 h | 1.7 h | 1.7 h |  |
| [T0878](tasks/T0878-graph-files-and-perform.md) | 数据流：文件、PERFORM | 待合并 | 0 h | 0 h | 0 h | 1.7 h | 1.7 h | 1.7 h | T0871 |
| [T0879](tasks/T0879-graph-sql-and-calls.md) | 数据流：Pro*COBOL、跨程序 | 进行中 | 4 h | 0 h | 4 h | 1.7 h | 5.7 h | 1.7 h | T0878 |
| [T0880](tasks/T0880-graph-places-and-index-names.md) | 数据流：重叠、INITIALIZE | 未开始 | 4 h | 4 h | 8 h | 5.7 h | 9.7 h | 1.7 h | T0878, T0879（排队） |
| [T0881](tasks/T0881-graph-cics-and-reports.md) | 数据流：CICS、报表 | 未开始 | 3 h | 8 h | 11 h | 9.7 h | 12.7 h | 1.7 h | T0878, T0880（排队） |
| [T0947](tasks/T0947-mf-file-status-more.md) | MF 文件状态遗留 | 未开始 | 4 h | 5.7 h | 9.7 h | 8.7 h | 12.7 h | 3 h | T0920, T0921 |
| [T0887](tasks/T0887-three-ways-compared.md) | 三种方式自动对比 | 进行中 | 0.3 h | 0 h | 0.3 h | 4.4 h | 4.7 h | 4.4 h |  |
| [T0942](tasks/T0942-java-other-values.md) | Java 结果不同 | 未开始 | 8 h | 0.3 h | 8.3 h | 4.7 h | 12.7 h | 4.4 h | T0887 |
| [T0717](tasks/T0717-docs-conclusions-only.md) | 文档只写结论 | 未开始 | 3 h | 0 h | 3 h | 4.7 h | 7.7 h | 4.7 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | 未开始 | 5 h | 3 h | 8 h | 7.7 h | 12.7 h | 4.7 h | T0717, T0718, T0873 |
| [T0718](tasks/T0718-docs-evidence-inventory-ids.md) | 证据记录精简 | 未开始 | 2 h | 0 h | 2 h | 5.7 h | 7.7 h | 5.7 h |  |
| [T0940](tasks/T0940-compiled-defects-of-t0887.md) | 编译版与运行不一致 6 项 | 未开始 | 6 h | 0.3 h | 6.3 h | 6.7 h | 12.7 h | 6.5 h | T0887 |
| [T0899](tasks/T0899-audit-control-flow.md) | 补查：控制流程 | 进行中 | 0 h | 0 h | 0 h | 7.5 h | 7.5 h | 7.5 h |  |
| [T0927](tasks/T0927-mf-control-flow-wrong-results.md) | MF 控制流错误结果 | 进行中 | 0.3 h | 0 h | 0.3 h | 7.5 h | 7.7 h | 7.5 h | T0899 |
| [T0928](tasks/T0928-mf-class-conditions-refused.md) | MF 被拒绝的条件写法 | 未开始 | 5 h | 0.3 h | 5.3 h | 7.7 h | 12.7 h | 7.5 h | T0927, T0915 |
| [T0941](tasks/T0941-java-start-and-checks.md) | Java 该拒绝而没拒绝 | 未开始 | 5 h | 0.3 h | 5.3 h | 7.7 h | 12.7 h | 7.5 h | T0887 |
| [T0951](tasks/T0951-examples-procobol.md) | Pro*COBOL 未定点对照示例 | 进行中 | 1.2 h | 0 h | 1.2 h | 7.5 h | 8.7 h | 7.5 h |  |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 未开始 | 4 h | 1.2 h | 5.2 h | 8.7 h | 12.7 h | 7.5 h | T0951, T0911 |
| [T0873](tasks/T0873-design-archive.md) | 设计存档 | 待合并 | 0 h | 0 h | 0 h | 7.7 h | 7.7 h | 7.7 h |  |
| [T0891](tasks/T0891-audit-move-arithmetic.md) | 补查：MOVE 和算术 | 待合并 | 0 h | 0 h | 0 h | 7.7 h | 7.7 h | 7.7 h |  |
| [T0915](tasks/T0915-mf-numeric-wrong-results.md) | MF 数值错误结果和比较 | 待合并 | 0 h | 0 h | 0 h | 7.7 h | 7.7 h | 7.7 h | T0891 |
| [T0897](tasks/T0897-audit-procobol-statements.md) | 补查：Pro*COBOL 语句 | 待合并 | 0 h | 0 h | 0 h | 7.9 h | 7.9 h | 7.9 h |  |
| [T0933](tasks/T0933-procobol-statements-wrong-results.md) | Pro*COBOL 语句静默错误 | 进行中 | 2.8 h | 0 h | 2.8 h | 7.9 h | 10.7 h | 7.9 h | T0897 |
| [T0954](tasks/T0954-open-of-prepared-dml.md) | OPEN 动态 INSERT 等被拒绝 | 未开始 | 2 h | 2.8 h | 4.9 h | 10.7 h | 12.7 h | 7.9 h | T0933 |
| [T0888](tasks/T0888-data-flow-against-the-run.md) | 数据流和实际运行对照 | 进行中 | 0 h | 0 h | 0 h | 8.3 h | 8.3 h | 8.3 h |  |
| [T0923](tasks/T0923-graph-return-of-performed.md) | 图：嵌套 PERFORM 后的路径丢失 | 进行中 | 0.5 h | 0 h | 0.5 h | 8.3 h | 8.7 h | 8.3 h | T0888, T0878 |
| [T0924](tasks/T0924-graph-special-registers.md) | 图：特殊寄存器等缺失 | 未开始 | 4 h | 0.5 h | 4.5 h | 8.7 h | 12.7 h | 8.3 h | T0923, T0878 |
| [T0906](tasks/T0906-procobol-create-procedure-alter-session.md) | CREATE PROCEDURE 丢分号 | 待合并 | 0 h | 0 h | 0 h | 8.7 h | 8.7 h | 8.7 h |  |
| [T0907](tasks/T0907-plsql-interpreter-with-connect.md) | PL/SQL 解释器连数据库 | 进行中 | 4 h | 0 h | 4 h | 8.7 h | 12.7 h | 8.7 h | T0906 |
| [T0934](tasks/T0934-procobol-statements-refused-accepted.md) | Pro*COBOL 语句误拒和误收 | 未开始 | 4 h | 0 h | 4 h | 8.7 h | 12.7 h | 8.7 h | T0897 |
| [T0909](tasks/T0909-undefined-taken-as-known.md) | 手册说未定义却给了值 | 进行中 | 0.8 h | 0 h | 0.8 h | 8.9 h | 9.7 h | 8.9 h | T0873 |
| [T0939](tasks/T0939-compiled-sqlca-not-known.md) | 编译版 SQLCA 其余字段 | 未开始 | 3 h | 0.8 h | 3.8 h | 9.7 h | 12.7 h | 8.9 h | T0909, T0911 |
| [T0929](tasks/T0929-mf-perform-type-section-end.md) | MF PERFORM-TYPE 节末尾规则 | 未开始 | 3 h | 0.3 h | 3.3 h | 9.7 h | 12.7 h | 9.5 h | T0927 |
| [T0869](tasks/T0869-audit-calls.md) | 补查：CALL | 审查或修改 | 0 h | 0 h | 0 h | 9.5 h | 9.5 h | 9.5 h |  |
| [T0885](tasks/T0885-call-valid-code-refused.md) | CALL 正确写法被拒绝 | 进行中 | 0.2 h | 0 h | 0.2 h | 9.5 h | 9.7 h | 9.5 h | T0869 |
| [T0886](tasks/T0886-call-unsettled-and-forms.md) | CALL 同名参数、CHAIN | 进行中 | 3 h | 0.2 h | 3.2 h | 9.7 h | 12.7 h | 9.5 h | T0885 |
| [T0889](tasks/T0889-every-form-has-a-case.md) | 语法形式全覆盖 | 待合并 | 0 h | 0 h | 0 h | 9.7 h | 9.7 h | 9.7 h | T0873 |
| [T0917](tasks/T0917-audit-data-program-structure.md) | 补查：数据定义和程序结构 | 未开始 | 3 h | 0 h | 3 h | 9.7 h | 12.7 h | 9.7 h | T0889 |
| [T0945](tasks/T0945-mf-numeric-more.md) | MF 数值遗留 4 项 | 未开始 | 3 h | 0 h | 3 h | 9.7 h | 12.7 h | 9.7 h | T0915 |
| [T0953](tasks/T0953-crashes-found-by-three-ways.md) | 三种方式对比发现的崩溃 | 进行中 | 2 h | 0.3 h | 2.3 h | 10.7 h | 12.7 h | 10.5 h | T0887 |
| [T0916](tasks/T0916-mf-move-literals-edited.md) | MF 编辑项与 MOVE 字面值 | 进行中 | 2.2 h | 0 h | 2.2 h | 10.5 h | 12.7 h | 10.5 h | T0915 |
| [T0884](tasks/T0884-native-goback-giving.md) | 编译版 GOBACK GIVING | 进行中 | 0.6 h | 0 h | 0.6 h | 10.6 h | 11.2 h | 10.6 h |  |
| [T0936](tasks/T0936-returning-reference-modified.md) | RETURNING 部分引用被拒绝 | 未开始 | 1.5 h | 0.6 h | 2.1 h | 11.2 h | 12.7 h | 10.6 h | T0884 |
| [T0914](tasks/T0914-call-argument-way-into-sub.md) | CALL 参数数据流遗漏 | 未开始 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h | T0878 |
| [T0937](tasks/T0937-char-host-tables-over-2000.md) | CHAR 宿主表超 2000 字符 | 未开始 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h | T0906 |
| [T0698](tasks/T0698-rules-as-data-user-overlays.md) | 用户规则文件 | 待合并 | 0 h | 0 h | 0 h | 11.1 h | 11.1 h | 11.1 h |  |
| [T0877](tasks/T0877-policy-of-the-statement-file.md) | 设置按文件生效 | 进行中 | 0.1 h | 0 h | 0.1 h | 11.1 h | 11.2 h | 11.1 h | T0698 |
| [T0882](tasks/T0882-java-exit-status.md) | Java 退出码 | 待合并 | 0 h | 0 h | 0 h | 11.1 h | 11.1 h | 11.1 h |  |
| [T0883](tasks/T0883-java-arguments-by-reference.md) | Java 参数共用内存 | 进行中 | 1.6 h | 0 h | 1.6 h | 11.1 h | 12.7 h | 11.1 h | T0882 |
| [T0952](tasks/T0952-pipe-left-open.md) | 未关闭的管道丢失提示 | 未开始 | 1.5 h | 0.1 h | 1.6 h | 11.2 h | 12.7 h | 11.1 h | T0877 |
| [T0708](tasks/T0708-mf-indd.md) | ACCEPT 读外部文件 | 审查或修改 | 0 h | 0 h | 0 h | 11.2 h | 11.2 h | 11.2 h | T0710 |
| [T0709](tasks/T0709-mf-outdd.md) | DISPLAY 写外部文件 | 审查或修改 | 0 h | 0 h | 0 h | 11.2 h | 11.2 h | 11.2 h | T0708 |
| [T0710](tasks/T0710-mf-entcobol-dialects.md) | 大型机方言 | 待合并 | 0 h | 0 h | 0 h | 11.2 h | 11.2 h | 11.2 h |  |
| [T0876](tasks/T0876-foreign-or-unreadable-side-file.md) | 外来或读不了的记录文件 | 未开始 | 1.5 h | 0 h | 1.5 h | 11.2 h | 12.7 h | 11.2 h | T0859 |
| [T0957](tasks/T0957-ready-trace-alone.md) | MF READY TRACE 单独一行被丢掉 | 未开始 | 1.5 h | 0 h | 1.5 h | 11.2 h | 12.7 h | 11.2 h | T0709 |
| [T0958](tasks/T0958-organization-record-sequential.md) | MF ORGANIZATION RECORD SEQUENTIAL | 未开始 | 1.5 h | 0 h | 1.5 h | 11.2 h | 12.7 h | 11.2 h | T0709 |
| [T0908](tasks/T0908-picx-varchar2-last-bytes.md) | 最长字符变量的末尾字节 | 未开始 | 1 h | 0 h | 1 h | 11.7 h | 12.7 h | 11.7 h | T0906 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0614](tasks/T0614-hitachi-execution-rules.md) | 日立执行规则 | 未开始 | 8 h | 0 h | 8 h | 4.7 h | 12.7 h | 4.7 h |  |
| [T0950](tasks/T0950-examples-micro-focus.md) | MF 未定点对照示例 | 进行中 | 3 h | 0 h | 3 h | 9.7 h | 12.7 h | 9.7 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | 未开始 | 2.5 h | 0 h | 2.5 h | 10.2 h | 12.7 h | 10.2 h |  |
| [T0598](tasks/T0598-mf-rm-files.md) | RM 状态码和锁 | 未开始 | 2.4 h | 0 h | 2.4 h | 10.3 h | 12.7 h | 10.3 h |  |
| [T0956](tasks/T0956-start-of-cobaltite.md) | Start time of cobaltite | 进行中 | 2.4 h | 0 h | 2.4 h | 10.3 h | 12.7 h | 10.3 h |  |
| [T0691](tasks/T0691-rules-as-data-no-dialect-names.md) | 方言判断改成规则 | 未开始 | 2.1 h | 0 h | 2.1 h | 10.6 h | 12.7 h | 10.6 h |  |
| [T0587](tasks/T0587-mf-functions-13-15-chm.md) | 13～15 级内部函数 | 未开始 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0789](tasks/T0789-mf-bit-expressions.md) | USAGE BIT 其余部分 | 未开始 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0872](tasks/T0872-audit-plan.md) | 补查总计划 | 进行中 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0892](tasks/T0892-audit-strings-functions.md) | 补查：字符串和函数 | 未开始 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0893](tasks/T0893-audit-tables-sort.md) | 补查：表和排序 | 进行中 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0895](tasks/T0895-audit-copy-replace.md) | 补查：COPY、REPLACE | 未开始 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0896](tasks/T0896-audit-mf-directives.md) | 补查：MF 指令 | 进行中 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0901](tasks/T0901-audit-opentp1-openesql.md) | 补查：OpenTP1、OpenESQL | 未开始 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0903](tasks/T0903-audit-format-lint.md) | 补查：格式化和 lint | 进行中 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0910](tasks/T0910-opentp1-two-runs-rest.md) | OpenTP1 双进程文件收尾 | 未开始 | 2 h | 0 h | 2 h | 10.7 h | 12.7 h | 10.7 h |  |
| [T0739](tasks/T0739-openesql-odbc-rest.md) | ODBC 其余写法 | 未开始 | 1.5 h | 0 h | 1.5 h | 11.2 h | 12.7 h | 11.2 h |  |
| [T0694](tasks/T0694-mf-interop-rm-sequential.md) | INTEROP=RM | 未开始 | 0.9 h | 0 h | 0.9 h | 11.8 h | 12.7 h | 11.8 h |  |
| [T0695](tasks/T0695-mf-idxformat-21-own-format.md) | IDXFORMAT"21 | 进行中 | 0.9 h | 0 h | 0.9 h | 11.8 h | 12.7 h | 11.8 h |  |
| [T0627](tasks/T0627-oracle-insert-set-by-name.md) | INSERT ... SET | 未开始 | 0.6 h | 0 h | 0.6 h | 12.1 h | 12.7 h | 12.1 h |  |
| [T0651](tasks/T0651-mf-input-twice-exclusive.md) | 同一文件打开两次 | 未开始 | 0.5 h | 0 h | 0.5 h | 12.2 h | 12.7 h | 12.2 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | 未开始 | 0.5 h | 0 h | 0.5 h | 12.2 h | 12.7 h | 12.2 h |  |
| [T0758](tasks/T0758-java-long-sql-literals.md) | 超长 SQL 的 Java 翻译 | 未开始 | 0.5 h | 0 h | 0.5 h | 12.2 h | 12.7 h | 12.2 h |  |
| [T0665](tasks/T0665-mask-passwords-other-sql.md) | SQL 里的密码遮盖 | 未开始 | 0.4 h | 0 h | 0.4 h | 12.3 h | 12.7 h | 12.3 h |  |
| [T0669](tasks/T0669-binary-sizes-follow-up.md) | 二进制大小 | 未开始 | 0.4 h | 0 h | 0.4 h | 12.3 h | 12.7 h | 12.3 h |  |
| [T0931](tasks/T0931-pool-shared-builds.md) | 机器池：减少重复编译 | 进行中 | 0.4 h | 0 h | 0.4 h | 12.3 h | 12.7 h | 12.3 h |  |
| [T0794](tasks/T0794-relative-key-after-lock-narrower.md) | 相对键的疑点 | 进行中 | 0.3 h | 0 h | 0.3 h | 12.4 h | 12.7 h | 12.4 h |  |
| [T0816](tasks/T0816-dbspace-level-8.md) | DBSPACE | 未开始 | 0.3 h | 0 h | 0.3 h | 12.4 h | 12.7 h | 12.4 h |  |
| [T0849](tasks/T0849-mf-bit-operator-names-before-12.md) | B-AND 等作数据名 | 未开始 | 0.2 h | 0 h | 0.2 h | 12.5 h | 12.7 h | 12.5 h |  |
| [T0864](tasks/T0864-oracle-database-per-suite.md) | Oracle 每套件独立库 | 待合并 | 0.1 h | 0 h | 0.1 h | 12.5 h | 12.7 h | 12.5 h |  |
| [T0926](tasks/T0926-commands-overwrite-files.md) | 其他命令覆盖用户文件 | 待合并 | 0.1 h | 0 h | 0.1 h | 12.6 h | 12.7 h | 12.6 h |  |
| [T0868](tasks/T0868-mf-exit-status-usage-and-size.md) | 退出码的类型和大小 | 进行中 | 0 h | 0 h | 0 h | 12.7 h | 12.7 h | 12.7 h |  |
| [T0854](tasks/T0854-mf-copydir-directive.md) | COPYDIR | 待合并 | 0 h | 0 h | 0 h | 12.7 h | 12.7 h | 12.7 h |  |
| [T0865](tasks/T0865-mf-level78-prec.md) | LEVEL78-PREC | 待合并 | 0 h | 0 h | 0 h | 12.7 h | 12.7 h | 12.7 h |  |
| [T0938](tasks/T0938-windows-two-red-tests.md) | Windows 两个红测试 | 待合并 | 0 h | 0 h | 0 h | 12.7 h | 12.7 h | 12.7 h |  |
