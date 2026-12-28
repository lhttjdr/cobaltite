# AOV 和 AOE（2026-12-29 02:58）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** 补查：宿主变量（0.3 h） → Pro*COBOL 状态区与行内错误（3.3 h） → Pro*COBOL 变量取值与转换（6 h） → Pro*COBOL 变量写法（5 h），共 **14.6 h**。
- 未完成 98 个，剩余估计 164.3 h；有先后关系的 67 个，独立的 31 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0912](tasks/T0912-procobol-host-values.md) | Pro*COBOL 变量取值与转换 | 未开始 | 6 h | 3.6 h | 9.6 h | 3.6 h | 9.6 h | **0** | T0870, T0911 |
| [T0913](tasks/T0913-procobol-bind-forms.md) | Pro*COBOL 变量写法 | 未开始 | 5 h | 9.6 h | 14.6 h | 9.6 h | 14.6 h | **0** | T0870, T0912 |
| [T0870](tasks/T0870-audit-procobol-host-variables.md) | 补查：宿主变量 | 进行中 | 0.3 h | 0 h | 0.3 h | 0 h | 0.3 h | **0** |  |
| [T0911](tasks/T0911-procobol-sqlca-row-errors.md) | Pro*COBOL 状态区与行内错误 | 进行中 | 3.3 h | 0.3 h | 3.6 h | 0.3 h | 3.6 h | **0** | T0870 |
| [T0670](tasks/T0670-opentp1-files-two-runs.md) | OpenTP1 两个程序同时运行 | 待合并 | 0 h | 0 h | 0 h | 0.6 h | 0.6 h | 0.6 h |  |
| [T0894](tasks/T0894-audit-files.md) | 补查：文件 | 进行中 | 0 h | 0 h | 0 h | 0.6 h | 0.6 h | 0.6 h | T0670（排队） |
| [T0920](tasks/T0920-java-files-wrong-results.md) | Java 文件读写错误结果 | 进行中 | 1 h | 0 h | 1 h | 0.6 h | 1.6 h | 0.6 h | T0894 |
| [T0921](tasks/T0921-mf-files-use-advancing-open.md) | MF 文件声明部分与写入 | 未开始 | 6 h | 1 h | 7 h | 1.6 h | 7.6 h | 0.6 h | T0894, T0920 |
| [T0922](tasks/T0922-mf-files-refused-forms.md) | MF 被拒绝的文件写法 | 未开始 | 7 h | 7 h | 14 h | 7.6 h | 14.6 h | 0.6 h | T0894, T0919, T0921 |
| [T0859](tasks/T0859-mf-shared-input-misses-other-run.md) | 索引文件第二个 SELECT | 卡住 | 0.1 h | 0 h | 0.1 h | 1.9 h | 2 h | 1.9 h |  |
| [T0875](tasks/T0875-flaky-two-files-one-path.md) | 偶尔失败的 Java 测试 | 进行中 | 0.6 h | 0.1 h | 0.7 h | 2 h | 2.6 h | 1.9 h | T0859, T0670 |
| [T0919](tasks/T0919-mf-keys-of-indexed-file.md) | MF 索引文件键不一致时应报 39 | 未开始 | 5 h | 0.7 h | 5.7 h | 2.6 h | 7.6 h | 1.9 h | T0894, T0859, T0875 |
| [T0871](tasks/T0871-audit-dataflow.md) | 补查：数据流 | 审查或修改 | 0 h | 0 h | 0 h | 3.4 h | 3.4 h | 3.4 h |  |
| [T0878](tasks/T0878-graph-files-and-perform.md) | 数据流：文件、PERFORM | 进行中 | 0.2 h | 0 h | 0.2 h | 3.4 h | 3.6 h | 3.4 h | T0871 |
| [T0879](tasks/T0879-graph-sql-and-calls.md) | 数据流：Pro*COBOL、跨程序 | 未开始 | 4 h | 0.2 h | 4.2 h | 3.6 h | 7.6 h | 3.4 h | T0867, T0878 |
| [T0880](tasks/T0880-graph-places-and-index-names.md) | 数据流：重叠、INITIALIZE | 未开始 | 4 h | 4.2 h | 8.2 h | 7.6 h | 11.6 h | 3.4 h | T0878, T0879（排队） |
| [T0881](tasks/T0881-graph-cics-and-reports.md) | 数据流：CICS、报表 | 未开始 | 3 h | 8.2 h | 11.2 h | 11.6 h | 14.6 h | 3.4 h | T0878, T0880（排队） |
| [T0658](tasks/T0658-dataflow-giving-item-1024.md) | 数据流：1024 约定返回项 | 待合并 | 0 h | 0 h | 0 h | 3.6 h | 3.6 h | 3.6 h |  |
| [T0867](tasks/T0867-dataflow-returning-convention-0.md) | 数据流：CALL RETURNING | 待合并 | 0 h | 0 h | 0 h | 3.6 h | 3.6 h | 3.6 h | T0658 |
| [T0899](tasks/T0899-audit-control-flow.md) | 补查：控制流程 | 进行中 | 0 h | 0 h | 0 h | 4.6 h | 4.6 h | 4.6 h | T0867（排队） |
| [T0927](tasks/T0927-mf-control-flow-wrong-results.md) | MF 控制流错误结果 | 进行中 | 5 h | 0 h | 5 h | 4.6 h | 9.6 h | 4.6 h | T0899 |
| [T0928](tasks/T0928-mf-class-conditions-refused.md) | MF 被拒绝的条件写法 | 未开始 | 5 h | 5 h | 10 h | 9.6 h | 14.6 h | 4.6 h | T0927, T0915 |
| [T0717](tasks/T0717-docs-conclusions-only.md) | 文档只写结论 | 未开始 | 3 h | 0 h | 3 h | 6.6 h | 9.6 h | 6.6 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | 未开始 | 5 h | 3 h | 8 h | 9.6 h | 14.6 h | 6.6 h | T0717, T0718, T0873 |
| [T0929](tasks/T0929-mf-perform-type-section-end.md) | MF PERFORM-TYPE 节末尾规则 | 未开始 | 3 h | 5 h | 8 h | 11.6 h | 14.6 h | 6.6 h | T0927 |
| [T0718](tasks/T0718-docs-evidence-inventory-ids.md) | 证据记录精简 | 未开始 | 2 h | 0 h | 2 h | 7.6 h | 9.6 h | 7.6 h |  |
| [T0659](tasks/T0659-block-bind-size-item-or-32767.md) | 绑定变量长度 | 待合并 | 0 h | 0 h | 0 h | 8.6 h | 8.6 h | 8.6 h |  |
| [T0906](tasks/T0906-procobol-create-procedure-alter-session.md) | CREATE PROCEDURE 丢分号 | 进行中 | 2 h | 0 h | 2 h | 8.6 h | 10.6 h | 8.6 h | T0659 |
| [T0907](tasks/T0907-plsql-interpreter-with-connect.md) | PL/SQL 解释器连数据库 | 未开始 | 4 h | 2 h | 6 h | 10.6 h | 14.6 h | 8.6 h | T0659, T0906 |
| [T0891](tasks/T0891-audit-move-arithmetic.md) | 补查：MOVE 和算术 | 进行中 | 0 h | 0 h | 0 h | 8.8 h | 8.8 h | 8.8 h |  |
| [T0915](tasks/T0915-mf-numeric-wrong-results.md) | MF 数值错误结果和比较 | 进行中 | 0.8 h | 0 h | 0.8 h | 8.8 h | 9.6 h | 8.8 h | T0891 |
| [T0888](tasks/T0888-data-flow-against-the-run.md) | 数据流和实际运行对照 | 卡住 | 0.5 h | 0 h | 0.5 h | 9.3 h | 9.8 h | 9.3 h |  |
| [T0923](tasks/T0923-graph-return-of-performed.md) | 图：嵌套 PERFORM 后的路径丢失 | 卡住 | 0.8 h | 0.5 h | 1.3 h | 9.8 h | 10.6 h | 9.3 h | T0888, T0878 |
| [T0924](tasks/T0924-graph-special-registers.md) | 图：特殊寄存器等缺失 | 未开始 | 4 h | 1.3 h | 5.3 h | 10.6 h | 14.6 h | 9.3 h | T0923, T0878 |
| [T0873](tasks/T0873-design-archive.md) | 设计存档 | 待合并 | 0 h | 0 h | 0 h | 9.6 h | 9.6 h | 9.6 h |  |
| [T0916](tasks/T0916-mf-move-literals-edited.md) | MF 编辑项与 MOVE 字面值 | 未开始 | 4 h | 0.8 h | 4.8 h | 10.6 h | 14.6 h | 9.8 h | T0915 |
| [T0710](tasks/T0710-mf-entcobol-dialects.md) | 大型机方言 | 进行中 | 0.1 h | 0 h | 0.1 h | 10 h | 10.1 h | 10 h | T0853 |
| [T0853](tasks/T0853-rules-as-data-since-and-lists.md) | 按版本的规则 | 待合并 | 0 h | 0 h | 0 h | 10 h | 10 h | 10 h |  |
| [T0708](tasks/T0708-mf-indd.md) | ACCEPT 读外部文件 | 进行中 | 1.5 h | 0.1 h | 1.6 h | 10.1 h | 11.6 h | 10 h | T0710 |
| [T0709](tasks/T0709-mf-outdd.md) | DISPLAY 写外部文件 | 未开始 | 3 h | 1.6 h | 4.6 h | 11.6 h | 14.6 h | 10 h | T0708 |
| [T0882](tasks/T0882-java-exit-status.md) | Java 退出码 | 进行中 | 0.3 h | 0 h | 0.3 h | 10.3 h | 10.6 h | 10.3 h |  |
| [T0883](tasks/T0883-java-arguments-by-reference.md) | Java 参数共用内存 | 进行中 | 4 h | 0.3 h | 4.3 h | 10.6 h | 14.6 h | 10.3 h | T0882 |
| [T0897](tasks/T0897-audit-procobol-statements.md) | 补查：Pro*COBOL 语句 | 审查或修改 | 0 h | 0 h | 0 h | 10.6 h | 10.6 h | 10.6 h |  |
| [T0934](tasks/T0934-procobol-statements-refused-accepted.md) | Pro*COBOL 语句误拒和误收 | 未开始 | 4 h | 0 h | 4 h | 10.6 h | 14.6 h | 10.6 h | T0897 |
| [T0869](tasks/T0869-audit-calls.md) | 补查：CALL | 审查或修改 | 0 h | 0 h | 0 h | 11 h | 11 h | 11 h |  |
| [T0885](tasks/T0885-call-valid-code-refused.md) | CALL 正确写法被拒绝 | 进行中 | 0.6 h | 0 h | 0.6 h | 11 h | 11.6 h | 11 h | T0869 |
| [T0886](tasks/T0886-call-unsettled-and-forms.md) | CALL 同名参数、CHAIN | 未开始 | 3 h | 0.6 h | 3.6 h | 11.6 h | 14.6 h | 11 h | T0885 |
| [T0889](tasks/T0889-every-form-has-a-case.md) | 语法形式全覆盖 | 进行中 | 0 h | 0 h | 0 h | 11.6 h | 11.6 h | 11.6 h | T0873 |
| [T0909](tasks/T0909-undefined-taken-as-known.md) | 手册说未定义却给了值 | 进行中 | 3 h | 0 h | 3 h | 11.6 h | 14.6 h | 11.6 h | T0873, T0670 |
| [T0917](tasks/T0917-audit-data-program-structure.md) | 补查：数据定义和程序结构 | 未开始 | 3 h | 0 h | 3 h | 11.6 h | 14.6 h | 11.6 h | T0889 |
| [T0933](tasks/T0933-procobol-statements-wrong-results.md) | Pro*COBOL 语句静默错误 | 未开始 | 3 h | 0 h | 3 h | 11.6 h | 14.6 h | 11.6 h | T0897 |
| [T0908](tasks/T0908-picx-varchar2-last-bytes.md) | 最长字符变量的末尾字节 | 未开始 | 1 h | 2 h | 3 h | 13.6 h | 14.6 h | 11.6 h | T0659, T0906 |
| [T0914](tasks/T0914-call-argument-way-into-sub.md) | CALL 参数数据流遗漏 | 未开始 | 2 h | 0.2 h | 2.2 h | 12.6 h | 14.6 h | 12.4 h | T0867, T0878 |
| [T0691](tasks/T0691-rules-as-data-no-dialect-names.md) | 方言判断改成规则 | 未开始 | 2.1 h | 0 h | 2.1 h | 12.5 h | 14.6 h | 12.5 h | T0853 |
| [T0858](tasks/T0858-mf-exit-program-giving-qualified.md) | EXIT PROGRAM GIVING | 审查或修改 | 0 h | 0 h | 0 h | 12.5 h | 12.5 h | 12.5 h |  |
| [T0866](tasks/T0866-mf-giving-reference-modified.md) | GIVING 部分引用 | 待合并 | 0 h | 0 h | 0 h | 12.5 h | 12.6 h | 12.5 h | T0858 |
| [T0884](tasks/T0884-native-goback-giving.md) | 编译版 GOBACK GIVING | in-progress | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.5 h | T0866 |
| [T0675](tasks/T0675-opentp1-processes-record-locks.md) | OpenTP1 多进程记录锁 | 待合并 | 0 h | 0 h | 0 h | 12.6 h | 12.6 h | 12.6 h |  |
| [T0698](tasks/T0698-rules-as-data-user-overlays.md) | 用户规则文件 | 审查或修改 | 0 h | 0 h | 0 h | 12.6 h | 12.6 h | 12.6 h | T0853 |
| [T0877](tasks/T0877-policy-of-the-statement-file.md) | 设置按文件生效 | 进行中 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h | T0698 |
| [T0910](tasks/T0910-opentp1-two-runs-rest.md) | OpenTP1 双进程文件收尾 | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h | T0670, T0675 |
| [T0876](tasks/T0876-foreign-or-unreadable-side-file.md) | 外来或读不了的记录文件 | 未开始 | 1.5 h | 0.1 h | 1.6 h | 13.1 h | 14.6 h | 13 h | T0859, T0670 |
| [T0905](tasks/T0905-analyze-output-deletes-folder.md) | analyze -o 误删目录 | 待合并 | 0 h | 0 h | 0 h | 13.8 h | 13.8 h | 13.8 h |  |
| [T0926](tasks/T0926-commands-overwrite-files.md) | 其他命令覆盖用户文件 | 卡住 | 0.8 h | 0 h | 0.8 h | 13.8 h | 14.6 h | 13.8 h | T0905 |
| [T0868](tasks/T0868-mf-exit-status-usage-and-size.md) | 退出码的类型和大小 | 进行中 | 0.2 h | 0 h | 0.2 h | 14.4 h | 14.6 h | 14.3 h | T0866 |
| [T0854](tasks/T0854-mf-copydir-directive.md) | COPYDIR | 进行中 | 0 h | 0 h | 0 h | 14.6 h | 14.6 h | 14.6 h | T0853 |
| [T0865](tasks/T0865-mf-level78-prec.md) | LEVEL78-PREC | 进行中 | 0 h | 0 h | 0 h | 14.6 h | 14.6 h | 14.6 h | T0853 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0614](tasks/T0614-hitachi-execution-rules.md) | 日立执行规则 | 未开始 | 8 h | 0 h | 8 h | 6.6 h | 14.6 h | 6.6 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | 未开始 | 2.5 h | 0 h | 2.5 h | 12.1 h | 14.6 h | 12.1 h |  |
| [T0598](tasks/T0598-mf-rm-files.md) | RM 状态码和锁 | 未开始 | 2.4 h | 0 h | 2.4 h | 12.2 h | 14.6 h | 12.2 h |  |
| [T0587](tasks/T0587-mf-functions-13-15-chm.md) | 13～15 级内部函数 | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0789](tasks/T0789-mf-bit-expressions.md) | USAGE BIT 其余部分 | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0872](tasks/T0872-audit-plan.md) | 补查总计划 | 进行中 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0892](tasks/T0892-audit-strings-functions.md) | 补查：字符串和函数 | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0893](tasks/T0893-audit-tables-sort.md) | 补查：表和排序 | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0895](tasks/T0895-audit-copy-replace.md) | 补查：COPY、REPLACE | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0896](tasks/T0896-audit-mf-directives.md) | 补查：MF 指令 | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0901](tasks/T0901-audit-opentp1-openesql.md) | 补查：OpenTP1、OpenESQL | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0903](tasks/T0903-audit-format-lint.md) | 补查：格式化和 lint | 未开始 | 2 h | 0 h | 2 h | 12.6 h | 14.6 h | 12.6 h |  |
| [T0739](tasks/T0739-openesql-odbc-rest.md) | ODBC 其余写法 | 未开始 | 1.5 h | 0 h | 1.5 h | 13.1 h | 14.6 h | 13.1 h |  |
| [T0887](tasks/T0887-three-ways-compared.md) | 三种方式自动对比 | 卡住 | 1.3 h | 0 h | 1.3 h | 13.3 h | 14.6 h | 13.3 h |  |
| [T0931](tasks/T0931-pool-shared-builds.md) | 机器池：减少重复编译 | 卡住 | 1.2 h | 0 h | 1.2 h | 13.4 h | 14.6 h | 13.4 h |  |
| [T0694](tasks/T0694-mf-interop-rm-sequential.md) | INTEROP=RM | 未开始 | 0.9 h | 0 h | 0.9 h | 13.7 h | 14.6 h | 13.7 h |  |
| [T0695](tasks/T0695-mf-idxformat-21-own-format.md) | IDXFORMAT"21 | 进行中 | 0.9 h | 0 h | 0.9 h | 13.7 h | 14.6 h | 13.7 h |  |
| [T0627](tasks/T0627-oracle-insert-set-by-name.md) | INSERT ... SET | 未开始 | 0.6 h | 0 h | 0.6 h | 14 h | 14.6 h | 14 h |  |
| [T0651](tasks/T0651-mf-input-twice-exclusive.md) | 同一文件打开两次 | 未开始 | 0.5 h | 0 h | 0.5 h | 14.1 h | 14.6 h | 14.1 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | 未开始 | 0.5 h | 0 h | 0.5 h | 14.1 h | 14.6 h | 14.1 h |  |
| [T0758](tasks/T0758-java-long-sql-literals.md) | 超长 SQL 的 Java 翻译 | 未开始 | 0.5 h | 0 h | 0.5 h | 14.1 h | 14.6 h | 14.1 h |  |
| [T0864](tasks/T0864-oracle-database-per-suite.md) | Oracle 每套件独立库 | 审查或修改 | 0.5 h | 0 h | 0.5 h | 14.1 h | 14.6 h | 14.1 h |  |
| [T0665](tasks/T0665-mask-passwords-other-sql.md) | SQL 里的密码遮盖 | 未开始 | 0.4 h | 0 h | 0.4 h | 14.2 h | 14.6 h | 14.2 h |  |
| [T0669](tasks/T0669-binary-sizes-follow-up.md) | 二进制大小 | 未开始 | 0.4 h | 0 h | 0.4 h | 14.2 h | 14.6 h | 14.2 h |  |
| [T0794](tasks/T0794-relative-key-after-lock-narrower.md) | 相对键的疑点 | 卡住 | 0.3 h | 0 h | 0.3 h | 14.2 h | 14.6 h | 14.2 h |  |
| [T0816](tasks/T0816-dbspace-level-8.md) | DBSPACE | 未开始 | 0.3 h | 0 h | 0.3 h | 14.3 h | 14.6 h | 14.3 h |  |
| [T0849](tasks/T0849-mf-bit-operator-names-before-12.md) | B-AND 等作数据名 | 未开始 | 0.2 h | 0 h | 0.2 h | 14.4 h | 14.6 h | 14.4 h |  |
| [T0570](tasks/T0570-plsql-interp-text-bind-size.md) | PL/SQL 绑定长度 | 待合并 | 0 h | 0 h | 0 h | 14.6 h | 14.6 h | 14.6 h |  |
| [T0652](tasks/T0652-graph-with-interval-tests.md) | 图里的 SQL 测试 | 待合并 | 0 h | 0 h | 0 h | 14.6 h | 14.6 h | 14.6 h |  |
| [T0773](tasks/T0773-mf-visual-cobol-13.md) | Visual COBOL 13.0 资料 | 待合并 | 0 h | 0 h | 0 h | 14.6 h | 14.6 h | 14.6 h |  |
| [T0862](tasks/T0862-opentp1-event-mhp.md) | OpenTP1 事件 | 待合并 | 0 h | 0 h | 0 h | 14.6 h | 14.6 h | 14.6 h |  |
