# Notes

## What was done

- `crates/pp-semantic-catalogue`: opens a release and holds it to its record (`open.rs`), the objects and what each generates (`objects.rs`), what is derived for each kind (`facts.rs`), the references of the semantic model with their closures (`lineage.rs`), and the records of a line (`records.rs`). `pp-semantic-model` gained `Catalogue::dimensions()`.
- `crates/pp-semantic-catalogue-service`: `proto/catalogue.proto` with the five calls of design 7.4, the handlers, the token, the health service, the metrics endpoint, the bounded cache of opened releases, one line of log per admitted call, and the process `ppcube-catalogue-service`.
- `deploy/catalogue-service.yaml`, the image's third binary (`Dockerfile`), `docs/deployment.md`, and a README for each crate.
- Design documents and their translations: `semantic-layer.md` 0.29 (7.4 as built, 8.1, 8.3, chapter 9), `product.md` 0.7 (chapters 12 to 14), `engine-kernel.md` 0.17 (the tree, the table and the diagram of 5.3).
- Tests: P2-CAT-001 to P2-CAT-007 on the library, P2-CAT-001 to P2-CAT-009 over gRPC, P2-CAT-010 on the process, P2-CAT-011 on the shipped manifest.

## What is open

- `scripts/dev deliver`, then the archive of this change in the same pull request.
- `AGENTS.md` does not name the two crates yet. It is a harness path, so it is a pull request of its own (rule 5).
- `openspec/specs/catalogue-service/spec.md` does not exist until the change is archived: the sync creates it from this change's delta.

## What was learned

- A view's fields reach dimensions both through a path's mapping and through the dataset's own field, so lineage of a view to a dimension is taken from `Catalogue::view_members`, not from the paths alone.
- Appending a newline to a file of the generated model does not change the model's digest: it is computed on the assembled model, not on the bytes. A test that changes a model file has to change something the model reads, such as a table name.
- The effective definition of a technical metric ends with the id of the time dimension (`by accounting_date`), not with the name of a member.
- A binding file's implementation is flat: `profile` and `coverage` are not nested under a key.
- The host code of a gRPC process (token, health, metrics, cache, drain) is now held in two crates. A later change can put it in one place.
