---
id: T0406
title: "MF 2.3J: parenthesized alphanumeric operand in a condition; STRING INTO a numeric display item"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: none
branch: none
depends: none
claims: none (research: findings into Result only, no repo edits)
---

## Brief

Two refusals seen on real MF COBOL Server 2.3J programs. (1) IF (A OF T1) NOT = (B OF T2) with alphanumeric A/B: Cobaltite takes the parentheses as an arithmetic expression and refuses 'A OF T1 is not a number'. Find in the MF 2.3J (and 2.1-2.3U2, 3.x+) Language Reference what a parenthesized operand in a relation condition is: the relation condition syntax (operands: identifier, literal, arithmetic expression, index-name), whether parentheses may enclose a non-numeric operand (e.g. as condition parentheses or abbreviated combined condition rules), and the ISO 2002/1985 rule. (2) STRING ... INTO WK1-KEY2 where it is PIC 9(010) (numeric display): Cobaltite refuses 'cannot be the target of STRING'. Find the MF 2.3J STRING page rule for the INTO identifier (alphanumeric only? MF extension allowing numeric display unsigned?), plus 3.x+ and the ISO rule. Japanese manuals at amc.rocketsoftware.co.jp (2.3J editions ED23*, see docs/dialects/dialect-versions.md) first. Page IDs for every conclusion; no repo edits now. Result: per item the rule + page IDs + versions, or 'silent' + every place searched, and whether Cobaltite's refusal is a defect.

## Time

## Log

- 2026-12-25 pm: created from a user-shown list of 7 failures of Cobaltite on real MF 2.3J + Pro*COBOL programs (screenshot 01:40); dispatched.

## Result

## Notes for others
