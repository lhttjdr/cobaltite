# Messages: the communication module

`cobaltite run --dialect GC` executes the communication module of COBOL 85: `CD` entries,
`RECEIVE`, `SEND`, `ENABLE`, `DISABLE`, `PURGE` and `ACCEPT ... MESSAGE COUNT`. Later standards do
not have it. cobc 3.2 compiles these statements, but they do nothing there, so that is not
followed. The compiler of IBM does not have them, and they are refused for `--dialect IBM`. This is the
rule `run.communication`.

Programs with a `CD` need a message control system (MCS), which has queues with messages. Here it is
a part of Cobaltite, the crate `cobaltite-mcs`.

## What there is

A file tells what queues, terminals and destinations there are:

```toml
format = 1                    # has to be there
capacity = 100000             # the most messages in each queue; this is what it is without it

[[queues]]
name = ["ORDERS", "EAST"]     # a queue and its sub-queues, at most four names; or one name as a text
key = "SECRET"                # what ENABLE and DISABLE need after KEY

[[queues]]
name = ["ORDERS", "WEST"]

[[terminals]]
name = "T1"
enabled = false               # until a program enables it

[[destinations]]
name = "REPLIES"              # somebody at a terminal takes the messages

[[destinations]]
name = "PRINTER"
file = "printer.txt"          # they are written to a file, from the folder of this one
width = 72                    # the characters of a line; 80 without it

[[destinations]]
name = "FORWARD"
queue = ["ORDERS", "WEST"]    # they arrive in a queue
source = "T1"                 # as if they were from this terminal; without it no source is known
```

Names have at most 12 characters, and keys 10. Without `key` any key is accepted, and without
`enabled` it is enabled. A key which is not known is an error. Keys are never shown in messages.

## Running a program

`cobaltite run --dialect GC --mcs mcs.toml PROG.cbl` has the queues for this run only. They are empty at the start, and
files of destinations start anew. Messages are there if the program sends them to a destination with a `queue`, or if a
[description of the input](input.md#messages) has them. `--started-by ORDERS/EAST` is for a `CD` with
`INITIAL INPUT`: the names of the queue with the message which the program was started for.
`--started-by-terminal T1` is the same for `INITIAL I-O`.

After the program, it is reported which messages nobody got.

A `RECEIVE` without `NO DATA` waits for a message. If nobody else can send one, as it is in such a run, the program ends
with an error instead.

## The rules

They are those of the standard, as the chapter "Communication Module" of the *Object COBOL 4.1 Language
Reference* of Micro Focus describes them: the areas of the three kinds of `CD`, and the values of
`STATUS KEY`, `ERROR KEY` and `END KEY`. They were checked with the programs CM101M to CM105M, CM201M and CM202M of the
COBOL 85 test suite. We do not have the text of the standard itself, and there was no
other implementation to compare with.

The standard leaves much to the implementor, and that manual does not tell everything. This is what we chose:

| What | Here |
| --- | --- |
| The names of a queue stand for several | the first one with a message, in the order of the file with the configuration (CM105M expects that). If the program has received a part of a message in one of them, that comes first |
| `MESSAGE COUNT` | the complete messages in all of these queues, and the one of which this program has received a part |
| A queue which is not known | `STATUS KEY` 20. `RECEIVE` does not wait then, and goes on as if there were data |
| No message, with `NO DATA` | `STATUS KEY` 00; nothing else in the area changes |
| The rest of a message which is not received to its end | is lost when the run unit ends. A message leaves its queue with its first `RECEIVE`, so nobody gets it twice |
| What was sent without `EMI` or `EGI` | does not exist for others, and is gone when the run unit ends |
| Several things are wrong | first 30 (number of destinations), then 50 (length), 60 (nothing to send), and only then destinations which are not known. Other ones get the message. For `ENABLE` and `DISABLE` names which are not known come before a wrong key, and a key which is wrong for one of them changes none. 65 and 70 come before 10 and 20, and 80 is for several others |
| `STATUS KEY` 15 | only if all of them were enabled, or disabled, already |
| A destination which is named twice | gets the message once |
| An end alone (`SEND O WITH EMI`) | ends the message which was begun. After `ESI` it does not add an empty segment; without anything before it, it is an empty message |
| A queue or terminal is disabled | messages to it wait outside, and arrive when it is enabled. That is the time which the program gets. What is in a queue already can still be received |
| A destination is disabled | `STATUS KEY` 10, and the messages wait until it is enabled |
| Limits | 9999 characters for one `RECEIVE` or `SEND`, 1 MiB for a message, and `capacity`; then the `STATUS KEY` is 65 |
| `ADVANCING` | 0 to 9999 lines; another number ends the program with an error |

The first record after a `CD` can have `VALUE`s. The description of a `CD FOR OUTPUT` with a `DESTINATION TABLE` has 10
characters and 13 for each destination, and a record with another length is an error.

### Files for destinations

Lines are ended before or after the text as `ADVANCING` says, and by one line before it if there is none. So
the first line is empty in most cases. `PAGE` is a line end and a form feed. A text which is longer than a line goes on
in the next one. Text on a line which has some already is written over it, and spaces leave what is there. With
`REPLACING LINE` the line is cleared first.

### What is not there

- An MCS which starts programs when a message arrives. `--started-by` only tells the program that it was started so.
- The translation to Java refuses programs with a `CD`.
- `USE FOR DEBUGGING ON` a `CD`.
- The `CD` of a program which contains another one cannot be used in that.
