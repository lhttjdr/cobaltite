#!/usr/bin/env python3
"""Writes crates/cobaltite-rules/tests/pages/editions.tsv: which page IDs of Micro Focus and Rocket Software are in
which edition, from reference/SHA256SUMS. Run it after pages are added to reference/. The build pool gets no
reference/, so the test design_cases reads this list.

A line is the editions (folders of reference/micro-focus, with commas), a tab and the pages which are in just these."""
import collections
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "crates/cobaltite-rules/tests/pages/editions.tsv"
# Products with an edition in the case tables: PRODUCTS of design_cases.rs.
FOLDER = re.compile(r"\*\./micro-focus/((?:visual-cobol|enterprise-developer|server-express|net-express|object-cobol|vcedmessages)-\d[^/]*)/(?:.*/)?([^/]+)\.html?$")
# A page can be saved in parts, `<id>_1.html`: its id is without the number.
PAGE = re.compile(r"(?:HR|BK|HH|HCOM)[A-Z0-9]+$|GUID-[0-9A-F]{8}|[a-z]{3}1[0-9]{12}(?=(?:_[0-9]+)?$)")

editions = collections.defaultdict(set)
for line in (ROOT / "reference/SHA256SUMS").read_text(encoding="utf-8").splitlines():
    if (m := FOLDER.search(line)) and (page := PAGE.match(m[2])):
        editions[page[0]].add(m[1])
lines = collections.defaultdict(list)
for page, of in editions.items():
    lines[",".join(sorted(of))].append(page)
OUT.write_text("".join(f"{of}\t{' '.join(sorted(pages))}\n" for of, pages in sorted(lines.items())), encoding="utf-8")
print(f"{len(editions)} pages, {len(lines)} sets of editions")
