## MODIFIED Requirements

### Requirement: A plan of checks
For a catalogue and a period, the plan SHALL hold a dry run of every technical metric, a check of every dataset's grain, a check of a join's key on the side that has to be unique where that key is not that side's grain — the target of a many-to-one join, both sides of a one-to-one join, and the side the join starts from for a one-to-many join — a check for every baseline row a technical metric covers, and a comparison of every alternative implementation with the primary. Each SHALL be a Cube query on the projected model. Planning SHALL reach no engine.
#### Scenario: P1-CHK-001 The plan of the example assets
- **WHEN** the checks of the example assets, with a baseline and an alternative implementation, are planned for a period
- **THEN** the plan is the recorded one: each check with its id, what it claims, its data source and its Cube query; the model the queries are for counts rows in every cube; and every query compiles for Presto, Doris and Druid
#### Scenario: P1-CHK-002 The plan follows the assets
- **WHEN** a join goes to a key that is not its target's grain, a join is one to one, a join is one to many, an alternative shares no day or no value with the primary, shares some, or is approximate, the assets do not hold together, and a dataset has a field named like the count of rows
- **THEN** the join's key is checked over the whole target, from both ends when one to one, and on the side the join starts from when one to many; the comparison is planned over what both cover, with the alternative's tolerance, or is in the plan as not to be asked, with the reason; and faulty assets have findings and no plan
#### Scenario: P1-CHK-007 The key of a one-to-many join
- **WHEN** a dataset joins another one to many by a key that is not the grain of the dataset that declares the join
- **THEN** the plan holds one join-key check, on the dataset that declares the join, asking whether that key identifies one of its rows, and none on the dataset it joins
