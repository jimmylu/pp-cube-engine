# Design

The design is the document this change revises, `docs/design/product.md`. What is worth saying here is how the revision was decided.

## A dataset and a view are how cubes and views are defined
The kernel's contract is Cube's and is not extended, so the product never offers a Cube model to edit. A dataset is projected to one cube and an analysis view to one Cube view. The product shows that correspondence on a page of its own and beside each editor, so that a person who knows Cube finds the cube, and a person who does not never needs it.

## An agent is an actor, not a feature
The layer calls no generative model. An authoring agent is a caller with a list of tools, so the prototype gives it a sign-in of its own: what it cannot do is shown by what is absent, not by a refusal. Beside a form it is a panel that returns suggestions by field; whatever it wrote is marked until a person confirms it, and a change unit cannot be submitted before that.

## The prototype says what is scripted
There is no model behind the prototype. The suggestions, questions and runs are data, and the pages say so where they show them, so that nobody reads the prototype as a measure of what an agent would get right.

## Delivery in parts
Chapter 13 keeps the five steps and adds the parts they are made of, with what each needs first, so that changes can be planned apart and in parallel.
