# 查找记录：CICS、IMS 和 IBM MQ

[English](../../evidence/cics-mq.md) · 简体中文 · [日本語](../../ja/evidence/cics-mq.md)

本文是英文版 [`docs/evidence/cics-mq.md`](../../evidence/cics-mq.md) 的翻译，以英文版为准。

属于 [查找记录](README.md)。相关：[文档目录](../README.md#文档目录)

<a id="cics-five-options-of-enterprise-developer"></a>

## CICS：Enterprise Developer 支持的五个选项

2026-12-21 查找了 CICS 对其他系统的 `SYSID`、带 `RBA` 和 `XRBA` 的 `WRITE`、`READNEXT` 和 `READPREV` 的 `TOKEN`、`SEND MAP` 的 `SET` 以及容器转换的做法。结论见 [cics.md](../execution/cics.md#five-options-of-enterprise-developer)。

找到的：

- `reference/micro-focus/other-books/cics-support.tsv` 和页面 `HRRHCAPI*.html` 中 Enterprise Developer 11.0 的标签：只有标签，没有行为。
- `https://publibfp.dhe.ibm.com/epubs/pdf/` 上的 CICS TS 5.3 Application Programming Reference SC34-7402-00（`dfhp4h00.pdf`）、Application Programming Guide SC34-7401-00（`dfhp3h00.pdf`）和 Intercommunication Guide SC34-7415-00（`dfht1h00.pdf`）；还有 5.2 的（`dfhp4g00`、`dfhp3g00`、`dfht1g00`）。没有存入 `reference/`（每个 3.5 到 5.9 MB）。
- 通过网页抓取读到的 CICS TS 6.x 和 5.6 的 READNEXT、WRITE、“CICS-supported conversions”（dfht8kn）和“Latin-1 and Latin-9”（dfht8c0067），以及 5.5 的 FILE attributes（dfha4_attributes）。
- `reference/ibm/` 中已有的 CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1（1991），“Full function BMS”，第 189 页：`SET` 的页面列表，以及数据流格式不保证不变。
- `SYSIDERR` 时 EIBRCODE 的第 1、2 字节：CICS TS 5.3 API 参考 SC34-7402-00，EIB 字段，EIBRCODE 注 1 和图 5（印刷页第 899 页，PDF 第 913 页），2026-12-21 用 `pdftotext -raw` 核对页面文字：X'0C00' 是“name not that of TCTSE”，X'0C04' 是“name not that of remote TCTSE”；EIBFN X'0E'（`LINK`）没有 `SYSIDERR` 一行。
- 对 ESDS 的 `WRITE` 的回退：CICS TS 5.3 Recovery and Restart Guide SC34-7424-00（同一位置的 `dfht2h00.pdf`，2026-12-21 依次尝试 `dfha*`、`dfhe*`、`dfhs1`、`dfht2` 到 `dfht5` 找到），“Transaction backout”，“BDAM files and VSAM ESDS files”（第 18、19 页）：“CICS cannot remove new records added by the unit of work”；全局用户出口 XFCLDEL 可以把记录标为已删除，没有它时“CICS handles the unit of work as backout-failed”；另见“Logical delete not performed”（第 24 页）。描述中两者都没有，所以这时的 `SYNCPOINT ROLLBACK` 仍被拒绝。
- `READNEXT` 和 `READPREV` 的 `TOKEN`（2026-12-22，用 `pdftotext -layout` 取出的 SC34-7402-00 文本）：READNEXT 第 457 页（“CICS supports only one TOKEN in a browse sequence”，“An UNLOCK in a browse invalidates the TOKEN returned by the last request”）和第 462 页（TOKEN、UPDATE：“If you specify UPDATE, you must also specify TOKEN”）；READPREV 第 472 页（它的 TOKEN 文本没有列出 `RESETBR`）；DELETE 第 150 页的 TOKEN（“returned on a previous READ UPDATE or BROWSE for UPDATE request”）和第 151 页的 RESP2 47；UNLOCK 第 721 和 722 页（“It only invalidates the TOKEN value so that it cannot be used to complete an update”；对 READNEXT 或 READPREV UPDATE 的 TOKEN，“the UNLOCK command invalidates the TOKEN value”）。

没有找到的：

- 在 CICS 的页面中，VSAM 怎样计算按输入顺序文件新记录的地址：WRITE 只说由 CICS 计算。Micro Focus 的 File Handler（Server Express 4.0 SP2，amc.rocketsoftware.co.jp 上的 `fhexfh.htm`，“Relative Byte Addressing”）说明了地址放在哪里，没有说明怎么计数。Enterprise Developer 11.0 的页面 EXTENDEDESDS（GUID-1833BA68）、EXTENDEDESDSXRBA（GUID-391E537A）和 SXRBAFORMAT（GUID-6996F4F6）只是打开扩展文件。网页搜索（`Enterprise Server ESDS "relative byte address" Micro Focus file handler record sequential RBA offset`；`z/OS DFSMS Using Data Sets "relative byte address" "control interval" ...`）找到了 File Handler 和 DFSMS 关于控制区间的页面，没有 CICS 的规则。
- BMS 用 `SET` 返回的数据流的字节：5.3 的 API 参考和 Application Programming Guide 都没有，SC33-0512-1 也没有。
- Enterprise Developer 的文件是否是 RLS 方式：READNEXT 和 READPREV 的页面（HRRHCAPIAR02、AR03）只有标签。
- 关于 `READNEXT` 和 `READPREV` 的 `TOKEN`，5.3 的 READNEXT、READPREV、REWRITE、DELETE 和 UNLOCK 页面都没有说明：对文件的 `REWRITE`、`DELETE` 或 `UNLOCK` 是否结束它没有指明的浏览令牌（被拒绝）；令牌失效后给出什么条件（`INVREQ` 47 的文本说的是为更新而读；47 是从 UNLOCK 推断的）；`RESETBR` 是否结束 `READPREV` 的令牌（从“only one active TOKEN at a time for a given REQID”推断）。
- CICS 的转换映像用哪种技术（往返、强制子集……）：dfhp3_dcprep 没有；网页搜索（`CICS "Enabling Unicode data conversion by z/OS" CONVERSION technique search order ...`）只找到 Db2 建议用 `ER`。
- CICS 自己的转换表的字节：“Earlier releases of CICS used a set of tables to carry out conversions, and conversions that use those tables continue to be supported”（Application Programming Guide 5.3，dfhp3_dcprep），但没有找到给出它们的页面。
- `https://www.ibm.com/docs/...` 和 `https://www.ibm.com/docs/en/SSGMCP_5.6.0/pdf/api-reference_pdf.pdf` 对 curl 回答 403；网页抓取能读 HTML 页面。`dfhp4h01.pdf` 回答 404。6.1 的 `dfha4_attributes` 回答 404。

<a id="cics-container-conversion"></a>
## CICS：容器的转换

2026-12-22 查找了 `FROMCODEPAGE` 和 `INTOCODEPAGE` 的代码页、`CONVERTST(NOCONVERT)` 的值，以及 CCSID 1201 和 1202 的字节序（台账 T0061）。结论见 [cics.md](../execution/cics.md#conversion-of-containers)。

找到的：

- 代码页的 IANA 名字：CICS TS 5.3 Intercommunication Guide SC34-7415-00（`dfht1h00.pdf`，`reference/ibm/`），第 35 章“CICS-supported conversions”（dfht8kn），表 33 到 69，第 361 到 373 页，用 `pdftotext -raw` 读取。
- 这些名字不区分大小写：IANA 注册表“Character Sets”（`https://www.iana.org/assignments/character-sets/character-sets.xhtml`）：“no distinction is made between use of upper and lower case letters”。
- `NOCONVERT` 在“CVDAs and numeric values”（dfha813）中是 734，已在 `crates/cobaltite-ir/src/cvda.txt` 中。
- 选项和条件：CICS TS 5.3 API 参考 SC34-7402-00，PUT CONTAINER（第 428 到 431 页）和 GET CONTAINER（第 284 到 288 页）。
- “Handling CCSID 1200”：Application Programming Guide 5.3 SC34-7401-00（dfhp3_dcprep，第 296 页）：除非字节顺序标记另有说明，1200 是大端；CICS 自己在 1200、1201 和 1202 之间转换。

没有找到的：

- CCSID 1201 和 1202 是哪种字节序（后来由 T0141 找到，见下）。查找过：上面三本 CICS TS 5.3 手册；z/OS 2.4 XML System Services SA38-0681-40（`reference/ibm/`，只有“UTF-16 (big endian) 1200”）；Enterprise COBOL 6.4 Language Reference（只有 big-endian、little-endian 和 byte order mark 这些词）；CDRA 包的索引 `tabindex.txt`（`reference/ibm-cdra/intro.zip`，只有 1200）。`https://www.ibm.com/docs/api/v1/content/...` 对 curl 返回 403，Wayback Machine 当时离线，`publibfp.dhe.ibm.com/epubs/pdf/` 上的 PDF 名 `cunu100_v2r3` 到 `cunu100_v2r5` 和 `cunu1a00` 到 `cunu1a30`（z/OS Unicode Services）返回 404。

### CCSID 1201 和 1202 的字节序

1201 是 UTF-16 大端，1202 是 UTF-16 小端；1200 也是 UTF-16 大端（2026-12-22 查找，台账 T0141）。IBM 的 CCSID 注册表和 CICS 自己的代码页表都这样写。

找到的：

- CICS TS 5.3 Internet Guide SC34-7416-00（`reference/ibm/cics-ts-5.3-internet-guide-sc34-7416-00.pdf`），附录 A“HTML coded character sets”，表 27，第 396 页：“Unicode UTF-16 big-endian utf-16be 1201”和“Unicode UTF-16 little-endian utf-16le 1202”；“UTF-16 utf-16 1200”。附录说“All of these values are valid for code page conversion options”，适用于 WEB RECEIVE 和 WEB SEND（客户端和服务器）、WEB CONVERSE、DOCUMENT RETRIEVE、WEB READ FORMFIELD 和 WEB STARTBROWSE FORMFIELD。
- CICS TS 5.2 Internet Guide SC34-7281-00（`reference/ibm/cics-ts-5.2-internet-guide-sc34-7281-00.pdf`）和 CICS TS 5.6 的页面“HTML coded character sets”（dfhtldy，`https://www.ibm.com/docs/en/SSGMCP_5.6.0/reference-connectivity/web/dfhtldy.html`，用 web fetch 读取）有相同的行。
- IBM Globalization 的 CCSID 信息文档（CDRA 注册表；Wayback 快照在 `reference/ibm/globalization-ccsid/`）：CCSID 1201（04B1，快照 2014-11-30）“Data is big endian order”，编码方案 7200；CCSID 1202（04B2，快照 2016-06-16）“Data is in little endian order”，编码方案 720B；CCSID 1200（04B0，快照 2016-03-27）“Data is big endian order”，编码方案 7200。
- 编码方案页面（`es.html`，快照 2018-04-05）：7200 是“Unicode, UCS-2, including UTF-16 to allow for support of surrogates, Big Endian order”；720B 相同，但是“Little Endian order”。
- 这两个页面只在私用区上不同：1200 是“PUA of the BMP is IBM default in the last 256 code positions”，1201 是“PUA of the BMP is generic UDCs in all code positions”（同上页面）。推论，IBM 没有明说：1200 和 1201 之间的转换中私用区保持不变，所以字节不变，但只限于没有字节顺序标记的 1200 数据；dfhp3_dcprep（5.3，第 296 页）说“CICS respects the byte order marker for inbound conversions”，所以带 BOM 的 1200 数据不会保持原来的字节。

仍未解决（与字节序无关）：

- 1201 或 1202 数据开头的字节顺序标记，CICS 是遵从还是去掉。dfhp3_dcprep（5.3，第 296 页）只说“CICS respects the byte order marker for inbound conversions”和“All outbound data for CCSID 1200 is UTF16-BE”；没有找到说明 1201 或 1202 数据中 BOM 作用的页面。
- 1200 数据开头的字节顺序标记，CICS 是否传下去（2026-12-22 查找，账本 T0147）。dfhp3_dcprep 说这个标记决定其余部分的字节序，但没有说标记本身是否保留。Cobaltite 拒绝这样的数据，因为其他来源说法不一致：
  - Unicode Standard 15.0，第 3 章，3.10 节（`reference/unicode/unicode-15.0-ch03.pdf`，第 131 页），D98：“In the UTF-16 encoding scheme, an initial byte sequence corresponding to U+FEFF is interpreted as a byte order mark ... The BOM is not considered part of the content of the text.” D96：“In UTF-16BE, an initial byte sequence <FE FF> is interpreted as U+FEFF zero width no-break space.”
  - IBM 的 CCSID 1200 文档给出编码方案 7200，“Big Endian order”，而不是 720F，后者“endianness is determined by byte order mark (BOM)”（`es.html`）。按 Unicode Standard，这样的数据开头的 FE FF 是内容（D96），不是标记。
  - CICS 仍说它对 1200“respects the byte order marker”，而只有 UTF-16 编码方案（D98，方案 720F）才有这个标记。Internet Guide 5.3 表 27 把 1200 叫作 `utf-16`，1201 叫作 `utf-16be`，但没有页面说转换之后写出什么。

查找过但没有新答案的：CICS TS 5.6“Unicode data”（gmgm001，只有 1200、13488 和 17584，没有 BOM 时都是大端）；IBM i 7.4“CCSID values defined on IBM i”（只有 1200 和 13488）；Db2 for LUW 11.5“Supported territory codes and code pages”（读过的部分只有 1200）。为了比较取了 CICS TS 4.x Internet Guide SC34-5445-00（`dfhtl00.pdf`），其中没有 UTF-16 字节序的表。有了这些来源，就不再需要 z/OS Unicode Services User's Guide 和 CDRA SC09-2190。

<a id="cics-ims-implementations"></a>
## CICS 与 IMS：实现与翻译器选项

**2026-12-22 查过，没有结果**（台账 T0071）。没有找到哪本手册写出 ED 的 EXECDLI 选项、ED 的 DFHEIBLK 布局、BMS 的字符集指令、ED 中与 `SYSEIB` 和 `NOLENGTH` 对应的选项，或 TXSeries 中 EIB 的编码。结论见 [precompilers.md](../execution/precompilers.md#子系统由产品决定不由方言决定)。

- Enterprise Developer 11.0 日文版：
  - `CICSECM` 的选项 `EXECDLI` 没有单独的页面；HRCORHCPRE01 只列出了它；
  - 没有页面给出 ED 的 DFHEIBLK 副本的布局；
  - 没有设定字符集的 BMS 指令（HRCORHBMSD01 的列表里没有）；
  - `CICSECM` 中没有与 `SYSEIB` 或 `NOLENGTH` 对应的选项（HRCORHCPRE01 里没有）。
- TXSeries for Multiplatforms 8.2（c_data_cnvrsn）与 10.1（数据转换概要；EBCDIC 与 ASCII 之间的转换）：IBM Docs 只返回目录，没有关于 EIB 编码或字节序的内容。
- 网络搜索：
  - `Enterprise Server MF_CHARSET EBCDIC CICS region CHARSET directive programs must match`：ED 2.3、3.0、7.0 中是同一段文字，没有专门针对 CICS 的内容；
  - `Enterprise Developer CICS EBCDIC program DFHAID BMS mapset compile EBCDIC`：找到 GUID-426871B3 和 IBM 关于 CICS 数据转换的页面，没有 ED 中 DFHAID 的值。
- IBM IMS 手册：`reference/` 中没有。PCB 的字节序依据其 COMP 声明，不另行引用。

<a id="mq-opentp1-implementations"></a>
## IBM MQ 与 OpenTP1：实现与数据

**2026-12-21 与 2026-12-22 查过，没有结果**（台账 T0072）。没有 Micro Focus 的页面说明 COBOL 程序怎样调用 MQ 或给出 MQ 的指令，IBM MQ 关于编码的页面 q091390_ 也没有给出 Linux 和 AIX 上 Micro Focus COBOL 的 MQENC_NATIVE。结论见 [precompilers.md](../execution/precompilers.md#子系统由产品决定不由方言决定)。

- 在 `reference/`（所有厂商）中 grep OpenTP1、MQSeries、WebSphere MQ、MQGET、MQCONN，只找到：
  - Server Express 4.0 SP2 的 `thesmc13.htm`（关于 ESMAC 跟踪的说明）；
  - Object COBOL 4.1 的 `prwrit.htm`（“MQSeries Three Tier”的 SERIAL 和 thread_safe）；
  - ED 与 Visual COBOL 日文版的目录（ES MQ 监听器、MQ-IMS 桥）。
- 用 curl 访问 ibm.com/docs：得到“IBM notice: The page you requested cannot be displayed”页面（拦截机器人）。页面改用网页抓取阅读，因此没有保存到 `reference/`。
- microfocus.com/documentation（ED 5.0 中 ES for .NET 的 MQI 页面 GUID-18144D1A-374C-4262-B077-9A03BDEC62D0，以及 ACUCOBOL 的页面）：403。dl.microfocus.com 重定向到 403。ACUCOBOL 的页面从 Wayback Machine 读取（id_，2024）。
- IBM MQ 9.4 的“Preparing COBOL programs in Linux”按主题 URL 只返回目录，因此改用 9.2 的页面 q028500_。
- Linux 和 AIX 上 Micro Focus COBOL 的 MQENC_NATIVE：q091390_ 中没有写。仍未解决。
- CSQUCVX 与 crtmqcvx 是否接受 COBOL：文档只写了 C（来自搜索结果，页面未打开）。
- ISO/IEC 1989:2014 样本：没有关于通信功能的内容（只是样本）。
- 下载：无。`reference/hitachi/3000-3-d55-a0.pdf` 由 T0066 保存，由 T0106 登记。

<a id="ibm-mq-calls"></a>

## IBM MQ：MQI 调用的页面

图导出识别的 14 个 MQI 调用以及 MQBACK、MQCMIT、MQINQ、MQSET 的参数和 MQOD 的布局，已从 IBM MQ 9.4.x 读到（台账 T0137，2026-12-22）。为 T0114 做的第一次查找只找到 MQCLOSE 和 MQBUFMH。MQCTL、MQDLTMH、MQDLTMP、MQINQMP、MQSETMP、MQSTAT 和 MQSUBRQ 这 7 个调用随后读到（台账 T0149，2026-12-22）。自台账 T0588（2026-12-26）起，图导出识别下表全部 25 个调用。

- **ibm.com/docs，2026-12-22：** 下载页面得到 HTTP 403（"IBM notice" 页面），与 T0072 相同。页面本身当时没有保存到那里。
- **Wayback Machine，2026-12-22：** 它对 `www.ibm.com/docs/en/ibm-mq/9.x` 的索引里，MQI 调用的页面很少。
  - 已读："MQCLOSE - Close object"（9.1，q101740_）和 "MQBUFMH - Convert buffer into message handle"（9.3，q101710_），各有 COBOL 调用形式以及每个参数的类型和方向。按存档返回的原样保存在 `reference/ibm-mq/`（`mq-9.1-q101740_-mqclose.html`、`mq-9.3-q101710_-mqbufmh.html`）。
  - 按所试的主题名在存档里找不到：MQBACK、MQBEGIN、MQCB、MQCMIT、MQCONN、MQCONNX、MQCRTMH、MQCTL、MQDISC、MQDLTMH、MQDLTMP。MQGET、MQINQ、MQOPEN、MQPUT、MQPUT1、MQSET、MQSTAT、MQSUB 和 MQSUBRQ 没有查到。
  - 旧的 Knowledge Center 网址（`support/knowledgecenter/SSFKSJ_9.1.0/com.ibm.mq.ref.dev.doc/`）在存档里有四个页面，都不是调用。
- **调用的名字：** q101740_ 提到 MQOPEN、MQSUB、MQCONN、MQCONNX、MQDISC、MQGET 和 MQCB 调用；q101710_ 提到 MQCRTMH、MQMHBUF 和 MQBEGIN；q097780_（MQMDE，9.3，T0072 时已读）提到 MQPUT、MQPUT1 和 MQGET。
- **用 WebFetch 读 IBM MQ 9.4.x，2026-12-22（台账 T0137）：** 经用户 2026-12-22 批准，通过 WebFetch 读取页面；curl 仍得到 403，Wayback Machine 没有 9.4.x 的副本（其 CDX 对 9.4 回答 "Temporarily Offline"，也没有返回任何调用）。页面 ID 取自 "Function calls"（q101640_）和 "Data types used in the MQI"（q093560_）的子链接。每个页面的摘录（调用、每个参数的类型行、COBOL 声明），而不是页面本身，保存在 `reference/ibm-mq/mq-9.4-<page>-<name>.md`。MQGET 和 MQINQ 的 CALL 语句 WebFetch 只给了概括，但参数的顺序和方向仍有明确说明。
- **各调用的参数，IBM MQ 9.4.x**（各调用页面上的 "Type: ... - input"、"output"、"input/output"；CompCode 和 Reason 总在最后）：

| 调用 | 页面 | 参数顺序及方向 |
| --- | --- | --- |
| MQBACK | q101690_ | Hconn in; CompCode out; Reason out |
| MQBEGIN | q101700_ | Hconn in; BeginOptions (MQBO) in/out; CompCode out; Reason out |
| MQBUFMH | q101710_ | Hconn in; Hmsg in; BufMsgHOpts (MQBMHO) in; MsgDesc (MQMD) in/out; BufferLength in; Buffer in/out; DataLength out; CompCode out; Reason out |
| MQCB | q101720_ | Hconn in; Operation in; CallbackDesc (MQCBD) in; Hobj in; MsgDesc (MQMD) in; GetMsgOpts (MQGMO) in; CompCode out; Reason out |
| MQCLOSE | q101740_ | Hconn in; Hobj in/out; Options in; CompCode out; Reason out |
| MQCMIT | q101750_ | Hconn in; CompCode out; Reason out |
| MQCONN | q101760_ | QMgrName (PIC X(48)) in; Hconn out; CompCode out; Reason out |
| MQCONNX | q101770_ | QMgrName (PIC X(48)) in; ConnectOpts (MQCNO) in/out; Hconn out; CompCode out; Reason out |
| MQCRTMH | q101780_ | Hconn in; CrtMsgHOpts (MQCMHO) in; Hmsg out; CompCode out; Reason out |
| MQCTL | q101790_ | Hconn in; Operation in; ControlOpts (MQCTLO) in; CompCode out; Reason out |
| MQDISC | q101800_ | Hconn in/out; CompCode out; Reason out |
| MQDLTMH | q101810_ | Hconn in; Hmsg in/out; DltMsgHOpts (MQDMHO) in; CompCode out; Reason out |
| MQDLTMP | q101820_ | Hconn in; Hmsg in; DltPropOpts (MQDMPO) in; Name (MQCHARV) in; CompCode out; Reason out |
| MQGET | q101830_ | Hconn in; Hobj in; MsgDesc (MQMD) in/out; GetMsgOpts (MQGMO) in/out; BufferLength in; Buffer out; DataLength out; CompCode out; Reason out |
| MQINQ | q101840_ | Hconn in; Hobj in; SelectorCount in; Selectors in; IntAttrCount in; IntAttrs out; CharAttrLength in; CharAttrs out; CompCode out; Reason out |
| MQINQMP | q101850_ | Hconn in; Hmsg in; InqPropOpts (MQIMPO) in/out; Name (MQCHARV) in/out; PropDesc (MQPD) out; Type in/out; ValueLength in; Value out; DataLength out; CompCode out; Reason out |
| MQMHBUF | q101860_ | Hconn in; Hmsg in; MsgHBufOpts (MQMHBO) in; Name (MQCHARV) in; MsgDesc (MQMD) in/out; BufferLength in; Buffer out; DataLength out; CompCode out; Reason out |
| MQOPEN | q101870_ | Hconn in; ObjDesc (MQOD) in/out; Options in; Hobj out; CompCode out; Reason out |
| MQPUT | q101880_ | Hconn in; Hobj in; MsgDesc (MQMD) in/out; PutMsgOpts (MQPMO) in/out; BufferLength in; Buffer in; CompCode out; Reason out |
| MQPUT1 | q101890_ | Hconn in; ObjDesc (MQOD) in/out; MsgDesc (MQMD) in/out; PutMsgOpts (MQPMO) in/out; BufferLength in; Buffer in; CompCode out; Reason out |
| MQSET | q101900_ | Hconn in; Hobj in; SelectorCount in; Selectors in; IntAttrCount in; IntAttrs in; CharAttrLength in; CharAttrs in; CompCode out; Reason out |
| MQSETMP | q101910_ | Hconn in; Hmsg in; SetPropOpts (MQSMPO) in; Name (MQCHARV) in; PropDesc (MQPD) in/out; Type in; ValueLength in; Value in; CompCode out; Reason out |
| MQSTAT | q101920_ | Hconn in; Type in; Stat (MQSTS) in/out; CompCode out; Reason out |
| MQSUB | q101930_ | Hconn in; SubDesc (MQSD) in/out; Hobj in/out; Hsub out; CompCode out; Reason out |
| MQSUBRQ | q101940_ | Hconn in; Hsub in; Action in; SubRqOpts (MQSRO) in/out; CompCode out; Reason out |

- **MQOD，IBM MQ 9.4.x q098100_（COBOL 声明）和 q098105_（字段详情）：** StrucId PIC X(4)，Version 和 ObjectType PIC S9(9) BINARY，然后是 MQOD-OBJECTNAME PIC X(48)、ObjectQMgrName X(48)、DynamicQName X(48)、AlternateUserId X(12)；其后是 RecsPresent、KnownDestCount、UnknownDestCount、InvalidDestCount、ObjectRecOffset 和 ResponseRecOffset PIC S9(9) BINARY，ObjectRecPtr 和 ResponseRecPtr POINTER，AlternateSecurityId X(40)，ResolvedQName X(48)，ResolvedQMgrName X(48)，三个 MQCHARV 组（ObjectString、SelectionString、ResObjectString）和 ResolvedType PIC S9(9) BINARY。这些字段的结构版本见下文。
  - ObjectName："This is the local name of the object as defined on the queue manager identified by ObjectQMgrName"；"an input/output field for the MQOPEN call when ObjectName is the name of a model queue"，"an input-only field in all other cases"；长度为 MQ_Q_NAME_LENGTH。
  - 页面没有给出字节偏移。按声明推算：ObjectName 是第 12-59 字节（偏移 12，长度 48）；第 1 版字段到 168 结束；ObjectRecPtr 之后的偏移取决于 POINTER 的大小（见下文）。
- **另外 7 个调用，IBM MQ 9.4.x（台账 T0149，2026-12-22）：** 调用页面上的 COBOL 声明。
  - 句柄和计数为 PIC S9(9) BINARY；Hmsg 为 PIC S9(18) BINARY（MQDLTMP、MQINQMP、MQSETMP；MQDLTMH 页面没有声明 HMSG）；Value 为 PIC X(n)。
  - 选项结构用 COPY 引入：CMQCTLOV（MQCTL）、CMQDMHOL（MQDLTMH，是不带初值的 L 文件）、CMQDMPOV、CMQCHRVV（Name）、CMQIMPOV、CMQPDV、CMQSMPOV、CMQSTSV、CMQSROV。
  - MQSUBRQ：Action 唯一有效的值是 MQSR_ACTION_PUBLICATION。MQSTAT：重连类状态只对客户端连接有效。MQSETMP：IBM COBOL for z/OS 不支持 MQTYPE_FLOAT32 和 MQTYPE_FLOAT64。MQCTL：z/OS 上的 CICS 和非线程库不支持 MQOP_START。
- **MQCB_FUNCTION（q101730_），台账 T0588，2026-12-26：** 读自整本 `reference/ibm-mq/mq94.refdev.pdf`（IBM MQ 9.4 Developing Applications Reference 第 622-623 页）：“No entry point called MQCB_FUNCTION is provided by the queue manager”；该定义只描述传给 MQCBD 所指定回调的参数：Hconn（MQHCONN）input、MsgDesc（MQMD）input、GetMsgOpts（MQGMO）input、Buffer input、Context（MQCBC）input/output。页面没有 COBOL 调用形式。因此它在图导出中不是 MQI 调用，模式 "ibm-mq" 仍拒绝 MQCB。
- **MQOD 和选项结构中 POINTER 的大小，台账 T0602，2026-12-26：** 读自 `reference/ibm-mq/mq94.refdev.pdf`。没有页面给出唯一的大小；它取决于平台。
  - MQOD_CURRENT_LENGTH：“(value differs by platform or version)”（p. 100）。
  - MQPTR：“A pointer must be aligned on its natural boundary; this is a 16-byte boundary on IBM i, and an 8-byte boundary on other platforms”（p. 182）。
  - “Coding standards on 64-bit platforms”：32 位 AIX 和 Linux 应用中指针为 4 字节，64 位中为 8 字节（p. 972）。
  - “Rules for mapping the MQI structures consistently”（p. 199）和 MQCHARV 声明的注（p. 238）：COBOL 没有指针时，指针字段声明为 “of the appropriate length” 的字节串，页面没有给出该长度。
  - 结论：副本把字段声明为 POINTER，所以在图导出中它和程序存储规则中的 POINTER 一样长（IBM 为 4，Micro Focus 为 4，P64 下为 8）；规则没有给出大小时，含 POINTER 的组没有长度，其字段都不加以区分，只有实参整体。用长度不同的字节串代替 POINTER 时，从第一个指针起的字段都不区分。
- **MQOD 的版本（q098100_ p. 438，q098105_ pp. 442-452）：** 字段表在 AlternateUserId 之后写着 “The remaining fields are ignored if Version is less than MQOD_VERSION_2”，在 ResponseRecPtr 之后写 “... MQOD_VERSION_3”，在 ResolvedQMgrName 之后写 “... MQOD_VERSION_4”。KnownDestCount、UnknownDestCount 和 InvalidDestCount 的字段说明则写 “ignored if Version is less than MQOD_VERSION_1”；这里以字段表为准，因为版本 1 的 MQOD 有 168 字节，这些字段在其后。
  - 字段说明给出的方向：ObjectRecPtr、ResponseRecPtr、AlternateSecurityId 为 input；ResolvedQName、ResolvedQMgrName 为 output；ObjectString 为 input。
  - 由措辞推断的方向，因为页面既没有称它们为 input 也没有称为 output：SelectionString 为 input（“If SelectionString is provided in these cases, the call fails”，p. 451）；ResObjectString 为 output（“If this field is omitted (that is ResObjectString.VSBufSize is zero) then the ResObjectString will not be returned, but the length will be returned in ResObjectString.VSLength”，pp. 451-452）；ResolvedType 为 output（“The type of the resolved (base) object being opened”，p. 452）。
- **7 个调用的选项结构（台账 T0602，2026-12-26）：** 读自 `mq94.refdev.pdf`；页面 ID 取自 q093560_ 的子页列表。字段说明子页无法打开以取得其 ID：`www.ibm.com/docs` 对浏览器返回 HTTP 403，Wayback Machine 暂时离线。每个结构的 COBOL 声明和字段说明都在书中。
  - MQCTLO（q095800_，pp. 291-294）：StrucId X(4)，Version、Options、Reserved S9(9) BINARY，ConnectionArea POINTER。StrucId、Version、Options 为 input；Reserved “a reserved field. The value must be zero”（没有方向，没有边）；ConnectionArea “an input and output field to the callback function”。概述称 MQCTLO 为 “an input and output parameter on the MQCTL call”；MQCTL 的页面（q101790_）写的是 input。
  - MQDMHO（q096320_，pp. 310-312）和 MQDMPO（q096430_，pp. 312-315）：StrucId X(4)，Version、Options S9(9) BINARY，全部 “always an input field”。
  - MQIMPO（q097210_，pp. 367-376）：StrucId X(4)，然后 Version、Options、RequestedEncoding、RequestedCCSID、ReturnedEncoding、ReturnedCCSID S9(9) BINARY。StrucId、Version、Options 为 input；ReturnedEncoding 和 ReturnedCCSID “On output”；RequestedEncoding 和 RequestedCCSID（p. 375）没有写方向，但 Options 写着 “set to the input value of RequestedCCSID and RequestedEncoding”（p. 371）：input。COBOL 声明（p. 368）没有给 MQIMPO-RESERVED1 写 PICTURE，MQIMPO-RETURNEDNAME 只有 VSPTR、VSOFFSET 和 VSCCSID，MQIMPO-TYPESTRING 写成 PIC S9(9) BINARY，而 TypeString 是 MQCHAR8：从 Reserved1 起的位置无法由它得出。
  - MQSMPO（q100270_，pp. 555-559）：StrucId X(4)，Version、Options、ValueEncoding、ValueCCSID S9(9) BINARY，全部 “always an input field”。
  - MQSRO（q100400_，pp. 559-561）：StrucId X(4)，Version、Options、NumPubs S9(9) BINARY。StrucId、Version 为 input；NumPubs “an output field”；Options 没有写方向；“One of the following options must be specified”（p. 561）：推断为 input。
  - MQSTS（q100520_，pp. 562-571）：StrucId X(4)；Version、CompCode、Reason、PutSuccessCount、PutWarningCount、PutFailureCount、ObjectType S9(9) BINARY；ObjectName、ObjectQMgrName、ResolvedObjectName、ResolvedQMgrName X(48)；然后 ObjectString 和 SubName（MQCHARV）、OpenOptions、SubOptions S9(9) BINARY，“ignored if Version is less than MQSTS_VERSION_2”。StrucId 和 Version 为 input，其余为 output。
  - MQCHARV（q094690_，pp. 237-241）：VSPTR POINTER，VSOFFSET、VSBUFSIZE、VSLENGTH、VSCCSID S9(9) BINARY（p. 238）。作为 output 字段时（p. 240）：VSBufSize “must be initialised with the length of the buffer provided”；VSPtr 或 VSOffset “specify the variable length string”；所以这三个被读取。VSLength 被返回（p. 451）。VSCCSID 是 “the character set identifier of the variable length string”；在 ResObjectString 和 MQSTS 中调用是读取还是返回它，页面没有说明，所以图导出两者都算。
- **未读：** 作为图导出结构的 MQPD（q098510_）和 MQCHARV 的 Name 参数。结构 MQMD、MQPMO、MQGMO、MQCNO、MQCSP 和 MQSD 见 [IBM MQ：结构和 Encoding 字段](#ibm-mq-structures)。

<a id="ibm-mq-structures"></a>

## IBM MQ：结构和 Encoding 字段

IBM MQ 9.4.x 页面上 MQMD、MQPMO 和 MQGMO 的 COBOL 布局是完整的；MQCNO 只到第 5 版完整，MQCSP 只到 Reserved2，MQSD 没有可用的 COBOL 声明。MQENC_NATIVE 为 Windows 上的 Micro Focus COBOL 单列一个值 17（二进制整数为 NORMAL，最高有效字节在前），而 Windows 本身是 546（REVERSED）；没有页面给出 Linux 上 Micro Focus COBOL 的值。

- **读取方式（台账 T0149，2026-12-22）：** 用 WebFetch 读 `https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/<page>.html`，页面 ID 取自 "Data types used in the MQI"（q093560_）的子链接；curl 仍得到 403。摘录在 `reference/ibm-mq/mq-9.4-<page>-<name>.md`。
- **偏移是推算的，不是页面写的：** 没有页面给出字节偏移或结构长度。下面的偏移按声明顺序把 COBOL 项的大小相加：X(n) 为 n 字节，S9(9) BINARY 为 4，S9(18) BINARY 为 8，POINTER 为 p（4 或 8）。不加填充字节：声明里没有 SYNCHRONIZED。q023750_ 只要求 "Align your IBM MQ structures on word boundaries before passing them to the MQI calls."
- **初值：** 取自各结构页面的表；"¬" 表示一个空格，"Null string or blanks" 在 C 以外表示空格。后缀为 V 的 COPY 文件带初值，后缀为 L 的不带（q023730_）。MQMD（q097390_）、MQPMO（q098650_）、MQCNO（q095410_）和 MQCSP（q095610_）的页面说 COPY 文件包含当前版本，但 Version 设为第 1 版；MQGMO 和 MQSD 的页面没有这样说。

| 结构 | 页面 | 当前版本 | COPY 文件中的 Version | 各版本新增的字段 | 各版本的结束位置（推算） |
| --- | --- | --- | --- | --- | --- |
| MQMD | q097390_ | 2 | 1 | 1: StrucId～ApplOriginData（24 个字段）; 2: GroupId, MsgSeqNumber, Offset, MsgFlags, OriginalLength | 1: 324; 2: 364 |
| MQPMO | q098650_ | 3 | 1 | 1: StrucId～ResolvedQMgrName; 2: RecsPresent～ResponseRecPtr; 3: OriginalMsgHandle, NewMsgHandle, Action, PubLevel | 1: 128; 2: 144+2p; 3: 168+2p |
| MQGMO | q096710_, q096715_ | 4 | 1 | 1: StrucId～ResolvedQName; 2: MatchOptions, GroupStatus, SegmentStatus, Segmentation, Reserved1; 3: MsgToken, ReturnedLength; 4: Reserved2, MsgHandle | 1: 72; 2: 80; 3: 100; 4: 112 |
| MQCNO | q095410_ | 8 | 1 | 1: StrucId, Version, Options; 2: ClientConnOffset, ClientConnPtr; 3: ConnTag; 4: SSLConfigPtr, SSLConfigOffset; 5: ConnectionId, SecurityParmsOffset, SecurityParmsPtr; 6: Reserved, CCDTUrlLength, CCDTUrlPtr, CCDTUrlOffset; 7: ApplName, Reserved2; 8: BalanceParmsOffset, BalanceParmsPtr | 1: 12; 2: 16+p; 3: 144+p; 4: 148+2p; 5: 176+3p; 6～8：无 |
| MQCSP | q095610_, q095615_ | 3 | 1（q095615_ 写作 3） | 1: StrucId～CSPPasswordLength; 2: Reserved3, InitialKeyPtr, InitialKeyOffset, InitialKeyLength; 3: Reserved4, TokenPtr, TokenOffset, TokenLength | 无；Reserved2 从 24+p 开始 |
| MQSD | q100010_ | 1 | 1 | 只有第 1 版 | 无 |

| MQMD 字段 | PIC | 偏移 | 初值 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQMD_STRUC_ID |
| Version | S9(9) BINARY | 4 | MQMD_VERSION_1 (1) |
| Report | S9(9) BINARY | 8 | MQRO_NONE (0) |
| MsgType | S9(9) BINARY | 12 | MQMT_DATAGRAM (8) |
| Expiry | S9(9) BINARY | 16 | MQEI_UNLIMITED (-1) |
| Feedback | S9(9) BINARY | 20 | MQFB_NONE (0) |
| Encoding | S9(9) BINARY | 24 | MQENC_NATIVE（"Depends on environment"） |
| CodedCharSetId | S9(9) BINARY | 28 | MQCCSI_Q_MGR (0) |
| Format | X(8) | 32 | MQFMT_NONE（空格） |
| Priority | S9(9) BINARY | 40 | MQPRI_PRIORITY_AS_Q_DEF (-1) |
| Persistence | S9(9) BINARY | 44 | MQPER_PERSISTENCE_AS_Q_DEF (2) |
| MsgId | X(24) | 48 | MQMI_NONE（空值） |
| CorrelId | X(24) | 72 | MQCI_NONE（空值） |
| BackoutCount | S9(9) BINARY | 96 | 0 |
| ReplyToQ | X(48) | 100 | 空格 |
| ReplyToQMgr | X(48) | 148 | 空格 |
| UserIdentifier | X(12) | 196 | 空格 |
| AccountingToken | X(32) | 208 | MQACT_NONE（空值） |
| ApplIdentityData | X(32) | 240 | 空格 |
| PutApplType | S9(9) BINARY | 272 | MQAT_NO_CONTEXT (0) |
| PutApplName | X(28) | 276 | 空格 |
| PutDate | X(8) | 304 | 空格 |
| PutTime | X(8) | 312 | 空格 |
| ApplOriginData | X(4) | 320 | 空格 |
| GroupId | X(24) | 324 | MQGI_NONE（空值） |
| MsgSeqNumber | S9(9) BINARY | 348 | 1 |
| Offset | S9(9) BINARY | 352 | 0 |
| MsgFlags | S9(9) BINARY | 356 | MQMF_NONE (0) |
| OriginalLength | S9(9) BINARY | 360 | MQOL_UNDEFINED (-1) |

| MQPMO 字段 | PIC | 偏移 | 初值 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQPMO_STRUC_ID ('PMO¬') |
| Version | S9(9) BINARY | 4 | MQPMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQPMO_NONE (0) |
| Timeout | S9(9) BINARY | 12 | -1 |
| Context | S9(9) BINARY | 16 | 0 |
| KnownDestCount | S9(9) BINARY | 20 | 0 |
| UnknownDestCount | S9(9) BINARY | 24 | 0 |
| InvalidDestCount | S9(9) BINARY | 28 | 0 |
| ResolvedQName | X(48) | 32 | 空格 |
| ResolvedQMgrName | X(48) | 80 | 空格 |
| RecsPresent | S9(9) BINARY | 128 | 0 |
| PutMsgRecFields | S9(9) BINARY | 132 | MQPMRF_NONE (0) |
| PutMsgRecOffset | S9(9) BINARY | 136 | 0 |
| ResponseRecOffset | S9(9) BINARY | 140 | 0 |
| PutMsgRecPtr | POINTER | 144 | 空指针 |
| ResponseRecPtr | POINTER | 144+p | 空指针 |
| OriginalMsgHandle | S9(18) BINARY | 144+2p | MQHM_NONE (0) |
| NewMsgHandle | S9(18) BINARY | 152+2p | MQHM_NONE (0) |
| Action | S9(9) BINARY | 160+2p | MQACTP_NEW (0) |
| PubLevel | S9(9) BINARY | 164+2p | 9 |

| MQGMO 字段 | PIC | 偏移 | 初值 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQGMO_STRUC_ID ('GMO¬') |
| Version | S9(9) BINARY | 4 | MQGMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQGMO_NO_WAIT (0) |
| WaitInterval | S9(9) BINARY | 12 | 0 |
| Signal1 | S9(9) BINARY; z/OS 上为 POINTER | 16 | 0; z/OS 上为空指针 |
| Signal2 | S9(9) BINARY | 20 | 0 |
| ResolvedQName | X(48) | 24 | 空格 |
| MatchOptions | S9(9) BINARY | 72 | MQMO_MATCH_MSG_ID + MQMO_MATCH_CORREL_ID (3) |
| GroupStatus | X | 76 | MQGS_NOT_IN_GROUP ('¬') |
| SegmentStatus | X | 77 | MQSS_NOT_A_SEGMENT ('¬') |
| Segmentation | X | 78 | MQSEG_INHIBITED ('¬') |
| Reserved1 | X | 79 | '¬' |
| MsgToken | X(16) | 80 | MQMTOK_NONE（空值） |
| ReturnedLength | S9(9) BINARY | 96 | MQRL_UNDEFINED (-1) |
| Reserved2 | S9(9) BINARY | 100 | '¬'（按页面原样） |
| MsgHandle | S9(18) BINARY | 104 | MQHM_NONE (0) |

- **页面上的缺陷和矛盾**（受影响之处不推算布局）：
  - MQCNO q095410_：第 6 到 8 版字段的 COBOL 行（MQCNO-CCDTURLLENGTH 到 MQCNO-BALANCEPARMSPTR）只有名字，没有 PIC。C 和 PL/I 声明给出 MQLONG/fixed bin(31)、pointer、MQBYTE4、MQCHAR28，但顺序是 CCDTUrlLength、CCDTUrlOffset、CCDTUrlPtr，而 COBOL 列的是 CCDTURLLENGTH、CCDTURLPTR、CCDTURLOFFSET。
  - MQCSP q095610_：两个 COBOL 块里都是 "15 MQCSP-RESERVED2         PIC X(4)."，但 C 声明和字段详情 q095615_ 把 Reserved2 写成 MQBYTE8（"A reserved field, required for pointer alignment on IBM i."）。表中 Version 的初值是 MQCSP_VERSION_1；q095615_ 却说 "The initial value of this field is MQCSP_VERSION_3."。表中 Reserved1 的初值是 "Null string or blanks"；q095615_ 却说 "The initial value of this field is all null."
  - MQSD q100010_：COBOL 声明从 "20  MQSD-OBJECTSTRING-VSPTR" 开始（没有 10 级 MQSD，没有 StrucId 到 SubExpiry），以 "20  MQSD-SELECTIONSTRING-SUBLEVEL" 和 "20  MQSD-SELECTIONSTRING-RESOBJSTRING" 结束，二者都是 PIC S9(9) BINARY，而 C 声明 SubLevel 为 MQLONG、ResObjectString 为 MQCHARV。9.3 的页面文字相同。C 的顺序是 StrucId、Version、Options、ObjectName（48）、AlternateUserId（12）、AlternateSecurityId（40）、SubExpiry、ObjectString、SubName、SubUserData（MQCHARV）、SubCorrelId（24）、PubPriority、PubAccountingToken（32）、PubApplIdentityData（32）、SelectionString、SubLevel、ResObjectString。
  - MQGMO q096710_：Reserved2 是 PIC S9(9) BINARY，初值却写作 '¬'。Signal1 在 z/OS 上是 POINTER，所以 z/OS 上其后的偏移取决于 p。
  - MQGMO 的版本：字段详情 q096715_ 说 MatchOptions 到 Reserved1 "ignored if Version is less than MQGMO_VERSION_2"，ReturnedLength 低于 3，Reserved2 和 MsgHandle 低于 4；MsgToken 为 "an MQGMO of version 3 or later must be supplied to the call."
- **Encoding（MQMD q097395_）：** "This specifies the numeric encoding of numeric data in the message"，不是 MQMD 本身的编码。
  - MQENC_NATIVE："The encoding is the default for the programming language and machine on which the application is running." "Applications that put messages usually specify MQENC_NATIVE." "Applications that retrieve messages must compare this field against the value MQENC_NATIVE"。
  - MQPUT 和 MQPUT1 时为输入，MQGET 时为输出，带 MQGMO_CONVERT 的 MQGET 时为输入/输出。q097390_："Data in MQMD must be in the character set and encoding of the local queue manager"。
  - 该字段是 32 位整数，分为子字段：整数位 28-31（MQENC_INTEGER_MASK 15），十进制位 24-27（240），浮点位 20-23（3840），保留位 0-19（q103950_、q091390_）。取值由每类各一个常量相加得到（q103990_）。
  - MQENC_INTEGER_NORMAL（1）："The least significant byte in the number has the highest address of any of the bytes in the number; the most significant byte has the lowest address"。MQENC_INTEGER_REVERSED（2）：同上，"with the bytes arranged in reverse order"（q103960_）。没有提到整数的大小。
  - 十进制 NORMAL 16、REVERSED 32；浮点 IEEE_NORMAL 256、IEEE_REVERSED 512、S390 768、TNS 1024（q091390_）。机器体系结构（q104010_）：IBM i、PowerPC 和 System/390 为 normal，Intel x86 为 reversed。
- **各平台的 MQENC_NATIVE（q091390_，"Table 1. Values of constants by platform"；拆分为各部分按 q103990_）：**

| MQENC_NATIVE，平台名按 q091390_ | 十进制 | 十六进制 | 整数部分 | 十进制部分 | 浮点部分 |
| --- | --- | --- | --- | --- | --- |
| IBM i | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Linux on SPARC | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux on x86 | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| AIX and Linux | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Windows | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Micro Focus COBOL on Windows | 17 | X'00000011' | NORMAL | NORMAL | UNDEFINED |
| z/OS | 785 | X'00000311' | NORMAL | NORMAL | S390 |

- **Micro Focus COBOL 与二进制项：**
  - 17 = MQENC_INTEGER_NORMAL + MQENC_DECIMAL_NORMAL：Windows 上的 Micro Focus COBOL，消息数据中的二进制整数最高有效字节在前，与 Windows 的 546 不同。
  - Linux 没有 Micro Focus 的行。"Preparing COBOL programs in Linux"（q028500_，develop）用 `cob64 -xvP amqsput.cbl -L... -lmqmcb` 编译 Micro Focus，没有字节序选项；IBM COBOL 用 `-q"BINARY(BE)" -q"FLOAT(BE)" -q"UTF16(BE)"`，没有任何解释。Windows 页面（q028680_）用 `cobol amq0put0 LITLINK`，CICS 用 `/LITLINK /NOTRUNC`。
  - 没有页面说明 MQI 期望 COBOL 程序传来的 MQMD、MQPMO、MQGMO 等结构中的二进制字段采用哪种字节序。
- **查过但没有结果：** Linux 或 AIX 上 Micro Focus COBOL 的 MQENC_NATIVE 值（q091390_、q028500_、q023730_、q023750_、q097395_）；关于 COBOL BINARY、COMP-5 或字节序的句子（q023750_、q023730_、q028680_、q028500_）；完整的 MQSD COBOL 声明（9.4.x 和 9.3 的 q100010_）。未读：MQSD（q100015_）和 MQPMO（q098655_）的字段详情。
- **结构中整数字段的字节序（台账 T0150，2026-12-23）：** 没有页面说明 MQI 以什么字节序从 COBOL 程序取这些字段。模式 "ibm-mq" 按程序在该处声明的项读取每个字段（BINARY 高位字节在前，COMP-5 按机器的字节序，依方言的规则），再把各页 C 声明中的本机 MQLONG 交给 C 客户端，因此 MQI 得到的是程序所持有的值。该处没有声明同样大小的二进制项的字段会被拒绝（[communication.md](../execution/communication.md#ibm-mq-the-mode-ibm-mq)）。

<a id="ibm-mq-client-ccsid"></a>
## IBM MQ：C 客户端的 CCSID

没有找到说明 C 客户端对 MQCCSI_Q_MGR（0）放入哪个 CCSID 的页面，因此模式 "ibm-mq" 拒绝带这个值的 MQPUT 或 MQPUT1，以及带 MQGMO_CONVERT 的 MQGET（[communication.md](../execution/communication.md#ibm-mq-the-mode-ibm-mq)）。

- `reference/ibm-mq`：MQMD 的摘录（q097390_）只给出初始值 MQCCSI_Q_MGR（0）；CodedCharSetId 的字段详情（q097395_）未摘录。
- `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=variables-mqccsid`，2026-12-23：curl 得到 HTTP 403，www.ibm.com/docs 的所有页面都如此。
- Wayback Machine 对该 URL 的 availability API，2026-12-23：没有快照。

<a id="ibm-mq-mock-pages"></a>
## IBM MQ：模式 "mock" 所依据的页面

IBM MQ 9.4 的三本手册已作为完整 PDF 存入 `reference/ibm-mq`（账本 T0345，2026-12-24）。除"未能确定"所列各点外，它们确定了 mock 需模仿的 12 个调用中队列管理器的行为。

- **读取方式：** `public.dhe.ibm.com/software/integration/wmq/docs/V9.4/PDFs/` 对 curl 返回 HTTP 200 并列出各手册；下载了 `mq94.refdev.pdf`、`mq94.develop.pdf` 和 `mq94.reference.pdf`（Last-Modified 2026-11-11）。`www.ibm.com/docs` 对 curl 仍返回 403；用 WebFetch 读取了主题页（q097395_、q096715_、q098655_、q101830_、q101870_、q101880_、q101890_、q101840_、q101900_、q101740_、q101760_、q101800_、q101750_、q101690_、q101700_、q102970_、q103130_ 至 q103300_、q026790_、q026800_、q026860_、q026865_、q026870_、q103830_），用于找到主题 ID 并核对 PDF 的文字相同。
- **条款：** 手册带有 IBM 的版权声明，未授权再分发正文（只授权示例程序，refdev p. 2158）。与这里所有手册一样，文件不进 Git；仓库只有 README 的行和 SHA256SUMS 的行。
- **主题 ID 与页码，`mq94.refdev.pdf`：** 常量 MQGMO_* p. 65、MQOO_* p. 101、MQPMO_* p. 106、MQCC_* p. 31、MQCO_* p. 50、MQMO_* p. 98、MQRC_* p. 120、MQIA_* p. 68、MQCA_* p. 19；MQGMO（q096710_/q096715_）pp. 320-356；MQMD（q097390_/q097395_）pp. 376-421；MQPMO（q098650_/q098655_）pp. 459-469；MQBACK（q101690_）p. 603；MQBEGIN（q101700_）p. 606；MQCLOSE（q101740_）p. 624；MQCMIT（q101750_）p. 631；MQCONN（q101760_）p. 635；MQDISC（q101800_）p. 658；MQGET（q101830_）p. 666；MQINQ（q101840_）p. 678；MQOPEN（q101870_）p. 704；MQPUT（q101880_）p. 721；MQPUT1（q101890_）p. 734；MQSET（q101900_）p. 744；队列管理器属性（q101960_）p. 768，MaxPriority 和 MaxUncommittedMsgs p. 794-795；队列属性（q102970_）p. 808，CurrentQDepth（q103130_）p. 817，MaxQDepth（q103290_）和 MsgDeliverySequence（q103300_）p. 827；返回码 p. 846；MQI 选项的校验规则（q103830_）pp. 847-849。
- **`mq94.develop.pdf`：** "Committing and backing out units of work"（q026790_）p. 919：在工作单元中取出的消息 "remains on the queue until the program commits"，因此回退后它留在原位置。
- **`mq94.reference.pdf`：** API 原因码从 p. 1135 起；2008（p. 1140）和 2022（p. 1147）说 MQINQ 按空间填入尽可能多的属性；2093-2096（p. 1178）指出各上下文选项所需的打开选项。

**没有任何页面确定的点（2026-12-24 在三本 PDF 和主题页中检索）：**

- 没有进行中的工作单元时的 MQCMIT 或 MQBACK：q101750_ 和 q101690_ 没有说返回什么；原因码 2012（reference p. 1142）也没有说。
- 生成的 MsgId 和 CorrelId 在 "AMQ" 与队列管理器名之后的字节："a product-specific implementation of a unique string"，含 "a value derived from the system clock"（refdev pp. 409-411）。只规定了唯一性。
- 多个错误同时成立时的检查顺序："the particular error reported depends on the implementation"（refdev p. 846）。
- MQBEGIN 取决于环境：MQI 客户端中为 2012，没有外部资源管理器时为 2121（警告）（q101700_，reference p. 1142）。
- 队列管理器从环境取得的上下文字段（UserIdentifier、AccountingToken、PutApplType、PutApplName；refdev pp. 413-419）：页面给出各平台的来源，而不是 mock 能知道的值。

<a id="ibm-mq-developers-licence"></a>
## IBM MQ：IBM MQ Advanced for Developers 的许可

2026-12-22 为 [communication.md](../execution/communication.md#ibm-mq-against-a-real-queue-manager) 检查（台账 T0116，T0130 扩大检索）：免费的开发者版能否在 EC2 构建机上的容器里运行，用于自动测试？其客户端能否在那里使用？

不明确。计划所用的一切由一份许可 L-HYGL-6STWD6 涵盖，但它是否允许在构建机上做自动测试尚无定论。许可允许多名开发者共用的服务器，用于内部开发和单元测试，IBM 的云策略也列出了 EC2。它禁止再分发、为第三方托管和逆向工程。所固定的 9.4.5.1 不收集使用数据，也不需要许可工具。不明确的是：自动测试是否算“unit testing”；找到的唯一一位 IBM 员工的回答（线索，不是证据）说，超出单元测试的测试流水线应当购买许可。

计划所用之物及其许可：

| 对象 | 版本 | 许可 |
| --- | --- | --- |
| 镜像 `icr.io/ibm-messaging/mq` | 9.4.5.1-r1 | L-HYGL-6STWD6，IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 |
| C 可再分发客户端 | 9.4.5.1 | L-HYGL-6STWD6（其 `Developer` 一组） |
| 从镜像复制的 `com.ibm.mq.allclient.jar` | 9.4.5.1 | L-HYGL-6STWD6（镜像只带 `Developer` 一组） |
| （不使用）Maven Central 的 `com.ibm.mq.allclient` | 9.4.5.1 | L-ASCR-N5A7RX：IBM MQ 9.4 - 02/2025；用于生产时适用 IPLA，用于评估或测试时适用评估许可 i125-5543-06（90 天）和 IPLA |
| （不使用）C 客户端、allclient | 10.0.1.0 | L-GWLM-M6WVZU（开发者版，10.0）；L-MKDD-7KHY2Q（付费版，10.0） |

### 开发者许可

L-HYGL-6STWD6 允许共用服务器上的内部开发和单元测试；它没有使用数据条款，该条款只在 10.0 的许可里。

- License Information 适用 International License Agreement for Non-Warranted Programs Z125-3301-14（i125-5589-06），通过 `https://www14.software.ibm.com/cgi-bin/weblap/lap.pl?la_formnum=Z125-3301-14&li_formnum=<许可>` 阅读。副本在 `reference/ibm/mq-licences/`。
  - L-HYGL-6STWD6，“IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 (5724-H72)”，所固定镜像的许可（ibm-messaging/mq-container 的 README，9.4.5 分支）。2026-12-22 取得的页面 SHA-256 为 b6f637a144a75a60bcef38c7bd80bd5f451afcae53cccd1c72395b3768763014。
  - L-GWLM-M6WVZU，“IBM MQ Advanced for Developers (Non-Warranted) 10.0 (5724-H72)”（mq-container 的 README，master 分支；SHA-256 36f1c8a161aad8c231744f41181999eba2e855ee7aec9653ae1210f8144a8a1c）。
- 两者的“Developer Limitation”相同：“Licensee can only use the Program as part of Licensee's internal development and unit testing on a developer machine. A developer machine is a physical or virtual desktop environment, running a primary operating system and the Program, both of which are accessible and used by no more than one specified developer.”
- 两者都追加：“DEVELOPER LIMITATION Notwithstanding any contrary terms in the Agreement, the Program may be installed for use on servers that allow the participation of multiple developers.”L-HYGL-6STWD6 还有：“the Program may be installed on multiple machines to run Native High Availability queue managers as part of Licensee's internal development and unit testing.”
- 两者都把“IBM MQ Client 9.4”（10.0 为“IBM MQ Client 10.0”）列为“Components Not Used for Establishing Required Entitlements”。
- 两者都没有计量单位（没有 PVU、VPC 或 Virtual Server 一节）：不计算任何数量。
- 只有 L-GWLM-M6WVZU（10.0）有“Deployment and Usage Data”：程序可能把指标发送给 IBM，其中包括“cloud provider, location, enterprise IP address”；“The Deployment and Usage Data feature is enabled by default”；关闭方法见 http://ibm.biz/mq-usage-metrics 。L-HYGL-6STWD6 没有这一节（weblap 页面和 9.4.5.1 C 客户端的 `lap/licenses/Developer/LI_en`，`grep -c "Usage Data"` = 0）。T0116 误把该条款写成两者共有。
- L-HYGL-6STWD6 的日文、中文、德文、法文本（9.4.5.1 C 客户端的 `LI_ja`、`LI_zh`、`LI_de`、`LI_fr`）把“unit testing”译为ユニット・テスト、单元测试、Komponententests 和 test d'unité，“servers that allow the participation of multiple developers”也照字面翻译。它们同样没有定义“unit testing”。
- mq-container 的 README 在 9.4.0 和 9.4.1 分支写的是 L-CLXQ-ADXTK3（“IBM MQ Advanced for Developers (Non-Warranted) 9.4”），在 9.4.2 到 9.4.5 分支写的是 L-HYGL-6STWD6（2026-12-22 阅读）。所以 9.4 的镜像并不都适用 L-HYGL-6STWD6：9.4 文档页面提到的 `9.4.0.30-r1` 出自 9.4.0 这条线。
- 多名开发者服务器的条款早于 9.4：L-APIG-BYHCL7（“... 9.2 - 07/2021”）、L-APIG-CAUEQC（“... 9.3”）和 L-CLXQ-ADXTK3 都有“participation of multiple developers”（weblap，2026-12-22）。
- Z125-3301-14 第 1 部分：
  - 1.a：“IBM software policies (such as backup, temporary use and IBM approved cloud environment) available at http://www.ibm.com/softwarepolicies apply to Licensee's use of Programs.”
  - “Licensee may not rent or lease a Program or provide commercial IT, hosting or timesharing services to any third party”；许可以“not reverse assembling, reverse compiling, translating, or reverse engineering the Program”为条件。
- ibm-messaging/mq-container 的 README（master）：“The IBM MQ Advanced for Developers license does not permit further distribution and the terms restrict usage to a developer machine”；Dockerfile 和脚本采用 Apache License 2.0。IBM MQ 9.4.x 的页面“IBM MQ Advanced for Developers container image”（SSFKSJ_9.4.0/container/developers-container-image.html）说法相同，列出 `icr.io/ibm-messaging/mq:9.4.0.30-r1` 和 `9.4.5.1-r1`，并说明该镜像不受支持。
  - “restrict usage to a developer machine”只是概括。License Information 另外允许多名开发者的服务器，而被许可方同意的是 License Information。
- IBM MQ 9.4.x“IBM MQ license information”（SSFKSJ_9.4.0/overview/q126140_.html）：“IBM MQ Advanced for Developers is available as a free download for development purposes”；“Attention: The IBM MQ license defines what is considered as development purposes.”“Support for development, test and staging environments may be obtained through purchasing IBM MQ for Non-Production Environment or IBM MQ Advanced for Non-Production Environment entitlement.”

### 使用数据

所固定的 9.4.5.1 没有 Deployment and Usage Data 收集；它从 IBM MQ 10.0.1 才开始，而且即使在那里，IBM MQ 本身也不发送任何东西。

- IBM MQ 10.0.x“IBM MQ Deployment and Usage Data collection”（ibm.biz/mq-usage-metrics 的目标，SSYHRD_10.0.0/overview/deployment_usage_data.html）：其 Multiplatforms、z/OS 和 Appliance 各页都带“MQ 10.0.1 Oct 2026”标记。
- “Deployment and usage data collection on Multiplatforms”（SSYHRD_10.0.0/overview/DistributedMetrics.html，标记“MQ 10.0.1 Oct 2026”）：
  - “By default, IBM MQ on Multiplatforms collects product deployment and usage data.”
  - “Data is collected by the IBM License Metric Tool (ILMT).”；数据“stored within the IBM MQ data path”，位于 `usage/installations/<installation_name>`；“IBM MQ itself never transmits this data to any remote systems”；没有 ILMT 时这些文件“would not normally leave the local environment”。
  - 用 `setmqinst -u DISABLED -n <installation_name>` 或 `-p <installation_path>` 关闭；`dspmqinst` 显示设置。
- IBM MQ 10.0.x 的 setmqinst（SSYHRD_10.0.0/refadmin/q083570_.html）：“-u DISABLED | ENABLED”，“Enable or disable the collection of usage metrics for this installation.”，标记“MQ 10.0.1 Oct 2026”。
- IBM MQ 9.4.x 的 setmqinst（SSFKSJ_9.4.0/refadmin/q083570_.html）：参数 -d、-i、-x、-n、-p、-l、-e；没有 -u，也没有使用数据。
- IBM MQ 9.4.x 没有相关页面：SSFKSJ_9.4.0/overview/DistributedMetrics.html 返回 404，`ibm-mq/9.4.x?topic=mq-deployment-usage-data-collection` 只给出索引。
- 镜像 9.4.5.1-r1（amd64 清单 sha256:a0f12c395731015e73a773e724001c43e987f07b1b58e20ffccc5be02bdafd52；层 sha256:4aadc448e5ec695e79e89a7ec7df1086b47bb89c56e8ef8c44705df337da3380 只列出文件，未运行）除 `Developer` 一组外不带其他许可。
- mq-container（9.4.5 和 master 分支：README、`docs/usage.md`、`docs/developer-config.md`、直到 10.0.1.0 的 CHANGELOG）没有提到使用数据或 `setmqinst -u`。

### Java 客户端

jar `com.ibm.mq.allclient.jar` 9.4.5.1 及其所需的 jar 就在开发者镜像里，可以在 L-HYGL-6STWD6 下从那里取得；Maven Central 上的副本适用另一许可，不使用。

- 镜像 9.4.5.1-r1（上述层）：`opt/mqm/java/lib/com.ibm.mq.allclient.jar`（8 490 137 字节，2026-05-09），还有 `com.ibm.mq.jakarta.client.jar`；`opt/mqm/lap/licenses/` 只有 `Developer/`（L-HYGL-6STWD6）。mq-container 的 Dockerfile（9.4.5 分支，`Dockerfile-server`）以 `genmqpkg_incjava=1` 和 `genmqpkg_incjre=1` 构建。
- IBM MQ 9.4.x“IBM MQ classes for JMS/Jakarta Messaging relocatable JAR files”（SSFKSJ_9.4.0/develop/q134770_.html）：“Within an enterprise, the following files can be moved to systems that need to run IBM MQ classes for JMS or IBM MQ classes for Jakarta Messaging:”，其中包括 `com.ibm.mq.allclient.jar`。
  - 该页列出 13 个文件。与 allclient jar 一起必需的是：“The Bouncy Castle security provider and CMS support JAR files are required.”（自 9.4.0 起为 `bcpkix-jdk18on.jar`、`bcprov-jdk18on.jar`、`bcutil-jdk18on.jar`）和“The org.json.jar file is required.”（用于 JSON 格式的 CCDT）。`jms.jar`“contains the JMS 1.1 and JMS 2.0 interfaces”；不用 JMS 时是否需要它，该页没有说。`fscontext.jar` 和 `providerutil.jar`“are required if your application performs JNDI lookups using a file system context”，测试不这样做。2026-12-22 通过网页抓取阅读。
  - 它们都在镜像的 `opt/mqm/java/lib/` 中（见上述层的清单），所以 Java 测试一起复制 `com.ibm.mq.allclient.jar`、三个 Bouncy Castle jar、`org.json.jar` 和 `jms.jar`。
  - 它们的许可同样是 L-HYGL-6STWD6。镜像的 `opt/mqm/lap/licenses/Developer/notices`（“NOTICES AND INFORMATION”，“IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024”；文件的 SHA-256 为 ff0b76057cbc6fe08aa10558e07e13c7217d59c5876effa20ead28c50b275e4f）列出 Bouncy Castle（`bcprov-jdk18on`、`bcpkix-jdk18on`、`bcutil-jdk18on`）、`javax.jms-api` 和 `jakarta.jms-api`，并说“the third party code identified below is subject to the terms and conditions of the IBM license agreement for the Program and not the license terms that may be contained in the notices below”。其中没有提到 `org.json`。
  - 镜像的 `opt/mqm/lap/licenses/Developer/non_ibm_license`（SHA-256 862f84946d8fa6f910dc46dc7b6ff5110f1618822f96ef1463d66070ef492794）即不受 IBM 协议约束的“Separately Licensed Code”，只列出 GPL 和 OFL 的部分（crmsh、DRBD、Pacemaker、Semeru Open Edition、IBM Plex 字体，以及容器和 Liberty 的部分），不含上述任何 jar。
- IBM MQ 9.4.x q126140_：客户端组件是“unlimited installs”，“will not be counted against your purchased IBM MQ entitlement”，且“The IBM MQ Clients ... are licensed under the IBM MQ Client license terms in the IBM MQ product license”（另见 .NET 客户端的 SSFKSJ_9.4.0/overview/q133770_.html）。
- Maven Central 上的 `com.ibm.mq.allclient`（“IBM MQ classes for JMS and Java”；10.0.1.0 的 jar，`Implementation-Version: 10.0.1.0 - p1001-L260922`，不含许可文件）。POM 写的是“IBM International Program License Agreement”：9.4.5.1 为 L-ASCR-N5A7RX，10.0.1.0 为 L-MKDD-7KHY2Q（POM 中的 csol/terms URL 是脚本页面，通过 weblap 阅读）。在 L-ASCR-N5A7RX 中，适用哪份协议由用途决定：
  - 开头：“If Licensee is obtaining the Program for purposes of productive use (other than evaluation, testing, trial "try or buy," or demonstration)”时，被许可方接受 IPLA；“If Licensee is obtaining the Program for the purpose of evaluation, testing, trial "try or buy," or demonstration (collectively, an "Evaluation")”时，被许可方同时接受 Evaluation License 和 IPLA。“The Evaluation License will apply during the term of Licensee's Evaluation.”；此后只有签订“a procurement agreement (e.g., the IBM International Passport Advantage ...)”才适用 IPLA。
  - “IBM MQ 9.4 - 02/2025 (Evaluation)”和“IBM MQ for Non-Production Environment 9.4 - 02/2025 (Evaluation)”：“If Client does not have previously agreed to license terms in effect for the Program, the International License Agreement for Evaluation of Programs (i125-5543-06) applies.”这句话只是指定评估程序的基础协议。“The evaluation period begins on the date that Licensee agrees to the terms of this Agreement and ends after 90 days.”；i125-5543-06：“Licensee will destroy the Program and all copies made of it within ten days of the end of the Evaluation Period.”
  - “IBM MQ 9.4 - 02/2025 (5724-H72)”：同一句话指定，没有约定条款时其基础协议为 IPLA（i125-3301-15）。“IBM MQ Client 9.4”属于“Components Not Used for Establishing Required Entitlements”；“Redistributables may be distributed, in object-code form, only as part of Licensee's value-added application that was developed using the Program”。
  - 因此我们的用途，即没有付费授权的测试，属于 Evaluation：来自 Maven 的 jar 将适用 90 天的评估许可。9.4.5.1 C 客户端的 `Production` 一组是同一文本（`lap/licenses/Production/LI_en`）。
  - IBM MQ 9.4.x“Obtaining the IBM MQ classes for JMS ... separately”（SSFKSJ_9.4.0/develop/q128170_.html）：Fix Central 的自解压 jar 显示同样两份协议。“Java application development using a Maven repository”（SSFKSJ_latest/develop/q133650_.html）没有提许可。
- 页面“IBM MQ Redistributable Components”（IBM MQ 10.0.x，通过网页抓取阅读；上级主题为“IBM MQ license information”，q126140_）把“IBM MQ Clients from IBM Fix Central”和“IBM MQ Java Client components from Maven”（com.ibm.mq.allclient）列为可在 IBM MQ、IBM MQ Advanced、Appliance 及 z/OS 各版本下再分发的组件，条件是“The queue manager to which the application connects must be entitled with one of the above Programs”。IBM MQ Advanced for Developers 不在该列表中，所以配合开发者版队列管理器什么都不能再分发。在我们自己的测试中使用客户端不是再分发。
- C 可再分发客户端，https://public.dhe.ibm.com/ibmdl/export/pub/software/websphere/messaging/mqdev/redist/ （2026-12-22 阅读）。每个压缩包都带两组许可：`lap/licenses/Developer/LI_*` 和 `lap/licenses/Production/LI_*`：
  - `9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz`（2026-05-07，SHA-256 d01fa65721639040755ab155291d1f6327bd429e4f503748abe0f3b3a04fa853）：Developer 是 L-HYGL-6STWD6，即镜像的许可；Production 是 L-ASCR-N5A7RX。其 `java/lib` 只有 `com.ibm.mq.tools.ras.jar`，没有 allclient。
  - `10.0.1.0-IBM-MQC-Redist-LinuxX64.tar.gz`（2026-10-13，SHA-256 f8f467d5e42001cc5cbe780b07d971fd2b0850de321753c4814ceced5248915e）：Developer 是 L-GWLM-M6WVZU；Production 是 L-MKDD-7KHY2Q 及 10.0 的其他版本。它还含 copybook `inc/CMQ*`。
- 两篇 IBM Developer 教程只作线索阅读，都没有写许可：developer.ibm.com/tutorials/mq-develop-mq-jms/（2026-09-24）从 Maven Central 取得 `com.ibm.mq.jakarta.client`；developer.ibm.com/tutorials/mq-connect-app-queue-manager-containers/（2026-06-14）以 `LICENSE=accept` 运行镜像。

### EC2 上的许可工具

不需要许可工具（IBM License Metric Tool、IBM License Service）：开发者许可不计算任何数量。

- IBM 软件策略“Eligible Public Cloud BYOSL Policy”（https://www.ibm.com/software/passportadvantage/eligible-public-cloud-byosl-policy ，2026-12-22 阅读，最后的变更记录为 2024 年 3 月）：
  - 它“allows you to deploy and execute on an Eligible Public Cloud (EPC) any IBM software licensed to you directly or through an authorized IBM reseller under IBM license terms, subject to the use authorizations and restrictions stated in the applicable governing license agreements”；其表格在 Amazon 下列出“EC2 Instances & Dedicated Instances (Inc., AWS Outpost instances)”，许可工具为“Traditional Deployments: IBM License Metric Tool”。
  - “The "Required IBM Licensing Tools" are mandatory only when deploying capacity-based products (i.e., those licensed using Processor Value Unit (PVU) or Virtual Processor Core (VPC) metrics).”
  - Note 1：“In all instances: 1 vCPU = 1 Core = 1 VPC = 70 PVUs”。
  - （http://www.ibm.com/softwarepolicies 重定向到 IBM Terms 的脚本页面，curl 读不到。）
- L-HYGL-6STWD6 没有 PVU 或 VPC 计量（见上）。
- IBM MQ 9.4.x“License annotations when building your own IBM MQ container image”（SSFKSJ_9.4.0/container/ctr_license_annot.html）：“IBM MQ Advanced for Developers (Non-Warranted)”的 productID 为“2f886a3eefbe4ccb89b2adb97c78b9cb”，productMetric 为“FREE”。这些注解由 IBM License Service 在“Kubernetes and Red Hat OpenShift Container Platform environments”中读取；计划只用普通 Docker。

### 密码 secret

镜像从文件 `/run/secrets/mqAppPassword` 读取 `app` 的密码（`admin` 的从 `/run/secrets/mqAdminPassword`）。

- mq-container，9.4.5 分支（提交 e5623790f0e6658267ef8a715ad844f35544a4aa），Apache License 2.0：
  - `docs/pluggable-connauth.md`：“`mqAppPassword` and `mqAdminPassword` secrets passed to the container are mounted under /run/secrets directory.”
  - `internal/simpleauth/simpleauth.go` 第 39 行：`const MQ_APP_USER_SECRET_PATH = "/run/secrets/mqAppPassword"`（文件的 SHA-256 为 47dc75af5acba1b5714a04aad48707a2a8ce88d5689c4cb4d7272b0ac8c80dd3）；`authservice/mqsimpleauth/src/simpleauth.h` 第 23 行：`#define MQ_APP_SECRET_FILE_DEFAULT "/run/secrets/mqAppPassword"`。
  - master（10.0.1.0）路径相同，并在该文件存在时记录 `MQ_APP_PASSWORD` 被忽略。
- 所以普通 Docker 不需要 Swarm：把一个文件以只读方式挂到该路径即可（`-v <文件>:/run/secrets/mqAppPassword:ro`）。

### 镜像及其配置

- icr.io，2026-12-22 用匿名令牌读取标签列表：最新的开发者镜像是 `9.4.5.1-r1`，索引摘要 `sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986`。虽然已有 10.0 的客户端（mq-container master 有 10.0.1.0 的变更记录），但还没有 10.0 的镜像。
- 镜像的开发者配置（mq-container，9.4.5 分支，`docs/developer-config.md` 和 `docs/usage.md`）：
  - `LICENSE=accept` 或 `view`；不设置时容器输出用法说明后停止。`MQ_QMGR_NAME` 指定队列管理器名。
  - 端口：1414 为监听器，9443 为 Web 控制台（`MQ_ENABLE_EMBEDDED_WEB_SERVER=false` 关闭它），9157 为 `MQ_ENABLE_METRICS=true` 时的指标。这些是队列管理器的 Prometheus 指标，不是使用数据。
  - 除非 `MQ_DEV=false`，会创建：队列 DEV.QUEUE.1 到 3、DEV.DEAD.LETTER.QUEUE，主题 DEV.BASE.TOPIC，通道 DEV.ADMIN.SVRCONN 和 DEV.APP.SVRCONN。
  - 从 9.4.0 起，`admin` 和 `app` 的密码只能来自 secret `mqAdminPassword` 和 `mqAppPassword`；`MQ_ADMIN_PASSWORD` 和 `MQ_APP_PASSWORD` 已弃用。示例用的是 Podman secret 和 Docker Swarm。
  - `/etc/mqm` 中的 MQSC 文件在创建队列管理器时执行；MQ 命令用 `docker exec` 执行，例如 `dspmq`。

### 不明确的

- 自动测试是否算“unit testing”。许可（五种语言）、IBM MQ license information、README 和文档页面都没有定义这个词。
  - Issue ibm-messaging/mq-container#484（2021-12-02，仍未关闭）正是就 Jenkins 工作机问这个问题。唯一的回答（2022-04-12）来自 IBM 员工 callumpjackson：GitHub 显示他在 mq-container 中没有角色，但他向 ibm-messaging/mq-helm 的提交带有地址 callumj@uk.ibm.com。他说该情形下的“test pipeline”“is not limited to "unit testing", and therefore should be licensed”，并应为 IBM License Service 设置许可注解。提问者随后问“How do you define unit testing?”，没有得到回答。当时开发者许可中已有多名开发者服务器的条款（L-APIG-BYHCL7，07/2021）。它只是线索，不是证据，且指向不利于自动测试的方向。
  - 我们的理解：这些测试在 Cobaltite 开发过程中检查其自身代码，由其开发者在共用的服务器上运行，不用于生产，也不为第三方服务。这属于“internal development”；是否也算“unit testing”只有 IBM 能说。IBM 为“development, test and staging environments”出售“IBM MQ Advanced for Non-Production Environment”。
  - 网络检索：`IBM MQ Advanced for Developers license terms "development" container icr.io/ibm-messaging/mq unit test`；`"MQ Advanced for Developers" license "unit testing" CI pipeline automated test allowed`；`"MQ Advanced for Developers" ライセンス ユニット・テスト 開発者のマシン CI`；`"IBM MQ Advanced for Developers" "unit testing" "multiple developers" servers license clarification shared test server`。找到 issue #484、9.0 到 9.4 的 IBM MQ license information、一个经销商页面、第三方许可博客（不是证据）和传单“WebSphere MQ Advanced for Developers”（public.dhe.ibm.com，MQ_Advanced_Developer_flyer_V3.pdf：“free to download for development & testing purposes on your desktop”；旧资料，且它声明不改变许可）。

### 没有找到的

- 无论请求哪种语言（表单的 `language=`、`lang=`），weblap 都给出英文文本；译文改从 C 客户端取得。
- 通过 `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=containers-mq-advanced-developers-container-image` 访问容器镜像页面只得到文档索引；带 SSFKSJ_9.4.0 的 URL 得到了该页面。www.ibm.com/docs 的页面对 curl 返回错误页面；它们通过网页抓取阅读。
- IBM Community 的帖子“mq license agreement”（2024-04）讲的是 `mqlicense -accept`，与这些问题无关。
- 镜像的 `notices` 和 `non_ibm_license` 中都没有 `org.json.jar` 的条目（检索了 `org.json`、`json-java`、`JSON in Java`；其中与 JSON 有关的条目属于 RapidJSON 等其他部分）。没有任何文件为它指定单独的许可，所以它作为程序的一部分随 L-HYGL-6STWD6 提供。（2026-12-22；文件取自镜像的层 sha256:4aadc448…，以流式读取，未运行。）
- q134770_ 对 curl 返回 403，Wayback Machine 中也没有；2026-12-22 通过网页抓取阅读。
- `reference/` 原先没有 IBM MQ 的手册或许可；许可文本现在在 `reference/ibm/mq-licences/`（README 和 SHA256SUMS 的登记待做）。

## CICS：NOLENGTH，以及 CICSECM 的 FUNCTION 和 OPTION（T0229，2026-12-22）

`NOLENGTH` 和 `CICSECM(FUNCTION=..., OPTION=...)` 的作用见 [cics.md](../execution/cics.md#nolength)。以下是查找记录。

- CICS TS 5.3 Application Programming Guide SC34-7401-00：第 89 页（`LENGTH`）、第 91 页（`NOLENGTH`）、关于引用修改的 COBOL 说明（第 38 页）和 C 的说明 "In effect, NOLENGTH is implicit for C programs"（第 48 页）。
- CICS TS 5.3 Application Programming Reference SC34-7402-00 第 10 页 "LENGTH options in CICS commands"：翻译器 "defaults certain lengths"；第 200 页，没有 `LENGTH` 时 `ENQ` 的 `RESOURCE` 是地址。
- 未找到：`NOLENGTH` 是否也使翻译器不生成 `FLENGTH`（在两本书中搜索 "NOLENGTH"、"default length"、"FLENGTH"）。使用 `NOLENGTH` 时，省略 `FLENGTH` 的命令被拒绝（报错）。
- Enterprise Developer 11.0（日文）：HRCORHCPRE02（`FUNCTION`）、HRCORHCPRE05（`OPTION`）、COBEC0016 和 COBEC0017（"an Unsupported Function abend call or a 'no-op' call"）、HCOMCMDEVES009（`FUNCTION=ABEND` 的异常终止码 `FUNC`）。不支持的命令是 `reference/micro-focus/other-books/cics-support.tsv` 中标为 "command not supported" 的命令。
- `CICSECM(OPTION=...)` 涉及哪些选项（T0229 的预审）：HRCORHCPRE05 说的是 "サポートされていないオプション"；消息区分被忽略的选项（COBEC0019I、COBEC1214I："treated as comments"）、不受支持的选项（COBEC0020W、COBEC1213E：注释、异常终止或 no-op，"depending on the options specified by the user"）和无效的选项（COBEC0021E、COBEC1210E：错误）。cics-support.tsv 中受支持命令的选项是 完全サポート、部分的サポート 或 構文チェック；構文許容（620 行）只出现在不支持的命令的选项上。未找到：把受支持命令的某个选项列为不受支持的页面，或说明命令页面上没有的选项是无效还是不受支持的页面。Cobaltite 对 IBM 执行的这类六个选项，对 Micro Focus 被拒绝（报错）。

<a id="bms-namel-dbcs"></a>
## CICS BMS：含 DBCS 字符的字段的 NAMEL（T0295，2026-12-23）

NAMEL，即输入字段的长度子字段，在这里按字节计数，DBCS 字符的字段也一样。这是从 LENGTH 和 GINIT 推断的：没有页面给出 DBCS 字段中长度子字段的单位（Guide 说 “characters”，但没有区分），而给出字段单位的页面都按字节计数。

- CICS TS 5.3 Application Programming Reference（SC34-7402-00），DFHMDF 的 `LENGTH`：“specifies the length (1-256 bytes) of the field”（第 940 页）；`GINIT`：“the length must be even and is the number of bytes in the string (that is, not the number of DBCS characters)”（第 939 页）；`SOSI`：SO 和 SI “both occupy a single screen position”（第 944 页）。
- CICS TS 5.3 Application Programming Guide（SC34-7401-00），“Formatted screen input”：“The length subfield tells how many characters were sent. A 3270 terminal sends only non-null characters”（第 817 页）。它没有谈到 DBCS 字段；输入子字段是 `LENGTH` 字节的字段。
- Enterprise Developer 11.0（日文），BMS 画面设计器的消息 CASXB0012E：“When PS=8, LENGTH= must be even”（`reference/micro-focus/enterprise-developer-11.0-ja/CASXB0000-CASXB0019-JUMP-OFF.html`）：纯 DBCS 字符的字段，其长度按字节计。

搜索而无结果：

- 在 SC34-7402-00 和 SC34-7401-00 中搜索 DBCS、double-byte、SOSI、PS 和 “length subfield”：没有关于 DBCS 字段中 L 子字段单位的内容。
- CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1，1991）中搜索 DBCS、SOSI 和 “length field”：只有 SOSI 操作数。
- 在 `reference/micro-focus/**` 中搜索含 DBCS、SOSI 或 PS=8 的 DFHMDF 页面（含 DFHMDF 的 31 页）：只有画面设计器的 DBCS 属性页（GUID-74BC8833、GUID-76F77551）、终端类型的 SOSI（HRMTRHCSDS08）和 CASXB 消息。

<a id="cics-and-dli-points-no-manual-settles"></a>
## CICS 与 DL/I：手册未确定的点（T0368，2026-12-24）

[unspecified-inventory.tsv](../../unspecified-inventory.tsv) 中 CICS 与 DL/I 的 55 处已对照 CICS/MVS 2.1.2（1991）检查；在 CICS TS 未说明之处它是证据。其中一部分已确定，43 处仍是登记表中的点（[unspecified-behaviour.md](../unspecified-behaviour.md)），其余不是点。

- **已确定，现在执行。**
  - OVERFLOW、SIGNAL、SESSBUSY、SYSBUSY 的默认动作是 "ignore the condition"，RTEFAIL、RTESOME 是 "return control to the application program"（CICS TS 5.3 API 参考 SC34-7402-00；CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1 第 218、262 页）。
  - ENDINPT 以 abend AEIH 结束任务，NOTALLOC 以 AEYY（CICS/MVS 2.1.2 Messages and Codes SC33-0514-2 第 232 页）。`reference/` 中 CICS TS 的页面未列出这两个代码。
  - CICS 下 EXEC DLI 的状态之后的 abend 是 DH 加状态码："xx is the HLPI status code"（SC33-0514-2 第 263 页）。拒绝信息现在写出该代码；HANDLE ABEND 接收它尚未实现（T0470）。
- **已调查，未确定**（点保留）：
  - 第二次 READ UPDATE：SC33-0512-1 第 84、99 页规定 READ UPDATE 未完成时为 INVREQ，代码已有（INVREQ 28）；但当时没有 TOKEN，所以 `UCI031`、`UCI034` 保留。
  - 向已有记录的相对记录号 WRITE（`UCI032`）：两份手册的 DUPREC 都只说键（SC34-7402-00 DUPREC 150；SC33-0512-1 第 99 页）。
  - 以其他长度 REWRITE ESDS 记录（`UCI033`）："The length of records in an ESDS or an RRDS can never be altered"（SC33-0512-1 第 81–82 页），没有写条件。
  - EIB 字段（`UCI020`、`UCI021`）：SC33-0512-1 附录 A 描述了它们，但没有说设置它们的命令之外的值。
  - 通道与容器、文档、WEB、SPOOL 和 START CHANNEL（`UCI003` 至 `UCI019`、`UCI022`、`UCI023`、`UCI035` 至 `UCI051`）：CICS/MVS 2.1.2 中没有。
  - 其他没有默认动作或代码的条件（`UCI010`），如 NOSTG、NOJBUFSP、NOSPOOL、ALLOCERR、SPOLBUSY、TEMPLATERR：两份手册都没有。
  - 含多字节字符的 BMS 宏（`UCI001`、`UCI002`）：SC33-0512-1 中没有；Enterprise Developer 的 BMSCH1083W 只说 INITIAL 被截到 LENGTH。两者都没有提到有状态的编码：ISO-2022-JP 的转义序列（T0567）在同样两个点被拒绝，因为没有资料说明此时第 72 列或在 ESC $ B 之后的截断意味着什么。
- **不是点**（代码在 `cics.toml`、`dli.toml` 中退役）：
  - Cobaltite 没有空间的存储（`UCI008`、`UCI024` 至 `UCI026`、`UCI028`、`UCI038`）：这是 Cobaltite 的限制；手册给出 NOSTG 和 LENGERR。
  - 描述文件没有给出的内容：远程系统的 START 请求（`UCI011`），START NOCHECK 的本地排队（`UCI012`），数据库根段的顺序（`UDL002`、`UDL003`）。
  - 运行中程序的加载模块的字节（`UCI027`）。
- **测试**：`points_of_cics_and_dli_are_these`、`cics_points_are_refused_at_every_level`（cobaltite-rules，`tests/unspecified_cics.rs`）；`default_actions_of_conditions_sc33_0514_2`、`points_no_manual_settles_dfhp473` 以及用 `point` 固定的拒绝（cobaltite-interp，`tests/cics.rs`）。
