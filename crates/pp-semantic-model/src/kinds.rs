//! The structure of each kind of asset. This is the meta-model: the check and
//! the JSON Schema are both read off these statements.

use crate::asset::AssetKind;
use crate::format::Format;
use crate::shape::{list, list_of_some, optional, required, Field, Shape};

/// The operators of a filter: the kernel's, by the names its query format has.
pub(crate) const OPERATORS: [&str; 20] = [
    "equals",
    "notEquals",
    "contains",
    "notContains",
    "startsWith",
    "notStartsWith",
    "endsWith",
    "notEndsWith",
    "gt",
    "gte",
    "lt",
    "lte",
    "set",
    "notSet",
    "inDateRange",
    "notInDateRange",
    "beforeDate",
    "beforeOrOnDate",
    "afterDate",
    "afterOrOnDate",
];

const DATA_TYPES: [&str; 4] = ["string", "number", "boolean", "time"];

fn name() -> Shape {
    Shape::Format(Format::Identifier)
}

fn version() -> Shape {
    Shape::Integer { min: Some(1) }
}

fn head() -> Vec<Field> {
    vec![required("id", name()), required("version", version())]
}

fn filter(on: &'static str) -> Shape {
    Shape::Object(vec![
        required(on, name()),
        required("operator", Shape::OneOf(&OPERATORS)),
        optional("values", list(Shape::Text)),
    ])
}

fn dimension() -> Shape {
    let mut fields = head();
    fields.extend([
        required("name", Shape::Text),
        optional("description", Shape::Text),
        required("type", Shape::OneOf(&["categorical", "entity", "time"])),
        required("data_type", Shape::OneOf(&DATA_TYPES)),
        optional(
            "values",
            list_of_some(Shape::Object(vec![
                required("value", Shape::Text),
                optional("label", Shape::Text),
            ])),
        ),
        optional("master_data", Shape::Text),
        optional(
            "attributes",
            list_of_some(Shape::Object(vec![
                required("name", name()),
                required("data_type", Shape::OneOf(&DATA_TYPES)),
                optional("description", Shape::Text),
            ])),
        ),
        optional("parent", name()),
        optional("owner", Shape::Text),
    ]);
    Shape::Object(fields)
}

fn dataset() -> Shape {
    let mut fields = head();
    fields.extend([
        required("name", Shape::Text),
        optional("description", Shape::Text),
        required("data_source", name()),
        required("table", Shape::Text),
        required("grain", list_of_some(name())),
        required(
            "fields",
            list_of_some(Shape::Object(vec![
                required("name", name()),
                optional("expr", Shape::Text),
                required("type", Shape::OneOf(&DATA_TYPES)),
                optional("dimension", name()),
                optional("description", Shape::Text),
            ])),
        ),
        optional(
            "measures",
            list(Shape::Object(vec![
                required("name", name()),
                required(
                    "agg",
                    Shape::OneOf(&[
                        "sum",
                        "count",
                        "count_distinct",
                        "count_distinct_approx",
                        "min",
                        "max",
                        "avg",
                    ]),
                ),
                optional("expr", name()),
                required(
                    "additivity",
                    Shape::OneOf(&["additive", "semi_additive", "non_additive"]),
                ),
                optional("filters", list_of_some(filter("field"))),
                optional("unit", Shape::Text),
                optional("description", Shape::Text),
            ])),
        ),
        optional(
            "joins",
            list(Shape::Object(vec![
                required("to", name()),
                required(
                    "relationship",
                    Shape::OneOf(&["many_to_one", "one_to_one", "one_to_many"]),
                ),
                required(
                    "on",
                    list_of_some(Shape::Object(vec![
                        required("field", name()),
                        required("to_field", name()),
                    ])),
                ),
            ])),
        ),
        optional("mandatory_filters", list_of_some(filter("field"))),
        optional(
            "limits",
            Shape::Object(vec![
                optional("max_rows", Shape::Integer { min: Some(1) }),
                optional("time_range_required", Shape::Boolean),
            ]),
        ),
        optional("owner", Shape::Text),
    ]);
    Shape::Object(fields)
}

fn view() -> Shape {
    let mut fields = head();
    fields.extend([
        optional("name", Shape::Text),
        optional("description", Shape::Text),
        required("root", name()),
        required(
            "paths",
            list_of_some(Shape::Object(vec![
                required("path", Shape::Format(Format::Path)),
                optional("measures", list_of_some(name())),
                optional(
                    "fields",
                    list_of_some(Shape::Either(vec![
                        name(),
                        Shape::Object(vec![
                            required("name", name()),
                            required("dimension", name()),
                        ]),
                    ])),
                ),
            ])),
        ),
        optional("owner", Shape::Text),
    ]);
    Shape::Object(fields)
}

fn baseline() -> Shape {
    let mut fields = head();
    fields.extend([
        required("metric", name()),
        required("source", Shape::Text),
        optional("description", Shape::Text),
        required(
            "rows",
            list_of_some(Shape::Object(vec![
                required(
                    "period",
                    Shape::Object(vec![
                        required("from", Shape::Format(Format::Date)),
                        required("to", Shape::Format(Format::Date)),
                    ]),
                ),
                optional("where", Shape::Map(Box::new(Shape::Text))),
                required("value", Shape::Number { min: None }),
            ])),
        ),
    ]);
    Shape::Object(fields)
}

fn business_metric() -> Shape {
    let mut fields = head();
    fields.extend([
        required("name", Shape::Text),
        required("definition", Shape::Text),
        optional("formula", Shape::Text),
        optional("unit", Shape::Text),
        optional("precision", Shape::Integer { min: Some(0) }),
        required("owner", Shape::Text),
        optional("synonyms", list_of_some(Shape::Text)),
    ]);
    Shape::Object(fields)
}

fn input_keys() -> Vec<Field> {
    vec![
        required("name", name()),
        optional("alias", name()),
        optional("filter", list_of_some(filter("member"))),
        optional("offset_window", Shape::Format(Format::Duration)),
    ]
}

fn input() -> Shape {
    Shape::Either(vec![name(), Shape::Object(input_keys())])
}

/// An input of a calculation, which may count as zero where it has no
/// value. It is a key only where there is a calculation for the zero to
/// keep, and never of a denominator: a ratio over nothing has no value.
fn input_of_a_calculation() -> Shape {
    let mut keys = input_keys();
    keys.push(optional("fill_nulls_with", Shape::Zero));
    Shape::Either(vec![name(), Shape::Object(keys)])
}

fn technical_metric() -> Shape {
    let mut common = head();
    common.extend([
        required(
            "implements",
            Shape::Object(vec![
                required("metric", name()),
                required("version", version()),
            ]),
        ),
        optional("label", Shape::Text),
        optional("description", Shape::Text),
        required("view", name()),
        required("agg_time_dimension", name()),
        required(
            "profile",
            Shape::Object(vec![
                required("grain", Shape::OneOf(&["detail", "aggregated"])),
                required(
                    "freshness",
                    Shape::OneOf(&["realtime", "intraday", "daily"]),
                ),
                required("exactness", Shape::OneOf(&["exact", "approximate"])),
                optional("tolerance", Shape::Number { min: Some(0.0) }),
                required(
                    "role",
                    Shape::OneOf(&["primary", "alternative", "deprecated"]),
                ),
            ]),
        ),
        optional(
            "coverage",
            Shape::Object(vec![
                optional("from", Shape::Format(Format::Date)),
                optional("to", Shape::Format(Format::Date)),
                optional("scope", Shape::Map(Box::new(list_of_some(Shape::Text)))),
            ]),
        ),
        optional("priority", Shape::Integer { min: None }),
        optional(
            "baseline",
            Shape::Object(vec![
                required("source", name()),
                required("tolerance", Shape::Number { min: Some(0.0) }),
            ]),
        ),
        optional("deviation", Shape::Text),
        optional("owner", Shape::Text),
    ]);
    Shape::Tagged {
        tag: "type",
        common,
        cases: vec![
            ("simple", vec![required("input", input())]),
            (
                "ratio",
                vec![
                    required("numerator", input_of_a_calculation()),
                    required("denominator", input()),
                ],
            ),
            (
                "derived",
                vec![
                    required("expr", Shape::Text),
                    required("inputs", list_of_some(input_of_a_calculation())),
                ],
            ),
            (
                "cumulative",
                vec![
                    required("input", input()),
                    optional("window", Shape::Format(Format::Duration)),
                    optional(
                        "grain_to_date",
                        Shape::OneOf(&["week", "month", "quarter", "year"]),
                    ),
                ],
            ),
        ],
    }
}

pub(crate) fn shape(kind: AssetKind) -> Shape {
    match kind {
        AssetKind::Dimension => dimension(),
        AssetKind::Dataset => dataset(),
        AssetKind::View => view(),
        AssetKind::BusinessMetric => business_metric(),
        AssetKind::Baseline => baseline(),
        AssetKind::TechnicalMetric => technical_metric(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use serde_json::Value;

    use super::shape;
    use crate::asset::AssetKind;
    use crate::shape::{Field, Shape};

    fn stated(shape: &Shape, at: &str, out: &mut BTreeSet<String>) {
        let fields = |fields: &[Field], out: &mut BTreeSet<String>| {
            for field in fields {
                let at = format!("{at}/{}", field.name);
                out.insert(at.clone());
                stated(&field.shape, &at, out);
            }
        };
        match shape {
            Shape::List { of, .. } | Shape::Map(of) => stated(of, &format!("{at}/*"), out),
            Shape::Object(own) => fields(own, out),
            Shape::Either(alternatives) => {
                for alternative in alternatives {
                    stated(alternative, at, out);
                }
            }
            Shape::Tagged { tag, common, cases } => {
                out.insert(format!("{at}/{tag}"));
                fields(common, out);
                for (_, own) in cases {
                    fields(own, out);
                }
            }
            _ => {}
        }
    }

    fn written(value: &Value, shape: &Shape, at: &str, out: &mut BTreeSet<String>) {
        let fields = |fields: Vec<&Field>, out: &mut BTreeSet<String>| {
            for field in fields {
                if let Some(entry) = value.get(field.name) {
                    let at = format!("{at}/{}", field.name);
                    out.insert(at.clone());
                    written(entry, &field.shape, &at, out);
                }
            }
        };
        match (shape, value) {
            (Shape::List { of, .. }, Value::Array(items)) => {
                for item in items {
                    written(item, of, &format!("{at}/*"), out);
                }
            }
            (Shape::Map(of), Value::Object(entries)) => {
                for entry in entries.values() {
                    written(entry, of, &format!("{at}/*"), out);
                }
            }
            (Shape::Object(own), Value::Object(_)) => fields(own.iter().collect(), out),
            (Shape::Either(alternatives), _) => {
                for alternative in alternatives {
                    written(value, alternative, at, out);
                }
            }
            (Shape::Tagged { tag, common, cases }, Value::Object(entries)) => {
                if entries.contains_key(*tag) {
                    out.insert(format!("{at}/{tag}"));
                }
                fields(common.iter().collect(), out);
                for (_, own) in cases {
                    fields(own.iter().collect(), out);
                }
            }
            _ => {}
        }
    }

    // scenario: P1-META-013
    #[test]
    fn every_key_the_meta_model_states_is_read_into_the_types() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
        for kind in AssetKind::ALL {
            let shape = shape(kind);
            let mut expected = BTreeSet::new();
            stated(&shape, "", &mut expected);
            let mut seen = BTreeSet::new();
            let mut files: Vec<_> = std::fs::read_dir(assets.join(kind.directory()))
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect();
            files.sort();
            assert!(!files.is_empty());
            for file in files {
                let text = std::fs::read_to_string(&file).unwrap();
                // Loading reads every key the document has into the types; a
                // key the types do not know would be reported as `internal`.
                if let Err(issues) = crate::load(kind, &text) {
                    panic!("{}: {issues:?}", file.display());
                }
                let document: Value = serde_norway::from_str(&text).unwrap();
                written(&document, &shape, "", &mut seen);
            }
            let unread: Vec<_> = expected.difference(&seen).collect();
            assert!(
                unread.is_empty(),
                "no example of {kind:?} writes {unread:?}, so nothing shows the types read them"
            );
        }
    }
}
