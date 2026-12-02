//! The formats a string can be required to have. Each is stated twice, as a
//! function the check uses and as the pattern the JSON Schema carries; a test
//! holds the two together.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Format {
    /// A name: a lower-case letter, then lower-case letters, digits and `_`.
    Identifier,
    /// Names joined by `.`: a join path, from the root.
    Path,
    /// A calendar day, `2024-01-31`.
    Date,
    /// A length of time, `1 year` or `7 days`.
    Duration,
}

pub(crate) const UNITS: [&str; 5] = ["day", "week", "month", "quarter", "year"];

impl Format {
    pub(crate) fn pattern(self) -> &'static str {
        match self {
            Format::Identifier => "^[a-z][a-z0-9_]*$",
            Format::Path => r"^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$",
            Format::Date => "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$",
            Format::Duration => "^[1-9][0-9]{0,5} (day|week|month|quarter|year)s?$",
        }
    }

    pub(crate) fn expected(self) -> &'static str {
        match self {
            Format::Identifier => {
                "a name: a lower-case letter, then lower-case letters, digits and `_`"
            }
            Format::Path => "names joined by `.`",
            Format::Date => "a day written as `2024-01-31`",
            Format::Duration => "a length of time such as `1 year` or `7 days`",
        }
    }

    pub(crate) fn matches(self, text: &str) -> bool {
        match self {
            Format::Identifier => identifier(text),
            Format::Path => text.split('.').all(identifier),
            Format::Date => date(text),
            Format::Duration => duration(text).is_some(),
        }
    }
}

pub(crate) fn identifier(text: &str) -> bool {
    let mut characters = text.bytes();
    characters.next().is_some_and(|c| c.is_ascii_lowercase())
        && characters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

fn date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let digits = |range: std::ops::Range<usize>| {
        bytes[range.clone()]
            .iter()
            .all(u8::is_ascii_digit)
            .then(|| text[range].parse::<u32>().ok())
            .flatten()
    };
    digits(0..4).is_some()
        && digits(5..7).is_some_and(|month| (1..=12).contains(&month))
        && digits(8..10).is_some_and(|day| (1..=31).contains(&day))
}

/// The count and the unit of a length of time.
pub(crate) fn duration(text: &str) -> Option<(u32, &'static str)> {
    let (count, unit) = text.split_once(' ')?;
    if count.is_empty()
        || count.len() > 6
        || count.starts_with('0')
        || !count.bytes().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let unit = unit.strip_suffix('s').unwrap_or(unit);
    let unit = UNITS.iter().find(|known| **known == unit)?;
    Some((count.parse().ok()?, unit))
}

#[cfg(test)]
mod tests {
    use super::Format;

    // scenario: P1-META-004
    #[test]
    fn the_check_of_a_format_and_its_pattern_say_the_same() {
        let texts = [
            "",
            " ",
            "a",
            "a1",
            "a_b",
            "_a",
            "1a",
            "A",
            "a-b",
            "a.b",
            "a..b",
            ".a",
            "a.",
            "a.b.c",
            "a.B",
            "2024-01-31",
            "2024-13-01",
            "2024-00-10",
            "2024-01-32",
            "2024-1-01",
            "24-01-01",
            "2024-01-00",
            "2024/01/01",
            "2024-01-31 ",
            "1 year",
            "1 years",
            "7 days",
            "0 days",
            "01 day",
            "12 months",
            "3 quarters",
            "1 week",
            "1  week",
            "1week",
            "1 hour",
            "one year",
            "1 year ",
            "-1 year",
            "1.5 years",
            "1234567 days",
            "123456 days",
        ];
        for format in [
            Format::Identifier,
            Format::Path,
            Format::Date,
            Format::Duration,
        ] {
            let pattern = regex::Regex::new(format.pattern()).unwrap();
            for text in texts {
                assert_eq!(
                    format.matches(text),
                    pattern.is_match(text),
                    "{format:?} on `{text}`"
                );
            }
        }
    }
}
