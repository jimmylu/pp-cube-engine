# Design

## The owner's reading, and two corrections
The reading is right: the semantic model is authored and governed, the Cube model is compiled from it and serves translation. Two words are made exact. The Cube model is a product of a release, immutable and recorded by digest, not something made while a query runs. And it is one of two generated things: the binding file carries what a Cube model cannot.

## Lineage and projection onward come from the semantic model
The Cube model has lost the business metric, the dimension and the baseline, and it places a technical metric below the view it was defined above. A graph read from it would be incomplete and would not be the one authored. The semantic model reaches columns by itself, because a dataset names its table and columns and a measure is an aggregate of one column. So the Cube model, lineage and the content for the context service are siblings, each computed from the released semantic assets.
