## ADDED Requirements

### Requirement: Cases over a join from a dimension's dataset
The model every case is compiled against SHALL hold a cube that joins a fact `one_to_many`, with its table in the fixture of every engine, and the manifests of Presto and Doris SHALL carry cases on it with expected rows computed by hand from the fixture rows. A dialect that declares it cannot answer the join SHALL refuse each of those cases by name and SHALL NOT carry them.
#### Scenario: B2-EXEC-001 One_to_many cases in the manifests
- **WHEN** the manifests of the three dialects are generated
- **THEN** the five cases are in the manifests of Presto and Doris, with the same names, columns and rows, their own scenario id, and SQL and ordered parameters equal to the reviewed golden snapshots; the Druid support list refuses all five naming the join; and the figures of the manifests are 101 cases on Presto and Doris and 92 compiled on Druid
