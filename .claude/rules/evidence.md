# Evidence

Manuals are the specification. Behaviour that no document states is refused, but only after a thorough search.

## What counts

- Vendor manuals, standards and release notes. Cite the manual, its version and the page ID.
- Older sources where the current ones are silent; the later manual wins where both speak. Cite number and year:
  - Micro Focus Personal COBOL for Windows 1.1 (1996) class-library source, where Server Express 4.0 SP2 is silent; its 92 `oocobol.err` texts may be in the runtime.
  - IBM CICS/MVS 2.1.2 manuals of 1991 (SC33-0511, SC33-0514, SC33-0512, bitsavers), where CICS TS is silent.
- GnuCOBOL (cobc 3.2), measured by running it, with any `-std`. It is evidence for GC dialects only: `cobc -std=mf` is no evidence for Micro Focus (it contradicts the manual on TRUNC). Never read libcob source (LGPL).
- A real Oracle Database Free, to check the PL/SQL interpreter. The manual is still the specification; a difference is an interpreter defect.
- Results of a vendor's compiler which others have published (forum posts, run logs, articles), where the pages leave a point open (user, 2026-12-30). Reading them is no comparison of ours. Cite address, date, product and version, and what was printed; the program must be shown or told exactly. It is weaker than a page: a page which says otherwise wins, and the result keeps its note. A table of values or a description without a run is no result.
- Large, openly licensed COBOL projects with their own expected outputs (GnuCOBOL test suite, NIST). Check the licence before copying anything into the repo. A difference is a defect to fix or a refusal with its page, never a weakened test.

## Never

- Run, compare with, or probe the compilers of IBM, Micro Focus, Fujitsu or Hitachi, now or later. Do not list it as a gap, todo or risk, and do not suggest it. The vendors forbid it.

## When a manual is silent or unclear

Search first, with the skill `evidence-search`: the examples and sample programs of the vendor, other manuals and versions of the vendor, then the web with a real browser, in English, Japanese and Chinese. Record every place searched in `docs/evidence/README.md`. Only then refuse, with a message that says what was looked up. Do not ask the user to choose between refusing and accepting before the search is done.
