import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.MathContext;
import java.math.RoundingMode;
import java.util.Arrays;

/**
 * A COMP-1 or COMP-2 item of IBM, which is a hexadecimal floating-point number, and the arithmetic with them.
 *
 * <p>COMP-2 has 14 hexadecimal digits, and COMP-1 the first 6 of them. What is computed always has 14, and is the
 * nearest number to the exact result. What is too small is zero, and what is too large is a {@link SizeError}.
 */
final class HexFloat implements Comparable<HexFloat> {

    static final HexFloat ZERO = new HexFloat(0);

    private static final int LONG = 14;
    private static final int SHORT = 6;
    private static final long FRACTION = (1L << 56) - 1;

    /** The sign, 7 bits for the exponent of 16, which is 64 for zero, and the digits after the point. */
    private final long bits;

    private HexFloat(long bits) {
        this.bits = bits;
    }

    /** What is a size error in COBOL. Without ON SIZE ERROR it ends the program. */
    static final class SizeError extends ArithmeticException {
        private static final long serialVersionUID = 1L;

        SizeError(String text) {
            super(text);
            Cobol.Left.here();
        }
    }

    // -- from and to other numbers ------------------------------------------

    static HexFloat of(long value) {
        return nearest(BigInteger.valueOf(value), 0, LONG);
    }

    static HexFloat of(BigDecimal value) {
        return nearest(value, LONG);
    }

    static HexFloat of(String value) {
        return of(new BigDecimal(value));
    }

    /** The nearest number for COMP-1. */
    static HexFloat shortOf(long value) {
        return nearest(BigInteger.valueOf(value), 0, SHORT);
    }

    static HexFloat shortOf(BigDecimal value) {
        return nearest(value, SHORT);
    }

    static HexFloat shortOf(String value) {
        return shortOf(new BigDecimal(value));
    }

    /** The same number for COMP-1, rounded. */
    HexFloat toShort() {
        return nearest(signed(), power(), SHORT);
    }

    /** The same number. Its first digit is not zero, which it can be if the bytes came from somewhere else. */
    HexFloat toLong() {
        return bits == 0 || (bits & FRACTION) >> 52 != 0 ? this : nearest(signed(), power(), LONG);
    }

    /** With 18 digits, as a number in fixed point gets it. */
    BigDecimal decimal() {
        return toLong().decimal(18);
    }

    /** Rounded to so many digits. MOVE takes 9 of them from COMP-1, and 18 from COMP-2. */
    BigDecimal decimal(int digits) {
        BigDecimal value = exact().round(new MathContext(digits, RoundingMode.HALF_UP)).stripTrailingZeros();
        return value.scale() < 0 ? value.setScale(0) : value;
    }

    /** As DISPLAY shows it with so many digits, such as {@code -.12500000E-01}. */
    String show(int digits) {
        BigDecimal value = decimal(digits).stripTrailingZeros();
        String all = value.unscaledValue().abs().toString();
        int exponent = value.signum() == 0 ? 0 : all.length() - value.scale();
        String power = (Math.abs(exponent) < 10 ? "0" : "") + Math.abs(exponent);
        return (value.signum() < 0 ? "-." : " .") + all + "0".repeat(digits - all.length())
            + (exponent < 0 ? "E-" : "E ") + power;
    }

    /** The bytes of COMP-1, as one character each. */
    String comp1() {
        return bytes(4);
    }

    String comp2() {
        return bytes(8);
    }

    static HexFloat fromComp1(String text) {
        return new HexFloat(number(text, 4) << 32);
    }

    static HexFloat fromComp2(String text) {
        return new HexFloat(number(text, 8));
    }

    private String bytes(int size) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < size; i++) {
            out.append((char) (bits >>> 56 - 8 * i & 255));
        }
        return out.toString();
    }

    private static long number(String text, int size) {
        String all = Cobol.pad(text, size);
        long number = 0;
        for (int i = 0; i < size; i++) {
            number = number << 8 | all.charAt(i) & 255;
        }
        return number;
    }

    /** The digits as an integer, with the sign. */
    private BigInteger signed() {
        return BigInteger.valueOf(bits < 0 ? -(bits & FRACTION) : bits & FRACTION);
    }

    /** The power of 16 for that. */
    private int power() {
        return (int) (bits >>> 56 & 127) - 64 - LONG;
    }

    private BigDecimal exact() {
        int power = 4 * power();
        if (power >= 0) {
            return new BigDecimal(signed().shiftLeft(power));
        }
        // With as many fives it is divided by a power of ten.
        return new BigDecimal(signed().multiply(BigInteger.valueOf(5).pow(-power)), -power);
    }

    /** {@code number * 16^power}, rounded to so many digits. */
    private static HexFloat nearest(BigInteger number, int power, int digits) {
        BigInteger size = number.abs();
        int drop = (size.bitLength() + 3) / 4 - digits;
        if (drop > 0) {
            size = size.add(BigInteger.valueOf(8).shiftLeft(4 * (drop - 1))).shiftRight(4 * drop);
        } else {
            size = size.shiftLeft(-4 * drop);
        }
        return rounded(number.signum(), size.longValue(), power + drop + digits, digits);
    }

    private static HexFloat nearest(BigDecimal value, int digits) {
        BigInteger above = value.unscaledValue().abs();
        BigInteger below = BigInteger.ONE;
        if (value.signum() == 0) {
            return ZERO;
        }
        if (value.scale() < 0) {
            above = above.multiply(BigInteger.TEN.pow(-value.scale()));
        } else {
            below = BigInteger.TEN.pow(value.scale());
        }
        // It is less than 2 to this, and a quarter of that at least.
        int size = above.bitLength() - below.bitLength() + 1;
        int exponent = Math.floorDiv(size - 2, 4) + 1;
        if (shifted(above, -exponent).compareTo(shifted(below, exponent)) >= 0) {
            exponent++;
        }
        BigInteger a = shifted(above, digits - exponent);
        BigInteger b = shifted(below, exponent - digits);
        long fraction = a.shiftLeft(1).add(b).divide(b.shiftLeft(1)).longValue();
        return rounded(value.signum(), fraction, exponent, digits);
    }

    /** Times 16 to this, if it is not negative. */
    private static BigInteger shifted(BigInteger number, int digits) {
        return digits > 0 ? number.shiftLeft(4 * digits) : number;
    }

    /** From a fraction with so many digits, or one more after rounding. */
    private static HexFloat rounded(int sign, long fraction, int exponent, int digits) {
        boolean isLonger = fraction >> 4 * digits != 0;
        long all = (isLonger ? fraction >> 4 : fraction) << 4 * (LONG - digits);
        int power = isLonger ? exponent + 1 : exponent;
        if (all == 0 || power < -64) {
            return ZERO;
        }
        if (power > 63) {
            throw new SizeError("a number is too large for COMP-1 or COMP-2");
        }
        return new HexFloat((sign < 0 ? Long.MIN_VALUE : 0) | (long) (power + 64) << 56 | all);
    }

    // -- arithmetic ---------------------------------------------------------

    HexFloat plus(HexFloat other) {
        HexFloat a = toLong();
        HexFloat b = other.toLong();
        int power = Math.min(a.power(), b.power());
        return nearest(shifted(a.signed(), a.power() - power).add(shifted(b.signed(), b.power() - power)), power, LONG);
    }

    HexFloat minus(HexFloat other) {
        return plus(other.negate());
    }

    HexFloat times(HexFloat other) {
        HexFloat a = toLong();
        HexFloat b = other.toLong();
        return nearest(a.signed().multiply(b.signed()), a.power() + b.power(), LONG);
    }

    HexFloat dividedBy(HexFloat other) {
        HexFloat a = toLong();
        HexFloat b = other.toLong();
        if (b.bits == 0) {
            throw new SizeError("division by zero");
        }
        if (a.bits == 0) {
            return ZERO;
        }
        long above = a.bits & FRACTION;
        long below = b.bits & FRACTION;
        int exponent = above >= below ? 1 : 0;
        BigInteger shifted = BigInteger.valueOf(above).shiftLeft(4 * (LONG - exponent) + 1);
        long fraction = shifted.add(BigInteger.valueOf(below)).divide(BigInteger.valueOf(2 * below)).longValue();
        return rounded((a.bits ^ b.bits) < 0 ? -1 : 1, fraction, exponent + a.power() - b.power(), LONG);
    }

    HexFloat negate() {
        HexFloat a = toLong();
        return a.bits == 0 ? ZERO : new HexFloat(a.bits ^ Long.MIN_VALUE);
    }

    HexFloat abs() {
        return signum() < 0 ? negate() : toLong();
    }

    int signum() {
        return Long.signum(toLong().bits == 0 ? 0 : bits | 1);
    }

    @Override
    public int compareTo(HexFloat other) {
        return Long.compare(toLong().order(), other.toLong().order());
    }

    private long order() {
        return bits < 0 ? -(bits & Long.MAX_VALUE) : bits;
    }

    /**
     * A power. Where there is none, IBM takes 1 for zero to the power of zero, and the positive base for a negative one
     * if the exponent has decimals.
     */
    HexFloat power(HexFloat exponent) {
        if (signum() == 0 && exponent.signum() == 0) {
            return of(1);
        }
        return signum() < 0 && !exponent.isInteger() ? negate().checkedPower(exponent) : checkedPower(exponent);
    }

    /** The same with ON SIZE ERROR, which these are then. */
    HexFloat checkedPower(HexFloat exponent) {
        if (signum() == 0) {
            if (exponent.signum() <= 0) {
                throw new SizeError("zero to the power of a number which is not positive");
            }
            return ZERO;
        }
        BigDecimal n = exponent.toLong().exact();
        if (signum() < 0 && !exponent.isInteger()) {
            throw new SizeError("a negative number to the power of one with decimals");
        }
        BigInteger product = Functions.natural(abs().exact()).multiply(n.unscaledValue());
        HexFloat size = ofPower(Functions.powerOfE(product.divide(BigInteger.TEN.pow(n.scale()))));
        return signum() < 0 && n.toBigInteger().testBit(0) ? size.negate() : size;
    }

    /** Nothing stands for one which is much too large. */
    private static HexFloat ofPower(BigDecimal value) {
        if (value == null) {
            throw new SizeError("a number is too large for COMP-1 or COMP-2");
        }
        return of(value);
    }

    private boolean isInteger() {
        return compareTo(integerPart()) == 0;
    }

    // -- functions ----------------------------------------------------------

    /** The largest integer which is not larger. */
    HexFloat integer() {
        return of(toLong().exact().setScale(0, RoundingMode.FLOOR));
    }

    /** A start or length of reference modification: the nearest integer. {@code text} is that of the error for one which ends in .5. */
    HexFloat position(String text) {
        return of(Cobol.position(toLong().exact(), true, text));
    }

    HexFloat integerPart() {
        return of(toLong().exact().setScale(0, RoundingMode.DOWN));
    }

    HexFloat fractionPart() {
        return minus(integerPart());
    }

    /** What is left of a division with an integer quotient. */
    HexFloat remainder(HexFloat other) {
        HexFloat a = toLong();
        HexFloat b = other.toLong();
        if (b.bits == 0) {
            throw new SizeError("division by zero");
        }
        int power = Math.min(a.power(), b.power());
        BigInteger above = shifted(a.signed(), a.power() - power);
        return nearest(above.remainder(shifted(b.signed(), b.power() - power)), power, LONG);
    }

    static HexFloat max(HexFloat... all) {
        return all[placeOfMaximum(all) - 1].toLong();
    }

    static HexFloat min(HexFloat... all) {
        return all[placeOfMinimum(all) - 1].toLong();
    }

    /** The first one of those which are the same. */
    static int placeOfMaximum(HexFloat... all) {
        int best = 0;
        for (int i = 1; i < all.length; i++) {
            best = all[i].compareTo(all[best]) > 0 ? i : best;
        }
        return best + 1;
    }

    static int placeOfMinimum(HexFloat... all) {
        int best = 0;
        for (int i = 1; i < all.length; i++) {
            best = all[i].compareTo(all[best]) < 0 ? i : best;
        }
        return best + 1;
    }

    static HexFloat range(HexFloat... all) {
        return max(all).minus(min(all));
    }

    static HexFloat sum(HexFloat... all) {
        HexFloat sum = ZERO;
        for (HexFloat x : all) {
            sum = sum.plus(x);
        }
        return sum;
    }

    static HexFloat mean(HexFloat... all) {
        return sum(all).dividedBy(of(all.length));
    }

    /** The one in the middle, or the mean of the two there. */
    static HexFloat median(HexFloat... all) {
        HexFloat[] sorted = all.clone();
        Arrays.sort(sorted);
        int half = sorted.length / 2;
        return sorted.length % 2 == 1 ? sorted[half].toLong() : mean(sorted[half - 1], sorted[half]);
    }

    static HexFloat midrange(HexFloat... all) {
        return mean(min(all), max(all));
    }

    static HexFloat variance(HexFloat... all) {
        HexFloat mean = mean(all);
        HexFloat[] squares = new HexFloat[all.length];
        for (int i = 0; i < all.length; i++) {
            HexFloat distance = all[i].minus(mean);
            squares[i] = distance.times(distance);
        }
        return mean(squares);
    }

    static HexFloat standardDeviation(HexFloat... all) {
        return variance(all).sqrt();
    }

    /** What to pay after each period for a loan of 1. */
    static HexFloat annuity(HexFloat rate, HexFloat periods) {
        HexFloat one = of(1);
        if (rate.signum() < 0) {
            throw rate.invalid();
        }
        if (!periods.isInteger() || periods.compareTo(one) < 0 || periods.compareTo(of(10_000)) > 0) {
            throw periods.invalid();
        }
        if (rate.signum() == 0) {
            return one.dividedBy(periods);
        }
        HexFloat step = one.plus(rate);
        HexFloat factor = one;
        for (int i = periods.decimal().intValue(); i > 0; i--) {
            factor = factor.times(step);
        }
        return rate.dividedBy(one.minus(one.dividedBy(factor)));
    }

    /** The value now of amounts which are paid after one period each. */
    static HexFloat presentValue(HexFloat rate, HexFloat... amounts) {
        HexFloat step = of(1).plus(rate);
        if (step.signum() <= 0) {
            throw rate.invalid();
        }
        HexFloat sum = ZERO;
        HexFloat factor = of(1);
        for (HexFloat amount : amounts) {
            factor = factor.times(step);
            sum = sum.plus(amount.dividedBy(factor));
        }
        return sum;
    }

    /** NUMVAL-F. What COMP-2 has no room for is not a number then. */
    static HexFloat numvalF(String text, boolean signsAfter, boolean signedExponent) {
        return ofNumval(text, Functions.numvalF(text, 18, signsAfter, signedExponent));
    }

    /** With DECIMAL-POINT IS COMMA. */
    static HexFloat numvalFComma(String text, boolean signsAfter, boolean signedExponent) {
        return ofNumval(text, Functions.numvalFComma(text, 18, signsAfter, signedExponent));
    }

    static HexFloat numvalFCommaOnly(String text, boolean signsAfter, boolean signedExponent) {
        return ofNumval(text, Functions.numvalFCommaOnly(text, 18, signsAfter, signedExponent));
    }

    private static HexFloat ofNumval(String text, BigDecimal value) {
        int size = value.precision() - value.scale();
        if (value.signum() != 0 && (size < -77 || size > 75)) {
            throw new NumberFormatException("'" + text + "' is too large or too small");
        }
        return of(value);
    }

    static HexFloat pi() {
        return of(Functions.finished(Functions.PI));
    }

    HexFloat sqrt() {
        return of(Functions.root(valid(signum() >= 0)));
    }

    HexFloat exp() {
        return ofPower(Functions.powerOfE(Functions.fixed(valid(true))));
    }

    HexFloat exp10() {
        return ofPower(Functions.powerOfTen(Functions.fixed(valid(true))));
    }

    HexFloat log() {
        return of(Functions.finished(Functions.natural(valid(signum() > 0))));
    }

    HexFloat log10() {
        return of(Functions.finished(Functions.decimalLogarithm(valid(signum() > 0))));
    }

    HexFloat sin() {
        return of(Functions.finished(Functions.sine(Functions.angle(valid(true)))));
    }

    HexFloat cos() {
        return of(Functions.finished(Functions.cosine(Functions.angle(valid(true)))));
    }

    HexFloat tan() {
        return of(Functions.finished(Functions.tangent(Functions.angle(valid(true)))));
    }

    HexFloat asin() {
        return of(Functions.finished(Functions.arcSine(Functions.fixed(valid(abs().compareTo(of(1)) <= 0)))));
    }

    HexFloat acos() {
        return of(Functions.finished(Functions.arcCosine(Functions.fixed(valid(abs().compareTo(of(1)) <= 0)))));
    }

    HexFloat atan() {
        return of(Functions.finished(Functions.arcTangent(Functions.fixed(valid(true)))));
    }

    private BigDecimal valid(boolean isValid) {
        if (!isValid) {
            throw invalid();
        }
        return toLong().exact();
    }

    private IllegalArgumentException invalid() {
        return new IllegalArgumentException(decimal().toPlainString() + " is not a valid argument of the function");
    }

    /** In fixed point. Where COBOL has no more than so many digits before the point, others are a size error. */
    static BigDecimal limited(BigDecimal value, int digits) {
        if (value.abs().compareTo(BigDecimal.TEN.pow(digits)) >= 0) {
            throw new SizeError("a number has more than " + digits + " digits before the point");
        }
        return value;
    }

    private static boolean toldCut;

    /**
     * What an intermediate result carries which has room for {@code most} digits, as many as there can be, and {@code digits}
     * of them before the point: without its first digits if it has more, which is told once, as `decimal::carried` of
     * cobaltite-runtime.
     */
    static BigDecimal carried(BigDecimal value, int digits, int most) {
        BigDecimal unit = BigDecimal.TEN.pow(digits);
        if (value.abs().compareTo(unit) < 0) {
            return value;
        }
        if (!toldCut) {
            toldCut = true;
            System.err.println("warning: an intermediate result has more than " + most
                + " digits: its first digits are cut off (\"Intermediate results and arithmetic precision\" in the Enterprise COBOL Programming Guide)");
        }
        return value.remainder(unit);
    }

    /** The sum of the numbers for the subscript ALL, where each step has no more than so many digits before the point. */
    static BigDecimal limitedSum(int digits, BigDecimal... all) {
        BigDecimal sum = all[0];
        for (int i = 1; i < all.length; i++) {
            sum = limited(sum.add(all[i]), digits);
        }
        return sum;
    }

    /** The same by the rules of IBM, where a step with more digits loses the first ones. */
    static BigDecimal carriedSum(int digits, int most, BigDecimal... all) {
        BigDecimal sum = all[0];
        for (int i = 1; i < all.length; i++) {
            sum = carried(sum.add(all[i]), digits, most);
        }
        return sum;
    }
}
