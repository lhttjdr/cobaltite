#!/usr/bin/env python3
"""Row ids of the case tables (STF-383) and codes of unspecified points (UAR014) which an incoming tree adds and which the base has for
another case get the next free number, at every place of the incoming tree. Run it before each merge.

usage: python3 -I tools/dev/renumber.py <base> <incoming> [--same <id>,…] [--other <id>,…] [--do]
  <base>, <incoming>: a commit, a branch, or the folder of a worktree. Of a folder the dry run reads the files as they are.
  --same, --other: the answer for ids it is in doubt about: the same case in other words, or another case.
  --do: writes a commit on top of <incoming> and prints its id, which is what to merge. No branch and no worktree changes.

The same case keeps its id: equal words, the same program, or nearly the same words. A row which the base has under another id, word for
word or with the same program, takes that id. Lines which were there before the trees parted are not touched. The new number is
behind the highest of both trees and, for a code, of the branch main. A code which users have, as main has it for the same point, is
never changed: it is told, as then the base has to change.
Exit: 0 done or nothing to do, 1 there are doubts or places to correct by hand (--do does not write with doubts), 2 wrong use."""
import collections
import difflib
import hashlib
import os
import re
import subprocess
import sys
import tempfile

SKIPPED = ("reference/", ".claude/", "vendor/")
TABLES = re.compile(r"design/cases/[^/]+\.tsv\Z")
POINTS = re.compile(r"crates/cobaltite-rules/unspecified/[^/]+\.toml\Z")
CASES = re.compile(r"apps/cobaltite-cli/tests/\w+_cases\.txt\Z")
PROGRAM = re.compile(r"(?:.*/)?([A-Za-z]{2,6})(\d{3})\.cbl\Z")
ROW = re.compile(r"([A-Z]{2,6})-(\d+)\t([^\t\n]*)\t([^\t\n]*)", re.M)
SAME, OTHER, WORDS = 0.8, 0.5, 0.99
RANGE = r" to | through | bis | ?から ?| ?到 ?| ?至 ?| ?[–—~〜] ?|-"
LIST = r", and |, or |, | and | or |、| ?和 ?| ?と ?|と "


class Wrong(Exception):
    pass


def git(root, *args, given=None, env=None):
    done = subprocess.run(["git", "-C", root, *args], input=given, capture_output=True, env=env)
    if done.returncode:
        raise Wrong(f"git {' '.join(args[:3])}: {done.stderr.decode(errors='replace').strip()}")
    return done.stdout


def text(data):
    return data.decode("utf8", "surrogateescape")


class Tree:
    """The files of a commit, or of a worktree as they are."""

    def __init__(self, root, name, as_it_is=True):
        self.folder = os.path.abspath(name) if os.path.isdir(name) and os.path.exists(os.path.join(name, ".git")) else None
        self.root, self.known = root, {}
        self.commit = text(git(self.folder or root, "rev-parse", "--verify", "HEAD^{commit}" if self.folder else name + "^{commit}")).strip()
        self.is_changed = bool(self.folder and git(self.folder, "status", "--porcelain").strip())
        self.modes, self.blobs = {}, {}
        for entry in text(git(root, "ls-tree", "-r", "-z", self.commit)).split("\0"):
            if entry:
                facts, path = entry.split("\t", 1)
                mode, kind, blob = facts.split()
                if kind == "blob" and mode != "120000" and not path.startswith(SKIPPED):
                    self.modes[path], self.blobs[path] = mode, blob
        self.reads_files = self.is_changed and as_it_is
        self.paths = list(self.blobs)
        if self.reads_files:
            listed = text(git(self.folder, "ls-files", "-z", "--cached", "--others", "--exclude-standard")).split("\0")
            self.paths = [p for p in dict.fromkeys(listed) if p and not p.startswith(SKIPPED) and os.path.isfile(os.path.join(self.folder, p)) and not os.path.islink(os.path.join(self.folder, p))]

    def read(self, paths):
        """Reads these files at once; afterwards `self[path]` has them."""
        paths = [p for p in paths if p not in self.known]
        if self.reads_files:
            for p in paths:
                with open(os.path.join(self.folder, p), "rb") as f:
                    self.known[p] = text(f.read())
            return
        out = git(self.root, "cat-file", "--batch", given="".join(self.blobs[p] + "\n" for p in paths).encode())
        at = 0
        for p in paths:
            end = out.index(b"\n", at)
            size = int(out[at:end].split()[2])
            self.known[p] = text(out[end + 1:end + 1 + size])
            at = end + size + 2

    def __getitem__(self, path):
        self.read([path])
        return self.known[path]


Case = collections.namedtuple("Case", "words expected program is_point")


def plain(words):
    return " ".join(re.findall(r"\w+|[^\w\s]", words.lower()))


def rows(tree):
    """The rows of the case tables, with the programs which the case files and the folders of programs have for them."""
    tables = [p for p in tree.paths if TABLES.match(p)]
    cases = [p for p in tree.paths if CASES.match(p)]
    named = [(p, PROGRAM.match(p)) for p in tree.paths if "/tests/" in p]
    files = [(p, m) for p, m in named if m]
    tree.read(tables + cases + [p for p, _ in files])
    programs = collections.defaultdict(list)
    for p in cases:
        for case in re.split(r"(?m)^=== ", tree[p])[1:]:
            head, _, body = case.partition("\n")
            m = re.match(r"([A-Za-z]{2,6})-(\d+)", head)
            if m:
                programs[f"{m[1].upper()}-{m[2]}"].append(body.strip())
    for p, m in files:
        # Its own name is in the program, and is no difference.
        programs[f"{m[1].upper()}-{m[2]}"].append(re.sub(rf"(?i){m[1]}[-_]?{m[2]}", "<itself>", tree[p]).strip())
    found, twice = {}, []
    for p in tables:
        for m in ROW.finditer(tree[p]):
            if m.start() and tree[p][m.start() - 1] != "\n":
                continue
            row = f"{m[1]}-{m[2]}"
            if row in found:
                twice.append(row)
            found.setdefault(row, Case(m[3], m[4], "\n===\n".join(sorted(programs[row])), False))
    return found, twice, set(programs)


def points(tree):
    """The codes of unspecified points: the name, and what is not specified."""
    files = [p for p in tree.paths if POINTS.match(p)]
    tree.read(files)
    found = {}
    for p in files:
        for part in re.split(r"(?m)^(?=\[U[A-Z]{2}\d{3}\])", tree[p])[1:]:
            name, what = (re.search(rf'(?m)^{key}\s*=\s*"(.*)"', part) for key in ("name", "what"))
            found[part[1:7]] = Case(what[1] if what else "", name[1] if name else "", "", True)
    return found


def alike(a, b):
    """How near two cases are, 0 to 1, and why: 1 is the same case for sure, WORDS that only what is expected is told otherwise."""
    if a.is_point or b.is_point:
        same = a.expected == b.expected
        near = difflib.SequenceMatcher(None, plain(a.words).split(), plain(b.words).split(), autojunk=False).ratio()
        return (1.0, "the same name") if same else (min(near, SAME - 0.01), f"another name, {near:.0%} of the words")
    if plain(a.words) == plain(b.words) and plain(a.expected) == plain(b.expected):
        return 1.0, "the same words"
    if a.program and a.program == b.program:
        return 1.0, "the same program"
    x, y = re.findall(r"\w+|[^\w\s]", a.words), re.findall(r"\w+|[^\w\s]", b.words)
    if [w.lower() for w in x] == [w.lower() for w in y]:
        # "The same with UTF-8" says what it is only together with the row before it.
        if re.match(r"(?i)the same|as |also ", a.words) and difflib.SequenceMatcher(None, plain(a.expected).split(), plain(b.expected).split(), autojunk=False).ratio() < OTHER:
            return SAME - 0.01, "the same words, which lean on the row before, and another result"
        return WORDS, "the same words, another result"
    match = difflib.SequenceMatcher(None, [w.lower() for w in x], [w.lower() for w in y], autojunk=False)
    near = match.ratio()
    # One value in the place of another is another case, however long the rest is: "MVS" and "OSVS", 2.1 and 3.0.
    told = [w for kind, i, j, k, l in match.get_opcodes() if kind != "equal" for w in x[i:j] + y[k:l]]
    if near >= SAME and any(any(c.isdigit() for c in w) or len(w) > 1 and w.isupper() for w in told):
        return SAME - 0.01, f"{near:.0%} of the words, but other values: {' '.join(told)[:60]}"
    return min(near, WORDS - 0.01), f"{near:.0%} of the words"


class Plan:
    def __init__(self, base, incoming, parted, main, same=(), other=()):
        self.new, self.kept, self.doubts, self.hand, self.notes, self.moved = {}, [], [], [], [], {}
        self.why, self.twice = {}, []
        used = set()
        for kind, read in (("row", rows), ("point", lambda t: (points(t), [], set()))):
            (b, _, taken), (i, twice, more), (p, _, _) = read(base), read(incoming), read(parted)
            self.twice += twice
            published = read(main)[0] if kind == "point" else {}
            added = {k: c for k, c in i.items() if k not in p}
            # A row of the base by what it says, to find a case which has another id there.
            by_words, by_program = collections.defaultdict(list), collections.defaultdict(list)
            for k, c in b.items():
                by_words[prefix(k), plain(c.words), plain(c.expected)].append(k)
                if c.program:
                    by_program[prefix(k), c.program].append(k)
            clash = []
            for k, c in sorted(added.items(), key=lambda e: number(e[0])):
                there = b.get(k)
                if there is None and k not in other:
                    known = [] if kind == "point" else self.elsewhere(k, c, by_words, by_program, i, p)
                elif there is not None:
                    near, why = alike(c, there)
                    if k in same or near >= SAME and k not in other:
                        if near < 1.0:
                            self.kept.append((k, "named with --same" if k in same else why, c.words, there.words, near == WORDS))
                        continue
                    if near > OTHER and k not in other:
                        self.doubts.append((k, why, c.words, there.words))
                        continue
                    known = [] if kind == "point" else self.elsewhere(k, c, by_words, by_program, i, p)
                else:
                    known = []
                if known:
                    self.new[k], self.why[k] = known[0], "is this row in the base"
                    used.add(known[0])
                elif there is not None:
                    if k in published and published[k].expected == c.expected:
                        self.hand.append(f"{k}: users have this code of the incoming tree, main has it for {c.expected}; the base gives it to {there.expected}, which has to change")
                    else:
                        clash.append((k, c, there))
            # An id from before the trees parted, to which one of them has given another case since.
            for k in sorted(p.keys() & i.keys() & b.keys()):
                if b[k][:2] == i[k][:2]:
                    continue
                if alike(b[k], i[k])[0] <= OTHER or kind == "point" and b[k].expected != i[k].expected:
                    if alike(p[k], i[k])[0] >= SAME:
                        self.moved[k] = f"the base has given it to another case since: `{b[k].words[:70]}`"
                    elif alike(p[k], b[k])[0] >= SAME:
                        # A row which is told anew is most often the same case; the name of a point is not told anew.
                        (self.hand if kind == "point" else self.notes).append(f"{k}: the incoming tree says another case, or the same in other words: `{i[k].words[:70]}`; in the base `{b[k].words[:70]}`")
            highest = collections.Counter()
            for k in [*b, *i, *published, *taken, *more]:
                highest[prefix(k)] = max(highest[prefix(k)], number(k)[1])
            for k, c, there in clash:
                highest[prefix(k)] += 1
                digits = len(k) - len(prefix(k))
                self.new[k] = prefix(k) + str(highest[prefix(k)]).zfill(digits)
                self.why[k] = f"`{c.words[:70]}`; in the base `{there.words[:70]}`"
            ends = collections.Counter(self.new.get(k, k) for k in i)
            self.hand += [f"{k}: two rows of the incoming tree would have it" for k, n in ends.items() if n > 1]

    def elsewhere(self, k, c, by_words, by_program, incoming, parted):
        """The id which the base has for this very row, if it is one and no other row of the incoming tree has it for the same."""
        found = by_words[prefix(k), plain(c.words), plain(c.expected)] or (by_program[prefix(k), c.program] if c.program else [])
        if len(found) != 1 or found[0] == k or found[0] in parted or found[0] in self.new.values():
            return []
        there = incoming.get(found[0])
        return [] if there is not None and alike(there, c)[0] >= 1.0 else found


def prefix(name):
    return re.match(r"[A-Z]+-?", name)[0]


def number(name):
    return prefix(name), int(name[len(prefix(name)):])


def is_name_of_programs(base):
    """The prefixes whose rows have programs with the id as their name, without the hyphen: DFL261."""
    n = collections.Counter(m[1].upper() for m in map(PROGRAM.match, base.paths) if m)
    return {p for p, count in n.items() if count >= 5}


class Writer:
    """Puts the new ids into a text."""

    def __init__(self, new, bare):
        self.new, self.count = new, collections.Counter()
        letters = sorted({prefix(k) for k in new}, key=len, reverse=True)
        heads = []
        for p in letters:
            word = p.rstrip("-")
            heads += [rf"{word}{'-' if p.endswith('-') else ''}"]
            if p.endswith("-") and word in bare:
                heads += [rf"{word}_?"]
        either = "|".join(heads)
        self.pattern = re.compile(rf"(?<![A-Za-z0-9])(?P<head>{either})(?P<n>\d{{2,4}})(?!\d)(?P<more>(?:`?(?:{RANGE}|{LIST})`?(?:(?:{either}))?\d{{2,4}}(?![A-Za-z0-9%]|\.\d))*)", re.I) if new else None
        self.part = re.compile(rf"(?P<sep>`?(?:{RANGE}|{LIST})`?)(?P<head>{either})?(?P<n>\d{{2,4}})", re.I) if new else None

    def to(self, head, n):
        word = re.match(r"[A-Za-z]+", head)[0].upper()
        for key in (f"{word}-{n}", f"{word}{n}"):
            if key in self.new:
                return key, self.new[key][len(prefix(key)):]
        return None, n

    def of(self, head, n):
        key, to = self.to(head, n)
        if key:
            self.count[key] += 1
        return to

    def one(self, m):
        head, last = m["head"], m["n"]
        out = [head, self.of(head, last)]
        for p in self.part.finditer(m["more"]):
            its, n = p["head"] or head, p["n"]
            all_ids = [str(k).zfill(len(last)) for k in range(int(last), int(n) + 1)] if re.fullmatch(rf"`?(?:{RANGE})`?", p["sep"]) else []
            to = sorted(int(self.to(its, k)[1]) for k in all_ids)
            if to and to != list(range(int(self.to(its, last)[1]), int(self.to(its, n)[1]) + 1)):
                # No range any more: the runs which are left of it.
                [self.of(its, k) for k in all_ids[1:]]
                runs = []
                for k in to:
                    if runs and runs[-1][1] == k - 1:
                        runs[-1][1] = k
                    else:
                        runs.append([k, k])
                between, comma = p["sep"], "、" if re.search(r"[^\x00-\x7f–—]", p["sep"]) else ", "
                # In `X-380` to `X-389` the marks of the code are a part of what is between.
                comma = f"`{comma}`" if between.count("`") == 2 else comma
                name = lambda k: str(k).zfill(len(last))
                told = [name(a) if a == b else f"{name(a)}{between if b > a + 1 else comma}{p['head'] or ''}{name(b)}" for a, b in runs]
                out[-1] = (comma + (p["head"] or "")).join(told)
            else:
                out += [p["sep"], p["head"] or "", self.of(its, n)]
            last = n
        return "".join(out)

    def write(self, given, old=()):
        """`given` with the new ids, apart from the lines in `old`."""
        if not self.pattern or not self.pattern.search(given):
            return given
        lines = given.split("\n")
        for n, line in enumerate(lines):
            if line not in old:
                lines[n] = self.pattern.sub(self.one, line)
        return "\n".join(lines)


def three_ways_id(source, dialect):
    """The hash by which `three_ways.rs` knows a program which is a file."""
    return hashlib.sha256(f"{dialect}\n{source}".encode("utf8", "surrogateescape")).hexdigest()[:8]


def changes(plan, base, incoming, parted):
    """path → (new path, new text) of what the incoming tree has to change."""
    writer, hand, found = Writer(plan.new, is_name_of_programs(base)), plan.hand, {}
    if plan.moved:
        incoming.read(incoming.paths)
        moved = re.compile(r"(?<![A-Za-z0-9])(" + "|".join(plan.moved) + r")(?!\d)")
        for path in incoming.paths:
            old = None
            for n, line in enumerate(incoming[path].split("\n") if moved.search(incoming[path]) else ()):
                if old is None:
                    old = set(parted[path].split("\n")) if path in parted.blobs else set()
                for k in set(moved.findall(line)) if line not in old else ():
                    (hand if "-" not in k else plan.notes).append(f"{path}:{n + 1}: {k}: {plan.moved[k]}")
    if not plan.new:
        return found, writer
    incoming.read(incoming.paths)
    likely = [p for p in incoming.paths if writer.pattern.search(incoming[p]) or writer.pattern.search(p)]
    parted.read([p for p in likely if p in parted.blobs])
    hashes = {}
    for path in likely:
        old = set(parted[path].split("\n")) if path in parted.blobs else ()
        to = path if path in parted.blobs else writer.write(path)
        if to != path and to in incoming.blobs and to not in likely:
            hand.append(f"{path}: {to} is there already")
        new = writer.write(incoming[path], old)
        if (to, new) != (path, incoming[path]):
            found[path] = (to, new)
            if path.endswith(".cbl"):
                dialect = (incoming[path[:-4] + ".args"].split() or ["", "IBM"])[-1] if path[:-4] + ".args" in incoming.paths else "IBM"
                hashes[f"{path}#{three_ways_id(incoming[path], dialect)}"] = f"{to}#{three_ways_id(new, dialect)}"
            elif path.endswith(".rs") and any(a != b and not a.lstrip().startswith("//") for a, b in zip(incoming[path].split("\n"), new.split("\n"))):
                hashes[path] = None
    for path in incoming.paths:
        if "/three_ways/" not in path or not path.endswith(".tsv"):
            continue
        new = given = incoming[path]
        for a, b in hashes.items():
            if b is None:
                if a + "::" in given:
                    hand.append(f"{path}: programs of {a} are listed by their hash, and it has new ids: look at three_ways")
            else:
                new = new.replace(a, b)
        # The path alone was changed above, or not at all: the line of the hash is taken from the text as it was.
        if new != given:
            found[path] = (path, writer.write(new, set(parted[path].split("\n")) if path in parted.blobs else ()))
    if any(not k.count("-") for k in plan.new) and any("options_dump" in p for p in incoming.paths):
        hand.append("crates/cobaltite-rules/tests/options_dump: its hashes can have the text of a code: run its test")
    return found, writer


def commit(root, incoming, found, message):
    """A commit on top of the incoming one with these files."""
    with tempfile.TemporaryDirectory() as folder:
        env = dict(os.environ, GIT_INDEX_FILE=os.path.join(folder, "index"))
        git(root, "read-tree", incoming.commit, env=env)
        gone = [f"0 {'0' * 40}\t{path}\0" for path, (to, _) in found.items() if to != path]
        there = []
        for path, (to, new) in found.items():
            blob = text(git(root, "hash-object", "-w", "--stdin", given=new.encode("utf8", "surrogateescape"))).strip()
            there.append(f"{incoming.modes[path]} {blob}\t{to}\0")
        git(root, "update-index", "-z", "--index-info", given="".join(gone + there).encode("utf8", "surrogateescape"), env=env)
        tree = text(git(root, "write-tree", env=env)).strip()
    return text(git(root, "commit-tree", tree, "-p", incoming.commit, given=message.encode())).strip()


def main(args):
    do, asked, names = False, {"--same": set(), "--other": set()}, []
    args = iter(args)
    for a in args:
        if a == "--do":
            do = True
        elif a in asked:
            asked[a].update(filter(None, next(args, "").split(",")))
        elif a.startswith("-"):
            raise Wrong(__doc__)
        else:
            names.append(a)
    if len(names) != 2:
        raise Wrong(__doc__)
    root = text(git(names[0] if os.path.isdir(names[0]) else os.path.dirname(os.path.abspath(__file__)), "rev-parse", "--show-toplevel")).strip()
    base, incoming = Tree(root, names[0]), Tree(root, names[1], not do)
    if do and incoming.is_changed:
        raise Wrong(f"{names[1]} has changes which are not committed: --do works on commits")
    parted = Tree(root, text(git(root, "merge-base", base.commit, incoming.commit)).strip())
    plan = Plan(base, incoming, parted, Tree(root, "main"), asked["--same"], asked["--other"])
    twice = plan.twice
    found, writer = changes(plan, base, incoming, parted)
    print(f"base {base.commit[:9]}, incoming {incoming.commit[:9]}{' with its uncommitted changes' if incoming.reads_files else ''}, parted at {parted.commit[:9]}")
    only = [k for k, _, _, _, is_equal in plan.kept if is_equal]
    if only:
        print(f"SAME, but what is expected is told otherwise: {' '.join(only)}")
    for k, why, a, b, is_equal in plan.kept:
        if not is_equal:
            print(f"SAME {k}, {why}\n     incoming: {a[:150]}\n     base:     {b[:150]}")
    for k, to in plan.new.items():
        print(f"NEW  {k} -> {to} ({writer.count[k]} places) {plan.why[k]}")
    for k, why, a, b in plan.doubts:
        print(f"DOUBT {k}, {why}: --same or --other\n     incoming: {a[:150]}\n     base:     {b[:150]}")
    for h in plan.notes:
        print("NOTE", h)
    for h in dict.fromkeys(plan.hand):
        print("HAND", h)
    for k in dict.fromkeys(twice):
        print(f"HAND {k}: two rows of the incoming tree have it")
    print(f"{len(plan.kept)} the same in other words, {len(plan.new)} with a new id in {len(found)} files, {len(plan.doubts)} doubts, {len(set(plan.hand)) + len(set(twice))} by hand")
    if do and plan.doubts:
        print("nothing was written: answer the doubts first")
    elif do and found:
        ids = ", ".join(f"{a} is {b}" for a, b in plan.new.items())
        print(commit(root, incoming, found, f"Ids which the batch has for other cases get numbers of their own\n\n{ids}\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>\n"))
    elif do:
        print(f"nothing to change: merge {incoming.commit}")
    return 1 if plan.doubts or plan.hand or twice else 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except Wrong as why:
        print(why, file=sys.stderr)
        sys.exit(2)
