# IBM MQ: the bytes which a CALL uses

Calls of the MQI which the mode "ibm-mq" of `[mq]` makes. For users: [docs/execution/communication.md](../docs/execution/communication.md#ibm-mq-the-mode-ibm-mq). Cases: [cases/mqi.tsv](cases/mqi.tsv).

Sources: MQ94 is IBM MQ 9.4 Developing Applications Reference, REF is IBM MQ 9.4 Reference. The numbers are printed pages.

## Purpose and limits

**A CALL of the MQI asks for the bytes which its page tells the program to fill, and for no others. Exactly what the client writes becomes known; every other byte stays as it was. Every byte is asked for before the client is called.** It is the rule of the library routines and of [DL/I](dli.md#the-bytes-which-a-call-uses), with the same accessor.

"Asked for" means known (`Unknown`, as new memory of `CBL_ALLOC_MEM`) and not undefined (`Marks`, as the rest of a record after a shorter READ). A byte which is not ends the run at the CALL with the words which each use has: `<item> is used, but …`.

- It holds for `run` and compiled programs. Java refuses `[mq]`.
- `check`, `lint` and the graph look at the whole argument, not yet at the bytes of a call (LKP-150 to 153, DFL-830 to 834).
- What a call does, the versions of the structures and the order of the bytes are in communication.md and stay as they are.

## Parts

| Part | What it has |
| --- | --- |
| `crates/cobaltite-description/src/mq.rs` | `asks_itself`; the trait `Arguments`; `Layout` with its fields; `execute` |
| `crates/cobaltite-interp/src/mq.rs`, `crates/cobaltite-native/src/args.rs` | the two `Args`: how the bytes are asked for and put. OpenTP1 has the same `Args` and uses only what it uses now |
| `crates/cobaltite-interp/src/library.rs`, `crates/cobaltite-native/src/library.rs`, `crates/cobaltite-llvm/src/emit/library.rs` | whether a CALL is one of a routine which asks itself |

### Which call it holds for

`asks_itself(name, description) -> bool` in `mq.rs`: `call(name)` is `Some`, the description has `mq`, and no entry of `[[calls]]` has the name (`trim`, `eq_ignore_ascii_case`). One function for the look before the CALL and for the CALL, so that they cannot differ:

| Who asks | How |
| --- | --- |
| `Machine::is_routine`, `cbl_calls_routine` | in the branch where `executed(..)` is `None`, joined by "or", as `asks_for_dli` |
| `Machine::call_mq`, `cbl_is_mq_call` | in place of their own three conditions |
| `can_call_routine` of the compiler | cannot know the description: for a literal `cobaltite_native::mq::call(n).is_some()`, joined by "or" |

- A program, an entry point or a class extension of that name is called in place of the MQI, and its arguments are looked at whole: `finds_routine` and `is_no_program` ask that before (MQI-034).
- What follows from "is a routine" needs no line here: nothing is forgotten in advance (`forget_called`), and what is behind an argument in its record is not asked for (`check_behind_answered`; `cbl_answered`, which asks `cbl_calls_routine`).
- A call which the mode refuses (`refused`) is such a routine too. `execute` refuses it before it asks for a byte.
- `look_for_arguments` stays: while some byte is not known, each argument has to be there before the call (CHK-137, 149). It asks for the place only.

## The accessor

`Arguments` loses `bytes(i)`, which gave the whole argument; `WholeArguments` has it, for OpenTP1 alone, whose arguments are looked at before the CALL. `Arguments` has:

| Method | What |
| --- | --- |
| `is_long(i) -> Result<(), String>` | that the item is binary of 4 bytes, with the words of today, **without reading it**. The loop at the start of `execute` asks this for each MQLONG, outputs too |
| `long(i)` | as now, but its 4 bytes are asked for |
| `size(i) -> Result<usize, String>` | how many bytes the argument has to the end of its record, without reading them |
| `bytes_at(i, from, count, name) -> Result<Vec<u8>, String>` | these bytes, asked for. `count` 0: nothing is asked. More than there are: the message of `set_bytes` |
| `known_at(i, from, count) -> Result<Option<Vec<u8>>, String>` | these bytes, or `None` if one of them is not known or undefined, or has a mark whose use is only told, as what INITIALIZE passed over |
| `set_long`, `set_bytes` | as now, and then `defines` for exactly the bytes put |

- `run`: `Machine::argument_bytes(range, name)`; `known_at` with `unknown.first` and `Marks::has_any`; `self.m.defines(&range)`. Compiled programs: `ctx.undefined.argument_bytes(ptr, count, name, policy)`, `ctx.undefined.defines(ptr, len)`.
- `name` is the argument, or for a field of a structure `<field> of <argument>`: `ReplyToQ of MD is used, but …`. A user has to know which of its fields it is.

## The fields of a structure

`Layout` gets `fields: &[Field]`, all of the structure without a gap, `Field { name, at, len, input }`. `longs` and `longs64` stay. `input` is one of these, asked with the options of the call:

```rust
pub enum Input { Always, Never, With(fn(&Used) -> bool) }
/// What the call uses beside the structure: its name, the Options of MQOPEN, and of MQPMO or MQGMO, and MatchOptions.
pub struct Used { call: &'static str, open: i32, options: i32, matches: i32 }
```

**Never or not now means: the page says that the field is output, ignored, or that its value is not significant.** A field about which the page says nothing of this kind is `Always`. `matches` is MatchOptions; in an MQGMO of version 1 it is MQMO_MATCH_MSG_ID + MQMO_MATCH_CORREL_ID (3), and with MQGMO_MSG_UNDER_CURSOR (256) or MQGMO_BROWSE_MSG_UNDER_CURSOR (2048) it is 0 (MQ94 355, 356).

| Structure | Fields | Input | MQ94 |
| --- | --- | --- | --- |
| MQOD version 1 | StrucId, Version, ObjectType, ObjectName, ObjectQMgrName (0 to 107) | always | 444 to 446 |
| | DynamicQName (108, 48) | MQOPEN; not MQPUT1, "because it cannot use model queues" (Developing Applications 832). For MQOPEN only the queue manager knows whether the name is one of a model queue, so it is asked for | 446 |
| | AlternateUserId (156, 12) | with MQOO_ALTERNATE_USER_AUTHORITY (4096) for MQOPEN, MQPMO_ALTERNATE_USER_AUTHORITY (4096) for MQPUT1 | 447 |
| MQPMO version 1 | StrucId, Version, Options (0 to 11) | always | 464 to 471 |
| | Timeout (12) | never: "its value is not significant" | 472 |
| | Context (16) | with MQPMO_PASS_IDENTITY_CONTEXT (256) or MQPMO_PASS_ALL_CONTEXT (512) | 472 |
| | the three counts (20, 24, 28), ResolvedQName (32, 48), ResolvedQMgrName (80, 48) | never | 472, 473 |
| MQGMO | StrucId, Version, Options (0 to 11) | always | 339 to 353 |
| | WaitInterval (12) | with MQGMO_WAIT (1) or MQGMO_SET_SIGNAL (8) | 353, 354 |
| | Signal1, Signal2 (16, 20) | never: not on z/OS "its value is not significant", and the mode has the client of Linux | 354 |
| | ResolvedQName (24, 48) | never | 354 |
| version 2 | MatchOptions (72) | not with MQGMO_MSG_UNDER_CURSOR or MQGMO_BROWSE_MSG_UNDER_CURSOR | 355 |
| | GroupStatus, SegmentStatus, Segmentation (76, 77, 78) | never | 357 |
| | Reserved1 (79) | always | 357 |
| version 3 | MsgToken (80, 16) | with MQMO_MATCH_MSG_TOKEN (32) in `matches` | 356, 358 |
| | ReturnedLength (96) | never | 358 |
| version 4 | Reserved2 (100), MsgHandle (104, 8) | always: the mode refuses a handle which is not MQHM_NONE | 359 |
| MQMD, MQPUT and MQPUT1 | 0 to 47 StrucId to Persistence, 100 to 195 ReplyToQ and ReplyToQMgr | always | 391 to 414 |
| | MsgId (48, 24) | not with MQPMO_NEW_MSG_ID (64): "The queue manager replaces the contents of the MsgId field" | 409, 467 |
| | CorrelId (72, 24) | not with MQPMO_NEW_CORREL_ID (128), the same | 411, 467 |
| | BackoutCount (96) | never | 412 |
| | UserIdentifier, AccountingToken, ApplIdentityData (196 to 271) | with MQPMO_SET_IDENTITY_CONTEXT (1024) or MQPMO_SET_ALL_CONTEXT (2048) | 414 to 416 |
| | PutApplType, PutApplName, PutDate, PutTime, ApplOriginData (272 to 323) | with MQPMO_SET_ALL_CONTEXT | 418 to 421 |
| version 2 | GroupId, MsgSeqNumber, Offset (324 to 355) | MQPUT1; MQPUT without MQPMO_LOGICAL_ORDER (32768) | 421, 422 |
| | MsgFlags, OriginalLength (356, 360) | always: whether OriginalLength is ignored depends on what the message is, which the queue manager decides | 423 to 427 |
| MQMD, MQGET | StrucId, Version (0 to 7) | always | 391 |
| | MsgId, CorrelId; version 2 GroupId, MsgSeqNumber, Offset | each with its bit of `matches`: 1, 2, 4, 8, 16 | 355, 356, 410, 411, 421, 422 |
| | Encoding, CodedCharSetId (24, 28) | with MQGMO_CONVERT (16384) | 400 to 402 |
| | all others | never: output. PutApplName (276) has no sentence for MQGET and stands among fields which are output; MsgFlags has flags which are "output flags on the MQGET call" | 393 to 427 |

MQCNO of MQCONNX: Version and Options, asked for as they are read (638 to 643).

## Steps of `execute`

1. As now: the call is refused, the number of arguments, OMITTED. Then `is_long` for each MQLONG.
2. The MQLONGs which are input, by `long`.
3. The structures, **options first**: MQPMO or MQGMO, then MQOD, then MQMD, as the fields of the later depend on the options of the first. For MQOPEN Options before MQOD. So of two faults in two structures another one can be told than now (MQI-033).
4. For each structure:
   1. `size(i)`, and `bytes_at(0, 8)` for StrucId and Version; `version_of` gets the size and these 8 bytes, with its words of today.
   2. `Orders::of`, as now.
   3. Each field up to the end of the version: if it is input, `bytes_at`. Else `known_at`; if that is `None`, **the client gets a filler for the whole field**, and the field is noted.
   4. `to_c`, then the filler over the noted fields in the C bytes.
5. `check_encoding` and `check_ccsid` where they are now.
6. The buffer: MQPUT and MQPUT1 `bytes_at(5, 0, BufferLength)`; the length is compared with `size(5)` first. MQGET only `size(5)`.
7. The client is called.
8. Each structure comes back field by field: a field whose C bytes are as the client got them was not written, and nothing is put there; its bytes and its marks stay. For a noted field these are the filler. A field which the call used has the value of the program, and can still have a mark, whose use was told ([checks-of-operations.md](checks-of-operations.md), "What a statement reads and stores"); no page tells whether the client wrote the same value again, so it stays told (MQI-052, 053). Every other field is put by `set_bytes`.
9. **DataLength of MQGET and Hobj of MQOPEN**: the client gets the filler in them, in place of the 0 of today: `Client::get` and `Client::open` take `&mut i32`, and `Library` passes it on. What is still the filler was not written: the item of the program keeps its bytes and its marks. "Other parameters are unchanged, except where noted" after MQCC_FAILED (846). Buffer then gets nothing. Else `set_long`, a 0 of the client too (MQI-046 to 049).
10. CompCode and Reason are always put. Buffer of MQGET: `min(DataLength, BufferLength)` bytes.
11. Hconn of MQDISC and Hobj of MQCLOSE went in with a value and come back with that of the client, if it is another one.
12. **Hconn of MQCONN and MQCONNX**: put after MQCC_OK and MQCC_WARNING. After MQCC_FAILED "the Hconn value is undefined" (638, 641, 643): nothing is put, and the 4 bytes are not known, `set_not_known(i, why)` of `Arguments` (`unknown.mark` in `run`, `undefined.not_known` in compiled programs). A use says: `H is used, but what is in it is not known, as it comes from CALL 'MQCONN', which failed: IBM MQ calls Hconn undefined then` (MQI-050, 051). `can_arise` of `cobaltite-ir` is true for a program which can call MQCONN or MQCONNX, by the way in which `can_allocate` finds the routines for memory (`can_connect_to_mq`); else compiled programs would not ask. Where no text of the run has the name, as with one read from a file, the item keeps what it had, in `run` and compiled programs alike.

### The filler

**What was written is found by a value which the program did not have there, never by comparing with the bytes of before.** This is for the fields which the call does not use. The bytes there are undefined and can be what MQ writes: spaces in ReplyToQ, a zero in a count (MQI-020 to 023).

- For a field of a structure: x"A5 5A C3 BC", again and again from the start of the field. As an MQLONG it is negative in both orders of the bytes, and the only negative values of these fields are small ones as -1 (Expiry can be more than 999 999 999, so a positive number would not do), and the three fields of one character have only a space and capital letters (357).
- The same comparison after each completion code. After MQCC_OK all output fields are set (846), so no filler is left; if one is, the field was not written, and it stays undefined.
- No filler ever reaches the program.

### MQGET with MQGMO_UNLOCK (1024)

"The MsgDesc, BufferLength, Buffer, and DataLength parameters are not checked or altered" (344). So none of the four is asked for or put: the client gets an MQMD of version 1 with its StrucId and zeros behind, and BufferLength 0 (MQI-018).

### MQINQ and MQSET

- Selectors: 4 x SelectorCount bytes. Counts and lengths are compared with `size` as now.
- MQSET: IntAttrs 4 x IntAttrCount, CharAttrs CharAttrLength bytes; neither with SelectorCount 0 (745, 746).
- MQINQ asks for neither array. The order of the bytes of each element comes from `is_little`, which reads nothing.
  - **IntAttrs**: an element with `None` from `known_at` is given as the filler. After the call an element which is still the filler was not written ("the excess elements are unchanged", 689). A selector which does not apply gives MQIAV_NOT_APPLICABLE, so its element was written.
  - **CharAttrs**: if `known_at` gives `None` for the CharAttrLength bytes, all of them are x"FF". The values are put one after the other from the start (689; with 2008 the first which does not fit and all after it are left out, REF 1140), so written is everything up to the last byte which is not x"FF". x"FF" is in no character of UTF-8, Shift_JIS or EUC, and a value is filled up with spaces. An attribute which does not apply is written with asterisks (689).
  - An array of which all bytes are known goes in and comes back as now.
- So no table of the lengths of the attributes is needed.

### After a failure

- A field which was known comes back as the client has it, as now.
- Buffer after a failed MQGET: MQ94 667 says it "might still have changed". The mode puts `min(DataLength, BufferLength)` bytes, and these are known; with DataLength 0 none.
- Hconn, Hobj and DataLength: steps 9 to 12. For MQDISC only the client of z/OS leaves an undefined Hconn (658), and the mode has that of Linux.

## Refusals

| What | Where | Words |
| --- | --- | --- |
| a byte which the call uses is undefined or not known | at the CALL, before the client is called | `BUF is used, but …`; for a field `ReplyToQ of MD is used, but …` |

What helps: give the item a value before the CALL, or a BufferLength which ends before the bytes. For a structure: `COPY` with the initial values (`CMQMDV`, `CMQPMOV`, `CMQGMOV`), or MOVE to the field.

## Tests

- `crates/cobaltite-description/tests/mq.rs`: `execute` with an `Args` which has marks, and a client which notes what it gets: the fields of each structure without a gap up to each version, each `With` with and without its option, the filler. Most rows need no more than this and one program.
- `apps/cobaltite-cli/tests/mq_mode.rs` under `cfg(feature = "mq")`, not ignored: a table of programs, each in `run` and compiled, with a stand-in for `libmqic_r.so` of about 60 lines of C, which the test compiles with `cc` and names by LD_LIBRARY_PATH (`run_both(.., env)`). It writes **every** output field of a structure after MQCC_OK and MQCC_WARNING, as the page has it, and nothing after a failure; else a row says that a field stays undefined which IBM MQ writes. The command is `cargo test -p cobaltite-cli --features mq --test mq_mode`; a run without the feature has none of these tests, so a batch has to call it.
- MQI-044 is in `tools/mq-test.sh`, ignored without the queue manager.

## What the user is told

No program which runs now stops at the CALL for bytes which it passes: today every byte of each argument is asked for. One which goes past the CALL now can stop later, where it uses bytes behind the message. Two results change:

- **A program which uses Hconn after a failed MQCONN or MQCONNX stops there**; it went on with what the client left. Way out: look at CompCode first, or MOVE 0 TO the item in the branch of the failure.
- DataLength after a failed MQGET and Hobj after a failed MQOPEN keep what they had; they got 0.

- `docs/execution/communication.md`, below "IBM MQ: the mode ibm-mq", a part "The bytes which a call uses" (en, zh, ja): the rule in one paragraph; a table with MQPUT, MQGET, MQINQ and the structures; the example of MQI-045 with what it shows; the way out, `MOVE BUF(1:D) TO W`, or `MOVE SPACES TO BUF` before the MQGET. A test runs the example.
- `docs/using/other-results.md`: "`[[calls]]` of a description of the input or MQ" loses "or MQ" (3 languages), and the table of changed results gets one line: a CALL of the MQI with a buffer filled in part stopped, and goes on.
- `design/mf-linkage-parts.md`: stays true, as lint and graph still look at the whole argument.

## Decisions

- **No look at the whole version of a structure.** An MQMD for MQGET in which only MsgId and CorrelId are set is valid by the pages.
- **The whole field, not the byte.** With a filler in single bytes a MsgId which has the filler at that place by chance would count as not written, one in 256.
- **`Args` of `run` and of compiled programs are two, `execute` is one.** What is asked is decided in `execute` alone.

## Known limits

- An argument which the call itself moves is not asked for at its new place (CHK-134, 135).
- What the C client leaves unchanged is known from the pages. The tests without a queue manager have a stand-in library, which is no evidence for IBM MQ; `tools/mq-test.sh` shows it with the queue manager.
- **MQINQ with more elements than selectors:** "the excess elements are unchanged" (689), but the C client 9.4.5.1 writes 0 into the excess integers (measured, MQI-044). They are known then, as everything which the client writes. The excess characters stay as they were.
- An argument BY CONTENT is copied by a MOVE before the CALL, so an undefined byte in it stops there, also one which the call does not use (MQI-032). One which is not known goes into the copy with its mark.
