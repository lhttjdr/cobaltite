# Messages: the communication module

How `cobaltite run` executes the communication module of COBOL 85 (`CD`, `RECEIVE`, `SEND`).

Related: [input](../using/input/README.md) · [cics](cics.md) · [semantic-rules](semantic-rules.md) · [all docs](../README.md)

`cobaltite run` with `--dialect GC` or `--dialect ISO:1985` executes the communication module of COBOL 85: `CD` entries, `RECEIVE`, `SEND`, `ENABLE`, `DISABLE`, `PURGE` and `ACCEPT ... MESSAGE COUNT`. This is the rule `run.communication`.

- Later standards do not have it.
- cobc 3.2 compiles these statements, but they do nothing there, so that is not followed.
- The compiler of IBM does not have them, and they are refused for `--dialect IBM`.

Hitachi and Fujitsu do not have the communication module either: `run.communication` is `"none"` for `--dialect HITACHI`, `HITACHI64`, `FUJITSU` and `FUJITSU64`, so a `CD` never goes to the message control system ([HITACHI-run.toml](../../crates/cobaltite-rules/rules/HITACHI-run.toml), [FUJITSU-run.toml](../../crates/cobaltite-rules/rules/FUJITSU-run.toml)).

- Hitachi: `CD`, `SEND`, `RECEIVE`, `ENABLE` and `DISABLE`, with `COMMIT` and `ROLLBACK`, are the data communication function, whose meaning OpenTP1 defines; the compiler only parses them (COBOL2002 言語 拡張仕様編 3021-3-605-60, chapter 8). In OpenTP1 they are the DML, after CODASYL COBOL 1981, with TP1/Server Base only (OpenTP1 V7 プログラム作成リファレンス COBOL 言語編 3000-3-D55-A0, chapter 3, p. 419). The DML is not executed yet.
- Fujitsu: the ten modules of NetCOBOL have none for communication (NetCOBOL V11.1 Language Reference B1WD-3304-05ENZ0, chapter 2).
- Hitachi COBOL2002 programs execute by the rules of `HITACHI-run.toml`, so a `CD` is refused with `this compiler does not have the communication module of COBOL 85, by the rule run.communication`; Fujitsu has no rules for executing programs, so `cobaltite run` still refuses its programs as a whole, naming the missing rules.

Micro Focus has the module up to level 12 (`--dialect MF:LEVEL-12` and lower, or `syntax = "MF:LEVEL-12"` in the rules):

- that of the standard of 1974 always,
- and with the directive `COMS85` what the standard of 1985 added to it, which the chapter of the module in the Language Reference - Additional Topics marks ANS85 (atcomm of Server Express 4.0 SP2, in Japanese; cyadir): `CD` for `I-O`, `I-O TERMINAL` of `ENABLE` and `DISABLE`, `WITH DATA` and `END-RECEIVE` of `RECEIVE`, `REPLACING LINE` of `SEND`, and `PURGE`. `DIALECT"ANS85"` sets `COMS85` too, `DIALECT"MF"` sets `NOCOMS85` (rhcdirb0 and rhcdirb7 of Server Express 4.0 SP2).

The chapter tells what the standard tells, so it is executed in the same way.

- Object COBOL 4.1 and Net Express 3.0 say that Communication is supported (lrpdf1); the introductions of later versions leave it out, but Server Express 4.0 SP2, of level 12, still has the chapter and `COMS85`.
- At run time, the message control system of Cobaltite stands in, as for the standard. The chapter leaves how the module works at run time to the COBOL System Reference, which no copy here has; the books of Server Express 4.0 SP2 on www.amc.rocketsoftware.co.jp (`srpubb.htm`, `srindx.htm`, `sxpubb.htm`: Run-time Configuration) and the local books of all versions (searched for COMS85, "message control system", 通信管理システム) have nothing more.
- From level 13 on the compiler does not support the module (COBCH1895): a program with a `CD` is refused. `COMS85`, which is still a directive up to 4.0 and which `DIALECT"ANS85"` and the mainframe dialects set there (HRCDRHCDIR22, HRCDRHCDIRB0), is taken and changes nothing; from 5.0 on there is no such directive, and it is refused. A rule file with `communication = "standard"` is for other programs which need it.

Programs with a `CD` need a message control system (MCS), which has queues with messages. Here it is a part of Cobaltite, the crate `cobaltite-mcs`.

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

Names have at most 12 characters, and keys 10. Without `key` any key is accepted, and without `enabled` it is enabled. A key which is not known is an error. Keys are never shown in messages.

## Running a program

`cobaltite run --dialect GC --mcs mcs.toml PROG.cbl` has the queues for this run only. They are empty at the start, and files of destinations start anew.

- Messages are there if the program sends them to a destination with a `queue`, or if a [description of the input](../using/input/README.md#messages) has them.
- `--started-by ORDERS/EAST` is for a `CD` with `INITIAL INPUT`: the names of the queue with the message which the program was started for, 1 to 4 names of 1 to 12 characters. Whether a name fits in the 12 bytes of its item is counted in the encoding of the source when the program starts (see "Names in the area of a `CD`" under [The rules](#the-rules)): six kanji fit in Shift_JIS and EUC-JP, though they are 18 bytes of UTF-8. `COBALTITE_STARTED_BY` of a compiled program is the same.
- `--started-by-terminal T1` is the same for `INITIAL I-O`.

After the program, it is reported which messages nobody got.

A `RECEIVE` without `NO DATA` waits for a message. If nobody else can send one, as it is in such a run, the program ends with an error instead.

## Several programs at the same time

`cobaltite mcs --config mcs.toml` is an MCS for programs in other processes. It runs until it is stopped with Ctrl+C.

```
cobaltite run --dialect GC --mcs 127.0.0.1:7585 PROG.cbl        # any number of them
cobaltite mcs send --queue ORDERS/EAST --source T1 "ONE ORDER"  # somebody at a terminal types a message
cobaltite mcs receive --destination REPLIES --wait              # and another one reads what is sent
```

`--mcs` takes a host with a port, or else a file. Now a `RECEIVE` really waits until there is a message, or Ctrl+C ends the program. Messages have the time of the computer of the service. The number of the port is our choice.

- `mcs send` puts one message in, with a segment for each text. Without any text each line of the standard input is a message.
- `--ends-group` ends a group.
- `--terminal T1` in place of `--queue` is for a program with a `CD FOR I-O`.
- `mcs receive` shows messages as the lines of a device do, with `--width` characters. Without `--wait` it shows those which are there.
- The address is the one above unless `--mcs` gives another one.

### Messages are kept

The service writes each change to a journal before it answers. That is `mcs.toml.journal` next to the configuration, or what `--journal` says. Started again, it has all complete messages which nobody has received, also after a crash. What is enabled is as the configuration says again. The files of destinations go on where they ended.

- If the service stopped while it wrote, the last entry is not complete. It is left out, and that is reported: nobody had got an answer for it.
- If anything else in the journal is damaged, or the configuration does not have a queue any more which has messages in the journal, the service does not start.
- Only one service at a time can use a journal, which the file `mcs.toml.journal.lock` is for.
- If the journal cannot be written, the service ends.

A message is given to one program, and to that only once. If that ends at the moment when it gets it, or before it has received all of it, the message is lost.

### Who can connect

Only programs on the same computer, as the service listens on 127.0.0.1. `--listen 0.0.0.0:7585` lets others in the network connect.

**The connection is not encrypted, and nobody has to identify himself**: whoever can connect can read and send messages, and sees keys which others send. Use that only in a network where you trust everybody.

The keys of `ENABLE` and `DISABLE` protect only what these do, as the standard wants it. They are neither shown nor in the journal.

### The protocol

It is for TCP. Everything sent has its length in front, in four bytes, the highest one first, and is at most 4 MiB long. Both sides begin with the text `COBALTITE-MCS` and a byte with the version, which is 1. Then the program sends a request, gets its answer, and so on. Up to 1000 can be connected. The end of a connection is the end of a run unit.

Numbers have one byte, or four where nothing else is said. Texts and lists have their length in front, and yes and no are 1 and 0. A queue is four texts. What can be different things starts with a byte which tells which one it is:

| | |
| --- | --- |
| Request | 0 receive: from, only a segment?, most characters, wait? · 1 count: queue · 2 send: to, is there a text?, the text if so, was it too long?, end, position · 3 purge: to · 4 enable or disable: enable?, what, key · 5 put in as a terminal: to (as "from"), source, list of segments, ends a group? · 6 take as a terminal: from (as "to"), wait? |
| From | 0 queue · 1 name of a terminal |
| To | 0 list of destinations · 1 name of a terminal |
| What to enable | 0 queue · 1 terminal as a source · 2 terminal of a `CD FOR I-O` · 3 list of destinations |
| End | 0 nothing · 1 `ESI` · 2 `EMI` · 3 `EGI` |
| Position | before?, replacing?, and 0 with the number of lines, or 1 for a page |
| Answer | 1, status in one byte, list of error keys, and data; or 0 and the text of an error, which ends the connection |
| Data | 0 nothing · 1 no message · 2 received: queue, date, time, source, text, end key in one byte · 3 count · 4 a whole message: source, date, time, list of segments with their positions, ends a group? · 5 the text why it was refused |

The journal has the same form for messages, after a line with its name. Each entry has its length, a CRC-32 of what it has, and a CRC-32 of these eight bytes.

## The rules

They are those of the standard, as the chapter "Communication Module" of the *Object COBOL 4.1 Language Reference* of Micro Focus describes them: the areas of the three kinds of `CD`, and the values of `STATUS KEY`, `ERROR KEY` and `END KEY`.

- They were checked with the programs CM101M to CM105M, CM201M and CM202M of the COBOL 85 test suite. There was no other implementation to compare with.
- The [text of the standard](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf) has this in part XIV; it was only found later, and not everything here was compared with it yet.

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
| Limits | 9999 characters for one `RECEIVE` or `SEND`, 1 MiB and 100000 segments for a message, and `capacity`; then the `STATUS KEY` is 65 |
| Names in the area of a `CD` | the characters of the items in the encoding of the source, as `--encoding` gives it: they are items of 12 character positions (atcomm of Server Express 4.0 SP2). Bytes which are no character of it end the program with an error, as does a name put there (`--started-by`, `--started-by-terminal`) which does not fit in 12 bytes of it ([input.md](../using/input/README.md#the-encoding-of-the-source)) |
| `ADVANCING` | 0 to 9999 lines; another number ends the program with an error |
| `USE FOR DEBUGGING ON` a `CD` | the section is performed after each statement with the `CD`, but not after a `RECEIVE` which goes on with `NO DATA`. `DEBUG-CONTENTS` is the area of the `CD` after the statement (DB205A expects that) |

The first record after a `CD` can have `VALUE`s. The description of a `CD FOR OUTPUT` with a `DESTINATION TABLE` has 10 characters and 13 for each destination, and a record with another length is an error.

### Files for destinations

Lines are ended before or after the text as `ADVANCING` says, and by one line before it if there is none. So the first line is empty in most cases.

- `PAGE` is a line end and a form feed.
- A text which is longer than a line goes on in the next one.
- Text on a line which has some already is written over it, and spaces leave what is there.
- With `REPLACING LINE` the line is cleared first.

### What is not there

- An MCS which starts programs when a message arrives. `--started-by` only tells the program that it was started so.
- The translation to Java refuses programs with a `CD`, naming each `CD`. So the names in its area are never read in Java, in any encoding (atcomm; `tests/communication.rs` of cobaltite-java, in Shift_JIS and EUC-JP).
- The `CD` of a program which contains another one cannot be used in that.

<a id="ibm-mq-against-a-real-queue-manager"></a>
## IBM MQ against a real queue manager

The mode `"ibm-mq"` passes the calls to a real IBM MQ queue manager ([the mode](#ibm-mq-the-mode-ibm-mq)). The tests use IBM MQ Advanced for Developers in a container on a build machine ([what is built](#ibm-mq-what-is-built)). An MQI of Cobaltite's own, which would be checked against that queue manager, is not built yet.

- A modern broker (RabbitMQ, Kafka, Artemis) may later be a transport, never the source of what MQ does.
- The IBM MQ manuals stay the specification. A difference from the queue manager is a defect of Cobaltite, not a rule taken from it.

### The licence

The user, as licensee, accepted L-HYGL-6STWD6 on 2026-12-22, for the tests on the build machine on EC2. Whether automated tests count as "unit testing" stays unclear (below). One licence covers everything the setup uses: L-HYGL-6STWD6. The search is in [evidence.md](../evidence/cics-mq.md#ibm-mq-developers-licence).

| What | Licence |
| --- | --- |
| The image `icr.io/ibm-messaging/mq:9.4.5.1-r1` | L-HYGL-6STWD6, IBM MQ Advanced for Developers 9.4 |
| The C redistributable client 9.4.5.1 | L-HYGL-6STWD6, the same (its `Developer` set) |
| `com.ibm.mq.allclient.jar` 9.4.5.1 and the jars it requires, copied from the image, for the Java tests | L-HYGL-6STWD6, the same |

- Allowed: "internal development and unit testing", installed "on servers that allow the participation of multiple developers" (L-HYGL-6STWD6). IBM's software policies apply (Z125-3301-14, 1.a), and the Eligible Public Cloud BYOSL policy lists EC2.
- Not needed: a licensing tool. The BYOSL policy requires one "only when deploying capacity-based products" (PVU or VPC), and the developer licence counts nothing; IBM's container annotation for it is productMetric "FREE".
- Not collected: usage data. The "Deployment and Usage Data" clause is only in the 10.0 licence L-GWLM-M6WVZU, and the collection begins with IBM MQ 10.0.1 (`setmqinst -u`); IBM MQ 9.4.x has neither.
- Not allowed: further distribution; "commercial IT, hosting or timesharing services to any third party"; reverse engineering (Z125-3301-14).
- Not used: `com.ibm.mq.allclient` from Maven Central. Its POM names L-ASCR-N5A7RX, the licence of the paid editions, where the purpose decides: productive use comes under the IPLA, "evaluation, testing, trial" under the evaluation licence i125-5543-06 and the IPLA. Our tests without a paid entitlement are testing, so the jar would be a 90-day evaluation ("IBM MQ 9.4 - 02/2025 (Evaluation)"), after which all copies are destroyed within ten days. The same jar is in the developer image, under L-HYGL-6STWD6, and IBM documents it as a relocatable JAR file.
- Unclear: whether automated tests count as "unit testing". No version of the licence defines the term. Our tests check Cobaltite's own code during its development, run by its developers on a server they share, for no production and no third party: "internal development" in any case. Whether this is also "unit testing" only IBM can say. The only answer found from an IBM employee (mq-container issue #484, 2022) says a test pipeline "not limited to "unit testing"" "should be licensed": a lead, not evidence, and it points against. The user, as licensee, decided on 2026-12-22 to run the tests.

So:

- The image and the C client are pulled on the machine which runs the tests. They are never saved into the repository, an artifact or another registry.
- Nothing of the clients is committed: not the libraries, the headers and copybooks, or the jar, and nothing goes into the Java that Cobaltite writes.
- The listener is bound to 127.0.0.1, so no one else reaches the queue manager.
- The queue manager is used only through the documented MQI, to check Cobaltite.
- Running IBM MQ is not running a vendor's COBOL compiler. That stays forbidden.

The script `tools/mq-qm.sh` refuses to start in two cases:

- Without `COBALTITE_MQ_LICENSE=accept`. It then prints "IBM MQ Advanced for Developers 9.4 (image, C client and Java client from the image): licence L-HYGL-6STWD6" and stops. Whoever runs the tests accepts; on the build machines the user, as licensee, accepts once. Only then does the script pass `LICENSE=accept` to the container.
- With any image but the pinned one (`9.4.5.1-r1` with its digest) in `COBALTITE_MQ_IMAGE`. Another image may have another licence than the one the script prints: the 9.4.0 and 9.4.1 images are under L-CLXQ-ADXTK3, only 9.4.2 to 9.4.5 under L-HYGL-6STWD6, and from 10.0.1 on the image collects usage data under L-GWLM-M6WVZU until `setmqinst -u DISABLED` turns it off, a step not built or tested. Moving the pin is a change of the script, made with the licence of the new image checked.

### The setup

Modelled on `tools/oracle-db.sh` and `tools/oracle-test.sh`:

| What | Plan |
| --- | --- |
| Scripts | `tools/mq-qm.sh` starts the queue manager, waits for it and checks it through the client channel; `tools/mq-test.sh` sources it and runs `apps/cobaltite-cli/tests/mq_queue_manager.rs` with `--include-ignored` (the feature `mq` comes with the client in Rust) |
| Image | `icr.io/ibm-messaging/mq:9.4.5.1-r1@sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986`, the newest on 2026-12-22; `COBALTITE_MQ_IMAGE` may only repeat it (see above) |
| Container | `cobaltite-mq`, which stays with `COBALTITE_MQ_KEEP=1` as `cobaltite-oracle` does; otherwise `cobaltite-mq-$$`, removed on exit |
| Queue manager | `MQ_QMGR_NAME=COBALTITE`, with the default developer objects: DEV.QUEUE.1 to 3, DEV.DEAD.LETTER.QUEUE, channel DEV.APP.SVRCONN |
| User | only `app`, its password from the secret `mqAppPassword`: a file mounted read-only at `/run/secrets/mqAppPassword`, where the image reads it (mq-container 9.4.5, `internal/simpleauth/simpleauth.go`); plain Docker needs no Swarm for this |
| Ports | `-p 127.0.0.1:${COBALTITE_MQ_PORT:-1414}:1414`; the web console off (`MQ_ENABLE_EMBEDDED_WEB_SERVER=false`); 9443 and 9157 not published |
| Objects of the tests | `tools/mq/cobaltite.mqsc`, run with `docker exec -i … runmqsc COBALTITE` after the start: the queues of each test program under its own names (`CBL.<program>.*`), so that tests run at once, as the Oracle ones do |
| Ready | `docker exec … dspmq -m COBALTITE` until `STATUS(Running)`, for at most `COBALTITE_MQ_WAIT` minutes (3); then the objects of the tests, the jars, and a message put to `CBL.SETUP.QUEUE` and got back through DEV.APP.SVRCONN as `app` by the samples of the C client, `amqsputc` and `amqsgetc` |
| For the tests | `COBALTITE_MQ=127.0.0.1(1414)/DEV.APP.SVRCONN/COBALTITE`, `COBALTITE_MQ_USER=app`, `COBALTITE_MQ_PASSWORD`; without `COBALTITE_MQ` the tests are skipped |
| Client in Rust | the IBM MQ C redistributable client 9.4.5.1 for Linux x64 (`9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz` from public.dhe.ibm.com, checked by its SHA-256), the version of the image, so that one licence covers both; unpacked into `~/mq/redist`, as Instant Client is in `~/oracle`; loaded at run time with the feature `mq` |
| Client in Java | `com.ibm.mq.allclient.jar` 9.4.5.1 with the jars IBM names as required (`bcprov-jdk18on.jar`, `bcpkix-jdk18on.jar`, `bcutil-jdk18on.jar`, `org.json.jar`) and `jms.jar`, copied from the running image (`docker cp …:/opt/mqm/java/lib/…`) so that they stay under L-HYGL-6STWD6; relocatable JAR files in IBM's terms (SSFKSJ_9.4.0 q134770_); pure Java; never committed and never bundled with translated programs. Not the copy on Maven Central, which comes under L-ASCR-N5A7RX |
| EC2 | the one Spot box; Docker from apt as for Oracle; started only with the user's approval |

<a id="ibm-mq-what-is-built"></a>
What is built, tested by `apps/cobaltite-cli/tests/mq_queue_manager.rs`:

- The refusals of `tools/mq-qm.sh`: without `COBALTITE_MQ_LICENSE=accept`, and with any image but the pinned one, also its tag without the digest. These tests run wherever bash runs, and start nothing.
- What the script holds to: the pinned digest, the secret mounted read-only, the listener on 127.0.0.1, the C client checked by its SHA-256, the jars from the image and never from Maven Central.
- With the queue manager (ignored without `COBALTITE_MQ`): the C client says `Version: 9.4.5.1` (`dspmqver`) and the jar `Implementation-Version: 9.4.5.1`, so that one licence covers both.
- Measured on EC2 on 2026-12-22: the pinned image pulled with its digest; the queue manager running about 76 seconds after the start, the download included; the message of the check put and got back as `app`.

Not built yet, in this order:

- The mode `"mock"` from a description, and tests which run the same programs both ways.

<a id="ibm-mq-the-mode-ibm-mq"></a>
## IBM MQ: the mode "ibm-mq"

With `[mq] mode = "ibm-mq"` in the description of the input, `cobaltite run` and programs compiled to native code pass `CALL 'MQCONN'` and eleven other calls of the MQI to a real queue manager through the C client of IBM MQ. What the pages of the IBM MQ 9.4.x reference do not settle is refused, naming the page, and the call is not made.

```toml
format = 1
[mq]
mode = "ibm-mq"
```

- It needs `cobaltite` built with the feature `mq`, on Linux, and the C client `libmqic_r.so` where the dynamic linker finds it (for the redistributable client of `tools/mq-qm.sh`, `LD_LIBRARY_PATH` set to its `lib64`). Without them the run does not start.
- Where the client connects is the client's own configuration (`MQSERVER`, a channel definition table), which Cobaltite does not read.
- The user and the password, when the channel asks for them, come from `COBALTITE_MQ_USER` and `COBALTITE_MQ_PASSWORD`, both or neither. They go to MQCONNX in an MQCSP of version 1, as C declares it on IBM MQ 9.4 q095610_.
- A description with `[mq]` but no `mode`, another mode or another key is refused when it is read.
- A program compiled to native code makes the same calls with the same rules (`crates/cobaltite-native/src/mq.rs`, through `cobaltite_description::mq` as the interpreter): the byte order of each integer, the CCSID and Encoding checks, the versions of the structures, and the refusals before the run starts. Its runtime needs the feature `mq` too (`cargo build -p cobaltite-native --features mq`); without it the program does not start, with the same message as `cobaltite run`.
- A program translated to Java refuses a description with `[mq]` before it starts: Java stays pure Java and has no client of IBM MQ (`crates/cobaltite-java/tests/descriptions.rs`).

Tested by `crates/cobaltite-description/tests/mq.rs`, with a client which stands for the C client, and by `apps/cobaltite-cli/tests/mq_mode.rs` against the queue manager of `tools/mq-qm.sh` (`tools/mq-test.sh` runs both with the feature `mq`). Each program of `mq_mode.rs` runs with `cobaltite run` and compiled, and both must give the same exit status, output and messages. Measured on EC2 on 2026-12-23 with the C client 9.4.5.1: a message put and got back, and MQRC_NO_MSG_AVAILABLE (2033) from the empty queue; a message of MQPUT1 taken back by MQBACK and one kept by MQCMIT, as the depth of the queue shows; MQRC_PUT_INHIBITED (2051) after MQSET of InhibitPut.

### The calls

| Call | Page (IBM MQ 9.4) | In the mode "ibm-mq" |
| --- | --- | --- |
| MQCONN | q101760_ | made, against the queue manager |
| MQCONNX | q101770_ | made with an MQCNO of version 1, against the queue manager |
| MQDISC | q101800_ | made, against the queue manager |
| MQOPEN | q101870_ | made with an MQOD of version 1, against the queue manager |
| MQCLOSE | q101740_ | made, against the queue manager |
| MQPUT | q101880_ | made, against the queue manager |
| MQPUT1 | q101890_ | made, against the queue manager |
| MQGET | q101830_ | made, against the queue manager |
| MQINQ | q101840_ | made, against the queue manager |
| MQSET | q101900_ | made, against the queue manager |
| MQCMIT, MQBACK | q101750_, q101690_ | made, against the queue manager |
| MQBEGIN | q101700_ | refused: not made yet |
| MQBUFMH, MQCRTMH, MQMHBUF, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP | q101710_, q101780_, q101860_, q101810_, q101820_, q101850_, q101910_ | refused: message handles are not made |
| MQCB | q101720_ | refused: a callback would call a program of the run from the C client; MQCB_FUNCTION (q101730_) only describes the parameters passed to it |
| MQSUB | q101930_ | refused: the COBOL declaration of MQSD (q100010_) cannot be used |
| MQCTL, MQSTAT, MQSUBRQ | q101790_, q101920_, q101940_ | refused: their option structures are not read |

A refused call, or a call with another number of arguments than its page gives, ends the run before it starts when the program names it with a literal.

- A name which finds a program or an entry of the run, or which is in `[[calls]]` of the description, is that program or that described call, not an MQI call: it is neither checked before the run nor passed to the queue manager. Tested with `[[calls]] program = "MQBEGIN"` and a COBOL program `MQSUB`.

### The arguments

Integers which are parameters (Hconn, Hobj, Options, BufferLength, CompCode, Reason, …) are MQLONG, `PIC S9(9) BINARY` in the COBOL declarations of the pages. The MQI reads and writes their 4 bytes, so the mode does the same.

- An argument for one of them must be a binary item of 4 bytes; another is refused before the call is made, the outputs too.
- A handle may be larger than the picture: the C client gave `2113929222` as Hconn, which the picture S9(9) does not hold. It is kept as the 4 bytes, as the MQI writes it.

A structure is the bytes of the argument as the COBOL declaration on its page places them. Only versions whose fields are all characters and integers are taken: there the C declaration has the same fields at the same offsets ([evidence.md](../evidence/cics-mq.md#ibm-mq-structures)).

| Structure | Versions taken | Refused |
| --- | --- | --- |
| MQMD (q097390_) | 1 (324 bytes) and 2 (364) | others |
| MQOD (q098100_) | 1 (168 bytes) | 2 and later: pointers |
| MQPMO (q098650_) | 1 (128 bytes) | 2 and later: pointers and message handles |
| MQGMO (q096710_, q096715_) | 1 to 4 (72, 80, 100, 112 bytes) | a MsgHandle which is not MQHM_NONE |
| MQCNO (q095410_) | 1 (StrucId, Version, Options) | 2 to 5: pointers, and the MQCSP of SecurityParmsPtr has no COBOL declaration past Reserved2 (q095610_, q095615_); 6 to 8: no PIC on the page |

- Version 1 of MQOD and MQPMO ends before the first pointer, so for Micro Focus a program needs no `platform` for `MQOPEN`, `MQPUT` and `MQPUT1` ([guide](../using/directives.md#the-size-of-pointers-and-return-code)).
- `PIC X(n)` fields are passed as they are. An integer field is read as the program declares the binary item at its place (BINARY most significant byte first, COMP-5 in the order of the machine), and given to the C client as MQLONG or MQINT64 of the machine. After the call the program gets it back the same way. No page states the byte order the MQI takes from COBOL ([evidence.md](../evidence/cics-mq.md#ibm-mq-structures)).
- A field where the program declares no binary item of its size, or two of different orders, is refused, and so is a Version which is no version taken.
- MQGET puts only the bytes of the message into Buffer, at most BufferLength; the rest of Buffer stays as it was. A BufferLength longer than Buffer is refused. A negative DataLength from the C client ends the run with an error.
- MQINQ and MQSET take arrays of MQLONG (Selectors, IntAttrs); each element is read and written in the order of its declaration, as the fields of a structure. A count larger than the array is refused. Tested with COMP-5 arrays against the queue manager.

### The bytes which a call uses

**A call asks for the bytes which its page tells the program to fill, and for no others.** One of them which has no value ends the run at the `CALL`, before the client is called, with the name of the argument or of its field: `BUF is used, but …`, `MsgId of MD is used, but …`. Bytes have no value in new memory of `CBL_ALLOC_MEM`, behind a shorter record (IBM, and Micro Focus with `HOSTFD`), after a NULL with `UNSAFE_NULL=YES`, and after `ACCEPT ... FROM ENVIRONMENT` without the variable.

| Call or structure | What has to have a value |
| --- | --- |
| MQPUT, MQPUT1 | Buffer up to BufferLength |
| MQGET | nothing of Buffer and DataLength; with MQGMO_UNLOCK only the MQGMO |
| MQINQ | Selectors; nothing of IntAttrs and CharAttrs |
| MQSET | Selectors, and as much of IntAttrs and CharAttrs as their counts tell |
| MQMD of MQPUT and MQPUT1 | all but BackoutCount; MsgId and CorrelId not with MQPMO_NEW_MSG_ID and MQPMO_NEW_CORREL_ID; UserIdentifier to ApplIdentityData only with MQPMO_SET_IDENTITY_CONTEXT or MQPMO_SET_ALL_CONTEXT, PutApplType to ApplOriginData only with MQPMO_SET_ALL_CONTEXT; GroupId to Offset of version 2 not for MQPUT with MQPMO_LOGICAL_ORDER |
| MQMD of MQGET | StrucId and Version; each selection field, such as MsgId, with its option in MatchOptions (in an MQGMO of version 1 MsgId and CorrelId); Encoding and CodedCharSetId with MQGMO_CONVERT |
| MQGMO | StrucId, Version, Options; WaitInterval with MQGMO_WAIT or MQGMO_SET_SIGNAL; MatchOptions and the reserved fields of its version; MsgToken with MQMO_MATCH_MSG_TOKEN |
| MQPMO | StrucId, Version, Options; Context with MQPMO_PASS_IDENTITY_CONTEXT or MQPMO_PASS_ALL_CONTEXT |
| MQOD | StrucId to ObjectQMgrName; DynamicQName for MQOPEN; AlternateUserId with the option for it |

These are the fields which the IBM MQ 9.4 Developing Applications Reference (pp. 339 to 359, 391 to 427, 444 to 447, 464 to 473, 667, 689, 723, 745) does not call output or ignored. The initial values of the copybooks (`CMQMDV`, `CMQPMOV`, `CMQGMOV`, `CMQODV`) are values.

**After the call exactly what the client wrote has a value.** "Other parameters are unchanged" after a failure (p. 846): then DataLength and Hobj keep what they had. This program gets a message of 5 bytes into a buffer of 100. With `cobaltite run --preprocess --dialect MF --input mq.toml REPLY.cbl` it shows `HELLO               |`, and stops at the last `DISPLAY` with `BUF is used, but what is in it is not known`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 QM PIC X(48) VALUE 'QM1'.
       01 H PIC S9(9) BINARY.
       01 O PIC S9(9) BINARY.
       01 OPTS PIC S9(9) BINARY VALUE 17.
       01 CC PIC S9(9) BINARY.
       01 RC PIC S9(9) BINARY.
       01 L PIC S9(9) BINARY.
       01 D PIC S9(9) BINARY.
       01 W PIC X(100).
       01 P POINTER.
       01 OD.
           COPY CMQODV.
       01 MD.
           COPY CMQMDV.
       01 PMO.
           COPY CMQPMOV.
       01 GMO.
           COPY CMQGMOV.
       LINKAGE SECTION.
       01 BUF PIC X(100).
       PROCEDURE DIVISION.
           CALL 'CBL_ALLOC_MEM' USING P BY VALUE 100 0
           SET ADDRESS OF BUF TO P
           CALL 'MQCONN' USING QM H CC RC
           IF CC = 2 DISPLAY 'NO CONNECTION ' RC STOP RUN END-IF
           MOVE 'CBL.REPLY' TO MQOD-OBJECTNAME
           CALL 'MQOPEN' USING H OD OPTS O CC RC
           MOVE 273 TO MQMD-ENCODING
           MOVE 819 TO MQMD-CODEDCHARSETID
           MOVE 'HELLO' TO BUF(1:5)
           MOVE 5 TO L
           CALL 'MQPUT' USING H O MD PMO L BUF CC RC
           MOVE 100 TO L
           CALL 'MQGET' USING H O MD GMO L BUF D CC RC
           MOVE BUF(1:D) TO W
           DISPLAY W(1:20) '|'
           DISPLAY BUF
           STOP RUN.
```

- **What to do:** use only what came, as `MOVE BUF(1:D) TO W` does. Or write `MOVE SPACES TO BUF` before the MQGET: then the last `DISPLAY` shows the message and spaces.
- **Hconn after a failed MQCONN or MQCONNX is undefined** (pp. 638, 641, 643). Its use stops the run: `H is used, but what is in it is not known, as it comes from CALL 'MQCONN', which failed`. Look at CompCode first, as the program does, or write `MOVE 0 TO H` where the call failed.
- An argument `BY CONTENT` is copied before the call. After a shorter record or such an `ACCEPT` the whole item has to have a value for that.

### Encoding

The mode does not set or convert MQMD-ENCODING: the queue manager gets what the program put there. An MQPUT or MQPUT1 whose Encoding is not made of one constant of each kind is refused (q103990_, q091390_).

- IBM MQ 9.4 q091390_ gives MQENC_NATIVE 17 for Micro Focus COBOL on Windows and no value for Micro Focus COBOL on Linux or AIX. So the copybooks which come with Cobaltite give MQENC-NATIVE no value.
- A program which moves it into MQMD-ENCODING moves the bytes the item has without a value, which are no encoding: the MQPUT is refused, after MQCONN and MQOPEN were made.

The mode does not choose a CCSID either: MQMD-CODEDCHARSETID must be the CCSID of the data. An MQPUT or MQPUT1 with MQCCSI_Q_MGR (0) or another value of 0 or less is refused, and so is an MQGET with MQGMO_CONVERT and such a value (q097390_).

- With MQCCSI_Q_MGR the C client labels the message with a CCSID it takes from its environment. No page found says how ([evidence.md](../evidence/cics-mq.md#ibm-mq-client-ccsid)), and that CCSID need not be the encoding of the program: a Shift_JIS program could put Shift_JIS bytes labelled UTF-8.
