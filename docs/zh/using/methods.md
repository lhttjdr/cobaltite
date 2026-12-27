# METHOD-ID 的短语被拒绝时（Micro Focus）

本文是英文版 [`docs/using/methods.md`](../../using/methods.md) 的翻译，以英文版为准。

Cobaltite 因 `METHOD-ID` 中的短语拒绝某个类时，应该改写成什么。

相关：[方法和 INVOKE，附依据](../dialects/compatibility/oo-micro-focus.md#方法和-invoke) · [CALL 被拒绝时](calls.md) · [文档目录](../README.md#文档目录)

**Cobaltite 不能执行的，`run`、`compile` 和 `java` 都在执行任何东西之前拒绝。** 请修改源程序；只有与 `PRIVATE` 方法同名的方法有[设置](#private)。

- 单独的 `check` 不报告这些拒绝：在其中没有错误的源程序，仍可能被这三个命令拒绝。`check --json --for run,compile,java` 会报告它们（[json.md](json.md#runcompile-和-java-拒绝的内容)）。
- `ABSTRACT` 和 `PRIVATE` 方法只在交给命令的源程序之间检查。不在其中的超类不检查，所以请把所有的类一起给出。

**会执行：** `ABSTRACT`、`GET PROPERTY` 和 `SET PROPERTY`。程序用 `GET` 或 `SET` 加上大写的属性名调用属性的方法：`METHOD-ID. GET PROPERTY Size.` 对应 `INVOKE A "GETSIZE"`。

**以下短语在正确的程序中不改变任何东西，所以接受：** `PUBLIC`、`PRIVATE`、`PROTECTED`、`INTERNAL`、`FINAL`、`OVERRIDE`、`SYNC`，以及 `CLASS-OBJECT` 段中的 `STATIC`。

- Cobaltite 不检查程序是否遵守它们：从另一个类对 `PRIVATE` 方法的 `INVOKE` 照样执行。
- `SYNC` 把其他线程挡在方法之外。在 Cobaltite 中程序只有一个线程：启动另一个线程的语句被拒绝。

## 从消息到办法

| 消息中有 | 办法 |
| --- | --- |
| `not supported: STATIC of a method in the OBJECT paragraph …` | 把方法[移到](#static) `CLASS-OBJECT` 段 |
| `not supported: EXTENSION of a method …` | 把方法写在该类本身或类扩展（`CLASS-ID. … EXTEND …`）中，用 `SELF` 代替第一个参数 |
| `… has a PRIVATE method of this name, and it is not known which of the two INVOKE SELF executes there …`（`UDT058`） | [给两个方法之一另起名字](#private) |
| `the class … has no method …, while that of …, which it inherits, is ABSTRACT …` | 在该类中写一个同名的方法；如果不创建它的对象，就在其 `CLASS-ID` 中写 `IS ABSTRACT` |
| `the class … has the ABSTRACT method … and is not ABSTRACT itself …` | 在该类的 `CLASS-ID` 中写 `IS ABSTRACT` |
| `ABSTRACT of a method in the CLASS-OBJECT paragraph …`、`not supported: ABSTRACT of the method … in the class extension …` | 去掉该词，写出方法的内容 |
| `not supported: REDEFINE of a method …` | 如果不论对象引用如何描述，都要执行对象所属类的方法，就去掉该词；否则给方法另起一个名字 |
| `not supported: ASYNC of a method …`、`not supported: ASYNC-VALUE of a method …`、`not supported: ASYNC-VOID of a method …` | 如果调用者可以等到方法结束，就去掉该词 |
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
