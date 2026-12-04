# Proposal

## Why
The three design documents had drifted from the code. The two engine documents were last revised before the first semantic crates existed, and partly before the kernel itself was finished: one showed a facade interface and a per-thread planner cache that were planned and never built; both wrote the metric service and an execution component, which are designed and not built, in the present tense. The semantic layer design had rows that the meta-model and the projection, built since, do differently. And three Chinese translations of the documents sat untracked in the working tree, one of them four versions behind.

## What Changes
- `docs/design/engine-kernel.md` 0.6: a header; the structure (5.1, 5.3) with the eight crates and their real dependencies, the service drawn as the host and not as part of the pure function; the facade listing (6.4) as the code has it; the thread model (6.5) without the cache that was not built; the service by its parts (6.8); chapter 7 with a column for what exists.
- `docs/design/engine-design.md` 0.6: what "the kernel" is in crates; "is to be" where the metric service and execution were written as existing; who calls the kernel today; cross-references to the appendix name its document.
- `docs/design/semantic-layer.md` 0.8: rows corrected to the meta-model and projection as built (dimension, measure, field, the binding file, the profile); 8.1 names the compile service and the conformance crate; 8.2 says what the model store admits today and that a snapshot does not fit a version directory as it is; two open questions added.
- `docs/design/cn/`: Chinese translations of the three documents, brought to the same versions.
- A test holds the design to the workspace: every crate is named in the kernel design's tree, and each document has a translation with the same headings.

## Non-goals
- No behaviour, no code but the test.
- No new design decisions. Where the audit found something undecided, it is recorded as open.
- `AGENTS.md` and the glossary, which are harness paths.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
None. This change states no requirement: it corrects documents.

## Impact
`docs/design/` (three documents revised, three translations added), one test in `crates/pp-cube-conformance`. No SQL output changes; no golden changes.
