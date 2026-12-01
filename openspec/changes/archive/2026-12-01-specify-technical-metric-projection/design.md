# Design

## Decisions

1. **A technical metric is defined on views.** The first draft bound a technical metric to dataset measures and generated a view for each metric. That made the view a by-product nobody reviews and put a join path into every metric. Defined on a view, the path is stated once, a metric is short, several metrics of one view are one SQL statement, and the view is what Cube means a view to be.
2. **Defined above the view, projected below it.** A Cube view cannot define a measure. The release plane writes the metric as a `number` measure into the view's root cube and adds it to the view.
3. **The formula is the business metric's.** Terms are named there; a technical metric binds them by name. A second implementation computes the same expression.
4. **A metric over two facts is not one measure.** The kernel refuses it, and a view reaches one fact. Such a metric binds terms on several views and the service evaluates the formula on aggregated rows.

## What was asked of the kernel

A throwaway test compiled these against the insurance fixture for Presto; it is not part of the change.

| Shape | Result |
| --- | --- |
| `number` wrapping a year-to-date measure, by month | Same SQL as the measure, apart from the alias |
| A view with two root cubes | Model refused: the join paths of a view start at one cube |
| A join of relationship `one_to_many` | Model refused: the baseline has `many_to_one` and `one_to_one` |
| A `number` measure dividing measures of two facts that share a dimension's cube, also with `multi_stage` | Query refused: no join path connects the cubes |
| A measure from each of two views and a dimension of one | Query refused by the planner's query rules |
| A measure from each of two views, no dimension | Compiles |
| A measure from each of two facts' cubes and a shared dimension | Compiles: one aggregate a fact, merged on the dimension |

## Risks

- The limit on dimensions a metric supports is no longer the kernel's to enforce. The design says so and names who enforces it.
- The golden cases that fix the projection are P1 work; until then the table above is one run by hand.
