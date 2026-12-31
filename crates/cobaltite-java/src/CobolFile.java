import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.channels.FileLock;
import java.nio.channels.OverlappingFileLockException;
import java.nio.charset.StandardCharsets;
import java.nio.file.AccessDeniedException;
import java.nio.file.FileAlreadyExistsException;
import java.nio.file.FileSystemException;
import java.nio.file.Files;
import java.nio.file.InvalidPathException;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.nio.file.attribute.BasicFileAttributes;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.HashSet;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

/**
 * A sequential file of a program which was made from COBOL.
 *
 * <p>A record is a text with one character for each byte, without the spaces at its end. The file is the one which an
 * environment variable names, {@code DD_} and the name in the program or that name alone. Without one the name itself is
 * the path.
 *
 * <p>If the program looks at the FILE STATUS it has to find errors by itself. Otherwise an error is an exception.
 */
class CobolFile {

    private enum Kind {
        /** Lines of text, without the spaces at their end. */
        LINES,
        /** Records of the same length, one right after the other. */
        FIXED,
        /** Records with their length in front: two bytes, which count the four bytes before the record as well. */
        VARYING,
        /** The same as GnuCOBOL has it: they only count the record. */
        COUNTED,
        /** Lines and pages for a printer. */
        PRINT,
        /**
         * A line advancing file of Micro Focus (fhorgs of Net Express 3.1): a carriage return first, and each record
         * ends with one, without its spaces at the end; line feeds or a form feed go before or after it.
         */
        ADVANCING,
        /**
         * As Micro Focus has them: a header of 128 bytes, and before each record one of 2 bytes, or of 4 if there can be
         * records of 4095 bytes or more. Each record ends at a multiple of 4 bytes, and takes at least 8.
         */
        HEADED
    }

    /** The size of the header of a file which is {@link Kind#HEADED}. */
    static final int FILE_HEADER = 128;

    static final Set<CobolFile> OPEN = new LinkedHashSet<>();

    /** Where a path which the program names is, see {@link Cobol#folder}. */
    private static String at(String path) {
        if (Cobol.folder == null) {
            return path;
        }
        // A separator at the end counts, and Path drops it.
        String place = Cobol.at(Path.of(path)).toString();
        return namesFolder(path) && !namesFolder(place) ? place + java.io.File.separator : place;
    }

    /** As `names_a_folder` of cobaltite-runtime: whether the path has a separator at its end, so that it can only name a folder. */
    static boolean namesFolder(String path) {
        return path.endsWith("/") || java.io.File.separatorChar == '\\' && path.endsWith("\\");
    }

    /** The extended file status 9/042 of Micro Focus, a broken pipe (HRERRHRERR18): the second character has that number. */
    private static final String BROKEN_PIPE = "9" + (char) 42;

    /** The extended file status 9/041 of an OPEN of Micro Focus: "Corrupt index file" (RT041, emfsta of Server Express 4.0 SP2). */
    static final String BROKEN_INDEX = "9" + (char) 41;
    /** The extended file status 9/065 of an OPEN: another file has the path (BKFHFHSHAFS012), see {@link #lockedOn}. */
    static final String FILE_LOCKED = "9" + (char) 65;

    /** The extended file status 9/068 of a READ, REWRITE or DELETE: another file has locked the record (BKFHFHSHAFS012), see {@link RecordLocks}. */
    static final String RECORD_LOCKED = "9" + (char) 68;

    /** The extended file status 9/007 of a full disk (BKFHFHFSTAS008), see {@link #statusOf}. */
    private static final String DISK_FULL = "9" + (char) 7;
    /** [MF] 9/021: what OPEN OUTPUT is to write is a folder. */
    static final String IS_FOLDER = "9" + (char) 21;
    /** [MF] 9/029: DELETE FILE of an open file (HRERRHRERR0V; fhscod of Server Express 2.0). */
    private static final String DELETES_OPEN = "9" + (char) 29;
    /** [MF] 9/129: the RELATIVE KEY of a WRITE is zero (RT129, emrunt of Server Express 2.0). */
    static final String RECORD_ZERO = "9" + (char) 129;

    /** [MF] Those which CLOSE WITH LOCK closed, and where, as `CLOSED_WITH_LOCK` of cobaltite-runtime. */
    private static final Map<CobolFile, Path> CLOSED_WITH_LOCK = new java.util.IdentityHashMap<>();

    /** The extended file status 9/009 of an OPEN which makes the file: its folder is not there (RT009, HRERRHRERR0B). */
    static final String NO_FOLDER = "9" + (char) 9;

    /** The extended file status 9/018 of a READ: a part record at the end of the file (RT018, emrunt of Server Express 2.0). */
    private static final String PART_RECORD = "9" + (char) 18;

    /** EXTERNAL files, by their names. */
    private static final java.util.Map<String, CobolFile> EXTERNALS = new java.util.HashMap<>();

    /** An EXTERNAL file, which all programs with one of this name share: the first one makes it. */
    @SuppressWarnings("unchecked")
    static <F extends CobolFile> F external(String name, java.util.function.Supplier<F> made) {
        return (F) EXTERNALS.computeIfAbsent(name, n -> made.get());
    }

    private final Kind kind;
    final String name;
    private String assigned;
    /** The name as written, cut at the first space or X'00' (Mapping.AsWritten, 3021-3-602-50, pp. 124 and 129). */
    private boolean asWritten;
    /** What {@link #nameNow} says, or null. */
    private java.util.function.Supplier<String> nameNow;
    /** Where the description of the input places the file at the last OPEN (Cobol.describedFile), or null. */
    private String described;
    /** The length of the longest record. */
    final int size;
    /** The length of the shortest record. */
    int smallest;
    private boolean hasStatus;
    /** What {@link #leavesErrors} says. */
    private boolean leavesErrors;
    /** See {@link #withRmStatuses}. */
    private boolean hasRmStatuses;
    /** What was done last, for the refusal at UFI061. */
    private String lastDone;
    /** See {@link #stopsDespiteStatus}. */
    private int rmFileErrors;
    /** What {@link #asGnuCobol} says. */
    boolean isGnuCobol;
    /** It was closed WITH LOCK. */
    private boolean isLocked;
    /** What {@link #noRewind} says. */
    private boolean isNoRewind;
    /** What {@link #reversed} says. */
    private boolean isNextReversed;
    /** [MF] Opened REVERSED: how many bytes of the file are before the record which was read last, at first all which it had at the OPEN; else -1. */
    private long reversedLeft = -1;
    private boolean hasOnlyText;
    /** What {@link #opensDirectories} says. */
    private boolean opensDirectories;
    /** Which options of IBM the environment variable with the name has, as ssigned_path of cobaltite-runtime: null if it has the path. */
    private Allocated allocated;
    /** What {@link #mappedByMicroFocus} says. */
    boolean microFocus;
    private boolean mappedExternally;
    /** Whether the name is the value of a data item. */
    private boolean fromItem;
    private Boolean onWindows;
    /** What {@link #withControlByte} says. */
    private boolean hasControlByte;
    /** What {@link #fits} says, or -1. */
    private int fitsFrom = -1;
    private int fitsTo;
    /** What {@link #optional} says. */
    private boolean isOptional;
    /** What {@link #optionalForUpdate} says. */
    private boolean isOptionalForUpdate;
    /** What {@link #notOptional} says. */
    private boolean isNotOptional;
    /** It is OPTIONAL, and was not there when it was opened. */
    private boolean wasMissing;
    /** It is open, but not there, as it is OPTIONAL: it has no records. */
    private boolean isMissing;
    /**
     * The same where it was opened I-O and was not created, as GnuCOBOL does it: no record can be replaced either.
     */
    private boolean isUncreated;

    private InputStream input;
    private OutputStream output;
    /**
     * That of a file on the disk, and how long it was after the last change which {@link #putThrough} put there; -1 if something before could not be
     * written.
     */
    private FileChannel outputChannel;
    private long lengthOnDisk;
    /** What {@link #writesThrough} says, and whether a SORT or MERGE writes it, whose CLOSE writes what GIVING has. */
    private boolean writesThrough;
    private boolean isWrittenBySort;
    /** To read and replace records. */
    private RandomAccessFile both;
    private String status = "00";
    private boolean isAtEnd;
    /** The length of the record which was read last, or -1. For lines, how many bytes were read for it. */
    private int lastRead = -1;
    /** For lines: how many bytes were read, and how many when the input was marked. */
    private long position;
    private long markedAt;
    /** The length of the record which was read last, whatever was done since. */
    int lengthRead;
    /** What {@link #withLength} says. */
    private long wantedLength;
    private boolean hasLength;

    /** The next record which is written or replaced has fewer characters than the shortest one of the file. */
    private boolean isTooShort;
    private boolean isInLine;
    /** It was opened as a file on disk, for {@link #writeWhole}. */
    private boolean isOnDisk;
    /** LINAGE: the values of the page which began last, given by {@link #paged}; null without LINAGE, and before the first OPEN. */
    private Page given;
    /** By how many lines the WRITE which {@link #turnsPage} was asked for advances. */
    private int advancing;
    /** The page on which it writes now, or null if none was started. */
    private Page page;
    /** LINAGE-COUNTER. 0 if there is no next page. */
    private long line;
    /** The margin above the first page is still to be written. */
    private boolean isAbove;
    /** What {@link #wholeLines} says. */
    private boolean hasWholeLines;
    /** The last WRITE reached the footing, or the end of the page. */
    private boolean isAtEndOfPage;
    /** What {@link #reportLines} says. */
    private boolean hasReportLines;
    /** Reports: nothing was printed since it was opened for OUTPUT. */
    private boolean isFresh;
    /** Reports: the printer is at the first line of a page. */
    private boolean isAtTop;
    /** What {@link #over} says, or null. */
    private String area;
    /** What {@link #keepsRecord} says: what is in the record area, or null. */
    private String lastArea;
    /** For {@link Kind#HEADED}: the length of the shortest record, for the header of a new file. */
    private int shortest;
    /** For {@link Kind#HEADED}: the headers before the records have 4 bytes, not 2. */
    private boolean isWide;
    /** What {@link #ofMicroFocus} says. */
    private boolean hasMicroFocusLines;
    /** For those: how lines end, see {@link #ofMicroFocus}. */
    private byte[] lineEnd;
    /** For those: where the line which was read last starts, and its length on disk without its end; or -1. */
    private long lineAt = -1;
    private int lineOnDisk;
    /** What {@link #decidedBy} says. */
    private String[][] points = {};
    /** What {@link #untoldOnOnePath} says. */
    private boolean isUntoldOnOnePath;
    /** What {@link #sharesFile} says, what {@link #locking} says for the next OPEN, or null, and how it was opened last. */
    private final java.util.Set<Shares> sharesFile = java.util.EnumSet.noneOf(Shares.class);
    private Shares nextLocking;
    private java.util.Set<Shares> shares = java.util.EnumSet.of(Shares.NONE);
    /** What {@link #locksRecords} says, what {@link #lockingRecords} says for the next OPEN, or null, and how it was opened last. */
    private final java.util.List<RecordLocks> locksRecords = new java.util.ArrayList<>();
    private Boolean nextIsManual;
    private java.util.List<RecordLocks> recordLocks = java.util.List.of();
    /** The next OPEN is one of USING or GIVING of SORT. */
    private boolean isNextForSort;
    private boolean isForSort;
    /** What {@link #reading} says for the READ which comes next, and the record which the last one found locked by another file. */
    ReadLock phrase = ReadLock.NONE;
    /** RETRYLOCK has the READ which comes next repeated until its record is free (HRCDRHCDIR5P). */
    boolean retries;
    String lockedRecord;
    /** What a sequential file has with the others on its path, and how many records others had replaced at its last READ. */
    private Together together = new Together();
    private long replacedBefore;
    /** What it has with other runs while these can have a sequential file open too, or null. */
    RunRecords.Member member;
    /** Whether the lock of another run could not be asked for at the last READ. */
    boolean isLockQueryFailed;
    /** What {@link RunRecords#changes} gave when no other run was there which can replace records, or -1: as long as it stays the buffer is not old. */
    private long quiet = -1;
    /** The READ found a record which another run has locked, and is tried again. */
    private boolean isWaiting;
    /** Where the record starts which was read last, if it can be locked, or -1. */
    private long recordAt = -1;
    /** That of {@link #input}, if it is a file on the disk. */
    private FileChannel inputChannel;
    /** Whether others can write it too while it is open and writes, see {@link #canWriteWithOthers}. */
    private boolean writesWithOthers;
    /** Where it was opened last if that was no device, and how. */
    private Path openedAt;
    OpenMode openedAs;
    /** The process which the name of the file started, while it is open, or null. */
    // In full, so that the class of a program PROCESS can have its name.
    private java.lang.Process process;
    /** The first character of that name, and the command after it, for messages. */
    private char pipeWay;
    private String pipeCommand;
    /** A record could not be written, as the process had ended. */
    private boolean isBroken;
    /** It is closed as the program left it open: nobody asks how its process ended. */
    private boolean isLeft;

    /** The `points` of the program whose OPEN started the command of the pipe. */
    private String[][] pipePoints;

    /**
     * `assigned` is the literal as the program has it. Spaces and x"00" at its end are not in the name of the file, as `trimmed_name` of
     * cobaltite-runtime has it. A name in an item comes to {@link #named} without them.
     */
    private CobolFile(Kind kind, String name, String assigned, int size) {
        this.kind = kind;
        this.name = name;
        this.assigned = Cobol.trimmedEnd(assigned);
        this.size = size;
        this.smallest = size;
    }

    /** For a class which reads and writes the records itself. */
    CobolFile(String name, String assigned, int size) {
        this(Kind.FIXED, name, assigned, size);
    }

    static CobolFile lines(String name, String assigned, int size) {
        return new CobolFile(Kind.LINES, name, assigned, size);
    }

    static CobolFile fixed(String name, String assigned, int size) {
        return new CobolFile(Kind.FIXED, name, assigned, size);
    }

    static CobolFile varying(String name, String assigned, int size) {
        return new CobolFile(Kind.VARYING, name, assigned, size);
    }

    static CobolFile counted(String name, String assigned, int size) {
        return new CobolFile(Kind.COUNTED, name, assigned, size);
    }

    /** Records of different lengths as Micro Focus has them: `shortest` is the length of the shortest one. */
    static CobolFile headed(String name, String assigned, int size, int shortest) {
        CobolFile file = new CobolFile(Kind.HEADED, name, assigned, size);
        file.shortest = shortest;
        return file;
    }

    /**
     * LINE SEQUENTIAL as Micro Focus has it with its default run-time switches: a NUL is written before each control
     * character, and taken away when read; tabs which are read become spaces up to the next column after a multiple of
     * 8; it can be opened I-O, and REWRITE replaces a line by one which is as long on disk. Lines end with x"0D0A" on
     * Windows and with x"0A" on UNIX (BKFHFHORGSS005): {@code windows} tells which platform the rules have. With null,
     * where they do not tell it, lines are neither read nor written, as {@code FileRules::windows} of
     * cobaltite-runtime has it.
     */
    CobolFile ofMicroFocus(Boolean windows) {
        hasMicroFocusLines = true;
        lineEnd = windows == null ? null : windows ? new byte[] {'\r', '\n'} : new byte[] {'\n'};
        return this;
    }

    static CobolFile print(String name, String assigned, int size) {
        return new CobolFile(Kind.PRINT, name, assigned, size);
    }

    static CobolFile lineAdvancing(String name, String assigned, int size) {
        return new CobolFile(Kind.ADVANCING, name, assigned, size);
    }

    /**
     * The name of the file which is opened next, if an item has it: a path, or an environment variable with one. It is read
     * in the encoding of the source already, by {@link Cobol#fileName}.
     */
    CobolFile named(String name) {
        assigned = asWritten ? cutAsWritten(name) : name;
        return this;
    }

    /** The name as written, cut at the first space or X'00' (3021-3-602-50, pp. 124 and 129). */
    CobolFile asWritten() {
        asWritten = true;
        assigned = cutAsWritten(assigned);
        return this;
    }

    private static String cutAsWritten(String name) {
        int space = name.indexOf(' '), nul = name.indexOf('\0');
        int at = space < 0 ? nul : nul < 0 ? space : Math.min(space, nul);
        return at < 0 ? name : name.substring(0, at);
    }

    /**
     * Where the name comes from which an item has when a statement fails: the message has that one, as {@code run} has it, also for a
     * file which was not opened, or whose item has changed since.
     */
    CobolFile nameNow(java.util.function.Supplier<String> name) {
        nameNow = name;
        return this;
    }

    /** NOADV of IBM: the first byte of each record is for the printer, and not written. */
    CobolFile withControlByte() {
        hasControlByte = true;
        return this;
    }

    /** VLR of IBM: READ takes records of these lengths without the status "04". */
    CobolFile fits(int from, int to) {
        fitsFrom = from;
        fitsTo = to;
        return this;
    }

    /** Whether {@link #fits} was given. */
    final boolean hasFits() {
        return fitsFrom >= 0;
    }

    /** Whether READ gives "04" for a record of this length: by {@link #fits}, or if it is longer than the area. */
    final boolean isWrongLength(int length) {
        return fitsFrom < 0 ? length > size : length < fitsFrom || length > fitsTo;
    }

    /**
     * As GnuCOBOL does it with LINAGE: each record is a whole line, without the spaces at its end, and without
     * ADVANCING it is written before the next line.
     */
    CobolFile wholeLines() {
        hasWholeLines = true;
        return this;
    }

    /**
     * As GnuCOBOL does it with reports: each line which is printed is a whole one, without the spaces at its end, and a
     * page is as many lines as it has.
     */
    CobolFile reportLines() {
        hasReportLines = true;
        return this;
    }

    /** LINAGE: a logical page, with the lines which can be written on it between its margins. */
    private record Page(long lines, boolean hasFooting, long footing, long top, long bottom) {
        boolean isValid() {
            return lines > 0 && (!hasFooting || footing >= 1 && footing <= lines);
        }
    }

    /**
     * LINAGE: whether the WRITE which comes next, and advances by so many lines, goes to the next page, as there are too few lines left.
     * Only then are the values of LINAGE used, and {@link #paged} gives them.
     */
    final boolean turnsPage(int lines) {
        if (lines < 0) {
            throw new IllegalArgumentException("the number of lines to advance is " + lines);
        }
        advancing = lines;
        return turnsPage() && lineAfter(page, lines) < 0;
    }

    /** The same for ADVANCING PAGE. Not if the file is not open for it, or there is no next page. */
    final boolean turnsPage() {
        return output != null && page != null && line > 0;
    }

    /** What {@link #turnsPage(int)} was given. */
    final int advancing() {
        return advancing;
    }

    /** The line which is so many lines on, or -1 if that is on the next page. */
    private long lineAfter(Page current, int lines) {
        return line + lines <= current.lines() ? line + lines : -1;
    }

    /** The values which LINAGE has now, for the OPEN which comes next, or a WRITE which {@link #turnsPage}. */
    final CobolFile paged(long lines, long top, long bottom) {
        return paged(lines, false, 0, top, bottom);
    }

    /** The same, WITH FOOTING. */
    final CobolFile paged(long lines, long footing, long top, long bottom) {
        return paged(lines, true, footing, top, bottom);
    }

    /** A page with a negative number, or one which is not an integer ({@link #lineNumber}), has no lines. */
    private CobolFile paged(long lines, boolean hasFooting, long footing, long top, long bottom) {
        boolean isNegative = lines < 0 || hasFooting && footing < 0 || top < 0 || bottom < 0;
        long n = isNegative ? 0 : lines;
        given = new Page(n, hasFooting, Math.max(footing, 0), Math.max(top, 0), Math.max(bottom, 0));
        return this;
    }

    /** A number for {@link #paged}: -1 if it is not an integer. */
    static long lineNumber(java.math.BigDecimal n) {
        try {
            return n.longValueExact();
        } catch (ArithmeticException e) {
            return n.signum() > 0 && n.stripTrailingZeros().scale() <= 0 ? Long.MAX_VALUE : -1;
        }
    }

    /** LINAGE-COUNTER. */
    final long linageCounter() {
        return line;
    }

    /** Whether the last WRITE, which had no error, reached the footing or the end of the page. */
    final boolean isAtEndOfPage() {
        return isAtEndOfPage;
    }

    /** For a program which looks at {@link #status}. */
    CobolFile withStatus() {
        hasStatus = true;
        return this;
    }

    /** [MF] FILETYPE"21": the statuses are those of RM/COBOL (BKCGCGRMSCS003), see {@link #rmStatus}. */
    CobolFile withRmStatuses() {
        hasRmStatuses = true;
        return this;
    }

    /**
     * RM-FILE-ERRORS of Micro Focus: with 1 a file status greater than 2 ends the program, even with FILE STATUS, and with
     * 2 an invalid key too, unless a declarative or INVALID KEY handles it.
     */
    CobolFile stopsDespiteStatus(int level) {
        rmFileErrors = level;
        return this;
    }

    /**
     * The statuses are those of GnuCOBOL: "39" for a length before a record which is not one, and "00" for a fixed
     * record which is not complete.
     */
    CobolFile asGnuCobol() {
        isGnuCobol = true;
        return this;
    }

    /**
     * For records of one length which the program has no field for: the file keeps the record area itself. If the last record is not
     * complete, it is followed by what was there before, for GnuCOBOL and by the standard of 1985.
     */
    CobolFile keepsRecord() {
        lastArea = "\000".repeat(size);
        return this;
    }

    /** What WRITE or REWRITE with FROM moves to the record, also if it fails then. */
    private void keep(String record) {
        if (lastArea != null) {
            lastArea = Cobol.pad(record, size);
        }
    }

    /** As GnuCOBOL does it, lines with control characters are not written, and have the status "09" when read. */
    CobolFile onlyText() {
        hasOnlyText = true;
        return this;
    }

    /** As GnuCOBOL does it, a directory can be opened for input, but not read. */
    CobolFile opensDirectories() {
        opensDirectories = true;
        return this;
    }

    /**
     * OPTIONAL: if it is not there, it has no records when it is opened for input, and it is made when it is opened for
     * something else. The status of OPEN is "05" then.
     */
    CobolFile optional() {
        isOptional = true;
        return this;
    }

    /** OPTIONAL only for I-O and EXTEND, as OPTIONAL-FILE of Micro Focus has it. */
    CobolFile optionalForUpdate() {
        isOptionalForUpdate = true;
        return this;
    }

    /** [MF] After {@link #optionalForUpdate}: NOT OPTIONAL, which has an effect for I-O only (HRLHLHPDF209). */
    CobolFile notOptional() {
        isNotOptional = true;
        return this;
    }

    /** Whether it is OPTIONAL for an OPEN in this mode, as `makes` of cobaltite-runtime. */
    final boolean isOptional(OpenMode opening) {
        return isOptional || isOptionalForUpdate && (opening == OpenMode.EXTEND || opening == OpenMode.BOTH && !isNotOptional);
    }

    /** The records have different lengths, but none is shorter than this. */
    CobolFile lengthsFrom(int smallest) {
        this.smallest = smallest;
        return this;
    }

    /**
     * What the policy of a program decides at the points of its files (docs/unspecified-behaviour.md): code, "accept" or
     * "refuse", and the text of the warning or the refusal. Each statement on an EXTERNAL file gives those of its program first.
     */
    CobolFile decidedBy(String[][] points) {
        this.points = points;
        return this;
    }

    /** What is decided at the point with this code. */
    final String[] point(String code) {
        for (String[] point : points) {
            if (point[0].equals(code)) {
                return point;
            }
        }
        throw new IllegalStateException(code + " is not among the points of this program, which is a defect of Cobaltite");
    }

    /**
     * Before an OPEN, as `refused_before` of cobaltite-runtime: refused, or noted, at UFI055 for a file which OPEN does not make,
     * in a folder which is not there.
     */
    final void decideOpen(Path path, OpenMode newMode) {
        if (!microFocus || newMode == OpenMode.OUTPUT) {
            return;
        }
        Path folder = path.getParent();
        if (!isOptional(newMode) && folder != null && Files.notExists(folder)) {
            decided(point("UFI055"), "not supported: OPEN " + shown(newMode) + " of the file " + name + ", whose folder is not there");
        }
    }

    /** It is of a version whose pages do not tell what two files of a run unit do which are open on one path: UFI024. */
    CobolFile untoldOnOnePath() {
        isUntoldOnOnePath = true;
        return this;
    }

    /**
     * How a file is shared other than by its mode alone, as `Shares` of cobaltite-runtime: AUTOLOCK or FILESHARE (HRCDRHCDIR1F,
     * HRCDRHCDIR36), LOCKING IS MANUAL or AUTOMATIC with MS (HRLHLHDMSO01U913), LOCK MODE IS MANUAL or AUTOMATIC, which RM sets too
     * (HRLHLHPDF209, HRCDRHCDIR5R), and SHARING (HRLHLHCPRO01U019), whose NO OTHER is also LOCK MODE IS EXCLUSIVE and OPEN WITH LOCK.
     */
    enum Shares { NONE, DIRECTIVE, RECORDS, LOCK_MODE, NO_OTHER, READ_ONLY, ALL_OTHER }

    /** By its description, of an EXTERNAL file by that of each program which was called. */
    CobolFile sharesFile(Shares how) {
        sharesFile.add(how);
        return this;
    }

    /** [MF] By WRITETHROUGH (HRCDRHCDIR7D) of a program which has the file: each change is on the disk before its statement has ended. */
    CobolFile writesThrough() {
        if (!writesThrough) {
            writesThrough = true;
            lengthOnDisk = -1;
            if (output != null && outputChannel != null) {
                try {
                    // What was written before belongs to other statements.
                    output.flush();
                    lengthOnDisk = outputChannel.size();
                } catch (IOException e) {
                    // CLOSE tells it.
                }
            }
        }
        return this;
    }

    /**
     * [MF] Whether OPEN, WRITE, REWRITE and DELETE put what they changed on the disk before they have ended, so that they have the status if it
     * cannot be: as `put_through` of cobaltite-runtime, by WRITETHROUGH or WRITETHRU=ON of the file handler (HRFLRHEXFH26).
     */
    final boolean putsThrough() {
        return microFocus && process == null && !isWrittenBySort && (writesThrough || Cobol.handlerWritesThrough);
    }

    /** After something was written to the file. */
    private void putThrough() throws IOException {
        if (!putsThrough()) {
            return;
        }
        if (output != null && outputChannel != null) {
            output.flush();
            force(outputChannel);
            lengthOnDisk = outputChannel.size();
        } else if (both != null) {
            force(both.getChannel());
        }
    }

    /** A device, as /dev/null, has nothing which could be forced to the disk. */
    private void force(FileChannel channel) throws IOException {
        if (Files.isRegularFile(openedAt)) {
            channel.force(false);
        }
    }

    /** Where the printer is, on the line and on the page. */
    private record Printer(boolean isInLine, Page page, long line, boolean isAbove, boolean isFresh, boolean isAtTop) {
    }

    /** Where it was before the WRITE which is executed now, see {@link #takeBack}. */
    private Printer printer;

    private void rememberPrinter() {
        printer = new Printer(isInLine, page, line, isAbove, isFresh, isAtTop);
    }

    /** After a WRITE which failed so: nothing of its record stays, neither in the buffer nor on the disk, and the printer is where it was. */
    private void takeBack() {
        if (putsThrough() && outputChannel != null && lengthOnDisk >= 0 && printer != null) {
            isInLine = printer.isInLine();
            page = printer.page();
            line = printer.line();
            isAbove = printer.isAbove();
            isFresh = printer.isFresh();
            isAtTop = printer.isAtTop();
        }
        // What others write too must not be cut.
        if (!putsThrough() || outputChannel == null || lengthOnDisk < 0 || writesWithOthers) {
            return;
        }
        output = new BufferedOutputStream(java.nio.channels.Channels.newOutputStream(outputChannel));
        try {
            outputChannel.truncate(lengthOnDisk);
        } catch (IOException e) {
            // A device cannot be cut.
        }
    }

    /** To write to a file on the disk. */
    private OutputStream toFile(Path path, StandardOpenOption... options) throws IOException {
        outputChannel = FileChannel.open(path, options);
        lengthOnDisk = -1;
        OutputStream file = java.nio.channels.Channels.newOutputStream(outputChannel);
        return writesWithOthers ? new Whole(file, member == null ? null : member.runs) : new BufferedOutputStream(file);
    }

    /** To read from a file on the disk, from where the channel is. */
    private InputStream fromFile(FileChannel channel) {
        InputStream file = java.nio.channels.Channels.newInputStream(channel);
        return new BufferedInputStream(member == null ? file : new Shared(file, member.runs));
    }

    /** A file which other runs can write while this one reads it, as `Handle::Shared` of cobaltite-runtime. */
    private static final class Shared extends InputStream {
        private final InputStream file;
        private final RunRecords runs;

        Shared(InputStream file, RunRecords runs) {
            this.file = file;
            this.runs = runs;
        }

        @Override
        public int read() throws IOException {
            byte[] one = new byte[1];
            return read(one, 0, 1) < 0 ? -1 : one[0] & 255;
        }

        @Override
        public int read(byte[] bytes, int from, int count) throws IOException {
            RunRecords.Turn turn = runs.turn(false);
            try {
                return file.read(bytes, from, count);
            } finally {
                turn.close();
            }
        }

        @Override
        public void close() throws IOException {
            file.close();
        }
    }

    /**
     * A file which others can extend too, as `Handle::Whole` of cobaltite-runtime: a record goes to the disk whole, by one call of the system, and other runs do
     * not read meanwhile.
     */
    private static final class Whole extends OutputStream {
        private final OutputStream file;
        private final RunRecords runs;
        private final java.io.ByteArrayOutputStream record = new java.io.ByteArrayOutputStream();

        Whole(OutputStream file, RunRecords runs) {
            this.file = file;
            this.runs = runs;
        }

        @Override
        public void write(int b) {
            record.write(b);
        }

        @Override
        public void write(byte[] bytes, int from, int count) {
            record.write(bytes, from, count);
        }

        @Override
        public void flush() throws IOException {
            byte[] all = record.toByteArray();
            // One which fails is told, and not written later.
            record.reset();
            if (all.length > 0) {
                RunRecords.Turn turn = runs == null ? null : runs.turn(true);
                try {
                    file.write(all);
                } finally {
                    if (turn != null) {
                        turn.close();
                    }
                }
            }
        }

        @Override
        public void close() throws IOException {
            try (file) {
                flush();
            }
        }
    }

    /** For the next OPEN: its own LOCKING, with MS (HRLHLHDMSO01U914), SHARING or WITH LOCK (HRLHLHPDFA07). */
    final CobolFile locking(Shares how) {
        nextLocking = how;
        return this;
    }

    /** The same for LOCKING IS MANUAL or AUTOMATIC, with MS (HRLHLHDMSO01U913). */
    final CobolFile lockingRecords(boolean isManual) {
        nextLocking = Shares.RECORDS;
        nextIsManual = isManual;
        return this;
    }

    /** What locks the records of a file, as `Locks` of cobaltite-runtime. */
    enum Locks { MANUAL, AUTOMATIC, UNKNOWN }

    /** The phrase for locks of a READ, as `ReadLock` of cobaltite-runtime (HRLHLHPDFB03). */
    enum ReadLock { NONE, NO_LOCK, LOCK, WAIT, IGNORE }

    /** How a file locks its records which is not line sequential, as `RecordLocks` of cobaltite-runtime, which tells the rules and their pages. */
    record RecordLocks(Locks by, boolean isMultiple, boolean onWrite, boolean detects) {

        /** Whether a READ with this phrase locks the record. */
        boolean byRead(boolean isInputOutput, ReadLock phrase) {
            return isInputOutput && switch (by) {
                case AUTOMATIC -> phrase != ReadLock.NO_LOCK;
                case MANUAL -> phrase == ReadLock.LOCK || phrase == ReadLock.WAIT;
                case UNKNOWN -> false;
            };
        }

        /** Whether it looks at the locks of others. */
        boolean looks(boolean isInputOutput, ReadLock phrase) {
            return phrase != ReadLock.IGNORE && (detects || phrase == ReadLock.WAIT || byRead(isInputOutput, phrase));
        }
    }

    /**
     * By its description, of an EXTERNAL file by that of each program which was called: for a file which is not line sequential and which another one can have
     * open with it. As `is_shared_as` of cobaltite-runtime, if
     * the file is open together with another one and it is not known any more which locks count, the run is refused.
     */
    CobolFile locksRecords(Locks by, boolean isMultiple, boolean onWrite, boolean detects) {
        RecordLocks own = new RecordLocks(by, isMultiple, onWrite, detects);
        if (locksRecords.contains(own)) {
            return this;
        }
        locksRecords.add(own);
        if (locksRecords.size() > 1 && isOpen() && !isNotThere() && openedAt != null) {
            recordLocks = java.util.List.copyOf(locksRecords);
            for (CobolFile other : OPEN) {
                // Records are locked only by one which is open I-O.
                boolean locks = openedAs == OpenMode.BOTH || other.openedAs == OpenMode.BOTH;
                if (other != this && other.openedAt != null && locks && !other.isNotThere() && isOnePath(openedAt, other.openedAt)) {
                    throw new IllegalStateException("not supported: the file " + name + " (" + openedAt + ") is open " + shown(openedAs) + ", and the file " + other.name
                            + " of the same run unit has it open " + shown(other.openedAs) + ": " + programsDiffer(name));
                }
            }
            if (member != null) {
                differsForRuns();
            }
        }
        return this;
    }

    /** The same for another run which has it open, as `has_locks` of cobaltite-runtime. */
    private void differsForRuns() {
        String place = "not supported: the file " + name + " (" + openedAt + ") is open " + shown(openedAs);
        boolean isApart;
        try {
            RunRecords.Turn turn = member.runs.turn(true);
            try {
                isApart = turn.runs.others(RunRecords.Area.OPEN) && (openedAs == OpenMode.BOTH || turn.runs.others(RunRecords.Area.LOCKS));
                if (!isApart) {
                    member.enter(RunRecords.Area.DIFFERS);
                }
            } finally {
                turn.close();
            }
        } catch (IOException e) {
            throw new IllegalStateException(place + ", and whether another run has it open cannot be found at " + member.runs.path() + ": " + e.getMessage());
        }
        if (isApart) {
            throw new IllegalStateException(place + ", and another run has it open: " + programsDiffer(name));
        }
    }

    private static boolean isOnePath(Path one, Path other) {
        try {
            return Files.isSameFile(one, other);
        } catch (IOException e) {
            return false;
        }
    }

    /** As `programs_differ` of cobaltite-runtime. */
    private static String programsDiffer(String name) {
        return "AUTOLOCK, FILESHARE, RM, MS, WRITELOCK, DETECTLOCK or the LOCKING or LOCK MODE clause is not the same in the programs which have"
                + " the EXTERNAL file " + name + ", and no page tells by which of them its records are locked (HRLHLHPDF409, HRLHLHPDF209)";
    }

    /** How the file which is open locks its records, or null. */
    final RecordLocks recordLocks() {
        return isOpen() && !recordLocks.isEmpty() ? recordLocks.get(0) : null;
    }

    /** Whether the point is accepted, which is noted then. */
    static boolean isAccepted(String[] point) {
        if (point[1].equals("refuse")) {
            return false;
        }
        noted(point[2]);
        return true;
    }

    /**
     * [MF] HOSTFD (HRCDRHCDIR8S): `place` is an item of the record area of `file`, which is there only while the file is
     * open, and the file is not open: UFI039. `point` is what is decided at it: code, "accept" or "refuse", and the text.
     * True, for conditions.
     */
    static boolean hostfd(CobolFile file, String fileName, String place, String[] point) {
        if (file.isOpen()) {
            return true;
        }
        String text = "not supported: " + place + " is used, but the file " + fileName + " is not open (HOSTFD, HRCDRHCDIR8S)";
        if (point[1].equals("refuse")) {
            throw new IllegalStateException(text + " (" + point[2] + ")");
        }
        Cobol.noted(point[2]);
        return true;
    }

    /** The end of the run where a READ, REWRITE or DELETE of a record is not done; `rest` comes after the name of the file. */
    final IllegalStateException refusedRecord(String statement, String rest) {
        return new IllegalStateException("not supported: " + statement + " of a record of the file " + name + rest);
    }

    /** As `check_number_of_locked` of cobaltite-runtime, UFI037: the RELATIVE KEY has another number than the record which another file, or another run, has locked. */
    final void decideNumberOfLocked(boolean isRun) {
        decided(point("UFI037"), "not supported: READ NEXT or PREVIOUS of the file " + name + ", whose next record "
                + (isRun ? "another run" : "another file of the run unit") + " has locked, as its RELATIVE KEY has another number");
    }

    /** The same where the uses of the item of the RELATIVE KEY in the program {@code owner} are followed: it is marked, so that its next use is refused. */
    final void markNumberOfLocked(Cobol.Area item, String owner) {
        Cobol.lockedKey(item, name, owner, point("UFI037"));
    }

    /**
     * [MF] For an OPEN of this file, which is relative or indexed, while `other` has the path open too: null if both would have their records
     * together, an empty text if the status is 39, and else why they would not.
     */
    String apartFrom(CobolFile other, Path path, OpenMode newMode) {
        throw new IllegalStateException("only a relative or indexed file has locks for its records");
    }

    /** The record of the last operation is locked by another file: neither the end of the file nor an invalid key. */
    final boolean isRecordLocked() {
        return status.equals(RECORD_LOCKED);
    }

    /** Why it is not known whether a record is locked, as `Doubt` of cobaltite-runtime: each is a point. */
    enum Doubt {
        /** READ WITH IGNORE LOCK of a file which locks at each READ. */
        IGNORED("UFI034"),
        /** The file locks one record, and an I/O after that failed. */
        FAILED("UFI035"),
        /** Another file of the run unit had UNLOCK for the same path. */
        UNLOCKED("UFI036");

        final String code;

        Doubt(String code) {
            this.code = code;
        }
    }

    /** A lock of a file on a record. One with doubts is there or not whatever becomes of another one: a file can have several of them on one record. */
    static final class Lock {
        final CobolFile owner;
        /** Empty if it is certain. */
        final java.util.List<Doubt> doubts = new java.util.ArrayList<>();

        Lock(CobolFile owner, Doubt doubt) {
            this.owner = owner;
            if (doubt != null) {
                doubts.add(doubt);
            }
        }

        boolean isAs(Lock other) {
            return owner == other.owner && doubts.equals(other.doubts);
        }
    }

    /** What the sequential files have together which are open on one path in this run, as `Together` of cobaltite-runtime. */
    private static final class Together {
        /** By where the record starts in the file, see {@link #place}. */
        final Map<String, java.util.List<Lock>> locks = new HashMap<>();
        /** How many records were replaced. Who reads can have the old ones in its buffer. */
        long replaced;
        /** What each of them has with other runs, if these can have it open too: more than one for hard links. */
        final java.util.List<RunRecords> runs = new java.util.ArrayList<>();
    }

    /** The locks on the records of the file, by what names a record: its first key or number, or where it starts. */
    Map<String, java.util.List<Lock>> locks() {
        return together.locks;
    }

    /** The READ which comes next has this phrase for locks. */
    CobolFile reading(ReadLock lock) {
        return reading(lock, false);
    }

    /** The same, and {@code isRepeated} if it waits by RETRYLOCK. */
    CobolFile reading(ReadLock lock, boolean isRepeated) {
        phrase = lock;
        retries = isRepeated;
        return this;
    }

    /** What the record area gets of a record which the last READ found locked (BKFHFHSHAFS010). */
    final String lockedRecord() {
        return lockedRecord;
    }

    /**
     * As `is_locked` of `Table` in cobaltite-runtime: whether another file has locked the record. A lock which is accepted as none is gone. Where it is
     * not known the statement is refused, and does nothing before.
     */
    final boolean isLockedByOther(String first, String statement) {
        java.util.List<Lock> all = recordLocks() == null ? null : locks().get(first);
        if (all == null) {
            return false;
        }
        if (all.stream().anyMatch(l -> l.owner != this && l.doubts.isEmpty())) {
            return true;
        }
        String[] refused = null;
        for (Lock l : java.util.List.copyOf(all)) {
            if (l.owner == this) {
                continue;
            }
            // One of them is enough for that it is free.
            String[] why = null;
            boolean isFree = false;
            for (Doubt doubt : l.doubts) {
                String[] point = point(doubt.code);
                if (isAccepted(point)) {
                    isFree = true;
                    break;
                }
                why = why == null ? point : why;
            }
            if (isFree) {
                all.remove(l);
            } else if (refused == null) {
                refused = why;
            }
        }
        if (all.isEmpty()) {
            locks().remove(first);
        }
        if (refused != null) {
            throw refusedRecord(statement, ", as it is not known whether another file of the run unit still has it locked (" + refused[2] + ")");
        }
        return false;
    }

    /** What the names have by which this run has the file open, each once, in the order of the bytes of their paths, as `all_runs` of cobaltite-runtime. */
    private java.util.List<RunRecords> allRuns() {
        java.util.List<RunRecords> all = new java.util.ArrayList<>(new LinkedHashSet<>(together.runs));
        all.sort((a, b) -> RunRecords.order(a.path(), b.path()));
        return all;
    }

    /**
     * The gates of all these names, to be taken before anything else is waited for, as `turns` there: always in the same order, so that no two runs which have the
     * same names open wait for each other.
     */
    private java.util.List<RunRecords.Turn> turns(boolean alone) throws IOException {
        java.util.List<RunRecords.Turn> all = new java.util.ArrayList<>();
        boolean isDone = false;
        try {
            for (RunRecords runs : allRuns()) {
                all.add(runs.turn(alone));
            }
            isDone = true;
        } finally {
            if (!isDone) {
                all.forEach(RunRecords.Turn::close);
            }
        }
        return all;
    }

    /** A sequential file: the locks of other runs on the record which starts there, as {@link RunRecords#locked} gives them. */
    private int setsOfRuns(long at) throws IOException {
        int all = 0;
        for (RunRecords runs : allRuns()) {
            RunRecords.Turn turn = runs.turn(false);
            try {
                all |= runs.locked(at);
            } finally {
                turn.close();
            }
        }
        return all;
    }

    /** As `is_locked` of `Held` in cobaltite-runtime, after the files of this run were looked at: whether another run has locked the record. */
    private boolean isLockedByRun(long at, String statement) throws IOException {
        if (recordLocks() == null) {
            return false;
        }
        // A lock of this run which is accepted as none is gone for the other runs too.
        publish(at);
        int all = setsOfRuns(at);
        if ((all & 1) != 0) {
            return true;
        }
        String[] refused = null;
        for (int set = 1; set < 8; set++) {
            if ((all >> set & 1) != 0) {
                String[] why = doubted(set);
                refused = refused == null ? why : refused;
            }
        }
        if (refused != null) {
            throw refusedRecord(statement, ", as it is not known whether another run still has it locked (" + refused[2] + ")");
        }
        return false;
    }

    /**
     * The same for a relative or indexed file, which another run counts under `number`: its number for a relative file, its place in the data
     * file and then of the entries for an indexed one (HRLHLHPDFB07, BKFHFHSHAFS012). Nothing of this run is published here.
     */
    boolean isLockedByRunNumber(long number, String statement) {
        if (recordLocks() == null || member == null) {
            return false;
        }
        int all;
        try {
            RunRecords.Turn turn = member.runs.turn(false);
            try {
                all = member.runs.locked(number);
            } finally {
                turn.close();
            }
        } catch (IOException e) {
            // Cannot be found: as one which may be locked, as Rust does.
            isLockQueryFailed = true;
            return true;
        }
        if ((all & 1) != 0) {
            return true;
        }
        String[] refused = null;
        for (int set = 1; set < 8; set++) {
            if ((all >> set & 1) != 0) {
                String[] why = doubted(set);
                refused = refused == null ? why : refused;
            }
        }
        if (refused != null) {
            throw refusedRecord(statement, ", as it is not known whether another run still has it locked (" + refused[2] + ")");
        }
        return false;
    }

    /** The sets of doubts of these locks as bits, the first set for a certain lock: what {@link RunRecords#publish} takes. */
    static int setsOf(List<Lock> all) {
        int sets = 0;
        for (Lock lock : all) {
            int set = 0;
            for (Doubt doubt : lock.doubts) {
                set |= 1 << doubt.ordinal();
            }
            sets |= 1 << set;
        }
        return sets;
    }

    /** As `doubted` there: null if one of these doubts is accepted, so that the lock is not there. */
    String[] doubted(int set) {
        String[] why = null;
        for (Doubt doubt : Doubt.values()) {
            if ((set >> doubt.ordinal() & 1) != 0) {
                String[] point = point(doubt.code);
                if (isAccepted(point)) {
                    return null;
                }
                why = why == null ? point : why;
            }
        }
        return why;
    }

    /** Tells the other runs which locks this one has now on the record of a sequential file which starts at {@code at}, or with -1 on all. */
    private void publish(long at) throws IOException {
        for (RunRecords runs : allRuns()) {
            Set<Long> records = new HashSet<>();
            if (at >= 0) {
                records.add(at);
            } else {
                records.addAll(runs.published());
                together.locks.keySet().forEach(place -> records.add(Long.valueOf(place)));
            }
            for (long record : records) {
                int sets = 0;
                for (Lock lock : together.locks.getOrDefault(place(record), java.util.List.of())) {
                    int set = 0;
                    for (Doubt doubt : lock.doubts) {
                        set |= 1 << doubt.ordinal();
                    }
                    sets |= 1 << set;
                }
                runs.publish(record, sets);
            }
        }
    }

    /** The same for all, where it does not matter if it cannot be told: then the other runs find the records locked, as before. */
    void publishFreed() {
        try {
            publish(-1);
        } catch (IOException e) {
            // They are free at the end of the run.
        }
    }

    /** As `lock` there: with a doubt only if this file has not locked it for certain, and no other file has. */
    private void lock(String first, Doubt doubt) {
        java.util.List<Lock> all = locks().computeIfAbsent(first, k -> new java.util.ArrayList<>());
        Lock own = new Lock(this, doubt);
        if (doubt == null) {
            all.removeIf(l -> l.owner == this);
        } else if (all.stream().anyMatch(l -> l.doubts.isEmpty() || l.isAs(own))) {
            return;
        }
        all.add(own);
    }

    final void free(String first) {
        java.util.List<Lock> all = locks().get(first);
        if (all != null && all.removeIf(l -> l.owner == this) && all.isEmpty()) {
            locks().remove(first);
        }
    }

    final void freeAll() {
        locks().values().removeIf(all -> {
            all.removeIf(l -> l.owner == this);
            return all.isEmpty();
        });
    }

    /** The locks of this file, or those of the others, may be free from now on. */
    void doubt(Doubt doubt, boolean isOwn) {
        for (java.util.List<Lock> all : locks().values()) {
            for (Lock l : all) {
                if ((l.owner == this) == isOwn && !l.doubts.contains(doubt)) {
                    l.doubts.add(doubt);
                }
            }
            // Two with the same doubts are one, so that a loop does not add up locks.
            java.util.List<Lock> seen = new java.util.ArrayList<>();
            for (Lock l : all) {
                if (seen.stream().noneMatch(l::isAs)) {
                    seen.add(l);
                }
            }
            all.retainAll(seen);
        }
    }

    /** After an I/O other than START: where it failed, no page tells whether the lock of a file which locks one record is still there. */
    final String ended(String result) {
        RecordLocks locks = recordLocks();
        if (locks != null && !locks.isMultiple() && !result.startsWith("0")) {
            doubt(Doubt.FAILED, true);
            publishFreed();
        }
        return result;
    }

    /** After a WRITE or REWRITE of the record: a file which locks one has none any more, and WRITELOCK locks it in one which locks several. */
    final void wrote(String first) {
        RecordLocks locks = recordLocks();
        if (locks != null && !locks.isMultiple()) {
            freeAll();
        } else if (locks != null && locks.onWrite() && openedAs == OpenMode.BOTH) {
            lock(first, null);
        }
    }

    /** Before a READ gives this record: whether it has the status 9/068 instead of its own. */
    boolean meetsLock(String first) {
        RecordLocks locks = recordLocks();
        if (locks == null || !locks.looks(openedAs == OpenMode.BOTH, phrase) || !isLockedByOther(first, "READ")) {
            return false;
        }
        if (phrase == ReadLock.WAIT) {
            throw refusedRecord("READ", " WITH WAIT: another file of the same run unit has locked it, which cannot free it while the READ waits, so it would wait for ever (HRLHLHPDFB03)");
        }
        if (retries) {
            throw refusedRecord("READ", ": another file of the same run unit has locked it, and with RETRYLOCK, which RM sets too, the READ is repeated until it is free, so for ever"
                    + " (HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068");
        }
        return true;
    }

    /** After a READ gave the record. */
    final void lockRead(String first) {
        RecordLocks locks = recordLocks();
        if (locks == null) {
            return;
        }
        if (!locks.isMultiple()) {
            freeAll();
        }
        if (locks.byRead(openedAs == OpenMode.BOTH, phrase)) {
            lock(first, phrase == ReadLock.IGNORE ? Doubt.IGNORED : null);
        }
    }

    /** Whether the locks are meant which another file of the run unit has on the same path is the point UFI036. */
    void freeRecords(boolean byUnlock) {
        if (recordLocks() != null) {
            freeAll();
            if (byUnlock) {
                doubt(Doubt.UNLOCKED, false);
            }
            publishFreed();
        }
    }

    /** A sequential file: what names the record which starts there. */
    private static String place(long at) {
        return Long.toString(at);
    }

    /**
     * Before a READ of a file which other runs can write, as `turn_to_read` of cobaltite-runtime: while this is there none of them does, or, where the record can
     * be locked, looks at it. Empty if that is not needed.
     */
    private java.util.List<RunRecords.Turn> turnToRead() throws IOException {
        return member == null || isAtEnd || input == null && both == null ? java.util.List.of() : turns(input == null);
    }

    /**
     * Before a READ, as `before_reading` of cobaltite-runtime: records which others have replaced are read anew, not from the buffer. Gives where the
     * record starts if it can be locked, or -1.
     */
    private long beforeReading() throws IOException {
        if (isAtEnd || process != null || !isOpen() || isNotThere()) {
            return -1;
        }
        boolean isOld = replacedBefore != together.replaced;
        replacedBefore = together.replaced;
        if (member != null && input != null) {
            long changes = member.runs.changes();
            if (changes != quiet) {
                isOld = true;
                quiet = member.runs.others(RunRecords.Area.REPLACES) ? -1 : changes;
            }
        }
        if (isOld && input != null) {
            goTo(position);
        }
        if (recordLocks() == null) {
            return -1;
        }
        // One who only reads locks nothing itself.
        boolean canBeLocked = !together.locks.isEmpty() || member != null && quiet < 0;
        return both != null ? both.getFilePointer() : canBeLocked ? position : -1;
    }

    /** Reads on from there. */
    private void goTo(long at) throws IOException {
        if (both != null && input == null) {
            both.seek(at);
        } else if (both != null) {
            readFrom(at);
        } else if (inputChannel != null) {
            inputChannel.position(at);
            input = fromFile(inputChannel);
            position = at;
        }
    }

    /**
     * After a READ of the record which starts at `at`, as `after_reading` of cobaltite-runtime: null if another file has locked it. Then the position
     * stays at it ("the file position indicator is left unchanged", lrpdfb of Server Express 2.0; HRLHLHPDFB03), and the area has it (BKFHFHSHAFS010).
     */
    private String afterReading(long at, String record) throws IOException {
        if (at < 0 || !status.startsWith("0")) {
            return record;
        }
        RecordLocks locks = recordLocks();
        boolean isInputOutput = openedAs == OpenMode.BOTH;
        boolean isLockedHere = meetsLock(place(at));
        if (isLockedHere || locks != null && locks.looks(isInputOutput, phrase) && isLockedByRun(at, "READ")) {
            lastRead = -1;
            goTo(at);
            status = RECORD_LOCKED;
            lockedRecord = record;
            // "until no lock is found" (HRFLRHEXFH1T): the other run can free it.
            isWaiting = !isLockedHere && (phrase == ReadLock.WAIT || retries);
            return null;
        }
        recordAt = at;
        if (locks == null || !isInputOutput) {
            return record;
        }
        lockRead(place(at));
        publish(locks.isMultiple() ? at : -1);
        return record;
    }

    /** COMMIT and ROLLBACK: no file of the run unit has a record locked any more (HRLHLHPDF808, HRLHLHPDFB06). */
    static void freeAllRecords() {
        OPEN.forEach(file -> file.freeRecords(false));
    }

    /** For the next OPEN: it is one of USING or GIVING of SORT, which cannot go together with locks for records. */
    final void forSort() {
        isNextForSort = true;
    }

    /** As `Sharing` of cobaltite-runtime. */
    private enum Sharing { NO_OTHER, READ_ONLY, ALL_OTHER }

    /** As `sharing` of cobaltite-runtime (BKFHFHSHAFS002, HRLHLHPDFA07). */
    private Sharing sharing(Shares how) {
        return openedAs == OpenMode.OUTPUT || openedAs == OpenMode.EXTEND && isKeyed() ? Sharing.NO_OTHER : written(how);
    }

    /** As `written` of cobaltite-runtime: the same without that rule for a file with SHARING. */
    private Sharing written(Shares how) {
        return switch (how) {
            case NO_OTHER -> Sharing.NO_OTHER;
            case READ_ONLY -> Sharing.READ_ONLY;
            case ALL_OTHER -> Sharing.ALL_OTHER;
            case NONE -> openedAs == OpenMode.INPUT ? Sharing.READ_ONLY : Sharing.NO_OTHER;
            case DIRECTIVE, RECORDS, LOCK_MODE -> openedAs == OpenMode.OUTPUT || openedAs == OpenMode.EXTEND && isKeyed() ? Sharing.NO_OTHER : Sharing.ALL_OTHER;
        };
    }

    private static boolean allows(Sharing sharing, OpenMode other) {
        return sharing == Sharing.ALL_OTHER || sharing == Sharing.READ_ONLY && other == OpenMode.INPUT;
    }

    /** As `is_normal` of cobaltite-runtime: Table 14-3 of OPEN (HRLHLHPDFA07), for an OPEN of this file while `other` is open. */
    private boolean isNormalWith(CobolFile other, Sharing own, Sharing theirs) {
        return openedAs != OpenMode.OUTPUT && allows(own, other.openedAs) && allows(theirs, openedAs);
    }

    /** As `Verdict` of cobaltite-runtime. */
    private enum Verdict { NORMAL, LOCKED, UNSETTLED }

    /** As `verdict` of cobaltite-runtime. */
    private Verdict verdict(CobolFile other, Shares own, Shares theirs) {
        boolean general = isNormalWith(other, sharing(own), other.sharing(theirs));
        boolean byTable = isNormalWith(other, written(own), other.written(theirs));
        return general != byTable ? Verdict.UNSETTLED : general ? Verdict.NORMAL : Verdict.LOCKED;
    }

    /** What the pages tell for each way in which the two can be shared. */
    private java.util.Set<Verdict> verdicts(CobolFile other) {
        java.util.Set<Verdict> all = java.util.EnumSet.noneOf(Verdict.class);
        shares.forEach(own -> other.shares.forEach(theirs -> all.add(verdict(other, own, theirs))));
        return all;
    }

    /** Whether it is of a version which looks at the files of its run unit. */
    final boolean looksAtOnePath() {
        return microFocus && !isUntoldOnOnePath;
    }

    /** Whether both are of versions which look at the files of their run unit. */
    private boolean isToldWith(CobolFile other) {
        return !isUntoldOnOnePath && !other.isUntoldOnOnePath;
    }

    /**
     * Before OPEN at this path, as `OnePath::is_locked` of cobaltite-runtime: whether another file of the run unit has it
     * open so that the status is 9/065. The run is refused where no page tells, or where it cannot be done here.
     */
    final boolean isLockedAt(Path path, OpenMode newMode) throws IOException {
        openedAt = path;
        openedAs = newMode;
        if (!microFocus || !Files.isRegularFile(path)) {
            return false;
        }
        java.util.List<CobolFile> others = new java.util.ArrayList<>();
        for (CobolFile other : OPEN) {
            // Two which only read are no question, but where one of them has the file for itself.
            boolean read = newMode == OpenMode.INPUT && other.openedAs == OpenMode.INPUT
                    && (!isToldWith(other) || verdicts(other).equals(java.util.EnumSet.of(Verdict.NORMAL)));
            if (other != this && other.openedAt != null && !read && !other.isNotThere() && Files.exists(other.openedAt) && Files.isSameFile(other.openedAt, path)) {
                others.add(other);
            }
        }
        // The programs of an EXTERNAL file can differ in how it is shared: 9/065 is certain if it is so by each.
        boolean isCertain = shares.stream().allMatch(own -> others.stream().anyMatch(other -> isToldWith(other)
                && other.shares.stream().allMatch(theirs -> verdict(other, own, theirs) == Verdict.LOCKED)));
        if (isCertain) {
            return true;
        }
        for (CobolFile other : others) {
            String place = "not supported: OPEN " + shown(newMode) + " of the file " + name + " (" + path + "), which the file " + other.name
                    + " of the same run unit has open " + shown(other.openedAs);
            if (isToldWith(other)) {
                java.util.Set<Verdict> all = verdicts(other);
                if (all.contains(Verdict.NORMAL) && all.size() > 1) {
                    throw new IllegalStateException(place + ": AUTOLOCK, FILESHARE, MS or the LOCKING, LOCK MODE or SHARING clause is not the same in the programs which have"
                            + " the EXTERNAL file " + (shares.size() > 1 ? name : other.name) + ", and no page tells which program counts; by one of them the"
                            + " status is 9/065, by another one both can have it open (HRCDRHCDIR1F, HRLHLHDMSO01U913; HRLHLHPDFA07)");
                }
                if (!all.contains(Verdict.NORMAL)) {
                    // Its only value is 9/065.
                    decided(point("UFI025"), place);
                    return true;
                }
                boolean haveLocks = !isForSort && !recordLocks.isEmpty() && !other.recordLocks.isEmpty();
                if (!isKeyed() && !other.isKeyed()) {
                    if (kind != other.kind || kind == Kind.FIXED && size != other.size) {
                        throw new IllegalStateException(place + ", and the two do not describe its records in the same way, in the ORGANIZATION, in whether their length varies, or in the length"
                                + " which all have: both can have it open (HRLHLHPDFA07), which is not done here then");
                    }
                    if (kind == Kind.LINES || openedAs != OpenMode.BOTH && other.openedAs != OpenMode.BOTH) {
                        // No record is locked then.
                        continue;
                    }
                    if (haveLocks) {
                        decideLocksWith(other, place);
                        continue;
                    }
                }
                if (haveLocks && isKeyed() && other.isKeyed()) {
                    String apart = apartFrom(other, path, newMode);
                    if (apart != null && apart.isEmpty()) {
                        // With 39 nothing is opened.
                        continue;
                    }
                    if (apart != null) {
                        throw new IllegalStateException(place + ", " + apart + ": both can have it open (HRLHLHPDFA07), with locks for each record, which are not done here");
                    }
                    decideLocksWith(other, place);
                    continue;
                }
                java.util.Set<Shares> both = java.util.EnumSet.copyOf(shares);
                both.addAll(other.shares);
                String why = both.contains(Shares.RECORDS)
                        ? "with MS a relative or indexed file has LOCKING IS AUTOMATIC or MANUAL unless it is EXCLUSIVE, so that both can have it open"
                                + " (HRLHLHDMSO01U913; HRLHLHPDFA07)"
                        : both.contains(Shares.LOCK_MODE) || both.contains(Shares.READ_ONLY) || both.contains(Shares.ALL_OTHER)
                        ? "with LOCK MODE IS MANUAL or AUTOMATIC, which RM sets too, or with SHARING both can have it open"
                                + " (HRLHLHPDF209, HRCDRHCDIR5R, HRLHLHCPRO01U019; HRLHLHPDFA07)"
                        : "with AUTOLOCK or FILESHARE both can have it open (HRCDRHCDIR1F, HRCDRHCDIR36; HRLHLHPDFA07)";
                throw new IllegalStateException(place + ": " + why + ", with locks for each record, which are not done here");
            }
            decided(point("UFI024"), place);
        }
        return false;
    }

    /** Where the pages do not tell what this file or the other one locks. */
    private void decideLocksWith(CobolFile other, String place) {
        if (recordLocks.size() > 1 || other.recordLocks.size() > 1) {
            throw new IllegalStateException(place + ": " + programsDiffer(recordLocks.size() > 1 ? name : other.name));
        }
        if (hasUnknownLocks() || other.hasUnknownLocks()) {
            // Its value is that it locks nothing.
            decided(point("UFI033"), place);
        }
    }

    /**
     * At an OPEN, after {@link #isLockedAt}, as `writes_with_others` of cobaltite-runtime: whether others can write a sequential file too while this OPEN has it, with
     * locks for its records where it needs them.
     */
    private boolean canWriteWithOthers() {
        boolean isPossible = openedAs == OpenMode.EXTEND && !isKeyed() || openedAs == OpenMode.BOTH && (kind == Kind.LINES || !recordLocks.isEmpty());
        return microFocus && isPossible && isForAll() && !(isKeyed() && openedAs == OpenMode.EXTEND);
    }

    /** Whether it is shared with all in each way in which it can be. */
    private boolean isForAll() {
        return shares.stream().allMatch(how -> sharing(how) == Sharing.ALL_OTHER);
    }

    /** Whether an OPEN writes and shares only with readers (SHARING WITH READ ONLY of I-O, or of EXTEND of a sequential file). */
    private boolean sharesForReadersOnly() {
        boolean isWritten = (openedAs == OpenMode.BOTH || openedAs == OpenMode.EXTEND) && !(isKeyed() && openedAs == OpenMode.EXTEND);
        return isWritten && shares.stream().allMatch(how -> written(how) == Sharing.READ_ONLY);
    }

    /**
     * Before the OPEN itself of a file which other runs can have open too, as `alone_to_make` of cobaltite-runtime: while this is there no other
     * run makes it. So nobody finds one without the header which it starts with, and no two write that. Null where that is not needed.
     */
    final RunLock aloneToMake(Path path) {
        if (!microFocus || isKeyed() && openedAs == OpenMode.INPUT) {
            return null;
        }
        boolean isEmpty = false;
        try {
            BasicFileAttributes is = Files.readAttributes(path, BasicFileAttributes.class);
            isEmpty = is.isRegularFile() && is.size() == 0;
            if (!isEmpty) {
                return null;
            }
        } catch (IOException e) {
            // It is not there.
        }
        try {
            boolean isMeant = openedAs == OpenMode.INPUT ? isEmpty : canWriteWithOthers();
            return isMeant ? RunLock.waitFor(RunLock.beside(path, ".cobaltite-gate"), 100) : null;
        } catch (IOException e) {
            return null;
        }
    }

    /** As `unsettled_locks` of cobaltite-runtime: only SHARING tells that others can have the file, and nothing what a READ locks. */
    private boolean hasUnknownLocks() {
        return openedAs == OpenMode.BOTH && recordLocks.stream().anyMatch(l -> l.by() == Locks.UNKNOWN);
    }

    /** As `locks` of `OnePath` in cobaltite-runtime: with the LOCKING of the OPEN itself, or null. */
    private java.util.List<RecordLocks> locksWith(Boolean isManual) {
        return isManual == null ? java.util.List.copyOf(locksRecords) : locksRecords.stream()
                .map(l -> new RecordLocks(isManual ? Locks.MANUAL : Locks.AUTOMATIC, isManual, l.onWrite(), l.detects())).distinct().toList();
    }

    /** At an OPEN, after {@link #isLockedAt}: `can_be_shared` of cobaltite-runtime. */
    private boolean canBeShared(boolean isSettled) {
        return shares.stream().anyMatch(how -> canBeShared(how, isSettled));
    }

    private boolean canBeShared(Shares how, boolean isSettled) {
        return java.util.stream.Stream.of(sharing(how), isSettled ? sharing(how) : written(how))
                .anyMatch(s -> s == Sharing.ALL_OTHER || s == Sharing.READ_ONLY && openedAs != OpenMode.INPUT);
    }

    /** At an OPEN, after {@link #isLockedAt}: the file and its path, for a message. */
    final String fileHere() {
        return "the file " + name + " (" + openedAt + ")";
    }

    final String fileName() {
        return name;
    }

    static String shown(OpenMode mode) {
        return mode == OpenMode.BOTH ? "I-O" : mode.name();
    }

    /** The FILE STATUS of what was done last. "00" is success, and "10" the end of the file. */
    String status() {
        return status;
    }

    /** [MF] The files which were told of a status which the page does not have. */
    private static final Set<String> TOLD_STATUSES = new java.util.HashSet<>();

    /** [MF] The status of RM/COBOL for one of Micro Focus, or null where no page has it: `of` of `rm_statuses` in cobaltite-runtime. */
    private static String rmStatusOf(String status) {
        return switch (status) {
            case FILE_LOCKED -> "93";
            case RECORD_LOCKED -> "99";
            // 9/139, "Record length or key inconsistent" (fhscod of Server Express 2.0).
            case "39", "44" -> "98";
            case DISK_FULL, BROKEN_INDEX, BROKEN_PIPE, NO_FOLDER, IS_FOLDER, PART_RECORD, DELETES_OPEN, RECORD_ZERO -> null;
            default -> status;
        };
    }

    /** [MF] What the FILE STATUS item gets with FILETYPE"21", as `told` of `rm_statuses` in cobaltite-runtime, with the same words. */
    final String rmStatus() {
        boolean isInPage = status.charAt(0) != '3' || List.of("35", "37", "38", "39").contains(status);
        if (!isInPage && TOLD_STATUSES.add(name)) {
            System.out.flush();
            System.err.println("warning: the file status " + status + " of " + name + " with FILETYPE\"21\" is not in the list of the statuses of RM/COBOL"
                    + " (BKCGCGRMSCS003); it is given as it is without the directive, as RM/COBOL itself has it (RM/COBOL User's Guide 12, Appendix A)");
        }
        String told = rmStatusOf(status);
        if (told != null) {
            return told;
        }
        decided(point("UFI061"), "not supported: " + lastDone + " " + name + " with FILE STATUS and FILETYPE\"21\", which failed with the status " + shownStatus()
                + ", for which no page has a status of RM/COBOL (BKCGCGRMSCS003)");
        // What RM/COBOL has for the error (User's Guide 12, pp. 423, 424, 436); 30 for a broken pipe and a folder is an inference.
        return switch (status) {
            case DISK_FULL -> isKeyed() ? "24" : "34";
            case BROKEN_INDEX, PART_RECORD -> "98";
            case NO_FOLDER -> "35";
            case DELETES_OPEN -> "41";
            case RECORD_ZERO -> "24";
            default -> "30";
        };
    }

    /** The status for a message, by the statuses of Micro Focus. */
    private String shownStatus() {
        boolean isExtended = List.of(BROKEN_PIPE, BROKEN_INDEX, FILE_LOCKED, RECORD_LOCKED, DISK_FULL, NO_FOLDER, IS_FOLDER, PART_RECORD, DELETES_OPEN, RECORD_ZERO).contains(status);
        return isExtended ? String.format("9/%03d", (int) status.charAt(1)) : status;
    }

    /**
     * [MF] Whether a WRITE with this status leaves the record area as it is, so that FDCLEAR does not clear it: an
     * invalid key, or beyond the boundaries of the file (HRLHLHPDFC0E).
     */
    boolean leavesRecordArea() {
        return status.startsWith("2") || status.equals("34");
    }

    /** Whether there was nothing more to read. */
    boolean isAtEnd() {
        return status.startsWith("1");
    }

    // -- open and close -----------------------------------------------------

    /** The modes of OPEN, for the declaratives. */
    enum OpenMode {
        INPUT,
        OUTPUT,
        EXTEND,
        BOTH
    }

    /**
     * A section of the DECLARATIVES, for some files or for those which are opened in a mode. It must not be needed again
     * before it has come to its end.
     */
    static final class Declarative {
        private final String name;
        /** Null if it is for the files themselves. */
        private final OpenMode mode;
        /** The program which has it. */
        private final Object owner;
        private final java.lang.Runnable body;
        /** The same for a contained program: with PERFORMs, and counts of TIMES, of its own. */
        private final java.lang.Runnable apart;
        private boolean isRunning;

        Declarative(String name, OpenMode mode, Object owner, java.lang.Runnable body) {
            this(name, mode, owner, body, body);
        }

        Declarative(String name, OpenMode mode, Object owner, java.lang.Runnable body, java.lang.Runnable apart) {
            this.name = name;
            this.mode = mode;
            this.owner = owner;
            this.body = body;
            this.apart = apart;
        }

        /** This one, for a file which a contained program uses. */
        Declarative apart() {
            return new Declarative(name, mode, owner, () -> perform(apart));
        }

        void perform() {
            perform(body);
        }

        private void perform(java.lang.Runnable body) {
            if (isRunning) {
                throw new IllegalStateException("the declarative " + name + " is needed again before it has come to its end");
            }
            isRunning = true;
            try {
                body.run();
            } finally {
                isRunning = false;
            }
        }
    }

    private static final Declarative[] NO_DECLARATIVES = new Declarative[0];

    /** What the file was opened as last, while it is open, or after that with {@link #keepsModes}. */
    private OpenMode mode;
    /** What {@link #keepsModes} says. */
    private boolean hasModes;
    /** What {@link #declaring} says. */
    private Declarative[] declaratives = NO_DECLARATIVES;
    /** What {@link #unexpected} says. */
    private boolean isUnexpected;
    /** The declarative which is needed after what was done last. */
    private Declarative declared;

    /** As Micro Focus has it: a file which was closed has the mode for declaratives in which it was opened last. */
    CobolFile keepsModes() {
        hasModes = true;
        return this;
    }

    /** For what is done next: the declaratives which the program has for the file, the first one for its mode is taken. */
    CobolFile declaring(Declarative... all) {
        declaratives = all;
        return this;
    }

    /** What {@link #declaringInSort} says. */
    /** See {@link #statusInSort(Cobol.Area)}. */
    private Cobol.Area statusInSort;
    private Declarative[] declarativesInSort = NO_DECLARATIVES;
    /** What {@link #endingSort} says. */
    private boolean endsSort;
    /** What SORT or MERGE did with it when that needed a declarative. */
    private String inSort;

    /** [MF] For all which the next SORT or MERGE does with it: the same as {@link #declaring}. */
    CobolFile declaringInSort(Declarative... all) {
        declarativesInSort = all;
        endsSort = false;
        return this;
    }

    /** The same, where the program ends after the declarative: the file is closed before it, if a READ or WRITE failed. */
    CobolFile endingSort(Declarative... all) {
        declarativesInSort = all;
        endsSort = true;
        return this;
    }

    /** SORT sets the FILE STATUS after each step: this item, which the first program can be called without. */
    CobolFile statusInSort(Cobol.Area item) {
        statusInSort = item;
        return this;
    }

    /** For what a SORT or MERGE does with it next. */
    final CobolFile inSort() {
        return declaring(declarativesInSort);
    }

    /** Whether what a SORT or MERGE did last with it needs a declarative, after which {@link #endsInSort} is asked. */
    final boolean needsDeclarative(String what) {
        inSort = declared == null ? null : what;
        if (inSort != null && endsSort && (what.equals("reading") || what.equals("writing"))) {
            leaveSort();
        }
        return inSort != null;
    }

    /**
     * [MF] Whether SORT or MERGE closes the file now, after the declarative. As `ends_file` of cobaltite-runtime: after a WRITE
     * beyond the boundaries of the file nothing more is written and it is closed (HRLHLHPDFC04, HRLHLHPDFA01), and a SORT goes on
     * after an OPEN or CLOSE which failed; what follows the others no page tells: {@code point}, UFI043.
     */
    final boolean endsInSort(boolean isMerge, String[] point) {
        String what = inSort;
        inSort = null;
        boolean isFull = what.equals("writing") && (status.equals("24") || status.equals("34") || status.equals(DISK_FULL));
        boolean isSettled = isFull || !isMerge && (what.equals("opening") || what.equals("closing"));
        if (!isSettled) {
            decided(point, "not supported: going on with SORT or MERGE after the USE procedure, as " + what + " " + name + " failed with the status " + shownStatus());
        }
        return what.equals("reading") || what.equals("writing");
    }

    /** What {@link #asksForSecondOpen} says. */
    private String[] secondOpen;
    /** The mode of an OPEN under way of a file which is open already, if {@link #secondOpen} is there. */
    private OpenMode openedAgainAs;

    /**
     * [MF] A declarative for a mode is for the files being opened in it too, also for those which are open already (X3.23-1985,
     * VII-51, general rule 5). Where there is one for each of the two modes no page tells which runs: {@code point}, UFI044.
     */
    CobolFile asksForSecondOpen(String... point) {
        secondOpen = point;
        return this;
    }

    /** The declarative of these which is needed now, or null. */
    private Declarative needed(Declarative[] all) {
        for (Declarative d : all) {
            if (d.mode == null || d.mode == mode) {
                return openedAgainAs == null || d.mode == null ? d : ofBoth(all, d, openedAgainAs);
            }
            if (openedAgainAs != null && d.mode == openedAgainAs) {
                return ofBoth(all, d, mode);
            }
        }
        return null;
    }

    /** {@code first}, unless its program has one for the mode {@code other} too: then the point decides. */
    private Declarative ofBoth(Declarative[] all, Declarative first, OpenMode other) {
        for (Declarative d : all) {
            if (d != first && d.owner == first.owner && d.mode == other) {
                decided(secondOpen, "not supported: OPEN " + shown(openedAgainAs) + " of the file " + name + ", which is open " + shown(mode)
                        + ", where there is a USE procedure for each of the two modes");
                return first.mode == mode ? first : d;
            }
        }
        return first;
    }

    /** For what is read next: the end of the file or an invalid key is an error, as the statement has no phrase for it. */
    CobolFile unexpected() {
        isUnexpected = true;
        return this;
    }

    /** Closes the file after an error in SORT. The status and the declarative of the error stay. */
    private void leaveSort() {
        String error = status;
        Declarative needed = declared;
        boolean had = hasStatus;
        hasStatus = true;
        close();
        hasStatus = had;
        status = error;
        declared = needed;
    }

    /** Performs the declarative which is needed after what was done last, if one is. Gives whether one was. */
    final boolean declare() {
        Declarative needed = declared;
        declared = null;
        if (needed == null) {
            return false;
        }
        needed.perform();
        return true;
    }

    final void openInput() {
        opening(OpenMode.INPUT, this::openingInput);
    }

    final void openOutput() {
        opening(OpenMode.OUTPUT, this::openingOutput);
    }

    final void openExtend() {
        opening(OpenMode.EXTEND, this::openingExtend);
    }

    final void openInputOutput() {
        opening(OpenMode.BOTH, this::openingInputOutput);
    }

    /** For the next OPEN: WITH NO REWIND, after which the status "07" tells that it is not a tape. */
    final CobolFile noRewind() {
        isNoRewind = true;
        return this;
    }

    /** [MF] For the next OPEN, which is INPUT: REVERSED, so that READ gives the last record first (HRLHLHPDFA07). */
    final CobolFile reversed() {
        isNextReversed = true;
        return this;
    }

    /** [MF] What no page tells of an OPEN, as `refused_open` of cobaltite-runtime: UFI064. */
    private void refuseOpen() {
        if (!microFocus || isOpen() || described == null && (assigned.isEmpty() || literalName().isEmpty())) {
            return;
        }
        try {
            refuseAfterLock(path(), "OPEN");
        } catch (IOException | InvalidPathException e) {
            // The OPEN itself gives the status.
        }
    }

    /** As `refused_after_lock` there. */
    private void refuseAfterLock(Path path, String statement) {
        for (Path locked : CLOSED_WITH_LOCK.values()) {
            if (locked.equals(path) || isOnePath(locked, path)) {
                decided(point("UFI064"), "not supported: " + statement + " of the file " + name + " (" + path + "), which another SELECT of the run unit closed WITH LOCK");
                return;
            }
        }
    }

    /** The program with the file has left the memory: a CLOSE WITH LOCK does not last longer. */
    final void forgetLock() {
        isLocked = false;
        CLOSED_WITH_LOCK.remove(this);
    }

    /** [MF] DELETE FILE (HRLHLHPDF80C), as `delete_file` of cobaltite-runtime. */
    final void deleteFile() {
        if (!isOpen()) {
            described = Cobol.describedFile(assigned);
        }
        if (described == null && (assigned.isEmpty() || literalName().isEmpty())) {
            throw new IllegalStateException("not supported: deleting " + name + ", as its name is only spaces, and it is not known what the compiler does then");
        }
        try {
            if (isOnDevice()) {
                throw new IllegalStateException("not supported: DELETE FILE of the file " + name + ", which is a device or a process and no file on disk");
            }
            done("deleting", isOpen() ? DELETES_OPEN : isLocked ? "38" : deleted());
        } catch (MappingStatus e) {
            done("deleting", e.status);
        }
    }

    private boolean isOnDevice() {
        if (described != null) {
            return false;
        }
        Mapped mapped = microFocusMappedPlace();
        return mapped.isPipe() || microFocusDevice(mapped.isList() ? listedPath(mapped) : mapped.paths().get(0), onWindows) != null;
    }

    private String deleted() {
        RunLock lock = null;
        try {
            Path path = path();
            refuseAfterLock(path, "DELETE FILE");
            if (Files.readAttributes(path, BasicFileAttributes.class).isDirectory()) {
                return IS_FOLDER;
            }
            // Before the lock is asked for, as closing its file would free the one which this run has.
            boolean isElsewhere = OPEN.stream().anyMatch(other -> other.openedAt != null && !other.isNotThere() && canBeOnePath(other.openedAt, path));
            if (!isElsewhere) {
                try {
                    lock = RunLock.waitFor(RunLock.beside(path, ".cobaltite-lock"), RunLock.TRIES);
                    isElsewhere = lock == null;
                } catch (IOException e) {
                    // No lock can be had there, and none is needed then.
                }
            }
            if (isElsewhere) {
                decided(point("UFI069"), "not supported: DELETE FILE of the file " + name + " (" + path + "), which another SELECT or another run has open");
            }
            // Of a symbolic link only the link goes, as for the system, and what is kept beside the file itself stays.
            Path beside = Files.isSymbolicLink(path) ? null : RunLock.beside(path, ".cobaltite-records");
            Files.delete(path);
            if (beside != null) {
                try {
                    Files.deleteIfExists(beside);
                } catch (IOException e) {
                    // The next one who opens the file finds that it is not for it.
                }
            }
            return "00";
        } catch (NoSuchFileException e) {
            return "35";
        } catch (AccessDeniedException e) {
            return "37";
        } catch (IOException | InvalidPathException e) {
            return "30";
        } finally {
            if (lock != null) {
                lock.free();
            }
        }
    }

    /** Whether both are one file, or that cannot be told. */
    private static boolean canBeOnePath(Path one, Path other) {
        try {
            return Files.isSameFile(one, other);
        } catch (NoSuchFileException e) {
            return false;
        } catch (IOException e) {
            return true;
        }
    }

    /** It keeps the mode in which it is open already. One which was closed WITH LOCK cannot be opened. */
    private void opening(OpenMode newMode, java.lang.Runnable open) {
        // As in cobaltite run, which finds where the file is before anything else of OPEN.
        described = Cobol.describedFile(assigned);
        // "Trap the error status of the write, then open the file again" (HRERRHRERR18).
        if (isBroken) {
            closing();
        }
        boolean noRewind = isNoRewind;
        isNoRewind = false;
        java.util.Set<Shares> locking = nextLocking != null ? java.util.EnumSet.of(nextLocking)
                : sharesFile.isEmpty() ? java.util.EnumSet.of(Shares.NONE) : java.util.EnumSet.copyOf(sharesFile);
        nextLocking = null;
        Boolean isManual = nextIsManual;
        nextIsManual = null;
        isForSort = isNextForSort;
        isNextForSort = false;
        if (!isOpen()) {
            shares = locking;
            recordLocks = locksWith(isManual);
            mode = newMode;
            // A device is at no path.
            openedAt = null;
            isOnDisk = false;
            reversedLeft = -1;
        }
        openedAgainAs = secondOpen != null && isOpen() && newMode != mode ? newMode : null;
        if (isLocked) {
            done("opening", "38");
        } else {
            Declarative[] all = declaratives;
            try {
                if (!openedOnDevice(newMode)) {
                    refuseOpen();
                    open.run();
                }
            } catch (MappingStatus e) {
                done("opening", e.status);
            }
            if (given != null && status.startsWith("0")) {
                declaratives = all;
                startPage();
            }
            if (noRewind && status.equals("00")) {
                done("opening", "07");
            }
        }
        openedAgainAs = null;
        isNextReversed = false;
        if (!isOpen() && !hasModes) {
            mode = null;
        }
    }

    /** A device of Micro Focus, as `Device` of cobaltite-runtime. */
    enum Device { INPUT, OUTPUT, ERROR, CONSOLE, NULL }

    /**
     * As `micro_focus_device` of cobaltite-runtime: the device which a file of this name, after the filename mapping, is
     * on; null for a file. JVM COBOL uses the file handler of Micro Focus by default (JVM COBOL でのファイル ハンドラーの
     * 使用, GUID-531C23B5), which has no devices LPT2 and after there (ファイル処理に関する制約事項： JVM COBOL,
     * BKDNDNMIGRS006); device_name_detection, TRUE by default, is a tuner of native COBOL (HRRTRHRTCF1S), so it is TRUE
     * here.
     */
    static Device microFocusDevice(String name, Boolean windows) {
        if (windows != null) {
            return windows ? deviceOnWindows(name) : deviceOnUnix(name);
        }
        Object onWindows = deviceOrRefusal(name, true);
        Object onUnix = deviceOrRefusal(name, false);
        if (!java.util.Objects.equals(onWindows, onUnix)) {
            throw new IllegalStateException("not supported: the file " + name + ", as its name means something else on Windows (Table 14-1"
                    + " of prdevc, Object COBOL 4.1; BKFHFHNAMES011) than on UNIX (15.2.1 of prdevc, Server Express 4.0 SP2), and the"
                    + " platform is not known: " + HOW_TO_SET);
        }
        return deviceOnWindows(name);
    }

    /** The device, or the text of the refusal. */
    private static Object deviceOrRefusal(String name, boolean windows) {
        try {
            return windows ? deviceOnWindows(name) : deviceOnUnix(name);
        } catch (IllegalStateException e) {
            return e.getMessage();
        }
    }

    /** As `DETECTED` and `is_detected` in `device_names.rs` of cobaltite-rules (HRRTRHRTCF1S). */
    private static boolean isDetected(String name) {
        String upper = name.toUpperCase(java.util.Locale.ROOT);
        return Set.of(":BB", ":CE", ":CI", ":CO", ":LP", "AUX", "CON", "ERR", "LPT", "LST", "NUL", "PRN", "PUN", "RDR", "STDERR", "STDIN", "STDOUT")
                .contains(upper) || upper.matches("(COM|LPT)[0-9]+");
    }

    private static Device deviceOnUnix(String name) {
        switch (name) {
            case ":CI:", "stdin" -> {
                return Device.INPUT;
            }
            case ":CO:", "stdout" -> {
                return Device.OUTPUT;
            }
            case ":CE:", "stderr" -> {
                return Device.ERROR;
            }
            case "LPT1", "LPT2" -> {
                return null;
            }
            default -> {
                if (isDetected(name.endsWith(":") ? name.substring(0, name.length() - 1) : name)) {
                    throw new IllegalStateException("not supported: the file " + name + ", a device by device_name_detection (HRRTRHRTCF1S),"
                            + " which names no platform, and by デバイス名の割り当て (BKFHFHNAMES011), while on UNIX the devices are only :CI:,"
                            + " stdin, :CO:, stdout, :CE: and stderr, in that case (15.2.1 of prdevc, Server Express 4.0 SP2), and LPT1 and"
                            + " LPT2 are files (15.2.3; BKCGCGRMCIS002F004): no page tells which counts on UNIX");
                }
                return null;
            }
        }
    }

    private static Device deviceOnWindows(String name) {
        String upper = name.toUpperCase(java.util.Locale.ROOT);
        String bare = upper;
        if (upper.endsWith(":") && Set.of("CON", "PRN", "LPT1", "LPT2", "LPT3", "COM1", "COM2", "ERR").contains(upper.substring(0, upper.length() - 1))) {
            bare = upper.substring(0, upper.length() - 1);
        }
        String refused = "not supported: the file " + name + ", ";
        String printer = refused + "a printer (Table 14-1 of prdevc, Object COBOL 4.1; HRRTRHRTCF1S; BKFHFHNAMES011), and no page tells"
                + " what is printed, nor how";
        switch (bare) {
            case ":CI:", ":CI", "RDR", "STDIN" -> {
                return Device.INPUT;
            }
            case ":CO:", ":CO", "STDOUT" -> {
                return Device.OUTPUT;
            }
            case ":CE:", "ERR", "STDERR" -> {
                return Device.ERROR;
            }
            case "CON" -> {
                return Device.CONSOLE;
            }
            case ":BB", "NUL" -> {
                return Device.NULL;
            }
            case ":LP", "LPT", "LST", "PRN" -> throw new IllegalStateException(printer);
            case "AUX" -> throw new IllegalStateException(refused + "a communications port (Table 14-2 of prdevc, Object COBOL 4.1;"
                    + " HRRTRHRTCF1S), and no page tells what it sends and receives");
            case "PUN" -> throw new IllegalStateException(refused + "the standard auxiliary stream (Table 14-1 of prdevc, Object COBOL"
                    + " 4.1; HRRTRHRTCF1S), and no page tells what that is");
            default -> {
                if (bare.matches("LPT[0-9]+")) {
                    throw new IllegalStateException(printer);
                }
                if (bare.matches("COM[0-9]+")) {
                    throw new IllegalStateException(refused + "a communications port (BKFHFHNAMES011; HRRTRHRTCF1S), and no page tells"
                            + " what it sends and receives");
                }
                if (upper.endsWith(":") && isDetected(bare.replaceAll(":+$", ""))) {
                    throw new IllegalStateException(refused + "a device name with a colon after it, which only CON, PRN, LPT1 to LPT3, COM1"
                            + " and COM2 (BKFHFHNAMES011) and ERR (Table 14-1 of prdevc, Object COBOL 4.1) may have: no page tells what"
                            + " it is");
                }
                return null;
            }
        }
    }

    /** Whether it is a relative or indexed file. */
    boolean isKeyed() {
        return false;
    }

    /** As `device_refused` of cobaltite-runtime. */
    private String deviceRefused(Device device, OpenMode newMode) {
        String why;
        if (isKeyed()) {
            why = "a relative or indexed file on a device: only sequential and line sequential files can be on the standard streams"
                    + " (16.2.2 of prdevc, Object COBOL 4.1)";
        } else if (kind == Kind.HEADED || kind == Kind.VARYING || kind == Kind.COUNTED) {
            why = "a file with records of varying length on a device: no page tells whether the headers of the file and of its records"
                    + " are read from and written to it (16.2.2 of prdevc, Object COBOL 4.1)";
        } else if (newMode == OpenMode.BOTH) {
            why = "OPEN I-O of a device: a device is read or written (Table 14-1 of prdevc, Object COBOL 4.1), and no page tells what"
                    + " REWRITE does on one";
        } else if (device == Device.INPUT && newMode != OpenMode.INPUT) {
            why = "writing the standard input (Table 14-1 of prdevc, Object COBOL 4.1), which no page tells";
        } else if ((device == Device.OUTPUT || device == Device.ERROR) && newMode == OpenMode.INPUT) {
            why = "reading the standard output or error (Table 14-1 of prdevc, Object COBOL 4.1), which no page tells";
        } else if (device == Device.NULL && newMode == OpenMode.INPUT) {
            why = "reading NUL or :BB, whose output is discarded (Table 14-1 of prdevc, Object COBOL 4.1): no page tells what is read";
        } else {
            return null;
        }
        return "not supported: the file " + name + ", " + why;
    }

    /**
     * OPEN on a device of Micro Focus, if the file is assigned to one; gives whether it is. The standard input is read a
     * record at a time, as ACCEPT reads it too; what is written goes where DISPLAY writes, or DISPLAY UPON SYSERR.
     */
    private boolean openedOnDevice(OpenMode newMode) {
        if (!microFocus || isOpen() || assigned.isEmpty() || described != null) {
            return false;
        }
        Mapped mapped = microFocusMappedPlace();
        if (mapped.isPipe()) {
            openPipe(mapped.paths().get(0), newMode);
            return true;
        }
        Device device = microFocusDevice(mapped.isList() ? listedPath(mapped) : mapped.paths().get(0), onWindows);
        if (device == null) {
            return false;
        }
        String refused = deviceRefused(device, newMode);
        if (refused != null) {
            throw new IllegalStateException(refused);
        }
        refuseReversedDevice();
        if (device == Device.CONSOLE) {
            device = newMode == OpenMode.INPUT ? Device.INPUT : Device.OUTPUT;
        }
        boolean lines = kind == Kind.LINES || kind == Kind.PRINT || kind == Kind.ADVANCING;
        switch (device) {
            case INPUT -> input = new BufferedInputStream(new StandardInput(lines, size));
            case NULL -> output = OutputStream.nullOutputStream();
            default -> output = new Standard(device == Device.ERROR ? System.err : System.out);
        }
        isAtEnd = false;
        lastRead = -1;
        position = 0;
        isInLine = false;
        isFresh = newMode != OpenMode.EXTEND;
        isAtTop = true;
        OPEN.add(this);
        try {
            if (output != null) {
                startLine();
            }
            done("opening", "00");
        } catch (IOException e) {
            done("opening", "30");
        }
        return true;
    }

    private void refuseReversedDevice() {
        if (isNextReversed) {
            throw new IllegalStateException("not supported: OPEN INPUT REVERSED of the file " + name + ", which is a device or a process and no file on disk (HRLHLHPDFA07)");
        }
    }

    private static boolean startsProcess(String name) {
        return name.startsWith("<") || name.startsWith(">") || name.startsWith("|");
    }

    /**
     * OPEN of a file of Micro Focus whose name, or what an environment variable maps it to, is `value`, which starts a
     * process: as `pipe_of`, `device_refused` and `pipes` of cobaltite-runtime.
     */
    private void openPipe(String value, OpenMode newMode) {
        String place = "not supported: the file " + name + ", ";
        String starts = "not supported: the file " + literalName() + ", whose name starts a process, " + value + " (BKFHFHNAMES012), ";
        if (mappingVersion == MappingVersion.Older) {
            throw new IllegalStateException(starts + "in a level before 10, whose File Handling is not here");
        } else if (onWindows == null) {
            throw new IllegalStateException(starts + "a command of UNIX or of Windows, and the platform is not known: " + HOW_TO_SET);
        } else if (onWindows) {
            throw new IllegalStateException(starts + "a command of Windows, which is not run here");
        }
        String command = value.substring(1);
        if (command.isBlank()) {
            throw new IllegalStateException(starts + "without a command after its first character");
        }
        if (isKeyed() || kind == Kind.HEADED || kind == Kind.VARYING || kind == Kind.COUNTED) {
            throw new IllegalStateException(place + "whose name starts a process: its organization has to be LINE SEQUENTIAL or RECORD SEQUENTIAL"
                    + " (BKFHFHNAMES012), with records of one length (2.3.6.1 of fhname, Object COBOL 4.1), as no page tells of the headers of"
                    + " others");
        }
        pipeWay = value.charAt(0);
        pipeCommand = command.strip();
        pipePoints = points;
        String needed = pipeWay == '<' ? "INPUT (BKFHFHNAMES014)" : pipeWay == '>' ? "OUTPUT (BKFHFHNAMES013)" : "I-O (BKFHFHNAMES015)";
        boolean isPossible = switch (newMode) {
            case INPUT -> pipeWay == '<';
            // OPEN EXTEND is OPEN OUTPUT (2.3.6.1 of fhname, Object COBOL 4.1).
            case OUTPUT, EXTEND -> pipeWay == '>';
            case BOTH -> pipeWay == '|';
        };
        if (!isPossible) {
            decidePipe("UFI019", "not supported: OPEN " + (newMode == OpenMode.BOTH ? "I-O" : newMode.name()) + " of the file " + name + ", whose name starts"
                    + " the command " + pipeCommand + ", for which it has to be opened " + needed);
        }
        refuseReversedDevice();
        if (pipeWay == '|' && kind != Kind.LINES && kind != Kind.FIXED) {
            done("opening", "37");
            return;
        }
        int longestWait = pipeWay == '|' ? seconds("COBALTITE_PIPE_WAIT", 0, place) : 0;
        int warnsAfter = pipeWay == '|' ? seconds("COBALTITE_PIPE_WARNING", 30, place) : 0;
        String shell = java.io.File.separatorChar == '/' ? "/bin/sh" : "sh";
        java.lang.ProcessBuilder builder = new java.lang.ProcessBuilder(shell, "-c", command).redirectError(java.lang.ProcessBuilder.Redirect.INHERIT);
        if (pipeWay == '>') {
            builder.redirectOutput(java.lang.ProcessBuilder.Redirect.INHERIT);
        } else if (pipeWay == '<') {
            builder.redirectInput(java.lang.ProcessBuilder.Redirect.INHERIT);
        }
        // Those which the program has set, in its bytes.
        Cobol.Environment.forEach((variable, own) -> builder.environment().put(variable, own.chars().allMatch(c -> c < 0x80) ? own : programValue(variable, own)));
        if (Cobol.folder != null) {
            builder.directory(Cobol.folder.toFile());
        }
        flushDisplayed();
        try {
            process = builder.start();
        } catch (IOException e) {
            throw new IllegalStateException(place + "as " + shell + ", which has to start its command " + pipeCommand + ", cannot be started: " + e.getMessage());
        }
        if (pipeWay != '|') {
            input = pipeWay == '>' ? null : new BufferedInputStream(process.getInputStream());
            output = pipeWay == '<' ? null : new BufferedOutputStream(process.getOutputStream());
        } else {
            ReadAhead ahead = new ReadAhead(process.getInputStream(), longestWait, warnsAfter);
            input = new BufferedInputStream(ahead);
            output = new BufferedOutputStream(ahead.whileWriting(process.getOutputStream()));
        }
        isAtEnd = false;
        lastRead = -1;
        position = 0;
        isInLine = false;
        isFresh = true;
        isAtTop = true;
        OPEN.add(this);
        String result = "00";
        try {
            if (output != null) {
                // It stays in the buffer until the first record.
                startLine();
            }
        } catch (IOException e) {
            result = "30";
        }
        done("opening", result);
    }

    /**
     * The seconds of a variable, or `otherwise` if it is not set: COBALTITE_PIPE_WAIT, the longest time which a READ of a two-way
     * pipe waits for its command, which has no end without it; COBALTITE_PIPE_WARNING, for the tests, when it warns.
     */
    private static int seconds(String variable, int otherwise, String place) {
        String value = System.getenv(variable);
        if (value == null) {
            return otherwise;
        }
        int seconds = value.matches("[0-9]{1,9}") ? Integer.parseInt(value) : 0;
        if (seconds == 0) {
            throw new IllegalStateException(place + "as " + variable + " is " + value + ", which is no number of seconds from 1 on");
        }
        return seconds;
    }

    /**
     * What the process of a two-way pipe has written and the program has not read yet (`Reader` of cobaltite-runtime, pipes.rs). A
     * thread takes it, so that a process which writes as it reads does not wait for the program while that waits for it in a WRITE.
     */
    private final class ReadAhead extends InputStream {
        /** While the program is in no WRITE, no more is taken ahead than this, so that a process which writes without an end waits. */
        private static final int MOST = 1 << 20;
        private final java.util.ArrayDeque<byte[]> chunks = new java.util.ArrayDeque<>();
        /** In seconds; 0 for none. */
        private final int longestWait;
        private int warnsAfter;
        /** How many bytes the chunks have, and how many of the first were read. */
        private long size;
        private int read;
        private boolean hasEnded;
        private IOException failure;
        private boolean isWriting;
        private boolean isClosed;
        /** The process gets no more records. */
        private boolean isInputEnded;

        ReadAhead(InputStream from, int longestWait, int warnsAfter) {
            this.longestWait = longestWait;
            this.warnsAfter = warnsAfter;
            Thread thread = new Thread(() -> take(from), "pipe");
            thread.setDaemon(true);
            thread.start();
        }

        /** Until the end of the output, or the first of it after CLOSE; the pipe is closed then. */
        private void take(InputStream from) {
            IOException failed = null;
            try (from) {
                byte[] bytes = new byte[1 << 16];
                while (isWanted()) {
                    int count = from.read(bytes);
                    if (count < 0) {
                        break;
                    }
                    add(java.util.Arrays.copyOf(bytes, count));
                }
            } catch (IOException e) {
                failed = e;
            }
            ended(failed);
        }

        /** Waits until there is room; false after CLOSE. */
        private synchronized boolean isWanted() {
            while (size >= MOST && !isWriting && !isClosed) {
                try {
                    wait();
                } catch (java.lang.InterruptedException e) {
                    return false;
                }
            }
            return !isClosed;
        }

        private synchronized void add(byte[] bytes) {
            if (bytes.length > 0) {
                chunks.add(bytes);
                size += bytes.length;
                notifyAll();
            }
        }

        private synchronized void ended(IOException failed) {
            hasEnded = true;
            failure = failed;
            notifyAll();
        }

        private synchronized void writing(boolean is) {
            isWriting = is;
            notifyAll();
        }

        private synchronized void endInput() {
            isInputEnded = true;
        }

        /** The input of the process, during whose writes all of its output is taken. */
        OutputStream whileWriting(OutputStream to) {
            return new OutputStream() {
                @Override
                public void write(int b) throws IOException {
                    write(new byte[] {(byte) b}, 0, 1);
                }

                @Override
                public void write(byte[] bytes, int from, int count) throws IOException {
                    writing(true);
                    try {
                        to.write(bytes, from, count);
                        to.flush();
                    } finally {
                        writing(false);
                    }
                }

                @Override
                public void close() throws IOException {
                    endInput();
                    to.close();
                }
            };
        }

        @Override
        public int read() throws IOException {
            byte[] one = new byte[1];
            return read(one, 0, 1) < 0 ? -1 : one[0] & 0xFF;
        }

        @Override
        public synchronized int read(byte[] to, int from, int count) throws IOException {
            if (count == 0) {
                return 0;
            }
            long start = System.nanoTime();
            while (chunks.isEmpty() && !hasEnded) {
                try {
                    wait(waitsOn((System.nanoTime() - start) / 1_000_000));
                } catch (java.lang.InterruptedException e) {
                    Thread.currentThread().interrupt();
                    throw new java.io.InterruptedIOException();
                }
            }
            if (chunks.isEmpty()) {
                if (failure != null) {
                    throw failure;
                }
                return -1;
            }
            byte[] first = chunks.peek();
            int taken = Math.min(count, first.length - read);
            System.arraycopy(first, read, to, from, taken);
            read += taken;
            size -= taken;
            if (read == first.length) {
                chunks.remove();
                read = 0;
            }
            notifyAll();
            return taken;
        }

        /**
         * Before a READ waits on, after so many milliseconds: how many more until it has something to tell, 0 for no end, as
         * `wait_on` of cobaltite-runtime: it warns once, and only the time which the user sets ends it.
         */
        private long waitsOn(long waited) {
            if (longestWait > 0 && waited >= longestWait * 1000L) {
                throw new IllegalStateException("reading " + name + ": " + silent(longestWait) + ", the longest time which COBALTITE_PIPE_WAIT allows");
            }
            // One which has all its input waits for no end of it.
            boolean warns = warnsAfter > 0 && !isInputEnded;
            if (warns && waited >= warnsAfter * 1000L) {
                System.err.println("warning: " + silent(warnsAfter) + "; it may wait for the end of its input, which the marker X\"1A\" gives"
                        + " (BKFHFHNAMES015; on UNIX with UFI021=unguaranteed)");
                System.err.flush();
                warnsAfter = 0;
                warns = false;
            }
            long next = longestWait > 0 ? longestWait * 1000L : Long.MAX_VALUE;
            next = warns ? Math.min(next, warnsAfter * 1000L) : next;
            return next == Long.MAX_VALUE ? 0 : next - waited;
        }

        private String silent(int seconds) {
            return "the command " + pipeCommand + " of the file " + name + " has written nothing for " + seconds + " seconds";
        }

        /** The thread closes the pipe, by which the process ends which writes more. */
        @Override
        public synchronized void close() {
            isClosed = true;
            notifyAll();
        }
    }

    /** What is decided at a point of these files: the warning is noted, or the run ends at `place` with the refusal. */
    private void decidePipe(String code, String place) {
        decided(point(code), place);
    }

    /** The same at UFI028, or UFI030 in GnuCOBOL, for a REWRITE or DELETE of a record which another file deleted after it was read. */
    final void decideDeleted(String statement) {
        decided(point(isGnuCobol ? "UFI030" : "UFI028"), "not supported: " + statement + " of the record of the file " + name + " which was read last, as another file deleted it meanwhile");
    }

    /**
     * The same at UFI056, for a WRITE or REWRITE of a record whose length is not valid, while the file has no record for it or is not open for it: no
     * manual tells which of the two states counts. In GnuCOBOL it is measured.
     */
    final void decideState(String statement, String status) {
        if (!isGnuCobol && !status.equals("44")) {
            String state = status.equals("43") ? "for which no record was read" : "which is not open for it";
            decided(point("UFI056"), "not supported: " + statement + " of a record whose length is not valid for the file " + name + ", " + state);
        }
    }

    /** [MF] The same at UFI038, for a READ NEXT after READ PREVIOUS found no record before the first one. */
    final void decideFirst() {
        decided(point("UFI038"), "not supported: READ NEXT of the file " + name + " after READ PREVIOUS found no record before the first one");
    }

    /** The same for the point itself: its code, whether it is accepted, and the text. */
    static void decided(String[] point, String place) {
        if (point[1].equals("refuse")) {
            throw new IllegalStateException(place + " (" + point[2] + ")");
        }
        noted(point[2]);
    }

    /** The points which the run reached and accepted, by their texts, each with how often. */
    private static final java.util.Map<String, long[]> REACHED = new java.util.LinkedHashMap<>();

    /** The warnings are told at the end of the run, as `cobaltite run` does. */
    private static synchronized void noted(String text) {
        if (REACHED.isEmpty()) {
            Runtime.getRuntime().addShutdownHook(new Thread(CobolFile::tellReached));
        }
        REACHED.computeIfAbsent(text, k -> new long[1])[0]++;
    }

    private static synchronized void tellReached() {
        System.out.flush();
        REACHED.forEach((text, times) -> System.err.println("warning: " + text + " (reached " + times[0] + " times)"));
        System.err.flush();
    }

    /** What was displayed goes to the standard streams, which the process has too, before it gets something to do. */
    private static void flushDisplayed() {
        System.out.flush();
        System.err.flush();
    }

    /** After something was written: a pipe has it at once, a file which others extend too, and the disk by WRITETHROUGH. */
    private void toPipe() throws IOException {
        if (process != null || writesWithOthers) {
            output.flush();
        }
        putThrough();
    }

    /**
     * As `status` of cobaltite-runtime: if the disk is full, 9/007 for Micro Focus and 34 for the others, else 30. Java has no exception for it, only
     * the text of the system. That is in the language of the user, so it is also asked whether there is room for the bytes which are `missing` at
     * this path.
     */
    final String statusOf(IOException e, Path at, long missing) {
        String full = microFocus ? DISK_FULL : "34";
        String text = String.valueOf(e.getMessage());
        if (text.contains("No space left on device") || text.contains("not enough space on the disk")) {
            return full;
        }
        // One of these tells of the name or of who may use it.
        if (at == null || e instanceof FileSystemException) {
            return "30";
        }
        try {
            return Files.getFileStore(at).getUsableSpace() < missing ? full : "30";
        } catch (IOException unknown) {
            return "30";
        }
    }

    /** The status of a write which failed. */
    private String notWritten(IOException e) {
        if (process == null) {
            takeBack();
            return statusOf(e, openedAt, 1);
        }
        isBroken = true;
        return BROKEN_PIPE;
    }

    /** CLOSE of a file on a pipe: ends the input of the process, takes no more of its output and waits for its end. */
    private String closingPipe() {
        flushDisplayed();
        boolean endedEarly = input != null && !isAtEnd;
        boolean broken = isBroken;
        if (output != null) {
            try {
                if (!broken && isInLine) {
                    output.write('\n');
                }
                output.close();
            } catch (IOException e) {
                // Only the end of a line was left, which a process that has ended does not need.
            }
        }
        if (input != null) {
            try {
                input.close();
            } catch (IOException e) {
                // Nothing more is read.
            }
        }
        java.lang.Process ended = process;
        process = null;
        input = null;
        output = null;
        isBroken = false;
        OPEN.remove(this);
        int code;
        try {
            code = ended.waitFor();
        } catch (java.lang.InterruptedException e) {
            Thread.currentThread().interrupt();
            return "30";
        }
        // 141 is the end by SIGPIPE, as the program did not read all.
        if (code == 0 || broken || endedEarly && code == 141) {
            return "00";
        }
        String[][] ofStatement = points;
        // The implicit CLOSE is no statement of a program: that whose OPEN started the command decides.
        points = isLeft ? pipePoints : points;
        try {
            decidePipe("UFI020", "not supported: closing the file " + name + ", whose command " + pipeCommand
                    + ", which has done its work and does it again when the program is run again, ended with the exit code " + code);
        } catch (IllegalStateException refused) {
            throw isLeft ? new Cobol.NotClosed(refused.getMessage()) : refused;
        } finally {
            points = ofStatement;
        }
        return "00";
    }

    /** For a file which the program left open, at its end or at CANCEL: no status and no declarative tells the program that it failed, so the run ends. */
    final void closeLeft() {
        isLeft = true;
        try {
            try {
                endDisplayed();
            } finally {
                close();
            }
        } finally {
            isLeft = false;
        }
        if (!status.startsWith("0")) {
            throw Cobol.error(new Cobol.NotClosed(name + " could not be written"));
        }
    }

    /** The standard input, a record at a time: a line, or so many bytes as the longest record has. */
    private static final class StandardInput extends InputStream {
        private final boolean lines;
        private final int size;
        /** Of the record which is read now. */
        private int read;

        StandardInput(boolean lines, int size) {
            this.lines = lines;
            this.size = size;
        }

        @Override
        public int read() throws IOException {
            byte[] one = new byte[1];
            return read(one, 0, 1) < 0 ? -1 : one[0] & 0xFF;
        }

        @Override
        public int read(byte[] bytes, int offset, int length) throws IOException {
            int n = 0;
            while (n < length) {
                int c = System.in.read();
                if (c < 0) {
                    break;
                }
                bytes[offset + n++] = (byte) c;
                read++;
                if (lines ? c == '\n' : read == size) {
                    read = 0;
                    break;
                }
            }
            return n == 0 && length > 0 ? -1 : n;
        }

        @Override
        public int available() {
            return 0;
        }

        @Override
        public void close() {
        }
    }

    /** The standard output or error, as DISPLAY writes it: closing the file only flushes it. */
    private static final class Standard extends OutputStream {
        private final java.io.PrintStream stream;

        Standard(java.io.PrintStream stream) {
            this.stream = stream;
        }

        @Override
        public void write(int b) {
            stream.write(b);
        }

        @Override
        public void write(byte[] bytes, int offset, int length) {
            stream.write(bytes, offset, length);
        }

        @Override
        public void flush() {
            stream.flush();
        }

        @Override
        public void close() {
            stream.flush();
        }
    }

    /** For LINAGE, after the file was opened: goes to the first line of a page. */
    private void startPage() {
        page = null;
        line = 0;
        isAbove = false;
        if (output == null) {
            done("opening", "48");
        } else if (!given.isValid()) {
            wrongPage("opening");
        } else {
            page = given;
            line = 1;
            isAbove = true;
            declaratives = NO_DECLARATIVES;
        }
    }

    /** The status "57", with which only GnuCOBOL goes on. */
    private void wrongPage(String what) {
        if (!isGnuCobol) {
            throw new IllegalStateException("the numbers of lines for the LINAGE of " + name + " are not valid");
        }
        done(what, "57");
    }

    /** How CLOSE closes a file. */
    private enum Closing {
        SIMPLE,
        /** It cannot be opened again. */
        LOCK,
        /** Only the status "07" tells that it is not a tape. */
        NO_REWIND,
        /** REEL and UNIT: the same, and the file stays open. */
        REEL,
    }

    final void close() {
        closeAs(Closing.SIMPLE);
    }

    final void closeWithLock() {
        closeAs(Closing.LOCK);
    }

    final void closeNoRewind() {
        closeAs(Closing.NO_REWIND);
    }

    final void closeReel() {
        closeAs(Closing.REEL);
    }

    private void closeAs(Closing how) {
        // GnuCOBOL does not look for a tape then.
        if ((how == Closing.REEL || how == Closing.NO_REWIND) && isGnuCobol && isNotThere()) {
            how = Closing.SIMPLE;
        }
        String result;
        if (how == Closing.REEL && isOpen()) {
            result = "00";
        } else if (isLocked && isGnuCobol) {
            // GnuCOBOL closes one which is locked again, and it is not locked any more without LOCK.
            result = "00";
        } else {
            result = closing();
        }
        if (result.equals("00") && how != Closing.REEL) {
            isLocked = how == Closing.LOCK;
            CLOSED_WITH_LOCK.remove(this);
            if (isLocked && microFocus && openedAt != null) {
                CLOSED_WITH_LOCK.put(this, RunLock.resolved(openedAt));
            }
        }
        boolean isTapeOnly = result.equals("00") && (how == Closing.NO_REWIND || how == Closing.REEL);
        done("closing", isTapeOnly ? "07" : result);
        if (how != Closing.REEL && !hasModes) {
            mode = null;
        }
    }

    /** An OPTIONAL file which was not there when it was opened. */
    boolean isNotThere() {
        return isMissing || isUncreated;
    }

    void openingInput() {
        open(false, true, path -> {
            if (opensDirectories && Files.isDirectory(path)) {
                input = new BufferedInputStream(kind == Kind.LINES || kind == Kind.PRINT ? InputStream.nullInputStream() : new Directory());
            } else {
                inputChannel = FileChannel.open(path);
                input = fromFile(inputChannel);
            }
        });
    }

    /** What is read from a directory: lines end at once, and records cannot be read. */
    private static final class Directory extends InputStream {
        @Override
        public int read() throws IOException {
            throw new IOException("it is a directory");
        }
    }

    void openingOutput() {
        open(true, path -> {
            output = toFile(path, StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING, StandardOpenOption.WRITE);
            startLine();
        });
    }

    /** A line advancing file starts with a carriage return when it is opened. */
    private void startLine() throws IOException {
        if (kind == Kind.ADVANCING) {
            output.write('\r');
        }
    }

    /** To write after what is there. */
    void openingExtend() {
        open(false, path -> {
            if (wasMissing) {
                try {
                    // Of several runs only one makes it, and writes the header.
                    output = toFile(path, StandardOpenOption.APPEND, writesWithOthers ? StandardOpenOption.CREATE_NEW : StandardOpenOption.CREATE);
                } catch (FileAlreadyExistsException e) {
                    wasMissing = false;
                }
            }
            if (!wasMissing) {
                output = toFile(path, StandardOpenOption.APPEND);
            }
            startLine();
        });
    }

    /** To read records and replace them. Lines only as GnuCOBOL does it, which replaces them where they are. */
    void openingInputOutput() {
        open(false, path -> {
            // GnuCOBOL does not create lines then, nor a file whose directory is missing.
            if (wasMissing && opensDirectories && kind == Kind.LINES) {
                isUncreated = true;
                return;
            }
            if (wasMissing) {
                try {
                    Files.createFile(path);
                } catch (NoSuchFileException e) {
                    if (!opensDirectories) {
                        throw e;
                    }
                    isUncreated = true;
                    return;
                }
            } else if (!Files.exists(path)) {
                throw new NoSuchFileException(path.toString());
            }
            if ((kind == Kind.LINES && !hasOnlyText && !hasMicroFocusLines) || kind == Kind.PRINT) {
                throw new AccessDeniedException(path.toString());
            }
            if (!Files.isReadable(path) || !Files.isWritable(path)) {
                // RandomAccessFile would say that it is not there.
                throw new AccessDeniedException(path.toString());
            }
            both = new RandomAccessFile(path.toFile(), "rw");
            if (kind == Kind.LINES) {
                readFrom(0);
            }
        });
    }

    private interface Opener {
        void open(Path path) throws IOException;
    }

    boolean isOpen() {
        return input != null || output != null || both != null || isMissing || isUncreated;
    }

    /** For SORT, which looks at the status itself: whether an error of what is done next does not end the program. */
    final void leavesErrors(boolean leaves) {
        leavesErrors = leaves;
    }

    /** Whether what was done last had no error. */
    final boolean isGood() {
        return status.startsWith("0");
    }

    /** The point which an OPEN of an indexed file asks: UFI046 for a line sequential file of Micro Focus, UFI049 for a sequential or line sequential one of GnuCOBOL. */
    private String pointOfIndexed;

    CobolFile onIndexedFile(boolean ofGnuCobol) {
        pointOfIndexed = ofGnuCobol ? "UFI049" : "UFI046";
        return this;
    }

    /** The text of a refusal at UFI047 or UFI049: {@code organization} is that of the program. */
    static String ofGnuCobol(OpenMode mode, String name, Path path, String organization) {
        return "not supported: OPEN " + shown(mode) + " of " + name + " (" + path + "): it is an indexed file, which a program of Micro Focus made and which"
                + " begins with the record of its keys, and this program of GnuCOBOL has it " + organization;
    }

    /** Whether it begins with the record of the keys of an indexed file, or with a part of it: `is_indexed` of file_keys.rs. */
    static boolean isIndexed(Path path) {
        if (!Files.isRegularFile(path)) {
            return false;
        }
        try (InputStream in = Files.newInputStream(path)) {
            String first = new String(in.readNBytes(64), StandardCharsets.ISO_8859_1);
            String name = "cobaltite indexed file ";
            String zeros = "\n" + "\0".repeat(7);
            boolean isRecorded = first.startsWith(name + "2" + zeros) || first.startsWith(name + "3" + zeros) || first.startsWith(name + "4" + zeros);
            boolean isCut = first.length() >= 9 && first.length() < 32
                    && ((name + "4" + zeros).startsWith(first) || (name + "3" + zeros).startsWith(first) || (name + "2" + zeros).startsWith(first) || (name + "1" + zeros).startsWith(first));
            return isRecorded || isCut || first.length() >= 32 && isLaterVersion(first);
        } catch (IOException e) {
            // The OPEN itself gives the status.
            return false;
        }
    }

    /** Whether an indexed file begins with the name and the number of a version which this one does not know. */
    static boolean isLaterVersion(String content) {
        String name = "cobaltite indexed file ";
        if (!content.startsWith(name)) {
            return false;
        }
        int at = name.length();
        while (at < content.length() && content.charAt(at) >= '0' && content.charAt(at) <= '9') {
            at++;
        }
        String number = content.substring(name.length(), at);
        String zeros = "\n" + "\0".repeat(7);
        boolean isKnown = number.equals("1") || content.startsWith(name + "2" + zeros) || content.startsWith(name + "3" + zeros)
                || content.startsWith(name + "4" + zeros);
        return !number.isEmpty() && !isKnown && at < content.length() && content.charAt(at) == '\n';
    }

    final String name() {
        return name;
    }

    private void open(boolean isNew, Opener opener) {
        open(isNew, false, opener);
    }

    private void open(boolean isNew, boolean isInput, Opener opener) {
        if (isOpen()) {
            done("opening", "41");
            return;
        }
        // Only files of GnuCOBOL open directories.
        if (isNameless(opensDirectories)) {
            return;
        }
        String result;
        wasMissing = false;
        inputChannel = null;
        lockedRecord = null;
        recordAt = -1;
        RunLock alone = null;
        try {
            Path path = path();
            decideOpen(path, mode);
            // GnuCOBOL does not create lines for I-O, see openingInputOutput.
            boolean isUnmade = opensDirectories && kind == Kind.LINES && mode == OpenMode.BOTH;
            refuseFolderName(path, isNew || !isInput && !isUnmade && isOptional(mode));
            wasMissing = isOptional(mode) && Files.notExists(path);
            if (wasMissing && isInput) {
                openedAt = path;
                openedAs = OpenMode.INPUT;
                refuseLaterVersion(path);
                isMissing = true;
                isAtEnd = false;
                OPEN.add(this);
                done("opening", "05");
                return;
            }
            if (microFocus && isNew && Files.isDirectory(path)) {
                done("opening", IS_FOLDER);
                return;
            }
            if (Files.isDirectory(path) && !(opensDirectories && isInput)) {
                throw new AccessDeniedException(path.toString());
            }
            if (isLockedAt(path, mode) || !isTakenFromRuns(path)) {
                done("opening", FILE_LOCKED);
                return;
            }
            boolean isText = kind == Kind.LINES || kind == Kind.PRINT || kind == Kind.ADVANCING;
            boolean isOfGnuCobol = "UFI049".equals(pointOfIndexed);
            boolean isIndexed = !isNew && isIndexed(path);
            if (isIndexed && isOfGnuCobol) {
                // The one value, "bytes": it is opened as any other file.
                decided(point(pointOfIndexed), ofGnuCobol(mode, name, path, isText ? "LINE SEQUENTIAL" : "SEQUENTIAL"));
            } else if (isIndexed) {
                // The organization is another one, a fixed attribute (HRLHLPDF613U907; status 39 of Enterprise COBOL 4.2, p. 310, and of X3.23-1985, p. VIII-4).
                if (pointOfIndexed != null) {
                    decided(point(pointOfIndexed), "not supported: OPEN " + shown(mode) + " of " + name + " (" + path + "): it is an indexed file, which begins"
                            + " with the record of its keys, and the program has it LINE SEQUENTIAL: 39 is only for the other organizations"
                            + " (HRLHLPDF613U907)");
                }
                done("opening", "39");
                return;
            }
            writesWithOthers = canWriteWithOthers();
            alone = aloneToMake(path);
            // Another run can have made it meanwhile.
            wasMissing = wasMissing && Files.notExists(path);
            position = 0;
            opener.open(path);
            if (isUncreated) {
                isAtEnd = false;
                OPEN.add(this);
                done("opening", "05");
                return;
            }
            if (kind == Kind.COUNTED && !isNew && !isOfThisKind(path)) {
                abandon();
                done("opening", "39");
                return;
            }
            String wrong = kind == Kind.HEADED ? withFileHeader(path, isNew) : null;
            if (wrong != null) {
                abandon();
                done("opening", wrong);
                return;
            }
            if (isNextReversed) {
                reversedLeft = inputChannel.size();
            }
            openedAt = path;
            isOnDisk = isOnDisk(path);
            isWrittenBySort = false;
            if (!isInput && putsThrough()) {
                try {
                    putThrough();
                } catch (IOException e) {
                    abandon();
                    done("opening", statusOf(e, path, 1));
                    return;
                }
            }
            isAtEnd = false;
            lastRead = -1;
            isInLine = false;
            isFresh = isNew;
            isAtTop = true;
            together = joined(path);
            replacedBefore = together.replaced;
            quiet = -1;
            if (member != null) {
                together.runs.add(member.runs);
                // The locks which others of this run have by another name of the file.
                publishFreed();
            }
            OPEN.add(this);
            staysAlone();
            // GnuCOBOL says it for new files with lines as well.
            boolean tells = !isNew || (kind == Kind.LINES && hasOnlyText);
            result = wasMissing && tells ? "05" : "00";
            // One who only reads undoes nothing of what others write.
            if (!isInput) {
                warnUnlocked();
            }
            warnWithoutRecords();
        } catch (NotAllocated e) {
            result = "98";
        } catch (MappingStatus e) {
            result = e.status;
        } catch (NoSuchFileException e) {
            // The directory is missing if the file is to be created.
            result = !(isNew || wasMissing) ? "35" : microFocus ? NO_FOLDER : "30";
        } catch (AccessDeniedException e) {
            result = "37";
        } catch (IOException | InvalidPathException e) {
            result = !isInput && isReadOnlyFileSystem(e) ? "37" : "30";
        } finally {
            if (alone != null) {
                alone.free();
            }
            if (!isOpen()) {
                freeForRuns();
            }
        }
        done("opening", result);
    }

    /**
     * Whether a file could not be opened to be changed as its file system is mounted to be read only, which counts as a protected
     * file (`is_protection` of cobaltite-runtime). Java has no exception of its own for it.
     */
    static boolean isReadOnlyFileSystem(Exception e) {
        if (e.getClass() != FileSystemException.class || ((FileSystemException) e).getFile() == null) {
            return false;
        }
        Path path = Path.of(((FileSystemException) e).getFile()).toAbsolutePath();
        return !Files.isWritable(Files.exists(path) ? path : path.getParent());
    }

    /** What the other sequential files of the run have together which have this path open, or something new if there is none. */
    private Together joined(Path path) {
        if (microFocus && Files.isRegularFile(path)) {
            for (CobolFile other : OPEN) {
                if (other != this && !other.isKeyed() && other.microFocus && other.openedAt != null && !other.isNotThere() && isOnePath(path, other.openedAt)) {
                    return other.together;
                }
            }
        }
        return new Together();
    }

    /**
     * For {@link Kind#HEADED}: writes the header of a new file, or reads the one of a file which is there. Gives the
     * status if that is of another kind, or its longest record is longer than the record, or for EXTEND not as long.
     */
    private String withFileHeader(Path path, boolean isNew) throws IOException {
        if (isNew || wasMissing) {
            isWide = size >= 4095;
            byte[] header = fileHeader(isWide, size, shortest);
            try {
                if (both != null) {
                    both.write(header);
                } else {
                    output.write(header);
                    output.flush();
                }
            } catch (IOException e) {
                return statusOf(e, path, header.length);
            }
            return null;
        }
        boolean isExtend = output != null;
        byte[] header;
        if (isExtend) {
            // Another run which has just made it may be about to write the header.
            for (int tries = writesWithOthers ? RunLock.TRIES : 1; ; tries--) {
                try (InputStream content = Files.newInputStream(path)) {
                    header = content.readNBytes(FILE_HEADER);
                }
                if (header.length == FILE_HEADER || tries <= 1) {
                    break;
                }
                RunLock.pause(RunLock.PAUSE);
            }
        } else {
            header = readBytes(FILE_HEADER);
        }
        if (header.length < FILE_HEADER) {
            return "39";
        }
        long longest = longestOf(header);
        boolean fits = isExtend ? longest == size : longest <= size;
        if (!isFileHeader(header) || !fits) {
            return "39";
        }
        isWide = isWide(header);
        return null;
    }

    /** The length of the longest record of a file which starts with this. */
    private static long longestOf(byte[] header) {
        return (header[54] & 255L) << 24 | (header[55] & 255L) << 16 | (header[56] & 255L) << 8 | header[57] & 255L;
    }

    /** Whether the headers of the records have 4 bytes in a file which starts with this. */
    static boolean isWide(byte[] header) {
        return longestOf(header) >= 4095;
    }

    /** Whether a file which starts with this is of {@link Kind#HEADED}. */
    static boolean isFileHeader(byte[] header) {
        byte[] expected = fileHeader(isWide(header), longestOf(header), 0);
        return java.util.Arrays.equals(header, 0, 4, expected, 0, 4)
                && header[39] == expected[39] && header[41] == expected[41] && header[48] == expected[48];
    }

    /** It is sequential, not compressed, and its records can have different lengths. */
    static byte[] fileHeader(boolean wide, long longest, long shortest) {
        byte[] out = new byte[FILE_HEADER];
        byte[] start = recordHeader(wide, 3, FILE_HEADER - (wide ? 4 : 2));
        System.arraycopy(start, 0, out, 0, start.length);
        out[39] = 1;
        out[48] = 1;
        for (int i = 0; i < 4; i++) {
            out[54 + i] = (byte) (longest >> (24 - 8 * i));
            out[58 + i] = (byte) (shortest >> (24 - 8 * i));
        }
        return out;
    }

    /** The first four bits tell what follows: 3 for the header of the file, 4 for a record. Then its length. */
    static byte[] recordHeader(boolean wide, int what, int length) {
        if (wide) {
            int all = what << 28 | length;
            return new byte[] {(byte) (all >> 24), (byte) (all >> 16), (byte) (all >> 8), (byte) all};
        }
        int all = what << 12 | length;
        return new byte[] {(byte) (all >> 8), (byte) all};
    }

    private int headerSize() {
        return isWide ? 4 : 2;
    }

    /** The length of the record after this header, or -1 if it is not one. */
    static int recordLength(byte[] header) {
        int bits = header.length * 8 - 4;
        long all = 0;
        for (byte b : header) {
            all = all << 8 | (b & 255);
        }
        return all >>> bits == 4 ? (int) (all & ((1L << bits) - 1)) : -1;
    }

    /**
     * How many spaces are after a record of {@link Kind#HEADED}: the next one starts at a multiple of four bytes, and
     * none takes less than eight, with its header.
     */
    private int padding(int length) {
        return padding(isWide, length);
    }

    static int padding(boolean isWide, int length) {
        int all = (isWide ? 4 : 2) + length;
        return Math.max((all + 3) / 4 * 4, 8) - all;
    }

    /**
     * How Micro Focus writes a line with its run-time switches N on and T off: with a NUL before each control
     * character. The spaces at the end are left out before.
     */
    private static byte[] onDisk(byte[] text) {
        java.io.ByteArrayOutputStream line = new java.io.ByteArrayOutputStream();
        for (byte b : text) {
            if ((b & 255) < ' ') {
                line.write(0);
            }
            line.write(b);
        }
        return line.toByteArray();
    }

    /** Why a line of Micro Focus is not read or written where the platform is not known, as `NO_PLATFORM` of cobaltite-runtime. */
    private IllegalStateException noPlatform(String what) {
        return new IllegalStateException("not supported: " + what + " " + name + ", as Micro Focus ends lines with x\"0D0A\" on"
                + " Windows and with x\"0A\" on UNIX (BKFHFHORGSS005), and the rules do not tell the platform: " + HOW_TO_SET);
    }

    /** What it is not known what Micro Focus does with. */
    private IllegalStateException notKnown(String what, String with) {
        return new IllegalStateException("not supported: " + what + " " + name + ", as it is not known what Micro Focus does with " + with);
    }

    /**
     * How Micro Focus reads a line with its run-time switch N on: the NUL before a control character is taken away, and
     * a tab without one becomes spaces up to the next column after a multiple of 8. A line which is longer than the
     * record, and another control character without a NUL, are not known.
     */
    private String readMicroFocusLine() throws IOException {
        if (lineEnd == null) {
            throw noPlatform("reading");
        }
        long start = position;
        StringBuilder line = new StringBuilder();
        int onDisk = 0;
        int c = nextByte();
        if (c < 0) {
            return atEnd();
        }
        boolean endsWithReturn = lineEnd.length == 2;
        while (c != '\n') {
            if (c == '\r' && endsWithReturn && peek() == '\n') {
                // The end of the line comes next.
            } else if (c == 0) {
                int control = nextByte();
                if (control < 0 || control >= ' ') {
                    throw notKnown("reading", "a control character without a NUL before it");
                }
                onDisk += 2;
                putIn(line, control);
            } else if (c == '\t') {
                onDisk++;
                for (int spaces = 8 - line.length() % 8; spaces > 0; spaces--) {
                    putIn(line, ' ');
                }
            } else if (c < ' ') {
                throw notKnown("reading", "a control character without a NUL before it");
            } else {
                onDisk++;
                putIn(line, c);
            }
            c = nextByte();
            if (c < 0) {
                break;
            }
        }
        lengthRead = line.length();
        lineAt = start;
        lineOnDisk = onDisk;
        status = "00";
        return Cobol.strip(line.toString());
    }

    /** [MF] INDD in Object COBOL 4.1: what does not fit into a record is dropped. */
    private boolean cutsLonger;

    private void putIn(StringBuilder line, int c) {
        if (line.length() == size) {
            if (cutsLonger) {
                return;
            }
            throw notKnown("reading", "a line which is longer than the record");
        }
        line.append((char) c);
    }

    private int peek() throws IOException {
        mark(1);
        int c = nextByte();
        reset();
        return c;
    }

    /**
     * As Micro Focus does it: the record replaces the line which was read last, if it is not longer on disk. What is left of a
     * longer line is decided at UFI009: where it is accepted, spaces are.
     */
    private void rewriteMicroFocusLine(String text) {
        long start = lineAt;
        lineAt = -1;
        byte[] line = onDisk(bytes(text));
        String result;
        if (start < 0) {
            result = "43";
        } else if (line.length > lineOnDisk) {
            result = "44";
        } else {
            if (line.length < lineOnDisk) {
                decided(point("UFI009"), "not supported: REWRITE by a shorter one of the line of the file " + name + " which was read last");
                int written = line.length;
                line = Arrays.copyOf(line, lineOnDisk);
                Arrays.fill(line, written, lineOnDisk, (byte) ' ');
            }
            try {
                both.seek(start);
                // Other runs do not read meanwhile.
                RunRecords.Turn turn = member == null ? null : member.runs.turn(true);
                try {
                    both.write(line);
                } finally {
                    if (turn != null) {
                        turn.close();
                    }
                }
                putThrough();
                readFrom(position);
                together.replaced++;
                result = "00";
            } catch (IOException e) {
                result = statusOf(e, openedAt, 1);
            }
        }
        done("rewriting", result);
    }

    /** Only the length of the first record tells it. */
    private boolean isOfThisKind(Path path) throws IOException {
        try (InputStream content = Files.newInputStream(path)) {
            byte[] header = content.readNBytes(2);
            return header.length < 2 || ((header[0] & 255) << 8 | header[1] & 255) <= size;
        }
    }

    private void abandon() {
        for (java.io.Closeable stream : new java.io.Closeable[] {input, output, both}) {
            if (stream != null) {
                try {
                    stream.close();
                } catch (IOException e) {
                    // The header of a new file did not fit on the disk, and the status is that of its writing.
                }
            }
        }
        input = null;
        inputChannel = null;
        output = null;
        outputChannel = null;
        both = null;
        writesWithOthers = false;
    }

    /**
     * OPEN of a file whose name is only spaces, which cobc 3.2 gives the status "31", whatever the file and the mode. What
     * the other compilers do is not known, so the program ends. Gives whether the name is only spaces. For Micro Focus it is
     * looked at before the environment variables and COBDATA, and a name of two quotes is none either.
     */
    final boolean isNameless(boolean asGnuCobol) {
        if (described != null || !(assigned.isEmpty() || microFocus && literalName().isEmpty())) {
            return false;
        }
        if (asWritten) {
            throw new IllegalStateException("not supported: opening " + name + ", as its name is empty: it ends at the first space or X'00' (3021-3-602-50, p. 124)");
        }
        if (!asGnuCobol) {
            throw new IllegalStateException("not supported: opening " + name + ", as its name is only spaces, and it is not known what the compiler does then");
        }
        done("opening", "31");
        return true;
    }

    /** Which files of IBM an environment variable allocates, as `Allocated` of cobaltite-runtime. */
    enum Allocated { QSAM, LINE_SEQUENTIAL, VSAM }

    /**
     * OPEN of a file which the environment variable of IBM does not allocate: the status "98" (p. 143 of SC27-8713-03),
     * as `NOT_ALLOCATED` of cobaltite-runtime.
     */
    static final class NotAllocated extends IOException {
        private static final long serialVersionUID = 1L;

        NotAllocated(String name) {
            super(name);
        }
    }

    /**
     * The status which the mapping of a name of Micro Focus gives (2.3.5 of fhname, MFN-007): file not found, 35, and
     * no file is opened or made. It is a RuntimeException so that the code paths which catch IOException do not turn it
     * into 30 or ignore it.
     */
    static final class MappingStatus extends RuntimeException {
        private static final long serialVersionUID = 1L;
        final String status;

        MappingStatus(String status) {
            super("status " + status);
            this.status = status;
        }
    }

    /** By the rule run.files.variable-contents of IBM: the environment variable with the name has PATH or DSN. */
    CobolFile allocatedAs(Allocated kind) {
        allocated = kind;
        return this;
    }

    /**
     * By the rule run.files.variable-contents of Micro Focus, as `Mapping::MicroFocus` of cobaltite-runtime: each
     * element of the name is mapped (BKFHFHNAMEU002). `windows` is null if the platform is not known.
     */
    CobolFile mappedByMicroFocus(boolean external, Boolean windows, boolean item, MappingVersion version, boolean subpaths) {
        microFocus = true;
        mappedExternally = external;
        onWindows = windows;
        fromItem = item;
        mappingVersion = version;
        cobdataSubpaths = subpaths;
        return this;
    }

    private MappingVersion mappingVersion = MappingVersion.EveryElement;

    /** Compiled with DIALECT"ACU": a sub-path is looked for in the locations of COBDATA too (HRENRHENVV01). */
    private boolean cobdataSubpaths;

    /** One procedure of filename mapping, as `Procedure` of cobaltite-runtime. */
    record Procedure(boolean everyElement, boolean upper, boolean periods, boolean objectCobol) {
        static final Procedure EVERY = new Procedure(true, true, false, false);
        static final Procedure FIRST = new Procedure(false, false, false, false);
        static final Procedure FIRST_UPPER = new Procedure(false, true, false, false);
        static final Procedure PERIODS = new Procedure(false, false, true, false);
        static final Procedure PERIODS_UPPER = new Procedure(false, true, true, false);
        static final Procedure OBJECT_COBOL = new Procedure(false, true, true, true);

        String told() {
            if (objectCobol) {
                return "the mapping of Object COBOL 4.1 (2.3 of fhname)";
            }
            String elements = everyElement ? "every element (BKFHFHNAMEU002; fhname of Server Express 4.0 SP2, Net Express 5.0)"
                    : "the first element only (fhname of Server Express 2.0, Net Express 3.1 and 4.0)";
            String upperText = upper ? ", dd_ and DD_ (mgfile of Server Express 4.0 SP2)" : ", dd_ only";
            String periodsText = periods ? ", . written _ in the variable (fhname of Server Express 2.0)" : "";
            return "mapping " + elements + upperText + periodsText;
        }
    }

    /** Which procedure of filename mapping a version of Micro Focus has, as `MappingVersion` of cobaltite-runtime. */
    enum MappingVersion {
        EveryElement, ReservedCobdata, NetExpress, ServerExpress, Level11, Level12, ServerExpress40Sp1, ObjectCobol, Older;

        Procedure[] procedures(boolean windows) {
            Procedure[] net = {Procedure.FIRST, Procedure.FIRST_UPPER};
            Procedure[] server = {Procedure.PERIODS, Procedure.PERIODS_UPPER};
            return switch (this) {
                case EveryElement, ReservedCobdata -> new Procedure[] {Procedure.EVERY};
                case NetExpress -> net;
                case ServerExpress -> server;
                case Level11 -> windows ? net : server;
                case Level12 -> windows ? new Procedure[] {Procedure.FIRST, Procedure.FIRST_UPPER, Procedure.EVERY}
                        : new Procedure[] {Procedure.PERIODS, Procedure.PERIODS_UPPER, Procedure.EVERY};
                case ServerExpress40Sp1 -> new Procedure[] {Procedure.PERIODS, Procedure.PERIODS_UPPER, Procedure.EVERY};
                case ObjectCobol -> new Procedure[] {Procedure.OBJECT_COBOL};
                case Older -> new Procedure[] {Procedure.FIRST, Procedure.FIRST_UPPER, Procedure.PERIODS, Procedure.PERIODS_UPPER,
                        Procedure.EVERY, Procedure.OBJECT_COBOL};
            };
        }

        String told() {
            return switch (this) {
                case Level11 -> "level 11, Net Express 3.0 and 3.1 or Server Express 2.0 and 2.2 (name the product, as MF:NE-3.1)";
                case Level12 -> "level 12, Net Express 4.0, which maps only the first element, or Server Express 4.0 SP2, 5.0 and Net"
                        + " Express 5.0, 5.1, which map every one (name the product, as MF:NE-4.0)";
                case ServerExpress40Sp1 -> "Server Express 4.0 SP1, whose File Handling is on no mirror";
                case Older -> "a level before 10, whose File Handling is not here";
                default -> "the File Handling of the version";
            };
        }
    }

    final Path path() throws IOException {
        if (assigned.isEmpty() && described == null) {
            throw new NoSuchFileException("");
        }
        String place = place();
        isFolderName = namesFolder(place);
        return Path.of(place);
    }

    /** Whether the name which {@link #path} gave last has a separator at its end, which `Path` drops. */
    private boolean isFolderName;

    /**
     * Before an OPEN touches anything: "a.dat/" is no name of the file a.dat, nor of one to make (`creates`), as the system tells the
     * interpreter by an error: the status is 30.
     */
    final void refuseFolderName(Path path, boolean creates) throws IOException {
        if (isFolderName && !Files.isDirectory(path) && (creates || Files.exists(path))) {
            throw new java.nio.file.FileSystemException(path.toString(), null, "Not a directory");
        }
    }

    /** As `SPACES_IN_ITEMS` of cobaltite-runtime. */
    private static final String SPACES_IN_ITEMS = "the value of a data item with spaces in it, not in quotes: a literal keeps them (BKFHFHNAMES004), but"
            + " a name with spaces has to be in quotes (HRRTRHRTCF11, HRRTRHRTCF12, BKFHFHNAMES005), and no page tells what it is"
            + " without them (HRCLRHCALL0A, BKFHFHNAMES002)";
    // The run-time configuration file (COBCONFIG) is for native COBOL; JVM COBOL has COBCONFIGJVM (HRRTRHRTCF01). So
    // the external file mapper (HRRTRHRTCF06) is not used here, and names have the default quote, ", and no escape.

    /** How to tell the platform, as `Platform::HOW_TO_SET` of cobaltite-rules. */
    private static final String HOW_TO_SET =
            "set `platform = 'windows'` or `'unix'` in a rule file, given by `--rules` or by `rules = [...]` in cobaltite.toml";

    /**
     * As `reserved_cobdata` of cobaltite-runtime: COBDATA on Windows in Enterprise Developer 2.1 to 2.2 Update 2, where it
     * is reserved for the system (HRENRHENVV01 of those versions), is refused while it is set.
     */
    private void reservedCobdata() {
        if (mappingVersion != MappingVersion.ReservedCobdata || Boolean.FALSE.equals(onWindows) || setVariable("COBDATA") == null) {
            return;
        }
        String unknown = onWindows == null ? ", and the platform is not known: " + HOW_TO_SET : "";
        throw new IllegalStateException("not supported: the file " + literalName() + ", as COBDATA is set, which on Windows \"システムで使用するために"
                + "予約されています\" in Enterprise Developer 2.1 to 2.2 Update 2 (HRENRHENVV01 of 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2), and no"
                + " page tells what it does then; levels 16 to 18 may be one of those (name the product, as MF:VC-2.3)" + unknown);
    }

    /**
     * What the mapping of a name gives, as `Mapped` of cobaltite-runtime: its path, or a path for each of several in an
     * environment variable (BKFHFHNAMES009), or the command of a pipe; `unlisted`, where that list ends with an empty entry, the name without the
     * element which it maps, or null.
     */
    record Mapped(java.util.List<String> paths, String unlisted, boolean isPipe) {
        static Mapped one(String path) {
            return new Mapped(java.util.List.of(path), null, false);
        }

        /** It is no path but starts a process (BKFHFHNAMES012). */
        static Mapped pipe(String value) {
            return new Mapped(java.util.List.of(value), null, true);
        }

        boolean isList() {
            return paths.size() > 1 || unlisted != null;
        }

        String shown() {
            return String.join(";", paths);
        }
    }

    /** As `is_present` of cobaltite-runtime: only "file not found" moves on to the next path of a list (BKFHFHNAMES009). */
    private static boolean isPresent(String path) {
        try {
            Files.readAttributes(Cobol.at(Path.of(path)), java.nio.file.attribute.BasicFileAttributes.class);
            return true;
        } catch (NoSuchFileException e) {
            return false;
        } catch (IOException | java.nio.file.InvalidPathException e) {
            return true;
        }
    }

    /**
     * As `listed_path` of cobaltite-runtime: the first path where the file is, else the first; for OPEN OUTPUT the first
     * from Server Express 4.0 SP2 and Net Express 5.0 on (BKFHFHNAMES009), the one where the file is before (3.3.1 of
     * fhname), refused where the version may be either. SEARCHONCREATE=ON of the file handler configuration file looks
     * for it first then (HRFLRHEXFH29), but Java does not read that file: where it would give another path or a refusal,
     * and there is such a file, it is refused.
     */
    private String listedPath(Mapped mapped) {
        String refused = "not supported: the file " + literalName() + ", ";
        String paths = mapped.shown();
        String pages = mappingVersion == MappingVersion.ObjectCobol
                ? "2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01"
                : "BKFHFHNAMES009, HRENRHENVV01";
        if (setVariable("COBDATA") != null) {
            if (cobdataSubpaths) {
                throw new IllegalStateException(refused + "whose environment variable has several paths, " + paths + ", while COBDATA is set and the"
                        + " program is compiled with DIALECT\"ACU\", which looks for a sub-path in the locations of COBDATA too: the pages do not"
                        + " tell whether COBDATA applies to the paths of a list (" + pages + ")");
            }
            for (String path : mapped.paths()) {
                boolean separated = onWindows == null ? path.contains("\\") || path.contains("/") : path.contains(onWindows ? "\\" : "/");
                if (!separated) {
                    throw new IllegalStateException(refused + "whose environment variable has several paths, " + paths + ", of which " + path
                            + " has no separator, while COBDATA is set: the pages do not tell whether COBDATA applies to the paths of a list"
                            + " (" + pages + ")");
                }
            }
        }
        String first = mapped.paths().get(0);
        // Not searched: OPEN OUTPUT, unless SEARCHONCREATE is ON, which Java does not know.
        boolean searched = mode != OpenMode.OUTPUT;
        Boolean outputSearched = outputSearched(mappingVersion);
        String handler = searched || Boolean.TRUE.equals(outputSearched) ? null : Cobol.handlerFile(onWindows);
        if (!searched && Boolean.FALSE.equals(outputSearched) && handler == null) {
            return first;
        }
        String there = null;
        for (String path : mapped.paths()) {
            if (isPresent(path)) {
                there = path;
                break;
            }
        }
        boolean unlisted = there == null && mapped.unlisted() != null && isPresent(mapped.unlisted());
        if (handler != null && (unlisted || there != null && !there.equals(first))) {
            throw new IllegalStateException("not supported in Java: the file " + literalName() + ", opened OUTPUT, whose environment variable has"
                    + " several paths, " + paths + ": it is made in the first unless SEARCHONCREATE is ON (BKFHFHNAMES009, HRFLRHEXFH29), and"
                    + " is in " + (unlisted ? mapped.unlisted() : there) + ", but Java does not read the file handler configuration file " + handler
                    + ", which tells it");
        }
        if (unlisted) {
            String page = mappingVersion == MappingVersion.ObjectCobol
                    ? "2.3.1 of fhname, Object COBOL 4.1; BKFHFHNAMES009"
                    : "BKFHFHNAMES009";
            throw new IllegalStateException(refused + "which is in none of the paths " + paths + ", but is " + mapped.unlisted() + ": the list ends"
                    + " with an empty entry, as \"dd_dir=/a/b;/c/d;\" does, and the page does not tell whether it stands for the current directory"
                    + " (" + page + ")");
        }
        if (there == null || !searched && Boolean.FALSE.equals(outputSearched)) {
            return first;
        }
        if (!searched && outputSearched == null && !there.equals(first)) {
            throw new IllegalStateException(refused + "which is opened OUTPUT and is in " + there + ", not in the first of the paths " + paths + ": "
                    + OUTPUT_OF_LISTS + ", and the version is " + mappingVersion.told());
        }
        return there;
    }

    /** As `OUTPUT_OF_LISTS` of cobaltite-runtime. */
    private static final String OUTPUT_OF_LISTS = "Net Express 3.0 to 4.0 and Server Express 1.0 to 2.2 make the file of OPEN OUTPUT where it is"
            + " found (\"For files opened I/O, OUTPUT or EXTEND, if the file is not found on any part of the path, it will be created in"
            + " the first directory\", 3.3.1 of fhname), Server Express 4.0 SP2, Net Express 5.0 and later in the first path (\"expanded"
            + " to the first path named\", fhname of Server Express 4.0 SP2; BKFHFHNAMES009)";

    /**
     * As `output_searched` of cobaltite-runtime: whether OPEN OUTPUT looks for the file in the paths of a list without
     * SEARCHONCREATE (3.3.1 of fhname of Net Express 3.0 to 4.0 and Server Express 1.0 to 2.2: yes; fhname of Server
     * Express 4.0 SP2 and BKFHFHNAMES009: no); null where the version may be either.
     */
    private static Boolean outputSearched(MappingVersion version) {
        return switch (version) {
            case NetExpress, ServerExpress, Level11, ObjectCobol -> Boolean.TRUE;
            case EveryElement, ReservedCobdata -> Boolean.FALSE;
            default -> null;
        };
    }


    /** As `with_cobdata` of cobaltite-runtime: COBDATA (HRENRHENVV01; cyaenv of Server Express 4.0 SP2). */
    private String withCobdata(String mapped) {
        String locations = setVariable("COBDATA");
        if (locations == null) {
            return mapped;
        }
        String refused = "not supported: the file " + assigned + ", ";
        if (mapped.contains("\\") || mapped.contains("/")) {
            if (!cobdataSubpaths) {
                return mapped;
            }
            boolean drive = !Boolean.FALSE.equals(onWindows) && mapped.length() > 1 && mapped.charAt(1) == ':';
            if (mapped.startsWith("\\") || mapped.startsWith("/") || drive) {
                throw new IllegalStateException(refused + "which begins at the root, while COBDATA is set and the program is compiled with"
                        + " DIALECT\"ACU\": with it a sub-path is looked for in the locations of COBDATA, and the page does not tell whether"
                        + " this is (HRENRHENVV01)");
            }
        }
        if (mapped.startsWith("-")) {
            throw new IllegalStateException(refused + "which begins with -, while COBDATA is set: the environment variables of Server Express 4.0 SP2"
                    + " (cyaenv) say that neither dd_ nor COBDATA map such a name, and those of 11.0 (HRENRHENVV01) and BKFHFHNAMEU002 do"
                    + " not tell");
        }
        if (onWindows == null) {
            throw new IllegalStateException(refused + "as COBDATA is set, whose locations are apart by ; on Windows and by : on UNIX (HRENRHENVV01),"
                    + " and the platform is not known: " + HOW_TO_SET);
        }
        String list = onWindows ? ";" : ":";
        String separator = onWindows ? "\\" : "/";
        String first = null;
        for (String location : locations.split(java.util.regex.Pattern.quote(list), -1)) {
            String candidate = location.isEmpty() ? mapped : location.endsWith(separator) ? location + mapped : location + separator + mapped;
            if (first == null) {
                first = candidate;
            }
            if (Files.isReadable(Cobol.at(Path.of(candidate)))) {
                return candidate;
            }
        }
        return first == null ? mapped : first;
    }

    /**
     * As `literal_name` of cobaltite-runtime: in quotes, what is in them, two of them being one (filename_quote_char,
     * HRRTRHRTCF11; BKFHFHNAMES005).
     */
    private String literalName() {
        if (assigned.startsWith("\"")) {
            StringBuilder inner = new StringBuilder();
            for (int i = 1; i < assigned.length(); i++) {
                char c = assigned.charAt(i);
                if (c != '"') {
                    inner.append(c);
                } else if (i + 1 < assigned.length() && assigned.charAt(i + 1) == '"') {
                    inner.append('"');
                    i++;
                } else if (i + 1 == assigned.length()) {
                    return inner.toString();
                } else {
                    break;
                }
            }
            throw new IllegalStateException("not supported: the file " + assigned + ", whose quotes, \", do not enclose it (HRRTRHRTCF11, BKFHFHNAMES005)");
        }
        if (fromItem && assigned.contains(" ")) {
            throw new IllegalStateException("not supported: the file " + assigned + ", " + SPACES_IN_ITEMS);
        }
        return assigned;
    }

    /** As `micro_focus_mapped_path` of cobaltite-runtime. */
    private Mapped microFocusMappedPlace() {
        String name = literalName();
        // A command whole; in Object COBOL 4.1 only an environment variable starts one (2.3.6.1 of fhname).
        if (startsProcess(name) && mappingVersion != MappingVersion.ObjectCobol) {
            return Mapped.pipe(asGiven(name));
        }
        if (onWindows != null) {
            return microFocusMapped(name, onWindows ? '\\' : '/');
        }
        Mapped windows = microFocusMapped(name, '\\');
        Mapped unix = microFocusMapped(name, '/');
        if (!windows.equals(unix)) {
            throw new IllegalStateException("not supported: the file " + assigned + ", which is " + windows.shown() + " on Windows and " + unix.shown()
                    + " on UNIX, as the separator of the elements of its name is \\ on Windows and / on UNIX (BKFHFHNAMEU002), and the"
                    + " platform is not known: " + HOW_TO_SET);
        }
        return windows;
    }

    /**
     * The value of an environment variable which gives the place of the file, null if it has none: one which the program
     * set (see {@link #programValue}), else one of the system. On UNIX the bytes of one of the system go to
     * the file system as they are, as in the interpreter; Java has them only as characters, which the JVM read in its
     * encoding of file names (sun.jnu.encoding), and gives them back in it. Bytes which are no character of that encoding
     * are U+FFFD then, and would be other bytes: such a value is refused.
     */
    private String setVariable(String variable) {
        String own = Cobol.Environment.of(variable);
        if (own != null) {
            return own.isEmpty() ? null : programValue(variable, own);
        }
        String value = systemVariable(variable);
        if (value == null || value.isEmpty()) {
            return null;
        }
        if (!Cobol.onWindows() && value.indexOf('\uFFFD') >= 0) {
            String jnu = System.getProperty("sun.jnu.encoding", System.getProperty("file.encoding", "UTF-8"));
            throw new IllegalStateException("not supported in Java: the value of the environment variable " + variable + ", which gives the file "
                    + name + ", has bytes which are no character of " + jnu + ", in which the JVM reads it, so that Java would give other"
                    + " bytes to the file system of UNIX (run Java with a locale of the encoding of the value)");
        }
        return value;
    }

    /**
     * The value of the variable `variable` of the environment of the run. On UNIX the interpreter looks a name up by the
     * bytes of the program (`os_variable` of cobaltite-runtime), Java by its characters, which the JVM makes bytes in its
     * encoding of names: a name beyond ASCII whose bytes these are not is looked up among all the variables, by the
     * bytes which the JVM gives the name of each. One whose name has bytes which are no character of that encoding
     * (U+FFFD) may be it: then the name is refused, as is a name with a character of more than one code.
     */
    private String systemVariable(String variable) {
        if (Cobol.onWindows() || variable.chars().allMatch(c -> c < 0x80)) {
            return System.getenv(variable);
        }
        String what = "the name of the environment variable which gives the file " + name;
        String own = Cobol.bytesIn(variable, what, encoding);
        if (own.equals(Cobol.jvmBytes(variable))) {
            return System.getenv(variable);
        }
        for (java.util.Map.Entry<String, String> e : System.getenv().entrySet()) {
            if (e.getKey().indexOf('\uFFFD') >= 0) {
                throw new IllegalStateException("not supported in Java: " + what + ", " + variable + ", whose bytes are X'" + hex(own) + "', which the JVM does not"
                        + " give the name of a variable: the environment has a variable whose name has bytes which are no character of " + Cobol.jnu()
                        + ", which may be those (run Java with a locale of the encoding of the program)");
            }
            if (own.equals(Cobol.jvmBytes(e.getKey()))) {
                return e.getValue();
            }
        }
        return null;
    }

    /** The bytes of these characters, a character each, in hexadecimal. */
    private static String hex(String chars) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < chars.length(); i++) {
            out.append(String.format("%02X", chars.charAt(i) & 0xFF));
        }
        return out.toString();
    }

    /**
     * A part of the name to which the file is assigned which goes to the file system as it is, after the filename mapping:
     * on UNIX the bytes of the program, which Java has to give as characters (`Cobol.toSystem`). A part which an
     * environment variable mapped is not looked at here, so that a Japanese element which dd_ maps to a path of ASCII
     * is opened on a JVM of any encoding.
     */
    private String asGiven(String part) {
        if (Cobol.onWindows() || part.chars().allMatch(c -> c < 0x80)) {
            return part;
        }
        String what = "the name to which the file " + name + " is assigned";
        return Cobol.toSystem(part, Cobol.bytesIn(part, what, encoding), what);
    }

    /**
     * The value `own` which the program set for an environment variable (DISPLAY UPON ENVIRONMENT-VALUE, SET ENVIRONMENT),
     * the bytes of the program, a character each, as `os_value` of cobaltite-runtime reads it: in the encoding of the source
     * of the program which opens the file, strictly. On UNIX its bytes go to the file system as they are, which Java gives
     * as characters: see {@link Cobol#toSystem}.
     */
    private String programValue(String variable, String own) {
        String what = "the value of the environment variable " + variable + ", which gives the file " + name;
        if (encoding.length > 0 && encoding[0].isEmpty()) {
            throw new IllegalStateException("not supported in Java: " + what + ", read in " + encoding[1] + " when the program runs:"
                    + " Cobol.nameOf reads only UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII");
        }
        String decoder = encoding.length > 0 ? encoding[0] : "UTF-8";
        String value = Cobol.nameOf(own, decoder, encoding.length > 1 ? encoding[1] : decoder, what);
        return Cobol.toSystem(value, own, what);
    }

    /** The encoding of the source of the program, as {@link Cobol#nameOf} takes it, see `Cobol.Objects.encoding`. */
    private String[] encoding = {};

    /** The names and values of environment variables which the program gives are read in this encoding of its source. */
    CobolFile namesIn(String... encoding) {
        this.encoding = encoding;
        return this;
    }

    /** As `by` in `micro_focus_mapped_path` of cobaltite-runtime: the procedures of the version, which have to agree. */
    private Mapped microFocusMapped(String name, char separator) {
        Procedure[] procedures = mappingVersion.procedures(separator == '\\');
        Mapped path = mappedBy(name, separator, procedures[0]);
        for (int i = 1; i < procedures.length; i++) {
            Mapped elsewhere = mappedBy(name, separator, procedures[i]);
            if (!elsewhere.equals(path)) {
                throw new IllegalStateException("not supported: the file " + name + ", which is " + path.shown() + " by " + procedures[0].told()
                        + " and " + elsewhere.shown() + " by " + procedures[i].told() + ", and " + mappingVersion.told()
                        + " does not tell which of them the run has");
            }
        }
        return path;
    }

    /**
     * As `listed_values` of cobaltite-runtime: the paths of a value, apart by `;` (BKFHFHNAMES009), and whether it ends
     * with an empty entry, which is left out; an empty entry before the last and a library (BKFHFHNAMES010) are refused.
     */
    private static java.util.List<String> listedValues(String name, String element, String value, boolean[] trailing, boolean objectCobol) {
        String refused = "not supported: the file " + name + ", ";
        trailing[0] = false;
        if (!value.contains(";")) {
            return java.util.List.of(value);
        }
        java.util.List<String> entries = new java.util.ArrayList<>(java.util.Arrays.asList(value.split(";", -1)));
        if (entries.get(entries.size() - 1).isEmpty()) {
            entries.remove(entries.size() - 1);
            trailing[0] = true;
        }
        for (String entry : entries) {
            if (entry.isEmpty()) {
                throw new IllegalStateException(refused + (objectCobol
                        ? "whose environment variable for " + element + " has several paths, " + value + ", with an empty one before the last:"
                                + " Object COBOL 4.1 gives the current folder there (2.3.1 of fhname), which is not done here"
                        : "whose environment variable for " + element + " has several paths, " + value + ", with an empty one before the last, of"
                                + " which the page does not tell (BKFHFHNAMES009)"));
            }
        }
        for (String entry : entries) {
            if (entry.toLowerCase(java.util.Locale.ROOT).contains(".lbr")) {
                throw new IllegalStateException(refused + "whose environment variable for " + element + " has several paths, " + value + ", with the"
                        + " library " + entry + " (BKFHFHNAMES010), which is not done here");
            }
        }
        return entries;
    }

    /** As `forced_value` of cobaltite-runtime: the value of $<variable> is one file name (2.3.5 of fhname). */
    private static String forcedValue(String name, String which, String value) {
        if (value.contains(";") || startsProcess(value) || value.startsWith("&")) {
            throw new IllegalStateException("not supported: the file " + name + ", whose environment variable " + which + " is " + value
                    + ": forcing the mapping with $ \"is supported only when mapping is to a file-name. It is not supported to a directory"
                    + " path list, pipes or to split index and data-names\" (2.3.5 of fhname, Object COBOL 4.1)");
        }
        return value;
    }

    /** As `mapping_value` of cobaltite-runtime: no pipe. */
    private static String mappingValue(String name, String element, String value) {
        String refused = "not supported: the file " + name + ", ";
        if (startsProcess(value)) {
            throw new IllegalStateException(refused + "whose environment variable for " + element + " sets up a pipe, " + value + ", which is not done"
                    + " here for Object COBOL 4.1: its page does not have it with several records or RECORDING MODE (2.3.6.1 of fhname), which are"
                    + " not looked at");
        }
        return value;
    }

    /**
     * As `object_cobol_mapped` of cobaltite-runtime: Object COBOL 4.1 (2.3, 2.3.1, 2.3.2, 2.3.5 of fhname): `$` first
     * forces the mapping by dd_, DD_ or $variable; otherwise the first element, by dd_ or DD_ with `.` written `_`, and
     * for ASSIGN TO EXTERNAL by $variable before variable; a value with `;` is a list. An external name is mapped by
     * what follows its final hyphen (2.3.2 of fhname).
     */
    private Mapped objectCobolMapped(String name, char separator) {
        String refused = "not supported: the file " + name + ", ";
        if (!name.isEmpty() && (name.charAt(0) == separator || name.charAt(0) == '-')) {
            return Mapped.one(asGiven(name));
        }
        if (name.startsWith("$")) {
            String bare = name.substring(1);
            if (bare.isEmpty() || bare.indexOf('/') >= 0 || bare.indexOf('\\') >= 0) {
                throw new IllegalStateException(refused + "with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $"
                        + " before a file name, as \"$file1\", which 2.3 takes as one element, and no page tells what $ before a separator or"
                        + " alone does");
            }
            String variable = bare.replace('.', '_');
            String which;
            String value;
            String lower = setVariable("dd_" + variable);
            String upper = setVariable("DD_" + variable);
            if (lower != null && upper != null && !lower.equals(upper)) {
                throw new IllegalStateException(refused + "as dd_" + variable + " and DD_" + variable + " are both set, to different paths,"
                        + " and Object COBOL 4.1 recognizes both without telling which wins (2.3 of fhname)");
            }
            if (lower != null) {
                which = "dd_" + variable;
                value = lower;
            } else if (upper != null) {
                which = "DD_" + variable;
                value = upper;
            } else {
                String dollar = "$" + variable;
                String seen = setVariable(dollar);
                if (seen != null) {
                    which = dollar;
                    value = seen;
                } else if (setVariable(variable) != null) {
                    throw new IllegalStateException(refused + "with $, as " + variable + " is set: 2.3.5 of fhname (Object COBOL 4.1) searches for"
                            + " the environment variable dd_" + variable + " then \"$" + variable + "\" and does not search for " + variable
                            + ", while later pages look for " + variable + " (HHFLCHNAME06, mgfile)");
                } else {
                    throw new MappingStatus("35");
                }
            }
            return Mapped.one(forcedValue(name, which, value));
        }
        boolean hyphen = mappedExternally && name.contains("-");
        String key = hyphen ? name.substring(name.lastIndexOf('-') + 1) : name;
        int at = key.indexOf(separator);
        String first = at < 0 ? key : key.substring(0, at);
        String rest = at < 0 ? null : key.substring(at + 1);
        String variable = first.replace('.', '_');
        String value = null;
        if (!variable.isEmpty() && !(key.charAt(0) >= '0' && key.charAt(0) <= '9')) {
            String lower = setVariable("dd_" + variable);
            String upper = setVariable("DD_" + variable);
            if (lower != null && upper != null && !lower.equals(upper)) {
                throw new IllegalStateException(refused + "as dd_" + variable + " and DD_" + variable + " are both set, to different paths,"
                        + " and Object COBOL 4.1 recognizes both without telling which wins (2.3 of fhname)");
            }
            value = lower != null ? lower : upper;
            if (value == null && hyphen) {
                value = setVariable("$" + variable);
            }
            if (value == null && mappedExternally) {
                value = setVariable(variable);
            }
        }
        if (value == null) {
            if (hyphen) {
                throw new IllegalStateException(refused + "assigned to EXTERNAL with a hyphen, and no variable of " + variable + " maps it: of"
                        + " such a name \"only the last element of the filename following the final hyphen is significant\" in Object COBOL"
                        + " 4.1 (2.3.2 of fhname), which does not tell which file is opened then");
            }
            return Mapped.one(asGiven(name));
        }
        value = mappingValue(name, first, value);
        boolean[] trailing = {false};
        java.util.List<String> entries = listedValues(name, first, value, trailing, true);
        String tail = rest == null ? null : asGiven(rest);
        java.util.function.UnaryOperator<String> withRest = entry -> tail == null ? entry : entry + separator + tail;
        if (entries.size() == 1 && !trailing[0]) {
            return Mapped.one(withRest.apply(entries.get(0)));
        }
        java.util.List<String> paths = entries.stream().map(withRest).toList();
        return new Mapped(paths, trailing[0] ? tail : null, false);
    }

    /**
     * As `object_cobol_mapped_older` of cobaltite-runtime: Object COBOL 4.1 as levels 1 to 9 have it (MFN-050 to
     * MFN-053): any `$` in a name refused, no list, and external names by the plain variable only.
     */
    private String objectCobolMappedOlder(String name, char separator) {
        String refused = "not supported: the file " + name + ", ";
        if (!name.isEmpty() && (name.charAt(0) == separator || name.charAt(0) == '-')) {
            return asGiven(name);
        }
        for (String element : name.split(java.util.regex.Pattern.quote(String.valueOf(separator)), -1)) {
            if (element.startsWith("$")) {
                throw new IllegalStateException(refused + "with $, of which the filename mapping of Object COBOL 4.1 tells nothing (2.3 of fhname)");
            }
        }
        boolean hyphen = mappedExternally && name.contains("-");
        String key = hyphen ? name.substring(name.lastIndexOf('-') + 1) : name;
        int at = key.indexOf(separator);
        String first = at < 0 ? key : key.substring(0, at);
        String variable = first.replace('.', '_');
        String value = null;
        if (!variable.isEmpty() && !(key.charAt(0) >= '0' && key.charAt(0) <= '9')) {
            String lower = setVariable("dd_" + variable);
            String upper = setVariable("DD_" + variable);
            if (lower != null && upper != null && !lower.equals(upper)) {
                throw new IllegalStateException(refused + "as dd_" + variable + " and DD_" + variable + " are both set, to different paths,"
                        + " and Object COBOL 4.1 recognizes both without telling which wins (2.3 of fhname)");
            }
            value = lower != null ? lower : upper;
            if (value == null && mappedExternally) {
                value = setVariable(variable);
            }
        }
        if (value == null) {
            if (hyphen) {
                throw new IllegalStateException(refused + "assigned to EXTERNAL with a hyphen, and no variable of " + variable + " maps it: of"
                        + " such a name \"only the last element of the filename following the final hyphen is significant\" in Object COBOL"
                        + " 4.1 (2.3.2 of fhname), which does not tell which file is opened then");
            }
            return asGiven(name);
        }
        if (value.contains(";")) {
            throw new IllegalStateException(refused + "whose environment variable for " + first + " has several paths, " + value + " (BKFHFHNAMES009)");
        }
        value = mappingValue(name, first, value);
        return at < 0 ? value : value + separator + asGiven(key.substring(at + 1));
    }

    /** As `mapped_by` of cobaltite-runtime. */
    private Mapped mappedBy(String name, char separator, Procedure procedure) {
        if (procedure.objectCobol()) {
            return mappingVersion == MappingVersion.Older
                    ? Mapped.one(objectCobolMappedOlder(name, separator))
                    : objectCobolMapped(name, separator);
        }
        String refused = "not supported: the file " + name + ", ";
        if (name.startsWith("$$")) {
            throw new IllegalStateException(refused + "whose name tells a Fileshare server with $$ (BKFHFHNAMEU002), which is not there");
        }
        String[] elements = name.split(java.util.regex.Pattern.quote(String.valueOf(separator)), -1);
        // As in cobaltite-runtime: the paths so far, the element with a list, and the name without it.
        java.util.List<StringBuilder> paths = new java.util.ArrayList<>(java.util.List.of(new StringBuilder()));
        String listed = null;
        StringBuilder unlisted = null;
        for (int i = 0; i < elements.length; i++) {
            String element = elements[i];
            boolean isLast = i + 1 == elements.length;
            String after = isLast ? "" : String.valueOf(separator);
            if (i > 0 && !procedure.everyElement()) {
                String part = asGiven(element) + after;
                paths.forEach(p -> p.append(part));
                if (unlisted != null) {
                    unlisted.append(part);
                }
                continue;
            }
            boolean dollar = element.startsWith("$");
            String bare = dollar ? element.substring(1) : element;
            String variable = procedure.periods() ? bare.replace('.', '_') : bare;
            String value = null;
            if (!bare.isEmpty()) {
                value = setVariable("dd_" + variable);
                if (value == null && procedure.upper()) {
                    value = setVariable("DD_" + variable);
                }
                if (value == null && (mappedExternally || dollar)) {
                    value = setVariable(variable);
                }
            }
            if (value != null && startsProcess(value)) {
                if (elements.length > 1 || dollar) {
                    throw new IllegalStateException(refused + "whose environment variable for " + bare + " sets up a pipe, " + value + ", for a name of"
                            + " several elements or with $: a pipe is only for a name of one element, whose mapping is not forced (2.3.6.1 of"
                            + " fhname, Object COBOL 4.1; BKFHFHNAMES012 does not tell of others)");
                }
                return Mapped.pipe(value);
            }
            if (value != null) {
                boolean[] trailing = {false};
                java.util.List<String> entries = listedValues(name, bare, value, trailing, false);
                if (entries.size() == 1 && !trailing[0]) {
                    String part = entries.get(0) + after;
                    paths.forEach(p -> p.append(part));
                    if (unlisted != null) {
                        unlisted.append(part);
                    }
                    continue;
                }
                if (listed != null) {
                    throw new IllegalStateException(refused + "whose environment variables for " + listed + " and " + element + " both have several"
                            + " paths: the page tells of a list for one element (BKFHFHNAMES009)");
                }
                listed = element;
                String before = paths.get(0).toString();
                if (trailing[0] && !isLast) {
                    unlisted = new StringBuilder(before);
                }
                paths.clear();
                for (String entry : entries) {
                    paths.add(new StringBuilder(before + entry + after));
                }
            } else if (dollar && !isLast) {
                // Left out with the separator after it; the last element stays, as "$file1" alone does (HHFLCHNAME06).
            } else {
                String part = asGiven(element) + after;
                paths.forEach(p -> p.append(part));
                if (unlisted != null) {
                    unlisted.append(part);
                }
            }
        }
        return new Mapped(paths.stream().map(StringBuilder::toString).toList(), unlisted == null ? null : unlisted.toString(), false);
    }

    /** As `assigned_path` of cobaltite-runtime. */
    private String place() throws NotAllocated {
        // A path of the description is the file, without mapping, devices or variables. Found each time, as `located`
        // of cobaltite run does, also for the message of a failed operation, which a file the description does not
        // place ends with the refusal instead.
        String at = Cobol.describedFile(assigned);
        if (at != null) {
            return at;
        }
        if (asWritten) {
            if (assigned.equals("stdin") || assigned.equals("stdout") || assigned.equals("stderr")) {
                throw new IllegalStateException("not supported: the file " + name + " is assigned to " + assigned + ", which is a standard file of the process (3021-3-602-50, p. 125) and not done yet");
            }
            return at(asGiven(assigned));
        }
        if (microFocus) {
            // As `later_path` of cobaltite-runtime: a path of a list, to which COBDATA does not apply here.
            Mapped mapped = microFocusMappedPlace();
            if (mapped.isPipe()) {
                // For messages, as the interpreter has it.
                return assigned;
            }
            String path = mapped.isList() ? listedPath(mapped) : mapped.paths().get(0);
            reservedCobdata();
            return at(mapped.isList() ? path : withCobdata(path));
        }
        if (!assigned.isEmpty() && assigned.chars().noneMatch(c -> c == '/' || c == '\\' || c == '=' || c == 0)) {
            String path = setVariable("DD_" + assigned);
            if (path != null && !path.isEmpty()) {
                return at(path);
            }
            String value = setVariable(assigned);
            if (value != null && !value.isEmpty()) {
                if (allocated == null) {
                    return at(value);
                }
                String allocatedPath = allocatedPath(value, allocated);
                if (allocatedPath == null) {
                    throw new NotAllocated(assigned);
                }
                return allocatedPath;
            }
        }
        return at(asGiven(assigned));
    }

    /** For messages: where the file is, or the name it is assigned to if that cannot be found out. */
    final String placeOrName() {
        try {
            return place();
        } catch (NotAllocated | MappingStatus e) {
            return assigned;
        }
    }

    /**
     * The path which the options in an environment variable allocate, as `allocation` of cobaltite-runtime (pp. 144-145
     * of SC27-8713-03): null if they are not valid, or are those of a data set of z/OS, which cannot be allocated here.
     */
    static String allocatedPath(String contents, Allocated kind) {
        String text = contents.replaceAll("^ +| +$", "");
        if (text.startsWith("PATH(")) {
            if (!text.endsWith(")")) {
                return null;
            }
            String path = text.substring(5, text.length() - 1);
            boolean isValid = kind != Allocated.VSAM && path.startsWith("/") && path.chars().noneMatch(c -> c == ' ' || c == '(' || c == ')');
            return isValid ? path : null;
        }
        // DSN: a data set, which is not here; only whether its options are valid would differ, and both give "98".
        return null;
    }

    /**
     * [MF] As `located` of `cobaltite_runtime::byte_files`: where the file is whose name a routine for byte-stream files gets, found as OPEN
     * finds it (`creating`: as OPEN OUTPUT); null for a device or a command. This one is no file but has the mapping.
     */
    final String placeOfRoutine(String bytes, boolean creating) {
        assigned = nameOfRoutine(bytes, "the name of a file which a routine gets");
        String at = Cobol.describedFile(assigned);
        if (at != null) {
            return at;
        }
        mode = creating ? OpenMode.OUTPUT : OpenMode.INPUT;
        Mapped mapped = microFocusMappedPlace();
        if (mapped.isPipe()) {
            return null;
        }
        String path = mapped.isList() ? listedPath(mapped) : mapped.paths().get(0);
        if (microFocusDevice(path, onWindows) != null) {
            return null;
        }
        reservedCobdata();
        return at(mapped.isList() ? path : withCobdata(path));
    }

    /**
     * [MF] The folder whose name a routine gets, without the mapping of file names; its bytes go to the system of UNIX as they are, as
     * `folder` of the interpreter has it.
     */
    final Path folderOfRoutine(String bytes) {
        String what = "the name of a folder which a routine gets";
        return Path.of(Cobol.toSystem(nameOfRoutine(bytes, what), bytes, what));
    }

    /**
     * [MF] The value of the environment variable which the name of a file begins with for CBL_LOCATE_FILE, in the bytes of the program, or
     * null, as `value_of_variable` of the interpreter: one which the program has set, or that of the description of the input or of this
     * computer.
     */
    final String variableOfRoutine(String bytes) {
        if (bytes.isEmpty()) {
            return null;
        }
        String what = "the name of an environment variable which a routine gets";
        String variable = nameOfRoutine(bytes, what);
        String own = Cobol.Environment.of(variable);
        if (own != null) {
            return own;
        }
        what = "the value of the environment variable " + variable;
        Cobol.describe();
        if (Cobol.describedFiles != null) {
            String value = Cobol.Environment.described(variable);
            return value == null ? null : Cobol.bytesIn(value, what, encoding);
        }
        String value = systemVariable(variable);
        if (value == null) {
            return null;
        }
        String made = Cobol.onWindows() ? Cobol.charsOfUtf8(value) : value.indexOf('\uFFFD') >= 0 ? null : Cobol.jvmBytes(value);
        if (made == null) {
            throw new IllegalStateException("not supported in Java: " + what + ", which a routine gets, has bytes which are no character of " + Cobol.jnu()
                    + ", in which the JVM reads it (run Java with a locale of the encoding of the value)");
        }
        return made;
    }

    private String nameOfRoutine(String bytes, String what) {
        String decoder = decoderOfRoutine(what);
        return Cobol.nameOf(bytes, decoder, encoding.length > 1 ? encoding[1] : decoder, what);
    }

    private String decoderOfRoutine(String what) {
        String decoder = encoding.length > 0 ? encoding[0] : "UTF-8";
        if (decoder.isEmpty()) {
            throw new IllegalStateException("not supported in Java: " + what + ", read in " + encoding[1] + " when the program runs:"
                    + " Cobol.nameOf reads only UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII");
        }
        return decoder;
    }

    /** [MF] Which of these bytes of a name start a character of the encoding of the source. */
    final boolean[] startsOf(String bytes) {
        return Cobol.characterStarts(bytes, decoderOfRoutine("a name of a file which a routine gets"));
    }

    /** Whether this file is open and is the one at `path`, as `is_open` of `one_path` of cobaltite-runtime. */
    final boolean isAt(Path path) {
        if (!isOpen() || openedAt == null) {
            return false;
        }
        try {
            return Files.isSameFile(openedAt, path);
        } catch (IOException e) {
            return openedAt.toAbsolutePath().normalize().equals(path.toAbsolutePath().normalize());
        }
    }

    /** Closes it, and gives the status. */
    String closing() {
        if (!isOpen()) {
            return "42";
        }
        if (process != null) {
            return closingPipe();
        }
        String result = "00";
        try {
            if (output != null) {
                if (isInLine) {
                    output.write('\n');
                }
                output.close();
            } else {
                if (input != null) {
                    input.close();
                }
                if (both != null) {
                    both.close();
                }
            }
        } catch (IOException e) {
            result = statusOf(e, openedAt, 1);
            if (output != null) {
                warnUnwritten(e.getMessage());
            }
        }
        input = null;
        output = null;
        outputChannel = null;
        both = null;
        isMissing = false;
        isUncreated = false;
        writesWithOthers = false;
        inputChannel = null;
        // CLOSE frees them (BKFHFHSHAFS008).
        freeAll();
        publishFreed();
        if (member != null) {
            together.runs.remove(member.runs);
        }
        together = new Together();
        replacedBefore = 0;
        recordAt = -1;
        OPEN.remove(this);
        freeForRuns();
        return result;
    }

    /**
     * A lock of the operating system on a file beside the data, as `run_lock` of cobaltite-runtime, which tells why it is so: the
     * same files and the same locks, so that runs of both keep each other away.
     */
    static final class RunLock {
        private static final int TRIES = 20;
        private static final long PAUSE = 10;
        /**
         * Those of this run. On UNIX the system frees all locks which a process has on a file when it closes the file once, so
         * a file with a lock is never opened a second time.
         */
        private static final Map<Path, RunLock> TAKEN = new HashMap<>();

        private final Path path;
        private final FileChannel channel;
        private FileLock lock;
        private int users = 1;
        /** How many files of this run need it for this run alone, see {@link #giveAlone}. */
        private int alone;

        private RunLock(Path path, FileChannel channel) {
            this.path = path;
            this.channel = channel;
        }

        /** As `beside` there. */
        static Path beside(Path path, String suffix) {
            Path real = resolved(path);
            return real.resolveSibling(real.getFileName() + suffix);
        }

        /** As `number_of_linked` there: the device and the number of a file with other names, hard links; null for one without, and on Windows. */
        static long[] numberOfLinked(Path path) {
            try {
                java.util.Map<String, Object> is = Files.readAttributes(path, "unix:nlink,dev,ino,isRegularFile");
                boolean isLinked = (Boolean) is.get("isRegularFile") && ((Number) is.get("nlink")).longValue() > 1;
                return isLinked ? new long[] {((Number) is.get("dev")).longValue(), ((Number) is.get("ino")).longValue()} : null;
            } catch (IOException | java.lang.UnsupportedOperationException | IllegalArgumentException e) {
                return null;
            }
        }

        /** The bytes of an absolute path on UNIX, also of a name which is no text in the encoding of the system. */
        static byte[] bytesOf(Path path) {
            String text = path.toUri().getRawPath();
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            for (int i = 0; i < text.length(); i++) {
                boolean isCoded = text.charAt(i) == '%';
                out.write(isCoded ? Integer.parseInt(text.substring(i + 1, i + 3), 16) : text.charAt(i));
                i += isCoded ? 2 : 0;
            }
            return out.toByteArray();
        }

        static Path ofBytes(byte[] path) {
            StringBuilder text = new StringBuilder("file://");
            for (byte b : path) {
                text.append(b == '/' ? "/" : String.format("%%%02X", b & 0xff));
            }
            return Path.of(java.net.URI.create(text.toString()));
        }

        /** As `resolved` there: without symbolic links, whether the file is there yet or not. */
        static Path resolved(Path path) {
            for (int i = 0; i < 40; i++) {
                try {
                    path = path.toRealPath();
                    break;
                } catch (IOException e) {
                    // It is not there yet, or a link to what is not there.
                }
                try {
                    path = path.resolveSibling(Files.readSymbolicLink(path));
                    continue;
                } catch (IOException | java.lang.UnsupportedOperationException e) {
                    // It is no link.
                }
                try {
                    path = path.toAbsolutePath().getParent().toRealPath().resolve(path.getFileName());
                } catch (IOException e) {
                    // The folder is not there either.
                }
                break;
            }
            return path;
        }

        /** The one which this run has already, or null. */
        static RunLock ofThisRun(Path path) {
            return TAKEN.get(path);
        }

        /** As `take` there; null if another run has it. */
        static RunLock take(Path path, boolean isExclusive, int tries) throws IOException {
            for (int tried = 1; ; tried++) {
                boolean isLast = tried >= tries;
                FileChannel channel = null;
                try {
                    channel = opened(path);
                } catch (AccessDeniedException | FileAlreadyExistsException e) {
                    // It can be another one in a moment, unless the folder is closed to this run.
                    if (isLast || !isPassing(path, e)) {
                        throw e;
                    }
                }
                if (channel != null) {
                    RunLock taken = new RunLock(path, channel);
                    boolean isTaken = false;
                    try {
                        boolean isLocked = taken.lock(isExclusive);
                        if (isLocked && channel.size() == 0) {
                            isTaken = true;
                            TAKEN.put(path, taken);
                            return taken;
                        } else if (!isLocked && (isExclusive || isLast)) {
                            return null;
                        } else if (isLocked && isLast) {
                            throw new IOException("the file is not empty, so it is not one of these locks");
                        }
                        // It was removed after it was opened here.
                    } finally {
                        if (!isTaken) {
                            channel.close();
                        }
                    }
                }
                pause();
            }
        }

        /** As `wait` there: the lock for this run alone; null if another one still has it after so many times. */
        static RunLock waitFor(Path path, int tries) throws IOException {
            for (int tried = 1; tried <= tries; tried++) {
                RunLock alone = take(path, true, TRIES);
                if (alone != null) {
                    return alone;
                }
                if (tried < tries) {
                    pause();
                }
            }
            return null;
        }

        /** As `is_free` there: one who has it for a moment only is waited for. */
        static boolean isFree(Path path, int tries) throws IOException {
            RunLock alone = waitFor(path, tries);
            if (alone != null) {
                alone.free();
            }
            return alone != null;
        }

        /** As `opened` there tells it: a file which is there is let to others in a moment; one which cannot be made is not, but on Windows. */
        private static boolean isPassing(Path path, FileSystemException e) {
            return e instanceof FileAlreadyExistsException || File.separatorChar == '\\' || Files.exists(path);
        }

        static void pause() {
            pause(PAUSE);
        }

        static void pause(long time) {
            try {
                Thread.sleep(time);
            } catch (java.lang.InterruptedException e) {
                Thread.currentThread().interrupt();
            }
        }

        /** The file, made if it is not there. */
        private static FileChannel opened(Path path) throws IOException {
            try {
                return FileChannel.open(path, StandardOpenOption.READ, StandardOpenOption.WRITE);
            } catch (NoSuchFileException e) {
                // It is made.
            }
            FileChannel made = FileChannel.open(path, StandardOpenOption.READ, StandardOpenOption.WRITE, StandardOpenOption.CREATE_NEW);
            try {
                // The other users of the data have to lock it too, and there is nothing in it.
                Files.setPosixFilePermissions(path, PosixFilePermissions.fromString("rw-rw-rw-"));
            } catch (IOException | java.lang.UnsupportedOperationException e) {
                // Windows has none, or another run has removed the file.
            }
            return made;
        }

        /** A lock which is there is given back first, as Java has only one for a place. */
        private boolean lock(boolean isExclusive) throws IOException {
            giveBack();
            try {
                lock = channel.tryLock(0, Long.MAX_VALUE, !isExclusive);
            } catch (OverlappingFileLockException e) {
                lock = null;
            }
            return lock != null;
        }

        /** As `is_held` there: whether it still has a lock. */
        boolean isHeld() {
            return lock != null;
        }

        /**
         * As `strengthen` there: makes it one for this run alone, if no other one has it. Another run can come between, and even
         * remove the file, whose lock is worth nothing then.
         */
        boolean strengthen() throws IOException {
            if (lock == null) {
                // It was lost, and is not had again: another run can have changed the file, and what this run read under the lock is old.
                return false;
            }
            if (!lock.isShared()) {
                return true;
            }
            if (lock(true) && channel.size() == 0) {
                return true;
            }
            if (!lock(false) || channel.size() != 0) {
                giveBack();
            }
            return false;
        }

        /** A file of the run needs it for this run alone. */
        void needAlone() {
            alone++;
        }

        /**
         * That file is closed, or its OPEN failed: with the last one the others of the run, which only read, let readers of other runs in again, as `Alone` there. Another run can
         * come between and keep it, as Java has to give the lock back first. Who only reads goes on with the records which it has, and the run does not open the file again before that
         * one is closed ({@link #strengthen}), so nothing is written from them.
         */
        void giveAlone() {
            // The file itself is among the users still.
            if (--alone > 0 || users < 2) {
                return;
            }
            weaken();
        }

        /**
         * As `is_with_others` there: whether another run has this lock too, one together with others. With the gate, as it is free for a moment.
         */
        boolean isWithOthers(int tries) {
            if (lock != null && !lock.isShared()) {
                return false;
            }
            try {
                for (int tried = 1; lock != null && tried <= tries; tried++) {
                    if (strengthen()) {
                        weaken();
                        return false;
                    }
                    if (tried < tries) {
                        pause();
                    }
                }
            } catch (IOException e) {
                // It cannot be asked for: another one can have it.
            }
            return true;
        }

        private void weaken() {
            if (lock == null || lock.isShared()) {
                return;
            }
            try {
                for (int tried = 1; tried <= TRIES; tried++) {
                    if (lock(false)) {
                        if (channel.size() != 0) {
                            giveBack();
                        }
                        return;
                    }
                    pause();
                }
            } catch (IOException e) {
                // It has none any more.
            }
        }

        private void giveBack() throws IOException {
            if (lock != null) {
                lock.release();
                lock = null;
            }
        }

        RunLock another() {
            users++;
            return this;
        }

        /** Gives it back; the last one who has it removes the file, as `drop` there. */
        void free() {
            if (--users > 0) {
                return;
            }
            TAKEN.remove(path);
            try (channel) {
                boolean isAlone = lock != null && !lock.isShared() || lock(true);
                if (isAlone && channel.size() == 0) {
                    Files.delete(path);
                    channel.write(ByteBuffer.wrap(new byte[] {'x'}));
                }
            } catch (IOException e) {
                // An empty file stays, without a lock.
            }
        }
    }

    /**
     * What separate runs which have one file open together tell each other, as `run_records` of cobaltite-runtime, which tells how: the same
     * file beside the data with the same bytes. The sets of doubts of a record are bits here, bit 0 for a certain lock.
     */
    static final class RunRecords {
        private static final int TRIES = 100;
        private static final byte[] MAGIC = "cobrec1\n".getBytes(StandardCharsets.US_ASCII);
        /** What it begins with when it has entries of a relative or indexed file: version 2 of this format. */
        static final byte[] HEADER = "cobrec2\n".getBytes(StandardCharsets.US_ASCII);
        /** How all versions of it begin. */
        private static final byte[] FAMILY = "cobrec".getBytes(StandardCharsets.US_ASCII);
        /** The kinds of an entry. */
        static final int WRITE = 1;
        static final int REWRITE = 2;
        static final int DELETE = 3;
        private static final long BASE = 1L << 60;
        private static final long GATE = BASE;
        /** By which {@link #isTheOpenOne} finds which file has the name. No other run asks for it. */
        private static final long WHICH = BASE + 1;
        /** What the name of the data file gets. */
        private static final String SUFFIX = ".cobaltite-records";
        private static final long AREA = 1L << 20;
        private static final long LAYOUTS = BASE + (1L << 56);
        private static final long LAYOUT = 1L << 16;
        private static final long LAYOUTS_END = LAYOUTS + (LAYOUT << 34);
        private static final long RECORDS = BASE + (1L << 59);
        private static final long SPAN = 1024;
        private static final long SLOTS = 128;
        private static final long LAST_RECORD = (1L << 49) - 1;

        /** What a run tells of a file which it has open, in the order of `Area` there. */
        enum Area {
            OPEN, REPLACES, LOCKS, UNKNOWN, DIFFERS, BLIND;

            private long first() {
                return BASE + (ordinal() + 1) * AREA;
            }
        }

        /** Those of this run: one channel for each path, as {@link RunLock} has it. */
        private static final Map<Path, RunRecords> JOINED = new HashMap<>();

        private final Path path;
        final FileChannel channel;
        private int depth;
        private boolean isAlone;
        private FileLock gate;
        /** The bytes which this run holds. */
        private final TreeMap<Long, FileLock> bytes = new TreeMap<>();
        /** The areas in which this run is, by their first bytes: the byte which it has, and for how many files. */
        private final Map<Long, long[]> areas = new HashMap<>();
        /** The locks on records: for each the byte of each set of doubts, or 0. */
        private final TreeMap<Long, long[]> records = new TreeMap<>();
        private int members;
        private int time;
        /** What keeps the changes of the runs and reads them here, see {@link #hold}. */
        private int holders;
        /** Other channels on the same file, see {@link #adopt}. */
        private final List<FileChannel> adopted = new ArrayList<>();

        /** Which file the channel has, as the system tells it; null if it does not, as on Windows: then {@link #isTheOpenOne} finds it. */
        private Object file;

        private RunRecords(Path path, FileChannel channel) {
            this.path = path;
            this.channel = channel;
        }

        private static Object fileAt(Path path) {
            try {
                return Files.readAttributes(path, BasicFileAttributes.class).fileKey();
            } catch (IOException e) {
                return null;
            }
        }

        /**
         * That of this run for `path`, or null. One which only {@link #hold} keeps, without a member, can be one which the last run that had the file open has
         * removed: who comes then joins the file which has the name now.
         */
        private static RunRecords ofThisRun(Path path) {
            RunRecords own = JOINED.get(path);
            return own == null || own.isRemoved() ? null : own;
        }

        private boolean isRemoved() {
            if (members > 0) {
                return false;
            }
            try {
                byte[] start = start();
                if (isMarked(start) || !Files.exists(path)) {
                    return true;
                }
                // If it is not known, opening it again tells why it cannot be used.
                return !Boolean.TRUE.equals(isAtItsPlace());
            } catch (IOException e) {
                return true;
            }
        }

        /** As `is_removed` there. With the gate. */
        boolean wasRemoved() throws IOException {
            return isMarked(start());
        }

        /** Whether a file of this run which others can change beside it is open. */
        boolean isUser() {
            return members > 0;
        }

        /** Which time it is that this run is a user: it grows when it becomes one. There each time has a `RunRecords` of its own. */
        int time() {
            return time;
        }

        /** As `is_at_its_place` there: null if no file is there or it is not known. */
        Boolean isAtItsPlace() {
            if (file == null) {
                return isTheOpenOne();
            }
            Object there = fileAt(path);
            return there == null ? null : there.equals(file);
        }

        /**
         * Whether the file at `path` is the one which the channel has, where the system gives files no number: the JVM knows all its locks on a file, also
         * those of another channel, and refuses a second one on the same byte. The time at which a file was made does not tell it, as Windows gives a new
         * file that of one with the same name which was removed shortly before. Null if no file is there or it is not known.
         */
        private Boolean isTheOpenOne() {
            // Both are shared, so another run which asks at the same time does not come between.
            try (FileLock ours = channel.tryLock(WHICH, 1, true)) {
                Boolean isOne = ours == null ? null : hasOurLock(path);
                String name = path.getFileName().toString();
                // A drive of a network can give all files one number: then the data file is the same one too, and nothing is known.
                boolean isWorthless = Boolean.TRUE.equals(isOne) && name.endsWith(SUFFIX)
                        && Boolean.TRUE.equals(hasOurLock(path.resolveSibling(name.substring(0, name.length() - SUFFIX.length()))));
                return isWorthless ? null : isOne;
            } catch (IOException | OverlappingFileLockException e) {
                return null;
            }
        }

        /** Whether the lock on the byte {@link #WHICH} is one on the file `at`; null if that cannot be opened. */
        private Boolean hasOurLock(Path at) throws IOException {
            FileChannel there;
            try {
                there = FileChannel.open(at, StandardOpenOption.READ);
            } catch (IOException e) {
                return null;
            }
            try (FileLock theirs = there.tryLock(WHICH, 1, true)) {
                return theirs == null ? null : false;
            } catch (OverlappingFileLockException e) {
                return true;
            } finally {
                if (File.separatorChar == '\\') {
                    there.close();
                } else {
                    // On UNIX the locks of this run on the file would go with it.
                    adopted.add(there);
                }
            }
        }

        private static boolean isMarked(byte[] start) {
            return start.length > 0 && start[0] == 'x';
        }

        /** As `is_saved` there. */
        static boolean isSaved(FileChannel channel, long at, long[] now) {
            try {
                return isMarked(readStart(channel)) || Arrays.equals(savedState(channel), now) || isCut(channel, at);
            } catch (IOException e) {
                return false;
            }
        }

        /** As `saved_state` there: null if there is none. */
        static long[] savedState(FileChannel channel) {
            try {
                Header header = readHeader(channel);
                return header == null || header.b[0] == 0 && header.b[1] == 0 ? null : header.b;
            } catch (IOException e) {
                return null;
            }
        }

        /** As `is_cut` there. */
        static boolean isCut(FileChannel channel, long at) throws IOException {
            return channel.size() < at;
        }

        /** While this is there the run has the gate. */
        final class Turn implements AutoCloseable {
            final RunRecords runs = RunRecords.this;

            @Override
            public void close() {
                if (--depth > 0) {
                    return;
                }
                release(gate);
                gate = null;
                closeIfUnused();
            }
        }

        /**
         * As one more `Rc` there: the file stays open until {@link #letGo}, also after the last member left. A file of the run which joins the records of
         * another one, but which no other run can have open, is no member, and can be the last of the two which is closed.
         */
        void hold() {
            holders++;
        }

        void letGo() {
            holders--;
            closeIfUnused();
        }

        /** This channel on the same file is closed with that one: on UNIX all locks of the process on a file go when any channel on it is closed. */
        void adopt(FileChannel other) {
            adopted.add(other);
        }

        private void closeIfUnused() {
            if (depth > 0 || members > 0 || holders > 0) {
                return;
            }
            JOINED.remove(path, this);
            adopted.add(channel);
            for (FileChannel one : adopted) {
                try {
                    one.close();
                } catch (IOException e) {
                    // The system frees what is left at the end of the run.
                }
            }
        }

        /** A file of the run which is open: what it told goes with it. */
        final class Member {
            final RunRecords runs = RunRecords.this;
            private final Set<Long> entered = new HashSet<>();

            void enter(Area area) throws IOException {
                enter(area.first(), AREA);
            }

            void enterLayout(long layout) throws IOException {
                enter(LAYOUTS + layout * LAYOUT, LAYOUT);
            }

            private void enter(long first, long count) throws IOException {
                if (!entered.contains(first)) {
                    RunRecords.this.enter(first, count);
                    entered.add(first);
                }
            }

            /** As `drop` there: the last run which leaves removes the file. */
            void leave() {
                try (Turn turn = turn(true)) {
                    for (long first : entered) {
                        turn.runs.leave(first);
                    }
                    entered.clear();
                    members--;
                    if (members == 0 && !others(Area.OPEN) && isOurs(start())) {
                        Files.delete(path);
                        // Who holds this one still has the removed file; the next OPEN makes another one.
                        JOINED.remove(path, runs);
                        channel.write(ByteBuffer.wrap(new byte[] {'x'}), 0);
                    }
                } catch (IOException e) {
                    // Without the gate the bytes go when the run ends, and the file stays.
                }
            }
        }

        /** As `join` there, also if this run has it already: with the gate for this run alone. */
        static Turn join(Path path) throws IOException {
            for (int tried = 1; ; tried++) {
                boolean isLast = tried >= TRIES;
                RunRecords own = ofThisRun(path);
                if (own != null) {
                    Turn turn = own.turn(true);
                    if (!own.isRemoved()) {
                        return turn;
                    }
                    // It was removed while this run waited for the gate.
                    turn.close();
                }
                FileChannel channel = null;
                try {
                    channel = RunLock.opened(path);
                } catch (AccessDeniedException | FileAlreadyExistsException e) {
                    if (isLast || !RunLock.isPassing(path, e)) {
                        throw e;
                    }
                }
                if (channel != null) {
                    RunRecords runs = new RunRecords(path, channel);
                    boolean isJoined = false;
                    try {
                        Turn turn = runs.turn(true);
                        byte[] start = runs.start();
                        if (isOurs(start) || isHeader(start) && readHeader(channel) != null) {
                            isJoined = true;
                            runs.file = fileAt(path);
                            JOINED.put(path, runs);
                            return turn;
                        }
                        if (start[0] != 'x' || isLast) {
                            throw new IOException("the file is not one of these files with locks");
                        }
                        // It was removed after it was opened here.
                    } finally {
                        if (!isJoined) {
                            channel.close();
                        }
                    }
                }
                RunLock.pause(RunLock.PAUSE);
            }
        }

        Path path() {
            return path;
        }

        private byte[] start() throws IOException {
            return start(channel);
        }

        private static byte[] start(FileChannel channel) throws IOException {
            ByteBuffer start = ByteBuffer.allocate(8);
            return Arrays.copyOf(start.array(), Math.max(channel.read(start, 0), 0));
        }

        /** As `is_ours` there: nothing, or a part of how it begins, is as a new one. */
        private static boolean isOurs(byte[] start) {
            return Arrays.equals(start, Arrays.copyOf(MAGIC, start.length));
        }

        private static boolean isHeader(byte[] start) {
            return Arrays.equals(start, HEADER);
        }

        /** In the byte of a key which tells whether it has duplicates: it has SUPPRESS, whose character is the next byte. */
        static final int SPARSE = 2;
        /** The same: it is a split key, whose further parts follow, their number in 4 bytes, and the start and the end of each. */
        static final int SPLIT = 4;
        /** As `MOST_PARTS` there. */
        static final int MOST_PARTS = 4096;

        /** How a relative or indexed file describes its records, as the header of a side file with entries keeps it. */
        static final class Description {
            final int kind;
            final long largest;
            final long[] starts, ends;
            final boolean[] duplicates;
            /** For each key the character of SUPPRESS, or -1. */
            final int[] sparse;
            /** For each key the start and the end of each further part of a split key, one after the other. */
            final long[][] more;

            Description(int kind, long largest, long[] starts, long[] ends, boolean[] duplicates, int[] sparse) {
                this(kind, largest, starts, ends, duplicates, sparse, new long[starts.length][0]);
            }

            Description(int kind, long largest, long[] starts, long[] ends, boolean[] duplicates, int[] sparse, long[][] more) {
                this.more = more;
                this.kind = kind;
                this.largest = largest;
                this.starts = starts;
                this.ends = ends;
                this.duplicates = duplicates;
                this.sparse = sparse;
            }

            /** How many bytes {@link #bytes} has. */
            int length() {
                return 13 + 17 * starts.length + (int) Arrays.stream(sparse).filter(c -> c >= 0).count()
                        + Arrays.stream(more).mapToInt(parts -> parts.length == 0 ? 0 : 4 + 8 * parts.length).sum();
            }

            /** Whether some key has several parts. */
            boolean isSplit() {
                return Arrays.stream(more).anyMatch(parts -> parts.length > 0);
            }

            /** Whether some key has SUPPRESS. */
            boolean isSparse() {
                return Arrays.stream(sparse).anyMatch(c -> c >= 0);
            }

            byte[] bytes() {
                ByteBuffer out = ByteBuffer.allocate(length());
                out.put((byte) kind).putLong(largest).putInt(starts.length);
                for (int i = 0; i < starts.length; i++) {
                    out.putLong(starts[i]).putLong(ends[i]).put((byte) ((duplicates[i] ? 1 : 0) | (sparse[i] >= 0 ? SPARSE : 0) | (more[i].length > 0 ? SPLIT : 0)));
                    if (sparse[i] >= 0) {
                        out.put((byte) sparse[i]);
                    }
                    if (more[i].length > 0) {
                        out.putInt(more[i].length / 2);
                        Arrays.stream(more[i]).forEach(out::putLong);
                    }
                }
                return out.array();
            }

            long number() {
                return sum(bytes()) & ((1L << 34) - 1);
            }

            boolean same(Description other) {
                return other != null && Arrays.equals(bytes(), other.bytes());
            }
        }

        /** A change of a relative or indexed file, in the side file. */
        static final class Entry {
            final int kind;
            final long number, length;
            final byte[] record;

            Entry(int kind, long number, long length, byte[] record) {
                this.kind = kind;
                this.number = number;
                this.length = length;
                this.record = record;
            }

            byte[] bytes() {
                ByteBuffer out = ByteBuffer.allocate(21 + record.length);
                out.put((byte) kind).putLong(number).putLong(length).putInt(record.length).put(record);
                byte[] first = out.array();
                ByteBuffer all = ByteBuffer.allocate(first.length + 8);
                all.put(first).putLong(sum(first));
                return all.array();
            }
        }

        /** The description, the state of the data file when the entries began, and its state after they were applied (0, 0 if not written yet). */
        static final class Header {
            final Description desc;
            final long[] a, b;

            Header(Description desc, long[] a, long[] b) {
                this.desc = desc;
                this.a = a;
                this.b = b;
            }
        }

        /** What {@link #readEntries} gives: the good entries, where they end, and whether a half entry at the end was cut off. */
        static final class Entries {
            final List<Entry> list = new ArrayList<>();
            long end;
            boolean cut;
        }

        /** What the side file of a relative or indexed file tells of the data beside it, which every dialect looks at before OPEN. */
        enum SideState { CURRENT, PENDING, LATER, DIFFERS, BROKEN }

        /** Checksum of bytes: FNV-1a with 64 bits; Rust has the same. */
        static long sum(byte[] bytes) {
            long h = 0xcbf29ce484222325L;
            for (byte b : bytes) {
                h ^= (b & 255);
                h *= 0x00000100000001b3L;
            }
            return h;
        }

        static long entriesAt(Description desc) {
            return 16L + desc.length() + 32;
        }

        private static byte[] readAt(FileChannel ch, long at, int count) throws IOException {
            ByteBuffer buf = ByteBuffer.allocate(count);
            long position = at;
            while (buf.hasRemaining()) {
                int read = ch.read(buf, position);
                if (read <= 0) {
                    break;
                }
                position += read;
            }
            return Arrays.copyOf(buf.array(), buf.position());
        }

        private static void writeAt(FileChannel ch, long at, byte[] bytes) throws IOException {
            ByteBuffer buf = ByteBuffer.wrap(bytes);
            long position = at;
            while (buf.hasRemaining()) {
                int written = ch.write(buf, position);
                if (written <= 0) {
                    throw new IOException("cannot write");
                }
                position += written;
            }
        }

        static byte[] readStart(FileChannel ch) throws IOException {
            return readAt(ch, 0, 8);
        }

        private static IOException notTheFormat() {
            return new IOException("the changes beside the file are not one of these");
        }

        static Header readHeader(FileChannel ch) throws IOException {
            if (!isHeader(readStart(ch))) {
                return null;
            }
            byte[] first = readAt(ch, 16, 13);
            if (first.length != 13) {
                throw notTheFormat();
            }
            ByteBuffer buf = ByteBuffer.wrap(first);
            int kind = buf.get();
            long largest = buf.getLong();
            int count = buf.getInt();
            if (count < 0 || count > 1024) {
                throw notTheFormat();
            }
            // The longest there can be without split keys: a key with SUPPRESS has one byte more. What is behind it can be entries or nothing.
            Header header = headerIn(kind, largest, count, readAt(ch, 29, 18 * count + 32));
            header = header != null ? header : headerIn(kind, largest, count, readAt(ch, 29, 1 << 20));
            if (header == null) {
                throw notTheFormat();
            }
            return header;
        }

        /** Null if these bytes, which are after the number of the keys, are no description and states. */
        private static Header headerIn(int kind, long largest, int count, byte[] rest) {
            ByteBuffer all = ByteBuffer.wrap(rest);
            long[][] more = new long[count][0];
            long[] starts = new long[count], ends = new long[count];
            boolean[] duplicates = new boolean[count];
            int[] sparse = new int[count];
            for (int i = 0; i < count; i++) {
                if (all.remaining() < 18) {
                    return null;
                }
                starts[i] = all.getLong();
                ends[i] = all.getLong();
                int how = all.get();
                duplicates[i] = (how & ~(SPARSE | SPLIT)) != 0;
                sparse[i] = (how & SPARSE) != 0 ? all.get() & 255 : -1;
                if ((how & SPLIT) != 0) {
                    int parts = all.remaining() < 4 ? 0 : all.getInt();
                    if (parts <= 0 || parts > MOST_PARTS || all.remaining() < 16 * parts) {
                        return null;
                    }
                    more[i] = new long[2 * parts];
                    Arrays.setAll(more[i], n -> all.getLong());
                }
            }
            if (all.remaining() < 32) {
                return null;
            }
            long[] a = {all.getLong(), all.getLong()};
            long[] b = {all.getLong(), all.getLong()};
            return new Header(new Description(kind, largest, starts, ends, duplicates, sparse, more), a, b);
        }

        static void writeHeader(FileChannel ch, Header header) throws IOException {
            byte[] desc = header.desc.bytes();
            ByteBuffer out = ByteBuffer.allocate(desc.length + 32);
            out.put(desc).putLong(header.a[0]).putLong(header.a[1]).putLong(header.b[0]).putLong(header.b[1]);
            writeAt(ch, 16, out.array());
        }

        static void writeVersion2(FileChannel ch) throws IOException {
            writeAt(ch, 0, HEADER);
        }

        static Entries readEntries(FileChannel ch, long from, long largest) throws IOException {
            long length = ch.size();
            if (length < from) {
                throw notTheFormat();
            }
            Entries out = new Entries();
            long at = from;
            while (at < length) {
                long remaining = length - at;
                if (remaining < 29) {
                    out.end = at;
                    out.cut = true;
                    return out;
                }
                byte[] head = readAt(ch, at, 21);
                if (head.length != 21) {
                    out.end = at;
                    out.cut = true;
                    return out;
                }
                ByteBuffer buf = ByteBuffer.wrap(head);
                int kind = buf.get();
                long number = buf.getLong();
                long entryLength = buf.getLong();
                long size = buf.getInt() & 0xFFFFFFFFL;
                if ((kind != WRITE && kind != REWRITE && kind != DELETE) || kind == DELETE && (size != 0 || entryLength != 0) || size > largest) {
                    throw notTheFormat();
                }
                long total = 29 + size;
                if (remaining < total) {
                    out.end = at;
                    out.cut = true;
                    return out;
                }
                byte[] record = readAt(ch, at + 21, (int) size);
                byte[] checkBytes = readAt(ch, at + 21 + size, 8);
                long check = checkBytes.length == 8 ? ByteBuffer.wrap(checkBytes).getLong() : 0;
                ByteBuffer hashed = ByteBuffer.allocate(21 + (int) size);
                hashed.put(head).put(record);
                if (checkBytes.length != 8 || sum(hashed.array()) != check) {
                    // A full entry with a bad checksum is not a half one at the end.
                    throw notTheFormat();
                }
                out.list.add(new Entry(kind, number, entryLength, record));
                at += total;
            }
            out.end = at;
            return out;
        }

        static long appendEntry(FileChannel ch, long at, Entry entry) throws IOException {
            byte[] bytes = entry.bytes();
            writeAt(ch, at, bytes);
            long end = at + bytes.length;
            ch.truncate(end);
            return end;
        }

        static void cut(FileChannel ch, long at) throws IOException {
            ch.truncate(at);
        }

        /**
         * As `begin_again` there: no entries, and a header which tells the state `now` of a data file which has the changes already. The entries go
         * first: a run which stops between the two leaves the old header, by which the data file has the changes. The other way round the next OPEN
         * would apply the entries once more.
         */
        static void beginAgain(FileChannel ch, Description desc, long[] now) throws IOException {
            cut(ch, entriesAt(desc));
            writeHeader(ch, new Header(desc, now, new long[] {0, 0}));
        }

        static void syncData(FileChannel ch) throws IOException {
            ch.force(true);
        }

        static void markRemoved(FileChannel ch) throws IOException {
            writeAt(ch, 0, new byte[] {'x'});
        }

        /** As `unreadable` there: why the file, which is there, cannot be read; null if it can, or if none is there. */
        static String unreadable(Path path) {
            if (ofThisRun(path) != null) {
                return null;
            }
            for (int tried = 1;; tried++) {
                // A pipe would wait for one who writes.
                if (!Files.isRegularFile(path)) {
                    return null;
                }
                try (FileChannel channel = FileChannel.open(path)) {
                    readStart(channel);
                    return null;
                } catch (NoSuchFileException e) {
                    return null;
                } catch (IOException e) {
                    // Windows does not open a file which its last user has removed while another run still has it.
                    if (File.separatorChar == '/' || tried >= RunLock.TRIES) {
                        return e.toString();
                    }
                }
                RunLock.pause(RunLock.PAUSE);
            }
        }

        /** As `is_foreign` there: whether the file is there and is none of these. */
        static boolean isForeign(Path path) {
            if (ofThisRun(path) != null || !Files.isRegularFile(path)) {
                return false;
            }
            try (FileChannel channel = FileChannel.open(path)) {
                byte[] start = readStart(channel);
                return !isOurs(start) && !startsWith(start, FAMILY);
            } catch (IOException e) {
                return false;
            }
        }

        /** As `side_state` there: what the side file says of the data beside it. A joined file is read by its own channel, as a close of any other drops the locks of the process on it. */
        static SideState sideState(Path side, Path data) {
            try {
                if (!Files.isRegularFile(side)) {
                    return SideState.CURRENT;
                }
                RunRecords own = ofThisRun(side);
                FileChannel open = own != null ? own.channel : null;
                if (open != null) {
                    return sideState(open, data);
                }
                try (FileChannel ch = FileChannel.open(side)) {
                    return sideState(ch, data);
                }
            } catch (IOException e) {
                return SideState.CURRENT;
            }
        }

        private static SideState sideState(FileChannel ch, Path data) throws IOException {
            byte[] start = readStart(ch);
            if (start.length == 0 || isOurs(start) || !startsWith(start, FAMILY)) {
                return SideState.CURRENT;
            }
            if (!isHeader(start)) {
                return SideState.LATER;
            }
            Header header;
            try {
                header = readHeader(ch);
            } catch (IOException e) {
                return SideState.LATER;
            }
            if (header == null) {
                return SideState.LATER;
            }
            long[] state = null;
            try {
                byte[] bytes = Files.readAllBytes(data);
                state = new long[] {bytes.length, sum(bytes)};
            } catch (IOException e) {
                // The data file is not there.
            }
            if (!isZero(header.b) && Arrays.equals(state, header.b)) {
                return SideState.CURRENT;
            }
            if (!Arrays.equals(state, header.a)) {
                return SideState.DIFFERS;
            }
            try {
                Entries entries = readEntries(ch, entriesAt(header.desc), header.desc.largest);
                return entries.list.isEmpty() ? SideState.CURRENT : SideState.PENDING;
            } catch (IOException e) {
                return SideState.BROKEN;
            }
        }

        /** As `is_side_file` there: one of these, of any version, and not something of others which has the name. */
        static boolean isSideFile(Path side) {
            if (!Files.isRegularFile(side)) {
                return false;
            }
            try (FileChannel ch = FileChannel.open(side)) {
                byte[] start = readStart(ch);
                return start.length == 0 || isOurs(start) || startsWith(start, FAMILY);
            } catch (IOException e) {
                return false;
            }
        }

        private static boolean startsWith(byte[] start, byte[] prefix) {
            return start.length >= prefix.length && Arrays.equals(Arrays.copyOf(start, prefix.length), prefix);
        }

        private static boolean isZero(long[] state) {
            return state[0] == 0 && state[1] == 0;
        }

        /**
         * As `is_of_later_version` there: whether the file is there and has what only a later version knows, so that the data beside it can be old. A file which
         * this run has joined is read by its own channel: on UNIX all locks of the process on a file go when any channel on it is closed.
         */
        static boolean isOfLaterVersion(Path path) {
            RunRecords own = ofThisRun(path);
            try {
                if (own != null) {
                    return isLater(own.channel);
                }
                // A pipe would wait for one who writes.
                if (!Files.isRegularFile(path)) {
                    return false;
                }
                try (FileChannel channel = FileChannel.open(path)) {
                    return isLater(channel);
                }
            } catch (IOException e) {
                return false;
            }
        }

        /** A header of version 2 which can be read is ours; anything else which begins with the family is of a later version or not one of these. */
        private static boolean isLater(FileChannel channel) throws IOException {
            byte[] start = readStart(channel);
            if (start.length == 0 || isOurs(start) || !startsWith(start, FAMILY)) {
                return false;
            }
            if (isHeader(start)) {
                try {
                    return readHeader(channel) == null;
                } catch (IOException e) {
                    return true;
                }
            }
            return true;
        }

        /**
         * The order of two of these files by the bytes of their names, as Rust has it. On UNIX a path of Java compares the bytes which the system has, also of a name
         * which is no text in the encoding of the system.
         */
        static int order(Path one, Path other) {
            return File.separatorChar == '/' ? one.compareTo(other)
                    : Arrays.compareUnsigned(one.toString().getBytes(StandardCharsets.UTF_8), other.toString().getBytes(StandardCharsets.UTF_8));
        }

        /** Takes the gate, for this run alone or together with others who only look, and waits for it. */
        Turn turn(boolean alone) throws IOException {
            if (depth == 0 || alone && !isAlone) {
                release(gate);
                gate = null;
                gate = channel.lock(GATE, 1, !alone);
                isAlone = alone;
            }
            depth++;
            return new Turn();
        }

        /** One more file of the run which has it open. With the gate for this run alone. */
        Member member() {
            if (members++ == 0) {
                time++;
            }
            return new Member();
        }

        private void enter(long first, long count) throws IOException {
            long[] area = areas.get(first);
            if (area != null) {
                area[1]++;
                return;
            }
            areas.put(first, new long[] {firstFree(first, count), 1});
            if (first == Area.REPLACES.first()) {
                boolean isCounted = false;
                try {
                    countChange();
                    isCounted = true;
                } finally {
                    if (!isCounted) {
                        leave(first);
                    }
                }
            }
        }

        private void countChange() throws IOException {
            ByteBuffer all = ByteBuffer.allocate(16).put(MAGIC).putLong(changes() + 1);
            all.flip();
            // How it begins is written once only.
            all.position(start().length == MAGIC.length ? MAGIC.length : 0);
            while (all.hasRemaining()) {
                channel.write(all, all.position());
            }
        }

        private void leave(long first) {
            long[] area = areas.get(first);
            if (area != null && --area[1] == 0) {
                giveBack(area[0]);
                areas.remove(first);
            }
        }

        /** The number which grows when a run comes which can replace records. */
        long changes() throws IOException {
            ByteBuffer number = ByteBuffer.allocate(8);
            return channel.read(number, 8) == 8 ? number.getLong(0) : 0;
        }

        /** Whether another run is in this area. */
        boolean others(Area area) throws IOException {
            return isTaken(area.first(), area.first() + AREA);
        }

        /** Whether another run describes the records in another way than {@code layout}. */
        boolean othersDiffer(long layout) throws IOException {
            long first = LAYOUTS + layout * LAYOUT;
            return isTaken(LAYOUTS, first) || isTaken(first + LAYOUT, LAYOUTS_END);
        }

        /** How other runs have locked the record. With the gate. */
        int locked(long record) throws IOException {
            long first = firstOf(record);
            int all = 0;
            if (isTaken(first, first + SPAN)) {
                for (int set = 0; set < SPAN / SLOTS; set++) {
                    if (isTaken(first + set * SLOTS, first + (set + 1) * SLOTS)) {
                        all |= 1 << set;
                    }
                }
            }
            return all;
        }

        /** The locks of this run on the record are these from now on. */
        void publish(long record, int sets) throws IOException {
            long[] now = records.get(record);
            if (now == null) {
                if (sets == 0) {
                    return;
                }
                now = new long[(int) (SPAN / SLOTS)];
            }
            long first = firstOf(record);
            Turn turn = null;
            try {
                // The new ones first, so that a record which stays locked is never free between.
                for (int set = 0; set < now.length; set++) {
                    if ((sets >> set & 1) != 0 && now[set] == 0) {
                        turn = turn == null ? turn(true) : turn;
                        now[set] = firstFree(first + set * SLOTS, set == 0 ? 1 : SLOTS);
                        records.put(record, now);
                    }
                }
            } finally {
                if (turn != null) {
                    turn.close();
                }
            }
            for (int set = 0; set < now.length; set++) {
                if ((sets >> set & 1) == 0 && now[set] != 0) {
                    giveBack(now[set]);
                    now[set] = 0;
                }
            }
            if (sets == 0) {
                records.remove(record);
            }
        }

        /** The records which this run has locked. */
        Set<Long> published() {
            return new HashSet<>(records.keySet());
        }

        /** Takes the first byte of these which is free. With the gate for this run alone. */
        private long firstFree(long first, long count) throws IOException {
            for (long at = first; at < first + count; at++) {
                if (!bytes.containsKey(at)) {
                    FileLock lock = channel.tryLock(at, 1, false);
                    if (lock != null) {
                        bytes.put(at, lock);
                        return at;
                    }
                }
            }
            throw new IOException("no lock is free");
        }

        private void giveBack(long at) {
            release(bytes.remove(at));
        }

        private static void release(FileLock lock) {
            if (lock != null) {
                try {
                    lock.release();
                } catch (IOException e) {
                    // It goes with the channel.
                }
            }
        }

        /** Whether another run holds one of the bytes from {@code from} to before {@code to}. */
        private boolean isTaken(long from, long to) throws IOException {
            long at = from;
            for (long own : bytes.subMap(from, to).keySet()) {
                if (isTakenBetween(at, own)) {
                    return true;
                }
                at = own + 1;
            }
            return isTakenBetween(at, to);
        }

        /** The same where this run has none. */
        private boolean isTakenBetween(long from, long to) throws IOException {
            if (from >= to) {
                return false;
            }
            FileLock lock = channel.tryLock(from, to - from, true);
            release(lock);
            return lock == null;
        }

        private static long firstOf(long record) throws IOException {
            if (record > LAST_RECORD) {
                throw new IOException("the file is too long for locks on its records");
            }
            return RECORDS + record * SPAN;
        }
    }

    /** A relative or indexed file of another dialect than Micro Focus, as `Shape::one_writer` of cobaltite-runtime: one run writes it, or several read it. */
    boolean isForOneWriter;
    /** With that: the status of an OPEN which another run keeps out, or null where the dialect has none, so that the run ends. */
    String refusedStatus;
    /** What keeps other runs away while the file is open, and tells them that it is shared with those who write too; or null. */
    private RunLock runLock;
    /** That this file needs it for this run alone: with it goes what only this file needs. */
    private boolean needsAlone;
    private RunLock sharedLock;
    /** What tells the other group of sequential files that this one is open, see {@link #isMarked}. */
    private RunLock markLock;
    /** For a file with several names: what tells the runs which open it by another one, see {@link #isApartByNames}. */
    private RunLock namesLock;
    /** Why no lock keeps other runs from the file which is opened, and where; or null. */
    String unlocked;
    private Path unlockedAt;
    /** With {@link #unlocked}: it has the lock, and only what the runs tell each other of the records is missing. */
    private boolean isWithoutRecords;
    /** Where no lock could be had: it is not waited for again there at each OPEN. */
    private static final Set<Path> UNAVAILABLE = new HashSet<>();
    /** Those of them which were told. An OPEN INPUT is not, so that a later one which writes still is. */
    private static final Set<Path> WARNED = new HashSet<>();

    /** As `warn_unlocked` of cobaltite-runtime: tells it once for each file, if no lock keeps other runs from it. */
    final void warnUnlocked() {
        if (unlocked != null && !isWithoutRecords && WARNED.add(unlockedAt)) {
            System.err.println(unlockedText(unlockedAt, unlocked));
            System.err.flush();
        }
    }

    private String unlockedText(Path place, String why) {
        return "warning: other runs are not kept from " + fileHere() + " while it is open, so what one of them writes can be lost: no lock can be had at " + place + ": " + why;
    }

    /** As `warn_without_records` there. */
    final void warnWithoutRecords() {
        if (unlocked != null && isWithoutRecords && WARNED.add(unlockedAt)) {
            String what = replacesRecords() ? "no other run can have " + fileHere() + " open until it is closed"
                    : fileHere() + " is open without the locks between runs, so a READ can give a part of a record which another run writes, or an old one";
            System.err.println("warning: " + what + ": no locks for records can be had at " + unlockedAt + ": " + unlocked);
            System.err.flush();
        }
    }

    /** As `warn_foreign` there, for a relative or indexed file. */
    final void warnForeign(Path path) {
        Path place = RunLock.beside(path, ".cobaltite-records");
        if (microFocus && !isWithoutRecords && RunRecords.isForeign(place) && WARNED.add(place)) {
            System.err.println("warning: " + place + ", beside " + fileHere() + ", is not a file of changes of Cobaltite, and stays as it is");
            System.err.flush();
        }
    }

    private boolean replacesRecords() {
        return openedAs == OpenMode.BOTH && kind != Kind.LINES;
    }

    /** What {@link #warnUnsaved} and {@link #warnUnwritten} told in this run, without the reasons. */
    private static final Set<String> UNSAVED = new HashSet<>();

    /**
     * As `take_unsaved` of cobaltite-runtime, with the same text: the program need not look at the status of CLOSE, and each WRITE before had 00.
     * With {@code isOnly} no other file of the run which can write has the same records.
     */
    final void warnUnsaved(String why, boolean isOnly) {
        String lost = isOnly ? "lost" : "lost unless another file of the run which has it open saves them at its CLOSE";
        warnOnce("warning: " + fileHere() + " could not be saved, so the changes made to it since OPEN are " + lost + ": ", why);
    }

    /** The same for a sequential file, as `take_unsaved` in files.rs of cobaltite-runtime: CLOSE could not write what WRITE had left in the buffer. */
    private void warnUnwritten(String why) {
        warnOnce("warning: the end of " + fileHere() + " could not be written, so records may be missing in it although their WRITE was successful: ", why);
    }

    static void warnOnce(String text, String why) {
        if (UNSAVED.add(text)) {
            System.err.println(text + why);
            System.err.flush();
        }
    }

    /** [MF] After an OPEN which went well: the run has the file alone until its last file is closed, if it has it so, as `stays_alone` there. */
    final void staysAlone() {
        if (microFocus) {
            needsAlone = false;
        }
    }

    final void freeForRuns() {
        if (member != null) {
            member.leave();
            member = null;
        }
        if (needsAlone) {
            needsAlone = false;
            runLock.giveAlone();
        }
        for (RunLock lock : new RunLock[] {runLock, sharedLock, markLock, namesLock}) {
            if (lock != null) {
                lock.free();
            }
        }
        runLock = null;
        sharedLock = null;
        markLock = null;
        namesLock = null;
    }

    /**
     * Once this run has the lock on a sequential file which is shared with all, as `joined` of cobaltite-runtime: tells the other runs which have it open how this
     * one does. The run is refused if the two of them cannot have it open together. Where the locks for records cannot be had the lock on the file stays, which I-O
     * of records then needs alone: two who do not see the locks of each other would lose what the other one wrote.
     */
    private void joinRuns(Path path, boolean isOwn) {
        Path place = RunLock.beside(path, ".cobaltite-records");
        boolean isJoined = false;
        try {
            RunRecords.Turn turn = RunRecords.join(place);
            try {
                RunRecords runs = turn.runs;
                boolean isBlind = kind != Kind.LINES && (recordLocks.isEmpty() || isForSort);
                boolean hasLocks = openedAs == OpenMode.BOTH && kind != Kind.LINES;
                long layout = layout();
                // Without I-O of records none of them is locked.
                if (runs.others(RunRecords.Area.OPEN) && (hasLocks || runs.others(RunRecords.Area.LOCKS))) {
                    String refused = refusedBesideARun();
                    if (isBlind || runs.others(RunRecords.Area.BLIND)) {
                        throw new IllegalStateException(refused + WITHOUT_LOCKS);
                    }
                    if (runs.othersDiffer(layout)) {
                        throw new IllegalStateException(refused + layoutsDiffer());
                    }
                    if (recordLocks.size() > 1 || runs.others(RunRecords.Area.DIFFERS)) {
                        throw new IllegalStateException(refused + ": " + programsDiffer(recordLocks.size() > 1 ? name : "of the other run"));
                    }
                    if (hasLocks && hasUnknownLocks() || runs.others(RunRecords.Area.UNKNOWN)) {
                        // Its value is that it locks nothing.
                        decided(point("UFI033"), refused);
                    }
                }
                String header = checkEntryHeader(runs);
                if (header != null) {
                    throw new IllegalStateException(header);
                }
                member = runs.member();
                member.enter(RunRecords.Area.OPEN);
                member.enterLayout(layout);
                if (openedAs == OpenMode.BOTH) {
                    member.enter(RunRecords.Area.REPLACES);
                }
                if (hasLocks) {
                    member.enter(RunRecords.Area.LOCKS);
                }
                if (hasLocks && hasUnknownLocks()) {
                    member.enter(RunRecords.Area.UNKNOWN);
                }
                if (recordLocks.size() > 1) {
                    member.enter(RunRecords.Area.DIFFERS);
                }
                if (isBlind) {
                    member.enter(RunRecords.Area.BLIND);
                }
                isJoined = true;
            } finally {
                turn.close();
            }
        } catch (IOException e) {
            if (member != null) {
                member.leave();
                member = null;
            }
            if (replacesRecords()) {
                if (!hasLockAlone(isOwn)) {
                    throw new IllegalStateException(refusedBesideARun() + ", and no locks for records can be had at " + place + ": " + e + "; the file was not opened");
                }
                runLock.needAlone();
                needsAlone = true;
            }
            unlocked = e.toString();
            unlockedAt = place;
            isWithoutRecords = true;
            isJoined = true;
        } finally {
            if (!isJoined) {
                freeForRuns();
            }
        }
    }

    /** Makes the lock which this file has one for this run alone. {@code isOwn}: another file of the run has it too. */
    private boolean hasLockAlone(boolean isOwn) {
        try {
            if (isOwn) {
                return runLock.strengthen();
            }
            Path place = runLock.path;
            runLock.free();
            runLock = null;
            runLock = RunLock.take(place, true, RunLock.TRIES);
            return runLock != null;
        } catch (IOException e) {
            return false;
        }
    }

    /** Why a relative or indexed file cannot open beside a header of another description; null for a sequential file, which has none. */
    String checkEntryHeader(RunRecords runs) throws IOException {
        return null;
    }

    /** Why two relative or indexed files of different records cannot be open together between runs. */
    String layoutsDiffer() {
        return LAYOUTS_DIFFER;
    }

    /** As `number` of `Layout` there: the same for two which describe the records in the same way. */
    long layout() {
        return kind == Kind.FIXED ? size : (1L << 32) + switch (kind) {
            case FIXED -> 0;
            case VARYING -> 1;
            case COUNTED -> 2;
            case HEADED -> 3;
            case LINES -> 4;
            case PRINT -> 5;
            case ADVANCING -> 6;
        };
    }

    /** After the place: why two files are not open together. */
    private static final String LAYOUTS_DIFFER = ", and the two do not describe its records in the same way, in the ORGANIZATION, in whether their length varies, or in the length"
            + " which all have: both can have it open (HRLHLHPDFA07), which is not done here then";
    private static final String WITHOUT_LOCKS = ": with AUTOLOCK, FILESHARE, MS, RM, LOCK MODE or SHARING both may have it"
            + " open (HRCDRHCDIR1F, HRCDRHCDIR36, HRLHLHDMSO01U913, HRCDRHCDIR5R, HRLHLHPDF209, HRLHLHCPRO01U019; HRLHLHPDFA07), with locks for each record, which are not done here; the file was"
            + " not opened";

    final String refusedBesideARun() {
        return "not supported: OPEN " + shown(openedAs) + " of " + fileHere() + ", which another run has open";
    }

    /** As `is_written` there: whether another run has the mark of those who write a sequential file together with others. */
    private static boolean isWritten(Path path) {
        RunLock gate = gateOf(path);
        try {
            return isMarkedBy(RunLock.beside(path, ".cobaltite-writes"), gate == null ? RunLock.TRIES : 1);
        } finally {
            if (gate != null) {
                gate.free();
            }
        }
    }

    /**
     * Before OPEN, as `OnePath::take` of cobaltite-runtime, which tells the rule and its pages: takes the file for this run; false if
     * another run has it so that the status is 9/065. The run is refused where both could have it open. Where no lock can be had it goes
     * on without one, see {@link #unlocked}.
     */
    final boolean isTakenFromRuns(Path path) {
        // Before anything is taken or changed.
        refuseLaterVersion(path);
        // As `take_for_one_writer` there: in Windows the lock of a process which has ended can stay for a moment. For one who reads it is tried again already.
        int tries = isForOneWriter && Cobol.onWindows() && openedAs != OpenMode.INPUT ? RunLock.TRIES : 1;
        for (int tried = 1; !isTaken(path); tried++) {
            if (tried >= tries) {
                return false;
            }
            RunLock.pause();
        }
        // With the lock: no run which still has the file is in the middle of it.
        refuseLaterVersion(path);
        return true;
    }

    /** What an OPEN gives which {@link #isTakenFromRuns} refused; the run ends where the dialect has no status for it. */
    final String refusedByRuns() {
        if (!isForOneWriter) {
            return FILE_LOCKED;
        }
        if (refusedStatus == null) {
            throw new IllegalStateException(refusedBesideARun() + ": X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and there is none here;"
                    + " the file was not opened. Start this run again when the other one has closed it");
        }
        return refusedStatus;
    }

    /**
     * As `left_beside` there, for the routines of Micro Focus which have a file whole or its bytes: what to say if a run which was ended has left
     * changes beside the file which are not in it, or null. With `isAlone` what is beside it and is in the data already goes.
     */
    static String leftBeside(Path path, boolean isAlone) {
        Path place = RunLock.beside(path, ".cobaltite-records");
        String unreadable = RunRecords.unreadable(place);
        if (unreadable != null) {
            return "of the file " + path + ": " + place + " cannot be read, and it can have changes which are not in the file yet: " + unreadable
                    + "; nothing was changed";
        }
        String why;
        switch (RunRecords.sideState(place, path)) {
            case PENDING -> why = "has changes of Micro Focus programs which are not in the data file yet";
            case LATER -> why = "is of a later version of Cobaltite and can have changes which are not in the file yet";
            case DIFFERS -> why = "has changes for a data file of another length or checksum, so it is not known whether they are in it";
            case BROKEN -> why = "has changes which cannot be read";
            default -> {
                if (isAlone && RunRecords.isSideFile(place)) {
                    try {
                        Files.deleteIfExists(place);
                    } catch (IOException e) {
                        // It has nothing which is not in the data.
                    }
                }
                return null;
            }
        }
        return "of the file " + path + ": " + place + ' ' + why + "; nothing was changed";
    }

    /** As `refused_by_side_file` there, in every dialect: a file of a later version or changes which this program cannot apply. */
    private void refuseLaterVersion(Path path) {
        if (Files.isDirectory(path)) {
            return;
        }
        if (CobolByteFiles.hasOpen(path)) {
            freeForRuns();
            // UCA056, which has no value at any level.
            throw new IllegalStateException("not supported: OPEN " + shown(openedAs) + " of " + fileHere() + ", which a routine for byte-stream files has open"
                    + " in this run" + CobolByteFiles.OPEN_BY_ROUTINE);
        }
        Path place = RunLock.beside(path, ".cobaltite-records");
        String unreadable = RunRecords.unreadable(place);
        if (unreadable != null) {
            freeForRuns();
            throw new IllegalStateException("not supported: OPEN " + shown(openedAs) + " of " + fileHere() + ": " + place
                    + " cannot be read, and it can have changes which are not in the file yet: " + unreadable);
        }
        if (isKeyed() && microFocus) {
            // The program reads the header and the entries itself, with the data it reads at OPEN.
            if (RunRecords.isOfLaterVersion(place)) {
                freeForRuns();
                throw new IllegalStateException("not supported: OPEN " + shown(openedAs) + " of " + fileHere() + ": " + place
                        + " is of a later version of Cobaltite and can have changes which are not in the file yet, so only that version can open it");
            }
            return;
        }
        RunRecords.SideState state = RunRecords.sideState(place, path);
        String why = null;
        switch (state) {
            case CURRENT -> {
                return;
            }
            case LATER -> why = "not supported: OPEN " + shown(openedAs) + " of " + fileHere() + ": " + place
                    + " is of a later version of Cobaltite and can have changes which are not in the file yet, so only that version can open it";
            case DIFFERS -> {
                if (!(isKeyed() && openedAs == OpenMode.OUTPUT)) {
                    why = "not supported: OPEN " + shown(openedAs) + " of " + fileHere() + ": the data file does not have the length and checksum"
                            + " which it had when the changes in " + place + " were written, so they cannot be applied";
                }
            }
            case PENDING -> {
                if (!(isKeyed() && (openedAs == OpenMode.OUTPUT || microFocus))) {
                    why = "not supported: OPEN " + shown(openedAs) + " of " + fileHere() + ": " + place
                            + " has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them";
                }
            }
            case BROKEN -> why = "not supported: OPEN " + shown(openedAs) + " of " + fileHere() + ": the changes in " + place
                    + " cannot be read: a full entry has a wrong checksum, or the bytes are not entries";
        }
        if (why != null) {
            freeForRuns();
            throw new IllegalStateException(why);
        }
    }

    private boolean isTaken(Path path) {
        unlocked = null;
        isWithoutRecords = false;
        if (!microFocus && !isForOneWriter || isOtherThanFile(path)) {
            return true;
        }
        long[] number = RunLock.numberOfLinked(path);
        if (number != null && !isApartByNames(path, number)) {
            return false;
        }
        Path place = RunLock.beside(path, ".cobaltite-lock");
        Path placeOfShared = RunLock.beside(path, ".cobaltite-shared");
        boolean isAlone = shares.contains(Shares.NO_OTHER);
        boolean forReaders = sharesForReadersOnly();
        boolean isExclusive = isAlone || openedAs != OpenMode.INPUT && !canWriteWithOthers() && !forReaders;
        // With UFI025 accepted the general rule counts, not the words of SHARING. The others have no such words.
        boolean isShared = microFocus && canBeShared(point("UFI025")[1].equals("accept"));
        // Those of this run were looked at before.
        RunLock own = RunLock.ofThisRun(place);
        try {
            boolean isTaken = false;
            if (own != null && !own.isHeld()) {
                // Another run came between, see `strengthen`: what the open files of this one have can be old. So it is until they are closed.
                freeForRuns();
                return false;
            }
            if (own != null) {
                if (isExclusive ? own.strengthen() : own.isHeld()) {
                    runLock = own.another();
                    // The other file of this run can be closed first.
                    RunLock shared = RunLock.ofThisRun(placeOfShared);
                    sharedLock = shared == null ? null : shared.another();
                    isTaken = true;
                } else if (!own.isHeld()) {
                    freeForRuns();
                    return false;
                }
            } else {
                sharedLock = isShared ? takenShared(placeOfShared) : null;
                runLock = RunLock.take(place, isExclusive, UNAVAILABLE.contains(place) ? 1 : RunLock.TRIES);
                isTaken = runLock != null;
            }
            if (isTaken) {
                if (isExclusive) {
                    // From here on each way out gives it back.
                    runLock.needAlone();
                    needsAlone = true;
                }
                if (!isExclusive && !isMarked(path)) {
                    freeForRuns();
                    return false;
                }
                if (isExclusive && isShared) {
                    // It has the lock alone, but by the words of SHARING another one could be beside it: the mark tells that one which.
                    Path ours = RunLock.beside(path, isByWords(Sharing.ALL_OTHER) ? ".cobaltite-writes" : ".cobaltite-for-readers");
                    RunLock mark = RunLock.ofThisRun(ours);
                    markLock = mark != null ? mark.another() : takenLock(ours, false);
                }
                if (!isExclusive && (isForAll() || forReaders)) {
                    joinRuns(path, own != null);
                }
                return true;
            }
        } catch (IOException e) {
            freeForRuns();
            UNAVAILABLE.add(place);
            unlocked = e.toString();
            unlockedAt = place;
            return true;
        }
        freeForRuns();
        if (openedAs == OpenMode.OUTPUT || !canBeShared(false)) {
            return false;
        }
        RunLock ownShared = RunLock.ofThisRun(placeOfShared);
        if (ownShared != null ? !ownShared.isWithOthers(RunLock.TRIES) : isFree(placeOfShared)) {
            return false;
        }
        // The other one is alone by the general rule (OUTPUT, or EXTEND of a relative or indexed file) while the table lets both have it: UFI025.
        String refused = refusedBesideARun();
        if (!shares.stream().allMatch(how -> canBeShared(how, false))) {
            throw new IllegalStateException(refused + ": AUTOLOCK, FILESHARE, MS or the LOCKING, LOCK MODE or SHARING clause is not the same in the programs"
                    + " which have the EXTERNAL file " + name + ", and no page tells which program counts; by one of them the status is 9/065, by another one"
                    + " both can have it open (HRCDRHCDIR1F, HRLHLHDMSO01U913; HRLHLHPDFA07)");
        }
        // Whether the words of SHARING let both have it is told by the marks. One who comes at the same time and finds the lock taken too has the second
        // lock for a moment, but no mark: `marked` makes one which it takes off again only with the gate, so the look is with it too.
        boolean isByTable;
        RunLock gate = gateOf(path);
        try {
            int tries = gate == null ? RunLock.TRIES : 1;
            if (hasMark(path, ".cobaltite-for-readers", tries)) {
                isByTable = openedAs == OpenMode.INPUT && isByWords(Sharing.ALL_OTHER);
            } else if (hasMark(path, ".cobaltite-writes", tries)) {
                isByTable = isByWords(Sharing.ALL_OTHER);
            } else if (openedAs != OpenMode.INPUT && hasMark(path, ".cobaltite-reads", tries)) {
                // One of those who only read shares with readers only, whatever the others do.
                isByTable = false;
            } else {
                // Beside those which only read this one is alone itself.
                isByTable = isExclusive;
            }
        } finally {
            if (gate != null) {
                gate.free();
            }
        }
        if (!isByTable) {
            return false;
        }
        decided(point("UFI025"), refused);
        return false;
    }

    /**
     * As `apart_by_names` there, for a file with several names, hard links: a mark in a folder which is the same for all, with the device and the number of the
     * file, a checksum of the name and how it is open; false if a run which has the file by another name keeps this one out.
     */
    private boolean isApartByNames(Path path, long[] number) {
        boolean writes = openedAs != OpenMode.INPUT;
        // A reader which shares with no other keeps other readers out too (HRLHLHPDF61F).
        boolean isAlone = !writes && shares.contains(Shares.NO_OTHER);
        String how = isAlone ? "a" : !canBeShared(false) ? "" : !canBeShared(true) ? "u" : writes && !isByWords(Sharing.ALL_OTHER) ? "o" : "s";
        Path folder = Path.of("/var/tmp");
        String file = "cobaltite-" + Long.toHexString(number[0]) + "-" + Long.toHexString(number[1]) + "-";
        String ours = file + String.format("%016x", RunRecords.sum(RunLock.bytesOf(RunLock.resolved(path)))) + "-";
        RunLock gate = null;
        try {
            gate = RunLock.waitFor(folder.resolve(file + "gate"), 100);
        } catch (IOException e) {
            // Where this file cannot be made the mark cannot either.
        }
        boolean isApart = false;
        boolean isWithoutMark = false;
        try {
            Path place = folder.resolve(ours + (writes ? "w" : "r") + how);
            RunLock own = RunLock.ofThisRun(place);
            try {
                namesLock = own != null ? own.another() : RunLock.take(place, false, RunLock.TRIES);
            } catch (IOException e) {
                // The locks beside the name are still there, and the marks of others are looked at.
                warnOfNames(place, e);
                isWithoutMark = true;
            }
            if (namesLock == null && !isWithoutMark) {
                return false;
            }
            boolean isRefused = false;
            try (java.nio.file.DirectoryStream<Path> others = Files.newDirectoryStream(folder, file + "*-*")) {
                for (Path other : others) {
                    String rest = other.getFileName().toString();
                    if (rest.startsWith(ours) || rest.equals(file + "gate")) {
                        continue;
                    }
                    String mark = rest.substring(rest.lastIndexOf('-') + 1);
                    if (!mark.startsWith("w") && !mark.startsWith("r")) {
                        continue;
                    }
                    // Two which only read go together, but where one of them has the file for itself.
                    if (!writes && !isAlone && !mark.startsWith("w") && !mark.equals("ra")) {
                        continue;
                    }
                    // What the files of this run may was looked at before; but another run can have the mark of this one too, as both read by that name.
                    RunLock ownMark = RunLock.ofThisRun(other);
                    int tries = gate == null ? RunLock.TRIES : 1;
                    try {
                        if (ownMark != null ? !ownMark.isWithOthers(tries) : RunLock.isFree(other, tries)) {
                            continue;
                        }
                    } catch (IOException e) {
                        // Whether a run has the file by that name is not known.
                        warnOfNames(other, e);
                        continue;
                    }
                    String theirs = mark.substring(1);
                    if (isForNobody(how) || isForNobody(theirs) || writes && mark.startsWith("w") && (how.equals("o") || theirs.equals("o"))) {
                        return false;
                    }
                    // The records of a sequential file are written where they are, so it can go on.
                    isRefused |= isKeyed() || how.equals("u") || theirs.equals("u");
                }
            } catch (IOException | java.nio.file.DirectoryIteratorException e) {
                warnOfNames(folder, e);
            }
            if (isRefused) {
                throw new IllegalStateException(refusedBesideARun() + " by another name, a hard link: both could have it open (HRLHLHPDFA07), and only runs which open it"
                        + " by one name have their records together here; the file was not opened. Use the same name in both programs");
            }
            isApart = true;
            return true;
        } finally {
            if (!isApart) {
                freeForRuns();
            }
            if (gate != null) {
                gate.free();
            }
        }
    }

    /** Whether the file of a mark in the folder of the names shares with nobody. */
    private static boolean isForNobody(String how) {
        return how.isEmpty() || how.equals("a");
    }

    private void warnOfNames(Path place, Exception why) {
        if (WARNED.add(place)) {
            System.err.println(unlockedText(place, why.toString()));
            System.err.flush();
        }
    }

    /** Whether one of the programs shares the file in this way by the words of SHARING. */
    private boolean isByWords(Sharing words) {
        return shares.stream().anyMatch(how -> written(how) == words);
    }

    /** Whether another run has this mark, also where this run has it too. What the files of this run may was looked at before. */
    private static boolean hasMark(Path path, String of, int tries) {
        Path place = RunLock.beside(path, of);
        RunLock own = RunLock.ofThisRun(place);
        return own != null ? own.isWithOthers(tries) : Files.exists(place) && isMarkedBy(place, tries);
    }

    private static boolean isMarkedBy(Path theirs, int tries) {
        try {
            return !RunLock.isFree(theirs, tries);
        } catch (IOException e) {
            return false;
        }
    }

    /** With it only this run makes marks and looks for them. Null if a run which the system stopped keeps it: then this one goes on without it. */
    private static RunLock gateOf(Path path) {
        try {
            return RunLock.waitFor(RunLock.beside(path, ".cobaltite-gate"), 100);
        } catch (IOException e) {
            // Where this file cannot be made the marks cannot either.
            return null;
        }
    }

    /** Whether there is something which is no regular file. Looked at once: between two looks another run can put a new file there. */
    private static boolean isOtherThanFile(Path path) {
        try {
            return !Files.readAttributes(path, BasicFileAttributes.class).isRegularFile();
        } catch (IOException e) {
            return false;
        }
    }

    /** What tells other runs that the file is shared with those who write too. Without it the lock still keeps them away. */
    private static RunLock takenShared(Path place) {
        try {
            return RunLock.take(place, false, RunLock.TRIES);
        } catch (IOException e) {
            return null;
        }
    }

    /**
     * As `marked` there: files which are open together by the table but of groups which may not be beside each other make a mark for their group and
     * look for the marks of the groups which they cannot be beside: those which write and are shared with all, those which only read and share only
     * with readers, and those which write and share only with readers (alone). Only one run does that at a time, so that nobody finds the mark of
     * one which fails. Where the gate stays busy it goes on without it: as the mark comes before the look, both never have the file then either.
     */
    private boolean isMarked(Path path) {
        final String writes = ".cobaltite-writes";
        final String reads = ".cobaltite-reads";
        final String forReaders = ".cobaltite-for-readers";
        if (sharesForReadersOnly()) {
            return marked(path, forReaders, true, writes, reads);
        }
        if (openedAs != OpenMode.INPUT) {
            return marked(path, writes, false, reads, forReaders);
        }
        if (!isForAll()) {
            return marked(path, reads, false, writes, forReaders);
        }
        return true;
    }

    private boolean marked(Path path, String ours, boolean isAlone, String... theirs) {
        Mark mark = mark(path, ours, isAlone, theirs);
        markLock = mark.lock;
        return mark.isAllowed;
    }

    /** `lock` is null where it cannot be had, and where another run is there: then `isAllowed` is false. */
    record Mark(RunLock lock, boolean isAllowed) {
    }

    /** As `mark_of_reader` there: of one which reads and lets nobody write. */
    static Mark markOfReader(Path path) {
        return mark(path, ".cobaltite-reads", false, ".cobaltite-writes", ".cobaltite-for-readers");
    }

    private static Mark mark(Path path, String ours, boolean isAlone, String... theirs) {
        RunLock gate = gateOf(path);
        try {
            Path ourPlace = RunLock.beside(path, ours);
            RunLock own = RunLock.ofThisRun(ourPlace);
            RunLock lock = own != null ? own.another() : takenLock(ourPlace, isAlone);
            // Another of the same group has the mark, which is alone.
            if (isAlone && lock == null) {
                return new Mark(null, false);
            }
            for (String name : theirs) {
                if (hasMark(path, name, gate == null ? RunLock.TRIES : 1)) {
                    // Before the gate is given back.
                    if (lock != null) {
                        lock.free();
                    }
                    return new Mark(null, false);
                }
            }
            return new Mark(lock, true);
        } finally {
            if (gate != null) {
                gate.free();
            }
        }
    }

    private static RunLock takenLock(Path place, boolean alone) {
        try {
            return RunLock.take(place, alone, RunLock.TRIES);
        } catch (IOException e) {
            return null;
        }
    }

    /** Whether another run has the lock alone, so that it does not only read. */
    private static boolean isTakenAlone(Path place) {
        try {
            RunLock lock = RunLock.take(place, false, RunLock.TRIES);
            if (lock != null) {
                lock.free();
            }
            return lock == null;
        } catch (IOException e) {
            return false;
        }
    }

    /** Where it cannot be had it is not known how the other run shares the file. */
    private static boolean isFree(Path placeOfShared) {
        try {
            return RunLock.isFree(placeOfShared, RunLock.TRIES);
        } catch (IOException e) {
            return false;
        }
    }

    /** What DISPLAY WITH NO ADVANCING left for the files of OUTDD, at the end of the run: a line for each whose text is lost, or null. */
    private static RuntimeException endAllDisplayed() {
        java.util.List<String> lost = new java.util.ArrayList<>();
        RuntimeException first = null;
        for (CobolFile file : OPEN.toArray(new CobolFile[0])) {
            try {
                file.endDisplayed();
            } catch (RuntimeException e) {
                lost.add(e.getMessage());
                first = first == null ? e : first;
            }
        }
        return first == null ? null : Cobol.as(first, String.join("\n", lost));
    }

    /** At the end of the program: for the files which it left open. */
    static void closeAll() {
        closeAll(false);
    }

    private static void closeAll(boolean isFailed) {
        CobolByteFiles.closeAll();
        RuntimeException lost = endAllDisplayed();
        RuntimeException first = lost;
        for (CobolFile file : OPEN.toArray(new CobolFile[0])) {
            try {
                file.closeLeft();
            } catch (RuntimeException e) {
                if (!isFailed && lost != null && isRefusal(e)) {
                    // The lost text comes first, and the refusal is a line after it.
                    first = Cobol.as(first, first.getMessage() + "\n" + e.getMessage());
                } else if (first != null || isFailed) {
                    tellRefusal(e);
                }
                first = first == null ? e : first;
            }
        }
        if (first != null) {
            throw first;
        }
    }

    private static boolean isRefusal(RuntimeException e) {
        return e instanceof Cobol.NotClosed && e.getMessage().startsWith("not supported: ");
    }

    /** As `refused` of the files of the interpreter: UFI020 of a pipe, before what the run ends with already. */
    private static void tellRefusal(RuntimeException e) {
        if (isRefusal(e)) {
            System.out.flush();
            System.err.println(e.getMessage());
            System.err.flush();
        }
    }

    /** The same after a run-time error, which is told after what could not be written of a DISPLAY with OUTDD. */
    static void closeAllAfterError() {
        RuntimeException lost = endAllDisplayed();
        if (lost != null) {
            System.out.flush();
            System.err.println(lost.getMessage());
        }
        try {
            closeAll(true);
        } catch (RuntimeException e) {
            // The run has failed already.
        }
    }

    // -- read ---------------------------------------------------------------

    /**
     * What is in the record of the program now. If what is read next is shorter, the rest of this stays after it, as
     * GnuCOBOL does it.
     */
    CobolFile over(String area) {
        this.area = area;
        return this;
    }

    /** What is in the record of the program after this was read, without the spaces at its end. */
    final String inArea(String record) {
        boolean isKept = area == null && lastArea != null;
        String rest = isKept ? lastArea : area;
        area = null;
        boolean isShorter = rest != null && record.length() < rest.length();
        String all = isShorter ? record + rest.substring(record.length()) : record;
        if (isKept) {
            lastArea = all;
        }
        return Cobol.left(all, size);
    }

    /** The next record. Null if there is none, or it cannot be read. */
    String read() {
        String record;
        String before = area;
        try {
            record = readOnce();
            // A READ which waits for a lock of another run (WITH WAIT, HRLHLHPDFB03; RETRYLOCK, HRCDRHCDIR5P) reads the record anew when it is free.
            for (long pause = 1; isWaiting; pause = Math.min(2 * pause, 50)) {
                RunLock.pause(pause);
                area = before;
                record = readOnce();
            }
        } finally {
            reading(ReadLock.NONE);
        }
        done("reading", status, true);
        return record;
    }

    private String readOnce() {
        lockedRecord = null;
        recordAt = -1;
        isWaiting = false;
        java.util.List<RunRecords.Turn> turns = java.util.List.of();
        try {
            turns = turnToRead();
            stepBack();
            long at = beforeReading();
            String record = afterReading(at, readRecord());
            if (reversedLeft > 0 && status.startsWith("0")) {
                reversedLeft -= size;
            }
            return record;
        } catch (IOException e) {
            isWaiting = false;
            status = "30";
            return null;
        } finally {
            turns.forEach(RunRecords.Turn::close);
        }
    }

    /** [MF] Before a READ of a file opened REVERSED, as `step_back` of cobaltite-runtime: goes to the record before the one which was read last. */
    private void stepBack() throws IOException {
        if (reversedLeft <= 0 || isAtEnd || input == null) {
            return;
        }
        if (reversedLeft % size != 0) {
            decided(point("UFI066"), "not supported: READ of the file " + name + ", which was opened REVERSED and ends with a part of a record");
        }
        goTo(reversedLeft - size);
    }

    /**
     * [MF] ACCEPT of the item {@code item} with INDD (HRCDRHCDIR3O): the next records, until there are as many characters as {@code before} has,
     * the value of the item. The first one opens the file. {@code point}: UDI078, for the end of the file. {@code accept_from_file} of
     * cobaltite-runtime has the same.
     */
    final String accept(String item, String before, boolean cuts, String... point) {
        cutsLonger = cuts;
        if (!isOpen()) {
            openInput();
        }
        StringBuilder all = new StringBuilder();
        while (all.length() < before.length()) {
            // After the end there is nothing to read, and a READ would give 46.
            String record = isAtEnd() ? null : read();
            if (record == null) {
                // A part record leaves nothing to read, but is not the end of the file.
                if (!isAtEnd() || status.equals(PART_RECORD)) {
                    fail("reading");
                }
                decided(point, "not supported: ACCEPT " + item + " at the end of the file " + name + ", which it reads by INDD (HRCDRHCDIR3O)");
                return all + before.substring(all.length());
            }
            all.append(Cobol.pad(record, size));
        }
        return all.substring(0, before.length());
    }

    /** [MF] What DISPLAY WITH NO ADVANCING showed with OUTDD and is not in a record yet, how much of the text a record gets, and UDI079. */
    private String displayed = "";
    private int displayedWidth;
    private boolean displayedCuts;
    private String[] pointOfDisplayed;

    /**
     * [MF] DISPLAY of {@code text} with OUTDD (HRCDRHCDIR4Z), which writes {@code width} characters in a record: what is longer goes on in the
     * following ones (HRLHLHPDF80D), or is dropped if the file {@code cuts} it. The first one opens the file, to write behind what is there. {@code point}: UDI079, for the end of the run.
     * {@code Displayed} of cobaltite-runtime has the same.
     */
    final void display(String text, boolean endsLine, int width, boolean cuts, String... point) {
        if (!isOpen()) {
            openExtend();
        }
        displayed += text;
        displayedWidth = width;
        displayedCuts = cuts;
        pointOfDisplayed = point;
        if (endsLine) {
            writeDisplayed();
        }
    }

    private void writeDisplayed() {
        String all = displayed;
        displayed = "";
        int at = 0;
        do {
            write(Cobol.pad(all.substring(at, Math.min(at + displayedWidth, all.length())), size));
            if (!status.startsWith("0")) {
                fail("writing");
            }
            at += displayedWidth;
        } while (at < all.length() && !displayedCuts);
    }

    /** At the end of the run, with text which no DISPLAY ended. */
    private void endDisplayed() {
        if (!displayed.isEmpty()) {
            try {
                decided(pointOfDisplayed, "not supported: the end of the run after a DISPLAY WITH NO ADVANCING to the file " + name + " of OUTDD (HRCDRHCDIR4Z), whose text \"" + displayed + "\" is not written");
            } catch (IllegalStateException refused) {
                displayed = "";
                throw refused;
            }
            writeDisplayed();
        }
    }

    /** The next record, for a program which does not expect the end of the file. */
    String next() {
        String record = read();
        if (record == null) {
            fail("reading");
        }
        return record;
    }

    /** Sets the status. */
    private String readRecord() throws IOException {
        lastRead = -1;
        lineAt = -1;
        if (input == null && both == null && !isMissing && !isUncreated) {
            status = "47";
            return null;
        }
        if (isAtEnd) {
            status = "46";
            return null;
        }
        if (isMissing || isUncreated || reversedLeft == 0) {
            return atEnd();
        }
        if (kind == Kind.LINES && hasMicroFocusLines) {
            return readMicroFocusLine();
        }
        if (kind == Kind.LINES || kind == Kind.PRINT) {
            long before = position;
            String line = readLine();
            if (both != null && line != null) {
                lastRead = (int) (position - before);
            }
            return line;
        }
        if (kind == Kind.HEADED) {
            return readHeaded();
        }
        int length = size;
        if (hasLengths()) {
            byte[] header = readBytes(4);
            if (header.length == 0) {
                return atEnd();
            }
            length = header.length < 4 ? -1 : ((header[0] & 255) << 8 | header[1] & 255) - ownLength();
            boolean isWrong = length < 0 || header[2] != 0 || header[3] != 0;
            if (isWrong && isGnuCobol) {
                status = "39";
                return null;
            }
            if (isWrong) {
                throw new IOException("there is no record");
            }
        }
        byte[] bytes = readBytes(length);
        if (hasLengths() && bytes.length < length) {
            throw new IOException("the record is not complete");
        }
        if (kind == Kind.FIXED && bytes.length == 0) {
            return atEnd();
        }
        if (kind == Kind.FIXED && microFocus && bytes.length < size) {
            // The READ was unsuccessful, but not an end of the file: the next one is 46 (HRLHLPDF613U908).
            isAtEnd = true;
            status = PART_RECORD;
            return null;
        }
        lastRead = bytes.length;
        lengthRead = lastRead;
        status = bytes.length < size && !isGnuCobol ? "04" : "00";
        if (hasLengths()) {
            status = isWrongLength(bytes.length) ? "04" : "00";
        }
        return inArea(new String(bytes, StandardCharsets.ISO_8859_1));
    }

    /** A record of {@link Kind#HEADED}, with the spaces after it. */
    private String readHeaded() throws IOException {
        byte[] header = readBytes(headerSize());
        if (header.length == 0) {
            return atEnd();
        }
        int length = header.length < headerSize() ? -1 : recordLength(header);
        if (length < 0 || length > size) {
            throw new IOException("there is no record");
        }
        byte[] bytes = readBytes(length);
        byte[] after = readBytes(padding(length));
        if (bytes.length < length || after.length < padding(length)) {
            throw new IOException("the record is not complete");
        }
        lastRead = length;
        lengthRead = length;
        status = "00";
        return inArea(new String(bytes, StandardCharsets.ISO_8859_1));
    }

    private boolean hasLengths() {
        return kind == Kind.VARYING || kind == Kind.COUNTED;
    }

    /** What the length before a record counts of itself. */
    private int ownLength() {
        return kind == Kind.VARYING ? 4 : 0;
    }

    private String atEnd() {
        isAtEnd = true;
        status = "10";
        return null;
    }

    private byte[] readBytes(int count) throws IOException {
        if (both == null) {
            byte[] read = input.readNBytes(count);
            position += read.length;
            return read;
        }
        byte[] bytes = new byte[(int) Math.min(count, both.length() - both.getFilePointer())];
        both.readFully(bytes);
        return bytes;
    }

    /** If a line is longer than the record the next one gets the rest. */
    private String readLine() throws IOException {
        StringBuilder line = new StringBuilder();
        boolean isEmpty = true;
        while (true) {
            mark(2);
            int c = nextByte();
            if (c < 0) {
                if (isEmpty) {
                    return atEnd();
                }
                break;
            }
            isEmpty = false;
            if (c == '\n') {
                break;
            }
            if (c == '\r') {
                int after = nextByte();
                if (after == '\n') {
                    break;
                }
                reset();
                nextByte();
                mark(1);
            }
            lengthRead = line.length();
            if (line.length() == size) {
                // It stays for the next one.
                if (c == '\r') {
                    pushBack(c);
                } else {
                    reset();
                }
                status = "06";
                return Cobol.strip(line.toString());
            }
            line.append((char) c);
        }
        lengthRead = line.length();
        // Tabs and some others are text.
        boolean isText = line.chars().allMatch(c -> c >= ' ' || "\b\t\f\u000F\u001B".indexOf(c) >= 0);
        status = hasOnlyText && !isText ? "09" : "00";
        return Cobol.strip(line.toString());
    }

    private int nextByte() throws IOException {
        int c = input.read();
        position += c < 0 ? 0 : 1;
        return c;
    }

    private void mark(int limit) {
        input.mark(limit);
        markedAt = position;
    }

    private void reset() throws IOException {
        input.reset();
        position = markedAt;
    }

    private void pushBack(int c) {
        position--;
        input = new java.io.SequenceInputStream(new java.io.ByteArrayInputStream(new byte[] {(byte) c}), input);
        input = new BufferedInputStream(input);
    }

    /** The length of the record which was read last. It can be longer than what the program gets of it. */
    int length() {
        return lengthRead;
    }

    /** The record which was read last, with the spaces at its end which belong to it, and nothing after them. */
    final String whole(String record) {
        int length = smallest == size ? size : Math.min(lengthRead, size);
        return record.length() > length ? record.substring(0, length) : Cobol.pad(record, length);
    }

    // -- write --------------------------------------------------------------

    /** Only so many characters of the next record are written or replaced. */
    CobolFile withLength(long length) {
        wantedLength = length;
        hasLength = true;
        return this;
    }

    /** Before WRITE or REWRITE: whether the record, whose length OCCURS DEPENDING ON says, is shorter than those of the file. */
    CobolFile tooShort(boolean isTooShort) {
        this.isTooShort = isTooShort;
        return this;
    }

    /**
     * Before WRITE or REWRITE of the record `name` in `record`: the part of it which is written
     * must not be undefined, as the interpreter's record_bytes has it.
     */
    CobolFile checking(Cobol.Area record, String name) {
        long length = Integer.MAX_VALUE;
        if (isTooShort) {
            return this;
        }
        if (hasLength) {
            if (wantedLength < smallest || wantedLength > size) {
                return this;
            }
            length = wantedLength;
        } else if (Cobol.sizeOf(record) < smallest && smallest != size) {
            return this;
        }
        Cobol.used(record, (int) length, name);
        return this;
    }

    /** The same, where this has to be the length of the record which is named, as for REWRITE by GnuCOBOL. */
    CobolFile withLength(long length, int named) {
        return withLength(length == named ? length : -1);
    }

    /** What is written of a record. Null if it cannot have the length which {@link #withLength} says. */
    final String exact(String record) {
        if (isTooShort) {
            takeLength();
            return null;
        }
        if (!hasLength) {
            return record;
        }
        int length = takeLength();
        return length >= 0 ? Cobol.pad(record, size).substring(0, length) : null;
    }

    /** What {@link #withLength} says, or all. -1 if it is not valid. */
    final int takeLength() {
        long length = isTooShort ? -1 : hasLength ? wantedLength : size;
        hasLength = false;
        isTooShort = false;
        return length >= smallest && length <= size ? (int) length : -1;
    }

    /** What is written of one of the records of a SORT, or null if that is too short. */
    final String sorted(String record) {
        String all = smallest == size ? Cobol.pad(record, size) : record;
        return all.length() < smallest ? null : all;
    }

    void write(String record) {
        keep(record);
        if (isPaged()) {
            writeOnPage(record, 1, false, hasWholeLines);
            return;
        }
        if (kind == Kind.PRINT || kind == Kind.ADVANCING) {
            writeAfter(1, record);
            return;
        }
        write(record, bytes -> {
            if (kind == Kind.HEADED) {
                output.write(recordHeader(isWide, 4, bytes.length));
                output.write(bytes);
                output.write(" ".repeat(padding(bytes.length)).getBytes(StandardCharsets.ISO_8859_1));
                return;
            }
            if (kind == Kind.LINES && hasMicroFocusLines) {
                if (lineEnd == null) {
                    throw noPlatform("writing");
                }
                output.write(onDisk(bytes));
                output.write(lineEnd);
                return;
            }
            if (hasLengths()) {
                int length = bytes.length + ownLength();
                output.write(new byte[] {(byte) (length >> 8), (byte) length, 0, 0});
            }
            output.write(bytes);
            if (kind == Kind.LINES) {
                output.write('\n');
            }
        });
    }

    /** Writes one of the records of a SORT, which is the first one, the second one and so on. */
    void write(long number, String record) {
        isWrittenBySort = true;
        String text = sorted(record);
        if (text == null) {
            done("writing", "44");
        } else {
            // It does not use the record area of the program.
            String kept = lastArea;
            lastArea = null;
            write(text);
            lastArea = kept;
        }
    }

    /**
     * [MF] WRITE BEFORE ADVANCING so many lines to a file which is LINE SEQUENTIAL: it ends the line and leaves empty ones
     * (HRLHLHPDFC0E). For 0 lines, and on Windows for 2 and more, {@code point}, UFI042, is asked, as {@code is_untold_advance} of
     * cobaltite-runtime has it.
     */
    void writeBefore(int lines, String record, String[] point) {
        write(record, bytes -> {
            if (lineEnd == null) {
                throw noPlatform("writing");
            }
            if (lines == 0 || lines > 1 && lineEnd.length > 1) {
                decided(point, "not supported: WRITE BEFORE ADVANCING " + lines + " LINES for the file " + name + ", which is LINE SEQUENTIAL");
            }
            if (lines == 0) {
                output.write(onDisk(bytes));
                output.write(lineEnd);
                return;
            }
            checkLines(lines);
            output.write(onDisk(bytes));
            for (int i = 0; i < lines; i++) {
                output.write(lineEnd);
            }
        });
    }

    /**
     * The text of a record between what advances. Of a LINE SEQUENTIAL file of Micro Focus, where UFI042 accepted the phrase, it
     * has the end of a line (system-reference-2-54 of COBOL for UNIX 5.0).
     */
    private void writeText(byte[] bytes) throws IOException {
        if (kind != Kind.LINES) {
            output.write(bytes);
            return;
        }
        if (lineEnd == null) {
            throw noPlatform("writing");
        }
        output.write(onDisk(bytes));
        output.write(lineEnd);
    }

    private static void checkLines(int lines) {
        if (lines < 0) {
            throw new IllegalArgumentException("the number of lines to advance is " + lines);
        }
    }

    /** Writes only the record, as GnuCOBOL does without ADVANCING. */
    void writeOnLine(String record) {
        if (isPaged()) {
            write(record);
            return;
        }
        write(record, bytes -> output.write(bytes));
    }

    /**
     * [MF] WRITE without ADVANCING to a file of fixed format which also has WRITEs with it: the whole record area alone where a file on disk is
     * open (HRLHLHPDFC0E; system-reference-2-54 of COBOL for UNIX 5.0), as {@code writes_area_alone} of cobaltite-runtime has it; else
     * {@code own}, the record itself, as after advancing by one line. {@code point} is UFI052, where only another program writes the
     * EXTERNAL file with ADVANCING, or null.
     */
    void writeWhole(String whole, String own, String[] point) {
        if (output != null && isOnDisk) {
            write(whole, bytes -> output.write(bytes));
            return;
        }
        if (point != null) {
            String place = "not supported: writing without ADVANCING to the EXTERNAL file " + name + ", which another program writes with ADVANCING";
            if (point[1].equals("refuse")) {
                throw new IllegalStateException(place + " (" + point[2] + ")");
            }
            Cobol.noted(point[2]);
        }
        write(own);
    }

    void writeWhole(String whole, String own) {
        writeWhole(whole, own, null);
    }

    /** The same for a record which is as long as the area. */
    void writeWhole(String record, String[] point) {
        writeWhole(record, record, point);
    }

    void writeWhole(String record) {
        writeWhole(record, record, null);
    }

    /**
     * Whether what was opened at the path is a file on disk, as {@code opened_at} of cobaltite-runtime: a regular file, not below /dev/, whatever
     * is behind such a name, and by no name LPT1 or LPT2, the printers which are files on UNIX (15.2.3 of prdevc, Server Express 4.0 SP2).
     */
    private boolean isOnDisk(Path path) {
        return Files.isRegularFile(path) && !path.toAbsolutePath().normalize().startsWith("/dev") && !isPrinterOnUnix(assigned)
                && !isPrinterOnUnix(path.getFileName().toString());
    }

    private static boolean isPrinterOnUnix(String name) {
        return name.equalsIgnoreCase("LPT1") || name.equalsIgnoreCase("LPT2");
    }

    /** Advances by some lines, and then writes the record. */
    void writeAfter(int lines, String record) {
        if (isPaged()) {
            writeOnPage(record, lines, false, false);
            return;
        }
        write(record, bytes -> {
            advance(lines);
            writeText(bytes);
            isInLine = kind != Kind.LINES;
        });
    }

    /** Writes the record, and then advances by some lines. */
    void writeBefore(int lines, String record) {
        if (isPaged()) {
            writeOnPage(record, lines, false, true);
            return;
        }
        write(record, bytes -> {
            output.write(bytes);
            advance(lines);
            isInLine = lines == 0;
        });
    }

    /** Writes the record at the top of a new page. */
    void writeAfterPage(String record) {
        if (isPaged()) {
            writeOnPage(record, 0, true, false);
            return;
        }
        write(record, bytes -> {
            output.write('\f');
            writeText(bytes);
            isInLine = kind != Kind.LINES;
        });
    }

    /** Writes the record, and then starts a new page. */
    void writeBeforePage(String record) {
        if (isPaged()) {
            writeOnPage(record, 0, true, true);
            return;
        }
        write(record, bytes -> {
            writeText(bytes);
            output.write('\f');
            isInLine = false;
        });
    }

    /**
     * For a report: goes so many lines on from the one which was printed last, and prints the text there, without the
     * spaces at its end. Without a text the lines stay empty.
     */
    final void print(int lines, String text) {
        if (lines <= 0) {
            throw new IllegalStateException("a line of a report would be above the one before it");
        }
        if (process != null) {
            flushDisplayed();
        }
        if (output == null) {
            done("printing a report to", "48");
            return;
        }
        byte[] bytes = text == null ? null : Cobol.strip(text).getBytes(StandardCharsets.ISO_8859_1);
        rememberPrinter();
        try {
            if (hasReportLines) {
                newLines(bytes == null ? lines : lines - 1);
                if (bytes != null) {
                    output.write(bytes);
                    output.write('\n');
                }
            } else {
                // The first line of a page is where the printer is already.
                newLines(lines - (isAtTop ? 1 : 0));
                isInLine = true;
                if (bytes != null) {
                    output.write(bytes);
                }
            }
            isFresh = false;
            isAtTop = false;
            toPipe();
            done("printing a report to", "00");
        } catch (IOException e) {
            done("printing a report to", notWritten(e));
        }
    }

    /** For a report: the next page. With `starts` only if something was printed since it was opened. */
    final void printPage(boolean starts) {
        if (output == null) {
            done("printing a report to", "48");
            return;
        }
        if (starts && isFresh) {
            done("printing a report to", "00");
            return;
        }
        rememberPrinter();
        isInLine = false;
        isFresh = false;
        isAtTop = true;
        try {
            if (process != null) {
                flushDisplayed();
            }
            output.write('\f');
            toPipe();
            done("printing a report to", "00");
        } catch (IOException e) {
            done("printing a report to", notWritten(e));
        }
    }

    /** Replaces the record which was read last. */
    void rewrite(String record) {
        keep(record);
        if (isUncreated) {
            done("rewriting", "43");
            return;
        }
        String text = exact(record);
        if (process != null && pipeWay == '|' && text != null) {
            decidePipe("UFI022", "not supported: REWRITE of a record of the file " + name + ", whose name starts the command " + pipeCommand);
        }
        if (kind == Kind.LINES && both != null && text != null && hasMicroFocusLines) {
            rewriteMicroFocusLine(text);
            return;
        }
        if (kind == Kind.LINES && both != null && text != null) {
            rewriteLine(text);
            return;
        }
        if (text == null || both == null) {
            // The length counts only where there is a record to replace.
            boolean isRead = kind == Kind.LINES && hasMicroFocusLines ? lineAt >= 0 : lastRead >= 0;
            boolean isTwoWay = process != null && pipeWay == '|';
            String result = isTwoWay && text == null ? "44" : both == null ? "49" : isRead ? "44" : "43";
            if (text == null) {
                decideState("REWRITE", result);
            }
            done("rewriting", result);
            return;
        }
        byte[] bytes = bytes(text);
        int length = lastRead;
        lastRead = -1;
        if (microFocus && length >= 0 && length != bytes.length) {
            // 45 by HRLHLPDF613U908 (xvg1742953048987 of 12.0), 44 by gse1742952093956 of 12.0 and fhscod.
            decided(point("UFI067"), "not supported: REWRITE of the file " + name + ", whose length is not that of the record which was read");
        }
        String result = length < 0 ? "43" : length != bytes.length ? "44" : "00";
        if (result.equals("00")) {
            java.util.List<RunRecords.Turn> turns = java.util.List.of();
            try {
                // No other run reads, replaces or locks the record between the look at its lock and the end.
                if (member != null) {
                    turns = turns(true);
                }
                result = replace(bytes, length);
            } catch (IOException e) {
                result = statusOf(e, openedAt, 1);
            } finally {
                turns.forEach(RunRecords.Turn::close);
            }
        }
        done("rewriting", result);
    }

    private String replace(byte[] bytes, int length) throws IOException {
        // One which READ did not lock can have been locked by another file since.
        if (recordAt >= 0 && (isLockedByOther(place(recordAt), "REWRITE") || isLockedByRun(recordAt, "REWRITE"))) {
            return RECORD_LOCKED;
        }
        int after = kind == Kind.HEADED ? padding(length) : 0;
        both.seek(both.getFilePointer() - length - after);
        both.write(bytes);
        both.seek(both.getFilePointer() + after);
        putThrough();
        together.replaced++;
        if (recordAt >= 0) {
            wrote(place(recordAt));
            RecordLocks locks = recordLocks();
            publish(locks != null && locks.isMultiple() ? recordAt : -1);
        }
        return "00";
    }

    /**
     * As GnuCOBOL does it: the record, without the spaces at its end, replaces the line which was read last, and spaces
     * fill the rest of it. One of the bytes read is taken for the end of the line, even if the line was cut, or the last
     * one has no end.
     */
    private void rewriteLine(String text) {
        int read = lastRead;
        lastRead = -1;
        String line = Cobol.strip(text);
        String result;
        if (read < 0) {
            result = "43";
        } else if (line.length() > read - 1) {
            result = "44";
        } else {
            try {
                if (line.chars().anyMatch(c -> c < ' ')) {
                    // GnuCOBOL goes back to the line, so that it is read again.
                    readFrom(position - read);
                    result = "71";
                } else {
                    both.seek(position - read);
                    both.write(Cobol.pad(line, read - 1).getBytes(StandardCharsets.ISO_8859_1));
                    readFrom(position);
                    result = "00";
                }
            } catch (IOException e) {
                result = statusOf(e, openedAt, 1);
            }
        }
        done("rewriting", result);
    }

    /** For lines opened I-O: reads on from there. */
    private void readFrom(long at) throws IOException {
        both.seek(at);
        input = fromFile(both.getChannel());
        position = at;
    }

    private interface Writer {
        void write(byte[] bytes) throws IOException;
    }

    private void write(String record, Writer writer) {
        String text = exact(record);
        if (text == null || output == null) {
            // The length counts only where the file can be written.
            if (text == null) {
                decideState("WRITE", output == null ? "48" : "44");
            }
            done("writing", output == null ? "48" : "44");
            return;
        }
        if (kind == Kind.PRINT && hasControlByte && !text.isEmpty()) {
            text = text.substring(1);
        }
        if (kind == Kind.HEADED && text.length() > size) {
            done("writing", "44");
            return;
        }
        if (hasLengths() && text.length() + ownLength() > 0xFFFF) {
            done("writing", "44");
            return;
        }
        if (hasOnlyText && text.chars().anyMatch(c -> c < ' ')) {
            done("writing", "71");
            return;
        }
        if (process != null) {
            flushDisplayed();
        }
        rememberPrinter();
        try {
            if (process != null && pipeWay == '|' && kind == Kind.LINES && Cobol.strip(text).equals("\u001A")) {
                // The end-of-file marker of BKFHFHNAMES015: at the point UFI021 it is not written, but ends the input.
                decidePipe("UFI021", "not supported: writing the end-of-file marker x\"1A\" to the file " + name + ", whose name starts the command "
                        + pipeCommand);
                output.close();
                done("writing", "00");
                return;
            }
            writer.write(bytes(text));
            toPipe();
            // Each record of a line advancing file ends its line.
            if (kind == Kind.ADVANCING) {
                isInLine = false;
            }
            done("writing", "00");
        } catch (IOException e) {
            done("writing", notWritten(e));
        }
    }

    /** It has LINAGE. The first byte of NOADV is for the printer, which is then left alone. */
    private boolean isPaged() {
        return given != null && !(kind == Kind.PRINT && hasControlByte);
    }

    /**
     * WRITE of a file with LINAGE: after or before advancing by some lines, or to the next page. Without a next page
     * nothing more can be written, or only by GnuCOBOL.
     */
    private void writeOnPage(String record, int lines, boolean isPage, boolean before) {
        isAtEndOfPage = false;
        if (lines < 0) {
            throw new IllegalArgumentException("the number of lines to advance is " + lines);
        }
        String text = exact(record);
        if (output == null) {
            if (text == null) {
                decideState("WRITE", "48");
            }
            if (!isOpen()) {
                line = 0;
            }
            done("writing", "48");
            return;
        }
        if (text == null) {
            done("writing", "44");
            return;
        }
        Page current = page;
        if (current == null) {
            done("writing", "30");
            return;
        }
        boolean whole = hasWholeLines;
        boolean isText = !whole || text.chars().allMatch(c -> c >= ' ');
        if (!isText && before) {
            done("writing", "71");
            return;
        }
        byte[] bytes = (whole ? Cobol.strip(text) : text).getBytes(StandardCharsets.ISO_8859_1);
        if (process != null) {
            flushDisplayed();
        }
        rememberPrinter();
        try {
            if (isAbove) {
                isAbove = false;
                newLines(current.top());
            }
            // It was found before that there is no next page.
            if (line == 0) {
                if (before) {
                    writeLine(bytes);
                }
                wrongPage("writing");
                return;
            }
        } catch (IOException e) {
            done("writing", notWritten(e));
            return;
        }
        long to = isPage ? -1 : lineAfter(current, lines);
        boolean isWrong = to < 0 && !given.isValid();
        IOException failed = null;
        try {
            if (before) {
                writeLine(bytes);
                moveOnPage(current, to, isWrong);
            } else {
                moveOnPage(current, to, isWrong);
                if (!isWrong && isText) {
                    writeLine(bytes);
                }
            }
            toPipe();
        } catch (IOException e) {
            failed = e;
        }
        isInLine = !whole && (!before || !isPage && lines == 0);
        if (isWrong) {
            line = 0;
            wrongPage("writing");
            return;
        }
        if (to < 0) {
            page = given;
        }
        line = to < 0 ? 1 : to;
        if (!isText) {
            done("writing", "71");
            return;
        }
        boolean isInFooting = current.hasFooting() && line >= current.footing();
        if (done("writing", failed == null ? "00" : notWritten(failed), false)) {
            isAtEndOfPage = !isPage && (to < 0 || isInFooting);
        }
    }

    /** To the line `to` of the page, or to the next page if that is -1. */
    private void moveOnPage(Page current, long to, boolean isWrong) throws IOException {
        if (to >= 0 && hasWholeLines) {
            // Where a record ends its line itself there is one less to go.
            newLines(Math.max(to - line - 1, 0));
        } else if (to == line) {
            // Over what is on the line.
            output.write('\r');
        } else if (to >= 0) {
            newLines(to - line);
        } else {
            long rest = current.lines() - line + current.bottom() + (hasWholeLines ? 0 : 1);
            newLines(rest + (isWrong ? 0 : given.top()));
        }
    }

    /** The record, and with whole lines the end of its line. */
    private void writeLine(byte[] bytes) throws IOException {
        output.write(bytes);
        if (hasWholeLines) {
            output.write('\n');
        }
    }

    private void newLines(long n) throws IOException {
        for (long i = 0; i < n; i++) {
            output.write('\n');
        }
    }

    private void advance(int lines) throws IOException {
        checkLines(lines);
        if (lines == 0 && kind != Kind.ADVANCING && kind != Kind.LINES) {
            // Over what is on the line.
            output.write('\r');
        }
        for (int i = 0; i < lines; i++) {
            output.write('\n');
        }
    }

    /** Those of a fixed length have spaces at their end. */
    private byte[] bytes(String record) {
        String text = switch (kind) {
            case LINES -> Cobol.strip(record);
            case FIXED -> Cobol.pad(record, size);
            case VARYING, COUNTED, PRINT, HEADED -> record;
            case ADVANCING -> Cobol.strip(record) + "\r";
        };
        return text.getBytes(StandardCharsets.ISO_8859_1);
    }

    /**
     * UNLOCK, which frees the locks for records of Micro Focus (HRLHLHPDFC0A); for other dialects it only sets the status. With
     * Micro Focus the file has to be open.
     */
    final void unlock(boolean isOpenNeeded) {
        if (isOpenNeeded && mode == null) {
            throw new IllegalStateException("not supported: unlocking " + name + ", as it is not open, and the page of UNLOCK of Micro Focus (HRLHLHPDFC0A) only says that it has to be");
        }
        freeRecords(true);
        done("unlocking", "00");
    }

    // -- errors -------------------------------------------------------------

    final void done(String what, String result) {
        done(what, result, false);
    }

    /**
     * Sets the status, and finds the declarative which is needed. An error ends the program without both of them, except
     * for the end of the file or an invalid key if this is handled. Gives whether there is no error.
     */
    final boolean done(String what, String result, boolean isHandled) {
        Declarative[] all = declaratives;
        boolean isHandledHere = isHandled && !isUnexpected;
        declaratives = NO_DECLARATIVES;
        isUnexpected = false;
        declared = null;
        status = result;
        if (statusInSort != null) {
            Cobol.there(statusInSort);
        }
        lastDone = what;
        area = null;
        if (!isKeyed() && !what.equals("opening") && !what.equals("closing") && !what.equals("deleting")) {
            ended(result);
        }
        boolean isGood = result.startsWith("0");
        boolean isExpected = isHandledHere && (result.startsWith("1") || result.startsWith("2"));
        if (!isGood && !isExpected) {
            declared = needed(all);
            boolean stops = rmFileErrors == 1 && result.charAt(0) > '2' || rmFileErrors == 2 && result.charAt(0) >= '2';
            if ((!hasStatus || stops) && declared == null && !isLeft && !leavesErrors) {
                if (hasStatus && hasRmStatuses) {
                    rmStatus();
                }
                fail(what);
            }
        }
        return isGood;
    }

    /** For SORT, which does not go on after an error, whether the program looks at the status or not. */
    final void checkForSort(String what) {
        if (!isGood()) {
            throw Cobol.error(new IllegalStateException(what + " " + name + " for SORT failed with the status " + shownStatus()));
        }
    }

    final void fail(String what) {
        if (nameNow != null) {
            assigned = asWritten ? cutAsWritten(nameNow.get()) : nameNow.get();
        }
        // [MF] With FILETYPE"21" the second character of 93, 98 and 99 is told as the number of its byte: 9/051 is 93 (BKCGCGRMSCS003).
        String rm = hasRmStatuses ? rmStatusOf(status) : null;
        String shown = rm == null ? shownStatus() : rm.charAt(0) == '9' ? String.format("9/%03d", (int) rm.charAt(1)) : rm;
        throw Cobol.error(new IllegalStateException(what + " " + name + " (" + placeOrName() + ") failed with the status " + shown));
    }
}
