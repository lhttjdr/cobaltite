"""Which constructor makes a text is written here as the whole form of the text (fullmatch): the model stands for "made there", not for a search of words.
The rule of design/exit-status.md as a model, run against the rows: rule-model.py > rule-against-rows.log.
Texts are those which today's binary told (today.log, today3.log, the trial log of the study), or of the tests named."""
import re
MADE={"not_a_number":r"\w+ does not have a valid number in it, but X\"[0-9A-F]+\"( \(error 163.*)?|'.*' is not a number \(error 163.*",
"occurrence":r"a subscript of \w+ is \d+, and has to be from 1 to \d+","no_program":r"there is no program \"[^\"]*\"","file status":r"(opening|closing|reading|writing|rewriting) \w+ \(.*\) failed with the status \S+",
"missing_parameter":r"\w+ is used, but the program was called without it","too_deep":r"PERFORM (or CALL )?nested too deeply: .*\(error 154\)","no_room_for_call":r"\w+ is called again before it came back, and there is no room .*",
"DivisionByZero":r"division by zero","called_again":r"\w+ is called again before it came back, but it is not RECURSIVE","beyond_parameter":r"\w+ goes up to byte \d+, but (the program was called with something of|there are only) \d+ bytes.*","reference_part":r"\w+\(\d+:\d+\) is not within its \d+ characters",
"not_closed_text":r"\w+ could not be written","io::Error":r"No space left on device \(os error 28\)|what the program displays could not be written"}
def made(t): return next((k for k,v in MADE.items() if re.fullmatch(v,t)),None)
def status(mf,entered,rules_windows,host_windows,t):
    if not mf or not entered or not made(t): return 3
    return 32 if (host_windows if rules_windows is None else rules_windows) else 255
N='N does not have a valid number in it, but X"312032" (error 163, COBRT163: the characters of a numeric item do not agree with its picture)'
C='there is no program "NOSUCH"'; NF='F could not be written'; DEV='No space left on device (os error 28)'
P='not supported: closing the file F, whose command false, which has done its work and does it again when the program is run again, ended with the exit code 1 (UFI020 unspecified.files.pipe'
# row, micro focus first, entered, platform of the rules (windows), host windows, text, expected
T=[(1,1,1,False,False,N,255),(2,1,1,True,False,N,32),(3,1,1,None,False,N,255),(3,1,1,None,True,N,32),(2,1,1,False,True,N,255),(4,0,1,None,False,N,3),(4,0,1,None,True,N,3),
(5,1,1,False,False,C,255),(7,1,1,False,False,'there is no program "not supported"',255),(8,1,1,False,False,'a subscript of E is 5, and has to be from 1 to 3',255),
(9,1,1,False,False,'opening F (nofile.dat) failed with the status 35',255),(11,1,1,False,False,'Q is used, but the program was called without it',255),
(12,1,1,False,False,'PERFORM nested too deeply: 10000000 of them have not come back; a GO TO out of the range of a PERFORM leaves it active (error 154)',255),
(12,1,1,False,False,'PERFORM or CALL nested too deeply: the stack of the Java machine is full; a GO TO out of the range of a PERFORM leaves it active (error 154)',255),
(13,1,1,False,False,'RECU is called again before it came back, and there is no room for one more call: too many of them have not come back',255),(14,1,1,False,False,N,255),
(18,1,1,False,False,'not supported: CALL "CBL_ERROR_PROC", a routine of the Micro Focus library (HRCLRHCALL1U, Enterprise Developer 11.0), which Cobaltite does not have.',3),
(19,1,1,False,False,'not supported: division by zero without ON SIZE ERROR, whose result is undefined with this CHECKDIV or NOCHECKDIV of Micro Focus',3),
(20,1,1,False,False,'not yet: this MOVE to A, as moving alphanumeric data to an external floating-point item is not yet done (HRLHLHPDFA02)',3),
(21,1,1,False,False,'not supported: reading a COMP-3 item whose first half byte, which none of its digits uses, is 9 and not zero (UAR020 unspecified.arithmetic.unused-half-byte-mf',3),
(22,1,1,False,False,'V is used, but ACCEPT ... FROM ENVIRONMENT left it undefined, as the environment variable was not there (HRLHLHPDF801)',3),
(23,1,1,False,False,'FIRST-FOUR is used, but what is in it is not known, as it comes from SQLERRD(5) (USQ118 unspecified.sql.x',3),
(24,1,1,False,False,'P is called, but it has the address that SET ... TO ENTRY gave for "MQCONN", a routine of the run-time system, which no pointer can call in Cobaltite',3),
(25,1,1,False,False,'a subscript of E is 50, and has to be from 1 to 3: with NOBOUND it reaches what is in the same record, and what is outside of that is not known (HRCDRHCDIR1I)',3),
(26,1,1,False,False,'the program needs its arguments, but there is no `arguments` in the description of the input',3),
(27,1,1,False,False,'there is no program "NOSUCH", and nothing about it in the description of the input',3),
(28,1,0,False,False,'EXEC SQL is only executed with a description of the input, which has what it gives',3),(29,1,0,False,False,'EXEC CICS is only executed with a description of the input, which has what it gives',3),
(30,1,0,False,False,'C1 needs a message control system: --mcs, or `communication` in the description of the input',3),(31,1,0,False,False,'not supported: RC after GIVING as the status of the run (UCA041',3),
(32,1,0,False,False,'RETU gives back R with RETURNING, so it has to be called by another program',3),(33,1,0,False,False,'not supported: the line "WRITETHRU=on" of the file handler configuration file extfh.cfg',3),
(34,1,1,False,False,N,255),(35,0,1,None,False,N,3),(36,1,1,False,False,C,255),(37,1,1,False,False,DEV,255),(38,1,1,False,False,DEV,255),
(39,1,1,False,False,'what the program displays could not be written',255),(40,0,1,None,False,DEV,3),(41,1,1,False,False,NF,255),(42,1,1,False,False,P,3),(43,1,1,False,False,'there is no program "NOT-THERE"',255),
(44,1,1,True,False,N,32),(44,1,1,False,False,N,255),(45,1,0,False,False,'EXEC SQL is only executed with a description of the input',3),(46,1,1,False,False,NF,255),
(48,1,1,False,False,'reading F: the command touch started; it has written nothing for 2 seconds, the longest time which COBALTITE_PIPE_WAIT allows',3),(50,1,1,False,False,N,255),
(51,1,1,False,False,'not supported: MOVE with P and Q, which share storage',3),(51,1,1,False,False,'internal error: a sign to be made valid in the source of a MOVE whose place an earlier target can change',3),
(51,1,1,False,False,'a class condition for P, a group which has the length 0 (UDT060 unspecified.data.x, unknown: which it is is not settled by the manuals',3),
(51,1,1,False,False,'EIBTRMID uses EIBTRMID, so the description of the input needs cics.terminal',3),(51,1,1,False,False,'PAGING needs `cics.paging` in the description, with the codes of CSPG: SEND PAGE',3),
(51,1,1,False,False,'ADDRESS OF PROGRAM sub, which finds the program sub only if its name is sub and not SUB, and no page tells what NOCASE does then',3),
(51,1,1,False,False,'the description of the input has no answer for insert into x',3),
(54,1,1,False,False,'opening F (undefined.dat) failed with the status 35',255),(54,1,1,False,False,'opening F (Cobaltite.dat) failed with the status 35',255),(54,1,1,False,False,'opening F (not supported: x.dat) failed with the status 35',255),
(55,1,1,False,False,"'undefined' is not a number (error 163, COBRT163: the characters of a numeric item do not agree with its picture)",255),(55,1,1,False,False,"'not known' is not a number (error 163",255),(55,1,1,False,False,'N does not have a valid number in it, but X"756E646566696E6564" (error 163',255),
(56,1,1,False,False,'an intermediate result has too many digits',3),(56,1,1,False,False,'a number has more than 38 digits',3),(66,1,1,False,False,'there is no class "colrdlg" in this run: of the class library only Base are executed',3),(67,1,1,False,False,'P(3:3) is not within its 3 characters',255),(67,1,1,False,False,'the program in P is called, but it is NULL',3),(67,1,1,False,False,'-5 is not a valid argument of the function',3),(67,1,1,False,False,'this power has no value',3),(67,1,1,False,False,'the number of occurrences in G is 9, and has to be from 0 to 3',3),(67,1,1,False,False,'CANB is cancelled before it came back',3),(67,1,1,False,False,'the EXTERNAL record E has 7 bytes in EXTB, but 3 bytes in the program before',3),
(68,1,1,False,False,'division by zero',255),(69,1,1,False,False,'ACTB is called again before it came back, but it is not RECURSIVE',255),(70,1,1,False,False,'L goes up to byte 9, but the program was called with something of 3 bytes',255),(71,1,1,False,False,'rewriting F (out.dat) failed with the status 43',255),(72,1,1,False,False,DEV,255),
(59,1,1,False,False,NF,255),(60,1,1,False,False,P,3),(61,1,1,False,False,N,255),(61,0,1,None,False,N,3),
(62,1,1,False,False,'L is used, but the program was called without it',255),(64,1,1,False,False,'a class condition for P (UDT060 unspecified.data',3)]
bad=0
for r,mf,en,rw,hw,t,want in T:
    got=status(mf,en,rw,hw,t); bad+=got!=want
    print(f"EXS-{r:03} {'right' if got==want else 'WRONG'} mf={mf} entered={en} rules-windows={rw} host-windows={hw} -> {got} (made by: {made(t)}) {t[:90]}")
print('wrong:',bad)
print('\ncontrols: one condition dropped, the rows which turn wrong')
def drop(name,f): print(f"  {name}:",sorted({f'EXS-{r:03}' for r,mf,en,rw,hw,t,want in T if f(mf,en,rw,hw,t)!=want}))
drop('Micro Focus',lambda m,e,r,h,t:status(1,e,r,h,t)); drop('entered',lambda m,e,r,h,t:status(m,1,r,h,t)); drop('platform of the rules',lambda m,e,r,h,t:status(m,e,None,h,t)); drop('platform of the host',lambda m,e,r,h,t:status(m,e,r,False,t))
keep=MADE
for w in keep: MADE={k:v for k,v in keep.items() if k!=w}; drop('constructor '+w,lambda m,e,r,h,t:status(m,e,r,h,t))
MADE=keep
print('\nnot run in the model: EXS-006, 010, 015, 016, 017 (no error; today.log), 047 (today-test.log: exit 1 and a document in the three ways), 049, 052, 053, 057, 058 (return1 in today-return.log: 255), 065 (about a command, a list and the guide)')
