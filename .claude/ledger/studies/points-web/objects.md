# T1208, group `objects`: 84 points of the Micro Focus class library (2026-12-30)

Settled 23 (2 by results which others printed, 21 by the 1996 class-library source), narrowed 14, open 47.

- The web has almost nothing on these classes: two printed results settle UOO006 and UOO108. The rest comes from reading the source of Personal COBOL for Windows 1.1 (1996, `reference/micro-focus/personal-cobol-1.1`, "PCW" below) again, for which `.claude/rules/evidence.md` says it counts where Server Express 4.0 SP2 is silent. The `searched` lines of most of these points do not name it.
- Some were refused although the source was known (UOO029, 033, 080, 093, 099 name it in the toml, a comment or the guide). They are a decision of the PM, not a new find.
- Exceptions: without a handler the system handler ends the run, so "exception n" is the visible result. Numbers and texts: oocobol.err.
- Nothing was run here; what the source does is read, not measured.

## 0. Not in the list, but larger than any point: the text of the system exception handler

Cobaltite prints the text of base.cbl of 1996 (`crates/cobaltite-runtime/src/objects.rs:6390-6416`): `Exception: 18 not trapped by ….` … `Hit enter to terminate program.` Two published runs of later products print another one:

| Where | Product | Printed |
| --- | --- | --- |
| comp.lang.cobol, 2003-07-10, https://groups.google.com/g/comp.lang.cobol/c/1JqibCyBMik | Net Express 4.0, Windows 2000 | `Exception 65537 not trapped by the class oleexceptionmanager.` / `Description: "Server defined OLE exception"` / `(80020009): MAPI Failure: valid session ID does not exist` / `Hit T to terminate program. Hit any other key to continue.` |
| gennard.net, 2009-11-03, http://www.gennard.net/blog/2009/11/object-coboljava-default-exception-handler/ (author: "our compiler (Micro Focus COBOL compiler that is)") | not named; refers to Studio Enterprise 6.0 | "display something similar to": `Exception 65537 not trapped by the class javaexceptionmanager.` / `Description: "Java exception"` / `Test error` / `Hit T to terminate program. Hit any other key to continue.`, twice in one run |

- No colon after `Exception`, the added texts follow the description, and any key but T goes on: both runs show a second exception afterwards.
- Against it: opfwex of Server Express 4.0 SP2, the handler "displays the exception number and error message, then terminates the application". A page wins, so ending the run stays; the words of the message have no page.
- Both are Windows or unnamed products; no run of Server Express on UNIX was found. Needs a task.

## 1a. Settled by a printed result

| Code | What holds | Evidence | Against it | Value | Effect on programs |
| --- | --- | --- | --- | --- | --- |
| UOO006 | The class library names a class by its CLASS-ID in lower case, not by its file | gennard.net as above: the program has `JavaExceptionManager is class "javaexpt"`, printed is `the class javaexceptionmanager`. The same file name in dijafc of Server Express 4.0 SP2. Second run: `oleexceptionmanager` (Net Express 4.0) | none. The CLASS-ID line of the vendor's class is not public: what is shown is that it is not the file name | CLASS-ID, lower case | `className`, `description`, `display` of such classes run |
| UOO108 | A full OrderedCollection grows to (capacity + 10) × 2 | comp.lang.cobol, J. Gavan, 2011-11-09, https://groups.google.com/g/comp.lang.cobol/c/0Cr04goVPNY, TestSize.cbl, whole program: size 0, 17000 times `add`: "Size : 17000 Capacity : 20460"; made with 17000: "Capacity : 17000". By the rule 0, 20, 60, 140, 300, 620, 1260, 2540, 5100, 10220, 20460: equal. Same rule in `grow`, sequence.cbl:598 | none. The post does not name the version; the author uses Net Express elsewhere | that rule, when `add` finds it full; `clear` keeps the capacity (cldyar09) | `capacity` and `clear` after growth run. After `removeFirst` the source first moves elements (`makeRoomAtEnd`), so count free places at the front too |

## 1b. Settled by the 1996 source

| Code | What holds (value to take) | Source |
| --- | --- | --- |
| UOO105 | `growTo` gives back the collection itself. TestSize.cbl above uses it so: `"growTo" using NewValue returning os-CurrentCollection`, then `size` and `at` of it | sequence.cbl:637, `set defaultreturn to self` |
| UOO002, UOO003 | `doesNotUnderstand` gets the parameters of the message which was not understood (the source takes seven) and its RETURNING item: a delegate gets both passed on. What the method does not set stays as it was | base.cbl:390, `using p1 … p7 returning result` |
| UOO005 | `setDelegate` with null: the object is as one without a delegate | base.cbl:734; delegate.cbl stores null, `doesNotUnderstand` tests `aDelegate = null` |
| UOO008 | `getParameter` beyond: exception 17, "Parameters index out of range" (source of Callback; there was no entryCallback yet) | callback.cbl:321 |
| UOO011 | a second `register` replaces the handler | exptnmgr.cbl:317, `atPut`; dictinry.cbl:451 sets the data of a key which is there |
| UOO028, UOO099 | another object gets "template", which Base does not have: exception 24 | collectn.cbl:30, 283; arrayed.cbl:34 |
| UOO029 | identity of data: their bytes are compared; an IdentitySet starts at the "hash" of the template | sequence.cbl:141; iset.cbl:25, 64 |
| UOO033 | `withDo` passes each element whole; `at` fills an area which the other collection allocated for its own length | sequence.cbl:1400 |
| UOO048 | `getFileName` gives a CharacterArray, the name up to its first space | behavior.cbl:485 |
| UOO070 | `at` of a string moves one byte; the bytes after it in the item stay | array.cbl:35, stride 1 (chararry.cbl:200) |
| UOO080 | `remove` of a Bag without the element: exception 12, "The element searched for does not exist"; `removeAll` sends `remove` for each | bag.cbl:351; collectn.cbl:443 |
| UOO083 | another template object, also of the same class and size: exception 10, "Collections are incompatible" | collectn.cbl:283; base.cbl:1015 |
| UOO084 | `firstIndexOf`, `lastIndexOf`, `firstIndexOfIdentity`, `replaceAll`: toIndex beyond the size counts as the size, fromIndex after toIndex finds nothing (0), fromIndex below 1: exception 3, "Subscript out of range", if it gets there (by identity: no exception). `copyFromTo` of an OrderedCollection beyond: exception 3; of an Array beyond the end: exception 4; toIndex = fromIndex - 1: an empty one; less: exception 33 | sequence.cbl:224, 350, 389, 429, 465, 722; dynarray.cbl:566 |
| UOO086 | `isat`, `removeAtIndex`: exception 3. `isatIdentity`: 0. `indexOfSubCollection` from beyond: 0, from below 1: exception 3. `insertAllAfter` beyond: exception 4 of an Array, 3 of an OrderedCollection | dynarray.cbl:316, 362, 898; sequence.cbl:141, 266, 1475; ordrdcll.cbl:302 |
| UOO087 | `indexOfSubCollection` with a Bag or set of the same template gets no "at": exception 24. `copyReplace` with one adds its elements by `do`: their order stays open | sequence.cbl:266; dynarray.cbl:648 |
| UOO088 | an empty collection to look for: exception 11, "Cannot search for an empty collection", in both methods | sequence.cbl:266; dynarray.cbl:601 |
| UOO093 | OrderedCollection: the next search starts one place after the last find, so each overlapping occurrence is replaced and nothing is copied between them ("aaa", "aa" to "x": "xx") | dynarray.cbl:601 |
| UOO110 | `replaceAll` of a SortedCollection: exception 16, "Class should not implement this method", if the element is there; else nothing | sequence.cbl:429; srtdclln.cbl:170 |
| UOO114 | `minus` sends "includes" to the argument: its comparison counts | valueset.cbl:644 |

## 1c. Narrowed

| Code | What is known now | What stays open |
| --- | --- | --- |
| UOO069 | Asking for the length of the whole field after `MOVE SPACES` is the usual way: Rocket's sample CustGrid/CUSTSBAR.CBL:444 (256 bytes; github.com/RocketSoftwareCOBOLandMainframe/DialogSystem-Samples, a84d183, 2025-07-02), and Gavan's code (20 bytes after `trimblanks`, 0Cr04goVPNY; also 3IL3O5KDGHc). So it raises no exception | A use, not a result: whether it leaves the rest or fills it with spaces. The same where the item holds spaces before: run it there, refuse else |
| UOO101 | `first` and `last` of an empty collection: exception 3 (sequence.cbl:206, 332, `at` 1 or 0) | `AsSeparatedString` of an empty one: the source subtracts below zero |
| UOO007 | PCW keeps up to 79 characters and names a longer one "CallbackMethodNameTooLong" (callback.cbl:122) | clcalb00 says 30 later, not what a longer one does |
| UOO012 | An extension is "a class program" which a `CALL` loads (opexcl of Server Express 2.0, not in the `searched` line); the PROCEDURE DIVISION of a class is "class initialization code" (opclap) | that the `CALL` executes it is a conclusion, not a sentence |
| UOO026 | Places which `growTo` or `grow` added hold low-values, for objects null (sequence.cbl:598, 637) | places of a new Array: the source sets none, the run-time makes them |
| UOO037 | Folding is `CBL_TOUPPER` and `CBL_TOLOWER` (chararry.cbl:656, 744): the rule of these routines | that rule itself for bytes from x"80" |
| UOO046 | Trace: `OOSW=+t`, ASCII file `trace.log`, columns listed (optrbl of Server Express 4.0 SP2, not in the `searched` line) | whether `setTraceLevel` writes the same file, and the exact line |
| UOO050 | `handlefromfilename` CALLs the file, so loads it, then gives its class object (behavior.cbl:533) | a file without that class; `…AndClassName` |
| UOO071 | PCW, `indexOfSubCollection`: from beyond: 0; below 1: exception 3; empty: exception 11 (inherited, sequence.cbl:266) | the later library has methods of its own for strings (clchar13) |
| UOO072 | PCW, as `copyFromTo` of an Array under UOO084 (inherited) | the same (its own page in 4.0 SP2) |
| UOO075 | `equal` of a CharacterArray sends "sizeInBytes" and "getValue" (chararry.cbl:931): a class without "getValue" gives exception 24, one with it is compared | cobolpicx and ByteArray |
| UOO115 | above `maximumSize` (8, or 256 MB for cobolpicx): exception 30, "Size specified for new class is too large" (intrnsic.cbl:31) | zero and below: no check in the source |
| UOO116 | the size of an object part is that of an object reference, 4 (associtn.cbl:125, 145); `getkey`, `getData` give the reference | the "getValue" of the whole |
| UOO130 | no message found: a CharacterArray of length 0 (exptnmgr.cbl:103); a registered text is shown after `Description:` (section 0) | reading the files .lng |

## 2. Still open

- Undefined by the page itself: UOO001, 036, 052, 078.
- Only the run-time knows (`oops…` routines): UOO030, 031 (hash of Base is the object handle, base.cbl:514), 047, 049, 051, 053 to 058, 120.
- No source of 1996 and nothing on the web: UOO009, 010 (entryCallback), 040 to 045, 059, 066 to 068, 079, 124 to 129 (Filename), 132.
- Source and page do not settle it: UOO004 (opexcl: "the same as if you had changed and recompiled class A"), 038, 039, 060, 064, 065, 073, 077, 118, 131, 133.

**Reach.** Usual: UOO002, 003, 006, 012, 026, 069, 080, 084, 086, 101, 108 (searched deeply). Seldom: UOO004, 005, 007, 008, 011, 028, 039, 046, 048, 060, 070 to 072, 075, 083, 087, 088, 105, 110, 114, 124 to 130 (once each or together). The others hardly: only the source and what other searches brought.

**Searched**: WebSearch, 18 queries (English; Japanese 2; Chinese 1). comp.lang.cobol: about 40 queries, 165 threads read by word. GitHub code search, 7 queries: Rocket's samples (35 programs use the library, none with output) and no other program with results. gennard.net; typewritten.org (Object COBOL 4.1.10 for DG/UX: features, readme); REUZE 6.0d on microfocus.com, 12 chapters compared with Server Express 4.0 SP2: nothing new on these points. The 478 threads on disk: 3 name the class library, none has a result.

**Did not answer**: Google Groups (captcha after these queries), web.archive.org (429), community.rocketsoftware.com and coderanch.com (403), community.opentext.com (bot check), amc.rocketsoftware.co.jp (certificate not verified; not switched off), epq.com.co (none), microfocus.com for books other than REUZE 6.0d (404). Each was left there.

**Read later (T1222, 2026-12-30)**, RC on community.rocketsoftware.com by number:

- **Section 0, two more printed texts of the system exception handler:** 14313 (2021-07-02, tagged Net Express, version not told; statements shown): `Exception 65540 not trapped by the class oleexceptionmanage` / `Description: "OLE Name not found"` / `(80020006): Unknown name.` / `Hit T to terminate program. Hit any other key to continue.` 21709 (KB 5008, Net Express Application Server; no program): `Exception 65538 not trapped by the class javaexceptionmanager.` / `Description: "Java runtime exception"` / `Unable to load class: …`. Four sources now agree against the text of 1996 which we print; both are Windows again.
- UOO006: `javaexceptionmanager` again. UOO130: nothing on `errorMessage`; the descriptions of 65538 and 65540 are above.
- 12638 (KB 14174): a program without its output. 8466 (KB 5411) and 14313: a method whose name begins with Get is taken for a property unless `olesup "setDispatchType"` comes first. 22793 (2018-02-22, Visual COBOL): INVOKE on an object already finalized: `error code: 240 … Object reference not valid`; UOO060 stays open (it is no NilObject).

**To read later** (other sites)

- https://community.opentext.com/communityteam/archives/archive-amc/cobol/netexservex/w/tips/22366/demo---exception-handling-in-an-ole-environment (section 0); …/tips/28932/does-cobol-support-dynamic-arrays (UOO036)
- https://community.microfocus.com/cobol/netexservex/w/tips/32225/how-can-you-tell-what-class-a-object-reference-variable-is (UOO131)

## 3. Text for `docs/evidence/micro-focus.md`

> ## Micro Focus: the class library in published runs
>
> Two published runs tell something on the class library (searched 2026-12-30: web in English, Japanese and Chinese, 165 threads of comp.lang.cobol, GitHub).
>
> - The name of a class is that of its CLASS-ID in lower case: `the class javaexceptionmanager` for the file "javaexpt" (gennard.net, 2009-11-03).
> - An OrderedCollection made with size 0 has the capacity 20460 after 17000 `add` (comp.lang.cobol, 0Cr04goVPNY, 2011-11-09), which is (capacity + 10) × 2 at each growth, as `grow` of sequence.cbl of Personal COBOL for Windows 1.1.
> - The system exception handler prints `Exception 65537 not trapped by the class …`, the description, and "Hit T to terminate program. Hit any other key to continue." (Net Express 4.0, comp.lang.cobol, 1JqibCyBMik, 2003-07-10; gennard.net).
> - Rocket's sample CUSTSBAR.CBL asks `getValueWithSize` for the length of the whole field after `MOVE SPACES`; it shows no result.
> - Not found: any run with Filename, the spies and signals, `becomes`, entryCallback, or messages to a null object reference.
