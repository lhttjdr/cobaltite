# 与早期 Cobaltite 不同的结果

本文是英文版 [`docs/using/other-results.md`](../../using/other-results.md) 的翻译，以英文版为准。

哪些程序计算、写出或显示的内容与早期 Cobaltite 不同，以及应该怎么做。

相关：[文件中的语义规则](../execution/semantic-rules.md) · [翻译为 Java](../translation/java.md) · [文档目录](../README.md#文档目录)

| 受影响的程序 | 早期 Cobaltite | 现在 | 怎么做 |
| --- | --- | --- | --- |
| Micro Focus：带 `LOCAL-STORAGE SECTION` 的程序调用自身，并用 ALTER 修改 GO TO | 一次调用的修改会被其他调用看到 | 每次调用从原样的 GO TO 开始，内层调用返回后仍有自己的修改。[详情](control-flow.md#早期构建与现在的结果) | 无需处理 |
| Micro Focus：同上，在独立段（50 及以上）中 | 内层调用之后修改丢失 | 修改仍在 | 无需处理 |
| Micro Focus：方法中的 ALTER，在 `run` 和编译后的程序中 | 修改保留到下一次 INVOKE | 每次 INVOKE 都从原样的 GO TO 开始 | 把状态保存在对象的数据项中 |
| IBM：带 `RECURSIVE` 的程序或方法中的 ALTER | 可以运行 | 运行前拒绝。[详情](control-flow.md#ibm-拒绝的-alter) | 用 `LOCAL-STORAGE` 中的数据项写 `GO TO … DEPENDING ON`，或用 `IF` |
| 带 `LOCAL-STORAGE SECTION` 的 Micro Focus、带 `RECURSIVE` 的 IBM：`LOCAL-STORAGE` 或 `LINKAGE` 中表的索引在一次 CALL 中 SET，在下一次 CALL 中使用（run、编译后的程序、Java，退出状态相同） | 保留其值 | 在 `SEARCH` 处停止（状态 3），在下标超出表时停止（运行时错误：Micro Focus 为 255，Windows 上为 32，其他方言为 3；带 `NOBOUND` 时为 3）；其他使用给出警告，数值也与以前不同。[详情](calls.md#local-storage-或-linkage-中表的索引) | 每次 CALL 开始时 `SET` 该索引，或把数值保存到 `WORKING-STORAGE` 中 |
| 同样的程序，在第一次 CALL 的第一次 `SET` 之前使用这样的索引（run、编译后的程序、Java） | `SEARCH` 执行 `AT END`（Micro Focus）或在 `WHEN` 处停止（IBM）；其他使用不提示地继续 | `SEARCH` 以该消息停止（状态 3）；其他使用给出警告；带 `OLDINDEX` 时，表内的下标给出警告并继续。[详情](calls.md#local-storage-或-linkage-中表的索引) | 同上 |
| GnuCOBOL 和 ISO 1985：`LOCAL-STORAGE` 中表的索引在一次 CALL 中 SET，在下一次 CALL 中使用 | 保留其值 | 每次 CALL 开始时为 1，与 cobc 3.2 相同；不给出任何提示。[详情](calls.md#local-storage-或-linkage-中表的索引) | 每次 CALL 开始时 `SET` 该索引，或把数值保存到 `WORKING-STORAGE` 中 |
| RM/COBOL、Hitachi、Fujitsu、ACUCOBOL-GT、NonStop 以及 ISO 2002 及以后：`LOCAL-STORAGE` 中表的索引在一次 CALL 中 SET，在下一次 CALL 中使用 | 保留其值 | 在内置规则下不运行带 CALL 的程序：RM/COBOL 拒绝 CALL，Hitachi 和 Fujitsu 缺少运行规则，其他方言需要 `--rules`；由所给的规则决定数值以及是否给出提示。[详情](calls.md#local-storage-或-linkage-中表的索引) | 使用 `--rules` 时，每次 CALL 开始时 `SET` 该索引，或不要依赖这些字节 |
| Micro Focus 和 IBM：调用自身的程序或方法，在 CALL 之后使用这种表的索引 | 得到内层 CALL 的索引 | 有自己的索引 | 无需处理 |
| 同上，在 CALL 外部有 `PERFORM … TIMES`，在 `run` 和编译后的程序中 | 在内层 CALL 的一轮之后结束 | 所有轮都执行 | 无需处理 |
| Micro Focus：同上，在一个表达式中用两个节作函数，或一个节调用自身，在 `run` 和编译后的程序中 | 得到内层 CALL 的结果或参数 | 有自己的结果或参数 | 无需处理 |
| GnuCOBOL：没有 88 级的 `PIC X(n) COMP-5` 数据项 | `MOVE 65` 存入字符 `65`，`DISPLAY` 显示它们；`CORRESPONDING` 跳过这一对；向它 `MOVE` 组项传送字符 | 与 cobc 3.2 相同，为数字：`MOVE 65` 存入 X"4100"，`DISPLAY` 显示 00065；`CORRESPONDING` 加上这一对；向它 `MOVE` 组项传送其字节。[详情](#gnucobolpic-xn-comp-5-是数字) | 早期 Cobaltite 写出的文件需要转换：用 `PIC X(n)` 描述旧记录并逐项移到新项，然后重新写入记录 |
| GnuCOBOL：无符号计数器减到负数：`COMP-5`、`BINARY-SHORT UNSIGNED` 等，使用 `GC,GC+MF`、`GC,GC+IBM` 或 `GC,GC+MVS` 的 `COMP`，以及任何规则集下 `PERFORM VARYING` 中的 `COMP` | 结果为 1，等待数字超过起点的循环永远不会结束 | 与 cobc 3.2 相同，为 65535；循环会结束。[详情](#gnucobol-向二进制数据项加一个整数) | 用 `COMPUTE N = N - 1` 保持原来的结果；或用 `S` 描述数据项 |
| GnuCOBOL：计数到 PICTURE 最大值的 `PERFORM VARYING N`：`UNTIL N > 99`、`N PIC 99 COMP`；`GC`、`GC,GC+ACU` 或 `GC,GC+RM` 下的 `COMP-4` 和 `BINARY` 也一样 | 99 之后变为 0，循环永远不会结束 | 与 cobc 3.2 相同，N 为 100，循环结束；`DISPLAY` 在 `GC` 下显示 00，在 `GC,GC+RM` 和 `GC,GC+BS2000` 下显示 00100；`MOVE` 到更大的数据项得到 100 | 无需处理 |
| `-std=bs2000`，以前建议使用 `GC,GC+MVS` | `COMP` 超出 PICTURE 时保留其字节，`PERFORM` 按大型机的方式结束 | 改用 `GC,GC+BS2000`：它像 cobc 一样把 `COMP` 截到 PICTURE，并采用 `-std=default` 的 `PERFORM`。现在使用 `GC,GC+MVS` 时，减到负数的 `COMP` 数据项为 65535 | 写 `GC,GC+BS2000` |
| 使用 `GC` 或 `GC,GC+ACU` 的 GnuCOBOL：[字节中的数超出 PICTURE 的 `COMP`、`COMP-4` 或 `BINARY` 项的 `DISPLAY`](#gnucobol-向二进制数据项加一个整数) | 显示字节的全部数字，不只是 PICTURE 的数字 | 与 cobc 3.2 相同，只显示 PICTURE 的最后几位：`PIC 9(4) COMP` 的 65535 显示为 `5535` | 需要全部数字时使用更大的 PICTURE，或先 `MOVE` 到 `9(6)` |
| GnuCOBOL、IBM 和 ISO 1985：[字节中的数超出 PICTURE 的 `COMP-5` 项的 `JSON GENERATE` 和 `XML GENERATE`](#gnucobol-向二进制数据项加一个整数) | 写出字节的全部数字：65535 | 写出 PICTURE 的数字，与 cobc 3.2 相同：5535；Java 也如此 | 需要全部数字时使用更大的 PICTURE |
| GnuCOBOL 和 ISO 1985：指数小于 10 的 `COMP-1` 或 `COMP-2` 的 `DISPLAY` | `1.2345679E+08`、`9.9999997E-06` | 与 cobc 3.2 相同（实测），为 `1.2345679E+8`、`9.9999997E-6` | 无需处理；若记录或比较期望补零的指数，则相应修改 |
| GnuCOBOL：`ADD` 或 `SUBTRACT` 中大于 2147483647 的 4 字节无符号操作数 | 数字本身 | 与 cobc 3.2 相同，为该数减 4294967296 | 用 `COMPUTE`，或 `PIC 9(10)` 的操作数 |
| IBM 大型机方言：[中间结果超过 30 位](#中间结果超过-30-位)，`ARITH(EXTEND)` 时超过 31 位 | 执行 `ON SIZE ERROR`，或运行停止；Java 按全部位数计算 | 丢掉最前面的位，给出警告，运行继续 | 改变运算的顺序 |
| IBM 大型机方言的 Java：[商超过 30 位的 `DIVIDE … REMAINDER`](#中间结果超过-30-位) | 执行 `ON SIZE ERROR`；没有该短语时没有警告，某些情况下余数不同 | 与 `run` 相同，丢掉商最前面的位，给出警告 | 事先检查商是否放得下，并重新翻译 |
| GnuCOBOL：文件没有为此打开时，[`WRITE` 或 `REWRITE` 过短的记录，或 `REWRITE` 过长的记录](#过短或过长的记录) | 状态 44 | `WRITE` 为 48，`REWRITE` 为 49，没有先 `READ` 的 `REWRITE` 为 43 | 也要检查这些状态 |
| GnuCOBOL：[字面量中的制表符](#gnucobol-字面量中的制表符) | 字面量中是制表符 X"09" | 是到下一个制表位为止的空格，与 cobc 3.2 相同：字符不同，长度也常常不同 | 需要制表符时写 `X"09"`；重新编译和翻译 |
| 其他所有方言：同样的情况，以及 `WRITE` 过长的记录 | 状态 44 | 运行在该处以 `UFI056` 停止 | 先打开文件，或用 `--unspecified UFI056=unguaranteed` 接受 GnuCOBOL 的状态 |
| IBM、ISO 1985 和 Micro Focus：[`STRING`、`UNSTRING` 或 `INSPECT TALLYING` 改变自己操作数的下标](string-subscripts.md) | 部分操作数使用改变后的下标 | 全部使用语句执行前的下标 | 需要改变后的下标时，用两条语句 |
| 所有方言：向多个数据项的 [`MOVE`](move-subscripts.md) 改变了发送项的下标或发送项本身 | 其后另一种类的接收项（如组）得到改变后的下标所指的元素 | 全部得到语句执行前的发送项。对 GnuCOBOL，没有下标也没有引用修改的发送项对每个接收项重新读取 | 需要改变后的内容时，用两条语句 |
| IBM、ISO 1985、Micro Focus 和 RM/COBOL：带 [`CORRESPONDING` 的 `MOVE`、`ADD` 或 `SUBTRACT`](move-subscripts.md#corresponding)，其中一对改变了组的下标 | 下一对使用另一个元素 | 所有各对都使用语句执行前的元素 | 为每一对写一条语句 |
| IBM、ISO 1985、RM/COBOL 和 Micro Focus：改变自己操作数下标的 [`INITIALIZE`](move-subscripts.md#initialize) | 后面的项使用改变后的下标 | 全部使用语句执行前的下标；如果会用到它而它无效，运行停止 | 需要改变后的下标时，为每个项各写一条 `INITIALIZE` |
| IBM（Enterprise COBOL 6.4 第 470 页）、ISO 1985（ANSI X3.23-1985 VI-128）、Micro Focus（HRLHLHPDFC03）、RM/COBOL（RM/COBOL 12 第 195、423 页）和 Hitachi（ISO/IEC FCD 1989:2001 第 549 页）：[对多个索引名或索引数据项的 `SET`](move-subscripts.md#set)，或 `UP BY`、`DOWN BY`，其中前面的接收项改变了发送项或其下标，例如 `SET JX IX TO TI(JX)` | 后面的接收项得到改变后的下标所指的值 | 全部得到语句执行前的值 | 需要改变后的值时，为每个接收项各写一条 `SET` |
| IBM：[对多个指针的 `SET`](move-subscripts.md#set)；IBM 和 Micro Focus：对多个对象引用的 `SET`，其中前面的一个位于后面接收项的下标的存储中 | 后面的接收项用改变后的下标确定 | 用语句执行前的下标确定 | 同上 |
| IBM 和 Micro Focus：[共用存储的两个数据项之间的 `SET`](overlapping-operands.md#set-共用存储时)，例如把指针设到重定义它的指针 | 继续运行 | 运行停止，规则点为 `URR061` | 给其中一个单独的存储，或接受该规则点 |
| IBM、Micro Focus 和 ISO 1985：内含程序[再次描述外围程序的 `EXTERNAL` 记录或文件](#同一存储的两个名称)，而 `INITIALIZE … REPLACING` 或 `UNSTRING` 的第一个接收项用另一个名称充当下一个接收项的下标 | 设置新下标的元素 `T (4)` | 设置语句之前的下标的元素 `T (1)`，与只用一个名称时相同 | 无需处理。如果需要另一个元素，请写成两条语句 |
| 同样的程序，IBM 和 Micro Focus：[用一个名称读取该项、用另一个名称改变它](#同一存储的两个名称)的语句，例如 `MOVE K TO N` | 可以运行 | 运行停止，规则点为 `URR061` | 在两者之间使用单独的项，或接受该规则点 |
| IBM、Micro Focus 和 ISO 1985：内含程序[再次描述外围程序的 `EXTERNAL` 记录或文件](#同一存储的两个名称)，而 `MOVE T (K) TO N G1` 的第一个接收项改变发送项的下标 `K`，第二个接收项是组项 | 对组项重新求发送项：`33` 然后 `35`，或下标为 0 | 在第一个接收项之前只求一次发送项：两次 `33` | 无需处理 |
| Micro Focus 和 `TRUNC"ACU"`（`DIALECT"ACU"` 也会设置它）：内含程序[再次描述外围程序的 `EXTERNAL` 记录或文件](#同一存储的两个名称)，而对记录中的 `COMP-5` 项和同一记录中的另一个项执行 `MOVE`，例如 `MOVE 1234 TO K N` | 可以运行：两个描述是两条记录 | 运行前拒绝：`not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them`；只用一个描述时，该程序以前也已被拒绝 | 写成两条语句，把 `COMP-5` 项放在单独的 `MOVE` 中 |
| RM/COBOL：内含程序[再次描述外围程序的 `EXTERNAL` 记录或文件](#同一存储的两个名称) | `EXTERNAL` 记录以前就被拒绝，因为 RM/COBOL 用其填充字符填充它（User's Guide 第 2 版第 205、367 页）；`EXTERNAL` 文件需要 RM/COBOL 所没有的文件规则 | 运行前拒绝，与以前相同；在 `EXTERNAL` 文件的接收项同时是下一个接收项下标的 `UNSTRING` 中，运行还会指出 RM/COBOL 所没有的规则 `run.string-subscripts` | 无需处理；RM/COBOL 还没有文件和 `run.string-subscripts` 的规则 |
| Micro Focus：[`SAME AREA`](#同一存储的两个名称) 中某个文件的记录曾传给 `CALL`，而该子句中另一个文件的记录与会调用程序的函数并列 | 可以运行，值取决于求值次序 | 运行前拒绝 | 先 `MOVE` 函数的结果 |
| 使用 `SAME AREA` 的 Micro Focus，以及对索引或相对文件使用 `SAME AREA` 的 IBM：对[读取一个文件的记录并改变另一个文件的记录的语句](#同一存储的两个名称)执行 `check` 和 `lint` | 不作提示，尽管运行在该处停止 | 警告 `check.storage.shared`；退出状态仍为 0 | 在两者之间使用单独的项 |
| 使用 `SAME AREA` 的 Micro Focus 和 RM/COBOL，以及对索引或相对文件使用 `SAME AREA` 的 IBM：没有语句使用的项，但其字节与[另一个文件的记录](#同一存储的两个名称)中被使用的项相同，对它执行 `lint` | `DAT010`，从未引用 | 不再提示，与 `SAME RECORD AREA` 相同 | 无需处理 |
| GnuCOBOL：`MOVE P(I) TO N G`，把带下标、符号无效（如 `12A`）的 `USAGE DISPLAY` 数字送入多个数据项 | `P(I)` 中的符号也被改为有效 | `P(I)` 保持不变，与 cobc 3.2 相同；`G` 仍得到有效的数字 | 如果要改正 `P(I)`，先写 `MOVE P(I) TO N`，再写 `MOVE P(I) TO G` |
| 使用 `URR061=unguaranteed` 的 IBM：向多个数据项的 [`MOVE`](overlapping-operands.md#按步骤的顺序继续运行)，其中一个已经改变了发送项，后面的一个从发送项内部开始 | 后面的接收项得到语句已经放在那里的内容 | 得到语句执行前的发送项 | 无需处理，或先把发送项送入单独的数据项 |
| GnuCOBOL：[由带小数的数或除法算出的位置](strings-functions.md)，如 `A(W + W:1)` | 对总和截去小数 | 每个操作数和每个商都截去小数，与 cobc 3.2 相同 | 先把位置算到整数项中 |
| GnuCOBOL：对索引文件执行 `REWRITE`，记录会使某个键重复，而程序检查 `FILE STATUS`：`ACCESS SEQUENTIAL` 时在 `READ` 之后改了主键，且另一条记录已有该主键或某个没有 `DUPLICATES` 的备用键；在 Java 中还包括 `ACCESS RANDOM` 或 `DYNAMIC` 时没有记录具有该主键、而另一条记录具有该备用键的情形 | 21 | 22，与 cobc 3.2 相同。`INVALID KEY` 照常执行，记录不变，与以前相同。有一种情形 cobc 的做法不同：另一条记录已有改后的主键，而文件没有备用键，或备用键都带 `DUPLICATES` 时，cobc 给出 22 并丢失刚读取的记录；这里该记录保留 | 程序检查 21 的地方也检查 22，或者写 `INVALID KEY` |
| Java，GnuCOBOL 和 ISO 1985：`READ` [最后一条记录被截断的定长记录顺序文件](../translation/java.md) | 程序以 `reading a whole record of F (…) failed with the status 04`（GnuCOBOL 为 `00`）结束 | 与 `run` 相同，程序继续运行：状态码 04，GnuCOBOL 为 00；下一次 `READ` 到达文件末尾。读到的内容之后是记录区原有的内容 | 重新翻译程序。检查 `FILE STATUS` 是否为 04（ISO 1985），不要使用记录的其余部分：标准称其为未定义 |
| Java：文件已打开，且记录有多种长度，`OCCURS DEPENDING ON` 使 `WRITE` 或 `REWRITE` 的记录比最短的记录还短 | 写出记录，状态 00 | 不写出，状态 44，与 `run` 相同；[Micro Focus 和 IBM 会停止运行](occurs-count.md) | 重新翻译，并重新生成文件 |
| Java，Micro Focus、IBM 或 ISO 1985：对所有记录长度相同且不是打印文件（`LINAGE`、`REPORT` 或 `WRITE … ADVANCING`；Micro Focus 中[两种 `WRITE` 并用的文件](files.md#同时有带和不带-advancing-的-write-的报表)另见该处）的文件，[`WRITE` 或 `REWRITE` 被 `OCCURS DEPENDING ON` 缩短的记录](#java-中短记录的末尾) | 短记录后面是空格 | 是记录区中该处的内容，常常是前一个记录的末尾，与 `run` 相同 | 重新翻译；需要空格时，在填写每个记录之前先传送空格 |
| Java：`DISPLAY … UPON ENVIRONMENT-VALUE` 或 `ENVIRONMENT-NAME` 的 [`ON EXCEPTION` 和 `NOT ON EXCEPTION`](#environment-value-的异常) | Micro Focus：两者都不执行；GnuCOBOL：拒绝 | 执行，与 `run` 相同 | 重新翻译 |
| Java：[`PIC N` 项](#java-中的国家字符)与 `ZERO` 或 `SPACE` 的比较、类别条件、引用修改、`STRING`、`UNSTRING` 和 `INSPECT` | 把字节当作字符 | 每个国家字符是一个位置，与 `run` 相同 | 重新翻译 |
| Java：`AFTER` 的 `FROM` 是带运算符的表达式的 [`PERFORM … VARYING … AFTER`](#java-中-from-为表达式的-after)，如 `AFTER J FROM M + 1` | `J` 的步长错误：循环不结束，或循环的轮次错误 | `J` 按自己的 `BY` 增加，与 `run` 相同 | 重新翻译 |
| Java，IBM、ISO 1985、Micro Focus 和 GnuCOBOL：[`STRING` 或 `UNSTRING` 执行不到某个不存在的操作数](string-subscripts.md#不存在的操作数)，例如 `K` 为 0 时溢出之后的 `E(K)` | 运行停止：`a subscript of E is 0, and has to be from 1 to 3` | 继续运行，与 `run` 相同 | 重新翻译 |
| Java：商的 `PICTURE` 中有 `P` 的 [`DIVIDE … REMAINDER`](#商中有-p-时的余数) | 余数不同 | 按商中实际保存的值求余数 | 重新翻译 |
| Java：作为整体使用的组，其中[一个数字项被另一个项重新定义](#java-中组的初值)，而程序没有使用这两个项的名称 | 组中的这个位置是零 | 是组的 `VALUE` 的字符；没有 `VALUE` 时是没有 `VALUE` 的数据的字节，与 `run` 相同 | 重新翻译 |
| Java：[重新定义较短的项的项](#java-中组的初值)，而程序使用了两者或整个组；以及第一个记录比另一个记录短的文件的记录区 | 较长的项中，第一个项末尾之后的部分开始时是空格 | 是组的 `VALUE` 的末尾；没有 `VALUE` 时是 `run.data-without-value` 的字节（空格或 `DEFAULTBYTE` 的字节；IBM 为 X"00"），GnuCOBOL 为 X"00" | 重新翻译 |
| Micro Focus 和 RM/COBOL（Java 中仅限程序没有使用较短记录的名称，或有 `NOBOUND` 与 `NOBOUNDOPT` 时）：[层级 01 或 77 的记录被较长的记录重新定义](#behind-a-record-of-data)，而程序在设置之前读取第一个记录末尾之后的部分 | 该处是 X"00" | 是 `run.data-without-value` 的字节：空格或 `DEFAULTBYTE` 的字节 | 重新编译和翻译。需要 X"00" 时，先把 `LOW-VALUES` 传送到该部分 |
| Java，使用 `GC+MF`、`GC+ACU` 或 `GC+RM` 规则的 GnuCOBOL：[同样的记录](#behind-a-record-of-data)，而程序使用了两个记录的名称 | 该处是空格 | 是 X"00"，与 `run` 和 cobc 3.2 相同 | 重新翻译。需要空格时，先把空格传送到该部分 |
| Java，规则保留零的符号时（默认 Micro Focus；`run.sign-of-zero`）：[数字项从组的 `VALUE` 得到的带负号的零](#java-中组的初值)，例如 `VALUE "000p"`，组中有 `PIC S9(4)` | 负号丢失，没有消息 | `MOVE` 到另一个数字项时负号一起传送；`MOVE` 到显示符号的编辑项时运行停止（`UAR022`），与 `run` 相同 | 重新翻译。不需要符号时，先对该项执行 `ADD 0` |
| Java，Micro Focus：`DISPLAY` 带 `SIGN … SEPARATE` 的数，而其符号既不是 `+` 也不是 `-`，例如经 `REDEFINES` 或组项得到的空格 | 显示时带 `+`：`+012` | 程序以错误 163 结束，与 `run` 相同。如果各位数字也是空格，例如从未赋值时，三种方式都显示空格并继续运行 | 在那里写入符号，或在 `DISPLAY` 之前用 `IF … NUMERIC` 检查 |
| `run`、编译后的程序和 Java，使用 IBM 大型机方言，或使用 Micro Focus 和 `ARITHMETIC"OSVS"`、`"VSC2"`、`"ENTCOBOL"` 或 `"OS390"`：[同一语句](#商中有-p-时的余数) | 按整个商求余数 | 按商中实际保存的值求余数 | 重新编译和翻译。需要整个商时，把商放入没有 `P` 的项 |
| IBM 大型机方言：带 `ROUNDED` 或商为数字编辑项的[同一语句](#商中有-p-时的余数) | 可以运行 | 运行前拒绝（`UAR026`） | 把商放入没有 `P` 的项，或接受按商中实际保存的值求出的余数 |
| 使用 `REMAINDER"2"` 的 Micro Focus：[同一语句](#商中有-p-时的余数) | 可以运行 | 运行前拒绝（`UAR025`） | 把商放入没有 `P` 的项，或接受按商中实际保存的值求出的余数 |
| 没有预编译器选项的 Micro Focus：`EXEC SQL` 使用[超过 8 字节的二进制宿主变量](input/sql.md#没有-procobol-时超过-8-字节的二进制宿主变量)，如 `PIC S9(19) COMP-5` | 能运行 | 运行之前被拒绝 | 给出预编译器的选项，或改用 `COMP-3` 项再转存 |
| Pro\*COBOL：[有词写在 `REPLACING` 中，或其中有 `COPY` 的 `EXEC SQL` 或 `EXEC ORACLE` 块](input/procobol-options.md#procobol-exec-sql-in-replacing)；以及使用 `USR013=unguaranteed` 时，`REPLACE` 在副本文件上生成的块，或被副本文件中的 `REPLACE` 语句改动的块 | 可以运行 | 运行前拒绝 | 把整个块写在程序中，或写在 `EXEC SQL INCLUDE` 的成员中；针对副本文件中的 `REPLACE`，在它之前写 `REPLACE OFF` |
| 小端规则下的 OpenESQL 或 Db2：[SQLDA 所指的 COMP 项或 COMP 指示变量](input/openesql.md#sqlda-order-of-bytes) | 正确的数字，或 200 这样的指示变量发送值 | 字节颠倒，或 NULL，多数情况下有警告；COMP-5 项现在正确。OpenESQL 在 Server Express 2.0 之前的版本中的 SQLTYPE 448 和 456 及带 8192 的，以及 HiRDB 或没有指定预编译器时的所有这些类型，被拒绝 | 使用 OpenESQL 时给 SQLTYPE 加 8192 或 4096，或把数据项声明为 COMP-5 |
| 使用 Db2 的 `EXEC SQL`：[块中的 `COPY` 语句](input/procobol-options.md#procobol-exec-sql-in-replacing) | 使用副本文件的文本运行 | 运行前拒绝 | 在块中直接写出副本文件的文本 |
| 任何预编译器的 `EXEC SQL`：[块中](input/procobol-options.md#procobol-exec-sql-in-replacing)的 `COPY` 语句缺少副本文件，或没有 `--preprocess`；使用 Pro\*COBOL 时还包括那里的 `-INC` 和 `++INCLUDE` | 可以运行，数据库收到文本 `COPY NOPE.` | 运行前拒绝 | OpenESQL：使用 `--preprocess`，并用 `-I` 给出副本文件的目录；Pro\*COBOL 和 Db2：在块中直接写出文本 |
| Pro\*COBOL：[条目或组被 `REPLACE` 改动的宿主变量](replace.md#exec-sql-中的-replace)，使用 COMP5=YES 时也包括其他二进制项；以及被 `REPLACE` 改动的 `EXEC ORACLE` | 可以运行 | 运行前拒绝（`USR013`） | 按最终内容写出文本；`--unspecified USR013=unguaranteed` 保持原来的结果 |
| Micro Focus、IBM、ISO 1985、Fujitsu、RM/COBOL、ACUCOBOL-GT 和 NonStop：[`REPLACE` 与 `END PROGRAM` 在同一行](replace.md#end-of-replace)，后面还有第二个程序；除 Micro Focus 外，`END PROGRAM` 单独一行时也一样 | 第二个程序也被替换 | `REPLACE` 随其程序结束。由它在那里生成的名字现在没有定义 | 在第二个程序之前重新书写 `REPLACE` |
| IBM、ILE COBOL、GnuCOBOL、Fujitsu、RM/COBOL、NonStop 和 ISO 1985，以及不带 `--dialect` 时：[注释项里的 `COPY`](copybooks.md#注释项里的-copy)，如 `AUTHOR. COPY WHO.` | 复制了其副本，或报告副本找不到 | 这个词是注释的一部分 | 把 `COPY` 写在注释项之后，另起一行，从 A 区开始 |
| 带 `DOSVS` 的 Micro Focus：[注释项里的 `COPY`](copybooks.md#注释项里的-copy)，如 `AUTHOR. COPY WHO.` | 该词是注释的一部分，不查找 copybook | 它是一条 `COPY` 语句，与 `OSVS` 相同：复制 copybook，或报告找不到 | 注释项里不写 `COPY` 和数据项名 |
| 所有方言：[注释项中的 `REPLACE`](replace.md#end-of-replace)，如 `AUTHOR. SMITH. REPLACE …`；Micro Focus 只在另一个 `REPLACE` 写在同一行的 `AUTHOR.` 之前，或写在前一行的另一个词之后时受影响 | 会被执行 | 是注释的一部分 | 把 `REPLACE` 写在注释项之前 |
| 同一行上前一个 `EXEC SQL INCLUDE` 因成员缺失而没有执行时，它后面的 `EXEC SQL INCLUDE` | 其成员也丢失，`check` 把其中的数据项报告为未定义 | 读入其成员；程序仍因前一个而被拒绝 | 改正前一个 |
| Pro\*COBOL：[条目有一部分在 `COPY` 副本文件中的宿主变量](input/procobol-options.md#procobol-host-partly-in-copy)，如 `01 P COPY M.`，或条目在其 `REPLACING` 中 | 可以运行 | 运行前拒绝 | 把整个条目写在程序中，或写在 `EXEC SQL INCLUDE` 的成员中；副本文件中只有 `VALUE`、句点或注释时，`--unspecified USQ140=unguaranteed` 保持原来的结果 |
| Pro\*COBOL：[由副本文件中的条目描述的宿主变量](input/procobol-options.md#procobol-host-partly-in-copy)：`PICTURE` 或 `OCCURS` 中的 78 级、`SAME AS`、类型、66 级，或改写整个条目的 `REPLACE` | 可以运行 | 运行前拒绝 | 把描述它的内容写在程序中，或写在 `EXEC SQL INCLUDE` 的成员中 |
| 使用 COMP5=YES 的 Pro\*COBOL：[`USAGE COMP` 写在 `COPY` 的 `REPLACING` 中的二进制项](input/procobol-options.md#procobol-comp5) | `COMP-5` | `COMP`，与副本文件中的项相同 | 需要 `COMP-5` 时，声明为 `COMP-5` |
| 使用 COMP5=YES 的 Pro\*COBOL：[`WHENEVER ... DO CALL "SUB" USING SQLCA`](input/procobol-options.md#procobol-comp5-sqlca)，或 Oracle 写入的其他区域 | 可以运行 | 运行前拒绝（`UDT053`），与 `CALL "SUB" USING SQLCA` 相同 | 包含 `SQLCA5`，或用 `--unspecified UDT053=unguaranteed` 接受 COMP-5 |
| Pro\*COBOL：[`WHENEVER ... DO CALL "SUB" USING P`](input/procobol-options.md#procobol-host-partly-in-copy)，而 `COPY` 副本文件中另有一个 P | 传递程序中的那一个 | 运行前拒绝，因为 P 对 COBOL 有歧义 | 给该项起一个唯一的名字，或用 `MOVE` 传送到这样的项并写那个项的名字 |
| Pro\*COBOL 8.0.5 至 11.2（`--sql oracle:8.0.5` 至 `oracle:11.2`）：[带 `JUSTIFIED` 的宿主变量](input/sqlca.md#justified-host-variables) | 可以运行，文本靠左 | 运行前拒绝（PCB-00214） | 在 SQL 中使用不带该子句的数据项，再移动文本；或写明预编译器的版本（12.1 或更新） |
| 退出状态、RETURN-CODE 或屏幕的数字取自[没有指示变量而取到 NULL](input/openesql.md#null-without-an-indicator) 的数据项：OpenESQL 的 `FETCH`，或 [UNSAFE_NULL=YES](input/sqlca.md#数字和文本结果有变化的程序) 的 Pro\*COBOL | 用 `run` 时，第一个程序以该项的 `GOBACK RETURNING` 或 `GIVING` 或 RETURN-CODE 得到的退出状态，以及有系统区（Micro Focus）的方言中被调用程序的 RETURN-CODE，是旧值，没有任何提示；`STOP RUN GIVING` 或 `RETURNING`、被调用程序的 RETURNING 项和没有系统区的方言中被调用的程序已经以该消息停止。编译后：有 `UNSAFE_NULL=YES` 时，被调用程序的 RETURN-CODE 和屏幕的数字是旧值，没有任何提示，而第一个程序的退出状态已经以该消息停止；OpenESQL 的 `FETCH` 在 `FETCH` 处结束："not supported in a compiled program" | 运行在那里结束并给出消息，状态为 3 | 取到 NULL 时给该项赋值，或使用指示变量 |
| 使用 COMP5=YES 的 Pro\*COBOL：[条目中有 `COPY`，或 `PICTURE` 需要副本文件中 78 级的 `COMP`、`COMP-4`、`BINARY` 或 `VARYING` 项](input/procobol-options.md#procobol-comp5)，如 `01 N COMP COPY P9.` | `COMP-5` | 运行前拒绝（`USQ141`） | 写出整个条目，或声明为 `COMP-5`；`--unspecified USQ141=unguaranteed` 保持 `COMP-5` |
| Java：Micro Focus 的 [`INIT-BY-TYPE` 下的索引名](#索引名的初始值) | 其他值 | 1 | 重新翻译 |
| Java，Micro Focus：[`CALL` 或 `INVOKE` 的 `RETURNING` 或 `GIVING` 之后的数据项没有地址](returning.md#the-item-has-no-address-in-java) | 被调用的程序先运行，然后运行结束；没有存入任何值时继续运行 | 运行在该语句处结束，与 `run` 相同 | 在 `CALL` 之前给记录一个地址，并重新翻译 |
| Java，Micro Focus：`CALL` 传递起始位置在数据项中的部分（如 `L(I:2)`），或用 `USING` 传递带 `OCCURS UNBOUNDED` 的组，而被调用的程序从不使用该形参；形参本身带 `OCCURS UNBOUNDED` 时尚不支持 | `javac` 拒绝该类 | 与 `run` 相同 | 重新翻译 |
| Java：[`SYNCHRONIZED` 空出的字节](#synchronized-空出的字节) | X'00' 处是空格 | 与 `run` 相同 | 重新翻译 |
| Java：由对组的 `MOVE` 或被调用的程序放入组内数值项的[非数字字符](#非数字字符) | 变成了数字 | 保持不变，与 `run` 相同 | 重新翻译 |
| Java：IBM 大型机方言，读入较短的记录后 [`MOVE` 到记录区的一部分](#记录区的其余部分) | 其余部分当作已有定义 | 使用其余部分时运行停止，与 `run` 相同 | 只读取记录中有的内容，或填满整个记录区 |
| IBM 大型机方言：在指针比较、`ADVANCING`、`LINAGE`、`JSON GENERATE`、`XML GENERATE` 中，或作为 `RELATIVE KEY`、`LINK` 与 `XCTL` 的程序名，使用[较短的记录留下的未定义数据项](#较短的记录留下的未定义数据项) | 用这些字节里原有的内容继续运行 | 运行在该处停止 | 先检查记录的长度 |
| IBM 大型机方言：以 `BY REFERENCE` [用 `CALL` 传递较短记录的一部分](#用-call-传递较短记录的一部分) | 运行在每个这样的 `CALL` 处停止，消息为 `F is used` | 继续运行，只有形式参数比实际参数长并且包含未定义字节时才停止 | 无需处理，或使形式参数与实际参数等长 |
| Java，IBM 大型机方言：[用 `CALL` 传递记录的一部分，其长度在数据项中](#用-call-传递较短记录的一部分)，例如 `R(1:L)`，而形式参数更长 | `L` 个字符之后是空格 | 记录在该处的字节，与 `run` 相同；如果较短的记录使它们未定义，运行就停止 | 重新翻译；需要空格时，先把这一部分传送到另一个数据项，再传递该数据项 |
| Java，IBM 大型机方言：递归程序读入较短的记录，而它调用的程序仍持有该记录的一部分，并[把它传给更长的形式参数](#用-call-传递较短记录的一部分) | 继续运行 | 运行在该 `CALL` 处停止，与 `run` 相同 | 使形式参数与实际参数等长 |
| IBM 大型机方言：`RETURNING` 之后的数据项因记录较短而未定义，并[在 `ON EXCEPTION`](#用-call-传递较短记录的一部分) 或 `ON OVERFLOW` 中使用 | 用这些字节里原有的内容继续运行 | 运行在使用该数据项处停止 | 先在该短语中向数据项写入值 |
| Java，且[输入描述](input/README.md)没有说明参数的全部内容：`GO TO … DEPENDING ON` 的数字或 `CALL` 的名称[在没有说明的部分中](#描述没有说明的数字和名称) | `GO TO` 继续执行下一条语句；`CALL` 停止，消息中没有可读的程序名 | 运行在该处停止，与 `run` 相同 | 在描述中给该数据项一个值，并重新翻译 |
| `run`，且[输入描述](input/README.md)没有说明参数的全部内容：对该部分中[含有 `FILLER` 的组执行 `INITIALIZE`](#initialize-不改变的-filler)，然后使用整个组 | 用没有人给出的字节继续运行 | 运行在该处停止，与 Java 相同 | 在 `INITIALIZE` 之前向该组传送内容，或在描述中给出其余部分 |
| `run`，且有这样的描述：对该部分中的指针执行 `SET`，或对其中的数据项执行 `ACCEPT`，然后使用它 | 运行停止，因为该数据项未知 | 运行继续，因为该数据项已有值 | 无需处理 |
| Java：[类名会与翻译所用的 Java 类同名的程序](#java-的类名)，例如 `SHORT`、`INTEGER` 或 `LOCAL-DATE` | javac 拒绝这些类 | 类名带数字，如 `Short2` 或 `LocalDate2` | 启动带数字的类 |
| Java：没有 `FILE STATUS` 和 `USE` 过程的[文件语句失败](files.md)，文件名在数据项中（`ASSIGN TO DYNAMIC`），而文件从未打开，或该项后来改变了 | 消息中没有文件名，`reading F () failed with the status 47`，或是上次 `OPEN` 时的文件名 | 消息中是该项当时的文件名，`reading F (f.dat) failed with the status 47`，与 `run` 相同 | 无需处理。重新翻译后消息才会改变 |
| Java：[对数据项的一部分执行 `INITIALIZE`](#对数据项的一部分执行-initialize)，如 `INITIALIZE A(3:2)` | 翻译被拒绝 | 该部分变成空格，与 `run` 相同；数值项的一部分尚不支持 | 重新翻译 |
| Java：对表中的项执行 `REPLACING` 后为字面量的 `INITIALIZE`，或对表中的编辑项执行 `INITIALIZE` | `javac` 拒绝该类，或翻译被拒绝 | 与 `run` 相同 | 重新翻译 |
| Java，`GC` 以外的方言：`REPLACING` 后为字面量的 `INITIALIZE G(I)`，其中 `I` 位于 `G(I)` 的存储中，并且两个被设置的项之间有一个不设置的项 | 后面的项属于另一个表元素，没有任何消息 | 全部属于同一个表元素，与 `run` 相同 | 重新翻译 |
| 所有方言：[PICTURE 后面跟着逗号和空格](#picture-后面的逗号)，例如 `PIC 99, VALUE 5` | 逗号被当成图形的一部分：该项成为编辑项并多出一个字节，或者程序被拒绝 | 逗号是分隔符 | 重新编译和翻译；记录中含有这种项的文件要重新写出 |
| Java：[带 `SUM` 的报表](#java-中位于-copybook-的报表)，其 `RD` 或 `GENERATE` 在 copybook 中 | 合计为 0。copybook 中 `GENERATE` 前面的语句可能执行两次 | 与 `run` 相同 | 重新翻译，并重新生成报表 |
| GnuCOBOL：屏幕 `ACCEPT` 中[终端上的 Ctrl+Home、Ctrl+End 和 Ctrl+T](screens.md#例子) | Ctrl+Home 和 Ctrl+End 等同于 Home 和 End，Ctrl+T 不起作用 | 它们只响铃，并使 `TIMEOUT` 重新计时，与 cobc 3.2 相同 | 不带 Ctrl 按 Home 和 End |
| Micro Focus：[屏幕 `ACCEPT` 中的 Tab、Backtab、方向键、Home、End 和 Undo](screens.md#按键把光标移到哪里)、Clear to end、Clear field 以及带 `FULL` 时的 Enter，在终端上或在输入描述的 `keys` 中；位于小数点的 `CURSOR`；UNIX 终端上的 Insert | 有些键移到别处：Backtab 从字段中间移到前一个字段，Down 移到下一个字段的开头，Home 移到字段的开头。Clear to end 和 Clear field 清除字段的所有行，而输入最后一个位置之后 Clear to end 什么都不清除。被 `FULL` 拒绝的 Enter 把光标移到开头。`CURSOR` 位于数的小数点时，输入的内容落在小数点之前 | 与 Adis 的按键功能相同：在这些键之后输入的内容落到不同的位置。清除键只清除光标所在的行，包括最后一个字符。Enter 被拒绝后，文本从原处继续，编辑数从小数点处继续。小数点之前有数字时，位于小数点的 `CURSOR` 指其后的数字。在 UNIX 上切换插入模式的键是 Ctrl+T，Insert 不起作用。End、Left、Right、Tab、Up 或 Down 停在带 `PROMPT` 的文本之后时（`USC053`），以及在 Undo 之后（`USC054`），运行可能给出警告 | 需要原来的结果时，修改含有这些键的 `keys` |
| Micro Focus：[屏幕节组项上的子句](#屏幕上组项的子句)，例如 `01 S BLANK SCREEN JUSTIFIED` | 有的只对组项本身有效，`JUSTIFIED` 完全无效 | 对组中的各项有效，与写在每一项上相同；`BELL`、`ERASE`、`BLANK LINE` 和 `SIGN` 写在组项上会被拒绝（`USC051`、`USC052`） | 把子句写在需要它的项上 |
| Micro Focus：[一个程序中是 `EXTERNAL AS "rec"`，另一个中是 `AS "REC"`](calls.md#external-as-中的大小写)，或 `01 REC EXTERNAL.` 和 `AS "rec"` | 一个记录 | 两个记录，各有自己的内容；没有任何提示 | 在所有程序中用相同的大小写写该文字 |
| `EXEC CICS`：[浏览、按输入顺序的文件和相对文件的 `READ`、`EIBRCODE`，以及 `START` 的 `EIBRSRCE`](../execution/cics.md#browses-which-changed) | 通用键浏览漏掉或重复给出记录；没有记录的地址或号码给出下一条；浏览中 `NOTFND` 之后继续运行 | 按 CICS 页面的说明；页面没有定下是哪条记录时停止（`UCI053`、`UCI054`、`UCI056`） | 见那里的表，每种停止都有例子 |
| DL/I：[其他调用之后的 `REPL` 和 `DLET`、新段的位置和父子关系](../execution/dli.md#calls-which-changed) | 第二个 `REPL` 为 `DJ`；没有使用 `ISRT` 的命令代码；别处 `ISRT` 之后 `GNP` 继续 | 按 IMS 页面的说明；`F` 与 `L` 并用而没有页面决定时停止（`UDL005`） | 见那里的表和例子 |
| GnuCOBOL、IBM 和 ISO 1985：[两个运行同时使用一个相对文件或索引文件](#另一个运行打开着的相对文件或索引文件)，其中一个写入 | 双方的状态都是 00，修改可能无提示地丢失 | 第二个 `OPEN` 的状态为 61（GnuCOBOL）或 93（IBM）；ISO 1985 的第二个运行停止 | 依次运行，或检查状态，稍后再运行 |
| Micro Focus：[`OPEN` 相对文件或索引文件](#调用方是其他方言程序时的文件)，而调用它的 GnuCOBOL、IBM 或 ISO 1985 程序打开着该文件，使用 `run` 或编译 | 状态 00 | 9/065，除非双方都是 `INPUT`；Java 以前就是如此 | 在 `CALL` 之前 `CLOSE` 该文件 |
| Micro Focus：一个运行正以 deny-mode 3 读某文件，再次用 [`CBL_OPEN_FILE`](library-routines.md) 打开它来写，而另一个运行也在读它 | `run` 和编译后的程序：每种情况下运行都停止。Java：每种情况下都是 14657 | 另一个运行拒绝写入时为 14657。双方都可以使用该文件时运行停止，Java 也是如此，因为这里不支持 | 先在另一个运行中关闭该文件，或检查 `RETURN-CODE` 是否为 14657，稍后再试 |
| Micro Focus：用 `CBL_OPEN_FILE` 读取另一个运行正在读的文件，而那个运行用来写的句柄未能打开或已经关闭 | 被拒绝，或运行停止 | 可以打开 | 无需改动 |
| IBM 和 ISO 1985：同时打开着的[同一运行的两个 `SELECT` 使用一个索引文件](#一个索引文件的两个-select)，其中一个写入 | 先关闭的一方的修改无提示地丢失，另一方读到旧记录 | 两项修改都保留，各自能读到对方写入的内容。两者的键或记录长度不同时，第二个得到 39 | 两者使用相同的键和记录长度 |
| GnuCOBOL、IBM 和 ISO 1985：[同一运行的两个 `SELECT` 以不同的记录长度使用一个相对文件或索引文件](#记录长度不同的两个-select) | 双方都只读取时为 00；否则为 00 而文件可能损坏，或者按文件大小为 39 | 第二个为 39；使用 GnuCOBOL 时运行停止，双方都只读取时也是如此 | 两者都使用建立文件时的记录 |
| IBM 和 Micro Focus：[自己的数据项与程序重新得到它的形参或地址之间的语句](overlapping-operands.md#自己的数据项作为形参返回)，例如 `CALL "AGAIN" USING KEPT` 之后的 `MOVE GIVEN(3:6) TO KEPT(1:6)` | 没有消息地运行，`KEPT` 为 `CDEFGHGH` | 运行在该处停止（`URR061`） | 先把形参移到单独的项；`--unspecified URR061=unguaranteed` 保留原来的结果，并给出警告 |
| IBM 和 Micro Focus：[没有地址或下标超出范围、而语句不会用到的操作数](overlapping-operands.md#不存在的操作数)，例如除以零的 `DIVIDE` 的 `REMAINDER` | 如果另一个操作数可能与它共用存储，运行在该语句之前停止 | 继续运行；语句有别的错误时，报告先遇到的那个 | 无需处理 |
| Micro Focus、IBM 和 GnuCOBOL：[语句中的表元素，其下标里有部分引用](#下标中的部分引用)，例如 `T(FUNCTION NUMVAL(P(1:1)))` | 算术等使用数字的语句被拒绝；少数不接受这种数据项的语句却能运行 | 与 `T(2)` 相同：前者运行，后者在运行前被拒绝 | 前者无需处理；后者把数据项描述为 `PIC X`，或经过这样的数据项移动 |
| Micro Focus：[磁盘上同时有带和不带 `ADVANCING` 的 `WRITE` 的记录顺序文件](files.md#同时有带和不带-advancing-的-write-的报表)，例如标题用 `AFTER ADVANCING PAGE` 的报表 | 不带该短语的记录另起一行 | 紧接在已有内容之后，长度与记录区相同 | 在每个 `WRITE` 中写 `AFTER ADVANCING 1 LINE`，或把文件指定给 `LINE ADVANCING FILE`。`check` 和 `lint` 指出每一处（`FIL003`） |
| Micro Focus：比较 `run` 或 `compile` 的错误输出，或 `--json` 中 `run.rules.assumed` 信息的脚本 | 每次运行都有 "What the program does may depend on rules which are only assumed"，并列出同样的七条规则 | 只列出[程序用到的规则](../execution/semantic-rules.md#micro-focus-的假定规则)中手册没有说明的，没有时就没有这条消息 | 比较时去掉这一行 |
| Micro Focus 3.0（`MF:VC-3.0`）使用 IBM 大型机的 `DIALECT`：[`DISPLAY` 带 `S` 而没有 `SEPARATE` 的 `USAGE DISPLAY` 数字](numbers.md#30-版与大型机方言) | -12 显示为 `012-` | `01K`，即存储的字符；使用 `CHARSET"ASCII"` 时为 `01r` | 写 `SIGN TRAILING SEPARATE`，或显示编辑项 |
| `java`，IBM 和 Micro Focus 的方言：依赖于[仅为假定的规则](rule-files.md#仅为假定的规则)的程序 | 没有消息 | 翻译时在错误输出上有一行；Java 代码和退出状态不变 | 请检查退出状态，而不是错误输出 |
| Micro Focus 使用 `TRUNC"ACU"`（也包括由 `DIALECT"ACU"` 设定的）：`MOVE` 到给出字节数的 `COMP-5` 项，如 `PIC 9(4) COMP-5 (4)`，或通过 `COMP-5` 项的级别 66 | 数没有按 PICTURE 截断：对 123456789，`COMP-5 (4)` 的 4 个字节保留了全部，通过级别 66 的 `PIC 9(4) COMP-5` 的 2 个字节得到 52501 | 截断为 PICTURE 的位数，即 6789，与 `COMP-5` 相同 | 按数的位数描述该项 |
| 使用 `TRUNC"ACU"` 的 Micro Focus，Java 中：任何向 `COMP-5` 项的 `MOVE` 或 `INTO` | 运行前拒绝 | 可以运行，与 `run` 相同 | 不用做什么 |
| 使用 `TRUNC"ACU"` 的 Micro Focus：把组项用 `MOVE`（包括 `CORRESPONDING`）或 `INTO` 传送到 `COMP-5` 项 | 程序因错误 163 停止 | 得到组项的字节，与不带该指令时相同 | 不用做什么 |
| 使用 `TRUNC"ACU"` 的 Micro Focus：`MOVE` 或 `INTO` 的发送项与 `COMP-5` 项共用存储，例如 `REDEFINES` 它的项 | 可以运行 | 默认拒绝，即 [`URR061`](overlapping-operands.md)，与不带该指令时相同 | 先传送到单独的项 |
| Micro Focus：`$SET DOSVS` 之后的 `$IF OSVS SET`（HRCDRHCDIR4Y） | 不成立 | 成立，因为 `DOSVS` 设定 `OSVS` | 需要区分两者时，先用 `$IF DOSVS SET` 判断 |
| Micro Focus 9.0 及以后或未指定版本，且没有给出平台：[含有 `__unix` 或 `__windows` 的 `>>IF`、`>>EVALUATE` 或 `>>DEFINE`](directives.md#if-和-if-的条件) | 执行两个分支的语句，没有消息 | 执行在两种平台上都有效的分支；如果两者不同，在运行之前拒绝程序 | 在规则文件中给出 `platform`，或使用 `--define __unix` 或 `--define __windows` |
| 同一次运行中既有 Micro Focus 又有其他方言的程序：[负数的数字被截成零](#两种方言同时运行时零的负号)，如把 -10000 `MOVE` 到 `PIC S9(3) COMP-3` | 零是否保留负号取决于运行的第一个程序 | 取决于语句所在的程序：Micro Focus 的程序保留，其他方言的程序不保留。所以被其他方言调用的 Micro Focus 程序可能显示 `-0`，并在把这样的零 `MOVE` 到显示符号的编辑项时以 `UAR022` 停止 | 在该 `MOVE` 之前对数据项写 `ADD 0 TO`，或用 `--unspecified UAR022=unguaranteed` 接受；并检查两种方言共用的组项和文件 |
| [自己的规则文件](rule-files.md#哪个值有效)继承某方言，但给出另一个 `environment`：负数的数字被截成零 | `environment` 为 `"micro-focus"` 时零保留负号 | 取决于方言：写有 `extends = ["IBM"]` 时零没有负号，写有 `extends = ["MF"]` 时有 | 若要得到以前的结果，在 `[run]` 下加上 `sign-of-zero = "kept"` 或 `"dropped"` |
| IBM、ISO 1985 和 Micro Focus：文件有 `RECORD VARYING`，`READ ... INTO` 和 `RETURN ... INTO` 的是[带 `JUSTIFIED` 的项](read-into.md#带-justified-的项或记录)；使用 `NOIOCONV` 的 Micro Focus：`READ ... INTO` 这种项，以及 `WRITE ... FROM` 的记录带 `JUSTIFIED` | 从左边填充：`1234    ` | 与 `MOVE` 一样从右边填充：`    1234` | 要从左边填充，使用不带 `JUSTIFIED` 的项或记录 |
| IBM、ISO 1985、Micro Focus 和 GnuCOBOL：[`READ ... INTO` 和 `RETURN ... INTO`](read-into.md#只有一个记录描述且没有-record-varying)，文件只有一个记录描述，它是数字项或组项，或者比 `RECORD CONTAINS` 所写的短 | 传送记录的字符：12.3 变成 123.00，或者程序停止 | 像 `MOVE` 一样传送记录；`MOVE` 不允许的在运行前拒绝，记录太短而得不出数字时程序停止 | 需要数字时不用做什么；需要字符时把记录写成组项 |
| Micro Focus：[`CHAIN ... USING`](calls.md#chain-using-停止或得到另一个值的程序) 的操作数或参数是组，或 `MOVE` 不能把该项移到参数；参数由更长的记录重定义；使用 `RM`、`TRUNC"ACU"`、`HOST-NUMMOVE`、`DE-EDIT"1"` 或 `SIGNDISCARD` | 不按这些规则转换值 | 与 `MOVE` 相同：组的字节、按 PICTURE 截断，或在 `CHAIN` 处停止；使用更长的记录超出实际传递的内容时，运行停止 | [该页对每种情况的说明](calls.md#chain-using-停止或得到另一个值的程序) |
| 除 GnuCOBOL 外的所有方言：[重命名多个项或一个组的级别 66](move.md#多个项或一个组的级别-66) `MOVE` 到数或编辑项，或者数 `MOVE` 到它，也包括 `READ` 和 `RETURN` 的 `INTO`，以及 `WRITE`、`REWRITE` 和 `RELEASE` 的 `FROM` | 字符被当作数，或以错误 163 停止；数给出它的数字 | 与组相同，移动字节 | 移动一个重定义同一存储的 `PIC X` 项 |
| IBM 和 Micro Focus：[重命名一个组的级别 66](move.md#重命名一个组的级别-66-在哪些地方也按组处理)与国家字符项比较、与位数据项之间 `MOVE`，或用在 `STOP RUN`、`EXIT PROGRAM` 和 `GOBACK` 的 `GIVING` 之后 | 当作基本项 | 与该组相同：比较和移动字节；被调用程序中 `GIVING` 之后不足 4 字节的项被拒绝 | 使用重定义该组的 `PIC X` 项；`GIVING` 之后使用 `COMP-5` 项 |
| IBM、ISO 1985、Micro Focus 和 GnuCOBOL：[`WRITE ... FROM`、`REWRITE ... FROM` 和 `RELEASE ... FROM`](write-from.md)，如果向记录的 `MOVE` 会被拒绝，或有指令对它起作用：字母与数字、索引、对象引用、`HOST-NUMMOVE`、`TRUNC"ACU"` | 不按这些规则写出 | 与 `MOVE` 相同：运行前拒绝、在写出之前停止，或按 PICTURE 截断 | [该页面对每种情况的说明](write-from.md#哪些程序受影响) |
| 使用 `STICKY-LINKAGE"2"` 的 Micro Focus：语句中有[省略了实参的用户函数，或调用程序的用户函数](#省略实参的函数)，而旁边还有另一个函数或数据项，例如 `K + NEXT-ONE (X)` 或 `IF PUREF (X) = 1 OR PUREF (Y)` | 可以运行，函数与旁边内容的求值次序没有手册说明 | 运行前拒绝；如果某个 `WHEN` 已匹配，而后面的 `WHEN` 含有这种函数，运行可能停止 | 给出全部实参，或在前一条语句中把结果 `MOVE` 到一个数据项 |
| Micro Focus，编译后的程序：[`CALL … GIVING RETURN-CODE`](library-routines.md) 所调用程序的 `RETURN-CODE` 中是失败的字节流文件例程（如 `CBL_CLOSE_FILE`）的状态 | 以一个没有页面说明的数继续运行 | 运行在该处以 `UCA053` 停止，与 `run` 和 Java 相同 | 不带 `GIVING` 调用并与 0 比较，或在被调用的程序中把自己的数 `MOVE` 到 `RETURN-CODE` |
| 所有方言：带 [`CORRESPONDING` 的 `ADD` 或 `SUBTRACT`](numbers.md#corresponding-与-binary-long-和-pic-xn-comp-x)，其两个组中有同名的 `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG` 或 `BINARY-DOUBLE` 项，对 Micro Focus 还有带 `COMP-X` 或 `COMP-5` 的 `PIC X(n)` 项 | 不作提示地漏掉这些对 | 与其他各对一样相加、相减。使用 Micro Focus 时，放不下的结果会结束运行，或执行 `ON SIZE ERROR` | 需要旧结果时，给两项之一换一个名称；否则写 `ON SIZE ERROR`，或使用更大的项 |
| Micro Focus：[用户函数的 `PIC X` 结果](functions.md#组项作为结果)与 DBCS 类数据项比较，或在 `NCHAR"2"` 下与 NCHAR 类数据项比较 | 可以运行，按组项处理 | 运行前拒绝，与 `PIC X` 数据项一样 | 把结果 `MOVE` 到一个组项，再用它比较 |
| RM/COBOL、IBM、GnuCOBOL、Fujitsu、Hitachi、1985 年的标准，以及以 IBM 规则代替的 ISO:2002、ISO:2014、ISO:2023：首部只有 `GIVING Q` 的程序，在 `check`、`lint` 和图中 | `check` 把 Q 与实参比较，如 `SUB uses 4 bytes of Q, but A has only 1 byte`；对 `CALL "SUB" GIVING R` 或 `CALL "SUB"` 则说 `SUB uses its parameter Q, which is not given`，并以状态 1 结束 | Q 是程序返回的项，所以它没有形参：`CALL "SUB" USING A` 给出 `SUB has only 0 parameters, but gets 1 argument [CAL002]`，这是一条备注；没有实参的 CALL 对 `check` 和 `lint` 什么都不说明，状态 0（RM/COBOL Language Reference 12，第 189、190 页）；图中 PASSES 按方言，`CALL "SUB" GIVING R` 对 GnuCOBOL 和 1985 年的标准给出 `parameter`，`CALL "SUB"` 什么都不说明 | 去掉 `CALL` 的实参，或在首部写出对应的形参：`USING P GIVING Q`。GnuCOBOL 的首部没有 GIVING：cobc 3.2 说 `syntax error, unexpected GIVING` |
| `run`：[同一次运行中有 IBM 和 GnuCOBOL 或 ISO 1985](calls.md#return-code-of-a-program-of-another-dialect)（无论哪一方调用），或 GnuCOBOL、ISO 1985 调用 RM/COBOL | 被调用的程序返回时崩溃，没有程序写到 `RETURN-CODE` 时也是如此 | 运行继续，`RETURN-CODE` 是该数 | 无需处理 |
| 编译后的程序：[同一次运行中有同样的程序](calls.md#return-code-of-a-program-of-another-dialect) | 7 的 `RETURN-CODE` 变成 1792，IBM 调用者的 `WORKING-STORAGE` 有两个字节被覆盖 | 是该数，不覆盖任何内容 | 重新编译该运行的所有程序，并检查这样的运行写出的数据 |
| `run` 和编译后的程序：[规则文件使 `byte-order` 不同的两个程序](calls.md#return-code-of-a-program-of-another-dialect) | 7 的 `RETURN-CODE` 变成 117440512 | 7 | 重新编译 |
| Java：[IBM 的程序调用给出四位以上 `RETURN-CODE` 的程序](calls.md#return-code-of-a-program-of-another-dialect) | 70007 | 7：前面的数字丢失，与 `run` 相同 | 重新翻译，并只给出最多四位的数 |
| Java：[Micro Focus 的程序调用 GnuCOBOL、ISO 1985 或 IBM 的程序](calls.md#return-code-of-a-program-of-another-dialect) | 执行了 `CALL`；对 IBM，运行以 `RTNCODE-SIZE` 停止 | 与 `run` 相同，在 `CALL` 处停止：`the size of the system area of … is not known` | 给两个程序同一种方言，因为没有任何方式能一起执行这两者 |
| `run`：[GnuCOBOL 或 ISO 1985 不带 `RETURNING` 调用首部带有它的其他方言程序](calls.md#return-code-of-a-program-of-another-dialect)，且数据项不是 4 个字节 | 被调用的程序返回时崩溃 | 在该处停止：`… has RETURNING in its header, and is called without it` | 给 `CALL` 加上带数字项的 `RETURNING` 短语 |
| RM/COBOL：[带字节数的组中，自己有 `USAGE` 而没有字节数的项](#rmcobol-中组的字节数)，例如 `01 G BINARY (4)` 中的 `05 B PIC 9(2) BINARY` | `B` 占组的 4 个字节 | `B` 占其 PICTURE 的 2 个字节。`LENGTH OF G`、对 `G` 的 `MOVE` 以及重定义它的内容都随之改变 | 组只在程序内使用时无需处理；在该项上写 `BINARY (4)` 可保持原来的字节数 |
| RM/COBOL：同上，而组的字节数对该项太少，例如 `01 G BINARY (1)` 中的 `05 N PIC 9(4) BINARY`，或带 `COMP-1` 的组中的 `05 N PIC 9(9) BINARY` | 被拒绝（`UDT046`） | 可以运行：`N` 占其 PICTURE 的字节数 | 无需处理 |
| 扩展 `RM` 并带有文件规则的[自己的规则文件](rule-files.md)：含有这种项的记录 | 记录中的项较长 | 记录变短。用同一描述读取旧文件会得到别的数 | [转换文件](#rmcobol-中组的字节数)，或在该项上写字节数 |
| 带 `given-bytes` 而既不扩展 `MF` 也不扩展 `RM` 的[自己的规则文件](rule-files.md)，或写有 `group-bytes = "unknown"` 的规则文件：含有这种项的程序 | 该项占组的字节数 | 程序需要该项长度时，在运行前被拒绝 | [加上规则 `group-bytes`](#rmcobol-中组的字节数) |
| 使用 `DIALECT"RM"` 的 Micro Focus：含有这种项的程序的 `layout`、`check` 和图 | 该项占组的字节数 | 占其 PICTURE 的字节数 | 无需处理。使用这种方言的程序尚不能运行 |
| `PREPROCESS(cobsql)`：自带描述的 SQLCA、SQLERRM 或 ORACA 中有 `COMP (n)`、`COMP-4 (n)` 或 `BINARY (n)` 的字节 | 字节顺序相反 | 像 `COMP` 一样被拒绝；其字段仍像以前一样按值读取 | 读取字段，或用 `COMP-5 (n)` 描述它们 |
| `PREPROCESS(cobsql)`：`COMP (n)`、`COMP-4 (n)`、`BINARY (n)` 的项 | 程序可以运行，但 `DISPLAY` 少一位数字，字节顺序相反 | 像 `COMP` 一样在运行前被拒绝（[`USQ144`](../unspecified-behaviour.md#已登记的点)） | `COMP-5 (n)`；或 `USQ144=unguaranteed`，像以前一样继续并给出警告 |
| Pro\*COBOL：`CALL "SQLADR"` 的缓冲区以这样的项开头 | SQLLIB 得到错误的长度 | 在运行前被拒绝（[`USQ145`](../unspecified-behaviour.md#已登记的点)） | 长度使用 `COMP-5 (n)`；或 `USQ145=unguaranteed` |
| `COMP (n)` 与 `COMP"DISPLAY"`、`COMP"PACKED"`、`COMP"UNPACKED"` 或 `MS` 一起使用 | 当时是一个 n 字节的二进制项 | 在运行前被拒绝（`COBCH1804`） | 用字节数相同的 `BINARY (n)`；或 `COMP"BINARY"` |
| 带字节数的程序的 `check` 和 `lint` | 漏掉了发现的问题 | 会报告这些问题，`check` 可能以 1 结束 | 按提示修改 |
| 图 | `usage` 原为 `other`；方法 id 中的 USAGE 按原样书写 | 为 `binary`、`native-binary`；`BINARY(4)` | 重新生成底层 |
| GnuCOBOL：使用被拒绝的 `COMP-X` 数据项，如 `01 A PIC 9(4) COMP-X` | 消息中的用法写作 `CompX` | 按程序所写的 `COMP-X` | 无需处理 |
| Micro Focus，级别 23 起：[带 `TYPEDEF` 名称的 `SET … AS`](#set-和-move-中带-typedef-的-as) | 以 `the types must match` 拒绝，除非名称以 `TYPE` 这样的词开头 | 可以运行 | 无 |
| 所有方言：[内含程序的首部](#属于外层程序的形参)在 `USING`、`RETURNING` 或 `GIVING` 之后写了外层程序的数据项 | Cobaltite 以内部错误结束，或把实参与另一个数据项比较 | `run`、`compile` 和 `java` 拒绝；`check`、`lint` 和图说明不知道对实参做了什么 | 在内含程序的 `LINKAGE SECTION` 中描述该数据项 |
| Micro Focus：[内含程序首部的 `RETURNING`](#属于外层程序的形参) | 运行前被拒绝 | 能运行，与独立的程序相同（HRLHLHDPF602） | 无需处理 |
| 除 Hitachi 外的所有方言：对[带调试行的 `WITH DEBUGGING MODE` 程序](#调试行)执行 `check`、lint、编辑器和 `analyze` | 这些行是注释：对其中的内容报告 `X is not defined` 和 `P1 is never executed`，图中没有其中的语句 | 与 `run` 相同，它们是程序文本。其中的错误会报告，所以退出状态可能向两个方向变化；图中同一段落内它们之后的语句编号变大 | 无需处理。删除为误报而写的抑制注释 |
| Micro Focus、IBM 和 ISO 1985：位于 [`WITH DEBUGGING MODE` 程序](#调试行)之后、旁边或外层，自身没有该子句而有调试行的程序 | 拒绝整个文件 | 这些行是注释，程序可以运行 | 在需要执行调试行的每个程序中写该子句 |
| 有该子句时（RM/COBOL 除外），从[调试行](#调试行)第 8 列开始的 `COPY` 或 `REPLACE`；GnuCOBOL：子句之前的调试行，或子句由 `REPLACE` 生成时的调试行 | 拒绝 | 执行 `COPY` 和 `REPLACE`；那些行是注释，与 cobc 3.2 相同 | 无需处理 |
| Micro Focus、IBM 和 ISO 1985：[由 `REPLACE` 或 `COPY REPLACING` 生成的 `WITH DEBUGGING MODE`](#调试行)，程序没有 `END PROGRAM`，且调试行只在最后一条语句之后 | 不执行这些行就运行，也没有任何报告 | 运行前拒绝 | 把子句本身写在源程序或副本文件中 |
| Micro Focus、IBM 和 ISO 1985：[`WITH DEBUGGING MODE` 被 `REPLACE` 或 `COPY REPLACING` 去掉](#调试行)，且调试行只有 `COPY`、`REPLACE` 或 `EXEC SQL INCLUDE` | 执行了这些语句，也没有任何报告 | 运行前拒绝 | 从源程序或副本文件中删除子句本身 |
| GnuCOBOL：[`WITH DEBUGGING MODE` 在注释项中](#不起作用的调试行)，例如 `AUTHOR` 或 `REMARKS` 之后的 B 区，且有调试行 | 执行了这些行 | 它们是注释，与 cobc 3.2 相同 | 让 `ENVIRONMENT DIVISION` 从 A 区开始 |
| GnuCOBOL：[`WITH DEBUGGING MODE` 只在 `SOURCE-COMPUTER` 之后的 `REPLACE` 的伪文本中](#不起作用的调试行)，且有调试行 | 执行了这些行 | 它们是注释 | 把该子句写在 `SOURCE-COMPUTER` 中 |
| Micro Focus，编译后的程序：两个对象使用[在 `OBJECT` 或 `CLASS-OBJECT` 段中描述的文件](#files-of-objects) | 所有对象共用一个打开的文件：第二个 `OPEN` 得到 41，其记录写进第一个对象的文件 | 每个对象有自己的文件，与手册一致。在一个对象中打开、在另一个对象中使用的程序得到 48、47 或 42 | 把文件描述为 `EXTERNAL`，或放在 `CLASS-OBJECT` 中并用类方法访问 |
| Micro Focus：对文件仍打开的对象执行 `"finalize"`，编译后的程序和 Java | 文件一直打开到运行结束 | 文件被关闭；`EXTERNAL` 文件保持打开 | 只有 `EXTERNAL` 文件才能之后由别的对象关闭 |
| Micro Focus：对文件仍打开的对象执行 `"copy"`、`"basicCopy"` 或 `"deepCopy"`，编译后的程序和 Java | 副本使用那个打开的文件（编译），或副本的文件是关闭的（Java） | 运行停止：`not supported: a copy of an object whose file G is open…` | 复制之前先关闭文件；或使用 `--unspecified UOO134=unguaranteed`，这时副本的文件是关闭的 |
| Micro Focus：使用 `WITH DATA` 时，继承的类或被继承的类在同一段中描述了文件 | 继承来的数据项得到错误的值，或运行停止；两个类中仅一个使用其数据时，或两个类都有文件且记录区长度相同时，结果正确 | `run` 和 `compile` 拒绝 | 把文件描述为 `EXTERNAL`，或放在拥有该文件的类的类体中 |
| Micro Focus：类扩展的段中的文件，Java | 可以运行 | 拒绝，因为类扩展没有 `FILE SECTION` | 在被扩展的类中描述该文件 |
| IBM：`FACTORY` 或 `OBJECT` 段中的 `FILE SECTION` | 在 `FACTORY` 中，或没有语句使用它时，可以运行 | 拒绝：只有程序和方法才有 | 在方法中描述该文件 |
| Micro Focus：把[指针](#set-和-move-中带-typedef-的-as)、数据项的 `ADDRESS OF` 或 `NULL` 用 `MOVE` 传给指针或 `ADDRESS OF` | 拒绝：`a pointer cannot be in a MOVE, only in SET` | 可以运行，与 `SET` 相同 | 无需处理。早于 Visual COBOL 2.1 的版本请写 `SET`。`MOVE` 中的 `AS` 需要 10.0（level 23） |
| Micro Focus，level 23 起：[`SET P AS NAME TO Q`](#set-和-move-中带-typedef-的-as)，而 `NAME` 不是 `TYPEDEF`，或不是 `Q` 的类型；同一个 `SET` 中 `P` 之前的接收方类型不同时也是 | 没有任何提示就运行 | 拒绝：`there is no TYPEDEF NAME in this program for AS`，或 `the types must match` | 描述该 `TYPEDEF`，改正名称，或去掉 `AS`；类型不同时，在每个接收方之后用 `AS` 写出 `Q` 的类型。10.0 之前的版本、IBM 和 GnuCOBOL 没有变化 |
| Micro Focus：`check` 检查两种类型的指针之间的 `MOVE`，或指针与其他种类数据项之间的 `MOVE` | 备注 `PRT001`，或没有提示 | 报告为问题，并说明原因 | 用 `AS` 写出接收方的类型；地址只能传给指针 |
| `run` 和编译后的程序，[有字节内容未知](#receivers-and-subscripts-while-bytes-are-not-known)时：语句执行不到的、或由前一个接收项改变的无效下标或没有值的数据项 | 运行停止 | 继续运行，与 Java 相同；IBM 的 `SET` 中指针的下标除外，它们是语句执行前的下标 | 无需处理 |
| 同上：[下标中的数据项之后的二进制接收项](#receivers-and-subscripts-while-bytes-are-not-known)，如 `ADD 1 TO K TN(K)`；Micro Focus 还有 `SET ADDRESS OF NM E(TN(1)) TO PT`，后者在 Java 中也是如此 | 用字节中已有的内容继续运行 | 停止：`TN is used, but what is in it is not known`，或 `READ left it undefined` | 在该语句之前给数据项赋值；对于 `SET ADDRESS OF`，请写成三条语句 |
| IBM 大型机方言读到较短记录之后，以及带 `HOSTFD` 的 Micro Focus 读到较短记录之后或变量不存在的 `ACCEPT ... FROM ENVIRONMENT` 之后：[`SET` 指针且其中一个移动另一个，或 `RETURNING` 的数据项没有得到任何值的 `CALL` 或 `INVOKE`](#receivers-and-subscripts-while-bytes-are-not-known)，之后使用这些字节 | 其中某些情况下按字节中的内容继续运行 | 在之后使用处停止；对 IBM，如果语句执行前的下标所指的元素不存在或下标没有值，指针的 `SET` 停在该语句处 | 在使用之前给这些字节赋值 |
| Micro Focus：[程序中有指针的 `SET ... UP BY` 或 `DOWN BY`](#receivers-and-subscripts-while-bytes-are-not-known) | 变量不存在的 `ACCEPT ... FROM ENVIRONMENT` 之后，`SET` 后面的使用继续运行。带 `HOSTFD` 时，对较短记录留下的未定义字节执行 `MOVE` 会停止 | 使用处停止。多数程序中 `MOVE` 继续运行，在使用它所填入内容的地方停止 | 见该节的两个示例 |
| Micro Focus：[被包含的程序之前有 `RETRYLOCK`](directives.md#程序中间的指令)，而外层程序之前没有；它读取 `GLOBAL` 文件中已锁定的记录 | `READ` 得到 9/068 | 它会等待；如果持有锁的是同一个运行中的文件，运行停止 | 在被包含的程序之前写 `$SET NORETRYLOCK` |
| Micro Focus：相反的情况，外层程序之前有 `RETRYLOCK`，[被包含的程序之前有 `NORETRYLOCK`](directives.md#程序中间的指令) | `READ` 等待，或运行停止 | 9/068 | 在被包含的程序之前写 `$SET RETRYLOCK` |
| Java，Hitachi 以外的方言：[`ASSIGN` 的字面量末尾的空格或 `X"00"`](#java-中文件名末尾的空格) | 当作文件名的一部分，或状态 30 | 不算在内，与 `run` 相同 | 重新翻译，并给文件改名 |
| Java：[`EXEC SQL INCLUDE` 两次取入含有语句的同一文件](#由-exec-sql-include-复制进来的文件)，或先 `COPY` 再 `EXEC SQL INCLUDE` | 被拒绝：`two statements at the same place of the source` | 与 `run` 相同，可以翻译 | 无 |
| Java：[同样的情况，文件含有 `WHEN`，用在两个 `EVALUATE` 中](#由-exec-sql-include-复制进来的文件) | 第二个 `EVALUATE` 判断了第一个的主体，走错分支，没有消息 | 与 `run` 的分支相同 | 重新翻译 |
| `run --json`、`run --coverage` 和图：[由 `EXEC SQL INCLUDE`、`-INC` 和 `++INCLUDE` 复制进来的文本](#由-exec-sql-include-复制进来的文件) | `copy` 为空，或是前面同一文件的 `COPY` | `copy` 含有该语句及其外层的语句 | 重新开始一个覆盖率文件，并重新编译用 `--coverage` 编译的程序。图不需要处理，[`kept` 中的程序](#由-exec-sql-include-复制进来的文件)除外 |
| IBM 大型机方言读到较短记录之后，以及带 `HOSTFD` 的 Micro Focus 读到较短记录之后或变量不存在的 `ACCEPT ... FROM ENVIRONMENT` 之后：[`SORT`、`CANCEL`、`FREE`、`XML PARSE`、报表或屏幕语句](#undefined-bytes-after-sort-cancel-initialize-and-other-statements)，之后使用未定义的字节。在 Java 中还包括 `UNSAFE_NULL=YES` 时得到 NULL 之后的 `CANCEL`、`SORT`、`FREE` 或 `INITIALIZE ... REPLACING` | 按字节中的内容继续运行 | 在使用这些字节处停止。如果 `INITIALIZE` 保留了这些字节，则继续运行并给出警告 | 只使用记录中有的内容，或在 `READ` 之后给其余部分赋值 |
| 描述中有 `[mq]`：[MQI 调用的参数中有字节没有值](../execution/communication.md#调用使用的字节)，例如只填了一部分的缓冲区，或用于 MQGET 且只填了选择字段的 MQMD | 运行在 `CALL` 处停止 | 调用不使用这些字节时照常执行 | 无需处理 |
| 描述中有 `[mq]`：[MQCONN 或 MQCONNX 失败后的 Hconn](../execution/communication.md#调用使用的字节)；MQGET 失败后的 DataLength 和 MQOPEN 失败后的 Hobj | 客户端留下的句柄，以及 0 | 使用 Hconn 会使运行停止；DataLength 和 Hobj 保持原有内容 | 使用之前先检查 CompCode |
| Micro Focus：程序使用了 flags 为 `X"80"` 的 `CALL "CBL_READ_FILE"` 的缓冲区，而没有给过它值时的 `lint`（[字节流文件](library-routines.md)） | 退出状态 0，没有提示 | 警告 `DAT003`，退出状态 1（`check`：info，状态 0） | 给缓冲区一个值，例如 `VALUE SPACES` |
| Micro Focus、IBM、ISO 1985 和 GnuCOBOL：[`RECORD CONTAINS` 或 `RECORD VARYING` 后的常量](#record-子句中的常量)，例如 `78 KK VALUE 4` | 被忽略：文件中有不同长度记录的头部 | 使用它的值，记录长度相同；不是整数的写法被拒绝 | 用那里的程序重写旧文件 |
| 使用 `--debugging` 的 GnuCOBOL：`RECORD` 子句比记录长的文件，`READ` 时的 `DEBUG-CONTENTS` | 读入的记录后面是 X"00" | 是空格，与 cobc 3.2 相同 | 无需处理 |
| IBM：方法使用[自己参数的 `ADDRESS OF`](calls.md#address-of-a-parameter-of-an-ibm-method) | 实参写到该方法存储的第一个数据项上，没有消息；或者运行停止并提示 `A is used, but it has no address` | 该数据项保持原值，参数持有实参 | 无需处理；请检查这种运行写出的数据 |
| IBM：方法中的 [`IF ADDRESS OF A = NULL SET ADDRESS OF A TO …`](calls.md#address-of-a-parameter-of-an-ibm-method)，其中 A 是参数 | 执行了 `SET` | 不执行：参数的地址不是 NULL。在这种判断之后使用被参数重定义的数据项，会在运行之前被拒绝 | 去掉 `IF`，只写 `SET`；对被拒绝的数据项，按消息处理 |
| Micro Focus：具有 `LOCAL-STORAGE SECTION`、并且[在数据项有值之前就使用它](#local-storage-without-a-value)的程序 | 程序不作声地继续运行 | 结果相同，并给出警告 | 给数据项加 `VALUE`，或在它被使用之前存入内容 |
| 用较早的 Cobaltite 构建的编译程序 | 可以运行 | 在运行之前被拒绝，退出状态为 3：`the program was compiled for version 60 of the runtime, which is 61` | 重新编译该程序 |

## 中间结果超过 30 位

**`ARITH(COMPAT)` 下，语句的中间结果最多有 30 位。超过时丢掉最前面的位，这不是长度错误。** Enterprise COBOL 6.5 的 Programming Guide 说明每一步保留多少位，并说 "the program continues running"（附录 A，第 837-840 页）。`ON SIZE ERROR` "applies only to final results, not to any intermediate results"（Language Reference 6.4，第 297 页）。

第一条语句的乘积有 31 位，所以丢掉第一位。第二条语句先做除法：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC 9(18) VALUE 20000000000005.
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           COMPUTE R = A * B / A
           DISPLAY R
           COMPUTE R = A / A * B
           DISPLAY R
           GOBACK.
```

用 `--dialect IBM` 时显示

```text
000000000000000005
000020000000000005
```

并在一次运行中给出一次这个警告：

```text
warning: an intermediate result has more than 30 digits: its first digits are cut off
```

请先除后乘。第一行写 `CBL ARITH(EXTEND)` 时有 31 位，第一条语句也会正确；`cobaltite java` 拒绝这个选项。

**带 `REMAINDER` 的 `DIVIDE` 的商也是这样的结果。** "The quotient used to calculate the remainder is in an intermediate field"（Language Reference 6.5，第 347 页）。这里的商有 35 位，后 30 位都是零，所以没有任何迹象表明它放不下。`IF` 事先检查是否放得下：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. QUOT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC V9(17) VALUE .00000000000000001.
       01 Q PIC 9(18).
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           DIVIDE A BY B GIVING Q REMAINDER R
               ON SIZE ERROR DISPLAY "TOO LARGE"
               NOT ON SIZE ERROR DISPLAY Q
           END-DIVIDE
           IF A / 999999999999999999 > B
               DISPLAY "TOO LARGE"
           END-IF
           GOBACK.
```

用 `--dialect IBM` 时显示如下，并给出同样的警告：

```text
000000000000000000
TOO LARGE
```

`cobaltite java` 过去对这条语句执行 `ON SIZE ERROR`。请重新翻译这样的程序。

**没有 `ON SIZE ERROR` 时，Java 现在也给出警告；商和除数的小数位合计超过 30 位时，余数可能不同。** 这时两者的乘积只保留 30 位小数。这里合计 36 位：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TINY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 999999999999999998.
       01 B PIC V9(18) VALUE .000000000000000007.
       01 Q PIC V9(18).
       01 R PIC V9(18).
       PROCEDURE DIVISION.
           DIVIDE A BY B GIVING Q REMAINDER R
           DISPLAY R
           GOBACK.
```

各种方式都显示如下，而 Java 过去显示全零：

```text
999994000000000000
```

按 Programming Guide 第 837 页的表，这里的乘积有 18 位小数，最后一位是 1：各种方式都尚未这样实现。请除以小数位较少的数据项，或让商的小数位较少。

超过 30 位的乘方（`**`）还不是这样：仍是长度错误，因为手册没有说明乘方的内部结果有多少位。

## 过短或过长的记录

**在 GnuCOBOL 中，文件的状态先于记录的长度。** 对没有为输出打开的文件执行 `WRITE`，无论长度如何都得到 48。只有在记录本来可以写出或替换时，字符过少的记录才得到 44。这是用 cobc 3.2 测得的。

ISO 由实现者决定，IBM 和 Micro Focus 的手册没有说明。所以在其他所有方言中，两种情况同时成立时运行停止，点为 [`UFI056`](../unspecified-behaviour.md)。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOSHORT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD 3 TO 5.
       01 R.
          02 C PIC 9.
          02 T PIC X OCCURS 2 TO 4 DEPENDING ON C.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           MOVE 1 TO C
           WRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

用 `--dialect GC`，或用 `--dialect IBM --unspecified URR060=unguaranteed --unspecified UFI056=unguaranteed` 时，显示如下。早期 Cobaltite 的第一行是 44，Java 的第二行是 00。用 `--dialect MF --unspecified URR060=unguaranteed` 时显示 48 和 00：在那里，只有 `RECORD VARYING … DEPENDING ON` 的数值会给出无效的长度。

没有 `URR060=unguaranteed` 时，用 `--dialect MF` 或 `IBM` 运行会停在第一个 `WRITE`：出现次数[小于 `OCCURS` 的第一个数](occurs-count.md)。

```text
48
44
```

**过长的记录同样受影响。** 这里 `N` 给出 9 个字符，而文件的记录最多 5 个：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOLONG.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'long.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 5 DEPENDING ON N.
       01 R PIC X(5).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 N PIC 9 VALUE 9.
       PROCEDURE DIVISION.
           WRITE R
           DISPLAY S
           REWRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

用 `--dialect MF` 或 `IBM` 时，运行在第一个 `WRITE` 处以 `UFI056` 停止；早期 Cobaltite 三次都是 44。用 `--unspecified UFI056=unguaranteed` 时显示：

```text
48
49
44
```

## Java 中短记录的末尾

**对所有记录长度相同且不是打印文件（`LINAGE`、`REPORT` 或 `WRITE … ADVANCING`；Micro Focus 见下文）的文件，Java 中的 `WRITE` 和 `REWRITE` 把整个记录区写入文件，与 `run` 和编译的程序相同。** "When the file contains fixed-length records, the entire record area is written to the file"（HRLHLHPDFC0E）。以前 Java 写出短记录和空格。

以下各项都成立时，您的文件受影响：

- 程序用 Micro Focus、IBM 或 ISO 1985 翻译成 Java。
- 文件的某个记录以带 `OCCURS DEPENDING ON` 的表结尾，并且写出时出现次数少于最大次数。
- 所有记录长度相同：写有 `RECORD CONTAINS n` 或 `RECORDING MODE F`；对 Micro Focus，还可以没有任何关于长度的子句，或写有范围 `RECORD CONTAINS n TO m`（如 `1 TO 8`）。对 IBM 和 ISO 1985，范围使记录有几种长度，这样的文件不受影响。

可变格式的文件、`LINE SEQUENTIAL` 文件、打印文件（`LINAGE`、`REPORT` 或 `WRITE … ADVANCING`）和 GnuCOBOL 不受影响。`WRITE … ADVANCING` 中有一种情况受影响：Micro Focus 的磁盘固定格式记录顺序文件中，不带该短语的 `WRITE` [写入记录区](files.md#同时有带和不带-advancing-的-write-的报表)，Java 也是如此。在记录有多种长度的文件中，比最短的记录还短的记录是另一种情况：不写出，状态 44。

**短记录后面常常是前一个记录的末尾。** 在 `SECRET12` 之后，记录 `AA` 在文件中是 `AACRET12`。把这样的文件交给别人时，也就交出了这些内容。需要空格时，请在填写每个记录之前（而不是只做一次）以最大的出现次数把空格传送到记录：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPACED.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "list.dat" ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD CONTAINS 8 CHARACTERS.
       01 R.
          05 LETTER PIC X OCCURS 1 TO 8 DEPENDING ON N.
       WORKING-STORAGE SECTION.
       01 N PIC 9.
       01 I PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
              MOVE 8 TO N
              MOVE SPACES TO R
              IF I = 1
                 MOVE "SECRET12" TO R
              ELSE
                 MOVE 2 TO N
                 MOVE "AA" TO R
              END-IF
              WRITE R
           END-PERFORM
           CLOSE F
           GOBACK.
```

文件内容如下：

```text
SECRET12AA      AA      
```

在 `REWRITE` 之前，空格也会清除读入的内容。请先把需要的内容传送到另一个项：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHORTEN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "list.dat" ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD CONTAINS 8 CHARACTERS.
       01 R.
          05 LETTER PIC X OCCURS 1 TO 8 DEPENDING ON N.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 8.
       01 KEPT PIC X(8).
       PROCEDURE DIVISION.
           OPEN I-O F
           READ F
           MOVE R TO KEPT
           MOVE SPACES TO R
           MOVE 2 TO N
           MOVE KEPT TO R
           REWRITE R
           CLOSE F
           GOBACK.
```

文件中的 `12345678` 变成如下内容；没有 `MOVE SPACES TO R` 时仍是 `12345678`：

```text
12      
```

- 已有的文件保留其中的空格。被扩展或重写的文件会同时含有两种记录，与旧文件比较时会显示差异。这只影响读取出现次数之后那些字节的程序；其他情况下不需要重新生成文件。
- 表不可能有的出现次数会在写出任何内容之前[结束运行](occurs-count.md)，与以前相同。

## ENVIRONMENT-VALUE 的异常

**在 Java 中，用于环境变量的 `DISPLAY` 的短语会执行。** 没有选定名称就给出值，就是异常（HRLHLHPDF80D）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETTING.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(5) VALUE 'on'.
       01 W PIC X(7).
       PROCEDURE DIVISION.
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           DISPLAY 'MODE' UPON ENVIRONMENT-NAME
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           GOBACK.
```

用 `--dialect GC` 或 `MF` 时显示如下；早期 Java 在 Micro Focus 下显示两个空行：

```text
no name
set    
```

## Java 中的国家字符

**在 Java 中，`PIC N` 项的每个字符是一个位置。** `ZERO` 和 `SPACE` 与该项一样长（Enterprise COBOL 6.4 的 Language Reference，第 75、277 和 358 页）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WIDE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC N(4).
       01 K PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           MOVE ZERO TO N
           IF N = ZERO DISPLAY 'zero' ELSE DISPLAY 'not zero' END-IF
           MOVE N'abcd' TO N
           IF N(2:2) = N'bc' DISPLAY 'bc' ELSE DISPLAY 'not bc' END-IF
           INSPECT N TALLYING K FOR CHARACTERS
           DISPLAY K
           GOBACK.
```

用 `--dialect IBM` 时显示如下；早期 Java 显示 `not zero`、`not bc` 和 `8`：

```text
zero
bc
4
```

## 商中有 P 时的余数

**余数按商的项中保存的值计算。** 商 176 在 `PIC 9(3)PP` 中是 100，1234 - 7 * 100 是 534。IBM 大型机方言也是如此：“identifier-3, the quotient”（Enterprise COBOL 6.4 Language Reference，第 338 页）。用 `--dialect IBM` 时程序显示 `001 534`，以前显示 `001 002`。

**对 IBM，带 `ROUNDED` 或商为数字编辑项的同一语句在运行前被拒绝。** 这时商在中间字段中，该页没有说明中间字段是否有该项所没有的那些位。这是 [UAR026](../unspecified-behaviour.md#已登记的点) 这一点；这样的程序以前可以运行，得到 002。请把商放入没有 `P` 的项，或接受 534 并得到警告：`cobaltite run --dialect IBM --unspecified UAR026=unguaranteed PROG.cbl`，或在 `cobaltite.toml` 的 `[unspecified]` 下写 `rules = { UAR026 = "unguaranteed" }`。

**对 Micro Focus，`ARITHMETIC` 不改变余数，而 `REMAINDER"2"` 在这里被拒绝。**

- 用 `$SET ARITHMETIC"VSC2"` 时程序显示 `001 534`，以前显示 `001 002`。求余数用的商是该项中的商（HRLHLHPDF80E）；`ARITHMETIC` 只涉及表达式的中间结果。
- 用 `$SET REMAINDER"2"` 时程序在运行前被拒绝，因为该指令的页面没有说明其商的最后一位在哪里（HRCDRHCDIR96）。这是 [UAR025](../unspecified-behaviour.md#已登记的点) 这一点。请把商放入没有 `P` 的项，或接受 534 并得到警告：`cobaltite run --dialect MF --unspecified UAR025=unguaranteed PROG.cbl`，或在 `cobaltite.toml` 的 `[unspecified]` 下写 `rules = { UAR025 = "unguaranteed" }`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HUNDREDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC 9(3)PP.
       01 R PIC 9(3).
       PROCEDURE DIVISION.
           DIVIDE 1234 BY 7 GIVING T REMAINDER R
           DISPLAY T ' ' R
           GOBACK.
```

用 `--dialect GC` 时显示如下；早期 Java 显示 `00100 002`。用 `--dialect MF` 时显示 `001 534`：

```text
00100 534
```

## Java 中组的初值

**在 Java 中，组的初始字节与 `run` 相同，与组中有哪些项无关。** 组的 `VALUE` 填充整个组，"without consideration for the individual elementary or group items"（HRLHLHPDF40R；Enterprise COBOL 6.4 Language Reference，第 246 页）。除[数据记录之后的部分](#behind-a-record-of-data)外，只有翻译成 Java 的程序曾有不同的字节：请重新翻译。以下程序受影响：

- 把组作为整体使用，组中一个数字项被另一个项重新定义，而程序没有使用这两个项的名称（下面第一个例子）；
- 使用重新定义较短的项的数据项，或包含它的组，或第一个记录比另一个记录短的文件的记录区（下面第二个例子）；
- 规则保留零的符号时（默认 Micro Focus；`run.sign-of-zero`），组的 `VALUE` 使某个数字项成为带负号的零（下面第三个例子）。

数字项被另一个项重新定义，而程序没有使用这两个项的名称时，这个位置曾是零：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT VALUE 'AB12'.
          05 PRODUCT-NUMBER PIC S9(4).
          05 PRODUCT-CODE REDEFINES PRODUCT-NUMBER PIC X(4).
       01 SHOWN PIC X(4).
       PROCEDURE DIVISION.
           MOVE PRODUCT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

用 `--dialect MF`、`IBM` 和 `GC` 时显示如下；早期 Java 显示 `0000`：

```text
AB12
```

重新定义较短的项的项，在较短的项末尾之后曾是空格：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONGER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT VALUE 'AB12XY99'.
          05 SHORT-CODE PIC X(4).
          05 LONG-CODE REDEFINES SHORT-CODE PIC X(6).
          05 STORE PIC X(2).
       PROCEDURE DIVISION.
           DISPLAY SHORT-CODE
           DISPLAY LONG-CODE
           DISPLAY PRODUCT
           GOBACK.
```

用 `--dialect MF` 和 `IBM` 时显示如下；早期 Java 的第二行显示 `AB12`，第三行显示 `AB12  99`：

```text
AB12
AB12XY
AB12XY99
```

- 没有 `VALUE` 时，这些字节是没有 `VALUE` 的数据的字节，例如 IBM 的 X"00"。它们可能写入文件：第一个记录 4 字节、第二个记录 8 字节，而程序只设置前 4 字节时，`WRITE` 第二个记录以前在后面写空格，现在写 X"00"，与 `run` 相同。需要空格时，请先把空格传送到较长的记录。
- 对于没有 `VALUE` 的数据记录，除带有 `VALUE` 的数据项的字节外，后面是 `run.data-without-value` 的字节：Micro Focus 和 RM/COBOL 为空格；给出 `DEFAULTBYTE` 时为该字节（HRCDRHCDIR2L，例如 `DEFAULTBYTE"64"` 为 X"4040"）；IBM 为 X"00"。GnuCOBOL 使用任何一组规则时都是 X"00"，即使没有 `VALUE` 的数据是空格（cobc 3.2，`-std=mf`、`acu` 和 `rm`）。`run`、编译的程序和 Java 相同。例外：起始位置未知时（第一个程序的参数或地址处的记录），Java 中是空格。
- 程序把组作为整体使用，而没有使用较长的项的名称时，Java 会拒绝，尚未实现：`a part of it only by the item which REDEFINES it, or not at all`。

规则保留零的符号时（默认 Micro Focus；`run.sign-of-zero`），带负号的零保留负号（[数字](numbers.md#带负号的零)）。`000p` 在 `PIC S9(4)` 中就是这样的零：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MINUSES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNTS VALUE '000p0012'.
          05 AMOUNT PIC S9(4) OCCURS 2.
       01 TOTAL PIC S9(6).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE AMOUNT(1) TO TOTAL
           DISPLAY TOTAL
           ADD 0 TO AMOUNT(1)
           MOVE AMOUNT(1) TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

用 `--dialect MF` 时显示如下；早期 Java 的第一行显示 `000000+`：

```text
000000-
   0
```

没有 `ADD 0` 时，到 `SHOWN` 的 `MOVE` 会使运行在 `UAR022` 处停止。

<a id="behind-a-record-of-data"></a>

层级 01 的记录，如果顶层的 `REDEFINES` 比第一个描述长，后面是 `run.data-without-value` 的字节，GnuCOBOL 除外：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BEHIND.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT PIC X(4) VALUE 'AB12'.
       01 LONGER REDEFINES PRODUCT PIC X(6).
       PROCEDURE DIVISION.
           IF LONGER(5:2) = SPACES DISPLAY 'SPACES'
           ELSE IF LONGER(5:2) = LOW-VALUES DISPLAY 'LOW-VALUES'
           ELSE DISPLAY 'OTHER' END-IF END-IF
           GOBACK.
```

用 `--dialect MF` 时，`run`、编译的程序和 Java 都显示如下；三者以前都显示 `LOW-VALUES`：

```text
SPACES
```

- 用 `--dialect IBM` 和 `GC` 时显示 `LOW-VALUES`；Micro Focus 使用 `DEFAULTBYTE"0"` 时也是如此。
- 只有在设置这些字节之前读取它们的程序才受影响：比较它们、传送或写出较长的记录，或用其中的数字项计算。这样的数字项与任何没有 `VALUE` 的数字项一样，会使运行以 `error 163` 停止。
- 有 `NOBOUND` 与 `NOBOUNDOPT` 时也相同，下标越过表到达这些字节时也是如此。
- 使用 `COMP-6"1"` 时，11 位及以上数据项前面的空字节在此处也是 X"00"。在组内的重新定义、`EXTERNAL` 记录以及文件的记录区中（`FDCLEAR` 之后也是如此），它以前是 `DEFAULTBYTE` 的字节。页面说明了空字节（HP MPE/iX 5.0 的 compatibility-guide-32），但没有说明重新定义中的空字节：这是我们的理解。无需任何修改。
- 重新定义 `EXTERNAL` 记录的记录中，尚未设置的对象引用为空（HRLHLHPDF40R），所以 `IF O = NULL` 为真。以前运行会在该处停止，并显示 `O does not refer to an object`。无需任何修改。
- 对于 `EXTERNAL` 记录，以上两点只有在运行中第一个含有该记录的程序也这样描述它时才成立。如果只有后面的程序在重新定义中含有对象引用或 `COMP-6` 数据项，则尚未如此：`run` 和编译的程序仍会在该引用处停止，在 Java 中 `IF O = NULL` 为假，空字节仍是 `DEFAULTBYTE` 的字节。请在每个程序中以相同方式描述该记录。
- 需要 X"00" 时，请在使用这些字节之前写 `MOVE LOW-VALUES TO LONGER(5:2)`。

## 索引名的初始值

**在 Java 中，`INIT-BY-TYPE` 打开时，`WORKING-STORAGE SECTION` 中的索引名从 1 开始**（GUID-FC6FFD2F）。

```cobol
      $SET INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRSTONE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          02 C PIC X OCCURS 3 INDEXED BY K.
       01 I PIC 9(9).
       PROCEDURE DIVISION.
           SET I TO K
           DISPLAY I
           GOBACK.
```

用 `--dialect MF` 时显示如下；早期 Java 显示 `538976288`：

```text
000000001
```

## SYNCHRONIZED 空出的字节

**在 Java 中，空出的字节与 `run` 相同。** 这个程序把其中的 X'00' 显示为句点：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SLACK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 M.
          02 N PIC X VALUE 'N'.
          02 O PIC S9(4) COMP-5 SYNC.
       PROCEDURE DIVISION.
           INSPECT M REPLACING ALL LOW-VALUE BY '.'
           DISPLAY M
           GOBACK.
```

用 `--dialect GC` 或 `IBM` 时显示如下；早期 Java 显示 `N ..`：

```text
N...
```

## 非数字字符

**在 Java 中，组保留 `MOVE` 放入的字符，即使其中的数据项是数值。** 被调用的程序放入其参数的字符也是如此。把这样的数值项与字符比较或移动到字符项时，使用它自己的字符；符号在前或单独存放时，早期 Java 会停止。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LETTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          02 N PIC 9(4) VALUE 0.
       PROCEDURE DIVISION.
           MOVE ALL '1A' TO G
           DISPLAY G
           GOBACK.
```

用 `--dialect GC`、`IBM` 或 `MF` 时显示如下；早期 Java 显示 `1111`：

```text
1A1A
```

## 记录区的其余部分

**在 Java 中，`MOVE` 到记录区的一部分不会使其余部分有定义。** 读入较短的记录后，其余部分 "is undefined"（Enterprise COBOL 6.4 的 Language Reference，第 429 页），使用它时运行停止。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'rest.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           MOVE 'XY' TO R(4:2)
           DISPLAY R(1:5)
           DISPLAY R
           CLOSE F
           GOBACK.
```

用 `--dialect IBM` 时，第一个 `DISPLAY` 显示如下，第二个使运行停止；早期 Java 把其余部分显示为空格：

```text
ABCXY
```

消息：

```text
R is used, but READ left it undefined
```

## 较短的记录留下的未定义数据项

**使用 IBM 大型机方言时，语句用到所读记录末尾之后的字节时，运行就在该语句停止。** 这些字节的内容 "is undefined"（Enterprise COBOL 6.4 的 Language Reference，第 429 页）。有两种使用尚未检查，运行会带着字节中的内容继续：`FILE STATUS` 或 `RELATIVE KEY` 之前的表的元素个数，以及 `GIVING` 或 `RETURNING` 之后的数据项的下标和长度。以下也算使用：

- 条件中的指针，如 `IF P = NULL`；
- `WRITE … ADVANCING` 的行数；
- `LINAGE` 的数据项，在一页开始时：`OPEN OUTPUT` 和 `OPEN EXTEND`，以及带 `ADVANCING PAGE` 的或本页已写不下的 `WRITE`（第 190 页）。不换页的 `WRITE` 不使用它们；
- `JSON GENERATE` 和 `XML GENERATE` 写出的内容，以及带 `SUPPRESS … WHEN` 的数据项，因为条件要用到它。不带 `WHEN` 的 `SUPPRESS` 略去的数据项不算使用：因此可以用它略去较短的记录中没有的数据项；
- 语句需要的 `RELATIVE KEY`；
- `JSON GENERATE`、`JSON PARSE` 或 `XML GENERATE` 没有写入、而在其后使用的数据项。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHORTREC.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
          05 K PIC X(3).
          05 N PIC 9(3).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       01 J PIC X(40).
       01 C PIC 99.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC123' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           IF L < 6
              JSON GENERATE J FROM K COUNT C
              DISPLAY J(1:C)
           END-IF
           JSON GENERATE J FROM R COUNT C
           DISPLAY J(1:C)
           CLOSE F
           GOBACK.
```

用 `--dialect IBM` 时，第一个 `JSON GENERATE` 显示如下，第二个使运行停止：

```text
{"K":"ABC"}
```

消息：

```text
N is used, but READ left it undefined
```

使用这样的数据项之前先检查记录的长度，如程序中对 `L` 的检查，或者在 `READ` 之后向该数据项写入内容。

## 用 CALL 传递较短记录的一部分

**使用 IBM 大型机方言时，`CALL` 可以传递所读记录的一部分，即使该记录比其他记录短。** 参数本身必须已经读到。记录中参数之后的内容，只有在被调用程序的形式参数更长时才有关系：两者 "must describe the same number of character positions"（Enterprise COBOL 6.4 的 Language Reference，第 320 页）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PASSPART.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
          05 K PIC X(3).
          05 N PIC X(3).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC123' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SHOWKEY' USING K
           CALL 'NOTTHERE' RETURNING N
              ON EXCEPTION DISPLAY 'NOT THERE'
           END-CALL
           CALL 'SHOWALL' USING K
           GOBACK.
       END PROGRAM PASSPART.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWKEY.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           DISPLAY 'KEY ' A
           GOBACK.
       END PROGRAM SHOWKEY.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWALL.
       DATA DIVISION.
       LINKAGE SECTION.
       01 B PIC X(6).
       PROCEDURE DIVISION USING B.
           DISPLAY 'ALL ' B '|'
           GOBACK.
       END PROGRAM SHOWALL.
```

用 `--dialect IBM` 时，前两个 `CALL` 显示如下，最后一个使运行停止：

```text
KEY ABC
NOT THERE
```

消息：

```text
what is after K in its record is used by SHOWALL, whose parameter B is longer, but READ left it undefined
```

- **形式参数更长：** 使它与实际参数等长，或在 `READ` 之后填充其余部分。在最后一个 `CALL` 之前加上 `MOVE SPACES TO N`，程序就显示 `ALL ABC   |`。只看形式参数的长度，不看被调用程序如何使用它。
- **形式参数中的 `OCCURS DEPENDING ON`** 按最多出现次数计算。自身含有这种表的记录按最大长度传递（第 206 页），因此读到较短的记录之后，其 `CALL` 都会停止。请以 `BY CONTENT` 传递它。
- **`RETURNING` 与不存在的程序：** 该数据项 "is not changed"（第 323 页），因此在 `ON EXCEPTION` 中 `N` 仍是未定义的，`DISPLAY N` 使运行在该处停止。请先写入值，例如在该短语中写 `MOVE SPACES TO N`。
- **由输入描述中的 `[[calls]]`** 代替程序时：只要参数之后有未定义的内容，运行就停止，消息中有 `which is no program of the run`。请在 `READ` 之后填充其余部分。
- **DL/I**（描述中有 `ims` 时的 `CALL 'CBLTDLI'` 或 `CALL 'AIBTDLI'`）和 **MQ**（描述中有 `mq` 时）只要求它们的手册页规定程序填写的字节有值：[只填了一部分的 I/O 区](input/README.md#只填了一部分的-io-区)、[MQI 调用使用的字节](../execution/communication.md#调用使用的字节)。
- **在 Java 中**同样如此，但有以下限制：
  - 被调用程序使用的形式参数不能比数据项长，也不能比部分引用中写出的长度长。用字面量指定程序时，在翻译程序时就被拒绝：`CALL with K, which is shorter than B`。用数据项中的名字或指针指定程序时，运行在 `CALL` 处停止，消息中有 `cannot be called here`，填充了其余部分也一样。请使形式参数与实际参数等长。
  - `R(1:L)` 而 `L` 小于形式参数的长度时：被调用程序得到记录中 `L` 个字符之后的字节，与 `run` 相同。以下情况 Java 在该处传递空格：数据项不在这样的记录中，例如在 `WORKING-STORAGE` 中；形式参数中某个数据项的部分引用超出该数据项；以及超出记录末尾之处，而 `run` 会在那里停止。如果程序同时得到记录本身，例如 `USING R(1:L) R`，并且修改它，那么在使用该部分超过 `L` 个字符之处运行停止。请按形式参数的长度传递，例如 `R(1:3)`。

## PICTURE 后面的逗号

**逗号后面是空格或行尾时，图形到逗号之前结束，逗号不属于图形。** 所以 `PIC 99, VALUE 5` 是两位数字。以前的 Cobaltite 把逗号算进图形，该项就成了编辑项，多出一个字节，它所在的组和记录也随之变长。这条规则适用于每种方言（Micro Focus：HRLHLHCLANU904；Enterprise COBOL 6.4 Language Reference，第 50 页）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PART.
          05 PART-COUNT PIC 99, VALUE 5.
          05 PART-PRICE PIC 9,999, VALUE "1,234".
          05 PART-SHELF PIC 99,.
       PROCEDURE DIVISION.
           MOVE 7 TO PART-SHELF.
           DISPLAY PART "/".
           GOBACK.
```

程序显示如下。以前的 Cobaltite 在 Micro Focus 下显示 `05,1,234 07,/`，在其他方言下拒绝该程序：

```text
051,23407,/
```

- **文件：** 含有这种项的记录现在变短了。请重新写出文件，或者在描述旧文件时把逗号写进图形。
- **要在项中保留逗号，** 请把该子句放在描述项的末尾，逗号后面紧跟句点，如 `PART-SHELF`。
- **现在会被拒绝：**
  - `PIC 99, VALUE "05,"`，消息是 `a number needs a numeric VALUE`。请写 `VALUE 5`。
  - `PIC 9,999, VALUE "1,234,"`，消息是 `the VALUE is longer than the item`。请写 `VALUE "1,234"`。
- **逗号与描述项末尾的句点之间有空格时，** 例如 `PIC 99, .`，逗号是分隔符。在 IBM 方言下它属于图形，`PIC 99. .` 的第一个句点也是如此（Language Reference，第 794 页），前提是图形带上该符号仍然有效。因此在 IBM 方言下，`PIC 99. .` 的项及其记录现在多一个字节：请重新写出文件，或者去掉一个句点。在 ISO 2002 及以后的标准和 Hitachi 方言下，程序被拒绝（`UDT076`）：请写 `PIC 99,.` 或 `PIC 99.`
- **没有空格时，** 例如 `PIC 99,VALUE 5`，逗号属于图形，程序被拒绝。
- **GnuCOBOL** 最多去掉两个逗号（`PIC 99,, VALUE 5`），与 cobc 3.2 相同，并拒绝 `PIC 99., VALUE "12."` 以及紧跟在图形后面的全角空格。

## 描述没有说明的数字和名称

**在 Java 中，如果数字或名称位于输入描述留作未知的参数部分，`GO TO … DEPENDING ON` 和 `CALL` 会使运行停止。** 早期 Java 把这些字节当作数字，所以 `GO TO` 继续执行下一条语句；`CALL` 停止时的消息中，程序名无法读出。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHOICE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 K PIC X.
          05 N PIC S9(9) COMP-5.
          05 P-NAME PIC X(8).
       PROCEDURE DIVISION USING P.
           DISPLAY K
           GO TO FIRST-WAY OTHER-WAY DEPENDING ON N.
           DISPLAY 'NONE'
           GOBACK.
       FIRST-WAY.
           DISPLAY 'FIRST'
           GOBACK.
       OTHER-WAY.
           DISPLAY 'OTHER'
           GOBACK.
```

使用下面的描述（其文件由 `COBALTITE_INPUT` 指定）：

```toml
format = 1

[[parameters]]
name = "P"
rest = "unknown"
[parameters.values]
K = "A"
```

程序显示如下并停止：

```text
A
```

消息：

```text
N is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all
```

在 `[parameters.values]` 下给这样的数据项一个值：

```toml
N = 2
P-NAME = "SUBPROG"
```

## 对数据项的一部分执行 INITIALIZE

**Java 可以翻译带引用修改的数据项的 `INITIALIZE`，与 `run` 和编译后的程序相同：该部分变成空格。** 以前翻译被拒绝，消息是 `not supported in Java: INITIALIZE CODE-1(3:2)`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLEARS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-1 PIC X(6) VALUE "ABCDEF".
       PROCEDURE DIVISION.
           INITIALIZE CODE-1(3:2)
           DISPLAY CODE-1
           STOP RUN.
```

显示：

```text
AB  EF
```

Java 尚不支持数值项（如 `PIC 9(6)`）的一部分：翻译被拒绝，消息是 `not supported in Java: setting some of the digits of CODE-1`。

## INITIALIZE 不改变的 FILLER

**`INITIALIZE` 不向 `FILLER` 放入任何内容，所以输入描述没有说明的 `FILLER` 仍然未知。** 此后使用整个组会使运行停止（HRLHLHPDF90B）。组中有名称的数据项可以使用。

**在 Micro Focus 3.0 及以后，表中的 `FASTINIT` 把第一个元素的 `FILLER` 数据项连同其中的内容复制到其他元素（HRLHLHPDF90B）。** 使用 `NOFASTINIT`（2.3 Update 2 及以前的默认值）时，每个元素保留自己的内容。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPTIED.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 K PIC X.
          05 FILLER PIC XX.
          05 N PIC 9.
       PROCEDURE DIVISION USING P.
           INITIALIZE P
           DISPLAY N
           IF P = SPACES DISPLAY 'EMPTY' END-IF
           GOBACK.
```

使用上面程序 `CHOICE` 的描述，但不给出 `K` 的值，程序显示以下内容后停止：

```text
0
```

消息：

```text
P is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all
```

在 `INITIALIZE` 之前写 `MOVE SPACES TO P`，或在描述中给出 `rest = "spaces"`。

## Java 中位于 copybook 的报表

**无论 `RD` 和 `GENERATE` 在哪里，Java 程序都会累加报表的合计，与 `run` 和编译后的程序相同**（HRLHLHRWRI10）。在早期 Cobaltite 中，如果条目与 `GENERATE` 不在同一个文件中，每个带 `SUM` 的项都是 0：`RD` 在 copybook 中、`GENERATE` 在 copybook 中，或者两者在两个 copybook 中。当时没有任何提示。例如，程序的报表节中有 `copy "list.cpy".`，而 `list.cpy` 是：

```cobol
rd r1 control is c.
01 d1 type detail line plus 1.
 02 column 1 pic x value "D".
 02 column 2 pic 9(6) source a.
01 type control footing c line plus 1.
 02 column 1 pic x value "T".
 02 column 2 pic 9(6) sum a.
```

`A` 先为 1、再为 20 时执行 `GENERATE D1`，打印以下内容，而以前最后一行是 `T000000`：

```text
D000001
D000020
T000021
```

还有一个结果是错的。`ag.cpy` 中有 `ADD 1 TO A` 和 `GENERATE D1`，并且两次复制前后相接时，第二份中的 `ADD` 执行了两次：

```cobol
    copy "ag.cpy".
    copy "ag.cpy".
```

**以前能继续运行的程序现在可能停止。** 如果 `SUM` 的项中有不是数字的字符，例如 `PIC 9(4)` 中的 `ab12`，早期的 Java 程序在 `RD` 或 `GENERATE` 位于 copybook 时不累加该项，打印 0 并继续运行。现在它在这条 `GENERATE` 处以状态 3（Micro Focus 为 [255](status.md#a-run-time-error-ends-with-255)）停止，与 `run` 和编译后的程序相同。Micro Focus 下它写出以下内容，其中没有源代码中的位置，而 `run` 会指出位置：

```text
'ab12' is not a number (error 163, COBRT163: the characters of a numeric item do not agree with its picture)
```

请在 `GENERATE` 之前给该项赋一个数值，或者用 `IF A NUMERIC` 检查它。

- **受影响的程序：** 翻译为 Java、有报表节并使用 `COPY` 的程序。`run` 和编译后的程序一直是正确的。
- **怎么做：** 重新翻译程序，并重新生成报表。这种程序改变过的项（如这里的 `A`）在文件中也可能是错的。

## 屏幕上组项的子句

**Micro Focus 屏幕节中组项上的子句，对组中每个可以有该子句的项都有效**，即使 `DISPLAY` 或 `ACCEPT` 只指定其中一项。同一子句出现在多个层次时，最内层的有效（HRLHLHPDF501）。`run` 和编译后的程序都是如此；Java 拒绝所有屏幕。

| 组项上的子句 | 早期 Cobaltite | 现在 |
| --- | --- | --- |
| `JUSTIFIED` | 被忽略 | 对字母数字项和字母项有效，对数字项和编辑项无效（HRLHLHPDF50G、HRLHLHPDF40B） |
| `BLANK WHEN ZERO`，组中有数字项 | 被忽略，后来被拒绝 | 对不带 `S` 的数字项和数字编辑项有效（HRLHLHPDF506）；在 `NOBWZSTAR` 下对带 `*` 的图像无效 |
| `BLANK SCREEN`，并且 `DISPLAY` 组中的一项 | 屏幕的其余部分保留 | 先清除屏幕，与 `DISPLAY` 该组相同（HRLHLHPDF505）。使用过窗口语法（`DISPLAY WINDOW`）之后，运行在此以 `USC038` 停止，与 `BLANK SCREEN` 写在该项上时相同 |
| 项或组项的 `CONTROL` 中有 `NO BLANK SCREEN`，而外层组项有 `BLANK SCREEN` | `DISPLAY` 该组时清除屏幕 | 这些词对该项有效。如果所显示的另一项仍有 `BLANK SCREEN`，屏幕会被清除（HRLHLHPDF509） |
| `BLANK SCREEN` 写在不是第一个的组项或项上 | 它前面的条目所显示的内容被清除 | 无论子句写在哪里，屏幕都在显示任何内容之前清除一次（HRLHLHPDF505） |
| 项或组项的 `CONTROL` 数据项中有 `NO` 加上某子句的另一种形式：`NO BLANK LINE` 与 `BLANK SCREEN`、`NO LOWLIGHT` 与 `HIGHLIGHT`、`NO LOWER` 与 `UPPER`、`NO ERASE EOL` 与 `ERASE EOS`，以及各自相反的情形 | 子句被取消 | 子句保留：`NO` 只取消它指明的那种形式（HRLHLHPDF509） |
| `CONTROL` 的数据项中有 `BLANK SCREEN` | 组中的每一项都清除屏幕，只剩下最后一项 | 在显示所有项之前清除一次 |
| `PROMPT CHARACTER '*'`，而项上有不带字符的 `PROMPT` | `*` | 默认的提示字符，这里是空格 |
| `BELL`、`ERASE`、`BLANK LINE` | 对该组执行一次 | 运行之前拒绝（`USC051`） |
| `SIGN … SEPARATE` | 被忽略 | 运行之前拒绝（`USC052`） |

无论写在项上还是组项上，光标位于字段中时 `BLANK WHEN ZERO` 不起作用：此时 `ACCEPT` 显示其中的零（HRLHLHPDF506）。早期 Cobaltite 显示空格。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GROUPED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STOCK PIC 99 VALUE 0.
       01 KIND-OF PIC XX VALUE "kg".
       SCREEN SECTION.
       01 STOCK-FORM BLANK SCREEN JUSTIFIED BLANK WHEN ZERO.
          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.
          05 F-STOCK LINE 2 COLUMN 1 PIC 99 FROM STOCK.
          05 LINE 3 COLUMN 1 VALUE "end".
       PROCEDURE DIVISION.
           DISPLAY STOCK-FORM
           MOVE 7 TO STOCK
           DISPLAY F-STOCK
           STOP RUN.
```

第一条 `DISPLAY` 显示 `   kg` 和 `end`，库存处没有内容。第二条清除屏幕，所以最后剩下以下内容（[输入描述](input/README.md#按键)中为 `keys = []`）：

```text
--- screen at the end, cursor at 2,3 ---

07
---
```

如果只想在显示整个画面时清除屏幕，请把 `BLANK SCREEN` 写成单独的条目，Micro Focus 的示例就是这样写的：

```cobol
       01 STOCK-FORM.
          05 BLANK SCREEN.
          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.
```

**组项上的 `BELL`、`ERASE`、`BLANK LINE` 和 `SIGN` 默认被拒绝。** 它们各自的页面只允许用于基本项，而屏幕条目的页面把组项的每个子句都传给下面的项（[证据](../../evidence/micro-focus.md#mf-screen-group-clauses)）。写 `01 STOCK-FORM ERASE EOS.` 时，消息的开头是：

```text
not supported: ERASE EOS at the screen group STOCK-FORM, as it is allowed only with elementary items (HRLHLHPDF50A): write it at the first elementary item in the group, with its LINE and COLUMN (USC051
```

- 请把 `BELL`、`ERASE` 或 `BLANK LINE` 写在第一个基本项上，而不是组中的组项上：`05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF ERASE EOS.` 此时 `ERASE` 和 `BLANK LINE` 从该项的位置开始。如果组项原来有别的 `LINE` 或 `COLUMN`，或者没有，以前清除的范围会有所不同。
- 请在每个带 `S` 的基本项上写 `SIGN LEADING SEPARATE` 或 `SIGN TRAILING SEPARATE`。没有 `SEPARATE` 的 `SIGN` 在那里也不支持。
- `--unspecified USC051=unguaranteed` 在显示组项本身时执行一次该子句，并给出警告。`--unspecified USC052=unguaranteed` 忽略 `SIGN`。
- 对其他方言的源代码使用 Micro Focus 的规则时，例如 `--dialect ACU --rules MF`，只有 `CONTROL` 中 `NO` 的那一行适用。除此之外，这样的程序显示的内容与以前相同。

## 另一个运行打开着的相对文件或索引文件

**一个运行正在写的相对文件或索引文件，其他运行都不能打开；一个运行正在读的文件，其他运行只能以 `INPUT` 打开。** 早期 Cobaltite 让双方都以状态 00 打开，最后关闭文件的运行会抵消另一个运行写入的内容。这适用于 GnuCOBOL、IBM 大型机的各方言和 ISO 1985，`run`、编译后的程序和 Java 都是如此，彼此同时运行时也一样。它们的顺序文件仍像以前一样打开。Micro Focus 有[自己的规则](input/README.md#另一个运行打开着的文件micro-focus)。

| 方言 | 失败的 `OPEN` | 依据 |
| --- | --- | --- |
| GnuCOBOL | 61 | cobc 3.2 对相对文件给出此状态。使用 Berkeley DB 的索引文件在那里双方都能打开，并丢失一项修改；这里同样是 61 |
| IBM | 93 | 除 QSAM 以外的所有文件："Resource unavailable"（Enterprise COBOL 6.5 Language Reference，第 312 页）。一个运行写，或几个运行读，与 `SHAREOPTIONS(1)` 相同（SC23-6855-02，第 199 页） |
| ISO 1985 | 没有状态：运行以退出码 3 停止 | 标准把编号留给实现者（VIII-5、IX-6），这里没有定义 |

失败的 `OPEN` 不作任何改动，`OPEN OUTPUT` 也不清空文件。程序可以检查状态：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUSY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK ASSIGN TO "stock.dat"
               ORGANIZATION IS RELATIVE
               ACCESS MODE IS DYNAMIC
               RELATIVE KEY IS STOCK-NUMBER
               FILE STATUS IS FILE-STATE.
       DATA DIVISION.
       FILE SECTION.
       FD STOCK.
       01 STOCK-RECORD PIC X(6).
       WORKING-STORAGE SECTION.
       01 FILE-STATE PIC XX.
       01 STOCK-NUMBER PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           OPEN I-O STOCK.
           IF FILE-STATE = "61" OR "93"
               DISPLAY "STOCK is in use, start this program again later"
               STOP RUN
           END-IF.
           READ STOCK.
           DISPLAY FILE-STATE " " STOCK-RECORD.
           CLOSE STOCK.
           STOP RUN.
```

使用 `--dialect GC` 或 `IBM` 时，如果另一个运行打开着该文件，显示如下内容，否则显示记录：

```text
STOCK is in use, start this program again later
```

使用 `--dialect ISO:1985` 时，无论程序有没有 `FILE STATUS` 或 `USE` 过程，运行都以下面的消息停止：

`not supported: OPEN I-O of the file STOCK (stock.dat), which another run has open: X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and there is none here; the file was not opened. Start this run again when the other one has closed it`

- **没有 `FILE STATUS` 和 `USE` 过程时**，运行以退出码 3 停止，消息为 `opening STOCK (stock.dat) failed with the status 61` 或 `93`。请加上 `FILE STATUS`，或依次启动各个运行。
- **只读取的程序**，例如清单或报表，在另一个运行写文件时也不能打开它。请在另一个运行关闭文件之后再启动，或使用副本。
- **`SORT` 的 `USING` 或 `GIVING`** 使用这样的文件时：GnuCOBOL 的 `SORT-RETURN` 为 16，不进行排序；ISO 1985 的运行停止。IBM 的运行也停止，消息为 `opening STOCK (stock.dat) failed with the status 93`；如果该文件有 `USE` 过程，则先执行它，它把 16 放入 `SORT-RETURN` 时程序继续运行。
- **用两个 `SELECT` 同时读和写该文件的运行**，在写入的一方关闭之前不让其他运行打开它。之后只有读取的一方打开着时，其他运行也可以读取。
- **GnuCOBOL 中有关共享的子句不起作用**，与 cobc 3.2 相同：`LOCK MODE`、`SHARING` 和 `WITH LOCK`。IBM 的 `SHAREOPTIONS` 2 至 4 和 `DISP` 不在程序中，无法指定。
- **运行不能在文件夹中创建文件时**，运行像以前一样继续，写文件的运行给出警告 `other runs are not kept from the file`。请让运行有权在该文件夹中创建文件：锁是数据旁边的空文件 `stock.dat.cobaltite-lock`。
- **被强制结束的运行**不会妨碍其他运行：系统会释放它的锁。
- **在 Windows 上没有试过。** 系统可能在运行结束后短时间内仍保留它的锁；要写文件的 `OPEN` 在失败之前会重试 0.2 秒。

## 调用方是其他方言程序时的文件

**Micro Focus 程序打开同一运行中另一个程序打开着的相对文件或索引文件时，无论那个程序是哪种方言，状态都是 9/065，除非双方都是 `INPUT`。** `OPEN` 的表适用于每个文件连接符（HRLHLHPDFA07）。以前使用 `run` 和编译后的程序时，`OPEN` 的状态为 00，而对索引文件的两项修改会丢失一项。请在 `CALL` 之前 `CLOSE` 该文件。

- 对这样的文件，Micro Focus 程序的 `CBL_COPY_FILE`、`CBL_OPEN_FILE` 和 `DELETE FILE` 会停止运行（`UCA060`、`UCA056`、`UFI069`），与 Micro Focus 的文件相同。请先 `CLOSE`。
- COBOL 3.2、Object COBOL 4.1 和级别 10 及以下不检查自己运行单元中的文件。这些版本的程序在 `OPEN` 处以 `UFI024` 停止，除非双方都是 `INPUT`；以前状态为 00。请在 `CALL` 之前 `CLOSE` 该文件，或用 `--unspecified UFI024=unguaranteed` 接受双方同时打开：这时索引文件的内容由最后的 `CLOSE` 决定。
- 反过来，GnuCOBOL、IBM 或 ISO 1985 程序打开 Micro Focus 程序在该运行中没有关闭的文件时，状态与以前一样为 00。如果那个程序共享该文件（例如使用 `LOCK MODE IS AUTOMATIC`）并修改了记录，`OPEN` 会被拒绝，消息含 `has changes of Micro Focus programs which are not in the data file yet`，这也与以前一样：请先在 Micro Focus 程序中 `CLOSE` 该文件。

## 一个索引文件的两个 SELECT

**使用 IBM 和 ISO 1985 时，一个运行中打开同一索引文件的两个文件共用它的记录。** 各自立即看到对方写入的内容，无论按什么次序关闭，都不会丢失修改。两者在同一个程序中，还是在互相调用的程序中，都一样。相对文件以前就是如此。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWICE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "twice.dat" ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC RECORD KEY IS F-KEY
               FILE STATUS IS S.
           SELECT G ASSIGN TO "twice.dat" ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC RECORD KEY IS G-KEY
               FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 F-RECORD.
          02 F-KEY PIC X.
          02 F-TEXT PIC X(4).
       FD G.
       01 G-RECORD.
          02 G-KEY PIC X.
          02 G-TEXT PIC X(4).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "1 old" TO F-RECORD. WRITE F-RECORD.
           MOVE "2 old" TO F-RECORD. WRITE F-RECORD.
           CLOSE F.
           OPEN I-O F.
           OPEN I-O G.
           MOVE "1 new" TO F-RECORD. REWRITE F-RECORD.
           MOVE "2 new" TO G-RECORD. REWRITE G-RECORD.
           CLOSE F.
           CLOSE G.
           OPEN INPUT F.
           READ F NEXT RECORD. DISPLAY F-RECORD.
           READ F NEXT RECORD. DISPLAY F-RECORD.
           CLOSE F.
           STOP RUN.
```

使用 `--dialect IBM` 或 `ISO:1985` 时，显示两项修改。早期 Cobaltite 显示 `1 old`：

```text
1 new
2 new
```

一个数据集使用一套控制块结构是 VSAM 的默认方式（SC23-6855-02，第 194 页），`REWRITE` 替换文件中的记录（X3.23-1985，IX-33）。

| 程序中 | 早期 Cobaltite | 现在 |
| --- | --- | --- |
| 双方都写入同一个键的记录 | 双方都是 00 | 第二个为 22 |
| 两者对文件的描述有不同的备用键，且其中一个可以写 | 双方都是 00 | 第二个的 `OPEN` 为 39（Enterprise COBOL 6.5 Programming Guide，第 207 页；X3.23-1985，IX-11、XVII-76） |
| 同上，但双方都以 `INPUT` 打开，或其中一个已关闭 | 00 | 00：各自按自己的键读取记录 |
| 两者对文件的描述有不同的记录长度，无论以何种方式打开 | 双方都是 00，或者按文件大小为 39 | 第二个的 `OPEN` 为 39，见[下文](#记录长度不同的两个-select) |
| 同上，或记录长度不同，但一个以 `INPUT` 打开，另一个 `OPEN OUTPUT`：转换文件的程序 | 00 | 00：读取方保留它原有的记录 |
| 一方 `OPEN OUTPUT`，而另一方以 `I-O`、`OUTPUT` 或 `EXTEND` 打开着 | 另一方的 `CLOSE` 把旧记录写回 | 文件对双方都清空 |
| 一方 `OPEN OUTPUT`，而另一方以 `INPUT` 打开着 | 读取方保留它原有的记录 | 相同：程序可以用一个 `SELECT` 读文件，用另一个重新写入 |
| 对另一方在 `READ` 之后删除的记录进行顺序存取的 `REWRITE` 或 `DELETE` | 00，修改丢失 | 运行停止（[`UFI028`](input/README.md#被本运行的另一个文件删除的记录)） |

- **备用键的次序和 `WITH DUPLICATES` 可以不同**：这不算不同的描述。每个 `WRITE` 依照它所用的 `SELECT`。
- **同一文件的两个名称算作一个文件**，符号链接和硬链接都是如此。有些网络驱动器不说明一个名称指向哪个文件：在那里两个硬链接各有自己的记录，最后的 `CLOSE` 生效。在 Windows 上，`CLOSE` 修改过的文件之后也是如此：`CLOSE` 为该名称建立新文件，另一个硬链接保留旧记录。请在两者中使用同一个名称。
- **39 总是给第二个 `OPEN`，即使错的是第一个。** 数据文件不说明自己的键。键不同的 `SELECT` 单独打开时像以前一样得到 00，此时正确的那个得到 39。请在两者中写相同的键和相同的记录长度。
- **GnuCOBOL 保持不变**，与使用 Berkeley DB 的 cobc 3.2 相同：各自使用 `OPEN` 时的文件内容，最后的 `CLOSE` 生效。请在第二个写入之前 `CLOSE` 第一个。记录长度不同时运行停止，见[下文](#记录长度不同的两个-select)。

## 记录长度不同的两个 SELECT

**运行已经打开的相对文件或索引文件，不会再由记录长度不同的 `SELECT` 打开第二次。** 使用 IBM 和 ISO 1985 时，第二个 `OPEN` 为 39（Enterprise COBOL 6.5 Programming Guide，第 207 页；X3.23-1985，XVII-75）。使用 GnuCOBOL 时，运行以退出码 3 停止。文件保持原样。

```text
not supported: OPEN I-O of the file G (stock.dat) with a longest record of 12 characters, while the run has it open by the file F with a longest record of 8 characters: cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one. The file was not opened. Give both files the longest record with which the data file was made. To use another one, copy the records into a new file first
```

| 同一运行中的程序 | 早期 Cobaltite | 现在 |
| --- | --- | --- |
| 相对文件，双方都只读取，或者只有记录与文件相符的一方写入 | 运行正确（IBM：用较长的描述 `READ` 较短的记录时为 04） | 第二个为 39；GnuCOBOL：运行停止。请让双方都使用该文件的记录长度 |
| 相对文件，另一方写入，或双方都写入 | 00，`CLOSE` 之后其中一个或两个都无法再打开文件 | 相同 |
| 记录为一种长度的索引文件，IBM 和 ISO 1985 | 第二个按文件大小为 39 或 00；为 00 时读到的是两条记录的片段 | 总是 39 |
| 双方的记录都有多种长度（`RECORD VARYING`，或长度不同的多个记录描述）而最长记录不同的索引文件，IBM 和 ISO 1985 | 第二个为 00；双方都只读取时，各自读到完整的记录（例如最长 8 个和 12 个字符） | 第二个为 39。在两个 `SELECT` 中都写建立数据文件时的最长记录 |
| 索引文件，GnuCOBOL | 相同 | 运行停止，即使程序在 `FILE STATUS` 中检查 39 |

- **让两个文件都使用建立数据文件时的记录**，而不只是彼此相同：双方都用错误的长度时，索引文件可能以 00 打开并丢失记录。以 `OPEN OUTPUT` 建立文件的程序中有正确的记录。比数据文件中记录短的记录描述，在末尾加上例如 `02 FILLER PIC X(4)`；比它长的要截短到相同长度。
- **要加长文件的记录，请把记录复制到新文件**，如下面的程序所示。不要一边读取一边重新写入相对文件：`OPEN OUTPUT` 对读取方也会清空它。
- **消息中的 `made anew by the file G`**：本运行在另一个文件读取时，由 `G` 以 `OUTPUT` 打开了该文件。从那时起文件中是 `G` 的记录，因此请用与 `G` 相同的描述打开它。
- **一种长度的记录和多种长度的记录**（`RECORD VARYING`，或长度不同的多个记录描述）对索引文件是两种类型，即使最长的记录相同。在 GnuCOBOL 中，两个都有多种长度的描述可以同时打开，与 cobc 3.2 相同。
- **文件只被读取时，允许同时 `OPEN OUTPUT`**：它会重新建立文件。索引文件的读取方保留它原有的记录。
- **以下情况没有区别：** 用两个硬链接指定文件，或者两者在同一运行的两个程序中。
- **单独打开的 `SELECT` 不做这项检查。** 更长或更短的记录可能得到 00，之后的 `REWRITE` 会损坏文件。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LENGTHEN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT SHORT-FILE ASSIGN TO "stock.dat"
               ORGANIZATION IS RELATIVE ACCESS MODE IS SEQUENTIAL
               RELATIVE KEY IS RECORD-NUMBER FILE STATUS IS OLD-STATE.
           SELECT LONG-FILE ASSIGN TO "stock.new"
               ORGANIZATION IS RELATIVE ACCESS MODE IS RANDOM
               RELATIVE KEY IS RECORD-NUMBER FILE STATUS IS NEW-STATE.
       DATA DIVISION.
       FILE SECTION.
       FD SHORT-FILE.
       01 OLD-RECORD.
          02 OLD-KEY PIC 9(4).
          02 OLD-TEXT PIC X(4).
       FD LONG-FILE.
       01 NEW-RECORD.
          02 NEW-KEY PIC 9(4).
          02 NEW-TEXT PIC X(8).
       WORKING-STORAGE SECTION.
       01 RECORD-NUMBER PIC 9(4).
       01 OLD-STATE PIC XX.
       01 NEW-STATE PIC XX.
       PROCEDURE DIVISION.
           OPEN INPUT SHORT-FILE.
           OPEN OUTPUT LONG-FILE.
           IF OLD-STATE NOT = "00" OR NEW-STATE NOT = "00"
               DISPLAY "NOT OPENED " OLD-STATE " " NEW-STATE
               STOP RUN.
           READ SHORT-FILE NEXT RECORD.
           PERFORM UNTIL OLD-STATE NOT = "00"
               MOVE OLD-KEY TO NEW-KEY
               MOVE OLD-TEXT TO NEW-TEXT
               WRITE NEW-RECORD
               IF NEW-STATE NOT = "00"
                   DISPLAY "NOT WRITTEN " NEW-KEY " " NEW-STATE
               END-IF
               READ SHORT-FILE NEXT RECORD
           END-PERFORM.
           DISPLAY "END " OLD-STATE.
           CLOSE SHORT-FILE.
           CLOSE LONG-FILE.
           STOP RUN.
```

## GnuCOBOL 字面量中的制表符

**使用 `--dialect GC` 时，源程序中的制表符是到下一个制表位为止的空格，字面量中也一样。** 制表位是行中每 8 列一个，按字节计，与 cobc 3.2 相同（实测），copybook、`REPLACE`、续行的字面量和自由格式中也是如此。因此字面量的字符和长度可能不同，与含有真正制表符的文件比较时会不相等。

这个程序的第一个字面量在 `A` 和 `B` 之间有一个制表符，位于第 31 列：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TABBED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(12) VALUE "A	B".
       01 T PIC X VALUE X"09".
       PROCEDURE DIVISION.
           DISPLAY A "|"
           MOVE "A" & X"09" & "B" TO A
           DISPLAY A "|"
           IF A(2:1) = T
               DISPLAY "tab"
           END-IF
           GOBACK.
```

它显示

```text
A  B        |
A	B         |
tab
```

- 需要真正的制表符时写 `X"09"`，如第二个字面量。
- `--tab-length n` 或项目的 `tab-length` 给出其他制表位，与 cobc 的 `-ftab-width=n` 相同。使用 `--tab-stops` 时制表符移到那些制表位；cobc 没有这样的选项。
- 除了有 [`SOURCETABSTOP`](../dialects/compatibility/options.md) 的 Micro Focus，其他方言把制表符保留为 `X"09"`。NetCOBOL 的规则就是如此（J2UL-2305-03Z0，第 583 页），IBM 的手册和 1985 年标准没有提到制表符。RM/COBOL（User's Guide 12，第 150 页）、ACUCOBOL-GT（Reference Manual 8.1.3，第 2-10 页）和日立（3021-3-602-50，第 741 页）也是空格，这里尚未实现：请直接写空格或 `X"09"`。
- Pro\*COBOL 的 `EXEC SQL` 字面量中的[制表符仍被拒绝](input/procobol-options.md#procobol-tab)（`USQ052`）。

## 两种方言同时运行时零的负号

**负数的数字被截成零时是否保留负号，取决于语句所在的程序。** Micro Focus 保留（HRLHLHDPF60RS005），IBM 大型机方言不保留。作为数字两者都是零。它们的字节不同，编辑项会显示符号；把这样的零 `MOVE` 到显示符号的编辑项时，Micro Focus 的程序会停止，与它单独运行时相同。

```toml
[source]
format = "fixed"
dialect = "ibm"

[[override]]
files = "*MF.cbl"
dialect = "mf"
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUTIBM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 G.
          05 A PIC S9(3) COMP-3.
       PROCEDURE DIVISION.
           MOVE B TO A
           IF G = X'000D' DISPLAY 'CUTIBM: MINUS'
           ELSE DISPLAY 'CUTIBM: PLUS' END-IF
           CALL 'CUTMF'
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUTMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 G.
          05 A PIC S9(3) COMP-3.
       PROCEDURE DIVISION.
           MOVE B TO A
           IF G = X'000D' DISPLAY 'CUTMF: MINUS'
           ELSE DISPLAY 'CUTMF: PLUS' END-IF
           GOBACK.
```

`cobaltite run --project . CUTIBM.cbl CUTMF.cbl` 显示如下，翻译成 Java 的程序也相同。早期的 `run` 显示 `CUTMF: PLUS`，因为运行从 IBM 的程序开始。`compile` 拒绝把两者放在一起，消息是 `not supported when compiling: programs which are compiled with different rules for CALL`。

```text
CUTIBM: PLUS
CUTMF: MINUS
```

由 IBM 程序调用、并编辑这样的数字的 Micro Focus 程序：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWIBM.
       PROCEDURE DIVISION.
           CALL 'SHOWMF'
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 A PIC S9(3) COMP-3.
       01 E PIC -(4)9.
       PROCEDURE DIVISION.
           MOVE B TO E
           DISPLAY '[' E ']'
           MOVE B TO A
           MOVE A TO E
           DISPLAY '[' E ']'
           GOBACK.
```

早期的 `run` 两次都显示 `[    0]`。现在 `cobaltite run --project . SHOWIBM.cbl SHOWMF.cbl` 和翻译成 Java 的程序显示：

```text
[   -0]
```

然后在第二条向 `E` 的 `MOVE` 处停止，因为没有页面说明这个零在那里是否算作负数（[UAR022](../unspecified-behaviour.md#已登记的点)）：

```text
not supported: moving zero with the sign of a negative number to or from a numeric-edited item (HRLHLHPDF40G, HRLHLHDPF60RS005)
```

应该怎么做：在该 `MOVE` 之前写 `ADD 0 TO A`，因为它的结果是零，而零不是负数；或用 `--unspecified UAR022=unguaranteed` 接受。两种做法都会接着显示 `[    0]`（[带负号的零](numbers.md#带负号的零)）。

## 调试行

第 7 列为 `D` 的行，如果所在程序或其外层程序有 `WITH DEBUGGING MODE`，就是程序文本，否则是注释。该子句的作用到有它的程序结束为止（HRLHLHPDF203）；对 GnuCOBOL 则到文件末尾。对 Hitachi，该子句只是注释，这些行在这里是注释（3021-3-602-50）。`run`、编译后的程序、Java、`check`、lint、编辑器和 `analyze` 对这种行的读法相同。`parse`、`query`、`batch` 和 `format` 按原样显示它。RM/COBOL 尚未完成：该子句也到文件末尾为止，它之前的行被拒绝，它与 `OBJECT-COMPUTER` 段落之间的行是程序文本，而按其手册这些行是注释（RM/COBOL 12 Language Reference，第 31、32、61 页）。对 IBM 和 ISO 1985，没有该子句时不处理这种行上的 `COPY` 或 `REPLACE`；按其手册应处理（尚未支持）。

下面的文件中只有第一个程序有该子句：

```cobol
       PROGRAM-ID. MAINPROG.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       PROCEDURE DIVISION.
      D    DISPLAY "debug 1"
           CALL "SUBPROG"
           STOP RUN.
       END PROGRAM MAINPROG.
       PROGRAM-ID. SUBPROG.
       PROCEDURE DIVISION.
      D    DISPLAY "debug 2"
           DISPLAY "sub"
           GOBACK.
       END PROGRAM SUBPROG.
```

显示：

```text
debug 1
sub
```

使用 `--dialect GC` 时还显示 `debug 2`。使用 Micro Focus、IBM 和 ISO 1985 时，如果要执行 `SUBPROG` 的调试行，在其中也写 `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`。

`COPY`、`REPLACE` 和 `EXEC SQL INCLUDE` 可以从这种行的第 8 列开始（RM/COBOL 除外）。

下列情况在运行前拒绝，`check` 也会报告（GnuCOBOL、Hitachi 和 RM/COBOL 除外）：

| 消息 | 怎么做 |
| --- | --- |
| `the debugging line in line 12 stands before WITH DEBUGGING MODE of its program, and is read as a comment` | 把该行放到子句之后 |
| `the debugging line in line 12 is read as a comment, though REPLACE or COPY REPLACING makes WITH DEBUGGING MODE in its program` | 把子句本身写在源程序或副本文件中 |
| `the debugging line in line 12 is read as program text, though REPLACE or COPY REPLACING takes WITH DEBUGGING MODE out of its program` | 从源程序或副本文件中删除子句本身，或不要替换它 |
| `the debugging line in line 12 is read as program text, though its program is not WITH DEBUGGING MODE: either the end of a unit before it which has the clause was not found, or REPLACE or COPY REPLACING takes the clause out of this one` | 把每个有该子句的程序的名字和结束标记（如 `END PROGRAM MAINPROG.`），以及需要生效的子句，直接写在源程序或副本文件中，不要由 `REPLACE` 生成 |

下列情况只由 `check`、lint、编辑器和 `analyze` 报告：

| 消息 | 怎么做 |
| --- | --- |
| `the debugging lines from line 12 on are read as comments: WITH DEBUGGING MODE can be in what was not read before them` | 给出 `--preprocess`，或在项目中删除 `expand = false`；否则找到缺少的副本文件 |
| `the debugging lines from line 12 on are read as comments: whether they are program text depends on the source which copies this file` | 无需处理：这是单独检查的副本文件 |
| `the debugging lines from line 12 on are read as comments: Hitachi takes them for program text by the option -DebugLine and not by WITH DEBUGGING MODE (3021-3-602-50), and that option is not known here` | 无需处理：不读取该选项（3021-3-602-50） |

### 不起作用的调试行

对 GnuCOBOL，下面的程序不执行调试行就运行，也没有任何报告。其中写有 `WITH DEBUGGING MODE`，但它不是子句。

在注释项中：`AUTHOR` 之后 B 区的内容仍是它的文本，所以这个程序没有 ENVIRONMENT DIVISION。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINPROG.
       AUTHOR. J. SMITH.
           ENVIRONMENT DIVISION.
           CONFIGURATION SECTION.
           SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       PROCEDURE DIVISION.
      D    DISPLAY "debug"
           DISPLAY "end"
           STOP RUN.
```

只显示 `end`。让 `ENVIRONMENT DIVISION`、`CONFIGURATION SECTION` 和 `SOURCE-COMPUTER` 从第 8 列开始，就显示 `debug` 和 `end`。

在 `REPLACE` 的伪文本中：那是用于其他位置的文本。

```cobol
       PROGRAM-ID. MAINPROG.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC.
       REPLACE ==OLD-MODE== BY ==WITH DEBUGGING MODE==.
       PROCEDURE DIVISION.
      D    DISPLAY "debug"
           DISPLAY "end"
           STOP RUN.
```

这个程序有 `REPLACE`，用 `--preprocess` 运行：同样只显示 `end`。写成 `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`，就显示 `debug` 和 `end`。

## Java 的类名

**如果程序的类会遮住翻译所用的 Java 类，类名后面就加一个数字。** COBOL 名称不变：`CALL` 和消息仍用它。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOCAL-DATE.
       PROCEDURE DIVISION.
           DISPLAY 'today'
           GOBACK.
```

翻译后启动带数字的类：

```sh
cobaltite java --dialect GC --classes -o out LOCAL-DATE.cbl
java -cp out LocalDate2
```

显示：

```text
today
```

## 下标中的部分引用

**`T(FUNCTION NUMVAL(P(1:1)))` 这样的元素是 T 的整个元素，类别和长度都是 T 的：部分引用属于 P（HRLHLHCLANU045F005）。** 每条语句对它的处理与对 `T(2)` 相同。`T(LENGTH OF P(1:2))` 以及其他带有部分引用的下标也是如此，前提是方言接受这种下标：对 IBM，带函数的表达式（如 `T(J + FUNCTION NUMVAL(Q))`）仍被拒绝。

**以下语句现在能运行，早期 Cobaltite 拒绝它们：** 算术语句、`PERFORM … TIMES` 和 `VARYING`、`GO TO … DEPENDING ON`、`SET … UP BY`、`STRING` 和 `UNSTRING` 的 `POINTER` 与 `COUNT IN`、`INSPECT`，以及指针的 `SET`。使用 Micro Focus 时还有：

- 带调用原型或按程序头进行的 `CALL`，其参数的下标中有函数或长度，或以函数作为自身部分引用的起点，如 `W(FUNCTION NUMVAL(Q):3)`。如果函数或长度是该部分的长度，仍被拒绝：`W(1:FUNCTION NUMVAL(Q))` 的长度在运行前未知，而 `W(1:LENGTH OF P)` 的长度 Cobaltite 尚未计算出来：请写数字 `W(1:3)`。只有形参为一个字节的调用原型接受它；
- 对写成 `G::Y(…)` 或 `G(…)::Y`、下标中有函数的字符项使用 `UPPER-CASE`、`LOWER-CASE`、`REVERSE` 和 `TRIM`。

**以下语句在运行前被拒绝，以前只是碰巧能运行：**

| 方言 | 语句 | 早期 Cobaltite | 怎么做 |
| --- | --- | --- | --- |
| Micro Focus、IBM、GnuCOBOL | 把这种数字或编辑项 `MOVE` 到 `PIC A` 的数据项，以及反方向 | 移动了字符 | 把数据项描述为 `PIC X`，或经过 `PIC X` 的数据项移动 |
| Micro Focus、IBM、GnuCOBOL | 把数字、`ZERO` 或编辑项 `MOVE` 到这种 `PIC A` 的元素，以及从该元素到数字 | 移动了字符，或停在 `MOVE` 处 | 把元素描述为 `PIC X`；需要数字时对它使用 `FUNCTION NUMVAL(…)` |
| IBM；GnuCOBOL 仅限与 `PIC A` 之间 | 对这种 `USAGE INDEX` 的元素执行 `MOVE` | 能运行 | 用 `SET` 给索引名，再由它 `SET` 给数字 |
| Micro Focus、IBM | 对这种 `USAGE DISPLAY` 的数字使用 `UPPER-CASE`、`REVERSE`、`TRIM` | 得到它的数字字符 | 先把数字移到 `PIC X` 的数据项，再对它使用函数 |
| Micro Focus | `STRING … INTO` 这种组 | 能运行 | 写组中的数据项，或写一部分 `GR(…)(1:4)` |

使用 `--dialect MF` 时，这个程序给出下面的消息后停止，什么都不执行：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3) VALUE 7.
01 AA PIC A(3).
01 G1.
   05 T PIC 9(3) OCCURS 3 VALUE 1.
01 G2.
   05 AL PIC A(3) OCCURS 3.
01 G3.
   05 GR OCCURS 3.
      10 NAME PIC X(4).
      10 CODE-1 PIC 9(2).
PROCEDURE DIVISION.
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO AA
    MOVE N TO AL(FUNCTION NUMVAL(P(1:1)))
    DISPLAY FUNCTION REVERSE(T(FUNCTION NUMVAL(P(1:1))))
    STRING "ab" DELIMITED BY SIZE INTO GR(FUNCTION NUMVAL(P(1:1)))
    STOP RUN.
END PROGRAM SHOW.
```

```text
SHOW.cbl:17:40: T(FUNCTION NUMVAL(P(1:1))) is numeric, so it cannot be moved to AA, which is alphabetic
SHOW.cbl:18:15: N is numeric, so it cannot be moved to AL(FUNCTION NUMVAL(P(1:1))), which is alphabetic
SHOW.cbl:19:30: T(FUNCTION NUMVAL(P(1:1))) is a number, but the argument of REVERSE has to be of letters or other characters (HRLHLHPDF71A)
SHOW.cbl:20:40: GR(FUNCTION NUMVAL(P(1:1))) is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)
```

下面这个程序能运行，IBM 和 GnuCOBOL 也一样，显示它下面的内容：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3) VALUE 7.
01 AA PIC X(3).
01 TX PIC X(3).
01 G1.
   05 T PIC 9(3) OCCURS 3 VALUE 1.
01 G2.
   05 AL PIC X(3) OCCURS 3.
01 G3.
   05 GR OCCURS 3.
      10 NAME PIC X(4) VALUE SPACES.
      10 CODE-1 PIC 9(2) VALUE 0.
PROCEDURE DIVISION.
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO AA
    DISPLAY AA
    MOVE N TO AL(FUNCTION NUMVAL(P(1:1)))
    DISPLAY AL(2)
    MOVE FUNCTION NUMVAL(AL(FUNCTION NUMVAL(P(1:1)))) TO N
    DISPLAY N
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO TX
    DISPLAY FUNCTION REVERSE(TX)
    STRING "ab" DELIMITED BY SIZE INTO NAME(FUNCTION NUMVAL(P(1:1)))
    STRING "cd" DELIMITED BY SIZE INTO GR(FUNCTION NUMVAL(P(3:1)))(1:4)
    DISPLAY NAME(2) NAME(1) "|"
    STOP RUN.
END PROGRAM SHOW.
```

```text
001
007
007
100
ab  cd  |
```

使用 `--dialect IBM` 时，这个程序给出它下面的消息后停止：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3).
01 G1.
   05 T PIC X OCCURS 3 INDEXED BY J.
01 G2.
   05 IDX INDEX OCCURS 3.
PROCEDURE DIVISION.
    SET J TO 3
    SET IDX(2) TO J
    MOVE IDX(FUNCTION NUMVAL(P(1:1))) TO N
    DISPLAY N
    STOP RUN.
END PROGRAM SHOW.
```

```text
SHOW.cbl:14:42: IDX(FUNCTION NUMVAL(P(1:1))) is an index, so it cannot be moved to N, which is numeric
```

用下面的语句代替 `MOVE`：

```cobol
    SET J TO IDX(FUNCTION NUMVAL(P(1:1)))
    SET N TO J
```

`check` 对这种元素报告什么，见 [linter](lint.md#下标中的部分引用)。

## RM/COBOL 中组的字节数

**组的 `USAGE` 中的字节数只用于组内自己没有 `USAGE` 子句的项**（RM/COBOL Language Reference 12，第 141 页；Micro Focus 的 `DIALECT"RM"` 见 HRLHLHDRMF01U909）。下面的组中 `A` 占 4 个字节，`B` 占 2 个，`C` 占 3 个，所以 `LENGTH OF G` 是 9；以前是 11。

```cobol
01 G BINARY (4).
   05 A PIC 9(2).
   05 B PIC 9(2) BINARY.
   05 C PIC 9(2) BINARY (3).
```

- 组内带 `USAGE` 而没有字节数的组，使外层的字节数对它自己的项不再有效；没有 `USAGE` 的组则把字节数传下去。
- 组的 `COMP-1` 在这里也一样：它的 2 个字节用于没有 `USAGE` 子句的项。该页面的规则只针对 `BINARY`、`COMP-4` 和 `COMP-5`，所以这是 Cobaltite 的选择。
- 不使用 `DIALECT"RM"` 的 Micro Focus 把字节数也给 `B`（HRLHLHPDF40Q）：`LENGTH OF G` 是 11，与以前相同。
- 写成 `05 B PIC 9(2) BINARY (4).` 时，组仍占以前的 11 个字节。

**文件：** 只用 `--dialect RM` 时不读写任何文件，因为它的文件规则未知，所以没有旧文件。使用扩展 `RM` 并带有文件规则的规则文件时，可能有旧文件，例如：

```toml
format = 1
name = "rm-files"
extends = ["MF-run", "RM"]
```

用未改动的描述读取时，值为 1、2、3 的 `A`、`B`、`C` 变成 1、0、512，末尾还可能多出一条记录，且没有错误。RM/COBOL 自己写的文件用的就是新的字节数。

转换旧文件的步骤：

1. 复制记录描述并换用别的名字。在副本中，给有 `USAGE` 而没有字节数的二进制项（和组）写上组的字节数：`05 OLD-B PIC 9(2) BINARY (4)`。这就是旧记录。
2. 运行一个程序，用这个记录读旧文件，用未改动的描述写新文件。逐项 `MOVE`，不要移动整个组。
3. 用新文件替换旧文件。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT OLD-FILE ASSIGN TO "old.dat" ORGANIZATION SEQUENTIAL.
    SELECT NEW-FILE ASSIGN TO "new.dat" ORGANIZATION SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD OLD-FILE.
01 OLD-G BINARY (4).
   05 OLD-A PIC 9(2).
   05 OLD-B PIC 9(2) BINARY (4).
   05 OLD-C PIC 9(2) BINARY (3).
FD NEW-FILE.
01 G BINARY (4).
   05 A PIC 9(2).
   05 B PIC 9(2) BINARY.
   05 C PIC 9(2) BINARY (3).
WORKING-STORAGE SECTION.
01 AT-END PIC X VALUE "N".
PROCEDURE DIVISION.
MAIN-1.
    OPEN INPUT OLD-FILE OUTPUT NEW-FILE
    PERFORM UNTIL AT-END = "Y"
        READ OLD-FILE
            AT END MOVE "Y" TO AT-END
            NOT AT END
                MOVE OLD-A TO A
                MOVE OLD-B TO B
                MOVE OLD-C TO C
                WRITE G
        END-READ
    END-PERFORM
    CLOSE OLD-FILE NEW-FILE
    STOP RUN.
```

如果记录必须保持原样，只需修改描述：像第 1 步那样在其中的项上写字节数。

**自己的规则文件需要这条规则**，如果它带有 `given-bytes` 而既不扩展 `MF` 也不扩展 `RM`。没有它，或写成 `"unknown"` 时，`B` 的长度未知，消息是 `the length of B is not known: the rules of own do not tell whether the number of bytes of its group is for an item with a USAGE clause too (storage.binary.group-bytes)`。这种项下面没有 `USAGE` 子句的项也一样，例如 `01 G BINARY (4)` 中 `05 H BINARY` 下面的 `10 B PIC 9(2)`。自己带字节数的项保持原有长度；不在这种组中、也不在这种项下面的项也一样。下面几行给出以前的字节数；`"items-without-usage"` 给出 RM/COBOL 的字节数：

```toml
[storage.binary]
group-bytes = "binary-items"
```

## 带字节数的 USAGE

**Micro Focus 的 `BINARY (4)`、`COMP (4)`、`COMP-4 (4)` 和 `COMP-5 (4)` 只给出字节数，别的什么也不改变**（HRLHLHPDF40Q）：带字节数的组中的文本项是 `DISPLAY`，`X(4) COMP (4)` 在 `check` 中是一个问题，组的字节数用于其中没有自己字节数的二进制项。

**当 `COMP` 不是二进制时，`COMP (n)` 在运行前被拒绝。** 与 `COMP"DISPLAY"`、`COMP"PACKED"`、`COMP"UNPACKED"`（`DIALECT"RM"` 也会设定它）或 `MS` 一起使用时，这个条目是程序的错误（COBCH1804，afs1742953264826）：

```cobol
      $SET COMP"DISPLAY"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(4) COMP (2).
       PROCEDURE DIVISION.
           MOVE 7 TO N.
           DISPLAY N.
           STOP RUN.
       END PROGRAM M.
```

`cobaltite run M.cbl` 拒绝它，消息是 `USAGE COMP (2) with COMP"DISPLAY": only a binary item can have a number of bytes, and COMP is none then (COBCH1804, afs1742953264826); remove the number, or give COMP"BINARY"; BINARY (2) is binary with every directive`。换成 `01 N PIC S9(4) BINARY (2).`，或用 `$SET COMP"BINARY"` 配 `COMP (2)`，就可以运行，并显示 `+0007`。

**`PREPROCESS(cobsql)`：`COMP (n)`、`COMP-4 (n)` 或 `BINARY (n)` 的项是点 `USQ144`，在运行前被拒绝。** 没有页面说明 COBSQL 是否像对待 `COMP` 一样把这样的项转换为 `COMP-5`；保持原样时，`DISPLAY` 少显示一位数字，字节顺序相反。用 `cobaltite run M.cbl` 时它被拒绝，消息是 `not supported with PREPROCESS(cobsql): N, an item of USAGE COMP (4), as no page tells whether COBSQL converts an item with a number of bytes to COMP-5 (fcx1742952535182, wsr1742952511382); write COMP-5 (4)`：

```cobol
      $SET PREPROCESS(cobsql) ENDP
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 N PIC S9(9) COMP (4).
           EXEC SQL END DECLARE SECTION END-EXEC.
       PROCEDURE DIVISION.
           MOVE 7 TO N.
           DISPLAY N.
           STOP RUN.
       END PROGRAM M.
```

换成 `01 N PIC S9(9) COMP-5 (4).` 可以运行，并显示 `+0000000007`。加 `--unspecified USQ144=unguaranteed` 时给出 `USQ144` 警告，程序继续运行，显示 `+000000007`，最高字节在前。

**`CALL "SQLADR"` 的长度项带字节数时是点 `USQ145`，在运行前被拒绝。** SQLLIB 按机器的字节序读取长度（Pro\*COBOL Programmer's Guide 19c，F.1.2，GUID-5EBBE48C），没有页面说明预编译器是否把该项变为 COMP-5。用 `cobaltite run --sql oracle M.cbl` 时它被拒绝，消息是 `not supported: the buffer BF of CALL "SQLADR" begins with VL, which is COMP (2) (big-endian) here, and no page tells whether the precompiler makes it COMP-5, the order in which SQLLIB reads a length (19c, F.1.2, GUID-5EBBE48C); write COMP-5 (2)`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BF.
          05 VL PIC S9(4) COMP (2).
          05 VT PIC X(10).
       01 AD PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           CALL "SQLADR" USING BF AD
           DISPLAY "RAN"
           STOP RUN.
       END PROGRAM M.
```

换成 `05 VL PIC S9(4) COMP-5 (2).` 可以运行，并显示 `RAN`。加 `--unspecified USQ145=unguaranteed` 时给出 `USQ145` 警告，程序继续运行：SQLLIB 原样得到这些字节，长度 1 对它来说是 256。没有字节数的项属于 `USQ053`。

## SET 和 MOVE 中带 TYPEDEF 的 AS

**指针或 `ADDRESS OF` 之后的 `AS` 给它另一个指针的类型，与 `TYPEDEF` 叫什么名称无关**（USAGE，Visual COBOL 10.0 的 orn0QZ4XgkL2ETAB_kfGIw）。限定的指针、带下标的指针和接收方之后也可以写：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COERCED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KIND1 TYPEDEF.
          03 C-1 PIC X(10).
       01 KIND2 TYPEDEF.
          03 C-1 PIC X(10).
       01 P1 POINTER KIND1.
       01 P2 POINTER TO KIND2.
       01 PG.
          03 PQ POINTER KIND1 OCCURS 3.
       01 G KIND1.
       PROCEDURE DIVISION.
           MOVE "0123456789" TO C-1 OF G
           SET P1 TO ADDRESS OF G
           SET P2 TO P1 AS KIND2
           DISPLAY C-1 AT P2
           SET P2 TO ADDRESS OF G AS KIND2
           DISPLAY C-1 AT P2
           SET PQ(2) TO P1
           SET P2 TO PQ OF PG(2) AS KIND2
           DISPLAY C-1 AT P2
           MOVE NULL TO P2
           MOVE P1 AS KIND2 TO P2
           DISPLAY C-1 AT P2
           STOP RUN.
       END PROGRAM COERCED.
```

显示：

```text
0123456789
0123456789
0123456789
0123456789
```

不写 `AS` 时程序被拒绝，因为 `P2` 指向 `KIND2`，而 `P1` 指向 `KIND1`。不是 `TYPEDEF` 的名称以 `there is no TYPEDEF KIND3 in this program for AS` 拒绝。

**指针、数据项的 `ADDRESS OF` 或 `NULL` 的 `MOVE` 与 `SET` 作用相同**（Enterprise Developer 2.1 的 HRLHLHPDFA02），接收方可以是指针，也可以是记录的 `ADDRESS OF`：`MOVE P1 TO ADDRESS OF L` 就是 `SET ADDRESS OF L TO P1`。

- 从 Visual COBOL 和 Enterprise Developer 2.1（level 16）开始支持。更早的版本会拒绝：`a pointer in a MOVE at level 12 of Micro Focus`。请写 `SET`。
- `MOVE` 中的 `AS` 与带类型的指针一样，需要 10.0（level 23）。
- program-pointer 只能传给 program-pointer：`both need the same type in a MOVE`。
- 指针与非指针数据项之间的 `MOVE` 仍被拒绝。

## 属于外层程序的形参

**形参必须在首部写出它的那个程序中描述。** 对 Micro Focus，它可以是该程序 `LINKAGE SECTION` 中第 01 或 77 层的数据项，也可以是该程序 `WORKING-STORAGE` 或 `FILE SECTION` 中第 01 或 77 层的数据项，后者得到一份副本（HRLHLHDPF602）。如果名字找到的是外层程序的 `GLOBAL` 数据项，运行前就被拒绝。IBM 要求数据项在 `LINKAGE SECTION` 中（Enterprise COBOL 6.4 Language Reference，PDF p. 288），Micro Focus 的页面没有说明这样的形参是什么。GnuCOBOL 接受外层程序 `LINKAGE SECTION` 中的数据项，Cobaltite 尚不能执行。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC 9(3) VALUE 1.
LINKAGE SECTION.
01 R PIC 9(3) GLOBAL.
PROCEDURE DIVISION.
    CALL "INNER" USING A
    DISPLAY A
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
PROCEDURE DIVISION USING R.
    MOVE 42 TO R
    GOBACK.
END PROGRAM INNER.
END PROGRAM SHOW.
```

`run` 给出下面的消息后结束，什么都不执行：

```text
SHOW.cbl:14:26: not supported: R, which belongs to another program: describe R in the LINKAGE SECTION of INNER
```

`check` 以状态 0 结束，并给出

```text
SHOW.cbl:14:26: uncertain: R after USING is an item of SHOW, a program around INNER: what INNER does with its argument is not known
```

在 INNER 中描述该数据项后，程序在 Micro Focus、IBM、GnuCOBOL 和 ISO 1985 中运行，显示 `042`。下面几行写在 INNER 的 `PROCEDURE DIVISION` 之前；外层程序的数据项可以保留：

```cobol
DATA DIVISION.
LINKAGE SECTION.
01 R PIC 9(3).
```

**使用 Micro Focus 时，内含程序的首部可以有 `RETURNING`**，与独立的程序相同（HRLHLHDPF602、HRLHLHPDF403）。IBM 禁止在那里使用（Enterprise COBOL 6.4 Language Reference，p. 264），消息会说明怎么做：把数据项作为 `USING` 之后的形参返回。

## GnuCOBOL 向二进制数据项加一个整数

**使用 `--dialect GC` 时，加或减一个整数的算术语句保留二进制接收项的位，4 字节无符号操作数按 32 位有符号数计算**，与 cobc 3.2 相同（实测）。包括 `ADD`、`SUBTRACT`（含 `CORRESPONDING`）、`SET … UP BY`、`SET … DOWN BY` 和 `PERFORM VARYING` 的一步。`COMPUTE`、`GIVING`、`MULTIPLY`、`DIVIDE`、`MOVE`、两个操作数之和、`ROUNDED` 和 `ON SIZE ERROR` 保持不变。

下面的程序演示这一点：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. BELOWZERO.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(4) COMP-5.
01 C PIC 99 VALUE 1.
01 D PIC 9(9) COMP-5.
01 DR REDEFINES D PIC X(4).
01 Z PIC 9(9).
PROCEDURE DIVISION.
    MOVE 0 TO N
    SUBTRACT 1 FROM N
    DISPLAY N
    MOVE 1 TO N
    ADD -3 TO N
    DISPLAY N
    PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5
        ADD 1 TO C
    END-PERFORM
    DISPLAY C " " N
    MOVE X"00286BEE" TO DR
    MOVE 5 TO Z
    SUBTRACT D FROM Z
    DISPLAY Z
    GOBACK.
```

它显示

```text
65535
65534
06 00006
294967301
```

- `N` 没有符号：`SUBTRACT 1` 得到 65535，`ADD -3` 得到 65534。带符号时与以前一样得到 -1 和 -2。
- `PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5` 以 6 结束，`DISPLAY` 显示 `00006`。同样的循环 `UNTIL N > 99` 使用 `PIC 99 COMP` 时以 100 结束，`DISPLAY` 在 `GC` 下显示 `00`，在 `GC,GC+RM` 和 `GC,GC+BS2000` 下显示 `00100`。
- `D` 是 4 字节无符号的 4000000000，按 -294967296 计算，所以 `5 - D` 得到 294967301。
- 使用 `--rules GC,GC+ACU` 和 `--rules GC,GC+RM` 时结果相同，与 cobc 3.2 的 `-std=acu` 和 `-std=rm` 相同。`-std=bs2000` 写 `GC,GC+BS2000`：那里 `COMP` 截到 PICTURE，`PERFORM` 与 `-std=default` 一样保持活动并共用一个计数。
- Micro Focus 不变；它对无符号数据项自己的规则，即保存其字节能容纳的内容（HRLHLHCLANU943），适用于 `COMP-5` 和 `COMP-X`；`COMP` 按 PICTURE 截断。IBM 和 ISO 1985 的算术结果不变；两者的 `JSON GENERATE` 和 `XML GENERATE`，以及 ISO 1985 的 `COMP-1`、`COMP-2` 的 `DISPLAY`，按本页开头的表改变。
- 对字节中的数超出 PICTURE 的 `COMP`、`COMP-4` 或 `BINARY` 项，`DISPLAY` 在 `GC`、`GC,GC+ACU` 和 `GC,GC+MF` 下只显示 PICTURE 的数字：`PIC 9(4) COMP` 的 65535 显示 `5535`。在 `GC,GC+IBM`、`GC,GC+MVS`、`GC,GC+BS2000` 和 `GC,GC+RM` 下显示 `65535`；`COMP-5` 项在每一种规则集下都显示全部数字。`JSON GENERATE` 和 `XML GENERATE` 按 PICTURE 的数字写出 `COMP-5` 项，即 `5535`，Java 也如此。
- 尚未完成：`COMP-5` 等数据项单独使用 `NOT ON SIZE ERROR`；这样的语句保持不变，0 减 1 仍得到 1。GnuCOBOL 的 `COMP-X` 被拒绝。

## GnuCOBOL：PIC X(n) COMP-5 是数字

**在 GnuCOBOL 中，没有 88 级的 `PIC X(n) COMP-5` 数据项是数字**：n 为 1 到 8 时，位数依次为 2、4、7、9、12、14、16、18，与 cobc 3.2 相同。`MOVE 65` 存入 X"4100"，`DISPLAY` 显示 `00065`；直接位于其下的 88 级使它保持为字符。早期 Cobaltite 存入的是字符 `65`，并在右侧截断数字。

早期 Cobaltite 写出的文件需要转换：用不带 `COMP-5` 的 `PIC X(n)` 和别的名字描述旧记录；逐个移到新记录的 `PIC X(n) COMP-5` 数据项和其他数据项；重新写出新记录，这样键会重新生成。超过 n 位的数在存入时已被截断，无法恢复。

下面的程序写出两条旧记录，转换它们，并读取新文件：

```cobol
identification division.
program-id. CONVERT.
environment division.
input-output section.
file-control.
    select old-file assign to "old.dat" organization sequential.
    select new-file assign to "new.dat" organization sequential.
data division.
file section.
fd old-file.
01 old-rec.
   05 old-a pic x(2).
   05 old-b pic x.
fd new-file.
01 new-rec.
   05 new-a pic x(2) comp-5.
   05 new-b pic x.
working-storage section.
01 eof pic x value "n".
procedure division.
    open output old-file
    move "65a" to old-rec
    write old-rec
    move "7 b" to old-rec
    write old-rec
    close old-file
    open input old-file
    open output new-file
    perform until eof = "y"
        read old-file at end move "y" to eof
        end-read
        if eof = "n"
            move old-a to new-a
            move old-b to new-b
            write new-rec
            display function hex-of (new-rec)
        end-if
    end-perform
    close old-file new-file
    open input new-file
    perform 2 times
        read new-file
        display new-a new-b
    end-perform
    close new-file
    display "done"
    goback.
```

它显示

```text
410061
070062
00065a
00007b
done
```

在 cobc 3.2 拒绝 COMP-5 数用于需要字符的位置时，Cobaltite 在运行前拒绝。需要其字节或数字的地方仍可运行：`INSPECT N`、`STRING ... INTO N`、`UNSTRING N`、部分引用、比较和 `EVALUATE`、`ORD`、`NUMVAL`、`HEX-OF`、`CONCATENATE` 与 `CALL N`。请将其重定义为 `PIC X(n)`，或移到 `PIC X` 项；`FILE STATUS` 使用 USAGE DISPLAY 项。

- `STRING N DELIMITED BY SIZE INTO X`、`UNSTRING X DELIMITED BY N INTO X`、`INSPECT X TALLYING C FOR ALL N` 和 `DISPLAY FUNCTION HEX-TO-CHAR (N)`：`N has to be an integer with USAGE DISPLAY here`。对部分引用 `STRING N (1:1) DELIMITED BY SIZE INTO X`：`N (1:1) has to be of USAGE DISPLAY here: use an item PIC X(n) which redefines N (cobc 3.2, measured)`。
- `MOVE SPACES TO N`：`N is a number, which cannot receive this constant`；N 的 `VALUE SPACES`：`a number needs a numeric VALUE`；`FILE STATUS IS N`：`FILE STATUS N must be USAGE DISPLAY (cobc 3.2, measured)`。
- `DISPLAY FUNCTION TRIM (N)`：`not supported: DISPLAY of TRIM of N, a binary number, as the digits which it shows depend on the bytes which are left; MOVE it to an item first`。
- 尚未完成：带字符参数的 `MAX`、`MIN`、`ORD-MAX` 和 `ORD-MIN` 按该数的 m 位数字比较，但该数胜出时结果按其数字读取（DISPLAY 宽度和 LENGTH 与数据项不同）；`FUNCTION LENGTH (N (1:1))` 为 1，`FUNCTION MEAN (N)` 有 9 位。

紧接其下的 88 级数据项使数据项保持字符，这些拒绝都不适用。

<a id="files-of-objects"></a>

## 对象的文件

**`OBJECT` 段中 `SELECT` 的文件，每个对象各有一个；`CLASS-OBJECT` 段中的，每个类对象各有一个**（Micro Focus，"Files in OO Programs"，Server Express 4.0 SP2 的 `opclap`）。因此两个对象可以同时打开两个文件：

```cobol
PROGRAM-ID. Twofiles.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Writer IS CLASS "writer".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A OBJECT REFERENCE.
01 B OBJECT REFERENCE.
PROCEDURE DIVISION.
    INVOKE Writer "new" RETURNING A
    INVOKE Writer "new" RETURNING B
    INVOKE A "named" USING BY CONTENT "one.dat"
    INVOKE B "named" USING BY CONTENT "two.dat"
    INVOKE A "openfile"
    INVOKE B "openfile"
    INVOKE A "put" USING BY CONTENT "first "
    INVOKE B "put" USING BY CONTENT "second"
    INVOKE A "closefile"
    INVOKE B "closefile"
    STOP RUN.
END PROGRAM Twofiles.

CLASS-ID. Writer INHERITS FROM Base.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Base IS CLASS "base"
    Writer IS CLASS "writer".
OBJECT.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT G ASSIGN TO G-NAME
        ORGANIZATION LINE SEQUENTIAL FILE STATUS G-STATUS.
DATA DIVISION.
FILE SECTION.
FD G.
01 G-RECORD PIC X(6).
OBJECT-STORAGE SECTION.
01 G-NAME PIC X(7).
01 G-STATUS PIC XX.

METHOD-ID. "named".
DATA DIVISION.
LINKAGE SECTION.
01 N PIC X(7).
PROCEDURE DIVISION USING N.
    MOVE N TO G-NAME
    EXIT METHOD.
END METHOD "named".

METHOD-ID. "openfile".
PROCEDURE DIVISION.
    OPEN OUTPUT G
    DISPLAY "OPEN " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "openfile".

METHOD-ID. "put".
DATA DIVISION.
LINKAGE SECTION.
01 R PIC X(6).
PROCEDURE DIVISION USING R.
    WRITE G-RECORD FROM R
    DISPLAY "WRITE " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "put".

METHOD-ID. "closefile".
PROCEDURE DIVISION.
    CLOSE G
    DISPLAY "CLOSE " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "closefile".
END OBJECT.
END CLASS Writer.
```

行尾取决于平台，因此规则文件必须写明平台：`unix` 或 `windows`。以下是 `unix.toml`：

```toml
format = 1
name = 'unix-mf'
extends = ['MF']
platform = 'unix'
```

运行：

```sh
cobaltite run --dialect MF --format FREE --rules unix.toml twofiles.cbl
```

显示如下，`first` 在 `one.dat` 中，`second` 在 `two.dat` 中：

```text
OPEN one.dat 00
OPEN two.dat 00
WRITE one.dat 00
WRITE two.dat 00
CLOSE one.dat 00
CLOSE two.dat 00
```

**所有对象共用一个文件**时需要 `EXTERNAL`。使用下面的描述和 `ASSIGN TO "one.dat"`，可以由一个对象打开文件、由另一个对象使用；这时第二个 `OPEN` 得到 41，第二个 `CLOSE` 得到 42：

```cobol
FD G EXTERNAL.
```

- 在类体中（`CLASS-OBJECT` 和 `OBJECT` 之前）描述的文件也由所有对象共用。
- `"finalize"` 关闭该对象打开的文件，之后的 `CLOSE` 得到 42。
- 对文件仍打开的对象执行 `"copy"`、`"basicCopy"` 或 `"deepCopy"` 时，运行停止：`not supported: a copy of an object whose file G is open, as no page tells whether the copy has it open too: close G before the object is copied`。请先关闭文件。使用 `--unspecified UOO134=unguaranteed` 时继续运行，副本的文件是关闭的。

<a id="receivers-and-subscripts-while-bytes-are-not-known"></a>
## 有字节内容未知时的接收项和下标

**语句使用到这样的字节之前，其行为与没有这样的字节时相同。** 存储中有些字节可能没有已知的值：

- `CBL_ALLOC_MEM` 新分配的内存（Micro Focus），直到全部有值或被释放；
- 读入较短记录之后记录区的其余部分（IBM 大型机的方言，以及使用 `HOSTFD` 的 Micro Focus）；
- 变量不存在时 `ACCEPT ... FROM ENVIRONMENT` 的数据项（Micro Focus）；
- [输入描述](input/README.md)中带有 `rest = "unknown"` 的参数；
- SQLCA 的副本、以异常结束的 PL/SQL 块的目标，`UNSAFE_NULL=YES` 时的 NULL，以及 OpenESQL 的 `FETCH` 取到的没有指示变量的 NULL。

在这样的运行中，`run` 和编译后的程序以前在语句开始之前，就按原来的下标检查它的每个数据项。现在，位置会被前一个接收项改变的接收项，轮到它时才检查，但 IBM 的 `SET` 中指针的下标除外，它们是语句执行前的下标（[详情](move-subscripts.md#set)）；找不到的数据项只在语句执行到它时才报告。除 `SET ADDRESS OF` 之外，Java 以前就是这样。对于找不到的数据项，以前只有这些情况会停止：新内存、输入描述或 SQL 来源时的任何数据项；较短记录之后和 `ACCEPT` 之后，只有本身位于该存储中的数据项（记录区，或 `ACCEPT` 的数据项及重定义它的项）。

没有另外说明时 `K` 为 0，`E` 是有值的表，`TN` 是位于这种字节中的表：

| 语句 | 早先的 Cobaltite | 现在 |
| --- | --- | --- |
| `ADD 1 TO K E(K)`，`SUBTRACT`、`MULTIPLY` 和 `DIVIDE ... INTO` 也是如此 | `a subscript of E is 0, and has to be from 1 to 3` | 使用 `E(1)` 继续运行 |
| `COMPUTE C = 1 / K + E(K) ON SIZE ERROR ...` | `a subscript of E is 0, and has to be from 1 to 3` | 执行 `ON SIZE ERROR` 的语句 |
| 同上，没有 `ON SIZE ERROR` | `a subscript of E is 0, and has to be from 1 to 3` | `division by zero` |
| `CALL "NOSUCH" USING E(K) ON EXCEPTION ...` | `a subscript of E is 0, and has to be from 1 to 3` | 执行 `ON EXCEPTION` 的语句 |
| `STRING "abcdef" E(K) DELIMITED BY SIZE INTO A`，`A` 有 3 个字符；GnuCOBOL 除外 | `a subscript of E is 0, and has to be from 1 to 3` | 溢出，继续运行 |
| `SUBTRACT 1 FROM K TN(K)`，`K` 为 2，只有 `TN(1)` 有值 | `TN is used, but what is in it is not known` | 使用 `TN(1)` 继续运行 |
| `MOVE 2 TO TN(1) E(TN(1))` | `TN is used, but what is in it is not known` | 继续运行：查找 `E` 时 `TN(1)` 为 2 |
| **`ADD 1 TO K TN(K)`，`K` 为 1，`TN(2)` 没有值，二进制** | 用字节中已有的内容继续运行 | `TN is used, but what is in it is not known` |
| **其中一个指针移动另一个的 `SET`（例如 `N` 位于 `Q1` 存储中的 `SET Q1 TP(N + 1) TO NULL`），或没有给数据项任何值的 `CALL` 或 `INVOKE ... RETURNING ... ON EXCEPTION`，之后使用没有值的字节** | 其中某些情况下按字节中的内容继续运行 | 在之后使用处：`... is used, but READ left it undefined`，或 `but ACCEPT ... FROM ENVIRONMENT left it undefined`。先改变 `Q1`，再用新的 `N` 确定 `TP`；对 IBM 则用语句执行前的 `N`（[详情](move-subscripts.md#set)），如果该 `TP` 不存在或其下标没有值，运行停在 `SET` |
| **Micro Focus：`SET ADDRESS OF NM E(TN(1) + 1) TO PT`，`TN` 在 `NM` 中，`PT` 指向新内存** | 如果 `NM` 以前有地址，则继续运行 | `TN is used, but what is in it is not known` |
| **Micro Focus：程序中有指针的 `SET ... UP BY` 或 `DOWN BY`，在该 `SET` 之后使用 `ACCEPT ... FROM ENVIRONMENT` 留下的没有值的字节** | 按字节中的内容继续运行 | `... is used, but ACCEPT ... FROM ENVIRONMENT left it undefined` |
| 带 `HOSTFD` 的 Micro Focus：同一程序对较短记录留下的未定义字节执行 `MOVE`，发送项是字符项或组，接收项是本程序自身存储中的字符项或组 | 在 `MOVE` 处停止 | 继续运行并把这种状态一起带过去：使用由这些字节填入的内容时停止。如果程序中有 `CALL`、`INSPECT`、`STRING`、`UNSTRING`、`ACCEPT ... FROM ENVIRONMENT`、`JSON GENERATE` 或 `XML GENERATE`，仍和以前一样在 `MOVE` 处停止 |

读到较短记录之后，消息是 `TN is used, but READ left it undefined`；变量不存在的 `ACCEPT` 之后是 `TN is used, but ACCEPT ... FROM ENVIRONMENT left it undefined`。

**只有粗体的语句会使原来继续运行的程序停止。** `ADD` 和 `SET ADDRESS OF` 在该语句处给出消息，`CALL`、`SET Q1` 和 `SET ... UP BY` 在之后使用这些字节的地方给出；对 IBM，`SET Q1` 也可能停在该语句处。下面的程序用 `cobaltite run --dialect MF --format FREE TURN.cbl` 运行时，以前显示 `2 00001`，现在停在 `ADD`：

```cobol
identification division.
program-id. TURN.
data division.
working-storage section.
01 p pointer.
01 rc pic 9(9) comp-5.
01 k pic 9 value 1.
linkage section.
01 t.
   02 tn pic 9(4) comp-5 occurs 3.
procedure division.
call "CBL_ALLOC_MEM" using p by value 6 0 returning rc
set address of t to p
move 5 to tn(1)
add 1 to k tn(k)
display k " " tn(2)
goback.
```

- **处理方法：** 在该语句之前给数据项赋值：在 `add` 之前写上 `move 0 to tn(2)`，就显示 `2 00001`。
- **对于 `SET ADDRESS OF NM E(TN(1) + 1) TO PT`，在该语句之前赋值没有用**：值会放入 `NM` 原来所在的存储。下面的程序停在最后一个 `SET`：

```cobol
identification division.
program-id. MOVED.
data division.
working-storage section.
01 pt pointer.
01 rc pic 9(9) comp-5.
01 old.
   02 ot pic 9(4) comp-5 occurs 3 value 0.
01 pg.
   02 e pointer occurs 3.
linkage section.
01 nm.
   02 tn pic 9(4) comp-5 occurs 3.
procedure division.
call "CBL_ALLOC_MEM" using pt by value 6 0 returning rc
set address of nm to address of old
set address of nm e(tn(1) + 1) to pt
display "after"
goback.
```

  请改写成三条语句：

```cobol
set address of nm to pt
move 0 to tn(1)
set e(tn(1) + 1) to pt
```
- 对 `CBL_ALLOC_MEM` 的内存，`--unspecified UCA072=unguaranteed` 把这些字节当作 x"00"，并给出警告。

**下面的程序现在继续运行**，命令是 `cobaltite run --dialect MF --format FREE --input input.toml LOOKS.cbl`。它显示 `size error` 和 `after`，与翻译后的程序相同：

```cobol
identification division.
program-id. LOOKS.
data division.
working-storage section.
01 k pic 9 value 0.
01 c pic 9(3) value 0.
01 e-table value "123".
   02 e pic 9 occurs 3.
linkage section.
01 t.
   02 tn pic 9 occurs 3.
procedure division using t.
compute c = 1 / k + e(k)
  on size error display "size error"
end-compute
display "after"
goback.
```

```toml
format = 1
[[parameters]]
name = "T"
rest = "unknown"
[parameters.values]
"TN(1)" = 1
```

**两个带 `SET ... UP BY` 的 Micro Focus 程序**，用 `cobaltite run --dialect MF --format FREE` 运行。下面这个以前继续运行，显示 `g` 的 4 个字节；现在在 `DISPLAY` 处停止，消息是 `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined`。**处理方法：**先给数据项赋值，在 `display` 之前加 `move spaces to g`。

```cobol
identification division.
program-id. KEPT.
data division.
working-storage section.
01 vn pic x(8) value "NOPE_X".
01 g pic x(4).
01 w pic x(8) value "abcd".
01 pt pointer.
procedure division.
accept g from environment vn
set pt to address of w
set pt up by 1
display g
goback.
```

下一个以前在 `MOVE` 处停止，消息是 `UR is used, but READ left it undefined`；现在显示 `AB`，并在 `display h(3:2)` 处停止，消息是 `H is used, but READ left it undefined`。**处理方法：**只使用读到的部分，或只移动这部分：改为 `move ur(1:ul) to h` 后显示 `AB` 和两个空格。

```cobol
$set hostfd
identification division.
program-id. CARRIED.
environment division.
input-output section.
file-control.
select uf assign to "kept.dat".
data division.
file section.
fd uf record varying from 2 to 8 depending on ul.
01 us pic x(2).
01 ur pic x(8).
working-storage section.
01 ul pic 9(4) comp value 2.
01 h pic x(8).
01 w pic x(8).
01 pt pointer.
procedure division.
open output uf
move "AB" to us
write us
close uf
open input uf
read uf
set pt to address of w
set pt up by 1
move ur to h
display h(1:2)
display h(3:2)
goback.
```

**尚未如此：** 使用 `GC` 时，如果 `STRING` 或 `UNSTRING` 的某个操作数下标无效，即使语句执行不到它，`run` 和编译出的程序仍然停止。请在该语句之前用 `IF` 检查下标。


## 省略实参的函数

**受影响的程序：** 使用 `STICKY-LINKAGE"2"` 的用户函数的 Micro Focus 程序，其中有引用省略了实参（自己省略，或在另一个函数内部省略），或者引用了会调用程序的函数。这种引用旁边可以写什么，见[用户函数](functions.md#sticky-linkage2-与省略的实参)；凡是不符合的语句，无论是否执行到，都在运行前拒绝；只有 `WHEN` 可能略过这种函数时，如下表最后一行，才在运行到该处时停止。例如在 `PUREF (X K)` 和 `BUMP (X K)` 之后，其中 `PUREF` 把两个形参相加，`BUMP` 给第二个形参加 1，`VIAB` 只用一个实参引用 `BUMP`，`CALLER` 调用一个程序，`CHANGE` 改变自己的形参：

| 语句 | 以前的 Cobaltite | 现在 | 改写为 |
| --- | --- | --- | --- |
| `COMPUTE Z = K + VIAB (X)` | 106，而另一种次序得到 105 | 拒绝 | `MOVE VIAB (X) TO J`，再 `K + J` |
| `COMPUTE Z = Y + BUMP (X)` | 可以运行 | 拒绝 | `Y + BUMP (X K)` |
| `COMPUTE Z = Y + CALLER (X)`、`ADD CALLER (X) TO Y`、`MOVE CALLER (X) TO T (J)`、`IF CALLER (X) = Y` | 可以运行 | 拒绝 | 把 `CALLER (X)` 先 `MOVE` 到数据项，再使用该数据项 |
| `IF PUREF (X) = 1 OR PUREF (Y)`、`= 1 OR PUREF (Y K2)`、`= 1 OR CHANGE (Y)` | 可以运行 | 拒绝 | `PUREF (X K)` 和 `PUREF (Y K)`，或先 `MOVE` |
| `IF ONE (X) = 1 OR CALLER (Y)`，其中 `ONE` 只做计算 | 可以运行 | 拒绝 | `MOVE CALLER (Y) TO J`，再 `= 1 OR J` |
| `EVALUATE PUREF (X) WHEN CHANGE (Y)` | 可以运行 | 拒绝 | `EVALUATE PUREF (X K)`，或先 `MOVE` |
| `IF PUREF (X K) = 1 OR PUREF (Y K2)`，而源代码别处有 `PUREF (X)` | 可以运行；后面的 `PUREF (X)` 使用 `K2` | 拒绝 | `MOVE PUREF (X K) TO J`，再 `J = 1 OR PUREF (Y K2)` |
| `EVALUATE 16 WHEN 16 ... WHEN PUREF (Y K2)`，而源代码别处有 `PUREF (X)` | 第一个 `WHEN` | 运行在第一个 `WHEN` 处停止 | 先 `MOVE PUREF (Y K2) TO J`，再 `WHEN J` |

**处理方法：** 按消息所说修改语句。没有使用 `STICKY-LINKAGE"2"` 的程序不受影响。

<a id="undefined-bytes-after-sort-cancel-initialize-and-other-statements"></a>
## 同一存储的两个名称

**内含程序再次描述的 `EXTERNAL` 记录，两个名称都是同一存储（HRLHLHPDF409）；对 Micro Focus，`SAME AREA` 中各文件的记录也是如此（HRLHLHPDF20A）。** 以前的 Cobaltite 在某些语句中把两个名称当作两处存储，`run`、编译后的程序和 Java 都是如此。

这里 `K` 和 `N` 是同一位数字：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9.
PROCEDURE DIVISION.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 N PIC 9.
01 TBL VALUE "0000".
   05 T PIC 9 OCCURS 4.
01 S PIC X(3) VALUE "3,4".
PROCEDURE DIVISION.
    UNSTRING S DELIMITED BY "," INTO N T (K).
    DISPLAY TBL.
    MOVE "0000" TO TBL.
    MOVE 1 TO N.
    INITIALIZE N T (K) REPLACING NUMERIC DATA BY 4.
    DISPLAY TBL.
    MOVE K TO N.
    DISPLAY "END".
    GOBACK.
END PROGRAM INNER.
END PROGRAM MAIN.
```

- 对 Micro Focus、IBM 和 ISO 1985，它显示两次 `4000`，与两处使用同一名称时相同：下标是语句之前的下标。以前的 Cobaltite 显示 `0040` 和 `0004`。GnuCOBOL 仍然是 `0040` 和 `0004`。
- 然后 Micro Focus 和 IBM 在 `MOVE` 处停止，规则点为 `URR061`。ISO 1985 和 GnuCOBOL 继续运行并显示 `END`，就像以前的版本对所有方言那样：

```text
MOVE with K and N, which share storage
```

在 `INNER` 中加上 `01 W PIC 9.`，用下面的语句代替该 `MOVE`，就会显示 `END`：

```cobol
    MOVE K TO W.
    MOVE W TO N.
```

`MOVE` 在第一个接收项之前只取一次发送项，当接收项是改变发送项下标的组项时也是如此（HRLHLHPDFA02）。这里 `K` 和 `N` 是一个字节，`G1` 是组项：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9.
PROCEDURE DIVISION.
P1.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 N PIC 9.
01 TBL VALUE "3456".
   05 T PIC 9 OCCURS 4.
01 X1 PIC 9.
01 G1.
   05 G2 PIC X.
PROCEDURE DIVISION.
P1.
    MOVE T (K) TO N X1.
    DISPLAY N X1.
    MOVE 1 TO N.
    MOVE T (K) TO N G1.
    DISPLAY N G1.
    EXIT PROGRAM.
END PROGRAM INNER.
END PROGRAM MAIN.
```

- 对 Micro Focus、IBM 和 ISO 1985，它显示两次 `33`，与两处使用同一名称时相同。以前的 Cobaltite 先显示 `33`，再显示 `35`。
- GnuCOBOL 以前和现在都显示两次 `33`。

`SAME AREA` 在 Micro Focus 和 RM/COBOL 中对所有文件都是同一存储，在 IBM 中只对 `ORGANIZATION INDEXED` 或 `RELATIVE` 的文件如此。在其他方言（GnuCOBOL 和 ISO 1985）中它不改变任何内容。在下面的 Micro Focus 程序中，`TARIFF` 得到了 `ORDER-FEE` 的地址，因而可以改变 `BILL-FEE`：

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ORDERS ASSIGN TO "orders.dat".
    SELECT BILLS ASSIGN TO "bills.dat".
I-O-CONTROL.
    SAME AREA FOR ORDERS BILLS.
DATA DIVISION.
FILE SECTION.
FD ORDERS.
01 ORDER-FEE PIC 9(4).
FD BILLS.
01 BILL-FEE PIC 9(4).
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING ORDER-FEE.
    COMPUTE Z = BILL-FEE + PRICE (QTY).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

现在它被拒绝，而以前的 Cobaltite 显示 `000400`：

```text
not supported yet: the function PRICE can change the operand BILL-FEE beside it; MOVE its result to an item in a statement before, and use the item
```

用下面两条语句代替 `COMPUTE`，就会显示 `000400`：

```cobol
    MOVE PRICE (QTY) TO Z.
    COMPUTE Z = BILL-FEE + Z.
```

对 Micro Focus 和 `TRUNC"ACU"`（`DIALECT"ACU"` 也会设置它），对 `EXTERNAL` 记录中的 `COMP-5` 项和同一记录中的另一个项执行 `MOVE` 时，运行前拒绝；包含程序再次描述该记录、使用两个名称时也是如此。只用一个描述时，该程序以前也已被拒绝：

```cobol
$SET TRUNC"ACU"
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 PAD PIC X.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9(4) COMP-5.
   05 FILLER PIC X(2).
PROCEDURE DIVISION.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 FILLER PIC X(2).
   05 N PIC 9(2).
PROCEDURE DIVISION.
    MOVE 1234 TO K N.
    DISPLAY N K.
    GOBACK.
END PROGRAM INNER.
END PROGRAM MAIN.
```

```text
not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them
```

写成两条语句，把 `COMP-5` 项放在单独的 `MOVE` 中，就会显示 `0501234`：

```cobol
    MOVE 1234 TO K.
    MOVE 5 TO N.
```

## Java 中 FROM 为表达式的 AFTER

**在 Java 中，即使 `FROM` 是带运算符的表达式，`AFTER` 的数据项也按自己的 `BY` 增加。** 以前的 Cobaltite 会再次把 `FROM` 的值赋给该数据项，因此循环不会结束，除非循环中的语句离开循环或改变 `FROM` 的数据项。

- 受影响：所有方言的 Java，`WITH TEST BEFORE` 和 `AFTER`，无论 `BY` 是什么。
- 不受影响：`FROM` 中只有一个字面量、数据项、表元素或函数；`VARYING` 本身的数据项；`run` 和编译后的程序。

`M` 和 `O` 为 1，段落 `P` 显示 `I`、`J` 和 `K`：

```cobol
PERFORM P VARYING I FROM M + 1 BY O + 1 UNTIL I > 4
AFTER J FROM M + O BY O + 1 UNTIL J > 3
AFTER K FROM J + 1 BY O + 2 UNTIL K > 6
```

```text
223 226 423 426
```

以前 Java 反复显示 `223`。按手册，`AFTER` 的数据项先取 `FROM` 的值，然后按 `BY` 增加，直到其条件为真（HRLHLHPDFB01）。

## Java 中文件名末尾的空格

**`ASSIGN TO "o.dat "` 在 Java 中打开 `o.dat`，与 `run` 和编译后的程序相同：文件名末尾的空格和 `X"00"` 不算在内。** 早期的 Java 翻译把它们当作文件名的一部分，Hitachi 除外。

受影响的是在 `ASSIGN` 或 `VALUE OF FILE-ID` 中写了这种字面量、并翻译为 Java 的程序，`HITACHI` 和 `HITACHI64` 以外的方言都一样。Hitachi 没有变化：文件名到[第一个空格或 `X'00'`](hitachi.md) 为止，Java 也是如此；名字只有空格时以 `its name is empty` 停止。写在数据项中的文件名没有这个差别。

| 字面量 | 早期的 Cobaltite | 现在 |
| --- | --- | --- |
| `"o.dat "` | 名字带空格的文件 `o.dat ` | `o.dat` |
| `"o.dat" & X"00"`；Micro Focus：`Z"o.dat"` | `OPEN` 得到状态 30 | `o.dat` |
| Micro Focus：`"stdout "` | 叫这个名字的文件 | 标准输出 |
| `"myf "`，并设置了变量 `DD_myf` | 文件 `myf ` | 变量指定的文件 |
| 只有空格 | 名字全是空格的文件；没有这个文件时，`OPEN INPUT` 得到状态 35 | Micro Focus、IBM 和 ISO 1985：运行以 `its name is only spaces` 停止；GnuCOBOL 得到状态 31 |

早期翻译写出的文件，名字里仍带有空格。重新翻译之后，`OPEN INPUT` 会得到状态 35，或者打开已有的另一个 `o.dat`。请把旧文件改名一次：

```sh
mv -n 'o.dat ' o.dat
```

`-n` 不会覆盖已有的 `o.dat`。如果执行后目录中仍有 `o.dat `，说明两个文件都存在：请先确认程序需要的是哪一个的数据，并把另一个移走。

两个程序共用一个 EXTERNAL 文件时，文件名的写法必须一致：一个写 `"o.dat"`、另一个写 `"o.dat "` 会被拒绝。

## 由 EXEC SQL INCLUDE 复制进来的文件

**由 `EXEC SQL INCLUDE`、`-INC` 或 `++INCLUDE` 复制进来的文本，位置是它自己那条语句的，同一文件复制两次时也是如此**（“Each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement”，Pro\*COBOL Programmer's Guide 26，p. 54）。这个程序把两个文件各取入两次：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHOICES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X VALUE "A".
       01 V PIC X VALUE "B".
       PROCEDURE DIVISION.
           EXEC SQL INCLUDE LINE1 END-EXEC.
           EXEC SQL INCLUDE LINE1 END-EXEC.
           EVALUATE W
           EXEC SQL INCLUDE ISA END-EXEC
               DISPLAY "W IS A"
           END-EVALUATE
           EVALUATE V
           EXEC SQL INCLUDE ISA END-EXEC
               DISPLAY "V IS A"
           END-EVALUATE
           EXEC SQL INCLUDE LAST1 END-EXEC.
           STOP RUN.
```

`LINE1.cpy`:

```cobol
           DISPLAY "-----".
```

`ISA.cpy`:

```cobol
               WHEN "A"
```

`LAST1.cpy`:

```cobol
           CALL "NOWHERE".
```

`cobaltite.toml`：

```toml
[project]
name = "twice"
sources = ["."]
[source]
format = "fixed"
dialect = "mf"
sql = "oracle"
[copybooks]
paths = ["."]
```

翻译成 Java 并启动：

```sh
cobaltite java --project . --classes -o out CHOICES.cbl
java -cp out Choices
```

它显示以下内容，与 `run` 相同，然后停在 `CALL` 处，因为没有程序 `NOWHERE`：

```text
-----
-----
W IS A
```

- 早期翻译 Java 时，`LINE1` 会被拒绝，消息是 `two statements at the same place of the source`。没有 `LINE1` 时程序能翻译，但还会显示 `V IS A`，因为第二个 `WHEN` 判断的是 `W`。请重新翻译这样的程序。
- `cobaltite run --json --project . CHOICES.cbl` 对 `CALL` 的消息给出以下 `copy`，以前是空的：

```json
[{"file": "CHOICES.cbl", "line": 18, "column": 12}]
```

- `run --coverage` 的 `copy` 相同。早期版本为这样的程序写的文件保留其计数，新的计数放在旁边（[覆盖率文件](../execution/coverage.md#文件)）。
- 图：照常运行 `analyze`。版本改变后，上层（`--base`）会重新包含所有单元，因此带有新的 `copy`。只有列在 `kept` 中、源程序现在无法读取的程序仍保留底层的 `copy`：请改正其源程序，再运行一次 `analyze`（[单元](../ai/graph-export/units.md#单元键与清单)）。
- 整条由 `REPLACE` 写出、并在同一文本中出现两次的语句，Java 仍然拒绝。请直接写出该语句，或用 `COPY`。
- **整个由 `REPLACE` 写在两个 `EVALUATE` 中的 `WHEN`，在 Java 中仍会走错分支**，而且没有消息。请直接写出该 `WHEN`。

## SORT、CANCEL、INITIALIZE 等语句之后的未定义字节

**语句只会让它写入的字节变成已定义。** 较短的记录或 `ACCEPT` 留下的未定义字节，在被写入内容之前一直是未定义的，使用它们会使运行停止。以前的 Cobaltite 在某些语句之后把程序的所有字节当作已有值，并按其中的内容继续运行。

受影响的程序：

- IBM 大型机方言：读到比文件中其他记录短的记录的程序（Enterprise COBOL 6.4 的 Language Reference，第 429 页）；
- Micro Focus：变量不存在的 `ACCEPT ... FROM ENVIRONMENT`（HRLHLHPDF801），以及带 `HOSTFD` 时较短的记录（HRLHLHPDFB02）；
- 在 Java 中还有带 `UNSAFE_NULL=YES` 和 `HOSTFD` 的 Pro\*COBOL，得到 NULL 之后。

| `READ` 或 `ACCEPT` 与使用之间的语句 | 以前的 Cobaltite | 现在 |
| --- | --- | --- |
| **`SORT`、`MERGE`、`RETURN AT END`、表的 `SORT`、`ALLOCATE` 和 `FREE`、`CANCEL`、`XML PARSE`、报表的 `INITIATE` 到 `TERMINATE`、带参数的节的 `PERFORM`** | 按字节中的内容继续运行 | 在使用处停止 |
| 含有 `FILLER`、索引数据项或指针的组的 `INITIALIZE`，或带 `REPLACING` 的 `INITIALIZE`；之后使用它没有改变的内容或整个组，包括 `WRITE` | 继续运行，没有消息 | 继续运行，并给出警告：`INITIALIZE` 不改变这些数据项，带 `REPLACING` 时也不改变其他类别的数据项（第 351 页；HRLHLHPDF90B）。在 Micro Focus 3.0 及以后（`FASTINIT` 是默认值），表的其他元素得到第一个元素的 `FILLER` 数据项：第一个 `FILLER` 未定义时全部未定义，使用整个组时如上给出一次警告（带 `HOSTFD` 时在该使用处停止，为 UFI040 或 UFI041，与文件记录留下这些字节时相同）；第一个有值时其他元素得到该值，不给出警告（HRLHLHPDF90B）；使用 `NOFASTINIT` 时每个元素保留自己的内容。如果 `INITIALIZE` 没有可填的数据项，例如对没有数字项的组使用 `REPLACING NUMERIC`，它什么也不做：使用时运行仍然停止。带 `HOSTFD` 时，如果记录在 `OPEN` 或 `READ` 之后没有被填入内容，运行仍然停止 |
| **在屏幕上 `DISPLAY` 这样的字节，如 `DISPLAY G AT 0101`；屏幕的 `DISPLAY`、`ACCEPT` 或 `CALL` 用这样的数据项作下标、位置或长度，如 `DISPLAY E(GN) AT 0101`** | 显示这些字节，或采用字节恰好指到的元素 | 在该语句停止 |
| 以 `CBL_ALLOC_MEM` 的新内存作这种下标 | 停止，消息为 `a subscript of E is 0, and has to be from 1 to 3` | 停止，消息为 `K is used, but what is in it is not known` |
| **Micro Focus，从 Net Express 4.0 和 Server Express 4.0 SP1 到 6.0，如 `MF:VC-2.3-U2`：对含有 `OCCURS DEPENDING ON` 的组执行 `INITIALIZE`，之后使用超出当时次数的表元素** | 继续运行 | 在使用处停止：这些版本的 `INITIALIZE` 只[设置到当前次数为止](initialize-depending.md)（HRLHLHPDF40F）。请在 `INITIALIZE` 之前把次数设为最大值，之后再改回；对该组执行 `MOVE` 没有用，因为它同样只到当前次数为止。不带版本的 `MF` 以及 7.0 及以后设置所有表元素 |
| **在某个位置 `ACCEPT` 这样的字节，如 `ACCEPT G AT 0101`，而没有输入任何内容** | 当作已有值 | 在下一次使用处停止：`ACCEPT` 没有存入任何内容 |
| **Java：`UNSAFE_NULL=YES` 时得到 NULL，之后是 `CANCEL`、`SORT`、`FREE`，或其所在记录的 `INITIALIZE ... REPLACING`** | 显示宿主变量中原有的内容 | 在使用处停止，与 `run` 相同 |
| **Java，带 `HOSTFD` 的 Micro Focus：把较短记录的其余部分作为节的 `PERFORM` 的参数** | 该节显示这些字节 | 在 `PERFORM` 处停止，与 `run` 相同 |
| 程序含有 `CANCEL`、`SORT`、`FREE` 或屏幕上的 `DISPLAY` 而没有 `CALL` 时，这些字节的 `MOVE` | 在 `MOVE` 处停止 | 继续运行，在使用副本处停止。程序含有 `STRING`、`UNSTRING`、`INSPECT`、`XML` 或 `JSON` 语句、报表、屏幕上的 `ACCEPT` 或带参数的节时，仍在 `MOVE` 处停止 |
| Micro Focus：`ACCEPT` 留下未定义内容的 `LOCAL-STORAGE`，在下一次 `CALL` 中；释放后又用 `INITIALIZED` 分配的内存 | 停止 | 继续运行：其中是 `VALUE` 的值，或空格 |

下面的程序用 `cobaltite run --dialect IBM AFTERWD.cbl` 运行时，以前显示 `READ AB|`，然后显示 `ALL  AB          |`。现在它显示第一行，并在最后一个 `DISPLAY` 处停止，消息为 `R is used, but READ left it undefined`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AFTERWD.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 2 TO 12 DEPENDING ON LEN.
       01 R.
          05 A PIC X(4).
          05 FILLER PIC X(4).
          05 B PIC X(4).
       WORKING-STORAGE SECTION.
       01 LEN PIC 99.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'AB' TO R
           MOVE 2 TO LEN
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           CANCEL 'OTHER'
           DISPLAY 'READ ' R(1:LEN) '|'
           DISPLAY 'ALL  ' R '|'
           GOBACK.
```

**处理方法**，任选其一：

- 只使用记录中有的内容，如第一个 `DISPLAY` 中的 `R(1:LEN)`。
- 在 `READ` **之后**给其余部分赋值；在它之前赋值没有用，因为 `READ` 会使其余部分重新变成未定义：

```cobol
           IF LEN < 12 MOVE SPACES TO R(LEN + 1:) END-IF
```

如果在最后一个 `DISPLAY` 之前写 `INITIALIZE R`，程序会继续运行，并显示 `ALL              |`。`INITIALIZE` 不向 `FILLER` 放入任何内容，所以使用 `R` 时给出警告：

```text
warning: R is used, with bytes which INITIALIZE of R left as they were, without a value, as those of FILLER, of an index data item or a pointer, or of an item which REPLACING does not name: READ of a shorter record or ACCEPT ... FROM ENVIRONMENT without the variable left these bytes undefined (docs/using/other-results.md)
```

该行给出这些字节被使用的次数，直到某条语句向其中存入内容为止。接受 `UFI041` 时的警告也这样计数。如果在 `INITIALIZE` 之前写 `MOVE SPACES TO R`，则没有警告。

下面的 Micro Focus 程序用 `cobaltite run --dialect MF --format FREE NOVAR.cbl` 运行时，以前显示 `g` 的 4 个字节。现在它在 `DISPLAY` 处停止，消息为 `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined`：

```cobol
identification division.
program-id. NOVAR.
data division.
working-storage section.
01 vn pic x(8) value "NOPE_X".
01 g pic x(4).
procedure division.
accept g from environment vn
cancel "OTHER"
display g
goback.
```

**处理方法：** 变量不存在时给 `g` 赋值。改用下面的 `ACCEPT` 后显示 `none`：

```cobol
accept g from environment vn
  on exception move "none" to g
end-accept
```

**尚未如此：** `ACCEPT G AT 0101` 在键入内容之前，会在其字段中显示未定义的字节。程序含有 `GLOBAL` 文件，或含有带 `OCCURS DEPENDING ON` 的记录时，`CALL` 会要求整条记录都有值。
## RECORD 子句中的常量

**写了 `78 KK VALUE 4` 时，`RECORD CONTAINS KK` 就是 `RECORD CONTAINS 4`：效果如同在原处写了 VALUE 子句中的字面量（HRLHLHCLANU014F005）。** 早期的 Cobaltite 忽略这个常量，也不提示。文件的记录因此成了不同长度：文件有一个头部，每条记录也有一个头部。

受影响的是在 `RECORD CONTAINS` 或 `RECORD VARYING` 后写常量（78 层、`CONSTANT` 或指令 `CONSTANT`）的程序，`run`、编译后的程序和 Java 都一样：

| 程序中的写法 | 早期的 Cobaltite | 现在 |
| --- | --- | --- |
| Micro Focus、IBM、ISO 1985：`RECORD CONTAINS KK` | 文件中有头部 | 只有记录，一条接一条 |
| GnuCOBOL：`RECORD CONTAINS KK` 大于最长的记录；`RECORD VARYING TO 10`，写数字也一样 | 只有记录 | 每条记录前有它的长度，与 cobc 3.2 相同 |
| `RECORD VARYING FROM 2 TO KK DEPENDING ON N`，唯一的记录为 4 个字符，`N` 为 3 | 状态 44，没有写出 | 状态 00，已写出 |
| GnuCOBOL 以外：`KK` 小于最长的记录，`RECORD VARYING TO KK` 也一样 | 能运行 | 被拒绝：`the records of F have from 4 to 4 bytes` |
| GnuCOBOL：`RECORD CONTAINS KK TO KK`，或第一个数不小于第二个数的范围 | 能运行 | 以同样的消息被拒绝；cobc 3.2 也会拒绝。请写 `RECORD CONTAINS KK` |
| 索引文件：`RECORD VARYING FROM K2`，而键不在前 `K2` 个字符之内；GnuCOBOL 中 `RECORD CONTAINS K2 TO 4` 也一样 | 能运行 | 被拒绝：`RK is not in all records of F`。请写到键的末尾为止的长度 |
| Micro Focus 且有 `HOSTCONTZERO`：`KK` 为 0 | 能运行 | 与 `RECORD CONTAINS 0` 一样被拒绝。请写长度 |
| `SD` 写了 `RECORD CONTAINS KK`，大于 `GIVING` 后文件的记录 | 能运行 | 与写数字时一样被拒绝：`the records of SF are longer than those of G`。请去掉该子句，或写记录的实际长度 |
| IBM：`78 KK VALUE 2 * 2`；IBM 和 ISO 1985：`78 KK VALUE H"04"` | 能运行，有头部 | 被拒绝：请直接写数字 |

**由厂商产品或其他程序写出的文件，以及 Cobaltite 在该子句中写数字时写出的文件，本来就是正确的，请不要转换。** 新版本能正确读取这些文件，而早期版本不能。需要转换的只有一种：早期 Cobaltite 用 `RECORD CONTAINS` 或 `RECORD VARYING` 后写了常量的程序写出的文件；GnuCOBOL 还包括 `RECORD VARYING TO` 后写数字的情况。

用 `od -A d -t x1 -N 8 data.dat` 查看开头的字节就能区分。以 4 个字符的记录为例：

| 方言 | 早期 Cobaltite 写出的文件 | 对 `RECORD CONTAINS KK` 正确的文件 |
| --- | --- | --- |
| Micro Focus | 以 `30 7e 00 00` 开头，这是 128 字节的头部 | 以第一条记录开头，大小是记录长度的整数倍 |
| IBM | 第一条记录前有 `00 08 00 00`，即记录长度加 4 | 同上 |
| ISO 1985 | 第一条记录前有 `00 04 00 00`，即记录长度 | 同上 |
| GnuCOBOL，`KK` 大于记录 | 以第一条记录开头 | 第一条记录前有 `00 04 00 00` |

**首次运行新版本之前，请先转换这样的文件。** 不转换就用程序打开它，可能会损坏文件，而且多数情况下状态不会提示：

| 旧文件 | 不转换的后果 |
| --- | --- |
| Micro Focus、IBM 和 ISO 1985：顺序文件，`RECORD CONTAINS KK` | `INPUT` 和 `SORT` 把头部当作数据读入；`REWRITE` 会覆盖头部。**`OPEN EXTEND` 得到状态 00，并在后面追加没有头部的记录，此后任何程序都无法正确读取这个文件** |
| 同上，索引文件 | Micro Focus：状态 39。IBM 和 ISO 1985：状态 00，但记录是错的，`WRITE` 会损坏文件 |
| GnuCOBOL：`RECORD CONTAINS KK` 或 `RECORD VARYING TO KK` 大于记录的长度，且所有记录长度相同 | 状态 39，文件保持不变 |
| Micro Focus：`RECORD VARYING FROM 2 TO KK` 或 `TO KK`，`KK` 大于最长的记录 | `INPUT` 和 `I-O` 照常。`OPEN EXTEND` 得到状态 39；索引文件在每次 `OPEN` 时都会使运行停止，`INPUT` 也一样 |

相对文件、IBM 和 ISO 1985 中写了 `RECORD VARYING` 的文件，以及 GnuCOBOL 中含有不同长度记录的文件，都不需要处理。

1. 用新版本重新编译和翻译使用该文件的所有程序。新旧程序不能共用同一个文件。
2. 把旧文件移走并保留：`mv -n data.dat old.dat`。如果之后 `data.dat` 还在，说明已经有一个 `old.dat`。
3. 在下面的程序中，用 `DIALECT` 设置方言，用 `LONGEST` 设置最长记录的长度，用 `REC-LEN` 设置你的子句中的数字。用与你的程序相同的选项编译，然后运行一次。它先把 `old.dat` 读到末尾，然后才开始写，生成 `new.dat`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RENEW.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RAW-FILE ASSIGN TO "old.dat" FILE STATUS RAW-STATUS.
           SELECT OLD-FILE ASSIGN TO "old.dat" FILE STATUS OLD-STATUS.
           SELECT NEW-FILE ASSIGN TO "new.dat" FILE STATUS NEW-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD RAW-FILE RECORD CONTAINS 1.
       01 RAW-BYTE PIC X.
      * The length of your longest record, and that of the clause.
       78 LONGEST VALUE 4.
       78 REC-LEN VALUE 4.
       FD OLD-FILE RECORD VARYING DEPENDING ON OLD-LENGTH.
       01 OLD-RECORD PIC X(LONGEST).
       FD NEW-FILE RECORD CONTAINS REC-LEN.
       01 NEW-RECORD PIC X(LONGEST).
       WORKING-STORAGE SECTION.
      * The dialect: MF, IBM, ISO or GC. Without it nothing is done.
       01 DIALECT PIC X(3) VALUE SPACES.
       01 RAW-STATUS PIC XX VALUE SPACES.
       01 OLD-STATUS PIC XX VALUE SPACES.
       01 NEW-STATUS PIC XX VALUE SPACES.
       01 OLD-LENGTH PIC 9(5) VALUE 0.
       01 IS-SUCH-A-FILE PIC X VALUE "Y".
       01 HAS-LENGTHS PIC X VALUE "Y".
       01 IS-INDEXED PIC X VALUE "N".
       01 FILE-SIZE PIC 9(15) VALUE 0.
       01 BYTES-READ PIC 9(15) VALUE 0.
       01 RECORDS-READ PIC 9(8) VALUE 0.
       01 RECORDS-MADE PIC 9(8) VALUE 0.
       01 RECORDS-THERE PIC 9(8) VALUE 0.
       01 WHOLE-PARTS PIC 9(15) VALUE 0.
       01 ODD-BYTES PIC 9(5) VALUE 0.
       01 BLOCK-SIZE PIC 9(8) VALUE 0.
       01 DATA-LEFT PIC 9(8) VALUE 0.
       01 PLACE PIC 9 VALUE 0.
       01 PREFIX PIC X(4) VALUE SPACES.
       01 FIRST-BYTES PIC X(4) VALUE SPACES.
       01 NUMBER-BYTES PIC X(4).
       01 PREFIX-NUMBER REDEFINES NUMBER-BYTES PIC 9(8) COMP.
       PROCEDURE DIVISION.
       MAIN-PART.
           IF DIALECT NOT = "MF" AND DIALECT NOT = "IBM"
                 AND DIALECT NOT = "ISO" AND DIALECT NOT = "GC"
              DISPLAY "set DIALECT to MF, IBM, ISO or GC, "
                 "nothing is done"
              PERFORM GIVE-UP
           END-IF
           OPEN INPUT NEW-FILE
           IF NEW-STATUS NOT = "35"
              DISPLAY "new.dat is there already, nothing is done"
              PERFORM GIVE-UP
           END-IF
           PERFORM LOOK-AT-BYTES
           PERFORM LOOK-AT-RECORDS
           PERFORM MAKE-NEW-FILE
           DISPLAY "new.dat is complete, records: " RECORDS-MADE
           STOP RUN.
      * Each byte: how many there are, and the lengths before records.
       LOOK-AT-BYTES.
           OPEN INPUT RAW-FILE
           PERFORM UNTIL RAW-STATUS (1:1) NOT = "0"
              READ RAW-FILE
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-BYTE
              END-READ
           END-PERFORM
           IF DIALECT = "MF" AND RAW-STATUS = "39"
      * An indexed file: it is looked at in LOOK-AT-RECORDS.
              MOVE "Y" TO IS-INDEXED
           ELSE
              IF RAW-STATUS NOT = "10"
                 DISPLAY "old.dat: status " RAW-STATUS
                    ", nothing is done"
                 PERFORM GIVE-UP
              END-IF
              CLOSE RAW-FILE
           END-IF
           IF DATA-LEFT > 0 OR PLACE > 0 OR FILE-SIZE = 0
              MOVE "N" TO HAS-LENGTHS
           END-IF
           DIVIDE FILE-SIZE BY LONGEST GIVING WHOLE-PARTS
              REMAINDER ODD-BYTES
           EVALUATE DIALECT
              WHEN "MF"
                 IF FIRST-BYTES NOT = X"307E0000"
                       AND FIRST-BYTES NOT = X"3000007C"
                       AND IS-INDEXED = "N"
                    MOVE "N" TO IS-SUCH-A-FILE
                 END-IF
              WHEN "GC"
                 IF HAS-LENGTHS = "Y" OR ODD-BYTES > 0
                       OR FIRST-BYTES = X"307E0000"
                       OR FIRST-BYTES = X"3000007C"
                    MOVE "N" TO IS-SUCH-A-FILE
                 END-IF
              WHEN OTHER
                 MOVE HAS-LENGTHS TO IS-SUCH-A-FILE
           END-EVALUATE
           PERFORM REFUSE-OTHER-FILES.
       LOOK-AT-BYTE.
           ADD 1 TO FILE-SIZE
           IF FILE-SIZE < 5
              MOVE RAW-BYTE TO FIRST-BYTES (FILE-SIZE:1)
           END-IF
           IF HAS-LENGTHS = "Y" AND DIALECT NOT = "MF"
              IF DATA-LEFT > 0
                 SUBTRACT 1 FROM DATA-LEFT
              ELSE
                 ADD 1 TO PLACE
                 MOVE RAW-BYTE TO PREFIX (PLACE:1)
                 IF PLACE = 4
                    PERFORM LOOK-AT-PREFIX
                 END-IF
              END-IF
           END-IF.
       LOOK-AT-PREFIX.
           MOVE 0 TO PLACE
           MOVE LOW-VALUES TO NUMBER-BYTES
           MOVE PREFIX (1:2) TO NUMBER-BYTES (3:2)
           MOVE PREFIX-NUMBER TO DATA-LEFT
           IF DIALECT = "IBM" AND DATA-LEFT > 3
              SUBTRACT 4 FROM DATA-LEFT
           END-IF
           IF PREFIX (3:2) NOT = LOW-VALUES OR DATA-LEFT = 0
                 OR DATA-LEFT > LONGEST
              MOVE "N" TO HAS-LENGTHS
           END-IF.
      * Each record, to the end, before anything is written.
       LOOK-AT-RECORDS.
           IF DIALECT = "MF"
              MOVE 128 TO BYTES-READ
           END-IF
           OPEN INPUT OLD-FILE
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-RECORD
              END-READ
           END-PERFORM
           IF OLD-STATUS NOT = "10"
              DISPLAY "old.dat: status " OLD-STATUS
                 " behind record " RECORDS-READ ", nothing is done"
              PERFORM GIVE-UP
           END-IF
           CLOSE OLD-FILE
           IF BYTES-READ NOT = FILE-SIZE AND IS-INDEXED = "N"
              MOVE "N" TO IS-SUCH-A-FILE
           END-IF
           PERFORM REFUSE-OTHER-FILES
           IF RECORDS-READ = 0
              DISPLAY "old.dat has no record, nothing is done"
              PERFORM GIVE-UP
           END-IF.
       LOOK-AT-RECORD.
           ADD 1 TO RECORDS-READ
           IF OLD-LENGTH = 0 OR OLD-LENGTH > LONGEST
              MOVE "N" TO IS-SUCH-A-FILE
           END-IF
           EVALUATE DIALECT
              WHEN "MF"
                 ADD 2 OLD-LENGTH GIVING BLOCK-SIZE
                 IF LONGEST > 4094
                    ADD 2 TO BLOCK-SIZE
                 END-IF
                 DIVIDE BLOCK-SIZE BY 4 GIVING WHOLE-PARTS
                    REMAINDER ODD-BYTES
                 IF ODD-BYTES > 0
                    COMPUTE BLOCK-SIZE = BLOCK-SIZE + 4 - ODD-BYTES
                 END-IF
                 IF BLOCK-SIZE < 8
                    MOVE 8 TO BLOCK-SIZE
                 END-IF
              WHEN "GC"
                 MOVE OLD-LENGTH TO BLOCK-SIZE
              WHEN OTHER
                 ADD 4 OLD-LENGTH GIVING BLOCK-SIZE
           END-EVALUATE
           ADD BLOCK-SIZE TO BYTES-READ.
       REFUSE-OTHER-FILES.
           IF IS-SUCH-A-FILE = "N"
              DISPLAY "old.dat is not such a file, "
                 "nothing is done"
              PERFORM GIVE-UP
           END-IF.
       MAKE-NEW-FILE.
           OPEN INPUT OLD-FILE
           OPEN OUTPUT NEW-FILE
           PERFORM CHECK-NEW-STATUS
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END
                    MOVE OLD-RECORD (1:OLD-LENGTH) TO NEW-RECORD
                    WRITE NEW-RECORD
                    PERFORM CHECK-NEW-STATUS
                    ADD 1 TO RECORDS-MADE
              END-READ
           END-PERFORM
           CLOSE OLD-FILE
           CLOSE NEW-FILE
           PERFORM CHECK-NEW-STATUS
      * What is there now is read and counted.
           OPEN INPUT NEW-FILE
           PERFORM UNTIL NEW-STATUS (1:1) NOT = "0"
              READ NEW-FILE NEXT
                 AT END CONTINUE
                 NOT AT END ADD 1 TO RECORDS-THERE
              END-READ
           END-PERFORM
           IF NEW-STATUS NOT = "10" OR RECORDS-MADE NOT = RECORDS-READ
                 OR RECORDS-THERE NOT = RECORDS-READ
              PERFORM NOT-COMPLETE
           END-IF
           CLOSE NEW-FILE.
       CHECK-NEW-STATUS.
           IF NEW-STATUS (1:1) NOT = "0"
              PERFORM NOT-COMPLETE
           END-IF.
       NOT-COMPLETE.
           DISPLAY "new.dat: status " NEW-STATUS
              ", not complete, delete it"
           PERFORM GIVE-UP.
       GIVE-UP.
           MOVE 1 TO RETURN-CODE
           STOP RUN.
```

4. 只有当它显示 `new.dat is complete, records: ` 并且记录数正确时，才给新文件改名：`mv -n new.dat data.dat`。其他情况下它都以退出状态 1 结束，并说明遇到了什么；`old.dat` 从不改变。在你的程序用过新文件之前，请保留 `old.dat`。

| 显示的内容 | 处理方法 |
| --- | --- |
| `set DIALECT to MF, IBM, ISO or GC, nothing is done` | 设置它。必须与编译这个程序时用的方言相同 |
| `new.dat is there already, nothing is done` | 查看以前运行留下的 `new.dat`，不需要就删除 |
| `old.dat: status 35, nothing is done`，或 `37` | 文件不存在，或没有读取权限 |
| `old.dat is not such a file, nothing is done` | 文件本来就是正确的、属于另一种方言、是空的、有比 `LONGEST` 更长的记录，或者已损坏。请把开头的字节与表格对照 |
| `old.dat: status 30 behind record 00000003, nothing is done`，或其他状态 | 无法读到末尾：文件被截断，或者新版本的程序用 `OPEN EXTEND` 追加过记录。请使用在那之前的副本。`39 behind record 00000000` 与上一行相同，或者它是索引文件，而 `SELECT` 中没有写明。`9)` 即 9/041：索引文件已损坏 |
| `old.dat has no record, nothing is done` | 删除它，让你的程序生成新文件 |
| `new.dat: status 34, not complete, delete it`，或其他状态 | 无法写入：磁盘已满，或文件夹没有写入权限（`37`），或者某条记录比所描述的记录都短（`44`）。删除 `new.dat`，排除原因后再运行一次 |

- 带头部的两条记录 `ABCD` 和 `EFGH` 变成 8 个字节 `ABCDEFGH`。较短的记录用空格补足到 `NEW-RECORD` 的长度。
- 它无法判断文件是谁写的：写了 `RECORD VARYING` 的程序正确写出的文件也有同样的头部。另外，旧的 GnuCOBOL 文件中没有任何内容能说明记录长度：如果 `LONGEST` 只写了一半，每条记录就会变成两条。请核对记录数。
- 索引文件请在 `OLD-FILE` 和 `NEW-FILE` 的 `SELECT` 中都写 `ORGANIZATION INDEXED ACCESS DYNAMIC` 和你的程序中的全部键。
- 如果你的程序写的是 `RECORD VARYING FROM 2 TO KK` 或 `TO KK`，请给 `NEW-FILE` 写这个子句，并在后面加上 `DEPENDING ON OLD-LENGTH`，这样记录会保持原来的长度。使用 `TO KK` 时，还要为 `NEW-FILE` 描述你最短的记录，例如在 `NEW-RECORD` 之后写 `01 NEW-SHORT PIC X(2).`：该子句没有最小长度，比所描述的记录更短的记录不会写入。

**不是整数的写法在运行前就被拒绝。** 以前它们同样被忽略：

| `RECORD CONTAINS` 之后 | 应该怎么写 |
| --- | --- |
| `LENGTH OF W` | 写数字；Micro Focus 也可以在 `W` 之后、`FD` 之前定义常量 `78 W-LENGTH VALUE LENGTH OF W.`，再写 `RECORD CONTAINS W-LENGTH` |
| 数据项 | 写数字或常量 |
| 值为 `"4"`、`4.0`、`X"04"` 或 `-4` 的常量，或 `$SET CONSTANT KK"4"` | `VALUE 4`，或 `$SET CONSTANT KK(4)` |
| `-4` | 写字符数 |

第一种情况 Micro Focus 显示下面的消息；其他方言显示 `needs an integer` 和 `write the number`：

```text
the RECORD clause of F needs an integer or a constant-name with an integer for its value (HRLHLHNOTN, HRLHLHCLANU014F005), and LENGTH OF W is neither: write the number, or the name of a constant of level 78 with this for its VALUE, described behind the item and before this entry
```

**写数字的 `RECORD VARYING TO 4` 现在也能运行。** 以前最短的记录小于 4 时会被拒绝。文件写了 `RECORD VARYING FROM 2` 的报表，也不再因为记录太短而被拒绝。

<a id="local-storage-without-a-value"></a>
## 没有值的 LOCAL-STORAGE

**`LOCAL-STORAGE SECTION` 中没有 `VALUE` 的项，在程序每次被调用时内容未定义，直到有语句存入内容为止（HRLHLHCPRO01U052、HRLHLHPDF306）。** 使用这种字节的 Micro Focus 程序会继续运行，输出和退出状态与原来相同；`run` 和编译后的程序会在消息末尾给出警告。

受影响的是：带有这个节、编译后运行或用 `run` 运行，并且使用了还没有值的项（或含有一个这种字节的组）的每个 Micro Focus 程序。例如只做加法而从未赋值的计数器、设置之前就被检查的开关、带有 `FILLER` 的打印行。Java 目前还不给出警告。用户函数和方法不检查。

这个程序用 `cobaltite run --dialect MF TOTALS.cbl` 显示 `[     TOTAL]` 和 `+08225`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 LINE-OUT.
          05 FILLER PIC X(5).
          05 TEXT-OUT PIC X(5).
       01 COUNTER PIC S9(4) COMP-5.
       PROCEDURE DIVISION.
           MOVE "TOTAL" TO TEXT-OUT
           DISPLAY "[" LINE-OUT "]"
           ADD 1 TO COUNTER
           DISPLAY COUNTER
           GOBACK.
```

它对 `LINE-OUT`（其 `FILLER` 没有任何语句设置）和 `COUNTER` 给出这样的消息：

`warning: COUNTER is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md) (reached 1 times)`

处理方法，任选其一：

- 给该项加上 `VALUE`：`05 FILLER PIC X(5) VALUE SPACES.` 和 `01 COUNTER PIC S9(4) COMP-5 VALUE 0.`。程序随后显示 `+00001` 且不警告。
- 先存入内容。`INITIALIZE LINE-OUT` 不改变 `FILLER`，所以整个组仍会警告；`INITIALIZE LINE-OUT WITH FILLER` 和 `MOVE SPACES TO LINE-OUT` 会填上它。`INITIALIZE COUNTER` 或 `MOVE 0 TO COUNTER` 给计数器赋值。

其他说明：

- 按其页面，指令 `DEFAULTBYTE` 不适用于这个节。Cobaltite 在那里放的仍是它填入的字节：Micro Focus 使用 ASCII 编码时是空格（X"20"），对象引用是空（null），有 `DEFAULTBYTE` 指令时是指令的字节；程序不能依赖它们。
- 在程序的每次调用中，同样的字节只警告一次，警告末尾的 `(reached N times)` 表示次数。项的一部分和整个项分别警告。
- `STRING ... INTO` 一个没有值的项时，语句本身不警告：它给写入的字符赋值，项的其余部分在被使用时才警告。`UNSTRING` 写入该项会填满整个项，也不警告。
- `BY REFERENCE` 传递该项不算使用，之后也不再警告。读取参数的程序也没有警告。`BY CONTENT` 和 `BY VALUE` 算使用。
- 不检查：`GLOBAL` 记录，以及程序取了地址的记录。这个节里不能有 `EXTERNAL` 项（HRLHLHPDF402）。
- `DISPLAY`（分区十进制）或 `COMP-3` 数字参与计算时，仍像以前一样以错误 163 停止。
- 带有这个节的编译程序最多多执行约 4 % 的指令，很短的程序被频繁调用时更多。程序最初的语句所赋值的项没有开销。
