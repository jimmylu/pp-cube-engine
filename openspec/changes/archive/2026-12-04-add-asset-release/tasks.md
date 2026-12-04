# Tasks

## 1. The release

- [x] 1.1 `build`: asset files to the files of a release (`build.rs`); verified by P1-REL-001 and P1-REL-005.
- [x] 1.2 `Repository`, `Directory`, `read_assets`, `publish` (`repository.rs`); verified by P1-REL-002 to P1-REL-004.
- [x] 1.3 The tool `ppcube-release` (`main.rs`); verified by P1-REL-006.
- [x] 1.4 The compile service's own store loads a published release; verified by P1-REL-002, and by starting the service binary on a released directory by hand.

## 2. Documents

- [x] 2.1 `crates/pp-semantic-release/README.md`, `README.md`.
- [x] 2.2 `docs/design/semantic-layer.md` 0.9 and `engine-kernel.md` 0.7 with their translations; verified by the tests that hold the design to the workspace and to its translations.

## Workflow follow-up

- Archived in the same pull request.
- `AGENTS.md` and the glossary name two libraries of the layer; a third crate exists after this change. Harness paths, in a pull request of their own.
- Next: the effective definition; or a bucket as a repository.
