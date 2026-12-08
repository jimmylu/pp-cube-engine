//! The five kinds of asset as types. A value of one of these has passed the
//! check of its structure; nothing here is checked against another asset.

use std::collections::BTreeMap;

use pp_cube_model::Operator;
use serde::{Deserialize, Serialize};

use crate::expr::{self, Expr};
use crate::format;

/// The kinds of asset, in the order they refer to one another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AssetKind {
    Dimension,
    Dataset,
    View,
    BusinessMetric,
    /// Expected values of a business metric; evidence, not a definition.
    Baseline,
    TechnicalMetric,
}

impl AssetKind {
    pub const ALL: [AssetKind; 6] = [
        AssetKind::Dimension,
        AssetKind::Dataset,
        AssetKind::View,
        AssetKind::BusinessMetric,
        AssetKind::Baseline,
        AssetKind::TechnicalMetric,
    ];

    /// The directory of the asset repository that holds this kind.
    pub fn directory(self) -> &'static str {
        match self {
            AssetKind::Dimension => "dimensions",
            AssetKind::Dataset => "datasets",
            AssetKind::View => "views",
            AssetKind::BusinessMetric => "metrics",
            AssetKind::Baseline => "baselines",
            AssetKind::TechnicalMetric => "technical-metrics",
        }
    }

    pub fn from_directory(directory: &str) -> Option<AssetKind> {
        AssetKind::ALL
            .into_iter()
            .find(|kind| kind.directory() == directory)
    }
}

// An asset is loaded once and kept in a catalogue; there are few, and a
// technical metric behind a pointer would buy nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Asset {
    Dimension(Dimension),
    Dataset(Dataset),
    View(AnalysisView),
    BusinessMetric(BusinessMetric),
    Baseline(Baseline),
    TechnicalMetric(TechnicalMetric),
}

impl Asset {
    pub fn kind(&self) -> AssetKind {
        match self {
            Asset::Dimension(_) => AssetKind::Dimension,
            Asset::Dataset(_) => AssetKind::Dataset,
            Asset::View(_) => AssetKind::View,
            Asset::BusinessMetric(_) => AssetKind::BusinessMetric,
            Asset::Baseline(_) => AssetKind::Baseline,
            Asset::TechnicalMetric(_) => AssetKind::TechnicalMetric,
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Asset::Dimension(asset) => &asset.id,
            Asset::Dataset(asset) => &asset.id,
            Asset::View(asset) => &asset.id,
            Asset::BusinessMetric(asset) => &asset.id,
            Asset::Baseline(asset) => &asset.id,
            Asset::TechnicalMetric(asset) => &asset.id,
        }
    }

    pub fn version(&self) -> u32 {
        match self {
            Asset::Dimension(asset) => asset.version,
            Asset::Dataset(asset) => asset.version,
            Asset::View(asset) => asset.version,
            Asset::BusinessMetric(asset) => asset.version,
            Asset::Baseline(asset) => asset.version,
            Asset::TechnicalMetric(asset) => asset.version,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataType {
    String,
    Number,
    Boolean,
    Time,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DimensionKind {
    /// A closed or governed set of values, such as a line of business.
    Categorical,
    /// A thing with an identity, such as a policy.
    Entity,
    Time,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    pub id: String,
    pub version: u32,
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub kind: DimensionKind,
    pub data_type: DataType,
    /// The values, when the dimension lists them itself.
    #[serde(default)]
    pub values: Vec<DimensionValue>,
    /// Where the values are governed, when it does not.
    pub master_data: Option<String>,
    #[serde(default)]
    pub attributes: Vec<Attribute>,
    /// The dimension one level up in a hierarchy.
    pub parent: Option<String>,
    pub owner: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DimensionValue {
    pub value: String,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attribute {
    pub name: String,
    pub data_type: DataType,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dataset {
    pub id: String,
    pub version: u32,
    pub name: String,
    pub description: Option<String>,
    pub data_source: String,
    pub table: String,
    /// The fields that identify one row.
    pub grain: Vec<String>,
    pub fields: Vec<DatasetField>,
    #[serde(default)]
    pub measures: Vec<Measure>,
    #[serde(default)]
    pub joins: Vec<Join>,
    /// Filters every query on the dataset carries.
    #[serde(default)]
    pub mandatory_filters: Vec<FieldFilter>,
    pub limits: Option<Limits>,
    pub owner: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatasetField {
    pub name: String,
    /// A row-level expression over the columns of the table, each written
    /// `{CUBE}.column`; the column of the field's name when absent.
    pub expr: Option<String>,
    #[serde(rename = "type")]
    pub data_type: DataType,
    /// The dimension the field stands for.
    pub dimension: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aggregation {
    Sum,
    Count,
    CountDistinct,
    CountDistinctApprox,
    Min,
    Max,
    Avg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Additivity {
    /// Can be summed over every dimension.
    Additive,
    /// Can be summed over some dimensions and not over time, as a balance.
    SemiAdditive,
    /// Cannot be summed, as a distinct count.
    NonAdditive,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    pub name: String,
    pub agg: Aggregation,
    /// The field that is aggregated; absent for a count of rows.
    pub expr: Option<String>,
    pub additivity: Additivity,
    /// The filters the measure carries, as structure, so that they can be
    /// compared.
    #[serde(default)]
    pub filters: Vec<FieldFilter>,
    pub unit: Option<String>,
    pub description: Option<String>,
}

/// A condition on a field of the dataset it is written in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldFilter {
    pub field: String,
    pub operator: Operator,
    #[serde(default)]
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relationship {
    ManyToOne,
    OneToOne,
    OneToMany,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Join {
    /// The dataset joined to.
    pub to: String,
    pub relationship: Relationship,
    pub on: Vec<JoinKey>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JoinKey {
    pub field: String,
    pub to_field: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub max_rows: Option<u64>,
    pub time_range_required: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalysisView {
    pub id: String,
    pub version: u32,
    pub name: Option<String>,
    pub description: Option<String>,
    /// The dataset every path starts at.
    pub root: String,
    pub paths: Vec<ViewPath>,
    pub owner: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewPath {
    /// Datasets from the root, joined by `.`.
    pub path: String,
    #[serde(default)]
    pub measures: Vec<String>,
    #[serde(default)]
    pub fields: Vec<ViewField>,
}

impl ViewPath {
    /// The datasets of the path, root first.
    pub fn datasets(&self) -> impl Iterator<Item = &str> {
        self.path.split('.')
    }
}

/// A field a view takes in, and the dimension it stands for in this view
/// when that differs from what the dataset says.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "ViewFieldWire")]
pub struct ViewField {
    pub name: String,
    pub dimension: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ViewFieldWire {
    Name(String),
    Mapped { name: String, dimension: String },
}

impl From<ViewFieldWire> for ViewField {
    fn from(wire: ViewFieldWire) -> Self {
        match wire {
            ViewFieldWire::Name(name) => ViewField {
                name,
                dimension: None,
            },
            ViewFieldWire::Mapped { name, dimension } => ViewField {
                name,
                dimension: Some(dimension),
            },
        }
    }
}

/// A dictionary entry: what the business means, in words.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BusinessMetric {
    pub id: String,
    pub version: u32,
    pub name: String,
    pub definition: String,
    /// The formula in words. It is not parsed.
    pub formula: Option<String>,
    pub unit: Option<String>,
    pub precision: Option<u8>,
    pub owner: String,
    #[serde(default)]
    pub synonyms: Vec<String>,
}

/// One implementation of a business metric, on the measures of a view.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "TechnicalMetricWire")]
pub struct TechnicalMetric {
    pub id: String,
    pub version: u32,
    pub implements: Implements,
    pub label: Option<String>,
    pub description: Option<String>,
    pub view: String,
    pub calculation: Calculation,
    /// The time member of the view the metric is aggregated by.
    pub agg_time_dimension: String,
    pub profile: Profile,
    pub coverage: Coverage,
    pub priority: i64,
    pub baseline: Option<BaselineRef>,
    /// In what this implementation computes something else than the primary
    /// one, in the author's words. Stated exactly when it does.
    pub deviation: Option<String>,
    pub owner: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Implements {
    pub metric: String,
    pub version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Calculation {
    Simple {
        input: Input,
    },
    Ratio {
        numerator: Input,
        denominator: Input,
    },
    Derived {
        /// The expression as written.
        expr: String,
        /// The expression parsed; absent when it does not parse, which the
        /// check of the document reports.
        parsed: Option<Expr>,
        inputs: Vec<Input>,
    },
    Cumulative {
        input: Input,
        window: Option<Window>,
    },
}

impl Calculation {
    /// The word the document uses for this calculation.
    pub fn name(&self) -> &'static str {
        match self {
            Calculation::Simple { .. } => "simple",
            Calculation::Ratio { .. } => "ratio",
            Calculation::Derived { .. } => "derived",
            Calculation::Cumulative { .. } => "cumulative",
        }
    }

    /// The inputs, in the order of the document.
    pub fn inputs(&self) -> Vec<&Input> {
        match self {
            Calculation::Simple { input } | Calculation::Cumulative { input, .. } => vec![input],
            Calculation::Ratio {
                numerator,
                denominator,
            } => vec![numerator, denominator],
            Calculation::Derived { inputs, .. } => inputs.iter().collect(),
        }
    }
}

/// How far a cumulative metric accumulates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// Over a trailing length of time.
    Trailing(Duration),
    /// From the start of the current week, month, quarter or year.
    ToDate(TimeUnit),
}

/// A measure of the view, or another technical metric, as one operand.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "InputWire")]
pub struct Input {
    pub name: String,
    /// The name the expression uses; the input's name when absent.
    pub alias: Option<String>,
    pub filter: Vec<MemberFilter>,
    pub offset_window: Option<Duration>,
    /// Whether the input counts as zero where it has no value. The document
    /// says `fill_nulls_with: 0`; no other value can be written.
    pub fills_nulls: bool,
}

impl Input {
    /// The name an expression refers to this input by.
    pub fn alias(&self) -> &str {
        self.alias.as_deref().unwrap_or(&self.name)
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum InputWire {
    Name(String),
    Full {
        name: String,
        alias: Option<String>,
        #[serde(default)]
        filter: Vec<MemberFilter>,
        offset_window: Option<Duration>,
        fill_nulls_with: Option<serde_json::Number>,
    },
}

impl From<InputWire> for Input {
    fn from(wire: InputWire) -> Self {
        match wire {
            InputWire::Name(name) => Input {
                name,
                alias: None,
                filter: Vec::new(),
                offset_window: None,
                fills_nulls: false,
            },
            InputWire::Full {
                name,
                alias,
                filter,
                offset_window,
                fill_nulls_with,
            } => Input {
                name,
                alias,
                filter,
                offset_window,
                fills_nulls: fill_nulls_with.is_some(),
            },
        }
    }
}

/// A condition on a member of the view.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberFilter {
    pub member: String,
    pub operator: Operator,
    #[serde(default)]
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeUnit {
    Day,
    Week,
    Month,
    Quarter,
    Year,
}

/// A length of time, written `1 year` or `7 days`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Duration {
    pub count: u32,
    pub unit: TimeUnit,
}

impl TryFrom<String> for Duration {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let (count, unit) =
            format::duration(&text).ok_or_else(|| format!("`{text}` is not a length of time"))?;
        let unit = match unit {
            "day" => TimeUnit::Day,
            "week" => TimeUnit::Week,
            "month" => TimeUnit::Month,
            "quarter" => TimeUnit::Quarter,
            _ => TimeUnit::Year,
        };
        Ok(Duration { count, unit })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DataGrain {
    Detail,
    Aggregated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Freshness {
    Realtime,
    Intraday,
    Daily,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Exactness {
    Exact,
    Approximate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Primary,
    Alternative,
    Deprecated,
}

/// Where the data of an implementation is, how fresh, how exact and how
/// fine. It never says what is measured.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub grain: DataGrain,
    pub freshness: Freshness,
    pub exactness: Exactness,
    /// How far an approximate implementation may be off, as a fraction.
    pub tolerance: Option<f64>,
    pub role: Role,
}

/// The period and the values an implementation holds data for.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub from: Option<String>,
    pub to: Option<String>,
    /// For a dimension, the values covered.
    #[serde(default)]
    pub scope: BTreeMap<String, Vec<String>>,
}

/// What an implementation is reconciled with: a baseline, and how far from
/// it a value may be, as a fraction of the expected value.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaselineRef {
    /// The id of a baseline.
    pub source: String,
    pub tolerance: f64,
}

/// Expected values of one business metric, copied from an authority such as
/// a published report, each for a period and a slice. It defines nothing and
/// is not projected: it is what implementations are reconciled with.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    pub id: String,
    pub version: u32,
    /// The business metric the values are of.
    pub metric: String,
    /// Where the values were copied from, in words.
    pub source: String,
    pub description: Option<String>,
    pub rows: Vec<BaselineRow>,
}

/// One expected value.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaselineRow {
    pub period: Period,
    /// The slice: for a dimension, the one value it has. Empty for the whole.
    #[serde(default, rename = "where")]
    pub slice: BTreeMap<String, String>,
    pub value: f64,
}

/// The days from `from` to `to`, both included.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Period {
    pub from: String,
    pub to: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TechnicalMetricWire {
    id: String,
    version: u32,
    implements: Implements,
    label: Option<String>,
    description: Option<String>,
    view: String,
    #[serde(rename = "type")]
    calculation: String,
    input: Option<Input>,
    numerator: Option<Input>,
    denominator: Option<Input>,
    expr: Option<String>,
    inputs: Option<Vec<Input>>,
    window: Option<Duration>,
    grain_to_date: Option<TimeUnit>,
    agg_time_dimension: String,
    profile: Profile,
    #[serde(default)]
    coverage: Coverage,
    #[serde(default)]
    priority: i64,
    baseline: Option<BaselineRef>,
    deviation: Option<String>,
    owner: Option<String>,
}

impl TryFrom<TechnicalMetricWire> for TechnicalMetric {
    type Error = String;

    fn try_from(wire: TechnicalMetricWire) -> Result<Self, Self::Error> {
        let missing = |key: &str| format!("the key `{key}` is missing");
        let calculation = match wire.calculation.as_str() {
            "simple" => Calculation::Simple {
                input: wire.input.ok_or_else(|| missing("input"))?,
            },
            "ratio" => Calculation::Ratio {
                numerator: wire.numerator.ok_or_else(|| missing("numerator"))?,
                denominator: wire.denominator.ok_or_else(|| missing("denominator"))?,
            },
            "derived" => {
                let expr = wire.expr.ok_or_else(|| missing("expr"))?;
                Calculation::Derived {
                    parsed: expr::parse(&expr).ok(),
                    expr,
                    inputs: wire.inputs.ok_or_else(|| missing("inputs"))?,
                }
            }
            "cumulative" => Calculation::Cumulative {
                input: wire.input.ok_or_else(|| missing("input"))?,
                // Both at once is reported by the check of the document; the
                // trailing window is kept so that the value is complete.
                window: match (wire.window, wire.grain_to_date) {
                    (Some(window), _) => Some(Window::Trailing(window)),
                    (None, Some(grain)) => Some(Window::ToDate(grain)),
                    (None, None) => None,
                },
            },
            other => return Err(format!("`{other}` is not a type of technical metric")),
        };
        Ok(TechnicalMetric {
            id: wire.id,
            version: wire.version,
            implements: wire.implements,
            label: wire.label,
            description: wire.description,
            view: wire.view,
            calculation,
            agg_time_dimension: wire.agg_time_dimension,
            profile: wire.profile,
            coverage: wire.coverage,
            priority: wire.priority,
            baseline: wire.baseline,
            deviation: wire.deviation,
            owner: wire.owner,
        })
    }
}
