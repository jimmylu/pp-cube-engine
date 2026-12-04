# pp-semantic-execute

Executes one compiled statement on an engine and returns its rows. The first code of the project that speaks to an engine; the compile kernel still does not.

```rust
use pp_semantic_execute::{execute, Connections};

let connections = Connections::load(Path::new("connections.yaml"))?;
let connection = connections.get("warehouse").unwrap();
// `compiled` is what the kernel returned for `connection.dialect()`.
let rows = execute(connection, &compiled, 10_000)?;
```

## What goes to the engine

Only what the kernel compiled. `execute` takes a compile result, not SQL text, so there is no way in for a statement written elsewhere.

| | Presto | Druid |
| --- | --- | --- |
| Protocol | The statement protocol over HTTP, pages followed to the last | The SQL endpoint over HTTP |
| The SQL | Unchanged, with its placeholders, as a prepared statement | Unchanged, as `query` |
| Parameters | Typed literals in `EXECUTE … USING`, never spliced into the SQL | A typed list beside the query |
| Session properties | The `X-Presto-Session` header | The query's context |
| Doris | Not executed on yet: its protocol is MySQL's. `execute` says so and sends nothing | |

`max_rows` is a limit, not a truncation: one row more is an error. A Presto statement that ends early is told to stop.

## Connections

A connection file names engines by data source. It holds no secret: it names the environment variable or the file that holds one.

```yaml
data_sources:
  warehouse:
    engine: presto
    url: https://presto.example.internal:8443
    user: ppcube-check
    password_env: PRESTO_SECRET
    catalog: hive
    schema: dw
    timeout_seconds: 60
  events:
    engine: druid
    url: https://druid.example.internal:8888
    user: ppcube-check
    password_file: /run/secrets/druid
```

A secret written into the file itself is refused. A secret is sent only over `https`, or to this host. A URL is an origin: a scheme, a host and perhaps a port. An account for checks should be able to read and nothing else.

## What an error says

A kind, and nothing of what the engine wrote: `Unreachable`, `Timeout`, `Status(code)`, `Engine { name }` with the engine's own category such as `SYNTAX_ERROR`, `Protocol(what)`, `TooLarge`, `Parameter(what)`, `Unsupported(engine)`. No message carries SQL, a parameter's value, an engine's text or a credential, and a connection shows that it has a secret, not which.

A next page that is not on the configured origin is not asked for, and no redirect is followed: the credential goes where the file says and nowhere else.

## Tests

`cargo test` runs the clients against stand-in engines, which record what they were asked. `tests/engines.rs` runs statements the kernel compiled on a real Presto and a real Druid; it needs them running and is started by hand, as its first lines say.
