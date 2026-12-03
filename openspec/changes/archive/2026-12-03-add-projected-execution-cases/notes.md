# Notes

## Done

- Nine execution cases on a projected model, in the manifests of the three dialects.
- `to_yaml` in the projection crate.

## Verified

- Locally, before delivery: the Presto tier (94 cases), the Cube Core comparison (94 cases equal), the Druid tier (91) and the Doris tier (94). The results are in the pull request's evidence.
- The existing goldens of the conformance crate gained 386 lines and lost none: no existing case's SQL changed by adding cubes to the shared model.
- The projected model's golden lost only keys without a value.

## Not verified

- A projected model on anything but the insurance tables of the fixture.

## Learned

- Every one of the nine cases returned its hand-computed rows on the first run on Presto, and Cube Core wrote the same SQL. The kernel executes hand-written models of these shapes for every pull request; the projection writes the same shapes.
- The first Druid run failed where it should: a case whose SQL leaves Cube Core's had not said so. The tier holds a case to its stated relation, and the T0 test names the three criteria (a full join, an interval, a rolling source).
- A test of the sources manifest requires that a case with security filters has a name starting with `security`; the case was renamed.

## Open

- A missing input of a derived metric gives no value. Whether the meta-model should let a metric say "count as zero" is for the owner.
