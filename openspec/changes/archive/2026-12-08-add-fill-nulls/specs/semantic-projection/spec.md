## ADDED Requirements

### Requirement: An input that counts as zero
Where an input counts as zero, the measure of the calculation SHALL read it as zero where it has no value, and the measures generated for the input itself SHALL be as they would be without it. This SHALL hold for an input that is filtered, shifted in time or another technical metric, and the kernel SHALL compile the result for Presto and Doris, and for Druid but where the input is a filtered sum, which the Druid dialect refuses.
#### Scenario: P1-PROJ-012 Read as zero by the calculation
- **WHEN** the example metrics that count an input as zero are projected, and an input shifted in time and an input that is another metric are made to count as zero
- **THEN** the calculation reads that input through `COALESCE` with zero and no other, the helper of the input equals that of the same input elsewhere, a denominator still gives no value where it is zero, and the statements of Presto and Doris carry the zero, as do Druid's but for a filtered sum, which is refused by name
