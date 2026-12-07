# Design

## What was read for the `one_to_many` join
The owner's rule was: support it if upstream does, weighed by engineering cost. So the pinned planner and this project's code were read; nothing was run.

- Upstream recognises the relationship (`planner/join_multiplication.rs`), counts by the primary key where rows repeat, and aggregates sums over rows made distinct by their keys (`planner/planners/multiplied_measures_query_planner.rs`). A fixture of its own is a dimension joined to several facts with a measure across two of them.
- The kernel already runs that path on the three engines for a sum over rows repeated through a `many_to_one` join (the conformance case `sum_over_repeated_rows`), and no dialect lacks a template for it.
- On this side the work is about two weeks: the relationship in the model and its validation, the service's interface, the adapter's answer to which cubes are repeated, tests and goldens, cases on the engines, and in the semantic layer the meta-model, the projection and the data check of a join key.
- Two things are inferred and not verified, and the design says so by staging: that a calculation over two facts through such a join joins the dimension to both before making rows distinct, and that on Druid the fact comes to stand on the right of a join.

## A correction made while writing
When the question on a metric over several views was put, the option taken was said to keep filtering, ordering and limiting by the metric in the engine. That holds for its inputs. The expression of such a metric is still evaluated by the service on the merged rows, since the planner refuses a measure that divides measures of two facts, so by the metric itself they do not happen in the engine. The design says this in 4.3. The choice stands: the other option has the same limit and reads at two moments.
