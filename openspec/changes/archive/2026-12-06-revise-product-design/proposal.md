# Proposal

## Why
The owner reviewed the product design twice. On 2026-12-06, of 0.1: the whole process from modeling to publishing for datasets and analysis views was missing; the prototype did not show agents and people defining things together; and the prototype has to cover the product to the standard of a production capability, with the building spread. On 2026-12-07, of 0.2, which answered that: the style of the pages does not meet AI native and has too much of an AI flavour; the product's features and its prototype are to be planned again with Databricks' product as the reference.

## What Changes
- `docs/design/product.md` 0.3, with its translation. One workspace: a sidebar, a search, a catalog with one page and the same tabs for each object, one editor with a form and its text, and an assistant docked beside the work. A section says what is taken from the reference and what is not. The chapters on modeling from tables to an analysis view, on the assistant (a panel with the object of the page as its context, changes proposed as differences to accept, descriptions and repairs in place, a whole change drafted, what it cannot do), on change units, admission and release, on access and on operations follow that frame. What each page needs behind it, and delivery in steps and in parts that can be built apart.
- `docs/design/prototype/`: rewritten in that frame and in a plain look, nine scripts with made-up data; an agent outside the product as an actor beside the six people.
- `docs/design/semantic-layer.md` and its translation: one reference to a chapter of the product design that moved.

## Non-goals
- Any code of the front end, or of what it needs behind it. Chapter 12 of the design lists that; each part is its own change.
- A model behind the prototype: what the assistant says there is written beforehand or put together from the assets.
- Asking data in words, spaces tuned for it, dashboards, notebooks, compute: not taken from the reference.
- The deferred items #140 to #149, and execution on Doris.

## Decisions of the owner recorded here
- The design covers the whole process from modeling to publishing for datasets and analysis views.
- The prototype shows agents and people defining things together, and covers the product to the standard of a production capability; the building can be spread.
- The features and the prototype are planned with Databricks' product as the reference, from its public documentation.
- The pages are plain.
- Conversation and the assistant are for the authoring side only; a number is asked by a structured query.

## Impact
Documents and a prototype under `docs/design`. No crate changes, and no behaviour.
