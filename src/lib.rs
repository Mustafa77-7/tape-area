#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::str::FromStr;

const MM_PER_INCH: f64 = 25.4;

/// A length, stored in inches.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Length(f64);

impl Length {
    /// The length in inches.
    pub fn inches(self) -> f64 {
        self.0
    }
    /// The length in decimal feet.
    pub fn feet(self) -> f64 {
        self.0 / 12.0
    }
    /// The length in metres.
    pub fn meters(self) -> f64 {
        self.0 * MM_PER_INCH / 1000.0
    }
}

/// An area, stored in square inches.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Area(f64);

impl Area {
    /// The area of a rectangle.
    pub fn rectangle(length: Length, width: Length) -> Self {
        Area(length.0 * width.0)
    }
    /// The area in square feet.
    pub fn square_feet(self) -> f64 {
        self.0 / 144.0
    }
    /// The area in square yards.
    pub fn square_yards(self) -> f64 {
        self.0 / 1296.0
    }
    /// The area in square metres.
    pub fn square_meters(self) -> f64 {
        self.0 * MM_PER_INCH * MM_PER_INCH / 1_000_000.0
    }
}

impl std::ops::Add for Area {
    type Output = Area;
    fn add(self, other: Area) -> Area {
        Area(self.0 + other.0)
    }
}

impl std::iter::Sum for Area {
    fn sum<I: Iterator<Item = Area>>(iter: I) -> Area {
        iter.fold(Area(0.0), |a, b| a + b)
    }
}

/// Why a measurement could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// There was nothing to read.
    Empty,
    /// A number, unit or symbol was not understood.
    Unexpected(String),
    /// A fraction had zero on the bottom.
    ZeroDenominator,
    /// The same or a larger unit came after a smaller one, as in `6" 12'`.
    UnitOrder,
    /// An area needs exactly two lengths.
    NotTwoSides,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => f.write_str("empty measurement"),
            ParseError::Unexpected(s) => write!(f, "cannot read \"{s}\""),
            ParseError::ZeroDenominator => f.write_str("fraction with zero denominator"),
            ParseError::UnitOrder => f.write_str("units must go from large to small"),
            ParseError::NotTwoSides => f.write_str("expected two lengths, such as 12' x 10'"),
        }
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Unit {
    Yard,
    Foot,
    Inch,
    Meter,
    Centimeter,
    Millimeter,
}

impl Unit {
    fn inches(self) -> f64 {
        match self {
            Unit::Yard => 36.0,
            Unit::Foot => 12.0,
            Unit::Inch => 1.0,
            Unit::Meter => 1000.0 / MM_PER_INCH,
            Unit::Centimeter => 10.0 / MM_PER_INCH,
            Unit::Millimeter => 1.0 / MM_PER_INCH,
        }
    }

    fn from_word(word: &str) -> Option<Unit> {
        Some(match word {
            "yd" | "yds" | "yard" | "yards" => Unit::Yard,
            "ft" | "foot" | "feet" => Unit::Foot,
            "in" | "inch" | "inches" => Unit::Inch,
            "m" | "meter" | "meters" | "metre" | "metres" => Unit::Meter,
            "cm" => Unit::Centimeter,
            "mm" => Unit::Millimeter,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Whole(f64),
    Decimal(f64),
    Fraction(f64),
    Unit(Unit),
}

fn vulgar(c: char) -> Option<f64> {
    Some(match c {
        '½' => 0.5,
        '¼' => 0.25,
        '¾' => 0.75,
        '⅛' => 0.125,
        '⅜' => 0.375,
        '⅝' => 0.625,
        '⅞' => 0.875,
        '⅓' => 1.0 / 3.0,
        '⅔' => 2.0 / 3.0,
        _ => return None,
    })
}

fn tokens(input: &str) -> Result<Vec<Token>, ParseError> {
    let chars: Vec<char> = input.chars().collect();
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    let take = |i: &mut usize, ok: fn(char) -> bool| -> String {
        let start = *i;
        while *i < chars.len() && ok(chars[*i]) {
            *i += 1;
        }
        chars[start..*i].iter().collect()
    };
    let number = |s: &str| {
        s.parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .ok_or_else(|| ParseError::Unexpected(s.to_owned()))
    };
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '-' {
            // A dash may join parts (12'-6", 6-1/2) but cannot start a length.
            if out.is_empty() || i + 1 == chars.len() || chars[i + 1] == '-' {
                return Err(ParseError::Unexpected("-".into()));
            }
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let text = take(&mut i, |c| c.is_ascii_digit() || c == '.');
            if i < chars.len() && chars[i] == '/' {
                i += 1;
                let bottom = take(&mut i, |c| c.is_ascii_digit());
                if text.contains('.') || bottom.is_empty() {
                    return Err(ParseError::Unexpected(format!("{text}/{bottom}")));
                }
                let bottom = number(&bottom)?;
                if bottom == 0.0 {
                    return Err(ParseError::ZeroDenominator);
                }
                out.push(Token::Fraction(number(&text)? / bottom));
            } else if text.contains('.') {
                out.push(Token::Decimal(number(&text)?));
            } else {
                out.push(Token::Whole(number(&text)?));
            }
        } else if let Some(v) = vulgar(c) {
            out.push(Token::Fraction(v));
            i += 1;
        } else if matches!(c, '\'' | '′' | '’') {
            i += 1;
            if i < chars.len() && matches!(chars[i], '\'' | '′' | '’') {
                i += 1;
                out.push(Token::Unit(Unit::Inch));
            } else {
                out.push(Token::Unit(Unit::Foot));
            }
        } else if matches!(c, '"' | '″' | '”') {
            i += 1;
            out.push(Token::Unit(Unit::Inch));
        } else if c.is_alphabetic() {
            let word = take(&mut i, char::is_alphabetic).to_lowercase();
            let unit = Unit::from_word(&word).ok_or(ParseError::Unexpected(word))?;
            out.push(Token::Unit(unit));
            if i < chars.len()
                && chars[i] == '.'
                && !chars.get(i + 1).is_some_and(char::is_ascii_digit)
            {
                i += 1; // "ft."
            }
        } else {
            return Err(ParseError::Unexpected(c.to_string()));
        }
    }
    Ok(out)
}

fn length_from(tokens: &[Token], default: Unit) -> Result<Length, ParseError> {
    if tokens.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut inches = 0.0;
    let mut last: Option<Unit> = None;
    let mut i = 0;
    while i < tokens.len() {
        // One value: a whole number, a decimal, a fraction, or a whole number and a fraction.
        let mut value = match tokens[i] {
            Token::Whole(n) | Token::Decimal(n) | Token::Fraction(n) => n,
            Token::Unit(_) => return Err(ParseError::Unexpected("unit without a number".into())),
        };
        if let (Token::Whole(_), Some(Token::Fraction(f))) = (tokens[i], tokens.get(i + 1)) {
            value += f;
            i += 1;
        }
        i += 1;
        let unit = match tokens.get(i) {
            Some(Token::Unit(u)) => {
                i += 1;
                *u
            }
            Some(_) => return Err(ParseError::Unexpected("number without a unit".into())),
            None => match last {
                None => default,
                Some(Unit::Foot) => Unit::Inch,
                Some(_) => return Err(ParseError::Unexpected("number without a unit".into())),
            },
        };
        if last.is_some_and(|l| unit.inches() >= l.inches()) {
            return Err(ParseError::UnitOrder);
        }
        inches += value * unit.inches();
        last = Some(unit);
    }
    if !inches.is_finite() {
        return Err(ParseError::Unexpected("number too large".into()));
    }
    Ok(Length(inches))
}

/// Reads a length. A number with no unit is taken as feet.
///
/// ```
/// use tape_area::parse_length;
/// assert_eq!(parse_length("12 ft 6 in")?.feet(), 12.5);
/// assert_eq!(parse_length("6½\"")?.inches(), 6.5);
/// assert!(parse_length("12 apples").is_err());
/// # Ok::<(), tape_area::ParseError>(())
/// ```
pub fn parse_length(input: &str) -> Result<Length, ParseError> {
    length_from(&tokens(input)?, Unit::Foot)
}

/// Reads two lengths joined by `x`, `×`, `*` or `by`, and returns the area of that rectangle.
///
/// ```
/// use tape_area::parse_area;
/// assert_eq!(parse_area("12' 6\" by 10'")?.square_feet(), 125.0);
/// # Ok::<(), tape_area::ParseError>(())
/// ```
pub fn parse_area(input: &str) -> Result<Area, ParseError> {
    let marked = input
        .to_lowercase()
        .replace("by", "x")
        .replace(['×', '*'], "x");
    let sides: Vec<&str> = marked.split('x').collect();
    let [a, b] = sides[..] else {
        return Err(ParseError::NotTwoSides);
    };
    let (a, b) = (tokens(a)?, tokens(b)?);
    // "4 x 5 m" means both sides are metres.
    let first_unit = |t: &[Token]| {
        t.iter().find_map(|t| match t {
            Token::Unit(u) => Some(*u),
            _ => None,
        })
    };
    let a_default = first_unit(&b).unwrap_or(Unit::Foot);
    let b_default = first_unit(&a).unwrap_or(Unit::Foot);
    Ok(Area::rectangle(
        length_from(&a, a_default)?,
        length_from(&b, b_default)?,
    ))
}

impl FromStr for Length {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_length(s)
    }
}

impl FromStr for Area {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_area(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inches(s: &str) -> f64 {
        parse_length(s)
            .unwrap_or_else(|e| panic!("{s}: {e}"))
            .inches()
    }
    fn sqft(s: &str) -> f64 {
        parse_area(s)
            .unwrap_or_else(|e| panic!("{s}: {e}"))
            .square_feet()
    }
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} vs {b}");
    }

    #[test]
    fn feet_and_inches() {
        for s in [
            "12' 6\"",
            "12'-6\"",
            "12 ft 6 in",
            "12ft6in",
            "12 ft. 6 in.",
            "12' 6",
            "12′ 6″",
            "12’ 6”",
            "12' 6''",
            "12.5",
            "12.5'",
        ] {
            assert_eq!(inches(s), 150.0, "{s}");
        }
    }

    #[test]
    fn fractions() {
        for s in ["6 1/2 in", "6-1/2\"", "6½\"", "6.5 in", "13/2 in"] {
            assert_eq!(inches(s), 6.5, "{s}");
        }
        assert_eq!(inches("12' 7 7/8\""), 151.875);
        assert_eq!(inches("1/2\""), 0.5);
    }

    #[test]
    fn metric_and_yards() {
        near(inches("2.54 cm"), 1.0);
        near(inches("25.4mm"), 1.0);
        near(parse_length("3.5 m").unwrap().meters(), 3.5);
        near(inches("1 m 50 cm"), 150.0 / 2.54);
        assert_eq!(inches("1 yd 1 ft 1 in"), 49.0);
    }

    #[test]
    fn areas() {
        assert_eq!(sqft("14' 6\" x 11' 3\""), 163.125);
        assert_eq!(sqft("12'-6\" × 10'-0\""), 125.0);
        assert_eq!(sqft("12 ft 6 in by 10 ft"), 125.0);
        assert_eq!(sqft("10 x 12"), 120.0);
        assert_eq!(sqft("3 yd * 2 yd"), 54.0);
        near(parse_area("4 x 5 m").unwrap().square_meters(), 20.0);
        near(sqft("6½\" x 12\""), 6.5 / 12.0);
        let l_shape: Area = ["14' 6\" x 11' 3\"", "8' 9\" x 6' 4\""]
            .iter()
            .map(|s| parse_area(s).unwrap())
            .sum();
        near(l_shape.square_feet(), 5245.0 / 24.0);
    }

    #[test]
    fn bad_input_is_an_error() {
        for s in [
            "",
            " ",
            "abc",
            "12 apples",
            "-5",
            "1/0 in",
            "1,200",
            "6\" 12'",
            "5 5 5",
            "1.2.3",
            "'",
            "12' 6\" 3",
            "1/ in",
            "12--6",
            "12-",
            "12' 6'",
        ] {
            assert!(parse_length(s).is_err(), "{s:?}");
        }
        for s in ["10", "5 x 6 x 7", "x", "10 x", ""] {
            assert!(parse_area(s).is_err(), "{s:?}");
        }
    }
}
