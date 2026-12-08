//! What refers to what in the semantic model of a release. It is read from
//! the semantic model and not from the generated one: only there are the
//! business metric, the dimension and the baseline. Every name in a reference
//! is one the second tier has resolved.

use std::collections::{BTreeSet, VecDeque};

use pp_semantic_model::{AssetKind, Catalogue};

use crate::open::Release;

/// One thing of the graph: an asset, or a table a dataset reads.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {
    Asset { kind: AssetKind, id: String },
    Table { data_source: String, table: String },
}

/// In what one thing refers to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReferenceKind {
    /// A dataset reads the table.
    ReadsTable,
    /// A field of a dataset stands for the dimension.
    FieldStandsFor,
    /// A dataset joins the dataset.
    Join,
    /// A view starts at the dataset, or reaches it on a path.
    ViewPath,
    /// A field of a view stands for the dimension in this view.
    ViewFieldStandsFor,
    /// A technical metric implements the business metric.
    Implements,
    /// A technical metric is defined on the view.
    DefinedOn,
    /// An input of a technical metric is the technical metric.
    Input,
    /// A technical metric is reconciled with the baseline.
    ReconciledWith,
    /// A baseline holds values of the business metric.
    ValuesOf,
    /// A row of a baseline is sliced by the dimension.
    SlicedBy,
    /// A dimension is the parent of the dimension.
    Parent,
}

/// One reference: what refers to what, and how.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reference {
    pub from: Node,
    pub to: Node,
    pub how: ReferenceKind,
}

/// What a named object's place in the graph is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Focus {
    /// The references of the object.
    pub references: Vec<Reference>,
    /// The references to the object.
    pub referenced_by: Vec<Reference>,
    /// What it rests on, through any number of steps, without itself.
    pub depends_on: Vec<Node>,
    /// What rests on it, through any number of steps, without itself.
    pub dependents: Vec<Node>,
}

/// The references of a release, and the place of one object in them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lineage {
    /// Every asset of the release and every table its datasets read, sorted.
    pub nodes: Vec<Node>,
    /// Every reference among them, without repeats, sorted.
    pub references: Vec<Reference>,
    pub focus: Option<Focus>,
}

fn asset(kind: AssetKind, id: &str) -> Node {
    Node::Asset {
        kind,
        id: id.to_owned(),
    }
}

/// Every reference of the catalogue, and every node it joins.
pub(crate) fn graph(catalogue: &Catalogue) -> (Vec<Node>, Vec<Reference>) {
    let mut references: BTreeSet<Reference> = BTreeSet::new();
    let mut refer = |from: Node, to: Node, how: ReferenceKind| {
        references.insert(Reference { from, to, how });
    };

    for dataset in catalogue.datasets() {
        let from = asset(AssetKind::Dataset, &dataset.id);
        refer(
            from.clone(),
            Node::Table {
                data_source: dataset.data_source.clone(),
                table: dataset.table.clone(),
            },
            ReferenceKind::ReadsTable,
        );
        for field in &dataset.fields {
            if let Some(dimension) = &field.dimension {
                if catalogue.dimension(dimension).is_some() {
                    refer(
                        from.clone(),
                        asset(AssetKind::Dimension, dimension),
                        ReferenceKind::FieldStandsFor,
                    );
                }
            }
        }
        for join in &dataset.joins {
            if catalogue.dataset(&join.to).is_some() {
                refer(
                    from.clone(),
                    asset(AssetKind::Dataset, &join.to),
                    ReferenceKind::Join,
                );
            }
        }
    }

    for view in catalogue.views() {
        let from = asset(AssetKind::View, &view.id);
        let mut reached: BTreeSet<&str> = BTreeSet::from([view.root.as_str()]);
        for path in &view.paths {
            reached.extend(path.datasets());
        }
        for id in reached {
            if catalogue.dataset(id).is_some() {
                refer(
                    from.clone(),
                    asset(AssetKind::Dataset, id),
                    ReferenceKind::ViewPath,
                );
            }
        }
        // A field stands for the dimension the view says, or else for the
        // one its dataset says.
        for member in catalogue.view_members(view).fields.values() {
            if let Some(dimension) = member.dimension {
                if catalogue.dimension(dimension).is_some() {
                    refer(
                        from.clone(),
                        asset(AssetKind::Dimension, dimension),
                        ReferenceKind::ViewFieldStandsFor,
                    );
                }
            }
        }
    }

    for metric in catalogue.technical_metrics() {
        let from = asset(AssetKind::TechnicalMetric, &metric.id);
        if catalogue
            .business_metric(&metric.implements.metric)
            .is_some()
        {
            refer(
                from.clone(),
                asset(AssetKind::BusinessMetric, &metric.implements.metric),
                ReferenceKind::Implements,
            );
        }
        let view = catalogue.view(&metric.view);
        if view.is_some() {
            refer(
                from.clone(),
                asset(AssetKind::View, &metric.view),
                ReferenceKind::DefinedOn,
            );
        }
        // An input is a measure of the view or another technical metric.
        let measures = view.map(|view| catalogue.view_members(view));
        for input in metric.calculation.inputs() {
            let is_measure = measures
                .as_ref()
                .is_some_and(|members| members.measures.contains_key(input.name.as_str()));
            if !is_measure && catalogue.technical_metric(&input.name).is_some() {
                refer(
                    from.clone(),
                    asset(AssetKind::TechnicalMetric, &input.name),
                    ReferenceKind::Input,
                );
            }
        }
        if let Some(reference) = &metric.baseline {
            if catalogue.baseline(&reference.source).is_some() {
                refer(
                    from.clone(),
                    asset(AssetKind::Baseline, &reference.source),
                    ReferenceKind::ReconciledWith,
                );
            }
        }
    }

    for baseline in catalogue.baselines() {
        let from = asset(AssetKind::Baseline, &baseline.id);
        if catalogue.business_metric(&baseline.metric).is_some() {
            refer(
                from.clone(),
                asset(AssetKind::BusinessMetric, &baseline.metric),
                ReferenceKind::ValuesOf,
            );
        }
        for dimension in baseline.rows.iter().flat_map(|row| row.slice.keys()) {
            if catalogue.dimension(dimension).is_some() {
                refer(
                    from.clone(),
                    asset(AssetKind::Dimension, dimension),
                    ReferenceKind::SlicedBy,
                );
            }
        }
    }

    for dimension in catalogue.dimensions() {
        if let Some(parent) = &dimension.parent {
            if catalogue.dimension(parent).is_some() {
                refer(
                    asset(AssetKind::Dimension, &dimension.id),
                    asset(AssetKind::Dimension, parent),
                    ReferenceKind::Parent,
                );
            }
        }
    }

    // An asset nothing refers to is still a node of the graph.
    let mut nodes: BTreeSet<Node> = references
        .iter()
        .flat_map(|reference| [reference.from.clone(), reference.to.clone()])
        .collect();
    nodes.extend(
        catalogue
            .dimensions()
            .map(|dimension| asset(AssetKind::Dimension, &dimension.id)),
    );
    nodes.extend(
        catalogue
            .datasets()
            .map(|dataset| asset(AssetKind::Dataset, &dataset.id)),
    );
    nodes.extend(
        catalogue
            .views()
            .map(|view| asset(AssetKind::View, &view.id)),
    );
    nodes.extend(
        catalogue
            .business_metrics()
            .map(|metric| asset(AssetKind::BusinessMetric, &metric.id)),
    );
    nodes.extend(
        catalogue
            .baselines()
            .map(|baseline| asset(AssetKind::Baseline, &baseline.id)),
    );
    nodes.extend(
        catalogue
            .technical_metrics()
            .map(|metric| asset(AssetKind::TechnicalMetric, &metric.id)),
    );
    (
        nodes.into_iter().collect(),
        references.into_iter().collect(),
    )
}

/// What `start` rests on (`forward`) or what rests on it, by a
/// breadth-first walk over the references. The start itself is not in it,
/// whatever it reaches.
fn closure(start: &Node, references: &[Reference], forward: bool) -> Vec<Node> {
    let mut seen: BTreeSet<Node> = BTreeSet::from([start.clone()]);
    let mut reached = Vec::new();
    let mut queue = VecDeque::from([start.clone()]);
    while let Some(at) = queue.pop_front() {
        for reference in references {
            let (from, to) = if forward {
                (&reference.from, &reference.to)
            } else {
                (&reference.to, &reference.from)
            };
            if from == &at && seen.insert(to.clone()) {
                reached.push(to.clone());
                queue.push_back(to.clone());
            }
        }
    }
    reached
}

impl Release {
    /// The references of the release, and the place of one object in them
    /// when a kind and an id are given. None when the release does not hold
    /// the object.
    pub fn lineage(&self, focus: Option<(AssetKind, &str)>) -> Option<Lineage> {
        let (nodes, references) = self.graph.get_or_init(|| graph(&self.catalogue));
        let focus = match focus {
            None => None,
            Some((kind, id)) => {
                if !self.assets.contains_key(&(kind, id.to_owned())) {
                    return None;
                }
                let node = asset(kind, id);
                Some(Focus {
                    references: references
                        .iter()
                        .filter(|reference| reference.from == node)
                        .cloned()
                        .collect(),
                    referenced_by: references
                        .iter()
                        .filter(|reference| reference.to == node)
                        .cloned()
                        .collect(),
                    depends_on: closure(&node, references, true),
                    dependents: closure(&node, references, false),
                })
            }
        };
        Some(Lineage {
            nodes: nodes.clone(),
            references: references.clone(),
            focus,
        })
    }
}
