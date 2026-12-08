//! The language the structure of an asset is stated in, the check of a
//! document against such a statement, and the JSON Schema that says the same.

use serde_json::{json, Map, Value};

use crate::format::Format;
use crate::load::Issue;

pub(crate) enum Shape {
    /// Text with something in it.
    Text,
    Format(Format),
    Integer {
        min: Option<i64>,
    },
    Number {
        min: Option<f64>,
    },
    Boolean,
    /// The number zero and no other.
    Zero,
    /// One of a closed set of words.
    OneOf(&'static [&'static str]),
    List {
        of: Box<Shape>,
        min: usize,
    },
    /// Names of the author's choosing, each with a value of one shape.
    Map(Box<Shape>),
    /// A closed set of keys.
    Object(Vec<Field>),
    /// Alternatives that differ in kind, such as a name or an object.
    Either(Vec<Shape>),
    /// An object whose key `tag` decides which further keys it has.
    Tagged {
        tag: &'static str,
        common: Vec<Field>,
        cases: Vec<(&'static str, Vec<Field>)>,
    },
}

pub(crate) struct Field {
    pub(crate) name: &'static str,
    pub(crate) shape: Shape,
    pub(crate) required: bool,
}

pub(crate) fn required(name: &'static str, shape: Shape) -> Field {
    Field {
        name,
        shape,
        required: true,
    }
}

pub(crate) fn optional(name: &'static str, shape: Shape) -> Field {
    Field {
        name,
        shape,
        required: false,
    }
}

pub(crate) fn list(of: Shape) -> Shape {
    Shape::List {
        of: Box::new(of),
        min: 0,
    }
}

pub(crate) fn list_of_some(of: Shape) -> Shape {
    Shape::List {
        of: Box::new(of),
        min: 1,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text,
    Number,
    Boolean,
    List,
    Object,
    Nothing,
}

fn kind_of_value(value: &Value) -> Kind {
    match value {
        Value::Null => Kind::Nothing,
        Value::Bool(_) => Kind::Boolean,
        Value::Number(_) => Kind::Number,
        Value::String(_) => Kind::Text,
        Value::Array(_) => Kind::List,
        Value::Object(_) => Kind::Object,
    }
}

impl Shape {
    fn kind(&self) -> Kind {
        match self {
            Shape::Text | Shape::Format(_) | Shape::OneOf(_) => Kind::Text,
            Shape::Integer { .. } | Shape::Number { .. } | Shape::Zero => Kind::Number,
            Shape::Boolean => Kind::Boolean,
            Shape::List { .. } => Kind::List,
            Shape::Map(_) | Shape::Object(_) | Shape::Tagged { .. } => Kind::Object,
            // An alternative is chosen by kind before this is asked.
            Shape::Either(_) => Kind::Nothing,
        }
    }

    fn expected(&self) -> String {
        match self {
            Shape::Text | Shape::Format(_) | Shape::OneOf(_) => "text".to_owned(),
            Shape::Integer { .. } => "a whole number".to_owned(),
            Shape::Number { .. } => "a number".to_owned(),
            Shape::Boolean => "true or false".to_owned(),
            Shape::Zero => "the number 0".to_owned(),
            Shape::List { .. } => "a list".to_owned(),
            Shape::Map(_) | Shape::Object(_) | Shape::Tagged { .. } => {
                "an object with keys".to_owned()
            }
            Shape::Either(alternatives) => alternatives
                .iter()
                .map(Shape::expected)
                .collect::<Vec<_>>()
                .join(" or "),
        }
    }
}

fn found(value: &Value) -> &'static str {
    match kind_of_value(value) {
        Kind::Nothing => "nothing",
        Kind::Boolean => "true or false",
        Kind::Number => "a number",
        Kind::Text => "text",
        Kind::List => "a list",
        Kind::Object => "an object with keys",
    }
}

fn issue(issues: &mut Vec<Issue>, path: &str, rule: &str, message: String) {
    issues.push(Issue {
        path: path.to_owned(),
        rule: rule.to_owned(),
        message,
    });
}

/// Reports everything in `value` that `shape` does not allow.
pub(crate) fn check(value: &Value, shape: &Shape, path: &str, issues: &mut Vec<Issue>) {
    if let Shape::Either(alternatives) = shape {
        let kind = kind_of_value(value);
        match alternatives
            .iter()
            .find(|alternative| alternative.kind() == kind)
        {
            Some(alternative) => check(value, alternative, path, issues),
            None => wrong_type(value, shape, path, issues),
        }
        return;
    }
    if shape.kind() != kind_of_value(value) {
        wrong_type(value, shape, path, issues);
        return;
    }
    match (shape, value) {
        (Shape::Text, Value::String(text)) => {
            if text.trim().is_empty() {
                issue(
                    issues,
                    path,
                    "empty",
                    "Text is expected here, and this is empty".to_owned(),
                );
            }
        }
        (Shape::Format(format), Value::String(text)) => {
            if !format.matches(text) {
                issue(
                    issues,
                    path,
                    "format",
                    format!("`{text}` is not {}", format.expected()),
                );
            }
        }
        (Shape::OneOf(words), Value::String(text)) => {
            if !words.contains(&text.as_str()) {
                issue(
                    issues,
                    path,
                    "value",
                    format!("`{text}` is not one of: {}", words.join(", ")),
                );
            }
        }
        (Shape::Integer { min }, Value::Number(number)) => match number.as_i64() {
            None => issue(
                issues,
                path,
                "type",
                format!("A whole number is expected here, not {number}"),
            ),
            Some(whole) => {
                if let Some(min) = min.filter(|min| whole < *min) {
                    issue(
                        issues,
                        path,
                        "minimum",
                        format!("{whole} is less than {min}"),
                    );
                }
            }
        },
        (Shape::Number { min }, Value::Number(number)) => {
            let value = number.as_f64().unwrap_or(f64::NAN);
            if let Some(min) = min.filter(|min| value.is_nan() || value < *min) {
                issue(
                    issues,
                    path,
                    "minimum",
                    format!("{number} is less than {min}"),
                );
            }
        }
        (Shape::Boolean, Value::Bool(_)) => {}
        (Shape::Zero, Value::Number(number)) => {
            if number.as_f64() != Some(0.0) {
                issue(
                    issues,
                    path,
                    "value",
                    format!("Only 0 is allowed here, not {number}"),
                );
            }
        }
        (Shape::List { of, min }, Value::Array(items)) => {
            if items.len() < *min {
                issue(
                    issues,
                    path,
                    "min_items",
                    format!("At least {min} is expected here"),
                );
            }
            for (index, item) in items.iter().enumerate() {
                check(item, of, &format!("{path}/{index}"), issues);
            }
        }
        (Shape::Map(of), Value::Object(entries)) => {
            for (key, entry) in entries {
                let at = format!("{path}/{key}");
                if !Format::Identifier.matches(key) {
                    issue(
                        issues,
                        &at,
                        "format",
                        format!("`{key}` is not {}", Format::Identifier.expected()),
                    );
                }
                check(entry, of, &at, issues);
            }
        }
        (Shape::Object(fields), Value::Object(entries)) => {
            let fields: Vec<&Field> = fields.iter().collect();
            check_fields(entries, None, &fields, path, issues, |_| None);
        }
        (Shape::Tagged { tag, common, cases }, Value::Object(entries)) => {
            let case = match entries.get(*tag) {
                None => {
                    issue(
                        issues,
                        path,
                        "required",
                        format!("The key `{tag}` is missing"),
                    );
                    None
                }
                Some(Value::String(word)) => {
                    let case = cases.iter().find(|(name, _)| name == word);
                    if case.is_none() {
                        let words: Vec<&str> = cases.iter().map(|(name, _)| *name).collect();
                        issue(
                            issues,
                            &format!("{path}/{tag}"),
                            "value",
                            format!("`{word}` is not one of: {}", words.join(", ")),
                        );
                    }
                    case
                }
                Some(other) => {
                    issue(
                        issues,
                        &format!("{path}/{tag}"),
                        "type",
                        format!("Text is expected here, not {}", found(other)),
                    );
                    None
                }
            };
            let Some((word, own)) = case else {
                // Without its type, only the keys every type has can be judged.
                let fields: Vec<&Field> = common.iter().collect();
                for field in &fields {
                    if let Some(entry) = entries.get(field.name) {
                        check(
                            entry,
                            &field.shape,
                            &format!("{path}/{}", field.name),
                            issues,
                        );
                    }
                }
                return;
            };
            let fields: Vec<&Field> = common.iter().chain(own.iter()).collect();
            check_fields(entries, Some(tag), &fields, path, issues, |key| {
                cases
                    .iter()
                    .any(|(_, other)| other.iter().any(|field| field.name == key))
                    .then(|| format!("`{key}` is not a key of {tag} `{word}`"))
            });
        }
        // The kinds were compared above.
        _ => {}
    }
}

fn wrong_type(value: &Value, shape: &Shape, path: &str, issues: &mut Vec<Issue>) {
    let expected = shape.expected();
    let mut expected = expected.chars();
    let expected: String = expected
        .next()
        .map(|first| first.to_uppercase().chain(expected).collect())
        .unwrap_or_default();
    issue(
        issues,
        path,
        "type",
        format!("{expected} is expected here, not {}", found(value)),
    );
}

fn check_fields(
    entries: &Map<String, Value>,
    tag: Option<&str>,
    fields: &[&Field],
    path: &str,
    issues: &mut Vec<Issue>,
    explain_unknown: impl Fn(&str) -> Option<String>,
) {
    for field in fields {
        match entries.get(field.name) {
            Some(entry) => check(
                entry,
                &field.shape,
                &format!("{path}/{}", field.name),
                issues,
            ),
            None if field.required => issue(
                issues,
                path,
                "required",
                format!("The key `{}` is missing", field.name),
            ),
            None => {}
        }
    }
    for key in entries.keys() {
        if Some(key.as_str()) != tag && fields.iter().all(|field| field.name != key) {
            let message = explain_unknown(key).unwrap_or_else(|| {
                let known: Vec<&str> = tag
                    .into_iter()
                    .chain(fields.iter().map(|field| field.name))
                    .collect();
                format!(
                    "`{key}` is not a key here; the keys are: {}",
                    known.join(", ")
                )
            });
            issue(issues, &format!("{path}/{key}"), "unknown_key", message);
        }
    }
}

/// The JSON Schema that allows what `check` allows.
pub(crate) fn schema(shape: &Shape) -> Value {
    match shape {
        Shape::Text => json!({ "type": "string", "pattern": "\\S" }),
        Shape::Format(format) => json!({ "type": "string", "pattern": format.pattern() }),
        Shape::OneOf(words) => json!({ "type": "string", "enum": words }),
        Shape::Integer { min } => {
            let mut schema = json!({ "type": "integer" });
            if let Some(min) = min {
                schema["minimum"] = json!(min);
            }
            schema
        }
        Shape::Number { min } => {
            let mut schema = json!({ "type": "number" });
            if let Some(min) = min {
                schema["minimum"] = json!(min);
            }
            schema
        }
        Shape::Boolean => json!({ "type": "boolean" }),
        Shape::Zero => json!({ "const": 0 }),
        Shape::List { of, min } => {
            let mut schema = json!({ "type": "array", "items": schema(of) });
            if *min > 0 {
                schema["minItems"] = json!(min);
            }
            schema
        }
        Shape::Map(of) => json!({
            "type": "object",
            "propertyNames": { "pattern": Format::Identifier.pattern() },
            "additionalProperties": schema(of),
        }),
        Shape::Object(fields) => object_schema(fields.iter(), None),
        Shape::Either(alternatives) => {
            json!({ "anyOf": alternatives.iter().map(schema).collect::<Vec<_>>() })
        }
        Shape::Tagged { tag, common, cases } => json!({
            "oneOf": cases
                .iter()
                .map(|(word, own)| object_schema(common.iter().chain(own.iter()), Some((tag, word))))
                .collect::<Vec<_>>()
        }),
    }
}

fn object_schema<'a>(fields: impl Iterator<Item = &'a Field>, tag: Option<(&str, &str)>) -> Value {
    let mut properties = Map::new();
    let mut needed = Vec::new();
    if let Some((tag, word)) = tag {
        properties.insert(tag.to_owned(), json!({ "const": word }));
        needed.push(tag.to_owned());
    }
    for field in fields {
        properties.insert(field.name.to_owned(), schema(&field.shape));
        if field.required {
            needed.push(field.name.to_owned());
        }
    }
    json!({
        "type": "object",
        "properties": properties,
        "required": needed,
        "additionalProperties": false,
    })
}
