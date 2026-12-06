# Design

The design is the document this change revises, `docs/design/product.md`. What is worth saying here is how the revision was decided.

## A reference, read from its documentation
The owner named Databricks' product as the reference. Its public documentation was read: the workspace and its sidebar, Catalog Explorer, the editor of a metric view, descriptions suggested for objects and columns, and its assistant. Nothing of the owner's own workspace was looked at. What is taken is structure: where things are, and how an assistant sits beside the work. Its names, icons and brand are not used. Section 3.4 of the design lists what is taken and what is not.

## A dataset and a view are how cubes and views are defined
The kernel's contract is Cube's and is not extended, so the product never offers a Cube model to edit. A dataset is projected to one cube and an analysis view to one Cube view. The generated model is a tab of each object and a page of the catalog, so that a person who knows Cube finds the cube, and a person who does not never needs it.

## The assistant is beside the work, and asks no number
The owner decided that conversation is for the authoring side only. So the assistant is a panel with the object of the page as its context, and what it proposes is a difference to one field that a person accepts or rejects; it has no page of its own. Asking a metric stays a structured query, and serving calls no generative model, as before. An agent outside the product remains an actor through the authoring interface, shown by a sign-in of its own.

## Confirmation follows reading
A difference accepted in the panel was read to be accepted: it is recorded as the assistant's, confirmed by that person. What was drafted without being read, as a whole change is, stays marked until someone confirms it, and blocks submitting. The mark is shown only where and while it matters.

## Plain
What made 0.2 look made by a model was decoration: display type, seals, cards, a badge on everything. 0.3 has one accent colour, dense tables, a header that is the same on every page, and short words; the reasons are in the design, not on the pages.

## Delivery in parts
Chapter 13 keeps the five steps and the parts they are made of, with what each needs first, so that changes can be planned apart and in parallel.
