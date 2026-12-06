# Java client

Clients of the two pp-cube-engine services for Java 11 and later, in one artifact.
Each is the generated gRPC stubs of its service's contract and a small typed
layer over them, and neither executes anything.

- **`CubeEngineClient`**, of the compile service: a Cube query in, SQL and its
  parameters out. The caller executes the SQL. The rest of this page, from the
  next example on, is about it.
- **`MetricClient`**, of the metric service: a query by business metric in,
  rows and what they rest on out. The service executes. See
  [The metric service](#the-metric-service) below.

```java
try (CubeEngineClient kernel = CubeEngineClient.to("pp-cube-engine.internal:50051")
    .trust(Paths.get("/etc/portal/pp-cube-engine-ca.pem"))   // omit to trust the system's authorities
    .token(readToken)
    .build()) {

  CompiledQuery compiled = kernel.compile(
      Compilation.of("property/2026-11", "presto", queryJson)
          .timezone("Asia/Shanghai")
          .securityFilter(regionFilterJson)               // row-level rules of the caller's user
          .requestId(requestId)
          .build());

  try (PreparedStatement statement = warehouse.prepareStatement(compiled.sql())) {
    compiled.bind(statement);                             // never splice a value into the SQL
    try (ResultSet rows = statement.executeQuery()) { … }
  }
}
```

## What you get back

| | |
| --- | --- |
| `sql()` | One statement with `?` placeholders. Run it unchanged, on the engine of the dialect asked for |
| `parameters()`, `bind(statement)` | One value per placeholder, in order: `String`, `Double`, `Boolean` or `null` |
| `sessionProperties()` | Engine settings the SQL needs. Apply every one before executing |
| `columns()` | The result's columns: alias, the model member it stands for, its type, its granularity |
| `fingerprint()` | A key for caching. It covers the model content, query, dialect, timezone, security filters and kernel version, so it changes with every kernel version |
| `modelDigest()`, `kernelVersion()` | What produced the SQL |

## When there is no SQL

- `CompileRefusedException`: the service answered, without SQL. `kind()` says
  whose it is to fix: `MODEL`, `QUERY`, `UNSUPPORTED` (do not retry) or
  `INTERNAL`. The message names members and rules, never SQL or tables.
- `io.grpc.StatusRuntimeException`: the call failed. `NOT_FOUND` is an unknown
  model version, `UNAUTHENTICATED` a missing or wrong token,
  `RESOURCE_EXHAUSTED` a full service (back off), `UNAVAILABLE` and
  `DEADLINE_EXCEEDED` are worth one retry.

## Rules a caller keeps

- **Security filters are the caller's decision.** The kernel applies what it is
  given, where the query cannot widen it. Derive them from who the user is;
  never accept them from the user. The read token is therefore a trusted
  credential: it belongs to your back end, not to a browser.
- **One client, shared.** It is thread-safe and holds one connection. Several
  replicas behind a plain TCP balancer are spread by connection, not by request;
  see [deploying](../../docs/deployment.md).
- **Encrypted, with a token**, unless the service is on the same host:
  `plaintext()` is for loopback, and a token is never sent over it.

## The metric service

```java
try (MetricClient metrics = MetricClient.to("metrics.internal:50061")
    .trust(Paths.get("/etc/portal/metrics-ca.pem"))
    .token(readToken)
    .build()) {

  MetricAnswer answer = metrics.compute(
      MetricQuery.of("property/claims", "2026-12",
              "{\"metric\":\"paid_losses\",\"dimensions\":[\"loss_line\"],"
                  + "\"time\":{\"from\":\"2026-01-01\",\"to\":\"2026-03-31\",\"granularity\":\"month\"}}")
          .requestId(requestId)
          .build());

  for (List<Object> row : answer.rows()) { … }       // by answer.columns(): loss_line, time, paid_losses
  audit.keep(answer.basisJson());                    // what the numbers rest on
}
```

The query names a business metric and dimensions by their ids, never a view or
a measure; its JSON is described with
[pp-semantic-metric](../../crates/pp-semantic-metric/README.md). The release is
named by its business line and version; nothing says which version is in
effect yet.

| | |
| --- | --- |
| `compute(query)` | `columns()`: the id of a dimension or of the business metric, and its kind. `rows()`: a cell is a `String`, a `Double`, a `Boolean` or `null`; a time is `2026-01-01T00:00:00`, the start of its span; the metric is a `Double`. `basisJson()`: the release with its digests, the implementation that answered and why, the query, the statement by fingerprint |
| `check(query)` | The plan as JSON, without executing: the implementation, every implementation considered, the Cube query |
| `metrics(line, version)` | The business metrics of a release, each with its implementations in the order they are tried |
| `metric(line, version, id)` | One metric as JSON, its implementations side by side with what each computes |

When there is no answer:

- `MetricRefusedException`: the query cannot be answered as it is, and the same
  query will be refused again. `code()` says what is wrong (`UNKNOWN_METRIC`,
  `UNKNOWN_DIMENSION`, `TIME_DIMENSION`, `INVALID_QUERY`,
  `UNKNOWN_IMPLEMENTATION`, `NO_IMPLEMENTATION`), `at()` where in the query,
  and for `NO_IMPLEMENTATION` `consideredJson()` why each implementation does
  not fit.
- `MetricFailedException`: the query is fine and a step failed. `kind()` is the
  step: `RELEASE`, `NO_CONNECTION`, `COMPILE`, `EXECUTE` (the engine; may be
  worth a retry), `ANSWER`. The message carries no SQL and nothing an engine
  wrote.
- `io.grpc.StatusRuntimeException`: the call failed. `UNAUTHENTICATED` is a
  missing or wrong token, `RESOURCE_EXHAUSTED` a service computing as much as
  it may (back off), `UNAVAILABLE` and `DEADLINE_EXCEEDED` are worth one retry.

A code or a kind a newer service adds arrives as `UNKNOWN`, still as a refusal
or a failure.

The token admits a caller and does not identify one: every caller with it sees
what the service's engine account sees. It belongs to a back end, and the back
end decides what its own users may ask. The default deadline is ninety
seconds, since a computation waits for an engine.

A complete, runnable use is in
[examples/insurance-analytics](../../examples/insurance-analytics): the portal's
Java back end asks the metric service on a release in the example's store.

## Building

```sh
mvn -f clients/java/pom.xml install
```

The stubs are generated from `crates/pp-cube-service/proto/engine.proto` and
`crates/pp-semantic-service/proto/metric.proto` of this checkout; there is no copy of the contract here, and the artifact carries
the kernel's version. It is not published to a repository yet: install it
locally, or build it in your own pipeline. `GetMeta` returns the generated
`GetMetaResponse`; the other operations of the contract are reachable through
the generated `CubeEngineGrpc` stubs.

A complete, runnable use is in
[examples/insurance-analytics](../../examples/insurance-analytics).
