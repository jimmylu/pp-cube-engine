//! The meta-model of the semantic layer.
//!
//! Five kinds of asset, one document each: a dimension, a logical dataset, an
//! analysis view, a business metric and a technical metric. The structure of
//! each kind is stated once, in `kinds`, and two things are derived from that
//! statement: the check a document must pass, and the JSON Schema given to
//! forms and to models. They cannot disagree.
//!
//! This is the first tier of validation: what one document can show by
//! itself. Whether a name in it resolves to another asset is the second tier
//! and is not here.

mod asset;
mod expr;
mod format;
mod kinds;
mod load;
mod rules;
mod shape;

pub use asset::{
    Additivity, Aggregation, AnalysisView, Asset, AssetKind, Attribute, Baseline, BusinessMetric,
    Calculation, Coverage, DataGrain, DataType, Dataset, DatasetField, Dimension, DimensionKind,
    DimensionValue, Duration, Exactness, FieldFilter, Freshness, Implements, Input, Join, JoinKey,
    Limits, Measure, MemberFilter, Profile, Relationship, Role, TechnicalMetric, TimeUnit,
    ViewField, ViewPath, Window,
};
pub use expr::{parse as parse_expr, Expr, ExprError, Operation};
pub use load::{json_schema, load, load_value, Issue};
