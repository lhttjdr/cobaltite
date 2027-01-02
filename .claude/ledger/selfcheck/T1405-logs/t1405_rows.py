# Planned rows of T1405 slice 1 (design T1405-2): shared by gen_cases.py, gen_matrix.py, model_rows.py.
ROWS = []
def tf(**k):
    k.setdefault("note", "")
    k.setdefault("dialect", "MF:VC-9.0")
    k.setdefault("rules", "")
    ROWS.append(k)

MDR_TEST = "apps/cobaltite-cli/tests/directive_cases.rs::directive_cases"
MDR_OK = "run yes compiled yes java yes"
GUID_ARITH = "GUID-6BDF1E81 (VC 9.0 ja)"
JAVA_WHY = "which came with Visual COBOL and Enterprise Developer 9.0: the contents of 8.0 do not have it and those of 9.0 and 10.0 have it (Cumulative Changes 12.0, p. 37)"
def digits(n): return "0" * (n - 1) + "1"
def arith_prog(sets, n_digits, name):
    lines = [f'$set {s.upper()}' for s in sets] + ["identification division.", f"program-id. {name}.",
             "data division.", "working-storage section.", f"01 n pic 9({n_digits}) value 1.",
             "procedure division.", "display n", "goback."]
    return "\n".join(lines) + "\n"

tf(id="MDR-731", table="mf-directives.tsv", situation='ARITH"EXTEND" at MF:VC-9.0: a 38-digit item, the limit of MF (Rocket Software 38)',
   expected="status 0, shown: " + digits(38), source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="ok",
   program=arith_prog(['ARITH"EXTEND"'], 38, "arith731"), kind="ok", new="OUT:" + digits(38) + "\n",
   today='REFUSED:not supported: the option ARITH"EXTEND"', note="EXTEND MF 38")
tf(id="MDR-732", table="mf-directives.tsv", situation='ARITH"EXTEND": a 39-digit item is refused, more than 38 digits',
   expected='refused with "N has more than 38 digits", nothing shown', source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="ok",
   program=arith_prog(['ARITH"EXTEND"'], 39, "arith732"), kind="refused", new="REFUSED:N has more than 38 digits",
   today="REFUSED:has more than 38 digits", note="item line already printed beside the ARITH refusal today")
tf(id="MDR-733", table="mf-directives.tsv", situation='ARITH"COMPAT": an 18-digit item runs, the limit of COMPAT',
   expected="status 0, shown: " + digits(18), source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="ok",
   program=arith_prog(['ARITH"COMPAT"'], 18, "arith733"), kind="ok", new="OUT:" + digits(18) + "\n",
   today='REFUSED:not supported: the option ARITH"COMPAT"', note="COMPAT 18 digits")
tf(id="MDR-734", table="mf-directives.tsv", situation='ARITH"COMPAT": a 19-digit numeric item is refused: more than 18 digits',
   expected='refused with "N has more than 18 digits", nothing shown', source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="ok",
   program=arith_prog(['ARITH"COMPAT"'], 19, "arith734"), kind="refused", new="REFUSED:N has more than 18 digits",
   today='REFUSED:not supported: the option ARITH"COMPAT"', note="PM (4)")
tf(id="MDR-735", table="mf-directives.tsv", situation='ARITH"COMPAT": a 19-digit numeric literal is refused at 18 digits',
   expected='refused with "a number can have 18 digits at most", nothing shown', source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="ok",
   program='$set ARITH"COMPAT"\nidentification division.\nprogram-id. arith735.\nprocedure division.\ndisplay 1234567890123456789\ngoback.\n',
   kind="refused", new="REFUSED:a number can have 18 digits at most",
   today='REFUSED:not supported: the option ARITH"COMPAT"', note="operands.rs:880")
tf(id="MDR-736", table="mf-directives.tsv", situation='$SET ARITH without a value',
   expected='refused with "not supported: the option ARITH, as its page gives it a value, COMPAT or EXTEND (GUID-6BDF1E81)", nothing shown',
   source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="refused",
   program='$set ARITH\nidentification division.\nprogram-id. arith736.\nprocedure division.\ndisplay "x"\ngoback.\n',
   kind="refused", new="REFUSED:the option ARITH, as its page gives it a value, COMPAT or EXTEND (GUID-6BDF1E81)",
   today="REFUSED:not supported: the option ARITH", note="bare ARITH")
tf(id="MDR-737", table="mf-directives.tsv", situation='$SET ARITH"X": a value the page does not have',
   expected='refused with "not supported: the option ARITH\\"X\\", as its page gives it the values COMPAT and EXTEND (GUID-6BDF1E81)", nothing shown',
   source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="refused",
   program='$set ARITH"X"\nidentification division.\nprogram-id. arith737.\nprocedure division.\ndisplay "x"\ngoback.\n',
   kind="refused", new='REFUSED:the option ARITH"X", as its page gives it the values COMPAT and EXTEND (GUID-6BDF1E81)',
   today='REFUSED:not supported: the option ARITH"X"', note="other-than")
tf(id="MDR-738", table="mf-directives.tsv", situation="$SET NOARITH: no NO form on its page",
   expected='refused with "not supported: the option NOARITH, as its page has no NO form (GUID-6BDF1E81)", nothing shown',
   source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="refused",
   program='$set NOARITH\nidentification division.\nprogram-id. arith738.\nprocedure division.\ndisplay "x"\ngoback.\n',
   kind="refused", new="REFUSED:the option NOARITH, as its page has no NO form (GUID-6BDF1E81)",
   today="REFUSED:not supported: the option NOARITH", note="no NO in diagram")
tf(id="MDR-739", table="mf-directives.tsv", situation='DIALECT"ENTCOBOL" then ARITH"EXTEND": a 25-digit item runs, the limit of ENTCOBOL (31)',
   expected="status 0, shown: " + digits(25), source=GUID_ARITH + "; HRCDRHCDIR2P (ED 2.1 en)", ways=MDR_OK, test=MDR_TEST, state="ok",
   program='$set DIALECT"ENTCOBOL" SOURCEFORMAT"FREE" NOOUTDD ARITH"EXTEND"\nidentification division.\nprogram-id. arith739.\ndata division.\nworking-storage section.\n01 n pic 9(25) value 1.\nprocedure division.\ndisplay n\ngoback.\n',
   kind="ok", new="OUT:" + digits(25) + "\n", today='REFUSED:not supported: the option ARITH"EXTEND"', note="EXTEND ENTCOBOL 31")
tf(id="MDR-740", table="mf-directives.tsv", situation='DIALECT"ENTCOBOL" then ARITH"EXTEND": a 32-digit item is refused, more than 31 digits',
   expected='refused with "N has more than 31 digits", nothing shown', source=GUID_ARITH + "; HRCDRHCDIR2P (ED 2.1 en)", ways=MDR_OK, test=MDR_TEST, state="ok",
   program='$set DIALECT"ENTCOBOL" SOURCEFORMAT"FREE" NOOUTDD ARITH"EXTEND"\nidentification division.\nprogram-id. arith740.\ndata division.\nworking-storage section.\n01 n pic 9(32) value 1.\nprocedure division.\ndisplay n\ngoback.\n',
   kind="refused", new="REFUSED:N has more than 31 digits", today="REFUSED:has more than 31 digits", note="ENTCOBOL 31")
tf(id="MDR-741", table="mf-directives.tsv", situation='ARITH"COMPAT" before DIALECT"ENTCOBOL": DIALECT sets its list at its place, 25 digits run',
   expected="status 0, shown: " + digits(25), source=GUID_ARITH + "; HRCDRHCDIR2P (ED 2.1 en)", ways=MDR_OK, test=MDR_TEST, state="ok",
   program='$set ARITH"COMPAT"\n$set DIALECT"ENTCOBOL" SOURCEFORMAT"FREE" NOOUTDD\nidentification division.\nprogram-id. arith741.\ndata division.\nworking-storage section.\n01 n pic 9(25) value 1.\nprocedure division.\ndisplay n\ngoback.\n',
   kind="ok", new="OUT:" + digits(25) + "\n", today='REFUSED:not supported: the option ARITH"COMPAT"', note="DIALECT later wins")
tf(id="MDR-742", table="mf-directives.tsv", situation='DIALECT"ENTCOBOL" then ARITH"COMPAT": a 25-digit item is refused at 18 digits',
   expected='refused with "N has more than 18 digits", nothing shown', source=GUID_ARITH + "; HRCDRHCDIR2P (ED 2.1 en)", ways=MDR_OK, test=MDR_TEST, state="ok",
   program='$set DIALECT"ENTCOBOL" SOURCEFORMAT"FREE" NOOUTDD\n$set ARITH"COMPAT"\nidentification division.\nprogram-id. arith742.\ndata division.\nworking-storage section.\n01 n pic 9(25) value 1.\nprocedure division.\ndisplay n\ngoback.\n',
   kind="refused", new="REFUSED:N has more than 18 digits", today='REFUSED:not supported: the option ARITH"COMPAT"', note="ARITH later wins")
tf(id="MDR-743", table="mf-directives.tsv", situation='ARITH"COMPAT" then ARITH"EXTEND": EXTEND restores the limit of MF, a 38-digit item runs',
   expected="status 0, shown: " + digits(38), source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="ok",
   program=arith_prog(['ARITH"COMPAT"', 'ARITH"EXTEND"'], 38, "arith743"), kind="ok", new="OUT:" + digits(38) + "\n",
   today='REFUSED:not supported: the option ARITH"COMPAT"', note="later directive wins")
tf(id="MDR-744", table="mf-directives.tsv", situation='$SET ARITH"EXTEND" behind the first statement of a program, where it changes nothing (MF 38 already)',
   expected="status 0, shown: x", source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="ok",
   program='identification division.\nprogram-id. arith744.\nprocedure division.\ndisplay "x"\n$set ARITH"EXTEND"\ngoback.\n',
   kind="ok", new="OUT:x\n", today='REFUSED:not supported: the option ARITH"EXTEND"', note="$SET any, does_same")
tf(id="MDR-745", table="mf-directives.tsv", situation='$SET ARITH"COMPAT" behind the first statement of a program: not before a program',
   expected='refused with "not supported: the option ARITH\\"COMPAT\\", which is not before a program: its page lets it be in any $SET (GUID-6BDF1E81), but only one before a program is done here", nothing shown',
   source=GUID_ARITH, ways=MDR_OK, test=MDR_TEST, state="refused",
   program='identification division.\nprogram-id. arith745.\nprocedure division.\ndisplay "x"\n$set ARITH"COMPAT"\ngoback.\n',
   kind="refused", new='REFUSED:the option ARITH"COMPAT", which is not before a program: its page lets it be in any $SET (GUID-6BDF1E81), but only one before a program is done here',
   today='REFUSED:not supported: the option ARITH"COMPAT"', note="changing directive in a program")
tf(id="MDR-746", table="mf-directives.tsv", situation='ARITH"COMPAT" at MF:VC-12.0 (the page in the 12.0 en book): a 19-digit item refused',
   expected='refused with "N has more than 18 digits", nothing shown', source="jymSh3SWJ1pjJ9jlxWIRjA (VC 12.0 en)", ways=MDR_OK, test=MDR_TEST, state="ok",
   program=arith_prog(['ARITH"COMPAT"'], 19, "arith746"), dialect="MF:VC-12.0", kind="refused", new="REFUSED:N has more than 18 digits",
   today='REFUSED:not supported: the option ARITH"COMPAT"', note="12.0 page")
tf(id="MDR-747", table="mf-directives.tsv", situation='ARITH"COMPAT" at MF:VC-8.0 (the page in the 8.0 ja book): an 18-digit item runs',
   expected="status 0, shown: " + digits(18), source="GUID-6BDF1E81 (VC 8.0 ja)", ways=MDR_OK, test=MDR_TEST, state="ok",
   program=arith_prog(['ARITH"COMPAT"'], 18, "arith747"), dialect="MF:VC-8.0", kind="ok", new="OUT:" + digits(18) + "\n",
   today='REFUSED:not supported: the option ARITH"COMPAT"', note="8.0 page")

def jx(prefix, body, name):
    return f"{prefix}\nidentification division.\nprogram-id. {name}.\n{body}procedure division.\ndisplay \"x\"\ngoback.\n"
def jd2(name):
    return f'identification division.\nprogram-id. {name}.\ndata division.\nworking-storage section.\n01 n pic x(2) value "ab".\n>>JAVA-SHAREABLE ON\nprocedure division.\ndisplay n\ngoback.\n'
tf(id="MDR-748", table="mf-directives.tsv", situation='>>JAVA-CALLABLE at MF:VC-9.0: accepted, nothing changes',
   expected="status 0, shown: x", source="GUID-33E808B1 (VC 9.0 ja)", ways=MDR_OK, test=MDR_TEST, state="ok",
   program=jx(">>JAVA-CALLABLE", "", "jd748"), kind="ok", new="OUT:x\n", today="OUT:x\n", note="runs today silently")
tf(id="MDR-749", table="mf-directives.tsv", situation='>>JAVA-CALLABLE at MF:VC-8.0: not a directive of 8.0',
   expected='refused with "not supported: the directive JAVA-CALLABLE, ' + JAVA_WHY + '", nothing shown', source="GUID-33E808B1 (VC 9.0 ja); 8.0-ja toc lacks it", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jx(">>JAVA-CALLABLE", "", "jd749"), dialect="MF:VC-8.0", kind="refused", new="REFUSED:the directive JAVA-CALLABLE, " + JAVA_WHY,
   today="OUT:x\n", note="runs today at 8.0; options line()/Line::Other refuses it after the guard")
tf(id="MDR-750", table="mf-directives.tsv", situation='>>JAVA-SHAREABLE ON at MF:VC-9.0: accepted, nothing changes',
   expected="status 0, shown: ab", source="GUID-BF6C95FF (VC 9.0 ja)", ways=MDR_OK, test=MDR_TEST, state="ok",
   program=jd2("jd750"), kind="ok", new="OUT:ab\n", today="OUT:ab\n", note="runs today silently")
tf(id="MDR-751", table="mf-directives.tsv", situation='>>JAVA-SHAREABLE ON at MF:VC-8.0: not a directive of 8.0',
   expected='refused with "not supported: the directive JAVA-SHAREABLE, ' + JAVA_WHY + '", nothing shown', source="GUID-BF6C95FF (VC 9.0 ja); 8.0-ja toc lacks it", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jd2("jd751"), dialect="MF:VC-8.0", kind="refused", new="REFUSED:the directive JAVA-SHAREABLE, " + JAVA_WHY,
   today="OUT:ab\n", note="runs today at 8.0; options line()/Line::Other refuses it after the guard")
def jset(cmd, name):
    return f'$set {cmd}\nidentification division.\nprogram-id. {name}.\nprocedure division.\ndisplay "x"\ngoback.\n'
tf(id="MDR-752", table="mf-directives.tsv", situation='$SET JAVA-CALLABLE at MF:VC-8.0: came with 9.0',
   expected='refused with "not supported: the option JAVA-CALLABLE, ' + JAVA_WHY + '", nothing shown', source="GUID-33E808B1 (VC 9.0 ja); Cumulative Changes 12.0 p. 37", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset("JAVA-CALLABLE", "js752"), dialect="MF:VC-8.0", kind="refused", new="REFUSED:the option JAVA-CALLABLE, " + JAVA_WHY,
   today="OUT:x\n", note="runs today at 8.0; stops with the release reason after the guard")
tf(id="MDR-753", table="mf-directives.tsv", situation='$SET JAVAGENPROGS at MF:VC-8.0: came with 9.0',
   expected='refused with "not supported: the option JAVAGENPROGS, ' + JAVA_WHY + '", nothing shown', source="GUID-3AE8EA6C (VC 9.0 ja); 8.0-ja toc lacks it", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset("JAVAGENPROGS", "js753"), dialect="MF:VC-8.0", kind="refused", new="REFUSED:the option JAVAGENPROGS, " + JAVA_WHY,
   today="REFUSED:not supported: the option JAVAGENPROGS", note="")
tf(id="MDR-754", table="mf-directives.tsv", situation='$SET JAVAGENSTRG at MF:VC-8.0: came with 9.0',
   expected='refused with "not supported: the option JAVAGENSTRG, ' + JAVA_WHY + '", nothing shown', source="GUID-5CF2C49C (VC 9.0 ja); 8.0-ja toc lacks it", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset("JAVAGENSTRG", "js754"), dialect="MF:VC-8.0", kind="refused", new="REFUSED:the option JAVAGENSTRG, " + JAVA_WHY,
   today="REFUSED:not supported: the option JAVAGENSTRG", note="")
tf(id="MDR-755", table="mf-directives.tsv", situation='$SET JAVAOUTPUTPATH at MF:VC-8.0: came with 9.0',
   expected='refused with "not supported: the option JAVAOUTPUTPATH, ' + JAVA_WHY + '", nothing shown', source="GUID-800119FA (VC 9.0 ja); 8.0-ja toc lacks it", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset("JAVAOUTPUTPATH", "js755"), dialect="MF:VC-8.0", kind="refused", new="REFUSED:the option JAVAOUTPUTPATH, " + JAVA_WHY,
   today="REFUSED:not supported: the option JAVAOUTPUTPATH", note="")
tf(id="MDR-756", table="mf-directives.tsv", situation='$SET JAVAPACKAGENAME"com.example" at MF:VC-8.0: came with 9.0',
   expected='refused with "not supported: the option JAVAPACKAGENAME\\"com.example\\", ' + JAVA_WHY + '", nothing shown', source="GUID-9068EB4A (VC 9.0 ja); 8.0-ja toc lacks it", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset('JAVAPACKAGENAME"com.example"', "js756"), dialect="MF:VC-8.0", kind="refused", new='REFUSED:the option JAVAPACKAGENAME"com.example", ' + JAVA_WHY,
   today='REFUSED:not supported: the option JAVAPACKAGENAME"com.example"', note="")
tf(id="MDR-757", table="mf-directives.tsv", situation='$SET JAVAGENPROGS"X" at MF:VC-9.0: still no form, refused as today',
   expected='refused with "not supported: the option JAVAGENPROGS\\"X\\"", nothing shown', source="GUID-3AE8EA6C (VC 9.0 ja)", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset('JAVAGENPROGS"X"', "js757"), kind="refused", new='REFUSED:the option JAVAGENPROGS"X"', today='REFUSED:not supported: the option JAVAGENPROGS"X"', note="forms are slice 5")
tf(id="MDR-758", table="mf-directives.tsv", situation='$SET JAVAGENSTRG"X" at MF:VC-9.0: still no form, refused as today',
   expected='refused with "not supported: the option JAVAGENSTRG\\"X\\"", nothing shown', source="GUID-5CF2C49C (VC 9.0 ja)", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset('JAVAGENSTRG"X"', "js758"), kind="refused", new='REFUSED:the option JAVAGENSTRG"X"', today='REFUSED:not supported: the option JAVAGENSTRG"X"', note="")
tf(id="MDR-759", table="mf-directives.tsv", situation='$SET JAVAOUTPUTPATH"X" at MF:VC-9.0: still no form, refused as today',
   expected='refused with "not supported: the option JAVAOUTPUTPATH\\"X\\"", nothing shown', source="GUID-800119FA (VC 9.0 ja)", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset('JAVAOUTPUTPATH"X"', "js759"), kind="refused", new='REFUSED:the option JAVAOUTPUTPATH"X"', today='REFUSED:not supported: the option JAVAOUTPUTPATH"X"', note="")
tf(id="MDR-760", table="mf-directives.tsv", situation='$SET JAVAPACKAGENAME"com.example" at MF:VC-9.0: still no form, refused as today',
   expected='refused with "not supported: the option JAVAPACKAGENAME\\"com.example\\"", nothing shown', source="GUID-9068EB4A (VC 9.0 ja)", ways=MDR_OK, test=MDR_TEST, state="refused",
   program=jset('JAVAPACKAGENAME"com.example"', "js760"), kind="refused", new='REFUSED:the option JAVAPACKAGENAME"com.example"', today='REFUSED:not supported: the option JAVAPACKAGENAME"com.example"', note="")

STF_TEST = "apps/cobaltite-cli/tests/strings_cases.rs::strings_cases"
SD_TEST = "apps/cobaltite-cli/tests/strings_dialects.rs::"
S_OK = "run yes compiled yes java yes"
def mfp(data, stmts, name):
    return f"identification division.\nprogram-id. {name}.\ndata division.\nworking-storage section.\n{data}procedure division.\n{stmts}\ngoback.\n"
UUID4_PROG = '01 a pic x(36).\n01 b pic x(36).\n01 n pic 99.\nprocedure division.\nmove function uuid4 to a move function uuid4 to b\ncompute n = function length(function uuid4) display n\nif a not = b and a(15:1) = "4" and a(9:1) = "-" and a(24:1) = "-" display "ok" end-if\ngoback.\n'
UUID4_FULL = "identification division.\nprogram-id. uuid4.\ndata division.\nworking-storage section.\n" + UUID4_PROG
tf(id="STF-175", table="strings-functions.tsv", situation='UUID4: 36 characters of version 4, another one each time (updated in place: runs)',
   expected="shown: 36 / ok", source="GUID-75552065 (VC 11.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=UUID4_FULL, kind="ok", new="OUT:36\nok\n", today='REFUSED:not supported: function uuid4', note="existing STF-175 updated in place; STF-499 not used")
UUID4_X = "identification division.\nprogram-id. uuid4.\nprocedure division.\ndisplay function uuid4\ngoback.\n"
tf(id="STF-500", table="strings-functions.tsv", situation='UUID4 at MF:VC-8.0, the first Micro Focus book with its page',
   expected="shown: " + digits(0).replace("1", "36") if False else "shown: 36 / ok", source="GUID-75552065 (VC 8.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=UUID4_FULL, dialect="MF:VC-8.0", kind="ok", new="OUT:36\nok\n", today='REFUSED:not supported: function uuid4', note="8.0 has UUID4")
tf(id="STF-501", table="strings-functions.tsv", situation='UUID4 at MF:VC-12.0 (page H6OLAy9FEyiYe~KURej8IA)',
   expected="shown: 36 / ok", source="GUID-75552065 (VC 9.0 ja), H6OLAy9FEyiYe~KURej8IA (VC 12.0 en)", ways=S_OK, test=STF_TEST, state="ok",
   program=UUID4_FULL, dialect="MF:VC-12.0", kind="ok", new="OUT:36\nok\n", today='REFUSED:not supported: function uuid4', note="12.0 page")
tf(id="STF-502", table="strings-dialects.tsv", situation='UUID4 at IBM:6.4: a 36-character alphanumeric version 4 identifier, another one each call',
   expected="shown: 36 / ok", source="SC27-8713-03 p. 669 (IBM 6.4)", ways=S_OK, test=SD_TEST + "uuid4_in_ibm_sc27_8713_p464_p669", state="ok",
   program=UUID4_FULL, dialect="IBM:6.4", kind="ok", new="OUT:36\nok\n", today='REFUSED:not supported: function uuid4', note="IBM 6.4 reach")
tf(id="STF-503", table="strings-dialects.tsv", situation='UUID4 at IBM:6.1 (introduced with PTF APAR PH20081): the same properties',
   expected="shown: 36 / ok", source="SC27-8713-00 p. 464 (IBM 6.1)", ways=S_OK, test=SD_TEST + "uuid4_in_ibm_sc27_8713_p464_p669", state="ok",
   program=UUID4_FULL, dialect="IBM:6.1", rules="IBM", kind="ok", new="OUT:36\nok\n", today='REFUSED:not supported: function uuid4', note="IBM 6.1 with --rules IBM")
tf(id="STF-504", table="strings-functions.tsv", situation='UUID4 with reference modification (1:8): 8 characters, two differ',
   expected="shown: 8 / diff", source="GUID-75552065 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program='identification division.\nprogram-id. uuid504.\ndata division.\nworking-storage section.\n01 n pic 99.\nprocedure division.\ncompute n = function length(function uuid4(1:8)) display n\nif function uuid4(1:8) not = function uuid4(1:8) display "diff" end-if\ngoback.\n',
   kind="ok", new="OUT:8\ndiff\n", today='REFUSED:not supported: function uuid4', note="part_of_result")
def con_prog(data, stmts, name):
    return mfp(data, stmts, name)
X5 = '01 x pic x(5) value "abcde".\n'
def cont(name): return con_prog(X5, "display function content-of(x)", name)
tf(id="STF-505", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF(x) of PIC X(5) "abcde" at MF:VC-9.0: its content',
   expected="shown: abcde", source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=cont("cf505"), kind="ok", new="OUT:abcde\n", today='REFUSED:not supported: function content-of(x)', note="general function")
tf(id="STF-506", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF(x) at MF:VC-10.0 (English book has the page, level 23)',
   expected="shown: abcde", source="wpy1743377411352 (VC 10.0 en)", ways=S_OK, test=STF_TEST, state="ok",
   program=cont("cf506"), dialect="MF:VC-10.0", kind="ok", new="OUT:abcde\n", today='REFUSED:not supported: function content-of(x)', note="10.0 release")
tf(id="STF-507", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF(x) at MF:VC-11.0 (English book has the page)',
   expected="shown: abcde", source="o_GZPB6PEF9gVt0muRAFfg (VC 11.0 en)", ways=S_OK, test=STF_TEST, state="ok",
   program=cont("cf507"), dialect="MF:VC-11.0", kind="ok", new="OUT:abcde\n", today='REFUSED:not supported: function content-of(x)', note="11.0 release")
tf(id="STF-508", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF(x) at MF:VC-12.0',
   expected="shown: abcde", source="y~fFqtRQA14gm2szGiazCQ (VC 12.0 en)", ways=S_OK, test=STF_TEST, state="ok",
   program=cont("cf508"), dialect="MF:VC-12.0", kind="ok", new="OUT:abcde\n", today='REFUSED:not supported: function content-of(x)', note="12.0 release")
tf(id="STF-509", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF(x) at MF:VC-8.0: not in the books of 8.0',
   expected='refused with "not supported: FUNCTION CONTENT-OF, which Micro Focus VC-8.0 does not have, as a function of the user", nothing shown',
   source="kew1743704933291 (VC 9.0 en); 8.0 tocs lack the page", ways=S_OK, test=STF_TEST, state="ok",
   program=cont("cf509"), dialect="MF:VC-8.0", kind="refused",
   new="REFUSED:not supported: FUNCTION CONTENT-OF, which Micro Focus VC-8.0 does not have, as a function of the user",
   today='REFUSED:not supported: function content-of(x)', note="release guard")
tf(id="STF-510", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of PIC 9(4) 123 in COMPUTE with + 1: numeric result, size of the argument',
   expected="shown: 0124", source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 x pic 9(4) value 123.\n01 n pic 9(4).\n', "compute n = function content-of(x) + 1\ndisplay n", "cf510"),
   kind="ok", new="OUT:0124\n", today='REFUSED:not supported: function content-of(x)', note="numeric")
tf(id="STF-511", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of COMP-3 123 moved to PIC 9(4): 0123',
   expected="shown: 0123", source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 x pic s9(4) comp-3 value 123.\n01 n pic 9(4).\n', "move function content-of(x) to n\ndisplay n", "cf511"),
   kind="ok", new="OUT:0123\n", today='REFUSED:not supported: function content-of(x)', note="numeric")
tf(id="STF-512", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of a group (PIC X(2) "ab", PIC 9(2) 12): alphanumeric, same size',
   expected="shown: ab12", source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 g.\n  05 a pic x(2) value "ab".\n  05 b pic 9(2) value 12.\n', "display function content-of(g)", "cf512"),
   kind="ok", new="OUT:ab12\n", today='REFUSED:not supported: function content-of(g)', note="group is alphanumeric")
tf(id="STF-513", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of PIC A(4) "ab": alphanumeric result, same size',
   expected="shown: [ab  ]", source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 a pic a(4) value "ab".\n01 s pic x(4).\n', 'move function content-of(a) to s\ndisplay "[" s "]"', "cf513"),
   kind="ok", new="OUT:[ab  ]\n", today='REFUSED:not supported: function content-of(a)', note="alphabetic -> alphanumeric")
tf(id="STF-514", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of literals "ab" and 7',
   expected="shown: ab / 7", source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 n pic 9.\n', 'display function content-of("ab")\ncompute n = function content-of(7)\ndisplay n', "cf514"),
   kind="ok", new="OUT:ab\n7\n", today='REFUSED:not supported: function content-of("ab")', note="literals")
tf(id="STF-515", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of a subscripted item T(2) ("cd")',
   expected="shown: cd", source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 t pic x(2) occurs 3.\n', 'move "ab" to t(1)\nmove "cd" to t(2)\nmove "ef" to t(3)\ndisplay function content-of(t(2))', "cf515"),
   kind="ok", new="OUT:cd\n", today='REFUSED:not supported: function content-of(t(2))', note="subscripted")
tf(id="STF-516", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of X(2:3) of "abcde": the content of the part "bcd"',
   expected="shown: bcd", source="HRLHLHCLANU045F005 (VC 11.0 ja); GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog(X5, "display function content-of(x(2:3))", "cf516"),
   kind="ok", new="OUT:bcd\n", today='REFUSED:not supported: function content-of(x(2:3))', note="reference-modified argument")
tf(id="STF-517", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF(X)(2:3) of "abcde": reference modification of the result "bcd"',
   expected="shown: bcd", source="HRLHLHCLANU045F005 (VC 11.0 ja); GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog(X5, "display function content-of(x)(2:3)", "cf517"),
   kind="ok", new="OUT:bcd\n", today='REFUSED:not supported: function content-of(x)(2:3)', note="reference modifier on result")
tf(id="STF-518", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of an arithmetic expression X + 1 (X PIC 9(3) 5): numeric result 006',
   expected="shown: 006", source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 x pic 9(3) value 5.\n01 n pic 9(3).\n', "compute n = function content-of(x + 1)\ndisplay n", "cf518"),
   kind="ok", new="OUT:006\n", today='REFUSED:not supported: function content-of(x + 1)', note="numeric expression accepted")
tf(id="STF-519", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of an edited item (PIC ZZ9.99): a class its page does not name',
   expected='refused with "not supported: FUNCTION CONTENT-OF of X, which is edited; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 x pic zz9.99 value 12.34.\n', "display function content-of(x)", "cf519"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of X, which is edited", today='REFUSED:not supported: function content-of(x)', note="class refusal")
tf(id="STF-520", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of a figurative constant SPACES: no size',
   expected='refused with "not supported: FUNCTION CONTENT-OF of SPACES, a figurative constant, which has no size; the result has the size of argument-1 (GUID-75E60AA5); MOVE it to an item, and give the item", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog("", "display function content-of(spaces)", "cf520"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of SPACES, a figurative constant, which has no size", today='REFUSED:not supported: function content-of(spaces)', note="figurative refusal")
tf(id="STF-521", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of T(ALL): size not that of an item',
   expected='refused with "not supported: FUNCTION CONTENT-OF of T(ALL), with the subscript ALL, whose size is not that of an item; give one element (GUID-75E60AA5)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 g.\n  05 t pic x(2) occurs 3.\n', "display function content-of(t(all))", "cf521"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of T(ALL), with the subscript ALL, whose size is not that of an item", today='REFUSED:not supported: function content-of(t(all))', note="ALL refusal")
tf(id="STF-522", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of FUNCTION TRIM(S LEADING) of "  ab": the content of a function result "ab"',
   expected="shown: ab", source="GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 s pic x(4) value "  ab".\n', "display function content-of(function trim(s leading))", "cf522"),
   kind="ok", new="OUT:ab\n", today='REFUSED:not supported: function content-of(function trim(s leading))', note="function result argument")
tf(id="STF-523", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of a COMP-2 item: no function type or size on its page for floating point',
   expected='refused with "not supported: FUNCTION CONTENT-OF of X, a COMP-1 or COMP-2 item, as its page names no function type for floating point (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=STF_TEST, state="ok",
   program=con_prog('01 x comp-2 value 1.\n01 n comp-2.\n', "compute n = function content-of(x)", "cf523"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of X, a COMP-1 or COMP-2 item, as its page names no function type for floating point", today='REFUSED:not supported: function content-of(x)', note="float refused")

# IBM CONTENT-OF rows in strings-dialects.tsv
tf(id="STF-524", table="strings-dialects.tsv", situation='IBM:6.4 FUNCTION CONTENT-OF of PIC X(5) "abcde": its content',
   expected="shown: abcde", source="SC27-8713-03 p. 537 (IBM 6.4)", ways=S_OK, test=SD_TEST + "content_of_in_ibm_sc27_8713_p537", state="ok",
   program=cont("cf524"), dialect="IBM:6.4", kind="ok", new="OUT:abcde\n", today='REFUSED:not supported: function content-of(x)', note="IBM 6.4 reach")
tf(id="STF-525", table="strings-dialects.tsv", situation='IBM:6.4 FUNCTION CONTENT-OF of PIC 9(4) 123 + 1: 0124',
   expected="shown: 0124", source="SC27-8713-03 p. 537 (IBM 6.4)", ways=S_OK, test=SD_TEST + "content_of_in_ibm_sc27_8713_p537", state="ok",
   program=con_prog('01 x pic 9(4) value 123.\n01 n pic 9(4).\n', "compute n = function content-of(x) + 1\ndisplay n", "cf525"),
   dialect="IBM:6.4", kind="ok", new="OUT:0124\n", today='REFUSED:not supported: function content-of(x)', note="IBM numeric")
tf(id="STF-526", table="strings-dialects.tsv", situation='IBM:6.4 FUNCTION CONTENT-OF of a national item PIC N(3) n"abc": same content, LENGTH 3',
   expected="shown: same / 3", source="SC27-8713-03 p. 537, Table 60 (IBM 6.4)", ways=S_OK, test=SD_TEST + "content_of_in_ibm_sc27_8713_p537", state="ok",
   program=con_prog('01 x pic n(3) value n"abc".\n01 n pic 9.\n', 'if function content-of(x) = x\ndisplay "same"\nend-if\ncompute n = function length(function content-of(x))\ndisplay n', "cf526"),
   dialect="IBM:6.4", kind="ok", new="OUT:same\n3\n", today='REFUSED:not supported: function content-of(x)', note="IBM national")
tf(id="STF-527", table="strings-dialects.tsv", situation='IBM:6.3 FUNCTION CONTENT-OF: not in the books before 6.4',
   expected='refused with "not supported: FUNCTION CONTENT-OF, which IBM 6.3 does not have, as a function of the user", nothing shown',
   source="SC27-8713-03 p. 537 (IBM 6.4)", ways=S_OK, test=SD_TEST + "content_of_in_ibm_sc27_8713_p537", state="ok",
   program=cont("cf527"), dialect="IBM:6.3", rules="IBM", kind="refused",
   new="REFUSED:not supported: FUNCTION CONTENT-OF, which IBM 6.3 does not have, as a function of the user",
   today='REFUSED:not supported: FUNCTION CONTENT-OF, which IBM 6.3 does not have, as a function of the user', note="already refused today with the release message")

# comma rows STF-528..537 in strings-dialects.tsv (test strings_dialects.rs::comma_in_arguments_guid_b798a606)
COMMA_TEST = SD_TEST + "comma_in_arguments_guid_b798a606"
SIX = "OUT:+0000000024\n+0000000029\n+0000000016\n+0000000028\n+0000000037\n+0000000111\n"
def sec_prog(body, name, extra=""):
    return ("identification division.\nprogram-id. " + name + ".\n" + extra +
            "procedure division.\n" + body + "\ngoback.\n"
            "a section(i1 as binary-long, i2 as binary-long) returning ret as binary-long.\ncompute ret = i1 + i2.\n"
            "b section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 * 3.\n"
            "c section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 * 4.\n")
ex4_nospace = "display a(b(3), b(5))\ndisplay a(b(3), c(5))\ndisplay a(b(3), 7)\ndisplay a(8, c(5))\ndisplay a(8, 9 + c(5))\ndisplay b(a(8,9 + c(5)))"
ex4_space = "display a(b(3), b(5))\ndisplay a(b(3), c(5))\ndisplay a(b(3), 7)\ndisplay a(8, c(5))\ndisplay a(8, 9 + c(5))\ndisplay b(a(8, 9 + c(5)))"
tf(id="STF-528", table="strings-dialects.tsv", situation='example 4 of GUID-B798A606 written as the page writes it, the sixth line b(a(8,9 + c(5))) without a space after the comma',
   expected="shown: +0000000024 / +0000000029 / +0000000016 / +0000000028 / +0000000037 / +0000000111",
   source="GUID-B798A606 (VC 9.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program=sec_prog(ex4_nospace, "comma528"), kind="ok", new=SIX, today="REFUSED:not supported: 8,9 + c(5)", note="the exact example, was refused at 9:13")
tf(id="STF-529", table="strings-dialects.tsv", situation='example 4 with a space after every comma (the control, runs today)',
   expected="shown: +0000000024 / +0000000029 / +0000000016 / +0000000028 / +0000000037 / +0000000111",
   source="GUID-B798A606 (VC 9.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program=sec_prog(ex4_space, "comma529"), kind="ok", new=SIX, today=SIX, note="valid look-alike, runs today")
tf(id="STF-530", table="strings-dialects.tsv", situation='sec_free2: display a(8,9 + c(5)) and display b(a(8,9 + c(5))) without spaces',
   expected="shown: +0000000037 / +0000000111", source="GUID-B798A606 (VC 9.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program=sec_prog("display a(8,9 + c(5))\ndisplay b(a(8,9 + c(5)))", "comma530"), kind="ok",
   new="OUT:+0000000037\n+0000000111\n", today="REFUSED:not supported: 8,9 + c(5)", note="two no-space lines")
tf(id="STF-531", table="strings-dialects.tsv", situation='display a(8,9): two one-digit arguments, parsed as two subscripts today and runs',
   expected="shown: +0000000017", source="GUID-B798A606 (VC 9.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program=sec_prog("display a(8,9)", "comma531"), kind="ok", new="OUT:+0000000017\n", today="OUT:+0000000017\n", note="valid look-alike, runs today")
tf(id="STF-532", table="strings-dialects.tsv", situation='compute n = function max(8,9): a comma between digits in an argument of an intrinsic function',
   expected="shown: 9", source="GUID-B798A606 (VC 9.0 ja); HRLHLHCLANU904 (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='identification division.\nprogram-id. comma532.\ndata division.\nworking-storage section.\n01 n pic 9.\nprocedure division.\ncompute n = function max(8,9)\ndisplay n\ngoback.\n',
   kind="ok", new="OUT:9\n", today="REFUSED:not supported: 8,9", note="argument place")
tf(id="STF-533", table="strings-dialects.tsv", situation='display function max(8,9): now two arguments, DISPLAY of a numeric function refused',
   expected='refused with "not supported: DISPLAY of a function which gives a number, for IBM and Micro Focus", nothing shown',
   source="HRLHLHCLANU045F004 (VC 11.0 ja); GUID-B798A606 (VC 9.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='identification division.\nprogram-id. comma533.\nprocedure division.\ndisplay function max(8,9)\ngoback.\n',
   kind="refused", new="REFUSED:not supported: DISPLAY of a function which gives a number, for IBM and Micro Focus",
   today="REFUSED:not supported: 8,9", note="message changes to the spaced line's")
tf(id="STF-534", table="strings-dialects.tsv", situation='t(1,2) of a table with one dimension: the comma in a subscript stays two subscripts',
   expected='refused with "t needs 1 subscript, but has 2", nothing shown', source="HRLHLHCLANU904 (VC 11.0 ja); HRCDRHCDIRCG (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='identification division.\nprogram-id. comma534.\ndata division.\nworking-storage section.\n01 t pic 9 occurs 2.\nprocedure division.\ndisplay t(1,2)\ngoback.\n',
   kind="refused", new="REFUSED:t needs 1 subscript, but has 2", today="REFUSED:t needs 1 subscript, but has 2", note="subscript control")
tf(id="STF-535", table="strings-dialects.tsv", situation='display a(t(1,2) 5): a subscript inside a section argument stays two subscripts',
   expected='refused with "t needs 1 subscript, but has 2", nothing shown', source="GUID-B798A606 (VC 9.0 ja); HRCDRHCDIRCG (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program=sec_prog("display a(t(1,2) 5)", "comma535", "data division.\nworking-storage section.\n01 t pic 9 occurs 2.\n"),
   kind="refused", new="REFUSED:t needs 1 subscript, but has 2", today="REFUSED:t needs 1 subscript, but has 2", note="subscript innermost")
tf(id="STF-536", table="strings-dialects.tsv", situation='CALL "P" USING 8,9: CALL USING uses arg, the comma is not a separator',
   expected='refused with "not understood: using 8,9", nothing shown', source="HRLHLHCLANU904 (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='identification division.\nprogram-id. comma536.\nprocedure division.\ncall "P" using 8,9\ngoback.\n',
   kind="refused", new="REFUSED:not understood: using 8,9", today="REFUSED:not understood: using 8,9", note="CALL USING unchanged")
tf(id="STF-537", table="strings-dialects.tsv", situation='display 8,9: a comma between digits outside an argument stays no separator',
   expected='refused with "not understood: 8,9", nothing shown', source="HRLHLHCLANU904 (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='identification division.\nprogram-id. comma537.\nprocedure division.\ndisplay 8,9\ngoback.\n',
   kind="refused", new="REFUSED:not understood: 8,9", today="REFUSED:not understood: 8,9", note="not global")

# user function CONTENT-OF rows MUF-659..668 in mf-user-functions.tsv
MUF_TEST = "apps/cobaltite-cli/tests/user_function_cases.rs::content_of"
MUF_OK = "run yes compiled yes java no"
def muf_f(do, items, use, name="m"):
    return f"""identification division.
function-id. f.
data division.
linkage section.
01 p pic 9(4).
01 r pic 9(4).
procedure division using p returning r.
{do}
    goback.
end function f.
identification division.
program-id. {name}.
environment division.
configuration section.
repository.
    function f.
data division.
working-storage section.
{items}procedure division.
{use}
    stop run.
end program {name}.
"""
F_ADD = "    add 1 to p\n    move p to r"
ITEMS_9 = "01 x pic 9(4) value 5.\n01 z pic 9(4) value 0.\n"
tf(id="MUF-659", table="mf-user-functions.tsv", situation='bare content-of(x) as argument of F, P BY REFERENCE: F changes its copy, X stays 5',
   expected="shown: 00060005", source="GUID-75E60AA5 (VC 9.0 ja), GUID-1E7E2425 (VC 9.0 ja)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, ITEMS_9, "    move f (content-of (x)) to z\n    display z x", "m659"), kind="ok",
   new="OUT:00060005\n", today="REFUSED:not supported yet: the function F with CONTENT-OF", note="bare form, exact place")
tf(id="MUF-660", table="mf-user-functions.tsv", situation='FUNCTION CONTENT-OF(x) as argument of F: F changes its copy, X stays 5',
   expected="shown: 00060005", source="GUID-75E60AA5 (VC 9.0 ja)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, ITEMS_9, "    move f (function content-of (x)) to z\n    display z x", "m660"), kind="ok",
   new="OUT:00060005\n", today="REFUSED:not supported: function content-of (x)", note="FUNCTION form in an argument")
docalc = """identification division.
function-id. docalc.
data division.
linkage section.
01 a1 pic x(7).
01 a2 pic x(2).
01 a3 pic x(2).
01 rr pic x(7).
procedure division using a1 a2 a3 returning rr.
    move "changed" to a1
    move a1 to rr
    goback.
end function docalc.
identification division.
program-id. m.
environment division.
configuration section.
repository.
    function docalc.
data division.
working-storage section.
01 arg-1 pic x(5) value "abcde".
01 arg-2 pic x(2) value "xy".
01 arg-3 pic x(2) value "zw".
01 result pic x(7).
procedure division.
compute result = docalc(content-of(arg-1) arg-2 arg-3)
display result
display arg-1
stop run.
end program m.
"""
tf(id="MUF-661", table="mf-user-functions.tsv", situation='the exact example of GUID-1E7E2425: compute result = docalc(content-of(arg-1) arg-2 arg-3)',
   expected="shown: changed / abcde", source="GUID-1E7E2425 (VC 9.0 ja), GUID-75E60AA5 (VC 9.0 ja)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=docalc, kind="ok", new="OUT:changed\nabcde\n", today="REFUSED:not supported yet: the function DOCALC with CONTENT-OF", note="page example")
mffcn = """identification division.
function-id. mffcn.
data division.
linkage section.
01 a1 pic x(7).
01 a2 pic x(2).
01 rr pic x(7).
procedure division using a1 a2 returning rr.
    move "changed" to a1
    move a1 to rr
    goback.
end function mffcn.
identification division.
program-id. m.
environment division.
configuration section.
repository.
    function mffcn.
data division.
working-storage section.
01 arg-1 pic x(5) value "abcde".
01 arg-2 pic x(2) value "xy".
01 result pic x(7).
procedure division.
compute result = mffcn(content-of(arg-1) arg-2)
display result
display arg-1
stop run.
end program m.
"""
tf(id="MUF-662", table="mf-user-functions.tsv", situation='the exact example of GUID-75E60AA5: compute result = mffcn(content-of(arg-1) arg-2)',
   expected="shown: changed / abcde", source="GUID-75E60AA5 (VC 9.0 ja)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=mffcn, kind="ok", new="OUT:changed\nabcde\n", today="REFUSED:not supported yet: the function MFFCN with CONTENT-OF", note="page example")
tf(id="MUF-663", table="mf-user-functions.tsv", situation='bare content-of(5) of a literal as argument of F: the copy of 5, F gives 6',
   expected="shown: 0006", source="GUID-75E60AA5 (VC 9.0 ja)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, ITEMS_9, "    move f (content-of (5)) to z\n    display z", "m663"), kind="ok",
   new="OUT:0006\n", today="REFUSED:not supported yet: the function F with CONTENT-OF", note="literal")
tf(id="MUF-664", table="mf-user-functions.tsv", situation='X PIC X(3) "abc" into P PIC X(5) by content-of: the copy has P\'s description, X stays "abc"',
   expected="shown: [xy   ][abc]", source="GUID-75E60AA5 (VC 9.0 ja); HRLHLHPDF620S005 (ED 2.1 en)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=f"""identification division.
function-id. f.
data division.
linkage section.
01 p pic x(5).
01 r pic x(5).
procedure division using p returning r.
    move "xy" to p
    move p to r
    goback.
end function f.
identification division.
program-id. m.
environment division.
configuration section.
repository.
    function f.
data division.
working-storage section.
01 x pic x(3) value "abc".
01 z pic x(5) value spaces.
procedure division.
    move f (content-of (x)) to z
    display "[" z "][" x "]"
    stop run.
end program m.
""", kind="ok", new="OUT:[xy   ][abc]\n", today="REFUSED:not supported yet: the function F with CONTENT-OF", note="copy description and MOVE rules")
tf(id="MUF-665", table="mf-user-functions.tsv", situation='bare content-of(x) as argument of F at MF:VC-8.0: not in the books of 8.0',
   expected='refused with "not supported: FUNCTION CONTENT-OF, which Micro Focus VC-8.0 does not have, as a function of the user", nothing shown',
   source="kew1743704933291 (VC 9.0 en); 8.0 tocs lack the page", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, ITEMS_9, "    move f (content-of (x)) to z\n    display z x", "m665"), dialect="MF:VC-8.0", kind="refused",
   new="REFUSED:not supported: FUNCTION CONTENT-OF, which Micro Focus VC-8.0 does not have, as a function of the user",
   today="REFUSED:not supported yet: the function F with CONTENT-OF", note="release guard for the bare form")
tf(id="MUF-666", table="mf-user-functions.tsv", situation='bare content-of of an edited item X as argument of F: a class its page does not name',
   expected='refused with "not supported: FUNCTION CONTENT-OF of X, which is edited; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, '01 x pic zz9.99 value 12.34.\n01 z pic 9(4) value 0.\n', "    move f (content-of (x)) to z\n    display z", "m666"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of X, which is edited", today="REFUSED:not supported yet: the function F with CONTENT-OF", note="class refusal in the bare form")
tf(id="MUF-667", table="mf-user-functions.tsv", situation='bare content-of(x 1) with two subscripts as argument of F: one argument only',
   expected='refused with "not supported: FUNCTION CONTENT-OF takes one argument, an item or a literal (GUID-75E60AA5)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, ITEMS_9, "    move f (content-of (x 1)) to z\n    display z", "m667"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF takes one argument, an item or a literal (GUID-75E60AA5)", today="REFUSED:with CONTENT-OF", note="shape refusal")
tf(id="MUF-668", table="mf-user-functions.tsv", situation='bare content-of of a subscripted T(2) (5) as argument of F: copy of T(2), T(2) stays 5',
   expected="shown: 00060005", source="GUID-75E60AA5 (VC 9.0 ja)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, "01 t pic 9(4) occurs 2.\n01 z pic 9(4) value 0.\n", "    move 1 to t(1)\n    move 5 to t(2)\n    move f (content-of (t(2))) to z\n    display z t(2)", "m668"),
   kind="ok", new="OUT:00060005\n", today="REFUSED:not supported yet: the function F with CONTENT-OF", note="subscripted inner")


# --- added after review round 2: CONTENT-OF classes, GC, bare IBM/GC, comma argument places ---
def display_prog(data, stmt, name):
    return mfp(data, stmt, name)

tf(id="STF-538", table="strings-dialects.tsv", situation='GnuCOBOL FUNCTION CONTENT-OF(X): no GnuCOBOL page, only Micro Focus 9.0-12.0 and IBM 6.4',
   expected='refused with "not supported: FUNCTION CONTENT-OF in GnuCOBOL: only Micro Focus VC-9.0 to VC-12.0 and IBM 6.4 have it (GUID-75E60AA5; SC27-8713-03 p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537 (IBM 6.4)", ways=S_OK, test=SD_TEST + "content_of_in_gnucobol_refused_guid_75e60aa5", state="ok",
   program=cont("cf538"), dialect="GC", rules="GC", kind="refused",
   new="REFUSED:FUNCTION CONTENT-OF in GnuCOBOL: only Micro Focus VC-9.0 to VC-12.0 and IBM 6.4 have it (GUID-75E60AA5; SC27-8713-03 p. 537)",
   today='REFUSED:not supported: function content-of(x)', note="GC gate in function_with_arguments; other dialects follow their table")
tf(id="STF-539", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of a bit item B (PIC 1(4) USAGE BIT): a class its page does not name',
   expected='refused with "not supported: FUNCTION CONTENT-OF of B, which is a bit item; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=STF_TEST, state="ok",
   program=display_prog('01 b pic 1(4) usage bit value b"1010".\n', "display function content-of(b)", "cf539"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of B, which is a bit item", today='REFUSED:not supported: function content-of(b)', note="class refusal: bit")
tf(id="STF-540", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of a POINTER item P: a class its page does not name',
   expected='refused with "not supported: FUNCTION CONTENT-OF of P, which is a pointer; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=STF_TEST, state="ok",
   program=display_prog('01 p usage pointer.\n', "display function content-of(p)", "cf540"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of P, which is a pointer", today='REFUSED:not supported: function content-of(p)', note="pointer is Value::Address(Address::In)")
tf(id="STF-541", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of an USAGE OBJECT REFERENCE item O: a class its page does not name',
   expected='refused with "not supported: FUNCTION CONTENT-OF of O, which is an object reference; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=STF_TEST, state="ok",
   program=display_prog('01 o usage object reference.\n', "display function content-of(o)", "cf541"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of O, which is an object reference", today='REFUSED:not supported: function content-of(o)', note="class refusal: object")
tf(id="STF-542", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of ADDRESS OF X: an address, a class its page does not name',
   expected='refused with "not supported: FUNCTION CONTENT-OF of ADDRESS OF X, which is an address; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=STF_TEST, state="ok",
   program=display_prog('01 x pic x(4) value "ab".\n', "display function content-of(address of x)", "cf542"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of ADDRESS OF X, which is an address", today='REFUSED:not supported: function content-of(address of x)', note="Address::Of is an address")
tf(id="STF-543", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of a DBCS item X (PIC G(2) USAGE DISPLAY-1): a class its page does not name',
   expected='refused with "not supported: FUNCTION CONTENT-OF of X, which is a DBCS item; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=STF_TEST, state="ok",
   program=display_prog('01 x pic g(2) usage display-1.\n', "display function content-of(x)", "cf543"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF of X, which is a DBCS item", today='REFUSED:not supported: function content-of(x)', note="Kind::Dbcs arm")
tf(id="STF-544", table="strings-dialects.tsv", situation='IBM:6.4 FUNCTION CONTENT-OF of a national-edited item X (PIC $$ZZ9.99 USAGE NATIONAL): a class its page does not name',
   expected='refused with "not supported: FUNCTION CONTENT-OF of X, which is a national-edited item; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja); SC27-8713-03 p. 537", ways=S_OK, test=SD_TEST + "content_of_in_ibm_sc27_8713_p537", state="ok",
   program=display_prog('01 x pic $$zz9.99 usage national.\n', "display function content-of(x)", "cf544"),
   dialect="IBM:6.4", kind="refused", new="REFUSED:FUNCTION CONTENT-OF of X, which is a national-edited item", today='REFUSED:not supported: function content-of(x)', note="Kind::NationalEdited arm")
tf(id="STF-545", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF of an external floating-point item X: the generic not-yet check, not a class message',
   expected='refused with "not yet: FUNCTION CONTENT-OF with the external floating-point item X", nothing shown',
   source="HRLHLHPDF40G (ED 2.1 en); GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=display_prog('01 x pic +9.9(5)e+99.\n', "display function content-of(x)", "cf545"),
   kind="refused", new="REFUSED:not yet: FUNCTION CONTENT-OF with the external floating-point item X", today='REFUSED:not yet: FUNCTION CONTENT-OF with the external floating-point item X', note="check at ir/functions.rs:288; same sentence in classifier for bare")
tf(id="STF-546", table="strings-functions.tsv", situation='FUNCTION CONTENT-OF(N)(1:2) on a numeric result: a reference modifier refused by unsupported(node)',
   expected='refused with "not supported: FUNCTION CONTENT-OF(N)(1:2)", nothing shown',
   source="HRLHLHPDF40G (ED 2.1 en); GUID-75E60AA5 (VC 9.0 ja)", ways=S_OK, test=STF_TEST, state="ok",
   program=display_prog('01 n pic 9(4) value 123.\n', "display function content-of(n)(1:2)", "cf546"),
   kind="refused", new="REFUSED:FUNCTION CONTENT-OF(N)(1:2)", today='REFUSED:not supported: function content-of(n)(1:2)', note="numeric reference modifier at :439")

tf(id="STF-547", table="strings-dialects.tsv", situation='user function F2(8,9) without FUNCTION: a comma between digits separates the two arguments',
   expected="shown: 0017", source="GUID-B798A606 (VC 9.0 ja); HRLHLHCLANU904 (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='''identification division.
function-id. f2.
data division.
linkage section.
01 a pic 9(4).
01 b pic 9(4).
01 r pic 9(4).
procedure division using a b returning r.
    compute r = a + b
    goback.
end function f2.
identification division.
program-id. p547.
environment division.
configuration section.
repository.
    function f2.
data division.
working-storage section.
01 z pic 9(4).
procedure division.
    compute z = f2(8,9)
    display z
    stop run.
end program p547.
''', kind="ok", new="OUT:0017\n", today="OUT:0017\n", note="user function argument place")
tf(id="STF-548", table="strings-dialects.tsv", situation='MAX(8,9) without FUNCTION with FUNCTION MAX in REPOSITORY (functionWithoutKeyword): a comma between digits separates the two arguments',
   expected="shown: 9", source="GUID-B798A606 (VC 9.0 ja); HRLHLHCLANU904 (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='''identification division.
program-id. p548.
environment division.
configuration section.
repository.
    function max.
data division.
working-storage section.
01 n pic 9.
procedure division.
    compute n = max(8,9)
    display n
    goback.
''', kind="ok", new="OUT:9\n", today="OUT:9\n", note="functionWithoutKeyword argument place")
tf(id="STF-549", table="strings-dialects.tsv", situation='managed method argument INVOKE OO "m1" USING 8,9: a comma between digits separates the two arguments',
   expected="shown: SEEN / END", source="GUID-B798A606 (VC 9.0 ja); HRLHLHCLANU904 (VC 11.0 ja)", ways="run yes compiled yes java yes", test=COMMA_TEST, state="ok",
   program='''$SET OOCTRL(+W)
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
CLASS-CONTROL.
 K IS CLASS "K".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 OO OBJECT REFERENCE.
PROCEDURE DIVISION.
INVOKE K "new" RETURNING OO
INVOKE OO "m1" USING 8,9
DISPLAY "END" STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
CLASS-ID. K INHERITS FROM Base.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
CLASS-CONTROL.
 K IS CLASS "K"
 Base IS CLASS "base".
IDENTIFICATION DIVISION.
OBJECT.
DATA DIVISION.
OBJECT-STORAGE SECTION.
01 D PIC 9 VALUE 0.
PROCEDURE DIVISION.
IDENTIFICATION DIVISION.
METHOD-ID. "m1".
PROCEDURE DIVISION.
DISPLAY "SEEN"
GOBACK.
END METHOD "m1".
END OBJECT.
END CLASS K.
''', kind="ok", new="OUT:SEEN\nEND\n", today="REFUSED:not supported: 8,9", note="managed argument place; control is the spaced form (CTL-379 shape)")
tf(id="STF-550", table="strings-dialects.tsv", situation='tableContents: SET T TO TABLE OF (1,2): a comma between digits separates the two arguments',
   expected='refused with "is not an object reference, NULL or SELF", nothing shown', source="GUID-B798A606 (VC 9.0 ja); HRLHLHCLANU904 (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='''identification division.
program-id. p550.
data division.
working-storage section.
01 t usage object reference.
procedure division.
    set t to table of (1,2)
    goback.
''', kind="refused", new="REFUSED:is not an object reference, NULL or SELF", today="REFUSED:not understood: of (1,2)", note="tableContents argument place; spaced control gives the same refusal")
tf(id="STF-551", table="strings-dialects.tsv", situation='index: SET N TO LENGTH OF L[1,2]: a comma between digits separates the two arguments',
   expected='refused with "not supported: L[", nothing shown', source="GUID-B798A606 (VC 9.0 ja); HRLHLHCLANU904 (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='''identification division.
program-id. p551.
data division.
working-storage section.
01 l usage object reference.
01 n pic 9.
procedure division.
    set n to length of l[1,2]
    goback.
''', kind="refused", new="REFUSED:not supported: L[", today="REFUSED:not understood: n to length of l[1,2]", note="index argument place; spaced control gives not supported: L[1, 2]")
tf(id="STF-552", table="strings-dialects.tsv", situation='contentValues: SET CONTENT OF L TO (8,9): a comma between digits separates the two arguments',
   expected='refused with "is not an object reference, NULL or SELF", nothing shown', source="GUID-B798A606 (VC 9.0 ja); HRLHLHCLANU904 (VC 11.0 ja)", ways=S_OK, test=COMMA_TEST, state="ok",
   program='''identification division.
program-id. p552.
data division.
working-storage section.
01 l usage object reference.
procedure division.
    set content of l to (8,9)
    goback.
''', kind="refused", new="REFUSED:is not an object reference, NULL or SELF", today="REFUSED:not understood: content of l to (8,9)", note="contentValues argument place; spaced control gives the same refusal")

tf(id="MUF-669", table="mf-user-functions.tsv", situation='bare content-of(x) as argument of F at IBM:6.4: no functions of the user here, so it is a subscripted name',
   expected='refused with "CONTENT-OF is not defined", nothing shown',
   source="SC27-8713-03 p. 537 (IBM 6.4)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, ITEMS_9, "    move f (content-of (x)) to z\n    display z x", "m669"), dialect="IBM:6.4", kind="refused",
   new="REFUSED:CONTENT-OF is not defined",
   today="REFUSED:CONTENT-OF is not defined", note="IBM 6.4 has FUNCTION CONTENT-OF (STF-524), not the bare form; functions of the user are Micro Focus only")
tf(id="MUF-670", table="mf-user-functions.tsv", situation='bare content-of(x) as argument of F in GnuCOBOL: no functions of the user here, so it is a subscripted name',
   expected='refused with "CONTENT-OF is not defined", nothing shown',
   source="GUID-75E60AA5 (VC 9.0 ja)", ways=MUF_OK, test=MUF_TEST, state="ok",
   program=muf_f(F_ADD, ITEMS_9, "    move f (content-of (x)) to z\n    display z x", "m670"), dialect="GC", rules="GC", kind="refused",
   new="REFUSED:CONTENT-OF is not defined",
   today="REFUSED:CONTENT-OF is not defined", note="GnuCOBOL refuses FUNCTION CONTENT-OF (STF-538) and reads the bare form as a name")
