# TYPEDEF and SAME AS

How `TYPEDEF`, `TYPE` and `SAME AS` give an item copies of another.

Related: [gnucobol-layout](gnucobol-layout.md) · [semantic-rules](../execution/semantic-rules.md) · [all docs](../README.md)

An item with `TYPE name`, `USAGE name` or `SAME AS name` gets copies of all that
is in the other item. `typed` and `copy` in
[build.rs](../../crates/cobaltite-semantics/src/build.rs) make them, so everything after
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

## Micro Focus

`TYPEDEF` and `USAGE` with the name of a type are as the manual of Visual COBOL 11.0 has them
(HRLHLHPDF40P, HRLHLHPDF40Q). Object COBOL 4.1, Net Express 3.0 to 4.0 and Server Express 2.0
have the same rules in English, 8.1.1.22 and 8.1.1.23 of their language reference. `SAME AS` is
not supported (GUID-68FB85DA), and the grammars do not have it for Micro Focus. The rules are
`types.micro-focus` in `MF.toml`, with `build.rs`, `layout.rs` and `resolve.rs` of
`cobaltite-semantics`.

- `TYPEDEF` is only for an item of level 01 or 77, which has a name, and cannot be given with
  `DYNAMIC LENGTH`, `EXTERNAL`, `GLOBAL`, `OCCURS` or `REDEFINES`. The older manuals also
  exclude `SYNCHRONIZED` and `VALUE` there; Visual COBOL 11.0 has `VALUE` on the item with
  `TYPEDEF`.
- Level 77 is taken although the syntax rule says level 01 only (HRLHLHPDF40P): the example of call prototypes declares the C base types as "Level 77's that map all the basic C data types to COBOL typedefs" (`sample.cpy` of HRLHLHEXAM02 and HRLHLHEXAM01), h2cpy writes level-77 typedefs, and no COBCH message ties `TYPEDEF` to a level (PM ruling, T0550; search record in [evidence](../evidence/README.md#mf-typedef-level-77); tests `micro_focus_typedef_at_level_77_hrlhlhexam02` and `typedef_at_level_77_hrlhlhexam02`). Levels 02 to 49 are refused. The type stays elementary: an item of levels 02 to 49 after it is refused, as after any level-77 item (`check.data.no-level-01`).
- `VALUE` is not for the items in a type, condition names (88) aside. The page which shows
  how to do without `SAME AS` (GUID-68FB85DA) has an example with `VALUE` in the items of a
  type, which the syntax rule of every version excludes; the syntax rule is followed here.
- An item with `USAGE` and the name of a type cannot have `BLANK WHEN ZERO`, `JUSTIFIED`,
  `PICTURE`, `SIGN`, `SYNCHRONIZED` or `VALUE`, nor an explicit `USAGE` clause at a higher
  level in the same hierarchy, nor subordinate items: none with a higher level number other
  than 78, so 66 and 88 included.
- The type has to be defined before it is used, in the same source file: in the same program
  or in any program which comes before it. A `TYPEDEF` in a call prototype (a program with
  `EXTERNAL` in its `PROGRAM-ID` paragraph) can be used in any later source line of the
  compilation group (HRLHLHPDF40P), which is the source file given to the compiler
  (HRLHLHPDF101). If there are several with that name, the item is refused.
- A call prototype can have its entries without the header of the data division or of a section, and its `ENTRY` statements without the header of the procedure division, as the example of call prototypes has it (`sample.cpy` of HRLHLHEXAM02 of the English 2.1 and of 3.0 to 11.0, HRLHLHEXAM01 of the Japanese 2.1 to 2.3 Update 2, lhexam02 of Server Express 4.0 SP2 and 5.1 WrapPack 2, and the Language Reference - Additional Topics of COBOL 3.2, 1994; `micro_focus_call_prototype_without_headers_hrlhlhexam02`; T0505). The names in `USING` and `RETURNING` of its `ENTRY` statements and of the header of its procedure division are types there, as in that example (`types_as_parameters_of_a_call_prototype_hrlhlhexam02`).
- The type itself is not a data item: it has no storage, and a statement cannot name it. What
  is in the type is named only where the type is used, and qualified there.
- An item of the type has what the type has: "an identical structure", as if all that is
  subordinate to the type had been written under the item (HRLHLHEXAM0G).
- `TYPE` with the name of a type is refused: Micro Focus has `TYPE` for a type of .NET or JVM
  in managed COBOL, and `USAGE` for a type of `TYPEDEF`. The word `USAGE` can be left out:
  `05 B STRUCT-1.`
- `OCCURS DEPENDING ON` in a type which names an item of the type: what is in the type is as if
  written under each item of it, and the type is no data item, so the name stands for the item
  in the copy while one item has the type, and is ambiguous, which is an error, when more have it
  (USAGE typedef-name-1 in HRLHLHPDF40Q; the pages of `TYPEDEF` and `USAGE` of Net Express 5.0
  and Server Express 2.2 and 4.0 say no more). This is also what cobc does.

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
[types.rs](../../crates/cobaltite-api/src/types.rs)).

## How it was checked

- Tests: [typedef.rs](../../crates/cobaltite-semantics/tests/typedef.rs).
- Programs which print the address and length of each item, for 15 types in up to
  3 places, compiled with cobc: the same offsets and lengths as `cobaltite layout`.
- The programs of GnuCOBOL's own test suite which use types: no name of a type is
  reported as undefined any more.
