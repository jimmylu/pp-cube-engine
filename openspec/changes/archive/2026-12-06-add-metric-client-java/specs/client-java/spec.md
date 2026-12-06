## ADDED Requirements

### Requirement: Java client of the metric service
The Java client artifact SHALL hold a client of the metric service, generated from that service's contract in the same checkout beside the compile service's. It SHALL give an answer as columns by id and kind, rows of plain values and the basis; report a refusal with its code, its place and the considered implementations, and a failure with its step, each as its own exception and apart from a failed call; read a code or a kind it does not know as unknown; and refuse to send a token unencrypted.
#### Scenario: P2-CLIENT-001 The client follows the metric contract
- **WHEN** the client's build, the metric service's contract and the client's source are read
- **THEN** the build generates from the contract of the checkout without removing the compile service's stubs, the contract names `dev.ppcube.metric.v1` as its Java package, every refusal code and failure kind of the contract has its case in the client, every call of the contract is made, and a token over plaintext is refused
