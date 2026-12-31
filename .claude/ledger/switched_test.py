"""python3 switched_test.py: before the switch each writing script goes as before, after it it writes nothing and names `pm`; those which
only read go on. In a copy of the scripts, beside a ledger of one task."""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
WRITERS = {'gate.py submit T0001 study x words': 'pm submit', 'gate.py pass T0001 study y words': 'pm pass', 'gate.py return T0001 study y words': 'pm return',
           'new-task.py T0002 slug title short 1 x - high - brief': 'pm new', 'new-task.sh T0003 slug high S 1 - short title brief': 'pm new',
           'review.py T0001 a1 pass doing 1 words': 'pm pass', 'batches.py': 'pm delivery'}
READERS = ('gate.py list', 'gate.py json')


class Switched(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name)
        for name in ('gate.py', 'new-task.py', 'new-task.sh', 'review.py', 'batches.py', 'switched.py'):
            shutil.copy(HERE / name, self.top)
        for name in ('tasks/done', 'pm', 'studies'):
            (self.top / name).mkdir(parents=True)
        (self.top / 'tasks/T0001-a.md').write_text('---\nid: T0001\ntitle: A\nstate: doing\nbatch:\nshort: a\n---\n')
        (self.top / 'gates.tsv').write_text('')
        (self.top / 'studies/T0001.md').write_text('x')

    def script(self, words):
        name, *more = words.split()
        begin = [sys.executable, '-I'] if name.endswith('.py') else ['bash']
        done = subprocess.run([*begin, self.top / name, *more], cwd=self.top, capture_output=True, text=True, timeout=60)
        return done.returncode, done.stderr

    def files(self):
        return {p: p.read_bytes() for p in self.top.rglob('*') if p.is_file() and '__pycache__' not in p.parts}

    def test_after_the_switch(self):
        (self.top / 'pm/switched').write_text('')
        before = self.files()
        for words, instead in WRITERS.items():
            code, said = self.script(words)
            self.assertEqual(code, 2, words + said)
            self.assertIn(f'Use: {instead}', said)
            self.assertEqual(self.files(), before, words)
        for words in READERS:
            self.assertEqual(self.script(words)[0], 0, words)

    def test_before_the_switch(self):
        before = self.files()
        code, said = self.script('gate.py submit T0001 study x words')
        self.assertNotIn('PM service', said)
        self.assertEqual(self.script('new-task.sh T0003 slug high S 1 - short title brief')[0], 0, 'as before')
        self.assertNotEqual(self.files(), before)


if __name__ == '__main__':
    sys.exit(unittest.main())
