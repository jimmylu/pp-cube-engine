## ADDED Requirements

### Requirement: The binding file's dimensions, and reading it back
The binding file SHALL list every dimension an implementation names, with its name and type, and SHALL be read back to the value that was written. A file of another schema number SHALL be refused.
#### Scenario: P2-PLAN-005 The binding file of a release, read back
- **WHEN** the binding file a release wrote is read, written again, and read with another schema number and as text that is not the file
- **THEN** what is written again is the file byte for byte, every dimension an implementation names is listed with its name and type, and the other two are refused
