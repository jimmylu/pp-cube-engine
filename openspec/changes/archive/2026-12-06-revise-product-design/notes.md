# Notes

## Done

- The product design 0.3 with its translation: 0.2 answered the owner's review of 0.1, and 0.3 answers the review of 0.2 by planning the product again with a data platform's workspace as the reference.
- The prototype rewritten in that frame and in a plain look. 0.2 and its prototype were never merged; this replaces them in the same pull request.

## Verified

- The test of design documents: the document and its translation have the same headings (57) and version.
- The prototype, driven in headless Chrome over its debugging protocol: 79 pages as each of seven actors (553 visits), no exception and no empty page, and each actor is sent home from a page that is not theirs. Then the flows:
  - from a table, a dataset drafted by the assistant: six tools called, five differences and two questions; accepting one makes it the grain, recorded as the assistant's and confirmed by the person; one rejected, the rest accepted at once; the problems go from one blocking to none;
  - a grain of two distinct values is told as not identifying a row, as a finding of the third tier; descriptions of fields suggested in place, one taken and one ignored; the text view and the generated cube follow the form;
  - saved into a change unit, which cannot be validated while the assistant's two questions are unanswered;
  - a view lists its members; leaving a field makes its dimension one the view cannot reach; a description suggested on the object's page is taken into a draft;
  - a technical metric with a filter the primary has not shows a difference of logic and cannot be saved; the assistant proposes a tolerance and declines to write the deviation; a reconciliation by month against the primary;
  - lineage lists what a dataset's change affects; the generated model has seven files;
  - a whole change drafted from Home in nine steps leaves a change unit that cannot be validated while four items are unconfirmed and a question is unanswered; after confirming and answering nothing blocks it, and its author has no button to approve it;
  - admission shows nine checks holding; the release is a version not in effect; before effect a need for realtime data is refused, after it the realtime implementation answers (7,236, approximate) under an execution number, whose basis opens from the query history;
  - the analyst scoped by region is refused the realtime answer, is offered only her region as a filter, and gets that region's row (2,650) with the scope recorded;
  - a request for access is granted with the group's scope, is in the audit, and the analyst then gets the year-to-date values of that region; a domain owner views as the analyst under a bar with only the pages for asking;
  - an agent outside the product has Home, Recents, Catalog and Changes, a bar saying what it is, no assistant and no button on a change;
  - a finding of operation becomes a difference in the editor, and accepting it changes the draft.
- Pages looked at as screenshots: home, a table, the editor with the assistant, an object's page, an analysis view, lineage, who wrote, a change unit, releases, explore, the basis, metrics, access.

## Not verified

- The prototype in browsers other than Chrome, and on a narrow screen.
- How close the look is to the reference as it is today: it was built from the public documentation and from knowledge of that product, not beside it.
- Anything behind the pages: nothing of the front end is built.

## Learned

- What reads as "made by a model" is decoration and a mark of the agent on everything. An assistant reads as native when it is on the object of the page and its output is a difference to accept.
- "Who wrote this field" has to be kept in the draft, and confirmation is best tied to an act that already means reading: accepting a difference.
- A dataset holds what a cube has no place for; showing the generated cube as a tab answers "where is the cube" without offering one to edit.
