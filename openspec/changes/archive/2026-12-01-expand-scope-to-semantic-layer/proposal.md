# Proposal

## Why
The owner widened the scope of the project on 2026-12-01. It was a compile kernel: a Cube model, a query and a context in, SQL and parameters out, with model management, access decisions, execution and records left to a caller. It is now to be the whole metric semantic layer: defining logical datasets, dimensions and metrics, releasing them and serving metrics, with people and agents authoring through one path. The public design still described only the kernel, as it was planned before it was built.

## What Changes
- A new public design, `docs/design/semantic-layer.md`: scope and boundaries, principles, the three planes, the object model and its projection to the kernel's Cube model, authoring by people and agents, release, the metric service, components, storage, deployment, the order of work, the owner's decisions and what is open.
- `docs/design/engine-design.md` and `docs/design/engine-kernel.md` become version 0.5: the kernel's caller is the semantic layer in the same project; the model bundle is a projection that must be a valid Cube model; what was planned or unverified is replaced by what was built and measured; a new section states what the dependency on upstream Cube covers and what an upgrade has to check.
- `README.md`, `docs/guide.md` and `openspec/config.yaml` say what the project is becoming and what exists today.
- A test ties the figures the design states to the execution manifests.

## Non-goals
- No behaviour changes. No semantic-layer code is written in this change; it is delivered phase by phase in later changes.
- No conversion of existing data. The layer is designed as a new system; a synchronizing converter is the last phase.
- `AGENTS.md` still opens with "a Rust compile kernel". It is a harness path and travels alone.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
None. This change states no requirement: it records scope and design.

## Impact
`docs/design/` (one new file, two revised), `README.md`, `docs/guide.md`, `openspec/config.yaml`, one test in `crates/pp-cube-conformance`. No SQL output changes; no golden changes.
