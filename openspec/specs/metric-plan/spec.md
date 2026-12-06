# metric-plan Specification

## Purpose
Answer a query that names a business metric and dimensions, not a view or a measure: check it against a release, choose the implementation that serves it by rules a caller can read, and write the Cube query the kernel compiles, or refuse with a reason a program can act on.

## Requirements

### Requirement: The query by business metric
A query SHALL name a business metric by id and MAY give dimensions to group by, a period of days with a granularity, filters by dimension with `equals` or `notEquals`, what it needs of freshness and exactness, one implementation, a limit and a time zone. A structure SHALL be an object; an unknown key SHALL be refused. What is not a query SHALL be refused as invalid, with its place where it has one.
#### Scenario: P2-PLAN-001 Reading a query
- **WHEN** a query with every key and one with the metric alone are read; and then queries with a bad id, a dimension twice, a day that is not one, a period that ends before it starts, a filter without values, a limit out of bounds, an empty time zone, an unknown key, operator, granularity or need, a structure written as a list, and text that is not JSON
- **THEN** the two are read and written back as they were; each of the others is refused as an invalid query, with the place where it has one; and a query made in a program is checked the same

### Requirement: The plan
For a query and the binding file of a release, the plan SHALL give the business metric, the implementation that answers, the Cube query on that implementation's view with members in place of dimensions, the time zone, and for each member asked for whether it is a dimension, the time or the metric, with its id. The Cube query SHALL order its rows by time and then by the dimensions as asked. Planning SHALL reach no engine and no store, and the same input SHALL give the same plan.
#### Scenario: P2-PLAN-002 A plan and its Cube query
- **WHEN** a metric is asked by two dimensions, by month over a quarter, with a filter and a limit; alone; and over a period without a granularity
- **THEN** the Cube query has the measure, the members, the period, the filter and the order of the primary implementation, and no order where there is one value; the columns are the dimensions, the time and the metric in order, the time only with a granularity; each plan compiles on the model of the same release for Presto, Doris and Druid; and the plan equals its golden

### Requirement: The implementation that answers
Implementations SHALL be tried larger priority first, and the first that fits SHALL answer. One fits when it is not deprecated, is the one named if one is named, has a field for every dimension used, covers the whole period (or all time, unshifted, when there is none), is held to its scope by an `equals` filter, and meets the needs. Every implementation SHALL be listed with its outcome and every reason it does not fit.
#### Scenario: P2-PLAN-003 Choosing and saying why
- **WHEN** a metric with a daily exact primary and a fresher, approximate alternative of limited period and scope is asked: plainly, needing fresher data, naming the alternative, outside the alternative's scope or period, without a period, and needing exact fresh data; and a metric counted over time is asked without a period, and a metric whose only implementation is deprecated is asked
- **THEN** the primary answers and the alternative is said to fit; the alternative answers when the primary is not fresh enough or not named; where neither fits the query is refused with each implementation's reasons, all of them; the edges of a coverage are covered; and a deprecated implementation never answers

### Requirement: Refusals
A query that cannot be planned SHALL be refused with a code from a closed set, the place in the query, a message, and for no fitting implementation the implementations with their reasons. A metric, a dimension or a named implementation the release does not have, and a time dimension used as a grouping or in a filter, SHALL be refused before any implementation is tried.
#### Scenario: P2-PLAN-004 What the release does not have
- **WHEN** a query names a metric, a dimension to group by, a dimension to filter by or an implementation that the release does not have, or groups or filters by a time dimension
- **THEN** each is refused with its code and its place and without a list of implementations; and a refusal written as a document has its code, place, message and reasons
