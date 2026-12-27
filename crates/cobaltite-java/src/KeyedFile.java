import java.io.File;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.AccessDeniedException;
import java.nio.file.FileSystemException;
import java.nio.file.Files;
import java.nio.file.InvalidPathException;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.StandardOpenOption;
import java.nio.file.attribute.BasicFileAttributes;
import java.nio.file.attribute.FileTime;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.function.LongSupplier;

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

    /** A part of the record. */
    private record Key(String name, int position, int length, boolean hasDuplicates) {
        String in(String record) {
            return record.substring(position - 1, position - 1 + length);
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
     * of one path (HRLHLHCPRO01U019); else each has it as it was when opened.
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
        /** The length of the longest record for who opened the file first. */
        int size;
        /** [MF] The locks on the records, by the first key or the number, as `Table` in `record_locks` of cobaltite-runtime. */
        final Map<String, List<Lock>> locks = new HashMap<>();
    }

    /** Why it is not known whether a record is locked, as `Doubt` of cobaltite-runtime: each is a point. */
    private enum Doubt {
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
    private static final class Lock {
        final KeyedFile owner;
        /** Empty if it is certain. */
        final List<Doubt> doubts = new ArrayList<>();

        Lock(KeyedFile owner, Doubt doubt) {
            this.owner = owner;
            if (doubt != null) {
                doubts.add(doubt);
            }
        }

        boolean isAs(Lock other) {
            return owner == other.owner && doubts.equals(other.doubts);
        }
    }

    private final boolean isRelative;
    private final List<Key> keys = new ArrayList<>();
    private boolean isVarying;
    /** What the length before a record counts of itself. */
    private int ownLength;
    /** What {@link #keepsRest} says. */
    private boolean keepsRest;
    private Content kept = new Content();
    /** The length of each record in a relative file which also keeps what is after it in the area. */
    private Map<String, Integer> lengths = kept.lengths;
    /** The program tells which record it wants, so it does not need to go through all of them in order. */
    private boolean isDirect;
    private long largestNumber = LARGEST_NUMBER;

    private Mode mode;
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
    /** What is decided at the point UFI028, or UFI030 in GnuCOBOL, or null where no other file can delete a record of this one. */
    private String[] pointOfDeleted;
    /** [MF] What is decided at the point UFI038, or null where no program reads this file by READ PREVIOUS. */
    private String[] pointOfFirst;
    private String lastWritten;
    private long number;
    /** The length of the next record for a file which keeps all of the area. */
    private int writtenLength;
    /** [MF] What {@link #reading} and {@link #relativeKey} say for the READ which comes next. */
    private ReadLock phrase = ReadLock.NONE;
    private LongSupplier relativeKey;
    /** [MF] The record which the last READ found locked by another file. */
    private String lockedRecord;
    /** What {@code at} says. */
    private int wantedKey;
    private String wanted = "";

    private KeyedFile(String name, String assigned, int size, boolean isRelative) {
        super(name, assigned, size);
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
        keys.add(new Key(name, position, length, false));
        return this;
    }

    /** One which several records can have. */
    KeyedFile keyWithDuplicates(String name, int position, int length) {
        keys.add(new Key(name, position, length, true));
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

    /** For a program which tells by the key which record it wants. */
    KeyedFile direct() {
        isDirect = true;
        return this;
    }

    /**
     * What is decided at the point UFI028, or UFI030 in GnuCOBOL: code, "accept" or "refuse", and the text, for REWRITE and DELETE of the record which was read last, if
     * another file has deleted it.
     */
    KeyedFile whenDeleted(String... point) {
        pointOfDeleted = point;
        return this;
    }

    /** [MF] What is decided at the point UFI038, in the same way, for READ NEXT after READ PREVIOUS found no record before the first one. */
    KeyedFile beforeFirst(String... point) {
        pointOfFirst = point;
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
    KeyedFile withStatus() {
        super.withStatus();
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
    KeyedFile onOnePath(String... point) {
        super.onOnePath(point);
        return this;
    }

    @Override
    KeyedFile sharesFile(Shares how, String... point) {
        super.sharesFile(how, point);
        return this;
    }

    @Override
    KeyedFile locksRecords(Locks by, boolean isMultiple, boolean onWrite, boolean detects, boolean retries, String[]... points) {
        super.locksRecords(by, isMultiple, onWrite, detects, retries, points);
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
            result = load(newMode);
            if (result.equals("00") || result.equals("05")) {
                mode = newMode;
                OPEN.add(this);
                // One who only reads undoes nothing of what others write.
                if (!isMissing && newMode != Mode.INPUT) {
                    warnUnlocked();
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
        isInDirectory = false;
        isMissing = false;
        isUncreated = false;
        boolean wasMissing = false;
        boolean hasOneStore = !isRelative && looksAtOnePath();
        KeyedFile other = null;
        lockedRecord = null;
        Stamp now = null;
        try {
            path = path();
            if (isLockedAt(path, OpenMode.valueOf(newMode.name()))) {
                return FILE_LOCKED;
            }
            if (!isTakenFromRuns(path)) {
                return FILE_LOCKED;
            }
            // Only now, as another run can have made it before this one had the lock.
            wasMissing = isOptional(newMode == Mode.EXTEND || newMode == Mode.BOTH) && newMode != Mode.OUTPUT && Files.notExists(path);
            isMissing = wasMissing && newMode == Mode.INPUT;
            isInDirectory = isGnuCobol && isRelative && newMode == Mode.INPUT && Files.isDirectory(path);
            realPath = RunLock.resolved(path);
            // Before the file is read, so that a change after that is seen.
            now = hasOneStore ? Stamp.of(realPath) : null;
            if (looksAtOnePath() && !isMissing && !isInDirectory) {
                Found found = found(now, newMode);
                if (found.differs()) {
                    return "39";
                }
                other = isRelative ? null : found.file();
            }
            if (isInDirectory || isMissing) {
                // GnuCOBOL opens a directory for input as a relative file without records, and fails to read on.
            } else if (Files.isDirectory(path)) {
                // GnuCOBOL cannot open it as an indexed file at all.
                return isGnuCobol && !isRelative ? "30" : "37";
            } else if (wasMissing || newMode == Mode.OUTPUT && unlocked != null) {
                // Made if it is not there, and never emptied: another run can have made it meanwhile, or have it open.
                FileChannel.open(path, StandardOpenOption.WRITE, StandardOpenOption.CREATE).close();
                content = wasMissing ? new String(Files.readAllBytes(path), StandardCharsets.ISO_8859_1) : "";
            } else if (newMode == Mode.OUTPUT) {
                Files.write(path, new byte[0]);
            } else if (other != null) {
                // Its records are those of the other one.
                Files.newInputStream(path).close();
            } else {
                content = new String(Files.readAllBytes(path), StandardCharsets.ISO_8859_1);
            }
        } catch (NotAllocated e) {
            return "98";
        } catch (NoSuchFileException e) {
            if (isGnuCobol && isRelative && wasMissing && newMode == Mode.BOTH) {
                isUncreated = true;
                isMissing = true;
            } else {
                // The directory is missing if the file is to be created.
                return newMode == Mode.OUTPUT || wasMissing ? "30" : "35";
            }
        } catch (AccessDeniedException e) {
            return "37";
        } catch (IOException | InvalidPathException e) {
            return "30";
        }
        if (isRelative && !isInDirectory && !isMissing) {
            // Another description which has the file open gives the records, whose slots may be of another size.
            other = sharer();
        }
        share(new Content());
        kept.size = size;
        // It was made or emptied here.
        kept.stamp = hasOneStore && (wasMissing || newMode == Mode.OUTPUT) ? Stamp.of(realPath) : now;
        for (int i = 0; i < Math.max(1, keys.size()); i++) {
            orders.add(new TreeMap<>());
        }
        kept.slots = isRelative ? (content.length() + 7 + size) / (8 + size) : 0;
        if (other == null && !(isRelative ? takeNumbered(content) : takeRecords(content))) {
            return "39";
        }
        if (other != null) {
            if (newMode == Mode.OUTPUT) {
                other.kept.records.clear();
                other.kept.lengths.clear();
                other.kept.orders.forEach(TreeMap::clear);
                other.kept.slots = 0;
            }
            share(other.kept);
        }
        // What was left there is replaced by CLOSE.
        isChanged = newMode == Mode.OUTPUT && unlocked != null;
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

    /** [MF] As `store_at` of cobaltite-runtime, for the file at {@link #realPath}, whose stamp is `now`. */
    private Found found(Stamp now, Mode newMode) {
        if (isRelative) {
            KeyedFile other = sharer();
            boolean differs = other != null && other.kept.size != size && (newMode != Mode.INPUT || isWritten(other.kept));
            return new Found(differs ? null : other, differs);
        }
        // Nobody else has a file which is opened OUTPUT (HRLHLHPDFA07).
        if (now == null || newMode == Mode.OUTPUT) {
            return new Found(null, false);
        }
        List<KeyedFile> all = withStore(now);
        if (all.stream().anyMatch(file -> !isDescribedAs(file) && (newMode != Mode.INPUT || isWritten(file.kept)))) {
            return new Found(null, true);
        }
        return new Found(all.stream().filter(this::isDescribedAs).findFirst().orElse(null), false);
    }

    /** As `joins` of cobaltite-runtime and what `is_locked` there does with it. */
    @Override
    String apartFrom(CobolFile other, Path at, OpenMode newMode) {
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

    /** [MF] The READ which comes next has this phrase for locks. */
    KeyedFile reading(ReadLock lock) {
        phrase = lock;
        return this;
    }

    /** [MF] For READ NEXT and PREVIOUS: the RELATIVE KEY, which is only looked at where the record is locked. What it has need not be a number. */
    KeyedFile relativeKey(LongSupplier key) {
        relativeKey = key;
        return this;
    }

    /** What the record area gets of a record which the last READ found locked (BKFHFHSHAFS010). */
    String lockedRecord() {
        return lockedRecord;
    }

    /**
     * As `is_locked` of `Table` in cobaltite-runtime: whether another file has locked the record. A lock which is accepted as none is gone. Where it is
     * not known the statement is refused, and does nothing before.
     */
    private boolean isLockedByOther(String first, String statement) {
        List<Lock> all = recordLocks() == null ? null : kept.locks.get(first);
        if (all == null) {
            return false;
        }
        if (all.stream().anyMatch(l -> l.owner != this && l.doubts.isEmpty())) {
            return true;
        }
        String[] refused = null;
        for (Lock l : List.copyOf(all)) {
            if (l.owner == this) {
                continue;
            }
            // One of them is enough for that it is free.
            String[] why = null;
            boolean isFree = false;
            for (Doubt doubt : l.doubts) {
                String[] point = pointOfLocks(doubt.code);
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
            kept.locks.remove(first);
        }
        if (refused != null) {
            throw refusedRecord(statement, ", as it is not known whether another file of the run unit still has it locked (" + refused[2] + ")");
        }
        return false;
    }

    /** As `lock` there: with a doubt only if this file has not locked it for certain, and no other file has. */
    private void lock(String first, Doubt doubt) {
        List<Lock> all = kept.locks.computeIfAbsent(first, k -> new ArrayList<>());
        Lock own = new Lock(this, doubt);
        if (doubt == null) {
            all.removeIf(l -> l.owner == this);
        } else if (all.stream().anyMatch(l -> l.doubts.isEmpty() || l.isAs(own))) {
            return;
        }
        all.add(own);
    }

    private void free(String first) {
        List<Lock> all = kept.locks.get(first);
        if (all != null && all.removeIf(l -> l.owner == this) && all.isEmpty()) {
            kept.locks.remove(first);
        }
    }

    private void freeAll() {
        kept.locks.values().removeIf(all -> {
            all.removeIf(l -> l.owner == this);
            return all.isEmpty();
        });
    }

    /** The locks of this file, or those of the others, may be free from now on. */
    private void doubt(Doubt doubt, boolean isOwn) {
        for (List<Lock> all : kept.locks.values()) {
            for (Lock l : all) {
                if ((l.owner == this) == isOwn && !l.doubts.contains(doubt)) {
                    l.doubts.add(doubt);
                }
            }
            // Two with the same doubts are one, so that a loop does not add up locks.
            List<Lock> seen = new ArrayList<>();
            for (Lock l : all) {
                if (seen.stream().noneMatch(l::isAs)) {
                    seen.add(l);
                }
            }
            all.retainAll(seen);
        }
    }

    /** After an I/O other than START: where it failed, no page tells whether the lock of a file which locks one record is still there. */
    private String ended(String result) {
        RecordLocks locks = recordLocks();
        if (locks != null && !locks.isMultiple() && !result.startsWith("0")) {
            doubt(Doubt.FAILED, true);
        }
        return result;
    }

    /** After a WRITE or REWRITE of the record: a file which locks one has none any more, and WRITELOCK locks it in one which locks several. */
    private void wrote(String first) {
        RecordLocks locks = recordLocks();
        if (locks != null && !locks.isMultiple()) {
            freeAll();
        } else if (locks != null && locks.onWrite() && mode == Mode.BOTH) {
            lock(first, null);
        }
    }

    /** Before a READ gives this record: whether it has the status 9/068 instead of its own. */
    private boolean meetsLock(String first) {
        RecordLocks locks = recordLocks();
        if (locks == null || !locks.looks(mode == Mode.BOTH, phrase) || !isLockedByOther(first, "READ")) {
            return false;
        }
        if (phrase == ReadLock.WAIT) {
            throw refusedRecord("READ", " WITH WAIT: another file of the same run unit has locked it, which cannot free it while the READ waits, so it would wait for ever (HRLHLHPDFB03)");
        }
        if (locks.retries()) {
            throw refusedRecord("READ", ": another file of the same run unit has locked it, and with RETRYLOCK, which RM sets too, the READ is repeated until it is free, so for ever"
                    + " (HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068");
        }
        if (relativeKey != null && !isNumber(relativeKey, Long.parseLong(first))) {
            decideNumberOfLocked();
        }
        return true;
    }

    private static boolean isNumber(LongSupplier key, long wanted) {
        try {
            return Math.max(0, key.getAsLong()) == wanted;
        } catch (IllegalStateException | ArithmeticException | IllegalArgumentException e) {
            return false;
        }
    }

    /** After a READ gave the record. */
    private void lockRead(String first) {
        RecordLocks locks = recordLocks();
        if (locks == null) {
            return;
        }
        if (!locks.isMultiple()) {
            freeAll();
        }
        if (locks.byRead(mode == Mode.BOTH, phrase)) {
            lock(first, phrase == ReadLock.IGNORE ? Doubt.IGNORED : null);
        }
    }

    /** Before the end of a READ. */
    private void endPhrase() {
        phrase = ReadLock.NONE;
        relativeKey = null;
    }

    /** Whether the locks are meant which another file of the run unit has on the same path is the point UFI036. */
    @Override
    void freeRecords(boolean byUnlock) {
        if (recordLocks() != null) {
            freeAll();
            if (byUnlock) {
                doubt(Doubt.UNLOCKED, false);
            }
        }
    }

    /**
     * As `store_at` of cobaltite-runtime: the descriptions which have this indexed file open and do not have it each for itself, the newest one first. One of a file which was
     * changed on the disk by something else is not among them: who opens the file finds what is there.
     */
    private List<KeyedFile> withStore(Stamp now) {
        List<KeyedFile> all = new ArrayList<>();
        for (CobolFile file : OPEN) {
            if (file != this && file instanceof KeyedFile other && !other.isRelative && other.looksAtOnePath() && !other.isMissing
                    && realPath.equals(other.realPath) && now.equals(other.kept.stamp)) {
                all.add(0, other);
            }
        }
        return all;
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
        boolean isSame = size == other.size && isVarying == other.isVarying && ownLength == other.ownLength && keys.size() == other.keys.size();
        for (int i = 0; isSame && i < keys.size(); i++) {
            Key own = keys.get(i);
            Key theirs = other.keys.get(i);
            isSame = own.position() == theirs.position() && own.length() == theirs.length() && own.hasDuplicates() == theirs.hasDuplicates();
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

    /** False if this is not an indexed file with these keys. */
    private boolean takeRecords(String content) {
        if (content.startsWith("b1\5\0", 12)) {
            // A file of Berkeley DB, which GnuCOBOL uses.
            return false;
        }
        int others = keys.size() - 1;
        boolean hasOrders = content.startsWith(ORDERS);
        long count = 0;
        int at = 0;
        if (hasOrders) {
            at = ORDERS.length() + 8;
            count = content.length() < at ? -1 : number(content, ORDERS.length());
            if (count < 0 || count > (content.length() - at) / 8 || count * others > (content.length() - at) / 8) {
                return false;
            }
            at += (int) count * others * 8;
        }
        while (at < content.length()) {
            int length = size;
            if (isVarying) {
                if (content.length() < at + 4 || content.charAt(at + 2) != 0 || content.charAt(at + 3) != 0) {
                    return false;
                }
                length = (content.charAt(at) << 8 | content.charAt(at + 1)) - ownLength;
                at += 4;
            }
            if (length < 0 || length > size || at + length > content.length()) {
                return false;
            }
            String record = content.substring(at, at + length);
            at += length;
            for (Key key : keys) {
                if (key.position() - 1 + key.length() > length) {
                    return false;
                }
            }
            String first = keys.get(0).in(record);
            if (records.containsKey(first) || isTaken(first, record)) {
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
                long place = number(content, ORDERS.length() + 8 + (int) (((i - 1) * count + kept.entries) * 8));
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
        String result = isChanged ? save() : "00";
        if (unsaved != null) {
            warnUnsaved(unsaved, !isWritten(kept));
        }
        if (isChanged && result.equals("00") && kept.stamp != null) {
            kept.stamp = Stamp.of(realPath);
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
        // Not that of a symbolic link to it, which stays one.
        Path real = realPath;
        Path next = real.resolveSibling(real.getFileName() + "." + ProcessHandle.current().pid() + ".new");
        Path written = next;
        byte[] content = {};
        try {
            content = (isRelative ? numbered() : inOrder()).getBytes(StandardCharsets.ISO_8859_1);
            try {
                // All of it is written before it takes the place of the old one.
                if (putsThrough()) {
                    Files.write(next, content, StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING, StandardOpenOption.WRITE, StandardOpenOption.DSYNC);
                } else {
                    Files.write(next, content);
                }
            } catch (AccessDeniedException e) {
                // The folder is closed to this run, but the file need not be.
                written = real;
                writeInPlace(real, content);
                return "00";
            }
            replace(next, real);
            return "00";
        } catch (IOException e) {
            String result = statusOf(e, written, content.length - written.toFile().length());
            next.toFile().delete();
            unsaved = e.toString();
            return result;
        }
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

    /** As `write_in_place` of cobaltite-runtime: if this is broken off, the file has some of both contents. */
    private static void writeInPlace(Path file, byte[] content) throws IOException {
        try (FileChannel channel = FileChannel.open(file, StandardOpenOption.WRITE)) {
            ByteBuffer rest = ByteBuffer.wrap(content);
            while (rest.hasRemaining()) {
                channel.write(rest);
            }
            channel.truncate(content.length);
            channel.force(true);
        }
    }

    private String numbered() {
        StringBuilder out = new StringBuilder();
        int slot = 8 + size;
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
        return keepsArea() ? lengths.get(first) : records.get(first).length();
    }

    private String inOrder() throws IOException {
        StringBuilder out = new StringBuilder();
        List<String> order = commonOrder();
        if (order == null) {
            out.append(ORDERS).append(bytes(records.size()));
            for (TreeMap<Entry, String> others : orders.subList(1, orders.size())) {
                Map<String, Integer> places = new HashMap<>();
                others.values().forEach(first -> places.put(first, places.size() + 1));
                records.keySet().forEach(first -> out.append(bytes(places.get(first))));
            }
            order = new ArrayList<>(records.keySet());
        }
        for (String first : order) {
            String record = records.get(first);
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
        while (!keys.get(wantedKey).name().equals(key)) {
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

    private Map<Entry, String> withValue(int key, String value) {
        return orders.get(key).subMap(new Entry(value, 0), true, new Entry(value, Long.MAX_VALUE), true);
    }

    /** Whether another record has the value of a key which only one can have. */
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
                orders.get(i).remove(entry(i, valueOf(i, first, old), first));
            }
            if (entry(i, value, first) == null) {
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

    private String readOn(boolean isForward) {
        lastRead = null;
        lockedRecord = null;
        String record = null;
        String result;
        if (isReadable()) {
            isNew = false;
        }
        if (!isReadable()) {
            result = "47";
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
                decideFirst(pointOfFirst);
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
        endPhrase();
        done("reading", ended(result), true);
        return record;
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
            Entry first = orders.get(wantedKey).ceilingKey(new Entry(wanted, Long.MIN_VALUE));
            result = "23";
            if (first != null && first.value().equals(wanted)) {
                record = take(wantedKey, first);
                result = record == null ? RECORD_LOCKED : isWrongRead() ? "04" : !isGnuCobol && wantedKey > 0 && withValue(wantedKey, wanted).size() > 1 ? "02" : "00";
            } else {
                losePosition(wantedKey, wanted);
            }
        }
        endPhrase();
        done("reading", ended(result), true);
        return record;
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
        done("starting", startAt(relation));
    }

    boolean tryStart(String relation) {
        return done("starting", startAt(relation), true);
    }

    private String startAt(String relation) {
        if (!isReadable()) {
            return "47";
        }
        lastRead = null;
        isNew = false;
        isInDirectory = false;
        TreeMap<Entry, String> order = orders.get(wantedKey);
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
            readBy = wantedKey;
            state = knowsPosition() ? Reading.NOT_FOUND : Reading.LOST;
            return "23";
        }
        goTo(wantedKey, found, Reading.FOUND);
        return "00";
    }

    // -- write --------------------------------------------------------------

    @Override
    void write(String record) {
        done("writing", ended(through(() -> put(full(record)))));
    }

    boolean tryWrite(String record) {
        return done("writing", ended(through(() -> put(full(record)))), true);
    }

    /** Writes one of several records for which nothing says their numbers. */
    @Override
    void write(long number, String record) {
        done("writing", ended((isRelative ? at(number) : this).put(full(sorted(record)))));
    }

    /**
     * [MF] A change which gives a status, as `KeyedFile::through` of cobaltite-runtime: with WRITETHROUGH the whole file is written, as CLOSE does
     * it. If it cannot be, the statement has the status of that, and its change is not in the file.
     */
    private String through(java.util.function.Supplier<String> change) {
        if (!isOpen() || !putsThrough()) {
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
        if (record == null) {
            return "44";
        }
        boolean isAllowed = mode == Mode.OUTPUT || (mode == Mode.EXTEND && !isDirect) || (mode == Mode.BOTH && isDirect);
        if (!isAllowed) {
            return "48";
        }
        if (isUncreated) {
            return "24";
        }
        lastRead = null;
        String first;
        if (isRelative) {
            long last = isGnuCobol ? kept.slots : records.isEmpty() ? 0 : Long.parseLong(records.lastKey());
            first = isDirect ? wanted : numberKey(last + 1);
            long next = Long.parseLong(first);
            if (next == 0 || next > (isGnuCobol ? LARGEST_NUMBER : largestNumber)) {
                return "24";
            }
        } else {
            first = keys.get(0).in(record);
            if (!isDirect && lastWritten != null && lastWritten.compareTo(first) >= 0) {
                return "21";
            }
        }
        if (records.containsKey(first) || isTaken(first, record)) {
            return "22";
        }
        add(first, record);
        wrote(first);
        lengths.put(first, writtenLength);
        lastWritten = first;
        number = isRelative ? Long.parseLong(first) : 0;
        kept.slots = Math.max(kept.slots, number);
        isChanged = true;
        return hasDuplicates(record) ? "02" : "00";
    }

    /** Replaces the record with its key, or the one which was read last if the program only goes through them. */
    @Override
    void rewrite(String record) {
        done("rewriting", ended(through(() -> replace(full(record)))));
    }

    boolean tryRewrite(String record) {
        return done("rewriting", ended(through(() -> replace(full(record)))), true);
    }

    private String replace(String record) {
        if (record == null) {
            return "44";
        }
        String own = isRelative ? wanted : keys.get(0).in(record);
        String result = checkCurrent(own);
        if (result.equals("00") && isDeleted()) {
            return withoutRead("REWRITE");
        }
        if (result.equals("23") && isGnuCobol && !isRelative) {
            return "21";
        }
        if (!result.equals("00")) {
            return withoutRecord(result);
        }
        String first = isDirect ? own : lastRead;
        lastRead = null;
        if (isLockedByOther(first, "REWRITE")) {
            return RECORD_LOCKED;
        }
        if (!isRelative && !first.equals(own)) {
            return "21";
        }
        if (isTaken(first, record)) {
            return "22";
        }
        add(first, record);
        wrote(first);
        isChanged = true;
        return hasDuplicates(record) ? "02" : "00";
    }

    /** Whether there is a record which can be changed. */
    private String checkCurrent(String key) {
        if (mode != Mode.BOTH) {
            return "49";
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
        decideDeleted(pointOfDeleted, statement);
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
        done("deleting from", ended(through(this::remove)));
    }

    boolean tryDelete() {
        return done("deleting from", ended(through(this::remove)), true);
    }

    private String remove() {
        String result = checkCurrent(wanted);
        if (result.equals("00") && isDeleted()) {
            return withoutRead("DELETE");
        }
        if (result.equals("00")) {
            String first = isDirect ? wanted : lastRead;
            lastRead = null;
            if (isLockedByOther(first, "DELETE")) {
                return RECORD_LOCKED;
            }
            String old = records.remove(first);
            lengths.remove(first);
            for (int i = 0; i < orders.size(); i++) {
                orders.get(i).remove(entry(i, valueOf(i, first, old), first));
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
