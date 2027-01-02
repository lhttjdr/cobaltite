#!/usr/bin/env python3
"""ways.py [<commit>] [--rows <id>,…] [--notes]   rows of design/cases which say `yes` for a way that none of their tests goes
ways.py --confirm [<base>]    for each `yes` of the rows which the branch changes since <base> (main): row, way, test, what the source
                              tells. A person reads each: is the program of the test the one of the row, in this way?

A row says `yes` for run, compiled, java, check or graph when a named test runs it that way (design/README.md). Over all tables
of the files as they are now, or of a commit; precheck.py asks only for the rows which a change adds. Told in two kinds:

error  no named test goes the way: the program of the row says `no` for it in its *_cases.txt, or no function which the test
       uses, in its own file or in a module, starts that command
note   (--notes) what cannot be read off the source; and a test or program of a row which goes fewer ways than the row says, where
       another one of the row goes them: the part of the row which only it has is not tested there

Not seen: whether the program is the one which the row describes, and what the test compares.
"""
import importlib.util
import os
import re
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("tests_for", os.path.join(os.path.dirname(os.path.abspath(__file__)), "tests-for.py"))
tests_for = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tests_for)

WAYS = ("run", "compiled", "java", "check", "graph")
# The commands of a way, as they stand in the arguments which a test gives, or at the beginning of a command line.
COMMANDS = {"run": r"run|test", "compiled": r"compile|compiled|--compiled", "java": r"java|--java", "check": r'check|lint|format(?=")', "graph": r"analyze|graph|sql|index"}
STARTS = {way: re.compile(rf'"(?:\$ )?(?:cobaltite )?(?:{words})["\s,]') for way, words in COMMANDS.items()}
# A test in one of these crates calls the way itself.
OF_CRATE = {"cobaltite-interp": {"run"}, "cobaltite-llvm": {"compiled"}, "cobaltite-native": {"compiled"}, "cobaltite-java": {"java"},
            "cobaltite-lint": {"check"}, "cobaltite-graph": {"graph"}}
# The library of a way, called by a test of another crate.
CALLS = {"run": re.compile(r"\bInterpreter\b|\bcobaltite_interp::"), "java": re.compile(r"\bcobaltite_java::")}
# Tests of code which all ways have before them, so that one way is enough (design/README.md, `yes`).
SHARED = {
    "apps/cobaltite-cli/tests/source_cases.rs::source_cases": "COPY and REPLACE are done before any way reads the program",
}
SHARED_FILES = {"apps/cobaltite-cli/tests/user_rules.rs": "a rule file is read before any way"}
# What a program of a *_cases.txt says of a way which its test does not go.
NOT_GONE = {"no", "n/a", "read"}
FACT = re.compile(r"\b(run|compiled|java|check|graph) (\S+)")
NOT_YET = "--- not yet "


def case_parts(block):
    """(facts line, marks, not_yet, seen, body) of a block of a *_cases.txt (design/precheck.md, "The gate").

    `facts`: the first of the leading `--- ` lines (those directly behind the title `=== <id> ...`, before the first
    line which does not start with `--- `) which matches FACT and is not a `--- not yet ...` line and not a
    `--- ways ...` line, or None. It reads `--- status ...`, `--- run ...` and `--- dialect ...` (all 203 blocks of
    `plain_write_cases.txt`); it reads nothing from `--- not yet (run) ...` nor from `--- ways run compile`.
    `marks`: {way: mark} of the facts line, `run` `yes` where the line does not name it, and `compiled no` as
    `refused` where `java refused` (as the files of the library routines call it); {} without a facts line.
    `not_yet`: [(way or None, words)] of each `--- not yet <words>` or `--- not yet (<way>[ 255]) <words>` line.
    `seen`: the lines under `--- seen`. `body`: the other lines, without the title, the facts line, every not-yet line
    and the `--- seen` and `--- today` sections, stripped."""
    lines = block.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    facts_line, facts_at, marks, not_yet, seen, body = None, None, {}, [], [], []
    for n, line in enumerate(lines[1:], 1):
        if not line.startswith("--- "):
            break
        if line.startswith((NOT_YET, "--- ways ")):
            continue
        if found := dict(FACT.findall(line)):
            # What is refused in every way is refused by `compile` too, which the files of the library routines call `no`.
            if found.get("java") == "refused" and found.get("compiled") == "no":
                found["compiled"] = "refused"
            # Where the programs of a file do not name `run`, all of them go it.
            facts_line, facts_at, marks = line, n, {"run": "yes", **found}
            break
    part = None
    for n, line in enumerate(lines[1:], 1):
        if n == facts_at:
            continue
        if line.startswith(NOT_YET):
            rest = line[len(NOT_YET):]
            if rest.startswith("(") and ") " in rest:
                way, words = rest[1:].split(") ", 1)
                way = way.replace(" 255", "")
            else:
                way, words = None, rest
            not_yet.append((way, words))
            continue
        if line.startswith("--- "):
            name = line[4:].split(" ", 1)[0]
            if name in ("seen", "today"):
                part = name
                continue
            part = "other"
            body.append(line)
            continue
        if part == "seen":
            seen.append(line)
        elif part != "today":
            body.append(line)
    return {"facts": facts_line, "marks": marks, "not_yet": not_yet, "seen": "\n".join(seen).strip(), "body": "\n".join(body).strip()}


def ways_of_case(program):
    """Way -> what the program says of it, in the first lines behind its title."""
    return case_parts(program)["marks"]


class Ways:
    def __init__(self, tree):
        self.tree, self.known, self.programs, self.mixed = tree, {}, {}, set()

    def closure(self, path, name):
        """Crate -> the items of a test and what they use, for each binary which has the file: Java includes some files of the interpreter."""
        out = {}
        for root, files in self.tree.binaries().items() if "/tests/" in path else [(path, [path])] if path in self.tree.files else []:
            if path not in files:
                continue
            by_name, seen, todo = {}, {}, []
            for f in files:
                for i in self.tree.rust_of(f).items:
                    by_name.setdefault(i.name, []).append(i)
                    if f == path and i.name == name and i.is_test:
                        todo.append(i)
            while todo:
                i = todo.pop()
                if id(i) not in seen:
                    seen[id(i)] = i
                    todo += [u for n in i.uses for u in by_name.get(n, ()) if not u.is_test]
            if seen:
                out.setdefault(tests_for.package(root), []).extend(seen.values())
        return out

    def seen(self, path, name):
        """What the source of a test tells: (way -> True, False or None where it is not known, the *_cases.txt which it reads)."""
        if (path, name) not in self.known:
            self.known[path, name] = self.look_at(path, name)
        return self.known[path, name]

    def look_at(self, path, name):
        closure = self.closure(path, name) if path.endswith(".rs") else None
        # The unit tests of the command call its parts by names which tell no way.
        if not closure or "/src/" in path and tests_for.package(path) == "cobaltite-cli":
            return dict.fromkeys(WAYS), []
        if not closure.keys() <= OF_CRATE.keys() | {"cobaltite-cli"} or f"{path}::{name}" in SHARED or path in SHARED_FILES:
            return dict.fromkeys(WAYS, True), []  # the code before the ways part
        texts = {crate: "\n".join(i.text for i in items) for crate, items in closure.items()}
        out = {way: any(STARTS[way].search(text) or way in OF_CRATE.get(crate, ()) or way in CALLS and CALLS[way].search(text) for crate, text in texts.items())
               for way in WAYS}
        whole = "\n".join(texts.values())
        if not any(out.values()):
            return dict.fromkeys(WAYS), []  # the command is in a page or a file, or the test calls a part of the program itself
        folder = path.split("/tests/")[0] + "/tests/"
        return out, sorted({f"{folder}{f}.txt" for f in re.findall(r"\b(\w+_cases)(?:\.txt\b|\")", whole)} & self.tree.files)

    def cases(self, file, row):
        """The ways of the programs of a row in a *_cases.txt."""
        if file not in self.programs:
            self.programs[file] = {i.lower(): ways_of_case(p) for i, p in tests_for.blocks(self.tree.read(file)).items() if i}
        return [w for i, w in self.programs[file].items() if re.fullmatch(re.escape(row.lower()) + r"([a-z]+|-.*)?", i)]

    def gone(self, test, row):
        """Way -> True, False or None (not known) for a test as the table names it."""
        path, _, name = re.sub(r" \((ignored|windows)\)$", "", test).partition("::")
        out, files = self.seen(path, name.split("[")[0])
        out = dict(out)
        programs = [p for f in files for p in self.cases(f, row)]
        for way in WAYS:
            told = [p[way] for p in programs if way in p]
            if told:
                out[way] = any(t not in NOT_GONE for t in told)
                if out[way] and any(t in NOT_GONE for t in told):
                    self.mixed.add((row, way))
        return out

    def row(self, header, cells):
        """What is wrong with a row, and what is only to be looked at: two texts, empty where there is nothing."""
        row = dict(zip(header, cells))
        tests = [t for t in re.split(r"; (?![^\[\]]*\])", row.get("test", "")) if t]
        yes = [w for w in WAYS if row.get(w) == "yes"]
        if not tests or not yes:
            return "", ""
        gone = {t: self.gone(t, row["id"]) for t in tests}
        short = {t: re.sub(r" \(\w+\)$", "", t).split("::", 1)[-1] for t in tests}
        left = [w for w in yes if not any(g[w] for g in gone.values())]
        wrong = [w for w in left if all(g[w] is False for g in gone.values())]
        unknown = [w for w in left if w not in wrong]
        # What is refused is mostly refused in the code before the ways part, but the test does not tell.
        if row.get("state") == "refused" and any(not t.startswith("apps/cobaltite-cli/") for t in tests):
            wrong, unknown = [], left
        names, notes = " and ".join(short.values()), []
        if unknown:
            notes.append(f"`yes` for {', '.join(unknown)}: {names} does not tell whether it goes it")
        for t, g in gone.items():
            fewer, own = [w for w in yes if g[w] is False and w not in left], [w for w in yes if g[w]]
            # A test which only runs the program, beside one which goes every way, has something of its own. Tests which share the ways out
            # are no doubt, and an example of the guide has its command there.
            if fewer and [w for w in own if w not in ("check", "graph")] == ["run"] and "guide" not in t and any(all(o[w] for w in fewer + own) for o in gone.values()):
                notes.append(f"{short[t]} goes only {', '.join(own)}: is what the row has from it tested for {', '.join(fewer)}?")
        for way in yes:
            if (row["id"], way) in self.mixed:
                notes.append(f"some of its programs say `no` for {way}")
        return wrong and f"`yes` for {', '.join(wrong)}, but {names} does not go it: name a test or write a program which does, or write `read`", "; ".join(notes)


def look(tree, rows):
    """(errors, notes) for rows (table, header, cells)."""
    ways, errors, notes = Ways(tree), [], []
    for table, header, cells in rows:
        for out, text in zip((errors, notes), ways.row(header, cells)):
            if text:
                out.append(f"{table.rsplit('/', 1)[-1]} {cells[0]}: {text}")
    return errors, notes


def confirmed(tree, rows):
    """For each `yes` of the rows: (id, way, test, what the source tells of it), for the author to confirm that this program goes this way."""
    ways = Ways(tree)
    for _, header, cells in rows:
        row = dict(zip(header, cells))
        gone = {t: ways.gone(t, row["id"]) for t in re.split(r"; (?![^\[\]]*\])", row.get("test", "")) if t}
        for way in (w for w in WAYS if row.get(w) == "yes"):
            found = [(t, "goes it") for t, g in gone.items() if g[way]] or [(t, "not told by the source") for t, g in gone.items() if g[way] is None]
            for test, told in found or [("-", "NO TEST GOES IT")]:
                yield row["id"], way, test, told


def all_rows(tree):
    for path in sorted(f for f in tree.files if re.fullmatch(r"design/cases/.*\.tsv", f)):
        header, *lines = [line.split("\t") for line in tree.read(path).replace("\r", "").splitlines()] or [[]]
        for cells in lines:
            yield path, header, cells


def main(args):
    if "-h" in args or "--help" in args:
        sys.exit(__doc__)
    if "--confirm" in args:
        os.chdir(tests_for.git("rev-parse", "--show-toplevel").strip())
        import precheck
        change = precheck.Change(*([a for a in args if a != "--confirm"] or ["main"]), precheck.with_uncommitted())
        for line in confirmed(tests_for.Tree(change.head), precheck.rows_changed(change)):
            print(*line, sep="\t")
        return
    ids = args.pop(args.index("--rows") + 1).split(",") if "--rows" in args else None
    commits = [a for a in args if not a.startswith("--")]
    os.chdir(tests_for.git("rev-parse", "--show-toplevel").strip())
    tree = tests_for.Tree(*commits)
    errors, notes = look(tree, (r for r in all_rows(tree) if not ids or r[2][0] in ids))
    print(*errors, *(f"note: {n}" for n in notes if "--notes" in args), sep="\n")
    print(f"{len(errors)} errors, {len(notes)} notes")
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main(sys.argv[1:])
