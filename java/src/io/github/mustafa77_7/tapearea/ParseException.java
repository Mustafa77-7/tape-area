package io.github.mustafa77_7.tapearea;

/** Thrown when text is not a measurement this library can read. */
public final class ParseException extends IllegalArgumentException {
    private static final long serialVersionUID = 1L;

    ParseException(String message) {
        super(message);
    }
}
