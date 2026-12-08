## ADDED Requirements

### Requirement: An input that counts as zero
An input of a derived metric and the numerator of a ratio MAY carry `fill_nulls_with`, and its value SHALL be the number 0: the input then counts as zero where it has no value. A denominator, and the input of a simple or a cumulative metric, SHALL NOT have the key. The JSON Schema SHALL say the same.
#### Scenario: P1-META-016 Where the key is, and its one value
- **WHEN** a derived metric and a ratio are loaded with the key on an input and on the numerator; the value is another number, a fraction, text or a boolean; and the key is written on a denominator and on the input of a simple and of a cumulative metric
- **THEN** the two inputs count as zero and the others do not, another value is reported as `value` or `type`, and elsewhere the key is reported as not a key there
