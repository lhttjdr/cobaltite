# `WITH DATA` と数字を含むクラス名（Micro Focus）

`WITH DATA` のあるクラスの結果が Cobaltite の古い版と違うとき、または古い版で拒否されたものが実行されるときに知っておくことです。

関連：[METHOD-ID の句が拒否されるとき](methods.md) · [`check` の JSON](json.md) · [すべての文書](../README.md)

**クラスは、`INHERITS FROM` または `EXTEND` の後の名前全体が指すクラスのデータを受け継ぎます（HRLHLHOOXT02、HRLHLHOOXT03）。** 古い版は、名前の最初の数字より前だけを読んでいました：`ACC2` は `ACC` になります。

| クラスの名前 | 古い版 | 現在 |
| --- | --- | --- |
| `CLASS-CONTROL` で、同じ文字で始まる別のクラスが先にある（`ACC2` の前に `ACC1` など） | `run` と `compile` が、メッセージなしに `ACC1` のデータを使うことがあった | `ACC2` のデータ |
| クラス自身の名前が同じ文字で始まる（`DFL504 INHERITS FROM DFL512 WITH DATA` など） | 拒否：`WITH DATA of DFL with DFL, whose source does not come before it`。`check` は、クラスが同じソースにあると警告した | 実行される。`check` は何も報告しない |
| 名前に数字がない | 正しい | 同じ |

**すること：** ソースは変更不要です。`WITH DATA` のあるクラスか、その親クラスの名前に数字がある場合は、そのプログラムの結果を古い版の結果と比べてください。古い版の結果が誤っている可能性があります。

**`java` も `run` と同じようにデータを取ります：** `WITH DATA` のあるクラスより前のソースにあるクラスから取ります。古い版は、クラスの名前にかかわらず、その項目 `N` について `N is not defined` と言いました。ソースは `run` と同じ順に指定してください。クラスが後に来ると、どちらも `whose source does not come before it` と言います。Java にまだないもの：クラスがこうして得る集団項目、表、再定義。変換は何も書き出す前に `not supported in Java: G, a group, table or redefinition which a class inherits WITH DATA` で止まります。そのようなクラスには `run` か `compile` を使ってください。

**CICS プログラムの `check`：** `EIBCALEN2` のような名前を `EIBCALEN` とみなさなくなりました。そのため、`DFHCOMMAREA` を使い、このような名前だけを調べるプログラム（`SUB`）は、`COMMAREA` のない `EXEC CICS LINK` のところで `SUB uses DFHCOMMAREA, but gets no COMMAREA` と報告されます。

## 例

`SAV3` のオブジェクトへの `INVOKE A "show"` は `2` を表示します。古い版は `ACC1` の値である `1` を表示しました。

```cobol
CLASS-ID. ACC1 DATA IS PROTECTED INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    ACC1 IS CLASS "one"
    Base IS CLASS "base".
OBJECT.
OBJECT-STORAGE SECTION.
01 N PIC 9 VALUE 1.
END OBJECT.
END CLASS ACC1.
```

```cobol
CLASS-ID. ACC2 DATA IS PROTECTED INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    ACC2 IS CLASS "two"
    Base IS CLASS "base".
OBJECT.
OBJECT-STORAGE SECTION.
01 N PIC 9 VALUE 2.
END OBJECT.
END CLASS ACC2.
```

```cobol
CLASS-ID. SAV3 INHERITS FROM ACC2 WITH DATA.
OBJECT SECTION.
CLASS-CONTROL.
    SAV3 IS CLASS "sav"
    ACC1 IS CLASS "one"
    ACC2 IS CLASS "two".
OBJECT.
METHOD-ID. "show".
PROCEDURE DIVISION.
    DISPLAY N
    EXIT METHOD.
END METHOD "show".
END OBJECT.
END CLASS SAV3.
```
