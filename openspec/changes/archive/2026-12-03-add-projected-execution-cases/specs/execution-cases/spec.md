## ADDED Requirements

### Requirement: Cases on a projected model
The model every case is compiled against SHALL include the projection of a set of semantic assets kept beside the fixtures, and the manifests of Presto, Doris and Druid SHALL carry cases on its view with expected rows computed by hand from the fixture rows. Every technical metric of those assets SHALL be asked by a case, every such case SHALL read its dataset through the dataset's mandatory filter, and the cases whose SQL leaves Cube Core's on Druid SHALL state that relation.
#### Scenario: P1-EXEC-001 Projected cases in the three manifests
- **WHEN** the manifests of the three dialects are generated with their sources
- **THEN** the shared model holds the projected cubes, not public, and the view beside the hand-written models and passes the kernel's validation; each of the nine cases is in the three manifests with the same columns and rows and the mandatory filter in its SQL; the model given for Druid reads Druid's schema and time column; and three cases state that they differ from Cube Core on Druid
