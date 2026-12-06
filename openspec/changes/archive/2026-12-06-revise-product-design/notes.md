# Notes

## Done

- The product design 0.2 with its translation, after the owner's review of 0.1.
- The prototype rewritten to cover every page of the design.

## Verified

- The test of design documents: the document and its translation have the same headings (56) and version.
- The prototype, driven in headless Chrome over its debugging protocol: 54 pages as each of seven actors (378 visits), no exception and no empty page, and each actor is sent home from a page that is not theirs. Then the flows:
  - from a table, the agent drafts a dataset: five suggestions, one taken becomes the grain and is marked as drafted by the agent and confirmed; a grain of two distinct values is told as not identifying a row; the cube it generates is shown;
  - a view lists its members; leaving a field makes its dimension one the view cannot reach, with what follows;
  - lineage lists what a dataset's change affects: views, technical metrics, business metrics, groups, data checks;
  - the generated model has seven files;
  - an agent's run of nine steps leaves a change unit in draft that cannot be validated or submitted while four items are unconfirmed and a question is unanswered; after confirming and answering nothing blocks it;
  - admission shows nine checks holding; the release is a version not in effect; put into effect, the realtime implementation answers (5,718, approximate) under an execution number, whose basis opens from my queries;
  - the analyst scoped by region is refused the realtime answer, since that view has no field for region;
  - a request for access is granted with the group's scope, is in the audit, and the analyst then gets the year-to-date values of that region;
  - the agent has Home, Modeling and Changes, a banner saying what it is, and no button on a change in review.
- Pages looked at as screenshots: dataset editor, view editor, lineage, a change unit written by the agent, releases, among others.

## Not verified

- The prototype in browsers other than Chrome, and on a narrow screen.
- Anything behind the pages: nothing of the front end is built.

## Learned

- A dataset holds what a cube has no place for (grain as a claim to prove, the dimension a field stands for, mandatory filters as rules), and that is what the product's helpers rest on. Showing the projection beside the editor answers "where is the cube" without offering one to edit.
- "Who wrote this field" has to be kept in the draft, not derived later: confirmation, the gate on submitting and the admission check all read it.
