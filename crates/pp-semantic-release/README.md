# pp-semantic-release

A release: the asset files of one business line, checked and projected, written where the compile service reads model versions. The design is [Semantic layer design](../../docs/design/semantic-layer.md), 8.2.

```sh
ppcube-release check   --repository /mnt/semantic --line property/claims
ppcube-release release --repository /mnt/semantic --line property/claims --version 2026-12
```

`check` validates the assets and projects them, and writes nothing. `release` does the same and writes the version. Both print one line when they succeed. When they do not, every fault is on the error stream with its file or asset, and the exit code is 1; a command that is not understood exits with 2.

## What is where

```text
<business line>/assets/<kind>/<id>.yaml            what people and agents write
<business line>/releases/<version>/release.json    each asset by version and digest; the model's digest
                                  /bindings.json   for the metric service
                                  /assets/…        the definitions, as they were
<business line>/models/<version>/cubes/<cube>.yml  the projected Cube model
                                /views/<view>.yml
                                /manifest.json     written last
```

`<kind>` is `dimensions`, `datasets`, `views`, `metrics`, `baselines` or `technical-metrics`; a file is named after the asset it defines. A business line has one to three levels, as the model store has them.

The compile service started with `--model-store` on the same directory offers the version as `<business line>/<version>` once its manifest is there. It reads `models` only; `assets` and `releases` beside it are not its concern.

## What holds

- **A function of the files.** The same asset files give the same release, byte for byte, whatever order they are read in. `build` reads and writes nothing.
- **Written once.** A version that is in the repository, in part or in whole, is refused, and nothing is written.
- **Complete or not offered.** What was released is recorded first, the model after it, the model's manifest last. An interrupted release leaves files and no manifest; the service does not offer it, and its name stays taken.
- **Refused with a reason.** A file out of place, a document that is not valid, assets that do not hold together, and what cannot be projected are each reported with the file or the asset.

## As a library

```rust
use pp_semantic_release::{build, publish, read_assets, Directory};

let repository = Directory::new("/mnt/semantic");
let assets = read_assets(&repository, "property/claims")?;
let release = build("2026-12", &assets)?;
publish(&repository, "property/claims", &release)?;
```

`Repository` is three operations on keys and text: list, read, and create a key that does not exist. `Directory` is the one implementation here.

## What it is not yet

No change unit, approval or admission check stands in front of a release: the files in `assets` are what is released. It writes to a directory tree and not to a bucket by the S3 protocol, which the compile service already reads. Assets are those of one business line; nothing is shared between lines.
