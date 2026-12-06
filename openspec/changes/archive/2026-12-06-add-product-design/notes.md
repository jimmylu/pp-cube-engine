# Notes

## Done

- The product design 0.1 with its translation, and a clickable prototype of it.
- The semantic layer design says where identity comes from and where access is granted.
- Ten deferred items recorded as issues #140 to #149, as the owner asked.

## Verified

- The test of design documents: the new document and its translation have the same headings and version.
- The prototype, driven in headless Chrome over its debugging protocol as six people, without an exception in the page:
  - an analyst scoped to one region asking by region gets that region's row only (2,650), is offered only that region as a filter, and the basis records the scope;
  - a need for realtime data is refused before the release that has a realtime implementation, with the reason;
  - a business metric's form validates while typing and disables saving on a fault; a text change is validated, submitted, and cannot be approved by its author;
  - a technical metric with a filter the primary has not shows a difference of logic and cannot be saved without the author's words;
  - the approver approves, releases a version that is not in effect, puts it into effect, after which the realtime implementation answers (5,718, marked approximate), and rolls back;
  - the same realtime query by the scoped analyst is refused: that implementation's view has no field for the scope's dimension;
  - the domain owner grants a metric with a scope, views as the analyst under a banner with only the Metrics workspace, and the audit has both;
  - the operator has Operations only.
- Pages looked at as screenshots: catalogue, implementations, explore, the basis, grants, among others.

## Not verified

- The prototype in browsers other than Chrome, and on a narrow screen.
- Anything behind the pages: nothing of the front end is built.

## Learned

- The kernel's security filters are exactly what a scope by dimension values needs; nothing above the kernel passes one yet.
- Stating a scope by dimensions makes the awkward case visible at once: an implementation that cannot be scoped. Better found in a prototype than in production.

## Open

- The six open questions of the design's last chapter.
