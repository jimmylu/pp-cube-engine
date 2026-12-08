# Design

## What Druid was asked
The first stage left Druid refusing the join by name. To admit it, the five cases of the retail fixture had to run on a real Druid 26.0.0 and be compared with pinned Cube Core's Druid dialect, which the Druid container tier does for every case.

## What was found
Three of the four cases compile to SQL that equals Cube Core's: the count of the repeated cube, the fact's measure by a dimension of the one side, and the repeated cube's measure with a filter. One leaves it, for a reason that already holds for other cases of this dialect: `one_to_many_both_sides` merges two statements, which Cube Core does with a null-safe join over a union of keys that Druid rejects, and the kernel with a `FULL JOIN` and a grouping of the merged keys. It is stated in the case's relation to Cube Core, and the tier holds it to its word.

A fifth case, the repeated cube's sum by a category asked alone, took the kernel's Druid template to task and is not in the shared set. The template groups the outermost statement of an ordered query over common table expressions by all its columns, so that Druid treats it as a grouped result and orders it by any column; the planner orders such a query by its measure when the query names no order. Written that way the case's SQL is not Cube Core's, and a relation of `differs` requires Cube Core's SQL to be rejected by Druid; Druid 26.0.0 runs it. Narrowing the grouping to statements that also join was tried and is wrong: a rolling window over a common table expression loses the grouping and Druid rejects the statement. So the sum by a category is asked beside the fact's measure, in `one_to_many_both_sides`, where the same aggregate over the same rows is one of two merged statements and the relation is the one the merge already has.

## The refusal stays in the kernel
A dialect may still declare that its engine cannot answer a `one_to_many` join, and the kernel refuses every tree that holds one, naming the join and the dialect. No shipped dialect declares it today. The test of that refusal builds a dialect from the Druid templates with the feature declared, which is why `Dialect::from_data` is public: the dialect is data, and a caller that holds templates of its own may build one the way the kernel builds its three.

## Size
The tier's fixture is the retail rows: six sales and four channels. That is what the repository's Druid tier executes for every case, and it is not a large volume. The design's condition for this stage was that Druid has executed such a join at a real size; what is recorded here is execution on Druid 26.0.0 at the size of the shared fixture.
