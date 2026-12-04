//! The meta-model of the semantic layer.
//!
//! Five kinds of asset, one document each: a dimension, a logical dataset, an
//! analysis view, a business metric and a technical metric; and a sixth kind
//! of document that defines nothing, a baseline of expected values. The structure of
//! each kind is stated once, in `kinds`, and two things are derived from that
//! statement: the check a document must pass, and the JSON Schema given to
//! forms and to models. They cannot disagree.
//!
//! Loading a document is the first tier of validation: what one document can
//! show by itself. A `Catalogue` of loaded assets is the second: whether the
//! names in them resolve, and the rules that hold between assets.

mod asset;
mod catalogue;
mod effective;
mod expr;
mod format;
mod kinds;
mod load;
mod rules;
mod shape;

pub use asset::{
    Additivity, Aggregation, AnalysisView, Asset, AssetKind, Attribute, Baseline, BaselineRef,
    BaselineRow, BusinessMetric, Calculation, Coverage, DataGrain, DataType, Dataset, DatasetField,
    Dimension, DimensionKind, DimensionValue, Duration, Exactness, FieldFilter, Freshness,
    Implements, Input, Join, JoinKey, Limits, Measure, MemberFilter, Period, Profile, Relationship,
    Role, TechnicalMetric, TimeUnit, ViewField, ViewPath, Window,
};
pub use catalogue::{Catalogue, Finding, ViewMeasure, ViewMember, ViewMembers};
pub use effective::{
    Condition, Difference, DifferenceKind, Effective, EffectiveDefinition, Operand, Subject,
};
pub use expr::{parse as parse_expr, Expr, ExprError, Operation};
pub use load::{json_schema, load, load_value, Issue};
