# pp-cube-engine

A metric semantic layer in the making, built around a Rust compile kernel. Today it is the kernel and its service: a data model and a query written in the [Cube](https://cube.dev) model and query formats, plus a compile context, go in; SQL and parameters for Presto, Apache Doris or Apache Druid come out.

The kernel compiles; it does not execute. The scope of the project was widened on 2026-12-01 to the whole semantic layer: defining logical datasets, dimensions and metrics, releasing them, and serving metrics, with people and agents authoring through one path. That is designed in [docs/design/semantic-layer.md](docs/design/semantic-layer.md) and not built yet; until it is, running the SQL, access decisions and result handling belong to the caller. The product on top of it, for those who ask metrics, those who define them and those who grant access, is designed in [docs/design/product.md](docs/design/product.md), with a clickable prototype in [docs/design/prototype](docs/design/prototype/README.md); none of its front end is built.

## Status

In development. Version 0.2.0 is prepared and not yet tagged. The B0 and B1
baselines compile for Presto 0.296, Apache Doris 2.1.8 and Apache Druid 26.0:
aggregates, joins, filters, multi-fact queries, rolling windows, period to
date, time shifts, approximate distinct counts, declared granularities and
views; ungrouped rows on Presto and Doris. A `one_to_many` join, from a
dimension's dataset to a fact, compiles for Presto and Doris and is refused for
Druid. One hundred and one shared cases, a property-insurance scenario among
them, are executed on Presto and Doris, and ninety-two on Druid, for every
relevant pull request. A gRPC service exposes
Compile, ValidateModel and GetMeta
([crates/pp-cube-service](crates/pp-cube-service/README.md)), reads model
versions from shared storage and runs as replicas. It has not yet been tested
in a real environment.
Of the semantic layer above the kernel, the meta-model exists: five kinds of
asset, the check of one document, its JSON Schema, and the check of assets
taken together
([crates/pp-semantic-model](crates/pp-semantic-model/README.md)); and their
projection to the Cube model the kernel compiles
([crates/pp-semantic-projection](crates/pp-semantic-projection/README.md)); and a
release, which writes the asset files of a business line as a model version
the service loads
([crates/pp-semantic-release](crates/pp-semantic-release/README.md)). A
library runs one compiled statement on Presto or Druid
([crates/pp-semantic-execute](crates/pp-semantic-execute/README.md)), and data
checks use it to show on an engine what assets claim: unique grains, join
keys, and that a metric returns what its baseline holds
([crates/pp-semantic-check](crates/pp-semantic-check/README.md)). A query by
business metric is checked against a release and planned: the implementation
that answers is chosen and the Cube query written
([crates/pp-semantic-metric](crates/pp-semantic-metric/README.md)), and computed
on a release, on Presto or Druid, with the basis of the answer
([crates/pp-semantic-compute](crates/pp-semantic-compute/README.md)). A metric
service offers that over gRPC, as a process of its own beside the compile
service ([crates/pp-semantic-service](crates/pp-semantic-service/README.md)).
The Java client speaks to both services ([clients/java](clients/java/README.md)).
Nothing yet approves a release.
Implemented behaviour is recorded in [openspec/specs](openspec/specs).

Start with [the guide](docs/guide.md); latency figures are in [performance](docs/performance.md), and running it as replicas in [deploying and upgrading](docs/deployment.md). Callers start from [the Java client](clients/java) or [the Python client](clients/python), and [a runnable example](examples/insurance-analytics) with a back end in each. To test a deployment by hand against real engines, follow [the integration test guide](docs/integration-testing.zh-CN.md) (in Chinese) with [its kit](tools/integration-kit).

## Approach

- The contract is Cube's data model and query format, narrowed to a baseline and not extended.
- Planning is done by Cube's Rust planner, `cubesqlplanner`, used as it is at a pinned upstream commit. This repository adds an adapter layer, dialect templates for the three engines, a facade and a service.
- The baseline has two levels. B0 covers single-cube aggregation, filtered measures, ratios, many-to-one joins, filters and time ranges. B1 covers multi-fact queries and time-shifted measures.

## How changes are made

Most of the code is written by coding agents, under these controls:

- Every change carries a spec proposal, its implementation and its tests in one pull request, sized as one capability.
- `main` accepts changes only through pull requests. A pull request merges only after the `t0` check passes and the repository owner approves the `owner-approval` check.
- Review by a second model, from a different vendor than the one that wrote the change, is run when the owner asks for it.

## Contributing

The project is in early personal development and is not accepting outside contributions yet. Issues are welcome.

## Licence

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
