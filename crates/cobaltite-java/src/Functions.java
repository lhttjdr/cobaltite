import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.MathContext;
import java.math.RoundingMode;
import java.util.Arrays;

/**
 * The functions of COBOL which have no exact result, such as SQRT and SIN, and RANDOM and NUMVAL-F.
 *
 * <p>They have the digits of GnuCOBOL: up to 96 of them. A quotient in them has 38 decimals, see
 * {@link Cobol#quotient}.
 */
final class Functions {

    /** Numbers of the type BigInteger stand for so many 1 / 2^680, which is more than 200 decimals. */
    private static final int BITS = 680;
    private static final BigInteger ONE = BigInteger.ONE.shiftLeft(BITS);
    private static final BigInteger LN10 = logarithm(ONE.multiply(BigInteger.TEN));
    static final BigInteger PI = arcTangent(ONE).shiftLeft(2);
    /** The decimals of a result before it is rounded. */
    private static final int DECIMALS = 200;
    /** Results with more digits than this before the point are refused. */
    private static final int MOST = 1000;

    /** What RANDOM goes on from. */
    private static long random;

    /**
     * Whether a power was zero to the power of zero, which is one but a size error for ON SIZE ERROR, as for
     * GnuCOBOL. COMPUTE with ON SIZE ERROR sets it to false before.
     */
    static boolean zeroPower;

    private Functions() {
    }

    /** In COBOL the statement stores nothing then, or ON SIZE ERROR is for it. */
    static class DivisionByZero extends ArithmeticException {
        private static final long serialVersionUID = 1L;

        DivisionByZero() {
            super("division by zero");
            Cobol.Left.here();
        }

        DivisionByZero(String text) {
            super(text);
            Cobol.Left.here();
        }
    }

    /** A negative number to a power with decimals, which COBOL treats as division by zero. */
    static final class NoPower extends DivisionByZero {
        private static final long serialVersionUID = 1L;

        NoPower(BigDecimal base, BigDecimal exponent) {
            super(base + " has no power " + exponent);
        }
    }

    /** Powers which would take much time and memory. */
    private static final long MOST_BITS = 4_000_000;

    /** A power by the rules of GnuCOBOL, the same as in the interpreter. Zero to the power of zero is one. */
    static BigDecimal power(BigDecimal base, BigDecimal exponent) {
        if (base.signum() == 0) {
            if (exponent.signum() == 0) {
                zeroPower = true;
                return BigDecimal.ONE;
            }
            return BigDecimal.ZERO;
        }
        BigDecimal b = withoutZeros(base);
        BigDecimal e = withoutZeros(exponent);
        if (e.scale() > 0) {
            if (b.signum() < 0) {
                throw new NoPower(base, exponent);
            }
            BigInteger product = natural(b).multiply(e.unscaledValue());
            BigInteger ten = BigInteger.TEN.pow(e.scale());
            BigDecimal power = powerOfE(product.divide(ten));
            if (power == null) {
                throw new ArithmeticException("the power " + exponent + " of " + base + " is too large");
            }
            return power;
        }
        BigInteger times = e.unscaledValue().abs();
        BigDecimal power;
        if (b.scale() == 0 && b.unscaledValue().abs().equals(BigInteger.ONE)) {
            power = times.testBit(0) ? b : b.abs();
        } else {
            long most = MOST_BITS / (b.unscaledValue().abs().bitLength() + b.scale());
            if (times.bitLength() > 32 || times.longValue() > most) {
                throw new ArithmeticException("the power " + exponent + " of " + base + " is too large");
            }
            power = b.pow(times.intValue());
        }
        return e.signum() < 0 ? Cobol.quotient(BigDecimal.ONE, power) : power;
    }

    /**
     * A power with 40 digits, as Micro Focus has it with ARITHMETIC"MF": the exponent is an integer, and the power of
     * its size is cut to 40 digits before 1 is divided by it for one below zero. Zero has no power of zero or less.
     */
    static BigDecimal fortyPower(BigDecimal base, BigDecimal exponent) {
        if (base.signum() == 0) {
            if (exponent.signum() > 0) {
                return BigDecimal.ZERO;
            }
            throw new NoPower(base, exponent);
        }
        BigDecimal power = Cobol.forty(withoutZeros(power(withoutZeros(base), exponent.abs())));
        return exponent.signum() < 0 ? Cobol.fortyQuotient(BigDecimal.ONE, power) : power;
    }

    /** Without zeros at the end of its decimals, and with none for a scale below zero. */
    private static BigDecimal withoutZeros(BigDecimal x) {
        if (x.scale() < 0) {
            return x.setScale(0);
        }
        BigDecimal stripped = x.stripTrailingZeros();
        return stripped.scale() < 0 ? stripped.setScale(0) : stripped;
    }

    /** The same number. */
    static BigDecimal divisor(BigDecimal value) {
        if (value.signum() == 0) {
            throw new DivisionByZero();
        }
        return value;
    }

    // -- functions of one number --------------------------------------------

    static BigDecimal sqrt(BigDecimal x) {
        return root(valid(x, x.signum() >= 0));
    }

    static BigDecimal exp(BigDecimal x) {
        return known(powerOfE(fixed(x)), x);
    }

    static BigDecimal exp10(BigDecimal x) {
        return known(powerOfTen(fixed(x)), x);
    }

    static BigDecimal log(BigDecimal x) {
        return finished(natural(valid(x, x.signum() > 0)));
    }

    static BigDecimal log10(BigDecimal x) {
        return finished(decimalLogarithm(valid(x, x.signum() > 0)));
    }

    static BigDecimal sin(BigDecimal x) {
        return finished(sine(angle(x)));
    }

    static BigDecimal cos(BigDecimal x) {
        return finished(cosine(angle(x)));
    }

    static BigDecimal tan(BigDecimal x) {
        return finished(tangent(angle(x)));
    }

    static BigDecimal asin(BigDecimal x) {
        return finished(arcSine(upToOne(x)));
    }

    static BigDecimal acos(BigDecimal x) {
        return finished(arcCosine(upToOne(x)));
    }

    static BigDecimal atan(BigDecimal x) {
        return finished(arcTangent(fixed(x)));
    }

    static BigDecimal pi() {
        return finished(PI);
    }

    private static BigInteger upToOne(BigDecimal x) {
        BigInteger value = fixed(x);
        valid(x, value.abs().compareTo(ONE) <= 0);
        return value;
    }

    private static BigDecimal valid(BigDecimal x, boolean isValid) {
        if (!isValid) {
            throw invalid(x);
        }
        return x;
    }

    private static BigDecimal known(BigDecimal result, BigDecimal x) {
        valid(x, result != null);
        return result;
    }

    private static IllegalArgumentException invalid(BigDecimal x) {
        return new IllegalArgumentException(x + " is not a valid argument of the function");
    }

    // -- functions of several numbers ---------------------------------------

    /** The same as with {@code %}, with the decimals that COBOL has. */
    static BigDecimal remainder(BigDecimal a, BigDecimal b) {
        return a.remainder(b).setScale(Math.max(a.scale(), b.scale()));
    }

    /** For the subscript ALL: these are given as an array. */
    static BigDecimal sum(BigDecimal... all) {
        BigDecimal sum = BigDecimal.ZERO;
        for (BigDecimal x : all) {
            sum = sum.add(x);
        }
        return sum;
    }

    /** The first of the greatest. */
    static BigDecimal maximum(BigDecimal... all) {
        BigDecimal best = all[0];
        for (BigDecimal x : all) {
            best = x.compareTo(best) > 0 ? x : best;
        }
        return best;
    }

    /** The first of the least. */
    static BigDecimal minimum(BigDecimal... all) {
        BigDecimal best = all[0];
        for (BigDecimal x : all) {
            best = x.compareTo(best) < 0 ? x : best;
        }
        return best;
    }

    static BigDecimal range(BigDecimal... all) {
        return maximum(all).subtract(minimum(all));
    }

    /** How many occurrences a table has for the subscript ALL. */
    static int occurrences(long count, int least, int max, String[] point, String name) {
        return occurrences(BigDecimal.valueOf(count), least, max, point, name);
    }

    static int occurrences(BigDecimal count, int least, int max, String[] point, String name) {
        return Cobol.within(count.toBigInteger(), 1, least, max, point,
                name + " has " + count.toBigInteger() + " occurrences for ALL, and has to have " + least + " to " + max);
    }

    static BigDecimal mean(BigDecimal... all) {
        BigDecimal sum = BigDecimal.ZERO;
        for (BigDecimal x : all) {
            sum = sum.add(x);
        }
        return Cobol.quotient(sum, BigDecimal.valueOf(all.length));
    }

    /** The one in the middle, or the mean of the two there. */
    static BigDecimal median(BigDecimal... all) {
        BigDecimal[] sorted = sorted(all);
        int half = sorted.length / 2;
        return sorted.length % 2 == 1 ? sorted[half] : mean(sorted[half - 1], sorted[half]);
    }

    /** The mean of the least and the greatest. */
    static BigDecimal midrange(BigDecimal... all) {
        BigDecimal[] sorted = sorted(all);
        return mean(sorted[0], sorted[sorted.length - 1]);
    }

    private static BigDecimal[] sorted(BigDecimal[] all) {
        BigDecimal[] sorted = all.clone();
        Arrays.sort(sorted);
        return sorted;
    }

    static BigDecimal variance(BigDecimal... all) {
        BigDecimal mean = mean(all);
        BigDecimal[] squares = new BigDecimal[all.length];
        for (int i = 0; i < all.length; i++) {
            BigDecimal distance = all[i].subtract(mean);
            squares[i] = distance.multiply(distance);
        }
        return mean(squares);
    }

    static BigDecimal standardDeviation(BigDecimal... all) {
        return root(variance(all));
    }

    /** What to pay after each period for a loan of 1. */
    static BigDecimal annuity(BigDecimal rate, BigDecimal periods) {
        valid(rate, rate.signum() >= 0);
        boolean isInRange = periods.signum() > 0 && periods.compareTo(BigDecimal.valueOf(10_000)) <= 0;
        int n = valid(periods, isInRange).intValueExact();
        if (rate.signum() == 0) {
            return Cobol.quotient(BigDecimal.ONE, BigDecimal.valueOf(n));
        }
        BigDecimal factor = BigDecimal.ONE.add(rate).pow(n);
        return Cobol.quotient(rate, BigDecimal.ONE.subtract(Cobol.quotient(BigDecimal.ONE, factor)));
    }

    /** The value now of amounts which are paid after one period each. */
    static BigDecimal presentValue(BigDecimal rate, BigDecimal... amounts) {
        BigDecimal step = BigDecimal.ONE.add(rate);
        valid(rate, step.signum() > 0);
        BigDecimal sum = BigDecimal.ZERO;
        BigDecimal factor = BigDecimal.ONE;
        for (BigDecimal amount : amounts) {
            factor = factor.multiply(step);
            sum = sum.add(Cobol.quotient(amount, factor));
        }
        return sum;
    }

    /** The same for the subscript ALL, where the first one is the rate. */
    static BigDecimal presentValueOfAll(BigDecimal[] all) {
        return presentValue(all[0], Arrays.copyOfRange(all, 1, all.length));
    }

    // -- the same in the register of 40 digits, for the 39-digit result of Micro Focus ---------------

    static BigDecimal mfMean(BigDecimal... all) {
        BigDecimal sum = BigDecimal.ZERO;
        for (BigDecimal x : all) {
            sum = Cobol.forty(sum.add(x));
        }
        return Cobol.fortyQuotient(sum, BigDecimal.valueOf(all.length));
    }

    /** The one in the middle, or the mean of the two there, in the register of 40 digits. */
    static BigDecimal mfMedian(BigDecimal... all) {
        BigDecimal[] sorted = sorted(all);
        int half = sorted.length / 2;
        return sorted.length % 2 == 1 ? sorted[half] : mfMean(sorted[half - 1], sorted[half]);
    }

    /** The mean of the least and the greatest, in the register of 40 digits. */
    static BigDecimal mfMidrange(BigDecimal... all) {
        BigDecimal[] sorted = sorted(all);
        return mfMean(sorted[0], sorted[sorted.length - 1]);
    }

    static BigDecimal mfVariance(BigDecimal... all) {
        BigDecimal mean = mfMean(all);
        BigDecimal[] squares = new BigDecimal[all.length];
        for (int i = 0; i < all.length; i++) {
            BigDecimal distance = Cobol.forty(all[i].subtract(mean));
            squares[i] = Cobol.forty(distance.multiply(distance));
        }
        return mfMean(squares);
    }

    static BigDecimal mfStandardDeviation(BigDecimal... all) {
        return Cobol.forty(root(mfVariance(all)));
    }

    /** What to pay after each period for a loan of 1, in the register of 40 digits. */
    static BigDecimal mfAnnuity(BigDecimal rate, BigDecimal periods) {
        valid(rate, rate.signum() >= 0);
        boolean isInRange = periods.signum() > 0 && periods.compareTo(BigDecimal.valueOf(10_000)) <= 0;
        int n = valid(periods, isInRange).intValueExact();
        if (rate.signum() == 0) {
            return Cobol.fortyQuotient(BigDecimal.ONE, BigDecimal.valueOf(n));
        }
        BigDecimal step = Cobol.forty(BigDecimal.ONE.add(rate));
        BigDecimal factor = BigDecimal.ONE;
        for (int i = 0; i < n; i++) {
            factor = Cobol.forty(factor.multiply(step));
        }
        BigDecimal rest = Cobol.forty(BigDecimal.ONE.add(Cobol.fortyQuotient(BigDecimal.ONE, factor).negate()));
        return Cobol.fortyQuotient(rate, rest);
    }

    /** The value now of amounts which are paid after one period each, in the register of 40 digits. */
    static BigDecimal mfPresentValue(BigDecimal rate, BigDecimal... amounts) {
        BigDecimal step = Cobol.forty(BigDecimal.ONE.add(rate));
        valid(rate, step.signum() > 0);
        BigDecimal sum = BigDecimal.ZERO;
        BigDecimal factor = BigDecimal.ONE;
        for (BigDecimal amount : amounts) {
            factor = Cobol.forty(factor.multiply(step));
            sum = Cobol.forty(sum.add(Cobol.fortyQuotient(amount, factor)));
        }
        return sum;
    }

    /** The same for the subscript ALL, where the first one is the rate. */
    static BigDecimal mfPresentValueOfAll(BigDecimal[] all) {
        return mfPresentValue(all[0], Arrays.copyOfRange(all, 1, all.length));
    }

    /**
     * What DISPLAY shows of MEDIAN, as GnuCOBOL does: the argument which it is, the first of those which are the
     * same, if there is not an even number of them. Otherwise the number.
     */
    static String shownMedian(BigDecimal[] all, String[] shown, boolean readable) {
        BigDecimal median = median(all);
        for (int i = 0; i < all.length && all.length % 2 == 1; i++) {
            if (all[i].compareTo(median) == 0) {
                return shown[i];
            }
        }
        return Cobol.shownComputed(median, readable);
    }

    // -- RANDOM and NUMVAL-F ------------------------------------------------

    /**
     * What DISPLAY shows of a function such as MAX whose arguments have RANDOM in them: the one which {@code index} tells,
     * which is found first. Then the arguments are computed again from the same random numbers, as the interpreter does.
     */
    static String pickedAgain(java.util.function.IntSupplier index, java.util.function.Supplier<String[]> texts) {
        long from = random;
        int at = index.getAsInt();
        random = from;
        return texts.get()[at];
    }

    /** The next number between 0 and 1. A program always gets the same ones, if it does not give a seed. */
    static BigDecimal random() {
        // SplitMix64, which is in the public domain.
        random += 0x9E3779B97F4A7C15L;
        long x = random;
        x = (x ^ x >>> 30) * 0xBF58476D1CE4E5B9L;
        x = (x ^ x >>> 27) * 0x94D049BB133111EBL;
        x ^= x >>> 31;
        return BigDecimal.valueOf(1 + Long.remainderUnsigned(x, 999_999_999_999_999L), 15);
    }

    /** The first number for this seed. */
    static BigDecimal random(BigDecimal seed) {
        BigInteger start = seed.toBigInteger();
        boolean isInRange = start.signum() >= 0 && start.bitLength() <= 64;
        valid(seed, isInRange && seed.compareTo(new BigDecimal(start)) == 0);
        random = start.longValue();
        return random();
    }

    /**
     * As {@link Cobol#numval}, but an exponent can come after it. Without one the sign can come
     * after the number, also as CR or DB, if {@code signsAfter}; {@code signedExponent}: an exponent has to have
     * a sign (the rule run.numval-f-sign).
     */
    static BigDecimal numvalF(String text, int digits, boolean signsAfter, boolean signedExponent) {
        String[] parts = Cobol.upperCase(text).split("E", 2);
        if (parts.length == 1 && (signsAfter || parts[0].matches(".*[0-9.] *"))) {
            return Cobol.numval(text, digits);
        } else if (parts.length == 1) {
            throw new NumberFormatException("'" + text + "' is not a number");
        }
        // The sign of the number has to come first.
        if (!parts[0].matches(".*[0-9.] *") || !parts[1].matches((signedExponent ? " *[+-] *" : " *[+-]? *") + "[0-9]{1,4} *")) {
            throw new NumberFormatException("'" + text + "' is not a number");
        }
        // GUID-5166B535: 16 digits before an exponent, which has a sign there.
        BigDecimal number;
        try {
            number = Cobol.numval(parts[0], signedExponent ? Math.min(digits, 16) : digits);
        } catch (NumberFormatException e) {
            // The message has all of the text.
            throw new NumberFormatException("'" + text + "' is not a number");
        }
        return number.scaleByPowerOfTen(Integer.parseInt(parts[1].replace(" ", "")));
    }

    /** With DECIMAL-POINT IS COMMA. */
    static BigDecimal numvalFComma(String text, int digits, boolean signsAfter, boolean signedExponent) {
        return Cobol.withComma(text, t -> numvalF(t, digits, signsAfter, signedExponent));
    }

    /** The same as GnuCOBOL. */
    static BigDecimal numvalFCommaOnly(String text, int digits, boolean signsAfter, boolean signedExponent) {
        return Cobol.withCommaOnly(text, t -> numvalF(t, digits, signsAfter, signedExponent));
    }

    // -- how they are computed ----------------------------------------------

    /** The next term of a series, from the one before and its number. */
    private interface Term {
        BigInteger of(BigInteger term, int n);
    }

    static BigInteger fixed(BigDecimal x) {
        return x.scale() < 0
            ? x.toBigIntegerExact().shiftLeft(BITS)
            : x.unscaledValue().shiftLeft(BITS).divide(BigInteger.TEN.pow(x.scale()));
    }

    static BigDecimal finished(BigInteger x) {
        return finished(times(x, BigInteger.TEN.pow(DECIMALS)), DECIMALS);
    }

    /** Without the digits which are not right, and no more of them than GnuCOBOL has. Null if it is much too large. */
    private static BigDecimal finished(BigInteger value, int scale) {
        BigDecimal right = new BigDecimal(value, scale).setScale(scale - 10, RoundingMode.HALF_UP);
        right = right.round(new MathContext(96, RoundingMode.HALF_UP));
        if (right.signum() == 0) {
            return value.signum() == 0 ? BigDecimal.ZERO : right.setScale(Math.max(scale - 10, 0));
        }
        right = right.stripTrailingZeros();
        return right.scale() >= 0 ? right : right.scale() < -MOST ? null : right.setScale(0);
    }

    /** Towards zero, so that small terms of a series come to an end. */
    private static BigInteger times(BigInteger a, BigInteger b) {
        BigInteger size = a.multiply(b).abs().shiftRight(BITS);
        return a.signum() * b.signum() < 0 ? size.negate() : size;
    }

    private static BigInteger over(BigInteger a, BigInteger b) {
        return a.shiftLeft(BITS).divide(b);
    }

    private static BigInteger square(BigInteger x) {
        return times(x, x);
    }

    private static BigInteger squareRoot(BigInteger x) {
        return x.shiftLeft(BITS).sqrt();
    }

    private static BigInteger series(BigInteger first, Term next, Term part) {
        BigInteger term = first;
        BigInteger sum = part.of(first, 0);
        for (int n = 1; term.signum() != 0; n++) {
            term = next.of(term, n);
            sum = sum.add(part.of(term, n));
        }
        return sum;
    }

    private static BigInteger divided(BigInteger x, long n) {
        return x.divide(BigInteger.valueOf(n));
    }

    /** Of a number from 1 to 10. */
    private static BigInteger logarithm(BigInteger x) {
        // Closer to 1 the series is shorter.
        BigInteger near = squareRoot(squareRoot(x));
        BigInteger z = over(near.subtract(ONE), near.add(ONE));
        BigInteger square = square(z);
        return series(z, (t, n) -> times(t, square), (t, n) -> divided(t, 2 * n + 1)).shiftLeft(3);
    }

    /** The natural logarithm of a positive number: that of its digits, and the power of 10. */
    static BigInteger natural(BigDecimal x) {
        BigInteger digits = fixed(new BigDecimal(x.unscaledValue(), x.precision() - 1));
        int exponent = x.precision() - 1 - x.scale();
        return logarithm(digits).add(LN10.multiply(BigInteger.valueOf(exponent)));
    }

    /** The nearest integer. */
    private static BigInteger whole(BigInteger x) {
        return x.add(ONE.shiftRight(1).multiply(BigInteger.valueOf(x.signum()))).divide(ONE);
    }

    /** Null if it is much too large. */
    static BigDecimal powerOfE(BigInteger x) {
        BigInteger n = whole(over(x, LN10));
        return scaled(n, x.subtract(n.multiply(LN10)));
    }

    static BigDecimal powerOfTen(BigInteger x) {
        BigInteger n = whole(x);
        return scaled(n, times(x.subtract(n.multiply(ONE)), LN10));
    }

    /** 10^n times e to the power of what is left. */
    private static BigDecimal scaled(BigInteger n, BigInteger rest) {
        if (n.abs().compareTo(BigInteger.valueOf(MOST)) > 0) {
            return n.signum() < 0 ? BigDecimal.ZERO : null;
        }
        BigInteger power = series(ONE, (t, i) -> divided(times(t, rest), i), (t, i) -> t);
        return finished(times(power, BigInteger.TEN.pow(DECIMALS)), DECIMALS - n.intValue());
    }

    static BigDecimal root(BigDecimal x) {
        // As it has only half the decimals, small numbers need more.
        int scale = Math.max(x.scale(), 0);
        int even = scale + scale % 2;
        BigInteger all = x.setScale(even).unscaledValue().multiply(BigInteger.TEN.pow(2 * DECIMALS));
        return finished(all.sqrt(), DECIMALS + even / 2);
    }

    static BigInteger sine(BigInteger x) {
        BigInteger square = square(x);
        return series(x, (t, n) -> divided(times(t, square), -2L * n * (2 * n + 1)), (t, n) -> t);
    }

    static BigInteger cosine(BigInteger x) {
        BigInteger square = square(x);
        return series(ONE, (t, n) -> divided(times(t, square), -2L * n * (2 * n - 1)), (t, n) -> t);
    }

    static BigInteger arcTangent(BigInteger x) {
        if (x.abs().compareTo(ONE) > 0) {
            BigInteger quarter = PI.shiftRight(1);
            return (x.signum() < 0 ? quarter.negate() : quarter).subtract(arcTangent(over(ONE, x)));
        }
        // Each time about half the angle.
        BigInteger near = x;
        for (int i = 0; i < 3; i++) {
            near = over(near, ONE.add(squareRoot(ONE.add(square(near)))));
        }
        BigInteger square = square(near);
        return series(near, (t, n) -> times(t, square).negate(), (t, n) -> divided(t, 2 * n + 1)).shiftLeft(3);
    }

    static BigInteger arcSine(BigInteger x) {
        BigInteger rest = ONE.subtract(square(x));
        if (rest.signum() == 0) {
            return x.signum() < 0 ? PI.shiftRight(1).negate() : PI.shiftRight(1);
        }
        return arcTangent(over(x, squareRoot(rest)));
    }

    static BigInteger arcCosine(BigInteger x) {
        return PI.shiftRight(1).subtract(arcSine(x));
    }

    static BigInteger decimalLogarithm(BigDecimal x) {
        return over(natural(x), LN10);
    }

    static BigInteger tangent(BigInteger angle) {
        return over(sine(angle), cosine(angle));
    }

    /** For sine and cosine, which are the same after a full turn. */
    static BigInteger angle(BigDecimal x) {
        return fixed(x).remainder(PI.shiftLeft(1));
    }
}
