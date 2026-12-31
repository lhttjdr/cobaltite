import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.AccessDeniedException;
import java.nio.file.FileAlreadyExistsException;
import java.nio.file.FileSystemException;
import java.nio.file.Files;
import java.nio.file.InvalidPathException;
import java.nio.file.LinkOption;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.StandardOpenOption;
import java.nio.file.attribute.BasicFileAttributes;
import java.nio.file.attribute.FileTime;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.function.LongSupplier;
import java.util.stream.Stream;

/**
 * An indexed or relative file of a program which was made from COBOL.
 *
 * <p>It is in memory while it is open, and written when it is closed. An indexed file is kept as its records, one after
 * the other. They can be in any order when it is opened; those with the same value for an alternate key are read in that
 * order. If no order of the records is right for all keys, the file has these orders in front. A relative file has for
 * each number the length of the record in 8 bytes, which is zero if there is none, and room for the longest one.
 *
 * <p>Which record is meant is told with {@code at}: {@code file.at(key).find()}. What has a {@code try} in its name
 * returns false if there is no such record, or there is one already; without it that is an error.
 */
final class KeyedFile extends CobolFile {

    /** What a file starts with which has the orders of its records for the alternate keys. */
    private static final String ORDERS = "cobaltite indexed file 1\n" + "\0".repeat(7);

    /** [MF] What a file starts with which has the record of its keys: design/indexed-file-format.md. */
    private static final String RECORDED = "cobaltite indexed file 2\n" + "\0".repeat(7);

    /** The same where a key has SUPPRESS, whose records can have no place in the orders. */
    private static final String RECORDED_SPARSE = "cobaltite indexed file 3\n" + "\0".repeat(7);

    /** The same where a key has several parts, with SUPPRESS or not. */
    private static final String RECORDED_SPLIT = "cobaltite indexed file 4\n" + "\0".repeat(7);

    /** The beginning of a file with these keys. */
    private static String recorded(RunRecords.Description description) {
        return description.isSplit() ? RECORDED_SPLIT : description.isSparse() ? RECORDED_SPARSE : RECORDED;
    }

    /** Where the description of the keys is in it. */
    private static final int DESCRIPTION = 45;

    @Override
    boolean isKeyed() {
        return true;
    }

    /** So that a wrong number does not fill the disk. */
    private static final long LARGEST_NUMBER = 100_000_000;

    private enum Mode {
        INPUT,
        OUTPUT,
        EXTEND,
        BOTH
    }

    /** Where reading on is, the same as in the interpreter. */
    private enum Reading {
        OPENED,
        /** READ PREVIOUS was told already that there is nothing before. */
        OPENED_ENDED,
        /** START found the record there, which is not read yet. */
        FOUND,
        /** The record there was read, whether it still exists or not. */
        READ,
        /** There was no more record in this direction. */
        ENDED_NEXT,
        ENDED_PREVIOUS,
        /** START found nothing. GnuCOBOL tells the end for READ NEXT then, but READ PREVIOUS gives the record there. */
        NOT_FOUND,
        /** Nothing can be read on. */
        LOST
    }

    /** A part of the record; [MF] `more` has the position and the length of each further part of a split key, whose value is all of them, one after the other. */
    private record Key(String name, int position, int length, boolean hasDuplicates, int sparse, int[] more) {
        /** `sparse` where the key has no SUPPRESS. */
        static final int NOT_SPARSE = -1;

        String in(String record) {
            String first = record.substring(position - 1, position - 1 + length);
            if (more.length == 0) {
                return first;
            }
            StringBuilder all = new StringBuilder(first);
            for (int i = 0; i < more.length; i += 2) {
                all.append(record, more[i] - 1, more[i] - 1 + more[i + 1]);
            }
            return all.toString();
        }

        /** How many characters a record has at least which has the key. */
        int end() {
            int end = position - 1 + length;
            for (int i = 0; i < more.length; i += 2) {
                end = Math.max(end, more[i] - 1 + more[i + 1]);
            }
            return end;
        }

        /** [MF] Whether a record with this value is not in the index of the key, as it has only the character of SUPPRESS (fhmisc, fhexfh). */
        boolean suppresses(String value) {
            return sparse != NOT_SPARSE && value.chars().allMatch(c -> c == sparse);
        }
    }

    /** The value of a key. Those which are the same are in the order in which the records got it. */
    private record Entry(String value, long order) implements Comparable<Entry> {
        @Override
        public int compareTo(Entry other) {
            int byValue = value.compareTo(other.value);
            return byValue != 0 ? byValue : Long.compare(order, other.order);
        }
    }

    /**
     * By which one sees that a file on the disk is another one now, or has other bytes: the number of the file on UNIX, the length, and the
     * time of the last change.
     */
    private record Stamp(Object file, long length, FileTime changed) {
        /** Null if there is none. */
        static Stamp of(Path path) {
            try {
                BasicFileAttributes is = Files.readAttributes(path, BasicFileAttributes.class);
                return new Stamp(is.fileKey(), is.size(), is.lastModifiedTime());
            } catch (IOException e) {
                return null;
            }
        }
    }

    /**
     * The records of a file, as `Store` of cobaltite-runtime. GnuCOBOL writes each change to a relative file at once, so all
     * descriptions which have it open share them. Those of an indexed file are shared by programs of Micro Focus whose versions look at the files
     * of one path (HRLHLHCPRO01U019), and by those of IBM and ISO 1985; else each has it as it was when opened.
     */
    private static final class Content {
        final TreeMap<String, String> records = new TreeMap<>();
        final Map<String, Integer> lengths = new HashMap<>();
        /** For each key all of its values, with the first key of the record. */
        final List<TreeMap<Entry, String>> orders = new ArrayList<>();
        long entries;
        /** How many records a relative file has room for, also where there is none. Only GnuCOBOL goes by that. */
        long slots;
        /** The file on the disk as it was read, or written by one of them. Null for a relative file. */
        Stamp stamp;
        /** By which record length the data file is read and written. Descriptions of a relative file which only read can have others. */
        int size;
        /** [MF] The locks on the records, by the first key or the number, as `Table` in `record_locks` of cobaltite-runtime. */
        final Map<String, List<Lock>> locks = new HashMap<>();
        /** Whether one of those who have or had it open can change it: the CLOSE of the last one writes the data file then, also if that one only reads. */
        boolean wasWritable;
        /** [MF] The changes beside the data file which this run read and adds to, if it is shared or has changes of a killed run. */
        Ledger ledger;
    }

    private final boolean isRelative;
    /** See {@link #forOneWriter}. */
    private boolean isTogether;
    /** The keys of the program. */
    private final List<Key> described = new ArrayList<>();
    /** Those of the file, as far as it tells them, or the same. */
    private List<Key> keys = described;
    /** [MF] The attributes which the file has recorded, or gets when it is made; null if it has none. As `FileKeys` of cobaltite-runtime. */
    private FileKeys recorded;
    /** Whether an OPEN by what the program has goes well with that. */
    private boolean hasFitted = true;
    /** [MF] A program of Micro Focus: a file which it makes has its keys recorded. */
    private boolean recordsKeys;
    private int smallest;
    /** [MF] KEYCHECK was written. */
    private boolean asksForKeyCheck;
    /** [MF] NOKEYCHECK: what it does by the pages of the release, as `UncheckedKeys` of cobaltite-runtime; null without it. */
    private Unchecked unchecked;
    private boolean yieldsToHandler;
    /** [MF] COBOL 3.2, whose isam_open_key_check is FALSE: why an OPEN with other keys is refused; null for the others. */
    private String refusalOfOtherKeys;
    private boolean isRefusalPoint;
    /** [MF] The statement has no KEY, so it uses the record key without naming it. */
    private boolean isUnnamed;
    /** The records of a file which does not tell its keys contradict those of the program. */
    private boolean keysDiffer;
    /** [MF] The files of {@link #warnWithoutKeys} which were told. */
    private static final Set<String> TOLD_OF_KEYS = new HashSet<>();
    private boolean isVarying;
    /** What the length before a record counts of itself. */
    private int ownLength;
    /** The file and each record start with a header, as in {@link Kind#HEADED}. In a relative file only the lengths differ. */
    private boolean isHeaded;
    /** What {@link #keepsRest} says. */
    private boolean keepsRest;
    private Content kept = new Content();
    /** The length of each record in a relative file which also keeps what is after it in the area. */
    private Map<String, Integer> lengths = kept.lengths;
    /** The program tells which record it wants, so it does not need to go through all of them in order. */
    private boolean isDirect;
    private long largestNumber = LARGEST_NUMBER;

    private Mode mode;
    /** What the run knows of the length of the file while it has it open, as `FileLength` of cobaltite-runtime. */
    private FileLength length;

    private record FileLength(int largest, boolean isVarying, String by, boolean isMade) { }
    /** Where it was when it was opened. */
    private Path path;
    /** The same without symbolic links. */
    private Path realPath;
    private boolean isChanged;
    /** A directory opened for input as a relative file, as GnuCOBOL does it, which was not started yet: reading on fails. */
    private boolean isInDirectory;
    /** An OPTIONAL file which is not there, also one opened I-O which could not be made. */
    private boolean isMissing;
    /** A relative file opened I-O whose directory is missing, as GnuCOBOL does it: nothing can be written. */
    private boolean isUncreated;
    /** No record was looked for yet. */
    private boolean isNew;
    /** By the first key, or by the number. */
    private TreeMap<String, String> records = kept.records;
    private List<TreeMap<Entry, String>> orders = kept.orders;
    /** The key which records are read by. */
    private int readBy;
    /** For each key where reading on goes from, or null. */
    private Entry[] positions = new Entry[0];
    private Reading state = Reading.LOST;
    /** The record which was read last, for what changes or deletes it. */
    private String lastRead;
    private String lastWritten;
    private long number;
    /** The length of the next record for a file which keeps all of the area. */
    private int writtenLength;
    /** [MF] What {@link #relativeKey} says for the READ which comes next. */
    private LongSupplier relativeKey;
    /** [MF] Its item and the program which has it, if the uses of the item are followed: at a locked record it is marked, and the READ goes on. */
    private Cobol.Area followedKey;
    private String keyOwner;
    /** What {@code at} says. */
    private int wantedKey;
    private String wanted = "";
    /** For a relative or indexed file: its keys in the order of the data file, for the places which other runs count. */
    private List<String> dataOrder = new ArrayList<>();
    /** Why the last OPEN is refused, for changes beside the data file which cannot be read by this program. */
    private String openRefusal;
    /** [MF] A READ found its record locked by another run with WITH WAIT or RETRYLOCK, and is tried again. */
    private boolean isWaitingKeyed;

    private KeyedFile(String name, String assigned, int size, boolean isRelative) {
        super(name, assigned, size);
        smallest = size;
        this.isRelative = isRelative;
    }

    static KeyedFile indexed(String name, String assigned, int size) {
        return new KeyedFile(name, assigned, size, false);
    }

    static KeyedFile relative(String name, String assigned, int size) {
        return new KeyedFile(name, assigned, size, true);
    }

    /** The first one is the key which each record has for itself. */
    KeyedFile key(String name, int position, int length) {
        described.add(new Key(name, position, length, false, Key.NOT_SPARSE, new int[0]));
        return this;
    }

    /** One which several records can have. */
    KeyedFile keyWithDuplicates(String name, int position, int length) {
        described.add(new Key(name, position, length, true, Key.NOT_SPARSE, new int[0]));
        return this;
    }

    /** [MF] The key named last has SUPPRESS with this character. */
    KeyedFile suppressing(int character) {
        Key last = described.remove(described.size() - 1);
        described.add(new Key(last.name(), last.position(), last.length(), last.hasDuplicates(), character, last.more()));
        return this;
    }

    /** [MF] The key named last is a split key, which has this part too (HRLHLHPDF209). */
    KeyedFile also(int position, int length) {
        Key last = described.remove(described.size() - 1);
        int[] more = java.util.Arrays.copyOf(last.more(), last.more().length + 2);
        more[more.length - 2] = position;
        more[more.length - 1] = length;
        described.add(new Key(last.name(), last.position(), last.length(), last.hasDuplicates(), last.sparse(), more));
        return this;
    }

    /** The value of a split key in the record area: the position and the length of each part, and how many characters of it are meant. */
    static String joined(String record, int most, int... parts) {
        StringBuilder all = new StringBuilder();
        for (int i = 0; i < parts.length; i += 2) {
            all.append(record, parts[i] - 1, parts[i] - 1 + parts[i + 1]);
        }
        return all.substring(0, most);
    }

    /** [MF] After {@link #at}: WITH SIZE of START, how many characters of the key are compared (HRLHLHPDFC05). `point`: UFI065, for another number. */
    KeyedFile withSize(long characters, String... point) {
        if (characters < 1 || characters > wanted.length()) {
            decided(point, "not supported: START of the file " + name + " WITH SIZE " + characters + ", where the key has " + wanted.length() + " bytes");
        } else {
            wanted = wanted.substring(0, (int) characters);
        }
        return this;
    }

    /** Each record has its own length. */
    KeyedFile varying() {
        isVarying = true;
        ownLength = 4;
        return this;
    }

    /** The same, with lengths in the file which only count the record, as GnuCOBOL has them. */
    KeyedFile counted() {
        isVarying = true;
        return this;
    }

    /** The same, with the headers which Micro Focus has in an indexed file. */
    KeyedFile headed() {
        isVarying = true;
        isHeaded = true;
        return this;
    }

    /**
     * The FILE STATUS is never "02" for a value which several records have, and "21" if there is no record which can be
     * replaced. Any number of a record can be written, whatever room the program has for it. In a relative file the
     * room of records which were deleted stays there. Deleting or replacing one which is not there does nothing then,
     * and is no error.
     */
    @Override
    KeyedFile asGnuCobol() {
        super.asGnuCobol();
        return this;
    }

    /** A relative file has all of the record area for each record, so what is after a shorter one is kept. */
    KeyedFile keepsRest() {
        keepsRest = true;
        return this;
    }

    /** [MF] When NOKEYCHECK looks at the keys. */
    enum Unchecked {
        AT_USE,
        AT_OPEN
    }

    /** [MF] A file which this program makes has its keys recorded, with the shortest record. Other sizes are the point UFI045. */
    KeyedFile recordsKeys(int smallest, boolean asksForKeyCheck) {
        recordsKeys = true;
        this.smallest = isVarying ? smallest : size;
        this.asksForKeyCheck = asksForKeyCheck;
        return this;
    }

    /** The shortest record of a program of another dialect, where it is not as long as the others. */
    KeyedFile shortest(int length) {
        smallest = length;
        return this;
    }

    /** [MF] NOKEYCHECK (HRCDRHCDIR3Z); what its page does not tell is the point URR055. */
    KeyedFile withoutKeyCheck(Unchecked how) {
        unchecked = how;
        return this;
    }

    /** [MF] KEYCHECK=ON of the file handler configuration file wins over NOKEYCHECK (mgdirs of Server Express). It is read after the files are made. */
    KeyedFile unlessHandlerChecks() {
        yieldsToHandler = true;
        return this;
    }

    private Unchecked unchecked() {
        return yieldsToHandler && Cobol.handlerChecksAllKeys ? null : unchecked;
    }

    /** [MF] What IDXFORMAT of a program is against that of the file handler configuration file, as `Directive` of cobaltite-runtime. */
    enum Directive {
        NONE,
        LOSES,
        IS_ZERO,
        UNTOLD,
        WINS
    }

    /** [MF] What KEYCHECK=ON of that file is for a program, as `KeyCheck` of cobaltite-runtime. */
    enum KeyCheck {
        SAME,
        UNTOLD,
        WINS
    }

    /** [MF] What kind of file one is for INTEROP=RM, as `FileKind` of cobaltite-runtime. */
    enum FileKind {
        FIXED("a record sequential file"),
        VARYING("a record sequential file with records of varying length"),
        LINES("a line sequential file"),
        PRINTED("a file for a printer"),
        RELATIVE("a relative file"),
        INDEXED("an indexed file");

        private final String shown;

        FileKind(String shown) {
            this.shown = shown;
        }
    }

    /** [MF] A file which some statement opens. The points UFI050, UFI051 and UFI062 are there where they are asked. */
    record Handled(String name, FileKind kind, String[] ofInterop, Directive directive, String[] ofFormat, KeyCheck keyCheck, String[] ofKeys) {
    }

    /**
     * [MF] Refuses the run before its first statement where the file handler configuration file has INTEROP=RM, a format of indexed files which
     * is not done here, or KEYCHECK=ON against NOKEYCHECK, with the words of `refused_interop`, `refused_open` and `refused_key_check` of cobaltite-runtime. Of several files that with
     * the first name.
     */
    static void refusedByHandler(Handled... files) {
        String first = null;
        String why = null;
        for (Handled f : files) {
            String text = refusedInterop(f);
            if (text == null && f.kind() == FileKind.INDEXED) {
                text = refusedFormat(f);
                text = text == null ? refusedKeyCheck(f) : text;
            }
            int order = first == null ? -1 : f.name().compareTo(first);
            if (text != null && (order < 0 || order == 0 && text.compareTo(why) < 0)) {
                first = f.name();
                why = text;
            }
        }
        if (why != null) {
            throw new IllegalStateException(why);
        }
    }

    private static String refusedInterop(Handled f) {
        if (Cobol.handlerInterop == null || f.kind() == FileKind.FIXED) {
            return null;
        }
        String place = "not supported: opening " + f.name() + ", " + f.kind().shown + ", as the file handler configuration file " + Cobol.handlerFile
                + " has INTEROP=RM under [" + Cobol.handlerInterop + "], with which the file handler of RM/COBOL has the files";
        String remedy = "Take INTEROP out of the file, and the files are those of Micro Focus";
        if (f.kind() == FileKind.LINES || f.kind() == FileKind.PRINTED) {
            return refused(f.ofInterop(), place + " (GUID-D5474B13). " + remedy);
        }
        return place + ", and its format for this one is not read or written here; to which files a tag applies is not decided here (GUID-D5474B13,"
                + " GUID-040699E3; RM/COBOL User's Guide 12, pp. 248 and 254). " + remedy;
    }

    private static String refusedFormat(Handled f) {
        String[] entry = Cobol.handlerFormat;
        if (entry == null || f.directive() == Directive.WINS) {
            return null;
        }
        String wins = switch (f.directive()) {
            case LOSES -> "; in Server Express, and here in Net Express as in it, the file wins over the directive IDXFORMAT, which the program has"
                    + " (mgdirs of Server Express)";
            case IS_ZERO -> "; in Object COBOL 4.1 only IDXFORMAT with another value than \"0\", which the program has, wins over the file"
                    + " (mgdirs of Server Express)";
            default -> "";
        };
        String place = "not supported: opening " + f.name() + ", an indexed file, as the file handler configuration file " + Cobol.handlerFile
                + " has IDXFORMAT=" + entry[1] + " under [" + entry[0] + "], and indexed files are kept here in a format of their own, which stands"
                + " only for the default, 0, and for 8, which is the same; to which files a tag applies is not decided here (HRFLRHEXFH15,"
                + " GUID-040699E3)" + wins + ". Take IDXFORMAT out of the file, or set it to 0 or 8";
        return f.directive() == Directive.UNTOLD ? refused(f.ofFormat(), place) : place;
    }

    private static String refusedKeyCheck(Handled f) {
        if (Cobol.handlerKeyCheck == null || f.keyCheck() == KeyCheck.SAME || f.keyCheck() == KeyCheck.WINS && Cobol.handlerChecksAllKeys) {
            return null;
        }
        String place = "not supported: opening " + f.name() + ", an indexed file, with NOKEYCHECK, as the file handler configuration file "
                + Cobol.handlerFile + " has KEYCHECK=ON under [" + Cobol.handlerKeyCheck + "]";
        String remedy = "Take KEYCHECK out of the file, or NOKEYCHECK out of the program";
        if (f.keyCheck() == KeyCheck.UNTOLD) {
            return refused(f.ofKeys(), place + ". " + remedy);
        }
        return place + ", which wins over the directive in Server Express, and here in Net Express as in it (mgdirs of Server Express), for the files to"
                + " which the tag applies, and which those are is not decided here (GUID-040699E3); under [XFH-DEFAULT] it is for all files. " + remedy;
    }

    /** What {@link #decided} throws at a point, or null where it is accepted, which is told at the end of the run. */
    private static String refused(String[] point, String place) {
        try {
            decided(point, place);
            return null;
        } catch (IllegalStateException e) {
            return e.getMessage();
        }
    }

    /** [MF] A program of COBOL 3.2 does not look at the keys, and no page tells what comes then: the point URR054, or, of level 10 alone, a plain refusal. */
    KeyedFile refusesOtherKeys(String why, boolean isPoint) {
        refusalOfOtherKeys = why;
        isRefusalPoint = isPoint;
        return this;
    }

    /** [MF] Before {@link #at}, for a READ or START without KEY. */
    KeyedFile unnamed() {
        isUnnamed = true;
        return this;
    }

    /** For a program which tells by the key which record it wants. */
    KeyedFile direct() {
        isDirect = true;
        return this;
    }

    /** For a program which has no room for larger numbers of records. */
    KeyedFile numbersUpTo(long largest) {
        largestNumber = Math.min(largest, LARGEST_NUMBER);
        return this;
    }

    @Override
    KeyedFile named(String name) {
        super.named(name);
        return this;
    }

    @Override
    KeyedFile nameNow(java.util.function.Supplier<String> name) {
        super.nameNow(name);
        return this;
    }

    @Override
    KeyedFile asWritten() {
        super.asWritten();
        return this;
    }

    @Override
    KeyedFile keepsRecord() {
        super.keepsRecord();
        return this;
    }

    @Override
    KeyedFile withStatus() {
        super.withStatus();
        return this;
    }

    @Override
    KeyedFile withRmStatuses() {
        super.withRmStatuses();
        return this;
    }

    @Override
    KeyedFile stopsDespiteStatus(int level) {
        super.stopsDespiteStatus(level);
        return this;
    }

    @Override
    KeyedFile allocatedAs(Allocated kind) {
        super.allocatedAs(kind);
        return this;
    }

    @Override
    KeyedFile mappedByMicroFocus(boolean external, Boolean windows, boolean item, MappingVersion version, boolean subpaths) {
        super.mappedByMicroFocus(external, windows, item, version, subpaths);
        return this;
    }

    @Override
    KeyedFile decidedBy(String[][] points) {
        super.decidedBy(points);
        return this;
    }

    @Override
    KeyedFile untoldOnOnePath() {
        super.untoldOnOnePath();
        return this;
    }

    /**
     * Of another dialect than Micro Focus: an OPEN which another run keeps out has this status, or ends the run if it is null. {@code together}: the files of the run on one
     * indexed file have its records together, as `OneWriter::has_one_store` of cobaltite-runtime tells.
     */
    KeyedFile forOneWriter(String refused, boolean together) {
        isForOneWriter = true;
        refusedStatus = refused;
        isTogether = together && !isRelative;
        return this;
    }

    /** Whether it has its records together with others of the run. A relative file of another dialect than Micro Focus always has, see {@link #sharer}. */
    private boolean hasOneStore() {
        return looksAtOnePath() || isTogether;
    }

    @Override
    KeyedFile sharesFile(Shares how) {
        super.sharesFile(how);
        return this;
    }

    @Override
    KeyedFile locksRecords(Locks by, boolean isMultiple, boolean onWrite, boolean detects, boolean retries) {
        super.locksRecords(by, isMultiple, onWrite, detects, retries);
        return this;
    }

    /** [MF] IDXFORMAT"21" (HRCDRHCDIR3N): see {@link #refuseOfRmCobol}. */
    KeyedFile ofRmCobol() {
        isRmCobol = true;
        return this;
    }

    @Override
    KeyedFile writesThrough() {
        super.writesThrough();
        return this;
    }

    @Override
    KeyedFile namesIn(String... encoding) {
        super.namesIn(encoding);
        return this;
    }

    @Override
    KeyedFile optional() {
        super.optional();
        return this;
    }

    @Override
    KeyedFile notOptional() {
        super.notOptional();
        return this;
    }

    @Override
    KeyedFile optionalForUpdate() {
        super.optionalForUpdate();
        return this;
    }

    @Override
    KeyedFile lengthsFrom(int smallest) {
        super.lengthsFrom(smallest);
        return this;
    }

    @Override
    KeyedFile fits(int from, int to) {
        super.fits(from, to);
        return this;
    }

    @Override
    KeyedFile checking(Cobol.Area record, String name) {
        super.checking(record, name);
        return this;
    }

    @Override
    KeyedFile withLength(long length) {
        super.withLength(length);
        return this;
    }

    @Override
    KeyedFile tooShort(boolean isTooShort) {
        super.tooShort(isTooShort);
        return this;
    }

    @Override
    KeyedFile over(String area) {
        super.over(area);
        return this;
    }

    @Override
    KeyedFile keepsModes() {
        super.keepsModes();
        return this;
    }

    @Override
    KeyedFile declaring(Declarative... all) {
        super.declaring(all);
        return this;
    }

    @Override
    KeyedFile declaringInSort(Declarative... all) {
        super.declaringInSort(all);
        return this;
    }

    @Override
    KeyedFile endingSort(Declarative... all) {
        super.endingSort(all);
        return this;
    }

    @Override
    KeyedFile asksForSecondOpen(String... point) {
        super.asksForSecondOpen(point);
        return this;
    }

    @Override
    KeyedFile unexpected() {
        super.unexpected();
        return this;
    }

    private boolean keepsArea() {
        return keepsRest && isRelative;
    }

    /** Whether there was no such record, or one already. */
    boolean isInvalidKey() {
        return status().startsWith("2");
    }

    /** The number of the record which was read or written last, in a relative file. */
    long number() {
        return number;
    }

    // -- open and close -----------------------------------------------------

    @Override
    void openingInput() {
        open(Mode.INPUT);
    }

    @Override
    void openingOutput() {
        open(Mode.OUTPUT);
    }

    @Override
    void openingExtend() {
        open(Mode.EXTEND);
    }

    @Override
    void openingInputOutput() {
        open(Mode.BOTH);
    }

    @Override
    boolean isOpen() {
        return mode != null;
    }

    // -- changes of two runs --------------------------------------------------

    /** A change of a relative or indexed file kept in the side file, or the side file itself for a run which has the data file alone. */
    private static final class Ledger {
        final RunRecords runs;
        final FileChannel channel;
        final Path sidePath;
        final boolean isWritable;
        RunRecords.Description desc;
        final long entriesAt;
        long at;
        final List<String> ordinals = new ArrayList<>();
        final Map<String, Long> numbers = new HashMap<>();
        long next;
        final long[] base;
        /** The time as a user in which this run has read it, see {@link RunRecords#time}. */
        private final int time;
        boolean hasHeader, hadEntries;
        final Map<Long, Integer> told = new HashMap<>();

        Ledger(RunRecords runs, FileChannel channel, Path sidePath, boolean isWritable, RunRecords.Description desc, long[] base) {
            this.runs = runs;
            this.channel = channel;
            this.sidePath = sidePath;
            this.isWritable = isWritable;
            this.desc = desc;
            this.base = base;
            this.time = runs == null ? 0 : runs.time();
            this.entriesAt = RunRecords.entriesAt(desc);
            this.at = entriesAt;
        }

        /** What `old` has read goes on in the side file which this run has joined since. */
        Ledger(Ledger old, RunRecords runs) {
            this(runs, runs.channel, old.sidePath, true, old.desc, old.base);
            at = old.at;
            ordinals.addAll(old.ordinals);
            numbers.putAll(old.numbers);
            next = old.next;
            hadEntries = old.hadEntries;
        }

        boolean isShared() {
            return runs != null;
        }

        /** Whether the run has been a user since it has this one. Another store of the run can have a later one of the same side file. */
        boolean isOfUser() {
            return runs.isUser() && time == runs.time();
        }
    }

    private static final String KEYED_LAYOUTS_DIFFER = "and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed: both can have it open (HRLHLHPDFA07), which is not done here then";

    private RunRecords.Description description() {
        // Where it does not fit the OPEN tells so, and not that the two describe the file in another way.
        return recorded != null && !hasFitted ? recorded.description() : description(size);
    }

    /** The attributes of an indexed file which are fixed when it is made. */
    private record FileKeys(int smallest, int largest, int kind, List<Key> keys) {
        RunRecords.Description description() {
            return describe(kind, largest, keys);
        }

        /** What comes before the records, as `beginning` of file_keys.rs: `orders` are those of the alternate keys, or null. */
        String beginning(String orders) {
            RunRecords.Description own = description();
            byte[] description = own.bytes();
            int length = DESCRIPTION + description.length;
            // A version which does not know this takes a file whose length does not fit for no file of its own.
            boolean isPadded = kind == 1 && (length + (orders == null ? 0 : orders.length())) % Math.max(1, largest) == 0;
            return recorded(own) + bytes(length + (isPadded ? 1 : 0)).substring(4) + (orders == null ? "\0" : "\1") + bytes(smallest)
                    + new String(description, StandardCharsets.ISO_8859_1) + (isPadded ? "\0" : "") + (orders == null ? "" : orders);
        }
    }

    /** How the content of an indexed file begins, as `Start` of file_keys.rs: `at` is where the orders or the records are. */
    private record Start(Begins how, FileKeys keys, boolean hasOrders, int at) { }

    private enum Begins {
        WITHOUT,
        LATER,
        BROKEN,
        WITH
    }

    private static Start startOf(String content) {
        Start without = new Start(Begins.WITHOUT, null, false, 0);
        if (content.length() < RECORDED.length()) {
            boolean isCut = content.length() >= 9 && (RECORDED.startsWith(content) || RECORDED_SPARSE.startsWith(content) || RECORDED_SPLIT.startsWith(content)
                    || ORDERS.startsWith(content));
            return isCut ? new Start(Begins.BROKEN, null, false, 0) : without;
        }
        if (content.startsWith(RECORDED) || content.startsWith(RECORDED_SPARSE) || content.startsWith(RECORDED_SPLIT)) {
            Start read = recordedIn(content);
            return read == null ? new Start(Begins.BROKEN, null, false, 0) : read;
        }
        return isLaterVersion(content) ? new Start(Begins.LATER, null, false, 0) : without;
    }

    /** Null if it cannot be right. */
    private static Start recordedIn(String content) {
        if (content.length() < DESCRIPTION + 13 || content.charAt(36) > 1) {
            return null;
        }
        long length = number("\0\0\0\0" + content.substring(32, 36), 0);
        long smallest = number(content, 37);
        int kind = content.charAt(DESCRIPTION);
        long largest = number(content, DESCRIPTION + 1);
        long count = number("\0\0\0\0" + content.substring(DESCRIPTION + 9, DESCRIPTION + 13), 0);
        boolean hasSizes = smallest >= 0 && largest <= Integer.MAX_VALUE && (kind == 1 ? smallest == largest : smallest <= largest);
        if (kind < 1 || kind > 4 || !hasSizes || count < 1 || count > 1024 || content.length() < length) {
            return null;
        }
        List<Key> keys = new ArrayList<>();
        int at = DESCRIPTION + 13;
        for (int i = 0; i < count; i++) {
            if (at + 17 > content.length()) {
                return null;
            }
            long from = number(content, at);
            long to = number(content, at + 8);
            if (from < 0 || from >= to || to > smallest) {
                return null;
            }
            int how = content.charAt(at + 16);
            boolean hasCharacter = (how & RunRecords.SPARSE) != 0;
            at += 17;
            if (hasCharacter && at == content.length()) {
                return null;
            }
            int sparse = hasCharacter ? content.charAt(at++) : Key.NOT_SPARSE;
            int[] more = {};
            if ((how & RunRecords.SPLIT) != 0) {
                long parts = at + 4 > content.length() ? 0 : number("\0\0\0\0" + content.substring(at, at + 4), 0);
                at += 4;
                if (parts < 1 || parts > RunRecords.MOST_PARTS || at + 16 * parts > content.length()) {
                    return null;
                }
                more = new int[2 * (int) parts];
                for (int part = 0; part < parts; part++, at += 16) {
                    long start = number(content, at);
                    long end = number(content, at + 8);
                    if (start < 0 || start >= end || end > smallest) {
                        return null;
                    }
                    more[2 * part] = (int) start + 1;
                    more[2 * part + 1] = (int) (end - start);
                }
            }
            keys.add(new Key("", (int) from + 1, (int) (to - from), (how & ~(RunRecords.SPARSE | RunRecords.SPLIT)) != 0, sparse, more));
        }
        if (length < at || length > at + 1 || length > at && content.charAt(at) != 0 || !content.startsWith(recorded(describe(kind, (int) largest, keys)))
                || keys.get(0).hasDuplicates() || keys.get(0).sparse() != Key.NOT_SPARSE) {
            return null;
        }
        return new Start(Begins.WITH, new FileKeys((int) smallest, (int) largest, kind, keys), content.charAt(36) == 1, (int) length);
    }

    /** The indexed files which this run made for programs of other dialects than Micro Focus, as `MADE` of cobaltite-runtime. */
    private static final Map<Path, Made> MADE = new HashMap<>();

    /** The keys in the order of the one which made the file, and what the file was when this run wrote it last. */
    private record Made(List<Key> keys, Stamp stamp) { }

    /** The name by which {@link #MADE} has this file: its own, or another one of it, a hard link. */
    private Path madeAt() {
        if (MADE.containsKey(realPath)) {
            return realPath;
        }
        return MADE.keySet().stream().filter(name -> {
            try {
                return Files.isSameFile(name, realPath);
            } catch (IOException e) {
                return false;
            }
        }).findFirst().orElse(realPath);
    }

    /** As `same_keys` there: the keys `ours` in the order of `theirs`, which are the same but for DUPLICATES; or null. */
    private static List<Key> sameKeys(List<Key> ours, List<Key> theirs) {
        List<Key> free = new ArrayList<>(ours);
        List<Key> order = new ArrayList<>();
        for (Key their : theirs) {
            int at = 0;
            while (at < free.size() && !isAtOnePlace(free.get(at), their)) {
                at++;
            }
            if (at == free.size()) {
                return null;
            }
            order.add(free.remove(at));
        }
        return free.isEmpty() && !order.isEmpty() && order.get(0) == ours.get(0) ? order : null;
    }

    private static boolean isAtOnePlace(Key a, Key b) {
        return a.position() == b.position() && a.length() == b.length() && a.sparse() == b.sparse() && java.util.Arrays.equals(a.more(), b.more());
    }

    private static boolean isSameKey(Key a, Key b) {
        return a.position() == b.position() && a.length() == b.length() && a.hasDuplicates() == b.hasDuplicates() && a.sparse() == b.sparse()
                && java.util.Arrays.equals(a.more(), b.more());
    }

    /** The place among the keys of the file of this one of the program, or -1. */
    private int numberInFile(int own) {
        for (int i = 0; i < keys.size(); i++) {
            if (isSameKey(described.get(own), keys.get(i))) {
                return i;
            }
        }
        return -1;
    }

    private boolean hasOtherRecordKey() {
        return !isRelative && numberInFile(0) != 0;
    }

    /** [MF] With NOKEYCHECK, for a statement which uses the record key without naming it where that is not the one of the file: URR055. */
    private void refuseOtherKey(String statement) {
        decided(point("URR055"), "not supported: " + statement + " of a record of the file " + name + " with NOKEYCHECK, which uses the record key"
                + " without naming it, as that is not the record key of the file: the page tells only that I/O which names such a key gets 3/9"
                + " (HRCDRHCDIR3Z)");
    }

    /** Before a READ or START by {@link #wantedKey}: that key in the file, or -1 for 39. */
    private int wantedInFile(String statement) {
        boolean unnamed = isUnnamed;
        isUnnamed = false;
        int found = isRelative ? 0 : numberInFile(wantedKey);
        // An alternate key of the program can be the record key of the file, and the other way; but only where it is named.
        if (found < 0 || unnamed && found > 0) {
            state = Reading.LOST;
            if (unnamed) {
                refuseOtherKey(statement);
            }
        }
        return found;
    }

    /** Whether a record of this length is none of those which the file was made for. */
    private boolean isOutside(int length) {
        return recorded != null && (length < recorded.smallest() || length > recorded.largest());
    }

    private FileKeys ownRecord() {
        return recordsKeys ? new FileKeys(smallest, size, kindOfRecords(), new ArrayList<>(described)) : null;
    }

    private void takeKeys(FileKeys found) {
        recorded = found;
        keys = found == null ? described : found.keys();
    }

    /** Before an OPEN: as `look` of cobaltite-runtime. Null, or the status; `tells`: a point which is accepted is told, and one which is not ends the run. */
    private String look(Mode newMode, boolean tells) {
        hasFitted = true;
        if (isRelative) {
            if (isGnuCobol && tells && newMode != Mode.OUTPUT && isIndexed(path)) {
                decided(point("UFI047"), ofGnuCobol(OpenMode.valueOf(newMode.name()), name, path, "RELATIVE"));
            }
            return null;
        }
        if (newMode == Mode.OUTPUT) {
            takeKeys(ownRecord());
            return null;
        }
        String first = "";
        if (Files.isRegularFile(path)) {
            try (InputStream in = Files.newInputStream(path)) {
                first = new String(in.readNBytes(20_000), StandardCharsets.ISO_8859_1);
            } catch (IOException e) {
                // The OPEN itself gives the status.
            }
        }
        String result = lookIn(first, newMode, tells);
        hasFitted = result == null;
        return result;
    }

    private String lookIn(String content, Mode newMode, boolean tells) {
        String opening = opening(newMode);
        Start start = startOf(content);
        takeKeys(start.keys());
        switch (start.how()) {
            case WITHOUT:
                return null;
            case BROKEN:
                return broken(newMode, tells);
            case LATER:
                if (tells) {
                    throw new IllegalStateException(opening + ": a later version of Cobaltite made it, whose record of the keys is not known here;"
                            + " it is left as it is");
                }
                return "39";
            default:
                break;
        }
        FileKeys file = start.keys();
        boolean hasSameSizes = file.largest() == size && file.smallest() == smallest;
        boolean isSameKind = file.kind() == kindOfRecords() && (isVarying || hasSameSizes);
        boolean isPart = !hasOtherRecordKey();
        for (int i = 0; i < described.size(); i++) {
            isPart &= numberInFile(i) >= 0;
        }
        boolean hasSameKeys = isPart && described.size() == keys.size();
        if (!recordsKeys) {
            // Of another dialect.
            if (hasSameKeys && isSameKind && hasSameSizes) {
                return null;
            }
            if (isGnuCobol && tells) {
                decided(point("UFI047"), opening + ": a program of Micro Focus made it, with other keys or record lengths than this program of GnuCOBOL has");
            }
            return "39";
        }
        if (!isSameKind) {
            return "39";
        }
        if (!hasSameKeys) {
            keysDiffer = refusalOfOtherKeys != null;
            if (unchecked() == null || unchecked() == Unchecked.AT_OPEN && !isPart) {
                return "39";
            }
        }
        if (!hasSameSizes && !accepts(point("UFI045"), tells, opening + ": its records were described with " + file.smallest() + " to " + file.largest()
                + " characters when it was made, and the program has " + smallest + " to " + size + ": they are fixed attributes (HRLHLHGLOS01), and"
                + " which of those an OPEN looks at is left to the system (HRLHLHPDFA07)")) {
            return "39";
        }
        return null;
    }

    private static boolean accepts(String[] point, boolean tells, String place) {
        if (tells) {
            decided(point, place);
        }
        return point[1].equals("accept");
    }

    /** The status of an OPEN of a file whose records do not fit. */
    private String unfit(Mode newMode) {
        return recorded != null && recorded.largest() <= size ? broken(newMode, true) : "39";
    }

    private String opening(Mode newMode) {
        return "not supported: OPEN " + CobolFile.shown(OpenMode.valueOf(newMode.name())) + " of " + name + " (" + path + ")";
    }

    /** A damaged file with the record of its keys. 9/041 is a status of Micro Focus alone; what GnuCOBOL gives is UFI047, and the others have 39. */
    private String broken(Mode newMode, boolean tells) {
        if (recordsKeys) {
            return BROKEN_INDEX;
        }
        if (isGnuCobol && tells) {
            decided(point("UFI047"), opening(newMode) + ": a program of Micro Focus made it, and it is damaged");
        }
        return "39";
    }

    /** [MF] KEYCHECK was written, and the file does not tell its keys: once for each file. */
    private void warnWithoutKeys() {
        if (asksForKeyCheck && recorded == null && TOLD_OF_KEYS.add(name + " " + path)) {
            System.err.println("warning: the keys of " + name + " (" + path + ") cannot be checked, as KEYCHECK asks (HRCDRHCDIR3Z): the file does not"
                    + " have the record of its keys, which one has that a program of Micro Focus makes here with OPEN OUTPUT:"
                    + " docs/using/indexed-files.md");
            System.err.flush();
        }
    }

    private int kindOfRecords() {
        return isRelative ? 0 : !isVarying ? 1 : isHeaded ? 4 : ownLength == 4 ? 2 : 3;
    }

    private RunRecords.Description description(int size) {
        return describe(kindOfRecords(), size, keys);
    }

    private static RunRecords.Description describe(int kind, int size, List<Key> keys) {
        long[] starts = new long[keys.size()], ends = new long[keys.size()];
        boolean[] duplicates = new boolean[keys.size()];
        int[] sparse = new int[keys.size()];
        long[][] more = new long[keys.size()][];
        for (int i = 0; i < keys.size(); i++) {
            Key k = keys.get(i);
            starts[i] = k.position() - 1;
            ends[i] = k.position() - 1 + k.length();
            duplicates[i] = k.hasDuplicates();
            sparse[i] = k.sparse();
            more[i] = new long[k.more().length];
            for (int part = 0; part < k.more().length; part += 2) {
                more[i][part] = k.more()[part] - 1;
                more[i][part + 1] = k.more()[part] - 1 + k.more()[part + 1];
            }
        }
        return new RunRecords.Description(kind, size, starts, ends, duplicates, sparse, more);
    }

    @Override
    long layout() {
        return description().number();
    }

    @Override
    String layoutsDiffer() {
        return ", " + KEYED_LAYOUTS_DIFFER;
    }

    @Override
    String checkEntryHeader(RunRecords runs) throws IOException {
        RunRecords.Header header = RunRecords.readHeader(runs.channel);
        if (header != null && !header.desc.same(description())) {
            return "not supported: OPEN " + CobolFile.shown(openedAs) + " of " + fileHere() + ": " + RunLock.beside(path, ".cobaltite-records")
                    + " describes the records in another way, " + KEYED_LAYOUTS_DIFFER;
        }
        return null;
    }

    private String headerDiffers(Mode newMode) {
        Path side = RunLock.beside(path, ".cobaltite-records");
        return "not supported: OPEN " + CobolFile.shown(OpenMode.valueOf(newMode.name())) + " of " + fileHere() + ": " + side
                + " describes the records in another way, " + KEYED_LAYOUTS_DIFFER;
    }

    private String differingState(Mode newMode, Path sidePath) {
        return "not supported: OPEN " + CobolFile.shown(OpenMode.valueOf(newMode.name())) + " of " + fileHere()
                + ": the data file does not have the length and checksum which it had when the changes in " + sidePath + " were written, so they cannot be applied";
    }

    private Ledger newLedger(RunRecords runs, FileChannel channel, Path sidePath, boolean isWritable, RunRecords.Description desc, long[] base) {
        Ledger l = new Ledger(runs, channel, sidePath, isWritable, desc, base);
        if (isRelative) {
            for (String key : dataOrder) {
                l.numbers.put(key, Long.parseLong(key));
            }
        } else {
            for (int i = 0; i < dataOrder.size(); i++) {
                String key = dataOrder.get(i);
                l.ordinals.add(key);
                l.numbers.put(key, (long) i);
            }
            l.next = dataOrder.size();
        }
        return l;
    }

    /** Before CLOSE of an open with a side file, or when this run alone has changes of a killed run: what the data file has, and the changes beside it. */
    private boolean setupLedger(long[] base, Mode newMode) {
        RunRecords.Description desc = description();
        Path sidePath = RunLock.beside(realPath, ".cobaltite-records");
        String show = CobolFile.shown(OpenMode.valueOf(newMode.name()));
        if (member != null) {
            RunRecords runs = member.runs;
            RunRecords.Turn turn;
            try {
                turn = runs.turn(true);
            } catch (IOException e) {
                openRefusal = "not supported: OPEN " + show + " of " + fileHere() + ": the changes beside it cannot be locked at " + sidePath + ": " + e.getMessage();
                return false;
            }
            try {
                Ledger l = newLedger(runs, runs.channel, sidePath, true, desc, base);
                // `joinRuns` looked at the header with the gate; what is not right here is an internal error.
                RunRecords.Header header;
                try {
                    header = RunRecords.readHeader(runs.channel);
                } catch (IOException e) {
                    openRefusal = "internal error: OPEN " + show + " of " + fileHere() + ": the header of the changes in " + sidePath + " cannot be read";
                    return false;
                }
                if (header != null) {
                    if (!header.desc.same(l.desc)) {
                        openRefusal = "internal error: OPEN " + show + " of " + fileHere() + ": another description in " + sidePath + " was accepted by joinRuns";
                        return false;
                    }
                    if (!(header.b[0] == 0 && header.b[1] == 0) && Arrays.equals(base, header.b)) {
                        RunRecords.beginAgain(runs.channel, l.desc, header.b);
                        l.base[0] = header.b[0];
                        l.base[1] = header.b[1];
                    } else if (!Arrays.equals(base, header.a)) {
                        openRefusal = differingState(newMode, sidePath);
                        return false;
                    }
                    l.hasHeader = true;
                }
                syncEntries(l, true);
                if (l.channel.size() > l.at && l.isWritable) {
                    RunRecords.cut(l.channel, l.at);
                }
                runs.hold();
                kept.ledger = l;
                return true;
            } catch (IOException e) {
                openRefusal = "not supported: OPEN " + show + " of " + fileHere() + ": the changes in " + sidePath + " cannot be read: " + e.getMessage();
                return false;
            } finally {
                turn.close();
            }
        }
        // No other run: the runs which can have the data file open are kept out by the lock.
        byte[] start = new byte[0];
        try {
            if (Files.isRegularFile(sidePath)) {
                try (FileChannel ch = FileChannel.open(sidePath, StandardOpenOption.READ)) {
                    start = RunRecords.readStart(ch);
                }
            }
        } catch (IOException e) {
            // As no file.
        }
        if (!Arrays.equals(start, RunRecords.HEADER)) {
            // Something else with the name stays: the OPEN tells it, see `warnWithoutRecords`.
            if (start.length > 0 && newMode != Mode.INPUT && !RunRecords.isForeign(sidePath)) {
                try {
                    Files.deleteIfExists(sidePath);
                } catch (IOException e) {
                    // It stays.
                }
            }
            return true;
        }
        FileChannel channel;
        boolean isWritable;
        try {
            channel = FileChannel.open(sidePath, StandardOpenOption.READ, StandardOpenOption.WRITE);
            isWritable = true;
        } catch (IOException e) {
            try {
                channel = FileChannel.open(sidePath, StandardOpenOption.READ);
                isWritable = false;
            } catch (IOException e2) {
                openRefusal = "not supported: OPEN " + show + " of " + fileHere() + ": the changes in " + sidePath + " cannot be read: " + e2.getMessage();
                return false;
            }
        }
        try {
            RunRecords.Header header;
            try {
                header = RunRecords.readHeader(channel);
            } catch (IOException e) {
                channel.close();
                openRefusal = "internal error: OPEN " + show + " of " + fileHere() + ": the header of the changes in " + sidePath + " cannot be read";
                return false;
            }
            if (header == null) {
                channel.close();
                openRefusal = "internal error: OPEN " + show + " of " + fileHere() + ": the header of the changes in " + sidePath + " cannot be read";
                return false;
            }
            Ledger l = newLedger(null, channel, sidePath, isWritable, desc, base);
            if (!header.desc.same(l.desc)) {
                channel.close();
                openRefusal = headerDiffers(newMode);
                return false;
            }
            boolean hasB = !(header.b[0] == 0 && header.b[1] == 0) && Arrays.equals(base, header.b);
            if (!hasB && !Arrays.equals(base, header.a)) {
                channel.close();
                openRefusal = differingState(newMode, sidePath);
                return false;
            }
            RunRecords.Entries entries = RunRecords.readEntries(channel, l.entriesAt, l.desc.largest);
            if (entries.cut && isWritable) {
                RunRecords.cut(channel, entries.end);
            }
            if (hasB) {
                l.base[0] = header.b[0];
                l.base[1] = header.b[1];
                l.hasHeader = true;
                if (isWritable) {
                    RunRecords.beginAgain(channel, l.desc, header.b);
                    l.at = l.entriesAt;
                } else {
                    l.at = entries.end;
                }
            } else {
                for (RunRecords.Entry entry : entries.list) {
                    applyEntry(entry, l);
                }
                l.hasHeader = true;
                l.hadEntries = !entries.list.isEmpty();
                l.at = entries.end;
            }
            kept.ledger = l;
            return true;
        } catch (IOException e) {
            try {
                channel.close();
            } catch (IOException ignored) {
                // It is not open.
            }
            openRefusal = "not supported: OPEN " + show + " of " + fileHere() + ": the changes in " + sidePath + " cannot be read: " + e.getMessage();
            return false;
        }
    }

    /** What a file which joins the records of another one does with the changes beside the data file, as `Joins` of cobaltite-runtime. */
    private enum Joins { AS_IT_IS, BEGINS, MOVES }

    /** As `joins_changes` there. */
    private Joins joinsChanges(Content theirs) {
        if (member == null || !microFocus || isWritten(theirs)) {
            return Joins.AS_IT_IS;
        }
        if (theirs.ledger == null) {
            return Joins.BEGINS;
        }
        // The side file can be the one which this run has held since it was a user, and others can have changed it meanwhile.
        return theirs.ledger.runs == member.runs && theirs.ledger.isOfUser() ? Joins.AS_IT_IS : Joins.MOVES;
    }

    /**
     * As `move_ledger` there: the changes which were read go on in the side file which this OPEN has joined, or this begins with the data file, whose state is
     * `now`, if the last user of the side file has put them into it. That can be the state before them too, if they took each other back.
     */
    private boolean moveLedger(Mode newMode, long[] now) {
        Ledger old = kept.ledger;
        if (!Arrays.equals(old.base, now) || RunRecords.isSaved(old.channel, old.at, now)) {
            kept.ledger = null;
            if (!setupLedger(now, newMode)) {
                kept.ledger = old;
                return false;
            }
            leave(old);
            return true;
        }
        try (RunRecords.Turn turn = member.runs.turn(true)) {
            Ledger l = new Ledger(old, turn.runs);
            syncEntries(l, true);
            if (l.hadEntries && !l.hasHeader) {
                // The last user would have put them into the data file, and told it in the side file.
                throw new IOException("they are gone, as something else removed the file");
            }
            l.runs.hold();
            kept.ledger = l;
        } catch (IOException e) {
            openRefusal = "not supported: OPEN " + CobolFile.shown(OpenMode.valueOf(newMode.name())) + " of " + fileHere() + ": the changes in " + old.sidePath
                    + " cannot be read: " + e.getMessage();
            return false;
        }
        leave(old);
        return true;
    }

    /** The side file of `old` is not used any more by this run, but for the one which it has joined. */
    private void leave(Ledger old) {
        if (old.isShared()) {
            old.runs.letGo();
        } else {
            member.runs.adopt(old.channel);
        }
    }

    /** Applies the entries which are in the side file and which this run has not seen yet. */
    private void syncEntries(Ledger l, boolean alone) throws IOException {
        if (l == null || !l.isShared()) {
            return;
        }
        if (!l.hasHeader) {
            byte[] start = RunRecords.readStart(l.channel);
            if (!Arrays.equals(start, RunRecords.HEADER)) {
                return;
            }
            RunRecords.Header header = RunRecords.readHeader(l.channel);
            if (header == null) {
                return;
            }
            if (!header.desc.same(l.desc)) {
                // Descriptions which only read a relative file can have several record lengths. The run which wrote these has looked whether the data file is as it
                // describes it.
                int length = isRelative ? lengthsOf(kept).filter(n -> description(n).same(header.desc)).findFirst().orElse(-1) : -1;
                if (length < 0) {
                    throw new IOException("the changes beside the file describe the records in another way");
                }
                kept.size = length;
                l.desc = header.desc;
            }
            boolean isB = !(header.b[0] == 0 && header.b[1] == 0) && Arrays.equals(l.base, header.b);
            if (isB) {
                RunRecords.Entries all = RunRecords.readEntries(l.channel, l.entriesAt, l.desc.largest);
                if (all.cut && alone && l.isWritable) {
                    RunRecords.cut(l.channel, all.end);
                }
                // No run comes here: only the last CLOSE writes the state after the changes, while no other run has the file open, and who opens it later
                // has looked at the header at OPEN.
                if (alone && l.isWritable) {
                    RunRecords.beginAgain(l.channel, l.desc, header.b);
                }
                l.base[0] = header.b[0];
                l.base[1] = header.b[1];
                l.hasHeader = true;
                l.hadEntries = false;
                l.at = alone && l.isWritable ? l.entriesAt : all.end;
                return;
            }
            if (!Arrays.equals(l.base, header.a)) {
                throw new IOException("the data file does not have the state the changes began with");
            }
            l.hasHeader = true;
        } else if (!l.isOfUser() && RunRecords.isCut(l.channel, l.at)) {
            // As there: they are in the data file, and another run has begun again with that.
            l.hadEntries = false;
            return;
        }
        RunRecords.Entries entries = RunRecords.readEntries(l.channel, l.at, l.desc.largest);
        for (RunRecords.Entry entry : entries.list) {
            applyEntry(entry, l);
        }
        if (!entries.list.isEmpty()) {
            l.hadEntries = true;
        }
        l.at = entries.end;
        if (entries.cut && alone && l.isWritable) {
            RunRecords.cut(l.channel, l.at);
        }
    }

    /** Applies an entry of another run or of a killed run to the records of the open file. */
    private void applyEntry(RunRecords.Entry entry, Ledger l) {
        String record = new String(entry.record, StandardCharsets.ISO_8859_1);
        if (isRelative) {
            String key = numberKey(entry.number);
            switch (entry.kind) {
                case RunRecords.WRITE -> {
                    add(key, record);
                    lengths.put(key, (int) entry.length);
                    kept.slots = Math.max(kept.slots, entry.number);
                    l.numbers.put(key, entry.number);
                }
                case RunRecords.REWRITE -> {
                    add(key, record);
                    lengths.put(key, (int) entry.length);
                    l.numbers.put(key, entry.number);
                }
                case RunRecords.DELETE -> removeRecord(key);
                default -> { }
            }
            return;
        }
        switch (entry.kind) {
            case RunRecords.WRITE -> {
                if (record.length() < keys.get(0).end()) {
                    return;
                }
                String key = keys.get(0).in(record);
                while (l.ordinals.size() <= entry.number) {
                    l.ordinals.add(null);
                }
                l.ordinals.set((int) entry.number, key);
                l.numbers.put(key, entry.number);
                l.next = Math.max(l.next, entry.number + 1);
                add(key, record);
            }
            case RunRecords.REWRITE -> {
                String key = l.ordinals.size() > entry.number ? l.ordinals.get((int) entry.number) : null;
                if (key != null) {
                    add(key, record);
                }
            }
            case RunRecords.DELETE -> {
                String key = l.ordinals.size() > entry.number ? l.ordinals.get((int) entry.number) : null;
                if (key != null) {
                    removeRecord(key);
                    l.ordinals.set((int) entry.number, null);
                }
            }
            default -> { }
        }
    }

    private void removeRecord(String first) {
        String old = records.remove(first);
        if (old == null) {
            return;
        }
        lengths.remove(first);
        for (int i = 0; i < orders.size(); i++) {
            removeEntry(i, valueOf(i, first, old), first);
        }
    }

    /** Adds a change to the side file, if the open file has one, and remembers where the record is. */
    private void recordChange(int kind, String key, long number, String record, long length) throws IOException {
        Ledger l = kept.ledger;
        if (l == null) {
            return;
        }
        if (!l.isWritable) {
            throw new IOException("the changes beside the file cannot be written");
        }
        long place;
        if (kind == RunRecords.WRITE) {
            place = isRelative ? number : l.next;
        } else {
            Long had = l.numbers.get(key);
            if (had == null) {
                throw new IOException("the record has no place in the changes beside the file");
            }
            place = had;
        }
        byte[] bytes = record == null ? new byte[0] : record.getBytes(StandardCharsets.ISO_8859_1);
        RunRecords.Entry entry = new RunRecords.Entry(kind, place, length, bytes);
        if (!l.hasHeader) {
            // The header is of the one who writes it: the file on the disk will be written by its record length.
            l.desc = description();
            RunRecords.writeHeader(l.channel, new RunRecords.Header(l.desc, l.base, new long[] {0, 0}));
            RunRecords.writeVersion2(l.channel);
            l.hasHeader = true;
            l.at = l.entriesAt;
        }
        l.at = RunRecords.appendEntry(l.channel, l.at, entry);
        l.hadEntries = true;
        if (putsThrough()) {
            RunRecords.syncData(l.channel);
        }
        if (kind == RunRecords.WRITE) {
            if (isRelative) {
                l.numbers.put(key, place);
            } else {
                while (l.ordinals.size() <= place) {
                    l.ordinals.add(null);
                }
                l.ordinals.set((int) place, key);
                l.numbers.put(key, place);
                l.next = Math.max(l.next, place + 1);
            }
        } else if (kind == RunRecords.REWRITE) {
            l.numbers.put(key, place);
        }
    }

    /** The place under which the runs count the record of {@code key} for its lock. */
    private Long lockNumber(Ledger l, String key) {
        if (l == null) {
            return null;
        }
        if (isRelative) {
            try {
                return Long.parseLong(key);
            } catch (NumberFormatException e) {
                return null;
            }
        }
        return l.numbers.get(key);
    }

    /** Tells the other runs which locks this run has now on the records of the file. */
    private void publishLocks(Ledger l) {
        if (l == null || !l.isShared()) {
            return;
        }
        Map<Long, Integer> want = new HashMap<>();
        for (Map.Entry<String, List<Lock>> e : locks().entrySet()) {
            Long number = lockNumber(l, e.getKey());
            if (number == null) {
                continue;
            }
            int sets = CobolFile.setsOf(e.getValue());
            if (sets != 0) {
                want.put(number, sets);
            }
        }
        if (want.equals(l.told)) {
            return;
        }
        RunRecords.Turn turn;
        try {
            turn = l.runs.turn(true);
        } catch (IOException e) {
            return;
        }
        try {
            for (Map.Entry<Long, Integer> e : want.entrySet()) {
                Integer had = l.told.get(e.getKey());
                if (had == null || !had.equals(e.getValue())) {
                    l.runs.publish(e.getKey(), e.getValue());
                }
            }
            for (Map.Entry<Long, Integer> e : l.told.entrySet()) {
                if (!want.containsKey(e.getKey())) {
                    l.runs.publish(e.getKey(), 0);
                }
            }
            l.told.clear();
            l.told.putAll(want);
        } catch (IOException e) {
            // It stays as it was told.
        } finally {
            turn.close();
        }
    }

    @Override
    void publishFreed() {
        publishLocks(kept.ledger);
    }

    /** COMMIT, ROLLBACK and UNLOCK: frees the locks of this file, and tells the other runs with the gate. */
    @Override
    void freeRecords(boolean byUnlock) {
        Ledger l = kept.ledger;
        if (l == null || !l.isShared() || !isOpen()) {
            super.freeRecords(byUnlock);
            return;
        }
        RunRecords.Turn turn;
        try {
            turn = l.runs.turn(true);
        } catch (IOException e) {
            super.freeRecords(byUnlock);
            return;
        }
        try {
            syncEntries(l, true);
            freeAll();
            if (byUnlock) {
                doubt(Doubt.UNLOCKED, false);
            }
            publishLocks(l);
        } catch (IOException e) {
            freeAll();
            if (byUnlock) {
                doubt(Doubt.UNLOCKED, false);
            }
            publishLocks(l);
        } finally {
            turn.close();
        }
    }

    /** Takes the gate of the other runs which share the file, applies what they changed since, runs {@code work}, and tells them the locks. */
    private <T> T gated(String statement, java.util.function.Supplier<T> work, T failed) {
        try {
            return throughGate(statement, work, failed);
        } finally {
            // Whether or not it was looked at: what the statement said of its key is not for the next one.
            isUnnamed = false;
        }
    }

    private <T> T throughGate(String statement, java.util.function.Supplier<T> work, T failed) {
        Ledger l = kept.ledger;
        if (!isOpen() || l == null || !l.isShared()) {
            return work.get();
        }
        RunRecords.Turn turn;
        try {
            turn = l.runs.turn(mode == Mode.BOTH);
        } catch (IOException e) {
            return failed;
        }
        try {
            syncEntries(l, mode == Mode.BOTH);
            T out = work.get();
            publishLocks(l);
            return out;
        } catch (IOException e) {
            throw new IllegalStateException("not supported: " + statement + " of a record of the file " + fileName()
                    + ": the changes beside the data file cannot be read: " + e.getMessage());
        } finally {
            turn.close();
        }
    }

    private boolean isRmCobol;
    /** The files of {@link #warnOfRmCobol} which were told. */
    private static final Set<Path> TOLD_OF_RM_COBOL = new HashSet<>();

    /** As `refused_file` of rm_cobol.rs in cobaltite-runtime: an indexed file of RM/COBOL is told by its mark, and left as it is. */
    private void refuseOfRmCobol() {
        if (!isRmCobol || !Files.isRegularFile(path)) {
            return;
        }
        byte[] start;
        try (InputStream in = Files.newInputStream(path)) {
            start = in.readNBytes(10);
        } catch (IOException e) {
            // The OPEN itself gives the status.
            return;
        }
        if (start.length == 10 && new String(start, 6, 4, StandardCharsets.ISO_8859_1).equals("RMKF")) {
            throw new IllegalStateException("not supported: opening " + name + " (" + path + ") with IDXFORMAT\"21\": it has RMKF at its"
                    + " 7th byte, as an indexed file of RM/COBOL or Visual COBOL has, and such files are not read or written here; it is left"
                    + " as it is (HRCDRHCDIR3N, GUID-8F9ACEE9). If Cobaltite wrote it, and these are letters of its first record,"
                    + " IDXFORMAT\"0\" opens it");
        }
    }

    /** As `warn` there: once for each file. */
    private void warnOfRmCobol() {
        if (isRmCobol && !isMissing && TOLD_OF_RM_COBOL.add(realPath)) {
            System.err.println("warning: the indexed file " + name + " (" + path + ") is kept in a format of Cobaltite's own, not in that of"
                    + " RM/COBOL which IDXFORMAT\"21\" asks for: RM/COBOL and Visual COBOL cannot read it, and files which they wrote cannot"
                    + " be read or written here (HRCDRHCDIR3N)");
            System.err.flush();
        }
    }

    private void open(Mode newMode) {
        if (isOpen()) {
            done("opening", "41");
            return;
        }
        if (isNameless(isGnuCobol)) {
            return;
        }
        String result;
        try {
            keysDiffer = false;
            result = load(newMode);
            // [MF] NOKEYCHECK, and a file which does not tell its keys: as `refused_open` of cobaltite-runtime.
            if (result.equals("39") && keysDiffer && unchecked() != null) {
                decided(point("URR055"), "not supported: OPEN of " + name + " with NOKEYCHECK, as the keys of its records do not match those of the"
                        + " program: its page tells only that I/O which names such a key gets 3/9, not what other I/O does with the file"
                        + " (HRCDRHCDIR3Z)");
            }
            if (result.equals("39") && keysDiffer && refusalOfOtherKeys != null) {
                if (isRefusalPoint) {
                    // No level accepts it (docs/unspecified-behaviour.md).
                    decided(point("URR054"), refusalOfOtherKeys);
                }
                throw new IllegalStateException(refusalOfOtherKeys);
            }
            if (openRefusal != null) {
                String why = openRefusal;
                openRefusal = null;
                throw new IllegalStateException(why);
            }
            if (result.equals("00") || result.equals("05")) {
                mode = newMode;
                takeLength(newMode);
                OPEN.add(this);
                staysAlone();
                // One who only reads undoes nothing of what others write.
                if (!isMissing && newMode != Mode.INPUT) {
                    warnUnlocked();
                }
                warnWithoutRecords();
                if (!isMissing) {
                    warnForeign(path);
                }
                warnOfRmCobol();
                if (!isMissing) {
                    warnForeign(path);
                }
            }
        } finally {
            // It is not open, or there is no file.
            if (mode == null || isMissing) {
                freeForRuns();
            }
        }
        done("opening", result);
    }

    private String load(Mode newMode) {
        String content = "";
        dataOrder = new ArrayList<>();
        isInDirectory = false;
        isMissing = false;
        isUncreated = false;
        boolean wasMissing = false;
        boolean hasOneStore = !isRelative && hasOneStore();
        KeyedFile other = null;
        boolean isByAnother = false;
        lockedRecord = null;
        Stamp now = null;
        try {
            path = path();
            decideOpen(path, OpenMode.valueOf(newMode.name()));
            refuseFolderName(path, newMode == Mode.OUTPUT || newMode != Mode.INPUT && isOptional(OpenMode.valueOf(newMode.name())));
            refuseOfRmCobol();
            look(newMode, false);
            if (isLockedAt(path, OpenMode.valueOf(newMode.name()))) {
                return FILE_LOCKED;
            }
            if (!isTakenFromRuns(path)) {
                return refusedByRuns();
            }
            InPlace.Left left = InPlace.left(RunLock.resolved(path));
            if (left != null) {
                Path copy = left.copy;
                String at = "not supported: OPEN " + CobolFile.shown(OpenMode.valueOf(newMode.name())) + " of " + fileHere() + ": ";
                if (left.stranger != null) {
                    throw new IllegalStateException(at + "by " + left.note + " a run was broken off while it wrote the file where it is, or is writing it now, so it can"
                            + " have parts of its old and its new content; the file was not opened. But this is from the user " + left.stranger + ", not from that of this"
                            + " run, root or the owner of the file, and everybody can make files in " + InPlace.OF_NAMES + ". Only if " + left.stranger + " says that " + copy
                            + " is from a run of theirs, copy that over the file; else delete " + left.note + ", or have " + left.stranger + " or root delete it");
                }
                throw new IllegalStateException(at + "a run was broken off"
                        + " while it wrote the file where it is, or is writing it now, so it can have parts of its old and its new content; the file was not opened."
                        + " All of the new content is in " + copy + ". Copy that over the file (cp " + copy + " " + path + ", which keeps other names of the"
                        + " file), or delete " + copy + " to go on with the file as it is");
            }
            // Something else can have put it there while this run waited for the lock.
            refuseOfRmCobol();
            String differs = look(newMode, true);
            if (differs != null) {
                return differs;
            }
            // [MF] "OPEN attempted on a file which does not support the open mode" (HRLHLPDF613U907): CLOSE could not write it.
            if (microFocus && (newMode == Mode.BOTH || newMode == Mode.EXTEND) && Files.isRegularFile(path) && !Files.isWritable(path)) {
                return "37";
            }
            // Only now, as another run can have made it before this one had the lock.
            wasMissing = isOptional(OpenMode.valueOf(newMode.name())) && newMode != Mode.OUTPUT && Files.notExists(path);
            isMissing = wasMissing && newMode == Mode.INPUT;
            isInDirectory = isGnuCobol && isRelative && newMode == Mode.INPUT && Files.isDirectory(path);
            realPath = RunLock.resolved(path);
            // Of another dialect than Micro Focus: a file which the run has open by another record length is not opened a second time.
            FileLength theirs = isForOneWriter ? describedOtherwise(newMode) : null;
            if (theirs != null) {
                if (isGnuCobol) {
                    throw new IllegalStateException(otherLengthText(newMode, theirs));
                }
                return "39";
            }
            // Before the file is read, so that a change after that is seen.
            now = hasOneStore ? Stamp.of(realPath) : null;
            if (hasOneStore() && !isMissing && !isInDirectory) {
                Found found = found(now, newMode);
                if (found.differs()) {
                    keysDiffer = !isRelative;
                    return "39";
                }
                other = isRelative ? null : found.file();
                // One which can change a relative file writes it by its own record length. The records were read by another one, for a file which is closed since:
                // the data file has to fit this one too, as if it were alone.
                isByAnother = isRelative && (newMode == Mode.BOTH || newMode == Mode.EXTEND) && found.file() != null && found.file().kept.size != size;
            }
            if (isInDirectory || isMissing) {
                // GnuCOBOL opens a directory for input as a relative file without records, and fails to read on.
            } else if (Files.isDirectory(path)) {
                // GnuCOBOL cannot open it as an indexed file at all.
                return isGnuCobol && !isRelative ? "30" : microFocus && newMode == Mode.OUTPUT ? IS_FOLDER : "37";
            } else if (wasMissing || newMode == Mode.OUTPUT && microFocus && unlocked != null) {
                // Made if it is not there, and never emptied: another run can have made it meanwhile, or have it open.
                RunLock alone = wasMissing ? aloneToMake(path) : null;
                try {
                    FileChannel.open(path, StandardOpenOption.WRITE, StandardOpenOption.CREATE).close();
                    content = wasMissing ? new String(Files.readAllBytes(path), StandardCharsets.ISO_8859_1) : "";
                    if (wasMissing && content.isEmpty() && !isRelative && recordsKeys) {
                        content = ownRecord().beginning(null);
                        Files.write(path, content.getBytes(StandardCharsets.ISO_8859_1));
                    }
                } finally {
                    if (alone != null) {
                        alone.free();
                    }
                }
            } else if (newMode == Mode.OUTPUT) {
                content = recorded == null ? "" : recorded.beginning(null);
                Files.write(path, content.getBytes(StandardCharsets.ISO_8859_1));
            } else if (other != null && joinsChanges(other.kept) == Joins.AS_IT_IS) {
                // Its records are those of the other one.
                Files.newInputStream(path).close();
            } else {
                content = new String(InPlace.read(path), StandardCharsets.ISO_8859_1);
            }
        } catch (NotAllocated e) {
            return "98";
        } catch (MappingStatus e) {
            return e.status;
        } catch (NoSuchFileException e) {
            if (isGnuCobol && isRelative && wasMissing && newMode == Mode.BOTH) {
                isUncreated = true;
                isMissing = true;
            } else {
                // The directory is missing if the file is to be created.
                return !(newMode == Mode.OUTPUT || wasMissing) ? "35" : microFocus ? NO_FOLDER : "30";
            }
        } catch (AccessDeniedException e) {
            return "37";
        } catch (IOException | InvalidPathException e) {
            return newMode != Mode.INPUT && isReadOnlyFileSystem(e) ? "37" : "30";
        }
        if (newMode == Mode.OUTPUT) {
            // It empties the file: changes which were kept beside the old one have nothing to be applied to.
            try {
                Path side = RunLock.beside(path, ".cobaltite-records");
                if (!RunRecords.isForeign(side)) {
                    Files.deleteIfExists(side);
                }
            } catch (IOException e) {
                // The file stays without the changes of the new one.
            }
        }
        if (!isRelative && !content.isEmpty()) {
            // It was made here, or by another run since it was looked at.
            String differs = lookIn(content, newMode, false);
            hasFitted = differs == null;
            if (differs != null) {
                return differs;
            }
            warnWithoutKeys();
        }
        if (isTogether && recorded == null) {
            // The orders of the records are by the places of the keys of the one which has them, or made the file.
            Made made = newMode == Mode.OUTPUT || now == null ? null : MADE.get(madeAt());
            List<Key> theirs = other != null ? other.keys : made != null && now.equals(made.stamp()) ? made.keys() : null;
            List<Key> order = theirs == null ? null : sameKeys(described, theirs);
            keys = order == null ? described : order;
        }
        long[] dataState = {content.length(), RunRecords.sum(content.getBytes(StandardCharsets.ISO_8859_1))};
        if (isRelative && !isInDirectory && !isMissing) {
            // Another description which has the file open gives the records, whose slots may be of another size.
            other = sharer();
        }
        Joins joins = other == null ? Joins.AS_IT_IS : joinsChanges(other.kept);
        share(new Content());
        kept.size = size;
        // It was made or emptied here.
        kept.stamp = hasOneStore && (wasMissing || newMode == Mode.OUTPUT) ? Stamp.of(realPath) : now;
        for (int i = 0; i < Math.max(1, keys.size()); i++) {
            orders.add(new TreeMap<>());
        }
        kept.slots = isRelative ? (content.length() + 7 + size) / (8 + size) : 0;
        if (isByAnother && !takeNumbered(content)) {
            return "39";
        }
        // An indexed file which begins with the changes needs the order of the data file for that.
        if (other == null ? !(isRelative ? takeNumbered(content) : takeRecords(content)) : joins != Joins.AS_IT_IS && !isRelative && !takeRecords(content)) {
            if (recorded == null && hasOneLength(content)) {
                System.err.println("warning: " + placeOrName() + " is an indexed file whose records all have " + size
                        + " characters, not one with records of several lengths. Older versions of the Java runtime wrote such files:"
                        + " docs/using/java-files.md tells how to convert it");
                System.err.flush();
            }
            return isRelative ? "39" : unfit(newMode);
        }
        if (other != null) {
            if (newMode == Mode.OUTPUT) {
                other.kept.records.clear();
                other.kept.lengths.clear();
                other.kept.orders.forEach(TreeMap::clear);
                other.kept.slots = 0;
            }
            share(other.kept);
            if (newMode == Mode.OUTPUT && !isRelative) {
                // It is another file now, which the next one has to find.
                kept.stamp = Stamp.of(realPath);
            }
            if (newMode != Mode.INPUT) {
                kept.size = size;
            }
            if (isRelative) {
                dataOrder = new ArrayList<>(records.keySet());
            }
            if (joins == Joins.MOVES && !moveLedger(newMode, dataState)) {
                return "30";
            }
        }
        if ((other == null || joins == Joins.BEGINS) && kept.ledger == null && microFocus && !isMissing && !isInDirectory) {
            if (!setupLedger(dataState, newMode)) {
                return "30";
            }
        }
        kept.wasWritable |= newMode != Mode.INPUT;
        if (isTogether && (wasMissing || newMode == Mode.OUTPUT) && !isMissing) {
            MADE.put(madeAt(), new Made(keys, kept.stamp));
        }
        // What was left there is replaced by CLOSE.
        isChanged = newMode == Mode.OUTPUT && microFocus && unlocked != null;
        readBy = 0;
        positions = new Entry[orders.size()];
        state = Reading.OPENED;
        if (knowsPosition() && !orders.get(0).isEmpty()) {
            positions[0] = orders.get(0).firstKey();
        }
        lastRead = null;
        lastWritten = newMode == Mode.EXTEND && !isGnuCobol && !records.isEmpty() ? records.lastKey() : null;
        isNew = true;
        return wasMissing ? "05" : "00";
    }

    private void share(Content shared) {
        kept = shared;
        records = shared.records;
        lengths = shared.lengths;
        orders = shared.orders;
    }

    /** Another description which has the same relative file open. */
    private KeyedFile sharer() {
        for (CobolFile file : OPEN) {
            // [MF] Not by another name of the file, a hard link: see `isLockedAt`.
            if (file != this && file instanceof KeyedFile other && other.isRelative && (looksAtOnePath() ? realPath.equals(other.realPath) : isSame(other.path))) {
                return other;
            }
        }
        return null;
    }

    /** What an OPEN finds, as `Found` of cobaltite-runtime: the file whose records it joins, or null; or it is open with other keys or lengths, and one of the two can change it. */
    private record Found(KeyedFile file, boolean differs) { }

    /** The open files of the run on the same file, relative with relative and indexed with indexed. */
    private Stream<KeyedFile> sameFile() {
        return OPEN.stream().filter(file -> file != this && file instanceof KeyedFile other && other.isRelative == isRelative && !other.isMissing
                && isSame(other.path)).map(file -> (KeyedFile) file);
    }

    private FileLength ownLengthOfFile(Mode newMode) {
        return new FileLength(isRelative && kept != null ? kept.size : size, !isRelative && kindOfRecords() != 1, name, newMode == Mode.OUTPUT);
    }

    /** Once it is open. A file which was made anew has this length from now on, also for those which still read it. */
    private void takeLength(Mode newMode) {
        length = ownLengthOfFile(newMode);
        if (newMode == Mode.OUTPUT) {
            sameFile().forEach(other -> other.length = length);
        }
    }

    /** As `described_otherwise` of cobaltite-runtime: the length by which the run has the file open, if the description of this OPEN has another one, or null. */
    private FileLength describedOtherwise(Mode newMode) {
        List<KeyedFile> same = sameFile().toList();
        if (newMode == Mode.OUTPUT && same.stream().allMatch(file -> file.mode == Mode.INPUT)) {
            return null;
        }
        boolean isVaryingHere = !isRelative && kindOfRecords() != 1;
        FileLength found = null;
        for (KeyedFile file : same) {
            FileLength theirs = file.length;
            boolean isOtherType = !isRelative && theirs.isVarying != isVaryingHere;
            boolean goesOn = isGnuCobol && !isRelative && theirs.isVarying && isVaryingHere;
            if ((theirs.largest != size || isOtherType) && !goesOn) {
                found = theirs;
            }
        }
        return found;
    }

    private String withLength(int largest, boolean isVaryingThere) {
        if (isRelative) {
            return "with a longest record of " + largest + " characters";
        }
        return isVaryingThere ? "with records of several lengths, up to " + largest + " characters" : "with records of " + largest + " characters";
    }

    /** As `other_length_text` of cobaltite-runtime. */
    private String otherLengthText(Mode newMode, FileLength theirs) {
        String has = theirs.isMade ? ", made anew by the file " + theirs.by : " by the file " + theirs.by;
        String what = isRelative ? "cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one"
                : "cobc 3.2 opens it too, as its file has the length of each record, which the file here does not have for records of one length";
        String records = isRelative ? "longest record" : "records";
        String remedy = theirs.isMade ? "Open it by a description with the " + records + " of the file " + theirs.by
                : "Give both files the " + records + " with which the data file was made. To use " + (isRelative ? "another one" : "others")
                        + ", copy the records into a new file first";
        return "not supported: OPEN " + CobolFile.shown(OpenMode.valueOf(newMode.name())) + " of the file " + name + " (" + path + ") "
                + withLength(size, !isRelative && kindOfRecords() != 1) + ", while the run has it open" + has + " " + withLength(theirs.largest, theirs.isVarying) + ": " + what
                + ". The file was not opened. " + remedy;
    }

    /** [MF] As `store_at` of cobaltite-runtime, for the file at {@link #realPath}, whose stamp is `now`. */
    private Found found(Stamp now, Mode newMode) {
        if (isRelative) {
            KeyedFile other = sharer();
            boolean differs = other != null && lengthsOf(other.kept).anyMatch(n -> n != size) && (newMode != Mode.INPUT || isWritten(other.kept));
            return new Found(differs ? null : other, differs);
        }
        // Nobody else has a file of Micro Focus which is opened OUTPUT (HRLHLHPDFA07).
        if (now == null || newMode == Mode.OUTPUT && !isTogether) {
            return new Found(null, false);
        }
        List<KeyedFile> all = withStore(now);
        // Those who only read keep the records which they had at their OPEN. One which can write would put the old ones over the new file at its CLOSE, so OUTPUT
        // empties its store too.
        if (newMode == Mode.OUTPUT && all.stream().noneMatch(file -> isWritten(file.kept))) {
            return new Found(null, false);
        }
        if (all.stream().anyMatch(file -> !isDescribedAs(file) && (newMode != Mode.INPUT || isWritten(file.kept)))) {
            return new Found(null, true);
        }
        return new Found(all.stream().filter(this::isDescribedAs).findFirst().orElse(null), false);
    }

    /** As `joins` of cobaltite-runtime and what `is_locked` there does with it. */
    @Override
    String apartFrom(CobolFile other, Path at, OpenMode newMode) {
        if (!hasFitted) {
            return "";
        }
        realPath = RunLock.resolved(at);
        Found found = found(isRelative ? null : Stamp.of(realPath), Mode.valueOf(newMode.name()));
        if (found.differs()) {
            return "";
        }
        KeyedFile theirs = (KeyedFile) other;
        if (found.file() != null && found.file().kept == theirs.kept) {
            return null;
        }
        return !realPath.equals(theirs.realPath) ? "by another name, a hard link, and only files which are open by one name have their records together here"
                : isRelative != theirs.isRelative ? "and one of the two is relative and the other one indexed"
                : "and which something else changed on the disk after that, so that the two do not have the same records";
    }

    // -- locks for records ----------------------------------------------------

    @Override
    KeyedFile reading(ReadLock lock) {
        super.reading(lock);
        return this;
    }

    @Override
    Map<String, List<Lock>> locks() {
        return kept.locks;
    }

    /** [MF] For READ NEXT and PREVIOUS: the RELATIVE KEY, which is only looked at where the record is locked. What it has need not be a number. */
    KeyedFile relativeKey(LongSupplier key) {
        relativeKey = key;
        return this;
    }

    /** [MF] The same with the item of the key in {@code owner}, whose uses are checked (cobaltite_ir::undefined::follows_number). */
    KeyedFile relativeKey(LongSupplier key, Cobol.Area item, String owner) {
        followedKey = item;
        keyOwner = owner;
        return relativeKey(key);
    }

    @Override
    boolean meetsLock(String first) {
        RecordLocks locks = recordLocks();
        isLockQueryFailed = false;
        if (locks == null || !locks.looks(openedAs == OpenMode.BOTH, phrase)) {
            return false;
        }
        boolean here = isLockedByOther(first, "READ");
        boolean run = false;
        if (!here) {
            Long number = lockNumber(kept.ledger, first);
            if (number != null) {
                run = isLockedByRunNumber(number, "READ");
            }
        }
        if (!here && !run) {
            return false;
        }
        if (!here && isLockQueryFailed) {
            // As Rust: a lock which cannot be asked for counts as locked, and waiting for it is refused.
            if (phrase == ReadLock.WAIT) {
                throw refusedRecord("READ", " WITH WAIT: another file of the same run unit has locked it, which cannot free it while the READ waits, so it would wait"
                        + " for ever (HRLHLHPDFB03)");
            }
            if (locks.retries()) {
                throw refusedRecord("READ", ": another file of the same run unit has locked it, and with RETRYLOCK, which RM sets too, the READ is repeated until it is"
                        + " free, so for ever (HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068");
            }
        }
        if (here) {
            if (phrase == ReadLock.WAIT) {
                throw refusedRecord("READ", " WITH WAIT: another file of the same run unit has locked it, which cannot free it while the READ waits, so it would wait"
                        + " for ever (HRLHLHPDFB03)");
            }
            if (locks.retries()) {
                throw refusedRecord("READ", ": another file of the same run unit has locked it, and with RETRYLOCK, which RM sets too, the READ is repeated until it is"
                        + " free, so for ever (HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068");
            }
        } else {
            isWaitingKeyed = phrase == ReadLock.WAIT || locks.retries();
        }
        if (!isWaitingKeyed && relativeKey != null && !isNumber(relativeKey, Long.parseLong(first))) {
            if (followedKey != null) {
                markNumberOfLocked(followedKey, keyOwner);
            } else {
                decideNumberOfLocked(!here && !isLockQueryFailed);
            }
        }
        return true;
    }

    /** Whether another file, of this run or of another one, has locked the record of {@code first} for a REWRITE or a DELETE. */
    private boolean isLockedForChange(String first, String statement) {
        if (isLockedByOther(first, statement)) {
            return true;
        }
        Long number = lockNumber(kept.ledger, first);
        return number != null && isLockedByRunNumber(number, statement);
    }

    private static boolean isNumber(LongSupplier key, long wanted) {
        try {
            return Math.max(0, key.getAsLong()) == wanted;
        } catch (IllegalStateException | ArithmeticException | IllegalArgumentException e) {
            return false;
        }
    }

    /** Before the end of a READ. */
    private void endPhrase() {
        reading(ReadLock.NONE);
        relativeKey = null;
        followedKey = null;
        keyOwner = null;
    }

    /**
     * As `store_at` of cobaltite-runtime: the descriptions which have this indexed file open and do not have it each for itself, the newest one first. One of a file which was
     * changed on the disk by something else is not among them: who opens the file finds what is there.
     */
    private List<KeyedFile> withStore(Stamp now) {
        List<KeyedFile> all = new ArrayList<>();
        for (CobolFile file : OPEN) {
            if (file != this && file instanceof KeyedFile other && !other.isRelative && other.hasOneStore() && !other.isMissing
                    && (isTogether ? isSame(other.path) : realPath.equals(other.realPath)) && now.equals(other.kept.stamp)) {
                all.add(0, other);
            }
        }
        return all;
    }

    /** The record length of each description which has these records, and of this one, which is opened or closed. */
    private Stream<Integer> lengthsOf(Content content) {
        return Stream.concat(Stream.of(size), OPEN.stream().filter(file -> file instanceof KeyedFile other && other.kept == content).map(file -> file.size));
    }

    /** Whether one of those who have these records can change them. */
    private static boolean isWritten(Content content) {
        return OPEN.stream().anyMatch(file -> file instanceof KeyedFile other && other.kept == content && other.mode != Mode.INPUT);
    }

    /**
     * Whether the fixed file attributes are the same. If they are not and one of the two can change the file, that is 39 (HRLHLHPDFA07, HRLHLPDF613U907; keys with
     * KEYCHECK, HRCDRHCDIR3Z).
     */
    private boolean isDescribedAs(KeyedFile other) {
        boolean hasSameLengths = isRelative || isVarying == other.isVarying && ownLength == other.ownLength && isHeaded == other.isHeaded;
        boolean isSame = size == other.size && hasSameLengths && keys.size() == other.keys.size();
        if (isTogether) {
            return isSame && sameKeys(keys, other.keys) != null;
        }
        for (int i = 0; isSame && i < keys.size(); i++) {
            isSame = isSameKey(keys.get(i), other.keys.get(i));
        }
        return isSame;
    }

    private boolean isSame(Path other) {
        try {
            return Files.isSameFile(path, other);
        } catch (IOException e) {
            return path.toAbsolutePath().normalize().equals(other.toAbsolutePath().normalize());
        }
    }

    /** False if this is not a relative file. */
    private boolean takeNumbered(String content) {
        int slot = 8 + size;
        for (int at = 0; at < content.length(); at += slot) {
            if (content.length() < at + 8) {
                return false;
            }
            long length = number(new StringBuilder(content.substring(at, at + 8)).reverse().toString(), 0);
            if (length < 0 || length > size || at + 8 + length > content.length()) {
                return false;
            }
            if (length > 0) {
                String first = numberKey(at / slot + 1);
                dataOrder.add(first);
                if (keepsArea()) {
                    add(first, Cobol.pad(content.substring(at + 8, Math.min(at + slot, content.length())), size));
                    lengths.put(first, (int) length);
                } else {
                    add(first, content.substring(at + 8, at + 8 + (int) length));
                }
            }
        }
        return true;
    }

    /** As {@code has_one_length} of cobaltite-runtime: records of one length, where this file has records of several. */
    private boolean hasOneLength(String content) {
        if (!isHeaded || isRelative) {
            return false;
        }
        long at = 0;
        if (content.startsWith(ORDERS)) {
            at = ORDERS.length() + 8;
            long count = content.length() < at ? -1 : number(content, ORDERS.length());
            if (count < 0 || count > content.length()) {
                return false;
            }
            at += count * (keys.size() - 1) * 8;
        }
        long left = content.length() - at;
        boolean hasHeader = left >= FILE_HEADER
                && isFileHeader(content.substring((int) at, (int) at + FILE_HEADER).getBytes(StandardCharsets.ISO_8859_1));
        return left > 0 && !hasHeader && left % size == 0;
    }

    /** False if this is not an indexed file with these keys. */
    private boolean takeRecords(String content) {
        if (content.startsWith("b1\5\0", 12)) {
            // A file of Berkeley DB, which GnuCOBOL uses.
            return false;
        }
        int others = keys.size() - 1;
        Start start = startOf(content);
        boolean hasOrders = start.how() == Begins.WITH ? start.hasOrders() : content.startsWith(ORDERS);
        int ordersAt = start.how() == Begins.WITH ? start.at() : ORDERS.length();
        keysDiffer = hasOrders && recorded == null;
        long count = 0;
        int at = start.at();
        if (hasOrders) {
            at = ordersAt + 8;
            count = content.length() < at ? -1 : number(content, ordersAt);
            if (count < 0 || count > (content.length() - at) / 8 || count * others > (content.length() - at) / 8) {
                return false;
            }
            at += (int) count * others * 8;
        }
        boolean isWide = false;
        if (isHeaded && at < content.length()) {
            if (content.length() < at + FILE_HEADER) {
                return false;
            }
            byte[] header = content.substring(at, at + FILE_HEADER).getBytes(StandardCharsets.ISO_8859_1);
            isWide = isWide(header);
            if (!isFileHeader(header)) {
                return false;
            }
            at += FILE_HEADER;
        }
        while (at < content.length()) {
            int length = size;
            int after = 0;
            if (isHeaded) {
                int behind = at + (isWide ? 4 : 2);
                length = content.length() < behind ? -1 : recordLength(content.substring(at, behind).getBytes(StandardCharsets.ISO_8859_1));
                after = padding(isWide, length);
                at = behind;
            } else if (isVarying) {
                if (content.length() < at + 4 || content.charAt(at + 2) != 0 || content.charAt(at + 3) != 0) {
                    return false;
                }
                length = (content.charAt(at) << 8 | content.charAt(at + 1)) - ownLength;
                at += 4;
            }
            if (length < 0 || length > size || at + length + after > content.length()) {
                return false;
            }
            String record = content.substring(at, at + length);
            at += length + after;
            for (Key key : keys) {
                if (key.end() > length) {
                    return false;
                }
            }
            String first = keys.get(0).in(record);
            dataOrder.add(first);
            if (records.containsKey(first) || isTaken(first, record)) {
                keysDiffer = recorded == null;
                return false;
            }
            if (!hasOrders) {
                add(first, record);
                continue;
            }
            records.put(first, record);
            orders.get(0).put(new Entry(first, 0), first);
            for (int i = 1; i <= others; i++) {
                if (kept.entries == count) {
                    return false;
                }
                long place = number(content, ordersAt + 8 + (int) (((i - 1) * count + kept.entries) * 8));
                if (keys.get(i).suppresses(keys.get(i).in(record))) {
                    // It has no place.
                    if (place != 0) {
                        return false;
                    }
                    continue;
                }
                boolean isPlace = place >= 1 && place <= count;
                if (!isPlace || orders.get(i).put(new Entry(keys.get(i).in(record), place), first) != null) {
                    return false;
                }
            }
            kept.entries++;
        }
        return !hasOrders || kept.entries == count;
    }

    @Override
    String closing() {
        if (!isOpen()) {
            return "42";
        }
        freeAll();
        mode = null;
        OPEN.remove(this);
        unsaved = null;
        String result = closeWithLedger();
        if (unsaved != null) {
            warnUnsaved(unsaved, !isWritten(kept));
        }
        if (isChanged && result.equals("00") && kept.stamp != null) {
            Stamp now = Stamp.of(realPath);
            Path at = madeAt();
            Made made = MADE.get(at);
            if (made != null && kept.stamp.equals(made.stamp())) {
                MADE.put(at, new Made(made.keys(), now));
            }
            kept.stamp = now;
        }
        publishLocks(kept.ledger);
        if (kept.ledger != null && kept.ledger.isShared() && isLastOfKept()) {
            kept.ledger.runs.letGo();
        }
        freeForRuns();
        return result;
    }

    @Override
    boolean isNotThere() {
        return isOpen() && isMissing;
    }

    /** Why CLOSE could not save the file, or null. */
    private String unsaved;

    private String save() {
        byte[] content;
        try {
            content = (isRelative ? numbered() : inOrder()).getBytes(StandardCharsets.ISO_8859_1);
        } catch (IOException e) {
            unsaved = e.toString();
            return statusOf(e, realPath, 1);
        }
        return writeContent(content);
    }

    /** Writes {@code content} in the place of the data file, as CLOSE does. */
    private String writeContent(byte[] content) {
        // Not that of a symbolic link to it, which stays one.
        Path real = realPath;
        Path next = real.resolveSibling(real.getFileName() + "." + java.lang.ProcessHandle.current().pid() + ".new");
        try {
            // Hard links: a new file would be that of this name only, and the others would keep the old records.
            boolean isInPlace = RunLock.numberOfLinked(real) != null;
            if (!isInPlace) {
                try {
                    // All of it is written before it takes the place of the old one.
                    if (putsThrough()) {
                        Files.write(next, content, StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING, StandardOpenOption.WRITE, StandardOpenOption.DSYNC);
                    } else {
                        Files.write(next, content);
                    }
                } catch (AccessDeniedException e) {
                    // The folder is closed to this run, but the file need not be.
                    isInPlace = true;
                }
            }
            if (isInPlace) {
                InPlace.write(this, real, next, content);
                return "00";
            }
            replace(next, real);
            return "00";
        } catch (InPlace.Broken e) {
            IOException why = e.why;
            unsaved = why.toString();
            if (e.copy != null) {
                unsaved += ". It has parts of its old and its new content now, and is not opened any more: all of the new content is in " + e.copy
                        + ". Copy that over the file, or delete it";
            }
            return statusOf(why, e.at, content.length - e.at.toFile().length());
        } catch (IOException e) {
            String result = statusOf(e, next, content.length - next.toFile().length());
            next.toFile().delete();
            unsaved = e.toString();
            return result;
        }
    }

    /** At CLOSE, after this one left {@link #OPEN}: whether no other file of the run which is open has the same records. */
    private boolean isLastOfKept() {
        return OPEN.stream().noneMatch(f -> f instanceof KeyedFile k && k.kept == kept);
    }

    /** As `is_of_others` of cobaltite-runtime. */
    private boolean isOfOthers(Ledger l) {
        Boolean isAtItsPlace = l.runs.isAtItsPlace();
        if (isAtItsPlace != null) {
            return !isAtItsPlace;
        }
        try {
            byte[] bytes = Files.readAllBytes(realPath);
            return !Arrays.equals(l.base, new long[] {bytes.length, RunRecords.sum(bytes)});
        } catch (IOException e) {
            return false;
        }
    }

    /** CLOSE of a file with changes beside it: as `close_with_ledger` of cobaltite-runtime. */
    private String closeWithLedger() {
        Ledger l = kept.ledger;
        if (l == null) {
            return isChanged ? save() : "00";
        }
        String result = "00";
        if (l.isShared()) {
            RunRecords.Turn turn;
            try {
                turn = l.runs.turn(true);
            } catch (IOException e) {
                unsaved = e.toString();
                return statusOf(e, realPath, 0);
            }
            try {
                if (l.runs.wasRemoved()) {
                    // Its last user has put the changes into the data file and removed it. One with the name now is that of others.
                    return result;
                }
                if (isOfOthers(l)) {
                    // As there: by a last user which was killed before the mark, or by something else with the changes.
                    if (l.isOfUser()) {
                        syncEntries(l, true);
                    }
                    boolean isLastThere = !l.runs.isUser() || l.isOfUser() && !l.runs.others(RunRecords.Area.OPEN);
                    if (isLastOfKept() && isLastThere && kept.wasWritable && l.hadEntries && RunRecords.savedState(l.runs.channel) == null && !RunRecords.isCut(l.runs.channel, l.at)) {
                        unsaved = "something else removed " + l.sidePath + ", which had them, and the file was opened or changed without them since";
                        result = "30";
                    }
                    return result;
                }
                syncEntries(l, true);
                boolean isLast = isLastOfKept() && !l.runs.others(RunRecords.Area.OPEN) && (l.isOfUser() || !l.runs.isUser());
                if (isLast && kept.wasWritable && (isChanged || l.hadEntries)) {
                    String saved = saveWithStateB(l);
                    if (saved.equals("00")) {
                        Files.deleteIfExists(l.sidePath);
                        RunRecords.markRemoved(l.runs.channel);
                        l.hadEntries = false;
                        l.told.clear();
                        kept.stamp = Stamp.of(realPath);
                    } else {
                        result = saved;
                    }
                } else if (isLast && kept.wasWritable && l.hasHeader && !l.hadEntries) {
                    Files.deleteIfExists(l.sidePath);
                    RunRecords.markRemoved(l.runs.channel);
                    l.hasHeader = false;
                    l.told.clear();
                }
            } catch (IOException e) {
                unsaved = e.toString();
                result = statusOf(e, realPath, 0);
            } finally {
                turn.close();
            }
            return result;
        }
        boolean isLast = isLastOfKept();
        if (isLast && kept.wasWritable && (isChanged || l.hadEntries || l.hasHeader)) {
            if (isChanged || l.hadEntries) {
                String saved = saveWithStateB(l);
                if (saved.equals("00")) {
                    try {
                        Files.deleteIfExists(l.sidePath);
                    } catch (IOException e) {
                        // It stays without the changes.
                    }
                    l.hadEntries = false;
                    l.hasHeader = false;
                    kept.stamp = Stamp.of(realPath);
                } else {
                    result = saved;
                }
            } else {
                try {
                    Files.deleteIfExists(l.sidePath);
                } catch (IOException e) {
                    // It stays.
                }
                l.hasHeader = false;
            }
        }
        if (isLast) {
            try {
                l.channel.close();
            } catch (IOException e) {
                // It goes with the run.
            }
        }
        return result;
    }

    /** Writes the data file with its content, and notes its state in the header before it takes the place of the old one. */
    private String saveWithStateB(Ledger l) {
        byte[] content;
        try {
            content = (isRelative ? numbered() : inOrder()).getBytes(StandardCharsets.ISO_8859_1);
        } catch (IOException e) {
            unsaved = e.toString();
            return statusOf(e, realPath, 1);
        }
        if (l.hasHeader) {
            long[] stateB = {content.length, RunRecords.sum(content)};
            try {
                RunRecords.writeHeader(l.channel, new RunRecords.Header(l.desc, l.base, stateB));
                if (putsThrough()) {
                    RunRecords.syncData(l.channel);
                }
            } catch (IOException e) {
                unsaved = e.toString();
                return statusOf(e, realPath, 0);
            }
        }
        return writeContent(content);
    }

    /** How long {@link #replace} waits for others to close the file, in nanoseconds. */
    private static final long REPLACING = 5_000_000_000L;

    /**
     * As `replace` of cobaltite-runtime: puts the new file in the place of the old one. Windows refuses it here while anyone has the old
     * one open, also another run which only looks at it at OPEN, before it finds the lock. It gives no other sign when that is over, so
     * it is tried again for a while.
     */
    private static void replace(Path next, Path real) throws IOException {
        long start = System.nanoTime();
        while (true) {
            // Before the try, so that there is always one after the limit.
            boolean isLast = System.nanoTime() - start >= REPLACING;
            try {
                // With REPLACE_EXISTING the old one is removed first, so that for a moment there is none.
                Files.move(next, real, StandardCopyOption.ATOMIC_MOVE);
                return;
            } catch (FileSystemException e) {
                // The class itself is what Java makes of ERROR_SHARING_VIOLATION, for the new file.
                boolean isOpenElsewhere = File.separatorChar == '\\' && (e instanceof AccessDeniedException || e.getClass() == FileSystemException.class);
                // It is refused for a file which is read only too, and that does not pass.
                boolean isReadOnly = real.toFile().exists() && !real.toFile().canWrite();
                if (!isOpenElsewhere || isReadOnly || isLast) {
                    throw e;
                }
            }
            RunLock.pause();
        }
    }

    /**
     * As `in_place` of cobaltite-runtime, with the same names: writes a file where it is, with a complete copy on the disk before the first old byte is changed, and
     * finds the copy which a run left that was broken off.
     */
    private static final class InPlace {
        private static final Path OF_NAMES = Path.of("/var/tmp");
        private static final String WHOLE = ".whole";
        /** How long OPEN waits for a run which is writing the file now. */
        private static final long WRITING = 5_000_000_000L;

        /** Why the file could not be written, where that was, and where all of its new content is if it has parts of both now. */
        static final class Broken extends IOException {
            private static final long serialVersionUID = 1L;
            final transient IOException why;
            final transient Path at;
            final transient Path copy;

            Broken(IOException why, Path at, Path copy) {
                super(why);
                this.why = why;
                this.at = at;
                this.copy = copy;
            }
        }

        /** The copy which a run left that was broken off. */
        static final class Left {
            final Path copy;
            /** Who made the copy or the note of it, if this is neither the user of this run, root nor the owner of the file; or null. */
            final String stranger;
            final Path note;

            Left(Path copy, String stranger, Path note) {
                this.copy = copy;
                this.stranger = stranger;
                this.note = note;
            }
        }

        private static String beginOfNames(Path path) {
            try {
                Map<String, Object> is = Files.readAttributes(path, "unix:dev,ino");
                return "cobaltite-" + Long.toHexString(((Number) is.get("dev")).longValue()) + "-" + Long.toHexString(((Number) is.get("ino")).longValue()) + "-";
            } catch (IOException | java.lang.UnsupportedOperationException | IllegalArgumentException e) {
                return null;
            }
        }

        private static Path noteOf(Path path) {
            String begin = beginOfNames(path);
            return begin == null ? null : OF_NAMES.resolve(begin + "unfinished");
        }

        /**
         * Writes the content into `made`, which only this user can read, and gives it the name `whole` when it is on the disk. In `OF_NAMES` everybody can make files,
         * and the name can be guessed: what is there is not written, nor what a link there leads to.
         */
        private static void copied(Path made, Path whole, byte[] content) throws IOException {
            Set<StandardOpenOption> how = Set.of(StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING, StandardOpenOption.WRITE);
            if (OF_NAMES.equals(made.getParent())) {
                // One of another user stays, and then no file is made.
                made.toFile().delete();
                how = Set.of(StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE);
            }
            java.nio.file.attribute.FileAttribute<?>[] rights = File.separatorChar == '\\' ? new java.nio.file.attribute.FileAttribute<?>[0]
                    : new java.nio.file.attribute.FileAttribute<?>[] {
                        java.nio.file.attribute.PosixFilePermissions.asFileAttribute(java.nio.file.attribute.PosixFilePermissions.fromString("rw-------"))
                    };
            try {
                try (FileChannel channel = FileChannel.open(made, how, rights)) {
                    writeAt(channel, 0, ByteBuffer.wrap(content));
                    channel.force(true);
                }
                Files.move(made, whole, StandardCopyOption.ATOMIC_MOVE);
            } catch (IOException e) {
                made.toFile().delete();
                throw e;
            }
        }

        private static void noted(Path note, Path copy) throws IOException {
            // One of another user cannot be written there, whoever may write it.
            note.toFile().delete();
            try (FileChannel channel = FileChannel.open(note, StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE)) {
                writeAt(channel, 0, ByteBuffer.wrap(RunLock.bytesOf(copy)));
                channel.force(true);
            }
        }

        private static void writeAt(FileChannel channel, long at, ByteBuffer rest) throws IOException {
            // A device has no places.
            while (rest.hasRemaining()) {
                at += at == 0 && rest.position() == 0 ? channel.write(rest) : channel.write(rest, at);
            }
        }

        static void write(KeyedFile file, Path path, Path next, byte[] content) throws Broken {
            boolean[] isTouched = {false};
            Path copy = null;
            Path note = noteOf(path);
            Path at = path;
            // One which cannot be written needs no copy.
            try (FileChannel channel = FileChannel.open(path, StandardOpenOption.WRITE)) {
                String own = next.getFileName().toString();
                Path whole = next.resolveSibling(own.substring(0, own.length() - ".new".length()) + WHOLE);
                String told = null;
                at = next;
                try {
                    copied(next, whole, content);
                    copy = whole;
                } catch (AccessDeniedException | FileAlreadyExistsException e) {
                    String begin = beginOfNames(path);
                    IOException why = e;
                    if (begin != null) {
                        String process = begin + java.lang.ProcessHandle.current().pid();
                        try {
                            copied(OF_NAMES.resolve(process + ".new"), OF_NAMES.resolve(process + WHOLE), content);
                            copy = OF_NAMES.resolve(process + WHOLE);
                        } catch (IOException e2) {
                            why = e2;
                        }
                    }
                    told = copy == null ? "no copy of it can be made: " + why : null;
                }
                at = path;
                if (copy != null && note != null) {
                    try {
                        noted(note, copy);
                    } catch (IOException e) {
                        told = note + " cannot be written: " + e;
                    }
                }
                if (told != null) {
                    warnOnce("warning: " + file.fileHere() + " is written where it is; if that is broken off, it has parts of its old and its new content,"
                            + " and the next OPEN may not tell it: ", told);
                }
                over(channel, content, isTouched);
            } catch (IOException e) {
                Path kept = isTouched[0] ? copy : null;
                if (kept == null) {
                    remove(copy, note);
                }
                throw new Broken(e, at, kept);
            }
            remove(copy, note);
        }

        /** The copy first: a note without one tells nothing. */
        private static void remove(Path copy, Path note) {
            if (copy != null) {
                copy.toFile().delete();
                if (note != null) {
                    note.toFile().delete();
                }
            }
        }

        /** What is longer than the old content comes first, so that on a full disk the file stays as it was. */
        private static void over(FileChannel channel, byte[] content, boolean[] isTouched) throws IOException {
            long old = channel.size();
            int begin = (int) Math.min(content.length, old);
            if (begin < content.length) {
                try {
                    writeAt(channel, old, ByteBuffer.wrap(content, begin, content.length - begin));
                    channel.force(true);
                } catch (IOException e) {
                    try {
                        channel.truncate(old);
                    } catch (IOException e2) {
                        // It is not as it was.
                        isTouched[0] = true;
                    }
                    throw e;
                }
            }
            isTouched[0] = true;
            for (ByteBuffer rest = ByteBuffer.wrap(content, 0, begin); rest.hasRemaining();) {
                channel.write(rest, rest.position());
            }
            channel.truncate(content.length);
            channel.force(true);
        }

        /** The copy which a run left that was broken off while it wrote the file, or null. One which is writing it now is waited for. */
        static Left left(Path path) {
            long start = System.nanoTime();
            while (true) {
                Left left = found(path);
                if (left == null || System.nanoTime() - start >= WRITING || !isOfAnotherRun(left.copy)) {
                    return left;
                }
                RunLock.pause();
            }
        }

        private static boolean isOfAnotherRun(Path copy) {
            String name = copy.getFileName().toString();
            name = name.substring(0, name.length() - WHOLE.length());
            try {
                long process = Long.parseLong(name.substring(Math.max(name.lastIndexOf('.'), name.lastIndexOf('-')) + 1));
                return process != java.lang.ProcessHandle.current().pid() && java.lang.ProcessHandle.of(process).isPresent();
            } catch (NumberFormatException e) {
                return false;
            }
        }

        /** All of the file. Of one with several names a run which shares it can begin to write while it is read: then it is read again. */
        static byte[] read(Path path) throws IOException {
            if (RunLock.numberOfLinked(path) == null) {
                return Files.readAllBytes(path);
            }
            long start = System.nanoTime();
            while (true) {
                BasicFileAttributes before = Files.readAttributes(path, BasicFileAttributes.class);
                byte[] content = Files.readAllBytes(path);
                boolean isBroken = left(path) != null;
                BasicFileAttributes after = Files.readAttributes(path, BasicFileAttributes.class);
                if (!isBroken && before.size() == after.size() && before.lastModifiedTime().equals(after.lastModifiedTime())) {
                    return content;
                }
                if (System.nanoTime() - start >= WRITING) {
                    throw new IOException("another run is writing the file, or was broken off while it did");
                }
            }
        }

        /** The copy for the file, if there is one with other content. One which is as the file goes. */
        private static Left found(Path path) {
            Path note = noteOf(path);
            if (note == null) {
                return null;
            }
            TreeSet<Path> beside = new TreeSet<>();
            Path noted = notedCopy(note);
            // The folder of temporary files can be another one for the run which wrote it.
            if (RunLock.numberOfLinked(path) != null) {
                String begin = path.getFileName() + ".";
                try (Stream<Path> all = Files.list(path.toAbsolutePath().getParent())) {
                    all.filter(p -> {
                        String name = p.getFileName().toString();
                        return name.startsWith(begin) && name.endsWith(WHOLE) && name.length() > begin.length() + WHOLE.length()
                                && name.substring(begin.length(), name.length() - WHOLE.length()).chars().allMatch(c -> c >= '0' && c <= '9');
                    }).forEach(beside::add);
                } catch (IOException | java.io.UncheckedIOException e) {
                    // The note is there for this one too.
                }
            }
            TreeSet<Path> copies = new TreeSet<>(beside);
            if (noted != null) {
                copies.add(noted);
            }
            for (Path copy : copies) {
                // Never the file itself, whatever the note says.
                if (!Files.isRegularFile(copy, LinkOption.NOFOLLOW_LINKS) || java.util.Objects.equals(beginOfNames(copy), beginOfNames(path))) {
                    continue;
                }
                try {
                    if (Files.mismatch(copy, path) != -1) {
                        return new Left(copy, beside.contains(copy) ? null : strangerOf(path, note, copy), note);
                    }
                    Files.deleteIfExists(copy);
                } catch (NoSuchFileException e) {
                    // The run which wrote the file has just ended that.
                    continue;
                } catch (IOException e) {
                    return new Left(copy, beside.contains(copy) ? null : strangerOf(path, note, copy), note);
                }
                if (copy.equals(notedCopy(note))) {
                    note.toFile().delete();
                }
            }
            return null;
        }

        /** The first owner of these who is neither the user of this run, root nor the owner of the file: everybody can make files in `OF_NAMES`. */
        private static String strangerOf(Path path, Path... made) {
            for (Path one : made) {
                try {
                    java.nio.file.attribute.UserPrincipal owner = Files.getOwner(one, LinkOption.NOFOLLOW_LINKS);
                    boolean isRoot = ((Number) Files.getAttribute(one, "unix:uid", LinkOption.NOFOLLOW_LINKS)).intValue() == 0;
                    if (!isRoot && !owner.equals(ownUser()) && !owner.equals(Files.getOwner(path))) {
                        return owner.getName();
                    }
                } catch (IOException | java.lang.UnsupportedOperationException | IllegalArgumentException e) {
                    // It has just gone.
                }
            }
            return null;
        }

        /** The user of this run, or null. The property has no name for one without an entry, as in many containers. */
        private static java.nio.file.attribute.UserPrincipal ownUser() {
            try {
                return Files.getOwner(Path.of("/proc/self"));
            } catch (IOException e) {
                try {
                    return Path.of("/").getFileSystem().getUserPrincipalLookupService().lookupPrincipalByName(System.getProperty("user.name"));
                } catch (IOException e2) {
                    return null;
                }
            }
        }

        /** The path in the note, or null. It can be of anybody: no link is followed, and nothing but a file is read, as a pipe would not end. */
        private static Path notedCopy(Path note) {
            if (!Files.isRegularFile(note, LinkOption.NOFOLLOW_LINKS)) {
                return null;
            }
            try (InputStream in = Files.newInputStream(note, LinkOption.NOFOLLOW_LINKS)) {
                // No path is longer.
                Path copy = RunLock.ofBytes(in.readNBytes(8192));
                return copy.isAbsolute() && copy.toString().endsWith(WHOLE) ? copy : null;
            } catch (IOException | IllegalArgumentException e) {
                return null;
            }
        }
    }

    private String numbered() {
        StringBuilder out = new StringBuilder();
        // The last CLOSE can be that of a description which only reads, with another record length.
        int slot = 8 + (looksAtOnePath() ? kept.size : size);
        for (Map.Entry<String, String> r : records.entrySet()) {
            int at = (Integer.parseInt(r.getKey()) - 1) * slot;
            out.append("\0".repeat(at - out.length()));
            out.append(new StringBuilder(bytes(lengthOf(r.getKey()))).reverse()).append(r.getValue());
            out.append("\0".repeat(at + slot - out.length()));
        }
        if (isGnuCobol) {
            out.append("\0".repeat((int) kept.slots * slot - out.length()));
        }
        return out.toString();
    }

    private int lengthOf(String first) {
        // One which a program of another dialect in the run read or wrote has no length of its own.
        Integer length = keepsArea() ? lengths.get(first) : null;
        return length != null ? length : records.get(first).length();
    }

    private String inOrder() throws IOException {
        StringBuilder out = new StringBuilder();
        List<String> order = commonOrder();
        StringBuilder all = null;
        if (order == null) {
            all = new StringBuilder(bytes(records.size()));
            StringBuilder ordersOfAll = all;
            for (TreeMap<Entry, String> others : orders.subList(1, orders.size())) {
                Map<String, Integer> places = new HashMap<>();
                others.values().forEach(first -> places.put(first, places.size() + 1));
                records.keySet().forEach(first -> ordersOfAll.append(bytes(places.getOrDefault(first, 0))));
            }
            order = new ArrayList<>(records.keySet());
        }
        if (recorded != null) {
            out.append(recorded.beginning(all == null ? null : all.toString()));
        } else if (all != null) {
            out.append(ORDERS).append(all);
        }
        boolean isWide = size >= 4095;
        if (isHeaded) {
            int shortest = records.values().stream().mapToInt(String::length).min().orElse(size);
            out.append(new String(fileHeader(isWide, size, shortest), StandardCharsets.ISO_8859_1));
        }
        for (String first : order) {
            String record = records.get(first);
            if (isHeaded) {
                out.append(new String(recordHeader(isWide, 4, record.length()), StandardCharsets.ISO_8859_1));
                out.append(record).append(" ".repeat(padding(isWide, record.length())));
                continue;
            }
            if (isVarying) {
                int length = record.length() + ownLength;
                if (length > 0xFFFF) {
                    throw new IOException("the record is too long");
                }
                out.append((char) (length >> 8)).append((char) (length & 255)).append("\0\0");
            }
            out.append(record);
        }
        return out.toString();
    }

    /** The first keys in an order which is right for all alternate keys, or null if there is none. */
    private List<String> commonOrder() {
        Map<String, List<String>> next = new HashMap<>();
        Map<String, Integer> before = new HashMap<>();
        for (TreeMap<Entry, String> others : orders.subList(1, orders.size())) {
            String value = null;
            String last = null;
            for (Map.Entry<Entry, String> e : others.entrySet()) {
                if (e.getKey().value().equals(value)) {
                    next.computeIfAbsent(last, k -> new ArrayList<>()).add(e.getValue());
                    before.merge(e.getValue(), 1, Integer::sum);
                }
                value = e.getKey().value();
                last = e.getValue();
            }
        }
        TreeSet<String> free = new TreeSet<>(records.keySet());
        free.removeAll(before.keySet());
        List<String> out = new ArrayList<>();
        while (!free.isEmpty()) {
            String first = free.pollFirst();
            out.add(first);
            for (String later : next.getOrDefault(first, List.of())) {
                if (before.merge(later, -1, Integer::sum) == 0) {
                    free.add(later);
                }
            }
        }
        return out.size() == records.size() ? out : null;
    }

    /** 8 bytes, with the highest one first. */
    private static String bytes(long number) {
        StringBuilder out = new StringBuilder();
        for (int shift = 56; shift >= 0; shift -= 8) {
            out.append((char) (number >> shift & 255));
        }
        return out.toString();
    }

    private static long number(String content, int at) {
        long out = 0;
        for (int i = at; i < at + 8; i++) {
            out = out << 8 | content.charAt(i);
        }
        return out;
    }

    /** As a text which has the order of the numbers. */
    private static String numberKey(long number) {
        String digits = Long.toString(Math.max(0, number));
        return "0".repeat(19 - digits.length()) + digits;
    }

    // -- keys ---------------------------------------------------------------

    /** The record with this number is meant. */
    KeyedFile at(long number) {
        wanted = numberKey(number);
        return this;
    }

    /** The record with this value of the first key is meant. */
    KeyedFile at(String value) {
        wantedKey = 0;
        wanted = value;
        return this;
    }

    /** One with this value of another key is meant. */
    KeyedFile at(String key, String value) {
        wantedKey = 0;
        while (!described.get(wantedKey).name().equals(key)) {
            wantedKey++;
        }
        wanted = value;
        return this;
    }

    private String valueOf(int key, String first, String record) {
        return isRelative ? first : keys.get(key).in(record);
    }

    /** The entry of a record for a key, or null. */
    private Entry entry(int key, String value, String first) {
        for (Map.Entry<Entry, String> e : withValue(key, value).entrySet()) {
            if (e.getValue().equals(first)) {
                return e.getKey();
            }
        }
        return null;
    }

    /** Takes the entry of a record for a key away, if it has one. */
    private void removeEntry(int key, String value, String first) {
        Entry old = entry(key, value, first);
        if (old != null) {
            orders.get(key).remove(old);
        }
    }

    private Map<Entry, String> withValue(int key, String value) {
        return orders.get(key).subMap(new Entry(value, 0), true, new Entry(value, Long.MAX_VALUE), true);
    }

    /** Whether a record has this prime key, or another one the value of an alternate key which only one can have. */
    private boolean wouldDouble(String first, String record) {
        return records.containsKey(first) || isTaken(first, record);
    }

    /** Whether another record has the value of an alternate key which only one can have. */
    private boolean isTaken(String first, String record) {
        for (int i = 1; i < keys.size(); i++) {
            for (String other : withValue(i, keys.get(i).in(record)).values()) {
                if (!keys.get(i).hasDuplicates() && !other.equals(first)) {
                    return true;
                }
            }
        }
        return false;
    }

    /** Whether several records have the value of some key which this one has. */
    private boolean hasDuplicates(String record) {
        if (isGnuCobol) {
            return false;
        }
        for (int i = 1; i < keys.size(); i++) {
            if (withValue(i, keys.get(i).in(record)).size() > 1) {
                return true;
            }
        }
        return false;
    }

    /** Puts a record there. It keeps its place among those with the same value of a key. */
    private void add(String first, String record) {
        String old = records.put(first, record);
        kept.entries++;
        for (int i = 0; i < orders.size(); i++) {
            String value = valueOf(i, first, record);
            if (old != null && !valueOf(i, first, old).equals(value)) {
                removeEntry(i, valueOf(i, first, old), first);
            }
            boolean isSuppressed = !isRelative && keys.get(i).suppresses(value);
            if (!isSuppressed && entry(i, value, first) == null) {
                orders.get(i).put(new Entry(value, kept.entries), first);
            }
        }
    }

    // -- read ---------------------------------------------------------------

    /** The next record. Null if there is none, or it cannot be read. */
    @Override
    String read() {
        return readOn(true);
    }

    /** READ PREVIOUS: the record before. Null if there is none, or it cannot be read. */
    String readPrevious() {
        return readOn(false);
    }

    /** The same for a program which does not expect that there is none. */
    String previous() {
        String record = readPrevious();
        if (record == null) {
            fail("reading");
        }
        return record;
    }

    /** Whether the position of an indexed file is still known when there was no record. */
    private boolean knowsPosition() {
        return isGnuCobol && !isRelative;
    }

    private record ReadOut(String record, String result) { }

    private String readOn(boolean isForward) {
        String record = null;
        String result = "30";
        long pause = 1;
        while (true) {
            isWaitingKeyed = false;
            ReadOut out = readOnOnce(isForward);
            record = out.record();
            result = out.result();
            if (isWaitingKeyed && RECORD_LOCKED.equals(result)) {
                isWaitingKeyed = false;
                RunLock.pause(pause);
                pause = Math.min(2 * pause, 50);
                continue;
            }
            break;
        }
        endPhrase();
        done("reading", result, true);
        return record;
    }

    private ReadOut readOnOnce(boolean isForward) {
        return gated("READ", () -> {
            lastRead = null;
            lockedRecord = null;
            String record = null;
            String result;
            if (isReadable()) {
                isNew = false;
            }
            if (!isReadable()) {
                result = "47";
            } else if ((state == Reading.OPENED || state == Reading.OPENED_ENDED) && hasOtherRecordKey()) {
                refuseOtherKey("READ");
                result = "39";
            } else if (isInDirectory) {
                result = "30";
            } else if (state == Reading.LOST
                    || (isForward ? state == Reading.NOT_FOUND || state == Reading.ENDED_NEXT
                            : state == Reading.OPENED_ENDED || state == Reading.ENDED_PREVIOUS)) {
                // [MF] After a READ which failed without being at the end nothing is read on, in either direction (HRLHLPDF613U908).
                if (!knowsPosition()) {
                    state = Reading.LOST;
                }
                result = "46";
            } else {
                Entry found = isForward ? after() : before();
                // [MF] The page has READ NEXT follow then, and does not tell which record it reads (HRLHLHPDFB03).
                if (found != null && isForward && !isGnuCobol && (state == Reading.OPENED_ENDED || state == Reading.ENDED_PREVIOUS)) {
                    decideFirst();
                }
                if (found == null) {
                    boolean isOpened = state == Reading.OPENED || state == Reading.OPENED_ENDED;
                    // [MF] After READ PREVIOUS found none, READ NEXT may follow (HRLHLHPDFB03).
                    state = !knowsPosition() && isForward ? Reading.LOST
                            : isOpened && !isForward ? Reading.OPENED_ENDED
                            : isForward ? Reading.ENDED_NEXT : Reading.ENDED_PREVIOUS;
                    result = "10";
                } else if (isRelative && Long.parseLong(found.value()) > largestNumber) {
                    // Nothing goes on then, or it does not get any further.
                    if (!isGnuCobol) {
                        state = Reading.LOST;
                    }
                    result = "14";
                } else {
                    record = take(readBy, found);
                    Entry next = orders.get(readBy).higherKey(found);
                    result = record == null ? RECORD_LOCKED : isWrongRead() ? "04"
                            : !isGnuCobol && readBy > 0 && next != null && next.value().equals(found.value()) ? "02" : "00";
                }
            }
            if (!(isWaitingKeyed && RECORD_LOCKED.equals(result))) {
                ended(result);
            }
            return new ReadOut(record, result);
        }, new ReadOut(null, "30"));
    }

    /** The record which READ NEXT gives, or null. */
    private Entry after() {
        Entry at = positions[readBy];
        return switch (state) {
            case OPENED, OPENED_ENDED, FOUND -> at != null ? ceiling(readBy, at) : first(readBy);
            case READ -> at != null ? higher(readBy, at) : first(readBy);
            default -> first(readBy);
        };
    }

    /** The record which READ PREVIOUS gives, or null. */
    private Entry before() {
        Entry at = positions[readBy];
        return switch (state) {
            case OPENED, OPENED_ENDED -> null;
            case FOUND -> at != null ? floor(readBy, at) : null;
            case READ -> at != null ? lower(readBy, at) : null;
            case NOT_FOUND -> at != null && has(readBy, at) ? floor(readBy, at) : last(readBy);
            default -> last(readBy);
        };
    }

    // The first key has one record for each value, also where a position is not that of a record.

    private Entry first(int key) {
        TreeMap<Entry, String> order = orders.get(key);
        return order.isEmpty() ? null : order.firstKey();
    }

    private Entry last(int key) {
        TreeMap<Entry, String> order = orders.get(key);
        return order.isEmpty() ? null : order.lastKey();
    }

    private Entry ceiling(int key, Entry at) {
        return orders.get(key).ceilingKey(key == 0 ? new Entry(at.value(), Long.MIN_VALUE) : at);
    }

    private Entry higher(int key, Entry at) {
        return orders.get(key).higherKey(key == 0 ? new Entry(at.value(), Long.MAX_VALUE) : at);
    }

    private Entry floor(int key, Entry at) {
        return orders.get(key).floorKey(key == 0 ? new Entry(at.value(), Long.MAX_VALUE) : at);
    }

    private Entry lower(int key, Entry at) {
        return orders.get(key).lowerKey(key == 0 ? new Entry(at.value(), Long.MIN_VALUE) : at);
    }

    private boolean has(int key, Entry at) {
        return key == 0 ? records.containsKey(at.value()) : orders.get(key).containsKey(at);
    }

    /** The record which {@link #at} says, or null if there is none. Reading goes on after it. */
    String find() {
        String record = null;
        String result = "30";
        long pause = 1;
        while (true) {
            isWaitingKeyed = false;
            ReadOut out = findOnce();
            record = out.record();
            result = out.result();
            if (isWaitingKeyed && RECORD_LOCKED.equals(result)) {
                isWaitingKeyed = false;
                RunLock.pause(pause);
                pause = Math.min(2 * pause, 50);
                continue;
            }
            break;
        }
        endPhrase();
        done("reading", result, true);
        return record;
    }

    private ReadOut findOnce() {
        return gated("READ", () -> {
            String record = null;
            String result = "47";
            lastRead = null;
            lockedRecord = null;
            boolean wasNew = isNew && isReadable();
            if (wasNew) {
                isNew = false;
            }
            if (wasNew && isMissing && isGnuCobol) {
                // GnuCOBOL tells the end, only the first time.
                state = Reading.LOST;
                result = "10";
            } else if (isReadable()) {
                int key = wantedInFile("READ");
                Entry first = key < 0 ? null : orders.get(key).ceilingKey(new Entry(wanted, Long.MIN_VALUE));
                result = "23";
                if (key < 0) {
                    result = "39";
                } else if (first != null && first.value().equals(wanted)) {
                    record = take(key, first);
                    result = record == null ? RECORD_LOCKED : isWrongRead() ? "04" : !isGnuCobol && key > 0 && withValue(key, wanted).size() > 1 ? "02" : "00";
                } else {
                    losePosition(key, wanted);
                }
            }
            if (!(isWaitingKeyed && RECORD_LOCKED.equals(result))) {
                ended(result);
            }
            return new ReadOut(record, result);
        }, new ReadOut(null, "30"));
    }

    /** There is no record with this value of a key. */
    private void losePosition(int key, String value) {
        if (knowsPosition()) {
            // GnuCOBOL goes on as before, but by this key and from its last position.
            readBy = key;
        } else if (isGnuCobol) {
            // A relative file is where the record would be, but the end stays told, and zero is no number.
            if (state != Reading.LOST && Long.parseLong(value) > 0) {
                goTo(0, new Entry(value, Long.MIN_VALUE), Reading.READ);
            }
        } else {
            state = Reading.LOST;
        }
    }

    private void goTo(int key, Entry at, Reading newState) {
        readBy = key;
        positions[key] = at;
        state = newState;
    }

    /** The same for a program which does not expect that there is none. */
    String get() {
        String record = find();
        if (record == null) {
            fail("reading");
        }
        return record;
    }

    private boolean isReadable() {
        return mode == Mode.INPUT || mode == Mode.BOTH;
    }

    /**
     * VLR of IBM: the record which was read has another length than READ takes without "04". Else "04" is for a record
     * longer than the area, which only another description of the file can have written. cobc 3.2 gives the part which
     * fits, with "00".
     */
    private boolean isWrongRead() {
        if (hasFits()) {
            return isWrongLength(lengthRead);
        }
        return !isGnuCobol && lastRead != null && records.get(lastRead).length() > size;
    }

    /** Null if another file has locked the record: then the position stays at it, so that READ NEXT comes to it again (BKFHFHSHAFS010, HRLHLHPDFB03). */
    private String take(int key, Entry entry) {
        String first = orders.get(key).get(entry);
        boolean isLocked = meetsLock(first);
        goTo(key, entry, isLocked ? Reading.FOUND : Reading.READ);
        number = isRelative ? Long.parseLong(first) : 0;
        lengthRead = lengthOf(first);
        String record = inArea(records.get(first));
        if (isLocked) {
            lockedRecord = record;
            return null;
        }
        lockRead(first);
        lastRead = first;
        return record;
    }

    /**
     * Reading goes on with the first record whose key is for example ">=" the one which {@link #at} says, or for "&lt;"
     * with the last one. That can be only the first characters of a key.
     */
    void start(String relation) {
        done("starting", gated("START", () -> startAt(relation), "30"));
    }

    boolean tryStart(String relation) {
        return done("starting", gated("START", () -> startAt(relation), "30"), true);
    }

    private String startAt(String relation) {
        if (!isReadable()) {
            return "47";
        }
        lastRead = null;
        isNew = false;
        isInDirectory = false;
        int key = wantedInFile("START");
        if (key < 0) {
            return "39";
        }
        TreeMap<Entry, String> order = orders.get(key);
        Entry start = new Entry(wanted, Long.MIN_VALUE);
        Entry from = order.ceilingKey(start);
        Entry after = from;
        while (after != null && after.value().startsWith(wanted)) {
            after = order.higherKey(after);
        }
        Entry found = switch (relation) {
            case "=" -> from != null && from.value().startsWith(wanted) ? from : null;
            case ">=" -> from;
            case ">" -> after;
            case "<" -> order.lowerKey(start);
            case "<=" -> after != null ? order.lowerKey(after) : order.isEmpty() ? null : order.lastKey();
            default -> throw new IllegalArgumentException(relation);
        };
        if (found == null) {
            readBy = key;
            state = knowsPosition() ? Reading.NOT_FOUND : Reading.LOST;
            return "23";
        }
        goTo(key, found, Reading.FOUND);
        return "00";
    }

    // -- write --------------------------------------------------------------

    @Override
    void write(String record) {
        done("writing", gated("WRITE", () -> ended(through(() -> put(full(record)))), "30"));
    }

    boolean tryWrite(String record) {
        return done("writing", gated("WRITE", () -> ended(through(() -> put(full(record)))), "30"), true);
    }

    /** Writes one of several records for which nothing says their numbers. */
    @Override
    void write(long number, String record) {
        done("writing", gated("WRITE", () -> ended((isRelative ? at(number) : this).put(full(sorted(record)))), "30"));
    }

    /**
     * [MF] A change which gives a status, as `KeyedFile::through` of cobaltite-runtime: with WRITETHROUGH the whole file is written, as CLOSE does
     * it. If it cannot be, the statement has the status of that, and its change is not in the file. With changes in the side file each change is
     * there as soon as its statement has ended, and the data file is written at CLOSE.
     */
    private String through(java.util.function.Supplier<String> change) {
        if (!isOpen() || !putsThrough() || kept.ledger != null) {
            return change.get();
        }
        TreeMap<String, String> recordsBefore = new TreeMap<>(records);
        Map<String, Integer> lengthsBefore = new HashMap<>(lengths);
        List<TreeMap<Entry, String>> ordersBefore = new ArrayList<>();
        orders.forEach(order -> ordersBefore.add(new TreeMap<>(order)));
        long slotsBefore = kept.slots;
        long entriesBefore = kept.entries;
        String lastBefore = lastWritten;
        boolean wasChanged = isChanged;
        String result = change.get();
        if (!result.startsWith("0")) {
            return result;
        }
        String saved = save();
        if (saved.equals("00")) {
            isChanged = false;
            if (kept.stamp != null) {
                kept.stamp = Stamp.of(realPath);
            }
            return result;
        }
        unsaved = null;
        records.clear();
        records.putAll(recordsBefore);
        lengths.clear();
        lengths.putAll(lengthsBefore);
        for (int i = 0; i < orders.size(); i++) {
            orders.get(i).clear();
            orders.get(i).putAll(ordersBefore.get(i));
        }
        kept.slots = slotsBefore;
        kept.entries = entriesBefore;
        lastWritten = lastBefore;
        isChanged = wasChanged;
        return saved;
    }

    /** Null if it cannot have the length which the program says. */
    private String full(String record) {
        if (keepsArea()) {
            writtenLength = takeLength();
            return writtenLength < 0 ? null : Cobol.pad(record, size);
        }
        String text = exact(record);
        return isVarying || text == null ? text : Cobol.pad(text, size);
    }

    private String put(String record) {
        boolean isAllowed = mode == Mode.OUTPUT || (mode == Mode.EXTEND && !isDirect) || (mode == Mode.BOTH && isDirect);
        if (!isAllowed) {
            if (record == null) {
                decideState("WRITE", "48");
            }
            return "48";
        }
        if (record == null) {
            return "44";
        }
        if (isUncreated) {
            return "24";
        }
        if (hasOtherRecordKey()) {
            refuseOtherKey("WRITE");
            return "39";
        }
        if (isOutside(record.length())) {
            return "44";
        }
        lastRead = null;
        String first;
        if (isRelative) {
            long last = isGnuCobol ? kept.slots : records.isEmpty() ? 0 : Long.parseLong(records.lastKey());
            first = isDirect ? wanted : numberKey(last + 1);
            long next = Long.parseLong(first);
            if (next == 0 && microFocus) {
                return RECORD_ZERO;
            }
            if (next == 0 || next > (isGnuCobol ? LARGEST_NUMBER : largestNumber)) {
                return "24";
            }
        } else {
            first = keys.get(0).in(record);
            // [MF] An equal key is one out of order too: each has to be greater than those before it (NOSEQCHECK, HRFLRHEXFH1N).
            if (!isDirect && lastWritten != null && lastWritten.compareTo(first) >= 0) {
                return "21";
            }
        }
        if (wouldDouble(first, record)) {
            return "22";
        }
        int entryLength = keepsArea() ? writtenLength : record.length();
        try {
            recordChange(RunRecords.WRITE, first, isRelative ? Long.parseLong(first) : 0, record, entryLength);
        } catch (IOException e) {
            return statusOf(e, realPath, 0);
        }
        add(first, record);
        wrote(first);
        lengths.put(first, entryLength);
        lastWritten = first;
        number = isRelative ? Long.parseLong(first) : 0;
        kept.slots = Math.max(kept.slots, number);
        isChanged = true;
        return hasDuplicates(record) ? "02" : "00";
    }

    /** Replaces the record with its key, or the one which was read last if the program only goes through them. */
    @Override
    void rewrite(String record) {
        done("rewriting", gated("REWRITE", () -> ended(through(() -> replace(full(record)))), "30"));
    }

    boolean tryRewrite(String record) {
        return done("rewriting", gated("REWRITE", () -> ended(through(() -> replace(full(record)))), "30"), true);
    }

    private String replace(String record) {
        if (record == null) {
            // The length counts only where there is a record to replace.
            String status = mode != Mode.BOTH ? "49" : !isDirect && lastRead == null ? "43" : "44";
            decideState("REWRITE", status);
            return status;
        }
        String own = isRelative ? wanted : keys.get(0).in(record);
        String result = checkCurrent(own, "REWRITE");
        if (result.equals("00") && isDeleted()) {
            return withoutRead("REWRITE");
        }
        if (result.equals("23") && isGnuCobol && !isRelative) {
            return wouldDouble(own, record) ? "22" : "21";
        }
        if (!result.equals("00")) {
            return withoutRecord(result);
        }
        String first = isDirect ? own : lastRead;
        lastRead = null;
        if (isOutside(record.length())) {
            return "44";
        }
        if (isLockedForChange(first, "REWRITE")) {
            return RECORD_LOCKED;
        }
        if (!isRelative && !first.equals(own)) {
            return isGnuCobol && wouldDouble(own, record) ? "22" : "21";
        }
        if (isTaken(first, record)) {
            return "22";
        }
        int entryLength = keepsArea() ? writtenLength : record.length();
        try {
            recordChange(RunRecords.REWRITE, first, 0, record, entryLength);
        } catch (IOException e) {
            return statusOf(e, realPath, 0);
        }
        add(first, record);
        if (!keepsArea()) {
            lengths.put(first, entryLength);
        }
        wrote(first);
        isChanged = true;
        return hasDuplicates(record) ? "02" : "00";
    }

    /** Whether there is a record which can be changed. */
    private String checkCurrent(String key, String statement) {
        if (mode != Mode.BOTH) {
            return "49";
        }
        if (hasOtherRecordKey()) {
            refuseOtherKey(statement);
            return "39";
        }
        if (!isDirect) {
            return lastRead == null ? "43" : "00";
        }
        boolean isThere = records.containsKey(key);
        if (!isThere) {
            lastRead = null;
        }
        return isThere ? "00" : "23";
    }

    /** Whether another file which has the records too deleted the one which was read last. */
    private boolean isDeleted() {
        return !isDirect && !records.containsKey(lastRead);
    }

    /** The status then, which no manual tells: what is accepted at UFI030 is that nothing is done, as cobc 3.2 has it, and at UFI028 it is 23. */
    private String withoutRead(String statement) {
        lastRead = null;
        decideDeleted(statement);
        return isGnuCobol ? "00" : "23";
    }

    /** The status for replacing or deleting a record which is not there. */
    private String withoutRecord(String result) {
        if (!result.equals("23") || !isGnuCobol || !isRelative) {
            return result;
        }
        long wantedNumber = Long.parseLong(wanted);
        return wantedNumber == 0 ? "24" : wantedNumber <= kept.slots ? "00" : "23";
    }

    /** Deletes the record which {@link #at} says, or the one which was read last if the program only goes through them. */
    void delete() {
        done("deleting from", gated("DELETE", () -> ended(through(this::remove)), "30"));
    }

    boolean tryDelete() {
        return done("deleting from", gated("DELETE", () -> ended(through(this::remove)), "30"), true);
    }

    private String remove() {
        String result = checkCurrent(wanted, "DELETE");
        if (result.equals("00") && isDeleted()) {
            return withoutRead("DELETE");
        }
        if (result.equals("00")) {
            String first = isDirect ? wanted : lastRead;
            lastRead = null;
            if (isLockedForChange(first, "DELETE")) {
                return RECORD_LOCKED;
            }
            try {
                recordChange(RunRecords.DELETE, first, 0, null, 0);
            } catch (IOException e) {
                return statusOf(e, realPath, 0);
            }
            String old = records.remove(first);
            lengths.remove(first);
            for (int i = 0; i < orders.size(); i++) {
                removeEntry(i, valueOf(i, first, old), first);
            }
            if (recordLocks() != null && recordLocks().isMultiple()) {
                free(first);
            } else if (recordLocks() != null) {
                freeAll();
            }
            isChanged = true;
            return result;
        }
        return withoutRecord(result);
    }
}
