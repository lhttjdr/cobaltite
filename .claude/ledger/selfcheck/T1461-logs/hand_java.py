#!/usr/bin/env python3
"""The Java side of the T1461 slice 1 design, proved by generated Java changed by hand: today's binary generates Java
for each probe program; Functions.java gets the planned mfFactorial (and I128_MIN/I128_MAX/fitsI128); the call of
Cobol.factorial is replaced by what the planned translator writes (Functions.mfFactorial(first.big()); for MOVE and
COMPUTE the planned max u128::MAX adds Cobol.truncate/Cobol.undefined as shown). Writes selfcheck/T1461-logs/hand-java.log."""
import os, subprocess, shutil, sys

BIN = "/home/demo/Workspaces/koopa-rs/target/debug/cobaltite"
PROGS = "/tmp/T1461-2/progs"
HAND = "/tmp/T1461-2/hand"
LOG = "/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1461-logs/hand-java.log"
subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "probes.py")], check=True)
open(os.path.join(PROGS, "neg.cbl"), "w").write("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 k pic s9 value -1.\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(k)\ndisplay n\ngoback.\n")
open(os.path.join(PROGS, "tiny.cbl"), "w").write("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 a pic 9 value 1.\n01 b pic 9(8) value 10000000.\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(a / b)\ndisplay n\ngoback.\n")

HELPER = r'''
    private static final BigInteger I128_MIN = BigInteger.ONE.shiftLeft(127).negate();
    private static final BigInteger I128_MAX = BigInteger.ONE.shiftLeft(127).subtract(BigInteger.ONE);

    private static boolean fitsI128(BigInteger v) {
        return v.compareTo(I128_MIN) >= 0 && v.compareTo(I128_MAX) <= 0;
    }

    /** [MF] FACTORIAL in the register of 40 digits (HRLHLHPDF70I, pzm1742953020927, zqh1742953045959). */
    static BigDecimal mfFactorial(BigDecimal x) {
        BigInteger v = x.unscaledValue();
        int s = x.scale();
        while (s > 0 && !fitsI128(v) && v.mod(BigInteger.TEN).signum() == 0) {
            v = v.divide(BigInteger.TEN);
            s--;
        }
        if (!fitsI128(v)) {
            throw new IllegalArgumentException("an argument of the function is not valid");
        }
        BigDecimal d = new BigDecimal(v, s);
        if (d.stripTrailingZeros().scale() > 0 || d.signum() < 0 || d.compareTo(BigDecimal.valueOf(34)) > 0) {
            throw new IllegalArgumentException(d.toPlainString() + " is not a valid argument of the function");
        }
        BigDecimal out = BigDecimal.ONE;
        for (long i = 2; i <= d.longValueExact(); i++) {
            out = Cobol.forty(out.multiply(BigDecimal.valueOf(i)));
        }
        return out;
    }

'''
TEXT = "not supported: a size error without ON SIZE ERROR, after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined (Micro Focus without HOSTARITHMETIC: yaGIFm~isanvDJYFRzN45g, HRCDRHCDIR8C; RM/COBOL: LRM p. 202; COBOL 85: VI-68)"
PATCH = {
 "f29": [("Cobol.factorial(29)", "Functions.mfFactorial(BigDecimal.valueOf(29))")],
 "f34d": [("Cobol.factorial(34).setScale(0)", "Functions.mfFactorial(BigDecimal.valueOf(34)).setScale(0)")],
 "f34comp": [("n = Cobol.factorial(34);", 'n = Cobol.truncate(Cobol.undefined(Functions.mfFactorial(BigDecimal.valueOf(34)), 38, "' + TEXT + '"), 38, 0);')],
 "f34eq": [("Cobol.factorial(34)", "Functions.mfFactorial(BigDecimal.valueOf(34))")],
 "f35": [("Cobol.factorial(35)", "Functions.mfFactorial(BigDecimal.valueOf(35))")],
 "neg": [("Cobol.factorial(k)", "Functions.mfFactorial(BigDecimal.valueOf(k))")],
 "frac": [("Cobol.factorial(Cobol.fortyQuotient(BigDecimal.valueOf(a), Functions.divisor(BigDecimal.valueOf(b))).longValueExact())", "Functions.mfFactorial(Cobol.fortyQuotient(BigDecimal.valueOf(a), Functions.divisor(BigDecimal.valueOf(b))))")],
 "tiny": [("Cobol.factorial(Cobol.fortyQuotient(BigDecimal.valueOf(a), Functions.divisor(BigDecimal.valueOf(b))).longValueExact())", "Functions.mfFactorial(Cobol.fortyQuotient(BigDecimal.valueOf(a), Functions.divisor(BigDecimal.valueOf(b))))")],
 "arg38": [("Cobol.factorial(a.longValueExact())", "Functions.mfFactorial(a)")],
 "arg19": [("Cobol.factorial(a.longValueExact())", "Functions.mfFactorial(a)")],
 "arg1e38": [("Cobol.factorial(Cobol.forty(a.multiply(BigDecimal.TEN)).longValueExact())", "Functions.mfFactorial(Cobol.forty(a.multiply(BigDecimal.TEN)))")],
 "nested": [("Cobol.factorial(Cobol.factorial(34).longValueExact())", "Functions.mfFactorial(Functions.mfFactorial(BigDecimal.valueOf(34)))")],
 "sub34": [("Cobol.factorial(34)", "Functions.mfFactorial(BigDecimal.valueOf(34))")],
 "onsize": [("BigDecimal result = Cobol.factorial(34);", "BigDecimal result = Functions.mfFactorial(BigDecimal.valueOf(34));")],
 "f34move": [("n = Cobol.factorial(34);", "n = Cobol.truncate(Functions.mfFactorial(BigDecimal.valueOf(34)), 38, 0);")],
 "sf498": [("Cobol.factorial(g.n().longValueExact())", "Functions.mfFactorial(g.n())"),
           ("Cobol.factorial(g.r().longValueExact())", "Functions.mfFactorial(g.r())"),
           ("Cobol.factorial(t.v[0].longValueExact())", "Functions.mfFactorial(t.v[0])"),
           ("Cobol.factorial(Cobol.forty(g.n().add(BigDecimal.ONE)).longValueExact())", "Functions.mfFactorial(Cobol.forty(g.n().add(BigDecimal.ONE)))")],
}
out = ["# T1461 slice 1 Java rule against the rows: today's generated Java with Functions.mfFactorial inserted and the call",
       "# replaced as the planned translator writes it (max u128::MAX adds Cobol.undefined/Cobol.truncate where noted)."]
shutil.rmtree(HAND, ignore_errors=True); os.makedirs(HAND)
for name, patches in PATCH.items():
    d = os.path.join(HAND, name); os.makedirs(d)
    g = subprocess.run([BIN, "java", "--dialect", "MF", "--format", "FREE", os.path.join(PROGS, name + ".cbl"), "-o", d], capture_output=True, text=True)
    if g.returncode != 0:
        out.append(f"--- {name}: generation failed: {g.stderr.strip()[:200]}"); continue
    fn = os.path.join(d, "Functions.java"); t = open(fn).read()
    marker = "    private Functions() {"; assert marker in t
    open(fn, "w").write(t.replace(marker, HELPER + marker, 1))
    m = os.path.join(d, "M.java"); t = open(m).read()
    for a, b in patches:
        if a not in t: out.append(f"  {name}: PATCH NOT FOUND: {a[:70]}")
        t = t.replace(a, b)
    if "BigDecimal" in t and "import java.math.BigDecimal;" not in t:
        t = "import java.math.BigDecimal;\n" + t  # the planned translator adds it (body uses BigDecimal)
    open(m, "w").write(t)
    jc = subprocess.run(["javac", "-nowarn", "-d", "."] + sorted(f for f in os.listdir(d) if f.endswith(".java")), cwd=d, capture_output=True, text=True)
    if jc.returncode != 0:
        out.append(f"--- {name}: javac failed: {jc.stderr.splitlines()[0] if jc.stderr else ''}"); continue
    r = subprocess.run(["java", "-cp", ".", "M"], cwd=d, capture_output=True, text=True)
    out.append(f"--- {name}: rc={r.returncode}")
    for line in (r.stdout + r.stderr).splitlines():
        out.append("  " + line)
open(LOG, "w").write("\n".join(out) + "\n")
print("written", LOG, len(out), "lines")
