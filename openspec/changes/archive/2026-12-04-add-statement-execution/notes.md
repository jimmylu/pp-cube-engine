# Notes

## Done

- `pp-semantic-execute`: connections, Presto, Druid, and a refusal for Doris.

## Verified

- `cargo test -p pp-semantic-execute`: 7 tests against stand-in engines.
- `tests/engines.rs` on Presto 0.296 and Druid 26.0.0 in containers from the pinned images, three runs, all passed. The containers were removed.
- The key names of the connection file, byte for byte, in the code, the tests and the README.

## Not verified

- A Presto or a Druid that asks for a secret: the real engines ran without authentication. The header is checked against stand-ins.
- `https` to an engine.
- Results of many pages or many megabytes.

## Learned

- The first loopback check was wrong twice over: it compared the host with its port still on, so `localhost:8080` was not this host, and it compared a prefix, so `127.example.com` would have been. The test of the first fault led to the second.
- Presto 0.296 reports an unknown column as `SYNTAX_ERROR`.
- The HTTP client's interface was used as the service's store uses it, and the crate compiled without a correction.

## Open

- Which MySQL client for Doris.
