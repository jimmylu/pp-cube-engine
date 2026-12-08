# Proposal

## Why
The first step of the product, F1, needs the catalog, the generated model and lineage of a release behind its pages (`docs/design/product.md`, chapter 13). Today the assets of a release exist as files in the repository and as libraries: the catalogue, the effective definition, the differences and the projected model are computed by `pp-semantic-model` and `pp-semantic-projection` and written by `pp-semantic-release`, and nothing offers them to a caller in another process. The owner chose this read service as the next piece of work on 2026-12-08: the interface is designed first, then one change builds it.

## What Changes
- `docs/design/semantic-layer.md` 0.28, with its translation: 7.4, the assets of a release as a read-only service. What it reads and what it never reads, its calls, what it derives for each kind of asset, how lineage is read, where it runs (8.1, 8.3).
- `docs/design/product.md` 0.6, with its translation: the rows of chapter 12 for the catalog, the generated model and lineage, and the part of chapter 13 that stands behind them, say what the service offers once it is built.
- No code, no dependency and no golden snapshot.

## Non-goals
- Building the service. The change that builds it comes after this one is merged and the owner has read the open points below.
- Identity, permissions and row-level scope; drafts and change units; search; the structure and profiles of data sources and tables, which are read from engines and not from a release; a version in effect.

## Capabilities

### New Capabilities
None in this change. It states no behaviour, so its `.openspec.yaml` sets `skip_specs: true`.

The change that builds the service declares one capability, `catalogue-service`, with scenarios `P2-CAT-001` and following.

### Modified Capabilities
None.

## Impact
Design documents only. The check is the short one for documentation.
