# Design

The design is the three documents under `docs/design/`. This file records how they were written and the decisions behind them.

## The owner's decisions (2026-12-01)

1. Model management, permission enforcement, execution and the execution basis belong to this project.
2. Business metrics and dimensions are a new layer above the kernel, reused globally. The kernel's Cube contract is not extended.
3. An object-storage repository is the authority for assets. A database is the index and holds other information about assets.
4. Apache Spark is not in scope for now.
5. The unified context service for agents is a separate service. This project projects released content into it one way and serves by stable identifier; it offers no search or recall to question-answering agents.
6. All writes go through one authoring interface. An authoring agent is one caller of it, not its only user.
7. The layer is developed as a new system. Conversion of existing data is a synchronizing program developed last.

## Choices made in writing

1. **A separate document for the layer, and the kernel documents kept.** The kernel's design stays true and useful on its own: its contract, its crates, its acceptance. Folding it into a larger document would bury the one part that exists.
2. **The kernel documents were revised to what was built, not only to the new scope.** Version 0.4 said the dialect templates were unverified, that B1 would be limited on Druid, and that the adapter would be copied from upstream fixtures. None of that is so any more, and a design that is wrong about the present cannot be trusted about the future.
3. **A section on the upstream dependency.** The question a wider scope raises first is whether the part that depends on Cube has to change. The answer is in kernel design 6.10: how upstream is used does not change and nothing new falls on it; the dependency has widened in three places since 0.4 (the project's own templates, two places that read the planner's output, more of the planner in use) and narrowed in one (no private conventions inside the Cube contract).
4. **"Projection must produce a valid Cube model" is stated as a hard constraint**, in both documents. It is what keeps the comparison with Cube Core possible and an upstream upgrade judgeable, and it is the limit within which the layer above is free.
5. **Existing data is the last phase and nothing depends on it.** The earlier design planned conversion rules for existing definitions as an input. With decision 7 they are out of the design; phase P5 converts into the same change units and validation as anything else.
6. **Neutral names.** The repository is public. Other systems are named by what they do: the context service, an identity and permission service, an authoring agent.
7. **No requirement, no scenario.** The change adds no behaviour, so the change folder states `skip_specs: true`. Requirements come with the changes that build each capability.
8. **A test for the figures.** The design quotes counts from the execution manifests (85, 82; 55, 3, 24). A test recomputes them and requires the sentences that state them, so a new case or a changed relation has to change the design in the same change. It also keeps the order of phases, existing data last.

## Risks

- A design can run ahead of what is built. Every document says in its head what is implemented and what is not; the README's status paragraph is rewritten to what exists.
- The cost of moving the upstream pin is unmeasured, and the coupling is larger than when the pin was set. Listed as open.
