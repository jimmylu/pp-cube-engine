## MODIFIED Requirements

### Requirement: A release to compute on
A release SHALL be opened by business line and version, taken only as names a release can have, so that neither is a path. It SHALL be refused when it is not there or has no model manifest, when its binding file is not the one its record names by digest, and when its model, assembled, has another digest than its record and manifest state. A refusal SHALL NOT repeat the storage's own words.
#### Scenario: P2-COMP-001 Opening a release
- **WHEN** a published release is opened; and then with a business line or a version that is a path, empty, hidden or not a name; a version that is not there, the release without its manifest, with a changed binding file, a changed model file, a changed manifest, a model file that is not a model, and without its record
- **THEN** the first has the digests its record states, its metrics and its model; a name that is not one is refused before anything is read; and each of the others is refused, saying which part is not what the record names
