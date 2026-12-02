# Design

## One statement of structure, three things read off it

`kinds.rs` states the structure of each kind in a small language (`shape.rs`): text, a format, a number with a minimum, a closed set of words, a list, a map, a closed object, alternatives that differ in kind, and an object whose `type` decides its further keys. From that statement come the check of a document and the JSON Schema. They cannot disagree, because neither is written by hand.

The typed assets are a second statement, the serde types in `asset.rs`. Two tests hold it to the first: every stated key is written by an example that loads (so the types read it), and a document that passes the check and cannot be read is reported as `internal`, which the comparison over several thousand changed documents never sees.

**Why not derive the schema from the types** with a schema-generating crate and report serde's errors: serde stops at the first fault and the design wants all of them, each with a path, a rule and a reason an agent can act on; a technical metric's keys depend on its `type` while its other keys sit beside it, which serde expresses only by giving up the refusal of unknown keys; and it would add third-party packages. This way adds none.

## Reading

Text is read as YAML into YAML's own value, then converted. Read straight into a JSON value, a key written twice would keep its last value silently; YAML's reader refuses it. JSON is read by the same path.

## Two steps of checking

1. The shape, in full. If anything is wrong here, the result is these issues and the next step does not run: a rule about a grain that names a field means little while `fields` is not a list.
2. The rules that relate one key to another, on the typed asset.

## Decisions taken while building, recorded in the design document

| Decision | Reason |
| --- | --- |
| Every asset has `id` and `version` in its document | A technical metric pins the version of the business metric it implements, so a version has to be something an author can write and a reviewer can see change |
| The rules one document can show are tier 1, including that an expression parses and uses its inputs | They need nothing but the document, so a form or an agent gets them without a catalogue |
| A technical metric names one view | How one over several views is written depends on an open question of the design |
| A dataset's measure is an aggregate; there is no calculated measure | A technical metric is where calculation is written; a second place for it is not needed yet |
| A cumulative metric's input is not shifted in time | Nothing shows the kernel compiles a window over a shifted measure; refused until a golden case does |
| Sum and count may be additive or semi-additive; the other aggregations are not additive | "A non-additive measure is not summed" is a rule of the design and rests on this being stated truthfully |
| Filter values are text | As in the kernel's query format, numbers and dates included |

## Risks

- The shapes of dimension, dataset and view are this change's reading of one line each in the design. They are the least reviewed part; the owner's review of the examples in `tests/assets/` is the check.
- The test's reader of JSON Schema knows the keywords the meta-model writes and fails on any other. It is not a general validator, and it is not meant as one.
