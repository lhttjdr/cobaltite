# Micro Focus 的单元测试：`cobaltite test`

`cobaltite test` 如何运行 Micro Focus 的单元测试（MFUnit）。

相关：[coverage](coverage.md) · [json](../using/json.md) · [input](../using/input/README.md) · [文档目录](../README.md#文档目录)

`cobaltite test` 用解释器运行 Micro Focus Unit Testing Framework（MFUnit）的测试用例，就像 Visual COBOL
和 Enterprise Developer 中的 `mfurun` 那样。规则来自 Visual COBOL 11.0 的页面（日文版），5.0 至 10.0 以及
Enterprise Developer 5.0 至 11.0 的页面与之相同；另外还有教程 CBVCEL00_1100_NAUT 和
CBVCEL00_1100_01_JVUT。每条规则都注明了页面；`crates/cobaltite-interp/tests/entries.rs` 和
`apps/cobaltite-cli/tests/unit_test.rs` 中的测试引用这些页面。没有与这些产品做过比较。

```text
cobaltite test [-<运行器选项>]... <测试套件> [<其他源文件>]...
```

## 测试套件和测试用例

- 测试套件是第一个源文件中的第一个程序，相当于 `mfurun` 得到的 `.dll`。其他源文件是它调用的程序。
- 测试用例是名字以 `MFUT_` 开头的入口点。前缀之后名字相同的 `MFUS_` 和 `MFUE_` 是它的设置和拆卸
  （GUID-E6B7EBE0、GUID-12A1EE74）。PROGRAM-ID 以 `MFUT_` 开头的程序本身就是测试用例（GUID-03EA7C79）。
- 每个测试用例都像套件之前没有运行过一样运行，这就是默认的 `-isolate:true` 和 `-process:separate`
  （GUID-E3D17BF8）。先调用程序本身，然后依次是设置、测试用例和拆卸（GUID-E6B7EBE0）。它们在同一次运行中，
  所以 WORKING-STORAGE 和 RETURN-CODE 保持之前的调用留下的值（HRLHLHCLANU020）。
- 测试用例在返回码为 0、并且没有单元测试例程报告失败时通过（GUID-338FFB06、GUID-530BEEE6）。
  `GOBACK RETURNING` 只给出这一次调用的返回码（HRLHLHPDF907）；`MOVE … TO RETURN-CODE` 则会保留到拆卸。
- 套件由运行器调用，所以 `GOBACK RETURNING` 所指的不是[运行的状态](../using/status.md)：返回码是对它进行 `MOVE` 得到的值，与没有 `GIVING` 的 `CALL` 相同（HRLHLHPDF804），不是 `COMP-5` 的数据项也一样。不论 `RTNCODE-SIZE` 是什么，它的大小与地址相同。不是数字的字符或地址使测试用例以错误结束。`EXIT PROGRAM` 也返回运行器。三种运行方式都如此（测试 `a_test_case_gives_back_to_the_runner_as_to_a_caller_hrlhlhpdf804_guid_338ffb06`）。
- 测试用例按源文件中的顺序运行；没有页面说明顺序。
- 内置 `mfunit.cpy`，其中有各前缀、例程的名字和 `MFU-PASS-RETURN-CODE`。不带 `--project` 时，
  `cobaltite test` 会加上 `--dialect MF` 和 `--preprocess`。

## ENTRY

Micro Focus 的 `ENTRY` 语句（格式 1，HRLHLHPDF902）由 `cobaltite run` 和 `cobaltite test` 执行，`compile`
生成的程序和 Java 中也执行。程序 `apps/cobaltite-cli/tests/compile/entries*-mf.cbl` 在三者中做同样的事，失败时给出同样的消息
（`apps/cobaltite-cli/tests/compile.rs` 中的测试 `compiled_programs_do_what_run_does` 和
`crates/cobaltite-java/tests/files_and_calls.rs` 中的 `micro_focus_entry_points`）。

- 对该名字的 `CALL` 从 `ENTRY` 之后的下一条可执行语句继续。名字是字面量，或者字面量与级别 78 常量的连接，
  如 `MFU-TC-PREFIX & "Name"`。
- 入口点只能在程序本身被调用之后调用，`CANCEL` 之后也要重新调用程序本身（HRPGRHPROG03）。在此之前的调用会使程序停止。该页面把 MFENTMAP 功能作为例外，较早的手册则把静态链接的程序作为例外（Object COBOL 4.1、Server Express 2.0 和 4.0 SP2 的 `prlimi`）；这两种情况这里都不处理。
- 过程指针的 `SET ... TO ENTRY` 像 `CALL` 一样查找入口点（HRLHLHPDFC03），但 `FOLD-CALL-NAME` 不影响其中的名字（HRCDRHCDIR3F）。名字是否区分大小写，由语句所在的文件决定（[程序的名字](../using/program-names.md)）。如果入口点所在的程序此前没有被调用过，或者之后被 `CANCEL`，指针得到的是 "the address of a COBOL system error procedure"：通过它的 `CALL` 会使程序停止，即使后来调用了该程序也是如此。
- 包含在其他程序中的程序不能有 `ENTRY`（HRLHLHPDF902、HRPGRHPROG03）。超过 127 字节的名字会被拒绝：
  页面说名字截为 127 字节，但没有说对完整名字的 `CALL` 会找到什么（HRPGRHPROG03）。MAPNAME 像改变最外层程序的名字那样改变这些名字（HRCDRHCDIR8X）。
- `ENTRY ... USING` 得到对其名字的 `CALL` 的实参，按自己的顺序，并按自己的 `BY REFERENCE` 和 `BY VALUE`（HRLHLHPDF902）。它没有写出的形参这时没有地址，除非 `STICKY-LINKAGE` 保留它（HRCDRHCDIR6S）。Java 中尚不支持。
- 拒绝：调用约定与首部不同的 `ENTRY`、带 `RETURNING` 的 `ENTRY`，以及 CICS 或 IMS 程序中带 `USING` 的 `ENTRY`；还有控制从前一条语句来到 `ENTRY`。
  HRLHLHPDF902 和 HRPGRHPROG03 没有说明这时会怎样，[查找过的资料](#查找过的资料)中列出的页面也没有。
- 初始程序每次被调用时都从初始状态开始（HRLHLHCPRO01U042），如同 `CANCEL` 之后，所以它返回之后不能调用它的入口点。
- 只在 Java 中拒绝：在另一条语句的语句块中的 `ENTRY`（如没有结束符的 `IF` 中），HRLHLHPDF902 规定翻译为 JVM COBOL
  时不允许；同一句子中 `ENTRY` 之前的 `NEXT SENTENCE`；以及对这时可能正在运行的程序、或程序头的 `USING` 之后有数据项的程序的入口点的
  `CALL`，因为 Java 中每个程序只有一个对象，其参数是该对象的字段。

`cobaltite test` 用解释器运行测试套件。加上 `--compiled` 时，它像 `cobaltite compile` 那样编译套件（给出 `--clang` 和
`--native-lib` 时使用它们），并按 `-process:separate` 的规定让每个测试用例在自己的进程中运行："one for the test runner and one for
each test case within the run"，因此 "the parent test runner process can log errors and continue with the test run in the event
of a test case failure"（GUID-E3D17BF8，Visual COBOL 9.0 英文版）。在该进程中，运行时先调用程序，再调用设置、测试用例和清理入口点，
提供单元测试例程，并把每次调用的结果告诉运行器；规则和消息与解释器相同，文本报告中 `interpreted` 的位置写作 `compiled`
（`apps/cobaltite-cli/tests/unit_test.rs` 中的测试 `test_suites_do_the_same_compiled_and_in_java`）。加上 `--java` 时，它像
`cobaltite java` 那样翻译套件，并生成以同样方式运行一个测试用例的类 `CobaltiteUnitTest`，用 `javac` 编译，再用 `java`
让每个测试用例在自己的 JVM 中运行；两者都必须在 `PATH` 上。文本报告写作 `in Java`。Java 的运行时错误与解释器一样说明出错的位置，
因此三种运行的消息相同；Java 不翻译的内容，例如调用
未给出的程序的 `CALL`，在运行之前就被拒绝，代码为 42。

测试用例结束时，它没有关闭的文件会被关闭，运行时错误之后也是如此，因此已写入的内容会保存下来。如果这样的文件无法写入，该测试用例就以 `F could not be written` 出错；如果之前已有运行时错误，则报告那个错误。三种运行都一样（测试 `files_left_open_at_an_error_are_saved_guid_4f11d926` 和 `files_left_open_which_cannot_be_written_guid_e3d17bf8`）。

## 单元测试例程

单元测试例程（GUID-D6AC86CD）中的以下例程，只在 `cobaltite test` 运行的测试用例中可用：

| 例程 | 页面 | 参数 |
| --- | --- | --- |
| `MFU_ASSERT_FAIL`、`MFUFMSG` | GUID-4F11D926、GUID-7412461D | 按引用传递的消息，按值传递的长度 |
| `MFU_ASSERT_FAIL_Z`、`MFUFMSGZ` | GUID-E42A30E9、GUID-655B7E7E | 以 null 结尾的消息 |

拒绝：`CALL` 的 `RETURNING` 之后有数据项（页面中没有这个短语，[UCA040](../unspecified-behaviour.md#已登记的点)）、长度超过项的大小、消息中没有 null、在设置或拆卸中或在 `cobaltite test` 之外调用这些例程，以及用于数据驱动测试的
`MFU_GET_FILE` / `MFUGETF`（GUID-232346CA、GUID-80E9EDC2）。

## 运行器的选项

这些是 `mfurun` 的选项（GUID-E3D17BF8）。也可以同时给出 Cobaltite 自己的选项，如 `-I` 或 `--project`。

| 选项 | |
| --- | --- |
| `-testcase:name,…` | 只运行这些测试用例，名字与报告中显示的一样（`MFUT_…`），如同测试夹具文件中的节（GUID-D730F1F8）。`-testcase:@file` 被拒绝：没有页面说明文件的写法 |
| `-verbose[:true\|false]` | Cobaltite 显示每个测试用例的结果。屏幕输出是 Cobaltite 自己的，不是 `mfurun` 的 |
| `-ignore-return-code[:true\|false]` | 返回码不会使测试用例失败 |
| `-report:printfile`、`noprintfile`、`junit`、`nojunit` | 文本报告（默认）和 JUnit 报告 |
| `-reportfile:file`、`-outdir:folder` | 文本报告的名字，默认为 `<套件>-report.txt`；报告所在的文件夹，默认为当前文件夹。没有 `-outdir` 时，其他文件夹中的套件会被拒绝（42），除非没有报告：`-outdir` 的说明把报告放在运行测试的目录（GUID-E3D17BF8），而 GUID-F0EE10E3 把它放在套件所在的目录（Visual COBOL 9.0 的英文页面也是如此） |
| `-junit-packname:name` | JUnit 报告的包名，JUnit 报告需要它 |
| `-process:separate`、`-isolate:true` | 默认值；`single` 和 `false` 被拒绝，因为没有页面说明这时测试用例共享什么 |

其他所有选项都会被拒绝，退出码为 42：`-report:markdown`、`-report:timings-csv`、`-trait`、测试夹具文件
（`.mfu`、`-generate-mfu`）、数据驱动测试、`-jit`、调试器、`-application-exe`、`-jenkins-ci`、`-silk-central`、
`-diagnostics-color`、`-high-res-timer`、`-generate-flist` 和 `-shortcuts`。

Cobaltite 自己的 `--coverage[=<file>]` 和 `COBALTITE_COVERAGE` 统计每个测试用例的语句、过程和分支，放在以测试用例命名的会话中，解释执行和 `--compiled` 都可以；`--java` 时由 JaCoCo 统计（[coverage.md](coverage.md#单元测试)）。

## 报告和退出码

- 文本报告采用 GUID-F0EE10E3 的格式：通过（`Completed / Passed`）或出错的测试用例，以及时间和返回码，
  最后是汇总。"Overall Result : Passed" 来自 CBVCEL00_1100_NAUT（第 26 页）。前两行写的是 Cobaltite。
- JUnit 报告每个测试用例一个文件 `TEST-<包名>-<测试用例>.xml`（GUID-E3D17BF8），与 GUID-8BC34B95 的图一致。
  出错的测试用例有 `error` 元素，其 message 是错误的第一行。
- 错误是 Cobaltite 对使程序停止的原因的说明，带有它在源文件中的位置。
- 报告如何表示失败的测试用例，没有页面给出：Status 行、消息和 `<failure>` 元素。所以有这样的测试用例时不写报告，
  退出码为 42。不写报告时（`-report:noprintfile`），运行以退出码 1 表示失败。
- 退出码是 GUID-C5A44CCA 中的：0 全部通过，1 有一个或多个失败或出错，32 参数无效，34 套件不存在，
  35 没有这个测试用例或一个也没有，36 源文件有错误，38 无法写报告，42 被拒绝的内容。
- `--json` 是 Cobaltite 自己的选项：把每个测试用例的结果写成一个 JSON 文档，代替标准输出上的行，退出码不变（json.md 的“test 的文档”）。
- 没有手册说明、但某个级别接受的行为点（[手册没有确定的行为](../unspecified-behaviour.md)），例如 `UCA040`，其警告按每个测试用例写到标准错误，与 `cobaltite run` 相同。使用 `--json` 时，它们是该测试用例的列表 `unspecified`；`--compiled` 和 `--java` 的警告在该测试用例的 `errors` 中。
- 运行时被拒绝的内容也以 42 结束：测试用例中的 STOP RUN，程序本身、设置或拆卸的返回码不为 0，以及解释器不支持的内容。

## 尚未支持

- 测试用例的元数据（`MFUM_`）、数据驱动测试（`MFUDS_`、`MFUDE_`）以及全局入口点（`MFUGM_`、`MFUGA_`）：
  有这样的入口点的套件会被拒绝。超时和测试夹具文件也还没有做。
- 项 `MFU-MD-…` 和 `MFU-DD-…`（没有页面给出它们的完整描述）以及 `MFU-FAIL-RETURN-CODE`（没有页面给出它的值）：
  `mfunit.cpy` 中没有它们，所以使用它们的程序无法编译。
- 不检查 GUID-EA6054B9 的限制（测试用例中不能有本机面向对象 COBOL 和用户界面的语法）。

## 查找过的资料

- 失败的测试用例的文本报告、`<failure>` 元素和 `MFU-FAIL-RETURN-CODE` 的值：Visual COBOL 5.0 至 11.0 和
  Enterprise Developer 5.0 至 11.0 的 MFUnit 页面（日文版；GUID-56868D50、GUID-D6AC86CD、GUID-10D3F8CE
  及其下的页面），以及 CBVCEL00_1100_NAUT 和 CBVCEL00_1100_01_JVUT。示例中用到 `MFU-FAIL-RETURN-CODE`，
  但都没有给出它的值。microfocus.com 对英文页面返回 403；Visual COBOL 9.0 for Eclipse（UNIX）的 76 个 MFUnit 页面中，
  Wayback Machine 保存了 59 个，都是 2025 年的快照
  （`http://web.archive.org/web/<capture>id_/https://www.microfocus.com/documentation/visual-cobol/vc90/EclUNIX/<page>`，
  每个都在 `reference/micro-focus/visual-cobol-9.0-en-unix/sources.tsv` 中），其中也没有这些：它们说的与日文页面相同，
  GUID-338FFB06 说运行到结束、没有调用表示失败的例程或返回码为零的测试用例算作通过，GUID-5C286FF5 和 GUID-82574520
  使用 `goback returning MFU-FAIL-RETURN-CODE` 但没有给出它的值。其余 17 个没有被保存。
- 同样的内容又通过 docs.rocketsoftware.com 的搜索查了 Visual COBOL 和 Enterprise Developer 7.0 至 12.0 的英文和日文页面（[evidence.md](../evidence/micro-focus.md#mfunit-failed-test-cases)）：
  - 12.0 的 GUID-F0EE10E3 仍然只有通过或出错的测试用例；
  - GUID-82AD0B05 使用 `MFU-FAIL-RETURN-CODE` 但没有给出值；
  - 没有页面给出失败的测试用例的 Status 行或 `<failure>` 元素。7.0 至 9.0 的 Jenkins 示例只显示控制台：`Completed test case : … - Failed`。
- 控制落入 `ENTRY`：这里有的每个版本中的 `ENTRY` 语句页面都没有提到，它们都只说明对该名字的 `CALL`。这些页面是：
  Object COBOL 4.1（以及 UNIX 版 4.1.20 和 Developer Suite 4.1.40）、Net Express 3.0、3.1 和 4.0、Server Express 1.0 至
  2.2 SP1 的 `lrpdf9`，Server Express 2.2 和 4.0 SP2 日文版的 `lrpdf9`；Net Express 5.0 和 Server Express 5.0 的
  `lhpdf902`；Visual COBOL 3.0 至 11.0 和 Enterprise Developer 2.1 至 11.0（日文版）的 HRLHLHPDF902。此外还有：
  Visual COBOL 11.0 的 HRPGRHPROG03；Object COBOL 4.1 以及 Server Express 2.0 和 4.0 SP2 的 `prlimi`、`prwrit` 和
  `prcall`（入口点）；Server Express 4.0 SP2 的 `lhpdf40q` 和 `lhpdf620`；以及 Personal COBOL 1.1 的类库源代码，
  其中没有 `ENTRY` 语句。Net Express 5.0 日文版的 PDF 无法读出文本。
