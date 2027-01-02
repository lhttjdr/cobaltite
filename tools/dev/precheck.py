"""The checks of precheck.sh which read the diff: python3 tools/dev/precheck.py text|notes|clippy|results|code|crates|cases|mapped <base> [--batch] [--old-branches] [--base-results <file>]
and of what the selected cases printed: python3 tools/dev/precheck.py selected; to look at again is on the standard error
python3 tools/dev/precheck.py tables   the three-way tables (not_yet, messages, differences) and reads/not-lowered.tsv
python3 tools/dev/precheck.py mapped <base>   the six-field plan of the tests step: kind, env, crate, a, b, c (design/tests-for.md)
python3 tools/dev/precheck.py case-state <base> [--needs-run]   the case-state gate over the committed range: R1 structure, R2 row/program
                       agreement, R3 tree today for a commit which is a design change; prints the `run:` lines which run the changed cases

--batch: the commits have the new list of a batch. --old-branches, for results: a change which no commit tells is only shown. --base-results: what
results_of_run wrote on the base, for programs which only an earlier commit tells, by their dialect alone. --no-tests (with `text` only): the tests
step will not run, so a change which touches executable case files and has no product code is refused by the case-state gate (design/precheck.md,
"The gate").

Everything is told of the difference between HEAD and its merge base with <base>, so what
was there before is never reported. With `text`, what is not committed yet counts too. The tests are in precheck_test.py.
"""
import bisect
import json
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter

sys.dont_write_bytecode = True  # nothing new in the folder which has to be committed whole
import ways  # noqa: E402

# ---- git ----


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True).stdout.decode("utf-8", "replace")


def with_uncommitted():
    """HEAD, or a commit on top of it with everything that is not committed yet (new files too); index and branch stay as they are."""
    if not git("status", "--porcelain").strip():
        return "HEAD"
    with tempfile.TemporaryDirectory() as folder:
        def of_copy(*args):
            env = {**os.environ, "GIT_INDEX_FILE": os.path.join(folder, "index")}
            return subprocess.run(["git", *args], check=True, capture_output=True, env=env).stdout.decode().strip()

        of_copy("read-tree", "HEAD")
        of_copy("add", "-A", ":/")
        tree = of_copy("write-tree")
    return git("commit-tree", tree, "-p", "HEAD", "-m", "not committed yet").strip()


class Change:
    """The files of two commits and the lines which the second one adds."""

    def __init__(self, base, head="HEAD"):
        self.base = git("merge-base", base, head).strip()
        self.head = git("rev-parse", head).strip()
        # New path -> old path (None for a new file); files which are gone are left out.
        self.files = {}
        for line in git("diff", "--name-status", "-M", self.base, self.head).splitlines():
            state, *paths = line.split("\t")
            if state[0] != "D":
                self.files[paths[-1]] = None if state[0] == "A" else paths[0]
        self.ways = None
        self.added = added_lines(git("diff", "-U0", "-M", self.base, self.head))

    def old(self, path):
        before = self.files.get(path, path)
        return show(self.base, before) if before else ""

    def new(self, path):
        return show(self.head, path)


def show(commit, path):
    r = subprocess.run(["git", "show", f"{commit}:{path}"], capture_output=True)
    return r.stdout.decode("utf-8", "replace") if r.returncode == 0 else ""


def added_lines(diff):
    """Path -> set of the numbers of the lines which a diff -U0 adds."""
    out, path = {}, None
    for line in diff.splitlines():
        if line.startswith("+++ "):
            path = line[6:] if line.startswith("+++ b/") else None
        elif path and (m := re.match(r"@@ -\S+ \+(\d+)(?:,(\d+))? @@", line)):
            start, count = int(m[1]), int(m[2] or 1)
            out.setdefault(path, set()).update(range(start, start + count))
    return out


# ---- docs ----

LEDGER_ID = re.compile(r"\bT\d{4}\b")
DATE = re.compile(r"\b20\d\d-\d\d-\d\d\b")
CJK = "\u3040-\u30fa\u30fc-\u30ff\u3400-\u9fff"
FULL = "，。、；：！？（）「」『』"
SPACING = [
    (re.compile(f"[{CJK}][A-Za-z0-9`]|[A-Za-z0-9`][{CJK}]"), "no space between CJK and Latin text"),
    (re.compile(f"(?<=[^\\s|>*+-]) [{FULL}]|[{FULL}] (?=[^\\s|])"), "a space next to full-width punctuation"),
]


def without_code(text):
    """The text without fenced code; code in a line is one word."""
    text = re.sub(r"(?ms)^\s*(```|~~~).*?^\s*\1", lambda m: "\n" * m[0].count("\n"), text)
    text = re.sub(r"\]\([^)\n]*\)", "]", text)
    return re.sub(r"``[^`\n]+(?:`[^`\n]+)*``|`[^`\n]+`", "`x`", text)


def new_matches(pattern, old, new, added, around=0):
    """Matches of the added lines which the old text did not have as often: a changed line keeps what it had."""
    def key(m):
        return m.string[max(0, m.start() - around):m.end() + around]

    had = Counter(key(m) for line in old.splitlines() for m in pattern.finditer(line))
    now = Counter(key(m) for line in new.splitlines() for m in pattern.finditer(line))
    for n, line in enumerate(new.splitlines(), 1):
        if n in added:
            for m in pattern.finditer(line):
                k = key(m)
                if now[k] > had[k]:
                    now[k] -= 1
                    yield n, k


def docs_text(path, old, new, added):
    out = []
    # The records of searches have dates, and quote titles as they are written.
    record = "/evidence/" in path
    for pattern, what in ((LEDGER_ID, "id of a ledger task"),) if record else ((LEDGER_ID, "id of a ledger task"), (DATE, "date")):
        for n, found in new_matches(pattern, old, new, added):
            out.append(f"{path}:{n}: {what} in the docs: {found} (rules/docs.md, conclusions only)")
    if re.match(r"docs/(zh|ja)/", path) and not record:
        for pattern, what in SPACING:
            for n, found in new_matches(pattern, without_code(old), without_code(new), added, 6):
                out.append(f"{path}:{n}: {what}: {found}")
    return out


def languages(change):
    """A page changed in one language and not in the others."""
    out = []
    changed = {p for p in change.files if p.startswith("docs/") and p.endswith(".md")}
    pages = {re.sub(r"^docs/(zh|ja)/", "docs/", p) for p in changed}
    for page in sorted(pages):
        if page.startswith("docs/evidence/"):
            # Kept in English only.
            out += [f"{p}: the evidence is kept in English only" for p in sorted(changed) if re.sub(r"^docs/(zh|ja)/", "docs/", p) == page and p != page]
            continue
        all_three = [page, page.replace("docs/", "docs/zh/", 1), page.replace("docs/", "docs/ja/", 1)]
        have = [p for p in all_three if p in changed]
        # A correction of one translation alone is right; a change of the English page, or of both translations, is not.
        if page in have or len(have) == 2:
            out += [f"{p}: not changed, but {', '.join(have)}" for p in all_three if p not in changed]
    return out


# ---- the inventory of refusals ----

INVENTORY = "docs/unspecified-inventory.tsv"
TOTALS = "unspecified-behaviour.md"


def inventory_rows(text):
    """(line number, code, class, site) of each row."""
    out = []
    for n, line in enumerate(text.splitlines(), 1):
        cells = line.split("\t")
        if re.fullmatch(r"U[A-Z]{2}\d{3}", cells[0]) and len(cells) >= 5:
            out.append((n, cells[0], cells[1], cells[4]))
    return out


def totals(rows, page, text):
    """The numbers which a page gives for the inventory."""
    classes = Counter(r[2] for r in rows)
    out = []
    m = re.search(r"^\[unspecified-inventory\.tsv\]\S*\D{1,8}(\d+)", text, re.M)
    if m and int(m[1]) != len(rows):
        out.append(f"{page}: {m[1]} rows of the inventory, but it has {len(rows)}")
    line = next((l for l in text.splitlines() if l.startswith("- ") and all(f"`{c}`" in l for c in classes)
                 and len(re.findall(r"\d+", l)) == len(classes)), "")
    for name, count in classes.items():
        if line and not re.search(rf"(?<!\d){count} ?个? ?`{name}`|`{name}` {count}(?!\d)", line):
            out.append(f"{page}: the inventory has {count} `{name}`, but the page tells: {line}")
    return out


def sites(old_rows, new_rows, new_file):
    """New rows whose line does not have the code. Older ones move with every change of their file, and are put right at a merge."""
    had = {(r[1], r[3]) for r in old_rows}
    out = []
    for n, code, _, site in new_rows:
        m = re.fullmatch(r"(\S+\.rs):(\d+)", site)
        if not m or (code, site) in had:
            continue
        path, at = m[1], int(m[2])
        lines = new_file(path).splitlines()
        places = [i for i, l in enumerate(lines, 1) if f'"{code}"' in l]
        if places and at not in places:
            out.append(f"{INVENTORY}:{n}: {code} is at {path}:{', '.join(map(str, places))}, not :{at}")
    return out


# ---- refusals without a test ----

REFUSAL = re.compile(r"\bnot supported\b|\bnot executed\b|\bnot measured\b|\bnot known\b|\bcannot\b|\bis refused\b|\bno (?:page|manual)\b")
CODE = re.compile(r"U[A-Z]{2}\d{3}")


def strings(source):
    """(first line, last line, text) of each string of Rust code, not those in comments."""
    token = re.compile(
        r"//[^\n]*|/\*.*?\*/|b?r(#*)\"(.*?)\"\1|b?\"((?:[^\"\\]|\\.)*)\"|'(?:\\.[^'\n]*|[^\\'\n])'", re.S)
    starts = [0] + [m.end() for m in re.finditer("\n", source)]
    out = []
    for m in token.finditer(source):
        raw, plain = m[2], m[3]
        if raw is None and plain is None:
            continue
        text = raw if raw is not None else re.sub(r"\\\n\s*", "", plain).replace('\\"', '"').replace("\\n", "\n")
        out.append((bisect.bisect(starts, m.start()), bisect.bisect(starts, m.end() - 1), text))
    return out


def is_test_file(path):
    return "/tests/" in path or re.search(r"(^|[_/])tests?\.rs$", path) is not None


def split_tests(source):
    """Code before the tests of a file, and its tests."""
    m = re.search(r"^#\[cfg\(test\)\]\s*\n(?:#\[[^\n]*\n)*\s*mod \w+ \{", source, re.M)
    return (source[:m.start()], source[m.start():]) if m else (source, "")


def words(text):
    return re.findall(r"\w+", text.lower())


def tokens(message):
    """The words of a message, in which `*` is one of its `{…}`."""
    out = []
    for piece in re.split(r"(\{[^{}]*\})", message):
        out += ["*"] if piece.startswith("{") else words(piece)
    return out


def grams(message, size=3):
    """Runs of words of a message, of which at least two are fixed."""
    all_words = tokens(message)
    runs = (all_words[i:i + size] for i in range(len(all_words) - size + 1))
    return {" ".join(r) for r in runs if r.count("*") <= size - 2}


def beginning(message, part=0.75):
    """The first words of a message, up to this part of the fixed ones: a test often leaves out the end."""
    all_words = tokens(message)
    left = part * sum(w != "*" for w in all_words)
    out = []
    for w in all_words:
        if left <= 0:
            break
        out.append(w)
        left -= w != "*"
    return " ".join(out)


def untested(new_texts, all_texts, tests):
    """Of the refusals (place, text) those which no test names: it has neither their beginning, nor a run of three
    words, which is theirs (or of one more, such as a twin)."""
    shared = Counter(g for text in set(all_texts) for g in grams(text))
    whole = [" ".join(tokens(t)) + " " for t in set(all_texts)]
    known = f" {' '.join(w for t in tests for w in words(t))} "

    def tested(run):
        if "*" not in run:
            return f" {run} " in known
        return re.search(f" {run} ".replace(" *", r"(?: \w+){0,8}?"), known) is not None

    out = []
    for place, text in new_texts:
        own = [g for g in grams(text) if shared[g] <= 2]
        if not own or any(map(tested, own)):
            continue
        start = beginning(text)
        if sum(w.startswith(start + " ") for w in whole) > 2 or not tested(start):
            out.append((place, text))
    return out


def refusals(change):
    src = [p for p in change.files if re.match(r"(crates|apps)/[^/]+/src/.*\.rs$", p) and not is_test_file(p)]
    new, codes = [], []
    for path in src:
        added = change.added.get(path, set())
        old = {t for _, _, t in strings(split_tests(change.old(path))[0])}
        for first, last, text in strings(split_tests(change.new(path))[0]):
            if text in old or added.isdisjoint(range(first, last + 1)):
                continue
            if CODE.fullmatch(text):
                codes.append((f"{path}:{first}", text))
            elif REFUSAL.search(text) and not text.startswith("internal error"):
                new.append((f"{path}:{first}", text))
    if not new and not codes:
        return []
    code, tests = [], []
    names = [p for p in git("ls-tree", "-r", "--name-only", change.head, "crates", "apps").splitlines()
             if p.endswith(".rs") or (is_test_file(p) and re.search(r"\.(toml|txt|tsv|json|cbl|out)$", p))]
    for path, text in contents(change.head, names):
        if is_test_file(path):
            tests.append(text)
        elif "/src/" in path:
            before, own_tests = split_tests(text)
            code += [t for _, _, t in strings(before)]
            tests.append(own_tests)
    base = set()
    for _, text in contents(change.base, [p for p in git("ls-tree", "-r", "--name-only", change.base, "crates", "apps").splitlines()
                                          if p.endswith(".rs") and "/src/" in p]):
        base.update(t for _, _, t in strings(text))
    new = [(p, t) for p, t in new if t not in base]
    whole = "\n".join(tests)
    out = [f"{p}: {c} is named by no test" for p, c in codes if c not in base and c not in whole and c.lower() not in whole]
    return out + [f"{p}: no test has the words of this refusal: {t[:150]}" for p, t in untested(new, code, tests)]


def contents(commit, paths):
    r = subprocess.run(["git", "cat-file", "--batch"], input="".join(f"{commit}:{p}\n" for p in paths).encode(), capture_output=True, check=True).stdout
    at = 0
    for p in paths:
        end = r.index(b"\n", at)
        size = int(r[at:end].split()[-1])
        yield p, r[end + 1:end + 1 + size].decode("utf-8", "replace")
        at = end + size + 2


# ---- the forms of the syntax diagrams (design/README.md, "Forms") ----

OPEN_FORMS = "design/open-forms"
CASES = "design/cases"
DIAGRAMS = "crates/cobaltite-parser/tests/diagrams"


def diagram_of(path):
    """`mf/HRLHLHPDF90AIMG` for a file of the diagrams, else None: the files `<id>@<versions>.ebnf` are one diagram."""
    m = re.fullmatch(re.escape(DIAGRAMS) + r"/([^/]+/[^/@]+)(@[^/]*)?\.ebnf", path)
    return m and m[1]


def drawn(text):
    """What the forms come from: the place and the drawing, not the notes in the head."""
    head, _, body = text.partition("\n---")
    return re.findall(r"(?m)^place:.*$", head), body.split()


def redrawn(changes, old, new, kept):
    """What a change does to the diagrams: those whose drawing is another one, and new name -> old name of the renamed
    ones. `changes` has (state, old path, new path), `kept` the diagrams which are still there."""
    other, renamed = set(), {}
    for state, before, now in changes:
        a, b = diagram_of(before), diagram_of(now)
        if not a or not b:
            continue
        if a != b and a not in kept:
            renamed[b] = a
        # A file more or less adds or takes a drawing of some versions.
        if state in "AD" or drawn(old(before)) != drawn(new(now)):
            other.add(b)
    return other, renamed


def diagram_changes(change):
    changes = []
    for line in git("diff", "--name-status", "-M", change.base, change.head, "--", DIAGRAMS).splitlines():
        state, *paths = line.split("\t")
        changes.append((state[0], paths[0], paths[-1]))
    kept = {diagram_of(p) for p in git("ls-tree", "-r", "--name-only", change.head, DIAGRAMS).splitlines()} if changes else set()
    return redrawn(changes, change.old, change.new, kept)


def under_new_names(keys, renamed):
    names = {old: new for new, old in renamed.items()}
    return {":".join([names.get(d, d), *part]) for d, *part in (k.split(":", 1) for k in keys)}


def reopened(before, now, redrawn=(), renamed=None):
    """The forms (`book/diagram:part`) which are open now and were not before: a list of open forms only gets shorter.
    A diagram which was drawn anew may name its forms anew, if no more of them are open; the forms of a renamed one
    are those of its old name."""
    def by_diagram(keys):
        return Counter(k.split(":")[0] for k in keys)
    if not before:
        return []
    before = under_new_names(before, renamed or {})
    old, new = by_diagram(before), by_diagram(now)
    out = []
    for key in sorted(set(now) - before):
        diagram = key.split(":")[0]
        if diagram not in redrawn or new[diagram] > old[diagram]:
            out.append(f"{OPEN_FORMS}: {key} is open now and was not before: write its row in {CASES}")
    return out


def lost(merged, parents, now):
    """The forms which a parent of a merge answers, but which are open in the merge and still are. `merged` and `now` are
    the open forms, `parents` has (its commit, its open forms, the forms which its rows name)."""
    out = []
    for commit, still_open, answered in parents:
        for key in sorted(set(merged) & set(now) & set(answered) - set(still_open)):
            out.append(f"{OPEN_FORMS}: {key} has its rows in {commit[:9]}, which was merged, but is open now: the merge lost them")
    return out


def of_folder(commit, folder, extension):
    names = [p for p in git("ls-tree", "-r", "--name-only", commit, folder).splitlines() if p.endswith(extension)]
    return list(contents(commit, names)) if names else []


def open_forms(commit):
    return [line.split("\t")[0] for _, text in of_folder(commit, OPEN_FORMS, ".txt") for line in text.splitlines()]


def forms_of_rows(tables):
    """Form -> the rows which name it, as `calls.tsv CAL-012`."""
    out = {}
    for path, text in tables:
        header, *lines = [line.split("\t") for line in text.splitlines()] or [[]]
        if "forms" not in header:
            continue
        at = header.index("forms")
        for cells in lines:
            for form in filter(None, cells[at].split("; ") if len(cells) > at else []):
                out.setdefault(form, []).append(f"{path.split('/')[-1]} {cells[0]}")
    return out


def form_checks(change):
    now = open_forms(change.head)
    out = []
    if any(p.startswith(OPEN_FORMS) for p in change.files):
        out += reopened(open_forms(change.base), now, *diagram_changes(change))
    for line in git("rev-list", "--merges", "--parents", f"{change.base}..{change.head}").splitlines() if now else ():
        merge, *parents = line.split()
        out += lost(open_forms(merge), [(p, open_forms(p), forms_of_rows(of_folder(p, CASES, ".tsv"))) for p in parents], now)
    return list(dict.fromkeys(out))


def form_notes(other, rows, before, now):
    """What to look at again: the rows whose diagram is drawn anew, as the same key can be another form now, and the
    forms which left the lists without a row."""
    by_row = {}
    for form, names in rows.items():
        if form.split(":")[0] in other:
            for name in names:
                by_row.setdefault(name, []).append(form)
    out = [f"{name}: the diagram of {'; '.join(forms)} changed: is it still the form of the row?" for name, forms in sorted(by_row.items())]
    return out + [f"{key} left the list of open forms, and no row names it" for key in sorted(set(before) - set(now) - set(rows))]


# ---- rows of the case tables whose tests do not go the way which the row names (ways.py) ----


def rows_changed(change):
    out = []
    for path in sorted(change.files):
        if path.startswith(CASES) and path.endswith(".tsv"):
            header, *lines = [line.split("\t") for line in change.new(path).splitlines()] or [[]]
            added = change.added.get(path, set())
            out += [(path, header, cells) for n, cells in enumerate(lines, 2) if n in added]
    return out


def way_checks(change):
    """(what to correct, what to look at) of the rows which a change adds or alters."""
    if change.ways is None:
        rows = rows_changed(change)
        change.ways = ways.look(ways.tests_for.Tree(change.head), rows) if rows else ([], [])
    return change.ways


def not_in_guide(change):
    """New points no manual settles which the guide does not name: a program which ran before may stop there now."""
    out = []
    for path in sorted(change.files):
        if path.startswith("crates/cobaltite-rules/unspecified/") and path.endswith(".toml"):
            new = set(re.findall(r"^\[([A-Z]{3}\d{3})\]", change.new(path), re.M))
            for code in sorted(new - set(re.findall(r"^\[([A-Z]{3}\d{3})\]", change.old(path), re.M))):
                # git grep: 0 found, 1 not found.
                if subprocess.run(["git", "grep", "-qw", code, change.head, "--", "docs/using"], capture_output=True).returncode == 1:
                    out.append(f"{code} is new and docs/using does not name it: does a program which ran before stop now? "
                               "Then the guide says who is affected, the message and what to set, and a test runs the example")
    return out


# A file of the repository read by a test, and a search in a text for one with a line end.
READS = re.compile(r"\binclude_str!|\bread_to_string\(.*CARGO_MANIFEST_DIR|CARGO_MANIFEST_DIR.*\bread_to_string\(")
SEARCHES = re.compile(r"\.(?:r?split(?:n|_once|_terminator)?|r?find|contains|starts_with|ends_with|strip_prefix|strip_suffix|matches|replace)"
                      r"\((?:\d+, )?(?:&?format!\()?(?:\"(?:[^\"\\]|\\.)*\\n|'\\n')")
WITHOUT_CR = re.compile(r"""\breplace\((?:'\\r'|"\\r\\n"|"\\r"),""")


def line_ends(path, text, added):
    """The lines of a test which read a file of the repository, where the test searches for LF and never takes CR LF for it:
    the first one of each test."""
    if not is_test_file(path) or not path.endswith(".rs") or WITHOUT_CR.search(text) or not SEARCHES.search(text):
        return []
    reads = [n for n, line in enumerate(text.splitlines(), 1) if n in added and READS.search(line) and ".lines()" not in line]
    return [f"{path}:{n}: reads a file of the repository, and the test searches for \\n: a checkout on Windows has CR LF, so take "
            "replace(\"\\r\\n\", \"\\n\") of it" for n in reads[:1]]


# A path with a folder in what a test looks for in a message, and the messages taken with one separator.
PATH_IN_TEXT = re.compile(r'(?:contains|refused|is_told|told)\b.*"[^"\n]*?(?<![\w/:.])[\w.-]+/[\w./-]*\.(?:cpy|cbl|csv|json|toml|java|dat)\b')
ONE_SEPARATOR = re.compile(r"""\breplace\((?:'\\\\'|"\\\\"),""")
# The status of a process which only the low 8 bits of a number give.
LOW_BITS = re.compile(r"code\(\), Some\((?:12[89]|1[3-9]\d|2\d\d)\)|^--- status (?:12[89]|1[3-9]\d|2\d\d) (?!windows )")


def on_windows(path, text, added):
    """Lines of a test which can fail on Windows alone: a path with / looked for in a message which has the separator of the
    system (the first one of each test), and a status which only a system with 8 bits gives."""
    if not is_test_file(path):
        return []
    lines = [(n, line) for n, line in enumerate(text.splitlines(), 1) if n in added]
    paths = [n for n, line in lines if path.endswith(".rs") and not ONE_SEPARATOR.search(text) and PATH_IN_TEXT.search(line)]
    bits = [n for n, line in lines if LOW_BITS.search(line)]
    return ([f"{path}:{n}: looks for a path with /: if it is in a message, Windows has \\ there, so take replace('\\\\', \"/\") of it" for n in paths[:1]]
            + [f"{path}:{n}: a status of 128 or more: Windows gives the whole return code, others its low 8 bits" for n in bits[:1]])


# Names which Windows keeps for devices, with any extension, and characters and ends which it does not take: with one such
# file the whole repository cannot be checked out there.
NOT_ON_WINDOWS = re.compile(r"""(?:^|/)(?:con|prn|aux|nul|com\d|lpt\d)(?:\.[^/]*)?(?:/|$)|[<>:"|?*\\]|[ .](?:/|$)""", re.IGNORECASE)


def names_for_windows(paths):
    return [f"{path}: Windows has no file of this name, and the checkout fails there: give it another" for path in paths if NOT_ON_WINDOWS.search(path)]


def notes(change):
    """What is no fault, but goes into the report."""
    ends = [n for path in sorted(change.files) for n in line_ends(path, change.new(path), change.added.get(path, set()))]
    windows = [n for path in sorted(change.files) for n in on_windows(path, change.new(path), change.added.get(path, set()))]
    return not_in_guide(change) + form_changes(change) + way_checks(change)[1] + ends + windows + without_program(cases_and_options(change)[1])


def form_changes(change):
    if not any(p.startswith((OPEN_FORMS, DIAGRAMS)) for p in git("diff", "--name-only", change.base, change.head).splitlines()):
        return []
    rows = forms_of_rows(of_folder(change.head, CASES, ".tsv"))
    other, renamed = diagram_changes(change)
    return form_notes(other, rows, under_new_names(open_forms(change.base), renamed), open_forms(change.head))


# ---- what tests-for.py --check and the mapping say ----


def mapping_faults(change):
    """As `tests-for.py --check`: tests-for.tsv, design/interfaces.tsv, its md table ids and Interfaces touched (ways.tests_for.faults)."""
    tests_for = ways.tests_for
    return tests_for.faults(tests_for.Tree(change.head), change.head)


# ---- the three-way and reads tables (design/tests-for.md, "The tables check") ----

NOT_YET = "apps/cobaltite-cli/tests/three_ways/not_yet.tsv"
MESSAGES = "apps/cobaltite-cli/tests/three_ways/messages.tsv"
DIFFERENCES = "apps/cobaltite-cli/tests/three_ways/differences.tsv"
NOT_LOWERED = "apps/cobaltite-cli/tests/reads/not-lowered.tsv"
NOT_LOWERED_FOLDERS = ("gc", "ibm", "mf", "mf-inside", "rm")


def table_rows(text):
    """(line number, cells) of the rows of a table: blank lines, # lines and a header line are skipped."""
    out = []
    for n, line in enumerate(text.replace("\r", "").split("\n"), 1):
        if not line or line.startswith("#"):
            continue
        cells = line.split("\t")
        if cells[0] in ("program", "way", "what differs"):
            continue
        out.append((n, cells))
    return out


def program_fault(program, tree):
    """Why a program of differences.tsv is no program which the test can take (is_of, Pattern::of), or None."""
    tf = ways.tests_for
    if program.startswith("generated::"):
        return None
    bad = f"the program {program} is not generated::…, path::test#hash, path::test* or path.cbl#hash"
    if program.endswith("*"):
        start = program[:-1]
        if "::" not in start:
            return bad
        name, _, prefix = start.partition("::")
        bins = tf.test_binaries(tree, name)
        if not bins:
            return f"the program {program} is in no test: {name} does not exist"
        fns = set().union(*(tf.test_functions(tree, root) for root, _ in bins))
        if not fns:
            return f"the program {program} is in no test: {name} has no test"
        if prefix and not any(fn.startswith(prefix) for fn in fns):
            return f"the program {program} is in no test: {name} has no test beginning {prefix}"
        return None
    if "#" in program:
        place, _, digest = program.rpartition("#")
        if not re.fullmatch(r"[0-9a-f]{8}", digest):
            return bad
        if ".txt::" in place:
            cases, _, case = place.partition(".txt::")
            file = cases + ".txt"
            tables = [f for f in tree.files if "/tests/" in f and (f == file or f.endswith("/" + file))]
            if not tables:
                return f"the program {program} is in no test: {file} does not exist"
            if not any(case in {i for i in tf.blocks(tree.read(f)) if i} for f in tables):
                return f"the program {program} is in no test: {file} is no cases table"
            return None
        if place.endswith(".cbl"):
            if place in tree.files or any(f.endswith("/" + place) for f in tree.files):
                return None
            return f"the program {program} is in no test: {place} does not exist"
        if "::" in place:
            name, _, test = place.partition("::")
            bins = tf.test_binaries(tree, name)
            if not bins:
                return f"the program {program} is in no test: {name} does not exist"
            fns = set().union(*(tf.test_functions(tree, root) for root, _ in bins))
            if test not in fns:
                return f"the program {program} is in no test: {name} has no test {test}"
            return None
        return bad
    return bad


def not_lowered_fault(program, tree):
    """Why a program of reads/not-lowered.tsv is in no folder of the reads test (reads.rs), or None."""
    if "/" in program:
        folder, _, name = program.partition("/")
        ok = folder in NOT_LOWERED_FOLDERS and f"apps/cobaltite-cli/tests/graph/cases/{folder}/src/{name}.cbl" in tree.files
    else:
        ok = any(f in tree.files for f in (f"apps/cobaltite-cli/tests/compile/{program}.cbl",
                                            f"apps/cobaltite-cli/tests/flow/programs/{program}.cbl"))
    return None if ok else f"the program {program} is in no tests/compile, tests/flow/programs or tests/graph/cases folder"


def table_checks(tree, read=None):
    """The faults of the three-way tables and reads/not-lowered.tsv; [] when they are consistent."""
    read = read or tree.read
    out, seen = [], {}
    for path in (NOT_YET, MESSAGES, DIFFERENCES, NOT_LOWERED):
        if path not in tree.files:
            out.append(f"{path}: the table file is missing")

    def empty(cells):
        return any(not c.strip() for c in cells)

    def duplicate(name, n, cells):
        key = (name, tuple(cells))
        if key in seen:
            out.append(f"{name}:{n}: the row is there twice (at {seen[key]})")
        else:
            seen[key] = n

    for n, c in table_rows(read(NOT_YET)):
        if len(c) not in (3, 4):
            out.append(f"{NOT_YET}:{n}: {len(c)} columns, not 3 or 4")
            continue
        if empty(c):
            out.append(f"{NOT_YET}:{n}: a cell is empty")
        if c[0].strip() not in ("compiled", "java"):
            out.append(f"{NOT_YET}:{n}: way '{c[0]}' is not compiled or java")
        if len(c) == 4 and not re.fullmatch(r"[1-9][0-9]*", c[3].strip()):
            out.append(f"{NOT_YET}:{n}: the count '{c[3]}' is not a positive whole number")
        duplicate(NOT_YET, n, c)
    for n, c in table_rows(read(MESSAGES)):
        if len(c) != 4:
            out.append(f"{MESSAGES}:{n}: {len(c)} columns, not 4")
            continue
        if empty(c):
            out.append(f"{MESSAGES}:{n}: a cell is empty")
        way = c[0][:-len(" (not MF)")] if c[0].endswith(" (not MF)") else c[0]
        if way not in ("compiled", "java"):
            out.append(f"{MESSAGES}:{n}: way '{c[0]}' is not compiled or java (with (not MF))")
        duplicate(MESSAGES, n, c)
    for n, c in table_rows(read(DIFFERENCES)):
        if len(c) != 3:
            out.append(f"{DIFFERENCES}:{n}: {len(c)} columns, not 3")
            continue
        if empty(c):
            out.append(f"{DIFFERENCES}:{n}: a cell is empty")
            continue
        why = program_fault(c[1].strip(), tree)
        if why:
            out.append(f"{DIFFERENCES}:{n}: {why}")
        duplicate(DIFFERENCES, n, c)
    for n, c in table_rows(read(NOT_LOWERED)):
        if len(c) != 2:
            out.append(f"{NOT_LOWERED}:{n}: {len(c)} columns, not 2")
            continue
        if empty(c):
            out.append(f"{NOT_LOWERED}:{n}: a cell is empty")
        why = not_lowered_fault(c[0].strip(), tree)
        if why:
            out.append(f"{NOT_LOWERED}:{n}: {why}")
    return out


# ---- the case-state gate (design/precheck.md, "The gate") ----

NOT_YET_MSG = "--- not yet "
REFUSING = {"refused", "no", "stops"}
NO_TESTS_MSG = ("this change touches executable case files ({files}); --no-tests would skip their state check: "
                "run the tests step, or the commands of precheck.py case-state <base>")


def executable_case_file(path):
    """Every file under (crates|apps)/<pkg>/tests/ except the test code *.rs and the Markdown pages *.md (tests-for.py)."""
    return ways.tests_for.executable_case_file(path)


def product_code(path):
    return (path.startswith(("crates/", "apps/", "vendor/")) or path in ("Cargo.toml", "Cargo.lock")) \
        and not executable_case_file(path) and not path.endswith(".md")


def solid(mark):
    """A way mark which claims that the tree does what the case says: right, yes, holds."""
    return mark in ("right", "yes", "holds")


def commits_of(change):
    """Each commit of the range against its first parent, in order (D1: a design change is a commit, not a range)."""
    return [Change(sha + "^", sha) for sha in git("rev-list", "--reverse", f"{change.base}..{change.head}").split()]


def subject_of(commit):
    return git("log", "-1", "--format=%s", commit.head).strip()


def design_change(change, subject):
    """No product code in the commit, and either a path under .claude/ledger/selfcheck/ or a subject starting with Design."""
    return not any(product_code(p) for p in change.files) \
        and (any(p.startswith(".claude/ledger/selfcheck/") for p in change.files) or subject.startswith("Design"))


def touches_case(change):
    """Whether the change touches an executable case file (design/cases rows do not count)."""
    return any(executable_case_file(p) for p in change.files)


def no_tests_guard(change, no_tests):
    """Refused when --no-tests is given, the range touches executable case files and it has no product code anywhere."""
    if not no_tests or not touches_case(change) or any(product_code(p) for p in change.files):
        return []
    files = ", ".join(sorted(p for p in change.files if executable_case_file(p)))
    return [NO_TESTS_MSG.format(files=files)]


def blocks_of(path, text):
    """Blocks of a *_cases.txt / *_cases.json as (id, block) pairs in file order; repeated ids keep every block."""
    if path.endswith(".json"):
        try:
            rows = json.loads(text or "[]")
        except ValueError:
            return []
        return [(r.get("id"), r) for r in rows if isinstance(r, dict) and r.get("id")]
    out, parts = [], re.split(r"^=== ", text.replace("\r", ""), flags=re.M)
    for p in parts[1:]:
        cid = p.split(None, 1)[0]
        if cid:
            out.append((cid, p.rstrip()))
    return out


def occurrences(blocks):
    """{id: [block in file order]}: parent and commit blocks are paired by id and occurrence index in file order."""
    out = {}
    for cid, b in blocks:
        out.setdefault(cid, []).append(b)
    return out


def paired(old_occ, cid, k):
    """The k-th block of id `cid` in the parent, or None (a new block, or an extra occurrence)."""
    olds = old_occ.get(cid, [])
    return olds[k] if k < len(olds) else None


def json_parts(row):
    """State and body of a row of a *_cases.json: the body is the row without `state`."""
    return {"state": row.get("state"),
            "body": json.dumps({k: v for k, v in row.items() if k != "state"}, sort_keys=True, ensure_ascii=False)}


def rows_of(text):
    """Rows of a design/cases table by id: {id: cells}."""
    lines = [l for l in (text or "").replace("\r", "").split("\n") if l]
    if not lines:
        return {}
    head = lines[0].split("\t")
    out = {}
    for l in lines[1:]:
        c = l.split("\t")
        if len(c) == len(head):
            out[c[0]] = dict(zip(head, c))
    return out


def agreement_errors(rowpath, row, cid, path, marks):
    """R2: a changed row and a program of the same id which disagree."""
    out = []
    for w in ("run", "compiled", "java", "check", "graph"):
        if w in row and w in marks:
            rc, m = row[w], marks[w]
            if rc == "yes" and m in ("refused", "no", "?", "not looked at", "n/a", "read"):
                out.append(f"{rowpath}: {cid}: {w} yes, but its program says {w} {m} in {path}")
            if rc == "no" and row.get("state") == "ok" and m in ("right", "yes"):
                out.append(f"{rowpath}: {cid}: {w} no, but its program says {w} {m} in {path}")
    return out


def structure_errors(path, cid, info, uses_ny, fam_right):
    """R1: the vocabulary of the marks, and the `--- not yet` lines of a block with a facts line; [] when clean."""
    out, marks = [], info["marks"]
    known = ("right", "wrong", "refused", "?") if fam_right else ("yes", "no", "wrong", "refused", "stops", "open", "n/a", "read", "not looked at", "unknown")
    for w, m in marks.items():
        if m not in known:
            out.append(f"{path}: {cid}: {w} is {m}, not one of {' '.join(known)}")
    if uses_ny or fam_right:
        for w, m in marks.items():
            if w in ("check", "graph"):
                continue
            if m in REFUSING:
                ms = [x for x in info["not_yet"] if x[0] is None or x[0] == w]
                if not ms:
                    out.append(f"{path}: {cid}: {w} is {m}, and no `--- not yet <words>` line says why")
                elif not any(len(words.split()) > 1 for _, words in ms):
                    out.append(f"{path}: {cid}: {w} is {m}, and its `--- not yet` line has one word only; give two words or more")
        for way, _ in info["not_yet"]:
            if way in ("check", "graph"):
                continue
            if way is None:
                if not any(v in REFUSING for w2, v in marks.items() if w2 in ("run", "compiled", "java")):
                    out.append(f"{path}: {cid}: a `--- not yet` line is for no way which refuses")
            elif marks.get(way) not in REFUSING:
                out.append(f"{path}: {cid}: a `--- not yet ({way})` line is for a way which is not refusing ({marks.get(way)})")
    return out


def commit_case_checks(change, strict):
    """R1 structure, R2 row/program agreement, and R3 tree today (when the commit is a design change, `strict`) on the
    changed blocks and rows of one commit; the error lines in file and block order."""
    out = []
    case_files = sorted(p for p in change.files if executable_case_file(p))
    tables = sorted(p for p in change.files if p.startswith(CASES) and p.endswith(".tsv"))
    changed_rows = {}
    for p in tables:
        old, new = rows_of(change.old(p)), rows_of(change.new(p))
        for rid, row in new.items():
            if old.get(rid) != row:
                changed_rows[rid.lower()] = (p, row)
    for p in case_files:
        if not re.search(r"_cases\.(txt|json)$", p):
            continue
        old_text, new_text = change.old(p), change.new(p)
        old_occ = occurrences(blocks_of(p, old_text))
        uses_ny = NOT_YET_MSG in new_text or NOT_YET_MSG in old_text
        fam_right = bool(re.search(r"(?:strings|arithmetic)_cases\.txt$", p))
        seen = {}
        for cid, block in blocks_of(p, new_text):
            k = seen.get(cid, 0)
            seen[cid] = k + 1
            old_block = paired(old_occ, cid, k)
            if old_block == block:
                continue
            if p.endswith(".json"):
                info = json_parts(block)
                if info["state"] not in ("holds", "wrong"):
                    out.append(f"{p}: {cid}: state {info['state']} is not holds or wrong")
                elif strict and solid(info["state"]):
                    base = json_parts(old_block) if old_block is not None else None
                    if not base or not solid(base["state"]) or base["body"] != info["body"]:
                        why = "the case is new" if not base else (
                            "its program or expectation changed" if base["body"] != info["body"] else f"the base tree has it {base['state']}")
                        out.append(f"{p}: {cid}: {info['state']}, but this design change (no code under crates/ or apps/) cannot make the tree satisfy it: {why}. Mark it wrong with what it shows, or land this case with the code task")
                continue
            info = ways.case_parts(block)
            marks = info["marks"]
            if not marks:
                continue
            out += structure_errors(p, cid, info, uses_ny, fam_right)
            if cid.lower() in changed_rows:
                rp, row = changed_rows[cid.lower()]
                out += agreement_errors(rp, row, cid, p, marks)
            if strict:
                base = ways.case_parts(old_block) if old_block is not None else None
                for w, m in marks.items():
                    if solid(m):
                        base_mark = base["marks"].get(w) if base else None
                        if not base or not solid(base_mark) or base["body"] != info["body"]:
                            why = "the case is new" if not base else (
                                "its program or expectation changed" if base["body"] != info["body"] else f"the base tree has it {base_mark}")
                            out.append(f"{p}: {cid}: {w} is {m}, but this design change (no code under crates/ or apps/) cannot make the tree satisfy it: {why}. "
                                       f"Mark it with what the tree gives today (not yet: `{w} refused` + `--- not yet <words>`, or `{w} wrong` + `--- seen <shown>`), or land this case with the code task")
    # A changed row whose program block itself did not change still has to agree with it.
    for rid, (rp, row) in changed_rows.items():
        for p in case_files:
            if not re.search(r"_cases\.txt$", p):
                continue
            old_occ = occurrences(blocks_of(p, change.old(p)))
            seen = {}
            for cid, block in blocks_of(p, change.new(p)):
                k = seen.get(cid, 0)
                seen[cid] = k + 1
                if cid.lower() != rid or old_occ.get(cid, [])[k:k + 1] != [block]:
                    continue
                out += agreement_errors(rp, row, cid, p, ways.case_parts(block)["marks"])
    return out


def case_state_checks(change, no_tests=False):
    """The case-state gate over a range: R1, R2 and R3 (for a design commit) on each commit of the range in order,
    then the --no-tests guard over the whole range; the error lines."""
    out = []
    for commit in commits_of(change):
        out += commit_case_checks(commit, design_change(commit, subject_of(commit)))
    out += no_tests_guard(change, no_tests)
    return out


def case_state(change, needs_run=False):
    """(lines, exit status) of `precheck.py case-state <base> [--needs-run]` on the committed range base..HEAD."""
    if needs_run:
        return (["touches case files"], 1) if touches_case(change) else ([], 0)
    if not touches_case(change):
        return ["case-state: ok (no executable case file changed)"], 0
    found = case_state_checks(change)
    if found:
        return found + [f"case-state: FAILED ({len(found)} faults)"], 1
    files = sorted(p for p in change.files if executable_case_file(p))
    if any(product_code(p) for p in change.files):
        return [f"case-state: ok ({len(files)} executable case files changed; code in the range: the tests step and the full test cover them)"], 0
    out, ids, has_case_line = [], set(), False
    for kind, env, crate, a, b, c in mapped(change):
        if kind == "case":
            has_case_line = True
            if a != "-":
                ids.update(a.split(","))
            prefix = f"COBALTITE_CASES={a} " if a != "-" else ""
            out.append(f"run: {prefix}cargo test --locked -p {crate} --test {b} -- {c}")
        elif kind in ("cargo", "cargo-env") and a.startswith("--test ") and "three_ways" not in a:
            prefix = f"{env} " if env and env != "-" else ""
            out.append(f"run: {prefix}cargo test --locked -p {crate} {a}")
    if has_case_line:
        out.append(f"case-state: ok ({len(ids)} case ids changed; run the lines above on the built tree)")
    else:
        out.append(f"case-state: ok ({len(files)} executable case files changed; run the lines above on the built tree)")
    return out, 0


# ---- all of the text ----


def text_checks(change, is_batch=False, no_tests=False):
    out = languages(change)
    out += names_for_windows(git("ls-tree", "-r", "--name-only", "-z", change.head).split("\0"))
    out += form_checks(change)
    out += list_checks(change, is_batch)[0]
    for path in change.files:
        if path.startswith("docs/") and path.endswith(".md"):
            out += docs_text(path, change.old(path), change.new(path), change.added.get(path, set()))
    rows = inventory_rows(change.new(INVENTORY))
    pages = (f"docs/{TOTALS}", f"docs/zh/{TOTALS}", f"docs/ja/{TOTALS}")
    for page in pages if {INVENTORY, *pages} & change.files.keys() else ():
        out += totals(rows, page, change.new(page))
    out += sites(inventory_rows(change.old(INVENTORY)), rows, change.new)
    return out + refusals(change) + way_checks(change)[0] + mapping_faults(change) + case_state_checks(change, no_tests)


# ---- clippy ----

# Enums of cobaltite-ir: a new operation or end has to be thought of at each place which goes through all of them.
ENUMS = {"Operation", "End", "Condition"}
# A match which names fewer variants picks some out; one which names more goes through the enum, and forgets some.
GOES_THROUGH = 5
WILDCARD = "clippy::wildcard_enum_match_arm"


def match_around(lines, arm):
    """The lines of the match (first, last) which has the arm at a line, by the indentation of rustfmt."""
    def indent(line):
        return len(line) - len(line.lstrip())

    inner = indent(lines[arm - 1])
    first = next((n for n in range(arm - 1, 0, -1) if lines[n - 1].strip() and indent(lines[n - 1]) < inner), arm)
    last = next((n for n in range(arm + 1, len(lines) + 1) if lines[n - 1].strip() and indent(lines[n - 1]) < inner), arm)
    return first, last


def swallowed(message):
    """The enum and the variants which clippy names in place of `_`."""
    for child in message.get("children", []):
        for span in child["spans"]:
            if text := span.get("suggested_replacement"):
                found = re.findall(r"(\w+)::(\w+)(?=\s*(?:[({|]|$))", text)
                if found:
                    return found[0][0], [v for _, v in found]
    return "", []


def clippy(stream, added, read):
    """What clippy says of the lines which the change adds; of a `_` arm, where the change touches its match."""
    out = {}
    for line in stream:
        if not line.startswith("{"):
            continue
        record = json.loads(line)
        message = record.get("message")
        if record["reason"] != "compiler-message" or not message["code"]:
            continue
        name = message["code"]["code"]
        span = next((s for s in message["spans"] if s["is_primary"]), None)
        if not span or not name.startswith("clippy::") or span["file_name"] not in added:
            continue
        path, first, last, text = span["file_name"], span["line_start"], span["line_end"], message["message"]
        if name == WILDCARD:
            enum, variants = swallowed(message)
            if enum not in ENUMS:
                continue
            lines = read(path).splitlines()
            first, last = match_around(lines, first)
            named = set(re.findall(rf"\b{enum}::(\w+)", "\n".join(lines[first - 1:last]))) - set(variants)
            if len(named) < GOES_THROUGH:
                continue
            text = f"`_` in a match which names {len(named)} variants of {enum} hides: {', '.join(variants)}"
        if not added[path].isdisjoint(range(first, last + 1)):
            out[f"{path}:{span['line_start']}: {text} ({name})"] = None
    return list(out)


# ---- what run did before ----

# The list of what `run` does with each program of the tests, made by the full test of a batch.
RESULTS = "apps/cobaltite-cli/tests/three_ways/results.tsv"
TOLD = "Changed-results:"
# In the message of the commit which puts the new list in the place of the old one.
OF_BATCH = "Results-of-batch:"


# What `run` does not use.
OTHERS = r"cobaltite-(java|llvm|native|lint|graph|gui|lsp|vscode)/"


def is_code(path):
    """Whether what `run` does can depend on a file."""
    return bool(re.match(rf"(crates|apps)/(?!{OTHERS})[^/]+/(?!tests/)|Cargo\.|vendor/", path)) and not path.endswith(".md")


def results_of(text):
    """The list: key -> result."""
    return dict(line.split("\t", 1) for line in text.splitlines() if line and line[0] != "#")


def replaces_list(before, after):
    """Whether the list is made anew. A line which only says that a program varies, with the reason, is written by hand."""
    before, after = results_of(before), results_of(after)
    return bool(before.keys() - after.keys()) or any(before.get(k) != r and not re.match(r"varies - - - \S", r) for k, r in after.items())


def list_commit(head, base=None):
    """The commit which made the list of `head`; lines written by hand make none. If a branch since `base` made one and took it
    back, the list is that of the base, and what the branch told before still counts."""
    if base and not replaces_list(show(base, RESULTS), show(head, RESULTS)):
        head = base
    commits = git("log", "--format=%H", head, "--", RESULTS).split()
    return next((c for c in commits if replaces_list(show(f"{c}^", RESULTS), show(c, RESULTS))), None)


def is_of_batch(sha):
    """Whether a commit says in a line of its own that it is that of a batch, and changes nothing but the list."""
    message = git("log", "-1", "--format=%B", sha)
    return (any(re.fullmatch(rf"{OF_BATCH} \S.*", line.rstrip()) for line in message.splitlines())
            and git("diff", "--name-only", f"{sha}^", sha).split() == [RESULTS])


def list_checks(change, is_batch=False):
    """What to correct and what to show of the list: a branch with one of its own would tell nobody what it changed, and a program which
    varies is not compared any more. `is_batch`: whether the caller expects the commit of a batch."""
    old, new = change.old(RESULTS), change.new(RESULTS)
    if not old or old == new:
        return [], []
    wrong, known = [], []
    own = git("rev-list", f"{change.base}..{change.head}").split()
    told = {}
    for sha in own:
        for name, has_reason in told_results(git("log", "-1", "--format=%B", sha)):
            if has_reason:
                told.setdefault(name, sha[:9])
    before = results_of(old)
    for key, result in results_of(new).items():
        if not (m := re.match(r"varies - - - (\S.*)", result)) or before.get(key) == result:
            continue
        line = f"{RESULTS}: {key} is not compared any more, as a line by hand says that it varies: {m[1]}"
        if key in told:
            known.append(f"{line} (told by {told[key]})")
        else:
            wrong.append(f"{line}. Tell it in a commit message in one line: {TOLD} {key}: <why>")
    sha = list_commit(change.head, change.base)
    if sha in own:
        if is_batch and is_of_batch(sha):
            known.append(f"{RESULTS}: {sha[:9]} makes this list anew, as that of a batch: {git('log', '-1', '--format=%s', sha).strip()}")
        else:
            wrong.append(f"{RESULTS}: {sha[:9]} makes this list anew, which only the full test of a batch does (a commit of this file alone, with a line"
                         f" `{OF_BATCH} <batch>`, checked with --batch); take it back: git checkout {change.base[:9]} -- {RESULTS}")
    return wrong, known


def commits_since(listed, head, base):
    """The commits since the list, the newest first: (hash, message, whether it is one since `base`)."""
    own = set(git("rev-list", f"{base}..{head}").split())
    out = git("log", "--format=%H%x00%B%x01", f"{listed}..{head}" if listed else head)
    all_of = [c.strip("\n").split("\0", 1) for c in out.split("\1") if c.strip()]
    return [(sha, message, sha in own) for sha, message in all_of]


NO_BASE = "a change of this branch cannot be told from theirs"


def told_results(message):
    """The names of each line `Changed-results: <name>, <name>: <why>`: [(name, whether there is a reason)]."""
    out = []
    for line in message.splitlines():
        if line.strip().startswith(TOLD):
            of, _, why = line.strip()[len(TOLD):].strip().partition(": ")
            out += [(n.strip().rstrip(":"), bool(why.strip())) for n in of.split(",") if n.strip()]
    return out


def is_named(name, program, dialect):
    """Whether a name is that of the dialect or of all its versions, or of the program, its test or its file: whole, with or without
    the folders."""
    place = program.split("#")[0]
    whole = (program, place, place.split("::")[0])
    return dialect == name or dialect.startswith(name + ":") or any(w == name or w.endswith("/" + name) for w in whole)


def is_dialect(name, dialect):
    """Whether a name of a line is a dialect alone, so that it says nothing of which programs."""
    return dialect == name or dialect.startswith(name + ":")


def changes(lines):
    """(program, dialect, parts, old, new) of each program whose result is not that of the list."""
    return [tuple(line.rstrip("\n").split("\t")[1:]) for line in lines if line.startswith("changed\t")]


def results(lines, commits, old_branches=False, of_base=None):
    """What to correct and what to tell, of what the test results_of_run wrote. `commits`: as commits_since gives them. `old_branches`: a
    change which no commit tells is only shown, as branches from before this check do not tell theirs; all else fails as ever. `of_base`: the
    lines of the same test on the base; None: not known. Where only an earlier commit tells a program, by its dialect alone, the line covers it
    when the base had the same result: else it is a change of this branch, which nobody told."""
    lines = [line.rstrip("\n") for line in lines]
    wrong = []
    # Without its last line nothing was compared, which is not the same as no change.
    ends = [line for line in lines if re.match(r"run results: \d+ programs, ", line)]
    if not ends:
        wrong.append("results_of_run did not come to its end: there is no line `run results: <n> programs`")
    elif any("not a whole run" in line for line in ends):
        wrong.append("results_of_run ran only a part of the programs: unset COBALTITE_THREE_WAYS")
    names = []
    for sha, message, is_own in commits:
        for name, has_reason in told_results(message):
            if is_own and not has_reason:
                wrong.append(f"{TOLD} {name}: the reason is missing ({sha[:9]})")
            names.append((name, sha[:9], is_own))
    # Those of the branch first: what only an earlier commit told may be another change of the same program.
    names.sort(key=lambda n: not n[2])
    untold, told, doubtful = {}, {}, 0
    before = None if of_base is None else {(program, dialect, new) for program, dialect, _, _, new in changes(of_base)}
    for program, dialect, parts, old, new in changes(lines):
        of = [n for n in names if is_named(n[0], program, dialect)]
        by = next((n for n in of if n[2] or not is_dialect(n[0], dialect)), None)
        if of and not by:
            if before is not None and (program, dialect, new) in before:
                by = of[0]
            doubtful += before is None
        if by:
            told.setdefault(by, Counter())[f"{program.split('#')[0]} ({dialect})"] += 1
        else:
            untold.setdefault((program.split("#")[0], dialect), []).append((program, parts, old, new))
    known = []
    to = known if old_branches else wrong
    for (place, dialect), all_of in sorted(untold.items()):
        program, parts, old, new = all_of[0]
        more = f" and {len(all_of) - 1} more of it" if len(all_of) > 1 else ""
        to.append(f"{program} ({dialect}){more}: {parts} changed: {old} -> {new}")
    if untold:
        if doubtful:
            to.append(f"{doubtful} of them are told by an earlier commit for their whole dialect only, and the results of the base are not known:"
                      f" {NO_BASE}")
        to.append(f"run gives another result for {sum(map(len, untold.values()))} programs. If it is meant, tell in the guide who is affected, and in a"
                     f" commit message in one line: {TOLD} <dialect, file or file::test>, ...: <why, or the page of the guide>")
    for (name, sha, is_own), places in told.items():
        known.append(f"run gives another result, as told: {places.total()} programs of {name} ({sha}{'' if is_own else ', before this branch'})")
        # A dialect says nothing of which programs; nor does a name which an earlier commit told say that this change is the same.
        if "." not in name or not is_own:
            known += [f"  {place}" + (f", {n} programs" if n > 1 else "") for place, n in sorted(places.items())]
    return wrong, known


# ---- what to build and test ----


def crates(change, tracked):
    """The changed crates, with what cargo test takes for their changed tests: [(crate, [option, ...])]."""
    out = {}
    for path in change.files:
        m = re.match(r"((?:crates|apps)/([^/]+))/(src|tests)/([^/]+)", path)
        if not m or f"{m[1]}/Cargo.toml" not in tracked:
            continue
        options = out.setdefault(m[2], [])
        name = re.sub(r"\.rs$", "", m[4])
        if m[3] == "src":
            option = "--lib" if f"{m[1]}/src/lib.rs" in tracked else "--bins"
        elif f"{m[1]}/tests/{name}.rs" in tracked or f"{m[1]}/tests/{name}/main.rs" in tracked:
            option = f"--test {name}"
        else:
            continue
        if option not in options:
            options.append(option)
    return sorted(out.items())


def plain(i):
    return re.sub(r"^([^\W\d_]+)-(?=[0-9])", r"\1", i)


def ids_which_take(name):
    """The ids, in the form of `plain` and small letters, for which this program runs: its own and that of its row (`CHK-046` for
    `CHK-046a`, `calls-1160` for `calls-1160-as-1122`), as `is_of` in apps/cobaltite-cli/tests/selection/mod.rs has it."""
    name = plain(name)
    return {name.lower()} | {name[:m.end()].lower() for m in re.finditer(r"[0-9](?=-|[a-z]+$)", name)}


def asked_of(asked, programs):
    """What each test is asked, and the ids of which no test has a program: ({test: ids}, {id: tests}). `asked`: test -> ids. `programs`:
    test -> the programs of its files, None where they are not in a *_cases.txt; that test gets all, and tells what it does not have."""
    takes = {test: names and {i for name in names for i in ids_which_take(name)} for test, names in programs.items()}
    out = {test: [i for i in ids if takes[test] is None or plain(i).lower() in takes[test]] for test, ids in asked.items()}
    kept = {i for ids in out.values() for i in ids}
    left = {}
    for test, ids in asked.items():
        for i in ids:
            if i not in kept:
                left.setdefault(i, []).append(test)
    return out, left


def changed_cases(change, all_of=()):
    """What to run for the changed programs of *_cases.txt and rows of design/cases, but for the files of tests in `all_of`, which run whole:
    [(ids or -, crate, file of tests, functions)]; and the ids of which their tests have no program, id -> tests. The comparison of all
    programs (three_ways) and the databases are left to the batch."""
    needed = ways.tests_for.Needed(change.base, change.head)
    needed.files = [f for f in needed.files if re.search(r"/tests/\w+_cases\.txt$|^design/cases/.*\.tsv$", f)]
    needed.look()
    look = ways.Ways(needed.tree)
    folders = {root.rsplit("/", 1)[1][:-3]: root for root in needed.tree.roots}

    def programs(target, test):
        path = next((i.path for i in needed.tree.tests(folders[target]) if i.name == test), folders[target])
        files = look.seen(path, test)[1]
        return {i for f in files for i in ways.tests_for.blocks(needed.tree.read(f)) if i} if files else None

    # What runs whole has them all.
    asked = {t: ids for t, ids in needed.cases.items() if t[1] != "three_ways" and (t[0], f"--test {t[1]}") not in all_of}
    some, left = asked_of(asked, {t: programs(*t[1:]) for t in asked})
    whole = {i for t, ids in needed.cases.items() if t not in asked and t[1] != "three_ways" for i in ids}
    out = [(",".join(ids), *t) for t, ids in some.items() if ids]
    out += [("-", crate, target, " ".join(tests)) for (crate, target), tests in needed.some.items()]
    return (sorted(o for o in out if o[2] not in ("three_ways", "--lib") and (o[1], f"--test {o[2]}") not in all_of),
            {i: [f"{target}::{test}" for _, target, test in tests] for i, tests in left.items() if i not in whole})


def cases_and_options(change):
    """`changed_cases` beside the changed crates and files of tests, which run whole."""
    tracked = set(git("ls-files", "crates", "apps").splitlines())
    return changed_cases(change, {(crate, option) for crate, options in crates(change, tracked) for option in options})


# ---- the plan of the tests step (design/tests-for.md, "The mapped plan of precheck.py") ----

# The whole targets which the rules step of precheck.sh runs.
RULES_TARGETS = ("dialect_questions", "docs_contents", "manual_pages", "unspecified", "old_names", "design_cases", "every_form")
# The commands which the rules step runs: the docs tests, the tests of the scripts and the tables check.
RULES_SCRIPTS = ("precheck_test.py", "ways_test.py", "tests_for_test.py", "join_check_test.py", "branch_check_test.py")
# The check which the check step runs.
WORKSPACE_CHECK = "cargo check --locked --workspace --tests"


def mapped(change):
    """The lines (kind, env, crate, a, b, c) of the tests step for a change: the crates and cases plan and the mapped
    commands of Needed, as `plan_lines` orders them."""
    tests_for = ways.tests_for
    tracked = set(git("ls-files", "crates", "apps").splitlines())
    crate_plan = crates(change, tracked)
    case_plan = changed_cases(change, {(crate, option) for crate, options in crate_plan for option in options})[0]
    need = tests_for.Needed(change.base, change.head).look()
    return plan_lines(crate_plan, case_plan, need)


def plan_lines(crate_plan, case_plan, need):
    """The lines (kind, env, crate, a, b, c) of the tests step: the existing crates and cases plan and the mapped
    commands of Needed, in the order of design/tests-for.md; what the rules or check step runs is not repeated; what
    is left to the full test or a database is a skip line."""
    tests_for = ways.tests_for
    rules = {("cobaltite-rules", target) for target in RULES_TARGETS}
    skipped_by_step = {
        f"{tests_for.CARGO} {tests_for.DOCUMENTS}",
        tests_for.TABLES,
        WORKSPACE_CHECK,
        *(f"python3 tools/dev/{script}" for script in RULES_SCRIPTS),
    }
    lines = []

    def runs_target(crate, target):
        """Whether `precheck.py crates` of `crate` already runs the whole binary `target`."""
        for c, options in crate_plan:
            words = " ".join(options).split()
            if c == crate and any(words[i] == "--test" and i + 1 < len(words) and words[i + 1] == target for i in range(len(words))):
                return True
        return False

    def runs_lib(crate):
        return any(c == crate and "--lib" in " ".join(options).split() for c, options in crate_plan)

    # 1. The changed crates and test files of `precheck.py crates`, unless a mapped whole crate runs them.
    for crate, options in crate_plan:
        if crate in need.crates:
            continue
        lines.append(("cargo", "-", crate, " ".join(options) or "-", "-", "-"))
    # 2. The changed cases and rows of `precheck.py cases`, unless the target runs whole already.
    for ids, crate, target, names in case_plan:
        if (crate, target) in rules or crate in need.crates or (crate, target) in need.whole:
            continue
        lines.append(("case", "-", crate, ids, target, names))
    # 3. The mapped whole crates, whole targets and named functions.
    for crate in need.crates:
        lines.append(("cargo", "-", crate, "-", "-", "-"))
    for crate, target in need.whole:
        if crate in need.crates or (crate, target) in rules or (crate, target) == ("cobaltite-cli", "three_ways"):
            continue
        if runs_target(crate, target):
            continue
        lines.append(("cargo", "-", crate, f"--test {target}", "-", "-"))
    for (crate, target), functions in need.some.items():
        if crate in need.crates or (crate, target) in need.whole or (crate, target) in rules:
            continue
        if target == "--lib" and runs_lib(crate):
            continue
        if target != "--lib" and runs_target(crate, target):
            continue
        already = {name for _, c, t, names in case_plan if c == crate and t == target for name in names.split()}
        left = [function for function in functions if function not in already]
        if not left:
            continue
        where = "--lib" if target == "--lib" else f"--test {target}"
        lines.append(("cargo", "-", crate, f"{where} -- {' '.join(left)}", "-", "-"))
    # 4. The mapped commands which no other step of precheck.sh runs.
    golden = []
    for command in need.others:
        if command in skipped_by_step:
            continue
        if command == tests_for.GOLDEN or "golden" in command:
            golden.append(("skip", "-", "-", "golden:full left to the full test of the batch", "-", "-"))
        else:
            # Every other command (python3 ..., bash ..., the cargo command of a changed test file which names javac or
            # java, or any other command line) is run as given by `bash -c`.
            lines.append(("python", "-", "-", command, "-", "-"))
    # 5. One COBALTITE_THREE_WAYS line for the merged names of the selection.
    if need.ways:
        lines.append(("cargo-env", "COBALTITE_THREE_WAYS=" + ",".join(need.ways), "cobaltite-cli", "--test three_ways -- three_ways", "-", "-"))
    # 6. What is left to the full test of a batch or to a database run.
    lines += golden
    if ("cobaltite-cli", "three_ways") in need.whole and "cobaltite-cli" not in need.crates:
        lines.append(("skip", "-", "-", "three_ways: whole run left to the full test of the batch", "-", "-"))
    for test in need.databases:
        lines.append(("skip", "-", "-", f"oracle {test}: needs a database", "-", "-"))
    return lines


def by_tests(ids_of, what):
    """A line for each group of tests with its ids: {id: tests}."""
    groups = {}
    for i, tests in ids_of.items():
        groups.setdefault(", ".join(dict.fromkeys(tests)), []).append(i)
    return [f"{tests}: {what}: {', '.join(ids[:12])}{f' and {len(ids) - 12} more' if len(ids) > 12 else ''}" for tests, ids in groups.items()]


def without_program(left):
    return by_tests(left, "not run there, as its files have no program of these changed ids")


def not_run(lines):
    """The ids given to tests of which none ran them, and those of which no test said anything. `lines`: for each run `given <ids> <test>`,
    and then what its tables said (`told` in apps/cobaltite-cli/tests/selection/mod.rs). A test which says nothing has no table and ran
    whole, or was skipped, as compile.rs without clang: the log of a green test does not tell which."""
    ran, tests, asked, given = set(), {}, {}, []
    for line in lines:
        if line.startswith("given "):
            _, ids, test = line.split()
            given = ids.split(",")
            for i in given:
                asked.setdefault(i, []).append(test)
        elif found := re.search(r"\d+ of \d+ cases \(COBALTITE_CASES\)(?:, (?:not in this table|this table has none of): (.*))?$", line.rstrip()):
            others = set((found[1] or "").split(", "))
            ran.update(i for i in given if i not in others)
            for i in given:
                tests.setdefault(i, []).append(test)
    wrong = [f"{i}: no table which was asked has this case: {', '.join(dict.fromkeys(of))}" for i, of in tests.items() if i not in ran]
    return wrong, by_tests({i: of for i, of in asked.items() if i not in tests}, "said no number of cases, so it ran whole or was skipped, for the changed ids")


def main():
    if sys.argv[1:] == ["selected"]:
        found, silent = not_run(sys.stdin)
        print(*silent, sep="\n", end="\n" if silent else "", file=sys.stderr)
        print("\n".join(found), end="\n" if found else "")
        sys.exit(1 if found else 0)
    if sys.argv[1:] == ["tables"]:
        found = table_checks(ways.tests_for.Tree())
        print("\n".join(found) if found else "the three-way and reads tables are consistent")
        sys.exit(1 if found else 0)
    what, base, *options = sys.argv[1:]
    of_base = None
    if what == "results" and "--base-results" in options:
        at = options.index("--base-results")
        with open(options[at + 1], encoding="utf-8", errors="replace") as f:
            of_base = f.readlines()
        del options[at:at + 2]
        if not any(re.match(r"run results: \d+ programs, (?!.*not a whole run)", line) for line in of_base):
            sys.exit("the run of the base did not come to its end, or ran a part: its results say nothing")
    if what == "case-state":
        if set(options) - {"--needs-run"}:
            sys.exit(__doc__)
        lines, code = case_state(Change(base, "HEAD"), "--needs-run" in options)
        if lines:
            print("\n".join(lines))
        sys.exit(code)
    if set(options) - ({"--batch", "--old-branches"} | ({"--no-tests"} if what == "text" else set())):
        sys.exit(__doc__)
    is_batch = "--batch" in options
    change = Change(base, with_uncommitted() if what == "text" else "HEAD")
    if what == "text":
        found = text_checks(change, is_batch, "--no-tests" in options)
    elif what == "notes":
        print(*notes(change), *list_checks(change, is_batch)[1], sep="\n")
        return
    elif what == "code":
        print("\n".join(p for p in git("diff", "--name-only", change.base, change.head).splitlines() if is_code(p)))
        return
    elif what == "results":
        found, known = results(sys.stdin, commits_since(list_commit(change.head, change.base), change.head, change.base),
                               "--old-branches" in options, of_base)
        wrong, shown = list_checks(change, is_batch)
        found += wrong
        known += shown
        print(*known, sep="\n", end="\n" if known else "")
    elif what == "clippy":
        found = clippy(sys.stdin, change.added, change.new)
    elif what == "mapped":
        out = ["\t".join(line) for line in mapped(change)]
        print("\n".join(out), end="\n" if out else "")
        return
    else:
        if what == "cases":
            for line in cases_and_options(change)[0]:
                print(*line)
            return
        tracked = set(git("ls-files", "crates", "apps").splitlines())
        for crate, options in crates(change, tracked):
            print(crate, *options)
        return
    print("\n".join(found), end="\n" if found else "")
    sys.exit(1 if found else 0)


if __name__ == "__main__":
    main()
