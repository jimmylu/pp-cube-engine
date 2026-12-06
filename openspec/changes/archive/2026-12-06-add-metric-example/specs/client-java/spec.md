## ADDED Requirements

### Requirement: Runnable example of the metric client
The example SHALL hold a business line's semantic assets and their release as the release tool writes it, run the metric service from the same image with the arguments of the shipped deployment and a connection to the example's warehouse, and have its Java back end ask questions by business metric through the client, check each answer and each refusal against what the example states, and show the basis of an answer.
#### Scenario: P2-CLIENT-002 The example's metrics follow the repository
- **WHEN** the example's store, its questions by business metric, its services and its connection file are read
- **THEN** the assets of the line are those of the execution cases; the release in the store is byte for byte what a release of them writes, with nothing beside it; each question is planned by the implementation and with the columns the example expects, or refused with the code, place and reason it expects; two expected answers are those of executed cases; the metric service takes the arguments of the shipped deployment as the image's other binary; and its connection file holds no secret
