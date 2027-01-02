"""python3 install_test.py: install.sh and uninstall.sh in a home folder of their own, with a systemctl and a mise which only pretend."""
import os
import shutil
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Whether a unit runs stands in a file of its name.
SYSTEMCTL = r"""#!/bin/sh
[ ! -e "$FAKE/no-bus" ] || { echo "Failed to connect to user scope bus via local transport" >&2; exit 1; }
shift
echo "$*" >> "$FAKE/asked"
case $1 in
  start|restart) echo on > "$FAKE/run.$2"
    suffix=${2#pm}; suffix=${suffix%-server}; pm=$HOME/.cobaltite$suffix/pm
    case $2 in pm*-server) if grep -q new "$pm/bin/pm-server" && ! grep -aqs "made by new" "$pm/pm.db"; then mv "$pm/pm.db" "$pm/pm-steps.db"; "$FAKE/bin/fill" "$pm/pm.db" "made by new" $(cat "$FAKE/filled" 2>/dev/null || echo 3); fi ;; esac
    # An old program refuses the database of a new one.
    case $2 in pm*-server) if ! grep -q new "$pm/bin/pm-server" && grep -aqs "made by new" "$pm/pm.db"; then echo off > "$FAKE/run.$2"; fi ;; esac
    if [ -e "$FAKE/kill" ] && [ "$1" = start ]; then how=$(cat "$FAKE/kill"); rm "$FAKE/kill"; kill $how $PPID; fi
    if [ -e "$FAKE/fills" ]; then mv "$FAKE/fills" "$FAKE/full"; fi ;;
  stop) echo off > "$FAKE/run.$2" ;;
  enable) shift 2; for u; do echo on > "$FAKE/run.$u"; done ;;
  disable) [ -e "$FAKE/stays" ] || echo off > "$FAKE/run.$3" ;;
  show) if grep -qs on "$FAKE/run.$5"; then echo active; else echo inactive; fi ;;
esac
"""
# A disk which is full as soon as `full` is there: only what is renamed or taken away goes on.
FULL = """#!/bin/sh
[ ! -e "$FAKE/full" ] || { echo "$(basename "$0"): No space left on device" >&2; exit 1; }
exec /bin/$(basename "$0") "$@"
"""
MISE = r"""#!/bin/sh
mkdir -p "$CARGO_TARGET_DIR/release"
# pm says whether the server answers.
echo '[ "$1" = --version ] || [ $# = 0 ] || grep -qs on "$FAKE/run.pm$PM_SUFFIX-server"' > "$FAKE/asks"
for p in pm pm-server; do printf '#!/bin/sh\necho %s 1\n%s\n%s\n' $p "$(cat "$FAKE/more" 2>/dev/null)" "$([ $p = pm-server ] || cat "$FAKE/asks")" > "$CARGO_TARGET_DIR/release/$p"; chmod +x "$CARGO_TARGET_DIR/release/$p"; done
"""
# <database> <whose> <issues>
FILL = f"""#!{sys.executable}
import sqlite3, sys
database = sqlite3.connect(sys.argv[1])
database.executescript("CREATE TABLE item (id TEXT, title TEXT); CREATE TABLE setting (name TEXT, version INTEGER, text TEXT); CREATE TABLE change (at INTEGER, user TEXT)")
rows = [f"T{{n:04}}" for n in range(int(sys.argv[3]))] + ["T0001-1", "T0001.2", "B001"]
database.executemany("INSERT INTO item VALUES (?, ?)", [(i, sys.argv[2]) for i in rows])
database.commit()
"""
MEASURES = 'echo "$$ measures $1" >> "$(dirname "$0")/ran"; sleep 60\n'
TELLS = '# It only tells\necho "$$ tells" >> "$(dirname "$0")/ran"; sleep 60\n'


class Ways(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name)
        self.pool = self.top / ".cobaltite"
        (self.top / "bin").mkdir()
        (self.pool / "pm").mkdir(parents=True)
        for name, text in (("systemctl", SYSTEMCTL), ("mise", MISE), ("fill", FILL), ("cp", FULL), ("mkdir", FULL), ("touch", FULL), ("install", FULL.replace("/bin/", "/usr/bin/"))):
            (self.top / "bin" / name).write_text(text)
            (self.top / "bin" / name).chmod(0o755)
        self.watch, self.before = self.pool / "pool-watch.sh", self.pool / "pool-watch.sh.before-pm"
        self.watch.write_text(MEASURES)
        self.env = {**os.environ, "HOME": str(self.top), "FAKE": str(self.top), "PATH": f"{self.top / 'bin'}:{os.environ['PATH']}"}
        for name in ("XDG_CONFIG_HOME", "CARGO_TARGET_DIR", "PM_SUFFIX", "PM_PORT"):
            self.env.pop(name, None)
        self.addCleanup(self.end_all)

    def ran(self, count=0):
        """What each pool-watch.sh wrote when it began: its process and which one it is."""
        until = time.time() + 10
        while True:
            path = self.pool / "ran"
            lines = [line.split(maxsplit=1) for line in path.read_text().splitlines()] if path.exists() else []
            if len(lines) >= count or time.time() > until:
                return [(int(pid), words) for pid, words in lines]
            time.sleep(0.05)

    def end_all(self):
        for pid, _ in self.ran():
            try:
                os.killpg(os.getpgid(pid), signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass

    def alive(self, pid):
        try:
            return Path(f"/proc/{pid}/stat").read_text().split(") ")[1][0] != "Z"
        except OSError:
            return False

    def script(self, name, *words):
        done = subprocess.run([HERE / name, *words], env=self.env, capture_output=True, text=True, timeout=60)
        return done.returncode, done.stdout + done.stderr

    def running(self):
        return sorted(p.name.removeprefix("run.") for p in self.top.glob("run.*") if p.read_text() == "on\n")

    def in_use(self):
        """Installed and begun as DESIGN.md says; gives the process of the pool-watch.sh which only tells."""
        code, said = self.script("install.sh")
        self.assertEqual(code, 0, said)
        self.assertEqual(self.running(), [], "it starts nothing")
        self.watch.write_text(TELLS)
        subprocess.Popen(["bash", str(self.watch), "45"], start_new_session=True)
        subprocess.run([self.top / "bin/systemctl", "--user", "enable", "--now", "pm-server", "pm-pool-report"], env=self.env, check=True)
        self.assertEqual(self.running(), ["pm-pool-report", "pm-server"])
        return self.ran(1)[0][0]

    def test_there_and_back(self):
        tells = self.in_use()
        self.assertEqual(subprocess.run([self.pool / "pm/bin/pm"], capture_output=True, text=True).stdout, "pm 1\n")
        units = self.top / ".config/systemd/user"
        self.assertEqual(sorted(p.name for p in units.iterdir()), ["pm-pool-report.service", "pm-server.service"])
        self.assertEqual(self.before.read_text(), MEASURES)
        self.fill(self.pool / "pm/pm.db", "old")
        # Installed again, the one for the way back is still the one which measures.
        self.assertEqual(self.script("install.sh")[0], 0)
        self.assertEqual(self.before.read_text(), MEASURES)
        kept = self.pool / "pm/machines.db"
        kept.write_text("x")
        code, said = self.script("uninstall.sh")
        self.assertEqual(code, 0, said)
        self.assertEqual((self.running(), self.watch.read_text()), ([], MEASURES))
        measures, words = self.ran(2)[1]
        self.assertEqual((words, self.alive(measures), self.alive(tells), kept.exists()), ("measures 45", True, False, True))

    def test_leftover_compare_units_are_removed_by_install(self):
        units = self.top / ".config/systemd/user"
        units.mkdir(parents=True)
        for name in ("pm-compare.service", "pm-compare.timer"):
            (units / name).write_text("[Unit]\n")
        code, said = self.script("install.sh")
        self.assertEqual(code, 0, said)
        self.assertEqual(sorted(p.name for p in units.iterdir()), ["pm-pool-report.service", "pm-server.service"])
        self.assertEqual((self.top / "asked").read_text().splitlines().count("daemon-reload"), 2)

    def test_a_rehearsal_leaves_leftover_compare_units_alone(self):
        self.in_use()
        units = self.top / ".config/systemd/user"
        for name in ("pm-compare.service", "pm-compare.timer"):
            (units / name).write_text("[Unit]\n")
        own = self.top / ".cobaltite-try"
        (own / "repository/.claude/ledger").mkdir(parents=True)
        (own / "ec2").mkdir()
        (own / "ec2/pool.sh").touch()
        self.env.update(PM_SUFFIX="-try", PM_PORT="8798", PM_INSTALL_WAIT="1")
        code, said = self.script("install.sh")
        self.assertEqual(code, 0, said)
        self.assertEqual(
            sorted(p.name for p in units.glob("pm-compare.*")),
            ["pm-compare.service", "pm-compare.timer"],
        )

    def test_leftover_compare_units_are_removed_by_uninstall(self):
        self.in_use()
        units = self.top / ".config/systemd/user"
        for name in ("pm-compare.service", "pm-compare.timer"):
            (units / name).write_text("[Unit]\n")
        (self.top / "asked").unlink()
        code, said = self.script("uninstall.sh")
        self.assertEqual(code, 0, said)
        self.assertFalse((units / "pm-compare.service").exists() or (units / "pm-compare.timer").exists())
        self.assertIn("daemon-reload", (self.top / "asked").read_text().splitlines())

    def fill(self, path, whose, issues=3):
        subprocess.run([self.top / "bin/fill", path, whose, str(issues)], check=True)

    def whose(self, path):
        """Which program made this database."""
        database = sqlite3.connect(f"file:{path}?mode=ro", uri=True)
        self.addCleanup(database.close)
        return database.execute("SELECT title FROM item").fetchone()[0]

    def goes_over(self, more, **files):
        """A new version where the old one runs; gives what was asked of systemd in between. `files`: what the pretended systemd reads."""
        self.in_use()
        self.database = self.pool / "pm/pm.db"
        self.fill(self.database, "old")
        (self.top / "more").write_text(more)
        for name, text in files.items():
            (self.top / name).write_text(text)
        (self.top / "asked").unlink()
        self.env["PM_INSTALL_WAIT"] = "1"
        code, said = self.script("install.sh")
        asked = [line for line in (self.top / "asked").read_text().splitlines() if not line.startswith("show")]
        return code, said, asked

    def test_a_new_version_the_server_first(self):
        code, said, asked = self.goes_over("# new\n")
        self.assertEqual(code, 0, said)
        self.assertEqual(asked, ["stop pm-server", "daemon-reload", "start pm-server", "restart pm-pool-report"])
        self.assertEqual((self.whose(self.database), self.whose(self.pool / "pm/pm-steps.db")), ("made by new", "old"))
        self.assertIn("pm hello pm", said)
        self.assertEqual(self.whose(self.pool / "pm/before-install/databases/pm.db"), "old")
        self.assertTrue((self.pool / "pm/usage").is_dir(), "usage.py ran")

    def is_put_back(self, code, said, asked):
        self.assertEqual(code, 1, said)
        self.assertEqual(asked, ["stop pm-server", "daemon-reload", "start pm-server", "stop pm-server", "daemon-reload", "start pm-server"], "the reporter is not touched")
        self.assertEqual(self.whose(self.database), "old")
        self.assertEqual(list((self.pool / "pm").glob("pm-steps.db*")), [])
        self.assertEqual(self.whose(self.pool / "pm/failed-install/pm-steps.db"), "old")
        for program in ("pm", "pm-server"):
            self.assertNotIn("new", (self.pool / "pm/bin" / program).read_text())
        self.assertIn("the one of before answers again", said)
        self.assertEqual(self.running(), ["pm-pool-report", "pm-server"])

    def test_a_new_version_which_does_not_answer_is_taken_back(self):
        code, said, asked = self.goes_over("# new\nexit 3\n")
        self.assertIn("the new pm-server does not answer", said)
        self.is_put_back(code, said, asked)

    def test_a_new_version_with_an_empty_board_is_taken_back(self):
        """It answers, and could not take up the ledger."""
        for issues in ("0", "2"):
            with self.subTest(issues):
                self.end_all()
                self.setUp()
                code, said, asked = self.goes_over("# new\n", filled=issues)
                self.assertIn(f"the new database has {issues} issues, the one of before 3", said)
                self.is_put_back(code, said, asked)

    def test_ended_in_the_middle_it_puts_back(self):
        code, said, asked = self.goes_over("# new\n", kill="")
        self.assertIn("was not put in place whole", said)
        self.is_put_back(code, said, asked)

    def test_a_disk_which_is_full_on_the_way_back(self):
        code, said, asked = self.goes_over("# new\nexit 3\n", fills="")
        self.assertTrue((self.top / "full").exists())
        self.assertEqual(code, 1, said)
        self.assertIn("the one of before answers again", said)
        self.assertEqual(self.whose(self.database), "old")
        for path in (*(self.pool / "pm/bin").iterdir(), *(self.top / ".config/systemd/user").iterdir()):
            self.assertGreater(path.stat().st_size, 0, path)
            self.assertNotIn("new", path.read_text().replace("pm-server.new", ""))

    def test_too_little_space_is_told_before(self):
        self.in_use()
        self.fill(self.pool / "pm/pm.db", "old")
        df = self.top / "bin/df"
        df.write_text("#!/bin/sh\necho Avail\necho 102400\n")
        df.chmod(0o755)
        (self.top / "asked").unlink()
        code, said = self.script("install.sh")
        self.assertEqual(code, 1)
        self.assertIn("100 MB are free", said)
        self.assertEqual({line.split()[0] for line in (self.top / "asked").read_text().splitlines()}, {"show"})

    def test_two_at_once(self):
        self.in_use()
        self.fill(self.pool / "pm/pm.db", "old")
        (self.top / "more").write_text("# new\nexit 3\n")
        self.env["PM_INSTALL_WAIT"] = "4"
        first = subprocess.Popen([HERE / "install.sh"], env=self.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        for line in first.stdout:
            if "installed in" in line:
                break
        code, said = self.script("install.sh")
        self.assertEqual((code, said), (1, "install: another install.sh is at work. Nothing was done.\n"))
        self.assertIn("the one of before answers again", first.communicate(timeout=60)[0])
        self.assertEqual(self.whose(self.pool / "pm/pm.db"), "old")
        self.assertEqual(self.running(), ["pm-pool-report", "pm-server"])

    def test_nobody_reads_it_any_more(self):
        self.in_use()
        self.fill(self.pool / "pm/pm.db", "old")
        self.env["PM_INSTALL_WAIT"] = "1"
        for more, whose in (("# new\nexit 3\n", "old"), ("# new\n", "made by new")):
            with self.subTest(whose):
                (self.top / "more").write_text(more)
                words = f"set -o pipefail; '{HERE / 'install.sh'}' 2>&1 | grep -m1 'installed in'; echo ${{PIPESTATUS[0]}}"
                done = subprocess.run(["bash", "-c", words], env=self.env, capture_output=True, text=True, timeout=60)
                self.assertEqual(done.stdout.splitlines()[-1], "1" if whose == "old" else "0")
                self.assertEqual(self.whose(self.pool / "pm/pm.db"), whose)
                self.assertFalse((self.pool / "pm/before-install/going").exists())
                self.assertIn("pm-server", self.running())

    def enter(self, words, at=None):
        """Somebody writes into the database which is in use."""
        database = sqlite3.connect(self.pool / "pm/pm.db")
        database.execute("INSERT INTO item VALUES ('B900', ?)", (words,))
        database.execute("INSERT INTO change VALUES (?, 'human')", (int(at or time.time() + 2),))
        database.commit()
        database.close()

    def has(self, words):
        database = sqlite3.connect(f"file:{self.pool / 'pm/pm.db'}?mode=ro", uri=True)
        self.addCleanup(database.close)
        return database.execute("SELECT count(*) FROM item WHERE title = ?", (words,)).fetchone()[0] == 1

    ALL = ["pm-pool-report", "pm-server"]

    def killed_while_it_waits(self, more="# new\n"):
        self.in_use()
        self.fill(self.pool / "pm/pm.db", "old")
        (self.top / "more").write_text(more)
        (self.top / "kill").write_text("-9")
        self.env["PM_INSTALL_WAIT"] = "1"
        self.assertEqual(self.script("install.sh")[0], -9)
        self.assertEqual(self.whose(self.pool / "pm/pm.db"), "made by new")

    def test_killed_while_it_waits_a_server_in_use_stays(self):
        self.killed_while_it_waits()
        self.enter("entered since")
        code, said = self.script("install.sh")
        self.assertEqual(code, 0, said)
        self.assertIn("it stays, and nothing is put back", said)
        self.assertEqual((self.has("entered since"), self.running()), (True, self.ALL))
        self.assertFalse((self.pool / "pm/before-install/going").exists())

    def test_killed_and_not_running_it_is_started_and_stays(self):
        self.killed_while_it_waits()
        self.enter("entered since")
        (self.top / "run.pm-server").write_text("off\n")
        code, said = self.script("install.sh")
        self.assertEqual((code, self.has("entered since"), self.running()), (0, True, self.ALL), said)

    def test_killed_and_it_does_not_answer(self):
        # Nobody has entered anything: the one of before is put back.
        self.killed_while_it_waits("# new\nexit 3\n")
        code, said = self.script("install.sh")
        self.assertEqual(code, 1, said)
        self.assertIn("first what was there before is put back", said)
        self.assertEqual((self.whose(self.pool / "pm/pm.db"), self.running()), ("old", self.ALL))

    def test_killed_and_it_does_not_answer_with_something_entered(self):
        self.killed_while_it_waits("# new\nexit 3\n")
        self.enter("entered since")
        code, said = self.script("install.sh")
        self.assertEqual(code, 1, said)
        self.assertIn("PM_PUT_BACK=yes", said)
        self.assertTrue(self.has("entered since"))
        self.assertEqual(self.script("install.sh")[0], 1, "it asks again")
        self.assertTrue(self.has("entered since"))
        self.env["PM_PUT_BACK"] = "yes"
        self.script("install.sh")
        self.assertEqual((self.whose(self.pool / "pm/pm.db"), self.running()), ("old", self.ALL))

    def test_a_kill_at_each_step_loses_nothing(self):
        """Killed before the n-th program which it calls, for each n: the next one ends well, and what was entered in between is there."""
        for name in ("cp", "mv", "mkdir", "touch", "install", "rm", "chmod", "stat", "systemctl", "flock", "du", "df"):
            path = self.top / "bin" / name
            own = path.exists() and name == "systemctl"
            if own:
                path.rename(path.with_suffix(".own"))
            real = path.with_suffix(".own") if own else shutil.which(name, path="/usr/bin:/bin")
            path.write_text(f"""#!/bin/sh
if [ -e "$FAKE/step" ]; then
  n=$(($(cat "$FAKE/step") - 1)); echo $n > "$FAKE/step"
  if [ $n = 0 ]; then rm "$FAKE/step"; echo "{name} $*" > "$FAKE/killed"; kill -9 "$(cat "$FAKE/pid")"; exit 1; fi
fi
exec {real} "$@"
""")
            path.chmod(0o755)
        self.env["PM_INSTALL_WAIT"] = "1"
        self.in_use()
        self.end_all()
        self.fill(self.pool / "pm/pm.db", "old")
        was = Path(tempfile.mkdtemp(dir=self.top.parent))
        self.addCleanup(shutil.rmtree, was)
        shutil.copytree(self.top, was / "home", symlinks=True)

        def killed(n, more):
            """What it was about to do; None: it came to its end."""
            shutil.rmtree(self.top)
            shutil.copytree(was / "home", self.top, symlinks=True)
            (self.top / "more").write_text(more)
            (self.top / "step").write_text(str(n))
            script = f"echo $$ > '{self.top}/pid'; exec bash '{HERE / 'install.sh'}'"
            subprocess.run(["bash", "-c", script], env=self.env, capture_output=True, timeout=60)
            at = self.top / "killed"
            (self.top / "step").unlink(missing_ok=True)
            return at.read_text().replace(str(self.top), "~").strip() if at.exists() else None

        # Before it marks its way nothing is another than before. The way of a good version is the same up to its start.
        steps, first, begun = [], None, None
        for more in ("# new\nexit 3\n", "# new\n"):
            n = begun or 1
            while at := killed(n, more):
                marked = (self.pool / "pm/before-install/going").exists() or bool(first)
                first = first or marked and n
                if "start pm-server" in at and not begun:
                    begun = n
                n += 1
                if not marked:
                    continue
                steps.append(at)
                with self.subTest(more=more, step=n - 1, killed_before=at):
                    answers = subprocess.run([self.pool / "pm/bin/pm", "wake"], env=self.env, capture_output=True).returncode == 0
                    if answers:
                        self.enter("entered since")
                    # The next version is a good one.
                    (self.top / "more").write_text("# new\n")
                    code, said = self.script("install.sh")
                    self.assertEqual((code, self.running()), (0, self.ALL), said)
                    self.assertEqual(self.whose(self.pool / "pm/pm.db"), "made by new")
                    if answers:
                        kept = [self.pool / "pm" / d for d in ("pm.db", "pm-steps.db")]
                        self.assertTrue(any(b"entered since" in d.read_bytes() for d in kept if d.exists()), said)
        self.assertGreaterEqual(len(steps), 34, steps)
        words = " ".join(steps)
        for step in ("stop pm-server", "start pm-server", "databases.new", "daemon-reload", "failed-install", "databases.back", "going"):
            self.assertIn(step, words)

    def test_without_an_answer_of_systemd_nothing_is_replaced(self):
        self.in_use()
        (self.top / "more").write_text("# new\n")
        (self.top / "no-bus").touch()
        code, said = self.script("install.sh")
        self.assertEqual(code, 1)
        self.assertIn("does not answer (systemctl --user; is XDG_RUNTIME_DIR set?). Nothing was done.", said)
        self.assertNotIn("new", (self.pool / "pm/bin/pm-server").read_text())

    def test_what_was_added_to_the_unit_stays(self):
        self.in_use()
        self.fill(self.pool / "pm/pm.db", "old")
        unit = self.top / ".config/systemd/user/pm-server.service"
        plain = unit.read_text()
        for more in (' --copy-command "/x/copy to.sh"', " --copy-command %h/copy.sh"):
            with self.subTest(more):
                text = plain.replace("bin/pm-server\nEnv", f"bin/pm-server{more}\nEnv")
                self.assertNotEqual(text, plain)
                unit.write_text(text)
                self.assertEqual(self.script("install.sh")[0], 0)
                self.assertEqual(unit.read_text(), text)
        # The old option is inert: an installed unit which has it gets the plain one.
        unit.write_text(plain.replace("bin/pm-server\nEnv", "bin/pm-server --write-ledger yes\nEnv"))
        self.assertEqual(self.script("install.sh")[0], 0)
        self.assertEqual(unit.read_text(), plain)

    def test_nothing_is_done_before_the_merge(self):
        """The server reads its types from `main`: with those of another version it does not start."""
        self.in_use()
        repository = self.top / "Workspaces/koopa-rs"
        shutil.copytree(HERE / "templates", repository / "tools/pm/templates")
        for name in ("roles.toml", "workflow.toml"):
            shutil.copy(HERE / name, repository / "tools/pm")
        git = ["git", "-C", repository, "-c", "user.name=t", "-c", "user.email=t@example.com"]
        subprocess.run([*git[:3], "init", "-q", "-b", "main"], check=True)

        def on_main():
            subprocess.run([*git, "add", "."], check=True)
            subprocess.run([*git, "commit", "-qm", "a"], check=True)

        on_main()
        self.fill(self.pool / "pm/pm.db", "old")
        self.assertEqual(self.script("install.sh")[0], 0)
        (repository / "tools/pm/templates/docs.toml").write_text("another")
        self.assertEqual(self.script("install.sh")[0], 0, "only what is committed counts")
        on_main()
        (self.top / "asked").unlink()
        code, said = self.script("install.sh")
        self.assertEqual(code, 1, said)
        self.assertIn("templates/docs.toml of this version is not that of main", said)
        self.assertFalse((self.top / "asked").exists())

    def test_a_copy_which_cannot_be_made_starts_nothing_new(self):
        self.in_use()
        self.database = self.pool / "pm/pm.db"
        self.fill(self.database, "old")
        (self.top / "more").write_text("# new\n")
        cp = self.top / "bin/cp"
        cp.write_text('#!/bin/sh\ncase "$*" in *databases.new*) echo "no space left" >&2; exit 1 ;; esac\nexec /bin/cp "$@"\n')
        cp.chmod(0o755)
        (self.top / "asked").unlink()
        code, said = self.script("install.sh")
        self.assertEqual(code, 1, said)
        self.assertIn("was not put in place whole", said)
        self.assertEqual(self.whose(self.database), "old")
        self.assertNotIn("new", (self.pool / "pm/bin/pm-server").read_text())
        self.assertEqual(self.running(), ["pm-pool-report", "pm-server"])

    def test_a_rehearsal_touches_nothing_of_the_service_in_use(self):
        self.in_use()
        self.fill(self.pool / "pm/pm.db", "in use")
        own = self.top / ".cobaltite-try"
        self.env.update(PM_SUFFIX="-try", PM_PORT="8798", PM_INSTALL_WAIT="1")
        self.assertIn("the rehearsal needs", self.script("install.sh")[1])
        (own / "repository/.claude/ledger").mkdir(parents=True)
        (own / "ec2").mkdir()
        (own / "ec2/pool.sh").touch()
        units = self.top / ".config/systemd/user"

        def rest():
            files = [p for folder in (self.pool, units) for p in folder.rglob("*") if p.is_file() and not p.name.startswith("pm-try-")]
            return {str(p): p.read_bytes() for p in files if p.name != "ran"}

        before = rest()
        self.assertEqual(self.script("install.sh")[0], 0)
        self.assertEqual(sorted(p.name for p in units.glob("pm-try-*")), ["pm-try-pool-report.service", "pm-try-server.service"])
        for unit in units.glob("pm-try-*"):
            text = unit.read_text()
            for word in ("/.cobaltite/", "8766", "koopa-rs/.claude"):
                self.assertNotIn(word, text)
            self.assertIn("8798", text)
        self.assertIn(f"COBALTITE_HOME={own}\n", (units / "pm-try-pool-report.service").read_text())
        subprocess.run([self.top / "bin/systemctl", "--user", "enable", "--now", "pm-try-server", "pm-try-pool-report"], env=self.env, check=True)
        self.fill(own / "pm/pm.db", "old")
        for more, code, whose in (("# new\nexit 3\n", 1, "old"), ("# new\n", 0, "made by new")):
            (self.top / "more").write_text(more)
            (self.top / "asked").unlink()
            done, said = self.script("install.sh")
            self.assertEqual((done, self.whose(own / "pm/pm.db")), (code, whose), said)
            asked = [line.split() for line in (self.top / "asked").read_text().splitlines()]
            self.assertEqual({line[-1] for line in asked if len(line) > 1}, {"pm-try-server", "pm-try-pool-report"} if not code else {"pm-try-server"})
        self.assertEqual(self.script("uninstall.sh"), (0, "the service and the reporter of the rehearsal are ended\n"))
        self.assertEqual(self.running(), ["pm-pool-report", "pm-server"])
        self.assertEqual(rest(), before)

    def test_a_rehearsal_has_a_port_and_a_name_of_its_own(self):
        for names in ({"PM_SUFFIX": "-try"}, {"PM_PORT": "8798"}, {"PM_SUFFIX": "/x", "PM_PORT": "8798"}, {"PM_SUFFIX": "-try", "PM_PORT": "x"}):
            with self.subTest(names):
                for name in ("PM_SUFFIX", "PM_PORT"):
                    self.env.pop(name, None)
                self.env.update(names)
                self.assertEqual(self.script("install.sh")[0], 2)
                self.assertFalse((self.top / ".config").exists())

    def test_only_the_service(self):
        tells = self.in_use()
        code, said = self.script("uninstall.sh", "--service")
        self.assertEqual(code, 0, said)
        self.assertEqual((self.running(), self.watch.read_text(), self.alive(tells)), (["pm-pool-report"], TELLS, True))

    def nothing_is_done(self, words, *more):
        before = (self.running(), self.watch.read_text(), self.ran())
        code, said = self.script("uninstall.sh", *more)
        self.assertEqual(code, 1, said)
        self.assertIn(words, said)
        self.assertNotIn("Traceback", said)
        self.assertEqual((self.running(), self.watch.read_text(), self.ran()), before)

    def test_chat_folder(self):
        settings = self.top / ".claude/settings.json"
        settings.parent.mkdir()
        settings.write_text('{"hooks":{}}\n')
        code, said = self.script("install.sh")
        self.assertEqual(code, 0, said)
        chat = self.pool / "pm/chat"
        self.assertTrue(chat.is_dir(), said)
        self.assertEqual(chat.stat().st_mode & 0o777, 0o700)
        self.assertEqual(settings.read_text(), '{"hooks":{}}\n')
        # The hook is committed and entered by hand (16.4), not copied by install.sh.
        self.assertTrue((HERE / "hooks/pm-chat.mjs").is_file())
        self.assertFalse((self.pool / "pm/bin/pm-chat.mjs").exists())

    def test_reports_folder(self):
        settings = self.top / ".claude/settings.json"
        settings.parent.mkdir()
        settings.write_text('{"hooks":{}}\n')
        code, said = self.script("install.sh")
        self.assertEqual(code, 0, said)
        reports = self.pool / "pm/reports"
        self.assertTrue(reports.is_dir(), said)
        self.assertEqual(reports.stat().st_mode & 0o777, 0o700)
        self.assertEqual(settings.read_text(), '{"hooks":{}}\n')
        # The hook is committed and entered by hand (4.9), not copied by install.sh.
        self.assertTrue((HERE / "hooks/pm-report.mjs").is_file())
        self.assertFalse((self.pool / "pm/bin/pm-report.mjs").exists())

    def test_not_after_the_switch(self):
        self.in_use()
        database = sqlite3.connect(self.pool / "pm/pm.db")
        self.addCleanup(database.close)
        database.execute("CREATE TABLE setting (name TEXT, version INTEGER, text TEXT)")
        database.executemany("INSERT INTO setting VALUES ('mode', ?, ?)", [(1, "mirror"), (2, "service")])
        database.commit()
        self.nothing_is_done("switch back first")
        self.nothing_is_done("switch back first", "--service")
        database.execute("INSERT INTO setting VALUES ('mode', 3, 'mirror')")
        database.commit()
        self.assertEqual(self.script("uninstall.sh")[0], 0)

    def test_a_systemd_which_does_not_answer_says_nothing_of_the_units(self):
        self.in_use()
        (self.top / "no-bus").touch()
        for more in ((), ("--service",)):
            self.nothing_is_done("does not answer (systemctl --user; is XDG_RUNTIME_DIR set?). Nothing was done.", *more)

    def test_a_broken_database_is_a_reason_to_go_back(self):
        for broken in (b"this is no database at all" * 50, b""):
            with self.subTest(broken[:4]):
                self.end_all()
                self.setUp()
                self.in_use()
                (self.pool / "pm/pm.db").write_bytes(broken)  # an empty file is a database without the table
                self.nothing_is_done("cannot be read")
                code, said = self.script("uninstall.sh", "--service")
                self.assertEqual((code, self.running()), (0, ["pm-pool-report"]), said)
                self.assertIn("it is not known whether the files of the ledger rule", said)
                code, said = self.script("uninstall.sh")
                self.assertEqual((code, self.running(), self.watch.read_text()), (0, [], MEASURES), said)
                self.assertEqual(self.ran(2)[1][1], "measures 45")

    def test_not_without_the_one_which_measures(self):
        self.in_use()
        self.before.unlink()
        self.nothing_is_done("nobody would measure")

    def test_a_unit_which_does_not_end_is_told(self):
        self.in_use()
        (self.top / "stays").touch()
        code, said = self.script("uninstall.sh")
        self.assertEqual(code, 1)
        self.assertIn("pm-server still runs", said)


if __name__ == "__main__":
    sys.exit(unittest.main())
