# Design

## Where the key is
The decision said: on an input, zero only, never on a denominator. Building it showed one more place where it has no meaning. A simple and a cumulative metric are their input: there is no calculation that would otherwise have no value, and the measure they project to is an aggregate, where a zero for "no value" would have to change what kind of measure it is. So the key is a key of an input of a calculation only: an input of a derived metric, and the numerator of a ratio. This is narrower than the decision as it was worded, and the design says so.

It is stated in the shape of the document, not as a rule on top of it: an input of a calculation has one more key than another input. The JSON Schema is generated from the shape, so a form and a model are not offered the key where it cannot be, and "the schema allows exactly what loading allows" holds without an exception. The cost is the message: on a denominator the key is reported as not a key there, with the keys there are, and not with the reason.

## In the effective definition
What an input expands to is wrapped: `(… or 0)`. It is around the whole of what the input is, which may be a metric and so a calculation, and not on each aggregate under it: the zero stands for the input having no value, not for each part of it.

Comparing two definitions, a wrapped side against one that is not is one difference of kind `fill`, and what is inside is then compared as it would be without it, so one change is not reported as a change of shape as well.

## In the projected model
Nothing is generated for the input itself. The measure of the calculation, a `number`, reads the input's member through `COALESCE(…, 0)`. Every engine has that function, and the kernel passes a measure's SQL through as it is.

Where it acts follows from where the planner puts the calculation. For a filtered input it is beside the aggregates, over the same rows: a group that has rows and none that pass the filter. For an input shifted in time the planner computes each side by itself and merges them on the keys of both; the calculation is over the merged rows, so a key that only one side has gets its zero. That is the meaning the design gives: where there is a row and the input has no value in it.

## Druid drops the zero of a filtered sum
The first run on Druid gave no value where the zero should be. What was found, on Druid 26.0.0, by running variants of the statement and reading the plans:

| Written | Druid's post-aggregation | Answer |
| --- | --- | --- |
| `COALESCE(sum(CASE WHEN c THEN x END), 0)` | `a0 - a1`: the `COALESCE` is gone | no value, wrong |
| `COALESCE(sum(x) FILTER (WHERE c), 0)` | `a0 - nvl(a1, 0.0)` | right |
| `COALESCE(max(CASE WHEN c THEN x END), 0)`, and `min`, `avg` | `a0 - nvl(a1, 0.0)` | right |

Both ways of writing the sum become the same filtered aggregator; only for the one written with `CASE` does the planner take the result for one that always has a value. Nothing written around it helps: `NVL`, a cast, `+ 0`, `CASE WHEN … IS NOT NULL`, an explicit `ELSE NULL`, `NULLIF(…, NULL)` and a subquery are all dropped the same way. Cube writes a filtered measure with `CASE`, so Cube Core's SQL for the case equals the kernel's and is as wrong on Druid.

Three ways out were put to the owner. A workaround, `COALESCE(NULLIF(x, <a number that cannot occur>), 0)`, works and would be in every engine's SQL for the sake of one. Writing Druid's filtered measures with `FILTER` cures it and changes the SQL of every filtered measure on Druid away from Cube Core's, which the comparison does not allow as it stands. The owner chose the third: refuse by name. It is what the layer does with what it cannot show correct, and Druid already has declared refusals.

So the dialect's data declares one more feature its engine cannot answer, and the adapter looks at the statement it is about to hand over: a `COALESCE`, `NVL` or `IFNULL` whose first argument is `sum(CASE WHEN`, in any case and spacing and through parentheses. It is a check of text, as the refusal of more than one SELECT is, because a measure's SQL is text to the kernel. It also refuses such a measure in a model written by hand, which until now Druid answered wrongly.

What follows above the kernel needs no code. A query for such an implementation on a Druid data source fails at the compile step with the reason. Its dry run in the data checks is not run, with the reason, so a release that requires the checks is not made with it.

## Executed
Two metrics among the executed assets, each the twin of one that was there, so the difference shows: paid less expenses gives property 300 where the twin gives nothing, and the change on the year gives liability 3400 and property 300 where the twin gives nothing. On Druid the second runs, and differs from Cube Core's SQL as its twin does, by the interval it shifts with; the first is refused there, and is in the list of what Druid's dialect does not compile.
