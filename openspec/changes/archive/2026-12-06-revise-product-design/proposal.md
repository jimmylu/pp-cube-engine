# Proposal

## Why
The owner reviewed the product design 0.1 on 2026-12-06 and asked for three things. The whole process from modeling to publishing for datasets and analysis views was missing: 0.1 had them as one row of a table. The prototype did not show agents and people defining things together, for metrics, datasets, views and the rest. And, not limited to these two, the prototype has to cover the product as comprehensively as possible, to the standard of a production capability; the building itself can be spread.

## What Changes
- `docs/design/product.md` 0.2, with its translation: six workspaces and a home; a chapter on modeling from tables to an analysis view (the chain, data sources and tables with profiles, dimension, dataset in five steps, analysis view by join paths, what is generated, lineage and impact, from modeling to publishing); a chapter on working with an agent (suggestions by field with source and confidence, who wrote what and confirmation, an agent drafting a whole change with a bounded repair, what is not among an agent's tools, proposals from operation, reviewing an agent's work); admission checks and the record of a release; requests for access and service accounts; executions by number; what each page needs behind it; delivery in steps and in parts that can be built apart.
- `docs/design/prototype/`: rewritten to cover every page of the design, as seven scripts with made-up data; an actor that is the authoring agent beside the six people.
- `docs/design/semantic-layer.md` and its translation: one reference to a chapter of the product design that moved.

## Non-goals
- Any code of the front end, or of what it needs behind it. Chapter 12 of the design lists that; each part is its own change.
- A model behind the prototype: what the agent says there is written beforehand.
- The deferred items #140 to #149, and execution on Doris.

## Decisions of the owner recorded here
- The design covers the whole process from modeling to publishing for datasets and analysis views.
- The prototype shows agents and people defining things together.
- The prototype covers the product to the standard of a production capability; the building can be spread.

## Impact
Documents and a prototype under `docs/design`. No crate changes, and no behaviour.
