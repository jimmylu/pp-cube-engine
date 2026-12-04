# pp-semantic-check

The data checks of assets: what the first two tiers of validation cannot say, because it is a matter of the data. That a grain identifies one row, that a join reaches one row, that a metric returns what its baseline holds, and that two implementations of one business metric agree where both cover.

```sh
ppcube-check plan --repository assets --line claims --from 2026-01-01 --to 2026-06-30
ppcube-check run  --repository assets --line claims --from 2026-01-01 --to 2026-06-30 \
                  --connections connections.yaml --report checks.json
```

`plan` prints every check and the Cube query it would ask, and reaches no engine. `run` asks them on the engines of the connection file ([pp-semantic-execute](../pp-semantic-execute/README.md)), writes the report and exits with 0 only when every check ran and passed.

## The checks

| Check | Of | Asks | Passes when |
| --- | --- | --- | --- |
| `dry_run` | Every technical metric | The metric, by month, one row | The engine answers |
| `grain` | Every dataset | A count of rows by the fields of its grain, where it is more than one | No row comes back |
| `join_key` | Every join whose key in the target is not the target's grain; for one to one, also the key it comes from | The same, by that key | No row comes back |
| `baseline` | Every row of a technical metric's baseline within what it covers | The metric over the row's period and slice | The value is within the tolerance, a fraction of the expected one; zero expects zero |
| `primary` | Every alternative implementation | It and the primary one, by month, over the days and values both cover | Every month agrees: within the alternative's tolerance if it is approximate, else to nine digits |

A check is a Cube query on the projected model, compiled by the kernel for the engine it is asked on. It passes the same mandatory filters and dialect templates as any query; this crate writes no SQL. The count of rows the key checks need is a measure added to a copy of the model in memory.

## Which days

`--from` and `--to` are the days a grain is read over, by the dataset's first time field, and the days of a dry run. A dataset without a time field is read whole, and so is the target of a join. A baseline row is asked over its own period; the primary is compared over the days both implementations cover. The report gives each check's days, so that "holds in these days" is not read as "holds".

## The report

```json
{
  "schema": 1,
  "assets": "sha256 of the asset files, by path and text",
  "period": { "from": "2026-01-01", "to": "2026-06-30" },
  "passed": 16, "failed": 1, "not_run": 0,
  "checks": [
    { "id": "grain:datasets/payment_rows", "kind": "grain", "outcome": "failed",
      "detail": "(41) occurs 2 times" }
  ]
}
```

A failure says what was found: the key that repeats, the value against the expected one, the months that differ. A check that could not be asked is `not_run` with the reason: no connection for its data source, an engine that is not executed on (Doris, for now), no day or value in common with the primary, or the kind of failure the engine gave. No text of an engine, no SQL and no credential is in a report.

`assets` is `pp_semantic_release::assets_digest` of the files that were checked. `ppcube-release release --checks checks.json` keeps the report with the release and refuses one of other files; with `--require-checks` it releases only when every check ran and passed.

## Tests

`cargo test` plans, judges and reports against answers written in the tests. `tests/engines.rs` runs every check on a real Presto and a real Druid with the conformance fixture, and then with four faults, one for each kind of check that reads data; it is started by hand, as its first lines say.
