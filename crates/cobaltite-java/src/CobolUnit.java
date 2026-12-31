import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.function.IntConsumer;
import java.util.function.IntSupplier;

/**
 * [MF] The unit test routines of the Micro Focus Unit Testing Framework (GUID-D6AC86CD), and the
 * run of a test case, which `cobaltite test --java` starts as a process of its own, as
 * -process:separate has it (GUID-E3D17BF8). What it says is what the interpreter says.
 */
final class CobolUnit {
    private CobolUnit() {
    }

    /** The messages of the routines in the call which has not come back yet. */
    private static final List<String> said = new ArrayList<>();

    /** MFU_ASSERT_FAIL and MFUFMSG (GUID-4F11D926, GUID-7412461D): the message has this length. */
    static void say(String routine, CobolLibrary.Arguments message, long length) {
        int size = message.size(0);
        if (length < 0) {
            throw new IllegalStateException("CALL \"" + routine + "\": the length of the message is not a number of 0 or more");
        }
        if (length > size) {
            throw new IllegalStateException("CALL \"" + routine + "\": the length " + length + " is more than the " + size + " bytes of " + message.name(0));
        }
        said.add(message.read(0, 0, (int) length));
    }

    /** MFU_ASSERT_FAIL_Z and MFUFMSGZ (GUID-E42A30E9, GUID-655B7E7E): the message ends with a null. */
    static void sayZ(String routine, CobolLibrary.Arguments message) {
        String text = message.text(0, 0, message.size(0), CobolLibrary.End.NULL);
        int end = text.length() - 1;
        if (end < 0 || text.charAt(end) != 0) {
            throw new IllegalStateException("CALL \"" + routine + "\": " + message.name(0) + " has no null, which ends the message");
        }
        said.add(text.substring(0, end));
    }

    /**
     * Calls the program, then the entry points whose numbers are in `args`, and tells in the file of
     * COBALTITE_UNIT_RESULTS what came of each, as `cobaltite_native::unit` does: a line
     * `back <code>` or `stopped <code>` for each call, `said <call> <hex>` for each message,
     * `failed <0 or 1> <hex>` for what went wrong (1 for what Cobaltite does not do), and `done`.
     * At the end {@code end} closes the files left open, also after an error, which is the one that is told then.
     */
    static void run(String[] args, java.lang.Runnable program, IntConsumer enter, IntSupplier code, java.lang.Runnable end) {
        String file = System.getenv("COBALTITE_UNIT_RESULTS");
        if (file == null) {
            throw new IllegalStateException("COBALTITE_UNIT_RESULTS is not set");
        }
        PrintStream results;
        try {
            results = new PrintStream(new FileOutputStream(file), true, StandardCharsets.ISO_8859_1);
        } catch (FileNotFoundException e) {
            throw new IllegalStateException(file + ": " + e.getMessage(), e);
        }
        int calls = 0;
        try {
            for (int i = -1; i < args.length; i++) {
                if (i < 0) {
                    program.run();
                } else {
                    enter.accept(Integer.parseInt(args[i]));
                }
                tellSaid(results, calls);
                results.println("back " + code.getAsInt());
                calls++;
            }
            end.run();
            System.out.flush();
            results.println("done");
        } catch (Cobol.StopRun stop) {
            tellSaid(results, calls);
            results.println("stopped " + stop.code);
            try {
                end.run();
                System.out.flush();
            } catch (RuntimeException e) {
                failed(results, calls, e);
            }
        } catch (RuntimeException e) {
            failed(results, calls, e);
            endAfterError(end);
        } catch (ExceptionInInitializerError e) {
            // A program whose object is made when it is first called, and fails then (an EXTERNAL record longer than
            // before), as the generated main tells it (`Cobol.failed`).
            if (!(e.getCause() instanceof RuntimeException cause)) {
                endAfterError(end);
                throw e;
            }
            failed(results, calls, cause);
            endAfterError(end);
        } catch (java.lang.Error e) {
            // As the generated main: the JVM tells it.
            endAfterError(end);
            throw e;
        }
        results.close();
    }

    /** As `CobolFile.closeAllAfterError`, which is there only if a program has files. */
    private static void endAfterError(java.lang.Runnable end) {
        try {
            end.run();
        } catch (RuntimeException e) {
            // The test case has failed already.
        }
    }

    /** Tells what went wrong in call `calls`. */
    private static void failed(PrintStream results, int calls, RuntimeException e) {
        Cobol.Left.of(e);
        tellSaid(results, calls);
        System.out.flush();
        String message = e.getMessage() == null ? e.toString() : e.getMessage();
        String text = (e instanceof Cobol.NotClosed ? "" : Cobol.where(e)) + message;
        results.println("failed " + (message.startsWith("not supported") ? 1 : 0) + " " + hex(text.getBytes(StandardCharsets.UTF_8)));
    }

    private static void tellSaid(PrintStream results, int call) {
        for (String message : said) {
            results.println("said " + call + " " + hex(message.getBytes(StandardCharsets.ISO_8859_1)));
        }
        said.clear();
    }

    private static String hex(byte[] bytes) {
        StringBuilder out = new StringBuilder();
        for (byte b : bytes) {
            out.append(String.format("%02x", b & 0xFF));
        }
        return out.toString();
    }
}
