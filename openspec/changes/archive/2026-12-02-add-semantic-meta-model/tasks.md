# Tasks

## 1. The meta-model

- [x] 1.1 The language of structure, its check and its JSON Schema (`shape.rs`, `format.rs`); verified by P1-META-002, P1-META-004 and P1-META-012.
- [x] 1.2 The structure of the five kinds (`kinds.rs`) and their types (`asset.rs`); verified by P1-META-001 and P1-META-013.
- [x] 1.3 The expression grammar (`expr.rs`); verified by P1-META-006.
- [x] 1.4 The rules inside one document (`rules.rs`); verified by P1-META-005 and P1-META-007 to P1-META-011.
- [x] 1.5 Loading, with a key written twice refused (`load.rs`); verified by P1-META-003.
- [x] 1.6 The kernel's operators; verified by P1-META-014, which stops compiling when the kernel gains one.

## 2. Examples and documents

- [x] 2.1 Example assets in `tests/assets/`, every stated key written at least once; verified by P1-META-013.
- [x] 2.2 `crates/pp-semantic-model/README.md`, `README.md`, `docs/design/semantic-layer.md` 0.4; verified by the check script.

## Workflow follow-up

- Archived in the same pull request.
- The glossary and `AGENTS.md` say that nothing above the kernel exists; after this change the meta-model does. They are harness paths and travel alone.
- Next: tier 2, the rules that need the other assets: a catalogue of loaded assets, and every name resolving in it.
