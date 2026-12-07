# Proposal

## Why
The product design had nine open questions. The owner asked for each to be discussed with a recommendation, decided them on 2026-12-07, and chose to keep polishing the prototype as the next step.

## What Changes
- `docs/design/product.md` 0.5, with its translation: the nine decisions in chapter 15, and each where it belongs. Drafts and change units in a database, with export and import as asset files, and who approved written into the record of a release (8.1, 9.2). When a grant needs a second domain owner, and that a scope is not stated by time (10.3). Restricted metrics (4.1, 6.1). Confirmation by how sure the assistant was (7.2). The model as the deployer's, and what does not go to it (7.4). The text of an asset edited, in two steps (5.1). The language and the front end's technology, at the end of chapter 13.
- `docs/design/semantic-layer.md` 0.22, with its translation: decision 18 on where drafts live, and 8.2 to match.
- `docs/design/prototype/`: a restricted metric; a second domain owner and a grant that waits for one; confirming together only what the assistant was sure of; the text of an asset edited and a text imported as a draft; a change unit exported as files; who approved in the record of a release; the model shown in the assistant's settings and beside what it wrote.

## Non-goals
- A scope by time: decided against.
- Any code of the front end or of what it needs behind it.

## Decisions of the owner recorded here
The nine of chapter 15, numbers 10 to 18. Eight follow the recommendation; on a scope by time the owner chose not to support it, where a lower bound had been recommended.

## Impact
Design documents and the prototype. No crate changes, and no behaviour.
