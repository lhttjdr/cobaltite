# 查找记录

[English](../evidence.md) · 简体中文 · [日本語](../ja/evidence.md)

文档中说某个页面或手册找不到时，这个文件保存查找的记录：查过的文件夹、镜像和 URL，它们的回应，以及查找的时间。结论在 [compatibility.md](compatibility.md) 和 [compatibility-notes.md](compatibility-notes.md) 中；这里的每一节都由它所属的段落链接过来。

<a id="mf-pointer-dereferencing"></a>

## Micro Focus：Pointer Dereferencing（10.0）

该页面 Pointer Dereferencing（Visual COBOL 10.0 的 GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57）及其示例（GUID-306D5973-D080-423C-BF41-DB8904EA732E）哪里都读不到（2026-12-17）。结论：[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)。

- `reference/micro-focus/` 的 55 个文件夹里都没有，Visual COBOL 和 Enterprise Developer 10.0、11.0 整个日文帮助的目录（`toc.tsv`）里也没有。
- amc 的 VC100、VC110、ED100、ED110 返回 404。
- microfocus.com（www、不带 www 和 origin-www，路径 vc100、vc110、ed100）返回 404 或 444，自动抓取返回 403。
- 10252761.microfocus.com 已无法解析。
- Wayback Machine 对 39 个 URL 都没有存档。
- docs.rocketsoftware.com 没有该页面。
- archive.today 要求验证码，未尝试。

<a id="mf-reserved-words-13-15"></a>

## Micro Focus：级别 13 至 15 的保留字表

找不到 Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0 或 Visual COBOL R1 的表。结论：[compatibility-notes.md，注 5](compatibility-notes.md#note-5)。

2026-12-17 查找过：

- microfocus.com：`documentation/` 下的 `net-express/nx60`、`nx60sp1`、`nx60sp2`、`nx51ws02` 至 `nx51ws06`、`server-express/sx51`、`sx51ws05`、`sx60`、`sx60sp1`、`studio-enterprise-edition/see60`、`visual-cobol/vcr1`、`vcr2`、`reuze/51`、`60`、`60sv` 的 `lhares01.htm` 都返回 404。
- Wayback Machine：`supportline.microfocus.com/documentation/books/` 下的 `nx51ws02` 至 `nx51ws06`、`nx60`、`nx60sp1`、`nx60sp2`、`sx51ws02`、`sx51ws05`、`sx60`、`sx60sp1`、`se60`、`see60`、`studio60`、`vcr1` 至 `vcr3`、`vc20` 至 `vc22`、`ed20`、`ed21`、`mx31` 至 `mx40` 的 `lhares01.htm` 和 `HRLHLHARES01.html` 都没有，其他页面都在的 infocenter `com.microfocus.eclipse.infocenter.studee60ux` 中也没有。
- amc：只有 `ED21`、`ED22`、`ED22U1`、`ED22U2` 和 `ED23`。

2026-12-18 又查了以下各处，都没有找到：

- docs.rocketsoftware.com 上 7.0 至 12.0 共 44 本书的「Resolving conflicts between reserved keywords and data item names」主题，它们给出指南的列表（Visual COBOL 的书）或者没有列表（Enterprise Developer 的书）。
- docs.rocketsoftware.com 没有 7.0 以前的书（其 map 列表），9.0 以后也没有日文的书。
- amc 对 `VC20` 至 `VC23`、`VC22U1`、`VC22U2`、`VCR3`、`VCR4`、`VC2010`、`VC2010R4`、`VC110U1`、`NX60SP1`、`NE60SP1`、`SX60SP1`、`SEE60SP1` 以及 `VC120`、`VC12`、`ED120`、`ED12` 返回 404。
- 在 Wayback Machine 中，microfocus.com/documentation 下的保留字页面只有 Net Express 3.0 和 3.1 以及 Server Express 1.0 和 2.0 的。`supportline.microfocus.com/documentation/books/nx60/` 没有 `lhares01`（其 `lha` 页面只有 `lhacha01`）；`nx60sp1`、`sx60`、`sx60sp1`、`nx51ws05` 和 `sx51ws05` 完全没有 `lh` 页面。
- Studio Enterprise Edition 6.0 SP1 和 SP2 的帮助文件（`SEWin60SP1.chm` 等）在 5 MiB 处被截断，在语言参考之前。
- 6.0 SP1 中 `MF` 指令（其 HRCDRHCDIR4E）的级别只到 12。
- microfocus.com 把文档页面转到 opentext.com。

<a id="mf-reserved-words-server-express"></a>

## Micro Focus：Server Express 4.0 和 5.1 的保留字表

不带服务包的 Server Express 4.0 和 5.1 在这里没有表（2026-12-17）。结论：[compatibility-notes.md，注 5](compatibility-notes.md#note-5)。

- Wayback Machine 在 supportline 和 microfocus.com 上都没有 `sx40`、`sx40sp1`、`sx51` 或 `sx51ws02` 的 `lrares.htm` 或 `lhares01.htm`。
- amc 上，`SE40SP0`、`SE40GA`、`SE51WS2`、`SE60`、`SE60SP1`、`NE50`、`NE51`、`NE60`、`NX60`、`SEE60`、`VCR1` 到 `VCR4` 和 `ED20` 下的 `lhares01.htm`，`SE40`、`SE51`、`SE60` 的 `books/` 下的同名文件，以及 `SE60`、`VCR1`、`ED20` 的 `html/` 下的 `HRLHLHARES01.html` 都返回 404。
- 只有 `SE40`（4.0 SP1）、`SE50` 和 `SE51` 有，即注 5 中说的那些表。

<a id="mf-reserved-words-10-11"></a>

## Micro Focus：10.0 和 11.0 当年的英文保留字表

没有找到 10.0 或 11.0 当年的英文表（2026-12-18）。结论：[compatibility-notes.md，注 5](compatibility-notes.md#note-5)。

- Wayback Machine 中 microfocus.com 的 `vc100` 没有保留字表的页面，`vc110` 和 `ed110` 什么都没有。
- 10.0 的帮助文件在 5 MiB 处被截断，在语言参考之前。
- docs.rocketsoftware.com 只有空页面，其 API 也没有更早的版本。

<a id="plsql-number-arithmetic"></a>

## PL/SQL：NUMBER 的运算和 Oracle Database Free 23.26 的报错

Oracle AI Database 26ai Free（23.26.4）有一些手册没写、或写得不同的行为。解释器以手册为准，手册没写时以实测为准；手册有结论而 Oracle 做得不同的用例标了 `oracle = false`（crates/cobaltite-plsql/tests/cases/number.toml）。

### 每条错误的 `Help:` 行

- 每条错误消息末尾都有一行 `Help: https://docs.oracle.com/error-help/db/ora-NNNNN/`，NNNNN 是消息里第一个 ORA 码。ODPI-C 拿到的消息里有这一行；消息前 70 字节够长时 SQLERRMC 里也有（apps/cobaltite-cli/tests/oracle/plsql.cbl）。
- 查过的：PL/SQL Language Reference 23 第 3 章和第 12 章；Pro*COBOL Programmer's Guide 26（只有指向 docs.oracle.com/en/error-help/db/ 的链接）；Database Reference 26 的 `ERROR_MESSAGE_DETAILS`（该参数加的是出错值的细节，例如 ORA-01722 的 ORA-03302，不是这一行）。没有手册写这一行。
- 在 Free 23.26.4 上 `ALTER SESSION SET ERROR_MESSAGE_DETAILS = OFF` 去不掉这一行（2026-12-19 试过）。
- 解释器在 26 版写出这一行；它的消息文本都是 26 版的。

### 结果绝对值 ≥ 1.0×10^126

- 手册："If you specify an arithmetic expression whose value has an absolute value greater than or equal to 1.0 x 10^126, then Oracle returns an error"（SQL Language Reference 23，NUMBER Data Type，2-12；SQL Language Reference 26 同；SQL Language Reference 21，NUMBER Data Type）。PL/SQL Language Reference 21、23、26 没有不同的说法：NUMBER Data Types、Arithmetic Operators、PLS_INTEGER and BINARY_INTEGER Data Types 都没提这个范围。
- Free 23.26.4 实测（2026-12-19）：
  - SQL：`SELECT 1e125*1e125 INTO X FROM dual` 报 ORA-01426 numeric overflow。
  - PL/SQL 局部变量不报错：`X := 1e125; Y := 100; X := X*Y;`、`9e125 + 9e125`、`1e125 / 1e-5` 都继续执行，异常处理段不运行。值达到 1e126 以上后，用它做的运算结果不对：`(1e125*10)/1e125` 得 1e126 而不是 10，`1e125*10.001` 得 1e126。
  - 恰好 1e126 可以作为 1e125*10 的结果；字面量 1e126 在编译期报 PLS-00569 numeric overflow or underflow，1e-131 为 0。
- 决定（2026-12-19）：结果绝对值 ≥ 1.0×10^126 报 ORA-01426 numeric overflow，与手册和 SQL 一致；恰好 1e126 允许。这样写的用例标了 `oracle = false`。

### `**` 的溢出和分数指数

- 实测：溢出的 `X ** E`（2**1000、10**127、10**126）、`0**-1`、`(-1)**0.5` 报 ORA-06502 PL/SQL: value or conversion error。`2**-1` 和 `2**2**3` 不能编译（PLS-00103）：指数位置只能是一个 primary。
- 分数指数用 exp 和 ln 算，不保证末位正确舍入：2**0.5 = 1.41421356237309504880168872420969807855（2 的平方根是 ...7857），4**0.5 = 1.999...99，9**0.5 = 3.000...01。没有手册写算法，所以解释器目前拒绝分数指数。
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
  - 不带 FX 时，TO_DATE 跳过空格，也接受少于元素位数的数字：`'31-JAN-2'` 配 `DD-MON-RR` 为 2002-01-31。
- **隐式转换。**
  - `||` 把 NUMBER 写成文本（`12 || 'a'` 为 `'12a'`）。
  - 与 DATE 比较的文本按 `DD-MON-RR` 读取。
  - `'1,000' + 1` 和 `'1 2' + 1` 是 ORA-06502“character to number conversion error”。
- **拒绝，因为没有手册写 Oracle 的做法：**
  - TO_DATE 中的 YY，以及文本中缺少年或月（两者都取当前日期的值）。
  - AMERICAN 以外的 NLS_DATE_LANGUAGE。
- **Oracle 客户端的文本绑定变量。** cobaltite-description 把文本绑定为 VARCHAR2(32767)。Oracle 对这种绑定拒绝 `:1 := DATE '2024-01-01'`，报 PLS-00382，大概是因为超过 4000 字节的绑定被当作 LONG。因此用例先把日期时间赋给 VARCHAR2 变量。
