# Proposal

## Why
Assets can be written, checked and projected, and the projection can be executed. Nothing connects those to the compile service: its model store holds versions written by hand. Until something writes a projected model where the service reads, a definition cannot be served, and the design's snapshot has no place.

## What Changes
- A new crate, `crates/pp-semantic-release`:
  - `read_assets` reads the asset files of one business line from a repository;
  - `build` turns them into the files of a release, purely: the projected Cube model one cube or view a file with its manifest, a release record, the binding file and the definitions as they were;
  - `publish` writes them, the model's manifest last, and refuses a version that is there;
  - the tool `ppcube-release` with `check` and `release`.
- The layout of a business line in the repository: `assets/`, `releases/<version>/` and `models/<version>/` side by side. The model store and its rules are not changed; it already leaves alone what lies beside `models`.
- `docs/design/`: the semantic layer design 0.9 (8.2 as built; open question 8 answered and replaced), the kernel design 0.7 (a ninth crate), and their translations.

## Non-goals
- Change units, approval, admission checks, drafts against released assets.
- Writing to a bucket by the S3 protocol. The repository is an interface of three operations; a directory tree is its one implementation here.
- Switching replicas as a whole, rollback, retiring a release.
- Assets shared between business lines.
- Any change to `pp-cube-service`.

## Capabilities
### New Capabilities
- `semantic-release`: asset files to a model version the compile service offers.
### Modified Capabilities
None.

## Impact
New: `crates/pp-semantic-release` (library and binary). Changed: `docs/design/` and its translations, `README.md`, `Cargo.lock` (one more workspace member; no new third-party package). Phase P1, touching P2's release. The kernel and the service are not touched; no SQL output changes.
