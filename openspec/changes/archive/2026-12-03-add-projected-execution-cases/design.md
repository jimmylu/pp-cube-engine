# Design

## Into the model the tiers already execute

An engine tier takes one manifest a dialect: cases compiled against one model, each with a fixture and expected rows. The projected cubes and view are added to that model as "one deployment would hold them", and the cases to the list. No script of a tier changed: the three tiers execute the new cases, and the Cube Core comparison is given the whole model, the projected part included.

The alternative, a second manifest for projected models, would have needed every tier and the workflow to learn of it, for no gain in what is shown.

## Assets of their own

The meta-model's examples describe columns the insurance fixture does not have, and their names are those of the hand-written insurance model. The conformance crate therefore has its own assets, over four tables of the fixture as they are, with names of their own (`payment_rows`, `paid_claims`, `m_paid`).

## Expected rows

By hand from the eight payments of the fixture, as for every other case. One payment, of 50, is under the dataset's mandatory filter of at least 100; it changes the motor total from 5500 to 5450, so every case on motor shows that the filter is applied.

Two expectations are `null` on purpose: a derived `paid - expenses` where a line has no expense, and a change on a year where a line has no year before. A missing input gives no value. That is what the SQL means; whether a metric should treat a missing input as zero is a question for the meta-model, recorded in the notes.

## Druid

Druid's fixtures put a table's time column in `__time`, and the conformance crate rewrites the shared model for Druid by text. The rewrite learned the single quotes a projected model is written with. A deployment on Druid would state the column in the dataset: `expr: "{CUBE}.__time"`.

## What the runs showed

Run locally before delivery, and by the remote checks on the pull request:

| Check | Result |
| --- | --- |
| Presto tier | 94 cases, the nine among them, rows as expected |
| Cube Core comparison | Cube Core 1.8.28 loads the model with the projected part; SQL and parameters equal the kernel's for all 94 cases, results equal on Presto |
| Druid tier | 91 cases; for three of the nine Cube Core's SQL differs and Druid rejects it, as stated |
| Doris tier | 94 cases |

## Risks

- The text rewrite for Druid is by pattern. A projected model written differently would not be rewritten, and the test that reads the Druid model would fail.
- The conformance crate now depends on the semantic crates. It is verification, not kernel; no crate the service is built from depends on them.
