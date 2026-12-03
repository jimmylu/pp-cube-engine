## ADDED Requirements

### Requirement: The model as text
Projection SHALL give a projected model as YAML without a key that has no value and without an empty list, with keys in the order of the model's structure, such that the kernel loads the text back to the same model.
#### Scenario: P1-PROJ-011 Text without empty keys
- **WHEN** the projected model of the examples is written as text and loaded by the kernel
- **THEN** the text has no key without a value, its keys are in the order a person writes them, and the loaded model equals the projected one
