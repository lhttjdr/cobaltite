# 预编译器、编译器、方言与数据库

方言属于 COBOL 编译器，数据库属于预编译器。每个预编译器只对一种数据库，Micro Focus 的 OpenESQL 除外。编译器和预编译器可以自由组合。Cobaltite 把三者分开设置：`--dialect`、`--sql` 和 `[database]`。

![预编译器、编译器、方言与数据库](../precompilers.svg)

## 带 EXEC SQL 的程序怎样构建

带 `EXEC SQL` 的程序在访问数据之前要经过三步：

1. 预编译器把每个 `EXEC SQL` 换成对其数据库函数库的调用。
2. COBOL 编译器编译预编译器写出的代码。方言就是这个编译器的方言。
3. 运行时，链接了客户端库的程序访问数据库。

## 预编译器与数据库：一对一，OpenESQL 除外

预编译器由某一种数据库提供或为它而做，所以选了预编译器就选定了数据库。

| 预编译器 | 数据库 |
| --- | --- |
| Pro\*COBOL | Oracle Database |
| Db2 的预编译器 | Db2 |
| HiRDB 的预编译器 | HiRDB（日立） |
| ESQL/COBOL | Informix |
| OCESQL，与 GnuCOBOL 一起使用 | PostgreSQL |
| Micro Focus 的 OpenESQL | 任意，经 ODBC、JDBC 或 ADO.NET：由连接决定 |

- [input.md](input.md#cobol-常用的数据库) 的表里有同样的对应，以及每种数据库的过程语言。
- OpenESQL 怎样确定它使用哪种数据库，还在调研中（`docs/todo.md`，“Subsystems and databases still to come”）。

## 编译器与预编译器：多对多

预编译器写出的是大多数编译器都能接受的 COBOL，所以 Micro Focus 的程序可以用 Pro\*COBOL，IBM 的程序可以用 Db2。因此方言并不决定数据库。

- 预编译器的选项让它写出的代码适合编译器。Pro\*COBOL 的这类选项（Programmer's Guide 26，“Precompiler Options”）：
  - `COMP5`：二进制项写成 COMP-5 还是 COMP，手册说要看各平台的文档；
  - `FORMAT=ANSI | TERMINAL | VARIABLE`：源码行的格式；
  - `NESTED`：编译器是否接受嵌套程序。
- 有些编译器自己调用预编译器。Micro Focus 有三个这样的指令：
  - `SQL`：OpenESQL，Cobaltite 视同 `sql = "openesql"`（[compatibility.md](compatibility.md#预编译器)）；
  - `DB2`：把 `EXEC SQL` 变成对 Db2 的调用（HRCDRHCDIR7Z），Cobaltite 拒绝它；
  - `COBSQL`：在编译过程中调用外部预编译器，比如 Pro\*COBOL；还待调研。
- 所以，一个看起来通过方言绑定了数据库的程序，其实是通过编译器的某个指令或选项绑定的，那个指令或选项指定了预编译器。

## 在 Cobaltite 中

Cobaltite 不生成第 1 步的 COBOL：它的解释器直接执行 `EXEC SQL`。每一步各有自己的设置：

| 步骤 | 设置 | 决定什么 |
| --- | --- | --- |
| 编译器 | `--dialect` | COBOL 本身的语法和规则 |
| 预编译器 | `--sql oracle \| openesql`，或 Micro Focus 的指令 `SQL` | 允许哪些 `EXEC SQL` 写法、SQLCA、预编译器的选项（[input.md](input.md#procobol-的数据库)） |
| 数据库 | `[database] kind`、`connect` | 只在连真实数据库时需要；目前只有 Oracle（[input.md](input.md#procobol-的数据库)） |

- 用 Pro\*COBOL、Db2 和 HiRDB 时，预编译器已经决定了数据库，`kind` 只用来给出版本。
- 用 OpenESQL 时必须另外指定数据库，因为预编译器不决定它。
- 只为让写出的 COBOL 适合某个编译器的选项，在这里大多没有意义。Pro\*COBOL 的 `COMP5` 和 `FORMAT` 目前会被拒绝；是否应该接受还待定（`docs/todo.md`，Pro\*COBOL 一节）。
- 不给 `--sql` 时，按语句的写法识别，比如 Db2 的 rowset（[input.md](input.md)）。

## 尚未解决

这些在 [todo.md](../todo.md) 里：

- OpenESQL 怎样选择数据库，以及 `[database] kind` 怎样对应它；
- Micro Focus 的 `COBSQL` 配合 Pro\*COBOL；
- Pro\*COBOL 的选项 `COMP5` 和 `FORMAT`；
- 真实的 Db2 和经 ODBC 连接的数据库，以及 SQL PL 和 T-SQL 的解释器。
