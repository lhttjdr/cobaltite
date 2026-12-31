# METHOD-ID の句が拒否されるとき（Micro Focus）

この文書は英語版 [`docs/using/methods.md`](../../using/methods.md) の翻訳です。正式なのは英語版です。

`METHOD-ID` の句のため、または [`OPERATOR-ID`](#operator-id) があるために Cobaltite がクラスを拒否したとき、代わりに何を書くかを示します。

関連：[メソッドと INVOKE、その根拠](../dialects/compatibility/oo-micro-focus.md#メソッドと-invoke) · [CALL が拒否されるとき](calls.md) · [文書の目次](../README.md#文書の目次)

**Cobaltite が実行できないものは、`run`、`compile`、`java` のどれも、何も実行する前に拒否します。** ソースを直してください。[設定](#private)があるのは、`PRIVATE` メソッドと同じ名前のメソッドだけです。

- `check` だけではこれらの拒否を報告しません。そこでエラーのないソースも、この 3 つのコマンドでは拒否されることがあります。`check --json --for run,compile,java` は報告します（[json.md](json.md#runcompilejava-が拒否するもの)）。
- `ABSTRACT` と `PRIVATE` のメソッドは、コマンドに渡したソースの間で検査します。その中にないスーパークラスは検査しないので、すべてのクラスを一緒に渡してください。

**実行するもの：** `ABSTRACT`、`GET PROPERTY`、`SET PROPERTY`。プロパティのメソッドは、`GET` または `SET` と大文字のプロパティ名で呼び出します。`METHOD-ID. GET PROPERTY Size.` なら `INVOKE A "GETSIZE"` です。

**正しいプログラムでは何も変えないので受け入れる句：** `PUBLIC`、`PRIVATE`、`PROTECTED`、`INTERNAL`、`FINAL`、`OVERRIDE`、`SYNC`、および `CLASS-OBJECT` 段落の中の `STATIC`。

- プログラムがこれらを守っているかは検査しません。別のクラスからの `PRIVATE` メソッドの `INVOKE` も実行します。
- `SYNC` はほかのスレッドをメソッドから締め出します。Cobaltite ではプログラムのスレッドは 1 つだけで、別のスレッドを始めるものは拒否します（[スレッド](../dialects/compatibility/execution.md#ポインタ)）。
- メソッドの `THREAD-LOCAL-STORAGE SECTION` は正しい書き方ですが（HRLHLHPDF304）、まだ実行しません。プログラムは実行前に `not supported: V, as it does not have storage of its own, nor is it a parameter` で拒否されます。プログラムの中では、この節は `WORKING-STORAGE` として実行します。

## メッセージから直し方へ

| メッセージの文 | すること |
| --- | --- |
| `not supported: STATIC of a method in the OBJECT paragraph …` | メソッドを `CLASS-OBJECT` 段落に[移す](#static) |
| `not supported: STATIC of … in …: no page tells whether there is then one item for all`（`UDT065`） | [この語を取り除くか、項目を移す](#項目の-static) |
| `not supported: EXTENSION of a method …` | メソッドをそのクラス自身か、クラス拡張（`CLASS-ID. … EXTEND …`）に書き、最初のパラメーターの代わりに `SELF` を使う |
| `… has a PRIVATE method of this name, and it is not known which of the two INVOKE SELF executes there …`（`UDT058`） | [どちらかのメソッドに別の名前を付ける](#private) |
| `the class … has no method …, while that of …, which it inherits, is ABSTRACT …` | そのクラスにこの名前のメソッドを書く。オブジェクトを作らないなら、`CLASS-ID` に `IS ABSTRACT` を書く |
| `the class … has the ABSTRACT method … and is not ABSTRACT itself …` | そのクラスの `CLASS-ID` に `IS ABSTRACT` を書く |
| `ABSTRACT of a method in the CLASS-OBJECT paragraph …`、`not supported: ABSTRACT of the method … in the class extension …` | この語を取り除き、メソッドの中身を書く |
| `not supported: REDEFINE of a method …` | オブジェクト参照の記述にかかわらずオブジェクトのクラスのメソッドを実行してよいなら、この語を取り除く。そうでなければメソッドに別の名前を付ける |
| `not supported: ASYNC of a method …`、`not supported: ASYNC-VALUE of a method …`、`not supported: ASYNC-VOID of a method …` | 呼び出し側がメソッドの終わりを待ってよいなら、この語を取り除く |
| `not supported: OPERATOR-ID …, as only managed COBOL has operators …` | [演算子を取り除くか、メソッドにする](#operator-id) |
| `a method with GET PROPERTY has no USING and has RETURNING …` | 値を持つ項目を付けて `PROCEDURE DIVISION RETURNING …` と書く |
| `a method with SET PROPERTY has one parameter after USING and no RETURNING …` | 値を受け取る項目を 1 つ付けて `PROCEDURE DIVISION USING …` と書く |

## PRIVATE

サブクラスに、スーパークラスの `PRIVATE` メソッドと同じ名前のメソッドがあります。サブクラスのオブジェクトに対して、スーパークラスの中の `INVOKE SELF` がどちらを実行するかを述べる Micro Focus のページはないので、既定では拒否します（[UDT058](../unspecified-behaviour.md#登録済みの点)）。

- スーパークラスのメソッドのつもりなら、サブクラスのメソッドに別の名前を付けます。
- サブクラスのメソッドのつもりなら、`PRIVATE` の代わりに `PROTECTED` と書きます。
- ソースを変えずにサブクラスのメソッドを実行させることもできます。警告が出て、Micro Focus が同じことをする保証はありません。

```sh
cobaltite run --dialect MF --unspecified UDT058=unguaranteed PROG.cbl
```

プロジェクトでは `cobaltite.toml` に書きます。

```toml
[unspecified]
rules = { UDT058 = "unguaranteed" }
```

## STATIC

`STATIC` のあるメソッドはクラスのもので、そのオブジェクトのものではありません。次のクラスは拒否します。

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

次のクラスは動きます。`INVOKE Account "rate" RETURNING …` で呼び出します。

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

## 項目の STATIC

オブジェクトごと、または呼び出しごとに別のコピーがある場所では、項目の `STATIC` を既定で拒否します（[UDT065](../unspecified-behaviour.md#登録済みの点)）。そのとき全体で 1 つの項目になるかどうかを述べる Micro Focus のページはありません。古い版の Cobaltite は、何も知らせずに、この語がないものとして実行していました。

**影響を受けるプログラム：** 次の場所の項目に `STATIC` があるプログラム。`run`、`compile`、`java` が拒否します。`check` だけでは何も報告しません。

| 項目のある場所 | メッセージ |
| --- | --- |
| `OBJECT` の `OBJECT-STORAGE SECTION`、または `OOCTRL(+W)` のときのその `WORKING-STORAGE` | `not supported: STATIC of N in the OBJECT paragraph, where each object has a copy of its own …` |
| プログラムやメソッドの `LOCAL-STORAGE SECTION`、または `OOCTRL(+W)` のときのメソッドの `WORKING-STORAGE` | `not supported: STATIC of N in local storage, of which each call has a copy of its own …` |
| `INITIAL` のあるプログラム、またはそれに含まれるプログラムの `WORKING-STORAGE` | `not supported: STATIC of N in a program with INITIAL, whose items each call finds in their initial state …` |

**すること：**

- オブジェクトごと、呼び出しごとに別の項目でよいなら、`STATIC` を取り除きます。プログラムの動きは以前と同じです。
- すべてのオブジェクトで 1 つにするなら、項目を `CLASS-CONTROL` のすぐ下の `WORKING-STORAGE SECTION` に移します。そこでは `STATIC` を使えます。
- すべての呼び出しで 1 つにするなら、項目を `INITIAL` のないプログラムの `WORKING-STORAGE SECTION` に移します。
- ソースを変えずに以前のとおり実行させることもできます。警告が出て、Micro Focus が同じことをする保証はありません。

```sh
cobaltite run --dialect MF --unspecified UDT065=unguaranteed PROG.cbl
```

## クラスの名前で指す項目

クラス `C` のメソッドの中で、`C::N`、`TYPE C::N`、`N OF C` は `C` の `STATIC` の項目 `N`、またはレベル 78 の定数です（HRLHLHCLANU911、GUID-CF8F85BD）。`C::T(2)` のような添字も書けます。`SELF::N` はオブジェクトの項目 `N` で、`SELF::"N"` のようにリテラルでも書けます（GUID-C5989ABA）。メソッドにある同じ名前の項目は別のものです。

| | 古い版 | 現在 |
| --- | --- | --- |
| `run`、`compile`、`java` | 拒否：`not supported: N here`、`not supported: TYPE C::N`、`not supported: SELF::N` | `C` が `CLASS-CONTROL` にあれば動く。なければ `C is not a class in the CLASS-CONTROL paragraph` |
| `check`、`C` が `CLASS-CONTROL` にないとき | `N OF C is not defined` | 指摘なし |
| `check`、`N` に `STATIC` がないとき | `N OF C is not defined`（`C` が `CLASS-CONTROL` にないときだけ） | 同じ。ただし `INHERITS` のあるクラスは継承しているかもしれないので指摘なし：`N` か `SELF::N` と書く |

**すること：**

- 例のように、クラス自身の `CLASS-CONTROL` 段落に `C` を書いてください。`check` は求めませんが、`run`、`compile`、`java` には必要です。
- 条件名（レベル 88）と、部分参照の付いた項目 `N(2:3)` は `C::` や `SELF::` を付けずに書いてください。クラスの名前や `SELF` の後にこれらの書き方をするページはなく、拒否されます。クラスの名前の後のリテラル `C::"N"` も拒否されます。`C::N` と書いてください。
- 別のクラスの項目 `D::N` はまだ実行できません。`D` が使わせる項目（`PUBLIC`、`INTERNAL`、または継承したクラスの中の `PROTECTED`）なら `N, which belongs to another program`、そうでなければ `not supported: N here` か `not supported: TYPE D::N` で拒否されます。`D` のメソッドで値を受け取ってください。
- クラスに `N` という名前のメソッドやプロパティもあるとき、`C::N` はそちらを指すため拒否されます。項目には `N` と書いてください。
- `CLASS-OBJECT` 段落や `OBJECT` 段落の項目には `N` と書いてください。継承したクラスや各オブジェクトがそれぞれ自分のものを持つため、`C::N` は拒否されます。

次のクラスは 35 を返します（クラスの 3 を使い、メソッドの 9 は使いません）。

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

演算子（`OPERATOR-ID +`）はマネージ COBOL の一部です（HRLHLHPDFX11）。Cobaltite はマネージ COBOL を実行しないので、演算子のあるクラスは全体を拒否します。

**影響を受けるもの：** ネイティブ コード用で `CLASS-CONTROL` があり、その中に `OPERATOR-ID` のあるクラス。古い版は、演算子がないものとして、何も知らせずに実行しました。

| | 古い版 | 現在 |
| --- | --- | --- |
| `run`、`compile`、`java` | 実行し、演算子を無視する | 拒否：`not supported: OPERATOR-ID +, as only managed COBOL has operators …` |
| `check` | 見出しに記述したオペランドに `A is not defined` | 何も報告しない。オペランドは演算子の中で認識される |

**すること：** プログラムのどこもその演算子を必要としないなら、取り除いてください。プログラムの動作は以前と同じです。必要なら、メソッドを書いて呼び出してください。

次のクラスは拒否されます。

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

次のクラスは、`INVOKE Account "sum" USING M K RETURNING R` で 20 と 15 に対して `0035` を表示します。結果には別の項目を使ってください。`RETURNING M` とすると A と C が同じ記憶域になり、`ADD` で[プログラムが止まります](overlapping-operands.md)。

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
