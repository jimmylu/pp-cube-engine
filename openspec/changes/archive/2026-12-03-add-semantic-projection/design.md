# Design

## A crate of its own

`pp-semantic-projection` depends on the meta-model and on the kernel's model types, and on nothing else. The meta-model stays what runs in a form or an agent's tool; projection is the release plane's. Its tests take the kernel's compiler as a development dependency, which is how a projected model is shown to be one the kernel compiles.

## Where a metric's measure goes

A Cube view cannot define a measure, so every measure is in a cube and the view takes it in.

| Metric | Its measure is in | Why |
| --- | --- | --- |
| `simple`, `cumulative` | The cube of the input's measure | It is that measure, under another name, perhaps narrowed or windowed |
| An input with a filter | The cube of the input's measure | A Cube filter belongs to an aggregate |
| An input with a shift | The cube of the time member | The shift is by that member |
| `ratio`, `derived` | The view's root cube | The root reaches every dataset of the view |

A `simple` metric is a copy, not a `number` that refers to the measure. A copy is an aggregate, so another metric can filter or accumulate it; a reference is not.

## What was asked of the kernel, and held as golden files

The design listed two questions as not yet asked. Both, and three more that came up, are answered by the tests:

- A filter generated beside a measure compiles to the same SQL as a measure that carries the filter.
- A filter can name a field of another cube the measure's cube reaches, and brings its joins.
- A ratio whose sides are a measure and a measure of another cube, both shifted by a time member of the root, compiles to two aggregates merged on the keys.
- A shifted or accumulated metric without a period is refused by the kernel; the binding file says which metrics those are.
- A dataset with a grain of two fields is accepted as a cube with two primary keys.

## Decisions

| Decision | Reason |
| --- | --- |
| A mandatory filter is the cube's `sql`, not a filter the service adds | It holds for every caller, also one that asks the compile service directly |
| The `expr` of a measure names a field | SQL is then written in one place, the field; a measure and a filter on the same thing cannot drift apart |
| Values become literals in one function, by the field's data type; a text value with a backslash is refused | One engine reads a backslash as an escape and two do not |
| `notEquals` keeps rows without a value | The operator means that in a Cube query, and the design says a filter is the kernel's filter |
| Implementations are listed larger priority first | The design said "by priority" and not which way |
| A filter on a calculated input is refused | Pushing it down is a rewrite of every measure the calculation uses; not needed by any example, and open in the design |
| What cannot be projected is a finding, like a fault of the catalogue | One kind of answer for a person or an agent to act on |

## Risks

- **Compiled, not executed.** The SQL was read and is held as golden files. That it returns the right rows on Presto, Doris and Druid needs executed cases; the conformance tiers execute the kernel's own cases, not projected ones.
- Two paths of a view to one dataset. A reference to a measure of another cube is by the cube's name; with two paths the kernel chooses. The catalogue does not refuse such a view yet.
- The golden SQL is long. A change of the kernel's SQL changes it; that is the point of a golden file, and the cost of one.
