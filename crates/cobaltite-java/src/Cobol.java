import java.io.IOException;
import java.io.UncheckedIOException;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.MathContext;
import java.math.RoundingMode;
import java.time.Clock;
import java.time.LocalDate;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.time.temporal.ChronoUnit;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.NoSuchElementException;
import java.util.function.DoubleFunction;
import java.util.function.Function;
import java.util.function.IntFunction;
import java.util.function.LongFunction;
import java.util.function.Supplier;
import java.util.stream.Collectors;

/**
 * What COBOL does differently from Java, for programs which were made from COBOL.
 *
 * <p>Text has no spaces at its end in Java. In COBOL it fills its field with them; methods which need to know get the
 * size of the field.
 */
final class Cobol {

    private Cobol() {
    }

    // -- what an exception leaves, for coverage -------------------------------

    /** An exception without a stack trace of its own, which notes the lines on the stack where it is made ({@link Left#here}). */
    interface Noted {
    }

    /**
     * The lines of the translated classes which an exception left, for `cobaltite coverage jacoco` (design/coverage.md, "The record"): JaCoCo does not
     * tell them from lines which were not executed. Only in a run with the property cobaltite.record, the file to which they are appended.
     */
    static final class Left {
        /** The first line of the file. */
        private static final String HEADER = "cobaltite record 1";
        private static final String FILE = System.getProperty("cobaltite.record");
        private static final long START = System.currentTimeMillis();
        /** Whether each class was made from COBOL, and those which were loaded or on the stack. */
        private static final java.util.Map<Class<?>, Boolean> TRANSLATED = new java.util.HashMap<>();
        private static final java.util.Set<Class<?>> CLASSES = new java.util.LinkedHashSet<>();
        private static final java.util.Set<String> LINES = new java.util.LinkedHashSet<>();
        /** Why the record is not whole, the first reason. */
        private static String why;
        /** The run came to its end: what follows is only its exit. */
        private static volatile boolean isEnded;

        private Left() {
        }

        /**
         * When the runtime is loaded: by the first statement of `main`, or by a static block of the class with it, which is made before.
         */
        private static void start() {
            if (FILE == null) {
                return;
            }
            StackWalker.StackFrame[] first = new StackWalker.StackFrame[1];
            walker().forEach(f -> first[0] = f);
            if (first[0] == null || !isStart(first[0].getDeclaringClass(), first[0].getMethodName())) {
                why = "other-main";
            } else if (isTranslated(first[0].getDeclaringClass())) {
                CLASSES.add(first[0].getDeclaringClass());
            }
            if (Thread.getDefaultUncaughtExceptionHandler() == null) {
                // As the JVM tells it.
                Thread.setDefaultUncaughtExceptionHandler((thread, e) -> {
                    of(e);
                    System.err.print("Exception in thread \"" + thread.getName() + "\" ");
                    e.printStackTrace();
                });
            }
            Runtime.getRuntime().addShutdownHook(new Thread(Left::write));
        }

        /** Whether this method at the bottom of the stack starts a program as cobaltite writes it, or a test case of a suite. */
        private static boolean isStart(Class<?> c, String method) {
            if (c.getName().equals("CobaltiteUnitTest")) {
                return method.equals("main");
            }
            if (!isTranslated(c) || !method.equals("main") && !(method.equals("<clinit>") && isStarted(c))) {
                return false;
            }
            try {
                c.getDeclaredMethod("main", String[].class);
                return true;
            } catch (NoSuchMethodException e) {
                return false;
            }
        }

        /**
         * Whether the command line of the JVM names this class. Its static block at the bottom of the stack does not tell it: the JVM makes a class
         * also before the `main` of one which extends it, and that `main` can take an exception.
         */
        private static boolean isStarted(Class<?> c) {
            return System.getProperty("sun.java.command", "").split(" ", 2)[0].equals(c.getName());
        }

        private static StackWalker walker() {
            return StackWalker.getInstance(StackWalker.Option.RETAIN_CLASS_REFERENCE);
        }

        /** The object of the program of this class is made. */
        static void loaded(String program) {
            if (FILE != null) {
                synchronized (Left.class) {
                    named(program);
                }
            }
        }

        /** The run comes to its end. */
        static void ends() {
            isEnded = true;
        }

        /** The lines on the stack are executed, and an exception leaves some of them. */
        static void here() {
            if (FILE != null) {
                noteHere();
            }
        }

        private static synchronized void noteHere() {
            walker().forEach(f -> executed(f.getDeclaringClass(), f.getLineNumber()));
        }

        /** The lines on the stack when this error was made. */
        static void of(Throwable error) {
            if (FILE != null) {
                note(error);
            }
        }

        private static synchronized void note(Throwable error) {
            for (Throwable e = error; e != null; e = e.getCause()) {
                // The stack or the memory is full: the JVM gives such an error 32 frames at most or none, whatever is set, and there may be no
                // memory to note more.
                if (e instanceof java.lang.VirtualMachineError) {
                    because("full");
                    return;
                }
            }
            long depth = depth();
            for (Throwable e = error; e != null; e = e.getCause()) {
                StackTraceElement[] trace = e.getStackTrace();
                // One which is checked stays within the runtime.
                boolean isUnchecked = e instanceof RuntimeException || e instanceof java.lang.Error;
                if (trace.length == 0 && isUnchecked && !(e instanceof Noted)) {
                    because("no-trace");
                } else if (depth < 0 || depth > 0 && trace.length >= depth) {
                    because("cut");
                }
                for (StackTraceElement f : trace) {
                    Class<?> c = named(f.getClassName());
                    if (c != null) {
                        executed(c, f.getLineNumber());
                    }
                }
            }
        }

        private static void because(String reason) {
            why = why == null ? reason : why;
        }

        /** The class of this name if it was made from COBOL, which is then noted. */
        private static Class<?> named(String name) {
            try {
                Class<?> c = Class.forName(name, false, Cobol.class.getClassLoader());
                if (isTranslated(c)) {
                    CLASSES.add(c);
                    return c;
                }
            } catch (ClassNotFoundException | LinkageError e) {
                // One of another loader is none of these.
            }
            return null;
        }

        private static void executed(Class<?> c, int line) {
            if (line > 0 && isTranslated(c)) {
                CLASSES.add(c);
                LINES.add(c.getName() + " " + line);
            }
        }

        /** Whether it, or the class around it, has the lines of COBOL. */
        private static boolean isTranslated(Class<?> c) {
            Boolean known = TRANSLATED.get(c);
            if (known == null) {
                Class<?> outer = c;
                while (outer.getEnclosingClass() != null) {
                    outer = outer.getEnclosingClass();
                }
                try {
                    outer.getDeclaredField("COBOL_LINES");
                    known = true;
                } catch (NoSuchFieldException e) {
                    known = false;
                }
                TRANSLATED.put(c, known);
            }
            return known;
        }

        /** The most frames of a stack trace; 0 for all, less if it is not told. */
        private static long depth() {
            try {
                return Long.parseLong(java.lang.management.ManagementFactory.getPlatformMXBean(com.sun.management.HotSpotDiagnosticMXBean.class)
                        .getVMOption("MaxJavaStackTraceDepth").getValue());
            } catch (RuntimeException | LinkageError e) {
                return -1;
            }
        }

        /** The id of the session in which JaCoCo counts, or null without its agent. */
        private static String session() {
            try {
                Object agent = Class.forName("org.jacoco.agent.rt.RT").getMethod("getAgent").invoke(null);
                return (String) Class.forName("org.jacoco.agent.rt.IAgent").getMethod("getSessionId").invoke(agent);
            } catch (ReflectiveOperationException | RuntimeException | LinkageError e) {
                return null;
            }
        }

        /** Whether the agent writes its counts once, as the JVM ends. */
        private static boolean isWrittenAtTheEnd() {
            try {
                for (String argument : java.lang.management.ManagementFactory.getRuntimeMXBean().getInputArguments()) {
                    String jar = argument.split("=", 2)[0];
                    if (argument.startsWith("-javaagent:") && jar.substring(jar.lastIndexOf('/') + 1).contains("jacoco")) {
                        List<String> options = List.of((argument + "=").split("=", 2)[1].replaceAll("=$", "").split(","));
                        return options.stream().noneMatch(o -> o.startsWith("output=") && !o.equals("output=file") || o.equals("jmx=true"));
                    }
                }
            } catch (RuntimeException | LinkageError e) {
                // It is not known.
            }
            return false;
        }

        /** Whether a program still runs: the JVM is ended from outside. */
        private static boolean isRunning() {
            for (var one : Thread.getAllStackTraces().entrySet()) {
                if (one.getKey() != Thread.currentThread()) {
                    for (StackTraceElement f : one.getValue()) {
                        if (named(f.getClassName()) != null) {
                            return true;
                        }
                    }
                }
            }
            return false;
        }

        private static synchronized void write() {
            if (!isEnded && isRunning()) {
                because("running");
            }
            String session = session();
            if (session != null && !isWrittenAtTheEnd()) {
                because("dumped");
            }
            StringBuilder out = new StringBuilder("run " + (session == null ? "-" : session.replaceAll("\\s", "_")) + " " + (why == null ? "whole" : why) + " " + START + " " + System.currentTimeMillis() + "\n");
            for (Class<?> c : CLASSES.toArray(new Class<?>[0])) {
                tell(c, out);
            }
            LINES.forEach(l -> out.append("at ").append(l).append('\n'));
            append(out.toString());
        }

        /** A class, and those in it, which have a program each or its data. */
        private static void tell(Class<?> c, StringBuilder out) {
            String hash = "-";
            boolean isMeasured = false;
            try (java.io.InputStream in = c.getResourceAsStream(c.getName().substring(c.getName().lastIndexOf('.') + 1) + ".class")) {
                if (in != null) {
                    hash = java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(in.readAllBytes()));
                }
                isMeasured = Arrays.stream(c.getDeclaredMethods()).anyMatch(m -> m.getName().equals("$jacocoInit"));
            } catch (IOException | java.security.NoSuchAlgorithmException | LinkageError e) {
                hash = "-";
            }
            String line = "loaded " + c.getName() + " " + hash + (isMeasured ? " measured\n" : " left-out\n");
            if (out.indexOf(line) < 0) {
                out.append(line);
            }
            for (Class<?> inner : c.getDeclaredClasses()) {
                tell(inner, out);
            }
        }

        private static void append(String text) {
            var options = java.util.EnumSet.of(java.nio.file.StandardOpenOption.CREATE, java.nio.file.StandardOpenOption.READ, java.nio.file.StandardOpenOption.WRITE);
            try (var channel = java.nio.channels.FileChannel.open(java.nio.file.Path.of(FILE), options)) {
                var lock = channel.lock();
                try {
                    byte[] header = (HEADER + "\n").getBytes(java.nio.charset.StandardCharsets.UTF_8);
                    java.nio.ByteBuffer first = java.nio.ByteBuffer.allocate(header.length);
                    while (first.hasRemaining() && channel.read(first, first.position()) >= 0) {
                        // Until it is full.
                    }
                    if (first.position() > 0 && !Arrays.equals(first.array(), header)) {
                        System.err.println(FILE + ": not a record of cobaltite, so it was left as it is, and what exceptions left was not written");
                        return;
                    }
                    java.nio.ByteBuffer all = java.nio.ByteBuffer.wrap(((first.position() == 0 ? HEADER + "\n" : "") + text).getBytes(java.nio.charset.StandardCharsets.UTF_8));
                    long at = channel.size();
                    while (all.hasRemaining()) {
                        at += channel.write(all, at);
                    }
                } finally {
                    lock.release();
                }
            } catch (IOException | RuntimeException e) {
                System.err.println(FILE + ": " + e);
            }
        }
    }

    static {
        Left.start();
    }

    /** Ends the run from anywhere in it. */
    static final class StopRun extends RuntimeException implements Noted {
        private static final long serialVersionUID = 1L;

        /**
         * What the system gets: the RETURN-CODE of the program which ends the run, or [MF] what GIVING of its STOP RUN
         * gives instead (HRLHLHPDFC06).
         */
        final int code;
        /** The class library ended the run, which does not know the program that called it. */
        private final boolean isOfLibrary;

        /** Of a program whose RETURN-CODE is 0. */
        StopRun() {
            this(0);
        }

        StopRun(int code) {
            this(code, false);
        }

        private StopRun(int code, boolean isOfLibrary) {
            super("STOP RUN", null, false, false);
            Left.here();
            this.code = code;
            this.isOfLibrary = isOfLibrary;
        }

        static StopRun ofLibrary() {
            return new StopRun(0, true);
        }

        /** The same in a program which called the class library: it is the one which ends the run, with this RETURN-CODE. */
        StopRun in(int returnCode) {
            return isOfLibrary ? new StopRun(returnCode) : this;
        }
    }

    /** The code of the last run which ended, where {@link #exits} is false. */
    static int ended;

    /** The end of a run: the system gets this code. */
    static void ends(int code) {
        Left.ends();
        ended = code;
        if (exits && code != 0) {
            System.exit(code);
        }
    }

    /** Goes back to the program which called this one. */
    static final class GoBack extends RuntimeException implements Noted {
        private static final long serialVersionUID = 1L;

        GoBack() {
            super("GOBACK", null, false, false);
            Left.here();
        }
    }

    // -- PERFORM -------------------------------------------------------------

    /**
     * [MF] The PERFORMs of a program with PERFORM-TYPE"OSVS", "RM" and those like them which have not come back, in the order in which they
     * were executed (HRCDRHCDIR53): one comes back at the end of its range also if others within it did not. The same as in the interpreter.
     */
    static final class Performs {
        /** One which has not come back: which PERFORM it is, and the procedure at whose end it does. */
        static final class Active {
            private final int by;
            private final int last;
            /** One further out came back before it, or its program did: there is no way back to where it was executed. */
            private boolean isGone;

            private Active(int by, int last) {
                this.by = by;
                this.last = last;
            }
        }

        /** Control goes back to a PERFORM which others are within. */
        static final class ComesBack extends RuntimeException implements Noted {
            private static final long serialVersionUID = 1L;

            final transient Active to;

            private ComesBack(Active to) {
                super("PERFORM", null, false, false);
                Left.here();
                this.to = to;
            }
        }

        private final int depth;
        private final boolean isSticky;
        /** Each section and its last paragraph, if their ends are the same place. */
        private final int[] samePlaces;
        private java.util.ArrayList<Active> active = new java.util.ArrayList<>();
        /** Those of the calls of the program which wait for this one. */
        private final java.util.ArrayDeque<java.util.ArrayList<Active>> waiting = new java.util.ArrayDeque<>();
        /** STICKY-PERFORM: those which the last call left (HRCDRHCDIR6T). */
        private java.util.ArrayList<Active> left = new java.util.ArrayList<>();

        Performs(int depth, boolean isSticky, int[] samePlaces) {
            this.depth = depth;
            this.isSticky = isSticky;
            this.samePlaces = samePlaces;
        }

        /** The program starts. */
        void enter() {
            waiting.push(active);
            active = left;
            left = new java.util.ArrayList<>();
        }

        /** The program has come back. */
        void leave() {
            if (isSticky) {
                active.forEach(a -> a.isGone = true);
                left = active;
            }
            active = waiting.pop();
        }

        /** A PERFORM is executed, unless no manual tells where it would come back. */
        Active start(int by, int last) {
            int same = 0;
            for (Active a : active) {
                if (a.by == by) {
                    throw new IllegalStateException("not supported: a PERFORM which is executed again before it came back, with PERFORM-TYPE other than \"MF\": the manuals do not tell where it then comes back to");
                }
                if (isSamePlace(a.last, last)) same++;
            }
            if (same >= depth) {
                throw new IllegalStateException("not supported: more PERFORMs which end at the same place than the " + depth + " which PERFORM-TYPE lets come back");
            }
            Active started = new Active(by, last);
            active.add(started);
            return started;
        }

        /**
         * At the end of these procedures, the inner one first: whether `mine` comes back, which is null for the program itself. The last
         * one which ends there does; if that is another one, control goes to it.
         */
        boolean comesBack(Active mine, int[] ends) {
            for (int end : ends) {
                for (int i = active.size() - 1; i >= 0; i--) {
                    Active back = active.get(i);
                    if (!isSamePlace(back.last, end)) continue;
                    if (back.isGone) {
                        throw new IllegalStateException("not supported in Java: a PERFORM which comes back after the one it was executed in, with PERFORM-TYPE other than \"MF\"");
                    }
                    active.remove(i);
                    if (back == mine) return true;
                    // Those executed after it are within it, and are left with it.
                    for (Active a : active.subList(i, active.size())) a.isGone = true;
                    throw new ComesBack(back);
                }
            }
            return false;
        }

        private boolean isSamePlace(int a, int b) {
            if (a == b) return true;
            for (int i = 0; i < samePlaces.length; i += 2) {
                if (samePlaces[i] == a && samePlaces[i + 1] == b || samePlaces[i] == b && samePlaces[i + 1] == a) return true;
            }
            return false;
        }
    }

    /**
     * [GC] The PERFORMs of a program which have not come back, each by the paragraph or section which its range ends
     * with, where the end of any of them comes back: the last of those which end there does, and those which were
     * executed after it are ended (measured with cobc 3.2 -std=ibm and -std=mvs).
     */
    static final class AnyEnd {
        private int[] lasts = new int[16];
        private int count;
        private boolean leavesParagraph;

        /** A PERFORM which comes back at the end of {@code last}: gives its number. */
        int start(int last) {
            if (count == lasts.length) {
                lasts = java.util.Arrays.copyOf(lasts, 2 * count);
            }
            lasts[count] = last;
            return count++;
        }

        /** It came back, or was ended, and so are those after it. */
        void end(int number) {
            count = number;
        }

        /** EXIT SECTION: control does not come to the end of the last paragraph of the section, but to that of the section. */
        void leaveParagraph() {
            leavesParagraph = true;
        }

        /** The number of the PERFORM which comes back at the end of a paragraph, or then at that of its section; -1 for none. */
        int ended(int paragraph, int section) {
            int ended = leavesParagraph ? -1 : last(paragraph);
            leavesParagraph = false;
            return ended >= 0 ? ended : last(section);
        }

        private int last(int procedure) {
            int i = procedure < 0 ? -1 : count - 1;
            while (i >= 0 && lasts[i] != procedure) {
                i--;
            }
            return i;
        }

        /** What this call of a recursive program has, before another one, which has none. */
        Object saved() {
            AnyEnd own = new AnyEnd();
            int[] none = own.lasts;
            own.lasts = lasts;
            own.count = count;
            lasts = none;
            count = 0;
            return own;
        }

        void restore(Object saved) {
            AnyEnd own = (AnyEnd) saved;
            lasts = own.lasts;
            count = own.count;
        }
    }

    /** Control came to where the PERFORM with this number ends, which comes back: those which were executed after it are ended. */
    static final class CameBack extends RuntimeException implements Noted {
        private static final long serialVersionUID = 1L;

        final int at;

        CameBack(int at) {
            super("the end of another PERFORM", null, false, false);
            Left.here();
            this.at = at;
        }
    }

    // -- errors -------------------------------------------------------------

    /** Why a file which the program left open was not closed well, at its end or at CANCEL: `not_closed_text` of cobaltite-runtime, or UFI020. It is told without a place. */
    static final class NotClosed extends RuntimeException {
        private static final long serialVersionUID = 1L;

        NotClosed(String why) {
            super(why);
        }
    }

    /** An error which happened at another place than the code which finds it. */
    private static final class At extends IllegalStateException {
        private static final long serialVersionUID = 1L;

        /** "file:line:column", or null if it is not known. */
        final String place;

        At(String place, String text) {
            super(text);
            this.place = place;
        }
    }

    /** The error of a CALL which gets something which does not fit from a program that was left at `place`. */
    static RuntimeException at(String place, String text) {
        return new At(place, text);
    }

    /** The error of a CALL without GIVING, whose RETURN-CODE gets bytes which are no number, as the interpreter tells it. */
    static RuntimeException notGiven(String bytes, String name, String place) {
        StringBuilder hex = new StringBuilder();
        bytes.chars().forEach(c -> hex.append(String.format("%02X", c)));
        return error(at(place, name + " does not have a valid number in it, but X\"" + hex + "\"" + error163()));
    }

    /** Whether a run-time error ends the JVM, as when a program runs alone; not when several run in one. */
    static boolean exits = true;

    /** A run-time error, told as `cobaltite run` tells it, when the JVM goes on. */
    static final class Failed extends RuntimeException implements Noted {
        private static final long serialVersionUID = 1L;

        Failed(String text) {
            super(text, null, false, false);
            Left.here();
        }

        @Override
        public String toString() {
            return getMessage();
        }
    }

    /**
     * Where an error happened in COBOL, as the interpreter tells it: "file:line:column: ", from
     * COBOL_LINES of the class of the innermost code of a program; "" if that is not known.
     */
    static String where(Throwable e) {
        if (e instanceof At at && at.place != null) {
            return at.place + ": ";
        }
        String line = lineOf(e);
        return line.isEmpty() ? "" : line.substring(line.indexOf(' ') + 1) + ": ";
    }

    /** A parameter of the first program is used, which was called without it. */
    static final class CalledWithout extends IllegalStateException {
        private static final long serialVersionUID = 1;

        CalledWithout(String name) {
            super(name + " is used, but the program was called without it");
        }
    }

    /**
     * The number which the system gets where a run-time error ends the run: 255 for Micro Focus, 32 on Windows (emrunt, 4.2.6, Server
     * Express 2.0), once its first program is entered; for the others 3, as for what is not supported (design/exit-status.md).
     */
    private static int runTimeError = 3;

    /** An exception of a class which takes no suppressed ones: {@link #error} marks it so. */
    interface Marked {
        void mark();

        boolean isMarked();
    }

    /** What marks a run-time error, see {@link #error}. */
    private static final Throwable ERROR = new Throwable("a run-time error of the program", null, false, false) {
        private static final long serialVersionUID = 1L;
    };

    /**
     * The first program of the run, which is of Micro Focus, is entered: what failed before executed nothing. {@code windows} is the
     * platform of its rules, null for that of the system.
     */
    static void entersFirst(Boolean windows) {
        boolean isWindows = windows != null ? windows : System.getProperty("os.name").startsWith("Windows");
        runTimeError = isWindows ? 32 : 255;
    }

    /** A run-time error of the program, as `end_of_run::error` of cobaltite-runtime: whatever is thrown without it ends the run with 3. */
    static <E extends RuntimeException> E error(E e) {
        if (e instanceof Marked marked) {
            marked.mark();
        } else {
            e.addSuppressed(ERROR);
        }
        return e;
    }

    /** An error with this text, which begins with that of `first`: a run-time error if that is one. */
    static RuntimeException as(RuntimeException first, String text) {
        RuntimeException all = new IllegalStateException(text);
        return isMarked(first) ? error(all) : all;
    }

    private static boolean isMarked(RuntimeException e) {
        return e instanceof Marked marked ? marked.isMarked() : java.util.Arrays.asList(e.getSuppressed()).contains(ERROR);
    }

    /** The number for the system of a run which ends with this error: of one which {@link #error} marked, or which Java itself found in the program. */
    static int status(RuntimeException e) {
        // `Fault::DivisionByZero` where it is told.
        boolean isDivision = e instanceof ArithmeticException && told(e).equals("division by zero");
        return isMarked(e) || isDivision || isOutsideTable(e) ? runTimeError : 3;
    }

    /**
     * Whether a subscript is outside of its table. Java can have found it, in a statement of the program: also one whose item COBOL_SUBSCRIPTS
     * does not have, as that behind RETURNING. What else RDW lets one reach is not supported. With NOBOUND no subscript is checked, so that one
     * ends the run is a limit of ours (`Reach::Assumed` and `Reach::Record` of cobaltite-runtime), but for one which is no integer.
     */
    private static boolean isOutsideTable(RuntimeException e) {
        if (e instanceof OutsideTable outside) {
            return !outside.isInteger || !hasNoBound(e);
        }
        java.util.regex.Matcher index = INDEX.matcher(String.valueOf(e.getMessage()));
        if (!(e instanceof IndexOutOfBoundsException) || !index.matches() || !isOfProgram(e) || lineOf(e).isEmpty()) {
            return false;
        }
        String name = subscripted(e, index.group(2));
        return (name == null || !name.contains(" RDW")) && !hasNoBound(e);
    }

    /** Whether the program in which the error happened has the directive NOBOUND. */
    private static boolean hasNoBound(RuntimeException e) {
        for (StackTraceElement frame : e.getStackTrace()) {
            if (tableOf(frame.getClassName(), "COBOL_LINES") != null) {
                return tableOf(frame.getClassName(), "NOBOUND") != null;
            }
        }
        return false;
    }

    /** What the JVM tells of an index. */
    private static final java.util.regex.Pattern INDEX = java.util.regex.Pattern.compile("Index (-?\\d+) out of bounds for length (\\d+)");

    /** The line of COBOL_LINES for an error, or "": the first line of Java of its statement, and the place. */
    private static String lineOf(Throwable e) {
        for (StackTraceElement frame : e.getStackTrace()) {
            String name = frame.getClassName();
            String[] table = tableOf(name, "COBOL_LINES");
            if (table == null) {
                continue;
            }
            String found = "";
            all:
            for (String part : table) {
                for (String line : part.split("\n")) {
                    int space = line.indexOf(' ');
                    if (Integer.parseInt(line.substring(0, space)) > frame.getLineNumber()) {
                        break all;
                    }
                    found = line;
                }
            }
            // The class library starts a program or method through this one, which has no statement: the one which called the library.
            boolean isNone = found.isEmpty() || found.endsWith(" -");
            if (isNone && frame.getMethodName().equals("enter") && isEntered(name)) continue;
            // A method of the storage checks a subscript for the statement which called it.
            if (isNone && e instanceof IndexOutOfBoundsException && name.indexOf('$') >= 0) continue;
            // So does one which reads or writes a parameter.
            if (isNone && e instanceof CalledWithout) continue;
            return isNone ? "" : found;
        }
        return "";
    }

    /** A table of the class of a program which has the class `name` in it, or null. */
    private static String[] tableOf(String name, String table) {
        int inner = name.indexOf('$');
        try {
            return (String[]) Class.forName(inner < 0 ? name : name.substring(0, inner)).getDeclaredField(table).get(null);
        } catch (ReflectiveOperationException | LinkageError | ClassCastException notOfCobol) {
            return null;
        }
    }

    /**
     * What a run-time error tells: where Java itself found it, in the words of `cobaltite run`. A subscript is counted from 1
     * there, and its item is that of COBOL_SUBSCRIPTS.
     */
    private static String told(RuntimeException e) {
        String text = e.getMessage() == null ? e.toString() : e.getMessage();
        if (e.getClass() == ArithmeticException.class) {
            return switch (text) {
                case "/ by zero", "Division by zero", "Division undefined", "BigInteger divide by zero" -> "division by zero";
                default -> text;
            };
        }
        if (!(e instanceof IndexOutOfBoundsException)) {
            return text;
        }
        java.util.regex.Matcher index = INDEX.matcher(text);
        if (index.matches() && isOfProgram(e)) {
            String name = subscripted(e, index.group(2));
            if (name == null) {
                return text;
            }
            // `WITH_RDW` of lines.rs.
            boolean isWithWord = name.contains(" RDW");
            return "a subscript of " + name.replace(" RDW", "") + " is " + (Long.parseLong(index.group(1)) + 1) + ", and has to be from 1 to " + index.group(2)
                    + (isWithWord ? ": what else RDW lets it reach in the record, and the length before it, is not supported in Java (HRCDRHCDIR95)" : "");
        }
        java.util.regex.Matcher part = java.util.regex.Pattern.compile("(\\(.*\\) is not within )(\\d+ characters)").matcher(text);
        if (part.matches()) {
            String name = subscripted(e, "(" + part.group(2).split(" ")[0]);
            return name == null ? text : name + part.group(1) + "its " + part.group(2);
        }
        return text;
    }

    /** Whether the code of a program found the error, not a method of the runtime, whose own arrays are no tables of COBOL. */
    private static boolean isOfProgram(RuntimeException e) {
        for (StackTraceElement frame : e.getStackTrace()) {
            String name = frame.getClassName();
            if (!name.startsWith("java.") && !name.startsWith("jdk.")) {
                return tableOf(name, "COBOL_LINES") != null;
            }
        }
        return false;
    }

    /** The item which COBOL_SUBSCRIPTS has for this number in the statement of the error, or null. */
    private static String subscripted(RuntimeException e, String number) {
        String line = lineOf(e);
        for (StackTraceElement frame : e.getStackTrace()) {
            if (line.isEmpty() || tableOf(frame.getClassName(), "COBOL_LINES") == null) {
                continue;
            }
            String wanted = line.substring(0, line.indexOf(' ') + 1) + number + " ";
            String[] subscripts = tableOf(frame.getClassName(), "COBOL_SUBSCRIPTS");
            for (String part : subscripts == null ? new String[0] : subscripts) {
                for (String one : part.split("\n")) {
                    if (one.startsWith(wanted)) {
                        return one.substring(wanted.length());
                    }
                }
            }
            return null;
        }
        return null;
    }

    private static boolean isEntered(String name) {
        try {
            return Objects.Entered.class.isAssignableFrom(Class.forName(name));
        } catch (ClassNotFoundException | LinkageError notThere) {
            return false;
        }
    }

    /**
     * The notices of the points of behaviour no manual settles which the run reached and accepted (`note` of
     * cobaltite_rules::unspecified), by their text in the order of the first, each with how often: told on standard error when the
     * run ends, after what the program wrote, as `cobaltite run` tells them ("warning: ... (reached n times)"). One list
     * for all classes of the runtime, as one point can be reached in several of them.
     */
    private static final java.util.Map<String, long[]> REACHED = new java.util.LinkedHashMap<>();

    /** The notice of an accepted point is recorded. */
    static void noted(String text) {
        synchronized (REACHED) {
            if (REACHED.isEmpty()) {
                Runtime.getRuntime().addShutdownHook(new Thread(Cobol::tellReached));
            }
            REACHED.computeIfAbsent(text, k -> new long[1])[0]++;
        }
    }

    private static void tellReached() {
        synchronized (REACHED) {
            System.out.flush();
            REACHED.forEach((text, times) -> System.err.println("warning: " + text + " (reached " + times[0] + " times)"));
            System.err.flush();
        }
    }

    /** Ends the run after an error, as `cobaltite run` does: it is told, and the exit code is that of {@link #status}. */
    static void failed(RuntimeException e) {
        Left.of(e);
        Left.ends();
        String text = (e instanceof NotClosed ? "" : where(e)) + told(e);
        if (!exits) {
            throw new Failed(text);
        }
        System.out.flush();
        System.err.println(text);
        System.exit(status(e));
    }

    /**
     * The same where a program called for the first time fails when its object is made, as the interpreter fails when it
     * loads the program (an EXTERNAL record which it describes longer than a program before): the failure itself is told,
     * where the CALL is, not the error of the JVM which wraps it.
     */
    static void failed(ExceptionInInitializerError e) {
        if (!(e.getCause() instanceof RuntimeException cause)) {
            throw e;
        }
        failed(cause);
    }

    /** False, for a loop which is never entered: Java refuses the statements in one with the constant. */
    static boolean never() {
        return false;
    }

    /** The same value, of which Java does not know that it is a constant: it refuses the statements after a loop without an end. */
    static boolean holds(boolean value) {
        return value;
    }

    /**
     * Runs a program whose PERFORMs can be active within themselves, each a call of a method: with a stack of 512 MB, as
     * the one of the main thread is full after some thousands, and so for calls of a RECURSIVE program or a method. A full one ends the run with the text of `too_deep` of
     * cobaltite_runtime::performs, which counts them. {@code recursive} has those programs and methods, each its class and its name: where calls
     * of one take the stack, or the memory with what each keeps, the text is that of `no_room_for_call`.
     */
    static void nesting(java.lang.Runnable program, String... recursive) {
        Throwable[] end = new Throwable[1];
        Thread thread = new Thread(null, () -> {
            try {
                program.run();
            } catch (Throwable e) {
                end[0] = e;
                Left.of(e);
            }
        }, "main", 512L << 20);
        thread.start();
        try {
            thread.join();
        } catch (java.lang.InterruptedException e) {
            throw new IllegalStateException(e);
        }
        String called = end[0] instanceof java.lang.VirtualMachineError ? calledAgain(end[0].getStackTrace(), recursive) : null;
        if (called != null) {
            Left.ends();
            System.out.flush();
            System.err.println(called + " is called again before it came back, and there is no room for one more call: too many of them have not come back");
            System.exit(runTimeError);
        }
        if (end[0] instanceof java.lang.StackOverflowError) {
            Left.ends();
            System.out.flush();
            System.err.println("PERFORM or CALL nested too deeply: the stack of the Java machine is full; a GO TO out of the range of a PERFORM leaves it active (error 154)");
            System.exit(runTimeError);
        }
        if (end[0] instanceof java.lang.Error e) {
            throw e;
        }
        if (end[0] instanceof RuntimeException e) {
            throw e;
        }
    }

    /** The name of the first of these programs of which more than one call is in the trace, or null. */
    private static String calledAgain(StackTraceElement[] trace, String[] recursive) {
        for (int i = 0; i < recursive.length; i += 2) {
            int calls = 0;
            for (StackTraceElement e : trace) {
                if (e.getClassName().equals(recursive[i]) && e.getMethodName().equals("run") && ++calls > 1) {
                    return recursive[i + 1];
                }
            }
        }
        return null;
    }

    /** Ends the program with this text, as `Operation::Fail` of the interpreter does; a condition of `Condition::Fail` uses it. */
    static boolean fail(String text) {
        throw new IllegalStateException(text);
    }

    /** A value for a RETURN-CODE whose size is not told: beyond 4 bytes it ends the program with this text. */
    static int inFourBytes(long value, String text) {
        if (value != (int) value) {
            fail(text);
        }
        return (int) value;
    }

    /** The same for a number with more digits, or with decimals, which are cut off. */
    static int inFourBytes(BigDecimal value, String text) {
        java.math.BigInteger whole = value.toBigInteger();
        if (whole.bitLength() > 31) {
            fail(text);
        }
        return whole.intValue();
    }

    /** `{text:?}`: as the Rust writes a text for messages. */
    static String debug(String text) {
        StringBuilder out = new StringBuilder("\"");
        text.codePoints().forEach(c -> {
            switch (c) {
                case '\t' -> out.append("\\t");
                case '\r' -> out.append("\\r");
                case '\n' -> out.append("\\n");
                case '\\' -> out.append("\\\\");
                case '"' -> out.append("\\\"");
                case 0 -> out.append("\\0");
                default -> {
                    if (!printable(c)) {
                        out.append("\\u{").append(Integer.toHexString(c)).append('}');
                    } else {
                        out.appendCodePoint(c);
                    }
                }
            }
        });
        return out.append('"').toString();
    }

    /**
     * Whether Rust's `{:?}` writes the character as it is: `char::escape_debug` with grapheme extenders escaped, which
     * `Debug` of `str` and `char` use (`core::unicode::printable` and the property Grapheme_Extend). The code points it
     * escapes as a backslash, u and the code in braces are those of {@link #ESCAPED}, taken from rustc 1.100.1 (all of
     * U+0000 to U+10FFFF) rather than from the Unicode of the JDK, so that the two agree for every character; the test
     * `debug_escapes_what_rust_escapes` of cobaltite-java checks the table against the Rust which builds it. Such are
     * ideographic space (U+3000), the user-defined characters (U+E000 on) and U+09BE and U+302E, which extend a
     * grapheme; not the half-width sound marks (U+FF9E, U+FF9F), which this Rust writes as they are.
     */
    static boolean printable(int c) {
        int[] ranges = Escaped.RANGES;
        int lo = 0;
        int hi = ranges.length / 2 - 1;
        while (lo <= hi) {
            int mid = (lo + hi) >>> 1;
            if (c < ranges[2 * mid]) {
                hi = mid - 1;
            } else if (c > ranges[2 * mid + 1]) {
                lo = mid + 1;
            } else {
                return false;
            }
        }
        return true;
    }

    /** The code points which Rust's `{:?}` escapes, as ranges in hexadecimal (generated, see {@link #printable}). */
    static final String ESCAPED =
            "1-8 B-C E-1F 7F-A0 AD-AD 300-36F 378-379 380-383 38B-38B 38D-38D 3A2-3A2 483-489 530-530 557-557 "
            + "590-5BD 5BF-5BF 5C1-5C2 5C4-5C5 5C7-5CF 5EB-5EE 5F5-605 610-61A 61C-61C 64B-65F 670-670 6D6-6DD 6DF-6E4 6E7-6E8 "
            + "6EA-6ED 70E-70F 711-711 730-74C 7A6-7B0 7B2-7BF 7EB-7F3 7FB-7FD 816-819 81B-823 825-827 829-82F 83F-83F 859-85D "
            + "85F-85F 86B-86F 890-89F 8CA-902 93A-93A 93C-93C 941-948 94D-94D 951-957 962-963 981-981 984-984 98D-98E 991-992 "
            + "9A9-9A9 9B1-9B1 9B3-9B5 9BA-9BC 9BE-9BE 9C1-9C6 9C9-9CA 9CD-9CD 9CF-9DB 9DE-9DE 9E2-9E5 9FE-A02 A04-A04 A0B-A0E "
            + "A11-A12 A29-A29 A31-A31 A34-A34 A37-A37 A3A-A3D A41-A58 A5D-A5D A5F-A65 A70-A71 A75-A75 A77-A82 A84-A84 A8E-A8E "
            + "A92-A92 AA9-AA9 AB1-AB1 AB4-AB4 ABA-ABC AC1-AC8 ACA-ACA ACD-ACF AD1-ADF AE2-AE5 AF2-AF8 AFA-B01 B04-B04 B0D-B0E "
            + "B11-B12 B29-B29 B31-B31 B34-B34 B3A-B3C B3E-B3F B41-B46 B49-B4A B4D-B5B B5E-B5E B62-B65 B78-B82 B84-B84 B8B-B8D "
            + "B91-B91 B96-B98 B9B-B9B B9D-B9D BA0-BA2 BA5-BA7 BAB-BAD BBA-BBE BC0-BC0 BC3-BC5 BC9-BC9 BCD-BCF BD1-BE5 BFB-C00 "
            + "C04-C04 C0D-C0D C11-C11 C29-C29 C3A-C3C C3E-C40 C45-C57 C5B-C5B C5E-C5F C62-C65 C70-C76 C81-C81 C8D-C8D C91-C91 "
            + "CA9-CA9 CB4-CB4 CBA-CBC CBF-CC0 CC2-CC2 CC5-CDB CDF-CDF CE2-CE5 CF0-CF0 CF4-D01 D0D-D0D D11-D11 D3B-D3C D3E-D3E "
            + "D41-D45 D49-D49 D4D-D4D D50-D53 D57-D57 D62-D65 D80-D81 D84-D84 D97-D99 DB2-DB2 DBC-DBC DBE-DBF DC7-DCF DD2-DD7 "
            + "DDF-DE5 DF0-DF1 DF5-E00 E31-E31 E34-E3E E47-E4E E5C-E80 E83-E83 E85-E85 E8B-E8B EA4-EA4 EA6-EA6 EB1-EB1 EB4-EBC "
            + "EBE-EBF EC5-EC5 EC7-ECF EDA-EDB EE0-EFF F18-F19 F35-F35 F37-F37 F39-F39 F48-F48 F6D-F7E F80-F84 F86-F87 F8D-FBD "
            + "FC6-FC6 FCD-FCD FDB-FFF 102D-1030 1032-1037 1039-103A 103D-103E 1058-1059 105E-1060 1071-1074 1082-1082 1085-1086 108D-108D 109D-109D "
            + "10C6-10C6 10C8-10CC 10CE-10CF 115F-1160 1249-1249 124E-124F 1257-1257 1259-1259 125E-125F 1289-1289 128E-128F 12B1-12B1 12B6-12B7 12BF-12BF "
            + "12C1-12C1 12C6-12C7 12D7-12D7 1311-1311 1316-1317 135B-135F 137D-137F 139A-139F 13F6-13F7 13FE-13FF 1680-1680 169D-169F 16F9-16FF 1712-171E "
            + "1732-1734 1737-173F 1752-175F 176D-176D 1771-177F 17B4-17B5 17B7-17BD 17C6-17C6 17C9-17D3 17DD-17DF 17EA-17EF 17FA-17FF 180B-180F 181A-181F "
            + "1879-187F 1885-1886 18A9-18A9 18AB-18AF 18F6-18FF 191F-1922 1927-1928 192C-192F 1932-1932 1939-193F 1941-1943 196E-196F 1975-197F 19AC-19AF "
            + "19CA-19CF 19DB-19DD 1A17-1A18 1A1B-1A1D 1A56-1A56 1A58-1A60 1A62-1A62 1A65-1A6C 1A73-1A7F 1A8A-1A8F 1A9A-1A9F 1AAE-1B03 1B34-1B3D 1B42-1B44 "
            + "1B4D-1B4D 1B6B-1B73 1B80-1B81 1BA2-1BA5 1BA8-1BAD 1BE6-1BE6 1BE8-1BE9 1BED-1BED 1BEF-1BFB 1C2C-1C33 1C36-1C3A 1C4A-1C4C 1C8B-1C8F 1CBB-1CBC "
            + "1CC8-1CD2 1CD4-1CE0 1CE2-1CE8 1CED-1CED 1CF4-1CF4 1CF8-1CF9 1CFB-1CFF 1DC0-1DFF 1F16-1F17 1F1E-1F1F 1F46-1F47 1F4E-1F4F 1F58-1F58 1F5A-1F5A "
            + "1F5C-1F5C 1F5E-1F5E 1F7E-1F7F 1FB5-1FB5 1FC5-1FC5 1FD4-1FD5 1FDC-1FDC 1FF0-1FF1 1FF5-1FF5 1FFF-200F 2028-202F 205F-206F 2072-2073 20C5-20FF "
            + "218C-218F 242A-243F 244B-245F 2B74-2B75 2CEF-2CF1 2CF4-2CF8 2D26-2D26 2D28-2D2C 2D2E-2D2F 2D68-2D6E 2D71-2D7F 2D97-2D9F 2DA7-2DA7 2DAF-2DAF "
            + "2DB7-2DB7 2DBF-2DBF 2DC7-2DC7 2DCF-2DCF 2DD7-2DD7 2DDF-2DFF 2E5E-2E5F 2E64-2E7F 2E9A-2E9A 2EF4-2EFF 2FD6-2FEF 3000-3000 302A-302F 3040-3040 "
            + "3097-309A 3100-3104 3130-3130 3164-3164 318F-318F 31E6-31EE 321F-321F A48D-A48F A4C7-A4CF A62C-A63F A66F-A672 A674-A67D A69E-A69F A6F0-A6F1 "
            + "A6F8-A6FF A7DE-A7E1 A7E3-A7F0 A802-A802 A806-A806 A80B-A80B A825-A826 A82C-A82F A83A-A83F A878-A87F A8C4-A8CD A8DA-A8F1 A8FF-A8FF A926-A92D "
            + "A947-A951 A953-A95E A97D-A982 A9B3-A9B3 A9B6-A9B9 A9BC-A9BD A9C0-A9C0 A9CE-A9CE A9DA-A9DD A9E5-A9E5 A9FF-A9FF AA29-AA2E AA31-AA32 AA35-AA3F "
            + "AA43-AA43 AA4C-AA4C AA4E-AA4F AA5A-AA5B AA7C-AA7C AAB0-AAB0 AAB2-AAB4 AAB7-AAB8 AABE-AABF AAC1-AAC1 AAC3-AADA AAEC-AAED AAF6-AB00 AB07-AB08 "
            + "AB0F-AB10 AB17-AB1F AB27-AB27 AB2F-AB2F AB6E-AB6F ABE5-ABE5 ABE8-ABE8 ABED-ABEF ABFA-ABFF D7A4-D7AF D7C7-D7CA D7FC-F8FF FA6E-FA6F FADA-FAFF "
            + "FB07-FB12 FB18-FB1C FB1E-FB1E FB37-FB37 FB3D-FB3D FB3F-FB3F FB42-FB42 FB45-FB45 FDD0-FDEF FE00-FE0F FE1A-FE2F FE53-FE53 FE67-FE67 FE6C-FE6F "
            + "FE75-FE75 FEFD-FF00 FFA0-FFA0 FFBF-FFC1 FFC8-FFC9 FFD0-FFD1 FFD8-FFD9 FFDD-FFDF FFE7-FFE7 FFEF-FFFB FFFE-FFFF 1000C-1000C 10027-10027 1003B-1003B "
            + "1003E-1003E 1004E-1004F 1005E-1007F 100FB-100FF 10103-10106 10134-10136 1018F-1018F 1019D-1019F 101A1-101CF 101FD-1027F 1029D-1029F 102D1-102E0 102FC-102FF 10324-1032C "
            + "1034B-1034F 10376-1037F 1039E-1039E 103C4-103C7 103D6-103FF 1049E-1049F 104AA-104AF 104D4-104D7 104FC-104FF 10528-1052F 10564-1056E 1057B-1057B 1058B-1058B 10593-10593 "
            + "10596-10596 105A2-105A2 105B2-105B2 105BA-105BA 105BD-105BF 105F4-105FF 10737-1073F 10756-1075F 10768-1077F 10786-10786 107B1-107B1 107C0-107FF 10806-10807 10809-10809 "
            + "10836-10836 10839-1083B 1083D-1083E 10856-10856 1089F-108A6 108B0-108DF 108F3-108F3 108F6-108FA 1091C-1091E 1093A-1093E 1095A-1097F 109B8-109BB 109D0-109D1 10A01-10A0F "
            + "10A14-10A14 10A18-10A18 10A36-10A3F 10A49-10A4F 10A59-10A5F 10AA0-10ABF 10AE5-10AEA 10AF7-10AFF 10B36-10B38 10B56-10B57 10B73-10B77 10B92-10B98 10B9D-10BA8 10BB0-10BFF "
            + "10C49-10C7F 10CB3-10CBF 10CF3-10CF9 10D24-10D2F 10D3A-10D3F 10D66-10D6D 10D86-10D8D 10D90-10E5F 10E7F-10E7F 10EAA-10EAC 10EAE-10EAF 10EB2-10EC1 10EC8-10EC8 10ECB-10ECF "
            + "10EEF-10EFF 10F28-10F2F 10F46-10F50 10F5A-10F6F 10F82-10F85 10F8A-10FAF 10FCC-10FDF 10FF7-10FFF 11001-11001 11038-11046 1104E-11051 11070-11070 11073-11074 11076-11081 "
            + "110B3-110B6 110B9-110BA 110BD-110BD 110C2-110CF 110E9-110EF 110FA-11102 11127-1112B 1112D-11135 11148-1114F 11173-11173 11177-11181 111B6-111BE 111C0-111C0 111C9-111CC "
            + "111CF-111CF 111E0-111E0 111F5-111FF 11212-11212 1122F-11231 11234-11237 1123E-1123E 11241-1127F 11287-11287 11289-11289 1128E-1128E 1129E-1129E 112AA-112AF 112DF-112DF "
            + "112E3-112EF 112FA-11301 11304-11304 1130D-1130E 11311-11312 11329-11329 11331-11331 11334-11334 1133A-1133C 1133E-1133E 11340-11340 11345-11346 11349-1134A 1134D-1134F "
            + "11351-1135C 11364-1137F 1138A-1138A 1138C-1138D 1138F-1138F 113B6-113B6 113B8-113B8 113BB-113C9 113CB-113CB 113CE-113D0 113D2-113D2 113D6-113D6 113D9-113FF 11438-1143F "
            + "11442-11444 11446-11446 1145C-1145C 1145E-1145E 11462-1147F 114B0-114B0 114B3-114B8 114BA-114BA 114BD-114BD 114BF-114C0 114C2-114C3 114C8-114CF 114DA-1157F 115AF-115AF "
            + "115B2-115B7 115BC-115BD 115BF-115C0 115DC-115FF 11633-1163A 1163D-1163D 1163F-11640 11645-1164F 1165A-1165F 1166D-1167F 116AB-116AB 116AD-116AD 116B0-116B7 116BA-116BF "
            + "116CA-116CF 116E4-116FF 1171B-1171D 1171F-1171F 11722-11725 11727-1172F 11747-117FF 1182F-11837 11839-1183A 1183C-1189F 118F3-118FE 11907-11908 1190A-1190B 11914-11914 "
            + "11917-11917 11930-11930 11936-11936 11939-1193E 11943-11943 11947-1194F 1195A-1199F 119A8-119A9 119D4-119DB 119E0-119E0 119E5-119FF 11A01-11A0A 11A33-11A38 11A3B-11A3E "
            + "11A47-11A4F 11A51-11A56 11A59-11A5B 11A8A-11A96 11A98-11A99 11AA3-11AAF 11AF9-11AFF 11B0B-11B60 11B62-11B64 11B66-11B66 11B68-11BBF 11BE2-11BEF 11BFA-11BFF 11C09-11C09 "
            + "11C30-11C3D 11C3F-11C3F 11C46-11C4F 11C6D-11C6F 11C90-11CA8 11CAA-11CB0 11CB2-11CB3 11CB5-11CFF 11D07-11D07 11D0A-11D0A 11D31-11D45 11D47-11D4F 11D5A-11D5F 11D66-11D66 "
            + "11D69-11D69 11D8F-11D92 11D95-11D95 11D97-11D97 11D99-11D9F 11DAA-11DAF 11DDC-11DDF 11DEA-11DF0 11DF2-11EDF 11EF3-11EF4 11EF9-11F01 11F11-11F11 11F36-11F3D 11F40-11F42 "
            + "11F5A-11FAF 11FB1-11FBF 11FF2-11FFE 1239A-123FF 12544-1254F 12687-12F8F 12FF3-12FFF 13430-13440 13447-1345F 143FB-143FF 14647-160FF 1611E-16129 1612D-1612F 1613A-167FF "
            + "16A39-16A3F 16A5F-16A5F 16A6A-16A6D 16ABF-16ABF 16ACA-16ACF 16AEE-16AF4 16AF6-16AFF 16B30-16B36 16B46-16B4F 16B5A-16B5A 16B62-16B62 16B78-16B7C 16B90-16D3F 16D7A-16E3F "
            + "16E9B-16E9F 16EB9-16EBA 16ED4-16EFF 16F4B-16F4F 16F88-16F92 16FA0-16FDF 16FE4-16FF1 16FF7-16FFF 18CDB-18CFE 18D21-18D7F 18DF3-18DFF 19192-1919F 191D3-1AFEF 1AFF4-1AFF4 "
            + "1AFFC-1AFFC 1AFFF-1AFFF 1B129-1B131 1B133-1B14F 1B153-1B154 1B156-1B163 1B169-1B16F 1B2FC-1BBFF 1BC6B-1BC6F 1BC7D-1BC7F 1BC89-1BC8F 1BC9A-1BC9B 1BC9D-1BC9E 1BCA0-1CBFF "
            + "1CCFD-1CCFF 1CEB4-1CEB9 1CED1-1CED1 1CED5-1CEDC 1CEFE-1CF4F 1CFC4-1CFFF 1D0F6-1D0FF 1D127-1D128 1D165-1D169 1D16D-1D182 1D185-1D18B 1D1AA-1D1AD 1D242-1D244 1D246-1D252 "
            + "1D25B-1D25C 1D25F-1D25F 1D280-1D2BF 1D2D4-1D2DF 1D2F4-1D2FF 1D357-1D35F 1D379-1D3FF 1D455-1D455 1D49D-1D49D 1D4A0-1D4A1 1D4A3-1D4A4 1D4A7-1D4A8 1D4AD-1D4AD 1D4BA-1D4BA "
            + "1D4BC-1D4BC 1D4C4-1D4C4 1D506-1D506 1D50B-1D50C 1D515-1D515 1D51D-1D51D 1D53A-1D53A 1D53F-1D53F 1D545-1D545 1D547-1D549 1D551-1D551 1D6A7-1D6A7 1D7CC-1D7CD 1DA00-1DA36 "
            + "1DA3B-1DA6C 1DA75-1DA75 1DA84-1DA84 1DA8C-1DAFF 1DB1D-1DEFF 1DF82-1DF8F 1DF97-1DFCC 1E000-1E02F 1E06E-1E0FF 1E12D-1E136 1E13E-1E13F 1E14A-1E14D 1E150-1E28F 1E2AE-1E2BF "
            + "1E2EC-1E2EF 1E2FA-1E2FE 1E300-1E4CF 1E4EC-1E4EF 1E4FA-1E5CF 1E5EE-1E5EF 1E5FB-1E5FE 1E600-1E6BF 1E6DF-1E6DF 1E6E3-1E6E3 1E6E6-1E6E6 1E6EE-1E6EF 1E6F5-1E6FD 1E700-1E7DF "
            + "1E7E7-1E7E7 1E7EC-1E7EC 1E7EF-1E7EF 1E7FF-1E7FF 1E8C5-1E8C6 1E8D0-1E8FF 1E944-1E94A 1E94C-1E94F 1E95A-1E95D 1E960-1EC70 1ECB5-1ED00 1ED3E-1EDFF 1EE04-1EE04 1EE20-1EE20 "
            + "1EE23-1EE23 1EE25-1EE26 1EE28-1EE28 1EE33-1EE33 1EE38-1EE38 1EE3A-1EE3A 1EE3C-1EE41 1EE43-1EE46 1EE48-1EE48 1EE4A-1EE4A 1EE4C-1EE4C 1EE50-1EE50 1EE53-1EE53 1EE55-1EE56 "
            + "1EE58-1EE58 1EE5A-1EE5A 1EE5C-1EE5C 1EE5E-1EE5E 1EE60-1EE60 1EE63-1EE63 1EE65-1EE66 1EE6B-1EE6B 1EE73-1EE73 1EE78-1EE78 1EE7D-1EE7D 1EE7F-1EE7F 1EE8A-1EE8A 1EE9C-1EEA0 "
            + "1EEA4-1EEA4 1EEAA-1EEAA 1EEBC-1EEEF 1EEF2-1EFFF 1F02C-1F02F 1F094-1F09F 1F0AF-1F0B0 1F0C0-1F0C0 1F0D0-1F0D0 1F0F6-1F0FF 1F1AF-1F1E5 1F203-1F20F 1F23C-1F23F 1F249-1F24F "
            + "1F252-1F25F 1F266-1F2FF 1F6DA-1F6DB 1F6ED-1F6EF 1F6FD-1F6FF 1F7DC-1F7DF 1F7EC-1F7EF 1F80C-1F80F 1F848-1F84F 1F85A-1F85F 1F888-1F88F 1F8AE-1F8AF 1F8BC-1F8BF 1F8C2-1F8CF "
            + "1F8D9-1F8FF 1FA58-1FA5F 1FA6E-1FA6F 1FA7D-1FA7F 1FAC7-1FAC7 1FAC9-1FACB 1FADE-1FADE 1FAEC-1FAEE 1FAFB-1FAFF 1FB93-1FB93 1FBFB-1FFFF 2A6E0-2A6FF 2B81F-2B81F 2CEAE-2CEAF "
            + "2EBE1-2EBEF 2EE5E-2F7FF 2FA1E-2FFFF 3134B-3134F 3347A-3CFFF 3FC40-10FFFF";

    /** {@link #ESCAPED} read, made when first used. */
    private static final class Escaped {
        static final int[] RANGES = read();

        private static int[] read() {
            String[] parts = ESCAPED.trim().split(" ");
            int[] out = new int[2 * parts.length];
            for (int i = 0; i < parts.length; i++) {
                int dash = parts[i].indexOf('-');
                out[2 * i] = Integer.parseInt(parts[i].substring(0, dash), 16);
                out[2 * i + 1] = Integer.parseInt(parts[i].substring(dash + 1), 16);
            }
            return out;
        }
    }

    /** The classes of the programs whose object for calls is made, which a program makes when it is first called. */
    private static final java.util.Set<String> LOADED = new java.util.HashSet<>();

    /** The object of the program of this class is made. */
    static void loaded(String program) {
        LOADED.add(program);
        Left.loaded(program);
    }

    /**
     * Whether it is: CANCEL of a program which is not does nothing, as in the interpreter, and does not touch its class,
     * which would make the object, and its EXTERNAL records with it.
     */
    static boolean isLoaded(String program) {
        return LOADED.contains(program);
    }

    /** How often each program is running, of those which a CALL, a CANCEL or the class library can meet while they are. */
    private static final java.util.Map<String, Integer> RUNNING = new java.util.HashMap<>();

    /**
     * A CALL or the class library starts such a program. The count is kept without a method reference, whose first
     * use would bootstrap it: `leaves` first runs in a finally when the stack is full (a recursive program that calls
     * itself without end), where that bootstrap would throw a BootstrapMethodError in place of the StackOverflowError
     * which ends the run with the refusal.
     */
    static void enters(String program) {
        Integer n = RUNNING.get(program);
        RUNNING.put(program, n == null ? 1 : n + 1);
    }

    /** And it has come back, or ended with an error. */
    static void leaves(String program) {
        Integer n = RUNNING.get(program);
        RUNNING.put(program, n == null ? -1 : n - 1);
    }

    /** Whether an activation of it is running: only then does a call of it keep a frame of its own. */
    static boolean isRunning(String program) {
        return RUNNING.getOrDefault(program, 0) > 0;
    }

    /** The first program of the run, or what the test runner calls. */
    static void counted(String program, java.lang.Runnable run) {
        enters(program);
        try {
            run.run();
        } finally {
            leaves(program);
        }
    }

    /** Before a CALL or CANCEL of such a program, which ends the run with this text if it is running, as in the interpreter. */
    static void checkNotRunning(String program, String text) {
        if (RUNNING.getOrDefault(program, 0) > 0) throw new IllegalStateException(text);
    }

    /** Before a CALL of such a program which is not RECURSIVE: `called_again` of cobaltite-runtime. */
    static void checkNotCalledAgain(String program, String text) {
        if (RUNNING.getOrDefault(program, 0) > 0) throw error(new IllegalStateException(text));
    }

    /** The bytes of a text: a character of it is a byte, as COBOL data are. */
    private static byte[] bytesOfChars(String text) {
        byte[] bytes = new byte[text.length()];
        for (int i = 0; i < bytes.length; i++) {
            bytes[i] = (byte) text.charAt(i);
        }
        return bytes;
    }

    /** DISPLAY of a text: its bytes as they are, which are the characters of the data. */
    static void outPrint(String text) {
        System.out.write(bytesOfChars(text), 0, text.length());
    }

    static void outPrintln(String text) {
        outPrint(text);
        System.out.write('\n');
    }

    /**
     * Whether the run has a description of the input (COBALTITE_INPUT or the property cobaltite.input), which
     * CobolDescription read: then only its `accept = "standard-input"` gives an operator for STOP with a literal, a
     * key which Java refuses.
     */
    static boolean describedRun;

    /**
     * Where the files are which the description of the input places (`files`), by the name to which each is assigned;
     * null without a description.
     */
    static java.util.Map<String, String> describedFiles;

    /** `environment` of the description, null for a variable which is not set, for what the run itself asks; null without a description. */
    private static java.util.Map<String, String> describedEnvironment;

    /** `other-files = "environment"` of the description: files which are not in `files` are found as without one. */
    static boolean describedOtherFiles;

    /** Whether the description of the input was looked for: by main, or by {@link #describe} for a run without it. */
    private static boolean describedYet;

    /** `now` of the description stopped at a moment, a fixed clock; null for `now = "computer"` and without `now`. */
    private static Clock describedClock;

    /** `now = "computer"` of the description: the time of the computer, as without a description. */
    private static boolean describedComputer;

    /** What CobolDescription.describe found in the description of the run. */
    static void described(java.util.Map<String, String> files, boolean otherFiles, Clock now, boolean computer,
            java.util.Map<String, String> environment) {
        describedYet = true;
        describedRun = true;
        describedFiles = files;
        describedOtherFiles = otherFiles;
        describedClock = now;
        describedComputer = computer;
        describedEnvironment = environment;
    }

    /**
     * Reads the description of the input if main did not: a program translated separately from the program whose main
     * started the run, such as one which Java code starts, reads it before its first statement (`run`). CobolDescription
     * is in the runtime of every program which has a main; it is found by its name, so that this class does not need
     * it otherwise.
     */
    static void describe() {
        if (describedYet) {
            return;
        }
        describedYet = true;
        if (System.getProperty("cobaltite.input") == null && System.getenv("COBALTITE_INPUT") == null) {
            return;
        }
        try {
            Class.forName("CobolDescription").getDeclaredMethod("describe").invoke(null);
        } catch (java.lang.reflect.InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw new IllegalStateException(e.getCause());
        } catch (ReflectiveOperationException e) {
            // Not reached: every class with a main uses CobolDescription, so the runtime written with it has the class.
            throw new IllegalStateException("internal error: the runtime has no class CobolDescription to read the description of the input", e);
        }
    }

    /**
     * `Description::file` of cobaltite_description: where the file assigned to `assigned` is, if the description tells
     * it, the name in the same case first and else in other ASCII case; null if the environment tells that, as without a
     * description. Without `other-files` a file which the description does not place ends the run, as in cobaltite run
     * and compiled programs (docs/using/input/README.md: "opening a file which is not in it is an error").
     */
    static String describedFile(String assigned) {
        describe();
        if (describedFiles == null) {
            return null;
        }
        String path = describedFiles.get(assigned);
        if (path == null) {
            for (java.util.Map.Entry<String, String> e : describedFiles.entrySet()) {
                if (isSameInAsciiCase(e.getKey(), assigned)) {
                    path = e.getValue();
                    break;
                }
            }
        }
        if (path == null && !describedOtherFiles) {
            throw new IllegalStateException("the description of the input does not tell where the file " + assigned + " is");
        }
        return path;
    }

    /** `str::eq_ignore_ascii_case`: the same, but for the case of ASCII letters. */
    private static boolean isSameInAsciiCase(String a, String b) {
        if (a.length() != b.length()) {
            return false;
        }
        for (int i = 0; i < a.length(); i++) {
            char x = a.charAt(i);
            char y = b.charAt(i);
            if (x != y && !(x < 128 && y < 128 && Character.toLowerCase(x) == Character.toLowerCase(y))) {
                return false;
            }
        }
        return true;
    }

    /**
     * STOP with a literal: the text is displayed, and the operator lets the program go on with a line, which is
     * not kept; at the end of the input it goes on at once, as `pause` of the interpreter does. With a description
     * of the input only its `accept = "standard-input"` gives an operator, and Java refuses that key, so the
     * program goes on at once then.
     */
    static void pause(String text) {
        describe();
        outPrintln(text);
        if (describedRun) {
            System.out.flush();
            return;
        }
        typedLine();
    }

    /** DISPLAY UPON SYSERR of a text, as [`outPrint`]. */
    static void errPrint(String text) {
        System.err.write(bytesOfChars(text), 0, text.length());
    }

    static void errPrintln(String text) {
        errPrint(text);
        System.err.write('\n');
    }

    // -- national characters: UTF-16 with the first byte first (cobaltite-runtime `national`) -------

    /** The bytes of a Java string of byte-characters. */
    private static byte[] rawBytes(String text) {
        return bytesOfChars(text);
    }

    /** A Java string of byte-characters from bytes. */
    private static String rawOf(byte[] bytes) {
        char[] out = new char[bytes.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = (char) (bytes[i] & 0xFF);
        }
        return new String(out);
    }

    /** `national` of national.rs: characters (UTF-8 bytes, as a Java string) as national ones. */
    static String national(String utf8) {
        String text;
        try {
            text = java.nio.charset.StandardCharsets.UTF_8.newDecoder()
                    .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                    .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT)
                    .decode(java.nio.ByteBuffer.wrap(rawBytes(utf8))).toString();
        } catch (java.nio.charset.CharacterCodingException e) {
            throw new Failed("this cannot be converted from or to national characters, as it is not valid UTF-8 or UTF-16");
        }
        return rawOf(text.getBytes(java.nio.charset.StandardCharsets.UTF_16BE));
    }

    /** National bytes fitted into an item of `size` bytes: truncated, or filled with national spaces (0, ' '). */
    private static String fittedNational(String national, int size, boolean right) {
        if (national.length() > size) {
            return right ? national.substring(national.length() - size) : national.substring(0, size);
        }
        int need = size - national.length();
        char[] pad = new char[need];
        for (int i = 0; i < need; i++) {
            pad[i] = i % 2 == 0 ? (char) 0 : ' ';
        }
        return right ? new String(pad) + national : national + new String(pad);
    }

    /** A text in UTF-8 bytes as national characters in an item of `size` bytes (`Kind::National`, `RightNational`). */
    static String nationalOf(String utf8, int size, boolean right) {
        return fittedNational(national(utf8), size, right);
    }

    /** National bytes in an item of `size` bytes. */
    static String nationalPad(String national, int size, boolean right) {
        return fittedNational(national, size, right);
    }

    /**
     * `compare_national` of moves.rs: national characters by their bytes, with national spaces
     * after the shorter; the bytes of a value which is not national are UTF-8.
     */
    static int compareNational(String a, boolean aNational, String b, boolean bNational) {
        String x = aNational ? a : national(a);
        String y = bNational ? b : national(b);
        int n = Math.max(x.length(), y.length());
        for (int i = 0; i < n; i++) {
            int ca = i < x.length() ? x.charAt(i) & 0xFF : (i % 2 == 0 ? 0 : ' ');
            int cb = i < y.length() ? y.charAt(i) & 0xFF : (i % 2 == 0 ? 0 : ' ');
            if (ca != cb) {
                return ca < cb ? -1 : 1;
            }
        }
        return 0;
    }

    /** The same with a figurative constant, whose national characters `unit` are repeated to the length of the other one. */
    static int compareNationalAll(String a, boolean aNational, String unit) {
        String x = aNational ? a : national(a);
        return compareNational(x, true, nationalAll(unit, x.length()), true);
    }

    /** National characters repeated to so many bytes. */
    static String nationalAll(String unit, int size) {
        return size <= 0 ? "" : unit.repeat((size - 1) / unit.length() + 1).substring(0, size);
    }

    /** National characters as those of ASCII, and X'FF' for all others: `narrow` of national.rs. */
    static String narrow(String national) {
        char[] out = new char[national.length() / 2];
        for (int i = 0; i < out.length; i++) {
            char low = national.charAt(2 * i + 1);
            out[i] = national.charAt(2 * i) == 0 && low < 0x80 ? low : (char) 0xFF;
        }
        return new String(out);
    }

    /** National characters with a `char` for each position, for STRING, UNSTRING and INSPECT. */
    static String units(String national) {
        char[] out = new char[national.length() / 2];
        for (int i = 0; i < out.length; i++) {
            out[i] = (char) (national.charAt(2 * i) << 8 | national.charAt(2 * i + 1));
        }
        return new String(out);
    }

    /** The bytes of such a text, the other way round. */
    static String nationalBytes(String units) {
        char[] out = new char[2 * units.length()];
        for (int i = 0; i < units.length(); i++) {
            out[2 * i] = (char) (units.charAt(i) >> 8);
            out[2 * i + 1] = (char) (units.charAt(i) & 0xFF);
        }
        return new String(out);
    }

    /**
     * The first byte, counted from 1, of a part of an item which has `size` characters of `width` bytes. The program ends if the
     * part, which starts at the character `start` and has `length` of them, is not within the item, or has less than `least`.
     */
    static int firstByte(int start, int length, int least, int size, int width) {
        if (start < 1 || length < least || start > size || length > size - start + 1) {
            throw error(new IndexOutOfBoundsException("(" + start + ":" + length + ") is not within " + size + " characters"));
        }
        return (start - 1) * width + 1;
    }

    /** The bytes of that part. */
    static int bytesOf(int start, int length, int least, int size, int width) {
        firstByte(start, length, least, size, width);
        return length * width;
    }

    // -- text ---------------------------------------------------------------

    /** With spaces up to the size of the field. */
    static String pad(String text, int size) {
        return text.length() >= size ? text : text + " ".repeat(size - text.length());
    }

    /** Without the spaces at the end. Other white space is kept. */
    static String strip(String text) {
        int end = text.length();
        while (end > 0 && text.charAt(end - 1) == ' ') {
            end--;
        }
        return text.substring(0, end);
    }

    /** What fits into a shorter field, without the spaces at the end. */
    static String left(String text, int size) {
        return strip(text.length() <= size ? text : text.substring(0, size));
    }

    /** For a field with JUSTIFIED RIGHT. */
    static String right(String text, int size) {
        return strip(text.length() >= size ? text.substring(text.length() - size) : " ".repeat(size - text.length()) + text);
    }

    /** The program ends if a part of the item `name`, which has `size` characters, is not within it, or has less than `least`. */
    static void checkPartOf(String name, int start, int length, int least, int size) {
        if (start < 1 || length < least || start > size || length > size - start + 1) {
            throw error(new IndexOutOfBoundsException(name + "(" + start + ":" + length + ") is not within its " + size + " characters"));
        }
    }

    /** The part of a field of this size which starts at a position, counted from 1. */
    static String part(String text, int size, int start, int length) {
        checkPart(size, start, length);
        return strip(pad(text, size).substring(start - 1, start - 1 + length));
    }

    /** The field with another text in this part. */
    static String replace(String text, int size, int start, int length, String part) {
        checkPart(size, start, length);
        String all = pad(text, size);
        return strip(all.substring(0, start - 1) + pad(left(part, length), length) + all.substring(start - 1 + length));
    }

    /**
     * The same where the length can be 0 (SSRANGE(ZLEN) of IBM, "SSRANGE" in the Programming Guide of 6.4,
     * SC27-8714-03): then the part has no characters. Its start has to be within the field anyway.
     */
    static String partOrNone(String text, int size, int start, int length) {
        checkPartOrNone(size, start, length);
        return length == 0 ? "" : part(text, size, start, length);
    }

    /** The field with another text in a part which can have no characters, which then changes nothing. */
    static String replaceOrNone(String text, int size, int start, int length, String part) {
        checkPartOrNone(size, start, length);
        return length == 0 ? strip(pad(text, size)) : replace(text, size, start, length, part);
    }

    private static void checkPartOrNone(int size, int start, int length) {
        if (start < 1 || start > size || length < 0 || start - 1L + length > size) {
            throw error(new IndexOutOfBoundsException("(" + start + ":" + length + ") is not within " + size + " characters"));
        }
    }

    /** What a text has from a position on, with all spaces. */
    static String from(String text, int start) {
        return from(text, start, text.length() - start + 1);
    }

    static String from(String text, int start, int length) {
        checkPart(text.length(), start, length);
        return text.substring(start - 1, start - 1 + length);
    }

    /** With another text in a part of its first characters, which are those in use. */
    static String replaceUsed(String text, int used, int start, int length, String part) {
        checkPart(text.length(), 1, used);
        return replace(text, used, start, length, part);
    }

    /** With another text at the start, which has this length there. */
    static String replaceStart(String text, int length, String start) {
        return pad(left(start, length), length) + text.substring(length);
    }

    private static void checkPart(int size, int start, int length) {
        if (start < 1 || length < 1 || start - 1L + length > size) {
            throw error(new IndexOutOfBoundsException("(" + start + ":" + length + ") is not within " + size + " characters"));
        }
    }

    /** The order of two texts, as if the shorter one had spaces after it. */
    static int compare(String a, String b) {
        return compare(a, b, null);
    }

    /** The same in an order of characters, or in that of their codes if there is none. */
    static int compare(String a, String b, Order order) {
        for (int i = 0; i < Math.max(a.length(), b.length()); i++) {
            char x = i < a.length() ? a.charAt(i) : ' ', y = i < b.length() ? b.charAt(i) : ' ';
            int compared = order == null ? Character.compare(x, y) : Integer.compare(order.position(x), order.position(y));
            if (compared != 0) {
                return compared;
            }
        }
        return 0;
    }

    /**
     * [MF] A comparison with DBSPACE"MIXED" (HRCDRHCDIR2J), as compare_mixed of cobaltite-runtime: null is SPACE,
     * space the DBCS space of the system. Where the rules of the page make them equal and compare does not, they
     * are equal if the page defines the comparison; otherwise the order of compare counts where the relation, by the
     * codes of relation_holds of cobaltite-runtime, holds of it as of equal ones, and else it throws undefined, the text
     * of the refusal. An order which NATIVE"EBCDIC" leaves open is asked for as by Order.inOrder, but not where they are
     * equal by the page.
     */
    static int compareMixed(String a, String b, Order order, String space, String undefined, int relation) {
        int compared = compare(a == null ? "" : a, b == null ? "" : b, order);
        boolean isOther = compared == 0 || !mixedEqual(a, b, order, space);
        if (!isOther && undefined == null) {
            return 0;
        }
        if (order != null && holds(relation, -1) != holds(relation, 1)) {
            order.inOrder(a == null ? "" : a, b == null ? "" : b);
        }
        if (isOther) {
            return compared;
        }
        if (holds(relation, compared) == holds(relation, 0)) {
            return compared;
        }
        throw new IllegalStateException(undefined);
    }

    /** Whether a relation holds of an order, as relation_holds of cobaltite-runtime. */
    private static boolean holds(int relation, int compared) {
        switch (relation) {
            case 0: return compared < 0;
            case 1: return compared <= 0;
            case 2: return compared == 0;
            case 3: return compared != 0;
            case 4: return compared >= 0;
            default: return compared > 0;
        }
    }

    /**
     * [MF] Whether two texts are equal by DBSPACE"MIXED" (HRCDRHCDIR2J): a text is equal to SPACE (null) if it has only
     * spaces of one byte and DBCS spaces, anywhere in it; of two of different lengths without a difference within
     * the shorter, the rest of the longer is compared with SPACE so.
     */
    private static boolean mixedEqual(String a, String b, Order order, String space) {
        if (a == null || b == null) {
            return a == null && b == null || mixedSpaces(a == null ? b : a, space);
        }
        int n = Math.min(a.length(), b.length());
        for (int i = 0; i < n; i++) {
            char x = a.charAt(i), y = b.charAt(i);
            if (order == null ? x != y : order.position(x) != order.position(y)) {
                return false;
            }
        }
        return mixedSpaces(a.length() > n ? a.substring(n) : b.substring(n), space);
    }

    private static boolean mixedSpaces(String text, String space) {
        int i = 0;
        while (i < text.length()) {
            if (text.charAt(i) == ' ') {
                i++;
            } else if (text.startsWith(space, i)) {
                i += 2;
            } else {
                return false;
            }
        }
        return true;
    }

    /**
     * An order of characters other than that of their codes, which PROGRAM COLLATING SEQUENCE or
     * the COLLATING SEQUENCE of SORT gives with an ALPHABET. Several characters can have the same
     * position.
     */
    static final class Order {
        /** The position of each character, from 0, and the first character at each position. */
        private final String positions, characters;
        /** [MF] Only of NATIVE"EBCDIC", else null: the lowest and the highest place which the pages leave open for each character. */
        private final String lowest, highest;
        /** What is decided at UDI084, where such a place is needed: code, "accept" or "refuse", and the text. */
        private final String[] point;

        Order(String positions, String characters) {
            this(positions, characters, null, null, null);
        }

        /** [MF] The order of NATIVE"EBCDIC", as Collation::native_ebcdic of cobaltite-runtime has it. */
        Order(String positions, String characters, String lowest, String highest, String[] point) {
            this.positions = positions;
            this.characters = characters;
            this.lowest = lowest;
            this.highest = highest;
            this.point = point;
        }

        int position(char c) {
            return c < positions.length() ? positions.charAt(c) : c;
        }

        /** The order of two texts, as if the shorter one had spaces after it. */
        int compare(String a, String b) {
            return Cobol.compare(a, b, this);
        }

        boolean isNative() {
            return point != null;
        }

        /** The lowest and the highest place which a character can have. One which is no byte has its own code, behind all others. */
        private int[] range(char c) {
            return lowest == null || c >= lowest.length() ? new int[] {position(c), position(c)} : new int[] {lowest.charAt(c), highest.charAt(c)};
        }

        private boolean hasPlace(char c) {
            int[] range = range(c);
            return range[0] == range[1];
        }

        /** Whether a is before b wherever the pages let them be. */
        private boolean isBefore(char a, char b) {
            return range(a)[1] < range(b)[0];
        }

        /**
         * The first characters with different places in two texts, if the pages leave open which of the two is first (NATIVE"EBCDIC"); else
         * null.
         */
        char[] undecided(String a, String b) {
            for (int i = 0; isNative() && i < Math.max(a.length(), b.length()); i++) {
                char x = i < a.length() ? a.charAt(i) : ' ', y = i < b.length() ? b.charAt(i) : ' ';
                if (position(x) != position(y)) {
                    return isBefore(x, y) || isBefore(y, x) ? null : new char[] {x, y};
                }
            }
            return null;
        }

        private static final String WAY_OUT = "; an alphabet which is STANDARD-1 as COLLATING SEQUENCE gives the order of ASCII instead";

        /** UDI084 is reached: it is noted, or the program ends with this text. */
        private void ask(String text) {
            if (point[1].equals("refuse")) {
                throw new IllegalStateException(text + " (" + point[2] + ")");
            }
            noted(point[2]);
        }

        /** The order of two characters is needed which is not decided. The text names first the one without a place, or else the smaller. */
        void ask(char[] pair, boolean isRelation) {
            char a = pair[0], b = pair[1];
            boolean isTurned = hasPlace(a) == hasPlace(b) ? a > b : hasPlace(a);
            String first = byteText(isTurned ? b : a), other = byteText(isTurned ? a : b);
            ask("not supported: the order of " + first + " and " + other + " with NATIVE\"EBCDIC\", as no page gives " + first + " one place (HRLHLHACHA01)"
                + WAY_OUT + (isRelation ? "; of several values or THRU with one result, write first the one which is certain" : ""));
        }

        private static String byteText(char c) {
            return String.format("X\"%02X\"", (int) c);
        }

        /** The order of two texts for a relation which needs to know which is first: UDI084 is asked if that is not decided. */
        int inOrder(String a, String b) {
            char[] pair = undecided(a, b);
            if (pair != null) {
                ask(pair, true);
            }
            return compare(a, b);
        }

        /** ORD: the place of a character, from 1. */
        int ord(char c) {
            if (!hasPlace(c)) {
                ask("not supported: FUNCTION ORD of " + byteText(c) + " with NATIVE\"EBCDIC\", as no page gives it one place (HRLHLHACHA01)" + WAY_OUT);
            }
            return position(c) + 1;
        }

        /** CHAR: the character at this place, from 1. */
        private char characterAt(int place) {
            char c = characters.charAt(place - 1);
            if (!hasPlace(c)) {
                ask("not supported: FUNCTION CHAR of " + place + " with NATIVE\"EBCDIC\", as no page tells which byte has this place (HRLHLHACHA01)" + WAY_OUT);
            }
            return c;
        }

        /**
         * Whether the subject of a THRU can be at its lower end or behind it, by any place which the pages leave open: as may_be_between of
         * cobaltite-runtime. It never asks UDI084. space is the DBCS space with DBSPACE"MIXED", and null is SPACE then; else it is null.
         */
        boolean mayBeBetween(String subject, String low, String space) {
            return open(subject, low, space) != null || known(subject, low, space) >= 0;
        }

        /** The same for both ends. */
        boolean mayBeBetween(String subject, String low, String space, String again, String high, String highSpace) {
            if (!mayBeBetween(subject, low, space)) {
                return false;
            }
            char[] below = open(subject, low, space), above = open(again, high, highSpace);
            if (above == null && known(again, high, highSpace) > 0) {
                return false;
            }
            if (below == null || above == null) {
                return true;
            }
            // To be within, the lower end has to be before the subject and that before the higher end.
            boolean areTurned = below[1] == above[1] || isBefore(above[1], below[1]);
            boolean isSame = below[0] == above[0] || isBefore(below[0], above[0]);
            return !(areTurned && isSame);
        }

        /** Half of a THRU: the pair which is not decided. Two which DBSPACE"MIXED" makes equal are left to their comparison. */
        private char[] open(String a, String b, String space) {
            return space != null && mixedEqual(a, b, this, space) ? null : undecided(a == null ? "" : a, b == null ? "" : b);
        }

        private int known(String a, String b, String space) {
            return space != null && mixedEqual(a, b, this, space) ? 0 : compare(a == null ? "" : a, b == null ? "" : b);
        }
    }

    /**
     * TRIM of ACUCOBOL-GT with a second argument: without the first character of it at the start and at the end, as
     * TrimCharacter of cobaltite-runtime (the TRIM Function, Appendix F of extend 11.0).
     */
    static String trimCharacter(String text, String trimmed) {
        if (trimmed.isEmpty()) {
            throw new IllegalStateException("the second argument of TRIM has no character");
        }
        char c = trimmed.charAt(0);
        int start = 0;
        int end = text.length();
        while (start < end && text.charAt(start) == c) {
            start++;
        }
        while (end > start && text.charAt(end - 1) == c) {
            end--;
        }
        return text.substring(start, end);
    }

    /** Without the spaces at the start. */
    static String trimStart(String text) {
        int start = 0;
        while (start < text.length() && text.charAt(start) == ' ') {
            start++;
        }
        return text.substring(start);
    }

    /** The first character which is not a space: the one which TRIM LEADING has to know. */
    private static void checkedFirst(String text, String name) {
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == ' ') {
                continue;
            }
            if (isUnknown(c)) {
                throw new IllegalStateException(unknownText(name, UNKNOWN_REASONS.get(c)));
            }
            return;
        }
    }

    /** The last character which is not a space: the one which TRIM TRAILING has to know. */
    private static void checkedLast(String text, String name) {
        for (int i = text.length() - 1; i >= 0; i--) {
            char c = text.charAt(i);
            if (c == ' ') {
                continue;
            }
            if (isUnknown(c)) {
                throw new IllegalStateException(unknownText(name, UNKNOWN_REASONS.get(c)));
            }
            return;
        }
    }

    /** FUNCTION TRIM with only LEADING: the first character which is not a space has to be known. */
    static String trimStart(String text, String name) {
        checkedFirst(text, name);
        return trimStart(text);
    }

    /** FUNCTION TRIM with only TRAILING: the last character which is not a space has to be known. */
    static String trimEnd(String text, String name) {
        checkedLast(text, name);
        return strip(text);
    }

    /** FUNCTION TRIM of both: the first and the last characters which are not spaces have to be known. */
    static String trimBoth(String text, String name) {
        checkedFirst(text, name);
        checkedLast(text, name);
        return trimStart(strip(text));
    }

    /** The name of a module of IBM, as a dynamic CALL finds it: see ProgramNames in cobaltite-rules. */
    static String moduleName(String name) {
        String upper = upperCase(name);
        StringBuilder out = new StringBuilder(upper.length() > 8 ? upper.substring(0, 8) : upper);
        for (int i = 0; i < out.length(); i++) {
            if (out.charAt(i) == '-') {
                out.setCharAt(i, '0');
            }
        }
        if (out.length() > 0) {
            char first = out.charAt(0);
            if (!(first >= 'A' && first <= 'Z') && first != '_') {
                out.setCharAt(0, first >= '1' && first <= '9' ? (char) ('A' + first - '1') : 'J');
            }
        }
        return out.toString();
    }

    // -- names in the encoding of the source (encoded.rs; decode_strict_with of cobaltite-core) ------

    /**
     * The name of a program in the item `item`, whose characters these are, read in the encoding of the source, without
     * the spaces and NULs at its ends, as `name_of_program` of the interpreter has it. `encoding` gives the decoder of
     * {@link #nameOf} and the name under which the encoding was given, if it is not UTF-8.
     */
    static String programName(String chars, String item, String... encoding) {
        return trimmedName(nameIn(chars, "the name of the program in " + item, encoding));
    }

    /**
     * The same for the name to which the file `file` is assigned, without the spaces and NULs at its end. On UNIX its
     * bytes go to the file system as the program has them, as in the interpreter; on Windows its characters. Java gives
     * a name to the file system only as characters, which the JVM makes bytes in its encoding of file names
     * (sun.jnu.encoding): `CobolFile` checks the parts of the name which go to the file system after the filename
     * mapping (BKFHFHNAMEU002), so that an element which an environment variable maps to a path of ASCII is no matter.
     * Which of the two it is, the machine tells, not the platform of the rules: see {@link #toSystem}.
     */
    static String fileName(String chars, String file, String... encoding) {
        return trimmedEnd(nameIn(chars, "the name to which the file " + file + " is assigned", encoding));
    }

    /** `named_or` of cobaltite-runtime: the name in `chars`, or `other` while it is all spaces. */
    static String namedOr(String chars, String other) {
        return strip(chars).isEmpty() ? other : chars;
    }

    /**
     * [MF] The folder which CBL_CHANGE_DIR made the current one of the run unit (HRCLRHCALL1H), or null, as `current_folder` of
     * cobaltite-runtime: Java cannot change that of the process. The paths of the description of the input stay relative to that.
     */
    static java.nio.file.Path folder;

    /** Where a path which the program names is. */
    static java.nio.file.Path at(java.nio.file.Path path) {
        return folder == null || path.toString().isEmpty() ? path : folder.resolve(path);
    }

    /** Whether the machine has Windows, whatever platform the rules tell. */
    static boolean onWindows() {
        return System.getProperty("os.name", "").startsWith("Windows");
    }

    /** The encoding in which the JVM makes bytes of names of files and of the environment. */
    static String jnu() {
        return System.getProperty("sun.jnu.encoding", System.getProperty("file.encoding", "UTF-8"));
    }

    /** The bytes which the JVM makes of the characters `name` for the system, a character each, or null if it has not all of them. */
    static String jvmBytes(String name) {
        try {
            java.nio.ByteBuffer bytes = java.nio.charset.Charset.forName(jnu()).newEncoder()
                    .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                    .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT)
                    .encode(java.nio.CharBuffer.wrap(name));
            byte[] array = new byte[bytes.remaining()];
            bytes.get(array);
            return new String(array, java.nio.charset.StandardCharsets.ISO_8859_1);
        } catch (java.nio.charset.CharacterCodingException | IllegalArgumentException e) {
            return null;
        }
    }

    /**
     * A name or path `name`, which the program has in the bytes `own` (its characters, a byte each), as Java gives it to
     * the file system, see {@link #fileName}: on UNIX those bytes, which the JVM has to make of its characters, or it is
     * refused; on Windows its characters. That is of the machine, whatever platform the rules tell (`os_name` of
     * cobaltite-runtime).
     */
    static String toSystem(String name, String own, String what) {
        if (onWindows() || name.chars().allMatch(c -> c < 0x80)) {
            return name;
        }
        String made = jvmBytes(name);
        if (own.equals(made)) {
            return name;
        }
        throw new IllegalStateException("not supported in Java: " + what + ", " + name + ", whose bytes go to the file system of UNIX as the"
                + " program has them, X'" + hexOf(own) + "', where Java gives it characters, which the JVM makes bytes in " + jnu()
                + (made == null ? ", which has not all of them" : ", X'" + hexOf(made) + "'") + " (run Java with a locale of that encoding)");
    }

    /**
     * The bytes which the program has for the characters `name`, a character each, which it gave in the encoding of its
     * source (`encoding` as {@link #nameOf} takes it). Java has names as characters; the interpreter has the bytes. They
     * are the same where each character has one code; a character which has more than one, as X'ED40' and X'FA5C' of
     * Shift_JIS are both U+7E8A, is refused, as which the program gave is not known: `what` tells what the name is.
     */
    static String bytesIn(String name, String what, String... encoding) {
        String decoder = encoding.length > 0 ? encoding[0] : "UTF-8";
        String label = encoding.length > 1 ? encoding[1] : decoder;
        switch (decoder) {
            case "UTF-8":
                return new String(name.getBytes(java.nio.charset.StandardCharsets.UTF_8), java.nio.charset.StandardCharsets.ISO_8859_1);
            case "ISO-8859-1":
            case "US-ASCII":
                return name;
            case "Shift_JIS":
            case "EUC-JP":
                break;
            default:
                if (name.chars().allMatch(c -> c < 0x80)) {
                    return name;
                }
                throw new IllegalStateException("not supported in Java: " + what + ", read in " + label + " when the program runs: Cobol.nameOf reads only UTF-8,"
                        + " Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII");
        }
        java.util.Map<Integer, List<String>> codes = codesOf(decoder);
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < name.length(); i = name.offsetByCodePoints(i, 1)) {
            int c = name.codePointAt(i);
            List<String> all = codes.get(c);
            if (all == null) {
                throw new IllegalStateException("not supported in Java: " + what + ", " + name + ", whose character " + new String(Character.toChars(c)) + " is none of " + label);
            }
            if (all.size() > 1) {
                StringBuilder hex = new StringBuilder();
                for (String code : all) {
                    hex.append(hex.length() == 0 ? "" : " and ").append("X'").append(hexOf(code)).append("'");
                }
                throw new IllegalStateException("not supported in Java: " + what + ", " + name + ", whose character " + new String(Character.toChars(c))
                        + " is " + hex + " in " + label + ": Java has only the characters of the name, not which of these bytes the program gave, which the interpreter uses");
            }
            out.append(all.get(0));
        }
        return out.toString();
    }

    private static final java.util.Map<String, java.util.Map<Integer, List<String>>> CODES = new java.util.HashMap<>();

    /**
     * Each character of Shift_JIS or EUC-JP with its codes, as {@link #nameOf} reads them (`characters_with` of
     * cobaltite-core): one byte, two after a byte of X'80' or more, and in EUC-JP three after X'8F'.
     */
    private static synchronized java.util.Map<Integer, List<String>> codesOf(String decoder) {
        java.util.Map<Integer, List<String>> found = CODES.get(decoder);
        if (found != null) {
            return found;
        }
        java.util.Map<Integer, List<String>> codes = new java.util.HashMap<>();
        java.util.function.Consumer<String> count = chars -> {
            StringBuilder out = new StringBuilder();
            int[] bad = decoder.equals("Shift_JIS") ? shiftJisName(chars, out) : eucJpName(chars, out);
            if (bad == null && out.length() > 0 && out.codePointCount(0, out.length()) == 1) {
                codes.computeIfAbsent(out.codePointAt(0), k -> new ArrayList<>()).add(chars);
            }
        };
        for (int a = 0; a < 256; a++) {
            count.accept(String.valueOf((char) a));
        }
        for (int a = 0x80; a < 256; a++) {
            for (int b = 0; b < 256; b++) {
                count.accept(new String(new char[] {(char) a, (char) b}));
            }
        }
        if (decoder.equals("EUC-JP")) {
            for (int b = 0xA1; b <= 0xFE; b++) {
                for (int c = 0xA1; c <= 0xFE; c++) {
                    count.accept(new String(new char[] {(char) 0x8F, (char) b, (char) c}));
                }
            }
        }
        CODES.put(decoder, codes);
        return codes;
    }

    /**
     * The name of an environment variable in the item `item`, whose characters these are, read in the encoding of the
     * source without the spaces and NULs at its end, as `name_of_variable` of the interpreter has it.
     */
    static String variableName(String chars, String item, String... encoding) {
        return nameIn(trimmedEnd(chars), "the name of the environment variable in " + item, encoding);
    }

    /**
     * The environment variables which the program sets with DISPLAY UPON ENVIRONMENT-NAME and ENVIRONMENT-VALUE
     * (HRLHLHPDF80D) or SET ENVIRONMENT of GnuCOBOL, for the run unit, as `Changed` of cobaltite-runtime: the filename
     * mapping reads them before those of the system (BKFHFHNAMEU002). A name is its characters, read in the encoding
     * of the source; a value the bytes of the program, a character each, which are read when a file is mapped. The
     * interpreter has a name as the bytes of the program on UNIX: one with a character of more than one code is refused.
     */
    static final class Environment {
        private Environment() {
        }

        /** What DISPLAY UPON ENVIRONMENT-NAME had, or null. */
        private static String chosen;

        /** The encoding of the source of the program which chose it, as {@link Cobol#nameOf} takes it. */
        private static String[] chosenIn = {};

        private static final java.util.Map<String, String> SET = new java.util.HashMap<>();

        /** [MF] The variable which names the module that converts the file statuses with the directive COBFSTATCONV (HRCDRHCDIR1W). */
        private static final String STATUS_CONVERTER = "COBFSTATCONV";

        /** [MF] The first program compiled with COBFSTATCONV, or null: the run cannot set the variable of that name. */
        private static String converts;

        /**
         * [MF] Refuses the run of `program`, compiled with COBFSTATCONV, where the variable is set, also by a program or in the
         * description of the input, which is read before: the module which it names converts the file statuses, and is not called
         * here, as `refuse_status_converter` of cobaltite-runtime has it.
         */
        static void convertsFileStatus(String program) {
            if (converts == null) {
                converts = program;
            }
            String set = of(STATUS_CONVERTER);
            String module = set != null ? set : System.getenv(STATUS_CONVERTER);
            if (set == null && (module == null || module.isEmpty()) && describedEnvironment != null) {
                for (java.util.Map.Entry<String, String> e : describedEnvironment.entrySet()) {
                    if (key(e.getKey()).equals(key(STATUS_CONVERTER))) {
                        module = e.getValue();
                        break;
                    }
                }
            }
            if (module != null && !module.isEmpty()) {
                throw statusConverter(module);
            }
        }

        /** The words are those of `status_converter` of cobaltite-runtime. */
        private static IllegalStateException statusConverter(String module) {
            return new IllegalStateException("not supported: the environment variable COBFSTATCONV is " + module + ", and " + converts
                    + " was compiled with the directive COBFSTATCONV: the module which the variable names converts the file statuses"
                    + " (HRCDRHCDIR1W, BKFHFHFSTAS007), and it is not called here; unset the variable, or compile with NOCOBFSTATCONV");
        }

        /** The value which the description of the input tells, null for a variable which is not set, as `variable_in` of cobaltite_description. */
        static String described(String name) {
            for (java.util.Map.Entry<String, String> e : describedEnvironment.entrySet()) {
                if (key(e.getKey()).equals(key(name))) {
                    return e.getValue();
                }
            }
            throw new IllegalStateException("the description of the input does not tell what the environment variable " + name + " is: give its text in"
                    + " `environment`, or `false` for one which is not set, as `environment = { \"" + name + "\" = false }`");
        }

        /** For a new run unit in the same Java: no variable was set. */
        static void startAgain() {
            chosen = null;
            chosenIn = new String[0];
            converts = null;
            SET.clear();
        }

        /** The variables which programs have set, for a process which the run starts: names, and values in the bytes of the program. */
        static void forEach(java.util.function.BiConsumer<String, String> each) {
            SET.forEach(each);
        }

        /** DISPLAY UPON ENVIRONMENT-NAME. */
        static void name(String name, String... encoding) {
            chosen = name;
            chosenIn = encoding;
        }

        /** DISPLAY UPON ENVIRONMENT-VALUE. False, for ON EXCEPTION, if no name was chosen: then nothing is set. */
        static boolean setValue(String value, boolean trims) {
            if (chosen == null || chosen.isEmpty()) {
                return false;
            }
            set(chosen, value, trims, chosenIn);
            return true;
        }

        /**
         * Sets the variable `name` to `value`, up to a NUL; `trims` (GnuCOBOL) without the spaces at its end, which the
         * manual of Micro Focus tells are part of it. On UNIX the interpreter keys the variables by the bytes of the
         * program, Java by characters: a name with a character of more than one code in the encoding of the source is
         * refused (`Cobol.bytesIn`), so that two names never are one here and two there.
         */
        static void set(String name, String value, boolean trims, String... encoding) {
            if (name.isEmpty() || name.indexOf('=') >= 0 || name.indexOf('\0') >= 0) {
                throw new IllegalStateException("\"" + name + "\" cannot be the name of an environment variable");
            }
            if (!onWindows()) {
                bytesIn(name, "the name of the environment variable", encoding);
            }
            int nul = value.indexOf('\0');
            String kept = nul < 0 ? value : value.substring(0, nul);
            String given = trims ? strip(kept) : kept;
            if (converts != null && !given.isEmpty() && key(name).equals(key(STATUS_CONVERTER))) {
                throw statusConverter(given);
            }
            SET.put(key(name), given);
        }

        /** The value of the variable `name` which the program has set, as the bytes of the program, or null. */
        static String of(String name) {
            return SET.get(key(name));
        }

        /** The names of variables are the same in any case on Windows. */
        private static String key(String name) {
            return System.getProperty("os.name", "").startsWith("Windows") ? name.toUpperCase(java.util.Locale.ROOT) : name;
        }
    }

    /** The bytes of characters of data in hexadecimal, as in a literal X'..'. */
    private static String hexOf(String chars) {
        StringBuilder hex = new StringBuilder();
        for (int i = 0; i < chars.length(); i++) {
            hex.append(String.format("%02X", chars.charAt(i) & 0xFF));
        }
        return hex.toString();
    }

    /**
     * The same for the name of a method, without the spaces at its end, as `Cobol.Objects` has names: the characters of
     * its bytes in UTF-8.
     */
    static String methodName(String chars, String item, String... encoding) {
        String name = nameIn(chars, "the name of the method in " + item, encoding);
        int to = name.length();
        while (to > 0 && name.charAt(to - 1) == ' ') {
            to--;
        }
        return charsOfUtf8(name.substring(0, to));
    }

    /** As `name_in_source` of the interpreter. */
    private static String nameIn(String chars, String what, String... encoding) {
        String decoder = encoding.length > 0 ? encoding[0] : "UTF-8";
        return nameOf(chars, decoder, encoding.length > 1 ? encoding[1] : decoder, what);
    }

    /** The characters of the bytes of a text in UTF-8, a byte each, as the names of `Cobol.Objects` are. */
    static String charsOfUtf8(String text) {
        return new String(text.getBytes(java.nio.charset.StandardCharsets.UTF_8), java.nio.charset.StandardCharsets.ISO_8859_1);
    }

    /** The characters of a name without the spaces and NULs at its ends, as the interpreter takes the name of a program. */
    static String trimmedName(String chars) {
        int from = 0;
        int to = chars.length();
        while (from < to && (chars.charAt(from) == ' ' || chars.charAt(from) == '\0')) {
            from++;
        }
        while (to > from && (chars.charAt(to - 1) == ' ' || chars.charAt(to - 1) == '\0')) {
            to--;
        }
        return chars.substring(from, to);
    }

    /** The same without those at its end only, as the name of a file. */
    static String trimmedEnd(String chars) {
        int to = chars.length();
        while (to > 0 && (chars.charAt(to - 1) == ' ' || chars.charAt(to - 1) == '\0')) {
            to--;
        }
        return chars.substring(0, to);
    }

    /**
     * The name in these characters of data, a byte each, read in the encoding of the source as `decode_strict_with` of
     * cobaltite-core reads it: UTF-8, and Shift_JIS and EUC-JP of the WHATWG encoding standard, as encoding_rs has them,
     * ISO-8859-1 and US-ASCII. Bytes which are no character of it are an error which names them and where they are, as
     * a name with U+FFFD in it would be another one. `decoder` is that of encoded.rs, `label` the encoding as it was
     * given, `what` what the name is of.
     */
    static String nameOf(String chars, String decoder, String label, String what) {
        StringBuilder out = new StringBuilder(chars.length());
        int[] bad = switch (decoder) {
            case "Shift_JIS" -> shiftJisName(chars, out);
            case "EUC-JP" -> eucJpName(chars, out);
            case "ISO-8859-1" -> {
                for (int i = 0; i < chars.length(); i++) {
                    out.append((char) byteOfName(chars, i));
                }
                yield null;
            }
            case "US-ASCII" -> {
                int[] found = null;
                for (int i = 0; i < chars.length() && found == null; i++) {
                    int b = byteOfName(chars, i);
                    if (b < 0x80) {
                        out.append((char) b);
                    } else {
                        found = new int[] {i, 1};
                    }
                }
                yield found;
            }
            default -> utf8Name(chars, out);
        };
        if (bad == null) {
            return out.toString();
        }
        StringBuilder hex = new StringBuilder();
        for (int i = bad[0]; i < bad[0] + bad[1]; i++) {
            hex.append(String.format("%02X", byteOfName(chars, i)));
        }
        throw new IllegalStateException("not supported: " + what + ": bytes X'" + hex + "' at offset " + bad[0] + " are no character of " + label
                + ", the encoding in which the source is read");
    }

    /**
     * Which of these bytes start a character of the encoding, as `character_starts_with` of cobaltite-core. Only in Shift_JIS a byte of
     * ASCII can be the second one of a character; for the others only such bytes are told rightly, which are all that is asked for.
     */
    static boolean[] characterStarts(String bytes, String decoder) {
        boolean[] starts = new boolean[bytes.length()];
        for (int i = 0; i < starts.length; i++) {
            starts[i] = true;
            if (decoder.equals("Shift_JIS") && bytes.charAt(i) > 0x80 && i + 1 < starts.length) {
                StringBuilder one = new StringBuilder();
                if (shiftJisName(bytes.substring(i, i + 2), one) == null && one.length() == 1) {
                    i++;
                }
            }
        }
        return starts;
    }

    private static int byteOfName(String chars, int i) {
        return i < chars.length() ? chars.charAt(i) & 0xFF : -1;
    }

    /** UTF-8: the bad bytes are as many as `utf8_chunks` of Rust takes, the maximal part of a sequence which can begin one. */
    private static int[] utf8Name(String s, StringBuilder out) {
        int i = 0;
        while (i < s.length()) {
            int b = byteOfName(s, i);
            if (b < 0x80) {
                out.append((char) b);
                i++;
                continue;
            }
            int need;
            int low = 0x80;
            int high = 0xBF;
            int code;
            if (b >= 0xC2 && b <= 0xDF) {
                need = 1;
                code = b & 0x1F;
            } else if (b >= 0xE0 && b <= 0xEF) {
                need = 2;
                code = b & 0x0F;
                low = b == 0xE0 ? 0xA0 : 0x80;
                high = b == 0xED ? 0x9F : 0xBF;
            } else if (b >= 0xF0 && b <= 0xF4) {
                need = 3;
                code = b & 0x07;
                low = b == 0xF0 ? 0x90 : 0x80;
                high = b == 0xF4 ? 0x8F : 0xBF;
            } else {
                return new int[] {i, 1};
            }
            int j = i + 1;
            for (int k = 0; k < need; k++, j++) {
                int c = byteOfName(s, j);
                if (c < low || c > high) {
                    return new int[] {i, j - i};
                }
                code = code << 6 | c & 0x3F;
                low = 0x80;
                high = 0xBF;
            }
            out.appendCodePoint(code);
            i = j;
        }
        return null;
    }

    /** The decoder of Shift_JIS of the WHATWG encoding standard. */
    private static int[] shiftJisName(String s, StringBuilder out) {
        for (int i = 0; i < s.length(); i++) {
            int b = byteOfName(s, i);
            if (b <= 0x80) {
                out.append((char) b);
            } else if (b >= 0xA1 && b <= 0xDF) {
                out.append((char) (0xFF61 - 0xA1 + b));
            } else if (b >= 0x81 && b <= 0x9F || b >= 0xE0 && b <= 0xFC) {
                int t = byteOfName(s, i + 1);
                int c = -1;
                if (t >= 0x40 && t <= 0x7E || t >= 0x80 && t <= 0xFC) {
                    int pointer = (b - (b < 0xA0 ? 0x81 : 0xC1)) * 188 + t - (t < 0x7F ? 0x40 : 0x41);
                    // The user-defined characters, of the private use area.
                    c = pointer >= 8836 && pointer <= 10715 ? 0xE000 - 8836 + pointer : jis0208(pointer);
                }
                if (c < 0) {
                    // A byte of ASCII after it is read again.
                    return new int[] {i, t < 0x80 ? 1 : 2};
                }
                out.append((char) c);
                i++;
            } else {
                return new int[] {i, 1};
            }
        }
        return null;
    }

    /** The decoder of EUC-JP of the WHATWG encoding standard. */
    private static int[] eucJpName(String s, StringBuilder out) {
        for (int i = 0; i < s.length(); i++) {
            int b = byteOfName(s, i);
            int t = byteOfName(s, i + 1);
            if (b < 0x80) {
                out.append((char) b);
            } else if (b == 0x8E) {
                if (t < 0xA1 || t > 0xDF) {
                    return new int[] {i, t < 0x80 ? 1 : 2};
                }
                out.append((char) (0xFF61 - 0xA1 + t));
                i++;
            } else if (b == 0x8F) {
                if (t < 0xA1 || t > 0xFE) {
                    return new int[] {i, t < 0x80 ? 1 : 2};
                }
                int u = byteOfName(s, i + 2);
                int c = u >= 0xA1 && u <= 0xFE ? jis0212((t - 0xA1) * 94 + u - 0xA1) : -1;
                if (c < 0) {
                    return new int[] {i, u < 0x80 ? 2 : 3};
                }
                out.append((char) c);
                i += 2;
            } else if (b >= 0xA1 && b <= 0xFE) {
                int c = t >= 0xA1 && t <= 0xFE ? jis0208((b - 0xA1) * 94 + t - 0xA1) : -1;
                if (c < 0) {
                    return new int[] {i, t < 0x80 ? 1 : 2};
                }
                out.append((char) c);
                i++;
            } else {
                return new int[] {i, 1};
            }
        }
        return null;
    }

    private static char[] jis0208;
    private static char[] jis0212;

    /**
     * The character of a pointer of the index jis0208 of the WHATWG encoding standard, -1 for none: that of its bytes in
     * windows-31j of the JDK, whose table it is (the test names_in_source_encoding checks every one).
     */
    private static synchronized int jis0208(int pointer) {
        if (jis0208 == null) {
            jis0208 = new char[60 * 188];
            for (int p = 0; p < jis0208.length; p++) {
                int lead = p / 188;
                int trail = p % 188;
                byte[] bytes = {(byte) (lead < 0x1F ? lead + 0x81 : lead + 0xC1), (byte) (trail < 0x3F ? trail + 0x40 : trail + 0x41)};
                jis0208[p] = charOfJdk("windows-31j", bytes);
            }
        }
        return pointer < jis0208.length && jis0208[pointer] != 0 ? jis0208[pointer] : -1;
    }

    /** The same for the index jis0212, from EUC-JP of the JDK. */
    private static synchronized int jis0212(int pointer) {
        if (jis0212 == null) {
            jis0212 = new char[94 * 94];
            for (int p = 0; p < jis0212.length; p++) {
                byte[] bytes = {(byte) 0x8F, (byte) (p / 94 + 0xA1), (byte) (p % 94 + 0xA1)};
                jis0212[p] = charOfJdk("EUC-JP", bytes);
            }
        }
        return pointer < jis0212.length && jis0212[pointer] != 0 ? jis0212[pointer] : -1;
    }

    /** The one character which these bytes are in a character set of the JDK, or 0. */
    private static char charOfJdk(String set, byte[] bytes) {
        try {
            java.nio.CharBuffer chars = java.nio.charset.Charset.forName(set).newDecoder()
                    .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                    .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT)
                    .decode(java.nio.ByteBuffer.wrap(bytes));
            return chars.length() == 1 && chars.charAt(0) != '\uFFFD' ? chars.charAt(0) : 0;
        } catch (java.nio.charset.CharacterCodingException e) {
            return 0;
        }
    }

    /** The name of a program in an item, for IBM: one of those in this program, or that of a module. */
    static String calledName(String text, boolean folds, String... inner) {
        String name = text.trim();
        String own = folds ? upperCase(name) : name;
        for (String i : inner) {
            if (i.equals(own)) {
                return own;
            }
        }
        return moduleName(name);
    }

    /**
     * [MF] The name `text`, or, with "/" before it, that of the contained program among `inner` which it is but for upper and lower case:
     * the letters of these never count (HRLHLHPDFX02), and they are found first.
     */
    static String containedApart(String text, String... inner) {
        String name = upperCase(text);
        for (String i : inner) {
            if (upperCase(i).equals(name)) {
                return "/" + i;
            }
        }
        return text;
    }

    /**
     * [MF] By which name a program is there whose file has a name of its own: "own", or "file" after a CALL by the name of the file. Two names for one file
     * are the point UCA083, whose text each call brings, as `one_name` of cobaltite_runtime::programs.
     */
    static final class LoadedAs {
        private static final java.util.Map<String, String> THERE = new java.util.HashMap<>();

        private LoadedAs() {
        }

        /** A run starts, with this program if its file has a name of its own, or tells it from others of its name. */
        static void start(String... program) {
            THERE.clear();
            for (String p : program) {
                THERE.put(p, "own");
            }
        }

        /**
         * Before a CALL or CANCEL by the name of a program which another one, {@code program}, has too, and which the name of its file tells apart:
         * the run ends if that is there, by whichever name, as `no_other_copy` of cobaltite_runtime::programs.
         */
        static void noOther(String program, String text) {
            if (THERE.containsKey(program)) {
                throw new IllegalStateException(text);
            }
        }

        /** Before a CALL by the name of the program. */
        static void calls(String program, String text) {
            only(program, "own", text);
            THERE.put(program, "own");
        }

        /** Before a CALL by a pointer, which finds it by whichever name it is there. */
        static void callsByPointer(String program) {
            THERE.putIfAbsent(program, "own");
        }

        /** Before a CALL by the name of the file. */
        static void callsFile(String program, String text) {
            only(program, "file", text);
            THERE.put(program, "file");
        }

        /** Before a CANCEL by the name of the program. */
        static void cancels(String program, String text) {
            only(program, "own", text);
            THERE.remove(program);
        }

        /** Before a CANCEL by the name of the file: whether the program is there. */
        static boolean cancelsFile(String program, String text) {
            only(program, "file", text);
            return THERE.remove(program) != null;
        }

        private static void only(String program, String name, String text) {
            String there = THERE.get(program);
            if (there != null && !there.equals(name)) {
                throw new IllegalStateException(text);
            }
        }

        /**
         * Whether a name in an item, which nothing else has, is that of this file: as `by_file` of cobaltite-runtime, `routine` tells the
         * names of a routine of the library or of the run-time system; `fold`: "u" where a CALL of a literal is in capitals, "l" in small
         * letters, or ""; `anyLetters`: on Windows where letters do not count.
         */
        static boolean isFile(String name, String file, String fold, boolean anyLetters, java.util.function.Predicate<String> routine) {
            String n = Cobol.trimmedName(name);
            if (routine.test(n)) {
                return false;
            }
            String wanted = fold.equals("u") ? Cobol.upperCase(n) : fold.equals("l") ? Cobol.lowerCase(n) : n;
            return anyLetters ? wanted.toUpperCase(java.util.Locale.ROOT).equals(file.toUpperCase(java.util.Locale.ROOT)) : wanted.equals(file);
        }
    }

    /**
     * [MF] The two readings of a program name without quotation marks with CASE: the point UCA082, as `cobaltite_runtime::letters` has it. The
     * texts and what each reading finds come from the translation.
     */
    static final class Letters {
        /** Whether such names are in capitals; null while no CALL has settled it for the run. */
        static Boolean capitals;

        /** The name of a program is only asked for the point: nothing is settled by it. */
        private static boolean asks;

        /** The programs without quotation marks which the run has entered, and not cancelled since. */
        private static final java.util.Set<String> ENTERED = new java.util.HashSet<>();

        private Letters() {
        }

        /** A run starts, with this program if its name is open. */
        static void start(String... program) {
            capitals = null;
            ENTERED.clear();
            java.util.Collections.addAll(ENTERED, program);
        }

        static void enters(String program) {
            ENTERED.add(program);
        }

        static void cancelled(String program) {
            ENTERED.remove(program);
        }

        /**
         * What the name `key` finds: of each name in doubt `open` has it, what it finds as it is written and in capitals ("" for nothing), and
         * the text of the point, where U+0001 is for the name `shown` of the statement, and "answered" if a routine or a class extension answers
         * the name, so that the run would go on without a program. "!" before a text: the run ends with it and the name.
         * `goesOn`: the run would go on where nothing is found. Another name is what it finds itself.
         */
        static String find(String key, String shown, boolean goesOn, String... open) {
            return find(key, shown, goesOn, null, open);
        }

        /** The same for a CANCEL, which does nothing by both readings for a program which was not entered. `classes` has the class of each. */
        static String cancel(String key, String shown, java.util.Map<String, String> classes, String... open) {
            return find(key, shown, true, classes, open);
        }

        private static String find(String key, String shown, boolean goesOn, java.util.Map<String, String> classes, String... open) {
            for (int i = 0; i < open.length; i += 5) {
                if (!open[i].equals(key)) {
                    continue;
                }
                String written = open[i + 1];
                String other = open[i + 2];
                if (capitals == null && !written.equals(other)) {
                    boolean isOne = written.isEmpty() || other.isEmpty();
                    String only = written.isEmpty() ? other : written;
                    if (isOne && classes != null && classes.containsKey(only) && !ENTERED.contains(classes.get(only))) {
                        return "";
                    }
                    if (goesOn || !isOne || asks || !open[i + 4].isEmpty()) {
                        throw new IllegalStateException(open[i + 3].replace("\u0001", shown));
                    }
                    capitals = written.isEmpty();
                }
                String found = capitals != null && capitals ? other : written;
                if (found.startsWith("!")) {
                    throw new IllegalStateException(found.substring(1) + shown);
                }
                return found;
            }
            return key;
        }

        /**
         * The name in a SET ... TO ENTRY with NOCASE and FOLD-CALL-NAME"LOWER", unless it finds something in one of two ways alone: as it is
         * written, or in capitals. `stored`: the names of programs and entry points, each with the reading by which it has it ("w", "c" or "b"
         * for both), "l" if its file has "LOWER" too, else "o", and ":". A name of a contained program has "/" already.
         */
        static String ofSet(String name, String text, String... stored) {
            if (name.startsWith("/")) {
                return name;
            }
            for (String s : stored) {
                if (capitals != null && s.charAt(0) == (capitals ? 'w' : 'c')) {
                    continue;
                }
                String own = s.substring(3);
                String folded = s.charAt(1) == 'l' ? upperCase(own) : own;
                if (own.equals(name) != folded.equals(upperCase(name))) {
                    throw new IllegalStateException(text.replace("\u0002", own).replace("\u0001", name));
                }
            }
            return name;
        }

        /**
         * Whether the program of this name is executing, for "active" and "finalize" of an entryCallback (clentr01, clentr05), as `is_executing` of
         * `cobaltite_runtime::letters`: the point where the answer depends on the reading, which it does not settle.
         */
        static <T> boolean isExecuting(String method, String name, java.util.function.Function<String, T> programs, java.util.function.Predicate<T> isRunning) {
            if (capitals != null) {
                return isRunning.test(programs.apply(name));
            }
            Boolean written = isExecuting(name, programs, isRunning, false);
            Boolean other = isExecuting(name, programs, isRunning, true);
            if (written != null && written.equals(other)) {
                return written;
            }
            asks = true;
            try {
                // Several programs by both readings, or the point.
                return isRunning.test(programs.apply(name));
            } catch (IllegalStateException e) {
                throw new IllegalStateException(e.getMessage().replaceFirst("^CALL of ", "\"" + method + "\" of an entryCallback for "));
            } finally {
                asks = false;
            }
        }

        /** By one reading; null where several programs have the name. */
        private static <T> Boolean isExecuting(String name, java.util.function.Function<String, T> programs, java.util.function.Predicate<T> isRunning, boolean reading) {
            capitals = reading;
            try {
                return isRunning.test(programs.apply(name));
            } catch (IllegalStateException several) {
                return null;
            } finally {
                capitals = null;
            }
        }

        /** Before a CALL whose prototype has its name by one reading alone. */
        static void prototype(boolean counts, String text, String notYet) {
            if (capitals == null) {
                throw new IllegalStateException(text);
            }
            if (capitals != counts) {
                throw new IllegalStateException(notYet);
            }
        }
    }

    /** The same, with "/" before the name of a module, for when one of those in the program has it as well. */
    static String calledApart(String text, boolean folds, String... inner) {
        String name = text.trim();
        String own = folds ? upperCase(name) : name;
        for (String i : inner) {
            if (i.equals(own)) {
                return own;
            }
        }
        return "/" + moduleName(name);
    }

    /**
     * How a program of IBM which is also called with a literal and NODYNAM is called now, after `before`: true if
     * dynamically. Its class keeps it, so it lasts as long as the program.
     */
    static Boolean calledAs(String program, Boolean before, boolean dynamically) {
        if (before != null && before != dynamically) {
            throw new IllegalStateException("not supported: " + program
                + " is called with a literal, which with NODYNAM makes it a part of the program which calls it, and dynamically as well: then it is there twice");
        }
        return dynamically;
    }

    static String reverse(String text) {
        return new StringBuilder(text).reverse().toString();
    }

    /**
     * SUBSTITUTE, or SUBSTITUTE-CASE if {@code anyCase}: at each position the first pair is taken which fits, as in
     * substitute of cobaltite-runtime. Only the letters from a to z have another case.
     */
    static String substitute(boolean anyCase, String text, String... pairs) {
        StringBuilder out = new StringBuilder();
        int at = 0;
        while (at < text.length()) {
            int found = -1;
            for (int i = 0; i + 1 < pairs.length && found < 0; i += 2) {
                if (!pairs[i].isEmpty() && fits(text, at, pairs[i], anyCase)) {
                    found = i;
                }
            }
            if (found < 0) {
                out.append(text.charAt(at++));
            } else {
                out.append(pairs[found + 1]);
                at += pairs[found].length();
            }
        }
        return out.toString();
    }

    /** ORD-MAX or ORD-MIN of characters, counted from 1: the first of those which are the same. */
    static int placeOfText(boolean maximum, String... all) {
        return placeOfText(null, maximum, all);
    }

    /** The same in an order of characters. */
    static int placeOfText(Order order, boolean maximum, String... all) {
        int best = 0;
        for (int i = 1; i < all.length; i++) {
            int compared = compare(all[i], all[best], order);
            best = maximum ? (compared > 0 ? i : best) : (compared < 0 ? i : best);
        }
        // [MF] With NATIVE"EBCDIC" the result is certain if it is by every place which the pages leave open.
        for (int i = 0; order != null && i < all.length; i++) {
            char[] pair = i == best ? null : order.undecided(all[i], all[best]);
            if (pair != null) {
                order.ask(pair, false);
            }
        }
        return best + 1;
    }

    /** MAX or MIN of characters. */
    static String extremeText(boolean maximum, String... all) {
        return all[placeOfText(maximum, all) - 1];
    }

    /** The same in an order of characters. */
    static String extremeText(Order order, boolean maximum, String... all) {
        return all[placeOfText(order, maximum, all) - 1];
    }

    /** CHAR: the character at this place, from 1. */
    static String character(BigDecimal n) {
        return String.valueOf((char) (place(n, 256) - 1));
    }

    /** The same in an order of characters: the first one at this position. */
    static String character(Order order, BigDecimal n) {
        return String.valueOf(order.characterAt(place(n, Math.min(256, order.characters.length()))));
    }

    /** An argument of CHAR, which is a place from 1 to the last one. */
    private static int place(BigDecimal n, int last) {
        BigDecimal whole = n.setScale(0, RoundingMode.DOWN);
        if (whole.compareTo(n) != 0 || whole.compareTo(BigDecimal.ONE) < 0 || whole.compareTo(BigDecimal.valueOf(last)) > 0) {
            throw new IllegalStateException(n.toPlainString() + " is not a valid argument of the function");
        }
        return whole.intValue();
    }

    /** HEX-OF */
    static String hexadecimal(String text) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            out.append(String.format("%02X", (int) text.charAt(i)));
        }
        return out.toString();
    }

    /** BIT-OF */
    static String bits(String text) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            String bits = Integer.toBinaryString(text.charAt(i));
            out.append("0".repeat(8 - bits.length())).append(bits);
        }
        return out.toString();
    }

    /** HEX-TO-CHAR with 2 digits for a byte, and BIT-TO-CHAR with 8. */
    static String ofDigits(String text, int digits) {
        int radix = digits == 2 ? 16 : 2;
        StringBuilder out = new StringBuilder();
        for (int at = 0; at < text.length(); at += digits) {
            int value = 0;
            for (int i = at; i < at + digits; i++) {
                char c = i < text.length() ? text.charAt(i) : ' ';
                int digit = c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'z' ? c - 'a' + 10 : c >= 'A' && c <= 'Z' ? c - 'A' + 10 : radix;
                if (digit >= radix) {
                    throw new IllegalStateException("there are no bytes in \"" + text + "\"");
                }
                value = value * radix + digit;
            }
            out.append((char) value);
        }
        return out.toString();
    }

    private static boolean fits(String text, int at, String old, boolean anyCase) {
        if (at + old.length() > text.length()) {
            return false;
        }
        for (int i = 0; i < old.length(); i++) {
            char a = text.charAt(at + i);
            char b = old.charAt(i);
            if (a != b && !(anyCase && a < 128 && b < 128 && Character.toLowerCase(a) == Character.toLowerCase(b))) {
                return false;
            }
        }
        return true;
    }

    /** Only the letters from a to z: others can have several bytes, or become longer in Java. */
    static String upperCase(String text) {
        return convert(text, LOWER, UPPER);
    }

    static String lowerCase(String text) {
        return convert(text, UPPER, LOWER);
    }

    private static final String LOWER = "abcdefghijklmnopqrstuvwxyz";
    private static final String UPPER = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    static boolean isNumeric(String field) {
        return field.chars().allMatch(c -> c >= '0' && c <= '9');
    }

    /** [GC] run.zoned-moves: whether a zoned number, of digits, is a negative zero. */
    static boolean zonedNegativeZero(String field, boolean first, boolean separate) {
        if (field.isEmpty()) {
            return false;
        }
        int at = first ? 0 : field.length() - 1;
        char sign = field.charAt(at);
        if (separate ? sign != '-' : sign != 0x70) {
            return false;
        }
        for (int i = 0; i < field.length(); i++) {
            if (i != at && field.charAt(i) != '0') {
                return false;
            }
        }
        return true;
    }

    /** Whether a number with a sign is one. */
    static boolean isZoned(String field, String picture) {
        boolean hasSign = !picture.contains("+")
                || "+-".indexOf(field.charAt(picture.startsWith("+") ? 0 : field.length() - 1)) >= 0;
        return hasSign && isNumeric(digitsOf(field, picture));
    }

    /** Whether the bytes are digits with a sign after them. */
    static boolean isPacked(String field, String picture) {
        int last = field.length() - 1;
        int sign = field.charAt(last) & 15;
        boolean hasSign = sign == 0xF || (picture.startsWith("S") && (sign == 0xC || sign == 0xD));
        boolean hasDigits = field.charAt(last) >> 4 <= 9 && field.substring(0, last).chars().allMatch(c -> c >> 4 <= 9 && (c & 15) <= 9);
        int count = expand(picture.replace("S", "")).replace("V", "").length();
        if (hasDigits && sign > 9 && count % 2 == 0 && count < 38 && field.charAt(0) >> 4 != 0 && !unusedHalfIsNumeric) {
            unusedHalf(field.charAt(0) >> 4, false);
        }
        return hasSign && hasDigits;
    }

    /** The digits of a number without its sign, even if they are none. */
    private static String digitsOf(String field, String picture) {
        int last = field.length() - 1;
        if (picture.startsWith("+")) {
            return field.substring(1);
        }
        if (picture.endsWith("+")) {
            return field.substring(0, last);
        }
        return hasMinus(field, picture) ? withSign(field, picture, -0x40) : field;
    }

    /** Whether the digit with the sign tells that the number is negative. */
    private static boolean hasMinus(String field, String picture) {
        char c = field.charAt(picture.endsWith(" LEADING") ? 0 : field.length() - 1);
        return picture.startsWith("S") && c >= 'p' && c <= 'y';
    }

    /** With another character for the digit which has the sign. */
    private static String withSign(String digits, String picture, int difference) {
        int at = picture.endsWith(" LEADING") ? 0 : digits.length() - 1;
        return digits.substring(0, at) + (char) (digits.charAt(at) + difference) + digits.substring(at + 1);
    }

    /** The picture without what tells about the sign. */
    private static String withoutSign(String picture) {
        return picture.replace("S", "").replace("+", "").replace(" LEADING", "");
    }

    /** What DISPLAY shows of a field with a number: if it is none, the field as it is. */
    static String showField(String field, String picture) {
        if (!isNumeric(digitsOf(field, picture))) {
            return field;
        }
        String shown = picture.startsWith("+") ? "S" + picture.substring(1) : picture.replace(" LEADING", "");
        return show(fromZoned(field, picture, true), shown);
    }

    /** What DISPLAY shows of a field on the mainframe: the last or first digit is a letter if it has a sign. */
    static String displayField(String field, String picture) {
        String digits = digitsOf(field, picture);
        if (!picture.startsWith("S") || !isNumeric(digits)) {
            return field;
        }
        int at = picture.endsWith(" LEADING") ? 0 : digits.length() - 1;
        return digits.substring(0, at) + letter(digits.charAt(at), hasMinus(field, picture)) + digits.substring(at + 1);
    }

    static String display(long value, String picture) {
        return display(BigDecimal.valueOf(value), picture);
    }

    static String display(BigDecimal value, String picture) {
        return displayField(zoned(value, picture), picture);
    }

    /** What DISPLAY shows of a number for Micro Focus: its digits, with a sign after them, or before them if it is LEADING. */
    static String displayDigits(long value, String picture) {
        return displayDigits(BigDecimal.valueOf(value), picture);
    }

    static String displayDigits(BigDecimal value, String picture) {
        String plain = withoutSign(picture);
        BigInteger number = unscaled(value, plain);
        String digits = digits(number, plain);
        if (!picture.contains("S") && !picture.contains("+")) {
            return digits;
        }
        String sign = hasMinus(value) ? "-" : "+";
        return picture.startsWith("+") || picture.endsWith(" LEADING") ? sign + digits : digits + sign;
    }

    /** The same of a field, which is shown as it is if it has no number. */
    static String displayDigitsField(String field, String picture) {
        if (!isNumeric(digitsOf(field, picture))) {
            return field;
        }
        return displayDigits(fromZoned(field, picture), picture);
    }

    /** The digits with the sign before them, or behind them if it is TRAILING SEPARATE. */
    static String displaySignFirst(long value, String picture) {
        return displaySignFirst(BigDecimal.valueOf(value), picture);
    }

    static String displaySignFirst(BigDecimal value, String picture) {
        String digits = displayDigits(value, withoutSign(picture));
        String sign = hasMinus(value) ? "-" : "+";
        return picture.endsWith("+") ? digits + sign : sign + digits;
    }

    /** The same of a field, which is shown as it is if it has no number. */
    static String displaySignFirstField(String field, String picture) {
        if (!isNumeric(digitsOf(field, picture))) {
            return field;
        }
        return displaySignFirst(fromZoned(field, picture), picture);
    }

    /** What DISPLAY shows of a number of another form on the mainframe: only those below zero have a letter. */
    static String displayBinary(long value, String picture) {
        return displayBinary(BigDecimal.valueOf(value), picture);
    }

    static String displayBinary(BigDecimal value, String picture) {
        String plain = withoutSign(picture);
        BigInteger number = unscaled(value, plain);
        // A number with more digits than its PICTURE is shown with all of them.
        String all = number.abs().toString();
        String digits = all.length() > expand(plain).replace("V", "").length() ? all : digits(number, plain);
        int last = digits.length() - 1;
        return !hasMinus(value) ? digits : digits.substring(0, last) + letter(digits.charAt(last), true);
    }

    /** The same digits with the sign before them. */
    static String displayBinarySignFirst(long value, String picture) {
        return displayBinarySignFirst(BigDecimal.valueOf(value), picture);
    }

    static String displayBinarySignFirst(BigDecimal value, String picture) {
        return (hasMinus(value) ? "-" : "+") + displayBinary(value.abs(), picture);
    }

    private static char letter(char digit, boolean negative) {
        return (negative ? "}JKLMNOPQR" : "{ABCDEFGHI").charAt(digit - '0');
    }

    /** Whether all characters are among those of a CLASS in SPECIAL-NAMES. */
    static boolean inClass(String field, String characters) {
        for (char c : field.toCharArray()) {
            if (characters.indexOf(c) < 0) {
                return false;
            }
        }
        return true;
    }

    static boolean isAlphabetic(String field) {
        return field.chars().allMatch(c -> c == ' ' || (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z'));
    }

    static boolean isUpperCase(String field) {
        return field.chars().allMatch(c -> c == ' ' || (c >= 'A' && c <= 'Z'));
    }

    static boolean isLowerCase(String field) {
        return field.chars().allMatch(c -> c == ' ' || (c >= 'a' && c <= 'z'));
    }

    // -- STRING and UNSTRING ------------------------------------------------

    /** What comes before another text, or all if that is not there. */
    static String before(String text, String delimiter) {
        int end = find(text, delimiter, 0);
        return end < 0 ? text : text.substring(0, end);
    }

    /** The same, where a character which is not known, compared, ends the program: `name` is the text used. */
    static String before(String text, String delimiter, String name) {
        int end = findKnown(text, delimiter, 0, name);
        return end < 0 ? text : text.substring(0, end);
    }

    /** What comes after another text, or nothing if that is not there. */
    static String after(String text, String delimiter) {
        int start = find(text, delimiter, 0);
        return start < 0 ? "" : text.substring(start + delimiter.length());
    }

    /** The same, where a character which is not known, compared, ends the program: `name` is the text used. */
    static String after(String text, String delimiter, String name) {
        int start = findKnown(text, delimiter, 0, name);
        return start < 0 ? "" : text.substring(start + delimiter.length());
    }

    /** Nothing is never found. */
    private static int find(String text, String what, int from) {
        return what.isEmpty() ? -1 : text.indexOf(what, from);
    }

    /**
     * As `find`, but a comparison which reaches a character which is not known ends the program, as
     * `unknown::Symbol` in `cobaltite_runtime::unknown` makes it not known what the search finds.
     */
    private static int findKnown(String text, String what, int from, String name) {
        if (what.isEmpty()) {
            return -1;
        }
        for (int at = from; at + what.length() <= text.length(); at++) {
            boolean matches = true;
            for (int i = 0; i < what.length(); i++) {
                char c = text.charAt(at + i);
                if (isUnknown(c)) {
                    throw new IllegalStateException(unknownText(name, UNKNOWN_REASONS.get(c)));
                }
                if (c != what.charAt(i)) {
                    matches = false;
                    break;
                }
            }
            if (matches) {
                return at;
            }
        }
        return -1;
    }

    /**
     * The field with a text in it, from a position on which is counted from 1. The rest of the field stays as it is, and so
     * does all of it if the position is not in it.
     */
    static String insert(String field, int size, int position, String text) {
        if (position < 1 || position > size || text.isEmpty()) {
            return field;
        }
        int length = Math.min(text.length(), size + 1 - position);
        return replace(field, size, position, length, text.substring(0, length));
    }

    /** Whether the position is in a field, and the text fits into it from there on. */
    static boolean hasRoom(int size, int position, String text) {
        return position >= 1 && position <= size && position - 1 + text.length() <= size;
    }

    /** Where a text ends which was put into a field, so that another one can follow it. */
    static int positionAfter(int size, int position, String text) {
        return position < 1 || position > size ? position : Math.min(position + text.length(), size + 1);
    }

    /** A STRING whose items can be in its target: each is put there when its turn comes. */
    static final class Stringing {
        private final int size;
        private int position;
        private boolean overflows;

        /** Into a field of this size, from a position on which is counted from 1. */
        Stringing(int size, int position) {
            this.size = size;
            this.position = position;
            this.overflows = position < 1 || position > size;
        }

        /** The field with the next text in it; as it is after an overflow, which ends the statement. */
        String put(String field, String text) {
            if (overflows) {
                return field;
            }
            String filled = insert(field, size, position, text);
            overflows = text.length() > size + 1 - position;
            position = positionAfter(size, position, text);
            return filled;
        }

        /**
         * [MF] The same for a part of the field itself, which starts `behind` characters before the field: characters go one at a time
         * (HRLHLHPDFC07), so those which were moved are moved again where they go to starts within them.
         */
        String putOneByOne(String field, String text, int behind) {
            return put(field, movedOver(text, behind + position - 1));
        }

        /**
         * [MF] Whether it matters when the delimiter of such a part is looked for: in the characters as they were, or in those which are
         * there when their turn comes, the point URR068.
         */
        boolean movesDelimiter(String text, String delimiter, int behind) {
            int distance = behind + position - 1;
            if (overflows || !isWithin(distance, text.length())) {
                return false;
            }
            int room = size + 1 - position;
            char[] now = text.toCharArray();
            int i = 0;
            while (i < now.length && !new String(now, i, now.length - i).startsWith(delimiter)) {
                if (i < room && i + distance < now.length) {
                    now[i + distance] = now[i];
                }
                i++;
            }
            return Math.min(i, room + 1) != Math.min(before(text, delimiter).length(), room + 1);
        }

        /** For POINTER at the end. */
        int position() {
            return position;
        }

        boolean overflows() {
            return overflows;
        }
    }

    /** To take a text apart: {@code split(text).at(",").atAll(" ")}. */
    static Pieces split(String text) {
        return new Pieces(text, null);
    }

    /** The same, where a comparison reaching a character which is not known ends the program: `name` is the text used. */
    static Pieces split(String text, String name) {
        return new Pieces(text, name);
    }

    /** The pieces of a text, one after the other. */
    static final class Pieces {
        private String text;
        private final String name;
        private final List<Delimiter> delimiters = new ArrayList<>();
        private int next;
        private String delimiter = "";
        private int length;
        private int count;

        private record Delimiter(String text, boolean canRepeat) {
        }

        private Pieces(String text, String name) {
            this.text = text;
            this.name = name;
        }

        Pieces at(String text) {
            delimiters.add(new Delimiter(text, false));
            return this;
        }

        /** Several of them, one after the other, count as one. */
        Pieces atAll(String text) {
            delimiters.add(new Delimiter(text, true));
            return this;
        }

        /** Starts at this position, which is counted from 1. There are no pieces if it is not in the text. */
        Pieces from(int position) {
            next = position - 1;
            return this;
        }

        boolean hasNext() {
            return next >= 0 && next < text.length();
        }

        /** [GC] The sender is what it is now, for the next field; the delimiters are given again after this. */
        Pieces readAgain(String now) {
            text = now;
            delimiters.clear();
            return this;
        }

        /** The next piece, with all of its spaces. */
        String next() {
            if (!hasNext()) {
                throw new NoSuchElementException("there is nothing after " + next + " characters");
            }
            for (int end = next; end < text.length(); end++) {
                for (Delimiter d : delimiters) {
                    if (starts(d.text, end)) {
                        int after = end + d.text.length();
                        while (d.canRepeat && starts(d.text, after)) {
                            after += d.text.length();
                        }
                        return take(end, d.text, after);
                    }
                }
            }
            return take(text.length(), "", text.length());
        }

        /** Whether `text` from `at` starts with `what`, where a comparison reaching a character which is not known ends the program. */
        private boolean starts(String what, int at) {
            if (what.isEmpty() || at + what.length() > text.length()) {
                return false;
            }
            if (name == null) {
                return text.startsWith(what, at);
            }
            for (int i = 0; i < what.length(); i++) {
                char c = text.charAt(at + i);
                if (isUnknown(c)) {
                    throw new IllegalStateException(unknownText(name, UNKNOWN_REASONS.get(c)));
                }
                if (c != what.charAt(i)) {
                    return false;
                }
            }
            return true;
        }

        /** The next piece, or something else if there is none. */
        String next(String otherwise) {
            return hasNext() ? next() : otherwise;
        }

        /** Up to this many characters, whatever they are. */
        String next(int size) {
            int end = Math.min(next + size, text.length());
            return take(end, "", end);
        }

        private String take(int end, String at, int after) {
            String piece = text.substring(next, end);
            delimiter = at;
            length = piece.length();
            next = after;
            count++;
            return piece;
        }

        /** What was after the last piece. Nothing if that was the end of the text. */
        String delimiter() {
            return delimiter;
        }

        /** The length of the last piece, with its spaces. */
        int length() {
            return length;
        }

        /** Where the next piece starts, counted from 1. */
        int position() {
            return next + 1;
        }

        /** How many pieces there were. */
        int count() {
            return count;
        }

        /** Whether all of the text was taken. */
        boolean isAtEnd() {
            return next >= text.length() && count > 0;
        }
    }

    // -- INSPECT ------------------------------------------------------------

    /** How often there is another text in a text. */
    static int count(String text, String what) {
        int count = 0;
        for (int at = find(text, what, 0); at >= 0; at = find(text, what, at + what.length())) {
            count++;
        }
        return count;
    }

    /** The same, where a comparison reaching a character which is not known ends the program. */
    static int count(String text, String what, String name) {
        int count = 0;
        for (int at = findKnown(text, what, 0, name); at >= 0; at = findKnown(text, what, at + what.length(), name)) {
            count++;
        }
        return count;
    }

    /** How often a text starts with another one. */
    static int countLeading(String text, String what) {
        int count = 0;
        while (!what.isEmpty() && text.startsWith(what, count * what.length())) {
            count++;
        }
        return count;
    }

    /** The same, where a comparison reaching a character which is not known ends the program. */
    static int countLeading(String text, String what, String name) {
        int count = 0;
        while (!what.isEmpty() && startsWithKnown(text, what, count * what.length(), name)) {
            count++;
        }
        return count;
    }

    /** How often a text ends with another one. */
    static int countTrailing(String text, String what) {
        return countTrailing(text, what, null);
    }

    /** The same, where a comparison reaching a character which is not known ends the program. */
    static int countTrailing(String text, String what, String name) {
        return what.isEmpty() ? 0 : (text.length() - trailing(text, what, 0, text.length(), name)) / what.length();
    }

    /** Where the first of those `what` starts which follow each other up to `end`, not before `start`: `end` if there is none. */
    private static int trailing(String text, String what, int start, int end, String name) {
        int at = end;
        while (!what.isEmpty() && at - what.length() >= start
                && (name != null ? startsWithKnown(text, what, at - what.length(), name) : text.startsWith(what, at - what.length()))) {
            at -= what.length();
        }
        return at;
    }

    /** `text` from `at` starts with `what`, where a comparison reaching a character which is not known ends the program. */
    private static boolean startsWithKnown(String text, String what, int at, String name) {
        if (at + what.length() > text.length()) {
            return false;
        }
        for (int i = 0; i < what.length(); i++) {
            char c = text.charAt(at + i);
            if (isUnknown(c)) {
                throw new IllegalStateException(unknownText(name, UNKNOWN_REASONS.get(c)));
            }
            if (c != what.charAt(i)) {
                return false;
            }
        }
        return true;
    }

    /** Each character which is in {@code from} becomes the one at the same place in {@code to}. */
    static String convert(String text, String from, String to) {
        return convert(text, from, to, characters());
    }

    /** The same only for a part of the text, as {@code characters().before(" ")}. */
    static String convert(String text, String from, String to, Search part) {
        return convert(text, from, to, part, null);
    }

    /** The same, where the part has to be known: `name` is the text used. */
    static String convert(String text, String from, String to, Search part, String name) {
        checkLengths(from, to);
        int start = part.start(text, name);
        int end = part.end(text, name);
        StringBuilder out = new StringBuilder(text);
        for (int i = start; i < end; i++) {
            int at = from.indexOf(text.charAt(i));
            if (at >= 0) {
                out.setCharAt(i, to.charAt(at));
            }
        }
        return out.toString();
    }

    private static void checkLengths(String from, String to) {
        if (from.length() != to.length()) {
            throw new IllegalArgumentException(from.length() + " characters cannot be replaced by " + to.length());
        }
    }

    /** Each single character. */
    static Search characters() {
        return new Search(Search.Kind.CHARACTERS, "");
    }

    static Search all(String text) {
        return new Search(Search.Kind.ALL, text);
    }

    /** Only at the start, also several times. */
    static Search leading(String text) {
        return new Search(Search.Kind.LEADING, text);
    }

    static Search first(String text) {
        return new Search(Search.Kind.FIRST, text);
    }

    /** Only at the end, also several times. */
    static Search trailing(String text) {
        return new Search(Search.Kind.TRAILING, text);
    }

    /** What {@link #tally} and {@link #replacing} look for. */
    static final class Search {
        private enum Kind { CHARACTERS, ALL, LEADING, FIRST, TRAILING }

        private final Kind kind;
        private final String what;
        private String replacement = "";
        private String before = "";
        private String after;

        private Search(Kind kind, String what) {
            this.kind = kind;
            this.what = what;
        }

        /** To replace it by something of the same length. */
        Search by(String text) {
            checkLengths(kind == Kind.CHARACTERS ? " " : what, text);
            replacement = text;
            return this;
        }

        /** Only looks before this one, if it is there. */
        Search before(String text) {
            before = text;
            return this;
        }

        /** Only looks after this one. */
        Search after(String text) {
            after = text;
            return this;
        }

        private int end(String text, String name) {
            int at = findKnown(text, before, 0, name);
            return at < 0 ? text.length() : at;
        }

        private int start(String text, String name) {
            int at = after == null ? 0 : findKnown(text, after, 0, name);
            return Math.min(at < 0 ? text.length() : at + (after == null ? 0 : after.length()), end(text, name));
        }
    }

    /** How often each of them is in a text. What one takes is not there for those after it. */
    static int[] tally(String text, Search... all) {
        int[] counts = new int[all.length];
        inspect(text, all, true, null, (i, at) -> counts[i]++);
        return counts;
    }

    /** The same, with the name of the text for a character which is not known. */
    static int[] tally(String text, String name, Search... all) {
        int[] counts = new int[all.length];
        inspect(text, all, true, name, (i, at) -> counts[i]++);
        return counts;
    }

    /** The text with other characters for what is found. */
    static String replacing(String text, Search... all) {
        StringBuilder out = new StringBuilder(text);
        inspect(text, all, false, null, (i, at) -> out.replace(at, at + all[i].replacement.length(), all[i].replacement));
        return out.toString();
    }

    /** The same, with the name of the text for a character which is not known. */
    static String replacing(String text, String name, Search... all) {
        StringBuilder out = new StringBuilder(text);
        inspect(text, all, !replacesByPosition(all), name, (i, at) -> out.replace(at, at + all[i].replacement.length(), all[i].replacement));
        return out.toString();
    }

    /** As {@link #tally}, but each looks at all of the text, before the next one gets what is left. */
    static int[] tallyByPhrase(String text, Search... all) {
        int[] counts = new int[all.length];
        inspectByPhrase(text, all, true, null, (i, at) -> counts[i]++);
        return counts;
    }

    /** The same, with the name of the text for a character which is not known. */
    static int[] tallyByPhrase(String text, String name, Search... all) {
        int[] counts = new int[all.length];
        inspectByPhrase(text, all, true, name, (i, at) -> counts[i]++);
        return counts;
    }

    /** As {@link #replacing}, but each looks at all of the text, before the next one gets what is left. */
    static String replacingByPhrase(String text, Search... all) {
        StringBuilder out = new StringBuilder(text);
        inspectByPhrase(text, all, false, null, (i, at) -> out.replace(at, at + all[i].replacement.length(), all[i].replacement));
        return out.toString();
    }

    /** The same, with the name of the text for a character which is not known. */
    static String replacingByPhrase(String text, String name, Search... all) {
        StringBuilder out = new StringBuilder(text);
        inspectByPhrase(text, all, !replacesByPosition(all), name, (i, at) -> out.replace(at, at + all[i].replacement.length(), all[i].replacement));
        return out.toString();
    }

    /** Whether each phrase replaces each character by what it is: CHARACTERS or ALL of one character. */
    private static boolean replacesByPosition(Search[] all) {
        for (Search s : all) {
            if (s.kind == Search.Kind.CHARACTERS) {
                continue;
            }
            if (s.kind == Search.Kind.ALL && s.what.length() <= 1) {
                continue;
            }
            return false;
        }
        return true;
    }

    private interface Found {
        void found(int which, int at);
    }

    /** At each place the first one which is there takes its characters. */
    private static void inspect(String text, Search[] all, boolean check, String name, Found found) {
        int[] counts = new int[all.length];
        int[] starts = new int[all.length];
        int[] ends = new int[all.length];
        for (int i = 0; i < all.length; i++) {
            starts[i] = all[i].start(text, name);
            ends[i] = all[i].end(text, name);
        }
        // Where the next one has to be if it is a leading one.
        int[] leading = starts.clone();
        // Where the first one of the trailing ones is.
        int[] trailing = new int[all.length];
        for (int i = 0; i < all.length; i++) {
            if (all[i].kind == Search.Kind.TRAILING) {
                trailing[i] = trailing(text, all[i].what, starts[i], ends[i], check ? name : null);
            }
        }
        int at = 0;
        while (at < text.length()) {
            int taken = 0;
            for (int i = 0; i < all.length && taken == 0; i++) {
                Search s = all[i];
                int length = s.kind == Search.Kind.CHARACTERS ? 1 : s.what.length();
                boolean fits = length > 0 && at >= starts[i] && at + length <= ends[i];
                boolean isHere = fits && (s.kind != Search.Kind.LEADING || leading[i] == at)
                        && (s.kind != Search.Kind.FIRST || counts[i] == 0)
                        && (s.kind != Search.Kind.TRAILING || at >= trailing[i] && (at - trailing[i]) % length == 0)
                        && (s.kind == Search.Kind.CHARACTERS || (check && name != null ? startsWithKnown(text, s.what, at, name) : text.startsWith(s.what, at)));
                if (isHere) {
                    found.found(i, at);
                    counts[i]++;
                    taken = length;
                    leading[i] = at + length;
                }
            }
            at += Math.max(taken, 1);
        }
    }

    private static void inspectByPhrase(String text, Search[] all, boolean check, String name, Found found) {
        boolean[] isTaken = new boolean[text.length()];
        for (int i = 0; i < all.length; i++) {
            Search s = all[i];
            int length = s.kind == Search.Kind.CHARACTERS ? 1 : s.what.length();
            int start = s.start(text, name);
            int end = s.end(text, name);
            if (s.kind == Search.Kind.TRAILING) {
                // From the end: what another phrase has taken is passed over, and anything else ends it.
                while (length > 0 && end - length >= start
                        && (check && name != null ? startsWithKnown(text, s.what, end - length, name) : text.startsWith(s.what, end - length))) {
                    boolean isFree = true;
                    for (int j = end - length; j < end; j++) {
                        isFree &= !isTaken[j];
                    }
                    if (isFree) {
                        found.found(i, end - length);
                        Arrays.fill(isTaken, end - length, end, true);
                        end -= length;
                    } else {
                        end--;
                    }
                }
                continue;
            }
            int at = start;
            while (length > 0 && at + length <= end) {
                boolean isHere = s.kind == Search.Kind.CHARACTERS || (check && name != null ? startsWithKnown(text, s.what, at, name) : text.startsWith(s.what, at));
                for (int j = at; j < at + length; j++) {
                    isHere &= !isTaken[j];
                }
                if (isHere) {
                    found.found(i, at);
                    Arrays.fill(isTaken, at, at + length, true);
                    at += length;
                } else {
                    at++;
                }
                if (s.kind == (isHere ? Search.Kind.FIRST : Search.Kind.LEADING)) {
                    break;
                }
            }
        }
    }

    // -- ACCEPT, and the date and time --------------------------------------

    /**
     * [MF] JVM COBOL takes its run-time tuners from the Java properties file which COBCONFIGJVM names, not from the
     * configuration file of COBCONFIG, which is for native COBOL (HRRTRHRTCF01). No page tells the names of those
     * properties, so a run with COBCONFIGJVM is refused.
     */
    static void configurationOfJvm() {
        String file = System.getenv("COBCONFIGJVM");
        if (file != null && !file.isEmpty()) {
            System.err.println("not supported: COBCONFIGJVM names " + file + ", the Java properties file of the run-time tuners of JVM COBOL"
                    + " (HRRTRHRTCF01), and no page tells the names of its properties");
            Left.ends();
            System.exit(3);
        }
    }

    /** How to tell the platform, as `Platform::HOW_TO_SET` of cobaltite-rules. */
    private static final String HOW_TO_SET =
            "set `platform = 'windows'` or `'unix'` in a rule file, given by `--rules` or by `rules = [...]` in cobaltite.toml";

    /**
     * The file handler configuration file of Micro Focus which `cobaltite run` reads, or null if none is there, as `file` of `handler` in
     * cobaltite-runtime: that of EXTFH, else on UNIX the one in COBDIR and then `extfh.cfg` in the current folder, and on Windows the other
     * way round. Where the platform is not known (null), both are refused.
     */
    static String handlerFile(Boolean onWindows) {
        String named = System.getenv("EXTFH");
        if (named != null && !named.isEmpty() && isHandlerFile(named)) {
            return named;
        }
        String here = isHandlerFile("extfh.cfg") ? "extfh.cfg" : null;
        if (here != null && Boolean.TRUE.equals(onWindows)) {
            return here;
        }
        String inCobdir = handlerFileInCobdir(onWindows);
        if (here != null && inCobdir != null && onWindows == null) {
            throw new IllegalStateException("not supported: there are the file handler configuration files " + here + " and " + inCobdir
                    + ", and which counts depends on the platform, which is not known: on UNIX the one in COBDIR (6.1 of fhcnfg, Server Express"
                    + " 4.0 SP2), on Windows the one in the current folder (BKFHFHCNFGU002 of Visual COBOL 8.0); " + HOW_TO_SET);
        }
        return inCobdir != null ? inCobdir : here;
    }

    /** The one in the folder etc of COBDIR. With several paths there it is refused, as no page tells whether it is looked for in each. */
    private static String handlerFileInCobdir(Boolean onWindows) {
        String cobdir = System.getenv("COBDIR");
        if (cobdir == null || cobdir.isEmpty()) {
            return null;
        }
        List<String> folders = foldersOfCobdir(cobdir, onWindows);
        for (String folder : folders) {
            // The quotes around a path are no part of its name but on UNIX.
            boolean isQuoted = !Boolean.FALSE.equals(onWindows) && folder.length() > 1 && folder.startsWith("\"") && folder.endsWith("\"");
            String plain = isQuoted ? folder.substring(1, folder.length() - 1) : folder;
            String file = (plain.isEmpty() ? "." : plain) + "/etc/extfh.cfg";
            if (!isName(file) || !isHandlerFile(file)) {
                continue;
            }
            if (folders.size() == 1) {
                return file;
            }
            throw new IllegalStateException("not supported: COBDIR has several paths, " + cobdir + ", and there is " + file + ", but no page tells"
                    + " whether the file handler configuration file is looked for in each of them (BKFHFHCNFGU002 of Visual COBOL 8.0; 6.1 of"
                    + " fhcnfg, Server Express 4.0 SP2): name it in EXTFH");
        }
        return null;
    }

    /**
     * The paths of COBDIR, as `folders_of_cobdir` of cobaltite-runtime: apart by `;` on Windows and by `:` on UNIX, and where the platform is
     * not known by both, but not by a `:` after a drive letter. An empty one is the current folder.
     */
    private static List<String> foldersOfCobdir(String value, Boolean onWindows) {
        List<String> folders = new ArrayList<>();
        int start = 0;
        for (int i = 0; i <= value.length(); i++) {
            boolean parts = i == value.length();
            if (!parts) {
                char c = value.charAt(i);
                // The letter can be after a quote.
                String letter = value.substring(start, i).replaceFirst("^\"", "");
                boolean isDrive = letter.length() == 1 && (letter.charAt(0) >= 'A' && letter.charAt(0) <= 'Z' || letter.charAt(0) >= 'a' && letter.charAt(0) <= 'z');
                parts = onWindows == null ? c == ';' || c == ':' && !isDrive : c == (onWindows ? ';' : ':');
            }
            if (parts) {
                folders.add(i == start ? "." : value.substring(start, i));
                start = i + 1;
            }
        }
        return folders;
    }

    /** Whether it can be the name of a file here: a path of COBDIR which cannot has no file. */
    private static boolean isName(String file) {
        try {
            java.nio.file.Path.of(file);
            return true;
        } catch (java.nio.file.InvalidPathException e) {
            return false;
        }
    }

    /** Whether the file is there. One of which that cannot be told is taken as there, so that reading it tells why. */
    private static boolean isHandlerFile(String file) {
        try {
            java.nio.file.Path path = java.nio.file.Path.of(file);
            // A path of COBDIR can be a library, which is no folder.
            for (java.nio.file.Path above = path.getParent(); above != null; above = above.getParent()) {
                if (java.nio.file.Files.isRegularFile(above)) {
                    return false;
                }
            }
            return !java.nio.file.Files.notExists(path);
        } catch (java.nio.file.InvalidPathException e) {
            throw new IllegalStateException("the file handler configuration file " + file + " cannot be read: " + e.getMessage());
        }
    }

    /** [MF] WRITETHRU=ON in that file (HRFLRHEXFH26): under any tag it is for all files, as in `Handler` of cobaltite-runtime. */
    static boolean handlerWritesThrough;

    /**
     * [MF] The translations whose files were checked against that file, each by its class with {@code readHandlerFile}. While a program of other
     * rules runs, by which nothing reads the file, its translation is here too.
     */
    static final java.util.Set<String> HANDLED = java.util.concurrent.ConcurrentHashMap.newKeySet();

    /** [MF] Its name, null if there is none. */
    static String handlerFile;

    /** [MF] IDXFORMAT other than 0 and 8, the first with its tag, null if there is none: `index_formats` of `Handler`. */
    static String[] handlerFormat;

    /** [MF] The first tag with INTEROP=RM (GUID-D5474B13), null if there is none: `interop` of `Handler`. */
    static String handlerInterop;

    /** [MF] The first tag with KEYCHECK=ON, null if there is none, and whether one is for all files: `key_checks` of `Handler`. */
    static String handlerKeyCheck;
    static boolean handlerChecksAllKeys;

    /**
     * [MF] Reads WRITETHRU, CONVERTSTATUS, IDXFORMAT, INTEROP and KEYCHECK of the file handler configuration file when the run starts. What `parse` of
     * `handler` in cobaltite-runtime refuses of them is refused here with the same words, before the program does anything. The other options
     * are not read in Java.
     */
    static void handlerConfiguration(Boolean onWindows) {
        handlerWritesThrough = false;
        handlerFormat = null;
        handlerInterop = null;
        handlerKeyCheck = null;
        handlerChecksAllKeys = false;
        String file = handlerFile(onWindows);
        handlerFile = file;
        if (file == null) {
            return;
        }
        List<String> lines;
        try {
            lines = java.nio.file.Files.readAllLines(java.nio.file.Path.of(file), java.nio.charset.StandardCharsets.UTF_8);
        } catch (java.nio.charset.CharacterCodingException e) {
            throw new IllegalStateException("the file handler configuration file " + file + " cannot be read: stream did not contain valid UTF-8");
        } catch (IOException e) {
            throw new IllegalStateException("the file handler configuration file " + file + " cannot be read: " + e);
        }
        String tag = null;
        for (String text : lines) {
            String line = text.trim();
            int at = line.indexOf('=');
            String why = null;
            if (line.isEmpty()) {
                continue;
            }
            if (line.startsWith("[")) {
                if (line.length() > 2 && line.endsWith("]")) {
                    tag = line.substring(1, line.length() - 1);
                    continue;
                }
                why = "no page tells what it is: a tag is in square brackets (GUID-040699E3)";
            } else if (at < 0) {
                why = "it is neither a tag nor an option, and no page tells of other lines, nor of comments, in this file (GUID-040699E3, HRFLRHEXFH0P)";
            } else {
                String option = line.substring(0, at).trim();
                String known = option.toUpperCase(java.util.Locale.ROOT);
                if (!List.of("CONVERTSTATUS", "WRITETHRU", "IDXFORMAT", "INTEROP", "KEYCHECK").contains(known)) {
                    continue;
                }
                if (tag == null) {
                    why = "it is before the first tag, and no page tells to which files it applies (GUID-040699E3)";
                } else if (!option.equals(known)) {
                    why = option + " is no option of the file handler configuration file of Visual COBOL 2.3 (HRFLRHEXFH0P)";
                } else {
                    why = handlerOption(option, line.substring(at + 1).trim(), tag);
                }
            }
            if (why != null) {
                throw new IllegalStateException("not supported: the line \"" + line.replace("\\", "\\\\").replace("\"", "\\\"")
                        + "\" of the file handler configuration file " + file + ", as " + why);
            }
        }
    }

    /** Keeps an option of that file under a tag, or tells why it is refused. */
    private static String handlerOption(String option, String value, String tag) {
        boolean isForAll = tag.equalsIgnoreCase("XFH-DEFAULT");
        switch (option) {
            case "CONVERTSTATUS":
                return "what CONVERTSTATUS does is not done here (HRFLRHEXFH0V)";
            case "INTEROP":
                // The values have to be in capitals, and invalid ones are ignored.
                if (value.equals("ACU")) {
                    return "what INTEROP=ACU does is not done here (GUID-D5474B13)";
                }
                if (value.equals("RM") && handlerInterop == null) {
                    handlerInterop = tag;
                }
                return null;
            case "WRITETHRU":
                if (!value.equals("ON") && !value.equals("OFF")) {
                    return "WRITETHRU is ON or OFF (HRFLRHEXFH26)";
                }
                handlerWritesThrough |= value.equals("ON");
                return null;
            case "KEYCHECK":
                if (!value.equals("ON")) {
                    return "KEYCHECK is taken here only with its default, ON, which is what is done here (HRFLRHEXFH1C)";
                }
                handlerKeyCheck = handlerKeyCheck == null ? tag : handlerKeyCheck;
                handlerChecksAllKeys |= isForAll;
                return null;
            default:
                String digits = value.replaceFirst("^0+(?=.)", "");
                if (!digits.matches("[0-9]{1,3}") || Integer.parseInt(digits) > 255) {
                    return "its value is an integer from 0 to 255 (HRFLRHEXFH15)";
                }
                int format = Integer.parseInt(digits);
                if (format >= 17 && format <= 21 && isForAll) {
                    return "IDXFORMAT 17 to 21 cannot be under [XFH-DEFAULT] (HRFLRHEXFH15)";
                }
                if (format != 0 && format != 8 && handlerFormat == null) {
                    handlerFormat = new String[] {tag, value};
                }
                return null;
        }
    }

    /**
     * The clock of CURRENT-DATE and ACCEPT FROM DATE. The property cobaltite.clock, such as
     * {@code 2024-02-29T06:34:05.060Z,-03:30}, makes it a fixed one, already for STARTED.
     */
    static Clock clock = clockOf(System.getProperty("cobaltite.clock"));

    private static Clock clockOf(String fixed) {
        if (fixed == null) {
            return Clock.systemDefaultZone();
        }
        String[] parts = fixed.split(",");
        return Clock.fixed(java.time.Instant.parse(parts[0]), java.time.ZoneOffset.of(parts[1]));
    }

    /**
     * The time now, which the program asks for. With a description of the input it is its `now` (`Time::now` of
     * cobaltite-description): stopped at a moment, or that of the computer; without `now` the run ends here with the
     * message of the interpreter (T0461). `tick`, which lets a stopped time go on, is refused when it is read.
     */
    private static ZonedDateTime time() {
        describe();
        if (describedRun && !describedComputer) {
            if (describedClock == null) {
                throw new IllegalStateException("the program needs the date or time, but there is no `now` in the description of the input");
            }
            return ZonedDateTime.now(describedClock);
        }
        return ZonedDateTime.now(clock);
    }

    /** The date or time as digits, such as {@code now("yyyyMMdd")}. */
    static String now(String pattern) {
        return time().format(DateTimeFormatter.ofPattern(pattern));
    }

    /**
     * {@code statements::occurrences}: the number of occurrences of a table in {@code name}, which has OCCURS DEPENDING ON. Another
     * number than {@code least} to {@code max} ends the run; {@code point} is what is decided for one from 0 to below {@code least}
     * (URR060: code, "accept" or "refuse", and the text), or null where that is no point.
     */
    static int occurrences(long count, long least, long max, String[] point, String name) {
        return occurrences(BigDecimal.valueOf(count), least, max, point, name);
    }

    static int occurrences(BigDecimal count, long least, long max, String[] point, String name) {
        return within(count.toBigInteger(), 0, least, max, point,
                "the number of occurrences in " + name + " is " + count.toBigInteger() + ", and has to be from " + least + " to " + max);
    }

    /** {@code statements::within}. */
    static int within(BigInteger count, long lowest, long least, long max, String[] point, String place) {
        boolean isBelow = count.compareTo(BigInteger.valueOf(least)) < 0;
        if (isBelow || count.compareTo(BigInteger.valueOf(max)) > 0) {
            if (!isBelow || point == null || count.compareTo(BigInteger.valueOf(lowest)) < 0) {
                throw new IllegalStateException(place);
            }
            if (point[1].equals("refuse")) {
                throw new IllegalStateException(place + " (" + point[2] + ")");
            }
            noted(point[2]);
        }
        return count.intValueExact();
    }

    /** ACCEPT FROM DAY-OF-WEEK: 1 for Monday. */
    static int dayOfWeek() {
        return time().getDayOfWeek().getValue();
    }

    /** When the program started, which FUNCTION WHEN-COMPILED gives, as the interpreter does. */
    static final ZonedDateTime STARTED = ZonedDateTime.now(clock);

    /** The same as {@code now}, for when the program started. */
    static String started(String pattern) {
        // As the interpreter, whose time of the start is the stopped `now` of a description, and which asks for the
        // time where the description has no `now`.
        describe();
        return (describedRun && !describedComputer ? time() : STARTED).format(DateTimeFormatter.ofPattern(pattern));
    }

    /** The next line which is typed, as much as fits into a field. */
    static String accept(int size) {
        String line = typedLine();
        if (line == null) {
            throw new NoSuchElementException("there is nothing more to ACCEPT");
        }
        return left(line, size);
    }

    /** The next line which is typed, or an empty one at the end, as GnuCOBOL has it. */
    static String acceptLine() {
        String line = typedLine();
        return line == null ? "" : line;
    }

    /** What GnuCOBOL takes a number for which is typed: spaces and commas do not matter, and nothing at all is zero. */
    static BigDecimal typedNumber(String line) {
        String number = line.replace(" ", "").replace(",", "");
        if (number.isEmpty()) {
            return BigDecimal.ZERO;
        }
        int digits = number.replaceAll("[-+.]", "").length();
        if (!number.matches("[-+]?[0-9]*\\.?[0-9]*") || digits == 0 || digits > 38) {
            throw error(new NumberFormatException("'" + line + "' is not a number"));
        }
        return new BigDecimal(number);
    }

    /** Null at the end. */
    private static String typedLine() {
        // What was displayed before can be a question.
        System.out.flush();
        StringBuilder line = new StringBuilder();
        try {
            int c = System.in.read();
            if (c < 0) {
                return null;
            }
            while (c >= 0 && c != '\n') {
                line.append((char) c);
                c = System.in.read();
            }
        } catch (IOException e) {
            throw error(new UncheckedIOException(e));
        }
        while (line.length() > 0 && line.charAt(line.length() - 1) == '\r') {
            line.setLength(line.length() - 1);
        }
        return line.toString();
    }

    /** The day before the first one which COBOL counts. */
    private static final LocalDate DAY_ZERO = LocalDate.of(1600, 12, 31);

    /** The number of the day YYYYMMDD. 1 is the first of January of 1601. */
    static int integerOfDate(long date) {
        return checkedDay(LocalDate.of((int) (date / 10000), (int) (date / 100 % 100), (int) (date % 100)));
    }

    /** The number of the day YYYYDDD. */
    static int integerOfDay(long day) {
        return checkedDay(LocalDate.ofYearDay((int) (day / 1000), (int) (day % 1000)));
    }

    private static int checkedDay(LocalDate day) {
        if (!day.isAfter(DAY_ZERO) || day.getYear() > 9999) {
            throw new IllegalArgumentException(day + " is not from 1601 to 9999");
        }
        return (int) ChronoUnit.DAYS.between(DAY_ZERO, day);
    }

    /** An argument which has to be an integer; null if it is so large that it cannot be a date. */
    private static Long wholeArgument(BigDecimal n) {
        BigDecimal whole = n.setScale(0, RoundingMode.DOWN);
        if (whole.compareTo(n) != 0) {
            throw new IllegalArgumentException(n.toPlainString() + " is not a valid argument of the function");
        }
        return whole.abs().compareTo(BigDecimal.TEN.pow(15)) > 0 ? null : whole.longValue();
    }

    /** TEST-DATE-YYYYMMDD: 1 if the year is wrong, 2 for the month, 3 for the day. */
    static int dateError(BigDecimal number) {
        Long date = wholeArgument(number);
        if (date == null) {
            return 1;
        }
        long year = Math.floorDiv(date, 10000);
        long month = Math.floorMod(date, 10000) / 100;
        long day = Math.floorMod(date, 100);
        if (year < 1601 || year > 9999) {
            return 1;
        }
        if (month < 1 || month > 12) {
            return 2;
        }
        return day >= 1 && day <= java.time.YearMonth.of((int) year, (int) month).lengthOfMonth() ? 0 : 3;
    }

    /** TEST-DAY-YYYYDDD: 1 if the year is wrong, 2 for the day. */
    static int dayError(BigDecimal number) {
        Long day = wholeArgument(number);
        if (day == null) {
            return 1;
        }
        long year = Math.floorDiv(day, 1000);
        if (year < 1601 || year > 9999) {
            return 1;
        }
        long n = Math.floorMod(day, 1000);
        return n >= 1 && n <= java.time.Year.of((int) year).length() ? 0 : 2;
    }

    /**
     * YEAR-TO-YYYY ({@code rest} 1), DAY-TO-YYYYDDD (1000) and DATE-TO-YYYYMMDD (10000): the year with its century,
     * in the 100 years which end so many after the year now, 50 if they are not given.
     */
    static int fullYear(long rest, BigDecimal... numbers) {
        Long number = wholeArgument(numbers[0]);
        Long later = numbers.length > 1 ? wholeArgument(numbers[1]) : Long.valueOf(50);
        Long now = numbers.length > 2 ? wholeArgument(numbers[2]) : Long.valueOf(time().getYear());
        if (number == null || later == null || now == null) {
            throw new IllegalArgumentException("an argument of the function is not valid");
        }
        long year = Math.floorDiv(number, rest);
        long last = now + later;
        if (year < 0 || year > 99 || now < 1601 || now > 9999 || last < 1700 || last > 9999) {
            int wrong = year < 0 || year > 99 ? 0 : now < 1601 || now > 9999 ? 2 : 1;
            throw new IllegalArgumentException(numbers[Math.min(wrong, numbers.length - 1)].toPlainString() + " is not a valid argument of the function");
        }
        return (int) ((last - Math.floorMod(last - year, 100)) * rest + Math.floorMod(number, rest));
    }

    /** SECONDS-PAST-MIDNIGHT, with hundredths. */
    static BigDecimal secondsPastMidnight() {
        ZonedDateTime now = time();
        long hundredths = now.toLocalTime().toSecondOfDay() * 100L + now.getNano() / 10_000_000;
        return BigDecimal.valueOf(hundredths, 2);
    }

    /** FRACTION-PART */
    static BigDecimal fractionPart(BigDecimal n) {
        return n.subtract(n.setScale(0, RoundingMode.DOWN));
    }

    /** The day with this number as YYYYMMDD. */
    static int dateOfInteger(long number) {
        LocalDate day = dayOf(number);
        return (day.getYear() * 100 + day.getMonthValue()) * 100 + day.getDayOfMonth();
    }

    /** The day with this number as YYYYDDD. */
    static int dayOfInteger(long number) {
        LocalDate day = dayOf(number);
        return day.getYear() * 1000 + day.getDayOfYear();
    }

    private static LocalDate dayOf(long number) {
        LocalDate day = DAY_ZERO.plusDays(number);
        checkedDay(day);
        return day;
    }

    // -- numbers ------------------------------------------------------------

    /** A number which the program counts with, and which has to fit into its field. */
    static int counted(int value, long max) {
        return (int) counted((long) value, max);
    }

    static long counted(long value, long max) {
        if (Math.abs(value) > max) {
            throw new ArithmeticException("there is no room for " + value);
        }
        return value;
    }

    static BigDecimal counted(BigDecimal value, BigDecimal max) {
        return counted(value, max.negate(), max);
    }

    /** The same for COMP-5, which has room for one more negative number than for positive ones. */
    static int counted(int value, long min, long max) {
        return (int) counted((long) value, min, max);
    }

    static long counted(long value, long min, long max) {
        if (value < min || value > max) {
            throw new ArithmeticException("there is no room for " + value);
        }
        return value;
    }

    static BigDecimal counted(BigDecimal value, BigDecimal min, BigDecimal max) {
        if (value.compareTo(min) < 0 || value.compareTo(max) > 0) {
            throw new ArithmeticException("there is no room for " + value.toPlainString());
        }
        return value;
    }

    /** A position or a number of a paragraph, or 0, which is none, for a number which is no {@code int}. */
    static int intOrZero(long value) {
        return value == (int) value ? (int) value : 0;
    }

    static int intOrZero(BigDecimal value) {
        boolean isOne = value.signum() == 0 || value.stripTrailingZeros().scale() <= 0 && value.abs().compareTo(BigDecimal.valueOf(Integer.MAX_VALUE)) <= 0;
        return isOne ? value.intValue() : 0;
    }

    /** {@code statements::occurrence}: the index from 0 of an occurrence of {@code name}. One outside its table ends the run. */
    static int occurrence(long n, int max, String name) {
        if (n < 1 || n > max) {
            throw outsideTable(String.valueOf(n), max, name);
        }
        return (int) n - 1;
    }

    static int occurrence(BigDecimal n, int max, String name) {
        boolean isWhole = n.signum() == 0 || n.stripTrailingZeros().scale() <= 0;
        if (!isWhole || n.signum() <= 0 || n.compareTo(BigDecimal.valueOf(max)) > 0) {
            throw outsideTable(isWhole ? n.toBigInteger().toString() : "not an integer", max, name);
        }
        return n.intValue() - 1;
    }

    /**
     * [MF] The same where the item may be outside its table, but within what it is in, which {@code Area.part} looks at. A number
     * ends the run with which the place, {@code size} characters for each occurrence, would be no {@code int}: it could be a wrong one.
     */
    static int reachingOccurrence(long n, int size, int max, String name) {
        long limit = Integer.MAX_VALUE / size;
        if (n > limit || n < -limit) {
            throw outsideTable(String.valueOf(n), max, name);
        }
        return (int) n - 1;
    }

    static int reachingOccurrence(BigDecimal n, int size, int max, String name) {
        boolean isLong = (n.signum() == 0 || n.stripTrailingZeros().scale() <= 0) && n.abs().compareTo(BigDecimal.valueOf(Integer.MAX_VALUE)) <= 0;
        return isLong ? reachingOccurrence(n.longValue(), size, max, name) : occurrence(n, max, name);
    }

    /** [MF] A subscript as a number, for {@code Area.reach}: one which is not an integer ends the run. */
    static long whole(BigDecimal n, int max, String name) {
        if (n.signum() != 0 && n.stripTrailingZeros().scale() > 0) {
            throw outsideTable("not an integer", max, name);
        }
        return n.min(BigDecimal.valueOf(FAR)).max(BigDecimal.valueOf(-FAR)).longValue();
    }

    /** With such a subscript no place is in its record. */
    private static final long FAR = 1L << 31;

    /** [MF] The index from 0 of a subscript which {@code Area.reach} looks at together with the last one. */
    static int anyIndex(long n) {
        return (int) (Math.max(-Integer.MAX_VALUE, Math.min(n, Integer.MAX_VALUE)) - 1);
    }

    /**
     * The words of an index of each call which is used before this call gave it a value (T1350): the same as
     * `statements::index_not_set` of cobaltite-runtime. `table`: the table of a subscript inside or outside it, and of SEARCH;
     * null for other uses.
     */
    static String indexNotSet(String index, String table) {
        String way = "each call has its own for a table of LOCAL-STORAGE or LINKAGE.";
        if (table != null) {
            return "the index " + index + " is used for " + table + ", but was not SET since this call began: " + way
                    + " SET " + index + " before " + table + " is used, such as SET " + index + " TO 1 at the start";
        }
        return "the index " + index + " is used, but was not SET since this call began: " + way
                + " SET " + index + " before it is used, such as SET " + index + " TO 1 at the start";
    }

    /** A read of an index of each call: when this call has not SET it, tells the words of {@link #indexNotSet}. */
    static int index(int x, boolean isSet, String index) {
        if (!isSet) {
            noted(indexNotSet(index, null));
        }
        return x;
    }

    /**
     * A subscript which is an index of each call which this call has not SET: outside 1 to max, the run stops with the words
     * for the table (a run-time error if the check is asked, status 3 with NOBOUND); inside, it tells them and goes on. Gives
     * back the subscript, which it was given.
     */
    static int index(int x, boolean isSet, String index, String table, int max, boolean asked) {
        if (!isSet) {
            String text = indexNotSet(index, table);
            if (x >= 1 && x <= max) {
                noted(text);
            } else if (asked) {
                throw error(new IllegalStateException(text));
            } else {
                throw new IllegalStateException(text);
            }
        }
        return x;
    }

    /** A subscript outside its table, which the code of the program or the runtime found. */
    private static final class OutsideTable extends IndexOutOfBoundsException {
        private static final long serialVersionUID = 1L;

        final boolean isInteger;

        OutsideTable(String text, boolean isInteger) {
            super(text);
            this.isInteger = isInteger;
        }
    }

    private static IndexOutOfBoundsException outsideTable(String n, int max, String name) {
        return new OutsideTable("a subscript of " + name + " is " + n + ", and has to be from 1 to " + max, !n.startsWith("not"));
    }

    /** A position, a length or a number of lines. A number which is no {@code int} ends the run: its last bits could be one. */
    static int position(long n) {
        if (n == (int) n) {
            return (int) n;
        }
        return position(BigDecimal.valueOf(n));
    }

    static int position(BigDecimal n) {
        try {
            return n.intValueExact();
        } catch (ArithmeticException noInt) {
            throw new IndexOutOfBoundsException(n.toPlainString() + " cannot be a position, a length or a number of lines");
        }
    }

    /** The same for a position or a length of reference modification: such a part is not within its item. */
    static int positionOfPart(long n) {
        return n == (int) n ? (int) n : positionOfPart(BigDecimal.valueOf(n));
    }

    static int positionOfPart(BigDecimal n) {
        try {
            return position(n);
        } catch (IndexOutOfBoundsException noInt) {
            throw error(noInt);
        }
    }

    /** What is left of a division which is rounded down, so that it has the sign of the divisor. */
    static BigDecimal modulo(BigDecimal value, BigDecimal divisor) {
        BigDecimal rest = value.remainder(divisor);
        return rest.signum() != 0 && rest.signum() != divisor.signum() ? rest.add(divisor) : rest;
    }

    /**
     * A start or length of reference modification which may be no integer. {@code text} is that of the error, with {@code VALUE} for its
     * value: for each which is none, or with {@code nearest}, where others are rounded, for one which ends in exactly .5.
     */
    static BigDecimal position(BigDecimal value, boolean nearest, String text) {
        BigDecimal whole = value.setScale(0, RoundingMode.FLOOR);
        BigDecimal rest = value.subtract(whole);
        if (rest.signum() == 0) {
            return whole;
        }
        int order = rest.compareTo(new BigDecimal("0.5"));
        if (!nearest || order == 0) {
            BigDecimal shown = value.round(new java.math.MathContext(15, RoundingMode.HALF_UP)).stripTrailingZeros();
            if (shown.scale() <= 0) {
                // It would look like an integer.
                shown = value.round(new java.math.MathContext(15, RoundingMode.DOWN)).stripTrailingZeros();
            }
            throw new IllegalStateException(text.replace("VALUE", shown.toPlainString()));
        }
        return order < 0 ? whole : whole.add(BigDecimal.ONE);
    }

    /** [MF] '&amp;', '|' or '^' of two integers. `negative` is the text of the error for one below zero. */
    static BigDecimal bits(char operator, BigDecimal left, BigDecimal right, String negative) {
        BigInteger a = bitsOf(left, negative);
        BigInteger b = bitsOf(right, negative);
        return new BigDecimal(operator == '&' ? a.and(b) : operator == '|' ? a.or(b) : a.xor(b));
    }

    /** The same with a computed operand. `size` is the bits of the largest item used, and `beyond` the text of the error for more. */
    static BigDecimal bits(char operator, BigDecimal left, BigDecimal right, String negative, int size, String beyond) {
        BigDecimal result = bits(operator, left, right, negative);
        BigDecimal most = operator == '&' ? result : left.max(right);
        if (most.toBigIntegerExact().bitLength() > size) {
            throw new IllegalStateException(beyond);
        }
        return result;
    }

    private static BigInteger bitsOf(BigDecimal value, String negative) {
        if (value.signum() < 0) {
            throw new IllegalStateException(negative);
        }
        BigInteger all = value.toBigIntegerExact();
        if (all.bitLength() > 127) {
            throw new IllegalStateException("not supported: a number of more than 127 bits as an operand of a bitwise operator");
        }
        return all;
    }

    /** [MF] '&amp;', '|' or '^' of two boolean values, position by position. The shorter one has zeros after it. */
    static String booleans(char operator, String left, String right) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < Math.max(left.length(), right.length()); i++) {
            boolean a = i < left.length() && left.charAt(i) == '1';
            boolean b = i < right.length() && right.charAt(i) == '1';
            out.append((operator == '&' ? a && b : operator == '|' ? a || b : a != b) ? '1' : '0');
        }
        return out.toString();
    }

    /** [MF] BOOLEAN-OF-INTEGER: the low-order bits of a number. `zero` is the text of the error for 0, or null if that is accepted. */
    static String booleanOfInteger(BigDecimal value, BigDecimal positions, String zero) {
        if (value.signum() < 0) {
            throw new IllegalStateException("argument-1 of BOOLEAN-OF-INTEGER is " + value.toBigInteger() + ", and has to be a positive integer (HRLHLHPDF910)");
        }
        if (value.signum() == 0 && zero != null) {
            throw new IllegalStateException(zero);
        }
        BigInteger length = positions.toBigInteger();
        if (length.signum() < 1) {
            throw new IllegalStateException("argument-2 of BOOLEAN-OF-INTEGER is " + length + ", and has to be a positive nonzero integer (HRLHLHPDF910)");
        }
        if (length.compareTo(BigInteger.valueOf(64)) > 0) {
            throw new IllegalStateException("argument-2 of BOOLEAN-OF-INTEGER is " + length + ", and a boolean item has 64 positions at most (HRLHLHPDF40G)");
        }
        BigInteger bits = value.toBigInteger();
        StringBuilder out = new StringBuilder();
        for (int at = length.intValue() - 1; at >= 0; at--) {
            out.append(bits.testBit(at) ? '1' : '0');
        }
        return out.toString();
    }

    /** [MF] INTEGER-OF-BOOLEAN of up to 63 positions. */
    static long integerOfBoolean(String positions) {
        return Long.parseLong(positions, 2);
    }

    /** The same of more. */
    static BigDecimal bigOfBoolean(String positions) {
        return new BigDecimal(new BigInteger(positions, 2));
    }

    static BigDecimal factorial(long n) {
        if (n < 0 || n > 28) {
            throw new IllegalArgumentException("there is no room for the factorial of " + n);
        }
        BigDecimal out = BigDecimal.ONE;
        for (long i = 2; i <= n; i++) {
            out = out.multiply(BigDecimal.valueOf(i));
        }
        return out;
    }

    /** Which of the numbers is the largest, counted from 1. The first one if there are several. */
    static int placeOfMaximum(BigDecimal... all) {
        int best = 0;
        for (int i = 1; i < all.length; i++) {
            best = all[i].compareTo(all[best]) > 0 ? i : best;
        }
        return best + 1;
    }

    static int placeOfMinimum(BigDecimal... all) {
        return placeOfMaximum(Arrays.stream(all).map(BigDecimal::negate).toArray(BigDecimal[]::new));
    }

    /** A number as people write it, such as {@code " -12.50"} or {@code "12.50 CR"}. */
    static BigDecimal numval(String text) {
        return numval(text, 18);
    }

    /** With so many digits at most. */
    static BigDecimal numval(String text, int digits) {
        String number = strip(trimStart(upperCase(text)));
        boolean isNegative = false;
        if (number.startsWith("+") || number.startsWith("-")) {
            isNegative = number.startsWith("-");
            number = trimStart(number.substring(1));
        } else {
            for (String sign : new String[] {"+", "-", "CR", "DB"}) {
                if (number.endsWith(sign)) {
                    isNegative = !sign.equals("+");
                    number = strip(number.substring(0, number.length() - sign.length()));
                    break;
                }
            }
        }
        if (!number.matches("[0-9]+\\.?[0-9]*|\\.[0-9]+") || number.replace(".", "").length() > digits) {
            throw new NumberFormatException("'" + text + "' is not a number");
        }
        BigDecimal value = new BigDecimal(number);
        return isNegative ? value.negate() : value;
    }

    /** The same, also with commas and a currency sign. */
    static BigDecimal numvalC(String text, String sign) {
        if (sign.matches(" .*|.* |.*[-+.,0-9].*")) {
            throw new IllegalArgumentException("'" + sign + "' cannot be a currency sign");
        }
        String currency = "(" + java.util.regex.Pattern.quote(sign) + ")?";
        if (!text.matches(" *[+-]? *" + currency + " *([0-9]+(,[0-9]+)*(\\.[0-9]*)?|\\.[0-9]+) *([+-]|[cC][rR]|[dD][bB])? *")) {
            throw new NumberFormatException("'" + text + "' is not an amount");
        }
        return numval(text.replaceFirst(currency + " *([0-9.])", "$2").replace(",", ""));
    }

    /** NUMVAL and NUMVAL-C with DECIMAL-POINT IS COMMA. */
    static BigDecimal numvalComma(String text) {
        return withComma(text, Cobol::numval);
    }

    static BigDecimal numvalCComma(String text, String sign) {
        return withComma(text, t -> numvalC(t, sign));
    }

    /** As GnuCOBOL, which passes over the points, and over each comma after the first. */
    static BigDecimal numvalCommaOnly(String text) {
        return withCommaOnly(text, Cobol::numval);
    }

    static BigDecimal numvalCCommaOnly(String text, String sign) {
        return withCommaOnly(text, t -> numvalC(t, sign));
    }

    static BigDecimal withCommaOnly(String text, java.util.function.Function<String, BigDecimal> read) {
        String read1 = text.replace(".", "");
        int at = read1.indexOf(',') + 1;
        return with(text, at == 0 ? read1 : read1.substring(0, at - 1) + '.' + read1.substring(at).replace(",", ""), read);
    }

    /** What {@code read} finds in the text with its commas and points exchanged; a message has the text itself. */
    static BigDecimal withComma(String text, java.util.function.Function<String, BigDecimal> read) {
        return with(text, text.replace(',', '\0').replace('.', ',').replace('\0', '.'), read);
    }

    private static BigDecimal with(String text, String exchanged, java.util.function.Function<String, BigDecimal> read) {
        try {
            return read.apply(exchanged);
        } catch (NumberFormatException e) {
            throw new NumberFormatException(e.getMessage().replace("'" + exchanged + "'", "'" + text + "'"));
        }
    }

    /** Whether there are no more digits than this before the decimal point. */
    static boolean fits(long value, int digits) {
        // The lowest number has no absolute value in a long.
        return digits > 18 || value != Long.MIN_VALUE && Math.abs(value) < BigInteger.TEN.pow(digits).longValue();
    }

    static boolean fits(BigDecimal value, int digits) {
        return value.abs().compareTo(BigDecimal.TEN.pow(digits)) < 0;
    }

    /** What a COMP-5 item with decimals keeps of a number which is too large. */
    static BigDecimal lowestBytes(BigDecimal value, int decimals, int size) {
        int bits = 8 * size;
        BigInteger all = BigInteger.ONE.shiftLeft(bits);
        BigInteger number = value.setScale(decimals, RoundingMode.DOWN).unscaledValue().mod(all);
        return new BigDecimal(number.testBit(bits - 1) ? number.subtract(all) : number, decimals);
    }

    /** The same for one without a sign. */
    static BigDecimal lowestBytesUnsigned(BigDecimal value, int decimals, int size) {
        BigInteger number = value.setScale(decimals, RoundingMode.DOWN).unscaledValue();
        return new BigDecimal(number.mod(BigInteger.ONE.shiftLeft(8 * size)), decimals);
    }

    /** Whether a COMP-5 item has room for a number, of which it keeps the size if it has no sign. */
    static boolean fitsBytes(BigDecimal value, int decimals, int size, boolean isSigned) {
        BigInteger number = value.setScale(decimals, RoundingMode.DOWN).unscaledValue();
        return isSigned ? number.bitLength() < 8 * size : number.abs().bitLength() <= 8 * size;
    }

    /** Only the last digits before the decimal point, and the first ones after it, as they fit into a field. */
    static BigDecimal truncate(BigDecimal value, int digits, int decimals) {
        return signedAs(value.setScale(decimals, RoundingMode.DOWN).remainder(BigDecimal.TEN.pow(digits)), value);
    }

    // -- size errors without ON SIZE ERROR ------------------------------------

    /*
     * A size error of an arithmetic statement without ON SIZE ERROR, where the rules leave the value of the target
     * undefined (Micro Focus: "the value of those resultant-identifier(s) affected is undefined",
     * yaGIFm~isanvDJYFRzN45g), ends the run with the message {@code text}, as check_result of cobaltite-runtime
     * does; otherwise these give the value back.
     */

    /** The value, which has to have no more than {@code digits} digits before the decimal point. */
    static int undefined(int value, int digits, String text) {
        undefined(BigDecimal.valueOf(value), digits, text);
        return value;
    }

    static long undefined(long value, int digits, String text) {
        undefined(BigDecimal.valueOf(value), digits, text);
        return value;
    }

    static BigDecimal undefined(BigDecimal value, int digits, String text) {
        if (value.abs().compareTo(BigDecimal.ONE.scaleByPowerOfTen(digits)) >= 0) {
            throw new IllegalStateException(text);
        }
        return value;
    }

    /**
     * The value for a binary item of {@code size} bytes which keeps what fits them (NOTRUNC, COMP-5, COMP-X), as
     * Number::cuts of cobaltite-runtime: a size error is a value beyond the bytes, and for COMP-5 which "wraps"
     * ({@code wrapped}) one which is also beyond the {@code digits} of its picture.
     */
    static int undefinedBytes(int value, int decimals, int size, boolean signed, boolean wrapped, int digits, String text) {
        undefinedBytes(BigDecimal.valueOf(value), decimals, size, signed, wrapped, digits, text);
        return value;
    }

    static long undefinedBytes(long value, int decimals, int size, boolean signed, boolean wrapped, int digits, String text) {
        undefinedBytes(BigDecimal.valueOf(value), decimals, size, signed, wrapped, digits, text);
        return value;
    }

    static BigDecimal undefinedBytes(BigDecimal value, int decimals, int size, boolean signed, boolean wrapped, int digits, String text) {
        BigInteger number = value.setScale(decimals, RoundingMode.DOWN).unscaledValue();
        if (!signed && !wrapped) {
            number = number.abs();
        }
        int bits = 8 * size;
        boolean within = signed ? number.bitLength() < bits : number.signum() >= 0 && number.bitLength() <= bits;
        boolean beyondPicture = number.abs().compareTo(BigInteger.TEN.pow(digits)) >= 0;
        if (!within && (beyondPicture || !wrapped)) {
            throw new IllegalStateException(text);
        }
        return value;
    }

    /** A constant which is a size error there, as a value of the type of the item. */
    static int undefinedInt(String text) {
        throw new IllegalStateException(text);
    }

    static long undefinedLong(String text) {
        throw new IllegalStateException(text);
    }

    static BigDecimal undefinedBig(String text) {
        throw new IllegalStateException(text);
    }

    /**
     * [MF] The digits of a binary item, without its sign: one with more digits than its picture is UAR013. `point` is what is
     * decided at it: code, "accept" or "refuse", and the text (`Number::characters` of the interpreter).
     */
    static String digitsOfPicture(BigDecimal value, int count, String[] point) {
        BigInteger all = value.toBigInteger().abs();
        if (all.compareTo(BigInteger.TEN.pow(count)) >= 0) {
            if (point[1].equals("refuse")) {
                throw new IllegalStateException("not supported: moving a binary item with the value " + all + " to characters, or comparing it with them, as its picture or its type has "
                    + count + " digits and no page tells what becomes of the others (HRLHLHPDFA02, HRLHLHPDF60C) (" + point[2] + ")");
            }
            noted(point[2]);
        }
        return digits(value, count);
    }

    static String digitsOfPicture(long value, int count, String[] point) {
        return digitsOfPicture(BigDecimal.valueOf(value), count, point);
    }

    /** The digits of an integer, without its sign. */
    static String digits(BigDecimal value, int count) {
        String all = value.toBigInteger().abs().toString();
        return all.length() >= count ? all.substring(all.length() - count) : "0".repeat(count - all.length()) + all;
    }

    static String digits(long value, int count) {
        String all = Long.toString(value).replace("-", "");
        return all.length() >= count ? all.substring(all.length() - count) : "0".repeat(count - all.length()) + all;
    }

    /**
     * The characters which INSPECT sees of a zoned number with a sign: its digits without the sign, also if they
     * are no digits (as {@code Number::characters} of the interpreter).
     */
    static String fieldDigits(String field, String picture) {
        return digitsOf(field, picture);
    }

    /**
     * The field of a zoned number with a sign after INSPECT REPLACING or CONVERTING changed its digits to
     * {@code digits}: the sign stays as it is, also if all digits become zeros, and only digits can go where
     * a character is changed (as {@code Number::put_characters} of the interpreter).
     */
    static String putDigits(String field, String digits, String picture, String name) {
        String old = digitsOf(field, picture);
        for (int i = 0; i < old.length(); i++) {
            char c = digits.charAt(i);
            if (c != old.charAt(i) && (c < '0' || c > '9')) {
                throw new IllegalArgumentException(name + " has a sign, and can only get digits from INSPECT");
            }
        }
        if (picture.startsWith("+")) {
            return field.charAt(0) + digits;
        }
        if (picture.endsWith("+")) {
            return digits + field.charAt(field.length() - 1);
        }
        return hasMinus(field, picture) ? withSign(digits, picture, 0x40) : digits;
    }

    /**
     * The number in a field with text, as an unsigned integer of its last 31 characters, read as the interpreter reads
     * a zoned number (by {@link #readsLowBits}).
     */
    static BigDecimal number(String field) {
        return number(field, 31);
    }

    /** As {@link #number(String)}, of its last {@code most} characters. */
    static BigDecimal number(String field, int most) {
        String last = field.substring(Math.max(0, field.length() - most));
        return last.isEmpty() ? BigDecimal.ZERO : fromZoned(last, "9(" + last.length() + ")");
    }

    /**
     * [GC] The number which characters are when they are moved to a number with {@code scale} decimals, as cobc 3.2 makes it
     * (`characters_moved` of cobaltite-runtime): digits with one sign before them and one point, and anywhere spaces, tabs,
     * line ends and the other one of point and comma. Others are zero, but refused for an integer of USAGE DISPLAY.
     * {@code commaIsPoint}: the program with the statement has DECIMAL-POINT IS COMMA.
     */
    static BigDecimal movedCharacters(String text, int scale, boolean isZonedInteger, boolean commaIsPoint) {
        StringBuilder whole = new StringBuilder();
        StringBuilder decimals = new StringBuilder();
        char sign = ' ';
        boolean hasPoint = false;
        boolean isNumber = true;
        for (int i = 0; i < text.length() && isNumber; i++) {
            char c = text.charAt(i);
            boolean isMark = c == '.' || c == ',';
            if (c >= '0' && c <= '9') {
                (hasPoint ? decimals : whole).append(c);
            } else if (isMark && c == (commaIsPoint ? ',' : '.')) {
                isNumber = !hasPoint;
                hasPoint = true;
            } else if ((c == '+' || c == '-') && sign == ' ' && whole.length() == 0 && !hasPoint) {
                sign = c;
            } else {
                isNumber = isMark || c == ' ' || c >= '\t' && c <= '\r';
            }
        }
        if (!isNumber) {
            if (isZonedInteger) {
                throw new IllegalStateException("not supported: a MOVE of characters which are no number to an integer of USAGE DISPLAY: cobc 3.2 leaves some "
                        + "of their digits or zero there, by rules which are not followed (docs/dialects/compatibility/execution.md)");
            }
            return BigDecimal.ZERO.setScale(scale);
        }
        decimals.setLength(Math.min(decimals.length(), scale));
        String last = whole.substring(Math.max(0, whole.length() - (38 - scale)));
        BigDecimal value = new BigDecimal(new BigInteger("0" + last + decimals), decimals.length()).setScale(scale);
        return sign == '-' ? value.negate() : value;
    }

    /** As DISPLAY shows a number with a picture such as S9(5)V99, or 9(5)+ with the sign at the end. */
    static String show(long value, String picture) {
        return show(BigDecimal.valueOf(value), picture);
    }

    /** A binary item cut to its picture: its last digits, with the sign of the whole value as runtime `display` gives. */
    static String showCut(long value, long limit, String picture) {
        return showCut(BigDecimal.valueOf(value), limit, picture);
    }

    static String showCut(BigDecimal value, long limit, String picture) {
        String all = expand(withoutSign(picture));
        int point = all.indexOf('V');
        int decimals = point < 0 ? 0 : all.length() - point - 1;
        int count = point < 0 ? all.length() : all.length() - 1;
        // The field can have fewer decimals than the picture: 0.07 for V999.
        BigInteger unscaled = value.setScale(decimals, RoundingMode.DOWN).unscaledValue().abs().remainder(BigInteger.valueOf(limit));
        String digits = unscaled.toString();
        digits = "0".repeat(Math.max(0, count - digits.length())) + digits;
        String sign = hasMinus(value) ? "-" : "+";
        int before = digits.length() - decimals;
        String shown = digits.substring(0, before) + (decimals > 0 ? "." + digits.substring(before) : "");
        return picture.startsWith("S") ? sign + shown : picture.endsWith("+") ? shown + sign : shown;
    }

    static String show(BigDecimal value, String picture) {
        String all = expand(withoutSign(picture));
        int point = all.indexOf('V');
        int decimals = point < 0 ? 0 : all.length() - point - 1;
        int count = point < 0 ? all.length() : all.length() - 1;
        BigInteger unscaled = value.setScale(decimals, RoundingMode.DOWN).unscaledValue();
        String digits = unscaled.abs().toString();
        digits = "0".repeat(Math.max(0, count - digits.length())) + digits;
        String sign = hasMinus(value) && (unscaled.signum() != 0 || value instanceof NegativeZero) ? "-" : "+";
        int before = digits.length() - decimals;
        String shown = digits.substring(0, before) + (decimals > 0 ? "." + digits.substring(before) : "");
        return picture.startsWith("S") ? sign + shown : picture.endsWith("+") ? shown + sign : shown;
    }

    static String showScaled(long value, String picture, int scale) {
        return show(BigDecimal.valueOf(value, scale), picture);
    }

    /** [GC] The raw bytes of a native number field, as characters, in the order of the machine. */
    static String nativeRaw(long value, int size, boolean isLittle) {
        byte[] bytes = new byte[size];
        for (int i = 0; i < size; i++) {
            bytes[isLittle ? i : size - 1 - i] = (byte) (value >>> (8 * i));
        }
        return new String(bytes, java.nio.charset.StandardCharsets.ISO_8859_1);
    }

    static String nativeRaw(BigDecimal value, int size, boolean isLittle) {
        return nativeRaw(value.toBigInteger().longValue(), size, isLittle);
    }

    static String nativeRaw(BigInteger value, int size, boolean isLittle) {
        return nativeRaw(value.longValue(), size, isLittle);
    }

    /** [GC] The bytes of a COMP-5 number as its digits, cut to this many when asked. */
    static String nativeDigits(String bytes, int digits, boolean truncate, boolean isLittle) {
        BigInteger value = BigInteger.ZERO;
        if (isLittle) {
            for (int i = 0; i < bytes.length(); i++) {
                value = value.add(BigInteger.valueOf(bytes.charAt(i) & 0xFF).shiftLeft(8 * i));
            }
        } else {
            for (int i = 0; i < bytes.length(); i++) {
                value = value.shiftLeft(8).add(BigInteger.valueOf(bytes.charAt(i) & 0xFF));
            }
        }
        if (truncate) {
            value = value.mod(BigInteger.TEN.pow(digits));
        }
        String text = value.toString();
        return "0".repeat(Math.max(0, digits - text.length())) + text;
    }

    /**
     * As DISPLAY shows a number with P in its picture: {@code value} is what its field holds (its digits, with
     * the sign), and the picture has the zeros which P stands for, or the point before them (S99P as S999,
     * PP99 as V9999).
     */
    static String showScaled(BigDecimal value, String picture, int scale) {
        return show(value.movePointLeft(scale), picture);
    }

    /** The same of a zoned field, whose picture is {@code digits}: if it is no number, the field as it is. */
    static String showScaledField(String field, String digits, String picture, int scale) {
        if (!isNumeric(digitsOf(field, digits))) {
            return field;
        }
        return showScaled(fromZoned(field, digits, true), picture, scale);
    }

    // -- COMP-1 and COMP-2 --------------------------------------------------
    // They are float and double. What is computed from them has all digits, and is cut off to be stored in them.

    /** The same number. */
    static BigDecimal exact(double value) {
        return new BigDecimal(valid(value));
    }

    /** The number itself. Other bytes can have been moved to its group. */
    static double valid(double value) {
        if (!Double.isFinite(value)) {
            throw error(new NumberFormatException(value + " is not a valid number"));
        }
        return value + 0.0; // never -0.0
    }

    static float valid(float value) {
        return (float) valid((double) value);
    }

    /** The next double which is not further from zero. */
    static double toDouble(BigDecimal value) {
        return finite(nearestToZero(value));
    }

    /** This one is rounded, after the same digits were cut off as for a double. */
    static float toFloat(BigDecimal value) {
        return (float) finite((float) nearestToZero(value));
    }

    static float toFloat(double value) {
        return (float) finite((float) valid(value));
    }

    /**
     * The nearest double, an even one where two are as near: a receiver of arithmetic of Micro Focus, whose result
     * "is always rounded" (HRLHLHDPF60R), as Floating::put_nearest of cobaltite-runtime has it.
     */
    static double nearestDouble(BigDecimal value) {
        // Parsing a decimal rounds it so.
        return finite(Double.parseDouble(value.toString()));
    }

    /** The same for a float, rounded once. */
    static float nearestFloat(BigDecimal value) {
        return (float) finite(Float.parseFloat(value.toString()));
    }

    /**
     * `as_oracle`: the binary number which the client of Oracle gives for a NUMBER, often not the nearest one (measured,
     * design/probes/procobol-sqlca/m16.py, oci-16.txt): the first 8 digits of base 100 in groups of 4 from the last one, each times its power of 100;
     * the 9th rounds where the first one is below 10; beyond the exponent 15 the sum is multiplied with 100 to the 64, 32, ... 1.
     */
    static double asOracle(BigDecimal value) {
        if (value.signum() == 0) {
            return 0.0;
        }
        String digits = value.unscaledValue().abs().toString();
        // The power of 100 of the last pair of digits.
        int last = -value.scale();
        if (last % 2 != 0) {
            digits += "0";
            last--;
        }
        last /= 2;
        if (digits.length() % 2 != 0) {
            digits = "0" + digits;
        }
        int size = digits.length() / 2;
        int exponent = last + size - 1;
        int[] pairs = new int[size];
        for (int i = 0; i < size; i++) {
            pairs[i] = Integer.parseInt(digits.substring(2 * i, 2 * i + 2));
        }
        while (pairs[size - 1] == 0) {
            size--;
        }
        int start = Math.max(-15, Math.min(15, exponent));
        int first = Math.min(size, 8);
        double sum = 0.0;
        for (int i = 0; i < first;) {
            int end = i + ((first - i) % 4 == 0 ? 4 : (first - i) % 4);
            int group = 0;
            for (; i < end; i++) {
                group = group * 100 + pairs[i];
            }
            sum += group * powerOf100(start + 1 - end);
        }
        if (pairs[0] < 10 && size > 8 && pairs[8] >= 50) {
            sum += powerOf100(start - 7);
        }
        int beyond = Math.abs(exponent - start);
        for (int bit = 64; bit > 0; bit /= 2) {
            if ((beyond & bit) != 0) {
                sum *= powerOf100(exponent > 0 ? bit : -bit);
            }
        }
        return value.signum() < 0 ? -sum : sum;
    }

    private static double powerOf100(int n) {
        return Double.parseDouble("1e" + 2 * n);
    }

    static boolean fitsDouble(BigDecimal value) {
        return Double.isFinite(nearestToZero(value));
    }

    static boolean fitsFloat(BigDecimal value) {
        return Float.isFinite((float) nearestToZero(value));
    }

    static double finite(double value) {
        if (!Double.isFinite(value)) {
            throw new ArithmeticException("a number is too large for COMP-1 or COMP-2");
        }
        return value;
    }

    private static double nearestToZero(BigDecimal value) {
        if (value.signum() == 0) {
            return 0;
        }
        BigInteger above = value.unscaledValue().abs();
        BigInteger below = BigInteger.ONE;
        if (value.scale() < 0) {
            above = above.multiply(BigInteger.TEN.pow(-value.scale()));
        } else {
            below = BigInteger.TEN.pow(value.scale());
        }
        // So that the quotient has 54 or 55 bits, of which a double has 53.
        int shift = 54 - (above.bitLength() - below.bitLength());
        BigInteger quotient = shift >= 0 ? above.shiftLeft(shift).divide(below) : above.divide(below.shiftLeft(-shift));
        int extra = quotient.bitLength() - 53;
        int power = Math.max(-2200, Math.min(2200, extra - shift));
        // In two steps, as the power alone can be too small.
        double size = quotient.shiftRight(extra).longValue() * Math.scalb(1.0, power / 2) * Math.scalb(1.0, power - power / 2);
        return value.signum() < 0 ? -size : size;
    }

    /** Micro Focus with ARITHMETIC"MF": the first 40 digits, wherever the decimal point is. */
    static final MathContext FORTY = new MathContext(40, RoundingMode.DOWN);

    /** The first 40 digits of a number which can have more of them, with the decimals it had. */
    static BigDecimal forty(BigDecimal value) {
        return value.round(FORTY).setScale(value.scale());
    }

    /** Micro Focus with ARITHMETIC"MF": the first 39 digits of a numeric function result, wherever the point is
     * (HRLHLHCLANU038, pzm1742953020927). */
    static final MathContext THIRTY_NINE = new MathContext(39, RoundingMode.DOWN);

    /** The first 39 digits of a function result which can have more of them, with the decimals it had. */
    static BigDecimal thirtyNine(BigDecimal value) {
        return value.round(THIRTY_NINE).setScale(value.scale());
    }

    /** A quotient with its first 40 digits. */
    static BigDecimal fortyQuotient(BigDecimal a, BigDecimal b) {
        return a.divide(b, FORTY);
    }

    /** With 38 decimals, and more if the first number has more of them than the second one. */
    static BigDecimal quotient(BigDecimal a, BigDecimal b) {
        return a.divide(b, 38 + Math.max(a.scale() - b.scale(), 0), RoundingMode.DOWN);
    }

    /** The order of two numbers, which are also equal if they differ by less than a ten millionth of the first one. */
    static int compareFloating(double a, double b) {
        double difference = Math.abs(valid(a) - valid(b));
        return a == b || difference < 1e-7 * Math.abs(a) ? 0 : Double.compare(a, b);
    }

    /**
     * How GnuCOBOL shows what a function of numbers gives: with as many digits as a binary number which has room for
     * it, or as are needed. {@code readable}: with a point, and the sign in front.
     */
    static String shownComputed(BigDecimal value, boolean readable) {
        BigDecimal number = value.signum() == 0 ? BigDecimal.ZERO.setScale(Math.max(0, value.scale())) : value;
        if (number.scale() > 0) {
            number = number.stripTrailingZeros();
        }
        if (number.scale() < 0) {
            number = number.setScale(0);
        }
        BigInteger digits = number.unscaledValue();
        int scale = number.scale();
        boolean isNegative = digits.signum() < 0;
        int width;
        boolean isBinary = true;
        if (digits.bitLength() <= 31 && scale < 10) {
            // Of the numbers in 4 bytes only 9 digits are shown. More are lost there in cobc 3.2.
            width = readable ? 9 : 10;
        } else if (digits.bitLength() <= 63 && scale < 19) {
            width = 20;
        } else {
            width = Math.max(scale, (int) (digits.abs().bitLength() * Math.log10(2)) + 1);
            isBinary = false;
        }
        String text = digits.abs().toString();
        text = "0".repeat(Math.max(0, width - text.length())) + text;
        if (readable && scale > 0) {
            text = text.substring(0, text.length() - scale) + "." + text.substring(text.length() - scale);
        }
        if (isNegative) {
            text = readable || isBinary ? "-" + text : text + "-";
        }
        return text;
    }

    /** A date which a function gives, with this many digits. */
    static String shownDigits(BigDecimal value, int digits) {
        String text = value.toBigInteger().toString();
        return "0".repeat(Math.max(0, digits - text.length())) + text;
    }

    /** FUNCTION ABS shows its argument without its minus: as a plus, or not at all in floating point. */
    static String shownAbsolute(String text, boolean isFloating) {
        int at = text.indexOf('-');
        if (at < 0) {
            return text;
        }
        return text.substring(0, at) + (isFloating ? "" : "+") + text.substring(at + 1);
    }

    /** As DISPLAY shows it, such as {@code 1.5} or {@code 1.23E-16}. */
    static String show(double value) {
        return show(exact(value), 16);
    }

    static String show(float value) {
        return show(exact(value), 8);
    }

    /** As Micro Focus shows COMP-1 and COMP-2, like {@code PIC -.9(8)E-99} and {@code PIC -.9(18)E-99}. */
    static String showWithExponent(float value) {
        return withExponent(exact(value), 8);
    }

    static String showWithExponent(double value) {
        return withExponent(exact(value), 18);
    }

    private static String withExponent(BigDecimal value, int digits) {
        BigDecimal number = value.round(new MathContext(digits, RoundingMode.HALF_UP)).stripTrailingZeros();
        String all = number.unscaledValue().abs().toString();
        int exponent = number.signum() == 0 ? 0 : all.length() - number.scale();
        String power = (Math.abs(exponent) < 10 ? "0" : "") + Math.abs(exponent);
        return (number.signum() < 0 ? "-." : " .") + all + "0".repeat(digits - all.length())
            + (exponent < 0 ? "E-" : "E ") + power;
    }

    /** `Floating::with_15_digits`: as the client of Oracle sends COMP-1 and COMP-2. */
    static String with15Digits(double value) {
        return show(exact(value), 16, new MathContext(15, RoundingMode.HALF_UP));
    }

    private static String show(BigDecimal value, int digits) {
        return show(value, digits, new MathContext(digits, RoundingMode.HALF_EVEN));
    }

    private static String show(BigDecimal value, int digits, MathContext rounding) {
        if (value.signum() == 0) {
            return "0";
        }
        BigDecimal number = value.round(rounding).stripTrailingZeros();
        int exponent = number.precision() - number.scale() - 1;
        if (exponent >= -4 && exponent < digits) {
            return number.toPlainString();
        }
        String all = number.unscaledValue().abs().toString();
        String shown = all.length() == 1 ? all : all.charAt(0) + "." + all.substring(1);
        String power = Integer.toString(Math.abs(exponent));
        return (value.signum() < 0 ? "-" : "") + shown + "E" + (exponent < 0 ? "-" : "+") + power;
    }

    // -- numbers as they are stored in COBOL --------------------------------
    // Each byte is one character. Pictures are such as S9(5)V99.

    /**
     * As digits. The last one, or the first one with a picture such as S9(5) LEADING, tells with another character
     * that the number is negative.
     */
    static String zoned(long value, String picture) {
        return zoned(BigDecimal.valueOf(value), picture);
    }

    /** With + before or after the digits of the picture there is a sign of its own. */
    static String zoned(BigDecimal value, String picture) {
        String plain = withoutSign(picture);
        BigInteger number = unscaled(value, plain);
        String digits = digits(number, plain);
        String sign = hasMinus(value) ? "-" : "+";
        if (picture.startsWith("+")) {
            return sign + digits;
        }
        if (picture.endsWith("+")) {
            return digits + sign;
        }
        return picture.startsWith("S") && hasMinus(value) ? withSign(digits, picture, 0x40) : digits;
    }

    /**
     * Whether numbers whose characters are not digits are read by the last four bits of each, also 10 to 15, as
     * GnuCOBOL does; otherwise they are an error (run.invalid-zoned). The main method sets it.
     */
    static boolean readsLowBits;

    /** Whether what a description of the outside gives a COMP-1 or COMP-2 item is the nearest number to it (run.moved-floats). */
    static boolean nearestFloats;

    /** Whether such a number is run-time error 163, as for Micro Focus (run.invalid-zoned). */
    static boolean stopsWith163;

    /**
     * What is decided at the point for the half byte of a packed number which no digit uses, as for `digitsOfPicture`: UAR020 of
     * Micro Focus, UAR027 of IBM, RM/COBOL and ISO 1985. Null as long as nobody told it: such a number then ends the run, unless
     * `leavesOutUnusedHalf` is set.
     */
    private static String[] unusedHalf;

    /**
     * [GC] Whether that half byte is left out whatever it is, also where it is no digit (cobc 3.2, measured). The main method sets it, or
     * the first program of a run without one.
     */
    static boolean leavesOutUnusedHalf;

    /** Whether the main method, or a program before, told what becomes of that half byte. */
    static boolean knowsUnusedHalf() {
        return unusedHalf != null || leavesOutUnusedHalf;
    }

    /** [RM] Whether a number with such a half byte is NUMERIC without the point (Language Reference, Class Condition). */
    private static boolean unusedHalfIsNumeric;

    /** [MF] What is decided at the point UAR022; null for other dialects. */
    private static String[] negativeZeroEdited;

    /**
     * Whether the running program keeps the sign of a negative number whose digits are cut to zero ([MF] HRLHLHDPF60RS005; [HI]
     * 3021-3-602-50, pp. 837 and 838). A program with another rule than those which it calls sets it for itself.
     */
    private static boolean zeroKeepsSign;

    /**
     * [MF] The numbers of Micro Focus: the sign of a negative number stays when its digits are cut to zero
     * (HRLHLHDPF60RS005), and an unused half byte of COMP-3 which is not zero is UAR020. The main method sets it.
     */
    static void microFocusNumbers(String[] half, String[] zero) {
        unusedHalf = half;
        negativeZeroEdited = zero;
        zeroKeepsSign = zero != null;
        unusedHalfIsNumeric = false;
        leavesOutUnusedHalf = false;
    }

    /** The program keeps the sign of a zero, and is not one of Micro Focus; {@code edited} is what is decided at UAR022, or null. */
    static void keepsSignOfZero(String[] edited) {
        negativeZeroEdited = edited;
        zeroKeepsSign = true;
    }

    /**
     * What the main method tells of the unused half byte for the other dialects, where the run has an item with one: see
     * `unusedHalf` and `unusedHalfIsNumeric`.
     */
    static void unusedHalfByte(String[] half, boolean isNumeric) {
        unusedHalf = half;
        unusedHalfIsNumeric = isNumeric;
        leavesOutUnusedHalf = false;
    }

    /**
     * What a program of another source file decides at these points, and whether it keeps the sign of a zero, from now on; what was
     * before is given, for when the program comes back. Where nobody told what becomes of an unused half byte, that stays so; how the
     * numbers of the run are read stays as the main method told it.
     */
    static String[][] pointsOfNumbers(String[] half, String[] zero, boolean keepsSign) {
        String[][] before = {unusedHalf, negativeZeroEdited, zeroKeepsSign ? new String[0] : null};
        unusedHalf = unusedHalf == null ? null : half;
        negativeZeroEdited = zero;
        zeroKeepsSign = keepsSign;
        return before;
    }

    static void pointsOfNumbersAgain(String[][] before) {
        unusedHalf = before[0];
        negativeZeroEdited = before[1];
        zeroKeepsSign = before[2] != null;
    }

    /**
     * [HI] What an arithmetic statement stores in an item whose bytes the program looks at: whether a zero which is left of a negative
     * number has its sign is the point URR071 (3021-3-602-50, pp. 837 and 838).
     */
    static BigDecimal signOfZero(BigDecimal value, String... point) {
        if (value instanceof NegativeZero) {
            decide(point, SIGN_OF_ZERO);
        }
        return value;
    }

    /** The text of `SIGN_OF_ZERO` in number.rs of cobaltite-runtime. */
    private static final String SIGN_OF_ZERO = "not supported: storing a negative result which is cut to zero, as the program looks at the bytes of the item "
            + "(3021-3-602-50, pp. 837 and 838)";

    /** [MF] Refuses at a point, or tells that it is accepted. */
    private static void decide(String[] point, String place) {
        if (point[1].equals("refuse")) {
            throw new IllegalStateException(place + " (" + point[2] + ")");
        }
        noted(point[2]);
    }

    /** [MF] Zero with the sign of a negative number (HRLHLHDPF60RS005). What is computed with it is as with zero. */
    static final class NegativeZero extends BigDecimal {
        private static final long serialVersionUID = 1;

        NegativeZero(int scale) {
            super(BigInteger.ZERO, scale);
        }

        @Override
        public BigDecimal setScale(int scale) {
            return new NegativeZero(scale);
        }

        @Override
        public BigDecimal setScale(int scale, RoundingMode mode) {
            return new NegativeZero(scale);
        }

        @Override
        public BigDecimal movePointLeft(int n) {
            return new NegativeZero(Math.max(0, scale() + n));
        }

        @Override
        public BigDecimal movePointRight(int n) {
            return new NegativeZero(Math.max(0, scale() - n));
        }

        @Override
        public BigDecimal negate() {
            return valueOf(0, scale());
        }

        @Override
        public BigDecimal abs() {
            return valueOf(0, scale());
        }
    }

    /** Whether a number has a minus sign: below zero, or zero with the sign of such a number. */
    private static boolean hasMinus(BigDecimal value) {
        return value.signum() < 0 || value instanceof NegativeZero;
    }

    /** What is left of {@code value}, with its sign where that is zero for Micro Focus. */
    private static BigDecimal signedAs(BigDecimal left, BigDecimal value) {
        return zeroKeepsSign && left.signum() == 0 && hasMinus(value) ? new NegativeZero(left.scale()) : left;
    }

    /** A number which was read, with its sign. */
    private static BigDecimal signed(BigInteger number, boolean isNegative, int scale) {
        if (isNegative && number.signum() == 0 && zeroKeepsSign) {
            return new NegativeZero(scale);
        }
        return new BigDecimal(isNegative ? number.negate() : number, scale);
    }

    /** [MF] With so many decimals; the sign stays (HRLHLHDPF60RS005). */
    static BigDecimal cut(BigDecimal value, int decimals) {
        return signedAs(value.setScale(decimals, RoundingMode.DOWN), value);
    }

    /** [MF] The same for ROUNDED. */
    static BigDecimal rounded(BigDecimal value, int decimals) {
        return signedAs(value.setScale(decimals, RoundingMode.HALF_UP), value);
    }

    /** [MF] The quotient with so many decimals, with its sign if it is zero then. */
    static BigDecimal cutQuotient(BigDecimal a, BigDecimal b, int decimals) {
        BigDecimal quotient = a.divide(b, decimals, RoundingMode.DOWN);
        return quotient.signum() == 0 && a.signum() * b.signum() < 0 ? new NegativeZero(decimals) : quotient;
    }

    /** [MF] A number which is computed with: zero has no sign. */
    static BigDecimal computed(BigDecimal value) {
        return value instanceof NegativeZero ? BigDecimal.valueOf(0, value.scale()) : value;
    }

    /** [MF] A number which is moved to an edited item which shows signs: UAR022 for zero with a minus sign. */
    static BigDecimal movedToEdited(BigDecimal value) {
        if (!(value instanceof NegativeZero)) {
            return value;
        }
        negativeZeroEdited();
        return computed(value);
    }

    private static void negativeZeroEdited() {
        decide(negativeZeroEdited, "not supported: moving zero with the sign of a negative number to or from a numeric-edited item (HRLHLHPDF40G, HRLHLHDPF60RS005)");
    }

    /**
     * Whether an item without a VALUE has its X'00' told when its bytes are read as a number, because run.data-without-value
     * is only assumed (3021-3-602-50, p. 358). The main method sets it.
     */
    private static boolean firstValueUntold;

    static void firstValueUntold(boolean yes) {
        firstValueUntold = yes;
    }

    /** The suffix of {@code not_a_number} of cobaltite-runtime when the bytes are all X'00' and the rule is only assumed. */
    private static String firstValueUntoldSuffix(boolean allZero) {
        return allZero && firstValueUntold
                ? " (X'00' is what an item without a VALUE has here: 3021-3-602-50, p. 358, does not tell its content)"
                : "";
    }

    /** The error for a field which is not a number. */
    static NumberFormatException notANumber(String field) {
        return error(new NumberFormatException("'" + field + "' is not a number" + error163()
                + firstValueUntoldSuffix(field.chars().allMatch(c -> c == '\0'))));
    }

    /** The same for the bytes of a packed number, in hexadecimal, as `not_a_number` of cobaltite-runtime. */
    private static NumberFormatException notPacked(String name, String bytes) {
        return error(new NumberFormatException(name + " does not have a valid number in it, but X\"" + bytes.toUpperCase(java.util.Locale.ROOT) + "\""
                + error163() + firstValueUntoldSuffix(bytes.chars().allMatch(c -> c == '0'))));
    }

    /** What follows in the message where it is run-time error 163, also for packed numbers. */
    private static String error163() {
        return stopsWith163 ? " (error 163, COBRT163: the characters of a numeric item do not agree with its picture)" : "";
    }

    /** True, for a test which only reads a number: one without valid digits ends the program there. */
    static boolean isRead(long number) {
        return true;
    }

    /** The same for a number with decimals or many digits. */
    static boolean isRead(BigDecimal number) {
        return true;
    }

    /** As the interpreter reads it, by {@link #readsLowBits}. */
    static BigDecimal fromZoned(String text, String picture) {
        return fromZoned(text, picture, readsLowBits);
    }

    private static BigDecimal fromZoned(String text, String picture, boolean lowBits) {
        String plain = withoutSign(picture);
        int count = expand(plain).replace("V", "").length();
        String field = pad(text, count + (picture.contains("+") ? 1 : 0));
        boolean isNegative = false;
        String all = field;
        if (picture.startsWith("+") || picture.endsWith("+")) {
            char sign = picture.startsWith("+") ? field.charAt(0) : field.charAt(count);
            if (!lowBits && sign != '+' && sign != '-') {
                throw notANumber(field);
            }
            isNegative = sign == '-';
            all = picture.startsWith("+") ? field.substring(1) : field.substring(0, count);
        } else if (picture.startsWith("S") && lowBits) {
            // With the zone of the negative ones, and the last four bits as the digit.
            isNegative = (field.charAt(picture.endsWith(" LEADING") ? 0 : field.length() - 1) & 0xF0) == 0x70;
        } else if (hasMinus(field, picture)) {
            isNegative = true;
            all = withSign(field, picture, -0x40);
        }
        BigInteger number;
        if (isNumeric(all)) {
            number = new BigInteger(all);
        } else if (lowBits) {
            number = BigInteger.ZERO;
            for (char c : all.toCharArray()) {
                number = number.multiply(BigInteger.TEN).add(BigInteger.valueOf(c & 15));
            }
        } else {
            throw notANumber(field);
        }
        return signed(number, isNegative, decimals(plain));
    }

    /** COMP-3: two digits in each byte, and a sign after them. */
    static String packed(long value, String picture) {
        return packed(BigDecimal.valueOf(value), picture);
    }

    static String packed(BigDecimal value, String picture) {
        String plain = picture.replace("S", "");
        BigInteger number = unscaled(value, plain);
        String all = digits(number, plain) + (plain.equals(picture) ? "f" : hasMinus(value) ? "d" : "c");
        all = all.length() % 2 == 0 ? all : "0" + all;
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < all.length(); i += 2) {
            out.append((char) Integer.parseInt(all.substring(i, i + 2), 16));
        }
        return out.toString();
    }

    /** The number in the packed item `name`. */
    static BigDecimal fromPacked(String text, String picture, String name) {
        String plain = picture.replace("S", "");
        int count = expand(plain).replace("V", "").length();
        StringBuilder all = new StringBuilder();
        for (char c : pad(text, count / 2 + 1).toCharArray()) {
            all.append(Character.forDigit(c >> 4 & 15, 16)).append(Character.forDigit(c & 15, 16));
        }
        char sign = all.charAt(all.length() - 1);
        String digits = all.substring(0, all.length() - 1);
        // The half byte which no digit uses. With 38 digits another one makes 39, more than a number has, but for GnuCOBOL.
        char half = count % 2 == 0 ? digits.charAt(0) : '0';
        if (half != '0' && (leavesOutUnusedHalf || count < 38)) {
            digits = digits.substring(1);
        }
        if (!isNumeric(digits) || Character.isDigit(sign) || half != '0' && !leavesOutUnusedHalf && (half > '9' || count == 38)) {
            throw notPacked(name, all.toString());
        }
        if (half != '0') {
            unusedHalf(Character.digit(half, 16), false);
        }
        BigInteger number = checked(new BigInteger(digits), count);
        boolean isNegative = !plain.equals(picture) && (sign == 'd' || sign == 'b');
        return signed(number, isNegative, decimals(plain));
    }

    /**
     * The half byte which no digit of a packed number uses is a digit, `half`, but not zero: the point UAR020 or UAR027. Where it is
     * accepted, and for GnuCOBOL, it is no digit of the number.
     */
    static void unusedHalf(int half, boolean isComp6) {
        if (leavesOutUnusedHalf) {
            return;
        }
        if (unusedHalf == null) {
            throw new IllegalStateException("not supported: reading a " + (isComp6 ? "COMP-6" : "COMP-3") + " item whose first half byte, which "
                    + "none of its digits uses, is " + half + " and not zero, in a class which was started neither by its main nor by run: "
                    + "nothing tells the dialect");
        }
        String pages = !unusedHalf[0].equals("UAR020")
                ? "Enterprise COBOL 6.5 Programming Guide, PDF pp. 451 and 464; RM/COBOL 12 Language Reference, COMPUTATIONAL-3 Usage "
                        + "and COMPUTATIONAL-6 Usage; ANSI X3.23-1985, VI-47"
                : (isComp6 ? "HRCDRHCDIR21, " : "") + "HRLHLHCLANU942, HRLHLHDPF60RU033";
        decide(unusedHalf, "not supported: reading a " + (isComp6 ? "COMP-6" : "COMP-3") + " item whose first half byte, which none of its "
                + "digits uses, is " + half + " and not zero (" + pages + ")");
    }

    /**
     * [GC] MOVE of a packed number to a packed one, as cobc 3.2 does it (measured), `moved_with_half` of cobaltite-runtime: the unused
     * half byte of the first one, if it is not zero, is moved as the others, aligned by the point; between two of one description
     * the bytes stay as they are. A picture of COMP-6 ends with that word. The first one, `name`, has to be a valid number.
     */
    static String movedPacked(String text, String from, String to, String name) {
        return movedPacked(text, from, to, name, 0);
    }

    /** The same with P in a picture: `shift` is how many decimals the second one has more than its picture and the first one tell. */
    static String movedPacked(String text, String from, String to, String name, int shift) {
        String fromDigits = from.replace(" COMP-6", "").replace("S", "");
        String toDigits = to.replace(" COMP-6", "").replace("S", "");
        boolean hasSign = from.equals(from.replace(" COMP-6", ""));
        boolean givesSign = to.equals(to.replace(" COMP-6", ""));
        // Read for its message only: bytes which are no number end the run also where they would only be copied.
        if (hasSign) {
            fromPacked(text, from, name);
        } else {
            fromUnsignedPacked(text, fromDigits, name);
        }
        if (from.equals(to) && shift == 0) {
            return text;
        }
        String halves = halves(text);
        char sign = hasSign ? halves.charAt(halves.length() - 1) : 'f';
        String all = hasSign ? halves.substring(0, halves.length() - 1) : halves;
        int count = expand(toDigits).replace("V", "").length();
        int decimals = decimals(toDigits) - decimals(fromDigits) + shift;
        // The digits of the second one, the units last: with more decimals zeros follow, with fewer the last ones are cut off.
        String moved = decimals >= 0 ? all + "0".repeat(decimals) : all.substring(0, Math.max(all.length() + decimals, 0));
        moved = "0".repeat(Math.max(count - moved.length(), 0)) + moved;
        moved = moved.substring(moved.length() - count);
        boolean isNegative = from.startsWith("S") && (sign == 'd' || sign == 'b');
        return ofHalves(moved + (!givesSign ? "" : !to.startsWith("S") ? "f" : isNegative ? "d" : "c"));
    }

    /**
     * [GC] What ADD, SUBTRACT and the step of PERFORM VARYING with a single number leave in a packed number whose sum, computed with
     * the digits of the picture, is `sum`, as cobc 3.2 does it (measured), `add_with_half` of cobaltite-runtime. `isSmall`: the amount
     * is an integer of nine digits or four bytes at most, and the sum is not ROUNDED. Where it then grows COMP-3 without decimals
     * of up to 18 digits, the unused half byte is one more digit of the sum; otherwise it becomes zero.
     */
    static String addedPacked(String text, String picture, BigDecimal sum, boolean isRounded, boolean isSmall) {
        boolean isComp6 = picture.endsWith(" COMP-6");
        String digits = picture.replace(" COMP-6", "");
        String halves = halves(text);
        char half = halves.charAt(0);
        BigDecimal rounded = isRounded ? sum.setScale(decimals(digits.replace("S", "")), RoundingMode.HALF_UP) : sum;
        String usual = isComp6 ? unsignedPacked(rounded, digits) : packed(rounded, digits);
        if (!isSmall) {
            if (half > '9') {
                throw error(new NumberFormatException(NO_NUMBER));
            }
            return usual;
        }
        BigDecimal present = isComp6 ? fromUnsignedPacked(text, digits, "") : fromPacked(text, digits, "");
        BigDecimal added = sum.subtract(present);
        if (added.signum() == 0) {
            return text;
        }
        String plain = digits.replace("S", "");
        int count = expand(plain).replace("V", "").length();
        if (isComp6 || decimals(plain) > 0 || count > 18) {
            if (half > '9') {
                throw error(new NumberFormatException(NO_NUMBER));
            }
            return usual;
        }
        BigInteger amount = added.toBigInteger();
        // Only BINARY-LONG UNSIGNED is as large. cobc takes it as a signed number: SUBTRACT always, ADD to fewer than ten digits.
        if (amount.abs().bitLength() > 31 && (amount.signum() < 0 || count < 10)) {
            if (half == '0') {
                return usual;
            }
            BigInteger all = BigInteger.ONE.shiftLeft(32);
            amount = amount.signum() < 0 ? amount.add(all) : amount.subtract(all);
        }
        char sign = halves.charAt(halves.length() - 1);
        boolean isNegative = digits.startsWith("S") && (sign == 'd' || sign == 'b');
        if (amount.signum() < 0 != isNegative) {
            return packed(new BigDecimal(present.toBigInteger().add(amount)), digits);
        }
        BigInteger value = present.toBigInteger().abs();
        BigInteger limit = BigInteger.TEN.pow(count);
        BigInteger below = BigInteger.TEN.pow(count - 1);
        BigInteger grown = value.add(amount.abs());
        // A half byte which is no digit stays unless the first digit changes.
        boolean isReached = amount.abs().compareTo(below) >= 0 || value.mod(below).add(amount.abs().mod(below)).compareTo(below) >= 0;
        if (half <= '9' || isReached) {
            BigInteger next = grown.divide(limit).add(BigInteger.valueOf(Character.digit(half, 16)));
            half = Character.forDigit(next.mod(BigInteger.TEN).intValue(), 10);
        }
        return ofHalves(half + digits(grown.mod(limit), plain) + sign);
    }

    /**
     * [GC] The sum of ADD, SUBTRACT or the step of PERFORM VARYING for a packed number with P at the end of its PICTURE, whose
     * characters are `text`: the run ends if its unused half byte is not zero (UnusedHalfWithP of cobaltite-runtime).
     */
    static BigDecimal addedWithP(String text, BigDecimal sum) {
        fitsWithP(text, true);
        return sum;
    }

    /** The same with ON SIZE ERROR or NOT ON SIZE ERROR, where a sum which does not fit goes into that half byte: also an end. */
    static boolean fitsWithP(String text, boolean fits) {
        if (!fits || !text.isEmpty() && text.charAt(0) >> 4 != 0) {
            throw new IllegalStateException("not supported: ADD or SUBTRACT to a packed number with P at the end of its PICTURE, whose "
                    + "unused half byte has or gets a digit: cobc 3.2 counts it for some amounts and not for others");
        }
        return true;
    }

    /**
     * [GC] What a comparison gives, in which cobc 3.2 may count the unused half byte of the packed numbers with the characters `texts`:
     * the run ends if one of these is not zero (UnusedHalfCompared of cobaltite-runtime).
     */
    static boolean compared(boolean holds, String... texts) {
        for (String text : texts) {
            if ((text.charAt(0) >> 4 & 15) != 0) {
                throw new IllegalStateException("not supported: a comparison of two packed numbers (COMP-3 or COMP-6), of which one has a "
                        + "digit in its unused half byte: whether cobc 3.2 counts it depends on the descriptions of both");
            }
        }
        return holds;
    }

    /**
     * [GC] The value of a packed number with these characters as a key of SORT or MERGE: an unused half byte counts as one more digit
     * before its `digits` ones, 10 to 15 for A to F, as in cobc 3.2 (measured), `order_of_keys` of cobaltite-runtime.
     */
    static BigDecimal keyWithHalf(String text, BigDecimal value, int digits, boolean hasSign) {
        int half = text.charAt(0) >> 4 & 15;
        if (half == 0) {
            return value;
        }
        int sign = text.charAt(text.length() - 1) & 15;
        BigDecimal all = value.abs().add(BigDecimal.valueOf(half).scaleByPowerOfTen(digits));
        return hasSign && (sign == 0xD || sign == 0xB) ? all.negate() : all;
    }

    /**
     * [GC] Whether the unused half byte of a packed number is zero: with ON SIZE ERROR or NOT ON SIZE ERROR, ADD and SUBTRACT of a
     * single number take one which is not as a size error (cobc 3.2, measured). One which is no digit ends the run.
     */
    static boolean hasNoUnusedHalf(String text) {
        int half = text.charAt(0) >> 4 & 15;
        if (half > 9) {
            throw error(new NumberFormatException(NO_NUMBER));
        }
        return half == 0;
    }

    /** `Fault::NotNumeric` of cobaltite-runtime, where a store finds it. */
    private static final String NO_NUMBER = "this is not a valid number";

    /** The half bytes of a packed number, as digits of 16. */
    private static String halves(String text) {
        StringBuilder all = new StringBuilder();
        for (char c : text.toCharArray()) {
            all.append(Character.forDigit(c >> 4 & 15, 16)).append(Character.forDigit(c & 15, 16));
        }
        return all.toString();
    }

    private static String ofHalves(String halves) {
        String all = halves.length() % 2 == 0 ? halves : "0" + halves;
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < all.length(); i += 2) {
            out.append((char) Integer.parseInt(all.substring(i, i + 2), 16));
        }
        return out.toString();
    }

    /**
     * Packed without a sign: two digits in each byte, and with an odd number of them a half byte
     * at the left which holds none (COMP-6, p. 144 of the Language Reference Manual of RM/COBOL).
     */
    static String unsignedPacked(long value, String picture) {
        return unsignedPacked(BigDecimal.valueOf(value), picture);
    }

    static String unsignedPacked(BigDecimal value, String picture) {
        String all = digits(unscaled(value, picture), picture);
        all = all.length() % 2 == 0 ? all : "0" + all;
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < all.length(); i += 2) {
            out.append((char) Integer.parseInt(all.substring(i, i + 2), 16));
        }
        return out.toString();
    }

    static BigDecimal fromUnsignedPacked(String text, String picture, String name) {
        int count = expand(picture).replace("V", "").length();
        StringBuilder all = new StringBuilder();
        for (char c : text.toCharArray()) {
            all.append(Character.forDigit(c >> 4 & 15, 16)).append(Character.forDigit(c & 15, 16));
        }
        String digits = all.substring(all.length() - count);
        if (!isNumeric(leavesOutUnusedHalf ? digits : all.toString())) {
            throw notPacked(name, all.toString());
        }
        if (all.length() == count + 1 && all.charAt(0) != '0' && Character.isDigit(all.charAt(0))) {
            unusedHalf(all.charAt(0) - '0', true);
        }
        return new BigDecimal(new BigInteger(digits), decimals(picture));
    }

    /** Whether each half byte is a digit, also the one which holds none (p. 219 of that manual). */
    static boolean isUnsignedPacked(String field, String picture) {
        boolean hasDigits = field.chars().allMatch(c -> c >> 4 <= 9 && (c & 15) <= 9);
        int count = expand(picture).replace("V", "").length();
        if (hasDigits && 2 * field.length() == count + 1 && field.charAt(0) >> 4 != 0 && !unusedHalfIsNumeric) {
            unusedHalf(field.charAt(0) >> 4, true);
        }
        return hasDigits;
    }

    /**
     * A digit in each byte, and after them a byte for the sign if the picture has S: 0x0D if
     * negative, 0x0C if not (COMP of RM/COBOL, pp. 461-462 of its User's Guide).
     */
    static String unpacked(long value, String picture) {
        return unpacked(BigDecimal.valueOf(value), picture);
    }

    static String unpacked(BigDecimal value, String picture) {
        String plain = picture.replace("S", "");
        BigInteger number = unscaled(value, plain);
        StringBuilder out = new StringBuilder();
        for (char c : digits(number, plain).toCharArray()) {
            out.append((char) (c - '0'));
        }
        if (!plain.equals(picture)) {
            out.append((char) (hasMinus(value) ? 0x0D : 0x0C));
        }
        return out.toString();
    }

    static BigDecimal fromUnpacked(String text, String picture) {
        String plain = picture.replace("S", "");
        int count = expand(plain).replace("V", "").length();
        StringBuilder digits = new StringBuilder();
        for (char c : text.substring(0, count).toCharArray()) {
            if (c > 9) {
                throw error(new NumberFormatException("byte " + (int) c + " is not a digit of a decimal number"));
            }
            digits.append((char) ('0' + c));
        }
        BigInteger number = new BigInteger(digits.toString());
        boolean isNegative = !plain.equals(picture) && text.charAt(count) == 0x0D;
        return signed(number, isNegative, decimals(plain));
    }

    /** Whether each byte is a digit, and the last one a sign if the picture has S. */
    static boolean isUnpacked(String field, String picture) {
        boolean signed = picture.contains("S");
        int count = field.length() - (signed ? 1 : 0);
        boolean hasSign = !signed || field.charAt(count) == 0x0C || field.charAt(count) == 0x0D;
        return hasSign && field.substring(0, count).chars().allMatch(c -> c <= 9);
    }

    /** COMP: binary, with the highest byte first. */
    static String binary(long value, String picture) {
        return binary(BigDecimal.valueOf(value), picture);
    }

    static String binary(BigDecimal value, String picture) {
        return binary(value, picture, binarySize(picture));
    }

    /** For compilers which have other sizes: in so many bytes. */
    static String binary(long value, String picture, int size) {
        return binary(BigDecimal.valueOf(value), picture, size);
    }

    static String binary(BigDecimal value, String picture, int size) {
        BigInteger number = value.setScale(decimals(picture), RoundingMode.DOWN).unscaledValue();
        StringBuilder out = new StringBuilder();
        for (int i = size - 1; i >= 0; i--) {
            out.append((char) (number.shiftRight(8 * i).intValue() & 255));
        }
        return out.toString();
    }

    static BigDecimal fromBinary(String text, String picture) {
        return fromBinary(text, picture, binarySize(picture));
    }

    /** What the bytes hold, also beyond the digits of the picture, as `Number::get` of cobaltite-runtime reads them. */
    static BigDecimal fromBinary(String text, String picture, int size) {
        return fromBytes(text, picture, size);
    }

    /** COMP-5: the same with the lowest byte first, and no limit but the number of bytes. */
    static String nativeBinary(long value, String picture) {
        return nativeBinary(BigDecimal.valueOf(value), picture);
    }

    static String nativeBinary(BigDecimal value, String picture) {
        return nativeBinary(value, picture, binarySize(picture));
    }

    static String nativeBinary(long value, String picture, int size) {
        return nativeBinary(BigDecimal.valueOf(value), picture, size);
    }

    static String nativeBinary(BigDecimal value, String picture, int size) {
        return new StringBuilder(binary(value, picture, size)).reverse().toString();
    }

    static BigDecimal fromNativeBinary(String text, String picture) {
        return fromNativeBinary(text, picture, binarySize(picture));
    }

    static BigDecimal fromNativeBinary(String text, String picture, int size) {
        return fromBytes(new StringBuilder(pad(text, size)).reverse().toString(), picture, size);
    }

    /** COMP-5 with the highest byte first, as on the mainframe. */
    static String bigNativeBinary(long value, String picture) {
        return bigNativeBinary(BigDecimal.valueOf(value), picture);
    }

    static String bigNativeBinary(BigDecimal value, String picture) {
        return bigNativeBinary(value, picture, binarySize(picture));
    }

    static String bigNativeBinary(long value, String picture, int size) {
        return bigNativeBinary(BigDecimal.valueOf(value), picture, size);
    }

    static String bigNativeBinary(BigDecimal value, String picture, int size) {
        return binary(value, picture, size);
    }

    static BigDecimal fromBigNativeBinary(String text, String picture) {
        return fromBigNativeBinary(text, picture, binarySize(picture));
    }

    static BigDecimal fromBigNativeBinary(String text, String picture, int size) {
        return fromBytes(pad(text, size), picture, size);
    }

    /** COMP-1 as 4 bytes, the lowest one first. */
    static String comp1(float value) {
        return lowestFirst(Float.floatToRawIntBits(value), 4);
    }

    /** COMP-2 as 8 bytes. */
    static String comp2(double value) {
        return lowestFirst(Double.doubleToRawLongBits(value), 8);
    }

    static float fromComp1(String text) {
        return Float.intBitsToFloat((int) fromLowestFirst(text, 4));
    }

    static double fromComp2(String text) {
        return Double.longBitsToDouble(fromLowestFirst(text, 8));
    }

    private static String lowestFirst(long bits, int size) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < size; i++) {
            out.append((char) (bits >> 8 * i & 255));
        }
        return out.toString();
    }

    private static long fromLowestFirst(String text, int size) {
        String all = pad(text, size);
        long bits = 0;
        for (int i = 0; i < size; i++) {
            bits |= (all.charAt(i) & 255L) << 8 * i;
        }
        return bits;
    }

    private static BigDecimal fromBytes(String text, String picture, int size) {
        BigInteger number = BigInteger.ZERO;
        for (char c : pad(text, size).toCharArray()) {
            number = number.shiftLeft(8).or(BigInteger.valueOf(c & 255));
        }
        if (picture.startsWith("S") && number.testBit(8 * size - 1)) {
            number = number.subtract(BigInteger.ONE.shiftLeft(8 * size));
        }
        if (number.bitLength() > 127) {
            // Fault::HighestBit of cobaltite-runtime.
            throw new IllegalStateException("not supported: the number in a binary item of 16 bytes without a sign whose highest bit is set. "
                    + "It is 2 ** 127 or more, with 39 digits, while a PICTURE has at most 38 for Micro Focus (HRLHLHPDF40Q) and 30 for RM/COBOL");
        }
        return new BigDecimal(number, decimals(picture));
    }

    private static int binarySize(String picture) {
        int count = expand(picture.replace("S", "")).replace("V", "").length();
        return count <= 4 ? 2 : count <= 9 ? 4 : 8;
    }

    private static int decimals(String picture) {
        String all = expand(picture);
        return all.indexOf('V') < 0 ? 0 : all.length() - all.indexOf('V') - 1;
    }

    private static BigInteger unscaled(BigDecimal value, String picture) {
        return value.setScale(decimals(picture), RoundingMode.DOWN).unscaledValue();
    }

    private static String digits(BigInteger number, String picture) {
        int count = expand(picture).replace("V", "").length();
        String all = number.abs().toString();
        return all.length() >= count ? all.substring(all.length() - count) : "0".repeat(count - all.length()) + all;
    }

    private static BigInteger checked(BigInteger number, int digits) {
        if (number.compareTo(BigInteger.TEN.pow(digits)) >= 0) {
            throw error(new NumberFormatException(number + " has more than " + digits + " digits" + error163()));
        }
        return number;
    }

    // -- edited fields ------------------------------------------------------

    /** Text with the spaces, zeros and slashes of a picture such as XXBXX in it. */
    static String editText(String text, String picture) {
        StringBuilder out = new StringBuilder();
        int next = 0;
        for (char c : expand(picture).toCharArray()) {
            switch (c) {
                case 'B' -> out.append(' ');
                case '0', '/' -> out.append(c);
                default -> {
                    out.append(next < text.length() ? text.charAt(next) : ' ');
                    next++;
                }
            }
        }
        return strip(out.toString());
    }

    static String edit(long value, String codes, int digits, int scale, boolean blankWhenZero) {
        return edit(BigDecimal.valueOf(value), codes, digits, scale, blankWhenZero);
    }

    /**
     * [MF] The digits of an edited item which is moved with DE-EDIT"1", as an unsigned integer whatever its picture
     * (HRCDRHCDIR2K); with other characters the run stops with {@code refused}.
     */
    static BigDecimal digitsAsTheyStand(String text, String refused) {
        for (int i = 0; i < text.length(); i++) {
            if (text.charAt(i) < '0' || text.charAt(i) > '9') {
                fail(refused);
            }
        }
        return new BigDecimal(text);
    }

    /** [MF] As deEdit, but zero where the characters are not what the picture can give (HRLHLHPDFA02). */
    static BigDecimal deEditOrZero(String text, String codes, int scale) {
        try {
            return deEdit(text, codes, scale);
        } catch (NumberFormatException e) {
            return BigDecimal.valueOf(0, scale);
        }
    }

    /** Where the currency symbol and its string begin in the codes of `Editing::codes`, with an `S` before them, or -1. */
    private static int currencyAt(String codes) {
        for (int i = 0; i < codes.length(); i += "ZFLI.".indexOf(codes.charAt(i)) >= 0 ? 2 : 1) {
            if (codes.charAt(i) == 'S') {
                return i;
            }
        }
        return -1;
    }

    /** Whether a `*` of the picture stands for digits. */
    private static boolean suppressesByStar(String codes) {
        for (int i = 0; i < codes.length(); i += "ZFLI.".indexOf(codes.charAt(i)) >= 0 ? 2 : 1) {
            if (codes.startsWith("Z*", i)) {
                return true;
            }
        }
        return false;
    }

    /**
     * The number which a numeric-edited item shows, as the interpreter has it (Editing::number).
     * The codes are those of Editing::codes. Every character has to be one which its
     * symbol can give.
     */
    static BigDecimal deEdit(String text, String codes, int scale) {
        int currency = currencyAt(codes);
        if (currency >= 0) {
            // The currency string back to its symbol; where there is none, the item is zero, and the positions which the
            // string adds are spaces or asterisks.
            char symbol = codes.charAt(currency + 1);
            String string = codes.substring(currency + 2);
            codes = codes.substring(0, currency);
            int at = text.indexOf(string);
            int extra = Math.max(string.length() - 1, 0);
            if (at >= 0) {
                text = text.substring(0, at) + symbol + text.substring(at + string.length());
            } else {
                char fill = suppressesByStar(codes) ? '*' : ' ';
                for (int i = 0; i < extra; i++) {
                    if (i >= text.length() || (text.charAt(i) != ' ' && text.charAt(i) != fill)) {
                        throw error(new NumberFormatException("'" + text + "' is not what its picture shows"));
                    }
                }
                text = text.substring(extra);
            }
        }
        int count = 0;
        char[] tags = new char[codes.length()];
        char[] marks = new char[codes.length()];
        for (int i = 0; i < codes.length(); count++) {
            tags[count] = codes.charAt(i++);
            if ("ZFLI.".indexOf(tags[count]) >= 0) {
                marks[count] = codes.charAt(i++);
            }
        }
        char fill = ' ';
        boolean hasPlace = false;
        StringBuilder points = new StringBuilder();
        Character sign = null;
        for (int k = 0; k < count; k++) {
            if (tags[k] == 'Z' && marks[k] == '*') {
                fill = '*';
            }
            hasPlace |= tags[k] == '9';
            if (tags[k] == '.') {
                points.append(marks[k]);
            }
            if (tags[k] == 'L' && sign == null) {
                sign = marks[k];
            }
        }
        boolean allSpaces = true;
        boolean allZero = true;
        for (char c : text.toCharArray()) {
            allSpaces &= c == ' ';
            allZero &= c == fill || (fill == '*' && points.indexOf(String.valueOf(c)) >= 0);
        }
        if (allSpaces || (!hasPlace && allZero)) {
            return BigDecimal.valueOf(0, scale);
        }
        BigInteger value = BigInteger.ZERO;
        boolean negative = false;
        boolean started = false;
        boolean inString = false;
        int at = 0;
        for (int k = 0; k < count; k++) {
            char tag = tags[k];
            int width = tag == 'V' ? 0 : tag == 'C' || tag == 'D' ? 2 : 1;
            if (at + width > text.length()) {
                throw error(new NumberFormatException("'" + text + "' is not what its picture shows"));
            }
            String part = text.substring(at, at + width);
            at += width;
            char c = part.isEmpty() ? 0 : part.charAt(0);
            boolean isSign = sign != null && (c == sign || (sign == '+' && c == '-'));
            boolean isDigit = c >= '0' && c <= '9';
            boolean isRight;
            switch (tag) {
                case '9' -> {
                    isRight = isDigit;
                }
                case 'L', 'Z' -> {
                    // The first of several signs has no digit itself.
                    boolean isFirst = tag == 'L' && !inString;
                    inString = true;
                    negative |= c == '-';
                    isRight = isFirst ? c == fill || isSign : isDigit || (!started && (c == fill || isSign));
                    if (isFirst) {
                        isDigit = false;
                    } else if (!isDigit) {
                        value = value.multiply(BigInteger.TEN);
                    }
                }
                case 'I' -> {
                    negative |= c == '-';
                    isRight = c == marks[k] || (!started && (c == fill || isSign));
                    isDigit = false;
                }
                case '.' -> {
                    started = true;
                    isRight = c == marks[k];
                    isDigit = false;
                }
                case 'V' -> {
                    started = true;
                    isRight = true;
                    isDigit = false;
                }
                case 'F' -> {
                    char f = marks[k];
                    if (f == '+' || f == '-') {
                        negative |= c == '-';
                        isRight = c == '-' || c == (f == '+' ? '+' : ' ');
                    } else {
                        isRight = c == f;
                    }
                    isDigit = false;
                }
                default -> {
                    boolean isNegative = part.equals(tag == 'C' ? "CR" : "DB");
                    negative |= isNegative;
                    isRight = isNegative || part.equals("  ");
                    isDigit = false;
                }
            }
            // Only places for digits take them.
            if (isDigit) {
                started = true;
                value = value.multiply(BigInteger.TEN).add(BigInteger.valueOf(c - '0'));
            }
            if (!isRight) {
                throw error(new NumberFormatException("'" + text + "' is not what its picture shows"));
            }
        }
        // [MF] No page tells whether a zero which is shown with a minus sign has it too.
        if (negative && value.signum() == 0 && negativeZeroEdited != null) {
            negativeZeroEdited();
            negative = false;
        }
        return new BigDecimal(negative ? value.negate() : value, scale);
    }

    /**
     * A number in a numeric-edited item, as the interpreter edits it (Editing::edit_by_symbols). The codes are
     * those of Editing::codes, as for deEdit; {@code digits} and {@code scale} are those of its picture,
     * the scale below zero with P at its end. The spaces at the end are left out, as of other texts.
     */
    static String edit(BigDecimal value, String codes, int digits, int scale, boolean blankWhenZero) {
        int currency = currencyAt(codes);
        if (currency >= 0) {
            // The currency string where its symbol went, which is the first one there. Without it the value is zero, and
            // the positions which the string adds are as the others (Editing::edit_number).
            char symbol = codes.charAt(currency + 1);
            String string = codes.substring(currency + 2);
            String symbols = codes.substring(0, currency);
            String out = edit(value, symbols, digits, scale, blankWhenZero);
            for (int i = 0; i < out.length(); i++) {
                if (Character.toLowerCase(out.charAt(i)) == Character.toLowerCase(symbol)) {
                    return strip(out.substring(0, i) + string + out.substring(i + 1));
                }
            }
            char fill = !blankWhenZero && suppressesByStar(symbols) ? '*' : ' ';
            return strip(String.valueOf(fill).repeat(Math.max(string.length() - 1, 0)) + out);
        }
        int count = 0;
        char[] tags = new char[codes.length()];
        char[] marks = new char[codes.length()];
        for (int i = 0; i < codes.length(); count++) {
            tags[count] = codes.charAt(i++);
            if ("ZFLI.".indexOf(tags[count]) >= 0) {
                marks[count] = codes.charAt(i++);
            }
        }
        BigInteger number = value.setScale(scale, RoundingMode.DOWN).unscaledValue().abs().mod(BigInteger.TEN.pow(digits));
        // Zero has no sign, also if other digits were cut off, but for Micro Focus.
        boolean isZero = number.signum() == 0;
        boolean isNegative = negativeZeroEdited != null ? hasMinus(value) : value.signum() < 0 && !isZero;
        char fill = ' ';
        boolean hasPlace = false;
        boolean suppresses = false;
        for (int k = 0; k < count; k++) {
            if (tags[k] == 'Z' && marks[k] == '*') {
                fill = '*';
            }
            hasPlace |= tags[k] == '9';
            suppresses |= tags[k] == 'Z' || tags[k] == 'L';
        }
        StringBuilder out = new StringBuilder();
        if (isZero && (blankWhenZero || (!hasPlace && suppresses))) {
            for (int k = 0; k < count; k++) {
                char c = blankWhenZero ? ' ' : tags[k] == '.' && fill == '*' ? marks[k] : fill;
                out.append(String.valueOf(c).repeat(tags[k] == 'V' ? 0 : tags[k] == 'C' || tags[k] == 'D' ? 2 : 1));
            }
            return strip(out.toString());
        }
        String shown = number.toString();
        String all = "0".repeat(Math.max(0, digits - shown.length())) + shown;
        int next = 0;
        // Whether it is in front of the first digit to be shown, after a symbol which suppresses
        // zeros; and the sign to put there.
        boolean isLeading = false;
        boolean hasStarted = false;
        boolean isInString = false;
        char floating = 0;
        for (int k = 0; k < count; k++) {
            char tag = tags[k];
            if (tag == 'L' && !isInString) {
                isInString = true;
                floating = marks[k];
                isLeading = !hasStarted;
                out.append(fill);
                continue;
            }
            boolean ends = false;
            switch (tag) {
                case '9' -> {
                    ends = true;
                }
                case 'Z', 'L' -> {
                    if (!isInString) {
                        isInString = true;
                        isLeading = !hasStarted;
                    }
                    char d = next < all.length() ? all.charAt(next) : '0';
                    next++;
                    if (isLeading && d == '0') {
                        out.append(fill);
                        continue;
                    }
                    ends = true;
                }
                case '.', 'V' -> {
                    ends = true;
                }
                default -> {
                }
            }
            if (ends) {
                if (isLeading && floating != 0 && out.length() > 0) {
                    out.setCharAt(out.length() - 1, sign(floating, isNegative));
                }
                isLeading = false;
                hasStarted = true;
            }
            switch (tag) {
                case '9' -> {
                    out.append(next < all.length() ? all.charAt(next) : '0');
                    next++;
                }
                case 'Z', 'L' -> out.append(next - 1 < all.length() ? all.charAt(next - 1) : '0');
                case 'I' -> out.append(isLeading ? fill : marks[k]);
                case '.' -> out.append(marks[k]);
                case 'F' -> out.append(sign(marks[k], isNegative));
                case 'C' -> out.append(isNegative ? "CR" : "  ");
                case 'D' -> out.append(isNegative ? "DB" : "  ");
                default -> {
                }
            }
        }
        return strip(out.toString());
    }

    private static char sign(char symbol, boolean isNegative) {
        return symbol == '+' && isNegative ? '-' : symbol == '-' && !isNegative ? ' ' : symbol;
    }

    /** 9(3) as 999. */
    private static String expand(String picture) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < picture.length(); i++) {
            char c = picture.charAt(i);
            if (c == '(') {
                int end = picture.indexOf(')', i);
                int times = Integer.parseInt(picture.substring(i + 1, end));
                out.append(String.valueOf(out.charAt(out.length() - 1)).repeat(times - 1));
                i = end;
            } else {
                out.append(c);
            }
        }
        return out.toString();
    }

    // -- tables -------------------------------------------------------------

    /** The characters of all elements, one after the other. */
    static <T> String join(T[] array, Function<T, String> text) {
        return Arrays.stream(array).map(text).collect(Collectors.joining());
    }

    static String join(int[] array, IntFunction<String> text) {
        return Arrays.stream(array).mapToObj(text).collect(Collectors.joining());
    }

    static String join(long[] array, LongFunction<String> text) {
        return Arrays.stream(array).mapToObj(text).collect(Collectors.joining());
    }

    static String join(double[] array, DoubleFunction<String> text) {
        return Arrays.stream(array).mapToObj(text).collect(Collectors.joining());
    }

    /** There is none of these in Java. */
    interface FloatFunction {
        String apply(float value);
    }

    static String join(float[] array, FloatFunction text) {
        StringBuilder out = new StringBuilder();
        for (float value : array) {
            out.append(text.apply(value));
        }
        return out.toString();
    }

    /**
     * Storage which is looked at in several ways. It has the characters which
     * the items are in COBOL. Classes for one of these ways have methods to
     * get and set items in it. Positions are from 1.
     */
    // -- undefined bytes ------------------------------------------------------

    /**
     * Bytes of record areas which READ left undefined, as the record was shorter ("READ
     * statement notes" in the Language Reference of 6.4), with the name of the file. The
     * rules are those of the interpreter (cobaltite_ir::undefined): what is put there is not
     * undefined any more, no statement takes the marks of bytes which it does not store, and a
     * program which uses them ends.
     */
    private record Undefined(char[] all, int from, int to, String file, String[] point, String passed) {
        Undefined(char[] all, int from, int to, String file, String[] point) {
            this(all, from, to, file, point, null);
        }
    }

    private static final List<Undefined> undefined = new ArrayList<>();

    /**
     * Bytes whose value is not known, as `cobaltite_runtime::unknown`: what EXEC SQL leaves when the
     * description of the input tells only part of a statement, or leaves a host variable as it is with
     * UNSAFE_NULL or sets the statistics of the ORACA which only the database knows. What uses them ends
     * the program, as in the interpreter.
     */
    private record Unknown(char[] all, int from, int to, String why, String name) {}

    private static final List<Unknown> unknown = new ArrayList<>();

    /** The bytes of `area` are not known: `why` says where that comes from. */
    static void unknownMark(Area area, String why, String name) {
        area.checkAddress();
        int from = area.offset();
        int to = from + area.size;
        char[] all = area.root();
        unknownKnows(all, from, to);
        unknown.add(new Unknown(all, from, to, why, name));
    }

    /**
     * The marks of the characters of an area which are not known, while a MOVE or a CALL copies them: the interpreter
     * moves them on with the characters, and ends the program only where something looks at them.
     */
    static final class NotKnown {
        private final Area from;
        private final List<Unknown> marks = new ArrayList<>();

        private NotKnown(Area from) {
            this.from = from;
        }

        /** `area` got the characters, from its start and as many as it has room for. */
        void to(Area area) {
            int at = area.offset();
            for (Unknown u : marks) {
                int end = Math.min(u.to, area.size);
                if (u.from < end) {
                    unknown.add(new Unknown(area.root(), at + u.from, at + end, u.why, u.name));
                }
            }
        }

        /** `area` got another form of what was read, as a number which is edited: nothing of the item `name` is known. */
        void toAll(Area area, String name) {
            if (!marks.isEmpty()) {
                int at = area.offset();
                unknown.add(new Unknown(area.root(), at, at + area.size, marks.get(0).why, name));
            }
        }

        /** The characters were read: those which are not known are so again. */
        void back() {
            to(from);
        }
    }

    /** Takes the marks of `area` away, so that its characters can be read. */
    static NotKnown takeNotKnown(Area area) {
        area.checkAddress();
        NotKnown out = new NotKnown(area);
        int at = area.offset();
        int end = at + area.size;
        char[] all = area.root();
        for (Unknown u : unknown) {
            if (u.all == all && u.from < end && at < u.to) {
                out.marks.add(new Unknown(null, Math.max(u.from, at) - at, Math.min(u.to, end) - at, u.why, u.name));
            }
        }
        if (!out.marks.isEmpty()) {
            unknownKnows(all, at, end);
        }
        return out;
    }

    /** The parts of `area` which are not known, each as {from, to} from its start. */
    static List<int[]> unknownRanges(Area area) {
        area.checkAddress();
        int base = area.offset();
        char[] root = area.root();
        List<int[]> out = new ArrayList<>();
        for (Unknown u : unknown) {
            if (u.all == root && u.from < base + area.size && base < u.to) {
                out.add(new int[] {Math.max(u.from, base) - base, Math.min(u.to, base + area.size) - base});
            }
        }
        out.addAll(sentinelRanges(root, base, area.size));
        out.sort((a, b) -> Integer.compare(a[0], b[0]));
        List<int[]> merged = new ArrayList<>();
        for (int[] r : out) {
            if (!merged.isEmpty() && r[0] <= merged.get(merged.size() - 1)[1]) {
                merged.get(merged.size() - 1)[1] = Math.max(merged.get(merged.size() - 1)[1], r[1]);
            } else {
                merged.add(new int[] {r[0], r[1]});
            }
        }
        return merged;
    }

    /** Why `area` is not known, if it is not. */
    static String unknownWhy(Area area) {
        area.checkAddress();
        int from = area.offset();
        int to = from + area.size;
        char[] root = area.root();
        for (int i = from; i < to; i++) {
            if (isUnknown(root[i])) {
                return UNKNOWN_REASONS.get(root[i]);
            }
        }
        for (Unknown u : unknown) {
            if (u.all == root && u.from < to && from < u.to) {
                return u.why;
            }
        }
        return null;
    }

    /**
     * The description of the input fills the parameter whose area is `area`: if the program takes its address, the area
     * is where that is, and gets storage first.
     */
    static void stored(Area area) {
        if (area.rootArea().all == null) {
            area.pointTo(Addresses.give(new Area(new char[area.size]), 0, area.size));
        }
    }

    /** The program is called with only the first `bytes` of the parameter whose area is `area` (`parm`, a REDEFINES). */
    static void calledWith(Area area, int bytes) {
        Area root = area.rootArea();
        root.calledWith = bytes < root.size ? bytes : -1;
    }

    /** The program is called without the parameter `name`, whose area is `area`. */
    static void calledWithout(Area area, String name) {
        area.rootArea().calledWithout = name;
    }

    /** Whether there are bytes for `area`: the program was called with the parameter which it is in, or that has an address. */
    static boolean hasBytes(Area area) {
        Area root = area.rootArea();
        return root.all != null && root.calledWithout == null;
    }

    /**
     * The statement gets to the parameter which `area` is in, but Java need not read or write it there: ends the run if the
     * program was called without it, as {@link Area} does where its bytes are used. True, as the next ones.
     */
    static boolean there(Area area) {
        area.checkAddress();
        Area.storage(area.rootArea());
        return true;
    }

    /**
     * Before a statement which uses `area`, the bytes of the place `name` of a parameter: ends the run if the program was
     * called with fewer, as the interpreter does where it finds the place (`range_at`: `beyond_parameter`). `area` is null
     * if the program was called without something which tells where the place is: using that ends the run.
     */
    static boolean reach(Area area, String name) {
        if (area == null) {
            return true;
        }
        Area root = area.rootArea();
        int last = area.offset() + area.size;
        if (root.calledWith >= 0 && last > root.calledWith) {
            throw error(new IllegalStateException(name + " goes up to byte " + last + ", but the program was called with something of " + root.calledWith + " bytes"));
        }
        return true;
    }

    /** Whether the program was called with fewer bytes than the parameter has which `area` is in. */
    static boolean isShort(Area area) {
        return area.rootArea().calledWith >= 0;
    }

    /**
     * What a statement evaluates before it gets to a parameter, and the check of that, in their order: each of them can end the run. True, for
     * conditions.
     */
    static boolean inOrder(Object... evaluated) {
        return true;
    }

    /** True, whether all of it was looked at or not, as what is after a division by zero. */
    static boolean done(boolean looked) {
        return true;
    }

    /**
     * The parameter `name`, the one with this number, is used: ends the run if the CALL had fewer arguments
     * (`missing_parameter` of cobaltite-runtime). True, for conditions.
     */
    static boolean given(int arguments, int number, String name) {
        if (arguments < number) {
            throw error(new IllegalStateException(name + " is used, but the program was called without it"));
        }
        return true;
    }

    /**
     * The parameter `name` is used and the CALL did not give it. What the statement does before it uses the parameter is in `before`,
     * which Java evaluates first: it can end the run for another reason.
     */
    static boolean missing(String name, Object... before) {
        throw error(failure(name + " is used, but the program was called without it"));
    }

    /** An error with this text, after `before` was evaluated, which can end the run for another reason. */
    static IllegalStateException failure(String text, Object... before) {
        return new IllegalStateException(text);
    }

    /** `cobaltite_runtime::unknown::text`. */
    static String unknownText(String name, String why) {
        return name + " is used, but what is in it is not known, as it comes from " + why;
    }

    /** Ends the program if `area` is not known, as reading it does. */
    static void checkUnknown(Area area) {
        area.checkAddress();
        for (Unknown u : unknown) {
            int from = area.offset();
            if (u.all == area.root() && u.from < from + area.size && from < u.to) {
                throw new IllegalStateException(unknownText(u.name, u.why));
            }
        }
    }

    // -- bytes which are not known, in the characters of strings ------------------

    /**
     * The unknown bytes of a description of the input (a parameter which the description does not
     * have, or the rest of one with `rest = "unknown"`), as `cobaltite_runtime::unknown`: each why
     * is a character of its own from the private use area, so that the characters of a text carry
     * them through MOVE, STRING, UNSTRING, INSPECT and the functions.
     */
    private static final char UNKNOWN_FIRST = '\uE000';
    private static final char UNKNOWN_LAST = '\uF8FF';
    private static final java.util.Map<String, Character> UNKNOWN_CHARS = new java.util.HashMap<>();
    private static final java.util.Map<Character, String> UNKNOWN_REASONS = new java.util.HashMap<>();

    static char unknownChar(String why) {
        Character c = UNKNOWN_CHARS.get(why);
        if (c == null) {
            c = (char) (UNKNOWN_FIRST + UNKNOWN_CHARS.size());
            if (c > UNKNOWN_LAST) {
                throw new IllegalStateException("too many parts of the description of the input which are not known");
            }
            UNKNOWN_CHARS.put(why, c);
            UNKNOWN_REASONS.put(c, why);
        }
        return c;
    }

    /** No byte of `area` is known, for this reason. */
    static void notKnown(Area area, String why) {
        area.checkAddress();
        area.fill(unknownChar(why));
    }

    /** How many characters of `area`, from its start, are known and not undefined: to look for the end of a text in them. */
    static int knownUpTo(Area area) {
        area.checkAddress();
        int from = area.offset();
        int to = from + area.size;
        char[] all = area.root();
        int end = from;
        while (end < to && !isUnknown(all[end])) {
            end++;
        }
        for (Unknown u : unknown) {
            if (u.all == all && u.from < end && from < u.to) {
                end = Math.max(from, u.from);
            }
        }
        for (Undefined u : undefined) {
            if (u.all == all && u.from < end && from < u.to && u.passed == null) {
                end = Math.max(from, u.from);
            }
        }
        return end - from;
    }

    static boolean isUnknown(char c) {
        return c >= UNKNOWN_FIRST && c <= UNKNOWN_LAST;
    }

    /** The why of the first unknown character of `text`, or null. */
    static String unknownReasonOf(String text) {
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (isUnknown(c)) {
                return UNKNOWN_REASONS.get(c);
            }
        }
        return null;
    }

    /** `text`, which ends the program if any of its characters is not known: `name` is what is used. */
    static String known(String text, String name) {
        String why = unknownReasonOf(text);
        if (why != null) {
            throw new IllegalStateException(unknownText(name, why));
        }
        return text;
    }

    /** The same as a condition, which is true. */
    static boolean knownBool(String text, String name) {
        known(text, name);
        return true;
    }

    /**
     * The same before a statement for a place which it need not come to: one which is not there, as with a subscript outside the table,
     * says nothing, and ends the run where the statement evaluates it. The place is not looked for if the run has nothing which is not
     * known. True, for conditions.
     */
    static boolean knownIfFound(Supplier<String> text, String name) {
        if (UNKNOWN_CHARS.isEmpty()) {
            return true;
        }
        String found = ifFound(text);
        return found == null || knownBool(found, name);
    }

    /** The same for the bytes of an area which EXEC SQL can leave not known. */
    static void checkUnknownIfFound(Supplier<Area> area) {
        Area found = unknown.isEmpty() ? null : areaIfFound(area);
        if (found != null) {
            checkUnknown(found);
        }
    }

    /** The same for undefined bytes. True, for conditions. */
    static boolean definedIfFound(Supplier<Area> area, String name) {
        Area found = undefined.isEmpty() ? null : areaIfFound(area);
        return found == null || defined(found, name);
    }

    /** The same where it is compared with 0. */
    static boolean definedWithZeroIfFound(Supplier<Area> area, String name) {
        Area found = undefined.isEmpty() ? null : areaIfFound(area);
        return found == null || definedWithZero(found, name);
    }

    /** Before a statement which changes `area`: its marks are forgotten. If there is no such place all marks stay (`forget_places`). */
    static void definesIfFound(Supplier<Area> area) {
        if (undefined.isEmpty() && unknown.isEmpty()) {
            return;
        }
        Area found = areaIfFound(area);
        if (found != null) {
            defines(found);
        }
    }

    /** An area whose storage is there too. */
    private static Area areaIfFound(Supplier<Area> area) {
        return ifFound(() -> {
            Area found = area.get();
            if (found != null) {
                found.checkAddress();
                found.root();
            }
            return found;
        });
    }

    private static <T> T ifFound(Supplier<T> place) {
        try {
            return place.get();
        } catch (IllegalStateException | IndexOutOfBoundsException | IllegalArgumentException | ArithmeticException e) {
            return null;
        }
    }

    /** The unknown ranges of these characters, relative to their start, as [from, to). */
    private static List<int[]> sentinelRanges(char[] all, int start, int size) {
        List<int[]> out = new ArrayList<>();
        int end = start + size;
        int i = start;
        while (i < end) {
            if (!isUnknown(all[i])) {
                i++;
                continue;
            }
            int j = i + 1;
            while (j < end && isUnknown(all[j])) {
                j++;
            }
            out.add(new int[] {i - start, j - start});
            i = j;
        }
        return out;
    }

    /** The same for a text. */
    private static List<int[]> sentinelRanges(String text) {
        List<int[]> out = new ArrayList<>();
        int i = 0;
        while (i < text.length()) {
            if (!isUnknown(text.charAt(i))) {
                i++;
                continue;
            }
            int j = i + 1;
            while (j < text.length() && isUnknown(text.charAt(j))) {
                j++;
            }
            out.add(new int[] {i, j});
            i = j;
        }
        return out;
    }

    private static void unknownKnows(char[] all, int from, int to) {
        if (unknown.isEmpty()) {
            return;
        }
        List<Unknown> rest = new ArrayList<>();
        for (Unknown u : unknown) {
            if (u.all != all) {
                rest.add(u);
                continue;
            }
            if (u.from < Math.min(from, u.to)) {
                rest.add(new Unknown(all, u.from, Math.min(from, u.to), u.why, u.name));
            }
            if (Math.max(to, u.from) < u.to) {
                rest.add(new Unknown(all, Math.max(to, u.from), u.to, u.why, u.name));
            }
        }
        unknown.clear();
        unknown.addAll(rest);
    }

    private static void unknownClearKnown(char[] all, int from, int to) {
        unknownKnows(all, from, to);
    }

    /** After a READ which gave a record of `length` characters to this area. */
    static void readTo(Area area, int length, String file) {
        readTo(area, length, file, null);
    }

    /** The same; with HOSTFD of Micro Focus `point` is what is decided at UFI041: code, "accept" or "refuse", and the text. */
    static void readTo(Area area, int length, String file, String[] point) {
        defines(area);
        if (length < area.size) {
            int at = area.offset();
            undefined.add(new Undefined(area.root(), at + length, at + area.size, file, point));
        }
    }

    /**
     * [MF] HOSTFD (HRCDRHCDIR8S): after a successful OPEN of `file`, nothing has filled its record area since. `point` is
     * what is decided at UFI040: code, "accept" or "refuse", and the text.
     */
    static void opened(Area area, String file, String[] point) {
        defines(area);
        if (area.size > 0) {
            int at = area.offset();
            undefined.add(new Undefined(area.root(), at, at + area.size, file, point));
        }
    }

    /**
     * [MF] READ NEXT or PREVIOUS of `file` came to a locked record, and its RELATIVE KEY, which `area` has, has another number: what
     * it has is not known until something is put there (HRLHLHPDFB03). `point` is what is decided at UFI037, as for {@link #opened}.
     */
    static void lockedKey(Area area, String file, String[] point) {
        defines(area);
        int at = area.offset();
        undefined.add(new Undefined(area.root(), at, at + area.size, file, point));
    }

    /** [MF] HOSTFD: after CLOSE the record area is no longer there, and the marks of its characters are gone. */
    static void closed(Area area) {
        defines(area);
    }

    /** After a READ of a file whose rest of the area is undefined but not followed: a record shorter than `size` ends the program. */
    static void shortRead(int length, int size, String text) {
        if (length < size) {
            throw new IllegalStateException(text);
        }
    }

    /** Before INITIALIZE of {@code area}: what READ left undefined in it can be used from then on, as {@code Marks::pass_over} of cobaltite_runtime::undefined. */
    static void passedOver(Area area, String name) {
        area.checkAddress();
        if (undefined.isEmpty()) {
            return;
        }
        char[] all = area.root();
        int from = area.offset();
        int to = from + area.size;
        List<Undefined> rest = new ArrayList<>();
        for (Undefined u : undefined) {
            if (u.all != all || u.to <= from || to <= u.from || u.passed != null || u.point != null) {
                rest.add(u);
                continue;
            }
            if (u.from < from) {
                rest.add(new Undefined(all, u.from, from, u.file, u.point));
            }
            if (to < u.to) {
                rest.add(new Undefined(all, to, u.to, u.file, u.point));
            }
            rest.add(new Undefined(all, Math.max(u.from, from), Math.min(u.to, to), u.file, u.point, name));
        }
        undefined.clear();
        undefined.addAll(rest);
    }

    /** An area before a statement which reads it puts something there: its characters and their marks, or null for the marks if it has none. */
    record Before(Area area, String was, List<Undefined> marks) {}

    static Before before(Area area) {
        if (undefined.isEmpty()) {
            return null;
        }
        List<Undefined> marks = marksOf(area);
        return marks.isEmpty() ? null : new Before(area, area.rawText(), marks);
    }

    /**
     * After it stored the whole area: only what it changed is stored, as {@code Marks::put_back} of cobaltite_runtime::undefined. A character which is as
     * it was is still what was left there, and has its mark.
     */
    static void putBack(Before before) {
        if (before != null) {
            String now = before.area.rawText();
            keeps(before, i -> now.charAt(i) == before.was.charAt(i));
        }
    }

    /** The same after STRING, which stores only {@code length} characters from {@code position} on, from 1, each of {@code width} bytes. */
    static void strung(Before before, int position, int length, int width) {
        if (before != null) {
            boolean isInside = position >= 1 && position <= before.area.size / width;
            keeps(before, i -> !isInside || i / width < position - 1 || i / width >= position - 1 + length);
        }
    }

    private static void keeps(Before before, java.util.function.IntPredicate isLeft) {
        char[] all = before.area.root();
        int at = before.area.offset();
        for (Undefined u : before.marks) {
            for (int from = u.from; from < u.to; from++) {
                int to = from;
                while (to < u.to && isLeft.test(to)) {
                    to++;
                }
                if (from < to) {
                    undefined.add(new Undefined(all, at + from, at + to, u.file, u.point, u.passed));
                    from = to;
                }
            }
        }
    }

    /** What is put there is not undefined any more. */
    static void defines(Area area) {
        area.checkAddress();
        defines(area.root(), area.offset(), area.offset() + area.size);
    }

    private static void defines(char[] all, int from, int to) {
        unknownKnows(all, from, to);
        if (undefined.isEmpty()) {
            return;
        }
        List<Undefined> rest = new ArrayList<>();
        for (Undefined u : undefined) {
            if (u.all != all) {
                rest.add(u);
                continue;
            }
            if (u.from < Math.min(from, u.to)) {
                rest.add(new Undefined(all, u.from, Math.min(from, u.to), u.file, u.point, u.passed));
            }
            if (Math.max(to, u.from) < u.to) {
                rest.add(new Undefined(all, Math.max(to, u.from), u.to, u.file, u.point, u.passed));
            }
        }
        undefined.clear();
        undefined.addAll(rest);
    }

    /** The undefined characters of an area which a MOVE takes, from its start, as `cobaltite_runtime::undefined::Taken`. */
    private record Taken(int size, List<Undefined> marks) {}

    /** What the MOVE statement being executed takes, in the order of its moves. */
    private static final List<Taken> taken = new ArrayList<>();

    /** Before a MOVE statement: the marks of the characters of the area which one of its moves carries as they are. */
    static void take(Area area) {
        area.checkAddress();
        taken.add(new Taken(area.size, marksOf(area)));
    }

    /** The marks of an area, from its start. */
    private static List<Undefined> marksOf(Area area) {
        int at = area.offset();
        char[] all = area.root();
        List<Undefined> marks = new ArrayList<>();
        for (Undefined u : undefined) {
            if (u.all == all && u.from < at + area.size && at < u.to) {
                marks.add(new Undefined(null, Math.max(u.from, at) - at, Math.min(u.to, at + area.size) - at, u.file, u.point, u.passed));
            }
        }
        return marks;
    }

    /**
     * After it: the area to which move {@code n} put those characters, from the left, or from the right if it is
     * {@code justified} ("Alignment rules", p. 174, and "JUSTIFIED clause", p. 198 of the Language Reference of 6.4),
     * gets their marks.
     */
    static void carry(int n, Area area, boolean justified) {
        area.checkAddress();
        Taken t = taken.get(n);
        int at = area.offset();
        char[] all = area.root();
        int shift = justified ? area.size - t.size : 0;
        for (Undefined u : t.marks) {
            int from = Math.max(u.from + shift, 0);
            int to = Math.min(u.to + shift, area.size);
            if (from < to) {
                undefined.add(new Undefined(all, at + from, at + to, u.file, u.point, u.passed));
            }
        }
    }

    /** The end of the MOVE statement. */
    static void carried() {
        taken.clear();
    }

    /**
     * After FASTINIT copied the bytes of `from` to `to` of a table, which have the same size: `to` gets the marks of
     * undefined bytes and of bytes not known which `from` has, also those of ACCEPT ... FROM ENVIRONMENT and of a NULL,
     * and its own go (HRLHLHPDF90B).
     */
    static void copyMarks(Area from, Area to) {
        from.checkAddress();
        to.checkAddress();
        if (undefined.isEmpty() && unknown.isEmpty()) {
            return;
        }
        List<Undefined> marks = marksOf(from);
        List<Unknown> notKnown = new ArrayList<>();
        int fromAt = from.offset();
        char[] fromAll = from.root();
        for (Unknown u : unknown) {
            if (u.all == fromAll && u.from < fromAt + from.size && fromAt < u.to) {
                notKnown.add(new Unknown(null, Math.max(u.from, fromAt) - fromAt, Math.min(u.to, fromAt + from.size) - fromAt, u.why, u.name));
            }
        }
        defines(to);
        int at = to.offset();
        char[] all = to.root();
        for (Undefined u : marks) {
            int start = Math.max(u.from, 0);
            int end = Math.min(u.to, to.size);
            if (start < end) {
                undefined.add(new Undefined(all, at + start, at + end, u.file, u.point, u.passed));
            }
        }
        for (Unknown u : notKnown) {
            int end = Math.min(u.to, to.size);
            if (u.from < end) {
                unknown.add(new Unknown(all, at + u.from, at + end, u.why, u.name));
            }
        }
    }

    /** How many characters an area has. */
    static int sizeOf(Area area) {
        return area.size;
    }

    /** The same as a condition, which is true. */
    static boolean defined(Area area, String name) {
        used(area, name);
        return true;
    }

    /** The characters of `name`, which are those of the area, are used. */
    static void used(Area area, String name) {
        area.checkAddress();
        int from = area.offset();
        usedPart(area.root(), from, from + area.size, name);
    }

    /** The same for the first `length` of them. */
    static void used(Area area, int length, String name) {
        area.checkAddress();
        int from = area.offset();
        usedPart(area.root(), from, from + Math.min(length, area.size), name);
    }

    /**
     * [MF] What a routine for files left in `area` is the point `code` (UCA051, UCA053, UCA057 to UCA059), as `mark_point` of
     * `cobaltite_runtime::undefined`: `decision` is `-` and the refusal, or `+` and the warning. With `isFailure` it is a status which
     * is not 0, so that a comparison with 0 is known.
     */
    static void untold(Area area, String code, String decision, boolean isFailure) {
        defines(area);
        String[] point = {code, decision.startsWith("-") ? "refuse" : "accept", decision.substring(1), isFailure ? "failure" : ""};
        undefined.add(new Undefined(area.root(), area.offset(), area.offset() + area.size, "", point));
    }

    /** [MF] A RETURN-CODE went from one program to another, with what {@link #untold} tells of it; from null: a number which is known. */
    static void passes(Area from, Area to) {
        List<String[]> points = new ArrayList<>();
        for (Undefined u : undefined) {
            if (from != null && u.all == from.root() && u.point != null) {
                points.add(u.point);
            }
        }
        defines(to);
        points.forEach(p -> undefined.add(new Undefined(to.root(), to.offset(), to.offset() + to.size, "", p)));
    }

    /** The number which goes to the system, if the marks of it do not end the run. */
    static int told(int code, Area marks) {
        used(marks, "RETURN-CODE");
        return code;
    }

    /** As {@link #defined}, for a comparison with 0. */
    static boolean definedWithZero(Area area, String name) {
        area.checkAddress();
        int from = area.offset();
        boolean isKnown = undefined.stream().filter(u -> u.all == area.root() && u.from < from + area.size && from < u.to)
            .allMatch(u -> u.point != null && u.point.length > 3 && u.point[3].equals("failure"));
        return isKnown || defined(area, name);
    }

    private static void usedPart(char[] all, int from, int to, String name) {
        String passed = null;
        for (Undefined u : undefined) {
            if (u.all == all && u.from < to && from < u.to) {
                if (u.passed != null) {
                    passed = u.passed;
                    continue;
                }
                if (u.point != null && u.point.length > 3) {
                    // [MF] What a routine for files does not tell (UCA051, UCA053, UCA057 to UCA059).
                    if (u.point[1].equals("refuse")) {
                        throw new IllegalStateException(u.point[2]);
                    }
                    noted(u.point[2]);
                    continue;
                }
                if (u.point != null) {
                    // [MF] HOSTFD: nothing has filled these bytes since the file was opened (HRCDRHCDIR8S), UFI040, or they
                    // are after the record which READ gave (HRLHLHPDFB02), UFI041. Or it is a RELATIVE KEY after a locked record: UFI037.
                    if (u.point[1].equals("refuse")) {
                        String why = switch (u.point[0]) {
                            case "UFI037" -> "READ NEXT or PREVIOUS of the file " + u.file + " came to a locked record (9/068), and no page tells whether its RELATIVE KEY"
                                + " has the number of that record";
                            case "UFI041" -> "READ left it undefined, as the record of " + u.file + " was shorter (HOSTFD, HRLHLHPDFB02)";
                            default -> "nothing has filled it since the file " + u.file + " was opened (HOSTFD, HRCDRHCDIR8S)";
                        };
                        throw new IllegalStateException("not supported: " + name + " is used, but " + why + " (" + u.point[2] + ")");
                    }
                    noted(u.point[2]);
                    continue;
                }
                throw leftUndefined(name + " is used", u.file);
            }
        }
        // Once for the look, and only where nothing stops the run: `passed_text` of cobaltite_runtime::undefined.
        if (passed != null) {
            noted(name + " is used, with bytes which INITIALIZE of " + passed + " left as they were, without a value, as those of FILLER, of an index data item or a pointer, or of an item which REPLACING does not name: READ of a shorter record or ACCEPT ... FROM ENVIRONMENT without the variable left these bytes undefined "
                + "(docs/using/other-results.md)");
        }
    }

    /** What is after an argument in its record, as a program which is called tells of it: from its start, without any character. Null: nothing. */
    static Area behindFrom(Area storage, int start) {
        return storage == null ? null : storage.within(start, 0);
    }

    /**
     * Before a CALL of {@code called}: what is after the argument {@code name} in its record is used as far as its parameter goes, {@code reach}
     * characters from the start of the argument, or -1 for all of the record. READ must not have left any of them undefined.
     */
    static void usedBehind(Area storage, int start, int reach, String name, String called, String parameter) {
        if (storage == null) {
            return;
        }
        char[] all = storage.root();
        int from = storage.offset() + start;
        int to = reach < 0 ? all.length : from + reach;
        for (Undefined u : undefined) {
            // As `left_by_read`: not a mark which is only told, of what INITIALIZE passed over.
            if (u.all == all && u.from < to && from < u.to && u.point == null && u.passed == null) {
                throw leftUndefined("what is after " + name + " in its record is used by " + called + ", whose parameter " + parameter + " is longer", u.file);
            }
        }
    }

    /** So many characters of a record or item, from this one on, counted from 0: spaces where it has no more. */
    static String charactersFrom(String all, int start, int size) {
        return pad(all.substring(start, Math.min(all.length(), start + size)), size);
    }

    private static IllegalStateException leftUndefined(String used, String file) {
        return new IllegalStateException(used + ", but READ left it undefined, as the record of " + file
            + " was shorter (\"READ statement notes\" in the Language Reference of 6.4; no IBM manual from OS/VS COBOL of 1983 to Enterprise COBOL 6.4 tells what these bytes hold, see docs/evidence/README.md#ibm-rest-of-area)");
    }

    /** EXTERNAL records: the storage of each, by its name. */
    private static final java.util.Map<String, Area> EXTERNALS = new java.util.HashMap<>();

    /**
     * The storage of an EXTERNAL record, which all programs with one of this name share: made by the first one, with
     * the byte {@code byteAtFirst} everywhere but in its object references, which are null: {@code nulls} has where each is and its
     * size. Another one can have a shorter record only if {@code canBeShorter}.
     */
    static Area external(String record, String name, int size, int byteAtFirst, String program, boolean canBeShorter, int... nulls) {
        Area first = EXTERNALS.get(name);
        if (first == null) {
            first = new Area(size, String.valueOf((char) byteAtFirst).repeat(size));
            for (int i = 0; i < nulls.length; i += 2) {
                first.put(nulls[i], nulls[i + 1], "\0".repeat(nulls[i + 1]));
            }
            first.external = true;
            EXTERNALS.put(name, first);
        } else if (size > first.size || size < first.size && !canBeShorter) {
            throw new IllegalStateException("the EXTERNAL record " + record + " has " + size + " bytes in " + program
                    + ", but " + first.size + " bytes in the program before");
        }
        return size == first.size ? first : first.part(1, size);
    }

    static class Area {
        /** What it is a part of. If that is at another place then this is too. */
        private Area of;
        /** Where it starts in that. */
        private int start;
        /** Only if it is not a part of another one. */
        private final char[] all;
        /** The program which has it was cancelled, or its LOCAL-STORAGE is gone after a call. */
        private boolean gone;
        /** [MF] The refusal of its use, as the INITIAL program which it went with has ended (UCA077). */
        private String inDoubt;
        /** An EXTERNAL record, of which a program can have a shorter view. */
        private boolean external;
        private final int size;

        /** Storage of so many characters, all spaces. */
        Area(int size) {
            this(size, "");
        }

        /** Storage of so many characters, all zeros: as ALLOCATE gives it, without a copy of them. */
        private Area(char[] zeros) {
            this.all = zeros;
            this.size = zeros.length;
        }

        Area(int size, String text) {
            this.all = new char[size];
            this.size = size;
            put(1, size, text);
        }

        /** How many characters it has. */
        int size() {
            return size;
        }

        /** The same storage. */
        Area(Area other) {
            this(other, 1, other.size);
        }

        /** Storage which a pointer gives it: none until then. */
        Area(int size, boolean none) {
            this.all = null;
            this.size = size;
        }

        /**
         * [MF] Called where its bytes are used. The class of a record which is where a pointer says ends the run here with a
         * message which names the record, if it has no address.
         */
        void checkAddress() {
        }

        /** A record where a pointer says, which has no address until SET ADDRESS OF gives it one. */
        static Area unset(int size) {
            return new Area(size, true);
        }

        /** Of a parameter: it is the storage of its argument. */
        private boolean isPassed;
        /** The address which SET ADDRESS OF gave a record where a pointer says. */
        private long address;
        /** [MF] The address of this record is that of a copy made for a call BY CONTENT or of a literal. */
        private boolean fromCopy;
        /** That address is not that of any storage which there is. */
        private boolean nowhere;
        /**
         * Of a parameter which is the storage of its argument: where the piece of storage which
         * that is in starts in its root, and its size, which give its address. -1 if not known.
         */
        private int pieceFirst = -1;
        private int pieceSize;
        /**
         * Of the area of a parameter of the first program, which the description of the input fills: how many of its
         * bytes the program is called with (-1: all), and the name of the parameter if it is called without it.
         */
        private int calledWith = -1;
        private String calledWithout;

        /**
         * SET ADDRESS OF: from now on it is where the address is, which is found again when it is
         * used, as in the interpreter. It need not fit there.
         */
        final void pointTo(long address) {
            pointTo(address, false);
        }

        /** The same, for the address of a copy made for a call BY CONTENT or of a literal, or of one not a copy. */
        final void pointTo(long address, boolean copy) {
            this.address = address;
            fromCopy = copy;
            pieceFirst = -1;
            Addresses.Piece piece = address == 0 ? null : Addresses.at(address);
            nowhere = address != 0 && piece == null;
            of = piece == null ? null : piece.root();
            start = piece == null ? 0 : piece.start() + (int) (address - piece.first());
        }

        /** [MF] Whether its address is that of a copy made for a call BY CONTENT or of a literal. */
        final boolean fromCopy() {
            return fromCopy;
        }

        /** Its address, if a pointer gave it one: 0 if not. */
        final long address() {
            return address;
        }

        /** The area which has the storage which it is in. */
        private Area rootArea() {
            Area a = this;
            while (a.of != null) {
                a = a.of;
            }
            return a;
        }

        Area(Area other, int position, int size) {
            checkPart(other.size, position, size);
            this.all = null;
            this.of = other;
            this.start = position - 1;
            this.size = size;
        }

        /**
         * From now on this is the same storage as the start of another one,
         * which can be longer. It is for parameters.
         */
        final void shareWith(Area other) {
            checkPart(other.size, 1, size);
            of = other;
            isPassed = true;
            pieceFirst = -1;
        }

        /** The same, where the piece of storage which it is in is known, for its address. */
        private void shareWith(Area other, int first, int size) {
            shareWith(other);
            pieceFirst = first;
            pieceSize = size;
        }

        /** Where its piece starts, for another parameter which is passed this. */
        private int pieceFirst() {
            return pieceFirst;
        }

        private int pieceSize() {
            return pieceSize;
        }

        /**
         * Where the storage which it is in ends in its root: that of the piece which a parameter was given, or which is at
         * the address of a record, or all of it, of which a program may be called with less.
         */
        private int memoryEnd() {
            for (Area a = this; ; a = a.of) {
                if (a.pieceFirst >= 0) {
                    return a.pieceFirst + a.pieceSize;
                }
                if (a.address != 0) {
                    Addresses.Piece piece = Addresses.at(a.address);
                    if (piece == null) {
                        throw new IllegalStateException("a record is used, but its address is not that of any storage, or of storage which is gone");
                    }
                    return piece.start() + piece.size();
                }
                if (a.of == null) {
                    return a.calledWith >= 0 ? a.calledWith : a.size;
                }
            }
        }

        /** A part of it, which is still the same storage. */
        Area part(int position, int size) {
            return new Area(this, position, size);
        }

        /** Without a look at where that is: {@code reach} did that. */
        Area(Area other, int start, int size, boolean isReached) {
            this.all = null;
            this.of = other;
            this.start = start;
            this.size = size;
        }

        /** [MF] An occurrence for which {@code reach} gave the index: it can be behind what this is. */
        Area reached(int position, int size) {
            return new Area(this, position - 1, size, true);
        }

        /**
         * [MF] With NOBOUND and NOBOUNDOPT (HRCDRHCDIR1I): the index from 0 of the last subscript of the item {@code name} of this
         * record, whose first occurrence is at {@code position} and has {@code size} characters. A place outside the record, which has
         * {@code end} characters, ends the run ({@code statements::reached}); {@code end} is -1 for storage which is passed or
         * addressed, which ends where that does.
         */
        final int reach(String name, int position, int size, int end, int[] strides, int[] counts, long... subscripts) {
            long at = position - 1;
            int outside = -1;
            for (int i = 0; i < subscripts.length; i++) {
                if (outside < 0 && (subscripts[i] < 1 || subscripts[i] > counts[i])) {
                    outside = i;
                }
                at += (long) anyIndex(subscripts[i]) * strides[i];
            }
            if (outside >= 0) {
                if (at < 0 || end >= 0 && at + size > end) {
                    throw new IndexOutOfBoundsException(outsideTable(String.valueOf(subscripts[outside]), counts[outside], name).getMessage()
                            + ": with NOBOUND it reaches what is in the same record, and what is outside of that is not known (HRCDRHCDIR1I)");
                }
                if (end < 0) {
                    checkPassed(name, at + size);
                }
            }
            return anyIndex(subscripts[subscripts.length - 1]);
        }

        /**
         * [MF] The same with BOUND, for a table of tables: "only the composite subscript is checked" (HRCDRHCDIR1H), so the place has to be
         * in the outermost table, which has the characters from {@code first}, counted from 0, to before {@code end}.
         */
        final int reachInTable(String name, int position, int size, int first, int end, int[] strides, int[] counts, long... subscripts) {
            long at = position - 1;
            int outside = -1;
            for (int i = 0; i < subscripts.length; i++) {
                if (outside < 0 && (subscripts[i] < 1 || subscripts[i] > counts[i])) {
                    outside = i;
                }
                at += (long) anyIndex(subscripts[i]) * strides[i];
            }
            if (outside >= 0) {
                if (at < first || at + size > end) {
                    throw outsideTable(String.valueOf(subscripts[outside]), counts[outside], name);
                }
                checkPassed(name, at + size);
            }
            return anyIndex(subscripts[subscripts.length - 1]);
        }

        final int reach(String name, int position, int size, int end, int stride, int count, long subscript) {
            return reach(name, position, size, end, new int[] {stride}, new int[] {count}, subscript);
        }

        /** Whether the storage which this record is passed or addressed as has so many characters: `beyond_parameter`, `beyond_address`. */
        private void checkPassed(String name, long last) {
            Area a = this;
            while (a.of != null && !a.isPassed && a.address == 0) {
                a = a.of;
            }
            if (a.address != 0) {
                Addresses.Piece piece = Addresses.at(a.address);
                long there = piece == null ? last : piece.first() + piece.size() - a.address;
                if (last > there) {
                    throw error(new IllegalStateException(name + " goes up to byte " + last + ", but there are only " + there + " bytes from the address of its record on"));
                }
                return;
            }
            int there = a.of != null ? a.of.size : a.calledWith >= 0 ? a.calledWith : a.size;
            if (last > there) {
                throw error(new IllegalStateException(name + " goes up to byte " + last + ", but the program was called with something of " + there + " bytes"));
            }
        }

        /** The same size, `by` bytes further on in the storage which it is in: an occurrence of a host table of EXEC SQL. */
        Area shifted(int by) {
            return new Area(rootArea(), offset() + by + 1, size);
        }

        /** So many bytes of the storage which it is in, `by` bytes after its start; also none: for JSON and XML. */
        Area within(int by, int size) {
            return new Area(size, rootArea(), offset() + by);
        }

        /** The storage where it is now, wherever a later CALL or SET ADDRESS OF puts it (REF of SET DESCRIPTOR): there has to be some. */
        final Area now() {
            checkAddress();
            storage(rootArea());
            return within(0, size);
        }

        /** Whether its storage is still there. */
        final boolean isThere() {
            Area root = rootArea();
            return root.all != null && !root.gone && !root.nowhere;
        }

        /** Of another one, from `start`, also without any character. */
        Area(int size, Area other, int start) {
            if (start < 0 || size < 0 || start + size > other.size) {
                throw error(new IndexOutOfBoundsException("(" + (start + 1) + ":" + size + ") is not within " + other.size + " characters"));
            }
            this.all = null;
            this.of = other;
            this.start = start;
            this.size = size;
        }

        /** Whether two of them have characters which are the same storage. */
        static boolean overlap(Area a, Area b) {
            int first = a.offset();
            int second = b.offset();
            return a.root() == b.root() && first < second + b.size && second < first + a.size;
        }

        /** How many characters there are from its start to the end of the storage which it is in. */
        final int room() {
            return rootArea().size - offset();
        }

        /** So many characters from its start, which can be more than it has, as far as the storage goes which it is in. */
        Area reaching(int size) {
            return new Area(rootArea(), offset() + 1, size);
        }

        /** How far the start of the second one is behind that of the first one; null if they are not in the same storage. */
        static Integer distance(Area a, Area b) {
            return a.root() == b.root() ? b.offset() - a.offset() : null;
        }

        /** The storage which it is in. */
        private char[] root() {
            checkAddress();
            Area a = this;
            while (a.of != null) {
                a = a.of;
            }
            return storage(a).all;
        }

        /** Where it starts in that. */
        private int offset() {
            int at = 0;
            for (Area a = this; a.of != null; a = a.of) {
                at += a.start;
            }
            return at;
        }

        /** All of it. */
        final String text() {
            checkUnknown(this);
            int at = offset();
            return new String(characters(at, size), at, size);
        }

        /** All of it, also what is not known, as the interpreter reads the text of a dynamic statement. */
        final String rawText() {
            int at = offset();
            return new String(characters(at, size), at, size);
        }

        final void set(String text) {
            put(1, size, text);
        }

        /** Some of its characters, without the spaces at the end. */
        final String get(int position, int size) {
            return strip(part(position, size).text());
        }

        /** The storage itself, which a record has only if it has an address. */
        /** For a recursive program: where it is, and what it has, to be given back after a call. */
        final Object saved() {
            return new Object[] {of, start, all == null ? null : all.clone(), address, nowhere, pieceFirst, pieceSize};
        }

        final void restore(Object state) {
            Object[] s = (Object[]) state;
            of = (Area) s[0];
            start = (int) s[1];
            address = (long) s[3];
            nowhere = (boolean) s[4];
            pieceFirst = (int) s[5];
            pieceSize = (int) s[6];
            if (all != null) {
                System.arraycopy((char[]) s[2], 0, all, 0, all.length);
            }
        }

        /** Its addresses are not good any more. */
        final void forget() {
            gone = true;
            Addresses.forget(this);
        }

        /**
         * The characters of the storage which this is in, for `size` of them from `at` on: those have to be there, and in the
         * piece of storage which a parameter got, which can end before the storage does.
         */
        private char[] characters(int at, int size) {
            checkAddress();
            int first = 0;
            long end = Long.MAX_VALUE;
            Area a = this;
            for (; a.of != null; a = a.of) {
                if (a.pieceFirst >= 0 && (long) a.pieceFirst + a.pieceSize < end) {
                    first = a.pieceFirst;
                    end = (long) a.pieceFirst + a.pieceSize;
                }
            }
            char[] all = storage(a).all;
            if (all.length < end) {
                first = 0;
                end = all.length;
            }
            if (at < 0 || (long) at + size > end) {
                throw error(new IllegalStateException("a record is used up to byte " + ((long) at + size - first) + " of its storage, which has only " + (end - first) + " bytes"));
            }
            return all;
        }

        private static Area storage(Area root) {
            if (root.nowhere) {
                throw new IllegalStateException("a record is used, but its address is not that of any storage, or of storage which is gone");
            }
            if (root.gone) {
                throw new IllegalStateException("a record is used, but its address is that of storage which is gone");
            }
            if (root.all == null) {
                throw error(new IllegalStateException("a record is used, but it has no address"));
            }
            if (root.calledWithout != null) {
                throw error(new CalledWithout(root.calledWithout));
            }
            if (root.inDoubt != null) {
                throw new IllegalStateException(root.inDoubt);
            }
            return root;
        }

        final void put(int position, int size, String text) {
            checkPart(this.size, position, size);
            int at = position - 1;
            Area a = this;
            for (; a.of != null; a = a.of) {
                at += a.start;
            }
            char[] there = characters(at, size);
            pad(text, size).getChars(0, size, there, at);
            defines(a.all, at, at + size);
        }

        /** This character everywhere, without a copy of them all, for which the heap can have no room. */
        final void fill(char c) {
            int at = offset();
            char[] there = characters(at, size);
            java.util.Arrays.fill(there, at, at + size, c);
            defines(there, at, at + size);
        }
    }

    /**
     * The addresses of storage, as the interpreter gives them (cobaltite_runtime::pointer): a
     * piece of storage, a record, gets one when it is first asked for, after those given before;
     * there is always something free after it, and an address of storage which is gone is given again only when no
     * unused one is left: the one gone longest ago first, until pieces side by side had to be put together. So an address of
     * storage which is gone, or one beyond its piece, is found out when it is used.
     */
    static final class Addresses {
        /** So that small numbers are no addresses. */
        private static long next = 0x1_0000L;

        /** A piece of storage: a record in the storage of an area, from `start` on. */
        record Piece(Area root, int start, int size, long first) {
        }

        private record Key(Area root, int start) {
        }

        private static final java.util.HashMap<Key, Long> given = new java.util.HashMap<>();
        /** See copyAt. */
        static final java.util.HashMap<String, Area> copies = new java.util.HashMap<>();
        private static final java.util.TreeMap<Long, Piece> pieces = new java.util.TreeMap<>(Long::compareUnsigned);

        private Addresses() {
        }

        /** All which ALLOCATE can give at the same time, in bytes. */
        private static final long MAX_ALLOCATED = 1L << 30;
        /**
         * Storage which is there until it is given back. `isOfRoutine`: [MF] CBL_ALLOC_MEM gave it, or "malloc" of the class
         * library, which FREE takes too (`takesFree`). `owner`: the program whose CANCEL gives it back (HRCLRHCALL1B).
         */
        private static final class Block {
            final int size;
            boolean isOfRoutine;
            boolean takesFree = true;
            boolean isShared;
            String owner;

            Block(int size) {
                this.size = size;
            }
        }

        private static final java.util.HashMap<Long, Block> blocks = new java.util.HashMap<>();
        /** The bytes which were asked for, of all of them. */
        private static long allocated;
        /** The addresses which the pointers of the run can have, from 0 to before this: with 4 bytes they come to an end. */
        static long limit = Long.MAX_VALUE;
        /** The next one from there on, which no pointer of that size can have. */
        private static long beyond;
        /** Those of storage which is gone, each from and to, in the order in which it went, or as joinGone left them. Only where they come to an end. */
        private static final java.util.ArrayDeque<long[]> gone = new java.util.ArrayDeque<>();

        /** The bytes of the smallest pointer of the run, which tells how many addresses there are. Each class which can give one tells it when it is loaded. */
        static void pointers(int bytes) {
            limit = bytes < 8 ? 1L << 8 * Math.max(bytes, 4) : Long.MAX_VALUE;
        }

        /**
         * ALLOCATE of so many bytes, what is after the point counting as one more: the address of new
         * storage with zeros, or 0 if there is no room, also in the heap.
         */
        static long allocate(java.math.BigDecimal bytes) {
            java.math.BigDecimal whole = bytes.setScale(0, java.math.RoundingMode.CEILING);
            if (whole.signum() <= 0 || whole.compareTo(java.math.BigDecimal.valueOf(MAX_ALLOCATED - allocated)) > 0) {
                return 0;
            }
            int size = whole.intValueExact();
            Area root;
            try {
                root = new Area(new char[size]);
            } catch (OutOfMemoryError e) {
                return 0;
            }
            long address = freeAddress(size);
            if (address == 0) {
                return 0;
            }
            allocated += size;
            has(root, 0, size, address);
            blocks.put(address, new Block(size));
            return address;
        }

        /** [MF] The storage at this address is of CBL_ALLOC_MEM, and goes with the program `owner` if there is one. */
        static void isOfRoutine(long address, String owner, boolean isShared) {
            Block block = blocks.get(address);
            block.isOfRoutine = true;
            block.takesFree = false;
            block.owner = owner;
            block.isShared = isShared;
        }

        /** [MF] The same for "malloc" of the class library, whose storage FREE takes too. */
        static void isOfClassLibrary(long address) {
            blocks.get(address).isOfRoutine = true;
        }

        /** [MF] The bytes of all shared memory. */
        static long shared() {
            return blocks.values().stream().filter(b -> b.isShared).mapToLong(b -> b.size).sum();
        }

        /** [MF] Whether CBL_FREE_MEM can give back what starts at this address; ends the run if its program has ended (UCA077). */
        static boolean isOfRoutine(long address) {
            Block block = blocks.get(address);
            if (block != null && pieces.get(address).root().inDoubt != null) {
                throw new IllegalStateException(pieces.get(address).root().inDoubt);
            }
            return block != null && block.isOfRoutine;
        }

        /** The storage at this address, which is a block, is given back. */
        static void release(long address) {
            allocated -= blocks.remove(address).size;
            pieces.get(address).root().forget();
        }

        /** [MF] CANCEL of these programs: what they have from CBL_ALLOC_MEM goes with them (HRCLRHCALL1B). */
        static void ended(String... programs) {
            for (String program : programs) {
                owned(program).forEach(Addresses::release);
            }
        }

        private static java.util.List<Long> owned(String program) {
            return blocks.entrySet().stream().filter(b -> program.equals(b.getValue().owner)).map(java.util.Map.Entry::getKey).sorted().toList();
        }

        /**
         * [MF] The INITIAL program `program`, or one in it, has ended: what went with it stays to the end of the run. `point` is what
         * is decided at UCA077: `-` and the refusal of its use, or `+` and the warning.
         */
        static void outlives(String program, String point) {
            java.util.List<Long> all = owned(program);
            for (long address : all) {
                blocks.get(address).owner = null;
                pieces.get(address).root().inDoubt = point.startsWith("-") ? point.substring(1) : null;
            }
            if (!all.isEmpty() && point.startsWith("+")) {
                noted(point.substring(1));
            }
        }

        /** The storage which ALLOCATE gave at an address. */
        static Area block(long address) {
            return pieces.get(address).root();
        }

        /**
         * FREE of the storage of ALLOCATE at an address: whether it was that. Its addresses are not
         * good any more. With the rules of GnuCOBOL another address is left alone.
         */
        static boolean free(long address, String name, boolean hasGnucobolPointers) {
            Block block = blocks.get(address);
            if (block == null || !block.takesFree) {
                if (hasGnucobolPointers) {
                    return false;
                }
                throw new IllegalStateException("FREE for " + name + ", which does not have the address of storage from ALLOCATE");
            }
            release(address);
            return true;
        }

        /** The programs which have addresses, by them. */
        private static final java.util.HashMap<Long, String> programs = new java.util.HashMap<>();

        /** SET ... TO ENTRY: the address of a program, which keeps it until CANCEL. */
        static long ofProgram(String program) {
            for (var p : programs.entrySet()) {
                if (p.getValue().equals(program)) {
                    return p.getKey();
                }
            }
            long address = take(1);
            programs.put(address, program);
            return address;
        }

        /**
         * [MF] SET ... TO ENTRY of entry point `k` of an ENTRY statement: its address, or that of the error procedure
         * if it is not available, as its program was not called before; `why` is what a CALL says then (HRLHLHPDFC03).
         */
        static long ofEntry(String program, int k, boolean isAvailable, String why) {
            return ofProgram(isAvailable ? program + "#" + k : "!" + why);
        }

        /** [MF] The same of a name which no program and no entry point has: the address of the error procedure. */
        static long ofMissing(String name) {
            return ofProgram("! is called, but there was no program " + debug(name) + " when SET gave it the address (HRLHLHPDFC03)");
        }

        /** [MF] The same of a routine of the run-time system, which no pointer can call; `why` is what a CALL of the pointer says after its name. */
        static long ofRoutine(String why) {
            return ofProgram("!" + why);
        }

        /** The program, or its entry point, which CALL through the pointer `name` calls. */
        static String called(long address, String name) {
            String program = programs.get(address);
            if (program != null && program.startsWith("!")) {
                throw new IllegalStateException(name + program.substring(1));
            }
            if (program != null) {
                return program;
            }
            if (address == 0) {
                throw new IllegalStateException("the program in " + name + " is called, but it is NULL");
            }
            throw new IllegalStateException(name + " is called, but it does not have the address of a program, or of one which was cancelled");
        }

        /** CANCEL of a program: its address is not good any more, nor are those of its entry points. */
        static void cancelled(String program) {
            programs.values().removeIf(p -> p.equals(program) || p.startsWith(program + "#"));
        }

        /** For a new run unit in the same Java: no address was given. The limit stays, as the classes which tell it are loaded once. */
        static void startAgain() {
            copies.clear();
            programs.clear();
            blocks.clear();
            allocated = 0;
            gone.clear();
            beyond = 0;
            next = 0x1_0000L;
            given.clear();
            pieces.clear();
            numbers.clear();
        }

        /** `RecordNumber` of cobaltite-runtime: a binary item of a record of which a program takes an address. `occurs`: of each OCCURS around it, the outermost first, the bytes from one occurrence to the next and how many there are. */
        record RecordNumber(String name, String usage, long offset, int size, boolean isLittle, long[][] occurs) {
            /** Whether one of its occurrences begins `distance` bytes after the start of the record. */
            boolean isAt(long distance) {
                long rest = distance - offset;
                if (rest < 0) {
                    return false;
                }
                for (long[] o : occurs) {
                    long n = o[0] == 0 ? 0 : Math.min(rest / o[0], Math.max(o[1] - 1, 0));
                    rest -= n * o[0];
                }
                return rest == 0;
            }

            /** One of a list as `RecordNumbers` of pointers.rs writes it: name, usage, offset, size, whether it is little-endian, and the pairs of `occurs`. */
            static RecordNumber of(String text) {
                String[] t = text.split("\t", -1);
                long[][] occurs = new long[(t.length - 5) / 2][];
                for (int i = 0; i < occurs.length; i++) {
                    occurs[i] = new long[] {Long.parseLong(t[5 + 2 * i]), Long.parseLong(t[6 + 2 * i])};
                }
                return new RecordNumber(t[0], t[1], Long.parseLong(t[2]), Integer.parseInt(t[3]), t[4].equals("1"), occurs);
            }
        }

        /** `Addresses::numbers`: the binary items of the records of which programs took an address, by the address where each record starts, and by their list. They go with the storage. */
        private static final java.util.TreeMap<Long, java.util.LinkedHashMap<String, java.util.List<RecordNumber>>> numbers = new java.util.TreeMap<>(Long::compareUnsigned);

        /**
         * `Addresses::note_numbers`: a program took `address` in the record which starts at the address `record`, whose binary items are kept. `list`: the
         * program and which of its lists it is, and then a line for each item.
         */
        static long withNumbers(long address, long record, String list) {
            Long first = pieceWith(record);
            if (first != null) {
                numbers.computeIfAbsent(record, r -> new java.util.LinkedHashMap<>())
                        .computeIfAbsent(list, l -> l.lines().skip(1).map(RecordNumber::of).toList());
            }
            return address;
        }

        /** `Addresses::numbers_at`: the binary items of `size` bytes which begin at an address, of all records which were noted in its storage. */
        static java.util.List<RecordNumber> numbersAt(long address, int size) {
            java.util.List<RecordNumber> out = new ArrayList<>();
            Long first = pieceWith(address);
            if (first != null) {
                numbers.subMap(first, true, address, true).forEach((record, lists) -> lists.values().forEach(all ->
                        all.stream().filter(n -> n.size() == size && n.isAt(address - record)).forEach(out::add)));
            }
            return out;
        }

        /** Where the piece of storage begins which has this address; null without one. */
        private static Long pieceWith(long address) {
            var found = pieces.floorEntry(address);
            return found == null || Long.compareUnsigned(address - found.getKey(), found.getValue().size()) >= 0 ? null : found.getKey();
        }

        /** The addresses which `size` bytes take, with at least 16 after them which are not used. */
        private static long withGap(int size) {
            return ((long) size + 15) / 16 * 16 + 16;
        }

        /** A new address, with `size` bytes after it. Without room for it, one which does not fit in the pointers of the run. */
        static long take(int size) {
            long address = freeAddress(size);
            if (address == 0) {
                address = Math.max(beyond, limit);
                beyond = address + withGap(size);
            }
            return address;
        }

        /** The same, or 0 if there is none. */
        private static long freeAddress(int size) {
            long needed = withGap(size);
            if (limit - next >= needed) {
                long address = next;
                next += needed;
                return address;
            }
            long address = goneAddress(needed);
            if (address == 0) {
                joinGone();
                address = goneAddress(needed);
            }
            return address;
        }

        private static long goneAddress(long needed) {
            for (var i = gone.iterator(); i.hasNext();) {
                long[] r = i.next();
                if (r[1] - r[0] >= needed) {
                    long address = r[0];
                    r[0] += needed;
                    if (r[0] == r[1]) {
                        i.remove();
                    }
                    return address;
                }
            }
            return 0;
        }

        /** Puts free addresses together which are side by side, with those which were never used. */
        private static void joinGone() {
            java.util.List<long[]> all = new ArrayList<>(gone);
            all.add(new long[] {next, limit});
            all.sort((a, b) -> Long.compare(a[0], b[0]));
            next = limit;
            gone.clear();
            all.forEach(Addresses::isGone);
            gone.removeIf(r -> r[0] == r[1]);
        }

        private static void isGone(long[] r) {
            long[] last = gone.peekLast();
            if (last != null && last[1] == r[0]) {
                last[1] = r[1];
            } else {
                gone.addLast(r);
            }
        }

        /** The address of a piece of storage. That of an EXTERNAL record is all of it, however short the view of the program is. */
        static long give(Area root, int start, int size) {
            if (root.external) {
                size = root.size - start;
            }
            Key key = new Key(root, start);
            Long known = given.get(key);
            if (known != null) {
                return known;
            }
            long address = take(size);
            has(root, start, size, address);
            return address;
        }

        private static void has(Area root, int start, int size, long address) {
            given.put(new Key(root, start), address);
            pieces.put(address, new Piece(root, start, size, address));
        }

        /** The piece which an address is in, or just after the end of: null if there is none. */
        static Piece at(long address) {
            var found = pieces.floorEntry(address);
            if (found == null || Long.compareUnsigned(address - found.getKey(), found.getValue().size()) > 0) {
                return null;
            }
            return found.getValue();
        }

        /** The storage of an area is gone: its addresses are not good any more. */
        static void forget(Area root) {
            given.keySet().removeIf(k -> k.root() == root);
            for (var i = pieces.values().iterator(); i.hasNext();) {
                Piece p = i.next();
                if (p.root() != root) {
                    continue;
                }
                i.remove();
                numbers.subMap(p.first(), true, p.first() + p.size(), true).clear();
                // With pointers of 8 bytes the unused ones do not come to an end.
                if (limit != Long.MAX_VALUE && p.first() < limit) {
                    isGone(new long[] {p.first(), p.first() + withGap(p.size())});
                }
            }
        }

        /**
         * SET UP BY or DOWN BY for Micro Focus: what is outside the record which the pointer points
         * into cannot be foretold (HRLHLHPDFC03), so it has to stay in it.
         */
        static long within(long address, long by, String name) {
            long moved = address + by;
            var found = pieces.floorEntry(address);
            boolean in = found != null && Long.compareUnsigned(address - found.getKey(), found.getValue().size()) <= 0;
            if (!in || Long.compareUnsigned(moved, found.getKey()) < 0 || Long.compareUnsigned(moved - found.getKey(), found.getValue().size()) > 0) {
                throw new IllegalStateException(name + " would point outside the record which it points into");
            }
            return moved;
        }
    }

    /**
     * ADDRESS OF an item: that of the piece of storage which it is in, and how far the item is
     * from its start. The piece starts `before` bytes before the area, and has `size` bytes.
     */
    static long address(Area item, Area area, int before, int size) {
        Area root = item.rootArea();
        if (root.all == null) {
            throw error(new IllegalStateException("a record is used, but it has no address"));
        }
        int first = area.offset() - before;
        return Addresses.give(root, first, size) + (item.offset() - first);
    }

    /**
     * ADDRESS OF an item of a record which is where a pointer says: that address, and how far the
     * item is from the start of the record. Without one only GnuCOBOL gives the offset.
     */
    static long addressIn(Area item, Area record, String name, boolean hasOffsets) {
        long offset = item.offset() - record.offset();
        if (record.address() != 0) {
            return record.address() + offset;
        }
        if (offset > 0 && !hasOffsets) {
            throw new IllegalStateException("there is no address of " + name + ", as the record which it is in has none");
        }
        return offset;
    }

    /** What a figurative constant with these characters puts into so many bytes. */
    static String filled(String unit, int size) {
        return unit.repeat(size / unit.length() + 1).substring(0, size);
    }

    /** ADDRESS OF an item of a parameter which is the storage of its argument, as the interpreter gives it. */
    static long addressShared(Area item, Area parameter, String name) {
        if (parameter.pieceFirst() < 0) {
            throw new IllegalStateException("there is no address of " + name);
        }
        Area root = item.rootArea();
        return Addresses.give(root, parameter.pieceFirst(), parameter.pieceSize()) + (item.offset() - parameter.pieceFirst());
    }

    /**
     * The copy BY CONTENT for a parameter at a place of the program, which keeps its address as
     * the interpreter keeps it there: `key` tells the place.
     */
    // For the address of a parameter which is the storage of another one. These are not methods of
    // Area, whose names could be those of the items of a group.

    /** Where an area starts in the storage which it is in. */
    static int offsetOf(Area area) {
        return area.offset();
    }

    /** The area which has the storage which an area is in. */
    static Area rootOf(Area area) {
        return area.rootArea();
    }

    // -- MOVE of Micro Focus to an item which starts within what is moved -----

    /** How far after the start of an area another one starts, or 0 in other storage. */
    static int distance(Area from, Area to) {
        return from.root() == to.root() ? to.offset() - from.offset() : 0;
    }

    /** Whether an item so far after the start of `size` characters is within them, not at their start. */
    private static boolean isWithin(int distance, int size) {
        return distance > 0 && distance < size;
    }

    /** Whether two areas have some of the same storage. */
    static boolean shareBytes(Area a, Area b) {
        return a.root() == b.root() && a.offset() < b.offset() + b.size() && b.offset() < a.offset() + a.size();
    }

    /** How two operands of a statement can share storage without it being the point URR061, as in cobaltite-runtime. */
    enum Allows {
        NOTHING,
        /** The two are one place. */
        ITSELF,
        /** [IBM] A MOVE to an item which starts where the characters do, or which gets one character all over. */
        CHARACTERS,
        /** [MF] A MOVE to an item which starts within the characters, for which there is BYTE-MODE-MOVE. */
        BYTE_MODE
    }

    /**
     * What {@code question} asks about a pair of operands, or false if one of them is not there: it has no address, or a subscript or a part is
     * out of range. Such an operand shares nothing. What uses it ends the run, if the statement comes to it.
     */
    static boolean ifThere(java.util.function.BooleanSupplier question) {
        try {
            return question.getAsBoolean();
        } catch (IllegalStateException | IndexOutOfBoundsException | IllegalArgumentException | ArithmeticException e) {
            return false;
        }
    }

    /** The number which tells where such an operand is, for a question which comes later; any, if it is not there, as that question does not come then. */
    static int numberIfThere(java.util.function.IntSupplier number) {
        try {
            return number.getAsInt();
        } catch (IllegalStateException | IndexOutOfBoundsException | IllegalArgumentException | ArithmeticException e) {
            return Integer.MIN_VALUE;
        }
    }

    /** Whether two operands share a byte and that is not allowed. The second one starts so far after the first one. */
    static boolean isUndefined(Allows allows, int distance, int size, int size2) {
        return isUndefined(allows, distance, size, size2, "");
    }

    static boolean isUndefined(Allows allows, int distance, int size, int size2, String sent) {
        if (size <= 0 || size2 <= 0 || distance >= size || -distance >= size2) {
            return false;
        }
        return switch (allows) {
            case NOTHING -> true;
            case ITSELF -> distance != 0 || size != size2;
            case CHARACTERS -> distance != 0 && !(distance > 0 && size2 <= size && sent.substring(0, distance).chars().allMatch(c -> c == sent.charAt(0)));
            case BYTE_MODE -> distance <= 0;
        };
    }

    static boolean isUndefined(Allows allows, Area a, Area b) {
        return isUndefined(allows, a, b, "");
    }

    static boolean isUndefined(Allows allows, Area a, Area b, String sent) {
        return a.root() == b.root() && isUndefined(allows, b.offset() - a.offset(), a.size(), b.size(), sent);
    }

    /**
     * [IBM] How far an item starts within what was copied, if the characters go there one by one, or 0: one character fills it, as those
     * before it are all the same, or what was copied is still there ({@code now}), so that the copy changes nothing.
     */
    static int fillsFromCopy(int distance, int size, int size2, String copy, String now) {
        if (!isWithin(distance, size) || size2 <= 0) {
            return 0;
        }
        boolean fills = size2 <= size && copy.substring(0, distance).chars().allMatch(c -> c == copy.charAt(0));
        return fills || copy.equals(now) ? distance : 0;
    }

    /** A part which can go on behind its item: the interpreter copies it, and stops where the copy is too short. */
    static void copyFits(String name, int start, int length, int size) {
        if (length > size) {
            throw new IllegalStateException("not supported yet: " + name + "(" + start + ":" + length + ") is longer than the copy of " + size
                + " characters which this statement needs of it");
        }
    }

    /**
     * [MF] How far an item starts within the characters of which a copy is sent, as they go there one by one, or 0. The copy does not have
     * what is there if an earlier item really shares their storage: `now` is what they are now.
     */
    static int withinCopy(int distance, int size, int size2, String copy, String now, String name) {
        if (!isWithin(distance, size) || size2 <= 0) {
            return 0;
        }
        if (!copy.equals(now)) {
            throw new IllegalStateException("not supported: a MOVE from " + name + ", of which a copy is sent, to an item which starts within it");
        }
        return distance;
    }

    /** Without BYTE-MODE-MOVE such a MOVE ends the program. */
    static void notWithin(int distance, int size, String name) {
        if (isWithin(distance, size)) {
            throw new IllegalStateException("not supported: a MOVE from " + name + " to an item which starts within it, without BYTE-MODE-MOVE, "
                + "with which several bytes are moved at once, how many depends on the system");
        }
    }

    /** With BYTE-MODE-MOVE one to a justified item does. */
    static void notJustifiedWithin(int distance, int size, String name) {
        if (isWithin(distance, size)) {
            throw new IllegalStateException("not supported: a MOVE from " + name + " to a justified item which starts within it, "
                + "as it is not known in which order BYTE-MODE-MOVE moves its bytes");
        }
    }

    /** The items after such a one are not moved to. */
    static void notMovedOver(int distance, int size, String name) {
        if (isWithin(distance, size)) {
            throw new IllegalStateException("not supported: a MOVE from " + name + " to more items after one which starts within it, "
                + "as it is not known whether they get what it was or what it is then");
        }
    }

    /** What such an item gets with BYTE-MODE-MOVE, one character after the other: those before it again and again. */
    static String movedOver(String text, int distance) {
        if (!isWithin(distance, text.length())) {
            return text;
        }
        return text.substring(0, distance).repeat(text.length() / distance + 1).substring(0, text.length());
    }

    /** The same where an item before that one can have changed what is moved: it is then what it is now. */
    static String movedOver(String text, String now, int distance) {
        return isWithin(distance, now.length()) ? movedOver(now, distance) : text;
    }

    /** Where the piece of storage of a parameter starts, or that which the address of a record is in: -1 if there is none. */
    static int pieceFirst(Area record) {
        Addresses.Piece piece = record.address() == 0 ? null : Addresses.at(record.address());
        return piece == null ? record.pieceFirst() : piece.start();
    }

    /** The size of that piece of storage. */
    static int pieceSize(Area record) {
        Addresses.Piece piece = record.address() == 0 ? null : Addresses.at(record.address());
        return piece == null ? record.pieceSize() : piece.size();
    }

    /** The furthest end of a part, as `reference_part` of cobaltite-runtime has it: nothing overflows up to there. */
    private static final long FURTHEST_END = 1L << 61;

    /**
     * [MF] The part `(start:length)`, in characters of `width` bytes, of an item of the record `record` of LINKAGE. It can end
     * behind the item, as in HRLHLHEXAM04, but not behind the storage which the record is in: the level 01 of the argument, or
     * the piece at the address. The run ends as in the interpreter: `reference_part`, `beyond_parameter` and `beyond_address`
     * of cobaltite-runtime.
     */
    static Area behind(Area item, Area record, long start, long length, int width, String name, boolean isAtAddress) {
        record.checkAddress();
        Area.storage(record.rootArea());
        boolean isPart = start >= 1 && length >= 1 && start <= FURTHEST_END && length <= FURTHEST_END && (start - 1 + length) * width <= FURTHEST_END;
        if (!isPart) {
            throw error(new IndexOutOfBoundsException("(" + start + ":" + length + ") is not within " + item.size / width + " characters"));
        }
        long last = item.offset() - record.offset() + (start - 1 + length) * width;
        long all = record.memoryEnd() - record.offset();
        if (last > all) {
            throw error(new IllegalStateException(name + " goes up to byte " + last + (isAtAddress
                    ? ", but there are only " + all + " bytes from the address of its record on"
                    : ", but the program was called with something of " + all + " bytes")));
        }
        return item.within((int) ((start - 1) * width), (int) (length * width));
    }

    /** [MF] A figurative constant into all of a part whose length only the run knows. */
    static void fill(Area part, String unit) {
        part.set(filled(unit, part.size));
    }

    /** The parameter is the storage of another area, which is in this piece of storage. */
    static void shareWith(Area parameter, Area other, int first, int size) {
        parameter.shareWith(other, first, size);
    }

    /**
     * [MF] The same for an argument which is a part that can go beyond its item: the parameter is the storage from there on, of
     * which there can be more than the part has.
     */
    static void shareFrom(Area parameter, Area other, int first, int size) {
        int end = first >= 0 ? first + size : other.memoryEnd();
        if (other.offset() + parameter.size > end) {
            throw new IllegalStateException("not supported in Java: CALL with a part of an item after which there are only " + (end - other.offset())
                    + " bytes, for a parameter of " + parameter.size);
        }
        parameter.of = other;
        parameter.isPassed = true;
        parameter.pieceFirst = first;
        parameter.pieceSize = size;
    }

    /**
     * The same for a parameter with OCCURS UNBOUNDED, which has no size of its own: what is in the piece from there on is
     * its storage, and {@link #reachUnbounded} finds what goes beyond it.
     */
    static void shareUnbounded(Area parameter, Area other, int first, int size) {
        parameter.of = other;
        parameter.pieceFirst = first;
        parameter.pieceSize = size;
    }

    /**
     * Before a statement which uses `length` bytes from `from` on in the area of the place `name` of a record with OCCURS
     * UNBOUNDED: ends the run if they are not in the storage of the argument, or in that from the address of the record on, as
     * the interpreter does (`range_at`: `beyond_parameter`, `beyond_address`). A record without storage is found where it is used.
     */
    static boolean reachUnbounded(Area area, int from, int length, Area record, String name) {
        long last = (long) area.offset() - record.offset() + from - 1 + length;
        if (record.address() != 0) {
            Addresses.Piece piece = Addresses.at(record.address());
            long there = piece == null ? Long.MAX_VALUE : piece.size() - (record.address() - piece.first());
            if (last > there) {
                throw error(new IllegalStateException(name + " goes up to byte " + last + ", but there are only " + there + " bytes from the address of its record on"));
            }
            return true;
        }
        long there = record.pieceFirst < 0 ? Long.MAX_VALUE : (long) record.pieceFirst + record.pieceSize - record.offset();
        if (last > there) {
            throw error(new IllegalStateException(name + " goes up to byte " + last + ", but the program was called with something of " + there + " bytes"));
        }
        return true;
    }

    /** The same for all of an area. */
    static boolean reachUnbounded(Area area, Area record, String name) {
        return reachUnbounded(area, 1, area.size, record, name);
    }

    /** The first `length` bytes of a group whose length depends on a count, which can be none: its storage need not have more. */
    static Area inUse(Area group, int length) {
        group.checkAddress();
        return new Area(length, group, 0);
    }

    /** A part of the bytes in use of such a group. */
    static Area partInUse(Area group, int used, int start, int length) {
        group.checkAddress();
        checkPart(used, start, length);
        return new Area(length, group, start - 1);
    }

    /** Another text in the bytes in use of such a group, if there are any. */
    static void setInUse(Area group, int length, String text) {
        if (length != 0) {
            inUse(group, length).set(text);
        }
    }

    static Area copyAt(String key, int size, String text) {
        Area copy = Addresses.copies.computeIfAbsent(key, k -> new Area(size));
        copy.set(text);
        return copy;
    }

    /** The address of an argument, a parameter of the program, which has to have one but with the rules of GnuCOBOL. */
    static long argumentAt(long address, String name) {
        if (address == 0) {
            throw error(new IllegalStateException(name + " is used, but it has no address"));
        }
        return address;
    }

    /** The record of an argument, where a pointer says, has to have storage, but with the rules of GnuCOBOL. */
    static boolean hasStorage(Area record, String name) {
        Area root = record.rootArea();
        if (root.nowhere || root.gone) {
            throw new IllegalStateException(name + " is used, but its address is not that of any storage, or of storage which is gone");
        }
        if (root.all == null) {
            throw error(new IllegalStateException(name + " is used, but it has no address"));
        }
        if (root.inDoubt != null) {
            throw new IllegalStateException(root.inDoubt);
        }
        return true;
    }

    /** The address in the bytes of a pointer. */
    static long pointerOf(String bytes, boolean isLittle) {
        long n = 0;
        for (int i = 0; i < bytes.length(); i++) {
            n = n << 8 | bytes.charAt(isLittle ? bytes.length() - 1 - i : i) & 0xFF;
        }
        return n;
    }

    /** The bytes of a pointer with an address, if it fits into them. */
    static String pointerBytes(long address, int size, boolean isLittle, String name) {
        if (size < 8 && address >>> (8 * size) != 0) {
            throw new IllegalStateException("there are no more addresses for " + name);
        }
        char[] bytes = new char[size];
        for (int i = 0; i < size; i++) {
            bytes[isLittle ? i : size - 1 - i] = i < 8 ? (char) (address >>> (8 * i) & 0xFF) : 0;
        }
        return new String(bytes);
    }

    /** An address in a pointer of `size` bytes, if it fits there. */
    static long fitted(long address, int size, String name) {
        pointerBytes(address, size, true, name);
        return address;
    }

    /** DISPLAY of a pointer: in hexadecimal with the rules of GnuCOBOL, else its digits. */
    static String shownPointer(long address, boolean isLittle) {
        if (isLittle) {
            return String.format("0x%016x", address);
        }
        String digits = Long.toUnsignedString(address);
        return digits.length() >= 10 ? digits : "0".repeat(10 - digits.length()) + digits;
    }

    /** What a recursive program kept of a call: see saveFrame. */
    @SuppressWarnings("unchecked")
    static <T> T cast(Object o) {
        return (T) o;
    }

    /** Puts a new object into each place of an array. */
    static <T> T[] table(T[] array, Supplier<T> make) {
        for (int i = 0; i < array.length; i++) {
            array[i] = make.get();
        }
        return array;
    }

    // -- objects of Micro Focus ------------------------------------------------

    /**
     * Native OO COBOL of Micro Focus, as the interpreter has it: objects, the class object of each class, and INVOKE,
     * which finds a method by its name when the program runs. The program then calls the method itself, with its
     * arguments as for a CALL. An object reference is the number of its object from 1, and 0 for none, so that "hash"
     * gives what it gives in the interpreter.
     */
    static final class Objects {

        private Objects() {
        }

        /** The data of an object which the OBJECT or CLASS-OBJECT paragraph of one class describes. */
        abstract static class Part {
            /** The object it is of, SELF in its methods. */
            long handle;

            /** [MF] For "finalize": closes its internal files which are open, as CANCEL does. */
            void closeOwnFiles() {
            }

            /** [MF] Before a copy: what is decided at UOO134, if one of its internal files is open, which is told then. */
            boolean decideCopy() {
                return false;
            }

            /** A copy, for "copy" of the class library. */
            Part copy() {
                throw new IllegalStateException("not supported in Java: \"copy\" of this object");
            }

            /** [Of a class extension WITH DATA] The data of the class it extends, of the object. */
            void extending(Part data) {
            }
        }

        /** A class, as its translation describes it. */
        abstract static class Kind {
            /** The file which CLASS-CONTROL gives, in lower case. */
            final String name;
            /** The name in CLASS-ID, in upper case. */
            final String word;
            /** The class it inherits from: null for Base. */
            final Kind parent;

            Kind(String name, String word, Kind parent) {
                this.name = name;
                this.word = word;
                this.parent = parent;
            }

            /**
             * The file, as its characters, for messages: {@link #name} is the characters of its UTF-8, a byte each, as the
             * names of methods are, which CALL of a class extension compares (`register`).
             */
            String shown() {
                return textOfUtf8(name);
            }

            /** The data of the CLASS-OBJECT paragraph, as at first: null without one. */
            abstract Part newFactory();

            /** The data of the OBJECT paragraph, as at first: null without one. */
            abstract Part newInstance();

            /** A new invocation of its method of this name, in lower case, for this data; null if there is none. */
            abstract Object method(Part part, String name);

            /** Its PROCEDURE DIVISION, if it has one. */
            void initialize() {
            }

            /** It inherits WITH DATA: its data are also those of its parent, in one Part. */
            boolean withData() {
                return false;
            }

            /** [MF] It inherits from Dependent of the class library, not from Base (cldepn00). */
            boolean dependent() {
                return false;
            }

            /** The class which it extends, if it is a class extension. */
            Kind extended() {
                return null;
            }

            /** The class extensions of it. */
            java.util.List<Kind> extensions() {
                return List.of();
            }
        }

        /** "doesNotUnderstand" of a class, which is called without the arguments, for this message to this object. */
        static final class NotUnderstood {
            final Object method;
            final Instance object;
            final String message;

            NotUnderstood(Object method, Instance object, String message) {
                this.method = method;
                this.object = object;
                this.message = message;
            }
        }

        /** For "whatdidntIUnderstand": each "doesNotUnderstand" which Base sent and which still runs, the last first. */
        private static final java.util.ArrayDeque<NotUnderstood> RUNNING = new java.util.ArrayDeque<>();

        /** "doesNotUnderstand" which Base sent begins to run. */
        static void understanding(NotUnderstood running) {
            RUNNING.push(running);
        }

        /** It came back. */
        static void understood() {
            RUNNING.pop();
        }

        /** What is after RETURNING of INVOKE, as far as the methods of the class library ask for it. */
        static final int GIVES_NOTHING = 0;
        static final int GIVES_OBJECT = 1;
        /** An unsigned binary item of one byte without decimals, for true or false. */
        static final int GIVES_BOOLEAN = 2;
        /** A signed binary item of four bytes without decimals. */
        static final int GIVES_INTEGER = 3;
        static final int GIVES_OTHER = 4;
        /** Another binary item of four bytes without decimals, as PIC 9(9) COMP-5. */
        static final int GIVES_WHOLE = 5;
        static final int GIVES_POINTER = 6;

        private static final class Instance {
            /** Null for an object of the class library. */
            final Kind kind;
            /** Of each class of its hierarchy, its own first. */
            final Part[] parts;
            final boolean isClass;
            /** "finalize" destroyed it. */
            boolean isGone;
            /** What an object of the class library has, as `Library` of cobaltite-runtime. */
            final Object library;

            Instance(Kind kind, Part[] parts, boolean isClass) {
                this.kind = kind;
                this.parts = parts;
                this.isClass = isClass;
                this.library = null;
            }

            Instance(Object library, boolean isClass) {
                this.kind = null;
                this.parts = new Part[0];
                this.isClass = isClass;
                this.library = library;
            }

            /** The class it is of, as messages tell it: the file of one of the class library. */
            String className() {
                return library != null ? fileOf(library) : kind.shown();
            }
        }

        private static final List<Instance> all = new ArrayList<>();
        private static final java.util.Map<Kind, Long> classObjects = new java.util.HashMap<>();
        /** The classes whose PROCEDURE DIVISION was executed, or is. */
        private static final java.util.Set<Kind> initialized = new java.util.HashSet<>();
        /** [MF] The delegate of each object which "setDelegate" gave one (clbase1x). */
        private static final java.util.Map<Long, Long> delegates = new java.util.HashMap<>();
        /** The class extensions which a CALL registered (17.3). */
        private static final java.util.Set<Kind> registered = new java.util.HashSet<>();

        /** The instance methods of Base, and those of Behavior, as in the interpreter. */
        private static final List<String> OF_BASE = List.of(
                "addSpy", "addSpyCallback", "basicCopy", "becomes", "class", "className", "CompatibilityError", "connect",
                "connectTo", "containsCharacters", "containsDBCSCharacters", "copy", "copyContents", "dealloc", "deepCopy",
                "deepfinalize", "deepfinalizeWithDepth", "defineInSocket", "description", "disconnectSignal",
                "dispatchEvent", "display", "displayRecursion", "doEvent", "doIdleProcessing", "duplicatesNotOK",
                "duplicatesOK", "equal", "finalize", "getSignalHandlers", "getTraceLevel", "hash", "isBitmap", "isClass",
                "isColor", "isComp5", "isCompX", "isDBCSCharacterArray", "isDBCSEnvironment", "isDesktop", "isIcon",
                "isInputSignal", "isMenu", "isMenubar", "isMenuParent", "isMetaClass", "isOutputSignal", "isPopUp",
                "isPrinter", "isProcessItem", "isSequenced", "isSubMenu", "isTypeOf", "isWindow", "makeComponent", "malloc",
                "prepareToBeSaved", "raiseExceptionWithTextCollection", "readyForApplicationStart", "reallydeepfinalize",
                "registerBaseMessageFile", "removeDelegate", "removeSignalDependant", "removeSpy", "removeSpyCallback",
                "setDelegate", "setEvent", "setTraceLevel", "size", "sizeInBytes", "species", "translateEvent",
                "translateEventToSignal", "whatdidntIUnderstand");
        private static final List<String> RAISING = List.of("raiseException");
        /** The methods of the NilObject. */
        private static final List<String> OF_NIL = List.of(
                "asParameter", "copy", "deepCopy", "display", "equal", "finalize", "getAddress", "new", "shallowCopy",
                "storingObjects");
        private static final List<String> OF_BEHAVIOR = List.of(
                "allClasses", "allInstances", "allmethods", "baseClass", "basicnew", "description", "getFileName",
                "GetNumberOfObjects", "handlefromfilename", "handlefromfilenameAndClassName", "immediatesubclasses",
                "implements", "initializeClass", "initializeClassExtension", "isClass", "isimmediatesubclass",
                "isMetaClass", "isSubclass", "Name", "new", "newIndexedInstance", "respondsTo", "superclass");

        /** [MF] The methods of the component framework which are executed, as `SIGNALLING` of `components` in cobaltite-runtime. */
        private static final List<String> SIGNALLING = List.of(
                "makeComponent", "defineOutSignal", "defineInSocket", "declareSocket", "defineInSignal", "connect", "connectTo", "signal",
                "isOutputSignal", "isInputSignal", "duplicatesOK");
        /** Of those, the ones which are not on the page of Base. */
        private static final List<String> NOT_ON_THE_PAGE = List.of("defineOutSignal", "defineInSignal", "declareSocket", "signal");

        /** [MF] A component, as `Component` of `components` in cobaltite-runtime. */
        private static final class Component {
            final List<Named> signals = new ArrayList<>();
            /** The sockets, in order, with the signals they recognize and their methods. */
            final java.util.LinkedHashMap<Named, java.util.LinkedHashMap<Named, String>> sockets = new java.util.LinkedHashMap<>();
            /** The components and sockets which its outputs are connected to, in the order of "connect". */
            final List<Object[]> connected = new ArrayList<>();
            boolean duplicatesOk;
        }

        /**
         * A name of a signal or socket, as `Name` of `components` in cobaltite-runtime: the bytes which the program gave, a
         * character each, and its characters read in the encoding of the source (see {@link #nameFromData}), for messages.
         */
        private record Named(String own, String name) {
        }

        /**
         * The name among `names` which is `n`, or null, as `position` of `components` in cobaltite-runtime: the same bytes.
         * The same characters in other bytes (a character of Shift_JIS with two codes) are refused.
         */
        private static Named find(java.util.Collection<Named> names, Named n, String what) {
            for (Named m : names) {
                if (m.own.equals(n.own)) {
                    return m;
                }
                if (m.name.equals(n.name)) {
                    throw fail("not supported: the " + what + " " + n.name + " in X'" + hexOf(n.own) + "', which was given in X'" + hexOf(m.own)
                            + "' before: the same characters in other bytes, as the pages tell only that the names are null-terminated (21.2), not whether such two are one");
                }
            }
            return null;
        }

        private static final java.util.Map<Long, Component> components = new java.util.HashMap<>();

        /**
         * A null-terminated name "up to 32 characters long" (21.2), as `name_in` of `components` in cobaltite-runtime: read
         * in the encoding of the source, strictly.
         */
        private static Named signalName(String method, String what, Arg argument) {
            if ((argument.shape & SHAPE_OBJECT) != 0) {
                throw fail("the method " + q(method) + " takes the name of " + what + ", but " + argument.name + " is an object reference");
            }
            byte[] all = argument.bytes();
            int end = 0;
            while (end < all.length && all[end] != 0) {
                end++;
            }
            if (end == all.length) {
                throw fail("the method " + q(method) + " takes the name of " + what + " \"null-terminated (ends in x\"00\")\" (21.2), but " + argument.name + " has no x\"00\"");
            }
            if (end > 32) {
                throw fail("the name of " + what + " for " + q(method) + " in " + argument.name + " has " + end + " characters, but it is \"up to 32 characters long\" (21.2)");
            }
            if (end == 0) {
                throw fail("the name of " + what + " for " + q(method) + " in " + argument.name + " is empty");
            }
            byte[] bytes = java.util.Arrays.copyOf(all, end);
            String chars = nameFromData(bytes, "the name of " + what + " for " + q(method) + " in " + argument.name);
            return new Named(textOf(bytes), new String(chars.getBytes(java.nio.charset.StandardCharsets.ISO_8859_1), java.nio.charset.StandardCharsets.UTF_8));
        }

        private static Component component(long object, String before) {
            Component c = components.get(object);
            if (c == null) {
                throw fail(before + ", but it is not a component: \"makeComponent\" makes an object into one first (21.2.1, clbase0i, clbase0a)");
            }
            return c;
        }

        private static long componentIn(String method, Arg argument) {
            Instance x = argument.object == 0 ? null : all.get((int) argument.object - 1);
            if (x != null && !x.isGone && x.library == null) {
                return argument.object;
            }
            if (x != null && !x.isGone) {
                throw fail("not supported: " + q(method) + " with " + argument.name + ", an object of the class library, which is not made a component here");
            }
            throw fail("the method " + q(method) + " takes a component, but " + argument.name + " refers to none");
        }

        private static void count(String method, Arg[] arguments, int n) {
            if (arguments.length != n) {
                throw fail("the method " + q(method) + " has " + n + " parameters, but INVOKE has " + arguments.length);
            }
        }

        /** [MF] A message of the component framework, as `to_component` of `components` in cobaltite-runtime. */
        private static Object toComponent(long object, String method, int gives, String given, Arg[] arguments) {
            boolean answers = method.equals("isOutputSignal") || method.equals("isInputSignal");
            if (gives != GIVES_NOTHING && !answers) {
                throw fail("the method " + q(method) + " gives nothing back, but INVOKE has RETURNING");
            }
            switch (method) {
                case "makeComponent":
                    count(method, arguments, 0);
                    components.computeIfAbsent(object, k -> new Component());
                    return null;
                case "duplicatesOK":
                    count(method, arguments, 0);
                    component(object, "\"duplicatesOK\" is sent to an object").duplicatesOk = true;
                    return null;
                case "defineOutSignal": {
                    count(method, arguments, 1);
                    Named signal = signalName(method, "a signal", arguments[0]);
                    Component me = component(object, "\"defineOutSignal\" defines the signal " + signal.name() + " of an object");
                    if (find(me.signals, signal, "signal") != null) {
                        if (me.duplicatesOk) {
                            return null;
                        }
                        throw fail("not supported: the signal " + signal.name()
                                + " defined again without \"duplicatesOK\", as no page tells whether that is ignored or raises an exception, nor which (clbase0r, clbase0s)");
                    }
                    me.signals.add(signal);
                    return null;
                }
                case "defineInSocket":
                case "declareSocket": {
                    count(method, arguments, 1);
                    Named socket = signalName(method, "a socket", arguments[0]);
                    Component me = component(object, q(method) + " defines the socket " + socket.name() + " of an object");
                    if (find(me.sockets.keySet(), socket, "socket") != null) {
                        throw fail("not supported: the socket " + socket.name() + " defined again, as each one has \"a different name\" (21.2.2) and no page tells what happens otherwise");
                    }
                    me.sockets.put(socket, new java.util.LinkedHashMap<>());
                    return null;
                }
                case "defineInSignal": {
                    count(method, arguments, 3);
                    Named signal = signalName(method, "a signal", arguments[0]);
                    Named socket = signalName(method, "a socket", arguments[1]);
                    String called = charsOfUtf8(signalName(method, "a method", arguments[2]).name());
                    Component me = component(object, "\"defineInSignal\" maps the signal " + signal.name() + " of an object");
                    java.util.LinkedHashMap<Named, String> mapped = me.sockets.get(find(me.sockets.keySet(), socket, "socket"));
                    if (mapped == null) {
                        throw fail("\"defineInSignal\" maps the signal " + signal.name() + " on the socket " + socket.name()
                                + ", which the component has not defined: \"Having defined an input socket, you need to map all the signals\" (21.2.2)");
                    }
                    if (find(mapped.keySet(), signal, "signal") != null) {
                        throw fail("not supported: the signal " + signal.name() + " mapped again on the socket " + socket.name() + ", as no page tells which method it invokes then");
                    }
                    mapped.put(signal, called);
                    return null;
                }
                case "connect":
                case "connectTo": {
                    long output;
                    long input;
                    Named socket;
                    if (method.equals("connect") && arguments.length == 3) {
                        output = componentIn(method, arguments[0]);
                        input = componentIn(method, arguments[1]);
                        socket = signalName(method, "a socket", arguments[2]);
                    } else if (arguments.length == 2) {
                        output = object;
                        input = componentIn(method, arguments[0]);
                        socket = signalName(method, "a socket", arguments[1]);
                    } else if (method.equals("connect")) {
                        throw fail("the method \"connect\" takes the input component and the socket (21.2.3), or the output component too (clbase0a), but INVOKE has "
                                + arguments.length + " parameters");
                    } else {
                        throw fail("the method \"connectTo\" has 2 parameters, but INVOKE has " + arguments.length);
                    }
                    Component out = component(output, q(method) + " connects the outputs of an object");
                    Component in = component(input, q(method) + " connects to the socket " + socket.name() + " of an object");
                    Named defined = find(in.sockets.keySet(), socket, "socket");
                    if (defined == null) {
                        throw fail(q(method) + " connects to the socket " + socket.name() + ", which the input component has not defined (clbase0a, clbase0b)");
                    }
                    List<Named> already = new ArrayList<>();
                    for (Object[] c : out.connected) {
                        if ((Long) c[0] == input) {
                            already.add((Named) c[1]);
                        }
                    }
                    if (find(already, socket, "socket") != null) {
                        throw fail("not supported: a component connected again to the socket " + socket.name()
                                + " of the same component, as no page tells whether its methods are then invoked twice");
                    }
                    out.connected.add(new Object[] {input, defined});
                    return null;
                }
                case "signal": {
                    if (arguments.length < 1 || arguments.length > 2) {
                        throw fail("the method \"signal\" takes the name of the signal and, if it has one, an object (21.2.4), but INVOKE has " + arguments.length + " parameters");
                    }
                    Named signal = signalName(method, "a signal", arguments[0]);
                    boolean withData = arguments.length == 2;
                    if (withData && (arguments[1].shape & SHAPE_OBJECT) == 0) {
                        throw fail("the method \"signal\" sends \"one object handle as a parameter\" (21.2.4), but " + arguments[1].name + " is not an object reference");
                    }
                    Component me = component(object, "\"signal\" sends the signal " + signal.name() + " from an object");
                    if (find(me.signals, signal, "signal") == null) {
                        throw fail("not supported: the signal " + signal.name()
                                + ", which the component did not define with \"defineOutSignal\", as \"A component must define a name for all the signals it will generate\" (21.2.1) and no page tells what happens otherwise");
                    }
                    List<Object[]> deliveries = new ArrayList<>();
                    for (Object[] c : me.connected) {
                        long input = (Long) c[0];
                        if (all.get((int) input - 1).isGone) {
                            throw fail("not supported: the signal " + signal.name() + " to a component which \"finalize\" destroyed, as no page tells whether it is still connected");
                        }
                        java.util.LinkedHashMap<Named, String> mapped = components.get(input).sockets.get((Named) c[1]);
                        Named found = find(mapped.keySet(), signal, "signal");
                        String called = found == null ? null : mapped.get(found);
                        if (called != null) {
                            deliveries.add(new Object[] {input, called});
                        }
                    }
                    for (Object[] d : deliveries) {
                        long receiver = (Long) d[0];
                        String called = (String) d[1];
                        Instance r = all.get((int) receiver - 1);
                        List<Kind> classes = hierarchy(r.kind);
                        for (int i = classes.size() - 1; i >= 0; i--) {
                            if (initialized.add(classes.get(i))) {
                                classes.get(i).initialize();
                            }
                        }
                        Object m = methodOf(receiver, r, classes, called);
                        if (m == null) {
                            String what = r.isClass ? "the class object of" : "an object of";
                            throw fail("not supported: the signal to " + q(called) + ", which " + what + " " + r.kind.shown()
                                    + " has no method of its own for, as no page tells whether it is then sent \"doesNotUnderstand\"");
                        }
                        Entered entered = (Entered) entered(r, m);
                        int wanted = withData ? 1 : 0;
                        if (entered.parameters() != wanted) {
                            throw fail("not supported: the signal " + (withData ? "with an object" : "without an object") + " to the method " + q(called) + ", which has "
                                    + entered.parameters() + " parameters, as no page tells what it gets then (21.2.4)");
                        }
                        if (entered.given() != null) {
                            throw fail("not supported: the signal to the method " + q(called) + ", which has RETURNING, as no page tells what becomes of what it gives back");
                        }
                        Arg[] passed = withData ? new Arg[] {addressOf("a signal", "signal", arguments[1])} : new Arg[0];
                        checkAddresses(entered, passed.length, "a signal");
                        entered.enter(passed);
                    }
                    return null;
                }
                case "isOutputSignal": {
                    count(method, arguments, 1);
                    Named signal = signalName(method, "a signal", arguments[0]);
                    Component me = components.get(object);
                    return giveBoolean(method, gives, given, me != null && find(me.signals, signal, "signal") != null, "PIC 99 COMP-5");
                }
                case "isInputSignal": {
                    count(method, arguments, 2);
                    Named socket = signalName(method, "a socket", arguments[0]);
                    Named signal = signalName(method, "a signal", arguments[1]);
                    Component me = components.get(object);
                    Named at = me == null ? null : find(me.sockets.keySet(), socket, "socket");
                    boolean is = at != null && find(me.sockets.get(at).keySet(), signal, "signal") != null;
                    return giveBoolean(method, gives, given, is, "PIC 99 COMP-5");
                }
                default:
                    throw new IllegalStateException(method + " is not one of SIGNALLING");
            }
        }

        /** As `ANSWERING_FALSE` of the class library in cobaltite-runtime. */
        private static final List<String> ANSWERING_FALSE = List.of(
                "isBitmap", "isColor", "isComp5", "isCompX", "isDBCSCharacterArray", "isDesktop", "isIcon", "isMenu",
                "isMenubar", "isMenuParent", "isPopUp", "isPrinter", "isProcessItem", "isSequenced", "isSubMenu", "isWindow",
                "containsCharacters", "containsDBCSCharacters");

        /** Why a method of Base or Behavior is not executed, as `not_executed` of the class library in cobaltite-runtime. */
        private static String notExecuted(String method, String of) {
            String why;
            switch (method) {
                case "className":
                    why = ", for a class object, as Base gives the name of the class of the receiver (the source of Base in Personal COBOL for Windows 1.1), which for a class object no page tells";
                    break;
                case "addSpy":
                case "addSpyCallback":
                case "removeSpy":
                case "removeSpyCallback":
                    why = ", as the page does not tell what a spy gets when the component sends a signal (clbase01, clbase02, clbase1s, clbase1t)";
                    break;
                case "getSignalHandlers":
                    why = ", as the page does not tell which objects the handlers are which it gives back (clbase0v)";
                    break;
                case "disconnectSignal":
                    why = ", as the page does not tell whether it disconnects every socket of the component which recognizes the signal (clbase0k)";
                    break;
                case "removeSignalDependant":
                    why = ", as the page does not tell what the signal dependency list is (clbase1v)";
                    break;
                case "duplicatesNotOK":
                    why = ", as the page does not tell which exception it raises (clbase0r)";
                    break;
                case "translateEventToSignal":
                case "dispatchEvent":
                case "doEvent":
                case "setEvent":
                case "translateEvent":
                    why = ", as the events are those of the classes of the GUI class library (P2CEVENT.CPY, clbase0l, clbase0o, clbase1y, clbase23, clbase24), which are not executed";
                    break;
                case "copyContents":
                    why = ", as the page does not tell when it fails, only that it \"May return false if the objects are of different sizes\" (clbase0e)";
                    break;
                case "deepCopy":
                case "deepfinalize":
                case "deepfinalizeWithDepth":
                case "reallydeepfinalize":
                    why = ", as the page tells of \"the elements in it\" and not what it does with an object of a class written in COBOL and the objects which it refers to (clbase0g, clbase0h, clbase0q, clbase1q)";
                    break;
                case "getTraceLevel":
                case "setTraceLevel":
                    why = ", as the page does not tell what the trace of the run-time system writes, nor where (clbase0w, clbase1z)";
                    break;
                case "registerBaseMessageFile":
                    why = ", as the message file handler which it gives back is of a class which is not executed (clbase1u)";
                    break;
                case "allClasses":
                case "allInstances":
                case "allmethods":
                case "immediatesubclasses":
                    why = ", as the page does not tell in which order the collection has them (clbeha01, clbeha02, clbeha03, clbeha0g)";
                    break;
                case "getFileName":
                    why = ", as the page does not tell of which class the object is which it gives back (clbeha08)";
                    break;
                case "GetNumberOfObjects":
                    why = ", as the page does not tell which objects count, such as those which the class library makes for itself and the class objects (clbeha09)";
                    break;
                case "handlefromfilename":
                case "handlefromfilenameAndClassName":
                    why = ", as the page does not tell what it gives for a file which no class of the run has, nor whether it loads one (clbeha0a, clbeha0h)";
                    break;
                case "newIndexedInstance":
                    why = ", as the page does not tell how a class written in COBOL reaches the indexed part of its instances (clbeha0k)";
                    break;
                default:
                    why = "";
            }
            return "not supported: the method " + q(method) + " of " + of + " of the class library" + why;
        }

        private static RuntimeException fail(String text) {
            return new IllegalStateException(text);
        }

        /** The bits of `SHAPE_*` of the class library in cobaltite-runtime, which tell what a data item is. */
        static final int SHAPE_OBJECT = 1;
        static final int SHAPE_POINTER = 2;
        static final int SHAPE_BINARY = 4;
        static final int SHAPE_SIGNED = 8;
        static final int SHAPE_WHOLE = 16;
        static final int SHAPE_LITTLE = 32;
        static final int SHAPE_TEXT = 64;

        /**
         * An argument of INVOKE, for the methods of the class library: the object which an object reference refers to,
         * or the storage of another item, with its name and the bits of {@code SHAPE_*}.
         */
        static final class Arg {
            final long object;
            final Area area;
            final String name;
            final int shape;
            /** Where an object reference is, which a Callback stores, or null: reads and changes it. */
            final java.util.function.LongSupplier getter;
            final java.util.function.LongConsumer setter;
            /** {@link #BY_REFERENCE}, {@link #BY_CONTENT} or {@link #BY_VALUE}. */
            final int passing;

            Arg(long object, String name) {
                this(object, null, null, name, BY_REFERENCE);
            }

            Arg(Area area, String name, int shape) {
                this(area, name, shape, BY_REFERENCE);
            }

            /** An object reference, with where it is. */
            Arg(long object, java.util.function.LongSupplier getter, java.util.function.LongConsumer setter, String name, int passing) {
                this.object = object;
                this.area = null;
                this.name = name;
                this.shape = SHAPE_OBJECT;
                this.getter = getter;
                this.setter = setter;
                this.passing = passing;
            }

            /** Storage of the class library for an object reference. */
            Arg(java.util.function.LongSupplier getter, java.util.function.LongConsumer setter, String name, int passing) {
                this(getter.getAsLong(), getter, setter, name, passing);
            }

            Arg(Area area, String name, int shape, int passing) {
                this.object = 0;
                this.area = area;
                this.name = name;
                this.shape = shape;
                this.getter = null;
                this.setter = null;
                this.passing = passing;
            }

            /** The object which the object reference refers to now. */
            long current() {
                return getter != null ? getter.getAsLong() : object;
            }

            /** A method which the class library called changed the object reference. */
            void setObject(long o) {
                if (setter != null) {
                    setter.accept(o);
                } else if (o != object) {
                    throw fail("not supported in Java: a method which the class library calls changes " + name + ", which is not an item");
                }
            }

            /** The characters of the item, for a parameter of a method which the class library calls, which has {@code size}. */
            String textFor(int size, String parameter) {
                if (area == null) {
                    throw fail("not supported in Java: " + name + ", which is not an item, for " + parameter + " of a method which the class library calls");
                }
                if (area.size < size) {
                    throw fail(name + " is shorter than " + parameter + ", which a method which the class library calls gets");
                }
                return area.text().substring(0, size);
            }

            /** What the method left in the parameter. */
            void setText(String text) {
                area.put(1, text.length(), text);
            }

            boolean isObject() {
                return (shape & SHAPE_OBJECT) != 0;
            }

            /** The bytes of the item. */
            byte[] bytes() {
                if (area == null) {
                    throw fail("not supported in Java: " + name + ", which is not an item, for a method of the class library");
                }
                return bytesOf(area.text());
            }

            @Override
            public String toString() {
                return name;
            }
        }

        private static byte[] bytesOf(String text) {
            byte[] out = new byte[text.length()];
            for (int i = 0; i < out.length; i++) {
                out[i] = (byte) text.charAt(i);
            }
            return out;
        }

        private static String textOf(byte[] bytes) {
            char[] out = new char[bytes.length];
            for (int i = 0; i < out.length; i++) {
                out[i] = (char) (bytes[i] & 0xFF);
            }
            return new String(out);
        }

        /** [MF] A CharacterArray or a ByteArray of the class library, as `Library::Characters` of cobaltite-runtime. */
        private static final class Characters {
            byte[] bytes;
            final boolean isBytes;
            /** "new" or "withLength" made it, whose "contents are undefined", as `Library::Undefined` of cobaltite-runtime. */
            boolean undefined;

            Characters(byte[] bytes, boolean isBytes) {
                this.bytes = bytes;
                this.isBytes = isBytes;
            }

            String name() {
                return isBytes ? "ByteArray" : "CharacterArray";
            }
        }

        /** The files of CharacterArray and ByteArray (clchar00, clbyar00). */
        static final String CHARACTER_ARRAY = "chararry";
        static final String BYTE_ARRAY = "bytearry";

        private static long madeLibrary(Object library, boolean isClass) {
            all.add(new Instance(library, isClass));
            return all.size();
        }

        private static long newCharacters(byte[] bytes, boolean isBytes) {
            return madeLibrary(new Characters(bytes, isBytes), false);
        }

        private static RuntimeException raised(String text) {
            if (ownSystemHandler) {
                return fail("not supported: " + text + ", so it raises an exception, which goes to the system exception handler which the program set, with a number of the class library which no page gives");
            }
            return fail(text + ", so it raises an exception, which ends the run as no exception handler is registered");
        }

        /** [MF] The number in an argument in PIC S9(9) COMP-5 or PIC 9(9) COMP-5, or null, as `word_in` of cobaltite-runtime. */
        private static Long wordIn(Arg argument) {
            if ((argument.shape & SHAPE_LITTLE) == 0) {
                return null;
            }
            byte[] b = argument.bytes();
            if (b.length != 4) {
                return null;
            }
            long n = (b[0] & 0xFFL) | (b[1] & 0xFFL) << 8 | (b[2] & 0xFFL) << 16 | (b[3] & 0xFFL) << 24;
            return (argument.shape & SHAPE_SIGNED) != 0 ? (long) (int) n : n;
        }

        private static int sizeIn(String method, Arg argument) {
            Long size = wordIn(argument);
            if (size == null) {
                throw fail("the method " + q(method) + " takes a size in PIC S9(9) COMP-5, but " + argument.name + " is not described so");
            }
            if (size < 0) {
                throw fail("the method " + q(method) + " takes a size, but " + argument.name + " is " + size);
            }
            return (int) (long) size;
        }

        private static long indexIn(String method, Arg argument) {
            Long index = wordIn(argument);
            if (index == null) {
                throw fail("the method " + q(method) + " takes an index in PIC S9(9) COMP-5, but " + argument.name + " is not described so");
            }
            return index;
        }

        /** [MF] Characters at the start of the item after RETURNING, as `give_bytes` of cobaltite-runtime. */
        private static Object giveBytes(String method, int gives, String given, Area givenArea, byte[] bytes) {
            if (gives == GIVES_NOTHING) {
                throw fail("the method " + q(method) + " gives back the characters, but INVOKE has no RETURNING");
            }
            if (givenArea == null) {
                throw fail("not supported in Java: " + given + ", which is not an item, after RETURNING of a method of the class library");
            }
            if (givenArea.size < bytes.length) {
                throw fail(q(method) + " puts " + bytes.length + " characters into " + given + ", which has " + givenArea.size
                        + ", so it would write over what is after it");
            }
            givenArea.put(1, bytes.length, textOf(bytes));
            return null;
        }

        /** [MF] The characters of the CharacterArray or ByteArray which an argument refers to, as `string_of` of cobaltite-runtime. */
        private static byte[] stringOf(String method, boolean isBytes, Arg argument) {
            String a = isBytes ? "a ByteArray" : "a CharacterArray";
            if (!argument.isObject()) {
                throw fail("the method " + q(method) + " takes " + a + ", but " + argument.name + " is not an object reference");
            }
            Instance o = argument.object == 0 ? null : all.get((int) argument.object - 1);
            if (o != null && !o.isGone && o.library instanceof Characters c && c.isBytes == isBytes && c.undefined) {
                throw fail("not supported: " + q(method) + " with " + argument.name + ", " + a
                        + " whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)");
            }
            if (o != null && !o.isGone && o.library instanceof Characters c && c.isBytes == isBytes) {
                return c.bytes.clone();
            }
            throw fail("not supported: " + q(method) + " with " + argument.name + ", which does not refer to " + a);
        }

        /** [MF] "equal" of Filename, as `same_characters` of cobaltite-runtime. */
        private static boolean sameCharacters(String method, byte[] x, byte[] y) {
            byte[] shorter = x.length <= y.length ? x : y;
            byte[] longer = x.length <= y.length ? y : x;
            boolean spacesAfter = shorter.length != longer.length && java.util.Arrays.equals(shorter, 0, shorter.length, longer, 0, shorter.length);
            for (int i = shorter.length; spacesAfter && i < longer.length; i++) {
                spacesAfter = longer[i] == ' ';
            }
            if (!spacesAfter) {
                return java.util.Arrays.equals(x, y);
            }
            throw fail("not supported: " + q(method) + " of Filenames of " + x.length + " and " + y.length
                    + " characters which differ only by spaces at the end, as the class library reference does not tell whether they are equal");
        }

        /** [MF] Characters folded to lower or upper case, as `folded` of cobaltite-runtime. */
        private static byte[] folded(byte[] text, boolean upper, String method, String which) {
            byte[] out = text.clone();
            for (int i = 0; i < out.length; i++) {
                int b = out[i] & 0xFF;
                if (b > 0x7F) {
                    throw fail("not supported: " + q(method) + " of " + which + " with the byte x\"" + String.format("%02X", b)
                            + "\", which is not of ASCII, as the class library reference does not tell how it is folded");
                }
                if (upper && b >= 'a' && b <= 'z') {
                    out[i] = (byte) (b - 32);
                } else if (!upper && b >= 'A' && b <= 'Z') {
                    out[i] = (byte) (b + 32);
                }
            }
            return out;
        }

        /** [MF] As `internal_filename` of cobaltite-runtime. */
        private static byte[] internalFilename(byte[] text, String which) {
            int n = text.length;
            boolean first = n > 0 && (text[0] == '"' || text[0] == '\'');
            boolean last = n > 0 && (text[n - 1] == '"' || text[n - 1] == '\'');
            if (n >= 2 && first && text[0] == text[n - 1]) {
                return java.util.Arrays.copyOfRange(text, 1, n - 1);
            }
            if (first || last) {
                throw fail("not supported: \"asInternalFilename\" of " + which
                        + " which has a quote at one end only, or different ones at its ends, as the class library reference does not tell what it does then");
            }
            return text.clone();
        }

        /** [MF] As `digits_value` of cobaltite-runtime. */
        private static int digitsValue(byte[] text, String which) {
            boolean digits = text.length > 0 && text.length <= 9;
            for (byte b : text) {
                digits &= b >= '0' && b <= '9';
            }
            if (!digits) {
                throw fail("not supported: \"asCOMP5\" of " + which
                        + " which is not only digits of a number up to 999999999, as the class library reference does not tell what it does then");
            }
            return Integer.parseInt(textOf(text));
        }

        /** [MF] As `index_of` of cobaltite-runtime: from 1, or 0. */
        private static int indexOf(byte[] text, byte[] search, int start) {
            for (int i = start - 1; i + search.length <= text.length; i++) {
                if (java.util.Arrays.equals(text, i, i + search.length, search, 0, search.length)) {
                    return i + 1;
                }
            }
            return 0;
        }

        private static Arg one(String method, Arg[] arguments) {
            if (arguments.length != 1) {
                throw fail("the method " + q(method) + " has one parameter");
            }
            return arguments[0];
        }

        /** [MF] The files of the classes of the class library which are executed here besides CharacterArray and ByteArray. */
        static final String DICTIONARY = "dictinry";
        static final String ASSOCIATION = "associtn";
        static final String BAG = "bag";
        static final String IDENTITY_DICTIONARY = "idictnry";
        static final String VALUE_SET = "valueset";
        static final String IDENTITY_SET = "iset";
        static final String COMP5 = "comp5";
        static final String COMPX = "compx";
        static final String SCOMP5 = "scomp5";
        static final String PICX = "picx";
        static final String PICX32 = "picx32";
        static final String PICX_TO_OBJECT = "picxtoob";
        static final String ARRAY = "array";
        static final String ORDERED = "ordrdcll";
        static final String SYSTEM_DICTIONARY = "systemd";
        static final String SYMBOL_TABLE = "symbtab";
        static final String COMP5_ASSOCIATION = "compasoc";

        /** [MF] The SystemDictionary (clsyst00) or a SymbolTable (clsymb00), as `Library::Names` of cobaltite-runtime: each key and its object or 0. */
        private static final class Names {
            final List<byte[]> keys = new ArrayList<>();
            final List<Long> values = new ArrayList<>();
            final boolean system;

            Names(boolean system) {
                this.system = system;
            }
        }

        /** [MF] An intrinsic class of the library (18.1), as `Intrinsic` of cobaltite-runtime. */
        private enum Intrinsic {
            PIC_X("cobolpicx", PICX), COMP_5("COBOLComp5", COMP5), COMP_X("cobolcompx", COMPX), S_COMP_5("SignedCobolComp5", SCOMP5);

            final String className;
            final String file;

            Intrinsic(String className, String file) {
                this.className = className;
                this.file = file;
            }

            /** COBOLComp5 and its subclass SignedCobolComp5, as `is_comp5` of cobaltite-runtime. */
            boolean isComp5() {
                return this == COMP_5 || this == S_COMP_5;
            }
        }

        /** [MF] An intrinsic class for data of a length, as `Template` of cobaltite-runtime. */
        private record Template(Intrinsic intrinsic, int size) {
        }

        /** [MF] The class object of a class of the library, by its file. */
        private record LibraryClass(String file) {
        }

        /** [MF] The class object of an intrinsic class or of a clone of one, a template. */
        private record IntrinsicClass(Template template) {
        }

        /** [MF] A clone of Association, with templates for the key and data part, or null for an object (7.3). */
        private record AssociationClone(Template key, Template data) {
        }

        /**
         * [MF] An instance of Association or of a clone of it, which "stores key/data pairs" (classn00): the templates of the parts, null
         * for an object, and the key and the data, an object or 0, or the data of a template.
         */
        private static final class Pair {
            final Template keys;
            final Template data;
            long key;
            long datum;

            Pair(Template keys, Template data, long key, long datum) {
                this.keys = keys;
                this.data = data;
                this.key = key;
                this.datum = datum;
            }
        }

        /** [MF] The data of an element of a collection "ofValues" (7.2). */
        private record Value(Template template, byte[] bytes) {
        }

        /** [MF] A key of a Dictionary, and its data or 0. */
        private static final class Entry {
            final long key;
            long data;

            Entry(long key, long data) {
                this.key = key;
                this.data = data;
            }
        }

        /** [MF] A Dictionary or IdentityDictionary "ofValues", as `Library::Dictionary` of cobaltite-runtime. */
        private static final class Dictionary {
            final List<Entry> entries = new ArrayList<>();
            final boolean identity;
            final Template keys;
            final Template data;
            /** [MF] Of a Dictionary "ofAssociations" the instances of Association which it holds, else null (cldict0r). */
            final List<Long> pairs;
            /** [MF] Its table, as `hashing` of cobaltite-runtime. */
            Table table;

            Dictionary(boolean identity, Template keys, Template data, boolean ofAssociations, Table table) {
                this.identity = identity;
                this.keys = keys;
                this.data = data;
                this.pairs = ofAssociations ? new ArrayList<>() : null;
                this.table = table;
            }
        }

        /**
         * [MF] A Bag, as `Library::Bag` of cobaltite-runtime: its elements once each, the number of times that each was added, and the table of the
         * Dictionary of the elements and their counts in which bag.cbl keeps them.
         */
        private static final class Bag {
            final List<Long> keys = new ArrayList<>();
            final List<Integer> counts = new ArrayList<>();
            final Template values;
            final Table table;

            Bag(Template values, long capacity) {
                this.values = values;
                this.table = new Table(capacity);
            }

            /** Each element as many times as it holds it, as "do" passes them. */
            List<Long> elements() {
                List<Long> all = new ArrayList<>();
                for (int i = 0; i < keys.size(); i++) {
                    for (int n = 0; n < counts.get(i); n++) {
                        all.add(keys.get(i));
                    }
                }
                return all;
            }

            /** "Return a copy of this bag" (clbagg04), whose elements "are not copied" (clcoll0d). */
            Bag copy() {
                Bag made = new Bag(values, table.capacity);
                made.keys.addAll(keys);
                made.counts.addAll(counts);
                made.table.slots = table.slots == null ? null : new java.util.TreeMap<>(table.slots);
                return made;
            }
        }

        /** [MF] An Array, with an element at each index, or 0 where "atPut" did not store one. */
        private static final class ArrayOf {
            final List<Long> elements;
            final Template values;

            ArrayOf(List<Long> elements, Template values) {
                this.elements = elements;
                this.values = values;
            }
        }

        /** [MF] An OrderedCollection, with its elements in order and the capacity it was made with. */
        private static final class Ordered {
            final List<Long> elements;
            final int capacity;
            final Template values;
            /** For a SortedCollection how it sorts, else null. */
            final Sorted sorted;

            Ordered(List<Long> elements, int capacity, Template values) {
                this(elements, capacity, values, null);
            }

            Ordered(List<Long> elements, int capacity, Template values, Sorted sorted) {
                this.elements = elements;
                this.capacity = capacity;
                this.values = values;
                this.sorted = sorted;
            }
        }

        /** [MF] A ValueSet or IdentitySet, with the table of its places as valueset.cbl keeps them, as `Library::Set` of cobaltite-runtime. */
        private static final class ValueSet {
            final List<Long> elements;
            final Table table;
            final boolean identity;
            final Template values;

            ValueSet(List<Long> elements, Table table, boolean identity, Template values) {
                this.elements = elements;
                this.table = table;
                this.identity = identity;
                this.values = values;
            }

            /** An empty one of this many places. */
            ValueSet(long capacity, boolean identity, Template values) {
                this(new ArrayList<>(), new Table(capacity), identity, values);
            }

            ValueSet copy() {
                return new ValueSet(new ArrayList<>(elements), table.copy(), identity, values);
            }
        }

        /**
         * A name of a method or entry point in quotes, for a message: `Cobol.Objects` has it as the characters of its
         * UTF-8, a byte each (see {@link Cobol#charsOfUtf8}), the message shows its characters, as the interpreter's
         * does ("does not understand", the message of a Callback).
         */
        private static String q(String name) {
            return "\"" + textOfUtf8(name) + "\"";
        }

        /** The characters of a name of `Cobol.Objects`, read strictly: anything else is a defect of the runtime, not shown garbled. */
        static String textOfUtf8(String name) {
            byte[] bytes = new byte[name.length()];
            for (int i = 0; i < bytes.length; i++) {
                char c = name.charAt(i);
                if (c > 0xFF) {
                    throw new IllegalStateException("a name of Cobol.Objects is the characters of its UTF-8, a byte each, but " + name + " has U+"
                            + String.format("%04X", (int) c));
                }
                bytes[i] = (byte) c;
            }
            try {
                return java.nio.charset.StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                        .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(bytes)).toString();
            } catch (java.nio.charset.CharacterCodingException e) {
                throw new IllegalStateException("a name of Cobol.Objects is the characters of its UTF-8, a byte each, but " + name + " is no UTF-8", e);
            }
        }

        /** The file of the class of an object of the class library, as `Library::class` of cobaltite-runtime. */
        private static String fileOf(Object library) {
            if (library instanceof Characters c) {
                return c.isBytes ? BYTE_ARRAY : CHARACTER_ARRAY;
            }
            if (library instanceof FilenameOf) {
                return FILENAME;
            }
            if (library instanceof EventOf) {
                return EVENT;
            }
            if (library instanceof LibraryClass c) {
                return c.file();
            }
            if (library instanceof IntrinsicClass c) {
                return c.template().intrinsic().file;
            }
            if (library instanceof Value v) {
                return v.template().intrinsic().file;
            }
            if (library instanceof AssociationClone || library instanceof Pair) {
                return ASSOCIATION;
            }
            if (library instanceof Dictionary d) {
                return d.identity ? IDENTITY_DICTIONARY : DICTIONARY;
            }
            if (library instanceof Names n) {
                return n.system ? SYSTEM_DICTIONARY : SYMBOL_TABLE;
            }
            if (library instanceof ValueSet s) {
                return s.identity ? IDENTITY_SET : VALUE_SET;
            }
            if (library instanceof Bag) {
                return BAG;
            }
            if (library instanceof ArrayOf) {
                return ARRAY;
            }
            if (library instanceof CallbackOf c) {
                return c.receiver != 0 ? CALLBACK : ENTRY_CALLBACK;
            }
            return ((Ordered) library).sorted != null ? SORTED : ORDERED;
        }

        /** What the class object of a class of the class library is, by its file (18.2.1). */
        private static Object libraryClassOf(String file) {
            switch (file) {
                case PICX:
                    return new IntrinsicClass(new Template(Intrinsic.PIC_X, 1));
                case COMP5:
                    return new IntrinsicClass(new Template(Intrinsic.COMP_5, 4));
                case COMPX:
                    return new IntrinsicClass(new Template(Intrinsic.COMP_X, 4));
                case SCOMP5:
                    return new IntrinsicClass(new Template(Intrinsic.S_COMP_5, 4));
                case PICX32:
                    return new IntrinsicClass(new Template(Intrinsic.PIC_X, 32));
                case PICX_TO_OBJECT:
                    return new AssociationClone(new Template(Intrinsic.PIC_X, 32), null);
                case COMP5_ASSOCIATION:
                    // (clcmpa00, compasoc.cbl of Personal COBOL 1.1)
                    return new AssociationClone(new Template(Intrinsic.COMP_5, 4), null);
                case SYSTEM_DICTIONARY:
                    return new Names(true);
                default:
                    return new LibraryClass(file);
            }
        }

        /** [MF] The class object of a class of the class library, made when it is first needed, as `class_object` of cobaltite-runtime. */
        static long libraryClass(String file) {
            Object library = libraryClassOf(file);
            for (int o = 0; o < all.size(); o++) {
                Instance i = all.get(o);
                boolean isIt = i.library instanceof LibraryClass c && library instanceof LibraryClass d && c.equals(d)
                        || i.library instanceof IntrinsicClass s && library instanceof IntrinsicClass t && s.equals(t) && i.isClass
                        || i.library instanceof AssociationClone a && library instanceof AssociationClone b && a.equals(b) && i.isClass
                        || i.library instanceof Names n && n.system && library instanceof Names;
                if (isIt) {
                    return o + 1;
                }
            }
            return madeLibrary(library, true);
        }

        private static Object libraryOf(long object) {
            return object == 0 ? null : all.get((int) object - 1).library;
        }

        /** An element which a method made to look for in a collection, and which is the last object made, is no longer needed. */
        private static void forget(long element) {
            if (element == all.size() && all.get((int) element - 1).library instanceof Value) {
                all.remove(all.size() - 1);
            }
        }

        /** The class of an object which has a method of this name of its own, written in COBOL, or null. */
        private static String ownMethod(long object, String name) {
            Instance i = all.get((int) object - 1);
            if (i.kind == null) {
                return null;
            }
            return methodOf(object, i, hierarchy(i.kind), name) != null ? i.kind.shown() : null;
        }

        /** INVOKE of a class of the class library, by its file. */
        static Object sendToLibrary(String file, String method, int gives, String given, Area givenArea, Arg... arguments) {
            return toLibraryClass(file, trimmed(method), gives, given, givenArea, arguments);
        }
        /** [MF] INVOKE ... AS: a message to intrinsic data, the first argument, as an instance of the class, the second (opfwin). */
        static Object sendToData(String method, int gives, String given, Area givenArea, Arg... arguments) {
            return toData(trimmed(method), gives, given, givenArea, arguments);
        }

        /**
         * [MF] "You can send a message to COBOL intrinsic data by using INVOKE...AS", which "uses the data item as an instance of the
         * cloned class" (opfwin), as `to_data` and `to_intrinsic_data` of cobaltite-runtime.
         */
        private static Object toData(String name, int gives, String given, Area givenArea, Arg[] all) {
            Arg item = all[0];
            Arg of = all[1];
            Arg[] arguments = java.util.Arrays.copyOfRange(all, 2, all.length);
            Template t = of.object != 0 && libraryOf(of.object) instanceof IntrinsicClass c ? c.template() : null;
            if (t == null) {
                throw fail("INVOKE ... AS takes an intrinsic class or a clone of one, but " + of.name + " is not one");
            }
            byte[] bytes = item.bytes();
            if (bytes.length != t.size()) {
                throw fail("not supported: INVOKE " + item.name + " AS a class of data of " + t.size() + " bytes, as " + item.name + " has " + bytes.length
                        + " and the manual does not tell which bytes the instance has then");
            }
            return toIntrinsicData(t, bytes, item, null, name, gives, given, givenArea, arguments);
        }

        /** [MF] The number which data of COBOLComp5 or cobolcompx hold, without a sign, as `number_in` of cobaltite-runtime. */
        private static java.math.BigInteger numberIn(Intrinsic intrinsic, byte[] bytes) {
            boolean little = intrinsic.isComp5() && isLittle;
            byte[] ordered = new byte[bytes.length + 1];
            for (int i = 0; i < bytes.length; i++) {
                ordered[i + 1] = bytes[little ? bytes.length - 1 - i : i];
            }
            return new java.math.BigInteger(ordered);
        }

        /** [MF] The number which data of SignedCobolComp5 hold, with a sign, as `signed_in` of cobaltite-runtime. */
        private static java.math.BigInteger signedIn(byte[] bytes) {
            byte[] ordered = new byte[bytes.length];
            for (int i = 0; i < bytes.length; i++) {
                ordered[i] = bytes[isLittle ? bytes.length - 1 - i : i];
            }
            return new java.math.BigInteger(ordered);
        }

        /**
         * [MF] Whether intrinsic data compare as the comparison k asks (less, greater, equal, less or equal, greater or equal), as
         * `holds` in `to_intrinsic_data` of cobaltite-runtime.
         */
        private static boolean holds(String m, Template t, byte[] bytes, byte[] o, int k) {
            boolean isSigned = t.intrinsic() == Intrinsic.S_COMP_5;
            int r = t.intrinsic() == Intrinsic.PIC_X ? Integer.signum(compareCharacters(bytes, o))
                    : isSigned ? signedIn(bytes).compareTo(signedIn(o)) : numberIn(t.intrinsic(), bytes).compareTo(numberIn(t.intrinsic(), o));
            boolean asksEqual = k == 2 || (k == 3 && r >= 0) || (k == 4 && r <= 0);
            if (isSigned && asksEqual && o.length != bytes.length && (signedIn(bytes).signum() < 0 || signedIn(o).signum() < 0)) {
                throw fail("not supported: " + q(m) + " of SignedCobolComp5 data of " + bytes.length + " bytes with " + o.length
                        + " bytes where one is negative, as the class compares for \"less than\" with a sign (clscm506) and for \"equal\" by the method of COBOLComp5, without one (clscm5zz, comp5.cbl)");
            }
            return switch (k) {
                case 0 -> r < 0;
                case 1 -> r > 0;
                case 2 -> r == 0;
                case 3 -> r <= 0;
                default -> r >= 0;
            };
        }

        /** [MF] The digits of a number "with no leading zeroes", as `digits` in `to_intrinsic_data` of cobaltite-runtime. */
        private static byte[] digitsIn(String m, Template t, byte[] bytes) {
            if (t.intrinsic() == Intrinsic.S_COMP_5 && signedIn(bytes).signum() < 0) {
                throw fail("not supported: " + q(m) + " of negative SignedCobolComp5 data, as the pages tell \"no leading zeroes\" (clscm501, clscm502) but not how the sign shows");
            }
            return digitsOf(numberIn(t.intrinsic(), bytes));
        }

        /** [MF] How cobolpicx compares its data, as COBOL does, with spaces after the shorter, as `compare_characters` of cobaltite-runtime. */
        private static int compareCharacters(byte[] a, byte[] b) {
            for (int i = 0; i < Math.max(a.length, b.length); i++) {
                int x = i < a.length ? a[i] & 0xFF : ' ';
                int y = i < b.length ? b[i] & 0xFF : ' ';
                if (x != y) {
                    return Integer.compare(x, y);
                }
            }
            return 0;
        }

        /** [MF] The digits of a number "with no leading zeroes", by a PIC 9(18), as `digits_of` of cobaltite-runtime. */
        private static byte[] digitsOf(java.math.BigInteger number) {
            String digits = String.format("%018d", number.mod(java.math.BigInteger.TEN.pow(18)));
            int first = 0;
            while (first < 17 && digits.charAt(first) == '0') {
                first++;
            }
            return digits.substring(first).getBytes(java.nio.charset.StandardCharsets.US_ASCII);
        }

        /** [MF] The hash of intrinsic data, or null where it has more than nine digits on the way, as `hash_of` of cobaltite-runtime. */
        private static Integer hashOf(Template t, byte[] bytes) {
            long most = 999_999_999L;
            if (t.intrinsic() != Intrinsic.PIC_X) {
                java.math.BigInteger n = numberIn(t.intrinsic(), bytes);
                return n.compareTo(java.math.BigInteger.valueOf(most)) <= 0 ? n.intValue() : null;
            }
            int end = bytes.length;
            while (end > 0 && bytes[end - 1] == ' ') {
                end--;
            }
            long value = 0;
            for (int i = end - 1; i >= 0; i--) {
                value = value * 47 + (bytes[i] & 0xFF);
                if (value > most) {
                    return null;
                }
            }
            return (int) value;
        }

        /** [MF] Sets the data of an instance of an intrinsic class, in an item or in an object, as `put_held` of cobaltite-runtime. */
        private static void putHeld(Arg item, Instance self, byte[] bytes) {
            if (self != null) {
                byte[] held = ((Value) self.library).bytes();
                System.arraycopy(bytes, 0, held, 0, held.length);
            } else {
                item.area.put(1, bytes.length, textOf(bytes));
            }
        }

        /** [MF] The bytes of a number of COBOLComp5 or cobolcompx of a size, as `number_bytes` of cobaltite-runtime. */
        private static byte[] numberBytes(Intrinsic intrinsic, java.math.BigInteger number, int size) {
            boolean little = intrinsic.isComp5() && isLittle;
            byte[] bytes = new byte[size];
            for (int i = 0; i < size; i++) {
                byte b = number.shiftRight(8 * i).byteValue();
                bytes[little ? i : size - 1 - i] = b;
            }
            return bytes;
        }

        /** [MF] The instance of an intrinsic class which an argument refers to, as `instance_in` of cobaltite-runtime. */
        private static Value instanceIn(String m, Arg argument) {
            if (argument.area == null && argument.object != 0) {
                Instance i = all.get((int) argument.object - 1);
                if (!i.isGone && i.library instanceof Value v) {
                    return v;
                }
            }
            throw fail("not supported: " + q(m) + " with " + argument.name + ", which does not refer to an instance of an intrinsic class, as only the size and the value of one are known to it");
        }

        /** [MF] Characters which a method gives back: with INVOKE ... AS as data, else as a new instance of the template (clpicx0b). */
        private static Object giveHeld(String m, int gives, String given, Area givenArea, Instance self, byte[] bytes, Template t) {
            if (self == null) {
                return giveBytes(m, gives, given, givenArea, bytes);
            }
            return giveObject(m, gives, given, madeLibrary(new Value(t, bytes), false));
        }

        /** [MF] A message to intrinsic data as an instance of an intrinsic class, as `to_intrinsic_data` of cobaltite-runtime. */
        private static Object toIntrinsicData(Template t, byte[] bytes, Arg item, Instance self, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            String c = t.intrinsic().className;
            boolean isPicX = t.intrinsic() == Intrinsic.PIC_X;
            String truth = t.intrinsic().isComp5() ? "PIC 99 COMP-5" : "PIC 99 COMP-X";
            String[] compared = {"lessThanbyLengthValue", "greaterThanbyLengthValue", "equalbyLengthValue", "lessThanOrEqualByLengthValue", "greaterThanOrEqualByLengthValue"};
            if (name.equalsIgnoreCase("size") || name.equalsIgnoreCase("sizeInBytes")) {
                noArguments(name, arguments);
                return giveInteger(name, gives, given, t.size());
            }
            for (int k = 0; k < compared.length; k++) {
                if (name.equalsIgnoreCase(compared[k])) {
                    byte[] o = otherData(compared[k], c, isPicX, arguments);
                    picxBranch(isPicX, compared[k], "StringLengthInBytes", o);
                    boolean value = holds(compared[k], t, bytes, o, k);
                    return giveBoolean(compared[k], gives, given, value, truth);
                }
            }
            String[] byObject = {"lessThan", "greaterThan", "equal", "lessThanOrEqual", "greaterThanOrEqual"};
            for (int k = 0; k < byObject.length; k++) {
                if (name.equalsIgnoreCase(byObject[k])) {
                    byte[] o = instanceIn(byObject[k], one(byObject[k], arguments)).bytes();
                    fits(byObject[k], c, isPicX, o.length);
                    picxBranch(isPicX, byObject[k], "StringLengthInBytes", o);
                    boolean value = holds(byObject[k], t, bytes, o, k);
                    return giveBoolean(byObject[k], gives, given, value, "PIC 99 COMP-5");
                }
            }
            if (name.equalsIgnoreCase("equalsIgnoreCase") && isPicX) {
                byte[] o = instanceIn("equalsIgnoreCase", one("equalsIgnoreCase", arguments)).bytes();
                boolean same = o.length == bytes.length
                        && java.util.Arrays.equals(folded(bytes, true, "equalsIgnoreCase", c), folded(o, true, "equalsIgnoreCase", c));
                return giveBoolean("equalsIgnoreCase", gives, given, same, "PIC 99 COMP-X");
            }
            if (name.equalsIgnoreCase("compareTo") && isPicX) {
                byte[] o = instanceIn("compareTo", one("compareTo", arguments)).bytes();
                return giveInteger("compareTo", gives, given, Integer.signum(compareCharacters(bytes, o)));
            }
            if (name.equalsIgnoreCase("indexOfString") && isPicX) {
                if (arguments.length != 2) {
                    throw fail("the method \"indexOfString\" has two parameters");
                }
                long start = indexIn("indexOfString", arguments[1]);
                if (start < 1 || start > bytes.length) {
                    throw raised(arguments[1].name + " is " + start + ", which is outside the bounds of the " + c + " data, 1 to " + bytes.length + ", for \"indexOfString\"");
                }
                byte[] o = instanceIn("indexOfString", arguments[0]).bytes();
                long found = 0;
                for (int i = (int) start; bytes.length + 1 >= i + o.length; i++) {
                    if (java.util.Arrays.equals(bytes, i - 1, i - 1 + o.length, o, 0, o.length)) {
                        found = i;
                        break;
                    }
                }
                return giveWord("indexOfString", gives, given, found);
            }
            if (name.equalsIgnoreCase("concat") && isPicX) {
                byte[] o = instanceIn("concat", one("concat", arguments)).bytes();
                byte[] made = java.util.Arrays.copyOf(bytes, bytes.length + o.length);
                System.arraycopy(o, 0, made, bytes.length, o.length);
                if (self != null) {
                    picxBranch(true, "concat", "isDBCSStringLengthValue", made);
                }
                return giveHeld("concat", gives, given, givenArea, self, made, new Template(Intrinsic.PIC_X, made.length));
            }
            if (name.equalsIgnoreCase("asSeparateLines") && isPicX) {
                noArguments("asSeparateLines", arguments);
                picxBranch(true, "asSeparateLines", "isDBCSStringLengthValue", bytes);
                List<Long> elements = new ArrayList<>();
                int from = 0;
                for (int i = 0; i <= bytes.length; i++) {
                    if (i == bytes.length || bytes[i] == '\n') {
                        if (i > from) {
                            byte[] line = java.util.Arrays.copyOfRange(bytes, from, i);
                            elements.add(madeLibrary(new Value(new Template(Intrinsic.PIC_X, line.length), line), false));
                        }
                        from = i + 1;
                    }
                }
                return giveObject("asSeparateLines", gives, given, madeLibrary(new Ordered(elements, 5, null), false));
            }
            boolean toComp5 = name.equalsIgnoreCase("asCOMP5");
            if ((toComp5 || name.equalsIgnoreCase("asCompX")) && !isPicX) {
                noArguments(name, arguments);
                Intrinsic to = toComp5 ? (t.intrinsic() == Intrinsic.S_COMP_5 ? Intrinsic.S_COMP_5 : Intrinsic.COMP_5) : Intrinsic.COMP_X;
                if (t.intrinsic() == Intrinsic.S_COMP_5 && to == Intrinsic.COMP_X && signedIn(bytes).signum() < 0) {
                    throw fail("not supported: \"asCompX\" of negative SignedCobolComp5 data, as cobolcompx holds numbers without a sign, and no page tells what \"the same value\" (clcmp503) is then");
                }
                long made;
                if (self != null && to == t.intrinsic()) {
                    made = all.indexOf(self) + 1;
                } else {
                    byte[] value = numberBytes(to, numberIn(t.intrinsic(), bytes), t.size());
                    made = madeLibrary(new Value(new Template(to, t.size()), value), false);
                }
                return giveObject(name, gives, given, made);
            }
            if (name.equalsIgnoreCase("asPicX") && !isPicX) {
                noArguments("asPicX", arguments);
                byte[] digits = digitsIn("asPicX", t, bytes);
                libraryBranch("\"asPicX\" of " + c, "\"setValue\" of picx.cbl", "isDBCSStringLengthValue", digits);
                return giveObject("asPicX", gives, given, madeLibrary(new Value(new Template(Intrinsic.PIC_X, digits.length), digits), false));
            }
            if (name.equalsIgnoreCase("equalsIgnoreCasebyLengthValue") && isPicX) {
                byte[] o = otherData("equalsIgnoreCasebyLengthValue", c, true, arguments);
                picxBranch(true, "equalsIgnoreCasebyLengthValue", "isDBCSStringLengthValue", o);
                boolean same = o.length == bytes.length
                        && java.util.Arrays.equals(folded(bytes, true, "equalsIgnoreCasebyLengthValue", c), folded(o, true, "equalsIgnoreCasebyLengthValue", c));
                return giveBoolean("equalsIgnoreCasebyLengthValue", gives, given, same, truth);
            }
            if ((name.equalsIgnoreCase("isComp5") && t.intrinsic().isComp5()) || (name.equalsIgnoreCase("isCompX") && t.intrinsic() == Intrinsic.COMP_X)) {
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, true, "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("isComp5") || name.equalsIgnoreCase("isCompX") || name.equalsIgnoreCase("isComponent")) {
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, false, "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("isIndexed") || (name.equalsIgnoreCase("containsCharacters") && isPicX)) {
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, true, "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("getValue")) {
                noArguments("getValue", arguments);
                if (t.size() != 4) {
                    throw fail("not supported: \"getValue\" of data of " + t.size()
                            + " bytes, as its page gives back PIC 9(9) COMP-5, four bytes, and the source of 1996 the bytes of the data");
                }
                return giveBytes("getValue", gives, given, givenArea, bytes);
            }
            if (name.equalsIgnoreCase("setValue")) {
                if (arguments.length != 1) {
                    throw fail("the method \"setValue\" has one parameter");
                }
                givesNothing("setValue", gives, given);
                byte[] from = arguments[0].bytes();
                if (from.length < t.size()) {
                    throw fail("\"setValue\" reads " + t.size() + " bytes, the size of the intrinsic, but " + arguments[0].name + " has " + from.length
                            + ", so it would read past its end");
                }
                picxBranch(isPicX, "setValue", "isDBCSStringLengthValue", java.util.Arrays.copyOf(from, t.size()));
                putHeld(item, self, java.util.Arrays.copyOf(from, t.size()));
                return null;
            }
            if (name.equalsIgnoreCase("hash")) {
                noArguments("hash", arguments);
                Integer value = hashOf(t, bytes);
                if (value == null) {
                    throw fail("not supported: \"hash\" of " + c + " data whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then");
                }
                return giveInteger("hash", gives, given, value);
            }
            if (name.equalsIgnoreCase("display") && isPicX) {
                noArguments("display", arguments);
                givesNothing("display", gives, given);
                System.out.print(textOf(bytes));
                return null;
            }
            if ((name.equalsIgnoreCase("at") || name.equalsIgnoreCase("atPut")) && isPicX) {
                boolean isAt = name.equalsIgnoreCase("at");
                String m = isAt ? "at" : "atPut";
                if (arguments.length != (isAt ? 1 : 2)) {
                    throw fail("the method " + q(m) + " has " + (isAt ? "one parameter" : "two parameters"));
                }
                long i = indexIn(m, arguments[0]);
                if (i < 1 || i > bytes.length) {
                    throw raised(arguments[0].name + " is " + i + ", which is outside the bounds of the " + c + " data, 1 to " + bytes.length + ", for " + q(m));
                }
                if (isAt) {
                    if (givenArea != null && givenArea.size != 1) {
                        throw fail("not supported: \"at\" into " + given + ", which has " + givenArea.size + " bytes, as the method gives back PIC X");
                    }
                    return giveBytes("at", gives, given, givenArea, new byte[] {bytes[(int) i - 1]});
                }
                givesNothing("atPut", gives, given);
                byte[] character = arguments[1].bytes();
                if (character.length != 1) {
                    throw fail("the method \"atPut\" takes a character in PIC X, but " + arguments[1].name + " has " + character.length + " bytes");
                }
                picxBranch(isPicX, "atPut", "charLengthInBytes", character);
                byte[] changed = bytes.clone();
                changed[(int) i - 1] = character[0];
                putHeld(item, self, changed);
                return null;
            }
            boolean isUpper = name.equalsIgnoreCase("asUppercase");
            if ((isUpper || name.equalsIgnoreCase("asLowercase") || name.equalsIgnoreCase("asPicX") || name.equalsIgnoreCase("trimBlanks")) && isPicX) {
                noArguments(name, arguments);
                byte[] made;
                Template of = t;
                if (name.equalsIgnoreCase("asPicX")) {
                    made = bytes.clone();
                } else if (name.equalsIgnoreCase("trimBlanks")) {
                    int first = 0;
                    while (first < bytes.length && bytes[first] == ' ') {
                        first++;
                    }
                    if (first == bytes.length) {
                        throw fail("not supported: \"trimBlanks\" of " + c + " data of spaces only, of which the source of the class library would take a part of no length");
                    }
                    int last = bytes.length - 1;
                    while (bytes[last] == ' ') {
                        last--;
                    }
                    int size = last - first + 1;
                    made = new byte[self == null ? bytes.length : size];
                    java.util.Arrays.fill(made, (byte) ' ');
                    System.arraycopy(bytes, first, made, 0, size);
                    of = new Template(Intrinsic.PIC_X, size);
                } else {
                    made = folded(bytes, isUpper, name, c);
                }
                if (self != null && !name.equalsIgnoreCase("asPicX")) {
                    picxBranch(true, name, "isDBCSStringLengthValue", made);
                }
                return giveHeld(name, gives, given, givenArea, self, made, of);
            }
            if (name.equalsIgnoreCase("asCharacterArray") || (name.equalsIgnoreCase("description") && !isPicX)) {
                noArguments(name, arguments);
                byte[] characters = isPicX ? bytes.clone() : digitsIn(name, t, bytes);
                charactersBranch(name, c, characters);
                return giveObject(name, gives, given, newCharacters(characters, false));
            }
            if (name.equalsIgnoreCase("description")) {
                // That of a CharacterArray of its characters (clpicx0e, picx.cbl): between quotation marks (chararry.cbl).
                noArguments(name, arguments);
                charactersBranch(name, c, bytes);
                return giveObject(name, gives, given, newCharacters(quoted(bytes), false));
            }
            if (name.equalsIgnoreCase("getAddress")) {
                throw fail("not supported: \"getAddress\" of " + c
                        + " (clintr05), as the page does not tell how long the address stays good, nor whether with INVOKE ... AS it is that of the item, and the source of 1996 does not have the method");
            }
            if (self != null) {
                if (name.equalsIgnoreCase("finalize")) {
                    noArguments(name, arguments);
                    destroy(self);
                    return giveObject(name, gives, given, 0);
                }
                if (name.equalsIgnoreCase("isClass")) {
                    noArguments(name, arguments);
                    return giveBoolean(name, gives, given, false, "PIC 99 COMP-5");
                }
                throw fail("not supported: the method " + q(name) + " of an instance of " + c + " of the class library");
            }
            throw fail("not supported: the method " + q(name) + " of intrinsic data, which INVOKE ... AS sends a message to, of " + c);
        }

        /** [MF] The data which the "...byLengthValue" methods compare with, as in `to_intrinsic_data` of cobaltite-runtime. */
        private static byte[] otherData(String m, String c, boolean isPicX, Arg[] arguments) {
            if (arguments.length != 2) {
                throw fail("the method " + q(m) + " has two parameters");
            }
            int n = sizeIn(m, arguments[0]);
            byte[] given = arguments[1].bytes();
            if (given.length < n) {
                throw fail(q(m) + " reads " + n + " bytes of " + arguments[1].name + ", which has " + given.length + ", so it would read past its end");
            }
            fits(m, c, isPicX, n);
            return java.util.Arrays.copyOf(given, n);
        }

        /** [MF] The length of the data which a comparison of intrinsic data compares with, as in `to_intrinsic_data` of cobaltite-runtime. */
        private static void fits(String m, String c, boolean isPicX, int n) {
            if (n == 0 || (!isPicX && n > 8)) {
                throw fail("not supported: " + q(m) + " of " + c + " with the length " + n + ", as the data it compares with has 1 to " + (isPicX ? "any number of" : "8") + " bytes");
            }
        }

        /**
         * [MF] "withAll" of Bag, ValueSet, IdentitySet, Array, OrderedCollection and SortedCollection (clcoll14, clarrd03), and
         * "withAllandSortMethod" of SortedCollection (clsrtd0e), as `with_all` of cobaltite-runtime: "ofValues" with the template and the
         * size of aCollection, then "addAll" (collectn.cbl), "atPut" in the order of "do" (arrayed.cbl), "setSortMethod" first (srtdclln.cbl).
         */
        private static Object withAll(String file, String name, int gives, String given, Arg[] arguments) {
            String which = switch (file) {
                case ARRAY -> "Array";
                case ORDERED -> "OrderedCollection";
                case SORTED -> "SortedCollection";
                case BAG -> "Bag";
                case VALUE_SET -> "ValueSet";
                default -> "IdentitySet";
            };
            String a = (which.equals("Array") || which.equals("OrderedCollection") || which.equals("IdentitySet") ? "an " : "a ") + which;
            boolean sorting = name.equalsIgnoreCase("withAllandSortMethod");
            if (arguments.length != (sorting ? 3 : 1)) {
                throw fail(sorting ? "the method \"withAllandSortMethod\" has three parameters" : "the method \"withAll\" has one parameter");
            }
            Arg c = arguments[0];
            long o = objectOf(name, c);
            Object l = o == 0 ? null : libraryOf(o);
            Template values;
            int size;
            if (l instanceof Bag b) {
                values = b.values;
                size = b.elements().size();
            } else if (l instanceof ValueSet s) {
                values = s.values;
                size = s.elements.size();
            } else if (l instanceof Ordered d) {
                values = d.values;
                size = d.elements.size();
            } else if (l instanceof ArrayOf r) {
                values = r.values;
                size = r.elements.size();
            } else {
                throw fail("not supported: " + q(name) + " of " + which + " with " + c.name + ", which is not a Bag, ValueSet, IdentitySet, Array, OrderedCollection or"
                        + " SortedCollection, as the class library reference does not tell what the template and the size of another object are");
            }
            Object library;
            switch (file) {
                case ARRAY, ORDERED -> {
                    List<Long> all = sequenceIn(name, a, c, values);
                    if (all == null) {
                        throw fail("not supported: " + q(name) + " of " + which + " with " + c.name
                                + ", which is not an Array, OrderedCollection or SortedCollection, as no page tells in which order it gives its elements");
                    }
                    library = file.equals(ARRAY) ? new ArrayOf(all, values) : new Ordered(all, size, values);
                }
                case BAG -> {
                    // "withAll" of collectn.cbl: of the size of the collection, then "addAll" ("add" of bag.cbl).
                    library = bagOf(name, values, size, membersForSet(name, a, c, values).members());
                }
                case VALUE_SET, IDENTITY_SET -> {
                    boolean identity = file.equals(IDENTITY_SET);
                    if (identity && values != null) {
                        throw fail("not supported: an IdentitySet \"ofValues\", whose elements have no object references to compare,"
                                + " as the class library reference does not tell how it compares them");
                    }
                    library = setOf(name, identity, values, size, membersForSet(name, a, c, values).members());
                }
                default -> {
                    Sorted sorted = new Sorted();
                    if (sorting) {
                        if (values != null) {
                            throw fail("not supported: \"withAllandSortMethod\" of a collection \"ofValues\", as the sort method gets object references (opfwcl, rhclex05)"
                                    + " and no page tells what it gets for intrinsic data");
                        }
                        String of = "the method \"withAllandSortMethod\"";
                        sorted.receiver = receiverOf(of, arguments[1]);
                        sorted.method = messageOf("a SortedCollection", of, arguments[2], of);
                    }
                    List<Long> members = membersForSet(name, a, c, values).members();
                    Ordered d = new Ordered(new ArrayList<>(), size, values, sorted);
                    long made = madeLibrary(d, false);
                    Long back = giveObject(name, gives, given, made);
                    sortInto(all.get((int) made - 1), d, new ArrayList<>(members), null);
                    return back;
                }
            }
            return giveObject(name, gives, given, madeLibrary(library, false));
        }

        /** [MF] A message to a class of the class library, by its name or its class object. */
        private static Object toLibraryClass(String file, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            dependentsCopied(0, name, arguments);
            boolean isCollection = List.of(ARRAY, ORDERED, SORTED, BAG, VALUE_SET, IDENTITY_SET).contains(file);
            if (isCollection && (name.equalsIgnoreCase("withAll") || (file.equals(SORTED) && name.equalsIgnoreCase("withAllandSortMethod")))) {
                return withAll(file, name, gives, given, arguments);
            }
            switch (file) {
                case CHARACTER_ARRAY:
                    return toTexts(false, name, gives, given, arguments);
                case BYTE_ARRAY:
                    return toTexts(true, name, gives, given, arguments);
                case DICTIONARY:
                case IDENTITY_DICTIONARY:
                    return toDictionaries(file.equals(IDENTITY_DICTIONARY), name, gives, given, arguments);
                case SYSTEM_DICTIONARY: {
                    long system = libraryClass(SYSTEM_DICTIONARY);
                    return toNames(all.get((int) system - 1), (Names) libraryOf(system), name, gives, given, arguments);
                }
                case SYMBOL_TABLE:
                    return toSymbolTables(name, gives, given, arguments);
                case VALUE_SET:
                case IDENTITY_SET:
                    return toSets(file.equals(IDENTITY_SET), name, gives, given, arguments);
                case BAG:
                    return toBags(name, gives, given, arguments);
                case ARRAY:
                case ORDERED:
                case SORTED:
                    return toSequences(file, name, gives, given, arguments);
                case CALLBACK:
                case ENTRY_CALLBACK:
                    return toCallbacks(file.equals(CALLBACK), name, gives, given, arguments);
                case EXCEPTION_MANAGER:
                    return toExceptionManager(name, gives, given, arguments);
                case FILENAME:
                    return toFilenames(name, gives, given, arguments);
                case EVENT:
                    return toEvents(name, gives, given, arguments);
                case ASSOCIATION:
                    return toAssociations(null, name, gives, given, arguments);
                case PICX_TO_OBJECT:
                case COMP5_ASSOCIATION:
                    return toAssociations((AssociationClone) libraryClassOf(file), name, gives, given, arguments);
                case PICX:
                case PICX32:
                case COMP5:
                case COMPX:
                case SCOMP5:
                    return toIntrinsicClass(((IntrinsicClass) libraryClassOf(file)).template(), name, gives, given, arguments);
                default:
                    throw fail("not supported in Java yet: the class " + file + " of the class library");
            }
        }

        /** [MF] A message to an object of the class library. */
        private static Object toLibrary(Instance object, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            Object library = object.library;
            // [MF] The methods of Dependent, as `to_library` of cobaltite-runtime leaves them.
            long id = all.indexOf(object) + 1;
            String method = dependentMethod(name);
            if (method != null && isDependent(library)) {
                return ofDependent(id, method, gives, given, givenArea, arguments);
            }
            dependentsCopied(id, name, arguments);
            if (library instanceof Characters c && c.undefined) {
                return toUndefined(object, c, name, gives, given, givenArea, arguments);
            }
            if (finalizing.contains(library)) {
                throw fail("not supported: " + q(name) + " of a collection while it sends \"finalize\" to the elements which \"removeFirstandFinalize\" or"
                        + " \"removeLastandFinalize\" removes, as here it removed them all at first, but dynarray.cbl of Personal COBOL 1.1 removes each after"
                        + " its \"finalize\"");
            }
            if (library instanceof Ordered o && (name.equalsIgnoreCase("removeFirstandFinalize") || name.equalsIgnoreCase("removeLastandFinalize"))) {
                return removeAndFinalize(o, name, gives, given, arguments);
            }
            if (library instanceof Characters c) {
                return toCharacters(object, c, name, gives, given, givenArea, arguments);
            }
            if (library instanceof FilenameOf f) {
                return toFilename(object, f, name, gives, given, givenArea, arguments);
            }
            if (library instanceof EventOf e) {
                return toEvent(object, e, name, gives, given, arguments);
            }
            if (library instanceof LibraryClass c) {
                return toLibraryClass(c.file(), name, gives, given, givenArea, arguments);
            }
            if (library instanceof IntrinsicClass t) {
                return toIntrinsicClass(t.template(), name, gives, given, arguments);
            }
            if (library instanceof AssociationClone a) {
                return toAssociations(a, name, gives, given, arguments);
            }
            if (library instanceof Pair p) {
                return toAssociation(p, name, gives, given, givenArea, arguments);
            }
            if (iteratedElements(library) != null) {
                for (String m : ITERATORS) {
                    if (m.equalsIgnoreCase(name)) {
                        return iterate(library, name, gives, given, givenArea, arguments);
                    }
                }
                if (name.equalsIgnoreCase("quitIteration")) {
                    return quitIteration(library, gives, given, arguments);
                }
                for (String m : isWholeCollection(library) ? WHOLES : List.<String>of()) {
                    if (m.equalsIgnoreCase(name)) {
                        return whole(object, library, m, gives, given, arguments);
                    }
                }
            }
            if (library instanceof Dictionary d && d.pairs != null) {
                return toAssociationDictionary(object, d, name, gives, given, givenArea, arguments);
            }
            if (library instanceof Dictionary d) {
                return toDictionary(object, d, name, gives, given, givenArea, arguments);
            }
            if (library instanceof Names n) {
                return toNames(object, n, name, gives, given, arguments);
            }
            if (library instanceof ValueSet s) {
                return toSet(object, s, name, gives, given, givenArea, arguments);
            }
            if (library instanceof Bag b) {
                return toBag(object, b, name, gives, given, arguments);
            }
            if (library instanceof ArrayOf a) {
                return toArray(object, a, name, gives, given, givenArea, arguments);
            }
            if (library instanceof Ordered o && o.sorted != null) {
                return toSorted(object, o, name, gives, given, givenArea, arguments);
            }
            if (library instanceof Ordered o) {
                return toOrdered(object, o, name, gives, given, givenArea, arguments);
            }
            if (library instanceof CallbackOf c) {
                return toCallback(object, c, name, gives, given, givenArea, arguments);
            }
            // An instance of an intrinsic class: the elements of collections of values are given back as data.
            Value v = (Value) library;
            return toIntrinsicData(v.template(), v.bytes().clone(), null, object, name, gives, given, givenArea, arguments);
        }

        /** [MF] The names of the iterator methods, as `ITERATORS` of cobaltite-runtime. */
        private static final List<String> ITERATORS = List.of("do", "doWithOutCopy", "reverseDo", "withDo", "keysAndDatado", "findFirst", "findLast",
                "select", "reject", "collect", "detect", "removeAllSuchThat", "keysdo", "associationsDo", "associationsDoWithOutCopy");

        /** [MF] The iterator methods which dictinry.cbl of Personal COBOL 1.1 has of its own, as `OF_DICTIONARY` of cobaltite-runtime. */
        private static final List<String> OF_DICTIONARY = List.of("do", "doWithOutCopy", "keysdo", "keysAndDatado", "associationsDo", "associationsDoWithOutCopy",
                "select", "reject");

        /** [MF] An iteration over a collection whose Callback's method runs: "quitIteration" of the collection marks it. */
        private static final class Iterating {
            final Object collection;
            boolean quit;

            Iterating(Object collection) {
                this.collection = collection;
            }
        }

        /** The iterations whose Callbacks' methods run, the last last. */
        private static final List<Iterating> iterating = new ArrayList<>();

        /** [MF] The elements of an Array, OrderedCollection, SortedCollection, Bag, ValueSet or IdentitySet, 0 where an Array has none, or null. */
        private static List<Long> iteratedElements(Object library) {
            if (library instanceof ArrayOf a) {
                return a.elements;
            }
            if (library instanceof Ordered o) {
                return o.elements;
            }
            if (library instanceof Bag b) {
                return b.elements();
            }
            if (library instanceof ValueSet s) {
                return s.elements;
            }
            // Of a Dictionary "ofValues" its keys, of one "ofAssociations" the associations.
            if (library instanceof Dictionary d) {
                if (d.pairs != null) {
                    return d.pairs;
                }
                List<Long> keys = new ArrayList<>();
                for (Entry e : d.entries) {
                    keys.add(e.key);
                }
                return keys;
            }
            return null;
        }

        /** [MF] The key and data of each entry of a Dictionary, as `entries_of` of cobaltite-runtime. */
        private static List<long[]> dictionaryEntries(Dictionary d) {
            List<long[]> entries = new ArrayList<>();
            if (d.pairs != null) {
                for (long p : d.pairs) {
                    Pair pair = (Pair) libraryOf(p);
                    entries.add(new long[] {pair.key, pair.datum});
                }
            } else {
                for (Entry e : d.entries) {
                    entries.add(new long[] {e.key, e.data});
                }
            }
            return entries;
        }

        /** [MF] An argument for a part of an entry of a Dictionary: an object reference, or the data of a template. */
        private static Arg partArg(long part, String which) {
            if (part != 0 && libraryOf(part) instanceof Value v) {
                return new Arg(new Area(v.template().size(), textOf(v.bytes())), "an entry of " + which, 0, BY_REFERENCE);
            }
            return new Arg(() -> part, x -> { }, "an entry of " + which, BY_REFERENCE);
        }

        /** [MF] A copy of the data of a template, as "add" of a Dictionary moves them, or the object itself. */
        private static long copiedPart(long part) {
            if (part != 0 && libraryOf(part) instanceof Value v) {
                return madeLibrary(new Value(v.template(), v.bytes().clone()), false);
            }
            return part;
        }

        private static Template iteratedValues(Object library) {
            if (library instanceof Dictionary) {
                return null;
            }
            if (library instanceof ArrayOf a) {
                return a.values;
            }
            if (library instanceof Ordered o) {
                return o.values;
            }
            if (library instanceof Bag b) {
                return b.values;
            }
            return ((ValueSet) library).values;
        }

        private static String iteratedWhich(Object library) {
            if (library instanceof ArrayOf) {
                return "an Array";
            }
            if (library instanceof Ordered o) {
                return o.sorted != null ? "a SortedCollection" : "an OrderedCollection";
            }
            if (library instanceof Bag) {
                return "a Bag";
            }
            if (library instanceof Dictionary d) {
                return d.identity ? "an IdentityDictionary" : "a Dictionary";
            }
            return ((ValueSet) library).identity ? "an IdentitySet" : "a ValueSet";
        }

        /** [MF] "quitIteration" (clcoll0v), as `quits_iteration` of cobaltite-runtime and the interpreter's `quit_iteration`. */
        private static Object quitIteration(Object library, int gives, String given, Arg[] arguments) {
            if (arguments.length != 0) {
                throw fail("the method \"quitIteration\" has no parameters, but INVOKE has USING");
            }
            givesNothing("quitIteration", gives, given);
            if (!iterating.isEmpty()) {
                Iterating last = iterating.get(iterating.size() - 1);
                if (last.collection != library) {
                    throw fail("not supported: \"quitIteration\" of a collection while the lowest level of iteration is over another one, as its page tells"
                            + " of \"the lowest level of iteration over this collection\" (clcoll0v), but collectn.cbl of Personal COBOL 1.1 quits the lowest"
                            + " level of any");
                }
                last.quit = true;
            }
            return null;
        }

        /**
         * [MF] The iterator methods of the collections, as `iteration` and `Iteration` of cobaltite-runtime: each element goes to the method of
         * a Callback, which the class library calls here as it is.
         */
        private static Object iterate(Object library, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            String method = null;
            for (String m : ITERATORS) {
                if (m.equalsIgnoreCase(name)) {
                    method = m;
                }
            }
            List<Long> elements = new ArrayList<>(iteratedElements(library));
            Template values = iteratedValues(library);
            String which = iteratedWhich(library);
            boolean isSequenced = library instanceof ArrayOf || library instanceof Ordered;
            boolean hasIt = switch (method) {
                case "reverseDo" -> isSequenced || library instanceof ValueSet;
                case "withDo", "keysAndDatado", "findFirst", "findLast" -> isSequenced;
                case "removeAllSuchThat" -> library instanceof Ordered;
                case "keysdo", "associationsDo", "associationsDoWithOutCopy" -> false;
                default -> true;
            };
            boolean isDictionary = library instanceof Dictionary;
            if (isDictionary && !OF_DICTIONARY.contains(method)) {
                // A Dictionary is a ValueSet (cldict00), whose iterators would pass an entry as the dictionary stores it.
                throw fail("not supported: the method " + q(method) + " of " + which + ", which inherits it from ValueSet (cldict00), as dictinry.cbl of"
                        + " Personal COBOL 1.1 does not have it and that of ValueSet would pass an entry as the dictionary stores it, which no page tells of");
            }
            if (!hasIt && !isDictionary) {
                throw fail("not supported: the method " + q(method) + " of " + which
                        + ", which its class does not have: of the iterator methods it has those of Collection (clcoll00) and of its own class");
            }
            boolean isWith = method.equals("withDo");
            if (isWith ? arguments.length != 2 : arguments.length != 1) {
                throw fail(isWith ? "the method \"withDo\" has two parameters, the collection and the Callback (clseqn12)" : "the method " + q(method) + " has one parameter, the Callback");
            }
            Arg messageArg = arguments[isWith ? 1 : 0];
            boolean isDo = method.equals("do") || method.equals("doWithOutCopy") || method.equals("reverseDo") || method.equals("keysdo")
                    || method.equals("associationsDo") || method.equals("associationsDoWithOutCopy");
            boolean givesNone = isDo || isWith || method.equals("keysAndDatado") || method.equals("removeAllSuchThat");
            boolean isNew = method.equals("select") || method.equals("reject") || method.equals("collect");
            boolean isFind = method.equals("findFirst") || method.equals("findLast");
            if (givesNone && gives != GIVES_NOTHING) {
                throw fail("the method " + q(method) + " gives nothing back, but INVOKE has " + given + " after RETURNING");
            }
            if (!givesNone && gives == GIVES_NOTHING) {
                String what = isNew ? "the new collection" : isFind ? "the index in PIC S9(9) COMP-5" : "the element";
                throw fail("the method " + q(method) + " gives back " + what + ", but INVOKE has no RETURNING");
            }
            if (isNew && gives != GIVES_OBJECT) {
                throw fail("the method " + q(method) + " gives back a new collection, but " + given + " is not an object reference");
            }
            if (isFind && gives != GIVES_INTEGER) {
                throw fail("the method " + q(method) + " gives back PIC S9(9) COMP-5 (clseqn0e, clseqn0f), but " + given + " is not described so");
            }
            if (!messageArg.isObject()) {
                throw fail("the method " + q(method) + " takes a Callback, but " + messageArg.name + " is not an object reference");
            }
            long callback = messageArg.object;
            if (callback == 0) {
                throw fail("the method " + q(method) + " takes a Callback, but " + messageArg.name + " is null");
            }
            if (all.get((int) callback - 1).isGone) {
                throw fail(messageArg.name + " refers to a Callback which \"finalize\" destroyed");
            }
            if (!(libraryOf(callback) instanceof CallbackOf c)) {
                throw fail("not supported: " + q(method) + " with " + messageArg.name
                        + ", which is not a Callback, as its pages tell only of \"a Callback pointing to a method\" (clcoll0k, opfwcl)");
            }
            if (c.receiver == 0) {
                throw fail("not supported: an entryCallback for " + q(method)
                        + ", as its pages tell of \"a Callback pointing to a method\" (clcoll0k, opfwcl), which an entryCallback is not");
            }
            if (library instanceof Ordered o && o.sorted != null && o.sorted.isUnsorted) {
                throw fail(q(method) + " of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without"
                        + " doing the resort has undefined behavior\" (clsrtd03)");
            }
            if (library instanceof Bag || library instanceof ValueSet) {
                boolean identity = library instanceof ValueSet s && s.identity;
                for (int i = 1; i < elements.size(); i++) {
                    if (!equal(method, identity, elements.get(0), elements.get(i), values)) {
                        throw fail("not supported: " + q(method) + " of " + which
                                + " with elements which are not equal, as it \"stores non-ordered elements\" (clbagg00, clvalu00) and no page tells in which order it passes them");
                    }
                }
            }
            // The entries of a Dictionary are passed in their order, which no page tells (UNSEEN_ORDER), so only where it cannot be seen: one entry or
            // none, or the data of entries whose data are all the same; the new dictionary of "select" and "reject" is checked at the end.
            String part = null;
            List<long[]> entries = null;
            if (library instanceof Dictionary d) {
                part = switch (method) {
                    case "keysdo" -> "key";
                    case "keysAndDatado" -> "keyAndData";
                    case "associationsDo", "associationsDoWithOutCopy" -> "association";
                    default -> "data";
                };
                if (elements.size() > 1) {
                    List<Long> parts = new ArrayList<>();
                    for (long[] r : rowsOf(d)) {
                        parts.add(r[1]);
                    }
                    if (!part.equals("data") || !allTheSame(parts)) {
                        String what = part.equals("data") ? " whose data are not all the same" : "";
                        throw fail("not supported: " + q(method) + " of " + which + " of more than one entry" + what + ", as it passes them in the order of the entries, "
                                + UNSEEN_ORDER);
                    }
                }
                if (part.equals("association") && !elements.isEmpty() && d.pairs == null) {
                    throw fail("not supported: " + q(method) + " of " + which + " \"ofValues\", which holds no instances of Association: its page passes \"each"
                            + " association\" (cldict04, cldict12), but dictinry.cbl of Personal COBOL 1.1 passes the key and the data as the dictionary stores them");
                }
                entries = dictionaryEntries(d);
            }
            List<Integer> order = new ArrayList<>();
            for (int i = 0; i < elements.size(); i++) {
                order.add(i);
            }
            if ((method.equals("reverseDo") && isSequenced) || method.equals("findLast")) {
                java.util.Collections.reverse(order);
            }
            List<Long> others = null;
            if (isWith) {
                Arg other = arguments[0];
                Object theirs = other.isObject() && other.object != 0 ? libraryOf(other.object) : null;
                if (theirs == null && !(other.isObject() && other.object != 0)) {
                    throw fail("the method \"withDo\" takes a collection, but " + other.name + " is not an object reference to one");
                }
                List<Long> their = iteratedElements(theirs);
                if (their == null) {
                    throw fail("not supported: \"withDo\" with " + other.name + ", which is not an Array, OrderedCollection or SortedCollection");
                }
                if (!(theirs instanceof ArrayOf || theirs instanceof Ordered)) {
                    throw fail("not supported: \"withDo\" with " + other.name
                            + ", which is not an Array, OrderedCollection or SortedCollection, as sequence.cbl of Personal COBOL 1.1 sends \"at\" to it");
                }
                if (their.size() != elements.size()) {
                    throw raised("Collections are of differing sizes, for \"withDo\" of " + which + " of " + elements.size() + " elements with " + other.name
                            + ", which has " + their.size());
                }
                if (values != null || iteratedValues(theirs) != null) {
                    throw fail("not supported: \"withDo\" with collections \"ofValues\", as sequence.cbl of Personal COBOL 1.1 passes the data of the other"
                            + " collection with the length of the elements of this one, which the pages do not tell of");
                }
                if (their.contains(0L) && theirs instanceof ArrayOf) {
                    throw fail("not supported: \"withDo\" with " + other.name
                            + ", an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds");
                }
                others = new ArrayList<>(their);
            }
            boolean readsItself = method.equals("doWithOutCopy") || isFind || method.equals("removeAllSuchThat")
                    || ((method.equals("select") || method.equals("reject")) && library instanceof ArrayOf) || "association".equals(part);
            List<Long> expected = readsItself ? new ArrayList<>(elements) : null;
            List<Long> kept = new ArrayList<>();
            long found = 0;
            int foundIndex = 0;
            int removed = 0;
            Iterating it = new Iterating(library);
            Instance r = all.get((int) c.receiver - 1);
            String what = objectForPeople(c.receiver);
            for (int step = 0; step < order.size(); step++) {
                if (it.quit && !(isFind || method.equals("removeAllSuchThat"))) {
                    break;
                }
                int i = order.get(step);
                long e = elements.get(i);
                if (e == 0) {
                    throw fail("not supported: " + q(method) + " of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds");
                }
                if (r.isGone) {
                    throw fail("an iterator method sends to the receiver of its Callback, which \"finalize\" destroyed");
                }
                List<Kind> classes = hierarchy(r.kind);
                for (int k = classes.size() - 1; k >= 0; k--) {
                    if (initialized.add(classes.get(k))) {
                        classes.get(k).initialize();
                    }
                }
                Object m = methodOf(c.receiver, r, classes, c.message);
                if (m == null) {
                    throw fail("not supported: " + q(method) + " with a Callback for " + q(c.message) + ", which " + what
                            + " has no method of its own for: only methods written in COBOL are executed from a Callback");
                }
                Entered entered = (Entered) entered(r, m);
                List<Arg> passed = new ArrayList<>(c.parameters);
                int own = method.equals("keysAndDatado") || isWith ? 2 : 1;
                if (entered.parameters() != c.parameters.size() + own) {
                    throw fail("the Callback passes " + (c.parameters.size() + own) + " parameters to " + q(c.message) + " for " + q(method) + ", " + c.parameters.size()
                            + " which \"new\" stored and " + own + " of " + q(method) + ", but the method of " + what + " has " + entered.parameters()
                            + " (clcalb05, opfwcl)");
                }
                boolean isBoolean = !(isDo || isWith || method.equals("keysAndDatado") || method.equals("collect"));
                String misfit = null;
                String boolPages = "(clcoll11, clcoll0w, clcoll0h, clseqn0e, cldyar0m)";
                if (!isBoolean && !method.equals("collect") && entered.given() != null) {
                    misfit = "not supported: the method " + q(c.message) + " of " + what + " gives back " + entered.given() + ", but the method of " + q(method)
                            + " gives nothing back in its interface (opfwcl), and no page tells what is done with it";
                } else if (isBoolean && entered.given() == null) {
                    misfit = "the method " + q(c.message) + " of " + what + " gives nothing back, but " + q(method) + " takes 1 or 0 in a pic x comp-5 " + boolPages;
                } else if (isBoolean && !entered.givesByte()) {
                    misfit = "the method " + q(c.message) + " of " + what + " gives back " + entered.given() + ", but " + q(method) + " takes 1 or 0 in a pic x comp-5 " + boolPages;
                } else if (method.equals("collect") && entered.given() == null) {
                    misfit = "the method " + q(c.message) + " of " + what + " gives nothing back, but \"collect\" takes \"an element of the same type as the elements in this collection\" (clseqn03)";
                } else if (method.equals("collect") && values == null && !entered.givesObject()) {
                    misfit = "the method " + q(c.message) + " of " + what + " gives back " + entered.given()
                            + ", but \"collect\" of a collection of objects takes an object reference (opfwcl, clcoll0b)";
                } else if (method.equals("collect") && values != null && (entered.givesObject() || entered.givenSize() != values.size())) {
                    misfit = "the method " + q(c.message) + " of " + what + " gives back " + entered.given() + ", but \"collect\" of a collection of values takes data of "
                            + values.size() + " bytes, \"an element of the same type as the elements in this collection\" (clseqn03)";
                }
                if (misfit != null) {
                    throw fail(misfit);
                }
                checkAddresses(entered, c.parameters.size() + own, "a Callback");
                if (part != null) {
                    // dictinry.cbl: the data, the key, the two, or the association.
                    long[] entry = entries.get(i);
                    switch (part) {
                        case "data" -> passed.add(partArg(entry[1], which));
                        case "key" -> passed.add(partArg(entry[0], which));
                        case "keyAndData" -> {
                            passed.add(partArg(entry[0], which));
                            passed.add(partArg(entry[1], which));
                        }
                        default -> passed.add(new Arg(() -> e, v -> { }, "an association of " + which, BY_REFERENCE));
                    }
                } else if (method.equals("keysAndDatado")) {
                    int index = i + 1;
                    byte[] b = isLittle ? new byte[] {(byte) index, (byte) (index >> 8), (byte) (index >> 16), (byte) (index >> 24)}
                            : new byte[] {(byte) (index >> 24), (byte) (index >> 16), (byte) (index >> 8), (byte) index};
                    passed.add(new Arg(new Area(4, textOf(b)), "the index of \"keysAndDatado\"", 0, BY_REFERENCE));
                }
                if (part == null && values != null) {
                    passed.add(new Arg(new Area(values.size(), textOf(((Value) libraryOf(e)).bytes())), "an element of " + which, 0, BY_REFERENCE));
                } else if (part == null) {
                    passed.add(new Arg(() -> e, v -> { }, "an element of " + which, BY_REFERENCE));
                }
                if (isWith) {
                    long o = others.get(i);
                    passed.add(new Arg(() -> o, v -> { }, "an element of the other collection", BY_REFERENCE));
                }
                iterating.add(it);
                Object back;
                try {
                    back = entered.enter(passed.toArray(new Arg[0]));
                } finally {
                    iterating.remove(iterating.size() - 1);
                }
                if (isBoolean) {
                    long n = ((Number) back).longValue();
                    if (n != 0 && n != 1) {
                        throw fail("the method " + q(c.message) + " gave back " + n + " to " + q(method) + ", which takes 1 or 0 in a pic x comp-5 " + boolPages);
                    }
                    boolean isTrue = n == 1;
                    if (method.equals("select") && isTrue || method.equals("reject") && !isTrue) {
                        kept.add(e);
                    } else if (isTrue && (method.equals("detect") || isFind)) {
                        found = e;
                        foundIndex = i + 1;
                        step = order.size();
                    } else if (isTrue && method.equals("removeAllSuchThat")) {
                        // As "removeAtIndex" (dynarray.cbl), before the next element.
                        int at = i - removed;
                        expected.remove(at);
                        ((Ordered) library).elements.remove(at);
                        removed++;
                    }
                } else if (method.equals("collect")) {
                    if (values == null) {
                        long o = ((Number) back).longValue();
                        if (o == 0) {
                            throw fail("not supported: \"collect\" whose method " + q(c.message) + " gave back null, as no page tells whether the new collection stores it");
                        }
                        kept.add(o);
                    } else {
                        if (values.intrinsic() == Intrinsic.PIC_X) {
                            throw fail("not supported in Java: \"collect\" of a collection of values of cobolpicx, as a method which the class library calls gives back a number or an object reference");
                        }
                        long n = ((Number) back).longValue();
                        byte[] b = new byte[values.size()];
                        for (int k = 0; k < b.length; k++) {
                            b[isLittle ? k : b.length - 1 - k] = (byte) (n >> (8 * k));
                        }
                        kept.add(madeLibrary(new Value(values, b), false));
                    }
                }
                if (expected != null && !expected.equals(iteratedElements(library))) {
                    throw fail("not supported: " + q(method) + " of a collection which the method " + q(c.message)
                            + " changed, as it reads the collection itself at each element (sequence.cbl, dynarray.cbl, valueset.cbl of Personal COBOL 1.1)"
                            + " and no page tells which elements it passes then");
                }
            }
            switch (method) {
                case "findFirst", "findLast":
                    return giveInteger(method, gives, given, foundIndex);
                case "detect":
                    if (found == 0) {
                        throw raised("The element searched for does not exist, for \"detect\" of " + which + ", as " + q(c.message) + " gave back 1 for none of its elements");
                    }
                    return giveElement(method, gives, given, givenArea, found, values);
                case "select", "reject", "collect": {
                    int len = elements.size();
                    if (library instanceof ArrayOf) {
                        if (method.equals("collect")) {
                            while (kept.size() < len) {
                                kept.add(0L);
                            }
                        }
                        return giveCopy(method, gives, given, true, kept, kept.size(), values);
                    }
                    if (library instanceof Ordered) {
                        return giveCopy(method, gives, given, false, kept, len, values);
                    }
                    if (library instanceof Bag) {
                        // "select" and "reject" of collectn.cbl: "copyEmpty" of the size of this one, then "add" of each element which it keeps.
                        return giveObject(method, gives, given, madeLibrary(bagOf(method, values, len, kept), false));
                    }
                    if (library instanceof Dictionary d) {
                        // Of more than one entry, whose data are all the same: which entries it holds can be seen unless it holds all or none.
                        if (order.size() > 1 && !kept.isEmpty() && kept.size() < order.size()) {
                            throw fail("not supported: " + q(method) + " of " + which + " of more than one entry whose method " + q(c.message)
                                    + " gave back 1 for some of them but not for all, as which entries the new dictionary holds depends on the order in which it passed them, "
                                    + UNSEEN_ORDER);
                        }
                        // "A new dictionary is created and returned in anewdictionary" (cldict11, cldict0w): "copyEmpty" and "add" of each entry (dictinry.cbl), which
                        // sends "hash" and "equal" to keys which have them, which is not executed here.
                        if (!d.identity && d.keys == null) {
                            for (long k : kept) {
                                long key = d.pairs != null ? ((Pair) libraryOf(k)).key : k;
                                if (key == 0 || all.get((int) key - 1).library != null) {
                                    continue;
                                }
                                for (String own : new String[] {"hash", "equal"}) {
                                    String owner = ownMethod(key, own);
                                    if (owner != null) {
                                        throw fail("not supported: " + q(method) + " of a Dictionary which holds a key of " + owner + ", which has a method " + q(own)
                                                + " of its own, which \"add\" of the new dictionary sends");
                                    }
                                }
                            }
                        }
                        int count = 0;
                        for (long k : kept) {
                            if (k != 0) {
                                count++;
                            }
                        }
                        Dictionary made = new Dictionary(d.identity, d.keys, d.data, d.pairs != null, copied(len, count));
                        for (long k : kept) {
                            if (made.pairs != null) {
                                made.pairs.add(k);
                            } else {
                                long[] entry = entries.get(elements.indexOf(k));
                                made.entries.add(new Entry(copiedPart(k), copiedPart(entry[1])));
                            }
                        }
                        return giveObject(method, gives, given, madeLibrary(made, false));
                    }
                    ValueSet s = (ValueSet) library;
                    return giveObject(method, gives, given, madeLibrary(setOf(method, s.identity, values, len, kept), false));
                }
                default:
                    return null;
            }
        }

        /** [MF] The collections which send "finalize" to the elements which "removeFirstandFinalize" or "removeLastandFinalize" removed. */
        private static final List<Ordered> finalizing = new ArrayList<>();

        /**
         * [MF] "removeFirstandFinalize" and "removeLastandFinalize" of an OrderedCollection or a SortedCollection (cldyar0r,
         * cldyar0s), as `remove_and_finalize` of cobaltite-runtime and `finalize_elements` of the interpreter: "finalize" to
         * each element of a collection of objects which it removed, as dynarray.cbl of Personal COBOL 1.1 does.
         */
        private static Object removeAndFinalize(Ordered c, String name, int gives, String given, Arg[] arguments) {
            String which = c.sorted != null ? "a SortedCollection" : "an OrderedCollection";
            // (clsrtd03)
            if (c.sorted != null && c.sorted.isUnsorted) {
                throw fail(q(name) + " of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without"
                        + " doing the resort has undefined behavior\" (clsrtd03)");
            }
            Arg count = one(name, arguments);
            givesNothing(name, gives, given);
            int n = sizeIn(name, count);
            int len = c.elements.size();
            if (n > len) {
                throw raised(q(name) + " of " + n + " elements of " + which + " which has " + len);
            }
            boolean first = name.equalsIgnoreCase("removeFirstandFinalize");
            List<Long> part = first ? c.elements.subList(0, n) : c.elements.subList(len - n, len);
            List<Long> removed = new ArrayList<>(part);
            part.clear();
            if (!first) {
                java.util.Collections.reverse(removed);
            }
            if (c.values != null) {
                return null;
            }
            finalizeEach(c, removed);
            return null;
        }

        /** [MF] The texts of `finalize_gone` and `finalize_parameters` of cobaltite-runtime. */
        private static String finalizeGone(String what, boolean removed) {
            return removed ? "a collection sends \"finalize\" to " + what + ", an element which it removed, which \"finalize\" destroyed (dynarray.cbl of Personal COBOL 1.1)"
                    : "\"deepFinalizeWithDepth\" sends \"finalize\" to " + what + ", which \"finalize\" destroyed before (collectn.cbl of Personal COBOL 1.1)";
        }

        private static String finalizeParameters(String what, boolean removed) {
            return removed ? "the method \"finalize\" of " + what + " has parameters, but a collection sends it without arguments to an element which it removed (dynarray.cbl of Personal COBOL 1.1)"
                    : "the method \"finalize\" of " + what + " has parameters, but \"deepFinalizeWithDepth\" sends it without arguments (collectn.cbl of Personal COBOL 1.1)";
        }

        /**
         * [MF] "finalize" to these objects in order, as the interpreter's `go_on_finalizing`: those which `removing` removed, or, if it is null, the
         * elements and the collection of "deepFinalizeWithDepth".
         */
        private static void finalizeEach(Ordered removing, List<Long> objects) {
            boolean removed = removing != null;
            if (removed) {
                finalizing.add(removing);
            }
            try {
                for (long e : objects) {
                    Instance o = all.get((int) e - 1);
                    String what = objectForPeople(e);
                    if (o.isGone) {
                        throw fail(finalizeGone(what, removed));
                    }
                    if (o.isClass) {
                        throw fail("not supported: a collection which sends \"finalize\" to " + what + ", a class object which it removed (dynarray.cbl of Personal"
                                + " COBOL 1.1), as no page tells what \"finalize\" does to a class object");
                    }
                    // What it gives back dynarray.cbl does not look at.
                    if (o.library != null) {
                        toLibrary(o, "finalize", GIVES_OBJECT, "anobject", null, new Arg[0]);
                        continue;
                    }
                    List<Kind> classes = hierarchy(o.kind);
                    Object m = methodOf(e, o, classes, "finalize");
                    if (m == null) {
                        // That of Base.
                        find(e, null, o, classes, "finalize", GIVES_OBJECT, "anobject", null, new Arg[0], false, List.of());
                        continue;
                    }
                    Entered entered = (Entered) entered(e, o, m);
                    if (entered.parameters() != 0) {
                        throw fail(finalizeParameters(what, removed));
                    }
                    executing();
                    try {
                        entered.enter(new Arg[0]);
                    } finally {
                        executed();
                    }
                }
            } finally {
                if (removed) {
                    finalizing.remove(removing);
                }
            }
        }

        /** [MF] An Array, OrderedCollection, SortedCollection, Bag, ValueSet or IdentitySet, as `collection` of `deep` of cobaltite-runtime. */
        private static boolean isWholeCollection(Object library) {
            return library instanceof ArrayOf || library instanceof Ordered || library instanceof Bag || library instanceof ValueSet;
        }

        /** [MF] The methods of `whole` of cobaltite-runtime. */
        private static final List<String> WHOLES = List.of("asSortedCollection", "asDefaultSortedCollection", "asSortedCollectionWithSort", "deepCopy",
                "deepFinalizeWithDepth", "displayKeysAndData");

        /** [MF] (clsrtd03) */
        private static void notUnsorted(Object library, String name) {
            if (library instanceof Ordered o && o.sorted != null && o.sorted.isUnsorted) {
                throw fail(q(name) + " of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without"
                        + " doing the resort has undefined behavior\" (clsrtd03)");
            }
        }

        /** [MF] An object, for messages, as `described` of cobaltite-runtime. */
        private static String described(long object) {
            Instance o = all.get((int) object - 1);
            Object l = o.library;
            if (isWholeCollection(l)) {
                return iteratedWhich(l);
            }
            if (l instanceof Characters c && !c.undefined) {
                return "a " + c.name();
            }
            if (l instanceof FilenameOf) {
                return "a Filename";
            }
            if (l != null) {
                return "an object of the class library of the file " + q(fileOf(l));
            }
            return o.isClass ? "a class object" : "an object of a class written in COBOL";
        }

        /**
         * [MF] "asSortedCollection", "asDefaultSortedCollection", "asSortedCollectionWithSort" (clcoll07, clcoll10, clcoll13), "deepCopy" (clcoll0g,
         * clseqn0a, cldyar0h), "deepFinalizeWithDepth" (clcoll0m, clbagg0e) and "displayKeysAndData" (clcoll0j) of a collection, as `whole` of
         * cobaltite-runtime and the interpreter.
         */
        private static Object whole(Instance object, Object library, String method, int gives, String given, Arg[] arguments) {
            List<Long> elements = iteratedElements(library);
            Template values = iteratedValues(library);
            String which = iteratedWhich(library);
            notUnsorted(library, method);
            switch (method) {
                case "displayKeysAndData":
                    throw fail("not supported: \"displayKeysAndData\" of " + which + ", as Collection displays each index with \"display\" of COBOLComp5 (collectn.cbl"
                            + " of Personal COBOL 1.1), which comp5.cbl does not have, so that of Base would display data, which no page tells");
                case "deepCopy": {
                    noArguments(method, arguments);
                    Object made = deepCopy(library, elements, which);
                    return giveObject(method, gives, given, madeLibrary(made, false));
                }
                case "deepFinalizeWithDepth": {
                    if (arguments.length != 1) {
                        throw fail("the method \"deepFinalizeWithDepth\" has one parameter");
                    }
                    Long depth = wordIn(arguments[0]);
                    if (depth == null) {
                        throw fail("the method \"deepFinalizeWithDepth\" takes lnkDepth in PIC 9(9) COMP-5, but " + arguments[0].name + " is not described so");
                    }
                    if (depth < 1) {
                        throw fail("not supported: \"deepFinalizeWithDepth\" with lnkDepth " + depth + ", as its page tells what 1 and 2 do, going down lnkDepth levels (clcoll0m)");
                    }
                    List<Long> objects = new ArrayList<>();
                    gathered(all.indexOf(object) + 1, depth, objects);
                    Long back = giveObject(method, gives, given, 0);
                    finalizeEach(null, objects);
                    return back;
                }
                default: {
                    Long receiver = null;
                    String sortMethod = null;
                    if (method.equals("asSortedCollectionWithSort")) {
                        if (arguments.length != 2) {
                            throw fail("the method \"asSortedCollectionWithSort\" has two parameters");
                        }
                        if (values != null) {
                            throw fail("not supported: \"asSortedCollectionWithSort\" of " + which + " \"ofValues\", as the sort method gets object references (opfwcl,"
                                    + " rhclex05) and no page tells what it gets for intrinsic data");
                        }
                        String of = "the method \"asSortedCollectionWithSort\"";
                        receiver = receiverOf(of, arguments[0]);
                        sortMethod = messageOf("a SortedCollection", of, arguments[1], of);
                    } else {
                        noArguments(method, arguments);
                    }
                    if (elements.contains(0L)) {
                        throw fail("not supported: " + q(method) + " of an Array with an element which \"atPut\" did not store, as the class library reference does not"
                                + " tell what it holds");
                    }
                    // "withAll" makes it with the template and the size of this one (collectn.cbl).
                    Sorted sorted = new Sorted();
                    if (receiver != null) {
                        sorted.receiver = receiver;
                        sorted.method = sortMethod;
                    }
                    Ordered c = new Ordered(new ArrayList<>(), elements.size(), values, sorted);
                    long made = madeLibrary(c, false);
                    Long back = giveObject(method, gives, given, made);
                    sortInto(all.get((int) made - 1), c, new ArrayList<>(elements), null);
                    return back;
                }
            }
        }

        /** [MF] What "deepCopy" makes, as `deep_copy` of cobaltite-runtime: the "copy" of each element written in COBOL with one of its own is asked first. */
        private static Object deepCopy(Object library, List<Long> elements, String which) {
            if (library instanceof Ordered o && o.values != null && o.sorted != null) {
                throw fail("not supported: \"deepCopy\" of a SortedCollection \"ofValues\", as its page tells of a new collection of the same species, an"
                        + " OrderedCollection (cldyar0h, clsrtd0d), but dynarray.cbl of Personal COBOL 1.1 gives back a \"copy\" of it, a SortedCollection");
            }
            Template values = iteratedValues(library);
            if (values != null) {
                if (library instanceof ArrayOf) {
                    return new ArrayOf(new ArrayList<>(elements), values);
                }
                if (library instanceof Ordered o) {
                    return new Ordered(new ArrayList<>(elements), o.capacity, values, null);
                }
                if (library instanceof Bag) {
                    return ((Bag) library).copy();
                }
                return ((ValueSet) library).copy();
            }
            String by = "\"deepCopy\" of " + which;
            List<Long> asked = new ArrayList<>();
            for (long e : elements) {
                if (e != 0 && copied(which, e)) {
                    long made = (Long) ask(e, "copy", new long[0], TAKES_OBJECT, by);
                    if (made == 0) {
                        throw fail("not supported: " + by + ", to which \"copy\" of " + objectForPeople(e) + " gives back null, which it adds to the copy (collectn.cbl,"
                                + " sequence.cbl and dynarray.cbl of Personal COBOL 1.1), as a collection holds no null element");
                    }
                    asked.add(made);
                }
            }
            java.util.Iterator<Long> answers = asked.iterator();
            List<Long> made = new ArrayList<>();
            for (long e : elements) {
                made.add(e == 0 ? 0L : copyOf(e, answers));
            }
            if (library instanceof ArrayOf) {
                return new ArrayOf(made, null);
            }
            if (library instanceof Ordered) {
                return new Ordered(made, elements.size(), null);
            }
            if (library instanceof Bag) {
                // "copyEmpty" of the size of this one, then "add" with each copy ("deepcopyBM" of collectn.cbl).
                return bagOf("deepCopy", null, made.size(), made);
            }
            return setOf("deepCopy", ((ValueSet) library).identity, null, made.size(), made);
        }

        /** [MF] Whether "deepCopy" asks the "copy" of an element, as `copied` of cobaltite-runtime, which refuses what it cannot copy first. */
        private static boolean copied(String which, long element) {
            Instance o = all.get((int) element - 1);
            if (o.isGone) {
                throw fail("\"deepCopy\" of " + which + " sends \"copy\" to an element which \"finalize\" destroyed");
            }
            if (hasDependents(element)) {
                throw fail(copiedWithDependents("deepCopy", which + " with " + described(element),
                        "\"deepCopy\" sends it \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1)"));
            }
            if (o.isClass) {
                throw fail("not supported: \"deepCopy\" of " + which + " with a class object, which it sends \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of"
                        + " Personal COBOL 1.1), as no page tells what \"copy\" of a class object makes");
            }
            Object l = o.library;
            if (l == null) {
                if (ownMethod(element, "copy") != null) {
                    return true;
                }
                if (delegates.containsKey(element)) {
                    throw fail("not supported: \"deepCopy\" of " + which + " with an object which has a delegate, which it sends \"copy\" (collectn.cbl, sequence.cbl and"
                            + " dynarray.cbl of Personal COBOL 1.1), as no page tells whether the copy has it too");
                }
                return false;
            }
            if (l instanceof Characters c && !c.isBytes && !c.undefined || l instanceof Bag || l instanceof ValueSet || l instanceof FilenameOf) {
                return false;
            }
            throw fail("not supported: \"deepCopy\" of " + which + " with " + described(element) + ", which it sends \"copy\" (collectn.cbl, sequence.cbl and"
                    + " dynarray.cbl of Personal COBOL 1.1), as of the class library it copies only CharacterArrays, Bags, ValueSets, IdentitySets and Filenames,"
                    + " whose \"copy\" the class library has");
        }

        /** [MF] A copy of an element of "deepCopy", as `copy_of` of cobaltite-runtime. */
        private static long copyOf(long element, java.util.Iterator<Long> asked) {
            Instance o = all.get((int) element - 1);
            Object l = o.library;
            Object copy;
            if (l == null) {
                return ownMethod(element, "copy") != null ? asked.next() : shallowCopy(o);
            } else if (l instanceof Characters c) {
                copy = new Characters(c.bytes.clone(), false);
            } else if (l instanceof Bag b) {
                copy = b.copy();
            } else if (l instanceof ValueSet s) {
                copy = s.copy();
            } else {
                copy = new FilenameOf(((FilenameOf) l).name.clone());
            }
            return madeLibrary(copy, false);
        }

        /** [MF] The objects which "deepFinalizeWithDepth" sends "finalize", as `gathered` of cobaltite-runtime. */
        private static void gathered(long collection, long depth, List<Long> objects) {
            Object library = all.get((int) collection - 1).library;
            String which = iteratedWhich(library);
            notUnsorted(library, "deepFinalizeWithDepth");
            if (iteratedValues(library) == null) {
                for (long e : iteratedElements(library)) {
                    if (e == 0) {
                        continue;
                    }
                    Instance o = all.get((int) e - 1);
                    if (o.isGone) {
                        throw fail("\"deepFinalizeWithDepth\" of " + which + " sends \"finalize\" to an element which \"finalize\" destroyed");
                    }
                    if (o.isClass) {
                        throw fail("not supported: \"deepFinalizeWithDepth\" of " + which + " with a class object, as no page tells what \"finalize\" does to a class object");
                    }
                    if (depth > 1 && isWholeCollection(o.library)) {
                        gathered(e, depth - 1, objects);
                        continue;
                    }
                    if (depth > 1 && o.library instanceof Dictionary) {
                        throw fail("not supported: \"deepFinalizeWithDepth\" of " + which + " with a Dictionary or an IdentityDictionary, within lnkDepth levels, as here"
                                + " it goes down only into an Array, OrderedCollection, SortedCollection, Bag, ValueSet or IdentitySet");
                    }
                    once(which, e, objects);
                }
            }
            once(which, collection, objects);
        }

        /** [MF] An object which "deepFinalizeWithDepth" destroys, which it does not destroy twice. */
        private static void once(String which, long object, List<Long> objects) {
            if (objects.contains(object)) {
                throw fail("not supported: \"deepFinalizeWithDepth\" of " + which + ", which would send \"finalize\" twice to " + described(object)
                        + ", which it holds more than once, as its page tells that it destroys the elements and not that it destroys one again (clcoll0m)");
            }
            objects.add(object);
        }

        /** [MF] "ofValues" of Dictionary and IdentityDictionary (cldict0u, 7.3), as `to_dictionaries` of cobaltite-runtime. */
        private static Object toDictionaries(boolean identity, String name, int gives, String given, Arg[] arguments) {
            String which = identity ? "IdentityDictionary" : "Dictionary";
            if (name.equalsIgnoreCase("ofReferences") || name.equalsIgnoreCase("withAll")) {
                // "shouldNotImplement" (cldict0t, cldict13, dictinry.cbl of Personal COBOL 1.1), exception 16.
                one(name, arguments);
                throw raised(which + " should not implement " + q(name.equalsIgnoreCase("withAll") ? "withAll" : "ofReferences"));
            }
            boolean auto = name.equalsIgnoreCase("ofValuesAuto") || name.equalsIgnoreCase("ofAssociationsAuto");
            boolean ofAssociations = name.equalsIgnoreCase("ofAssociations") || name.equalsIgnoreCase("ofAssociationsAuto");
            if (!auto && !ofAssociations && !name.equalsIgnoreCase("ofValues")) {
                throw fail("not supported: the method " + q(name) + " of the class " + which + " of the class library");
            }
            String made = (ofAssociations ? "ofAssociations" : "ofValues") + (auto ? "Auto" : "");
            if (arguments.length != (auto ? 3 : 2)) {
                throw fail("the method " + q(made) + " has " + (auto ? "three" : "two") + " parameters");
            }
            Template keys;
            Template data;
            if (auto) {
                // "it creates the association template for you" of "keyTemplate and collectiontemplate" (cldict0v, cldict0s).
                keys = templateOrNull(made, arguments[0]);
                data = templateOrNull(made, arguments[1]);
            } else {
                Arg template = arguments[0];
                Object association = template.isObject() ? libraryOf(template.object) : null;
                if (association instanceof LibraryClass c && c.file().equals(ASSOCIATION)) {
                    keys = null;
                    data = null;
                } else if (association instanceof AssociationClone a) {
                    keys = a.key();
                    data = a.data();
                } else {
                    throw fail("not supported: " + q(made) + " of " + which + " with " + template.name
                            + " as the template: only the class Association and its clones are executed");
                }
            }
            // Of as many places as lnkSize (initialize of valueset.cbl).
            Table table = new Table(sizeIn(made, arguments[arguments.length - 1]));
            return giveObject(made, gives, given, madeLibrary(new Dictionary(identity, keys, data, ofAssociations, table), false));
        }

        /** [MF] The object which an argument of a method of a collection refers to, which has to be an object reference. */
        private static long objectOf(String method, Arg argument) {
            if (!argument.isObject()) {
                throw fail("the method " + q(method) + " of a collection of objects takes an object reference, but " + argument.name + " is not one");
            }
            return argument.object;
        }

        private static boolean isCollection(long object) {
            Object l = libraryOf(object);
            return l instanceof Dictionary || l instanceof Names n && !n.system || l instanceof Bag || l instanceof ArrayOf || l instanceof Ordered || l instanceof ValueSet;
        }

        /** [MF] Whether two objects are equal for a collection (7.1), as `are_equal` of cobaltite-runtime. */
        private static boolean areEqual(String method, long a, long b) {
            return areEqual(method, a, b, null);
        }

        /** [MF] As `are_equal_in` of cobaltite-runtime: {@code values}, the template of a collection "ofValues" other than a Dictionary, whose data are compared as they are. */
        private static boolean areEqual(String method, long a, long b, Template values) {
            // "invoke anelement2 as object "equal" using anelement" (isat of collectn.cbl, dynarray.cbl and valueset.cbl): of the class
            // of a, the element which the collection holds, if it has one of its own, whatever b is.
            if (a != 0 && libraryOf(a) == null && ownMethod(a, "equal") != null) {
                return (Boolean) ask(a, "equal", new long[] {b}, TAKES_FLAG, q(method) + " of a collection");
            }
            Value va = libraryOf(a) instanceof Value v ? v : null;
            Value vb = libraryOf(b) instanceof Value v ? v : null;
            if (va != null && vb != null && va.template().equals(vb.template())) {
                if (va.template().intrinsic() == Intrinsic.PIC_X && values == null) {
                    String why = dbcsBranch(q(method) + " of a collection, which compares cobolpicx data by \"equalbyLengthValue\",",
                            "picx.cbl of Personal COBOL for Windows 1.1 asks \"StringLengthInBytes\" of DBCSCharacterArray", new byte[][] {va.bytes(), vb.bytes()}, false);
                    if (why != null) {
                        throw fail(why);
                    }
                }
                return java.util.Arrays.equals(va.bytes(), vb.bytes());
            }
            if (va != null || vb != null) {
                throw fail("not supported: " + q(method) + " of a collection, which compares intrinsic data with an object or with data of another template");
            }
            for (long o : new long[] {a, b}) {
                if (libraryOf(o) instanceof Characters u && u.undefined) {
                    throw fail("not supported: " + q(method) + " of a collection with a " + u.name()
                            + " whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)");
                }
                if (libraryOf(o) instanceof FilenameOf) {
                    throw fail("not supported: " + q(method) + " of a collection with a Filename, whose \"equal\" is not executed from a collection");
                }
            }
            Characters ca = libraryOf(a) instanceof Characters c ? c : null;
            Characters cb = libraryOf(b) instanceof Characters c ? c : null;
            if (ca != null && cb != null && ca.isBytes == cb.isBytes) {
                return compareCharacters(ca.bytes, cb.bytes) == 0; // As "equal" of CharacterArray and ByteArray (chararry.cbl, picx.cbl).
            }
            if (ca != null || cb != null) {
                Characters t = ca != null ? ca : cb;
                throw fail("not supported: " + q(method) + " of a collection, which compares a " + t.name()
                        + " with an object of another class, as the class library reference does not tell what \"equal\" of " + t.name() + " does then");
            }
            if (isCollection(a) || isCollection(b)) {
                throw fail("not supported: " + q(method)
                        + " of a collection with an element which is a collection, whose \"equal\" is not executed from another collection");
            }
            return a == b;
        }

        /** [MF] As `are_equal_unordered_in` of cobaltite-runtime: of the data of a Dictionary, which it compares in the order of its entries, which no page tells. */
        private static boolean areEqualUnordered(String method, long a, long b, Template values) {
            for (long o : new long[] {a, b}) {
                if (o == 0 || libraryOf(o) != null) {
                    continue;
                }
                for (String own : new String[] {"equal", "hash"}) {
                    String c = ownMethod(o, own);
                    if (c != null) {
                        throw fail("not supported: " + q(method) + " of a collection which stores non-ordered elements, with an object of " + c + ", which has a method " + q(own)
                                + " of its own: which elements it is sent to, and in which order, depends on the order of the elements, " + UNSEEN_ORDER);
                    }
                }
            }
            return areEqual(method, a, b, values);
        }

        /** [MF] By "equal", or by object reference. */
        private static boolean equal(String method, boolean identity, long a, long b) {
            return equal(method, identity, a, b, null);
        }

        private static boolean equal(String method, boolean identity, long a, long b, Template values) {
            if (identity && libraryOf(a) instanceof Value va && libraryOf(b) instanceof Value vb) {
                // Intrinsic data, which have no object references, by their bytes: "if key1 = key2" (idictnry.cbl of Personal COBOL 1.1).
                return va.template().equals(vb.template()) && java.util.Arrays.equals(va.bytes(), vb.bytes());
            }
            return identity ? a == b : areEqualUnordered(method, a, b, values);
        }

        /** [MF] Where the first element equal to this one is, or -1. */
        private static int firstOf(List<Long> all, long element, String method, boolean identity) {
            return firstOf(all, element, method, identity, null);
        }

        private static int firstOf(List<Long> all, long element, String method, boolean identity, Template values) {
            for (int i = 0; i < all.size(); i++) {
                if (equal(method, identity, all.get(i), element, values)) {
                    return i;
                }
            }
            return -1;
        }

        /** [MF] "add" of an element to a set, which ignores a duplicate (clvalu01 of Server Express 1.0). */
        private static void addedToSet(List<Long> elements, long element, String method, boolean identity) {
            addedToSet(elements, element, method, identity, null);
        }

        private static void addedToSet(List<Long> elements, long element, String method, boolean identity, Template values) {
            if (firstOf(elements, element, method, identity, values) < 0) {
                elements.add(element);
            }
        }

        /** [MF] "add" of valueset.cbl and dictinry.cbl, as `hashing::inserted` of cobaltite-runtime: the row of the new element, or -1 if an equal one was there. */
        private static int inserted(String method, Table table, List<Long> keys, long element, String by) {
            if (table.isFull(keys.size())) {
                Table g = grown(method, table, keys, true, by);
                table.capacity = g.capacity;
                table.slots = g.slots;
            }
            Found found = findKey(method, table, keys, element, by);
            if (found.row() >= 0) {
                return -1;
            }
            storable(method, table, keys, element, by);
            stored(table, found, keys.size());
            keys.add(element);
            return keys.size() - 1;
        }

        /** [MF] The table after the entry which "findKey" found is removed, in place, as `hashing::removed` of cobaltite-runtime. */
        private static void removedFrom(String method, Table table, List<Long> keys, Found found, String by) {
            Table t = removed(method, table, keys, found, true, by);
            table.capacity = t.capacity;
            table.slots = t.slots;
        }

        /** [MF] "findElement" of valueset.cbl, as `set_find` of cobaltite-runtime; of an IdentitySet the same object reference. */
        private static Found setFind(String method, ValueSet s, long element, String by) {
            return s.identity ? new Found(s.elements.indexOf(element), null) : findKey(method, s.table, s.elements, element, by);
        }

        /** [MF] "add" of valueset.cbl, as `set_insert` of cobaltite-runtime. */
        private static void setInsert(String method, ValueSet s, long element, String by) {
            if (s.identity) {
                if (!s.elements.contains(element)) {
                    s.elements.add(element);
                }
                return;
            }
            inserted(method, s.table, s.elements, element, by);
        }

        /** [MF] "remove" of valueset.cbl of the element which {@code found} found: "fixCollisionsFrom". */
        private static void setRemove(String method, ValueSet s, Found found, String by) {
            if (!s.identity) {
                removedFrom(method, s.table, s.elements, found, by);
            }
            s.elements.remove(found.row());
        }

        /** [MF] "add" of a Bag by {@code times} occurrences, as `bag_add` of cobaltite-runtime: "includesKey", then "associationAt" or "add" (bag.cbl). */
        private static void bagAdd(String method, Bag b, long element, int times, String by) {
            int r = findKey(method, b.table, b.keys, element, by).row();
            if (r >= 0) {
                int again = findKey(method, b.table, b.keys, element, by).row();
                int at = again >= 0 ? again : r;
                b.counts.set(at, b.counts.get(at) + times);
                return;
            }
            if (inserted(method, b.table, b.keys, element, by) >= 0) {
                b.counts.add(times);
            } else {
                int at = findKey(method, b.table, b.keys, element, by).row();
                b.counts.set(at, b.counts.get(at) + times);
            }
        }

        /** [MF] "remove" of a Bag by one occurrence, as `bag_remove` of cobaltite-runtime; false if it does not have it. */
        private static boolean bagRemove(String method, Bag b, long element, String by) {
            int r0 = findKey(method, b.table, b.keys, element, by).row();
            if (r0 < 0) {
                return false;
            }
            int again = findKey(method, b.table, b.keys, element, by).row();
            int r = again >= 0 ? again : r0;
            if (b.counts.get(r) == 1) {
                Found found = findKey(method, b.table, b.keys, element, by);
                removedFrom(method, b.table, b.keys, found, by);
                b.keys.remove(r);
                b.counts.remove(r);
            } else {
                b.counts.set(r, b.counts.get(r) - 1);
            }
            return true;
        }

        /** [MF] A Bag of these elements, of this many places, which "add" adds one by one ("withAll", "addAll" of collectn.cbl). */
        private static Bag bagOf(String method, Template values, long capacity, List<Long> elements) {
            Bag b = new Bag(values, capacity);
            for (long e : elements) {
                bagAdd(method, b, e, 1, "a Bag");
            }
            return b;
        }

        /** [MF] A ValueSet or IdentitySet of these elements, of this many places, which "add" adds one by one. */
        private static ValueSet setOf(String method, boolean identity, Template values, long capacity, List<Long> elements) {
            ValueSet s = new ValueSet(capacity, identity, values);
            String by = identity ? "an IdentitySet" : "a ValueSet";
            for (long e : elements) {
                setInsert(method, s, e, by);
            }
            return s;
        }

        private static int countOf(String method, List<Long> all, long element, Template values) {
            int n = 0;
            for (long k : all) {
                if (areEqual(method, k, element, values)) {
                    n++;
                }
            }
            return n;
        }

        /** [MF] A message to a Dictionary (cldict00), as `to_dictionary` of cobaltite-runtime. */
        private static Object toDictionary(Instance object, Dictionary d, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            Object any = toAnyDictionary(object, d, name, gives, given, givenArea, arguments);
            if (any != NOT_HANDLED) {
                return any;
            }
            String which = d.identity ? "IdentityDictionary" : "Dictionary";
            String by = "a" + (d.identity ? "n " : " ") + which;
            boolean hashes = !d.identity;
            List<Long> keys = new ArrayList<>();
            for (Entry e : d.entries) {
                keys.add(e.key);
            }
            if (name.equalsIgnoreCase("atPut")) {
                // "Store lnkData at aKey. If this dictionary does not contain aKey then it creates a new entry" (cldict07).
                if (arguments.length != 2) {
                    throw fail("the method \"atPut\" has two parameters");
                }
                if (gives != GIVES_NOTHING) {
                    throw fail("the method \"atPut\" gives nothing back, but INVOKE has " + given + " after RETURNING");
                }
                long k = partIn("atPut", arguments[0], d.keys);
                if (k == 0) {
                    throw fail("not supported: \"atPut\" with " + arguments[0].name + ", which is null, as the key");
                }
                // It grows first, before it looks for the key (dictinry.cbl).
                if (d.table.isFull(d.entries.size())) {
                    d.table = grownFor("atPut", d, keys, by);
                }
                Found place = keyPlace("atPut", d, keys, k, by);
                int found = place.row();
                if (found >= 0) {
                    forget(k);
                } else if (hashes) {
                    storable("atPut", d.table, keys, k, by);
                    stored(d.table, place, d.entries.size());
                }
                long value = partIn("atPut", arguments[1], d.data);
                if (found >= 0) {
                    d.entries.get(found).data = value;
                } else {
                    d.entries.add(new Entry(k, value));
                }
                return null;
            }
            if (name.equalsIgnoreCase("at") || name.equalsIgnoreCase("atOrNil") || name.equalsIgnoreCase("includesKey") || name.equalsIgnoreCase("removeKey")) {
                // "Returns the data at aKey" (cldict05), "If this dictionary does not contain aKey then NULL is returned"
                // (cldict06), "Return true if this dictionary includes aKey" (cldict0j), "Remove aKey from this dictionary.
                // Raise an exception if this dictionary does not include aKey" (cldict0z).
                Arg key = one(name, arguments);
                long k = partIn(name, key, d.keys);
                Found place = keyPlace(name, d, keys, k, by);
                int found = place.row();
                if (k != 0) {
                    forget(k);
                }
                boolean isAt = name.equalsIgnoreCase("at");
                if (found < 0 && (isAt || name.equalsIgnoreCase("removeKey"))) {
                    throw raised("the " + which + " has no key " + key.name + " for " + q(isAt ? "at" : "removeKey"));
                }
                if (name.equalsIgnoreCase("includesKey")) {
                    return giveBoolean("includesKey", gives, given, found >= 0, "PIC 99 COMP-5");
                }
                if (name.equalsIgnoreCase("removeKey")) {
                    d.table = removed("removeKey", d.table, keys, place, false, by);
                    d.entries.remove(found);
                    return null;
                }
                if (found < 0) {
                    return giveNil(name, gives, given, givenArea, d.data);
                }
                return giveElement(name, gives, given, givenArea, d.entries.get(found).data, d.data);
            }
            throw fail("not supported: the method " + q(name) + " of a" + (d.identity ? "n" : "") + " " + which + " of the class library");
        }


        /**
         * [MF] A message to a Dictionary or IdentityDictionary "ofAssociations" (cldict0r), which "only stores the object handles to the
         * associations" (opfwcl), as `to_association_dictionary` of cobaltite-runtime.
         */
        private static Object toAssociationDictionary(Instance object, Dictionary d, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            Object any = toAnyDictionary(object, d, name, gives, given, givenArea, arguments);
            if (any != NOT_HANDLED) {
                return any;
            }
            String which = d.identity ? "an IdentityDictionary \"ofAssociations\"" : "a Dictionary \"ofAssociations\"";
            String the = d.identity ? "IdentityDictionary" : "Dictionary";
            List<Long> pairs = d.pairs;
            boolean hashes = !d.identity;
            List<Long> keys = new ArrayList<>();
            for (long q : pairs) {
                keys.add(((Pair) libraryOf(q)).key);
            }
            if (name.equalsIgnoreCase("add")) {
                // "Add the association (anElement) to this dictionary. If the dictionary already contains this association then it is not added" (cldict01):
                // dictinry.cbl of Personal COBOL 1.1 looks for it by "equal" of Intrinsic, which compares the keys (intrnsic.cbl, associtn.cbl), so
                // another association with the key of one which it holds is not added either.
                Arg e = one("add", arguments);
                givesNothing("add", gives, given);
                long p = pairIn("add", which, the, d, e);
                long key = ((Pair) libraryOf(p)).key;
                if (key == 0 && !pairs.contains(p)) {
                    throw fail("not supported: \"add\" of " + which + " with " + e.name + ", whose key is null");
                }
                // It grows first, before it looks for the association, which "findElement" finds as "findKey" finds its key (dictinry.cbl, associtn.cbl).
                if (d.table.isFull(pairs.size())) {
                    d.table = grownFor("add", d, keys, which);
                }
                int i = pairs.indexOf(p);
                Found found = i >= 0 && !hashes ? new Found(i, null) : keyPlace("add", d, keys, key, which);
                if (found.row() < 0) {
                    if (hashes && key != 0) {
                        storable("add", d.table, keys, key, which);
                        stored(d.table, found, pairs.size());
                    }
                    pairs.add(p);
                }
                return null;
            }
            if (name.equalsIgnoreCase("atPut")) {
                // "Store lnkData at aKey. If this dictionary does not contain aKey then it creates a new entry" (cldict07): an instance of its template.
                if (arguments.length != 2) {
                    throw fail("the method \"atPut\" has two parameters");
                }
                givesNothing("atPut", gives, given);
                long k = partIn("atPut", arguments[0], d.keys);
                if (k == 0) {
                    throw fail("not supported: \"atPut\" with " + arguments[0].name + ", which is null, as the key");
                }
                if (d.table.isFull(pairs.size())) {
                    d.table = grownFor("atPut", d, keys, which);
                }
                Found place = keyPlace("atPut", d, keys, k, which);
                int found = place.row();
                if (found >= 0) {
                    forget(k);
                } else if (hashes) {
                    storable("atPut", d.table, keys, k, which);
                    stored(d.table, place, pairs.size());
                }
                long value = partIn("atPut", arguments[1], d.data);
                if (found >= 0) {
                    ((Pair) libraryOf(pairs.get(found))).datum = value;
                } else {
                    pairs.add(madeLibrary(new Pair(d.keys, d.data, k, value), false));
                }
                return null;
            }
            boolean isAt = name.equalsIgnoreCase("at");
            if (isAt || name.equalsIgnoreCase("atOrNil") || name.equalsIgnoreCase("associationAt") || name.equalsIgnoreCase("includesKey")
                    || name.equalsIgnoreCase("removeKey")) {
                // (cldict05, cldict06, cldict02, cldict0j, cldict0z)
                Arg key = one(name, arguments);
                long k = partIn(name, key, d.keys);
                Found place = keyPlace(name, d, keys, k, which);
                int found = place.row();
                if (k != 0) {
                    forget(k);
                }
                if (name.equalsIgnoreCase("includesKey")) {
                    return giveBoolean("includesKey", gives, given, found >= 0, "PIC 99 COMP-5");
                }
                String m = isAt ? "at" : name.equalsIgnoreCase("removeKey") ? "removeKey" : name.equalsIgnoreCase("associationAt") ? "associationAt" : null;
                if (found < 0 && m != null) {
                    if (m.equals("removeKey")) {
                        givesNothing("removeKey", gives, given);
                    }
                    throw raised("the " + the + " has no key " + key.name + " for " + q(m));
                }
                if (name.equalsIgnoreCase("removeKey")) {
                    givesNothing("removeKey", gives, given);
                    d.table = removed("removeKey", d.table, keys, place, true, which);
                    pairs.remove(found);
                    return null;
                }
                if (name.equalsIgnoreCase("associationAt")) {
                    return giveObject("associationAt", gives, given, pairs.get(found));
                }
                if (found < 0) {
                    return giveNil(name, gives, given, givenArea, d.data);
                }
                return giveElement(name, gives, given, givenArea, ((Pair) libraryOf(pairs.get(found))).datum, d.data);
            }
            if (name.equalsIgnoreCase("includesAssociation") || name.equalsIgnoreCase("removeAssociation")) {
                // "Return true if this dictionary includes the association anElement" (cldict0p); "Removes the association anElement" (cldict0y):
                // "includes" and "remove" of ValueSet, by "equal", and so by the key; "remove" of one which is not there raises exception 12.
                Arg e = one(name, arguments);
                long p = pairIn(name, which, the, d, e);
                Found place = keyPlace(name, d, keys, ((Pair) libraryOf(p)).key, which);
                int at = place.row();
                if (name.equalsIgnoreCase("removeAssociation")) {
                    givesNothing("removeAssociation", gives, given);
                    if (at < 0) {
                        throw raised("the " + the + " does not hold an association of the key of " + e.name + " for \"removeAssociation\"");
                    }
                    d.table = removed("removeAssociation", d.table, keys, place, true, which);
                    pairs.remove(at);
                    return null;
                }
                return giveBoolean("includesAssociation", gives, given, at >= 0, "PIC 99 COMP-5");
            }
            throw fail("not supported: the method " + q(name) + " of " + which + " of the class library");
        }

        /** [MF] The capacity of a Dictionary, and the entry in each of its places while they are known, as `Table` of cobaltite-runtime (`hashing`). */
        private static final class Table {
            long capacity;
            /** The index of the entry in each place which is not empty, by the place, counted from 0, or null if they are not known. */
            java.util.TreeMap<Long, Integer> slots = new java.util.TreeMap<>();

            Table(long capacity) {
                this.capacity = capacity;
            }

            Table copy() {
                Table t = new Table(capacity);
                t.slots = slots == null ? null : new java.util.TreeMap<>(slots);
                return t;
            }

            /** "multiply capacity by 7 giving growthLimit, divide 10 into growthLimit, if growthLimit <= numberelements" (dictinry.cbl). */
            boolean isFull(int entries) {
                return capacity * 7 / 10 <= entries;
            }

            void renumber(int row) {
                if (slots != null) {
                    slots.replaceAll((p, r) -> r > row ? r - 1 : r);
                }
            }
        }

        /** [MF] Where "findKey" found a key, as `Found` of cobaltite-runtime: the index of its entry or -1, and the place or null. */
        private record Found(int row, Long slot) {
        }

        /** Whether a key has an "equal" and a "hash" written in COBOL. */
        private static boolean[] ownOf(long key) {
            Object library = all.get((int) key - 1).library;
            if (library instanceof Value v) {
                return new boolean[] {false, hashOf(v.template(), v.bytes()) != null};
            }
            if (library != null) {
                return new boolean[] {false, false};
            }
            return new boolean[] {ownMethod(key, "equal") != null, ownMethod(key, "hash") != null};
        }

        /** [MF] The place where "findKey" starts to look for a key, as `start` of cobaltite-runtime. */
        private static long startOf(long key, long capacity, String by) {
            int hash = libraryOf(key) instanceof Value v ? hashOf(v.template(), v.bytes()) : (Integer) ask(key, "hash", new long[0], TAKES_INTEGER, by);
            if (hash < 0) {
                throw fail("not supported: \"hash\" of " + objectForPeople(key) + " gave back " + hash + " to " + by
                        + ", whose remainder by the capacity, plus 1, is the place where dictinry.cbl looks, which is then not in the table, as no page tells what it does then");
            }
            if (capacity == 0) {
                throw fail("not supported: " + by + " of a capacity of 0, by which dictinry.cbl divides the \"hash\" of the key, as no page tells what it does then");
            }
            return hash % capacity;
        }

        /** [MF] What "equal" sent to {@code receiver} with {@code other} gives back, as `equal_to` of cobaltite-runtime. */
        private static boolean equalTo(String method, long receiver, long other, String by) {
            if (all.get((int) receiver - 1).library != null) {
                return areEqual(method, receiver, other);
            }
            if (ownMethod(receiver, "equal") == null) {
                return receiver == other;
            }
            return (Boolean) ask(receiver, "equal", new long[] {other}, TAKES_FLAG, by);
        }

        /** [MF] Goes through the places from {@code start} until {@code equal} of the entry in one is true, or one is empty. */
        private static Found probe(java.util.TreeMap<Long, Integer> slots, long capacity, long start, String by, java.util.function.IntPredicate equal) {
            long i = start;
            for (long n = 0; n < capacity; n++) {
                Integer r = slots.get(i);
                if (r == null) {
                    return new Found(-1, i);
                }
                if (equal.test(r)) {
                    return new Found(r, i);
                }
                i = (i + 1) % capacity;
            }
            throw fail("not supported: " + by + " which goes round all the " + capacity + " places of its table without an empty one or an equal key, where dictinry.cbl does not stop");
        }

        /** [MF] "findKey" of a Dictionary of object keys, which is not an IdentityDictionary, as `find_key` of cobaltite-runtime. */
        private static Found findKey(String method, Table table, List<Long> keys, long key, String by) {
            boolean hashes = ownOf(key)[1];
            if (table.slots != null && hashes) {
                long at = startOf(key, table.capacity, by);
                return probe(table.slots, table.capacity, at, by, r -> equalTo(method, keys.get(r), key, by));
            }
            if (table.slots != null) {
                for (long k : keys) {
                    String c = ownMethod(k, "equal");
                    if (c != null) {
                        throw fail("not supported: " + q(method) + " of " + by + " with " + objectForPeople(key) + ", which has no \"hash\" written in COBOL, where it holds a key of " + c
                                + ", which has an \"equal\" of its own: which keys \"findKey\" sends \"equal\" to depends on the place where it starts, of a \"hash\" of the class library,"
                                + " for which the places are not kept, as that of Base is the object handle, which no page tells");
                    }
                }
                return new Found(-1, null);
            }
            if (hashes) {
                startOf(key, table.capacity, by);
            }
            for (int r = 0; r < keys.size(); r++) {
                if (equalTo(method, keys.get(r), key, by)) {
                    return new Found(r, null);
                }
            }
            return new Found(-1, null);
        }

        /** [MF] Whether a key may be stored as a new entry, as `storable` of cobaltite-runtime. */
        private static void storable(String method, Table table, List<Long> keys, long key, String by) {
            // Intrinsic data are compared by their bytes, and so the places matter only to what "setkey" of an association does (`keySettable`).
            if (libraryOf(key) instanceof Value) {
                return;
            }
            boolean[] own = ownOf(key);
            String what = objectForPeople(key);
            if (own[0] && !own[1]) {
                throw fail("not supported: " + q(method) + " of " + by + " with " + what + ", which has an \"equal\" of its own but not a \"hash\": that of Base is the object handle (base.cbl),"
                        + " and so which keys \"findKey\" sends \"equal\" to depends on places which no page tells");
            }
            if (table.slots != null && !own[1] && !keys.isEmpty()) {
                throw fail("not supported: " + q(method) + " of " + by + " with " + what + ", which has no \"hash\" written in COBOL, where it holds keys which have one: the place of " + what
                        + " depends on a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells,"
                        + " and so do the keys which \"grow\" and \"removeKey\" send \"equal\" to");
            }
            if (table.slots == null && own[1]) {
                throw fail("not supported: " + q(method) + " of " + by + " with " + what + ", which has a \"hash\" written in COBOL, where it holds keys which do not: their places depend on"
                        + " a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells, and so do the keys which it sends \"equal\" to");
            }
        }

        /** [MF] Whether "setkey" or "setValue" of an association which dictionaries hold may give it this key, as `key_settable` of cobaltite-runtime. */
        private static void keySettable(String method, Pair p, long key) {
            for (Instance i : all) {
                if (!(i.library instanceof Dictionary d) || d.pairs == null || i.isGone || d.pairs.stream().noneMatch(x -> libraryOf(x) == p)) {
                    continue;
                }
                if (d.identity) {
                    throw fail("not supported: " + q(method) + " of an Association which an IdentityDictionary \"ofAssociations\" holds, which then finds it by its new key in the place of"
                            + " the old one, of a hash which idictnry.cbl makes of the object handle or of the bytes of the key, for which the places are not kept");
                }
                if (d.table.slots == null) {
                    throw fail("not supported: " + q(method) + " of an Association which a Dictionary \"ofAssociations\" holds, which then finds it by its new key in the place of the old one,"
                            + " which is not known, as the dictionary holds keys of a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells");
                }
                if (key == 0 || !ownOf(key)[1]) {
                    throw fail("not supported: " + q(method) + " of an Association which a Dictionary \"ofAssociations\" holds with a new key whose \"hash\" is not known, by which \"findKey\""
                            + " would look for it, as that of Base is the object handle, which no page tells");
                }
            }
        }

        /** [MF] The table after a key which "findKey" did not find is stored as the entry at {@code row}, as `stored` of cobaltite-runtime. */
        private static void stored(Table table, Found found, int row) {
            if (table.slots != null && found.slot() != null) {
                table.slots.put(found.slot(), row);
            } else {
                table.slots = null;
            }
        }

        /** [MF] How "add" of the entries again compares a key with the key in a place, as `readded` of cobaltite-runtime. */
        private static boolean readded(String method, boolean ofAssociations, long added, long there, String by) {
            return ofAssociations ? equalTo(method, there, added, by) : equalTo(method, added, there, by);
        }

        /** [MF] "grow" of valueset.cbl and "replaceContentsWith" of dictinry.cbl, as `grown` of cobaltite-runtime. */
        private static Table grown(String method, Table table, List<Long> keys, boolean ofAssociations, String by) {
            Table made = new Table((table.capacity + 5) * 2);
            if (table.slots == null) {
                made.slots = null;
                return made;
            }
            for (int row : table.slots.values()) {
                long key = keys.get(row);
                long at = startOf(key, made.capacity, by);
                Found found = probe(made.slots, made.capacity, at, by, r -> readded(method, ofAssociations, key, keys.get(r), by));
                if (found.row() >= 0) {
                    throw fail("not supported: " + q(method) + " of " + by + ", whose \"grow\" adds its entries again, where \"equal\" said that " + objectForPeople(key) + " and "
                            + objectForPeople(keys.get(found.row())) + ", two keys which it holds, are equal: \"add\" then leaves one out, which no page tells");
                }
                made.slots.put(found.slot(), row);
            }
            return made;
        }

        /** [MF] The table after the entry which "findKey" found is removed: "setEmpty" and "fixCollisionsFrom" of valueset.cbl, as `removed` of cobaltite-runtime. */
        private static Table removed(String method, Table table, List<Long> keys, Found found, boolean ofAssociations, String by) {
            int row = found.row();
            if (table.slots == null || found.slot() == null) {
                if (keys.size() == 1) {
                    return new Table(table.capacity);
                }
                Table t = table.copy();
                t.renumber(row);
                return t;
            }
            long capacity = table.capacity;
            Table t = table.copy();
            long slot = found.slot();
            t.slots.remove(slot);
            long i = (slot + 1) % capacity;
            while (t.slots.get(i) != null) {
                int r = t.slots.get(i);
                long key = keys.get(r);
                long at = startOf(key, capacity, by);
                Found there = probe(t.slots, capacity, at, by, q -> readded(method, ofAssociations, key, keys.get(q), by));
                if (there.row() >= 0 && there.row() != r) {
                    throw fail("not supported: " + q(method) + " of " + by + ", whose \"fixCollisionsFrom\" puts its entries in their places again, where \"equal\" said that "
                            + objectForPeople(key) + " and " + objectForPeople(keys.get(there.row())) + ", two keys which it holds, are equal: it then puts one over the other, which no page tells");
                }
                if (there.row() < 0 && there.slot() != i) {
                    t.slots.put(there.slot(), r);
                    t.slots.remove(i);
                }
                i = (i + 1) % capacity;
                if (i == slot && t.slots.containsKey(i)) {
                    throw fail("not supported: " + q(method) + " of " + by + ", whose \"fixCollisionsFrom\" goes round all its places, where valueset.cbl does not stop");
                }
            }
            t.renumber(row);
            return t;
        }

        /** [MF] The table of "copyEmpty" and "add" of each entry, in the order of the places, as `added_again` of cobaltite-runtime: the copy's rows in {@code rows}. */
        private static Table addedAgain(String method, Table table, List<Long> keys, boolean ofAssociations, String by, List<Integer> rows) {
            List<Integer> order = new ArrayList<>();
            if (table.slots != null) {
                order.addAll(table.slots.values());
            } else {
                for (int r = 0; r < keys.size(); r++) {
                    order.add(r);
                }
            }
            Table copy = new Table(keys.size());
            for (int row : order) {
                long key = keys.get(row);
                List<Long> held = new ArrayList<>();
                for (int r : rows) {
                    held.add(keys.get(r));
                }
                if (copy.isFull(held.size())) {
                    copy = grown(method, copy, held, ofAssociations, by);
                }
                Found found = new Found(-1, null);
                if (copy.slots != null && ownOf(key)[1]) {
                    long at = startOf(key, copy.capacity, by);
                    found = probe(copy.slots, copy.capacity, at, by, r -> readded(method, ofAssociations, key, held.get(r), by));
                }
                if (found.row() >= 0) {
                    throw fail("not supported: " + q(method) + " of " + by
                            + ", where \"equal\" said that two keys which it holds are equal, of which \"add\" of the copy leaves one out, which no page tells");
                }
                storable(method, copy, held, key, by);
                stored(copy, found, rows.size());
                rows.add(row);
            }
            return copy;
        }

        /** [MF] The table of a copy of {@code count} entries by "copyEmpty" of the capacity of {@code size} entries, as `copied` of cobaltite-runtime. */
        private static Table copied(int size, int count) {
            Table table = new Table(size);
            for (int n = 0; n < count; n++) {
                if (table.isFull(n)) {
                    table.capacity = (table.capacity + 5) * 2;
                }
            }
            if (count > 0) {
                table.slots = null;
            }
            return table;
        }

        /** [MF] Where a dictionary finds a key, as `key_place` of cobaltite-runtime. */
        private static Found keyPlace(String method, Dictionary d, List<Long> keys, long key, String by) {
            if (!d.identity && key != 0) {
                return findKey(method, d.table, keys, key, by);
            }
            return new Found(firstOf(keys, key, method, d.identity), null);
        }

        /** [MF] The table of a dictionary after "grow", as `grown_for` of cobaltite-runtime. */
        private static Table grownFor(String method, Dictionary d, List<Long> keys, String by) {
            if (!d.identity) {
                return grown(method, d.table, keys, d.pairs != null, by);
            }
            Table t = d.table.copy();
            t.capacity = (t.capacity + 5) * 2;
            return t;
        }

        /** What `toAnyDictionary` gives back for a message which it does not handle. */
        private static final Object NOT_HANDLED = new Object();

        /** [MF] Why the order of the entries of a Dictionary is not known, as `UNSEEN_ORDER` of cobaltite-runtime, which tells what was checked. */
        private static final String UNSEEN_ORDER = "which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)";

        /** [MF] Whether parts of entries of a Dictionary are all the same, as `all_the_same` of cobaltite-runtime: the same object, null, or data with the same bytes. */
        private static boolean allTheSame(List<Long> parts) {
            for (int i = 1; i < parts.size(); i++) {
                long a = parts.get(0), b = parts.get(i);
                boolean same;
                if (libraryOf(a) instanceof Value x) {
                    same = libraryOf(b) instanceof Value y && java.util.Arrays.equals(x.bytes(), y.bytes());
                } else {
                    same = a == b;
                }
                if (!same) {
                    return false;
                }
            }
            return true;
        }

        /** [MF] What "display" of a key or the data of an entry of a Dictionary shows, as `shown_part` of cobaltite-runtime. */
        private static byte[] shownPart(String method, String which, long part) {
            Object l = libraryOf(part);
            if (part == 0) {
                return "nil".getBytes(java.nio.charset.StandardCharsets.ISO_8859_1);
            }
            if (l instanceof Characters x && !x.undefined) {
                return x.bytes;
            }
            if (l instanceof Value v && v.template().intrinsic() == Intrinsic.PIC_X) {
                return v.bytes();
            }
            throw fail("not supported: " + q(method) + " of " + which
                    + " with a key or data which is not a CharacterArray, a ByteArray, cobolpicx data or null, which display themselves (clchar0k, clbyar0j, clpicx0f, clnill05)");
        }

        /** [MF] What "atOrNil" gives back for a key which a dictionary does not contain: null, or low-values (cldict06, dictinry.cbl), as `give_nil` of cobaltite-runtime. */
        private static Object giveNil(String name, int gives, String given, Area givenArea, Template data) {
            if (data == null) {
                return giveObject(name, gives, given, 0);
            }
            long low = madeLibrary(new Value(data, new byte[data.size()]), false);
            try {
                return giveElement(name, gives, given, givenArea, low, data);
            } finally {
                forget(low);
            }
        }

        /** [MF] Each key of a Dictionary of either kind, and its data. */
        private static long[][] rowsOf(Dictionary d) {
            if (d.pairs == null) {
                long[][] rows = new long[d.entries.size()][];
                for (int i = 0; i < rows.length; i++) {
                    rows[i] = new long[] {d.entries.get(i).key, d.entries.get(i).data};
                }
                return rows;
            }
            long[][] rows = new long[d.pairs.size()][];
            for (int i = 0; i < rows.length; i++) {
                Pair p = (Pair) libraryOf(d.pairs.get(i));
                rows[i] = new long[] {p.key, p.datum};
            }
            return rows;
        }

        /** [MF] A dictionary of the same kind and templates, with these entries or associations, as `like` in `to_any_dictionary` of cobaltite-runtime. */
        private static Dictionary like(Dictionary d, List<Entry> entries, List<Long> pairs, Table table) {
            Dictionary made = new Dictionary(d.identity, d.keys, d.data, d.pairs != null, table);
            if (d.pairs != null) {
                made.pairs.addAll(pairs);
            } else {
                for (Entry e : entries) {
                    made.entries.add(new Entry(e.key, e.data));
                }
            }
            return made;
        }

        /**
         * [MF] The messages to a Dictionary or IdentityDictionary which both kinds understand alike, as `to_any_dictionary` of cobaltite-runtime
         * and dictinry.cbl of Personal COBOL 1.1 where the pages do not tell; NOT_HANDLED for another.
         */
        private static Object toAnyDictionary(Instance object, Dictionary d, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            String the = d.identity ? "IdentityDictionary" : "Dictionary";
            String which = (d.identity ? "an " : "a ") + the + (d.pairs != null ? " \"ofAssociations\"" : "");
            long[][] rows = rowsOf(d);
            if (name.equalsIgnoreCase("includes") || name.equalsIgnoreCase("occurrencesOf")) {
                // (cldict0i, cldict0q): of the data, by "equal" for either kind; idictnry.cbl does not change them.
                long value = partIn(name, one(name, arguments), d.data);
                int count = 0;
                for (long[] r : rows) {
                    if (areEqualUnordered(name, r[1], value, null)) {
                        count++;
                    }
                }
                if (value != 0) {
                    forget(value);
                }
                return name.equalsIgnoreCase("includes")
                        ? giveBoolean("includes", gives, given, count > 0, "PIC 99 COMP-5")
                        : giveInteger("occurrencesOf", gives, given, count);
            }
            if (name.equalsIgnoreCase("display") || name.equalsIgnoreCase("displayKeysAndData")) {
                // (clcoll0i, clcoll0j; collectn.cbl and dictinry.cbl of Personal COBOL 1.1): "(", the data, or the key, "->" and the data, each by its
                // "display", and a space, of each entry, then ")". The entries come in their order (UNSEEN_ORDER), so only where it cannot be seen: of
                // one entry or none, or of entries which all show the same.
                noArguments(name, arguments);
                givesNothing(name, gives, given);
                List<byte[]> pieces = new ArrayList<>();
                for (long[] r : rows) {
                    java.io.ByteArrayOutputStream piece = new java.io.ByteArrayOutputStream();
                    if (name.equalsIgnoreCase("displayKeysAndData")) {
                        piece.writeBytes(shownPart(name, which, r[0]));
                        piece.writeBytes(new byte[] {'-', '>'});
                    }
                    piece.writeBytes(shownPart(name, which, r[1]));
                    piece.write(' ');
                    pieces.add(piece.toByteArray());
                }
                for (byte[] p : pieces) {
                    if (!java.util.Arrays.equals(p, pieces.get(0))) {
                        throw fail("not supported: " + q(name) + " of " + which + " of entries which do not all show the same, as it shows them in the order of the entries, "
                                + UNSEEN_ORDER);
                    }
                }
                java.io.ByteArrayOutputStream shown = new java.io.ByteArrayOutputStream();
                shown.write('(');
                for (byte[] p : pieces) {
                    shown.writeBytes(p);
                }
                shown.write(')');
                System.out.print(textOf(shown.toByteArray()));
                return null;
            }
            if (name.equalsIgnoreCase("keyAtData") || name.equalsIgnoreCase("keyAtDataByIdentity")) {
                // (cldict0k, cldict0o)
                Arg value = one(name, arguments);
                boolean byIdentity = name.equalsIgnoreCase("keyAtDataByIdentity");
                if (byIdentity && d.data != null) {
                    throw fail("not supported: \"keyAtDataByIdentity\" of " + which
                            + " whose data are intrinsic data, which have no object references to compare, as its page does not tell how it compares them");
                }
                long v = partIn(name, value, d.data);
                List<Long> found = new ArrayList<>();
                for (long[] r : rows) {
                    if (byIdentity ? r[1] == v : areEqualUnordered(name, r[1], v, null)) {
                        found.add(r[0]);
                    }
                }
                if (v != 0) {
                    forget(v);
                }
                if (found.isEmpty()) {
                    throw raised("the " + the + " does not contain " + value.name + " for " + q(name));
                }
                if (found.size() > 1) {
                    throw fail("not supported: " + q(name) + " of " + which + " which holds " + value.name
                            + " more than once, as which is the first occurrence depends on the order of its entries, " + UNSEEN_ORDER + ", and their keys are never the same");
                }
                return giveElement(name, gives, given, givenArea, found.get(0), d.keys);
            }
            if (name.equalsIgnoreCase("remove")) {
                // (cldict0x): "shouldNotImplement", exception 16.
                one("remove", arguments);
                throw raised(the + " should not implement \"remove\"");
            }
            if (name.equalsIgnoreCase("grow")) {
                // (cldict14): what it holds does not change, but its table does, of whose keys it sends "hash" and "equal" to those which have them.
                noArguments("grow", arguments);
                givesNothing("grow", gives, given);
                List<Long> keys = new ArrayList<>();
                for (long[] r : rows) {
                    keys.add(r[0]);
                }
                d.table = grownFor("grow", d, keys, which);
                return null;
            }
            if (name.equalsIgnoreCase("copy") || name.equalsIgnoreCase("basicCopy") || name.equalsIgnoreCase("deepCopy")) {
                // (cldict0a, cldict08, cldict0d): of one "ofAssociations" "deepCopy" holds a "copy" of each association (collectn.cbl).
                // "add" adds them to "copyEmpty" of it in the order of the places of its table (dictinry.cbl).
                noArguments(name, arguments);
                List<Long> pairs = d.pairs;
                Table table = d.table.copy();
                if (pairs != null && name.equalsIgnoreCase("deepCopy")) {
                    List<Integer> order = new ArrayList<>();
                    if (!d.identity) {
                        List<Long> keys = new ArrayList<>();
                        for (long[] r : rows) {
                            keys.add(r[0]);
                        }
                        table = addedAgain("deepCopy", d.table, keys, true, which, order);
                    } else {
                        table = copied(pairs.size(), pairs.size());
                        for (int r = 0; r < pairs.size(); r++) {
                            order.add(r);
                        }
                    }
                    pairs = new ArrayList<>();
                    for (int r : order) {
                        Pair o = (Pair) libraryOf(d.pairs.get(r));
                        pairs.add(madeLibrary(new Pair(o.keys, o.data, o.key, o.datum), false));
                    }
                }
                return giveObject(name, gives, given, madeLibrary(like(d, d.entries, pairs, table), false));
            }
            if (name.equalsIgnoreCase("copyEmptyWithSize")) {
                // (cldict0b)
                int n = sizeIn(name, one(name, arguments));
                return giveObject(name, gives, given, madeLibrary(like(d, List.of(), List.of(), new Table(n)), false));
            }
            if (name.equalsIgnoreCase("keys")) {
                // (cldict0l): a ValueSet of the size of the dictionary, to which dictinry.cbl adds each key.
                noArguments("keys", arguments);
                // In the order of the places of the dictionary, as "keysDo" goes through them, as `to_any_dictionary` of cobaltite-runtime.
                List<Long> keys = new ArrayList<>();
                if (d.table.slots != null) {
                    for (int r : d.table.slots.values()) {
                        keys.add(rows[r][0]);
                    }
                } else {
                    for (long[] r : rows) {
                        keys.add(r[0]);
                    }
                }
                return giveObject("keys", gives, given, madeLibrary(setOf("keys", false, d.keys, rows.length, keys), false));
            }
            if (name.equalsIgnoreCase("data") || name.equalsIgnoreCase("associations")) {
                // (cldict0c, cldict03): in the order of the entries, which no page tells (UNSEEN_ORDER), and so only where it cannot be seen: of one
                // entry or none, or "data" of entries whose data are all the same. The associations of entries are never the same.
                noArguments(name, arguments);
                List<Long> parts = new ArrayList<>();
                for (long[] r : rows) {
                    parts.add(r[1]);
                }
                if (rows.length > 1 && (name.equalsIgnoreCase("associations") || !allTheSame(parts))) {
                    String what = name.equalsIgnoreCase("data") ? " whose data are not all the same" : "";
                    throw fail("not supported: " + q(name) + " of " + which + " of more than one entry" + what
                            + ", as the order of the elements of the OrderedCollection would be that of the entries, " + UNSEEN_ORDER);
                }
                List<Long> elements = new ArrayList<>();
                Template values;
                if (name.equalsIgnoreCase("data")) {
                    for (long[] r : rows) {
                        if (r[1] == 0) {
                            throw fail("not supported: \"data\" of " + which + " whose data is null, as an OrderedCollection holds no null element");
                        }
                        elements.add(r[1]);
                    }
                    values = d.data;
                } else {
                    if (d.pairs == null) {
                        throw fail("not supported: \"associations\" of " + which + " \"ofValues\", which holds no instances of Association: dictinry.cbl makes an"
                                + " OrderedCollection of values of the template of the associations, whose elements no page tells how to read");
                    }
                    elements.addAll(d.pairs);
                    values = null;
                }
                return giveObject(name, gives, given, madeLibrary(new Ordered(elements, rows.length, values), false));
            }
            if (name.equalsIgnoreCase("deepFinalizeWithDepth")) {
                // (cldict0g, clcoll0m, deepfinalize of dictinry.cbl)
                Arg depthArg = one(name, arguments);
                Long depth = wordIn(depthArg);
                if (depth == null) {
                    throw fail("the method \"deepFinalizeWithDepth\" takes a depth in PIC 9(9) COMP-5, but " + depthArg.name + " is not described so");
                }
                if (depth < 1) {
                    throw fail("not supported: \"deepFinalizeWithDepth\" of a depth of " + depth + ", as the page tells what depths 1 and 2 do (clcoll0m)");
                }
                List<Long> elements = new ArrayList<>();
                if (d.pairs != null) {
                    elements.addAll(d.pairs);
                } else {
                    for (long[] r : rows) {
                        if (d.keys == null && r[0] != 0) {
                            elements.add(r[0]);
                        }
                        if (d.data == null && r[1] != 0) {
                            elements.add(r[1]);
                        }
                    }
                }
                long self = all.indexOf(object) + 1;
                for (int i = 0; i < elements.size(); i++) {
                    long e = elements.get(i);
                    if (elements.subList(0, i).contains(e) || e == self) {
                        throw fail("not supported: \"deepFinalizeWithDepth\" of " + which + " which holds an object more than once, or itself, as it would be finalized twice");
                    }
                    if (depth > 1 && isCollection(e)) {
                        throw fail("not supported: \"deepFinalizeWithDepth\" of a depth of " + depth + " of " + which
                                + " which holds a collection, whose elements it would deepFinalize too (clcoll0m)");
                    }
                    String c = ownMethod(e, "finalize");
                    if (c != null) {
                        throw fail("not supported: \"deepFinalizeWithDepth\" of " + which + " which holds an object of " + c
                                + ", which has a method \"finalize\" of its own: methods written in COBOL are not executed from the class library");
                    }
                }
                for (long e : elements) {
                    destroy(all.get((int) e - 1));
                }
                destroy(object);
                return giveObject(name, gives, given, 0);
            }
            if (name.equalsIgnoreCase("removeAllAssociations")) {
                return removeAllAssociations(object, d, arguments, gives, given);
            }
            if (name.equalsIgnoreCase("size") || name.equalsIgnoreCase("isEmpty")) {
                // (clbagg0d, clcoll0s)
                noArguments(name, arguments);
                return name.equalsIgnoreCase("size")
                        ? giveInteger("size", gives, given, rows.length)
                        : giveBoolean("isEmpty", gives, given, rows.length == 0, "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("finalize")) {
                // "If this dictionary was created via ofAssocaitions then all the associations are destroyed first" (cldict0h, clcoll0n).
                noArguments("finalize", arguments);
                if (d.pairs != null) {
                    for (long p : d.pairs) {
                        destroy(all.get((int) p - 1));
                    }
                }
                destroy(object);
                return giveObject("finalize", gives, given, 0);
            }
            return NOT_HANDLED;
        }

        /** [MF] "removeAllAssociations" (cldict10), as `remove_all_associations` of cobaltite-runtime. */
        private static Object removeAllAssociations(Instance object, Dictionary d, Arg[] arguments, int gives, String given) {
            String name = "removeAllAssociations";
            Arg other = one(name, arguments);
            givesNothing(name, gives, given);
            long o = objectOf(name, other);
            if (!(libraryOf(o) instanceof Dictionary theirs)) {
                throw fail("not supported: " + q(name) + " with " + other.name + ", which is not a Dictionary or IdentityDictionary, which \"must respond to associationsDo\" (cldict10)");
            }
            if (theirs == d) {
                throw fail("not supported: " + q(name)
                        + " of a dictionary with itself, as dictinry.cbl goes through the dictionary while it removes its associations, by an order of its entries which no page tells");
            }
            if (d.pairs == null && theirs.pairs == null && java.util.Objects.equals(d.keys, theirs.keys) && java.util.Objects.equals(d.data, theirs.data)) {
                throw fail("not supported: " + q(name) + " of a dictionary \"ofValues\" with another one \"ofValues\", as whether they are compatible depends on whether"
                        + " they were made with the same class of Association, which is not kept");
            }
            if (d.pairs == null || theirs.pairs == null) {
                throw raised("the collections of " + q(name) + " are incompatible");
            }
            List<Long> pairs = new ArrayList<>(d.pairs);
            for (long[] r : rowsOf(theirs)) {
                int at = -1;
                for (int i = 0; i < pairs.size(); i++) {
                    if (equal(name, d.identity, ((Pair) libraryOf(pairs.get(i))).key, r[0])) {
                        at = i;
                        break;
                    }
                }
                if (at < 0) {
                    throw raised("the dictionary does not hold an association of " + other.name + " for " + q(name));
                }
                pairs.remove(at);
            }
            d.pairs.clear();
            d.pairs.addAll(pairs);
            // Keys with methods written in COBOL are not compared here (`areEqual`), and so the places of the others are not known, but of none.
            Table table = new Table(d.table.capacity);
            if (!pairs.isEmpty()) {
                table.slots = null;
            }
            d.table = table;
            return null;
        }

        /** [MF] A message to the class SymbolTable (clsymb04), as `to_symbol_tables` of cobaltite-runtime. */
        private static Object toSymbolTables(String name, int gives, String given, Arg[] arguments) {
            if (!name.equalsIgnoreCase("new")) {
                throw fail("not supported: the method " + q(name) + " of the class SymbolTable, as its pages tell only of \"new\" (clsymb04), and not what keys and data a SymbolTable which "
                        + q(name) + " makes holds, in Server Express 2.0, 4.0 SP2 and 5.1 alike, of whose file symbtab.cbl Personal COBOL 1.1 has no source");
            }
            noArguments("new", arguments);
            return giveObject("new", gives, given, madeLibrary(new Names(false), false));
        }

        /** [MF] The key of an argument of a method of the SystemDictionary or a SymbolTable, as `key_of` in `to_names` of cobaltite-runtime. */
        private static byte[] nameKey(boolean system, String m, Arg argument) {
            String c = system ? "SystemDictionary" : "SymbolTable";
            if (argument.isObject()) {
                throw fail("the method " + q(m) + " of " + c + " takes a key of characters, but " + argument.name + " is an object reference");
            }
            byte[] bytes = argument.bytes();
            boolean ended = !system || m.equalsIgnoreCase("atz") || m.equalsIgnoreCase("atzPut") || m.equalsIgnoreCase("removeKeyz");
            byte[] key;
            if (!ended) {
                if (bytes.length < 32) {
                    throw fail("the method " + q(m) + " of the SystemDictionary takes a key of 32 characters, but " + argument.name + " has " + bytes.length
                            + ", so it would read what is after it");
                }
                key = java.util.Arrays.copyOf(bytes, 32);
            } else {
                int most = system ? 33 : 32;
                int length = -1;
                for (int i = 0; i < Math.min(most, bytes.length); i++) {
                    if (bytes[i] == 0) {
                        length = i;
                        break;
                    }
                }
                if (length < 0) {
                    if (bytes.length < most) {
                        throw fail("the method " + q(m) + " of " + c + " takes a null-terminated key, but " + argument.name + " has no null in its " + bytes.length
                                + " characters, so it would read what is after it");
                    }
                    if (system) {
                        throw fail("not supported: " + q(m) + " of the SystemDictionary with " + argument.name
                                + ", which has no null in its first 33 characters, as a key \"can be a maximum of 32 bytes excluding the null character\" (clsyst03)");
                    }
                    length = 32;
                }
                if (system && length == 0) {
                    throw fail("not supported: " + q(m) + " of the SystemDictionary with " + argument.name
                            + ", whose key is empty, as systemd.cbl of Personal COBOL 1.1 then moves a reference modification of length zero, which is undefined");
                }
                if (!system && length > 0 && bytes[length - 1] == ' ') {
                    throw fail("not supported: " + q(m) + " of a SymbolTable with " + argument.name
                            + ", whose key ends with a space, as the pages do not tell whether it is the same key as that without the spaces (clsymb01, clsymb02)");
                }
                key = java.util.Arrays.copyOf(bytes, system ? 32 : length);
                for (int i = length; i < key.length; i++) {
                    key[i] = ' ';
                }
            }
            if (system && key[0] == 'M' && key[1] == 'F' && key[2] == 'C' && key[3] == 'L') {
                throw fail("not supported: " + q(m) + " of the SystemDictionary with a key which begins with \"MFCL\", as \"all class library keys are prefixed by the letters"
                        + " \"MFCL\"\" (clsyst00), and the class library keeps none of its own here");
            }
            return key;
        }

        /** [MF] A message to the SystemDictionary or a SymbolTable (clsyst00, clsymb00), as `to_names` of cobaltite-runtime. */
        private static Object toNames(Instance object, Names n, String name, int gives, String given, Arg[] arguments) {
            boolean system = n.system;
            if (system && name.equalsIgnoreCase("new")) {
                // (clsyst06): "shouldNotImplement", exception 16.
                throw raised("the SystemDictionary should not implement \"new\"");
            }
            boolean gets = system ? name.equalsIgnoreCase("at") || name.equalsIgnoreCase("atz") : name.equalsIgnoreCase("atOrNil");
            boolean puts = name.equalsIgnoreCase("atPut") || system && name.equalsIgnoreCase("atzPut");
            boolean removes = system && (name.equalsIgnoreCase("removeKey") || name.equalsIgnoreCase("removeKeyz"));
            if (gets || removes) {
                // (clsyst01, clsyst03, clsymb01; clsyst07, clsyst08)
                Arg key = one(name, arguments);
                if (removes) {
                    givesNothing(name, gives, given);
                }
                int at = indexOfName(n, nameKey(system, name, key));
                if (removes) {
                    if (at >= 0) {
                        n.keys.remove(at);
                        n.values.remove(at);
                    }
                    return null;
                }
                return giveObject(name, gives, given, at >= 0 ? n.values.get(at) : 0);
            }
            if (puts) {
                // (clsyst02, clsyst04, clsymb02)
                if (arguments.length != 2) {
                    throw fail("the method " + q(name) + " has two parameters");
                }
                givesNothing(name, gives, given);
                byte[] key = nameKey(system, name, arguments[0]);
                long value = objectOf(name, arguments[1]);
                int at = indexOfName(n, key);
                if (at >= 0) {
                    n.values.set(at, value);
                } else {
                    n.keys.add(key);
                    n.values.add(value);
                }
                return null;
            }
            if (!system && (name.equalsIgnoreCase("size") || name.equalsIgnoreCase("isEmpty") || name.equalsIgnoreCase("finalize"))) {
                noArguments(name, arguments);
                if (name.equalsIgnoreCase("finalize")) {
                    destroy(object);
                    return giveObject("finalize", gives, given, 0);
                }
                return name.equalsIgnoreCase("size")
                        ? giveInteger("size", gives, given, n.keys.size())
                        : giveBoolean("isEmpty", gives, given, n.keys.isEmpty(), "PIC 99 COMP-5");
            }
            if (system) {
                throw fail("not supported: the method " + q(name) + " of the SystemDictionary of the class library");
            }
            throw fail("not supported: the method " + q(name) + " of a SymbolTable, as its pages tell only of \"atPut\" and \"atOrNil\" of its keys, null-terminated strings"
                    + " (clsymb01, clsymb02), and not what its other methods do with them, in Server Express 2.0, 4.0 SP2 and 5.1 alike, of whose file symbtab.cbl Personal COBOL 1.1 has no source");
        }

        private static int indexOfName(Names n, byte[] key) {
            for (int i = 0; i < n.keys.size(); i++) {
                if (java.util.Arrays.equals(n.keys.get(i), key)) {
                    return i;
                }
            }
            return -1;
        }

        /** [MF] "This new dictionary will actually store instances of assocTemplate" (cldict0r). */
        private static long pairIn(String method, String which, String the, Dictionary d, Arg argument) {
            long p = objectOf(method, argument);
            if (libraryOf(p) instanceof Pair pair && java.util.Objects.equals(pair.keys, d.keys) && java.util.Objects.equals(pair.data, d.data)) {
                return p;
            }
            throw fail("not supported: " + q(method) + " of " + which + " with " + argument.name + ", which is not an instance of the Association template of the "
                    + the + ", as the pages do not tell what it does then");
        }

        /** [MF] What a collection is made for, "ofReferences" or "ofValues" of a template, and its size. */
        private record Made(Template values, int size) {
        }

        private static Made madeFor(String which, Arg[] arguments, String name) {
            if (name.equalsIgnoreCase("ofReferences")) {
                if (arguments.length != 1) {
                    throw fail("the method \"ofReferences\" has one parameter");
                }
                return new Made(null, sizeIn("ofReferences", arguments[0]));
            }
            if (name.equalsIgnoreCase("ofValues")) {
                if (arguments.length != 2) {
                    throw fail("the method \"ofValues\" has two parameters");
                }
                Template t = templateOf("ofValues", which, arguments[0]);
                return new Made(t, sizeIn("ofValues", arguments[1]));
            }
            throw fail("not supported: the method " + q(name) + " of the class " + which + " of the class library");
        }

        /** [MF] "ofReferences" (clbagg0a) or "ofValues" (clbagg0b) of Bag. */
        private static Object toBags(String name, int gives, String given, Arg[] arguments) {
            Made made = madeFor("Bag", arguments, name);
            return giveObject(name, gives, given, madeLibrary(new Bag(made.values(), made.size()), false));
        }

        /** [MF] A message to a Bag (clbagg00), as `to_bag` of cobaltite-runtime. */
        /** [MF] The names of the methods which {@code converts} executes, as `CONVERTING` of cobaltite-runtime. */
        private static final List<String> CONVERTING = List.of("asArray", "asBag", "asValueSet", "asIdentitySet", "asOrderedCollection", "isCompatible",
                "addAll", "removeAll", "indexOf", "containsCharacters", "isIndexed", "display", "AsSeparatedString", "As0ASeparatedString");

        /**
         * [MF] The methods of Collection which Bag, ValueSet, IdentitySet, Array, OrderedCollection and SortedCollection inherit, as
         * `converts` of cobaltite-runtime; {@code NOT_CONVERTED} if it is another method.
         */
        private static Object converts(Object library, String name, int gives, String given, Arg[] arguments) {
            boolean known = false;
            for (String m : CONVERTING) {
                known |= m.equalsIgnoreCase(name);
            }
            // A Bag is not indexed (clbagg08).
            if (!known || (name.equalsIgnoreCase("isIndexed") && library instanceof Bag)) {
                return NOT_CONVERTED;
            }
            List<Long> elements;
            Template values;
            String which;
            String the;
            boolean isOrdered;
            if (library instanceof Bag b) {
                elements = b.elements();
                values = b.values;
                which = "a Bag";
                the = "the Bag";
                isOrdered = false;
            } else if (library instanceof ValueSet s) {
                elements = s.elements;
                values = s.values;
                which = s.identity ? "an IdentitySet" : "a ValueSet";
                the = s.identity ? "the IdentitySet" : "the ValueSet";
                isOrdered = false;
            } else if (library instanceof ArrayOf a) {
                elements = a.elements;
                values = a.values;
                which = "an Array";
                the = "the Array";
                isOrdered = true;
            } else {
                Ordered o = (Ordered) library;
                elements = o.elements;
                values = o.values;
                which = o.sorted != null ? "a SortedCollection" : "an OrderedCollection";
                the = o.sorted != null ? "the SortedCollection" : "the OrderedCollection";
                isOrdered = true;
            }
            java.util.function.Supplier<List<Long>> stored = () -> {
                if (elements.contains(0L)) {
                    throw fail("not supported: " + q(name)
                            + " of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds");
                }
                return new ArrayList<>(elements);
            };
            String unordered = "not supported: " + q(name) + " of " + which
                    + ", which \"stores non-ordered elements\" (clbagg00, clvalu00), as no page tells in which order it gives them";
            if (name.equalsIgnoreCase("asBag") || name.equalsIgnoreCase("asValueSet") || name.equalsIgnoreCase("asIdentitySet")) {
                // (clcoll04, clcoll08, clcoll05)
                noArguments(name, arguments);
                List<Long> all = stored.get();
                Object made;
                if (name.equalsIgnoreCase("asBag")) {
                    // "withAll" of collectn.cbl: a Bag of the size of this collection, to which "addAll" sends "add" with each element.
                    made = bagOf(name, values, all.size(), all);
                } else {
                    boolean identity = name.equalsIgnoreCase("asIdentitySet");
                    if (identity && values != null) {
                        throw fail("not supported: \"asIdentitySet\" of " + which
                                + " \"ofValues\", as an IdentitySet of intrinsic data has no object references to compare, and the class library reference does not tell how it compares them");
                    }
                    made = setOf(name, identity, values, all.size(), all);
                }
                return giveObject(name, gives, given, madeLibrary(made, false));
            }
            if (name.equalsIgnoreCase("asArray") || name.equalsIgnoreCase("asOrderedCollection")) {
                // (clcoll03, clcoll12; array.cbl of Personal COBOL 1.1); with one element or none
                // there is no order to choose.
                noArguments(name, arguments);
                if (!isOrdered && elements.size() > 1) {
                    throw fail(unordered);
                }
                Object made = name.equalsIgnoreCase("asArray") ? new ArrayOf(new ArrayList<>(elements), values)
                        : new Ordered(stored.get(), elements.size(), values);
                return giveObject(name, gives, given, madeLibrary(made, false));
            }
            if (name.equalsIgnoreCase("isCompatible")) {
                // (clcoll0r; collectn.cbl of Personal COBOL 1.1)
                Arg c = one(name, arguments);
                long o = objectOf(name, c);
                Object l = o == 0 ? null : libraryOf(o);
                Template other;
                if (l instanceof Bag b) {
                    other = b.values;
                } else if (l instanceof ValueSet s) {
                    other = s.values;
                } else if (l instanceof ArrayOf a) {
                    other = a.values;
                } else if (l instanceof Ordered x) {
                    other = x.values;
                } else {
                    throw fail("not supported: \"isCompatible\" of " + which + " with " + c.name
                            + ", which is not a Bag, ValueSet, IdentitySet, Array, OrderedCollection or SortedCollection, as the class library reference does not tell what the template of another object is");
                }
                return giveBoolean(name, gives, given, java.util.Objects.equals(other, values), "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("addAll") || name.equalsIgnoreCase("removeAll")) {
                // (clcoll02, clcoll0y, cldyar02; collectn.cbl of Personal COBOL 1.1, clarrd01, clseqn0v)
                Arg c = one(name, arguments);
                givesNothing(name, gives, given);
                boolean isAdd = name.equalsIgnoreCase("addAll");
                List<Long> members;
                if (library instanceof Ordered) {
                    members = sequenceIn(name, which, c, values);
                    if (members == null) {
                        throw fail("not supported: " + q(name) + " of " + which + " with " + c.name
                                + ", which is not an Array, OrderedCollection or SortedCollection, as no page tells in which order it gives its elements");
                    }
                } else {
                    members = new ArrayList<>(membersForSet(name, which, c, values).members());
                }
                if (library instanceof ArrayOf) {
                    if (!members.isEmpty() && isAdd) {
                        throw raised("elements cannot be added to an Array with \"add\", which \"addAll\" sends");
                    }
                    if (!members.isEmpty()) {
                        throw raised("elements cannot be removed from Sequenced collections, with \"remove\", which \"removeAll\" sends");
                    }
                    return null;
                }
                // Each element with "add" or "remove", as `converts` of cobaltite-runtime: of a Bag and a ValueSet by their places (bag.cbl, valueset.cbl).
                if (library instanceof ValueSet s) {
                    String by = s.identity ? "an IdentitySet" : "a ValueSet";
                    for (long m : members) {
                        if (isAdd) {
                            setInsert(name, s, m, by);
                            continue;
                        }
                        Found found = setFind(name, s, m, by);
                        if (found.row() < 0) {
                            throw raised(the + " does not have an element of " + c.name + " for \"remove\", which \"removeAll\" sends");
                        }
                        setRemove(name, s, found, by);
                    }
                } else if (library instanceof Bag b) {
                    for (long m : members) {
                        if (isAdd) {
                            bagAdd(name, b, m, 1, "a Bag");
                        } else if (!bagRemove(name, b, m, "a Bag")) {
                            throw fail("not supported: \"removeAll\" of a Bag which does not have an element of " + c.name
                                    + ", as the class library reference does not tell what \"remove\" does then");
                        }
                    }
                } else if (isAdd) {
                    elements.addAll(members);
                } else {
                    for (long m : members) {
                        int i = positionOf(name, elements, m, values);
                        if (i < 0) {
                            throw raised(the + " does not have an element of " + c.name + " for \"remove\", which \"removeAll\" sends");
                        }
                        elements.remove(i);
                    }
                }
                return null;
            }
            if (name.equalsIgnoreCase("indexOf")) {
                // (clcoll0q; collectn.cbl of Personal COBOL 1.1, clseqn0h)
                Arg e = one(name, arguments);
                if (!isOrdered) {
                    throw fail("not supported: \"indexOf\" of " + which
                            + ", which has no index positions, and does not understand \"firstIndexOf\", which collectn.cbl of Personal COBOL 1.1 sends");
                }
                List<Long> all = stored.get();
                long o = elementIn(name, which, e, values);
                int found = positionOf(name, all, o, values);
                forget(o);
                return giveWord(name, gives, given, found + 1);
            }
            if (name.equalsIgnoreCase("containsCharacters")) {
                // (clcoll0c; collectn.cbl of Personal COBOL 1.1)
                noArguments(name, arguments);
                if (values != null && values.intrinsic() == Intrinsic.PIC_X) {
                    return giveBoolean(name, gives, given, true, "PIC 99 COMP-5");
                }
                if (values != null) {
                    String t = values.intrinsic().className;
                    throw fail("not supported: \"containsCharacters\" of " + which + " \"ofValues\" of " + t
                            + ", which collectn.cbl of Personal COBOL 1.1 asks the template, and no page tells what " + t + " gives back");
                }
                throw fail("not supported: \"containsCharacters\" of " + which + " \"ofReferences\", which has no template, which collectn.cbl of Personal COBOL 1.1 asks");
            }
            if (name.equalsIgnoreCase("isIndexed")) {
                // (clcoll0t; collectn.cbl and bag.cbl of Personal COBOL 1.1, clbagg08)
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, true, "PIC 9 COMP-5");
            }
            if (name.equalsIgnoreCase("display")) {
                // (clcoll0i; collectn.cbl of Personal COBOL 1.1)
                noArguments(name, arguments);
                givesNothing(name, gives, given);
                if (!isOrdered) {
                    throw fail(unordered);
                }
                java.io.ByteArrayOutputStream shown = new java.io.ByteArrayOutputStream();
                shown.write('(');
                for (long e : stored.get()) {
                    Object l = libraryOf(e);
                    if (l instanceof Characters x && !x.undefined) {
                        shown.writeBytes(x.bytes);
                    } else if (l instanceof Value v && v.template().intrinsic() == Intrinsic.PIC_X) {
                        shown.writeBytes(v.bytes());
                    } else {
                        throw fail("not supported: \"display\" of " + which
                                + " with an element which is not a CharacterArray, a ByteArray or cobolpicx data, which display themselves (clchar0k, clbyar0j, clpicx0f)");
                    }
                    shown.write(' ');
                }
                shown.write(')');
                System.out.print(textOf(shown.toByteArray()));
                return null;
            }
            // "AsSeparatedString" and "As0ASeparatedString" (clcoll06, clcoll0z; collectn.cbl of Personal COBOL 1.1)
            byte[] separator;
            if (name.equalsIgnoreCase("As0ASeparatedString")) {
                noArguments(name, arguments);
                separator = new byte[] {0x0A};
            } else {
                Arg s = one(name, arguments);
                long o = objectOf(name, s);
                if (o != 0 && libraryOf(o) instanceof Characters x && !x.isBytes && !x.undefined) {
                    separator = x.bytes;
                } else {
                    throw fail("not supported: \"AsSeparatedString\" with " + s.name + ", which is not a CharacterArray, as clcoll06 tells of no other");
                }
            }
            if (!isOrdered) {
                throw fail(unordered);
            }
            List<Long> all = stored.get();
            if (all.isEmpty()) {
                throw fail("not supported: " + q(name) + " of " + which + " which is empty, as its page does not tell what it gives back then");
            }
            java.io.ByteArrayOutputStream made = new java.io.ByteArrayOutputStream();
            for (int k = 0; k < all.size(); k++) {
                if (libraryOf(all.get(k)) instanceof Characters x && !x.isBytes && !x.undefined) {
                    made.writeBytes(x.bytes);
                } else {
                    throw fail("not supported: " + q(name) + " of " + which
                            + " with an element which is not a CharacterArray: \"Each element must be an instance of CharacterArray\" (clcoll0z)");
                }
                if (k + 1 < all.size()) {
                    made.writeBytes(separator);
                }
            }
            return giveObject(name, gives, given, newCharacters(made.toByteArray(), false));
        }

        /** What {@code converts} gives back for another method. */
        private static final Object NOT_CONVERTED = new Object();

        private static Object toBag(Instance object, Bag b, String name, int gives, String given, Arg[] arguments) {
            Object converted = converts(b, name, gives, given, arguments);
            if (converted != NOT_CONVERTED) {
                return converted;
            }
            boolean isAdd = name.equalsIgnoreCase("add");
            if (isAdd || name.equalsIgnoreCase("addwithOccurrences")) {
                // "Add anElement to this bag" (clbagg01); "Add anElement lnkOccurs times to this bag" (clbagg02).
                Arg e;
                int times;
                if (isAdd && arguments.length == 1) {
                    e = arguments[0];
                    times = 1;
                } else if (!isAdd && arguments.length == 2) {
                    e = arguments[0];
                    times = sizeIn("addwithOccurrences", arguments[1]);
                } else {
                    throw fail("the method " + q(name) + " has " + (isAdd ? "one" : "two") + " parameters");
                }
                if (gives != GIVES_NOTHING) {
                    throw fail("the method " + q(name) + " gives nothing back, but INVOKE has " + given + " after RETURNING");
                }
                long o = elementIn(name, "a Bag", e, b.values);
                // "includesKey", then "associationAt" or "add" of the Dictionary which it holds (bag.cbl), as `bag_add` of cobaltite-runtime.
                int before = b.keys.size();
                bagAdd(name, b, o, times, "a Bag");
                if (b.keys.size() == before) {
                    forget(o);
                }
                return null;
            }
            if (name.equalsIgnoreCase("includes") || name.equalsIgnoreCase("occurrencesOf")) {
                // "Return true if this bag contains anElement" (clbagg07); "Return the number of occurrences" (clbagg09).
                // "includesKey" of the Dictionary which it holds, and for the number "at", which looks for it again (bag.cbl).
                long o = elementIn(name, "a Bag", one(name, arguments), b.values);
                int r = findKey(name, b.table, b.keys, o, "a Bag").row();
                int n;
                if (name.equalsIgnoreCase("includes")) {
                    n = r >= 0 ? 1 : 0;
                } else if (r < 0) {
                    n = 0;
                } else {
                    int again = findKey(name, b.table, b.keys, o, "a Bag").row();
                    n = b.counts.get(again >= 0 ? again : r);
                }
                forget(o);
                return name.equalsIgnoreCase("includes")
                        ? giveBoolean("includes", gives, given, n > 0, "PIC 99 COMP-5")
                        : giveInteger("occurrencesOf", gives, given, n);
            }
            if (name.equalsIgnoreCase("remove")) {
                // "Remove a single occurrence of anElement from this bag" (clbagg0c).
                Arg e = one("remove", arguments);
                long o = elementIn(name, "a Bag", e, b.values);
                boolean there = bagRemove("remove", b, o, "a Bag");
                forget(o);
                if (!there) {
                    throw fail("not supported: \"remove\" of a Bag which does not have " + e.name
                            + ", as the class library reference does not tell what it does then");
                }
                return null;
            }
            if (name.equalsIgnoreCase("size")) {
                // (clbagg0d)
                noArguments("size", arguments);
                return giveInteger("size", gives, given, b.elements().size());
            }
            if (name.equalsIgnoreCase("isEmpty")) {
                noArguments("isEmpty", arguments);
                return giveBoolean("isEmpty", gives, given, b.keys.isEmpty(), "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("capacity")) {
                // (clcoll09; collectn.cbl of Personal COBOL 1.1)
                noArguments("capacity", arguments);
                return giveInteger("capacity", gives, given, b.elements().size());
            }
            if (name.equalsIgnoreCase("copy")) {
                // "Return a copy of this bag" (clbagg04, clcoll0d).
                noArguments("copy", arguments);
                return giveObject("copy", gives, given, madeLibrary(b.copy(), false));
            }
            if (name.equalsIgnoreCase("isIndexed")) {
                // "Return true is this object is an indexed instance" (clbagg08), in PIC 9 COMP-5.
                noArguments("isIndexed", arguments);
                return giveBoolean("isIndexed", gives, given, false, "PIC 9 COMP-5");
            }
            if (name.equalsIgnoreCase("finalize")) {
                // (clbagg06, clcoll0n)
                noArguments("finalize", arguments);
                destroy(object);
                return giveObject("finalize", gives, given, 0);
            }
            throw fail("not supported: the method " + q(name) + " of a Bag of the class library");
        }

        /** [MF] "ofReferences" and "ofValues" of Array and OrderedCollection (clseqn0s, clseqn0t). */
        private static Object toSequences(String file, String name, int gives, String given, Arg[] arguments) {
            boolean isArray = file.equals(ARRAY);
            Made made = madeFor(isArray ? "Array" : file.equals(ORDERED) ? "OrderedCollection" : "SortedCollection", arguments, name);
            Object library;
            if (isArray) {
                library = new ArrayOf(new ArrayList<>(java.util.Collections.nCopies(made.size(), 0L)), made.values());
            } else if (file.equals(ORDERED)) {
                library = new Ordered(new ArrayList<>(), made.size(), made.values());
            } else {
                // "A SortedCollection expands to accommodate new elements if you add more than the initially specified size" (clsrtd00).
                library = new Ordered(new ArrayList<>(), made.size(), made.values(), new Sorted());
            }
            return giveObject("ofReferences", gives, given, madeLibrary(library, false));
        }

        /** [MF] The element which an argument has for a collection of objects: not null. */
        private static long elementOf(String method, String which, Arg argument) {
            long o = objectOf(method, argument);
            if (o == 0) {
                throw fail("not supported: " + q(method) + " of " + which + " with " + argument.name + ", which is null");
            }
            return o;
        }

        private static int positionOf(String method, List<Long> all, long element, Template values) {
            for (int i = 0; i < all.size(); i++) {
                if (areEqual(method, all.get(i), element, values)) {
                    return i;
                }
            }
            return -1;
        }

        /** [MF] A message to an Array (clarry00), as `to_array` of cobaltite-runtime. */
        private static Object toArray(Instance object, ArrayOf a, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            Object converted = converts(a, name, gives, given, arguments);
            if (converted != NOT_CONVERTED) {
                return converted;
            }
            List<Long> elements = a.elements;
            boolean isAt = name.equalsIgnoreCase("at");
            if (name.equalsIgnoreCase("atPut")) {
                // "Store aValue at position anIndex. Raise an exception if anIndex is outside the bounds of the array" (clarry02).
                if (arguments.length != 2) {
                    throw fail("the method \"atPut\" has two parameters");
                }
                int i = arrayIndex("atPut", arguments[0], elements.size());
                elements.set(i, elementIn("atPut", "an Array", arguments[1], a.values));
                return null;
            }
            if (isAt || name.equalsIgnoreCase("first") || name.equalsIgnoreCase("last")) {
                // (clarry01, clseqn0g, clseqn0o)
                int i;
                if (isAt && arguments.length == 1) {
                    i = arrayIndex("at", arguments[0], elements.size());
                } else if (!isAt && arguments.length == 0 && !elements.isEmpty()) {
                    i = name.equalsIgnoreCase("first") ? 0 : elements.size() - 1;
                } else if (!isAt && arguments.length == 0) {
                    throw fail("not supported: " + q(name) + " of an Array of size 0, as the class library reference does not tell what it does then");
                } else {
                    throw fail("the method " + q(name) + " has " + (isAt ? "one" : "no") + " parameters");
                }
                long e = elements.get(i);
                if (e == 0) {
                    throw fail("not supported: " + q(name)
                            + " of an element of an Array which \"atPut\" did not store, as the class library reference does not tell what it holds");
                }
                return giveElement(name, gives, given, givenArea, e, a.values);
            }
            if (name.equalsIgnoreCase("size")) {
                // (clseqn11)
                noArguments("size", arguments);
                return giveInteger("size", gives, given, stored("size", elements).size());
            }
            if (name.equalsIgnoreCase("includes") || name.equalsIgnoreCase("occurrencesOf")) {
                // (clseqn0r, 7.1)
                Arg e = one(name, arguments);
                List<Long> all = stored(name, elements);
                long o = elementIn(name, "an Array", e, a.values);
                int n = name.equalsIgnoreCase("includes") ? (positionOf(name, all, o, a.values) >= 0 ? 1 : 0) : countOf(name, all, o, a.values);
                forget(o);
                return name.equalsIgnoreCase("includes")
                        ? giveBoolean("includes", gives, given, n > 0, "PIC 99 COMP-5")
                        : giveInteger("occurrencesOf", gives, given, n);
            }
            if (name.equalsIgnoreCase("growTo")) {
                // (clseqn0k)
                Arg size = one("growTo", arguments);
                if (gives != GIVES_NOTHING) {
                    throw fail("not supported: \"growTo\" with " + given
                            + " after RETURNING, as the class library reference does not tell what it gives back");
                }
                int n = sizeIn("growTo", size);
                while (elements.size() > n) {
                    elements.remove(elements.size() - 1);
                }
                while (elements.size() < n) {
                    elements.add(0L);
                }
                return null;
            }
            if (name.equalsIgnoreCase("atAllPut")) {
                // "Place anElement at every indexable position of this SequencedCollection" (clseqn01).
                Arg e = one("atAllPut", arguments);
                givesNothing("atAllPut", gives, given);
                long o = elementIn("atAllPut", "an Array", e, a.values);
                if (elements.isEmpty()) {
                    forget(o);
                }
                java.util.Collections.fill(elements, o);
                return null;
            }
            if (name.equalsIgnoreCase("replaceAll")) {
                givesNothing("replaceAll", gives, given);
                List<Long> all = new ArrayList<>(stored("replaceAll", elements));
                replaceAll(arguments, "an Array", "the Array", all, a.values);
                for (int k = 0; k < all.size(); k++) {
                    elements.set(k, all.get(k));
                }
                return null;
            }
            for (String m : List.of("firstIndexOf", "lastIndexOf", "firstIndexOfIdentity", "isatIdentity", "indexOfSubCollection")) {
                if (m.equalsIgnoreCase(name)) {
                    return lookUp(name, gives, given, arguments, "an Array", "the Array", stored(name, elements), a.values)[0];
                }
            }
            for (String m : COPYING) {
                if (m.equalsIgnoreCase(name)) {
                    return copies(name, gives, given, arguments, "an Array", "the Array", elements, null, a.values);
                }
            }
            if (name.equalsIgnoreCase("add")) {
                // "Raise an exception as elements cannot be added to instances of ArrayedCollection" (clarrd01).
                throw raised("elements cannot be added to an Array with \"add\"");
            }
            if (name.equalsIgnoreCase("remove")) {
                // (clseqn0v)
                throw raised("elements cannot be removed from Sequenced collections, with \"remove\"");
            }
            if (name.equalsIgnoreCase("grow")) {
                // (clseqn0j; sequence.cbl and collectn.cbl of Personal COBOL 1.1)
                noArguments("grow", arguments);
                givesNothing("grow", gives, given);
                int n = 2 * (elements.size() + 10);
                while (elements.size() < n) {
                    elements.add(0L);
                }
                return null;
            }
            if (name.equalsIgnoreCase("capacity")) {
                // (clcoll09; collectn.cbl of Personal COBOL 1.1)
                noArguments("capacity", arguments);
                return giveInteger("capacity", gives, given, elements.size());
            }
            if (name.equalsIgnoreCase("finalize")) {
                noArguments("finalize", arguments);
                destroy(object);
                return giveObject("finalize", gives, given, 0);
            }
            throw fail("not supported: the method " + q(name) + " of an Array of the class library");
        }

        private static int arrayIndex(String method, Arg argument, int size) {
            long i = indexIn(method, argument);
            if (i < 1 || i > size) {
                throw raised(argument.name + " is " + i + ", which is outside the bounds of the Array, 1 to " + size + ", for " + q(method));
            }
            return (int) i - 1;
        }

        private static List<Long> stored(String method, List<Long> elements) {
            if (elements.contains(0L)) {
                throw fail("not supported: " + q(method)
                        + " of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds");
            }
            return elements;
        }

        /**
         * [MF] The elements of a SequencedCollection which is an argument, in their order: an Array, all of whose elements are stored, an
         * OrderedCollection or a SortedCollection, of the same kind of elements as {@code values}; null if it is not one, as `sequence_in` of
         * cobaltite-runtime.
         */
        private static List<Long> sequenceIn(String method, String which, Arg argument, Template values) {
            long o = objectOf(method, argument);
            List<Long> all;
            Template of;
            Object l = libraryOf(o);
            if (l instanceof Ordered c && c.sorted != null && c.sorted.isUnsorted) {
                throw fail(q(method) + " of " + which + " with " + argument.name
                        + ", a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)");
            } else if (l instanceof Ordered c) {
                all = new ArrayList<>(c.elements);
                of = c.values;
            } else if (l instanceof ArrayOf a) {
                if (a.elements.contains(0L)) {
                    throw fail("not supported: " + q(method) + " of " + which
                            + " with an Array which has an element which \"atPut\" did not store, as the class library reference does not tell what it holds");
                }
                all = new ArrayList<>(a.elements);
                of = a.values;
            } else {
                return null;
            }
            if (java.util.Objects.equals(of, values)) {
                return all;
            }
            if (of == null || values == null) {
                throw fail(q(method) + " of " + which + " with " + argument.name + ": \"You can't mix objects and intrinsics inside a single collection\" (7.2)");
            }
            throw fail("not supported: " + q(method) + " of " + which + " with " + argument.name
                    + ", whose elements are intrinsic data of another class or size, as the class library reference does not tell what it does then");
        }

        /** [MF] The positions from {@code from} to {@code to} of a SequencedCollection of {@code len} elements, as `range_in` of cobaltite-runtime. */
        private static int[] rangeIn(String method, String the, Arg from, Arg to, int len) {
            long f = indexIn(method, from);
            long t = indexIn(method, to);
            if (1 <= f && f <= t && t <= len) {
                return new int[] {(int) f - 1, (int) t};
            }
            throw fail("not supported: " + q(method) + " from " + f + " to " + t + " of " + the + ", which has " + len
                    + " elements, as its page does not tell what it does then");
        }

        /**
         * [MF] The methods of a SequencedCollection which look for an element or a subcollection in {@code all}; null if it is another one,
         * as `look_up` of cobaltite-runtime. "isat" is of a DynamicArrayedCollection only.
         */
        private static Object[] lookUp(String name, int gives, String given, Arg[] arguments, String which, String the, List<Long> all, Template values) {
            boolean identity = name.equalsIgnoreCase("firstIndexOfIdentity") || name.equalsIgnoreCase("isatIdentity");
            boolean isIndexOf = name.equalsIgnoreCase("firstIndexOf") || name.equalsIgnoreCase("lastIndexOf") || name.equalsIgnoreCase("firstIndexOfIdentity");
            boolean isAt = name.equalsIgnoreCase("isat") || name.equalsIgnoreCase("isatIdentity");
            boolean isSub = name.equalsIgnoreCase("indexOfSubCollection");
            if (!isIndexOf && !isAt && !isSub) {
                return null;
            }
            if (identity && values != null) {
                throw fail("not supported: " + q(name) + " of " + which
                        + " \"ofValues\", whose elements have no object references to compare, as the class library reference does not tell how it compares them");
            }
            if (isIndexOf) {
                // (clseqn0h, clseqn0i, clseqn0p)
                if (arguments.length != 3) {
                    throw fail("the method " + q(name) + " has three parameters");
                }
                int[] range = rangeIn(name, the, arguments[1], arguments[2], all.size());
                long o = elementIn(name, which, arguments[0], values);
                // "lastIndexOf" goes backwards from the last (sequence.cbl); both stop at the first which is equal.
                boolean backwards = name.equalsIgnoreCase("lastIndexOf");
                int found = -1;
                for (int n = 0; n < range[1] - range[0]; n++) {
                    int k = backwards ? range[1] - 1 - n : range[0] + n;
                    if (identity ? all.get(k) == o : areEqual(name, all.get(k), o, values)) {
                        found = k;
                        break;
                    }
                }
                forget(o);
                return new Object[] {giveInteger(name, gives, given, found + 1)};
            }
            if (isAt) {
                // (cldyar0i, clseqn0m, cldyar0j)
                if (arguments.length != 2) {
                    throw fail("the method " + q(name) + " has two parameters");
                }
                long i = indexIn(name, arguments[1]);
                if (i < 1 || i > all.size()) {
                    throw fail("not supported: " + q(name) + " with " + arguments[1].name + ", which is " + i + ", out of the bounds of " + the
                            + ", as its page does not tell what it does then");
                }
                long o = elementIn(name, which, arguments[0], values);
                long e = all.get((int) i - 1);
                boolean isThere = identity ? e == o : areEqual(name, e, o, values);
                forget(o);
                return new Object[] {giveBoolean(name, gives, given, isThere, "PIC 99 COMP-5")};
            }
            // (clseqn0q)
            if (arguments.length != 2) {
                throw fail("the method \"indexOfSubCollection\" has two parameters");
            }
            List<Long> sub = sequenceIn(name, which, arguments[0], values);
            if (sub == null) {
                throw fail("not supported: \"indexOfSubCollection\" of " + which + " with " + arguments[0].name
                        + ", which is not an Array, OrderedCollection or SortedCollection, as its page does not tell what it does then");
            }
            if (sub.isEmpty()) {
                throw fail("not supported: \"indexOfSubCollection\" of " + which + " with " + arguments[0].name
                        + ", which is empty, as its page does not tell what it gives back then");
            }
            long i = indexIn(name, arguments[1]);
            if (i < 1 || i > all.size()) {
                throw fail("not supported: \"indexOfSubCollection\" from " + arguments[1].name + ", which is " + i + ", out of the bounds of " + the
                        + ", as its page does not tell what it does then");
            }
            int found = 0;
            at:
            for (int k = (int) i - 1; k < all.size() + 1 - sub.size(); k++) {
                for (int n = 0; n < sub.size(); n++) {
                    if (!areEqual(name, all.get(k + n), sub.get(n), values)) {
                        continue at;
                    }
                }
                found = k + 1;
                break;
            }
            return new Object[] {giveInteger(name, gives, given, found)};
        }

        /** [MF] "Replace all the occurrences of anElement between the indices fromIndex and toIndex with anElement2" (clseqn0w), by "equal". */
        private static void replaceAll(Arg[] arguments, String which, String the, List<Long> all, Template values) {
            if (arguments.length != 4) {
                throw fail("the method \"replaceAll\" has four parameters");
            }
            int[] range = rangeIn("replaceAll", the, arguments[2], arguments[3], all.size());
            // What replaces them is checked first, as the element looked for is made last.
            long replacing = 0;
            if (values == null) {
                replacing = elementOf("replaceAll", which, arguments[1]);
            } else {
                valueBytes("replaceAll", which, arguments[1], values);
            }
            long o = elementIn("replaceAll", which, arguments[0], values);
            List<Integer> found = new ArrayList<>();
            for (int k = range[0]; k < range[1]; k++) {
                if (areEqual("replaceAll", all.get(k), o, values)) {
                    found.add(k);
                }
            }
            forget(o);
            if (!found.isEmpty()) {
                long o2 = values == null ? replacing : elementIn("replaceAll", which, arguments[1], values);
                for (int k : found) {
                    all.set(k, o2);
                }
            }
        }

        /** [MF] A message to an OrderedCollection (clordc00), as `to_ordered` of cobaltite-runtime. */
        private static Object toOrdered(Instance object, Ordered c, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            Object converted = converts(c, name, gives, given, arguments);
            if (converted != NOT_CONVERTED) {
                return converted;
            }
            String which = c.sorted != null ? "a SortedCollection" : "an OrderedCollection";
            String the = c.sorted != null ? "the SortedCollection" : "the OrderedCollection";
            List<Long> elements = c.elements;
            if (name.equalsIgnoreCase("add") || name.equalsIgnoreCase("addLast") || name.equalsIgnoreCase("addFirst")) {
                // (cldyar01, clordc08, clordc07)
                Arg e = one(name, arguments);
                givesNothing(name, gives, given);
                long o = elementIn(name, which, e, c.values);
                elements.add(name.equalsIgnoreCase("addFirst") ? 0 : elements.size(), o);
                return null;
            }
            if (name.equalsIgnoreCase("addAfterIndex") || name.equalsIgnoreCase("addBeforeIndex")) {
                // (clordc02, clordc06)
                if (arguments.length != 2) {
                    throw fail("the method " + q(name) + " has two parameters");
                }
                givesNothing(name, gives, given);
                int i = orderedIndex(name, arguments[1], elements.size(), the);
                long o = elementIn(name, which, arguments[0], c.values);
                elements.add(name.equalsIgnoreCase("addAfterIndex") ? i + 1 : i, o);
                return null;
            }
            if (name.equalsIgnoreCase("addAfter") || name.equalsIgnoreCase("addBefore")) {
                // (clordc01, clordc05)
                if (arguments.length != 2) {
                    throw fail("the method " + q(name) + " has two parameters");
                }
                givesNothing(name, gives, given);
                long o = elementIn(name, which, arguments[0], c.values);
                long o2 = elementIn(name, which, arguments[1], c.values);
                int i = positionOf(name, elements, o2, c.values);
                if (i < 0) {
                    throw raised(the + " does not contain " + arguments[1].name + " for " + q(name));
                }
                forget(o2);
                elements.add(name.equalsIgnoreCase("addAfter") ? i + 1 : i, o);
                return null;
            }
            if (name.equalsIgnoreCase("after") || name.equalsIgnoreCase("before")) {
                // (cldyar03, cldyar07)
                Arg e = one(name, arguments);
                long o = elementIn(name, which, e, c.values);
                int i = positionOf(name, elements, o, c.values);
                if (i < 0) {
                    throw raised(the + " does not contain " + e.name + " for " + q(name));
                }
                forget(o);
                int k = name.equalsIgnoreCase("after") ? i + 1 : i - 1;
                if (k < 0 || k >= elements.size()) {
                    throw raised("no element of " + the + " occurs " + name + " " + e.name);
                }
                return giveElement(name, gives, given, givenArea, elements.get(k), c.values);
            }
            boolean isAt = name.equalsIgnoreCase("at") || name.equalsIgnoreCase("atNoGC");
            if (isAt || name.equalsIgnoreCase("atPut")) {
                // (cldyar04, cldyar06, cldyar05)
                if (isAt && arguments.length == 1) {
                    int i = orderedIndex(name, arguments[0], elements.size(), the);
                    return giveElement(name, gives, given, givenArea, elements.get(i), c.values);
                }
                if (!isAt && arguments.length == 2) {
                    givesNothing("atPut", gives, given);
                    int i = orderedIndex("atPut", arguments[0], elements.size(), the);
                    elements.set(i, elementIn("atPut", which, arguments[1], c.values));
                    return null;
                }
                throw fail("the method " + q(name) + " has " + (isAt ? "one" : "two") + " parameters");
            }
            if (name.equalsIgnoreCase("first") || name.equalsIgnoreCase("last")) {
                // (clseqn0g, clseqn0o)
                noArguments(name, arguments);
                if (elements.isEmpty()) {
                    throw fail("not supported: " + q(name) + " of " + which + " which is empty, as the class library reference does not tell what it does then");
                }
                long found = name.equalsIgnoreCase("first") ? elements.get(0) : elements.get(elements.size() - 1);
                return giveElement(name, gives, given, givenArea, found, c.values);
            }
            if (name.equalsIgnoreCase("remove")) {
                // (cldyar0l)
                Arg e = one("remove", arguments);
                givesNothing("remove", gives, given);
                long o = elementIn("remove", which, e, c.values);
                int i = positionOf("remove", elements, o, c.values);
                if (i < 0) {
                    throw raised(the + " does not contain " + e.name + " for \"remove\"");
                }
                forget(o);
                elements.remove(i);
                return null;
            }
            if (name.equalsIgnoreCase("removeAtIndex")) {
                // (cldyar0n)
                Arg index = one("removeAtIndex", arguments);
                long i = indexIn("removeAtIndex", index);
                if (i < 1 || i > elements.size()) {
                    throw fail("not supported: \"removeAtIndex\" of " + index.name + ", which is " + i + ", out of the bounds of " + the
                            + ", as the class library reference does not tell what it does then");
                }
                long removed = elements.remove((int) i - 1);
                return giveElement("removeAtIndex", gives, given, givenArea, removed, c.values);
            }
            if (name.equalsIgnoreCase("removeFirst") || name.equalsIgnoreCase("removeLast")) {
                // (cldyar0o, cldyar0p)
                Arg count = one(name, arguments);
                givesNothing(name, gives, given);
                int n = sizeIn(name, count);
                if (n > elements.size()) {
                    throw raised(q(name) + " of " + n + " elements of " + which + " which has " + elements.size());
                }
                for (int k = 0; k < n; k++) {
                    elements.remove(name.equalsIgnoreCase("removeFirst") ? 0 : elements.size() - 1);
                }
                return null;
            }
            if (name.equalsIgnoreCase("size")) {
                // (cldyar0u)
                noArguments("size", arguments);
                return giveInteger("size", gives, given, elements.size());
            }
            if (name.equalsIgnoreCase("capacity") || name.equalsIgnoreCase("clear")) {
                // (cldyar08, cldyar09)
                String m = name.equalsIgnoreCase("capacity") ? "capacity" : "clear";
                noArguments(m, arguments);
                if (m.equals("clear")) {
                    givesNothing("clear", gives, given);
                }
                if (elements.size() > c.capacity) {
                    throw fail("not supported: " + q(m) + " of " + which
                            + " which has grown, as the class library reference does not tell by how much it grows");
                }
                if (m.equals("capacity")) {
                    return giveInteger("capacity", gives, given, c.capacity);
                }
                elements.clear();
                return null;
            }
            if (name.equalsIgnoreCase("includes") || name.equalsIgnoreCase("occurrencesOf")) {
                // (clseqn0r)
                long o = elementIn(name, which, one(name, arguments), c.values);
                int n = name.equalsIgnoreCase("includes") ? (positionOf(name, elements, o, c.values) >= 0 ? 1 : 0) : countOf(name, elements, o, c.values);
                forget(o);
                return name.equalsIgnoreCase("includes")
                        ? giveBoolean("includes", gives, given, n > 0, "PIC 99 COMP-5")
                        : giveInteger("occurrencesOf", gives, given, n);
            }
            if (name.equalsIgnoreCase("isEmpty")) {
                noArguments("isEmpty", arguments);
                return giveBoolean("isEmpty", gives, given, elements.isEmpty(), "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("finalize")) {
                noArguments("finalize", arguments);
                destroy(object);
                return giveObject("finalize", gives, given, 0);
            }
            if (name.equalsIgnoreCase("atAllPut")) {
                // "Place anElement at every indexable position of this SequencedCollection" (clseqn01): those of its elements, as "at" has no others.
                Arg e = one("atAllPut", arguments);
                givesNothing("atAllPut", gives, given);
                long o = elementIn("atAllPut", which, e, c.values);
                if (elements.isEmpty()) {
                    forget(o);
                }
                java.util.Collections.fill(elements, o);
                return null;
            }
            if (name.equalsIgnoreCase("replaceAll") && c.sorted != null) {
                throw fail("not supported: \"replaceAll\" of a SortedCollection, \"Replace all the occurrences of anElement between the indices fromIndex and toIndex with anElement2\" (clsrtd09), as the page does not tell whether it puts anElement2 where the sort method puts it");
            }
            if (name.equalsIgnoreCase("replaceAll")) {
                givesNothing("replaceAll", gives, given);
                replaceAll(arguments, which, the, elements, c.values);
                return null;
            }
            if (name.equalsIgnoreCase("addAllFirst") || name.equalsIgnoreCase("addAllLast")) {
                // (clordc03, clordc04): of a collection which has no order, in which order, the pages do not tell.
                Arg e = one(name, arguments);
                givesNothing(name, gives, given);
                List<Long> all = sequenceIn(name, which, e, c.values);
                if (all == null) {
                    throw fail("not supported: " + q(name) + " of " + which + " with " + e.name
                            + ", which is not an Array, OrderedCollection or SortedCollection, as its page does not tell in which order the elements of another collection come");
                }
                elements.addAll(name.equalsIgnoreCase("addAllFirst") ? 0 : elements.size(), all);
                return null;
            }
            if (name.equalsIgnoreCase("addSubCollectionFirst") || name.equalsIgnoreCase("addSubCollectionLast")) {
                // "ACollection must be a kind of sequenced collection otherwise an exception will be raised" (clordc0a, clordc0b).
                if (arguments.length != 3) {
                    throw fail("the method " + q(name) + " has three parameters");
                }
                givesNothing(name, gives, given);
                List<Long> all = sequenceIn(name, which, arguments[0], c.values);
                if (all == null) {
                    throw raised(arguments[0].name + " is not a kind of SequencedCollection, for " + q(name));
                }
                int[] range = rangeIn(name, arguments[0].name, arguments[1], arguments[2], all.size());
                List<Long> part = new ArrayList<>(all.subList(range[0], range[1]));
                elements.addAll(name.equalsIgnoreCase("addSubCollectionFirst") ? 0 : elements.size(), part);
                return null;
            }
            for (String m : COPYING) {
                if (m.equalsIgnoreCase(name)) {
                    return copies(name, gives, given, arguments, which, the, elements, c, c.values);
                }
            }
            Object[] looked = lookUp(name, gives, given, arguments, which, the, elements, c.values);
            if (looked != null) {
                return looked[0];
            }
            throw fail("not supported: the method " + q(name) + " of " + which + " of the class library");
        }

        /** [MF] The names of the methods which {@code copies} executes, as `COPYING` of cobaltite-runtime. */
        private static final List<String> COPYING = List.of("copyEmpty", "copyEmptyWithSize", "copyFromTo", "copyReplace", "copyReplaceAll", "copyWith",
                "copyWithOut", "reverse", "concat", "insertAllAfter", "replaceSubCollection");

        /** [MF] Makes a collection of the species of {@code species} (an ArrayOf or an Ordered) with these elements, and gives it back. */
        private static Object giveCopy(String name, int gives, String given, boolean isArray, List<Long> elements, int capacity, Template values) {
            Object library = isArray ? new ArrayOf(elements, values) : new Ordered(elements, capacity, values);
            return giveObject(name, gives, given, madeLibrary(library, false));
        }

        /**
         * [MF] The methods of Array, OrderedCollection and SortedCollection which make a new collection of the species of this one, and
         * "replaceSubCollection", which changes this one, as `copies` of cobaltite-runtime: {@code elements} are those of this one, 0 where
         * "atPut" did not store one of an Array; {@code ordered} is null for an Array.
         */
        private static Object copies(String name, int gives, String given, Arg[] arguments, String which, String the, List<Long> elements, Ordered ordered,
                Template values) {
            int len = elements.size();
            boolean isArray = ordered == null;
            java.util.function.Supplier<List<Long>> stored = () -> {
                if (elements.contains(0L)) {
                    throw fail("not supported: " + q(name)
                            + " of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds");
                }
                return new ArrayList<>(elements);
            };
            java.util.function.Function<Arg, List<Long>> sequence = c -> {
                List<Long> all = sequenceIn(name, which, c, values);
                if (all == null) {
                    throw fail("not supported: " + q(name) + " of " + which + " with " + c.name
                            + ", which is not an Array, OrderedCollection or SortedCollection, as its page does not tell in which order the elements of another collection come");
                }
                return all;
            };
            if (ordered != null && ordered.sorted != null) {
                if (name.equalsIgnoreCase("replaceSubCollection")) {
                    // (sequence.cbl of Personal COBOL 1.1, clsrtd05)
                    throw raised("SortedCollections should not implement \"atPut\", which \"replaceSubCollection\" sends");
                }
            }
            if (name.equalsIgnoreCase("copyEmpty") || name.equalsIgnoreCase("copyEmptyWithSize")) {
                // (clcoll0e, clcoll0f)
                boolean isEmpty = name.equalsIgnoreCase("copyEmpty");
                int n;
                if (isEmpty && arguments.length == 0) {
                    n = len;
                } else if (!isEmpty && arguments.length == 1) {
                    n = sizeIn(name, arguments[0]);
                } else {
                    throw fail("the method " + q(name) + " has " + (isEmpty ? "no" : "one") + " parameters");
                }
                List<Long> made = isArray ? new ArrayList<>(java.util.Collections.nCopies(n, 0L)) : new ArrayList<>();
                return giveCopy(name, gives, given, isArray, made, n, values);
            }
            if (name.equalsIgnoreCase("copyFromTo")) {
                // (clseqn05, cldyar0c)
                if (arguments.length != 2) {
                    throw fail("the method \"copyFromTo\" has two parameters");
                }
                int[] range = rangeIn(name, the, arguments[0], arguments[1], len);
                List<Long> made = new ArrayList<>(stored.get().subList(range[0], range[1]));
                return giveCopy(name, gives, given, isArray, made, made.size(), values);
            }
            if (name.equalsIgnoreCase("copyReplace")) {
                // (clseqn06, cldyar0d)
                if (arguments.length != 3) {
                    throw fail("the method \"copyReplace\" has three parameters");
                }
                int[] range = rangeIn(name, the, arguments[0], arguments[1], len);
                List<Long> all = stored.get();
                List<Long> other = sequence.apply(arguments[2]);
                List<Long> made = new ArrayList<>(all.subList(0, range[0]));
                made.addAll(other);
                made.addAll(all.subList(range[1], len));
                return giveCopy(name, gives, given, isArray, made, made.size(), values);
            }
            if (name.equalsIgnoreCase("copyReplaceAll")) {
                // (clseqn07, cldyar0e; sequence.cbl and dynarray.cbl of Personal COBOL 1.1)
                if (arguments.length != 2) {
                    throw fail("the method \"copyReplaceAll\" has two parameters");
                }
                List<Long> all = stored.get();
                List<Long> sub = sequence.apply(arguments[0]);
                List<Long> by = sequence.apply(arguments[1]);
                if (sub.isEmpty()) {
                    throw fail("not supported: \"copyReplaceAll\" of " + which + " with " + arguments[0].name
                            + ", which is empty, as its page does not tell what it replaces then");
                }
                List<Integer> found = new ArrayList<>();
                int k = 0;
                at:
                while (k + sub.size() <= all.size()) {
                    for (int n = 0; n < sub.size(); n++) {
                        if (!areEqual(name, all.get(k + n), sub.get(n), values)) {
                            k++;
                            continue at;
                        }
                    }
                    found.add(k);
                    k += isArray ? sub.size() : 1;
                }
                for (int i = 1; i < found.size(); i++) {
                    if (found.get(i) < found.get(i - 1) + sub.size()) {
                        throw fail("not supported: \"copyReplaceAll\" of " + which + " in which occurrences of " + arguments[0].name
                                + " overlap, as its page does not tell which it replaces (cldyar0e)");
                    }
                }
                List<Long> made = new ArrayList<>();
                int at = 0;
                for (int f : found) {
                    made.addAll(all.subList(at, f));
                    made.addAll(by);
                    at = f + sub.size();
                }
                made.addAll(all.subList(at, all.size()));
                return giveCopy(name, gives, given, isArray, made, isArray ? made.size() : 2 * len, values);
            }
            if (name.equalsIgnoreCase("copyWith")) {
                // (clseqn08, cldyar0f; dynarray.cbl of Personal COBOL 1.1)
                Arg e = one(name, arguments);
                List<Long> made = stored.get();
                made.add(elementIn(name, which, e, values));
                return giveCopy(name, gives, given, isArray, made, isArray ? made.size() : ordered.capacity, values);
            }
            if (name.equalsIgnoreCase("copyWithOut")) {
                // (clseqn09, cldyar0g; dynarray.cbl of Personal COBOL 1.1)
                Arg e = one(name, arguments);
                List<Long> all = stored.get();
                long o = elementIn(name, which, e, values);
                List<Long> made = new ArrayList<>();
                for (long k : all) {
                    if (!areEqual(name, k, o, values)) {
                        made.add(k);
                    }
                }
                forget(o);
                return giveCopy(name, gives, given, isArray, made, isArray ? made.size() : len, values);
            }
            if (name.equalsIgnoreCase("reverse")) {
                // (clseqn0x, cldyar0q)
                noArguments("reverse", arguments);
                List<Long> made = stored.get();
                java.util.Collections.reverse(made);
                return giveCopy(name, gives, given, isArray, made, len, values);
            }
            if (name.equalsIgnoreCase("insertAllAfter")) {
                // (clseqn0l, clordc0c)
                if (arguments.length != 2) {
                    throw fail("the method \"insertAllAfter\" has two parameters");
                }
                long i = indexIn(name, arguments[0]);
                if (i < 0 || i > len) {
                    throw fail("not supported: \"insertAllAfter\" after " + arguments[0].name + ", which is " + i + ", out of the bounds of " + the
                            + ", as its page does not tell what it does then");
                }
                List<Long> all = stored.get();
                List<Long> other = sequence.apply(arguments[1]);
                List<Long> made = new ArrayList<>(all.subList(0, (int) i));
                made.addAll(other);
                made.addAll(all.subList((int) i, len));
                return giveCopy(name, gives, given, isArray, made, made.size(), values);
            }
            if (name.equalsIgnoreCase("concat")) {
                // (clseqn04; sequence.cbl of Personal COBOL 1.1, clsrtd08)
                Arg c = one(name, arguments);
                List<Long> all = stored.get();
                long o = objectOf(name, c);
                Object l = o == 0 ? null : libraryOf(o);
                if (l instanceof Ordered x && x.sorted != null) {
                    throw raised("SortedCollections should not implement \"insertAllAfter\", which \"concat\" sends to the collection which it is given");
                }
                if (!(l instanceof ArrayOf) && !(l instanceof Ordered)) {
                    throw fail("not supported: \"concat\" of " + which + " with " + c.name
                            + ", which is not an Array, OrderedCollection or SortedCollection, as its page does not tell in which order the elements of another collection come");
                }
                List<Long> made = all;
                made.addAll(sequence.apply(c));
                return giveCopy(name, gives, given, l instanceof ArrayOf, made, made.size(), values);
            }
            // "replaceSubCollection" (clseqn0z; sequence.cbl of Personal COBOL 1.1, oocobol.err)
            if (arguments.length != 4) {
                throw fail("the method \"replaceSubCollection\" has four parameters");
            }
            givesNothing(name, gives, given);
            int[] range = rangeIn(name, the, arguments[0], arguments[1], len);
            List<Long> other = sequence.apply(arguments[2]);
            long s = indexIn(name, arguments[3]);
            if (s < 1) {
                throw fail("not supported: \"replaceSubCollection\" from " + arguments[3].name + ", which is " + s + ", as its page does not tell what it does then");
            }
            int count = range[1] - range[0];
            if (other.size() + 1 < s + count) {
                throw raised("Size of the replacement collection does not match size indicated by indices, for \"replaceSubCollection\" of " + count
                        + " elements from " + s + " of " + arguments[2].name + ", which has " + other.size());
            }
            for (int n = 0; n < count; n++) {
                elements.set(range[0] + n, other.get((int) s - 1 + n));
            }
            return null;
        }


        private static int orderedIndex(String method, Arg argument, int size, String the) {
            long i = indexIn(method, argument);
            if (i < 1 || i > size) {
                throw raised(argument.name + " is " + i + ", which is out of the bounds of " + the + ", 1 to " + size + ", for " + q(method));
            }
            return (int) i - 1;
        }

        /**
         * [MF] "privatenew" of ValueSet and IdentitySet (clvalu0e), as `private_new` of cobaltite-runtime: what "ofValues" or
         * "ofReferences" makes, which send it with the "sizeInBytes" of the template or {@code objectReferenceSize} (valueset.cbl).
         */
        private static Made privateNew(String which, Arg[] arguments) {
            if (arguments.length != 3) {
                throw fail("the method \"privatenew\" has three parameters");
            }
            int size = sizeIn("privatenew", arguments[0]);
            Template values = templateOrNull("privatenew", arguments[1]);
            int stride = sizeIn("privatenew", arguments[2]);
            long wanted = values != null ? values.size() : OBJECT_HANDLE_SIZE;
            if (stride != wanted) {
                throw fail("not supported: \"privatenew\" of " + which + " with lnkstride " + stride + ", not " + wanted + ", the length of "
                        + (values != null ? "the data of the template" : "an object reference") + ", as no page and no source tells what it holds then (clvalu0e, valueset.cbl)");
            }
            return new Made(values, size);
        }

        /** [MF] "ofReferences" and "ofValues" of ValueSet and IdentitySet (clvalu03, clvalu0d). */
        private static Object toSets(boolean identity, String name, int gives, String given, Arg[] arguments) {
            String which = identity ? "IdentitySet" : "ValueSet";
            Made made = name.equalsIgnoreCase("privatenew") ? privateNew(which, arguments) : madeFor(which, arguments, name);
            if (identity && made.values() != null) {
                throw fail("not supported: an IdentitySet \"ofValues\", whose elements have no object references to compare,"
                        + " as the class library reference does not tell how it compares them");
            }
            return giveObject(name, gives, given, madeLibrary(new ValueSet(made.size(), identity, made.values()), false));
        }

        /** [MF] The elements of a collection which is an argument of a method of a set, and whether they are compared by object reference. */
        private record Members(List<Long> members, boolean byReference) {
        }

        private static Members membersForSet(String method, String which, Arg argument, Template values) {
            String notOne = "not supported: " + q(method) + " of " + which + " with " + argument.name
                    + ", which is not a Bag, Array, OrderedCollection, ValueSet or IdentitySet of the same kind of elements";
            long o = objectOf(method, argument);
            if (o == 0) {
                throw fail(notOne);
            }
            Object l = libraryOf(o);
            Members members;
            Template of;
            if (l instanceof Bag b) {
                members = new Members(b.elements(), false);
                of = b.values;
            } else if (l instanceof Ordered c) {
                members = new Members(c.elements, false);
                of = c.values;
            } else if (l instanceof ValueSet s) {
                members = new Members(s.elements, s.identity);
                of = s.values;
            } else if (l instanceof ArrayOf a) {
                if (a.elements.contains(0L)) {
                    throw fail("not supported: " + q(method) + " of " + which
                            + " with an Array which has an element which \"atPut\" did not store, as the class library reference does not tell what it holds");
                }
                members = new Members(a.elements, false);
                of = a.values;
            } else {
                throw fail(notOne);
            }
            if (!java.util.Objects.equals(of, values)) {
                throw fail(notOne);
            }
            return members;
        }

        /** [MF] A message to a ValueSet or IdentitySet (clvalu00, cliset00), as `to_set` of cobaltite-runtime. */
        private static Object toSet(Instance object, ValueSet s, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            Object converted = converts(s, name, gives, given, arguments);
            if (converted != NOT_CONVERTED) {
                return converted;
            }
            String which = s.identity ? "an IdentitySet" : "a ValueSet";
            List<Long> elements = s.elements;
            if (name.equalsIgnoreCase("add")) {
                // "add Using anelement" (clvalu00): "findElement", which grows it first at seven tenths (valueset.cbl), as `set_insert` of cobaltite-runtime.
                Arg e = one("add", arguments);
                givesNothing("add", gives, given);
                long o = elementIn("add", which, e, s.values);
                int before = elements.size();
                setInsert("add", s, o, which);
                if (elements.size() == before) {
                    forget(o);
                }
                return null;
            }
            if (name.equalsIgnoreCase("includes") || name.equalsIgnoreCase("occurrencesOf")) {
                // (clvalu09 of 1.0, clvalu0b): "findElement" of valueset.cbl.
                long o = elementIn(name, which, one(name, arguments), s.values);
                boolean found = setFind(name, s, o, which).row() >= 0;
                forget(o);
                return name.equalsIgnoreCase("includes")
                        ? giveBoolean("includes", gives, given, found, "PIC 99 COMP-5")
                        : giveInteger("occurrencesOf", gives, given, found ? 1 : 0);
            }
            if (name.equalsIgnoreCase("remove")) {
                // "If anElement does not exist then raise an exception" (clvalu0f), which lists no returning parameter; "fixCollisionsFrom" (valueset.cbl).
                Arg e = one("remove", arguments);
                if (gives != GIVES_NOTHING) {
                    throw fail("not supported: \"remove\" of " + which + " with " + given
                            + " after RETURNING, as the class library reference says that it gives back the element but lists no returning parameter");
                }
                long o = elementIn("remove", which, e, s.values);
                Found found = setFind("remove", s, o, which);
                forget(o);
                if (found.row() < 0) {
                    throw raised(which + " does not have " + e.name + " for \"remove\"");
                }
                setRemove("remove", s, found, which);
                return null;
            }
            if (name.equalsIgnoreCase("size") || name.equalsIgnoreCase("hash")) {
                // (clvalu0h, clcoll0o)
                noArguments(name, arguments);
                return giveInteger(name, gives, given, elements.size());
            }
            if (name.equalsIgnoreCase("isEmpty")) {
                noArguments("isEmpty", arguments);
                return giveBoolean("isEmpty", gives, given, elements.isEmpty(), "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("capacity")) {
                // (clvalu02): of its places, which "add" and "grow" make more (valueset.cbl).
                noArguments("capacity", arguments);
                return giveInteger("capacity", gives, given, (int) s.table.capacity);
            }
            if (name.equalsIgnoreCase("grow")) {
                // (clvalu08): to (capacity + 5) * 2 places, adding its elements again in the order of those places (valueset.cbl).
                noArguments("grow", arguments);
                givesNothing("grow", gives, given);
                Table g = grown("grow", s.table, elements, true, which);
                s.table.capacity = g.capacity;
                s.table.slots = g.slots;
                return null;
            }
            boolean isCopy = name.equalsIgnoreCase("copy");
            if (isCopy || name.equalsIgnoreCase("concat") || name.equalsIgnoreCase("minus")) {
                // (clvalu05, clcoll0d, clvalu04, clvalu0a), as `to_set` of cobaltite-runtime: "copy" keeps the places; "concat" adds each member of the
                // other in the order in which it goes through them; "minus" adds to "copyEmpty" those which the other does not include, in the order of
                // the places of this one.
                ValueSet made;
                if (isCopy && arguments.length == 0) {
                    made = s.copy();
                } else if (!isCopy && arguments.length == 1) {
                    Members m = membersForSet(name, which, arguments[0], s.values);
                    long other = objectOf(name, arguments[0]);
                    Object ol = libraryOf(other);
                    if (name.equalsIgnoreCase("concat")) {
                        List<Long> order = m.members();
                        if (ol instanceof ValueSet os && !os.identity && os.table.slots != null && !os.elements.isEmpty() && os.table.slots.size() == os.elements.size()) {
                            order = new ArrayList<>();
                            for (int r : os.table.slots.values()) {
                                order.add(os.elements.get(r));
                            }
                        }
                        made = s.copy();
                        for (long k : order) {
                            setInsert(name, made, k, which);
                        }
                    } else if (m.byReference() == s.identity) {
                        List<Integer> rows = new ArrayList<>();
                        if (!s.identity && s.table.slots != null) {
                            rows.addAll(s.table.slots.values());
                        } else {
                            for (int r = 0; r < elements.size(); r++) {
                                rows.add(r);
                            }
                        }
                        made = new ValueSet(elements.size(), s.identity, s.values);
                        for (int r : rows) {
                            long k = elements.get(r);
                            boolean there = ol instanceof ValueSet os ? setFind(name, os, k, "a collection").row() >= 0
                                    : firstOf(m.members(), k, name, s.identity, s.values) >= 0;
                            if (!there) {
                                setInsert(name, made, k, which);
                            }
                        }
                    } else {
                        throw fail("not supported: \"minus\" of " + which + " with " + arguments[0].name
                                + ", which compares its elements otherwise, as the class library reference does not tell which comparison is used");
                    }
                } else {
                    throw fail("the method " + q(name) + " has " + (isCopy ? "no" : "one") + " parameters");
                }
                return giveObject(name, gives, given, madeLibrary(made, false));
            }
            if (name.equalsIgnoreCase("finalize")) {
                noArguments("finalize", arguments);
                destroy(object);
                return giveObject("finalize", gives, given, 0);
            }
            throw fail("not supported: the method " + q(name) + " of " + which + " of the class library");
        }

        /**
         * [MF] A message to an intrinsic class or a clone of one, as `to_intrinsic_class` of cobaltite-runtime: "newClass" (18.2.1, clintr0j),
         * "size", "sizeInBytes", "maximumSize", "storingObjects", "isComp5" of COBOLComp5, "containsCharacters" of cobolpicx and
         * "baseClass" (clintr01, clcmp507, clcmpx06, clpicx09, and the source of Personal COBOL for Windows 1.1).
         */
        private static Object toIntrinsicClass(Template template, String name, int gives, String given, Arg[] arguments) {
            String c = template.intrinsic().className;
            boolean isNumber = template.intrinsic() != Intrinsic.PIC_X;
            if (name.equalsIgnoreCase("size") || name.equalsIgnoreCase("sizeInBytes")) {
                noArguments(name, arguments);
                return giveInteger(name, gives, given, template.size());
            }
            if (name.equalsIgnoreCase("maximumSize") && isNumber) {
                noArguments(name, arguments);
                return giveWord(name, gives, given, 8);
            }
            if (name.equalsIgnoreCase("maximumSize")) {
                // That of intrinsic, maxnumberbytes, h"0FFFFFFF" (clintr0h, intrnsic.cbl and base.cbl of Personal COBOL for Windows 1.1).
                noArguments(name, arguments);
                return giveInteger(name, gives, given, 0x0FFFFFFF);
            }
            if (name.equalsIgnoreCase("storingObjects")) {
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, false, "PIC 99 COMP-5");
            }
            if ((name.equalsIgnoreCase("isComp5") && template.intrinsic().isComp5()) || (name.equalsIgnoreCase("containsCharacters") && !isNumber)) {
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, true, "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("baseClass")) {
                noArguments(name, arguments);
                return giveObject(name, gives, given, libraryClass(template.intrinsic().file));
            }
            if (name.equalsIgnoreCase("new")) {
                // Of low-values, as "withLength" by "new" (clintr0i, clpicx0p, picx.cbl).
                noArguments("new", arguments);
                return giveObject("new", gives, given, madeLibrary(new Value(template, new byte[template.size()]), false));
            }
            boolean withLength = !isNumber && (name.equalsIgnoreCase("withLength") || name.equalsIgnoreCase("withLengthValue"));
            if (name.equalsIgnoreCase("withValue") || withLength) {
                // clintr0q, clpicx0p, clpicx0q.
                String m = name.equalsIgnoreCase("withValue") ? "withValue" : name.equalsIgnoreCase("withLength") ? "withLength" : "withLengthValue";
                int expected = m.equals("withLengthValue") ? 2 : 1;
                if (arguments.length != expected) {
                    throw fail("the method " + q(m) + " has " + (expected == 2 ? "two parameters" : "one parameter"));
                }
                int size = m.equals("withValue") ? template.size() : sizeIn(m, arguments[0]);
                Arg value = m.equals("withValue") ? arguments[0] : m.equals("withLengthValue") ? arguments[1] : null;
                if (size == 0) {
                    throw fail("not supported: " + q(m) + " of " + c + " for data of 0 bytes, as \"newClass\", which it sends, makes a clone for 1 byte or more");
                }
                byte[] bytes = new byte[size];
                if (value != null) {
                    byte[] from = value.bytes();
                    if (from.length < size) {
                        throw fail(q(m) + " reads " + size + " bytes, but " + value.name + " has " + from.length + ", so it would read past its end");
                    }
                    bytes = java.util.Arrays.copyOf(from, size);
                    if (template.intrinsic() == Intrinsic.PIC_X) {
                        libraryBranch(q(m) + " of cobolpicx", "\"setValue\" of picx.cbl", "isDBCSStringLengthValue", bytes);
                    }
                }
                return giveObject(m, gives, given, madeLibrary(new Value(new Template(template.intrinsic(), size), bytes), false));
            }
            if (!name.equalsIgnoreCase("newClass")) {
                throw fail("not supported: the method " + q(name) + " of the intrinsic class " + c + " of the class library");
            }
            if (arguments.length != 1) {
                throw fail("the method \"newClass\" has one parameter");
            }
            int size = sizeIn("newClass", arguments[0]);
            // "the "maximumSize" method in the COBOLCOMPX class returns eight" (18.3.1), maxsize of comp5.cbl too.
            if (size == 0 || (isNumber && size > 8)) {
                throw fail("not supported: \"newClass\" of " + c + " for data of " + size
                        + " bytes, as it stores data of 1 to 8 bytes, or of a size which the class library reference does not tell");
            }
            return giveObject("newClass", gives, given, madeLibrary(new IntrinsicClass(new Template(template.intrinsic(), size)), true));
        }

        /**
         * [MF] A message to Association or to a clone of it ({@code clone}, else null), as `to_associations` of cobaltite-runtime: "newClass"
         * of Association, with templates for the key and data part (7.3), new instances, and what it tells of its parts.
         */
        private static Object toAssociations(AssociationClone clone, String name, int gives, String given, Arg[] arguments) {
            Template keys = clone != null ? clone.key() : null;
            Template data = clone != null ? clone.data() : null;
            boolean isKey = name.equalsIgnoreCase("key");
            if (isKey || name.equalsIgnoreCase("keyData")) {
                // "Return a new instance of Association with the key set to aKeyObject and the data set to low values or NULL depending on
                // whether it is storing an intrinsic or an object" (classn0k); "with the key set to aKey and the data set to aDatum" (classn0l).
                if (arguments.length != (isKey ? 1 : 2)) {
                    throw fail("the method " + q(name) + " of Association has " + (isKey ? "one" : "two") + " parameters");
                }
                long key = pairPart(name, arguments[0], keys);
                long datum;
                if (!isKey) {
                    datum = pairPart(name, arguments[1], data);
                } else if (data != null) {
                    datum = madeLibrary(new Value(data, new byte[data.size()]), false);
                } else {
                    datum = 0;
                }
                return giveObject(name, gives, given, madeLibrary(new Pair(keys, data, key, datum), false));
            }
            for (String m : List.of("getkeySize", "getDataSize", "getkeyTemplate", "getDataTemplate", "baseClass", "storingObjects")) {
                if (m.equalsIgnoreCase(name)) {
                    noArguments(name, arguments);
                    return associationTypes(keys, data, name, gives, given);
                }
            }
            if (clone != null) {
                throw fail("not supported: the method " + q(name) + " of a clone of Association of the class library");
            }
            if (!name.equalsIgnoreCase("newClass")) {
                throw fail("not supported: the method " + q(name) + " of the class Association of the class library");
            }
            if (arguments.length != 2) {
                throw fail("the method \"newClass\" of Association has two parameters");
            }
            Template keyTemplate = templateOrNull("newClass", arguments[0]);
            Template dataTemplate = templateOrNull("newClass", arguments[1]);
            return giveObject("newClass", gives, given, madeLibrary(new AssociationClone(keyTemplate, dataTemplate), true));
        }

        /**
         * [MF] What Association, a clone or an instance tells of its parts, as `association_types` of cobaltite-runtime (classn0c, classn0f,
         * classn04, classn0m, classn0d, classn0g, classn05, classn0n, classn02, classn0t). Of a part which is an object, the pages tell
         * neither its size nor its type.
         */
        private static Object associationTypes(Template keys, Template data, String name, int gives, String given) {
            if (name.equalsIgnoreCase("baseClass")) {
                return giveObject(name, gives, given, libraryClass(ASSOCIATION));
            }
            if (name.equalsIgnoreCase("storingObjects")) {
                return giveBoolean(name, gives, given, keys == null || data == null, "PIC 99 COMP-5");
            }
            boolean ofData = false;
            for (String m : List.of("getDataSize", "getDataTemplate", "dataSize", "dataType")) {
                ofData |= m.equalsIgnoreCase(name);
            }
            Template t = ofData ? data : keys;
            if (t == null) {
                throw fail("not supported: " + q(name) + " of an Association whose " + (ofData ? "data" : "key")
                        + " is an object, as its page does not tell what it gives back then");
            }
            for (String m : List.of("getDataSize", "getkeySize", "dataSize", "keySize")) {
                if (m.equalsIgnoreCase(name)) {
                    return giveWord(name, gives, given, t.size());
                }
            }
            return giveObject(name, gives, given, templateObject(t));
        }

        /** [MF] A key or data which an argument gives to an Association: an object or 0, or for a part which has a template, the data. */
        private static long pairPart(String method, Arg argument, Template template) {
            return template == null ? objectOf(method, argument) : elementIn(method, "an Association", argument, template);
        }

        /** [MF] The class object of a template: an intrinsic class, or the clone which "newClass" made. */
        private static long templateObject(Template t) {
            if (libraryClassOf(t.intrinsic().file) instanceof IntrinsicClass s && s.template().equals(t)) {
                return libraryClass(t.intrinsic().file);
            }
            for (int o = 0; o < all.size(); o++) {
                if (all.get(o).isClass && all.get(o).library instanceof IntrinsicClass s && s.template().equals(t)) {
                    return o + 1;
                }
            }
            throw new AssertionError("a clone which a template comes from is there");
        }

        /**
         * [MF] A message to an instance of Association or of a clone of it, as `to_association` of cobaltite-runtime: "Return the key" or "the
         * data for this association" (classn0e, classn0b), "Set the key" or "the data" (classn0r, classn0q), and what it tells of its parts.
         */
        private static Object toAssociation(Pair p, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            boolean isKey = name.equalsIgnoreCase("getkey");
            if (isKey || name.equalsIgnoreCase("getData")) {
                noArguments(name, arguments);
                return giveElement(name, gives, given, givenArea, isKey ? p.key : p.datum, isKey ? p.keys : p.data);
            }
            boolean setsKey = name.equalsIgnoreCase("setkey");
            if (setsKey || name.equalsIgnoreCase("setData")) {
                Arg a = one(name, arguments);
                givesNothing(name, gives, given);
                if (setsKey) {
                    // A Dictionary "ofAssociations" finds the associations by their keys (cldict0r), in the places of its table (`hashing`).
                    long k = pairPart(name, a, p.keys);
                    keySettable("setkey", p, k);
                    p.key = k;
                } else {
                    p.datum = pairPart(name, a, p.data);
                }
                return null;
            }
            for (String m : List.of("keySize", "dataSize", "keyType", "dataType")) {
                if (m.equalsIgnoreCase(name)) {
                    noArguments(name, arguments);
                    return associationTypes(p.keys, p.data, name, gives, given);
                }
            }
            Value key = p.keys != null ? (Value) libraryOf(p.key) : null;
            Value datum = p.data != null ? (Value) libraryOf(p.datum) : null;
            if (name.equalsIgnoreCase("hash")) {
                // (classn0j): the hash of the key (associtn.cbl of Personal COBOL 1.1).
                noArguments("hash", arguments);
                if (key == null) {
                    throw fail("not supported: \"hash\" of an Association whose key is an object, which is the hash of the key: that of Base is \"based on object handles\""
                            + " (clvalu00), and that of a CharacterArray no page tells");
                }
                Integer hash = hashOf(key.template(), key.bytes());
                if (hash == null) {
                    throw fail("not supported: \"hash\" of an Association whose key is " + key.template().intrinsic().className
                            + " data whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then");
                }
                return giveInteger("hash", gives, given, hash);
            }
            if (name.equalsIgnoreCase("equalbyLengthValue") || name.equalsIgnoreCase("lessThanbyLengthValue") || name.equalsIgnoreCase("GreaterThanbyLengthValue")) {
                // (classn0a, classn0o, classn0i): the method of the template of the key with the size of the key, or of a key which is an object
                // "equal", "lessThan" or "greaterThan" (associtn.cbl).
                if (arguments.length != 2) {
                    throw fail("the method " + q(name) + " has two parameters");
                }
                if (key != null) {
                    int n = sizeIn(name, arguments[0]);
                    if (n != key.template().size()) {
                        throw fail("not supported: " + q(name) + " of an Association whose key has " + key.template().size() + " bytes with the length " + n
                                + ", as associtn.cbl compares the size of the key, and the page tells of aLength");
                    }
                    return toIntrinsicData(key.template(), key.bytes().clone(), null, all.get((int) p.key - 1), name, gives, given, givenArea, arguments);
                }
                long o = objectOf(name, arguments[1]);
                if (name.equalsIgnoreCase("equalbyLengthValue")) {
                    return giveBoolean(name, gives, given, areEqual(name, p.key, o), "PIC 99 COMP-5");
                }
                throw fail("not supported: " + q(name)
                        + " of an Association whose key is an object, which compares it by \"lessThan\" or \"greaterThan\" of the key (associtn.cbl), which is not executed from the class library");
            }
            if (name.equalsIgnoreCase("getValue") || name.equalsIgnoreCase("setValue")) {
                // (classn0h, classn0s): the bytes of the key and then those of the data, as Association inherits them from Intrinsic (intrnsic.cbl).
                if (key == null || datum == null) {
                    throw fail("not supported: " + q(name) + " of an Association whose key or data is an object, whose bytes are an object handle, which no page tells");
                }
                int ks = key.template().size();
                int ds = datum.template().size();
                if (name.equalsIgnoreCase("getValue")) {
                    noArguments("getValue", arguments);
                    byte[] both = java.util.Arrays.copyOf(key.bytes(), ks + ds);
                    System.arraycopy(datum.bytes(), 0, both, ks, ds);
                    return giveBytes("getValue", gives, given, givenArea, both);
                }
                Arg value = one("setValue", arguments);
                givesNothing("setValue", gives, given);
                byte[] from = value.bytes();
                if (from.length < ks + ds) {
                    throw fail("\"setValue\" reads " + (ks + ds) + " bytes, the size of the Association, but " + value.name + " has " + from.length + ", so it would read past its end");
                }
                long newKey = madeLibrary(new Value(key.template(), java.util.Arrays.copyOfRange(from, 0, ks)), false);
                keySettable("setValue", p, newKey);
                p.key = newKey;
                p.datum = madeLibrary(new Value(datum.template(), java.util.Arrays.copyOfRange(from, ks, ks + ds)), false);
                return null;
            }
            if (name.equalsIgnoreCase("displayKey") || name.equalsIgnoreCase("displayData")) {
                // (classn08, classn07): "display" of the key or the data (associtn.cbl).
                noArguments(name, arguments);
                givesNothing(name, gives, given);
                long part = name.equalsIgnoreCase("displayKey") ? p.key : p.datum;
                if (part == 0) {
                    return toNil("display", gives, given, new Arg[0]);
                }
                Instance i = all.get((int) part - 1);
                if (i.library instanceof Value v) {
                    return toIntrinsicData(v.template(), v.bytes().clone(), null, i, "display", gives, given, givenArea, new Arg[0]);
                }
                if (i.library != null) {
                    return toLibrary(i, "display", gives, given, givenArea, new Arg[0]);
                }
                throw fail("not supported: " + q(name) + " of an Association whose part is an object written in COBOL, whose \"display\" is not executed from the class library");
            }
            if (name.equalsIgnoreCase("asCharacterArray")) {
                // (classn01): "(", the "description" of the key, "->", that of the data and ")" (associtn.cbl), only of numbers of one template.
                noArguments("asCharacterArray", arguments);
                if (key == null || datum == null) {
                    throw fail("not supported: \"asCharacterArray\" of an Association whose key or data is an object, as no page tells the \"description\" of every object");
                }
                Template s = key.template();
                if (!s.equals(datum.template()) || s.intrinsic() == Intrinsic.PIC_X) {
                    throw fail("not supported: \"asCharacterArray\" of an Association of a key of " + s.intrinsic().className + " and data of "
                            + datum.template().intrinsic().className + ", as associtn.cbl of Personal COBOL 1.1 describes the data as data of the template of the key,"
                            + " and the \"description\" of cobolpicx no page tells (clpicx0e)");
                }
                java.io.ByteArrayOutputStream text = new java.io.ByteArrayOutputStream();
                text.write('(');
                byte[][] parts = {key.bytes(), datum.bytes()};
                for (int i = 0; i < 2; i++) {
                    if (s.intrinsic() == Intrinsic.S_COMP_5 && signedIn(parts[i]).signum() < 0) {
                        throw fail("not supported: \"asCharacterArray\" of an Association of negative SignedCobolComp5 data, as the pages tell \"no leading zeroes\""
                                + " (clscm501, clscm502) but not how the sign shows");
                    }
                    text.writeBytes(digitsOf(numberIn(s.intrinsic(), parts[i])));
                    text.writeBytes(i == 0 ? new byte[] {'-', '>'} : new byte[] {')'});
                }
                return giveObject("asCharacterArray", gives, given, newCharacters(text.toByteArray(), false));
            }
            if (name.equalsIgnoreCase("deepFinalizeWithDepth")) {
                // (classn09, clcoll0m, deepFinalize of associtn.cbl)
                Arg depthArg = one(name, arguments);
                Long depth = wordIn(depthArg);
                if (depth == null) {
                    throw fail("the method \"deepFinalizeWithDepth\" takes a depth in PIC 9(9) COMP-5, but " + depthArg.name + " is not described so");
                }
                if (depth < 1) {
                    throw fail("not supported: \"deepFinalizeWithDepth\" of a depth of " + depth + ", as the pages tell what depths 1 and 2 do (clcoll0m)");
                }
                List<Long> parts = new ArrayList<>();
                if (p.keys == null && p.key != 0) {
                    parts.add(p.key);
                }
                if (p.data == null && p.datum != 0) {
                    parts.add(p.datum);
                }
                if (parts.size() == 2 && parts.get(0).equals(parts.get(1))) {
                    throw fail("not supported: \"deepFinalizeWithDepth\" of an Association whose key and data are the same object, which it would finalize twice");
                }
                for (long o : parts) {
                    if (depth > 1 && isCollection(o)) {
                        throw fail("not supported: \"deepFinalizeWithDepth\" of a depth of " + depth
                                + " of an Association which holds a collection, as its page tells only that it destroys the key and the value (classn09)");
                    }
                    String c = ownMethod(o, "finalize");
                    if (c != null) {
                        throw fail("not supported: \"deepFinalizeWithDepth\" of an Association which holds an object of " + c
                                + ", which has a method \"finalize\" of its own: methods written in COBOL are not executed from the class library");
                    }
                }
                for (long o : parts) {
                    destroy(all.get((int) o - 1));
                }
                for (Instance i : all) {
                    if (i.library == p) {
                        destroy(i);
                    }
                }
                return giveObject(name, gives, given, 0);
            }
            if (name.equalsIgnoreCase("deepCopy")) {
                throw fail("not supported: \"deepCopy\" of an Association, whose page tells \"Return the type of data being stored in this association\" (classn06), the"
                        + " text of another method, in Server Express 2.0, 4.0 SP2, 5.0 and 5.1 alike, and of which Personal COBOL 1.1 has no method in associtn.cbl, intrnsic.cbl or base.cbl");
            }
            throw fail("not supported: the method " + q(name) + " of an instance of Association of the class library");
        }

        /** [MF] The template which an argument refers to, or null for null. */
        private static Template templateOrNull(String method, Arg argument) {
            String notOne = "the method " + q(method) + " takes an intrinsic class, a clone of one or null, but " + argument.name + " is not one";
            if (!argument.isObject()) {
                throw fail(notOne);
            }
            if (argument.object == 0) {
                return null;
            }
            if (libraryOf(argument.object) instanceof IntrinsicClass t) {
                return t.template();
            }
            throw fail(notOne);
        }

        /** [MF] The template of "ofValues", which has to be an intrinsic class or a clone of one. */
        private static Template templateOf(String method, String which, Arg argument) {
            Template t = argument.isObject() && libraryOf(argument.object) instanceof IntrinsicClass c ? c.template() : null;
            if (t == null) {
                throw fail("not supported: " + q(method) + " of " + which + " with " + argument.name
                        + " as the template: only an intrinsic class or a clone of one which \"newClass\" made is executed");
            }
            return t;
        }

        /** [MF] The element which an argument gives to a collection: an object, or for one "ofValues" its data (clintr0j). */
        private static long elementIn(String method, String which, Arg argument, Template values) {
            if (values == null) {
                return elementOf(method, which, argument);
            }
            return madeLibrary(new Value(values, valueBytes(method, which, argument, values)), false);
        }

        private static byte[] valueBytes(String method, String which, Arg argument, Template t) {
            if (argument.isObject()) {
                throw fail(q(method) + " of " + which + " of values of " + t.intrinsic().className + " takes data, but " + argument.name
                        + " is an object reference: \"You can't mix objects and intrinsics inside a single collection\" (7.2)");
            }
            byte[] bytes = argument.bytes();
            if (bytes.length != t.size()) {
                throw fail(q(method) + " of " + which + " of values of " + t.size() + " bytes with " + argument.name + ", which has " + bytes.length
                        + ": \"only data of the same length can be stored in collections\" (clintr0j)");
            }
            return bytes;
        }

        /** [MF] What a method of a collection gives back of an element: an object, or of one "ofValues" its data (7.2). */
        private static Object giveElement(String method, int gives, String given, Area givenArea, long element, Template values) {
            if (values == null) {
                return giveObject(method, gives, given, element);
            }
            if (element == 0) {
                throw fail("not supported: " + q(method)
                        + " of a collection of values which gives back no element, as the class library reference does not tell what it puts into the data then");
            }
            Value v = (Value) libraryOf(element);
            if (gives != GIVES_NOTHING && (gives == GIVES_OBJECT || givenArea == null || givenArea.size != values.size())) {
                throw fail(q(method) + " gives back data of " + values.size() + " bytes, but " + given + " is not data of that length");
            }
            return giveBytes(method, gives, given, givenArea, v.bytes());
        }

        /** [MF] The key or the data which an argument gives to a Dictionary: an object or null, or data for a template (7.3). */
        private static long partIn(String method, Arg argument, Template template) {
            return template == null ? objectOf(method, argument) : elementIn(method, "a Dictionary", argument, template);
        }

        /** [MF] "this instance divided into substrings by white space", any character with ASCII value <= 32 (clchar1b). */
        private static List<byte[]> subStrings(byte[] text) {
            List<byte[]> out = new ArrayList<>();
            int start = 0;
            for (int i = 0; i <= text.length; i++) {
                if (i == text.length || (text[i] & 0xFF) <= ' ') {
                    if (i > start) {
                        out.add(java.util.Arrays.copyOfRange(text, start, i));
                    }
                    start = i + 1;
                }
            }
            return out;
        }

        /** [MF] The lines of a string, "delimeted by the linefeed character" (clchar09). */
        private static List<byte[]> lines(byte[] text) {
            // None of no length, as chararry.cbl and picx.cbl make them.
            List<byte[]> out = new ArrayList<>();
            int start = 0;
            for (int i = 0; i <= text.length; i++) {
                if (i == text.length || text[i] == '\n') {
                    if (i > start) {
                        out.add(java.util.Arrays.copyOfRange(text, start, i));
                    }
                    start = i + 1;
                }
            }
            return out;
        }


        /** [MF] A message to the class CharacterArray or ByteArray, as `to_texts` of cobaltite-runtime. */
        private static Object toTexts(boolean isBytes, String name, int gives, String given, Arg[] arguments) {
            String className = isBytes ? "ByteArray" : "CharacterArray";
            byte[] characters;
            if (name.equalsIgnoreCase("withValue")) {
                // "Returns an instance of CharacterArray with the value of null-terminated string lnkString" (clchar1g, clbyar1f).
                if (arguments.length != 1) {
                    throw fail("the method \"withValue\" has one parameter");
                }
                byte[] bytes = arguments[0].bytes();
                int end = indexOf(bytes, new byte[] {0}, 1);
                if (bytes.length == 0 || end == 0) {
                    throw fail("the method \"withValue\" takes a string which ends with a null, but " + arguments[0].name + " has none");
                }
                characters = java.util.Arrays.copyOf(bytes, end - 1);
            } else if (name.equalsIgnoreCase("withSpaceOrNullTerminator")) {
                // "with the value of null or space-terminated string lnkString" (clchar1i, clbyar1h).
                if (arguments.length != 1) {
                    throw fail("the method " + q(name) + " has one parameter");
                }
                byte[] bytes = arguments[0].bytes();
                int end = -1;
                for (int i = 0; i < bytes.length && end < 0; i++) {
                    end = bytes[i] == 0 || bytes[i] == ' ' ? i : -1;
                }
                if (end < 0) {
                    throw fail("the method " + q(name) + " takes a string which ends with a null or a space, but " + arguments[0].name + " has none");
                }
                characters = java.util.Arrays.copyOf(bytes, end);
            } else if (name.equalsIgnoreCase("withLengthValue") || name.equalsIgnoreCase("withByteLengthValue")) {
                // "Returns a new CharacterArray instance of length lnkSize and value lnkValue" (clchar1f, clchar1h,
                // clbyar1e, clbyar1g).
                if (arguments.length != 2) {
                    throw fail("the method " + q(name) + " has two parameters");
                }
                int size = sizeIn(name, arguments[0]);
                byte[] bytes = arguments[1].bytes();
                if (size > bytes.length) {
                    throw fail("not supported: " + q(name) + " with " + size + " bytes of " + arguments[1].name + ", which has " + bytes.length
                            + ": what is after it is not read");
                }
                characters = java.util.Arrays.copyOf(bytes, size);
            } else if (name.equalsIgnoreCase("fromBuffer")) {
                // To "the last non-space and non-null character" (clchar0n, clbyar0m).
                if (arguments.length != 2) {
                    throw fail("the method \"fromBuffer\" has two parameters");
                }
                int size = sizeIn("fromBuffer", arguments[0]);
                byte[] bytes = arguments[1].bytes();
                if (size > bytes.length) {
                    throw fail("not supported: \"fromBuffer\" with " + size + " bytes of " + arguments[1].name + ", which has " + bytes.length
                            + ": what is after it is not read");
                }
                int end = size;
                while (end > 0 && (bytes[end - 1] == ' ' || bytes[end - 1] == 0)) {
                    end--;
                }
                characters = java.util.Arrays.copyOf(bytes, end);
            } else if (name.equalsIgnoreCase("withAll")) {
                // "Returns a new instance with the same size and value as CharacterArray instance lnkObject" (clchar1d).
                characters = stringOf("withAll", isBytes, one("withAll", arguments));
            } else if (name.equalsIgnoreCase("ofReferences")) {
                // "Raises an exception as "ofReferences" is not a valid message for CharacterArray" (clchar15, clbyar14).
                throw raised("\"ofReferences\" is not a valid message for " + className);
            } else if (name.equalsIgnoreCase("new") || name.equalsIgnoreCase("withLength")) {
                // "Returns a new CharacterArray instance of length lnkSize. The contents are undefined" (clchar14, clchar1e, clbyar13, clbyar1d).
                if (arguments.length != 1) {
                    throw fail("the method " + q(name) + " has one parameter");
                }
                Characters u = new Characters(new byte[sizeIn(name, arguments[0])], isBytes);
                java.util.Arrays.fill(u.bytes, (byte) ' ');
                u.undefined = true;
                return giveObject(name, gives, given, madeLibrary(u, false));
            } else if (name.equalsIgnoreCase("withSpaceTerminator") && !isBytes) {
                // To the first space, as chararry.cbl of Personal COBOL for Windows 1.1 has it, whose page tells of a null (clchar1j).
                Arg value = one("withSpaceTerminator", arguments);
                byte[] bytes = value.bytes();
                int end = -1;
                for (int i = 0; i < bytes.length && end < 0; i++) {
                    end = bytes[i] == ' ' ? i : -1;
                }
                if (end < 0) {
                    throw fail("the method \"withSpaceTerminator\" takes a string which ends with a space, but " + value.name + " has none");
                }
                characters = java.util.Arrays.copyOf(bytes, end);
            } else if (name.equalsIgnoreCase("withSpaceTerminator")) {
                throw fail("not supported: \"withSpaceTerminator\" of ByteArray, whose name tells of a space at the end, but whose page tells of a null-terminated string (clbyar1i), and no source of ByteArray tells which");
            } else if (name.equalsIgnoreCase("ofValues") && !isBytes) {
                // The template "is not used" (clchar16): chararry.cbl gives what "new" gives.
                if (arguments.length != 2) {
                    throw fail("the method \"ofValues\" has two parameters");
                }
                if (!arguments[0].isObject()) {
                    throw fail("the method \"ofValues\" takes a template, an object reference, first, but " + arguments[0].name + " is not one");
                }
                Characters u = new Characters(new byte[sizeIn(name, arguments[1])], false);
                java.util.Arrays.fill(u.bytes, (byte) ' ');
                u.undefined = true;
                return giveObject(name, gives, given, madeLibrary(u, false));
            } else if (name.equalsIgnoreCase("ofValues")) {
                throw fail("not supported: \"ofValues\" of ByteArray, as its page tells only that the template is not used (clbyar15), not what it makes, and no source of ByteArray tells it");
            } else if (refusedTextMethod(isBytes, name) != null) {
                throw fail(refusedTextMethod(isBytes, name));
            } else {
                throw fail("not supported: the method " + q(name) + " of the class " + className + " of the class library");
            }
            chararryBranch(isBytes, name, characters);
            return giveObject(name, gives, given, newCharacters(characters, isBytes));
        }

        /** [MF] Why a method of CharacterArray which only Server Express 4.0 SP2 has is not executed, or null, as `refused_text_method` of cobaltite-runtime. */
        private static String refusedTextMethod(boolean isBytes, String name) {
            if (isBytes) {
                return null;
            }
            String[][] dbcs = {{"getDBCSClass", "clchar1k, clchar1l"}, {"getSBCSClass", "clchar1m, clchar1n"}, {"asDBKatakana", "clchar1o"}, {"asDoubleByte", "clchar1p"},
                    {"asHiragana", "clchar1q"}, {"asSBKatakana", "clchar1r"}, {"asSingleByte", "clchar1s"}};
            for (String[] d : dbcs) {
                if (name.equalsIgnoreCase(d[0])) {
                    return "not supported: \"" + d[0] + "\" of CharacterArray, a method of double-byte environments (" + d[1]
                            + "), as no page tells what makes a run one (cldbar00, clbase14, lhdbcs01, lhedbc01)";
                }
            }
            if (name.equalsIgnoreCase("charLengthInBytes")) {
                return "not supported: \"charLengthInBytes\" of CharacterArray, as which characters are double-byte depends on a code page, which no page names (clchar0c)";
            } else if (name.equalsIgnoreCase("AsUnicode")) {
                return "not supported: \"AsUnicode\" of CharacterArray, which \"Returns a unicode string\" (clchar1t), as no page tells its encoding nor its class";
            } else if (name.equalsIgnoreCase("ToOEM") || name.equalsIgnoreCase("ToOEMInLine")) {
                return "not supported: the methods \"ToOEM\" and \"ToOEMInLine\" of CharacterArray, which translate into \"the OEM-defined character set\" (clchar1w, clchar1x), as no page tells which one that is";
            } else if (name.equalsIgnoreCase("fromResource")) {
                return "not supported: \"fromResource\" of CharacterArray, which loads a string \"from a resource\" of a module (clchar1u), as no page tells what a resource is on this system";
            } else if (name.equalsIgnoreCase("initializeClassExtension")) {
                return "not supported: \"initializeClassExtension\" of CharacterArray, whose page holds the texts of other methods (clchar1v)";
            }
            return null;
        }

        /** [MF] What a comparison of a CharacterArray or ByteArray compares with, as `compared_with` of cobaltite-runtime. */
        private static byte[] comparedWith(String method, Arg argument) {
            if (!argument.isObject()) {
                throw fail("the method " + q(method) + " takes a CharacterArray or a ByteArray, but " + argument.name + " is not an object reference");
            }
            Instance o = argument.object == 0 ? null : all.get((int) argument.object - 1);
            Object library = o == null || o.isGone ? null : o.library;
            if (library instanceof Characters c && c.undefined) {
                throw fail("not supported: " + q(method) + " with " + argument.name + ", a " + c.name()
                        + " whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)");
            }
            if (library instanceof Characters c) {
                return c.bytes.clone();
            }
            if (library instanceof Value v && v.template().intrinsic() == Intrinsic.PIC_X) {
                return v.bytes().clone();
            }
            throw fail("not supported: " + q(method) + " with " + argument.name + ", which does not refer to a CharacterArray, a ByteArray or an instance of cobolpicx");
        }

        /** [MF] The first compareLength bytes of compareValue, as `by_length_value` of cobaltite-runtime. */
        private static byte[] byLengthValue(String method, Arg[] arguments) {
            if (arguments.length != 2) {
                throw fail("the method " + q(method) + " has two parameters");
            }
            int n = sizeIn(method, arguments[0]);
            byte[] given = arguments[1].bytes();
            if (given.length < n) {
                throw fail(q(method) + " reads " + n + " bytes of " + arguments[1].name + ", which has " + given.length + ", so it would read past its end");
            }
            if (n == 0) {
                throw fail("not supported: " + q(method) + " with the length 0, as the data it compares with has at least one byte");
            }
            return java.util.Arrays.copyOf(given, n);
        }

        /** [MF] "equalsIgnoreCase" of CharacterArray and ByteArray, as `equal_ignoring_case` of cobaltite-runtime. */
        private static boolean equalIgnoringCase(boolean isBytes, String method, byte[] x, byte[] y) {
            String which = isBytes ? "a ByteArray" : "a CharacterArray";
            byte[] a = folded(x, true, method, which);
            byte[] b = folded(y, true, method, which);
            boolean isEqual = compareCharacters(a, b) == 0;
            if (isEqual && a.length != b.length && isBytes) {
                throw fail("not supported: " + q(method) + " of ByteArrays of " + a.length + " and " + b.length
                        + " bytes which differ only by spaces at the end, as chararry.cbl gives true then and picx.cbl, of cobolpicx, which \"provides the same functionality as ByteArray\" (clbyar00), false");
            }
            return isEqual;
        }

        /** [MF] Characters between quotation marks, as "description" of chararry.cbl gives them. */
        private static byte[] quoted(byte[] characters) {
            byte[] made = new byte[characters.length + 2];
            made[0] = '"';
            System.arraycopy(characters, 0, made, 1, characters.length);
            made[made.length - 1] = '"';
            return made;
        }

        /** [MF] The orders for which a comparison of a CharacterArray gives true, {} for "compareTo", or null if it is none, as `compared` of cobaltite-runtime. */
        private static int[] compared(String name) {
            Object[][] kinds = {{"compareTo", new int[] {}}, {"greaterThan", new int[] {1}}, {"lessThan", new int[] {-1}}, {"greaterThanOrEqual", new int[] {1, 0}},
                    {"lessThanOrEqual", new int[] {-1, 0}}, {"GreaterThanbyLengthValue", new int[] {1}}, {"lessThanbyLengthValue", new int[] {-1}}};
            for (Object[] c : kinds) {
                if (name.equalsIgnoreCase((String) c[0])) {
                    return (int[]) c[1];
                }
            }
            return null;
        }

        /** [MF] A message to a CharacterArray or ByteArray, as `to_character_array` of cobaltite-runtime. */
        private static Object toCharacters(Instance object, Characters c, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            byte[] characters = c.bytes;
            String which = "a " + c.name();
            byte[] made = null;
            if (name.equalsIgnoreCase("display")) {
                // "Display the value of this instance" (clchar0k, clbyar0j).
                noArguments("display", arguments);
                givesNothing("display", gives, given);
                System.out.print(textOf(characters));
                return null;
            } else if (name.equalsIgnoreCase("equal") || name.equalsIgnoreCase("equalsIgnoreCase")) {
                // (clchar0l, clbyar0k; clchar0m, clbyar0l)
                byte[] others = stringOf(name, c.isBytes, one(name, arguments));
                boolean isEqual = name.equalsIgnoreCase("equal")
                        ? compareCharacters(characters, others) == 0
                        : equalIgnoringCase(c.isBytes, name, characters, others);
                return giveBoolean(name, gives, given, isEqual, "PIC 99 COMP-5");
            } else if (name.equalsIgnoreCase("equalsIgnoreCasebyLengthValue")) {
                // (clchar17, clbyar16) by chararry.cbl.
                byte[] others = byLengthValue(name, arguments);
                chararryBranch(c.isBytes, name, others);
                boolean isEqual = equalIgnoringCase(c.isBytes, name, characters, others);
                return giveBoolean(name, gives, given, isEqual, "PIC 99 COMP-5");
            } else if (compared(name) != null) {
                // (clchar0e, clchar0s, clchar0z, clchar0t, clchar10, clchar0v, clchar11; clbyar0d, clbyar0r, clbyar0y, clbyar0s, clbyar0z, clbyar0u,
                // clbyar10) as alphanumeric items, by chararry.cbl and picx.cbl.
                int[] wanted = compared(name);
                byte[] others = name.toLowerCase().endsWith("bylengthvalue") ? byLengthValue(name, arguments) : comparedWith(name, one(name, arguments));
                int order = Integer.signum(compareCharacters(characters, others));
                if (wanted.length == 0) {
                    return giveInteger(name, gives, given, order);
                }
                boolean is = false;
                for (int w : wanted) {
                    is |= w == order;
                }
                return giveBoolean(name, gives, given, is, "PIC 99 COMP-5");
            } else if (name.equalsIgnoreCase("hash")) {
                // (clchar0x, clbyar0w) by chararry.cbl and picx.cbl.
                noArguments(name, arguments);
                Integer value = hashOf(new Template(Intrinsic.PIC_X, characters.length), characters);
                if (value == null) {
                    throw fail("not supported: \"hash\" of " + which + " whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then");
                }
                return giveInteger(name, gives, given, value);
            } else if (name.equalsIgnoreCase("description") && !c.isBytes) {
                // (clchar0j) between quotation marks, by chararry.cbl.
                noArguments(name, arguments);
                made = quoted(characters);
            } else if (name.equalsIgnoreCase("description")) {
                throw fail("not supported: \"description\" of a ByteArray, as its page does not tell it (clbyar0i), and no source of ByteArray does: chararry.cbl gives a string of the class of the receiver, picx.cbl a CharacterArray");
            } else if (name.equalsIgnoreCase("getAddress")) {
                throw fail("not supported: \"getAddress\" of " + which + ", which gives \"the address of the value in this instance\" (" + (c.isBytes ? "clbyar0n" : "clchar0o")
                        + "), as the characters of objects of the class library are not in storage of the run which a pointer addresses");
            } else if (name.equalsIgnoreCase("getValueWithSizeAtPosition")) {
                throw fail("not supported: \"getValueWithSizeAtPosition\" of " + which + ", as its page does not tell whether the position lnkOffset counts from 0 or from 1 ("
                        + (c.isBytes ? "clbyar0v" : "clchar0w") + "), the same in Server Express 2.0, and chararry.cbl of Personal COBOL for Windows 1.1 has no such method");
            } else if (name.equalsIgnoreCase("asPicX")) {
                // (clchar08, clbyar08) a clone of cobolpicx for its length, as chararry.cbl makes it.
                noArguments(name, arguments);
                if (characters.length == 0) {
                    throw fail("not supported: \"asPicX\" of " + which + " of no characters, as \"newClass\" of cobolpicx, which it sends, makes a clone for 1 byte or more");
                }
                libraryBranch("\"asPicX\" of " + which, "\"setValue\" of picx.cbl", "isDBCSStringLengthValue", characters);
                return giveObject(name, gives, given, madeLibrary(new Value(new Template(Intrinsic.PIC_X, characters.length), characters.clone()), false));
            } else if (name.equalsIgnoreCase("asCOMP5Object")) {
                // (clchar03, clbyar03) what "asCOMP5" gives, in an instance of COBOLComp5.
                noArguments(name, arguments);
                int value;
                try {
                    value = digitsValue(characters, which);
                } catch (RuntimeException e) {
                    throw fail("not supported: \"asCOMP5Object\" of " + which + " which is not only digits of a number up to 999999999, as the class library reference does not tell what it does then");
                }
                byte[] bytes = numberBytes(Intrinsic.COMP_5, java.math.BigInteger.valueOf(value), 4);
                return giveObject(name, gives, given, madeLibrary(new Value(new Template(Intrinsic.COMP_5, 4), bytes), false));
            } else if (name.equalsIgnoreCase("asHEX")) {
                // "Assumes contents of this instance are hexadecimal numbers and returns as a PIC 9(9) COMP-5" (clchar04, clbyar04; cldbar06),
                // the same in Server Express 2.0 and 4.0 SP2: of other contents, and of more digits than PIC 9(9) COMP-5 holds, the pages do not tell.
                noArguments("asHEX", arguments);
                boolean isHex = characters.length >= 1 && characters.length <= 8;
                for (byte b : characters) {
                    isHex &= (b >= '0' && b <= '9') || (b >= 'a' && b <= 'f') || (b >= 'A' && b <= 'F');
                }
                if (!isHex) {
                    throw fail("not supported: \"asHEX\" of " + which + " which does not hold one to eight hexadecimal digits, as its page does not tell what it gives back then");
                }
                return giveWord("asHEX", gives, given, Long.parseLong(new String(characters, java.nio.charset.StandardCharsets.US_ASCII), 16));
            } else if (name.equalsIgnoreCase("isCompatible")) {
                // "Returns true (1) if this collection and aCollection are compatible ... An exception will be raised if the collections are
                // incompatible" (clchar0y, clbyar0x): one of the same class is; which others are, the pages do not tell.
                // chararry.cbl gives true whatever aCollection is; of ByteArray, which has no source, one of the same class is.
                Arg other = one("isCompatible", arguments);
                long o = objectOf("isCompatible", other);
                if (c.isBytes && !(libraryOf(o) instanceof Characters oc && oc.isBytes == c.isBytes && !oc.undefined)) {
                    throw fail("not supported: \"isCompatible\" of " + which + " with " + other.name + ", which is not " + which
                            + ", as the pages do not tell which collections are compatible");
                }
                return giveBoolean("isCompatible", gives, given, true, "PIC 99 COMP-5");
            } else if (name.equalsIgnoreCase("getValue")) {
                // (clchar0p, clbyar0o)
                noArguments("getValue", arguments);
                return giveBytes("getValue", gives, given, givenArea, characters);
            } else if (name.equalsIgnoreCase("getValueZ") || name.equalsIgnoreCase("asParameter")) {
                // With "one extra byte for the null byte" (clchar0r, clchar07, clbyar0q, clbyar07).
                noArguments(name, arguments);
                return giveBytes(name, gives, given, givenArea, java.util.Arrays.copyOf(characters, characters.length + 1));
            } else if (name.equalsIgnoreCase("getValueWithSize")) {
                // (clchar0q, clbyar0p)
                int size = sizeIn(name, one(name, arguments));
                if (size > characters.length) {
                    throw fail("not supported: \"getValueWithSize\" of " + size + " bytes of " + which + " of " + characters.length
                            + ", as the class library reference does not tell what it gives after them");
                }
                return giveBytes(name, gives, given, givenArea, java.util.Arrays.copyOf(characters, size));
            } else if (name.equalsIgnoreCase("setValue")) {
                // "reads the same number of bytes from lnkstring as the current size" (clchar19, clbyar18).
                Arg value = one("setValue", arguments);
                byte[] bytes = value.bytes();
                if (bytes.length < characters.length) {
                    throw fail("not supported: \"setValue\" reads " + characters.length + " characters from " + value.name + ", which has "
                            + bytes.length + ": what is after it is not read");
                }
                chararryBranch(c.isBytes, name, java.util.Arrays.copyOf(bytes, characters.length));
                c.bytes = java.util.Arrays.copyOf(bytes, characters.length);
                return null;
            } else if (name.equalsIgnoreCase("moveValue") || name.equalsIgnoreCase("resetValue")) {
                // (clchar12, clbyar11; clchar18, clbyar17)
                Arg other = one(name, arguments);
                givesNothing(name, gives, given);
                byte[] others = stringOf(name, c.isBytes, other);
                if (name.equalsIgnoreCase("moveValue")) {
                    byte[] moved = new byte[characters.length];
                    java.util.Arrays.fill(moved, (byte) ' ');
                    System.arraycopy(others, 0, moved, 0, Math.min(others.length, moved.length));
                    others = moved;
                }
                c.bytes = others;
                return null;
            } else if (name.equalsIgnoreCase("atPut")) {
                // (clchar0b, clbyar0b)
                if (arguments.length != 2) {
                    throw fail("the method \"atPut\" has two parameters");
                }
                givesNothing("atPut", gives, given);
                int i = at("atPut", arguments[0], characters, which);
                byte[] bytes = arguments[1].bytes();
                if (bytes.length != 1) {
                    throw fail("the method \"atPut\" takes a character in PIC X, but " + arguments[1].name + " has " + bytes.length + " bytes");
                }
                chararryBranch(c.isBytes, name, bytes);
                byte[] changed = characters.clone();
                changed[i] = bytes[0];
                c.bytes = changed;
                return null;
            } else if (name.equalsIgnoreCase("at")) {
                // A character (clarry01).
                int i = at("at", one("at", arguments), characters, which);
                if (gives != GIVES_NOTHING && givenArea != null && givenArea.size != 1) {
                    throw fail("not supported: \"at\" of " + which + " into " + given + ", which has " + givenArea.size
                            + " bytes, as the class library reference does not tell what it puts after the character");
                }
                return giveBytes("at", gives, given, givenArea, new byte[] {characters[i]});
            } else if (name.equalsIgnoreCase("sizeInBytes") || name.equalsIgnoreCase("size")) {
                // (clchar1a, clbyar19, clseqn11)
                noArguments(name, arguments);
                return giveInteger(name, gives, given, characters.length);
            } else if (name.equalsIgnoreCase("containsCharacters")) {
                // (clchar0h, clbyar0g)
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, true, "PIC 99 COMP-5");
            } else if (name.equalsIgnoreCase("asCOMP5")) {
                noArguments(name, arguments);
                return giveInteger(name, gives, given, digitsValue(characters, which));
            } else if (name.equalsIgnoreCase("indexOfSubCollection")) {
                // (clchar13, clbyar12)
                if (arguments.length != 2) {
                    throw fail("the method " + q(name) + " has two parameters");
                }
                byte[] search = stringOf(name, c.isBytes, arguments[0]);
                long from = indexIn(name, arguments[1]);
                if (from < 1 || from > characters.length || search.length == 0) {
                    throw fail("not supported: " + q(name) + " of " + which + " of " + characters.length + " characters from " + from
                            + ", or of an empty string, as the class library reference does not tell what it does then");
                }
                return giveInteger(name, gives, given, indexOf(characters, search, (int) from));
            } else if (name.equalsIgnoreCase("asCharacterArray") && !c.isBytes || name.equalsIgnoreCase("asByteArray") && c.isBytes) {
                // (clchar01, clbyar01)
                noArguments(name, arguments);
                made = characters.clone();
            } else if (name.equalsIgnoreCase("asLowercase") || name.equalsIgnoreCase("asUppercase")) {
                noArguments(name, arguments);
                made = folded(characters, name.equalsIgnoreCase("asUppercase"), name, which);
            } else if (name.equalsIgnoreCase("asInternalFilename")) {
                noArguments(name, arguments);
                made = internalFilename(characters, which);
            } else if (name.equalsIgnoreCase("trimBlanks")) {
                // (clchar1c, clbyar1b)
                noArguments(name, arguments);
                int start = 0;
                while (start < characters.length && characters[start] == ' ') {
                    start++;
                }
                int end = characters.length;
                while (end > start && characters[end - 1] == ' ') {
                    end--;
                }
                made = java.util.Arrays.copyOfRange(characters, start, end);
            } else if (name.equalsIgnoreCase("reverse")) {
                // (clseqn0x)
                noArguments(name, arguments);
                made = new byte[characters.length];
                for (int i = 0; i < made.length; i++) {
                    made[i] = characters[characters.length - 1 - i];
                }
            } else if (name.equalsIgnoreCase("concat")) {
                // (clchar0f, clbyar0e): of the same class, or an instance of cobolpicx.
                Arg other = one(name, arguments);
                Instance io = other.isObject() && other.object != 0 ? all.get((int) other.object - 1) : null;
                byte[] others = io != null && !io.isGone && io.library instanceof Value v && v.template().intrinsic() == Intrinsic.PIC_X
                        ? v.bytes().clone()
                        : stringOf(name, c.isBytes, other);
                made = java.util.Arrays.copyOf(characters, characters.length + others.length);
                System.arraycopy(others, 0, made, characters.length, others.length);
            } else if (name.equalsIgnoreCase("concatZ")) {
                // (clchar0g, clbyar0f)
                Arg value = one(name, arguments);
                byte[] bytes = value.bytes();
                int end = indexOf(bytes, new byte[] {0}, 1);
                if (bytes.length == 0 || end == 0) {
                    throw fail("the method \"concatZ\" takes a string which ends with a null, but " + value.name + " has none");
                }
                made = java.util.Arrays.copyOf(characters, characters.length + end - 1);
                System.arraycopy(bytes, 0, made, characters.length, end - 1);
            } else if (name.equalsIgnoreCase("copyFromTo")) {
                // (clchar0i, clbyar0h)
                if (arguments.length != 2) {
                    throw fail("the method \"copyFromTo\" has two parameters");
                }
                long f = indexIn(name, arguments[0]);
                long t = indexIn(name, arguments[1]);
                if (!(1 <= f && f <= t && t <= characters.length)) {
                    throw fail("not supported: \"copyFromTo\" of " + which + " of " + characters.length + " characters from " + f + " to " + t
                            + ", as the class library reference does not tell what it does then");
                }
                made = java.util.Arrays.copyOfRange(characters, (int) f - 1, (int) t);
            } else if (name.equalsIgnoreCase("asArrayOfSubStrings") || name.equalsIgnoreCase("asSeparateLines")) {
                // "Returns an Array instance of CharacterArray instances" (clchar1b, clbyar1a); "Returns an
                // OrderedCollection instance of CharacterArray instances" (clchar09, clbyar09).
                noArguments(name, arguments);
                chararryBranch(c.isBytes, name, characters);
                boolean isArray = name.equalsIgnoreCase("asArrayOfSubStrings");
                List<Long> elements = new ArrayList<>();
                for (byte[] part : isArray ? subStrings(characters) : lines(characters)) {
                    elements.add(newCharacters(part, c.isBytes));
                }
                Object collection = isArray ? new ArrayOf(elements, null) : new Ordered(elements, 5, null);
                return giveObject(name, gives, given, madeLibrary(collection, false));
            } else if (name.equalsIgnoreCase("growTo")) {
                // (clchar0u, clbyar0t) that of SequencedCollection (class "sequence" of Personal COBOL for Windows 1.1): low-values after, the receiver back.
                int n = sizeIn(name, one(name, arguments));
                c.bytes = java.util.Arrays.copyOf(characters, n);
                return gives == GIVES_NOTHING ? null : giveObject(name, gives, given, all.indexOf(object) + 1);
            } else if ((name.equalsIgnoreCase("copy") || name.equalsIgnoreCase("basicCopy")) && !c.isBytes) {
                // "Copy" of chararry.cbl of Personal COBOL for Windows 1.1 invokes "basicCopy" of Base (clbase0d, clbase03), as `to_character_array` of cobaltite-runtime.
                noArguments(name, arguments);
                made = characters.clone();
            } else if (name.equalsIgnoreCase("finalize")) {
                // Of Base (clbase0u).
                noArguments("finalize", arguments);
                destroy(object);
                return giveObject("finalize", gives, given, 0);
            } else if (name.equalsIgnoreCase("isClass")) {
                // Of Base (clbase10).
                noArguments("isClass", arguments);
                return giveBoolean("isClass", gives, given, false, "PIC 99 COMP-5");
            } else if (refusedTextMethod(c.isBytes, name) != null) {
                throw fail(refusedTextMethod(c.isBytes, name));
            } else {
                throw fail("not supported: the method " + q(name) + " of " + which + " of the class library");
            }
            chararryBranch(c.isBytes, name, made);
            return giveObject(name, gives, given, newCharacters(made, c.isBytes));
        }

        /** An index from 1 to the size, or else the exception of "atPut" (clchar0b) or of "at" (clarry01). */
        private static int at(String method, Arg argument, byte[] characters, String which) {
            long i = indexIn(method, argument);
            if (i < 1 || i > characters.length) {
                throw raised(argument.name + " is " + i + ", which is outside the bounds of " + which + ", 1 to " + characters.length + ", for "
                        + q(method));
            }
            return (int) i - 1;
        }


        /** [MF] A CharacterArray or ByteArray whose contents are undefined, as `to_undefined` of cobaltite-runtime. */
        private static Object toUndefined(Instance object, Characters c, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            boolean writes = name.equalsIgnoreCase("setValue") || name.equalsIgnoreCase("moveValue") || name.equalsIgnoreCase("resetValue");
            boolean reads = !(writes || name.equalsIgnoreCase("size") || name.equalsIgnoreCase("sizeInBytes") || name.equalsIgnoreCase("finalize")
                    || name.equalsIgnoreCase("isClass") || name.equalsIgnoreCase("containsCharacters"));
            if (reads) {
                throw fail("not supported: the method " + q(name) + " of a " + c.name()
                        + " whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e): \"setValue\", \"moveValue\" or \"resetValue\" gives it characters");
            }
            Object done = toCharacters(object, c, name, gives, given, givenArea, arguments);
            if (writes) {
                c.undefined = false;
            }
            return done;
        }

        /** [MF] A Filename of the class library, with its name, as `Library::Filename` of cobaltite-runtime (clflnm00). */
        private static final class FilenameOf {
            byte[] name;

            FilenameOf(byte[] name) {
                this.name = name;
            }
        }

        /** The file of Filename (clflnm00). */
        static final String FILENAME = "filename";

        /** [MF] An event, as `Library::Event` of cobaltite-runtime (clevnt00): the object, 0 for null, and the id. */
        private static final class EventOf {
            final long object;
            long id;

            EventOf(long object, long id) {
                this.object = object;
                this.id = id;
            }
        }

        /** The file of event (clevnt00). */
        static final String EVENT = "event";

        /** [MF] The id of an event in an argument, PIC 9(9) COMP-5, as `event_id_in` of cobaltite-runtime (clevnt04, clevnt05). */
        private static long eventIdIn(String method, Arg argument) {
            Long id = wordIn(argument);
            if (id == null || (argument.shape & SHAPE_SIGNED) != 0) {
                throw fail("the method " + q(method) + " takes the id of an event in PIC 9(9) COMP-5, but " + argument.name + " is not described so");
            }
            return id;
        }

        /** [MF] A message to the class event, as `to_events` of cobaltite-runtime (clevnt01, clevnt05). */
        private static Object toEvents(String name, int gives, String given, Arg[] arguments) {
            if (name.equalsIgnoreCase("withObjectEventId")) {
                if (arguments.length != 2) {
                    throw fail("the method \"withObjectEventId\" has two parameters");
                }
                if (!arguments[0].isObject()) {
                    throw fail("the method \"withObjectEventId\" takes an object reference first, but " + arguments[0].name + " is not one");
                }
                long id = eventIdIn(name, arguments[1]);
                return giveObject(name, gives, given, madeLibrary(new EventOf(arguments[0].object, id), false));
            }
            if (name.equalsIgnoreCase("new")) {
                throw fail("not supported: \"new\" of event, as the class library reference tells which object and id an event has only when \"withObjectEventId\" makes it (clevnt05)");
            }
            throw fail("not supported: the method " + q(name) + " of the class event of the class library");
        }

        /** [MF] A message to an event, as `to_event` of cobaltite-runtime (clevnt02, clevnt03, clevnt04). */
        private static Object toEvent(Instance object, EventOf e, String name, int gives, String given, Arg[] arguments) {
            if (name.equalsIgnoreCase("getId")) {
                noArguments(name, arguments);
                return giveWord(name, gives, given, e.id);
            } else if (name.equalsIgnoreCase("setId")) {
                if (arguments.length != 1) {
                    throw fail("the method \"setId\" has one parameter");
                }
                long id = eventIdIn(name, arguments[0]);
                givesNothing(name, gives, given);
                e.id = id;
                return null;
            } else if (name.equalsIgnoreCase("getObject")) {
                noArguments(name, arguments);
                return giveObject(name, gives, given, e.object);
            } else if (name.equalsIgnoreCase("finalize")) {
                // Of Base (clbase0u).
                noArguments(name, arguments);
                destroy(object);
                return giveObject(name, gives, given, 0);
            } else if (name.equalsIgnoreCase("isClass")) {
                // Of Base (clbase10).
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, false, "PIC 99 COMP-5");
            }
            throw fail("not supported: the method " + q(name) + " of an event of the class library");
        }

        /** [MF] The name of the Filename which an argument refers to, as `filename_of` of cobaltite-runtime. */
        private static byte[] filenameOf(String method, Arg argument) {
            if (!argument.isObject()) {
                throw fail("the method " + q(method) + " takes a Filename, but " + argument.name + " is not an object reference");
            }
            Instance o = argument.object == 0 ? null : all.get((int) argument.object - 1);
            if (o != null && !o.isGone && o.library instanceof FilenameOf f) {
                return f.name.clone();
            }
            throw fail("not supported: " + q(method) + " with " + argument.name + ", which does not refer to a Filename");
        }

        /** [MF] The characters of a parameter in PIC X up to a null, as `up_to_null` of cobaltite-runtime. */
        private static byte[] upToNull(String method, Arg argument) {
            byte[] bytes = argument.bytes();
            for (int i = 0; i < bytes.length; i++) {
                if (bytes[i] == 0) {
                    return java.util.Arrays.copyOf(bytes, i);
                }
            }
            throw fail("the method " + q(method) + " takes a string which ends with a null, but " + argument.name + " has none");
        }

        /** [MF] A message to the class Filename, as `to_filenames` of cobaltite-runtime (clflnm06). */
        private static Object toFilenames(String name, int gives, String given, Arg[] arguments) {
            byte[] made;
            if (name.equalsIgnoreCase("withValue")) {
                // (clflnm13)
                if (arguments.length != 1) {
                    throw fail("the method \"withValue\" has one parameter");
                }
                made = upToNull(name, arguments[0]);
            } else if (name.equalsIgnoreCase("withName")) {
                // (clflnm12)
                if (arguments.length != 1) {
                    throw fail("the method \"withName\" has one parameter");
                }
                made = stringOf(name, false, arguments[0]);
            } else if (name.equalsIgnoreCase("withLengthValue") || name.equalsIgnoreCase("withBufferLengthValue")) {
                // (clflnm11, clflnm14)
                if (arguments.length != 2) {
                    throw fail("the method " + q(name) + " has two parameters");
                }
                int size = sizeIn(name, arguments[0]);
                byte[] bytes = arguments[1].bytes();
                if (size > bytes.length) {
                    throw fail("not supported: " + q(name) + " with " + size + " bytes of " + arguments[1].name + ", which has " + bytes.length
                            + ": what is after it is not read");
                }
                int end = size;
                while (name.equalsIgnoreCase("withBufferLengthValue") && end > 0 && bytes[end - 1] == ' ') {
                    end--;
                }
                made = java.util.Arrays.copyOf(bytes, end);
            } else if (name.equalsIgnoreCase("expandWildcards") || name.equalsIgnoreCase("findFirst")) {
                throw fail("not supported: " + q(name) + " of Filename, as the class library reference does not tell which wildcards there are,"
                        + " nor in which order it gives the files (clflnm0d, clflnm0h)");
            } else {
                throw fail("not supported: the method " + q(name) + " of the class Filename of the class library");
            }
            return giveObject(name, gives, given, madeLibrary(new FilenameOf(made), false));
        }

        /** [MF] What the system tells of the file which a Filename names, or null if there is none, as `file_there` of cobaltite-runtime. */
        private static java.nio.file.attribute.BasicFileAttributes fileThere(byte[] name, String method) {
            if (name.length == 0) {
                return null;
            }
            String path = new String(name, java.nio.charset.StandardCharsets.UTF_8);
            if (!java.util.Arrays.equals(path.getBytes(java.nio.charset.StandardCharsets.UTF_8), name)) {
                throw fail("not supported: " + q(method) + " of a Filename whose name is not of UTF-8, which the system does not take here");
            }
            try {
                return java.nio.file.Files.readAttributes(Cobol.at(java.nio.file.Paths.get(path)), java.nio.file.attribute.BasicFileAttributes.class);
            } catch (java.nio.file.NoSuchFileException e) {
                return null;
            } catch (java.io.IOException | java.nio.file.InvalidPathException e) {
                throw fail("not supported: " + q(method) + " of a Filename whose file the system does not tell of, as the class library reference does not tell what it gives back then");
            }
        }

        /** [MF] Where the path of a name of Filename ends, after its last "\", as `split_directory` of cobaltite-runtime. */
        private static int splitDirectory(byte[] name, String method) {
            int at = -1;
            boolean slash = false;
            for (int i = 0; i < name.length; i++) {
                at = name[i] == '\\' ? i : at;
                slash |= name[i] == '/';
            }
            if (at < 0 || slash) {
                throw fail("not supported: " + q(method) + " of a Filename without \"\\\" or with \"/\", as the class library reference shows only names such as c:\\dos\\fred.txt");
            }
            return at + 1;
        }

        /** [MF] Where the point is in the name without its path, as `split_extension` of cobaltite-runtime. */
        private static int splitExtension(byte[] file, String method) {
            int at = -1;
            int points = 0;
            for (int i = 0; i < file.length; i++) {
                if (file[i] == '.') {
                    at = points == 0 ? i : at;
                    points++;
                }
            }
            if (points != 1 || at == 0 || at + 1 == file.length) {
                throw fail("not supported: " + q(method) + " of a Filename whose name after its path has no point, more than one, or one at an end,"
                        + " as the class library reference shows only names such as fred.txt");
            }
            return at;
        }

        /** [MF] A part which a method with Z puts into a name, as `new_part` of cobaltite-runtime. */
        private static void newPart(byte[] part, String method, boolean isPath) {
            boolean fits;
            if (isPath) {
                fits = part.length > 0 && part[part.length - 1] == '\\' && indexOf(part, new byte[] {'/'}, 1) == 0;
            } else {
                fits = part.length > 0;
                for (byte b : part) {
                    fits &= b != '\\' && b != '/' && b != '.';
                }
            }
            if (!fits && isPath) {
                throw fail("not supported: " + q(method) + " with a path which does not end with \"\\\", or has \"/\", as the class library reference shows only paths such as c:\\windows\\");
            }
            if (!fits) {
                throw fail("not supported: " + q(method) + " with a part which is empty or has \"\\\", \"/\" or a point, as the class library reference does not tell what the name becomes then");
            }
        }

        private static byte[] joined(byte[]... parts) {
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            for (byte[] p : parts) {
                out.write(p, 0, p.length);
            }
            return out.toByteArray();
        }

        /** [MF] A message to a Filename, as `to_filename` of cobaltite-runtime. */
        private static Object toFilename(Instance object, FilenameOf f, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            byte[] filename = f.name;
            if (name.equalsIgnoreCase("getValue")) {
                // (clflnm0l)
                noArguments(name, arguments);
                return giveBytes(name, gives, given, givenArea, filename);
            } else if (name.equalsIgnoreCase("getValueZ") || name.equalsIgnoreCase("asParameter")) {
                // (clflnm0m, clflnm04)
                noArguments(name, arguments);
                return giveBytes(name, gives, given, givenArea, java.util.Arrays.copyOf(filename, filename.length + 1));
            } else if (name.equalsIgnoreCase("size") || name.equalsIgnoreCase("sizeInBytes")) {
                // (clflnm0y, clflnm0z)
                noArguments(name, arguments);
                return giveWord(name, gives, given, filename.length);
            } else if (name.equalsIgnoreCase("copy")) {
                // (clflnm09)
                noArguments(name, arguments);
                return giveObject(name, gives, given, madeLibrary(new FilenameOf(filename.clone()), false));
            } else if (name.equalsIgnoreCase("equal") || name.equalsIgnoreCase("equalsIgnoreCase")) {
                // (clflnm0a, clflnm0b)
                byte[] other = filenameOf(name, one(name, arguments));
                boolean isEqual = name.equalsIgnoreCase("equal")
                        ? sameCharacters(name, filename, other)
                        : sameCharacters(name, folded(filename, false, name, "a Filename"), folded(other, false, name, "a Filename"));
                return giveBoolean(name, gives, given, isEqual, "PIC 99 COMP-5");
            } else if (name.equalsIgnoreCase("asExternalFilename")) {
                // In quotation marks (clflnm02).
                noArguments(name, arguments);
                return giveObject(name, gives, given, newCharacters(joined(new byte[] {'"'}, filename, new byte[] {'"'}), false));
            } else if (name.equalsIgnoreCase("containsCharacters")) {
                // (clflnm08)
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, true, "PIC 99 COMP-5");
            } else if (name.equalsIgnoreCase("exists")) {
                // (clflnm0c)
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, fileThere(filename, name) != null, "PIC 99 COMP-5");
            } else if (name.equalsIgnoreCase("IsDirectory")) {
                // (clflnm0n)
                noArguments(name, arguments);
                java.nio.file.attribute.BasicFileAttributes there = fileThere(filename, name);
                return giveBoolean(name, gives, given, there != null && there.isDirectory(), "PIC 99 COMP-5");
            } else if (name.equalsIgnoreCase("sizeOfFile")) {
                // (clflnm10)
                noArguments(name, arguments);
                java.nio.file.attribute.BasicFileAttributes there = fileThere(filename, name);
                long size = 0;
                if (there != null) {
                    if (!there.isRegularFile() || there.size() > 999_999_999L) {
                        throw fail("not supported: \"sizeOfFile\" of a Filename which names a directory, or a file of more than 999999999 bytes,"
                                + " as the class library reference does not tell what it gives back then (clflnm10)");
                    }
                    size = there.size();
                }
                return giveWord(name, gives, given, size);
            } else if (List.of("setPathZ", "setBasenameZ", "setExtensionZ", "setPath", "setBasename", "setExtension").stream().anyMatch(name::equalsIgnoreCase)) {
                // (clflnm0x, clflnm0t, clflnm0v; clflnm0w, clflnm0s, clflnm0u with a CharacterArray, which "withName" takes, clflnm12)
                boolean withZ = name.endsWith("Z") || name.endsWith("z");
                byte[] part = withZ ? upToNull(name, one(name, arguments)) : stringOf(name, false, one(name, arguments));
                givesNothing(name, gives, given);
                int file = splitDirectory(filename, name);
                boolean isPath = name.equalsIgnoreCase("setPathZ") || name.equalsIgnoreCase("setPath");
                newPart(part, name, isPath);
                byte[] path = java.util.Arrays.copyOf(filename, file);
                byte[] rest = java.util.Arrays.copyOfRange(filename, file, filename.length);
                if (isPath) {
                    f.name = joined(part, rest);
                } else {
                    int point = splitExtension(rest, name);
                    byte[] base = java.util.Arrays.copyOf(rest, point);
                    byte[] extension = java.util.Arrays.copyOfRange(rest, point + 1, rest.length);
                    f.name = name.equalsIgnoreCase("setBasenameZ") || name.equalsIgnoreCase("setBasename")
                            ? joined(path, part, new byte[] {'.'}, extension)
                            : joined(path, base, new byte[] {'.'}, part);
                }
                return null;
            } else if (name.equalsIgnoreCase("finalize")) {
                // (clflnm0g, clbase0u)
                noArguments(name, arguments);
                destroy(object);
                return giveObject(name, gives, given, 0);
            } else if (name.equalsIgnoreCase("isClass")) {
                // Of Base (clbase10).
                noArguments(name, arguments);
                return giveBoolean(name, gives, given, false, "PIC 99 COMP-5");
            } else if (List.of("basename", "extension", "path", "filenameWithOutDir").stream().anyMatch(name::equalsIgnoreCase)) {
                throw fail("not supported: " + q(name) + " of Filename, as the class library reference does not tell the class of the object which it gives back"
                        + " (clflnm05, clflnm0e, clflnm0r, clflnm0f), a CharacterArray or a Filename, of which a path is one too, and there is no source of Filename: \"getValue\" is executed");
            } else if (name.equalsIgnoreCase("fullfilename")) {
                throw fail("not supported: \"fullfilename\" of Filename, whose page tells what \"basename\" gives back (clflnm0j)");
            } else if (name.equalsIgnoreCase("AppendDir")) {
                throw fail("not supported: \"AppendDir\" of Filename, whose example puts c:\\windows\\tmp where c:\\dos was (clflnm01)");
            } else if (name.equalsIgnoreCase("findNext")) {
                throw fail("not supported: \"findNext\" of Filename, as \"findFirst\" is not executed (clflnm0i)");
            } else if (name.equalsIgnoreCase("containsDBCSCharacters")) {
                throw fail("not supported: \"containsDBCSCharacters\" of Filename, whose page tells what \"containsCharacters\" does (clflnm07)");
            } else if (name.equalsIgnoreCase("IsHidden") || name.equalsIgnoreCase("IsReadOnly") || name.equalsIgnoreCase("IsSystemFile")) {
                throw fail("not supported: " + q(name) + " of Filename, as the class library reference does not tell which files of the system are hidden,"
                        + " read-only or system files (clflnm0o, clflnm0p, clflnm0q)");
            } else if (name.equalsIgnoreCase("getAddress")) {
                throw fail("not supported: \"getAddress\" of Filename, whose page gives back the address in an OBJECT (clflnm0k)");
            } else if (name.equalsIgnoreCase("asInternalFilename")) {
                throw fail("not supported: \"asInternalFilename\" of Filename, whose page tells only \"Return the internal filename\" (clflnm03)");
            }
            throw fail("not supported: the method " + q(name) + " of a Filename of the class library");
        }

        /** The files of Callback, entryCallback, the ExceptionManager and SortedCollection (clcalb00, clentr00, clexpt00, clsrtd00). */
        static final String CALLBACK = "callback";
        static final String ENTRY_CALLBACK = "entrycll";
        static final String EXCEPTION_MANAGER = "exptnmgr";
        static final String SORTED = "srtdclln";

        /** How an argument of INVOKE is passed: BY CONTENT passes a copy, which the program made. */
        static final int BY_REFERENCE = 0;
        static final int BY_CONTENT = 1;
        static final int BY_VALUE = 2;

        /**
         * [MF] A method written in COBOL, or a program, which the class library calls with the addresses of its
         * parameters, which are arguments of INVOKE: a Callback, an entryCallback, an exception handler or the sort method
         * of a SortedCollection.
         */
        interface Entered {
            /**
             * Calls it with these: gives back what it gives back, a Long for an object reference, a Number for a number,
             * or null for nothing.
             */
            Object enter(Arg[] arguments);

            /** Its name, for messages. */
            String name();

            /** The object of a method, 0 for a program. */
            long receiver();

            /** How many parameters it has. */
            int parameters();

            /** The first of the first {@code count} parameters which is BY VALUE, or null. */
            String byValue(int count);

            /** The name of the item after RETURNING, or null without RETURNING. */
            String given();

            /** It gives back a number of one byte, as PIC X COMP-5 is. */
            boolean givesByte();

            /** Whether what it gives back is an object reference. */
            boolean givesObject();

            /** Whether what it gives back is a number. */
            boolean givesNumber();

            /** The size of the item after RETURNING, 0 without RETURNING. */
            int givenSize();
        }

        /** Before a method or program which the class library calls gets its arguments: there must be as many as it has parameters. */
        static void count(Arg[] arguments, int parameters, String name) {
            if (arguments.length != parameters) {
                throw fail("not supported in Java: " + textOfUtf8(name) + " with " + arguments.length + " parameters from the class library, which has "
                        + parameters);
            }
        }

        /** The first of the first {@code count} of these names of parameters BY VALUE, null for the others, which is not null. */
        static String byValue(int count, String... names) {
            for (int i = 0; i < count && i < names.length; i++) {
                if (names[i] != null) {
                    return names[i];
                }
            }
            return null;
        }

        /** The methods and programs which are executing, with the object of each method, the last last, for "active". */
        private static final List<Object[]> running = new ArrayList<>();

        /** A method or a program starts. */
        static void running(Object method, long object) {
            running.add(new Object[] {method.getClass(), object});
        }

        /** It came back. */
        static void ranOut() {
            running.remove(running.size() - 1);
        }

        /** The programs which an entryCallback can call by its name, as the INVOKE which sends "invoke", "active" or "finalize" finds them. */
        static java.util.function.Function<String, Entered> entries = name -> null;

        /** With what "active" and "finalize" end for a name which several programs have, of which "invoke" calls the one in the file of the name; or null. */
        static java.util.function.Function<String, String> several = name -> null;

        /** For "invoke": notes by which name the program which `entries` gave is there, or finds the one whose file has the name (LoadedAs). */
        static java.util.function.BiFunction<String, Entered, Entered> files = (name, found) -> found;

        /** The byte order of COMP-5 of the program which sends a message to a SortedCollection or with INVOKE ... AS. */
        static boolean isLittle;

        /** [MF] Whether the run is in a double-byte environment, as the rule run.dbcs-environment of the program which sends the message has it, or null. */
        static Boolean dbcs;

        /**
         * The encoding of the source of the program which sends the message, as {@link Cobol#nameOf} takes it: the
         * decoder and the name under which the encoding was given, none for UTF-8, and an empty decoder for one which
         * it does not read.
         */
        static String[] encoding = {};

        /**
         * A name which the program gives in data, of a method or of an entry point (respondsTo, implements, a
         * Callback, an entryCallback, a SortedCollection), read in the encoding of its source as the interpreter reads
         * it (`name_in_source`), as the characters of its UTF-8, a byte each, as `Cobol.Objects` has names.
         */
        static String nameFromData(byte[] bytes, String what) {
            if (encoding.length > 0 && encoding[0].isEmpty()) {
                throw fail("not supported in Java: " + what + ", read in " + encoding[1] + " when the program runs: Cobol.nameOf reads only UTF-8,"
                        + " Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII");
            }
            return charsOfUtf8(nameIn(textOf(bytes), what, encoding));
        }

        /** [MF] As `single_byte_in_any_code_set` of cobaltite-runtime: no byte of x"80" or more. */
        static boolean singleByteInAnyCodeSet(byte[] bytes) {
            for (byte b : bytes) {
                if ((b & 0xFF) >= 0x80) {
                    return false;
                }
            }
            return true;
        }

        /** [MF] As `callback_refused` of cobaltite-runtime: why a method of a Callback or entryCallback is not executed. */
        static String callbackRefused(String which, String name) {
            if (which.equals("entryCallback") && name.equalsIgnoreCase("description")) {
                return "not supported: \"description\" of entryCallback, as its page tells only that it gives back \"a description for this instance\" in PIC X(81) (clentr03), not what the description is, and Personal COBOL for Windows 1.1 has no entryCallback";
            }
            if (which.equals("Callback") && name.equalsIgnoreCase("prepareToBeSaved")) {
                return "not supported: \"prepareToBeSaved\" of Callback, as its page tells only \"Reset the cache. Not valid on a second run\" (clcalb07), not which cache, nor what a second run is, and callback.cbl of Personal COBOL for Windows 1.1 does not have it";
            }
            return "not supported: the method " + q(name) + " of " + which + " of the class library";
        }

        /** [MF] As `dbcs_branch` of cobaltite-runtime: why a method which does otherwise in a double-byte environment is refused, or null if it is executed. */
        static String dbcsBranch(String what, String asks, byte[][] read, boolean whole) {
            if (dbcs == Boolean.FALSE) {
                return null;
            }
            if (dbcs == Boolean.TRUE) {
                return "not supported: " + what + " in a double-byte environment, as run.dbcs-environment is true: there " + asks
                        + ", as which bytes make a double-byte character (cldbar0l, cldbar0i) depends on the code set of the locale (cyaenv), which no page of the class library names";
            }
            if (whole) {
                return "not supported: " + what + ", as in a double-byte environment " + asks
                        + ", which no page tells the result of, and whether the run is in one is the system's (clbase14): set run.dbcs-environment to true or false in the rules";
            }
            for (byte[] r : read) {
                if (!singleByteInAnyCodeSet(r)) {
                    return "not supported: " + what + " with a byte of x\"80\" or more, as in a double-byte environment " + asks
                            + ", by which such a byte may begin a double-byte character, and whether the run is in one is the system's (clbase14): set run.dbcs-environment to true or false in the rules";
                }
            }
            return null;
        }

        /** [MF] As `library_branch` of cobaltite-runtime. */
        static void libraryBranch(String what, String source, String asks, byte[] read) {
            String why = dbcsBranch(what, source + " of Personal COBOL for Windows 1.1 asks " + q(asks) + " of DBCSCharacterArray", new byte[][] {read}, false);
            if (why != null) {
                throw fail(why);
            }
        }

        /** [MF] As `chararry_branch` of cobaltite-runtime: where chararry.cbl of Personal COBOL for Windows 1.1 does otherwise "if not isSBCSEnv" (lines 85, 130, 157, 185, 487, 773). */
        private static void chararryBranch(boolean isBytes, String name, byte[] read) {
            if (isBytes) {
                return;
            }
            String what = q(name) + " of CharacterArray";
            String[] whole = {"withValue", "130", "withSpaceTerminator", "157", "withSpaceOrNullTerminator", "185"};
            for (int i = 0; i < whole.length; i += 2) {
                if (name.equalsIgnoreCase(whole[i])) {
                    String asks = "chararry.cbl of Personal COBOL for Windows 1.1 gives the whole work to DBCSCharacterArray by " + q(whole[i]) + " (line " + whole[i + 1] + ")";
                    String why = dbcsBranch(what, asks, new byte[][] {read}, true);
                    if (why != null) {
                        throw fail(why);
                    }
                    return;
                }
            }
            List<String> bySetValue = List.of("withlengthvalue", "setvalue", "concat", "aslowercase", "asuppercase", "asseparatelines", "trimblanks", "description",
                    "equalsignorecasebylengthvalue");
            if (name.equalsIgnoreCase("withByteLengthValue")) {
                libraryBranch(what, "\"withByteLengthValue\" of chararry.cbl", "isDBCSStringByteLengthValue", read);
            } else if (name.equalsIgnoreCase("atPut")) {
                libraryBranch(what, "\"atPut\" of chararry.cbl", "charLengthInBytes", read);
            } else if (bySetValue.contains(name.toLowerCase())) {
                libraryBranch(what, "\"setValue\" of chararry.cbl", "isDBCSStringLengthValue", read);
            }
        }

        /** [MF] Where picx.cbl of Personal COBOL for Windows 1.1 asks DBCSCharacterArray {@code asks} "if not isSBCSEnv", as `picx_branch` of `to_intrinsic_data` of cobaltite-runtime. */
        private static void picxBranch(boolean isPicX, String m, String asks, byte[] read) {
            if (isPicX) {
                libraryBranch(q(m) + " of cobolpicx", asks.equals("isDBCSStringLengthValue") ? "\"setValue\" of picx.cbl" : "picx.cbl", asks, read);
            }
        }

        /** [MF] A CharacterArray made by "withLengthValue" of chararry.cbl, as `characters_branch` of `to_intrinsic_data` of cobaltite-runtime. */
        private static void charactersBranch(String m, String c, byte[] read) {
            libraryBranch(q(m) + " of " + c, "\"setValue\" of chararry.cbl", "isDBCSStringLengthValue", read);
        }

        /** [MF] A Callback or an entryCallback (receiver 0), as `Library::Callback` and `Library::EntryCallback` of cobaltite-runtime. */
        private static final class CallbackOf {
            final long receiver;
            final String message;
            /** The bytes which the program gave for the name, a character each, which "getMessage" gives back (clentr06). */
            final String own;
            final List<Arg> parameters;

            CallbackOf(long receiver, String message, String own, List<Arg> parameters) {
                this.receiver = receiver;
                this.message = message;
                this.own = own;
                this.parameters = parameters;
            }
        }

        /** [MF] How a SortedCollection sorts: the receiver and the name of the method of "setSortMethod", and whether "addNoSort" left it unsorted. */
        private static final class Sorted {
            long receiver;
            String method;
            boolean isUnsorted;
        }

        /** The exception handlers which "register" of the ExceptionManager stored: the object and its Callback. */
        private static final List<long[]> handlers = new ArrayList<>();
        /** [MF] The system exception handler which "setSystemHandler" set, as `system_handler` of the interpreter: -1 until it is asked for or set, 0 for null. */
        private static long systemHandler = -1;
        /** [MF] Whether it is one of the program's own, see `raised`. */
        private static boolean ownSystemHandler;

        /** The SortedCollections which sort their elements now. */
        private static final List<Ordered> sorting = new ArrayList<>();

        /**
         * [MF] "new" of Callback, which stores "the receiver aReceiver, the message selector aMessageName and up to six
         * parameters" (clcalb06), and of entryCallback (clentr09), as the interpreter's `to_callbacks`.
         */
        private static Object toCallbacks(boolean isCallback, String name, int gives, String given, Arg[] arguments) {
            String which = isCallback ? "Callback" : "entryCallback";
            if (!name.equalsIgnoreCase("new")) {
                throw fail("not supported: the method " + q(name) + " of the class " + which + " of the class library");
            }
            if (isCallback && arguments.length == 0) {
                throw fail("the method \"new\" of Callback takes the receiver and the name of the message");
            }
            int first = isCallback ? 1 : 0;
            if (arguments.length == first) {
                throw fail("the method \"new\" of " + which + " takes the name of the " + (isCallback ? "message" : "entry-point"));
            }
            int count = arguments.length - first - 1;
            if (count > 6) {
                throw raised(q("new") + " of " + which + " gets " + count + " parameters after the name, more than six");
            }
            long receiver = isCallback ? receiverOf("the method \"new\" of Callback", arguments[0]) : 0;
            String message = messageOf(which, "the method \"new\" of " + which, arguments[first], which);
            List<Arg> parameters = new ArrayList<>();
            for (int i = first + 1; i < arguments.length; i++) {
                parameters.add(addressOf(which, "new", arguments[i]));
            }
            long made = madeLibrary(new CallbackOf(receiver, message, messageBytes(arguments[first]), parameters), false);
            return giveObject("new", gives, given, made);
        }

        /** [MF] The receiver of a Callback: an object or class object of a class written in COBOL. */
        private static long receiverOf(String of, Arg argument) {
            if (!argument.isObject()) {
                throw fail(of + " takes the receiver in an object reference, but " + argument.name + " is not one");
            }
            long o = argument.object;
            if (o != 0 && o > all.size()) {
                throw fail(argument.name + " does not refer to an object");
            }
            if (o == 0) {
                throw fail("not supported: a Callback whose receiver " + argument.name + " is null, the NilObject, whose methods are not written in COBOL");
            }
            Instance i = all.get((int) o - 1);
            if (i.isGone) {
                throw fail(argument.name + " refers to an object which \"finalize\" destroyed");
            }
            if (i.library != null) {
                throw fail("not supported: a Callback whose receiver " + argument.name
                        + " is an object of the class library, whose methods are not written in COBOL");
            }
            return o;
        }

        /**
         * [MF] The name in the PIC X(80) "amessagename", which ends at a space (clentr06); "The maximum message length is
         * 30 characters" (clcalb00, clentr00). It is read in the encoding of the source, see {@link #nameFromData}; `to`
         * tells what it is given to in a message.
         */
        private static String messageOf(String which, String of, Arg argument, String to) {
            if ((argument.shape & SHAPE_TEXT) == 0) {
                throw fail(of + " takes the name in PIC X(80), but " + argument.name + " is not alphanumeric");
            }
            byte[] all = argument.bytes();
            int end = 0;
            while (end < all.length && all[end] != ' ') {
                end++;
            }
            if (end == 0) {
                throw fail(of + " takes a name, but " + argument.name + " starts with a space");
            }
            for (int i = 0; i < end; i++) {
                if (all[i] == 0) {
                    throw fail("not supported: a name with x\"00\" in it for " + which + ", as its pages tell only of a space after it");
                }
            }
            if (end > 30) {
                throw fail("not supported: a name of " + end + " characters for " + which
                        + ", as \"the maximum message length is 30 characters\" and the pages do not tell what happens to a longer one");
            }
            return nameFromData(java.util.Arrays.copyOf(all, end), "the name which " + argument.name + " gives to " + to);
        }

        /** The bytes of the name which {@link #messageOf} read, up to the space, a character each. */
        private static String messageBytes(Arg argument) {
            byte[] all = argument.bytes();
            int end = 0;
            while (end < all.length && all[end] != ' ') {
                end++;
            }
            return textOf(java.util.Arrays.copyOf(all, end));
        }

        /** [MF] An object reference which a Callback or entryCallback passes on: BY REFERENCE, or BY CONTENT for "invoke". */
        private static Arg addressOf(String which, String method, Arg argument) {
            if (!argument.isObject()) {
                throw fail("the method " + q(method) + " of " + which + " takes object references, but " + argument.name + " is not one");
            }
            boolean isStored = method.equals("new");
            if (argument.passing == BY_REFERENCE || argument.passing == BY_CONTENT && !isStored) {
                return argument;
            }
            if (isStored) {
                throw fail("not supported: " + argument.name + " BY CONTENT or BY VALUE for \"new\" of " + which
                        + ", which stores the addresses of the parameters");
            }
            throw fail("not supported: " + argument.name + " BY VALUE for \"invoke\" of " + which + ", which passes addresses");
        }

        /** [MF] A message to a Callback or entryCallback (clcalb00, clentr00), as the interpreter's `to_callback`. */
        private static Object toCallback(Instance object, CallbackOf c, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            boolean isCallback = c.receiver != 0;
            String which = isCallback ? "Callback" : "entryCallback";
            if (name.equalsIgnoreCase("invoke")) {
                return invokeCallback(c, gives, given, arguments);
            }
            if (name.equalsIgnoreCase("getMessage")) {
                // "Returns 81 characters as it includes the space terminator" (clentr06): the bytes which the program
                // gave, not the UTF-8 of their characters, as the interpreter has them.
                noArguments("getMessage", arguments);
                byte[] bytes = java.util.Arrays.copyOf(bytesOf(c.own), 81);
                java.util.Arrays.fill(bytes, c.own.length(), 81, (byte) ' ');
                return giveBytes("getMessage", gives, given, givenArea, bytes);
            }
            if (name.equalsIgnoreCase("getReceiver") && isCallback) {
                // "Return the receiver" (clcalb04).
                noArguments("getReceiver", arguments);
                return giveObject("getReceiver", gives, given, c.receiver);
            }
            if (name.equalsIgnoreCase("getParameter")) {
                // "Return the value of the nth parameter" (clentr07).
                if (arguments.length != 1) {
                    throw fail("the method \"getParameter\" has one parameter");
                }
                Arg n = arguments[0];
                Long i = (n.shape & SHAPE_LITTLE) != 0 ? wordIn(n) : null;
                if (i == null) {
                    throw fail("the method \"getParameter\" takes PIC 9(9) COMP-5, but " + n.name + " is not described so");
                }
                if (i < 1 || i > c.parameters.size()) {
                    throw fail("not supported: \"getParameter\" " + i + " of " + which + " with " + c.parameters.size()
                            + " parameters, as the page does not tell what it gives back then (clentr07)");
                }
                long o = c.parameters.get((int) (long) i - 1).current();
                if (o < 0 || o > all.size()) {
                    throw fail("the parameter " + i + " of " + which + " does not refer to an object");
                }
                return giveObject("getParameter", gives, given, o);
            }
            if (name.equalsIgnoreCase("equal")) {
                // (clcalb02, clentr04)
                if (arguments.length != 1) {
                    throw fail("the method \"equal\" has one parameter");
                }
                Arg other = arguments[0];
                if (!other.isObject()) {
                    throw fail("the method \"equal\" takes an object reference, but " + other.name + " is not one");
                }
                if (other.object > all.size()) {
                    throw fail(other.name + " does not refer to an object");
                }
                boolean isSame = false;
                if (libraryOf(other.object) instanceof CallbackOf d) {
                    if (isCallback && d.receiver != 0) {
                        isSame = c.receiver == d.receiver && Cobol.lowerCase(c.message).equals(Cobol.lowerCase(d.message));
                    } else if (!isCallback && d.receiver == 0) {
                        if (!d.message.equals(c.message) && Cobol.lowerCase(d.message).equals(Cobol.lowerCase(c.message))) {
                            throw fail("not supported: \"equal\" of entryCallbacks for " + q(c.message) + " and " + q(d.message)
                                    + ", as the page does not tell whether names of entry-points have case");
                        }
                        isSame = d.message.equals(c.message);
                    } else if (!isCallback) {
                        throw fail("not supported: \"equal\" of an entryCallback with a Callback, as the page does not tell whether a Callback is \"an instance of EntryCallback\" for it");
                    }
                }
                return giveBoolean("equal", gives, given, isSame, "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("active")) {
                // "Return true if this bound method is executing in the current call chain" (clentr01).
                noArguments("active", arguments);
                return giveBoolean("active", gives, given, isCallbackActive("active", c), "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("finalize")) {
                // (clcalb03, clentr05)
                noArguments("finalize", arguments);
                if (!isCallback && isCallbackActive("finalize", c)) {
                    throw fail("not supported: \"finalize\" of an entryCallback for " + q(c.message)
                            + ", which is executing, as the page tells only that it destroys one \"if it is not on the stack\" (clentr05)");
                }
                destroy(object);
                return giveObject("finalize", gives, given, 0);
            }
            throw fail(callbackRefused(which, name));
        }

        /** [MF] Whether the method of a Callback for its receiver, or the program of an entryCallback, is executing, for this message. */
        private static boolean isCallbackActive(String method, CallbackOf c) {
            Object m;
            long object = c.receiver;
            if (object != 0 && all.get((int) object - 1).library != null) {
                // The system exception handler of the class library ends the run.
                return false;
            } else if (object != 0) {
                Instance r = all.get((int) object - 1);
                m = methodOf(object, r, hierarchy(r.kind), c.message);
            } else {
                String told = several.apply(c.message);
                if (told != null) {
                    throw new IllegalStateException(told);
                }
                return Letters.isExecuting(method, c.message, entries, e -> isRunning(e, 0));
            }
            return isRunning(m, object);
        }

        /** Whether this method of the object, or this program, is executing. */
        private static boolean isRunning(Object m, long object) {
            if (m == null) {
                return false;
            }
            for (Object[] f : running) {
                if (f[0] == m.getClass() && (long) f[1] == object) {
                    return true;
                }
            }
            return false;
        }

        /** [MF] "invoke" of a Callback or entryCallback (clcalb05, clentr08), as the interpreter's `invoke_callback`. */
        private static Object invokeCallback(CallbackOf c, int gives, String given, Arg[] arguments) {
            boolean isCallback = c.receiver != 0;
            String which = isCallback ? "Callback" : "entryCallback";
            if (arguments.length > 9) {
                throw raised("\"invoke\" of " + which + " gets " + arguments.length + " parameters, more than nine");
            }
            if (!isCallback && arguments.length > 3) {
                throw fail("not supported: \"invoke\" of an entryCallback with " + arguments.length
                        + " parameters, as its page says that more than three raise an exception, but lists nine (clentr08)");
            }
            if (isCallback && all.get((int) c.receiver - 1).library != null) {
                // The Callback of the system exception handler of the class library, as the interpreter's `invoke_callback`.
                if (arguments.length != 2) {
                    throw fail("\"invoke\" of the Callback of the system exception handler of the class library takes the object and the exception number");
                }
                if (!arguments[0].isObject()) {
                    throw fail("the system exception handler of the class library takes the object in an object reference, but " + arguments[0].name + " is not one");
                }
                Arg number = arguments[1];
                if ((number.shape & SHAPE_WHOLE) == 0 || number.bytes().length != 4) {
                    throw fail("the system exception handler of the class library takes the exception number in PIC X(4) COMP-5, but " + number.name + " is not described so");
                }
                if (arguments[0].object > all.size()) {
                    throw fail(arguments[0].name + " does not refer to an object");
                }
                return defaultHandler(arguments[0].object, integerOf(number));
            }
            List<Arg> parameters = new ArrayList<>(c.parameters);
            for (Arg a : arguments) {
                parameters.add(addressOf(which, "invoke", a));
            }
            return enterCallback(c.receiver, c.message, parameters, gives, given);
        }

        /** [MF] Calls the method of a Callback, or the program of an entryCallback, with these parameters, for an INVOKE. */
        private static Object enterCallback(long receiver, String message, List<Arg> parameters, int gives, String given) {
            String which = receiver != 0 ? "Callback" : "entryCallback";
            Entered entered;
            if (receiver == 0) {
                entered = files.apply(message, entries.apply(message));
                if (entered == null) {
                    throw fail("not supported: \"invoke\" of an entryCallback for " + q(message) + ", which is not a program of this run");
                }
                checkAddresses(entered, parameters.size(), which);
            } else {
                Instance r = all.get((int) receiver - 1);
                if (r.isGone) {
                    throw fail("\"invoke\" of a Callback whose receiver \"finalize\" destroyed");
                }
                List<Kind> classes = hierarchy(r.kind);
                for (int i = classes.size() - 1; i >= 0; i--) {
                    if (initialized.add(classes.get(i))) {
                        classes.get(i).initialize();
                    }
                }
                Object m = methodOf(receiver, r, classes, message);
                if (m == null) {
                    String what = r.isClass ? "the class object of" : "an object of";
                    throw fail("not supported: \"invoke\" of a Callback with " + q(message) + ", which " + what + " " + r.kind.shown()
                            + " has no method of its own for: only methods written in COBOL are executed from a Callback");
                }
                entered = (Entered) entered(r, m);
                checkAddresses(entered, parameters.size(), which);
                if (entered.given() == null && gives != GIVES_NOTHING) {
                    throw fail("the method " + q(entered.name()) + " gives nothing back, but INVOKE has " + given + " after RETURNING");
                }
                if (entered.given() != null && gives == GIVES_NOTHING) {
                    throw fail("the method " + q(entered.name()) + " gives something back, but INVOKE has no RETURNING");
                }
            }
            if (gives != GIVES_NOTHING && gives != GIVES_OBJECT) {
                throw fail("not supported in Java: " + given + " after RETURNING of \"invoke\" of " + which + ", which is not an object reference");
            }
            if (gives == GIVES_OBJECT && !entered.givesObject()) {
                throw fail(textOfUtf8(entered.name()) + " gives back " + entered.given() + ", which is not described as " + given);
            }
            Object back = entered.enter(parameters.toArray(new Arg[0]));
            return gives == GIVES_OBJECT ? back : null;
        }

        /** [MF] A Callback or entryCallback passes addresses, which a parameter BY VALUE does not get. */
        private static void checkAddresses(Entered entered, int count, String which) {
            String byValue = entered.byValue(count);
            if (byValue != null) {
                throw fail(which + " passes the addresses of its parameters, but " + textOfUtf8(entered.name()) + " has the parameter " + byValue + " BY VALUE");
            }
        }

        /** [MF] A message to the ExceptionManager (clexpt00), as the interpreter's `to_exception_manager`. */
        private static Object toExceptionManager(String name, int gives, String given, Arg[] arguments) {
            if (name.equalsIgnoreCase("register")) {
                // (clexpt06)
                if (arguments.length != 2) {
                    throw fail("the method \"register\" has two parameters");
                }
                if (gives != GIVES_NOTHING) {
                    throw fail("the method \"register\" gives nothing back, but INVOKE has " + given + " after RETURNING");
                }
                long object = registeredObject(arguments[0]);
                Arg handler = arguments[1];
                if (!handler.isObject()) {
                    throw fail("the method \"register\" takes a Callback, but " + handler.name + " is not an object reference");
                }
                long c = handler.object;
                if (c > all.size()) {
                    throw fail(handler.name + " does not refer to an object");
                }
                Object library = libraryOf(c);
                if (c != 0 && all.get((int) c - 1).isGone) {
                    throw fail(handler.name + " refers to a Callback which \"finalize\" destroyed");
                }
                if (library instanceof CallbackOf k && k.receiver == 0) {
                    throw fail("not supported: an entryCallback as an exception handler, as \"aHandler should be a CallBack pointing to a method\" (clexpt06)");
                }
                if (!(library instanceof CallbackOf)) {
                    throw fail("the method \"register\" takes a Callback as the handler, but " + handler.name + " does not refer to one");
                }
                for (long[] h : handlers) {
                    if (h[0] == object) {
                        throw fail("not supported: \"register\" of " + objectForPeople(object)
                                + " again, which has an exception handler, as the pages do not tell whether the new one replaces it");
                    }
                }
                handlers.add(new long[] {object, c});
                return null;
            }
            if (name.equalsIgnoreCase("cancel")) {
                // (clexpt01 of Server Express 4.0 SP2, 20.2.4)
                if (arguments.length != 1) {
                    throw fail("the method \"cancel\" has one parameter");
                }
                long object = registeredObject(arguments[0]);
                boolean found = handlers.removeIf(h -> h[0] == object);
                return giveBoolean("cancel", gives, given, found, "PIC 99 COMP-5");
            }
            if (name.equalsIgnoreCase("errorMessage")) {
                return errorMessage(gives, given, arguments);
            }
            if (name.equalsIgnoreCase("querymessagefile")) {
                // (clexpt05): "registermessagefile" is not executed, so no file has been registered.
                if (arguments.length != 2) {
                    throw fail("the method \"querymessagefile\" has two parameters");
                }
                int[] sizes = {6, 8};
                for (int i = 0; i < 2; i++) {
                    if (arguments[i].isObject() || arguments[i].bytes().length != sizes[i]) {
                        throw fail("the method \"querymessagefile\" takes a library name in PIC X(6) and a file name in PIC X(8), but " + arguments[i].name + " is not described so");
                    }
                }
                return giveInteger("querymessagefile", gives, given, 0);
            }
            if (name.equalsIgnoreCase("getSystemHandler")) {
                // "Return the system handler" (clexpt04).
                noArguments("getSystemHandler", arguments);
                return giveObject("getSystemHandler", gives, given, systemHandlerNow());
            }
            if (name.equalsIgnoreCase("setSystemHandler")) {
                // "Overrides the system handler and returns the previous system handler" (clexpt09), as the interpreter's `to_exception_manager`.
                if (arguments.length != 1) {
                    throw fail("the method \"setSystemHandler\" has one parameter");
                }
                Arg handler = arguments[0];
                if (!handler.isObject()) {
                    throw fail("the method \"setSystemHandler\" takes an object reference, but " + handler.name + " is not one");
                }
                long h = handler.object;
                if (h > all.size()) {
                    throw fail(handler.name + " does not refer to an object");
                }
                if (h != 0 && all.get((int) h - 1).isGone) {
                    throw fail(handler.name + " refers to an object which \"finalize\" destroyed");
                }
                long old = systemHandlerNow();
                systemHandler = h;
                ownSystemHandler = h != 0 && !isDefaultHandler(h);
                return giveObject("setSystemHandler", gives, given, old);
            }
            String why = switch (name.toLowerCase(java.util.Locale.ROOT)) {
                case "registermessagefile" -> ", as no page tells how a message file is read, nor which offset it gives back (clexpt07), and the class library of Personal COBOL for Windows 1.1 does not have it";
                case "registermessagestring" -> ", as no page tells which exception number it gives back (clexpt08), and the class library of Personal COBOL for Windows 1.1 does not have it";
                default -> "";
            };
            throw fail("not supported: the method " + q(name) + " of the ExceptionManager of the class library" + why);
        }

        /** [MF] The messages of the exceptions of the class library, as `OOCOBOL_MESSAGES` of cobaltite-runtime: set 1 of oocobol.err of Personal COBOL for Windows 1.1. */
        private static final String[] OOCOBOL_MESSAGES = {
            "Elements cannot be added to an ArrayedCollection",
            "Size requested for Collection is too large",
            "Subscript out of range",
            "Size of the replacement collection does not match size indicated by indices",
            "Cannot remove elements from a SequenceableCollection",
            "Collections are of differing sizes",
            "This message should be implemented by my subclass",
            "Expecting a Callback as parameter to \"register\" in ExceptionHandler",
            "Received the message \"new\" with an unexpected parameter",
            "Collections are incompatible",
            "Cannot search for an empty collection",
            "The element searched for does not exist",
            "There is no element after the element searched for",
            "There is no element before the element searched for",
            "Required an instance of the class SequencedCollection as a parameter",
            "Class should not implement this method",
            "Parameters index out of range",
            "Cannot create instances of NIL",
            "Too many externals  Current limit is 100",
            "Too many additional parameters specified for a Callback (max = 6)",
            "Too many actual parameters specified for a Callback Invocation (max = 3)",
            "Receiver is not indexed",
            "Did not create instance",
            "Object does not understand message",
            "Instances should not be created for this class",
            "Method not yet implemented",
            "Cannot invoke this method using the CALL-STATIC syntax",
            "No description for this exception (Incorrect exception number)",
            "No description for this exception (Message at exception number blank)",
            "Size specified for new class is too large",
            "Persistence store error (filename, file status code) :",
            "Collection cannot grow any larger, already at maximum size",
            "Invalid parameter",
            "Error occurred while trying to load PANELS2",
            "PANELS2 ERROR: WINDOW DOES NOT EXIST",
            "PANELS2 ERROR: BAD HANDLE",
            "PANELS2 ERROR: BAD PARAMETER",
            "PANELS2 ERROR: BAD FUNCTION",
            "PANELS2 ERROR: CANNOT INITIALIZE",
            "PANELS2 ERROR: NO MORE MEMORY",
            "PANELS2 ERROR: BAD ANCESTOR",
            "PANELS2 ERROR: BAD DESCENDANT",
            "PANELS2 ERROR: CANNOT START MANAGER",
            "PANELS2 ERROR: BROKEN PIPE TO MANAGER",
            "PANELS2 ERROR: NOT YET INITIALIZED",
            "PANELS2 ERROR: PROCESS LIMIT REACHED",
            "PANELS2 ERROR: DUPLICATE INITIALIZATION",
            "PANELS2 ERROR: SESSION LOCKED",
            "PANELS2 ERROR: INVALID OP ON OBJECT",
            "PANELS2 ERROR: RESOURCE LOAD FAILURE",
            "PANELS2 ERROR: NO MORE WINDOWS",
            "PANELS2 ERROR: PANEL TOO LARGE",
            "PANELS2 ERROR: ILLEGAL OPERATION",
            "PANELS2 ERROR: BAD SCROLL DIRECTION",
            "PANELS2 ERROR: BAD SCROLL COUNT",
            "PANELS2 ERROR: WINDOW UNAVAILABLE",
            "PANELS2 ERROR: NO MENU EXISTS",
            "PANELS2 ERROR: BAD MENU ITEM ID",
            "PANELS2 ERROR: BAD TYPE",
            "PANELS2 ERROR: BAD STATE",
            "PANELS2 ERROR: BAD RANGE",
            "PANELS2 ERROR: BAD SLIDER POSITION",
            "PANELS2 ERROR: NO VALPROC NAME",
            "PANELS2 ERROR: INVALID LIST INDEX",
            "PANELS2 ERROR: CB LOCKED",
            "PANELS2 ERROR: CB REQUESTED FMT UNAVAIL",
            "PANELS2 ERROR: CB BAD FORMAT",
            "PANELS2 ERROR: CB EMPTY",
            "PANELS2 ERROR: NO CURSOR DEFINED",
            "PANELS2 ERROR: NO TABLE DEFINED",
            "PANELS2 ERROR: HOTKEY NOT DEFINED",
            "PANELS2 ERROR: INVALID HOTKEY",
            "PANELS2 ERROR: BAD FONT",
            "PANELS2 ERROR: INVALID BAND FLAGS",
            "PANELS2 ERROR: NAMED COLOR NOT FOUND",
            "PANELS2 ERROR: NO EXACT MATCH",
            "PANELS2 ERROR: NO VIRTUAL COLORMAPS",
            "PANELS2 ERROR: VIRTUAL COLORMAP FAILED",
            "PANELS2 ERROR: COLORMAP INDEX RANGE",
            "PANELS2 ERROR: TUTORIAL UNAVAILABLE",
            "Error can not complete this operation as the Event Manager is not initialized",
            "This message should have been sent before initializing the Event Manager",
            "Cannot process request after object has been created",
            "Cannot finalize Nil",
            "Cannot change the size of a virtual window after it is created",
            "Method did not compile and class was not extended",
            "Cannot call extension file",
            "Cannot use becomes on classes",
            "There are no fonts matching search criteria",
            "Could not backup the persistence file",
            "Invalid double byte character string",
            "PANELS2 ERROR: INVALID ATTRIBUTE INDEX",
        };

        /** [MF] "errorMessage" of the ExceptionManager, as `error_message` of cobaltite-runtime (clexpt03). */
        private static Object errorMessage(int gives, String given, Arg[] arguments) {
            if (arguments.length != 1) {
                throw fail("the method \"errorMessage\" has one parameter");
            }
            Long n = wordIn(arguments[0]);
            if (n == null) {
                throw fail("the method \"errorMessage\" takes the exception number in PIC S9(9) COMP-5, but " + arguments[0].name + " is not described so");
            }
            if (n < 0 || n > 9999) {
                throw fail("not supported: \"errorMessage\" of the exception " + n + ", whose message is not one of the class library: those from 10,000 on are in USERDF.LBR\\USER.LNG or in files which \"registermessagefile\" registers, or come from \"registermessagestring\", which are not executed, and the pages do not tell of numbers below zero (clexpt03)");
            }
            String text = n >= 1 && n <= OOCOBOL_MESSAGES.length ? OOCOBOL_MESSAGES[(int) (n - 1)] : "";
            return giveObject("errorMessage", gives, given, newCharacters(text.getBytes(java.nio.charset.StandardCharsets.ISO_8859_1), false));
        }

        /** [MF] The message of the Callback of the system exception handler of the class library, as `DEFAULT_HANDLER` of cobaltite-runtime. */
        private static final String DEFAULT_HANDLER = "DefaultHandler";

        /** [MF] The system exception handler, as the interpreter's `system_handler_now`. */
        private static long systemHandlerNow() {
            if (systemHandler < 0) {
                systemHandler = madeLibrary(new CallbackOf(libraryClass(EXCEPTION_MANAGER), DEFAULT_HANDLER, DEFAULT_HANDLER, List.of()), false);
            }
            return systemHandler;
        }

        /** [MF] Whether an object is a Callback of the system exception handler of the class library, as `is_default_handler` of cobaltite-runtime. */
        private static boolean isDefaultHandler(long object) {
            return libraryOf(object) instanceof CallbackOf c && c.message.equalsIgnoreCase(DEFAULT_HANDLER) && c.receiver != 0
                    && libraryOf(c.receiver) instanceof LibraryClass k && k.file().equals(EXCEPTION_MANAGER);
        }

        /**
         * [MF] The system exception handler of the class library, as the interpreter's `default_handler`: it displays what
         * `default_handler_text` of cobaltite-runtime tells, reads a line, and ends the run as STOP RUN does.
         */
        private static Object defaultHandler(long object, long id) {
            String description = null;
            String refused = null;
            String why = "base.cbl of Personal COBOL for Windows 1.1";
            String prefix = "not supported: the exception " + id + " of ";
            String suffix = " for the system exception handler of the class library, which displays the \"description\" of it (" + why + "), ";
            if (object == 0) {
                refused = prefix + "null" + suffix + "which is the NilObject";
            } else {
                Instance i = all.get((int) object - 1);
                if (i.library != null) {
                    refused = prefix + "an object of the class library" + suffix + "whose \"description\" no page tells";
                } else if (i.isClass) {
                    refused = prefix + objectForPeople(object) + suffix + "whose \"description\" no page tells";
                } else if (methodOf(object, i, hierarchy(i.kind), "description") != null) {
                    refused = prefix + objectForPeople(object) + suffix + "which has a method of its own for it, which is not executed from there";
                } else {
                    description = "an instance of the class " + nameForPeople("description", i.kind);
                }
            }
            StringBuilder text = new StringBuilder(" \nException: ");
            if (id == 23) {
                text.append("23 not trapped instance not created");
            } else if (id == 24) {
                throw fail("not supported: the exception 24 for the system exception handler of the class library, which displays then the items \"adisplaymessage\" and \"anerrormessage\", which base.cbl of Personal COBOL for Windows 1.1 does not describe");
            } else if (id >= 0 && id <= 9999) {
                if (description == null) {
                    throw fail(refused);
                }
                text.append(id).append(" not trapped by ").append(description).append(".\n");
                String message = id >= 1 && id <= OOCOBOL_MESSAGES.length ? OOCOBOL_MESSAGES[(int) (id - 1)].replaceAll("^ +| +$", "") : "";
                if (!message.isEmpty()) {
                    text.append("Description: \"").append(message).append('"');
                }
            } else {
                throw fail("not supported: the exception " + id + " for the system exception handler of the class library, which displays the message which \"errorMessage\" gives for it, which is not executed for it (clexpt03)");
            }
            text.append(" \nHit enter to terminate program.\n");
            byte[] shown = bytesForPeople("description", textOfUtf8(text.toString()));
            System.out.write(shown, 0, shown.length);
            if (typedLine() == null) {
                throw fail("there is nothing more to ACCEPT, which the system exception handler of the class library does after \"Hit enter to terminate program.\"");
            }
            throw StopRun.ofLibrary();
        }

        /** [MF] An object which an exception handler is registered for: one of a class written in COBOL, or its class object (20.2.3). */
        private static long registeredObject(Arg argument) {
            if (!argument.isObject()) {
                throw fail("the ExceptionManager takes the object in an object reference, but " + argument.name + " is not one");
            }
            long o = argument.object;
            if (o > all.size()) {
                throw fail(argument.name + " does not refer to an object");
            }
            if (o == 0) {
                throw fail("not supported: an exception handler for " + argument.name + ", which is null, the NilObject of the class library");
            }
            Instance i = all.get((int) o - 1);
            if (i.isGone) {
                throw fail(argument.name + " refers to an object which \"finalize\" destroyed");
            }
            if (i.library != null) {
                throw fail("not supported: an exception handler for " + argument.name
                        + ", an object of the class library, whose exceptions have numbers in its message file, which no page gives");
            }
            return o;
        }

        /** [MF] "an object of" or "the class object of" its class, for messages. */
        private static String objectForPeople(long object) {
            Instance i = all.get((int) object - 1);
            return (i.isClass ? "the class object of " : "an object of ") + i.className();
        }

        /** [MF] The exception handler for an object (20.2.2), as the interpreter's `handler_for`: its Callback, or 0. */
        private static long handlerFor(long object) {
            for (long[] h : handlers) {
                if (h[0] == object) {
                    return h[1];
                }
            }
            Instance i = all.get((int) object - 1);
            Long own = i.isClass ? null : classObjects.get(i.kind);
            if (own != null) {
                for (long[] h : handlers) {
                    if (h[0] == own) {
                        return h[1];
                    }
                }
            }
            List<Kind> classes = hierarchy(i.kind);
            for (int k = 1; k < classes.size(); k++) {
                Long o = classObjects.get(classes.get(k));
                if (o == null) {
                    continue;
                }
                for (long[] h : handlers) {
                    if (h[0] == o) {
                        throw fail("not supported: an exception of " + objectForPeople(object) + " with an exception handler registered for the class object of "
                                + classes.get(k).shown() + ", which it inherits from, as the manual tells only of the class of the object");
                    }
                }
            }
            return 0;
        }

        /**
         * [MF] "raiseException" and "raiseExceptionWithTextCollection" of Base (clexpt06, 20.2.2, 8.3), as the
         * interpreter's `raise_exception`. {@code byName} is the class of an INVOKE of the class by its name, or null.
         */
        private static Object raiseException(long target, String byName, String method, int gives, String given, Arg[] arguments) {
            boolean withText = method.equals("raiseExceptionWithTextCollection");
            if (!withText && arguments.length != 1) {
                throw fail("the method \"raiseException\" takes the exception number");
            }
            if (withText && arguments.length != 2) {
                throw fail("the method \"raiseExceptionWithTextCollection\" takes the exception number and a collection");
            }
            Arg number = arguments[0];
            if ((number.shape & SHAPE_WHOLE) == 0 || number.bytes().length != 4) {
                throw fail("the method " + q(method) + " takes the exception number in PIC X(4) COMP-5, but " + number.name + " is not described so");
            }
            List<Arg> addresses = new ArrayList<>();
            addresses.add(passedAddress(method, number));
            if (withText) {
                Arg t = arguments[1];
                if (!t.isObject()) {
                    throw fail("the method " + q(method) + " takes a collection in an object reference, but " + t.name + " is not one");
                }
                if (t.object > all.size()) {
                    throw fail(t.name + " does not refer to an object");
                }
                if (t.object != 0) {
                    boolean isTexts = libraryOf(t.object) instanceof Ordered o && o.values == null
                            && o.elements.stream().allMatch(e -> libraryOf(e) instanceof Characters k && !k.isBytes && !k.undefined);
                    if (!isTexts) {
                        throw fail("not supported: " + q(method) + " with " + t.name
                                + ", which refers neither to null nor to an OrderedCollection of CharacterArrays (clexpt06)");
                    }
                }
                addresses.add(passedAddress(method, t));
            }
            long id = integerOf(number);
            return toHandler(target, byName, method, id, addresses, gives, given);
        }

        /** [MF] The exception handler of the object gets the exception {@code id}, whose number and collection are the {@code addresses}. */
        private static Object toHandler(long target, String byName, String method, long id, List<Arg> addresses, int gives, String given) {
            // As the interpreter's `raise_exception`.
            long handler = handlerFor(target);
            if (handler == 0 && systemHandler > 0) {
                handler = systemHandler;
            }
            if (handler != 0 && all.get((int) handler - 1).isGone) {
                throw fail("the exception handler of " + objectForPeople(target) + " is a Callback which \"finalize\" destroyed");
            }
            if (handler != 0 && !isDefaultHandler(handler)) {
                Object h = libraryOf(handler);
                if (h instanceof CallbackOf k && k.receiver == 0) {
                    throw fail("not supported: an entryCallback as the system exception handler, as an exception handler is \"a CallBack pointing to a method\" (clexpt06)");
                }
                if (!(h instanceof CallbackOf)) {
                    throw fail("not supported: the exception " + id + " of " + objectForPeople(target) + ", whose system exception handler is no Callback, to which the ExceptionManager sends \"invoke\"");
                }
            }
            if (handler == 0 || isDefaultHandler(handler) || isCallbackActive("active", (CallbackOf) libraryOf(handler))) {
                return defaultHandler(target, id);
            }
            CallbackOf c = (CallbackOf) libraryOf(handler);
            if (byName != null) {
                throw fail("not supported: " + q(method) + " to the class " + byName
                        + " by its name, as its exception handler gets the object in an object reference, which there is none of");
            }
            List<Arg> all = new ArrayList<>(c.parameters);
            all.add(new Arg(target, "the object of " + q(method)));
            all.addAll(addresses);
            return enterCallback(c.receiver, c.message, all, gives, given);
        }

        /** As `OBJECT_HANDLE_SIZE`, `INCOMPATIBLE` and `NO_MEMORY` of the class library in cobaltite-runtime. */
        private static final long OBJECT_HANDLE_SIZE = 4;
        private static final long INCOMPATIBLE = 10;
        private static final long NO_MEMORY = 89;

        /**
         * [MF] An exception which a method of Base raises itself, as the interpreter's `raise_number`: the number is in
         * PIC X(4) COMP-5 of the byte order of the program.
         */
        private static Object raiseNumber(long target, String byName, String method, long id, int gives, String given) {
            char[] four = new char[4];
            for (int i = 0; i < 4; i++) {
                four[isLittle ? i : 3 - i] = (char) (id >>> (8 * i) & 0xFF);
            }
            int shape = SHAPE_BINARY | SHAPE_WHOLE | (isLittle ? SHAPE_LITTLE : 0);
            List<Arg> addresses = List.of(new Arg(new Area(4, new String(four)), "the exception number of " + q(method), shape));
            return toHandler(target, byName, method, id, addresses, gives, given);
        }

        /** [MF] "malloc" of Base (clbase1m), as in the interpreter: the address of new storage, see `malloc_size` of cobaltite-runtime. */
        private static Object malloc(long target, String byName, int gives, String given, Arg[] arguments) {
            if (arguments.length != 1) {
                throw fail("the method \"malloc\" takes the size in PIC 9(9) COMP-5");
            }
            Arg size = arguments[0];
            if ((size.shape & SHAPE_WHOLE) == 0 || (size.shape & SHAPE_SIGNED) != 0 || size.bytes().length != 4) {
                throw fail("the method \"malloc\" takes the size in PIC 9(9) COMP-5, but " + size.name + " is not described so");
            }
            if (gives == GIVES_NOTHING) {
                throw fail("the method \"malloc\" gives back a POINTER, but INVOKE has no RETURNING");
            }
            if (gives != GIVES_POINTER) {
                throw fail("the method \"malloc\" gives back a POINTER, but " + given + " is not one");
            }
            long address = Addresses.allocate(java.math.BigDecimal.valueOf(Math.max(integerOf(size), 1)));
            if (address == 0) {
                return raiseNumber(target, byName, "malloc", NO_MEMORY, gives, given);
            }
            Addresses.isOfClassLibrary(address);
            return address;
        }

        /** [MF] The integer in an argument of four bytes of binary without decimals, in its byte order. */
        private static long integerOf(Arg number) {
            byte[] b = number.bytes();
            boolean little = (number.shape & SHAPE_LITTLE) != 0;
            long id = 0;
            for (int i = 0; i < 4; i++) {
                id = id << 8 | b[little ? 3 - i : i] & 0xFF;
            }
            if ((number.shape & SHAPE_SIGNED) != 0) {
                id = (int) id;
            }
            return id;
        }

        /** [MF] An argument which the exception handler gets: BY REFERENCE or BY CONTENT. */
        private static Arg passedAddress(String method, Arg argument) {
            if (argument.passing == BY_VALUE) {
                throw fail("not supported: " + argument.name + " BY VALUE for " + q(method) + ", whose exception handler gets the addresses of its parameters");
            }
            return argument;
        }

        /** [MF] A message to a SortedCollection (clsrtd00), as the interpreter's `to_sorted`. */
        private static Object toSorted(Instance object, Ordered c, String name, int gives, String given, Area givenArea, Arg[] arguments) {
            String which = "a SortedCollection";
            Sorted sorted = c.sorted;
            if (sorting.contains(c)) {
                throw fail("not supported: " + q(name) + " of a SortedCollection while it sorts its elements, as no page tells which elements it has then");
            }
            // (clsrtd03)
            if (sorted.isUnsorted && !(name.equalsIgnoreCase("addNoSort") || name.equalsIgnoreCase("reSort") || name.equalsIgnoreCase("finalize"))) {
                throw fail(q(name) + " of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)");
            }
            if (name.equalsIgnoreCase("add")) {
                // (clsrtd01): after those which come before it, or tie with it (srtdclln.cbl).
                Arg e = one("add", arguments);
                givesNothing("add", gives, given);
                long o = elementIn("add", which, e, c.values);
                sortInto(object, c, new ArrayList<>(c.elements), o);
                return null;
            }
            if (name.equalsIgnoreCase("addAll")) {
                // (clsrtd02): at its end, then all are sorted (srtdclln.cbl).
                Arg a = one("addAll", arguments);
                givesNothing("addAll", gives, given);
                Members m = membersForSet("addAll", which, a, c.values);
                List<Long> elements = new ArrayList<>(c.elements);
                elements.addAll(m.members());
                sortInto(object, c, elements, null);
                return null;
            }
            if (name.equalsIgnoreCase("addNoSort")) {
                // (clsrtd03)
                Arg e = one("addNoSort", arguments);
                givesNothing("addNoSort", gives, given);
                c.elements.add(elementIn("addNoSort", which, e, c.values));
                sorted.isUnsorted = true;
                return null;
            }
            if (name.equalsIgnoreCase("reSort")) {
                // (clsrtd0a)
                if (arguments.length != 0) {
                    throw fail("the method \"reSort\" has no parameters, but INVOKE has USING");
                }
                givesNothing("reSort", gives, given);
                sortInto(object, c, new ArrayList<>(c.elements), null);
                return null;
            }
            if (name.equalsIgnoreCase("setSortMethod")) {
                // (clsrtd0c, opfwcl, rhclex05), and the elements sorted by it (srtdclln.cbl).
                if (arguments.length != 2) {
                    throw fail("the method \"setSortMethod\" has two parameters");
                }
                givesNothing("setSortMethod", gives, given);
                if (c.values != null) {
                    throw fail("not supported: \"setSortMethod\" of a SortedCollection \"ofValues\", as the method gets object references (opfwcl, rhclex05) and no page tells what it gets for intrinsic data");
                }
                String of = "the method \"setSortMethod\" of a SortedCollection";
                long r = receiverOf(of, arguments[0]);
                String m = messageOf(which, of, arguments[1], which);
                sorted.receiver = r;
                sorted.method = m;
                sortInto(object, c, new ArrayList<>(c.elements), null);
                return null;
            }
            if (name.equalsIgnoreCase("copyWith")) {
                // (clseqn08, cldyar0f): "copy", which keeps the sort method, and "add" to the copy (dynarray.cbl and srtdclln.cbl).
                Arg e = one("copyWith", arguments);
                long o = elementIn("copyWith", which, e, c.values);
                Sorted kept = new Sorted();
                kept.receiver = sorted.receiver;
                kept.method = sorted.method;
                Ordered copy = new Ordered(new ArrayList<>(c.elements), c.capacity, c.values, kept);
                long made = madeLibrary(copy, false);
                Long back = giveObject("copyWith", gives, given, made);
                sortInto(all.get((int) made - 1), copy, new ArrayList<>(c.elements), o);
                return back;
            }
            if (name.equalsIgnoreCase("setSortEntry")) {
                throw fail("not supported: \"setSortEntry\" of a SortedCollection, as its page tells of the parameter lnkReceiver, which it does not have, and not how the entry-point is called (clsrtd0b)");
            }
            if (name.equalsIgnoreCase("atPut") || name.equalsIgnoreCase("insertAllAfter")) {
                // (clsrtd05, clsrtd08)
                throw raised("SortedCollections should not implement " + q(name));
            }
            for (String m : List.of("after", "at", "before", "capacity", "clear", "first", "last", "remove", "removeAtIndex", "removeFirst",
                    "removeLast", "size", "includes", "occurrencesOf", "isEmpty", "finalize", "firstIndexOf", "lastIndexOf", "firstIndexOfIdentity",
                    "isat", "isatIdentity", "indexOfSubCollection", "copyEmpty", "copyEmptyWithSize", "copyFromTo", "copyReplace", "copyReplaceAll",
                    "copyWithOut", "reverse", "concat", "replaceSubCollection", "asArray", "asBag", "asValueSet", "asIdentitySet",
                    "asOrderedCollection", "isCompatible", "removeAll", "indexOf", "containsCharacters", "isIndexed", "display", "AsSeparatedString",
                    "As0ASeparatedString", "atNoGC", "atAllPut", "replaceAll")) {
                if (m.equalsIgnoreCase(name)) {
                    return toOrdered(object, c, name, gives, given, givenArea, arguments);
                }
            }
            throw fail("not supported: the method " + q(name) + " of a SortedCollection of the class library");
        }

        /**
         * [MF] Puts the elements of a SortedCollection in order, as the interpreter's `sort_into`: {@code element} where "add" puts
         * it among the others, or if it is null all by "sort", as srtdclln.cbl of Personal COBOL 1.1 does and `Sorter` of
         * cobaltite-runtime, with the same questions to the sort method in the same order.
         */
        private static void sortInto(Instance object, Ordered c, List<Long> elements, Long element) {
            java.util.function.BiPredicate<Long, Long> first = c.values != null ? (a, b) -> valueComesFirst(c.values, a, b) : (a, b) -> asked(c.sorted, a, b);
            sorting.add(c);
            try {
                if (element != null) {
                    // "indexForInserting": by halves, after those which come before it.
                    int i = 0;
                    int j = elements.size() - 1;
                    while (i <= j) {
                        int k = Math.floorDiv(i + j, 2);
                        if (first.test(elements.get(k), element)) {
                            i = k + 1;
                        } else {
                            j = k - 1;
                        }
                    }
                    elements.add(i, element);
                } else {
                    quicksort(elements, 0, elements.size() - 1, first);
                }
            } finally {
                sorting.remove(c);
            }
            if (!object.isGone) {
                c.elements.clear();
                c.elements.addAll(elements);
                c.sorted.isUnsorted = false;
            }
        }

        /** [MF] "sort" of srtdclln.cbl, from {@code i} to {@code j}: the one in the middle splits them, then the other part first. */
        private static void quicksort(List<Long> e, int i, int j, java.util.function.BiPredicate<Long, Long> first) {
            while (true) {
                if (j - i <= 1) {
                    if (j - i == 1 && first.test(e.get(j), e.get(i))) {
                        java.util.Collections.swap(e, i, j);
                    }
                    return;
                }
                int mid = Math.floorDiv(i + j, 2);
                long pivot = e.get(mid);
                e.set(mid, e.get(i));
                int n = i;
                int k = i;
                do {
                    n++;
                    if (first.test(e.get(n), pivot)) {
                        k++;
                        if (k != n) {
                            java.util.Collections.swap(e, n, k);
                        }
                    }
                } while (n < j);
                e.set(i, e.get(k));
                e.set(k, pivot);
                if (mid < k) {
                    quicksort(e, k + 1, j, first);
                    j = k - 1;
                } else {
                    quicksort(e, i, k - 1, first);
                    i = k + 1;
                }
            }
        }

        /**
         * [MF] Asks the sort method whether {@code first} comes before {@code second}: "lessThanOrEqual" of {@code first}
         * with {@code second}, or the method of "setSortMethod" with both, as the interpreter's `ask_to_sort`.
         */
        private static boolean asked(Sorted sorted, long first, long second) {
            long receiver = sorted.method == null ? first : sorted.receiver;
            String message = sorted.method == null ? "lessThanOrEqual" : sorted.method;
            long[] passed = sorted.method == null ? new long[] {second} : new long[] {first, second};
            String what = objectForPeople(receiver);
            Instance r = all.get((int) receiver - 1);
            if (sorted.method == null && !r.isGone && r.library instanceof Characters k && !k.undefined) {
                // "lessThanOrEqual" of a CharacterArray or ByteArray, as `characters_come_first` of cobaltite-runtime (clchar10, clbyar0z, chararry.cbl).
                Instance o = all.get((int) second - 1);
                Object l = o.isGone ? null : o.library;
                if (l instanceof Characters oc && !oc.undefined) {
                    return compareCharacters(k.bytes, oc.bytes) <= 0;
                }
                if (l instanceof Value v && v.template().intrinsic() == Intrinsic.PIC_X) {
                    return compareCharacters(k.bytes, v.bytes()) <= 0;
                }
                if (l instanceof Characters oc) {
                    throw fail("not supported: \"lessThanOrEqual\" with " + objectForPeople(second) + ", " + (oc.isBytes ? "a ByteArray" : "a CharacterArray")
                            + " whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)");
                }
                throw fail("not supported: \"lessThanOrEqual\" with " + objectForPeople(second) + ", which does not refer to a CharacterArray, a ByteArray or an instance of cobolpicx");
            }
            if (r.library != null) {
                throw fail("not supported: a SortedCollection which sends " + q(message) + " to " + what + ", whose methods are not written in COBOL");
            }
            if (r.isGone) {
                throw fail("a SortedCollection sends " + q(message) + " to " + what + ", which \"finalize\" destroyed");
            }
            List<Kind> classes = hierarchy(r.kind);
            for (int i = classes.size() - 1; i >= 0; i--) {
                if (initialized.add(classes.get(i))) {
                    classes.get(i).initialize();
                }
            }
            Object m = methodOf(receiver, r, classes, message);
            if (m == null) {
                if (sorted.method == null) {
                    throw fail(what + " does not understand \"lessThanOrEqual\", which a SortedCollection sends to its elements and Base does not have (opfwcl), so Base stops the run");
                }
                throw fail("not supported: the sort method " + q(message) + ", which " + what
                        + " has no method of its own for: only methods written in COBOL are executed from a SortedCollection");
            }
            Entered entered = (Entered) entered(r, m);
            if (entered.parameters() != passed.length) {
                throw fail("a SortedCollection passes " + passed.length + " object references to " + q(message) + ", but the method of " + what + " has "
                        + entered.parameters() + " parameters (opfwcl, rhclex05)");
            }
            checkAddresses(entered, passed.length, "a SortedCollection");
            if (entered.given() == null) {
                throw fail(q(message) + " of " + what + " gives nothing back, but a SortedCollection takes 1 or 0 in PIC X COMP-5 (opfwcl, rhclex05)");
            }
            if (!entered.givesByte()) {
                throw fail(q(message) + " of " + what + " gives back " + entered.given() + ", but a SortedCollection takes 1 or 0 in PIC X COMP-5 (opfwcl, rhclex05)");
            }
            Arg[] arguments = new Arg[passed.length];
            for (int i = 0; i < passed.length; i++) {
                long o = passed[i];
                // Storage of the SortedCollection, which the method can change.
                arguments[i] = new Arg(() -> o, v -> { }, "an element of a SortedCollection", BY_REFERENCE);
            }
            long n = ((Number) entered.enter(arguments)).longValue();
            if (n != 0 && n != 1) {
                throw fail(q(message) + " gave back " + n + " to a SortedCollection, which takes 1 or 0 (opfwcl, rhclex05)");
            }
            return n == 1;
        }

        /** [MF] What the class library takes from a method which it asks, as `Takes` of cobaltite-runtime. */
        static final int TAKES_NOTHING = 0;
        static final int TAKES_FLAG = 1;
        static final int TAKES_INTEGER = 2;
        static final int TAKES_OBJECT = 3;

        /**
         * [MF] A message which the class library sends to an object whose method is written in COBOL, with object references
         * as its parameters, as `Host::ask` of cobaltite-runtime: a Boolean for {@code TAKES_FLAG}, an Integer for
         * {@code TAKES_INTEGER}, a Long, 0 for null, for {@code TAKES_OBJECT}, and null for {@code TAKES_NOTHING}.
         */
        static Object ask(long receiver, String message, long[] passed, int takes, String by) {
            String what = objectForPeople(receiver);
            Instance r = all.get((int) receiver - 1);
            if (r.isGone) {
                throw fail(by + " sends " + q(message) + " to " + what + ", which \"finalize\" destroyed");
            }
            List<Kind> classes = hierarchy(r.kind);
            for (int i = classes.size() - 1; i >= 0; i--) {
                if (initialized.add(classes.get(i))) {
                    classes.get(i).initialize();
                }
            }
            Object m = methodOf(receiver, r, classes, message);
            if (m == null) {
                throw fail("not supported: " + by + " which sends " + q(message) + " to " + what + ", which has no method of it written in COBOL");
            }
            Entered entered = (Entered) entered(r, m);
            if (entered.parameters() != passed.length) {
                throw fail(by + " sends " + q(message) + " to " + what + " with " + passed.length + " parameter" + (passed.length == 1 ? "" : "s")
                        + ", but its method has " + entered.parameters());
            }
            String wants = switch (takes) {
                case TAKES_FLAG -> "1 or 0 in PIC X COMP-5";
                case TAKES_INTEGER -> "a number in PIC S9(9) COMP-5";
                case TAKES_OBJECT -> "an object reference";
                default -> null;
            };
            if (wants != null && entered.given() == null) {
                throw fail(q(message) + " of " + what + " gives nothing back, but " + by + " takes " + wants);
            }
            boolean fits = switch (takes) {
                case TAKES_FLAG -> entered.givesByte();
                case TAKES_INTEGER -> entered.givesNumber() && !entered.givesObject() && entered.givenSize() == 4;
                case TAKES_OBJECT -> entered.givesObject();
                default -> true;
            };
            if (!fits) {
                throw fail(q(message) + " of " + what + " gives back " + entered.given() + ", but " + by + " takes " + wants);
            }
            checkAddresses(entered, passed.length, by);
            Arg[] arguments = new Arg[passed.length];
            for (int i = 0; i < passed.length; i++) {
                long o = passed[i];
                arguments[i] = new Arg(() -> o, v -> { }, "a parameter which " + by + " passes", BY_REFERENCE);
            }
            Object back = entered.enter(arguments);
            return switch (takes) {
                case TAKES_FLAG -> {
                    long n = ((Number) back).longValue();
                    if (n != 0 && n != 1) {
                        throw fail("not supported: " + q(message) + " gave back " + n + " to " + by
                                + ", which takes 1 or 0 in PIC X COMP-5, as no page tells what it does with another value");
                    }
                    yield n == 1;
                }
                case TAKES_INTEGER -> (int) ((Number) back).longValue();
                case TAKES_OBJECT -> back == null ? 0L : (Long) back;
                default -> null;
            };
        }

        /**
         * [MF] Whether the data {@code a} of a SortedCollection "ofValues" comes before {@code b}, by "lessThanOrEqualbyLengthValue" of the
         * template (srtdclln.cbl), as `value_comes_first` of cobaltite-runtime: characters of cobolpicx as COBOL compares them, numbers
         * without a sign but of SignedCobolComp5.
         */
        private static boolean valueComesFirst(Template t, long a, long b) {
            if (t.intrinsic() == Intrinsic.PIC_X) {
                byte[] y = ((Value) libraryOf(b)).bytes();
                String why = dbcsBranch("\"lessThanOrEqualByLengthValue\" of cobolpicx, which a SortedCollection sends (srtdclln.cbl)",
                        "picx.cbl of Personal COBOL for Windows 1.1 asks \"StringLengthInBytes\" of DBCSCharacterArray in \"lessThanByLengthValue\" and \"equalbyLengthValue\"",
                        new byte[][] {y}, false);
                if (why != null) {
                    throw fail(why);
                }
                return compareCharacters(((Value) libraryOf(a)).bytes(), y) <= 0;
            }
            return valueNumber(t, a).compareTo(valueNumber(t, b)) <= 0;
        }

        private static java.math.BigInteger valueNumber(Template t, long element) {
            byte[] bytes = ((Value) libraryOf(element)).bytes();
            if (bytes.length > 8) {
                throw fail("not supported: a SortedCollection of values of " + bytes.length + " bytes, more than 8");
            }
            // Without a sign, but SignedCobolComp5 with one (clscm506), as `value_order` of cobaltite-runtime.
            return t.intrinsic() == Intrinsic.S_COMP_5 ? signedIn(bytes) : numberIn(t.intrinsic(), bytes);
        }

        /** The class and those which it inherits from, itself first. */
        private static List<Kind> hierarchy(Kind kind) {
            List<Kind> out = new ArrayList<>();
            for (Kind k = kind; k != null; k = k.parent) {
                out.add(k);
            }
            return out;
        }

        /** [MF] "Return a shallow copy of the receiver" (clbase03, clbase0d), of an object written in COBOL, as the interpreter's `shallow_copy`. */
        private static long shallowCopy(Instance object) {
            for (Part p : object.parts) {
                if (p != null && p.decideCopy()) {
                    break;
                }
            }
            Part[] parts = new Part[object.parts.length];
            for (int i = 0; i < parts.length; i++) {
                // A Part which several classes share, WITH DATA, is copied once.
                boolean isShared = i > 0 && object.parts[i] == object.parts[i - 1];
                parts[i] = isShared ? parts[i - 1] : object.parts[i] == null ? null : object.parts[i].copy();
            }
            return made(object.kind, parts, false);
        }

        private static long made(Kind kind, Part[] parts, boolean isClass) {
            long handle = all.size() + 1;
            for (Part p : parts) {
                if (p != null) {
                    p.handle = handle;
                }
            }
            all.add(new Instance(kind, parts, isClass));
            return handle;
        }

        /** A new object of a class, with the data of each OBJECT paragraph of its hierarchy as at first. */
        private static long newObject(Kind kind) {
            List<Kind> classes = hierarchy(kind);
            Part[] parts = new Part[classes.size()];
            for (int i = 0; i < parts.length; i++) {
                parts[i] = i > 0 && classes.get(i - 1).withData() ? parts[i - 1] : classes.get(i).newInstance();
            }
            return made(kind, parts, false);
        }

        /** The class object of a class, made when it is first needed. */
        static long classObject(Kind kind) {
            Long known = classObjects.get(kind);
            if (known != null) {
                return known;
            }
            List<Kind> classes = hierarchy(kind);
            Part[] parts = new Part[classes.size()];
            for (int i = 0; i < parts.length; i++) {
                parts[i] = i > 0 && classes.get(i - 1).withData() ? parts[i - 1] : classes.get(i).newFactory();
            }
            long handle = made(kind, parts, true);
            classObjects.put(kind, handle);
            return handle;
        }

        /** The data of the CLASS-OBJECT paragraph of a class in its own class object, which its PROCEDURE DIVISION sets (11.4.2). */
        static Part classPart(Kind kind) {
            return all.get((int) classObject(kind) - 1).parts[0];
        }

        /** SELFCLASS: the class object of the class of an object. */
        static long classOf(long object) {
            return classObject(all.get((int) object - 1).kind);
        }

        /**
         * SET of an object reference with a class, by its file: the object has to be of that class, or inherit from it. The
         * messages are those of `does_not_conform` of cobaltite-runtime.
         */
        static long conforming(long object, String file, String to) {
            if (object != 0) {
                Instance o = all.get((int) object - 1);
                if (o.isClass) {
                    // "Instances of Behavior are Object COBOL classes" (clbeha00).
                    if (!libraryInherits("behavior", file)) {
                        throw fail(to + " cannot refer to the class object of " + o.className() + ", which is an object of Behavior (clbeha00), not of "
                                + file + " or of a class which inherits from it");
                    }
                } else if (o.library != null ? !conforms(o, file) : !inherits(o.kind, file)) {
                    throw fail(to + " cannot refer to an object of " + o.className() + ", which is not " + file
                            + " and does not inherit from it");
                }
            }
            return object;
        }

        /** Whether a class written in COBOL is that of this file, or inherits from it, also from Base or Dependent of the library. */
        private static boolean inherits(Kind kind, String file) {
            Kind top = kind;
            for (Kind k : hierarchy(kind)) {
                if (k.shown().equals(file)) {
                    return true;
                }
                top = k;
            }
            return libraryInherits(top.dependent() ? "dependnt" : "base", file);
        }

        /** Whether an instance of the class library is of the class of this file, as `Library::conforms` of cobaltite-runtime. */
        private static boolean conforms(Instance o, String file) {
            if (file.equals("picx32") && o.library instanceof Value v) {
                return v.template().equals(new Template(Intrinsic.PIC_X, 32));
            }
            if (file.equals("picxtoob") && o.library instanceof Pair p) {
                return new Template(Intrinsic.PIC_X, 32).equals(p.keys) && p.data == null;
            }
            if (file.equals("compasoc") && o.library instanceof Pair p) {
                return new Template(Intrinsic.COMP_5, 4).equals(p.keys) && p.data == null;
            }
            return libraryInherits(fileOf(o.library), file);
        }

        private static boolean libraryInherits(String own, String file) {
            for (String c = own; c != null; c = librarySuperclass(c)) {
                if (c.equals(file)) {
                    return true;
                }
            }
            return false;
        }

        /** The class which one of the class library inherits from, by their files, as `library_superclass` of cobaltite-runtime. */
        private static String librarySuperclass(String file) {
            return switch (file) {
                case "behavior", "dependnt", "intrnsic", "systemd", "filename", "event", "nil", "msgfh", "delegate", "recurset" -> "base";
                case "collectn", "entrycll", "exptnmgr", "dbcsarry" -> "dependnt";
                case "sequence", "bag", "valueset" -> "collectn";
                case "arrayed", "dynarray" -> "sequence";
                case "array" -> "arrayed";
                case "chararry", "bytearry" -> "array";
                case "ordrdcll", "srtdclln" -> "dynarray";
                case "dictinry", "iset" -> "valueset";
                case "idictnry", "symbtab" -> "dictinry";
                case "associtn", "picx", "comp5", "compx" -> "intrnsic";
                case "scomp5" -> "comp5";
                case "compasoc", "picxtoob" -> "associtn";
                case "callback" -> "entrycll";
                case "mcallbck" -> "callback";
                default -> null;
            };
        }

        /**
         * INVOKE of a method on the object in an object reference. Gives a new invocation of the method which the
         * program calls, a {@link NotUnderstood}, or what a method of the class library gave back: a Long for an object
         * reference, a Boolean or an Integer, or which it put into {@code givenArea}, the item after RETURNING if it is
         * one which is not an object reference.
         */
        static Object send(long target, String targetName, String method, int gives, String given, Area givenArea, Arg... arguments) {
            String name = trimmed(method);
            // "A null object handle is always taken to refer to the NilObject" (10.6.1).
            if (target == 0) {
                return toNil(name, gives, given, arguments);
            }
            Instance object = all.get((int) target - 1);
            if (object.isGone) {
                throw fail("a method is invoked on " + targetName + ", which refers to an object which \"finalize\" destroyed");
            }
            if (object.library != null) {
                return toLibrary(object, name, gives, given, givenArea, arguments);
            }
            return find(target, null, object, hierarchy(object.kind), name, gives, given, givenArea, arguments, false, List.of());
        }

        /** INVOKE of a factory method of a class. */
        static Object sendToClass(Kind kind, String method, int gives, String given, Area givenArea, Arg... arguments) {
            if (kind.extended() != null) {
                throw fail("\"" + trimmed(method) + "\" is sent to the class extension " + kind.shown()
                        + ", which gets no messages: its methods are those of " + kind.extended().shown() + " (17.3)");
            }
            long target = classObject(kind);
            return find(target, kind.shown(), all.get((int) target - 1), hierarchy(kind), trimmed(method), gives, given, givenArea, arguments, false, List.of());
        }

        /** INVOKE SUPER in a method of a class. */
        static Object sendToSuper(long self, Kind of, String method, int gives, String given, Area givenArea, Arg... arguments) {
            List<Kind> classes = hierarchy(of);
            classes.remove(0);
            return find(self, null, all.get((int) self - 1), classes, trimmed(method), gives, given, givenArea, arguments, true, List.of());
        }

        private static String trimmed(String method) {
            int end = method.length();
            while (end > 0 && (method.charAt(end - 1) == ' ' || method.charAt(end - 1) == '\0')) {
                end--;
            }
            return method.substring(0, end);
        }

        /** [MF] The methods of Dependent (cldepn00), by the name which the pages give them, as `dependent_method` of cobaltite-runtime. */
        static String dependentMethod(String name) {
            for (String m : new String[] {"addDependent", "changed", "deleted", "getDependents", "removeDependencies", "removeDependent"}) {
                if (m.equalsIgnoreCase(name)) {
                    return m;
                }
            }
            return null;
        }

        /** [MF] As `get_dependents_refused` of cobaltite-runtime. */
        private static String getDependentsRefused(String name) {
            return "not supported: " + q(name) + " of Dependent, which returns \"a list of dependents\" (cldepn05), as no page tells of which class the list"
                    + " is and dependnt.cbl of Personal COBOL 1.1 has no such method";
        }

        /** [MF] The collections, CharacterArray and ByteArray among them, and the callbacks inherit from Dependent (clcoll00, clentr00), as `is_dependent` of cobaltite-runtime. */
        static boolean isDependent(Object library) {
            return library instanceof Characters || library instanceof Dictionary || library instanceof Names n && !n.system || library instanceof ValueSet || library instanceof Bag
                    || library instanceof ArrayOf || library instanceof Ordered || library instanceof CallbackOf;
        }

        /** [MF] "finalize" of an object of the class library: that of Dependent "Cleans up the dependency links before finalizing this object" (dependnt.cbl of Personal COBOL 1.1). */
        static void destroy(Instance object) {
            object.isGone = true;
            if (!dependentsOf.isEmpty() || !associatesOf.isEmpty()) {
                forgetDependents(all.indexOf(object) + 1);
            }
        }

        /** [MF] As `copied_by` of cobaltite-runtime: the source which copies an object of the class library for a message, or null. */
        static String copiedBy(Object library, String name) {
            java.util.function.Predicate<String[]> is = all -> java.util.Arrays.stream(all).anyMatch(m -> m.equalsIgnoreCase(name));
            if (is.test(new String[] {"copy", "basicCopy"})) {
                return "base.cbl";
            }
            String[] collection = {"deepCopy", "do", "select", "reject", "collect", "detect", "asSeparatedString", "as0aSeparatedString", "deepFinalize", "deepFinalizeWithDepth"};
            String[] conversions = {"asArray", "asBag", "asValueSet", "asIdentitySet", "asOrderedCollection", "asSortedCollection", "asDefaultSortedCollection", "asSortedCollectionWithSort"};
            if (is.test(conversions)) {
                return "collectn.cbl";
            }
            String[] sequenced = {"withDo", "keysAndDataDo", "reverseDo", "displayKeysAndData"};
            String[] set = {"minus", "grow", "reverseDo", "concat", "add", "addAll"};
            String[] dictionary = {"keysDo", "data", "associationsDo", "atPut", "associations", "occurrencesOf", "includes", "keyAtData", "displayKeysAndData", "keys", "keysAndDataDo"};
            if (library instanceof Characters c && !c.isBytes && is.test(new String[] {"resetValue"})) {
                return "chararry.cbl";
            }
            if (library instanceof Characters && (is.test(collection) || is.test(sequenced))) {
                return "sequence.cbl";
            }
            if (library instanceof ArrayOf && (is.test(collection) || is.test(sequenced) || is.test(new String[] {"display"}))) {
                return "sequence.cbl";
            }
            if (library instanceof Ordered && (is.test(collection) || is.test(sequenced) || is.test(new String[] {"display", "copyWith"}))) {
                return "dynarray.cbl";
            }
            if (library instanceof Bag && (is.test(collection) || is.test(new String[] {"display"}))) {
                return "bag.cbl";
            }
            if (library instanceof ValueSet && (is.test(collection) || is.test(set) || is.test(new String[] {"display"}))) {
                return "valueset.cbl";
            }
            if ((library instanceof Dictionary || library instanceof Names) && (is.test(collection) || is.test(set) || is.test(dictionary) || is.test(new String[] {"display"}))) {
                return "dictinry.cbl";
            }
            return null;
        }

        /** [MF] As `copied_with_dependents` of cobaltite-runtime. */
        static String copiedWithDependents(String name, String what, String how) {
            return "not supported: " + q(name) + " of " + what + ", which has dependents or is one, as " + how + ", and a shallow copy (clbase03) has the same lists"
                    + " of dependents and associates, which the \"finalize\" of the copy empties and destroys (dependnt.cbl of Personal COBOL 1.1), which no page tells of";
        }

        /** [MF] As `dependents_copied` of cobaltite-runtime: {@code object} is 0 for a message to a class. */
        static void dependentsCopied(long object, String name, Arg[] arguments) {
            if (object != 0 && hasDependents(object)) {
                String source = copiedBy(all.get((int) object - 1).library, name);
                if (source != null) {
                    throw fail(copiedWithDependents(name, described(object), source + " of Personal COBOL 1.1 copies it"));
                }
            }
            String[] copying = {"addAll", "removeAll", "addAllFirst", "removeAllAssociations", "withAll", "withAllandSortMethod", "resetValue"};
            if (java.util.Arrays.stream(copying).noneMatch(m -> m.equalsIgnoreCase(name))) {
                return;
            }
            for (Arg a : arguments) {
                if (a.isObject() && a.object != 0 && !all.get((int) a.object - 1).isGone && hasDependents(a.object)) {
                    String how = name.equalsIgnoreCase("resetValue") ? "\"resetValue\" sends it \"copy\" (chararry.cbl of Personal COBOL 1.1)"
                            : q(name) + " sends it \"do\", which copies it (collectn.cbl of Personal COBOL 1.1)";
                    throw fail(copiedWithDependents(name, a.name + ", " + described(a.object), how));
                }
            }
        }

        /** [MF] The dependents of objects which inherit from Dependent and the objects which each is one of, as `Dependents` of cobaltite-runtime. */
        private static final java.util.Map<Long, List<Long>> dependentsOf = new java.util.HashMap<>();
        private static final java.util.Map<Long, List<Long>> associatesOf = new java.util.HashMap<>();
        /** The objects which sent "changed" or "deleted" on to their dependents, while it goes on. */
        private static final List<Long> notifying = new ArrayList<>();

        private static boolean hasDependents(long object) {
            return !dependentsOf.getOrDefault(object, List.of()).isEmpty() || !associatesOf.getOrDefault(object, List.of()).isEmpty();
        }

        private static void removeDependent(long object, long dependent) {
            List<Long> all = dependentsOf.get(object);
            if (all != null && all.remove(Long.valueOf(dependent))) {
                associatesOf.getOrDefault(dependent, new ArrayList<>()).remove(Long.valueOf(object));
            }
        }

        private static void removeDependencies(long object) {
            for (long d : dependentsOf.getOrDefault(object, List.of())) {
                associatesOf.getOrDefault(d, new ArrayList<>()).remove(Long.valueOf(object));
            }
            dependentsOf.remove(object);
        }

        /** dependnt.cbl of Personal COBOL 1.1: "Cleans up the dependency links before finalizing this object". */
        private static void forgetDependents(long object) {
            removeDependencies(object);
            for (long a : associatesOf.getOrDefault(object, List.of())) {
                dependentsOf.getOrDefault(a, new ArrayList<>()).remove(Long.valueOf(object));
            }
            associatesOf.remove(object);
        }

        /** [MF] A method of Dependent for an object which inherits from it, as `of_dependent` of the interpreter. */
        private static Object ofDependent(long target, String method, int gives, String given, Area givenArea, Arg[] arguments) {
            if (method.equals("getDependents")) {
                throw fail(getDependentsRefused(method));
            }
            givesNothing(method, gives, given);
            for (Arg a : arguments) {
                if (!a.isObject()) {
                    throw fail("the method " + q(method) + " takes an object, but " + a.name + " is not an object reference");
                }
            }
            switch (method) {
                case "removeDependencies":
                    if (arguments.length != 0) {
                        throw fail("the method " + q(method) + " has no parameters, but INVOKE has USING");
                    }
                    removeDependencies(target);
                    return null;
                case "addDependent":
                case "removeDependent": {
                    if (arguments.length != 1) {
                        throw fail("the method " + q(method) + " has one parameter");
                    }
                    long d = arguments[0].object;
                    String name = arguments[0].name;
                    if (method.equals("removeDependent")) {
                        if (d != 0) {
                            removeDependent(target, d);
                        }
                        return null;
                    }
                    if (d == 0) {
                        throw fail("not supported: \"addDependent\" with " + name + ", which is null, as the NilObject would then get \"addAssociate\""
                                + " (dependnt.cbl of Personal COBOL 1.1)");
                    }
                    Instance o = all.get((int) d - 1);
                    if (o.isGone) {
                        throw fail("\"addDependent\" with " + name + ", which refers to an object which \"finalize\" destroyed");
                    }
                    // Of the class library, the collections, CharacterArray, ByteArray, Callback and entryCallback inherit "addAssociate" from Dependent.
                    boolean understands = o.library != null ? isDependent(o.library) : !o.isClass && rootOf(o.kind).dependent();
                    if (!understands) {
                        throw fail((o.isClass ? "the class object of" : "an object of") + " " + (o.library != null ? fileOf(o.library) : o.kind.shown()) + " does not understand \"addAssociate\","
                                + " which \"addDependent\" sends to the dependent (dependnt.cbl of Personal COBOL 1.1), so Base stops the run");
                    }
                    List<Long> of = dependentsOf.computeIfAbsent(target, k -> new ArrayList<>());
                    if (!of.contains(d)) {
                        of.add(d);
                    }
                    List<Long> back = associatesOf.computeIfAbsent(d, k -> new ArrayList<>());
                    if (!back.contains(target)) {
                        back.add(target);
                    }
                    return null;
                }
                default: {
                    if (arguments.length == 0) {
                        throw fail("not supported: " + q(method) + " without its parameter, which the dependents then get as a null object reference"
                                + " (dependnt.cbl of Personal COBOL 1.1), as no item here holds it");
                    }
                    if (arguments.length > 1) {
                        throw fail("the method " + q(method) + " has one parameter");
                    }
                    List<Long> of = dependentsOf.getOrDefault(target, List.of());
                    if (of.isEmpty()) {
                        return null;
                    }
                    if (of.size() > 1) {
                        throw fail("not supported: " + q(method) + " of an object with " + of.size() + " dependents, as it goes to them in the order of an"
                                + " IdentitySet (dependnt.cbl of Personal COBOL 1.1), which no page tells");
                    }
                    long d = of.get(0);
                    if (d == target || notifying.contains(d)) {
                        throw fail("not supported: " + q(method) + ", which comes back to an object which sent it on to its dependents and would go round"
                                + " forever");
                    }
                    Instance o = all.get((int) d - 1);
                    notifying.add(target);
                    try {
                        // An object of the class library has no method of this name of its own: that of Dependent sends it on to its dependents.
                        return o.library != null ? ofDependent(d, method, gives, given, givenArea, arguments)
                                : find(d, null, o, hierarchy(o.kind), method, gives, given, givenArea, arguments, false, List.of());
                    } finally {
                        notifying.remove(notifying.size() - 1);
                    }
                }
            }
        }

        private static Kind rootOf(Kind kind) {
            Kind root = kind;
            while (root.parent != null) {
                root = root.parent;
            }
            return root;
        }

        private static String ofLibrary(List<String> all, String name) {
            for (String m : all) {
                if (m.equalsIgnoreCase(name)) {
                    return m;
                }
            }
            return null;
        }

        /** CALL of a class extension registers its methods "with the OO runtime system" (17.3). */
        static void register(Kind extension) {
            registered.add(extension);
        }

        /** CALL of a program whose name is in an item: whether it is one of these class extensions, which it registers. */
        static boolean register(String name, boolean withItems, Kind... extensions) {
            String trimmed = trimmed(name);
            for (Kind e : extensions) {
                if (e.name.equalsIgnoreCase(trimmed)) {
                    if (withItems) {
                        throw fail("not supported: CALL of the class extension " + e.shown()
                                + " with USING or RETURNING, as the manual tells only that the CALL registers its methods");
                    }
                    register(e);
                    return true;
                }
            }
            return false;
        }

        /**
         * The method of the first of these classes which has one of this name, in any case, itself or in a class extension
         * of it which a CALL registered (17.3).
         */
        private static Object methodOf(long target, Instance object, List<Kind> classes, String name) {
            List<Kind> own = hierarchy(object.kind);
            String lower = Cobol.lowerCase(name);
            for (int i = 0; i < classes.size(); i++) {
                Kind kind = classes.get(i);
                Part part = object.parts[own.size() - classes.size() + i];
                List<Object> found = new ArrayList<>();
                Object m = part == null ? null : kind.method(part, lower);
                if (m != null) {
                    found.add(m);
                }
                for (Kind e : kind.extensions()) {
                    m = registered.contains(e) ? extensionMethod(target, object, e, part, lower) : null;
                    if (m != null) {
                        found.add(m);
                    }
                }
                if (found.size() > 1) {
                    throw fail("not supported: " + q(name) + " to " + kind.shown()
                            + ", which it has more than once with its class extensions, as the manual does not tell which is executed");
                }
                if (found.size() == 1) {
                    return found.get(0);
                }
            }
            return null;
        }

        /**
         * A method of a class extension, which has no data of its own: an invocation of it is in a new Factory or Instance
         * of it, for the object, with the data of the class it extends.
         */
        private static Object extensionMethod(long target, Instance object, Kind extension, Part data, String lower) {
            Part part = object.isClass ? extension.newFactory() : extension.newInstance();
            if (part == null) {
                return null;
            }
            part.handle = target;
            part.extending(data);
            return extension.method(part, lower);
        }

        /**
         * {@code byName}: the class of an INVOKE of a class by its name, else null; {@code isSuper}: of INVOKE SUPER;
         * {@code delegators}: the objects whose delegate it is, which did not understand the message.
         */
        private static Object find(long target, String byName, Instance object, List<Kind> classes, String name, int gives, String given, Area givenArea,
                Arg[] arguments, boolean isSuper, List<Long> delegators) {
            // "A class is guaranteed to be loaded and initialized by the time it receives its first message" (11.4.2),
            // the classes it inherits from first.
            for (int i = classes.size() - 1; i >= 0; i--) {
                if (initialized.add(classes.get(i))) {
                    classes.get(i).initialize();
                }
            }
            Object found = methodOf(target, object, classes, name);
            if (found != null) {
                return entered(target, object, found);
            }
            // "A COBOL call statement to extension-name-1 must be executed before any of the methods in the class extension
            // are invoked" (17.3).
            String lower = Cobol.lowerCase(name);
            for (Kind k : classes) {
                for (Kind e : k.extensions()) {
                    if (!registered.contains(e) && extensionMethod(target, object, e, null, lower) != null) {
                        throw fail(q(name) + " is a method of the class extension " + e.shown()
                                + ", which no CALL registered before it was invoked (17.3)");
                    }
                }
            }
            boolean isClass = object.isClass;
            String what = isClass ? "the class object of" : "an object of";
            String m = isClass ? ofLibrary(OF_BEHAVIOR, name) : null;
            if (m == null) {
                m = ofLibrary(OF_BASE, name);
            }
            if (m == null) {
                m = ofLibrary(RAISING, name);
            }
            if (m == null) {
                m = ofLibrary(NOT_ON_THE_PAGE, name);
            }
            if (m != null && (m.equals("raiseException") || m.equals("raiseExceptionWithTextCollection"))) {
                // The exception handlers are methods written in COBOL, which the ExceptionManager registers.
                return raiseException(target, byName, m, gives, given, arguments);
            }
            // [MF] "CompatibilityError" and "malloc" of Base, which raise exceptions themselves, as in the interpreter.
            if ("CompatibilityError".equals(m)) {
                noArguments(m, arguments);
                return raiseNumber(target, byName, m, INCOMPATIBLE, gives, given);
            }
            if ("malloc".equals(m)) {
                return malloc(target, byName, gives, given, arguments);
            }
            if (m != null) {
                return library(target, object, m, gives, given, arguments);
            }
            String dependent = isClass ? null : dependentMethod(name);
            if (dependent != null && rootOf(object.kind).dependent()) {
                return ofDependent(target, dependent, gives, given, givenArea, arguments);
            }
            Object own = methodOf(target, object, hierarchy(object.kind), "doesNotUnderstand");
            Long delegate = delegates.get(target);
            if (delegate != null) {
                // "Specify an object (aDelegate) that acts as the delegate for this object if the message is not understood"
                // (clbase1x), as `delegated` of cobaltite-runtime.
                String of = what + " " + object.kind.shown();
                if (own != null) {
                    throw fail("not supported: " + q(name) + " to " + of
                            + ", which has a delegate and a method \"doesNotUnderstand\" of its own, as no page tells which of them gets the message");
                }
                if (isSuper && delegators.isEmpty()) {
                    throw fail("not supported: " + q(name) + " to SUPER of " + of + ", which has a delegate, as no page tells whether the delegate gets it");
                }
                if (delegators.contains(delegate)) {
                    throw fail("not supported: " + q(name) + ", which the delegate of " + of
                            + " does not understand, comes back to an object which delegated it, as no page tells what it does then");
                }
                List<Long> next = new ArrayList<>(delegators);
                next.add(target);
                Instance to = all.get((int) (long) delegate - 1);
                if (to.isGone) {
                    throw fail(q(name) + " is delegated to an object which \"finalize\" destroyed");
                }
                if (to.library != null) {
                    return toLibrary(to, name, gives, given, givenArea, arguments);
                }
                return find(delegate, null, to, hierarchy(to.kind), name, gives, given, givenArea, arguments, false, next);
            }
            if (own == null) {
                throw fail(what + " " + object.kind.shown() + " does not understand " + q(name) + ", so Base stops the run");
            }
            if (gives != GIVES_NOTHING) {
                throw fail("not supported: " + q(name) + ", which " + what + " " + object.kind.shown()
                        + " does not understand, with " + given
                        + " after RETURNING, as the manual does not tell what it gets after \"doesNotUnderstand\"");
            }
            return new NotUnderstood(entered(target, object, own), object, name);
        }

        /** An instance method has the class object of SELF in SELFCLASS, which is made for it. */
        private static Object entered(long target, Instance object, Object method) {
            if (!object.isClass) {
                classObject(object.kind);
            }
            foundObject = target;
            return method;
        }

        /** A method which the class library calls, which `running` keeps. */
        private static Object entered(Instance object, Object method) {
            if (!object.isClass) {
                classObject(object.kind);
            }
            return method;
        }

        /** The object whose method the last INVOKE found. */
        private static long foundObject;
        /** The objects whose methods INVOKE called and which are executing, the last last, for "becomes". */
        private static final List<Long> executing = new ArrayList<>();

        /** The method which the last INVOKE found starts. */
        static void executing() {
            executing.add(foundObject);
        }

        /** It came back. */
        static void executed() {
            executing.remove(executing.size() - 1);
        }

        /** A message to the NilObject. */
        private static Object toNil(String name, int gives, String given, Arg[] arguments) {
            String method = ofLibrary(OF_NIL, name);
            if ("equal".equals(method)) {
                if (arguments.length != 1) {
                    throw fail("the method \"equal\" has one parameter");
                }
                if (!arguments[0].isObject()) {
                    throw fail("the method \"equal\" compares with an object, but " + arguments[0] + " is not an object reference");
                }
                return giveBoolean("equal", gives, given, arguments[0].object == 0, "PIC 99 COMP-5");
            }
            // "Return NULL" (clnill03, clnill04, clnill0a); "Cannot finalize this class. Return Null" (clnill07).
            if ("shallowCopy".equals(method) || "copy".equals(method) || "deepCopy".equals(method) || "finalize".equals(method)) {
                noArguments(method, arguments);
                return giveObject(method, gives, given, 0);
            }
            // "Return NULL" in PIC 9(9) COMP-5 (clnill01).
            if ("asParameter".equals(method)) {
                noArguments(method, arguments);
                if (gives == GIVES_INTEGER || gives == GIVES_WHOLE) {
                    return 0;
                }
                if (gives == GIVES_NOTHING) {
                    throw fail("the method \"asParameter\" gives back PIC 9(9) COMP-5, but INVOKE has no RETURNING");
                }
                throw fail("the method \"asParameter\" gives back PIC 9(9) COMP-5, but " + given + " is not described so");
            }
            // "Return NULL" in a POINTER (clnill08).
            if ("getAddress".equals(method)) {
                noArguments(method, arguments);
                if (gives == GIVES_POINTER) {
                    return 0L;
                }
                if (gives == GIVES_NOTHING) {
                    throw fail("the method \"getAddress\" gives back a POINTER, but INVOKE has no RETURNING");
                }
                throw fail("the method \"getAddress\" gives back a POINTER, but " + given + " is not one");
            }
            // "Display \"nil\" on the screen" (clnill05), without ending the line, as "display" of Base does.
            if ("display".equals(method)) {
                noArguments(method, arguments);
                givesNothing(method, gives, given);
                System.out.print("nil");
                return null;
            }
            // "Raise an exception as there can be no instances of NULL" (clnill09).
            if ("new".equals(method)) {
                throw raised("\"new\" of the NilObject, as \"there can be no instances of NULL\" (clnill09)");
            }
            if ("storingObjects".equals(method)) {
                throw fail("not supported: \"storingObjects\" of the NilObject, as its page (clnill0b) does not tell what it gives back");
            }
            if (method != null) {
                throw new AssertionError("all methods of the NilObject are above");
            }
            if (ofLibrary(OF_BASE, name) != null || ofLibrary(OF_BEHAVIOR, name) != null) {
                throw fail("not supported: " + q(name) + " to the NilObject, which a null object reference refers to,"
                        + " as the class library reference does not tell what it does with methods of Base and Behavior");
            }
            throw fail("the NilObject, which a null object reference refers to, does not understand " + q(name) + ", so Base stops the run");
        }

        private static void noArguments(String method, Object[] arguments) {
            if (arguments.length != 0) {
                throw fail("the method " + q(method) + " has no parameters, but INVOKE has USING");
            }
        }

        /** [MF] Why "becomes" is not executed, if it is not, as `becomes_refused` of cobaltite-runtime; 0 is null. */
        private static String becomesRefused(long receiver, long other, String name) {
            if (other == 0) {
                return "not supported: \"becomes\" with " + name + ", which is null, as the page does not tell whether references to the object become null (clbase04)";
            }
            Instance a = all.get((int) receiver - 1);
            Instance b = all.get((int) other - 1);
            if (a.isClass || b.isClass) {
                return "not supported: \"becomes\" of a class object or with one, as \"It is not advised to send this message to a class or to send a class"
                        + " as a parameter\" (clbase04) and the page does not tell what it does then";
            }
            if (b.isGone) {
                return "\"becomes\" with " + name + ", which refers to an object which \"finalize\" destroyed";
            }
            if (delegates.containsKey(receiver) || delegates.containsKey(other)) {
                return "not supported: \"becomes\" of an object which has a delegate or with one, as the page does not tell whether the delegate goes with the"
                        + " object (clbase04)";
            }
            if (hasDependents(receiver) || hasDependents(other)) {
                return "not supported: \"becomes\" of an object which has dependents or is one, or with one, as the page does not tell whether they go with"
                        + " the object (clbase04)";
            }
            for (long[] h : handlers) {
                if (h[0] == receiver || h[0] == other) {
                    return "not supported: \"becomes\" of an object for which the ExceptionManager registered a handler or with one, as the page does not tell"
                            + " whether the handler goes with the object (clbase04)";
                }
            }
            if (executing.contains(receiver) || executing.contains(other)) {
                return "not supported: \"becomes\" while a method of one of the objects is executing, as the page does not tell what its SELF and its data"
                        + " are then (clbase04)";
            }
            for (Object[] r : running) {
                if (r[1] instanceof Long l && (l == receiver || l == other)) {
                    return "not supported: \"becomes\" while a method of one of the objects is executing, as the page does not tell what its SELF and its data"
                            + " are then (clbase04)";
                }
            }
            return null;
        }

        private static void givesNothing(String method, int gives, String given) {
            if (gives != GIVES_NOTHING) {
                throw fail("the method " + q(method) + " gives nothing back, but INVOKE has " + given + " after RETURNING");
            }
        }

        /** A method of Behavior or Base. */
        private static Object library(long target, Instance object, String method, int gives, String given, Arg[] arguments) {
            boolean isClass = object.isClass;
            Kind kind = object.kind;
            switch (method) {
                case "new":
                    noArguments(method, arguments);
                    return giveObject(method, gives, given, newObject(kind));
                case "finalize":
                    if (isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    for (Part p : object.parts) {
                        if (p != null) {
                            p.closeOwnFiles();
                        }
                    }
                    object.isGone = true;
                    forgetDependents(target);
                    return giveObject(method, gives, given, 0);
                case "class":
                    if (isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    return giveObject(method, gives, given, classObject(kind));
                case "copy":
                case "basicCopy":
                    if (isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    if (delegates.containsKey(target)) {
                        throw fail("not supported: " + q(method) + " of an object which has a delegate, as no page tells whether the copy has it too");
                    }
                    if (hasDependents(target)) {
                        throw fail("not supported: " + q(method) + " of an object which has dependents or is one, as no page tells whether the copy has them too");
                    }
                    return giveObject(method, gives, given, shallowCopy(object));
                case "equal":
                    if (arguments.length != 1) {
                        throw fail("the method " + q(method) + " has one parameter");
                    }
                    if (!arguments[0].isObject()) {
                        throw fail("the method " + q(method) + " compares with an object, but " + arguments[0] + " is not an object reference");
                    }
                    return giveBoolean(method, gives, given, arguments[0].object == target, "PIC 99 COMP-5");
                case "setDelegate":
                case "removeDelegate":
                    // "Specify an object (aDelegate) that acts as the delegate for this object if the message is not understood"
                    // (clbase1x); "Remove any delegate for this object" (clbase1r).
                    givesNothing(method, gives, given);
                    if (method.equals("removeDelegate")) {
                        noArguments(method, arguments);
                        delegates.remove(target);
                        return null;
                    }
                    if (arguments.length != 1) {
                        throw fail("the method \"setDelegate\" has one parameter");
                    }
                    if (!arguments[0].isObject()) {
                        throw fail("the method \"setDelegate\" takes an object, but " + arguments[0].name + " is not an object reference");
                    }
                    if (arguments[0].object == 0) {
                        throw fail("not supported: \"setDelegate\" with " + arguments[0].name
                                + ", which is null, as the page does not tell whether it removes the delegate or makes the NilObject one");
                    }
                    delegates.put(target, arguments[0].object);
                    return null;
                case "becomes": {
                    // "Change references to this object to point to lnkObject and vice versa" (clbase04): the two swap
                    // places, as `becomes_refused` of cobaltite-runtime.
                    givesNothing(method, gives, given);
                    if (arguments.length != 1) {
                        throw fail("the method \"becomes\" has one parameter");
                    }
                    if (!arguments[0].isObject()) {
                        throw fail("the method \"becomes\" takes an object, but " + arguments[0].name + " is not an object reference");
                    }
                    String why = becomesRefused(target, arguments[0].object, arguments[0].name);
                    if (why != null) {
                        throw fail(why);
                    }
                    java.util.Collections.swap(all, (int) target - 1, (int) arguments[0].object - 1);
                    // SELF of a method is the handle of its data, which each takes along.
                    for (long h : new long[] {target, arguments[0].object}) {
                        for (Part p : all.get((int) h - 1).parts) {
                            if (p != null) {
                                p.handle = h;
                            }
                        }
                    }
                    return null;
                }
                case "isClass":
                    noArguments(method, arguments);
                    return giveBoolean(method, gives, given, isClass, isClass ? "PIC 9 COMP-5" : "PIC 99 COMP-5");
                case "initializeClass":
                    if (!isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    givesNothing(method, gives, given);
                    return null;
                case "hash":
                    noArguments(method, arguments);
                    return giveInteger(method, gives, given, (int) target);
                case "respondsTo": {
                    // "Return true if this class responds to the message lnkMessage" (clbeha0m), whose name a
                    // CharacterArray has: a method of the class object, of its class or one it inherits from, or of
                    // Behavior, which "is a subclass of Base" (11.3.1). The name has no case and no spaces at its end,
                    // as that of INVOKE.
                    if (!isClass) {
                        break;
                    }
                    if (arguments.length != 1) {
                        throw fail("the method " + q(method) + " has one parameter");
                    }
                    String asked = strip(nameFromData(stringOf(method, false, arguments[0]), "the name which " + arguments[0].name + " gives to \"respondsTo\""));
                    boolean responds = methodOf(target, object, hierarchy(kind), asked) != null || ofLibrary(OF_BEHAVIOR, asked) != null
                            || ofLibrary(OF_BASE, asked) != null;
                    return giveBoolean(method, gives, given, responds, "PIC 99 COMP-5");
                }
                // "Return an instance of the receiver" (clbeha05 of the copy of Server Express 4.0 SP2), as "new".
                case "basicnew":
                    noArguments(method, arguments);
                    return giveObject(method, gives, given, newObject(kind));
                // "Return the name of this class" (clbeha0i of the copy of Server Express 4.0 SP2), as a
                // CharacterArray, as "className" of Base.
                case "Name":
                    noArguments(method, arguments);
                    return giveObject(method, gives, given, newCharacters(bytesForPeople(method, textOfUtf8(nameForPeople(method, kind))), false));
                // The message for which Base sent "doesNotUnderstand" to a method which still runs, as `not_understood`
                // of the class library in cobaltite-runtime (clbase25).
                case "whatdidntIUnderstand": {
                    noArguments(method, arguments);
                    NotUnderstood running = RUNNING.peek();
                    if (running == null || running.object != object) {
                        throw fail("\"whatdidntIUnderstand\" of Base is for the method \"doesNotUnderstand\" which Base sent a message to, while it runs, as otherwise \"you may get unpredictable results\" (clbase25)");
                    }
                    String message = textOfUtf8(running.message);
                    if (message.codePoints().anyMatch(Character::isUpperCase)) {
                        throw fail("not supported: \"whatdidntIUnderstand\" for \"" + message + "\", which has upper case letters: OOCTRL(+F) folds the name of a method in a literal to lower case, but no page tells whether it folds that in an item");
                    }
                    return giveObject(method, gives, given, newCharacters(bytesForPeople(method, message), false));
                }
                // "Return the classname of this instance" (clbase06), as a CharacterArray.
                case "className":
                    if (isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    return giveObject(method, gives, given, newCharacters(bytesForPeople(method, textOfUtf8(nameForPeople(method, kind))), false));
                // "Return a string which contains the description of this object" (clbase0j), as `description_of` of
                // the class library in cobaltite-runtime; "display" displays it, and "displayRecursion" so, as
                // `recursion_of`.
                case "description":
                    noArguments(method, arguments);
                    return giveObject(method, gives, given, newCharacters(bytesForPeople(method, textOfUtf8(descriptionOf(nameForPeople(method, kind), isClass))), false));
                case "display":
                case "displayRecursion": {
                    noArguments(method, arguments);
                    givesNothing(method, gives, given);
                    String description = descriptionOf(nameForPeople(method, kind), isClass);
                    byte[] shown = bytesForPeople(method, textOfUtf8(method.equals("display") ? description : "...recursive reference to " + description + "..."));
                    System.out.write(shown, 0, shown.length);
                    return null;
                }
                // As `OBJECT_HANDLE_SIZE` of the class library in cobaltite-runtime.
                case "size":
                case "sizeInBytes":
                    noArguments(method, arguments);
                    return giveWord(method, gives, given, OBJECT_HANDLE_SIZE);
                // "Returns true if an instance of this class implements lnkMessage" (clbeha0b), as in the interpreter.
                case "implements": {
                    if (!isClass) {
                        break;
                    }
                    if (arguments.length != 1) {
                        throw fail("the method " + q(method) + " has one parameter");
                    }
                    String asked = strip(nameFromData(stringOf(method, false, arguments[0]), "the name which " + arguments[0].name + " gives to \"implements\""));
                    if (kind.extensions().stream().anyMatch(registered::contains)) {
                        throw fail(implementsRefused(kind.shown()));
                    }
                    Part part = kind.newInstance();
                    boolean has = part != null && kind.method(part, Cobol.lowerCase(asked)) != null;
                    return giveBoolean(method, gives, given, has, "PIC 99 COMP-5");
                }
                // "Deallocate memory pointed to by lnkPtr. This memory must have been allocated using malloc method"
                // (clbase0f), as in the interpreter.
                case "dealloc": {
                    if (arguments.length != 1) {
                        throw fail("the method \"dealloc\" takes a POINTER");
                    }
                    if ((arguments[0].shape & SHAPE_POINTER) == 0) {
                        throw fail("the method \"dealloc\" takes a POINTER, but " + arguments[0].name + " is not one");
                    }
                    givesNothing(method, gives, given);
                    long address = pointerOf(arguments[0].area.text(), isLittle);
                    if (!Addresses.blocks.containsKey(address)) {
                        throw fail("\"dealloc\" with " + arguments[0].name + ", which does not have the address of memory which \"malloc\" gave: \"This memory must have been allocated using malloc method\" (clbase0f)");
                    }
                    Addresses.release(address);
                    return null;
                }
                // The methods which answer false, "isMetaClass", "doIdleProcessing", those which do nothing, "species",
                // "baseClass", "superclass" and "isTypeOf", "isSubclass" and "isimmediatesubclass", as in the interpreter.
                case "isMetaClass":
                    noArguments(method, arguments);
                    return giveBoolean(method, gives, given, isClass, "PIC 99 COMP-5");
                case "doIdleProcessing":
                    noArguments(method, arguments);
                    return giveBoolean(method, gives, given, true, "PIC 99 COMP-5");
                case "initializeClassExtension":
                    if (!isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    givesNothing(method, gives, given);
                    return null;
                case "prepareToBeSaved":
                case "readyForApplicationStart":
                    noArguments(method, arguments);
                    givesNothing(method, gives, given);
                    return null;
                case "species":
                    if (isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    return giveObject(method, gives, given, classObject(kind));
                case "baseClass":
                    if (!isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    return giveObject(method, gives, given, target);
                case "superclass":
                    if (!isClass) {
                        break;
                    }
                    noArguments(method, arguments);
                    if (kind.parent == null) {
                        throw fail("not supported: \"superclass\" of " + kind.shown() + ", which inherits from Base, which is not a class written in COBOL");
                    }
                    return giveObject(method, gives, given, classObject(kind.parent));
                case "isTypeOf":
                case "isSubclass":
                case "isimmediatesubclass": {
                    if (isClass != !method.equals("isTypeOf")) {
                        break;
                    }
                    if (arguments.length != 1) {
                        throw fail("the method " + q(method) + " has one parameter");
                    }
                    if (!arguments[0].isObject()) {
                        throw fail("the method " + q(method) + " takes a class, but " + arguments[0].name + " is not an object reference");
                    }
                    Instance asked = arguments[0].object == 0 ? null : all.get((int) arguments[0].object - 1);
                    if (asked == null || !asked.isClass || asked.kind == null) {
                        throw fail("not supported: " + q(method) + " with " + arguments[0].name + ", which is not the class object of a class written in COBOL");
                    }
                    List<Kind> classes = hierarchy(kind);
                    boolean is;
                    switch (method) {
                        case "isTypeOf":
                            is = classes.contains(asked.kind);
                            break;
                        case "isSubclass":
                            is = classes.subList(1, classes.size()).contains(asked.kind);
                            break;
                        default:
                            is = kind.parent == asked.kind;
                    }
                    return giveBoolean(method, gives, given, is, "PIC 99 COMP-5");
                }
                default:
                    if (SIGNALLING.contains(method)) {
                        return toComponent(target, method, gives, given, arguments);
                    }
                    if (ANSWERING_FALSE.contains(method)) {
                        noArguments(method, arguments);
                        return giveBoolean(method, gives, given, false, "PIC 99 COMP-5");
                    }
                    // "Answer true if we are in a DBCS environment otherwise return false" (clbase14), by the rule run.dbcs-environment, as
                    // `dbcs_environment` of cobaltite-runtime.
                    if (method.equals("isDBCSEnvironment")) {
                        noArguments(method, arguments);
                        if (dbcs == null) {
                            throw fail("not supported: the method \"isDBCSEnvironment\" of Base of the class library, as whether the run is in a DBCS environment is the"
                                    + " system's, which Base asks CBL_GET_OS_INFO (clbase14, base.cbl of Personal COBOL for Windows 1.1): set run.dbcs-environment to true or"
                                    + " false in the rules");
                        }
                        return giveBoolean(method, gives, given, dbcs, "PIC 99 COMP-5");
                    }
                    break;
            }
            String of = isClass && OF_BEHAVIOR.contains(method) ? "Behavior" : "Base";
            throw fail(notExecuted(method, of));
        }

        private static Boolean giveBoolean(String method, int gives, String given, boolean value, String picture) {
            if (gives == GIVES_BOOLEAN) {
                return value;
            }
            if (gives == GIVES_NOTHING) {
                throw fail("the method " + q(method) + " gives back " + picture + ", but INVOKE has no RETURNING");
            }
            throw fail("the method " + q(method) + " gives back " + picture + ", but " + given + " is not described so");
        }

        private static Long giveObject(String method, int gives, String given, long object) {
            if (gives == GIVES_OBJECT) {
                return object;
            }
            if (gives == GIVES_NOTHING) {
                throw fail("the method " + q(method) + " gives back an object reference, but INVOKE has no RETURNING");
            }
            throw fail("the method " + q(method) + " gives back an object reference, but " + given + " is not one");
        }

        /**
         * As `give_integer` of cobaltite-runtime: also into a binary item of four bytes without a sign, which has
         * the same number when it is not below zero (HRLHLHOOXT07).
         */
        private static Integer giveInteger(String method, int gives, String given, int value) {
            if (gives == GIVES_INTEGER || gives == GIVES_WHOLE && value >= 0) {
                return value;
            }
            if (gives == GIVES_WHOLE) {
                throw fail("not supported: the method " + q(method) + " gives back " + value + " in PIC S9(9) COMP-5, which " + given
                        + ", a binary item without a sign, would hold as another number");
            }
            if (gives == GIVES_NOTHING) {
                throw fail("the method " + q(method) + " gives back PIC S9(9) COMP-5, but INVOKE has no RETURNING");
            }
            throw fail("the method " + q(method) + " gives back PIC S9(9) COMP-5, but " + given + " is not described so");
        }

        /** [MF] A number which a method gives back in PIC 9(9) COMP-5, as `give_word` of cobaltite-runtime. */
        private static Long giveWord(String method, int gives, String given, long value) {
            if (gives == GIVES_WHOLE) {
                return value;
            }
            if (gives == GIVES_NOTHING) {
                throw fail("the method " + q(method) + " gives back PIC 9(9) COMP-5, but INVOKE has no RETURNING");
            }
            throw fail("the method " + q(method) + " gives back PIC 9(9) COMP-5, but " + given + " is not described so");
        }

        /** As `description_of` of the class library in cobaltite-runtime. */
        private static String descriptionOf(String name, boolean isClass) {
            return isClass ? "the class " + name : "an instance of the class " + name;
        }

        /** As `implements_refused` of the class library in cobaltite-runtime. */
        private static String implementsRefused(String name) {
            return "not supported: \"implements\" of " + name
                    + ", which a class extension extends, as the source of Behavior in Personal COBOL for Windows 1.1 looks in the method dictionary of the class and no page tells whether that has the methods of its class extensions";
        }

        /**
         * The bytes of a text with a name which the class library gives the program (`text` has its characters), in the
         * encoding of the source of the program which sends the message, as `text_in_encoding` of the class library in
         * cobaltite-runtime: a character which the encoding has not, or has more than one code for, is refused.
         */
        private static byte[] bytesForPeople(String method, String text) {
            String decoder = encoding.length > 0 ? encoding[0] : "UTF-8";
            String label = encoding.length > 1 ? encoding[1] : decoder;
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            for (int i = 0; i < text.length(); i = text.offsetByCodePoints(i, 1)) {
                int c = text.codePointAt(i);
                String code;
                switch (decoder) {
                    case "UTF-8":
                        code = charsOfUtf8(new String(Character.toChars(c)));
                        break;
                    case "ISO-8859-1":
                        code = c <= 0xFF ? String.valueOf((char) c) : null;
                        break;
                    case "US-ASCII":
                        code = c < 0x80 ? String.valueOf((char) c) : null;
                        break;
                    case "Shift_JIS":
                    case "EUC-JP": {
                        // The encoder of EUC-JP writes no character of JIS X 0212, three bytes after X'8F' (the WHATWG
                        // encoding standard), as `encode_with` of cobaltite-core.
                        List<String> all = codesOf(decoder).get(c);
                        code = all != null && all.size() == 1 && all.get(0).length() < 3 ? all.get(0) : null;
                        break;
                    }
                    default:
                        if (c >= 0x80) {
                            throw new IllegalStateException("not supported in Java: " + q(method) + " of the class library, which gives a name in " + label
                                    + " when the program runs: Cobol.nameOf reads only UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII");
                        }
                        code = String.valueOf((char) c);
                }
                if (code == null) {
                    throw fail("not supported: " + q(method) + " of the class library gives a name with the character " + new String(Character.toChars(c)) + " (U+"
                            + String.format("%04X", c) + "), for which " + label + ", the encoding in which the source is read, has no single sequence of bytes");
                }
                for (int k = 0; k < code.length(); k++) {
                    out.write(code.charAt(k));
                }
            }
            return out.toByteArray();
        }

        /** The name of a class which the class library gives people, as `name_for_people` of the interpreter. */
        private static String nameForPeople(String method, Kind kind) {
            // The characters are compared, as the interpreter's `to_lowercase` compares them, not the bytes of their UTF-8,
            // of which toLowerCase would change X'C0' to X'DE' too.
            if (!textOfUtf8(kind.word).toLowerCase(java.util.Locale.ROOT).equals(kind.shown())) {
                throw fail("not supported: " + q(method) + " of an object of " + textOfUtf8(kind.word) + ", whose file is \"" + kind.shown()
                        + "\": whether the class library takes the name of CLASS-ID or that of the file, the manual does not tell");
            }
            return kind.name;
        }
    }
    // -- [MF] external floating-point items (HRLHLHPDF40G, HRLHLHPDFA02) --------------------------

    /** [MF] The picture of an external floating-point item: digits, those before the point, and the signs. */
    static final class ExtFloat {
        final int digits;
        final int before;
        final boolean point;
        final boolean plus;
        final boolean expPlus;

        ExtFloat(int digits, int before, boolean point, boolean plus, boolean expPlus) {
            this.digits = digits;
            this.before = before;
            this.point = point;
            this.plus = plus;
            this.expPlus = expPlus;
        }

        int size() {
            return digits + 5 + (point ? 1 : 0);
        }

        private static String nines(int n) {
            return n == 0 ? "" : n == 1 ? "9" : "9(" + n + ")";
        }

        String picture() {
            return (plus ? "+" : "-") + nines(before) + (point ? "." : "V") + nines(digits - before) + "E" + (expPlus ? "+" : "-") + "99";
        }
    }

    private static String extDescribe(char c) {
        if (c >= 0x20 && c <= 0x7e) {
            return "'" + c + "'";
        }
        return String.format("x\"%02X\"", (int) c);
    }

    private static IllegalStateException extFail(String text) {
        return new IllegalStateException(text);
    }

    private static String extInvalid(String bytes, ExtFloat f, String from, String why) {
        StringBuilder shown = new StringBuilder();
        for (int i = 0; i < bytes.length(); i++) {
            char c = bytes.charAt(i);
            shown.append(c >= 0x20 && c <= 0x7e ? c : '?');
        }
        return "not yet: MOVE from the external floating-point item " + from + ", whose bytes " + shown + " are not those of its picture " + f.picture() + ": " + why;
    }

    /** The value of the bytes of an external floating-point item, or the refusal of bytes which are not its form (or are zero). */
    private static BigDecimal extParse(String bytes, ExtFloat f, String from) {
        if (bytes.length() != f.size()) {
            throw extFail(extInvalid(bytes, f, from, "its length is " + bytes.length() + ", not " + f.size() + " bytes"));
        }
        int at = 0;
        char sign = bytes.charAt(at++);
        boolean negative;
        if (sign == '+') {
            if (!f.plus) {
                throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(sign) + " in its sign position"));
            }
            negative = false;
        } else if (sign == '-') {
            negative = true;
        } else if (sign == ' ' && !f.plus) {
            negative = false;
        } else {
            throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(sign) + " in its sign position"));
        }
        StringBuilder significand = new StringBuilder();
        boolean any = false;
        for (int i = 0; i < f.before; i++) {
            char b = bytes.charAt(at++);
            if (b < '0' || b > '9') {
                throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(b) + " in a digit position"));
            }
            any |= b != '0';
            significand.append(b);
        }
        if (f.point) {
            char b = bytes.charAt(at++);
            if (b != '.') {
                throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(b) + " in the position of the decimal point"));
            }
        }
        for (int i = f.before; i < f.digits; i++) {
            char b = bytes.charAt(at++);
            if (b < '0' || b > '9') {
                throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(b) + " in a digit position"));
            }
            any |= b != '0';
            significand.append(b);
        }
        char e = bytes.charAt(at++);
        if (e != 'E') {
            throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(e) + " where the picture has E"));
        }
        char expSign = bytes.charAt(at++);
        boolean exponentNegative;
        if (expSign == '+') {
            if (!f.expPlus) {
                throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(expSign) + " in the sign position of the exponent"));
            }
            exponentNegative = false;
        } else if (expSign == '-') {
            exponentNegative = true;
        } else if (expSign == ' ' && !f.expPlus) {
            exponentNegative = false;
        } else {
            throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(expSign) + " in the sign position of the exponent"));
        }
        int exponent = 0;
        for (int i = 0; i < 2; i++) {
            char b = bytes.charAt(at++);
            if (b < '0' || b > '9') {
                throw extFail(extInvalid(bytes, f, from, from + " has " + extDescribe(b) + " in an exponent digit position"));
            }
            exponent = exponent * 10 + (b - '0');
        }
        if (exponentNegative) {
            exponent = -exponent;
        }
        if (!any) {
            throw extFail("not yet: MOVE from the external floating-point item " + from + ", which is zero: no page tells the value or the sign of zero");
        }
        BigInteger value = new BigInteger(significand.toString());
        if (negative) {
            value = value.negate();
        }
        return new BigDecimal(value, (f.digits - f.before) - exponent);
    }

    private static String formatDecimal(BigDecimal v) {
        String s = v.toPlainString();
        int point = s.indexOf('.');
        if (point >= 0) {
            int end = s.length();
            while (end > point + 1 && s.charAt(end - 1) == '0') {
                end--;
            }
            if (end == point + 1) {
                end = point;
            }
            s = s.substring(0, end);
        }
        return s;
    }

    private static String extRoundedDigits(BigDecimal exact, int n) {
        BigDecimal abs = exact.abs();
        String unscaled = abs.unscaledValue().toString();
        if (abs.scale() < 0) {
            unscaled = unscaled + "0".repeat(-abs.scale());
        }
        char[] out = new char[n];
        for (int i = 0; i < n; i++) {
            out[i] = i < unscaled.length() ? unscaled.charAt(i) : '0';
        }
        char next = n < unscaled.length() ? unscaled.charAt(n) : '0';
        if (next >= '5') {
            int i = n - 1;
            while (i >= 0) {
                if (out[i] < '9') {
                    out[i]++;
                    break;
                }
                out[i] = '0';
                i--;
            }
            if (i < 0) {
                return "1" + new String(out);
            }
        }
        return new String(out);
    }

    private static String externalFrom(BigDecimal value, ExtFloat to, String label, String toName) {
        if (value.signum() == 0) {
            throw extFail("not yet: MOVE of zero to the external floating-point item " + toName + ": no page tells the digits or the sign of zero");
        }
        BigDecimal abs = value.abs();
        String unscaled = abs.unscaledValue().toString();
        int scale = abs.scale();
        String digits;
        int exponent;
        if (scale < 0) {
            digits = unscaled + "0".repeat(-scale);
            exponent = digits.length() - 1;
        } else {
            digits = unscaled;
            exponent = digits.length() - 1 - scale;
        }
        StringBuilder cut = new StringBuilder();
        for (int i = 0; i < to.digits; i++) {
            cut.append(i < digits.length() ? digits.charAt(i) : '0');
        }
        char discarded = to.digits < digits.length() ? digits.charAt(to.digits) : '0';
        if (discarded >= '5') {
            throw extFail("not yet: MOVE of " + label + " to " + toName + ", which has " + to.digits + " digit positions: the last digit would be cut or rounded, and no page tells which");
        }
        int e = exponent + 1 - to.before;
        if (e < -99 || e > 99) {
            throw extFail("not yet: MOVE of a value to " + toName + ": the exponent must be a PIC 99 (HRLHLHPDF40G)");
        }
        float shortValue = value.floatValue();
        double longValue = value.doubleValue();
        String[] names = {"COMP-1", "COMP-2"};
        for (int i = 0; i < 2; i++) {
            boolean finite = i == 0 ? Float.isFinite(shortValue) : Double.isFinite(longValue);
            boolean zero = i == 0 ? shortValue == 0.0f : longValue == 0.0;
            if (!finite) {
                throw extFail("not yet: MOVE of a value to " + toName + ": overflow (" + names[i] + ")");
            }
            if (zero) {
                throw extFail("not yet: MOVE of a value to " + toName + ": underflow (" + names[i] + ")");
            }
            BigDecimal exact = i == 0 ? FastExt.shortExact(shortValue) : FastExt.longExact(longValue);
            if (!extRoundedDigits(exact, to.digits).equals(cut.toString())) {
                throw extFail("not yet: MOVE of a value to " + toName + ", whose picture " + to.picture() + " has " + to.digits
                        + " digits: COMP-1 and COMP-2 do not give the same digits, and no page tells which is the equivalent internal floating-point value (HRLHLHPDFA02)");
            }
        }
        StringBuilder out = new StringBuilder();
        out.append(value.signum() < 0 ? '-' : to.plus ? '+' : ' ');
        for (int i = 0; i < to.digits; i++) {
            if (i == to.before && to.point) {
                out.append('.');
            }
            out.append(cut.charAt(i));
        }
        if (to.point && to.before == to.digits) {
            out.append('.');
        }
        out.append('E');
        out.append(e < 0 ? '-' : to.expPlus ? '+' : ' ');
        int absE = Math.abs(e);
        out.append((char) ('0' + absE / 10));
        out.append((char) ('0' + absE % 10));
        return out.toString();
    }

    /** A small holder of the exact expansions of a float and a double, which `externalFrom` checks. */
    static final class FastExt {
        static BigDecimal shortExact(float value) {
            return new BigDecimal((double) value);
        }

        static BigDecimal longExact(double value) {
            return new BigDecimal(value);
        }
    }

    static String externalFromNumber(BigDecimal value, ExtFloat to, String toName) {
        return externalFrom(value, to, formatDecimal(value), toName);
    }

    static String externalFromFloat32(float value, ExtFloat to, String toName) {
        return externalFrom(new BigDecimal((double) value), to, plainDecimal(Float.toString(value)), toName);
    }

    static String externalFromFloat64(double value, ExtFloat to, String toName) {
        return externalFrom(new BigDecimal(value), to, plainDecimal(Double.toString(value)), toName);
    }

    /** The shortest digits which identify a float or double, in plain decimal without a trailing `.0`, as Rust's Display writes them. */
    private static String plainDecimal(String text) {
        if (text.equals("0.0") || text.equals("-0.0")) {
            return text.startsWith("-") ? "-0" : "0";
        }
        return new BigDecimal(text).stripTrailingZeros().toPlainString();
    }

    static String externalFromExternal(String bytes, ExtFloat from, ExtFloat to, String fromName, String toName) {
        BigDecimal value = extParse(bytes, from, fromName);
        return externalFrom(value, to, "a value", toName);
    }

    static BigDecimal externalToNumber(String bytes, ExtFloat from, String fromName, String toName) {
        return extParse(bytes, from, fromName);
    }

    static float externalToComp1(String bytes, ExtFloat from, String fromName, String toName) {
        BigDecimal value = extParse(bytes, from, fromName);
        float direct = (float) finite(value.floatValue());
        float via = (float) value.doubleValue();
        if (Float.floatToRawIntBits(direct) != Float.floatToRawIntBits(via)) {
            throw extFail("not yet: MOVE from " + fromName + " to the internal floating-point item " + toName
                    + ": no page tells whether the equivalent internal value is COMP-1 or COMP-2 (HRLHLHPDFA02)");
        }
        return direct;
    }

    static double externalToComp2(String bytes, ExtFloat from, String fromName, String toName) {
        BigDecimal value = extParse(bytes, from, fromName);
        double direct = finite(value.doubleValue());
        double via = (double) value.floatValue();
        if (Double.doubleToRawLongBits(direct) != Double.doubleToRawLongBits(via)) {
            throw extFail("not yet: MOVE from " + fromName + " to the internal floating-point item " + toName
                    + ": no page tells whether the equivalent internal value is COMP-1 or COMP-2 (HRLHLHPDFA02)");
        }
        return direct;
    }

}
