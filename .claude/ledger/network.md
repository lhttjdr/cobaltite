# AOV 和 AOE（2026-12-30 04:28）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** CALL 同名参数、CHAIN（0.2 h） → MF：UNIX 上程序名区分大小写（6 h） → MF CASE：检查与数据流用同一规则（3 h） → MF CASE：按级别与平台的默认值（3 h），共 **12.2 h**。
- 未完成 55 个，剩余估计 165.2 h；有先后关系的 31 个，独立的 24 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0997](tasks/T0997-mf-case-default-unix.md) | MF：UNIX 上程序名区分大小写 | 进行中 | 6 h | 0.2 h | 6.2 h | 0.2 h | 6.2 h | **0** | T0886 |
| [T1149](tasks/T1149-mf-case-graph-lint.md) | MF CASE：检查与数据流用同一规则 | 未开始 | 3 h | 6.2 h | 9.2 h | 6.2 h | 9.2 h | **0** | T0997 |
| [T1150](tasks/T1150-mf-case-default-by-level.md) | MF CASE：按级别与平台的默认值 | 未开始 | 3 h | 9.2 h | 12.2 h | 9.2 h | 12.2 h | **0** | T0997, T1149 |
| [T0886](tasks/T0886-call-unsettled-and-forms.md) | CALL 同名参数、CHAIN | 审查或修改 | 0.2 h | 0 h | 0.2 h | 0 h | 0.2 h | **0** |  |
| [T1108](tasks/T1108-mf-data-valid-refused-rest.md) | 数据描述：合法写法被拒（其余） | 未开始 | 3.2 h | 6.2 h | 9.4 h | 7.5 h | 10.7 h | 1.3 h | T0997 |
| [T1160](tasks/T1160-program-pointer-defects.md) | 程序指针：Java 找错同名程序、库例程地址不报 | 未开始 | 1.5 h | 9.4 h | 10.9 h | 10.7 h | 12.2 h | 1.3 h | T1108 |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | 未开始 | 5 h | 5.8 h | 10.8 h | 7.2 h | 12.2 h | 1.3 h | T1047 |
| [T0966](tasks/T0966-mf-function-id.md) | MF 自定义函数 FUNCTION-ID | 审查或修改 | 0.8 h | 0 h | 0.8 h | 1.4 h | 2.2 h | 1.4 h |  |
| [T1047](tasks/T1047-mf-user-functions-b.md) | MF 自定义函数：递归与 Java | 未开始 | 5 h | 0.8 h | 5.8 h | 2.2 h | 7.2 h | 1.4 h | T0966 |
| [T1126](tasks/T1126-root-evaluate-when.md) | 根源：下标求值时机不统一 | 进行中 | 0.2 h | 0 h | 0.2 h | 3.8 h | 4.1 h | 3.8 h |  |
| [T1127](tasks/T1127-root-same-storage.md) | 根源：重叠判断分散在 8 处 | 审查或修改 | 2.1 h | 0.2 h | 2.3 h | 4.1 h | 6.2 h | 3.8 h | T1126, T1017 |
| [T1156](tasks/T1156-shared-storage-rest.md) | 根源：重叠判断统一（其余步骤） | 未开始 | 6 h | 2.3 h | 8.3 h | 6.2 h | 12.2 h | 3.8 h | T1127, T1126 |
| [T1009](tasks/T1009-mf-cbl-alloc-mem.md) | MF：内存分配库例程 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 3.8 h | 3.9 h | 3.8 h |  |
| [T1017](tasks/T1017-mf-refmod-behind-linkage-item.md) | MF：LINKAGE 项之后的部分引用被拒绝 | 进行中 | 0.2 h | 0.1 h | 0.2 h | 3.9 h | 4.1 h | 3.8 h | T1009 |
| [T1134](tasks/T1134-mf-chain.md) | MF：CHAIN 语句 | 未开始 | 8 h | 0.2 h | 8.2 h | 4.2 h | 12.2 h | 4 h | T0886 |
| [T1143](tasks/T1143-mf-function-id-forms.md) | MF 自定义函数：其余写法 | 未开始 | 7 h | 0.8 h | 7.8 h | 5.2 h | 12.2 h | 4.4 h | T0966 |
| [T1063](tasks/T1063-mf-data-invalid-accepted.md) | 数据描述：非法写法未报 | 进行中 | 2.1 h | 0 h | 2.1 h | 5.1 h | 7.2 h | 5.1 h |  |
| [T1158](tasks/T1158-mf-forbidden-data-2.md) | MF 手册禁止的数据写法：其余步骤 | 未开始 | 5 h | 2.1 h | 7.1 h | 7.2 h | 12.2 h | 5.1 h | T1063 |
| [T1142](tasks/T1142-mf-function-id-order.md) | MF 自定义函数：求值顺序 | 未开始 | 5 h | 0.8 h | 5.8 h | 7.2 h | 12.2 h | 6.4 h | T0966 |
| [T1132](tasks/T1132-graph-causes-left-in-known.md) | 数据流图：清单里剩下的缺失 | 进行中 | 2.8 h | 0.2 h | 3 h | 6.6 h | 9.4 h | 6.4 h | T1017, T0886 |
| [T1123](tasks/T1123-root-graph-reads-writes.md) | 根源：流程图自带一份读写表 | 未开始 | 2.8 h | 3 h | 5.8 h | 9.4 h | 12.2 h | 6.4 h | T1132 |
| [T1139](tasks/T1139-storage-given-away.md) | 分析：交出去的存储跟踪到底 | 未开始 | 5 h | 0.2 h | 5.2 h | 7.2 h | 12.2 h | 6.9 h | T1017 |
| [T1144](tasks/T1144-mf-function-id-conditions-receivers.md) | MF 自定义函数：条件与接收方下标 | 未开始 | 4 h | 0.8 h | 4.8 h | 8.2 h | 12.2 h | 7.4 h | T0966, T1126 |
| [T1135](tasks/T1135-java-linkage-with-address.md) | Java：被调用程序中的地址项 | 未开始 | 4 h | 0.2 h | 4.2 h | 8.2 h | 12.2 h | 7.9 h | T1009, T1017 |
| [T1141](tasks/T1141-lengths-of-mq-dli-opentp1.md) | MQ、DL/I、OpenTP1：只检查实际用到的字节 | 未开始 | 3 h | 0.1 h | 3.1 h | 9.2 h | 12.2 h | 9.1 h | T1009 |
| [T1137](tasks/T1137-initialize-subscripts.md) | INITIALIZE 下标在被改内容内 | 进行中 | 2.4 h | 0.2 h | 2.7 h | 9.7 h | 12.2 h | 9.5 h | T1126 |
| [T1140](tasks/T1140-set-address-of-redefining-item.md) | SET ADDRESS OF 带 REDEFINES 的项 | 未开始 | 2 h | 0.2 h | 2.2 h | 10.2 h | 12.2 h | 10 h | T0886 |
| [T0964](tasks/T0964-mf-points-settled-by-examples.md) | MF 示例已说明的未定点 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 10.2 h | 10.3 h | 10.2 h | T1163 |
| [T1163](tasks/T1163-copy-missing-inside-entry.md) | 描述中的 COPY 缺文件仍执行 | 待合并 | 0 h | 0 h | 0 h | 10.2 h | 10.2 h | 10.2 h |  |
| [T1165](tasks/T1165-procobol-entry-goes-on-in-copybook.md) | Pro*COBOL：描述写到 COPY 里的宿主变量未报错 | 进行中 | 1.9 h | 0.1 h | 2 h | 10.3 h | 12.2 h | 10.2 h | T0964 |
| [T1118](tasks/T1118-java-first-program-without-parameters.md) | Java：首个程序缺少参数时应停止 | 审查或修改 | 0.1 h | 0.2 h | 0.3 h | 12.1 h | 12.2 h | 11.8 h | T1126 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0466](tasks/T0466-cobol2002-national.md) | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | 未开始 | 10 h | 0 h | 10 h | 2.2 h | 12.2 h | 2.2 h |  |
| [T0614](tasks/T0614-hitachi-execution-rules.md) | 日立执行规则 | 未开始 | 8 h | 0 h | 8 h | 4.2 h | 12.2 h | 4.2 h |  |
| [T1145](tasks/T1145-mf-any-length.md) | MF：ANY LENGTH | 未开始 | 8 h | 0 h | 8 h | 4.2 h | 12.2 h | 4.2 h |  |
| [T1125](tasks/T1125-root-java-checks.md) | 根源：Java 的检查靠手写重复 | 进行中 | 7.2 h | 0 h | 7.2 h | 5 h | 12.2 h | 5 h |  |
| [T1146](tasks/T1146-mf-external-floating-point.md) | MF：外部浮点数据 | 未开始 | 6 h | 0 h | 6 h | 6.2 h | 12.2 h | 6.2 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | 未开始 | 5 h | 0 h | 5 h | 7.2 h | 12.2 h | 7.2 h |  |
| [T0048](tasks/T0048-ibm-record-area-rest.md) | IBM: rest of the record area through pointers, and after a failed READ | 未开始 | 4 h | 0 h | 4 h | 8.2 h | 12.2 h | 8.2 h |  |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 未开始 | 4 h | 0 h | 4 h | 8.2 h | 12.2 h | 8.2 h |  |
| [T1155](tasks/T1155-mf-points-with-reach.md) | 影响面大的未定点 | 未开始 | 4 h | 0 h | 4 h | 8.2 h | 12.2 h | 8.2 h |  |
| [T0739](tasks/T0739-openesql-odbc-rest.md) | ODBC 其余写法 | 进行中 | 3.6 h | 0 h | 3.6 h | 8.6 h | 12.2 h | 8.6 h |  |
| [T1152](tasks/T1152-mf-exec-text-name.md) | MF：EXEC 文本名 | 未开始 | 3 h | 0 h | 3 h | 9.2 h | 12.2 h | 9.2 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | 未开始 | 2.5 h | 0 h | 2.5 h | 9.7 h | 12.2 h | 9.7 h |  |
| [T1151](tasks/T1151-mf-external-as-case.md) | MF：EXTERNAL 名称大小写 | 未开始 | 1.5 h | 0 h | 1.5 h | 10.7 h | 12.2 h | 10.7 h |  |
| [T1169](tasks/T1169-mf-class-control-first.md) | CLASS-CONTROL 在最前：什么都不执行也不报 | 进行中 | 1.5 h | 0 h | 1.5 h | 10.7 h | 12.2 h | 10.7 h |  |
| [T1170](tasks/T1170-mf-screen-group-blank-when-zero.md) | MF 画面：组项目的 BLANK WHEN ZERO 被忽略 | 未开始 | 1.5 h | 0 h | 1.5 h | 10.7 h | 12.2 h | 10.7 h |  |
| [T0374](tasks/T0374-mf-xml-version-rule.md) | MF XML/JSON behaviour that differs by version (GUID-EA039140): a rule, not a UB point (was UXJ026) | 未开始 | 1 h | 0 h | 1 h | 11.2 h | 12.2 h | 11.2 h |  |
| [T1161](tasks/T1161-graph-call-of-nested-elsewhere.md) | 图：CALL 错连到别的文件里的嵌套程序 | 未开始 | 1 h | 0 h | 1 h | 11.2 h | 12.2 h | 11.2 h |  |
| [T0651](tasks/T0651-mf-input-twice-exclusive.md) | 同一文件打开两次 | 未开始 | 0.5 h | 0 h | 0.5 h | 11.7 h | 12.2 h | 11.7 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | 未开始 | 0.5 h | 0 h | 0.5 h | 11.7 h | 12.2 h | 11.7 h |  |
| [T0665](tasks/T0665-mask-passwords-other-sql.md) | SQL 里的密码遮盖 | 卡住 | 0.4 h | 0 h | 0.4 h | 11.8 h | 12.2 h | 11.8 h |  |
| [T0816](tasks/T0816-dbspace-level-8.md) | DBSPACE | 未开始 | 0.3 h | 0 h | 0.3 h | 11.9 h | 12.2 h | 11.9 h |  |
| [T0931](tasks/T0931-pool-shared-builds.md) | 机器池：减少重复编译 | 进行中 | 0.2 h | 0 h | 0.2 h | 12 h | 12.2 h | 12 h |  |
| [T1166](tasks/T1166-separator-comma-after-picture.md) | PIC 后的分隔逗号被当成图形 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 12.1 h | 12.2 h | 12.1 h |  |
| [T1138](tasks/T1138-windows-two-tests.md) | Windows 两个测试失败 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 12.1 h | 12.2 h | 12.1 h |  |
