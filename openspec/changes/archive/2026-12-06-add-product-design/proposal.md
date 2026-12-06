# Proposal

## Why
The project is libraries, two services and command lines. A metric can be defined, released, computed and served, by an engineer who writes files and calls a service. Nobody else can use it, and two things a product needs were only mentioned: who a caller is and which rows they may see, and how a person who is not an engineer defines a metric. The owner said on 2026-12-06 to improve the product form as soon as possible: a complete front-end product design in which identity, row-level scope and the modeling functions of each stage are reflected and iterated; everything else to be recorded as issues (#140 to #149).

## What Changes
- `docs/design/product.md` 0.1, with its translation: who uses the product and for what; its five workspaces and every page; asking metrics; defining them through change units and forms; review and release; identity, roles, grants and row-level scope and how a scope reaches a number; operations; what each page needs behind it and whether it exists; the steps of delivery.
- `docs/design/prototype/`: a clickable prototype of it, three static files with made-up data, opened in a browser without a server.
- `docs/design/semantic-layer.md` 0.20, with its translation: who a person is comes from outside the layer and what they may see is granted inside it (decision 17), which replaces a line of 1.2 and of 7.3.
- The test that holds design documents to their translations covers the new one.

## Non-goals
- Any code of the front end, or of what it needs behind it. Chapter 9 of the design lists that; each part is its own change.
- The front end's technology.
- The deferred items recorded as #140 to #149.

## Decisions of the owner recorded here
- A person is authenticated by an identity provider outside the product; roles, the metrics a person may ask and their row-level scope are granted inside it.
- The design is delivered as a document and a clickable prototype.
- The first version serves those who ask metrics and those who define them together.

## Impact
New documents and a prototype under `docs/design`; one line of a test in `crates/pp-cube-conformance`; the top README. No crate changes behaviour.
