"""python3 tools/pm/recorders/usage_test.py: what usage.py keeps of made transcripts."""
import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
import usage as u  # noqa: E402


def answer(at, name, model="m-1", tools=(), secret="SECRET", **counts):
    given = {"input": 10, "output": 5, "cache_read": 100, "cache_write": 7, **counts}
    content = [{"type": "text", "text": secret}, *({"type": "tool_use", "id": t, "name": "Bash", "input": {"command": secret}} for t in tools)]
    return {"type": "assistant", "timestamp": f"2026-12-31T04:{at}Z", "message": {
        "id": name, "model": model, "content": content, "usage": {u.COUNTS[k]: v for k, v in given.items() if v is not None}}}


def question(at):
    return {"type": "user", "timestamp": f"2026-12-31T04:{at}Z", "message": {"role": "user", "content": "SECRET"}}


class Usage(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.projects, self.kept = Path(folder.name) / "projects", Path(folder.name) / "usage"

    def transcript(self, *lines, agent="a1", session="s1", meta=None, broken=()):
        path = self.projects / u.PROJECT / session / "subagents" / f"agent-{agent}.jsonl"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("".join(json.dumps(line, separators=(",", ":")) + "\n" for line in lines) + "".join(broken))
        if meta is not None:
            path.with_suffix(".meta.json").write_text(json.dumps(meta))
        return path

    def run_it(self, agent="a1"):
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(u.main(self.projects, self.kept), 0)
        text = (self.kept / f"{agent}.jsonl").read_text()
        self.assertNotIn("SECRET", text)
        head, *answers = map(json.loads, text.splitlines())
        return head, answers

    def test_each_answer_once_by_its_last_line(self):
        self.transcript(
            {"type": "attachment", "timestamp": "2026-12-31T01:00:00Z"},  # an older message handed to the agent
            question("00:00"),
            answer("00:10", "x", output=1, tools=["t1"]), answer("00:12", "x", output=9, tools=["t2"]),
            answer("01:30", "y", model="m-2"),
            meta={"agentType": "java-engineer", "description": "Code T1254 after T1213, SECRET", "finished": True})
        head, answers = self.run_it()
        self.assertEqual(answers, [
            {"at": "2026-12-31T04:00:12Z", "id": "x", "model": "m-1", "input": 10, "output": 9, "cache_read": 100, "cache_write": 7, "tool_uses": 2},
            {"at": "2026-12-31T04:01:30Z", "id": "y", "model": "m-2", "input": 10, "output": 5, "cache_read": 100, "cache_write": 7, "tool_uses": 0}])
        head.pop("sources")
        self.assertEqual(head, {
            "agent": "a1", "role": "java-engineer", "tasks": ["T1213", "T1254"], "from": "2026-12-31T04:00:00Z", "to": "2026-12-31T04:01:30Z",
            "duration_s": 90, "finished": True, "answers": 2, "input": 20, "output": 14, "cache_read": 200, "cache_write": 14, "tool_uses": 2,
            "unreadable_lines": 0, "complete": True})

    def test_unknown_is_not_0(self):
        self.transcript(answer("00:10", "x", cache_read=None), answer("00:20", "y", output=0))
        head, answers = self.run_it()
        self.assertEqual([a["cache_read"] for a in answers], ["unknown", 100])
        self.assertEqual((head["cache_read"], head["output"], head["role"], head["finished"], head["complete"]), ("unknown", 5, "unknown", "unknown", False))

    def test_nothing_in_it_is_unknown(self):
        self.transcript({"type": "system"})
        head, answers = self.run_it()
        self.assertEqual((answers, head["input"], head["tool_uses"], head["duration_s"], head["complete"]), ([], "unknown", "unknown", "unknown", False))

    def test_a_broken_line_is_told(self):
        self.transcript(answer("00:10", "x"), broken=['{"type":"assistant","timestamp":"2026-12-31T04:00:20Z","mess\n', '{"type":"assistant"}\n'])
        head, answers = self.run_it()
        self.assertEqual((len(answers), head["unreadable_lines"], head["complete"], head["input"]), (1, 2, False, 10))

    def test_twice_is_the_same_and_growth_is_taken(self):
        first = [question("00:00"), answer("00:10", "x")]
        self.transcript(*first)
        self.run_it()
        file = self.kept / "a1.jsonl"
        before = file.read_text(), file.stat().st_mtime_ns
        self.run_it()
        self.assertEqual((file.read_text(), file.stat().st_mtime_ns), before)
        self.transcript(*first, answer("05:00", "y"))
        self.assertEqual(self.run_it()[0]["answers"], 2)

    def test_copies_in_other_sessions_and_deleted_transcripts(self):
        x, y, z = answer("00:10", "x"), answer("00:20", "y"), answer("00:30", "z")
        long = self.transcript(x, y, session="s1")
        self.transcript(x, z, session="s2")
        self.assertEqual([a["id"] for a in self.run_it()[1]], ["x", "y", "z"])
        long.unlink()
        self.assertEqual(self.run_it()[0]["answers"], 3)
        self.transcript(session="s2").unlink()
        self.assertEqual(self.run_it()[0]["answers"], 3)

    def test_the_sessions(self):
        folder = self.projects / u.PROJECT
        folder.mkdir(parents=True)
        setting = {"type": "agent-setting", "agentSetting": "pm", "sessionId": "s"}

        def session(name, *lines):
            (folder / f"{name}.jsonl").write_text("".join(json.dumps(line, separators=(",", ":")) + "\n" for line in lines))

        def ids(name):
            head, answers = self.run_it(f"session-{name}")
            return head["role"], [a["id"] for a in answers]

        # s0 is older, and has copies of answers of the PM: they are his. Its text says the words, and that makes nothing of it.
        session("s0", answer("00:10", "x"), answer("00:40", "o", secret=json.dumps(setting)))
        session("s1", setting, answer("00:10", "x"), answer("00:20", "y"))
        self.assertEqual([ids("s0"), ids("s1")], [("session", ["o"]), ("pm", ["x", "y"])])
        self.assertEqual(self.run_it("session-s1")[0]["output"], 10)
        # It went on in another session, which has a copy of what was before.
        session("s2", answer("00:10", "x"), answer("00:20", "y"), setting, answer("00:30", "z", tools=["t"]))
        self.assertEqual(ids("s2"), ("pm", ["z"]))
        head = self.run_it("session-s2")[0]
        self.assertEqual((head["output"], head["tool_uses"], head["from"], head["tasks"]), (5, 1, "2026-12-31T04:00:30Z", []))
        # Nothing changed: nothing is written. The first one is gone: its answers stay where they are.
        file = self.kept / "session-s2.jsonl"
        before = file.stat().st_mtime_ns
        (folder / "s1.jsonl").unlink()
        self.assertEqual([ids("s1")[1], ids("s2")[1], file.stat().st_mtime_ns], [["x", "y"], ["z"], before])
        # One which becomes his later, and one of which all is a copy.
        session("s0", answer("00:40", "o"), setting)
        session("s3", answer("00:40", "o"))
        self.assertEqual([ids("s0"), ids("s3")], [("pm", ["o"]), ("session", [])])


if __name__ == "__main__":
    unittest.main()
