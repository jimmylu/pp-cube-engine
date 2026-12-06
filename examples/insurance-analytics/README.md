# Example: an insurer's analytics portal

A property insurer's analysts open dashboards. Each dashboard question is a
Cube query; the portal's back end turns it into SQL through the kernel and runs
that SQL on the warehouse. This example is that back end, small but whole, and
it runs.

The Java back end also asks **governed metrics**: a question by business
metric, answered by the metric service, with no SQL in the portal's hands at
all. See [Asking a metric](#asking-a-metric).

```sh
scripts/vendor-sync.sh                      # once, to build the service image
examples/insurance-analytics/run.sh         # the Java back end
examples/insurance-analytics/run.sh python  # the Python back end
```

The first run builds the service image and pulls Presto, which takes several
minutes; later runs reuse both. It ends with `example: PASSED`, leaves nothing
running and removes the certificate and tokens it made. It needs Docker with
Compose and openssl, and for the back end of your choice a JDK 11 or later
with Maven, or Python 3.9 or later.

## What is in it

| | Stands for |
| --- | --- |
| `model-store/` | Shared storage a publisher writes. `property/models/2026-11/`: a Cube model, one cube or view a file, and a manifest. `claims/`: the semantic assets of a business line under `assets/`, and their release `2026-12` as `ppcube-release` wrote it, under `releases/` and `models/` |
| `docker-compose.yaml` | The compile service, started with the arguments of [deploy/kubernetes.yaml](../../deploy/kubernetes.yaml); the metric service, the same image started as its other binary with the arguments of [deploy/metric-service.yaml](../../deploy/metric-service.yaml); and Presto 0.296 as the warehouse |
| `metrics/connections.yaml` | Where the metric service finds the warehouse. Only that service is given it |
| `warehouse/insurance.sql` | The warehouse's tables: policies, earned premium, claims, reserves, payments, cessions |
| `warehouse/insurance.json` | The same rows as data, for any engine; the integration test kit loads them into Presto, Doris or Druid |
| `portal.json` | Four users, their row-level rules, their questions, and the answers worked out by hand; and under `metrics`, five questions by business metric with theirs |
| `app/` | The back end in Java, on [the Java client](../../clients/java) and the Presto JDBC driver |
| `app-python/` | The same back end in Python, on [the Python client](../../clients/python) and `presto-python-client` |
| `run.sh` | An operator: makes a certificate and tokens, starts both systems, runs the back end, stops everything |

## What happens for one question

1. **Who is asking.** The East region's manager has the rule
   `branches.region_name equals East`. The portal decides that from the user;
   the user never states it.
2. **Compile.** The back end sends the question, the model version, the
   dialect and the rule to the service over TLS with its read token. The
   service reads no data and knows no warehouse.
3. **Execute.** The back end prepares the returned SQL on Presto, binds the
   returned parameters, applies the returned session properties and reads the
   rows by the returned column names. Nothing of the answer is written into
   the SQL text.
4. **Cache.** Rows are kept under the returned fingerprint. When the first
   user's dashboard opens again, every question is compiled again (cheap) and
   answered from the cache: same model content, same question, same rules,
   same key.

The same question, `x_premium_paid_by_line`, is asked by the financial
controller and by the East manager. The SQL differs by the rule, the
fingerprints differ, and the manager sees two lines of business where the
controller sees three.

## Asking a metric

The second half of the Java run. The portal's code holds no view, no measure
and no SQL for these questions:

```json
{ "metric": "paid_losses", "dimensions": ["loss_line"] }
```

1. **The release.** The portal names the business line and the version,
   `claims` and `2026-12`. The metric service opens that release from the
   shared storage and holds it to the digests of its record.
2. **The plan.** The service finds the technical metrics that implement
   `paid_losses`, keeps those that can answer by `loss_line`, and takes the
   first by priority.
3. **Compile and execute.** The service compiles the plan with the kernel and
   runs it on the warehouse itself, through its own connection. The portal
   has no connection to the warehouse for this.
4. **The answer and its basis.** Rows come back named by `loss_line` and
   `paid_losses`, with what they rest on: the release, the implementation and
   what it computes, the statement's fingerprint. The portal prints it; a real
   one keeps it with the number it shows.

Two of the five questions are refused, and the portal shows what it does with
each. A year to date asked without a period is `NO_IMPLEMENTATION` with the
reason `period_required`: the portal asks the user for a period. A dimension
the release does not have for claims is `UNKNOWN_DIMENSION` at
`dimensions[0]`: the portal offers only what the release has.

The same release is also a model version of the compile service, `claims/2026-12`:
both services read one storage.

What this half does not show, because it is not built: the metric service does
not know who asks, so there is no row-level rule here and these are head-office
questions. A user with a rule still asks through the compile service, above.
The Python back end does not ask metrics: there is no Python client of the
metric service yet.

## What it shows a caller doing

- **Row-level security** through `securityFilter`, on a question over three
  facts: the rule reaches every fact.
- **Bound parameters** and **session properties**: `CompiledQuery.bind` and
  the JDBC driver in Java, `compiled.parameters` handed to `cursor.execute` in
  Python. The paged question needs
  `offset_clause_enabled=true` on Presto; the kernel says so and the back end
  sets it.
- **Rolling windows, a declared granularity, several facts, a view and
  ungrouped rows**: one question each, on a model of nine cubes and two views.
- **Two answers without SQL**, and what to do with each. A ratio of two facts
  written as one measure is a `QUERY` error: ask for both measures and divide.
  Year to date by quarter is `UNSUPPORTED` on Presto: offer it by month. Neither
  is retried.
- **Waiting at start.** The service reads its store when it starts and the
  warehouse answers a moment after it accepts connections; the back end waits
  for both instead of failing.
- **Checking itself.** Every answer is compared with the expected one in
  `portal.json`. A wrong row fails the run.

## What it leaves out

A real portal has users, sessions and a result cache that expires; here the
users are a file and the cache is a map. The warehouse is Presto's memory
connector with a few dozen rows. One replica runs, not three. The certificate
is self-signed for the run and the tokens are random; both are deleted with
`.run/`.

`crates/pp-cube-conformance/tests/example.rs` keeps this example true without
running it: its model must be the property-insurance scenario's, every question
must compile or be refused as `portal.json` says, and the expected answers must
be those of the executed cases. For the metrics: the assets of `claims` must be
the ones the execution cases are on, the release in the store must be byte for
byte what `ppcube-release` writes from them, every metric question must be
planned or refused as `portal.json` says, and the metric service must take the
arguments of the shipped deployment.
