# CALL 因原型被拒绝时（Micro Focus）

Cobaltite 因调用原型（`IS EXTERNAL`）、程序原型（`IS PROTOTYPE`）、`CALL ... AS` 或最先给出的程序首部的 `RETURNING` 拒绝某个 `CALL`、程序或指令时，应该修改或设置什么。对于 IBM：[`RETURNING` 之后的编辑数据项](#an-edited-item-after-returning-for-ibm)在 Java 中的结果与各字符原样返回时不同。另见 Java 中[在 `run` 停止之处停止的程序](#translated-programs-which-stop-where-run-stops)。同一次运行中有两种方言的程序时，见 [`RETURN-CODE`](#return-code-of-a-program-of-another-dialect)。

相关：[检查的内容和依据](../dialects/compatibility/execution.md#call-prototypes-of-micro-focus) · [手册没有确定的行为](../unspecified-behaviour.md) · [Micro Focus 的指令](input/README.md#micro-focus-的指令) · [文档目录](../README.md#文档目录)

**最好的办法几乎总是修改源程序：把数据项描述成与原型相同。** 如果消息带有 `UCA030` 这样的代码，也可以[接受该点](#accept-a-point)，程序会运行并给出警告。没有代码的消息不能接受。

## 从消息到办法

| 消息中有 | 原因 | 办法 |
| --- | --- | --- |
| `the CALL of … does not fit its call prototype: …`，或 `… its program prototype: …`（`UCA030`） | `CALL` 与原型不同 | [改成一致](#the-item-after-returning-is-of-another-class)，或接受 `UCA030`；[`IS PROTOTYPE` 旁边的情况](#a-call-beside-a-program-prototype) |
| `… for the parameter … of its prototype`，或 `… of its program prototype, which is neither numeric, alphanumeric, a pointer nor an index data item, and is described otherwise`（`UCA034`） | 规则没有提到形参的类，例如字母类或国家字符类 | 把实参描述成与形参相同，或接受 `UCA034` |
| `CALL of …, which takes … from its program prototype (IS PROTOTYPE)`（`UCA037`） | 原型写明了 `CALL` 没有写明的内容 | [写在 CALL 中，或写 `IS EXTERNAL`](#a-call-beside-a-program-prototype) |
| `CALL of …, whose program prototype (IS PROTOTYPE) has DELIMITED`、`… has ANY` 或 `… has REPEATED`（`UCA037`） | 只有调用原型可以有这些词 | [去掉该词](#a-call-beside-a-program-prototype)；对 `ANY` 和 `REPEATED`，只在 `CALL` 随后符合原型时可行，否则写 `IS EXTERNAL` |
| `CALL of …, which 2 call prototypes in this source describe, … not all of them in the same way`，或 `… which 2 program prototypes …`（`UCA032`） | 源程序中有该名称的多个原型，并且彼此不同 | [只保留一个](#several-prototypes-which-differ)，或接受 `UCA032` |
| `… is a program of this source and has a program prototype in it, which describes it otherwise`，或 `… has a call prototype in it, …`（`UCA031`） | 程序本身与其原型不同 | [改正两者中较旧的一个](#a-program-which-differs-from-its-prototype)，或接受 `UCA031` |
| `… after RETURNING in the PROCEDURE DIVISION header, which is not a number …` | 调用约定是 1024，而源程序中没有说明这一点的原型 | [加上原型](#returning-of-text-with-the-call-convention-1024) |
| `… cannot be passed for the parameter … in a CALL of … by its header` | `CALL ... AS` 或 `CALL ... AS NESTED` 与程序不一致 | [改正 CALL](#call-as-which-does-not-conform) |
| `CALL with AS or of a program prototype, which came with … (level 12)` | 所设的版本没有 `CALL ... AS` | [设置版本](#the-version) |
| `the option PROTOTYPE"…", as REQUIRED, OPTIONAL and the severity came with … 6.0 (level 21)` | 所设的版本中 `PROTOTYPE` 只有检查级别 | [设置版本](#the-version)，或去掉该词 |
| `…, which has no call prototype in this source, while PROTOTYPE"REQUIRED" asks for one`（`UCA030`） | 指令 `PROTOTYPE` 带有 `REQUIRED` | [修改指令](#the-directive-prototype)，或加上原型 |
| `… gives back … with RETURNING, so it has to be called by another program` | 最先给出的程序首部有 `RETURNING` | [把调用它的程序放在最前](#a-program-with-returning-which-was-given-first) |
| `… with PROTOTYPE"SEVERE" that is an error of severity S` | 指令 `PROTOTYPE` 带有 `SEVERE` | 想接受 `UCA030` 时，[修改指令](#the-directive-prototype) |
| `… is more than once after USING of …, and the CALL gives them two storages`（`UCA066`），或 `… and …, which have the same storage, are both after USING of …`（`UCA067`） | 一个形参得到两个实参（`CALL` 或对函数的引用） | [让每个实参有自己的名称](#一个参数得到两个实参)，或接受该点 |
| `the address of …, as the parameters … and … have one storage by REDEFINES`（`UCA078`），或 `… are parameters with one storage: …` | 两个形参共用一个存储，旁边有 `SET` 或 `ADDRESS OF` | [从 `USING` 中去掉其中一个](#address-beside-redefined-parameters)，或接受该点 |
| `CALL PROGRAM: PROGRAM after CALL is syntax of Data General Interactive COBOL` | `CALL` 之后有 `PROGRAM` 一词 | [去掉该词](#the-word-program-after-call)：`CALL "SUB"` |
| `the address of … cannot be set: it has to be a whole record, one of the LINKAGE SECTION` | `SET ADDRESS OF` 作用于带 `REDEFINES` 但不在 `LINKAGE SECTION` 的数据项、从属数据项，或不是 01 级或 77 级的数据项 | [设置整个记录的地址](#setting-the-address-of-a-redefining-item)；对 `LINKAGE SECTION` 之外的数据项，先在 `LINKAGE SECTION` 中描述一个 01 级数据项 |
| `not supported yet: setting the address of …, as it redefines …, which is after RETURNING`，`…, which is a parameter of a method`（Micro Focus），或 `…, and the parameter … of the method has the same storage`（Micro Focus） | 对某个数据项使用 `SET ADDRESS OF`，而它的存储属于一个没有自己地址的数据项 | [在 `LINKAGE SECTION` 中描述一个不带 `REDEFINES` 的 01 级数据项](#setting-the-address-of-a-redefining-item)并设置它的地址 |
| `… names after USING, of which there can be at most 62` | 名称多于 Language Reference 允许的个数（HRLHLHDPF602） | 把几个数据项作为一个组传递 |
| the index X is used, but was not SET since this call began: …；the index X is used for T, …（警告 `run.data.undefined-bytes` 或运行时错误） | `LOCAL-STORAGE` 或 `LINKAGE` 中表的索引每次调用各有一个，在 CALL 给它值之前没有值 | [在每次 CALL 开始时给索引赋值](#local-storage-或-linkage-中表的索引)，或把数字保存在 `WORKING-STORAGE` 中 |

<a id="the-item-after-returning-is-of-another-class"></a>
## RETURNING 之后的数据项属于另一个类

**`RETURNING` 之后的对象引用必须与调用原型中的类相同，在组项之内也是如此。** `USING` 之后的实参不受此限制：那里不计类。下例中原型是 `Animal`，`CALL` 是 `Dog`：

```cobol
       PROGRAM-ID. GETPET IS EXTERNAL.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE Animal.
       PROCEDURE DIVISION RETURNING L.
       END PROGRAM GETPET.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE Dog.
       PROCEDURE DIVISION.
           CALL "GETPET" RETURNING D
           DISPLAY "done"
           STOP RUN.
       END PROGRAM MAIN.
```

```
the CALL of GETPET does not fit its call prototype: the item of RETURNING D is not described as L after RETURNING of its prototype (HRLHLHDPF602) (UCA030 …)
```

- **办法：** 写成 `01 D OBJECT REFERENCE Animal.`；如果程序返回的确实是 `Dog`，就改原型。
- **接受 `UCA030` 之后：** `CALL` 按所写的执行，不从原型取得任何内容，包括短语 `BY VALUE` 和调用约定。返回的对象仍然要检查：如果 `GETPET` 给 `D` 返回一个 `Animal`，并且这些类在源程序之中，运行就在那里结束。

<a id="several-prototypes-which-differ"></a>
## 多个彼此不同的原型

**如果源程序中有同一名称的多个调用原型，它们的描述必须全部相同。** 否则以哪一个为准，手册没有任何一页说明。只要在 `MAIN` 之前再有一个类不同的 `GETPET` 原型，就会出现这种情况：

```cobol
       PROGRAM-ID. GETPET IS EXTERNAL.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE Dog.
       PROCEDURE DIVISION RETURNING L.
       END PROGRAM GETPET.
```

```
CALL of GETPET, which 2 call prototypes in this source describe, by PROGRAM-ID or ENTRY, and not all of them in the same way (HRLHLHDPF602, HRLHLHPDF902) (UCA032 …)
```

- **办法：** 保留正确的那个原型。也要查看副本文件，第二个原型常常来自那里。同一个副本文件复制两次没有问题。
- **接受 `UCA032` 之后：** 以源程序中的第一个原型为准。不符合它的 `CALL` 仍然是 `UCA030`。

<a id="a-program-which-differs-from-its-prototype"></a>
## 与原型不同的程序

**程序与其原型在同一源程序中时，两者的首部必须相同。** `IS PROTOTYPE` 和 `IS EXTERNAL` 都是如此。下例中形参在一处是数字，在另一处是文本：

```cobol
       PROGRAM-ID. SHOWNUM IS PROTOTYPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4).
       PROCEDURE DIVISION USING N.
       END PROGRAM SHOWNUM.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       REPOSITORY.
           PROGRAM SHOWNUM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC 9(4) VALUE 7.
       PROCEDURE DIVISION.
           CALL SHOWNUM USING K
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWNUM.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC X(4).
       PROCEDURE DIVISION USING N.
           DISPLAY N
           GOBACK.
       END PROGRAM SHOWNUM.
```

```
SHOWNUM is a program of this source and has a program prototype in it, which describes it otherwise: its parameter N is not described as N of the prototype (HRLHLHDPF602) (UCA031 …)
```

- **办法：** 让两者的描述相同，这里是把程序中的形参写成 `01 N PIC 9(4).`。
- **接受 `UCA031` 之后：** 不再比较程序和原型，每个 `CALL` 按原型执行。此例显示 `0007`。

<a id="a-call-beside-a-program-prototype"></a>
## 程序原型旁边的 CALL

**同一源程序中有 `PROGRAM-ID. P1 IS PROTOTYPE.` 时，`CALL "P1"` 像对 `P1 IS EXTERNAL` 那样按它检查，但不从中取得任何内容。** Visual COBOL 的编译器也检查（Rocket 社区文章 27962）。此例的 `CALL` 多了一个实参：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P1 IS PROTOTYPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 X PIC X(10).
       01 N BINARY-LONG.
       PROCEDURE DIVISION USING X RETURNING N.
       END PROGRAM P1.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X10 PIC X(10) VALUE "abcdefghij".
       01 RESULTS BINARY-LONG VALUE 0.
       PROCEDURE DIVISION.
           CALL "P1" USING X10 RESULTS RETURNING RESULTS
           DISPLAY RESULTS
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. P1.
       DATA DIVISION.
       LINKAGE SECTION.
       01 X PIC X(10).
       01 N BINARY-LONG.
       PROCEDURE DIVISION USING X RETURNING N.
           DISPLAY X
           MOVE 7 TO N
           GOBACK.
       END PROGRAM P1.
```

```
the CALL of P1 does not fit its program prototype: it has 2 arguments, but its prototype has 1 (COBCH1058, HRLHLHDPF602) (UCA030 …)
```

- **办法：** 让 `CALL` 符合原型，这里是 `CALL "P1" USING X10 RETURNING RESULTS`。此例随后显示 `abcdefghij` 和 `+0000000007`。
- **接受 `UCA030` 之后**（`--unspecified UCA030=unguaranteed`）：`CALL` 按所写执行，与不检查时相同。

### 哪些程序会停止，哪些会运行

受影响的是含有 `IS PROTOTYPE` 并用字面量 `CALL` 该名称的源程序。符合原型的 `CALL` 可以运行，程序在另一个文件中时也是。

**凡是不符合原型的 `CALL`，都在运行任何内容之前被拒绝，无论是否会执行到它。** 以前，如果程序执行不到该 `CALL`，或者差异在那里没有影响，程序会运行到结束。表中列出的种类只是例子。例外是 `PROTOTYPE"WARNING"` 和 `PROTOTYPE"INFO"`：在它们之下，不符合原型的 `CALL` 可以运行，由 [`check` 和 `lint` 报告](#check-和-lint-报告而-run-不报告的内容)。`CALL` 会从原型取得的内容（`UCA037`）和 `UCA034` 在它们之下也被拒绝。

| `IS PROTOTYPE` 旁边的 CALL | 以前 | 现在 | 办法 |
| --- | --- | --- | --- |
| 符合原型，程序在另一个文件中 | 拒绝，`UCA037` | 运行 | 无需处理 |
| 不符合原型，例如实参过多或过少；只有一方有 `RETURNING`；短语不同，如对 `BY VALUE` 形参写 `BY CONTENT`；数据项太短；文本形参得到数字或指针，数字形参得到文本或另一种 PICTURE 的数字 | 程序在同一源程序中时可以运行，或在执行到 `CALL` 时在该处结束 | `UCA030` | 让 `CALL` 符合原型，或接受 `UCA030`：结果与以前相同 |
| 实参的描述与其他类的形参不同，例如 `PIC A(4)` 得到 `PIC X(4)` | 同上 | `UCA034` | 让两者的描述相同，或接受 `UCA034`：结果与以前相同 |
| 原型有 `BY VALUE` 形参、调用约定 1024 或另一种大小的数字，而 `CALL` 没有写明 | 拒绝；程序在同一源程序中时可以运行，或在执行到 `CALL` 时在该处结束 | `UCA037` | 在 `CALL` 中写明：`BY VALUE NUM`、`SIZE 2`、调用约定的名称。不支持 0 和 1024 以外的调用约定：请从原型的过程部头中去掉其名称。数据项则描述成与原型相同。也可以写 `IS EXTERNAL` |
| 原型的过程部头有 `DELIMITED` | 程序在同一源程序中时可以运行，与没有该词时相同 | `UCA037` | 从原型中去掉该词，`CALL` 的结果就与以前相同。写 `IS EXTERNAL` 或接受 `UCA037` 时，在实参的副本之后加 x"00" |
| 有 `ANY` | 同上 | `UCA037` | 按程序的描述写出该形参。实参属于另一个类时，这样会成为 `UCA030`：请写 `IS EXTERNAL` |
| 有 `REPEATED` | 同上 | `UCA037` | 从原型中去掉该词。`CALL` 的实参更多或更少时，这样会成为 `UCA030`：请写 `IS EXTERNAL`，此时 `REPEATED` 允许的实参个数都符合 |
| `P9 AS "P1" IS PROTOTYPE` 和 `CALL "P9"` | 拒绝，`UCA037` | 没有原型的 `CALL`，因为名称是 `P1` | 无需处理 |

- `IS EXTERNAL` 没有 `AS`：原型 `P9 AS "P1" IS PROTOTYPE` 要写成 `P1 IS EXTERNAL`。
- **同一名称的多个程序原型** 彼此不同时，只有 `CALL` 符合其中一个而不符合另一个才是 `UCA032`。[只保留一个](#several-prototypes-which-differ)。
- **同一名称既有 `IS EXTERNAL` 又有 `IS PROTOTYPE`：** 以 `IS EXTERNAL` 为准（HRLHLHPDFX02）。

### check 和 lint 报告而 run 不报告的内容

这些程序可以运行，因为有没有原型，`CALL` 都一样。`check` 作为备注、`lint` 作为警告报告它们，代码是 `CAL002`：

- `… it is not known before the run whether it is at least as long as the parameter …`：例如 `X10(1:NUM)` 这样的部分。
- `the numeric literal … is an argument of CALL of … for the numeric parameter …`：`BY REFERENCE` 的数字。
- `… as its program prototype has OPTIONAL …, which is not followed yet`。
- `… does not fit its program prototype: …`，在 `PROTOTYPE"WARNING"` 或 `PROTOTYPE"INFO"` 下。
- `the CALL of … fits its call prototype, which counts (HRLHLHPDFX02), but not its program prototype: …`。

<a id="returning-of-text-with-the-call-convention-1024"></a>
## 调用约定 1024 下 RETURNING 文本

**在调用约定 1024 下，只有源程序中有该程序的约定为 1024 的原型时，首部 `RETURNING` 之后的数据项才可以是文本或组项。** 没有原型时的消息是：

```
L after RETURNING in the PROCEDURE DIVISION header, which is not a number: without DIALECT"RM" that is not permitted unless there is a prototype that specifies the call convention 1024 (sjz1742952238557), and this source has none of GETNAME
```

它没有可以接受的代码。把原型放在同一源程序中该程序之前，也可以放在副本文件中：

```cobol
       PROGRAM-ID. GETNAME IS EXTERNAL.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION RMC RETURNING L.
       END PROGRAM GETNAME.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. GETNAME.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION RMC RETURNING L.
           MOVE "Hanna" TO L
           GOBACK.
       END PROGRAM GETNAME.
```

如果约定由指令 `DEFAULTCALLS"1024"` 给出，原型中也不需要写 `RMC`。

<a id="call-as-which-does-not-conform"></a>
## 不一致的 CALL ... AS

**`CALL ... AS X`、`CALL X` 和 `CALL "…" AS NESTED` 必须与程序的首部一致。不一致的 `CALL` 在 `--unspecified` 的任何级别都不能接受，所以必须修改源程序。** 下例中实参有 3 个字符，形参有 5 个：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHORT-NAME PIC X(3) VALUE "abc".
       PROCEDURE DIVISION.
           CALL "SHOWNAME" AS NESTED USING SHORT-NAME
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWNAME.
       DATA DIVISION.
       LINKAGE SECTION.
       01 T PIC X(5).
       PROCEDURE DIVISION USING T.
           DISPLAY T "."
           GOBACK.
       END PROGRAM SHOWNAME.
       END PROGRAM MAIN.
```

```
SHORT-NAME cannot be passed for the parameter T in a CALL of SHOWNAME by its header: BY REFERENCE the two need the same PICTURE, USAGE, SIGN, JUSTIFIED and BLANK clauses, and object references the same class (HRLHLHPDF620S004)
```

- **如果程序要为调用者修改该形参：** 把实参描述成与形参相同，即 `PIC X(5)`。
- **如果程序只读取它：** 写 `USING BY CONTENT SHORT-NAME`。值按 `MOVE` 或 `COMPUTE` 转换，此例显示 `abc  .`。
- 实参个数可以与形参个数不同。程序使用没有实参的形参时，运行在那里结束。Java 翻译的做法相同，但形参的某些用法除外（[翻译为 Java](../translation/java.md#程序和调用)）：这时它拒绝该 `CALL`。

<a id="a-program-with-returning-which-was-given-first"></a>
## 最先给出的程序带有 RETURNING

**运行从最先给出的程序开始。如果它的首部有 `RETURNING`（HRLHLHPDF307），`cobaltite run`、`compile` 和 `java` 都拒绝它，因为没有谁接收它返回的内容。** `cobaltite check`（包括带 `--for` 时）不拒绝它，因为它不知道运行从哪个程序开始。

- **办法：** 把调用它的程序放在最前，两者一起给出：用 `cobaltite java -o out MAIN.cbl S.cbl` 代替 `cobaltite java -o out S.cbl`。
- **受影响的人**，都是使用 `cobaltite java` 的人：它以前会生成这些类，现在与 `run` 一样拒绝：
  - 把被调用的程序逐个翻译的人。请把它们与调用者一起翻译，因为一次运行的所有程序的类是一起生成的。
  - 把被调用的程序放在调用者之前给出的人，如 `cobaltite java --dialect MF -o out S.cbl MAIN.cbl`，或者在同一个源文件中把它写在最前的人。这样生成的 Java 以前从调用者的类启动时可以运行。请把调用者放在最前：`cobaltite java --dialect MF -o out MAIN.cbl S.cbl`，或者把它移到源文件的开头。

<a id="an-edited-item-after-returning-for-ibm"></a>
## RETURNING 之后的编辑数据项（IBM）

**Java 给出与 `run` 和编译后的程序相同的结果：返回的字符会再编辑一次，因为适用 `MOVE` 语句的规则（Enterprise COBOL for z/OS 6.5 Language Reference，第 332 页）。**

- **受影响的人：** 用 `cobaltite java` 为 IBM 翻译的程序，其 `CALL` 的 `RETURNING` 之后是编辑数据项。两边都是 `PIC XXBX`、被调用的程序中有 `MOVE 'abc'` 时，返回的是 `ab c`。调用程序中的 `DISPLAY` 以前在 Java 中显示 `ab c`，现在显示 `ab` 和两个空格。
- **数字编辑数据项**（`PIC ZZ9`）得到的是字符所显示的数值。如果字符不表示数值，例如经由 `REDEFINES` 放入的 `abc`，程序就在 `GOBACK` 处以 `L does not have a valid number in it, but X"616263"` 结束；以前在 Java 中会继续执行。
- **国家编辑数据项**（`PIC NNBN USAGE NATIONAL`）：`cobaltite java` 以 `not supported in Java: MOVE to the national-edited item R` 拒绝该 `CALL`，以前则原样返回字符。`run` 和编译后的程序可以执行。
- **办法：** 把两个数据项都描述为不带编辑的 `PIC X(4)`、`PIC 9(3)` 或 `PIC N(4) USAGE NATIONAL`，只在其中一个程序中编辑。Java 在那里同样不编辑国家数据项，因此这样的程序请用 `cobaltite run` 或 `compile` 执行。
- Micro Focus 不受影响：两个数据项是同一存储区（HRLHLHDPF602），所以仍是 `ab c`。

<a id="translated-programs-which-stop-where-run-stops"></a>
## 翻译后的程序在 run 停止之处停止

**用 `cobaltite java` 翻译的程序，与 `cobaltite run` 在同一条语句、因同一原因停止，但有几种情况尚不正确：**

- Micro Focus：`K` 为 0 时，对于 `COMPUTE C = E(K) + 1 / K ON SIZE ERROR ...`，`run` 因下标而停止，Java 则执行 `ON SIZE ERROR` 的语句。对于 `CALL "SUB" USING E(K)`，`K` 为 0 时 Java 停止的消息是 `Index -1 out of bounds for length 3`。请在该语句之前用 `IF` 检查 `K`。
- 对于超出数据项范围的部分的 `FUNCTION LENGTH`，以及使用不存在的数据项的 `DIVIDE ... BY 0 ... ON SIZE ERROR`，`run` 停止而 Java 继续运行。
- 在带 `ON SIZE ERROR` 的语句中，如果下标计算除以零（例如 `J` 为 0 时的 `E(5 / J)`），`run` 执行 `ON SIZE ERROR` 的语句，而 Java 和编译后的程序以 `division by zero` 结束。

**有内容未知的字节时，** 各种方式都按[有字节内容未知时的接收项和下标](other-results.md#receivers-and-subscripts-while-bytes-are-not-known)继续或停止，但以下情况例外：

- `K` 为 0 且 `Q` 是没有地址的记录时，编译后的程序在 `COMPUTE C = 1 / K + Q ON SIZE ERROR` 处停止。
- 编译后的程序不接受带有 `rest = "unknown"` 的输入描述：它一开始就结束，消息是 `not supported in compiled programs: `，并指出该参数的 `rest = "unknown"`。

**消息的措辞：**

- 如果一条语句中有两个错误，两者都指出先出现的那个，例如 `MOVE E(I) TO T` 中的下标。
- 除此之外，对于下标，措辞相同：`a subscript of E is 0, and has to be from 1 to 3`。如果翻译结果的同一行含有两个表的下标，Java 可能同时写出两个名称，例如 `a subscript of TN or E is 0`。
- 其他地方可能不同：对于 `LINAGE`，Java 说这些字符不是数值，不指出数据项和位置。

**`STRING` 或 `UNSTRING` 执行不到某个不存在的数据项时，Java 与 `run` 一样继续运行。** 例如 `K` 为 0 时，`STRING 'abcdef' E(K) DELIMITED BY SIZE INTO A`（`A` 有 3 个字符）中的 `E(K)`。以前翻译的程序会在那里停止：请重新翻译（[哪些操作数，附示例](string-subscripts.md#不存在的操作数)）。

**`run` 和编译后的程序中有一条消息改变：** 如果 `LINAGE` 和 `FOOTING` 的数据项都没有数值，消息指出的是 `LINAGE` 的数据项，以前是 `FOOTING` 的。请在 `OPEN` 之前给两者赋值。

在较早的构建中，这些程序在 Java 中会继续执行，或给出别的消息：

| 程序中有 | 以前在 Java 中 | 现在，与 `run` 相同 | 办法 |
| --- | --- | --- | --- |
| `CALL` 一个其 `LINKAGE` 记录得到地址（如通过 `SET ADDRESS OF`）的程序，且没有 `STICKY-LINKAGE`（Micro Focus） | 运行前拒绝：`records of the LINKAGE SECTION which are not parameters and get an address` | 可以运行；没有地址时使用这种记录，运行以 `X is used, but it has no address` 结束 | 无需处理 |
| `CALL ... RETURNING` 或 `GIVING ADDRESS OF` 一个 `LINKAGE` 记录 | 运行前拒绝：`not supported in Java: ADDRESS OF X` | 记录位于被调用程序所给的地址 | 无需处理 |
| 在程序中，在没有地址时使用 `LINKAGE` 的记录或 `BASED` 记录（Micro Focus） | 以 `a record is used, but it has no address` 结束 | `X is used, but it has no address`，指出记录的名字 | 无需处理 |
| 运行所开始的程序首部有 `USING`，并且使用了其中的参数 | 以空的数据项继续执行 | 在该语句处 `T is used, but the program was called without it`（HRLHLHPDF620S001） | 从调用它的程序开始运行，或在[输入描述](input/README.md)中用 `[[parameters]]` 给出参数 |
| 同上，而参数用在 `STRING`、`UNSTRING`、除法、`READ ... INTO` 或内含程序中 | 以空的数据项继续执行，或在第一条语句之前以 `not supported in Java: T, which the program was called without, is used where …` 停止 | 语句执行到该参数时给出同样的消息。执行不到时继续运行，例如 `K` 为 0 时 `K > 0 AND T(K) = "x"` 中的 `T(K)`、`STRING` 溢出之后的项目、`UNSTRING` 中没有分到片段的接收项、带 `ON SIZE ERROR` 的除以零之后的部分、文件结束时的 `INTO` | 同上 |
| 同上，但只取该参数的地址，如 `SET P TO ADDRESS OF T` | 以 `a record is used, but it has no address` 结束 | 地址为 `NULL`，与 `cobaltite run` 相同 | 无需处理 |
| 同上，且[输入描述](input/README.md)给出了该参数 | 在第一条语句之前以 `a record is used, but it has no address` 结束 | 可以执行，与 `cobaltite run` 相同 | 无需处理 |
| 同上，描述给出了该参数，而语句执行不到的部分中有无效的下标或部分引用，或超出所给字节的位置，如 `K > 0 AND T(K) = "x"` 中的 `T(K)` | 以该下标、部分或字节的消息结束 | 继续运行，与 `cobaltite run` 相同 | 无需处理 |
| 同上，且 `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE` 或 `SET` 改变了后面某个接收项的下标，如 `K` 为 0 时的 `ADD 1 TO K SN(K)`，或 `DIVIDE 7 BY 2 GIVING Q REMAINDER SN(Q)` | 按原来的下标检查接收项：`a subscript of SN is 0, and has to be from 1 to 9`，或改变了所给字节之外的内容 | 使用新下标的接收项，与 `cobaltite run` 相同；如果它超出所给字节，运行结束 | 在描述中给出足够的字节 |
| 同上，有 `rest = "unknown"`，且 `SET` 改变了这样的下标，如 `SET K TN(K) UP BY 1` | 检查原来下标的项是否已知，而不检查新下标的项 | 检查新下标的项，与 `cobaltite run` 相同：`TN is used, but what is in it is not known` | 在描述中给出这些字节 |
| 同上，使用 `GC`，且 `MOVE`、`ADD` 或 `SUBTRACT CORRESPONDING` 改变了自己的组的下标 | 改变了所给字节之外的内容 | `Y goes up to byte 6, but the program was called with something of 4 bytes` | 在描述中给出足够的字节 |
| 同上且使用 `GC`，`INITIALIZE` 改变了自己后面某个项的下标，如 `INITIALIZE I X OF HE(I) REPLACING NUMERIC DATA BY 1` | 按原来的下标检查该项：`I` 为 0 时以 `a subscript of X is 0, and has to be from 1 to 4` 结束，或改变了所给字节之外的内容。对其他方言，[该消息是正确的](move-subscripts.md#initialize)，`cobaltite run` 也给出它 | 使用 `cobaltite run` 所设置的项；如果它超出所给字节，则为 `X goes up to byte 9, but the program was called with something of 4 bytes` | 在描述中给出足够的字节 |
| 一条语句先改变一个数据项，再把它用作下标，然后使用调用时没有给出的参数，如 `I` 原来为 0 时的 `MOVE 1 TO I E(I) T` | `a subscript of E is 0, and has to be from 1 to 3` | `T is used, but the program was called without it` | 给出该参数 |
| 第一个程序有 `USING`，[输入描述](input/README.md)中有 `rest = "unknown"`，一个比较使用了内容未知的字节，而下一个比较使用没有给出的参数，如 `IF X = TN(2) AND U = 1` | `U is used, but the program was called without it` | `TN is used, but what is in it is not known`：先检查操作数的内容 | 在描述中给出这些字节 |
| 同上，且 `PERFORM VARYING ... FROM` 或 `BY` 使用了内容未知的数据项 | `'' is not a number`，或关于其字符的其他消息 | `TN is used, but what is in it is not known` | 在描述中给出这些字节 |
| 同上，且 `AND` 或 `OR` 略过了一个比较，其中的表的出现次数无效，如 `K` 为 0 时的 `K = 1 AND V = "x"` | 以 `the number of occurrences in V is 9, and has to be from 0 to 3` 结束 | 继续运行，与 `cobaltite run` 相同 | 无需处理 |
| 什么也不做的 `IF`，如 `IF E(I) = 1 CONTINUE END-IF`，而条件无法求值 | 略去条件 | 条件的消息，例如下标为 0 时（HRLHLHPDF90A） | 改正下标或数据项，或去掉该 `IF` |
| 对描述与参数不同的数据项，或对 `BY REFERENCE` 的参数使用 `BY VALUE` | 执行该 `CALL`，或 `cobaltite java` 拒绝该程序 | 在 `CALL` 处 `B is passed BY VALUE, but is not described as the parameter X`（HRLHLHPDF804） | 把两者描述成一致 |
| 对于 IBM，`RETURNING L` 而程序在到达 `GOBACK` 之前没有设置 `L` | 返回 0；如果没有任何语句设置它，`cobaltite java` 现在仍与以前一样拒绝该程序 | 在其 `GOBACK` 处 `L does not have a valid number in it`（Enterprise COBOL for z/OS 6.5 Language Reference，第 332 页） | 在 `GOBACK` 之前设置 `L` |
| `LINAGE` 所用的数据项中没有数值 | 页无效 | 在 `OPEN` 或转到下一页的 `WRITE` 处说明该数据项不是数值（HRLHLHPDF40E） | 在 `OPEN` 之前给该数据项赋值 |
| 错误的 `USE FOR DEBUGGING`，例如对一个过程写了两个 | 不作说明地略去 | `cobaltite java` 以 `run` 的消息拒绝该程序 | 改正该语句 |

- **有三类程序在 Java 中尚不能与 `run` 一样执行：**
  - `CALL` 的 `RETURNING` 与被调用的程序不符：即使该 `CALL` 从不执行，`cobaltite java` 也以 `CALL of S with BY VALUE or RETURNING where its header has something else` 拒绝整个程序。请把两个数据项描述成一致。
  - 第一个程序被排在它之后的程序调用：`run` 不带参数启动它，而它的类没有 `main`。请把调用它的程序放在最前，或用 `cobaltite run` 启动它。
  - 第一个程序使用参数，而类库可以调用程序，例如有 `entryCallback` 时：该类在第一条语句之前以 `not supported in Java: T, which the program was called without, is used, and the class library can call programs too` 停止。请从调用它的程序开始运行。
- **把被调用的程序逐个翻译的人** 得到的类与以前作用相同：只有它们自己的 `main` 没有参数。调用该类的 Java 代码或翻译出的程序会给出参数。

<a id="a-program-with-a-name-after-as"></a>
## AS 后带有名称的程序

**`PROGRAM-ID. S AS "OTHER"` 让程序对系统的名称是 `OTHER`（HRLHLHPDFX02）：`CALL "OTHER"` 和 `CANCEL "OTHER"` 能找到它，`CALL "S"` 找不到。** `run`、编译后的程序、Java、`check`、`analyze`、`export` 和 `find` 都一样。GnuCOBOL 也是如此。

- **受影响的人：** 源程序用 `AS` 之前的名称调用这种程序的人。以前可以运行，现在找不到该程序：运行停止并显示 `there is no program "S"`，或者执行 `ON EXCEPTION`。
- **同样受影响的人：** 使用 `cobaltite java` 为这种程序生成的类的人。以前是 `S.java` 中的 `S`，现在是 `Other.java` 中的 `Other`。请用 `java Other` 启动，在自己的 Java 代码中写 `Other`；以前翻译出的 `S.java` 可以删除。
- **办法：** 用 `AS` 之后的字面量调用，或者去掉 `AS`。
- 如果指令 `MAPNAME` 会改变 `AS` 后的名称，例如 `AS "MY-PROG"`，则在运行前拒绝：`PROGRAM-ID S AS "MY-PROG" with MAPNAME, which would make it MY0PROG`。请使用以字母开头、最多 8 个字母和数字的名称。

这个程序显示 `CALLED`，其翻译结果有类 `Main` 和 `Other`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "OTHER"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S AS "OTHER".
       PROCEDURE DIVISION.
           DISPLAY "CALLED"
           GOBACK.
       END PROGRAM S.
```

```
cobaltite java --dialect MF -o out MAIN.cbl
```

## 两个 EXTERNAL 描述的外部名相同

**一个程序中各个 `EXTERNAL` 记录和文件的外部名必须不同（HRLHLHPDF409）。** 外部名是 `AS` 或 `BY` 之后的文字，按原样；没有时是记录或文件名字的大写形式：[文字区分大小写](#external-as-中的大小写)。

- **受影响的程序：** Micro Focus 程序中同时有 `01 R1 PIC X EXTERNAL AS "SHARED".` 和 `01 R2 PIC X EXTERNAL AS "SHARED".`，或同一个 `EXTERNAL` 记录出现两次，例如同一个副本文件被复制了两次。以前能运行，两者共用一块存储。现在在运行之前被拒绝：`R2 has the external name SHARED, as R1 has`。
- **办法：** 给其中一个在 `AS` 之后写另一个名字，或去掉第二个。要对一块存储作两种描述，请写 `01 R2 REDEFINES R1.`
- 不同的程序可以有相同的外部名，包括一个程序包含另一个的情形：它们正是这样共用记录的。

<a id="a-program-named-by-a-literal-with-a-prefix"></a>
## EXTERNAL AS 中的大小写

**对 Micro Focus，`EXTERNAL AS "rec"` 和 `EXTERNAL AS "REC"` 是两个记录。** 文字就是外部名，并区分大小写；没有文字时，名字转换为大写（HRLHLHCLANU005）。所以 `01 rec EXTERNAL.`、`01 REC EXTERNAL.` 和 `AS "REC"` 是同一个记录，而 `AS "rec"` 是另一个。

**受影响的程序：** 用只有大小写不同的名字共用记录的 Micro Focus 程序。运行时没有任何提示：每个程序有自己的记录，初值是空格，或 `DEFAULTBYTE` 的字节。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 R PIC X EXTERNAL AS "rec".
PROCEDURE DIVISION.
MOVE "a" TO R
CALL "S"
DISPLAY "M[" R "]"
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Q PIC X EXTERNAL AS "REC".
PROCEDURE DIVISION.
DISPLAY "S[" Q "]"
MOVE "b" TO Q
GOBACK.
END PROGRAM S.
```

| 程序中有 | 旧版 | 现在 |
| --- | --- | --- |
| `AS "rec"` 和 `AS "REC"`，如本例 | 一个记录：`S[a]`、`M[b]` | 两个：`S[ ]`、`M[a]` |
| `01 REC EXTERNAL.` 和 `AS "rec"` | 一个记录 | 两个 |
| 同一个程序中有 `AS "rec"` 和 `AS "REC"` | 拒绝 | 两个记录 |
| 同上，而且长度不同 | 运行在 `CALL` 处结束 | 两个记录 |
| `EXTERNAL` 文件的 `ASSIGN` 或 `RECORD KEY` 数据项，或其描述中的其他数据项，有两个这样的名字 | 一个文件 | 运行在 `CALL` 处结束：`what it is assigned to is not the same for the EXTERNAL file F`；`java` 拒绝并显示 `the EXTERNAL file F, as its description is not the same in all programs` |
| 同一个程序中有 `AS X"41"` 和记录 `A` | 一块存储 | 运行前拒绝：`A has the external name A, as B has` |

- **办法：** 在所有程序中用相同的大小写写该文字，本例中两处都写 `AS "rec"`。它们就又共用一个记录。
- IBM 和 GnuCOBOL 与以前一样不区分大小写；cobc 3.2 也是如此。
- **Net Express 3.0 和 Server Express 1.0 之前的版本**，没有页面说明是否区分大小写。Cobaltite 在那里采用同样的规则。
- **一次运行中既有 Micro Focus 程序又有其他方言的程序时**，如果两边的规则都认为是同一个记录，它们就共用，例如两边都写 `AS "rec"`。一边是 `"REC"`、另一边是 `"rec"` 时，按一方的规则是一个记录，按另一方是两个：`run`、`compile` 和 `java` 都在运行任何内容之前拒绝，消息中有 `which are one by the rules of one of these programs and two by those of the other`。旧版在这种情形下是一个记录。请在两边使用相同的大小写。

### 缺少 external-record-names 的规则文件

**不继承任何方言的规则文件，要处理 `AS` 或 `BY` 之后带文字的 `EXTERNAL` 记录，就需要 `external-record-names`。** 这样的程序以前能运行，现在在运行前被拒绝。不带文字的 `EXTERNAL` 照常运行。消息中有：

```
there is no rule for run.external-record-names
```

- **办法：** 补上这条规则，或继承一个方言。`"same-case"` 用于 Micro Focus，`"any-case"` 用于其他所有情形：

```toml
[run]
external-record-names = "same-case"
```

## 用带前缀的字面量命名的程序

**`PROGRAM-ID. z"SUB".`、`c"SUB"` 和 `x"535542"` 把程序命名为 SUB，`ENTRY z"E1"` 把入口点命名为 E1，与 `CALL` 中相同（HRLHLHPDFX02、HRLHLHPDF902）。** IBM 和 GnuCOBOL 有 `Z"SUB"` 和 `X"535542"` 这两种写法，它们的 `PROGRAM-ID` 也是如此。较早的构建把前缀当作程序名的一部分，把 null 当作入口点名的一部分，所以没有 `CALL` 能找到它们。

| 源程序中有 | 较早的构建 | 现在 | 怎么办 |
| --- | --- | --- | --- |
| `PROGRAM-ID. z"SUB".` 和 `CALL "SUB"` | 找不到程序：运行停止，或执行 `ON EXCEPTION` | 调用 SUB；在 Java 中它的类是 `Sub` | 启动或引用 Java 类时用 `Sub` |
| S 的调用原型和 `CALL z"S" USING V` | `V` 按没有原型时的方式传递 | `V` 按原型传递，形参为 `BY VALUE` 时就是 `BY VALUE`；与原型不符的 `CALL` 被拒绝（`UCA030`） | 使 `CALL` 与原型一致 |
| `PROGRAM-ID. c"SUB\n".`、`ENTRY c"E\n"`，或没有字符的名称 `x"00"` | 程序运行 | 在运行任何内容之前拒绝：`a name cannot have the character X"0A"`、`the literal has no character of a name` | 从名称中去掉该字符。IBM 和 GnuCOBOL 的 `X"5355420A"` 和 `X"00"` 也是如此 |
| 一个程序中有 `ENTRY "E1"` 和 `ENTRY z"E1"` | 两个入口点 | `ENTRY E1 twice in the program` | 给其中一个换名 |

<a id="the-version"></a>
## 版本

**`CALL ... AS` 需要 Net Express 4.0、Server Express 4.0 或更高版本（级别 12）。`PROTOTYPE` 的 `REQUIRED`、`OPTIONAL` 和严重程度需要 Visual COBOL 或 Enterprise Developer 6.0 或更高版本（级别 21）。** 消息是：

```
not supported: CALL with AS or of a program prototype, which came with Net Express 4.0 and Server Express 4.0 (level 12): the books before do not have this format of CALL (HRLHLHPDF804)
not supported: the option PROTOTYPE"REQUIRED", as REQUIRED, OPTIONAL and the severity came with Visual COBOL and Enterprise Developer 6.0 (level 21): the pages of 2.1 to 5.0 have the level alone (HRCDRHCDIR7K)
```

- 只有设置了版本才会出现。第一条在级别低于 12 时出现，例如 `dialect = "MF:LEVEL-10"` 或 `--dialect MF:LEVEL-10`；第二条在版本低于 6.0 时出现，例如 `dialect = "MF:VC-2.3-U2"` 或 `--dialect MF:VC-2.3-U2`。请设置所用编译器的版本。
- 不带版本的 `dialect = "mf"` 或 `--dialect MF` 全部接受。
- 如果版本是对的，说明您的编译器没有这个词：请去掉它。单独的 `PROTOTYPE"STRICT"` 在有该指令的每个版本中都接受。

<a id="the-directive-prototype"></a>
## 指令 PROTOTYPE

| 目的 | 设置 |
| --- | --- |
| 没有原型的 `CALL` 不给出消息 | `PROTOTYPE"OPTIONAL"`（默认），或 `PROTOTYPE"REQUIRED WARNING"` |
| 能够接受 `UCA030` | 除 `SEVERE` 以外的任何严重程度；默认是 `ERROR` |
| 缺少原型时报错 | `PROTOTYPE"REQUIRED"` |

写在以下任一处。用于整个项目时，写在 `cobaltite.toml` 中：

```toml
[source]
dialect = "mf"
directives = ['PROTOTYPE"REQUIRED WARNING"']
```

只用于一个程序时，写在它的第一行之前，`$` 在第 7 列（自由格式为第 1 列）：

```
      $SET PROTOTYPE"REQUIRED WARNING"
```

在命令行上，用于 bash 和 PowerShell 7.3 或更高版本（[`cmd.exe` 和 Windows PowerShell 5.1 的写法](input/README.md#quotation-marks-on-the-command-line)）：

```
cobaltite check --dialect MF --directives 'PROTOTYPE"REQUIRED WARNING"' PROG.cbl
```

- 每个 `PROTOTYPE` 都设置全部三个部分。`PROTOTYPE"STRICT"` 之后再写 `PROTOTYPE"REQUIRED"`，就不再是 `STRICT`：请写 `PROTOTYPE"STRICT REQUIRED"`。
- 使用 `SEVERE` 时，不符合原型的 `CALL` 在 `--unspecified` 的每个级别都被拒绝。

<a id="accept-a-point"></a>
## 接受一个点

**用级别 `unguaranteed` 接受一个点：程序会运行并给出警告，但不保证 Micro Focus 的编译器也这样做。** 只用于一条命令：

```
cobaltite run --dialect MF --unspecified UCA030=unguaranteed PROG.cbl
```

用于整个项目，写在 `cobaltite.toml` 中：

```toml
[unspecified]
rules = { UCA030 = "unguaranteed", UCA032 = "unguaranteed" }
```

只用于部分文件：

```toml
[[override]]
files = "src/old/**"
unspecified = { rules = { UCA031 = "unguaranteed" } }
```

`measured` 不能接受这些点，因为 Micro Focus 没有允许测量的来源。完整说明见[配置](../unspecified-behaviour.md#配置)。

## 一个参数得到两个实参

**对 Micro Focus，如果一个 `CALL` 或对函数的引用把两个不同的存储给同一个形参，程序会停止。** 当首部把一个名称写了两次，或写了存储相同的两个数据项时，就会这样：一个数据项和重定义它的数据项、同一文件的两个记录，或带 `SAME RECORD AREA` 的文件的记录。Language Reference 允许这样写（HRLHLHDPF602），但没有页面说明这时哪个实参有效。

对函数的引用对存储相同两个形参遵循同样的规则，包括 `USING` 之后重定义另一个数据项的数据项（HRLHLHDPF602、rxe1765796229471），以及重定义返回项的形参。对 `USING A B` 且 `B REDEFINES A` 的 `F (X Y)`，运行前以 `not supported: A and B, which have the same storage, are both after USING of F, and the reference to F gives them two storages, X as argument 1 and Y as argument 2: no page tells which one counts (HRLHLHDPF602) (UCA067 …)` 拒绝；`F (X X)` 和 `F (X)` 运行。形参与返回项的情形是 `the parameter P and the returning item R, which have the same storage, are after USING and RETURNING of F, and the reference to F gives them two storages, X as argument 1 and the result of F as the returning item`。办法相同：只给一个实参，或各自有自己的描述（[函数](functions.md#两个存储的引用)）。编译程序在这里像对 `CALL` 一样拒绝 `unguaranteed`，Java 拒绝含有函数的每个源程序。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-NAME PIC X(5) VALUE "Anna".
       01 SECOND-NAME PIC X(5) VALUE "Berta".
       PROCEDURE DIVISION.
           CALL "GREET" USING FIRST-NAME SECOND-NAME
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. GREET.
       DATA DIVISION.
       LINKAGE SECTION.
       01 NAME-IN PIC X(5).
       PROCEDURE DIVISION USING NAME-IN NAME-IN.
           DISPLAY NAME-IN
           GOBACK.
       END PROGRAM GREET.
```

```
not supported: NAME-IN is more than once after USING of GREET, and the CALL gives them two storages, FIRST-NAME as argument 1 and SECOND-NAME as argument 2: no page tells which one counts (HRLHLHDPF602) (UCA066 …)
```

- **只要源程序表明两个存储不同，就在运行之前拒绝，即使控制永远不会到达该 `CALL`：** 两个数据项、副本（`BY CONTENT`、`BY VALUE`、字面量）或 `OMITTED`，且 `CALL` 使用字面量，或引用的是函数。其他情况下，运行在该 `CALL` 处结束：带下标，程序名在数据项中，或 `OMITTED` 与调用者的形参并列，而该形参自身也可能被省略。
- **办法：** 让每个实参有自己的名称：`USING NAME-IN NAME-2`，并描述 `NAME-2`。如果需要重定义，只传递一个实参，`USING` 之后只写被重定义的数据项。
- 早先的 Cobaltite 会运行这些程序，没有消息，`run` 用第一个实参，Java 用最后一个。对同一文件的两个记录，`run` 在两者中都显示最后一个实参。
- **数据项和重定义它的数据项只得到一个实参时：** 程序运行到第一次使用第二个名称为止，并在那里以 `… is used, but the program was called without it` 停止，与任何没有实参的形参相同。早先的 Cobaltite 在那里显示该实参。请从 `USING` 中去掉重定义的数据项：它使用被重定义的数据项的存储。
- 用 `unguaranteed` 接受时：对 `UCA066`，最后一个实参有效，与 IBM 相同。对 `UCA067`，每个名称有自己的实参；同一记录区的记录仍是一个存储，其中是最后一个实参。`run` 这样执行并给出警告。`java` 拒绝该级别。源程序表明两个存储不同时，`compile` 拒绝该级别；否则编译后的程序在该 `CALL` 处结束。
- 不受影响：两处是同一个数据项，如 `CALL "GREET" USING FIRST-NAME FIRST-NAME`；只有一个实参的 `CALL`；两个名次都用同一个数据项或实参更少的函数引用；首部如此但没有被调用的程序或函数。
- 首部有存储相同的两个数据项时，即使两者得到同一个实参，`java` 也会拒绝；程序把一个名称写了两次，而 `CALL` 的程序名在数据项中时也会拒绝。

其他方言：

| 方言 | 名称写了两次 | 数据项和重定义它的数据项 |
| --- | --- | --- |
| IBM | 最后一个实参有效（Enterprise COBOL 6.4 Language Reference，p. 261） | 每个名称有自己的实参 |
| GnuCOBOL | 拒绝，与 cobc 3.2 相同 | 形参带 `REDEFINES` 时拒绝，与 cobc 3.2 相同 |
| 其他 | 拒绝 | 拒绝 |

**IBM 的结果是新的。** 早先的 Cobaltite 对写了两次的名称使用第一个实参：上面的程序原来显示 `Anna`，现在用 `--dialect IBM` 时显示 `Berta`。如果需要第一个实参，请在首部的 `USING` 之后使用不同的名称。对 GnuCOBOL 和其他方言，现在被拒绝的程序原来可以运行：在那里每个形参也需要自己的名称，并且不带 `REDEFINES`。

**在 CICS 程序中，如果 `USING` 之后有重定义 `DFHCOMMAREA` 的数据项，而没有 `DFHCOMMAREA` 自身，则在运行之前拒绝，** IBM 和 Micro Focus 都是如此。翻译器把 `DFHCOMMAREA` 放在首部的名称之前（CICS TS 5.3 Application Programming Guide，p. 89），所以两者是存储相同的两个形参。早先的 Cobaltite 会运行这样的程序。

- 受影响：`01 A REDEFINES DFHCOMMAREA` 与 `PROCEDURE DIVISION USING A`。
- 消息：`not supported: a name more than once after USING, or beside the item which it redefines, in a program for CICS`。
- 办法：写 `PROCEDURE DIVISION USING DFHCOMMAREA`，或省略 `USING`。这时 `A` 就是 COMMAREA。`CALL` 仍然给出 `DFHEIBLK` 和 COMMAREA。

<a id="address-beside-redefined-parameters"></a>
## 共用一个存储的形参旁边的地址

**对 IBM 和 Micro Focus，如果两个或更多形参通过 `REDEFINES` 共用一个存储，程序设置或读取该存储中某个记录的地址，而结果取决于其他形参这时在哪里，则在运行之前拒绝该程序。** IBM 的一本手册中它们共用一个寄存器（Enterprise COBOL 3.2 Language Reference，p. 11），较新的一本中每个名称有自己的实参（Enterprise COBOL 6.4 Language Reference，p. 261）。对 Micro Focus，HRLHLHPDFC03 只说明所写数据项的地址。这是 `UCA078` 点。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-NAME PIC X(5) VALUE "Anna".
       01 SECOND-NAME PIC X(5) VALUE "Berta".
       PROCEDURE DIVISION.
           CALL "SHOW" USING FIRST-NAME FIRST-NAME SECOND-NAME
           GOBACK.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 NAME-IN PIC X(5).
       01 NAME-R REDEFINES NAME-IN PIC X(5).
       01 NEXT-NAME PIC X(5).
       PROCEDURE DIVISION USING NAME-IN NAME-R NEXT-NAME.
           DISPLAY NAME-IN "," NAME-R
           SET ADDRESS OF NAME-IN TO ADDRESS OF NEXT-NAME
           DISPLAY NAME-IN "," NAME-R
           GOBACK.
       END PROGRAM SHOW.
```

```
not supported: the address of NAME-IN, as the parameters NAME-IN and NAME-R have one storage by REDEFINES: no page tells where each of them is then (UCA078 …)
```

**办法：** 从 `USING` 中去掉两者之一。改为 `CALL "SHOW" USING FIRST-NAME SECOND-NAME` 和 `PROCEDURE DIVISION USING NAME-IN NEXT-NAME` 后，程序以三种方式都能运行，因为这时 `NAME-R` 使用 `NAME-IN` 的存储：

```
Anna ,Anna 
Berta,Berta
```

或者用 `--unspecified UCA078=unguaranteed` 接受该点。这时每个形参使用自己的实参，直到某个语句给出地址；此后该存储的所有记录都在这个地址。上面的程序显示同样的两行，并给出警告。首部有存储相同的两个数据项时，`java` 在每个级别都拒绝。

用早先的 Cobaltite 可以运行、现在被拒绝的程序：

| 程序 | 怎么做 |
| --- | --- |
| `USING A B`，B 重定义 A，或 `USING B C`，两者都重定义 A；设置（`SET`、`ALLOCATE`，对 Micro Focus 还有带 `RETURNING` 或 `GIVING ADDRESS OF` 的 `CALL`）或读取 A 的地址，并且使用另一个形参 | 从 `USING` 中去掉其中一个，或接受 `UCA078`。如果每个 `CALL` 都为两者传递同一个实参，接受后的结果与以前相同 |
| `USING B C`，两者都重定义 A，而 A 不在 `USING` 之后；只读取 A 的地址 | 同上 |
| 同样的首部，使用 `BY REFERENCE ADDRESS OF A`，或用 `EXEC CICS` 的选项设置 A 的地址：`not supported yet: … are parameters with one storage: the called program sets one address, and each of them has its own` | 从 `USING` 中去掉其中一个。接受 `UCA078` 没有帮助 |
| `USING B`，B 重定义 A；只读取 A 的地址，并在运行不会到达的语句中把 A 作为数据使用：`not supported: A …, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: …` | 使用 B，或在它之前写 `SET ADDRESS OF A TO ADDRESS OF B`。读取地址不会给 A 存储（Enterprise COBOL 6.4 Language Reference，p. 264；HRLHLHPDF307） |

判断时看整个程序，不看语句的顺序，也不看调用者传递什么。因此下列程序虽然结果确定，也会被拒绝；接受 `UCA078` 会得到这个结果：

- `USING B C`，两者都重定义 A，只在对 A 的 `SET` 之后读取其地址。
- 另一个形参只在 `SET` 之前使用。
- 对 Micro Focus，一个形参在首部，另一个在 `ENTRY` 中，并且各自只在自己的 `CALL` 之后使用。这时从 `USING` 中去掉一个没有帮助。
- 每个 `CALL` 都为两者传递同一个实参，并且只读取地址。

**使用 Micro Focus 的 `STICKY-LINKAGE"1"` 和 `"2"` 时，只有一个形参也可能遇到 `UCA078`。** 这是指 `USING B`、B 重定义 A，并且设置或读取 A 的地址。不在 `USING` 之后的数据项在各次 `CALL` 之间保留其链接（HRCDRHCDIR6S），而形参重新得到它的实参，尽管两者是同一个存储（HRLHLHPDF40K）。

| 程序 | 结果 |
| --- | --- |
| 给 A 一个地址（`SET`、`ALLOCATE`、带 `RETURNING` 或 `GIVING` 的 `CALL`，或 `BY REFERENCE ADDRESS OF A`），使用 B，并且也使用 A：作为数据，或者读取它的地址，或用 `BY REFERENCE` 传递它的地址 | 现在被拒绝：`not supported: the address of A, as the parameter B has the same storage by REDEFINES and STICKY-LINKAGE keeps the link of A apart from that of B: no page tells where each of them is then`。以前可以运行。只使用两个名称中的一个，或接受该点 |
| 只读取 A 的地址，没有语句给它地址 | 现在被拒绝，消息相同。请接受该点 |
| 给 A 一个地址，并且不使用 B | A 保留它的地址，与以前相同，用 `IF ADDRESS OF A = NULL` 判断第一次 `CALL` 时也一样 |
| 给 A 一个地址，并且使用 B；A 只在设置地址的地方出现（`SET`、`ALLOCATE`、带 `RETURNING` 或 `GIVING` 的 `CALL`） | 第二次 `CALL` 之后 B 在它的实参处；使用 `"1"` 而没有实参时，运行以 `B is used, but it has no address` 结束。早先的 Cobaltite 保留 `SET` 的地址。如果要保留地址，请使用 A 而不是 B |

如果也使用 B，用 `IF ADDRESS OF A = NULL` 判断第一次 `CALL` 的程序会被拒绝，因为这个判断读取 A 的地址。接受该点后，如果 B 得到了实参，这个判断在第一次 `CALL` 中就已经为假，因为两者是同一个存储；解决办法是只使用两个名称中的一个。

接受该点后，两者都使用形参的链接，因此第二次 `CALL` 也会移动 A。有两类程序结果确定但也被拒绝，接受后会得到这个结果：使用 `"2"` 且后面的 `CALL` 不传递任何内容；每次 `CALL` 都在使用 A 和 B 之前给 A 一个地址。

不受影响：

- **只有一个形参：** 对它所重定义的数据项使用 `SET ADDRESS OF` 时，两者一起移动（Enterprise COBOL 6.4 Language Reference，pp. 225、264；HRLHLHPDF40K、HRLHLHPDFC03）。该数据项的 `ADDRESS OF` 是实参的地址。
- **另一个形参只写在 `USING` 之后，** 或只使用它的长度。
- **`FUNCTION LENGTH(ADDRESS OF A)`，** 它不使用地址。
- **重定义一个形参的数据项：** 对它使用 `SET ADDRESS OF` 会使该形参以及所有重定义它的数据项一起移动（`SET ADDRESS OF B`，[见下](#setting-the-address-of-a-redefining-item)）。

<a id="setting-the-address-of-a-redefining-item"></a>
### 设置带 REDEFINES 的数据项的地址

**当 B 是 `LINKAGE SECTION` 中带 `REDEFINES` 的完整 01 级或 77 级数据项时，`SET ADDRESS OF B` 可以执行**（Enterprise COBOL 6.4 Language Reference，p. 443；HRLHLHPDFC03，ED 2.1 en）。

**地址属于整块存储，而不是某一个数据项。** A 以及所有重定义它的数据项只有一个地址（Enterprise COBOL 6.4 Language Reference，p. 225；HRLHLHPDF40K）。`SET ADDRESS OF B` 使它们一起移动；先 `SET ADDRESS OF B` 再 `SET ADDRESS OF D`，B 和 D 都位于第二次设置的地址。`ALLOCATE B`、`BY REFERENCE ADDRESS OF B`、`CALL ... RETURNING` 或 `GIVING ADDRESS OF B`（Micro Focus）以及 `EXEC CICS ... SET(ADDRESS OF B)` 也是如此。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) VALUE "abcd".
       01 Y PIC X(4) VALUE "1234".
       PROCEDURE DIVISION.
           CALL "SHOW" USING X Y
           GOBACK.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(4).
       01 B REDEFINES A PIC X(4).
       01 C PIC X(4).
       PROCEDURE DIVISION USING A C.
           SET ADDRESS OF B TO ADDRESS OF C
           DISPLAY "A " A " B " B
           GOBACK.
       END PROGRAM SHOW.
```

`cobaltite run --dialect IBM P.cbl`、编译后的程序和 Java 都显示：

```text
A 1234 B 1234
```

**对 IBM 和 Micro Focus，存储中并非每个数据项都能当数据使用**（Enterprise COBOL 6.4 Language Reference，p. 264；HRLHLHPDF307，ED 2.1 en）。可以使用的是：写在 `USING` 之后的数据项，由语句赋予地址的数据项（`SET ADDRESS OF`、`ALLOCATE`、`BY REFERENCE ADDRESS OF`、`EXEC CICS ... SET(ADDRESS OF ...)`，对 Micro Focus 还有 `CALL ... RETURNING` 或 `GIVING ADDRESS OF`），以及重定义这类数据项的数据项。B 和 D 都重定义 A 且只设置 B 时，A 和 D 不能使用：`not supported: A, as it does not have storage of its own, nor is it a parameter`。请同样设置它们的地址，或者使用 B；如果该存储属于某个参数，消息会指名它。可以读取 `ADDRESS OF D`，得到的是 B 的地址。

**对 GnuCOBOL，存储中的每个数据项都能使用**（用 cobc 3.2 实测）。参数不能带 `REDEFINES`：`B after USING has REDEFINES, which a parameter cannot have (measured with cobc 3.2)`。`ALLOCATE B` 被拒绝并提示 `B has to be BASED for ALLOCATE`；请改写 `SET ADDRESS OF B`。运行时消息指名存储中的第一个数据项：只询问了 `ADDRESS OF B` 然后使用 B 时，消息是 `A is used, but it has no address`。

**下一次 CALL 时**，参数重新位于它的实参处。对不是参数的数据项：

- IBM：在既不是 INITIAL 也不是 RECURSIVE、且未用 THREAD 编译的程序中，它保持地址（Enterprise COBOL 6.4 Language Reference，p. 18）。INITIAL 时它没有地址；动态调用的程序（`DYNAM`，或名称在数据项中）被 CANCEL 之后也没有。CANCEL 对静态调用的程序不起作用（p. 327），所以地址保持不变。RECURSIVE、THREAD 和方法中，语言参考同样不给它地址，但 Cobaltite 仍然保持它：不要依赖这一点。
- GnuCOBOL 保持地址；INITIAL 时和 CANCEL 之后 Cobaltite 中它没有地址，而 cobc 3.2 保持。
- 没有 STICKY-LINKAGE 的 Micro Focus 中它没有地址，使用它会结束运行（HRCDRHCDIR6S）。

**同一块存储上有多个参数时**，每个参数保有自己实参的地址。当某语句设置地址而其中另一个参数被使用时，程序以 `UCA078` 这一项被拒绝（[见上文](#address-beside-redefined-parameters)）。

**存储没有可以设置的自己的地址时被拒绝：**

- 写在过程部首部 `RETURNING` 之后：`not supported yet: setting the address of B, as it redefines A, which is after RETURNING`；
- 对 Micro Focus，方法的参数：`not supported yet: setting the address of B, as it redefines A, which is a parameter of a method`。请写 `SET ADDRESS OF A`，B 随之移动（Java 的情况见下文）；
- 对 Micro Focus，其存储属于方法的参数，而该参数自身带有 `REDEFINES`：`not supported yet: setting the address of D, as it redefines A, and the parameter B of the method has the same storage`。请使用一个不带 `REDEFINES`、也不是参数的 `LINKAGE SECTION` 记录。

**在 Java 中**，上面的程序与 `run` 一样执行。以下各项 `run` 和编译程序能执行，Java 拒绝：

- `BY REFERENCE ADDRESS OF B`（`ADDRESS OF B`）；
- `EXEC CICS ... SET(ADDRESS OF B)`（`EXEC CICS`）；
- 对 Micro Focus，尚不支持：方法中有不是参数的 `LINKAGE SECTION` 记录获得地址：`records of the LINKAGE SECTION which are not parameters and get an address, which each call of Micro Focus unlinks without STICKY-LINKAGE`。

Java 尚不支持，且翻译时没有提示：Micro Focus 的方法取它自己的 `LOCAL-STORAGE` 中数据项的地址，例如 `SET P TO ADDRESS OF W`。生成的 Java 类无法编译（`cannot find symbol`，`forgetStorage()`）。请使用 `run` 或编译程序。

**`LINKAGE SECTION` 之外的数据项：消息已改变。** 当 B 在 `WORKING-STORAGE` 或 `LOCAL-STORAGE` 中带 `REDEFINES` 时，`SET ADDRESS OF B` 被拒绝并提示 `the address of B cannot be set: it has to be a whole record, one of the LINKAGE SECTION`（GnuCOBOL：`... a BASED one or one of the LINKAGE SECTION`）；早先的 Cobaltite 提示 `not supported: setting the address of B, as it has REDEFINES`。从属数据项以及不是 `LINKAGE SECTION` 完整记录的数据项也得到同样的消息。对从属数据项，设置整个记录 B 的地址；对 `LINKAGE SECTION` 之外的数据项，把它描述为 `LINKAGE SECTION` 的 01 级数据项；或者把 `ADDRESS OF B` 用作发送项。

<a id="address-of-a-parameter-of-an-ibm-method"></a>
### IBM 方法参数的地址

**在 IBM 类的方法中，从每次 `INVOKE` 开始，参数就在自己的存储中持有实参的值，即使该方法使用它的 `ADDRESS OF`**（Enterprise COBOL 6.4 Language Reference，p. 262 和 364：“only a temporary copy”）。它的 `ADDRESS OF` 不是 NULL。执行 `SET ADDRESS OF` 之后，它位于新地址，直到方法结束；下一次 `INVOKE` 重新得到实参（p. 18）。这适用于 `run`；编译程序和 Java 不支持 IBM 的类。

```cobol
       identification division.
       program-id. "M" recursive.
       environment division.
       configuration section.
       repository.
       class K is "K".
       data division.
       working-storage section.
       01 o usage object reference K.
       01 v pic s9(9) binary value 7.
       procedure division.
       invoke K new returning o
       invoke o "m1" using by value v
       goback.
       end program "M".
       identification division.
       class-id. K inherits Base.
       environment division.
       configuration section.
       repository.
       class Base is "java.lang.Object"
       class K is "K".
       identification division.
       object.
       procedure division.
       identification division.
       method-id. "m1".
       data division.
       local-storage section.
       01 z pic s9(9) binary value 55.
       01 w pic s9(9) binary value 42.
       linkage section.
       01 a pic s9(9) binary.
       procedure division using by value a.
       if address of a = null
           set address of a to address of w
       end-if
       display "A " a
       display "Z " z " W " w
       goback.
       end method "m1".
       end object.
       end class K.
```

`cobaltite run --dialect IBM` 显示：

```text
A 000000007
Z 000000055 W 000000042
```

把整个 `IF` 换成 `SET ADDRESS OF A TO ADDRESS OF W` 后，显示 `A 000000042`。

| 受影响者（IBM，方法使用参数的 `ADDRESS OF`，或使用与它同一存储的数据项的 `ADDRESS OF`） | 早先的 Cobaltite | 现在 | 处理方法 |
| --- | --- | --- | --- |
| 任何对其 `ADDRESS OF` 的使用 | 实参的值写到该方法存储的第一个数据项上，没有消息；或者运行停止并提示 `A is used, but it has no address` | 该数据项保持原值，A 持有实参 | 无需处理；请检查这种运行写出的数据 |
| `IF ADDRESS OF A = NULL SET ADDRESS OF A TO ADDRESS OF W` | 条件为真：A 就是 W | 条件不为真：A 是实参 | 如果 A 应当是 W，请去掉 `IF`，只写 `SET` |
| 参数 B 重定义 A，而 A，或同样重定义 A 的 D，在 `IF ADDRESS OF D = NULL … ELSE` 之后当作数据使用 | 条件为真，所以从未执行到该使用；或者运行在该处停止 | 在运行之前被拒绝：`not supported: D, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: use B, or write SET ADDRESS OF D TO ADDRESS OF B before it`（p. 264） | 按消息处理 |
| 对重定义参数 A 的 B，或对与带 `REDEFINES` 的参数同一存储的数据项使用 `SET ADDRESS OF` | 被拒绝：`not supported yet: setting the address of B, …` | 可以运行 | 无需处理 |

<a id="the-word-program-after-call"></a>
## CALL 之后的 PROGRAM 一词

**`CALL PROGRAM "SUB"` 在每种方言中都在运行之前被拒绝。** 早先的 Cobaltite 对 Micro Focus、IBM 和 GnuCOBOL 把它当作 `CALL "SUB"` 运行。如果被调用的程序应当返回调用者，请去掉该词。

| 方言 | 原因 | 消息 |
| --- | --- | --- |
| Micro Focus | 该写法属于 Data General Interactive COBOL，需要指令 `DG`（HRLHLHDDGI01U914、HRCDRHCDIR2O）。有 `DG` 时它就是 `CHAIN`，但 `CALL PROGRAM` 同样被拒绝：请写 [`CHAIN`](#chain)，`run` 和编译后的程序会执行它 | `PROGRAM after CALL is syntax of Data General Interactive COBOL` |
| IBM | `CALL` 的格式中没有该词（Enterprise COBOL 6.4 Language Reference，p. 318） | `the CALL statement does not have PROGRAM` |
| GnuCOBOL | cobc 3.2 拒绝它 | `cobc 3.2 does not take PROGRAM after CALL` |

不受影响：程序名之前的调用约定助记名，如 `CALL C0 "SUB"`；以及使用 `REMOVE"PROGRAM"` 时名为 `PROGRAM` 的数据项。

<a id="return-code-of-a-program-of-another-dialect"></a>
## 其他方言程序的 RETURN-CODE

**程序以数值得到它所调用程序的 `RETURN-CODE`，两者方言不同时也是如此。** 它“set to the value of the RETURN-CODE special register in the called program”（Enterprise COBOL 6.4 Language Reference，p. 24）。对 IBM 和 RM/COBOL，它是 `S9(4) BINARY`；对 GnuCOBOL 和 ISO 1985，它是 `S9(9) COMP-5`。

**Java 中尚未支持：Micro Focus 的程序用 `GOBACK GIVING` 或 `EXIT PROGRAM GIVING` 给出的数。** 其他方言调用者的 `RETURN-CODE` 保持原值，其 `CALL` 中 `RETURNING` 后的数据项得到被调用程序的 `RETURN-CODE`（未设置时为 0），且没有消息；`run` 和编译后的程序则得到该数。请在被调用的程序中写 `MOVE 7 TO RETURN-CODE` 和 `GOBACK`，代替 `GOBACK GIVING 7`，这样三种方式都正确。

GnuCOBOL 的程序调用 IBM 的程序。`cobaltite.toml`：

```toml
[source]
format = "fixed"
dialect = "gc"

[[override]]
files = "ibm/*.cbl"
dialect = "ibm"
```

`ORDERS.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       PROCEDURE DIVISION.
           CALL 'STOCK'
           DISPLAY 'STOCK GAVE ' RETURN-CODE
           MOVE 0 TO RETURN-CODE
           GOBACK.
```

`ibm/STOCK.cbl`，带有 `DYNAM`，没有它 `compile` 会拒绝把两者放在一起：

```cobol
       CBL DYNAM
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       PROCEDURE DIVISION.
           MOVE 7 TO RETURN-CODE
           GOBACK.
```

`cobaltite run --project . ORDERS.cbl ibm/STOCK.cbl`、编译后的程序和翻译成 Java 的程序都显示：

```text
STOCK GAVE +000000007
```

| 程序 | 早期版本 | 现在 | 怎么办 |
| --- | --- | --- | --- |
| IBM 与 GnuCOBOL 或 ISO 1985（无论哪一方调用），以及 GnuCOBOL 或 ISO 1985 调用 RM/COBOL，用 `run` | 被调用的程序返回时崩溃，没有程序写到 `RETURN-CODE` 时也是如此 | 运行继续 | 无需处理 |
| 同样的程序，编译后 | 7 变成 1792；如果调用者是 IBM 的程序，它的 `WORKING-STORAGE` 还有两个字节被覆盖 | 7，不覆盖任何内容 | 重新编译该运行的所有程序，并检查这样的运行写出的数据 |
| 规则文件给其中一个程序设置了不同 `byte-order` 的两个程序，用 `run` 和编译后 | 7 变成 117440512 | 7 | 重新编译 |
| IBM 的程序调用给出四位以上数字的程序，在 Java 中 | 70007 | 7：前面的数字丢失，与 `MOVE` 和 `run` 相同 | 重新翻译，并只给出最多四位的数 |

### 被调用程序的首部带有 RETURNING

**不带 `RETURNING` 的 `CALL` 调用首部带有它的其他方言程序时，如果该数据项的长度不是 `RETURN-CODE` 的 4 个字节，`run` 就会停止。** 这适用于 GnuCOBOL 和 ISO 1985 的调用者。使用同一个 `cobaltite.toml`，`ASKS.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(4) COMP.
       PROCEDURE DIVISION.
           CALL 'PRICE'
           DISPLAY 'DONE'
           GOBACK.
```

`ibm/PRICE.cbl`：

```cobol
       CBL DYNAM
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 R PIC S9(4) COMP.
       PROCEDURE DIVISION RETURNING R.
           MOVE 7 TO R
           GOBACK.
```

`cobaltite run --project . ASKS.cbl ibm/PRICE.cbl` 在 `PRICE` 返回时停止，早期版本在此崩溃：

```text
not supported: PRICE has RETURNING in its header, and is called without it: R has 2 bytes, and RETURN-CODE has 4. Give the CALL the phrase RETURNING, with a numeric item described as R, or with PIC 9 of its length where R has digits as characters
```

**怎么办：** 给 `CALL` 加上该短语，数据项的描述与 `R` 相同。这样 `run`、编译后的程序和 Java 都显示 `DONE`：

```cobol
           CALL 'PRICE' RETURNING N
```

- 如果数据项是由数字组成的字符，如内容为 `0042` 的 `PIC X(4)`，就写同样长度的数字项 `PIC 9(4)`。`java` 拒绝这种写法，因为它要求两个数据项的描述相同。
- 该短语只接受数字项。对于组项，或不是数字的字符，只能修改首部。
- 4 个字节的数据项照旧继续：`RETURN-CODE` 得到它的字节。带 `OCCURS DEPENDING ON` 的组项按程序返回时的长度计算。
- 编译后的程序没有该短语也会继续，`RETURN-CODE` 中没有该数据项的值：尚未与 `run` 相同。`java` 拒绝这样的 `CALL`。

### Micro Focus 的程序调用其他方言的程序

**这样的运行在 `CALL` 处停止，`run`、编译后的程序和 Java 都是如此。** Micro Focus 从系统区取得程序返回的内容（HRLHLHPDF804），而其他方言的程序没有系统区。如果 `ORDERS.cbl` 使用 `dialect = "mf"`，消息是：

```text
the size of the system area of STOCK is not known, as that of addresses is not
```

- 早期版本在 Java 中对 GnuCOBOL 和 ISO 1985 执行了该 `CALL`，对 IBM 则以 `RTNCODE-SIZE` 停止。
- **怎么办：** 没有任何方式能一起执行这两者。请给两个程序同一种方言。
- 反过来，其他方言的程序调用 Micro Focus 的程序，可以运行，但在 Java 中得不到 `GIVING` 给出的数：`RETURN-CODE` 或 `RETURNING` 后的数据项（[见上文](#return-code-of-a-program-of-another-dialect)）。

<a id="chain"></a>
## CHAIN 语句

**Micro Focus 的 `CHAIN` 在 `cobaltite run` 和编译后的程序中执行。**它把控制权交给同一个运行中的另一个程序，使其成为新运行单元的主程序，并且不返回。Java 拒绝含 `CHAIN` 的程序（`not supported in Java: CHAIN is not executed yet`）；其他方言保持 `not supported: chain …`。该语句只属于 Micro Focus。

- **目标**是字面量或字母数字数据项，其值为一个独立 `PROGRAM-ID` 的名字。转向发出 `CHAIN` 的程序自身、在另一个程序内部的程序，或 `ENTRY` 点名字，都会被拒绝（`HRLHLHPDF806`）。数据项中的名字在语句执行时查找，规则与 `CALL` 的 `CASE`、`FOLD-CALL-NAME`、`MAPNAME` 和 `TRUNCCALLNAME` 相同。
- **`USING` 传递值。**`CHAIN "S" USING X` 用发出 `CHAIN` 的程序的 COBOL `MOVE` 规则，把每个标识符的值移入 `S` 头部的对应参数：按 PICTURE 和 USAGE 转换、截断与填充；其中一方是组时移动字节。[`MOVE` 不能做的会使运行停止](#chain-using-停止或得到另一个值的程序)。手册页之间存在矛盾：`HRLHLHPDF806` 说该操作移动值，而 `HRLHLHPDF804` 按 `BY REFERENCE` 共享存储；以语句所在的页 `HRLHLHPDF806` 为准。值进入新运行单元的存储，而不是发出 `CHAIN` 的程序或其调用者的存储，所以以后再次调用这些程序不会改变它。
- **所有程序都被取消。**发出 `CHAIN` 的程序以及它调用过的每个程序都被取消（`HRLHLHPDF805`、`HRLHLHPDF806`）：文件被关闭，`CBL_ALLOC_MEM` 得到的存储被释放，程序再次运行时数据回到初始值。与 `CANCEL` 不同，正在活动的程序也会被取消。
- **`EXIT PROGRAM` 在作为新主程序的程序中没有效果**：程序在它之后继续执行，`GOBACK` 或程序结束以它的 `RETURN-CODE` 或 `GOBACK GIVING` 的数据项结束运行。
- **`ON EXCEPTION` 与 `ON OVERFLOW`** 在没有该名字的程序时执行短语，随后在 `END-CHAIN` 之后继续，此时不取消任何程序。没有短语时，运行以 `CHAIN: there is no program NAME` 停止。`HRLHLHPDF806` 允许 `CHAIN` 写程序的[文件名](program-names.md#a-program-called-by-the-name-of-its-file)，但尚不执行，有短语时也拒绝：`CHAIN of FOO, the file name of the program BAR, is not yet executed`。请写它的 `PROGRAM-ID` 的名字。即使写了短语，其他任何拒绝都会结束运行。
- **`PROCEDURE DIVISION CHAINING`** 等价于 `USING`（`HRLHLHDPF602`），只对 Micro Focus 接受（规则 [`types.chain`](../execution/semantic-rules.md)）。

尚未执行，在运行前或在语句处被拒绝（消息以 `not supported: …` 开头）：标识符 `BY REFERENCE` 以外的 `USING` 形式（BY CONTENT、BY VALUE、字面量、`OMITTED`、`ADDRESS OF`、指针数据项），数据项中的名字加 `USING`，操作数个数与头部参数个数不同，在用于 CICS 的程序中、在含 `EXTERNAL` 记录或文件或 `EXEC SQL` 的运行中、在 `cobaltite test` 中、在另一个程序内部的程序中执行 `CHAIN`。头部带 `RETURNING` 的目标按头部所在页被拒绝，不是因为该形式尚未实现。

下面的例子用 `cobaltite run --dialect MF --format FREE chain.cbl` 运行，编译后运行也一样，输出 `M ABC after`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(5) VALUE "ABCDE".
PROCEDURE DIVISION.
DISPLAY "M " NO ADVANCING
CHAIN "S" USING X
DISPLAY "not run"
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
PROCEDURE DIVISION USING P.
DISPLAY P NO ADVANCING
EXIT PROGRAM.
DISPLAY " after"
GOBACK.
END PROGRAM S.
```

拒绝时的消息（运行打印的原话）：

- 在程序 `M` 中 `CHAIN "M"`：`CHAIN of M: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)`。
- `CHAIN "S" USING BY CONTENT X`：`not supported: CHAIN USING BY CONTENT is not yet executed: CHAIN USING takes identifiers BY REFERENCE here`。
- `CHAIN N USING X`，其中 `N` 是数据项：`not supported: CHAIN of a name in an item with USING is not yet executed`。
- 运行中有 `EXTERNAL` 记录或文件：`not supported: CHAIN in a run with EXTERNAL data or files is not yet executed: HRLHLHPDF805 and HRLHLHPDF806 do not tell whether EXTERNAL data is kept and EXTERNAL files stay open`。
- 运行的输入描述中有 `[opentp1]`（[OpenTP1](input/README.md#opentp1)）：`not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process`。
- `CHAIN "S"`，而 `S` 的头带 `RETURNING`：`S gives back R with RETURNING, so it has to be called by another program`。
- Java：`not supported in Java: CHAIN is not executed yet`。

### CHAIN USING 停止或得到另一个值的程序

**`CHAIN USING` 所做的与从该项到参数的 `MOVE` 相同。**`MOVE` 的页面（`HRLHLHPDFA02`）禁止的，运行在 `CHAIN` 处以 `MOVE` 的消息停止，此时还没有移动任何值；程序之前显示的内容保留。任何一侧是组时，参数得到字节。起作用的是发出 `CHAIN` 的程序的指令，不是目标程序的：`HOST-NUMMOVE`、`RM`、`TRUNC"ACU"`、`DE-EDIT"1"` 和 `SIGNDISCARD`。只涉及 Micro Focus，`run` 和编译后的程序。[`check --json --for run,compile`](json.md#runcompile-和-java-拒绝的内容) 报告每个必定停止的 `CHAIN`（`check.calls.chain`）；取决于值的情况不报告。

**字节没有值的数据项在 `CHAIN` 处停止运行。**在变量不存在的 `ACCEPT G FROM ENVIRONMENT` 之后，`CHAIN "S" USING G` 以 `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined` 停止（HRLHLHPDF801）；带 `HOSTFD` 时，记录区没有的字节以 `UFI040` 或 `UFI041` 使其停止。请在 `CHAIN` 之前给该项赋值；保留这些字节原样的 `INITIALIZE` 不会使它停止，运行继续并提示这些字节的使用（[未定义字节](other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)）。

以下情况会停止：

| 操作数与参数 | 旧版 Cobaltite | 消息 | 怎么做 |
| --- | --- | --- | --- |
| 带小数的数到 `PIC X`、`JUSTIFIED` 或字母数字编辑项 | 没有小数点的数字 | `P cannot receive a number with decimals` | 先 `MOVE` 到 `-(4)9.99` 这样的项，再传该项；只要数字时，传一个重定义它的 `PIC X` 项 |
| 数或数字编辑项到 `PIC A` | 它的字符 | `A is numeric, so it cannot be moved to P, which is alphabetic` | 先 `MOVE` 到 `PIC X` 项，再传该项 |
| `PIC A` 或字母数字编辑项到数、数字编辑项、`COMP-1` 或 `COMP-2` | 内容是数字时得到该数 | `A is alphabetic, so it cannot be moved to P, which is numeric` | 先 `MOVE` 到 `PIC X` 项，再传该项 |
| `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG` 或 `BINARY-DOUBLE` 到 `PIC X`、字母数字编辑项或组 | 它的数字 | `A cannot be moved to P: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)` | 到字符项：先 `MOVE` 到位数足够容纳该类型的项（见下）。到组：把操作数放进一个组 |
| 从 Visual COBOL 4.0 起，`PIC X(8)` 的 `COMP-X` 或 `COMP-5` 到字符项 | 18 位数字 | `not supported: A, PIC X(8) COMP-X or COMP-5, moved to characters, …`，带 `UAR021` | 先 `MOVE` 到 `PIC 9(20)`，再传该项；`PIC 9(18)` 与以前一样显示 18 位，更大的数会丢失前两位。也可以接受该点：`--unspecified UAR021=unguaranteed` |
| `COMP-1` 或 `COMP-2` 到 `PIC X` | 内部错误 | `not supported: this MOVE to P, as only numbers are moved to and from floating point` | 先 `MOVE` 到数或数字编辑项，再传该项 |
| 对象引用到 `PIC X` | 可以运行 | `A is an object reference, which is set with SET, not moved` | 没有办法：不存在这样的值 |
| DBCS 项到更长的 `PIC X` | 可以运行 | `not supported: moving A to P, which would be padded: …` | 使用同样长度的参数 |
| 数到 DBCS 项 | 可以运行 | `this cannot be moved to P, which is of class DBCS: …` | 使用 `PIC X` 参数 |
| `RM`：字符到 `COMP`、`COMP-3` 或 `COMP-5` | 该数 | `not supported: moving characters to P with RM, as it is not of USAGE DISPLAY` | 用 `MOVE FUNCTION NUMVAL(A)` 移到一个数，再传它 |
| `DE-EDIT"1"`：含空格、小数点或符号的数字编辑项到数 | 该数 | `not supported: moving A with DE-EDIT"1", …`，带 `UDI033` | 用 `MOVE FUNCTION NUMVAL(A)` 移到一个数，再传它 |
| `HOST-NUMMOVE`（也包括由 `DIALECT"OS390"` 设定的）：含其他字符的 `USAGE DISPLAY` 数 | 它的字符，或错误 163 | `not supported: moving A with HOST-NUMMOVE, as its characters are not a valid number` | 先用 `IF A IS NOT NUMERIC` 检查，或给该项一个值 |
| 任何操作数，而程序使用重定义参数的更长记录，超出了实际传递的内容 | 值写满整个记录，或为空格 | `Q goes up to byte 10, but the program was called with something of 3 bytes` | [把数移到更大的项，或在头部写更长的记录](#重定义参数的更长记录) |

以下情况继续运行，但得到另一个值：

| 操作数与参数 | 旧版 Cobaltite | 现在 | 怎么做 |
| --- | --- | --- | --- |
| 数到组 | 它的数字，符号丢失 | 它的字节 | 需要数时，把组中的项作为参数 |
| 组、或者含多个项或一个组的级别 66，到数或编辑项 | 该数，或错误 163 | 它的字节 | 传组中的项 |
| `COMP-1`、`COMP-2` 或外部浮点项到组 | 内部错误，或被拒绝 | 它的字节 | 无需处理 |
| 带 `OCCURS DEPENDING ON` 的组到 `JUSTIFIED` 或编辑参数 | 为所有出现次数补了空格 | 实际有的出现次数 | 无需处理 |
| `RM`：字符到 `USAGE DISPLAY` 的 `PIC 9` | `0012` | `  12`，与 `MOVE` 相同 | `FUNCTION NUMVAL` |
| `TRUNC"ACU"`：位数过多的数到 `COMP-5` | 全部数字 | 按 PICTURE 截断 | 使用位数更多的参数 |
| 被转入的程序以另一种顺序用自己的参数继续 `CHAIN`，或它调用的程序又 `CHAIN` 回它 | 同一个值出现两次 | 每个参数得到自己的值 | 无需处理 |
| 参数是数、编辑项、浮点项或 `JUSTIFIED`，并有[重定义它的更长记录](#重定义参数的更长记录) | 错误的值（例如 `000`）、错误 163 或内部错误 | `MOVE` 的值 | 无需处理 |

各二进制类型需要的位数：`BINARY-CHAR` 用 `PIC S9(3)`，`BINARY-SHORT` 用 `S9(5)`，`BINARY-LONG` 用 `S9(10)`，`BINARY-DOUBLE` 用 `S9(19)`；带 `UNSIGNED` 时为 `9(3)`、`9(5)`、`9(10)` 和 `9(20)`。参数至少要有同样的长度。

下面的程序以 `A cannot be moved to P: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)` 停止：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A BINARY-LONG VALUE -12.
PROCEDURE DIVISION.
CHAIN "S" USING A.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(12).
PROCEDURE DIVISION USING P.
DISPLAY "[" P "]"
GOBACK.
END PROGRAM S.
```

中间加一个项后显示 `[0000000012  ]`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A BINARY-LONG VALUE -12.
01 E PIC S9(10).
PROCEDURE DIVISION.
MOVE A TO E
CHAIN "S" USING E.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(12).
PROCEDURE DIVISION USING P.
DISPLAY "[" P "]"
GOBACK.
END PROGRAM S.
```

#### 重定义参数的更长记录

**被转入的程序使用这样的记录时，一旦超出实际传递的内容，运行就在该处停止。**例如 `01 P PIC X(3)` 上的 `01 Q REDEFINES P PIC X(10)`。无论 `P` 是哪种项，值都只进入 `P`，它后面只有实际传递的内容：

- `MOVE` 复制字符时（例如到 `PIC X`、`PIC A` 或组），可以使用该记录中与操作数等长的部分。操作数为 `PIC X(10)` 时，整个 `Q` 都可用。
- `MOVE` 生成另一个值时（例如数、编辑项或 `JUSTIFIED`），只能使用该记录中与 `P` 等长的部分，操作数更长时也一样。
- 这适用于每一种使用：`DISPLAY`、向该记录的 `MOVE`、`INITIALIZE`，或继续传递它。没有运行到这种使用的程序照常运行。

旧版把值写满整个更长的记录。因此 `P` 可能出错，例如 `PIC 9(3)` 得到 `000`，或运行以内部错误结束；`Q` 则显示带前导零的数，或字符后面的空格。

下面的程序显示 `[123]`，然后以 `Q goes up to byte 10, but the program was called with something of 3 bytes` 停止：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 B PIC 9(3) VALUE 123.
PROCEDURE DIVISION.
CHAIN "S" USING B.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(3).
01 Q REDEFINES P PIC 9(10).
PROCEDURE DIVISION USING P.
DISPLAY "[" P "]"
DISPLAY "[" Q "]"
GOBACK.
END PROGRAM S.
```

- **数：**把参数移到位数更多的项，操作数比参数长时也这样做。下面的程序显示 `[0000000123]`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 C PIC 9(3) VALUE 123.
PROCEDURE DIVISION.
CHAIN "S" USING C.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(10).
LINKAGE SECTION.
01 P PIC 9(3).
PROCEDURE DIVISION USING P.
MOVE P TO N
DISPLAY "[" N "]"
GOBACK.
END PROGRAM S.
```

- **字符（参数原为 `JUSTIFIED` 时也一样）：**在头部写更长的记录，让较短的记录重定义它。下面的程序显示 `[abc][abcde     ]`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 D PIC X(5) VALUE "abcde".
PROCEDURE DIVISION.
CHAIN "S" USING D.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 Q PIC X(10).
01 P REDEFINES Q PIC X(3).
PROCEDURE DIVISION USING Q.
DISPLAY "[" P "][" Q "]"
GOBACK.
END PROGRAM S.
```


## `LOCAL-STORAGE` 或 `LINKAGE` 中表的索引

**在可以调用自身的程序中，每次 CALL 对 `LOCAL-STORAGE SECTION` 或 `LINKAGE SECTION` 中表的索引都有自己的副本，并且在 CALL 给它赋值之前该索引没有值。** 对 Micro Focus 来说，有 `LOCAL-STORAGE SECTION` 的程序就是这样的程序，即使它从不调用自己（HRLHLHPDF40F；没有值：HRLHLHCPRO01U052，且 `DEFAULTBYTE` 不作用于它：HRLHLHPDF306）；对 IBM 来说，带 `RECURSIVE` 的程序和方法都是（Enterprise COBOL 6.4 Language Reference，第 74 和 203 页）。`LOCAL-STORAGE` 中的表在所有程序中都是如此。`SET … TO`、`PERFORM VARYING`（其 FROM）和 `SEARCH ALL` 给它赋值；`SET … UP BY` 不赋值。`run`、编译后的程序和 Java 给出相同的文字和相同的状态。

**CALL 没有给索引赋值时：**

| 使用 | 看到的结果 |
| --- | --- |
| 下标超出表（只写索引，或索引加、减一个数），以及从该索引开始的 `SEARCH`（格式 1，串行查找） | 运行以上面的消息停止：下标的情况为运行时错误（Micro Focus 在 UNIX 上状态 255，Windows 上 32，其他方言 3），带 `NOBOUND` 时为我们自己的限制，状态 3；`SEARCH` 的情况为我们自己的停止，状态 3。`SEARCH ALL` 给索引赋值，不属于这些情况 |
| 下标落在表内，例如带 `OLDINDEX` 时 9000 次出现的表在 CALL 开始时为 8224（两个空格） | 给出针对 T 的文字，并使用该编号的元素，与现在相同 |
| 其他使用，例如 `SET N TO X`、`IF X > 5`、`PERFORM UNTIL X > 5`、`SET X UP BY 1`、`PERFORM VARYING N FROM X`，以及包含更多运算的下标 | 警告 `run.data.undefined-bytes`，包含索引和解决办法；相同文字的使用合并为一行，带 ` (reached N times)`；运行以任何程序都不能依赖的数值继续 |

警告文字为 `the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start`；涉及表时为 `the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start`。该行 `warning: <text> (reached N times)` 在程序输出之后给出：`run`、编译后的程序和 Java 在结束时给出。`run --json` 给出它以及第一次使用的位置。下标（表内或表外）和 `SEARCH` 使用 `for T`；其他使用使用 `before it is used`。

例 1，一个在 LINKAGE 中的表的索引由一次 CALL 赋值、下一次 CALL 使用的程序：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           CALL "S" USING A
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           IF D = 0 SET X TO 1 ELSE SET X UP BY 1 END-IF
           MOVE 1 TO D
           DISPLAY T(X)
           GOBACK.
       END PROGRAM S.
```

它显示 `1`，第二次 CALL 对 `SET X UP BY 1` 给出：

```
warning: the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start (reached 1 times)
```

并在 `T(X)` 处以运行时错误停止（Micro Focus 状态 255）：

```
the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start
```

解决办法是把数值保存在 WORKING-STORAGE 中：`01 KEPT PIC 9(5) VALUE 1.`，开始时 `SET X TO KEPT`，GOBACK 前 `SET KEPT TO X`。它以状态 0 运行，不给任何提示，显示 `1`、`2`、`3`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           CALL "S" USING A
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       01 KEPT PIC 9(5) VALUE 1.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           SET X TO KEPT
           IF D = 0 SET X TO 1 ELSE SET X UP BY 1 END-IF
           MOVE 1 TO D
           DISPLAY T(X)
           SET KEPT TO X
           GOBACK.
       END PROGRAM S.
```

在每次 CALL 开始时 `SET X TO 1`，正如消息所说，运行结束状态为 0，不给任何提示，并显示 `1`、`2`、`2`：索引在每次 CALL 都从 1 开始，所以后面 CALL 的 `SET X UP BY 1` 得到 2：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           CALL "S" USING A
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           SET X TO 1
           IF D = 0 SET X TO 1 ELSE SET X UP BY 1 END-IF
           MOVE 1 TO D
           DISPLAY T(X)
           GOBACK.
       END PROGRAM S.
```

例 2，第二次 CALL 中 `SEARCH` 之前没有 `SET`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           DISPLAY "--"
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           ADD 1 TO D
           IF D = 1 SET X TO 2 END-IF
           SEARCH T AT END DISPLAY "END"
           WHEN T(X) = 3 DISPLAY "F" END-SEARCH
           GOBACK.
       END PROGRAM S.
```

第一次 CALL 找到元素，显示 `F`，调用程序显示 `--`。第二次 CALL 在 `SEARCH` 处以我们自己的停止结束（状态 3），消息为

```
the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start
```

并且这次 CALL 既不显示 `END` 也不显示 `F`。在每次 CALL 的 `SEARCH` 之前 `SET X TO 1`，则以状态 0 运行，不给任何提示，显示 `F`、`--`、`F`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           DISPLAY "--"
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           ADD 1 TO D
           IF D = 1 SET X TO 2 END-IF
           SET X TO 1
           SEARCH T AT END DISPLAY "END"
           WHEN T(X) = 3 DISPLAY "F" END-SEARCH
           GOBACK.
       END PROGRAM S.
```

**带 `OLDINDEX` 时**，9000 次出现的表在 CALL 开始时为 8224（两个空格），落在表内：作为下标使用（`MOVE ... TO T(X)`）时给出针对 T 的文字并修改 `T(8224)`，与现在相同；`SEARCH` 如例 2 停止（状态 3）。这是我们自己的行为：没有手册说明 SET 之前索引的值。

**没有递归的规则**（`run.recursion` 为 none 或 not-supported）在 `LOCAL-STORAGE` 中表的索引上有相同的生命周期：每次 CALL 都是新的。在能运行程序且具有这种递归的内置规则中，GnuCOBOL 和 ISO 1985 的起始值与今天第一次 CALL 时相同：1（rules/GC-run.toml 的 `FirstValue::Initialized` 下的 `initial_values()`，尽管那里没有 VALUE 的数据是 X"00"）。这些字节是我们自己的行为；这些方言没有关于 SET 之前索引值的手册页。这一部分不给出警告也不停止；下标超出表时按通常的下标消息停止，`SEARCH` 与现在一样运行。RM/COBOL、Hitachi、Fujitsu、ACUCOBOL-GT、NonStop 以及 ISO 2002 及以后，在内置规则下都不运行带 CALL 的程序：RM/COBOL 拒绝 CALL（其规则对 `run.program-names` 没有值，URR042），Hitachi 和 Fujitsu 没有完整的运行规则，ACUCOBOL-GT、NonStop 和 ISO 2002 及以后需要 `--rules`；给出 `--rules` 时，由所给的规则决定是否给出提示以及索引的值，与上面的 Micro Focus 和 IBM 相同。

| 受影响的程序 | 以前的 Cobaltite | 现在 | 怎么做 |
| --- | --- | --- | --- |
| 带 `LOCAL-STORAGE SECTION` 的 Micro Focus、带 `RECURSIVE` 的 IBM：`LOCAL-STORAGE` 或 `LINKAGE` 中表的索引在一次 CALL 中 SET，在下一次 CALL 中使用（run、编译后的程序、Java，状态相同） | 保留其值 | 在 `SEARCH` 处停止（状态 3），在下标超出表时停止（运行时错误：Micro Focus 255，Windows 32，其他方言 3；带 `NOBOUND` 时 3）；其他使用给出警告，数值也与以前不同 | 每次 CALL 开始时 `SET` 该索引，或把数值保存到 WORKING-STORAGE 中 |
| 同样的程序，在第一次 CALL 的第一次 `SET` 之前使用这样的索引（run、编译后的程序、Java） | `SEARCH` 执行 `AT END`（Micro Focus）或在 `WHEN` 处停止（IBM）；其他使用不提示地继续 | `SEARCH` 以该消息停止（状态 3）；其他使用给出警告；带 `OLDINDEX` 时表内下标给出警告并继续 | 同上 |
| GnuCOBOL 和 ISO 1985：`LOCAL-STORAGE` 中表的索引在一次 CALL 中 SET，在下一次 CALL 中使用 | 保留其值 | 每次 CALL 开始时为 1，与 cobc 3.2 相同；不给出提示 | 同上 |
| RM/COBOL、Hitachi、Fujitsu、ACUCOBOL-GT、NonStop 以及 ISO 2002 及以后：`LOCAL-STORAGE` 中表的索引在一次 CALL 中 SET，在下一次 CALL 中使用 | 保留其值 | 在内置规则下不运行带 CALL 的程序：RM/COBOL 拒绝 CALL，Hitachi 和 Fujitsu 缺少运行规则，其他方言需要 `--rules`；由所给的规则决定数值以及是否给出提示 | 使用 `--rules` 时，每次 CALL 开始时 `SET` 该索引，或不要依赖这些字节 |
| Micro Focus 和 IBM：调用自身的程序或方法，在 CALL 之后使用这种表的索引 | 得到内层 CALL 的索引 | 有自己的索引 | 无需处理 |
| 同上，CALL 外部有 `PERFORM … TIMES`，在 `run` 和编译后的程序中 | 在内层 CALL 的一轮之后结束 | 所有轮都执行 | 无需处理 |
| Micro Focus：同上，在一个表达式中用两个节作函数，或一个节调用自身，在 `run` 和编译后的程序中 | 得到内层 CALL 的结果或参数 | 有自己的结果或参数 | 无需处理 |
