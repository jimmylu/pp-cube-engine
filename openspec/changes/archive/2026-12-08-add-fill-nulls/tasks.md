# Tasks

## 1. The meta-model

- [x] 1.1 `fill_nulls_with` on an input of a derived metric and on a numerator, zero only; in the shape, the types and the JSON Schema (P1-META-016).
- [x] 1.2 Two example assets that write it.

## 2. The catalogue

- [x] 2.1 The effective definition says `or 0` at the input (P1-CAT-018).
- [x] 2.2 A difference of kind `fill`, a difference of logic (P1-CAT-018).

## 3. Projection

- [x] 3.1 The calculation reads the input through `COALESCE(…, 0)`, for a filtered input, a shifted one and one that is a metric (P1-PROJ-012).

## 4. Druid

- [x] 4.0 The Druid dialect declares that it cannot answer another value where a filtered sum has none, and the kernel refuses it by name (B1-DRUID-004).

## 5. Executed

- [x] 5.1 Two metrics among the executed assets and a case for each (P1-EXEC-001, P1-EXEC-002); the figures of the manifests.
- [x] 5.2 The example's store: the same assets, and its release written again.
- [x] 5.3 The three engine tiers.

## 6. Documents

- [x] 6.1 The semantic layer design, the figures in the kernel's two designs, their translations, the README, the guide, the projection's README.
