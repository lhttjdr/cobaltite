# Object-oriented COBOL of Micro Focus

English · [简体中文](../../zh/dialects/compatibility/oo-micro-focus.md) · [日本語](../../ja/dialects/compatibility/oo-micro-focus.md)

Part of [Versions and what is supported](README.md). Related: [all docs](../../README.md)

For Micro Focus, native OO COBOL is executed as "OO Programming with Object COBOL" of Server
Express 2.0 (1999) and the reference of its class library describe it; the syntax is that of
HRLHLHOOXT01 to 08. The class library of Visual COBOL 3.0 to 11.0 could not be checked, as its
reference (nxrclr.chm) is not here. The tests are the `micro_focus_*` ones in
`crates/cobaltite-interp/tests/objects.rs`.

## Classes and objects

- `CLASS-CONTROL` in the `OBJECT SECTION`, which names the file of each class; a class is found by that name among the files of the run.
- `CLASS-ID` with `INHERITS FROM` and `DATA IS PROTECTED`, `PRIVATE` or `RESTRICTED`.
- A class without `INHERITS` is the root of a hierarchy of its own: its class object still has `new` of the metaclass Behavior, but its objects have no method of Base (11.3).
- The names of the classes of `CLASS-CONTROL` as values, after `USING` of `INVOKE` and in `SET`: "It creates a data item for each class named. At run-time, these data items hold an object handle to the class object" (5.1.2); not into an object reference of a class.
- `SET` into an object reference of a class takes an object of that class or of one which inherits from it (HRLHLHPDF40Q, the reference without `FACTORY`); else the run ends there.
  - A class of the class library inherits from the one under "Superclass" on its page: `CharacterArray` from `Array` (clchar00), a collection from `Collection` (clcoll00), all but a few from `Base`.
  - `CobolPicX32` is `cobolpicx` data of 32 characters (clpi3200); `PicXToObject` is an association of such a key and an object (clpixt00), `CobolComp5Association` one of a `pic x(4) comp-5` key and an object (clcmpa00).
  - A class object is an object of `Behavior` (clbeha00), whichever class it is of, and not of its own class: that takes a reference with `FACTORY` (HRLHLHPDF40Q; `SET` of a class-name, HRLHLHPDFC03).

The data of classes and objects:

- The `WORKING-STORAGE` of a class, which all its objects share (11.5.2).
- `CLASS-OBJECT` with its `OBJECT-STORAGE`, of which the class object has one copy for each class of its hierarchy (11.4.1).
- `OBJECT` with its `OBJECT-STORAGE`, one copy for each object, also of what it inherits (11.3.2).
- The files of an `OBJECT` paragraph: each object "has its own file connector unless the EXTERNAL clause is specified for the file" ("Files in OO Programs", `opclap` of Server Express 4.0 SP2), and each class object for those of `CLASS-OBJECT`. An `EXTERNAL` file is one for the whole run. A method of a subclass cannot name a file of its superclass, not yet. What differs from older versions: [the guide](../../using/other-results.md#files-of-objects).

## Initialization of a class

The `PROCEDURE DIVISION` of a class, which holds "class initialization code", in sentences before the methods (11.4.1): "it is only ever executed once during an application run", and "a class is guaranteed to be loaded and initialized by the time it receives its first message" (11.4.2).

- It is executed just before the first message to the class, to an object of it or of a class which inherits from it; those of the classes it inherits from first, as each has a copy of their data.
- When exactly a class is loaded the manual says "you can't predict", so a program whose output depends on it is not one which the manual tells the outcome of.
- Refused for a class extension, as the manual does not tell when it is executed: a class "is guaranteed to be loaded and initialized by the time it receives its first message" (opclap of Server Express 4.0 SP2), and an extension gets none.
- It uses the data of the class object as a class method does, its own and what it inherits `WITH DATA`: "You can use it for initializing class object data" (11.4.2), and that of an intrinsic class "must set a default size in bytes ... in data item STORAGEREQUIREMENTS", which Intrinsic declares (18.3.1, opfwin). This holds for both formats of the class body (17.4). An item of the class goes before one of the class object with the same name: the class object "is nested inside" the class (11.4), and a name "is to the item which that source element describes" ("Scope of Names", HRLHLHCLANU007; [search record](../../evidence/README.md#mf-class-initialization-names)).
- `SELF` in it is the class object, as the class library of Personal COBOL 1.1 (1996) uses it: `invoke self "reset"` in comp5.cbl, and exptnmgr.cbl.
- It sets the data of its own class object only. A class which inherits from it has a copy of its own, "whether or not it inherits with data" (11.4.1), which keeps its `VALUE` until its own class sets it, as picx32.cbl does after picx.cbl.
- In a class body without `CLASS-OBJECT` only it can use the `LOCAL-STORAGE SECTION` of the class: that "may be referenced only from the statements in the Procedure Division of this class, not from any methods" (17.4, format 2, HRLHLHOOXT04). With `CLASS-OBJECT`, instance methods and class methods can use it too, and it remains "in" its "last used state between method invocations" (format 1).
- Not so yet for a class without a `CLASS-OBJECT` paragraph, class data or class methods, and one with a `REPORT`, `SCREEN` or `COMMUNICATION SECTION`, whose names only the class itself can use: there it has neither `SELF` nor the data of the class object, which are refused.
- It uses the File Section of the class (17.4), with `SORT`, `MERGE` and `LINAGE-COUNTER`, and its `EXTERNAL` items.
- Tests: `micro_focus_class_initialization_sets_class_data_11_4_2`, `class_initialization_uses_the_files_of_the_class_17_4`, and `oo-initialize-data-mf`, which compiled programs and Java run too. What differs from older versions: [the guide](../../using/class-initialization.md).

## WITH DATA

`WITH DATA` after `INHERITS` and after `EXTEND`, by which a class uses the data of the class it inherits from or extends by name.

- "the WITH DATA clause causes the Checker to look for two files: a.cls and a.ins", copyfiles of the definitions of the class object data and the instance data, which it "inserts ... at the start of the Object-Storage Sections".
- A class with `DATA IS PROTECTED` (or `RESTRICTED`) makes them, starting "with all the definitions for inherited data" (11.3.2.1 of "OO Programming with Object COBOL" of Server Express 2.0), "generated by the Compiler from the Object-Storage Sections", the class being compiled first (15.2.1).
- Its data is then that of the class it inherits from: "the data item that gets updated is instanceItemA held in instance object B1's storage" (11.3.2.2).
- The definitions are copied as they are written, `VALUE` and `REDEFINES` too, from the source of that class, which comes before in the run. What text the files hold, no manual tells (lrooxt of Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0, and HRLHLHOOXT02 of Visual COBOL 11.0 have only the rules; OOCTRL L of HRCDRHCDIR4U adds comments on folders to them), and the layout and the values are all of them that a run can see.
- Level-78 constants come along with them. A constant of the Object-Storage Section of the class object is used, after it, also by the class methods, the instance data and the instance methods, as "a constant-name may be used wherever a literal appears in a format" (GUID-286A88B5 of Visual COBOL 11.0) and "your COBOL system replaces each reference to a constant-name by its value" (8.1.1 of lrpdf4 of Object COBOL 4.1): it is no data, which "may only be accessed in class methods" (17.9.1 of lrooxt of Object COBOL 4.1). So does the class library of Personal COBOL 1.1 (1996) does: `maxNumberBytes` and `objectReferenceSize` of `base.cbl`, used in the classes which inherit from it WITH DATA. One whose value is a hexadecimal numeric literal, as `H"0FFFFFFF"`, counts as that number in a `PICTURE` and in `OCCURS` (HRLHLHCLANU014F002). A constant-name is also the `VALUE` of an item, as `VALUE objectReferenceSize` of `bag.cbl`.
- Base of the class library needs no source in the run, which has Base of its own: a class which inherits `WITH DATA` from it, directly or through classes which do, gets its two constants, `maxNumberBytes` (`H"0FFFFFFF"`) and `objectReferenceSize` (4). They are all the data of Base: `base.cbl` of Personal COBOL 1.1 has nothing else in either Object-Storage Section, and the class library reference of Server Express 4.0 SP2 names no data of Base. `dependnt.cbl`, `callback.cbl` and `exptnmgr.cbl` of that library inherit so (test `micro_focus_with_data_of_base_pcw`).

`check`, `lint`, `layout`, `uses` and `flow` look for the other class in the sources given, in any order, and then, with `--project`, in the whole project, as the Checker takes the data from files which an earlier compilation made (15.2.1). `analyze`, `export`, `find`, the language server and the desktop application look for it in the whole project, as it is on disk.

- What is wrong in the copied entries is told of the source of the other class only.
- A class which is in none of them is told once, at `CLASS-ID`: `check.objects.inherited-data`, a warning. Names which are not defined in the inheriting class are then not told, as its data may have them.
- The same warning says that several of the sources given, or several of the project, have the class; that its source could not be read or parsed; that it is in the same source; or that it gets data back from the class.
- Data which cannot be inherited, as private data (HRLHLHOOXT02), is an error with the same ID.
- `run`, `compile` and `java` need the source of the other class before that of the class.

Refused as the manuals say:

- a class whose data is private, by `DATA IS PRIVATE` or by having no `DATA` phrase (HRLHLHOOXT02);
- a class which comes after the one which inherits from it;
- data in the Object-Storage Section of a class extension (17.3);
- a `FILE SECTION` in the `OBJECT` or `CLASS-OBJECT` paragraph of a class extension (17.3);
- in `run` and compiled programs, not yet: `WITH DATA` where one of the two classes has a file in the paragraph whose data are inherited, unless the file is `EXTERNAL`; describe it in the body of the class. Java refuses such data by the type of its items;
- the WORKING-STORAGE of an object with OOCTRL(+W), as only the Object-Storage Section is written to the files.

ISO2002, under which "OBJECT-STORAGE is not written to .cls/.ins" (HRCDRHCDIR3V), is itself refused.

## Class extensions

Class extensions, `CLASS-ID. extension-name-1 EXTEND class-name-1` (17.3 of lrooxt of Object COBOL 4.1 and Server Express 2.0, HRLHLHOOXT03), are executed:

- "a COBOL call statement to extension-name-1", by the name of its file in `CLASS-CONTROL`, registers its methods, which then belong to class-name-1 and so to all classes which inherit from it, "existing and new"; `SUPER` in them is that of class-name-1.
- A method of an extension which no `CALL` registered ends the run when it is invoked, as the manual says the `CALL` "must be executed before".
- Its own WORKING-STORAGE, as "the only other sections that may be specified in the Data Division of a Class Extension are the Working-Storage Section and the Linkage Section" beside an empty Object-Storage Section (17.3).
- With OOCTRL(-W) that of its CLASS-OBJECT and OBJECT paragraphs, as it "cannot declare new class or instance data of its own, although it can declare its own working storage" (opmfdi of Server Express 4.0 SP2): one copy of each, which its methods reach (test `micro_focus_class_extensions`, and `oo-extension-data-mf` compiled and in Java).
- With +W that of a paragraph would be its Object-Storage Section, which is empty, so it is an error.

Refused:

- `CALL` of it with `USING` or `RETURNING`;
- messages to the extension itself;
- a method which a class has more than once with its extensions, as the manual does not tell which one is executed (checked: 17.3 of lrooxt of Object COBOL 4.1, opmfdi of Server Express 4.0 SP2, HRLHLHOOXT03 of Visual COBOL 11.0, and the web: an extension "adds methods", with the effect "as if you had changed and recompiled class A", and no page tells what a class with two methods of one name does).

## OOCTRL

The options of OOCTRL (HRCDRHCDIR4U of Visual COBOL 8.0 and 11.0):

- +F, by which the names of methods have no case, -G, the defaults which all pages give; A, L and Q change nothing here.
- +P makes the types of parameters known to the run-time system for COM, which changes nothing here, but "the number of parameters in any method called or declared is limited to 31, plus an optional return value" (optrbl of Server Express 4.0 SP2), so a method declared or invoked with more is refused (test `micro_focus_parameter_types`).
- W is kept:
  - with +W the WORKING-STORAGE of an object or class object is its object storage, one copy for each ("the Working-Storage Section is treated as the Object-Storage Section", lrooxt of Server Express 2.0, HRLHLHOOXT01), and with -W that of a method keeps its values between calls (HRLHLHOOXT07);
  - with -W that of an object or class object is read "as a Working-Storage Section", whose "scope ... is restricted to the factory (class object) or instance object in which the section appears", beside its Object-Storage Section (opmfdi of Server Express 4.0 SP2): one copy, which all its objects share (tests `micro_focus_working_storage_of_objects`, and `oo-shared-data-mf` compiled and in Java).

Which one is the default, the manuals do not agree:

- +W on the page of the directive of Visual COBOL and in the OO book of Server Express 4.0 SP2 ("The default is OOCTRL(+F-G-P+Q+W)", optrbl);
- -W in the reference of native OO COBOL of Visual COBOL (HRLHLHOOXT01), in lrooxt of Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0 and Server Express 2.0, and in the directives of Server Express 1.0, 2.0 and 2.2 (cyadir).

So:

- Up to level 11 (Object COBOL 4.1, Net Express 3.0 and 3.1, Server Express 1.0 to 2.2) every page gives -W, so it is the default there (MF:LEVEL-11 and MF:SX-2.0 in `micro_focus_working_storage_of_objects`).
- From level 12 on the pages of one version disagree (optrbl and cyadir of Server Express 4.0 SP2, HRCDRHCDIR4U and HRLHLHOOXT01 of Visual COBOL 8.0 and 11.0), so there the WORKING-STORAGE of an object or class object needs OOCTRL(+W) or (-W).
- That of a method keeps its values with -W (HRLHLHOOXT07), and with +W it is "Working-Storage to mean Local-Storage in methods" (cyadir of Server Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2; those of Visual COBOL do not tell of it), so each call starts from its VALUEs (`oo-local-data-mf` compiled and in Java); from level 12 on, without OOCTRL W it is refused.
- With +W "a Local-Storage Section or Object-Storage Section, respectively, must not be specified" (cyadir of Server Express 2.0; HRCDRHCDIR4U the same), so an OBJECT-STORAGE SECTION beside it is an error.
- Data of a method without the header of its section is its local storage, as if `LOCAL-STORAGE SECTION` came first, also without OOCTRL (`micro_focus_method_data_without_section_header_opmeth`):
  - "A method can also have data of its own; you can declare the following types of storage section in a method: Local storage .. Linkage" (opmeth of Server Express 4.0 SP2);
  - the method "add" of opclap (Server Express 4.0 SP2) and setValue of chararry.cbl (class library of Personal COBOL 1.1, 1996) have entries right after `METHOD-ID`, before the `LINKAGE SECTION`;
  - in managed COBOL they are the local-data-item of method-specification (GUID-2D5E9319, page GUID-09EFFEEC, from 2.1, whose example has them).

Refused:

- OOCTRL(-F), which leaves the names of the methods which a program invokes in their case, "for Java", whose method names "are case-sensitive", while no page tells of the case of those of COBOL (an INVOKE "must contain the method-name contained in the METHOD-ID paragraph", lrooxt of Object COBOL 4.1). It is the point `UDI063` of [behaviour no manual settles](../../unspecified-behaviour.md).
- OOCTRL(+G), class data global to instances, which every page from Object COBOL 4.1 on calls "not recommended" and tells no more of, not how names are found nor which copy an object of a subclass reaches (checked: lrooxt of Object COBOL 4.1, cyadir of Server Express 2.0, optrbl of 4.0 SP2, lhooxt01 of Net Express 5.0, HRCDRHCDIR4U and HRLHLHOOXT01 of Visual COBOL 11.0). It is the point `UDI064`.
- The WORKING-STORAGE of an object or class object without OOCTRL(+W) or (-W) from level 12 on, as the pages of one version disagree, and so that of a method too.

## Methods and INVOKE

- `METHOD-ID` with the name as a literal or a word; `USING`, also `BY VALUE`, and `RETURNING`, which are as for a program which is called (11.6.1, 13.1.13 of lrpdf9); `LOCAL-STORAGE`, `EXIT METHOD`.
- `METHOD-ID` with `PUBLIC`, `PRIVATE`, `PROTECTED`, `INTERNAL`, `FINAL`, `OVERRIDE` and `SYNC`, and with `STATIC` in the `CLASS-OBJECT` paragraph (HRLHLHPDFX06).
- `C::N`, `TYPE C::N` and `N OF C` in the methods of the class `C`, also with subscripts: its item `N` with `STATIC`, or its constant of level 78 (HRLHLHCLANU911, GUID-CF8F85BD, GUID-AD6B1202); `SELF::N` and `SELF::"N"`: the item of the object (GUID-C5989ABA). Refused, as no page has them: `C::"N"`, and a reference modifier or a condition-name after `C::` or `SELF::`. An item of another class, `D::N`, not yet: refused. Refused too: an item of the `CLASS-OBJECT` or `OBJECT` paragraph by the name of the class.
  - They change nothing in a correct program: they tell who may invoke or override the method, and a method is found by its name from the class of the object on, with `OVERRIDE` or without.
  - `SYNC`, "equivalent to wrapping the whole method in a SYNC statement", keeps other threads out, and a program has only one: `START` of a thread (HRLHLHPDFC05) and ThreadedCallback (clmclb02) are refused (test `micro_focus_starts_no_threads_hrlhlhpdfc05`), and so are the other statements and the library routines of threads ([which](execution.md#pointers)). The `SYNC` statement itself is refused.
  - Not checked: that a program keeps to them, such as an `INVOKE` of a `PRIVATE` method from another class, or an `OVERRIDE` without such a method in a superclass.
  - Test `micro_focus_method_modifiers_which_change_nothing_hrlhlhpdfx06`, and `oo-method-modifiers-mf` compiled and in Java.
- `ABSTRACT` in `METHOD-ID` (HRLHLHPDFX06), with an empty `PROCEDURE DIVISION` or none.
  - Refused before anything runs: a class without `ABSTRACT` which has such a method, or inherits one that no class between overrides, as it "must be overridden in every derived class that is not itself ABSTRACT"; and `ABSTRACT` in the `CLASS-OBJECT` paragraph or in a class extension. A class extension does not count as overriding. `check` does not report it, and a superclass which is not among the sources is not checked.
  - Tests `micro_focus_abstract_methods_and_properties_hrlhlhpdfx06`, `micro_focus_abstract_methods_refused_hrlhlhpdfx06`, and `oo-method-abstract-mf` compiled and in Java.
- `GET PROPERTY` and `SET PROPERTY` in `METHOD-ID` (HRLHLHPDFX06): the name of the method is `GET` or `SET` and that of the property in upper case, by which the program invokes it.
  - Refused before anything runs: `GET PROPERTY` with `USING` or without `RETURNING`; `SET PROPERTY` without exactly one parameter, or with `RETURNING`; `AS` with a literal.
  - Test `micro_focus_property_methods_refused_hrlhlhpdfx06`, and `oo-method-abstract-mf` compiled and in Java.
- `PROPERTY-VALUE` after `GETTER` and `SETTER` of a property (GUID-DC9A6B61) or an indexer (GUID-3148BD21) is the value given or got; `check` and `lint` know it there only, as only managed COBOL reserves the word (HRLHLHARES01U005). `run`, `compile` and `java` refuse `PROPERTY-ID` and `INDEXER-ID` themselves.
- Parameters and returned items which a header describes itself, `USING BY VALUE i AS BINARY-LONG`, `RETURNING r AS …` or in parentheses after the name (HRLHLHDPF602, HRLHLHPDFX06): `check`, `lint`, `uses` and the graph know them in the method, property, indexer, iterator or operator. `run`, `compile` and `java` refuse them, as only managed COBOL has them: describe the item in the `LINKAGE SECTION`. A class with `OPERATOR-ID` (HRLHLHPDFX11) is refused by the three too ([what to do](../../using/methods.md#operator-id)).
- A method with the name of a `PRIVATE` one of a superclass is refused by default ([UDT058](../../unspecified-behaviour.md#registered-points)): no page tells which of the two `INVOKE SELF` executes in the superclass ([evidence](../../evidence/micro-focus.md#mf-oo-private-same-name)).
  - `UDT058=unguaranteed` executes that of the class of the object, with a warning.
  - Test `micro_focus_private_method_of_the_same_name_udt058_hrlhlhpdfx06`, and `oo-method-private-mf` compiled and in Java.
- `STATIC` on an item of which each object or each call has a copy of its own is refused by default ([UDT065](../../unspecified-behaviour.md#registered-points)): no page has it there. `UDT065=unguaranteed` keeps the copies, with a warning. Tests `…static_on_items_with_copies_udt065…`, in `run`, compiled and in Java.
- `INVOKE` of a class, an object reference, `SELF`, `SELFCLASS`, `SUPER` and `NIL`, with the name of the method as a literal or in an item.
- `USING` `BY REFERENCE`, `BY CONTENT` and `BY VALUE`, with `SELF`, `SELFCLASS`, `NIL` and the names of classes as arguments too; `RETURNING` and `GIVING`.
- For Micro Focus, unlike ISO2002, `BY CONTENT`, `BY VALUE` and the name in an item are for any object reference (13.1.13 of lrpdf9, HRLHLHPDF90D).
- The arguments are the items as the `INVOKE` is executed (HRLHLHPDF90D): an item of the `OBJECT-STORAGE` of SELF passed to a method of another object, also one of the same class, is that of SELF, which `BY REFERENCE` changes (test `micro_focus_object_storage_passed_to_another_object`, and `oo-object-storage-arguments-mf` compiled and in Java).
- A method is found by its name, in any case, as OOCTRL(+F) folds names, in the class and those it inherits from, then for a class object in Behavior, then in Base.

If none has it, Base sends "doesNotUnderstand" back to the object (11.3.1):

- A method of that name which a class has of its own is executed if it has no parameters and no `RETURNING`, and the program goes on after the `INVOKE`; without one the run ends.
- It gets the message from "whatdidntIUnderstand" of Base, "Return the message this object did not understand. This should only be called for a user defined exception handler for the doesnotunderstand message otherwise, you may get unpredictable results" (clbase25 of Server Express 2.0 and 4.0 SP2): a CharacterArray with the message, for the innermost such method which still runs, if the object is the same; otherwise the run ends.
- +F folds the name in a literal to lower case; whether it folds that in an item, no page tells, so a message with upper case letters is refused (test `micro_focus_what_was_not_understood`, and `oo-not-understood-mf` compiled and in Java).

Refused:

- The phrases of `METHOD-ID` which change what the method does or how it is found (HRLHLHPDFX06), before anything runs, by `run`, compiling and Java; what to write instead: [the user guide](../../using/methods.md).
  - `STATIC` in the `OBJECT` paragraph, "accessed through the class rather than an instance of the class".
  - `EXTENSION`, which adds the method to the class of its first parameter.
  - `REDEFINE`, with which the class in the description of the object reference tells the method.
  - `ASYNC`, `ASYNC-VALUE` and `ASYNC-VOID` of .NET (L~sgAzfTLui2B4yRxcgBDA of Visual COBOL 12.0).
- `SELFCLASS` in a class method, which is the metaclass Behavior.
- A "doesNotUnderstand" of a class's own with parameters or `RETURNING`, or for an `INVOKE` with `RETURNING`, as the manual does not tell what it gets (the message it gets from "whatdidntIUnderstand", clbase25); and a message which an object of a class without Base has no method for.
- `ON EXCEPTION` of `INVOKE`: it is in none of the formats of Micro Focus which were checked, the images of Server Express 2.0 (lrooxt14) and of Enterprise Developer and Visual COBOL 3.0 to 11.0 (lrpdf922, HRLHLHPDF922), and the text of INVOKE in all of these, in Object COBOL 4.1 (lrooxt) and in Net Express 3.0, 3.1 and 4.0 (lrpdf9, lrooxt) tells of no exception or overflow; search record in [evidence.md](../../evidence/micro-focus.md#mf-oo-invoke-on-exception).

The `INVOKED` phrase of a `PROCEDURE DIVISION` header belongs to a method of an external class; `check`, `run` and `cobaltite java` refuse it anywhere else. HRLHLHOOXT08 (Method Interface Definition): "A method interface definition must be nested within an external class", and the phrase is in its header.

- In a method of a class with `IS EXTERNAL`, each verb-signature needs exactly one of `<OBJECT>`, `<SELF>` and `<THIS>`; otherwise it is an error (`check.objects.invoked`).
- In an ordinary program, a prototype with `IS PROTOTYPE` or a method of a class without `IS EXTERNAL` it is an error at every level of `--unspecified` (`check.objects.invoked-place`). `run` and `cobaltite java` refuse the source before anything runs (tests `invoked_outside_a_method_of_an_external_class_*`, `invoked_in_an_ordinary_program_is_an_error_for_check_run_and_java_hrlhlhooxt08`).
- In a call prototype (`PROGRAM-ID. ... IS EXTERNAL`) it is the point `UCA017` ([unspecified behaviour](../../unspecified-behaviour.md#registered-points)).

## NIL and null object references

- `NIL`, "an object reference referencing a nil object", which the Checker inserts into each program (11.7): it is null, as "An object handle with value x"0000" always refers to the NilObject" (14.2.1).
- It is no reserved word in Visual COBOL (HRLHLHARES01U005), so an item of that name is used instead.
- Object references are `NULL` at first, also where the other data is spaces: "A data item of class object is initialized to null" (lrpdf4, HRLHLHPDF40R).
- `INITIALIZE` sets them as pointers (HRLHLHPDF90B): to `NULL` with INITPTR, which is the default from `LANGLEVEL"15"` on, to identifier-2 of `REPLACING OBJECT-REFERENCE`, and FASTINIT copies them.

Messages to a null object reference, and so to `NIL`, go to the NilObject, "the object invoked whenever you try to invoke an object with a null object reference" (clnill00, 10.6.1):

- its `equal`, "Return true if anObject is equal to NULL", as 1 or 0 (clnill06);
- `shallowCopy`, `copy`, `deepCopy` and `finalize` ("Cannot finalize this class. Return Null"), which give back `NULL` (clnill0a, clnill03, clnill04, clnill07);
- `asParameter`, "Return NULL" in PIC 9(9) COMP-5, which is 0 (clnill01);
- `getAddress`, `NULL` in a POINTER (clnill08);
- `display`, which displays "nil" without ending the line, as `display` of Base (clnill05);
- `new`, which raises an exception "as there can be no instances of NULL" (clnill09).

The pages of all but `equal` and `shallowCopy` are in the copy of the class library reference of Server Express 4.0 SP2 of Rocket Software (amc.rocketsoftware.co.jp/manuals/SE40SP2), not in those of Server Express 2.0 on the Wayback Machine. For a name which it does not have, the run ends with "doesNotUnderstand" (10.6.1).

Refused, of the NilObject (clnill02):

- `storingObjects`, whose page (clnill0b) does not tell what it gives back for the NilObject: it has the words of those of intrinsic and Association, "whether this static structure contains objects or not" (clintr0p, classn0t), and the NilObject is no such structure. Server Express 2.0 has the same page; search record in [evidence.md](../../evidence/micro-focus.md#mf-oo-nilobject-storingobjects).
- The methods of Base and Behavior, of which the reference does not tell what the NilObject does with them.

## The instance-of condition

`object-identifier-1 IS [NOT] INSTANCE OF [FACTORY OF] class-name-1 [ONLY]` is executed as HRLHLHPDF60M tells it, for objects of classes written in COBOL and of the class library; what the page does not tell is refused (test `micro_focus_instance_of_hrlhlhpdf60m`).

- True for an instance of the class or of a subclass (general rule 1); with `ONLY` not of a subclass (rule 3).
- With `FACTORY`, true for the class object of the class (rules 2 and 4).
- The subject is an object reference (syntax rule 1), also `SELF` or `NIL`; the class one of `CLASS-CONTROL` (syntax rule 2), named by its file at run time.
- A null reference and `NIL` refer to the NilObject (10.6.1), of the class "nil", which inherits from Base (nil.cbl of Personal COBOL for Windows 1.1): an instance of "nil" and of Base, of no other class.

Refused where it is evaluated:

- the class object of a subclass with `FACTORY` and without `ONLY`: rule 2 tells only of the factory of the class itself, while rule 4 adds "and not one of its subclasses";
- a class object tested without `FACTORY`, against any class: its metaclass is Behavior, which inherits from Base, and the page tells only of instances there;
- data of an intrinsic class or an Association with `ONLY`, and the class object of one with `FACTORY`, if it is of the class asked for or inherits from it: it can be of a clone, and no page tells whether a clone is the class itself. CobolPicX32, PicXToObject and CobolComp5Association are such clones (clpi3200, clpixt00, clcmpa00), known by their templates;
- a class extension as class-name-1, which adds methods to a class and has no objects of its own.

Refused before the program runs: below level 12 of Micro Focus, as the condition came with Net Express 4.0 and Server Express 4.0 (lhpdf60m of Server Express 4.0 SP1; not in the Language Reference of Net Express 3.1 or Server Express 2.2 SP1); an interface (interface-name-1), as interfaces are not executed; the instance-of-expression of managed COBOL, with any expression as its subject or a type which is not the name of a class (GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16); a subject which is not an object reference. Java and compiled programs refuse the condition, with its page.

## Methods of Base and Behavior

Of the class library:

- `new` of Behavior; `initializeClass` of Behavior, an "Empty initialization method for classes" (clbeha0c);
- `isClass`;
- `finalize`, which destroys the object and gives back `NULL`, so a method invoked on it later ends the run; it closes the open files of the object, as ISO/IEC FCD 1989:2001, 9.1.4, has it, but not an `EXTERNAL` one ([evidence](../../evidence/README.md#mf-finalize-open-file));
- `class`, the class object;
- `copy` and `basicCopy`, a shallow copy; refused for an object with an open file, as no page tells whether the copy has it open too (`UOO134`);
- `equal`, whether it is the same object, as 1 or 0 (17.2.1);
- `hash`, "the object reference to the object" (17.3), here a number of Cobaltite's own.

Of Base for an object, with the name of its class in lower case, as "checkaccount" for CheckAccount (17.4.1):

- `className`, that name in a CharacterArray (clbase06);
- `description`, "an instance of the class checkaccount" in a CharacterArray (clbase0j, 17.4.1);
- `display`, which displays that description (clbase0m).

In a source read in Shift_JIS, EUC-JP or another encoding, the class library gives these names in that encoding, as the program has all its names, not as their UTF-8: `口座α` for the file "口座Α" is X'8CFB8DC083BF' in Shift_JIS and X'B8FDBAC2A6C1' in EUC-JP.

- The same holds for `Name` of Behavior (clbeha0i), `displayRecursion`, the description of a class object, what the system exception handler displays, and the message which `whatdidntIUnderstand` gives (clbase25).
- A name in lower case with a character which the encoding does not have, or has more than one code for, is refused, as which bytes the program gets is not known: `å`, the file "Å" (the angstrom sign U+212B) in lower case, in Shift_JIS and EUC-JP.
- A user-defined character (gaiji) of Shift_JIS, X'F040' to X'F9FC', which is read as U+E000 to U+E757, goes back to its one code (the mapping of CP932), here as in every place where characters of the source are made bytes again (`encode_with` of cobaltite-core).
- `whatdidntIUnderstand` checks the message for upper case letters on its characters, so `飛ぶα` is given back (clbase25).
- Tests: `run_time_names_class_names_in_the_encoding_of_the_source_clbase06`, `class-names-shift-jis-mf` and `class-names-euc-jp-mf` compiled, and `class_names_in_the_encoding_of_the_source_clbase06` in Java.

`respondsTo` of Behavior (clbeha0m): whether the class object has a method of the name in a CharacterArray, of its class, one it inherits from, Behavior or Base, in any case and without spaces at its end, as for `INVOKE`; 1 or 0. The page says "Return true if this class responds to the message lnkMessage" (clbeha0m of Server Express 2.0 and 4.0 SP2), while the source of Behavior in Personal COBOL for Windows 1.1 sends `implements` to the class and each class it inherits from, which asks about the methods of their instances. As the two disagree, the page is followed, so a method only of the instances gives 0 (test `micro_focus_character_array`).

Other methods of Base and Behavior, as their pages tell:

- `basicnew`, "Return an instance of the receiver", as `new` (clbeha05), and `Name`, "Return the name of this class", in a CharacterArray as `className` (clbeha0i), whose pages are in the copy of Server Express 4.0 SP2.
- The predicates `isBitmap`, `isColor`, `isDesktop`, `isIcon`, `isMenu`, `isMenubar`, `isMenuParent`, `isPopUp`, `isPrinter`, `isProcessItem`, `isSequenced`, `isSubMenu`, `isWindow` and `isDBCSCharacterArray` ("Answer true if the receiver is a bitmap, else answer false", clbase0z, and the like) give 0 for an object of a class written in COBOL and for its class object.
- `isComp5` and `isCompX` "Return 0" (clbase12, clbase13).
- `isMetaClass` gives 0 of Base and 1 of Behavior (clbase1b, clbeha0e).
- `doIdleProcessing` does nothing and gives 1 (clbase0p).
- `prepareToBeSaved`, `readyForApplicationStart` and `initializeClassExtension` do nothing (clbase1o, clbase1p, clbeha0l).
- `species` is `class` (clbase22).
- `baseClass` is the class itself, which is no clone (clbeha04).
- `superclass` is the class object of the class it inherits from, and is refused for one which inherits from Base (clbeha0o).
- `isTypeOf`, `isSubclass` and `isimmediatesubclass` take the class object of a class written in COBOL (clbase1j, clbeha0f, clbeha0n).

Tests: `micro_focus_other_methods_of_base_and_behavior`, and `oo-base-methods-mf` compiled and in Java.

Where those pages fall short, the class library source of Personal COBOL for Windows 1.1 ("Copyright (c) Micro Focus Ltd 1991, 1996") settles these:

- `size` and `sizeInBytes` give 4, its `objectReferenceSize`, in PIC 9(9) COMP-5 (clbase20, clbase21);
- `containsCharacters` and `containsDBCSCharacters` give 0 (clbase0c, clbase08);
- `description` and `display` of a class object are "the class " and the name, from `Description` of Behavior;
- `displayRecursion` displays "...recursive reference to ", the description and "...", without ending the line (clbase0n);
- `implements` gives 1 if the class itself has an instance method of the name, in any case, not one it inherits (clbeha0b);
- `malloc` gives the address of new memory of the size, of one byte for 0 (clbase1m), whose contents CBL_ALLOC_MEM does not initialize (prcblr) and a program cannot count on, and raises the exception 89 if there is none; `dealloc` frees it (clbase0f);
- `CompatibilityError` raises the exception 10 and gives back what the exception handler gives back (clbase09).

Tests: `micro_focus_methods_of_base_from_its_source`, and `oo-base-source-mf` compiled and in Java.

The other methods of Base and Behavior are refused:

- `className` for a class object, as Base gives the name of the class of the receiver (the source of Base in Personal COBOL for Windows 1.1), which for a class object no page tells;
- `className`, `description`, `display` and `displayRecursion` for an object of a class whose CLASS-ID in lower case is not the file which CLASS-CONTROL gives it, as the manual does not tell which of the two names the class at run time (11.2);
- `implements` of a class which a registered class extension extends, as the source of Behavior looks in the method dictionary of the class and no page tells whether that has the methods of its class extensions;
- `dealloc` of an address which `malloc` did not give, as "This memory must have been allocated using malloc method" (clbase0f);
- those of events (`dispatchEvent`, `doEvent`, `setEvent`, `translateEvent`, `translateEventToSignal`), of the classes of the GUI class library;
- each of the others with the page which does not tell enough, which its error names:
  - the spies (`addSpy`, `addSpyCallback`, `removeSpy`, `removeSpyCallback`: clbase01, clbase02, clbase1s, clbase1t);
  - `getSignalHandlers` (clbase0v), `disconnectSignal` (clbase0k), `removeSignalDependant` (clbase1v), `duplicatesNotOK` (clbase0r);
  - `copyContents` (clbase0e), `deepCopy`, `deepfinalize`, `deepfinalizeWithDepth` and `reallydeepfinalize` (clbase0g, clbase0h, clbase0q, clbase1q);
  - `getTraceLevel` and `setTraceLevel` (clbase0w, clbase1z);
  - `isDBCSEnvironment` without the rule `run.dbcs-environment` (clbase14; the source of Base asks CBL_GET_OS_INFO, see DBCSCharacterArray below);
  - `registerBaseMessageFile` (clbase1u);
  - `allClasses`, `allInstances`, `allmethods` and `immediatesubclasses` (clbeha01, clbeha02, clbeha03, clbeha0g);
  - `getFileName` (clbeha08), `GetNumberOfObjects` (clbeha09), `handlefromfilename` and `handlefromfilenameAndClassName` (clbeha0a, clbeha0h), and `newIndexedInstance` (clbeha0k).

## The component framework

The component framework, "an alternative mechanism for objects to communicate" (chapter 21 of "OO Programming with Object COBOL", opfwcm), is executed:

- `makeComponent` makes an object a component (clbase1l);
- `defineOutSignal` defines a signal which it sends, `defineInSocket` (clbase0i; `declareSocket` in the chapter) an input socket, and `defineInSignal` maps a signal of a socket to a method;
- `connect` with the input component and the socket (21.2.3), or with the output component too (clbase0a), and `connectTo` (clbase0b) connect them;
- `signal` with the name and, if it has one, an object invokes the methods of the sockets which recognize the signal "in the order that the components were connected together", passing the object, and a socket which does not recognize it ignores it (21.2.4);
- `isOutputSignal` and `isInputSignal` give 1 or 0 (clbase1d, clbase17), and after `duplicatesOK` a signal defined again is ignored (clbase0s);
- the names are null-terminated, "up to 32 characters long" (21.2.1, 21.2.2), read in the encoding of the source, strictly, as the names of methods; a name is the same bytes.

`defineOutSignal`, `defineInSignal`, `declareSocket` and `signal` are not on the page of Base (clbase00), but the chapter and the pages of `connect` send them to components. The class library source of Personal COBOL for Windows 1.1 (1996), which was checked too, has no component framework yet.

Refused, as no page tells what happens then:

- a name defined again (a signal without `duplicatesOK`, a socket, the method of a signal on a socket);
- a signal which the component did not define;
- a component connected twice to one socket;
- a method without a parameter for a signal with an object or the other way round, or with RETURNING;
- a component which `finalize` destroyed;
- a name in other bytes of the same characters as one before, such as X'FA5C' after X'ED40' (both U+7E8A in Shift_JIS), as the pages tell only that the names are null-terminated (21.2), not whether such two are one; and bytes which are no character of the encoding.

Tests: `micro_focus_components`, `run_time_names_component_signals_in_japanese_clbase0a` (Shift_JIS and EUC-JP, also in Java), and `oo-components-mf` compiled and in Java.

## Delegates

`setDelegate` of Base, "Specify an object (aDelegate) that acts as the delegate for this object if the message is not understood" (clbase1x), and `removeDelegate`, "Remove any delegate for this object" (clbase1r), are executed:

- a message which neither the classes of the object nor Behavior and Base have goes to the delegate with the parameters and `RETURNING` of the `INVOKE`, as DelegateManager, "used internally by the class library", determines "whether a message should be forwarded on (delegated to) another object, when the original receiver has not understood the message" (cldelg00);
- the delegate is an object written in COBOL, whose own "doesNotUnderstand" may then get the message, or of the class library.

Refused, as no page tells:

- `setDelegate` with null;
- a delegate of an object whose class has a "doesNotUnderstand" of its own;
- a message to `SUPER`;
- delegates which lead back to the object;
- `copy` of an object which has a delegate.

## becomes

`becomes` of Base, "Change references to this object to point to lnkObject and vice versa" (clbase04): the two objects swap places, so that each reference to one refers to the other, with its data and its class. The page is the same in Server Express 2.0 and 4.0 SP2.

Refused, as the page tells no more than that and "It is not advised to send this message to a class or to send a class as a parameter":

- a class object;
- a null parameter;
- an object which has a delegate, dependents or is one, or for which the ExceptionManager registered a handler;
- `becomes` while a method of one of the objects is executing, whose SELF and data would change under it.

## Dependents

Classes written in COBOL which inherit from Dependent, `Dependent is class "dependnt"`, "an abstract class" whose superclass is Base: "To use the dependency mechanism, subclass Dependent" (cldepn00). They have the methods of Base, and those of Dependent, which the pages describe without the parameters the dependents get, as the source of Dependent of Personal COBOL for Windows 1.1 (dependnt.cbl, 1996) has them:

- `addDependent` adds the dependent once and sends it "addAssociate", a method of Dependent, so that an object which does not inherit from it stops the run (cldepn01);
- `changed` and `deleted` "Send the changed message to all the Dependents of this object" (cldepn02, cldepn04) with their own parameter, so that a dependent without a method of its own of that name sends it on to its dependents;
- `removeDependent` removes one if it is there and `removeDependencies` all (cldepn07, cldepn06);
- `finalize` "Cleans up the dependency links before finalizing this object".

A class object, as "The notification scheme only works for instances and not classes" (cldepn00), does not understand them.

When the source of Dependent is in the run, as `dependnt.cbl` itself, that is the class of the file `dependnt`, and its methods are executed instead; the same holds for Base and `base.cbl`. The interpreter, compiled programs and the Java translation do so (tests `micro_focus_dependent_of_the_run_pcw`, `oo-dependent-source-mf`, `dependent_of_the_run_pcw` of cobaltite-java). For Base and `base.cbl` this rests on the same code, but it is tested only in the interpreter, with the class library itself (`class_library_classes_run_pcw`).

Five classes of the Personal COBOL 1.1 class library run as they are, each with a driver that names the pages it rests on: delegate, recurset, text, event and dependnt (test `class_library_classes_run_pcw` of cobaltite-interp).

- It reads the sources from `reference/` or from the folder that COBALTITE_PCW names, and says "Skipped" without them, as they are not in the repository.
- All 76 sources of the library parse with `check --dialect MF:OC-4.1 --preprocess`; guibase.cbl was the last, with a method which has neither a DATA DIVISION nor a WORKING-STORAGE SECTION header (test `micro_focus_method_without_data_headers`).
- Run in the order of their inheritance (`run --dialect MF:OC-4.1 --rules MF --preprocess`), they give 48 messages, which the test `class_library_refusals_pcw` pins (`tests/pcw/library-refusals.txt`).
- Two statements with a part of an item after `RETURNING` are not among them, but end the run where they are executed: associtn.cbl, lines 405 and 412, where `"finalize"` gives back an object reference, and the part has characters.

Refused:

- `changed` and `deleted` to more than one dependent, which get it in the order of an IdentitySet, which no page tells;
- `changed` and `deleted` without their parameter, which the dependents then get as null;
- a message which comes back to an object which sent it on;
- `getDependents`, "a list of dependents" (cldepn05) of a class which no page names, which dependnt.cbl does not have;
- `copy` of an object which has dependents or is one.

Objects of the class library which inherit from Dependent have the same methods: the collections, CharacterArray and ByteArray among them (clcoll00, clarry00), and Callback and entryCallback (clentr00). A Filename, whose superclass is Base (clflnm00), is no dependent. Refused for them:

- a message whose method in the class-library source of Personal COBOL 1.1 copies the object while it has dependents or is one:
  - `copy` and `basicCopy`, base.cbl;
  - `do`, `select`, `collect`, `detect`, `reject` and the other methods which iterate over a copy, sequence.cbl, bag.cbl, valueset.cbl and dictinry.cbl;
  - the conversions such as `asArray` (clcoll03), which send `withAll`, collectn.cbl;
  - `copyWith` and `display` of an OrderedCollection or SortedCollection, dynarray.cbl;
- one which copies an argument which has them (`addAll` (clcoll02), `removeAll`, `withAll`, `addAllFirst` and `removeAllAssociations`, which send it `do` or the like, and `resetValue`, which sends it `copy`);
- `deepCopy` (clcoll0g) of a collection with such an element.

A shallow copy (clbase03) has the same lists of dependents and associates as the object, which the `finalize` of the copy empties and destroys (dependnt.cbl), which no page tells of. The pages are the same in Server Express 2.0 and 4.0 SP2, and no other manual here tells of dependents.

Tests: `micro_focus_dependent`, and `oo-dependent-library-mf` compiled and in Java.

## CharacterArray and ByteArray

CharacterArray, `CharacterArray is class "chararry"` (clchar00), and ByteArray, `ByteArray is class "bytearry"` (clbyar00), which "stores strings as objects", are executed. Both are subclasses of Array, and their pages say the same of these methods.

To make one:

- `withLengthValue` and `withByteLengthValue`, from as many bytes of an item (clchar1f, clchar1h, clbyar1e, clbyar1g);
- `withAll`, a copy of another of the class (clchar1d; clbyar1c of Server Express 1.0);
- `withValue`, from a string which ends with a null (clchar1g, clbyar1f);
- `withSpaceOrNullTerminator` (clchar1i, clbyar1h) and `fromBuffer`, to the last character which is not a space or a null (clchar0n, clbyar0m), whose pages of ByteArray are in the copy of Server Express 4.0 SP2 (amc.rocketsoftware.co.jp/manuals/SE40SP2), not in those of 2.0 and 1.0;
- `ofReferences` raises an exception (clchar15, clbyar14);
- `new` and `withLength` make one of a size whose "contents are undefined" (clchar14, clchar1e, clbyar13, clbyar1d): of it, until `setValue`, `moveValue` or `resetValue` gives it characters, only these and its size, `containsCharacters`, `finalize` and `isClass` are executed.

Of an instance:

- `display`, its characters (clchar0k);
- `getValue`, into an item at least as long (clchar0p);
- `getValueZ` and `asParameter`, with a null after them (clchar0r, clchar07);
- `getValueWithSize`, of at most its size (clchar0q);
- `setValue`, "the same number of bytes ... as the current size" (clchar19);
- `moveValue`, cut or filled with spaces to its size (clchar12);
- `resetValue`, which "also resets the size" (clchar18);
- `atPut` of a character in `PIC X` and `at` into one, which raise an exception outside 1 to the size (clchar0b, clarry01);
- `sizeInBytes` and `size` (clchar1a, clseqn11);
- `equal`, 1 or 0 (clchar0l), and `equalsIgnoreCase` (clchar0m), of ASCII letters;
- `containsCharacters` (clchar0h);
- `asCOMP5` of digits only (clchar02);
- `indexOfSubCollection` from a position in it (clchar13);
- new ones by `concat` with another of the class or an instance of cobolpicx (clchar0f), `concatZ` (clchar0g), `copyFromTo` within it (clchar0i), `asLowercase` and `asUppercase` of ASCII (clchar06, clchar0a), `asInternalFilename`, without quotes or apostrophes at both ends (clchar05), `trimBlanks` (clchar1c), `reverse` (clseqn0x), `asCharacterArray` and `asByteArray` (clchar01, clbyar01);
- an Array by `asArrayOfSubStrings`, split at characters up to x"20" (clchar1b), and an OrderedCollection by `asSeparateLines`, split at x"0A" (clchar09);
- `asPicX`, an instance of a clone of cobolpicx for its length (clchar08), and `asCOMP5Object`, what `asCOMP5` gives in an instance of COBOLComp5 (clchar03);
- `asHEX` of one to eight hexadecimal digits, in PIC 9(9) COMP-5 (clchar04, clbyar04);
- `copy` of a CharacterArray, a new one with its characters, as chararry.cbl invokes `basicCopy` of Base (clbase0d, clbase03), and that `basicCopy`;
- `finalize` and `isClass` of Base.

Where the pages are silent, chararry.cbl of Personal COBOL for Windows 1.1 (1996), the source of CharacterArray, tells it:

- `compareTo` (-1, 0 or 1), `lessThan`, `greaterThan`, `lessThanOrEqual`, `greaterThanOrEqual`, `GreaterThanbyLengthValue` and `lessThanbyLengthValue` (clchar0e, clchar0z, clchar0s, clchar10, clchar0t, clchar0v, clchar11), whose pages tell no order, compare as alphanumeric items, the shorter one with spaces after it, with a CharacterArray, a ByteArray or an instance of cobolpicx; so does `equal`, and `equalsIgnoreCase` and `equalsIgnoreCasebyLengthValue` (clchar17, whose page breaks off) in upper case;
- `hash` (clchar0x), from the last character which is not a space back to the first, 47 times what it has so far and the character, refused where that has more than nine digits on the way;
- `description` (clchar0j), its characters between quotation marks;
- `isCompatible` (clchar0y), 1 whatever the collection;
- `withSpaceTerminator` (clchar1j), up to the first space, though its page tells of a null;
- `ofValues` (clchar16), what `new` makes;
- `growTo` (clchar0u), which chararry.cbl inherits from SequencedCollection (class "sequence"), with low-values after the characters and the receiver given back;
- `asSeparateLines` makes no line of no length.

ByteArray, whose source Personal COBOL does not have, does what chararry.cbl tells where picx.cbl does the same, as "The CobolPicx class provides the same functionality as ByteArray" (clbyar00): the comparisons, `equal`, `hash`, `asSeparateLines` and `growTo`; `isCompatible` only with a ByteArray.

"display" of the class library does not end the line: "display" of a collection displays all its elements "between parentheses" by sending each one "display" (17.4.1), and the tutorial of collections has `display " "` after "display" of a CharacterArray (7.1).

### In a double-byte environment

By the rule `run.dbcs-environment` (see DBCSCharacterArray below), where chararry.cbl does otherwise "if not isSBCSEnv":

- `withValue`, `withSpaceTerminator` and `withSpaceOrNullTerminator` give the whole work to DBCSCharacterArray (lines 130, 157, 185);
- `withByteLengthValue` asks it "isDBCSStringByteLengthValue" (line 85), `atPut` "charLengthInBytes" of the character (line 773), and `setValue` "isDBCSStringLengthValue" (line 487), which `withLengthValue` sends (line 64), and so `concat`, `asLowercase`, `asUppercase`, `asSeparateLines`, `trimBlanks`, `description` and `equalsIgnoreCasebyLengthValue` by it (lines 574, 658, 746, 694 and 714, 849, 1077, 438).

What is executed by the value of the rule:

- With `false`, the single-byte way is executed.
- With `true`, these are refused, as DBCSCharacterArray is.
- With `"system"`, those which give the whole work to DBCSCharacterArray are refused, as no page tells what it gives, and the others are executed only where the bytes which that reads have none of x"80" or more, else refused with the name of the rule.

`moveValue` and `concat` also ask the argument "containsDBCSCharacters" (lines 1014, 548), which of a CharacterArray or of cobolpicx is that of Base, false (base.cbl), as in a single-byte environment: `moveValue` is executed with each value, as are `fromBuffer`, `withAll` and `copy`, which do not branch. ByteArray, of which there is no source, does not branch. Interpreter, compiled programs and Java alike.

### Methods of CharacterArray and ByteArray which are refused

The other methods of CharacterArray and ByteArray are refused, among them:

- those which read the contents of one which `new`, `withLength` or `ofValues` made, before `setValue`, `moveValue` or `resetValue` gives it characters, as they are undefined (clchar14, clchar1e, clbyar13, clbyar1d), and chararry.cbl makes it by "oopsnewindexedinstance" and "initialize", which set none;
- `getValueWithSizeAtPosition`, as the page does not tell whether its offset counts from 0 or 1 (clchar0w, clbyar0v, the same in Server Express 2.0), and chararry.cbl has no such method;
- `getAddress` (clchar0o, clbyar0n), as the characters of objects of the class library are not in storage of the run which a pointer addresses;
- `charLengthInBytes`, as which characters are double-byte depends on a code page (clchar0c);
- `asHEX` of other contents (the same in Server Express 2.0 and 4.0 SP2, and cldbar06 of DBCSCharacterArray; chararry.cbl has no `asHEX`);
- a `hash` which has more than nine digits on the way, which the COMPUTE of chararry.cbl does not hold;
- one of the two classes with the other where the class of the receiver is taken, as an argument of `equal` or in a collection;
- reading or writing past the end of an item;
- a class which inherits from CharacterArray.

Of ByteArray, where chararry.cbl and picx.cbl differ or picx.cbl has no such method:

- `description` (clbyar0i), of the class of the receiver by chararry.cbl but a CharacterArray by picx.cbl;
- `equalsIgnoreCase` and `equalsIgnoreCasebyLengthValue` of strings of other lengths which differ only by spaces at their end, true by chararry.cbl but false by picx.cbl;
- `withSpaceTerminator`, whose name and page (clbyar1i) disagree;
- `ofValues` (clbyar15);
- `isCompatible` with another class;
- `copy` and `basicCopy`, as no source of ByteArray tells whether it has a `copy` of its own.

Of the methods which only the copy of Server Express 4.0 SP2 has, which chararry.cbl does not have:

- `getDBCSClass` and `getSBCSClass`, "the class used for dbcs environments" (clchar1k to clchar1n), and `asDBKatakana`, `asDoubleByte`, `asHiragana`, `asSBKatakana` and `asSingleByte` (clchar1o to clchar1s), as no page tells what makes a run a double-byte environment, as for dbcspicx and DBCSCharacterArray;
- `AsUnicode`, as the page does not tell the encoding nor the class (clchar1t);
- `fromResource`, `ToOEM` and `ToOEMInLine`, of resources and the OEM character set of the system (clchar1u, clchar1w, clchar1x);
- `initializeClassExtension`, whose page holds the texts of other methods (clchar1v).

The pages of these methods in Server Express 2.0 and 4.0 SP2 were read again and tell no more; no other book here uses them. Personal COBOL for Windows 1.1 has the source of CharacterArray, but none of ByteArray, Filename or DBCSCharacterArray (of which it has only the compiled DBCSARRY.GNT).

## DBCSCharacterArray

DBCSCharacterArray is refused, by the rule `run.dbcs-environment`, which tells whether the run is in a double-byte environment. Neither the class library reference (`isDBCSEnvironment`, clbase14) nor the chapters of DBCS of the Language Reference (lhdbcs01, lhedbc01, of the directives of the compiler) tell what makes a run one:

- The source of Base in Personal COBOL for Windows 1.1 takes it as bit 0 of the DBCS support which CBL_GET_OS_INFO gives (base.cbl), and on UNIX the locale is LANG with its codepage (cyaenv).
- chararry.cbl and picx.cbl of 1996 read an EXTERNAL item, dbcsEnvironmentStatus, which none of those sources sets.

The values of the rule:

- The dialects have `"system"`: then `isDBCSEnvironment` and DBCSCharacterArray are refused, with the name of the rule.
- With `false`, `isDBCSEnvironment` answers 0, and DBCSCharacterArray is refused: "It is illegal to create instances of DBCSCharacterArray in a single-byte environment" (cldbar00), and no page tells what follows.
- With `true`, it answers 1, and DBCSCharacterArray is refused as well, as the pages leave open what it does:
  - which bytes make a character of one byte or two (`charLengthInBytes`, cldbar0l; `atAndByteLength`, cldbar0i) depends on the code set of the locale, such as Shift-JIS or EUC in Japanese (cyswit, lhedbc01) or the code sets of Chinese and Korean (gsfeat), which no page of the class library names;
  - `at` and `atAndByteLength` give a character in a GROUP (cldbar0g, cldbar0i), and no page tells its size nor where a character of one byte is in it;
  - EUC has characters of three bytes, which "one byte or two" (cldbar0l) leaves out;
  - `asUppercase` and `asLowercase` (cldbar0e, cldbar09) do not tell whether letters of two bytes change.

Personal COBOL 1.1 has no source of DBCSCharacterArray (its class library has base.cbl and guibase.cbl about the environment, and chararry.cbl and picx.cbl which call DBCSCharacterArray), and the pages are the same in Server Express 2.2, 5.0 and 5.1 (SE22, SE50, SE51 on the site of amc); the books of Net Express here have no pages of the class library, and those of amc start at Server Express. Interpreter, compiled programs and Java alike.

## Filename

Filename, `Filename is class "filename"` (clflnm00 of the copy of Server Express 4.0 SP2), "an operating system filename", is executed.

To make one:

- `withValue`, from a string which ends with a null (clflnm13);
- `withName`, from a CharacterArray (clflnm12);
- `withLengthValue`, from as many bytes of an item (clflnm11);
- `withBufferLengthValue`, without the spaces at their end (clflnm14).

Of an instance:

- `getValue`, the name into an item at least as long (clflnm0l);
- `getValueZ` and `asParameter`, with a null after it (clflnm0m, clflnm04);
- `size` and `sizeInBytes`, of the name, in PIC 9(9) COMP-5 (clflnm0y, clflnm0z);
- `copy` (clflnm09);
- `equal` and `equalsIgnoreCase` with another Filename, as of CharacterArray (clflnm0a, clflnm0b);
- `asExternalFilename`, a CharacterArray of the name in quotation marks (clflnm02);
- `containsCharacters`, 1 (clflnm08);
- `exists`, `IsDirectory` and `sizeOfFile`, of the file of that name, which is taken as it is, with 0 for one which is not there (clflnm0c, clflnm0n, clflnm10);
- `setPathZ`, `setBasenameZ` and `setExtensionZ`, of names such as those of their examples, c:\dos\fred.txt with a path which ends with "\" and one point after it (clflnm0x, clflnm0t, clflnm0v), and `setPath`, `setBasename` and `setExtension` the same with a CharacterArray, the class whose objects `withName` takes as a name (clflnm0w, clflnm0s, clflnm0u, clflnm12);
- `finalize` (clflnm0g) and `isClass` of Base.

Refused (clflnmzz):

- `basename`, `extension`, `path` and `filenameWithOutDir`, as their pages do not tell the class of the object which they give back, a CharacterArray or a Filename, of which a path is one too (clflnm05, clflnm0e, clflnm0r, clflnm0f);
- `setBasename`, `setExtension` and `setPath` with an object of another class than CharacterArray;
- the methods which set a part of other names;
- `fullfilename`, whose page tells what `basename` gives back (clflnm0j);
- `AppendDir`, whose example puts c:\windows\tmp where c:\dos was (clflnm01);
- `expandWildcards`, `findFirst` and `findNext`, as the pages do not tell which wildcards there are nor the order of the files (clflnm0d, clflnm0h, clflnm0i);
- `containsDBCSCharacters`, whose page tells what `containsCharacters` does (clflnm07);
- `IsHidden`, `IsReadOnly` and `IsSystemFile`, as the pages do not tell which files of the system these are (clflnm0o, clflnm0p, clflnm0q);
- `asInternalFilename`, "Return the internal filename" (clflnm03);
- `getAddress`, which gives back an address in an OBJECT (clflnm0k);
- `sizeOfFile` of a directory or of more than 999999999 bytes;
- a Filename in a collection.

Server Express 2.0 has the same pages but those of `withLengthValue` and `withName`, and Server Express 2.2, 5.0 and 5.1 have the same pages word for word (search record in [evidence.md](../../evidence/micro-focus.md#mf-oo-filename)): the summary of the class of 2.2 and 5.0 (clflnm00) names what `basename`, `extension`, `path`, `filenameWithOutDir` and `fullfilename` give back "lnkPath", but not its class. Personal COBOL for Windows 1.1 has no source of Filename; its Base gives false for `containsDBCSCharacters` (base.cbl), which does not tell what that of Filename, which has a page of its own, gives. The class library is not in the books of Visual COBOL and Enterprise Developer here, and no book here uses Filename.

## The class event

event, `event is class "event"` (clevnt00 of the copy of Server Express 4.0 SP2), which "contains information about an event raised by an object":

- `withObjectEventId`, which will "Create a new event object for lnkObject and lnkEventId" (clevnt05), an object reference, which can be null, and a PIC 9(9) COMP-5 item;
- of an instance, `getId` (clevnt02) and `setId` (clevnt04), in PIC 9(9) COMP-5;
- `getObject`, "the object that received the event" (clevnt03), the one it was made for;
- `finalize` and `isClass` of Base.

Refused:

- `new` of Base, as no page tells which object and id such an event has;
- `dispatchEvent` and `setEventTo` of Base, which send events, are not executed.

## Dictionaries

A Dictionary (`dictionary is class "dictinry"`, cldict00) "ofValues" with the class Association itself (`Association is class "associtn"`, classn00) as its template, for keys and data which are objects (7.3):

- `atPut`, `at`, `atOrNil`, `includesKey`, `removeKey`, `includes`, `occurrencesOf` of the data, `size` (clbagg0d), `isEmpty` (clcoll0s) and `finalize`;
- keys and data are compared as a collection does, by "equal" (7.1): of Base, which compares the object references, of the NilObject and of CharacterArray;
- `at` and `removeKey` of a key which it does not have raise an exception, which ends the run as no handler is registered (20.2.6).

An IdentityDictionary (`identitydictionary is class "idictnry"`, clidic00) "ofValues" with Association as its template, as a Dictionary above, but which finds a key "only if the dictionary contained the same object reference". Keys which are intrinsic data it compares by their bytes, and its data by "equal" for `includes` and `occurrencesOf`, as the class-library source of Personal COBOL for Windows 1.1 (idictnry.cbl, dictinry.cbl, 1996) has them where the pages are silent.

### Dictionaries "ofAssociations"

A Dictionary or IdentityDictionary "ofAssociations", which "will actually store instances of assocTemplate" (cldict0r): "the actual dictionary only stores the object handles to the associations" (opfwcl), so what `setData` of one stores is what `at` gives back.

- `add` of an instance of its template, which "If the dictionary already contains this association then it is not added" (cldict01);
- `atPut`, which stores the data in the association of the key or makes a new association (cldict07);
- `associationAt` (cldict02), `includesAssociation` and `removeAssociation` of one which it holds (cldict0p, cldict0y);
- `at`, `atOrNil`, `includesKey`, `removeKey`, `size` and `isEmpty` as of a Dictionary "ofValues";
- `finalize`, which destroys the associations first (cldict0h), but not their keys and data (clcoll0n).

dictinry.cbl of Personal COBOL 1.1 looks for an association by "equal", which an association has of Intrinsic and which compares the keys (intrnsic.cbl, associtn.cbl):

- so another association with the key of one which it holds is not added, is included, and `removeAssociation` of it removes that one;
- `removeAssociation` of an association of a key which it does not hold raises exception 12, "The element searched for does not exist" (oocobol.err);
- `includes` and `occurrencesOf` look for the data.

Refused, as no page tells: an instance of another template.

### Methods of both kinds of dictionary

Of both kinds of Dictionary and IdentityDictionary, as the pages and, where they are silent, dictinry.cbl tell:

- `keyAtData` of data which it holds once and `keyAtDataByIdentity` of an object (cldict0k, cldict0o), which raise an exception for data which it does not hold;
- `atOrNil` of a key which it does not hold gives low-values for intrinsic data (cldict06);
- `keys`, a ValueSet of the keys of the size of the dictionary (cldict0l);
- `data` and `associations` of a dictionary of one entry or none, and `data` of entries whose data are all the same, an OrderedCollection (cldict0c, cldict03; of one "ofValues" `associations` is refused, as dictinry.cbl makes values of the template of the associations);
- `display` and `displayKeysAndData` (clcoll0i, clcoll0j) of a dictionary of one entry or none, or of entries which all show the same: "(", then for each entry the data, or the key, "->" and the data, each shown by its `display` (a CharacterArray, a ByteArray or cobolpicx data as its characters, null as "nil", clnill05), and a space, then ")", without ending the line, as collectn.cbl and dictinry.cbl do;
- `copy` and `basicCopy`, a shallow copy (cldict0a, cldict08);
- `deepCopy`, a shallow copy of key, data pairs and of one "ofAssociations" a copy of each association (cldict0d, collectn.cbl);
- `copyEmptyWithSize` (cldict0b);
- `grow` (cldict14);
- `deepFinalizeWithDepth` of a depth of 1 or more, which finalizes the associations, or the keys and data which are objects, and then the dictionary (cldict0g, clcoll0m);
- `removeAllAssociations` of the associations of another Dictionary "ofAssociations" (cldict10), which raises exception 10, "Collections are incompatible", for one of the other kind;
- `ofValuesAuto` and `ofAssociationsAuto`, which make the association template of the key and data templates (cldict0v, cldict0s).

`remove`, `ofReferences` and `withAll` raise exception 16, "Class should not implement this method" (cldict0x, cldict0t, cldict13, base.cbl).

### Iterators of dictionaries

The iterator methods of Dictionary and IdentityDictionary, of a dictionary of one entry or none, as dictinry.cbl of Personal COBOL 1.1 has them:

- `do` and `doWithOutCopy` pass the data (cldict0e, cldict0f), `keysdo` the key (cldict0n) and `keysAndDatado` the key and then the data (cldict0m), each an object reference or the data of its template;
- `select` and `reject` give back a new dictionary of the same kind with the entries kept (cldict11, cldict0w), the same associations of one "ofAssociations";
- `associationsDo` and `associationsDoWithOutCopy` pass the associations of a dictionary "ofAssociations" (cldict04, cldict12).

Of more than one entry whose data are all the same, `do` and `doWithOutCopy` too, and `select` and `reject` when the method gives back the same for all, as no order can be seen in what they pass and give back. Interpreter, compiled programs and Java alike.

Refused:

- the others of more than one entry, as a Dictionary is a ValueSet, which "stores non-ordered elements" (cldict00, clvalu00), and no page tells in which order the entries are passed (dictinry.cbl passes them in the order of a table of the hashes of the keys, see below);
- `select` and `reject` whose method gives back 1 for some of the entries but not for all, after it has been sent to each, as which entries the new dictionary holds depends on that order;
- `associationsDo` and `associationsDoWithOutCopy` of a dictionary "ofValues" with an entry, which holds no instances of Association, as dictinry.cbl passes the key and the data as it stores them;
- `reverseDo`, `collect`, `detect` and the other iterators which it inherits from ValueSet, which dictinry.cbl does not have and which would pass an entry as it is stored.

Tests: `micro_focus_iterators_of_dictionaries` and `micro_focus_order_of_dictionaries`, and `oo-dictiter-mf` and `oo-dictionary-order-mf` compiled and in Java.

### The places of the keys

The places of the keys of a Dictionary, and keys with an "equal" and a "hash" written in COBOL, are as dictinry.cbl and valueset.cbl of Personal COBOL 1.1 have them where the pages are silent:

- A Dictionary has as many places as the size it was made with (cldict0u, cldict0r).
- `findKey` sends "hash" to the key (clbase0x), starts at its remainder by the capacity, and sends "equal" (clbase0t) to the key in each place, with the key which it looks for, until one gives back 1 or a place is empty.
- `atPut` and `add` first grow it when seven tenths of the capacity is not more than its size, to (capacity + 5) × 2 places, and add the entries again in the order of their places, sending "hash" again, and "equal" to the key which they add ("ofValues", by "equalbyLengthValue" of Association) or to the key in the place ("ofAssociations", by "equal" of Intrinsic).
- `removeKey` and `removeAssociation` put the entries after it into their places again (fixCollisionsFrom), sending "hash" and "equal".
- `grow` (cldict14) adds them again too, and `deepCopy` of one "ofAssociations" adds the copies to a dictionary of the capacity of its size.
- Keys of intrinsic data have the hash of their class. An IdentityDictionary sends neither (idictnry.cbl).
- The interpreter, compiled programs and Java call the methods, "equal" giving back 1 or 0 in PIC X COMP-5 and "hash" a PIC S9(9) COMP-5.
- `setkey` and `setValue` of an association which a Dictionary "ofAssociations" holds (classn0r, classn0s) move the new key into it, which stays in its place, where `findKey` finds it by the new key only if it starts there or before it (associtn.cbl).

Refused, as no page tells:

- a key with an "equal" of its own but the "hash" of Base, which is the object handle;
- a key with a "hash" written in COBOL in a dictionary of keys without one, or the other way round, as their places depend on hashes of the class library which are not kept;
- a negative hash;
- "equal" which says that two keys which it holds are equal while it puts them into their places again;
- `setkey` and `setValue` where the place of the association or the hash of the new key is not known, and of an IdentityDictionary, whose hashes of object handles are not kept;
- `select`, `reject` and `collect` of a dictionary whose keys have such methods.

### The order of the entries

Of Dictionary, what depends on the order of the entries where that order could be seen is refused, as no page tells it. dictinry.cbl of Personal COBOL 1.1 has the order of a table of the hashes of the keys, but a Dictionary is a ValueSet, which "stores non-ordered elements" (cldict00, clvalu00), and "In non-indexed collections, elements are not stored in a defined order" (opfwcl), so there is none to rely on. The pages of the class and the Object-Oriented Programming guide were checked for an order or for a use which does not depend on one; search record in [evidence.md](../../evidence/micro-focus.md#mf-oo-dictionary-order).

Refused so:

- `display` and `displayKeysAndData` of entries which do not all show the same;
- the iterators which pass keys or associations, of more than one entry, and those which pass data which are not all the same (see above);
- `data` of more than one entry whose data are not all the same, and `associations` of more than one entry;
- `keyAtData` of data which it holds more than once, as "the first occurrence" (cldict0k) is the first in that order and the keys are never the same;
- `removeAllAssociations` of a dictionary with itself.

Also refused of Dictionary:

- `display` and `displayKeysAndData` of a key or data which is not a CharacterArray, a ByteArray, cobolpicx data or null;
- `removeAllAssociations` of two dictionaries "ofValues" of the same templates, as whether they are compatible depends on the class of Association they were made with;
- `deepFinalizeWithDepth` of a depth of 0, or of 2 or more with an element which is a collection;
- data of a class which has an "equal" or "hash" of its own: only the places of the keys send such methods (above), and the comparisons of data refuse them; the other collections send "equal" ([Methods of Collection](#methods-of-collection));
- a CharacterArray compared with an object of another class.

## SystemDictionary, SymbolTable and CobolComp5Association

The SystemDictionary (`systemDictionary is class "systemd"`, clsyst00), which "Enables you to store objects associated with 32 character keys":

- `at`, `atPut`, `removeKey` of a key of 32 characters, and `atz`, `atzPut`, `removeKeyz` of a null-terminated one, which systemd.cbl of Personal COBOL 1.1 fills with spaces (clsyst01 to clsyst08);
- `new` raises exception 16 (clsyst06).

Refused:

- keys which begin with "MFCL", which "all class library keys" begin with, as the class library keeps none of its own here;
- a key without a null in 33 characters, longer than "a maximum of 32 bytes";
- an empty null-terminated key, of which systemd.cbl moves a reference modification of length zero.

A SymbolTable (`SymbolTable is class "symbtab"`, clsymb00): `new` (clsymb04), `atPut` and `atOrNil` of a key which is "a null-terminated string which can be up to 32 characters long" (clsymb02, clsymb01), `size`, `isEmpty` and `finalize`. Refused:

- a key which ends with a space, as the pages do not tell whether it is the key without the spaces;
- the other methods, of which the pages do not tell what they do with such keys, in Server Express 2.0, 4.0 SP2 and 5.1 alike, and of whose file symbtab.cbl Personal COBOL 1.1 has no source.

CobolComp5Association (`CobolComp5Association is class "compasoc"`, clcmpa00), which "maps pic x(4) comp-5 items to object references": as a clone of Association of COBOLComp5 keys and object data, as compasoc.cbl of Personal COBOL 1.1 makes it.

## Bags and sets

A Bag (`Bag is class "bag"`, clbagg00) "ofReferences", "a collection which stores non-ordered elements", compared by "equal" as above: `add`, `addwithOccurrences`, `includes`, `occurrencesOf`, `remove` of one there, `size`, `isEmpty`, `isIndexed` (0) and `finalize`.

Of Bag, refused: `remove` of an element which it does not have, which the page does not tell; and null elements. Its `copy` (clbagg04) and its iterators (clbagg05) are executed, see [Methods of Collection](#methods-of-collection) and [Iterators of collections](#iterators-of-collections).

A ValueSet (`ValueSet is class "valueset"`, clvalu00) "ofReferences", in which "Duplicates are not allowed", compared by "equal" as above, and an IdentitySet (`IdentitySet is class "iset"`, cliset00), which "compares object references instead of values":

- `add`, `includes`, `occurrencesOf` (one or zero, clvalu0b), `remove` without `RETURNING` (an exception when it is not there, clvalu0f), `size`, `hash` (the size, clcoll0o), `isEmpty`, `capacity`, `grow`, `copy` (shallow, clvalu05), `concat` and `minus` with a Bag, Array, OrderedCollection or set (clvalu04, clvalu0a) and `finalize`;
- "equal" is sent only to elements in the places which "findElement" probes from the place of the hash (below);
- an element equal to one there is not added, also by `concat`: "If you attempt to add a duplicate element, it is ignored" (clvalu01 of Server Express 1.0, as the copy of 2.0 lacks the pages `add`, `do` and `includes` of ValueSet); the class page settles the tutorial, which tells both that it "will cause an exception" and that it "will not be added a second time" (opcolu).

Refused:

- `remove` lists no returning parameter but says it returns the element, so `RETURNING` with it is refused;
- `minus` with a collection which compares otherwise is refused too, as no page tells which comparison is used.

A ValueSet and a Bag find their elements by places, as valueset.cbl and bag.cbl do, so an element with an "equal" and a "hash" written in COBOL is executed (test `micro_focus_collections_send_equal`):

- a ValueSet sends "hash" to the element it looks for, starts at the remainder by its capacity, and sends "equal" to the element in each place until one says true or a place is empty ("findElement" of valueset.cbl);
- `add` grows it first when seven tenths of the capacity is not more than its size, to (capacity + 5) × 2 places, adding the elements again in the order of their places; `grow` does the same, and `capacity` then gives the new size;
- `remove` empties the place, and the elements after it are put in their places again ("fixCollisionsFrom");
- a Bag keeps a Dictionary of its elements and their counts (bag.cbl), so `add`, `occurrencesOf` and `remove` look for the element in it, twice where bag.cbl asks "includesKey" and then "associationAt" or "at".

An element with an "equal" of its own but the "hash" of Base, the object handle, is refused, as no page tells its places. An IdentitySet compares object references and sends neither.

## Arrays and OrderedCollections

An Array (`Array is class "array"`, clarry00) "ofReferences", "an indexed collection of objects" whose indices "range in value between 1 and the size of the array":

- `atPut` and `at`, which raise an exception outside of them (clarry01, clarry02);
- `first` and `last` (clseqn0g, clseqn0o), `size`, `includes`, `occurrencesOf` (clseqn0r);
- `growTo` without `RETURNING` (clseqn0k);
- `add`, which raises an exception (clarrd01);
- `finalize`.

An element which `atPut` did not store holds what no page tells, so using it is refused.

An OrderedCollection (`OrderedCollection is class "ordrdcll"`, clordc00) "ofReferences", in the order of `add`, `addFirst`, `addLast`, `addAfter`, `addBefore`, `addAfterIndex` and `addBeforeIndex`:

- `at`, `atPut` of an element added before (7.1), `after`, `before`, `first`, `last`;
- `remove`, `removeAtIndex`, `removeFirst`, `removeLast`;
- `size`, `capacity` and `clear` while it has not grown, as no page tells by how much it grows;
- `includes`, `occurrencesOf`, `isEmpty` and `finalize` (cldyar, clseqn).

What the pages call an exception ends the run, as no handler is registered (20.2.6). A collection as an element of another one is refused, as its "equal" compares its elements (clseqn0d).

Of an Array and an OrderedCollection, and of a SortedCollection those which keep its order:

- `firstIndexOf`, `lastIndexOf` and `firstIndexOfIdentity` between two indices, which give back 0 if the element is not there (clseqn0h, clseqn0p, clseqn0i);
- `isatIdentity` (clseqn0m);
- `indexOfSubCollection` from an index, which gives back 0 if the Array, OrderedCollection or SortedCollection is not there (clseqn0q);
- of an OrderedCollection `isat` (cldyar0i);
- of an Array and an OrderedCollection `atAllPut` (clseqn01) and `replaceAll` between two indices (clseqn0w);
- of an OrderedCollection `addAllFirst` and `addAllLast` of the elements of an Array, OrderedCollection or SortedCollection (clordc03, clordc04), and `addSubCollectionFirst` and `addSubCollectionLast` of a part of one, which raise an exception with another object (clordc0a, clordc0b).

Refused, as the pages do not tell:

- indices out of the bounds or in the other order;
- an empty subcollection;
- the elements of a collection which has no order;
- the comparison by identity of elements "ofValues".

`removeFirstandFinalize` and `removeLastandFinalize` of an OrderedCollection and a SortedCollection, "Remove and destroy the first aNumber of elements. Raise an exception if there are fewer than aNumber of elements" (cldyar0r), "the last" (cldyar0s; the same in Server Express 2.0 and 4.0 SP2). How they destroy them the pages do not tell; as dynarray.cbl of Personal COBOL for Windows 1.1 (1996) does:

- each element of a collection "ofReferences" gets "finalize", from the first or from the last: its own method written in COBOL, which gets no arguments, or that of Base, which destroys it, as it does an object of the class library;
- the elements of a collection "ofValues" get none.

Refused:

- "finalize" to a class object, as no page tells what it does then;
- a message to the collection while its elements get "finalize", as here they are all removed at first, while dynarray.cbl removes each after its "finalize".

### New collections of their species

The methods of an Array, an OrderedCollection and a SortedCollection which make a new collection of their species, an Array or an OrderedCollection, as "Return OrderedCollection as the species of SortedCollections" (clsrtd0d):

- `copyFromTo` (clseqn05, cldyar0c), `copyReplace` (clseqn06, cldyar0d), `copyReplaceAll` (clseqn07, cldyar0e), `copyWith` (clseqn08, cldyar0f), `copyWithOut` (clseqn09, cldyar0g), `reverse` (clseqn0x, cldyar0q);
- `insertAllAfter` of an Array and an OrderedCollection (clseqn0l, clordc0c), `concat` (clseqn04), `copyEmpty` and `copyEmptyWithSize` (clcoll0e, clcoll0f);
- `replaceSubCollection` (clseqn0z), which changes the collection.

Where the pages are silent they do what the class library of Personal COBOL for Windows 1.1 (1996) does:

- `concat` makes a collection of the species of its argument, to which it sends `insertAllAfter` (sequence.cbl), so with a SortedCollection it raises the exception of clsrtd08;
- `copyReplaceAll` of an Array looks for the next occurrence after the last one (sequence.cbl);
- a new OrderedCollection has the capacity which dynarray.cbl gives it, twice the size of the collection for `copyReplaceAll`;
- with fewer elements from fromSource than between the indices `replaceSubCollection` raises exception 4, "Size of the replacement collection does not match size indicated by indices" (sequence.cbl, oocobol.err), and of a SortedCollection the exception of `atPut` (clsrtd05);
- `copyWith` of a SortedCollection sends `copy`, which keeps the sort method, and `add` to the copy (dynarray.cbl), so the copy is a SortedCollection with the element where `add` puts it (srtdclln.cbl), which may ask the sort method written in COBOL.

Refused:

- overlapping occurrences for `copyReplaceAll` of an OrderedCollection, which dynarray.cbl looks for from the position after the last one;
- an empty collection to replace;
- indices out of the bounds or in the other order;
- a collection which has no order as the argument.

Tests: `micro_focus_copies_of_sequenced_collections`, `micro_focus_sorted_collection`, and `oo-sorted-mf` compiled and in Java.

## SortedCollection

A SortedCollection (`sortedcollection is class "srtdclln"`, clsrtd00 of Server Express 4.0 SP2) "ofReferences" and "ofValues": `add`, `addAll`, `addNoSort` and `reSort` put the elements in the order of the sort method (clsrtd01 to clsrtd03, clsrtd0a).

- By default it sends "lessThanOrEqual" to its elements of objects: a method written in COBOL, as "There is no default method for this in Base" (opfwcl), or that of a CharacterArray or ByteArray (clchar10, clbyar0z).
- `setSortMethod` names a method of an object written in COBOL which gets two elements and gives back 1 if the first comes first, 0 if not, in PIC X COMP-5 (clsrtd0c, opfwcl, rhclex05).
- Each such method is entered from the INVOKE, which goes on when it comes back, as after the initialization of a class.
- Elements "ofValues" are compared by "lessThanOrEqualByLengthValue" of the template: of COBOLComp5 and cobolcompx as binary numbers without a sign (clintr0g), of SignedCobolComp5 with one (clscm506), of cobolpicx as COBOL compares characters (picx.cbl).

Which elements are compared, in which order, and where equal elements go, the pages do not tell (searched for in the local manuals and on the web: opfwcl of Object COBOL 4.1, Server Express 2.0 and REUZE 6.0d says only "duplicates allowed"). srtdclln.cbl of Personal COBOL for Windows 1.1 (1996) settles it:

- `add` looks for the place by halves and puts the element after those which the sort method puts before it ("indexForInserting"), so after equal ones by "lessThanOrEqual";
- `addAll` adds the elements at the end, and `reSort` and `setSortMethod` leave them as they are, then each sorts them all by its quicksort ("sort"), so `setSortMethod` also sorts the elements which are there;
- `withAllandSortMethod` (clsrtd0e) makes one with the template and the size of aCollection, then sends `setSortMethod` and `addAll`;
- `withAll` of SortedCollection, OrderedCollection, Array, Bag, ValueSet and IdentitySet, "Creates a new instance of a collection with the same members as aCollection" (clcoll14, clarrd03), makes one with the template and the size of aCollection and adds its elements as `addAll` does (collectn.cbl), to an Array one after the other (arrayed.cbl).

Tests: `micro_focus_sorted_collection_by_its_source`, and `oo-sorted-mf` compiled and in Java.

`atPut` and `insertAllAfter` raise an exception (clsrtd05, clsrtd08); the methods of OrderedCollection which keep the order are as above. Of a SortedCollection also `atAllPut` (clsrtd04), after which its elements are all equal, so in order, and `finalize` (clsrtd07), which destroys it as that of the other collections does.

Refused:

- `setSortMethod` and `withAllandSortMethod` of a collection "ofValues" (the method gets object references);
- `withAll` of an Array or OrderedCollection with a Bag, ValueSet or IdentitySet, whose order no page tells;
- `setSortEntry`, whose page tells of a parameter which it does not have;
- other methods after `addNoSort` before `reSort`, which "has undefined behavior" (clsrtd03);
- a message to a collection while it sorts;
- `replaceAll` of a SortedCollection (clsrtd09), as the page does not tell whether it puts the new element where the sort method puts it.

## Methods of Collection

The methods of Collection which a Bag, a ValueSet, an IdentitySet, an Array, an OrderedCollection and a SortedCollection inherit:

- `asBag`, `asValueSet` and `asIdentitySet` (clcoll04, clcoll08, clcoll05), `asArray` and `asOrderedCollection` (clcoll03, clcoll12), of a Bag, a ValueSet or an IdentitySet only with one element or none, as no page tells their order (dependnt.cbl of Personal COBOL 1.1 asks it of its dependents; tests `micro_focus_unordered_with_one_element_or_none_pcw`, `oo-unordered-one-mf`);
- `isCompatible`, by the template (clcoll0r);
- `addAll` and `removeAll`, which send `add` and `remove` with each element (clcoll02, clcoll0y, cldyar02), so an Array raises the exceptions of clarrd01 and clseqn0v;
- `indexOf`, 0 if the element is not there (clcoll0q);
- `isIndexed`, true for all but a Bag (clcoll0t, clbagg08);
- `containsCharacters` of a collection of cobolpicx (clcoll0c);
- `display`, "(", each element and a space, ")" (clcoll0i);
- `AsSeparatedString` and `As0ASeparatedString` (clcoll06, clcoll0z);
- `capacity` of an Array and a Bag, their size (clcoll09);
- also `copy` of a Bag (clbagg04), `atNoGC` of an OrderedCollection, which does what `at` does (cldyar05), and of an Array `grow`, to twice ten more than its size (clseqn0j), and `remove`, which raises an exception (clseqn0v).

Where the pages are silent, as collectn.cbl, sequence.cbl and bag.cbl of Personal COBOL for Windows 1.1 have them.

A number which a method gives back in PIC S9(9) COMP-5, as `size`, also goes into a binary item of four bytes without a sign, as `pic x(4) comp-5` of dependnt.cbl, when it is not below zero: the item after RETURNING is where the method puts it, as for a program which is called (HRLHLHOOXT07), and the bytes are the same. In the interpreter, compiled programs and Java (tests `micro_focus_unordered_with_one_element_or_none_pcw`, `oo-unordered-one-mf`). Below zero it is refused: there the bytes would be another number, which no page says the method gives.

A collection sends "equal" to the element which it holds, with the one which it is given, and an "equal" written in COBOL is executed ("invoke anelement2 as object "equal" using anelement", isat of collectn.cbl and dynarray.cbl; OO Programming with Object COBOL 7.1; clbase0t). An Array, an OrderedCollection and a SortedCollection send it as many times, and in the order, of their source (test `micro_focus_collections_send_equal`):

- `includes`, `firstIndexOf`, `indexOf`, `remove`, `after`, `before`, `addAfter` and `addBefore`: from the first element until one says true;
- `lastIndexOf`: from the last backwards until one says true;
- `occurrencesOf`, `copyWithOut` and `replaceAll`: to each element once;
- `indexOfSubCollection` and `copyReplaceAll`: at each position, to each element of the subcollection until one says false.

So do the interpreter, native code and the Java translation. They do not hash, so "hash" is not sent. A Bag and a ValueSet hash ([Bags and sets](#bags-and-sets)); the data of a Dictionary still refuse elements with an "equal" or "hash" of their own, as which of them get "equal", and in which order, depends on the order of its entries.

Refused:

- what depends on the order of the elements of a Bag, a ValueSet or an IdentitySet (`asArray`, `addAll` of an OrderedCollection with one, `display`);
- `indexOf` of them, which have no index positions;
- `asIdentitySet` of intrinsic data;
- `containsCharacters` of the other collections, as collectn.cbl asks the template, of which no page tells it;
- `display` of elements other than CharacterArrays, ByteArrays and cobolpicx data;
- `AsSeparatedString` of elements other than CharacterArrays or of an empty collection;
- RecursiveSet, "a private class which is used by the class library to prevent recursive display of collections" (clrcrs00, clrcrs02 to clrcrs09), as here `display` of a collection displays no collection, and `getSet` gives back a set of a class which no page tells.

The own `add`, `remove` and `doWithOutCopy` of Collection, which "Raise an exception as this should be implemented by a subclass" (clcoll01, clcoll0x) or "in a subclass of Collection" (clcoll0l), no collection gets, as each has its own.

## Iterators of collections

The iterator methods of Array, OrderedCollection, SortedCollection, Bag, ValueSet and IdentitySet pass each element to the method of a Callback, written in COBOL: "To use any of the iterator methods you need to provide a Callback object. The Callback is passed each element of the collection as a parameter in turn" (opfwcl). The method gets, after the parameters which `new` of the Callback stored (clcalb05), the element, an object reference or for a collection "ofValues" its data:

- `do`, `doWithOutCopy` and `reverseDo` (clcoll0k, clseqn0b, clseqn0c, clseqn0y, clbagg05, clvalu06, clvalu07, clvalu0g);
- `keysAndDatado` with the index in PIC S9(9) COMP-5 before it (clseqn0n);
- `withDo` with the element of the other collection after it (clseqn12), which raises an exception for collections of different sizes;
- `select` and `reject`, whose method gives back 1 or 0 in PIC X COMP-5 (clcoll11, clcoll0w, clseqn10, clseqn0u, cldyar0t, cldyar0k);
- `collect`, whose method gives back the new element (clcoll0b, clseqn03, cldyar0b);
- `detect` (clcoll0h), which raises an exception if no element is found;
- `findFirst` and `findLast` (clseqn0e, clseqn0f), `removeAllSuchThat` (cldyar0m) and `quitIteration` (clcoll0v).

The new collection of `select`, `reject` and `collect` is one of the species of this one, an OrderedCollection of a SortedCollection (clsrtd0d). Where the pages are silent, they do what collectn.cbl, sequence.cbl, dynarray.cbl, bag.cbl and valueset.cbl of Personal COBOL for Windows 1.1 do:

- `do`, `reverseDo`, `keysAndDatado`, `withDo`, `collect` and `detect` pass the elements of a copy, so the method can change the collection;
- `removeAllSuchThat` removes each element as soon as the method gives back 1;
- `quitIteration` without an iteration does nothing, and `findFirst`, `findLast` and `removeAllSuchThat` do not look at it;
- the exceptions are 6 and 12 of oocobol.err.

Interpreter, compiled programs and Java alike.

Refused:

- a change to the collection by the method while `doWithOutCopy`, `findFirst`, `findLast`, `removeAllSuchThat` or `select` and `reject` of an Array read the collection itself, as no page tells which elements they pass then;
- a Bag or set with two elements which are not equal, as it "stores non-ordered elements" (clbagg00, clvalu00);
- a method of `do` with RETURNING, which its interface does not have (opfwcl);
- `withDo` of collections "ofValues";
- an entryCallback;
- `quitIteration` while the lowest iteration is over another collection, as the page tells of "this collection" but collectn.cbl quits any;
- in Java `collect` of cobolpicx data.

## Sorted copies, deep copies and deep finalization

Of the same collections:

- `asSortedCollection` and `asDefaultSortedCollection` (clcoll07, clcoll10), which make a SortedCollection with the elements, sorted by the default sort method, and `asSortedCollectionWithSort` (clcoll13), sorted by the method which lnkReceiver and lnkMessage name, as `setSortMethod` does; the new collection has the template and the size of this one, as collectn.cbl of Personal COBOL for Windows 1.1 sends `withAll` to SortedCollection.
- `deepCopy` (clcoll0g, clseqn0a, cldyar0h) makes a collection of the species and the size of this one, an OrderedCollection of a SortedCollection (clsrtd0d), and sends `copy` to each element, as collectn.cbl, sequence.cbl and dynarray.cbl do:
  - a CharacterArray is copied with its characters (`basicCopy` of Base in chararry.cbl, clbase03);
  - a Bag, ValueSet, IdentitySet or Filename as by its `copy` (clbagg04, clvalu05, clflnm09);
  - an object written in COBOL by its own `copy` method, which is asked before the copy is made, and one without such a method by `copy` of Base (clbase0d), a new instance with the same data;
  - a ValueSet adds the copies by its equality;
  - of a collection "ofValues" it gives back a `copy`.
- `deepFinalizeWithDepth` (clcoll0m, clbagg0e) sends `finalize` to each element, a method written in COBOL or that of Base, then to the collection, as `deepfinalize` of collectn.cbl does; with lnkDepth 2 or more an element which is a collection gets `deepFinalizeWithDepth` with one level less.

The test `micro_focus_deep_copy_of_objects_written_in_cobol`, the Java test `deep_copy_of_objects_written_in_cobol` and the compiled `oo-deep-copy-mf` pin this. Interpreter, compiled programs and Java alike.

Refused:

- `deepCopy` of an element of another class of the class library, whose `copy` the class library here does not have;
- `deepCopy` of an element whose own `copy` gives back null, as a collection holds no null element;
- `deepCopy` of a class object, as no page tells what `copy` of a class object makes;
- `deepCopy` of an object without its own `copy` which has a delegate, as no page tells whether the copy has it too;
- `deepCopy` of a SortedCollection "ofValues", whose page tells of a new OrderedCollection while dynarray.cbl gives back a SortedCollection;
- `asSortedCollectionWithSort` of a collection "ofValues", as for `setSortMethod`;
- `deepFinalizeWithDepth` with lnkDepth 0, which its page does not tell, of a collection which holds an object more than once, as the page does not tell whether it destroys it again, and within lnkDepth levels of a Dictionary;
- `displayKeysAndData` (clcoll0j), as collectn.cbl displays each index with `display` of COBOLComp5, which comp5.cbl does not have, so that of Base would display data, which no page tells.

## Collections of values and the intrinsic classes

Collections "ofValues", which store "intrinsic data instead of object handles" (7.2), are executed:

- a Bag, an Array, an OrderedCollection and a ValueSet "ofValues" of a template (clbagg0b, clseqn0t, clvalu0d);
- a Dictionary or IdentityDictionary of a clone of Association (7.3).

`privatenew` of ValueSet, "PRIVATE. Method to create a ValueSet of any type" (clvalu0e), makes what `ofValues` and `ofReferences` make, which send it with the length of the data of the template or of an object reference (valueset.cbl); with another length it is refused (test `micro_focus_collection_pages`).

The templates:

- A template is an intrinsic class of the library, COBOLComp5 (`COBOLComp5 is class "comp5"`, clcmp500), cobolcompx (`cobolcompx is class "compx"`, clcmpx00) or cobolpicx (`cobolpicx is class "picx"`, clpicx00), which "can store data" four, four and one byte long, or a clone which `newClass` made for another length: "only data of the same length can be stored in collections" (18.2.1, clintr0j).
- A COMP-X item is at most eight bytes long (18.3.1), and so is a COMP-5 one, as `maximumSize` of COBOLComp5 gives 8 in the class-library source of Personal COBOL for Windows 1.1 (comp5.cbl, 1996), where no page tells it.
- `newClass` of Association takes the templates of the key and of the data, or null for a part which is an object (7.3).

### Association

Instances of Association and of its clones "store key/data pairs" (classn00):

- `keyData` and `key` make one, whose data `key` sets "to low values or NULL" (classn0l, classn0k);
- `getkey`, `getData`, `setkey` and `setData` (classn0e, classn0b, classn0r, classn0q);
- of a part which has a template `keySize`, `dataSize`, `getkeySize` and `getDataSize`, its length in PIC 9(9) COMP-5, and `keyType`, `dataType`, `getkeyTemplate` and `getDataTemplate`, the intrinsic class or clone (classn0m, classn04, classn0f, classn0c, classn0n, classn05, classn0g, classn0d);
- `baseClass` (classn02);
- `storingObjects`, which tells whether a part is an object (classn0t);
- `hash`, that of an intrinsic key (classn0j, associtn.cbl);
- `equalbyLengthValue`, `lessThanbyLengthValue` and `GreaterThanbyLengthValue` of the key, of the length of the key (classn0a, classn0o, classn0i), and of a key which is an object `equalbyLengthValue` by "equal";
- `getValue` and `setValue`, the bytes of the key and then of the data, of intrinsic parts (classn0h, classn0s, intrnsic.cbl);
- `displayKey` and `displayData`, "display" of the part (classn08, classn07);
- `asCharacterArray`, "(", the digits of the key, "->", those of the data and ")", of numbers of one template (classn01, associtn.cbl, which describes the data by the template of the key);
- `deepFinalizeWithDepth` (classn09).

Refused:

- the size and type of a part which is an object, which the pages do not tell;
- `hash` of a key which is an object;
- `getValue` and `setValue` of object parts, whose bytes are object handles;
- `asCharacterArray` of other parts;
- `deepCopy`, whose page has the text of another method in Server Express 2.0, 4.0 SP2, 5.0 and 5.1 alike, and which Personal COBOL 1.1 does not have (associtn.cbl, intrnsic.cbl, base.cbl).

### The methods of collections of values

The methods of the collections are those above, with data of the length of the template where they take or give back an element: "Because a data item is returned, we can show it using the display verb" (7.2). Data of one template are equal when their bytes are.

Refused:

- other messages to intrinsic classes but those below;
- an IdentitySet "ofValues", which has no object references to compare;
- objects and data in one collection, as "You can't mix objects and intrinsics inside a single collection" (7.2).

### INVOKE ... AS

`INVOKE item AS class`: "You can send a message to COBOL intrinsic data by using INVOKE...AS", which "uses the data item as an instance of the cloned class" (opfwin, 18.2.2). The class is COBOLComp5, SignedCobolComp5 (below), cobolcompx, cobolpicx, CobolPicX32 (`CobolPicX32 is class "picx32"`), which is "equivalent to sending the "newClass" message to CobolPicX and specifying a 32 character length" (clpi3200), or a clone of one in an object reference. Where the pages of Server Express 4.0 SP2 are silent, the class-library source of Personal COBOL for Windows 1.1 (1996: intrnsic.cbl, comp5.cbl, compx.cbl, picx.cbl) tells what a method does; a page rules where they differ.

Executed:

- `size` and `sizeInBytes` (clintr0l, clintr0n);
- `isComp5` and `isCompX`, true of their own class (clcmp50a, clcmpx09) and false of the others, as of Base (clbase12, clbase13);
- `isIndexed`, true, and `isComponent`, false (clintr0b, clintr0a);
- `setValue`, which sets the item from its parameter, reading "the current size of the Intrinsic" (clintr0k);
- `getValue` (clintr06) of four bytes, as the page gives back PIC 9(9) COMP-5;
- the comparisons `equalbyLengthValue`, `lessThanbyLengthValue`, `GreaterThanbyLengthValue`, `lessThanOrEqualByLengthValue` and `greaterThanOrEqualByLengthValue` (clintr04, clintr0e, clintr09, clintr0g, clintr0f, clcmp50b, clcmp508, clcmpx0a, clcmpx07, clpicx0k, clpicx0h, clpicx0l), of the item and the length and the data of the parameters, numbers without a sign, in the order of COMP-5 or of COMP-X, of 1 to 8 bytes, and characters as COBOL compares them, with spaces after the shorter (comp5.cbl, compx.cbl, picx.cbl), giving a truth value in one byte;
- `hash` (clcmp509, clcmpx08, clpicx0i), for a number the number, for characters 47 times the hash so far plus each character, from the last which is not a space back to the first (picx.cbl);
- `asCharacterArray`, and `description` of a number, a CharacterArray of its digits "with no leading zeroes" (clcmp501, clcmpx01, clintr02), or of the characters (clpicx01);
- `description` of cobolpicx, that of a CharacterArray of its characters (clpicx0e, picx.cbl), which are between quotation marks (chararry.cbl).

Of cobolpicx also:

- `display` (clpicx0f);
- `at` and `atPut` (clpicx06, clpicx07), an index outside the data raising an exception;
- `containsCharacters`, true (clpicx0c, clpicx0d);
- `equalsIgnoreCasebyLengthValue` (clpicx0m), false of other lengths, else after upper case (picx.cbl);
- `asUppercase`, `asLowercase`, `asPicX` and `trimBlanks` (clpicx05, clpicx02, clpicx03, clpicx0o), of which "a static will be returned" with `INVOKE ... AS`, data of the length of the item, the trimmed characters followed by spaces.

To the classes:

- `size` and `sizeInBytes`;
- `maximumSize` of the numbers, 8 (clintr01, clcmp50c, clcmpx0b, comp5.cbl, compx.cbl), and of cobolpicx that of intrinsic, h"0FFFFFFF" (clintr0h; maxnumberbytes of intrnsic.cbl, "Limit is 256Meg" in base.cbl);
- `storingObjects`, false;
- `isComp5` of COBOLComp5 (clcmp507);
- `containsCharacters` of cobolpicx (clpicx09);
- `baseClass`.

PicXToObject (`PicXToObject is class "picxtoob"`) is the class which "newClass" of Association gives "with CobolPicX32 as key and a null object reference as data" (clpixt00).

### Instances of the intrinsic classes

Instances are made by:

- `new`, of which the page tells only "an undefined value" (clintr0i): low-values, by picx.cbl of Personal COBOL for Windows 1.1 (1996), where `withLength`, whose page tells "low-values" (clpicx0p), is "newClass" and then `new`;
- `withValue` (clintr0q);
- `withLength` and `withLengthValue` of cobolpicx (clpicx0p, clpicx0q).

They answer the methods above, `setValue` and `atPut` changing the instance, and those which give back characters giving back a new instance. Also executed, for an instance and with `INVOKE ... AS`:

- the comparisons with another instance `equal`, `lessThan`, `greaterThan`, `lessThanOrEqual` and `greaterThanOrEqual` (clintr03, clintr0c, clintr07, clintr0d, clintr08), by its size and value, in PIC 99 COMP-5;
- `asCOMP5` and `asCompX`, an instance of its own class itself, else a new instance of the same value and size (clcmp502, clcmp503, clcmpx02, clcmpx03);
- `asPicX` of numbers, an instance of the digits (clcmp505, clcmpx04);
- of cobolpicx `compareTo`, -1, 0 or 1 (clpicx0a), `equalsIgnoreCase` (clpicx0g), `indexOfString`, an index outside the data raising an exception (clpicx0j), `concat` (clpicx0b) and `asSeparateLines`, an OrderedCollection of an instance for each part between line feeds which is not empty (clpicx04);
- `finalize` and `isClass` of Base (clbase0u, clbase10).

Refused, as no page tells:

- an item whose length is not that of the class, as the manual does not tell which bytes the instance has then;
- a parameter of `setValue` shorter than that size, past whose end it would read;
- `getValue` of other lengths, as the page gives four bytes and the source the bytes of the data;
- a hash which has more than nine digits on the way, which the source does not tell;
- `trimBlanks` of spaces only, of which the source would take a part of no length;
- `asHEX` (clcmp504), whose form neither the pages nor the source tell;
- `getAddress` (clintr05);
- an argument which is not an instance of an intrinsic class where one is taken;
- the other methods of the intrinsic classes;
- the object views of identifiers other than `AS OBJECT`, of which the manual of Object COBOL tells nothing.

`INVOKE item AS OBJECT` (HRLHLHPDF922IMG) invokes the method on the object to which the object reference in the item refers, as `INVOKE` of an object reference does. The class library of Personal COBOL 1.1 uses it for the elements of collections "ofReferences", which have no template (associtn.cbl, dictinry.cbl, collectn.cbl). Test: `micro_focus_invoke_as_object`.

### Intrinsic data in a double-byte environment

By the rule `run.dbcs-environment` (see DBCSCharacterArray above), picx.cbl does otherwise "if not isSBCSEnv", where it asks DBCSCharacterArray:

- "StringLengthInBytes" of the value of the "...byLengthValue" comparisons (clpicx0h, clpicx0k, clpicx0l; lines 123, 192, 268, 304), which `equal`, `lessThan` and the others of intrnsic.cbl send;
- "charLengthInBytes" of the character of `atPut` (clpicx07; line 451);
- "isDBCSStringLengthValue" of the value of `setValue` (line 859), which `withValue` and `withLengthValue` send (intrnsic.cbl; picx.cbl, line 67), as do the methods which make new cobolpicx data of an instance (`concat`, `asUppercase`, `asLowercase`, `trimBlanks`, `asSeparateLines`, `equalsIgnoreCasebyLengthValue`; lines 165, 353, 544, 712, 755, 811, 829), `asPicX` of numbers and of a CharacterArray (comp5.cbl, line 326; compx.cbl, line 279; chararry.cbl, line 816);
- `asCharacterArray` and `description` make a CharacterArray by "withLengthValue", whose "setValue" asks the same (chararry.cbl, lines 64 and 487).

A Dictionary compares keys and data of a template by "equalbyLengthValue" of the template (dictinry.cbl, line 954), and a collection "ofValues" other data as they are (collectn.cbl, line 269; valueset.cbl, dynarray.cbl).

- With `false`, the single-byte way is executed.
- With `true`, these are refused, as DBCSCharacterArray is.
- With `"system"`, they are executed only where the bytes which that reads have none of x"80" or more, as those are single-byte characters in every code set (cyswit, lhedbc01, gsfeat), else refused with the name of the rule.

Interpreter, compiled programs and Java alike; Java takes no data of x"80" or more in any case.

### SignedCobolComp5 and dbcspicx

SignedCobolComp5 (`SignedCobolComp5 is class "scomp5"`), which "stores a signed COBOL pic x(n) comp-5" (clscm500), a subclass of COBOLComp5, of data four bytes long, as a template, with `INVOKE ... AS` and in instances:

- the methods of COBOLComp5 above, but `lessThanbyLengthValue` and `GreaterThanbyLengthValue` of its own, with a sign (clscm506, clscm505), and so `lessThan`, `greaterThan`, the "or equal" comparisons and the order of a SortedCollection of values;
- `asCOMP5` gives an instance of SignedCobolComp5 (comp5.cbl);
- `maximumSize`, 8, and `isComp5` (clscm504).

Refused:

- an "equal" of data of other lengths where one is negative, as its `equalbyLengthValue` is that of COBOLComp5 (clscm5zz), which compares without a sign (comp5.cbl);
- `asCharacterArray`, `description` and `asPicX` of a negative number, as the pages tell "no leading zeroes" but not how the sign shows (clscm501, clscm502);
- `asCompX` of a negative number (clcmp503).

dbcspicx (`dbcspicx is class "dbcspicx"`, cldbpi00) is refused: its `size` is "the length in characters" (cldbpi0c), which depends on a double-byte environment, and no page tells what makes a run one (clbase14, lhdbcs01, lhedbc01).

## Callback and entryCallback

Callback (`Callback is class "callback"`, clcalb00) and entryCallback (`entryCallback is class "entrycll"`, clentr00) are executed:

- `new` of Callback takes the receiver, the name of the message and up to six object references, whose "addresses ... are stored" (clcalb06); that of entryCallback the name of an entry-point and the object references (clentr09);
- the name ends at a space, as `getMessage` gives it back with "the space terminator" in 81 characters (clentr06): the bytes which the program gave, not the UTF-8 of their characters, which the method is found by (test `run_time_names_get_message_gives_the_bytes_of_the_program_clentr06`, also in Java);
- `invoke` passes the stored parameters, as they are then, followed by its own, to the method of the receiver or to the program, and gives back what it gives back (clcalb05, clentr08); more than six parameters for `new` or nine for `invoke` raise an exception.

Also executed:

- `getReceiver` (clcalb04), `getParameter` (clentr07);
- `equal`, by the receiver and the message, which have no case, or by the entry-point (clcalb02, clentr04);
- `active`, whether the method for the receiver or the program is executing (clentr01);
- with `CASE` (also the default on UNIX from level 16 and with `MF` alone), `active` and `finalize` of an entryCallback ask by the name as it is written: `active` of `sub` is true for `"sub"`, false for `"SUB"`, see [small letters with CASE](../../using/program-names.md#small-letters-with-case);
- `finalize` (clcalb03, clentr05).

The methods for dependents are those of Dependent, as for the collections.

Refused:

- a receiver which is null or an object of the class library, and messages which only Base or Behavior answers, as only methods written in COBOL are invoked;
- a name longer than 30 characters, as "The maximum message length is 30 characters" and the pages do not tell what happens to a longer one, or with x"00" in it;
- parameters BY VALUE, or BY CONTENT for `new`;
- `invoke` of an entryCallback with four to nine parameters, as its page says that "The maximum number of parameters that can be passed with the invoke call is three" but lists nine;
- `getParameter` outside the stored parameters;
- `equal` of an entryCallback with a Callback or with a name which differs only by case;
- `finalize` of an entryCallback whose program is executing, as the page tells only that it destroys one "if it is not on the stack";
- `description` of entryCallback, which gives back "a description for this instance" in PIC X(81) (clentr03) and no page tells what it is;
- `prepareToBeSaved` of Callback, "Reset the cache. Not valid on a second run" (clcalb07), as no page tells which cache, nor what a second run is.

Personal COBOL for Windows 1.1 has no entryCallback, and its callback.cbl no `prepareToBeSaved`. These pages are the same in Server Express 2.0 and 4.0 SP2 (clentr03 and clcalb07 also in 5.0 and 5.1), and no other manual here has the class library reference.

ThreadedCallback (`ThreadedCallback is class "mcallbck"`, clmclb00) is refused when a message is sent to it, as "The ThreadedCallback instance starts a new thread for each "invoke" message you send it" (clmclb02) and threads are not executed.

## The ExceptionManager

The ExceptionManager (`Exceptionmanager is class "exptnmgr"`, clexpt00):

- `register` stores a Callback as the exception handler of an object or a class object of a class written in COBOL (clexpt06, 20.2.3);
- `cancel` removes it, giving back 1, or 0 if none was registered (20.2.4), as a PIC 99 COMP-5 item (clexpt01).

`raiseException` (20.2.2), which the page of Base does not list, and `raiseExceptionWithTextCollection` of Base (clbase1n) call the handler registered for the object, or else for its class (20.2.2), with the object, the PIC X(4) COMP-5 exception number and, for the second, null or an OrderedCollection of CharacterArrays, which "is optional" (clexpt06). The INVOKE then gets what the handler gives back and the program goes on after it (20.2.2, 8.3).

- The handler gets these parameters in the order of the class page.
- The tutorial gives the number first (8.3), and the framework chapter and the class page give the object first (20.2.5, clexpt06).

Without a registered handler the system handler gets the exception:

- `getSystemHandler` gives it back (clexpt04), and `setSystemHandler` sets another and gives back the one before (clexpt09).
- Until then it is a Callback for "DefaultHandler" of the ExceptionManager, which is also called when the system handler is null, or when the handler which would be called is "active", as exptnmgr.cbl of Personal COBOL for Windows 1.1 has it.
- That handler "displays the error number and message, then terminates the application" (20.2.2), as "defaultHandler" of base.cbl of that version does: a line with a space, "Exception: 18 not trapped by an instance of the class guard." with the "description" of the object, `Description: "Cannot create instances of NIL" ` with the message of `errorMessage` if there is one, and "Hit enter to terminate program."; it then reads a line and ends the run as STOP RUN does.
- For exception 23 it displays "23 not trapped instance not created".

Refused:

- from it, exception 24, for which it displays items which base.cbl does not describe, numbers which `errorMessage` refuses, and exceptions of class objects and of objects whose class has a "description" of its own;
- a system handler which is no Callback, or is an entryCallback;
- once a program set a system handler of its own, an exception of the class library, whose number no page gives;
- a handler registered only for a class which the class of the object inherits from;
- a second `register` for one object;
- an entryCallback as the handler;
- handlers for objects of the class library, whose exceptions are still not handled.

The messages of exceptions:

- `errorMessage` gives back the message of an exception of the class library in a CharacterArray, as for a number below 10,000 "it looks in the file OOCOBOL.LNG" (clexpt03): the messages are word for word those of set 1 of oocobol.err of Personal COBOL for Windows 1.1 (1996), whose class library is older than that of Server Express 4.0 SP2, numbers 1 to 92, the "approximately ninety exception conditions" (8.1), such as 18, "Cannot create instances of NIL"; for another number below 10,000 no characters, as exptnmgr.cbl of that version gives back.
- `querymessagefile` gives back 0, as "If the file has not been registered, zero is returned" (clexpt05), and none is.

Refused:

- `errorMessage` of numbers from 10,000 on, which are in USERDF.LBR\USER.LNG or in files which were registered, and of numbers below zero, which the pages do not tell of;
- `registermessagefile` and `registermessagestring`, as no page tells how a message file is read, nor which offset or number they give back (clexpt07, clexpt08), and the class library of Personal COBOL for Windows 1.1 does not have them;
- MessageFileHandler (`MessageFileHandler is class "msgfh"`, clmsgf00), all ten methods: `getMessage` reads National Language files (clmsgf04), files .lng which mfmsg makes of a file .err (opfwex), whose format no page describes; without it a MessageFileHandler only holds names, which `getLanguageLibrary` and `getLanguageFilename` give back in objects of a class which no page tells (clmsgf03, clmsgf05). The class library of Personal COBOL for Windows 1.1 does not have it.

## Other classes of the library

The other classes of the library are refused: a message to one which a program names in `CLASS-CONTROL` as `"<file>"` ends the run, as there is no class of that name.

## Run-time routines of the class library

The sources of the class library themselves cannot be run as the library: they call 17 routines `oops...` of the run-time, which no manual names. They stay refused with that reason, and what the methods do is executed from their pages instead.

- Most called: `oopsindexeddataoffset`, `oopsnewindexedinstance`, `oopsallocmemory`, `oopsnewinstance`; also `oopsgrow`, `oopsbecomes`, `oopsshallowcopy` and others (the sources in `reference/micro-focus/personal-cobol-1.1`).
- The GUI classes also need PANELS2.
- Searched: `oops` in all the pages of `reference/micro-focus`, of every product and version; none names any of these routines, and the class library references document only the methods.
