import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.math.BigInteger;
import java.nio.file.AccessDeniedException;
import java.nio.file.DirectoryStream;
import java.nio.file.FileAlreadyExistsException;
import java.nio.file.FileSystemException;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.attribute.BasicFileAttributes;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.util.ArrayList;
import java.util.List;

/**
 * [MF] The routines for files, folders and names of files, CBL_CHECK_FILE_EXIST to CBL_LOCATE_FILE, for a CALL by a literal: the
 * rules of `cobaltite_runtime::whole_files` in Java, with its names and texts (design/mf-library-files.md). `CobolByteFiles` has the
 * call and what comes of it.
 */
final class CobolWholeFiles {

    private static final int DISK_FULL = CobolByteFiles.nine(7);
    /** Of UCA058, whose number no level tells: only that it is not 0. */
    private static final int NOT_KNOWN = CobolByteFiles.nine(0);

    /** The points, in the order in which library.rs gives their decisions. */
    private static final int NUMBER = 0;
    private static final int OTHER_NUMBER = 1;
    private static final int DETAILS = 2;
    private static final int FILE = 3;
    private static final int VALUE = 4;
    private static final int ROOT = 5;
    private static final int OF_WINDOWS = 6;
    private static final int DRIVE = 7;
    private static final int SHORT_GROUP = 8;

    private static final String FOLDER_NOT_NAMED = "which makes, removes or changes a folder: `files` in the description of the input (--input) names none,"
        + " and other-files = \"environment\" lets it be one of the system";
    private static final String URL = "of a datastore URL, which is not done yet";
    private static final String LIBRARY = "of a file in a library (.lbr), which is not done yet";
    private static final String ELSEWHERE = "of a file which another run has open, which is not done here: nothing was changed";

    /** The path-flag and the name which the last CBL_LOCATE_FILE with user-mode 1 or 2 gave back and got; the name is null without one. */
    private static int lastFlag;
    private static String lastName;

    /** At the end of the run. */
    static void forget() {
        lastName = null;
        Cobol.folder = null;
    }

    private final CobolByteFiles call;
    private final CobolLibrary.Arguments at;

    CobolWholeFiles(CobolByteFiles call) {
        this.call = call;
        this.at = call.at;
    }

    int execute(String does) throws IOException {
        return switch (does) {
            case "CheckFile" -> check();
            case "CopyFile" -> copy();
            case "DeleteFile" -> delete();
            case "RenameFile" -> rename();
            case "CreateDir" -> createFolder();
            case "DeleteDir" -> deleteFolder();
            case "ChangeDir" -> changeFolder();
            case "ReadDir" -> readFolder();
            case "CurrentDir" -> currentFolder();
            case "SplitName" -> split();
            case "JoinName" -> join();
            case "LocateFile" -> locate();
            default -> throw new IllegalStateException("no routine for a file: " + does);
        };
    }

    // -- files ----------------------------------------------------------------

    /** A failure whose number is the point UCA057, or UCA058 for {@link #NOT_KNOWN}. */
    private int fails(int number) {
        return number == NOT_KNOWN ? call.fails(number, "UCA058", OTHER_NUMBER) : call.fails(number, "UCA057", NUMBER);
    }

    private IllegalStateException neverOfFile(String what) {
        return call.never(FILE, what);
    }

    private IllegalStateException neverWith(String what) {
        return call.never(VALUE, what);
    }

    private IllegalStateException illegal(String why) {
        return neverWith("of " + why + ", for which it is not told whether it is illegal");
    }

    /** The status for an error of the system, as `of_error` there; Java tells some errors only in their texts. */
    private int ofError(IOException e, Path path) throws IOException {
        String why = why(e);
        if (e instanceof AccessDeniedException || why.contains("Read-only file system")) {
            return fails(CobolByteFiles.NO_RIGHTS);
        }
        if (e instanceof NoSuchFileException || !hasFolder(path) || why.contains("Not a directory")) {
            return fails(CobolByteFiles.NO_FOLDER);
        }
        if (why.contains("Is a directory")) {
            return fails(CobolByteFiles.IS_FOLDER);
        }
        if (why.contains("No space left on device")) {
            return fails(DISK_FULL);
        }
        throw e;
    }

    /** What the system says, without the path. */
    private static String why(IOException e) {
        return String.valueOf(e instanceof FileSystemException of && of.getReason() != null ? of.getReason() : e.getMessage());
    }

    /** Whether the folder which a path names is there. */
    private static boolean hasFolder(Path path) {
        Path folder = path.getParent();
        return folder == null || Files.isDirectory(folder);
    }

    /** The name of a file or folder in a parameter, as it is written; null without any. */
    private String name(int which) {
        String name = CobolByteFiles.nameOf(at.text(which, 0, at.size(which), CobolLibrary.End.NAME));
        if (name.contains("://")) {
            throw call.refusal(URL);
        }
        return name.isEmpty() ? null : name;
    }

    /** The place of a file. `isFolderName`: the name has a separator at its end, which Path drops, so that it can only be that of a folder. */
    private record Place(Path path, boolean isFolderName) {
    }

    /** The pages of files exclude them, and those of folders say nothing. */
    private void withoutWildcard(String name) {
        if (name.indexOf('*') >= 0 || name.indexOf('?') >= 0) {
            throw neverOfFile("of a name with a wildcard");
        }
    }

    /** The place of the file with this name; `creating` as OPEN OUTPUT. */
    private Place file(String name, boolean creating) {
        withoutWildcard(name);
        String place;
        try {
            place = call.names.placeOfRoutine(name, creating);
        } catch (CobolFile.MappingStatus e) {
            throw call.refusal("of a name which the mapping of file names gives no place, which is no file");
        }
        if (place == null) {
            throw call.refusal("of a device or a command, which is no file");
        }
        Path path = Path.of(place);
        if (CobolByteFiles.isInLibrary(path)) {
            throw call.refusal(LIBRARY);
        }
        return new Place(path, CobolFile.namesFolder(place));
    }

    /** What is there: its attributes, or null; `failure` is then the status, 0 if it only is missing. */
    private record Found(BasicFileAttributes attributes, int failure) {
        boolean isMissing() {
            return attributes == null && failure == 0;
        }

        boolean isFolder() {
            return attributes != null && attributes.isDirectory();
        }
    }

    /** `ofLink`: a symbolic link is what is looked at, not the file it names. */
    private Found found(Place place, boolean ofLink) throws IOException {
        Path path = place.path;
        try {
            // "link/" is the folder which the link names.
            LinkOption[] options = ofLink && !place.isFolderName ? new LinkOption[] {LinkOption.NOFOLLOW_LINKS} : new LinkOption[0];
            Found found = new Found(Files.readAttributes(path, BasicFileAttributes.class, options), 0);
            return place.isFolderName && !found.isFolder() ? new Found(null, fails(CobolByteFiles.NO_FOLDER)) : found;
        } catch (IOException e) {
            if (e instanceof NoSuchFileException && hasFolder(path)) {
                return new Found(null, 0);
            }
            return new Found(null, ofError(e, path));
        }
    }

    /** The file which is to be made: a name which can only be that of a folder is one in a folder which is missing. */
    private Found foundTarget(Place place, boolean ofLink) throws IOException {
        Found found = found(place, ofLink);
        return found.isMissing() && place.isFolderName ? new Found(null, fails(CobolByteFiles.NO_FOLDER)) : found;
    }

    /** Changes of a run which was ended are not lost, nor is the file taken without them. */
    private void withoutChanges(Path path, boolean isAlone) {
        String left = CobolFile.leftBeside(path, isAlone);
        if (left != null) {
            throw call.refusal(left);
        }
    }

    /**
     * The file is not open in this run, and no other run has it, or with `onlyReads` none which writes it: that is kept so as long as `locks` are
     * held, into which the locks are put.
     */
    private void take(Path path, boolean onlyReads, List<CobolFile.RunLock> locks) {
        if (CobolFile.OPEN.stream().anyMatch(f -> f.isAt(path)) || CobolByteFiles.hasOpen(path)) {
            throw neverOfFile("of a file which the run has open");
        }
        boolean isLocked = false;
        if (Files.isRegularFile(path)) {
            CobolFile.RunLock lock;
            try {
                lock = CobolFile.RunLock.take(CobolFile.RunLock.beside(path, CobolByteFiles.LOCK), !onlyReads, CobolByteFiles.TRIES);
                if (lock == null) {
                    throw neverOfFile(ELSEWHERE);
                }
                locks.add(lock);
                isLocked = true;
            } catch (IOException e) {
                // As for OPEN, where no lock can be had, as in a folder without the right to write.
            }
            if (isLocked && onlyReads) {
                CobolFile.Mark mark = CobolFile.markOfReader(path);
                if (!mark.isAllowed()) {
                    throw neverOfFile(ELSEWHERE);
                }
                locks.add(mark.lock());
            }
        }
        withoutChanges(path, isLocked && !onlyReads);
    }

    /** The mark goes before the lock. */
    private static void free(List<CobolFile.RunLock> locks) {
        for (int i = locks.size() - 1; i >= 0; i--) {
            CobolByteFiles.free(locks.get(i));
        }
    }

    private int check() throws IOException {
        String name = name(0);
        if (name == null) {
            return fails(CobolByteFiles.NO_NAME);
        }
        Place place = file(name, false);
        Found found = found(place, false);
        if (found.isFolder()) {
            throw neverOfFile("of a folder");
        }
        if (found.attributes == null) {
            call.leavesBuffer("UCA059", DETAILS);
            return found.isMissing() ? CobolByteFiles.NOT_FOUND : found.failure;
        }
        withoutChanges(place.path, false);
        at.put(1, 0, details(found.attributes));
        return 0;
    }

    /** The size and the time of the last change, as ACCEPT FROM TIME has the time zone: COMP-X, 16 bytes (HRCLRHCALL1I). */
    private static String details(BasicFileAttributes file) {
        ZonedDateTime time = file.lastModifiedTime().toInstant().atZone(ZoneId.systemDefault());
        StringBuilder out = new StringBuilder();
        for (int shift = 56; shift >= 0; shift -= 8) {
            out.append((char) (file.size() >>> shift & 0xFF));
        }
        int[] rest = {time.getDayOfMonth(), time.getMonthValue(), time.getYear() >> 8, time.getYear(), time.getHour(), time.getMinute(),
            time.getSecond(), time.getNano() / 10_000_000};
        for (int n : rest) {
            out.append((char) (n & 0xFF));
        }
        return out.toString();
    }

    private int copy() throws IOException {
        String ofFrom = name(0);
        String ofTo = name(1);
        if (ofFrom == null || ofTo == null) {
            return fails(CobolByteFiles.NO_NAME);
        }
        Place ofSource = file(ofFrom, false);
        Place ofTarget = file(ofTo, true);
        Path from = ofSource.path;
        Path to = ofTarget.path;
        Found source = found(ofSource, false);
        if (source.isFolder()) {
            return fails(CobolByteFiles.IS_FOLDER);
        }
        if (source.attributes == null) {
            return source.isMissing() ? CobolByteFiles.NOT_FOUND : source.failure;
        }
        Found target = foundTarget(ofTarget, false);
        if (target.isFolder()) {
            return fails(CobolByteFiles.IS_FOLDER);
        }
        if (target.attributes != null && CobolByteFiles.isSame(from, to)) {
            throw neverOfFile("of a file onto itself");
        }
        if (target.failure != 0) {
            return target.failure;
        }
        List<CobolFile.RunLock> locks = new ArrayList<>();
        try {
            take(from, true, locks);
            take(to, false, locks);
            return copied(from, to, target.attributes != null);
        } finally {
            free(locks);
        }
    }

    private int copied(Path from, Path to, boolean isThere) throws IOException {
        InputStream in;
        try {
            in = Files.newInputStream(from);
        } catch (IOException e) {
            return ofError(e, from);
        }
        try (in) {
            OutputStream out;
            try {
                // It is made, or made empty.
                out = Files.newOutputStream(to);
            } catch (IOException e) {
                // "exists as a read-only file" (mgcblr of Server Express 4.0 SP2).
                return isThere && e instanceof AccessDeniedException ? CobolByteFiles.NO_RIGHTS : ofError(e, to);
            }
            try (out) {
                // Not transferTo: that asks for the size, which is 0 for a file of the system as in /proc, and copies nothing then.
                byte[] bytes = new byte[1 << 16];
                for (int n = in.read(bytes); n >= 0; n = in.read(bytes)) {
                    out.write(bytes, 0, n);
                }
            } catch (IOException e) {
                // The target is empty or has a part of the source then: the system has no copy which is done whole or not at all.
                return ofError(e, to);
            }
        }
        return 0;
    }

    private int delete() throws IOException {
        String name = name(0);
        if (name == null) {
            return fails(CobolByteFiles.NO_NAME);
        }
        Place place = file(name, false);
        Path path = place.path;
        Found found = found(place, true);
        if (found.isFolder()) {
            return fails(CobolByteFiles.IS_FOLDER);
        }
        if (found.attributes == null) {
            return found.isMissing() ? CobolByteFiles.NOT_FOUND : found.failure;
        }
        List<CobolFile.RunLock> locks = new ArrayList<>();
        try {
            take(path, false, locks);
            Files.delete(path);
            return 0;
        } catch (IOException e) {
            return ofError(e, path);
        } finally {
            free(locks);
        }
    }

    private int rename() throws IOException {
        String ofOld = name(0);
        String ofNew = name(1);
        if (ofOld == null || ofNew == null) {
            return fails(CobolByteFiles.NO_NAME);
        }
        // "If old-filename contains a pathname ..., this must contain the same pathname"; without one the current directory is assumed
        // (HRCLRHCALL3R).
        if (!folderOf(ofOld).equals(folderOf(ofNew))) {
            throw neverOfFile("with another folder in the new name");
        }
        Place ofSource = file(ofOld, false);
        Place ofTarget = file(ofNew, true);
        Path old = ofSource.path;
        Path other = ofTarget.path;
        Found source = found(ofSource, true);
        if (source.isFolder()) {
            return fails(CobolByteFiles.IS_FOLDER);
        }
        if (source.attributes == null) {
            return source.isMissing() ? CobolByteFiles.NOT_FOUND : source.failure;
        }
        Found target = foundTarget(ofTarget, true);
        if (target.attributes != null) {
            throw neverOfFile("to a name which exists");
        }
        if (target.failure != 0) {
            return target.failure;
        }
        List<CobolFile.RunLock> locks = new ArrayList<>();
        try {
            take(old, false, locks);
            take(other, false, locks);
            // Without the option Java would copy it to another disk.
            Files.move(old, other, StandardCopyOption.ATOMIC_MOVE);
            return 0;
        } catch (IOException e) {
            return ofError(e, other);
        } finally {
            free(locks);
        }
    }

    /** With the separator at its end; empty without one. */
    private String folderOf(String name) {
        return name.substring(0, endOf(separators(name, Cobol.onWindows())));
    }

    // -- folders --------------------------------------------------------------

    /** The place of the folder in the parameter, for the routines which make, remove or change one; null without a name. */
    private Path folder() {
        String name = name(0);
        if (name == null) {
            return null;
        }
        withoutWildcard(name);
        Cobol.describe();
        if (Cobol.describedFiles != null && !Cobol.describedOtherFiles) {
            throw call.refusal(FOLDER_NOT_NAMED);
        }
        return Cobol.at(call.names.folderOfRoutine(name));
    }

    private int createFolder() throws IOException {
        Path path = folder();
        if (path == null) {
            return fails(CobolByteFiles.NO_NAME);
        }
        try {
            Files.createDirectory(path);
            return 0;
        } catch (FileAlreadyExistsException e) {
            return fails(NOT_KNOWN);
        } catch (IOException e) {
            return ofError(e, path);
        }
    }

    private int deleteFolder() throws IOException {
        Path path = folder();
        if (path == null) {
            return fails(CobolByteFiles.NO_NAME);
        }
        try {
            if (!Files.readAttributes(path, BasicFileAttributes.class, LinkOption.NOFOLLOW_LINKS).isDirectory()) {
                return fails(NOT_KNOWN);
            }
            if (CobolByteFiles.isSame(path, current())) {
                throw neverOfFile("of the current folder");
            }
            try (DirectoryStream<Path> all = Files.newDirectoryStream(path)) {
                // "The directory is deleted only if it is empty" (HRCLRHCALL1R).
                if (all.iterator().hasNext()) {
                    return fails(NOT_KNOWN);
                }
            }
            Files.delete(path);
            return 0;
        } catch (IOException e) {
            return ofError(e, path);
        }
    }

    private int changeFolder() throws IOException {
        Path path = folder();
        if (path == null) {
            return fails(CobolByteFiles.NO_NAME);
        }
        try {
            if (!Files.readAttributes(path, BasicFileAttributes.class).isDirectory()) {
                return fails(NOT_KNOWN);
            }
            // Who may not enter a folder may not look at "." in it.
            Files.readAttributes(path.resolve("."), BasicFileAttributes.class);
        } catch (IOException e) {
            return ofError(e, path);
        }
        Cobol.folder = path.toRealPath();
        return 0;
    }

    private static Path current() {
        return Cobol.folder != null ? Cobol.folder : Path.of("").toAbsolutePath();
    }

    private String nameOfCurrent() {
        String path = current().toString();
        if (Cobol.onWindows()) {
            return Cobol.charsOfUtf8(path);
        }
        String bytes = Cobol.jvmBytes(path);
        if (bytes == null || path.indexOf('\uFFFD') >= 0) {
            throw new IllegalStateException("not supported in Java: the name of the current folder, " + path + ", has bytes which are no character of "
                + Cobol.jnu() + ", in which the JVM reads it (run Java with a locale of the encoding of the name)");
        }
        return bytes;
    }

    private int readFolder() {
        int length = call.number(1);
        if (length > at.size(0)) {
            throw neverWith("with path-name-length " + length + ", more than the " + at.size(0) + " bytes of path-name");
        }
        String folder = nameOfCurrent();
        if (folder.length() > length) {
            return fails(NOT_KNOWN);
        }
        at.put(0, 0, filled(folder, length, ' '));
        return 0;
    }

    private int currentFolder() {
        BigInteger flags = whole(call.values[0]);
        BigInteger length = whole(call.values[1]);
        if (flags.signum() != 0) {
            return 129;
        }
        int size = at.size(0);
        if (length.signum() < 0 || length.compareTo(BigInteger.valueOf(size)) > 0) {
            throw call.refusal("with name-length " + length + ", and directory-name has " + size + " bytes");
        }
        String folder = nameOfCurrent();
        if (folder.indexOf(' ') >= 0) {
            folder = '"' + folder + '"';
        }
        if (folder.length() > length.intValue()) {
            return 128;
        }
        at.put(0, 0, filled(folder, length.intValue(), ' '));
        return 0;
    }

    private static BigInteger whole(Number n) {
        return new java.math.BigDecimal(n.toString()).toBigInteger();
    }

    // -- names ----------------------------------------------------------------

    private static String filled(String bytes, int length, char with) {
        return bytes + String.valueOf(with).repeat(Math.max(0, length - bytes.length()));
    }

    /** Where the separators of folders are, which are characters of their own; `windows`: with those of Windows. */
    private List<Integer> separators(String name, boolean windows) {
        boolean[] starts = call.names.startsOf(name);
        List<Integer> out = new ArrayList<>();
        for (int i = 0; i < name.length(); i++) {
            char c = name.charAt(i);
            if (starts[i] && (c == '/' || windows && (c == '\\' || c == ':'))) {
                out.add(i);
            }
        }
        return out;
    }

    private static int endOf(List<Integer> separators) {
        return separators.isEmpty() ? 0 : separators.get(separators.size() - 1) + 1;
    }

    /** In capitals: the letters of ASCII which are characters of their own. */
    private String folded(String name) {
        boolean[] starts = call.names.startsOf(name);
        StringBuilder out = new StringBuilder(name);
        for (int i = 0; i < name.length(); i++) {
            char c = name.charAt(i);
            if (starts[i] && c >= 'a' && c <= 'z') {
                out.setCharAt(i, (char) (c - 0x20));
            }
        }
        return out.toString();
    }

    /** Two bytes of the group of split and join, COMP-X. */
    private int word(int from) {
        String bytes = at.read(0, from, 2);
        return bytes.charAt(0) << 8 | bytes.charAt(1);
    }

    private static String wordOf(int n) {
        return "" + (char) (n >> 8 & 0xFF) + (char) (n & 0xFF);
    }

    /** The first fields of that group: that it is one of these, and its flag1. */
    private int flagOfGroup() {
        int length = word(0);
        if (length != 24) {
            throw neverWith("with cblte-sj-param-length " + length);
        }
        if (at.size(0) < 24) {
            call.decide(SHORT_GROUP);
        }
        return at.read(0, 2, 1).charAt(0);
    }

    /** What ends the name of split and locate. */
    private static CobolLibrary.End endOfName(boolean byNull) {
        return byNull ? CobolLibrary.End.NULL : CobolLibrary.End.NAME;
    }

    /** The name in `bytes`, ended by a space or by x"00". */
    private String text(String bytes, boolean byNull) {
        int zero = bytes.indexOf('\0');
        String name;
        if (byNull) {
            name = zero < 0 ? bytes : bytes.substring(0, zero);
            if (name.indexOf('"') >= 0) {
                throw illegal("a name which x\"00\" ends with a quotation mark in it");
            }
        } else {
            name = CobolByteFiles.nameOf(bytes);
            // What comes behind the name in the item does not count, but x"00" is no end here.
            int space = bytes.indexOf(' ');
            if (zero >= 0 && (space < 0 || zero <= space)) {
                throw illegal("a name with x\"00\" in it");
            }
        }
        if (name.isEmpty()) {
            throw illegal("an empty name");
        }
        return name;
    }

    private static boolean has(String name, boolean[] starts, int from, int to, String wanted) {
        for (int i = from; i < to; i++) {
            if (starts[i] && wanted.indexOf(name.charAt(i)) >= 0) {
                return true;
            }
        }
        return false;
    }

    private int split() {
        int flag = flagOfGroup();
        int length = word(18);
        if (length > at.size(1)) {
            throw neverWith("with cblte-sj-split-buf-len " + length + ", more than the " + at.size(1) + " bytes of split-buffer");
        }
        boolean byNull = (flag & 2) != 0;
        String buffer = at.text(1, 0, length, endOfName(byNull));
        String name = text(buffer, byNull);
        List<Integer> separators = separators(name, true);
        String own = name;
        if (!Cobol.onWindows() && separators.stream().anyMatch(i -> own.charAt(i) != '/')) {
            call.decide(OF_WINDOWS);
        }
        boolean isQuoted = !byNull && !buffer.startsWith(name);
        int endOfPath = endOf(separators);
        int path;
        if (endOfPath == 0) {
            path = 0;
        } else if (endOfPath == 1 && name.charAt(0) != ':') {
            call.decide(ROOT);
            path = 1;
        } else {
            // "This includes any following colon".
            path = name.charAt(endOfPath - 1) == ':' ? endOfPath : endOfPath - 1;
        }
        boolean[] starts = call.names.startsOf(name);
        int size = name.length();
        int period = -1;
        for (int i = size - 1; i >= endOfPath && period < 0; i--) {
            if (starts[i] && name.charAt(i) == '.') {
                period = i;
            }
        }
        // The fields of "On Exit": 3 to 17, and first-path-component-length at 22, of which a group of 23 bytes has one byte (UCA065).
        StringBuilder fields = new StringBuilder().append((char) ((has(name, starts, endOfPath, size, "*?") ? 1 : 0) | (has(name, starts, 0, endOfPath, "*?") ? 2 : 0)
            | (has(name, starts, 0, size, " ") ? 4 : 0)));
        fields.append(wordOf(1)).append(wordOf(path)).append(wordOf(endOfPath + 1)).append(wordOf((period < 0 ? size : period) - endOfPath));
        // "if the extension is spaces": its length is 1, and it is the period.
        boolean isPeriod = period == size - 1;
        fields.append(wordOf(period < 0 ? size + 1 : isPeriod ? period + 1 : period + 2));
        fields.append(wordOf(period < 0 ? 0 : isPeriod ? 1 : size - period - 1)).append(wordOf(size));
        String first = wordOf(separators.isEmpty() ? path : separators.get(0) + 1);
        if ((flag & 1) != 0) {
            name = folded(name);
        }
        at.put(0, 3, fields.toString());
        at.put(0, 22, at.size(0) < 24 ? first.substring(1) : first);
        at.put(1, 0, isQuoted ? filled(name, length, ' ') : name);
        return 0;
    }

    /** A part of the name to join: `which` is the buffer, `from` the place of its offset in the group; `end` is null if only the length ends it. */
    private String part(int which, int from, int length, CobolLibrary.End end, String what) {
        if (length == 0) {
            return "";
        }
        int offset = word(from);
        int size = at.size(which);
        if (offset == 0 || offset - 1 + length > size) {
            throw neverWith("with offset " + offset + " and length " + length + " of the " + what + ", whose buffer has " + size + " bytes");
        }
        String bytes = end == null ? at.read(which, offset - 1, length) : at.text(which, offset - 1, length, end);
        if (end != null) {
            int last = bytes.indexOf(end == CobolLibrary.End.NULL ? '\0' : ' ');
            bytes = last < 0 ? bytes : bytes.substring(0, last);
        }
        if (bytes.indexOf('\0') >= 0 || bytes.indexOf('"') >= 0) {
            throw illegal("a " + what + " with x\"00\" or a quotation mark in it");
        }
        return bytes;
    }

    private int join() {
        int flag = flagOfGroup();
        int length = word(20);
        if (length > at.size(1)) {
            throw neverWith("with cblte-sj-join-buf-len " + length + ", more than the " + at.size(1) + " bytes of join-buffer");
        }
        int ofPath = word(6);
        int ofBase = word(10);
        int ofExtension = word(14);
        boolean byNull = (flag & 2) != 0;
        // flag2 "is ignored" with bit 1 of flag1 (HRCLRHCALL2S).
        CobolLibrary.End end = byNull ? CobolLibrary.End.NULL : (at.read(0, 3, 1).charAt(0) & 4) == 0 ? CobolLibrary.End.SPACE : null;
        String name = part(2, 4, ofPath, end, "path");
        String base = part(3, 8, ofBase, end, "basename");
        String extension = part(4, 12, ofExtension, end, "extension");
        if (name.length() == 1 && (name.charAt(0) >= 'a' && name.charAt(0) <= 'z' || name.charAt(0) >= 'A' && name.charAt(0) <= 'Z')) {
            if (Cobol.onWindows()) {
                name += ':';
            } else {
                call.decide(DRIVE);
            }
        }
        if (!name.isEmpty() && endOf(separators(name, true)) != name.length() && !base.isEmpty()) {
            // The page says a backslash, its example for UNIX a slash (HRCLRHCALL0B).
            name += Cobol.onWindows() ? '\\' : '/';
        }
        name += base;
        if (!extension.isEmpty()) {
            name += '.';
        }
        if (!extension.equals(".")) {
            name += extension;
        }
        if (name.isEmpty()) {
            throw illegal("an empty name");
        }
        if (name.length() > length) {
            return 1;
        }
        if ((flag & 1) != 0) {
            name = folded(name);
        }
        at.put(0, 16, wordOf(name.length()));
        at.put(1, 0, filled(name, length, byNull ? '\0' : ' '));
        return 0;
    }

    private int locate() throws IOException {
        int mode = call.number(1);
        if ((mode & 0x7C) != 0 || (mode & 3) == 3) {
            throw neverWith("with user-mode " + mode);
        }
        boolean byNull = (mode & 0x80) != 0;
        String name = text(at.text(0, 0, at.size(0), endOfName(byNull)), byNull);
        String head = at.read(2, 0, 2);
        int length = head.charAt(0) << 8 | head.charAt(1);
        if (length + 2 > at.size(2)) {
            throw neverWith("with buffer-len " + length + ", more than the " + (at.size(2) - 2) + " bytes of buffer");
        }
        int next = mode & 3;
        // path-flag tells only with user-mode 2 which path comes next.
        int given = next == 2 ? call.number(4) : 0;
        if (next == 2 && (lastFlag != given || !name.equals(lastName))) {
            throw neverWith("with user-mode " + mode + " and path-flag " + given + ", which no call before it gave for this name");
        }
        List<String> all = expanded(name);
        if (all == null) {
            lastName = null;
            at.put(3, 0, "\0");
            return 1;
        }
        boolean hasVariable = name.charAt(0) == '$';
        int index = 0;
        boolean isThere = false;
        if (next == 0) {
            for (int i = 0; i < all.size() && !isThere; i++) {
                Place place = file(all.get(i), false);
                if (!place.isFolderName && isFile(place.path)) {
                    index = i;
                    isThere = true;
                }
            }
        } else if (next == 2) {
            // The path-flag counts the paths from 1, and is 0 without a variable.
            if (given >= all.size() || !hasVariable) {
                at.put(3, 0, "\0");
                return 2;
            }
            index = given;
        }
        String found = all.get(index);
        if (!byNull && found.indexOf(' ') >= 0) {
            found = '"' + found + '"';
        }
        if (found.length() > length) {
            at.put(3, 0, "\0");
            return 3;
        }
        int pathFlag = hasVariable ? index + 1 : 0;
        if (next != 0) {
            lastFlag = pathFlag;
            lastName = name;
        }
        at.put(2, 2, filled(found, length, byNull ? '\0' : ' '));
        at.put(3, 0, isThere ? "\3" : "\0");
        at.put(4, 0, String.valueOf((char) pathFlag));
        return 0;
    }

    /** Whether there is one, as `found` tells it; a failure for which there is no status ends the run. */
    private boolean isFile(Path path) throws IOException {
        try {
            return !Files.readAttributes(path, BasicFileAttributes.class).isDirectory();
        } catch (IOException e) {
            boolean isTold = e instanceof NoSuchFileException || e instanceof AccessDeniedException || !hasFolder(path) || why(e).contains("Not a directory");
            if (isTold) {
                return false;
            }
            throw e;
        }
    }

    /**
     * The names which "$DATA/a.dat" stands for, one for each path in the variable; the name itself without a variable. Null if the
     * variable does not exist.
     */
    private List<String> expanded(String name) {
        int dollar = name.indexOf('$');
        if (dollar < 0) {
            return List.of(name);
        }
        if (dollar != 0 || name.indexOf('$', 1) >= 0) {
            throw neverWith("of a name with a $ which does not begin it");
        }
        boolean windows = Cobol.onWindows();
        List<Integer> separators = separators(name, windows);
        int end = separators.isEmpty() ? name.length() : separators.get(0);
        String value = call.names.variableOfRoutine(name.substring(1, end));
        if (value == null) {
            return null;
        }
        String[] paths = value.split(windows ? ";" : ":", -1);
        if (paths.length > 255 || java.util.Arrays.stream(paths).anyMatch(String::isEmpty)) {
            throw neverWith("of a variable with an empty path, or with more than 255 of them");
        }
        String rest = name.substring(Math.min(end + 1, name.length()));
        List<String> out = new ArrayList<>();
        for (String path : paths) {
            boolean ends = endOf(separators(path, windows)) == path.length();
            out.add(rest.isEmpty() ? path : ends ? path + rest : path + (windows ? '\\' : '/') + rest);
        }
        return out;
    }
}
