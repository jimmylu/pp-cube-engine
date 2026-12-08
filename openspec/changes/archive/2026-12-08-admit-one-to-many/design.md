# Design

## What the adapter answers
The planner asks the join graph for a tree and for `multiplicationFactor`: for each cube, whether the joins of that tree repeat its rows. It trusts the answer; where it builds a tree of its own it computes the same thing with `planner/join_multiplication.rs`. So the adapter's answer has to be that computation, and it was one-directional:

```rust
multiplied.insert(edge.to, from || many);   // a many_to_one join repeats what it leads to
```

Both directions follow from what a join does to rows. A `many_to_one` join from `u` to `v` matches each row of `u` with one row of `v`, so every row of `v` appears once per row of `u` that matches it: `v` repeats, and so does every cube joined beyond `v`, whose rows are joined to the repeated ones. A `one_to_many` join from `u` to `v` matches each row of `u` with many rows of `v`: `u` repeats, and so does every cube already joined, which is every cube of the tree outside the branch that starts at `v` — the cubes before `u`, and the cubes of other branches. So the second pass marks, for each `one_to_many` edge, every cube that is not below the cube the edge leads to.

That is the whole rule, and it is exact: a cube repeats when some join of the tree joins more than one row to one of its rows. The pinned planner's own walk computes the same thing with a depth-first search in either direction and a `visited` set; the two are held equal in a test over every tree of five cubes with every relationship on every join, in two orders of the joins, which is 101 250 answers.

What a wrong answer would cost: a cube marked as not repeated while its rows are repeated has its measures summed over the repeated rows, twice or more, with nothing to say so. The executed cases are chosen so that the wrong answer differs: the channel budgets summed over the joined rows would be 800 and 400 instead of 500 and 300.

## What the kernel refuses
Two things are not written over repeated rows at this stage.

- **A rolling window or a shift in time.** The planner aggregates a measure of a repeated cube through a subquery of distinct keys; a window or a shift is planned through its own stages and would read the repeated rows. The refusal is made where the adapter builds a tree, so it holds for every tree the planner asks for, the speculative lookups of the multi-fact grouping included. It names the measure and the cube.
- **A `one_to_many` join on a dialect that declares it cannot answer one.** The Druid dialect's data declares `one-to-many`: there the fact comes to stand on the right of the join, which Druid has not been run at size with. The refusal is made where the tree is built as well, so a query that reads one cube and needs no join is not refused.

A filter on a count of repeated rows was already refused for a `many_to_one` join; it now reads the same answer and holds for `one_to_many` as well.

The planner refuses, of its own, a measure whose expression reads dimensions of several cubes where a join repeats one of them ("… that lead to row multiplication. Please rewrite it using sub query."). That message is mapped to a named rule, as the other audited upstream messages are, so a caller reads the rule and the members rather than the planner's wording.

## What the planner writes, read and run
The shapes were compiled and read before the cases were written:

| Query | What the planner writes |
| --- | --- |
| The repeated cube's sum by a dimension of the fact | A subquery of distinct keys of the repeated cube per group, joined back to it and summed |
| The repeated cube's count | `COUNT(DISTINCT` primary key`)` in the flat `SELECT` |
| A measure of the fact by a dimension of the repeated cube | One flat `SELECT` from the dimension, `LEFT JOIN`ed to the fact |
| Measures of both sides | One common table expression per side, combined on the grouping |
| The repeated cube's measure beside two facts, grouped by its own dimension | The repeated cube alone in one expression, each fact joined to it in an expression of its own |
| A view rooted in the dimension | The SQL of the cubes behind it, under the view's column names |

The question the issue left open — whether a calculation over two facts through such a join joins the dimension to both facts before making rows distinct — is answered by the fifth row: it does not, where the grouping is the dimension's own. The dimension is read alone and each fact is joined to it separately; only a fact that a join of a tree repeats is made distinct over that tree. That is also what the design says a metric over several facts is: one aggregate for each fact.

## The cases
The shared model gains a `sale_channels` cube over a `dim_sale_channel` table: `C1` with a budget of 100, `C2` with 200, `C3` with 300 and `C4` with 400, which has no sale. The retail sales are two of `C1` and one of `C2` in `TOY`, and one of `C2` and two of `C3` in `BOOK`. Five cases follow: the budget by category (500 and 300, where the joined rows would give 800 and 400), the count by category (2 and 2), the sales amount by channel name (30, 12, 110 and no value for `C4`), both sides by category, and the budget of the channels that have a `TOY` sale (300).

The cube is named `sale_channels` because the insurance scenario of the same model already has a `channels` cube. No existing case reads the new cube, and no existing cube gains a join, so no path of an existing query changes.

## Unresolved
- Druid has not executed a `one_to_many` join at size. The dialect declares the refusal until it has.
- A query whose grouping is a dimension of one fact and whose measures are of the repeated cube and of another fact is refused by the fact-boundary rule, as it is for `many_to_one`: the second fact does not reach the dimension.
