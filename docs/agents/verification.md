# Verification

`scripts/check.sh` is the only definition of passing. Read the script for the exact steps of each mode.

## What a change needs

`fast` and `ci` first decide the scope of the change from the files it touches against `BASE_REF`, uncommitted and untracked ones included. `scripts/check.sh scope` prints the decision.

| Scope | When | `ci` runs |
| --- | --- | --- |
| Documentation only | Every changed file is under `docs/` or `openspec/`, or is Markdown anywhere. A prototype under `docs/` is documentation | Design documents against their translations; the tests in `crates/` that read documents, only if one of those documents changed; that a prototype's scripts parse; spelling; secrets; `openspec validate`; traceability; the harness-only rule |
| Full | Anything else: one other file is enough. Also when nothing changed, as on a push to main | Everything |

- The evidence line of a short run says `documentation only`, and names what it left out as skipped. It is not a full pass and is not reported as one.
- The documents that tests read are the design documents and their translations, the integration-testing guide and the integration kit's README (`TESTED_DOCS_RE` in the script). A change to one of them compiles and runs `cargo test -p pp-cube-conformance --test manifest --test kit`, and nothing else of the workspace. A test that starts to read another document adds it to that list in a harness change.
- What a short run does not prove: that code still builds, since it cannot have changed. If a document is wrong about the code (a crate missing from the kernel design's tree), the tests that read documents say so.
- In `t0`, the steps that fetch the upstream, install the toolchain and restore the build cache run only when the change needs a compiler.
- The `engines`, `clients` and `build` workflows start on paths; Markdown is taken out of their filters again, so a README under `crates/` starts none of them.

## Tiers

| Tier | Command | Where it runs | Blocks |
| --- | --- | --- | --- |
| T0 | `scripts/check.sh ci` | Every pull request | Merge |
| T1 | `scripts/check.sh conformance`: the kernel's Presto SQL against pinned Cube Core; `scripts/check.sh druid-container` compares the Druid SQL in the same run as its execution | GitHub `engines` workflow on pull requests that can affect engines; locally on demand | Milestone |
| T2 | `scripts/check.sh engines` (prepared Presto), `scripts/check.sh engines-container` (disposable Docker Presto) `scripts/check.sh doris-container` (disposable Docker Doris) or `scripts/check.sh druid-container` (disposable Docker Druid) | GitHub `engines` workflow on pull requests that can affect engines; locally on demand | Milestone |
| T3 | Generated SQL on real clusters, run by a person | Outside this repository | Milestone acceptance |

T1 compares the kernel's Presto SQL and its results with Cube Core at the release of the
upstream pin; see [cube-core.md](cube-core.md). The Presto and Doris tiers execute the live-compiled
execution manifest of `pp-cube-conformance`, the same cases on both engines; see
[engines.md](engines.md) and [doris-container.md](doris-container.md). The Druid tier
executes the cases its dialect compiles and compares each with Cube Core's Druid
dialect; see [druid-container.md](druid-container.md). `engines` exits 2
without PRESTO_URL, which is not a passing result. The container modes need a Docker
daemon and the pinned Rust toolchain and provision their own fixtures.

The Presto and Druid container tiers then run, on the same engine, the engine tests of
the crates above the kernel that speak to an engine: `tests/engines.rs` of
`pp-semantic-execute`, `pp-semantic-check`, `pp-semantic-compute` and
`pp-semantic-service` (P1-RUN-006, P1-CHK-006, P2-COMP-005, P2-SVC-007). The list is `ENGINE_TESTS` in `scripts/engines/manifest.py`;
a crate that gains such tests is added there. `cargo test`
ignores those tests, so these tiers are where they run; the evidence line states how
many passed. A failure names the test and nothing it printed. Doris has no such tests
until something executes on it. To run them by hand, start the engines, load the
fixture of the case `sl_paid_by_line` and follow the first lines of either file.
## Build checks

`scripts/check.sh image` builds the service image and verifies two containers made
from it. As the compile service, the image's default: an encrypted, authenticated
compilation through the example client, refusal of a caller without a token, the
metrics endpoint, a non-root user and a clean stop. As the metric service, one of the
image's other binaries named as the command: it starts, asks over TLS for its token, reads a
call from a caller that has it, counts both, runs as a non-root user and stops
cleanly; it is given no engine, and what it computes is proved in the engine tiers. It
needs Docker, openssl, curl and the Rust toolchain, publishes nothing and removes
the image afterwards. The `build` workflow runs it as `image`, and runs the whole
test suite on an aarch64 runner as `aarch64`. Both are slow, so on pull requests
they run only when a file that decides the build changes (the Dockerfile and its
ignore file, the Cargo manifests and lockfile, the toolchain, the image script,
`scripts/vendor-sync.sh`, the workflow); they run on every push to main, which is
where a change to the crates alone is covered. A failure on main is fixed forward.

`scripts/dev deliver` requires local `ci`, remote `t0`, remote `image` and `aarch64`
when the `build` workflow is triggered and, when the `engines` workflow is
triggered, remote `presto-smoke`, `doris-smoke`, `druid-smoke` and `cube-core`, and remote
`java-client`, `java-example`, `python-client` and `python-example` when the
`clients` workflow is triggered. It starts no local container and runs
no review; see [delivery.md](delivery.md). T0 remains Docker-free.
Results from T3 are recorded publicly only as pass or fail per scenario.

## Clients

| Command | Does | Needs |
| --- | --- | --- |
| `scripts/check.sh java-client` | Builds the Java client from the service's contract and runs its unit tests, on the JDK `JAVA_HOME` names | Maven |
| `scripts/check.sh python-client` | Installs the Python client into an environment of its own, built from the contract, and runs its unit tests against what was installed, on the interpreter `PYTHON` names (default `python3`) | Python with `venv`, network for pip |
| `scripts/check.sh java-example`, `python-example` | Runs `examples/insurance-analytics/run.sh` with that back end: the service image built from the checkout, Presto 0.296, and a back end that compiles, executes and checks its answers | Docker with Compose, openssl, the pinned upstream checked out, and the back end's language |

The `clients` workflow runs all four: `java-client` on Java 11 and
`python-client` on Python 3.9, the lowest versions the clients support, and the
example once with each back end. It runs on pull requests that change a client,
the example, the crates or templates, the deployment manifest, the Dockerfile
or the Cargo manifests, and on every push to main. None is part of `ci`: T0
stays free of Docker, a JVM and Python packages. What T0 holds about the
clients and the example are the Rust tests of `client-java` and
`client-python`, which need none of them.

A client check fails if no test ran. A failure of an example check prints the
last lines of the example's own output: which question, and what differed. Its
rows are the fixture's and its tokens are never printed. Reproduce with
`KEEP=1 examples/insurance-analytics/run.sh [java|python]` and ask the running
service or warehouse by hand.

## Release

A tag `v<version>` on main publishes the image and the GitHub release; see
[release.md](release.md). A pull request that changes the release workflow or
`scripts/release.sh` rehearses it without publishing.

## Tools

The Rust toolchain is pinned by `rust-toolchain.toml` and installs itself through `rustup`. `ci` mode also needs `cargo-deny`, `typos`, `taplo`, Python 3 for controller regression tests and, once `openspec/` exists, the `openspec` CLI at the version named in `scripts/check.sh`. `actionlint` and `gitleaks` run when installed and are reported as skipped when not. Versions used in CI are in `.github/workflows/t0.yml`.

## Reading a failure

The script stops at the first failing step and names it: `check ci: FAILED at "<step>"`.

| Step | Usual cause |
| --- | --- |
| `vendor` | `scripts/vendor-sync.sh` not run, or a file under `vendor/` was edited |
| `upstream` | The toolchain channel or `[patch]` section no longer matches the pinned upstream commit |
| `lockfile` | A dependency changed without `Cargo.lock`; a `Cargo.lock` change is labelled `risk:upstream` |
| `tests` with pending snapshots | A golden output changed; see hard rule 3 in `AGENTS.md` |
| `deny` | A new dependency brings a licence, source or advisory that `deny.toml` does not allow; changing `deny.toml` is a harness change |
| `traceability` | A scenario in `openspec/specs/` without a test, or a test naming an id that is in neither `openspec/specs/` nor the spec delta of an active change |
| `harness-only` | Harness files and other files in the same change; split it |

When the same step fails twice after two different fixes, that is a stop condition.

## Snapshot tests

Golden SQL is stored as `insta` snapshots. The check runs with `INSTA_UPDATE=no`, so a changed output fails instead of being rewritten.

## Scenario ids

A scenario title in a spec starts with its id: `#### Scenario: B0-AGG-003 Sum over one cube`. A test covers it with `// scenario: B0-AGG-003`. `scripts/traceability.sh` compares the two sets.

## Dependency license decision #50

The owner approved adding Zlib to the explicit SPDX license allowlist for the
gRPC code-generation dependency chain: tonic-prost-build -> prost-build ->
petgraph -> hashbrown -> foldhash 0.1.5. This permits the declared license,
not an unreviewed dependency or an advisory exception. Attribution and license
notices remain the distributor's responsibility. Other licenses still need an
explicit policy decision; do not automatically allow every new dependency.

This isolated harness change edits only the license policy and this record.
Product PR #51 keeps its own dependencies, implementation and acceptance gates.
After this prerequisite merges, resume its checks and cross-vendor review on
the final product head. SHA-bound validation evidence belongs in PR comments.
