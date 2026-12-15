import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.nio.file.AccessDeniedException;
import java.nio.file.Files;
import java.nio.file.InvalidPathException;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.LinkedHashSet;
import java.util.Set;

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
        PRINT
    }

    static final Set<CobolFile> OPEN = new LinkedHashSet<>();

    private final Kind kind;
    private final String name;
    private String assigned;
    /** The length of the longest record. */
    final int size;
    /** The length of the shortest record. */
    int smallest;
    private boolean hasStatus;
    private boolean hasOnlyWhole;
    private boolean hasOnlyText;
    /** What {@link #opensDirectories} says. */
    private boolean opensDirectories;

    private InputStream input;
    private OutputStream output;
    /** To read and replace records. */
    private RandomAccessFile both;
    private String status = "00";
    private boolean isAtEnd;
    /** The length of the record which was read last, or -1. */
    private int lastRead = -1;
    /** The length of the record which was read last, whatever was done since. */
    int lengthRead;
    /** What {@link #withLength} says. */
    private long wantedLength;
    private boolean hasLength;
    private boolean isInLine;
    /** What {@link #over} says, or null. */
    private String area;

    private CobolFile(Kind kind, String name, String assigned, int size) {
        this.kind = kind;
        this.name = name;
        this.assigned = assigned;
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

    static CobolFile print(String name, String assigned, int size) {
        return new CobolFile(Kind.PRINT, name, assigned, size);
    }

    /** The name of the file which is opened next, if an item has it: a path, or an environment variable with one. */
    CobolFile named(String name) {
        assigned = new String(name.getBytes(StandardCharsets.ISO_8859_1), StandardCharsets.UTF_8).replaceAll("[ \0]+\\z", "");
        return this;
    }

    /** For a program which looks at {@link #status}. */
    CobolFile withStatus() {
        hasStatus = true;
        return this;
    }

    /**
     * If the last record is not complete the program ends, except where it is known what comes after it. Compiled by GnuCOBOL it would go on, with what there was
     * before in the rest of the record.
     */
    CobolFile onlyWhole() {
        hasOnlyWhole = true;
        return this;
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

    /** The records have different lengths, but none is shorter than this. */
    CobolFile lengthsFrom(int smallest) {
        this.smallest = smallest;
        return this;
    }

    /** The FILE STATUS of what was done last. "00" is success, and "10" the end of the file. */
    String status() {
        return status;
    }

    /** Whether there was nothing more to read. */
    boolean isAtEnd() {
        return status.startsWith("1");
    }

    // -- open and close -----------------------------------------------------

    void openInput() {
        open(false, true, path -> {
            if (opensDirectories && Files.isDirectory(path)) {
                input = new BufferedInputStream(kind == Kind.LINES || kind == Kind.PRINT ? InputStream.nullInputStream() : new Directory());
            } else {
                input = new BufferedInputStream(Files.newInputStream(path));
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

    void openOutput() {
        open(true, path -> output = new BufferedOutputStream(Files.newOutputStream(path)));
    }

    /** To write after what is there. */
    void openExtend() {
        open(false, path -> output = new BufferedOutputStream(Files.newOutputStream(path, StandardOpenOption.APPEND)));
    }

    /** To read records and replace them. */
    void openInputOutput() {
        open(false, path -> {
            if (!Files.exists(path)) {
                throw new NoSuchFileException(path.toString());
            }
            both = new RandomAccessFile(path.toFile(), "rw");
        });
    }

    private interface Opener {
        void open(Path path) throws IOException;
    }

    boolean isOpen() {
        return input != null || output != null || both != null;
    }

    /** Opens it with one of the others, and gives whether it is open then. An error does not end the program. */
    final boolean tryOpen(Runnable open) {
        boolean had = hasStatus;
        hasStatus = true;
        open.run();
        hasStatus = had;
        return status.startsWith("0");
    }

    private void open(boolean isNew, Opener opener) {
        open(isNew, false, opener);
    }

    private void open(boolean isNew, boolean isInput, Opener opener) {
        if (isOpen()) {
            done("opening", "41");
            return;
        }
        String result;
        try {
            Path path = path();
            if (Files.isDirectory(path) && !(opensDirectories && isInput)) {
                throw new AccessDeniedException(path.toString());
            }
            opener.open(path);
            if (kind == Kind.COUNTED && !isNew && !isOfThisKind(path)) {
                abandon();
                done("opening", "39");
                return;
            }
            isAtEnd = false;
            lastRead = -1;
            isInLine = false;
            OPEN.add(this);
            result = "00";
        } catch (NoSuchFileException e) {
            // The directory is missing if the file is to be created.
            result = isNew ? "30" : "35";
        } catch (AccessDeniedException e) {
            result = "37";
        } catch (IOException | InvalidPathException e) {
            result = "30";
        }
        done("opening", result);
    }

    /** Only the length of the first record tells it. */
    private boolean isOfThisKind(Path path) throws IOException {
        try (InputStream content = Files.newInputStream(path)) {
            byte[] header = content.readNBytes(2);
            return header.length < 2 || ((header[0] & 255) << 8 | header[1] & 255) <= size;
        }
    }

    private void abandon() throws IOException {
        for (java.io.Closeable stream : new java.io.Closeable[] {input, output, both}) {
            if (stream != null) {
                stream.close();
            }
        }
        input = null;
        output = null;
        both = null;
    }

    final Path path() throws NoSuchFileException {
        if (assigned.isEmpty()) {
            throw new NoSuchFileException("");
        }
        return Path.of(place());
    }

    private String place() {
        if (!assigned.isEmpty() && assigned.chars().noneMatch(c -> c == '/' || c == '\\' || c == '=')) {
            for (String variable : new String[] {"DD_" + assigned, assigned}) {
                String value = System.getenv(variable);
                if (value != null && !value.isEmpty()) {
                    return value;
                }
            }
        }
        return assigned;
    }

    void close() {
        if (!isOpen()) {
            done("closing", "42");
            return;
        }
        String result = "00";
        try {
            if (output != null) {
                if (isInLine) {
                    output.write('\n');
                }
                output.close();
            } else {
                (input != null ? input : both).close();
            }
        } catch (IOException e) {
            result = "30";
        }
        input = null;
        output = null;
        both = null;
        OPEN.remove(this);
        done("closing", result);
    }

    /** At the end of the program: for the files which it left open. */
    static void closeAll() {
        for (CobolFile file : OPEN.toArray(new CobolFile[0])) {
            file.close();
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
        String rest = area;
        area = null;
        boolean isShorter = rest != null && record.length() < rest.length();
        return Cobol.left(isShorter ? record + rest.substring(record.length()) : record, size);
    }

    /** The next record. Null if there is none, or it cannot be read. */
    String read() {
        String record = null;
        try {
            record = readRecord();
        } catch (IOException e) {
            status = "30";
        }
        if (!isAtEnd()) {
            done("reading", status);
        }
        return record;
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
        if (input == null && both == null) {
            status = "47";
            return null;
        }
        if (isAtEnd) {
            status = "46";
            return null;
        }
        if (both == null && (kind == Kind.LINES || kind == Kind.PRINT)) {
            return readLine();
        }
        int length = size;
        if (hasLengths()) {
            byte[] header = readBytes(4);
            if (header.length == 0) {
                return atEnd();
            }
            length = header.length < 4 ? -1 : ((header[0] & 255) << 8 | header[1] & 255) - ownLength();
            boolean isWrong = length < 0 || header[2] != 0 || header[3] != 0;
            if (isWrong && kind == Kind.COUNTED) {
                status = "39";
                return null;
            }
            if (length < 0 || header[2] != 0 || header[3] != 0) {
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
        lastRead = bytes.length;
        lengthRead = lastRead;
        status = bytes.length < size ? "04" : "00";
        if (hasOnlyWhole && area == null && bytes.length < size) {
            fail("reading a whole record of");
        }
        if (hasLengths()) {
            status = bytes.length > size ? "04" : "00";
        }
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
            return input.readNBytes(count);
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
            input.mark(2);
            int c = input.read();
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
                int after = input.read();
                if (after == '\n') {
                    break;
                }
                input.reset();
                input.read();
                input.mark(1);
            }
            lengthRead = line.length();
            if (line.length() == size) {
                // It stays for the next one.
                if (c == '\r') {
                    pushBack(c);
                } else {
                    input.reset();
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

    private void pushBack(int c) {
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

    /** The same, where this has to be the length of the record which is named, as for REWRITE by GnuCOBOL. */
    CobolFile withLength(long length, int named) {
        return withLength(length == named ? length : -1);
    }

    /** What is written of a record. Null if it cannot have the length which {@link #withLength} says. */
    final String exact(String record) {
        if (!hasLength) {
            return record;
        }
        int length = takeLength();
        return length >= 0 ? Cobol.pad(record, size).substring(0, length) : null;
    }

    /** What {@link #withLength} says, or all. -1 if it is not valid. */
    final int takeLength() {
        long length = hasLength ? wantedLength : size;
        hasLength = false;
        return length >= smallest && length <= size ? (int) length : -1;
    }

    /** What is written of one of the records of a SORT, or null if that is too short. */
    final String sorted(String record) {
        String all = smallest == size ? Cobol.pad(record, size) : record;
        return all.length() < smallest ? null : all;
    }

    void write(String record) {
        if (kind == Kind.PRINT) {
            writeAfter(1, record);
            return;
        }
        write(record, bytes -> {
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
        String text = sorted(record);
        if (text == null) {
            done("writing", "44");
        } else {
            write(text);
        }
    }

    /** Writes only the record, as GnuCOBOL does without ADVANCING. */
    void writeOnLine(String record) {
        write(record, bytes -> output.write(bytes));
    }

    /** Advances by some lines, and then writes the record. */
    void writeAfter(int lines, String record) {
        write(record, bytes -> {
            advance(lines);
            output.write(bytes);
            isInLine = true;
        });
    }

    /** Writes the record, and then advances by some lines. */
    void writeBefore(int lines, String record) {
        write(record, bytes -> {
            output.write(bytes);
            advance(lines);
            isInLine = lines == 0;
        });
    }

    /** Writes the record at the top of a new page. */
    void writeAfterPage(String record) {
        write(record, bytes -> {
            output.write('\f');
            output.write(bytes);
            isInLine = true;
        });
    }

    /** Writes the record, and then starts a new page. */
    void writeBeforePage(String record) {
        write(record, bytes -> {
            output.write(bytes);
            output.write('\f');
            isInLine = false;
        });
    }

    /** Replaces the record which was read last. */
    void rewrite(String record) {
        String text = exact(record);
        if (text == null || both == null) {
            done("rewriting", text == null ? "44" : "49");
            return;
        }
        byte[] bytes = bytes(text);
        int length = lastRead;
        lastRead = -1;
        String result = length < 0 ? "43" : length != bytes.length ? "44" : "00";
        if (result.equals("00")) {
            try {
                both.seek(both.getFilePointer() - length);
                both.write(bytes);
            } catch (IOException e) {
                result = "30";
            }
        }
        done("rewriting", result);
    }

    private interface Writer {
        void write(byte[] bytes) throws IOException;
    }

    private void write(String record, Writer writer) {
        String text = exact(record);
        if (text == null || output == null) {
            done("writing", text == null ? "44" : "48");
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
        try {
            writer.write(bytes(text));
            done("writing", "00");
        } catch (IOException e) {
            done("writing", "30");
        }
    }

    private void advance(int lines) throws IOException {
        if (lines < 0) {
            throw new IllegalArgumentException("the number of lines to advance is " + lines);
        }
        if (lines == 0) {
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
            case VARYING, COUNTED, PRINT -> record;
        };
        return text.getBytes(StandardCharsets.ISO_8859_1);
    }

    // -- errors -------------------------------------------------------------

    final void done(String what, String result) {
        done(what, result, false);
    }

    /**
     * Sets the status. An error ends the program if that does not look at the status, except for the end of the file or
     * an invalid key if this is handled. Gives whether there is no error.
     */
    final boolean done(String what, String result, boolean isHandled) {
        status = result;
        area = null;
        boolean isGood = result.startsWith("0");
        boolean isExpected = isHandled && (result.startsWith("1") || result.startsWith("2"));
        if (!hasStatus && !isGood && !isExpected) {
            fail(what);
        }
        return isGood;
    }

    /** For what does not go on after an error, whether the program looks at the status or not. */
    final void check(String what) {
        if (!status.startsWith("0")) {
            fail(what);
        }
    }

    final void fail(String what) {
        throw new IllegalStateException(what + " " + name + " (" + place() + ") failed with the status " + status);
    }
}
