# AOV 和 AOE（2026-12-29 15:14）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** 补查：宿主变量（0.2 h） → Pro*COBOL 状态区与行内错误（0.3 h） → Pro*COBOL 变量取值与转换（0.3 h） → Pro*COBOL 变量写法（4.5 h） → MF 自定义函数 FUNCTION-ID（8 h） → MF 自定义函数：递归与 Java（5 h） → MF 自定义函数：原型与 REPOSITORY（5 h），共 **23.3 h**。
- 未完成 137 个，剩余估计 127.1 h；有先后关系的 82 个，独立的 55 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0870](tasks/T0870-audit-procobol-host-variables.md) | 补查：宿主变量 | 进行中 | 0.2 h | 0 h | 0.2 h | 0 h | 0.2 h | **0** |  |
| [T0911](tasks/T0911-procobol-sqlca-row-errors.md) | Pro*COBOL 状态区与行内错误 | 待合并 | 0.3 h | 0.2 h | 0.5 h | 0.2 h | 0.4 h | **0** | T0870 |
| [T0912](tasks/T0912-procobol-host-values.md) | Pro*COBOL 变量取值与转换 | 待合并 | 0.3 h | 0.5 h | 0.8 h | 0.4 h | 0.8 h | **0** | T0870, T0911 |
| [T0913](tasks/T0913-procobol-bind-forms.md) | Pro*COBOL 变量写法 | 卡住 | 4.5 h | 0.8 h | 5.3 h | 0.8 h | 5.3 h | **0** | T0870, T0912 |
| [T0966](tasks/T0966-mf-function-id.md) | MF 自定义函数 FUNCTION-ID | 进行中 | 8 h | 5.3 h | 13.3 h | 5.3 h | 13.3 h | **0** | T0913 |
| [T1047](tasks/T1047-mf-user-functions-b.md) | MF 自定义函数：递归与 Java | 未开始 | 5 h | 13.3 h | 18.3 h | 13.3 h | 18.3 h | **0** | T0966 |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | 未开始 | 5 h | 18.3 h | 23.3 h | 18.3 h | 23.3 h | **0** | T1047 |
| [T0717](tasks/T0717-docs-conclusions-only.md) | 文档只写结论 | 未开始 | 3 h | 0 h | 3 h | 15.3 h | 18.3 h | 15.3 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | 未开始 | 5 h | 3 h | 8 h | 18.3 h | 23.3 h | 15.3 h | T0717, T0718 |
| [T0942](tasks/T0942-java-other-values.md) | Java 结果不同 | 待合并 | 0.2 h | 0 h | 0.2 h | 15.8 h | 16.1 h | 15.8 h |  |
| [T1125](tasks/T1125-root-java-checks.md) | 根源：Java 的检查靠手写重复 | 进行中 | 7.2 h | 0.2 h | 7.4 h | 16.1 h | 23.3 h | 15.8 h | T1122, T0941, T0942 |
| [T0941](tasks/T0941-java-start-and-checks.md) | Java 该拒绝而没拒绝 | 待合并 | 0.2 h | 0 h | 0.2 h | 15.9 h | 16.1 h | 15.9 h |  |
| [T1122](tasks/T1122-root-dialect-change-unseen.md) | 根源：改一个方言影响了别的却没发现 | 待合并 | 0 h | 0 h | 0 h | 16.1 h | 16.1 h | 16.1 h |  |
| [T0718](tasks/T0718-docs-evidence-inventory-ids.md) | 证据记录精简 | 未开始 | 2 h | 0 h | 2 h | 16.3 h | 18.3 h | 16.3 h |  |
| [T0917](tasks/T0917-audit-data-program-structure.md) | 补查：数据定义和程序结构 | 待合并 | 0.2 h | 0 h | 0.2 h | 16.8 h | 17 h | 16.8 h |  |
| [T1062](tasks/T1062-mf-data-valid-refused.md) | 数据描述：合法写法被拒 | 待合并 | 0.3 h | 0.2 h | 0.5 h | 17 h | 17.3 h | 16.8 h | T0917 |
| [T1108](tasks/T1108-mf-data-valid-refused-rest.md) | 数据描述：合法写法被拒（其余） | 未开始 | 6 h | 0.5 h | 6.5 h | 17.3 h | 23.3 h | 16.8 h | T1062 |
| [T1046](tasks/T1046-string-subscripts-once.md) | STRING/UNSTRING：下标取值时机 | 卡住 | 0.3 h | 0 h | 0.3 h | 17 h | 17.3 h | 17 h |  |
| [T1126](tasks/T1126-root-evaluate-when.md) | 根源：下标求值时机不统一 | 未开始 | 6 h | 0.3 h | 6.3 h | 17.3 h | 23.3 h | 17 h | T1122, T1046 |
| [T1063](tasks/T1063-mf-data-invalid-accepted.md) | 数据描述：非法写法未报 | 未开始 | 6 h | 0.2 h | 6.2 h | 17.3 h | 23.3 h | 17.1 h | T0917 |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 未开始 | 4 h | 0.5 h | 4.5 h | 19.3 h | 23.3 h | 18.8 h | T0911 |
| [T0988](tasks/T0988-mf-valid-statements.md) | MF 有效语句被拒绝 | 进行中 | 0 h | 0 h | 0 h | 19.3 h | 19.3 h | 19.3 h |  |
| [T1009](tasks/T1009-mf-cbl-alloc-mem.md) | MF：内存分配库例程 | 未开始 | 4 h | 0 h | 4 h | 19.3 h | 23.3 h | 19.3 h | T0988 |
| [T0880](tasks/T0880-graph-places-and-index-names.md) | 数据流：重叠、INITIALIZE | 待合并 | 0.2 h | 0 h | 0.2 h | 19.6 h | 19.8 h | 19.6 h |  |
| [T1123](tasks/T1123-root-graph-reads-writes.md) | 根源：流程图自带一份读写表 | 卡住 | 3.5 h | 0.2 h | 3.7 h | 19.8 h | 23.3 h | 19.6 h | T1122, T0880, T1059, T1031 |
| [T1059](tasks/T1059-graph-return-code-of-call.md) | 数据流：CALL 设置 RETURN-CODE | 待合并 | 0.1 h | 0 h | 0.1 h | 19.7 h | 19.8 h | 19.7 h |  |
| [T1031](tasks/T1031-graph-count-item-of-markup.md) | 图：JSON/XML 未记录计数项读取 | 待合并 | 0.1 h | 0 h | 0.1 h | 19.7 h | 19.8 h | 19.7 h |  |
| [T1045](tasks/T1045-overlap-points.md) | 重叠存储：结果未定义的语句 | 待合并 | 0.3 h | 0.3 h | 0.6 h | 20 h | 20.3 h | 19.7 h | T1046 |
| [T1127](tasks/T1127-root-same-storage.md) | 根源：重叠判断分散在 8 处 | 未开始 | 3 h | 0.6 h | 3.6 h | 20.3 h | 23.3 h | 19.7 h | T1045 |
| [T0987](tasks/T0987-mf-p64-implement.md) | MF：UNIX 上按 64 位处理指针和 RETURN-CODE | 审查或修改 | 0.3 h | 0 h | 0.3 h | 20 h | 20.3 h | 20 h |  |
| [T0997](tasks/T0997-mf-case-default-unix.md) | MF：UNIX 上程序名区分大小写 | 未开始 | 3 h | 0.3 h | 3.3 h | 20.3 h | 23.3 h | 20 h | T0987 |
| [T0993](tasks/T0993-mf-directives-registered-again.md) | MF：FP-ROUNDING、DE-EDIT 与案例表 | 待合并 | 0.2 h | 0 h | 0.2 h | 20.1 h | 20.3 h | 20.1 h |  |
| [T1001](tasks/T1001-mf-native-ebcdic.md) | MF：NATIVE EBCDIC 比较顺序 | 进行中 | 3 h | 0.2 h | 3.2 h | 20.3 h | 23.3 h | 20.1 h | T0993 |
| [T0921](tasks/T0921-mf-files-use-advancing-open.md) | MF 文件声明部分与写入 | 卡住 | 0.3 h | 0 h | 0.3 h | 20.2 h | 20.5 h | 20.2 h |  |
| [T0922](tasks/T0922-mf-files-refused-forms.md) | MF 被拒绝的文件写法 | 卡住 | 2.8 h | 0.3 h | 3.1 h | 20.5 h | 23.3 h | 20.2 h | T0921 |
| [T0869](tasks/T0869-audit-calls.md) | 补查：CALL | 进行中 | 0.2 h | 0 h | 0.2 h | 20.3 h | 20.5 h | 20.3 h |  |
| [T0885](tasks/T0885-call-valid-code-refused.md) | CALL 正确写法被拒绝 | 卡住 | 0.2 h | 0.2 h | 0.4 h | 20.5 h | 20.7 h | 20.3 h | T0869 |
| [T0886](tasks/T0886-call-unsettled-and-forms.md) | CALL 同名参数、CHAIN | 进行中 | 2.6 h | 0.4 h | 3 h | 20.7 h | 23.3 h | 20.3 h | T0885 |
| [T0924](tasks/T0924-graph-special-registers.md) | 图：特殊寄存器等缺失 | 进行中 | 2.2 h | 0.2 h | 2.4 h | 21.1 h | 23.3 h | 20.9 h | T0880, T1059 |
| [T0881](tasks/T0881-graph-cics-and-reports.md) | 数据流：CICS、报表 | 进行中 | 0.9 h | 0.2 h | 1.1 h | 22.4 h | 23.3 h | 22.2 h | T0880（排队） |
| [T1124](tasks/T1124-root-odo-length.md) | 根源：变长表长度各处各选 | 进行中 | 0.9 h | 0.2 h | 1.1 h | 22.4 h | 23.3 h | 22.2 h | T1122, T1069, T1105, T1106 |
| [T1069](tasks/T1069-mf-occurs-unbounded.md) | OCCURS UNBOUNDED | 待合并 | 0.2 h | 0 h | 0.2 h | 22.2 h | 22.4 h | 22.2 h |  |
| [T1061](tasks/T1061-mf-data-wrong-results.md) | 数据描述：无提示的错误结果 | 审查或修改 | 0.5 h | 0.2 h | 0.6 h | 22.4 h | 22.8 h | 22.2 h | T0917 |
| [T1103](tasks/T1103-mf-bwzstar-default-external-names.md) | MF：BWZSTAR 旧版本默认值 | 审查或修改 | 0.5 h | 0.6 h | 1.1 h | 22.8 h | 23.3 h | 22.2 h | T1061 |
| [T1113](tasks/T1113-mf-exit-program-returning-table-element.md) | EXIT PROGRAM RETURNING 表元素无法解析 | 审查或修改 | 0.1 h | 0.9 h | 1.1 h | 23.1 h | 23.3 h | 22.2 h | T1033 |
| [T1033](tasks/T1033-oo-setter-and-member-operands.md) | MF：SETTER 与成员操作数不能解析 | 审查或修改 | 0.9 h | 0 h | 0.9 h | 22.2 h | 23.1 h | 22.2 h |  |
| [T1078](tasks/T1078-java-subscript-in-argument.md) | Java：CALL 参数下标越界未检查 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 22.2 h | 22.3 h | 22.2 h |  |
| [T1105](tasks/T1105-mf-json-xml-odo-points.md) | JSON/XML 与可变表的未定点 | 审查或修改 | 0.1 h | 0.1 h | 0.2 h | 22.3 h | 22.4 h | 22.2 h | T1078 |
| [T1106](tasks/T1106-mf-varying-record-nooodoslide.md) | 变长记录写出的长度 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 22.3 h | 22.4 h | 22.3 h |  |
| [T1054](tasks/T1054-mf-inspect-subscripts.md) | INSPECT 下标求值与 TRAILING | 卡住 | 0.5 h | 0.3 h | 0.8 h | 22.6 h | 23.1 h | 22.3 h | T1046 |
| [T1084](tasks/T1084-inspect-format3-subscripts.md) | INSPECT 第三格式下标求值过晚 | 卡住 | 0.1 h | 0.8 h | 0.9 h | 23.1 h | 23.3 h | 22.3 h | T1054 |
| [T1002](tasks/T1002-mf-identifierlen-30.md) | MF：IDENTIFIERLEN 名字截断 | 审查或修改 | 0.5 h | 0.2 h | 0.7 h | 22.8 h | 23.3 h | 22.6 h | T0993 |
| [T1081](tasks/T1081-string-overlapping-target.md) | MF：STRING 源与目标重叠时结果错 | 待合并 | 0.1 h | 0.6 h | 0.7 h | 23.2 h | 23.3 h | 22.6 h | T1045 |
| [T1074](tasks/T1074-call-prefixed-literal-graph.md) | 图：带前缀字面量的 CALL 没有程序名 | 待合并 | 0.1 h | 0 h | 0.1 h | 22.7 h | 22.7 h | 22.7 h |  |
| [T1087](tasks/T1087-mf-control-literal-program-names.md) | MF：带前缀字面量的程序名找不到 | 审查或修改 | 0.5 h | 0.1 h | 0.6 h | 22.7 h | 23.3 h | 22.7 h | T1074 |
| [T0990](tasks/T0990-mf-suppress-when-all.md) | MF：SUPPRESS WHEN ALL | 卡住 | 0.2 h | 0.3 h | 0.5 h | 23 h | 23.2 h | 22.7 h | T0921 |
| [T1110](tasks/T1110-mf-sparse-key-points-web.md) | 稀疏键两点：联网查证 | 待合并 | 0.1 h | 0.5 h | 0.6 h | 23.2 h | 23.3 h | 22.7 h | T0990 |
| [T0947](tasks/T0947-mf-file-status-more.md) | MF 文件状态遗留 | 待合并 | 0.2 h | 0.3 h | 0.5 h | 23.1 h | 23.3 h | 22.8 h | T0921 |
| [T0895](tasks/T0895-audit-copy-replace.md) | 补查：COPY、REPLACE | 进行中 | 0.1 h | 0 h | 0.1 h | 22.9 h | 23 h | 22.9 h |  |
| [T1067](tasks/T1067-mf-replace-wrong.md) | REPLACE/COPY：无提示的错误结果 | 审查或修改 | 0.3 h | 0.1 h | 0.4 h | 23 h | 23.3 h | 22.9 h | T0895 |
| [T1003](tasks/T1003-mf-move-from-floating.md) | MF：浮点项 MOVE 到定点项 | 待合并 | 0.2 h | 0.2 h | 0.4 h | 23.1 h | 23.3 h | 22.9 h | T0993 |
| [T1104](tasks/T1104-mf-vsc2-remainder.md) | VSC2 remainder not told | 卡住 | 0.1 h | 0.2 h | 0.3 h | 23.2 h | 23.3 h | 22.9 h | T0942 |
| [T1068](tasks/T1068-mf-source-invalid-accepted.md) | COPY/REPLACE：非法写法未报 | 卡住 | 0.2 h | 0.1 h | 0.3 h | 23.1 h | 23.3 h | 23 h | T0895 |
| [T1039](tasks/T1039-release-cursor-yes.md) | Pro*COBOL：RELEASE_CURSOR=YES | 待合并 | 0.2 h | 0.2 h | 0.3 h | 23.1 h | 23.3 h | 23 h | T1024 |
| [T1053](tasks/T1053-openesql-valid-refused.md) | OpenESQL：有结果却被拒绝的写法 | 审查或修改 | 0.2 h | 0.2 h | 0.3 h | 23.1 h | 23.3 h | 23 h | T1051 |
| [T1024](tasks/T1024-procobol-execute-other-connection.md) | Pro*COBOL：换连接执行已准备语句 | 待合并 | 0.2 h | 0 h | 0.2 h | 23 h | 23.1 h | 23 h |  |
| [T1051](tasks/T1051-openesql-cursors-after-disconnect.md) | OpenESQL：断开连接后游标仍可取数 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 23 h | 23.1 h | 23 h |  |
| [T1076](tasks/T1076-java-program-id-lang-class.md) | Java：程序名与 java.lang 类同名 | 待合并 | 0 h | 0.2 h | 0.3 h | 23.2 h | 23.3 h | 23 h | T0942 |
| [T1090](tasks/T1090-level88-signed-second-value.md) | 条件名 VALUE 1 -1 被读成减法 | 卡住 | 0.1 h | 0 h | 0.1 h | 23 h | 23.2 h | 23 h |  |
| [T1121](tasks/T1121-value-two-literals.md) | VALUE 1 1 被静默丢掉初值 | 卡住 | 0.1 h | 0.1 h | 0.2 h | 23.2 h | 23.3 h | 23 h | T1090 |
| [T1040](tasks/T1040-current-of-per-context.md) | Pro*COBOL：多个上下文时的 CURRENT OF | 待合并 | 0.1 h | 0 h | 0.1 h | 23 h | 23.2 h | 23 h |  |
| [T1065](tasks/T1065-external-start-bytes.md) | EXTERNAL 初值未定义 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 23 h | 23.2 h | 23 h |  |
| [T1091](tasks/T1091-procobol-execute-query-plsql-default.md) | Pro*COBOL：EXECUTE 查询语句 | 待合并 | 0.1 h | 0.1 h | 0.2 h | 23.2 h | 23.3 h | 23.1 h | T1040 |
| [T1099](tasks/T1099-mf-file-record-start-bytes.md) | MF 文件记录区初始值 | 审查或修改 | 0.1 h | 0.1 h | 0.2 h | 23.2 h | 23.3 h | 23.1 h | T1065 |
| [T1077](tasks/T1077-check-method-header-parameter.md) | MF 类：方法头里的参数被报未定义 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.1 h | 23.2 h | 23.1 h |  |
| [T1097](tasks/T1097-oo-operator-id-model.md) | MF 类：OPERATOR-ID 的操作数误报未定义 | 待合并 | 0.1 h | 0.1 h | 0.2 h | 23.2 h | 23.3 h | 23.1 h | T1077 |
| [T0994](tasks/T0994-java-directive-messages.md) | Java 报错文字与 run 一致 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.1 h | 23.2 h | 23.1 h |  |
| [T1116](tasks/T1116-java-nobound-subscript-beyond.md) | Java：NOBOUND 时下标越界处理与 run 不同 | 待合并 | 0 h | 0.1 h | 0.1 h | 23.2 h | 23.3 h | 23.1 h | T0994 |
| [T1066](tasks/T1066-mf-conditional-compilation-wrong.md) | 条件编译：无提示的错误结果 | 审查或修改 | 0 h | 0.1 h | 0.1 h | 23.2 h | 23.2 h | 23.1 h | T0895 |
| [T1096](tasks/T1096-mf-set-constant-parentheses.md) | MF：$SET CONSTANT 括号写法被拒绝 | 卡住 | 0 h | 0.1 h | 0.1 h | 23.2 h | 23.3 h | 23.1 h | T1066 |
| [T1042](tasks/T1042-library-set-entry-ebcdic.md) | MF 库例程：SET TO ENTRY 与 EBCDIC | 待合并 | 0.1 h | 0 h | 0.1 h | 23.1 h | 23.2 h | 23.1 h |  |
| [T1112](tasks/T1112-library-number-in-item-ebcdic.md) | EBCDIC 下按编号调用库例程取错 | 待合并 | 0 h | 0.1 h | 0.1 h | 23.2 h | 23.3 h | 23.1 h | T1042 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0614](tasks/T0614-hitachi-execution-rules.md) | 日立执行规则 | 未开始 | 8 h | 0 h | 8 h | 15.3 h | 23.3 h | 15.3 h |  |
| [T1118](tasks/T1118-java-first-program-without-parameters.md) | Java：首个程序缺少参数时应停止 | 进行中 | 4 h | 0 h | 4 h | 19.3 h | 23.3 h | 19.3 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | 未开始 | 2.5 h | 0 h | 2.5 h | 20.8 h | 23.3 h | 20.8 h |  |
| [T0964](tasks/T0964-mf-points-settled-by-examples.md) | MF 示例已说明的未定点 | 进行中 | 2.4 h | 0 h | 2.4 h | 20.9 h | 23.3 h | 20.9 h |  |
| [T0872](tasks/T0872-audit-plan.md) | 补查总计划 | 进行中 | 2 h | 0 h | 2 h | 21.3 h | 23.3 h | 21.3 h |  |
| [T1017](tasks/T1017-mf-refmod-behind-linkage-item.md) | MF：LINKAGE 项之后的部分引用被拒绝 | 进行中 | 1.5 h | 0 h | 1.5 h | 21.8 h | 23.3 h | 21.8 h |  |
| [T0739](tasks/T0739-openesql-odbc-rest.md) | ODBC 其余写法 | 未开始 | 1.4 h | 0 h | 1.4 h | 21.9 h | 23.3 h | 21.9 h |  |
| [T0992](tasks/T0992-mf-names-with-hash-inside.md) | MF：名字中间有 # 的数据项 | 审查或修改 | 0.6 h | 0 h | 0.6 h | 22.7 h | 23.3 h | 22.7 h |  |
| [T1129](tasks/T1129-windows-run-of-294.md) | Windows：Java 发现不了索引文件被删后重建 | 卡住 | 0.6 h | 0 h | 0.6 h | 22.7 h | 23.3 h | 22.7 h |  |
| [T0651](tasks/T0651-mf-input-twice-exclusive.md) | 同一文件打开两次 | 未开始 | 0.5 h | 0 h | 0.5 h | 22.8 h | 23.3 h | 22.8 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | 未开始 | 0.5 h | 0 h | 0.5 h | 22.8 h | 23.3 h | 22.8 h |  |
| [T0665](tasks/T0665-mask-passwords-other-sql.md) | SQL 里的密码遮盖 | 卡住 | 0.4 h | 0 h | 0.4 h | 22.9 h | 23.3 h | 22.9 h |  |
| [T0816](tasks/T0816-dbspace-level-8.md) | DBSPACE | 未开始 | 0.3 h | 0 h | 0.3 h | 23 h | 23.3 h | 23 h |  |
| [T0849](tasks/T0849-mf-bit-operator-names-before-12.md) | B-AND 等作数据名 | 未开始 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0901](tasks/T0901-audit-opentp1-openesql.md) | 补查：OpenTP1、OpenESQL | 卡住 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0907](tasks/T0907-plsql-interpreter-with-connect.md) | PL/SQL 解释器连数据库 | 卡住 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0931](tasks/T0931-pool-shared-builds.md) | 机器池：减少重复编译 | 进行中 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0970](tasks/T0970-openesql-sql-type-forms.md) | OpenESQL 的 SQL TYPE 各形式 | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0971](tasks/T0971-procobol-forms-of-examples.md) | Pro*COBOL 示例写法被拒绝 | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T1022](tasks/T1022-mf-library-byte-files.md) | MF 库例程：字节流文件 | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0758](tasks/T0758-java-long-sql-literals.md) | 超长 SQL 的 Java 翻译 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0928](tasks/T0928-mf-class-conditions-refused.md) | MF 被拒绝的条件写法 | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0945](tasks/T0945-mf-numeric-more.md) | MF 数值遗留 4 项 | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0972](tasks/T0972-openesql-forms-of-examples.md) | OpenESQL 示例写法被拒绝 | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T1006](tasks/T1006-mf-binlit-acusync-current-date.md) | MF：3 个指令的结果未实现 | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T1007](tasks/T1007-procobol-ref-data-address.md) | Pro*COBOL：REF DATA 参数地址 | 卡住 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T1012](tasks/T1012-odo-in-table-element-overflow.md) | IBM ODO crash in a table element | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T1023](tasks/T1023-mf-library-file-system.md) | MF 库例程：文件与目录 | 待合并 | 0.2 h | 0 h | 0.2 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0691](tasks/T0691-rules-as-data-no-dialect-names.md) | 方言判断改成规则 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.1 h | 23.3 h | 23.1 h |  |
| [T0789](tasks/T0789-mf-bit-expressions.md) | USAGE BIT 其余部分 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0910](tasks/T0910-opentp1-two-runs-rest.md) | OpenTP1 双进程文件收尾 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0937](tasks/T0937-char-host-tables-over-2000.md) | CHAR 宿主表超 2000 字符 | 卡住 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1036](tasks/T1036-for-n-current-of.md) | Pro*COBOL：FOR 与 CURRENT OF 并用 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1075](tasks/T1075-settled-points-c-empty-sort-use.md) | MF：两处已查明的行为 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1130](tasks/T1130-generate-report-one-detail.md) | GENERATE 报表名时漏加 SUM 合计 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0960](tasks/T0960-java-position-of-errors.md) | Java 错误位置与 run 不同 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1052](tasks/T1052-opentp1-tx-calls-forbidden.md) | OpenTP1：不允许的 TX 调用返回成功 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0952](tasks/T0952-pipe-left-open.md) | 未关闭的管道丢失提示 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1088](tasks/T1088-procobol-host-table-in-and-out.md) | Pro*COBOL：数组同时作 IN/OUT 参数被拒绝 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1119](tasks/T1119-external-redefines-longer-panic.md) | EXTERNAL 记录被更长的 REDEFINES 时崩溃 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1120](tasks/T1120-endless-recursion-abort.md) | 无限递归时崩溃而不是报错 | 进行中 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0908](tasks/T0908-picx-varchar2-last-bytes.md) | 最长字符变量的末尾字节 | 卡住 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1004](tasks/T1004-mf-value-zero-edited.md) | MF：编辑项的 VALUE ZERO | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1016](tasks/T1016-guide-samples-test-passes-empty.md) | 指南示例测试空跑也算通过 | 待合并 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1073](tasks/T1073-copy-replacing-hash-name.md) | MF：COPY REPLACING 换成 #名字被拒 | 卡住 | 0.1 h | 0 h | 0.1 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0876](tasks/T0876-foreign-or-unreadable-side-file.md) | 外来或读不了的记录文件 | 待合并 | 0 h | 0 h | 0 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0669](tasks/T0669-binary-sizes-follow-up.md) | 二进制大小 | 卡住 | 0 h | 0 h | 0 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0627](tasks/T0627-oracle-insert-set-by-name.md) | INSERT ... SET | 卡住 | 0 h | 0 h | 0 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1128](tasks/T1128-mf-level78-in-condition-value.md) | 条件名 VALUE 用 78 级常量被拒 | 待合并 | 0 h | 0 h | 0 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T1094](tasks/T1094-flaky-test-folder-lock.md) | 偶发失败的测试（文件锁） | 待合并 | 0 h | 0 h | 0 h | 23.2 h | 23.3 h | 23.2 h |  |
| [T0598](tasks/T0598-mf-rm-files.md) | RM 状态码和锁 | 待合并 | 0 h | 0 h | 0 h | 23.3 h | 23.3 h | 23.3 h |  |
| [T0694](tasks/T0694-mf-interop-rm-sequential.md) | INTEROP=RM | 待合并 | 0 h | 0 h | 0 h | 23.3 h | 23.3 h | 23.3 h |  |
| [T0929](tasks/T0929-mf-perform-type-section-end.md) | MF PERFORM-TYPE 节末尾规则 | 审查或修改 | 0 h | 0 h | 0 h | 23.3 h | 23.3 h | 23.3 h |  |
| [T0991](tasks/T0991-mf-accept-time-out.md) | MF：ACCEPT 的 TIME-OUT | 待合并 | 0 h | 0 h | 0 h | 23.3 h | 23.3 h | 23.3 h |  |
| [T1107](tasks/T1107-mf-inherits-with-data.md) | INHERITS WITH DATA 找不到数据 | 进行中 | 0 h | 0 h | 0 h | 23.3 h | 23.3 h | 23.3 h |  |
