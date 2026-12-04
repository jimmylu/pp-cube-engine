# Design

## A check is a Cube query

Each check is asked as a Cube query on the projected model and compiled by the kernel for the engine it runs on. A check therefore reads through the mandatory filters, the join paths and the dialect templates a served metric will read through, and what it shows holds for that path. No SQL is written here, so there is no second place where a dialect can be wrong.

Two things had to hold and were probed first: a member of a cube that is not public can be asked directly, and a filter on a count compiles to `HAVING` on all three dialects. Both hold.

## The count of rows

"Rows by key, where more than one" needs a count, and a projected dataset has none: its measures are what technical metrics need. The count `check__rows` is added to every cube of a copy of the model in memory. A released model never carries it. A dataset with a field of that name has no plan and is told so (`name_taken`).

## Plan and run are apart

`plan` is a function of the catalogue and the days. It can be read, compared as a golden and reviewed without an engine. `run` takes a plan and something that answers a question; the tool gives it engines, the tests give it written answers. Judging an answer is a function of the check and the rows.

## What is read

- A grain is read over the days the caller gives, by the dataset's first time field; a dataset without one is read whole.
- The key of a join is read over the whole target. A fact of today may join a row written years ago, so days would say nothing.
- A join whose key is the target's grain needs no check of its own; the grain's says it.
- A baseline row is asked over its own period and slice, through the field the view has for each dimension. Rows outside the implementation's coverage are not asked: a baseline may serve several implementations.
- An alternative and the primary are compared by month over the days both cover, with the scope of both as filters. By month and not by every dimension both have: the product of dimensions grows fast, and a difference in a slice shows as a difference in its month. Months only one of them has are differences.

## Tolerance

A fraction of the expected value; an expected zero expects zero. Against a baseline it is the technical metric's `baseline.tolerance`. Against the primary it is the alternative's own tolerance if it says it is approximate, and 1e-9 otherwise: equal up to the arithmetic of floats in two engines.

## Not run is not passed

A check that cannot be asked stays in the plan and the report with its reason. The tool exits with 0 only when every check ran and passed, and a report without checks does not pass. A failure of the engine is reported by its kind, as `pp-semantic-execute` gives it, without the engine's text.

## The digest

The report names what it checked by one digest over the asset files, by path and text, in an order that does not depend on how they were read. The function is in `pp-semantic-release`, so the release that will require a report computes the same value from the same files.
