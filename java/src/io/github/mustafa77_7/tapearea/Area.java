package io.github.mustafa77_7.tapearea;

import java.util.List;
import java.util.regex.Pattern;

/** An area read from text such as {@code 14' 6" x 11' 3"}. */
public final class Area {
    private static final Pattern TIMES =
            Pattern.compile("x|×|\\*|by", Pattern.CASE_INSENSITIVE);

    private final double squareInches;

    private Area(double squareInches) {
        this.squareInches = squareInches;
    }

    /**
     * Reads two lengths joined by {@code x}, {@code ×}, {@code *} or {@code by}. If only one side
     * has a unit, the other side borrows it, so {@code 4 x 5 m} is 4 metres by 5 metres.
     *
     * @param text the two sides of a rectangle
     * @return the area of the rectangle
     * @throws ParseException if the text cannot be read
     */
    public static Area parse(String text) {
        String[] sides = TIMES.split(text, -1);
        if (sides.length != 2) {
            throw new ParseException("expected two lengths, such as 12' x 10'");
        }
        List<Length.Token> a = Length.tokens(sides[0]);
        List<Length.Token> b = Length.tokens(sides[1]);
        return rectangle(
                Length.fromTokens(a, Length.firstUnit(b)), Length.fromTokens(b, Length.firstUnit(a)));
    }

    /**
     * Returns the area of a rectangle.
     *
     * @param length one side
     * @param width the other side
     * @return the area
     */
    public static Area rectangle(Length length, Length width) {
        return new Area(length.inches() * width.inches());
    }

    /**
     * Adds another area, for example the second rectangle of an L-shaped room.
     *
     * @param other the area to add
     * @return the sum
     */
    public Area plus(Area other) {
        return new Area(squareInches + other.squareInches);
    }

    /**
     * Returns the area in square feet.
     *
     * @return square feet
     */
    public double squareFeet() {
        return squareInches / 144;
    }

    /**
     * Returns the area in square yards.
     *
     * @return square yards
     */
    public double squareYards() {
        return squareInches / 1296;
    }

    /**
     * Returns the area in square metres.
     *
     * @return square metres
     */
    public double squareMeters() {
        return squareInches * 0.0254 * 0.0254;
    }
}
