# 查找记录：PL/SQL

[English](../../evidence/plsql.md) · 简体中文 · [日本語](../../ja/evidence/plsql.md)

本文是英文版 [`docs/evidence/plsql.md`](../../evidence/plsql.md) 的翻译，以英文版为准。

属于 [查找记录](README.md)。相关：[文档目录](../README.md#文档目录)

<a id="plsql-number-arithmetic"></a>
## PL/SQL：NUMBER 的运算和 Oracle Database Free 23.26 的报错

Oracle AI Database 26ai Free（23.26.4）有一些手册没写、或写得不同的行为。解释器以手册为准，手册没写时以实测为准；手册有结论而 Oracle 做得不同的用例标了 `oracle = false`（crates/cobaltite-plsql/tests/cases/number.toml）。

### 每条错误的 `Help:` 行

- 每条错误消息末尾都有一行 `Help: https://docs.oracle.com/error-help/db/ora-NNNNN/`，NNNNN 是消息里第一个 ORA 码。ODPI-C 拿到的消息里有这一行；消息前 70 字节够长时 SQLERRMC 里也有（apps/cobaltite-cli/tests/oracle/plsql.cbl）。
- 查过的：PL/SQL Language Reference 23 第 3 章和第 12 章；Pro*COBOL Programmer's Guide 26（只有指向 docs.oracle.com/en/error-help/db/ 的链接）；Database Reference 26 的 `ERROR_MESSAGE_DETAILS`（该参数加的是出错值的细节，例如 ORA-01722 的 ORA-03302，不是这一行）。没有手册写这一行。
- 在 Free 23.26.4 上 `ALTER SESSION SET ERROR_MESSAGE_DETAILS = OFF` 去不掉这一行（2026-12-19 试过）。
- 解释器在 23 版和 26 版写出这一行；19 版和 21 版没有（[PL/SQL：19、21、23 和 26 版](#plsql-versions)）。RAISE_APPLICATION_ERROR 的错误 -20000 到 -20999 没有这一行（实测）。

### 结果绝对值 ≥ 1.0×10^126

- 手册："If you specify an arithmetic expression whose value has an absolute value greater than or equal to 1.0 x 10^126, then Oracle returns an error"（SQL Language Reference 23，NUMBER Data Type，2-12；SQL Language Reference 26 同；SQL Language Reference 21，NUMBER Data Type）。PL/SQL Language Reference 21、23、26 没有不同的说法：NUMBER Data Types、Arithmetic Operators、PLS_INTEGER and BINARY_INTEGER Data Types 都没提这个范围。
- Free 23.26.4 实测（2026-12-19）：
  - SQL：`SELECT 1e125*1e125 INTO X FROM dual` 报 ORA-01426 numeric overflow。
  - PL/SQL 局部变量不报错：`X := 1e125; Y := 100; X := X*Y;`、`9e125 + 9e125`、`1e125 / 1e-5` 都继续执行，异常处理段不运行。值达到 1e126 以上后，用它做的运算结果不对：`(1e125*10)/1e125` 得 1e126 而不是 10，`1e125*10.001` 得 1e126。
  - 恰好 1e126 可以作为 1e125*10 的结果；字面量 1e126 在编译期报 PLS-00569 numeric overflow or underflow，1e-131 为 0。
- 决定（2026-12-19）：结果绝对值 ≥ 1.0×10^126 报 ORA-01426 numeric overflow，与手册和 SQL 一致；恰好 1e126 允许。这样写的用例标了 `oracle = false`。

### `**` 的溢出和分数指数

- 实测：溢出的 `X ** E`（2**1000、10**127、10**126）、`0**-1`、`(-1)**0.5` 报 ORA-06502 PL/SQL: value or conversion error。`2**-1` 和 `2**2**3` 不能编译（PLS-00103）：指数位置只能是一个 primary。
- 分数指数用 exp 和 ln 算，不保证末位正确舍入：Oracle 的 2**0.5 为 1.41421356237309504880168872420969807855（2 的平方根是 ...7857），4**0.5 为 1.999...99，9**0.5 为 3.000...01。解释器用 220 位十进制数字计算 exp 和 ln，并舍入到 NUMBER（2**0.5 为 ...7857，4**0.5 为 2，9**0.5 为 3，在手册的精度以内）；用例舍入到小数点后 30 位（docs/evidence/README.md，"PL/SQL：数值和数学函数"）。
- 整数指数用平方乘法，每次乘积舍入到 20 对百进制数字。

### 只有实测依据的规则

- 舍入到 20 对百进制数字（40 位十进制），四舍五入且远离零：1/3、2/3，1 + 5e-39 = 1.000...01，1 + 4.9e-39 = 1；乘积保留前 20 对（123456789012345678901234567890123456789 * 12345）。
- 下溢为 0：1e-130/10 = 0。
- MOD(n, 0) = n；MOD 的符号随 n。
- NUMBER(p,s)：四舍五入远离零，同 SQL Language Reference 23 表 2-2；舍入后 ≥ 10^(p-s) 时报 ORA-06502 number precision too large。
- PLS_INTEGER：+、-、* 在 32 位内，溢出报 ORA-01426；/ 和 ** 结果为 NUMBER；MOD 结果为整数；范围内的整数字面量是 PLS_INTEGER；NUMBER 转 PLS_INTEGER 四舍五入远离零，越界报 ORA-01426；SIMPLE_INTEGER 回绕且非空（PLS-00218，赋 NULL 报 PLS-00382）；NATURAL、POSITIVE、SIGNTYPE 越界报 ORA-06502（LR 23 第 4 章表 4-3）。


<a id="plsql-datetime"></a>

## PL/SQL：Oracle Database Free 23.26 上的日期时间和间隔

解释器以 SQL Language Reference 23（2-18 至 2-23，2-66 至 2-72）为准；PL/SQL 做法不同的地方，以及手册没写的地方，在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-19）。用例在 crates/cobaltite-plsql/tests/cases/datetime.toml。

- **PL/SQL 的间隔字面量比 SQL 少。**
  - DAY TO 只有 DAY TO SECOND；`DAY TO HOUR` 和 `DAY TO MINUTE` 报 PLS-00103，期待 SECOND。
  - DAY TO SECOND 只接受 `D H:M:S[.f]`；`'4 5'` 和 `'5:12:10'` 报 PLS-00166。
  - `HOUR TO MINUTE`、`HOUR TO SECOND`、`MINUTE TO SECOND` 用表 2-15 的每个值都报 PLS-00166，所以解释器拒绝它们。
  - 字面量不带精度：`INTERVAL '123' YEAR(3)` 在括号处报 PLS-00103。各字段最多 9 位数字。
- **字面量。**
  - DATE 不带时间，TIMESTAMP 必须带时间（PLS-00166）。
  - 字段可以是一位或两位数字（`DATE '2024-1-3'`）。
  - 字段前后以及正负号旁可以有空格：`DATE ' 2020-01-02 '`、`DATE '2020 - 01 - 02'`、`TIMESTAMP '2020-01-02 03 :04:05'`、`INTERVAL '- 1' DAY`。制表符、换行、日期与时间之间的 T，以及字段之间的其他符号（`DATE '2020/01/02'`）是 PLS-00166（实测 59 个字面量，tests/measured/literals.txt）。年份正负号之后的空格未实测，予以拒绝。
  - PLS-00166 报在 DATE、TIMESTAMP 或 INTERVAL 一词的位置。
- **运算。**
  - DATE 加上的天数舍入到最近的秒，四舍五入远离零。
  - DATE − DATE 是秒数除以 86400，类型为 NUMBER。
  - INTERVAL 前加正负号报 PLS-00306。
  - 运算的 PLS-00306 报在左操作数处，比较的报在运算符处。
- **1582-10-15 以前用儒略历。** SQL Language Reference 23 只说 ANSI 日期字面量“必须用公历”（Date Literals，2-66），以及 Oracle 的儒略日从公元前 4712 年起算（Using Julian Days，2-18）。用 `TO_CHAR(d, 'J')` 实测：
  - 1582-10-04 是儒略日 2299160，1582-10-15 是 2299161，所以 `DATE '1582-10-04' + 1` 是 1582-10-15。
  - 1500-02-29 和 1000-02-29 是有效日期（1582 年以前每四年一闰），1700-02-29 不是。
  - 1582-10-05 至 1582-10-14 不属于任何一种历法，作为 DATE 字面量、TIMESTAMP 字面量或经 `TO_DATE` 都变成 1582-10-15。
  - 加月份会原样保留这些日期，儒略日却是别的日子的：1582-09-10 加 1 个月是 1582-10-10，儒略日 2299166，那是 1582-10-20 的儒略日。解释器内部用天数计数，所以拒绝这种情况。
- **公元前的年份拒绝，因为 Oracle 自身在这些年份上不一致。**
  - `DATE '-0001-01-01' + 365` 是 0001-01-01，但 `DATE '0001-01-01' - 365` 是 -0001-01-02。
  - `DATE '0001-01-01' - 366` 和 `- 731` 得到同一个日期，儒略日都是 1720693。
  - -0001-12-31（儒略日 1721057）到 0001-01-01（1721424）之间，儒略日跳了 367。
  - 公元前年份中，-4-02-29 有效，但 -1-02-29、-5-02-29、-4712-02-29 无效。
  - `DATE '-4712-01-01'` 是儒略日 1；再减一天报 ORA-01841；`DATE '-4713-01-01'` 和 `DATE '0000-01-01'` 报 PLS-00166。
  - 查过、都没有讲到这些的资料（2026-12-19）：
    - SQL Language Reference 12.2、19、21、23、26：Using Julian Days、表 2-4（年份“-4712 to 9999 (excluding year 0)”）、DATE Data Type（“January 1, 4712 BC, to December 31, 9999 AD”）。其中的注只说 Oracle 的儒略日用天文纪年，公元前 4713 年记为 -4712。
    - Globalization Support Guide（reference/oracle/dl-nls：Setting Up 19 和 23、Locale Data 附录）：只讲各种历法系统，默认是公历；没有讲公元前日期和历法切换。
    - 旧版 SQL 参考和外部数据类型手册里的 DATE：7 个字节，依次存世纪、年、月、日、时、分、秒（docs.oracle.com：8.1.7 Concepts “Built-In Datatypes”，11.1 SQL Reference “Datatypes”）。Database Concepts 不在 reference/ 里。
- **还没做，目前拒绝：**
  - DATE 加上带秒小数的间隔。
  - INTERVAL 乘除 NUMBER 后不是整月或整纳秒的结果，因为没有手册写怎样舍入。
- **一个取决于语句顺序的 ORA-06502。** 同一个块里，先执行 `S - INTERVAL '5' DAY = INTERVAL '0 0:0:0' DAY TO SECOND - INTERVAL '0 18:47:50' DAY TO SECOND`，再执行 `Y / 7 = INTERVAL '2' MONTH`（Y 是值为 1-2 的 INTERVAL YEAR TO MONTH），会报 ORA-06502。两句单独执行都得 TRUE，顺序反过来也得 TRUE。没有手册写这种行为；解释器给出 TRUE，用例把两句分开测试。

## PL/SQL：Oracle Database Free 23.26 上的转换与格式模型

解释器遵循 SQL Language Reference 23：Implicit Data Conversion（2-59 至 2-61）、格式模型的 Table 2-16 至 2-18（2-84 至 2-101），以及第 7 章的 TO_CHAR、TO_NUMBER、TO_DATE 和 TO_TIMESTAMP。手册没有写的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/convert.toml 和 datefmt.toml。

- **会话设置取 Oracle Database Free 新会话的值。**
  - NLS_DATE_FORMAT 为 `DD-MON-RR`，NLS_TIMESTAMP_FORMAT 为 `DD-MON-RR HH.MI.SSXFF AM`。
  - 数字字符为 `.,`，货币符号为 `$`。
  - 语言和日期语言为 AMERICAN，日历为 GREGORIAN。
- **实测与手册不同之处。**
  - 不带格式的 NUMBER 的 TO_CHAR 以定点写出最多 100 个字符，而不是 Table 2-16 中 TM9 的 64 个；超过时写成 100 个字符的科学记数形式。
  - Table 2-17 只显示一个空格，实际结果中格式的每个数字位和符号位各占一个空格。例如 `TO_CHAR(0, '99.99')` 为 `'   .00'`。
- **数字格式。**
  - 带 L 而无 NLS 参数时，结果右对齐到格式长度加 10。
  - 带 NLS 参数时，去掉前导空格。
  - EEEE 宽度固定；指数的第三位占去第一个空格：`TO_CHAR(1E+123, '9.9EEEE')` 为 `' 1.0E+123'`。
  - PR 在负数两侧写 `<` 和 `>`，正数后写一个空格。
- **带格式的 TO_NUMBER** 要求文本与格式完全一致。`' 1234.5'` 和 `'1234.5'` 配 `'9,999.99'` 都是不带细节的 ORA-06502。
- **日期时间格式。**
  - 在 PL/SQL 中，不带位数的 FF 写出 9 位，TIMESTAMP(6) 变量也是如此（其值已舍入到 6 位）。
  - 带 FX 时，RR 恰好取两位数字。
  - 不带 FX 时，格式中一段标点开头的空格对应文本此处的全部空格；其余每个字符对应文本中的一个标点或空格，正负号也算标点。所以 `'Jan  5 2024'` 同时符合 `Mon DD YYYY` 和 `Mon  DD YYYY`，Oracle 把 `'2024 -1'` 配 `YYYY HH24` 读作 1 点。解释器拒绝后者，因为其中没有月份。
  - 文本中的这些字符可以比格式少（`'Jan 5 2024'` 配 `Mon  DD YYYY`）。一个也没有时，数字必须位数齐全，任何错误都是 ORA-01861；比格式少时，不符合的内容也是 ORA-01861，如 `'Jan 5 x'` 配 `Mon DD, YYYY`。
  - 不带 FX 时，TO_DATE 接受少于元素位数的数字：`'31-JAN-2'` 配 `DD-MON-RR` 为 2002-01-31。
  - 不带 FX 时，文本中可以用别的标点代替格式中的标点，也可以省略（`'31/JAN/24'`、`'31JAN24'`）；MM 也接受月份名（String-to-Date Conversion Rules，第 2 章；tests/measured/dates-of-texts.txt）。
  - 元素超出范围时立即报错，先于其后的内容：应为数字处出现字母是 ORA-01858，年份处是 ORA-01841；负号总是超出范围，正号不起作用。
  - 不带格式的 TO_CHAR 作用于文本时得到该文本，CHAR 保留其空格；作用于国家字符集文本时得到同样内容的 VARCHAR2。
  - 带格式的 TO_CHAR 作用于文本时，结果与其数值的相同，格式为 NULL 时也先转换：`TO_CHAR('12', '99')` 是 `' 12'`。不是数的文本是 ORA-06502“character to number conversion error”，日期格式是 ORA-01481。
- **隐式转换。**
  - `||` 把 NUMBER 写成文本（`12 || 'a'` 为 `'12a'`）。
  - 与 DATE 比较的文本按 `DD-MON-RR` 读取。
  - `'1,000' + 1` 和 `'1 2' + 1` 是 ORA-06502“character to number conversion error”。
- **拒绝：**
  - TO_DATE 中的 YY，以及文本中缺少年或月，因为两者都取当前日期的值。
  - AMERICAN 以外的 NLS_DATE_LANGUAGE。
- **数据库路径上的文本绑定变量。** 现在绑定为 VARCHAR2(8191)。
  - 客户端以字符为单位确定 VARCHAR2 绑定的大小，每个字符最多 4 字节，所以大小为 n 的绑定可容纳 4n 字节（实测：大小为 5 的绑定接受 20 个字符，21 个是 ORA-06502）。
  - PL/SQL 把超过 32767 字节的绑定当作 LONG，向其赋 DATE 是 PLS-00382。8191 接受 DATE，8192 不接受。
  - 因此文本绑定可容纳 32764 字节，更长的值是 ORA-06502。解释器相应地绑定为 32764 字节的 VARCHAR2。
- **块给宿主变量的文本比它长时，予以截断。**
  - Pro*COBOL Programmer's Guide 写明：截断且不引发异常，指示变量得到原长度（26 的 6.1.3.2 和 6.5.2；8.0.5、10.2、12.2、19 相同）。
  - 这些版本都没有写此时 SQLWARN1 和 SQLSTATE 01004 是否报告截断（对列则会报告；见 26 的 SQLCA 和 SQLSTATE 表）。因此读取其中之一或使用 WHENEVER SQLWARNING 的程序在该处结束，编译后的程序则在块处结束，其他程序继续运行。下一条语句之后，它们的值重新确定。
  - PL/SQL 把 CHAR 补空格到绑定长度时，指示变量应得到的长度无法确定：这里的绑定是 8191 个字符以上，而 Oracle 自己的运行时可能用别的长度。宿主变量有指示变量时，达到该长度且放得下的部分之后只有空格的文本予以拒绝。
  - 过长的 RAW 仍然拒绝：手册只讲到 "a truncated string value"。

## PL/SQL：Oracle Database Free 23.26 上的控制语句

解释器遵循 PL/SQL Language Reference 23 第 5 章，以及第 14 章中 IF、CASE、LOOP、WHILE、FOR、EXIT、CONTINUE 和 GOTO 的语法图，以及第 14 章的迭代器（FOR LOOP Statement Overview、Iterator）。手册没有写的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/control.toml 和 collections.toml。

- **FOR 的边界。**
  - 只求值一次，按远离零的方向四舍五入：`1.5..3.5` 为 2、3、4。
  - 边界为 NULL 是 ORA-06502，超出 PLS_INTEGER 是 ORA-01426。
  - BOOLEAN 边界是 PLS-00862，报告位置在范围的开头。
- **FOR 的迭代控制（21c）。**
  - 迭代变量的隐式类型按表 14-1：步进控制和单表达式控制是 PLS_INTEGER，VALUES OF 是集合的元素类型，INDICES OF 是它的索引类型，PAIRS OF 是索引类型和元素类型。显式类型转换每个值；超出它的是 ORA-06502（`NUMBER(2)` 遇到 100）。
  - 边界、步长和单表达式都转换为迭代变量的类型：PLS_INTEGER 下 `BY 2.5` 为 3、`BY 0.5` 为 1，`BY 0.4` 为 0，是 ORA-06502；`FOR n NUMBER(5,1) IN 1.0..2.0 BY 0.25` 为 1、1.3、1.6、1.9。步长为 0、小于 0 或 NULL 是 ORA-06502，不是数字的文本是带细节的 ORA-06502。
  - 范围最后一个值之后的值先做范围判断，再转换到该类型：`2147483645..2147483647 BY 2` 正常结束而不报 ORA-01426（步长或边界超出 PLS_INTEGER 时，在控制开始时是 ORA-01426）。
  - 迭代变量默认不可变，除非 MUTABLE，或所有控制都是游标控制：赋值是 PLS-00363。MUTABLE 时，步进控制和 REPEAT 控制的下一个值从改动后的值算起；VALUES OF、INDICES OF 和 PAIRS OF 的值不改变序列。INDICES OF 和 PAIRS OF 的索引迭代变量不能为 MUTABLE：PLS-00861 在 line 0, column 0，PLS-00854 在迭代变量处。
  - 第一个控制的迭代变量是其类型的默认值 NULL：`FOR i IN i + 1..3` 运行时是 ORA-06502。控制之间，迭代变量保留上一个值，包括 WHILE 不为 TRUE 的那个值；不产生任何值的控制使它保持原值。
  - 集合变量每一步都重新读取（手册对集合在循环中修改时会发生什么未作规定）：循环体中在当前键之后添加的元素会被看到，删除的元素被跳过，按集合的键顺序（文本按键的二进制顺序：'C' < 'a' < 'b'）。null 嵌套表和空关联数组不产生值。
  - 同一控制上 WHILE 先于 WHEN 求值；不是 BOOLEAN 的表达式是 PLS-00382。WHEN 在 WHILE 之前是 PLS-00103，位置在 WHILE，带表达式的期望符号列表。
  - 报错：PLS-00855（PAIRS OF 只有一个迭代变量，在控制处）、PLS-00856（不是 PAIRS OF 的控制有两个迭代变量，在控制处）、PLS-00857（单表达式带 REVERSE，在它处）、PLS-00860（表达式不是集合，在 line 0, column 0）、PLS-00862（迭代变量的类型与控制不兼容，在控制处或范围开始处）、PLS-00863（迭代变量必须是数值类型，在它的名字处）、PLS-00364（隐式类型的循环索引变量出现在自己的集合控制表达式里，在使用处）。
- **标签。**
  - END LOOP 或 END CASE 后的标签不必是该语句的标签。
  - 两层嵌套循环有同一标签时，带该标签的 EXIT 或 CONTINUE 作用于内层循环。
  - PLS-00373（标签不属于循环）报告在 EXIT 处，而不是标签处。
  - 后面没有语句的标签是 PLS-00103，带有它自己的期望符号列表。
- **GOTO。**
  - 目标在 IF 或 CASE 分支内是 PLS-00375，此时 "Statement ignored" 报告在开始该分支的 THEN 或 ELSE 处。
  - 循环或块内的标签从外部看不到：PLS-00201。
  - 两个语句共有的标签是 PLS-00371。
- **尚未实现，予以拒绝：** 第 10 单元的游标 FOR 循环，以及迭代器的游标迭代控制（LR 23, ch. 14, cursor_iteration_control）。

## PL/SQL：Oracle Database Free 23.26 上表达式中的 SQL 函数

对 PL/SQL 表达式中可用的字符函数、数值函数、与 NULL 相关的函数和正则表达式函数，解释器按 SQL Language Reference 23 第 7 章实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20 和 2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/functions.toml 和 sql_functions_more.toml。

- **结果类型。** CHAR 参数得到 VARCHAR2，与 STANDARD 包的声明一致；但 COALESCE 和 NULLIF 原样返回参数：对 `C CHAR(5) := 'ab'`，`UPPER(C) = 'AB'` 和 `NVL(C, 'x') = 'ab'` 为 FALSE，`COALESCE(C, 'x') = 'ab'` 为 TRUE。
- **位置和长度四舍五入：** `SUBSTR('hello', 1.7, 2.9)` 是 `ell`，`LPAD('ab', 2.9)` 是 ` ab`，`ROUND(2.567, 1.9)` 是 2.57。
- **不需要的参数不做转换：** `NVL(1, 'x')` 和 `COALESCE(1, 'a')` 都是 1。
- **REMAINDER 和 BITAND。** REMAINDER 是 n - m*N，N 是最接近 n/m 的整数，恰好一半时取偶数：`REMAINDER(11, 4)` 是 -1，`REMAINDER(11, 5)` 是 1，`REMAINDER(5.5, 2)` 是 -.5，而 `REMAINDER(5, 2)` 是 1，`REMAINDER(7, 2)` 是 -1，`REMAINDER(-5, 2)` 是 -1。在 PL/SQL 表达式中除数为零是 ORA-06502，不带详细信息（实测 `REMAINDER(11, 0)`），而不是 ORA-01476。BITAND 把参数向零截断，负数按二进制补码：`BITAND(1.9, 2)` 是 0，`BITAND(-1, 5)` 是 5，`BITAND(-1, -5)` 是 -5。
- **ASCIISTR 和 UNISTR。** ASCIISTR 把 ASCII 以外的字符写成反斜杠加四个大写十六进制数字，对应它的 UTF-16 单元（`ASCIISTR('aé日')` 是 `a\00E9\65E5`）；UNISTR 读回它们，`\\` 是一个反斜杠。
- **字节、字符、UTF-16 单元和码点。** 数据库字符集是 AL32UTF8，NCHAR 是 AL16UTF16：`LENGTHB('é日a')` 是 6，LENGTHC、LENGTH2 和 LENGTH4 是 3。SUBSTRB 和 INSTRB 按字节计，SUBSTRC 和 INSTRC 按字符，SUBSTR2 和 INSTR2 按 UTF-16 单元，SUBSTR4 和 INSTR4 按码点；位置和长度与其余函数一样四舍五入（`SUBSTR2('é日a', 2.9, 1.2)` 是 `a`）。
- **REVERSE** 是 SQL 函数，但 Oracle Database Free 23.26.4 的 PL/SQL 编译器不认识它：PL/SQL 表达式中的 `REVERSE('abc')` 在名字处报 PLS-00201 "identifier 'REVERSE' must be declared"。
- **只能用于 SQL 的函数。** "SQL Functions in PL/SQL Expressions" 中列出的 DECODE、DUMP 和 VSIZE 在函数名处报 PLS-00204 "function or pseudo-column 'X' may be used inside a SQL statement only"，语句处报 "Statement ignored"。该列表中的其他函数（BIN_TO_NUM、LNNVL、SYS_CONNECT_BY_PATH、WIDTH_BUCKET、COLLATION、NLS_COLLATION_ID、NLS_COLLATION_NAME）不为 Oracle Database Free 23.26.4 的 PL/SQL 编译器所知：与 REVERSE 一样，都在函数名处报 PLS-00201。
- **未声明的名称。** 实测了 45 个名称，分别作为值、操作数、条件、参数、赋值目标、语句和声明中的初值（tests/measured/unknown-names.txt）。
  - PLS-00201 写出前两个名称：`NOPE.X.Y` 是 "identifier 'NOPE.X' must be declared"，位置在第一个名称。
  - 包中没有的名称，如 `DBMS_OUTPUT.NOPE` 或 `STANDARD.NOPE`，在该名称处报 PLS-00302。
  - 函数或过程名之后的名称在最后一个名称处报 PLS-00225 "subprogram or cursor 'SYSDATE' reference is out of scope"：`SYSDATE.X`、`SYSDATE.X.Y`、`UPPER.X(1)`，块中的函数也一样。
  - 拒绝：调用结果之后的名称（`SYSDATE().X`，Oracle 报 PLS-00487），以及作为值或目标、由多个未知名称组成的调用。
- **错误的列按字节计。** 它前面的字符按其在数据库字符集中的字节数计（在 AL32UTF8 中实测：行中的 `'a😀b'`、`'あいう'` 和 `'あい'` 使列增加 13；与 `'xx'` 之后相比，`'アイ'` 之后的列在 AL32UTF8 中多 4、在 JA16SJIS 中多 2，`'ｱｲ'` 之后分别多 4 和相同）。
- **ORA-06550 列出多少个错误。** Oracle 列出前 20 个，"Statement ignored" 和 "Item ignored" 也计入：11 条语句各有一个错误时，列出十个。之后是 `Help:` 行。
- **正则表达式函数**（SQL Language Reference 23 第 7 章 "Regular Expression Functions"）：REGEXP_LIKE、REGEXP_COUNT、REGEXP_INSTR、REGEXP_SUBSTR 和 REGEXP_REPLACE。
  - REGEXP_LIKE 在 PL/SQL 表达式中是 BOOLEAN；匹配采用最左优先，与 Oracle 一致（`REGEXP_SUBSTR('abc', 'b|bc')` 是 `b`）。接受匹配参数 i、c、n、m 和 x；其他字母或本引擎不接受的模式会被拒绝。
  - 参数为 NULL 时结果为 NULL，但 REGEXP_REPLACE 的 NULL 模式返回源文本，NULL 替换删去匹配。位置或出现次数小于 1 是 ORA-01428 "Argument N is out of range."，在调用的行，带 Help 行；返回选项或子表达式超出范围也一样。
  - `REGEXP_COUNT('banana', 'an')` 是 2；`REGEXP_INSTR('banana', 'an', 1, 2)` 是 4，返回选项为 1 时第一个匹配之后的位置是 4；`REGEXP_SUBSTR('banana', 'an.')` 是 `ana`；`REGEXP_REPLACE('banana', 'a(.)', '<\1>')` 是 `b<n><n>a`，REGEXP_REPLACE 的出现次数 0 替换全部。
- **错误。**
  - 不带详细信息的 ORA-06502：出现次数为 0 的 `INSTR`、`CHR(-1)`、`POWER(0, -1)`。
  - 需要数值的地方给了不是数字的文本：ORA-06502 "character to number conversion error"。
  - 结果超过 32767 字节：ORA-06502 "character string buffer too small"。
  - 参数个数不对或有 BOOLEAN 参数（包括只有一个参数的 `COALESCE`）：在函数名处报 PLS-00306，并报 "Statement ignored"。
- **尚未实现，予以拒绝：** 第 7 章中 PL/SQL 也有的其他函数（BFILENAME、CHARTOROWID、CONVERT、NEW_TIME、NUMTODSINTERVAL、NUMTOYMINTERVAL、RAWTONHEX、ROWIDTOCHAR、ROWIDTONCHAR、SCN_TO_TIMESTAMP、TIMESTAMP_TO_SCN、TO_DSINTERVAL、TO_MULTI_BYTE、TO_NCHAR、TO_SINGLE_BYTE、TO_TIMESTAMP_TZ、TO_YMINTERVAL、TREAT、USERENV、VALIDATE_CONVERSION；NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT、NLS_CHARSET_ 函数、EXTRACT、国家字符类型、SOUNDEX、COMPOSE、DECOMPOSE、NCHR、CAST 和数值数学函数见下面的各节，日期函数另有节）。

<a id="plsql-other-characters"></a>

## PL/SQL：Oracle Database Free 23.26 上函数中 ASCII 以外的字符

解释器按 SQL Language Reference 23 第 7 章实现 UPPER、LOWER、INITCAP、ASCII、CHR、SUBSTRB、NEXT_DAY 以及日期 ROUND 和 TRUNC 的格式。数据库字符集是 AL32UTF8，NCHAR 是 AL16UTF16；手册没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/character_sets.toml；大小写表由 crates/cobaltite-plsql/measure/case_map.sql 和 case_map.js 生成。

- **UPPER、LOWER、INITCAP 的大小写是 Oracle 的，不是 Unicode 或 Rust 的。** 在 PL/SQL 中对 U+0001 到 U+10FFFF 除代理项的每个码点以 VARCHAR2 和 NVARCHAR2 实测（src/case_map.rs）。一个字符变成一个字符，从不变多（`UPPER('ß')` 是 `ß`，`UPPER('ǆ')` 是 `Ǆ`）。表与 Unicode 的简单大小写约有 100 个码点不同：Oracle 把 Unicode 17 的字母如 U+16EA0（到 U+16EB8）和 U+1F80（到 U+1F88）映射为大写，不映射 U+019B、U+023A、U+023E、U+023F、U+0240、U+0250 至 0252、U+025C、U+0261、U+0264 至 0266、U+026A 至 026C、U+0271、U+027D、U+0282、U+0287、U+029D、U+029E。`LOWER('İ')` 是 `i`，`UPPER('ı')` 是 `I`。
- **数据库字符集不做使字符在 AL32UTF8 中变长的大小写转换。** NVARCHAR2 有 1505 个大写映射和 1488 个小写映射；VARCHAR2 相同，只是不含把两字节字符变成三字节的映射（`LOWER('Ⱥ')` 是 `Ⱥ`，NVARCHAR2 得 `ⱥ`；`UPPER('ɐ')` 是 `ɐ`，NVARCHAR2 得 `Ɐ`）。变成更短字符的映射两者都做（`UPPER('ⱥ')` 是 `Ⱥ`）。结果采用与参数相同的字符集。
- **INITCAP 的单词**首字符大写，其余小写；单词是字符集中单词字符的连续段。AL32UTF8 有 234 个范围，AL16UTF16 有 229 个：Unicode 中有大小写的字母和数字，不含 CJK 表意文字（`INITCAP('éCOLE 日本a ǆX')` 是 `École 日本A Ǆx`）。U+0380 至 U+0382 在 NVARCHAR2 中改变大小写，在 VARCHAR2 中不变。
- **ASCII** 对字符给出它在 AL32UTF8 中的字节数，首字节最高（`ASCII('é')` 是 50089，`ASCII('😀')` 是 4036991104）；NVARCHAR2 中给出它的 UTF-16 单元数（`ASCII(N'é')` 是 233，`ASCII(N'😀')` 是 3627933184）。
- **127 以上的 CHR** 是 AL32UTF8 中该数的字节，首字节最高：`CHR(50089)` 是 `é`，`CHR(14844588)` 是 `€`，`CHR(4036991104)` 是 `😀`。数向零截断（`CHR(127.6)` 是 7F）。超过 4294967295 或小于 0 是 ORA-06502；在字符中间结束的字节（`CHR(57986)` 即 C2A9 截为两字节）是 ORA-29275 "partial multibyte character"。不是 UTF-8 字符的字节（`CHR(128)` 是 80，`CHR(49729)` 是 C241）Oracle 原样保留，这里的文本无法保存：拒绝。
- **切到字符中间的 SUBSTRB** 为取到的部分中每个半个字符的字节给出一个空格；当取到的部分从文本开头三个字节内的某个字符开始，空格延伸到该字符末尾，超过长度（`SUBSTRB('é日a', 4, 1)` 是一个空格，`SUBSTRB('日', 2, 1)` 两个，`SUBSTRB('a😀', 3, 1)` 三个，`SUBSTRB('é日a', 1, 3)` 是 `é `）。实测了 1581 个位置和长度，src/functions.rs 的模型全部符合。
- **NCHAR 或 NVARCHAR2 的 SUBSTRB** 按 AL16UTF16 的字节计，取完整的两个字节单元：`SUBSTRB(N'é日a', 2, 3)` 是 `日`，`SUBSTRB(N'é日a', 2, 2)` 是 NULL。实测了 1314 个位置和长度。U+FFFF 以上字符的一半（Oracle 单独保留）被拒绝。
- **NEXT_DAY** 按 LOWER 的大小写读星期：`'frİ'` 是星期五，`'frı'` 是 ORA-01846，虽然 UPPER 把 ı 变成 I；`'FRIé'` 和 `'SUNDAY日'` 可用，前三个字母就够。日期 ROUND 或 TRUNC 的格式中只要有 ASCII 以外的字符就是 ORA-01821 "date format not recognized"，即使它的 UPPER 是 ASCII（`'ıw'`、`'MMé'`）。
- **LPAD 和 RPAD 按显示长度计数，而没有手册给出字符的显示宽度**（T0497）。SQL Language Reference 说 n 是结果在终端上显示的长度，在某些多字节字符集中与字符数不同（19c、23ai 和 26ai 第 7 章 LPAD、RPAD）；Globalization Support Guide 在 NCHAR 的 RPAD 处重复了这一点（"Programming with Unicode"），也没有给出字符的宽度。因此在任何字符集中，解释器都拒绝会被计数的 ASCII 以外字符的 LPAD 和 RPAD。在 Oracle Database Free 23.26.4 的 AL32UTF8 数据库和 JA16SJIS 数据库上用 PL/SQL 实测（2026-12-25；由 cobaltite-description 的测试 `lpad_and_rpad_count_the_display_length_sql_lr_23_ch_7_t0497` 检查）：

  | 块 | AL32UTF8 | JA16SJIS |
  | --- | --- | --- |
  | `LPAD('日本', 5, '*')` | `*日本` | `*日本` |
  | `LPAD('日本', 3)`、`RPAD('日本', 3, '*')` | ` 日`、`日 `（被切开的宽字符变成空格，而不是填充字符） | 相同 |
  | `LPAD('a', 4, 'ア')` | ` アa` | 相同 |
  | `LPAD('Α', 3, '*')`、`LPAD('Ж', 3, '*')` | `**Α`、`**Ж`（1 列） | `*Α`、`*Ж`（2 列） |
  | `LPAD('ｱ', 3, '*')`、`LPAD('é', 3, '*')`、组合字符 U+0301 | 各 1 列 | ｱ 1 列 |
  | 가、Ａ、😀 | 各 2 列 | Ａ 2 列 |
  | ①、─、¥ | 各 1 列 | ① 和 ─ 2 列 |
  | `LPAD(CHR(9), 3, '*')`、`LPAD(CHR(0), 3, '*')`、`RPAD(CHR(127), 3, CHR(7))` | 各 1 列 | 相同 |
  | 日本 的 NVARCHAR2 `LPAD(x, 5, '*')` | `*日本` | 相同 |

<a id="plsql-national-functions"></a>

## PL/SQL：国家字符类型、SOUNDEX、COMPOSE、DECOMPOSE、NCHR 和 CAST（Oracle Database Free 23.26）

对 NCHAR 和 NVARCHAR2，解释器按 PL/SQL Language Reference 23 第 4 章（"PL/SQL Data Types"）；对 SOUNDEX（第 367 页）、COMPOSE（第 89 页）、DECOMPOSE（第 119 页）、NCHR 和 CAST（表 7-1，第 61 页），按 SQL Language Reference 23 第 7 章实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/national.toml 和 cast.toml。

- **NCHAR 和 NVARCHAR2。** 国家字符集是 AL16UTF16，每个字符两个字节：NVARCHAR2 `'ééé'` 的 `LENGTHB` 是 6，NCHAR(5) `'ab'` 的 `LENGTHB` 是 10。长度按字符计：NVARCHAR2(5) 接受 `'ééé'`，不接受 `'abcdef'`。NCHAR 用空格补齐（`NCHAR(5) := 'ab'` 有 5 个字符），`NCHAR(3) := ''` 是三个空格。超出长度的值是 ORA-06502 "character string buffer too small"。
- **SOUNDEX**（SQL Language Reference 23 第 7 章 SOUNDEX，第 367 页）取第一个 ASCII 字母的大写形式和至多三位数字：b、f、p、v 为 1；c、g、j、k、q、s、x、z 为 2；d、t 为 3；l 为 4；m、n 为 5；r 为 6。与前一字母数字相同的相邻字母略去；元音、h、w、y 或任何非 ASCII 字母都会重置。数字补零到四个字符：`SOUNDEX('Smith')` 和 `SOUNDEX('Smythe')` 是 S530，`'Ashcraft'` 是 A226，`'Pfister'` 是 P236，`'bib'` 和 `'b b'` 是 B100。没有 ASCII 字母时结果是 NULL（`''`、`'123'`、`'é'`）。NVARCHAR2 得到 NVARCHAR2：`SOUNDEX(NVARCHAR2 'Robert')` 是 R163，`LENGTHB(SOUNDEX(NVARCHAR2 'Robert'))` 是 8。
- **COMPOSE**（第 7 章 COMPOSE，第 89 页）对得到的字符做规范合成，不分解输入，也不重排其组合记号：`'e'` + U+0301 是 U+00E9；`'e'` + U+0301 + U+0323 是 U+00E9 + U+0323；U+212B 保持不变；谚文字母 U+1100 + U+1161 合成为 U+AC00。NVARCHAR2 得到 NVARCHAR2：`LENGTHB(COMPOSE(NVARCHAR2 'abc'))` 是 6。
- **DECOMPOSE**（第 7 章 DECOMPOSE，第 119 页）是 NFD，指定 `'COMPATIBILITY'` 时是 NFKD：`'é'` 是 `'e'` + U+0301，`'Å'` 是 `'A'` + U+030A，`'ﬁ'`（U+FB01）在规范形式下不变，在 COMPATIBILITY 下是 `'fi'`，`'²'` 不变，在 COMPATIBILITY 下是 `'2'`。组合记号按规范类别排序：`DECOMPOSE('é' + U+0323)` 是 `'e'` + U+0323 + U+0301。NVARCHAR2 得到 NVARCHAR2（`LENGTHB(DECOMPOSE(NVARCHAR2 'é'))` 是 4）。形式为 NULL 或未知时是 ORA-06502，不带详细信息。
- **NCHR**（第 7 章 NCHR）把数字向零截断小数后取其低 16 位作为 UTF-16 单元，返回 NVARCHAR2：`NCHR(65)` 是 `'A'`（`LENGTHB` 为 2），`NCHR(26085)` 是 `'日'`，`NCHR(131137)` 是 `'A'`，`NCHR(65.9)` 是 `'A'`。负数是不带详细信息的 ORA-06502，并且 ORA-06512 在语句的那一行之前先给出 "SYS.STANDARD" 第 563 行。
- **CAST**（第 7 章 CAST，表 7-1 "Allowed Conversions for CAST"，第 61 页）。在 PL/SQL 中类型不能带长度、精度或标度：`CAST('1' AS VARCHAR2(10))` 在左括号处是 PLS-00103，Oracle 还会说用 "," 替换了 "(" 以继续。Oracle 不接受的 CAST 在操作数处是 PLS-00382 "expression is of wrong type"，语句处是 "Statement ignored"：文本变量或字面量到 VARCHAR2、CHAR、NVARCHAR2 或 NCHAR、同一 TIMESTAMP 或区间类型、从数字到 RAW、从数字到 DATE 或从 DATE 到数字。
  - 表达式给出的文本可以转换为同类的文本类型（tests/measured/casts-texts.txt）：UPPER、TO_CHAR、USER、TZ_OFFSET 等函数的值、`||` 的值和 CAST 为 VARCHAR2 的值可到 VARCHAR2 和 NVARCHAR2，不能到 CHAR；返回 CHAR 的函数的值，以及字面量的 COALESCE、NVL2 和 CASE 的值只能到 CHAR。其他函数未实测，予以拒绝。
  - CAST 为 BOOLEAN 的值直接进入文本时是 TRUE 或 FALSE，进入数字时是 1 或 0（tests/measured/casts-boolean.txt）：赋值、初值、IN 参数、RETURN、构造器和 TO_CHAR，前面有 NOT 或作为 CASE 的结果时也一样。不能进入 PLS_INTEGER、CLOB、BLOB、RAW、ROWID 或日期时间类型，NULL 的 CAST 也不能（PLS-00382）；与 `||` 一起使用是 PLS-00306。BOOLEAN 变量不能进入其中任何一种。Oracle 在以下位置也会转换，但这里予以拒绝：作为其他函数的参数，与 `+` 一起使用，与文本比较。
  - 数字、文本和 BOOLEAN：`CAST(123 AS VARCHAR2)` 和 `CAST(123 AS CHAR)` 是 `'123'`；`CAST(TRUE AS NUMBER)` 是 1，`CAST(FALSE AS NUMBER)` 是 0；`CAST(TRUE AS VARCHAR2)` 是 `'TRUE'`；`CAST(0 AS BOOLEAN)` 和 `CAST(0.0 AS BOOLEAN)` 是 FALSE，`CAST(2 AS BOOLEAN)` 和 `CAST(-1 AS BOOLEAN)` 是 TRUE。文本去掉首尾空格，不区分大小写地接受 TRUE、YES、ON、T、Y、1 或 FALSE、NO、OFF、F、N、0；其他文本是不带详细信息的 ORA-06502。`CAST(NULL AS BOOLEAN)` 能编译，值为 NULL。
  - 数字之间的 CAST 取决于声明的类型（每一对都已实测，tests/measured/casts.txt 和 casts-numbers.txt；表中的 PLS-00382 是 Oracle 的结果，不是解释器的拒绝）：

    | 从 | INTEGER、INT | SMALLINT | DECIMAL、DEC、NUMERIC | NUMBER | PLS_INTEGER 及同类 |
    |---|---|---|---|---|---|
    | 文本、BINARY_FLOAT、BINARY_DOUBLE | 可以 | 可以 | 可以 | 可以 | 可以 |
    | PLS_INTEGER、BINARY_INTEGER、NATURAL、POSITIVE、SIGNTYPE | 可以 | 可以 | 可以 | 可以 | 只能到自身的类型 |
    | INTEGER、INT | 可以 | PLS-00382 | PLS-00382 | PLS-00382 | 可以 |
    | SMALLINT | PLS-00382 | 可以 | PLS-00382 | PLS-00382 | 可以 |
    | 不带精度的 DECIMAL、DEC、NUMERIC | PLS-00382 | PLS-00382 | 可以 | PLS-00382 | 可以 |
    | 带精度的 NUMBER、DECIMAL 等 | PLS-00382 | PLS-00382 | PLS-00382 | PLS-00382 | 可以 |
    | NUMBER、数值宿主变量 | PLS-00382 | PLS-00382 | PLS-00382 | 可以 | 可以 |

  - 表达式在这里也有类型：整数的算术、ABS、ROUND、NVL 和 INSTR 是 PLS_INTEGER；`5` 这样的字面量、集合的方法，以及结果为不同整数类型的 CASE 或 COALESCE 是 BINARY_INTEGER；LENGTH 是 NATURAL，SIGN 是 SIGNTYPE，ASCII 和 DBMS_LOB 的函数是 INTEGER。含 NUMBER 或 INTEGER 的算术、MOD 和 `/` 是 NUMBER。SIMPLE_INTEGER 与 BINARY_INTEGER 相同。
  - INTEGER、SMALLINT、DECIMAL、DEC 和 NUMERIC 舍入为整数：`CAST('12.5' AS DECIMAL)` 是 13。不带精度的 DECIMAL、DEC 和 NUMERIC 作为变量和参数时同样没有小数（"the scale (s) defaults to 0"，SQL Language Reference 19，第 2 章，"ANSI, DB2, and SQL/DS Data Types"）。超过 38 位是 ORA-06502 "number precision too large"。
  - 文本 CAST 到这些类型后，如果值直接进入以下 NUMBER，Oracle 并不总是舍入：宿主变量、参数、外层子程序的变量、函数值或构造器的值。这取决于 PLSQL_OPTIMIZE_LEVEL：为 0 和 1 时舍入，与手册一致（INTEGER 是 NUMBER(p,0)）；为 2（默认值）和 3 时，`:1 := CAST('12.5' AS INTEGER)` 使数值宿主变量得到 12.5，1e40 也被接受。解释器与级别 2 的 Oracle 相同。
    - 不舍入：CAST 单独使用，或与不改变值的字面量一起使用（`+ 0`、`- 0`、`* 1`、`/ 1`），并进入宿主变量、作为函数值或用于构造器。
    - 相同的 CAST（包括对变量副本的 CAST）Oracle 只计算一次：`:1 := CAST('12.5' AS INTEGER); :2 := CAST('12.5' AS INTEGER);` 得到 12.5 和 13，在循环中得到 13（级别 2 和 3）。值会被舍入时拒绝：循环中、有 GOTO 的块中的这种 CAST，以及除了针对另一个字面量之外还有另一个这种 CAST 的情况。
    - 舍入：与任何其他字面量一起使用（`+ 1` 得到 14），在 CASE 中，负号之后，在下面所列以外的函数中，以及进入块的变量、元素或文本。
    - 值需要舍入或过长时予以拒绝，因为 Oracle 只在部分情况下舍入：与变量一起使用，以及在 NVL、NVL2 和 TO_NUMBER 中；进入参数或外层子程序的变量（参数在调用之后是 12.5，而子程序自己读取时是 13）；以及用于 OTHERS（记录的两个字段中，第一个是 12.5，第二个是 13）。
    - 同样拒绝：NVL 的第一个参数不是 NULL 时，第二个参数中的 CAST 用于函数值、参数或外层变量，而文本不是 38 位以内的数，或来自程序自己的函数。N 为 0 时，`RETURN NVL(N, CAST('1e40' AS INTEGER))` 在级别 2 是 ORA-06502，在级别 3 是 0；文本不是数时也一样。在宿主变量和构造器中，两个级别都是 0；在宿主变量中，NVL 与 `+ 1` 一起使用或位于另一个 NVL 中时也是。CAST 中程序自己的函数在每个级别都会被调用。NVL 位于 NVL2 或 TO_NUMBER 中，以及在构造器中与会改变值的运算一起使用或位于另一个 NVL 中的情况没有实测，予以拒绝。
    - 在级别 2 实测 2897 个块（tests/measured/casts-targets.txt），在级别 0 至 3 实测 1151 个块（tests/measured/casts-operators.txt）。
  - CLOB 接受文本、CLOB 和 NCLOB，BLOB 接受 RAW 和 BLOB，VARCHAR2 接受 CLOB，NVARCHAR2 接受 NCLOB，RAW 接受 BLOB。从数字到 CLOB，以及从文本或数字到 BLOB，都是 PLS-00382。
  - 因未实测而拒绝：以 NATURALN 和 POSITIVEN 为目标类型；对 SIMPLE_INTEGER 的 ROUND、NVL 等到整数类型。尚未实现：CAST 到 NCLOB。同样拒绝：数值为 1E126 以上的文本，Oracle 会得到无穷的 NUMBER；FLOAT、REAL 和 LONG。
  - 字符：`CAST(123 AS NCHAR)` 和 `CAST(123 AS CHAR)` 使用数据库字符集（`LENGTHB` 为 3），`CAST(123 AS NVARCHAR2)` 使用国家字符集（`LENGTHB` 为 6）；都不补齐。
  - 日期和时间戳：DATE 到 VARCHAR2 按 NLS_DATE_FORMAT（`02-JAN-24`）；`CAST(TIMESTAMP '2024-01-02 03:04:05.6' AS DATE)` 丢弃小数部分；TIMESTAMP 到 VARCHAR2 按 NLS_TIMESTAMP_FORMAT，小数有九位（`02-JAN-24 03.04.05.600000000 AM`）；文本按默认格式读取。DATE 到 DATE 允许；TIMESTAMP 到 TIMESTAMP 是 PLS-00382。
  - 区间和 RAW：文本读作区间（`'2-3'` 为 INTERVAL YEAR TO MONTH，`'1 02:03:04'` 为 INTERVAL DAY TO SECOND）；`CAST('123' AS RAW)` 是 `0123`（LENGTH 4），`CAST('abc' AS RAW)` 是 `0ABC`，不是十六进制的文本是 ORA-06502 "hex to raw conversion error"，RAW 到 VARCHAR2 得到其十六进制字符。

<a id="plsql-nls-functions"></a>

## PL/SQL：Oracle Database Free 23.26 上的 NLS 函数和 EXTRACT

对 NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT、NLS_CHARSET_NAME、NLS_CHARSET_ID、NLS_CHARSET_DECL_LEN 和 EXTRACT（datetime），解释器按 SQL Language Reference 23 第 7 章实现；NLS 参数按第 3 章。Oracle AI Database 26ai Free 23.26.4 的会话中 NLS_SORT=BINARY、NLS_LANGUAGE=AMERICAN，数据库字符集为 AL32UTF8；页面没有说明的部分在其上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/nls_functions.toml 和 extract.toml。

- **NLS_UPPER、NLS_LOWER、NLS_INITCAP。** 每个字符映射到其简单大小写，一个字符对应一个字符：`NLS_UPPER('aBc é ß 日 ς İ ı µ')` 是 `ABC É ß 日 Σ İ I Μ`（ß 保持 ß），`NLS_LOWER('İ ẞ')` 是 `i ß`；NLS_INITCAP 在任何非字母、非数字的字符之后开始一个词（`NLS_INITCAP('hello-world foo_bar 1st')` 是 `Hello-World Foo_Bar 1st`）。第二个参数的 NLS_SORT 不改变结果，TURKISH 也一样（`NLS_UPPER('i ı I İ', 'NLS_SORT=TURKISH')` 是 `I I I İ`）。数字或 DATE 先转换为文本；第一个参数为 NULL 时得到 NULL，第二个参数为 NULL 时与没有一样。
- **nlsparam。** 写成 `NLS_SORT = sort`，大小写不限，两侧可有空格。sort 是 V$NLS_VALID_VALUES 中不含空格的值，或其后加 `_CI` 或 `_AI`（BINARY_CI、GENERIC_M_CI）。其他文本都是不带详细信息的 ORA-06502：`NLS_SORT=X`、`X_CI`、`BINARY_CI_AI`、`CANADIAN FRENCH`、`NLS_SORT=`、`NLS_LANGUAGE=AMERICAN`，以及单独的 `BINARY_CI`。
- **NLSSORT。** 在 PL/SQL 中其 RAW 以十六进制字符放入文本。BINARY（以及没有 nlsparam 时）是文本的 AL32UTF8 字节加一个零字节：`NLSSORT('abc')` 是 `61626300`，`NLSSORT('é')` 是 `C3A900`。BINARY_CI 先取每个字符的简单小写（`NLSSORT('ABC', 'NLS_SORT=BINARY_CI')` 是 `61626300`，É 是 `C3A900`，ß 仍是 `C39F00`）。NULL 和空文本得到 NULL。BINARY_AI（去掉重音并把 ß 变为 `ss`）和语言排序（`GENERIC_M` 得到 `01EA01EF01F4000002020200020202`）的键没有页面说明，予以拒绝。
- **NLS_CHARSET_NAME 和 NLS_CHARSET_ID。** Oracle Free 23.26.4 的 279 个字符集，id 从 1 到 2002（US7ASCII 1、WE8ISO8859P1 31、WE8MSWIN1252 178、JA16SJIS 832、ZHS16GBK 852、UTF8 871、AL32UTF8 873、AL16UTF16 2000、AL16UTF16LE 2002），对每个 id 用 NLS_CHARSET_NAME 实测。id 按远离零的方向四舍五入（873.4 是 AL32UTF8，873.5 是 NULL），文本会转换；未知 id 得到 NULL。名字大小写不限，但不能带空格（`'utf8'` 是 871，`'AL32UTF8 '` 是 NULL）。
- **NLS_CHARSET_DECL_LEN。** 对 AL16UTF16（2000）是字节数除以二并截断，对其他字符集是字节数；两个数都先截断（`NLS_CHARSET_DECL_LEN(11.9, 2000)` 是 5，`(10, 2000.9)` 是 5）。不是字符集的 id（0、99999、2001.9）或负数是 ORA-01760 "illegal argument for function"，带 "SYS.STANDARD" 第 264 行的 ORA-06512。
- **PL/SQL 不认识的。** NLS_CHARSET_MAX_LEN 与 NLS_COLLATION_ID、NLS_COLLATION_NAME 一样，在 PL/SQL 表达式中于函数名处报 PLS-00201。
- **EXTRACT（datetime）。** DATE 的 YEAR、MONTH、DAY；TIMESTAMP 还有 HOUR、MINUTE、SECOND，SECOND 带小数部分（`6.123456789`）；INTERVAL YEAR TO MONTH 的 YEAR 和 MONTH；INTERVAL DAY TO SECOND 的 DAY、HOUR、MINUTE、SECOND。负间隔的每个字段都是负的（`EXTRACT(HOUR FROM INTERVAL '-4 5:6:7.89' DAY TO SECOND)` 是 -5）。NULL 变量得到 NULL。值没有的字段在字段处报 PLS-00656 "field 'HOUR' not available in input argument"，字面量 NULL 也一样，不带 "Statement ignored"；数字或文本在 EXTRACT 处报 PLS-00306 "wrong number or types of arguments in call to ' SYS$EXTRACT_FROM'"。不带时区的 TIMESTAMP 的 TIMEZONE_HOUR 等时区字段是 PLS-00656；带时区的类型尚未实现。
- **这里没有做的。** USER、UID 和 SYS_CONTEXT 需要数据库的会话；DBTIMEZONE、SESSIONTIMEZONE 和 TZ_OFFSET 需要时区，解释器还没有；DECODE 和 DUMP 只能用于 SQL（PLS-00204）。

<a id="plsql-binary-float"></a>
## PL/SQL：Oracle Database Free 23.26 上的 BINARY_FLOAT 和 BINARY_DOUBLE

解释器遵循 LR 23 第 3 章（“BINARY_FLOAT and BINARY_DOUBLE Data Types”，Table 3-1）、SQL Language Reference 23 第 2 章（“Floating-Point Numbers”“Numeric Precedence”）、第 6 章（浮点条件）和第 7 章（TO_BINARY_FLOAT、TO_BINARY_DOUBLE、NANVL、TO_CHAR）。值是 IEEE 754 单精度和双精度。手册没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）；用例在 crates/cobaltite-plsql/tests/cases/binary_float.toml。

- **文本形式。** 值作为 VARCHAR2（赋值、`||`、不带格式的 TO_CHAR、文本绑定变量）时有 9 位（BINARY_FLOAT）或 17 位（BINARY_DOUBLE）有效数字，去掉末尾的零但小数点后至少留一位，指数是符号加三位数字：`1.5f` 是 `1.5E+000`，`0.1d` 是 `1.0000000000000001E-001`，`0.1f` 是 `1.00000001E-001`，`2d` 是 `2.0E+000`。正负零都是 `0`；NaN 是 `Nan`，无穷是 `Inf` 和 `-Inf`。文本形式比 VARCHAR2 长时是 ORA-06502。
- **字面量和类型。** `1.5f` 和 `2d`（也可写 F 和 D）；超出类型范围或小到只能为零的字面量是 PLS-00569（`1e39f`、`1e-46f`、`1e309d`）。带长度（`BINARY_DOUBLE(10)`）是 PLS-00566。SIMPLE_FLOAT 和 SIMPLE_DOUBLE 是 NOT NULL（没有初值时 PLS-00218）。
- **常量。** Table 3-1 的十二个：`BINARY_FLOAT_MAX_NORMAL` 是 `3.40282347E+038`，`BINARY_FLOAT_MAX_SUBNORMAL` 是 `1.17549421E-038`，`BINARY_DOUBLE_MAX_SUBNORMAL` 是 `2.2250738585072009E-308`，`BINARY_DOUBLE_MIN_SUBNORMAL` 是 `4.9406564584124654E-324`。
- **算术。** IEEE 算术，不报错：`1d/0` 是 `Inf`，`0d/0` 是 `Nan`，`1e308d*10` 是 `Inf`。有一个操作数是 BINARY_DOUBLE 时结果是 BINARY_DOUBLE，否则是 BINARY_FLOAT（`1.5f + 1`），`**` 是 BINARY_DOUBLE。MOD 保留被除数的符号，`MOD(7d, 0)` 是 7。
- **比较。** 按两者中较高的类型：`0.1f = 0.1` 和 `0.1d = 0.1` 为 TRUE，`0.1f = 0.1d` 为 FALSE。NaN 大于任何值并等于自身，-0 等于 0。
- **IS NAN 和 IS INFINITE。** NUMBER 两者都不是（`1 IS NAN` 为 FALSE）。文本先转成 NUMBER（`'NaN' IS NAN` 是 ORA-06502 “character to number conversion error”）。DATE 是 PLS-00306 “wrong number or types of arguments in call to 'IS NAN'”。
- **到 NUMBER 和 PLS_INTEGER。** NUMBER 得到 17 或 9 位数字的十进制（`0.1d` 是 .10000000000000001，`0.1f` 是 .100000001），小于 1.0E-130 为零（`1e-300d`）。PLS_INTEGER 把一半取到偶数（`2.5d` 是 2，`3.5d` 是 4）。舍入前超出 PLS_INTEGER 是 ORA-01426（`2147483647.4d`）。NaN 是 ORA-06502。
- **从 NUMBER 和文本。** 取最近的值，超出范围为无穷，低于范围为零（`BINARY_FLOAT := 1e39` 是 `Inf`，`:= 1e-46` 是 0）。NUMBER 经由 BINARY_DOUBLE 转成 BINARY_FLOAT（`1.0000000596046447753906251` 是 1.0）。文本前后可以有空格，可以是任意大小写的 `NaN`、`INF` 和 `INFINITY`，无穷前可带符号。其他文本是不带细节的 ORA-06502（`'1,5'`、`'  '`）。
- **函数。** TO_BINARY_FLOAT 和 TO_BINARY_DOUBLE 接受数字、文本（带格式时像 TO_NUMBER 那样读）和 BOOLEAN（1 或 0）；DATE 是 PLS-00306。第一个参数是 NaN 时 NANVL 给出第二个参数，类型是两者中较高的（`NANVL(1, NULL)` 是 1，`NANVL(BINARY_FLOAT_NAN, '1')` 是 `1.0E+000`，不是数字的文本是 ORA-06502）。带格式的 TO_CHAR 格式化值的 NUMBER；NaN 和无穷是格式宽度加一个 `#`，TM9 是 64 个。TO_NUMBER 是值的 NUMBER。
- **数学函数。** ABS、CEIL、FLOOR、ROUND、TRUNC 和 SQRT 的结果与参数类型相同（SQL Language Reference 19 第 7 章）。
  - `SQRT(2d)` 是 `1.4142135623730951E+000`。负数的 SQRT 是 NaN，-0 的是 0；-1 与 0 之间的值的 TRUNC 也是 0。
  - ROUND 把一半舍入到偶数，而手册写的是 FLOOR(n + 0.5)：`ROUND(2.5d)` 是 `2.0E+000`，`ROUND(3.5f)` 是 `4.0E+000`。
  - NaN 和无穷的 CEIL、FLOOR、ROUND 和 TRUNC 就是其本身。SIGN 小于 0 时是 -1，0、-0 和 NaN 时是 1。
  - 指定小数位数的 ROUND 和 TRUNC 按精确的二进制值给出 NUMBER：`ROUND(2.55d, 1)` 是 2.5，而 NUMBER 2.55 的 ROUND 是 2.6；`TRUNC(2.55d, 2)` 是 2.54。NaN 是 ORA-06502；无穷或超出 NUMBER 范围的值按下面的方式拒绝。
  - 两种类型的 EXP、LN、LOG、POWER、ATAN2、SIN、COS、TAN、ASIN、ACOS、ATAN、SINH、COSH 和 TANH 返回 BINARY_DOUBLE（SQL Language Reference 19 第 7 章，EXP、LN、SIN 等："If the argument is BINARY_FLOAT, then the function returns BINARY_DOUBLE"；POWER、LOG、ATAN2："If any argument is BINARY_FLOAT or BINARY_DOUBLE"）。特殊值是 IEEE 的：`EXP(Inf)` 是 Inf、`EXP(-Inf)` 是 0，`LN(0)` 是 -Inf、`LN(-1)` 是 NaN，`ASIN(2)` 和 `ACOS(2)` 是 NaN，`ATAN(±Inf)` 是 ±pi/2，`SINH(±Inf)` 是 ±Inf，`TANH(±Inf)` 是 ±1，`POWER(0, -1)` 是 Inf，`POWER(NaN, 0)` 是 1，`LOG(0, 2)` 是 +0。两个任意符号的 0 的 ATAN2 是 0，而 IEEE 在第二个是 -0 时为 pi。其 17 位数字与 Oracle Database Free 23.26.4 相同（实测：`EXP(2d)` 是 `7.3890560989306504E+000`，`SIN(2d)` 是 `9.0929742682568171E-001`，`TANH(2d)` 是 `9.640275800758169E-001`，`LOG(10d, 1000)` 是 `2.9999999999999996E+000`）。
  - REMAINDER 取两个参数中较高的类型，除数为 0 或被除数为无穷时为 NaN：`REMAINDER(5.5d, 2.1d)` 是 `-8.0000000000000027E-001`，`REMAINDER(7f, 2)` 是 `-1.0E+000`，`REMAINDER(5d, 0)` 和 `REMAINDER(Inf, 2)` 是 NaN，`REMAINDER(5d, Inf)` 是 `5.0E+000`。余数 0 是 +0，尽管其页面说符号与 n2 相同（实测：`1 / REMAINDER(-4d, 2)` 是 Inf）。第一个参数是数值时 GREATEST 和 LEAST 取数值优先级最高的参数并以该类型返回，NaN 最高：`GREATEST(1, 2d)` 是 `2.0E+000`，`GREATEST(0.1f, 0.1d)` 是 `1.0000000149011612E-001`，`LEAST(1d, NaN)` 是 `1.0E+000`；第一个参数是文本时结果是文本（`GREATEST('1', 2d)` 是 `2.0E+000`）。不相等时 NULLIF 返回第一个参数：`NULLIF(0.1f, 0.1d)` 是 `1.00000001E-001`。
  - 两个二进制数的 BITAND 是数字（`BITAND(5d, 3d)` 是 1）；不是 32 位整数的值作为未实测拒绝。与 PLS_INTEGER 一起时是 PLS-00307。
  - 字符函数按文本接受二进制数（`LTRIM(1.5d)` 是 `1.5E+000`）。作为位置或字符数时拒绝。
- **日期。** DATE 加 BINARY_DOUBLE 加上其天数（`+ 0.1d` 是 02:24:00）。NaN 是 ORA-06502，无穷是 ORA-01841。
- **静态 SQL。** 这两种类型的变量以文本形式放在 TO_BINARY_FLOAT 或 TO_BINARY_DOUBLE 中送给语句，所以在语句中仍是其类型（`bd := 0.1d` 时 `SELECT bd + 1 INTO v FROM DUAL` 是 `1.1000000000000001E+000`）。这两种类型的列以文本形式返回，能精确还原值。NaN 的 SELECT INTO 到 NUMBER 是 ORA-03087 “unable to convert BINARY_FLOAT or BINARY_DOUBLE NaN (Not a Number) value to NUMBER”，无穷是 ORA-01426。DBMS_SQL 把 BINARY_FLOAT 描述为类型 100（4 字节），BINARY_DOUBLE 为 101（8 字节）。
- **拒绝。**
  - 无穷或 1.0E+126 以上的值放入 NUMBER：Oracle 不报错，而是给出显示为 `~` 的 NUMBER（`NUMBER := BINARY_DOUBLE_INFINITY`、`:= 1e300d`、`TO_NUMBER(BINARY_DOUBLE_INFINITY)`、`ROUND(BINARY_DOUBLE_INFINITY, 1)`）。因此这样的值的带格式 TO_CHAR 也被拒绝，尽管 Oracle 能格式化它（`TO_CHAR(1e300d, '9.9EEEE')`）。
  - 从这两种类型到文本或 BOOLEAN 的 CAST。与数字之间的 CAST 可以执行。
  - 带格式的这两种类型的 TO_NUMBER；TO_NUMBER 中的 TME 格式。
  - 其列的 BULK COLLECT，以及 SELECT INTO 以外把文本 `Nan`、`Inf`、`-Inf` 放入 NUMBER，其错误取决于列的类型。
  - 动态 SQL 的 USING 中的这两种类型。

<a id="plsql-math-functions"></a>

## PL/SQL：Oracle Database Free 23.26 上的数值和数学函数

解释器遵循 SQL Language Reference 23 第 7 章 "Single-Row Functions" 的 "Numeric Functions"：ABS、CEIL、FLOOR、MOD、REMAINDER、POWER、ROUND、SIGN、TRUNC、SQRT、EXP、LN、LOG、GREATEST、LEAST、SIN、COS、TAN、ASIN、ACOS、ATAN、ATAN2、SINH、COSH 和 TANH（以及 LR 23 第 2 章 "SQL Functions in PL/SQL Expressions"）。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/arithmetic_functions.toml、functions.toml、number.toml 和 sql_functions_more.toml。

- **精度。** 手册给出多数数值函数 38 位十进制数字，超越函数（COS、COSH、EXP、LN、LOG、SIN、SINH、SQRT、TAN 和 TANH）36 位，ACOS、ASIN、ATAN 和 ATAN2 30 位。Oracle Free 23.26.4 返回 40 位 NUMBER，最后几位是它自己的噪声（实测：`EXP(2)` 以 `...78132` 结尾，而其值为 `...781318`；`SIN(1)` 以 `...9996233` 结尾，而其值为 `...9996226`）；解释器用 220 位十进制数字计算，并向远离零的方向舍入到 NUMBER（`EXP(2)` 为 `...781318`，`SIN(1)` 为 `...9996226`）。这些数字不同的用例舍入到小数点后 30 位，或使用 40 位都一致的值（`SQRT(2)`、`SQRT(3)`、`EXP(1)`、π）。
- **NULL 和转换。** NULL 参数在所有函数中都得到 NULL，GREATEST 和 LEAST 也一样。文本参数转换为 NUMBER（`SQRT('4')` 为 2，`LOG('10', '100')` 为 2）；不是数字的文本在调用所在行报 ORA-06502 "character to number conversion error"；数值函数的 DATE 参数在函数名处报 PLS-00306（`SQRT(DATE '2020-01-01')`），BOOLEAN 也一样。
- **PL/SQL 中的定义域错误。** 在 PL/SQL 表达式中 Oracle 报 ORA-06502，而不是 SQL 的 ORA-01428：负数的 SQRT、0 或负数的 LN、底数为 1、0 或负数或值为 0 或负数的 LOG、0 的负分数次幂和负数的分数次幂的 POWER、除数为 0 的 REMAINDER（不带详细信息），以及 -1 到 1 以外的 ASIN 或 ACOS 和 ATAN2(0, 0)。ASIN、ACOS 和 ATAN2 报 ORA-06502，并带 "SYS.STANDARD" 第 309、303 和 315 行的 ORA-06512；其他函数没有包的行。未捕获时，每个都有调用所在行的 ORA-06512 和 Help 行。
- **POWER 和分数指数的 `**`。** Oracle 用 exp(e * ln(n)) 计算分数指数，不保证舍入到最近位：在 Oracle 中 `POWER(4, 0.5)` 为 1.999...99，`POWER(9, 0.5)` 为 3.000...01，`2**0.5` 以 ...7855 结尾，而 2 的平方根以 ...7857 结尾。解释器用 220 位计算 exp 和 ln 并舍入到 NUMBER（2、3、...7857），在手册的精度以内；用例舍入到小数点后 30 位。`POWER(0, 0.5)` 为 0；`POWER(10, 127)` 和 `POWER(2, 1000)` 在 PL/SQL 中是 ORA-06502（SQL 的 POWER(10,127) 是 ORA-01426）。
- **REMAINDER。** n - m*N，N 是最接近 n/m 的整数，恰好一半时取偶数：实测 `REMAINDER(5, 2)` 为 1，`REMAINDER(7, 2)` 为 -1，`REMAINDER(-5, 2)` 为 -1，`REMAINDER(5, -2)` 为 1。除数为零是 ORA-06502，不带详细信息。
- **溢出，以及 SIN 和 COS 的大参数。** 手册说结果不小于 1.0 x 10^126 是错误（ORA-01426）；Oracle Free 的 PL/SQL 在那种情况下不报错而返回损坏的 NUMBER（实测：`EXP(300)` 和 `TANH(1e100)` 大于 1e125，打印为 `~`），解释器按手册给出 ORA-01426；`EXP(300)` 用例带 `oracle = false`。Oracle 约简 1e20 的角度时位数不够（那里的 SIN(1e20) 是 `-0.6452512852657808442748...`，而真正的是 `-0.6452512852657808442058...`），SIN(1e40) 返回 sin(1)；解释器用 220 位的 π 约简，SIN(1e20) 和 SIN(1e40) 的用例带 `oracle = false`。LN 在接近 1 时也会失去相对精度（实测：那里的 LN(1 - 1e-38) 是 -1.5267...e-38，而应为 -1e-38），其用例也带 `oracle = false`。
- **ROUND、TRUNC 以及已经测过的函数。** 数值的 ROUND 和 TRUNC 按 functions.toml 的用例；日期的 ROUND 和 TRUNC 仍见日期函数一节。GREATEST 和 LEAST 取第一个参数的类型：实测 `LEAST('10', 9)` 按文本是 `'10'`，而 `LEAST(2, '10')` 按数值是 2。

<a id="plsql-date-functions"></a>

## PL/SQL：Oracle Database Free 23.26 上的日期函数

对 ADD_MONTHS、LAST_DAY、MONTHS_BETWEEN、NEXT_DAY 以及 ROUND 和 TRUNC 的日期函数（SQL Language Reference 23 第 7 章和表 7-19 "ROUND and TRUNC Date Functions"），解释器按第 7 章实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20 和 2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/date_functions.toml。

- **参数和结果。**
  - 日期参数是 DATE、TIMESTAMP，或按默认格式能读出的文本；数值是 NUMBER 或文本（实测：`ADD_MONTHS(1, 1)`、`ADD_MONTHS(DATE '2020-01-01', DATE '2020-01-01')`、`ADD_MONTHS(DATE '2020-01-01', INTERVAL '1' DAY)`、`LAST_DAY(1)`、`MONTHS_BETWEEN(DATE '2020-01-01', 1)` 和 `NEXT_DAY(1, 'MON')` 在函数名处报 PLS-00306，并报 "Statement ignored"），其余参数不能是 BOOLEAN。给 NEXT_DAY 的星期或 ROUND 的格式传 DATE 能通过编译，在运行时才转换为文本：`NEXT_DAY(DATE '2020-01-01', DATE '2020-01-01')` 是 ORA-01846，`ROUND(date, date)` 是 ORA-01821（与其他格式一起在下面拒绝）。
  - ADD_MONTHS、LAST_DAY、NEXT_DAY 以及 TIMESTAMP 的 ROUND 和 TRUNC 都返回 DATE：秒的小数部分被丢掉（`ADD_MONTHS(TIMESTAMP '2020-01-31 01:02:03.5', 1)` 是 2020-02-29 01:02:03），ROUND 和 TRUNC 也不计它（`ROUND(TIMESTAMP '2020-01-01 11:59:59.6', 'DD')` 是 2020-01-01 00:00:00，格式为 'MI' 时是该分钟）。
  - 参数为 NULL 时结果为 NULL；ROUND 和 TRUNC 的格式为 NULL 或空串时是 ORA-01899（见下）。
- **ADD_MONTHS。** 月数向零截断（1.9 是 1，-1.9 是 -1）。日期是当月最后一天，或目标月没有这一天时，取目标月的最后一天（`ADD_MONTHS(DATE '2020-01-31', 1)` 是 2020-02-29，`ADD_MONTHS(DATE '2020-02-29', 1)` 是 2020-03-31，`ADD_MONTHS(DATE '2020-04-30', -2)` 是 2020-02-29）；其他日期保持日号（`ADD_MONTHS(DATE '2020-02-28', 1)` 是 2020-03-28）。时间保留，`ADD_MONTHS(DATE '1582-10-15', -1)` 是 1582-09-15。
- **LAST_DAY** 返回当月最后一天，时间保留；`LAST_DAY(DATE '1582-10-01')` 是 1582-10-31。
- **MONTHS_BETWEEN。** 两个日期的日号相同，或都是当月最后一天时，返回整月数（`2020-03-15` 和 `2020-01-15` 是 2；`2020-03-31` 和 `2020-02-29` 是 1）；否则为整月数加上按 31 天一个月计算的余下天数，计入时间（`2020-03-15` 和 `2020-02-01` 是 1.4516129032258064516129032258064516129；2020-03-15 12:00:00 和 2020-01-15 是 2）。数字的位数与 Oracle 相同，符号取第一个日期减第二个日期。
- **NEXT_DAY。** 日期之后第一个是指定星期的日子；同一天则是一周之后（2020-01-31 是星期五，用 'fri' 得 2020-02-07）。名字按默认的 NLS_DATE_LANGUAGE AMERICAN；不分大小写，前三个字母足够，后面的不读：'fri'、'Friday '、'FRIDAYX'、'FRIX' 和 'THURSDAYS' 都接受，末尾带空格的 CHAR 值也接受。两个字母或数值是 ORA-01846。时间保留。
- **日期的 ROUND 和 TRUNC。** 格式不分大小写；没有格式时是 DD。格式是 SQL Language Reference 23 表 7-19 中的：CC 和 SCC；SYYYY、YYYY、YEAR、SYEAR、YYY、YY 和 Y；IYYY、IYY、IY 和 I；Q；MONTH、MON、MM 和 RM；WW；IW；W；DDD、DD 和 J；DAY、DY 和 D；HH、HH12 和 HH24；MI。NULL 或 '' 是 ORA-01899（bad precision specifier），格式末尾带空格是 ORA-01898（too many precision specifiers in date format model），例如 CHAR(4) 的 'MM' 带一个空格。其他文本予以拒绝，因为页面没有说明 Oracle 会怎么处理：实测 ' MM' 是 ORA-01899，'XX'（以及以 DATE 作格式）是 ORA-01821，'MMDD' 是 ORA-01898。
  - ROUND 到达一半时向上舍入：DD 是正午，HH 是半小时，MI 是半分钟；MM 是 16 日；Q 是其第二个月的 16 日及其第三个月的第一天起；年是 7 月 1 日；世纪是其第 51 年，世纪从第 1 年起算（2051-01-01 是 2101-01-01，2050-12-31 是 2001-01-01）。
  - 星期在三天半之后向上舍入，计入时间（2021-01-07 12:00:00 对 IW 是 2021-01-11，11:59:59 是 2021-01-04；2021-08-18 12:00:00 对 D 是 2021-08-22）。WW 从 1 月 1 日算起，IW 从星期一起，W 从当月第一天起，DAY、DY 和 D 从星期日起（默认的 NLS_TERRITORY AMERICAN）。TRUNC 到该单位的第一天。
  - 对 IYYY、IYY、IY 和 I，ROUND 从该年的 7 月起取下一年的 ISO 年，否则取日期所在的 ISO 年（`ROUND(DATE '2021-01-01', 'IYYY')` 是 2019-12-30，`ROUND(DATE '2020-12-31', 'IYYY')` 是 2021-01-04，`ROUND(DATE '2027-01-02', 'IYYY')` 是 2025-12-29，`ROUND(DATE '2015-06-30', 'IY')` 是 2014-12-29）。
  - 1583 年以前（儒略历）的日期，以及 9999 年以后或公元 1 年以前的结果予以拒绝：实测 `TRUNC(DATE '0001-01-01', 'IW')` 是 0001-12-27，而 `ADD_MONTHS(DATE '9999-12-01', 1)` 和 `ROUND(DATE '9999-12-31', 'YYYY')` 得到的日期 Oracle 在 TO_CHAR 时才报 ORA-01801，之前不报错。
  - 年被年末截短的周（WW）或月被月末截短的周（W）中的日期作 ROUND 予以拒绝，因为 Oracle Database Free 23.26 每次调用给出的结果不同：实测在同一个块里，`ROUND(DATE '2020-12-31', 'WW')` 一次是 2020-12-30，一次是 2021-01-01，`ROUND(TO_DATE('2021-01-31 23:00:00', 'YYYY-MM-DD HH24:MI:SS'), 'W')` 一次是 2021-01-29，一次是 2021-02-01。TRUNC 和完整周中的 ROUND 每次都相同。

<a id="plsql-subprograms"></a>

## PL/SQL：Oracle Database Free 23.26 上的局部子程序

对块 DECLARE 段中的 PROCEDURE 和 FUNCTION，解释器按 PL/SQL Language Reference 23 第 8 章（Subprograms、Subprogram Declaration、Forward Declaration、Subprogram Parameters、Overloading Subprogram Names、RETURN Statement）实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/subprograms.toml。

- **声明段。** 变量、类型、异常和 pragma 等项写在子程序之前；子程序之后再写变量、类型或异常是 PLS-00103，期望的是 "begin function pragma procedure"（实测）。
- **参数。**
  - 作为调用方变量的 IN 参数就是该变量：子程序通过 IN 参数能看到外部变量的改动（`q(y IN NUMBER)` 里的 `v := 5` 使 `y` 为 5）。OUT 和 IN OUT 是副本：IN OUT 参数的改动在返回后才在调用方可见，调用期间不可见；OUT 参数起初是 NULL，可以读。
  - OUT 或 IN OUT 参数的实参必须不是常量的变量：字面量、表达式、常量或 IN 参数在实参处报 PLS-00363，文本与 Oracle 显示的一致（'1'、'+(1, 2)'、'C'、'Y'）。括号中的变量也是表达式。
  - PLS-00363 的文本，按形式（每种都在 `crates/cobaltite-plsql/tests/cases/out_arguments.toml` 中，AL32UTF8 和 JA16SJIS 相同）：
    - 运算符和函数：`-N` 是 '-(N)'，`N <> 1` 是 '!=(N, 1)'，`NOT B` 是 'NOT(B)'，`F(1)` 是 'F(1)'，无参数的函数 `G` 是 'G()'，`T.COUNT` 是 'COUNT(T)'，`N IS NULL` 是 'IS NULL(N)'，`V NOT LIKE 'a%'` 是 'NOT_LIKE(V, a%)'。括号会显示：`(N)` 是 '(N)'。
    - AND、OR、BETWEEN、IN、COALESCE 和 NULLIF 是 '<expression>'；CASE 是 'CASE expression'；CAST 是类型的名字；NULL 是带一个空格的 ' NULL'，`''` 是 '<null>'。
    - 字面量和日期时间：'SYS_LITERALTODATE(2020-01-02)'、'SYS_LITERALTOTIMESTAMP(...)'、'SYS_LITERALTOTZTIMESTAMP(...)'、'SYS_LITERALTODSINTERVAL(1, DAY)'、'SYS_LITERALTOYMINTERVAL(1-2, YEAR TO MONTH)'、'SYS_AT_TIME_ZONE(TS, SYS_LOCAL)'、' SYS$EXTRACT_FROM(D, YEAR)'。
    - 属性：`SQL%ROWCOUNT` 是 '%ROWCOUNT'，`C%FOUND` 是 'C%FOUND'，另有 '%BULK_ROWCOUNT'、'COUNT(%BULK_EXCEPTIONS)'、'%BULK_EXCEPTIONS.ERROR_CODE'。
    - 位置是实参的开头；比较则在运算符处，不带括号的方法或函数在最后一个名字处。
  - OUT 和 IN OUT 不能有默认值：在参数处报 PLS-00230，不报 Statement ignored。
  - 参数个数或类型不对在调用处报 PLS-00306；同一个参数给了两次（两次按名字，或先按位置再按名字）在调用处报 PLS-00703；命名参数之后的位置参数在实参处报 PLS-00312；不是参数的命名参数报 PLS-00306。把函数当语句调用在调用处报 PLS-00221，把过程当值用在名字处报 PLS-00222。没有参数、或参数都有默认值的函数不用括号就是它的值；有必填参数的函数不用括号是 PLS-00306（实测）。
  - 默认值表达式在调用没有给实参时求值。
- **返回。** 函数里的 `RETURN;` 在 RETURN 处报 PLS-00503，不报 Statement ignored；过程或匿名块里带值的 `RETURN` 在 RETURN 处报 PLS-00372 并报 Statement ignored；匿名块里的 `RETURN;` 结束匿名块（实测）。类型不符的值在值处报 PLS-00382（实测：返回 NUMBER 的函数里 RETURN TRUE）；不能转换的值在 RETURN 行报 ORA-06502 "character to number conversion error"（实测：RETURN 'abc'）。
- **名字与声明。**
  - 前向声明按签名与它的体配对；没有体的前向声明在名字处报 PLS-00328，不报 Statement ignored。同一块里同名第二次声明在第二个声明处报 PLS-00305，并报 "PL/SQL: Item ignored"，给出第一次的行号。
  - 同一声明段中后面声明的子程序对前面的子程序不可见：调用它是 PLS-00313（"'Q' not declared in this scope"）；调用哪里都没有声明的名字是 PLS-00201（"identifier 'Q' must be declared"），匿名块和过程里都一样。
  - END 后的名字必须是子程序的名字：在其处报 PLS-00113（"END identifier 'Q' must match 'P' at line 2, column 13"）。
  - 重载见下下节 "PL/SQL：Oracle Database Free 23.26 上的重载子程序"。
- **错误。**
  - 子程序中无人处理的错误逐层加上每次调用的 ORA-06512 行：抛出处、调用方的调用处，依此类推（实测：第 4、8、11 行）。子程序处理程序里的 `RAISE;` 与块中一样，把它自己的行加在其他行之前。
  - 没有 RETURN 而结束的函数是 ORA-06503 "PL/SQL: function returned without value"，行号先是它最后一条语句的行，再是调用的行（实测）。
- **尚未实现，予以拒绝：** NOCOPY 参数、作为记录或集合一部分的 OUT 或 IN OUT 实参，以及除 IS 或 AS 带体以外的子程序声明形式（DETERMINISTIC、LANGUAGE、EXTERNAL 等）。

<a id="plsql-stored"></a>

## PL/SQL：Oracle Database Free 23.26 上的存储子程序和包

对 Pro*COBOL 嵌入的存储 PROCEDURE、FUNCTION 和 PACKAGE（Pro*COBOL Programmer's Guide 23, 6-16 "Creating Stored Subprograms"），解释器按 PL/SQL Language Reference 23 第 15 章（"CREATE PROCEDURE Statement"、"CREATE FUNCTION Statement"、"CREATE PACKAGE Statement"、"CREATE PACKAGE BODY Statement"）、第 8 章（子程序）和第 7 章（"Static SQL"，其体内的 SQL 语句）实现，把它们保存在创建它们的连接的会话里。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。测试是 crates/cobaltite-plsql 的 tests/sessions.rs 和 Pro*COBOL 程序 apps/cobaltite-cli/tests/oracle/stored.cbl、storedsql.cbl，后者在 Oracle Database 上、用答案时以及旁边带解释器时都运行，结果逐字节相同。

- **保存什么。** `plsql = "interpreter"` 时，无论有没有 connect，CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PROCEDURE、FUNCTION、PACKAGE 和 PACKAGE BODY 都交给解释器；DROP PROCEDURE、FUNCTION 和 PACKAGE [BODY] 删除它们；SQL 的 CALL 运行存储过程或函数（CALL ... INTO 的目标得到函数的值）。
- **错误。**
  - 没有 OR REPLACE 创建已存在的名字是 ORA-00955 "name is already used by an existing object"。
  - 删除不存在的对象是 ORA-04043 "Object NAME does not exist."（带句点）。对没有体的包执行 DROP PACKAGE BODY 也一样。
  - CALL 不存在的子程序是 ORA-06576 "not a valid function or procedure name"。
  - 没有说明的 CREATE PACKAGE BODY 予以拒绝：Oracle 编译它时报错（PLS-00304 和 PLS-00201），并留下无效的体。
- **包。**
  - 在说明中声明的变量是会话中的包变量，块用 `package.name` 看到它们，并且它们在各块之间保持值；包体的子程序按名字看到它们，以及包的类型、异常和子程序。
  - CREATE PACKAGE BODY 按说明和体合在一起的声明编译体中的每个子程序；说明中没有体的子程序与前向声明一样报 PLS-00328。
- **SQL 语句。** 存储子程序和包体按块相同的路径运行静态 SQL（SELECT INTO、INSERT、UPDATE、DELETE、MERGE、COMMIT、ROLLBACK、SAVEPOINT）：有连接时由数据库解析和执行，没有时由输入描述的答案执行。CREATE 在其源文本自己的作用域里把每条语句解析一次，每次调用都运行这一解析结果。语句中的 PL/SQL 名字（参数、局部变量、包体的包变量）是它的绑定变量，在答案的 `with` 中也按名字匹配；SELECT INTO 的目标可以是包变量，包成员的 SQL 读写它们。包的类型、异常和变量属于其子程序的作用域，在它们的 PL/SQL、处理程序和 SQL 中都可见。声明或参数中不带长度的 VARCHAR2 或 CHAR 按 32767 字节和 1 处理（实测：DECLARE X VARCHAR2; 和参数 P_NAME IN VARCHAR2 在 Oracle Database Free 23.26.4 上能编译）。
- **尚未实现，予以拒绝：** NOCOPY 参数、AUTHID 和除 OR REPLACE、EDITIONABLE 以外的 CREATE 子句、没有说明的包体、块所在会话以外的模式和类型，以及块的静态 SQL 所拒绝的内容（它接受的类型以外的列和变量，以及 RETURNING INTO 的 BULK COLLECT）。

<a id="plsql-overloads"></a>

## PL/SQL：Oracle Database Free 23.26 上的重载子程序

对块内、包的说明与体中、以及会话的存储子程序中同名的多个 PROCEDURE 和 FUNCTION，解释器按 PL/SQL Language Reference 23 第 8 章（"Overloading Subprogram Names"、"Overload Errors"）、第 9 章（"Static Subprogram References"）和第 15 章（"CREATE PACKAGE Statement"、"CREATE PACKAGE BODY Statement"）实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/overloads.toml，也在 Oracle 上运行；tests/sessions.rs 和 Pro*COBOL 程序 apps/cobaltite-cli/tests/oracle/overload.cbl 检查包和存储的重载，后者在 Oracle Database 上以及旁边带解释器时都运行。

- **什么是重载，什么是重复。**
  - 同名的两个声明在参数个数、类型或模式不同，或一个 FUNCTION 和一个 PROCEDURE 有同一参数列表，或两个 FUNCTION 只在返回类型上不同时，是不同的重载。这些都能编译（实测）。
  - 种类、返回类型、参数类型和模式都相同的两个声明是重复：在第二个处报 PLS-00305 "previous use of 'P' (at line N) conflicts with this use"。在块或包体中随后报 "PL/SQL: Item ignored"；在包的说明中编译结束（"PL/SQL: Compilation unit analysis terminated"，第 0 行第 0 列）。
  - 只在模式（IN、OUT、IN OUT）或只在返回类型上不同的重载能编译，但每次调用都有歧义：PLS-00307（实测了 IN 与 OUT、OUT 与 IN OUT 用变量和字面量，以及返回 NUMBER 和 VARCHAR2 的函数）。
- **调用如何选择。**
  - 语句中只考虑 PROCEDURE，表达式中只考虑 FUNCTION；两者有同一参数列表时，`P(1);` 运行过程，`x := P(1);` 运行函数（实测）。
  - 每个重载必须能按位置或按名字（`name => value`）接受实参，省略的参数有默认值。使用默认值的候选与不使用默认值的候选同样竞争：`P(X NUMBER)` 和 `P(X NUMBER, Y NUMBER := 2)` 都匹配 `P(1)`，是 PLS-00307。
  - 数值类型的选择依照手册，其余依照实测。
    - 手册（PL/SQL Language Reference 19，第 8 章）：重载按参数的 "data type family" 区分（"Overloaded Subprograms"）；数值参数按 "in this order: PLS_INTEGER (or BINARY_INTEGER, an identical data type), NUMBER, BINARY_FLOAT, BINARY_DOUBLE" 的顺序匹配（"Formal Parameters that Differ Only in Numeric Data Type"）；"If there is more than one match, then compile-time error PLS-00307 occurs"（"Subprogram Overload Errors"）。
    - 实测范围：十九种类型各一个参数、其中每两种类型的两个重载、数值类型以及九种类型的三个和四个重载；六种类型以及四种数值类型的两个参数；有两个参数的三个重载（crates/cobaltite-plsql/tests/measured，测试 tests/overloads.rs）。
    - 族：数字（PLS_INTEGER、NUMBER、BINARY_FLOAT、BINARY_DOUBLE）为一族；文本（包括 NVARCHAR2）与 RAW、ROWID 为一族；CLOB 与 NCLOB 为一族；DATE、TIMESTAMP、TIMESTAMP WITH TIME ZONE、TIMESTAMP WITH LOCAL TIME ZONE、INTERVAL DAY TO SECOND、INTERVAL YEAR TO MONTH、BLOB 和 BOOLEAN 各自为一族。
    - 不需要把实参转换到另一族的重载优先。因此文本选 RAW，而不是 NUMBER。
    - 剩下的重载如果有参数不同，而且不只是数值类型之差，则在调用处报 PLS-00307 "too many declarations of 'P' match this call"，并报 "PL/SQL: Statement ignored"。重载为 RAW 和 VARCHAR2 时，RAW 或文本就是这样。
    - 否则由数字决定：先选自己的类型，其次选上述顺序中在其后且最近的，最后选在其前且最近的。文本当作 NUMBER；字面量 `1f` 和 `1d` 是 BINARY_FLOAT 和 BINARY_DOUBLE。
    - 有多个数值参数时，先留下“实参转到其自身类型之前的类型”次数最少的重载，再从中选对每个实参都不比其他重载差的那一个。没有这样的重载，或有两个相同，则是 PLS-00307。
    - 三个及以上的重载遵循同一规则。
    - 可转换到另一族的：数字、日期时间、间隔和 CLOB 与文本互相转换；日期时间之间互相转换；RAW 与 BLOB 互相转换。其他都不转换，RAW 与 ROWID 之间也不转换：PLS-00306 "wrong number or types of arguments in call to 'P'"。
    - 这十九种以外的类型未实测：记录和集合只能传给同一类型的参数，游标变量只能传给游标变量参数。
  - 实测的例子：
    - `NUMBER` 和 `VARCHAR2`：`1` 选 NUMBER，`'a'` 选 VARCHAR2，DATE 选 VARCHAR2，NULL 是 PLS-00307。
    - `PLS_INTEGER`（和 `BINARY_INTEGER`）与 `NUMBER`：`1` 选 PLS_INTEGER，`1.5` 选 NUMBER，`'1'` 选 NUMBER；PLS_INTEGER 与 INTEGER 用 `1` 选 PLS_INTEGER。
    - 对重载而言 `INTEGER` 和 `NUMBER` 是同一类型：`1`、`1.5`、NUMBER 变量和 INTEGER 变量都是 PLS-00307（实测）。
    - `CHAR` 和 `VARCHAR2` 是同一类型：两者重载时 CHAR 或 VARCHAR2 变量、字面量、数值或 NULL 都是 PLS-00307。
    - `DATE` 和 `TIMESTAMP`：DATE 字面量选 DATE，TIMESTAMP 字面量选 TIMESTAMP，文本 `'2020-01-01'` 是 PLS-00307；NUMBER 和 DATE 重载时文本也是 PLS-00307。
    - BOOLEAN 不匹配 NUMBER 和 VARCHAR2：PLS-00306。
  - 集合的元素、记录的字段和函数的值与变量一样，类型就是其声明的类型（实测）。
  - CASE 的类型是其结果的类型，NULL 不计（PL/SQL Language Reference 19，第 2 章，"CASE Expressions"；实测）。结果为不同数值类型时，取上述顺序中较后的；数值与文本是 NUMBER，DATE 与文本是 DATE。两个结果是数值和 DATE 时报 PLS-00616 "type mismatch found at '1' among result expressions in a CASE expression"。
  - NULL 作为实参同样适合每个参数，因此由其他实参决定：有 `P(X NUMBER, Y NUMBER)` 和 `P(X VARCHAR2, Y PLS_INTEGER)` 时，`P(NULL, 1)` 执行第二个。剩下不止一个时是 PLS-00307（两个参数的每一对都已实测，tests/measured/overloads-null.txt）。
  - 两个数的运算取两者中靠后的类型，文本按 NUMBER 处理。PLS_INTEGER 的 `/`、`**` 和 MOD 得到 NUMBER，含 BINARY_FLOAT 的 `**` 得到 BINARY_DOUBLE。
  - STANDARD 的函数，依据对 1458 个表达式的实测（tests/measured/overloads-functions.txt；I 表示 PLS_INTEGER，N 表示 NUMBER）：

    | 函数 | 类型 |
    |---|---|
    | 一个参数的 ABS、ROUND、TRUNC，以及 NULLIF | 第一个参数的类型 |
    | 两个参数的 ROUND 和 TRUNC | 参数为 I 时是 I，否则是 N |
    | SIGN、INSTR、LENGTH、LENGTHC、LENGTH2、LENGTH4，对文本的 REGEXP_COUNT 和 REGEXP_INSTR，NLS_CHARSET_ID、NLS_CHARSET_DECL_LEN、SQLCODE、UID，集合的方法 | I |
    | LENGTHB、ASCII、MONTHS_BETWEEN、TO_NUMBER、EXTRACT、SQL%ROWCOUNT，DBMS_LOB 的函数，两个 DATE 的差 | N |
    | CEIL、FLOOR、SQRT | 参数为 BINARY_FLOAT 或 BINARY_DOUBLE 时同参数，否则是 N |
    | EXP、LN、LOG、POWER、SIN、COS、TAN、ASIN、ACOS、ATAN、ATAN2、SINH、COSH、TANH | 有二进制数参数时是 BINARY_DOUBLE，否则是 N |
    | MOD、REMAINDER、NANVL | 参数中靠后的类型，至少是 N |
    | NVL、GREATEST、LEAST、COALESCE | 参数中靠后的类型；NVL、GREATEST、LEAST 的第一个参数是文本时结果是文本 |
    | BITAND | 两个 I 时是 I，否则是 N；PLS_INTEGER 与二进制数时，调用本身是 PLS-00307 |
  - CHAR 或 NCHAR 的参数和函数值自身没有长度（PL/SQL Language Reference 19，第 13 章，"Formal Parameter Declaration"；第 8 章，"Formal Parameters of Constrained Subtypes"）：IN 和 RETURN 取值的长度，OUT 和 IN OUT 取实参的长度（依据手册，并已实测）。IN 的实参是 VARCHAR2 而参数是 CHAR，或者相反时，会转换，因此参数按自己的类型比较。OUT 和 IN OUT 的实参为其他类型时，见[查找记录](#plsql-char-parameters)。
  - 只有一个子程序的名称不是重载：只由参数的个数和名称选择它，每个参数像赋值一样转换。把 RAW 或 ROWID 传给 NUMBER、DATE 或彼此，或把数值、日期传给它们，都是 PLS-00306；OUT 和 IN OUT 参数按两个方向检查（实测）。
  - 命名参数按每个重载的参数名匹配：`P(A NUMBER, B VARCHAR2)` 与 `P(A VARCHAR2, B NUMBER)` 时，`P(A => 1, B => 'x')` 和 `P(B => 'x', A => 1)` 都选第一个；`P(A NUMBER := 1, B NUMBER := 2)` 与 `P(A NUMBER, B VARCHAR2)` 时，`P(A => 1, B => 2)` 选第一个，`P(B => 'x', A => 1)` 选第二个。参数都有默认值的重载使 `P;` 为 PLS-00307，而 `P(2)` 和 `P('b')` 分别选 NUMBER 和 VARCHAR2。
  - 参数模式不参与选择：只在模式上不同的重载每次调用都是 PLS-00307；被选中的重载的 OUT 参数给字面量时，在实参处报 PLS-00363，与单个子程序一样。
- **包。**
  - 说明声明重载，体按签名定义每个重载；说明中的重载没有体时，在说明的声明处报 PLS-00323 "subprogram or cursor 'P' is declared in a package specification and must be defined in the package body"（SQL*Plus 作为警告显示，USER_ERRORS 在说明的名字处；通过 EXECUTE IMMEDIATE 动态 CREATE OR REPLACE PACKAGE BODY 抛出 ORA-24344 "A compilation error occurred while creating an object."）。
  - 只在体中声明的子程序是私有的：体及其子程序可以调用，外部调用在包中的名字处报 PLS-00302 "component 'HIDDEN' must be declared"。
- **会话的存储子程序。** Oracle Database 对一个名字只保留一个独立子程序：换参数列表的第二次 CREATE 用 OR REPLACE 会替换它（USER_OBJECTS 中只有一个对象），没有 OR REPLACE 是 ORA-00955 "name is already used by an existing object"。解释器在会话中保留不同签名的重载（CREATE OR REPLACE 添加新签名的重载，替换同签名的重载）；没有 OR REPLACE 时已存在的名字与 Oracle Database 一样是 ORA-00955。选择规则同上。
- **尚未实现，予以拒绝：** 重载名称的实参类型未实测：结果为 BOOLEAN 和数值的 CASE，以及在 PLS_INTEGER 与 NUMBER 之间选择时，参数中有 NULL 的 NVL、GREATEST 等（`P(NVL(NULL, 5))`）；实参为其他类型的 CHAR 或 NCHAR 的 OUT 或 IN OUT 参数，因为没有手册说明其长度；这里未列出的重载其他部分、NOCOPY、AUTHID、没有说明的包体，以及子程序的其他拒绝项。

## PL/SQL：Oracle Database Free 23.26 上的异常

解释器遵循 PL/SQL Language Reference 23 第 12 章，以及第 14 章的 Exception Declaration、Exception Handler、EXCEPTION_INIT Pragma、RAISE Statement、SQLCODE Function、SQLERRM Function 各页。手册没写的，在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/exceptions.toml。

- **Oracle 与手册不同之处。** 解释器按手册做，对应用例标 `oracle = false`。
  - 最外层块的声明引发的异常：Example 12-16 写的是不被处理，"ORA-06512: at line 2"；Oracle 却运行了同一块的处理器（就用该示例实测）。嵌套块中的则如手册所写，交给外层块。
  - RAISE_APPLICATION_ERROR 第三个参数为 NULL：手册写除 TRUE 外都替换错误栈；Oracle 保留了错误栈，同 TRUE。
  - EXCEPTION_INIT 用 -1000000：手册只允许大于 -1000000 的码，Oracle 接受了。没有页面说明其效果，解释器拒绝。
- **错误栈。**
  - ORA-06512 的行号是引发异常的语句开始的行：赋值语句第二行出的错，报在赋值语句所在行。
  - 异常经过不处理它的块时只带这一行。
  - `RAISE;` 把自己的行加在前面：`ORA-06512: at line 8`，然后 `at line 5`。
  - 在处理器中引发的异常排在前，被处理的异常连同它的行跟在后。处理器内块中的异常、对正在处理的 ZERO_DIVIDE 执行 `RAISE ZERO_DIVIDE` 都是这样。
  - RAISE_APPLICATION_ERROR 带 TRUE 时保留下面的栈，不带（或 FALSE）时替换。
  - 错误 -20000 到 -20999 没有 `Help:` 行。
- **SQLCODE 和 SQLERRM。**
  - 处理器外是 0 和 `ORA-0000: normal, successful completion`，处理器结束后也是。
  - 取正在运行的最内层处理器的异常；内层块的处理器结束后回到外层的。
  - 没有 EXCEPTION_INIT 的用户定义异常是 1 和 `User-Defined Exception`；未处理时是 ORA-06510。
  - SQLERRM 最多 512 字节，保留错误的细节（`... value or conversion error: number precision too large`）。
  - SQLERRM(n) 接受数字或文本并四舍五入（-1475.7 是 ORA-01476）；SQLERRM(NULL) 是 NULL；-20000 到 -20999 给出 `ORA-n: `。
  - 预定义异常的 SQLERRM(-code) 文本即 Table 12-3 各码，实测所得；DUP_VAL_ON_INDEX、INVALID_NUMBER、TOO_MANY_ROWS 的插入值为空。
- **编译错误及其报告位置。**
  - 处理器外的 `RAISE;` 是 PLS-00367；RAISE 变量是 PLS-00485，RAISE 未声明的名字是 PLS-00201，都在名字处。
  - 处理器中：OTHERS 与其他异常并列是 PLS-00369，OTHERS 不在最后是 PLS-00370，一个异常出现在两个处理器是 PLS-00483，都报在 WHEN 处。未声明的名字是 PLS-00201，报在名字处；变量是 PLS-00485，报在变量声明处。同一处理器中同一异常出现两次不是错误。
  - 这些处理器错误中的第一个，在最外层块中结束编译；在作为语句的块中，是块处的 "Statement ignored"，编译继续。
  - EXCEPTION_INIT：对其后才声明的异常是 PLS-00109，报在名字处；对变量是 PLS-00704，报在变量声明处并结束编译；对 -1403、0 或 100 以外的正数是 PLS-00701，报在异常声明处。
  - 带参数的 SQLCODE、带两个参数或 BOOLEAN 参数的 SQLERRM 是 PLS-00306，报在名字处；`SQLCODE := 1` 是 PLS-00321；异常作为赋值的值是 PLS-00382。
  - 从处理器 GOTO 到本块主体、从主体 GOTO 进处理器是 PLS-00375；从处理器 GOTO 到外层块的标签是允许的（手册如此写）。
- **因 Oracle 的行为没有页面解释而拒绝：**
  - 在处理器内的处理器中引发的异常：Oracle 只给出 ORA-01422，插入值不同，也没有行号。
  - 由 RAISE 引发且未被处理的 DUP_VAL_ON_INDEX、INVALID_NUMBER、TOO_MANY_ROWS：Oracle 给出 `... number of rows (1)`，没有行号。
  - 不是 Oracle 错误的码的 SQLERRM（` 99999: non-ORACLE exception `）、超过 2048 字节的 RAISE_APPLICATION_ERROR 消息、赋值的值以外的表达式中的异常。
- **23 版的文本** 与 26 版相同：26ai 的 Error Help 页面（reference/oracle/database-error-help）列出 26ai、21c 和 19c，没有 23ai 的。

<a id="plsql-char-parameters"></a>
## PL/SQL：OUT 或 IN OUT 的 CHAR 参数的长度

实参不是 CHAR（例如 VARCHAR2）时，没有手册说明 `OUT CHAR` 或 `IN OUT CHAR` 参数的长度：值是否补空格、补到多长。因此解释器默认拒绝这样的调用，这是点 `UPL001`（[手册未规定的行为](../unspecified-behaviour.md#plsql-解释器的点)）。实参是 CHAR 时，取实参的长度。

- **实测**，Oracle Database Free 23.26.4，AL32UTF8 和 JA16SJIS 的数据库结果相同：取实参的长度；IN OUT 也一样，传入的值同样补空格。

  | 实参 | `OUT CHAR` 的长度 |
  |---|---|
  | CHAR(5) | 5 |
  | VARCHAR2(10) | 10 字节 |
  | VARCHAR2(10 CHAR) | 10 个字符 |
  | VARCHAR2(32767) | 32767 字节 |
  | NVARCHAR2(7)、NCHAR(5) | 7 个和 5 个字符 |
  | 绑定变量 | 绑定在数据库字符集中的大小 |

  `OUT NCHAR` 对 VARCHAR2(10)、NVARCHAR2(7) 和 CHAR(5) 也同样取其长度。
- **各种文本**，在同样的数据库上实测：VARCHAR2 或 NVARCHAR2 的 `OUT` 或 `IN OUT` 参数也取实参的长度。这里不补空格，因此解释器默认就这样做。
  - 更长的值在子程序内赋值时报 ORA-06502 "character string buffer too small"，子程序的异常处理可以捕获它。
  - 实参本身是这样的参数时，传下去的是它自己的实参的长度，存储子程序之间也一样。

- **手册的说法。**
  - 参数的数据类型 "cannot include a constraint"（PL/SQL Language Reference 19，第 13 章，"Formal Parameter Declaration"）；实参不继承 VARCHAR2 子类型的长度（第 8 章，"Formal Parameters of Constrained Subtypes"，Example 8-10）。两处都没有提到 CHAR。
  - "In PL/SQL, there is no standard way to indicate the length of a raw or string parameter"（PL/SQL User's Guide 8.0.5，10-14，关于外部过程）。
- **查过的手册**，查形参、CHAR 和 OUT 的长度、大小或补空格：PL/SQL User's Guide 2.3、8.0.5、8.1.5、8.1.6、9.0、9.2、10.1 和 10.2；PL/SQL Language Reference 11.1 至 26；Pro\*COBOL Programmer's Guide 10.2 和 19c；Pro\*C 19c（嵌入式 PL/SQL）；OCI 19c；JDBC 19c 和 23ai；DBMS_SQL 19c（COLUMN_VALUE_CHAR 和 VARIABLE_VALUE_CHAR 有 `OUT CHAR`，没有说长度）；Database Error Messages 10.2、19 和 21。
- **网络**：用 Bing 和 Yahoo! JAPAN 查了英文、日文和中文共五个查询，例如 "PL/SQL OUT CHAR parameter length VARCHAR2 argument blank padded"；Google 查了一个；DuckDuckGo 没有给出结果页。
  - 打开过：Stack Overflow 9957597、39612014 和 48989507，Ask TOM 1542606219593，JDBC 12.1 的 README（`OUT CHAR` 与 `%TYPE` 的缺陷），9.2 的 "CHAR versus VARCHAR2 Semantics"。都没有说明。

<a id="plsql-versions"></a>

## PL/SQL：19、21、23 和 26 版

解释器用于 Oracle Database 19、21、23 和 26（`kind = "oracle:V"`）。其他版本拒绝：Error Help 页面只有 26ai、21c 和 19c 三个标签，20c 和 19 之前版本的文本未知。19 和 21 的文本没有在 Oracle Database 19 或 21 上实测；它们取自 Error Help 页面的 19c 和 21c 标签（docs.oracle.com/en/error-help/db/<error>/，2026-12-21 获取）以及 Database Error Messages 19 和 21（reference/oracle/database-error-messages-19.pdf 和 database-error-messages-21.pdf）。23 和 26 的文本是 26ai 的文本，在 Oracle AI Database 26ai Free 23.26.4 上实测（见上）。

- **19 和 21 的消息。** 对解释器知道的错误，19c 和 21c 标签的文本彼此相同，与 26ai 不同的是：ORA-00001、ORA-01001、ORA-01006、ORA-01008、ORA-01017、ORA-01410、ORA-01422、ORA-01428、ORA-01722、ORA-01830、ORA-01843、ORA-01898、ORA-04043、ORA-06502、ORA-06503、ORA-06513 和 ORA-06532；由 crates/cobaltite-plsql/src/run.rs 的 `old_messages` 给出。解释器给出的 PL/SQL 编译消息（PLS-n）在 19、21 和 26ai 中相同；PLS-00854 到 PLS-00863 只属于 21c（扩展迭代器）。
- **`Help:` 行** 只属于 23 和 26：Database Error Messages 19 和 21 没有这一行，Error Help 页面的 19c 和 21c 标签也没有。
- **ORA-03056 和 ORA-03057** 在 Database Error Messages 21 中有，在 19 中没有。对 Oracle Database 19，解释器拒绝在 21 和 26 中为这两条错误的编译错误，因为没有页面说明 19 给出什么。
- **21c 有而 19 没有的功能。** FOR 的扩展迭代器随 Oracle Database 21c 出现（PL/SQL Language Reference 21，1.1.1 和 5.2.2）：步长范围（`BY`）、单表达式控制与 `REPEAT`、集合控制（`VALUES OF`、`INDICES OF` 和 `PAIRS OF`）、停止谓词 `WHILE` 和跳过谓词 `WHEN`、`MUTABLE` 和 `IMMUTABLE`、显式迭代变量类型、多个控制，以及游标迭代控制中的游标变量或 `REVERSE`。Oracle Database 19 只有 `FOR index IN [REVERSE] lower_bound .. upper_bound` 和显式游标或查询的游标 FOR 循环，后者不能是游标变量，也没有 `REVERSE`（PL/SQL Language Reference 19，FOR LOOP Statement、Cursor FOR LOOP Statement、Restrictions on Cursor Variables）。限定表达式的 `OTHERS` 选择器随 Oracle Database 21c（21.3 版）出现（PL/SQL Language Reference 21，1.1.2；19，`qualified_expression ::=`）。对 Oracle Database 19，解释器拒绝使用其中任何一项的块：19 的语法错误没有页面记载，也没有实测。
- **保留字** 在 11.2 到 26 中相同，共 85 个（crates/cobaltite-plsql-base/src/reserved.rs；PL/SQL Language Reference 19、21、23 和 26，Table D-1）。
- **未实测。** 这里没有运行 Oracle Database 19 和 21。因此 19 和 21 的文本以及其解析器的 PLS-00103 都是未实测的；被 19 拒绝的块在 Oracle Database 19 中给出什么，没有复现。ORA-06512 中 `SYS.DBMS_OUTPUT` 和 `SYS.DBMS_RANDOM` 的行号是 26ai 的实测值。
- 测试：crates/cobaltite-plsql/tests/versions.rs，以及 `a_description_with_a_database`（crates/cobaltite-description）。

<a id="plsql-static-sql"></a>
## PL/SQL：Oracle Database Free 23.26 上的静态 SQL

解释器依据 PL/SQL Language Reference 23 第 7 章（Description of Static SQL、Implicit Cursors）、第 14 章的 SELECT INTO Statement 和附录 B（PL/SQL Name Resolution）。手册没写的，在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/sql.toml；解释器把其中的 SQL 交给同一个数据库来跑，每个用例都与 Oracle 一致。

- **名字。** 列遮住同名的变量（`WHERE N = N` 对每行为真）。不是列的变量，包括带块标签的（`B.N`），是绑定变量。
  - 解释器用 DBMS_SQL.PARSE 让数据库解析每条语句；数据库在某个名字处报 ORA-00904 或 ORA-00984（`VALUES (K, T)`）时，把它改为绑定变量。
- **SELECT INTO。**
  - 没有行：ORA-01403，行号是语句开始的行；目标不变，SQL%ROWCOUNT 为 0。
  - 多于一行：未处理时是 `ORA-01422: exact fetch returned more than the requested number of rows (1)`，没有 ORA-06512 行；处理时目标是第一行，SQL%ROWCOUNT 为 1，SQLERRM 的插入为空。
  - 文本放入 NUMBER 而它不是数字，或放入太短的 VARCHAR2，与赋值一样是 ORA-06502；DATE 放入 VARCHAR2 按 NLS_DATE_FORMAT（`31-JAN-24`）。
  - 记录目标（`%ROWTYPE` 或 `TYPE RECORD`）按位置得到各列，像赋值一样转换：NUMBER、VARCHAR2、DATE 字段的记录用其他类型的列做 `SELECT NAME, ID, D INTO R` 时，在语句所在行是 ORA-06502 `character to number conversion error`；DATE 列进入 DATE 字段按 NLS_DATE_FORMAT 读取。
  - 记录的字段数与 SELECT INTO 的列数相同，标量 SELECT INTO 的目标数也与列数相同：列较少是 `PL/SQL: ORA-00913: too many values`，列较多是 `PL/SQL: ORA-00947: not enough values`，位置在 INTO 列表之后的记号（`FROM`），语句开始处带 `PL/SQL: SQL Statement ignored`。记录与任何其他目标一起出现在 SELECT INTO 中，在语句开始处是 PLS-00494，在记录处带 `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause`，并在语句开始处带 SQL Statement ignored（Oracle Free 23.26.4 实测）。
- **SQL%ROWCOUNT、SQL%FOUND、SQL%NOTFOUND、SQL%ISOPEN。**
  - 第一条语句之前：NULL、NULL、NULL、FALSE。
  - INSERT、UPDATE、DELETE 之后：处理的行数；有行时 FOUND 为 TRUE。
  - COMMIT、ROLLBACK、ROLLBACK TO、SAVEPOINT 之后：0，FOUND 为 FALSE。
  - 数据库报错（ORA-00001）之后：0。
- **数据库的错误。** ORA-00001 带有其详情的 ORA-03301 行和语句的 ORA-06512 行；SQLERRM 含这两行，SQLCODE 为 -1，DUP_VAL_ON_INDEX 能处理它。
- **编译错误。**
  - 名字的 ORA-00904：在名字处 `PL/SQL: ORA-00904: "NN": invalid identifier`，然后在语句开始处 `PL/SQL: SQL Statement ignored`；编译继续下一条语句。DBMS_SQL 给出相同的消息和位置。
  - 常量作目标：PLS-00403；未声明的目标：PLS-00201。两者都在目标处带 `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause`，语句被忽略。
  - `SQL%BOGUS`：在属性处 PLS-00207，Statement ignored。
- **WITH、LOCK TABLE 和 SET TRANSACTION**（2026-12-21 实测）。DBMS_SQL.PARSE 接受 `WITH W AS (SELECT N FROM T) SELECT N FROM W`，DESCRIBE_COLUMNS 给出它的列；它也接受 `LOCK TABLE T IN SHARE MODE` 和 `SET TRANSACTION READ ONLY`，没有列。
  - `WITH ... SELECT ... INTO` 得到其行，SQL%ROWCOUNT 为 1；WITH 子句中的 PL/SQL 变量和其他地方一样是绑定变量。
  - LOCK TABLE：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE。
  - SET TRANSACTION：SQL%ROWCOUNT 为 0。正如 LR 23 的 7-51 所说，它必须是事务中的第一条语句：在已开始的事务之后，Oracle 报 ORA-01453 "SET TRANSACTION must be first statement of transaction"。
- **BULK COLLECT INTO**（LR 23 第 13 章 BULK COLLECT Clause，13-26；2026-12-21 实测）。用例在 sql.toml。
  - 所有行都进入集合；SQL%ROWCOUNT 是行数。没有行时不引发异常：集合为空（COUNT 0），SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，SQL%NOTFOUND 为 TRUE。
  - 整个集合被替换：关联数组原有的元素消失（两行之前有 a(5) 和 a(10)，之后只有 a(1) 和 a(2)）；null 的嵌套表被初始化。
  - 列像赋值一样转换为元素类型：数字进入 VARCHAR2 集合，表示数字的文本进入 NUMBER 集合。
  - 以 VARCHAR2 为索引的关联数组在目标处报 PLS-00657，并在该处带 `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause`，在语句开始处带 `PL/SQL: SQL Statement ignored`。不是集合的目标由解释器拒绝，因为 Oracle 的 PLS-00497 报在别处（标量报在语句开始处，记录报在目标处）。
- **RETURNING INTO**（LR 23 第 14 章 RETURNING INTO Clause，14-157 至 14-160；2026-12-21 实测）。用例在 sql.toml。
  - 带 RETURNING 表达式 INTO 变量的 INSERT、UPDATE 和 DELETE 把该行的值放入变量，SQL%ROWCOUNT 为 1；记录目标得到该行的各字段。
  - 没有行时目标保持原值，SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE。RETURNING 表达式中的 PL/SQL 变量是绑定变量。
  - 多于一行时是 ORA-01422 `exact fetch returned more than the requested number of rows DML Returning: Too many rows`（完整消息，99 个字符），其修改像失败的 PL/SQL 语句一样被撤销，第一行在目标中。在其处理程序中 SQL%ROWCOUNT 对 UPDATE 和 DELETE 为 2（两行和三行都是），对 MERGE 为 0；EXECUTE IMMEDIATE 也一样（2026-12-21 用 Oracle AI Database 26ai Free 23.26.4 在 SQL*Plus 以及 sql.toml 和 cursors.toml 中实测）。带 RETURNING INTO 的静态 MERGE 在 Oracle 23.26.4 中可以执行（实测），但解析器仍拒绝它。
  - 编译时：未声明的目标在目标处报 PLS-00201，常量报 PLS-00403，两者都在目标处带 `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`，在语句开始处带 `PL/SQL: SQL Statement ignored`；目标数与 RETURNING 表达式数相比过少或过多时，在语句后的分号处报 ORA-00947 或 ORA-00913，并在语句开始处带 SQL Statement ignored；记录的字段数与表达式数不同时也一样。
  - 记录与其他目标一起出现时，在 DML 语句处报 PLS-00494 `coercion into multiple record targets not supported`，在第一个目标处带 `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`，在 DML 语句处带 SQL Statement ignored（2026-12-21 用 Oracle AI Database 26ai Free 23.26.4 实测）：
    - `INTO r, x`、`INTO x, r`、`INTO r, s`、常量 c 的 `INTO r, c`、未声明 zz 的 `INTO r, zz` 都一样（没有 PLS-00201）；
    - `RETURNING N INTO r, x` 是 PLS-00494，而不是 ORA-00913：记录的检查先于值的个数；
    - 在 FORALL 中位置是 DML 语句的位置，而不是 FORALL 的；
    - `INTO zz, r` 只报 PLS-00201 和 zz 处的 ORA-03057：记录之前有错误的目标时只报该目标的错误；
    - RETURNING BULK COLLECT INTO 中，记录或记录集合与其他目标一起出现时也一样（`INTO r, xs`、`INTO xs, rc`、`INTO rc, rc2`、`INTO rc, zz`）。标量 x 的 `INTO x, rc` 在语句处报 PLS-00497 和 PLS-00494，带一个 ORA-03057，仍被拒绝。
  - 拒绝：数字、文本和日期以外类型的目标（DATE 按 NLS_DATE_FORMAT 以文本返回）。
- **RETURNING BULK COLLECT INTO**（LR 23 第 13 章 BULK COLLECT Clause、FORALL Statement；第 14 章 RETURNING INTO Clause、EXECUTE IMMEDIATE Statement；2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 sql.toml。
  - 结论：与查询的 BULK COLLECT INTO 相同。每个集合得到所有行的值，按元素类型转换，并整体替换。
  - 行：
    - UPDATE 三行：SQL%ROWCOUNT 为 3，SQL%FOUND 为 TRUE，三个元素按顺序排列。
    - 没有行：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，SQL%NOTFOUND 为 TRUE，集合为空。
    - 关联数组原有的元素被清除（a(5) 和 a(10) 不再存在）。
    - 数字可放入 VARCHAR2 集合，数字形式的文本可放入 NUMBER 集合。RETURNING 表达式中的 PL/SQL 变量是绑定变量。
    - DATE、RAW 和 BOOLEAN 集合可用。
    - 带 RETURNING 的 INSERT ... SELECT 是 ORA-03049；INSERT ... VALUES 得到一个元素。
  - VARRAY：
    - 行数超过 LIMIT 是 ORA-22165 `given index [n+1] must be in the range of [1] to [n]`。
    - VARRAY 保留能放下的 n 个元素（三行放入 VARRAY(2) 时保留 1 和 2）。
    - 语句被撤销（两行的 DELETE 放入 VARRAY(1) 后两行都还在），而处理程序中的 SQL%ROWCOUNT 仍是语句处理的行数（2）。
    - 对过小的 VARRAY 做 SELECT BULK COLLECT，错误和元素相同，SQL%ROWCOUNT 为 n。
  - FORALL：
    - 所有迭代的行一起放入（两个各删一行的 DELETE：两个元素，SQL%ROWCOUNT 为 2）。
    - 所有迭代都没有行时集合被清空。
    - 某次迭代失败（ORA-12899）时 FORALL 停止，集合得到之前各次迭代的行（SQL%ROWCOUNT 为 1，一个元素）。
    - 某次迭代使 VARRAY 溢出时是 ORA-22165：该次迭代被撤销，之前的保留，SQL%ROWCOUNT 也计入它的行（两个 DELETE 放入 VARRAY(1)：SQL%ROWCOUNT 为 2，一个元素，删除了一行）。
  - EXECUTE IMMEDIATE：
    - `'... RETURNING N INTO :1' RETURNING BULK COLLECT INTO c` 对多行、带 USING 和没有行的情况都可用。
    - 不带 RETURNING、对 DML 字符串做 BULK COLLECT INTO 是 ORA-01008。
  - 静态 DML 的编译错误：
    - 标量目标在语句开始处报 PLS-00497 `cannot mix between single row and multi-row (BULK) in INTO list`。
    - 记录目标在目标处报 PLS-00497。
    - 以 VARCHAR2 为键的关联数组报 PLS-00657。
    - 未声明的目标报 PLS-00201。
    - 常量报 PLS-00308 `this construct is not allowed as the origin of an assignment` 和 PLS-00403。
    - 每一项都在目标处带 `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`，在语句处带 `PL/SQL: SQL Statement ignored`。
    - 目标过少或过多时，在分号处报 ORA-00947 或 ORA-00913。
  - EXECUTE IMMEDIATE 的编译错误：只在目标处报 PLS-00497 或 PLS-00657。
- **FORALL**（LR 23 第 13 章 FORALL Statement；第 14 章 FORALL Statement，14-105 至 14-107；2026-12-21 实测）。用例在 sql.toml。
  - DML 语句对每个下标执行一次；迭代变量在其中只能作为集合的下标 `a(i)` 使用，它以绑定数组绑定。SQL%ROWCOUNT 是所有迭代的行数。
  - 出错时 FORALL 停止：之前迭代的行保留，之后的迭代不执行，在其处理程序中 SQL%ROWCOUNT 是之前的行数（实测：3 个中的第 2 个重复，行数为 1）。
  - INDICES OF 稀疏关联数组和 VALUES OF PLS_INTEGER 的集合给出它们具有的下标。
  - 迭代变量出现在表达式中时，在它处报 PLS-00430，在 DML 语句处报 PLS-00435；DML 语句中没有以它为下标的集合时只报 PLS-00435。
  - SQL%BULK_ROWCOUNT(i) 是按 FORALL 下标索引的关联数组，值为每次迭代的行数（10 .. 12 得到 10、11、12）；其他 SQL 语句之后仍保留，之后的 FORALL 会替换它，超出范围的下标是 ORA-06532 `subscript outside of limit`，任何 FORALL 之前是 ORA-06531 `Reference to uninitialized collection`（2026-12-21 实测）。
  - 使 FORALL 停止的错误（ORA-00001、ORA-01422、ORA-22165）之后，失败的迭代及其后各迭代的 SQL%BULK_ROWCOUNT 为 0，下标之外是 ORA-06532（2026-12-21 用 Oracle AI Database 26ai Free 23.26.4 实测：三个中第二个重复时为 1、0、0）。
  - **放入标量或记录的 RETURNING INTO**（不带 BULK COLLECT；LR 23 第 13 章 FORALL Statement；第 14 章 RETURNING INTO Clause；手册没有说明；2026-12-21 用 Oracle AI Database 26ai Free 23.26.4 实测）。结论：第一次迭代可以返回一行，之后的迭代不能返回行。
    - 第一次迭代：没有行时目标不变，一行放入目标，两行以上是 TOO_MANY_ROWS，第一行在目标中，SQL%ROWCOUNT 为 2，与单独的语句一样。
    - 之后的迭代返回行时是 TOO_MANY_ROWS，第一次没有行也一样（`nums(9, 1)`，以及第三次的 `(9, 8, 2)`）。其修改被撤销，之前的迭代保留，目标保持第一次迭代给的值。
    - 处理程序中的 SQL%ROWCOUNT：之前的行数，对 UPDATE 和 DELETE 加 1（该迭代有三行时也是），对 INSERT 和 MERGE 加 0。例：每次更新一行的两次 UPDATE 为 2，`nums(9, 1)` 为 1，两次 INSERT 为 1。
    - 之后的迭代没有行时不是错误（`nums(1, 9)`：SQL%ROWCOUNT 为 1，第一次的值）。
    - 带 SAVE EXCEPTIONS 时，每个引发它的迭代以 ERROR_CODE 1422 保存，不计行数，其他迭代继续（`nums(1, 2, 9)`：ORA-24381，SQL%ROWCOUNT 1，下标 2 处一个异常；`nums(9, 1, 2)`：两个，在 2 和 3）。
    - 未处理时：`ORA-01422: exact fetch returned more than the requested number of rows (1)`，没有 ORA-06512 行，与 SELECT INTO 一样。
  - **SAVE EXCEPTIONS 和 SQL%BULK_EXCEPTIONS**（LR 23 第 13 章 FORALL Statement、Handling FORALL Exceptions After FORALL Statement Completes；第 14 章 FORALL Statement，14-105 至 14-107；2026-12-21 实测）。
    - 每次迭代的错误被保存，迭代继续；有错误时在迭代之后引发 ORA-24381 `error(s) in array DML`，SQLCODE 为 -24381，位置在 FORALL 所在行；没有错误时不引发任何异常，SQL%BULK_EXCEPTIONS.COUNT 为 0。用 OCI 实测时，未处理的 ORA-24381 使块结束而不报错（SQL*Plus 显示该错误和失败的迭代）；手册说会引发，所以该用例为 `oracle = false`。
    - SQL%BULK_EXCEPTIONS(i).ERROR_INDEX 是从 1 起数的迭代序号（`t(10, 1, 20, 2)` 的错误是第 2 和第 4 次；INDICES OF 稀疏关联数组的键为 100 到 400 时同样是 2 和 4），`.ERROR_CODE` 是正的 ORA 错误码（重复是 1）。SQL%ROWCOUNT 是成功结束的迭代的行数（4 次中的 2）。
    - 任何 FORALL 之前，SQL%BULK_EXCEPTIONS.COUNT 和 `(i)` 是 ORA-06531；下标为 0 或大于 COUNT 是 ORA-06532；NULL 下标是 ORA-06502 "NULL index table key value"。
  - 下界大于上界的范围（`FORALL i IN 5 .. 1`，或 INDICES OF ... BETWEEN）什么也不做：SQL%ROWCOUNT、SQL%FOUND、SQL%BULK_ROWCOUNT 和 SQL%BULK_EXCEPTIONS 保持原样（实测：之前更新的一行仍在，SQL%BULK_ROWCOUNT(1) 仍是 ORA-06531）。
  - 空集合的 VALUES OF 不执行迭代：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，SQL%BULK_ROWCOUNT 为空（取下标是 ORA-06532），SQL%BULK_EXCEPTIONS.COUNT 为 0。
  - **FORALL ... INDICES OF 和 VALUES OF**（LR 23 第 14 章 FORALL Statement，14-106 和 14-107；2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 forall.toml。
    - 编译时，每个错误之后都在关键字 INDICES 或 VALUES 处报 `PL/SQL: Statement ignored`，且不检查 DML 语句（不报 PLS-00435）：未声明的名字在名字处是 PLS-00201；不是集合的变量，以及以 VARCHAR2 为下标类型的关联数组，在名字处是 PLS-00668 `Type of expression should be a collection type`。
    - VALUES OF：任何元素的 VARRAY 在类型的 VARRAY 处是 PLS-00707 `unsupported construct or internal error [2645]`；元素不是 PLS_INTEGER、BINARY_INTEGER 或其子类型（NUMBER、INTEGER、记录）的集合在类型的 TABLE 处是 PLS-00667 `Element type of associative array should be pls_integer or binary_integer`。BINARY_INTEGER、NATURAL、SIMPLE_INTEGER 和 POSITIVE 可以使用。
    - INDICES OF 接受元素为记录的关联数组（DML 语句中可用 `a(i).n`）、稀疏嵌套表和带 BETWEEN 的 VARRAY；VALUES OF 稀疏的 PLS_INTEGER 嵌套表跳过已删除的元素。
    - 集合没有的元素（关联数组没有该键、已删除的元素、超出末尾、VARRAY 的下标 0、未初始化的集合）在它的迭代处是 ORA-22160 `element at index [i] does not exist`：SQL%ROWCOUNT 是之前迭代的行数（1、1、2、0 和 0）。VALUES OF 的 NULL 值在之前迭代之后是 ORA-22160 `element at index [null] does not exist`（SQL%ROWCOUNT 为 1）。带 SAVE EXCEPTIONS 时两者都被保存：ORA-24381，SQL%ROWCOUNT 为 2，ERROR_INDEX 为 2，ERROR_CODE 为 22160。
  - 拒绝：DML 语句中放入标量的 RETURNING INTO（Oracle 报 ORA-01422 DML Returning: Too many rows；RETURNING BULK COLLECT INTO 已实现，见上）。
- **WHERE CURRENT OF**（LR 23 第 14 章 UPDATE Statement Extensions、DELETE Statement Extension；第 7 章 7-53，SELECT FOR UPDATE and FOR UPDATE Cursors；SQL Language Reference 23，SELECT，FOR UPDATE Clause；Oracle Free 23.26.4 实测）。用例在 cursors.toml 和 tests/sessions.rs。
  - UPDATE 和 DELETE 修改声明为 FOR UPDATE 的显式游标上一次 FETCH 取到的行，SQL%ROWCOUNT 为 1。下一次 FETCH 移到下一行；不再 FETCH 时再次修改同一行；COMMIT 或 ROLLBACK 之后仍修改当前行。
  - FETCH 之前，或 FETCH 没有取到行之后，是 ORA-01410 `The ROWID is invalid.`；游标未打开或已关闭是 ORA-01001 `cursor number is invalid or does not exist`，都带语句所在的 ORA-06512 行。
  - 编译时，在游标名字处：没有 FOR UPDATE 的游标是 PLS-00404 `cursor 'C' must be declared with FOR UPDATE to use with CURRENT OF`，未声明的名字是 PLS-00201，游标变量是 PLS-00413 `identifier in CURRENT OF clause is not a cursor name`；同一位置各有 `PL/SQL: ORA-03058: "C": invalid cursor name in WHERE CURRENT OF clause`，然后在语句处 `PL/SQL: SQL Statement ignored`。
  - 有数据库时，游标查询额外选出 ROWID 作为最后一列，FETCH 去掉它，语句为 `ROWID = :placeholder` 并带上该值。用答案时，游标查询给出它的列，其 ROWID 是占位符，UPDATE 或 DELETE 的答案是按原样写的语句（`WHERE CURRENT OF C`）。带这种游标和语句的存储子程序走同一路径（tests/sessions.rs）。
- **静态 SQL 中 8191 个字符的文本绑定变量**（2026-12-21 在 Oracle Free 23.26.4 上实测；客户端把文本绑定为 VARCHAR2(8191)，32764 字节，见上）。用例在 sql.toml。
  - 8191 个字符的 `LENGTH(:1)` 为 8191。
  - `SELECT S INTO :1` 和 `SELECT ROWID INTO :1` 写入这样的变量（它们的 LENGTH 为 3 和 18）。
  - `WHERE ROWID = :1` 是 ORA-01410 `The ROWID is invalid.`；`WHERE DUMMY = :1` 是 ORA-01722 无法把 'X' 转换为数字；以空格补到 8191 个字符的 '01-JAN-24' 赋给 DATE 变量后与 DATE '2024-01-01' 相等。
- **列数与目标数不同的 SELECT INTO**（2026-12-21 实测）：列多于目标时是 ORA-00947 `not enough values`，列少于目标时是 ORA-00913 `too many values`，报在目标之后的记号（FROM、WHERE 或分号）处，在语句开始处带 SQL Statement ignored。
- **DATE、TIMESTAMP、RAW、ROWID 和 BOOLEAN 的列与变量**（LR 23 第 4 章 PL/SQL Data Types；2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 sql.toml；存储子程序走同一条路径（sessions.rs）。
  - DBMS_SQL.DESCRIBE_COLUMNS 给出 DATE 12、TIMESTAMP 180、RAW 23、ROWID 11、BOOLEAN 252。SELECT INTO 这些类型和 ROWID 的变量可以使用：DATE 为 31-JAN-24，TIMESTAMP 等于其字面量，RAW(3) 保存 A1B2C3（LENGTH 6，即其十六进制字符），ROWID 有 18 个字符，BOOLEAN 为 true。
  - RAW(n) 保存大写的十六进制字符：RAW(3) := 'ABC' 是 0ABC（LENGTH 4）；超过 2n 个字符是 ORA-06502 `raw variable length too long`。RAW 到 VARCHAR2 是它的十六进制文本；ROWID 到 VARCHAR2 是那 18 个字符。
  - UPDATE 的 WHERE 子句中按相应类型绑定的 RAW、DATE 和 BOOLEAN 变量能找到该行。
  - 把 DATE 或 RAW RETURNING 到 DATE 或 RAW 变量时，以文本返回值再转换。
  - 用答案时值以文本给出，并以同样方式放入变量（blocks_of_pl_sql_by_the_interpreter）。
- **SQL 的编译错误**（2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 sql.toml。Oracle 按错误消息里的位置和文面报告这些错误，而 DBMS_SQL 有些报在别处或另有文面；解释器采用 Oracle 的行、列和消息。
  - ORA-00942：SELECT、INSERT、UPDATE 和 DELETE 都在表名处报 `PL/SQL: ORA-00942: table or view does not exist`。DBMS_SQL 也报在表名处，但写作 `"COBALTITE"."NO_SUCH_T"`。
  - ORA-00932：`expression is of data type X, which is incompatible with expected data type Y`，不带 DBMS_SQL 的括号内表达式。在比较中报在比较处（`=`、`<`、`IN`、`BETWEEN`，`D = N + 1`、`1 = (SELECT D ...)` 和 CASE WHEN 也一样）；在 UPDATE 的 SET 子句中与 DBMS_SQL 一样报在表达式处。
  - ORA-00904、ORA-00984 和 ORA-00918 与 DBMS_SQL 一样报在名字或列处；ORA-22848 报在 BLOB 列处；ORA-00934 报在组函数处；ORA-01790 报在第一查询的列处，ORA-01789 报在 SELECT 处；INSERT 的 ORA-00947 和 ORA-00913 报在 VALUES 或表处（子查询的报在其 SELECT 处）；ORA-00909 报在函数处；ORA-00925 报在表处；ORA-00928 报在实参处；ORA-00911 报在 `#` 处；ORA-02000 和 ORA-00903 报在分号处。
  - 没有 FROM 的 SELECT INTO 的 ORA-00923，目标之后还有记号时报在该记号处（`SELECT N INTO v PLSQL_T` 和 `SELECT N INTO v NOFROM PLSQL_T`）；目标之后没有记号时是名字处的 ORA-00904。
  - ORA-00936 报在缺少表达式的分号或记号处；INTO 之后、FROM 之前，ORA-00936 和 ORA-00907 报在 INTO 处，因为去掉 INTO 的文本让 DBMS_SQL 指向 FROM（`SELECT N, INTO v`、`SELECT COUNT(* INTO v FROM ...`）。
  - ORA-03047 和 ORA-03049 引用到该记号为止按原文书写的语句，第一个词大写；超过时在 `...` 后给最后 30 个字符，且不拆开一个词：`...n into v from PLSQL_T whr `（26 个字符）、`...n into v from PLSQL_T where n `（30 个）、`SELECT 1 from dual whr `（没有 `...`）。
  - GROUP BY 的 ORA-00979 和 ORA-00937 是 Oracle 在执行时用 ORA-06512 引发的，不是 ORA-06550；DBMS_SQL 在解析时拒绝，所以解释器让语句执行，由数据库引发。
  - 拒绝：手册没有说明的其余编译错误；CREATE PACKAGE 中的 ORA-03047 和 ORA-03049，因为它的文本来自不止一个声明，不是该语句的原文。

### 其他类型的静态 SQL

解释器遵循 PL/SQL Language Reference 23 第 7 章 "Description of Static SQL" 和 SQL Language Reference 23 第 2 章 "Data Types"（INTERVAL YEAR TO MONTH Data Type、INTERVAL DAY TO SECOND Data Type、NCHAR Data Type、NVARCHAR2 Data Type、UROWID Data Type）；手册没有说明的，于 2026-12-21 在 Oracle AI Database 26ai Free 23.26.4 上实测。用例在 crates/cobaltite-plsql/tests/cases/static_types.toml，在 Oracle 上和解释器中都跑。

- **DBMS_SQL 的类型码。** INTERVAL YEAR TO MONTH 是 182，INTERVAL DAY TO SECOND 是 183，NCHAR 是 96 且 NATIONAL_CHARACTER 为 2，NVARCHAR2 是 1 且为 2（Pro*COBOL Programmer's Guide 10.2，Table 10-4，10-12），UROWID 是 208，CLOB 和 NCLOB 是 112，BLOB 是 113。DESCRIBE 对 182 给出年的精度，对 183 给出日的精度和秒的小数位；这种列的 %ROWTYPE 字段带有它们（YEAR(3) 接受 123-4，1111-0 是 ORA-01873，与给 INTERVAL YEAR(3) TO MONTH 赋值相同）。
- **INTERVAL。** SELECT INTO、BULK COLLECT、FETCH 和游标 FOR 循环把 INTERVAL 列放入 INTERVAL 变量、%ROWTYPE 字段和集合元素；WHERE 中的 INTERVAL 变量按其文本绑定并找到该行。INTERVAL 列放入 VARCHAR2 时按默认格式转换：`+01-02` 和 `+03 04:05:06.700000`。
- **NCHAR 和 NVARCHAR2。** SELECT INTO NCHAR(5) 和 NVARCHAR2(7) 变量，从 NCHAR(5) `AB` 和 NVARCHAR2(7) `xy簇` 得到 `AB   `（长度 5）和 `xy簇`（长度 3，LENGTHB 为 6）；放入 VARCHAR2(10) 和 CHAR(10) 得到 `AB   `（5）和 `xy簇     `（CHAR 占 10 字节）。国家字符集变量在 WHERE 中找到该行；BULK COLLECT 到 NVARCHAR2 的表可以；NVARCHAR2(2) 放 `xy簇` 是 ORA-06502 "character string buffer too small"。
  - NCHAR 或 NVARCHAR2 列的 %ROWTYPE 字段保持国家字符集种类：带 NVARCHAR2 字段的记录与带 NCHAR 字段的记录兼容，两者都不与带 CHAR 或 VARCHAR2 字段的记录兼容（两个方向都是 PLS-00382，实测 `a := b`，位置在赋值处）。NCHAR(7) 列的字段是 NCHAR(7)（`ab` 补齐后 LENGTHB 为 14）。
- **UROWID**（SQL Language Reference 23 第 2 章 "UROWID Data Type"）。SELECT INTO VARCHAR2(100) 得到 rowid 的 18 个字符，与同一行的 ROWID 相同。放入 VARCHAR2(5)、CHAR(5)、NVARCHAR2(5) 或记录字段时是不带 "character string buffer too small" 的 ORA-06502（ROWID 列放入 VARCHAR2(5) 或过长的文本则带该细节）。UROWID 变量予以拒绝：它只接受合法的 rowid，`u := 'abc'` 是 ORA-01410。
- **LOB。** SELECT INTO VARCHAR2(50) 从 CLOB `clob text` 得到 `clob text`，放入 CHAR(12) 得到 `clob text   `，从 NCLOB `nclob` 放入 NVARCHAR2(50) 得到 `nclob`。放入较短的 VARCHAR2(3)、VARCHAR2(3) 的记录字段或 NVARCHAR2(2) 是不带细节的 ORA-06502。CLOB 放入 RAW 在编译时是 ORA-00932（期望 BINARY）。解释器拒绝 BLOB：Oracle 把 HEXTORAW('0A0B') 放入 RAW(50) 得到 `0A0B`，放入 RAW(1) 是 ORA-06502，放入 VARCHAR2 得到字节对应的字符。
  - 解释器没有列的 LOB 定位符类型（DBMS_LOB 用于块内部的 LOB）：它以这个原因拒绝 BLOB 列。
- **SQL 中的记录和集合**（LR 23 第 7 章 "Description of Static SQL"）。表达式（WHERE，`WHERE N = c(1) AND N = r.N`）中记录变量的字段 `r.f` 和集合变量的元素 `c(i)` 是值；解释器把每个作为其字段或元素类型的绑定变量（以前留给数据库，得到 ORA-00904 `"R"."N": invalid identifier`）。整体记录（`WHERE N = r`）或关联数组（`WHERE N = c`）在其名字处是 PLS-00382 "expression is of wrong type"，不带 `PL/SQL: SQL Statement ignored`；块中的嵌套表或 varray 在其名字处是 PLS-00642 "local collection types not allowed in SQL statements"；编译在之后继续（实测后面还有一个 PL/SQL 错误）。

<a id="plsql-cursors"></a>
## PL/SQL：Oracle Database Free 23.26 上的游标和动态 SQL

解释器遵循 PL/SQL Language Reference 23 的第 7 章（PL/SQL Cursors：显式游标、显式游标属性、带参数的游标、游标变量）、第 8 章（PL/SQL Dynamic SQL、Native Dynamic SQL、EXECUTE IMMEDIATE Statement、Repeated Placeholder Names in Dynamic SQL Statements）、第 13 章（BULK COLLECT Clause）和第 14 章的各页（Explicit Cursor Declaration and Definition、Cursor Variable Declaration、OPEN Statement、OPEN FOR Statement、FETCH Statement、CLOSE Statement、Named Cursor Attribute、Cursor FOR LOOP Statement、EXECUTE IMMEDIATE Statement、RETURNING INTO Clause）。手册没写的部分在 Oracle AI Database 26ai Free 23.26.4 上实测。用例在 crates/cobaltite-plsql/tests/cases/cursors.toml，解释器在数据库上运行它们，每一项都与 Oracle 一致。

- **游标属性。**
  - 打开的游标在第一次 FETCH 前：`%ISOPEN` 为 TRUE，`%FOUND` 和 `%NOTFOUND` 为 NULL，`%ROWCOUNT` 为 0。FETCH 后为 TRUE/FALSE 和已取的行数；失败的 FETCH 后 `%FOUND` 为 FALSE、`%NOTFOUND` 为 TRUE，`%ROWCOUNT` 不变。
  - 未打开的游标：`%ISOPEN` 为 FALSE，`%FOUND`、`%NOTFOUND`、`%ROWCOUNT` 引发 INVALID_CURSOR（ORA-01001）；未打开的 FETCH 和 CLOSE 也一样。
  - 对已打开的游标再 OPEN 是 ORA-06511，并带两行 OPEN 语句的 ORA-06512（实测）。
- **游标变量。** 弱 REF CURSOR 和 SYS_REFCURSOR 用静态查询或动态字符串 `[USING ...]` 打开；OPEN FOR 会重新打开游标变量。`cv2 := cv; OPEN cv; CLOSE cv;` 之后，`cv2%ISOPEN` 为 TRUE，而通过 `cv2` 的 FETCH 引发 ORA-01001（实测）。
- **强 REF CURSOR RETURN。**
  - `TYPE t IS REF CURSOR RETURN r`：`r` 必须是记录类型；其他类型在 REF 处是 PLS-00362 并终止编译，未声明的名字在其处是 PLS-00201 并终止编译（实测）。
  - 静态 `OPEN cv FOR SELECT ...` 检查列数以及每列能否赋给对应字段：在 SELECT 处 PLS-00382，在 OPEN 处带 `PL/SQL: SQL Statement ignored`。NUMBER 和 VARCHAR2 可互相转换，DATE 放入 NUMBER 是 PLS-00382；DATE 放入 DATE 和 VARCHAR2 可以（实测）。强游标的动态 `OPEN cv FOR` 在游标变量处是 PLS-00455，在 OPEN 处带 `PL/SQL: Statement ignored`（实测）。
  - 赋值和参数：弱游标变量（含 SYS_REFCURSOR）与强游标互相兼容；两个强类型只有在是同一个声明的类型时才兼容，即使 RETURN 记录相同（赋值或 RETURN 在值处 PLS-00382，调用中 PLS-00306；实测）。
  - FETCH 到字段数与 RETURN 记录不同的记录是 PLS-00394，在 FETCH 处带 `PL/SQL: SQL Statement ignored`（实测）。
- **FETCH 中的 BULK COLLECT。**
  - `FETCH c BULK COLLECT INTO collections [LIMIT n]` 用各列的值替换每个目标集合；嵌套表、varray 和以 PLS_INTEGER 为键的关联数组可用，也可多个目标。`%ROWCOUNT` 累计已取行数。取满 LIMIT 行时 `%FOUND` 为 TRUE，游标在 LIMIT 前结束或没有 LIMIT 时为 FALSE；`%NOTFOUND` 相反；空取使集合为空、COUNT 为 0，`%ROWCOUNT` 不变（实测）。
  - LIMIT 必须是大于零的数：文本字面量或 NULL 在 FETCH 处是 PLS-00438（`value in LIMIT clause: ' NULL'` 或 `'x' use is invalid`，FETCH 处带 `PL/SQL: SQL Statement ignored`）；没有 BULK 的 LIMIT 在 FETCH 处是 PLS-00439；运行时 0 或负数是 ORA-06502，NULL 变量是 ORA-06500（实测）。
  - 标量目标在目标处单独给出 PLS-00497；以 VARCHAR2 为键的关联数组在目标处单独给出 PLS-00657；查询列数与目标集合数不同的弱游标变量是 ROWTYPE_MISMATCH ORA-06504（实测）。
  - `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` 也可用，SQL%ROWCOUNT 为行数；其中的 LIMIT 是语法错误（PLS-00103）。带 BULK COLLECT 或 INTO 的静态 `OPEN FOR` 查询被 Oracle 的 SQL 解析器拒绝（ORA-03049），解释器拒绝它。
- **游标变量的 FOR 循环。** 对强游标变量的 `FOR r IN cv` 使用其 RETURN 记录类型；对弱游标变量需要显式迭代类型（记录或标量，如 NUMBER），否则在游标变量处 PLS-00859，在 FOR 处带 Statement ignored（实测）。标量迭代取单列查询，记录迭代需要字段数与查询列数相同；不匹配是 ROWTYPE_MISMATCH ORA-06504，Oracle 不让任何异常处理程序捕获它（实测，与 FETCH 不同）。未打开的游标变量是 ORA-01001。循环后游标变量保持打开，`%ROWCOUNT` 为已取行数，最后一次失败 FETCH 后 `%FOUND` 为 FALSE（实测）；显式游标会关闭。
- **编译错误。**
  - 未声明的游标在名字处是 PLS-00201，带 `PL/SQL: SQL Statement ignored`；不是游标的变量是 PLS-00456；没有 FOR 的游标变量 OPEN 和对显式游标的 OPEN FOR 是 PLS-00382；`c%BOGUS` 是 PLS-00208；非游标的 `v%ISOPEN` 是 PLS-00324。
  - 游标参数错误（缺少或多余）在游标名处是 PLS-00306；FETCH 目标与列数不同在语句处是 PLS-00394；游标参数类型带长度在 `(` 处是 PLS-00103（实测）。
  - FETCH 到记录：多个目标中有一个记录时，在记录处是 PLS-00597（`expression 'R' in the INTO list is of wrong type`），语句开始处带 SQL Statement ignored；显式游标或强游标变量的行字段数与记录不同时，在 FETCH 处是 PLS-00394（实测）。
  - 带 INTO 或 OPEN FOR 字符串的 USING 中使用 OUT 或 IN OUT，在模式关键字处是 PLS-00254，并在语句处带 `PL/SQL: Statement ignored`（实测）。
  - 对没有迭代类型的弱游标变量 `FOR r IN cv`，在变量处是 PLS-00859，在 FOR 处带 Statement ignored（实测）。
- **动态 SQL。**
  - 没有 INTO 的 SELECT 不执行：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE（实测）。DML 和 DDL 返回处理的行数；动态 PL/SQL 块把 SQL%ROWCOUNT 设为 1（实测）。
  - 动态 SQL 语句中的重复占位符名是各自独立的位置绑定；动态 PL/SQL 块中的同名是一个绑定变量（LR 23，第 8 章 "Repeated Placeholder Names in Dynamic SQL Statements"；实测）。
  - 缺少绑定是 ORA-01008，多余绑定是 ORA-01006（实测）。
  - 动态块写入的 IN 绑定，或绑定在 RETURNING 位置的 IN 绑定，是 ORA-06536；动态块读取的 OUT 绑定，或绑定在输入位置的 OUT 绑定，是 ORA-06537。Oracle 在动态块运行前检查模式，未执行的分支也一样（实测）。
  - 未捕获的动态 PL/SQL 块错误先有自己的 ORA-06512 行，然后是外层 EXECUTE IMMEDIATE 的行（实测：ORA-01476 有两行）。
- **动态 DML 的 RETURNING INTO。** 返回多行时把第一行赋给目标并引发 TOO_MANY_ROWS；被捕获时 SQLERRM 是 `ORA-01422: exact fetch returned more than the requested number of rows DML Returning: Too many rows`；未捕获时 Oracle 给出 `... rows (1)` 且没有 ORA-06512 行（实测）。没有行时目标不变，SQL%ROWCOUNT 为 0（实测）。
- **带答案的游标 FOR 循环。** 有数据库时隐式记录的列来自 DBMS_SQL 的 describe；只有答案时，列来自带 `columns` 的答案（input.md，"PL/SQL 解释器"），没有这样的答案时循环被拒绝。
- **BULK COLLECT 到记录集合**（LR 23 第 13 章 "BULK COLLECT Clause"；2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 bulk_records.toml。
  - `SELECT ... BULK COLLECT INTO` 记录集合、`FETCH ... BULK COLLECT INTO ... [LIMIT n]` 和 `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` 把每一行作为集合的一个记录，字段按位置对应，像赋值一样转换；嵌套表、varray 和以 PLS_INTEGER 为键的关联数组的元素被替换，没有行时集合为空（`%ROWCOUNT` 和 `%FOUND` 与标量的 BULK COLLECT 相同）。
  - 记录集合是 SELECT INTO 的记录目标：列少于或多于字段，在 INTO 列表之后的记号处是 ORA-00913 或 ORA-00947；与 SELECT INTO 的其他目标一起是 PLS-00494，并在它处是 ORA-03056；与 FETCH 的其他目标一起，在它处是 PLS-00597，在 FETCH 处是 SQL Statement ignored；与 EXECUTE IMMEDIATE 的其他目标一起是 PLS-00597 和 Statement ignored。显式游标或强游标变量的行字段数与记录不同时，在 FETCH 处是 PLS-00394（实测）。
  - FETCH BULK COLLECT 检查显式游标的列类型与元素或字段：NUMBER、DATE、RAW、ROWID 和 BOOLEAN 之间以及 BOOLEAN 到文本，在第一个目标处是 PLS-00386，在 FETCH 处是 SQL Statement ignored；文本可以放入 NUMBER、DATE、RAW 或 ROWID，在运行时转换；NUMBER、DATE、RAW 和 ROWID 可以放入文本（实测）。
  - 查询的列与目标不同的游标变量：对静态查询打开时，到标量集合是 ROWTYPE_MISMATCH ORA-06504；对字符串打开时，列少是 ORA-01007 `Reference to a variable not in SELECT clause.`，到记录集合列多是不带类型的 ORA-00932；EXECUTE IMMEDIATE ... BULK COLLECT 列少是 ORA-01007，列多是不带类型的 ORA-00932（实测）。其他组合被拒绝。
  - 运行时：行数超过 varray 的上限是 ORA-22165 `given index [N] must be in the range of [1] to [L]`，标量和记录相同；文本或 RAW 过长，或 DATE 放入短的 VARCHAR2，是 ORA-06502 “Bulk Bind: Truncated Bind”；NUMBER 超出元素或字段的精度是 ORA-06502 “Bulk bind: Error in define”（实测）。
  - 拒绝：有不能接受列的字段（记录、集合）的记录集合；与 BOOLEAN 之间转换的列（NUMBER 为 0 时是 FALSE，否则 TRUE；BOOLEAN 在文本中是 1 或 0、TRUE 或 FALSE；文本 true、yes、Y、on 和 1 是 TRUE，其他文本是 ORA-61800；实测），这里不做；以及不能转换的值（Oracle 中是带 ORA-03302 详情的 ORA-01722、ORA-01858、ORA-01465 和 ORA-61800）。
- **仍然拒绝：** 带 USING、BULK COLLECT 或 INTO 的静态 OPEN FOR 查询（Oracle 的 SQL 解析器以 ORA-03049 拒绝）。

<a id="plsql-host-tables"></a>
## PL/SQL：Oracle Database Free 23.26 上块中的宿主表

解释器遵循 Pro\*COBOL Programmer's Guide 10.2 的 "Host Tables and PL/SQL"（6-10 至 6-13）：传给块的宿主表是 `INDEX BY BINARY_INTEGER` 的 PL/SQL 表，宿主表的第 1 到第 n 个元素就是它的第 1 到第 n 个元素，块返回的元素个数与执行后的 PL/SQL 表相同。手册没写的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21），用动态 SQL Method 2、`ARRAYLEN ... EXECUTE` 和数据库路径的数组绑定（crates/cobaltite-description/src/sql/oracle.rs）；apps/cobaltite-cli/tests/oracle/hosttab 分别用解释器和数据库运行。

- **元素的类型**与 T0387 之前绑定的类型相同（T0387 把 CHARF 元素绑定为其字节数的 CHAR，19c，6.6 GUID-F737A34F；解释器自 T0391 起也如此）：数值宿主表为 NUMBER，PIC X（CHARF）宿主表为 CHAR(2000)（Pro\*COBOL Programmer's Guide 10.2，6-11，Table 6-1），PICX=VARCHAR2 为 VARCHAR2(8000)。CHAR 元素保留 OCI 给它的长度（值为 "C" 时 `LENGTH(:1(3))` 为 1），以及从同一表的另一元素复制来的长度；其他赋值把它补空格到 2000 个字符。
- **1 到 n 以外的下标：** 读取为 ORA-01403 no data found，带第 1 行的 ORA-06512；写入为 ORA-06513 "PL/SQL: index for PL/SQL table out-of-range for host language array"，在块结束后引发（块的异常处理段接不住），此时不返回任何绑定变量。
- **块内 SQL 语句**把 `:1(i)` 当值（`SELECT LENGTH(:1(2)) INTO :2 FROM DUAL`），`SELECT 42 INTO :1(1) FROM DUAL` 则把它当目标。
- **OCI 的行为，手册未写：** 第一个元素之后的 CHAR 元素被补到 2000 个字符而第一个没有时，块结束时是 ORA-01405 "The fetched column returned a NULL value"；`SELECT ... INTO` 第一个之后的元素、以及 VARCHAR2 表也如此。解释器在这里保持 PL/SQL 的语义；这一差异仍未决（T0008）。

## PL/SQL：Oracle Database Free 23.26 上的 DBMS_OUTPUT

解释器遵循 PL/SQL Packages and Types Reference 23（"PTR"）的 DBMS_OUTPUT 一章。该章没写或写法不同的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/dbms_output.toml；跨块保持的状态见 tests/sessions.rs。

- **缓冲区属于会话。** `[database] plsql = "interpreter"` 的每个连接各有一个，新连接从新的开始。
  - 新会话中它是禁用的：没有调用 ENABLE 时，先 PUT_LINE 再 GET_LINE 得到状态 1（在未设 SET SERVEROUTPUT 的 SQL*Plus 中实测）。
  - 一个块放入的内容，后面的块可以取到；DISABLE 对后面的块也有效。
- **Oracle 与该章不一致之处。**
  - PUT 和 PUT_LINE 的参数名是 `A` 而不是 `ITEM`：`PUT_LINE(a => 'x')` 可以执行，`PUT_LINE(item => 'x')` 报 PLS-00306。命名参数予以拒绝。
  - "DBMS_OUTPUT Rules and Limits" 说最大缓冲区不限，但 ENABLE(2000000) 的上限是 1000000，与 ENABLE 的 Usage Notes 一致。
- **该章没写的。**
  - ENABLE 对更小的值取 2000，也接受文本（`ENABLE('3000')`）；第二次 ENABLE 保留已有的行。
  - 计入上限的只有文本的字节，不含行尾：ENABLE(2000) 时，2000 次单字符 PUT 或 222 次 9 字符的 PUT_LINE 可以放下。
  - 任何一次 GET_LINE（包括什么也没取到的）之后，下一次 PUT、PUT_LINE 或 NEW_LINE 会丢弃未取的行和 PUT 开始的未完成行。
  - PUT_LINE 放入 NULL 或 '' 得到空行，GET_LINE 返回 NULL 和状态 0。
  - 禁用时 GET_LINE 返回 NULL 和 1。
  - 数值、日期和间隔按各自的默认格式转为文本。
  - GET_LINE 取到 NUMBER 变量时转换该行（`' 12 '` 为 12；'x' 在调用所在行报 ORA-06502）。
- **GET_LINES。** 它的 lines 参数是 DBMS_OUTPUT.CHARARR（TABLE OF VARCHAR2(32767) INDEX BY BINARY_INTEGER）或 SYS.DBMSOUTPUT_LINESARRAY（VARRAY(2147483647) OF VARCHAR2(32767)）。
  - numlines 按远离零的方向四舍五入；0、负数或 NULL 什么也不取。取到的行放在集合的 1 到 m；实际少于要求时在 m+1 处补一个 NULL，数量正好时没有。集合替换原来的内容，numlines 得到 m。
  - 禁用时 m 为 0，集合为空。numlines 为 0 或更小的 GET_LINES 不会让下一次 PUT 丢弃旧行，而 numlines 大于 0 的会。
  - 其他类型的集合在调用处报 PLS-00306，字面量 numlines 在字面量处报 PLS-00363。
- **编译错误**，均在调用处报 "Statement ignored"：
  - 参数个数不对或有 BOOLEAN：在名字处报 PLS-00306。
  - GET_LINE 的 OUT 参数给了字面量：在每个字面量处报 PLS-00363，所有错误之后只报一次 "Statement ignored"。
  - 包中没有的名字：PLS-00302；单独的包名：PLS-00221；把过程当作函数调用：PLS-00222，报最后一段名字。
  - 把变量当作函数调用也是 PLS-00222，因为变量遮蔽了同名函数。
- **包内部引发的错误**，ORA-06512 的 SYS.DBMS_OUTPUT 行在调用行之前：
  - 缓冲区满：ORA-20000 "ORA-20000: ORU-10027: buffer overflow, limit of N bytes"，包行 32 和 145（PUT_LINE 后面再加 167）。
  - 一行超过 32767 字节：ORA-20000 "ORA-20000: ORU-10028: line length overflow, limit of 32767 bytes per line"，行 32 和 139（PUT_LINE 后面再加 167）。
  - GET_LINE 取到太短的变量：ORA-06502 "character string buffer too small"，行 222，带 Help 行。
  - ORA-20000 没有 Help 行。

<a id="plsql-dbms-random"></a>

## PL/SQL：Oracle Database Free 23.26 上的 DBMS_RANDOM

解释器遵循 PTR 23 的 DBMS_RANDOM 一章。该章没写或写法不同的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/dbms_random.toml。手册固定的是范围和同一粒种子重复同一序列，而不是具体数值；这里的生成器是会话中的 SplitMix64。

- **VALUE** 返回 [0, 1) 中的 NUMBER，可写作 `DBMS_RANDOM.VALUE` 或 `VALUE()`。`VALUE(low, high)` 返回 [low, high) 中的数，low 大于 high 时也一样（交换上下界）；`VALUE(5, 5)` 是 5；数字文本会转换（`VALUE('1', '2')`）；上下界有 NULL 时得到 NULL。**NORMAL** 返回标准正态分布的 NUMBER，**RANDOM** 返回 [-2^31, 2^31) 中的 BINARY_INTEGER。
- **STRING(opt, len)** 返回 len 个字符的字符串，len 按远离零的方向四舍五入；0 或负数得到 NULL，超过 4000 得到 4000 个字符。
  - 选项是不分大小写的 CHAR：u 或 U 为 A-Z（未知选项或 NULL 也默认如此），l 或 L 为 a-z，a 或 A 为 A-Z 和 a-z，x 或 X 为 0-9 和 A-Z，p 或 P 为 32 到 126 的可打印 ASCII。数字按文本处理（1 走默认）。
  - 长度为 NULL 是 SYS.DBMS_RANDOM 第 211 行的 ORA-06502 "PL/SQL: value or conversion error"，后面是调用行和 Help 行；长度文本不是数字是在调用处的 ORA-06502 "character to number conversion error"。
- **SEED** 有两个重载：数字和至多 2000 字节的文本。同一粒种子得到同一序列；`SEED(1.5)` 是 `SEED(2)`（四舍五入）；文本按字符播种。超过 2000 字节的文本是 SYS.DBMS_RANDOM 第 26 行的 ORA-06502 "character string buffer too small"。`INITIALIZE(n)` 播种并与 `SEED(n)` 得到相同序列；`TERMINATE` 之后生成器在下次调用时自行初始化。
- **编译错误**，均在调用处报 "Statement ignored"：参数个数或类型不对在名字处报 PLS-00306（只有一个参数的 VALUE、NORMAL(1)、RANDOM(1)、STRING(TRUE, 2)、SEED(TRUE)、TERMINATE(1)）；`SEED(NULL)` 两个重载都匹配，在名字处报 PLS-00307；把 SEED 当函数调用在名字处报 PLS-00222；DBMS_RANDOM 没有的名字在组件处报 PLS-00302。作为语句调用时，VALUE 报 PLS-00306，NORMAL、RANDOM 和 STRING 以其名字报 PLS-00221。表达式中不加括号时，VALUE、NORMAL 和 RANDOM 是它们的值，STRING 在 STRING 处报 PLS-00306，SEED 在 SEED 处报 PLS-00306。
- **尚未实现，予以拒绝：** 其他包；UTL_RAW 和 DBMS_LOB 见下面两节。

<a id="plsql-utl-raw"></a>

## PL/SQL：Oracle Database Free 23.26 上的 UTL_RAW、HEXTORAW 和 RAWTOHEX

解释器遵循 PTR 23 的 UTL_RAW 一章，以及 SQL Language Reference 23 的 HEXTORAW 和 RAWTOHEX 条目。页面没写或写法不同的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/utl_raw.toml，Oracle 也运行。RAW 在 `Value::Text` 中是它的大写十六进制字符（静态 SQL 的 `RAW(n)` 变量，至多 32767 字节）。

- **HEXTORAW(c) 和 RAWTOHEX(r)。** 十六进制数字大小写皆可，奇数长度前补 0（`HEXTORAW('ABC')` 是 0ABC）；空文本或 NULL 得到 NULL；数字或日期按默认文本转换；HEXTORAW 的 RAW 实参原样返回；RAWTOHEX 把文本按其十六进制字符处理（`RAWTOHEX('abc')` 是 0ABC）；命名参数是 `c` 和 `r`。非法十六进制在调用处报 ORA-06502 "PL/SQL: value or conversion error: hex to raw conversion error"，没有 SYS.UTL_RAW 行；RAWTOHEX 超过 16383 字节报 ORA-06502 "character string buffer too small"。`LENGTH(HEXTORAW('A1B2'))` 和 LENGTHB 是 4；UTL_RAW.LENGTH 是 2。
- **与文本互转。** CAST_TO_RAW(c) 取文本在数据库字符集中的字节（UTF-8：'é日' 是 C3A9E697A5），数字和日期按其文本，RAW 按其十六进制字符，NULL 或空得到 NULL。CAST_TO_VARCHAR2(r) 解码 UTF-8（C3A9 是 'é'，保留 NUL 字节）；CAST_TO_NVARCHAR2(r) 解码大端 AL16UTF16。不是合法 UTF-8 或 AL16UTF16 的字节被拒绝（Oracle 的 VARCHAR2 保留不是合法 UTF-8 的字节，UTF-8 的文本装不下）。
- **字节函数。** LENGTH、SUBSTR、REVERSE、0 到 12 个 RAW 的 CONCAT、BIT_AND、BIT_OR、BIT_XOR、BIT_COMPLEMENT、COMPARE、COPIES、OVERLAY、TRANSLATE、TRANSLITERATE 和 XRANGE 按该章的页面。
  - SUBSTR：负的 pos 从末尾算，0 当作 1，pos 和 len 四舍五入；pos 越界，或 len 为 0、负数或超过剩余长度，在第 380 行报 VALUE_ERROR。REVERSE 的 NULL 或空在第 307 行。
  - CONCAT 忽略 NULL 和空的项，什么都不剩时得到 NULL，超过 32767 字节是第 216 行的 ORA-06502 "raw variable length too long"。BIT_AND、BIT_OR 和 BIT_XOR 取较长实参的长度并复制其尾部；有一个 NULL 或空实参就得到 NULL。BIT_COMPLEMENT 对每个字节取反。
  - COMPARE 用 pad 的第一个字节（默认 00）填充，返回 0 或第一个不同处从 1 开始的位置；NULL 和空长度为 0。COPIES 把 n 按远离零的方向四舍五入；n 小于 1 或超过 32767 字节在第 290 行，n 超出 32 位是带第 290 行的 ORA-01426。
  - TRANSLATE 按字节在 from_set 中第一次出现的位置映射，对应位置没有 to_set 字节的删除，其余复制；r、from_set 或 to_set 为 NULL 或空在第 258 行。TRANSLITERATE 保持长度，from_set（默认 00 到 FF）中没有对应 to_set 字节的字节替换为 pad 的第一个字节（默认 00），r 为 NULL 或空在第 269 行。
  - OVERLAY 用 pad 的第一个字节（默认 00）把 target 填充到 pos-1 和 pos-1+len，写入 overlay 的前 len 个字节（不够时用该字节填充），pos（默认 1）和 len（默认 overlay 的长度）四舍五入；overlay 为 NULL 或空、target 为 NULL、pos 小于 1、len 小于 0 或结果超过 32767 在第 281 行。XRANGE 给出从 start_byte（默认 00）到 end_byte（默认 FF）的首字节闭区间，从 FF 回绕到 00。
- **二进制转换。** CAST_FROM_BINARY_INTEGER 和 CAST_TO_BINARY_INTEGER：BIG_ENDIAN 是 1，LITTLE_ENDIAN 是 2，MACHINE_ENDIAN 是 3（这里是 little endian）；数字按远离零的方向四舍五入；CAST_TO 接受 1 到 4 个字节（更多在第 406 行）并在高位字节补 0；endianess 不在 1 到 3 是第 416 行和第 406 行；CAST_FROM 的值超出 32 位在调用处是 ORA-01426；数字、RAW 或显式 endianess 为 NULL 得到 NULL。
  - CAST_FROM_NUMBER 使用 NUMBER 的二进制形式（0 是 80，1 是 C102，-1 是 3E6466，123.45 是 C202182E，-123.45 是 3D644E3866）；CAST_TO_NUMBER 遇到不是 NUMBER 的字节在第 388 行。
  - CAST_FROM_BINARY_FLOAT 和 CAST_FROM_BINARY_DOUBLE 是值的 IEEE 位；CAST_TO_BINARY_FLOAT 和 CAST_TO_BINARY_DOUBLE 取前 4 或 8 个字节（更少分别在第 426 和 446 行），给出转成 NUMBER 后 TO_CHAR 给出的十进制（1.5、.100000001、.10000000000000001）；FROM 的 endianess 不在 1 到 3 分别在第 436 和 456 行。从字节得到的 NaN 和无穷被拒绝。
- **CONVERT(r, to_charset, from_charset)。** AL32UTF8 或 UTF8、WE8ISO8859P1 和 US7ASCII：WE8ISO8859P1 中的 E9 在 AL32UTF8 中得到 C3A9，反过来也一样；未知字符集是第 327 行的 ORA-06502；其他字符集被拒绝。
- **编译错误**，都在语句（调用开始）处带 "Statement ignored"：UTL_RAW 没有的名字（CAST_FROM_RAW）在组件处报 PLS-00302；参数个数或族不对在调用处报 PLS-00306，每个错误的定位参数一次，错误的命名参数一次；同一命名参数两次在调用处报 PLS-00703；命名参数之后的位置参数在实参处报 PLS-00312；包作为值报 PLS-00226；包或函数作为语句以最后一个名字报 PLS-00221；RAWTOHEX 的参数是数字、或无实参的 HEXTORAW 报 PLS-00306。
- **拒绝：** 不是 UTF-8 的字节的 CAST_TO_VARCHAR2，奇数或不合法的 AL16UTF16 的 CAST_TO_NVARCHAR2，NaN 或无穷的 BINARY_FLOAT 和 BINARY_DOUBLE 值，以上以外的字符集，以及作为 CAST_FROM_BINARY_FLOAT 和 CAST_FROM_BINARY_DOUBLE 参数的 BINARY_FLOAT 或 BINARY_DOUBLE 值。

<a id="plsql-session-functions"></a>

## PL/SQL：Oracle Database Free 23.26 上的 USER、UID、SYS_CONTEXT 和 SYS_GUID

解释器遵循 SQL Language Reference 23 第 7 章的 USER、UID、SYS_CONTEXT（及其 Table 18 “USERENV Parameters”）和 SYS_GUID 条目。页面没写的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/session.toml，Oracle 也运行；`database = true` 的用例还让解释器连着数据库运行。

- **值。** 有数据库时解释器向它查询（`SELECT USER FROM DUAL`、`UID`、`RAWTOHEX(SYS_GUID())`、`SYS_CONTEXT(:1, :2)`）。没有时取 `[database.session]`（input.md）。只推出两个值，因为手册说的是同一个用户：SESSION_USER 就是 USER，SESSION_USERID 就是 UID（Table 18 的 “The name of the session user (the user who logged on)” 和 “The identifier of the session user”；USER 和 UID 指的就是会话用户）。其他参数都不推出：CURRENT_USER 和 CURRENT_SCHEMA 在定义者权限的单元中和 ALTER SESSION 之后会变，没有页面说它们等于会话用户。
- **USERENV 的参数。** Table 18 的名字逐一实测：接受 91 个。CURRENT_SQLn 是 CURRENT_SQL1 到 CURRENT_SQL7（0 和 8 是 ORA-02003）。表中的 CONNECTION_CLASS 在 23.26.4 上是 ORA-02003。其他名字都是 ORA-02003 “invalid USERENV attribute”，没有长度时带 `ORA-06512: at "SYS.STANDARD", line 476`，有长度时是 line 544。属性不去空格（`' CURRENT_SCHEMA '` 是 ORA-02003），大小写无关。
- **命名空间。** USERENV 大小写皆可；在数据库中，`' USERENV '` 和没有上下文的命名空间得到 NULL。没有数据库时其他命名空间被拒绝：它们的上下文是在数据库中创建的。
- **长度**（第三个参数，默认 256 字节）：
  - 最先转换：`SYS_CONTEXT(NULL, 'X', 'x')` 和 `SYS_CONTEXT('USERENV', 'NOPE', 'x')` 都是 ORA-01722。
  - ORA-01722 指出一个字符：`'x'` 指 x，`2.6` 指小数点，`'3 '` 指空格；超过 32 位的数指它的第一个字符（`'2147483648'` 指 2，`1e10` 指 1）。前面的空格和符号可以接受（`' 3'`、`'+3'`）。消息是 `ORA-01722: unable to convert string value containing 'c' to a number: `，末尾有一个空格，接着是 `ORA-03302: (ORA-01722 details) invalid string value: t`，然后是 SYS.STANDARD 的 line 544。SQLERRM 只有第一行。
  - NULL 得到 NULL。1 到 4096 保留那么多字节；0、负数和 4097 得到 NULL。手册说范围是 1 到 4000，其他值用默认值；23.26.4 的 PL/SQL 不是这样。
  - 命名空间或属性为 NULL 时得到 NULL，但在长度转换之后。
- **SYS_GUID** 是 16 字节的 RAW：`RAW(16)` 变量的 `LENGTH(v)` 是 32，即其十六进制字符数。放入 VARCHAR2 是 32 个十六进制字符；放入 `RAW(15)` 是 ORA-06502 “raw variable length too long”；放入 NUMBER、DATE 或 CLOB 是 PLS-00382。
- **编译错误**，都在语句处带 “Statement ignored”：
  - 在名字处报 PLS-00306：USER、UID 或 SYS_GUID 带实参；SYS_CONTEXT 带一个或四个实参、带 BOOLEAN、不带括号，或用 `length =>`（只能命名 `namespace =>` 和 `attribute =>`，顺序任意）。
  - 它们作为语句是 PLS-00221；`USER := 'x'` 是 PLS-00321；UID 放入 DATE、SYS_CONTEXT 放入 BOOLEAN 是 PLS-00382。
  - 单独的 SESSION_USER 和 CURRENT_SCHEMA 是 PLS-00201：它们是参数，不是函数。
  - 名为 USER 的局部变量遮蔽该函数。STANDARD.USER 和 SYS.STANDARD.USER 是该函数。
- **运行时：** USER 放入 NUMBER 是 ORA-06502 “character to number conversion error”，放入太短的 VARCHAR2 是 “character string buffer too small”。

<a id="plsql-time-zones"></a>

## PL/SQL：Oracle Database Free 23.26 上的时区

解释器遵循 SQL Language Reference 23（"SQL LR"）：Datetime and Interval Data Types（2-18 至 2-21）、Datetime/Interval Arithmetic（Table 2-5，2-23）、Datetime Expressions（AT TIME ZONE）、TIMESTAMP Literals（2-67）、格式元素 TZH、TZM、TZD、TZR（Table 2-18，2-97 至 2-100）和 EXTRACT（7-220）；第 7 章的 CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP、SESSIONTIMEZONE、DBTIMEZONE、TZ_OFFSET、FROM_TZ 和 SYS_EXTRACT_UTC；以及 PL/SQL Language Reference 23 第 3 章。手册没写的，是在 Oracle AI Database 26ai Free 23.26.4 上实测的（2026-12-21），包括新会话以及 `ALTER SESSION SET TIME_ZONE = '+02:00'` 和 `'-03:30'` 之后。用例在 crates/cobaltite-plsql/tests/cases/timezone.toml（Oracle 也运行）和 crates/cobaltite-plsql/tests/sessions.rs（`+02:00` 和 `-03:30` 的会话）。

- **会话的时区。** 新会话的 SESSIONTIMEZONE 和 DBTIMEZONE 都是 `+00:00`。块的文本含时区字样时，解释器从数据库各读一次；没有数据库时二者都是 `+00:00`。会话设成别的偏移时也会读到。
- **只做偏移；区域名需要数据库的时区文件，解释器没有。**
  - Oracle Database Free 23.26.4 有 `timezlrg_46.dat`（版本 46，`V$TIMEZONE_FILE`）。
  - 实测：`TIMESTAMP '2024-07-10 03:30:00 US/Eastern'` 的 TZH:TZM 为 `-04:00`、TZD 为 `EDT`、TZR 为 `US/EASTERN`，`TZ_OFFSET('US/Eastern')` 在 2026-12-21 是 `-05:00`：区域的偏移取决于那个文件，哪些名字存在也取决于它（`TZ_OFFSET('Foo/Bar')` 是 ORA-01882）。
  - 所以解释器在需要偏移的地方拒绝区域（以字母开头的时区文本）：TIMESTAMP 字面量、转成 TIMESTAMP WITH TIME ZONE 的文本、FROM_TZ、TZ_OFFSET、AT TIME ZONE，以及会话或数据库时区为区域时（SESSIONTIMEZONE 和 DBTIMEZONE 本身仍返回其文本）。拒绝时给出原因。
- **字面量的偏移：** `[+|-]h:m`，时和分各一到两位，从 `-15:59` 到 `+15:00`；其他都是 TIMESTAMP 处的 PLS-00166（`+05`、`05:00`、`+05:60`、`+001:00`、`+16:00`）。不加空格的 `TIMESTAMP '2024-01-01 00:00:00+5:3'` 是 `+05:03`；`-00:00` 是 `+00:00`。
- **文本的偏移**（TZ_OFFSET、FROM_TZ、AT TIME ZONE 对每个文本结果相同）：
  - 接受：前导空格、可有可无的符号、空格、小时、空格、冒号和分钟，时和分的位数不限：`05:00`、` +05:00`、`+ 05:00`、`+05 :00`、`+001:00` 都是偏移，`5:3` 是 `+05:03`，`0:30` 是 `+00:30`，`12:5` 是 `+12:05`，`-0:0` 是 `+00:00`。TZ_OFFSET 写成 `+05:00` 的形式。
  - 错误：小时大于 15 是 ORA-01874（`+16:00`）；分钟大于 59、正的 15 时分钟大于 0、或缺分钟是 ORA-01875（`+15:01`、`15:01`、`+5:`；`-15:59` 可以）；分钟后还有字符是 ORA-01878（`+05:00 `、`+05:00:00`、`+05:30x`）；只有小时没有冒号是 ORA-01861（`5`、`+5`，以及数字：`TZ_OFFSET(1)`、`a AT TIME ZONE 1`）；既不以符号、数字也不以字母开头是 ORA-01882（`*`、`:30`）。
  - 其他形式未实测，拒绝。
- **值与精度。**
  - TIMESTAMP WITH TIME ZONE 保存钟面时间和偏移；TIMESTAMP WITH LOCAL TIME ZONE 保存 UTC 时刻，按会话时区显示；TIMESTAMP 只保存钟面时间。
  - 变量写出其精度的位数（TIMESTAMP(3) WITH TIME ZONE 变量写三位，它 CAST 成 VARCHAR2 也是三位）；表达式写九位（和、函数、AT TIME ZONE、CAST 成日期时间、带或不带时区的字面量）。TO_CHAR 中不带数字的 FF 写九位，不带格式的 TO_CHAR 写该值的位数。值按目标变量的精度舍入。
  - 各种 TIMESTAMP(0) 都不写小数点（`01-JAN-24 12.00.01 AM`、`... AM +03:00`）。
  - TIMESTAMP WITH TIME ZONE 的默认格式是 NLS_TIMESTAMP_TZ_FORMAT `DD-MON-RR HH.MI.SSXFF AM TZR`；TIMESTAMP WITH LOCAL TIME ZONE 和 TIMESTAMP 用 `DD-MON-RR HH.MI.SSXFF AM`，WITH LOCAL TIME ZONE 是会话的钟面时间。
- **转换。**
  - TIMESTAMP WITH TIME ZONE := DATE 或 TIMESTAMP：取钟面时间和会话偏移；:= TIMESTAMP WITH TIME ZONE 保留偏移；:= TIMESTAMP WITH LOCAL TIME ZONE 取会话的钟面时间和偏移。
  - TIMESTAMP := TIMESTAMP WITH TIME ZONE 取其钟面时间；:= TIMESTAMP WITH LOCAL TIME ZONE 取会话的钟面时间。DATE 同样取钟面时间。
  - TIMESTAMP WITH LOCAL TIME ZONE := DATE 或 TIMESTAMP：取会话时区中的时刻；:= TIMESTAMP WITH TIME ZONE 取其偏移的时刻。
  - 文本转成 TIMESTAMP WITH TIME ZONE 按 `DD-MON-RR HH.MI.SSXFF AM TZR` 读，没有时区时取会话的（`-03:30` 的会话中得 `-03:30`）。文本转成 TIMESTAMP WITH LOCAL TIME ZONE 按 TIMESTAMP 的格式、在会话时区中读；带时区是 ORA-01830，CAST 也一样。
- **比较与运算。**
  - DATE、TIMESTAMP、TIMESTAMP WITH TIME ZONE、TIMESTAMP WITH LOCAL TIME ZONE 两两比较都按时刻，DATE 或 TIMESTAMP 按会话时区（`+00:00` 的会话中 `2024-03-10 01:30:00 +05:30` = `TIMESTAMP '2024-03-09 20:00:00'`）。
  - 文本与 TIMESTAMP WITH TIME ZONE 比较时按它的默认格式读（`TIMESTAMP '...' +05:30 = '10-MAR-24 01.30.00.000000 AM +05:30'`）；与 TIMESTAMP WITH LOCAL TIME ZONE 比较时按转成它的方式读（`+02:00` 的会话中，01:30 UTC 的 `l` 与 `'10-MAR-24 03.30.00.000000 AM'` 相等）。
  - TIMESTAMP WITH TIME ZONE 加减区间保留其时区，TIMESTAMP WITH LOCAL TIME ZONE 保留其类型；TIMESTAMP 加天数得钟面日期的 DATE（`2024-03-10 01:30 +05:30` 加 1 是 `11-MAR-24`）。
  - 两个日期时间的差是它们时刻的 INTERVAL DAY TO SECOND（钟面时间相同、`a` 在 `+05:30`、`l` 在 `+00:00` 时，`a - l` 是 `-000000000 05:30:00.000000000`；`-03:30` 的会话中 `l - t` 是 `-000000000 03:30:00.000000000`）。
- **函数。**
  - SESSIONTIMEZONE、DBTIMEZONE、SYSDATE、CURRENT_DATE、CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP 不带参数，可以带空括号（`SESSIONTIMEZONE()` 和 `DBTIMEZONE()` 能编译）；PL/SQL 中 `CURRENT_TIMESTAMP(3)` 是函数名处的 PLS-00306。CURRENT_TIMESTAMP 是会话时区的 TIMESTAMP WITH TIME ZONE，LOCALTIMESTAMP 是 TIMESTAMP，SYSTIMESTAMP 是 TIMESTAMP WITH TIME ZONE，都是九位。
  - SYSDATE 和 SYSTIMESTAMP 取数据库服务器操作系统的时钟和时区，而不是 DBTIMEZONE；CURRENT_DATE、CURRENT_TIMESTAMP 和 LOCALTIMESTAMP 是同一时刻在会话时区中的值（SQL Language Reference 19，第 7 章）。解释器每次都向数据库查询；没有数据库时取本机时钟，时区为 `+00:00`。返回的不是带偏移的时间时，予以拒绝。测试：`the_time_is_that_of_the_system_of_the_database`，以及在 Oracle 上的 `the_time_of_the_interpreter_is_that_of_the_database`。
  - 块中名为 SYSDATE 的变量或子程序优先于该函数。带前缀 STANDARD 或 SYS.STANDARD 时是该函数。
  - FROM_TZ(timestamp, zone) 给出该偏移的 TIMESTAMP WITH TIME ZONE，钟面时间取自参数（WITH TIME ZONE 用它自己的，WITH LOCAL TIME ZONE 用会话的，文本按 TIMESTAMP 的格式）。
  - SYS_EXTRACT_UTC(datetime) 给出该时刻的 TIMESTAMP（九位）；DATE 或 TIMESTAMP 按会话时区，文本按 WITH TIME ZONE 的默认格式。
  - TZ_OFFSET(zone) 返回偏移文本。
  - TZ_OFFSET、FROM_TZ、SYS_EXTRACT_UTC 的参数为 NULL 时得 NULL，`NULL AT TIME ZONE '+01:00'` 和 AT TIME ZONE NULL 也是 NULL。
  - AT TIME ZONE 给出该时区中同一时刻的 TIMESTAMP WITH TIME ZONE，DATE 或 TIMESTAMP 按会话时区；AT LOCAL 是会话时区。`-03:30` 的会话中：`2024-03-10 01:30:00` 的 `t AT TIME ZONE '+01:00'` 是 `06:00 +01:00`，`a AT TIME ZONE SESSIONTIMEZONE` 是 `-03:30` 的 `a`，`a AT TIME ZONE DBTIMEZONE` 在 `+00:00`。
  - AT TIME ZONE 的编译错误，位于表达式处：数字或 BOOLEAN 的时区是 PLS-00306 "wrong number or types of arguments in call to 'SYS_AT_TIME_ZONE'"，文本是 PLS-00307 "too many declarations of 'SYS_AT_TIME_ZONE' match this call"。
- **EXTRACT。**
  - TIMESTAMP WITH TIME ZONE 的 YEAR 到 SECOND 是 UTC 时刻的字段（`2024-03-01 01:30:00 +05:30` 的月是 2、日是 29、时是 20）；TIMEZONE_HOUR 和 TIMEZONE_MINUTE 是它偏移的两段，都带符号（`-03:30` 为 `-3` 和 `-30`）；TIMEZONE_REGION 和 TIMEZONE_ABBR 是 `UNKNOWN` 和 `UNK`。
  - TIMESTAMP WITH LOCAL TIME ZONE 的字段是会话的钟面时间和偏移（`+02:00` 的会话中，01:30 UTC 的 TIMEZONE_HOUR 为 2、HOUR 为 3）。
  - TIMESTAMP 或 DATE 的 TIMEZONE_* 字段是字段处的 PLS-00656 "field 'TIMEZONE_HOUR' not available in input argument"，LOCALTIMESTAMP 也是。
- **TO_CHAR。**
  - TIMESTAMP WITH TIME ZONE：TZH 写符号和两位小时（`+05`、`-03`、`-00`），TZM 写两位分钟、不带符号，TZR 写偏移 `+05:30`，TZD 什么也不写。
  - TIMESTAMP WITH LOCAL TIME ZONE：TZR 写会话偏移，TZD 什么也不写；TZH 和 TZM 是 ORA-01821。
  - TIMESTAMP：TZR 不论会话时区都写 `+00:00`，TZD 什么也不写；TZH 和 TZM 是 ORA-01821。DATE 的四个都是 ORA-01821。
  - 日期时间格式中的竖线 `|` 什么也不是，TO_CHAR 和 TO_DATE 都一样（`'MI|SS'` 写 `3000`）；其他非字母的 ASCII 字符原样写出。
- **CAST。** DATE、TIMESTAMP、TIMESTAMP WITH TIME ZONE、TIMESTAMP WITH LOCAL TIME ZONE 和文本之间按上面的转换。CAST 到操作数自身的类型（TIMESTAMP WITH TIME ZONE 到 TIMESTAMP WITH TIME ZONE、TIMESTAMP 到 TIMESTAMP）是操作数处的 PLS-00382；CAST 的类型带精度（`TIMESTAMP(3) WITH LOCAL TIME ZONE`）是 PLS-00103。
- **ROUND 和 TRUNC** 对 TIMESTAMP WITH TIME ZONE 或 WITH LOCAL TIME ZONE 返回钟面日期的 DATE（`2024-03-01 01:30 +05:30` 的 TRUNC 是 01-MAR-24，而它的 UTC 时刻在二月）。
- **TIMESTAMP(10) WITH TIME ZONE** 是精度处的 PLS-00260 "Datetime/Interval constraints must be in range (0 .. 9)"。
- **拒绝：** 时区区域名（如上，带原因），以及未实测的偏移文本形式。

<a id="plsql-dbms-lob"></a>

## PL/SQL：Oracle Database Free 23.26 上的 DBMS_LOB

解释器按 PL/SQL Packages and Types Reference 23（"PTR"）的 DBMS_LOB 一章，处理块内部的临时 LOB。该章没写或写法不同的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/dbms_lob.toml。

- **块中的 LOB。** CLOB、BLOB、NCLOB 或 BFILE 变量是定位符；未初始化时为 NULL。解释器把内部 LOB 的内容直接放在变量里（BLOB 的字节，CLOB 或 NCLOB 的字符），所以它有的 LOB 是块自己创建的。
  - CREATETEMPORARY 在 CLOB、BLOB 或 NCLOB 变量中建立空的临时 LOB，替换变量原来的值（即使原来的 LOB 已打开）。cache 是 BOOLEAN：NULL 是 ORA-06502，无详细信息。dur 是 SESSION（10）或 CALL（12），默认 SESSION；其他值在位置 3 报 ORA-21560，dur 为 NULL 报 ORA-06502。
  - CLOB 或 NCLOB 变量接受 VARCHAR2 或文本字面量，作为其字符的临时 LOB（`c := 'abc'`）；BLOB 变量接受 RAW（`b := HEXTORAW('0AFF')`）。反过来，CLOB 或 NCLOB 可以放入文本，BLOB 可以放入 RAW，作为 IN、OUT、IN OUT 参数的实参和函数值时也一样（PL/SQL User's Guide 10.2，表 3-1，"Implicit Conversions"；每一对都已实测）。BLOB 与文本之间是 PLS-00382。
    - 超过 32767 字节的值是不带详细信息的 ORA-06502；更短但放不下的值带有详细信息 "character string buffer too small"，RAW 则是 "raw variable length too long"。
    - NULL 和 EMPTY_CLOB() 作为文本是 NULL。空的临时 LOB 是没有字符的文本：在 VARCHAR2 中是 NULL，在 CHAR(n) 中是空格。
    - 被 FREETEMPORARY 释放的 LOB 在这里是 ORA-22275 "invalid LOB locator specified"。
    - `||` 的任一侧是 CLOB 时得到一个新的临时 CLOB，可以超过 32767 字节（SQL Language Reference 19 第 4 章 Concatenation Operator）。有 NCLOB 或国家字符集文本时结果是 NCLOB（第 7 章 CONCAT，"equivalent to the concatenation operator"）。没有字符的 CLOB 与 NULL 连接得到长度为 0 的 CLOB，不是 NULL；已释放的 CLOB 是 ORA-22275。
    - `||` 旁的 CLOB 或 NCLOB 为 NULL 时，结果是另一个操作数。其类型仍是 CLOB，所以不能用在 CLOB 不能转换的地方，如赋给 NUMBER。
    - `||` 得到的 CLOB 以及任何 CLOB，都可以用在需要 VARCHAR2 的地方：DBMS_OUTPUT.PUT_LINE（PL/SQL Language Reference 19 第 9 章 Example 9-16）、RAISE_APPLICATION_ERROR 的消息、UTL_RAW.CAST_TO_RAW、HEXTORAW、DBMS_RANDOM 的 SEED 和 STRING、游标的参数和集合的元素。BLOB 可以用在需要 RAW 的地方，也包括 RAWTOHEX，最多 16380 字节（PL/SQL Language Reference 19 第 2 章）。
    - EXECUTE IMMEDIATE 和 OPEN FOR 接受 CLOB 和 NCLOB，也可以超过 32767 字节（PL/SQL Language Reference 19 第 14 章）。已释放的是 ORA-22275。
    - EMPTY_CLOB() 和 EMPTY_BLOB() 是不为 NULL 的 LOB。在 DBMS_LOB 中其长度为 0，也没有打开；要修改它的子程序是 ORA-22275，以 LOB_READWRITE 执行的 OPEN 也是；CLOSE 是 ORA-22289，READ 是 ORA-01403。只读的 OPEN 和 CREATETEMPORARY 接受它，FREETEMPORARY 则使它保持不变。
    - TO_CLOB 和 TO_NCLOB 接受文本、数值、日期、RAW（得到其十六进制字符）、CLOB 或 NCLOB，TO_BLOB 接受 RAW、十六进制字符的文本或 BLOB。结果是新的 LOB，参数为 NULL 时是 NULL（SQL Language Reference 19 第 7 章）。CLOB 的 TO_CLOB 和 NCLOB 的 TO_NCLOB 保留参数的打开状态，其他的没有打开。BOOLEAN 是 PLS-00306，TO_BLOB 的 CLOB 或数值也是。
    - 没有字节的 BLOB 的 RAWTOHEX 是 NULL。
    - LENGTH 和 INSTR 接受 CLOB 或 NCLOB，INSTR 的子串也可以是 CLOB，均按字符计数（SQL Language Reference 19 第 7 章）。U+FFFF 以上的字符算两个。空 CLOB 的 LENGTH 是 0，BLOB 的是字节数。INSTR 的位置为 0 时结果是 0，出现次数小于 1 是 ORA-01428，参数为 NULL 时是 NULL，BLOB 是 PLS-00306。已释放的 LOB 是 ORA-22275。
    - CLOB 或 NCLOB 按数据库字符集中的非补空格文本比较（SQL Language Reference 19 第 3 章 Comparison Operators、LIKE Operator；PL/SQL Language Reference 19 第 3 章 Comparison Operators）。在 Oracle Database Free 23.26.4 上实测：
      - 与 CHAR、VARCHAR2、NVARCHAR2、CLOB 或 NCLOB 比较：`C = 'banana'` 为 TRUE，`C = 'banana '` 为 FALSE，`C < 'c'` 为 TRUE，`Q = 'abc'` 为 TRUE，两个空定位符相等。IN、BETWEEN、LIKE（值或模式）和 CASE 的选择器也这样比较。NULL 定位符或 NULL 字面量得到 NULL，已释放的 LOB 是 ORA-22275。
      - 比较运算符把 RAW 当作其十六进制字符、把 ROWID 当作其字符（PL/SQL User's Guide 10.2 表 3-1）：对 CLOB `'41'`，`C = HEXTORAW('41')` 为 TRUE。
      - 与数字、BOOLEAN、BLOB、DATE、TIMESTAMP、INTERVAL、游标变量、记录或集合比较时，比较运算符在运算符处报 PLS-00306。
      - 在 IN、BETWEEN 和 CASE 中，CLOB 只能与文本、CLOB 或 NCLOB 一起。任一侧是其他类型（包括 RAW 和 ROWID）时，IN 和 NOT IN 是 PLS-00383，BETWEEN 是 PLS-00392，CASE 表达式和 CASE 语句是 PLS-00615，都在第一个值或选择器开始处，消息中有它的文本（`C`、`1`、`(C)`、`||(C, 1)`、`UPPER(C)`）。列表中有一个这样的元素就够了：`C IN ('1', TRUE)`。
      - 第一个值是数字或文本、另一侧是 BOOLEAN 时，错误相同：`1 IN (TRUE)`、`V BETWEEN TRUE AND '1'`。BOOLEAN 是第一个值、另一侧是 NUMBER 或 VARCHAR2 时，Oracle 转换后比较（`TRUE IN (1)` 为 TRUE），这种情况尚未实现，被拒绝；另一侧是 PLS_INTEGER 或 BINARY_DOUBLE 变量时，错误相同。
      - LIKE 的任一侧都把数字、日期、INTERVAL、RAW 和 ROWID 当作其文本，与 VARCHAR2 一起时也是如此：对 CLOB `'1'`，`C LIKE 1` 为 TRUE；与 BINARY_DOUBLE 则为 FALSE，因为其文本是 1.0E+000。BOOLEAN、BLOB、BFILE 和游标变量是 PLS-00306（call to 'LIKE'）。
      - 没有实测、在块运行之前就拒绝的是：在 IN、BETWEEN 和 CASE 中，记录或集合与 CLOB 或 BOOLEAN 一起；以及记录或集合的 LIKE。
    - 字符函数接受 CLOB 或 NCLOB，支持 LOB 的函数返回 LOB（SQL Language Reference 19 第 7 章）。实测：
      - UPPER、LOWER、NLS_UPPER、NLS_LOWER、SUBSTR、REPLACE、TRIM、LTRIM、RTRIM、LPAD、RPAD、CONCAT、REGEXP_SUBSTR 和 REGEXP_REPLACE 返回同种 LOB。CONCAT 就是 `||`，与 NCLOB 或国家字符集文本连接时返回 NCLOB。
      - 没有字符的 LOB 结果是空 LOB，不是 NULL：`UPPER(EMPTY_CLOB())`、对空格的 TRIM、`REPLACE(C, 'banana', '')` 和超出末尾的 SUBSTR 长度为 0。SUBSTR 的长度小于 1 时是 NULL，NULL CLOB 的函数也是 NULL。
      - CLOB 和 NCLOB 的 UPPER 和 LOWER 使用国家字符集的大小写映射：CLOB `'ɐ'` 的 UPPER 是 `'Ɐ'`，而 VARCHAR2 `'ɐ'` 的 UPPER 是 `'ɐ'`。
      - TO_CHAR (character)、INITCAP、NLS_INITCAP、TRANSLATE、SOUNDEX、COMPOSE、DECOMPOSE、NLSSORT、GREATEST 和 LEAST 先把 CLOB 转换成 VARCHAR2，超过 32767 字节时是 ORA-06502（实测了 TO_CHAR、INITCAP、NLS_INITCAP、TRANSLATE、SOUNDEX、GREATEST 和 LEAST；其余依据同样的转换，PL/SQL User's Guide 10.2 表 3-1）。NCLOB 的 INITCAP、NLS_INITCAP、TRANSLATE、SOUNDEX、COMPOSE 和 DECOMPOSE 得到国家字符集文本（`'Robert'` 的 `LENGTHB(TRANSLATE(Q, 'R', 'S'))` 是 12）。CLOB 与数字的 GREATEST 和 LEAST 是 PLS-00306。
      - SUBSTR 把 U+FFFF 以上的字符算作两个，与 LENGTH 和 INSTR 相同。只取其前一半时（`'a😀b'` 的 `SUBSTR(G, 2, 1)`）长度为 0。
      - ASCII 接受 CLOB 或 NCLOB。已释放的 CLOB 是 ORA-22275，但 REGEXP_COUNT 得到 NULL。
      - 作为未实测拒绝：以其他方式切开 U+FFFF 以上字符的 SUBSTR，或从第一个字符之前开始的 SUBSTR；对没有字符的 LOB、到小于 1 或超过 1000000 个字符的 LPAD 和 RPAD；CLOB 与日期的 GREATEST 和 LEAST；已释放 CLOB 的其他 REGEXP 函数。ASCII 以外字符的 LPAD 和 RPAD 与文本一样拒绝。
    - LENGTHC、LENGTH2、LENGTH4、INSTRC、INSTR2、INSTR4、SUBSTRC、SUBSTR2 和 SUBSTR4 接受 CLOB，与其页面的例外相反（SQL Language Reference 19 第 7 章 LENGTH、INSTR、SUBSTR）。实测：
      - 对 `'a😀b'`，LENGTHC 是 3，LENGTH2 是 4，LENGTH4 是 3；查找 `'b'` 的 INSTRC 是 3，INSTR2 是 4，INSTR4 是 3。`SUBSTRC(C, 1)`、`SUBSTR2(C, 1)` 和 `SUBSTR4(C, 1)` 是 `'banana'`。
      - CLOB 或 NCLOB 的 LENGTHB、INSTRB 和 SUBSTRB 在 AL32UTF8 和 JA16SJIS 中是 ORA-22998。在其他数据库字符集中作为未实测拒绝。
      - BLOB 的 LENGTHB 是其字节数，BLOB 的 LENGTHC 是 PLS-00306。
      - SUBSTRC、SUBSTR2 和 SUBSTR4 先把 CLOB 转换为 VARCHAR2（NCLOB 转换为 NVARCHAR2），结果也是该类型：长于 32767 字节时是 ORA-06502，`SUBSTRC(C, 1, 5)` 也是如此；没有字符时是 NULL。
    - 在 CLOB 不能转换的地方使用 CLOB（PL/SQL User's Guide 10.2 Table 3-1）是编译错误，`||` 和 TO_CLOB 的结果也一样，为 NULL 时也一样：
      - 赋值、默认值、字段、RETURN 和 CAST（如到 NUMBER 或 DATE）在值处报 PLS-00382。
      - 参数、ABS 等函数、IS NAN、AT TIME ZONE、RAISE_APPLICATION_ERROR 的错误号和算术运算是 PLS-00306。算术运算的位置是表达式的开头，包括其括号。
      - FOR 的边界是 PLS-00862。
    - CAST 可以把 CLOB 转换为 VARCHAR2、NVARCHAR2、CHAR 和 CLOB。
    - `||` 旁有 BLOB 时，在表达式的开头报 PLS-00306，为 NULL 时也一样。
    - 尚未实现，予以拒绝：
      - `||` 旁运行前类型未知的 CLOB，如 CASE 的结果。
      - 不带括号的 EMPTY_CLOB 和 EMPTY_BLOB，Oracle 接受这种写法。
      - BLOB 的 TO_CLOB，以及带字符集或 MIME 类型的 TO_CLOB 和 TO_BLOB。
      - 在 DBMS_LOB 中，子程序要修改 LOB 时传入 VARCHAR2 或 RAW 变量；Oracle 会修改该变量。
    - 测试：`tests/cases/lob_functions.toml`、`dbms_lob.toml`、`utl_raw.toml` 和 `dbms_random.toml`。
  - 一个 LOB 变量赋给另一个时，复制它的值、类型（CLOB 和 NCLOB 属于同一种字符类型）以及赋值时的打开状态：打开的 `a` 赋值给 `c` 后 `c` 也是打开的；`b := a` 之后再打开 `a` 或写入 `b` 不影响另一个。BFILE 不能赋值。把 LOB 追加到自己会使其值加倍。
  - FREETEMPORARY 释放临时 LOB；变量不是 NULL（IS NULL 为 FALSE），其定位符失效，GETLENGTH 和 ISOPEN 报 ORA-22275，再次 FREETEMPORARY 什么也不做。
  - 过程收到 NULL 定位符时引发 ORA-06502，详细信息是 "invalid LOB locator specified: ORA-22275"；函数收到 NULL 定位符时返回 NULL，但 ISOPEN(NULL) 是同样的 ORA-06502（实测）。块无法创建 BFILE 定位符，BFILE 的函数返回 NULL。
- **子程序。** 长度、偏移和数量对 BLOB 是字节，对 CLOB 和 NCLOB 是字符；偏移从 1 开始；过程的数值参数为 NULL 时报 ORA-06502，无详细信息。
  - GETLENGTH 返回长度（空临时 LOB 为 0）；ISOPEN 返回 1 或 0；OPEN 的模式为 1（LOB_READWRITE）时以读写方式打开，其他整数（0、2、-1）以只读方式打开且不报错；第二次 OPEN 是 ORA-22293，CLOSE 未打开的 LOB 是 ORA-22289（`perform` 后有两个空格，与 Oracle 的文本相同）。向打开的只读 LOB 写入（WRITE、WRITEAPPEND、APPEND、COPY、ERASE、TRIM）是 ORA-24823。
  - READ 从 offset 读取至多 amount 个单位到缓冲区（BLOB 用 RAW，CLOB 或 NCLOB 用 VARCHAR2；RAW 与 VARCHAR2 之间的隐式转换适用，BLOB 读入 VARCHAR2 得到十六进制字符），在 amount 中返回实际读到的数量，到 LOB 末尾为止。offset 超过末尾引发 NO_DATA_FOUND，amount 和缓冲区保持原样（手册说 amount 变为 0）。剩余单位多于缓冲区容量时：amount 在 LOB 范围内是 ORA-06502 "character string buffer too small"，超过 LOB 末尾是位置 2 的 ORA-21560；剩余单位能放入缓冲区时，超过末尾的 amount 也能把它们全部读出而不报错。
  - WRITE 在 offset 写入缓冲区中的 amount 个单位（amount 不能超过缓冲区，即缓冲区的长度），超过当前末尾时用空格（CLOB、NCLOB）或零字节（BLOB）填充空隙并延长 LOB；WRITEAPPEND 在末尾追加 amount 个单位。amount 小于 1、大于 32767 或超过缓冲区时是位置 2 的 ORA-21560；offset 小于 1 是位置 3 的 ORA-21560。缓冲区以及 INSTR 的模式，对 CLOB 接受能转换为 VARCHAR2 的值（CLOB、国家字符集文本、数字、日期时间），对 BLOB 接受能转换为 RAW 的值（PL/SQL User's Guide 10.2 Table 3-1）。READ 的 LOB 参数是 IN，所以接受 RAW（作为 BLOB）和文本（作为 CLOB）。READ 到 VARCHAR2、CHAR 和 RAW 以外类型的变量尚未实现。
  - APPEND 追加同类型的整个源 LOB（CLOB 与 NCLOB 视为同类）。COPY 从 src_offset 复制 amount 个单位到 dest_offset，到源末尾时停止且不报错（src_offset 超过源末尾时不复制任何内容），填充目的中的空隙，并按复制前的内容复制，所以同一个 LOB 中重叠的范围能正确复制。
  - ERASE 用空格或零字节覆盖从 offset 起的单位，不缩短 LOB；实际擦除的数量通过 amount 返回。offset 超过末尾时什么也不改，amount 保持原样。TRIM 把 LOB 截到 newlen（0 清空；把空 LOB 截到 0 不报错）；newlen 大于当前长度是 ORA-22926，newlen 为负是位置 2 的 ORA-21560。
  - SUBSTR 从 offset 起返回至多 amount（默认 32767）个单位，CLOB 或 NCLOB 返回 VARCHAR2，BLOB 返回 RAW；参数为 NULL、amount 小于 1 或大于 32767、offset 小于 1 或超过末尾时返回 NULL。INSTR 从 offset 起找 pattern 的第 nth 次出现，返回从 1 开始的位置，找不到为 0；参数或 pattern 为 NULL 或空、offset 或 nth 小于 1 时返回 NULL（不采用 SQL INSTR 的负偏移）；offset 超过末尾返回 0。COMPARE 比较 offset_1 和 offset_2 处至多 amount 个单位，相等返回 0，第一个较小或较大返回 -1 或 1（按第一个不同的单位，较短者较小），定位符或数值为 NULL 或无效（amount 小于 1、offset 小于 1）时返回 NULL。
  - 常量与 PTR 23 的 DBMS_LOB Constants 相同：CALL 12、SESSION 10、LOB_READONLY 0、LOB_READWRITE 1、FILE_READONLY 0、LOBMAXSIZE 18446744073709551615。对有多个重载的 LOB 参数传入无类型的 NULL 是 PLS-00307（GETLENGTH(NULL)、OPEN(NULL, 1)）。
  - 参数范围错误是 ORA-21560 "ORA-21560: argument at position N is null, invalid, or out of range"：READ 的 amount 2、offset 3、缓冲区 2；WRITE 的 amount 2、offset 3；WRITEAPPEND 的 amount 2；ERASE 的 amount 2、offset 3；COPY 的 amount 3、dest_offset 4、src_offset 5；TRIM 的 newlen 2；CREATETEMPORARY 的 dur 3。
- **编译错误**，均在调用处报 Statement ignored：参数个数或类型不对在名字处报 PLS-00306（APPEND 和 COPY 混用 BLOB 与 CLOB、对 BFILE 调 CREATETEMPORARY、LOB 参数传数字）；有多个重载时传入无类型的 NULL 在名字处报 PLS-00307；IN OUT 或 OUT 参数传字面量或常量在字面量处报 PLS-00363（WRITE('abc', ...)、TRIM('abc', ...)）；把函数当语句调在名字处报 PLS-00221，把过程当函数调报 PLS-00222；把包当值在名字处报 PLS-00226；不存在的组件处报 PLS-00302。
- **Pro*COBOL 定位符作为绑定变量。** Pro*COBOL 把块的 SQL-CLOB 定位符宿主变量作为绑定变量，DBMS_LOB 读它的 LOB：在 Oracle Database Free 23.26.4 上实测，`DBMS_LOB.SUBSTR(:L, 10, 1)` 读到 LOB 的文本，SQLCODE 0（Pro*COBOL Programmer's Guide 10.2，6-6，13-5 至 13-8）。解释器予以拒绝，因为定位符的 LOB 是输入描述或数据库的 LOB，不是解释器持有的 LOB；消息说明了这一点并给出第 13-5 至 13-8 页。
- **尚未实现，予以拒绝：** BFILE 定位符（BFILENAME、FILEOPEN、FILECLOSE、LOADFROMFILE 等）、SQL 的持久 LOB 定位符，以及 DBMS_LOB 的其他子程序（ISTEMPORARY、CONVERTTOBLOB、LOADCLOBFROMFILE、GETOPTIONS 等）；调用它们不会报 PLS-00302。

<a id="plsql-records"></a>
## PL/SQL：Oracle Database Free 23.26 上的记录与集合

解释器遵循 PL/SQL Language Reference 23 第 6 章、第 5 章（Using %ROWTYPE），以及第 13、14 章的 Record Variable Declaration、Collection Variable Declaration、Collection Method Invocation、Qualified Expression、%TYPE Attribute、%ROWTYPE Attribute、SELECT INTO Statement、FETCH Statement、RETURNING INTO Clause、BULK COLLECT Clause 各页。页面没有写的，在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20；%ROWTYPE 为 2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/collections.toml、records.toml 和 rowtype.toml 中，Oracle 的结果与每个用例一致。

- **手册之间不一致时，Oracle 与旧版一致。** LR 23 说 DELETE(m, n) 在 "m 和 n 都存在" 时删除 m 到 n 的元素。PL/SQL User's Guide 10.2（Using Collection Methods）说："If m is larger than n or if m or n is null, DELETE(m,n) does nothing"。Oracle 与 10.2 一致：DELETE(-10, 2) 删除元素 1 和 2，DELETE(2, NULL) 什么也不做。
- **方法对 NULL 和非整数下标的处理。**
  - 下标四舍五入：`a(1.6)` 即 `a(2)`，EXISTS(3.6) 即 EXISTS(4)。
  - EXISTS(NULL) 为 FALSE；PRIOR(NULL) 和 NEXT(NULL) 为 NULL；TRIM(NULL)、EXTEND(NULL)、EXTEND(1, NULL)、DELETE(NULL) 什么也不做。
  - 元素为 NOT NULL 的嵌套表，EXTEND 追加一个 NULL 元素。
  - 以 VARCHAR2 为索引的关联数组，`a('')` 会生成一个键，FIRST 把它返回为 NULL。
  - VARCHAR2 键按字节的二进制顺序排列：`' '`、`'10'`、`'5'`、`'A'`、`'a'`。
- **运行时错误。**
  - ORA-06531：null 的 varray 或嵌套表的元素或方法，包括 LIMIT 和 TRIM(0)；EXISTS 为 FALSE。
  - ORA-06532：下标小于 1 或超过 varray 的上限、构造器的元素多于上限、EXTEND 超过上限、EXTEND(n, 0)。
  - ORA-06533：下标超过元素个数、TRIM 的个数多于现有元素、EXTEND(n, i) 中 i 超过元素个数。
  - ORA-01403：已删除的元素、不存在的键、EXTEND(n, i) 中 i 已删除。
  - ORA-06502：NULL 下标是 "NULL index table key value"，键过长是 "associative array key violates its type constraints"，以 PLS_INTEGER 为索引的数组用文本下标是 "character to number conversion error"，TRIM(-1) 和 EXTEND(-1) 没有详细信息。下标 2147483648 是 ORA-01426。
  - 先求值再求下标：`a(5) := 1 / 0` 是 ORA-01476。
- **嵌套表的相等**：元素能两两配对相等时为 TRUE；个数不同，或任何配对都有不相等的一对时为 FALSE；否则为 NULL（"one-to-one correspondence"，SQL Language Reference 23，Comparison Conditions）。null 的嵌套表与任何嵌套表比较都是 NULL。CHAR 元素按补空格比较。
- **记录。**
  - `x := NULL` 使每个字段为 NULL，NOT NULL 字段也是；关联数组字段变空，嵌套表字段变为 null。
  - 记录的关联数组的新元素，字段取其初始值。
  - 限定表达式的值少于字段时，以及 `r()`，其余字段保持初始值。OTHERS 按每个字段转换：有 NUMBER 字段时 `r(OTHERS => 'x')` 是 ORA-06502。
  - %TYPE 继承类型和 NOT NULL，不继承初始值。
- **%ROWTYPE。** LR 23 第 5 章 "Using %ROWTYPE"；第 6 章 "Declaring Items using the %ROWTYPE Attribute"；第 7 章 "Cursor Variables and %ROWTYPE"；第 14 章 "%ROWTYPE Attribute"、"Record Variable Declaration"。Oracle Free 23.26.4 实测（2026-12-21）。
  - 表或视图的 `T%ROWTYPE`、显式游标的 `c%ROWTYPE` 和游标变量的 `v%ROWTYPE` 是记录，其字段的名字和类型来自 `SELECT * FROM T` 或游标查询的列（包括别名）：NUMBER 及其精度和标度，VARCHAR2 和 CHAR 及其长度，DATE，TIMESTAMP 及其小数秒精度，RAW 及其长度，ROWID 和 BOOLEAN（DBMS_SQL 类型代码 180、23、11 和 252，实测）。未知表在表名处是 PLS-00201，然后在第 0 行第 0 列是 `PL/SQL: Compilation unit analysis terminated`；记录没有的字段在该字段处是 PLS-00302，带 Statement ignored。弱 REF CURSOR 或 SYS_REFCURSOR 没有行类型：`v%ROWTYPE` 在变量处是 PLS-00320，并结束编译。
  - 没有数据库时，`SELECT * FROM T` 和游标查询的列来自输入描述中带 `columns` 的答案（input.md，"PL/SQL 解释器"）；没有这样的答案时 %ROWTYPE 带着原因被拒绝。游标的列在第一个需要它的 %ROWTYPE 处描述。
  - 两个 %ROWTYPE 记录或游标 FOR 循环记录，只要字段的种类和顺序相同就兼容，与名字、长度、NUMBER 精度、CHAR 或 VARCHAR2、所在的表无关；相同字段种类的 RECORD 类型也与 %ROWTYPE 兼容，而两个 TYPE RECORD 类型仍然不兼容（LR 23 第 6 章 "Data Type Compatibility"、"Assigning One Record Variable to Another"）。字段数不同，或 NUMBER 与 VARCHAR2 不同，在值处是 PLS-00382，语句开始处带 Statement ignored。
  - SELECT INTO、RETURNING INTO 和 FETCH INTO 按位置把一行放进记录的字段，转换方式与赋值相同；字段数错误和记录与其他目标一起出现的错误见上面静态 SQL 和游标部分。INSERT ... RETURNING 的 DATE 字段按 NLS_DATE_FORMAT 读回。弱游标变量的 FETCH 到记录而行的列数不同时，在 FETCH 所在行是 ORA-06504。
  - ROWID 是独立的类型（2026-12-21 在 Oracle Free 23.26.4 上实测；用例在 rowtype.toml）：ROWID 和 VARCHAR2 可以互相赋值，作为 %ROWTYPE 记录的字段也一样；ROWID 到 RAW 和 RAW 到 ROWID 是 PLS-00382，带 ROWID 字段的 cursor%ROWTYPE 与带 RAW 字段的记录不兼容。
  - SELECT INTO 不相容类型的列，在 SELECT 列表中该列处是 `PL/SQL: ORA-00932: expression is of data type X, which is incompatible with expected data type Y`，带 SQL Statement ignored：ROWID 列到 RAW 字段（RAW 称为 BINARY），RAW 或 NUMBER 到 ROWID，DATE 或 TIMESTAMP 到 NUMBER、RAW 或 ROWID，BOOLEAN 到 DATE 或 RAW。TIMESTAMP 列可以放入 DATE 字段，DATE 列放入 TIMESTAMP 字段时为当天零点。
- **编译错误及 Oracle 报告的位置。**
  - 在方法名处报 PLS-00306：varray 的 DELETE(n)、关联数组的 EXTEND 和 TRIM、表达式中的过程方法、没有下标的 EXISTS。作为语句时报在语句开头；把函数方法当作语句，在那里报 PLS-00221。EXISTS(TRUE) 在表达式开头报 PLS-00306。
  - varray、关联数组、记录、记录的嵌套表的 `=`，在运算符处报 PLS-00306；记录的 IS NULL 在操作数处报。
  - 在值处报 PLS-00382：其他类型的集合或记录、把 NULL 赋给关联数组或 NOT NULL 的元素或字段、标量与集合或记录之间的赋值、BOOLEAN 下标。
  - 在 NOT NULL 元素的构造器中，在 NULL 处报 PLS-00567；上限为 0 时在 VARRAY 处报 PLS-00537；同名的两个字段，在第一个处报 PLS-00410。这些都结束编译。
  - 未知的字段或方法在其处报 PLS-00302；标量的字段在点后的名字处报 PLS-00487，在 %TYPE 中则报在变量处；类型名的字段是 PLS-00330；没有初始值的 NOT NULL 字段是 PLS-00218；同名的两个类型在第二个处报 PLS-00305。
  - 记录的限定表达式：值过多或名字未知，在类型处报 PLS-00306；命名值之后的位置值在其处报 PLS-00312；同一名字两次在类型处报 PLS-00703。
- **拒绝：**
  - 关联数组的 IS NULL，以及集合与 NULL 的 `=`：LR 23 都禁止（"Collection Comparisons"），而 Oracle 接受（关联数组的 IS NULL 为 FALSE）。
  - 标量集合的 `a(1)(1)`，Oracle 报 PLS-00224。
  - 列为 NUMBER、VARCHAR2、CHAR、DATE、TIMESTAMP、RAW、ROWID 或 BOOLEAN 以外的表的 %ROWTYPE，数字或文本放入 BOOLEAN 字段（Oracle 会转换），以及没有带 `columns` 答案时的 %ROWTYPE。
  - 既不是本块的类型、也不在附录 E（PL/SQL Predefined Data Types）中的类型名，它可能是数据库中的类型；不存在时 Oracle 报 PLS-00201。
