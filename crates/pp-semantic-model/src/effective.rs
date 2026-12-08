//! What a technical metric computes, expanded down to the measures of
//! datasets: its effective definition. Two ways of writing one calculation
//! expand to the same value, which is how implementations of one business
//! metric are compared.

use std::collections::BTreeSet;
use std::fmt;

use pp_cube_model::Operator;

use crate::asset::{Aggregation, Calculation, Duration, Input, TechnicalMetric, TimeUnit, Window};
use crate::catalogue::{Catalogue, ViewMembers};
use crate::expr::{Expr, Operation};

/// What a condition or a time member is about: a dimension, where the field
/// stands for one, so that two datasets can be compared; the field itself
/// where it stands for none.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    Dimension(String),
    Field { dataset: String, field: String },
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Subject::Dimension(id) => f.write_str(id),
            Subject::Field { dataset, field } => write!(f, "{dataset}.{field}"),
        }
    }
}

/// One condition on what an aggregate reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    pub subject: Subject,
    pub operator: Operator,
    /// For `equals` and `notEquals`, a set: in order and without repeats.
    pub values: Vec<String>,
}

fn operator_name(operator: Operator) -> String {
    serde_json::to_value(operator)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

impl Condition {
    fn new(subject: Subject, operator: Operator, values: &[String]) -> Self {
        let mut values = values.to_vec();
        if matches!(operator, Operator::Equals | Operator::NotEquals) {
            values.sort();
            values.dedup();
        }
        Condition {
            subject,
            operator,
            values,
        }
    }

    fn key(&self) -> (String, String, &[String]) {
        (
            self.subject.to_string(),
            operator_name(self.operator),
            &self.values,
        )
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.subject, operator_name(self.operator))?;
        if !self.values.is_empty() {
            write!(f, " {}", self.values.join(", "))?;
        }
        Ok(())
    }
}

/// One aggregate of a dataset, with everything that narrows or moves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operand {
    pub dataset: String,
    pub aggregation: Aggregation,
    /// The field aggregated; none for a count of rows.
    pub field: Option<String>,
    /// The conditions of the measure and of every input on the way to it, in
    /// one order and without repeats.
    pub filters: Vec<Condition>,
    /// Shifts in time, the innermost first.
    pub offsets: Vec<Duration>,
    pub window: Option<Window>,
}

fn aggregation_name(aggregation: Aggregation) -> &'static str {
    match aggregation {
        Aggregation::Sum => "sum",
        Aggregation::Count => "count",
        Aggregation::CountDistinct => "count_distinct",
        Aggregation::CountDistinctApprox => "count_distinct_approx",
        Aggregation::Min => "min",
        Aggregation::Max => "max",
        Aggregation::Avg => "avg",
    }
}

fn unit_name(unit: TimeUnit) -> &'static str {
    match unit {
        TimeUnit::Day => "day",
        TimeUnit::Week => "week",
        TimeUnit::Month => "month",
        TimeUnit::Quarter => "quarter",
        TimeUnit::Year => "year",
    }
}

fn duration_text(duration: Duration) -> String {
    format!("{} {}", duration.count, unit_name(duration.unit))
}

fn window_text(window: Window) -> String {
    match window {
        Window::Trailing(length) => format!("trailing {}", duration_text(length)),
        Window::ToDate(grain) => format!("{} to date", unit_name(grain)),
    }
}

impl Operand {
    /// The aggregate without what narrows or moves it: `sum(payments.amount)`.
    pub fn source(&self) -> String {
        match &self.field {
            Some(field) => format!(
                "{}({}.{field})",
                aggregation_name(self.aggregation),
                self.dataset
            ),
            None => format!("{}({})", aggregation_name(self.aggregation), self.dataset),
        }
    }

    fn sort(&mut self) {
        self.filters.sort_by(|a, b| a.key().cmp(&b.key()));
        self.filters.dedup();
    }
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.source())?;
        if !self.filters.is_empty() {
            let conditions: Vec<String> = self.filters.iter().map(ToString::to_string).collect();
            write!(f, "[{}]", conditions.join("; "))?;
        }
        for offset in &self.offsets {
            write!(f, " shifted {}", duration_text(*offset))?;
        }
        if let Some(window) = self.window {
            write!(f, " over {}", window_text(window))?;
        }
        Ok(())
    }
}

/// A calculation on aggregates of datasets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effective {
    Operand(Operand),
    Number(String),
    Negate(Box<Effective>),
    /// What is inside, or zero where it has no value.
    OrZero(Box<Effective>),
    Binary {
        operation: Operation,
        left: Box<Effective>,
        right: Box<Effective>,
    },
}

impl Effective {
    fn each_operand(&mut self, change: &mut dyn FnMut(&mut Operand) -> bool) -> bool {
        match self {
            Effective::Operand(operand) => change(operand),
            Effective::Number(_) => true,
            Effective::Negate(inner) | Effective::OrZero(inner) => inner.each_operand(change),
            Effective::Binary { left, right, .. } => {
                left.each_operand(change) && right.each_operand(change)
            }
        }
    }

    fn nested(&self) -> String {
        match self {
            Effective::Binary { .. } | Effective::OrZero(_) => format!("({self})"),
            other => other.to_string(),
        }
    }
}

impl fmt::Display for Effective {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Effective::Operand(operand) => operand.fmt(f),
            Effective::Number(number) => f.write_str(number),
            Effective::Negate(inner) => write!(f, "-{}", inner.nested()),
            Effective::OrZero(inner) => write!(f, "{} or 0", inner.nested()),
            Effective::Binary {
                operation,
                left,
                right,
            } => {
                let sign = match operation {
                    Operation::Add => "+",
                    Operation::Subtract => "-",
                    Operation::Multiply => "*",
                    Operation::Divide => "/",
                };
                write!(f, "{} {sign} {}", left.nested(), right.nested())
            }
        }
    }
}

/// What a technical metric computes, said without its own names: the
/// calculation on aggregates of datasets, and what time it is counted by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveDefinition {
    pub expr: Effective,
    pub time: Subject,
}

impl fmt::Display for EffectiveDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} by {}", self.expr, self.time)
    }
}

/// In what two effective definitions differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifferenceKind {
    /// The calculation has another shape.
    Expression,
    /// Another aggregation or another field of the same dataset.
    Measure,
    /// A condition one has and the other has not.
    Filter,
    Offset,
    Window,
    /// One counts as zero where it has no value, and the other has none there.
    Fill,
    /// Counted by another time.
    Time,
    /// An aggregate of another dataset. Whether it is the same quantity
    /// cannot be told from the definitions: it is a difference of place, and
    /// reconciliation is what shows it.
    Source,
}

impl DifferenceKind {
    /// Whether the definitions say something different, as against saying
    /// the same of another place.
    pub fn is_logic(self) -> bool {
        self != DifferenceKind::Source
    }

    fn name(self) -> &'static str {
        match self {
            DifferenceKind::Expression => "expression",
            DifferenceKind::Measure => "measure",
            DifferenceKind::Filter => "filter",
            DifferenceKind::Offset => "offset",
            DifferenceKind::Window => "window",
            DifferenceKind::Fill => "fill",
            DifferenceKind::Time => "time",
            DifferenceKind::Source => "source",
        }
    }
}

/// One difference between an implementation and the primary one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub kind: DifferenceKind,
    /// What the primary implementation has there; `none` when it has nothing.
    pub primary: String,
    /// What this implementation has.
    pub this: String,
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: `{}` where the primary has `{}`",
            self.kind.name(),
            self.this,
            self.primary
        )
    }
}

const NONE: &str = "none";

fn compare_operands(primary: &Operand, this: &Operand, out: &mut Vec<Difference>) {
    let mut add = |kind, primary: String, this: String| {
        out.push(Difference {
            kind,
            primary,
            this,
        });
    };
    if primary.dataset != this.dataset {
        add(DifferenceKind::Source, primary.source(), this.source());
    } else if (primary.aggregation, &primary.field) != (this.aggregation, &this.field) {
        add(DifferenceKind::Measure, primary.source(), this.source());
    }
    for condition in &primary.filters {
        if !this.filters.contains(condition) {
            add(
                DifferenceKind::Filter,
                format!("{condition} on {}", primary.source()),
                NONE.to_owned(),
            );
        }
    }
    for condition in &this.filters {
        if !primary.filters.contains(condition) {
            add(
                DifferenceKind::Filter,
                NONE.to_owned(),
                format!("{condition} on {}", this.source()),
            );
        }
    }
    let offsets = |operand: &Operand| {
        if operand.offsets.is_empty() {
            NONE.to_owned()
        } else {
            let texts: Vec<String> = operand.offsets.iter().map(|o| duration_text(*o)).collect();
            format!("{} on {}", texts.join(" and "), operand.source())
        }
    };
    if primary.offsets != this.offsets {
        add(DifferenceKind::Offset, offsets(primary), offsets(this));
    }
    let window = |operand: &Operand| {
        operand.window.map_or(NONE.to_owned(), |window| {
            format!("{} on {}", window_text(window), operand.source())
        })
    };
    if primary.window != this.window {
        add(DifferenceKind::Window, window(primary), window(this));
    }
}

fn compare_exprs(primary: &Effective, this: &Effective, out: &mut Vec<Difference>) {
    match (primary, this) {
        (Effective::Operand(a), Effective::Operand(b)) => compare_operands(a, b, out),
        (Effective::Number(a), Effective::Number(b)) if a == b => {}
        (Effective::Negate(a), Effective::Negate(b))
        | (Effective::OrZero(a), Effective::OrZero(b)) => compare_exprs(a, b, out),
        // One of the two counts as zero here: that is one difference, and
        // what is counted is compared as it would be without it.
        (Effective::OrZero(a), b) => {
            out.push(Difference {
                kind: DifferenceKind::Fill,
                primary: format!("0 where {} has no value", a.nested()),
                this: NONE.to_owned(),
            });
            compare_exprs(a, b, out);
        }
        (a, Effective::OrZero(b)) => {
            out.push(Difference {
                kind: DifferenceKind::Fill,
                primary: NONE.to_owned(),
                this: format!("0 where {} has no value", b.nested()),
            });
            compare_exprs(a, b, out);
        }
        (
            Effective::Binary {
                operation: a,
                left: a_left,
                right: a_right,
            },
            Effective::Binary {
                operation: b,
                left: b_left,
                right: b_right,
            },
        ) if a == b => {
            compare_exprs(a_left, b_left, out);
            compare_exprs(a_right, b_right, out);
        }
        _ => out.push(Difference {
            kind: DifferenceKind::Expression,
            primary: primary.to_string(),
            this: this.to_string(),
        }),
    }
}

impl EffectiveDefinition {
    /// In what `self` differs from `primary`, in the order of the
    /// calculation. Two calculations are compared part by part as written:
    /// `a + b` and `b + a` differ.
    pub fn differences_from(&self, primary: &EffectiveDefinition) -> Vec<Difference> {
        let mut out = Vec::new();
        compare_exprs(&primary.expr, &self.expr, &mut out);
        if primary.time != self.time {
            out.push(Difference {
                kind: DifferenceKind::Time,
                primary: primary.time.to_string(),
                this: self.time.to_string(),
            });
        }
        out
    }
}

impl Catalogue {
    /// What a field of a dataset is about, as the view sees it.
    fn subject(&self, dataset: &str, field: &str, members: &ViewMembers<'_>) -> Subject {
        let through_view = members
            .fields
            .values()
            .find(|member| member.dataset.id == dataset && member.field.name == field)
            .map(|member| member.dimension);
        let dimension = through_view.unwrap_or_else(|| {
            self.dataset(dataset)
                .and_then(|found| found.fields.iter().find(|known| known.name == field))
                .and_then(|known| known.dimension.as_deref())
        });
        match dimension {
            Some(id) => Subject::Dimension(id.to_owned()),
            None => Subject::Field {
                dataset: dataset.to_owned(),
                field: field.to_owned(),
            },
        }
    }

    fn effective_input(
        &self,
        input: &Input,
        members: &ViewMembers<'_>,
        path: &mut BTreeSet<String>,
    ) -> Option<Effective> {
        let mut expr = if let Some(found) = members.measures.get(input.name.as_str()) {
            let mut operand = Operand {
                dataset: found.dataset.id.clone(),
                aggregation: found.measure.agg,
                field: found.measure.expr.clone(),
                filters: found
                    .measure
                    .filters
                    .iter()
                    .map(|filter| {
                        Condition::new(
                            self.subject(&found.dataset.id, &filter.field, members),
                            filter.operator,
                            &filter.values,
                        )
                    })
                    .collect(),
                offsets: Vec::new(),
                window: None,
            };
            operand.sort();
            Effective::Operand(operand)
        } else {
            let built_on = self.technical_metric(&input.name)?;
            self.effective_expr(built_on, path)?
        };
        // What is stated on the input holds for every aggregate under it.
        let mut conditions = Vec::new();
        for filter in &input.filter {
            let member = members.fields.get(filter.member.as_str())?;
            let subject = match member.dimension {
                Some(id) => Subject::Dimension(id.to_owned()),
                None => Subject::Field {
                    dataset: member.dataset.id.clone(),
                    field: member.field.name.clone(),
                },
            };
            conditions.push(Condition::new(subject, filter.operator, &filter.values));
        }
        expr.each_operand(&mut |operand| {
            operand.filters.extend(conditions.iter().cloned());
            operand.sort();
            operand.offsets.extend(input.offset_window);
            true
        });
        if input.fills_nulls {
            expr = Effective::OrZero(Box::new(expr));
        }
        Some(expr)
    }

    fn effective_expr(
        &self,
        metric: &TechnicalMetric,
        path: &mut BTreeSet<String>,
    ) -> Option<Effective> {
        // A metric built on itself has no expansion.
        if !path.insert(metric.id.clone()) {
            return None;
        }
        let view = self.view(&metric.view)?;
        let members = self.view_members(view);
        let expr = match &metric.calculation {
            Calculation::Simple { input } => self.effective_input(input, &members, path),
            Calculation::Ratio {
                numerator,
                denominator,
            } => Some(Effective::Binary {
                operation: Operation::Divide,
                left: Box::new(self.effective_input(numerator, &members, path)?),
                right: Box::new(self.effective_input(denominator, &members, path)?),
            }),
            Calculation::Derived { parsed, inputs, .. } => {
                let mut by_alias = Vec::new();
                for input in inputs {
                    by_alias.push((input.alias(), self.effective_input(input, &members, path)?));
                }
                substitute(parsed.as_ref()?, &by_alias)
            }
            Calculation::Cumulative { input, window } => {
                let mut expr = self.effective_input(input, &members, path)?;
                let window = (*window)?;
                // A window over what is already accumulated is not a calculation
                // this layer has.
                expr.each_operand(&mut |operand| operand.window.replace(window).is_none())
                    .then_some(expr)
            }
        };
        path.remove(&metric.id);
        expr
    }

    /// What `metric` computes, expanded to the measures of datasets. None
    /// when a name in it does not resolve, which the catalogue's check
    /// reports.
    pub fn effective_definition(&self, metric: &TechnicalMetric) -> Option<EffectiveDefinition> {
        let view = self.view(&metric.view)?;
        let members = self.view_members(view);
        let time = members.fields.get(metric.agg_time_dimension.as_str())?;
        let time = match time.dimension {
            Some(id) => Subject::Dimension(id.to_owned()),
            None => Subject::Field {
                dataset: time.dataset.id.clone(),
                field: time.field.name.clone(),
            },
        };
        let expr = self.effective_expr(metric, &mut BTreeSet::new())?;
        Some(EffectiveDefinition { expr, time })
    }
}

fn substitute(expr: &Expr, by_alias: &[(&str, Effective)]) -> Option<Effective> {
    Some(match expr {
        Expr::Number(number) => Effective::Number(number.clone()),
        Expr::Name(name) => by_alias
            .iter()
            .find(|(alias, _)| alias == name)
            .map(|(_, expr)| expr.clone())?,
        Expr::Negate(inner) => Effective::Negate(Box::new(substitute(inner, by_alias)?)),
        Expr::Binary {
            operation,
            left,
            right,
        } => Effective::Binary {
            operation: *operation,
            left: Box::new(substitute(left, by_alias)?),
            right: Box::new(substitute(right, by_alias)?),
        },
    })
}
