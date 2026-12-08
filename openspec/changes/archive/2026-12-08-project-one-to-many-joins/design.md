# Design

## The word in the meta-model
The relationship is a closed set in the shape of a dataset (`kinds.rs`), and the typed asset has its own enum (`asset.rs`); the JSON Schema is derived from the shape, so adding the word in one place keeps loading, the typed asset and the schema in step, which the test of P1-META-012 holds. Nothing else in the meta-model knows relationships: the rules of a dataset are about names, join keys and targets.

## What the projection writes
The projection already writes one Cube join for each join of a dataset, with the condition built from the join keys. It maps the relationship; `one_to_many` now maps to the kernel's `one_to_many`. The kernel validates the projected model, and its rule of a primary key at both ends is met by the projection as before: a dataset's grain is its primary key, so both ends of a join have one.

## Which side the data check asks
A join key identifies a row of one side, and which side has to be unique follows from the relationship:

| Relationship | Rows of the join | The side that has to be unique |
| --- | --- | --- |
| `many_to_one` | Many rows here meet one row there | The target |
| `one_to_one` | One row here meets one row there | Both |
| `one_to_many` | One row here meets many rows there | The side the join starts from |

The plan already asks the target, and the source as well when the join is one to one; a one-to-many join asks the source alone. The check is skipped when the key is already that side's grain, as it is for the other two, since the grain check asks it. The id of a source-side check stays `join_key:datasets/<from>-><to>:source`.

The design says the data check of a join key "asks about the side that has to be unique, which for `one_to_many` is the side the join starts from". This is that, and the table above is why it is not the target: a fact row may meet many dimension rows only if the dimension key repeats, which a `one_to_many` join does not promise.
