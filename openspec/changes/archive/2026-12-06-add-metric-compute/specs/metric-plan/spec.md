## MODIFIED Requirements

### Requirement: The plan
For a query and the binding file of a release, the plan SHALL give the business metric, the implementation that answers, the Cube query on that implementation's view with members in place of dimensions, the time zone, and for each member asked for whether it is a dimension, the time or the metric, with its id. The Cube query SHALL order its rows by time and then by the dimensions as asked. Planning SHALL reach no engine and no store, and the same input SHALL give the same plan.
#### Scenario: P2-PLAN-002 A plan and its Cube query
- **WHEN** a metric is asked by two dimensions, by month over a quarter, with a filter and a limit; alone; and over a period without a granularity
- **THEN** the Cube query has the measure, the members, the period, the filter and the order of the primary implementation, and no order where there is one value; the columns are the dimensions, the time and the metric in order, the time only with a granularity; each plan compiles on the model of the same release for Presto, Doris and Druid; and the plan equals its golden
