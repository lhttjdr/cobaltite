import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.Iterator;
import java.util.List;
import java.util.function.Function;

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
    private Comparator<String> order;
    private boolean isSorted;
    /** Those which were not given back yet. Null if nothing is sorted, or after the end. */
    private Iterator<String> rest;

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

    /** Orders by the characters in this part of the record. Positions are from 1. */
    static Comparator<String> text(int position, int length) {
        return Comparator.comparing(record -> record.substring(position - 1, position - 1 + length));
    }

    /** The same in an order of characters. */
    static Comparator<String> text(int position, int length, Cobol.Order order) {
        return Comparator.comparing(record -> record.substring(position - 1, position - 1 + length), order::compare);
    }

    /** Orders by the number in this part of the record. */
    static Comparator<String> number(int position, int length, Function<String, BigDecimal> value) {
        return Comparator.comparing(record -> value.apply(record.substring(position - 1, position - 1 + length)));
    }

    /** From here on it gets records, which the first key orders, and the next one those which have the same. */
    @SafeVarargs
    final void begin(Comparator<String>... keys) {
        if (order != null) {
            throw new IllegalStateException(name + " is sorted again before that came to its end");
        }
        order = keys[0];
        for (int i = 1; i < keys.length; i++) {
            order = order.thenComparing(keys[i]);
        }
    }

    void add(String record) {
        if (order == null || isSorted) {
            throw new IllegalStateException("RELEASE for " + name + " is not in the INPUT PROCEDURE of its SORT");
        }
        String all = smallest == size ? Cobol.pad(record, size) : record;
        if (all.length() < smallest) {
            throw new IllegalStateException("a record for " + name + " has only " + all.length() + " characters");
        }
        records.add(all);
    }

    /** Adds all records of a file. */
    void addAll(CobolFile file) {
        if (!isOpened(file, file::openInput)) {
            return;
        }
        for (String record = file.over("").read(); record != null; record = file.over("").read()) {
            add(file.whole(record));
        }
        if (!file.isAtEnd()) {
            file.check("reading");
        }
        file.close();
        file.check("closing");
    }

    private boolean isOpened(CobolFile file, Runnable open) {
        file.forSort();
        if (isGnuCobol) {
            return file.tryOpen(open);
        }
        open.run();
        file.check("opening");
        return true;
    }

    /** The same for a file which has to be in order. */
    void merge(CobolFile file) {
        int first = records.size();
        addAll(file);
        for (int i = first + 1; i < records.size(); i++) {
            if (order.compare(records.get(i - 1), records.get(i)) > 0) {
                throw new IllegalStateException("the records of " + file.name + " are not in the order of the keys of MERGE");
            }
        }
    }

    void sort() {
        // Also finds keys which are no numbers if there is only one record.
        records.forEach(r -> order.compare(r, r));
        records.sort(order);
        isSorted = true;
        rest = records.iterator();
    }

    /** The next record, or null if there are no more. */
    String next() {
        if (rest == null) {
            throw new IllegalStateException("RETURN for " + name + " is not in the OUTPUT PROCEDURE of its SORT, or after the end");
        }
        if (rest.hasNext()) {
            return Cobol.strip(rest.next());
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
        if (!isOpened(file, file::openOutput)) {
            return;
        }
        long number = 0;
        for (String record : records) {
            number++;
            if (isGnuCobol) {
                file.withLength(Math.max(0, Math.min(length, file.size))).write(number, Cobol.pad(record, file.size));
            } else {
                file.write(number, record);
            }
            file.check("writing");
        }
        file.close();
        file.check("closing");
    }

    void end() {
        order = null;
        isSorted = false;
        rest = null;
        records.clear();
    }
}
