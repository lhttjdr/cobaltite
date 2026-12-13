# TYPEDEF and SAME AS

An item with `TYPE name`, `USAGE name` or `SAME AS name` gets copies of all that
is in the other item. `typed` and `copy` in
[build.rs](../crates/cobaltite-semantics/src/build.rs) make them, so everything after
that (names, layouts, types, use of data) sees ordinary items.

## Rules

Measured with cobc 3.2 (`-std=default`). Other compilers have not been tried.

- A type has to be described before it is used. It is found in the same program,
  or in a program around it if it is `GLOBAL`.
- The type itself can be named in statements, but not what is in it: `A` of a type
  `S` stands for the copy. With one item of the type `A` is enough, with two it is
  ambiguous and needs `A OF X`. `A OF S` is never defined.
- Condition names, indexes and `REDEFINES` in the type are copied too. So is level
  66, although cobc refuses it in a type.
- The item inherits `PICTURE`, `USAGE`, `SIGN`, `SYNCHRONIZED`, `JUSTIFIED`, `VALUE`
  and `EXTERNAL` from the type.
- `USAGE` of a group around the item does not count. `SIGN` counts if the type is
  elementary, but not for the items in a type which is a group.
- `DEPENDING ON` a name in the type works while there is one item of that type.
  With more of them cobc says that the name is ambiguous, and `cobaltite run`
  refuses the program. A name outside of the type is always fine, and so are the
  keys of a table.
- `SAME AS A OF B` is needed where `A` alone is ambiguous.
- Refused, and reported by `cobaltite check`: `PICTURE`, `USAGE`, `SIGN`,
  `SYNCHRONIZED`, `JUSTIFIED` and `BLANK WHEN ZERO` next to one of these clauses, a
  `VALUE` if the type itself has one, and entries below such an item. `OCCURS`,
  `REDEFINES`, `GLOBAL` and `EXTERNAL` are allowed, and a `VALUE` if only an item in
  the type has one. Where the rules are not those of GnuCOBOL (`types.add-to-types`
  in a rule file), these reports are uncertain.
- Not reported: cobc also refuses a level 66 or 88 right after such an item, with a
  message about a missing `PICTURE`.

## In the model

- `DataItem::type_of`: the type, or the item it is the same as.
- `DataItem::copy_of`: for what is in such an item, where it is written. Copies
  share their syntax nodes with the original, so a node does not tell which
  item is meant.
- `DataItem::value_clause`: use this instead of looking for the clause below
  `node`, as it may be that of the type.
- `Program::is_in_type`: whether an item is only part of the description of a type.
- For `OCCURS DEPENDING ON` in a type, the reference in the clause stands for the
  item in the type, not for the one in the copy.

In the desktop application, the name in the type shows the uses of all its copies,
and each copy its place in its own record (`copy_of` and `definition` in
[types.rs](../crates/cobaltite-api/src/types.rs)).

## How it was checked

- Tests: [typedef.rs](../crates/cobaltite-semantics/tests/typedef.rs).
- Programs which print the address and length of each item, for 15 types in up to
  3 places, compiled with cobc: the same offsets and lengths as `cobaltite layout`.
- The programs of GnuCOBOL's own test suite which use types: no name of a type is
  reported as undefined any more.
