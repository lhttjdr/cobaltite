---
name: evidence-search
description: The full search for what a manual says about a COBOL, SQL, CICS or directive behaviour - where the manuals are, which mirrors answer, how to search the web with a real browser, how to record it. Use when a manual is silent or unclear, before any refusal or registered point.
---

# Searching for evidence

## Where to look first

- `reference/` (its `README.md` lists it); grep the text of the right vendor and version. Older versions are evidence where the current ones are silent, `reference/micro-focus/` included.
- Micro Focus native OO class library (SE 4.0 SP2, `cl*.htm`): `https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/<page>`, fetchable with curl. supportline times out; microfocus.com gives 403.
- Japanese Visual COBOL manuals at amc.rocketsoftware.co.jp (contents: `mf-toc.html`, list: `support/manuals.asp`); URLs in `docs/dialects/dialect-versions.md`. Take facts, not text.
- docs.rocketsoftware.com, vendor knowledge bases and release notes, the Wayback Machine.
- CICS: CICS TS first, then CICS/MVS 2.1.2 (1991, bitsavers). Pro*COBOL: the Programmer's Guide and the SQL Language Reference of each version.
- Real Micro Focus programs: the 45 of abrignoli/COBSOFT in X-COBOL (Zenodo 7968845). They test coverage, not correctness.

## Examples and programs, whenever the text is silent or unclear

Always look at them before a point is called unsettled, and tell in the record which were read (user, 2026-12-29).

1. The code blocks of the page itself, then of every page that uses the same statement, clause or directive: search `reference/` for the words as code, in all versions and languages. An example is often in another chapter (tutorial, migration guide, error message, release note).
2. Programs the vendor delivers: `reference/oracle/procobol-samples`, `reference/micro-focus/personal-cobol-1.1`, copybooks and demo programs named in the manuals, and the vendor's public sample repositories.
3. Programs of others in the dialect (COBSOFT, open projects): they show that a form is in use, not what it does.

What an example proves:

- Output, values or comments given by the vendor: evidence for the behaviour, cited as "example" with its page.
- A form used without its result: evidence that the form is valid, not what it gives.
- The text of a rule wins over an example that contradicts it; say so in the record. An example can hold a misprint: look for a second one.

## Then the web

The web search is part of every search: no refusal and no registered point without it, and none is decided on a table that says "no web search". Search the effect too (a wrong number, a message), not only the name of the feature, and then look for the page found in the local guides: `prwrit.htm` ("Writing Programs") settled a point that the language reference left open.

1. WebSearch alone finds too little. Search Google, Bing, DuckDuckGo and Yahoo! JAPAN with the Playwright browser tools too (`mcp__playwright__*`; if they are not loaded, `npx -y playwright` in a scratch folder with the cached Chromium, headless).
2. Search in English, Japanese and Chinese, with `site:` filters (docs.rocketsoftware.com, amc.rocketsoftware.co.jp, docs.oracle.com, web.archive.org).
3. Open the hits and read them. Fetch whole tables of contents and walk them instead of trusting snippets.
4. If one engine refuses, note it and go on with the others. "No browser" is not a result.
5. The Playwright browser is shared by all agents and visible to the user: open your own tab and close only that one, never the browser. A captcha is not bypassed; say so, the user may solve it in the window.

Never put the user's name or e-mail into a request.

## Record

- A finding: manual, version, page ID (GUID, map ID or `HR…` name), and the sentence or syntax it rests on.
- A page found online goes into `reference/` with a row in its README and a line in `SHA256SUMS`.
- Then copy it to the backup: `aws s3 sync reference "s3://$(cat /home/demo/.cobaltite/reference-bucket)/reference" --only-show-errors`, from the main checkout.
- What was searched without result goes to `docs/evidence/README.md` (English only): folders, URLs, queries, engines, what they answered, and the examples read (or that there is none). No task ids, no story of the search.
- Only then refuse, with a message that says what was looked up. Which policy decides an unsettled point: `.claude/rules/design.md`.
