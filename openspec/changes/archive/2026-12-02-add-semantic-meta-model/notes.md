# Notes

## Done

- `crates/pp-semantic-model`: five kinds of asset, loading with all faults reported, the expression grammar, the JSON Schema of each kind.
- Twenty example documents of an insurance scenario.
- The design document records the decisions listed in `design.md`.

## Verified

- `cargo test -p pp-semantic-model`: 16 tests. The comparison of schema and loading judges every example changed in every place.
- No third-party package was added; `regex` is a development dependency already in the lock file.

## Not verified

- That the shapes of dimension, dataset and view are what the owner means. They follow the design's one line each.
- The schema against an independent JSON Schema validator. The test's own reader covers the keywords the meta-model writes.

## Learned

- Reading YAML straight into a JSON value keeps the last of a key written twice. The first test of it failed; the loader now reads into YAML's own value first.
- The first run reported `type` as an unknown key of a technical metric: the key that selects the case has to be counted among the known ones.
- Requiring every stated key to be written by an example found positions of an input with no example and made the corpus complete.

## Open

- Whether an author raises `version` by hand or the release plane assigns it. The document carries it either way; who writes it is for the change that builds change units.
