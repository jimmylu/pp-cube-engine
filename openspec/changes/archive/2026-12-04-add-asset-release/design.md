# Design

## Where a snapshot goes

The design's open question: a model version in the store admits only the Cube model's files, and a snapshot is definitions, model, binding file and digest. Two ways out were to widen what a version directory admits, or to put the rest beside it.

Beside it. The store's own description says that `models` is the one asset type the service reads and that "what lies under any other name at that place is left alone, for other kinds of semantic assets". A business line therefore holds `assets/`, `releases/<version>/` and `models/<version>/` side by side, and the service is not changed. Widening the version directory would have changed a rule of the service that operators rely on (an unexpected file fails the version) for no gain.

`releases/<version>/release.json` ties the parts together: each asset by version and digest, the model by the digest the service states for it, the binding file by digest.

## Pure build, thin publish

`build` takes text and returns text; `publish` writes. Everything that can be wrong with the assets is found by `build`, before anything is written, and `check` is `build` without `publish`.

## Written once, manifest last

The store treats a version without its manifest as still being written. So the order of writing is the record, then the model's files, then the manifest; an interrupted release is never offered. Its name stays taken: publishing refuses a version of which any file exists, since deciding whether left-over files are "the same release" would be guessing. Removing a half-written version is an operator's act.

A key is created only if it does not exist (`create_new`), so two releases racing for a name cannot both write a file. They can interleave directories; the check before writing and the refusal of existing keys make one of them fail, possibly after writing some files. That is the interrupted case above.

## A repository is three operations

List under a prefix, read a key, create a key that does not exist: what a directory tree and a bucket have in common, as the service's store already found. A directory is implemented. A bucket is the next implementation and needs a conditional write; the service's S3 code reads only.

## One business line

A release takes the assets under one business line. The service's versions are by business line, and so are a release's. Dimensions and business metrics shared between lines are in the design ("reused across datasets and engines") and not in this layout; the open question is restated for that.

## Why not through `PublishModel`

The service can take a model through its API. That would put the model in one replica's memory; the store is what every replica follows and what survives a restart. A release writes to the store.

## Risks

- Nothing stands in front of a release: whoever can write `assets` and run the tool releases. Change units and approval are P2.
- The model is written by `to_yaml` and read by the service's assembler. A test assembles the files and compares digests; if the two ever disagree, the service rejects the version by digest, which is the safeguard.
