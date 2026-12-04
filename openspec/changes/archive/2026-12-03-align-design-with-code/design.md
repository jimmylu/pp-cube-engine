# Design

## Method

A read-only audit compared each statement of the three documents with the code: names, structure and dependency direction, status (built or planned), what is missing, contradictions between the documents, and cross-references. Each finding was checked against a file before a line was changed. The corrections follow the findings; nothing else was rewritten.

## Three kinds of drift, and what was done with each

| Drift | Example | Correction |
| --- | --- | --- |
| A plan written as fact and never built | The per-thread planner cache; a facade with `validate` and a metadata function | The document says what the code does, and that the plan was dropped and why |
| A design written in the present tense | "The caller of the kernel is the metric service" | "Is to be", with who does it today beside it |
| A design overtaken by its implementation | The binding file's fields; a measure's `expr`; the dimension's keys | The row says what was built, and what of the design is not built yet |

## One finding that is a question, not a correction

The model store admits only the Cube model's files in a version directory, and the design puts the definitions and the binding file of a snapshot "beside the Cube model". Both cannot hold as written. The design now says so and lists it as open; choosing is for the change that builds the asset repository.

## Translations

The three Chinese files are translations, and the English is the original: a note at the top of each says so. They were brought to the current English by section, with code blocks and identifiers left as they are. A test compares the number of headings, which catches a section added to one and not the other; it does not check the wording.

## Why this is a change and not a harness pull request

`docs/design/` is not a harness path, and the check that harness changes travel alone would refuse a pull request that mixes the two. The design documents are product documents; they travel as a change.

## Risks

- A translation can be faithful in structure and wrong in a sentence. The owner reads Chinese and is the review.
- The test names crates, not their descriptions; a description can still go stale.
