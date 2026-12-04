# Design

## The shape

One function: `execute(connection, compiled, max_rows) -> rows`. Its input is the kernel's compile result, not text, which is the safeguard: whatever reaches an engine was compiled by the kernel, with parameters apart from the SQL. A caller who has SQL from elsewhere has no function to give it to.

The crate depends on `pp-cube-compile` for that type and on nothing else of the workspace. The kernel depends on nothing new and still speaks to no engine.

## Two engines over HTTP, and why not three

Presto and Druid both answer SQL over HTTP, and the workspace has a blocking HTTP client on rustls already, used by the compile service for its store. So two engines cost no new third-party package.

Doris answers queries by MySQL's protocol. Its HTTP interfaces are for loading data or need Arrow Flight; a MySQL client is the honest way and brings a tree of packages to audit. That is a change of its own. Until then a Doris connection is refused by name, and nothing is sent: a check that silently skipped an engine would be worse than one that says it cannot run.

## Parameters

- **Presto.** The compiled SQL is sent as a prepared statement in a header, form-encoded, with its placeholders. The body is `EXECUTE … USING` with one typed literal a parameter. The SQL text is never edited; only the literals are written, by one function: text quoted with the quote doubled, a number as `DOUBLE '…'`, a boolean, `NULL`. A NUL in text and a number that is not finite are refused before anything is sent. This is what the Presto execution tier has done for every pull request since the kernel had parameters.
- **Druid.** The endpoint takes a typed list beside the query; nothing is written into SQL at all.

## Where a credential can go

A secret is sent with every request to the engine, so the code is strict about what "the engine" is:

- The connection is an origin. No redirect is followed.
- Presto says where the next page is. It is asked for only if it is on the configured origin, compared with a `/` after it, so that an origin that merely begins alike is not taken for it.
- A secret is accepted only for `https`, or for this host. "This host" is decided from the parsed address. The first version compared the beginning of the text and would have taken `127.example.com` for a loopback address; a test found a neighbouring fault and the rule was rewritten.

## Errors

A fixed set of kinds. The engine's message is never read into an error: it can hold a column's name, a value, or a fragment of SQL. Presto's own category name (`SYNTAX_ERROR`) is kept when it is a plain upper-case name, since it is from a closed list and tells a wrong statement from a failing engine.

## Limits

`max_rows` is a limit: one row more fails. Truncating would give a caller a wrong answer that looks like a right one. An answer's body is limited too. A statement has the connection's time, across all its pages. A Presto statement abandoned in the middle is cancelled with one request, whose outcome is ignored.

## What was run

- Against stand-in engines that record what they are asked: every scenario but the last.
- Against a real Presto 0.296 and a real Druid 26.0.0, from the images the engine tiers pin, started by hand: a statement the kernel compiled, with a filter as its parameter; every kind of value; the row limit; a refusal. Three runs, all passed. Presto 0.296 files a column that does not exist under `SYNTAX_ERROR`; the test had expected another name and was corrected to what the engine says.

## Risks

- The tests on real engines are not run by the remote checks: they need engines, and wiring them into the engine tiers is a harness change, planned with the data checks that will use them.
- A cell is what the engine's JSON gave. An exact decimal and a timestamp arrive as text, in each engine's form. Reading them is the caller's, and the data checks will have to.
- Druid's refusal is an HTTP status only. Its body has a category too; it is free text in places and is not read.
