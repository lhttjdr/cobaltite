# When PERFORM, NOT or SET TO TRUE does something unexpected (Micro Focus)

What to change when a program runs in another way than you expect, or stops, because of a rule of Micro Focus for `PERFORM`, class conditions, abbreviated conditions or `SET`.

Related: [the rules, with their pages](../dialects/compatibility/README.md#perform-abbreviated-conditions-and-set-to-true-of-micro-focus) · [when a CALL is refused](calls.md) · [all docs](../README.md)

**With `--dialect MF`, Cobaltite follows the pages of Micro Focus, in `run`, compiled programs and Java.** Other dialects have other rules, so choose the dialect of the compiler for which the program was written. `--dialect GC` keeps a `PERFORM` which was left active too, as cobc 3.2 does; only the count of a `PERFORM … TIMES` which is executed within itself is one for all of them. `--dialect ISO:1985` does as `GC`, as the standard does not define it. With `--rules GC,GC+IBM` and `GC,GC+MVS`, as with `-std=ibm` and `-std=mvs` of cobc 3.2, [the end of any active range comes back](#with-the-rules-of-cobc--stdibm-and--stdmvs), also that of an outer `PERFORM`.

## Who is affected

| The program has | What happens |
| --- | --- |
| A `GO TO` out of the range of a `PERFORM` | [The `PERFORM` stays active](#go-to-out-of-a-perform) |
| A procedure which performs itself | It runs, and each `PERFORM` comes back to its own place |
| `NOT` before `>=`, `<=`, `<>`, `EXCEEDS`, `EQUALS` or `UNEQUAL` in an abbreviated condition | [`NOT` counts for one relation only](#not-in-abbreviated-conditions), also with `--dialect IBM` |
| `SET … TO TRUE` for a `JUSTIFIED` or an edited item | [The literal is placed as by `VALUE`](#set-to-true), also with `--dialect IBM` and `RM` |
| `NUMERIC` of an alphabetic item, or a name of the `CLASS` clause with a numeric item | It is refused before it runs: [what to write instead](#from-the-message-to-the-remedy) |
| `NUMERIC` of a `COMP`, `COMP-5` or `COMP-X` item | It runs, and stops where the value is one which the `PICTURE` cannot have |

## Results of earlier builds and now

These programs ran with an earlier build of Cobaltite and now give another result, stop, or run at last. Compiled programs and Java do the same.

| Program | `--dialect` | Earlier | Now |
| --- | --- | --- | --- |
| A paragraph which performs itself three deep and then displays `B` | MF, GC, ISO:1985 | `B` twice | `B` three times |
| A `PERFORM` left by `GO TO` and executed again; later control comes to its end by `GO TO` or by falling through | MF, GC, ISO:1985 | goes on to the next paragraph | goes back behind the `PERFORM` which was left |
| `O` performs `P`, `P` leaves by `GO TO O`, and `O` comes to its end the second time ([example](#a-perform-within-a-loop-made-by-go-to)) | MF, GC, ISO:1985 | goes back behind `PERFORM O` | goes on to the paragraph after `O` |
| A `PERFORM` left by `GO TO` 10,000,000 times in one run, as in a loop over the records of a large file | MF, GC, ISO:1985 | runs to its end; in Java, ends after some thousands with a stack overflow | stops with the text of error 154; in Java this comes earlier, when a stack of 512 MB is full |
| `PERFORM P 3 TIMES`, where `P` calls a contained program which needs a `GLOBAL` declarative, and that executes the same `PERFORM`; in `run` and compiled programs | all | ends after the first round | is executed three times |
| `ALTER J TO PROCEED TO P2` in a program with a `LOCAL-STORAGE SECTION` which calls itself | MF | the change of one call was seen by the others | each call begins with the GO TO as written, and has its own change behind the inner call |
| The same in an independent segment (50 and above) | MF | the change was lost behind the inner call | it is there |
| `ALTER` in a method, with two `INVOKE`s, in `run` and compiled programs | MF | the change stayed for the next `INVOKE` | each `INVOKE` begins with the GO TO as written. Keep the state in an item of the object |
| `ALTER` in a program with `RECURSIVE`, or in a method | IBM | it ran | refused before the run: `not supported: ALTER in R, which is RECURSIVE, …`; [what to do](#an-alter-which-ibm-refuses) |
| A `RECURSIVE` program, one with a `LOCAL-STORAGE SECTION`, or a method, which calls itself without end | all | crashes when the memory or the stack is full | stops, and the message has the name of the program |
| `IF A = 9 OR NOT >= 5 OR 3`, where `A` is 5 | MF, IBM | false | true |
| `IF A NOT >= 5 OR 3`, where `A` is 5 | MF, IBM | false | true |
| `IF A = 9 OR NOT EXCEEDS 4 OR 3`, where `A` is 5; also `NOT EQUALS 5 OR 5`, `NOT UNEQUAL TO 7 OR 3`, `NOT <> 7 OR 3` | MF, IBM | false | true |
| `SET XA TO TRUE`, where `X` is `PIC X(3) JUSTIFIED` and `XA` is `VALUE "A"` | MF, IBM, RM | `[  A]` | `[A  ]` |
| `SET E7 TO TRUE`, where `E` is `PIC ZZ9` and `E7` is `VALUE "7"` | MF, IBM, RM | `[  7]` | `[7  ]` |
| `SET EZ TO TRUE`, where `E` is `PIC ZZ9` and `EZ` is `VALUE ZERO` | MF, IBM, RM | `[  0]`, and `IF EZ` is false | `[000]`, and `IF EZ` is true |
| `SET EF TO FALSE`, where `E` is `PIC ZZ9` and `EF` is `VALUE 5 FALSE ZERO` | MF, IBM, RM, GC | refused | `[000]`; `[  0]` with GC |
| `SET E0 TO TRUE`, where `E` is `PIC ZZ9 BLANK WHEN ZERO` and `E0` is `VALUE 0` | MF | spaces | refused before it runs (`UDT061`) |
| `IF G ALPHABETIC`, where the group `G` has the length 0 | MF | true | stops there (`UDT060`) |
| `$SET OLDNEXTSENTENCE` between two statements | MF | refused | `NEXT SENTENCE` after it does what `CONTINUE` does |
| `OLDNEXTSENTENCE` before the program, in Java, also for `NEXT SENTENCE` in a `WHEN` of `SEARCH` | MF | goes to the next sentence | does what `CONTINUE` does, as in `run` and compiled programs |
| `ADD 1 TO A`, where `A` is `PIC 9(3) BLANK WHEN ZERO` and so numeric-edited (HRLHLHPDF404) | all | `run` refused it, `cobaltite check` said nothing | `check` reports `A is numeric-edited, so it cannot be used in arithmetic` |
| `IF N NUMERIC`, where `N` is alphabetic, `PIC A(2)` | MF | tests the characters | refused before it runs (HRLHLHPDF60H) |
| `IF N IS HEX`, where `HEX` is a name of the `CLASS` clause and `N` is `PIC 9(2)` | MF | tests the characters | refused before it runs (HRLHLHPDF60H) |
| `IF B NUMERIC`, where `B` is `COMP`, `COMP-5` or `COMP-X` | MF | refused | true; stops there if the value is one which the `PICTURE` cannot have (`UDT068`) |
| `WHEN NUMERIC`, `WHEN NOT ALPHABETIC`, `WHEN IS HEX` | MF | refused | tests the subject of `EVALUATE` |
| `WHEN KANJI` or `WHEN DBCS`, where that is the name of an item | MF, IBM | compares with the item | refused before it runs: Micro Focus (HRLHLHARES01U005) and IBM (Enterprise COBOL 6.4 Language Reference, pp. 765, 769) reserve these words. Give the item another name |
| `WHEN JAPANESE`, where that is the name of an item | MF | compares with the item | refused before it runs: Micro Focus reserves this word (HRLHLHARES01U005). Give the item another name |
| `SET YES TO FALSE`, where `YES` is `VALUE "Y" FALSE "N"` | MF, IBM, RM | refused | `N` |
| In Java: `EXIT SECTION` with more of the section after it, `GO TO` without a name, `PERFORM-TYPE` other than `"MF"` | MF | refused | as in `run` |
| In Java: `EXIT SECTION` in the last paragraph of a section, where a `PERFORM` of that paragraph, or a `PERFORM … THRU` which ends with it, executes it | all | comes back to that `PERFORM` | goes on behind the section, as in `run`: only a `PERFORM` of the section comes back there |

The first, second, fourth and fifth row are also for `--rules GC,GC+IBM` and `GC,GC+MVS`. This one is only for those two:

| Program | Earlier | Now |
| --- | --- | --- |
| An inner `PERFORM` was left by `GO TO`, or has a range which goes further, and control comes to the end of an outer one ([example](#with-the-rules-of-cobc--stdibm-and--stdmvs)) | goes on to the next paragraph | goes back behind the outer `PERFORM` |

For the row of `ADD`, calculate in a numeric item and move the result: `ADD 1 TO N` `MOVE N TO A`. To have the earlier result of the first `SET`, write `MOVE "A" TO X`. For `NOT`, write the condition in full. For a `PERFORM` which is left, [end its range](#go-to-out-of-a-perform); that also keeps a long run from the error 154.

## From the message to the remedy

| The message has | What to do |
| --- | --- |
| `PERFORM nested too deeply: 10000000 of them have not come back; …`, in Java `PERFORM or CALL nested too deeply: …` | [End the range](#go-to-out-of-a-perform) instead of leaving it by `GO TO` |
| `… is called again before it came back, and there is no room for one more call: …` | The program calls itself without end, or very deep: look at the condition which ends it, and at [how deep calls can go](#how-deep-calls-can-go) |
| `not supported: SET of a condition-name of …, which has BLANK WHEN ZERO, with the numeric literal 0 (UDT061 …` | [Move the value, or set the point](#set-to-true) |
| `not supported: a class condition for …, a group which has the length 0 (UDT060 …` | Test first that the group is not empty: `IF N > 0 AND G ALPHABETIC`, where `N` is the item after `DEPENDING ON`. There is no setting, as two pages of Micro Focus contradict each other |
| `N cannot have this class condition`, for `NUMERIC` of an alphabetic item | Test the same characters as an alphanumeric item: `IF N(1:2) NUMERIC`, with the length of `N` |
| `N cannot have this class condition`, for a class-name with a numeric item | `NUMERIC` tests the digits. For another class, test an alphanumeric item which redefines `N` |
| `not supported: … tested for the class NUMERIC, with a value which its PICTURE cannot have (UDT068 …` | Compare the number with its limits instead, `IF B > 9999`, or accept it as numeric with `--unspecified UDT068=unguaranteed` |
| `not supported: a class condition for the function which is the subject of this WHEN` | Move the value of the function to an item, and write that after `EVALUATE` |
| `YES has no FALSE phrase in its VALUE clause, and cannot be set to FALSE` | Add the phrase, `88 YES VALUE "Y" FALSE "N".`, or move the value |
| `not supported in Java: a PERFORM which comes back after the one it was executed in, with PERFORM-TYPE other than "MF"` | Run the program with `cobaltite run` or `compile`, or do not leave the `PERFORM` by `GO TO` |
| `not supported in Java yet: PERFORM-TYPE other than "MF" in a program with …` | Run it with `cobaltite run` or `compile`: with `DECLARATIVES`, `ENTRY` or parameterized sections Java has only `PERFORM-TYPE"MF"` |
| `not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). …`, or `ALTER in a method, as …` | [Write `GO TO … DEPENDING ON` with an item of `LOCAL-STORAGE`, or an `IF`](#an-alter-which-ibm-refuses) |

## GO TO out of a PERFORM

The end of a range is recognised only for the `PERFORM` which was executed last and has not come back. After a `GO TO` out of `CHECK-N`, the end of `STEP-1-EXIT` is therefore not recognised here: control goes on into `CHECK-N`, and the program displays `OK`, `CHECKED` and `BACK`.

```cobol
       PROGRAM-ID. STEPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM STEP-1 THRU STEP-1-EXIT
           DISPLAY 'BACK'
           STOP RUN.
       STEP-1.
           PERFORM CHECK-N
           DISPLAY 'CHECKED'.
       STEP-1-EXIT.
           EXIT.
       CHECK-N.
           ADD 1 TO N
           IF N = 1 GO TO STEP-1-EXIT.
           DISPLAY 'OK'.
```

Let each range end by itself, and test afterwards what it found. This program displays only `BACK`:

```cobol
       PROGRAM-ID. STEPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM STEP-1 THRU STEP-1-EXIT
           DISPLAY 'BACK'
           STOP RUN.
       STEP-1.
           PERFORM CHECK-N THRU CHECK-N-EXIT
           IF N = 1 GO TO STEP-1-EXIT.
           DISPLAY 'CHECKED'.
       STEP-1-EXIT.
           EXIT.
       CHECK-N.
           ADD 1 TO N
           IF N = 1 GO TO CHECK-N-EXIT.
           DISPLAY 'OK'.
       CHECK-N-EXIT.
           EXIT.
```

### A PERFORM within a loop made by GO TO

Here `P` is left by `GO TO O` the first time. The second `PERFORM P` comes back, but the first one is still active when `O` ends, so its end is not recognised: the program displays `O` and `N`, never `BACK`.

```cobol
       PROGRAM-ID. AGAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM O
           DISPLAY 'BACK'
           STOP RUN.
       O.
           ADD 1 TO I
           PERFORM P
           DISPLAY 'O'.
       N.
           DISPLAY 'N'
           STOP RUN.
       P.
           IF I = 1 GO TO O.
```

Write the loop without the `GO TO`. This program displays `O` and `BACK`:

```cobol
       PROGRAM-ID. AGAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM O
           DISPLAY 'BACK'
           STOP RUN.
       O.
           PERFORM WITH TEST AFTER UNTIL I > 1
               ADD 1 TO I
               PERFORM P
           END-PERFORM
           DISPLAY 'O'.
       N.
           DISPLAY 'N'
           STOP RUN.
       P.
           CONTINUE.
```

### With the rules of cobc -std=ibm and -std=mvs

With `--rules GC,GC+IBM` and `GC,GC+MVS` the end of the range of every active `PERFORM` is recognised: control goes back behind the last one which ends there, and those executed after it are ended. So the first example above displays only `BACK`, and the one with `GO TO O` displays `O` and `BACK`. The end of a section and that of its last paragraph are two places.

- A `SORT` whose procedure comes to the end of an outer `PERFORM` is ended with it. The same `SORT` executed again stops with `… is sorted again before that came to its end`.
- A `GLOBAL` declarative which is executed for a contained program has the `PERFORM`s of its own. One which was active when that program was called does not come back in it.
- `EXIT SECTION` goes to the end of the section, not to that of its last paragraph: a `PERFORM` of that paragraph does not come back there.
- `GO TO` out of the `DECLARATIVES`, `RECURSIVE` and `XML PARSE` are refused before the program runs, as with `--dialect GC`.

## How deep calls can go

**There is no fixed number of calls: the run ends when the calls which have not come back leave no room for one more.** Micro Focus names only the stack space of the operating system as the limit (prlimi of Server Express 2.0, 4.1.2).

| Way | Limit | To have more |
| --- | --- | --- |
| `cobaltite run` | 1 GiB for all calls which have not come back. A repeated call of a program with a `LOCAL-STORAGE SECTION` takes as much as its `LOCAL-STORAGE`, its indexes and what its statements keep | no setting |
| compiled | the stack, at most 1 GiB of it | `ulimit -s` on Linux and macOS, up to 1 GiB; a larger value or `unlimited` gives no more |
| compiled | 1 GiB of `LOCAL-STORAGE`, its indexes and what its statements keep for the open calls of one program | no setting |
| Java | a stack of 512 MB | no setting |
| Java | the heap, which has the `LOCAL-STORAGE` of each call | `java -Xmx…` |

Where there is no setting, make the `LOCAL-STORAGE` smaller or use a loop instead of the call.

## NOT in abbreviated conditions

`NOT` is part of the operator only before `GREATER`, `>`, `LESS`, `<`, `EQUAL` and `=`. Write the condition in full if another meaning is wanted.

| Written | Means |
| --- | --- |
| `A = 9 OR NOT >= 5 OR 3` | `A = 9 OR NOT (A >= 5) OR A >= 3` |
| `A NOT >= 5 OR 3` | `NOT (A >= 5) OR A >= 3` |
| `A = 9 OR NOT EXCEEDS 4 OR 3` | `A = 9 OR NOT (A > 4) OR A > 3` |
| `A = 9 OR NOT > 5 OR 3` | `A = 9 OR NOT (A > 5) OR NOT (A > 3)` |

## SET TO TRUE

The literal of the condition-name is placed as a `VALUE` clause places it: from the left in a `JUSTIFIED` item, and without editing in an edited one. A numeric literal is edited, the word `ZERO` is not: it gives `000` in `PIC ZZ9`. `SET … TO FALSE` places the literal after `FALSE` in the same way. To have the value justified or edited, write a `MOVE` instead.

The numeric literal 0 for an item with `BLANK WHEN ZERO` is refused by default, as the page does not tell whether the item then has zeros or spaces ([UDT061](../unspecified-behaviour.md#registered-points)).

- Best: `MOVE 0 TO` the item, which gives spaces.
- To have spaces without changing the source, with a warning and without a guarantee that Micro Focus does the same:

```sh
cobaltite run --dialect MF --unspecified UDT061=unguaranteed PROG.cbl
```

In a project, `cobaltite.toml` has it:

```toml
[unspecified]
rules = { UDT061 = "unguaranteed" }
```

## An ALTER which IBM refuses

**IBM refuses `ALTER` in a program with `RECURSIVE` and in a method.** Its page says: "Do not use the ALTER statement in programs that have the RECURSIVE attribute, in methods, or in programs compiled with the THREAD option" (Enterprise COBOL 6.4 Language Reference, p. 317). Cobaltite refuses it before anything runs, in `run`, compiled programs, Java and `check --for`:

```
not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF
```

The program of CTL-411 before, which is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. R IS RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           PERFORM J THRU PX
           ALTER J TO PROCEED TO P2
           GOBACK.
       J.
           GO TO P1.
       P1.
           DISPLAY "P1" GO TO PX.
       P2.
           DISPLAY "P2".
       PX.
           EXIT.
       END PROGRAM R.
```

And after, with `GO TO P1 P2 P3 DEPENDING ON W` with `01 W PIC 9 VALUE 1.` in `LOCAL-STORAGE` (`MOVE 2 TO W` in place of the `ALTER`):

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. R.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 W PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           ADD 1 TO D
           MOVE D TO W
           GO TO P1 P2 P3 DEPENDING ON W
           GOBACK.
       P1.
           DISPLAY "P1" GOBACK.
       P2.
           DISPLAY "P2" GOBACK.
       P3.
           DISPLAY "P3" GOBACK.
       END PROGRAM R.
```

It runs with status 0 and shows `P1`.
