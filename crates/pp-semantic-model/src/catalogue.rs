//! Assets together. A catalogue holds one asset for each kind and id, and its
//! check is the second tier of validation: what cannot be judged from one
//! document, because it is about a name that another asset has to have.
//!
//! Nothing here reads a file or an engine.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::asset::{
    Additivity, AnalysisView, Asset, AssetKind, Baseline, BusinessMetric, Calculation, Coverage,
    DataType, Dataset, DatasetField, Dimension, Input, Measure, Role, TechnicalMetric,
};
use crate::load::Issue;

/// One thing wrong with an asset of a catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: AssetKind,
    pub id: String,
    pub issue: Issue,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{} {}", self.kind.directory(), self.id, self.issue)
    }
}

/// A measure a view offers, and where it comes from.
#[derive(Debug, Clone, Copy)]
pub struct ViewMeasure<'a> {
    /// The path of the view that takes it in.
    pub path: &'a str,
    pub dataset: &'a Dataset,
    pub measure: &'a Measure,
}

/// A field a view offers, and where it comes from.
#[derive(Debug, Clone, Copy)]
pub struct ViewMember<'a> {
    pub path: &'a str,
    pub dataset: &'a Dataset,
    pub field: &'a DatasetField,
    /// The dimension the field stands for in this view: what the view says,
    /// or else what the dataset says.
    pub dimension: Option<&'a str>,
}

/// What a view offers, by member name. Only what resolves is here.
#[derive(Debug, Clone, Default)]
pub struct ViewMembers<'a> {
    pub measures: BTreeMap<&'a str, ViewMeasure<'a>>,
    pub fields: BTreeMap<&'a str, ViewMember<'a>>,
}

#[derive(Debug, Clone, Default)]
pub struct Catalogue {
    dimensions: BTreeMap<String, Dimension>,
    datasets: BTreeMap<String, Dataset>,
    views: BTreeMap<String, AnalysisView>,
    business_metrics: BTreeMap<String, BusinessMetric>,
    baselines: BTreeMap<String, Baseline>,
    technical_metrics: BTreeMap<String, TechnicalMetric>,
    /// Assets given a second time under a kind and id already taken.
    repeated: Vec<(AssetKind, String)>,
}

fn keep<T>(
    assets: &mut BTreeMap<String, T>,
    repeated: &mut Vec<(AssetKind, String)>,
    kind: AssetKind,
    id: &str,
    asset: T,
) {
    if assets.contains_key(id) {
        repeated.push((kind, id.to_owned()));
    } else {
        assets.insert(id.to_owned(), asset);
    }
}

impl Catalogue {
    /// A catalogue of `assets`. Of two with one kind and id the first is
    /// kept and the other reported by `check`.
    pub fn new(assets: impl IntoIterator<Item = Asset>) -> Catalogue {
        let mut catalogue = Catalogue::default();
        for asset in assets {
            let (kind, id) = (asset.kind(), asset.id().to_owned());
            let repeated = &mut catalogue.repeated;
            match asset {
                Asset::Dimension(asset) => {
                    keep(&mut catalogue.dimensions, repeated, kind, &id, asset)
                }
                Asset::Dataset(asset) => keep(&mut catalogue.datasets, repeated, kind, &id, asset),
                Asset::View(asset) => keep(&mut catalogue.views, repeated, kind, &id, asset),
                Asset::BusinessMetric(asset) => {
                    keep(&mut catalogue.business_metrics, repeated, kind, &id, asset)
                }
                Asset::Baseline(asset) => {
                    keep(&mut catalogue.baselines, repeated, kind, &id, asset)
                }
                Asset::TechnicalMetric(asset) => {
                    keep(&mut catalogue.technical_metrics, repeated, kind, &id, asset)
                }
            }
        }
        catalogue
    }

    pub fn dimension(&self, id: &str) -> Option<&Dimension> {
        self.dimensions.get(id)
    }

    pub fn dataset(&self, id: &str) -> Option<&Dataset> {
        self.datasets.get(id)
    }

    pub fn view(&self, id: &str) -> Option<&AnalysisView> {
        self.views.get(id)
    }

    pub fn business_metric(&self, id: &str) -> Option<&BusinessMetric> {
        self.business_metrics.get(id)
    }

    pub fn baseline(&self, id: &str) -> Option<&Baseline> {
        self.baselines.get(id)
    }

    /// Every dimension, by id.
    pub fn dimensions(&self) -> impl Iterator<Item = &Dimension> {
        self.dimensions.values()
    }

    /// Every baseline, by id.
    pub fn baselines(&self) -> impl Iterator<Item = &Baseline> {
        self.baselines.values()
    }

    pub fn technical_metric(&self, id: &str) -> Option<&TechnicalMetric> {
        self.technical_metrics.get(id)
    }

    /// Every dataset, by id.
    pub fn datasets(&self) -> impl Iterator<Item = &Dataset> {
        self.datasets.values()
    }

    /// Every view, by id.
    pub fn views(&self) -> impl Iterator<Item = &AnalysisView> {
        self.views.values()
    }

    /// Every business metric, by id.
    pub fn business_metrics(&self) -> impl Iterator<Item = &BusinessMetric> {
        self.business_metrics.values()
    }

    /// Every technical metric, by id.
    pub fn technical_metrics(&self) -> impl Iterator<Item = &TechnicalMetric> {
        self.technical_metrics.values()
    }

    /// The technical metrics that implement the business metric `id`, by id.
    pub fn implementations(&self, id: &str) -> Vec<&TechnicalMetric> {
        self.technical_metrics
            .values()
            .filter(|metric| metric.implements.metric == id)
            .collect()
    }

    /// The dataset a path of `view` ends at, when every step of it is a join
    /// that exists.
    fn end_of<'a>(&'a self, view: &AnalysisView, path: &str) -> Result<&'a Dataset, String> {
        let mut steps = path.split('.');
        let first = steps.next().unwrap_or_default();
        if first != view.root {
            return Err(format!("The path does not start at `{}`", view.root));
        }
        let mut at = self
            .dataset(first)
            .ok_or_else(|| format!("`{first}` is not a dataset"))?;
        for step in steps {
            if !at.joins.iter().any(|join| join.to == step) {
                return Err(format!("`{}` has no join to `{step}`", at.id));
            }
            at = self
                .dataset(step)
                .ok_or_else(|| format!("`{step}` is not a dataset"))?;
        }
        Ok(at)
    }

    /// The measures and fields `view` offers.
    pub fn view_members<'a>(&'a self, view: &'a AnalysisView) -> ViewMembers<'a> {
        let mut members = ViewMembers::default();
        for path in &view.paths {
            let Ok(dataset) = self.end_of(view, &path.path) else {
                continue;
            };
            for name in &path.measures {
                if let Some(measure) = dataset
                    .measures
                    .iter()
                    .find(|measure| &measure.name == name)
                {
                    members.measures.entry(name).or_insert(ViewMeasure {
                        path: &path.path,
                        dataset,
                        measure,
                    });
                }
            }
            for taken in &path.fields {
                if let Some(field) = dataset.fields.iter().find(|field| field.name == taken.name) {
                    members.fields.entry(&taken.name).or_insert(ViewMember {
                        path: &path.path,
                        dataset,
                        field,
                        dimension: taken.dimension.as_deref().or(field.dimension.as_deref()),
                    });
                }
            }
        }
        members
    }

    /// Everything wrong with the assets taken together, in the order of
    /// kind, id and place. An empty result is the second tier passed.
    pub fn check(&self) -> Vec<Finding> {
        let mut report = Report::default();
        for (kind, id) in &self.repeated {
            report.at(*kind, id).add(
                "",
                "repeated",
                format!("There are two assets `{id}` in `{}`", kind.directory()),
            );
        }
        self.check_dimensions(&mut report);
        self.check_datasets(&mut report);
        self.check_views(&mut report);
        self.check_business_metrics(&mut report);
        self.check_baselines(&mut report);
        self.check_technical_metrics(&mut report);
        self.check_implementations(&mut report);
        let mut findings = report.findings;
        findings.sort_by(|a, b| (a.kind, &a.id).cmp(&(b.kind, &b.id)));
        findings
    }

    fn check_dimensions(&self, report: &mut Report) {
        for dimension in self.dimensions.values() {
            let mut report = report.at(AssetKind::Dimension, &dimension.id);
            let Some(parent) = &dimension.parent else {
                continue;
            };
            if self.dimension(parent).is_none() {
                report.add(
                    "/parent",
                    "unresolved",
                    format!("`{parent}` is not a dimension"),
                );
                continue;
            }
            // Following parents must end, not come back.
            let mut seen = BTreeSet::from([dimension.id.as_str()]);
            let mut at = Some(parent.as_str());
            while let Some(id) = at {
                if !seen.insert(id) {
                    if id == dimension.id {
                        report.add(
                            "/parent",
                            "cycle",
                            "Following the parents of this dimension leads back to it",
                        );
                    }
                    break;
                }
                at = self.dimension(id).and_then(|next| next.parent.as_deref());
            }
        }
    }

    fn check_field_dimension(
        &self,
        report: &mut Scoped<'_>,
        path: String,
        field: &DatasetField,
        dimension: &str,
    ) {
        match self.dimension(dimension) {
            None => report.add(
                path,
                "unresolved",
                format!("`{dimension}` is not a dimension"),
            ),
            Some(found) if found.data_type != field.data_type => report.add(
                path,
                "type_mismatch",
                format!(
                    "The field `{}` is {} and the dimension `{dimension}` is {}",
                    field.name,
                    word(field.data_type),
                    word(found.data_type)
                ),
            ),
            Some(_) => {}
        }
    }

    fn check_datasets(&self, report: &mut Report) {
        for dataset in self.datasets.values() {
            let mut report = report.at(AssetKind::Dataset, &dataset.id);
            for (index, field) in dataset.fields.iter().enumerate() {
                if let Some(dimension) = &field.dimension {
                    self.check_field_dimension(
                        &mut report,
                        format!("/fields/{index}/dimension"),
                        field,
                        dimension,
                    );
                }
            }
            for (index, join) in dataset.joins.iter().enumerate() {
                let Some(target) = self.dataset(&join.to) else {
                    report.add(
                        format!("/joins/{index}/to"),
                        "unresolved",
                        format!("`{}` is not a dataset", join.to),
                    );
                    continue;
                };
                for (position, key) in join.on.iter().enumerate() {
                    let at = format!("/joins/{index}/on/{position}");
                    let Some(there) = target
                        .fields
                        .iter()
                        .find(|field| field.name == key.to_field)
                    else {
                        report.add(
                            format!("{at}/to_field"),
                            "unresolved",
                            format!("`{}` is not a field of `{}`", key.to_field, join.to),
                        );
                        continue;
                    };
                    let here = dataset.fields.iter().find(|field| field.name == key.field);
                    if let Some(here) = here.filter(|here| here.data_type != there.data_type) {
                        report.add(
                            at,
                            "type_mismatch",
                            format!(
                                "`{}` is {} and `{}.{}` is {}",
                                here.name,
                                word(here.data_type),
                                join.to,
                                there.name,
                                word(there.data_type)
                            ),
                        );
                    }
                }
            }
        }
    }

    fn check_views(&self, report: &mut Report) {
        for view in self.views.values() {
            let mut report = report.at(AssetKind::View, &view.id);
            if self.dataset(&view.root).is_none() {
                report.add(
                    "/root",
                    "unresolved",
                    format!("`{}` is not a dataset", view.root),
                );
                continue;
            }
            // The first field that stands for each dimension.
            let mut stands_for: BTreeMap<&str, &str> = BTreeMap::new();
            for (index, path) in view.paths.iter().enumerate() {
                let at = format!("/paths/{index}");
                let dataset = match self.end_of(view, &path.path) {
                    Ok(dataset) => dataset,
                    Err(reason) => {
                        // A path that does not start at the root is the first
                        // tier's to report.
                        if path.datasets().next() == Some(view.root.as_str()) {
                            let rule = if reason.contains("no join") {
                                "join"
                            } else {
                                "unresolved"
                            };
                            report.add(format!("{at}/path"), rule, reason);
                        }
                        continue;
                    }
                };
                for (position, name) in path.measures.iter().enumerate() {
                    if !dataset.measures.iter().any(|measure| &measure.name == name) {
                        report.add(
                            format!("{at}/measures/{position}"),
                            "unresolved",
                            format!("`{name}` is not a measure of `{}`", dataset.id),
                        );
                    }
                }
                for (position, taken) in path.fields.iter().enumerate() {
                    let at = format!("{at}/fields/{position}");
                    let Some(field) = dataset.fields.iter().find(|field| field.name == taken.name)
                    else {
                        report.add(
                            at,
                            "unresolved",
                            format!("`{}` is not a field of `{}`", taken.name, dataset.id),
                        );
                        continue;
                    };
                    if let Some(dimension) = &taken.dimension {
                        self.check_field_dimension(
                            &mut report,
                            format!("{at}/dimension"),
                            field,
                            dimension,
                        );
                    }
                    let dimension = taken.dimension.as_deref().or(field.dimension.as_deref());
                    if let Some(dimension) = dimension {
                        match stands_for.get(dimension) {
                            Some(first) => report.add(
                                at,
                                "dimension_twice",
                                format!(
                                    "`{}` and `{first}` both stand for the dimension `{dimension}`; a view reaches a dimension one way",
                                    taken.name
                                ),
                            ),
                            None => {
                                stands_for.insert(dimension, &taken.name);
                            }
                        }
                    }
                }
            }
        }
    }

    fn check_baselines(&self, report: &mut Report) {
        for baseline in self.baselines.values() {
            let mut report = report.at(AssetKind::Baseline, &baseline.id);
            if self.business_metric(&baseline.metric).is_none() {
                report.add(
                    "/metric",
                    "unresolved",
                    format!("`{}` is not a business metric", baseline.metric),
                );
            }
            for (index, row) in baseline.rows.iter().enumerate() {
                for (dimension, value) in &row.slice {
                    let at = format!("/rows/{index}/where/{dimension}");
                    match self.dimension(dimension) {
                        None => report.add(
                            at,
                            "unresolved",
                            format!("`{dimension}` is not a dimension"),
                        ),
                        Some(found) => {
                            let listed = found.values.iter().any(|known| &known.value == value);
                            if !found.values.is_empty() && !listed {
                                report.add(
                                    at,
                                    "scope",
                                    format!(
                                        "`{value}` is not a value of the dimension `{dimension}`"
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    fn check_business_metrics(&self, report: &mut Report) {
        // What each metric is called, lower case, and who is called so first.
        let mut called: BTreeMap<String, &str> = BTreeMap::new();
        for metric in self.business_metrics.values() {
            let mut report = report.at(AssetKind::BusinessMetric, &metric.id);
            let names = std::iter::once(("/name".to_owned(), &metric.name)).chain(
                metric
                    .synonyms
                    .iter()
                    .enumerate()
                    .map(|(index, synonym)| (format!("/synonyms/{index}"), synonym)),
            );
            for (path, name) in names {
                let key = name.trim().to_lowercase();
                match called.get(&key) {
                    Some(other) if *other != metric.id => report.add(
                        path,
                        "same_name",
                        format!("The metric `{other}` is also called `{}`", name.trim()),
                    ),
                    Some(_) => {}
                    None => {
                        called.insert(key, &metric.id);
                    }
                }
            }
        }
    }

    /// Whether following the technical metrics `from` is built on comes back
    /// to `target`.
    fn builds_on(&self, from: &TechnicalMetric, target: &str, seen: &mut BTreeSet<String>) -> bool {
        from.calculation.inputs().into_iter().any(|input| {
            if input.name == target {
                return true;
            }
            match self.technical_metric(&input.name) {
                Some(next) if seen.insert(next.id.clone()) => self.builds_on(next, target, seen),
                _ => false,
            }
        })
    }

    /// Whether an input can be summed over time: a measure says so itself, a
    /// technical metric of one input passes its input's answer on, and
    /// anything calculated cannot.
    fn additivity(
        &self,
        name: &str,
        members: &ViewMembers<'_>,
        seen: &mut BTreeSet<String>,
    ) -> Option<Additivity> {
        if let Some(found) = members.measures.get(name) {
            return Some(found.measure.additivity);
        }
        let metric = self.technical_metric(name)?;
        if !seen.insert(metric.id.clone()) {
            return None;
        }
        match &metric.calculation {
            Calculation::Simple { input } => self.additivity(&input.name, members, seen),
            _ => Some(Additivity::NonAdditive),
        }
    }

    fn check_technical_metrics(&self, report: &mut Report) {
        for metric in self.technical_metrics.values() {
            let mut report = report.at(AssetKind::TechnicalMetric, &metric.id);
            match self.business_metric(&metric.implements.metric) {
                None => report.add(
                    "/implements/metric",
                    "unresolved",
                    format!("`{}` is not a business metric", metric.implements.metric),
                ),
                Some(business) if business.version != metric.implements.version => report.add(
                    "/implements/version",
                    "version",
                    format!(
                        "This implements version {} of `{}`, which is at version {}; review it against the current definition",
                        metric.implements.version, business.id, business.version
                    ),
                ),
                Some(_) => {}
            }
            let Some(view) = self.view(&metric.view) else {
                report.add(
                    "/view",
                    "unresolved",
                    format!("`{}` is not a view", metric.view),
                );
                continue;
            };
            let members = self.view_members(view);
            if members.measures.contains_key(metric.id.as_str())
                || members.fields.contains_key(metric.id.as_str())
            {
                report.add(
                    "/id",
                    "ambiguous",
                    format!(
                        "The view `{}` already has a member named `{}`",
                        view.id, metric.id
                    ),
                );
            }
            for (at, input) in inputs_with_paths(&metric.calculation) {
                let measure = members.measures.contains_key(input.name.as_str());
                match (measure, self.technical_metric(&input.name)) {
                    (true, Some(_)) => report.add(
                        at.clone(),
                        "ambiguous",
                        format!(
                            "`{}` is a measure of the view and also a technical metric",
                            input.name
                        ),
                    ),
                    (false, None) => report.add(
                        at.clone(),
                        "unresolved",
                        format!(
                            "`{}` is neither a measure of the view `{}` nor a technical metric",
                            input.name, view.id
                        ),
                    ),
                    (false, Some(other)) => {
                        if other.id == metric.id
                            || self.builds_on(other, &metric.id, &mut BTreeSet::new())
                        {
                            report.add(
                                at.clone(),
                                "cycle",
                                format!("`{}` is built on this metric itself", input.name),
                            );
                        } else if other.view != metric.view {
                            report.add(
                                at.clone(),
                                "other_view",
                                format!(
                                    "`{}` is on the view `{}`, and this metric on `{}`",
                                    other.id, other.view, metric.view
                                ),
                            );
                        }
                    }
                    (true, None) => {}
                }
                for (index, filter) in input.filter.iter().enumerate() {
                    if !members.fields.contains_key(filter.member.as_str()) {
                        report.add(
                            format!("{at}/filter/{index}/member"),
                            "unresolved",
                            format!(
                                "`{}` is not a field of the view `{}`",
                                filter.member, view.id
                            ),
                        );
                    }
                }
            }
            match members.fields.get(metric.agg_time_dimension.as_str()) {
                None => report.add(
                    "/agg_time_dimension",
                    "unresolved",
                    format!(
                        "`{}` is not a field of the view `{}`",
                        metric.agg_time_dimension, view.id
                    ),
                ),
                Some(member) if member.field.data_type != DataType::Time => report.add(
                    "/agg_time_dimension",
                    "not_time",
                    format!("`{}` is not a time field", metric.agg_time_dimension),
                ),
                Some(_) => {}
            }
            if let Calculation::Cumulative { input, .. } = &metric.calculation {
                let additivity = self.additivity(&input.name, &members, &mut BTreeSet::new());
                if additivity.is_some_and(|additivity| additivity != Additivity::Additive) {
                    report.add(
                        "/input",
                        "not_additive",
                        format!(
                            "`{}` cannot be summed over time, so it cannot be accumulated",
                            input.name
                        ),
                    );
                }
            }
            if let Some(reference) = &metric.baseline {
                self.check_baseline_of(metric, reference, &members, &mut report);
            }
            for (dimension, values) in &metric.coverage.scope {
                let at = format!("/coverage/scope/{dimension}");
                let Some(found) = self.dimension(dimension) else {
                    report.add(
                        at,
                        "unresolved",
                        format!("`{dimension}` is not a dimension"),
                    );
                    continue;
                };
                if !members
                    .fields
                    .values()
                    .any(|member| member.dimension == Some(dimension.as_str()))
                {
                    report.add(
                        at.clone(),
                        "scope",
                        format!(
                            "The view `{}` has no field for the dimension `{dimension}`",
                            view.id
                        ),
                    );
                }
                if !found.values.is_empty() {
                    for (index, value) in values.iter().enumerate() {
                        if !found.values.iter().any(|listed| &listed.value == value) {
                            report.add(
                                format!("{at}/{index}"),
                                "scope",
                                format!("`{value}` is not a value of the dimension `{dimension}`"),
                            );
                        }
                    }
                }
            }
        }
    }

    /// The baseline a technical metric names: it is one, of the same
    /// business metric, and it can be asked of this implementation.
    fn check_baseline_of(
        &self,
        metric: &TechnicalMetric,
        reference: &crate::asset::BaselineRef,
        members: &ViewMembers<'_>,
        report: &mut Scoped<'_>,
    ) {
        let Some(baseline) = self.baseline(&reference.source) else {
            report.add(
                "/baseline/source",
                "unresolved",
                format!("`{}` is not a baseline", reference.source),
            );
            return;
        };
        if baseline.metric != metric.implements.metric {
            report.add(
                "/baseline/source",
                "other_metric",
                format!(
                    "`{}` holds values of `{}`, and this implements `{}`",
                    baseline.id, baseline.metric, metric.implements.metric
                ),
            );
            return;
        }
        // A slice can be asked only by a dimension the view has a field for.
        let mut missing: Vec<&str> = baseline
            .rows
            .iter()
            .flat_map(|row| row.slice.keys())
            .map(String::as_str)
            .filter(|dimension| {
                !members
                    .fields
                    .values()
                    .any(|member| member.dimension == Some(*dimension))
            })
            .collect();
        missing.sort_unstable();
        missing.dedup();
        for dimension in missing {
            report.add(
                "/baseline/source",
                "scope",
                format!(
                    "`{}` has values by the dimension `{dimension}`, which the view `{}` has no field for",
                    baseline.id, metric.view
                ),
            );
        }
        // Days are written year, month, day, so text compares as time does.
        let covered = |row: &crate::asset::BaselineRow| {
            metric
                .coverage
                .from
                .as_ref()
                .is_none_or(|from| *from <= row.period.from)
                && metric
                    .coverage
                    .to
                    .as_ref()
                    .is_none_or(|to| row.period.to <= *to)
                && row.slice.iter().all(|(dimension, value)| {
                    metric
                        .coverage
                        .scope
                        .get(dimension)
                        .is_none_or(|values| values.contains(value))
                })
        };
        if !baseline.rows.iter().any(covered) {
            report.add(
                "/baseline/source",
                "coverage",
                format!(
                    "No value of `{}` lies within what this implementation covers, so there is nothing to reconcile",
                    baseline.id
                ),
            );
        }
    }

    fn check_implementations(&self, report: &mut Report) {
        let mut by_metric: BTreeMap<&str, Vec<&TechnicalMetric>> = BTreeMap::new();
        for metric in self.technical_metrics.values() {
            by_metric
                .entry(&metric.implements.metric)
                .or_default()
                .push(metric);
        }
        for (business, implementations) in &by_metric {
            let mut primary: Option<&TechnicalMetric> = None;
            for (index, metric) in implementations.iter().enumerate() {
                let mut report = report.at(AssetKind::TechnicalMetric, &metric.id);
                if metric.profile.role == Role::Primary {
                    match primary {
                        Some(first) => report.add(
                            "/profile/role",
                            "primary",
                            format!(
                                "`{}` is already the primary implementation of `{}`",
                                first.id, metric.implements.metric
                            ),
                        ),
                        None => primary = Some(metric),
                    }
                }
                if metric.profile.role == Role::Deprecated {
                    continue;
                }
                for other in &implementations[..index] {
                    if other.profile.role != Role::Deprecated
                        && other.priority == metric.priority
                        && overlap(&other.coverage, &metric.coverage)
                    {
                        report.add(
                            "/priority",
                            "priority",
                            format!(
                                "`{}` covers some of the same data with the same priority, {}; which of the two serves a request would not be decided",
                                other.id, metric.priority
                            ),
                        );
                    }
                }
            }
            self.check_definitions(business, implementations, primary, report);
        }
    }

    /// What the implementations of one business metric compute, against the
    /// primary one.
    fn check_definitions(
        &self,
        business: &str,
        implementations: &[&TechnicalMetric],
        primary: Option<&TechnicalMetric>,
        report: &mut Report,
    ) {
        let live: Vec<&TechnicalMetric> = implementations
            .iter()
            .copied()
            .filter(|metric| metric.profile.role != Role::Deprecated)
            .collect();
        let Some(primary) = primary else {
            if let [first, _, ..] = live.as_slice() {
                let names: Vec<String> = live.iter().map(|m| format!("`{}`", m.id)).collect();
                report.at(AssetKind::TechnicalMetric, &first.id).add(
                    "/profile/role",
                    "no_primary",
                    format!(
                        "{} implement `{business}` and none is primary; one is what the others are compared and reconciled with",
                        names.join(", ")
                    ),
                );
            }
            return;
        };
        // What does not expand has a finding of its own already.
        let Some(theirs) = self.effective_definition(primary) else {
            return;
        };
        for metric in live {
            if metric.profile.role != Role::Alternative {
                continue;
            }
            let Some(own) = self.effective_definition(metric) else {
                continue;
            };
            let logic: Vec<String> = own
                .differences_from(&theirs)
                .iter()
                .filter(|difference| difference.kind.is_logic())
                .map(ToString::to_string)
                .collect();
            let mut report = report.at(AssetKind::TechnicalMetric, &metric.id);
            let same_profile = (
                metric.profile.grain,
                metric.profile.freshness,
                metric.profile.exactness,
                metric.profile.tolerance,
            ) == (
                primary.profile.grain,
                primary.profile.freshness,
                primary.profile.exactness,
                primary.profile.tolerance,
            ) && metric.coverage == primary.coverage;
            if own == theirs && same_profile {
                report.add(
                    "",
                    "duplicate",
                    format!(
                        "This computes what the primary `{}` computes, on the same data, with the same profile and coverage; a second implementation needs a reason",
                        primary.id
                    ),
                );
            }
            match (logic.is_empty(), &metric.deviation) {
                (false, None) => report.add(
                    "",
                    "undeclared_difference",
                    format!(
                        "This does not compute what the primary `{}` computes; say so in `deviation`. {}",
                        primary.id,
                        logic.join("; ")
                    ),
                ),
                (true, Some(_)) => report.add(
                    "/deviation",
                    "no_difference",
                    format!(
                        "This computes what the primary `{}` computes; there is no deviation to state",
                        primary.id
                    ),
                ),
                _ => {}
            }
        }
    }

    /// The primary implementation of the business metric `id`.
    pub fn primary(&self, id: &str) -> Option<&TechnicalMetric> {
        self.implementations(id)
            .into_iter()
            .find(|metric| metric.profile.role == Role::Primary)
    }

    /// In what an alternative implementation differs from the primary one of
    /// its business metric. None for the primary and for a deprecated one,
    /// where there is no primary, and where either does not expand.
    pub fn differences(&self, metric: &TechnicalMetric) -> Option<Vec<crate::Difference>> {
        if metric.profile.role != Role::Alternative {
            return None;
        }
        let primary = self.primary(&metric.implements.metric)?;
        let theirs = self.effective_definition(primary)?;
        Some(self.effective_definition(metric)?.differences_from(&theirs))
    }
}

fn word(data_type: DataType) -> &'static str {
    match data_type {
        DataType::String => "string",
        DataType::Number => "number",
        DataType::Boolean => "boolean",
        DataType::Time => "time",
    }
}

/// The inputs of a calculation, each with the path of its key.
fn inputs_with_paths(calculation: &Calculation) -> Vec<(String, &Input)> {
    match calculation {
        Calculation::Simple { input } | Calculation::Cumulative { input, .. } => {
            vec![("/input".to_owned(), input)]
        }
        Calculation::Ratio {
            numerator,
            denominator,
        } => vec![
            ("/numerator".to_owned(), numerator),
            ("/denominator".to_owned(), denominator),
        ],
        Calculation::Derived { inputs, .. } => inputs
            .iter()
            .enumerate()
            .map(|(index, input)| (format!("/inputs/{index}"), input))
            .collect(),
    }
}

/// Whether two coverages can hold the same data: their periods meet, and no
/// dimension both state keeps them apart.
fn overlap(a: &Coverage, b: &Coverage) -> bool {
    // Days are written year, month, day, so text compares as time does.
    let before = |end: &Option<String>, start: &Option<String>| match (end, start) {
        (Some(end), Some(start)) => end < start,
        _ => false,
    };
    if before(&a.to, &b.from) || before(&b.to, &a.from) {
        return false;
    }
    a.scope.iter().all(|(dimension, values)| {
        b.scope
            .get(dimension)
            .is_none_or(|others| values.iter().any(|value| others.contains(value)))
    })
}

#[derive(Default)]
struct Report {
    findings: Vec<Finding>,
}

impl Report {
    fn at<'a>(&'a mut self, kind: AssetKind, id: &'a str) -> Scoped<'a> {
        Scoped {
            report: self,
            kind,
            id,
        }
    }
}

struct Scoped<'a> {
    report: &'a mut Report,
    kind: AssetKind,
    id: &'a str,
}

impl Scoped<'_> {
    fn add(&mut self, path: impl Into<String>, rule: &str, message: impl Into<String>) {
        self.report.findings.push(Finding {
            kind: self.kind,
            id: self.id.to_owned(),
            issue: Issue {
                path: path.into(),
                rule: rule.to_owned(),
                message: message.into(),
            },
        });
    }
}
