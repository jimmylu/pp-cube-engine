# Notes

## Done

- `pp-semantic-release`: build, publish, and the tool.
- The layout of a business line: `assets`, `releases`, `models`.

## Verified

- `cargo test -p pp-semantic-release`: 6 tests. The service's `StoreSync` scans a published directory, offers the version with the release's digest and compiles a metric.
- By hand: `ppcube-release release` on the example assets, then the service binary started with `--model-store` on that directory reported one model version and logged it as loaded.
- The test that holds the design to the workspace failed until the new crate was in the kernel design's tree, in both languages.

## Not verified

- A mounted share: the tests use the local file system.
- Two releases racing for one version.
- The projected model of a release on an engine; the conformance cases execute a projection of other assets, not a release.

## Learned

- The store was built with this in mind: its description reserves the names beside `models`. The open question had an answer in the code.
- `Directory::list` returns keys in the order of their names, which is not the order kinds refer to one another; `build` sorts for itself and does not depend on either.

## Open

- Assets shared between business lines: design chapter 11, question 8.
