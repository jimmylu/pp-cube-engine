# Design

## What a baseline is

Numbers somebody trusted and wrote down: for a business metric, a period and a slice, the value. The owner chose this form over a reference query and over another system's interface. A query would be a second implementation that passed no validation; an interface answers differently tomorrow. A file is reviewed like a definition, is the same at every run, and is in the release record by digest, so it can be said afterwards what a release was reconciled with.

It is the sixth kind of file in an asset repository and the first that defines nothing. It is loaded and checked like the others and is ignored by projection.

## Stated by dimensions

A slice names dimensions, never fields. A baseline is then of the business metric, not of one implementation: two implementations on two views are reconciled with the same rows, each through its own field for the dimension. This is the same choice as in the effective definition, where conditions are compared by dimension.

A slice gives one value a dimension. A row for "motor and property together" is not expressible; such a value is written as its own slice or left out. One value keeps a row an equality filter, which every engine and every implementation can answer.

## The period is an object

`period: { from, to }`, like `coverage`, and not a list of two days. It reads the same as coverage, with which it is compared, and the structure language has no list of a fixed length.

## What the second tier can and cannot say

It can say that a reconciliation will have something to compare: the baseline is of the right metric, the view can be asked by every dimension it uses, and a row lies within the coverage. It cannot say the numbers agree.

A row outside an implementation's coverage is not a fault: a baseline may serve several implementations with different coverage. No row within it is a fault, since the implementation then names a baseline it can never be reconciled with.

A dimension whose values are governed elsewhere takes any value in a slice. Whether the value exists is a question for the data.

## A renamed type

The key `baseline` of a technical metric was typed `Baseline`. That name now belongs to the asset; the key's type is `BaselineRef`. The documents do not change, except that `source` is an id.

## Risks

- **A breaking change for asset files.** A technical metric with `baseline.source` in free text no longer loads if the text is not a name, and no longer passes the second tier until a baseline of that id exists. There is no repository of assets in use yet, and the examples are updated.
- A baseline is as good as its copying. Nothing checks it against its source; review does.
