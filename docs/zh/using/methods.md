# METHOD-ID 的短语被拒绝时（Micro Focus）

本文是英文版 [`docs/using/methods.md`](../../using/methods.md) 的翻译，以英文版为准。

Cobaltite 因 `METHOD-ID` 中的短语，或因类中有 [`OPERATOR-ID`](#operator-id) 而拒绝某个类时，应该改写成什么。

相关：[方法和 INVOKE，附依据](../dialects/compatibility/oo-micro-focus.md#方法和-invoke) · [CALL 被拒绝时](calls.md) · [文档目录](../README.md#文档目录)

**Cobaltite 不能执行的，`run`、`compile` 和 `java` 都在执行任何东西之前拒绝。** 请修改源程序；只有与 `PRIVATE` 方法同名的方法有[设置](#private)。

- 单独的 `check` 不报告这些拒绝：在其中没有错误的源程序，仍可能被这三个命令拒绝。`check --json --for run,compile,java` 会报告它们（[json.md](json.md#runcompile-和-java-拒绝的内容)）。
- `ABSTRACT` 和 `PRIVATE` 方法只在交给命令的源程序之间检查。不在其中的超类不检查，所以请把所有的类一起给出。

**会执行：** `ABSTRACT`、`GET PROPERTY` 和 `SET PROPERTY`。程序用 `GET` 或 `SET` 加上大写的属性名调用属性的方法：`METHOD-ID. GET PROPERTY Size.` 对应 `INVOKE A "GETSIZE"`。

**以下短语在正确的程序中不改变任何东西，所以接受：** `PUBLIC`、`PRIVATE`、`PROTECTED`、`INTERNAL`、`FINAL`、`OVERRIDE`、`SYNC`，以及 `CLASS-OBJECT` 段中的 `STATIC`。

- Cobaltite 不检查程序是否遵守它们：从另一个类对 `PRIVATE` 方法的 `INVOKE` 照样执行。
- `SYNC` 把其他线程挡在方法之外。在 Cobaltite 中程序只有一个线程：启动另一个线程的语句被拒绝（[线程](../dialects/compatibility/execution.md#指针)）。
- 方法中的 `THREAD-LOCAL-STORAGE SECTION` 是合法的（HRLHLHPDF304），但尚不执行：程序在运行之前被拒绝，消息为 `not supported: V, as it does not have storage of its own, nor is it a parameter`。在程序中，该节按 `WORKING-STORAGE` 执行。

## 从消息到办法

| 消息中有 | 办法 |
| --- | --- |
| `not supported: STATIC of a method in the OBJECT paragraph …` | 把方法[移到](#static) `CLASS-OBJECT` 段 |
| `not supported: STATIC of … in …: no page tells whether there is then one item for all`（`UDT065`） | [去掉该词，或移动数据项](#数据项上的-static) |
| `not supported: EXTENSION of a method …` | 把方法写在该类本身或类扩展（`CLASS-ID. … EXTEND …`）中，用 `SELF` 代替第一个参数 |
| `… has a PRIVATE method of this name, and it is not known which of the two INVOKE SELF executes there …`（`UDT058`） | [给两个方法之一另起名字](#private) |
| `the class … has no method …, while that of …, which it inherits, is ABSTRACT …` | 在该类中写一个同名的方法；如果不创建它的对象，就在其 `CLASS-ID` 中写 `IS ABSTRACT` |
| `the class … has the ABSTRACT method … and is not ABSTRACT itself …` | 在该类的 `CLASS-ID` 中写 `IS ABSTRACT` |
| `ABSTRACT of a method in the CLASS-OBJECT paragraph …`、`not supported: ABSTRACT of the method … in the class extension …` | 去掉该词，写出方法的内容 |
| `not supported: REDEFINE of a method …` | 如果不论对象引用如何描述，都要执行对象所属类的方法，就去掉该词；否则给方法另起一个名字 |
| `not supported: ASYNC of a method …`、`not supported: ASYNC-VALUE of a method …`、`not supported: ASYNC-VOID of a method …` | 如果调用者可以等到方法结束，就去掉该词 |
| `not supported: OPERATOR-ID …, as only managed COBOL has operators …` | [去掉运算符，或写成方法](#operator-id) |
| `a method with GET PROPERTY has no USING and has RETURNING …` | 写 `PROCEDURE DIVISION RETURNING …`，后面是存放值的数据项 |
| `a method with SET PROPERTY has one parameter after USING and no RETURNING …` | 写 `PROCEDURE DIVISION USING …`，后面是接收值的一个数据项 |

## PRIVATE

子类有一个与超类的 `PRIVATE` 方法同名的方法。对于子类的对象，超类中的 `INVOKE SELF` 执行两者中的哪一个，Micro Focus 没有页面说明，所以默认拒绝（[UDT058](../unspecified-behaviour.md#已登记的点)）。

- 如果要执行超类的方法：给子类的方法另起名字。
- 如果要执行子类的方法：把 `PRIVATE` 改成 `PROTECTED`。
- 不改源程序而执行子类的方法，会有警告，并且不保证 Micro Focus 的行为相同：

```sh
cobaltite run --dialect MF --unspecified UDT058=unguaranteed PROG.cbl
```

在项目中写在 `cobaltite.toml` 里：

```toml
[unspecified]
rules = { UDT058 = "unguaranteed" }
```

## STATIC

带 `STATIC` 的方法属于类，不属于它的对象。下面的类被拒绝：

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
OBJECT.
METHOD-ID. "rate" STATIC.
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION RETURNING L.
    MOVE 3 TO L
    EXIT METHOD.
END METHOD "rate".
END OBJECT.
END CLASS Account.
```

下面的类可以运行，用 `INVOKE Account "rate" RETURNING …` 调用：

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
CLASS-OBJECT.
METHOD-ID. "rate".
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION RETURNING L.
    MOVE 3 TO L
    EXIT METHOD.
END METHOD "rate".
END CLASS-OBJECT.
END CLASS Account.
```

## 数据项上的 STATIC

在每个对象或每次调用各有一份的地方，数据项上的 `STATIC` 默认被拒绝（[UDT065](../unspecified-behaviour.md#已登记的点)）：Micro Focus 没有页面说明此时是否共用一份。旧版 Cobaltite 不作任何提示，就像没有该词一样执行这样的程序。

**受影响的程序：** 在下列位置的数据项上写了 `STATIC` 的程序。`run`、`compile` 和 `java` 拒绝它们；单独的 `check` 不报告。

| 数据项在 | 消息 |
| --- | --- |
| `OBJECT` 的 `OBJECT-STORAGE SECTION`，或 `OOCTRL(+W)` 时它的 `WORKING-STORAGE` | `not supported: STATIC of N in the OBJECT paragraph, where each object has a copy of its own …` |
| 程序或方法的 `LOCAL-STORAGE SECTION`，或 `OOCTRL(+W)` 时方法的 `WORKING-STORAGE` | `not supported: STATIC of N in local storage, of which each call has a copy of its own …` |
| 带 `INITIAL` 的程序或其所含程序的 `WORKING-STORAGE` | `not supported: STATIC of N in a program with INITIAL, whose items each call finds in their initial state …` |

**怎么办：**

- 每个对象或每次调用应各有一份：去掉 `STATIC`。程序的行为与以前相同。
- 所有对象应共用一份：把数据项移到 `CLASS-CONTROL` 正下方的 `WORKING-STORAGE SECTION`，那里允许 `STATIC`。
- 所有调用应共用一份：把数据项移到不带 `INITIAL` 的程序的 `WORKING-STORAGE SECTION`。
- 不改源程序而照以前的方式执行，会有警告，并且不保证 Micro Focus 的行为相同：

```sh
cobaltite run --dialect MF --unspecified UDT065=unguaranteed PROG.cbl
```

## 用类名指明的数据项

在类 `C` 的方法中，`C::N`、`TYPE C::N` 和 `N OF C` 是 `C` 的 `STATIC` 项 `N`，或其 78 层常量（HRLHLHCLANU911、GUID-CF8F85BD），也可以带下标，如 `C::T(2)`。`SELF::N` 是对象的项 `N`，也可以写成文字 `SELF::"N"`（GUID-C5989ABA）。方法中同名的项是另一个项。

| | 旧版 | 现在 |
| --- | --- | --- |
| `run`、`compile`、`java` | 拒绝：`not supported: N here`、`not supported: TYPE C::N`、`not supported: SELF::N` | `C` 在 `CLASS-CONTROL` 中时可以运行；否则 `C is not a class in the CLASS-CONTROL paragraph` |
| `check`，`C` 不在 `CLASS-CONTROL` 中 | `N OF C is not defined` | 没有提示 |
| `check`，`N` 没有 `STATIC` | `N OF C is not defined`，只在 `C` 不在 `CLASS-CONTROL` 中时 | 相同；带 `INHERITS` 的类可能继承了它，所以没有提示：请写 `N` 或 `SELF::N` |

**怎么办：**

- 在类自己的 `CLASS-CONTROL` 段中写上 `C`，如下例。`check` 不要求这样做，但 `run`、`compile` 和 `java` 要求。
- 条件名（88 层）和带引用修饰的项 `N(2:3)` 请不要加 `C::` 和 `SELF::`：没有手册页面在类名或 `SELF` 之后使用这些写法，所以会被拒绝。类名之后的文字 `C::"N"` 也会被拒绝：请写 `C::N`。
- 另一个类的项 `D::N` 还不能执行。`D` 允许使用它时（`PUBLIC`、`INTERNAL`，或在继承的类中为 `PROTECTED`），提示为 `N, which belongs to another program`；否则为 `not supported: N here` 或 `not supported: TYPE D::N`。请用 `D` 的方法取得它。
- 类中另有名为 `N` 的方法或属性时，`C::N` 指的是它，会被拒绝：要用数据项请写 `N`。
- `CLASS-OBJECT` 或 `OBJECT` 段中的项请写 `N`。对它写 `C::N` 会被拒绝，因为继承的类或每个对象都各有一份。

下面的类给出 35（用类的 3，不用方法的 9）：

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
WORKING-STORAGE SECTION.
01 N PIC 9 VALUE 3 STATIC.
78 M VALUE 5.
CLASS-OBJECT.
METHOD-ID. "rate".
LOCAL-STORAGE SECTION.
01 N PIC 9 VALUE 9.
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION RETURNING L.
    COMPUTE L = Account::N * 10 + Account::M
    EXIT METHOD.
END METHOD "rate".
END CLASS-OBJECT.
END CLASS Account.
```

## OPERATOR-ID

运算符（`OPERATOR-ID +`）是托管 COBOL 的一部分（HRLHLHPDFX11），Cobaltite 不执行托管 COBOL。含有运算符的类整个被拒绝。

**受影响的程序：** 用于本机代码、带 `CLASS-CONTROL`，而其中写有 `OPERATOR-ID` 的类。旧版把它当作没有运算符来运行，而且不说明。

| | 旧版 | 现在 |
| --- | --- | --- |
| `run`、`compile`、`java` | 运行，忽略运算符 | 拒绝：`not supported: OPERATOR-ID +, as only managed COBOL has operators …` |
| `check` | 对头部描述的操作数报 `A is not defined` | 不报：在运算符中认识这些操作数 |

**应做什么：** 如果程序中没有地方需要该运算符，就去掉它，程序的行为与以前相同。如果需要，就写一个方法并调用它。

下面的类被拒绝：

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
CLASS-OBJECT.
METHOD-ID. "sum".
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 C PIC 9(4).
PROCEDURE DIVISION USING A B RETURNING C.
    ADD A B GIVING C
    EXIT METHOD.
END METHOD "sum".
END CLASS-OBJECT.
OPERATOR-ID + .
LINKAGE SECTION.
01 A OBJECT REFERENCE.
01 B OBJECT REFERENCE.
01 C OBJECT REFERENCE.
PROCEDURE DIVISION USING A B RETURNING C.
    SET C TO A.
END OPERATOR.
END CLASS Account.
```

下面的类用 `INVOKE Account "sum" USING M K RETURNING R` 对 20 和 15 显示 `0035`。结果要用单独的项：写 `RETURNING M` 时 A 和 C 是同一存储，`ADD` 会[使程序停止](overlapping-operands.md)。

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
CLASS-OBJECT.
METHOD-ID. "sum".
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 C PIC 9(4).
PROCEDURE DIVISION USING A B RETURNING C.
    ADD A B GIVING C
    EXIT METHOD.
END METHOD "sum".
END CLASS-OBJECT.
END CLASS Account.
```
