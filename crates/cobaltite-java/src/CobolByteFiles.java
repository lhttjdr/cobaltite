import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.AccessDeniedException;
import java.nio.file.FileSystemException;
import java.nio.file.Files;
import java.nio.file.NoSuchFileException;
import java.nio.file.OpenOption;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.nio.file.attribute.BasicFileAttributes;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * [MF] The routines for byte-stream files, CBL_CREATE_FILE to CBL_FLUSH_FILE, for a CALL by a literal: the rules of
 * `cobaltite_runtime::byte_files` in Java, with its names and texts (design/mf-library-byte-streams.md). `byte_file_call` of
 * library.rs makes the calls.
 */
final class CobolByteFiles {

    private static final int AT_END = 0x3130;
    static final int NOT_FOUND = nine(13);
    private static final int DENIED = nine(65);
    static final int NO_FOLDER = nine(9);
    static final int IS_FOLDER = nine(21);
    private static final int WRONG_MODE = nine(34);
    static final int NO_RIGHTS = nine(37);
    static final int NO_NAME = nine(104);
    private static final int NOT_OPEN = nine(142);

    /** What the refusal of a COBOL OPEN of a file which a routine has open ends with (UCA056), from the registry. */
    static final String OPEN_BY_ROUTINE = "@uca056@";

    static final int TRIES = 20;
    static final String LOCK = ".cobaltite-lock";
    private static final String SHARED = ".cobaltite-bytes";

    /** The points, in the order in which library.rs gives their decisions. */
    private static final int OVER_THE_END = 0;
    private static final int FAILED = 1;
    private static final int GAP = 2;
    private static final int VALUE = 3;
    private static final int COBOL_OPEN = 4;

    static int nine(int error) {
        return 0x3900 + error;
    }

    private record Mode(boolean reads, boolean writes, boolean isLarge, boolean deniesReading, boolean deniesWriting) {

        /** Null for a value which the page does not have (UCA055). */
        static Mode of(boolean creating, int access, int deny) {
            int kind = access & ~64;
            boolean isOld = creating && access == 0;
            if (kind > 3 || kind == 0 && !isOld || deny > 3) {
                return null;
            }
            boolean reads = kind == 1 || kind == 3;
            if (!reads && deny != 0) {
                return null;
            }
            return new Mode(reads, kind != 1, (access & 64) != 0, deny == 0 || deny == 2, deny == 0 || deny == 1);
        }

        private boolean denies(Mode other) {
            return deniesReading && other.reads || deniesWriting && other.writes;
        }

        boolean goesWith(Mode other) {
            return !denies(other) && !other.denies(this);
        }

        boolean onlyReads() {
            return reads && !writes && !deniesReading;
        }

        boolean canBeShared() {
            return !deniesWriting || !deniesReading && !onlyReads();
        }
    }

    /** `locks` are those of this run: of the file, of those which others can be beside, and of a reader which denies writing; null without one. */
    private record Handle(FileChannel file, Path path, Mode mode, CobolFile.RunLock[] locks, boolean needsAlone) {

        void close() {
            try {
                file.close();
            } catch (IOException e) {
                // What was written is with the system already.
            }
            freeAll(locks, needsAlone);
        }
    }

    private static void freeAll(CobolFile.RunLock[] locks, boolean needsAlone) {
        if (needsAlone) {
            locks[0].giveAlone();
        }
        for (CobolFile.RunLock lock : locks) {
            free(lock);
        }
    }

    static void free(CobolFile.RunLock lock) {
        if (lock != null) {
            lock.free();
        }
    }

    private static final Map<Integer, Handle> OPEN = new LinkedHashMap<>();
    private static int last;
    private static final Set<Path> WARNED = new HashSet<>();

    /** At the end of the run (HRCLRHCALL1K). */
    static void closeAll() {
        OPEN.values().forEach(Handle::close);
        OPEN.clear();
        CobolWholeFiles.forget();
    }

    /** Before a COBOL OPEN: whether a routine has the file open in this run (UCA056). */
    static boolean hasOpen(Path path) {
        return OPEN.values().stream().anyMatch(h -> isSame(h.path, path));
    }

    static boolean isSame(Path a, Path b) {
        try {
            return Files.isSameFile(a, b);
        } catch (IOException e) {
            return a.toAbsolutePath().normalize().equals(b.toAbsolutePath().normalize());
        }
    }

    private final String does;
    private final String name;
    private final String page;
    final CobolLibrary.Arguments at;
    /** The numbers which are passed BY VALUE. */
    final Number[] values;
    final CobolFile names;
    private final String[] points;
    /** The point which the status is after the call, and its decision, or null; and whether it is a number which is not 0. */
    private String code;
    private String decision;
    private boolean isFailure;
    /** The same for an argument. */
    private String codeOfBuffer;
    private String decisionOfBuffer;
    private int status;

    private CobolByteFiles(String does, String name, String page, CobolLibrary.Arguments at, Number[] values, CobolFile names, String[] points) {
        this.does = does;
        this.name = name;
        this.page = page;
        this.at = at;
        this.values = values;
        this.names = names;
        this.points = points;
    }

    /**
     * Executes a CALL. `at` has the arguments which are not BY VALUE and `values` the others, `sizes` how many bytes each of `at` needs
     * and `shorter` what is said if it has fewer, `names` the mapping of file names, `points` the decision of each point: `-` and the
     * refusal, or `+` and the warning.
     */
    static CobolByteFiles call(String does, String name, String page, CobolLibrary.Arguments at, int[] sizes, String[] shorter, Number[] values,
            CobolFile names, String[] points) {
        for (int i = 0; i < at.count(); i++) {
            if (at.size(i) < sizes[i]) {
                throw new IllegalStateException(shorter[i]);
            }
        }
        CobolByteFiles call = new CobolByteFiles(does, name, page, at, values, names, points);
        try {
            call.status = switch (does) {
                case "CreateFile", "OpenFile" -> call.open();
                case "ReadFile" -> call.read();
                case "WriteFile" -> call.write();
                case "CloseFile" -> call.close();
                case "FlushFile" -> call.flush();
                default -> new CobolWholeFiles(call).execute(does);
            };
        } catch (IOException | IllegalArgumentException e) {
            throw refusal("which the system ended with an error for which no status is told: " + e, name, page);
        }
        return call;
    }

    /** The status, which is stored first; then {@link #leaves}. */
    int status() {
        return status;
    }

    /**
     * What the call does not tell is marked in the item of the status and in that of the details, so that a look at it is the point. It is
     * decided here if there is no such item which is followed (null); `hasStatus` is false for RETURNING NOTHING, `hasBuffer` where
     * the program has no such argument or gives a copy.
     */
    void leaves(boolean hasStatus, Cobol.Area ofStatus, boolean hasBuffer, Cobol.Area ofBuffer) {
        if (code != null && hasStatus) {
            leave(ofStatus, code, decision, isFailure);
        }
        if (codeOfBuffer != null && hasBuffer) {
            leave(ofBuffer, codeOfBuffer, decisionOfBuffer, false);
        }
    }

    private static void leave(Cobol.Area area, String code, String decision, boolean isFailure) {
        if (area == null) {
            decide(decision);
        } else {
            Cobol.untold(area, code, decision, isFailure);
        }
    }

    void decide(int point) {
        decide(points[point]);
    }

    private static void decide(String decision) {
        if (decision.startsWith("-")) {
            throw new IllegalStateException(decision.substring(1));
        }
        Cobol.noted(decision.substring(1));
    }

    private IllegalStateException notAllowed(String what) {
        return never(VALUE, what);
    }

    /** A point which has no value at any level. */
    IllegalStateException never(int point, String what) {
        return new IllegalStateException(points[point].substring(1).replace("@what@", what));
    }

    IllegalStateException refusal(String what) {
        return refusal(what, name, page);
    }

    private static IllegalStateException refusal(String what, String name, String page) {
        return new IllegalStateException("not supported: CALL " + name + ' ' + what + " (" + page + ")");
    }

    private int failed(int number) {
        return fails(number, "UCA053", FAILED);
    }

    /** The status of a failure, whose number is a point. */
    int fails(int number, String code, int point) {
        this.code = code;
        decision = points[point];
        isFailure = true;
        return number;
    }

    void leavesBuffer(String code, int point) {
        codeOfBuffer = code;
        decisionOfBuffer = points[point];
    }

    int number(int which) {
        return at.read(which, 0, 1).charAt(0);
    }

    /** COMP-X; one of eight bytes is a number without a sign. */
    private long count(int which, int size) {
        String bytes = at.read(which, 0, size);
        long n = 0;
        for (int i = 0; i < size; i++) {
            n = n << 8 | bytes.charAt(i);
        }
        return n;
    }

    static byte[] bytes(String chars) {
        return chars.getBytes(StandardCharsets.ISO_8859_1);
    }

    private static String chars(byte[] bytes, int size) {
        return new String(bytes, 0, size, StandardCharsets.ISO_8859_1);
    }

    /** X(4) COMP-5. */
    private int handle() {
        return ByteBuffer.wrap(bytes(at.read(0, 0, 4))).order(ByteOrder.nativeOrder()).getInt();
    }

    private int close() {
        Handle h = OPEN.remove(handle());
        if (h == null) {
            return failed(NOT_OPEN);
        }
        h.close();
        return 0;
    }

    private int flush() throws IOException {
        Handle h = OPEN.get(handle());
        if (h == null) {
            return failed(WRONG_MODE);
        }
        h.file.force(false);
        return 0;
    }

    private int open() throws IOException {
        boolean creating = does.equals("CreateFile");
        int access = number(1);
        int deny = number(2);
        int device = number(3);
        Mode mode = Mode.of(creating, access, deny);
        if (mode == null) {
            throw notAllowed("with access-mode " + access + " and deny-mode " + deny);
        }
        if (device != 0) {
            throw notAllowed("with device " + device);
        }
        String file = nameOf(at.text(0, 0, at.size(0), CobolLibrary.End.NAME));
        if (file.isEmpty()) {
            return failed(NO_NAME);
        }
        String found;
        try {
            found = names.placeOfRoutine(file, creating);
        } catch (CobolFile.MappingStatus e) {
            throw refusal("of a name which the mapping of file names gives no place, which is no file", name, page);
        }
        if (found == null) {
            throw refusal("of a device or a command, which is no file", name, page);
        }
        Path path = Path.of(found);
        if (isInLibrary(path)) {
            throw refusal("of a file in a library (.lbr), which is not done yet", name, page);
        }
        if (CobolFile.OPEN.stream().anyMatch(f -> f.isAt(path))) {
            decide(points[COBOL_OPEN]);
        }
        Path folder = path.getParent();
        // Path has dropped the separator at the end: a file which is there is no folder.
        boolean isFolderName = CobolFile.namesFolder(found);
        try {
            if (Files.readAttributes(path, BasicFileAttributes.class).isDirectory()) {
                return failed(IS_FOLDER);
            }
            if (isFolderName) {
                return failed(NO_FOLDER);
            }
        } catch (NoSuchFileException e) {
            if (folder != null && !Files.isDirectory(folder) || creating && isFolderName) {
                return failed(NO_FOLDER);
            }
            if (!creating) {
                return NOT_FOUND;
            }
        } catch (AccessDeniedException e) {
            return failed(NO_RIGHTS);
        } catch (FileSystemException e) {
            if (folder != null && !Files.isDirectory(folder)) {
                return failed(NO_FOLDER);
            }
            throw e;
        }
        // Who makes a file empty writes it.
        Mode changes = new Mode(mode.reads, mode.writes || creating, mode.isLarge, mode.deniesReading, mode.deniesWriting);
        if (OPEN.values().stream().anyMatch(h -> isSame(h.path, path) && !changes.goesWith(h.mode))) {
            return DENIED;
        }
        CobolFile.RunLock[] locks = locks(path, changes);
        if (locks == null) {
            return DENIED;
        }
        FileChannel channel = null;
        // From here on each way out gives it back.
        boolean needsAlone = !changes.onlyReads() && locks[0] != null;
        if (needsAlone) {
            locks[0].needAlone();
        }
        try {
            String left = CobolFile.leftBeside(path, changes.writes && locks[0] != null);
            if (left != null) {
                throw refusal(left, name, page);
            }
            Set<OpenOption> options = new HashSet<>();
            if (mode.reads) {
                options.add(StandardOpenOption.READ);
            }
            if (mode.writes || creating) {
                options.add(StandardOpenOption.WRITE);
            }
            if (creating) {
                options.add(StandardOpenOption.CREATE);
            }
            channel = FileChannel.open(path, options);
            if (creating) {
                channel.truncate(0);
            }
        } catch (AccessDeniedException e) {
            return failed(NO_RIGHTS);
        } catch (FileSystemException e) {
            if (String.valueOf(e.getReason()).contains("Read-only file system")) {
                return failed(NO_RIGHTS);
            }
            throw e;
        } finally {
            if (channel == null) {
                freeAll(locks, needsAlone);
            }
        }
        OPEN.put(++last, new Handle(channel, path, mode, locks, needsAlone));
        byte[] handle = ByteBuffer.allocate(4).order(ByteOrder.nativeOrder()).putInt(last).array();
        at.put(4, 0, chars(handle, 4));
        return 0;
    }

    /** As `lease` there: the lock of COBOL files, that of those which others can be beside and the mark of a reader which denies writing; null if another run has the file. */
    private CobolFile.RunLock[] locks(Path path, Mode mode) throws IOException {
        CobolFile.RunLock[] taken = new CobolFile.RunLock[3];
        if (Files.exists(path) && !Files.isRegularFile(path)) {
            return taken;
        }
        Path place = CobolFile.RunLock.beside(path, LOCK);
        Path mark = CobolFile.RunLock.beside(path, SHARED);
        boolean isAlone = !mode.onlyReads();
        CobolFile.RunLock own = CobolFile.RunLock.ofThisRun(place);
        boolean isTaken = true;
        if (own != null) {
            if (isAlone && !strengthened(own)) {
                isTaken = false;
            } else {
                taken[0] = own.another();
            }
        } else {
            try {
                taken[0] = CobolFile.RunLock.take(place, isAlone, TRIES);
                isTaken = taken[0] != null;
            } catch (IOException e) {
                if (isAlone && WARNED.add(place)) {
                    System.out.flush();
                    System.err.println("warning: other runs are not kept from the file " + path.getFileName() + " (" + path
                        + ") while it is open, so what one of them writes can be lost: no lock can be had at " + place + ": " + e);
                }
            }
        }
        if (!isTaken) {
            boolean isCertain = mode.deniesWriting && (mode.deniesReading || mode.onlyReads());
            if (isCertain || !Files.exists(mark) || isFree(mark)) {
                return null;
            }
            throw refusal("of the file " + path + ", which another run has open with a deny-mode by which both could have it: that is not done here,"
                + " and nothing was opened", name, page);
        }
        if (mode.onlyReads() && mode.deniesWriting && taken[0] != null) {
            CobolFile.Mark ofReader = CobolFile.markOfReader(path);
            if (!ofReader.isAllowed()) {
                free(taken[0]);
                return null;
            }
            taken[2] = ofReader.lock();
        }
        if (mode.canBeShared()) {
            CobolFile.RunLock ofRun = CobolFile.RunLock.ofThisRun(mark);
            try {
                taken[1] = ofRun != null ? ofRun.another() : CobolFile.RunLock.take(mark, false, TRIES);
            } catch (IOException e) {
                // Others are denied then, though the deny-mode would let them.
            }
        }
        return taken;
    }

    private static boolean strengthened(CobolFile.RunLock lock) {
        try {
            for (int tried = 1; tried <= TRIES; tried++) {
                if (lock.strengthen()) {
                    return true;
                }
                if (!lock.isHeld()) {
                    return false;
                }
                CobolFile.RunLock.pause();
            }
        } catch (IOException e) {
            // It is not for this run alone.
        }
        return false;
    }

    private static boolean isFree(Path mark) {
        try {
            CobolFile.RunLock own = CobolFile.RunLock.ofThisRun(mark);
            return own != null ? !own.isWithOthers(TRIES) : CobolFile.RunLock.isFree(mark, TRIES);
        } catch (IOException e) {
            return true;
        }
    }

    /** What CBL_READ_FILE and CBL_WRITE_FILE get in numbers; `isSize`: with flags 128 only the size of the file is asked for. */
    private record Numbers(int handle, long offset, int count, boolean isSize) {
    }

    /** As `numbers` there: each is read once, and with flags 128 CBL_READ_FILE uses neither the offset nor the count (HRCLRHCALL3K). */
    private Numbers numbers() {
        int handle = handle();
        int flags = number(3);
        boolean isSize = does.equals("ReadFile") && flags == 128;
        long offset = isSize ? 0 : count(1, 8);
        long count = isSize ? 0 : count(2, 4);
        if (flags != 0 && !isSize) {
            throw notAllowed("with flags " + flags);
        }
        if (count > at.size(4)) {
            throw notAllowed("with byte-count " + count + ", more than the " + at.size(4) + " bytes of buffer");
        }
        Handle h = OPEN.get(handle);
        if (Long.compareUnsigned(offset, 0xFFFFFFFFL) > 0 && h != null && !h.mode.isLarge) {
            throw notAllowed("with file-offset " + Long.toUnsignedString(offset) + ", for which 64 has to be added to access-mode");
        }
        return new Numbers(handle, offset, (int) count, isSize);
    }

    private int read() throws IOException {
        Numbers n = numbers();
        Handle h = OPEN.get(n.handle);
        if (h == null || !h.mode.reads) {
            return failed(WRONG_MODE);
        }
        long size = h.file.size();
        if (n.isSize) {
            at.put(1, 0, chars(ByteBuffer.allocate(8).putLong(size).array(), 8));
            // The buffer is as before (community.rocketsoftware.com, article 18676).
            return 0;
        }
        long offset = n.offset;
        if (Long.compareUnsigned(offset, size) >= 0) {
            return AT_END;
        }
        ByteBuffer into = ByteBuffer.allocate(n.count);
        while (into.hasRemaining() && h.file.read(into, offset + into.position()) > 0) {
            // It goes on until the count or the end of the file.
        }
        if (into.position() > 0) {
            at.put(4, 0, chars(into.array(), into.position()));
        }
        if (into.hasRemaining()) {
            code = "UCA051";
            decision = points[OVER_THE_END];
        }
        return 0;
    }

    private int write() throws IOException {
        Numbers n = numbers();
        long offset = n.offset;
        // Before the handle and the file are looked at: a buffer which is not known ends the run whatever these are.
        ByteBuffer from = ByteBuffer.wrap(n.count > 0 ? bytes(at.read(4, 0, n.count)) : new byte[0]);
        Handle h = OPEN.get(n.handle);
        if (h == null || !h.mode.writes) {
            return failed(WRONG_MODE);
        }
        if (offset < 0) {
            throw new IOException("the offset " + Long.toUnsignedString(offset) + " is too large");
        }
        long size = h.file.size();
        if (n.count == 0) {
            if (offset < size) {
                h.file.truncate(offset);
            } else if (offset > size) {
                h.file.write(ByteBuffer.wrap(new byte[1]), offset - 1);
            }
            return 0;
        }
        if (offset > size) {
            decide(points[GAP]);
        }
        while (from.hasRemaining()) {
            h.file.write(from, offset + from.position());
        }
        return 0;
    }

    /**
     * As `name_of` there. A space, a quotation mark and x"00" are never the second byte of a character in the encodings which Java
     * reads names in.
     */
    static String nameOf(String bytes) {
        StringBuilder out = new StringBuilder();
        boolean isQuoted = false;
        for (int i = 0; i < bytes.length(); i++) {
            char b = bytes.charAt(i);
            if (b == '"') {
                if (isQuoted && i + 1 < bytes.length() && bytes.charAt(i + 1) == '"') {
                    out.append('"');
                    i++;
                } else {
                    isQuoted = !isQuoted;
                }
            } else if (b == 0 || b == ' ' && !isQuoted) {
                break;
            } else {
                out.append(b);
            }
        }
        // Quotation marks which do not end: the item can end before them, with the spaces behind the name.
        return isQuoted ? out.toString().replaceAll(" +$", "") : out.toString();
    }

    static boolean isInLibrary(Path path) {
        for (Path p = path.getParent(); p != null; p = p.getParent()) {
            Path last = p.getFileName();
            String of = last == null ? "" : last.toString().toLowerCase(Locale.ROOT);
            if (of.length() > 4 && of.endsWith(".lbr") && !Files.isDirectory(p)) {
                return true;
            }
        }
        return false;
    }
}
