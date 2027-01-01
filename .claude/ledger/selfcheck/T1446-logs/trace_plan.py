"""Statement trace of precheck.py plan_lines/runs_target/runs_lib over precheck_test.py."""
import io
import os
import sys
import unittest

root = sys.argv[1]
dev = os.path.join(root, "tools", "dev")
sys.path.insert(0, dev)
sys.dont_write_bytecode = True

import precheck as p  # noqa: E402
import precheck_test as t  # noqa: E402

codes = {"plan_lines": p.plan_lines.__code__}
def walk(code, name=None):
    for c in code.co_consts:
        if hasattr(c, "co_name"):
            if c.co_name in ("plan_lines", "runs_target", "runs_lib"):
                codes[c.co_name] = c
            walk(c)
walk(p.plan_lines.__code__)
assert set(codes) == {"plan_lines", "runs_target", "runs_lib"}, codes

executable = set()
for c in codes.values():
    for start, end, line in c.co_lines():
        if line is not None:
            executable.add(line)
target_codes = set(codes.values())
hit = set()

def tracer(frame, event, arg):
    if frame.f_code in target_codes:
        if event == "line":
            hit.add(frame.f_lineno)
        return tracer
    return None

suite = unittest.defaultTestLoader.loadTestsFromModule(t)
stream = io.StringIO()
sys.settrace(tracer)
try:
    result = unittest.TextTestRunner(stream=stream, verbosity=2).run(suite)
finally:
    sys.settrace(None)

lines = sorted(executable)
miss = sorted(executable - hit)
print(stream.getvalue(), end="")
print(f"statement trace: precheck.py plan_lines(1031-1108)/runs_target(1045-1051)/runs_lib(1053-1054) over precheck_test {result.testsRun} tests")
print(f"executable lines in the three code objects: {len(lines)}")
print(f"hit: {len(hit & executable)}")
print(f"unhit: {len(miss)} -> {miss}")
print(f"tests run: {result.testsRun}, failures: {len(result.failures)}, errors: {len(result.errors)}")
sys.exit(0 if result.wasSuccessful() else 1)
