# semantic-meta-model Specification

## Purpose
State what a valid document of each kind of semantic asset is, report everything wrong with one, and give the JSON Schema that says the same, so that people and agents write assets against one contract.

## Requirements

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

### Requirement: Controlled values and formats
A value with a closed set of words SHALL be one of them. An id and every name SHALL be a lower-case letter followed by lower-case letters, digits and underscores; a path SHALL be names joined by dots; a day SHALL be written year, month, day; a length of time SHALL be a count and a unit of day, week, month, quarter or year. Text SHALL NOT be empty.
#### Scenario: P1-META-004 Values outside their set or format
- **WHEN** a technical metric has an id with capitals, a view with a space, an unknown freshness, a role in capitals, days written otherwise, a scope key that is not a name, a fractional priority, a version in quotes, a blank label, a window in words and a daily grain to date
- **THEN** each is reported at its key as `format`, `value`, `type` or `empty`, and the function that checks a format agrees with the pattern the schema carries

### Requirement: Technical metric types
A technical metric SHALL have a type of simple, ratio, derived or cumulative, and the type SHALL decide its further keys: `input`; `numerator` and `denominator`; `expr` and `inputs`; `input` with `window` or `grain_to_date`. An input SHALL be a name, or a name with `alias`, `filter` and `offset_window`. The expression SHALL be arithmetic on names, numbers and parentheses with `+ - * /` and nothing else. A technical metric MAY state a `deviation`, in words; the primary implementation SHALL NOT.
#### Scenario: P1-META-005 Keys by type
- **WHEN** a ratio carries `expr`, lacks its denominator or has an unknown key, a metric has an unknown type or none, or an input is a list
- **THEN** the foreign key is reported as not a key of that type, the others at their place, and what a type decides is not judged when the type is unknown
#### Scenario: P1-META-006 The expression grammar
- **WHEN** expressions with precedence, left association, negation, decimals and parentheses are parsed, and texts with a function call, SQL, a quote, a comparison, a dotted name, a capital, an unclosed parenthesis or two hundred nested ones
- **THEN** the former give the expected tree and the latter an error with the position of the fault
#### Scenario: P1-META-007 Expression and inputs
- **WHEN** a derived metric's expression names something that is no input, leaves an input unused, has two inputs of one alias, or does not parse
- **THEN** each is reported, at the expression or at the input, and a valid one carries its parsed expression and the alias of each input
#### Scenario: P1-META-008 What one key requires of another
- **WHEN** a cumulative metric has both `window` and `grain_to_date`, neither, or a shifted input; an approximate profile has no tolerance, an exact one has one, or a tolerance is negative; coverage ends before it starts; a filter's operator has no value where it needs one or a value where it takes none; the primary implementation states a deviation, or a deviation is blank
- **THEN** each is reported at the key concerned

### Requirement: Consistency inside a dataset
A dataset SHALL name each field and measure once. Its grain, its filters, its join keys and the expression of a measure SHALL name its own fields. A count SHALL have no expression and every other aggregation one. A distinct count, an average, a minimum or a maximum SHALL NOT be additive. A dataset SHALL join another once and never itself, by many-to-one, one-to-one or one-to-many.
#### Scenario: P1-META-009 A dataset
- **WHEN** a dataset breaks each of these rules, a measure aggregates something that is not a field, and one declares a many-to-many join
- **THEN** each is reported at its place, the join as a word outside its set
#### Scenario: P1-META-017 A one-to-many join
- **WHEN** a dataset declares a join to another dataset with the relationship `one_to_many`, as YAML and as JSON
- **THEN** it loads without issues, the typed asset carries `one_to_many`, and the JSON Schema of a dataset allows the word

### Requirement: Consistency inside a view
The paths of an analysis view SHALL start at its root. A path SHALL be written once and take in at least one measure or field. A member SHALL be named once in the view, whichever path brings it.
#### Scenario: P1-META-010 A view
- **WHEN** a view has a path that does not start at the root, a path written twice, a path that takes nothing in, and a measure and a field already named
- **THEN** each is reported, and a valid view gives the datasets of each path and the dimension a field is mapped to

### Requirement: Consistency inside a dimension
A categorical dimension SHALL have either listed values or master data, not both and not neither. A time dimension SHALL have neither and the data type time. An entity dimension SHALL NOT list values. A value and an attribute SHALL be named once, and a dimension SHALL NOT be its own parent.
#### Scenario: P1-META-011 A dimension
- **WHEN** a categorical dimension has both values and master data or neither, lists a value twice or is its own parent; a time dimension has values, master data or another data type; an entity dimension lists values or names an attribute twice
- **THEN** each is reported at its place

### Requirement: JSON Schema from the same statement
The meta-model SHALL give a JSON Schema for each kind that allows exactly the structure loading allows: the same keys, kinds, closed sets, formats and minimums, with every object closed and a technical metric as one alternative a type. The schema and the check SHALL be derived from one statement of structure, and every key that statement has SHALL be read into the typed asset.
#### Scenario: P1-META-012 Schema and loading agree
- **WHEN** every example document is changed in every place, by removing a key, adding one, or replacing a value by one of another kind or content, and each result is judged by the schema and by loading
- **THEN** the schema allows a document exactly when loading reports no fault of structure, over several thousand documents with both verdicts present, and no object of a schema takes an undeclared key
#### Scenario: P1-META-013 Statement and types agree
- **WHEN** the examples of each kind are loaded and the keys they write are compared with the keys the statement of structure has
- **THEN** every stated key is written by an example that loads, so a key stated and not read by the types cannot go unnoticed

### Requirement: Filters use the kernel's operators
A filter of a dataset or of a technical metric's input SHALL take the operators of the kernel's query format, by the same names, and no other.
#### Scenario: P1-META-014 Operators
- **WHEN** a filter is written with each operator of the kernel, and with one the kernel does not have
- **THEN** each of the kernel's loads as that operator, the schema lists exactly those, and the other is refused

### Requirement: Baseline documents
A baseline SHALL name one business metric, say in words where its values come from, and hold at least one row: a period of two days, a slice that gives one value for each of any number of dimensions, and a number. A period SHALL NOT end before it starts, and a period and a slice SHALL have one value. What a technical metric names as its baseline SHALL be an id.
#### Scenario: P1-META-015 A baseline
- **WHEN** a baseline is loaded, and then with a period that ends before it starts, two rows of one period and slice, a value in quotes, a period as a list, a slice key that is not a name or whose value is a list, a day badly written, an unknown key, a metric that is not a name, no source, and no rows; and a technical metric names its baseline in words
- **THEN** the baseline's rows carry their period, slice and value, and each fault is reported at its place with its rule

### Requirement: An input that counts as zero
An input of a derived metric and the numerator of a ratio MAY carry `fill_nulls_with`, and its value SHALL be the number 0: the input then counts as zero where it has no value. A denominator, and the input of a simple or a cumulative metric, SHALL NOT have the key. The JSON Schema SHALL say the same.
#### Scenario: P1-META-016 Where the key is, and its one value
- **WHEN** a derived metric and a ratio are loaded with the key on an input and on the numerator; the value is another number, a fraction, text or a boolean; and the key is written on a denominator and on the input of a simple and of a cumulative metric
- **THEN** the two inputs count as zero and the others do not, another value is reported as `value` or `type`, and elsewhere the key is reported as not a key there
