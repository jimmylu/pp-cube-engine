//! A structured filter as the SQL condition a Cube measure or a cube's own
//! SELECT carries. Values become literals here and nowhere else.

use pp_cube_model::Operator;
use pp_semantic_model::DataType;

/// A value as a SQL literal of `data_type`, or why it cannot be one.
fn literal(value: &str, data_type: DataType) -> Result<String, String> {
    match data_type {
        DataType::String => {
            // A backslash escapes inside a string on one of the engines and
            // not on the others; a value that has one would not mean the same
            // everywhere, so it is refused instead of guessed at.
            if value.chars().any(|c| c == '\\' || c.is_control()) {
                return Err(format!(
                    "The value `{}` has a backslash or a control character",
                    value.escape_default()
                ));
            }
            Ok(format!("'{}'", value.replace('\'', "''")))
        }
        DataType::Number => {
            let digits = value.strip_prefix('-').unwrap_or(value);
            let (whole, fraction) = digits.split_once('.').unwrap_or((digits, "0"));
            let numeric = |part: &str| !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit());
            if numeric(whole) && numeric(fraction) && digits.len() <= 38 {
                Ok(value.to_owned())
            } else {
                Err(format!("`{value}` is not a number"))
            }
        }
        DataType::Boolean => match value {
            "true" => Ok("TRUE".to_owned()),
            "false" => Ok("FALSE".to_owned()),
            _ => Err(format!("`{value}` is neither `true` nor `false`")),
        },
        DataType::Time => Err("A condition on a time field is not projected yet".to_owned()),
    }
}

/// The condition `column operator values`, with the meaning the operator has
/// in a Cube query: a value that is absent is not equal to anything, so
/// `notEquals` keeps it.
pub(crate) fn condition(
    column: &str,
    data_type: DataType,
    operator: Operator,
    values: &[String],
) -> Result<String, String> {
    let literals = || -> Result<Vec<String>, String> {
        values
            .iter()
            .map(|value| literal(value, data_type))
            .collect()
    };
    let one = |sign: &str| -> Result<String, String> {
        match (data_type, values) {
            (DataType::Number, [value]) => {
                Ok(format!("{column} {sign} {}", literal(value, data_type)?))
            }
            (DataType::Number, _) => Err("A comparison takes one value".to_owned()),
            _ => Err("A comparison is projected for a number field only".to_owned()),
        }
    };
    match operator {
        Operator::Set => Ok(format!("{column} IS NOT NULL")),
        Operator::NotSet => Ok(format!("{column} IS NULL")),
        Operator::Equals => {
            let literals = literals()?;
            Ok(match literals.as_slice() {
                [one] => format!("{column} = {one}"),
                many => format!("{column} IN ({})", many.join(", ")),
            })
        }
        Operator::NotEquals => {
            let literals = literals()?;
            Ok(match literals.as_slice() {
                [one] => format!("({column} <> {one} OR {column} IS NULL)"),
                many => format!("({column} NOT IN ({}) OR {column} IS NULL)", many.join(", ")),
            })
        }
        Operator::Gt => one(">"),
        Operator::Gte => one(">="),
        Operator::Lt => one("<"),
        Operator::Lte => one("<="),
        Operator::Contains
        | Operator::NotContains
        | Operator::StartsWith
        | Operator::NotStartsWith
        | Operator::EndsWith
        | Operator::NotEndsWith
        | Operator::InDateRange
        | Operator::NotInDateRange
        | Operator::BeforeDate
        | Operator::BeforeOrOnDate
        | Operator::AfterDate
        | Operator::AfterOrOnDate => Err(
            "This operator is not projected yet: equals, notEquals, gt, gte, lt, lte, set and notSet are"
                .to_owned(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::condition;
    use pp_cube_model::Operator;
    use pp_semantic_model::DataType;

    fn values(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    // scenario: P1-PROJ-008
    #[test]
    fn a_condition_is_written_with_the_meaning_its_operator_has_in_a_query() {
        let text = |operator, given: &[&str]| {
            condition("{CUBE}.kind", DataType::String, operator, &values(given))
        };
        assert_eq!(text(Operator::Equals, &["A"]).unwrap(), "{CUBE}.kind = 'A'");
        assert_eq!(
            text(Operator::Equals, &["A", "B"]).unwrap(),
            "{CUBE}.kind IN ('A', 'B')"
        );
        assert_eq!(
            text(Operator::NotEquals, &["A"]).unwrap(),
            "({CUBE}.kind <> 'A' OR {CUBE}.kind IS NULL)"
        );
        assert_eq!(
            text(Operator::NotEquals, &["A", "B"]).unwrap(),
            "({CUBE}.kind NOT IN ('A', 'B') OR {CUBE}.kind IS NULL)"
        );
        assert_eq!(text(Operator::Set, &[]).unwrap(), "{CUBE}.kind IS NOT NULL");
        assert_eq!(text(Operator::NotSet, &[]).unwrap(), "{CUBE}.kind IS NULL");

        // A quote is doubled; what would not mean the same on every engine is refused.
        assert_eq!(
            text(Operator::Equals, &["O'Neil"]).unwrap(),
            "{CUBE}.kind = 'O''Neil'"
        );
        assert_eq!(
            text(Operator::Equals, &["' OR 1=1 --"]).unwrap(),
            "{CUBE}.kind = ''' OR 1=1 --'"
        );
        for value in ["a\\", "a\\' OR 1=1 --", "a\nb", "a\u{0}b"] {
            assert!(text(Operator::Equals, &[value]).is_err(), "{value:?}");
        }

        let number = |operator, given: &[&str]| {
            condition("{CUBE}.amount", DataType::Number, operator, &values(given))
        };
        assert_eq!(
            number(Operator::Gt, &["100"]).unwrap(),
            "{CUBE}.amount > 100"
        );
        assert_eq!(
            number(Operator::Gte, &["-0.5"]).unwrap(),
            "{CUBE}.amount >= -0.5"
        );
        assert_eq!(number(Operator::Lt, &["7"]).unwrap(), "{CUBE}.amount < 7");
        assert_eq!(
            number(Operator::Lte, &["7.25"]).unwrap(),
            "{CUBE}.amount <= 7.25"
        );
        assert_eq!(
            number(Operator::Equals, &["1", "2"]).unwrap(),
            "{CUBE}.amount IN (1, 2)"
        );
        for value in [
            "", "abc", "1e9", "1.", ".5", "1 OR 1=1", "--1", "1.2.3", "+1", " 1",
        ] {
            assert!(number(Operator::Equals, &[value]).is_err(), "{value:?}");
        }
        assert!(
            number(Operator::Gt, &["1", "2"]).is_err(),
            "a comparison takes one value"
        );
        assert!(
            text(Operator::Gt, &["A"]).is_err(),
            "text is not compared by size"
        );

        let boolean = |given: &[&str]| {
            condition(
                "{CUBE}.open",
                DataType::Boolean,
                Operator::Equals,
                &values(given),
            )
        };
        assert_eq!(boolean(&["true"]).unwrap(), "{CUBE}.open = TRUE");
        assert_eq!(boolean(&["false"]).unwrap(), "{CUBE}.open = FALSE");
        assert!(boolean(&["1"]).is_err());

        // What is not projected is refused, never written as something else.
        assert!(condition(
            "{CUBE}.at",
            DataType::Time,
            Operator::Equals,
            &values(&["2026-01-01"])
        )
        .is_err());
        assert!(condition("{CUBE}.at", DataType::Time, Operator::Set, &[]).is_ok());
        for operator in [
            Operator::Contains,
            Operator::NotContains,
            Operator::StartsWith,
            Operator::NotStartsWith,
            Operator::EndsWith,
            Operator::NotEndsWith,
            Operator::InDateRange,
            Operator::NotInDateRange,
            Operator::BeforeDate,
            Operator::BeforeOrOnDate,
            Operator::AfterDate,
            Operator::AfterOrOnDate,
        ] {
            assert!(text(operator, &["A"]).is_err(), "{operator:?}");
        }
    }
}
