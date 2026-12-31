# Guide of the graph: what changes (docs/ai/graph-export/README.md, en, zh, ja)

1. Row "a place of a name without an answer": take out `NAMED of INVOKE` (zh `INVOKE 的 NAMED`, ja `INVOKE の NAMED`), put in `REPLY A` of Hitachi (zh `Hitachi 的 REPLY A`, ja `Hitachi の REPLY A`).
2. Row `ENTER "f" OF B`, ...: `REPLY A UPON B` stays; it is about B.
3. New rows: `PERFORM Q-S (N + 1)`, and A in `FUNCTION UPPER-CASE(A)` as an argument of PERFORM and ENTER: `any`, then `read`. `RECEIVE ... BEFORE TIME N`: `any`, then `read`. `WAIT ... STATUS N`: `any`, then `write`.
4. Behind the item `form` in the list of `unknown`:
   - en: `INVOKE ... USING A NAMED B` of Hitachi has no `form`: NAMED is taken for the name of an item, which `check` says is not defined, and B for one more argument, passed as A is.
   - zh: Hitachi 的 `INVOKE ... USING A NAMED B` 没有 `form`：NAMED 被当作项的名字（`check` 会提示它没有定义），B 被当作又一个实参，传递方式与 A 相同。
   - ja: Hitachi の `INVOKE ... USING A NAMED B` に `form` は付かない。NAMED は項目の名前として扱われ（`check` は定義されていないと知らせる）、B は A と同じ渡し方の、もう一つの実引数として扱われる。

# docs/using/unused-values.md, the row `ENTER ... USING A` and `PERFORM Q-S (A N + 1)`

   - en: | `PERFORM Q-S (A N + 1)`; `PERFORM Q-S (FUNCTION UPPER-CASE(N))` and `ENTER ... USING FUNCTION UPPER-CASE(N)`: N in an expression or a function, which is read | nothing: `any` counts as a use and a value | `DAT003` if N gets no value, as for any other read; A, an item alone, as before |
   - zh: | `PERFORM Q-S (A N + 1)`；`PERFORM Q-S (FUNCTION UPPER-CASE(N))` 和 `ENTER ... USING FUNCTION UPPER-CASE(N)`：表达式或函数中的 N，按读取计 | 没有提示：`any` 算作使用和赋值 | 如果 N 没有值，则报 `DAT003`，与其他读取相同；单独的项 A 不变 |
   - ja: | `PERFORM Q-S (A N + 1)`、`PERFORM Q-S (FUNCTION UPPER-CASE(N))`、`ENTER ... USING FUNCTION UPPER-CASE(N)`：式または関数の中の N は読み取りとして扱う | 指摘なし：`any` を使用かつ値ありと数える | N に値がなければ、ほかの読み取りと同じく `DAT003`。単独の項目 A は変わらない |

`RECEIVE ... BEFORE TIME` goes into the row of `WAIT`, `RETRY`, `CATCH`. ENTER with an item or an expression changes nothing; its rows are that of `OF B` and the function above.
