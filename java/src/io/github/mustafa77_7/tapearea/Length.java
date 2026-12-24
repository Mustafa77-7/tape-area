package io.github.mustafa77_7.tapearea;

import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** A length read from text such as {@code 12' 6 1/2"}. */
public final class Length {
    private static final Pattern TOKEN = Pattern.compile(
            "\\s*(?:"
                    + "(?<frac>[0-9]+/[0-9]+)(?![0-9./])"
                    + "|(?<dec>[0-9]+\\.[0-9]*|\\.[0-9]+)(?![0-9./])"
                    + "|(?<whole>[0-9]+)(?![0-9./])"
                    + "|(?<vulgar>[½¼¾⅛⅜⅝⅞⅓⅔])"
                    + "|(?<inch>[\"″”]|['′’]{2})"
                    + "|(?<foot>['′’])"
                    + "|(?<word>\\p{L}+)(?:\\.(?![0-9]))?"
                    + "|(?<dash>-)(?=\\s*[^\\s-])"
                    + ")");

    private enum Kind { WHOLE, DECIMAL, FRACTION, UNIT }

    /** Units, in inches. */
    enum Unit {
        YARD(36), FOOT(12), INCH(1), METER(1000 / 25.4), CENTIMETER(10 / 25.4), MILLIMETER(1 / 25.4);

        final double inches;

        Unit(double inches) {
            this.inches = inches;
        }

        static Unit of(String word) {
            switch (word.toLowerCase(java.util.Locale.ROOT)) {
                case "yd": case "yds": case "yard": case "yards":
                    return YARD;
                case "ft": case "foot": case "feet":
                    return FOOT;
                case "in": case "inch": case "inches":
                    return INCH;
                case "m": case "meter": case "meters": case "metre": case "metres":
                    return METER;
                case "cm":
                    return CENTIMETER;
                case "mm":
                    return MILLIMETER;
                default:
                    throw new ParseException("unknown unit \"" + word + "\"");
            }
        }
    }

    /** One piece of a measurement: a number or a unit. */
    static final class Token {
        final Kind kind;
        final double value;
        final Unit unit;

        private Token(Kind kind, double value, Unit unit) {
            this.kind = kind;
            this.value = value;
            this.unit = unit;
        }
    }

    private final double inches;

    private Length(double inches) {
        this.inches = inches;
    }

    /**
     * Reads a length. A number with no unit is taken as feet, and a bare number after feet as inches.
     *
     * @param text for example {@code 12 ft 6 in}, {@code 6½"} or {@code 3.5 m}
     * @return the length
     * @throws ParseException if the text cannot be read
     */
    public static Length parse(String text) {
        return fromTokens(tokens(text), Unit.FOOT);
    }

    /**
     * Returns the length in inches.
     *
     * @return inches
     */
    public double inches() {
        return inches;
    }

    /**
     * Returns the length in decimal feet.
     *
     * @return feet
     */
    public double feet() {
        return inches / 12;
    }

    /**
     * Returns the length in metres.
     *
     * @return metres
     */
    public double meters() {
        return inches * 0.0254;
    }

    static List<Token> tokens(String text) {
        List<Token> out = new ArrayList<>();
        String s = text.replaceAll("\\s+$", "");
        Matcher m = TOKEN.matcher(s);
        int pos = 0;
        while (pos < s.length()) {
            m.region(pos, s.length());
            m.useTransparentBounds(true);
            if (!m.lookingAt()) {
                throw new ParseException("cannot read \"" + s.substring(pos).trim() + "\"");
            }
            pos = m.end();
            if (m.group("frac") != null) {
                String[] parts = m.group("frac").split("/");
                double bottom = Double.parseDouble(parts[1]);
                if (bottom == 0) {
                    throw new ParseException("fraction with zero denominator");
                }
                out.add(new Token(Kind.FRACTION, Double.parseDouble(parts[0]) / bottom, null));
            } else if (m.group("dec") != null) {
                out.add(new Token(Kind.DECIMAL, Double.parseDouble(m.group("dec")), null));
            } else if (m.group("whole") != null) {
                out.add(new Token(Kind.WHOLE, Double.parseDouble(m.group("whole")), null));
            } else if (m.group("vulgar") != null) {
                out.add(new Token(Kind.FRACTION, vulgar(m.group("vulgar").charAt(0)), null));
            } else if (m.group("inch") != null) {
                out.add(new Token(Kind.UNIT, 0, Unit.INCH));
            } else if (m.group("foot") != null) {
                out.add(new Token(Kind.UNIT, 0, Unit.FOOT));
            } else if (m.group("word") != null) {
                out.add(new Token(Kind.UNIT, 0, Unit.of(m.group("word"))));
            } else if (out.isEmpty()) {
                throw new ParseException("a length cannot start with \"-\"");
            }
        }
        return out;
    }

    static Unit firstUnit(List<Token> tokens) {
        for (Token t : tokens) {
            if (t.kind == Kind.UNIT) {
                return t.unit;
            }
        }
        return Unit.FOOT;
    }

    static Length fromTokens(List<Token> tokens, Unit defaultUnit) {
        if (tokens.isEmpty()) {
            throw new ParseException("empty measurement");
        }
        double total = 0;
        Unit last = null;
        int i = 0;
        while (i < tokens.size()) {
            Token t = tokens.get(i++);
            if (t.kind == Kind.UNIT) {
                throw new ParseException("unit without a number");
            }
            double value = t.value;
            if (t.kind == Kind.WHOLE && i < tokens.size() && tokens.get(i).kind == Kind.FRACTION) {
                value += tokens.get(i++).value;
            }
            Unit unit;
            if (i < tokens.size()) {
                unit = tokens.get(i++).unit;
                if (unit == null) {
                    throw new ParseException("number without a unit");
                }
            } else if (last == null) {
                unit = defaultUnit;
            } else if (last == Unit.FOOT) {
                unit = Unit.INCH;
            } else {
                throw new ParseException("number without a unit");
            }
            if (last != null && unit.inches >= last.inches) {
                throw new ParseException("units must go from large to small");
            }
            total += value * unit.inches;
            last = unit;
        }
        return new Length(total);
    }

    private static double vulgar(char c) {
        switch (c) {
            case '½': return 0.5;
            case '¼': return 0.25;
            case '¾': return 0.75;
            case '⅛': return 0.125;
            case '⅜': return 0.375;
            case '⅝': return 0.625;
            case '⅞': return 0.875;
            case '⅓': return 1.0 / 3;
            default: return 2.0 / 3;
        }
    }
}
