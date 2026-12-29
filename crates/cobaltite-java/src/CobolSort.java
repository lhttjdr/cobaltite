import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.Iterator;
import java.util.List;
import java.util.function.Function;
import java.util.function.ToDoubleFunction;

/**
 * The work file of SORT and MERGE in a program which was made from COBOL: it gets records, sorts them, and gives them
 * back. Those with the same keys stay in their order.
 */
final class CobolSort {

    private final String name;
    private final int size;
    private int smallest;
    private boolean isGnuCobol;
    private final List<String> records = new ArrayList<>();
    /** Null if nothing is sorted. */
    private Key[] keys;
    private boolean isSorted;
    /** Those which were not given back yet. Null if nothing is sorted, or after the end. */
    private Iterator<String> rest;
    /** What {@link #withLength} says, or -1. */
    private long given = -1;
    private boolean isGiven;
    /** That of the record which {@link #next} gave last. */
    private int length;

    CobolSort(String name, int size) {
        this.name = name;
        this.size = size;
        this.smallest = size;
    }

    /** The records have different lengths, but none is shorter than this. */
    CobolSort lengthsFrom(int smallest) {
        this.smallest = smallest;
        return this;
    }

    /**
     * Each record has the length of the longest one, and so it is written. Files which cannot be opened are left out, and
     * after the last record there is always none.
     */
    CobolSort asGnuCobol() {
        isGnuCobol = true;
        return this;
    }

    /** A key: a part of the record, and how two of them are compared. */
    static final class Key {
        private final int position, length;
        private final Comparator<String> comparison;
        /** That of its characters, or null. */
        private final Cobol.Order order;
        private final boolean descends;

        private Key(int position, int length, Comparator<String> comparison, Cobol.Order order, boolean descends) {
            this.position = position;
            this.length = length;
            this.comparison = comparison;
            this.order = order;
            this.descends = descends;
        }

        /** The same for DESCENDING. */
        Key reversed() {
            return new Key(position, length, comparison, order, !descends);
        }

        private String part(String record) {
            return record.substring(position - 1, position - 1 + length);
        }

        private int compare(String a, String b) {
            return descends ? comparison.compare(part(b), part(a)) : comparison.compare(part(a), part(b));
        }

        /** [MF] Asks for the order of two characters which decides here, if the pages leave it open with NATIVE"EBCDIC". */
        private void ask(String a, String b) {
            char[] pair = order == null ? null : order.undecided(part(a), part(b));
            if (pair != null) {
                order.ask(pair, false);
            }
        }
    }

    /** Which record comes first by the keys. */
    private int compare(String a, String b) {
        for (Key key : keys) {
            int compared = key.compare(a, b);
            if (compared != 0) {
                return compared;
            }
        }
        return 0;
    }

    /** The same, where the point is asked for an order which is not decided: UDI084. */
    private int inOrder(String a, String b) {
        for (Key key : keys) {
            int compared = key.compare(a, b);
            if (compared != 0) {
                key.ask(a, b);
                return compared;
            }
        }
        return 0;
    }

    /** Orders by the characters in this part of the record. Positions are from 1. */
    static Key text(int position, int length) {
        return new Key(position, length, Comparator.naturalOrder(), null, false);
    }

    /** The same in an order of characters. */
    static Key text(int position, int length, Cobol.Order order) {
        return new Key(position, length, order::compare, order, false);
    }

    /** Orders by the number in this part of the record. */
    static Key number(int position, int length, Function<String, BigDecimal> value) {
        return new Key(position, length, Comparator.comparing(value), null, false);
    }

    /** Orders by the COMP-1 or COMP-2 in this part of the record. */
    static Key floating(int position, int length, ToDoubleFunction<String> value) {
        return new Key(position, length, Comparator.comparingDouble(part -> Cobol.valid(value.applyAsDouble(part))), null, false);
    }

    /** Before {@link #begin}: none of these, the others of the program, is sorted now, as in a procedure of a SORT there can be no other. */
    CobolSort alone(CobolSort... others) {
        for (CobolSort other : others) {
            if (other.keys != null) {
                throw new IllegalStateException("the SORT or MERGE of " + name + " is executed in a procedure of that of " + other.name + ", where there can be none");
            }
        }
        return this;
    }

    /** From here on it gets records, which the first key orders, and the next one those which have the same. */
    void begin(Key... all) {
        if (keys != null) {
            throw new IllegalStateException(name + " is sorted again before that came to its end");
        }
        keys = all;
    }

    /** For the next record: the value of the item of RECORD VARYING DEPENDING ON, of which that many characters are taken. */
    CobolSort withLength(long length) {
        given = length;
        isGiven = true;
        return this;
    }

    /** How long the record is which was given back last. */
    int length() {
        return length;
    }

    void add(String record) {
        if (isGiven) {
            isGiven = false;
            if (given < smallest || given > size) {
                throw new IllegalStateException("RELEASE for " + name + " failed, as the item of RECORD VARYING DEPENDING ON has no length which its records can have");
            }
            record = Cobol.pad(record, size).substring(0, (int) given);
        }
        if (keys == null || isSorted) {
            throw new IllegalStateException("RELEASE for " + name + " is not in the INPUT PROCEDURE of its SORT");
        }
        String all = smallest == size ? Cobol.pad(record, size) : record;
        if (all.length() < smallest) {
            throw new IllegalStateException("a record for " + name + " has only " + all.length() + " characters");
        }
        records.add(all);
    }

    /**
     * Adds all records of a file. An error for which the file has a declarative, as {@link CobolFile#declaringInSort} told, ends that, and the caller
     * performs the declarative.
     */
    void addAll(CobolFile file) {
        addAll(file, false);
    }

    /** The same for a file which has to be in order. */
    void merge(CobolFile file) {
        addAll(file, true);
    }

    private void addAll(CobolFile file, boolean isInOrder) {
        file.leavesErrors(isGnuCobol);
        if (isOpened(file, file::openInput)) {
            readAll(file, isInOrder);
        }
        file.leavesErrors(false);
    }

    private void readAll(CobolFile file, boolean isInOrder) {
        int first = records.size();
        for (String record = file.inSort().over("").read(); record != null; record = file.inSort().over("").read()) {
            add(file.whole(record));
            int last = records.size() - 1;
            if (isInOrder && last > first && inOrder(records.get(last - 1), records.get(last)) > 0) {
                throw new IllegalStateException("the records of " + file.name() + " are not in the order of the keys of MERGE");
            }
        }
        if (!file.isAtEnd()) {
            if (file.needsDeclarative("reading")) {
                return;
            }
            file.checkForSort("reading");
        }
        close(file);
    }

    private static void close(CobolFile file) {
        file.inSort().close();
        if (!file.needsDeclarative("closing")) {
            file.checkForSort("closing");
        }
    }

    /** [MF] After a declarative which a file of USING or GIVING needed, see {@link CobolFile#endsInSort}. */
    void goOn(CobolFile file, boolean isMerge, String[] point) {
        if (file.endsInSort(isMerge, point)) {
            close(file);
        }
    }

    /** GnuCOBOL leaves out a file which cannot be opened. */
    private boolean isOpened(CobolFile file, java.lang.Runnable open) {
        file.forSort();
        file.inSort();
        open.run();
        if (isGnuCobol) {
            return file.isGood();
        }
        if (file.needsDeclarative("opening")) {
            return false;
        }
        file.checkForSort("opening");
        return true;
    }

    void sort() {
        // Also finds keys which are no numbers if there is only one record.
        records.forEach(r -> compare(r, r));
        records.sort(this::compare);
        // [MF] Asked here and not by the sort, whose pairs depend on its algorithm: some pair is open exactly if one of these is
        // (in_order of cobaltite-runtime).
        for (int i = 1; i < records.size(); i++) {
            inOrder(records.get(i - 1), records.get(i));
        }
        isSorted = true;
        rest = records.iterator();
    }

    /** The next record, or null if there are no more. */
    String next() {
        if (rest == null) {
            throw new IllegalStateException("RETURN for " + name + " is not in the OUTPUT PROCEDURE of its SORT, or after the end");
        }
        if (rest.hasNext()) {
            String record = rest.next();
            length = record.length();
            return Cobol.strip(record);
        }
        if (!isGnuCobol) {
            rest = null;
        }
        return null;
    }

    /** Writes all records to a file. */
    void writeTo(CobolFile file) {
        writeTo(file, file.size);
    }

    /** The same for a file whose records have only so many characters now, as GnuCOBOL does it. */
    void writeTo(CobolFile file, long length) {
        file.leavesErrors(isGnuCobol);
        if (isOpened(file, file::openOutput)) {
            writeAll(file, length);
        }
        file.leavesErrors(false);
    }

    private void writeAll(CobolFile file, long length) {
        long number = 0;
        for (String record : records) {
            number++;
            file.inSort();
            if (isGnuCobol) {
                file.withLength(Math.max(0, Math.min(length, file.size))).write(number, Cobol.pad(record, file.size));
            } else {
                file.write(number, record);
            }
            if (file.needsDeclarative("writing")) {
                return;
            }
            file.checkForSort("writing");
        }
        close(file);
    }

    void end() {
        keys = null;
        isSorted = false;
        rest = null;
        records.clear();
    }
}
