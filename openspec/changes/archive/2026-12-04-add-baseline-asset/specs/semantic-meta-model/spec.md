## MODIFIED Requirements

### Requirement: Asset documents
The meta-model SHALL load one document of a stated kind (dimension, logical dataset, analysis view, business metric, baseline, technical metric), written as YAML or JSON, into a typed asset carrying its id and version. It SHALL report every fault of the document together, each with the path of keys from the top of the document, a stable rule and a message. A key the kind does not have SHALL be a fault. It SHALL read no other asset.
#### Scenario: P1-META-001 A document of each kind
- **WHEN** a complete document of each of the six kinds is loaded, as YAML and as JSON
- **THEN** each becomes an asset of its kind with the id, version and content of the document, and the two notations give the same asset
#### Scenario: P1-META-002 Several faults in one document
- **WHEN** a document has an unknown key at the top and inside a list, a missing key, a value of the wrong kind, a word outside its set and a number too small
- **THEN** all are reported at once, each at its path with its rule, and the message of an unknown key names the keys there are
#### Scenario: P1-META-003 Text that is not a document
- **WHEN** the text is not well formed, writes a key twice, has a key that is not text, or is not an object of keys
- **THEN** loading reports one issue, of rule `syntax` or `type`, and no asset

## ADDED Requirements

### Requirement: Baseline documents
A baseline SHALL name one business metric, say in words where its values come from, and hold at least one row: a period of two days, a slice that gives one value for each of any number of dimensions, and a number. A period SHALL NOT end before it starts, and a period and a slice SHALL have one value. What a technical metric names as its baseline SHALL be an id.
#### Scenario: P1-META-015 A baseline
- **WHEN** a baseline is loaded, and then with a period that ends before it starts, two rows of one period and slice, a value in quotes, a period as a list, a slice key that is not a name or whose value is a list, a day badly written, an unknown key, a metric that is not a name, no source, and no rows; and a technical metric names its baseline in words
- **THEN** the baseline's rows carry their period, slice and value, and each fault is reported at its place with its rule
