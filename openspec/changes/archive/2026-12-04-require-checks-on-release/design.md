# Design

## The release reads a file

The checks need engines and credentials; a release needs neither, and is made in places that have neither. So the release takes the report as a file and does not run anything. `build` stays a function: the same files and the same report give the same release.

## Which way the dependency goes

`pp-semantic-check` depends on `pp-semantic-release`, for reading asset files and for their digest. The release therefore reads the report as a JSON document and not through the type that wrote it. It reads little: `schema`, `assets`, `period`, and the outcome of each check. One test in the check crate builds a release from a report as the checks write it, so the two cannot drift apart unnoticed.

## Counted, not believed

The outcomes are counted from the checks, and the counts the report states have to be those. A report whose totals say otherwise than its checks is not a report. A report without checks has shown nothing and does not satisfy a requirement, as in the check crate.

## A report of other files is always refused

Even when nothing is required. A report kept in a release says "this was found about these definitions"; if one asset changed after the checks, that is false, and the record would carry it for good. The digest is over every asset file by path and text, so any change of any file, also of a baseline, makes a report stale. That is strict: a changed description needs the checks again. A finer rule would need to know which assets a check depends on, and can come when the cost shows.

## What is recorded

`checks` in `release.json` holds the report's digest and what a reader wants without opening it: the days, the three counts, and `required`. `null` says in so many words that the release was made without a report; a record from before this change has no such key. The report itself is kept beside the record, byte for byte, so its digest can be checked.

A report with failures that was not required is kept too. It is the truth about that release, and the tool's line says the counts.

## A switch, for now

The owner's choice: record always, require on request. Requiring by default is right once there is approval; until then the tool cannot know whether a line has engines to check on (Doris has none yet). `required` in the record tells afterwards which releases were held to it.

## Errors

A kind of its own, `Checks`, with what is wrong: missing, not readable as a report and why, of other files with both digests, or the counts. The report's text is never repeated; the file's path, which the caller gave, is.
