# プロトタイプのために CALL が拒否されるとき（Micro Focus）

呼び出しプロトタイプ（`IS EXTERNAL`）、プログラム プロトタイプ（`IS PROTOTYPE`）、`CALL ... AS`、最初に渡したプログラムの見出しの `RETURNING` のために Cobaltite が `CALL`、プログラム、指令を拒否したとき、何を直すか、何を設定するかを示します。IBM では、[`RETURNING` の後の編集項目](#an-edited-item-after-returning-for-ibm)は、Java では文字がそのまま戻るときと違う結果になります。Java については、[`run` が止まるところで止まるプログラム](#translated-programs-which-stop-where-run-stops)も参照してください。1 回の実行に二つの方言のプログラムがあるときは、[`RETURN-CODE`](#return-code-of-a-program-of-another-dialect)を参照してください。

関連：[検査するものとその根拠](../dialects/compatibility/execution.md#call-prototypes-of-micro-focus) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [Micro Focus の指令](input/README.md#micro-focus-の指令) · [文書の目次](../README.md#文書の目次)

**いちばんよい直し方は、ほとんどの場合ソースにあります。項目をプロトタイプと同じ記述にしてください。** メッセージに `UCA030` のようなコードがあれば、[その点を受け入れる](#accept-a-point)こともでき、プログラムは警告付きで動きます。コードのないメッセージは受け入れられません。

## メッセージから直し方へ

| メッセージの文 | 理由 | すること |
| --- | --- | --- |
| `the CALL of … does not fit its call prototype: …`、または `… its program prototype: …`（`UCA030`） | `CALL` がプロトタイプと違う | [同じにする](#the-item-after-returning-is-of-another-class)か、`UCA030` を受け入れる。[`IS PROTOTYPE` のそばの場合](#a-call-beside-a-program-prototype) |
| `… for the parameter … of its prototype`、または `… of its program prototype, which is neither numeric, alphanumeric, a pointer nor an index data item, and is described otherwise`（`UCA034`） | 規則がパラメータの字類（英字や国別など）を挙げていない | 引数をパラメータと同じ記述にするか、`UCA034` を受け入れる |
| `CALL of …, which takes … from its program prototype (IS PROTOTYPE)`（`UCA037`） | `CALL` に書かれていないことをプロトタイプが述べている | [CALL に書くか、`IS EXTERNAL` と書く](#a-call-beside-a-program-prototype) |
| `CALL of …, whose program prototype (IS PROTOTYPE) has DELIMITED`、`… has ANY`、`… has REPEATED`（`UCA037`） | これらの語は呼び出しプロトタイプにしか書けない | [その語を取り除く](#a-call-beside-a-program-prototype)。`ANY` と `REPEATED` では、それで `CALL` が合うときだけ。合わなければ `IS EXTERNAL` と書く |
| `CALL of …, which 2 call prototypes in this source describe, … not all of them in the same way`、または `… which 2 program prototypes …`（`UCA032`） | その名前のプロトタイプがソースにいくつかあり、互いに違う | [1 つだけ残す](#several-prototypes-which-differ)か、`UCA032` を受け入れる |
| `… is a program of this source and has a program prototype in it, which describes it otherwise`、または `… has a call prototype in it, …`（`UCA031`） | プログラム自身がプロトタイプと違う | [古いほうを直す](#a-program-which-differs-from-its-prototype)か、`UCA031` を受け入れる |
| `… after RETURNING in the PROCEDURE DIVISION header, which is not a number …` | 呼び出し規則が 1024 で、それを示すプロトタイプがソースにない | [プロトタイプを加える](#returning-of-text-with-the-call-convention-1024) |
| `… cannot be passed for the parameter … in a CALL of … by its header` | `CALL ... AS` または `CALL ... AS NESTED` がプログラムに適合しない | [CALL を直す](#call-as-which-does-not-conform) |
| `CALL with AS or of a program prototype, which came with … (level 12)` | 設定した版に `CALL ... AS` がない | [版を設定する](#the-version) |
| `the option PROTOTYPE"…", as REQUIRED, OPTIONAL and the severity came with … 6.0 (level 21)` | 設定した版の `PROTOTYPE` には検査のレベルしかない | [版を設定する](#the-version)か、その語を取り除く |
| `…, which has no call prototype in this source, while PROTOTYPE"REQUIRED" asks for one`（`UCA030`） | 指令 `PROTOTYPE` に `REQUIRED` がある | [指令を変える](#the-directive-prototype)か、プロトタイプを加える |
| `… gives back … with RETURNING, so it has to be called by another program` | 最初に渡したプログラムの見出しに `RETURNING` がある | [呼び出す側を最初に渡す](#a-program-with-returning-which-was-given-first) |
| `… with PROTOTYPE"SEVERE" that is an error of severity S` | 指令 `PROTOTYPE` に `SEVERE` がある | `UCA030` を受け入れたいなら[指令を変える](#the-directive-prototype) |
| `… is more than once after USING of …, and the CALL gives them two storages`（`UCA066`）、または `… and …, which have the same storage, are both after USING of …`（`UCA067`） | 一つのパラメーターに二つの引数が渡る（`CALL` または関数の参照） | [引数ごとに名前を付ける](#1-つのパラメーターに-2-つの引数)か、その点を受け入れる |
| `the address of …, as the parameters … and … have one storage by REDEFINES`（`UCA078`）、または `… are parameters with one storage: …` | 二つのパラメーターが一つの記憶域を共有し、`SET` か `ADDRESS OF` がある | [一つを `USING` から取り除く](#address-beside-redefined-parameters)か、その点を受け入れる |
| `CALL PROGRAM: PROGRAM after CALL is syntax of Data General Interactive COBOL` | `CALL` の後に語 `PROGRAM` がある | [その語を取り除く](#the-word-program-after-call)：`CALL "SUB"` |
| `the address of … cannot be set: it has to be a whole record, one of the LINKAGE SECTION` | `LINKAGE SECTION` の外で `REDEFINES` を持つ項目、従属する項目、01 級でも 77 級でもない項目への `SET ADDRESS OF` | [全体のレコードのアドレスを設定する](#setting-the-address-of-a-redefining-item)。`LINKAGE SECTION` の外の項目は、まず `LINKAGE SECTION` に 01 級の項目として記述する |
| `not supported yet: setting the address of …, as it redefines …, which is after RETURNING`、`…, which is a parameter of a method`（Micro Focus）、または `…, and the parameter … of the method has the same storage`（Micro Focus） | 固有のアドレスのない項目と同じ記憶域を持つ項目への `SET ADDRESS OF` | [`LINKAGE SECTION` に `REDEFINES` のない 01 級の項目を記述し](#setting-the-address-of-a-redefining-item)、そのアドレスを設定する |
| `… names after USING, of which there can be at most 62` | Language Reference が許す数より名前が多い（HRLHLHDPF602） | 複数の項目を一つの集団にして渡す |
| the index X is used, but was not SET since this call began: …、the index X is used for T, …（警告 `run.data.undefined-bytes` または実行時エラー） | `LOCAL-STORAGE` または `LINKAGE` の表の指標は呼び出しごとに固有で、CALL が値を与えるまで値を持ちません | [各 CALL の始めに指標に値を入れる](#local-storage-または-linkage-の表の指標)、または数を `WORKING-STORAGE` に置く |

<a id="the-item-after-returning-is-of-another-class"></a>
## RETURNING の後の項目が別のクラスのとき

**`RETURNING` の後のオブジェクト参照には、集団項目の中でも、呼び出しプロトタイプと同じクラスが必要です。** `USING` の後の引数はこの限りではなく、クラスは問いません。次の例では、プロトタイプが `Animal`、`CALL` が `Dog` です。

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

- **直し方：** `01 D OBJECT REFERENCE Animal.` と書きます。プログラムが返すのが `Dog` なら、プロトタイプを直します。
- **`UCA030` を受け入れると：** `CALL` は書いてあるとおりに実行し、`BY VALUE` の句や呼び出し規則も含めて、プロトタイプからは何も取りません。返ってくるオブジェクトはそれでも検査します。`GETPET` が `D` に `Animal` を返し、それらのクラスがソースの中にあれば、実行はそこで終わります。

<a id="several-prototypes-which-differ"></a>
## 互いに違うプロトタイプがいくつもあるとき

**1 つの名前の呼び出しプロトタイプがソースにいくつかあるなら、すべて同じ記述でなければなりません。** そうでないときにどれが有効かを述べるマニュアルのページはありません。クラスの違う `GETPET` のプロトタイプが `MAIN` の前にもう 1 つあるだけで、こうなります。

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

- **直し方：** 正しいプロトタイプだけを残します。2 つ目は登録集にあることが多いので、そこも見てください。同じ登録集を 2 回複写するのは問題ありません。
- **`UCA032` を受け入れると：** ソースの最初のプロトタイプが有効です。それに合わない `CALL` は、やはり `UCA030` です。

<a id="a-program-which-differs-from-its-prototype"></a>
## プロトタイプと違うプログラム

**プロトタイプと同じソースにあるプログラムは、見出しも同じでなければなりません。** `IS PROTOTYPE` でも `IS EXTERNAL` でも同じです。次の例では、パラメータが一方では数字、もう一方では文字です。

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

- **直し方：** 両方を同じ記述にします。ここではプログラムを `01 N PIC 9(4).` にします。
- **`UCA031` を受け入れると：** プログラムをプロトタイプと比べず、どの `CALL` もプロトタイプに従います。この例は `0007` を表示します。

<a id="a-call-beside-a-program-prototype"></a>
## プログラム プロトタイプのそばの CALL

**同じソースに `PROGRAM-ID. P1 IS PROTOTYPE.` があると、`CALL "P1"` は `P1 IS EXTERNAL` に対するのと同じように検査されますが、そこからは何も取りません。** Visual COBOL のコンパイラも検査します（Rocket コミュニティの記事 27962）。この例の `CALL` は引数が 1 つ多すぎます。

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

- **直し方：** `CALL` をプロトタイプに合わせます。ここでは `CALL "P1" USING X10 RETURNING RESULTS` です。すると例は `abcdefghij` と `+0000000007` を表示します。
- **`UCA030` を受け入れると**（`--unspecified UCA030=unguaranteed`）：`CALL` は書かれたとおりに、検査がないときと同じに実行されます。

### 止まるプログラムと動くプログラム

影響を受けるのは、`IS PROTOTYPE` と、その名前の定数の `CALL` があるソースです。合う `CALL` は、プログラムが別のファイルにあっても動きます。

**合わない `CALL` は、そこに制御が来るかどうかに関係なく、何も実行する前にすべて拒否されます。** 以前は、その `CALL` に制御が来ないか、違いがそこで影響しなければ、プログラムは最後まで動きました。表に挙げた種類は例です。例外は `PROTOTYPE"WARNING"` と `PROTOTYPE"INFO"` です。このときは合わない `CALL` も動き、[`check` と `lint` が知らせます](#check-と-lint-が知らせrun-が知らせないもの)。`CALL` がプロトタイプから取ることになるもの（`UCA037`）と `UCA034` は、このときも拒否します。

| `IS PROTOTYPE` のそばの CALL | 以前 | 今 | すること |
| --- | --- | --- | --- |
| 合っていて、プログラムは別のファイルにある | 拒否、`UCA037` | 動く | なし |
| 合わない。たとえば引数が多すぎるか少なすぎる、`RETURNING` が片方にしかない、`BY VALUE` のパラメータに対する `BY CONTENT` のように句が違う、項目が短すぎる、文字に対する数字やポインタ、数字に対する文字や別の PICTURE の数字 | プログラムが同じソースにあれば動いたか、制御が来たときに `CALL` で終わった | `UCA030` | `CALL` を合わせるか、`UCA030` を受け入れる。受け入れると以前と同じに動く |
| 別の字類のパラメータと記述の違う引数。たとえば `PIC A(4)` に対する `PIC X(4)` | 同じ | `UCA034` | 両方を同じ記述にするか、`UCA034` を受け入れる。受け入れると以前と同じに動く |
| プロトタイプに `BY VALUE` のパラメータ、呼び出し規則 1024、または別の大きさの数字があり、`CALL` にはそれが書かれていない | 拒否された。プログラムが同じソースにあれば動いたか、制御が来たときに `CALL` で終わった | `UCA037` | `CALL` に書く：`BY VALUE NUM`、`SIZE 2`、呼び出し規則の名前。0 と 1024 以外の呼び出し規則には対応していないので、プロトタイプの見出しからその名前を取り除く。項目はプロトタイプと同じ記述にする。または `IS EXTERNAL` と書く |
| プロトタイプの見出しに `DELIMITED` がある | プログラムが同じソースにあれば、その語がないときと同じに動いた | `UCA037` | プロトタイプからその語を取り除くと、`CALL` は以前と同じに動く。`IS EXTERNAL` と書くか `UCA037` を受け入れると、引数の複写の後に x"00" が付く |
| `ANY` がある | 同じ | `UCA037` | プログラムの記述どおりにパラメータを書く。引数が別の字類なら、それでは `UCA030` になるので、`IS EXTERNAL` と書く |
| `REPEATED` がある | 同じ | `UCA037` | プロトタイプからその語を取り除く。引数がそれより多いか少ない `CALL` は、それでは `UCA030` になるので、`IS EXTERNAL` と書く。そのとき `REPEATED` が許す数の引数が合う |
| `P9 AS "P1" IS PROTOTYPE` と `CALL "P9"` | 拒否、`UCA037` | 名前は `P1` なので、プロトタイプのない `CALL` | なし |

- `IS EXTERNAL` に `AS` はありません。プロトタイプ `P9 AS "P1" IS PROTOTYPE` は `P1 IS EXTERNAL` になります。
- **1 つの名前のプログラム プロトタイプがいくつかあって** 互いに違うときは、`CALL` が 1 つに合って別のものに合わない場合だけ `UCA032` です。[1 つだけ残して](#several-prototypes-which-differ)ください。
- **1 つの名前に `IS EXTERNAL` と `IS PROTOTYPE` があるとき：** `IS EXTERNAL` が決めます（HRLHLHPDFX02）。

### check と lint が知らせ、run が知らせないもの

これらは動きます。プロトタイプがあってもなくても同じ `CALL` だからです。`check` は注記、`lint` は警告として、コード `CAL002` で知らせます。

- `… it is not known before the run whether it is at least as long as the parameter …`：`X10(1:NUM)` のような部分。
- `the numeric literal … is an argument of CALL of … for the numeric parameter …`：`BY REFERENCE` の数字。
- `… as its program prototype has OPTIONAL …, which is not followed yet`。
- `… does not fit its program prototype: …`、`PROTOTYPE"WARNING"` か `PROTOTYPE"INFO"` のとき。
- `the CALL of … fits its call prototype, which counts (HRLHLHPDFX02), but not its program prototype: …`。

<a id="returning-of-text-with-the-call-convention-1024"></a>
## 呼び出し規則 1024 で文字を返す RETURNING

**呼び出し規則 1024 では、見出しの `RETURNING` の後の項目が文字や集団項目でもよいのは、規則が 1024 であるそのプログラムのプロトタイプがソースにあるときだけです。** ないときのメッセージは次のとおりです。

```
L after RETURNING in the PROCEDURE DIVISION header, which is not a number: without DIALECT"RM" that is not permitted unless there is a prototype that specifies the call convention 1024 (sjz1742952238557), and this source has none of GETNAME
```

受け入れるためのコードはありません。同じソースで、プログラムの前にプロトタイプを置いてください。登録集でもかまいません。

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

指令 `DEFAULTCALLS"1024"` が規則を決めているなら、プロトタイプにも `RMC` は要りません。

<a id="call-as-which-does-not-conform"></a>
## 適合しない CALL ... AS

**`CALL ... AS X`、`CALL X`、`CALL "…" AS NESTED` は、プログラムの見出しに適合しなければなりません。適合しないものは `--unspecified` のどのレベルでも受け入れられないので、ソースを直す必要があります。** 次の例では、引数が 3 文字、パラメータが 5 文字です。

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

- **プログラムが呼び出し側のためにパラメータを変えるなら：** 引数をパラメータと同じ `PIC X(5)` にします。
- **プログラムが読むだけなら：** `USING BY CONTENT SHORT-NAME` と書きます。値は `MOVE` や `COMPUTE` のとおりに変換され、この例は `abc  .` を表示します。
- 引数の数はパラメータの数と違ってもかまいません。引数のないパラメータをプログラムが使うと、実行はそこで終わります。Java への翻訳も同じです。ただし、パラメータの使い方によっては（[Java への変換](../translation/java.md#プログラムと呼び出し)）、その `CALL` を拒否します。

<a id="a-program-with-returning-which-was-given-first"></a>
## 最初に渡したプログラムに RETURNING があるとき

**実行は最初に渡したプログラムから始まります。その見出しに `RETURNING` があると（HRLHLHPDF307）、返すものを受け取る相手がいないので、`cobaltite run`、`compile`、`java` はそれを拒否します。** `cobaltite check` は、`--for` を付けても、どのプログラムから実行が始まるかを知らないので拒否しません。

- **直し方：** 呼び出す側のプログラムを最初にして、一緒に渡します。`cobaltite java -o out S.cbl` ではなく `cobaltite java -o out MAIN.cbl S.cbl` とします。
- **影響を受ける人** は、どちらも `cobaltite java` を使う人です。以前はこれらのクラスを作りましたが、今は `run` と同じく拒否します。
  - 呼び出されるプログラムを 1 つずつ変換している人。1 回の実行のすべてのプログラムのクラスは一緒に作るので、呼び出す側と一緒に変換してください。
  - `cobaltite java --dialect MF -o out S.cbl MAIN.cbl` のように、呼び出されるプログラムを呼び出す側より前に渡している人、または 1 つのソースの最初に書いている人。その Java は、呼び出す側のクラスから起動すれば動いていました。呼び出す側を最初にして `cobaltite java --dialect MF -o out MAIN.cbl S.cbl` とするか、ソースの先頭に移してください。

<a id="an-edited-item-after-returning-for-ibm"></a>
## RETURNING の後の編集項目（IBM）

**Java は `run` やコンパイルしたプログラムと同じ結果になります。`MOVE` 文の規則が使われるので（Enterprise COBOL for z/OS 6.5 Language Reference、332 ページ）、戻った文字はもう一度編集されます。**

- **影響を受ける人：** IBM 用に `cobaltite java` で変換したプログラムで、`CALL` の `RETURNING` の後が編集項目であるものです。両側が `PIC XXBX` で、呼び出されるプログラムに `MOVE 'abc'` があると、`ab c` が戻ります。呼び出す側の `DISPLAY` は、以前の Java では `ab c` を表示しましたが、今は `ab` と空白 2 つを表示します。
- **数字編集項目**（`PIC ZZ9`）は、文字が示す数を受け取ります。`REDEFINES` を通して入った `abc` のように数を示さないときは、プログラムは `GOBACK` の位置で `L does not have a valid number in it, but X"616263"` を出して終わります。以前の Java ではそのまま続きました。
- **各国語編集項目**（`PIC NNBN USAGE NATIONAL`）では、`cobaltite java` は `not supported in Java: MOVE to the national-edited item R` でその `CALL` を拒否します。以前は文字がそのまま戻りました。`run` とコンパイルしたプログラムでは実行できます。
- **直し方：** 両方の項目を編集のない `PIC X(4)`、`PIC 9(3)`、`PIC N(4) USAGE NATIONAL` で記述し、どちらか一方のプログラムで編集します。各国語項目の編集は、そこでも Java ではできないので、そのようなプログラムは `cobaltite run` か `compile` で実行してください。
- Micro Focus は影響を受けません。両方の項目は同じ記憶域なので（HRLHLHDPF602）、`ab c` のままです。

<a id="translated-programs-which-stop-where-run-stops"></a>
## 変換したプログラムは run が止まるところで止まる

**`cobaltite java` で変換したプログラムは、`cobaltite run` と同じ文で、同じ理由で止まります。ただし、まだ正しくないものがいくつかあります。**

- Micro Focus では、`K` が 0 のときの `COMPUTE C = E(K) + 1 / K ON SIZE ERROR ...` で、`run` は添字のために止まり、Java は `ON SIZE ERROR` の文を実行します。`K` が 0 のときの `CALL "SUB" USING E(K)` では、Java は `Index -1 out of bounds for length 3` で止まります。文の前に `IF` で `K` を調べてください。
- 項目の外にはみ出す部分の `FUNCTION LENGTH` と、存在しない項目を使う `DIVIDE ... BY 0 ... ON SIZE ERROR` では、`run` は止まりますが Java は続きます。
- `ON SIZE ERROR` のある文で添字の計算がゼロ除算になる場合（`J` が 0 のときの `E(5 / J)` など）は、`run` は `ON SIZE ERROR` の文を実行しますが、Java とコンパイルしたプログラムは `division by zero` で終了します。

**内容の分からないバイトがあるときは、** どの方法でも[内容の分からないバイトがあるときの受け取り側と添字](other-results.md#receivers-and-subscripts-while-bytes-are-not-known)のとおりに続くか止まります。例外は次のとおりです。

- `K` が 0 で `Q` がアドレスのないレコードのとき、コンパイルしたプログラムは `COMPUTE C = 1 / K + Q ON SIZE ERROR` で止まります。
- コンパイルしたプログラムは `rest = "unknown"` のある入力の記述を受け付けません。始めに `not supported in compiled programs: ` と、そのパラメーターの `rest = "unknown"` を示して終わります。

**メッセージの言葉：**

- 1 つの文に誤りが 2 つあるときは、どちらも先に来るほうを示します。たとえば `MOVE E(I) TO T` の添字です。
- そのほかの添字では言葉も同じで、`a subscript of E is 0, and has to be from 1 to 3` です。変換結果の 1 行に 2 つの表の添字がある場合、Java は `a subscript of TN or E is 0` のように両方の名前を示すことがあります。
- ほかでは違うことがあります。`LINAGE` では Java は文字が数ではないと示し、項目も位置も示しません。

**存在しない項目に `STRING` や `UNSTRING` が達しない場合、Java は `run` と同じく続きます。** たとえば `K` が 0 のときの、`STRING 'abcdef' E(K) DELIMITED BY SIZE INTO A`（`A` は 3 文字）の `E(K)` です。以前に変換したプログラムはそこで止まりました。変換し直してください（[どの作用対象か、例付き](string-subscripts.md#存在しない作用対象)）。

**`run` とコンパイルしたプログラムでは、メッセージが 1 つ変わります。** `LINAGE` と `FOOTING` の項目にどちらも数が入っていないとき、以前は `FOOTING` の項目を示しましたが、今は `LINAGE` の項目を示します。`OPEN` の前に両方に値を入れてください。

以前のビルドでは、次のプログラムは Java で先へ進むか、別のメッセージを出しました。

| プログラムにあるもの | 以前の Java | 今（`run` と同じ） | すること |
| --- | --- | --- | --- |
| `SET ADDRESS OF` などで `LINKAGE` のレコードがアドレスを得るプログラムの `CALL`（`STICKY-LINKAGE` なしの Micro Focus） | 実行前に拒否：`records of the LINKAGE SECTION which are not parameters and get an address` | 実行できる。アドレスのないレコードを使うと `X is used, but it has no address` で実行が終わる | なし |
| `LINKAGE` のレコードへの `CALL ... RETURNING` や `GIVING ADDRESS OF` | 実行前に拒否：`not supported in Java: ADDRESS OF X` | レコードは呼び出されたプログラムが示す場所にある | なし |
| プログラムで、アドレスのない `LINKAGE` のレコードや `BASED` のレコードを使う（Micro Focus） | `a record is used, but it has no address` で終了 | `X is used, but it has no address`。レコードの名前が示される | なし |
| 実行を始めるプログラムの見出しに `USING` があり、そのパラメーターを使う | 空の項目のまま続いた | その文で `T is used, but the program was called without it`（HRLHLHPDF620S001） | それを呼び出すプログラムから始めるか、[入力の記述](input/README.md)の `[[parameters]]` でパラメーターを渡す |
| 同じで、パラメーターを `STRING`、`UNSTRING`、除算、`READ ... INTO`、内側のプログラムで使う | 空の項目のまま続いた。または最初の文の前に `not supported in Java: T, which the program was called without, is used where …` で止まった | 文がそのパラメーターに達したところで同じメッセージ。達しなければ続く。たとえば `K` が 0 のときの `K > 0 AND T(K) = "x"` の `T(K)`、`STRING` のあふれた後の項目、`UNSTRING` で切り出しが届かない受け取り側、`ON SIZE ERROR` 付きのゼロ除算より後の部分、ファイルの終わりでの `INTO` | 同じ |
| 同じだが、`SET P TO ADDRESS OF T` のようにパラメータのアドレスを取るだけである | `a record is used, but it has no address` で終わった | アドレスは `NULL`。`cobaltite run` と同じ | 何も要らない |
| 同じで、[入力の記述](input/README.md)がそのパラメータを与える | 最初の文の前に `a record is used, but it has no address` で終わった | 実行される。`cobaltite run` と同じ | 何も要らない |
| 同じで、記述がそのパラメータを与え、文が達しない部分に正しくない添字や部分参照、または与えたバイトを超える場所がある。`K > 0 AND T(K) = "x"` の `T(K)` など | その添字、部分、バイトのメッセージで終わった | 続けて実行される。`cobaltite run` と同じ | 何も要らない |
| 同じで、`ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE`、`SET` が、後の受け取り側の添字を変える。`K` が 0 のときの `ADD 1 TO K SN(K)` や、`DIVIDE 7 BY 2 GIVING Q REMAINDER SN(Q)` など | 受け取り側を前の添字で調べた。`a subscript of SN is 0, and has to be from 1 to 9`。または、与えたバイトを超えるところを変えた | 新しい添字の受け取り側を使う。`cobaltite run` と同じ。それが与えたバイトを超えれば、実行は終わる | 記述で十分なバイトを与える |
| 同じで、`rest = "unknown"` があり、`SET` がそのような添字を変える。`SET K TN(K) UP BY 1` など | 前の添字の項目が分かっているかを調べ、新しい添字の項目は調べなかった | 新しい添字の項目を調べる。`cobaltite run` と同じで、`TN is used, but what is in it is not known` | 記述でそのバイトを与える |
| 同じで、`GC` の `MOVE`、`ADD`、`SUBTRACT CORRESPONDING` が、自分の集団の添字を変える | 与えたバイトを超えるところを変えた | `Y goes up to byte 6, but the program was called with something of 4 bytes` | 記述で十分なバイトを与える |
| 同じで、`GC` の `INITIALIZE` が自分の後の項目の添字を変える。`INITIALIZE I X OF HE(I) REPLACING NUMERIC DATA BY 1` など | 項目を前の添字で調べた。`I` が 0 なら `a subscript of X is 0, and has to be from 1 to 4` で終わった。または、与えたバイトを超えるところを変えた。ほかの方言では[このメッセージが正しく](move-subscripts.md#initialize)、`cobaltite run` も同じメッセージを出す | `cobaltite run` が設定する項目を使う。それが与えたバイトを超えれば、`X goes up to byte 9, but the program was called with something of 4 bytes` | 記述で十分なバイトを与える |
| 項目を変え、その後それを添字に使い、さらに呼び出しで渡されなかったパラメーターを使う文。`I` がその前に 0 のときの `MOVE 1 TO I E(I) T` など | `a subscript of E is 0, and has to be from 1 to 3` | `T is used, but the program was called without it` | パラメーターを渡す |
| 最初のプログラムに `USING` があり、[入力の記述](input/README.md)に `rest = "unknown"` があって、内容の分からないバイトを使う比較の次の比較が、渡されなかったパラメーターを使う。`IF X = TN(2) AND U = 1` など | `U is used, but the program was called without it` | `TN is used, but what is in it is not known`。オペランドの内容を先に調べる | 記述でそのバイトを与える |
| 同じで、`PERFORM VARYING ... FROM` か `BY` に内容の分からない項目がある | `'' is not a number`、またはその文字についての別のメッセージ | `TN is used, but what is in it is not known` | 記述でそのバイトを与える |
| 同じで、反復回数が正しくない表との比較を `AND` や `OR` が飛ばす。`K` が 0 のときの `K = 1 AND V = "x"` など | `the number of occurrences in V is 9, and has to be from 0 to 3` で終わった | 続けて実行される。`cobaltite run` と同じ | 何も要らない |
| `IF E(I) = 1 CONTINUE END-IF` のように何もしない `IF` で、条件を評価できない | 条件を省いた | 条件のメッセージ。添字が 0 のときなど（HRLHLHPDF90A） | 添字か項目を直すか、`IF` を取り除く |
| パラメーターと記述の違う項目、または `BY REFERENCE` のパラメーターに `BY VALUE` | `CALL` を実行したか、`cobaltite java` がプログラムを拒否した | `CALL` で `B is passed BY VALUE, but is not described as the parameter X`（HRLHLHPDF804） | 両方の記述を同じにする |
| IBM で `RETURNING L` があり、プログラムが `GOBACK` までに `L` を設定しない | 0 が戻った。どの文も設定しないときは、今も以前と同じく `cobaltite java` がプログラムを拒否する | その `GOBACK` で `L does not have a valid number in it`（Enterprise COBOL for z/OS 6.5 Language Reference、332 ページ） | `GOBACK` の前に `L` を設定する |
| `LINAGE` の項目に数が入っていない | ページが正しくないとした | `OPEN` か、次のページに移る `WRITE` で、項目が数ではないと示す（HRLHLHPDF40E） | `OPEN` の前に項目に値を入れる |
| 1 つの手続きに 2 つ書くなど、誤った `USE FOR DEBUGGING` | 何も言わずに省いた | `cobaltite java` が `run` のメッセージでプログラムを拒否する | その文を直す |

- **次の 3 種類のプログラムは、Java ではまだ `run` と同じにはなりません。**
  - `RETURNING` が呼び出されるプログラムと合わない `CALL`：その `CALL` が実行されなくても、`cobaltite java` は `CALL of S with BY VALUE or RETURNING where its header has something else` でプログラム全体を拒否します。両方の項目を同じに記述してください。
  - 最初のプログラムが、後にあるプログラムから呼び出される場合：`run` はパラメーターなしで始めますが、そのクラスには `main` がありません。呼び出す側を最初にするか、`cobaltite run` で始めてください。
  - 最初のプログラムがパラメーターを使い、`entryCallback` のようにクラスライブラリーがプログラムを呼び出せる場合：クラスは最初の文の前に `not supported in Java: T, which the program was called without, is used, and the class library can call programs too` で止まります。それを呼び出すプログラムから始めてください。
- **呼び出されるプログラムを 1 つずつ変換している人** のクラスの働きは変わりません。パラメーターがないのは、そのクラス自身の `main` だけです。クラスを呼ぶ Java のコードや変換したプログラムがパラメーターを渡します。

<a id="a-program-with-a-name-after-as"></a>
## AS の後に名前があるプログラム

**`PROGRAM-ID. S AS "OTHER"` と書くと、システムから見たプログラムの名前は `OTHER` になります（HRLHLHPDFX02）。`CALL "OTHER"` と `CANCEL "OTHER"` で見つかり、`CALL "S"` では見つかりません。** `run`、コンパイルしたプログラム、Java、`check`、`analyze`、`export`、`find` のどれも同じです。GnuCOBOL も同じです。

- **影響を受ける人：** このようなプログラムを `AS` の前の名前で呼び出しているソースを使う人。以前は動きましたが、今はプログラムが見つかりません。`there is no program "S"` と表示して実行が止まるか、`ON EXCEPTION` が実行されます。
- **ほかに影響を受ける人：** `cobaltite java` がこのようなプログラムから作るクラスを使う人。以前は `S.java` の `S` でしたが、今は `Other.java` の `Other` です。`java Other` で起動し、自分の Java のコードでも `Other` と書いてください。以前の翻訳でできた `S.java` は削除できます。
- **直し方：** `AS` の後の定数で呼び出すか、`AS` を取り除きます。
- 指令 `MAPNAME` で変わる名前を `AS` の後に書くと、たとえば `AS "MY-PROG"` は、実行の前に拒否します：`PROGRAM-ID S AS "MY-PROG" with MAPNAME, which would make it MY0PROG`。英字で始まる 8 文字以内の英数字の名前にしてください。

このプログラムは `CALLED` と表示し、翻訳したものにはクラス `Main` と `Other` があります：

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

## 同じ外部名を持つ二つの EXTERNAL の記述

**一つのプログラムの `EXTERNAL` のレコードとファイルの外部名は、互いに違わなければなりません（HRLHLHPDF409）。** 外部名は `AS` または `BY` の後の定数を書いたままにしたもので、なければレコードまたはファイルの名前を大文字にしたものです：[定数の大文字と小文字は区別します](#external-as-の大文字と小文字)。

- **影響を受けるもの：** `01 R1 PIC X EXTERNAL AS "SHARED".` と `01 R2 PIC X EXTERNAL AS "SHARED".` の両方がある Micro Focus のプログラムや、登録集を二度複写したときのように同じ `EXTERNAL` のレコードが二度あるもの。以前は動き、二つは一つの記憶域でした。今は実行前に拒否されます：`R2 has the external name SHARED, as R1 has`。
- **直し方：** 一方の `AS` の後に別の名前を書くか、二つ目を取ります。一つの記憶域を二通りに記述するには `01 R2 REDEFINES R1.` と書きます。
- 別々のプログラムは、一方が他方に含まれるときも、同じ外部名を持てます。レコードはそのようにして共用します。

<a id="a-program-named-by-a-literal-with-a-prefix"></a>
## EXTERNAL AS の大文字と小文字

**Micro Focus では、`EXTERNAL AS "rec"` と `EXTERNAL AS "REC"` は二つのレコードです。** 定数がそのまま外部名になり、大文字と小文字を区別します。定数がなければ、名前を大文字にします（HRLHLHCLANU005）。そのため `01 rec EXTERNAL.`、`01 REC EXTERNAL.`、`AS "REC"` は一つのレコードで、`AS "rec"` は別のレコードです。

**影響を受けるもの：** 大文字と小文字だけが違う名前でレコードを共用する Micro Focus のプログラム。実行時には何も知らせません。プログラムごとに自分のレコードがあり、空白か `DEFAULTBYTE` のバイトで始まります。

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

| プログラムにあるもの | 以前の版 | 今 |
| --- | --- | --- |
| この例のような `AS "rec"` と `AS "REC"` | 一つのレコード：`S[a]`、`M[b]` | 二つ：`S[ ]`、`M[a]` |
| `01 REC EXTERNAL.` と `AS "rec"` | 一つのレコード | 二つ |
| 一つのプログラムに `AS "rec"` と `AS "REC"` | 拒否 | 二つのレコード |
| 同じで、長さが違う | `CALL` で実行が終わる | 二つのレコード |
| `EXTERNAL` ファイルの `ASSIGN` や `RECORD KEY` の項目など、記述にある項目がこのような二つの名前を持つ | 一つのファイル | `CALL` で実行が終わる：`what it is assigned to is not the same for the EXTERNAL file F`。`java` は `the EXTERNAL file F, as its description is not the same in all programs` と拒否します |
| 一つのプログラムに `AS X"41"` とレコード `A` | 一つの記憶域 | 実行前に拒否：`A has the external name A, as B has` |

- **直し方：** すべてのプログラムで定数を同じ文字で書きます。この例では両方を `AS "rec"` にします。そうすれば再び一つのレコードを共用します。
- IBM と GnuCOBOL はこれまでどおり大文字と小文字を区別しません。cobc 3.2 も同じです。
- **Net Express 3.0 と Server Express 1.0 より前の版**では、大文字と小文字を区別するかを述べるページがありません。Cobaltite はそこでも同じ規則を使います。
- **一つの実行に Micro Focus のプログラムと他の方言のプログラムがあるとき**は、両方の規則で同じレコードになる場合、たとえば両方が `AS "rec"` の場合に、レコードを共用します。一方が `"REC"`、他方が `"rec"` なら、一方の規則では一つ、他方の規則では二つのレコードです。`run`、`compile`、`java` はどれも、何も実行しないうちに拒否し、メッセージに `which are one by the rules of one of these programs and two by those of the other` とあります。以前の版ではこの場合、一つのレコードでした。両方で同じ文字を使ってください。

### external-record-names のない規則ファイル

**方言を継承しない規則ファイルで、`AS` または `BY` の後に定数のある `EXTERNAL` のレコードを扱うには、`external-record-names` が必要です。** このようなプログラムは以前は動きましたが、今は実行前に拒否します。定数のない `EXTERNAL` は動きます。メッセージに次の文があります。

```
there is no rule for run.external-record-names
```

- **直し方：** 規則を加えるか、方言を継承します。`"same-case"` は Micro Focus のもの、`"any-case"` はそのほかすべてのものです。

```toml
[run]
external-record-names = "same-case"
```

## 接頭辞の付いた定数で名前を付けたプログラム

**`PROGRAM-ID. z"SUB".`、`c"SUB"`、`x"535542"` のプログラムの名前は SUB、`ENTRY z"E1"` の入口の名前は E1 で、`CALL` と同じです（HRLHLHPDFX02、HRLHLHPDF902）。** IBM と GnuCOBOL にあるのは `Z"SUB"` と `X"535542"` の書き方で、`PROGRAM-ID` は同じになります。以前のビルドは、接頭辞をプログラムの名前の一部、null を入口の名前の一部としたので、どの `CALL` からも見つかりませんでした。

| ソースにあるもの | 以前のビルド | 今 | 直し方 |
| --- | --- | --- | --- |
| `PROGRAM-ID. z"SUB".` と `CALL "SUB"` | プログラムが見つからず、実行が止まるか `ON EXCEPTION` を行った | SUB を呼ぶ。Java ではクラスが `Sub` になる | Java のクラスを `Sub` として起動または参照する |
| S の呼び出しプロトタイプと `CALL z"S" USING V` | `V` をプロトタイプがないときのとおりに渡した | `V` をプロトタイプのとおりに渡す。パラメータが `BY VALUE` なら `BY VALUE`。合わない `CALL` は拒否する（`UCA030`） | `CALL` とプロトタイプを合わせる |
| `PROGRAM-ID. c"SUB\n".`、`ENTRY c"E\n"`、または文字のない名前 `x"00"` | プログラムが動いた | 何も実行せずに拒否する：`a name cannot have the character X"0A"`、`the literal has no character of a name` | 名前からその文字を取る。IBM と GnuCOBOL の `X"5355420A"` と `X"00"` も同じ |
| 1 つのプログラムに `ENTRY "E1"` と `ENTRY z"E1"` | 2 つの入口 | `ENTRY E1 twice in the program` | 一方に別の名前を付ける |

<a id="the-version"></a>
## 版

**`CALL ... AS` には Net Express 4.0、Server Express 4.0 以降（レベル 12）が必要です。`PROTOTYPE` の `REQUIRED`、`OPTIONAL`、重大度には Visual COBOL または Enterprise Developer の 6.0 以降（レベル 21）が必要です。** メッセージは次のとおりです。

```
not supported: CALL with AS or of a program prototype, which came with Net Express 4.0 and Server Express 4.0 (level 12): the books before do not have this format of CALL (HRLHLHPDF804)
not supported: the option PROTOTYPE"REQUIRED", as REQUIRED, OPTIONAL and the severity came with Visual COBOL and Enterprise Developer 6.0 (level 21): the pages of 2.1 to 5.0 have the level alone (HRCDRHCDIR7K)
```

- 版を設定したときだけ出ます。1 つ目は `dialect = "MF:LEVEL-10"` や `--dialect MF:LEVEL-10` のようにレベルが 12 より低いとき、2 つ目は `dialect = "MF:VC-2.3-U2"` や `--dialect MF:VC-2.3-U2` のように版が 6.0 より前のときです。使っているコンパイラの版を設定してください。
- 版のない `dialect = "mf"` や `--dialect MF` は、すべて受け付けます。
- 版が正しいなら、そのコンパイラにはこの語がありません。取り除いてください。`PROTOTYPE"STRICT"` だけなら、この指令のあるどの版でも受け付けます。

<a id="the-directive-prototype"></a>
## 指令 PROTOTYPE

| したいこと | 設定 |
| --- | --- |
| プロトタイプのない `CALL` にメッセージを出さない | 既定の `PROTOTYPE"OPTIONAL"`、または `PROTOTYPE"REQUIRED WARNING"` |
| `UCA030` を受け入れられるようにする | `SEVERE` 以外の重大度。既定は `ERROR` |
| プロトタイプがなければエラーにする | `PROTOTYPE"REQUIRED"` |

次のどれかの場所に書きます。プロジェクト全体なら `cobaltite.toml` です。

```toml
[source]
dialect = "mf"
directives = ['PROTOTYPE"REQUIRED WARNING"']
```

1 つのプログラムだけなら、その最初の行の前に書きます。`$` は 7 桁目です（自由形式では 1 桁目）。

```
      $SET PROTOTYPE"REQUIRED WARNING"
```

コマンドラインでは次のように書きます。これは bash と PowerShell 7.3 以降の書き方です（[`cmd.exe` と Windows PowerShell 5.1 の書き方](input/README.md#quotation-marks-on-the-command-line)）。

```
cobaltite check --dialect MF --directives 'PROTOTYPE"REQUIRED WARNING"' PROG.cbl
```

- `PROTOTYPE` は、毎回 3 つの部分をすべて設定します。`PROTOTYPE"STRICT"` の後に `PROTOTYPE"REQUIRED"` を書くと、もう `STRICT` ではありません。`PROTOTYPE"STRICT REQUIRED"` と書いてください。
- `SEVERE` では、合わない `CALL` を `--unspecified` のどのレベルでも拒否します。

<a id="accept-a-point"></a>
## 点を受け入れる

**点はレベル `unguaranteed` で受け入れます。プログラムは警告付きで動きますが、Micro Focus のコンパイラが同じ動作をする保証はありません。** 1 つのコマンドだけなら次のように書きます。

```
cobaltite run --dialect MF --unspecified UCA030=unguaranteed PROG.cbl
```

プロジェクト全体なら、`cobaltite.toml` に書きます。

```toml
[unspecified]
rules = { UCA030 = "unguaranteed", UCA032 = "unguaranteed" }
```

一部のファイルだけなら次のように書きます。

```toml
[[override]]
files = "src/old/**"
unspecified = { rules = { UCA031 = "unguaranteed" } }
```

`measured` ではこれらの点を受け入れられません。Micro Focus には測定してよい情報源がないからです。詳しくは[設定](../unspecified-behaviour.md#設定)を見てください。

## 1 つのパラメーターに 2 つの引数

**Micro Focus では、二つの異なる記憶域を一つのパラメーターに渡す `CALL` または関数の参照はプログラムを止めます。** 見出しに同じ名前が 2 回あるとき、または記憶域が同じ二つの項目があるときに起こります。項目とそれを再定義する項目、一つのファイルの二つのレコード、`SAME RECORD AREA` のあるファイルのレコードです。Language Reference はこれを許しています（HRLHLHDPF602）が、そのときどの引数が有効かを述べるページはありません。

関数の参照も、記憶域が同じ二つのパラメーターについて同じ規則に従います。`USING` の後に別の項目を再定義する項目（HRLHLHDPF602、rxe1765796229471）と、返却項目を再定義するパラメーターも同じです。`USING A B` で `B REDEFINES A` のときの `F (X Y)` は、実行の前に `not supported: A and B, which have the same storage, are both after USING of F, and the reference to F gives them two storages, X as argument 1 and Y as argument 2: no page tells which one counts (HRLHLHDPF602) (UCA067 …)` と拒否されます。`F (X X)` と `F (X)` は動きます。パラメーターと返却項目では `the parameter P and the returning item R, which have the same storage, are after USING and RETURNING of F, and the reference to F gives them two storages, X as argument 1 and the result of F as the returning item` です。直し方は同じで、引数を一つにするか、それぞれに記述を与えます（[関数](functions.md#二つの記憶域の参照)）。コンパイルしたプログラムはここでも `CALL` と同じく `unguaranteed` を拒否し、Java は関数を含むソースをすべて拒否します。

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

- **二つの記憶域が違うことがソースから分かるときは、制御がその `CALL` に決して来なくても、実行の前に拒否します。** 二つの項目、写し（`BY CONTENT`、`BY VALUE`、定数）、`OMITTED` で、`CALL` が定数を使うとき、または関数の参照のときです。それ以外は、その `CALL` で実行が終わります。添え字がある場合、プログラム名が項目にある場合、それ自身が省略されているかもしれない呼び出し側のパラメーターと `OMITTED` が並ぶ場合です。
- **直し方：** 引数ごとに名前を付けます。`USING NAME-IN NAME-2` と書き、`NAME-2` を記述します。再定義が必要なら、引数を一つだけ渡し、`USING` の後には再定義される項目だけを書きます。
- 以前の Cobaltite はこれらのプログラムをメッセージなしで実行し、`run` は最初の引数、Java は最後の引数を使いました。一つのファイルの二つのレコードでは、`run` は両方に最後の引数を表示しました。
- **項目とそれを再定義する項目に引数が一つだけのとき：** プログラムは二つ目の名前を最初に使うところまで動き、引数のないほかのパラメーターと同じく、そこで `… is used, but the program was called without it` と示して止まります。以前の Cobaltite はそこでその引数を表示しました。再定義する項目を `USING` から取り除いてください。その項目は、再定義される項目の記憶域を使います。
- `unguaranteed` で受け入れると、`UCA066` では IBM と同じく最後の引数が有効です。`UCA067` では名前ごとに自分の引数を持ちますが、同じレコード領域のレコードは一つの記憶域のままで、最後の引数が入ります。`run` は警告付きでそう動きます。`java` はこのレベルを拒否します。`compile` は、二つの記憶域が違うことがソースから分かるときに拒否し、それ以外ではコンパイルしたプログラムがその `CALL` で終わります。
- 影響がないもの：`CALL "GREET" USING FIRST-NAME FIRST-NAME` のように両方が同じ項目の場合、引数が一つの `CALL`、両方に同じ項目を渡すか引数の少ない関数の参照、このような見出しがあってもどこからも呼ばれないプログラムや関数。
- 見出しに記憶域が同じ二つの項目があると、両方が同じ引数を受け取る場合でも `java` は拒否します。プログラムに同じ名前が 2 回あり、`CALL` のプログラム名が項目にある場合も拒否します。

ほかの方言：

| 方言 | 同じ名前が 2 回 | 項目とそれを再定義する項目 |
| --- | --- | --- |
| IBM | 最後の引数が有効（Enterprise COBOL 6.4 Language Reference、p. 261） | 名前ごとに自分の引数を持つ |
| GnuCOBOL | cobc 3.2 と同じく拒否 | `REDEFINES` のあるパラメーターは cobc 3.2 と同じく拒否 |
| その他 | 拒否 | 拒否 |

**IBM の結果は新しいものです。** 以前の Cobaltite は、2 回書かれた名前に最初の引数を使いました。上のプログラムは以前は `Anna` を表示し、現在は `--dialect IBM` で `Berta` を表示します。最初の引数が必要なら、見出しの `USING` の後に違う名前を書いてください。GnuCOBOL とその他の方言で拒否されるプログラムは、以前は動いていました。そこでも、パラメーターごとに `REDEFINES` のない自分の名前が必要です。

**CICS のプログラムで、`DFHCOMMAREA` を再定義する項目が `USING` の後にあり、`DFHCOMMAREA` 自身がないときは、実行の前に拒否します。** IBM と Micro Focus の両方です。変換プログラムは見出しの名前の前に `DFHCOMMAREA` を置く（CICS TS 5.3 Application Programming Guide、p. 89）ので、二つは記憶域が同じパラメーターになります。以前の Cobaltite はこのようなプログラムを実行しました。

- 影響があるもの：`01 A REDEFINES DFHCOMMAREA` と `PROCEDURE DIVISION USING A`。
- メッセージ：`not supported: a name more than once after USING, or beside the item which it redefines, in a program for CICS`。
- 直し方：`PROCEDURE DIVISION USING DFHCOMMAREA` と書くか、`USING` を省きます。このとき `A` は COMMAREA です。`CALL` が渡すのは、これまでどおり `DFHEIBLK` と COMMAREA です。

<a id="address-beside-redefined-parameters"></a>
## 一つの記憶域を共有するパラメーターとアドレス

**IBM と Micro Focus では、二つ以上のパラメーターが `REDEFINES` で一つの記憶域を共有し、その記憶域のレコードのアドレスを設定するか読み、そのときほかのパラメーターがどこにあるかで結果が変わるプログラムを、実行の前に拒否します。** IBM のあるマニュアルではすべてに一つのレジスターがあり（Enterprise COBOL 3.2 Language Reference、p. 11）、後のマニュアルでは名前ごとに引数があります（Enterprise COBOL 6.4 Language Reference、p. 261）。Micro Focus では、HRLHLHPDFC03 は書かれた項目のアドレスだけを述べています。これは点 `UCA078` です。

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

**直し方：** 二つのうち一つを `USING` から取り除きます。`CALL "SHOW" USING FIRST-NAME SECOND-NAME` と `PROCEDURE DIVISION USING NAME-IN NEXT-NAME` にすると、`NAME-R` は `NAME-IN` の記憶域を使うので、プログラムは三つの方法すべてで動きます。

```
Anna ,Anna 
Berta,Berta
```

または `--unspecified UCA078=unguaranteed` で点を受け入れます。文がアドレスを与えるまで各パラメーターは自分の引数を使い、その後はその記憶域のすべてのレコードがそのアドレスにあります。上のプログラムは同じ 2 行を警告付きで表示します。記憶域が同じ二つの項目がある見出しを、`java` はどのレベルでも拒否します。

以前の Cobaltite で動き、現在は拒否されるプログラム：

| プログラム | すること |
| --- | --- |
| `USING A B` で B が A を再定義するか、`USING B C` で両方が A を再定義し、A のアドレスを設定（`SET`、`ALLOCATE`、Micro Focus では `RETURNING` または `GIVING ADDRESS OF` のある `CALL` も）するか読み、ほかのパラメーターも使う | 一つを `USING` から取り除くか、`UCA078` を受け入れる。どの `CALL` も両方に同じ引数を渡すなら、受け入れると以前と同じ結果になる |
| `USING B C` で両方が A を再定義し、A は `USING` の後になく、A のアドレスを読むだけ | 同じ |
| 同じ見出しで `BY REFERENCE ADDRESS OF A` を使うか、`EXEC CICS` のオプションで A のアドレスを設定する：`not supported yet: … are parameters with one storage: the called program sets one address, and each of them has its own` | 一つを `USING` から取り除く。`UCA078` を受け入れても動かない |
| `USING B` で B が A を再定義し、A のアドレスは読むだけで、実行が来ない文で A をデータとして使う：`not supported: A …, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: …` | B を使うか、その前に `SET ADDRESS OF A TO ADDRESS OF B` を書く。アドレスを読んでも A に記憶域はできない（Enterprise COBOL 6.4 Language Reference、p. 264、HRLHLHPDF307） |

プログラム全体を見て判断し、文の順序や呼び出し側が渡すものは見ません。そのため、次のものは結果が確かでも拒否します。`UCA078` を受け入れると、その結果になります。

- `USING B C` で両方が A を再定義し、A のアドレスを、A への `SET` の後でだけ読む。
- ほかのパラメーターを `SET` の前でだけ使う。
- Micro Focus で、一つのパラメーターが見出しに、もう一つが `ENTRY` にあり、それぞれ自分の `CALL` の後でだけ使う。この場合、一つを `USING` から取り除いても動かない。
- どの `CALL` も両方に同じ引数を渡し、アドレスを読むだけ。

**Micro Focus の `STICKY-LINKAGE"1"` と `"2"` では、パラメーターが一つでも `UCA078` になることがあります。** `USING B` で B が A を再定義し、A のアドレスを設定するか読む場合です。`USING` の後にない項目は `CALL` の間でリンクを保ち（HRCDRHCDIR6S）、パラメーターは引数を改めて受け取りますが、両者は一つの記憶域です（HRLHLHPDF40K）。

| プログラム | 結果 |
| --- | --- |
| A にアドレスを与え（`SET`、`ALLOCATE`、`RETURNING` か `GIVING` 付きの `CALL`、または `BY REFERENCE ADDRESS OF A`）、B を使い、A も使う：データとして使うか、そのアドレスを読むか `BY REFERENCE` で渡す | 現在は拒否：`not supported: the address of A, as the parameter B has the same storage by REDEFINES and STICKY-LINKAGE keeps the link of A apart from that of B: no page tells where each of them is then`。以前は実行できた。二つの名前の一方だけを使うか、その点を受け入れる |
| A のアドレスを読むだけで、アドレスを与える文がない | 現在は同じメッセージで拒否。その点を受け入れる |
| A にアドレスを与え、B を使わない | 以前と同じく、A はアドレスを保つ。最初の `CALL` を `IF ADDRESS OF A = NULL` で調べる場合も同じ |
| A にアドレスを与え、B を使う。A の名前はアドレスを設定する所（`SET`、`ALLOCATE`、`RETURNING` か `GIVING` 付きの `CALL`）にだけある | 2 回目の `CALL` の後、B は自分の引数にある。`"1"` で引数がなければ `B is used, but it has no address` で実行が終わる。以前の Cobaltite は `SET` のアドレスを保った。アドレスを残すには、B ではなく A を使う |

B も使う場合、最初の `CALL` を `IF ADDRESS OF A = NULL` で調べるプログラムは、A のアドレスを読むので拒否されます。点を受け入れると、B が引数を受け取っていれば、両者が一つの記憶域なので、この条件は最初の `CALL` ですでに偽になります。二つの名前の一方だけを使えば避けられます。

点を受け入れると、両方がパラメーターのリンクを使うので、2 回目の `CALL` は A も移します。結果が確かでも拒否される次の 2 種類では、受け入れるとその結果になります。`"2"` で後の `CALL` が何も渡さない場合と、どの `CALL` でも A と B を使う前に A にアドレスを与える場合です。

影響がないもの：

- **パラメーターが一つ：** それが再定義する項目への `SET ADDRESS OF` は両方を移します（Enterprise COBOL 6.4 Language Reference、pp. 225、264、HRLHLHPDF40K、HRLHLHPDFC03）。その項目の `ADDRESS OF` は引数のアドレスです。
- **ほかのパラメーターが `USING` の後に書かれているだけ、** またはその長さだけを使う場合。
- **`FUNCTION LENGTH(ADDRESS OF A)`：** アドレスを使いません。
- **パラメーターを再定義する項目：** それに `SET ADDRESS OF` を使うと、そのパラメーターとそれを再定義するすべての項目が一緒に移ります（`SET ADDRESS OF B`、[下記](#setting-the-address-of-a-redefining-item)）。

<a id="setting-the-address-of-a-redefining-item"></a>
### REDEFINES を持つ項目のアドレスを設定する

**B が `LINKAGE SECTION` の `REDEFINES` を持つ 01 級または 77 級の全体の項目であれば、`SET ADDRESS OF B` は実行できます**（Enterprise COBOL 6.4 Language Reference、p. 443、HRLHLHPDFC03、ED 2.1 en）。

**アドレスは 1 つの項目ではなく、記憶域全体のものです。** A と、A を再定義するすべての項目は 1 つのアドレスを持ちます（Enterprise COBOL 6.4 Language Reference、p. 225、HRLHLHPDF40K）。`SET ADDRESS OF B` はすべてを移し、`SET ADDRESS OF B` の後の `SET ADDRESS OF D` は B と D の両方を 2 番目のアドレスに置きます。`ALLOCATE B`、`BY REFERENCE ADDRESS OF B`、`CALL ... RETURNING` または `GIVING ADDRESS OF B`（Micro Focus）、`EXEC CICS ... SET(ADDRESS OF B)` も同じです。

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

`cobaltite run --dialect IBM P.cbl`、コンパイルしたプログラム、Java はどれも次を表示します。

```text
A 1234 B 1234
```

**IBM と Micro Focus では、記憶域のすべての項目がデータとして使えるわけではありません**（Enterprise COBOL 6.4 Language Reference、p. 264、HRLHLHPDF307、ED 2.1 en）。使えるのは、`USING` の後の項目、文がアドレスを与える項目（`SET ADDRESS OF`、`ALLOCATE`、`BY REFERENCE ADDRESS OF`、`EXEC CICS ... SET(ADDRESS OF ...)`、Micro Focus ではさらに `CALL ... RETURNING` または `GIVING ADDRESS OF`）、およびそれらを再定義する項目です。B と D が A を再定義し、B だけを設定すると、A と D は使えません：`not supported: A, as it does not have storage of its own, nor is it a parameter`。それらのアドレスも設定するか、B を使います。その記憶域にパラメーターがあれば、メッセージがその名前を示します。`ADDRESS OF D` を読むことはでき、B のアドレスが得られます。

**GnuCOBOL では記憶域のすべての項目が使えます**（cobc 3.2 で実測）。パラメーターは `REDEFINES` を持てません：`B after USING has REDEFINES, which a parameter cannot have (measured with cobc 3.2)`。`ALLOCATE B` は `B has to be BASED for ALLOCATE` で拒否されます。代わりに `SET ADDRESS OF B` を書きます。実行時のメッセージは記憶域の最初の項目を指します。`ADDRESS OF B` を尋ねただけで B を使うと、`A is used, but it has no address` となります。

**次の CALL では**、パラメーターは再び引数の位置になります。パラメーターでない項目は次のとおりです。

- IBM：INITIAL でも RECURSIVE でもなく、THREAD でコンパイルされていないプログラムではアドレスを保ちます（Enterprise COBOL 6.4 Language Reference、p. 18）。INITIAL ではアドレスがありません。動的に呼んだプログラム（`DYNAM`、または項目の中の名前）を CANCEL した後もありません。静的に呼んだプログラムには CANCEL は何もしないので（p. 327）、アドレスは残ります。RECURSIVE、THREAD、メソッドでも言語リファレンス上はアドレスがありませんが、Cobaltite は保ちます。これに依存しないでください。
- GnuCOBOL はアドレスを保ちます。INITIAL と CANCEL の後では Cobaltite にはアドレスがなく、cobc 3.2 は保ちます。
- STICKY-LINKAGE なしの Micro Focus ではアドレスがなく、使うと実行が終了します（HRCDRHCDIR6S）。

**1 つの記憶域に複数のパラメーターがあるとき**、それぞれは自分の引数のアドレスを持ちます。ある文がアドレスを設定し、そのパラメーターの別のものが使われると、プログラムは `UCA078` の点で拒否されます（[上記](#address-beside-redefined-parameters)）。

**記憶域に、設定できる固有のアドレスがない場合は拒否されます：**

- 見出しの `RETURNING` の後の項目：`not supported yet: setting the address of B, as it redefines A, which is after RETURNING`
- Micro Focus で、メソッドのパラメーター：`not supported yet: setting the address of B, as it redefines A, which is a parameter of a method`。`SET ADDRESS OF A` を書くと B も移ります（Java については下記参照）。
- Micro Focus で、記憶域が、それ自身に `REDEFINES` があるメソッドのパラメーターのものである項目：`not supported yet: setting the address of D, as it redefines A, and the parameter B of the method has the same storage`。`REDEFINES` がなく、パラメーターでもない `LINKAGE SECTION` のレコードを使います。

**Java では**、上のプログラムは `run` と同じように実行できます。次のものは `run` とコンパイルしたプログラムは実行しますが、Java は拒否します：

- `BY REFERENCE ADDRESS OF B`（`ADDRESS OF B`）
- `EXEC CICS ... SET(ADDRESS OF B)`（`EXEC CICS`）
- Micro Focus で、まだのもの：パラメーターでない `LINKAGE SECTION` のレコードがアドレスを得るメソッド：`records of the LINKAGE SECTION which are not parameters and get an address, which each call of Micro Focus unlinks without STICKY-LINKAGE`。

Java ではまだできず、変換時にも知らされないもの：Micro Focus のメソッドが、`SET P TO ADDRESS OF W` のように、それ自身の `LOCAL-STORAGE` の項目のアドレスを取る場合です。書き出された Java のクラスはコンパイルできません（`cannot find symbol`、`forgetStorage()`）。`run` またはコンパイルしたプログラムを使います。

**`LINKAGE SECTION` の外の項目では、メッセージが変わります。** B が `WORKING-STORAGE` または `LOCAL-STORAGE` で `REDEFINES` を持つとき、`SET ADDRESS OF B` は `the address of B cannot be set: it has to be a whole record, one of the LINKAGE SECTION`（GnuCOBOL：`... a BASED one or one of the LINKAGE SECTION`）で拒否されます。以前のメッセージは `not supported: setting the address of B, as it has REDEFINES` でした。従属する項目や `LINKAGE SECTION` の全体のレコードでない項目も同じメッセージです。従属する項目では、全体のレコード B のアドレスを設定します。`LINKAGE SECTION` の外の項目では、`LINKAGE SECTION` の 01 級の項目として記述するか、`ADDRESS OF B` を送り側のオペランドにします。

<a id="address-of-a-parameter-of-an-ibm-method"></a>
### IBM のメソッドのパラメーターのアドレス

**IBM のクラスのメソッドでは、パラメーターは `INVOKE` のたびに、最初から自分の記憶域に引数の値を持ちます。メソッドがその `ADDRESS OF` を使う場合も同じです**（Enterprise COBOL 6.4 Language Reference、pp. 262、364：「only a temporary copy」）。その `ADDRESS OF` は NULL ではありません。`SET ADDRESS OF` の後は、メソッドが終わるまで新しいアドレスにあります。次の `INVOKE` では再び引数になります（p. 18）。これは `run` の場合です。コンパイルしたプログラムと Java は IBM のクラスに対応していません。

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

`cobaltite run --dialect IBM` の表示：

```text
A 000000007
Z 000000055 W 000000042
```

`IF` 全体を `SET ADDRESS OF A TO ADDRESS OF W` に替えると、`A 000000042` と表示します。

| 影響を受けるもの（IBM、メソッドがパラメーター、または同じ記憶域の項目の `ADDRESS OF` を使う） | 以前の Cobaltite | 現在 | 対処 |
| --- | --- | --- | --- |
| その `ADDRESS OF` のあらゆる使用 | 引数の値が、メソッドの記憶域の最初の項目に、メッセージなしで上書きされた。または `A is used, but it has no address` で実行が止まった | その項目は値を保ち、A は引数を持つ | 不要。そのような実行が書いたデータを確認する |
| `IF ADDRESS OF A = NULL SET ADDRESS OF A TO ADDRESS OF W` | 真：A は W だった | 真ではない：A は引数 | A を W にするなら、`IF` なしで `SET` を書く |
| パラメーター B が A を再定義し、A、または同じく A を再定義する D を、`IF ADDRESS OF D = NULL … ELSE` の後でデータとして使う | 真なので、その使用には来なかった。または、そこで実行が止まった | 実行の前に拒否：`not supported: D, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: use B, or write SET ADDRESS OF D TO ADDRESS OF B before it`（p. 264） | メッセージのとおりにする |
| パラメーター A を再定義する B、または `REDEFINES` のあるパラメーターと同じ記憶域の項目への `SET ADDRESS OF` | 拒否：`not supported yet: setting the address of B, …` | 実行する | 不要 |

<a id="the-word-program-after-call"></a>
## CALL の後の語 PROGRAM

**`CALL PROGRAM "SUB"` は、どの方言でも実行の前に拒否します。** 以前の Cobaltite は、Micro Focus、IBM、GnuCOBOL でこれを `CALL "SUB"` として実行しました。呼んだプログラムから戻る必要があるなら、その語を取り除いてください。

| 方言 | 理由 | メッセージ |
| --- | --- | --- |
| Micro Focus | この書き方は Data General Interactive COBOL のもので、指令 `DG` が必要です（HRLHLHDDGI01U914、HRCDRHCDIR2O）。`DG` があれば `CHAIN` と同じですが、`CALL PROGRAM` はそのときも拒否します。[`CHAIN`](#chain) と書いてください。`run` とコンパイルしたプログラムが実行します | `PROGRAM after CALL is syntax of Data General Interactive COBOL` |
| IBM | `CALL` の形式にこの語はありません（Enterprise COBOL 6.4 Language Reference、p. 318） | `the CALL statement does not have PROGRAM` |
| GnuCOBOL | cobc 3.2 が拒否します | `cobc 3.2 does not take PROGRAM after CALL` |

影響がないもの：`CALL C0 "SUB"` のように、プログラム名の前にある呼び出し規則の呼び名。`REMOVE"PROGRAM"` を使うときの、`PROGRAM` という名前の項目。

<a id="return-code-of-a-program-of-another-dialect"></a>
## 別の方言のプログラムの RETURN-CODE

**プログラムは、呼び出したプログラムの `RETURN-CODE` を数として受け取ります。両者の方言が違うときも同じです。** 「set to the value of the RETURN-CODE special register in the called program」とあります（Enterprise COBOL 6.4 Language Reference、p. 24）。IBM と RM/COBOL では `S9(4) BINARY`、GnuCOBOL と ISO 1985 では `S9(9) COMP-5` です。

**Java ではまだのもの：Micro Focus のプログラムが `GOBACK GIVING` か `EXIT PROGRAM GIVING` で返す数。** 別の方言の呼び出す側の `RETURN-CODE` は元の値のままで、`CALL` の `RETURNING` の後の項目は呼ばれたプログラムの `RETURN-CODE`（設定していなければ 0）を受け取り、メッセージも出ません。`run` とコンパイルしたプログラムはその数を受け取ります。呼び出されるプログラムに `GOBACK GIVING 7` の代わりに `MOVE 7 TO RETURN-CODE` と `GOBACK` を書けば、どの方法でも正しくなります。

GnuCOBOL のプログラムが IBM のプログラムを呼び出します。`cobaltite.toml`：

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

`ibm/STOCK.cbl`。`DYNAM` がないと `compile` は二つを一緒には受け付けません：

```cobol
       CBL DYNAM
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       PROCEDURE DIVISION.
           MOVE 7 TO RETURN-CODE
           GOBACK.
```

`cobaltite run --project . ORDERS.cbl ibm/STOCK.cbl`、コンパイルしたプログラム、Java に変換したプログラムは、どれも次のように表示します：

```text
STOCK GAVE +000000007
```

| プログラム | 以前のビルド | 現在 | 対処 |
| --- | --- | --- | --- |
| IBM と GnuCOBOL または ISO 1985（どちらが呼び出す場合も）、および RM/COBOL を呼び出す GnuCOBOL または ISO 1985。`run` で | 呼び出されたプログラムが戻るときに異常終了した。`RETURN-CODE` を書いたプログラムがなくても同じ | 実行が続く | 不要 |
| 同じ組み合わせ。コンパイルしたプログラムで | 7 が 1792 になった。呼び出す側が IBM のプログラムなら、その `WORKING-STORAGE` の 2 バイトも上書きされた | 7 で、何も上書きされない | その実行のプログラムをすべてコンパイルし直し、そのような実行が書いたデータを確かめる |
| 規則ファイルで一方だけ `byte-order` が違う二つのプログラム。`run` とコンパイルしたプログラムで | 7 が 117440512 になった | 7 | コンパイルし直す |
| 4 桁を超える数を返すプログラムを IBM のプログラムが呼び出す。Java で | 70007 | 7。`MOVE` や `run` と同じく先頭の桁が失われる | 変換し直し、返す数を 4 桁までにする |

### 呼び出されるプログラムの見出しに RETURNING があるとき

**見出しに `RETURNING` がある別の方言のプログラムを `RETURNING` なしで `CALL` すると、その項目が `RETURN-CODE` と同じ 4 バイトでない場合、`run` は止まります。** GnuCOBOL と ISO 1985 の呼び出す側についてです。同じ `cobaltite.toml` で、`ASKS.cbl`：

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

`cobaltite run --project . ASKS.cbl ibm/PRICE.cbl` は `PRICE` が戻るときに止まります。以前のビルドはここで異常終了しました：

```text
not supported: PRICE has RETURNING in its header, and is called without it: R has 2 bytes, and RETURN-CODE has 4. Give the CALL the phrase RETURNING, with a numeric item described as R, or with PIC 9 of its length where R has digits as characters
```

**対処：** `CALL` にこの句を付け、`R` と同じ記述の項目を書きます。すると `run`、コンパイルしたプログラム、Java は `DONE` を表示します：

```cobol
           CALL 'PRICE' RETURNING N
```

- 数字だけの文字の項目、たとえば `0042` が入る `PIC X(4)` には、同じ長さの数字項目 `PIC 9(4)` を書きます。`java` は二つの項目に同じ記述を求めるので、これを拒否します。
- この句が受け取るのは数字項目だけです。集団項目や数字でない文字の場合は、見出しを直すしかありません。
- 4 バイトの項目なら、これまでどおり続きます。`RETURN-CODE` はそのバイトを受け取ります。`OCCURS DEPENDING ON` のある集団項目は、プログラムが戻るときの長さで数えます。
- コンパイルしたプログラムはこの句がなくても続き、`RETURN-CODE` にその項目の値は入りません。まだ `run` と同じではありません。`java` はこのような `CALL` を拒否します。

### Micro Focus のプログラムが別の方言のプログラムを呼び出すとき

**このような実行は `CALL` で止まります。`run`、コンパイルしたプログラム、Java のどれでも同じです。** Micro Focus はプログラムが返すものをシステム領域から受け取りますが（HRLHLHPDF804）、別の方言のプログラムにはそれがありません。`ORDERS.cbl` を `dialect = "mf"` にすると、メッセージは次のとおりです：

```text
the size of the system area of STOCK is not known, as that of addresses is not
```

- 以前のビルドは、Java では GnuCOBOL と ISO 1985 に対してこの `CALL` を実行し、IBM に対しては `RTNCODE-SIZE` で止まりました。
- **対処：** この二つを一緒に実行する方法はありません。両方のプログラムを同じ方言にしてください。
- 逆に、別の方言のプログラムが Micro Focus のプログラムを呼び出す場合は動きます。ただし Java では `GIVING` の数（`RETURN-CODE` と `RETURNING` の後の項目）は得られません（[上記](#return-code-of-a-program-of-another-dialect)）。

<a id="chain"></a>
## CHAIN 文

**Micro Focus の `CHAIN` は `cobaltite run` とコンパイル済みプログラムで実行されます。**ある実行のうちの別のプログラムに制御を渡し、新しい実行単位のメインプログラムとして走らせ、戻りません。Java は `CHAIN` を含むプログラムを拒否します（`not supported in Java: CHAIN is not executed yet`）。他の方言では `not supported: chain …` のままです。この文は Micro Focus だけのものです。

- **対象**は、独立した `PROGRAM-ID` の名前を値とする字面または英数字項目です。`CHAIN` を実行するプログラム自身、別のプログラムの中にあるプログラム、`ENTRY` 点の名前への `CHAIN` は拒否されます（`HRLHLHPDF806`）。項目の中の名前は文の実行時に、`CALL` と同じく `CASE`、`FOLD-CALL-NAME`、`MAPNAME`、`TRUNCCALLNAME` の規則で探します。
- **`USING` は値を移します。**`CHAIN "S" USING X` は、`CHAIN` を実行するプログラムの COBOL の `MOVE` の規則で、各識別子の値を `S` のヘッダの対応する仮引数へ移します。PICTURE と USAGE による変換、切り捨て、埋め字を行い、どちらかが集団項目ならバイトを移します。[`MOVE` にできないことは実行を止めます](#chain-using-が止まるまたは別の値になるプログラム)。マニュアルのページは矛盾しています。`HRLHLHPDF806` は操作が値を移すと述べ、`HRLHLHPDF804` は `BY REFERENCE` で記憶域を共有すると述べます。文のページである `HRLHLHPDF806` が優先します。値は新しい実行単位の記憶域に入り、`CHAIN` を実行したプログラムやその呼び出し元の記憶域には入らないので、それらを後で呼び直しても変わりません。
- **すべてのプログラムが取り消されます。**`CHAIN` を実行するプログラムと、それが呼んだすべてのプログラムが取り消されます（`HRLHLHPDF805`、`HRLHLHPDF806`）。ファイルは閉じられ、`CBL_ALLOC_MEM` の記憶域は解放され、プログラムが再び走るときデータは初期値です。`CANCEL` と違い、活動中のプログラムも取り消されます。
- **`EXIT PROGRAM` は新しいメインプログラムで効力を持ちません。**その後の文から続き、`GOBACK` またはプログラムの終わりが、その `RETURN-CODE` または `GOBACK GIVING` の項目で実行を終えます。
- **`ON EXCEPTION` と `ON OVERFLOW`** は、その名前のプログラムがないときに句を実行し、`END-CHAIN` の後から続けます。このとき何も取り消されません。句がなければ実行は `CHAIN: there is no program NAME` で止まります。`HRLHLHPDF806` は `CHAIN` にプログラムの[ファイルの名前](program-names.md#a-program-called-by-the-name-of-its-file)を書くことを許していますが、まだ実行せず、句があっても拒否します：`CHAIN of FOO, the file name of the program BAR, is not yet executed`。`PROGRAM-ID` の名前を書いてください。句があっても、他の拒否は実行を終えます。
- **`PROCEDURE DIVISION CHAINING`** は `USING` と同じです（`HRLHLHDPF602`）。Micro Focus だけで受け付けます（規則 [`types.chain`](../execution/semantic-rules.md)）。

まだ実行せず、実行前または文のところで拒否するもの（メッセージは `not supported: …` で始まる）：識別子の `BY REFERENCE` 以外の `USING` の形（BY CONTENT、BY VALUE、字面、`OMITTED`、`ADDRESS OF`、ポインタ項目）、項目の中の名前と `USING` の併用、ヘッダの仮引数と違う個数のオペランド、CICS 用のプログラムでの `CHAIN`、`EXTERNAL` のレコードやファイルまたは `EXEC SQL` を含む実行での `CHAIN`、`cobaltite test` での `CHAIN`、別のプログラムの中のプログラムでの `CHAIN`。ヘッダに `RETURNING` のある対象は、その形がまだでないからではなく、ヘッダのページが禁じているので拒否されます。

次の例は `cobaltite run --dialect MF --format FREE chain.cbl` で、コンパイルしたプログラムでも同じく `M ABC after` を表示します：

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

拒否のメッセージ（実行が表示するとおり）：

- プログラム `M` の `CHAIN "M"`：`CHAIN of M: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)`。
- `CHAIN "S" USING BY CONTENT X`：`not supported: CHAIN USING BY CONTENT is not yet executed: CHAIN USING takes identifiers BY REFERENCE here`。
- `CHAIN N USING X`（`N` は項目）：`not supported: CHAIN of a name in an item with USING is not yet executed`。
- `EXTERNAL` のレコードかファイルがある実行：`not supported: CHAIN in a run with EXTERNAL data or files is not yet executed: HRLHLHPDF805 and HRLHLHPDF806 do not tell whether EXTERNAL data is kept and EXTERNAL files stay open`。
- 入力の記述に `[opentp1]` がある実行（[OpenTP1](input/README.md#opentp1)）：`not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process`。
- `CHAIN "S"` で `S` のヘッダに `RETURNING` がある：`S gives back R with RETURNING, so it has to be called by another program`。
- Java：`not supported in Java: CHAIN is not executed yet`。

### CHAIN USING が止まる、または別の値になるプログラム

**`CHAIN USING` は、項目から仮引数への `MOVE` と同じことをします。**`MOVE` のページ（`HRLHLHPDFA02`）が禁じるものは、値を移す前に、`CHAIN` のところで `MOVE` のメッセージを出して実行が止まります。それまでの表示は残ります。どちらかが集団項目なら、仮引数にはバイトが入ります。効くのは `CHAIN` を実行するプログラムの指令で、対象のプログラムのものではありません：`HOST-NUMMOVE`、`RM`、`TRUNC"ACU"`、`DE-EDIT"1"`、`SIGNDISCARD`。Micro Focus の `run` とコンパイルしたプログラムだけです。[`check --json --for run,compile`](json.md#runcompilejava-が拒否するもの) は、必ず止まる `CHAIN` をそれぞれ示します（`check.calls.chain`）。値によるものは示しません。

**値のないバイトを持つ項目は、`CHAIN` のところで実行を止めます。**変数のない `ACCEPT G FROM ENVIRONMENT` の後では、`CHAIN "S" USING G` は `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined`（HRLHLHPDF801）で止まります。`HOSTFD` では、レコード領域にないバイトは `UFI040` または `UFI041` として止めます。`CHAIN` の前に項目に値を入れてください。そのようなバイトをそのまま残す `INITIALIZE` は止めず、実行は続いてその使用を知らせます（[未定義のバイト](other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)）。

止まるもの：

| 作用対象と仮引数 | 以前の Cobaltite | メッセージ | すること |
| --- | --- | --- | --- |
| 小数のある数を `PIC X`、`JUSTIFIED`、英数字編集項目へ | 小数点のない数字 | `P cannot receive a number with decimals` | `-(4)9.99` のような項目へ `MOVE` し、それを渡す。数字だけなら、それを再定義する `PIC X` の項目を渡す |
| 数または数字編集項目を `PIC A` へ | その文字 | `A is numeric, so it cannot be moved to P, which is alphabetic` | `PIC X` の項目へ `MOVE` し、それを渡す |
| `PIC A` または英数字編集項目を数、数字編集項目、`COMP-1`、`COMP-2` へ | 数字が入っていればその数 | `A is alphabetic, so it cannot be moved to P, which is numeric` | `PIC X` の項目へ `MOVE` し、それを渡す |
| `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` を `PIC X`、英数字編集項目、集団項目へ | その数字 | `A cannot be moved to P: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)` | 文字へは、その型のすべての桁を持つ項目（下を参照）へ `MOVE` する。集団項目へは、作用対象を集団の中の項目にする |
| Visual COBOL 4.0 以降で、`PIC X(8)` の `COMP-X` や `COMP-5` を文字へ | 18 桁 | `not supported: A, PIC X(8) COMP-X or COMP-5, moved to characters, …`（`UAR021`） | `PIC 9(20)` へ `MOVE` し、それを渡す。`PIC 9(18)` は以前と同じ 18 桁を示し、より大きな数の先頭 2 桁を失う。または、この点を受け入れる：`--unspecified UAR021=unguaranteed` |
| `COMP-1` または `COMP-2` を `PIC X` へ | 内部エラー | `not supported: this MOVE to P, as only numbers are moved to and from floating point` | 数または数字編集項目へ `MOVE` し、それを渡す |
| オブジェクト参照を `PIC X` へ | 動いた | `A is an object reference, which is set with SET, not moved` | なし：そのような値はない |
| DBCS の項目をより長い `PIC X` へ | 動いた | `not supported: moving A to P, which would be padded: …` | 同じ長さの仮引数にする |
| 数を DBCS の項目へ | 動いた | `this cannot be moved to P, which is of class DBCS: …` | `PIC X` の仮引数にする |
| `RM`：文字を `COMP`、`COMP-3`、`COMP-5` へ | その数 | `not supported: moving characters to P with RM, as it is not of USAGE DISPLAY` | `MOVE FUNCTION NUMVAL(A)` で数の項目へ移し、それを渡す |
| `DE-EDIT"1"`：空白、小数点、符号のある数字編集項目を数へ | その数 | `not supported: moving A with DE-EDIT"1", …`（`UDI033`） | `MOVE FUNCTION NUMVAL(A)` で数の項目へ移し、それを渡す |
| `HOST-NUMMOVE`（`DIALECT"OS390"` によるものも）：他の文字が入った `USAGE DISPLAY` の数 | その文字、またはエラー 163 | `not supported: moving A with HOST-NUMMOVE, as its characters are not a valid number` | 先に `IF A IS NOT NUMERIC` で調べるか、項目に値を入れる |
| どの作用対象でも、プログラムが仮引数を再定義するより長いレコードを、渡されたものを超えて使うもの | レコード全体に広がった値、または空白 | `Q goes up to byte 10, but the program was called with something of 3 bytes` | [数はより大きな項目へ移す。または、ヘッダに長いレコードを書く](#仮引数を再定義するより長いレコード) |

別の値で続くもの：

| 作用対象と仮引数 | 以前の Cobaltite | 現在 | すること |
| --- | --- | --- | --- |
| 数を集団項目へ | その数字。符号は失われた | そのバイト | 数が必要なら、集団の中の項目を仮引数にする |
| 集団項目、または複数の項目か集団のレベル 66 を、数または編集項目へ | その数、またはエラー 163 | そのバイト | 集団の中の項目を渡す |
| `COMP-1`、`COMP-2`、外部浮動小数点項目を集団項目へ | 内部エラー、または拒否 | そのバイト | 何もしない |
| `OCCURS DEPENDING ON` のある集団項目を `JUSTIFIED` または編集の仮引数へ | すべての反復の分の空白が付いた | 実際にある反復だけ | 何もしない |
| `RM`：文字を `USAGE DISPLAY` の `PIC 9` へ | `0012` | `MOVE` と同じ `  12` | `FUNCTION NUMVAL` |
| `TRUNC"ACU"`：桁の多すぎる数を `COMP-5` へ | すべての桁 | PICTURE に合わせて切り捨て | 桁の多い仮引数にする |
| 自分の仮引数を別の順で渡してさらに `CHAIN` するプログラム、または呼んだプログラムがそこへ `CHAIN` で戻るもの | 同じ値が 2 度 | 仮引数ごとにその値 | 何もしない |
| 数、編集項目、浮動小数点項目、`JUSTIFIED` の仮引数で、[それを再定義するより長いレコード](#仮引数を再定義するより長いレコード)があるもの | `000` などの誤った値、エラー 163、または内部エラー | `MOVE` の値 | 何もしない |

2 進の型のすべての桁を持つ項目は、`BINARY-CHAR` に `PIC S9(3)`、`BINARY-SHORT` に `S9(5)`、`BINARY-LONG` に `S9(10)`、`BINARY-DOUBLE` に `S9(19)`、`UNSIGNED` ならそれぞれ `9(3)`、`9(5)`、`9(10)`、`9(20)` です。仮引数は少なくとも同じ長さにします。

次のプログラムは `A cannot be moved to P: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)` で止まります：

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

間に項目を置くと `[0000000012  ]` を表示します：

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

#### 仮引数を再定義するより長いレコード

**連鎖先のプログラムは、このようなレコードを、渡されたものを超えて使うところで止まります。**例は `01 P PIC X(3)` に対する `01 Q REDEFINES P PIC X(10)` です。`P` がどの種類の項目でも、値は `P` だけに入り、その後ろには渡されたものしかありません。

- `MOVE` が文字を写す場合（`PIC X`、`PIC A`、集団項目など）は、作用対象の長さまでレコードを使えます。作用対象が `PIC X(10)` なら `Q` の全体があります。
- `MOVE` が別の値を作る場合（数、編集項目、`JUSTIFIED` など）は、作用対象がもっと長くても、`P` の長さまでしか使えません。
- どの使い方でも同じです。`DISPLAY`、レコードへの `MOVE`、`INITIALIZE`、さらに渡すこと。そのような使い方に来ないプログラムは動きます。

古い版は、長いレコードの全体に値を書きました。そのため `P` が誤ることがあり（`PIC 9(3)` で `000` など）、内部エラーで終わることもありました。`Q` は先行ゼロの付いた数や、文字の後ろの空白を示しました。

次のプログラムは `[123]` を表示し、`Q goes up to byte 10, but the program was called with something of 3 bytes` で止まります：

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

- **数：**仮引数を桁の多い項目へ移します。作用対象が仮引数より長いときも同じです。次は `[0000000123]` を表示します：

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

- **文字（仮引数が `JUSTIFIED` だったときも）：**ヘッダに長いレコードを書き、短いほうがそれを再定義するようにします。次は `[abc][abcde     ]` を表示します：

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


## `LOCAL-STORAGE` または `LINKAGE` の表の指標

**自分を呼び出せるプログラムでは、CALL ごとに `LOCAL-STORAGE SECTION` または `LINKAGE SECTION` の表の指標を自分のものとして持ち、CALL が値を与えるまでその指標に値はない。** Micro Focus では `LOCAL-STORAGE SECTION` のあるプログラムがこれにあたり、自分を一度も呼び出さなくてもそうである（HRLHLHPDF40F。値がないこと：HRLHLHCPRO01U052、`DEFAULTBYTE` は届かない：HRLHLHPDF306）。IBM では `RECURSIVE` のあるプログラムとメソッドである（Enterprise COBOL 6.4 Language Reference、74 および 203 ページ）。`LOCAL-STORAGE` の表はどのプログラムでもそうである。`SET … TO`、`PERFORM VARYING`（その FROM）、`SEARCH ALL` が値を与え、`SET … UP BY` は与えない。`run`、コンパイルしたプログラム、Java は同じ文を出し、同じ状態になる。

**CALL が指標に値を与えていないとき：**

| 使用 | 見えるもの |
| --- | --- |
| 添字が表の外（指標だけ、または指標に数を足すか引く）、およびその指標から始まる `SEARCH`（形式 1、逐次検索） | 実行は下のメッセージで止まる。添字なら実行時エラー（Micro Focus は UNIX で状態 255、Windows で 32、他の方言で 3）、`NOBOUND` なら当方の制限で状態 3。`SEARCH` なら当方の停止で状態 3。`SEARCH ALL` は指標に値を与え、これらに当たらない |
| 添字が表の内側、たとえば `OLDINDEX` で 9000 回の表の CALL の始めが 8224（2 つの空白） | T のための文を出し、その番号の要素を使う。今と同じ |
| その他の使用、たとえば `SET N TO X`、`IF X > 5`、`PERFORM UNTIL X > 5`、`SET X UP BY 1`、`PERFORM VARYING N FROM X`、それ以上の演算を含む添字 | 警告 `run.data.undefined-bytes` を指標と対処法とともに出す。同じ文の使用は 1 行にまとめ ` (reached N times)` を付ける。実行はどのプログラムも当てにできない値で続く |

警告の文は `the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start`、表に関するときは `the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start` である。行 `warning: <text> (reached N times)` はプログラムの出力の後に出る。`run`、コンパイルしたプログラム、Java は終わりに出す。`run --json` は初めて使った位置とともに出す。添字（表の内でも外でも）と `SEARCH` は `for T`、他の使用は `before it is used` と言う。

例 1、LINKAGE の表の指標をある CALL で SET し、次の CALL で使うプログラム：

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

`1` を表示し、2 回目の CALL が `SET X UP BY 1` について次を告げる：

```
warning: the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start (reached 1 times)
```

そして `T(X)` で実行時エラー（Micro Focus の状態 255）で止まる：

```
the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start
```

対処法は値を WORKING-STORAGE に保存することである。`01 KEPT PIC 9(5) VALUE 1.`、始めに `SET X TO KEPT`、GOBACK の前に `SET KEPT TO X`。状態 0 で終わり、何も告げず、`1`、`2`、`3` を表示する：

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

各 CALL の始めに `SET X TO 1` すれば、メッセージのとおり、状態 0 で終わり、何も告げず、`1`、`2`、`2` を表示する：指標は各 CALL で 1 から始まるので、後の CALL の `SET X UP BY 1` は 2 になる：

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

例 2、2 回目の CALL で `SEARCH` の前に `SET` がない場合：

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

1 回目の CALL は要素を見つけて `F` を表示し、呼ぶ側が `--` を表示する。2 回目の CALL は `SEARCH` で止まり（当方の停止、状態 3）、次を出す：

```
the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start
```

その CALL では `END` も `F` も表示しない。各 CALL の `SEARCH` の前に `SET X TO 1` があれば、状態 0 で終わり、何も告げず、`F`、`--`、`F` を表示する：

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

**`OLDINDEX` では** 9000 回の表は CALL の始めに 8224（2 つの空白）で、表の内側にある。添字として使うと（`MOVE ... TO T(X)`）T のための文を出し `T(8224)` を変える。今と同じ。`SEARCH` は例 2 のとおり止まる（状態 3）。これは当方の決めであり、SET の前の指標の値を述べるページはない。

**再帰のない規則**（`run.recursion` が none または not-supported）では `LOCAL-STORAGE` の表の指標の寿命は同じである。CALL ごとに新しい。プログラムを実行でき、そのような再帰をもつ組込み規則のうち、GnuCOBOL と ISO 1985 では始めの値は今日の最初の CALL のときと同じ 1 である（rules/GC-run.toml の `FirstValue::Initialized` による `initial_values()`。ただしそこでは VALUE のないデータは X"00"）。このバイトは当方の決めである。これらの方言で SET の前の指標の値を述べるページは読んでいない。この部分は警告も停止もしない。表の外の添字は通常の添字メッセージで止まり、`SEARCH` は今と同じに実行される。RM/COBOL、Hitachi、Fujitsu、ACUCOBOL-GT、NonStop、ISO 2002 以降は、組込み規則では CALL のあるプログラムを実行しない。RM/COBOL は CALL を拒否し（規則に `run.program-names` の値がない、URR042）、Hitachi と Fujitsu には完全な実行規則がなく、ACUCOBOL-GT、NonStop、ISO 2002 以降は `--rules` が要る。`--rules` を与えたときは、上の Micro Focus と IBM と同じく、与えた規則が何を告げるかと指標の値を決める。

| 影響するプログラム | 以前の Cobaltite | 現在 | どうするか |
| --- | --- | --- | --- |
| `LOCAL-STORAGE SECTION` のある Micro Focus、`RECURSIVE` のある IBM：`LOCAL-STORAGE` または `LINKAGE` の表の指標をある CALL で SET し、次の CALL で使う（run、コンパイルしたプログラム、Java、状態は同じ） | 値を保った | `SEARCH` で止まり（状態 3）、添字が表の外なら止まる（実行時エラー：Micro Focus 255、Windows 32、他の方言 3。`NOBOUND` なら 3）。他の使用は警告を出し、値も以前と違う | 各 CALL の始めに `SET` するか、値を WORKING-STORAGE に保存する |
| 同じプログラムで、最初の CALL の最初の `SET` より前にその指標を使う（run、コンパイルしたプログラム、Java） | `SEARCH` は `AT END` を実行し（Micro Focus）、または `WHEN` で止まった（IBM）。他は何も言わずに進んだ | `SEARCH` はそのメッセージで止まり（状態 3）、他は警告を出す。`OLDINDEX` では表の内側の添字は警告を出して進む | 同じ |
| GnuCOBOL、ISO 1985：`LOCAL-STORAGE` の表の指標をある CALL で SET し、次の CALL で使う | 値を保った | 各 CALL の始めに 1、cobc 3.2 と同じ。何も告げない | 同じ |
| RM/COBOL、Hitachi、Fujitsu、ACUCOBOL-GT、NonStop、ISO 2002 以降：`LOCAL-STORAGE` の表の指標をある CALL で SET し、次の CALL で使う | 値を保った | 組込み規則では CALL のあるプログラムを実行しない。RM/COBOL は CALL を拒否し、Hitachi と Fujitsu は実行規則が足りず、他は `--rules` が要る。与えた規則が値と何を告げるかを決める | `--rules` のときは各 CALL の始めに `SET` するか、バイトに頼らない |
| Micro Focus と IBM：自分を呼び出すプログラムかメソッドが、CALL の後にその表の指標を使う | 内側の CALL の指標を得た | 自分の指標を持つ | 何もしない |
| 同じく、CALL の外に `PERFORM … TIMES` がある場合、`run` とコンパイルしたプログラム | 内側の CALL の 1 回で終わった | すべての回が実行される | 何もしない |
| Micro Focus：同じく、1 つの式で 2 つの節を関数として使う場合、または節が自分を実行する場合、`run` とコンパイルしたプログラム | 内側の CALL の結果か引数 | 自分の結果か引数 | 何もしない |
