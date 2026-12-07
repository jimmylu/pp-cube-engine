# Design

Each question was put with its options and what each costs; the choices are in the proposal and in chapter 15 of the design. Three are worth a word on how they were made to fit.

## A database for work, files for what is released
A release is a function of asset files, and stays one: approving a change unit does not change the repository, a release writes its assets there. Two things keep the worth of files: a change unit can be exported and imported as asset files, and who approved is written into the record of a release, so the repository alone answers who approved what.

## Confirmation follows confidence
Confirming means that somebody read it. Field by field for everything turns into clicking; all at once skips the fields that need a reader most. So what the assistant was sure of can be confirmed together, and the rest one by one. In the prototype a field written by an agent outside the product carries no confidence and is confirmed one by one.

## The text is edited, and stays the form's other view
Neither view may say what the other cannot, so a key the contract does not have is a finding, not an extension. The prototype reads only keys that hold one line; that is its limit, not the design's.
