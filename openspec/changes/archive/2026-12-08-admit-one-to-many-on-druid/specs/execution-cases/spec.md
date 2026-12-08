## MODIFIED Requirements

### Requirement: Cases over a join from a dimension's dataset
The model every case is compiled against SHALL hold a cube that joins a fact `one_to_many`, with its table in the fixture of every engine, and the manifests of Presto, Doris and Druid SHALL carry cases on it with expected rows computed by hand from the fixture rows. A dialect that declares it cannot answer the join SHALL refuse each of those cases by name and SHALL NOT carry them.
#### Scenario: B2-EXEC-001 One_to_many cases in the manifests
- **WHEN** the manifests of the three dialects are generated
- **THEN** the four cases are in the manifests of the three dialects, with the same names, columns and rows, their own scenario id, and SQL and ordered parameters equal to the reviewed golden snapshots; the figures of the manifests are 100 cases on Presto and Doris and 96 compiled on Druid
