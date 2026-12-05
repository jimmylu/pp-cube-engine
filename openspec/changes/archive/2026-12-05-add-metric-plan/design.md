# Design

## The query is by business metric

A caller writes ids of the dictionary: a business metric, dimensions. A view, a measure or a field in a query would tie callers to one implementation and make the choice among several theirs. The Cube query is what the plan produces, not what a caller writes.

The contract is small on purpose. `equals` and `notEquals` are the two operators whose meaning is the same for every dimension and every engine, and `equals` is the one a scope can be compared with. More operators can be added; one that is there cannot be taken back.

## A function of the binding file

The plan needs nothing but the query and `bindings.json`. So it can be tested without a store, and the service that will host it reads one file a release. The crate does not depend on the kernel: it writes a Cube query and compiles nothing. The tests compile every plan on the model of the same release, for the three dialects, which is the proof that what is planned is askable.

The binding file had no types of dimensions, and a time dimension asked as a grouping would have compiled to raw timestamps. The file now lists the dimensions, and the plan refuses that.

## Fitting

An implementation fits or it does not; there is no score. The order is the author's: priority, then id, as the binding file already lists them.

- **Dimensions.** Every dimension grouped or filtered by has a field in the view.
- **Period within coverage, wholly.** A period that begins before the coverage would return a number that is silently short. No partial answers.
- **No period.** Only an implementation of all time answers. One with coverage would give the value of its days as the value of all time; one shifted or accumulated has no meaning without a period.
- **Scope.** The query has to be held to the scope by an `equals` filter with only covered values. `notEquals` does not hold a query to a set. The scope is not added to the Cube query: the filter that proved the fit is already in it.
- **Needs.** `exact` refuses an approximate implementation; a needed freshness refuses a staler one. Absent means any.
- **Deprecated** serves nothing, also when named (design 4.5).

## Every reason, every implementation

The plan lists all implementations, with `chosen`, `fits` or `does_not_fit`, and for the last every reason and not the first found. A refusal carries the same list. This is what the execution basis will record as "why", and what a caller needs to change the query so that it can be answered.

## Refusals are values

A code from a closed set, the place in the query, and words. A service maps codes to its status; a client can act on `period_required` without reading English.

## Strict reading

Serde reads a structure also from a list of its values in order. No caller means that, and it would make the contract two contracts, so a structure has to be an object. Unknown keys are refused. A query made in a program passes the same check as one that was read.

## Time

One time: the one the metric is counted by. `granularity` gives a column of time, whose id is the dimension the time member stands for. Other time dimensions as groupings or filters are refused for now; what they would mean beside the metric's own time needs its own design.
