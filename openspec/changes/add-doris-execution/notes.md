# Notes

Paused by the owner on 2026-12-06, before a proposal: "暂缓 Doris，先做指标服务". This branch holds work in progress that is **not checked**: it compiles, its tests do not all pass, and it is not to be merged as it is.

## What was found, on Doris 2.1.8 from the image the engine tier pins

- The answer to `COM_STMT_PREPARE` is 10 bytes: status, statement id, columns, parameters, one filler. MySQL's protocol has 12; the two bytes of the warning count are missing. Columns and parameters are both stated as 0, also for a statement that has them.
- `mysql_async` 0.37.1 reads that answer with the parser of `mysql_common`, which wants 12 bytes, and fails: `can't parse: buf doesn't have enough data`. The blocking `mysql` crate shares the parser. Connecting, authenticating and a text query work with it.
- The Python connector the engine tier uses (`mysql-connector-python`, pure, `prepared=True`) tolerates the short answer, which is why the tier runs every manifest case through the prepared protocol.
- SQL-level prepared statements are not there: `PREPARE s FROM '…'`, `EXECUTE s USING @a` and `DEALLOCATE PREPARE` are syntax errors.
- User variables are there: `SET @a = 'text'`, `SET @n = 100`, and `@a` in a query.
- A fresh Doris has the account `root` without a secret and refuses any other with 1045 28000.

## Clients compared, against this repository's `deny.toml`

| Client | New crates | Licences and advisories |
| --- | --- | --- |
| `mysql` 28 with rustls | 29 | Fails: `webpki` 0.22.4 has no licence field; `rustls-pemfile` is unmaintained (RUSTSEC-2025-0134) |
| `mysql` 28 without TLS | 27 | Passes; no encrypted connection |
| `mysql_async` 0.37.1 with rustls and ring | 21 | Passes |
| A client written here | 1 (`sha1`) | — |

## The ways on, as put to the owner

1. A minimal client written here: handshake, native-password authentication, the TLS upgrade, the prepared binary protocol, tolerant of the short answer. The SQL goes unchanged and the values apart, as in the engine tier. About 500 lines of protocol and authentication to own.
2. `mysql_async` with user variables: `SET @p1 = …`, then the compiled SQL with each placeholder replaced by `@pN`. A maintained client; but the SQL text is rewritten, values are escaped here, and whether a variable compares as a parameter does would have to be shown on the manifest cases.
3. Wait. Chosen.

## What is on this branch

- `Engine::Doris` connections written `mysql://` or `mysqls://`, the rule for a secret extended to them, and `ca_file`. Independent of which client is used; the existing tests of the connection file still name a Doris data source by `http://` and fail until they are changed.
- `src/doris.rs` on `mysql_async`: works up to the prepare and no further. To be replaced, or reduced to the text protocol, depending on the way chosen.
- `tests/engines.rs`: a Doris test, `P1-RUN-008`, which no spec names yet.

## To continue

- Doris can be run by hand on a Mac's Docker: `docker run --rm --privileged alpine sysctl -w vm.max_map_count=2000000`, then drive `scripts/engines/doris-container.py` with its `suite` replaced, as the engine tier's own containers.
- A newer Doris may send the full answer; that was not looked at. The production version is 2.1.8.
