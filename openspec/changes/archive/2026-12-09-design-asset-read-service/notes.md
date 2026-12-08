# Notes

## Done
- The interface of a read-only service for the assets of a release is designed: `docs/design/semantic-layer.md` 0.28, 7.4, with its translation; the rows of `docs/design/product.md` 0.6 that stand behind the catalog, with their translation.
- The change's `design.md` holds the detail: the sketch of the proto file, what each kind of asset derives, the table of references, what exists and what is new code.
- Decision 27 records what the owner decided on 2026-12-08: the interface first, then one change builds it; no identity and no permission.
- The owner answered the three open points on 2026-12-09, each as recommended: a process of its own, typed identifiers with documents as JSON strings, and a first build that carries the list of releases and the checks a release kept. They are decisions 28 to 30; 7.4 and chapter 11 say so.

## Verified
- The test of design documents: each document and its translation have the same headings and version.
- Every statement about what exists was read from the code on 2026-12-08: the record of a release lists each asset by kind, id, version and digest; a cube is named after its dataset, a Cube view after its analysis view, a technical metric's measure `<view>.<technical metric>`; the report of the data checks names an asset as `<directory>/<id>`; `Snapshot::open` holds the manifest, record, binding file and model to their digests.

## Not verified
- Nothing was run against an engine or a release: this change builds nothing.

## Open
- The change that builds the service starts when this one is merged.

## Learned
- A field's `expr` is documented as `{CUBE}.column` but the meta-model does not check that form, so a field's columns are read by scanning for it, and a field whose expression names none is left without a column.
- The product's History tab needs the records of a line, not an opened release: each record already lists its assets by version. It is left to a change of its own.
- The business metric's implementations are read from the binding file by both `GetMetric` and the catalogue's `GetObject`; both read the same file of the same release, so they cannot disagree.
