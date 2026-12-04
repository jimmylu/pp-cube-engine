# Design

## What an expansion is

A tree with the shape of the calculation, whose leaves are aggregates of datasets. A leaf has the dataset, the aggregation, the field, a set of conditions, a list of shifts and at most one window. A filter on an input is added to every leaf under that input; so is a shift. A metric built on a metric contributes that metric's tree. Nothing of the names an author chose (the id, an alias, the name of a measure) is in it, which is what makes two ways of writing one thing equal.

It is computed from the catalogue alone and lives in `pp-semantic-model`, beside the check that uses it.

## Subjects are dimensions

A condition says "this field has that value". Two implementations on two datasets have two fields. They can only be said to filter by the same thing if something says the fields mean the same, and the meta-model has that: a field stands for a dimension, by the dataset or, overriding it, by the view. So a condition's subject is the dimension where there is one, and the dataset and field where there is none.

The same holds for the time a metric is counted by.

## Place and logic

Two implementations on two datasets differ at every leaf: another dataset. That is not a different meaning; it is what a second implementation is for. And no definition can show that two tables hold the same quantity. So a difference of `source` is kept apart from the rest:

- It is listed, in the binding file and for a reviewer.
- It does not need a `deviation`, and a `deviation` given for it alone is refused, since the words would claim a difference the definitions do not show.
- Showing that the numbers agree is reconciliation, tier 3.

Every other kind is a difference of logic: the calculation, the aggregation or field on the same dataset, a condition, a shift, a window, the time.

## A stated deviation, both ways

The design said a difference is shown to the reviewer, who confirms it. There is no reviewer in the code yet. What can be held now is that the author knows: a difference of logic without `deviation` is refused, with the computed differences in the message, and a `deviation` without a computed difference is refused too. The text is carried into the binding file beside the computed list, so that whoever reads a number can see both.

The primary has no `deviation`: it is what the others deviate from. That is a rule of one document and is in the first tier.

## Rules added

| Rule | When |
| --- | --- |
| `no_primary` | Two or more implementations that are not deprecated, none primary. Reported once, at the first |
| `duplicate` | An alternative equal to the primary in effective definition, profile (grain, freshness, exactness, tolerance) and coverage |
| `undeclared_difference` | A difference of logic and no `deviation` |
| `no_difference` | A `deviation` and no difference of logic |

Alternatives are compared with the primary and not with each other: with n implementations that is n comparisons a reviewer can read, and two alternatives that agree with the primary agree with each other.

## Not done

- **Arithmetic is compared as written.** `a + b` against `b + a`, or `x / y * 100` against `100 * x / y`, is an `expression` difference. Normalizing is possible and invites its own mistakes; a stated deviation ("the same, written otherwise") is honest and cheap. Recorded as open.
- **An expression field** is compared by name. Two datasets with a field of one name and other expressions that both stand for one dimension are taken to mean the same, on the word of whoever mapped them.

## Risks

- A catalogue that passed before can fail now: several implementations without a primary, or two that differ silently. That is the purpose; the examples needed no change but one test that broke a primary on purpose.
- The text of a definition is in the binding file and in messages. It is for people. Programs compare the value, not the text.
