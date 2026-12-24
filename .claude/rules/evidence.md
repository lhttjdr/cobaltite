# Evidence

Manuals are the specification. Behaviour that no document states is refused, but only after a thorough search.

## What counts

- Vendor manuals, standards and release notes. Cite the manual, its version and the page ID.
- Older sources where the current ones are silent; the later manual wins where both speak. Cite number and year:
  - Micro Focus Personal COBOL for Windows 1.1 (1996) class-library source, where Server Express 4.0 SP2 is silent; its 92 `oocobol.err` texts may be in the runtime.
  - IBM CICS/MVS 2.1.2 manuals of 1991 (SC33-0511, SC33-0514, SC33-0512, bitsavers), where CICS TS is silent.
- GnuCOBOL (cobc 3.2), measured by running it, with any `-std`. It is evidence for GC dialects only: `cobc -std=mf` is no evidence for Micro Focus (it contradicts the manual on TRUNC). Never read libcob source (LGPL).
- A real Oracle Database Free, to check the PL/SQL interpreter. The manual is still the specification; a difference is an interpreter defect.
- Large, openly licensed COBOL projects with their own expected outputs (GnuCOBOL test suite, NIST). Check the licence before copying anything into the repo. A difference is a defect to fix or a refusal with its page, never a weakened test.

## Never

- Run, compare with, or probe the compilers of IBM, Micro Focus, Fujitsu or Hitachi, now or later. Do not list it as a gap, todo or risk, and do not suggest it. The vendors forbid it.

## When a manual is silent or unclear

1. Search other manuals of the vendor, other versions, release notes, the old manuals in `reference/micro-focus/`.
2. Then the web: docs.rocketsoftware.com, amc.rocketsoftware.co.jp (walk `support/manuals.asp` and each `mf-toc.html`), the Wayback Machine, vendor knowledge bases. WebSearch alone is not enough: also search Google, Bing and DuckDuckGo through Playwright (cached Chromium, headless), in English, Japanese and Chinese, and open the hits.
3. Download pages found into `reference/` (with a README row and SHA256SUMS line).
4. Record every place searched, and what it answered, in `docs/evidence/README.md`.
5. Only then refuse, with a message that says what was looked up. Do not ask the user to choose between refusing and accepting before the search is done.

## Where to find things

- Micro Focus native OO class library (SE 4.0 SP2, `cl*.htm`): `https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/<page>`, fetchable with curl. supportline times out; microfocus.com gives 403.
- Japanese Visual COBOL manuals at amc.rocketsoftware.co.jp (contents: `mf-toc.html`); URLs in `docs/dialects/dialect-versions.md`. Take facts, not text.
- Real Micro Focus programs: the 45 of abrignoli/COBSOFT in X-COBOL (Zenodo 7968845). They test coverage, not correctness.
