# T1310: what changes together with the code

- FIRST: the result of the web search for UOO134 (manual-researcher, branch evid-0101). FILES-1548, 1549 and the guide row on "copy" wait for it.
- The rows FILES-1530 to 1565 get their programs in `file_cases.txt` (`d.py`, names in `rule-against-rows.log`), `file_cases` as test and `yes` in the three ways, but where the row says `no` or `n/a`; MFC-048 to 056 (several sources) in `with_data.rs`. FILES-1545 and 1544 need no more than the count of the records.
- Registry `crates/cobaltite-rules/unspecified/objects.toml`: `[UOO134]`, name `unspecified.objects.copy-with-open-file`, class `unknown`, scope `MF`, what "whether the copy of an object has the file open which the object has open", `unguaranteed` = the copy has it closed; searched: the pages in the design and the web search, which has to be done first (evidence section `mf-copy-open-file`). `Unspecified.java`, `docs/unspecified-inventory.tsv` and `docs/unspecified-behaviour.md` (en, zh, ja) with it.
- `docs/dialects/compatibility/oo-micro-focus.md`, en, zh, ja: at `OBJECT`: each object has its own connector for an internal file of the paragraph, each class object for one of `CLASS-OBJECT`, an `EXTERNAL` one is shared; at `finalize`: it closes them; at `copy`: refused with an open file; at class extensions and `WITH DATA`: the refusals.
- `docs/using/other-results.md`, en, zh, ja, first table and the section `files-of-objects` with the example FILES-1530 (each object its own file) and FILES-1540 (`EXTERNAL`), run by a test:

en:
| Micro Focus, compiled programs: [a file described in the `OBJECT` or `CLASS-OBJECT` paragraph](#files-of-objects) which two objects use | All objects shared one open file: the second `OPEN` got 41 and its records went into the file of the first | Each object has its own file, as the manual says. A program which opens it in one object and uses it in another gets 48, 47 or 42 | Describe the file as `EXTERNAL`, or in `CLASS-OBJECT` and use it with class methods |
| Micro Focus: `"finalize"` of an object with an open file, compiled and in Java | It stayed open to the end of the run | It is closed; a file with `EXTERNAL` stays open | Close it later through another object only if it is `EXTERNAL` |
| Micro Focus: `"copy"`, `"basicCopy"` or `"deepCopy"` of an object with an open file, compiled and in Java | The copy used the open file (compiled) or had it closed (Java) | The run stops: `not supported: a copy of an object whose file G is open…` | Close the file before; or `--unspecified UOO134=unguaranteed`, with which the copy has it closed |
| Micro Focus: `WITH DATA` where the class which inherits, or the one it inherits from, describes a file in the same paragraph | Wrong values in the inherited items; right only where one of the two classes alone used its data | `run` and `compile` refuse it | Describe the file as `EXTERNAL`, or in the body of the class which has it |
| Micro Focus: a file in a paragraph of a class extension, in Java | It ran | Refused, as such a class has no `FILE SECTION` | Describe the file in the class which it extends |
| IBM: a `FILE SECTION` in the `FACTORY` or `OBJECT` paragraph | It ran in `FACTORY`, or where nothing used it | Refused: only a program and a method have one | Describe the file in the method |

zh:
| Micro Focus，编译后的程序：两个对象使用[在 `OBJECT` 或 `CLASS-OBJECT` 段中描述的文件](#files-of-objects) | 所有对象共用一个打开的文件：第二个 `OPEN` 得到 41，其记录写进第一个对象的文件 | 每个对象有自己的文件，与手册一致。在一个对象中打开、在另一个对象中使用的程序得到 48、47 或 42 | 把文件描述为 `EXTERNAL`，或放在 `CLASS-OBJECT` 中并用类方法访问 |
| Micro Focus：对文件仍打开的对象执行 `"finalize"`，编译后的程序和 Java | 文件一直打开到运行结束 | 文件被关闭；`EXTERNAL` 文件保持打开 | 只有 `EXTERNAL` 文件才能之后由别的对象关闭 |
| Micro Focus：对文件仍打开的对象执行 `"copy"`、`"basicCopy"` 或 `"deepCopy"`，编译后的程序和 Java | 副本使用那个打开的文件（编译），或副本的文件是关闭的（Java） | 运行停止：`not supported: a copy of an object whose file G is open…` | 复制之前先关闭文件；或使用 `--unspecified UOO134=unguaranteed`，这时副本的文件是关闭的 |
| Micro Focus：使用 `WITH DATA` 时，继承的类或被继承的类在同一段中描述了文件 | 继承来的数据项得到错误的值；只有两个类中仅一个使用其数据时才正确 | `run` 和 `compile` 拒绝 | 把文件描述为 `EXTERNAL`，或放在拥有该文件的类的类体中 |
| Micro Focus：类扩展的段中的文件，Java | 可以运行 | 拒绝，因为类扩展没有 `FILE SECTION` | 在被扩展的类中描述该文件 |
| IBM：`FACTORY` 或 `OBJECT` 段中的 `FILE SECTION` | 在 `FACTORY` 中，或没有语句使用它时，可以运行 | 拒绝：只有程序和方法才有 | 在方法中描述该文件 |

ja:
| Micro Focus、コンパイルしたプログラム：[`OBJECT` か `CLASS-OBJECT` の段落に記述したファイル](#files-of-objects)を 2 つのオブジェクトが使う場合 | すべてのオブジェクトが 1 つのファイルを共有し、2 番目の `OPEN` は 41 になり、そのレコードは最初のファイルに書かれた | マニュアルのとおり、オブジェクトごとにファイルがある。1 つのオブジェクトで開いて別のオブジェクトで使うプログラムは 48、47 か 42 になる | ファイルを `EXTERNAL` にするか、`CLASS-OBJECT` に記述してクラスメソッドで使う |
| Micro Focus：ファイルが開いているオブジェクトの `"finalize"`、コンパイルしたプログラムと Java | 実行の終わりまで開いていた | 閉じられる。`EXTERNAL` のファイルは開いたまま | 後で別のオブジェクトから閉じるのは `EXTERNAL` のときだけにする |
| Micro Focus：ファイルが開いているオブジェクトの `"copy"`、`"basicCopy"`、`"deepCopy"`、コンパイルしたプログラムと Java | コピーは開いているファイルを使った（コンパイル）、またはコピーでは閉じていた（Java） | 実行が止まる：`not supported: a copy of an object whose file G is open…` | コピーの前に閉じる。または `--unspecified UOO134=unguaranteed`。このときコピーではファイルは閉じている |
| Micro Focus：継承するクラスか継承されるクラスが同じ段落にファイルを記述している `WITH DATA` | 継承した項目の値が誤っていた。正しかったのは、2 つのクラスの一方だけが自分のデータを使うときだけ | `run` と `compile` が拒否する | ファイルを `EXTERNAL` にするか、ファイルを持つクラスの本体に記述する |
| Micro Focus：クラス拡張の段落にあるファイル、Java | 動いた | 拒否する。クラス拡張に `FILE SECTION` はない | 拡張されるクラスにファイルを記述する |
| IBM：`FACTORY` か `OBJECT` の段落の `FILE SECTION` | `FACTORY` では、または何も使わなければ動いた | 拒否する。`FILE SECTION` はプログラムとメソッドだけにある | メソッドにファイルを記述する |
