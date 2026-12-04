## MODIFIED Requirements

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
