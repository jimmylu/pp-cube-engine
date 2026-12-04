# Notes

## Done

- The three design documents corrected against the code, and their Chinese translations added at the same versions.
- A test that the kernel design names every crate and that each document has a translation with the same headings and version.

## Verified

- Each correction against a file of the code: the facade listing against `crates/pp-cube-compile/src/lib.rs`; the dependency table against each crate's manifest; the parts of the service against its modules; what the model store admits against the assembler.
- After the edits, none of the identifiers the audit named as not existing is left in the kernel design.
- The translations: headings and table rows equal to the English in number; code blocks other than diagrams identical by bytes; links resolve. The translated text has no internal name, address or credential.

## Not verified

- The wording of the translations sentence by sentence. They were produced section by section from the English, with a list of the sentences the translator was unsure of; the owner's reading is the review.
- Statements about upstream internals and the measured figures of chapter 2 of the engine design, which the audit left out.

## Learned

- A design written before its code is half record and half plan, and the plan part reads as fact once the code exists. Two columns, "design" and "exists today", keep them apart; chapter 7 of the kernel design now has them.
- The design's own example of a snapshot does not fit the store as built. It was only visible with both documents and the assembler open together.

## Open

- Semantic layer design, chapter 11, questions 8 and 9.
- In the translation, the kernel's baseline and a reconciliation baseline were one word; the second is now written differently. Terms such as the profile of an implementation follow the earlier translation and may be changed in review.
