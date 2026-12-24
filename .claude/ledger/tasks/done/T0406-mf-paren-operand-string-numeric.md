---
id: T0406
title: "MF 2.3J: parenthesized alphanumeric operand in a condition; STRING INTO a numeric display item"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 17
progress: 100
started: 2026-12-25 01:43
finished: 2026-12-25 02:00
state: merged
worktree: none
branch: none
depends: none
claims: none (research: findings into Result only, no repo edits)
evidence: [ED 2.3 ja HRLHLHPDF60A, HRLHLPDF603, HRLHLHPDFC07; VC 12.0 vhwR3haDc2wyc8Tsy9uNTA, q0PTTUfJimHFzCIkocBJFw, hTLo1dF188xJCHq_aJW34Q; ANSI X3.23-1985 VI-51, VI-54, VI-131; ISO FCD 1989:2001 8.8.1, 8.8.4.1.1, 14.10.39.2]
commits: []
updated: 2026-12-25 02:00
---

## Brief

Two refusals seen on real MF COBOL Server 2.3J programs. (1) IF (A OF T1) NOT = (B OF T2) with alphanumeric A/B: Cobaltite takes the parentheses as an arithmetic expression and refuses 'A OF T1 is not a number'. Find in the MF 2.3J (and 2.1-2.3U2, 3.x+) Language Reference what a parenthesized operand in a relation condition is: the relation condition syntax (operands: identifier, literal, arithmetic expression, index-name), whether parentheses may enclose a non-numeric operand (e.g. as condition parentheses or abbreviated combined condition rules), and the ISO 2002/1985 rule. (2) STRING ... INTO WK1-KEY2 where it is PIC 9(010) (numeric display): Cobaltite refuses 'cannot be the target of STRING'. Find the MF 2.3J STRING page rule for the INTO identifier (alphanumeric only? MF extension allowing numeric display unsigned?), plus 3.x+ and the ISO rule. Japanese manuals at amc.rocketsoftware.co.jp (2.3J editions ED23*, see docs/dialects/dialect-versions.md) first. Page IDs for every conclusion; no repo edits now. Result: per item the rule + page IDs + versions, or 'silent' + every place searched, and whether Cobaltite's refusal is a defect.

## Time
- 2026-12-25 01:43 → 02:00 manual-researcher (17 min)

## Log

- 2026-12-25 pm: created from a user-shown list of 7 failures of Cobaltite on real MF 2.3J + Pro*COBOL programs (screenshot 01:40); dispatched.
- 2026-12-25 01:45 manual-researcher: ED 2.3 ja (local reference/micro-focus/enterprise-developer-2.3-ja) relation condition HRLHLHPDF60A + HRLHLHDPF608 (ja body), arithmetic expressions HRLHLPDF603: operands identifier / literal / arithmetic expression; only extension "A nonnumeric literal can be enclosed in parentheses" (OSVS, VSC2 icons). Same sentence in ED 2.1 en, 2.2, 2.2U1/U2, 2.3U1/U2, VC 2.3U2 ja (all HRLHLHPDF60A), SE 5.1 / NE 5.0 / NE 5.1 lhpdf60a.htm, NE 3.0 lrpdf6.htm, VC 11.0 QIxrHjnntjA2fe1C1WBuqw, VC 12.0 vhwR3haDc2wyc8Tsy9uNTA. Progress 40% (item 1 of 2 manuals done).
- 2026-12-25 01:48 manual-researcher: ISO: ANSI X3.23-1985 6.2.1 (VI-51) arithmetic expression identifiers must be numeric; 6.3.1 (VI-54) operands identifier/literal/arith-expr/index-name, only conditions may be parenthesized. ISO FCD 1989:2001 8.8.1 and 8.8.4.1.1 the same. No manual allows a parenthesized alphanumeric identifier.
- 2026-12-25 01:50 manual-researcher: STRING: ED 2.3 ja HRLHLHPDFC07 SR3 "一意名-3は、基本英数字データ項目とする。編集記号またはJUSTIFIED句を伴っていてはならない。" (no dialect icon); ED 2.1 en HRLHLHPDFC07, NE 3.0 lrpdfc.htm, VC 12.0 hTLo1dF188xJCHq_aJW34Q same. VC 12.0 DBCS/NCHAR pages (~Vj0Ub_aNEfHnhVHJo6s_Q, RwWh9iJf73hMmMiR3_pErQ) and BS2000 page (ygEkgKgdeEnL_hcDhuftMw) add no numeric receiver. Progress 70%.
- 2026-12-25 01:53 manual-researcher: ISO differs from MF: X3.23-1985 6.25.3 (VI-131) and FCD 1989:2001 14.10.39.2 and CD 1.2 2009 14.9.39.2 only demand USAGE DISPLAY (or national), not edited, not JUSTIFIED, not ref-modified; no class restriction. IBM Enterprise COBOL 4.2 LRM STRING (p.461-462): identifier-3 must not be numeric-edited/alnum-edited/national-edited/external float, not JUSTIFIED; numeric display allowed.
- 2026-12-25 01:55 manual-researcher: ED 2.3 compiler messages crawled from amc ED23/html/HRERRHSERR00..ZZ (1016 pages): no STRING-receiver-specific message; general COBCH0036 "Should be alphanumeric" (HRERRHSERR1F) and COBCH0034 "Operand operand should be numeric" (HRERRHSERR1D), severity not stated on the pages. COBCH0155 (HRERRHSERR4Q) is about sending items.
- 2026-12-25 01:57 manual-researcher: GnuCOBOL 3.2 measured (allowed, evidence for GC dialects only): both constructs compile without diagnostic under -std default/mf/ibm/cobol85/cobol2002 (-Wall/-Wextra only terminator warnings); IF compares alphanumerically (NE), STRING "12" "34" INTO PIC 9(010) VALUE 0 gives 1234000000. Progress 100%.

## Result

### 1. Parenthesized alphanumeric operand: `IF (A OF T1) NOT = (B OF T2)`

No Micro Focus manual and no ISO standard allows an alphanumeric identifier in parentheses as an operand. Parentheses around an operand make it an arithmetic expression, and an arithmetic expression may only reference numeric items. The only Micro Focus extension is a nonnumeric literal in parentheses. So Cobaltite's refusal agrees with the manuals and is **not a defect in substance**. Its message is a defect, though: "A OF T1 is not a number" does not say that the manuals allow only a nonnumeric literal in parentheses, and it cites no page.

- MF relation condition, ED 2.1–2.3 U2 (en/ja) and VC 2.3 U2 ja, page HRLHLHPDF60A (ja body HRLHLHDPF608): "each of which can be the data item referenced by an identifier, a literal or the value resulting from an arithmetic expression"; [OSVS][VSC2] "A nonnumeric literal can be enclosed in parentheses." (ja 「文字定数をかっこで囲むことができる。」)
- Same sentences: VC 11.0 QIxrHjnntjA2fe1C1WBuqw, VC 12.0 vhwR3haDc2wyc8Tsy9uNTA, SE 5.1 / NE 5.0 / NE 5.1 lhpdf60a.htm, NE 3.0 lrpdf6.htm.
- MF arithmetic expressions, ED 2.3 ja HRLHLPDF603: 「算術式の中に現れる一意名および定数は、算術演算を行える数字基本項目または数字定数のどちらかを表わしていなければならない。」; VC 12.0 q0PTTUfJimHFzCIkocBJFw: "Those identifiers and literals appearing in an arithmetic expression must represent either numeric elementary items or numeric literals".
- MF conditions, HRLHLHDPF608 and VC 12.0 vQIBFnpc5tVaSQBORtw_yw: only simple and complex *conditions* may be enclosed in parentheses ("The inclusion in parentheses of simple conditions does not change the simple truth value"), not operands.
- ANSI X3.23-1985 (ISO 1989:1985) 6.2.1, page VI-51: "Those identifiers and literals appearing in an arithmetic expression must represent either numeric elementary items or numeric literals"; 6.3.1.1, page VI-54: the operands are identifier, literal, arithmetic-expression, index-name.
- ISO/IEC FCD 1989:2001 8.8.1 ("an identifier referencing a numeric data item ... or an arithmetic expression enclosed in parentheses") and 8.8.4.1.1.1 (same four operand kinds).
- GnuCOBOL 3.2 accepts it under every -std and compares the items as alphanumeric. This counts as evidence for GC dialects only.

What to do: keep the refusal for MF and the ISO dialects, but give it its own message, e.g. "(A OF T1) is an arithmetic expression; only a nonnumeric literal may be enclosed in parentheses as an operand (HRLHLHPDF60A, HRLHLPDF603)". Make it a registered unspecified point, so that `unguaranteed` can accept the 2.3J programs on a user override. `measured` does not apply to MF, because no allowed source exists for MF. For GC dialects, `measured` from GnuCOBOL can apply.
Tests: (a) MF program `IF (A OF T1) NOT = (B OF T2)`: refused, message names HRLHLHPDF60A and HRLHLPDF603 (test comment also names vhwR3haDc2wyc8Tsy9uNTA); (b) the same at the non-default policy level accepts with a warning; (c) `IF ("ABC") = X` is accepted for MF (the nonnumeric-literal extension, HRLHLHPDF60A).

### 2. `STRING ... INTO WK1-KEY2` with PIC 9(010)

Micro Focus, in every version found (NE 3.0 to VC 12.0, 2.3 ja included), requires identifier-3 to be an elementary alphanumeric item. Cobaltite's refusal is therefore **correct for MF and not a defect in substance**, but the message cites no page. ISO 1985, ISO 2002, the 2009 CD and IBM Enterprise COBOL do not require alphanumeric. They require only USAGE DISPLAY (or national), not edited, not JUSTIFIED and not reference-modified, and the transfer follows the alphanumeric-to-alphanumeric MOVE rules. The refusal in crates/cobaltite-ir/src/strings.rs:515-517 does not depend on the dialect, so **it is a defect for the ISO 85/2002, IBM and GC dialects**.

- MF STRING, ED 2.3 ja HRLHLHPDFC07 syntax rule 3 (no dialect icon): 「一意名-3は、基本英数字データ項目とする。編集記号またはJUSTIFIED句を伴っていてはならない。」
- ED 2.1 en HRLHLHPDFC07, NE 3.0 lrpdfc.htm, VC 12.0 hTLo1dF188xJCHq_aJW34Q: "Identifier-3 must represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause."
- VC 12.0 STRING (DBCS) ~Vj0Ub_aNEfHnhVHJo6s_Q and (NCHAR) RwWh9iJf73hMmMiR3_pErQ: only "all identifiers ... except identifier-4 must be of class DBCS/NCHAR if any one is"; BS2000 ygEkgKgdeEnL_hcDhuftMw: only the omitted DELIMITED. No numeric-receiver extension anywhere.
- ANSI X3.23-1985 6.25.3, page VI-131: "(2) ... all identifiers, except identifier-4, must be described implicitly or explicitly as USAGE IS DISPLAY. (3) Identifier-3 must not be reference modified. (4) Identifier-3 must not represent an edited data item and must not be described with the JUSTIFIED clause." No class rule.
- ISO/IEC FCD 1989:2001 14.10.39.2 rules 1, 3 and 4 (same, plus national); CD 1.2 2009 14.9.39.2 rules 1 and 3–5 (adds strongly-typed group). General rule 4a: transfer "in accordance with the MOVE statement rules for alphanumeric-to-alphanumeric moves ... except that no space filling is provided".
- IBM Enterprise COBOL 4.2 LRM, STRING statement (pp. 461–462): identifier-3 "must not reference a data item of category numeric-edited, alphanumeric-edited, or national-edited; an external floating-point data item ..."; "must not described with the JUSTIFIED clause". Numeric display is allowed.
- ED 2.3 compiler messages (amc ED23/html HRERRHSERR*, 1016 pages): no STRING-receiver message. The general COBCH0036 "Should be alphanumeric" (HRERRHSERR1F) is there, but its severity is not given, so it does not settle whether the MF compiler accepts the statement.
- GnuCOBOL 3.2: accepted under every -std; STRING "12" "34" DELIMITED BY SIZE INTO K (PIC 9(010) VALUE 0) gives 1234000000 (the bytes are written as characters, the rest is untouched). This counts as evidence for GC dialects only.

What to do: MF keeps the refusal, with a message that cites HRLHLHPDFC07 / hTLo1dF188xJCHq_aJW34Q, and as a registered unspecified point so that `unguaranteed` can accept 2.3J programs. ISO/IBM/GC dialects accept an unedited, non-JUSTIFIED numeric DISPLAY receiver and transfer the characters byte for byte (alphanumeric-to-alphanumeric, no space filling, the rest kept). Signed numeric display (trailing overpunch) is an open sub-point that no rule treats separately, so the byte-for-byte transfer applies there too.
Tests: (a) MF STRING INTO PIC 9(010): refused with page HRLHLHPDFC07 (comment also hTLo1dF188xJCHq_aJW34Q), and accepted with a warning at the non-default level; (b) cobol85 dialect: STRING "12" "34" DELIMITED BY SIZE INTO PIC 9(010) VALUE 0 → "1234000000" (X3.23-1985 VI-131); (c) cobol2002: same (ISO FCD 2001 14.10.39.2); (d) ibm: same (Enterprise COBOL 4.2 STRING); (e) numeric-edited and JUSTIFIED receivers are still refused in every dialect (VI-131 rule 4).

### Search record (for docs/evidence/README.md, not written: research-only brief, no repo edits)
- Local reference/micro-focus: ED 2.1 en/ja, 2.2, 2.2U1/U2, 2.3, 2.3U1/U2 ja, VC 2.3U2 ja, 11.0 en, 12.0 en, NE 3.0/4.0/5.0/5.1, SE 5.1 (2026-12-25): answered as above.
- amc https://www.amc.rocketsoftware.co.jp/manuals/ED23/html/HRERRHSERR00..ZZ (2026-12-25): 1016 pages exist, 208 IDs answer 404; no message specific to a STRING receiver or a parenthesized operand. HRERRHSERR.html answers 404.
- Web search "Micro Focus COBOL STRING INTO numeric receiving field" (2026-12-25): only COBCH0155 (sending items), not relevant.
- Local reference/iso: X3.23-1985, FCD 1989:2001, CD 1.2 2009; reference/ibm enterprise-cobol-4.2-language-reference.pdf.

## Notes for others
- PM: the evidence README entry (en/zh/ja) for this search is still to be written by whichever task implements the fixes (this brief forbade repo edits). The search record is in Result above.
- 2026-12-25 02:03 pm: research done; implementation -> T0410. Closed.
