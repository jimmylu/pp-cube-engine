# Proposal

## Why
The catalog, generated model and lineage pages of the product's first step need what a release holds, offered to a caller in another process. The interface is designed and decided (`docs/design/semantic-layer.md` 7.4, decisions 27 to 30); this change builds it.

## What Changes
- A new library, `pp-semantic-catalogue`: it opens a release's assets and holds them to its record; it answers with every asset and what it generates, with what the catalogue derives for each kind, with the references of the semantic model and what rests on what, with the files of the generated model, and with the records of a business line.
- A new service, `pp-semantic-catalogue-service`, the process `ppcube-catalogue-service`: `CatalogueService` over gRPC (package `ppcube.catalogue.v1`) with the five calls of 7.4, a token, the standard health check, a metrics endpoint, one line of log per admitted call, and releases opened once and kept within a bound.
- `deploy/catalogue-service.yaml`, the image's third binary, and `docs/deployment.md`.
- Design documents, each with its translation: `docs/design/semantic-layer.md` 0.29 (7.4 as built, 8.1, 8.3, chapter 9), `docs/design/product.md` 0.7 (chapter 12), `docs/design/engine-kernel.md` (the tree of 5.3 and the table under it).

## Non-goals
- Identity, permissions and row-level scope; drafts and change units; search; the structure and profiles of data sources and tables, which are read from engines; a version in effect; the History tab; a client library.
- Changing the metric service or the compile service. The catalogue service is a process of its own with a token of its own (decision 28) and shares no code with them.
- Any engine tier: nothing here reaches an engine, so no engine check is triggered.

## Capabilities

### New Capabilities
- `catalogue-service`: the assets of a release offered read-only over gRPC: the tree of objects, the page of an object with what the catalogue derives for it and the entries of the release's check report about it, the generated model, lineage, and the releases of a line. A release is held to its record; the listener is protected, the work is bounded and nothing of a definition is logged, as in the metric service.

### Modified Capabilities
None.

## Impact
- New crates `pp-semantic-catalogue` and `pp-semantic-catalogue-service`. The service uses the same gRPC stack, TLS provider and runtime as the metric service, so `Cargo.lock` gains no dependency.
- `Dockerfile`, `deploy/catalogue-service.yaml`, `docs/deployment.md`.
- Design documents and their translations.
- Baseline level and phase: inside P2, release and metric service; nothing of the kernel's baseline changes. Observable output: one new gRPC service and one new process; no existing output changes.
- `AGENTS.md` names the crates of the layer. It is a harness path, so it is left to a pull request of its own (rule 5).
